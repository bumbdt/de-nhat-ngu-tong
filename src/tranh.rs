// Tranh cỡ lớn (assets/canh.webp, đóng gói bởi tools/tranh_ai/do.py): đồ trang trí trong bể, đạo cụ các cảnh. Kèm chế độ sắp xếp đồ trong bể.
use super::*;
use crate::canh_bang::{CAO, T};
use crate::da::{self, rgb};
use crate::fx::{vx, TRANH};
use macroquad::miniquad::{MipmapFilterMode, TextureParams, TextureWrap};
use macroquad::prelude::Vertex;

/// ảnh webp (nén mất bớt, alpha nhân sẵn) thành mảng RGBA
pub fn doc_webp(b: &[u8]) -> Result<Image, String> { let mut d = image_webp::WebPDecoder::new(std::io::Cursor::new(b)).map_err(|e| e.to_string())?; let (w, h) = d.dimensions(); let mut v = vec![0; d.output_buffer_size().ok_or("quá lớn")?]; d.read_image(&mut v).map_err(|e| e.to_string())?; if !d.has_alpha() { v = v.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(); } Ok(Image { bytes: v, width: w as u16, height: h as u16 }) }
/// tranh nhân dạng: ảnh màu ở trên, mặt nạ nhuộm màu (nén không mất) nối ở dưới
pub fn doc_nguoi() -> Result<Image, String> { let mut a = doc_webp(include_bytes!("../assets/nguoi.webp"))?; let m = doc_webp(include_bytes!("../assets/nguoi_mn.webp"))?; if m.width != a.width { return Err("mặt nạ lệch cỡ".into()); } a.bytes.extend_from_slice(&m.bytes); a.height += m.height; Ok(a) }
/// giải mã bảy ảnh lớn song song rồi đưa lên card đồ họa (ghi thời gian vào nhật ký)
pub fn nap(fx: &Option<Material>) -> bool {
    let t0 = get_time(); let doc = |b: &'static [u8]| std::thread::spawn(move || Image::from_file_with_format(b, Some(ImageFormat::Png)).map_err(|e| format!("{:?}", e)));
    let l = [("nhân dạng", "Ng", std::thread::spawn(doc_nguoi)), ("biểu tượng", "Bt", doc(include_bytes!("../assets/bieu_tuong.png"))), ("tranh cảnh", "Cn", std::thread::spawn(|| doc_webp(include_bytes!("../assets/canh.webp")))), ("bản đồ", "Ln", std::thread::spawn(|| doc_webp(include_bytes!("../assets/nui.webp")))), ("boss", "Bs", std::thread::spawn(|| doc_webp(include_bytes!("../assets/boss.webp")))), ("cá", "Ca", std::thread::spawn(|| doc_webp(include_bytes!("../assets/ca.webp")))), ("chiêu thức", "Ch", std::thread::spawn(|| doc_webp(include_bytes!("../assets/chieu.webp"))))]; let mut ng = false;
    for (ten, lay, h) in l {
        let im = match h.join() { Ok(Ok(i)) => i, Ok(Err(e)) => { nhatky::loi(format!("Không đọc được ảnh {}: {}", ten, e)); continue; } Err(_) => { nhatky::loi(format!("Giải mã ảnh {} bị lỗi", ten)); continue; } };
        let t = unsafe { let c = get_internal_gl().quad_context; let id = c.new_texture_from_data_and_format(&im.bytes, TextureParams { width: im.width as u32, height: im.height as u32, wrap: TextureWrap::Clamp, min_filter: FilterMode::Linear, mag_filter: FilterMode::Linear, mipmap_filter: MipmapFilterMode::Linear, allocate_mipmaps: true, ..Default::default() });
            c.texture_generate_mipmaps(id); c.texture_set_min_filter(id, FilterMode::Linear, MipmapFilterMode::Linear); Texture2D::from_miniquad_texture(id) };
        if let Some(m) = fx { m.set_texture(lay, t.weak_clone()); } ng |= lay == "Ng"; std::mem::forget(t);
    }
    nhatky::tin(format!("Nạp bảy ảnh lớn {:.0} ms", (get_time() - t0) * 1000.0)); ng
}
pub fn o(ten: &str) -> Option<&'static [f32; 8]> { T.binary_search_by(|p| p.0.cmp(ten)).ok().map(|i| &T[i].1) }
impl Gfx {
    /// tranh `ten`, gốc của tranh đặt tại (x, y); k: cỡ, g: góc xoay quanh gốc, lat: -1 lật ngang, c: màu nhân vào (alpha là độ đậm)
    pub fn tranh(&self, ten: &str, x: f32, y: f32, k: f32, g: f32, lat: f32, c: Color) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() { return; } let s = self.s; let (u0, v0, u1, v1) = (q[0] / 2048.0, q[1] / CAO, (q[0] + q[2]) / 2048.0, (q[1] + q[3]) / CAO); let (cs, sn) = (g.cos(), g.sin());
        let p = |a: f32, b: f32| { let (a, b) = ((a - q[6]) * k * lat, (b - q[7]) * k); vec2(x + a * cs - b * sn, y + a * sn + b * cs) * s }; let n = vec4(TRANH, 0.0, 0.0, 0.0); let (w, h) = (q[4], q[5]); let v: Vec<Vertex> = vec![vx(p(0.0, 0.0), u0, v0, c, n), vx(p(w, 0.0), u1, v0, c, n), vx(p(w, h), u1, v1, c, n), vx(p(0.0, h), u0, v1, c, n)];
        draw_mesh(&Mesh { vertices: v, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }
    /// như trên nhưng đung đưa theo nước: gốc đứng yên, càng xa gốc càng lay nhiều (rong, tán cây lay ở ngọn; sứa, tua đèn lay ở đuôi). bien: biên độ, nh: nhịp
    pub fn tranh_dua(&self, ten: &str, x: f32, y: f32, k: f32, t: f32, bien: f32, nh: f32, c: Color) {
        let Some(q) = o(ten) else { return }; if self.fx.is_none() { return; } let s = self.s; let (w, h) = (q[4], q[5]); let n = vec4(TRANH, 0.0, 0.0, 0.0); let (nx, ny) = (4usize, 10usize); let mut v = Vec::with_capacity((nx + 1) * (ny + 1)); let dai = q[7].max(h - q[7]).max(1.0);
        for i in 0..=ny { let b = i as f32 / ny as f32; for j in 0..=nx { let a = j as f32 / nx as f32; let (px, py) = (a * w - q[6], b * h - q[7]); let xa = (py.abs() / dai).min(1.0); let lay = bien * xa.powf(1.4) * ((t * nh + py.abs() * 0.045).sin() + 0.35 * (t * nh * 1.7 + a * 5.0 + py * 0.03).sin());
            v.push(vx(vec2(x + (px + lay) * k, y + (py + lay.abs() * 0.10) * k) * s, (q[0] + a * q[2]) / 2048.0, (q[1] + b * q[3]) / CAO, c, n)); } } crate::fx::grid(v, nx + 1);
    }
}

/// cách bày một món: tên, tranh, chỗ mặc định (phần của bể), cỡ, kiểu (0 đứng dưới đáy, 1 treo từ mặt nước, 2 lơ lửng, 3 trải ngang bể)
pub struct Bay { pub k: &'static str, pub t: &'static str, pub x: f32, pub y: f32, pub z: f32, pub kieu: u8 }
const fn b(k: &'static str, t: &'static str, x: f32, y: f32, z: f32, kieu: u8) -> Bay { Bay { k, t, x, y, z, kieu } }
pub const BAY: [Bay; 21] = [
    b("ngai", "ngai", 0.50, 0.900, 1.0, 0),
    b("quang", "", 0.50, 0.20, 1.0, 3), b("cung", "d_cung", 0.50, 0.872, 1.06, 0), b("nui", "d_nui", 0.84, 0.876, 0.96, 0), b("cay", "d_cay", 0.17, 0.880, 1.04, 0), b("tau", "d_tau", 0.72, 0.896, 0.92, 0), b("mon", "d_mon", 0.34, 0.902, 0.92, 0), b("thap", "d_thap", 0.60, 0.890, 1.0, 0),
    b("cau", "d_cau", 0.45, 0.925, 0.92, 0), b("san", "d_san", 0.24, 0.930, 0.92, 0), b("neo", "d_neo", 0.90, 0.932, 0.86, 0), b("sen", "d_sen", 0.62, 0.945, 0.82, 0), b("ruong", "d_ruong", 0.78, 0.950, 0.82, 0), b("rong", "rong", 0.08, 0.930, 1.0, 0),
    b("sui", "d_sui", 0.54, 0.958, 0.86, 0), b("da", "da", 0.12, 0.962, 1.0, 0), b("so", "d_so", 0.33, 0.965, 0.82, 0), b("sao", "d_sao", 0.46, 0.978, 0.78, 0), b("den", "d_den", 0.68, 0.0, 1.0, 1), b("sua", "d_sua", 0.20, 0.34, 0.9, 2), b("chau", "d_chau", 0.82, 0.46, 0.92, 2),
];
/// vẽ một món tại p; h: chiều cao bể (để treo, bong bóng nổi), xa: 0 gần .. 1 xa thì tối và ngả màu nước
pub fn ve_mon(g: &Gfx, m: &Bay, p: Vec2, z: f32, t: f32, xa: f32, h: f32) {
    let c = Color::new(1.0 - 0.34 * xa, 1.0 - 0.20 * xa, 1.0 - 0.16 * xa, 1.0); let sd = m.x * 17.0;
    match m.k {
        "quang" => { // rèm sáng: mỗi dải là một dây lượn, sáng ở mép dưới, mờ dần lên trên
            for i in 0..4 { let k = i as f32; let col = [hex("#5affb0"), hex("#6ac8ff"), hex("#b48aff"), hex("#ff9ad8")][i]; let n = 34; let cao = (92.0 - k * 12.0) * z; let mut v = vec![]; let mut ids: Vec<u16> = vec![];
                for j in 0..=n { let u = j as f32 / n as f32; let x = p.x + (u - 0.5) * 440.0 * z; let y = p.y + (22.0 + k * 17.0) * z + ((t * 0.42 + u * 5.5 + k * 1.9).sin() * 17.0 + (t * 0.21 + u * 12.0 + k).sin() * 8.0) * z; let a = 0.30 * (u * 3.14).sin() * (0.62 + 0.38 * (t * 0.8 + u * 19.0 + k * 2.0).sin()); for (yy, aa) in [(y - cao, 0.0), (y - cao * 0.35, a * 0.55), (y, a), (y + 7.0 * z, 0.0)] { v.push(Vertex::new(x * g.s, yy * g.s, 0.0, 0.0, 0.0, alpha(col, aa))); } }
                for j in 0..n as u16 { for r in 0..3u16 { let q = j * 4 + r; ids.extend_from_slice(&[q, q + 4, q + 1, q + 1, q + 4, q + 5]); } } draw_mesh(&Mesh { vertices: v, indices: ids, texture: None }); }
        }
        "den" => { let gx = (t * 0.7 + sd).sin() * 0.07; g.line(p.x, p.y - 6.0, p.x, p.y + 4.0, 1.6, hex("#ffd86a")); g.fx_quang(p.x - gx * 40.0, p.y + 38.0 * z, 62.0 * z, alpha(hex("#ff9a4a"), 0.40 + 0.06 * (t * 2.0).sin())); g.tranh_dua(m.t, p.x, p.y, z, t, 5.0, 1.3, WHITE); }
        "sua" => { let y = p.y + (t * 0.8).sin() * 9.0; let co = 1.0 + 0.05 * (t * 1.6).sin(); g.fx_star(p.x, y, 78.0 * z, alpha(hex("#a87aff"), 0.42)); g.tranh_dua(m.t, p.x + (t * 0.45).sin() * 8.0, y, z * co, t, 7.0, 1.6, Color::new(1.0, 1.0, 1.0, 0.94)); }
        "chau" => { let y = p.y + (t * 0.9).sin() * 5.0; let yo = y - o(m.t).map_or(60.0, |q| q[5] * 0.66) * z; g.fx_aura(p.x, yo, 56.0 * z, alpha(hex("#5ac8ff"), 0.45), WHITE, 3, 4.0); g.tranh(m.t, p.x, y, z, 0.0, 1.0, WHITE); for j in 0..4 { let a = t * 1.1 + j as f32 * 1.57; g.fx_star(p.x + a.cos() * 40.0 * z, yo + a.sin() * 12.0 * z, 9.0 * z, hex("#c8f4ff")); } }
        _ => {
            // chỗ sáng ghi theo phần của tranh: ngang tính từ giữa, cao tính từ chân lên
            let (w, h0) = o(m.t).map_or((80.0, 80.0), |q| (q[4], q[5])); let vt = |dx: f32, dy: f32| vec2(p.x + dx * w * z, p.y + (3.0 - dy * h0) * z); let sao = |dx: f32, dy: f32, r: f32, k: u32, f: f32| { let q = (t * f + dx * 9.0 + sd).sin(); if q > 0.0 { let v = vt(dx, dy); g.fx_star(v.x, v.y, r * z * q, Color::from_hex(k)); } };
            let den = |dx: f32, dy: f32, r: f32| { let v = vt(dx, dy); g.fx_quang(v.x, v.y, (r + 2.0 * (t * 2.0 + dx * 20.0).sin()) * z, Color::new(1.0, 0.78, 0.42, 0.42)); };
            if m.k == "mon" { let v = vt(0.0, 0.31); g.fx_vortex(v.x, v.y, 0.125 * w * z, 1.4, alpha(hex("#ffd86a"), 0.55), WHITE, 0.5); }
            match m.k { "rong" => for (dx, k, tr) in [(-17.0, 0.74, 2.1), (16.0, 0.86, 4.0), (0.0, 1.0, 0.0)] { g.tranh_dua(m.t, p.x + dx * z, p.y - if tr > 0.0 { 3.0 * z } else { 0.0 }, z * k, t + tr, 11.0, 1.25, c); }, "cay" => g.tranh_dua(m.t, p.x, p.y, z, t, 1.6, 0.8, c), "sen" => g.tranh_dua(m.t, p.x, p.y, z, t, 1.8, 0.9, c), _ => g.tranh(m.t, p.x, p.y, z, 0.0, 1.0, c) }
            match m.k {
                "sui" => { let v = vt(0.0, 0.84); g.fx_quang(v.x, v.y, 20.0 * z, Color::new(0.4, 1.0, 0.95, 0.40)); for i in 0..7 { let q = (t * 0.34 + i as f32 * 0.143).fract(); let r = (2.0 + 3.6 * q) * z; g.ring(p.x + (q * 9.0 + i as f32 * 2.0).sin() * 7.0 * z, v.y - q * h * 0.62, r, 1.0, Color::new(0.88, 1.0, 1.0, 0.65 * (1.0 - q))); } }
                "ruong" => { sao(-0.14, 0.55, 14.0, 0xff9aa8, 2.1); sao(0.23, 0.53, 15.0, 0xa8e8ff, 1.7); sao(0.06, 0.58, 18.0, 0xffe89a, 2.6); }
                "so" => sao(-0.02, 0.52, 22.0, 0xffffff, 1.5), "sen" => { let v = vt(0.0, 0.64); g.fx_quang(v.x, v.y, 26.0 * z, Color::new(1.0, 0.88, 0.55, 0.35)); sao(-0.22, 0.66, 12.0, 0xffffff, 2.2); sao(0.27, 0.78, 14.0, 0xffc8e8, 1.6); }
                "nui" => { sao(0.02, 0.95, 22.0, 0xfff0a8, 1.3); sao(-0.33, 0.40, 15.0, 0xffb0b8, 1.9); sao(0.38, 0.40, 15.0, 0xb0ffc0, 1.6); sao(0.12, 0.76, 17.0, 0xfff0a8, 2.3); }
                "cay" => { for i in 0..9 { let q = (t * 0.10 + i as f32 * 0.111).fract(); let a = i as f32 * 2.4; let v = vt(a.cos() * 0.36, 0.86 - q * 0.74); g.fx_star(v.x + (t * 0.8 + a).sin() * 8.0 * z, v.y, 8.0 * z, alpha(hex("#c8ff9a"), (q * 3.14).sin() * 0.9)); } }
                "cung" => { den(0.0, 0.35, 26.0); den(-0.214, 0.353, 17.0); den(0.226, 0.353, 17.0); sao(-0.13, 0.95, 17.0, 0xffe8a8, 1.2); sao(0.13, 0.95, 17.0, 0xffe8a8, 1.5); }
                "thap" => { for (dy, r) in [(0.768, 13.0), (0.61, 14.0), (0.446, 16.0), (0.194, 22.0)] { den(0.0, dy, r); } }
                "mon" => { sao(-0.17, 0.41, 14.0, 0xffe89a, 1.8); sao(0.17, 0.41, 14.0, 0xffe89a, 2.2); sao(-0.14, 0.95, 15.0, 0xffe0a0, 1.4); sao(0.13, 0.95, 15.0, 0xffe0a0, 1.7); }
                _ => {}
            }
        }
    }
}
/// món thu nhỏ vừa khung r (ô hàng ở Khu chợ)
pub fn mon_trong_khung(g: &Gfx, k: &str, r: Rect, t: f32) {
    let Some(m) = BAY.iter().find(|m| m.k == k) else { return }; let (w, h, ox, oy) = o(m.t).map_or(match k { "rong" => (56.0, 112.0, 28.0, 108.0), "da" => (96.0, 48.0, 48.0, 44.0), _ => (440.0, 120.0, 220.0, 40.0) }, |q| (q[4], q[5], q[6], q[7]));
    let z = (r.w / w).min(r.h / h); let x = r.x + r.w / 2.0 + (ox - w / 2.0) * z; let y = r.y + (r.h - h * z) / 2.0 + oy * z; ve_mon(g, m, vec2(x, y), z, t, 0.0, 60.0);
}

impl App {
    /// các món đang bày, xếp từ xa tới gần
    fn ds_do(&self) -> Vec<(&'static Bay, Vec2)> {
        let mut v: Vec<(&Bay, Vec2)> = BAY.iter().filter(|m| self.st.de.contains_key(m.k)).map(|m| (m, self.st.dv.get(m.k).map_or(vec2(m.x, m.y), |p| vec2(p.0, p.1)))).collect();
        v.sort_by(|a, b| { let k = |q: &(&Bay, Vec2)| match q.0.kieu { 3 => -2.0, 1 => -1.0, 2 => 0.5 + q.1.y * 0.1, _ => q.1.y }; k(a).partial_cmp(&k(b)).unwrap_or(std::cmp::Ordering::Equal) }); v
    }
    /// cỡ và độ xa theo chỗ đứng: càng gần mép dưới càng to, càng rõ
    fn co_xa(m: &Bay, y: f32) -> (f32, f32) { if m.kieu > 0 { return (m.z, 0.0); } let q = ((y - 0.865) / 0.115).clamp(0.0, 1.0); (m.z * (0.90 + 0.20 * q), 1.0 - q) }
    pub fn ve_do(&self) {
        let r = self.tank();
        for (m, p) in self.ds_do() {
            let (z, xa) = App::co_xa(m, p.y); let q = vec2(r.x + p.x * r.w, r.y + p.y * r.h); let keo = self.sap.as_ref().map_or(false, |s| s.0 == m.k);
            if m.kieu == 0 { self.g.fx_star(q.x, q.y + 2.0, 0.0, WHITE); self.g.ell(q.x, q.y - 1.0, o(m.t).map_or(40.0, |c| c[4] * 0.42) * z, 6.0 * z, 0.0, Color::new(0.0, 0.03, 0.05, 0.28)); }
            if keo { let (w, h) = o(m.t).map_or((80.0, 90.0), |c| (c[4], c[5])); self.g.fx_star(q.x, q.y + if m.kieu == 1 { h / 2.0 } else if m.kieu == 0 { -h / 2.0 } else { 0.0 } * z, w.max(h) * z * 0.9, alpha(rgb(0xffe08a), 0.7)); }
            ve_mon(&self.g, m, q, if keo { z * 1.06 } else { z }, self.t, if keo { 0.0 } else { xa }, r.h);
        }
    }
    /// chế độ sắp xếp: kéo từng món tới chỗ mới
    pub fn sap_vao(&mut self) { if self.st.own(&self.cur) && self.cur == "ap" { self.cur = "chinh".into(); } self.panel = Panel::None; self.back.clear(); self.sap = Some((String::new(), Vec2::ZERO)); }
    pub fn sap_buoc(&mut self) {
        let Some((k, d)) = self.sap.clone() else { return }; let r = self.tank(); let p = self.inp.pos;
        if !self.inp.down { if !k.is_empty() { self.sap = Some((String::new(), Vec2::ZERO)); self.st.save(); } return; }
        if k.is_empty() {
            if !r.contains(p) || p.y < r.y + 58.0 { return; }
            // món gần nhất, ưu tiên món đứng trước
            let hit = self.ds_do().into_iter().rev().filter(|(m, _)| m.kieu < 3).find(|(m, q)| { let (z, _) = App::co_xa(m, q.y); let c = o(m.t).copied().unwrap_or([0.0, 0.0, 0.0, 0.0, 70.0, 90.0, 35.0, 85.0]); let g0 = vec2(r.x + q.x * r.w - c[6] * z, r.y + q.y * r.h - c[7] * z); Rect::new(g0.x - 6.0, g0.y - 6.0, c[4] * z + 12.0, c[5] * z + 12.0).contains(p) });
            if let Some((m, q)) = hit { sfx("tap"); self.sap = Some((m.k.into(), vec2(r.x + q.x * r.w, r.y + q.y * r.h) - p)); }
        } else if let Some(m) = BAY.iter().find(|m| m.k == k) {
            let q = p + d; let x = ((q.x - r.x) / r.w).clamp(0.04, 0.96); let y = (q.y - r.y) / r.h; let y = match m.kieu { 0 => y.clamp(0.862, 0.985), 1 => y.clamp(0.0, 0.12), _ => y.clamp(0.20, 0.80) }; self.st.dv.insert(k, (x, y));
        }
    }
    pub fn sap_ve(&mut self) {
        if self.sap.is_none() { return; } let g = &self.g; let r = self.tank(); let (x, w) = (12.0, g.lw - 24.0); let y = r.y + 8.0;
        g.hop(x, y, w, 50.0, da::VANG, alpha(rgb(0x24454d), 0.96), alpha(rgb(0x0d1c20), 0.96)); g.text("Kéo từng món tới chỗ bạn thích", x + 14.0, y + 22.0, 13.5, INK); g.text("Càng gần mép dưới càng to", x + 14.0, y + 39.0, 11.5, DIM);
        let xong = button(g, &self.inp, x + w - 74.0, y + 8.0, 66.0, 34.0, "Xong", true, true); let lai = button(g, &self.inp, x + w - 152.0, y + 8.0, 72.0, 34.0, "Như cũ", true, false);
        if lai { self.st.dv.clear(); self.st.save(); } if xong { self.sap = None; self.st.save(); } self.inp.click = None;
    }
}
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn ten_co_that() { // mọi tên tranh gọi trong mã đều có trong ảnh, kẻo đổi tranh xong thì cảnh thiếu đồ mà không ai biết
        let mut thieu = vec![]; for f in std::fs::read_dir("src").unwrap() { let f = f.unwrap().path(); let m = std::fs::read_to_string(&f).unwrap(); if f.ends_with("tranh.rs") { continue; }
            for (goi, co) in [(".tranh(", &(|t: &str| o(t).is_some()) as &dyn Fn(&str) -> bool), (".tranh_dua(", &|t| o(t).is_some()), (".quai(", &|t| quai::o(t).is_some()), (".nui_giua(", &|t| crate::nui_bang::T.iter().any(|p| p.0 == t))] {
                for d in m.split(goi).skip(1) { let d: String = d.chars().take_while(|&c| c != ',').collect(); for t in d.split('"').skip(1).step_by(2) { if !t.is_empty() && t.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') && !co(t) { thieu.push(format!("{} {}\"{}\"", f.display(), goi, t)); } } } } }
        assert!(thieu.is_empty(), "{}", thieu.join("; "));
    }
    #[test]
    fn du_tranh() { for i in 1..T.len() { assert!(T[i - 1].0 < T[i].0); } for m in BAY.iter() { assert!(m.t.is_empty() || o(m.t).is_some(), "thiếu tranh {}", m.t); } for k in crate::data::t("DE").as_object().unwrap().keys() { assert!(BAY.iter().any(|m| m.k == k), "chưa có chỗ bày {}", k); } }
}
