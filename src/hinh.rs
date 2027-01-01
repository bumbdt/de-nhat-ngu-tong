// Hình chiêu: mỗi tuyệt kỹ một màn riêng, ghép từ tranh hiệu ứng (assets/chieu.webp, tools/tranh_ai/chieu.py), ánh sáng của shader và cách diễn (Kieu).
// Chỉ để nhìn: đòn trúng lúc nào do `nhip` quyết định, còn lại không đụng tới kết quả trận.
use crate::battle::Battle;
use crate::chieu::{Hq, Kieu, Sk};
use crate::chieu_anh::{CAO, RONG, T};
use crate::data::hex;
use crate::draw::{alpha, mix, Gfx};
use crate::fx::{grid, pack, vx, CHIEU};
use crate::vfx::{el_c, el_i, View};
use macroquad::prelude::*;
use std::f32::consts::PI;

/// một màn chiêu đang diễn: người ra chiêu, các mục tiêu (kèm cỡ), đội mình; t là giây đã chạy; to: hợp kích của hai con
pub struct Dien { pub s: &'static Sk, pub a: Vec2, pub foe: bool, pub tg: Vec<(Vec2, f32)>, pub al: Vec<(Vec2, f32)>, pub t: f32, pub d: f32, pub sd: f32, pub to: bool }
/// đòn trúng lúc nào sau khi bắt đầu diễn, cả màn dài bao lâu
pub fn nhip(k: Kieu) -> (f32, f32) { match k { Kieu::Roi => (0.50, 1.25), Kieu::Vu => (0.42, 1.40), Kieu::Bay => (0.52, 1.15), Kieu::No => (0.50, 1.40), Kieu::Moc => (0.34, 1.30), Kieu::Can => (0.50, 1.10), Kieu::Tia => (0.46, 1.10), Kieu::Quanh => (0.25, 1.50), Kieu::Troi => (0.72, 1.70), Kieu::Cuon => (0.45, 1.25), Kieu::Xet => (0.30, 1.25), Kieu::Cham => (0.20, 0.90), Kieu::Phun => (0.36, 1.20), Kieu::Dan => (0.36, 1.00) } }
fn danh(q: &Hq) -> bool { matches!(q, Hq::St(_) | Hq::Aoe(_) | Hq::Mul(..) | Hq::Lay(..) | Hq::Xuyen(_) | Hq::Lieu(_) | Hq::Khien(_) | Hq::Dem(..) | Hq::Dinh(_) | Hq::Lien(_) | Hq::Drain(_)) }
/// chiêu này có đánh ai không (không thì là chiêu giúp đội mình)
pub fn co_danh(s: &Sk) -> bool { s.q.iter().any(danh) }
/// chỉ đánh vào một con
fn mot_con(s: &Sk) -> bool { s.q.iter().filter(|q| danh(q)).all(|q| matches!(q, Hq::St(_) | Hq::Xuyen(_) | Hq::Lieu(_) | Hq::Dinh(_) | Hq::Lien(_))) }
/// số đòn của chiêu nhiều đòn
fn so_don(s: &Sk) -> usize { s.q.iter().find_map(|q| if let Hq::Mul(n, _) | Hq::Lay(n, _) = q { Some(*n as usize) } else { None }).unwrap_or(1) }

impl Battle {
    /// chỗ để đặt hình: boss vẽ bằng tranh đứng lệch vào trong và to hơn
    fn cho(&self, i: usize) -> (Vec2, f32) { let u = &self.u[i]; if u.sp.is_empty() { (vec2(u.x, u.y), if u.boss { 1.3 } else { 1.0 }) } else { (vec2(u.x - 56.0, u.y - 34.0), 1.55) } }
    /// bắt đầu diễn chiêu s của con a; trả về lúc đòn trúng
    pub fn dien(&mut self, s: &'static Sk, a: usize) -> f32 {
        let (t0, d) = nhip(s.ki); if !self.nhin { return t0; } let foe = self.u[a].foe; let mut l = self.phe(!foe);
        if co_danh(s) && mot_con(s) { let m = if s.q.iter().any(|q| matches!(q, Hq::Dinh(_))) { l.iter().copied().max_by(|&p, &q| self.u[p].hp.partial_cmp(&self.u[q].hp).unwrap()) } else { self.muc_khieu(foe).or_else(|| l.iter().copied().min_by(|&p, &q| self.u[p].hp.partial_cmp(&self.u[q].hp).unwrap())) }; l = m.into_iter().collect(); }
        let tg = l.iter().map(|&i| self.cho(i)).collect(); let al = self.phe(foe).iter().map(|&i| self.cho(i)).collect(); let v = Dien { s, a: self.cho(a).0, foe, tg, al, t: 0.0, d, sd: (crate::fish::r() * 40.0) as f32, to: self.cut2.is_some() }; self.dv.push(v); if self.dv.len() > 6 { self.dv.remove(0); } t0
    }
    pub fn dien_buoc(&mut self, dt: f32) {
        let mut nang: Option<bool> = None; for v in self.dv.iter_mut() { let t0 = nhip(v.s.ki).0; let o = v.t; v.t += dt; if o < t0 && v.t >= t0 && co_danh(v.s) { nang = Some(nang.unwrap_or(false) || v.to); } } self.dv.retain(|v| v.t < v.d);
        // đòn lớn vừa trúng: khựng một nhịp ngắn cho nặng tay, cách nhau ít nhất nửa giây
        if let Some(to) = nang { self.shake = self.shake.max(if to { 0.55 } else { 0.34 }); if self.dung.1 <= 0.0 { self.dung = (if to { 0.12 } else { 0.06 }, 0.5); } }
    }
    /// tia sét nối hai con
    pub fn set_noi(&mut self, a: usize, b: usize) { self.vis(crate::vfx::Vk::Noi, "moc", a, b, 0.42); }
    /// hình của phản ứng ngũ hành j trên con b
    pub fn phan_hinh(&mut self, j: usize, b: usize) { self.vis(crate::vfx::Vk::Pu(j as u8), ["hoa", "tho", "kim", "thuy", "moc"][j], b, b, 0.9); self.shake = self.shake.max(0.28); }
}

pub fn o(ten: &str) -> Option<&'static [f32; 4]> { T.binary_search_by(|p| p.0.cmp(ten)).ok().map(|i| &T[i].1) }
/// cách đặt một tranh: tâm, cỡ (rộng theo cao, cao), góc, lật, màu nhân, màu viền lúc tan, tan 0..1, sáng cộng 0..1, lấy phần dọc nào của tranh, uốn lượn (biên độ, pha)
#[derive(Clone, Copy)]
pub struct Dat { pub p: Vec2, pub z: Vec2, pub g: f32, pub lat: f32, pub c: Color, pub v: Color, pub tan: f32, pub sang: f32, pub cat: (f32, f32), pub uon: (f32, f32) }
impl Dat { pub fn moi(p: Vec2, h: f32, c: Color, v: Color) -> Dat { Dat { p, z: vec2(h, h), g: 0.0, lat: 1.0, c, v, tan: 0.0, sang: 0.0, cat: (0.0, 1.0), uon: (0.0, 0.0) } } }
impl Gfx {
    pub fn chieu(&self, ten: &str, d: Dat) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() || d.c.a <= 0.004 || d.tan >= 1.0 || d.z.y < 1.0 { return; }
        let s = self.s; let (w, h) = (d.z.x * q[2] / q[3], d.z.y); let (cs, sn) = (d.g.cos(), d.g.sin()); let n = vec4(CHIEU, pack(d.v), d.tan.clamp(0.0, 1.0), d.sang.clamp(0.0, 1.0)); let (v0, v1) = d.cat;
        let (nx, ny) = if d.uon.0 != 0.0 { (10usize, 2usize) } else { (1, 1) }; let mut l = Vec::with_capacity((nx + 1) * (ny + 1));
        for i in 0..=ny { let v = v0 + (v1 - v0) * i as f32 / ny as f32; for j in 0..=nx { let u = j as f32 / nx as f32; let a = (u - 0.5) * w * d.lat; let b = (v - 0.5) * h + if d.uon.0 != 0.0 { d.uon.0 * (1.0 - u * 0.75) * (d.uon.1 - u * 5.5).sin() } else { 0.0 }; l.push(vx(vec2(d.p.x + a * cs - b * sn, d.p.y + a * sn + b * cs) * s, (q[0] + u * q[2]) / RONG, (q[1] + v * q[3]) / CAO, d.c, n)); } }
        grid(l, nx + 1);
    }
    /// vẽ tranh và một vệt sáng quét chéo đúng theo hình món đồ. u: 0..1 là vệt đi hết món
    pub fn chieu_quet(&self, ten: &str, d: Dat, u: f32) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() || d.c.a <= 0.004 { return; } let s = self.s; let (w, h) = (d.z.x * q[2] / q[3], d.z.y); let (cs, sn) = (d.g.cos(), d.g.sin()); let n = vec4(CHIEU + 32.0, pack(d.v), q[0] + q[1] - 70.0 + (q[2] + q[3] + 140.0) * u, 0.0);
        grid([(-0.5f32, -0.5f32), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].iter().map(|&(a, b)| { let (x, y) = (a * w * d.lat, b * h); vx(vec2(d.p.x + x * cs - y * sn, d.p.y + x * sn + y * cs) * s, (q[0] + (a + 0.5) * q[2]) / RONG, (q[1] + (b + 0.5) * q[3]) / CAO, d.c, n) }).collect(), 2);
    }
    /// lửa ôm sát hình món đồ, luôn bốc lên trời dù món xoay hướng nào. d.c: màu lửa ngoài, d.v: màu lõi
    pub fn chieu_lua(&self, ten: &str, d: Dat) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() || d.c.a <= 0.004 || d.z.y < 8.0 { return; } let s = self.s; let (w, h) = (d.z.x * q[2] / q[3], d.z.y); let (cs, sn) = (d.g.cos(), d.g.sin()); let goi = |a: f32, b: f32| (a / 2.0).round() * 4096.0 + (b / 2.0).round();
        // hướng lùi để lấy mẫu là hướng xuống của màn hình, đổi về hệ của tranh, làm tròn tới một phần tám vòng
        let g = cs.atan2(sn * d.lat.signum()); let huong = (g / (std::f32::consts::PI / 4.0)).round().rem_euclid(8.0); let n = vec4(CHIEU + 32.0 * (2.0 + huong), pack(d.v), goi(q[0], q[1]), goi(q[0] + q[2], q[1] + q[3])); let (mx, my) = (0.5 + 34.0 / q[2], 0.5 + 34.0 / q[3]);
        grid([(-mx, -my), (mx, -my), (-mx, my), (mx, my)].iter().map(|&(a, b)| { let (x, y) = (a * w * d.lat, b * h); vx(vec2(d.p.x + x * cs - y * sn, d.p.y + x * sn + y * cs) * s, (q[0] + (a + 0.5) * q[2]) / RONG, (q[1] + (b + 0.5) * q[3]) / CAO, d.c, n) }).collect(), 2);
    }
    /// viền ô vuông bốc lửa, có dòng sáng chạy quanh; set: thêm tia sét bò trên mép
    pub fn vien_lua(&self, r: Rect, c: Color, loi: Color, set: bool) {
        if self.fx.is_none() || c.a <= 0.004 { return; } let s = self.s; let (w, h) = (r.w / 2.0, r.h / 2.0); let (x, y) = (r.x + w, r.y + h); let n = vec4(14.0 + if set { 64.0 } else { 32.0 }, pack(loi), w, h);
        // chỉ vẽ bốn dải quanh mép, bỏ ruột ô cho nhẹ máy
        let (a, b, t, d, e) = (w + 11.0, w - 10.0, h + 20.0, h - 10.0, h - 27.0); let day = h + 9.0; for (x0, y0, x1, y1) in [(-a, -t, a, -d), (-a, e, a, day), (-a, -d, -b, e), (b, -d, a, e)] { grid([(x0, y0), (x1, y0), (x0, y1), (x1, y1)].iter().map(|&(u, v)| vx(vec2(x + u, y + v) * s, u, v, c, n)).collect(), 2); }
    }
    /// tranh miệng thú há ra ngậm vào: dải giữa miệng giãn (mo > 0) hoặc ép lại (mo < 0), hai hàm vẫn liền nhau
    pub fn ngoam(&self, ten: &str, d: Dat, mo: f32) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() || d.c.a <= 0.004 || d.tan >= 1.0 || d.z.y < 1.0 { return; }
        let s = self.s; let (w, h) = (d.z.x * q[2] / q[3], d.z.y); let n = vec4(CHIEU, pack(d.v), d.tan.clamp(0.0, 1.0), d.sang.clamp(0.0, 1.0)); let mut l = Vec::with_capacity(22);
        for v in [0.0f32, 0.30, 0.46, 0.49, 0.52, 0.55, 0.58, 0.61, 0.65, 0.80, 1.0] { let z = kep((v - 0.46) / 0.19); let y = (v - 0.5) * h + mo * (2.0 * z * z * (3.0 - 2.0 * z) - 1.0); for u in [0.0f32, 1.0] { l.push(vx(vec2(d.p.x + (u - 0.5) * w * d.lat, d.p.y + y) * s, (q[0] + u * q[2]) / RONG, (q[1] + v * q[3]) / CAO, d.c, n)); } }
        grid(l, 2);
    }
    /// tranh tròn nằm dẹt trên một mặt phẳng nghiêng: xoay tranh rồi ép chiều cao còn `det` phần
    pub fn chieu_det(&self, ten: &str, p: Vec2, z: f32, det: f32, goc: f32, c: Color, vien: Color, tan: f32) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() || tan >= 1.0 || c.a <= 0.004 { return; } let s = self.s; let n = vec4(CHIEU, pack(vien), tan, 0.35); let (cs, sn) = (goc.cos(), goc.sin()); let l = [(-0.5f32, -0.5f32), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)].iter().map(|&(a, b)| vx(vec2(p.x + (a * cs - b * sn) * z, p.y + (a * sn + b * cs) * z * det) * s, (q[0] + (a + 0.5) * q[2]) / RONG, (q[1] + (b + 0.5) * q[3]) / CAO, c, n)).collect(); grid(l, 2);
    }
    /// tranh chiêu làm biểu tượng: vừa một ô vuông cạnh z, tâm (x, y)
    pub fn chieu_bt(&self, ten: &str, x: f32, y: f32, z: f32, c: Color) { let Some(q) = o(ten) else { return }; let h = z * (q[3] / q[2].max(q[3])); self.chieu(ten, Dat::moi(vec2(x, y), h, c, WHITE)); }
}

fn rn(s: f32, i: usize) -> f32 { let v = (s * 12.9898 + i as f32 * 78.233).sin() * 43758.547; v - v.floor() }
fn ra(q: f32) -> f32 { 1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(3) }
fn nay(q: f32) -> f32 { let u = q.clamp(0.0, 1.0) - 1.0; 1.0 + 2.70158 * u * u * u + 1.70158 * u * u }
fn kep(q: f32) -> f32 { q.clamp(0.0, 1.0) }
/// tranh tròn đều, xoay được
fn tron(s: &str) -> bool { matches!(s, "kiemtran" | "tuyet" | "thaicuc" | "batquai" | "xoay" | "huyet" | "dongho" | "trongloi" | "la" | "matroi") }
/// con vật và vật lớn hiện một hình chung sau lưng cả đội; còn lại mỗi con một hình
fn chung(s: &str) -> bool { matches!(s, "cay" | "quy" | "lan" | "phuong" | "rong" | "con" | "tho" | "lohong" | "dongho" | "thaicuc" | "batquai" | "xoay" | "nguyet" | "huyet" | "la" | "canh") }
fn rong(s: &str) -> bool { matches!(s, "thuylong" | "hoalong" | "loilong" | "rong") }

struct Ve<'a> { g: &'a Gfx, v: &'a Dien, w: View, o: Rect, tm: f32, k: f32, t0: f32, t: f32, d: f32, sp: &'static str, c: Color, core: Color, mau: Color, vien: Color, lat: f32 }
impl<'a> Ve<'a> {
    fn dat(&self, p: Vec2, h: f32) -> Dat { Dat { lat: self.lat, ..Dat::moi(p, h, self.mau, self.vien) } }
    fn hat(&self, p: Vec2, q: f32, n: usize, r: f32, z: f32, c: Color, len: f32) { for i in 0..n { let a = rn(self.v.sd, i) * 6.283; let e = ra(q) * r * (0.35 + 0.65 * rn(self.v.sd, i + 50)); self.g.fx_star(p.x + a.cos() * e, p.y + a.sin() * e - len * q * r + (1.0 - len) * q * q * r * 0.45, z * (0.5 + rn(self.v.sd, i + 90)) * (1.0 - q), alpha(c, 1.0 - q * 0.4)); } }
    /// linh khí tụ về một điểm lúc lấy đà
    fn tu(&self, p: Vec2, u: f32, r: f32, n: usize) { if u >= 1.0 { return; } for i in 0..n { let q = (u * 1.3 + rn(self.v.sd, i + 7)).fract(); let a = rn(self.v.sd, i) * 6.283 + q * 1.8; let e = r * (1.0 - q); self.g.fx_star(p.x + a.cos() * e, p.y + a.sin() * e, 13.0 * self.k * q, alpha(self.core, u * q)); } }
    /// chỗ đòn chạm: lóe, hai vòng sóng, tia lửa, đá văng
    fn cham(&self, p: Vec2, q: f32, z: f32) { if !(0.0..1.0).contains(&q) { return; } let (g, k) = (self.g, self.k * z); g.fx_ring(p.x, p.y, 190.0 * k, 190.0 * k, alpha(self.c, 0.72), q); g.fx_ring(p.x, p.y + 40.0 * k, 230.0 * k, 66.0 * k, alpha(self.c, 0.60), (q * 1.25).min(1.0)); let f = (1.0 - q * 3.4).max(0.0); if f > 0.0 { g.fx_star(p.x, p.y, 180.0 * k * (0.6 + 0.4 * f), alpha(mix(self.c, self.core, 0.3), f * 0.52)); } self.hat(p, q, 16, 170.0 * k, 20.0 * k, self.c, 0.15); }
    fn tam(&self, l: &[(Vec2, f32)]) -> (Vec2, f32) { if l.is_empty() { return (self.w.p(self.v.a), 1.0); } let n = l.len() as f32; let s = l.iter().fold(Vec2::ZERO, |a, b| a + b.0) / n; (self.w.p(s), l.iter().map(|x| x.1).fold(1.0, f32::max)) }

    fn sau(&self) {
        let (g, k, t, d) = (self.g, self.k, self.t, self.d); let e = kep(t * 6.0) * kep((d - t) * 3.5); let nang = match self.v.s.ki { Kieu::Troi => 0.42, Kieu::Quanh => 0.12, _ => 0.26 } + if self.v.to { 0.14 } else { 0.0 };
        g.rect(self.o.x, self.o.y, self.o.w, self.o.h, Color::new(0.0, 0.01, 0.05, nang * e)); let (tg, kb) = self.tam(if co_danh(self.v.s) { &self.v.tg } else { &self.v.al }); g.fx_quang(tg.x, tg.y, 300.0 * k * kb, alpha(self.c, 0.34 * e));
        if self.v.s.ki == Kieu::Quanh && chung(self.sp) {
            let (p, _) = self.tam(&self.v.al); let u = kep(t / 0.40); let tan = kep((t - d * 0.62) / (d * 0.36)); let h = 440.0 * k * (0.55 + 0.45 * nay(u)); let p = p + vec2(0.0, -22.0 * k + (1.0 - u) * 60.0 * k - 10.0 * (t * 2.4).sin() * k); let quay = matches!(self.sp, "dongho" | "thaicuc" | "batquai" | "xoay" | "huyet" | "la");
            g.fx_quang(p.x, p.y, h * 0.62, alpha(self.c, 0.42 * e)); g.chieu(self.sp, Dat { g: if quay { t * 0.8 * self.lat } else { 0.0 }, c: alpha(self.mau, 0.92 * u), tan, ..self.dat(p, h) });
        }
    }
    fn truoc(&self) {
        let (g, k, t, t0, d, v) = (self.g, self.k, self.t, self.t0, self.d, self.v); let u = kep(t / t0); let q = kep((t - t0) / (d - t0)); let danh = co_danh(v.s); let (tam, kb) = self.tam(if danh { &v.tg } else { &v.al }); let a0 = self.w.p(v.a + vec2(self.lat * 38.0, -12.0)); let sp = self.sp;
        match v.s.ki {
            Kieu::Roi => {
                let ds: Vec<(Vec2, f32)> = if v.tg.len() < 2 || matches!(sp, "chuong" | "nui" | "phu" | "lohong" | "riu") { vec![(tam, kb.max(if v.tg.len() > 1 { 1.35 } else { 1.0 }))] } else { v.tg.iter().map(|x| (self.w.p(x.0), x.1 * 0.8)).collect() };
                for (i, (p, z)) in ds.iter().enumerate() {
                    let de = i as f32 * 0.06; let u = kep((t - de) / t0); let q = kep((t - de - t0) / (d - t0 - de)); let h = 320.0 * k * z; let day = *p + vec2(0.0, 56.0 * k * z); let cao = 560.0 * k * (1.0 - u * u * u); let nen = if u >= 1.0 { 1.0 - 0.12 * (1.0 - ra(q * 5.0)) } else { 1.0 + 0.10 * (1.0 - u) };
                    g.fx_circle(day.x, day.y, h * 0.42 * ra(u), 0.30, alpha(self.c, 0.85 * (1.0 - q))); if u < 1.0 { for s in [-0.26, 0.0, 0.26] { let x = day.x + h * s; g.fx_beam(vec2(x, day.y - cao - h * 0.4), vec2(x, day.y - cao - h * 1.5), h * 0.12, alpha(self.c, 0.7 * u), 0.0, 1.0); } }
                    let goc = match sp { "riu" => -1.5 * (1.0 - u * u) + 0.10, "phu" => 0.06 * (t * 9.0).sin() * (1.0 - u), _ => 0.0 }; let c = vec2(day.x - if sp == "riu" { self.lat * h * 0.12 } else { 0.0 }, day.y - cao - h * 0.5 * nen);
                    g.chieu(sp, Dat { z: vec2(h * (2.0 - nen), h * nen), g: goc * self.lat, tan: kep((q - 0.34) / 0.6), c: alpha(self.mau, kep(u * 4.0)), ..self.dat(c, h) });
                    if u >= 1.0 { self.cham(day - vec2(0.0, 30.0 * k), kep(q * 1.5), z * 1.15); for j in 0..7 { let a = -0.35 - 2.45 * rn(v.sd, j); let r = 190.0 * k * q * (0.5 + 0.6 * rn(v.sd, j + 4)); let s = (8.0 + 11.0 * rn(v.sd, j + 7)) * k * (1.0 - q).sqrt(); g.fx_rock(day.x + a.cos() * r, day.y + a.sin() * r + 210.0 * k * q * q, s, s, hex("#6a5a4a"), self.c, v.sd + j as f32); } }
                }
            }
            Kieu::Vu => {
                let n = if v.to { 30 } else { 20 }; let h0 = match sp { "kiem" => 135.0, "thienthach" => 150.0, "bang" => 104.0, _ => 92.0 } * k; let mo = vec2(self.lat * 0.42, 1.0).normalize();
                for i in 0..n { let di = i as f32 / n as f32 * 0.66 + rn(v.sd, i) * 0.06; let u = (t - di) / 0.34; if !(0.0..1.7).contains(&u) || v.tg.is_empty() { continue; } let (m, z) = v.tg[i % v.tg.len()]; let e = self.w.p(m + vec2((rn(v.sd, i + 20) - 0.5) * 150.0 * z, (rn(v.sd, i + 40) - 0.25) * 104.0 * z)); let f = u.min(1.0); let p = e - mo * 440.0 * k * (1.0 - f.powf(1.4)); let h = h0 * (0.75 + 0.55 * rn(v.sd, i + 60)); let q = kep((u - 1.0) / 0.7);
                    if u < 1.0 { g.fx_beam(p, p - mo * 150.0 * k, 13.0 * k, alpha(self.c, 0.8), 0.0, 1.0); }
                    let goc = match sp { "kiem" => -(self.lat * 0.42f32).atan(), "bang" => PI - (self.lat * 0.42f32).atan(), "thienthach" => self.lat * 0.38, _ => t * 5.0 + i as f32 }; g.chieu(sp, Dat { g: goc, tan: q, ..self.dat(p, h) }); if u >= 1.0 { g.fx_ring(e.x, e.y, 74.0 * k, 74.0 * k, self.c, q); g.fx_star(e.x, e.y, 62.0 * k * (1.0 - q), self.core); }
                }
            }
            Kieu::Bay => {
                let n = if matches!(sp, "tram" | "chuong" | "quyen" | "song") { so_don(v.s).clamp(1, 4) } else { 1 }; let huong = (tam - a0).normalize_or_zero(); let to = if rong(sp) { 250.0 } else if matches!(sp, "phuong" | "con" | "ho" | "lan") { 300.0 } else { 235.0 } * k * kb.sqrt();
                for i in 0..n { let de = i as f32 * 0.11; let u = kep((t - de) / t0); if t < de { continue; } let q = kep((t - de - t0) / (d - t0)); let lech = vec2(0.0, if n > 1 { (i as f32 - (n as f32 - 1.0) / 2.0) * 44.0 * k } else { 0.0 }); let p = if u < 1.0 { a0.lerp(tam, u * u * (3.0 - 2.0 * u)) } else { tam + huong * 190.0 * k * ra(q) } + lech; let h = to * (0.45 + 0.55 * u) * (1.0 + 0.18 * q);
                    let duoi: Vec<Vec2> = (0..14).map(|j| { let b = j as f32 / 13.0; p - huong * (h * 0.4 + b * 260.0 * k * u) + vec2(-huong.y, huong.x) * (t * 11.0 - b * 7.0).sin() * 20.0 * k * b }).collect(); g.fx_trail(&duoi, h * 0.30, alpha(self.c, 1.0 - q), self.core); g.fx_quang(p.x, p.y, h * 0.75, alpha(self.c, 0.5 * (1.0 - q)));
                    let nga = if rong(sp) { huong.y.atan2(huong.x.abs()) * 0.6 * self.lat } else { huong.y.atan2(huong.x.abs()) * self.lat + if sp == "quyen" { 0.0 } else { (t * 7.0).sin() * 0.03 } }; g.chieu(sp, Dat { g: nga, tan: kep((q - 0.12) / 0.8), uon: if rong(sp) { (h * 0.10, t * 11.0) } else { (0.0, 0.0) }, ..self.dat(p, h) });
                    if let Some(s2) = kem(v.s.k) { let p2 = p + vec2(-30.0 * k * self.lat, 92.0 * k * (t * 6.0).cos()); g.chieu(s2, Dat { g: nga, tan: kep((q - 0.12) / 0.8), uon: (h * 0.10, t * 11.0 + 2.0), c: WHITE, ..self.dat(p2, h * 0.9) }); } }
                if q > 0.0 { for (j, x) in v.tg.iter().enumerate() { self.cham(self.w.p(x.0), kep((t - t0 - j as f32 * 0.05) / 0.65), x.1); } }
            }
            Kieu::No => {
                let bang = matches!(sp, "batquai" | "xoay"); let p = tam + vec2(0.0, if bang { 46.0 * k } else { -8.0 * k }); let z = 400.0 * k * if v.tg.len() > 1 { 1.12 } else { 0.86 } * kb.sqrt() * (0.12 + 0.88 * nay(u)) * (1.0 + 0.30 * ra(q)); let quay = if tron(sp) { (t * 2.6 + q * 1.2) * self.lat } else { 0.0 };
                self.tu(p, u, 330.0 * k, 22); g.fx_circle(p.x, tam.y + 62.0 * k, z * 0.62, 0.30, alpha(self.c, 0.8 * (1.0 - q)));
                // trận đồ nằm dưới đất thì xoay trong mặt phẳng nghiêng: vẽ hai lớp ngược chiều, dẹt lại
                if bang { for (s, a) in [(1.0f32, 0.9f32), (0.72, 0.6)] { self.det(p, z * 1.25 * s, 0.42, quay * if s < 1.0 { -1.0 } else { 1.0 }, a, kep((q - 0.35) / 0.6)); } if q > 0.0 { for x in &v.tg { let m = self.w.p(x.0); g.fx_pillar(m.x, m.y - 330.0 * k, m.y + 62.0 * k, 62.0 * k * x.1 * (1.0 - q), alpha(self.c, 0.9 * (1.0 - q)), WHITE); } } }
                else { g.fx_quang(p.x, p.y, z * 0.8, alpha(self.c, 0.55 * (1.0 - q))); g.chieu(sp, Dat { g: quay, tan: kep((q - 0.22) / 0.72), sang: 0.12, ..self.dat(p, z) }); }
                if sp == "kiemtran" && q > 0.0 { for i in 0..12 { let a = i as f32 * PI / 6.0 + 0.3; let r = 250.0 * k * (1.0 - ra(q * 1.8)); let m = p + vec2(a.cos(), a.sin()) * r; g.chieu("kiem", Dat { g: a + PI / 2.0, tan: kep((q - 0.45) / 0.4), ..Dat::moi(m, 150.0 * k, self.mau, self.vien) }); } }
                if matches!(sp, "hoalien" | "no") && q > 0.0 { for (j, x) in v.tg.iter().enumerate() { let m = self.w.p(x.0); for i in 0..4 { g.fx_flame(m + vec2((i as f32 - 1.5) * 34.0 * k, 44.0 * k), vec2(0.0, -1.0), 190.0 * k * x.1 * (1.0 - q).powf(0.7), 36.0 * k, self.c, self.core, v.sd + (i + j * 5) as f32); } } }
                for (j, x) in v.tg.iter().enumerate() { self.cham(self.w.p(x.0), kep((t - t0 - j as f32 * 0.05) / 0.7), x.1 * 0.9); }
            }
            Kieu::Moc => {
                for (i, x) in v.tg.iter().enumerate() { let de = i as f32 * 0.07; let u = kep((t - de) / (t0 + 0.10)); let q = kep((t - de - t0) / (d - t0)); let p = self.w.p(x.0) + vec2(0.0, 66.0 * k * x.1); let h = 270.0 * k * x.1 * if v.tg.len() > 1 { 0.88 } else { 1.1 }; let cao = nay(u); g.fx_circle(p.x, p.y, 110.0 * k * x.1 * ra(u), 0.30, alpha(self.c, 0.8 * (1.0 - q)));
                    let c = p - vec2(0.0, h * 0.5 * cao); g.chieu(sp, Dat { z: vec2(h * (0.72 + 0.28 * cao), h * cao.max(0.02)), tan: kep((q - 0.52) / 0.46), c: alpha(self.mau, 0.96), ..self.dat(c, h) });
                    if q > 0.0 { self.cham(p - vec2(0.0, 50.0 * k), kep(q * 1.4), x.1 * 0.85); } for j in 0..5 { let a = -0.4 - 2.3 * rn(v.sd, j + i * 7); let r = 120.0 * k * u * (0.6 + 0.6 * rn(v.sd, j + 3)); let s = (6.0 + 8.0 * rn(v.sd, j + 9)) * k * (1.0 - q); g.fx_rock(p.x + a.cos() * r, p.y + a.sin() * r * 0.8 + 120.0 * k * q * q, s, s, hex("#6a5a4a"), self.c, v.sd + j as f32); } }
            }
            Kieu::Can => {
                let h = 440.0 * k * kb.sqrt() * if v.tg.len() > 1 { 1.1 } else { 0.92 } * (1.5 - 0.5 * ra(u)); let mo = h * if u < 1.0 { 0.03 + 0.12 * ra(u * 1.3) } else { 0.15 - 0.215 * ra(q * 9.0) + 0.05 * ra((q - 0.14) * 2.0) }; let a = kep(u * 2.2); let tan = kep((q - 0.30) / 0.62);
                g.fx_vortex(tam.x, tam.y, h * 0.62, 0.9, alpha(self.c, a * (1.0 - q)), self.core, 1.0); g.ngoam(sp, Dat { c: alpha(self.mau, a), tan, ..self.dat(tam, h) }, mo);
                for x in &v.tg { self.cham(self.w.p(x.0), kep((t - t0) / 0.6), x.1); if q > 0.0 && q < 0.8 { let m = self.w.p(x.0); let b = self.w.p(v.a); for i in 0..6 { let z = kep(q * 1.6 - i as f32 * 0.07); let p = m.lerp(b, z) + vec2(0.0, -80.0 * k * (z * PI).sin()); if z > 0.0 && z < 1.0 { g.fx_star(p.x, p.y, 17.0 * k, self.c); } } } }
            }
            Kieu::Tia => {
                self.tu(a0, u, 190.0 * k, 18); let e = if v.tg.is_empty() { a0 + vec2(self.lat * 300.0 * k, 0.0) } else { tam }; let h2 = (e - a0).normalize_or_zero(); let goc = h2.y.atan2(h2.x);
                match sp {
                    "nguyet" => { let p = a0 + vec2(-self.lat * 40.0, -26.0) * k; g.fx_quang(p.x, p.y, 210.0 * k * ra(u), alpha(self.c, 0.6 * (1.0 - q))); g.chieu(sp, Dat { c: alpha(self.mau, 0.95), tan: kep((q - 0.4) / 0.6), ..self.dat(p, 250.0 * k * nay(u)) }); }
                    "" => { g.fx_star(a0.x, a0.y, 170.0 * k * u * (1.0 - q), self.core); g.fx_circle(a0.x, a0.y, 78.0 * k * ra(u), 1.0, alpha(self.c, 1.0 - q)); }
                    _ => { let p = if t < t0 - 0.12 { a0 + vec2(0.0, -14.0 * k) - h2 * 40.0 * k * u } else { let b = kep((t - t0 + 0.12) / 0.26); a0.lerp(e + h2 * 330.0 * k, b * b) }; let h = 290.0 * k * (0.4 + 0.6 * nay(u)); g.chieu(sp, Dat { g: goc - PI / 2.0, tan: kep((q - 0.18) / 0.6), ..self.dat(p, h) }); g.fx_quang(p.x, p.y, 120.0 * k, alpha(self.c, 0.7 * (1.0 - q))); }
                }
                if t > t0 - 0.06 { let b = 1.0 - kep((t - t0 + 0.06) / 0.52); let r = (if sp.is_empty() || sp == "nguyet" { 40.0 } else { 26.0 }) * k * b.powf(0.6); let dich = e + h2 * 210.0 * k; g.fx_beam(a0, dich, r * 1.9, alpha(self.c, 0.9 * b), 0.0, 0.0); g.fx_beam(a0, dich, r * 0.75, alpha(WHITE, b), 0.0, 0.0); self.cham(e, kep((t - t0) / 0.62), kb * 1.1); }
            }
            Kieu::Quanh => {
                let e = kep(t * 5.0) * kep((d - t) * 3.0);
                for (i, x) in v.al.iter().enumerate() { let p = self.w.p(x.0); let z = x.1; let de = i as f32 * 0.08; let u = kep((t - de) / 0.34); let q = kep((t - de - 0.34) / (d - 0.34)); g.fx_circle(p.x, p.y + 54.0 * k * z, 92.0 * k * z * ra(u), 0.30, alpha(self.c, 0.9 * e)); g.fx_pillar(p.x, p.y - 190.0 * k * z, p.y + 60.0 * k * z, 58.0 * k * z, alpha(self.c, if v.al.len() > 1 { 0.20 } else { 0.40 } * e), mix(self.c, WHITE, 0.6));
                    if !chung(sp) { let h = match sp { "chuongvang" => 235.0, "gai" => 150.0, "nui" => 205.0, "tim" => 150.0, _ => 190.0 } * k * z; let duoi = matches!(sp, "gai" | "sen"); let c = p + vec2(0.0, if duoi { 40.0 * k * z } else { -4.0 * k }) + vec2(0.0, -(1.0 - ra(u)) * 70.0 * k * if sp == "chuongvang" || sp == "nui" { 1.6 } else { 0.0 }); g.chieu(sp, Dat { c: alpha(self.mau, 0.86 * u), g: if tron(sp) { t * 1.5 } else { 0.0 }, tan: kep((q - 0.55) / 0.45), sang: 0.25, ..self.dat(c, h * (1.45 - 0.45 * ra(u))) }); g.fx_ring(p.x, p.y, 110.0 * k * z, 110.0 * k * z, self.c, kep((t - de - 0.26) / 0.6)); }
                    for j in 0..7 { let b = (t * 0.8 + rn(v.sd, j + i * 9)).fract(); g.fx_star(p.x + (rn(v.sd, j + 30) - 0.5) * 120.0 * k * z, p.y + (60.0 - 170.0 * b) * k * z, 11.0 * k * (b * PI).sin(), alpha(self.core, e)); } }
            }
            Kieu::Troi => {
                let p = vec2(self.o.x + self.o.w * 0.5, self.o.y + self.o.h * 0.25); let l = if danh { &v.tg } else { &v.al }; let mo = kep(t / (t0 * 0.75)); let tan = kep((q - 0.55) / 0.43); let h = 340.0 * k * (0.55 + 0.45 * nay(mo)); let e = mo * (1.0 - tan);
                g.fx_quang(p.x, p.y, h * 1.0, alpha(self.c, 0.55 * e)); g.fx_aura(p.x, p.y, h * 0.95, alpha(self.c, 0.55 * e), self.core, 4, 2.0); let bam = if sp == "mat" { vec2(h, h * (0.04 + 0.96 * ra((t - 0.12) / 0.34))) } else { vec2(h, h) };
                g.chieu(sp, Dat { z: bam, g: match sp { "dongho" => (t.min(t0) * 5.0).powf(1.3) * 0.5, "thaicuc" | "batquai" | "huyet" => t * 2.2, _ => 0.0 }, c: alpha(self.mau, mo), tan, ..self.dat(p, h) });
                if q > 0.0 { for (j, x) in l.iter().enumerate() { let m = self.w.p(x.0); let b = 1.0 - kep((t - t0 - j as f32 * 0.07) / 0.55); if t < t0 + j as f32 * 0.07 { continue; } g.fx_beam(p, m, 44.0 * k * b.powf(0.6) * x.1, alpha(self.c, 0.9 * b), 0.0, 0.0); g.fx_beam(p, m, 15.0 * k * b * x.1, alpha(WHITE, b), 0.0, 0.0); if danh { self.cham(m, kep((t - t0 - j as f32 * 0.07) / 0.65), x.1); } else { g.fx_star(m.x, m.y, 150.0 * k * b, self.core); } } }
                // thời gian ngừng trôi, bóng tối, máu: nhuộm cả sàn
                let nhuom = match sp { "dongho" => hex("#2a5aff"), "huyet" => hex("#ff2030"), "matroi" => hex("#ffb040"), "nguyet" => hex("#5a90ff"), _ => self.c }; g.rect(self.o.x, self.o.y, self.o.w, self.o.h, alpha(nhuom, 0.13 * e * if t > t0 { 1.0 } else { t / t0 }));
            }
            Kieu::Cuon => {
                let u = t / d; let (x0, x1) = if v.foe { (self.o.x + self.o.w * 1.35, self.o.x - self.o.w * 0.45) } else { (self.o.x - self.o.w * 0.35, self.o.x + self.o.w * 1.45) }; let x = x0 + (x1 - x0) * u; let day = tam.y + 90.0 * k; let e = kep(t * 6.0) * kep((d - t) * 4.0);
                match sp {
                    "song" => { for (j, (z, lech, a)) in [(1.0f32, 0.0f32, 0.55f32), (0.84, 60.0, 0.75)].iter().enumerate() { g.fx_wave(x - self.lat * lech * k, day - 120.0 * k * z, 300.0 * k * z * self.lat, 210.0 * k * z, alpha(mix(self.c, self.mau, if v.s.m != 0 { 0.6 } else { 0.0 }), a * e), self.core, u); let _ = j; } g.chieu(sp, Dat { c: alpha(self.mau, e), uon: (10.0 * k, t * 8.0), ..self.dat(vec2(x, day - 180.0 * k), 400.0 * k) }); for i in 0..16 { let b = rn(v.sd, i); g.fx_star(x + self.lat * (60.0 + 90.0 * b) * k, day - (330.0 * rn(v.sd, i + 9) - 60.0) * k, 16.0 * k * (0.4 + b), alpha(WHITE, 0.9 * e)); } }
                    "gio" => { let l = (t * 9.0).sin() * 16.0 * k; g.fx_quang(x, day - 170.0 * k, 260.0 * k, alpha(self.c, 0.4 * e)); g.chieu(sp, Dat { c: alpha(self.mau, e), ..self.dat(vec2(x + l, day - 215.0 * k), 480.0 * k) }); for i in 0..14 { let b = (t * 1.4 + rn(v.sd, i)).fract(); let a = t * 13.0 + i as f32 * 2.4; let r = (40.0 + 150.0 * b) * k; g.fx_rock(x + l + a.cos() * r, day - 400.0 * k * b, 9.0 * k, 9.0 * k, hex("#7a6a50"), self.c, i as f32); } }
                    _ => for i in 0..9 { let z = 0.7 + 0.7 * rn(v.sd, i); let y = tam.y + (rn(v.sd, i + 20) - 0.5) * 330.0 * k; let xx = x - self.lat * (rn(v.sd, i + 40) - 0.35) * 330.0 * k; g.chieu(sp, Dat { g: t * 2.2 * if i % 2 == 0 { 1.0 } else { -1.0 }, c: alpha(self.mau, 0.72 * e), ..self.dat(vec2(xx, y + (t * 4.0 + i as f32).sin() * 14.0 * k), 210.0 * k * z) }); }
                }
                if danh { for x in &v.tg { self.cham(self.w.p(x.0), kep((t - t0) / 0.65), x.1); } }
            }
            Kieu::Xet => {
                let e = kep(t * 5.0) * kep((d - t) * 3.5); let p = self.w.p(v.a) + vec2(self.lat * 10.0, -128.0) * k;
                if rong(sp) { let x = self.o.x + self.o.w * if v.foe { 1.2 - 1.4 * t / d } else { -0.2 + 1.4 * t / d }; let y = self.o.y + self.o.h * 0.24 + (t * 5.0).sin() * 20.0 * k; g.fx_quang(x, y, 210.0 * k, alpha(self.c, 0.5 * e)); g.chieu(sp, Dat { c: alpha(self.mau, e), uon: (24.0 * k, t * 10.0), ..self.dat(vec2(x, y), 260.0 * k) }); self.set(vec2(x, y), e, 4); }
                else { g.fx_quang(p.x, p.y, 170.0 * k, alpha(self.c, 0.55 * e)); g.chieu(sp, Dat { g: t * 1.8, c: alpha(self.mau, e), ..self.dat(p, 230.0 * k * nay(u)) }); self.set(p, e, 3); }
            }
            Kieu::Cham => {
                let n = so_don(v.s).clamp(if sp == "trao" { 1 } else { 2 }, 5); let r = if sp == "trao" { 380.0 } else { 330.0 } * k * kb.sqrt() * if v.tg.len() > 1 { 1.15 } else { 0.9 };
                for i in 0..n { let t1 = 0.10 + i as f32 * 0.115; let q = (t - t1) / 0.42; if !(0.0..1.0).contains(&q) { continue; } let goc = if sp == "trao" { 0.0 } else { [-0.5, 0.65, 0.05, -1.05, 1.2][i] }; let m = if v.tg.is_empty() { tam } else if n > 2 { self.w.p(v.tg[i % v.tg.len()].0) } else { tam }; let z = r * (0.72 + 0.42 * ra(q)); g.fx_slash(m.x, m.y, z * 0.55, goc - 0.6 * self.lat, alpha(self.c, 0.40), self.c, q); g.chieu(sp, Dat { g: goc * self.lat, tan: kep((q - 0.25) / 0.7), sang: 0.06, ..self.dat(m + vec2(self.lat * 34.0 * k * (ra(q) - 0.5), 0.0), z) }); }
                for (j, x) in v.tg.iter().enumerate() { self.cham(self.w.p(x.0), kep((t - t0 - j as f32 * 0.05) / 0.6), x.1); }
            }
            Kieu::Phun => {
                let e = kep((t - 0.10) * 5.0) * kep((d - 0.25 - t) * 3.2); for (i, x) in v.tg.iter().enumerate() { let m = self.w.p(x.0); let h = m - a0; let l = h.length(); let dd = h.normalize_or_zero(); for j in 0..3 { let g2 = (j as f32 - 1.0) * 0.07 + (t * 6.0 + i as f32).sin() * 0.03; let dir = vec2(dd.x * g2.cos() - dd.y * g2.sin(), dd.x * g2.sin() + dd.y * g2.cos()); g.fx_flame(a0, dir, l * 1.28 * kep((t - 0.08) / 0.30) * (0.9 + 0.1 * (t * 21.0 + j as f32).sin()), (74.0 - 14.0 * j as f32) * k, alpha(self.c, 0.85 * e), self.core, v.sd + (i * 3 + j) as f32); } if q > 0.0 { for j in 0..3 { g.fx_flame(m + vec2((j as f32 - 1.0) * 36.0 * k, 46.0 * k), vec2(0.0, -1.0), 170.0 * k * x.1 * (1.0 - q), 34.0 * k, self.c, self.core, v.sd + j as f32 + 9.0); } self.cham(m, kep((t - t0) / 0.7), x.1); } }
                g.fx_star(a0.x, a0.y, 120.0 * k * e, self.core); for i in 0..20 { let b = (t * 1.5 + rn(v.sd, i)).fract(); let p = a0.lerp(tam, b) + vec2(0.0, (rn(v.sd, i + 30) - 0.5) * 170.0 * k * b); g.fx_star(p.x, p.y, 13.0 * k * (1.0 - b), alpha(self.core, e)); }
            }
            Kieu::Dan => {
                let n = so_don(v.s).max(3).min(6); for i in 0..n { let de = i as f32 * 0.10; let u = kep((t - de) / t0); let q = kep((t - de - t0) / 0.42); if t < de || q >= 1.0 || v.tg.is_empty() { continue; } let m = self.w.p(v.tg[i % v.tg.len()].0) + vec2(0.0, (rn(v.sd, i) - 0.5) * 50.0 * k); let g2 = (a0 + m) / 2.0 + vec2(0.0, (rn(v.sd, i + 5) - 0.6) * 260.0 * k); let p = a0.lerp(g2, u).lerp(g2.lerp(m, u), u); let h2 = (g2.lerp(m, u) - a0.lerp(g2, u)).normalize_or_zero(); g.fx_beam(p, p - h2 * 120.0 * k * u, 15.0 * k, self.c, 0.0, 1.0); g.fx_star(p.x, p.y, 46.0 * k * (1.0 - q), self.core); let goc = match sp { "phu" => t * 6.0 + i as f32, "bang" => h2.y.atan2(h2.x) + PI / 2.0, _ => t * 9.0 + i as f32 }; g.chieu(sp, Dat { g: goc, tan: q, ..self.dat(p, 92.0 * k * (1.0 + q)) }); if u >= 1.0 { self.cham(m, q, 0.6); } }
            }
        }
        if v.to && q > 0.0 { let f = (1.0 - q * 3.0).max(0.0); if f > 0.0 { g.rect(self.o.x, self.o.y, self.o.w, self.o.h, alpha(self.core, 0.28 * f * if g.chop { 0.2 } else { 1.0 })); } g.fx_ring(tam.x, tam.y, 420.0 * k, 420.0 * k, self.core, kep(q * 1.1)); }
    }
    /// sét phóng từ p xuống các mục tiêu, mỗi phần mười giây đổi hình một lần
    fn set(&self, p: Vec2, e: f32, n: usize) { if self.t < self.t0 * 0.8 || self.v.tg.is_empty() { return; } let b = (self.t * 13.0).floor(); for i in 0..n { let x = self.v.tg[(b as usize + i) % self.v.tg.len()]; let m = self.w.p(x.0) + vec2((rn(b, i) - 0.5) * 60.0 * self.k, 30.0 * self.k); self.g.fx_bolt(p, m, 34.0 * self.k, mix(self.c, hex("#8ad0ff"), 0.6), b + i as f32 * 3.0, e * (0.6 + 0.4 * rn(b, i + 3))); self.g.fx_star(m.x, m.y, 48.0 * self.k, alpha(self.core, e)); } }
    /// trận đồ nằm dẹt trên mặt đất: xoay tranh rồi ép chiều cao
    fn det(&self, p: Vec2, z: f32, det: f32, goc: f32, a: f32, tan: f32) { self.g.chieu_det(self.sp, p, z, det, goc, alpha(self.mau, a), self.vien, tan); }
}
/// tranh thứ hai của chiêu có hai con vật
fn kem(k: &str) -> Option<&'static str> { match k { "t9" => Some("thuylong"), _ => None } }

/// vẽ một màn chiêu; sau: lớp nằm sau các con cá, không thì lớp nằm trước. o: khung sàn đấu
pub fn ve(g: &Gfx, v: &Dien, w: View, o: Rect, tm: f32, sau: bool) {
    let (c, core) = el_c(el_i(v.s.el)); let mau = if v.s.m != 0 { Color::from_hex(v.s.m) } else { WHITE }; let c = if v.s.m != 0 { mix(c, mau, 0.65) } else { c }; let (t0, _) = nhip(v.s.ki); let r = Ve { g, v, w, o, tm, k: w.k * if v.to { 1.22 } else { 1.0 }, t0, t: v.t, d: v.d, sp: v.s.sp, c, core, mau, vien: mix(c, core, 0.55), lat: if v.foe { -1.0 } else { 1.0 } };
    if sau { r.sau(); } else { r.truoc(); } let _ = r.tm;
}

#[cfg(test)]
mod thu {
    use super::*;
    /// chiêu nào cũng phải có hình, biểu tượng trạng thái nào cũng phải có trong ảnh ghép (thiếu thì game lẳng lặng không vẽ gì)
    #[test]
    fn tranh_chieu_du() {
        let mut thieu: Vec<String> = vec![]; let mut can = |t: &str, ai: &str| if o(t).is_none() { thieu.push(format!("{} ({})", t, ai)); };
        for s in crate::chieu_bang::SK.iter() { if !s.sp.is_empty() { can(s.sp, s.k); } can(crate::chieu::hinh_bt(s).0, s.k); if let Some(t) = kem(s.k) { can(t, s.k); } }
        for t in crate::chieu::TT_TEN.iter() { can(t.0, "trạng thái"); } can("kiem", "kiếm trận");
        assert!(thieu.is_empty(), "thiếu tranh: {}", thieu.join(", ")); for w in T.windows(2) { assert!(w[0].0 < w[1].0, "bảng tranh phải xếp theo tên"); }
    }
}
