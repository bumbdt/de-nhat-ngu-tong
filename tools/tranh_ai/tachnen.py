#!/usr/bin/env python3
"""Tách nền bằng BiRefNet (MIT) rồi gỡ màu nền phẳng còn bám ở viền.
dùng: python3 -I tachnen.py <ra.png> <vào.png> [...cặp tiếp theo]"""
import sys, time
import numpy as np
import cv2
import openvino as ov

c = ov.Core()
c.set_property("CPU", {"INFERENCE_NUM_THREADS": 2, "PERFORMANCE_HINT": "LATENCY"})
import os
m = c.read_model(os.environ.get("BIREFNET", os.path.expanduser("~/ai/tachnen/lite.onnx")))
m.reshape([1, 3, 1024, 1024])
cm = c.compile_model(m, "CPU")
a = sys.argv[1:]
for ra, vao in zip(a[::2], a[1::2]):
    t = time.time()
    im = cv2.imread(vao)[:, :, ::-1].astype(np.float32) / 255
    h, w = im.shape[:2]
    x = cv2.resize(im, (1024, 1024), interpolation=cv2.INTER_CUBIC)
    x = (x - np.array([.485, .456, .406], np.float32)) / np.array([.229, .224, .225], np.float32)
    y = list(cm({0: x.transpose(2, 0, 1)[None]}).values())[-1].squeeze().astype(np.float32)
    if y.min() < 0 or y.max() > 1:
        y = 1 / (1 + np.exp(-y))
    al = cv2.resize(y, (w, h), interpolation=cv2.INTER_AREA if w < 1024 else cv2.INTER_CUBIC).clip(0, 1)
    # màu nền: chỗ chắc chắn là nền, làm mờ rộng để theo được nền hơi chuyển sắc
    nen = (al < .02).astype(np.float32)
    nen = cv2.erode(nen, np.ones((9, 9), np.uint8))
    k = (0, 0)
    tu = cv2.GaussianBlur(im * nen[..., None], k, 40)
    mau = cv2.GaussianBlur(nen, k, 40)[..., None]
    B = tu / np.maximum(mau, 1e-4)
    B = np.where(mau > 1e-3, B, (im * nen[..., None]).sum((0, 1)) / max(1, nen.sum()))
    F = (im - (1 - al[..., None]) * B) / np.maximum(al[..., None], .08)
    F = F.clip(0, 1)
    # chỗ gần trong suốt: mượn màu của phần đặc bên cạnh để không lộ viền sáng
    dac = (al > .85).astype(np.float32)
    lan = cv2.GaussianBlur(F * dac[..., None], k, 3) / np.maximum(cv2.GaussianBlur(dac, k, 3)[..., None], 1e-4)
    g = np.clip((al - .15) / .5, 0, 1)[..., None]
    co = (cv2.GaussianBlur(dac, k, 3) > 1e-3)[..., None]
    F = np.where(co, F * g + lan * (1 - g), F)
    al = np.clip((al - .03) / .94, 0, 1)
    o = np.dstack([F[:, :, ::-1], al])
    cv2.imwrite(ra, (o * 255).round().clip(0, 255).astype(np.uint8))
    ys, xs = np.nonzero(al > .05)
    print(f"{ra} {time.time() - t:.1f}s hộp x {xs.min()}..{xs.max()} y {ys.min()}..{ys.max()} / {w}x{h}", flush=True)
