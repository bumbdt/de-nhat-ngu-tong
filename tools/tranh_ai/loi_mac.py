"""Mặc thêm đồ cho hình người: sửa theo tranh gốc (klein nhận ảnh mẫu). dùng: python3 -I loi_mac.py <ra.json> <hạt> <kiểu a|b> ten,ten"""
import json, sys
from PIL import Image
G = "/home/claude/goc/nguoi/"
CAM = {"tuong": "the long silver spear", "su": "the white feather fan", "tran": "the raised hand", "sat": "the two curved daggers, the black face mask", "ve": "the round carp shield and the sword"}
KIEU = {
 "b": ("a magnificent divine silver dragon-scale cuirass on the chest with huge layered winged silver shoulder plates with gold dragon ornaments, a tall magnificent white jade and gold phoenix crown on top of the head, and a large ornate green jade pendant with golden rings and a long golden tassel hanging from the belt at the front", "The robe, the skirt, the cape and the blue silk ribbons stay unchanged."),
 "c": ("a grand imperial immortal outer robe of thick ruby red silk, worn open over the current clothes, with very wide golden cloud and dragon embroidery bands along every edge, very large flowing sleeves, a high collar, and a long dramatic ruby red train with golden clouds billowing far behind and around the legs", "No crown, no new armor. The hair stays unchanged.")}
def viec(k, hat, kieu):
    v, g = k.split("_"); im = Image.open(G + k + ".webp").convert("RGBA"); n = Image.new("RGBA", im.size, (208, 208, 210, 255)); n.alpha_composite(im); n = n.convert("RGB"); w, h = 672, 896
    assert n.size == (w, h), n.size
    n.save(f"/home/claude/ai/mac/{k}.png"); cua = "his" if g == "0" else "her"
    p = (f"Keep exactly the same person, same face, same hair, same pose, same hands, same position and same size in the frame, and keep {CAM[v]} unchanged. Dress {'him' if g == '0' else 'her'} in extra equipment worn over the current clothes: {KIEU[kieu][0]}. {KIEU[kieu][1]} "
         f"{cua.capitalize()} face, hands and feet stay visible and unchanged. Same semi-realistic Chinese xianxia fantasy mobile game painting style, same light from the upper left, plain flat light gray background, no text.")
    return {"ten": f"mac_{kieu}_{k}_{hat}", "p": p, "w": w, "h": h, "hat": hat, "buoc": 4, "anh": [f"/home/claude/ai/mac/{k}.png"]}
if __name__ == "__main__":
    json.dump([viec(k, int(sys.argv[2]), sys.argv[3]) for k in sys.argv[4].split(",")], open(sys.argv[1], "w"), ensure_ascii=False, indent=1)
