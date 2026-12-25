// Cảnh độ kiếp, hóa hình và phi thăng. Độ kiếp có mười lăm loại (loaikiep.rs), mỗi loại vài đợt, mỗi đợt một cách đỡ.
// Người chơi góp sức thì tỉ lệ vượt cộng thêm tới GOP phần trăm, không làm gì vẫn còn tỉ lệ gốc. Phần luật của đợt (Kp) tách khỏi phần vẽ (App) để chạy kiểm tra được.
use super::*;
use crate::hinh::{self, Dat};
use crate::loaikiep::{an_ta, cach_ve, khac_ko, loai, Tro, GOP, HOI, LK, THUONG_};
use crate::vfx::Vfx;
use crate::data::t as t_;
use crate::ui_eg::xu_bt;
use std::f32::consts::PI;

/// một đợt: cách đỡ, cảnh vẽ (số thứ tự trong LK), đợt thứ mấy của cảnh đó, hành, cả đợt dài bao lâu, lúc giáng xuống
#[derive(Clone, Debug)] pub struct Dot { pub tro: Tro, pub ve: usize, pub so: usize, pub el: usize, pub d: f32, pub t0: f32, pub sd: f32 }
/// một vật bay: từ đâu tới đâu, lúc hiện, lúc tới nơi, có phải thứ cần chạm không, bị chạm lúc nào (âm là chưa)
#[derive(Clone, Debug)] pub struct Mt { pub a: Vec2, pub b: Vec2, pub t0: f32, pub t1: f32, pub tot: bool, pub x: f32, pub toi: bool }
impl Mt { pub fn cho(&self, t: f32) -> Vec2 { let u = ((t - self.t0) / (self.t1 - self.t0)).clamp(0.0, 1.0); self.a.lerp(self.b, u.powf(1.3)) + vec2(((t - self.t0) * 3.0 + self.a.x).sin() * 9.0 * (1.0 - u), 0.0) } }
/// chỗ diễn: tâm con cá, cỡ cá, khung bể
#[derive(Clone, Copy)] pub struct San { pub c: Vec2, pub l: f32, pub o: Rect }
impl San {
    /// ba ô hành để chọn
    pub fn o_he(&self, j: usize) -> Vec2 { vec2(self.c.x + (j as f32 - 1.0) * 96.0, (self.c.y + 150.0).min(self.o.y + self.o.h - 146.0)) }
    /// ba câu trả lời
    pub fn o_dap(&self, j: usize) -> Rect { let w = self.o.w - 56.0; Rect::new(self.o.x + 28.0, (self.c.y + 84.0).min(self.o.y + self.o.h - 230.0) + j as f32 * 45.0, w, 40.0) }
    /// chỗ đứng của ba bóng cá trong Tâm Ma Kiếp
    fn o_bong(&self, j: u8) -> Vec2 { self.c + vec2((j as f32 - 1.0) * (self.o.w * 0.29), if j == 1 { 16.0 } else { -8.0 }) }
}

/// m: 0 thiên kiếp, 1 hóa hình kiếp, 2 phi thăng. ph: 0 tụ mây, 1 các đợt, 2 lặng, 3 kết quả
pub struct Kp {
    pub id: String, pub m: u8, pub f: Fish, pub hh: String, pub lk: usize, pub w: Vec<Dot>, pub i: usize, pub ph: u8, pub t: f32, pub ok: bool, pub from: Vec2, pub fl: f32, pub a: f32, pub shake: f32, pub bolts: Vec<(Vec2, Vec2, f32, f32, f32)>, pub v: Vec<Vfx>, pub big: String, pub sub: String, pub sub2: String, pub msg: String, pub hit: bool, pub nhanh: bool,
    /// tỉ lệ gốc, số đã gieo, thời gian tụ mây, điểm từng đợt đã xong
    pub p0: f64, pub rol: f64, pub tu: f32, pub s: Vec<f32>,
    /// đợt đang diễn: vật bay, đã làm gì chưa, điểm hoặc số lần chạm, hướng gió, cân (chỗ, đà), ba lựa chọn, chỗ đứng ba bóng, các lần đổi chỗ, câu hỏi, góc kim cần tới, lúc chạm gần nhất
    pub mt: Vec<Mt>, pub da: bool, pub dem: f32, pub gio: f32, pub can: (f32, f32), pub chon: [usize; 3], pub bong: [u8; 3], pub doi: Vec<(usize, usize)>, pub hoi: usize, pub goc: f32, pub lc: f32,
    /// chữ khen chê vừa hiện, còn bao lâu; kết giới mòn; cá bị đẩy lệch
    pub chu: (String, f32, Color), pub mon: f32, pub lech: Vec2, pub tran: bool,
    /// vật hộ kiếp đang dùng: loại, phẩm; Xuất Thế Kiếp: bậc, có phải giống mới không
    pub vk: Option<(usize, usize)>, pub xt: (u8, bool),
    /// người chơi bấm Bỏ qua giữa cảnh
    pub bo: bool,
}
const HUSH: f32 = 0.75;
/// Dap cần mấy lần chạm; Vong và Kim lệch bao nhiêu thì còn được điểm
const CAN_CHAM: f32 = 9.0; const VONG: (f32, f32) = (0.13, 0.27); const GOCK: (f32, f32) = (0.20, 0.42); const DOI_T: f32 = 0.42;
fn dur3(k: &Kp) -> f32 { if k.m == 2 { 4.6 } else if k.ok { if k.m == 1 { 4.6 } else { 3.4 } } else { 2.5 } }
/// màu lôi kiếp theo giới: lam tím, vàng kim, đỏ máu, trắng ngũ sắc
fn kcol(c: u32) -> (Color, Color) { if c >= 42 { (hex("#ffe6ff"), hex("#c86aff")) } else if c >= 33 { (hex("#ffc0b0"), hex("#ff3a4a")) } else if c >= 18 { (hex("#fff0b0"), hex("#ffb020")) } else { (hex("#dfe8ff"), hex("#6a7cff")) } }
fn eo(q: f32) -> f32 { 1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(3) }
fn kep(q: f32) -> f32 { q.clamp(0.0, 1.0) }
fn nay(q: f32) -> f32 { let u = q.clamp(0.0, 1.0) - 1.0; 1.0 + 2.70158 * u * u * u + 1.70158 * u * u }
pub fn rf(a: f32, b: f32) -> f32 { a + (b - a) * r() as f32 }
fn xao<T: Copy>(l: &mut [T]) { for i in (1..l.len()).rev() { let j = (r() * (i as f64 + 1.0)) as usize; l.swap(i, j.min(i)); } }
/// màu của năm hành theo thứ tự LE_KEYS
fn elc(e: usize) -> Color { hex(vs(&t("LE")[LE_KEYS[e % 5]][1])) }
/// lúc giáng xuống và cả đợt dài bao lâu
pub fn nhip(t: Tro, so: usize) -> (f32, f32) { match t { Tro::Vong => if so >= 2 { (1.45, 2.05) } else { (1.15, 1.60) }, Tro::Cham | Tro::Loc => (2.0, 2.5), Tro::Huong => (1.05, 1.50), Tro::Dap => (2.30, 2.85), Tro::Giu => (1.85, 2.30), Tro::Tim => (3.1, 3.75), Tro::Hoi => (7.0, 7.5), Tro::Kim => (2.3, 2.75), Tro::Can => (5.0, 5.5), Tro::Khac => (2.0, 2.50) } }
/// các đợt của một loại kiếp. Xem quen rồi thì rút còn một hai đợt cuối, trừ ba kiếp giữ cổng
pub fn cac_dot(lk: usize, m: u8, nhanh: bool) -> Vec<Dot> {
    let mut o: Vec<Dot> = vec![]; let mut truoc = 9; let mut them = |tro: Tro, ve: usize, so: usize, el: usize| { let (t0, d) = nhip(tro, so); let mut el = el; if el > 4 { loop { el = (r() * 5.0) as usize % 5; if el != truoc { break; } } } truoc = el; o.push(Dot { tro, ve, so, el, d, t0, sd: rf(0.0, 40.0) }); };
    match (m, lk) {
        (2, _) => {} (1, _) => for e in 0..5 { them(Tro::Khac, 7, e, e); }
        (_, 12) => { them(Tro::Vong, 12, 0, 0); them(Tro::Vong, 12, 0, 0); them(Tro::Khac, 12, 1, 9); them(Tro::Khac, 12, 1, 9); them(Tro::Dap, 12, 2, 0); }
        (_, 13) => { them(Tro::Vong, 0, 0, 0); them(Tro::Vong, 0, 2, 0); them(Tro::Cham, 1, 1, 3); them(Tro::Cham, 1, 2, 3); them(Tro::Huong, 2, 1, 1); them(Tro::Huong, 2, 2, 1); }
        (_, 14) => { them(Tro::Vong, 0, 0, 0); them(Tro::Cham, 5, 2, 0); them(Tro::Khac, 7, 1, 9); them(Tro::Giu, 4, 1, 4); them(Tro::Huong, 2, 2, 1); them(Tro::Dap, 3, 1, 2); them(Tro::Vong, 0, 3, 0); }
        _ => { let e = LE_KEYS.iter().position(|k| *k == LK[lk].el).unwrap_or(9); for (i, x) in LK[lk].tro.iter().enumerate() { them(*x, lk, i, if *x == Tro::Khac { 9 } else { e.min(4) }); } }
    }
    if nhanh && m == 0 && lk < THUONG_ { let giu = if matches!(LK[lk].tro[0], Tro::Hoi | Tro::Can | Tro::Loc | Tro::Tim) { 1 } else { 2 }; while o.len() > giu { o.remove(0); } } else if nhanh && m == 1 { while o.len() > 3 { let j = (r() * o.len() as f64) as usize % o.len(); o.remove(j); } } o
}
/// hành khắc được hành e
pub fn tri(e: usize) -> usize { (0..5).find(|&x| khac_ko(LE_KEYS[x], LE_KEYS[e])).unwrap_or(0) }
/// hành e khắc được hành nào
fn khac_ai(e: usize) -> usize { (0..5).find(|&x| khac_ko(LE_KEYS[e], LE_KEYS[x])).unwrap_or(0) }

impl Kp {
    pub fn dot(&self) -> Option<&Dot> { self.w.get(self.i) }
    /// phần góp sức từ 0 tới 1, tính trên mọi đợt của kiếp này
    pub fn tong(&self) -> f32 { if self.w.is_empty() { 0.0 } else { (self.s.iter().sum::<f32>() / self.w.len() as f32).min(1.0) } }
    /// vào một đợt: đặt vật bay, đổi chỗ, câu hỏi
    pub fn vao(&mut self, o: &San) {
        self.hit = false; self.da = false; self.dem = 0.0; self.lc = -9.0; self.mt.clear(); self.doi.clear(); self.can = (if r() < 0.5 { 0.26 } else { -0.26 }, 0.0); let nhanh = self.nhanh; let hoi_cu = self.hoi; let Some(d) = self.w.get_mut(self.i) else { return };
        match d.tro {
            Tro::Cham => {
                let n = if nhanh { 4 } else { (3 + d.so).min(6) }; let tren = d.ve == 5; for j in 0..n { let u = (j as f32 + rf(0.25, 0.75)) / n as f32; let b = if tren { let a = PI * (1.06 + 0.88 * u); o.c + vec2(a.cos(), a.sin()) * 330.0 } else { vec2(o.o.x + o.o.w * (0.06 + 0.88 * u), o.o.y + o.o.h - 40.0) }; let h = (b - o.c).normalize_or_zero(); self.mt.push(Mt { a: b, b: o.c + h * o.l * 1.7, t0: 0.0, t1: 0.0, tot: true, x: -1.0, toi: false }); }
                xao(&mut (0..n).collect::<Vec<_>>()); let mut th: Vec<usize> = (0..n).collect(); xao(&mut th); for (i, j) in th.iter().enumerate() { let q = 0.12 + i as f32 * 0.24; self.mt[*j].t0 = q; self.mt[*j].t1 = q + 1.35; } d.t0 = 0.12 + (n - 1) as f32 * 0.24 + 1.35; d.d = d.t0 + 0.5;
            }
            Tro::Loc => {
                let (dn, vn) = if nhanh { (4, 2) } else { (4 + d.so, 3) }; let n = dn + vn; let mut l: Vec<bool> = (0..n).map(|j| j < dn).collect(); xao(&mut l); for (j, tot) in l.iter().enumerate() { let q = 0.10 + j as f32 * 0.26; let x = o.o.x + o.o.w * (0.10 + 0.80 * ((j as f32 * 0.618 + d.sd * 0.1).fract())); let e = vec2(o.c.x + (x - o.c.x) * 0.42, o.c.y + o.l * 1.2); self.mt.push(Mt { a: vec2(x, o.o.y + o.o.h - 30.0), b: e, t0: q, t1: q + 1.75, tot: *tot, x: -1.0, toi: false }); }
                d.t0 = 0.10 + (n - 1) as f32 * 0.26 + 1.75; d.d = d.t0 + 0.55;
            }
            Tro::Huong => self.gio = if r() < 0.5 { 1.0 } else { -1.0 },
            Tro::Tim => { let mut l = [0u8, 1, 2]; xao(&mut l); self.bong = l; let n = 2 + d.so.min(2); let mut c = 9; for _ in 0..n { let mut k = (r() * 3.0) as usize % 3; if k == c { k = (k + 1) % 3; } c = k; self.doi.push([(0, 1), (0, 2), (1, 2)][k]); } d.t0 = 0.75 + n as f32 * DOI_T + 1.5; d.d = d.t0 + 0.7; }
            Tro::Khac => { let g = tri(d.el); let mut l: Vec<usize> = (0..5).filter(|&x| x != g).collect(); xao(&mut l); let mut c = [g, l[0], l[1]]; xao(&mut c); self.chon = c; }
            Tro::Hoi => { let mut h = (r() * HOI.len() as f64) as usize % HOI.len(); if h == hoi_cu { h = (h + 1) % HOI.len(); } self.hoi = h; let mut c = [0, 1, 2]; xao(&mut c); self.chon = c; }
            Tro::Kim => { let v = self.kim_v(); let q = rf(1.0, 1.7); self.goc = -PI / 2.0 + v * q; }
            _ => {}
        }
    }
    /// tốc độ kim đồng hồ (radian mỗi giây), đợt sau nhanh hơn
    pub fn kim_v(&self) -> f32 { 3.4 + 0.5 * self.i as f32 }
    /// giữ tay từ lúc nào thì tính
    pub fn giu_tu(d: &Dot) -> f32 { d.t0 * 0.36 }
    /// chỗ của bóng cá thứ j lúc t giây, kể cả đang đổi chỗ
    pub fn bong_o(&self, o: &San, j: usize, t: f32) -> Vec2 {
        let mut s = self.bong; for (n, (a, b)) in self.doi.iter().enumerate() { let q = (t - 0.75 - n as f32 * DOI_T) / DOI_T; if q <= 0.0 { break; } let (ia, ib) = (s.iter().position(|x| *x as usize == *a).unwrap(), s.iter().position(|x| *x as usize == *b).unwrap()); if q < 1.0 { let e = q * q * (3.0 - 2.0 * q); if j == ia || j == ib { let (p, z) = (o.o_bong(s[j]), o.o_bong(s[if j == ia { ib } else { ia }])); return p.lerp(z, e) + vec2(0.0, (e * PI).sin() * if j == ia { -74.0 } else { 74.0 }); } return o.o_bong(s[j]); } s.swap(ia, ib); }
        o.o_bong(s[j])
    }
    /// lúc nào thì chọn được trong đợt tìm cá thật
    pub fn tim_tu(&self) -> f32 { 0.75 + self.doi.len() as f32 * DOI_T }
    /// một lần chạm ở p; trả về true nếu lần chạm có tác dụng
    pub fn cham(&mut self, o: &San, p: Vec2) -> bool {
        let Some(d) = self.w.get(self.i).cloned() else { return false }; if self.hit { return false; } let t = self.t;
        match d.tro {
            Tro::Vong => { if self.da || t < 0.18 { return false; } self.da = true; self.lc = t; let e = (t - d.t0).abs(); self.dem = if e <= VONG.0 { 1.0 } else if e <= VONG.1 { 0.6 } else { 0.0 }; true }
            Tro::Cham | Tro::Loc => { let mut g: Option<(usize, f32)> = None; for (j, m) in self.mt.iter().enumerate() { if m.x >= 0.0 || m.toi || t < m.t0 { continue; } let e = m.cho(t).distance(p); if e < 46.0 && g.map_or(true, |x| e < x.1) { g = Some((j, e)); } } if let Some((j, _)) = g { self.mt[j].x = t; self.da = true; self.lc = t; true } else { false } }
            Tro::Huong => { if self.da { return false; } self.da = true; self.lc = t; self.dem = if (p.x < o.c.x) == (self.gio > 0.0) { 1.0 } else { 0.0 }; true }
            Tro::Dap => { self.da = true; self.lc = t; self.dem += 1.0; true }
            Tro::Giu => { self.da = true; self.lc = t; true }
            Tro::Tim => { if self.da || t < self.tim_tu() { return false; } let g = (0..3).map(|j| (j, self.bong_o(o, j, t).distance(p))).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap(); if g.1 > 74.0 { return false; } self.da = true; self.lc = t; self.gio = g.0 as f32; self.dem = if g.0 == 0 { 1.0 } else { 0.0 }; true }
            Tro::Hoi => { if self.da || t < 0.35 { return false; } let Some(j) = (0..3).find(|&j| o.o_dap(j).contains(p)) else { return false }; self.da = true; self.lc = t; self.gio = j as f32; self.dem = if self.chon[j] == 0 { 1.0 } else { 0.0 }; true }
            Tro::Kim => { if self.da || t < 0.25 { return false; } self.da = true; self.lc = t; let a = -PI / 2.0 + self.kim_v() * t; let e = (a - self.goc + PI).rem_euclid(2.0 * PI) - PI; let e = e.abs(); self.dem = if e <= GOCK.0 { 1.0 } else if e <= GOCK.1 { 0.6 } else { 0.0 }; true }
            Tro::Can => { self.da = true; self.lc = t; self.can.1 += if p.x < o.c.x { -0.85 } else { 0.85 }; true }
            Tro::Khac => { if self.da { return false; } let Some(j) = (0..3).find(|&j| o.o_he(j).distance(p) < 46.0) else { return false }; self.da = true; self.lc = t; self.gio = j as f32; self.dem = if self.chon[j] == tri(d.el) { 1.0 } else { 0.0 }; true }
        }
    }
    /// điểm của đợt đang diễn
    pub fn diem(&self) -> f32 {
        let Some(d) = self.dot() else { return 0.0 };
        match d.tro { Tro::Cham => self.mt.iter().filter(|m| m.x >= 0.0).count() as f32 / self.mt.len().max(1) as f32, Tro::Loc => { let n = self.mt.iter().filter(|m| m.tot).count().max(1) as f32; let a = self.mt.iter().filter(|m| m.tot && m.x >= 0.0).count() as f32; let b = self.mt.iter().filter(|m| !m.tot && m.x >= 0.0).count() as f32; ((a - b) / n).clamp(0.0, 1.0) } Tro::Dap => (self.dem / CAN_CHAM).min(1.0), Tro::Giu => (self.dem / ((d.t0 - Kp::giu_tu(d)) * 0.86)).min(1.0), Tro::Can => (self.dem / (d.t0 * 0.80)).min(1.0) * if self.da { 1.0 } else { 0.0 }, _ => self.dem }
    }
    /// chạy đợt thêm dt giây (đã cộng vào t); giu: đang đè tay. Trả về 1 lúc đạo kiếp giáng xuống, 2 lúc hết đợt, 3 lúc một vật bay chạm vào kết giới
    pub fn buoc_dot(&mut self, dt: f32, giu: bool) -> u8 {
        let Some(d) = self.w.get(self.i).cloned() else { return 2 }; let t = self.t; let mut o = 0;
        if !self.hit {
            match d.tro {
                Tro::Cham | Tro::Loc => { for m in self.mt.iter_mut() { if m.x < 0.0 && !m.toi && t >= m.t1 { m.toi = true; if m.tot { o = 3; } } } if self.mt.iter().all(|m| m.x >= 0.0 || m.toi || !m.tot && d.tro == Tro::Loc) && t < d.t0 - 0.1 { self.t = d.t0 - 0.1; } }
                Tro::Giu => if giu && t >= Kp::giu_tu(&d) && t < d.t0 { self.dem += dt; self.da = true; },
                Tro::Can => { let c = &mut self.can; c.1 += (1.9 * c.0 + 0.95 * (t * 1.9 + d.sd).sin()) * dt; c.1 *= 1.0 - 1.1 * dt; c.0 += c.1 * dt; if c.0.abs() > 1.0 { c.0 = c.0.signum(); c.1 *= 0.2; } if c.0.abs() < 0.46 { self.dem += dt; } }
                // đã chọn xong thì khỏi chờ
                Tro::Tim | Tro::Hoi | Tro::Khac | Tro::Kim => if self.da && t - self.lc > 0.22 && t < d.t0 - 0.02 { self.t = d.t0 - 0.02; },
                Tro::Dap => if self.dem >= CAN_CHAM && t - self.lc > 0.12 && t < d.t0 - 0.02 { self.t = d.t0 - 0.02; },
                _ => {}
            }
            // canh vòng thì đạo sét chờ hết khoảng chạm muộn mới giáng
            let luc = d.t0 + if d.tro == Tro::Vong && !self.da { VONG.1 } else { 0.0 }; if self.t >= luc { self.hit = true; self.t = self.t.max(d.t0); return 1; }
        } else if self.t >= d.d { return 2; }
        o
    }
}
impl Kp {
    /// tay chơi hoàn hảo cho kiểm tra và chụp thử (NGU_GIOI=1): chạm ở đâu, có giữ tay không
    pub fn gioi(&self, o: &San) -> (Option<Vec2>, bool) {
        let t = self.t; if self.ph != 1 || self.hit { return (None, false); } let Some(d) = self.dot() else { return (None, false) }; let nghi = t - self.lc > 0.14;
        match d.tro {
            Tro::Vong => (if !self.da && (t - d.t0).abs() < 0.05 { Some(o.c) } else { None }, false), Tro::Huong => (if !self.da && t > 0.35 { Some(o.c - vec2(self.gio * 90.0, 0.0)) } else { None }, false), Tro::Dap => (if nghi && t > 0.2 { Some(o.c) } else { None }, false), Tro::Giu => (None, t >= Kp::giu_tu(d) - 0.05),
            Tro::Cham | Tro::Loc => (if nghi { self.mt.iter().filter(|m| m.tot && m.x < 0.0 && !m.toi && t > m.t0 + 0.35).min_by(|a, b| a.t1.partial_cmp(&b.t1).unwrap()).map(|m| m.cho(t)) } else { None }, false),
            Tro::Tim => (if !self.da && t > self.tim_tu() + 0.15 { Some(self.bong_o(o, 0, t)) } else { None }, false), Tro::Hoi => (if !self.da && t > 0.9 { (0..3).find(|&j| self.chon[j] == 0).map(|j| o.o_dap(j).center()) } else { None }, false), Tro::Khac => (if !self.da && t > 0.7 { (0..3).find(|&j| self.chon[j] == tri(d.el)).map(|j| o.o_he(j)) } else { None }, false),
            Tro::Kim => { let a = -PI / 2.0 + self.kim_v() * t; let e = (a - self.goc + PI).rem_euclid(2.0 * PI) - PI; (if !self.da && t > 0.3 && e.abs() < 0.10 { Some(o.c) } else { None }, false) }
            Tro::Can => { let x = self.can.0 + self.can.1 * 0.45; (if nghi && x.abs() > 0.22 { Some(o.c - vec2(x.signum() * 90.0, 0.0)) } else { None }, false) }
        }
    }
}

impl Gfx {
    /// vòng tròn 72 cạnh, mượt cả khi to
    pub fn vong(&self, x: f32, y: f32, r: f32, w: f32, c: Color) { let s = self.s; draw_poly_lines(x * s, y * s, 72, r * s, 0.0, w * s, c); }
}
impl App {
    pub fn kp_new(&mut self, i: usize, m: u8) -> Kp {
        let h = State::home(&self.st.fish[i]).to_string();
        if !self.don() && h != self.cur { self.cur = h; self.food.clear(); self.play = None; }
        // đã xem vài lần thì diễn nhanh; ba kiếp giữ cổng (rời cảnh giới 18, 33, 42) vẫn diễn đủ
        let lk = if m == 0 { loai(&self.st.fish[i]) } else { 7 }; let kn = match m { 0 => format!("kl{}", lk), m => format!("kp{}", m) }; let da_xem = self.st.st.get(&kn).copied().unwrap_or(0.0); self.st.st_add(&kn, 1.0); let nhanh = if m == 0 { da_xem >= 3.0 && lk < THUONG_ } else { da_xem >= 1.0 };
        let f = self.st.fish[i].clone(); let from = self.fish_pos(&f); self.panel = Panel::None; self.back.clear(); sfx("gather"); if m == 0 { crate::nhatky::tin(format!("Độ kiếp: {} gặp {}", f.n, LK[lk].n)); }
        let p0 = match m { 0 => self.st.kp_p(i), 1 => self.st.hh_p(i), _ => 100.0 }; let tran = f.kt > 0;
        Kp { id: f.id.clone(), m, f, hh: String::new(), lk, w: cac_dot(lk, m, nhanh), i: 0, ph: 0, t: 0.0, ok: false, from, fl: 0.0, a: 0.0, shake: 0.0, bolts: vec![], v: vec![], big: String::new(), sub: String::new(), sub2: String::new(), msg: String::new(), hit: false, nhanh, p0, rol: r() * 100.0, tu: if m == 2 { 1.7 } else if nhanh { 1.9 } else if da_xem < 1.0 { 3.4 } else { 2.4 }, s: vec![], mt: vec![], da: false, dem: 0.0, gio: 1.0, can: (0.0, 0.0), chon: [0, 1, 2], bong: [0, 1, 2], doi: vec![], hoi: 99, goc: 0.0, lc: -9.0, chu: (String::new(), 0.0, WHITE), mon: 0.0, lech: Vec2::ZERO, tran, vk: None, xt: (0, false), bo: false }
    }
    pub fn kiep(&mut self, i: usize) { let mut k = self.kp_new(i, 0); if !State::vk_mien(&self.st.fish[i]) { k.vk = Some((k.lk, self.st.vk_san(i).unwrap_or(self.st.fish[i].tier()))); } self.st.vk_dung(i); self.kp = Some(k); }
    /// cảnh đáng diễn cả khi người chơi đã bớt cảnh: con trong đội ra trận, loại kiếp chưa từng xem, kiếp giữ cổng
    pub fn kiep_nen_xem(&self, i: usize) -> bool { let f = &self.st.fish[i]; let j = loai(f); self.st.team.contains(&f.id) || j >= THUONG_ || self.st.st.get(&format!("kl{}", j)).copied().unwrap_or(0.0) < 1.0 }
    /// độ kiếp không diễn cảnh, chỉ báo kết quả
    pub fn kiep_lang(&mut self, i: usize) {
        let f = self.st.fish[i].clone(); let l = LK[loai(&f)].n; let p = self.st.kp_p(i); let x = r() * 100.0; self.st.vk_dung(i); if self.st.break_up(i, x < p).is_empty() { return; } self.st.save(); let sau = cg_name(self.st.fish[i].cg); sfx(if x < p { "magic" } else { "lose" });
        crate::nhatky::tin(format!("Độ kiếp không diễn cảnh: {} gặp {}, tỉ lệ {:.0}%, gieo {:.0}", f.n, l, p, x)); self.say(if x < p { format!("{} vượt {}, lên {}.", f.n, l, sau) } else { format!("{} không qua được {}, hao 30% kinh nghiệm.", f.n, l) });
    }
    /// hóa hình: kết quả gốc đã định và đã lưu ngay, cảnh diễn lại (con cá vẽ theo hình cũ cho tới lúc lộ diện). Góp sức đủ thì lật được kết quả thua sát nút
    pub fn kiep_hh(&mut self, i: usize, hh: &str) {
        let old = self.st.fish[i].clone(); let mut k = self.kp_new(i, 1); let Some(m) = self.st.hh_try_r(i, hh, k.rol) else { return }; self.st.save();
        k.ok = !self.st.fish[i].hh.is_empty(); k.f = old; k.hh = hh.into(); k.msg = m; self.kp = Some(k);
    }
    pub fn kiep_pt(&mut self, i: usize) -> bool {
        if !self.st.pt_why(i).is_empty() { return false; }
        let mut k = self.kp_new(i, 2); let Some(m) = self.st.ascend(i) else { return false }; self.st.save(); k.ok = true; k.msg = m; self.kp = Some(k); true
    }
    pub fn kp_skip_r(&self) -> Rect { let t = self.tank(); Rect::new(t.x + t.w - 88.0, t.y + t.h - 48.0, 78.0, 36.0) }
    pub fn kp_skip(&mut self) { if let Some(k) = self.kp.as_mut() { if k.ph < 3 { k.bo = true; k.ph = 2; k.t = HUSH; } else { k.t = 99.0; } } }
    /// nút bày trận lúc mây đang tụ
    fn kp_tran_r(&self, o: &San) -> Rect { Rect::new(o.c.x - 112.0, (o.c.y + 112.0).min(o.o.y + o.o.h - 210.0), 224.0, 46.0) }
    fn kp_c(&self) -> Vec2 { let t = self.tank(); vec2(t.x + t.w * 0.5, t.y + t.h * 0.50) }
    fn kp_l(&self, k: &Kp) -> f32 { (self.fsize(&k.f) * 1.3).clamp(if k.m == 1 { 50.0 } else { 34.0 }, 58.0) }
    pub fn kp_san(&self, k: &Kp) -> San { San { c: self.kp_c(), l: self.kp_l(k), o: self.tank() } }
    pub fn kp_step(&mut self, dt: f32) -> Option<String> {
        let mut k = self.kp.take()?; let o = self.kp_san(&k); let c = o.c; let tank = o.o; let dt = dt * if !k.nhanh { 1.0 } else if k.ph == 1 { 1.12 } else { 1.8 };
        k.t += dt; k.fl = (k.fl - dt * 2.6).max(0.0); k.shake = (k.shake - dt * 1.6).max(0.0); k.chu.1 -= dt; k.lech *= (1.0 - dt * 3.6).max(0.0);
        for b in k.bolts.iter_mut() { b.4 -= dt * 2.7; } k.bolts.retain(|b| b.4 > 0.0); for v in k.v.iter_mut() { v.t += dt; } k.v.retain(|v| v.t < v.d);
        let on = if k.ph == 3 { if k.t > dur3(&k) - 0.7 { 0.0 } else if k.ok { 0.62 } else { 0.8 } } else { 1.0 }; k.a += (on - k.a) * (dt * 2.6).min(1.0);
        let trong = self.panel == Panel::None && tank.contains(self.inp.pos) && !self.kp_skip_r().contains(self.inp.pos); let (mut nhan, mut giu) = (if trong && self.inp.pressed { Some(self.inp.pos) } else { None }, trong && self.inp.down);
        if std::env::var("NGU_GIOI").is_ok() { let (a, b) = k.gioi(&o); if a.is_some() { nhan = a; } giu |= b; }
        match k.ph {
            0 => {
                if k.m < 2 && !k.tran { if let (Some(p), Some(i)) = (nhan, self.st.find(&k.id)) { if self.kp_tran_r(&o).contains(p) && self.st.kt_bay(i) { k.tran = true; if k.m == 1 { self.st.fish[i].kt = 0; k.p0 = (k.p0 + 10.0).min(95.0); } else { k.p0 = self.st.kp_p(i); } k.tu = k.tu.max(k.t + 0.9); k.chu = ("Trận thành".into(), 1.0, hex("#ffe08a")); k.fl = 0.5; self.kp_vong(&mut k, &o, 0, 2.6); sfx("magic"); self.st.save(); } } }
                if k.t >= k.tu { k.t = 0.0; if k.w.is_empty() { k.ph = 2; } else { k.ph = 1; k.vao(&o); } }
            }
            1 => {
                if let Some(p) = nhan { if k.cham(&o, p) { let tr = k.dot().map(|d| d.tro); sfx(match tr { Some(Tro::Dap) => "crack", Some(Tro::Cham) | Some(Tro::Loc) => "hit", _ => "tap" }); if tr == Some(Tro::Dap) { k.shake = k.shake.max(0.16); } } }
                match k.buoc_dot(dt, giu) { 1 => self.kp_giang(&mut k, &o), 2 => { k.t = 0.0; k.i += 1; if k.i >= k.w.len() { k.ph = 2; } else { k.vao(&o); } } 3 => { k.shake = k.shake.max(0.3); k.fl = k.fl.max(0.25); k.mon += 0.03; self.kp_vong(&mut k, &o, 3, 1.0); sfx("hit"); } _ => {} }
            }
            2 => if k.t >= HUSH {
                k.ph = 3; k.t = 0.0; let gop = if k.m == 3 { crate::xuatthe::GOPT } else { GOP } * k.tong() as f64; let ix = self.st.find(&k.id); let mut good = k.ok || k.rol < k.p0 + gop; let ho = if !k.s.is_empty() && gop >= 0.5 { format!("Góp sức +{}%", gop.round()) } else { String::new() };
                if k.m == 0 {
                    let Some(i) = ix else { return None }; let cu = self.st.fish[i].ka; let ok = good; let msg = self.st.break_up(i, ok); good = ok && !msg.is_empty(); let f = &self.st.fish[i]; let moi = f.ka & !cu; let hm = good && k.w.len() == k.s.len() && k.tong() >= 0.92; k.big = if good { cg_name(f.cg).into() } else { "ĐỘ KIẾP THẤT BẠI".into() };
                    k.sub = if good { format!("Đột phá thành công · cấp {} · mọi chỉ số +2", f.lv) } else if ok { "Thiếu linh thạch".into() } else { "Hao 30% kinh nghiệm, mất vật hộ kiếp".into() };
                    k.sub2 = if moi != 0 && loaikiep::an_du(f.ka) && !loaikiep::an_du(cu) { format!("Đủ mười hai ấn: {}, mọi chỉ số +{}%", loaikiep::AN_DU.0, loaikiep::AN_DU.1) } else if moi != 0 { format!("Được {}: {}", LK[k.lk].an.0, an_ta(k.lk)) } else { ho.clone() }; k.f = f.clone();
                    if hm { self.st.ti += 1.0; self.st.ngoc += 2.0; self.st.st_add("kpm", 1.0); k.sub2 = format!("{}Vượt kiếp hoàn mỹ, thưởng 2 ngọc, 1 Thiên Ti", if moi != 0 { format!("{} · ", k.sub2) } else { String::new() }); } self.st.save();
                } else if k.m == 1 {
                    if good && !k.ok { if let Some(i) = ix { self.st.hh_cuu(i, &k.hh); self.st.save(); } } if good { if let Some(i) = ix { k.f = self.st.fish[i].clone(); } } k.big = if good { "HÓA HÌNH THÀNH CÔNG".into() } else { "HÓA HÌNH THẤT BẠI".into() }; k.sub = if good { format!("Trở thành {}", hh_name(&k.hh)) } else { format!("Hoàn lại 20 ngọc, lần sau tỉ lệ +{}%", HH_QUEN) }; k.sub2 = ho.clone();
                } else if k.m == 3 {
                    if let Some(i) = ix { if good != k.ok { self.st.xt_ghi(i, k.xt.0, good); } if good { self.st.ti += k.xt.0 as f64; } self.st.save(); k.f = self.st.fish[i].clone(); } let hm = k.f.hm.as_ref().and_then(|h| hx(&h.k).map(|d| (vs(&d[0]), h.l))); k.big = if good { "XUẤT THẾ THÀNH CÔNG".into() } else { "BỊ TRỜI PHONG ẤN".into() };
                    k.sub = match (good, hm) { (true, Some((n, l))) => format!("Huyết mạch {} được tôi luyện, lên cấp {}", n, l), (true, None) => "Dị biến được trời thừa nhận".into(), (false, Some((n, _))) => format!("Trứng vẫn an toàn, huyết mạch {} ngủ yên tới {}", n, cg_name(k.f.xan)), (false, None) => format!("Trứng vẫn an toàn, mọi chỉ số -10% tới {}", cg_name(k.f.xan)) }; k.sub2 = if good { format!("Thiên Đố Ấn: mọi chỉ số +{}%", if k.xt.0 >= 3 { 10 } else { 6 }) } else { ho.clone() };
                } else { k.big = "PHI THĂNG".into(); k.sub = "Phá không mà đi, danh lưu Phi Thăng Bảng".into(); }
                k.ok = good; crate::nhatky::tin(format!("Kiếp loại {} ({}) kết quả: {}, tỉ lệ {:.0}%, góp sức {:.0}%, gieo {:.0}{}", k.m, LK[k.lk].k, k.big, k.p0, gop.max(0.0) + 0.0, k.rol, if k.bo { ", bỏ qua cảnh" } else { "" })); k.chu.1 = 0.0;
                k.fl = if good { 1.1 } else { 0.5 }; k.shake = if good { 0.7 } else { 0.4 }; sfx(if good { "bloom" } else { "lose" }); if good { sfx("rare"); } self.kp_vong(&mut k, &o, if good { 0 } else { 4 }, 3.0);
            },
            _ => if k.t >= dur3(&k) {
                self.bo_lien = if k.bo && k.m == 0 { self.bo_lien.saturating_add(1) } else { 0 }; let nhac = self.bo_lien == 3 && self.st.kpc == 0;
                self.kp_wait = 2.5; if let Some(i) = self.st.find(&k.id) { let f = &mut self.st.fish[i]; f.x = (c.x - tank.x) / tank.w; f.y = (c.y - tank.y) / tank.h; self.mot.remove(&k.id); }
                if k.m == 3 { self.no_start(k.id.clone(), k.xt.1); return None; }
                if k.m == 2 { if self.panel == Panel::None { self.open(Panel::Ptb); } return Some(k.msg); } return nhac.then(|| "Không muốn xem cảnh độ kiếp mỗi lần thì tắt ở Đệ tử, Tu luyện, mục Xem đủ cảnh độ kiếp.".to_string());
            }
        }
        self.kp = Some(k); None
    }
    fn kp_vong(&self, k: &mut Kp, o: &San, el: u8, pow: f32) { k.v.push(Vfx { k: vfx::Vk::Ring, el, a: o.c, b: o.c, t: 0.0, d: if pow > 2.5 { 1.0 } else { 0.7 }, big: true, sd: rf(0.0, 40.0), pow: o.l / 60.0 * pow, nhe: false }); }
    /// đạo kiếp vừa giáng xuống: chấm điểm, rung, lóe, tiếng
    fn kp_giang(&mut self, k: &mut Kp, o: &San) {
        let Some(d) = k.dot().cloned() else { return }; let s = k.diem(); k.s.push(s); let cuoi = k.i + 1 == k.w.len(); k.mon = (k.mon + (1.0 - 0.75 * s) / k.w.len() as f32).min(1.0); let tk = o.o;
        let sai = match d.tro { Tro::Khac => "Sai hành", Tro::Huong => "Ngược gió", Tro::Tim => "Nhầm rồi", Tro::Hoi => "Lòng còn vướng", _ => "Hụt" }; k.chu = if s >= 0.95 { (if d.tro == Tro::Hoi { "Vững lòng" } else { "Hoàn hảo" }.into(), 0.95, hex("#ffe08a")) } else if s >= 0.58 { ("Tốt".into(), 0.9, hex("#a8f0b0")) } else if s >= 0.25 { ("Tạm được".into(), 0.9, hex("#d8e4e0")) } else if k.da { (sai.into(), 0.9, hex("#ff9a8a")) } else { (String::new(), 0.0, WHITE) };
        let (am, rung, set, loe) = match d.ve { 0 | 12 => (if cuoi || d.so >= 2 { "boom" } else { "thunder" }, 0.55, 2 + d.so + if cuoi { 3 } else { 0 }, 1.0), 7 => ("thunder", 0.5, if d.el == 0 || d.el == 1 { 2 } else { 0 }, 0.8), 1 | 8 => ("boom", 0.4, 0, 0.7), 2 => ("drop", 0.45, 0, 0.35), 3 => ("crack", 0.45, 0, 0.7), 4 => ("boom", 0.95, 0, 0.5), 5 => ("hit", 0.45, 0, 0.7), 9 => ("bloom", 0.05, 0, 0.25), _ => ("magic", 0.3, 0, 0.5) };
        sfx(am); if s >= 0.95 { sfx("rare"); } k.fl = loe * (1.0 - 0.3 * s) + if cuoi { 0.4 } else { 0.0 }; k.shake = (rung * (1.25 - 0.65 * s) + if cuoi { 0.2 } else { 0.0 }).min(1.0);
        for j in 0..set.min(8) { let e = if j == 0 { o.c } else { vec2(o.c.x + rf(-0.48, 0.48) * tk.w, tk.y + tk.h * rf(0.60, 0.90)) }; k.bolts.push((vec2(o.c.x + rf(-0.5, 0.5) * tk.w * if j == 0 { 0.35 } else { 1.0 }, tk.y + 26.0), e, if j == 0 { 34.0 } else { 17.0 }, rf(0.0, 40.0), if j == 0 { 1.25 } else { 0.8 })); }
        k.lech = match d.tro { Tro::Huong => vec2(k.gio * if s >= 0.95 { 16.0 } else { 92.0 }, 0.0), Tro::Giu => vec2(0.0, 44.0 * (1.0 - s)), _ => vec2(rf(-6.0, 6.0), 10.0 * (1.2 - s)) }; self.kp_vong(k, o, if d.tro == Tro::Khac { d.el as u8 } else { match d.ve { 1 | 8 => 3, 2 => 1, 3 => 2, 4 | 10 => 4, 7 | 6 => 2, _ => 0 } }, if cuoi { 2.4 } else { 1.5 });
    }

    // ---------------- vẽ ----------------
    /// lớp sau con cá của một đợt
    fn dot_sau(&self, k: &Kp, d: &Dot, o: &San, kc: Color, core: Color) {
        let g = &self.g; let t = self.t; let tk = o.o; let c = o.c; let l = o.l; let e = kep(k.t * 4.5) * kep((d.d - k.t) * 4.5); let q = kep(k.t / d.t0); let sau = if k.hit { k.t - d.t0 } else { -1.0 }; let da = |p: Vec2, h: f32, c: Color| Dat::moi(p, h, c, kc);
        match d.ve {
            0 => for s in [-1.0f32, 1.0] { g.chieu("trongloi", Dat { g: s * t * 0.5, ..da(vec2(c.x + s * tk.w * 0.36, tk.y + 96.0), 96.0 + 14.0 * k.fl, alpha(WHITE, 0.85 * e)) }); },
            1 => { g.fx_quang(c.x, tk.y + tk.h, tk.w * 0.9, alpha(kc, 0.55 * e)); g.chieu("hoalien", da(vec2(c.x, c.y + l * 1.9), 210.0 * nay(q * 2.0), alpha(WHITE, 0.72 * e))); for j in 0..9 { let x = tk.x + tk.w * (j as f32 + 0.5) / 9.0; g.fx_flame(vec2(x, tk.y + tk.h + 6.0), vec2(0.0, -1.0), (110.0 + 60.0 * ((j * 7) as f32).sin()) * e, 40.0, kc, core, d.sd + j as f32 * 3.0); } }
            2 => { let x = c.x - k.gio * tk.w * 0.40; let h = 310.0 * (0.94 + 0.08 * (t * 5.0).sin()) * (0.7 + 0.3 * nay(q * 2.0)); g.chieu("k_gio", Dat { lat: k.gio, uon: (4.0, t * 3.0), ..da(vec2(x, c.y - 30.0), h, alpha(WHITE, 0.92 * e)) }); for j in 0..16 { let z = j as f32; let u = (t * (0.9 + (z * 0.37).fract()) + z * 0.618).fract(); let y = tk.y + tk.h * (0.16 + 0.66 * (z * 0.379).fract()); let x0 = c.x + k.gio * (u - 0.5) * tk.w * 1.35; let p: Vec<Vec2> = (0..8).map(|i| { let b = i as f32 / 7.0; vec2(x0 - k.gio * b * 130.0, y + ((b * 5.0 + t * 4.0 + z).sin()) * 9.0) }).collect(); g.fx_trail(&p, 7.0, alpha(kc, 0.75 * e * (u * PI).sin()), core); } }
            3 => { g.chieu("tuyet", Dat { g: t * 0.35, ..da(vec2(c.x, tk.y + 116.0), 168.0, alpha(WHITE, 0.75 * e)) }); for s in [-1.0f32, 1.0] { let h = 190.0 * nay(q * 2.2); g.chieu("bang", Dat { lat: s, ..da(vec2(c.x + s * tk.w * 0.36, tk.y + tk.h - 100.0 - h * 0.40), h, alpha(WHITE, 0.85 * e)) }); } }
            4 => for (x, h, m) in [(-0.40f32, 240.0f32, 0.42f32), (0.41, 210.0, 0.34)] { g.chieu("nui", Dat { lat: x.signum(), ..da(vec2(c.x + x * tk.w, tk.y + tk.h - 90.0 - h * 0.4), h, Color::new(m, m * 0.95, m * 0.95, 0.9 * e)) }); },
            5 => { g.fx_quang(c.x, tk.y + 110.0, 220.0, alpha(kc, 0.5 * e)); g.chieu_det("kiemtran", vec2(c.x, tk.y + 116.0), 300.0, 0.52, t * 0.9, alpha(WHITE, 0.95 * e), kc, 0.0); }
            6 => { let h = 400.0 * (0.96 + 0.04 * (t * 1.7).sin()); g.fx_quang(c.x, c.y - 120.0, 300.0, alpha(kc, 0.45 * e)); g.chieu("k_ma", da(vec2(c.x + (t * 0.7).sin() * 8.0, c.y - 118.0), h, alpha(WHITE, 0.80 * e))); }
            7 => { let m = elc(d.el); g.fx_quang(c.x, tk.y + 90.0, 260.0, alpha(m, 0.6 * e)); for j in 0..5 { let a = t * 0.6 + j as f32 * 1.2566; let p = vec2(c.x + a.cos() * 132.0, tk.y + 98.0 + a.sin() * 36.0); let on = j == d.el; if on { g.fx_star(p.x, p.y, 46.0, alpha(m, e)); } g.bt(&format!("le_{}", LE_KEYS[j]), p.x, p.y, if on { 40.0 } else { 26.0 }, e * if on { 1.0 } else { 0.55 }, 0.0); } }
            8 => { g.fx_quang(c.x, c.y, 280.0, alpha(kc, 0.5 * e)); g.chieu("hoalien", Dat { sang: 0.15, ..da(vec2(c.x, c.y + 26.0), 380.0 * nay(q * 2.0), Color::new(1.0, 0.36, 0.40, 0.66 * e)) }); }
            9 => { g.fx_quang(c.x - 60.0, c.y - 90.0, 330.0, alpha(hex("#ffc0d8"), 0.45 * e)); g.chieu("k_dao", Dat { uon: (1.6, t), ..da(vec2(c.x - tk.w * 0.10, c.y - 62.0), 470.0, alpha(WHITE, 0.95 * e)) }); for j in 0..16 { let z = j as f32; let u = (t * 0.13 * (0.7 + (z * 0.37).fract()) + (z * 0.618).fract()).fract(); self.petal(vec2(tk.x + tk.w * ((z * 0.379).fract() + 0.12 * u), tk.y + tk.h * u), t * 1.6 + z, 6.0 + (z * 0.7).fract() * 4.0, Color::new(1.0, 0.72, 0.82, (u * PI).sin() * e)); } }
            10 => { g.fx_quang(c.x, c.y, 260.0, alpha(kc, 0.40 * e)); g.chieu("dongho", da(c, 344.0 * nay(q * 2.4), alpha(WHITE, 0.88 * e))); for s in [-1.0f32, 1.0] { g.chieu("k_cat", Dat { g: 0.06 * (t * 1.2 + s).sin(), ..da(vec2(c.x + s * tk.w * 0.39, tk.y + 170.0), 170.0, alpha(WHITE, 0.70 * e)) }); } }
            11 => { let w = tk.w / 2.0; g.rect(tk.x, tk.y, w, tk.h, Color::new(0.0, 0.0, 0.02, 0.42 * e)); g.rect(tk.x + w, tk.y, w, tk.h, Color::new(0.92, 0.96, 1.0, 0.15 * e)); g.chieu("thaicuc", Dat { g: t * 0.5 + k.can.0 * 1.3, ..da(c, 372.0, alpha(WHITE, 0.80 * e)) }); }
            12 => { let ten = ["k_de1", "k_de2", "k_de3"][d.so.min(2)]; let lao = if sau >= 0.0 { (1.0 - sau * 2.2).max(0.0) } else { 0.0 }; let h = 430.0 * (0.86 + 0.14 * nay(k.t * 2.0)) * (1.0 + 0.10 * lao); g.fx_quang(c.x, c.y - 130.0, 300.0, alpha(kc, (0.45 + 0.3 * lao) * e)); g.chieu(ten, Dat { sang: 0.18 * lao + 0.05 * (t * 21.0).sin().abs(), ..da(vec2(c.x, c.y - 138.0 + 26.0 * lao + 4.0 * (t * 1.6).sin()), h, alpha(WHITE, 0.94 * e)) }); }
            _ => {}
        }
    }
    /// lớp trước con cá: vật đang giáng xuống, chỗ cần chạm, dấu vết sau khi giáng
    fn dot_truoc(&self, k: &Kp, d: &Dot, o: &San, p: Vec2, kc: Color, core: Color) {
        let g = &self.g; let tm = self.t; let t = k.t; let tk = o.o; let c = o.c; let l = o.l; let e = kep(t * 4.5) * kep((d.d - t) * 4.5); let q = kep(t / d.t0); let sau = if k.hit { t - d.t0 } else { -1.0 }; let s = k.s.get(k.i).copied().unwrap_or(0.0); let da = |p: Vec2, h: f32, c: Color| Dat::moi(p, h, c, kc); let rk = l * 1.85; let vang = hex("#ffe08a"); let luc = hex("#8cffa8");
        // cung tròn tiến độ quanh cá
        let cung = |r: f32, u: f32, w: f32, m: Color| { let n = 48; let k = (n as f32 * kep(u)) as usize; for i in 0..k { let a = i as f32 / n as f32 * 2.0 * PI - PI / 2.0; let b = (i + 1) as f32 / n as f32 * 2.0 * PI - PI / 2.0; g.line(c.x + a.cos() * r, c.y + a.sin() * r, c.x + b.cos() * r, c.y + b.sin() * r, w, m); } };
        match d.tro {
            Tro::Vong => {
                if !k.hit { let u = (t / 0.3).min(1.0); let y = tk.y + 62.0; g.fx_star(c.x, y, 90.0 * u * (0.5 + q), core); g.fx_star(c.x, y, 44.0 * u, kc); let v = if k.da { k.lc } else { t }; let r = rk + l * 4.6 * (1.0 - v / d.t0); let trung = (v - d.t0).abs() <= VONG.0; g.vong(c.x, c.y, rk, 2.0, alpha(WHITE, 0.40 * e)); g.vong(c.x, c.y, r.max(l), if trung { 5.0 } else { 3.2 }, alpha(if k.da { if k.dem > 0.9 { luc } else if k.dem > 0.0 { vang } else { hex("#ff8a7a") } } else if trung { luc } else { vang }, 0.95 * e)); if !k.da { for j in 0..8 { let a = tm * 1.4 + j as f32 * PI / 4.0; g.fx_star(c.x + a.cos() * r, c.y + a.sin() * r, 11.0, alpha(vang, e)); } } }
                // rồng sét lao từ mây xuống ở đạo nặng nhất
                if d.ve == 0 && d.so >= 2 { let u = kep((t - d.t0 + 0.75) / 0.75); if u > 0.0 && sau < 0.5 { let a = vec2(tk.x + tk.w * 0.16, tk.y + 40.0); let v = u * u; let p2 = a.lerp(p, v * 0.86) + vec2((u * 7.0).sin() * 34.0 * (1.0 - u), 0.0); let h = (p - a).normalize_or_zero(); g.fx_quang(p2.x, p2.y, 170.0, alpha(kc, 0.7)); g.chieu("loilong", Dat { g: h.y.atan2(h.x) * 0.86, uon: (16.0, tm * 11.0), tan: kep(sau / 0.45), ..da(p2, 215.0 * (0.6 + 0.4 * u), alpha(WHITE, kep(u * 4.0))) }); } }
                if d.ve == 12 && (0.0..0.45).contains(&sau) { let u = sau / 0.45; for r in [-0.7f32, 0.5] { g.fx_slash(p.x, p.y, l * 3.4, r, kc, core, u); } }
            }
            Tro::Cham => for m in self.kp.as_ref().map_or(&[][..], |k| &k.mt[..]) {
                if t < m.t0 { continue; } if m.x >= 0.0 { let u = (t - m.x) / 0.4; if u < 1.0 { let b = m.cho(m.x); g.fx_ring(b.x, b.y, 70.0, 70.0, core, u); for j in 0..9 { let a = j as f32 * 0.698 + m.a.x; g.fx_star(b.x + a.cos() * 60.0 * eo(u), b.y + a.sin() * 60.0 * eo(u), 15.0 * (1.0 - u), kc); } } continue; } if m.toi { continue; }
                let b = m.cho(t); let h = (m.b - m.a).normalize_or_zero(); let v = kep((t - m.t0) * 5.0);
                if d.ve == 5 { g.fx_beam(b, b - h * 120.0, 11.0, alpha(kc, 0.8 * v), 0.0, 1.0); g.chieu("kiem", Dat { g: h.y.atan2(h.x) - PI / 2.0, ..da(b, 128.0, alpha(WHITE, v)) }); } else { g.fx_quang(b.x, b.y, 64.0, alpha(kc, 0.7 * v)); g.fx_flame(b + vec2(0.0, 26.0), vec2(0.0, -1.0), 92.0 * v, 30.0, kc, core, d.sd + m.a.x); g.fx_star(b.x, b.y, 38.0 * v, core); }
                g.vong(b.x, b.y, 30.0 + 3.0 * (tm * 7.0).sin(), 2.0, alpha(WHITE, 0.72 * v));
            },
            Tro::Loc => for m in self.kp.as_ref().map_or(&[][..], |k| &k.mt[..]) {
                if t < m.t0 { continue; } let (ten, mau, lo) = if m.tot { ("hoalien", Color::new(1.0, 0.34, 0.28, 1.0), hex("#ff4a3a")) } else { ("sen", WHITE, hex("#a8ffc0")) }; if m.x >= 0.0 { let u = (t - m.x) / 0.45; if u < 1.0 { let b = m.cho(m.x); g.fx_ring(b.x, b.y, 80.0, 80.0, lo, u); g.chieu(ten, Dat { tan: u, ..da(b, 84.0 * (1.0 + 0.4 * u), mau) }); } continue; } if m.toi { continue; }
                let b = m.cho(t); let v = kep((t - m.t0) * 4.0); g.fx_quang(b.x, b.y, 60.0, alpha(lo, 0.65 * v)); g.chieu(ten, Dat { g: 0.12 * (tm * 2.0 + m.a.x).sin(), sang: if m.tot { 0.0 } else { 0.12 }, ..da(b, if m.tot { 78.0 } else { 66.0 } * nay(v), mau) });
            },
            Tro::Huong => {
                if !k.hit { let x0 = c.x - k.gio * (tk.w * 0.5 - 34.0); for j in 0..3 { let a = ((tm * 2.6 - j as f32 * 0.28).fract() * PI).sin().max(0.15) * e; let x = x0 + k.gio * j as f32 * 24.0; let m = if k.da { if k.dem > 0.5 { luc } else { hex("#ff8a7a") } } else { vang }; for (a1, b1) in [(-1.0f32, 0.0f32), (1.0, 0.0)] { g.line(x, c.y + 118.0 + a1 * 22.0, x + k.gio * 17.0, c.y + 118.0 + b1, 6.0, alpha(m, a)); } } }
                if (0.0..0.5).contains(&sau) { for j in 0..14 { let z = j as f32; let u = sau / 0.5; let y = p.y + ((z * 0.618).fract() - 0.5) * 190.0; let x = p.x + k.gio * (-260.0 + 560.0 * u + (z * 0.37).fract() * 80.0); g.fx_beam(vec2(x, y), vec2(x - k.gio * 150.0, y), 6.0, alpha(core, 0.8 * (1.0 - u)), 0.0, 1.0); } }
            }
            Tro::Dap => {
                let du = kep(k.dem / CAN_CHAM); let vo = if sau >= 0.0 { kep(sau / 0.45) } else { 0.0 }; let ten = if d.ve == 12 { "" } else { "bang" }; let day = kep(q * 1.5) * e;
                if !ten.is_empty() { g.fx_quang(p.x, p.y, l * 3.2, alpha(kc, 0.4 * day)); g.chieu(ten, Dat { z: vec2(l * 6.4, l * 5.6 * (0.4 + 0.6 * nay(q * 1.6))), tan: if s >= 0.6 { vo } else { kep(vo * 0.8) }, sang: 0.25 * (1.0 - kep((t - k.lc) * 6.0)), ..da(p + vec2(0.0, -l * 0.35), l * 5.6, alpha(WHITE, 0.30 + 0.52 * day)) }); }
                else { let w = 26.0 * (0.5 + 0.5 * q); for x in [-1.0f32, 1.0] { g.fx_bolt(vec2(c.x + x * 26.0, c.y - 210.0), p + vec2(x * l * 0.5, -l * 1.4), w, kc, d.sd + (tm * 14.0).floor(), e); } g.fx_star(p.x, p.y - l * 1.6, l * 2.6 * (0.7 + 0.3 * (tm * 20.0).sin()), alpha(core, e)); }
                for j in 0..(k.dem as usize).min(12) { let a = j as f32 * 2.4 + d.sd; let h = vec2(a.cos(), a.sin()); let n = vec2(-h.y, h.x); let b = p + h * l * 0.35; let m = p + h * l * 1.05 + n * l * 0.20 * if j % 2 == 0 { 1.0 } else { -1.0 }; let z = p + h * l * 1.75; g.line(b.x, b.y, m.x, m.y, 2.2, alpha(WHITE, 0.9 * (1.0 - vo))); g.line(m.x, m.y, z.x, z.y, 1.4, alpha(WHITE, 0.7 * (1.0 - vo))); }
                if !k.hit { g.vong(c.x, c.y, l * 2.7, 5.0, Color::new(0.0, 0.0, 0.0, 0.45 * e)); cung(l * 2.7, du, 5.0, alpha(if du >= 1.0 { luc } else { vang }, e)); let u = kep((t - k.lc) * 5.0); if k.lc >= 0.0 && u < 1.0 { g.fx_ring(p.x, p.y, l * 3.0, l * 3.0, core, u); } }
                if sau >= 0.0 && s >= 0.6 { for j in 0..16 { let z = j as f32; let a = z * 2.4; let r = l * (0.8 + 3.6 * eo(vo) * (0.5 + (z * 0.37).fract())); let b = p + vec2(a.cos(), a.sin()) * r + vec2(0.0, 80.0 * vo * vo); let w = (5.0 + 8.0 * (z * 0.61).fract()) * (1.0 - vo); let f = a + vo * 6.0; g.tri(b + vec2(f.cos(), f.sin()) * w, b + vec2((f + 2.2).cos(), (f + 2.2).sin()) * w, b + vec2((f + 4.1).cos(), (f + 4.1).sin()) * w, alpha(core, 0.9 * (1.0 - vo))); } }
            }
            Tro::Giu => {
                let tu = Kp::giu_tu(d); let u = kep(t / tu); let du = kep(k.dem / ((d.t0 - tu) * 0.86)); let giu = self.inp.down || std::env::var("NGU_GIOI").is_ok(); let h = 270.0; let nghi = if k.hit { -120.0 * eo(sau * 2.5) * s } else { 0.0 }; let day = p.y - l * 1.35 - if t >= tu && giu && !k.hit { 10.0 + 3.0 * (tm * 40.0).sin() } else { 0.0 } + nghi; let y = tk.y - h * 0.5 + (day - h * 0.40 - tk.y + h * 0.5) * (u * u * u);
                g.fx_quang(p.x, y + h * 0.3, 190.0, alpha(kc, 0.45 * e)); g.chieu("nui", Dat { tan: if sau >= 0.0 { kep((sau - 0.12) / 0.33) } else { 0.0 }, lat: if d.so % 2 == 0 { 1.0 } else { -1.0 }, ..da(vec2(p.x, y), h, alpha(WHITE, kep(t * 6.0))) });
                if t >= tu && !k.hit { g.fx_circle(p.x, day + 6.0, l * 2.5, 0.28, alpha(if giu { vang } else { kc }, 0.9)); for j in 0..7 { let z = j as f32; let v = (tm * 1.7 + z * 0.37).fract(); g.fx_rock(p.x + (z - 3.0) * 34.0, day + v * 150.0, 6.0 * (1.0 - v), 6.0 * (1.0 - v), hex("#7a6a58"), kc, z); } if giu { g.fx_pillar(p.x, day - 4.0, p.y + l * 1.4, l * 1.3, alpha(vang, 0.35), WHITE); } }
                if !k.hit { g.vong(c.x, c.y, l * 2.7, 5.0, Color::new(0.0, 0.0, 0.0, 0.45 * e)); cung(l * 2.7, du, 5.0, alpha(if du >= 1.0 { luc } else { vang }, e)); }
                if (0.0..0.45).contains(&sau) { for j in 0..14 { let z = j as f32; let a = -0.3 - 2.5 * (z * 0.618).fract(); let r = 210.0 * sau / 0.45 * (0.5 + (z * 0.37).fract()); let w = 11.0 * (1.0 - sau / 0.45); g.fx_rock(p.x + a.cos() * r, p.y - l * 1.2 + a.sin() * r * 0.7 + 200.0 * sau * sau, w, w, hex("#7a6a58"), kc, z); } }
            }
            Tro::Tim => {
                let l = l.min(46.0); let lo = t < 0.62 || k.da && k.hit; for j in 0..3 { let b = k.bong_o(o, j, t.min(d.t0)); let chon = k.da && k.gio as usize == j; if j == 0 && lo { g.fx_aura(b.x, b.y, l * 2.4, alpha(vang, 0.9 * e), WHITE, 5, 2.0); } if chon { g.vong(b.x, b.y, l * 1.32, 3.8, if k.dem > 0.5 { luc } else { hex("#ff8a7a") }); } else if !k.da && t >= k.tim_tu() { g.vong(b.x, b.y, l * 1.20 + 2.5 * (tm * 6.0).sin(), 2.2, alpha(WHITE, 0.6)); } if j > 0 && k.hit { for z in 0..6 { let u = kep(sau / 0.6); let a = z as f32 * 1.05; g.fx_cloud(b.x + a.cos() * 40.0 * u, b.y + a.sin() * 40.0 * u - 50.0 * u, l * 0.9, l * 0.7, Color::new(0.16, 0.05, 0.24, 0.6 * (1.0 - u)), kc, 0.3, z as f32); } } }
            }
            Tro::Hoi => {
                let (cau, dap) = HOI[k.hoi.min(HOI.len() - 1)]; let v = kep(t * 3.0) * e; let w = tk.w - 44.0; let dong = g.wrap(cau, 17.0, w - 34.0); let hh = 26.0 + dong.len() as f32 * 24.0; let y0 = tk.y + 92.0; g.hop(tk.x + 22.0, y0, w, hh, da::THE, alpha(rgb_(0x4a2438), 0.92 * v), alpha(rgb_(0x241020), 0.92 * v)); for (i, x) in dong.iter().enumerate() { g.text_c(x, c.x, y0 + 30.0 + i as f32 * 24.0, 17.0, alpha(hex("#ffe6ee"), v)); }
                for j in 0..3 { let r = o.o_dap(j); let u = kep((t - 0.30 - j as f32 * 0.10) * 5.0); if u <= 0.0 { continue; } let chon = k.da && k.gio as usize == j; let dung = k.chon[j] == 0; if k.da && !chon && !(k.hit && dung) { continue; } g.nut_ve(r.x + 40.0 * (1.0 - u), r.y, r.w, r.h, dap[k.chon[j]], if k.da && dung { da::K::Vang } else if chon { da::K::Do } else { da::K::Xanh }, self.inp.down && r.contains(self.inp.pos)); }
            }
            Tro::Kim => {
                let rr = 150.0; let n = 14; for i in 0..n { let a = k.goc - GOCK.1 + 2.0 * GOCK.1 * i as f32 / n as f32; let b = k.goc - GOCK.1 + 2.0 * GOCK.1 * (i + 1) as f32 / n as f32; let giua = ((a + b) / 2.0 - k.goc).abs() <= GOCK.0; let m = alpha(if giua { luc } else { vang }, 0.75 * e); let (p1, p2, p3, p4) = (c + vec2(a.cos(), a.sin()) * (rr - 24.0), c + vec2(b.cos(), b.sin()) * (rr - 24.0), c + vec2(a.cos(), a.sin()) * rr, c + vec2(b.cos(), b.sin()) * rr); g.tri(p1, p2, p3, m); g.tri(p2, p4, p3, m); }
                let a = -PI / 2.0 + k.kim_v() * if k.da { k.lc } else { t.min(d.t0) }; let h = vec2(a.cos(), a.sin()); let nn = vec2(-h.y, h.x); let (a0, a1) = (c + h * l * 1.9, c + h * (rr + 6.0)); g.tri(a0 + nn * 6.0, a0 - nn * 6.0, a1, alpha(hex("#fff6d8"), e)); g.line(a0.x, a0.y, a1.x, a1.y, 2.0, alpha(hex("#c8902a"), e)); g.fx_star(a1.x, a1.y, 26.0, alpha(vang, e));
                if (0.0..0.45).contains(&sau) { g.fx_ring(c.x, c.y, 260.0, 260.0, kc, sau / 0.45); }
            }
            Tro::Can => {
                let (x0, w, y) = (c.x - 130.0, 260.0, (c.y + 150.0).min(tk.y + tk.h - 134.0)); g.hop(x0, y - 9.0, w, 18.0, da::RANH, alpha(rgb_(0x0a1016), e), alpha(rgb_(0x1c2630), e)); let v = 0.46 * w / 2.0; let trong = k.can.0.abs() < 0.46; g.hop(c.x - v, y - 6.0, v * 2.0, 12.0, da::DAY, alpha(if trong { luc } else { vang }, 0.55 * e), alpha(if trong { luc } else { vang }, 0.35 * e)); let bx = c.x + k.can.0 * (w / 2.0 - 8.0); g.circ(bx, y, 13.0, alpha(BLACK, 0.8 * e)); g.circ(bx, y, 11.0, alpha(if k.can.0 < 0.0 { hex("#4a5464") } else { hex("#f4f8ff") }, e)); g.fx_star(bx, y, 24.0, alpha(core, 0.8 * e)); cung(l * 2.7, k.dem / (d.t0 * 0.80), 5.0, alpha(vang, e)); if k.lc >= 0.0 { let u = kep((t - k.lc) * 4.0); if u < 1.0 { let s = k.can.1.signum(); g.fx_ring(c.x + s * tk.w * 0.27, c.y, 90.0, 90.0, core, u); } }
            }
            Tro::Khac => {
                let m = elc(d.el); let u = kep(t / d.t0); let a = vec2(c.x, tk.y + 96.0); let v = if k.hit { 1.0 } else { u * u * u }; let b = a.lerp(p - vec2(0.0, l * 0.9), v); let ten = ["kiem", "cay", "thuylong", "no", "thienthach"][d.el]; let dung = s > 0.5; let tan = if sau >= 0.0 { kep(sau / if dung { 0.26 } else { 0.5 }) } else { 0.0 }; let h = [190.0, 200.0, 190.0, 200.0, 165.0][d.el] * (0.42 + 0.58 * v);
                g.fx_quang(b.x, b.y, h * 0.7, alpha(m, 0.65 * (1.0 - tan))); g.chieu(ten, Dat { tan, v: m, uon: if d.el == 2 { (h * 0.10, tm * 10.0) } else { (0.0, 0.0) }, g: match d.el { 2 => PI * 0.42 * v, 3 => tm * 2.0, 4 => 0.3, _ => 0.0 }, ..da(b, h, alpha(WHITE, kep(t * 5.0))) });
                if !k.hit { let tn = format!("{} kiếp", vs(&t_("LE")[LE_KEYS[d.el]][0])); g.chu_noi(&tn, c.x, tk.y + 168.0, 25.0, alpha(mix(m, WHITE, 0.35), e)); }
                // ba hành để chọn
                for j in 0..3 { let q = o.o_he(j); let x = k.chon[j]; let mc = elc(x); let chon = k.da && k.gio as usize == j; if k.da && !chon { continue; } let z = if chon { 1.0 + 0.25 * kep((t - k.lc) * 6.0) } else { nay((t - 0.08 * j as f32) * 4.0) }; if z <= 0.0 { continue; } g.fx_quang(q.x, q.y, 58.0 * z, alpha(mc, 0.55 * e)); g.circ(q.x, q.y, 35.0 * z, alpha(rgb_(0x0c1a20), 0.88 * e)); g.vong(q.x, q.y, 35.0 * z, 3.0, alpha(if chon { if x == tri(d.el) { luc } else { hex("#ff8a7a") } } else { mc }, e)); g.bt(&format!("le_{}", LE_KEYS[x]), q.x, q.y - 7.0, 38.0 * z, e, 0.0); g.chu_noi(vs(&t_("LE")[LE_KEYS[x]][0]), q.x, q.y + 24.0, 14.0, alpha(WHITE, e)); let y = khac_ai(x); if !k.hit { g.chu_noi(&format!("khắc {}", vs(&t_("LE")[LE_KEYS[y]][0])), q.x, q.y + 51.0, 13.5, alpha(mix(elc(y), WHITE, 0.45), e)); } }
                if (0.0..0.5).contains(&sau) { let u = sau / 0.5; if dung { let x = elc(tri(d.el)); g.fx_shield(p.x, p.y, l * (2.0 + 1.2 * u), x, 1.4 * (1.0 - u)); g.fx_ring(p.x, p.y, 240.0, 240.0, x, u); } match d.el { 0 => for r in [-0.6f32, 0.7] { g.fx_slash(p.x, p.y, l * 3.0, r, m, core, u); }, 3 => for j in 0..5 { g.fx_flame(p + vec2((j as f32 - 2.0) * 26.0, l * 1.3), vec2(0.0, -1.0), 150.0 * (1.0 - u), 30.0, m, core, d.sd + j as f32); }, 2 => g.fx_wave(p.x, p.y + l, 240.0, 74.0, m, core, u), _ => for j in 0..10 { let a = j as f32 * 0.628; let r = 150.0 * eo(u); let w = 9.0 * (1.0 - u); g.fx_rock(p.x + a.cos() * r, p.y + a.sin() * r + 60.0 * u * u, w, w, if d.el == 1 { hex("#4a7a3a") } else { hex("#8a6a48") }, m, j as f32); } } }
            }
        }
    }
    pub fn kp_draw(&self) {
        let Some(k) = &self.kp else { return };
        let g = &self.g; let tank = self.tank(); let t = self.t; let s = g.s; let o = self.kp_san(k); let (l, c0) = (o.l, o.c); let cg = if k.ph == 3 && k.ok && k.m == 0 { k.f.cg.saturating_sub(1) } else { k.f.cg };
        let d = if k.ph == 1 { k.dot() } else { None }; let ve = match d { Some(d) => d.ve, None if k.m == 0 || k.m == 3 => k.lk, None => 0 }; let (core, kc) = if k.m == 2 { (hex("#fff6d0"), hex("#ffd060")) } else if k.m == 1 { kcol(cg) } else { let c = Color::from_hex(LK[if k.lk >= THUONG_ { k.lk } else { ve }].c); (mix(c, WHITE, 0.72), c) }; let kd = if let Some(d) = d { if d.tro == Tro::Khac { elc(d.el) } else if ve < THUONG_ && (k.m == 0 || k.m == 3) { Color::from_hex(LK[ve].c) } else { kc } } else { kc }; let q3 = if k.ph == 3 { (k.t / dur3(k)).min(1.0) } else { 0.0 };
        unsafe { get_internal_gl().quad_gl.scissor(Some(((tank.x * s) as i32, (tank.y * s) as i32, (tank.w * s) as i32, (tank.h * s) as i32))); }
        let sh = vec2((r() as f32 - 0.5) * k.shake * 16.0, (r() as f32 - 0.5) * k.shake * 16.0);
        // trời của từng loại kiếp, mây kiếp cuộn vào từ hai bên
        let (tr, may) = match if k.lk == 14 && k.m == 0 { 14 } else { ve } { 1 | 8 => ((0.09, 0.012, 0.01, 0.80), 0x2e1210), 2 => ((0.01, 0.06, 0.07, 0.74), 0x18343a), 3 => ((0.01, 0.05, 0.12, 0.76), 0x1c3048), 4 => ((0.06, 0.045, 0.02, 0.78), 0x30281a), 5 => ((0.04, 0.035, 0.065, 0.78), 0x2a2636), 6 => ((0.05, 0.0, 0.09, 0.84), 0x240f38), 9 => ((0.17, 0.05, 0.11, 0.62), 0x9a5a72), 10 => ((0.055, 0.045, 0.02, 0.82), 0x3a3222), 11 => ((0.02, 0.03, 0.05, 0.76), 0x2c3444), 14 => ((0.05, 0.0, 0.07, 0.86), 0x200f2e), _ => ((0.01, 0.01, 0.06, 0.80), 0x1a1a34) }; let tr = if k.m == 2 { (0.01, 0.01, 0.06, 0.80) } else { tr };
        g.rect(tank.x, tank.y, tank.w, tank.h, Color::new(tr.0, tr.1, tr.2, tr.3 * k.a));
        let e0 = if k.ph == 0 { eo(k.t / (k.tu * 0.72)) } else { 1.0 }; let open = if k.ph == 3 && k.ok { eo(k.t / 1.2) } else { 0.0 };
        if k.a > 0.02 || open < 1.0 {
            let dk = if k.m == 2 { hex("#c8a870") } else { mix(Color::from_hex(may), kc, 0.14) };
            if k.m != 2 { if k.lk == 14 && k.m == 0 { g.fx_quang(tank.x + tank.w / 2.0, tank.y + 110.0, 260.0 * e0, alpha(kc, 0.6 * (1.0 - open))); g.chieu("k_hon", Dat { g: t * 0.25, ..Dat::moi(vec2(tank.x + tank.w / 2.0 + sh.x, tank.y + 112.0), 250.0 * e0 * (1.0 - open), WHITE, kc) }); } else if matches!(ve, 0 | 7 | 12) || k.m == 1 { let rx = tank.w * 0.98 * e0 * (1.0 - open); if hinh::o("k_xoay").is_some() { g.chieu_det("k_xoay", vec2(tank.x + tank.w / 2.0 + sh.x, tank.y + 74.0), rx, 0.40, -t * 0.7, alpha(mix(WHITE, kd, 0.35), 0.95), kc, 0.0); } else { g.fx_vortex(tank.x + tank.w / 2.0 + sh.x, tank.y + 66.0, rx * 0.47, 0.36, alpha(kc, 0.9), core, 1.0); } } }
            for j in 0..9 { let u = j as f32 / 8.0; let d = if u < 0.5 { -1.0 } else { 1.0 }; let x = tank.x + tank.w * (u * 1.1 - 0.05) + d * (1.0 - e0) * tank.w * 0.7 + d * open * tank.w * 0.75 + (t * 0.5 + j as f32 * 2.0).sin() * 9.0; let y = tank.y + 14.0 + (j % 3) as f32 * 17.0; g.fx_cloud(x + sh.x, y, tank.w * 0.27, 62.0, alpha(dk, if matches!(ve, 9 | 10) && k.m == 0 { 0.60 } else { 0.97 } * e0), mix(kd, core, 0.35), (0.22 + k.fl * 0.8).min(1.0), j as f32 * 3.7); }
        }
        if let Some(d) = d { self.dot_sau(k, d, &o, kd, mix(kd, WHITE, 0.72)); }
        // vị trí cá: bơi ra giữa bể, bay lên khi phi thăng, chìm nhẹ khi thua
        let dong = d.map_or(false, |d| d.ve == 3 && !k.hit && k.t > 0.4); let mut p = if k.ph == 0 { k.from.lerp(c0, eo(k.t / (k.tu * 0.6))) } else { c0 } + sh * 0.6 + k.lech; if !dong { p.y += (t * 1.8).sin() * 3.0; } if let Some(d) = d { match d.tro { Tro::Tim => p = k.bong_o(&o, 0, k.t.min(d.t0)), Tro::Giu if !k.hit && k.t > Kp::giu_tu(d) => p.y += 20.0 * (1.0 - kep(k.dem / 0.5)), Tro::Can => p.x += k.can.0 * 34.0, _ => {} } }
        let mut fl = l; let mut tilt = 0.0; let mut dim = 1.0;
        if k.ph == 3 { if k.m == 2 { let u = ((k.t - 1.0) / 2.6).clamp(0.0, 1.0); let u = u * u * (3.0 - 2.0 * u); p = c0 + vec2((u * 9.0).sin() * 46.0 * (1.0 - u), (tank.y + 74.0 - c0.y) * u); fl = l * (1.0 - 0.85 * u); tilt = -1.0 * (u * 4.0).min(1.0); } else if k.ok { fl = l * (1.0 + 0.35 * (1.0 - eo(k.t / 0.7))); } else { p.y += 26.0 * eo(q3 * 1.6); tilt = 0.35 * (q3 * 5.0).min(1.0); dim = 0.5; } }
        if d.map_or(false, |d| d.tro == Tro::Tim) { fl = fl.min(46.0); } if let Some(d) = d { match d.ve { 2 => tilt += -k.lech.x * 0.004, 10 => dim = 1.0 - 0.45 * kep(k.t / d.t0) * (1.0 - k.tong()), _ => {} } }
        // pháp trận dưới và quanh thân; đã bày trận thì có thêm một vòng lớn
        let ca = if k.ph == 3 { if k.ok { 1.0 - q3 * q3 } else { (1.0 - q3 * 4.0).max(0.0) } } else { e0 }; let gc = if k.ph == 3 && k.ok { gcol(k.f.cg) } else { hex("#ffe08a") }; let tim = d.map_or(false, |d| d.tro == Tro::Tim);
        if ca > 0.0 { g.fx_circle(c0.x, c0.y + l * 1.75, l * 3.1 * e0, 0.27, alpha(mix(gc, hex("#ffd060"), 0.5), 0.8 * ca)); if k.tran && k.ph < 3 { g.chieu_det("batquai", vec2(c0.x, c0.y + l * 1.9), l * 8.6 * e0, 0.30, t * 0.4, alpha(hex("#ffe6a0"), 0.75 * ca), gc, 0.0); } }
        // cột sáng đột phá
        if k.ph == 3 && k.ok {
            let o = eo(k.t / 0.35); let f = (1.0 - ((q3 - 0.72) / 0.28).max(0.0)).min(1.0); let w = l * 2.1 * o * (0.9 + 0.1 * (t * 9.0).sin());
            g.fx_pillar(c0.x, tank.y - 10.0, c0.y + l * 2.1, w, alpha(gc, 0.55 * f), WHITE); g.fx_aura(c0.x, c0.y, l * 4.2 * o, alpha(gc, 0.42 * f), WHITE, 6, 5.0);
            if k.m == 2 { g.fx_vortex(c0.x, tank.y + 74.0, l * 3.2 * o, 0.42, alpha(hex("#ffd060"), f), WHITE, 1.6); g.fx_star(c0.x, tank.y + 74.0, l * 4.2 * o, alpha(hex("#fff3c0"), 0.8 * f)); }
            for j in 0..3 { let u = (k.t * 0.55 + j as f32 / 3.0).fract(); g.fx_circle(c0.x, c0.y + l * 1.7 - u * l * 4.8, l * (2.1 - u * 0.9), 0.25, alpha(gc, (u * PI).sin() * f)); }
            // sen vàng nở dưới chân
            self.lotus(c0.x, c0.y + l * 1.85, l * 1.7 * eo((k.t - 0.25) / 1.0), f, gc);
            for j in 0..26 { let z = j as f32; let u = (k.t * 0.26 * (0.7 + (z * 0.37).fract()) + (z * 0.618).fract()).fract(); let x = tank.x + tank.w * (z * 0.379).fract() + (t * 1.4 + z).sin() * 15.0; let y = tank.y + tank.h * u; let a = (u * PI).sin() * f * (k.t * 2.0).min(1.0); if j % 2 == 0 { self.petal(vec2(x, y), t * 2.0 + z, 7.0 + (z * 0.7).fract() * 5.0, Color::new(1.0, 0.74 + 0.2 * (z * 0.3).fract(), 0.62, a)); } else { g.fx_star(x, y, 9.0, alpha(hex("#ffe9a0"), a)); } }
        }
        // linh khí hút vào cá lúc tụ lực
        if k.ph < 3 && !tim { let sp = if k.ph == 2 { 1.6 } else { 0.7 }; for j in 0..if k.ph == 1 { 9 } else { 18 } { let z = j as f32; let u = (t * sp * (0.6 + (z * 0.37).fract() * 0.6) + z * 0.13).fract(); let an = z * 2.4 + u * 1.6; let rr = l * 4.4 * (1.0 - u) + l * 0.4; g.fx_star(p.x + an.cos() * rr, p.y + an.sin() * rr * 0.8, 11.0 * u, alpha(if j % 3 == 0 { kc } else { hex("#ffe9a0") }, u * e0)); } g.fx_aura(p.x, p.y, l * 2.4, alpha(hex("#ffd98a"), 0.6 * e0), core, 5, 2.0); }
        let lk = look(&k.f); let ng = !k.f.hh.is_empty() && k.f.ng == 0; let nhip_boi = if dong { 0.0 } else if k.ph == 3 && k.m == 2 { 2.4 } else { 1.2 };
        // hai bóng tâm ma đứng cạnh con cá thật
        if let (true, Some(d)) = (tim, d) { let an = if k.t < 0.62 || k.hit { 1.0 } else { 0.42 }; dim = an; for j in 1..3 { let b = k.bong_o(&o, j, k.t.min(d.t0)); let a = if k.hit { kep(1.0 - (k.t - d.t0) * 2.5) } else { kep(k.t * 4.0) }; if a > 0.05 { let z = l.min(46.0) * (0.6 + 0.4 * a); if ng { g.nguoi(&k.f.k, &lk, &crate::nguoi::dang(&k.f), b.x, b.y - l * 0.18, z * 1.26, 1.0, t * 1.2 + j as f32, 0.0, 0.42, 0.0); } else { g.fish(&k.f.k, &lk, b.x, b.y, z, 1.0, t * 1.2 + j as f32, 0.0, 0.42); } } } }
        if ng && k.m == 1 && k.ph == 3 && k.ok { // lột xác: cá sáng dần rồi co lại, bóng người trắng vươn lên và hiện màu
            let u = (k.t / 0.55).min(1.0); let v = ((k.t - 0.30) / 0.75).clamp(0.0, 1.0); let ve = eo(v);
            if u < 1.0 { let mut l0 = lk.clone(); for c in [&mut l0.a, &mut l0.b, &mut l0.f, &mut l0.k] { *c = mix(*c, WHITE, 0.4 + 0.6 * u); } l0.m.clear(); l0.fm.clear(); g.fish(&k.f.k, &l0, p.x, p.y, l * (1.0 - 0.75 * u * u), 1.0, t * 3.0, -1.1 * u, 1.0); }
            if v > 0.0 { g.nguoi(&k.f.k, &lk, &crate::nguoi::dang(&k.f), p.x, p.y + l * 0.5 * (1.0 - ve) - l * 0.40 * ve, l * 1.46 * (0.35 + 0.65 * ve), 1.0, t * 1.2, 0.0, 1.0, (1.0 - (k.t - 0.75) / 0.8).clamp(0.0, 1.0)); }
            if k.t < 1.6 { g.fx_star(p.x, p.y, l * 3.4 * (k.t * 3.0).min(1.0) * (1.0 - k.t / 1.6), WHITE); }
        } else if k.m == 3 { self.kp_trung(k, p, l, fl, tilt, dim, e0, q3); } else if ng { g.nguoi(&k.f.k, &lk, &crate::nguoi::dang(&k.f), p.x, p.y - l * 0.18, fl * 1.26, 1.0, t * nhip_boi, tilt, dim, 0.0); } else { g.fish(&k.f.k, &lk, p.x, p.y, fl, 1.0, t * nhip_boi, tilt, dim); }
        // vật hộ kiếp: bay ra từ người cá lúc mây tụ, lượn quanh khi đỡ kiếp, qua được thì hóa thành ánh sáng, thua thì vỡ
        if let (Some((j, tt)), false) = (k.vk, tim) { let ten = loaikiep::VK_BT[j]; let m = rk_color(tt); let ra = if k.ph == 0 { nay(((k.t - 0.25) / 0.8).clamp(0.0, 1.0)) } else { 1.0 }; let a = t * 0.9; let q = if k.ph == 0 { let u = eo(((k.t - 0.25) / 1.0).clamp(0.0, 1.0)); p + vec2(0.0, -l * 2.35 * u).lerp(vec2(a.cos() * l * 2.1, a.sin() * l * 0.75 - l * 0.5), eo(((k.t - k.tu + 0.7) / 0.7).clamp(0.0, 1.0))) } else { p + vec2(a.cos() * l * 2.1, a.sin() * l * 0.75 - l * 0.5) }; let tan = if k.ph == 3 { (k.t / if k.ok { 1.1 } else { 0.5 }).min(1.0) } else { 0.0 }; let z = (if k.ph == 0 { 74.0 - 22.0 * ((k.t - k.tu + 0.7) / 0.7).clamp(0.0, 1.0) } else { 52.0 }) * ra * (1.0 + 0.5 * tan); if z > 1.0 && tan < 1.0 { g.fx_quang(q.x, q.y, z * 1.05, alpha(m, (0.55 + 0.35 * k.fl) * (1.0 - tan))); if k.ph < 3 { for i in 0..5 { let b = a - 0.16 * (i + 1) as f32; if k.ph > 0 { let v = p + vec2(b.cos() * l * 2.1, b.sin() * l * 0.75 - l * 0.5); g.fx_star(v.x, v.y, 15.0 - 2.4 * i as f32, alpha(m, 0.5 - 0.09 * i as f32)); } } } g.chieu(ten, Dat { tan, sang: 0.25 * k.fl.min(1.0) + tan * 0.6, ..Dat::moi(q, z, WHITE, m) }); } if k.ph == 0 { let v = kep((k.t - 0.7) * 3.0) * kep((k.tu - k.t) * 3.0); g.chu_noi(&format!("{} hộ thân", loaikiep::VK[j].0), p.x, q.y - 48.0, 15.5, alpha(mix(m, WHITE, 0.45), v)); } }
        // kết giới nứt dần theo số lần đỡ hụt
        if k.ph < 3 && k.m != 2 && !tim { let u = k.mon; let sc = mix(hex("#ffe08a"), hex("#ff7a4a"), u); g.fx_shield(p.x, p.y, l * 1.85 * e0, sc, (1.25 - u * 0.75 + k.fl * 0.9) * e0);
            for j in 0..((u * 13.0) as usize).min(12) { let a = j as f32 * 2.1 + 0.6; let d = vec2(a.cos(), a.sin()); let n = vec2(-d.y, d.x); let b = p + d * l * 1.8; let m = p + d * l * 1.35 + n * l * 0.16 * if j % 2 == 0 { 1.0 } else { -1.0 }; let e = p + d * l * (0.95 + 0.2 * (j as f32 * 1.7).sin()); g.line(b.x, b.y, m.x, m.y, 1.5, alpha(WHITE, 0.75)); g.line(m.x, m.y, e.x, e.y, 1.0, alpha(WHITE, 0.55)); } }
        if let Some(d) = d { self.dot_truoc(k, d, &o, p, kd, mix(kd, WHITE, 0.72)); }
        for b in &k.bolts { g.fx_bolt(b.0, b.1, b.2, kd, b.3 + (b.4 * 9.0).floor(), b.4.min(1.0) * 1.3); if b.2 > 20.0 { g.fx_bolt(b.0 + vec2(9.0, 0.0), b.1, b.2 * 0.6, core, b.3 + 7.0 + (b.4 * 9.0).floor(), b.4.min(1.0)); } g.fx_star(b.1.x, b.1.y, b.2 * 1.9 * b.4, alpha(core, 0.7)); }
        for v in &k.v { let (vc, _) = vfx::el_c(v.el); let q = v.t / v.d; g.fx_ring(v.b.x, v.b.y, 118.0 * v.pow, 118.0 * v.pow, vc, q); g.fx_ring(v.b.x, v.b.y + l * 1.7, 150.0 * v.pow, 40.0 * v.pow, core, q); for j in 0..18 { let a = j as f32 * 2.4 + v.sd; let e = eo(q); let d = l * v.pow * (0.9 + (j as f32 * 0.37).fract()); g.fx_star(v.b.x + a.cos() * d * e, v.b.y + a.sin() * d * e + 40.0 * q * q, 15.0 * (1.0 - q), core); } }
        // thất bại: kết giới vỡ, khói đen
        if k.ph == 3 && !k.ok { for j in 0..20 { let z = j as f32; let a = z * 2.4; let u = eo(q3 * 1.5); let q = p + vec2(a.cos(), a.sin()) * l * (1.7 + 2.0 * u * (0.5 + (z * 0.37).fract())) + vec2(0.0, 90.0 * q3 * q3); let z2 = (5.0 + 6.0 * (z * 0.61).fract()) * (1.0 - q3); let b = a + q3 * 7.0; g.tri(q + vec2(b.cos(), b.sin()) * z2, q + vec2((b + 2.2).cos(), (b + 2.2).sin()) * z2, q + vec2((b + 4.0).cos(), (b + 4.0).sin()) * z2, Color::new(1.0, 0.82, 0.55, 0.8 * (1.0 - q3))); } for j in 0..7 { let u = (t * 0.4 + j as f32 / 7.0).fract(); g.fx_cloud(p.x + (j as f32 * 2.0).sin() * l * 0.5, p.y - u * l * 2.4, l * (0.4 + 0.5 * u), l * (0.3 + 0.4 * u), Color::new(0.10, 0.09, 0.12, 0.6 * (1.0 - u) * (1.0 - q3)), hex("#4a4450"), 0.1, j as f32); } }
        // chớp sáng
        if k.fl > 0.0 { let c = if k.ph == 3 { if k.ok { hex("#fff6dc") } else { hex("#ff8a7a") } } else { core }; g.rect(tank.x, tank.y, tank.w, tank.h, alpha(c, (k.fl * if k.ph == 3 { 0.6 } else { 0.16 } * if self.st.chop > 0 { 0.2 } else { 1.0 }).min(0.66))); }
        if k.ph == 2 { g.rect(tank.x, tank.y, tank.w, tank.h, Color::new(0.0, 0.0, 0.02, 0.5 * (k.t / HUSH).min(1.0))); g.fx_star(p.x, p.y, l * (1.0 + 2.6 * (k.t / HUSH).powi(2)), WHITE); }
        self.kp_chu(k, d, &o, kc, core, gc, q3);
        unsafe { get_internal_gl().quad_gl.scissor(None); }
    }
    /// quả trứng giữa cảnh Xuất Thế Kiếp: thần thú của huyết mạch hiện sau lưng, vỏ nứt dần theo từng đợt, thua thì bị xích trời khóa lại
    fn kp_trung(&self, k: &Kp, p: Vec2, l: f32, fl: f32, tilt: f32, dim: f32, e0: f32, q3: f32) {
        let g = &self.g; let t = self.t; let mau = k.f.hm.as_ref().and_then(|h| hx(&h.k)).map_or(rk_color(k.f.rk()), |d| hex(vs(&d[3]))); let lk = look(&k.f); let vo = mix(lk.a, hex("#f6efd8"), 0.62); let n = k.w.len().max(1) as f32; let nut = if k.ph == 0 { 0.0 } else { (k.i as f32 / n).min(1.0) * 0.55 };
        self.mach_ve(&k.f, p - vec2(0.0, l * 1.5), l * 6.0, e0 * if k.ph == 3 { if k.ok { 1.3 * (1.0 - q3 * q3) } else { (0.6 - q3 * 2.0).max(0.0) } } else { 0.55 + 0.45 * k.fl.min(1.0) }); let rung = if k.ph == 1 { (t * 31.0).sin() * (0.03 + 0.10 * k.shake) } else { (t * 2.0).sin() * 0.03 };
        g.fx_quang(p.x, p.y, l * 2.6, alpha(mau, 0.55 * dim)); g.fx_egg(p.x, p.y, fl * 1.12, rung + tilt * 0.6, mix(BLACK, vo, dim), mix(mau, WHITE, 0.2), nut, k.f.id.len() as f32 + 1.0);
        if k.ph == 3 && !k.ok { let v = eo(k.t / 0.4); g.chieu("xich", Dat { sang: 0.5 * (1.0 - v), ..Dat::moi(p, l * 4.4 * (1.9 - 0.9 * v), alpha(WHITE, v.min(1.0 - ((q3 - 0.85) / 0.15).max(0.0))), hex("#ffd060")) }); }
    }
    /// chữ và nút của cảnh
    fn kp_chu(&self, k: &Kp, d: Option<&Dot>, o: &San, kc: Color, core: Color, gc: Color, q3: f32) {
        let g = &self.g; let t = self.t; let tank = o.o; let l = o.l; let cx = tank.x + tank.w / 2.0;
        if k.ph < 3 {
            { let (y0, y1) = (tank.y + tank.h - 150.0, tank.y + tank.h); let (c0, c1) = (Color::new(0.0, 0.01, 0.03, 0.0), Color::new(0.0, 0.01, 0.03, 0.66 * k.a)); let s = g.s; let v = |x: f32, y: f32, c: Color| fx::vx(vec2(x, y) * s, 0.0, 0.0, c, Vec4::ZERO); let ym = y0 + 62.0; let cm = Color::new(0.0, 0.01, 0.03, 0.46 * k.a); fx::grid(vec![v(tank.x, y0, c0), v(tank.x + tank.w, y0, c0), v(tank.x, ym, cm), v(tank.x + tank.w, ym, cm), v(tank.x, y1, c1), v(tank.x + tank.w, y1, c1)], 2); }
            let a = (k.t * 3.0).min(1.0).max(if k.ph > 0 { 1.0 } else { 0.0 }); let ty = tank.y + tank.h - 74.0; let nm: String = match k.m { 0 => LK[k.lk].n.to_uppercase(), 1 => "HÓA HÌNH KIẾP".into(), 3 => "XUẤT THẾ KIẾP".into(), _ => "THIÊN MÔN MỞ".into() };
            self.otxt(&nm, cx, ty, 30.0, tank.w - 40.0, alpha(mix(kc, WHITE, 0.45), a)); let cong = if k.m == 3 { crate::xuatthe::GOPT } else { GOP } * k.tong() as f64; let tl = format!("vượt qua {}%{}", k.p0.round(), if cong >= 0.5 { format!(" +{}%", cong.round()) } else { String::new() });
            let sb = match k.m { 0 => format!("{} · {} lên {} · {}", k.f.n, cg_name(k.f.cg), cg_name((k.f.cg + 1).min(CG_MAX)), tl), 1 => format!("{} · hóa thành {} · {}", k.f.n, hh_name(&k.hh), tl), 3 => format!("{} · {}", LK[k.lk].n, tl.replace("vượt qua", "trụ được")), _ => format!("{} rời tông môn, bay lên thượng giới", k.f.n) }; self.otxt(&sb, cx, ty + 24.0, 14.0, tank.w - 24.0, alpha(hex("#fff0c8"), a));
            let n = k.w.len(); for j in 0..n { let x = cx + (j as f32 - (n as f32 - 1.0) / 2.0) * 18.0; let y = ty + 43.0; let co = k.s.get(j).copied(); g.circ(x, y, 5.5, Color::new(0.0, 0.0, 0.0, 0.6 * a)); let m = match co { Some(v) if v >= 0.95 => hex("#ffe08a"), Some(v) if v >= 0.58 => hex("#8cf0a0"), Some(_) => mix(kc, BLACK, 0.35), None => Color::new(1.0, 1.0, 1.0, 0.22) }; g.circ(x, y, 4.0, alpha(m, m.a * a)); if co.map_or(false, |v| v >= 0.95) { g.fx_star(x, y, 11.0, alpha(core, a)); } }
            if k.ph == 0 && k.m != 2 {
                let v = kep((k.t - 0.35) * 3.0); let cau_x = if k.m == 3 { match k.f.hm.as_ref().filter(|h| hx_tier(&h.k) >= 3).and_then(|h| hx(&h.k)) { Some(d) => format!("Trong trứng là huyết mạch {}. Quá bá đạo, trời không cho nó ra đời yên ổn.", vs(&d[0])), None => "Con cá trong trứng không giống bất cứ thứ gì trời từng đặt tên, nên trời muốn xóa nó đi.".into() } } else { String::new() }; let cau = match k.m { 0 => LK[k.lk].y, 3 => &cau_x, _ => "Năm hành lần lượt gột rửa thân cá, qua đủ thì thành người." }; let dg = g.wrap_deu(cau, 15.0, tank.w - 56.0); let y0 = ty - 36.0 - dg.len() as f32 * 20.0; for (i, x) in dg.iter().enumerate() { g.chu_noi(x, cx, y0 + i as f32 * 20.0, 15.0, alpha(hex("#e8f0ea"), v)); }
                if let Some(d) = k.w.first() { let s = cach_ve(d.tro, d.ve); let w = g.ttw(s, 17.0) + 30.0; g.hop(cx - w / 2.0, tank.y + 122.0, w, 30.0, da::THE, alpha(rgb_(0x20343a), 0.88 * v), alpha(rgb_(0x101d22), 0.88 * v)); g.chu_noi(s, cx, tank.y + 143.0, 17.0, alpha(hex("#ffe9b0"), v)); }
                if k.m < 2 && !k.tran { if let Some(i) = self.st.find(&k.id) { if self.st.kt_du(i) { let r = self.kp_tran_r(o); let (gia, lt) = self.st.kt_gia(i); let u = kep((k.t - 0.3) * 4.0); if u > 0.0 { g.nut_ve(r.x, r.y + 10.0 * (1.0 - u), r.w, r.h, "", da::K::Vang, self.inp.down && r.contains(self.inp.pos)); g.text_c("Bày trận, tỉ lệ +10%", r.x + r.w / 2.0, r.y + 20.0 + 10.0 * (1.0 - u), 15.5, rgb_(0x35200a)); let gs = fmt_num(gia); let w = g.tw(&gs, 13.5); g.bt(xu_bt(lt), r.x + r.w / 2.0 - w / 2.0 - 5.0, r.y + 33.0 + 10.0 * (1.0 - u), 18.0, 1.0, 0.0); g.text(&gs, r.x + r.w / 2.0 - w / 2.0 + 7.0, r.y + 38.0 + 10.0 * (1.0 - u), 13.5, rgb_(0x35200a)); } } } }
            }
            if let Some(d) = d { let hd = !k.da || matches!(d.tro, Tro::Dap | Tro::Giu | Tro::Cham | Tro::Loc | Tro::Can); if !k.hit && hd && !(d.tro == Tro::Tim && k.t < 0.62) { let s = cach_ve(d.tro, d.ve); let v = kep(k.t * 5.0); g.chu_noi(s, cx, if d.tro == Tro::Khac { ty - 32.0 } else if d.tro == Tro::Hoi { tank.y + 80.0 } else { ty - 36.0 }, 18.0, alpha(hex("#ffe9b0"), v * (0.82 + 0.18 * (t * 5.0).sin()))); } if d.tro == Tro::Tim && k.t < 0.62 { g.chu_noi("Con có hào quang là cá thật", cx, ty - 36.0, 18.0, hex("#ffe9b0")); } }
            if k.chu.1 > 0.0 && !k.chu.0.is_empty() { let u = 1.0 - k.chu.1; let v = nay(u * 5.0); self.otxt(&k.chu.0, cx, o.c.y - l * 2.35 - 26.0 * u, 34.0 * v.max(0.2), tank.w - 40.0, alpha(k.chu.2, (k.chu.1 * 3.0).min(1.0))); }
        } else {
            let e = eo(k.t / 0.45); let f = (1.0 - ((q3 - 0.82) / 0.18).max(0.0)).min(1.0); let z = 46.0 * (2.2 - 1.2 * e); let ty = tank.y + tank.h * 0.22;
            let c = if k.ok { mix(gc, hex("#ffe08a"), 0.55) } else { hex("#ff7a6a") }; if k.ok { g.fx_star(cx, ty - 12.0, 190.0 * e * (0.7 + 0.3 * (t * 2.0).sin()), alpha(c, 0.35 * f)); }
            self.otxt(&k.big, cx, ty, z, tank.w - 36.0, alpha(c, e * f)); self.otxt(&k.sub, cx, ty + 28.0, 15.0, tank.w - 40.0, alpha(hex("#fff6dc"), ((k.t - 0.35) * 3.0).clamp(0.0, 1.0) * f)); if !k.sub2.is_empty() { let v = ((k.t - 0.7) * 3.0).clamp(0.0, 1.0) * f; self.otxt(&k.sub2, cx, ty + 52.0, 15.5, tank.w - 40.0, alpha(hex("#ffe08a"), v)); }
            if k.ok && k.m == 0 { let v = nay((k.t - 0.6) * 2.4) * f; if v > 0.02 { let y = ty + 92.0; g.fx_quang(cx, y, 52.0 * v, alpha(kc, 0.6 * f)); g.chieu_bt(LK[k.lk].bt, cx, y, 58.0 * v, alpha(WHITE, f)); } }
        }
        let b = self.kp_skip_r(); g.nut_ve(b.x, b.y, b.w, b.h, "Bỏ qua", da::K::Toi, false);
    }
    /// chữ thư pháp có viền, tự thu cho vừa bề ngang
    pub fn otxt(&self, s: &str, cx: f32, y: f32, z: f32, mw: f32, c: Color) { let g = &self.g; let w = g.ttw(s, z); let z = if w > mw { z * mw / w } else { z }; let x = cx - g.ttw(s, z) / 2.0; let o = (z * 0.055).max(1.0); let k = Color::new(0.07, 0.02, 0.03, 0.85 * c.a); for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o * 1.5), (o * 0.7, o), (-o * 0.7, o)] { g.title_text(s, x + dx, y + dy, z, k); } g.title_text(s, x, y, z, c); }
    fn petal(&self, p: Vec2, a: f32, l: f32, c: Color) { let g = &self.g; let d = vec2(a.cos(), a.sin()) * l; let n = vec2(-d.y, d.x) * (0.15 + 0.4 * (a * 1.3).sin().abs()); g.tri(p - d, p + n, p + d, c); g.tri(p - d, p - n, p + d, mix(c, Color::new(1.0, 1.0, 1.0, c.a), 0.4)); }
    fn lotus(&self, x: f32, y: f32, w: f32, a: f32, tint: Color) {
        if w < 2.0 { return; } let g = &self.g; g.fx_star(x, y - w * 0.2, w * 1.9, alpha(hex("#ffd060"), 0.5 * a));
        for (row, n, h, sp, lo, hi) in [(0, 9, 0.62, 1.18, "#d8862a", "#ffd98a"), (1, 7, 0.60, 0.86, "#e8a03a", "#ffeab0"), (2, 5, 0.52, 0.5, "#f4b850", "#fff6d8")] { for j in 0..n { let u = j as f32 / (n as f32 - 1.0) * 2.0 - 1.0; let an = -1.5708 + u * sp; let d = vec2(an.cos(), an.sin()); let k = w * h * (1.0 - 0.12 * u * u); let o = vec2(x + u * w * 0.30, y - row as f32 * w * 0.03); let nn = vec2(-d.y, d.x) * k * 0.30; let (m, e) = (o + d * k * 0.52, o + d * k + vec2(0.0, -k * 0.06)); let (c0, c1) = (alpha(mix(hex(lo), tint, 0.12), a), alpha(mix(hex(hi), tint, 0.10), a)); g.tri(o, m + nn, m, c0); g.tri(o, m, m - nn, mix(c0, c1, 0.4)); g.tri(m + nn, e, m, c1); g.tri(m, e, m - nn, mix(c1, Color::new(1.0, 1.0, 1.0, a), 0.35)); } }
        g.ell(x, y + w * 0.02, w * 0.42, w * 0.075, 0.0, alpha(hex("#b86a20"), a));
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    /// hóa hình: bày trận cộng mười, hụt lần nào thì lần sau thêm tám, thành rồi thì thôi
    #[test]
    fn hoa_hinh_quen_kiep() {
        let mut s = State::default(); s.fish.clear(); let mut f = Fish::new("koi"); f.id = "a".into(); f.cg = 6; f.lv = 65; s.fish.push(f); s.xu = 1e6; s.ngoc = 500.0; let p0 = s.hh_p(0); s.fish[0].kt = 1; assert_eq!(s.hh_p(0), p0 + 10.0);
        for n in 1..=5u8 { assert!(s.hh_try_r(0, "tuong", 99.9).is_some()); assert_eq!((s.fish[0].kt, s.fish[0].hhx), (0, n.min(4))); } assert_eq!(s.hh_p(0), (p0 + 4.0 * HH_QUEN).min(95.0));
        s.hh_try_r(0, "tuong", 0.0); assert!(!s.fish[0].hh.is_empty() && s.fish[0].hhx == 0); for e in 0..5 { assert_eq!(khac_ai(tri(e)), e); }
    }
    fn kp(lk: usize, m: u8, nhanh: bool) -> Kp { Kp { id: "a".into(), m, f: Fish::new("koi"), hh: String::new(), lk, w: cac_dot(lk, m, nhanh), i: 0, ph: 1, t: 0.0, ok: false, from: Vec2::ZERO, fl: 0.0, a: 0.0, shake: 0.0, bolts: vec![], v: vec![], big: String::new(), sub: String::new(), sub2: String::new(), msg: String::new(), hit: false, nhanh, p0: 80.0, rol: 50.0, tu: 1.0, s: vec![], mt: vec![], da: false, dem: 0.0, gio: 1.0, can: (0.0, 0.0), chon: [0, 1, 2], bong: [0, 1, 2], doi: vec![], hoi: 99, goc: 0.0, lc: -9.0, chu: (String::new(), 0.0, WHITE), mon: 0.0, lech: Vec2::ZERO, tran: false, vk: None, xt: (0, false), bo: false } }
    /// chạy hết các đợt với một người chơi; trả về điểm góp sức và số giây
    fn choi(k: &mut Kp, tay: &mut dyn FnMut(&Kp, &San) -> (Option<Vec2>, bool)) -> (f32, f32) {
        let o = San { c: vec2(210.0, 330.0), l: 42.0, o: Rect::new(0.0, 52.0, 420.0, 640.0) }; let mut giay = 0.0; k.vao(&o);
        while k.i < k.w.len() { let dt = 1.0 / 60.0; k.t += dt; giay += dt; assert!(giay < 60.0, "kiếp {} đợt {} không kết thúc", k.lk, k.i); let (p, g) = tay(k, &o); if let Some(p) = p { k.cham(&o, p); } match k.buoc_dot(dt, g) { 1 => { let s = k.diem(); assert!((0.0..=1.0).contains(&s)); k.s.push(s); } 2 => { k.t = 0.0; k.i += 1; k.vao(&o); } _ => {} } }
        assert_eq!(k.s.len(), k.w.len()); (k.tong(), giay)
    }
    #[test]
    fn moi_dot_choi_duoc() {
        for lk in 0..15 { for nhanh in [false, true] {
            // chơi giỏi thì được gần trọn điểm, đứng nhìn thì không được gì mà cảnh vẫn chạy hết
            let mut tb = 0.0; let mut lau = 0.0f32; for _ in 0..12 { let mut k = kp(lk, 0, nhanh); let (s, g) = choi(&mut k, &mut |k, o| k.gioi(o)); tb += s / 12.0; lau = lau.max(g); } assert!(tb >= 0.90, "{} {}: chơi giỏi chỉ được {:.2}", LK[lk].n, nhanh, tb);
            let mut k = kp(lk, 0, nhanh); let (s, g) = choi(&mut k, &mut |_, _| (None, false)); assert_eq!(s, 0.0, "{}", LK[lk].n); lau = lau.max(g); assert!(lau < if lk >= THUONG_ { 20.0 } else if nhanh { 8.0 } else { 16.0 }, "{} {}: {:.1} giây", LK[lk].n, nhanh, lau);
            // chạm bừa khắp nơi thì thua xa chơi có nhìn
            let mut bua = 0.0; for _ in 0..20 { let mut k = kp(lk, 0, nhanh); let mut n = 0; bua += choi(&mut k, &mut |_, o| { n += 1; (if n % 12 == 0 { Some(vec2(o.o.x + rf(0.0, o.o.w), o.o.y + rf(0.0, o.o.h))) } else { None }, false) }).0 / 20.0; } if !matches!(LK[lk].tro[0], Tro::Dap) { assert!(bua < 0.70, "{} {}: chạm bừa được tới {:.2}", LK[lk].n, nhanh, bua); }
        } }
        let mut k = kp(7, 1, false); assert_eq!(k.w.iter().map(|d| d.el).collect::<Vec<_>>(), vec![0, 1, 2, 3, 4]); assert!(choi(&mut k, &mut |k, o| k.gioi(o)).0 > 0.95); assert!(kp(0, 2, false).w.is_empty()); for e in 0..5 { assert!(khac_ko(LE_KEYS[tri(e)], LE_KEYS[e])); }
    }
    #[test]
    fn tim_ca_that() {
        // bóng cá đổi chỗ xong thì ba con đứng ba chỗ khác nhau, không con nào biến mất
        let o = San { c: vec2(210.0, 330.0), l: 42.0, o: Rect::new(0.0, 52.0, 420.0, 640.0) }; for _ in 0..50 { let mut k = kp(6, 0, false); k.vao(&o); for n in 0..90 { let t = n as f32 * 0.04; let p: Vec<Vec2> = (0..3).map(|j| k.bong_o(&o, j, t)).collect(); assert!(p.iter().all(|q| o.o.contains(*q))); if t > k.tim_tu() { assert!(p[0].distance(p[1]) > 90.0 && p[1].distance(p[2]) > 90.0 && p[0].distance(p[2]) > 90.0); } } for j in 0..3 { let a = k.bong_o(&o, j, 0.75 + DOI_T - 0.001); let b = k.bong_o(&o, j, 0.75 + DOI_T + 0.001); assert!(a.distance(b) < 6.0, "bóng nhảy cóc"); } }
    }
}
