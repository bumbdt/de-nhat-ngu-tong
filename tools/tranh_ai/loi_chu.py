"""Lời tả mười chủ vị diện của Đế Bá nghiệp (bản 1.28.0). dùng: python3 -I loi_chu.py <ra.json> <hạt> [c1,c2,...]"""
import json, sys
B = {
 "c1": (768, 832, "an elderly carp river lord, a humanoid emerald green carp with a round belly standing upright, long white whiskers and bushy white eyebrows, kind sleepy eyes, wearing layered jade green river magistrate robes with wave embroidery and a black ancient chinese official hat, holding a steaming clay teapot in one hand and a long white jade tablet in the other"),
 "c2": (832, 832, "a desert eel warlord rising out of a mound of red sand, long muscular crimson serpentine body with cracked dry scales and a row of spikes along the back, two strong arms holding twin curved sabers, rusty bronze shoulder armor and a torn red scarf, an empty water gourd hanging from his belt, parched fierce grin, glowing orange eyes"),
 "c3": (896, 736, "a gigantic deep sea anglerfish queen, dark violet black skin covered with hundreds of tiny glowing blue spots like a starry night sky, huge jaws with long translucent needle teeth, an ornate glowing golden palace lantern hanging from a long curved antenna on her forehead, shy gloomy pale eyes, ragged flowing fins like black silk"),
 "c4": (736, 896, "a lonely swordfish sword master, tall slender humanoid with the head of a silver blue swordfish whose long straight bill shines like a sword blade, a tall blue sail fin rising behind his back, flowing white and steel blue swordsman robes, one hand on the hilt of a long sword, seven thin glowing flying swords fanned out in the air behind him"),
 "c5": (896, 768, "a gigantic majestic lionfish swimming, long elegant striped fins of pink, coral red and white spreading like silk ribbons, carrying a tiny floating island on its back with an ancient glowing red mulberry tree, pink corals and a small shrine, a broken rusty anchor chain trailing below, warm golden eyes"),
 "c6": (768, 832, "a huge shark emperor of ten thousand tribes, broad shouldered humanoid tiger shark standing proudly, heavy golden and dark red ceremonial armor covered with dozens of small colorful tribe flags and medallions, a wide hammer shaped golden crown, a giant golden war hammer resting on his shoulder, loud open mouth full of teeth"),
 "c7": (736, 896, "a heavenly gate general, a tall humanoid golden arowana dragon fish warrior in polished white and gold armor with cloud patterns, long whiskers, stern tired blue eyes, a pale golden halo ring behind the head, holding a giant golden key shaped halberd upright, a white cape flowing like clouds"),
 "c8": (928, 736, "a colossal primordial coelacanth titan waking from a long sleep, enormous blue gray stone like scales with pale spots, thick lobe fins shaped like powerful arms with webbed fingers pushing up from the ground, corals, shells and the ribs of a sunken ship growing on its back, huge jaw half open in a yawn, one glowing amber eye"),
 "c9": (896, 768, "the lord of chaos, a monstrous whale with a translucent body filled with swirling violet and magenta galaxies, two theatrical masks floating on its head, one laughing golden mask and one crying silver mask, crooked fins and tentacles of smoke growing in wrong places, a small upside down crown floating above, reality cracking around it"),
 "c10": (832, 832, "the will of heaven, a radiant celestial dragon with a body of white jade and golden light, coiled around an enormous golden astronomical ring engraved with star maps, a calm faceless white jade mask with one vertical glowing golden eye, long flowing mane of light, constellations floating close around it"),
}
def viec(k, hat):
    w, h, m = B[k]
    p = (f"Full view of {m}, three-quarter view facing left. Semi-realistic Chinese xianxia fantasy mobile game boss art, detailed digital painting, crisp clean edges, rich detail, "
         "strong volumetric light from the upper left, deep shadows, cool blue rim light. The whole figure is inside the frame with empty margin on every side, "
         "isolated on a plain flat light gray background, no ground, no shadow, no text.")
    return {"ten": f"b_{k}_{hat}", "p": p, "w": w, "h": h, "hat": hat, "buoc": 4}
if __name__ == "__main__":
    ks = sys.argv[3].split(",") if len(sys.argv) > 3 else list(B)
    json.dump([viec(k, int(sys.argv[2])) for k in ks], open(sys.argv[1], "w"), ensure_ascii=False, indent=1); print(len(ks))
