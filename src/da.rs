// Lớp áo giao diện: khung, nút, viên, biểu tượng. Khung vẽ bằng shader (hàm `hop` trong fx.rs) nên mép luôn mịn, chuyển màu, có viền và bóng.
// Bảng egui: khung vẽ TRƯỚC egui, egui chỉ vẽ chữ lên trên, biểu tượng và cá vẽ SAU cùng. Hai danh sách chờ nằm ở đây, `eg_frame` lấy ra vẽ.
use crate::bt_bang::O;
use crate::draw::{alpha, mix, Gfx};
use crate::fx::{draw_mesh, pack, vx, BT, HOP};
use crate::ui_eg::{reg, C_DIM, C_INK};
use egui_macroquad::egui as eg;
use macroquad::prelude::*;
use std::cell::RefCell;

/// kiểu khung (khớp với shader)
pub const THE: f32 = 0.0; // thẻ
pub const NUT: f32 = 1.0;
pub const BANG: f32 = 2.0; // bảng lớn viền vàng
pub const VIEN: f32 = 3.0; // viên bo tròn hai đầu
pub const RANH: f32 = 4.0; // rãnh thanh tiến độ
pub const DAY: f32 = 5.0; // phần đầy của thanh tiến độ
pub const VANG: f32 = 6.0; // thẻ viền vàng (đang chọn)
pub const O_DO: f32 = 7.0; // ô vật phẩm, viền theo màu phẩm
pub const GACH: f32 = 8.0; // gạch trang trí dưới tiêu đề
pub const KHUNG: f32 = 9.0; // khung quanh một cảnh vẽ thẳng, xem Gfx::khung

pub fn rgb(h: u32) -> Color { Color::from_hex(h) }
/// hai màu trên dưới của từng loại nút
#[derive(Clone, Copy, PartialEq)] pub enum K { Vang, Xanh, Do, Toi, Tat }
impl K {
    fn mau(self) -> (Color, Color) { match self { K::Vang => (rgb(0xf3cb6b), rgb(0xb27a28)), K::Xanh => (rgb(0x34797c), rgb(0x1b484c)), K::Do => (rgb(0xcf5a4c), rgb(0x7e2723)), K::Toi => (rgb(0x20393f), rgb(0x15282d)), K::Tat => (rgb(0x2a383b), rgb(0x1e2a2d)) } }
    fn chu(self) -> Color { match self { K::Vang => rgb(0x35200a), K::Tat => rgb(0x86979a), _ => rgb(0xeef4ee) } }
}
pub fn o_bt(t: &str) -> Option<u8> { O.binary_search_by(|p| p.0.cmp(t)).ok().map(|i| O[i].1) }

impl Gfx {
    /// khung giao diện; st: kiểu, c trên, c2 dưới
    /// khung bo góc phủ lên một cảnh vẽ thẳng trong bảng; bốn góc tô đúng màu nền bảng ở chỗ đó
    pub fn khung(&self, x: f32, y: f32, w: f32, h: f32) {
        if self.fx.is_none() { self.rline(x, y, w, h, 1.5, rgb(0xc9a050)); return; }
        let m = |yy: f32| { let v = ((yy - 50.0) / (self.lh - 64.0)).clamp(0.0, 1.0); let c = mix(rgb(0x173840), rgb(0x0a181c), v); let u = (v * 2.0 - 1.0) * 3.0; let u = if v < 0.5 { (v * 3.0).powi(2) } else { u * u }; let q = (-(0.80 + u) * 1.6).exp(); Color::new(c.r + 0.05 * q, c.g + 0.10 * q, c.b + 0.11 * q, 1.0) }; self.hop(x, y, w, h, KHUNG, m(y), m(y + h));
    }
    pub fn hop(&self, x: f32, y: f32, w: f32, h: f32, st: f32, c: Color, c2: Color) {
        if self.fx.is_none() { if st == GACH { self.rect(x, y + h / 2.0, w, 1.0, alpha(c, 0.4)); } else { self.rrect(x, y, w, h, if st == VIEN || st == RANH || st == DAY { h / 2.0 } else { 10.0 }, mix(c, c2, 0.5)); if st == BANG || st == VANG || st == O_DO { self.rline(x, y, w, h, 1.5, if st == O_DO { c } else { rgb(0xc9a050) }); } } return; }
        let s = self.s; let (hw, hh) = (w / 2.0 * s, h / 2.0 * s); let (cx, cy) = ((x + w / 2.0) * s, (y + h / 2.0) * s); let m = if st == RANH || st == DAY { 1.0 } else if st == KHUNG { 0.5 } else { 7.0 } * s; let (ex, ey) = (hw + m, hh + m); let n = vec4(HOP + 32.0 * st, pack(c2), hw, hh);
        draw_mesh(&Mesh { vertices: [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|&(a, b): &(f32, f32)| vx(vec2(cx + a * ex, cy + b * ey), a * ex, b * ey, c, n)).collect(), indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }
    /// biểu tượng, (x, y) là tâm, cỡ z; a: độ đậm; xam: 1 thì thành xám (đang khóa)
    pub fn bt(&self, ten: &str, x: f32, y: f32, z: f32, a: f32, xam: f32) {
        if let Some(k) = tranh_vk(ten) { return self.chieu_bt(k, x, y, z, if xam > 0.0 { Color::new(0.42, 0.50, 0.54, a) } else { Color::new(1.0, 1.0, 1.0, a) }); }
        let Some(i) = o_bt(ten) else { return }; if self.fx.is_none() { return; }
        let (u, v) = ((i % 16) as f32 / 16.0, (i / 16) as f32 / 16.0); let e = 1.0 / 16.0; let s = self.s; let r = z / 2.0; let c = Color::new(1.0, 1.0, 1.0, a); let n = vec4(BT, 0.0, xam, 0.0);
        draw_mesh(&Mesh { vertices: vec![vx(vec2(x - r, y - r) * s, u, v, c, n), vx(vec2(x + r, y - r) * s, u + e, v, c, n), vx(vec2(x + r, y + r) * s, u + e, v + e, c, n), vx(vec2(x - r, y + r) * s, u, v + e, c, n)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }
    /// biểu tượng xoay một góc (và lật ngang nếu lat = -1)
    pub fn bt_xoay(&self, ten: &str, x: f32, y: f32, z: f32, a: f32, g: f32, lat: f32) {
        if let Some(k) = tranh_vk(ten) { return self.chieu(k, crate::hinh::Dat { g, lat, ..crate::hinh::Dat::moi(vec2(x, y), z, Color::new(1.0, 1.0, 1.0, a), WHITE) }); }
        let Some(i) = o_bt(ten) else { return }; if self.fx.is_none() { return; }
        let (u, v) = ((i % 16) as f32 / 16.0, (i / 16) as f32 / 16.0); let e = 1.0 / 16.0; let s = self.s; let r = z / 2.0; let (cs, sn) = (g.cos(), g.sin()); let c = Color::new(1.0, 1.0, 1.0, a); let n = vec4(BT, 0.0, 0.0, 0.0); let p = |a: f32, b: f32| vec2(x + (a * lat * cs - b * sn) * r, y + (a * lat * sn + b * cs) * r) * s;
        draw_mesh(&Mesh { vertices: vec![vx(p(-1.0, -1.0), u, v, c, n), vx(p(1.0, -1.0), u + e, v, c, n), vx(p(1.0, 1.0), u + e, v + e, c, n), vx(p(-1.0, 1.0), u, v + e, c, n)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }
    /// thanh tiến độ
    pub fn thanh(&self, x: f32, y: f32, w: f32, h: f32, q: f32, c: Color) { self.hop(x, y, w, h, RANH, rgb(0x0a1518), rgb(0x14262b)); let f = (w - 2.0) * q.clamp(0.0, 1.0); if f > h * 0.5 { self.hop(x + 1.0, y + 1.0, f, h - 2.0, DAY, mix(c, WHITE, 0.18), mix(c, BLACK, 0.18)); } else if q > 0.0 { self.hop(x + 1.0, y + 1.0, h - 2.0, h - 2.0, DAY, mix(c, WHITE, 0.18), mix(c, BLACK, 0.18)); } }
    /// nút vẽ kiểu cũ (ngoài egui)
    pub fn nut_ve(&self, x: f32, y: f32, w: f32, h: f32, nhan: &str, k: K, nhan_giu: bool) {
        let d = if nhan_giu { 1.0 } else { 0.0 }; let (a, b) = k.mau(); let (a, b) = if nhan_giu { (mix(a, BLACK, 0.18), mix(b, BLACK, 0.10)) } else { (a, b) }; self.hop(x, y + d, w, h, NUT, a, b);
        let m = tach(nhan); let mut z = if h < 36.0 { 13.0 } else { 15.0 }; let rong = |z: f32, l: &[M]| l.iter().map(|q| match q { M::Bt(_) => z * 1.32 + 3.0, M::Chu(t) => self.tw(t, z) + 5.0 }).sum::<f32>() - 5.0;
        let co = m.iter().any(|l| l.iter().any(|q| matches!(q, M::Bt(_)))); while m.iter().any(|l| rong(z, l) > w - 12.0) && z > if co { 10.0 } else { 12.5 } { z -= 0.5; }
        let c = k.chu(); let mut dong: Vec<Vec<M>> = m; if !co && dong.iter().any(|l| rong(z, l) > w - 10.0) { dong = self.wrap(nhan, z, w - 10.0).into_iter().map(|t| vec![M::Chu(t)]).collect(); }
        let lh = z * 1.26; let y0 = y + d + (h - lh * dong.len() as f32) / 2.0;
        for (i, l) in dong.iter().enumerate() { let mut px = x + (w - rong(z, l)) / 2.0; let cy = y0 + lh * (i as f32 + 0.5); for q in l { match q { M::Bt(t) => { self.bt(t, px + z * 0.66, cy, z * 1.42, if k == K::Tat { 0.5 } else { 1.0 }, 0.0); px += z * 1.32 + 3.0; } M::Chu(t) => { self.text(t, px, cy + z * 0.36, z, c); px += self.tw(t, z) + 5.0; } } } }
    }
}

/// nhãn nút tách thành chữ và biểu tượng tiền: "1.500" là hạ thạch, "5 ngọc" là ngọc, "800 + 3 ngọc" là cả hai
#[derive(Clone, Debug, PartialEq)] pub enum M { Bt(String), Chu(String) }
pub fn tach(nhan: &str) -> Vec<Vec<M>> { nhan.split('\n').map(tach1).collect() }
fn la_so(s: &str) -> bool { let c = s.chars().next(); c.map_or(false, |c| c.is_ascii_digit()) && s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') }
fn tach1(l: &str) -> Vec<M> {
    let b = |t: &str| M::Bt(t.into()); let c = |t: &str| M::Chu(t.trim_end_matches(',').trim().into());
    if la_so(l) { return vec![b("xu0"), c(l)]; }
    for (duoi, bt) in [(" ngọc", "ngoc"), (" hạ thạch", "xu0"), (" trung thạch", "xu1"), (" thượng thạch", "xu2"), (" tiên thạch", "xu3"), (" bản nguyên", "bn"), (" tiên duyên", "td"), (" điểm", "evp"), (" Thiên Ti", "ti")] {
        let Some(a) = l.strip_suffix(duoi) else { continue };
        if la_so(a) { return vec![b(bt), c(a)]; }
        if let Some((x, n)) = a.rsplit_once(' ') { if la_so(n) { let mut v = if let Some(p) = x.strip_suffix(" +") { tach1(p) } else { vec![c(x)] }; v.push(b(bt)); v.push(c(n)); return v; } }
    }
    vec![M::Chu(l.into())]
}

// ---------- danh sách chờ của bảng egui ----------
pub struct Khoi { pub cat: eg::Rect, pub r: eg::Rect, pub st: f32, pub c: Color, pub c2: Color }
pub enum Tren { Bt { bt: String, x: f32, y: f32, z: f32, a: f32, xam: f32 }, Chu { t: String, x: f32, y: f32, z: f32, c: Color, canh: f32 }, Hop { r: eg::Rect, st: f32, c: Color, c2: Color }, Ch { t: String, x: f32, y: f32, z: f32, c: Color }, /* món trang bị đang cử động; vien: lượt vẽ ánh sáng chạy quanh mép ô */ Do { t: String, r: eg::Rect, i: usize, rk: usize, p: u32, vien: bool } }
thread_local! { static DUOI: RefCell<Vec<Khoi>> = RefCell::new(vec![]); static TREN: RefCell<Vec<(eg::Rect, Tren)>> = RefCell::new(vec![]); static CUOI: RefCell<Vec<(eg::Rect, Tren)>> = RefCell::new(vec![]); }
pub fn xoa() { DUOI.with(|v| v.borrow_mut().clear()); TREN.with(|v| v.borrow_mut().clear()); CUOI.with(|v| v.borrow_mut().clear()); }
pub fn lay_duoi() -> Vec<Khoi> { DUOI.with(|v| std::mem::take(&mut *v.borrow_mut())) }
/// vẽ sau egui, trước cá
pub fn lay_tren() -> Vec<(eg::Rect, Tren)> { TREN.with(|v| std::mem::take(&mut *v.borrow_mut())) }
/// vẽ sau cùng, đè lên cả cá (dấu khóa, số lượng, chấm đỏ)
pub fn lay_cuoi() -> Vec<(eg::Rect, Tren)> { CUOI.with(|v| std::mem::take(&mut *v.borrow_mut())) }
/// giữ chỗ trước cho khung bao quanh nội dung (nội dung vẽ xong mới biết cỡ, nhưng khung phải nằm dưới)
pub fn giu() -> usize { DUOI.with(|v| { let mut v = v.borrow_mut(); v.push(Khoi { cat: eg::Rect::NOTHING, r: eg::Rect::NOTHING, st: -1.0, c: WHITE, c2: WHITE }); v.len() - 1 }) }
pub fn dat(i: usize, cat: eg::Rect, r: eg::Rect, st: f32, c: Color, c2: Color) { DUOI.with(|v| { if let Some(k) = v.borrow_mut().get_mut(i) { *k = Khoi { cat, r, st, c, c2 }; } }); }
pub fn khoi(cat: eg::Rect, r: eg::Rect, st: f32, c: Color, c2: Color) { if cat.intersects(r) { DUOI.with(|v| v.borrow_mut().push(Khoi { cat, r, st, c, c2 })); } }
fn o_vuong(x: f32, y: f32, z: f32) -> eg::Rect { eg::Rect::from_center_size(eg::pos2(x, y), eg::vec2(z, z)) }
/// biểu tượng nằm ở bộ tranh chiêu: vật hộ kiếp (vk3_4: loại 3 phẩm 4, bỏ phần phẩm đi), pháp bảo (eq03: phi kiếm phẩm 3), Thiên Ti, thiên y
fn tranh_vk(bt: &str) -> Option<&str> { if bt.starts_with("vk") { bt.split('_').next() } else if matches!(bt, "f_rung" | "ti" | "ao" | "dtr" | "xtr" | "tto") || bt.len() == 4 && bt.starts_with("eq") || bt.len() == 3 && bt.starts_with("dq") { Some(bt) } else { None } }
#[cfg(test)]
fn co_bt(k: &str) -> bool { tranh_vk(k).map_or_else(|| o_bt(k).is_some(), |v| crate::hinh::o(v).is_some()) }
pub fn hinh(cat: eg::Rect, bt: &str, x: f32, y: f32, z: f32, a: f32, xam: f32) { if let Some(k) = tranh_vk(bt) { return hinh_ch(cat, k, x, y, z, if xam > 0.0 { Color::new(0.42, 0.50, 0.54, a) } else { Color::new(1.0, 1.0, 1.0, a) }, false); } if !bt.is_empty() && cat.intersects(o_vuong(x, y, z)) { TREN.with(|v| v.borrow_mut().push((cat, Tren::Bt { bt: bt.into(), x, y, z, a, xam }))); } }
/// biểu tượng đè lên trên cùng (khóa, dấu xong, chấm than)
pub fn de(cat: eg::Rect, bt: &str, x: f32, y: f32, z: f32) { if let Some(k) = tranh_vk(bt) { return hinh_ch(cat, k, x, y, z, WHITE, true); } if cat.intersects(o_vuong(x, y, z)) { CUOI.with(|v| v.borrow_mut().push((cat, Tren::Bt { bt: bt.into(), x, y, z, a: 1.0, xam: 0.0 }))); } }
/// viên chữ nhỏ đè lên trên cùng; canh: 0 trái, 0.5 giữa, 1 phải
pub fn de_chu(cat: eg::Rect, t: &str, x: f32, cy: f32, z: f32, c: Color, canh: f32, nen: Option<Color>) {
    if t.is_empty() || !cat.intersects(o_vuong(x, cy, z * 3.0)) { return; } let w = t.chars().count() as f32 * z * 0.60 + z * 0.8;
    CUOI.with(|v| { let mut v = v.borrow_mut(); if let Some(n) = nen { let r = eg::Rect::from_min_size(eg::pos2(x - w * canh, cy - z * 0.72), eg::vec2(w, z * 1.44)); v.push((cat, Tren::Hop { r, st: VIEN, c: mix(n, WHITE, 0.10), c2: mix(n, BLACK, 0.16) })); v.push((cat, Tren::Chu { t: t.into(), x: r.center().x, y: cy, z, c, canh: 0.5 })); } else { v.push((cat, Tren::Chu { t: t.into(), x, y: cy, z, c, canh })); } });
}
impl Gfx {
    pub fn ve_tren(&self, h: &Tren) { match h { Tren::Bt { bt, x, y, z, a, xam } => self.bt(bt, *x, *y, *z, *a, *xam), Tren::Chu { t, x, y, z, c, canh } => { let w = self.tw(t, *z); let x0 = x - w * canh; self.text(t, x0 + 0.8, y + z * 0.36 + 0.8, *z, Color::new(0.0, 0.0, 0.0, 0.55 * c.a)); self.text(t, x0, y + z * 0.36, *z, *c); } Tren::Hop { r, st, c, c2 } => self.hop(r.min.x, r.min.y, r.width(), r.height(), *st, *c, *c2), Tren::Ch { t, x, y, z, c } => self.chieu_bt(t, *x, *y, *z, *c), Tren::Do { t, r, i, rk, p, vien } => self.o_do_ve(t, Rect::new(r.min.x, r.min.y, r.width(), r.height()), *i, *rk, *p, *vien) } }
}
/// khung đè lên trên cùng
pub fn de_hop(cat: eg::Rect, r: eg::Rect, st: f32, c: Color, c2: Color) { if cat.intersects(r) { CUOI.with(|v| v.borrow_mut().push((cat, Tren::Hop { r, st, c, c2 }))); } }
/// tranh chiêu thức vừa một ô vuông cạnh z; de: đè lên trên cùng
pub fn hinh_ch(cat: eg::Rect, t: &str, x: f32, y: f32, z: f32, c: Color, de: bool) { if t.is_empty() || !cat.intersects(o_vuong(x, y, z)) { return; } let h = (cat, Tren::Ch { t: t.into(), x, y, z, c }); if de { CUOI.with(|v| v.borrow_mut().push(h)); } else { TREN.with(|v| v.borrow_mut().push(h)); } }
/// ô tuyệt kỹ: nền theo hành, tranh của chiêu ở giữa, biểu tượng hành ở góc
pub fn o_chieu(cat: eg::Rect, r: eg::Rect, k: &str, sang: bool) {
    let Some(s) = crate::chieu::sk(k) else { return }; let c = crate::vfx::el_c(crate::vfx::el_i(s.el)).0; let (a, b) = if sang { (mix(c, BLACK, 0.52), mix(c, BLACK, 0.84)) } else { (rgb(0x2a383b), rgb(0x131c1f)) }; khoi(cat, r, O_DO, a, b); let (t, m) = crate::chieu::hinh_bt(s); let z = r.width().min(r.height());
    hinh_ch(cat, t, r.center().x, r.center().y, z * 0.88, if sang { m } else { Color::new(m.r * 0.45, m.g * 0.45, m.b * 0.45, 0.8) }, false); de(cat, &format!("le_{}", s.el), r.max.x - z * 0.14, r.max.y - z * 0.14, z * 0.36);
}
/// chừa một ô vuông rồi vẽ biểu tượng vào
pub fn bt(ui: &mut eg::Ui, ten: &str, z: f32) -> eg::Response { let (r, q) = ui.allocate_exact_size(eg::vec2(z, z), eg::Sense::hover()); hinh(ui.clip_rect(), ten, r.center().x, r.center().y, z * 1.12, 1.0, 0.0); q }
/// ô vật phẩm viền màu, biểu tượng bên trong, số lượng ở góc
pub fn o_tai(cat: eg::Rect, r: eg::Rect, ten: &str, c: Color, sl: &str, sang: bool) {
    if let (true, Some(d)) = (sang, ten.strip_prefix("eq").map(|q| q.as_bytes()).filter(|q| q.len() == 2)) { return o_song(cat, r, ten, (d[0] - b'0') as usize, (d[1] - b'0') as usize, 0, c, sl); } khoi(cat, r, O_DO, if sang { c } else { mix(c, rgb(0x2a383b), 0.7) }, c); let z = r.width().min(r.height()); hinh(cat, ten, r.center().x, r.center().y, z * 0.88, if sang { 1.0 } else { 0.55 }, if sang { 0.0 } else { 1.0 }); if !sl.is_empty() { de_chu(cat, sl, r.max.x - 1.0, r.max.y - 5.0, 11.0, WHITE, 1.0, Some(rgb(0x14262b))); } }
/// ô trang bị có hiệu ứng riêng theo loại i (6 công pháp, 7 trang phục), phẩm rk và cấp cường hóa p
pub fn o_song(cat: eg::Rect, r: eg::Rect, ten: &str, i: usize, rk: usize, p: u32, c: Color, sl: &str) {
    if r.width() < 40.0 { let z = r.width().min(r.height()); khoi(cat, r, O_DO, c, c); hinh(cat, ten, r.center().x, r.center().y, z * 0.88, 1.0, 0.0); } else { let g = r.shrink2(r.size() * (1.0 - crate::mac::long_o(i, rk)) * 0.5); let long = g.shrink(2.0); khoi(cat, g, O_DO, c, mix(c, crate::mac::mau_do(rk.min(6)), 0.5)); if cat.intersects(r) { TREN.with(|v| { let mut v = v.borrow_mut(); for (k, vien) in [(cat.intersect(long), false), (cat, true)] { v.push((k, Tren::Do { t: ten.into(), r, i, rk, p, vien })); } }); } }
    if !sl.is_empty() { de_chu(cat, sl, r.max.x - 1.0, r.max.y - 5.0, 11.0, WHITE, 1.0, Some(rgb(0x14262b))); }
}
/// lưới ô cùng cỡ: các cột luôn thẳng hàng, không bao giờ tràn mép
pub fn luoi(ui: &mut eg::Ui, cot: usize, n: usize, cao: f32, mut f: impl FnMut(&mut eg::Ui, usize, eg::Rect)) {
    let kh = 7.0; let tong = ui.available_width(); let w = (tong - kh * (cot as f32 - 1.0)) / cot as f32; let mut i = 0;
    while i < n { let (h, _) = ui.allocate_exact_size(eg::vec2(tong, cao), eg::Sense::hover()); for c in 0..cot { if i < n { f(ui, i, eg::Rect::from_min_size(eg::pos2(h.min.x + c as f32 * (w + kh), h.min.y), eg::vec2(w, cao))); i += 1; } } }
}
/// một dòng chữ quanh trục ngang cy: tự thu nhỏ, vẫn dài thì cắt bằng dấu ba chấm; trả về bề rộng
pub fn vua(ui: &eg::Ui, x: f32, cy: f32, t: &str, z: f32, c: eg::Color32, w: f32, canh: f32) -> f32 {
    let p = ui.painter(); let mut z = z; let l = |z: f32| p.layout_no_wrap(t.into(), eg::FontId::proportional(z), c); let mut g = l(z); let be = if z <= 11.0 { 9.5 } else { 11.0 }; while g.size().x > w && z > be { z -= 0.5; g = l(z); }
    if g.size().x > w { let mut j = eg::text::LayoutJob::simple_singleline(t.into(), eg::FontId::proportional(z), c); j.wrap = eg::text::TextWrapping { max_width: w, max_rows: 1, break_anywhere: true, overflow_character: Some('…') }; g = p.layout_job(j); }
    let gw = g.size().x; p.galley(eg::pos2(x - gw * canh, cy - g.size().y / 2.0), g, c); gw
}
/// viên màu nhỏ có chữ (phẩm, hệ, trạng thái), mép trái tại x; trả về bề rộng
pub fn vien_tai(ui: &eg::Ui, x: f32, cy: f32, t: &str, c: Color) -> f32 {
    let toi = c.r * 0.3 + c.g * 0.59 + c.b * 0.11 < 0.52; let m = if toi { eg::Color32::WHITE } else { e32(rgb(0x1c1420)) }; let g = ui.painter().layout_no_wrap(t.into(), eg::FontId::proportional(11.0), m); let w = g.size().x + 14.0;
    khoi(ui.clip_rect(), eg::Rect::from_min_size(eg::pos2(x, cy - 9.0), eg::vec2(w, 18.0)), VIEN, mix(c, WHITE, 0.14), mix(c, BLACK, 0.14)); let h = g.size().y; ui.painter().galley(eg::pos2(x + 7.0, cy - h / 2.0), g, m); w
}
/// như vien_tai nhưng mép phải tại x
pub fn vien_phai(ui: &eg::Ui, x: f32, cy: f32, t: &str, c: Color) -> f32 { let w = ui.painter().layout_no_wrap(t.into(), eg::FontId::proportional(11.0), eg::Color32::WHITE).size().x + 14.0; vien_tai(ui, x - w, cy, t, c); w }
pub fn vien(ui: &mut eg::Ui, t: &str, c: Color) { let w = ui.painter().layout_no_wrap(t.into(), eg::FontId::proportional(11.0), eg::Color32::WHITE).size().x + 14.0; let (r, _) = ui.allocate_exact_size(eg::vec2(w, 18.0), eg::Sense::hover()); vien_tai(ui, r.min.x, r.center().y, t, c); }
/// hàng ngang cao đúng h (egui mặc định cao bằng nút, làm dòng chữ nhỏ bị hở)
pub fn hang<R>(ui: &mut eg::Ui, h: f32, xuong: bool, f: impl FnOnce(&mut eg::Ui) -> R) -> R { let cu = ui.spacing().interact_size.y; ui.spacing_mut().interact_size.y = h; let r = if xuong { ui.horizontal_wrapped(f).inner } else { ui.horizontal(f).inner }; ui.spacing_mut().interact_size.y = cu; r }
/// ví tiền: mỗi loại một viên
pub fn vi_tien(ui: &mut eg::Ui, l: &[(&str, String)]) {
    hang(ui, 26.0, true, |ui| { ui.spacing_mut().item_spacing = eg::vec2(6.0, 5.0); for (b, t) in l {
        let g = ui.painter().layout_no_wrap(t.clone(), eg::FontId::proportional(13.5), C_INK); let (r, _) = ui.allocate_exact_size(eg::vec2(g.size().x + 38.0, 26.0), eg::Sense::hover()); let cat = ui.clip_rect();
        khoi(cat, r, VIEN, rgb(0x0d1e22), rgb(0x17333a)); hinh(cat, b, r.min.x + 15.0, r.center().y, 25.0, 1.0, 0.0); let h = g.size().y; ui.painter().galley(eg::pos2(r.min.x + 29.0, r.center().y - h / 2.0), g, C_INK);
    } });
}
/// dãy biểu tượng nhỏ kèm chữ trên một dòng (xuống dòng khi hết chỗ)
pub fn dong(ui: &mut eg::Ui, l: &[(&str, String)], z: f32, c: eg::Color32) {
    hang(ui, z * 1.4, true, |ui| { ui.spacing_mut().item_spacing = eg::vec2(9.0, 2.0); for (b, t) in l {
        let g = ui.painter().layout_no_wrap(t.clone(), eg::FontId::proportional(z), c); let iw = if b.is_empty() { 0.0 } else { z * 1.42 + 2.0 }; let (r, _) = ui.allocate_exact_size(eg::vec2(g.size().x + iw, z * 1.4), eg::Sense::hover());
        if iw > 0.0 { hinh(ui.clip_rect(), b, r.min.x + z * 0.7, r.center().y, z * 1.5, 1.0, 0.0); } let h = g.size().y; ui.painter().galley(eg::pos2(r.min.x + iw, r.center().y - h / 2.0), g, c);
    } });
}
/// hàng chấm bậc: n sáng trên tổng
pub fn cham(ui: &mut eg::Ui, n: usize, tong: usize, c: Color) {
    let k = if tong > 6 { 3.0 } else { 4.0 }; let w = ((ui.available_width() - 4.0) / tong.max(1) as f32 - k).clamp(6.0, 16.0); // nhiều nấc thì thu nhỏ lại cho vừa một hàng
    hang(ui, 8.0, false, |ui| { ui.spacing_mut().item_spacing.x = k; for i in 0..tong { let (r, _) = ui.allocate_exact_size(eg::vec2(w, 8.0), eg::Sense::hover()); let cat = ui.clip_rect(); if i < n { khoi(cat, r, DAY, mix(c, WHITE, 0.2), mix(c, BLACK, 0.18)); } else { khoi(cat, r, RANH, rgb(0x0a1518), rgb(0x14262b)); } } });
}
/// thẻ một dòng: ô hình bên trái (trả về để vẽ hình vào), nội dung ở giữa, các nút xếp dọc bên phải.
/// Mọi phần canh giữa theo chiều cao; chiều cao nội dung lấy từ khung hình trước.
pub struct The { pub anh: eg::Rect, pub nut: Option<usize>, pub cham: eg::Response }
pub fn the_hinh(ui: &mut eg::Ui, wa: f32, ha: f32, st: f32, nen: Option<(Color, Color)>, nut: &[(&str, bool, K)], bam: bool, f: impl FnOnce(&mut eg::Ui)) -> The {
    let id = ui.next_auto_id().with("cao"); let cu = ui.ctx().data(|d| d.get_temp::<f32>(id)).unwrap_or(ha.max(34.0)); let i = giu(); let w = ui.available_width(); let m = 9.0; let bw = if nut.is_empty() { 0.0 } else { (w * 0.31).clamp(86.0, 124.0) }; let o = ui.cursor().min; let bh = if nut.iter().any(|n| n.0.contains('\n')) { 41.0 } else if nut.len() > 1 { 32.0 } else { 36.0 };
    let cx = if wa > 0.0 { wa + 9.0 } else { 0.0 }; let cw = (w - 2.0 * m - cx - if bw > 0.0 { bw + 8.0 } else { 0.0 }).max(40.0); let cao = cu.max(ha).max(nut.len() as f32 * (bh + 5.0) - 5.0); let r = eg::Rect::from_min_size(o, eg::vec2(w, cao + 2.0 * 8.0)); let cat = ui.clip_rect(); let giua = r.center().y;
    let q = ui.interact(r, id.with("cham"), if bam { eg::Sense::click() } else { eg::Sense::hover() }); let an = bam && q.is_pointer_button_down_on();
    let mut c = ui.new_child(eg::UiBuilder::new().max_rect(eg::Rect::from_min_size(eg::pos2(r.min.x + m + cx, giua - cu / 2.0), eg::vec2(cw, 4000.0))).layout(eg::Layout::top_down(eg::Align::Min))); c.spacing_mut().item_spacing.y = 3.0; f(&mut c); let h = c.min_rect().height(); if (h - cu).abs() > 0.5 { ui.ctx().data_mut(|d| d.insert_temp(id, h)); }
    let mut hit = None; let n = nut.len() as f32; for (j, (t, on, k)) in nut.iter().enumerate() { let y = giua - (n * (bh + 5.0) - 5.0) / 2.0 + j as f32 * (bh + 5.0); let b = eg::Rect::from_min_size(eg::pos2(r.max.x - m - bw, y), eg::vec2(bw, bh)); if nut_tai(ui, id.with(j), b, t, *k, *on, None) { hit = Some(j); } }
    let (a, b) = nen.unwrap_or((rgb(0x21424a), rgb(0x152b30))); let (a, b) = if an { (mix(a, WHITE, 0.08), mix(b, WHITE, 0.05)) } else { (a, b) }; if cat.intersects(r) { dat(i, cat, r, st, a, b); } ui.advance_cursor_after_rect(r);
    The { anh: eg::Rect::from_center_size(eg::pos2(r.min.x + m + wa / 2.0, giua), eg::vec2(wa, ha)), nut: hit, cham: q }
}
pub fn e32(c: Color) -> eg::Color32 { crate::ui_eg::c32(c) }

// tên dòng đang vẽ, ghép vào nhãn nút khi ghi nhật ký ("Thuốc cỏ: 15" thay vì "15")
thread_local! { static NGU: RefCell<String> = RefCell::new(String::new()); }
pub fn ngu(t: &str) { NGU.with(|c| { let mut c = c.borrow_mut(); c.clear(); c.push_str(t); }); }
/// nút trong bảng egui; tự ghi nhãn cho bot và nhật ký
pub fn nut(ui: &mut eg::Ui, nhan: &str, k: K, kt: eg::Vec2, on: bool, bieu: Option<&str>) -> bool { let (r, resp) = ui.allocate_exact_size(kt, if on { eg::Sense::click() } else { eg::Sense::hover() }); ve_nut(ui, r, &resp, nhan, k, on, bieu) }
/// nút đặt vào khung có sẵn
pub fn nut_tai(ui: &mut eg::Ui, id: eg::Id, r: eg::Rect, nhan: &str, k: K, on: bool, bieu: Option<&str>) -> bool { let resp = ui.interact(r, id, if on { eg::Sense::click() } else { eg::Sense::hover() }); ve_nut(ui, r, &resp, nhan, k, on, bieu) }
fn ve_nut(ui: &mut eg::Ui, r: eg::Rect, resp: &eg::Response, nhan: &str, k: K, on: bool, bieu: Option<&str>) -> bool {
    NGU.with(|c| { let c = c.borrow(); if c.is_empty() { reg(resp, nhan, on) } else { reg(resp, &format!("{}: {}", c, nhan.replace('\n', " ")), on) } }); let k = if on { k } else { K::Tat }; let giu = on && resp.is_pointer_button_down_on(); let cat = ui.clip_rect();
    if cat.intersects(r) { let z = if r.height() >= 40.0 { 15.0 } else { 13.5 }; let r = if giu { r.translate(eg::vec2(0.0, 1.0)) } else { r }; let (a, b) = k.mau(); let (a, b) = if giu { (mix(a, BLACK, 0.18), mix(b, BLACK, 0.10)) } else { (a, b) }; khoi(cat, r, NUT, a, b); ve_nhan(ui, r, nhan, e32(k.chu()), z, bieu, if on { 1.0 } else { 0.45 }); }
    let c = resp.clicked(); if c { crate::sfx("tap"); } c
}
/// chỉ vẽ mặt nút (phần bấm xử lý ở nơi gọi)
pub fn ve_nut_phang(ui: &eg::Ui, r: eg::Rect, q: &eg::Response, nhan: &str, k: K) { let giu = q.is_pointer_button_down_on(); let r = if giu { r.translate(eg::vec2(0.0, 1.0)) } else { r }; let (a, b) = k.mau(); let (a, b) = if giu { (mix(a, BLACK, 0.18), mix(b, BLACK, 0.10)) } else { (a, b) }; khoi(ui.clip_rect(), r, NUT, a, b); ve_nhan(ui, r, nhan, e32(k.chu()), 13.5, None, if k == K::Tat { 0.45 } else { 1.0 }); }
/// nút chỉ có biểu tượng; nhan dùng cho nhật ký và bot
pub fn nut_bt(ui: &mut eg::Ui, bieu: &str, nhan: &str, k: K, kt: eg::Vec2) -> bool {
    let (r, resp) = ui.allocate_exact_size(kt, eg::Sense::click()); reg(&resp, nhan, true); let giu = resp.is_pointer_button_down_on(); let cat = ui.clip_rect(); let r = if giu { r.translate(eg::vec2(0.0, 1.0)) } else { r }; let (a, b) = k.mau(); let (a, b) = if giu { (mix(a, BLACK, 0.18), mix(b, BLACK, 0.10)) } else { (a, b) };
    khoi(cat, r, NUT, a, b); hinh(cat, bieu, r.center().x, r.center().y, kt.y * 0.72, 1.0, 0.0); let c = resp.clicked(); if c { crate::sfx("tap"); } c
}
/// chữ (và biểu tượng) nằm giữa khung r, tự thu nhỏ hoặc xuống dòng cho vừa
pub fn ve_nhan(ui: &eg::Ui, r: eg::Rect, nhan: &str, c: eg::Color32, z0: f32, bieu: Option<&str>, dam: f32) {
    let p = ui.painter(); let cat = ui.clip_rect(); let iw = bieu.map_or(0.0, |_| (r.height() * 0.62).min(26.0) + 5.0); let w = r.width() - 12.0 - iw; let m = tach(nhan); let co = m.iter().any(|l| l.iter().any(|q| matches!(q, M::Bt(_)))); let mut z = z0;
    let bay = |z: f32| -> (Vec<Vec<(Option<String>, Option<std::sync::Arc<eg::Galley>>)>>, f32) { let l: Vec<Vec<_>> = m.iter().map(|l| l.iter().map(|q| match q { M::Bt(t) => (Some(t.clone()), None), M::Chu(t) => (None, Some(p.layout_no_wrap(t.clone(), eg::FontId::proportional(z), c))) }).collect()).collect(); let w = l.iter().map(|l: &Vec<(Option<String>, Option<std::sync::Arc<eg::Galley>>)>| l.iter().map(|q| q.1.as_ref().map_or(z * 1.32 + 3.0, |g| g.size().x + 5.0)).sum::<f32>() - 5.0).fold(0.0, f32::max); (l, w) };
    let (mut l, mut lw) = bay(z); while lw > w && z > if co { 10.0 } else { 12.0 } { z -= 0.5; let q = bay(z); l = q.0; lw = q.1; }
    if lw > w && !co { // chữ dài: xuống dòng, canh giữa
        let mut j = eg::text::LayoutJob::simple(nhan.into(), eg::FontId::proportional(z), c, w); j.halign = eg::Align::Center; let g = p.layout_job(j); let gx = r.center().x + iw / 2.0; if let Some(b) = bieu { hinh(cat, b, r.min.x + 6.0 + (iw - 5.0) / 2.0, r.center().y, iw - 3.0, dam, 0.0); } p.galley(eg::pos2(gx, r.center().y - g.size().y / 2.0), g, c); return;
    }
    let lh = z * 1.28; let y0 = r.center().y - lh * l.len() as f32 / 2.0; let tong = lw + iw; if let Some(b) = bieu { hinh(cat, b, r.center().x - tong / 2.0 + (iw - 5.0) / 2.0, r.center().y, iw - 3.0, dam, 0.0); }
    for (i, d) in l.iter().enumerate() { let dw = d.iter().map(|q| q.1.as_ref().map_or(z * 1.32 + 3.0, |g| g.size().x + 5.0)).sum::<f32>() - 5.0; let mut x = r.center().x + iw / 2.0 - dw / 2.0; let cy = y0 + lh * (i as f32 + 0.5); for q in d { if let Some(b) = &q.0 { hinh(cat, b, x + z * 0.66, cy, z * 1.42, dam, 0.0); x += z * 1.32 + 3.0; } else if let Some(g) = &q.1 { p.galley(eg::pos2(x, cy - g.size().y / 2.0), g.clone(), c); x += g.size().x + 5.0; } } }
}

/// thay cho egui::Frame: cùng cách gọi nhưng nền vẽ bằng shader
pub struct Khung { c: Color, st: f32, m: eg::Margin }
impl Khung {
    pub fn the() -> Khung { Khung { c: rgb(0x1a343a), st: THE, m: eg::Margin::symmetric(10, 8) } }
    pub fn fill(mut self, c: eg::Color32) -> Khung { let a = c.to_srgba_unmultiplied(); self.c = Color::from_rgba(a[0], a[1], a[2], a[3]); self }
    pub fn kieu(mut self, st: f32) -> Khung { self.st = st; self }
    pub fn inner_margin(mut self, m: impl Into<eg::Margin>) -> Khung { self.m = m.into(); self }
    pub fn show<R>(self, ui: &mut eg::Ui, f: impl FnOnce(&mut eg::Ui) -> R) -> eg::InnerResponse<R> {
        let i = giu(); let r = eg::Frame::NONE.inner_margin(self.m).show(ui, f); let cat = ui.clip_rect(); if cat.intersects(r.response.rect) { dat(i, cat, r.response.rect, self.st, mix(self.c, WHITE, 0.07), mix(self.c, BLACK, 0.20)); } r
    }
}
/// thanh tiến độ trong bảng egui, chữ nhỏ bên trên phần thanh
pub fn thanh(ui: &mut eg::Ui, w: f32, h: f32, q: f32, c: Color, chu: &str) {
    let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let cat = ui.clip_rect(); khoi(cat, r, RANH, rgb(0x0a1518), rgb(0x14262b)); let f = ((w - 2.0) * q.clamp(0.0, 1.0)).max(if q > 0.0 { h - 2.0 } else { 0.0 });
    if f > 0.0 { khoi(cat, eg::Rect::from_min_size(r.min + eg::vec2(1.0, 1.0), eg::vec2(f, h - 2.0)), DAY, mix(c, WHITE, 0.18), mix(c, BLACK, 0.18)); }
    if !chu.is_empty() { let f = eg::FontId::proportional((h * 0.80).clamp(9.5, 12.5)); let p = ui.painter(); for d in [eg::vec2(0.0, 1.0), eg::vec2(0.9, 0.0), eg::vec2(-0.9, 0.0), eg::vec2(0.0, -0.6)] { p.text(r.center() + d, eg::Align2::CENTER_CENTER, chu, f.clone(), eg::Color32::from_black_alpha(150)); } p.text(r.center(), eg::Align2::CENTER_CENTER, chu, f, eg::Color32::WHITE); }
}
/// các thẻ đầu trang; trả về thẻ vừa bấm. Tên quá dài thì thu chữ, không bao giờ tràn mép
pub fn the_dau(ui: &mut eg::Ui, ten: &[(String, Option<String>)], cur: usize, mo: &dyn Fn(usize) -> bool, bao: u32) -> Option<usize> {
    let mut kq = None; let n = ten.len() as f32; let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 34.0), eg::Sense::hover()); let cat = ui.clip_rect(); khoi(cat, r, THE, rgb(0x0c1b1f), rgb(0x102428)); let tw = (w - 6.0) / n;
    for (i, (t, b)) in ten.iter().enumerate() {
        let q = eg::Rect::from_min_size(eg::pos2(r.min.x + 3.0 + tw * i as f32, r.min.y + 3.0), eg::vec2(tw - if i + 1 < ten.len() { 2.0 } else { 0.0 }, 28.0)); let on = mo(i); let resp = ui.interact(q, ui.id().with(("the", i)), if on { eg::Sense::click() } else { eg::Sense::hover() }); reg(&resp, t, on);
        if i == cur { let (a, b) = K::Vang.mau(); khoi(cat, q, NUT, a, b); } else if resp.is_pointer_button_down_on() { khoi(cat, q, THE, rgb(0x24474d), rgb(0x1a343a)); }
        ve_nhan(ui, q, if on { t } else { "" }, if i == cur { e32(rgb(0x35200a)) } else if on { C_INK } else { C_DIM }, 13.0, if on { b.as_deref() } else { Some("u_khoa") }, if on { 1.0 } else { 0.55 }); if bao >> i & 1 == 1 && i != cur { de(cat, "u_canh", q.max.x - 5.0, q.min.y + 5.0, 16.0); } if resp.clicked() { crate::sfx("tap"); kq = Some(i); }
    }
    kq
}
/// thẻ đầu trang kiểu hai dòng: biểu tượng trên, chữ nhỏ dưới (dùng khi có nhiều thẻ)
pub fn the_hai_dong(ui: &mut eg::Ui, ten: &[(&str, &str)], cur: usize, bao: u32) -> Option<usize> {
    let mut kq = None; let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 50.0), eg::Sense::hover()); let cat = ui.clip_rect(); khoi(cat, r, THE, rgb(0x0c1b1f), rgb(0x102428)); let tw = (w - 6.0) / ten.len() as f32;
    for (i, (t, b)) in ten.iter().enumerate() {
        let q = eg::Rect::from_min_size(eg::pos2(r.min.x + 3.0 + tw * i as f32, r.min.y + 3.0), eg::vec2(tw - if i + 1 < ten.len() { 2.0 } else { 0.0 }, 44.0)); let resp = ui.interact(q, ui.id().with(("the2", i)), eg::Sense::click()); reg(&resp, t, true); let on = i == cur;
        if on { let (a, b) = K::Vang.mau(); khoi(cat, q, NUT, a, b); } else if resp.is_pointer_button_down_on() { khoi(cat, q, THE, rgb(0x24474d), rgb(0x1a343a)); }
        hinh(cat, b, q.center().x, q.min.y + 15.0, 25.0, if on { 1.0 } else { 0.85 }, 0.0); vua(ui, q.center().x, q.max.y - 9.5, t, 11.0, if on { e32(rgb(0x35200a)) } else { C_INK }, tw + 1.0, 0.5); if bao >> i & 1 == 1 && !on { de(cat, "u_canh", q.max.x - 11.0, q.min.y + 9.0, 15.0); } if resp.clicked() { crate::sfx("tap"); kq = Some(i); }
    }
    kq
}
/// dòng tiêu đề nhỏ trong trang
pub fn muc(ui: &mut eg::Ui, t: &str) { ui.add_space(5.0); ui.horizontal(|ui| { let (r, _) = ui.allocate_exact_size(eg::vec2(4.0, 17.0), eg::Sense::hover()); khoi(ui.clip_rect(), r, DAY, rgb(0xf3cb6b), rgb(0xb27a28)); ui.label(eg::RichText::new(t).color(crate::ui_eg::C_GOLD).size(16.5).family(eg::FontFamily::Name("serif".into()))); }); }

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn tach_gia() {
        let b = |t: &str| M::Bt(t.into()); let c = |t: &str| M::Chu(t.into());
        assert_eq!(tach("1.500"), vec![vec![b("xu0"), c("1.500")]]); assert_eq!(tach("25 ngọc"), vec![vec![b("ngoc"), c("25")]]); assert_eq!(tach("18.200 + 12 ngọc"), vec![vec![b("xu0"), c("18.200"), b("ngoc"), c("12")]]);
        assert_eq!(tach("Rút thường, 30 ngọc"), vec![vec![c("Rút thường"), b("ngoc"), c("30")]]); assert_eq!(tach("Đóng"), vec![vec![c("Đóng")]]); assert_eq!(tach("+3 cấp\n9.000"), vec![vec![c("+3 cấp")], vec![b("xu0"), c("9.000")]]);
        assert_eq!(tach("Tiễn xuống núi, nhận 2.210 hạ thạch"), vec![vec![c("Tiễn xuống núi, nhận"), b("xu0"), c("2.210")]]); assert_eq!(tach("Lên tầng 14"), vec![vec![c("Lên tầng 14")]]);
    }
    #[test]
    fn bang_bieu_tuong() { for i in 1..O.len() { assert!(O[i - 1].0 < O[i].0, "bảng tên biểu tượng chưa xếp: {}", O[i].0); } for k in ["xu0", "ngoc", "t_map", "u_dong", "f_thap", "eq06", "med0"] { assert!(co_bt(k), "thiếu {}", k); } }
    /// mọi vật phẩm và tính năng đều phải có biểu tượng
    #[test]
    fn du_bieu_tuong() {
        use crate::data::*; let mut l: Vec<String> = vec![];
        for (k, b) in [("FO", "fo"), ("BF", "bf"), ("TRN", "tr"), ("KF", "kf"), ("OF", "of"), ("LE", "le"), ("ACT", "ac")] { for q in t(k).as_object().unwrap().keys() { l.push(format!("{}_{}", b, q)); } }
        for i in 0..7 { for k in ["med", "tu", "pha", "the", "thao", "khoang", "yd", "hon", "eq0", "eq1", "eq2", "eq3", "eq4", "eq5"] { l.push(format!("{}{}", k, i)); } } for k in ["ti", "ao"] { l.push(k.into()); } for i in 1..7 { l.push(format!("dan{}", i)); } for i in 0..6 { l.push(format!("sn{}", i)); }
        for p in crate::more::PT { l.push(format!("pt_{}", p.0)); } for p in crate::more::RS { l.push(format!("rs_{}", p.0)); } for p in crate::hunt::DL { l.push(format!("dl_{}", p.k)); }
        for (_, g) in crate::act_all() { for (n, _) in g { l.push(crate::ui_eg::bt_ten(n).to_string()); } } for c in crate::bando::LAU.iter() { for n in c.it { l.push(crate::ui_eg::bt_ten(n).to_string()); } }
        for a in t("ACH").as_array().unwrap() { l.push(crate::ui_eg::bt_viec(vs(&a[0])).into()); } for a in t("DQ").as_array().unwrap() { l.push(crate::ui_eg::bt_viec(vs(&a[0])).into()); } for (_, b) in crate::ho_so::THE_HS { l.push(b.into()); }
        let thieu: Vec<&String> = l.iter().filter(|k| !co_bt(k)).collect(); assert!(thieu.is_empty(), "thiếu biểu tượng: {:?}", thieu);
    }
}
