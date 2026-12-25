"""Lời tả hình chiêu thức: vẽ trên nền đen tuyền, lúc đóng gói lấy độ sáng làm độ đậm (chieu.py).
dùng: python3 -I loi_chieu.py <ra.json> <hạt> [tên,tên,...]"""
import json, sys

# tên: (lời tả, rộng, cao)
MO = {
    # kim
    "kiem": ("one single giant celestial jian sword made of golden light, standing perfectly vertical with the tip pointing straight down, ornate golden guard, glowing runes along the blade, small sparks around the blade", 448, 704),
    "kiemtran": ("a mandala made of sixteen golden glowing swords arranged in a perfect circle, all blades pointing outward from the center, seen straight from the front, thin golden magic circles between them", 640, 640),
    "tram": ("one huge crescent moon shaped sword energy slash, thin sharp white core and golden glowing edge, the crescent bulges to the right, trailing wisps of golden light on the left side", 512, 640),
    "trao": ("three huge parallel diagonal claw slash marks tearing through the darkness, white hot core with golden glowing edges and flying sparks", 576, 576),
    "quyen": ("a gigantic fist made of golden energy flying toward the right, side view, streaks of light trailing behind it to the left", 704, 512),
    "chuong": ("a gigantic open palm made of golden light seen from the front, five fingers together pointing up, buddhist wheel symbol glowing in the center of the palm", 512, 640),
    "riu": ("a colossal ancient primordial battle axe of golden light, huge curved blade on the left, carved handle, cracks of white light around the blade", 640, 640),
    # tho
    "an": ("a giant square ancient chinese imperial seal carved from amber stone with a small mountain sculpted on top, glowing golden lines, seen from slightly below, dust and light falling from it", 576, 640),
    "nui": ("a floating jagged mountain peak of brown rock with glowing amber cracks, narrow at the bottom and broken off, dust falling from it", 576, 640),
    "gai": ("a cluster of tall sharp stone spikes bursting upward from the ground, brown rock with glowing amber edges, dust and small stones flying", 704, 512),
    "giap": ("a round shield formation shaped like a black tortoise shell made of hexagonal amber light plates, seen straight from the front, glowing rim", 576, 576),
    "chuongvang": ("a giant translucent golden temple bell, seen from the front, carved with buddhist patterns, glowing softly", 512, 640),
    # moc
    "dang": ("thick twisting green magical vines with thorns and glowing leaves growing upward from the ground and curling inward at the top", 576, 640),
    "sen": ("one large blooming lotus flower made of jade green and white light, seen from slightly above, glowing petals, small light particles rising", 640, 576),
    "cay": ("a sacred ancient world tree made of green and golden light, wide crown, glowing leaves, visible roots", 640, 640),
    "la": ("a swirling ring of glowing green leaves and pale petals blown by wind, seen from the front, empty center", 576, 576),
    "docvu": ("a cloud of poisonous green mist forming a ghostly skull face, wisps and bubbles", 576, 576),
    "loilong": ("a chinese dragon made entirely of blue white lightning, long serpentine body, flying toward the right, side view, mouth open, sparks", 832, 448),
    "trongloi": ("a ring of eight glowing thunder drums connected by an arc of blue white lightning, seen from the front, empty center", 640, 640),
    # thuy
    "song": ("a giant curling ocean wave moving toward the right, side view, deep blue water with bright white foam and spray", 768, 512),
    "bang": ("a large cluster of sharp ice crystals growing upward from the ground, translucent pale blue with white glints, frost mist around the base", 576, 640),
    "tuyet": ("one perfect ornate giant snowflake crystal seen from the front, pale blue and white light", 576, 576),
    "thuylong": ("a chinese dragon made entirely of flowing blue water, long serpentine body, flying toward the right, side view, mouth open, splashes", 832, 448),
    "nguyet": ("a huge full moon with a cold blue halo and thin mist drifting across it", 576, 576),
    "xoay": ("a round whirlpool of glowing blue water seen from directly above, spiral foam arms, dark center", 576, 576),
    # hoa
    "hoalien": ("one large blooming lotus flower made of crimson fire, seen from slightly above, flame petals, embers rising", 640, 576),
    "phuong": ("a majestic phoenix made entirely of fire, wings spread wide, flying toward the right, long flaming tail feathers", 768, 576),
    "hoalong": ("a chinese dragon made entirely of orange fire, long serpentine body, flying toward the right, side view, mouth open, embers", 832, 448),
    "thienthach": ("one single flaming meteor falling down to the lower right, glowing molten rock at the front, long fire tail toward the upper left", 640, 640),
    "matroi": ("a blazing golden sun with a three-legged crow silhouette inside its bright disc, long flame rays around the disc", 640, 640),
    "lohong": ("an ancient bronze ding cauldron furnace blazing with golden fire, flames bursting out of the top, seen from the front", 576, 640),
    # chung
    "thaicuc": ("a glowing yin yang wheel, half white light and half deep blue energy, thin golden rim, seen straight from the front", 576, 576),
    "batquai": ("a glowing golden bagua array, octagonal magic circle with trigram lines, seen straight from the front", 640, 640),
    "mat": ("one single giant divine vertical eye opened in the sky, golden iris with glowing rings, surrounded by a ring of swirling dark clouds with thin lightning", 704, 576),
    "dongho": ("an ancient celestial astrolabe clock wheel made of pale blue light, nested golden rings and long hands, seen straight from the front", 640, 640),
    "phu": ("one tall narrow rectangular sheet of old yellow paper standing upright, a taoist paper talisman, bold red ink brush symbols painted down the middle and a red square seal at the bottom, straight paper edges with small golden flames licking the border, flat front view", 448, 704),
    "huyet": ("a swirling vortex of crimson blood energy with a dark red moon in the center", 576, 576),
    "mieng": ("the gigantic open maw of the mythical beast taotie seen from the front, rows of huge fangs, purple and crimson energy glowing deep in the throat", 640, 576),
    "ho": ("the roaring head of a white tiger made of white and silver light, seen from the side facing right, sharp fangs, flowing energy mane", 704, 576),
    "rong": ("an azure dragon made of teal and emerald light, coiled serpentine body, facing right, antlers and whiskers, clouds around it", 768, 576),
    "quy": ("the mythical black tortoise xuanwu with a snake coiled around its shell, made of dark teal and amber light, facing right", 768, 576),
    "lan": ("a noble qilin made of golden light, running toward the right, flame mane, hooves on small clouds", 768, 576),
    "con": ("the giant mythical bird peng with wings spread, made of deep blue starlight and wind, diving toward the right", 768, 576),
    "tho": ("a graceful jade rabbit made of white moonlight, standing on hind legs with a small mortar and pestle, soft glow", 512, 640),
    "guong": ("an ancient round bronze mirror with a glowing water surface, ornate cloud frame, seen straight from the front", 576, 576),
    "xich": ("heavy chains made of golden light crossing each other in an X shape, a glowing lock seal at the center", 640, 640),
    "canh": ("a pair of large feathered wings made of pale teal light spread wide symmetrically, seen straight from the front, empty center", 704, 512),
    "gio": ("a tall tornado made of pale teal wind and dust, spiral bands, wide at the top and narrow at the bottom", 512, 704),
    "lua": ("a wide roaring cone of dragon breath fire blowing toward the right, side view, bright yellow core at the left, orange flames spreading at the right, embers", 768, 512),
    "tia": ("a piercing horizontal beam of white golden light shooting toward the right, a bright eight-pointed star burst at its left end, thin spiral light around the beam", 768, 448),
    "tim": ("a crystal heart-shaped droplet of crimson blood light with radiant glow", 512, 512),
    "no": ("a spherical explosion of golden and orange energy, shockwave ring, bright white center, rays and debris", 640, 640),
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
