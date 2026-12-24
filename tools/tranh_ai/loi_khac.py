"""Lời tả hình người (hóa hình) và phong cảnh 25 vùng, 5 kiểu bể. dùng: python3 -I loi_khac.py nguoi|nen|be <ra.json> <hạt> tên,..."""
import json, sys
VAI = {
 "tuong": "war general in ornate silver and gold scale armor with a flowing white cape, holding a long silver spear upright",
 "su": "wise strategist in layered white and gold scholar robes, holding a large white feather fan in front of the chest",
 "tran": "formation master in elegant black and gold robes with rune embroidery, one hand raised with a small floating golden rune disc above the palm",
 "sat": "masked assassin in sleek black leather with silver buckles, a black mask covering the lower face, a curved silver dagger in each hand",
 "ve": "royal guardian in heavy silver plate armor with gold trim, holding a large round silver shield and a broad sword",
}
def nguoi(k, hat):
    v, g = k.split("_")
    ai = "handsome young man" if g == "0" else "beautiful young woman"
    p = (f"Full body of a merfolk immortal, a {ai}, {VAI[v]}. Human upper body, and from the waist down one long powerful fish tail instead of legs, curving gracefully, with a wide silky tail fin. "
         "The long flowing hair is rich ruby red. The fish tail, its fins and the small fins behind the ears are translucent sapphire blue with every scale individually painted. The clothing has no red and no blue. "
         "Three-quarter view facing left, calm heroic expression, floating in the water. Semi-realistic Chinese xianxia fantasy mobile game character art, detailed digital painting, crisp clean edges, "
         "strong volumetric light from the upper left, soft shadows, subtle rim light. The whole figure is inside the frame with empty margin on every side, isolated on a plain flat light gray background, no shadow, no text.")
    return {"ten": f"n_{k}_{hat}", "p": p, "w": 672, "h": 864, "hat": hat, "buoc": 4}
NEN = {
 1: "a clear mountain stream bed, smooth mossy river stones, old wooden bridge posts, water lilies floating above, bright morning sun rays, fresh green and turquoise palette",
 2: "a murky dark swamp under water, twisted black tree roots, hanging vines, drifting reeds, faint sickly green light from above, dark teal palette",
 3: "an ancient giant kelp forest inside a drowned valley, colossal twisting kelp trunks like old trees with moss and glowing spores, a ruined stone lantern and a broken carved gate far away, emerald and jade palette",
 4: "a deep blood-red sea trench, jagged crimson cliffs, glowing red mineral veins, faint lava light from cracks, drifting red particles, dark red and black palette",
 5: "a misty lavender sea where a dreamlike pagoda city with glowing lanterns floats in the fog, pearl shells on the sand, violet and soft pink palette",
 6: "a frozen abyss, giant ice pillars and crystal arches, snow-like particles, cold pale blue light from above, ice crystals on the floor, white and blue palette",
 7: "an underwater graveyard of ancient sages, rows of tall stone steles and broken statues covered in moss, pale teal ghost lights, dark green-gray palette",
 8: "stormy dark waters with lightning veins frozen in black crystal rocks, electric blue glow, swirling silt, indigo and electric cyan palette",
 9: "a sunken golden dragon palace, giant golden pillars carved with coiling dragons, warm amber light, treasure-like tiles on the floor, gold and deep blue palette",
 10: "the foot of a colossal waterfall seen from under water, a huge ornate golden gate glowing high above in the light, white foam and bubbles, blue and gold palette",
 11: "an endless unnamed cosmic ocean, glowing nebula clouds dissolved in the water, giant ancient whale bones far away, deep indigo and teal palette",
 12: "a narrow jade-green underwater gorge with nine dark cave entrances and giant weathered snake statues, thin light beams, green palette",
 13: "a sunken pirate ship and scattered treasure chests beside a colorful coral reef, warm sun rays, turquoise and orange palette",
 14: "a river of stars flowing through the sky, floating rocks with pink blossom trees, glittering star dust, violet, blue and pink palette",
 15: "a dried-up seabed desert, golden sand dunes, giant spiral shells and fish skeletons half buried, dusty light beams, sand gold and pale turquoise palette",
 16: "a path of floating stone slabs above a sea of clouds, giant statues of sages in the distance, golden morning light, cream and gold palette",
 17: "an ancient drowned jungle temple with a circle of giant carved wooden totem pillars covered in moss, fireflies, green and warm orange palette",
 18: "a dark night ocean before a gigantic closed stone gate, only a thin silver moon glow, deep navy and silver palette",
 19: "the courtyard of a ruined celestial palace, broken white marble pillars, a clean swept stone floor, falling petals, soft gray, white and pale gold palette",
 20: "a crimson underwater palace hall with red silk curtains, glowing red spring pools and jellyfish-shaped lamps, crimson and dark gold palette",
 21: "the slope of a giant sacred green mountain under calm clear water, blossoming trees, small waterfalls, a tiny shrine far away, serene green and soft pink palette",
 22: "a boundless sea of golden clouds at sunrise, floating islands with small pavilions, golden and light blue palette",
 23: "a vast silent circular altar of dark stone with ancient glowing runes and a single luminous drop of water hovering far away in the center, black, silver and cyan palette",
 24: "a pitch-dark abyss with shattered floating rocks and dim violet glows like distant eyes, faint purple mist, black and violet palette",
 25: "the bottom of the world, a colossal whirlpool of dark water in the distance with burning embers and a faint golden light in its center, black, orange and gold palette",
}
BE = {
 "bich": "a serene clear lagoon with rounded rocks covered in soft moss, colorful corals and sea grass at the sides, a distant sunken pagoda, bright sun rays, turquoise palette",
 "hoang": "an underwater lagoon at sunset, warm orange and rose light rays, dark coral silhouettes at the sides, a distant sunken gate, orange and plum palette",
 "dem": "an underwater lagoon at night, moon rays, glowing blue plankton and luminous corals at the sides, a distant sunken palace, navy and cyan palette",
 "tien": "a celestial underwater garden, white jade rocks, glowing lotus and pearl shells at the sides, a distant floating pavilion, mint, white and gold palette",
 "rung": "an underwater forest of ancient roots and tall sea grass at the sides, glowing green spores, a distant moss-covered archway, deep green palette",
}
def nen(k, hat, tu, dau):
    p = (f"Tall vertical scenery background for a mobile game, {tu}. Chinese xianxia fantasy, detailed hand-painted concept art, atmospheric depth, soft misty distance, "
         "large calm open area in the middle and upper part, the ground only at the very bottom, details mostly at the left and right edges. No creatures, no fish, no people, no text, no frame.")
    return {"ten": f"{dau}_{k}_{hat}", "p": p, "w": 576, "h": 1024, "hat": hat, "buoc": 4, "giu": 1}
loai, ra, hat, ks = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4].split(",")
V = [nguoi(k, hat) if loai == "nguoi" else nen(k, hat, NEN[int(k)], "v") if loai == "nen" else nen(k, hat, BE[k], "t") for k in ks]
json.dump(V, open(ra, "w"), ensure_ascii=False, indent=1); print(len(V))
