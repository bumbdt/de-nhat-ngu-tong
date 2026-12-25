// Pháp tướng của phẩm: vòng sáng sau lưng cá từ Hoàng phẩm trở lên, mỗi phẩm một hình, một kiểu chuyển động, một loại hạt bay. Kèm pháp bảo đang đeo bay quanh cá.
use super::*;
use crate::hinh::Dat;
use std::f32::consts::PI;

/// Hoàng, Đế, Tổ, Tiên: tranh, cỡ so với nửa thân cá, tốc độ xoay, biên độ lắc, màu quầng. Song long và vành tinh tú có trên dưới nên chỉ lắc nhẹ, vòng vàng và đài sen thì xoay tròn
const PT_: [(&str, f32, f32, f32, u32); 4] = [("ph3", 3.05, 0.22, 0.0, 0xffc24a), ("ph4", 3.35, 0.0, 0.07, 0xff6a2a), ("ph5", 3.95, 0.0, 0.13, 0x9a6aff), ("ph6", 3.95, 0.13, 0.0, 0xe8d8ff)];
fn rn(s: f32, i: usize) -> f32 { let v = (s * 12.9898 + i as f32 * 78.233).sin() * 43758.547; v - v.floor() }

impl Gfx {
    /// vẽ sau lưng cá phẩm rk, (x, y) giữa thân, size nửa thân. vong: còn chỗ cho vòng không (skin có vòng riêng thì chỉ còn quầng và hạt)
    pub fn ph_sau(&self, rk: usize, x: f32, y: f32, size: f32, t: f32, dim: f32, vong: bool) {
        if rk < 3 || self.fx.is_none() || dim < 0.35 || size * self.s < 24.0 { return; } let (ten, co, qu, lac, m) = PT_[(rk - 3).min(3)]; let m = Color::from_hex(m); let tho = 1.0 + 0.022 * (t * 1.7).sin();
        self.fx_quang(x, y, size * co * 0.60, alpha(m, if rk == 6 { 0.14 } else { 0.26 } * dim));
        if rk == 6 && !self.lq { self.fx_beam(vec2(x, y - size * 2.7), vec2(x, y + size * 1.1), size * 0.95, alpha(m, 0.13 * dim), 1.0, 0.1); }
        if vong { self.chieu(ten, Dat { g: t * qu + lac * (t * 0.8).sin(), c: if rk == 6 { Color::new(0.70, 0.75, 0.94, 0.88 * dim) } else { alpha(WHITE, 0.92 * dim) }, sang: if rk == 6 { 0.0 } else { 0.06 }, ..Dat::moi(vec2(x, y - size * 0.05), size * co * tho, WHITE, m) }); }
        if self.lq || size * self.s < 60.0 { return; }
        for i in 0..(4 + 2 * (rk - 3)) {
            let z = i as f32; let u = (t * (0.20 + 0.14 * rn(z, 1)) + rn(z, 2)).fract(); let a = (u * PI).sin() * dim; let r = size * co * 0.44; let w = 0.6 + 0.8 * rn(z, 4);
            match rk {
                3 => { let g = z * 2.4 + t * 0.4; self.fx_star(x + g.cos() * r, y + g.sin() * r, size * 0.17 * w * (0.4 + 0.6 * (t * 2.6 + z * 1.7).sin().abs()), alpha(hex("#ffe9a8"), dim)); }
                4 => { let g = PI * (0.1 + 0.8 * rn(z, 3)); self.fx_star(x + g.cos() * r * 0.95 + size * 0.10 * (t * 2.2 + z).sin(), y + r * 0.75 - u * r * 1.9, size * 0.15 * w, alpha(mix(hex("#ff6a1e"), hex("#ffe08a"), u), a)); }
                5 => { let g = z * PI / 4.0 + t * (0.9 + 0.3 * rn(z, 5)); let e = r * (0.92 + 0.22 * rn(z, 3)); self.fx_star(x + g.cos() * e, y + g.sin() * e * 0.94, size * 0.14 * w, alpha(mix(hex("#c8a0ff"), WHITE, rn(z, 6)), dim)); }
                _ => { let px = rn(z, 3) * 2.0 - 1.0; let p = vec2(x + (px + 0.18 * (t * 0.9 + z).sin()) * r * 0.95, y - r + u * r * 1.9); let g = t * 1.5 + z; let d = vec2(g.cos(), g.sin()) * size * 0.11 * w; let n = vec2(-d.y, d.x) * (0.30 + 0.4 * (g * 1.3).sin().abs()); let c = Color::new(1.0, 0.90, 0.96, a); self.tri(p - d, p + n, p + d, c); self.tri(p - d, p - n, p + d, alpha(WHITE, a)); }
            }
        }
    }
    /// pháp bảo con f đang đeo bay một vòng quanh nó. sau: vẽ nửa vòng sau lưng (trước khi vẽ cá) hay nửa vòng trước mặt
    pub fn do_bay(&self, f: &Fish, x: f32, y: f32, size: f32, t: f32, dim: f32, sau: bool) {
        if self.fx.is_none() || dim < 0.35 || f.eq.is_empty() || size * self.s < 40.0 { return; } let n = f.eq.len() as f32; let mut j = 0.0;
        for i in 0..6usize { let Some(e) = f.eq.get(&i.to_string()) else { continue }; let a = t * 0.50 + j * 2.0 * PI / n; j += 1.0; if (a.sin() < 0.0) != sau { continue; }
            let gan = a.sin() * 0.5 + 0.5; let p = vec2(x + a.cos() * size * 1.58, y + size * 0.12 + a.sin() * size * 0.52 + (t * 2.1 + j * 1.9).sin() * size * 0.05); let z = size * (0.44 + 0.16 * gan); let c = rk_color(e.r);
            if e.r > 0 { self.fx_quang(p.x, p.y, z * (0.80 + 0.06 * e.r as f32), alpha(c, (0.20 + 0.05 * e.r as f32) * dim)); } self.chieu_bt(&format!("eq{}{}", i, e.r.min(6)), p.x, p.y, z, alpha(WHITE, (0.72 + 0.28 * gan) * dim)); }
    }
}
#[cfg(test)]
mod thu { #[test] fn du_tranh_phap_tuong() { for (t, ..) in super::PT_ { assert!(crate::hinh::o(t).is_some(), "thiếu tranh {}", t); } for i in 0..6 { for r in 0..7 { assert!(crate::hinh::o(&format!("eq{}{}", i, r)).is_some()); } } } }
