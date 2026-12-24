"""Lời tả 62 loài cá cho AI vẽ. dùng: python3 -I loi_ca.py <ra.json> <hạt> [loài,loài,...]"""
import json, sys

MO = {
    "bay": "a small elegant guppy with an enormous fan-shaped flowing tail and a tall sail-like dorsal fin",
    "vang": "a fancy oranda goldfish with a round body, a bubbly crown of growth on its head and a long double veil tail flowing like silk",
    "he": "a plump proud clownfish with big rounded fins",
    "xiem": "a fierce halfmoon betta fighting fish with a huge semicircular spread tail and tall flowing sail fins",
    "tien": "a noble freshwater angelfish with a tall triangular disc-shaped body, very long sweeping dorsal and anal fins and thin trailing pelvic filaments",
    "koi": "a majestic koi carp with a strong streamlined body, long flowing butterfly fins, a wide silky split tail and barbels",
    "rong": "a mighty asian arowana with a long sword-like body, very large metallic scales, upturned jaw with two chin barbels, and big fins set far back near the rounded tail",
    "neon": "a sleek neon tetra with a slender body, big eye, triangular dorsal fin and forked tail",
    "dia": "a royal discus aquarium fish, its body a tall flat disc as round as a coin seen from the side, tiny mouth, with long continuous dorsal and anal fins hugging the round body",
    "vet": "a stout parrotfish with a strong beak-like mouth, large scales and a crescent tail with long tips",
    "noc": "a round inflated pufferfish covered with short sharp spines, small fins, big eyes and a small pouting mouth",
    "map": "a fierce young shark with a torpedo body, tall triangular dorsal fin, gill slits, sharp teeth and a crescent tail",
    "long": "a sacred dragon fish, half arowana and half chinese dragon, long powerful scaled body, noble dragon head with antlers, flowing mane, long whiskers, and a flame-shaped tail",
    "molly": "a stocky sailfin molly fish with a very tall sail dorsal fin and a rounded tail",
    "hluu": "a chubby platy fish with a deep short body and rounded fins",
    "nguavan": "a slim zebra danio with a slender body, pointed fins and tiny barbels",
    "kiemd": "an aquarium swordtail fish with a short normal mouth, whose tail fin has its lower edge drawn out into one very long thin trailing spike pointing backward",
    "chuot": "a small armored corydoras catfish with rows of overlapping bony plates, short whiskers and a tall triangular dorsal fin",
    "tuvan": "a deep-bodied tiger barb with large shiny scales, a pointed dorsal fin and a forked tail",
    "sac": "a dwarf gourami with an oval flat body, long continuous dorsal and anal fins and long thread-like pelvic feelers",
    "phuong": "a ram cichlid with a high crown-like dorsal fin whose first rays are tall spikes, and flowing pointed fins",
    "ali": "a sturdy malawi cichlid with a strong head, long spiky dorsal fin and rounded tail",
    "ranchu": "a ranchu goldfish with an egg-shaped arched back without any dorsal fin, a massive bubbly lion head crown and a short flared double tail",
    "ket": "a blood parrot cichlid with a round hunched body, a small beak-like mouth and rounded fins",
    "bap": "a blue tang surgeonfish with a flat oval body, long low continuous fins and a small tail with a sharp spine",
    "gai": "a tang surgeonfish, its body a tall thin disc seen from the side, pointed snout, with big sail-like dorsal and anal fins",
    "buom": "a butterflyfish, its body a thin round disc seen from the side, a long pointed snout and spiny continuous fins",
    "lahan": "a powerful flowerhorn cichlid with a huge round hump on its forehead, strong jaw, and long pointed trailing dorsal and anal fins",
    "ro": "a rugged climbing perch with a thick body, rough large scales, a long spiny dorsal fin and a rounded tail",
    "loc": "a predatory snakehead fish with a long thick cylindrical body, a flat broad head with big jaws and sharp teeth, and very long continuous dorsal and anal fins",
    "tre": "a walking catfish with a long smooth scaleless body, a broad flat bony head, eight long whiskers around the wide mouth and very long low continuous dorsal and anal fins",
    "chep": "a strong wild river carp with large armored scales, thick lips with barbels, a long dorsal fin and a forked tail",
    "thatlat": "a featherback knifefish with a humpbacked flat blade-like body, a tiny feather dorsal fin and one very long rippling fin along the underside running to the pointed tail",
    "chach": "a spiny eel, a very long slender eel body stretched out horizontally with gentle waves, pointed snout, low continuous ribbon fins along the back and the belly meeting at the pointed tail, no big tail fin",
    "hoi": "a powerful salmon with a hooked jaw, a streamlined body and a strong tail",
    "thu": "a fast king mackerel with a long sleek torpedo body, small finlets and a thin crescent tail",
    "mu": "a massive grouper with a huge mouth with thick lips, a heavy body, a spiny dorsal fin and a rounded tail",
    "ngu": "a giant bluefin tuna with a muscular torpedo body, long sickle-shaped fins, small finlets and a crescent tail",
    "chinhd": "an electric eel, a giant thick snake-like eel, extremely long smooth tubular body flowing horizontally in gentle S waves, blunt rounded snake-like head with a wide mouth and tiny eyes, the body tapers to a thin pointed end",
    "co": "a mighty sailfish with a long spear-like bill, an enormous tall sail dorsal fin and a crescent tail",
    "tnguyen": "a mandarin dragonet fish with a broad head, big pelvic fins like wings and a tall ornate dorsal fin",
    "mao": "a lionfish with huge fan-like spread pectoral fins and a mane of long spines",
    "lden": "a deep sea anglerfish with a huge jaw full of needle teeth, a round lumpy body and a curved fleshy stalk growing from its forehead that ends in a glowing white orb",
    "trang": "an ocean sunfish, its body a giant flat round disc like a full moon seen from the side, tall pointed dorsal and anal fins and a short frilly rudder tail",
    "tam": "an ancient sturgeon with rows of sharp bony plates along its long body, a long pointed snout with barbels and a shark-like tail",
    "rbien": "a leafy sea dragon with a gently curved armored body, a long pipe snout and many leaf-shaped appendages",
    "htuong": "a giant arapaima with a very long heavy cylindrical body, huge armored scales, a flat bony head and fins set far back near the small rounded tail",
    "vtay": "an ancient coelacanth with thick armored scales, fleshy limb-like lobed fins and a wide three-lobed tail",
    "bua": "a hammerhead shark with a wide hammer-shaped head, a tall dorsal fin and a crescent tail",
    "mvoi": "a gigantic gentle whale shark with a broad flat head, a wide mouth, a ridged back, a tall dorsal fin and a large crescent tail",
    "bphach": "an ice spirit fish with crystal shard scales and long flowing veil fins like frozen silk with sharp icicle tips",
    "xdiem": "a fire spirit carp whose fins and tail are cut into sharp curved flame shapes, large pointed overlapping scales, a fierce determined look",
    "tloi": "a swift thunder spirit fish with jagged lightning-bolt-shaped fins and tail and a sleek armored body",
    "uminh": "a ghostly nether shark spirit with tattered wispy smoke-like fins, bone plates on its face and sharp teeth",
    "ngoclan": "a jade spirit goldfish with carved scales engraved with cloud motifs, a crown-like ornament on its head and a long veil tail",
    "hsa": "a savage blood shark demon with scars, jagged serrated fins and gaping jaws full of fangs",
    "kglong": "an armored dragon arowana with heavy layered armor plates on its head and body, spiked fins and two long whiskers",
    "cuuvi": "a mystical nine-tailed spirit fish with an elegant slender body and nine long flowing ribbon tails spread like a fan",
    "tinhha": "a cosmic spirit fish, its body a flat round disc like a coin seen from the side, small mouth, with long flowing ribbon fins trailing like a nebula",
    "tolongn": "an ancestral dragon fish with a massive long scaled fish body and the majestic head of a chinese dragon, great antlers, thick flowing mane, long whiskers and a flame tail",
    "hondonn": "a primordial chaos fish with cracked stone scales, swirling smoke-like fins and two pairs of wing-like fins",
    "amduong": "a yin yang spirit fish, its body a perfect flat round disc like a coin seen from the side, small mouth, with smooth crescent-shaped fins curling around it",
}
CAO = {"tien", "dia", "gai", "buom", "trang", "noc", "tinhha", "amduong", "co", "mao", "lden", "xiem", "ket", "lahan", "phuong"}  # loài cao, cần khung vuông hơn

VUONG = {"dia", "tien", "gai", "buom", "trang", "tinhha", "amduong", "noc"}
TRON = {  # loài dáng lạ: nói dáng trước rồi mới nói tên
    "thatlat": "The silhouette of this creature is a curved sword blade: a black ghost knifefish, smooth flat body thickest right behind the small head and tapering in a long curve to a thin whip-like tail tip, it has no dorsal fin and no forked tail, one single very long rippling ribbon fin runs along its whole underside from the throat to the tail tip.",
    "lahan": "This fish has a giant smooth round bulging forehead like a big ball above its eyes: a flowerhorn cichlid (kamfa), the hump is part of the head right above the small eye and mouth, short deep powerful body, thick lips, long pointed trailing dorsal and anal fins, round fan tail.",
    "bua": "A great hammerhead shark (Sphyrna) seen from slightly above: its head is a very wide flat T-shaped hammer sticking out to both sides with one eye at each outer end, muscular torpedo body, very tall sickle-shaped dorsal fin, crescent tail.",
    "co": "The silhouette of this fish is dominated by an enormous sail: a sailfish (Istiophorus), long spear-like bill, slender muscular body, gigantic sail-shaped dorsal fin much taller than its body, crescent tail.",
    "mao": "The silhouette of this fish is a burst of long spikes: a lionfish (Pterois), huge fan-like spread pectoral fins with long separate rays, a mane of long venomous dorsal spines, stout body.",
    "rbien": "This creature looks like a floating piece of ornate seaweed: a leafy sea dragon (Phycodurus), thin curved armored seahorse-like body, long pipe snout, many leaf-shaped fins growing from its head, back, belly and curled tail.",
    "ranchu": "This goldfish has no dorsal fin at all, its back is smooth: a ranchu goldfish, egg-shaped body with an arched back, massive bubbly raspberry-like growth covering its whole head, short flared double tail.",
    "vtay": "An ancient coelacanth fish (Latimeria), a living fossil: heavy long body with big rough armored scales, large jaw, two dorsal fins, thick paddle-shaped lobed fins with fringed edges, a broad rounded brush-like tail fin with a small extra tuft in the middle. It is a fish without any legs or feet.",
    "tam": "An ancient sturgeon (Acipenser), long shark-like body with rows of sharp bony plates along the back and sides, long pointed shovel snout with four barbels under it, upturned shark-like tail.",
    "mvoi": "A gigantic gentle whale shark (Rhincodon), very broad flat head with a wide mouth at the very front, ridges along its body, tall dorsal fin, large crescent tail.",
    "cuuvi": "The silhouette of this fish ends in nine very long ribbon tails spread like a peacock fan: a mystical nine-tailed spirit fish, elegant slender body, long flowing fins.",
    "dia": "The silhouette of this fish is a nearly perfect circle: a discus fish (Symphysodon), extremely tall flat disc-shaped body as tall as it is long, tiny head and tiny mouth, low even fins hugging the whole round edge of the body, small fan tail.",
    "tien": "The silhouette of this fish is a tall arrowhead: a freshwater angelfish (Pterophyllum), extremely tall thin diamond-shaped body much taller than it is long, one very long dorsal fin sweeping straight up and back, one very long anal fin sweeping straight down and back, two long thread-like feelers, small pointed mouth.",
    "gai": "The silhouette of this fish is a tall oval disc: a yellow tang surgeonfish (Zebrasoma), extremely tall flat body as tall as it is long, long pointed snout, big sail-like dorsal and anal fins.",
    "buom": "The silhouette of this fish is a tall round disc: a butterflyfish (Chaetodon), extremely tall flat body as tall as it is long, short pointed snout, spiny fins hugging the round body, small tail.",
    "trang": "The silhouette of this fish is a giant circle: an ocean sunfish (Mola mola), enormous flat round body like a full moon, one tall pointed fin straight up and one straight down at the rear, no normal tail, only a short frilly edge at the back, tiny mouth.",
    "tinhha": "The silhouette of this fish is a nearly perfect circle: a cosmic spirit discus fish, extremely tall flat disc-shaped body as tall as it is long, tiny mouth, with very long flowing ribbon fins trailing behind like a nebula.",
    "amduong": "The silhouette of this fish is a perfect circle: a yin yang spirit fish, extremely tall flat disc-shaped body as tall as it is long, tiny mouth, with smooth crescent-shaped fins curling around the round body.",
    "noc": "The silhouette of this fish is a ball: an inflated pufferfish, completely round balloon body covered with many short sharp spines, tiny fins, small tail, big eyes and a small pouting mouth.",
}
DAI = {"chinhd", "chach", "loc", "tre", "htuong", "tam"}   # loài dài, cần khung ngang


def viec(k, hat):
    vay = {"chinhd": "the one thin ribbon fin along its underside is translucent sapphire blue, its throat is pearl white, it has no scales, no legs, no tail fin",
           "chach": "the low ribbon fins along its back and belly are translucent sapphire blue, its throat is pearl white, it has no big tail fin"}.get(k, "its fins and tail are translucent sapphire blue with fine glowing rays, its belly is pearl white")
    p = ((TRON[k] + " Perfect side view facing left, full body. " if k in TRON else f"A breathtaking {MO[k].split(' ', 1)[1]}, swimming, perfect side view facing left, full body. ") +
         f"Its head and body are rich ruby red{'' if k == 'chinhd' else ' with every scale individually painted and shaded'}, {vay}, "
         "its eye is black with a bright white glint. Semi-realistic Chinese xianxia fantasy mobile game creature art, detailed digital painting, "
         "crisp clean edges, strong volumetric light from the upper left, deep soft shadows, glossy highlights, subtle rim light. "
         "The whole creature is inside the frame with empty margin on every side, isolated on a plain flat light gray background, no shadow, no text.")
    w, h = (640, 640) if k in VUONG else (640, 528) if k in CAO else (848, 384) if k in DAI else (736, 448)
    return {"ten": f"c_{k}_{hat}", "p": p, "w": w, "h": h, "hat": hat, "buoc": 4}


if __name__ == "__main__":
    ks = sys.argv[3].split(",") if len(sys.argv) > 3 else list(MO)
    json.dump([viec(k, int(sys.argv[2])) for k in ks], open(sys.argv[1], "w"), ensure_ascii=False, indent=1)
    print(len(ks), "việc")
