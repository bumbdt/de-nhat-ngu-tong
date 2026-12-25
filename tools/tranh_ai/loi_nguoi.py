"""Lời tả hình người khi cá hóa hình: 5 vai trò, nam và nữ. Đỏ ngọc là chỗ nhuộm màu thân cá, xanh lam là chỗ nhuộm màu vây. dùng: python3 -I loi_nguoi.py <ra.json> <hạt> [tuong_0,su_1,...]"""
import json, sys
VAI = {
 "tuong": ("a heroic war general", "ornate silver and gold scale armor over long ruby red robes, a wide flowing ruby red cape, holding a long silver spear upright in one hand", "black hair in a high ponytail with a gold crown hairpin"),
 "su": ("a calm wise strategist", "layered white and gold scholar robes with wide sleeves and long ruby red outer robe with golden cloud embroidery, holding a large white feather fan in front of the chest", "long loose silver white hair with a jade hairpin"),
 "tran": ("a mysterious formation master", "elegant ruby red robes with black and gold rune embroidery and a black sash, one hand raised with a small floating golden rune disc glowing above the palm", "long black hair half tied up with golden ornaments"),
 "sat": ("a cold swift assassin", "sleek black leather armor with silver buckles, a long torn ruby red scarf and ruby red waist cloth flying behind, a black mask covering the lower face, one curved silver dagger in each hand", "short messy dark hair with a long thin braid"),
 "ve": ("a steadfast royal guardian", "heavy silver plate armor with gold trim, a ruby red half cape and long ruby red battle skirt, holding a large round silver shield with a carp emblem and a broad straight sword", "dark brown hair tied back with a silver headband"),
}
def viec(k, hat):
    v, g = k.split("_"); ai, ao, toc = VAI[v]; nguoi = "handsome young man" if g == "0" else "beautiful young woman"; cua = "his" if g == "0" else "her"
    p = (f"Full body of {ai}, an immortal cultivator who is a carp spirit in human form, a {nguoi}, {toc}, wearing {ao}. Koi fish scale pattern on the ruby red cloth. "
         f"Long translucent sapphire blue silk ribbons shaped like flowing fish fins float behind {cua} back, and small sapphire blue fins grow behind the ears. Nothing else is red or blue. "
         f"Hovering in the air with a graceful heroic pose, robes and ribbons flowing, both feet visible, three-quarter view facing left. Semi-realistic Chinese xianxia fantasy mobile game character art, detailed digital painting, "
         "crisp clean edges, beautiful face, correct hands, strong volumetric light from the upper left, soft shadows, subtle rim light. The whole figure from head to toe is inside the frame with empty margin on every side, isolated on a plain flat light gray background, no shadow, no text.")
    return {"ten": f"h_{k}_{hat}", "p": p, "w": 672, "h": 896, "hat": hat, "buoc": 4}
if __name__ == "__main__":
    ks = sys.argv[3].split(",") if len(sys.argv) > 3 else [f"{v}_{g}" for v in VAI for g in (0, 1)]
    json.dump([viec(k, int(sys.argv[2])) for k in ks], open(sys.argv[1], "w"), ensure_ascii=False, indent=1); print(len(ks))
