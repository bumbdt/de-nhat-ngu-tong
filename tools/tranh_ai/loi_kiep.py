"""Lời tả tranh cho các loại thiên kiếp, nền đen như loi_chieu.py. dùng: python3 -I loi_kiep.py <ra.json> <hạt> [tên,...]"""
import json, sys
MO = {
    "k_de1": ("a colossal ancient chinese emperor formed entirely of blue white lightning, tall crown and flowing robes, holding a long jian sword upright in front of him, full body, front view, translucent glowing silhouette, crackling sparks", 512, 704),
    "k_de2": ("a colossal ancient chinese empress formed entirely of violet lightning, phoenix crown and long flowing ribbons, floating with open arms, full body, front view, translucent glowing silhouette, crackling sparks", 512, 704),
    "k_de3": ("a colossal ancient warrior king formed entirely of golden lightning, heavy armor, raising a giant war hammer above his head, full body, front view, translucent glowing silhouette, crackling sparks", 512, 704),
    "k_gio": ("a ferocious giant roaring face formed by swirling pale teal storm wind and clouds, seen from the front, hollow glowing eyes, mouth wide open blowing wind", 640, 576),
    "k_ma": ("a sinister shadow demon made of black and violet smoke, glowing crimson eyes, long clawed hands reaching forward, upper body only, front view, purple rim light", 640, 576),
    "k_dao": ("a blooming peach tree with twisting branches, thousands of glowing pink blossoms, small red lanterns hanging, petals falling", 640, 640),
    "k_cat": ("an enormous celestial hourglass filled with flowing golden stars, ornate pale gold frame, seen from the front", 448, 704),
    "k_xoay": ("a gigantic round thundercloud vortex in the sky seen from directly below, dark violet storm clouds spiraling around a bright white hole, thin purple lightning inside the clouds", 640, 640),
    "k_hon": ("a colossal eclipse, a black sun disc with a blazing ring of violet and golden chaotic lightning around it, seen from the front", 640, 640),
    "k_nhan": ("a glowing red thread of fate tied into an ornate chinese knot, soft pink light, floating petals", 512, 576),
}
DUOI = (" Painted game spell effect sprite for a Chinese xianxia fantasy mobile game, glowing magical energy, rich detail, crisp edges, high contrast. "
        "Centered, the whole shape is inside the frame with empty margin on every side. The background is completely pure black, empty, no stars, no floor, no text, no border.")
ks = sys.argv[3].split(",") if len(sys.argv) > 3 else list(MO)
v = [{"ten": f"s_{k}_{sys.argv[2]}", "p": MO[k][0][0].upper() + MO[k][0][1:] + "." + DUOI, "w": MO[k][1], "h": MO[k][2], "hat": int(sys.argv[2]), "buoc": 4, "giu": 1} for k in ks]
json.dump(v, open(sys.argv[1], "w"), ensure_ascii=False, indent=1); print(len(v))
