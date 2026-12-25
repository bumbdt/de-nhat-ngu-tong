"""Lời tả đồ trang trí trong bể và đạo cụ các cảnh. dùng: python3 -I loi_do.py <ra.json> <hạt> tên,tên,..."""
import json, sys
B = {
 "cung": (768, 608, "an underwater dragon palace, wide symmetrical chinese palace with one tall central hall and two smaller side towers, three tiers of deep teal tiled roofs with golden dragon ornaments, red pillars, warm glowing windows, stone steps, pink coral growing at its base, front view"),
 "thap": (448, 656, "an ancient five-tier stone pagoda tower, deep teal tiled roofs with golden edges, warm glowing arched windows, overgrown with moss and hanging vines, mossy stone base, front view"),
 "mon": (704, 544, "an ornate chinese dragon gate with three openings, thick red pillars wrapped by carved golden dragons, deep teal tiled roofs with golden ridge ornaments, mossy stone bases, front view"),
 "cau": (704, 384, "a small arched stone bridge with carved stone railings, old and mossy with small ferns, side view"),
 "tau": (704, 512, "a sunken wooden junk ship wreck, broken masts, one torn sail, holes in the hull with darkness inside, covered with seaweed, barnacles and small corals, side view"),
 "cay": (608, 592, "an ancient sacred world tree, thick twisted trunk with softly glowing teal veins, wide lush emerald canopy with glowing golden fruits, big spreading roots"),
 "nui": (640, 480, "a glittering small mountain made of raw golden rock and golden nuggets, sharp peaks, a few red, green and blue crystals at its foot, scattered gold coins"),
 "ruong": (576, 464, "an open old wooden treasure chest with ornate golden bands and lock, overflowing with gold coins, pearls and gems"),
 "sen": (640, 448, "one large open pink lotus flower with layered translucent petals and a golden glowing heart, resting on two broad green lotus leaves"),
 "so": (512, 432, "an open giant clam shell with wavy pearly pink rims, one big shining white pearl inside"),
 "san": (512, 496, "a bush of branching corals in pink, orange and violet growing on a small mossy rock"),
 "neo": (448, 576, "an old rusty iron ship anchor standing upright, thick old rope wrapped around it, barnacles and a little moss"),
 "sao": (448, 416, "one orange sea star with exactly five thick arms in a regular five-pointed star shape, small pale bumps along each arm, seen from the front"),
 "sui": (448, 448, "a small cone-shaped mossy stone vent with a round open hole at the top glowing soft cyan"),
 "chau": (448, 512, "a glowing blue crystal orb with swirling water light inside, held by an ornate golden stand with dragon claws"),
 "den": (384, 672, "one round red silk chinese lantern with golden caps, glowing warm from inside, long red tassel below, short golden cord above"),
 "sua": (448, 592, "one glowing violet jellyfish, round luminous bell with fine ribs, long soft flowing tentacles hanging straight down"),
 "rong": (448, 704, "a lush clump of tall green seaweed, many long wavy ribbon leaves growing straight upward from one base, some leaves yellow-green at the tips"),
 "da": (560, 400, "a small pile of smooth rounded river stones, gray and brown, patches of soft green moss"),
 "ngai": (608, 480, "a wide golden dragon throne with a red silk cushion and red back panel, carved dragon armrests, standing on two white jade steps, front view"),
 "lodan": (576, 608, "a large ancient bronze alchemy furnace with three thick legs, two big ring handles, domed lid with a red gem on top and three small round holes, carved cloud patterns, a round window in the middle of its belly with orange fire burning inside, front view"),
 "denthan": (640, 448, "an ornate golden magic oil lamp seen from the side, long curved spout pointing to the left, big curved handle on the right, domed lid with a red gem, small colorful gems on its belly"),
 "damo": (608, 480, "one single large rugged boulder of pale neutral gray ore rock, rounded overall shape, chiseled angular facets, deep dark cracks, a few tiny embedded mineral specks, front view"),
 "nhim": (416, 416, "one round black-purple sea urchin with many long sharp violet spikes and two small angry glowing red eyes, front view"),
}
def viec(k, hat):
    w, h, m = B[k]
    p = (f"{m[0].upper()}{m[1:]}. Semi-realistic Chinese xianxia fantasy mobile game item art, detailed digital painting, crisp clean edges, rich detail, strong volumetric light from the upper left, soft cool rim light. "
         "The whole object is inside the frame with empty margin on every side, isolated on a plain flat medium blue-gray background, no ground, no shadow, no text.")
    return {"ten": f"k_{k}_{hat}", "p": p, "w": w, "h": h, "hat": hat, "buoc": 4}
if __name__ == "__main__":
    ks = sys.argv[3].split(",") if len(sys.argv) > 3 else list(B)
    json.dump([viec(k, int(sys.argv[2])) for k in ks], open(sys.argv[1], "w"), ensure_ascii=False, indent=1); print(len(ks))
