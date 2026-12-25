# lời vẽ 15 vật hộ kiếp (cùng thứ tự với VK trong src/loaikiep.rs), nối vào cuối đợt 66_kiep
import json
DUOI = " Single game item icon for a Chinese xianxia fantasy RPG, detailed digital painting, glossy, crisp clean edges, strong rim light, large in the frame, centered, the whole object inside the frame, isolated on a plain flat light gray background, no shadow, no text, no letters, no border."
VAT = [
    "A short ornate bronze lightning rod pillar with a dragon coiled around it, a sharp golden tip, bright blue electric arcs crackling around the tip.",
    "A round deep blue pearl of frozen water with icy mist swirling inside, held by three small silver claws, frost crystals around its base.",
    "A round pale green jade pearl with a calm spiral of wind frozen inside, wrapped by a thin golden cloud ornament and hung on a silk cord.",
    "A bundle of glowing warm orange magical herbs with small sun shaped blossoms, tied in the middle with a red ribbon.",
    "A heavy tortoise shell shield carved from grey mountain rock, a mountain peak relief in the center, glowing golden cracks, thick bronze rim.",
    "A yellow paper talisman strip standing upright with a red ink drawing of a sword on it, the lower edge melting into blue water drops.",
    "A small round bronze incense burner with three tall burning incense sticks and a calm ribbon of pale blue smoke shaped like a lotus.",
    "Five small triangular silk flags on golden poles fanned out like a hand of cards, colored white, green, blue, red and yellow, golden tassels.",
    "A golden lotus shaped oil lamp with a tall gentle warm flame and a soft halo of light behind it.",
    "A red silk chinese endless knot charm with two white jade beads and long red tassels.",
    "An ornate golden hourglass with glowing violet sand frozen in the middle of falling.",
    "A round yin yang pendant made of white jade and black jade with a golden rim, a knotted cord above and a tassel below.",
    "A golden imperial command plaque with three small crowns carved in relief, dragon shaped frame, violet and gold lightning around it.",
    "A small magical pagoda with three tiers, the lowest tier glowing red, the middle tier glowing blue, the top tier glowing green, golden roof edges.",
    "A rough black primordial stone with deep cracks, a swirling galaxy of violet and blue light shining from inside the cracks.",
]
def viec(): return [{"ten": f"vk{j}_1", "p": v + DUOI, "w": 256, "h": 256, "hat": 1, "buoc": 4} for j, v in enumerate(VAT)]
if __name__ == "__main__":
    f = "/home/claude/ai/hang/66_kiep.json"; a = [x for x in json.load(open(f)) if not x["ten"].startswith("vk")]; json.dump(a + viec(), open(f, "w"), ensure_ascii=False); print(len(a), "+", len(viec()))
