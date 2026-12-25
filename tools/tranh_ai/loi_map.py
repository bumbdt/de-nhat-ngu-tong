"""Lời tả bản đồ tông môn: nền núi và mười lăm tòa nhà, thêm rồng vàng 25 vảy. dùng: python3 -I loi_map.py nui|lau|rong <ra.json> <hạt> [tên,...]"""
import json, sys
NUI = ("Very tall vertical game map illustration of a sacred immortal mountain, seen from the front and slightly above. A long white stone staircase climbs through the exact center of the picture, "
       "from a calm turquoise lake with lotus leaves at the very bottom up to a flat round summit plateau near the top. On the left and on the right of the staircase are five wide empty flat terraces of soft green grass, "
       "stacked one above another like giant steps, each with a low rocky cliff edge, small pine trees and pink blossom trees at the outer edges, two thin waterfalls. Above the summit a pale blue sky with soft misty mountains far away. "
       "Nothing is built on the terraces, they are empty. No buildings, no houses, no gates, no people, no animals, no text, no frame. Chinese xianxia fantasy, detailed hand-painted concept art, bright clear morning light, clean readable shapes.")
LAU = {
 "phi": (560, 608, "an ascension altar: a round white jade platform with steps, two tall carved dragon pillars holding a huge upright golden ring filled with soft golden light, small floating crystals around it"),
 "tang": (528, 592, "a three-storey library pavilion with deep teal tiled roofs, golden ridge ornaments, red pillars, warm glowing windows full of books, long blue silk scroll banners hanging in front, stone steps"),
 "deba": (576, 560, "a dark imposing overlord palace hall built of black stone, heavy black tiled roofs with golden dragon ridges, tall dark red banners, two fire braziers beside a wide stairway"),
 "chinh": (672, 608, "the grand main hall of an immortal sect, wide building with two golden tiled roofs one above the other, red pillars, glowing windows, a golden carp statue on the roof ridge, broad white marble stairs with stone railings"),
 "dan": (576, 528, "an alchemy house with dark red tiled roofs and glowing round windows, one large bronze furnace with three legs standing beside it, gourds and dried herbs hanging under the eaves"),
 "thap": (432, 704, "a tall slender seven-tier trial tower of pale stone with deep teal tiled roofs, golden bells at the corners, glowing blue runes on the walls, a glowing blue crystal on its top"),
 "khi": (576, 528, "a weapon forge hall with dark blue tiled roofs, wide open front with a glowing orange furnace fire inside, anvil and hammer in front, a rack of swords, a brick chimney at the right"),
 "vuon": (640, 480, "a small spirit herb garden with neat rows of glowing green and purple herbs and red mushrooms behind a low bamboo fence, a small wooden pavilion with green tiled roof at the back"),
 "dong": (560, 528, "a cave dwelling inside a rounded mossy rock hill, a round stone doorway filled with soft teal light, two stone lanterns, hanging vines, small ferns and blue crystals"),
 "thuong": (608, 544, "a busy two-storey merchant guild house with red tiled roofs, striped red and white awnings, strings of small round lanterns, crates of silk, vases and fruit in front, a golden coin ornament above the door"),
 "hoi": (576, 528, "an open round festival pavilion with pink and violet tiled roof, flowing silk ribbons between the pillars, many round red lanterns, a big red drum on the round stone stage"),
 "tien": (560, 528, "a solid stone bank house with golden tiled roof, thick round vault door with a large golden coin emblem, two stone lion statues, a small open chest of gold coins on the steps"),
 "cong": (576, 528, "an adventure portal gate: a massive stone arch with teal tiled roof and red pillars, inside the arch a swirling bright blue magic portal, two stone guardian statues at the sides"),
 "tuyen": (608, 512, "a sacred hot spring pool of glowing turquoise water surrounded by smooth rocks, a small waterfall over the rocks at the back, light steam, pink lotus flowers, a tiny wooden pavilion with teal roof at the left"),
 "mo": (576, 528, "a mine entrance in a rugged gray rock hill, sturdy wooden support beams, a hanging lantern, a wooden mine cart full of glowing blue and violet crystals on short rails, big crystals growing from the rock"),
}
# mấy tòa đứng giữa bậc thang phải cân đối, nhìn thẳng
THANG = {
 "chinh": "the grand main hall of an immortal sect, one wide symmetrical building with two golden tiled roofs one above the other, red pillars, warm glowing windows, a golden carp statue in the middle of the roof ridge, broad white marble stairs in the middle with stone railings",
 "phi": "an ascension altar: a round white jade platform with steps, two tall carved white dragon pillars at the left and right, between them one huge complete closed golden ring standing upright, filled with soft golden light, small floating crystals around it",
 "khi": "a weapon forge hall, one symmetrical building with dark blue tiled roofs, wide open front with a glowing orange furnace fire inside, an anvil and crossed swords in front, a brick chimney behind",
 "hoi": "an open round festival pavilion with pink and violet tiled roof, flowing silk ribbons between the pillars, many round red lanterns, one big red drum in the middle of the round stone stage",
 "cong": "an adventure portal gate: one massive symmetrical stone arch with teal tiled roof and red pillars, inside the arch a swirling bright blue magic portal, two stone guardian lion statues at the sides, a few steps in front",
}
RONG = {
 "daurong": (704, 576, "the head and neck of a majestic golden chinese dragon seen from the side, facing left, long flowing golden mane and whiskers, branching antlers, bright amber eye, open mouth with teeth, scales individually painted; the neck ends cleanly at the right edge of the shape"),
 "duoirong": (576, 448, "only the tail end of a golden chinese dragon, a curved tapering scaly tail with a large flame-shaped golden fin tuft at its tip pointing right, nothing else"),
 "thanrong": (768, 288, "one straight horizontal section of a golden chinese dragon body seen from the side, the same thickness from the left end to the right end like a thick pipe, every golden scale individually painted, a row of flame-shaped golden back fins along the top edge, a pale ivory ribbed belly along the bottom edge, no head, no tail, no legs"),
 "lan": (448, 448, "one single large dragon scale shaped like a rounded shield, polished gold with fine engraved ridges and a warm inner glow, front view"),
}
CUOI = "Semi-realistic Chinese xianxia fantasy mobile game {}, detailed digital painting, crisp clean edges, rich detail, strong volumetric light from the upper left, soft cool rim light. The whole object is inside the frame with empty margin on every side, isolated on a plain flat medium blue-gray background, no {}, no shadow, no people, no text."
def viec(loai, k, hat):
    if loai == "nui": return {"ten": f"m_nui_{hat}", "p": NUI, "w": 512, "h": 1456, "hat": hat, "buoc": 4, "giu": 1}
    w, h, m = (RONG if loai == "rong" else LAU)[k]; thang = loai == "thang"; m = THANG[k] if thang else m; loai = "lau" if thang else loai
    return {"ten": f"{'l' if loai == 'lau' else 'g'}_{k}_{hat}", "p": f"{m[0].upper()}{m[1:]}. " + ((("Perfectly symmetrical straight front view, facing the viewer, not isometric, not rotated. " if thang else "Seen from the front and slightly from above. ") + CUOI.format("building art", "ground")) if loai == "lau" else CUOI.format("art", "background")), "w": w, "h": h, "hat": hat, "buoc": 4}
if __name__ == "__main__":
    loai, ra, hat = sys.argv[1], sys.argv[2], sys.argv[3]
    if loai == "nui": V = [viec("nui", "", int(x)) for x in hat.split(",")]
    else: V = [viec(loai, k, int(hat)) for k in (sys.argv[4].split(",") if len(sys.argv) > 4 else (LAU if loai == "lau" else THANG if loai == "thang" else RONG))]
    json.dump(V, open(ra, "w"), ensure_ascii=False, indent=1); print(len(V))
