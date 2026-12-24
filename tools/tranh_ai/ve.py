#!/usr/bin/env python3
"""Chạy FLUX.2 klein 4B (Apache 2.0) trên CPU, từng khâu một tiến trình để vừa 7 GB RAM.

dùng:  python3 -I klein.py <viec.json> <thư mục ra>
viec.json = [{"ten": "boss3", "p": "lời mô tả", "w": 768, "h": 768, "hat": 1, "buoc": 4,
              "anh": ["mau.png"]}]          # "anh" để trống = vẽ từ lời; có = sửa theo ảnh mẫu
"""
import sys, os, json, time, hashlib, subprocess
import numpy as np

GOC = os.environ.get("KLEIN", os.path.expanduser("~/ai/klein8"))   # thư mục mô hình
NHO = os.environ.get("KLEIN_NHO", os.path.expanduser("~/ai/nho"))   # lời tả đã mã hoá
DAI = 512


def bam(s):
    return hashlib.sha1(s.encode()).hexdigest()[:20]


def loi(p):
    return f"<|im_start|>user\n{p}<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n"


def ram():
    d = dict(l.split(":", 1) for l in open("/proc/self/status") if l.startswith(("VmHWM", "RssAnon", "RssFile")))
    m = [l for l in open("/proc/meminfo") if l.startswith("MemAvailable")][0].split()[1]
    return " ".join(f"{k} {int(x.split()[0]) // 1024}" for k, x in d.items()) + f" trống {int(m) // 1024} MB"


def core():
    import openvino as ov
    c = ov.Core()
    c.set_property("CPU", {"INFERENCE_NUM_THREADS": 2, "PERFORMANCE_HINT": "LATENCY"})
    return ov, c


def khau_chu(viec, ra):
    from tokenizers import Tokenizer
    can = sorted({v["p"] for v in viec if not os.path.exists(f"{NHO}/{bam(v['p'])}.npy")})
    if not can:
        return
    t = time.time()
    ov, c = core()
    m = c.read_model(f"{GOC}/text_encoder/openvino_model.xml")
    m = ov.Model([m.output(f"hidden_states.{k}") for k in (9, 18, 27)], m.get_parameters(), "te")
    m.reshape({"input_ids": [1, DAI], "attention_mask": [1, DAI]})
    cm = c.compile_model(m, "CPU")
    print(f"  chữ: nạp {time.time() - t:.1f}s", flush=True)
    tk = Tokenizer.from_file(f"{GOC}/tokenizer/tokenizer.json")
    for p in can:
        t = time.time()
        i = tk.encode(loi(p), add_special_tokens=False).ids[:DAI]
        n = len(i)
        ids = np.full((1, DAI), 151643, np.int64)
        ids[0, :n] = i
        mk = np.zeros((1, DAI), np.int64)
        mk[0, :n] = 1
        r = cm({"input_ids": ids, "attention_mask": mk})
        e = np.concatenate([r[k] for k in range(3)], axis=-1)[0].astype(np.float16)
        np.save(f"{NHO}/{bam(p)}.npy", e)
        print(f"  chữ: {n} mã, {time.time() - t:.1f}s  | {p[:60]}", flush=True)


def bn():
    c = json.load(open(f"{GOC}/vae_decoder/config.json"))
    m = np.array(c["bn_running_mean_data"], np.float32)[None, :, None, None]
    s = np.sqrt(np.array(c["bn_running_var_data"], np.float32) + c["bn_eps"])[None, :, None, None]
    return m, s


def gop(z):  # [1,32,H,W] -> [1,128,H/2,W/2]
    b, c, h, w = z.shape
    return z.reshape(b, c, h // 2, 2, w // 2, 2).transpose(0, 1, 3, 5, 2, 4).reshape(b, c * 4, h // 2, w // 2)


def tach(z):  # ngược lại
    b, c, h, w = z.shape
    return z.reshape(b, c // 4, 2, 2, h, w).transpose(0, 1, 4, 2, 5, 3).reshape(b, c // 4, h * 2, w * 2)


def khau_mau(viec, ra):
    from PIL import Image
    can = [v for v in viec if v.get("anh")]
    if not can:
        return
    ov, c = core()
    cm = c.compile_model(f"{GOC}/vae_encoder/openvino_model.xml", "CPU")
    m, s = bn()
    for v in can:
        for k, a in enumerate(v["anh"]):
            t = time.time()
            im = Image.open(a).convert("RGB")
            w, h = im.size
            w, h = w // 16 * 16, h // 16 * 16
            x = np.asarray(im.crop((0, 0, w, h)), np.float32).transpose(2, 0, 1)[None] / 127.5 - 1
            z = cm({"sample": x})[0][:, :32]
            np.save(f"{ra}/{v['ten']}.mau{k}.npy", (gop(z) - m) / s)
            print(f"  mẫu: {a} {w}x{h} {time.time() - t:.1f}s", flush=True)


def lech_mu(n, buoc):
    a1, b1, a2, b2 = 8.73809524e-05, 1.89833333, 0.00016927, 0.45666666
    if n > 4300:
        return a2 * n + b2
    m200, m10 = a2 * n + b2, a1 * n + b1
    a = (m200 - m10) / 190.0
    return a * buoc + m200 - 200.0 * a


def ids(h, w, t=0):
    g = np.zeros((h * w, 4), np.float32)
    g[:, 0] = t
    g[:, 1] = np.repeat(np.arange(h), w)
    g[:, 2] = np.tile(np.arange(w), h)
    return g


def khau_ve(viec, ra):
    ov, c = core()
    cu = rq = cm = None
    for v in viec:
        if os.path.exists(f"{ra}/{v['ten']}.lat.npy"):  # đã vẽ xong ở lần chạy trước
            continue
        t0 = time.time()
        h, w = v["h"] // 16, v["w"] // 16
        n = h * w
        e = np.load(f"{NHO}/{bam(v['p'])}.npy").astype(np.float32)[None][:, :int(os.environ.get("KLEIN_MA", DAI))]
        tid = np.zeros((e.shape[1], 4), np.float32)
        tid[:, 3] = np.arange(e.shape[1])
        rng = np.random.default_rng(v.get("hat", 1))
        z = rng.standard_normal((1, 128, h, w)).astype(np.float32)
        buoc = v.get("buoc", 4)
        mu = lech_mu(n, buoc)
        sg = np.linspace(1.0, 1.0 / buoc, buoc)
        sg = np.exp(mu) / (np.exp(mu) + (1 / sg - 1))
        sg = np.append(sg, 0.0)
        x = z.reshape(1, 128, n).transpose(0, 2, 1)
        them, iid = [], [ids(h, w)]
        for k in range(len(v.get("anh") or [])):
            q = np.load(f"{ra}/{v['ten']}.mau{k}.npy")
            them.append(q.reshape(1, 128, -1).transpose(0, 2, 1))
            iid.append(ids(q.shape[2], q.shape[3], 10 * (k + 1)))
        iid = np.concatenate(iid)[None]
        co = (iid.shape[1], e.shape[1])
        if co != cu:  # cỡ cố định: OpenVINO xếp sẵn và dùng lại bộ nhớ
            t = time.time()
            rq = cm = None
            md = c.read_model(f"{GOC}/transformer/openvino_model.xml")
            md.reshape({"hidden_states": [1, co[0], 128], "encoder_hidden_states": [1, co[1], 7680], "timestep": [1],
                        "img_ids": [1, co[0], 4], "txt_ids": [1, co[1], 4]})
            cm = c.compile_model(md, "CPU", {"DYNAMIC_QUANTIZATION_GROUP_SIZE": int(os.environ["KLEIN_DQ"])} if os.environ.get("KLEIN_DQ") else {})
            rq = cm.create_infer_request()
            cu = co
            print(f"  vẽ: nạp {time.time() - t:.1f}s cho {co[0]}+{co[1]} mã, {ram()}", flush=True)
        for b in range(buoc):
            t = time.time()
            vao = np.concatenate([x] + them, axis=1).astype(np.float32)
            r = rq.infer({"hidden_states": vao, "encoder_hidden_states": e,
                          "timestep": np.array([sg[b]], np.float32), "img_ids": iid, "txt_ids": tid[None]})[0]
            x = x + np.float32(sg[b + 1] - sg[b]) * r[:, :n]
            print(f"  vẽ: {v['ten']} bước {b + 1}/{buoc} {time.time() - t:.1f}s {ram()}", flush=True)
        np.save(f"{ra}/{v['ten']}.lat.npy", x.transpose(0, 2, 1).reshape(1, 128, h, w))
        print(f"  vẽ: {v['ten']} xong {time.time() - t0:.1f}s", flush=True)


def khau_giai(viec, ra):
    from PIL import Image
    ov, c = core()
    cm = c.compile_model(f"{GOC}/vae_decoder/openvino_model.xml", "CPU")
    m, s = bn()
    for v in viec:
        if os.path.exists(f"{ra}/{v['ten']}.png"):
            continue
        t = time.time()
        z = np.load(f"{ra}/{v['ten']}.lat.npy")
        x = cm({"latent_sample": tach(z * s + m).astype(np.float32)})[0][0]
        im = np.clip((x.transpose(1, 2, 0) + 1) * 127.5, 0, 255).round().astype(np.uint8)
        Image.fromarray(im).save(f"{ra}/{v['ten']}.png")
        print(f"  giải: {v['ten']}.png {time.time() - t:.1f}s", flush=True)


if __name__ == "__main__":
    os.makedirs(NHO, exist_ok=True)
    f, ra = sys.argv[1], sys.argv[2]
    os.makedirs(ra, exist_ok=True)
    viec = json.load(open(f))
    if len(sys.argv) > 3:
        {"chu": khau_chu, "mau": khau_mau, "ve": khau_ve, "giai": khau_giai}[sys.argv[3]](viec, ra)
    else:
        t = time.time()
        for k in ("chu", "mau", "ve", "giai"):
            r = subprocess.run([sys.executable, "-I", os.path.abspath(__file__), f, ra, k])
            if r.returncode:
                sys.exit(f"khâu {k} lỗi {r.returncode}")
        print(f"tất cả {time.time() - t:.1f}s")
