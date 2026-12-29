"""Lời tả bốn tấm biển và 25 đảo của bản đồ giới (FLUX.2 klein 4B). In ra JSON cho klein.py."""
import json
VIEC = [
 {
  "ten": "bien0",
  "giu": 1,
  "p": "Bright clear turquoise tropical sea with gentle ripples and coral reefs faintly visible below. Tall vertical view of an open sea surface seen from high above, empty, no islands, no land, no ships, soft and even, painted background for a fantasy game map, hand-painted digital painting, clear colors. No people, no text, no user interface.",
  "w": 704,
  "h": 1216,
  "hat": 70,
  "buoc": 4
 },
 {
  "ten": "bien1",
  "giu": 1,
  "p": "Deep indigo and violet ocean with gentle waves, warm golden sunset light at the top edge. Tall vertical view of an open sea surface seen from high above, empty, no islands, no land, no ships, soft and even, painted background for a fantasy game map, hand-painted digital painting, clear colors. No people, no text, no user interface.",
  "w": 704,
  "h": 1216,
  "hat": 71,
  "buoc": 4
 },
 {
  "ten": "bien2",
  "giu": 1,
  "p": "An endless sea of soft pale golden and white clouds with light blue gaps, heavenly light. Tall vertical view of an open sea surface seen from high above, empty, no islands, no land, no ships, soft and even, painted background for a fantasy game map, hand-painted digital painting, clear colors. No people, no text, no user interface.",
  "w": 704,
  "h": 1216,
  "hat": 72,
  "buoc": 4
 },
 {
  "ten": "bien3",
  "giu": 1,
  "p": "A black and deep purple cosmic ocean full of tiny stars and faint violet nebula swirls. Tall vertical view of an open sea surface seen from high above, empty, no islands, no land, no ships, soft and even, painted background for a fantasy game map, hand-painted digital painting, clear colors. No people, no text, no user interface.",
  "w": 704,
  "h": 1216,
  "hat": 73,
  "buoc": 4
 },
 {
  "ten": "dao01",
  "giu": 1,
  "p": "A sea island: a sunny shallow creek running through river stones, lotus leaves and willow trees, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 40,
  "buoc": 4
 },
 {
  "ten": "dao02",
  "giu": 1,
  "p": "A sea island: a dark green swamp pond with a sunken wooden fishing hamlet and lily pads, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 41,
  "buoc": 4
 },
 {
  "ten": "dao03",
  "giu": 1,
  "p": "A sea island: a dense lush giant kelp and jungle palm forest with glowing blue mushrooms, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 42,
  "buoc": 4
 },
 {
  "ten": "dao04",
  "giu": 1,
  "p": "A sea island: a crimson volcanic trench with glowing red lava cracks and black rock, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 43,
  "buoc": 4
 },
 {
  "ten": "dao05",
  "giu": 1,
  "p": "A sea island: a white misty Chinese pavilion palace standing inside a giant open clam shell, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 44,
  "buoc": 4
 },
 {
  "ten": "dao06",
  "giu": 1,
  "p": "A sea island: a pale blue ice cave with tall ice crystals and a frozen lake, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 45,
  "buoc": 4
 },
 {
  "ten": "dao07",
  "giu": 1,
  "p": "A sea island: an ancient grey stone temple ruin with broken pillars and warrior statues, mossy, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 46,
  "buoc": 4
 },
 {
  "ten": "dao08",
  "giu": 1,
  "p": "A sea island: a deep blue lagoon struck by bright lightning bolts, dark storm rocks around it, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 47,
  "buoc": 4
 },
 {
  "ten": "dao09",
  "giu": 1,
  "p": "A sea island: sharp grey mountains with a gigantic golden dragon skeleton coiled around them, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 48,
  "buoc": 4
 },
 {
  "ten": "dao10",
  "giu": 1,
  "p": "A sea island: a colossal golden Chinese stone gate with a waterfall of white light pouring through it, on calm turquoise sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 49,
  "buoc": 4
 },
 {
  "ten": "dao11",
  "giu": 1,
  "p": "A sea island: a huge blue whale shaped island with a small green forest on its back, on deep indigo and violet sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 50,
  "buoc": 4
 },
 {
  "ten": "dao12",
  "giu": 1,
  "p": "A sea island: a dark green valley of nine twisted stone spires shaped like snakes, purple mist, on deep indigo and violet sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 51,
  "buoc": 4
 },
 {
  "ten": "dao13",
  "giu": 1,
  "p": "A sea island: a golden canyon of tooth shaped cliffs with a wrecked pirate ship, on deep indigo and violet sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 52,
  "buoc": 4
 },
 {
  "ten": "dao14",
  "giu": 1,
  "p": "A sea island: tall mountains with a broken stone river dam and a sparkling star filled river falling from it, on deep indigo and violet sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 53,
  "buoc": 4
 },
 {
  "ten": "dao15",
  "giu": 1,
  "p": "A sea island: a golden desert of dunes with a big swirling sand whirlpool in the middle, on deep indigo and violet sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 54,
  "buoc": 4
 },
 {
  "ten": "dao16",
  "giu": 1,
  "p": "A sea island: a long white marble stairway climbing up through clouds to a small golden temple, on deep indigo and violet sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 55,
  "buoc": 4
 },
 {
  "ten": "dao17",
  "giu": 1,
  "p": "A sea island: a ring of twelve giant carved stone totem pillars around a glowing red altar, on deep indigo and violet sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 56,
  "buoc": 4
 },
 {
  "ten": "dao18",
  "giu": 1,
  "p": "A sea island: a tall dark silver gate in the shape of a ring holding a black moon with a swirling vortex, on deep indigo and violet sea water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 57,
  "buoc": 4
 },
 {
  "ten": "dao19",
  "giu": 1,
  "p": "A sea island: a ruined jade and white marble immortal city with fallen towers overgrown by golden trees, on a pale golden sea of clouds, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 58,
  "buoc": 4
 },
 {
  "ten": "dao20",
  "giu": 1,
  "p": "A sea island: a crimson palace with red roofs around a pool of glowing red spring water, on a pale golden sea of clouds, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 59,
  "buoc": 4
 },
 {
  "ten": "dao21",
  "giu": 1,
  "p": "A sea island: a gigantic turtle shaped golden mountain with green pines and a pagoda on top, on a pale golden sea of clouds, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 60,
  "buoc": 4
 },
 {
  "ten": "dao22",
  "giu": 1,
  "p": "A sea island: a high cloud terrace with white floating rocks, golden feathers and wind bells, on a pale golden sea of clouds, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 61,
  "buoc": 4
 },
 {
  "ten": "dao23",
  "giu": 1,
  "p": "A sea island: a grand circular taiji arena of black and white jade with four tall incense burners, on a pale golden sea of clouds, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 62,
  "buoc": 4
 },
 {
  "ten": "dao24",
  "giu": 1,
  "p": "A sea island: a jagged black obsidian fortress with violet flames and floating broken rocks, on a black starry abyss of dark water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 63,
  "buoc": 4
 },
 {
  "ten": "dao25",
  "giu": 1,
  "p": "A sea island: an enormous dark whirlpool swallowing broken ships and stars, with a purple glowing eye in the center, on a black starry abyss of dark water, Bird's-eye oblique view from above, one single small floating sea island centered with empty water all around it, stylized illustrated world map element for a Chinese xianxia fantasy mobile game, semi-realistic hand-painted digital painting, vivid clear colors, crisp detail, bright rim of foam at the shoreline. No people, no text, no letters, no user interface, no border.",
  "w": 640,
  "h": 512,
  "hat": 64,
  "buoc": 4
 }
]
if __name__ == "__main__": print(json.dumps(VIEC, ensure_ascii=False))
