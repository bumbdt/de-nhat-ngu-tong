// Cá bằng tranh (assets/ca.webp, sinh bởi tools/tranh_ai/ca.py). Mỗi loài một tranh, ba kênh màu là ba phần (thân, vây, trung tính);
// shader `ca()` nhuộm theo gen rồi thêm hoa văn, ánh ngũ sắc theo phẩm. Ở đây chỉ lo cái lưới: uốn thân khi bơi, vây trễ nhịp, đuôi đôi, sừng, râu, bờm.
use super::*;
use crate::ca_bang::{Cb, CH, COT, CW, HANG, T};
use crate::fish::Look;
use crate::fx::{grid, pack, vx, CA, CAY};
use macroquad::prelude::Vertex;

pub fn o(k: &str) -> Option<&'static Cb> { T.binary_search_by(|p| p.0.cmp(k)).ok().map(|i| &T[i].1) }
/// giá trị ở vị trí u (0 gốc đuôi, 1 mũi) của một dãy trạm
fn tram(v: &[f32], u: f32) -> f32 { let z = u.clamp(0.0, 1.0) * (v.len() - 1) as f32; let i = (z as usize).min(v.len() - 2); let q = z - i as f32; let q = q * q * (3.0 - 2.0 * q); v[i] + (v[i + 1] - v[i]) * q }

/// chỗ gắn đồ trên đầu cá: mắt, đỉnh đầu ngay trên mắt, hướng về phía mũi men theo trán, và bề dày của đầu
pub struct Dau { pub mat: Vec2, pub dinh: Vec2, pub mui: Vec2, pub day: f32 }
/// tính theo đúng cái lưới trong `ca_ve` (cùng cách uốn thân), nên mũ và kính nhúc nhích cùng con cá
pub fn dau(k: &str, lk: &Look, x: f32, y: f32, size: f32, face: f32, t: f32, tilt: f32) -> Option<Dau> {
    let b = o(k)?; let len = size * 2.3 * b.co * (shape(k)["len"].as_f64().unwrap_or(1.0) as f32).powf(0.6); let py = len / (b.duoi - b.mui) * (1.0 + (lk.h.clamp(0.7, 1.4) - 1.0) * 0.6);
    let fc = if face.abs() < 0.16 { 0.16 * if face < 0.0 { -1.0 } else { 1.0 } } else { face }; let (cs, sn) = (tilt.cos(), tilt.sin());
    let cho = |u: f32, ly: f32| { let q = 1.0 - u; let (lx, ly) = ((u - 0.5) * len * fc, ly + (t * 6.0 + u * 4.2).sin() * size * (0.012 + 0.085 * q * q)); vec2(x + lx * cs - ly * sn, y + lx * sn + ly * cs) };
    let u = ((b.duoi - b.mat[0]) / (b.duoi - b.mui)).clamp(0.4, 1.0); let v = (u - 0.05).min(0.93); let l = |u: f32| -tram(&b.tr, u) * py;
    Some(Dau { mat: cho(u, (b.mat[1] - b.truc) * py), dinh: cho(v, l(v)), mui: (cho(v + 0.07, l(v + 0.07)) - cho(v - 0.10, l(v - 0.10))).normalize_or_zero(), day: (tram(&b.tr, v) + tram(&b.du, v)) * py })
}

/// từ giữa thân ra tới ngọn đuôi, ra tới mũi: để biết con cá chiếm bao nhiêu bề ngang
pub fn dai(k: &str, lk: &Look, size: f32) -> (f32, f32) {
    let Some(b) = o(k).or_else(|| o("bay")) else { return (size * 1.6, size * 1.2) }; let len = size * 2.3 * b.co * (shape(k)["len"].as_f64().unwrap_or(1.0) as f32).powf(0.6); let px = len / (b.duoi - b.mui); let tk = 1.0 + (lk.t.clamp(0.6, 1.9) - 1.0) * 0.45;
    (0.5 * len + (b.bo[2] - b.duoi).max(0.0) * px * tk, 0.5 * len + (b.mui - b.bo[0]).max(0.0) * px)
}

impl Gfx {
    /// vẽ cá bằng tranh; false nếu máy không chạy được shader. (x, y) giữa thân, size nửa thân, face 1 quay phải, -1 quay trái, ở giữa là đang quay đầu
    pub fn ca_ve(&self, k: &str, lk: &Look, x: f32, y: f32, size: f32, face: f32, t: f32, tilt: f32, dim: f32) -> bool {
        if self.fx.is_none() { return false; } let Some(b) = o(k).or_else(|| o("bay")) else { return false }; let s = self.s;
        let len = size * 2.3 * b.co * (shape(k)["len"].as_f64().unwrap_or(1.0) as f32).powf(0.6); let px = len / (b.duoi - b.mui); // một điểm ảnh trong ô dài bao nhiêu
        let (sy, dk, tk) = (1.0 + (lk.h.clamp(0.7, 1.4) - 1.0) * 0.6, 1.0 + (lk.d.clamp(0.5, 2.2) - 1.0) * 0.45, 1.0 + (lk.t.clamp(0.6, 1.9) - 1.0) * 0.45);
        let fc = if face.abs() < 0.16 { 0.16 * if face < 0.0 { -1.0 } else { 1.0 } } else { face }; let (cs, sn) = (tilt.cos(), tilt.sin());
        let tp = |lx: f32, ly: f32| -> Vec2 { let lx = lx * fc; vec2(x + lx * cs - ly * sn, y + lx * sn + ly * cs) * s };
        let toi = 0.3 + 0.7 * dim; let nhat = anhsang::nhat(); let toi = if nhat < 1.0 { 0.85 } else { toi }; let am = if nhat < 1.0 { nhat } else if dim < 0.6 { 0.35 + dim } else { 1.0 }; let dv = |c: Color| Color::new((c.r * toi).clamp(0.03, 0.97), (c.g * toi).clamp(0.03, 0.97), (c.b * toi).clamp(0.03, 0.97), 1.0);
        // sống lưng: sóng lớn dần về đuôi, qua gốc đuôi thì tăng chậm lại
        let song = |u: f32| { let q = 1.0 - u; let a = if u >= 0.0 { 0.012 + 0.085 * q * q } else { 0.097 + 0.13 * -u }; (t * 6.0 + u * 4.2).sin() * size * a };
        let (len_, bung) = (|u: f32| tram(&b.tr, u) * if u < 0.0 { (1.0 + u * 1.6).max(0.3) } else { 1.0 }, |u: f32| tram(&b.du, u) * if u < 0.0 { (1.0 + u * 1.6).max(0.3) } else { 1.0 });
        let ngang = |u: f32| if u >= 0.0 { (u - 0.5) * len } else { -0.5 * len + u * len * tk * (0.95 + 0.07 * (t * 6.0 - 1.2).sin()) };
        // màu
        let grad = |v: &Vec<Color>, q: f32| { let z = q * (v.len() - 1) as f32; let i = (z.floor() as usize).min(v.len() - 2); mix(v[i], v[i + 1], z - i as f32) };
        let (f0, f1) = if lk.fm.len() >= 2 { (*lk.fm.last().unwrap(), lk.fm[0]) } else { (mix(lk.f, lk.a, 0.35), mix(lk.f, WHITE, 0.25)) }; let (f0, f1) = (dv(mix(f0, lk.f, 0.45)), dv(f1));
        // mặc thiên y thì hoa văn và phẩm nhường chỗ cho số chất liệu
        let ao = lk.sk as usize; let loai = if ao > 0 { CAY } else { CA }; if nhat >= 1.0 { self.mac_ca_sau(k, lk, x, y, size, face, t, tilt, dim); self.ph_sau(if lk.van { lk.r } else { 0 }, x, y, size, t, dim, ao == 0 || crate::skin::SY[ao - 1].v.0.is_empty()); if ao > 0 { self.y_sau(ao - 1, x, y, size, face, t, dim); } }
        let hoa = match lk.p.as_str() { "dot" => 1.0, "band" => 2.0, "tiger" => 3.0, "patch" => 4.0, "line" | "stripe" => 5.0, "flame" => 6.0, "star" => 7.0, _ => 0.0 };
        let sau6 = if ao > 0 { crate::skin::SY[ao - 1].m } else { hoa + 8.0 * lk.r.min(7) as f32 }; let ma = sau6 + 64.0 * (am * 15.0).round() + 1024.0 * (b.mui / 16.0).round().clamp(0.0, 15.0) + 16384.0 * ((b.duoi - b.mui) / 16.0).round().clamp(1.0, 31.0);
        let nor = vec4(loai + 32.0 * ma, pack(dv(lk.k)), pack(f0), pack(f1)); let (cx0, cy0) = ((b.i % COT) as f32 * CW, (b.i / COT) as f32 * CH); let (aw, ah) = (COT as f32 * CW, HANG as f32 * CH); let [bx0, by0, bx1, by1] = b.bo;
        // một mảng lưới từ cột c0 tới c1 (điểm ảnh trong ô); xo: góc xoay thêm quanh gốc đuôi
        let mang = |c0: f32, c1: f32, n: usize, xo: f32| { let mut v: Vec<Vertex> = Vec::with_capacity((n + 1) * 7); let (xs, xc) = xo.sin_cos();
            for i in 0..=n { let cx = c0 + (c1 - c0) * i as f32 / n as f32; let u = (b.duoi - cx) / (b.duoi - b.mui); let (l, d) = (len_(u), bung(u)); let (yt, yb) = ((b.truc - l).max(by0 + 2.0), (b.truc + d).min(by1 - 2.0)); let so = song(u); let lx = ngang(u);
                let (ct, cb) = if lk.m.len() >= 2 { let c = grad(&lk.m, u.clamp(0.0, 1.0)); (mix(c, BLACK, 0.06), mix(c, lk.b, 0.6)) } else { (lk.a, lk.b) };
                for cy in [by0, (by0 + yt) * 0.5, yt, (yt * 2.0 + yb) / 3.0, (yt + yb * 2.0) / 3.0, yb, (yb + by1) * 0.5, by1] {
                    let w = if cy < b.truc { (cy - b.truc) / l.max(1.0) } else { (cy - b.truc) / d.max(1.0) }; // w: -1 lưng, 1 bụng
                    let mut ly = (cy - b.truc) * px * sy; if cy < yt { ly = (yt - b.truc) * px * sy + (cy - yt) * px * dk; }
                    let xa = if cy < yt { yt - cy } else if cy > yb { cy - yb } else { 0.0 } * px; let gio = (t * 4.0 + u * 5.0 - xa / size * 2.5).sin() * 0.11 * xa; // vây trễ nhịp
                    let (mut qx, mut qy) = (lx + gio - if u >= 0.0 { xa * 0.05 } else { 0.0 }, ly + so); if xo != 0.0 { let (ox, oy) = (-0.5 * len, song(0.0)); let (a, c) = (qx - ox, qy - oy); qx = ox + a * xc - c * xs; qy = oy + a * xs + c * xc; }
                    let z = ((w + 0.45) / 1.3).clamp(0.0, 1.0); let c = dv(mix(ct, cb, z * z * (3.0 - 2.0 * z))); 
                    v.push(vx(tp(qx, qy), (cx0 + cx) / aw, (cy0 + cy) / ah, Color::new(c.r, c.g, c.b, (w * 0.5 + 0.5).clamp(0.0, 1.0)), nor));
                } }
            grid(v, 8); };
        if lk.x.contains('k') { mang(b.duoi - 6.0, bx1, 6, -0.42); mang(b.duoi - 6.0, bx1, 6, 0.42); }
        // mảnh rời gắn vào thân (tên bắt đầu bằng _): g gốc gắn, rong bề ngang, goc góc xoay, uon độ uốn ở ngọn, than màu cho phần kênh R
        let manh = |ten: &str, g: Vec2, rong: f32, ep: f32, goc: f32, uon: f32, than: Color, sau: f32| { let Some(m) = o(ten) else { return }; let [x0, y0, x1, y1] = m.bo; let k = rong / (x1 - x0); let (mx, my) = ((m.i % COT) as f32 * CW, (m.i / COT) as f32 * CH); let nn = vec4(loai + 32.0 * (if ao > 0 { sau6 } else { 8.0 * lk.r.min(7) as f32 } + 64.0 * (am * 15.0).round() + 16384.0 * 31.0), pack(than), pack(mix(f0, BLACK, sau)), pack(mix(f1, BLACK, sau * 0.7))); let mut v = Vec::with_capacity(9 * 7);
            for i in 0..=8 { for j in 0..=6 { let (cx, cy) = (x0 + (x1 - x0) * i as f32 / 8.0, y0 + (y1 - y0) * j as f32 / 6.0); let d = vec2((cx - m.mat[0]) * ep, cy - m.mat[1]) * k; let q = d.length() / rong; let a = goc + uon * q * q; let (c, e) = (a.cos(), a.sin()); v.push(vx(tp(g.x - d.x * c - d.y * e, g.y + d.y * c - d.x * e), (mx + cx) / aw, (my + cy) / ah, Color::new(than.r, than.g, than.b, 0.35), nn)); } } grid(v, 7); };
        // vây bướm: hai cánh vây lớn, cánh xa vẽ trước thân
        let canh = |sau: bool| { let (l, d) = (len_(0.68) * px * sy, bung(0.68) * px * sy); let fl = (t * 3.0 + if sau { 1.4 } else { 0.0 }).sin(); let g = vec2(ngang(if sau { 0.70 } else { 0.66 }), song(0.68) + (d - l) * 0.3 + d * if sau { 0.25 } else { 0.12 }); manh("_canh", g, size * 1.24, 1.0, -0.10 + fl * 0.20 + if sau { -0.24 } else { 0.0 }, (t * 3.0 - 1.1 + if sau { 1.4 } else { 0.0 }).sin() * 0.30, f0, if sau { 0.40 } else { 0.0 }); };
        if lk.x.contains('b') { canh(true); }
        // bờm lửa sau gáy
        if lk.x.contains('m') { let (c0, c1) = (dv(hex("#ff5a1e")), dv(hex("#ffe08a"))); for i in 0..7 { let u = 0.56 + i as f32 * 0.048; let o = vec2(ngang(u), song(u) - len_(u) * px * sy * 0.86); let l = size * (0.62 + 0.2 * (t * 5.0 + i as f32 * 1.7).sin()); let nn = vec4(1.0 + 32.0, pack(c1), 0.0, 192.8); let mut v = vec![]; for j in 0..=6 { let q = j as f32 / 6.0; let w = size * 0.13 * (1.0 - q); let p = vec2(o.x - q * l * 0.75 + (t * 7.0 + q * 5.0 + i as f32).sin() * size * 0.06 * q, o.y - q * l * 0.7); for (e, g) in [(-w, 0.06), (w, 0.94)] { v.push(vx(tp(p.x + e, p.y), q * 0.93, g, c0, nn)); } } grid(v, 2); } }
        mang(bx0, bx1, 20, 0.0);
        // giáp: nửa thân trước lát kim loại cùng vảy của chính con cá, hai mép nẹp vàng, uốn theo thân
        if lk.mac.r[1] > 0 && size * s > 26.0 { let r = lk.mac.r[1] as usize - 1; let c = crate::mac::mau_do(r); let (k1, k2, ve) = (dv(mix(c, WHITE, if r == 6 { 0.5 } else { 0.10 })), dv(mix(c, BLACK, 0.45)), if r == 3 { hex("#fff0c0") } else if r == 0 { hex("#5a646c") } else { hex("#f0c050") });
            let giap = |u0: f32, u1: f32, n: usize, a: Color, b_: Color, ph: f32| { let ma = ph * 8.0 + 64.0 * (am * 15.0).round() + 1024.0 * (b.mui / 16.0).round().clamp(0.0, 15.0) + 16384.0 * ((b.duoi - b.mui) / 16.0).round().clamp(1.0, 31.0); let nn = vec4(CA + 32.0 * ma, 0.0, pack(f0), pack(f1)); let mut v = Vec::with_capacity((n + 1) * 5);
                for i in 0..=n { let u = u0 + (u1 - u0) * i as f32 / n as f32; let cx = b.duoi - u * (b.duoi - b.mui); let (l, d) = (len_(u), bung(u)); let so = song(u); for j in 0..5 { let z = j as f32 / 4.0; let cy = b.truc - l + (l + d) * z; let w = if cy < b.truc { (cy - b.truc) / l.max(1.0) } else { (cy - b.truc) / d.max(1.0) }; let c = mix(a, b_, z * z); v.push(vx(tp(ngang(u), (cy - b.truc) * px * sy + so), (cx0 + cx) / aw, (cy0 + cy) / ah, Color::new(c.r, c.g, c.b, (w * 0.5 + 0.5).clamp(0.0, 1.0)), nn)); } } grid(v, 5); };
            giap(0.44, 0.76, 8, k1, k2, (r + 1).min(6) as f32); let (v1, v2) = (dv(mix(ve, WHITE, 0.25)), dv(mix(ve, BLACK, 0.3))); for (u, w) in [(0.44, 0.016), (0.60, 0.008), (0.76, 0.018)] { giap(u - w, u + w, 1, v1, v2, 5.0); } }
        if lk.x.contains('b') { canh(false); }
        // sừng rồng
        if lk.x.contains('s') { let g = vec2(ngang(0.86), song(0.86) - len_(0.86) * px * sy * 0.78); manh("_sung", g, size * 0.86, 0.80, 0.10, 0.0, dv(hex("#e9c987")), 0.0); }
        // râu rồng
        if lk.x.contains('r') { let y0 = (bung(0.95) - len_(0.95)) * 0.5 * px * sy + bung(0.95) * px * sy * 0.25; let c = { let c = dv(hex("#ffe2a0")); alpha(c, 0.95 * am) };
            for sd in [-0.35f32, 1.0] { let mut v = vec![]; for j in 0..=14 { let q = j as f32 / 14.0; let p = vec2(ngang(0.965) - q * size * 1.06, song(0.96) + y0 + (0.55 + sd * 0.4) * q * size * 0.55 + (t * 2.6 - q * 4.5 + sd).sin() * size * 0.16 * q + q * size * 0.16); let w = size * 0.050 * (1.0 - q * 0.7) + 0.5; for e in [-1.0f32, 1.0] { v.push(vx(tp(p.x, p.y + e * w), 0.0, e, c, vec4(6.0, 0.0, 2.0, 0.0))); } } grid(v, 2); } }
        // mắt phẩm cao tỏa sáng; đèn của cá lồng đèn
        let cho = |cx: f32, cy: f32| { let u = (b.duoi - cx) / (b.duoi - b.mui); let ly = if cy < b.truc - len_(u) { -len_(u) * px * sy + (cy - b.truc + len_(u)) * px * dk } else { (cy - b.truc) * px * sy }; tp(ngang(u), ly + song(u)) / s };
        if lk.r >= 3 && dim > 0.5 { let ic = match lk.r { 3 => hex("#ff8a3a"), 4 => hex("#ffe27a"), 5 => hex("#d07aff"), _ => hex("#8af0ff") }; let p = cho(b.mat[0], b.mat[1]); let r = (b.mat[2] * px).max(size * 0.05); self.fx_quang(p.x, p.y, r * 2.8, alpha(ic, 0.22 + 0.08 * (t * 1.3).sin())); self.fx_star(p.x + r * 0.3 * fc, p.y - r * 0.35, r * 0.9, alpha(ic, 0.22)); }
        if b.den[0] > 0.0 { let p = cho(b.den[0], b.den[1]); let q = 0.8 + 0.2 * (t * 2.3).sin(); self.fx_quang(p.x, p.y, size * 0.75, Color::new(0.55, 0.95, 1.0, 0.45 * q)); self.fx_star(p.x, p.y, size * 0.42 * q, Color::new(0.9, 1.0, 1.0, 1.0)); }
        if nhat >= 1.0 { self.mac_ca_truoc(k, lk, x, y, size, face, t, tilt, dim); } if ao > 0 { self.y_truoc(ao - 1, x, y, size, t, dim); }
        true
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn du_ca() { let d = crate::data::d(); for k in d["SP"].as_object().unwrap().keys() { let b = super::o(k); assert!(b.is_some(), "loài {} chưa có tranh", k); let b = b.unwrap(); assert!(b.duoi - b.mui > 60.0 && b.mat[0] > b.mui - 40.0, "{} đo sai thân", k); } for w in super::T.windows(2) { assert!(w[0].0 < w[1].0); } assert!(super::o("_canh").is_some() && super::o("_sung").is_some()); }
}
