"""Lời tả cá mập đầu búa (vẽ lại ở bản 1.23.0): python3 -I loi_bua.py <ra.json>"""
import json, sys
DUOI = (" Its head and body are rich ruby red with skin individually painted and shaded, its fins and tail are translucent sapphire blue with fine glowing rays, its belly is pearl white, "
        "each eye is black with a bright white glint. Semi-realistic Chinese xianxia fantasy mobile game creature art, detailed digital painting, crisp clean edges, strong volumetric light from the upper left, "
        "deep soft shadows, glossy highlights, subtle rim light. The whole creature is inside the frame with empty margin on every side, isolated on a plain flat light gray background, no shadow, no text.")
P = [
    "A hammerhead shark swimming to the left, seen from the front left and slightly above, three-quarter view. The most striking feature is its head: a wide flat horizontal bar like the head of a sledgehammer, much wider than the body, with one round eye at each far end of the bar. Behind the hammer head a muscular torpedo body, a very tall sickle dorsal fin, wing-like pectoral fins and a crescent tail pointing to the right." + DUOI,
    "A great hammerhead shark, three-quarter view from above, its body points to the left. The head has the shape of a giant letter T: a broad thick rectangular plate stretching far out to both sides, both eyes sit on the two outer tips of the plate. Long muscular body, tall curved dorsal fin, big crescent tail on the right side." + DUOI,
]
v = [{"ten": f"bua{i}_{h}", "p": p, "w": 736, "h": 448, "hat": h, "buoc": 4} for h in (3, 8, 21) for i, p in enumerate(P)]
json.dump(v, open(sys.argv[1], "w"), ensure_ascii=False, indent=1); print(len(v))
