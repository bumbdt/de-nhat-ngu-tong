// Trang bị hiện lên người: mỗi loại một kiểu riêng, phẩm càng cao càng lộng lẫy, cường hóa càng cao càng sáng.
// Cá: phi kiếm xòe sau lưng, giáp ôm nửa thân trước, linh châu bay vòng kéo đuôi sáng, vân bào là dải lụa và mây, ngọc quan đội đầu có hào quang, ngọc bội đeo dưới cổ.
// Người (hóa hình): giáp, bào, quan, bội là tranh vẽ riêng cho từng hình rồi chồng lên (src/mac_bang.rs), nên đúng là mặc thêm đồ.
use super::*;
use crate::fish::Look;
use crate::fx::{grid, pack, vx};
use crate::hinh::Dat;
use std::f32::consts::{PI, TAU};

pub const KIEM: usize = 0; pub const GIAP: usize = 1; pub const CHAU: usize = 2; pub const BAO: usize = 3; pub const QUAN: usize = 4; pub const BOI: usize = 5;
/// đồ đang mặc, tính sẵn để vẽ: r là phẩm cộng 1 (0 là không đeo), p là cấp cường hóa trung bình, bo là phẩm thấp nhất khi đủ sáu món (cộng 1), nhe: cá không phải chủ tướng trong bể, chỉ vẽ giáp và quan
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Mac { pub r: [u8; 6], pub p: u8, pub bo: u8, pub nhe: bool }
pub fn cua(f: &Fish) -> Mac {
    let mut m = Mac::default(); let (mut n, mut p) = (0u32, 0u32); for i in 0..6 { if let Some(e) = f.eq.get(&i.to_string()) { m.r[i] = e.r.min(6) as u8 + 1; n += 1; p += e.p; } }
    if n > 0 { m.p = (p / n).min(15) as u8; } if n == 6 { m.bo = *m.r.iter().min().unwrap(); } if matches!(f.o.as_str(), "no" | "non" | "hoa" | "mien") { m.r[QUAN] = 0; } m
}
impl Mac {
    pub fn co(&self) -> bool { self.r.iter().any(|&r| r > 0) }
    fn mau(&self, i: usize) -> Color { mau_do(self.r[i].max(1) as usize - 1) }
    /// độ sáng theo cấp cường hóa: cứ năm cấp lên một nấc thấy rõ
    fn sang(&self) -> f32 { 0.75 + 0.20 * (self.p / 5) as f32 + 0.02 * self.p as f32 }
}
/// màu của trang bị theo phẩm, khớp với màu trong biểu tượng của món đó (khác màu viền phẩm)
pub fn mau_do(r: usize) -> Color { Color::from_hex([0x9aa6b0, 0x3cc46a, 0x58aef2, 0xf0b040, 0xa04ef0, 0xe23c36, 0xfff0cc][r.min(6)]) }
/// số thanh kiếm theo phẩm
fn so_kiem(r: u8) -> usize { [0, 1, 1, 2, 3, 3, 5, 7][r.min(7) as usize] }
fn so_chau(r: u8) -> usize { [0, 1, 1, 1, 1, 2, 2, 3][r.min(7) as usize] }

impl Gfx {
    fn vat(&self, i: usize, r: u8, p: Vec2, z: f32, g: f32, lat: f32, a: f32) { self.chieu(&format!("eq{}{}", i, r.max(1) - 1), Dat { g, lat, ..Dat::moi(p, z, Color::new(1.0, 1.0, 1.0, a), WHITE) }); }
    /// dải lụa: đường giữa là d, rộng w ở gốc, thon dần
    fn lua(&self, d: &[Vec2], w: f32, c: Color, c2: Color) { let s = self.s; let n = d.len(); let nn = vec4(1.0 + 32.0, pack(c2), 0.0, 64.45); let mut v = Vec::with_capacity(n * 2); for i in 0..n { let h = (d[(i + 1).min(n - 1)] - d[i.saturating_sub(1)]).normalize_or_zero(); let q = i as f32 / (n - 1) as f32; let o = vec2(-h.y, h.x) * w * (0.55 + 0.9 * q) * (1.0 - 0.35 * q * q); v.push(vx((d[i] - o) * s, q * 0.94, 0.05, c, nn)); v.push(vx((d[i] + o) * s, q * 0.94, 0.95, c, nn)); } grid(v, 2); }
    /// kiếm xòe như quạt, mũi chĩa lên. b: gốc quạt, l: chiều dài kiếm, ng: nghiêng về sau
    fn quat_kiem(&self, m: &Mac, b: Vec2, l: f32, ng: f32, t: f32, a: f32) {
        let r = m.r[KIEM]; let n = so_kiem(r); let c = m.mau(KIEM); let sg = m.sang(); let xoe = if n > 3 { 0.34 } else { 0.42 };
        for q in 0..n { let j = (q as f32 - (n as f32 - 1.0) * 0.5) * xoe; let th = -PI / 2.0 + ng + j + (t * 1.1 + q as f32 * 0.9).sin() * 0.03; let d = vec2(th.cos(), th.sin()); let g = b + d * l * (0.62 + 0.05 * (t * 1.7 + q as f32 * 1.3).sin()) - vec2(0.0, if n > 2 { j.abs() * -l * 0.10 } else { 0.0 });
            if r > 1 { self.fx_beam(g - d * l * 0.42, g + d * l * 0.60, l * 0.11 * sg, alpha(c, (0.16 + 0.05 * r as f32) * a), 0.2, 1.0); } self.vat(KIEM, r, g, l * 0.80, th - PI * 0.75, 1.0, a);
            if m.p >= 5 || r >= 5 { let u = (t * 0.45 + q as f32 * 0.37).fract(); let k = (u * PI).sin(); self.fx_star(g.x + d.x * l * (0.45 - 0.7 * (1.0 - u)), g.y + d.y * l * (0.45 - 0.7 * (1.0 - u)), l * 0.20 * k * sg, alpha(mix(c, WHITE, 0.5), 0.9 * a * k)); } }
    }
    /// linh châu bay vòng, kéo theo đuôi sáng. sau: nửa vòng khuất sau lưng
    fn vong_chau(&self, m: &Mac, c0: Vec2, rx: f32, ry: f32, z: f32, t: f32, a: f32, sau: bool) {
        let r = m.r[CHAU]; let n = so_chau(r); let c = m.mau(CHAU); let c = if r <= 1 { hex("#a8c8e8") } else { c };
        for q in 0..n { let g = t * 0.95 + q as f32 * TAU / n as f32; if (g.sin() < 0.0) != sau { continue; } let cho = |g: f32| c0 + vec2(g.cos() * rx, g.sin() * ry + (g * 2.0).cos() * ry * 0.18); let p = cho(g); let gan = 0.80 + 0.20 * g.sin();
            let d: Vec<Vec2> = (0..12).map(|i| cho(g - i as f32 * (0.06 + 0.012 * r as f32))).collect(); self.fx_trail(&d, z * 0.34 * gan, alpha(c, 0.85 * a), mix(c, WHITE, 0.6)); self.fx_quang(p.x, p.y, z * 1.05 * m.sang(), alpha(c, 0.55 * a)); self.vat(CHAU, r, p, z * gan, (t * 0.8).sin() * 0.3, 1.0, a); self.fx_star(p.x - z * 0.10, p.y - z * 0.12, z * (0.42 + 0.14 * (t * 4.0 + q as f32).sin()), Color::new(1.0, 1.0, 1.0, 0.75 * a)); }
    }
    /// hào quang sau đầu
    fn quan_sang(&self, m: &Mac, p: Vec2, z: f32, t: f32, a: f32) {
        let r = m.r[QUAN]; if r < 3 { return; } let c = m.mau(QUAN); let sg = m.sang(); self.fx_quang(p.x, p.y, z * 1.25, alpha(mix(c, WHITE, 0.3), 0.26 * a * sg)); if r >= 5 { self.chieu("matroi", Dat { g: t * 0.22, sang: 1.0, ..Dat::moi(p, z * 2.5, alpha(mix(c, WHITE, 0.25), 0.34 * a * sg), WHITE) }); } self.fx_circle(p.x, p.y, z * 0.95, 1.0, alpha(mix(c, WHITE, 0.25), (0.34 + 0.06 * r as f32) * a));
    }
    /// ngọc bội tỏa từng vòng linh khí
    fn boi_sang(&self, m: &Mac, p: Vec2, z: f32, t: f32, a: f32) {
        let r = m.r[BOI]; if r < 2 { return; } let c = m.mau(BOI); self.fx_quang(p.x, p.y, z * (0.9 + 0.12 * (t * 2.4).sin()), alpha(c, 0.20 * a * m.sang())); let q = (t * 0.30).fract(); self.fx_ring(p.x, p.y, z * (1.1 + 0.13 * r as f32), z * (1.1 + 0.13 * r as f32), alpha(mix(c, WHITE, 0.3), 0.55 * a), q);
        for j in 0..(1 + r as usize / 2) { let u = (t * 0.26 + j as f32 * 0.29).fract(); self.fx_star(p.x + ((t * 1.1 + j as f32 * 2.1).sin() * 0.55) * z, p.y - u * z * 1.9, z * 0.34 * (u * PI).sin(), alpha(mix(c, WHITE, 0.45), 0.85 * a)); }
    }
    /// giáp: màng vảy sáng lướt qua theo nhịp, cường hóa cao thì dày hơn
    fn giap_sang(&self, m: &Mac, p: Vec2, z: f32, t: f32, a: f32) { let r = m.r[GIAP]; if r < 3 && m.p < 5 { return; } let q = (t * 0.28).fract(); let k = ((q * 2.6).min(1.0) * PI).sin(); if k > 0.03 { self.fx_shield(p.x, p.y, z, alpha(m.mau(GIAP), 0.60 * a), 0.55 * k * m.sang() * a); } }
    /// đủ sáu món: trận đồ xoay sau lưng và hạt sáng bay lên
    fn du_bo_sang(&self, m: &Mac, p: Vec2, z: f32, t: f32, a: f32) {
        if m.bo == 0 { return; } let c = mau_do(m.bo as usize - 1); let sg = m.sang(); self.fx_quang(p.x, p.y, z * 1.55, alpha(c, 0.22 * a * sg)); let ten = if m.bo >= 6 { "k_xoay" } else if m.bo >= 4 { "batquai" } else { "" }; if !ten.is_empty() { self.chieu(ten, Dat { g: t * 0.25, sang: 0.5, ..Dat::moi(p, z * 3.0, alpha(mix(c, WHITE, 0.25), 0.34 * a * sg), WHITE) }); }
        for j in 0..(3 + m.bo as usize) { let w = j as f32; let u = (t * (0.20 + 0.05 * (w * 0.7).sin()) + w * 0.618).fract(); self.fx_star(p.x + ((w * 0.379 + 0.1).fract() * 2.0 - 1.0) * z * 1.2, p.y + z * (0.95 - 1.9 * u), z * 0.16 * (u * PI).sin() * sg, alpha(mix(c, WHITE, 0.4), 0.9 * a)); }
    }

    /// phần sau lưng cá. size: nửa thân
    pub fn mac_ca_sau(&self, k: &str, lk: &Look, x: f32, y: f32, size: f32, face: f32, ph: f32, tilt: f32, dim: f32) {
        let m = &lk.mac; if m.nhe || self.lq || !lk.van || !m.co() || dim < 0.35 || size * self.s < 46.0 { return; } let t = get_time() as f32; let p = vec2(x, y); let f = if face < 0.0 { -1.0 } else { 1.0 };
        self.du_bo_sang(m, p, size, t, dim); if m.r[KIEM] > 0 { self.quat_kiem(m, p + vec2(-f * size * 0.34, -size * 0.22), size * 1.75, -f * 0.26, t, dim); } if m.r[QUAN] > 0 { if let Some(d) = crate::ca::dau(k, lk, x, y, size, face, ph, tilt) { self.quan_sang(m, d.dinh + (d.mat - d.dinh) * 0.4, size * 0.62, t, dim); } }
        if m.r[BAO] > 0 { let c = m.mau(BAO); for j in 0..2 { self.bao_ca(k, lk, m, c, x, y, size, face, ph, tilt, t, dim, j); } } if m.r[CHAU] > 0 { self.vong_chau(m, p, size * 1.62, size * 0.60, size * 0.46, t, dim, true); }
    }
    fn bao_ca(&self, k: &str, lk: &Look, m: &Mac, c: Color, x: f32, y: f32, size: f32, face: f32, ph: f32, tilt: f32, t: f32, dim: f32, j: usize) {
        let Some(d) = crate::ca::dau(k, lk, x, y, size, face, ph, tilt) else { return }; let r = m.r[BAO] as f32; let f = if face < 0.0 { -1.0 } else { 1.0 }; let w = j as f32; let g = d.dinh.lerp(d.dinh + vec2(0.0, d.day), 0.12 + 0.62 * w) - d.mui * size * (0.34 + 0.1 * w); let l = size * (1.9 + 0.16 * r) * if j == 0 { 1.0 } else { 0.86 };
        let dd: Vec<Vec2> = (0..14).map(|i| { let q = i as f32 / 13.0; vec2(g.x - f * l * q * (1.0 - 0.10 * q), g.y + (-0.80 + 1.35 * w) * size * q * (1.15 - 0.6 * q) + (t * 2.3 - q * 5.2 + w * 1.9).sin() * size * 0.26 * q) }).collect(); self.lua(&dd, size * (0.21 + 0.016 * r), alpha(mix(c, BLACK, 0.10), dim), mix(c, WHITE, 0.30));
        if j == 1 && m.r[BAO] >= 4 { for q in 0..2 { let s = q as f32 * 2.0 - 1.0; self.fx_cloud(x + s * size * 0.55 + (t * 0.9 + s).sin() * size * 0.12, y + size * (0.86 + 0.05 * s), size * 0.78, size * 0.30, alpha(mix(c, WHITE, 0.62), 0.36 * dim), WHITE, 0.4, q as f32 * 3.0); } }
    }
    /// phần trước mặt cá
    pub fn mac_ca_truoc(&self, k: &str, lk: &Look, x: f32, y: f32, size: f32, face: f32, ph: f32, tilt: f32, dim: f32) {
        let m = &lk.mac; if !lk.van || !m.co() || dim < 0.35 || size * self.s < 30.0 { return; } let t = get_time() as f32; let p = vec2(x, y); let f = if face < 0.0 { -1.0 } else { 1.0 }; let d = crate::ca::dau(k, lk, x, y, size, face, ph, tilt);
        if let Some(d) = &d {
            let len = if f < 0.0 { vec2(-d.mui.y, d.mui.x) } else { vec2(d.mui.y, -d.mui.x) }; let goc = if f < 0.0 { (-d.mui.y).atan2(-d.mui.x) } else { d.mui.y.atan2(d.mui.x) };
            if m.r[BOI] > 0 && !m.nhe && !self.lq { let z = size * 0.62; let c = d.dinh + len * -d.day * 0.93 - d.mui * size * 0.12; let g = (t * 1.9).sin() * 0.20 + tilt * 0.5; let q = c + vec2(-g.sin(), g.cos()) * z * 0.36; self.boi_sang(m, c + vec2(-g.sin(), g.cos()) * z * 0.45, size * 0.42, t, dim); self.vat(BOI, m.r[BOI], q, z, g, f, dim); }
            if m.r[QUAN] > 0 { let z = size * 0.74 * (d.day / (size * 0.8)).clamp(0.70, 1.15); let q = d.dinh + len * z * 0.33; self.vat(QUAN, m.r[QUAN], q, z, goc, f, dim); if !m.nhe && m.r[QUAN] >= 2 { let u = (t * 0.4).fract(); self.fx_star(q.x + len.x * z * 0.3, q.y + len.y * z * 0.3, z * 0.75 * (u * PI).sin(), Color::new(1.0, 0.98, 0.9, 0.85 * dim * (u * PI).sin())); } }
        }
        if m.nhe || self.lq { return; } if m.r[GIAP] > 0 { self.giap_sang(m, p, size * 1.32, t, dim); } if m.r[CHAU] > 0 { self.vong_chau(m, p, size * 1.62, size * 0.60, size * 0.46, t, dim, false); }
    }

    /// người: phần sau lưng. cho(a, b) đổi điểm của tranh (tính từ tâm người, người cao 620) ra màn hình, z là cỡ một điểm
    pub fn mac_ng_sau(&self, m: &Mac, cho: &dyn Fn(f32, f32) -> Vec2, dau: Vec2, z: f32, ben: f32, t: f32, a: f32) {
        self.du_bo_sang(m, cho(0.0, -30.0), 265.0 * z, t, a); if m.r[BAO] >= 4 { let c = m.mau(BAO); for q in 0..3 { let s = q as f32 - 1.0; let p = cho(s * 120.0 + (t * 0.8 + s * 2.0).sin() * 16.0, 292.0 + 10.0 * (s * 2.0).cos()); self.fx_cloud(p.x, p.y, 150.0 * z, 58.0 * z, alpha(mix(c, WHITE, 0.62), 0.36 * a), WHITE, 0.4, q as f32 * 3.0); } }
        if m.r[KIEM] > 0 { self.quat_kiem(m, cho(-20.0, -70.0), 330.0 * z, -0.14 * ben, t, a); } if m.r[QUAN] > 0 { self.quan_sang(m, dau, 118.0 * z, t, a); } if m.r[CHAU] > 0 { self.vong_chau(m, cho(0.0, 30.0), 265.0 * z, 74.0 * z, 78.0 * z, t, a, true); }
    }
    pub fn mac_ng_truoc(&self, m: &Mac, cho: &dyn Fn(f32, f32) -> Vec2, dau: Vec2, ngoc: Vec2, z: f32, t: f32, a: f32) {
        if m.r[GIAP] > 0 { self.giap_sang(m, cho(0.0, -20.0), 300.0 * z, t, a); } if m.r[BOI] > 0 { self.boi_sang(m, ngoc, 56.0 * z, t, a); } if m.r[QUAN] >= 2 { let u = (t * 0.4).fract(); let k = (u * PI).sin(); self.fx_star(dau.x, dau.y - 74.0 * z, 64.0 * z * k, Color::new(1.0, 0.98, 0.9, 0.9 * a * k)); } if m.r[CHAU] > 0 { self.vong_chau(m, cho(0.0, 30.0), 265.0 * z, 74.0 * z, 78.0 * z, t, a, false); }
    }
}
/// nền và màu nhuộm của lớp đồ trên người: vải, kim loại
pub fn nhuom(m: &Mac, i: usize) -> (Color, Color) { if m.r[i] == 7 { return (hex("#d9cdb4"), hex("#f4d894")); } let c = m.mau(i); (mix(c, BLACK, 0.16), mix(c, WHITE, 0.34)) }

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn do_dang_mac() {
        let mut f = Fish::new("koi"); assert!(!cua(&f).co()); let e = |i: usize, r: usize, p: u32| Equip { i, r, v: 10.0, p }; f.eq.insert("0".into(), e(0, 6, 15)); let m = cua(&f); assert_eq!((m.r[0], m.p, m.bo), (7, 15, 0)); for i in 1..6 { f.eq.insert(i.to_string(), e(i, 2, 3)); }
        let m = cua(&f); assert_eq!((m.bo, m.p), (3, 5)); f.o = "mien".into(); assert_eq!(cua(&f).r[QUAN], 0); for r in 0..=7u8 { assert!(so_kiem(r) <= 7 && (r == 0) == (so_kiem(r) == 0) && (r == 0) == (so_chau(r) == 0)); }
    }
}
