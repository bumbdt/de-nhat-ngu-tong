// Nền bể: phông cảnh bằng tranh (phong.rs), nắng trăng theo giờ Việt Nam, lớp nước phía trước cá.
use super::*;

/// màu nắng của kiểu bể k lúc độ đêm d, độ ráng r. Dạ nguyệt luôn là đêm, Hoàng hôn luôn là chiều
fn sang(k: &str, d: f32, r: f32) -> Color {
    let c = Color::from_hex(match k { "hoang" => 0xffe0a0, "rung" => 0xf0ffc0, "dem" => 0xd8e8ff, "tien" => 0xfff0dc, _ => 0xe8fff0 }); if k == "dem" || k == "hoang" { return c; }
    mix(mix(c, Color::from_hex(0xb4d0ff), d), Color::from_hex(0xffc88e), r * 0.85)
}
/// (độ đêm, độ ráng) theo giờ trong ngày, 0..1
pub fn gio_sang(h: f32) -> (f32, f32) {
    let m = |a: f32, b: f32| { let q = ((h - a) / (b - a)).clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) }; let ngay = m(5.0, 6.6) * (1.0 - m(17.4, 19.0)); let g = |c: f32, w: f32| (-((h - c) / w) * ((h - c) / w)).exp();
    (1.0 - ngay, (g(5.9, 0.7) + g(17.9, 0.9)).min(1.0))
}
impl State {
    /// độ đêm và độ ráng của bể lúc này: ngd 0 theo giờ Việt Nam, 1 luôn ban ngày, 2 luôn ban đêm
    pub fn dem_nay(&self) -> (f32, f32) { match self.ngd { 1 => (0.0, 0.0), 2 => (1.0, 0.0), _ => gio_sang(bando::hour()) } }
}
impl Gfx {
    /// cả phông nền sau lưng cá. d: độ đêm, r: độ ráng
    pub fn nen(&self, x: f32, y: f32, w: f32, h: f32, t: f32, k: &str, d: f32, r: f32) {
        if self.fx.is_none() { self.scene(x, y, w, h, t, &crate::more::bg_pal(k)); return; } let toi = if k == "dem" || k == "hoang" { 0.0 } else { d }; // hai kiểu này trong tranh đã có sẵn trăng, nắng
        self.phong(phong::be(k), x, y, w, h, y + h * 0.90, t, phong::gio(k, d, r)); if toi > 0.3 && h > w * 1.2 { self.trang_sao(x, y, w, h, t, toi); }
    }
    /// ánh trăng nhìn từ dưới nước lên: quầng sáng rung rinh sát mặt nước, đốm lân tinh rải phía trên
    fn trang_sao(&self, x: f32, y: f32, w: f32, h: f32, t: f32, toi: f32) {
        let co = w / 420.0; let a = ((toi - 0.3) / 0.7).min(1.0); let (mx, my) = (x + w * 0.5 + (t * 0.4).sin() * 7.0 * co, y + h * 0.030);
        for (r, q) in [(190.0, 0.17), (92.0, 0.20), (40.0, 0.34)] { self.fx_quang(mx + (t * 0.9 + r).sin() * 3.0 * co, my, r * co, Color::new(0.70, 0.85, 1.0, q * a)); } self.fx_quang(mx, my + 4.0 * co, 16.0 * co, Color::new(0.92, 0.97, 1.0, 0.60 * a));
        for j in 0..16 { let z = j as f32; let q = (z * 0.618).fract(); self.fx_star(x + w * q, y + h * (0.05 + 0.24 * (z * 0.4142).fract()), (4.0 + 4.0 * (z * 0.77).fract()) * co, Color::new(0.8, 0.9, 1.0, a * (0.32 + 0.32 * (t * 1.3 + z * 2.0).sin()))); }
    }
    /// lớp nước phía trước cá: vân sóng, cột nắng, sinh vật phù du (đêm thì phát sáng nhiều hơn)
    pub fn nen_truoc(&self, x: f32, y: f32, w: f32, h: f32, t: f32, k: &str, d: f32, r: f32) {
        if self.fx.is_none() || self.lq { return; } let sg = sang(k, d, r); let toi = if k == "dem" { 1.0 } else { d }; let tia = phong::tia(); self.fx_water(x, y, w, h, alpha(mix(sg, tia, 0.5), tia.a));
        for i in 0..(14 + (14.0 * toi) as usize) { let k = i as f32; let px = x + (k * 0.618).fract() * w + (t * 0.25 + k).sin() * 22.0; let py = y + h * (1.0 - (k * 0.37 + t * 0.012 * (1.0 + (k * 0.7).fract())).fract()); let c = if i % 5 == 4 { Color::new(1.0, 0.86, 0.55, 1.0) } else { Color::new(0.62, 1.0, 0.92, 1.0) }; self.fx_star(px, py, (3.0 + 3.0 * (k * 0.43).fract()) * (1.0 + 0.7 * toi), alpha(c, 0.30 + 0.25 * toi + 0.25 * (t + k * 2.0).sin())); }
    }
}
