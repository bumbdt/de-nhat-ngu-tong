// Phông cảnh vẽ bằng tranh (assets/phong, sinh bởi tools/tranh_ai/phong.py): 5 kiểu bể và 25 vùng, mỗi tranh 1152 x 2048.
// Nạp khi cần: giải mã ở luồng phụ, trong lúc chờ thì hiện màu nước của chính tranh đó rồi tranh rõ dần lên; lâu không dùng thì trả lại bộ nhớ đồ họa.
use super::*;
use crate::phong_bang::B;
use macroquad::prelude::Vertex;
use std::cell::RefCell;
use std::sync::mpsc::{channel, Receiver, TryRecvError};

/// tranh 0..5 là kiểu bể theo thứ tự KIEU, VUNG + i là vùng của chương i
pub const VUNG: usize = 5; /** bốn bản đồ giới */ pub const GIOI: usize = 30; pub const SO_TRANH: usize = 34; const KIEU: [&str; VUNG] = ["", "hoang", "rung", "dem", "tien"];
macro_rules! tep { ($($n:literal)*) => { [$(include_bytes!(concat!("../assets/phong/", $n, ".webp"))),*] } }
static TEP: [&[u8]; SO_TRANH] = tep!("be0" "be1" "be2" "be3" "be4" "v01" "v02" "v03" "v04" "v05" "v06" "v07" "v08" "v09" "v10" "v11" "v12" "v13" "v14" "v15" "v16" "v17" "v18" "v19" "v20" "v21" "v22" "v23" "v24" "v25" "g1" "g2" "g3" "g4");
/// tỉ lệ rộng trên cao của tranh; giữ sẵn mấy tranh; bao lâu không dùng thì bỏ; hiện dần trong bao lâu
const TL: f32 = 9.0 / 16.0; const GIU: usize = 3; const LAU: f64 = 5.0; const HIEN: f64 = 0.30;

enum Tr { Cho(Receiver<Option<Image>>), Co(Texture2D, f64), Hong }
struct O { i: usize, tr: Tr, dung: f64 }
thread_local! { static KHO: RefCell<Vec<O>> = const { RefCell::new(Vec::new()) }; static TIA: std::cell::Cell<Color> = const { std::cell::Cell::new(Color::new(0.7, 1.0, 0.95, 1.0)) }; }

/// tranh của kiểu bể k
pub fn be(k: &str) -> usize { KIEU.iter().position(|q| *q == k).unwrap_or(0) }
fn giai(i: usize) -> Option<Image> { match tranh::doc_webp(TEP[i]) { Ok(m) => Some(m), Err(e) => { eprintln!("phông {}: {}", i, e); None } } }
fn len(m: Image) -> Texture2D { let t = Texture2D::from_rgba8(m.width, m.height, &m.bytes); t.set_filter(FilterMode::Linear); t }
/// xin tranh i cho khung hình này. Chưa có thì cho nạp rồi trả None; có rồi thì kèm độ hiện 0..1
fn xin(i: usize) -> Option<(Texture2D, f32)> {
    let nay = get_time(); KHO.with(|k| { let mut k = k.borrow_mut();
        let j = match k.iter().position(|o| o.i == i) { Some(j) => j, None => { let (g, n) = channel(); std::thread::spawn(move || { let _ = g.send(giai(i)); }); k.push(O { i, tr: Tr::Cho(n), dung: nay }); k.len() - 1 } };
        let o = &mut k[j]; o.dung = nay; let moi = if let Tr::Cho(n) = &o.tr { match n.try_recv() { Ok(Some(m)) => Some(Tr::Co(len(m), nay)), Err(TryRecvError::Empty) => None, _ => { nhatky::loi(format!("Không đọc được phông cảnh {}", i)); Some(Tr::Hong) } } } else { None }; if let Some(m) = moi { o.tr = m; }
        if let Tr::Co(t, luc) = &o.tr { Some((t.weak_clone(), ((nay - luc) / HIEN).clamp(0.0, 1.0) as f32)) } else { None } })
}
/// nạp ngay và chờ xong, dùng lúc mở game và khi chụp ảnh thử
pub fn cho(i: usize) { if KHO.with(|k| k.borrow().iter().any(|o| o.i == i && !matches!(o.tr, Tr::Cho(_)))) { return; } let tr = match giai(i) { Some(m) => Tr::Co(len(m), -9.0), None => Tr::Hong }; KHO.with(|k| { let mut k = k.borrow_mut(); k.retain(|o| o.i != i); k.push(O { i, tr, dung: get_time() }); }) }
/// đầu mỗi khung hình: thừa tranh thì bỏ tấm lâu không dùng nhất
pub fn don() { let nay = get_time(); KHO.with(|k| { let mut k = k.borrow_mut(); if k.len() > GIU { if let Some(j) = (0..k.len()).filter(|&j| nay - k[j].dung > LAU && !matches!(k[j].tr, Tr::Cho(_))).min_by(|a, b| k[*a].dung.total_cmp(&k[*b].dung)) { k.remove(j); } } }) }
/// màu trời của bể nhân vào tranh: d độ đêm, r độ ráng. Hoàng hôn và Dạ nguyệt vẽ sẵn giờ của mình
pub fn gio(k: &str, d: f32, r: f32) -> Color { if k == "hoang" || k == "dem" { return WHITE; } mix(mix(WHITE, Color::new(0.30, 0.42, 0.78, 1.0), d), Color::new(1.0, 0.72, 0.60, 1.0), r * 0.75) }

/// màu cột nắng hợp với phông vừa vẽ, độ mờ là độ mạnh: tranh sáng sẵn thì nắng thêm ít thôi, kẻo cháy trắng
pub fn tia() -> Color { TIA.with(|t| t.get()) }
thread_local! { static DAT: std::cell::Cell<(usize, Color)> = const { std::cell::Cell::new((0, WHITE)) }; }
/// ánh sáng quanh cá lấy từ chính phông cảnh của khung hình trước: (màu trời, màu hắt từ đáy). Cá nhờ vậy ăn màu với nơi nó bơi
pub fn moi_truong() -> (Vec4, Vec4) { let (i, c) = DAT.with(|d| d.get()); let t = tia(); let d = Color::from_hex(B[i].2); let l = 0.45 + 0.55 * c.r.max(c.g).max(c.b); let q = Color::from_hex(B[i].1); let sang = (0.30 * (q.r * c.r + d.r * c.r) + 0.59 * (q.g * c.g + d.g * c.g) + 0.11 * (q.b * c.b + d.b * c.b)) * 0.5; let sang = ((sang - 0.10) / 0.28).clamp(0.0, 1.0); /* cảnh tối thì bớt tương phản, bớt tối góc */ (vec4(t.r * l, t.g * l, t.b * l, sang), vec4(d.r * c.r, d.g * c.g, d.b * c.b, 1.0)) }
/// màu mặt đất của tranh i
pub fn dat(i: usize) -> Color { Color::from_hex(B[i].2) }
impl Gfx {
    /// phông cảnh i phủ kín ô, mặt đất của tranh nằm ngang chỗ `day`. c: màu nhân
    pub fn phong(&self, i: usize, x: f32, y: f32, w: f32, h: f32, day: f32, t: f32, c: Color) {
        let s = self.s; let (g, tren, duoi) = B[i]; { let q = Color::from_hex(tren); let (r, gg, b) = (q.r * c.r, q.g * c.g, q.b * c.b); let m = r.max(gg).max(b).max(0.05); let l = 0.30 * r + 0.59 * gg + 0.11 * b; TIA.with(|t| t.set(Color::new(0.5 + 0.5 * r / m, 0.5 + 0.5 * gg / m, 0.5 + 0.5 * b / m, (1.25 - 1.25 * l).clamp(0.26, 1.0)))); } if chup() { cho(i); } let co = xin(i);
        if co.as_ref().map_or(true, |q| q.1 < 1.0) { let m = |h: u32| { let q = Color::from_hex(h); Color::new(q.r * c.r, q.g * c.g, q.b * c.b, 1.0) }; let v = |a: f32, b: f32, c: Color| Vertex::new((x + a * w) * s, (y + b * h) * s, 0.0, 0.0, 0.0, c); let (a, b) = (m(tren), m(duoi)); draw_mesh(&Mesh { vertices: vec![v(0.0, 0.0, a), v(1.0, 0.0, a), v(1.0, 1.0, b), v(0.0, 1.0, b)], indices: vec![0, 1, 2, 0, 2, 3], texture: None }); }
        let Some((tex, a)) = co else { return }; let cao = (w / TL).max((day - y) / g); let ur = (w / (cao * TL)).min(1.0); let dinh = day - g * cao; let u0 = (1.0 - ur) * 0.5 + (t * 0.09).sin() * ((1.0 - ur) * 0.5).min(0.014); let song = if w > 200.0 { 1.0 } else { 0.0 }; let (nx, ny) = (6usize, 12usize); let n = vec4(if w > 200.0 && i < GIOI { 32.0 } else { 0.0 }, 0.0, 0.0, 0.0); if w > 200.0 { DAT.with(|d| d.set((i, c))); } let mut v: Vec<Vertex> = Vec::with_capacity((nx + 1) * (ny + 1)); let mut id: Vec<u16> = Vec::with_capacity(nx * ny * 6);
        for j in 0..=ny { let b = j as f32 / ny as f32; let py = y + b * h; let v0 = (py - dinh) / cao; let toi = 1.0 - ((v0 - 1.0) * 5.0).clamp(0.0, 0.72); for q in 0..=nx { let e = q as f32 / nx as f32; let (du, dv) = ((t * 0.62 + v0 * 11.0 + e * 2.0).sin() * 0.0032 * song, (t * 0.47 + e * 7.0 + v0 * 3.0).sin() * 0.0016 * song); v.push(crate::fx::vx(vec2(x + e * w, py) * s, u0 + e * ur + du, v0 + dv, Color::new(c.r * toi, c.g * toi, c.b * toi, a), n)); } }
        for j in 0..ny as u16 { for q in 0..nx as u16 { let o = j * (nx as u16 + 1) + q; let d = o + nx as u16 + 1; id.extend_from_slice(&[o, o + 1, d, o + 1, d + 1, d]); } } draw_mesh(&Mesh { vertices: v, indices: id, texture: Some(tex) });
    }
}
impl Gfx {
    /// dải màu chuyển dần từ trên xuống dưới, để chữ đặt trên tranh sáng vẫn dễ đọc
    pub fn mo_dan(&self, y0: f32, y1: f32, tren: Color, duoi: Color) { let s = self.s; let w = self.lw; let v = |x: f32, y: f32, c: Color| Vertex::new(x * s, y * s, 0.0, 0.0, 0.0, c); draw_mesh(&Mesh { vertices: vec![v(0.0, y0, tren), v(w, y0, tren), v(w, y1, duoi), v(0.0, y1, duoi)], indices: vec![0, 1, 2, 0, 2, 3], texture: None }); }
}
/// đang chụp ảnh thử hay chạy bot thì không chờ nạp, để ảnh nào cũng giống nhau
fn chup() -> bool { static S: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *S.get_or_init(|| std::env::var("NGU_SHOT").is_ok()) }

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn du_tranh() { // đủ tranh, đọc được, đúng cỡ, không nặng quá
        let mut nang = 0; for (i, b) in TEP.iter().enumerate() { let m = tranh::doc_webp(b).unwrap_or_else(|e| panic!("tranh {}: {}", i, e)); assert_eq!((m.width, m.height), (1152, 2048), "tranh {}", i); nang += b.len(); } assert!(nang < 9 << 20, "{} KB", nang >> 10);
        for k in KIEU { assert!(!t("BG")[k].is_null()); assert_eq!(KIEU[be(k)], k); } assert!(B.iter().all(|d| (0.5..0.98).contains(&d.0)));
    }
}
