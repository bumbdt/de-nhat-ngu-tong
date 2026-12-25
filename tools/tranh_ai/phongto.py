"""Phóng to tranh nền bằng Real-ESRGAN general x4v3 (BSD-3-Clause), chạy trên CPU qua OpenVINO.
dùng: python3 -I phongto.py <thư mục trọng số> <rộng ra> <vào.png=ra.png> ...
Trọng số lấy ở huggingface.co/mlx-community/Real-ESRGAN-general-x4v3 (safetensors, nửa độ chính xác).
RUN=<số luồng>, GIU=<0..1> mức giữ chi tiết (1 giữ nhiều, 0 mịn nhất)."""
import json, os, struct, sys, time
import numpy as np, cv2
import openvino as ov
import openvino.opset13 as op

def doc(p):
    b = open(p, "rb").read(); n = struct.unpack("<Q", b[:8])[0]; h = json.loads(b[8:8 + n]); r = {}
    for k, v in h.items():
        if k == "__metadata__": continue
        a, c = v["data_offsets"]; r[k] = np.frombuffer(b[8 + n + a:8 + n + c], {"F16": np.float16, "F32": np.float32}[v["dtype"]]).reshape(v["shape"]).astype(np.float32)
    return r

def dung(goc, giu, w, h):
    A, B = doc(goc + "/model.safetensors"), doc(goc + "/model_wdn.safetensors")
    W = {k: giu * A[k] + (1 - giu) * B[k] for k in A}
    x = v = op.parameter([1, 3, h, w], np.float32); i = 0
    while f"body.{i}.weight" in W:
        q = W[f"body.{i}.weight"]
        if q.ndim == 4:                                                     # trọng số xếp (ra, cao, rộng, vào)
            x = op.convolution(x, op.constant(q.transpose(0, 3, 1, 2)), [1, 1], [1, 1], [1, 1], [1, 1])
            x = op.add(x, op.constant(W[f"body.{i}.bias"].reshape(1, -1, 1, 1)))
        else:
            x = op.prelu(x, op.constant(q))
        i += 1
    x = op.depth_to_space(x, "depth_first", 4)
    n = op.interpolate(v, op.constant(np.array([h * 4, w * 4], np.int64)), "nearest", "sizes", axes=op.constant(np.array([2, 3], np.int64)), nearest_mode="floor", coordinate_transformation_mode="asymmetric")
    return ov.Model([op.add(x, n)], [v])

if __name__ == "__main__":
    goc, rong = sys.argv[1], int(sys.argv[2]); core = ov.Core(); core.set_property("CPU", {"INFERENCE_NUM_THREADS": int(os.environ.get("RUN", "2"))}); m = {}
    for c in sys.argv[3:]:
        a, b = c.split("="); t = time.time(); im = cv2.imread(a, cv2.IMREAD_COLOR)[..., ::-1]; h, w = im.shape[:2]
        if (w, h) not in m: m[(w, h)] = core.compile_model(dung(goc, float(os.environ.get("GIU", "0.6")), w, h), "CPU")
        r = m[(w, h)]((im.transpose(2, 0, 1)[None] / 255).astype(np.float32))[0][0].transpose(1, 2, 0)
        r = (r.clip(0, 1) * 255 + .5).astype(np.uint8)
        if rong != r.shape[1]: r = cv2.resize(r, (rong, round(r.shape[0] * rong / r.shape[1])), interpolation=cv2.INTER_AREA)
        cv2.imwrite(b, r[..., ::-1]); print(os.path.basename(b), r.shape[1], r.shape[0], f"{time.time() - t:.1f}s", flush=True)
