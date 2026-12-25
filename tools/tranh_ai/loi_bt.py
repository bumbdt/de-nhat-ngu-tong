# biểu tượng mới: xếp trận, đại trận, tiên tổ (hộp quà tiên giới), cờ vị diện
import json
DUOI = " Single game item icon for a Chinese xianxia fantasy RPG, detailed digital painting, glossy, crisp clean edges, strong rim light, large in the frame, centered, the whole object inside the frame, isolated on a plain flat light gray background, no shadow, no text, no letters, no border."
VAT = {"xtr": "Three small ancient chinese war banners standing together in a triangle formation, red, blue and gold cloth with golden tassels, a glowing golden circle under them.",
       "dtr": "A round golden formation disc with a glowing jade center and four big crystals, green, blue, violet and gold, standing on its rim, soft light rising from the disc.",
       "tto": "A golden jade tablet shaped like a small heavenly gate, white clouds around its base, a bright holy star shining in the middle."}
json.dump([{"ten": f"{k}_{h}", "p": v + DUOI, "w": 256, "h": 256, "hat": h, "buoc": 4} for k, v in VAT.items() for h in (1, 2)], open("/home/claude/ai/hang/71_bt.json", "w"), ensure_ascii=False)
