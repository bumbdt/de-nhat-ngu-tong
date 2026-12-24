// Nền bể: bầu nước, bốn lớp cảnh xa gần (bóng dò mép nằm ở đáy canh.png, shader loại 26), nắng trăng theo giờ Việt Nam, đáy cát, đá, rong.
use super::*;

/// nước trên, nước dưới, lớp xa, lớp gần, ánh sáng, cát trên, cát dưới
type Mau = [Color; 7];
const NGAY: [(&str, [u32; 7]); 5] = [
    ("", [0x35a0b0, 0x0d4a5c, 0x5cc0c8, 0x0a3848, 0xe8fff0, 0xb09a64, 0x4e4428]),
    ("hoang", [0xe08a62, 0x4a2c44, 0xf0b080, 0x2c1a30, 0xffe0a0, 0xc09868, 0x4a3028]),
    ("rung", [0x5aa06a, 0x143a2c, 0x86c088, 0x0c2a20, 0xf0ffc0, 0x9a9258, 0x35351e]),
    ("dem", [0x2c4a92, 0x0b1636, 0x4a70b8, 0x0a1230, 0xd8e8ff, 0x7a84a0, 0x232a44]),
    ("tien", [0x8e9ade, 0x474a8a, 0xc4c6f0, 0x30316a, 0xfff0dc, 0xc8bcd0, 0x565072]),
];
/// ô cửa có đèn (x, y trong khung 420 x 600 của nen.py, cỡ)
const DEN: [&[(f32, f32, f32)]; 5] = [
    &[(212.0, 459.0, 11.0), (212.0, 440.0, 9.0), (212.0, 424.0, 7.0), (252.0, 456.0, 9.0), (262.0, 456.0, 9.0), (273.0, 456.0, 9.0), (155.0, 460.0, 8.0), (164.0, 460.0, 8.0), (172.0, 460.0, 8.0)],
    &[(316.0, 540.0, 15.0)], &[(214.0, 487.0, 14.0)],
    &[(62.0, 480.0, 20.0), (366.0, 490.0, 18.0), (78.0, 460.0, 12.0), (78.0, 434.0, 11.0), (78.0, 411.0, 9.0), (338.0, 449.0, 11.0), (338.0, 428.0, 9.0), (134.0, 468.0, 9.0), (146.0, 468.0, 9.0), (158.0, 468.0, 9.0), (274.0, 463.0, 9.0), (286.0, 463.0, 9.0), (392.0, 460.0, 9.0)],
    &[(190.0, 456.0, 11.0), (206.0, 456.0, 11.0), (222.0, 456.0, 11.0), (238.0, 456.0, 11.0), (128.0, 484.0, 9.0), (294.0, 484.0, 9.0), (98.0, 205.0, 7.0), (344.0, 142.0, 7.0)],
];
fn so(k: &str) -> usize { NGAY.iter().position(|b| b.0 == k).unwrap_or(0) }
/// (độ đêm, độ ráng) theo giờ trong ngày, 0..1
pub fn gio_sang(h: f32) -> (f32, f32) {
    let m = |a: f32, b: f32| { let q = ((h - a) / (b - a)).clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) }; let ngay = m(5.0, 6.6) * (1.0 - m(17.4, 19.0)); let g = |c: f32, w: f32| (-((h - c) / w) * ((h - c) / w)).exp();
    (1.0 - ngay, (g(5.9, 0.7) + g(17.9, 0.9)).min(1.0))
}
/// màu nền k lúc độ đêm d, độ ráng r. Dạ nguyệt luôn là đêm, Hoàng hôn luôn là chiều
fn mau(k: &str, d: f32, r: f32) -> Mau {
    let c = NGAY[so(k)].1.map(|v| Color::from_hex(v)); if k == "dem" || k == "hoang" { return c; }
    let am = [0xc07894, 0x2a2c52, 0xe6a29c, 0x1a1c3a, 0xffc88e, 0xb48c80, 0x3c3246].map(|v| Color::from_hex(v)); let mut o = c;
    for i in 0..7 { let n = Color::new(c[i].r * 0.30, c[i].g * 0.42, (c[i].b * 0.66 + 0.03).min(1.0), 1.0); let n = if i == 4 { Color::from_hex(0xb4d0ff) } else { n }; o[i] = mix(mix(c[i], n, d), am[i], r * 0.85); } o
}
impl State {
    /// độ đêm và độ ráng của bể lúc này: ngd 0 theo giờ Việt Nam, 1 luôn ban ngày, 2 luôn ban đêm
    pub fn dem_nay(&self) -> (f32, f32) { match self.ngd { 1 => (0.0, 0.0), 2 => (1.0, 0.0), _ => gio_sang(bando::hour()) } }
}
impl Gfx {
    /// cả phông nền sau lưng cá. d: độ đêm, r: độ ráng
    pub fn nen(&self, x: f32, y: f32, w: f32, h: f32, t: f32, k: &str, d: f32, r: f32) {
        if self.fx.is_none() { self.scene(x, y, w, h, t, &crate::more::bg_pal(k)); return; }
        let s = self.s; let i = so(k); let m = mau(k, d, r); let toi = if k == "dem" { 1.0 } else if k == "hoang" { 0.45 } else { d }; let hs = h * 0.90; let f = (hs * 420.0 / w / 600.0).min(1.0);
        // bầu nước và bốn lớp cảnh, một ô duy nhất
        let (u0, u1) = ((2.0 + i as f32 * 409.0) / 2048.0, (408.0 + i as f32 * 409.0) / 2048.0); let (v0, v1) = ((canh_bang::NEN_Y + 372.0 * (1.0 - f) + 0.5) / canh_bang::CAO, (canh_bang::NEN_Y + 371.5) / canh_bang::CAO);
        let nl = [30.0, 28.0, 30.0, 34.0, 18.0][i] + 6.0 * toi; let goi = |c: Color| { let q = |v: f32| v.clamp(0.03, 0.97); crate::fx::pack(Color::new(q(c.r), q(c.g), q(c.b), 1.0)) }; /* chừa hai đầu: số bị làm tròn trên GPU không tràn sang kênh bên */ let n = vec4(crate::fx::NEN + 32.0 * f32::round(nl), goi(m[2]), goi(m[3]), goi(m[4])); let p = |a: f32, b: f32, u: f32, v: f32, c: Color, q: f32| crate::fx::vx(vec2(x + a * w, y + b * hs) * s, u, v, Color::new(c.r, c.g, c.b, q), n);
        draw_mesh(&Mesh { vertices: vec![p(0.0, 0.0, u0, v0, m[0], 1.0), p(1.0, 0.0, u1, v0, m[0], 1.0), p(1.0, 1.0, u1, v1, m[1], 0.0), p(0.0, 1.0, u0, v1, m[1], 0.0)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        let ch = |px: f32, py: f32| (x + px / 420.0 * w, y + hs * (1.0 - (600.0 - py) / 600.0 / f)); let co = w / 420.0;
        // trăng, sao trời
        if toi > 0.3 && f > 0.7 { let a = ((toi - 0.3) / 0.7).min(1.0); let (mx, my) = (x + w * 0.74, y + h * 0.115 + (t * 0.5).sin() * 2.0); self.fx_star(mx, my, 190.0 * co, Color::new(0.62, 0.78, 1.0, 0.34 * a)); for (r, q) in [(33.0, 0.10), (28.0, 0.22), (24.0, 0.55)] { self.hop(mx - r * co, my - r * co * 0.97, 2.0 * r * co, 1.94 * r * co, da::DAY, Color::new(0.95, 0.98, 1.0, q * a), Color::new(0.66, 0.80, 1.0, q * a)); }
            for j in 0..16 { let z = j as f32; let q = (z * 0.618).fract(); self.fx_star(x + w * q, y + h * 0.26 * (z * 0.4142).fract(), (5.0 + 5.0 * (z * 0.77).fract()) * co, Color::new(0.8, 0.9, 1.0, a * (0.35 + 0.35 * (t * 1.3 + z * 2.0).sin()))); } }
        // đèn trong cửa sổ
        if toi > 0.2 { for (j, &(px, py, z)) in DEN[i].iter().enumerate() { if 600.0 - py > 600.0 * f { continue; } let (lx, ly) = ch(px, py); let q = 0.75 + 0.25 * (t * 2.3 + j as f32 * 1.7).sin(); self.fx_star(lx, ly, z * 1.8 * co, Color::new(1.0, 0.72, 0.34, 0.62 * toi * q)); self.ell(lx, ly, z * 0.20 * co, z * 0.26 * co, 0.0, Color::new(1.0, 0.86, 0.55, 0.85 * toi)); } }
        // đáy cát, đá, rong
        let fy = y + h * 0.88; let v = |px: f32, py: f32, c: Color| Vertex::new(px * s, py * s, 0.0, 0.0, 0.0, c); let vien = mix(m[5], m[1], 0.45);
        draw_mesh(&Mesh { vertices: vec![v(x, fy - 7.0 * co, alpha(vien, 0.0)), v(x + w, fy - 7.0 * co, alpha(vien, 0.0)), v(x + w, fy + 3.0 * co, vien), v(x, fy + 3.0 * co, vien), v(x + w, fy + h * 0.045, m[5]), v(x, fy + h * 0.045, m[5]), v(x + w, y + h, m[6]), v(x, y + h, m[6])], indices: vec![0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5, 5, 4, 6, 5, 6, 7], texture: None });
        for j in 0..40 { let q = (j as f32 * 0.6180339).fract(); let r = (j as f32 * 0.4142).fract(); self.circ(x + q * w, fy + 5.0 + r * (h * 0.10), (1.2 + r * 1.5) * co, alpha(mix(m[5], WHITE, 0.4), 0.30)); }
        self.fx_floor(x, fy + 2.0, w, y + h - fy - 2.0, mix(m[4], WHITE, 0.4)); let da_ = |a: f32| mix(mix(m[3], m[2], a), Color::from_hex(0x6a7a7c), 0.35 * (1.0 - d * 0.6)); let reu = mix(Color::from_hex(0x5fae62), m[1], 0.25 + 0.35 * d);
        for &(px, dy, rx, ry, a, sd) in &[(0.10f32, -6.0f32, 46.0f32, 30.0f32, 0.18f32, 1.0f32), (0.22, 4.0, 24.0, 15.0, 0.30, 4.0), (0.88, -8.0, 52.0, 34.0, 0.14, 7.0), (0.77, 3.0, 25.0, 16.0, 0.28, 2.6), (0.60, 9.0, 13.0, 8.0, 0.36, 5.3)] { self.fx_rock(x + w * px, fy + dy * co, rx * co, ry * co, da_(a), reu, sd); }
        for (j, &(px, hh)) in [(0.05f32, 0.30f32), (0.12, 0.22), (0.93, 0.34), (0.86, 0.24), (0.55, 0.13)].iter().enumerate() { let a = Color::from_hex(if j % 2 == 0 { 0x1f7a4e } else { 0x3a8a40 }); let b = Color::from_hex(if j % 3 == 0 { 0xc8ec86 } else { 0x90e4a4 }); self.fx_kelp(x + w * px, fy + 8.0 * co, h * hh * 1.08, 11.0 * co, t, mix(a, m[3], 0.15 + 0.35 * d), mix(b, m[0], 0.10 + 0.35 * d)); }
    }
    /// lớp nước phía trước cá: vân sóng, cột nắng, sinh vật phù du (đêm thì phát sáng nhiều hơn)
    pub fn nen_truoc(&self, x: f32, y: f32, w: f32, h: f32, t: f32, k: &str, d: f32, r: f32) {
        if self.fx.is_none() || self.lq { return; } let m = mau(k, d, r); let toi = if k == "dem" { 1.0 } else { d }; self.fx_water(x, y, w, h, mix(m[4], Color::new(0.72, 1.0, 0.96, 1.0), 0.5 * (1.0 - r)));
        for i in 0..(14 + (14.0 * toi) as usize) { let k = i as f32; let px = x + (k * 0.618).fract() * w + (t * 0.25 + k).sin() * 22.0; let py = y + h * (1.0 - (k * 0.37 + t * 0.012 * (1.0 + (k * 0.7).fract())).fract()); let c = if i % 5 == 4 { Color::new(1.0, 0.86, 0.55, 1.0) } else { Color::new(0.62, 1.0, 0.92, 1.0) }; self.fx_star(px, py, (3.0 + 3.0 * (k * 0.43).fract()) * (1.0 + 0.7 * toi), alpha(c, 0.30 + 0.25 * toi + 0.25 * (t + k * 2.0).sin())); }
    }
}
