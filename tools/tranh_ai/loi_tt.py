"""Lời tả 20 biểu tượng trạng thái trong trận, nền đen. dùng: python3 -I loi_tt.py <ra.json> <hạt> [tên,...]"""
import json, sys
MO = {
    "t_dot": "one orange flame", "t_doc": "one green poison droplet with a small skull inside", "t_mau": "one red blood drop with a slash cut through it", "t_bang": "one blue ice crystal snowflake",
    "t_choang": "three small yellow stars circling in a ring", "t_cham": "one blue snail shell spiral", "t_pha": "one orange shield broken in two halves", "t_yeu": "one purple broken sword pointing down",
    "t_cam": "one golden padlock wrapped by a chain", "t_an": "one round red bomb seal with a burning fuse",
    "t_cong": "one red upright sword with an upward arrow behind it", "t_phan": "one amber round shield covered with long sharp spikes", "t_ne": "one pale teal wind swirl", "t_hut": "one crimson fang with a blood drop",
    "t_nhanh": "one pair of teal wings", "t_hoi": "one bright green leaf with a white plus sign", "t_khieu": "one orange roaring lion head", "t_bat": "one golden sacred heart with a halo",
    "t_anh": "two overlapping blue ghost silhouettes of a fish", "t_bao": "one golden eye with a crosshair",
}
DUOI = ". Fantasy mobile game status effect icon, simple bold shape, thick clean silhouette, bright saturated colors, glossy, large in the frame, centered, on a completely pure black background, no text, no frame, no border."
ks = sys.argv[3].split(",") if len(sys.argv) > 3 else list(MO)
v = [{"ten": f"{k}_{sys.argv[2]}", "p": MO[k][0].upper() + MO[k][1:] + DUOI, "w": 256, "h": 256, "hat": int(sys.argv[2]), "buoc": 4, "giu": 1} for k in ks]
json.dump(v, open(sys.argv[1], "w"), ensure_ascii=False, indent=1); print(len(v))
