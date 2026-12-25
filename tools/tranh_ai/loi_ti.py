# hai biểu tượng của thiên y: cuộn Thiên Ti và tấm áo
import json
DUOI = " Single game item icon for a Chinese xianxia fantasy RPG, detailed digital painting, glossy, crisp clean edges, strong rim light, large in the frame, centered, the whole object inside the frame, isolated on a plain flat light gray background, no shadow, no text, no letters, no border."
VAT = {"ti": "A wooden spool wound with glowing golden celestial silk thread, one loose shimmering strand floating in a curl, tiny sparkles.", "ao": "A folded magical silk robe with flowing blue and violet starry fabric and golden trim, a glowing jade clasp in the middle."}
json.dump([{"ten": f"{k}_{h}", "p": v + DUOI, "w": 256, "h": 256, "hat": h, "buoc": 4} for k, v in VAT.items() for h in (1, 2)], open("/home/claude/ai/hang/68_ti.json", "w"), ensure_ascii=False)
