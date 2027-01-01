// Boss khu vực và boss thế giới (assets/boss.webp, sinh bởi tools/nhan_dang/boss.py). Mỗi tranh vẽ trên một lưới đỉnh nên biết thở, đung đưa, lao tới.
use super::*;
use crate::boss_bang::{CAO, RONG, T};
use crate::fx::{grid, vx, QUAI};

/// cách cử động: d lắc ngang ở phần đầu, n phập phồng, b bơi (cả thân dập dềnh), g số nhịp mỗi giây
struct Cu { d: f32, n: f32, b: f32, g: f32 }
fn cu(ten: &str) -> Cu {
    let (d, n, b, g) = match ten {
        "cua" => (3.0, 0.030, 0.0, 1.9), "muc" => (5.0, 0.040, 0.0, 1.5), "ran" | "loi" | "xa" => (9.0, 0.014, 0.0, 1.4), "huyet" | "long" | "giao" | "khu" => (7.0, 0.018, 0.0, 1.2), "than" => (0.0, 0.030, 0.0, 1.1), "phuong" | "bang" => (4.0, 0.026, 5.0, 1.8),
        "co" | "ve" => (1.6, 0.016, 0.0, 1.0), "do" => (2.4, 0.010, 0.0, 1.3), "kinh" | "ho" | "con" => (2.0, 0.018, 7.0, 1.1), "hau" => (3.4, 0.028, 0.0, 1.7), "sa" => (12.0, 0.020, 0.0, 1.5), "roi" => (6.0, 0.0, 0.0, 1.0), "sua" => (5.0, 0.045, 6.0, 1.5),
        "quy" => (1.0, 0.012, 0.0, 0.6), "cu" => (3.0, 0.030, 5.0, 1.3), "rua" => (1.6, 0.012, 0.0, 1.1),
        "c1" | "c6" | "c7" => (1.6, 0.016, 0.0, 1.0), "c2" => (3.2, 0.022, 0.0, 1.4), "c3" | "c5" | "c9" => (2.0, 0.018, 7.0, 1.1), "c4" => (2.6, 0.014, 0.0, 1.1), "c8" => (2.0, 0.018, 0.0, 0.8), "c10" => (6.0, 0.016, 0.0, 1.1), _ => (0.0, 0.0, 0.0, 1.0),
    }; Cu { d, n, b, g }
}
pub fn o(ten: &str) -> Option<&'static [f32; 8]> { T.binary_search_by(|p| p.0.cmp(ten)).ok().map(|i| &T[i].1) }
/// bề rộng, bề cao, khoảng từ gốc tới mép trái và mép trên, theo đơn vị tranh
pub fn co(ten: &str) -> (f32, f32, f32, f32) { o(ten).map_or((0.0, 0.0, 0.0, 0.0), |q| (q[4], q[5], q[6], q[7])) }

impl Gfx {
    /// tranh boss `ten`, gốc (giữa chân) đặt tại (x, y); k cỡ, lat -1 lật ngang, t giờ, lao 0..1 đang lao tới, loe 0..1 lóe trắng, bong 0..1 thành bóng đen
    pub fn quai(&self, ten: &str, x: f32, y: f32, k: f32, lat: f32, t: f32, lao: f32, loe: f32, bong: f32, c: Color) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() || k <= 0.0 { return; } let s = self.s; let m = cu(ten); let (w, h, ox, oy) = (q[4], q[5], q[6], q[7]); let p = t * m.g; let (nx, ny) = (7usize, 8usize); let nor = vec4(QUAI, 0.0, loe.clamp(0.0, 1.0), bong.clamp(0.0, 1.0)); let mut v = Vec::with_capacity((nx + 1) * (ny + 1));
        for i in 0..=ny { let fy = i as f32 / ny as f32; for j in 0..=nx { let fx_ = j as f32 / nx as f32; let (a, b) = (fx_ * w - ox, fy * h - oy); let cao = (-b / oy.max(1.0)).clamp(0.0, 1.2);
            let tho = 1.0 + m.n * (p * 2.0).sin(); let mut px = a * (1.0 - m.n * 0.5 * (p * 2.0).sin()); let mut py = b * tho; // thở
            px += m.d * cao * cao * (p + cao * 1.4).sin() - lao * 34.0 * cao; py += m.b * (p + a * 0.012).sin() * cao.min(1.0) + lao * 5.0 * cao; // lắc, bơi, lao tới (mặt quay trái)
            v.push(vx(vec2(x + px * k * lat, y + py * k) * s, (q[0] + fx_ * q[2]) / RONG, (q[1] + fy * q[3]) / CAO, c, nor)); } }
        grid(v, nx + 1);
    }
    /// viền lửa màu c cháy quanh boss, vẽ trước boss với cùng tham số; ô vẽ nới rộng ra ngoài tranh để lưỡi lửa không bị cắt
    pub fn quai_vien(&self, ten: &str, x: f32, y: f32, k: f32, lat: f32, t: f32, lao: f32, c: Color) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() || k <= 0.0 || c.a < 0.01 { return; } let s = self.s; let m = cu(ten); let (w, h, ox, oy) = (q[4], q[5], q[6], q[7]); let p = t * m.g; let (nx, ny) = (7usize, 8usize); let goi = |a: f32, b: f32| (a / 2.0).round() * 4096.0 + (b / 2.0).round();
        let nor = vec4(QUAI + 32.0, 0.0, goi(q[0] + 2.0, q[1] + 2.0), goi(q[0] + q[2] - 2.0, q[1] + q[3] - 2.0)); let mut v = Vec::with_capacity((nx + 1) * (ny + 1));
        for i in 0..=ny { let fy = -0.13 + 1.18 * i as f32 / ny as f32; for j in 0..=nx { let fx_ = -0.07 + 1.14 * j as f32 / nx as f32; let (a, b) = (fx_ * w - ox, fy * h - oy); let cao = (-b / oy.max(1.0)).clamp(0.0, 1.2); let px = a * (1.0 - m.n * 0.5 * (p * 2.0).sin()) + m.d * cao * cao * (p + cao * 1.4).sin() - lao * 34.0 * cao; let py = b * (1.0 + m.n * (p * 2.0).sin()) + m.b * (p + a * 0.012).sin() * cao.min(1.0) + lao * 5.0 * cao;
            v.push(vx(vec2(x + px * k * lat, y + py * k) * s, (q[0] + fx_ * q[2]) / RONG, (q[1] + fy * q[3]) / CAO, c, nor)); } }
        grid(v, nx + 1);
    }
    /// điểm (a, b) trên tranh boss lúc này nằm ở đâu trên màn hình, tính cả thở và lắc (đúng công thức của `quai`, không lao tới)
    pub fn quai_diem(&self, ten: &str, x: f32, y: f32, k: f32, t: f32, a: f32, b: f32) -> Vec2 { let m = cu(ten); let (_, _, _, oy) = co(ten); let p = t * m.g; let cao = (-b / oy.max(1.0)).clamp(0.0, 1.2); let px = a * (1.0 - m.n * 0.5 * (p * 2.0).sin()) + m.d * cao * cao * (p + cao * 1.4).sin(); let py = b * (1.0 + m.n * (p * 2.0).sin()) + m.b * (p + a * 0.012).sin() * cao.min(1.0); vec2(x + px * k, y + py * k) }
    /// boss vừa khít một ô w x h (x, y là góc trên trái), chân chạm đáy ô
    pub fn quai_o(&self, ten: &str, x: f32, y: f32, w: f32, h: f32, t: f32, bong: f32, c: Color) { let (rw, rh, ox, oy) = co(ten); if rw <= 0.0 { return; } let k = (w / rw).min(h / rh); if h >= 130.0 && bong < 0.01 && !self.lq { self.quai_vien(ten, x + w / 2.0 + (ox - rw / 2.0) * k, y + h - (rh - oy) * k, k, 1.0, t, 0.0, Color::new(1.0, 0.56, 0.26, 0.60 * c.a)); } self.quai(ten, x + w / 2.0 + (ox - rw / 2.0) * k, y + h - (rh - oy) * k, k, 1.0, t, 0.0, 0.0, bong, c); }
}
