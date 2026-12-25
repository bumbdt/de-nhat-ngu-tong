"""Lời tả 42 biểu tượng pháp bảo (6 loại x 7 phẩm), nền xám rồi tách nền. dùng: python3 -I loi_pb.py <ra.json> <hạt> [eq00,...]"""
import json, sys
LOAI = [
    "a flying jian sword with an ornate guard and a silk tassel, placed diagonally with the tip at the upper right",
    "a breastplate of overlapping fish scales with shoulder guards, front view",
    "a round spirit orb held by an ornate dragon claw setting, energy swirling inside the orb",
    "a flowing cape with cloud patterns, a high collar and a brooch, spread as if blown by the wind, front view",
    "an ancient chinese noble crown with a hairpin and a jade bead, three-quarter view",
    "a round carved pendant showing two carp circling each other, hanging from a knotted silk cord with a long tassel",
]
PHAM = [
    "made of plain worn iron and simple gray cloth, humble and dull, no glow",
    "made of carved green jade and bronze, soft green glow",
    "made of polished silver with blue sapphire inlays, bright blue glow",
    "made of ornate gold with amber gems, warm golden glow",
    "made of royal purple crystal and dark gold filigree, strong violet glow",
    "made of ancient crimson metal with burning ruby runes, fiery red glow and embers",
    "made of radiant white platinum and gold with rainbow light, divine halo, tiny stars around it",
]
DUOI = ". Single game item icon for a Chinese xianxia fantasy RPG, detailed digital painting, glossy, crisp clean edges, strong rim light, large in the frame, centered, the whole object inside the frame, isolated on a plain flat light gray background, no shadow, no text, no border."
v = []
for i, l in enumerate(LOAI):
    for r, q in enumerate(PHAM):
        v.append({"ten": f"eq{i}{r}_{sys.argv[2]}", "p": l[0].upper() + l[1:] + ", " + q + DUOI, "w": 256, "h": 256, "hat": int(sys.argv[2]) + i, "buoc": 4})
if len(sys.argv) > 3: v = [x for x in v if x["ten"].rsplit("_", 1)[0] in sys.argv[3].split(",")]
json.dump(v, open(sys.argv[1], "w"), ensure_ascii=False, indent=1); print(len(v))
