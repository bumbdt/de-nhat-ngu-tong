// Nhân dạng (hóa hình): tranh trọn người (assets/nguoi.webp, mặt nạ nguoi_mn.webp, đóng gói bởi tools/tranh_ai/nguoi.py).
// Áo nhuộm theo màu thân cá, dải lụa và vây tai theo màu vây (hàm `giao` trong shader ở fx.rs). Vải uốn theo lưới, phần cứng đứng yên;
// bản thể là con cá nhỏ bơi quanh người, nên nhìn là biết ai hóa thành.
use crate::draw::{alpha, mix, Gfx};
use crate::fish::{Fish, Look};
use crate::fx::{grid, pack, vx, GIAO};
use crate::nguoi_bang::{Hinh, CAO, HINH, NX, NY, RONG};
use macroquad::prelude::*;

/// dáng của một nhân dạng: vai trò, nam hay nữ, có vầng sáng sau đầu không
#[derive(Clone, Debug)]
pub struct Dang { pub hh: String, pub nu: bool, pub sung: bool }
/// nam hay nữ: theo lựa chọn của người chơi, chưa chọn thì cố định theo mã của con cá
pub fn nu(f: &Fish) -> bool { match f.gt { 1 => false, 2 => true, _ => f.id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) / 3 % 2 == 1 } }
pub fn dang(f: &Fish) -> Dang { Dang { hh: f.hh.clone(), nu: nu(f), sung: f.cg >= 8 || f.hl > 0 } }
/// chiều cao phần trên tâm, tính theo size (để đặt nhãn phía trên đầu); tâm hình ở giữa đỉnh đầu và gót chân
pub const DINH: f32 = 1.52;
const CAO_NG: f32 = 3.0; // người cao gấp mấy lần size

fn lum(c: Color) -> f32 { c.r * 0.3 + c.g * 0.59 + c.b * 0.11 }
/// màu vai áo, màu gấu áo (thân cá, gấu ngả sang màu hoa văn hay đầu kia của dải màu) và màu lụa (vây). Tối quá hay trùng nhau quá thì tách ra cho còn thấy nếp vải
fn mau(lk: &Look) -> (Color, Color, Color) {
    let ro = |a: Color| { let l = lum(a); if l < 0.20 { mix(a, Color::new(0.55, 0.60, 0.75, 1.0), 0.20 - l * 0.5) } else { a } }; let (a, g) = if lk.m.len() >= 2 { (lk.m[lk.m.len() / 2], *lk.m.last().unwrap()) } else if !lk.p.is_empty() && lk.p != "scale" { (lk.a, mix(lk.a, lk.k, 0.62)) } else { (lk.a, mix(lk.a, lk.f, 0.30)) }; let (a, g) = (ro(a), ro(g));
    let f = if lk.fm.len() >= 2 { lk.fm[lk.fm.len() / 2] } else { lk.f }; let l = lum(f); let f = if l < 0.42 { mix(f, WHITE, (0.42 - l) * 0.9) } else { f }; let gan = (a.r - f.r).abs() + (a.g - f.g).abs() + (a.b - f.b).abs(); (a, g, if gan < 0.35 { mix(f, WHITE, 0.35) } else { f })
}
fn hinh(vai: &str, nu: bool) -> Option<&'static Hinh> { let (v, g) = (vai, if nu { "_1" } else { "_0" }); HINH.iter().find(|h| h.0.strip_suffix(g) == Some(v)).map(|h| &h.1) }

impl Gfx {
    /// vẽ một nhân dạng. (x, y): tâm hình; size: nửa thân cá; face từ -1 tới 1; t: nhịp bơi; tilt: góc nghiêng; sang: 0..1 loé trắng lúc vừa hóa hình
    pub fn nguoi(&self, k: &str, lk: &Look, d: &Dang, x: f32, y: f32, size: f32, face: f32, t: f32, tilt: f32, dim: f32, sang: f32) {
        let Some(h) = hinh(&d.hh, d.nu).filter(|_| self.ng && self.fx.is_some()) else { self.fish(k, lk, x, y, size, face, t, tilt, dim); return };
        let z = size * CAO_NG / h.cao; let fc = if face.abs() < 0.16 { 0.16 * if face < 0.0 { -1.0 } else { 1.0 } } else { face }; let ben = if fc < 0.0 { -1.0 } else { 1.0 };
        let g = tilt * 0.34 * ben + (t * 0.9).sin() * 0.016; let (cs, sn) = (g.cos(), g.sin()); let nhun = (t * 1.2).sin() * 5.0; let tp = |p: Vec2| -> Vec2 { let (px, py) = (p.x - h.tam[0], p.y - h.tam[1] + nhun); vec2(x + (px * cs - py * sn) * z * fc, y + (px * sn + py * cs) * z) };
        let (_, _, c2) = mau(lk); let br = 0.3 + 0.7 * dim; let to = z * self.s; let dep = !self.lq && dim > 0.6 && to > 0.10;
        // bản thể bơi quanh người: nửa vòng sau lưng, nửa vòng trước mặt
        let a = t * 0.55 + lk.a.r * 9.0; let (ca, sa) = (a.cos(), a.sin()); let ban = |g: &Gfx| { let p = tp(vec2(h.tam[0] + ca * 215.0, h.tam[1] + 95.0 + sa * 46.0)); let to = size * (0.21 + 0.035 * sa); g.fx_quang(p.x, p.y, to * 2.6, alpha(mix(c2, WHITE, 0.4), 0.30)); let mut nho = lk.clone(); nho.van = false; g.fish(k, &nho, p.x, p.y, to, if sa * ben > 0.0 { -1.0 } else { 1.0 }, t * 1.6, sa * ca * 0.25, dim); };
        if dep { self.ph_sau(if lk.van { lk.r } else { 0 }, x, y - size * 0.30, size * 0.92, t, dim, lk.sk == 0 || crate::skin::SY[lk.sk as usize - 1].v.0.is_empty()); } if lk.sk > 0 && dep { self.y_sau(lk.sk as usize - 1, x, y - size * 0.05, size, face, t, dim); }
        if dep { self.fx_quang(x, y, size * 1.75, alpha(mix(c2, WHITE, 0.35), 0.20)); if sa < 0.0 { ban(self); } }
        if d.sung && dep && lk.r < 3 { let p = tp(vec2(h.dau[0], h.dau[1] - 6.0)); self.fx_circle(p.x, p.y, 92.0 * z, 1.0, alpha(mix(c2, Color::new(1.0, 0.86, 0.50, 1.0), 0.55), 0.62)); self.fx_quang(p.x, p.y, 120.0 * z, Color::new(1.0, 0.88, 0.55, 0.34)); }
        self.than_nguoi(h, lk, t, br, sang, &tp);
        if dep { self.thuat(&d.hh, c2, z, t, tp(vec2(h.sang[0], h.sang[1]))); if sa >= 0.0 { ban(self); } if lk.sk > 0 { self.y_truoc(lk.sk as usize - 1, x, y, size, t, dim); } }
    }
    /// người: vải càng xa phần cứng càng bay, sóng chạy dần ra mép. tp đổi điểm của tranh ra chỗ trên màn hình
    fn than_nguoi(&self, h: &Hinh, lk: &Look, t: f32, br: f32, sang: f32, tp: &dyn Fn(Vec2) -> Vec2) {
        let (c1, c1b, c2) = mau(lk); let s = self.s; let n = vec4(GIAO, pack(c2), br, sang); let (rw, rh) = (RONG as f32, CAO as f32 * 4.0 / 3.0); let mut v = Vec::with_capacity(NX * NY);
        for j in 0..NY { let b = j as f32 / (NY - 1) as f32; let q = ((b - 0.42) / 0.40).clamp(0.0, 1.0); let c = alpha(mix(c1, c1b, q * q * (3.0 - 2.0 * q)), 1.0); for i in 0..NX { let a = i as f32 / (NX - 1) as f32; let p = vec2(a * h.o[2], b * h.o[3]); let w = h.bay[j * NX + i] as f32 / 255.0; let r = p - vec2(h.tam[0], h.tam[1]); let ph = t * 2.0 - r.length() * 0.012 + p.y * 0.006;
            let bay = vec2(ph.sin() * 13.0 + (ph * 1.7 + 1.0).sin() * 4.0, (ph * 0.9 + 0.8).cos() * 9.0) * w; let tho = vec2(r.x * 0.010 * (t * 1.4).sin() * (1.0 - (r.y / 190.0 + 0.9).powi(2)).max(0.0), 0.0); let q = tp(p + bay + tho); v.push(vx(q * s, (h.o[0] + p.x) / rw, (h.o[1] + p.y) / rh, c, n)); } }
        grid(v, NX);
    }
    /// chân dung: khuôn mặt nằm giữa ô (x, y), r: nửa ô. Trả về false khi không có tranh
    pub fn nguoi_mat(&self, lk: &Look, d: &Dang, x: f32, y: f32, r: f32, t: f32, dim: f32) -> bool {
        let Some(h) = hinh(&d.hh, d.nu).filter(|_| self.ng && self.fx.is_some()) else { return false }; let z = r * 0.0172; let nhun = (t * 1.2).sin() * 1.6;
        self.than_nguoi(h, lk, t, 0.3 + 0.7 * dim, 0.0, &|p| vec2(x + (p.x - h.dau[0] - 4.0) * z, y + (p.y - h.dau[1] - 10.0 + nhun) * z)); true
    }
    /// chút linh quang riêng của từng vai trò, đặt ở chỗ lóe sáng ghi trong bảng (mũi thương, quạt, phù trận, lưỡi dao, khiên)
    fn thuat(&self, vai: &str, c: Color, z: f32, t: f32, p: Vec2) {
        match vai {
            "tran" => { self.fx_circle(p.x, p.y, 74.0 * z, 0.94, alpha(mix(c, Color::new(1.0, 0.85, 0.45, 1.0), 0.6), 0.85)); self.fx_star(p.x, p.y, 64.0 * z * (1.0 + 0.2 * (t * 2.6).sin()), Color::new(1.0, 0.92, 0.66, 0.65)); }
            "su" => for i in 0..4 { let q = (t * 0.16 + i as f32 * 0.27).fract(); self.fx_star(p.x + ((t + i as f32 * 2.0).sin() * 26.0 + q * 34.0) * z, p.y - (q * 96.0 - i as f32 * 9.0) * z, 22.0 * z * (q * 3.14).sin(), alpha(mix(c, WHITE, 0.4), 0.9)); },
            _ => { let q = (t * 0.30 + p.x * 0.01).fract(); let m = ((1.0 - q * 2.2).max(0.0) * q * 9.0).min(1.0); self.fx_star(p.x, p.y, (26.0 + 46.0 * m) * z, Color::new(1.0, 0.97, 0.86, 0.35 + 0.6 * m)); }
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn du_hinh() { // mọi vai trò, cả nam lẫn nữ, đều có tranh nằm gọn trong ảnh; ảnh màu và mặt nạ khớp cỡ
        for (k, _, _) in crate::deba::HH { for g in [false, true] { let h = hinh(k, g).unwrap_or_else(|| panic!("thiếu hình {} {}", k, g)); assert!(h.o[0] >= 0.0 && h.o[1] >= 0.0 && h.o[0] + h.o[2] <= RONG as f32 && h.o[1] + h.o[3] <= CAO as f32); assert!(h.cao > 400.0 && h.bay.iter().any(|&b| b > 60) && h.bay.iter().any(|&b| b < 10), "{} {}", k, g); } }
        let m = crate::tranh::doc_nguoi().unwrap(); assert_eq!((m.width as usize, m.height as usize), (RONG, CAO * 4 / 3));
    }
    #[test]
    fn nam_nu_on_dinh() { let mut f = Fish::new("koi"); let a = nu(&f); assert_eq!(a, nu(&f.clone())); f.gt = 1; assert!(!nu(&f)); f.gt = 2; assert!(nu(&f)); let j = serde_json::to_string(&f).unwrap(); let g: Fish = serde_json::from_str(&j).unwrap(); assert_eq!(g.gt, 2); }
}
