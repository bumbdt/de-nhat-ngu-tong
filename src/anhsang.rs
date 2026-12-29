// Ánh sáng quanh cá: bóng đổ mềm, mặt gương gợn sóng, nhòe chuyển động, cát và bọt nước.
// Phần tính trên từng điểm ảnh (chất nhiễu, gờ nổi, độ bóng, góc tối, sáng trời, xuyên sáng, cột nắng, màu phim) nằm trong fx.rs.
use super::*;
use std::cell::Cell;

thread_local! {
    static GUONG: Cell<Option<[f32; 4]>> = const { Cell::new(None) }; // (y mặt gương, độ dẹt, giờ, biên độ sóng) tính bằng điểm ảnh
    static NHAT: Cell<f32> = const { Cell::new(1.0) };
}
/// mọi đỉnh của cá, người, boss đi qua đây: đang soi gương thì lật xuống dưới mặt nước, càng sâu càng gợn
pub fn soi(p: Vec2) -> Vec2 {
    let Some([y0, det, t, song]) = GUONG.with(|g| g.get()) else { return p }; let d = (y0 - p.y) * det; let q = d / (song * 14.0).max(1.0);
    vec2(p.x + (q * 5.0 - t * 3.0).sin() * song * (0.4 + q.clamp(0.0, 1.0)), y0 + d)
}
pub fn guong(y0: f32, det: f32, t: f32, song: f32, f: impl FnOnce()) { GUONG.with(|g| g.set(Some([y0, det, t, song]))); f(); GUONG.with(|g| g.set(None)); }
/// độ đậm của con cá đang vẽ (1 là bình thường)
pub fn nhat() -> f32 { NHAT.with(|n| n.get()) }
pub fn mo(a: f32, f: impl FnOnce()) { NHAT.with(|n| n.set(a.clamp(0.0, 0.99))); f(); NHAT.with(|n| n.set(1.0)); }
/// độ vươn tới trước của đòn lao, an là giờ còn lại của đòn
pub fn lao(an: f32) -> f32 { ((an / 0.35).clamp(0.0, 1.0) * std::f32::consts::PI).sin() }
/// các hình mờ sau lưng con đang lao: (lệch bao nhiêu so với chỗ hiện tại, đậm nhạt). Đứng yên thì không có
pub fn nhoe(an: f32) -> impl Iterator<Item = (f32, f32)> {
    let nay = lao(an); (1..=3).rev().filter_map(move |j| { if an <= 0.0 { return None; } let dx = (lao(an + 0.016 * j as f32) - nay) * 60.0; (dx.abs() > 2.5).then_some((dx, 0.42 - 0.10 * j as f32)) })
}
impl Gfx {
    /// bóng mềm: lõi đậm, rìa tan dần
    pub fn bong_mem(&self, x: f32, y: f32, rx: f32, ry: f32, a: f32) { let c = Color::new(0.0, 0.035, 0.06, a.clamp(0.0, 1.0)); self.fx_suong(x, y, rx, ry, c); self.fx_suong(x, y, rx * 0.62, ry * 0.62, alpha(c, c.a * 0.55)); }
    /// bóng con cá trên cát: bơi càng cao bóng càng to, nhòe và nhạt; cái đuôi quẫy thì bóng cũng quẫy
    pub fn bong_ca(&self, p: Vec2, s: f32, face: f32, ph: f32, be: Rect, sd: f32, dem: f32, bot: f32) {
        if self.fx.is_none() { return; } let y = be.y + be.h * (0.90 + 0.055 * (sd * 0.618).fract()); let cao = ((y - p.y) / be.h).clamp(0.0, 1.0); let (no, a) = (1.0 + 0.7 * cao, (0.62 - 0.42 * cao) * (1.0 - 0.45 * dem) * bot); let x = p.x + cao * be.w * 0.10;
        self.bong_mem(x, y, s * 1.5 * no, s * 0.36 * no, a); self.fx_suong(x - face * s * (1.45 + 0.1 * (ph * 6.0).sin()), y - s * 0.02, s * 0.8 * no, s * 0.24 * no * (1.0 + 0.25 * (ph * 6.0).cos()), Color::new(0.0, 0.035, 0.06, a * 0.7));
    }
    /// nước bị khuấy: bọt nối theo đường vừa bơi, bơi sát đáy thì cát bốc lên sau đuôi
    pub fn vet_nuoc(&self, p: Vec2, s: f32, face: f32, tr: Option<&std::collections::VecDeque<Vec2>>, be: Rect, t: f32, sd: f32, dem: f32, dong: usize) {
        if dong > 14 { return; }
        if let Some(tr) = tr { for j in [4usize, 8, 12, 16, 20] { let Some(q) = tr.get(j) else { break }; if q.distance(p) < s * 0.95 { continue; } let u = j as f32 / 22.0; let h = (j as f32 * 0.618 + sd * 0.37).fract(); let r = s * (0.035 + 0.05 * h); let (x, y) = (q.x + (t * 3.0 + j as f32).sin() * 2.0, q.y - u * s * 0.7 + (h - 0.5) * s * 0.7); self.ring(x, y, r, 1.0, Color::new(0.9, 1.0, 1.0, 0.75 * (1.0 - u))); self.circ(x - r * 0.3, y - r * 0.35, r * 0.25, Color::new(1.0, 1.0, 1.0, 0.8 * (1.0 - u))); } }
        let day = be.y + be.h * 0.90; let gan = 1.0 - ((day - p.y - s * 0.6) / (be.h * 0.26)).clamp(0.0, 1.0); if gan < 0.05 { return; }
        for j in 0..4 { let u = (t * 0.32 + j as f32 * 0.25 + sd * 0.13).fract(); let x = p.x - face * s * (0.9 + 1.1 * u) + (j as f32 * 2.4).sin() * s * 0.35; self.fx_suong(x, day + s * 0.12 - u * s * 0.75, s * (0.35 + 0.65 * u), s * (0.18 + 0.36 * u), mix(Color::new(0.86, 0.90, 0.80, 1.0), Color::new(0.10, 0.20, 0.32, 1.0), dem * 0.8).with(gan * 0.34 * (u * 3.14).sin())); }
    }
}
trait Voi { fn with(self, a: f32) -> Color; }
impl Voi for Color { fn with(self, a: f32) -> Color { Color::new(self.r, self.g, self.b, a) } }

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn guong_va_nhoe() {
        assert_eq!(soi(vec2(3.0, 4.0)), vec2(3.0, 4.0)); guong(100.0, 0.5, 0.0, 1.0, || { let q = soi(vec2(10.0, 60.0)); assert!((q.y - 120.0).abs() < 1e-4 && (q.x - 10.0).abs() < 2.0); }); assert_eq!(soi(vec2(3.0, 4.0)), vec2(3.0, 4.0));
        mo(0.3, || assert_eq!(nhat(), 0.3)); assert_eq!(nhat(), 1.0);
        assert_eq!(nhoe(0.0).count(), 0); assert_eq!(nhoe(0.5).count(), 0); assert!(nhoe(0.28).count() == 3 && nhoe(0.28).all(|(_, a)| a > 0.0 && a < 0.4));
    }
}
