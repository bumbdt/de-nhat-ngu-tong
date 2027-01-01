// Khung trận boss: bốn góc là tranh chạm (khung1 đồng cổ cho boss khu vực, khung2 rồng vàng cho boss thế giới, khung3 hắc diện cho chủ vị diện), bốn cạnh là nẹp kim loại có dòng lửa màu boss chạy vòng.
// Boss cuồng nộ thì lửa bốc từ mép vào và khung đập theo nhịp.
use super::*;
use crate::hinh::Dat;

impl crate::battle::Battle {
    /// 0 boss khu vực, 1 boss thế giới, 2 chủ vị diện
    pub fn cap_trum(&self) -> usize { if self.vd.is_some() { 2 } else if self.tg.is_some() || self.mb.map_or(false, chuong::la_tg) { 1 } else { 0 } }
    pub fn co_trum(&self) -> bool { self.u.iter().any(|u| u.foe && !u.sp.is_empty()) }
}
/// điểm ở phần s (0..1) của chu vi, đi theo chiều kim đồng hồ từ góc trên trái
pub fn vien(r: Rect, s: f32) -> Vec2 { let (w, h) = (r.w, r.h); let mut d = s.rem_euclid(1.0) * 2.0 * (w + h); if d < w { return vec2(r.x + d, r.y); } d -= w; if d < h { return vec2(r.x + w, r.y + d); } d -= h; if d < w { return vec2(r.x + w - d, r.y + h); } d -= w; vec2(r.x, r.y + h - d) }
impl Gfx {
    /// r: sàn đấu, cap: loại boss, c: màu hành của boss, nong: 0..1 đang cuồng nộ
    pub fn khung_trum(&self, r: Rect, cap: usize, c: Color, nong: f32, t: f32) {
        if self.fx.is_none() { return; } let k = r.w / 380.0; let nhip = 0.5 + 0.5 * (t * (1.6 + 3.0 * nong)).sin(); let c = mix(c, hex("#ff3a1e"), 0.7 * nong); let kim = [hex("#9a7a48"), hex("#f0bc4a"), hex("#8a78c8")][cap]; let (x, y, w, h) = (r.x, r.y, r.w, r.h);
        // quầng màu hắt từ bốn mép vào
        let a = 0.34 + 0.10 * nhip + 0.26 * nong; let d = (16.0 + 8.0 * cap as f32 + 16.0 * nong) * k; for (p, q) in [(vec2(x, y), vec2(x + w, y)), (vec2(x, y + h), vec2(x + w, y + h)), (vec2(x, y), vec2(x, y + h)), (vec2(x + w, y), vec2(x + w, y + h))] { self.fx_beam(p, q, d, alpha(c, a), 0.0, 0.0); }
        // lửa bốc lên từ mép dưới và hai bên khi cuồng nộ
        if nong > 0.02 { for j in 0..9 { let z = j as f32; let px = x + w * (z + 0.5) / 9.0; self.fx_flame(vec2(px, y + h + 4.0), vec2((t * 1.3 + z).sin() * 0.10, -1.0), (46.0 + 20.0 * (t * 3.0 + z * 1.7).sin()) * k * nong, 20.0 * k, alpha(c, 0.75 * nong), hex("#ffd27a"), z * 3.1); } }
        // nẹp kim loại
        let v = 3.2 * k; for (bx, by, bw, bh) in [(x, y, w, v), (x, y + h - v, w, v), (x, y, v, h), (x + w - v, y, v, h)] { self.rect(bx, by, bw, bh, mix(kim, BLACK, 0.35)); } self.rline(x + v, y + v, w - 2.0 * v, h - 2.0 * v, 1.0, mix(kim, WHITE, 0.35)); self.rline(x + 0.5, y + 0.5, w - 1.0, h - 1.0, 1.0, mix(kim, BLACK, 0.7));
        // dòng lửa chạy vòng quanh khung
        let n = [2usize, 3, 4][cap]; let trong = Rect::new(x + v * 0.5, y + v * 0.5, w - v, h - v); for j in 0..n { let s = t * (0.07 + 0.05 * nong) + j as f32 / n as f32; let l: Vec<Vec2> = (0..16).map(|i| vien(trong, s - i as f32 * 0.009)).collect(); self.fx_trail(&l, 8.0 * k, alpha(mix(c, WHITE, 0.25), 0.95), c); self.fx_star(l[0].x, l[0].y, 20.0 * k, mix(c, WHITE, 0.55)); }
        // bốn góc chạm
        let z = [140.0, 158.0, 164.0][cap] * k; let ten = ["khung1", "khung2", "khung3"][cap]; if let Some(q) = crate::hinh::o(ten) { let rong = z * q[2] / q[3]; let lo = [11.0, 13.0, 17.0][cap] * k; for (sx, sy) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] { let z = if sy < 0.0 { z * 0.86 } else { z }; let rong = if sy < 0.0 { rong * 0.86 } else { rong }; let p = vec2(if sx > 0.0 { x - lo + rong / 2.0 } else { x + w + lo - rong / 2.0 }, if sy > 0.0 { y - lo + z / 2.0 } else { y + h + lo - z / 2.0 });
            // lật dọc là xoay nửa vòng rồi lật ngang
            self.chieu(ten, Dat { g: if sy < 0.0 { std::f32::consts::PI } else { 0.0 }, lat: sx * sy, ..Dat::moi(p, z, WHITE, WHITE) }); let m = vec2(if sx > 0.0 { x + rong * 0.20 } else { x + w - rong * 0.20 }, if sy > 0.0 { y + z * 0.20 } else { y + h - z * 0.20 }); self.fx_quang(m.x, m.y, z * (0.34 + 0.10 * nhip), alpha(c, 0.42 + 0.3 * nong)); } }
    }
}
