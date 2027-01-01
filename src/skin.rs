// Thiên y (skin) cho cá: hai mươi tám bộ, bảy bậc. Mỗi bộ có bốn màu và một chất liệu vẽ bằng shader (yk trong fx.rs), bậc cao thêm vòng sáng, cánh, hạt bay.
// Mặc bộ nào thì cả bốn chỉ số trận được cộng theo bậc của bộ đó. Mỗi bộ chỉ có một, đang ở trên con này thì con khác phải mượn.
use super::*;
use crate::fish::Look;
use crate::hinh::Dat;
use std::f32::consts::PI;

/// tên bậc, phần trăm cộng vào mọi chỉ số trận, màu
pub const BAC: [(&str, f64, u32); 7] = [("Thường", 3.0, 0xb8c8cc), ("Hiếm", 6.0, 0x5fb4ff), ("Sử Thi", 10.0, 0xc07aff), ("Huyền Thoại", 16.0, 0xffa03a), ("Thần Thoại", 24.0, 0xff5a5a), ("Chí Tôn", 35.0, 0xffe07a), ("Độc Bản", 50.0, 0xff9ad0)];
/// khóa, tên, bậc, chất liệu trong shader, màu thân, bụng, vây, hoa văn, vòng sau lưng (tranh, cỡ, tốc độ xoay, màu, độ đậm), hạt (0 không, 1 sao, 2 tuyết, 3 tàn lửa, 4 cánh hoa, 5 tia điện, 6 bọt, 7 khói), có cánh không, lời giới thiệu
pub struct Sy { pub k: &'static str, pub n: &'static str, pub b: usize, pub m: f32, pub c: [u32; 4], pub v: (&'static str, f32, f32, u32, f32), pub h: u8, pub canh: u32, pub y: &'static str }
const fn y(k: &'static str, n: &'static str, b: usize, m: f32, c: [u32; 4], v: (&'static str, f32, f32, u32, f32), h: u8, canh: u32, y: &'static str) -> Sy { Sy { k, n, b, m, c, v, h, canh, y } }
const O: (&str, f32, f32, u32, f32) = ("", 0.0, 0.0, 0, 0.0);
pub const SY: [Sy; 28] = [
    y("cham", "Áo Vải Chàm", 0, 22.0, [0x3a5aa0, 0xc8d4f0, 0x2c4480, 0xf0e4c0], O, 0, 0, "Tiểu Hà khâu tay, đường kim còn lệch, ấm nhất trong mọi bộ."),
    y("su", "Sứ Thanh Hoa", 0, 17.0, [0xf0f4fa, 0xffffff, 0xdfe8f6, 0x1f4fb4], O, 0, 0, "Men trắng hoa lam, chạm vào nghe tiếng ngân."),
    y("go", "Trầm Hương", 0, 18.0, [0x9a683c, 0xd0a070, 0x6a4624, 0x4a2a14], O, 0, 0, "Vân gỗ trăm năm, bơi tới đâu thơm tới đó."),
    y("sen", "Lá Sen", 0, 13.0, [0x3f9a58, 0xc8ecb0, 0x2f7c48, 0xd8f4a0], O, 0, 0, "Gân lá còn đọng sương sớm."),
    y("bac", "Bạc Nguyệt", 1, 1.0, [0xaebacb, 0xe8eef6, 0x8a9cb4, 0xf4f8ff], O, 1, 0, "Đúc từ bạc rơi xuống giếng đêm rằm."),
    y("ngoc", "Ngọc Bích", 1, 5.0, [0x2fae7a, 0xc4f4d8, 0x1f8a66, 0xf0fff4], O, 0, 0, "Ngọc ấm, soi thấy cả nhịp tim bên trong."),
    y("dao", "Hoa Đào", 1, 10.0, [0xf6a0b8, 0xffeef2, 0xf07898, 0xffffff], O, 4, 0, "Mặc vào là mùa xuân đi theo."),
    y("muc", "Thủy Mặc", 1, 8.0, [0x20242c, 0xf0ede4, 0x343a46, 0xb82a24], O, 7, 0, "Bước ra từ một bức tranh chưa khô mực."),
    y("bang", "Hàn Băng", 2, 2.0, [0x7accf2, 0xe4f8ff, 0xa0e2ff, 0xffffff], ("tuyet", 3.0, 0.30, 0xc8f0ff, 0.42), 2, 0, "Lạnh tới mức nước quanh mình cũng kết hoa."),
    y("lua", "Dung Nham", 2, 3.0, [0x4a221a, 0x6a3422, 0xd8481c, 0xffb040], O, 3, 0, "Da nguội, máu sôi."),
    y("loi", "Lôi Đình", 2, 7.0, [0x24388a, 0x6a88e8, 0x3c5ac8, 0xb4dcff], O, 5, 0, "Từng đốt sét ngủ dưới vảy, giật mình là sáng."),
    y("kinh", "Lưu Ly", 2, 12.0, [0x6ab8e8, 0xe6f4ff, 0xb880e8, 0xffffff], O, 1, 0, "Ghép từ cửa sổ của một ngôi chùa đã đổ."),
    y("long", "Kim Long Lân", 3, 9.0, [0xf0b83a, 0xfff0b8, 0xe08a24, 0xfff6d0], ("batquai", 3.1, 0.35, 0xffe0a0, 0.42), 1, 0, "Vảy rồng thật, mỗi chiếc đều có tên."),
    y("u", "U Minh", 3, 6.0, [0x2fb0a8, 0xa8fff0, 0x48e0d0, 0xc0fff4], ("docvu", 3.2, 0.0, 0x9affea, 0.30), 7, 0, "Nửa ở cõi này, nửa đã qua bên kia."),
    y("huyet", "Huyết Nguyệt", 3, 13.0, [0x5a0c18, 0x9a2028, 0xc81c2c, 0xff5a5a], ("nguyet", 3.0, 0.0, 0xff4a4a, 0.55), 3, 0, "Đêm trăng đỏ chỉ có một, bộ này cũng vậy."),
    y("hai", "Thương Hải", 3, 20.0, [0x1470b4, 0x9fe4f8, 0x1c90d0, 0xe8ffff], ("xoay", 3.2, 0.5, 0x9fe8ff, 0.40), 6, 0, "Cả đại dương thu lại vừa một tấm áo."),
    y("sao", "Tinh Hà", 4, 4.0, [0x2a2070, 0x5038a0, 0x5a3ab8, 0x58c8ff], ("k_xoay", 3.7, 0.25, 0xc0a0ff, 0.55), 1, 0, "Nhìn kỹ sẽ thấy trong đó có người đang nhìn lại."),
    y("cuc", "Cực Quang", 4, 16.0, [0x123450, 0x2f6a88, 0x2fd8a0, 0xb070ff], ("xoay", 3.6, -0.3, 0x70ffc8, 0.42), 1, 0x7affd8, "Dải sáng nơi tận cùng phía bắc chịu theo về."),
    y("ban", "Băng Hỏa", 4, 14.0, [0x6ac8f0, 0xd8f6ff, 0xff7a3a, 0xffc060], ("tuyet", 3.4, -0.35, 0xffc8a0, 0.45), 3, 0, "Hai kẻ thù chung một thân, chưa ai chịu thua ai."),
    y("phuong", "Phượng Hoàng", 4, 19.0, [0xf0541c, 0xffd87a, 0xffa02a, 0xffe890], ("matroi", 3.3, 0.2, 0xffc060, 0.55), 3, 0xffa84a, "Cháy hết một lần rồi mới mặc vừa."),
    y("thai", "Thái Cực", 5, 15.0, [0xf4f4f0, 0x24242c, 0xc8ccd8, 0xffffff], ("thaicuc", 3.5, 0.45, 0xffffff, 0.62), 1, 0, "Đen trắng nối nhau, không đầu không cuối."),
    y("hon", "Hỗn Độn", 5, 11.0, [0x6a34a0, 0xc070ff, 0x40d0e0, 0xffffff], ("k_hon", 3.9, 0.3, 0xffffff, 0.70), 1, 0xc890ff, "Thứ có trước cả trời đất, chưa kịp chọn hình dạng."),
    y("de", "Đế Tôn", 5, 9.0, [0x26212c, 0x544430, 0xf0b83a, 0xffd86a], ("kiemtran", 3.7, 0.4, 0xffe0a0, 0.62), 1, 0, "Áo của kẻ đứng đầu vạn tông."),
    y("khai", "Khai Thiên", 5, 21.0, [0xfff2cc, 0xffffff, 0xffe09a, 0xffffff], ("matroi", 3.8, 0.25, 0xfff0c0, 0.60), 1, 0xfff0c0, "Tia sáng đầu tiên sau khi trời đất tách đôi."),
    y("dem", "Đêm Sứa", 6, 23.0, [0x141638, 0x3a2f78, 0x2a2466, 0xff8ae0], ("ydem", 3.9, 0.18, 0xffffff, 0.85), 1, 0, "Cả một đêm biển mặc vừa lên người. Mấy con sứa bên trong vẫn đang bơi thật."),
    y("guong", "Hồ Trong Gương", 6, 24.0, [0xc8d4e4, 0xffffff, 0xb8c8f0, 0xffffff], ("yguong", 3.8, -0.22, 0xffffff, 0.85), 1, 0, "Mỗi mảnh gương soi một bầu trời khác. Không mảnh nào soi trời hôm nay."),
    y("but", "Nét Bút Đầu Tiên", 6, 25.0, [0x14110e, 0x2c2418, 0x3a2c14, 0xffcf5a], ("ybut", 3.7, 0.12, 0xffe0a0, 0.90), 3, 0, "Trời chấm mực vàng, vẽ thử một con cá. Nét đầu tiên ấy là bộ này."),
    y("ngu", "Vạn Ngư Triều Tông", 6, 26.0, [0x0c4a5a, 0x2a90a0, 0x1a6a7c, 0xffb040], ("yngu", 4.1, 0.24, 0xffffff, 0.95), 6, 0xffd080, "Một vạn con cá bơi trên mình một con cá. Chúng chọn nó làm nhà."),
];
/// số thứ tự của bộ mã k
pub fn tim(k: &str) -> Option<usize> { if k.is_empty() { None } else { SY.iter().position(|s| s.k == k) } }
/// đổi màu, chất liệu của con cá theo bộ đang mặc
pub fn mac(l: &mut Look, j: usize) { let s = &SY[j]; let c = |i: usize| Color::from_hex(s.c[i]); l.a = c(0); l.b = c(1); l.f = c(2); l.k = c(3); l.m.clear(); l.fm.clear(); l.p = String::new(); l.sk = j as u8 + 1; }
fn rn(s: f32, i: usize) -> f32 { let v = (s * 12.9898 + i as f32 * 78.233).sin() * 43758.547; v - v.floor() }

impl Gfx {
    /// vòng sáng, cánh vẽ sau lưng cá mặc bộ j. size: nửa thân
    pub fn y_sau(&self, j: usize, x: f32, y: f32, size: f32, face: f32, t: f32, dim: f32) {
        let s = &SY[j]; if self.fx.is_none() || dim < 0.35 || size * self.s < 24.0 { return; } let b = Color::from_hex(BAC[s.b].2); let (sp, co, qu, m, a) = s.v; let m = Color::from_hex(if sp.is_empty() { s.c[2] } else { m });
        if s.b >= 1 { self.fx_quang(x, y, size * (1.55 + 0.16 * s.b as f32) * (1.0 + 0.03 * (t * 2.0).sin()), alpha(mix(m, b, 0.25), (0.16 + 0.055 * s.b as f32) * dim)); }
        if !sp.is_empty() { let h = size * co * (1.0 + 0.025 * (t * 1.6).sin()); self.chieu(sp, Dat { g: t * qu, c: alpha(m, a * dim), sang: 0.10, ..Dat::moi(vec2(x, y - size * 0.05), h, m, m) }); }
        if s.canh != 0 { let c = Color::from_hex(s.canh); let vo = (t * 3.2).sin(); let h = size * 1.75 * (1.0 + 0.08 * vo); self.chieu("canh", Dat { z: vec2(h * 1.05 * (0.94 + 0.10 * vo), h), c: alpha(c, 0.92 * dim), sang: 0.10, lat: if face < 0.0 { -1.0 } else { 1.0 }, g: -0.10 * face.signum(), ..Dat::moi(vec2(x - size * 0.10 * face, y - size * 0.62), h, c, c) }); }
    }
    /// hạt bay quanh cá mặc bộ j, vẽ trước thân
    pub fn y_truoc(&self, j: usize, x: f32, y: f32, size: f32, t: f32, dim: f32) {
        let s = &SY[j]; if self.fx.is_none() || dim < 0.35 || s.h == 0 || size * self.s < 20.0 { return; } let k = Color::from_hex(s.c[3]); let n = 4 + 2 * s.b;
        for i in 0..n {
            let z = i as f32; let u = (t * (0.22 + 0.16 * rn(z, 1)) + rn(z, 2)).fract(); let a = (u * PI).sin() * dim; let (px, w) = (rn(z, 3) * 2.0 - 1.0, 0.6 + 0.8 * rn(z, 4));
            match s.h {
                1 => { let g = z * 2.4 + t * 0.25; let r = size * (0.75 + 0.75 * rn(z, 5)); self.fx_star(x + g.cos() * r, y + g.sin() * r * 0.62, size * 0.20 * w * (0.5 + 0.5 * (t * 3.0 + z * 1.7).sin().abs()), alpha(k, a)); }
                2 => self.fx_star(x + (px + 0.12 * (t * 1.3 + z).sin()) * size * 1.15, y - size * 0.75 + u * size * 1.6, size * 0.13 * w, alpha(WHITE, a * 0.9)),
                3 => self.fx_star(x + (px * 0.95 + 0.10 * (t * 2.2 + z).sin()) * size, y + size * 0.45 - u * size * 1.6, size * 0.16 * w, alpha(mix(hex("#ff7a2a"), k, u), a)),
                4 => { let (qx, qy) = (x + (px + 0.25 * u) * size * 1.1, y - size * 0.7 + u * size * 1.6); let g = t * 1.8 + z; let d = vec2(g.cos(), g.sin()) * size * 0.10 * w; let nn = vec2(-d.y, d.x) * (0.25 + 0.4 * (g * 1.3).sin().abs()); let c = Color::new(1.0, 0.72, 0.82, a); let p = vec2(qx, qy); self.tri(p - d, p + nn, p + d, c); self.tri(p - d, p - nn, p + d, alpha(mix(c, WHITE, 0.4), a)); }
                5 => { let q = (t * 2.3 + z * 0.73).fract(); if q < 0.28 { let b = (t * 2.3 + z * 0.73).floor() + z * 9.0; let g = rn(b, 1) * 6.283; let p = vec2(x + g.cos() * size * 0.55, y + g.sin() * size * 0.30); let e = p + vec2(rn(b, 2) - 0.5, rn(b, 3) - 0.5) * size * 1.3; self.fx_bolt(p, e, size * 0.13, k, b % 37.0, (1.0 - q / 0.28) * dim); } }
                6 => { let p = vec2(x + (px + 0.08 * (t * 2.0 + z).sin()) * size, y + size * 0.5 - u * size * 1.7); let r = size * 0.055 * w * (0.6 + u); self.vong_nho(p.x, p.y, r, alpha(WHITE, 0.75 * a)); }
                _ => { let p = vec2(x + px * size * 0.9 + 0.15 * size * (t + z).sin(), y + size * 0.30 - u * size * 0.95); let c = Color::from_hex(s.c[2]); self.fx_suong(p.x, p.y, size * 0.34 * (0.6 + u), size * 0.22 * (0.6 + u), alpha(c, 0.16 * a)); }
            }
        }
    }
    fn vong_nho(&self, x: f32, y: f32, r: f32, c: Color) { let s = self.s; draw_poly_lines(x * s, y * s, 18, r * s, 0.0, (r * 0.28).max(0.7) * s, c); }
}

/// giá may một bộ theo bậc, tính bằng Thiên Ti; thêu thêm một sao tốn nửa giá, mỗi sao thêm 5% phần cộng, tối đa năm sao
pub const GIA: [f64; 7] = [8.0, 25.0, 60.0, 120.0, 200.0, 350.0, 500.0];
pub const SAO: u8 = 5;
/// phần trăm cộng vào mọi chỉ số trận của bộ j có n sao
pub fn cong(j: usize, sao: u8) -> f64 { BAC[SY[j].b].1 * (1.0 + 0.05 * sao.min(SAO) as f64) }
/// thưởng đeo đủ bộ pháp bảo: từ ba món cùng bậc trở lên tính theo món kém nhất trong ba món tốt nhất, đủ sáu món tính theo món kém nhất. Trả về phần trăm
pub fn du_bo(f: &Fish) -> (f64, usize, usize) { let mut r: Vec<usize> = f.eq.values().map(|e| e.r).collect(); r.sort_by(|a, b| b.cmp(a)); if r.len() >= 6 { (5.0 + r[5] as f64, 6, r[5]) } else if r.len() >= 3 { (2.0 + 0.5 * r[2] as f64, 3, r[2]) } else { (0.0, r.len(), 0) } }
/// hệ số chung từ thiên y và bộ pháp bảo
pub fn he_so(f: &Fish) -> f64 { (1.0 + tim(&f.ao).map_or(0.0, |j| cong(j, f.aos)) / 100.0) * (1.0 + du_bo(f).0 / 100.0) }

/// Thiên Ti nhận khi xong chương i (tính từ 0): boss thế giới gấp đôi boss khu vực
pub fn ti_chuong(i: usize) -> f64 { if crate::chuong::la_tg(i) { 12.0 } else { 6.0 } }
impl State {
    /// điều kiện may bộ j: câu ghi, đã đạt chưa. Bộ bậc thấp chỉ cần đủ Thiên Ti
    pub fn sy_dk(&self, j: usize) -> (String, bool) {
        let an = |b: u32| self.fish.iter().any(|f| f.ka >> b & 1 == 1); let ch = |n: u32| (format!("Qua chương {} ({}/{})", n, self.ch.min(n), n), self.ch >= n); let st = |k: &str| self.st.get(k).copied().unwrap_or(0.0);
        match SY[j].k {
            "bang" => ("Có cá mang Băng ấn".into(), an(3)), "lua" => ("Có cá mang Hỏa ấn".into(), an(1)), "loi" => ("Có cá mang Lôi ấn".into(), an(0)), "kinh" => ("Có cá mang Ngũ hành ấn".into(), an(7)),
            "long" => ch(10), "u" => ("Có cá mang Tâm ấn".into(), an(6)), "huyet" => ("Có cá mang Liên ấn".into(), an(8)), "hai" => ch(11),
            "sao" => (format!("Lên tầng 400 Thí Luyện Tháp ({}/400)", (self.nv_v("th") as u32).min(400)), self.nv_v("th") >= 400.0), "cuc" => (format!("Vượt 170 cửa ải ({}/170)", self.ai.min(170)), self.ai >= 170), "ban" => ("Một con mang cả Băng ấn và Hỏa ấn, qua chương 16".into(), self.ch >= 16 && self.fish.iter().any(|f| f.ka >> 3 & 1 == 1 && f.ka >> 1 & 1 == 1)), "phuong" => (format!("Đánh Boss thế giới 20 lượt ({}/20)", (st("tg") as u32).min(20)), st("tg") >= 20.0),
            "thai" => (format!("Có cá đạt {}", loaikiep::AN_DU.0), self.fish.iter().any(|f| loaikiep::an_du(f.ka))), "hon" => ("Có cá mang Hỗn độn ấn".into(), an(14)), "de" => ("Đứng hạng 1 Vạn Tông Bảng".into(), self.nhat()), "khai" => ch(25), "dem" => ("Có chí bảo Áo Đêm Không Trăng".into(), self.dq_co(3)), "guong" => ("Có chí bảo Nửa Mảnh Gương Hồ".into(), self.dq_co(5)), "but" => ("Có chí bảo Vảy Ngược".into(), self.dq_co(0)), "ngu" => { let n = (0..6).filter(|&i| self.dq_co(i)).count(); (format!("Gom đủ sáu chí bảo ({n}/6)"), n >= 6) }
            _ => (String::new(), true),
        }
    }
    /// ai đang mặc bộ mã k
    pub fn sy_ai(&self, k: &str) -> Option<usize> { self.fish.iter().position(|f| f.ao == k) }
    /// đáng nhắc: may được ngay một bộ bậc cao hơn mọi bộ đang có, hay con thứ i chưa mặc gì mà tủ còn bộ chưa ai mặc
    pub fn sy_bao(&self, i: usize) -> bool {
        let cao = self.sy.keys().filter_map(|k| tim(k)).map(|j| SY[j].b + 1).max().unwrap_or(0);
        self.fish[i].ao.is_empty() && self.sy.keys().any(|k| self.sy_ai(k).is_none()) || (0..SY.len()).any(|j| SY[j].b + 1 > cao && self.ti >= GIA[SY[j].b] && self.sy_dk(j).1)
    }
    pub fn sy_mua(&mut self, j: usize) -> bool { let s = &SY[j]; if self.sy.contains_key(s.k) || self.ti < GIA[s.b] || !self.sy_dk(j).1 { return false; } self.ti -= GIA[s.b]; self.sy.insert(s.k.into(), 0); self.st_add("may", 1.0); true }
    /// mặc bộ j cho con thứ i; con đang mặc thì phải cởi ra
    pub fn sy_mac(&mut self, i: usize, j: usize) -> bool { let k = SY[j].k; let Some(&sao) = self.sy.get(k) else { return false }; if let Some(c) = self.sy_ai(k) { self.fish[c].ao.clear(); self.fish[c].aos = 0; } let f = &mut self.fish[i]; f.ao = k.into(); f.aos = sao; true }
    pub fn sy_coi(&mut self, i: usize) { let f = &mut self.fish[i]; f.ao.clear(); f.aos = 0; }
    pub fn sy_gia_sao(j: usize) -> f64 { (GIA[SY[j].b] * 0.5).ceil() }
    pub fn sy_theu(&mut self, j: usize) -> bool { let k = SY[j].k; let g = State::sy_gia_sao(j); let Some(s) = self.sy.get(k).copied() else { return false }; if s >= SAO || self.ti < g { return false; } self.ti -= g; self.sy.insert(k.into(), s + 1); if let Some(c) = self.sy_ai(k) { self.fish[c].aos = s + 1; } true }
    /// bộ mạnh nhất đang rảnh hoặc đang ở trên con i
    pub fn sy_nhat(&self, i: usize) -> Option<usize> { (0..SY.len()).filter(|&j| self.sy.contains_key(SY[j].k) && self.sy_ai(SY[j].k).map_or(true, |c| c == i)).max_by(|&a, &b| cong(a, self.sy[SY[a].k]).partial_cmp(&cong(b, self.sy[SY[b].k])).unwrap()) }
    /// nhận Thiên Ti từ boss khu vực, có hạn mỗi ngày
    pub fn ti_boss(&mut self) -> bool { let d = crate::extras::today(); if self.tid.d != d { self.tid = crate::final_::Evd { d, n: 0 }; } if self.tid.n >= 5 || r() > 0.55 { return false; } self.tid.n += 1; self.ti += 1.0; true }
    /// lúc nạp bản lưu: tặng một bộ mặc thử và bù Thiên Ti của những chương đã qua, sửa bộ mặc sai (mặc bộ chưa có, hai con cùng mặc một bộ)
    pub fn sy_chuan(&mut self) {
        if !self.fish.is_empty() && !self.sy.contains_key("cham") { self.sy.insert("cham".into(), 0); self.ti += (0..self.ch as usize).map(ti_chuong).sum::<f64>(); }
        let mut thay: Vec<String> = vec![]; for i in 0..self.fish.len() { let k = self.fish[i].ao.clone(); if k.is_empty() { continue; } match self.sy.get(&k) { Some(&s) if !thay.contains(&k) => { self.fish[i].aos = s; thay.push(k); } _ => { self.fish[i].ao.clear(); self.fish[i].aos = 0; } } }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn thien_y_dung_luat() {
        for w in SY.windows(2) { assert!(w[0].b <= w[1].b); } for b in 0..7 { assert_eq!(SY.iter().filter(|s| s.b == b).count(), 4); } let mut k: Vec<&str> = SY.iter().map(|s| s.k).collect(); k.sort(); k.dedup(); assert_eq!(k.len(), 28); for s in SY.iter() { assert!(s.v.0.is_empty() || crate::hinh::o(s.v.0).is_some(), "thiếu tranh {} của {}", s.v.0, s.n); }
        let mut s = State::default(); for n in ["a", "b"] { let mut f = Fish::new("koi"); f.id = n.into(); f.s = vec![60.0; 6]; s.fish.push(f); } s.ti = 100.0; let j = tim("ngoc").unwrap();
        // chưa có thì không mặc được; may rồi mặc thì đúng phần trăm; mặc cho con khác thì con cũ cởi ra
        assert!(!s.sy_mac(0, j)); assert!(s.sy_mua(j)); assert!(!s.sy_mua(j)); assert_eq!(s.ti, 75.0); let b0 = s.fish[0].bst(); assert!(s.sy_mac(0, j)); let b1 = s.fish[0].bst(); for k in 0..4 { assert!((b1[k] / b0[k] - 1.06).abs() < 1e-9); } assert!(s.sy_mac(1, j)); assert!(s.fish[0].ao.is_empty() && s.fish[1].ao == "ngoc"); assert_eq!(s.fish[0].bst(), b0);
        // thêu sao cập nhật ngay cho con đang mặc, tối đa năm sao
        s.ti = 3000.0; for n in 1..=5 { assert!(s.sy_theu(j)); assert_eq!(s.fish[1].aos, n); } assert!(!s.sy_theu(j)); assert!((cong(j, 5) - 7.5).abs() < 1e-9);
        // bộ khó thì phải đạt điều kiện
        let l = tim("lua").unwrap(); s.fish[0].ka = 0; s.fish[1].ka = 0; assert!(!s.sy_mua(l)); s.fish[0].ka = 2; assert!(s.sy_mua(l)); let kh = tim("khai").unwrap(); assert!(!s.sy_mua(kh)); s.ch = 25; assert!(s.sy_mua(kh)); for j in 0..28 { let (c, _) = s.sy_dk(j); assert_eq!(c.is_empty(), SY[j].b < 2, "{}", SY[j].n); }
        // chấm nhắc: có bộ chưa ai mặc, hoặc may được bộ bậc cao hơn mọi bộ đang có; ngoài ra thì im
        { let mut b = State::default(); b.fish.push(Fish::new("koi")); assert!(!b.sy_bao(0)); b.ti = 8.0; assert!(b.sy_bao(0)); b.sy.insert("cham".into(), 0); b.ti = 0.0; assert!(b.sy_bao(0)); b.sy_mac(0, tim("cham").unwrap()); assert!(!b.sy_bao(0)); b.ti = 24.0; assert!(!b.sy_bao(0)); b.ti = 25.0; assert!(b.sy_bao(0)); }
        // bản lưu cũ
        let mut t = State::default(); t.fish.push(Fish::new("koi")); t.ch = 3; t.of.insert("no".into(), 1); t.fish[0].o = "no".into(); t.fish[0].ao = "khai".into(); t.sy_chuan(); assert_eq!(t.ti, 18.0); t.sy_chuan(); assert_eq!(t.ti, 18.0); assert!(t.sy.contains_key("cham") && t.of.contains_key("no") && t.fish[0].o == "no" && t.fish[0].ao.is_empty());
    }
    #[test]
    fn du_bo_phap_bao() {
        let mut f = Fish::new("koi"); f.s = vec![60.0; 6]; let e = |i: usize, r: usize| Equip { i, r, v: 10.0, p: 0, ..Default::default() }; assert_eq!(du_bo(&f).0, 0.0); for i in 0..2 { f.eq.insert(i.to_string(), e(i, 3)); } assert_eq!(du_bo(&f).0, 0.0); f.eq.insert("3".into(), e(3, 1)); assert_eq!(du_bo(&f), (2.5, 3, 1)); f.eq.insert("4".into(), e(4, 3)); assert_eq!(du_bo(&f), (3.5, 3, 3)); f.eq.insert("5".into(), e(5, 2)); f.eq.insert("2".into(), e(2, 4)); assert_eq!(du_bo(&f), (6.0, 6, 1));
        // sáu món cộng đúng sáu chỉ số
        let mut g = Fish::new("koi"); g.s = vec![60.0; 6]; for i in 0..6 { let k = EQS[i]; let a = g.sv(k); g.eq.insert(i.to_string(), e(i, 0)); assert_eq!(g.sv(k), a + 10.0, "{}", EQN[i]); }
    }
}
