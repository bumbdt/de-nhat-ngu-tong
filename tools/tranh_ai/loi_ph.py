"""Lời tả pháp tướng sau lưng cá theo phẩm (Hoàng, Đế, Tổ, Tiên), đại trận và hào quang tiên tổ. Nền đen tuyền, giữa rỗng để con cá đứng vào.
dùng: python3 -I loi_ph.py <ra.json> <hạt> [tên,tên,...]"""
import json, sys

MO = {
    "ph3": ("a perfectly circular golden halo wheel seen straight from the front, wide ornate gold ring engraved with dragon scales and clouds, short radiating golden light rays all around, the middle of the ring is a large empty black hole", 640, 640),
    "ph4": ("two chinese imperial dragons made of crimson and golden fire biting each other's tail and forming one perfect circle, seen straight from the front, flames licking outward, the middle of the circle is a large empty black hole", 640, 640),
    "ph5": ("an ancient cosmic ring seen straight from the front, violet and indigo nebula clouds with bright stars and glowing silver ancient runes orbiting in a perfect circle, thin planetary rings, the middle is a large empty black hole", 640, 640),
    "ph6": ("a divine celestial mandala halo seen straight from the front, a perfect circle of white lotus petals and white jade feathers with soft rainbow light, pearls and floating silk ribbons, the middle is a large empty black hole", 640, 640),
    "daitran": ("a giant circular magic formation seen straight from above, concentric rings of glowing golden white chinese runes and trigrams, eight small crystal pillars standing evenly on the outer ring, fine geometric lines, dark center", 704, 704),
    "tientu": ("a majestic heavenly gate made of white jade and gold floating above glowing golden clouds, tall chinese paifang gate, bright holy light pouring out between its pillars, front view", 640, 640),
}
DUOI = (" Painted game spell effect sprite for a Chinese xianxia fantasy mobile game, glowing magical energy, rich detail, crisp edges, high contrast. "
        "Centered, the whole shape is inside the frame with empty margin on every side. The background is completely pure black, empty, no stars, no floor, no text, no border.")


def viec(k, hat):
    p, w, h = MO[k]
    return {"ten": f"s_{k}_{hat}", "p": p[0].upper() + p[1:] + "." + DUOI, "w": w, "h": h, "hat": hat, "buoc": 4, "giu": 1}


if __name__ == "__main__":
    ks = sys.argv[3].split(",") if len(sys.argv) > 3 else list(MO)
    v = [viec(k, int(sys.argv[2])) for k in ks]
    json.dump(v, open(sys.argv[1], "w"), ensure_ascii=False, indent=1)
    print(len(v), "việc,", round(sum(x["w"] * x["h"] for x in v) / 1e6, 1), "triệu điểm ảnh")
