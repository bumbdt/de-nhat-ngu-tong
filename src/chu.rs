// Kho chữ của game, thay cho kho chữ của macroquad. Kho chữ cũ có ba tật, đều đo được khi thử:
//  - tính sai mép: một chữ rơi đúng điểm ảnh sát mép là cả kho nới gấp đôi, có lúc lên 8192×8192 (256 MB);
//  - gặp chữ mới là chép lại toàn bộ kho lên card đồ họa, nên trang nào mở lần đầu cũng khựng;
//  - nới rộng đúng khung hình vừa mở bảng thì mọi chữ hóa ô đen tới khi mở lại game (card đồ họa cấp lại số hiệu ảnh cũ, miniquad tưởng còn gắn).
// Ở đây trang ảnh cố định, không nới, không xóa; mỗi chữ mới chỉ chép đúng phần của nó.
// Trang đầu còn được gắn sẵn vào shader (ảnh `Chu`) nên chữ nằm chung lệnh vẽ với hình phẳng, không ngắt giữa chừng.
// Chữ đổi cỡ liên tục (số sát thương) phải gọi `ve` với hệ số phóng: mỗi cỡ mới là một lần chép ảnh, giữa trận sẽ khựng.
use fontdue::{Font, FontSettings};
use macroquad::miniquad::{FilterMode, MipmapFilterMode, TextureId, TextureParams, TextureWrap};
use crate::fx::draw_mesh;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

const CANH: usize = 2048; // cạnh một trang ảnh
const TRANG: usize = 3; // nhiều nhất ba trang; đầy cả ba thì xếp lại từ đầu ở khung hình sau

/// xếp các ô chữ vào trang theo từng hàng
#[derive(Default, Clone, Copy)]
struct Xep { x: usize, y: usize, h: usize }
impl Xep {
    fn cho(&mut self, w: usize, h: usize) -> Option<(usize, usize)> {
        if w > CANH || h > CANH { return None; }
        let mut n = *self; if n.x + w > CANH { n = Xep { x: 0, y: n.y + n.h, h: 0 }; }
        if n.y + h > CANH { return None; }
        let o = (n.x, n.y); n.x += w; n.h = n.h.max(h); *self = n; Some(o)
    }
}
/// một chữ đã vẽ sẵn: nằm ở trang nào, ô nào, lệch bao nhiêu so với điểm đặt bút, đi tiếp bao nhiêu
#[derive(Clone, Copy)]
struct Net { tr: u8, x: u16, y: u16, w: u16, h: u16, ox: i32, oy: i32, di: f32 }
#[derive(Default)]
struct Kho { net: HashMap<(u8, char, u16), Net>, tr: Vec<(TextureId, Xep)>, day: bool }
pub struct Chu { f: [Font; 2], k: RefCell<Kho>, sh: bool }

/// chữ thường và chữ tiêu đề
pub const THUONG: u8 = 0;
pub const TIEU_DE: u8 = 1;

fn trang() -> TextureId { unsafe { get_internal_gl().quad_context }.new_texture_from_data_and_format(&vec![0u8; CANH * CANH * 4], TextureParams { width: CANH as u32, height: CANH as u32, wrap: TextureWrap::Clamp, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::None, ..Default::default() }) }

impl Chu {
    pub fn new() -> Chu {
        let f = |b: &[u8]| Font::from_bytes(b, FontSettings::default()).expect("phông chữ hỏng");
        Chu { f: [f(include_bytes!("../assets/chu_thuong.ttf")), f(include_bytes!("../assets/chu_tieu_de.ttf"))], k: Default::default(), sh: false }
    }
    /// tạo sẵn trang đầu rồi gắn vào shader
    pub fn gan(&mut self, fx: &Option<Material>) { let id = trang(); self.k.borrow_mut().tr.push((id, Xep::default())); if fx.is_some() { crate::fx::gan("Chu", &Texture2D::from_miniquad_texture(id)); self.sh = true; } }
    /// gọi đầu mỗi khung hình: kho đầy thì xếp lại, lúc này chưa có lệnh vẽ nào dùng tới chữ cũ
    pub fn dau_khung(&self) { let mut k = self.k.borrow_mut(); if k.day { k.day = false; k.net.clear(); for t in k.tr.iter_mut() { t.1 = Xep::default(); } } }
    fn net(&self, f: u8, c: char, px: u16) -> Net {
        if let Some(n) = self.k.borrow().net.get(&(f, c, px)) { return *n; }
        let (m, b) = self.f[f as usize].rasterize(c, px as f32);
        let mut n = Net { tr: 0, x: 0, y: 0, w: m.width as u16, h: m.height as u16, ox: m.xmin, oy: m.ymin, di: m.advance_width };
        let mut k = self.k.borrow_mut();
        if m.width > 0 && m.height > 0 {
            let (w, h) = (m.width + 2, m.height + 2); // chừa viền trống một điểm quanh chữ
            let mut cho = None;
            for (i, t) in k.tr.iter_mut().enumerate() { if let Some(o) = t.1.cho(w, h) { cho = Some((i, o)); break; } }
            if cho.is_none() && k.tr.len() < TRANG {
                let id = trang();
                let mut x = Xep::default(); let o = x.cho(w, h); k.tr.push((id, x)); cho = o.map(|o| (k.tr.len() - 1, o));
            }
            let Some((i, (x, y))) = cho else { k.day = true; n.w = 0; return n }; // chữ này bỏ trống đúng một khung hình
            let mut px4 = vec![0u8; w * h * 4]; for v in px4.chunks_exact_mut(4) { v[0] = 255; v[1] = 255; v[2] = 255; }
            for r in 0..m.height { for q in 0..m.width { px4[((r + 1) * w + q + 1) * 4 + 3] = b[r * m.width + q]; } }
            unsafe { get_internal_gl().quad_context }.texture_update_part(k.tr[i].0, x as i32, y as i32, w as i32, h as i32, &px4);
            n.tr = i as u8; n.x = x as u16 + 1; n.y = y as u16 + 1;
        }
        k.net.insert((f, c, px), n); n
    }
    /// bề rộng dòng chữ, tính bằng điểm ảnh; không vẽ gì nên đo thử nhiều cỡ cũng không tốn kho
    pub fn rong(&self, f: u8, t: &str, px: u16) -> f32 {
        let fo = &self.f[f as usize]; let k = self.k.borrow(); let mut truoc = None; let mut a = 0.0;
        for c in t.chars() { if let Some(l) = truoc { a += fo.horizontal_kern(l, c, px as f32).unwrap_or(0.0); } truoc = Some(c); a += match k.net.get(&(f, c, px)) { Some(n) => n.di, None => fo.metrics(c, px as f32).advance_width }; }
        a
    }
    /// vẽ một dòng, (x, y) là điểm đặt bút trên màn hình; phong = 1 thì đặt đúng điểm ảnh nguyên nên nét chữ không bị nhòe
    pub fn ve(&self, f: u8, t: &str, x: f32, y: f32, px: u16, phong: f32, c: Color) {
        let fo = &self.f[f as usize]; let nguyen = phong == 1.0; let y = if nguyen { y.round() } else { y }; let mut truoc = None; let mut a = 0.0; let mut tr = 0u8; let mut vs: Vec<Vertex> = Vec::with_capacity(t.len() * 4); let mut ids: Vec<u16> = Vec::with_capacity(t.len() * 6);
        let xuat = |tr: u8, vs: &mut Vec<Vertex>, ids: &mut Vec<u16>| if !vs.is_empty() { let anh = if tr == 0 && self.sh { None } else { Some(Texture2D::from_miniquad_texture(self.k.borrow().tr[tr as usize].0)) }; draw_mesh(&Mesh { vertices: std::mem::take(vs), indices: std::mem::take(ids), texture: anh }); };
        for ch in t.chars() {
            if let Some(l) = truoc { a += fo.horizontal_kern(l, ch, px as f32).unwrap_or(0.0); } truoc = Some(ch);
            let n = self.net(f, ch, px);
            if n.w > 0 {
                if n.tr != tr || vs.len() > 1600 { xuat(tr, &mut vs, &mut ids); tr = n.tr; }
                let (x0, y0, w, h) = if nguyen { ((x + a).round() + n.ox as f32, y - n.h as f32 - n.oy as f32, n.w as f32, n.h as f32) } else { (x + (a + n.ox as f32) * phong, y - (n.h as f32 + n.oy as f32) * phong, n.w as f32 * phong, n.h as f32 * phong) };
                let z = CANH as f32; let (u0, v0, u1, v1) = (n.x as f32 / z, n.y as f32 / z, (n.x + n.w) as f32 / z, (n.y + n.h) as f32 / z); let loai = if tr == 0 && self.sh { crate::fx::CHU } else { 0.0 };
                let b = vs.len() as u16; for (px, py, u, v) in [(x0, y0, u0, v0), (x0 + w, y0, u1, v0), (x0 + w, y0 + h, u1, v1), (x0, y0 + h, u0, v1)] { let mut d = Vertex::new(px, py, 0.0, u, v, c); d.normal.x = loai; vs.push(d); } ids.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            }
            a += n.di;
        }
        xuat(tr, &mut vs, &mut ids);
    }
    /// nạp sẵn mọi chữ ở các cỡ hay dùng lúc mở game, chữ cao xếp trước cho kín trang; `so`: cỡ dùng cho chữ số phóng to; trả về số chữ và số trang
    pub fn nap(&self, co: &[(u8, u16)], so: (u8, u16)) -> (usize, usize) {
        let mut l: Vec<char> = (' '..='~').collect();
        l.extend("ÀÁÂÃÈÉÊÌÍÒÓÔÕÙÚÝàáâãèéêìíòóôõùúýĂăĐđĨĩŨũƠơƯưẠạẢảẤấẦầẨẩẪẫẬậẮắẰằẲẳẴẵẶặẸẹẺẻẼẽẾếỀềỂểỄễỆệỈỉỊịỌọỎỏỐốỒồỔổỖỗỘộỚớỜờỞởỠỡỢợỤụỦủỨứỪừỬửỮữỰựỲỳỴỵỶỷỸỹ·›‹…–×°•".chars());
        let mut v: Vec<(usize, u8, u16, char)> = vec![];
        for &(f, px) in co { for &c in &l { v.push((self.f[f as usize].metrics(c, px as f32).height, f, px, c)); } }
        for c in "0123456789+-.,!%x".chars() { v.push((self.f[so.0 as usize].metrics(c, so.1 as f32).height, so.0, so.1, c)); } // chữ số cỡ lớn cho số sát thương
        v.sort_by(|a, b| b.cmp(a)); v.dedup(); for q in &v { self.net(q.1, q.3, q.2); }
        (v.len(), self.k.borrow().tr.len())
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn xep_khong_chong() { // các ô không đè nhau, không tràn trang; đầy thì báo chứ không nới
        let mut x = Xep::default(); let mut o: Vec<(usize, usize, usize, usize)> = vec![]; let mut s = 7u32; let mut n = 0;
        loop { s = s.wrapping_mul(1103515245).wrapping_add(12345); let (w, h) = (6 + (s >> 16) as usize % 60, 8 + (s >> 8) as usize % 70); match x.cho(w, h) { Some((a, b)) => { assert!(a + w <= CANH && b + h <= CANH); o.push((a, b, w, h)); n += 1; } None => break } }
        assert!(n > 900, "chỉ xếp được {}", n);
        for i in 0..o.len() { for j in i + 1..o.len().min(i + 400) { let (a, b) = (o[i], o[j]); assert!(a.0 + a.2 <= b.0 || b.0 + b.2 <= a.0 || a.1 + a.3 <= b.1 || b.1 + b.3 <= a.1, "ô {} đè ô {}", i, j); } }
    }
    #[test]
    fn du_chu_viet() { // hai phông đều có đủ chữ Việt
        let c = Chu::new(); for f in 0..2 { for ch in "ĂÂĐÊÔƠƯăâđêôơưẠẢẤẦẨẪẬẮẰẲẴẶẸẺẼẾỀỂỄỆỈỊỌỎỐỒỔỖỘỚỜỞỠỢỤỦỨỪỬỮỰỲỴỶỸ".chars() { assert!(c.f[f].has_glyph(ch), "phông {} thiếu {}", f, ch); } }
        assert!(c.rong(THUONG, "Hoạt động", 40) > c.rong(THUONG, "Hoạt", 40));
    }
}
