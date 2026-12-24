// Bản đồ tông môn: màn Hoạt động dạng núi có các lầu, chạm lầu để mở tính năng. Tranh vẽ bằng tools/nhan_dang/nui.py (nui.png, nui_bang.rs).
use super::*;
use crate::da;
use crate::nui_bang::T;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;

/// một lầu: tên, tâm x, chân y, tranh (nui.py), cỡ, các tính năng bên trong
pub struct Lau { pub n: &'static str, pub x: f32, pub y: f32, pub t: &'static str, pub k: f32, pub it: &'static [&'static str] }
pub const MW: f32 = 366.0;
pub const MH: f32 = 1040.0;
const fn l(n: &'static str, t: &'static str, x: f32, y: f32, k: f32, it: &'static [&'static str]) -> Lau { Lau { n, x, y, t, k, it } }
pub const LAU: [Lau; 16] = [
    l("Phi Thăng Đài", "l_phi", 183.0, 200.0, 0.84, &["Phi Thăng Bảng"]),
    l("Tàng Kinh Các", "l_tang", 74.0, 342.0, 0.90, &["Cảnh giới", "Nghiên cứu", "Đồ giám"]),
    l("Đế Bá Điện", "l_deba", 290.0, 340.0, 0.90, &["Đế Bá", "Thủy quân", "Chinh phạt", "Kỳ ngộ"]),
    l("Chính Điện", "l_chinh", 183.0, 480.0, 0.94, &["Vạn Tông Bảng", "Nhiệm vụ", "Thành tựu", "Thỉnh cầu"]),
    l("Luyện Đan Phòng", "l_dan", 62.0, 486.0, 0.88, &["Đan phòng"]),
    l("Thí Luyện Tháp", "l_thap", 308.0, 494.0, 0.92, &["Thí Luyện Tháp", "Vượt ải", "Bảng chiến lực"]),
    l("Luyện Khí Các", "l_khi", 183.0, 614.0, 0.90, &["Rèn pháp bảo", "Kho pháp bảo", "Túi đồ"]),
    l("Dược Viên", "l_vuon", 62.0, 624.0, 0.86, &["Dược viên"]),
    l("Động Phủ", "l_dong", 306.0, 626.0, 0.90, &["Động phủ", "Trợ thủ", "Nền bể"]),
    l("Thương Hội", "l_thuong", 62.0, 750.0, 0.88, &["Thương hội", "Khu chợ"]),
    l("Hội Tiên Đài", "l_hoi", 183.0, 744.0, 0.90, &["Sự kiện", "Đèn thần", "Đua cá", "Vòng quay"]),
    l("Tiền Trang", "l_tien", 306.0, 752.0, 0.90, &["Tiền trang"]),
    l("Lịch Luyện", "l_cong", 183.0, 872.0, 0.90, &["Lịch luyện", "Bí cảnh", "Boss thế giới", "Thám hiểm"]),
    l("Linh Tuyền", "l_tuyen", 64.0, 920.0, 0.88, &["Linh Tuyền"]),
    l("Khoáng Mạch", "l_mo", 306.0, 888.0, 0.92, &["Đào khoáng"]),
    l("Linh Trì", "", 183.0, 990.0, 1.0, &[]),
];
fn tranh_lau(t: &str) -> Option<&'static [f32; 6]> { T.iter().find(|p| p.0 == t).map(|p| &p.1) }
/// vùng chạm của một lầu, tính từ gốc bản đồ
fn vung(l: &Lau) -> Rect { match tranh_lau(l.t) { Some(q) => { let (w, h) = (q[4] * l.k * 0.92, (q[5] - 14.0) * l.k); Rect::new(l.x - w / 2.0, l.y - h, w, h + 24.0) } None => Rect::new(l.x - 52.0, l.y - 62.0, 104.0, 84.0) } }

/// màu trời theo giờ Việt Nam: (trên, dưới, độ tối 0..1)
fn sky(h: f32) -> (Color, Color, f32) {
    const P: [(f32, &str, &str, f32); 9] = [(0.0, "#141c44", "#33457c", 1.0), (4.5, "#141c44", "#33457c", 1.0), (6.0, "#7a9cd0", "#ffc9a4", 0.35), (7.5, "#7cc2ea", "#d3eef6", 0.0), (16.0, "#7cc2ea", "#d3eef6", 0.0), (17.5, "#7f9fd0", "#ffcf94", 0.2), (18.5, "#54508c", "#f08a62", 0.5), (19.6, "#141c44", "#33457c", 1.0), (24.0, "#141c44", "#33457c", 1.0)];
    for i in 0..8 { let (a, b) = (P[i], P[i + 1]); if h >= a.0 && h < b.0 { let k = (h - a.0) / (b.0 - a.0); return (mix(hex(a.1), hex(b.1), k), mix(hex(a.2), hex(b.2), k), a.3 + (b.3 - a.3) * k); } }
    (hex("#141c44"), hex("#33457c"), 1.0)
}
pub fn hour() -> f32 { if let Ok(v) = std::env::var("NGU_HOUR") { return v.parse().unwrap_or(12.0); } ((now_ms() / 1000.0 + 7.0 * 3600.0).rem_euclid(86400.0) / 3600.0) as f32 }

impl Gfx {
    /// một ô của ảnh bản đồ (nui.png) vẽ vào khung x, y, w, h (w âm là lật ngang); xam 1 là đang khóa, dem: cửa sổ sáng đèn
    fn nui(&self, q: &[f32], x: f32, y: f32, w: f32, h: f32, c: Color, xam: f32, dem: f32) {
        if self.fx.is_none() { self.hop(x, y + h * 0.4, w, h * 0.55, da::THE, mix(c, Color::from_hex(0x8a5a3a), 0.6), mix(c, Color::from_hex(0x4a2c1c), 0.6)); return; }
        let s = self.s; let (u0, v0, u1, v1) = (q[0] / 2048.0, q[1] / 3072.0, (q[0] + q[2]) / 2048.0, (q[1] + q[3]) / 3072.0); let n = vec4(crate::fx::NUI, 0.0, xam, dem); let v = |px: f32, py: f32, u: f32, w: f32| crate::fx::vx(vec2(px * s, py * s), u, w, c, n);
        draw_mesh(&Mesh { vertices: vec![v(x, y, u0, v0), v(x + w, y, u1, v0), v(x + w, y + h, u1, v1), v(x, y + h, u0, v1)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }
    /// tranh rời đặt theo tâm (mây, hạc, mặt trời, mặt trăng)
    pub fn nui_giua(&self, ten: &str, x: f32, y: f32, k: f32, c: Color) { if let Some(q) = tranh_lau(ten) { let (w, h) = (q[4] * k, q[5] * k); self.nui(q, x - w / 2.0, y - h / 2.0, w, h, c, 0.0, 0.0); } }
}
/// chỗ đèn đá (nui.py: DEN_DA)
const DEN_DA: [(f32, f32); 8] = [(156.0, 500.0), (210.0, 500.0), (156.0, 634.0), (210.0, 634.0), (156.0, 762.0), (210.0, 762.0), (158.0, 898.0), (208.0, 898.0)];

/// vẽ trọn bản đồ; st: trạng thái từng lầu (khóa, có việc, đang chạm); ca: vài đệ tử bơi trong hồ; bien: kèm biển tên, ổ khóa, dấu chấm than
fn draw(g: &Gfx, t: f32, o: eg::Pos2, st: &[(bool, bool, bool)], ca: &[(String, Look)], bien: bool) {
    let (s0, s1, _) = sky(hour()); let (n, rang) = nen::gio_sang(hour()); let (ox, oy) = (o.x, o.y); let s = g.s; let mau = mix(mix(WHITE, Color::new(0.36, 0.46, 0.84, 1.0), n), Color::new(1.0, 0.80, 0.72, 1.0), rang * 0.55);
    let v = |px: f32, py: f32, c: Color| Vertex::new((ox + px) * s, (oy + py) * s, 0.0, 0.0, 0.0, c); draw_mesh(&Mesh { vertices: vec![v(0.0, 0.0, s0), v(MW, 0.0, s0), v(MW, 372.0, s1), v(0.0, 372.0, s1)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    if n > 0.3 { let a = (n - 0.3) / 0.7; for i in 0..46 { let k = i as f32; g.fx_star(ox + (k * 97.3) % MW, oy + (k * 53.7) % 210.0, 3.5 + 4.0 * (k * 0.37).fract(), Color::new(1.0, 1.0, 0.92, a * (0.55 + 0.40 * (t * 1.5 + k).sin()))); } g.fx_quang(ox + 312.0, oy + 54.0, 120.0, Color::new(0.45, 0.60, 1.0, 0.40 * a)); g.nui_giua("m_dem", ox + 312.0, oy + 54.0, 1.0, alpha(WHITE, a)); }
    if n < 0.7 { let a = 1.0 - n / 0.7; let c = mix(Color::new(1.0, 0.95, 0.70, 1.0), Color::new(1.0, 0.70, 0.42, 1.0), rang); g.fx_suong(ox + 312.0, oy + 54.0, 190.0, 170.0, alpha(mix(c, WHITE, 0.35), 0.85 * a)); g.nui_giua("m_ngay", ox + 312.0, oy + 54.0, 1.1, alpha(mix(WHITE, c, rang), a)); }
    let wrap = |x: f32| (x + 80.0).rem_euclid(MW + 160.0) - 80.0; let mm = mix(mix(WHITE, s1, 0.10), Color::new(0.40, 0.48, 0.80, 1.0), n * 0.85);
    for (ten, x, y, v, k, a) in [("m_may2", 190.0f32, 34.0f32, 4.0f32, 0.62f32, 0.75f32), ("m_may1", 40.0, 72.0, 3.0, 0.92, 0.95), ("m_may2", 250.0, 118.0, 2.2, 0.88, 0.90)] { g.nui_giua(ten, ox + wrap(x + t * v), oy + y + (t * 0.5 + x).sin() * 1.6, k, alpha(mm, a)); }
    // nền: nửa trên (núi xa) về đêm tối dần lên cao, nửa dưới một màu
    { let q = &crate::nui_bang::NEN; let cat = 372.0f32; let c0 = mix(mau, Color::new(0.16, 0.20, 0.42, 1.0), n * 0.85); let (u0, u1) = (q[0] / 2048.0, (q[0] + q[2]) / 2048.0); let vy = |y: f32| (q[1] + q[3] * y / MH) / 3072.0; let m = vec4(crate::fx::NUI, 0.0, 0.0, 0.0); let v = |px: f32, py: f32, u: f32, c: Color| crate::fx::vx(vec2(ox + px, oy + py) * s, u, vy(py), c, m);
      if g.fx.is_some() { draw_mesh(&Mesh { vertices: vec![v(0.0, 0.0, u0, c0), v(MW, 0.0, u1, c0), v(0.0, cat, u0, mau), v(MW, cat, u1, mau), v(0.0, MH, u0, mau), v(MW, MH, u1, mau)], indices: vec![0, 1, 2, 2, 1, 3, 2, 3, 4, 4, 3, 5], texture: None }); } else { g.rect(ox, oy + cat, MW, MH - cat, mix(Color::from_hex(0x6fb868), BLACK, 0.5 * n)); } }
    // hạc bay trước núi
    for i in 0..3 { let z = i as f32; let x = ox + wrap(t * 15.0 + z * 34.0); let y = oy + 128.0 - z * 14.0 + (t * 0.8 + z).sin() * 5.0; g.nui_giua(if (t * 1.5 + z * 0.37).fract() < 0.5 { "m_hac1" } else { "m_hac2" }, x, y, 0.46 - z * 0.05, mix(WHITE, mau, 0.7)); }
    // thác, tia nước của tượng, sóng hồ
    for (x, y0, y1, w) in [(116.0f32, 250.0f32, 300.0f32, 7.0f32), (254.0, 248.0, 298.0, 6.0)] { for i in 0..9 { let k = i as f32; let q = (t * 0.75 + k * 0.111).fract(); let px = ox + x + ((k * 0.618).fract() - 0.5) * 2.0 * w * (0.8 + 0.4 * q); let y = oy + y0 + q * (y1 - y0 - 14.0); g.line(px, y, px, y + 14.0, 1.6, alpha(mau, 0.85)); } for i in 0..4 { let k = i as f32; let q = (t * 0.5 + k * 0.25).fract(); g.fx_suong(ox + x + (k - 1.5) * 6.0, oy + y1 + 2.0 - q * 8.0, 11.0 + 9.0 * q, 8.0 + 5.0 * q, alpha(mix(WHITE, mau, 0.6), 0.85 * (1.0 - q))); } }
    for (i, d) in [-1.0f32, -0.55, 0.55, 1.0].iter().enumerate() { for j in 0..5 { let q = (t * 0.7 + j as f32 * 0.2 + i as f32 * 0.07).fract(); let x = ox + 183.0 + d * 27.0 * q; let y = oy + 938.0 - 30.0 * (q * 3.14).sin() + 40.0 * q * q; g.fx_star(x, y, 5.5, Color::new(0.85, 0.98, 1.0, 0.9 * (1.0 - q * 0.6))); } }
    for i in 0..10 { let k = i as f32; let q = (t * 0.22 + k * 0.1).fract(); let x = ox + (k * 41.0 + 12.0) % (MW - 40.0); let y = oy + 950.0 + (k * 37.0) % 80.0; g.line(x, y, x + 10.0 + 16.0 * q, y, 1.3, Color::new(0.92, 1.0, 1.0, 0.5 * (q * 3.14).sin())); }
    // đệ tử bơi trong hồ, quanh bệ đá
    for (i, (k, lk)) in ca.iter().enumerate() { let z = i as f32; let a = t * (0.16 + 0.03 * z) * if i % 2 == 0 { 1.0 } else { -1.0 } + z * 1.5; let (x, y) = (183.0 + a.cos() * (96.0 + 14.0 * z), 992.0 + a.sin() * (20.0 + 3.0 * z)); g.fish(k, lk, ox + x, oy + y, 8.5 + 1.8 * a.sin(), if (-a.sin() * if i % 2 == 0 { 1.0 } else { -1.0 }) > 0.0 { 1.0 } else { -1.0 }, t * 2.0 + z, 0.0, 0.95 - 0.25 * n); }
    if n > 0.15 { g.fx_quang(ox + 183.0, oy + 954.0, 58.0, Color::new(1.0, 0.72, 0.30, 0.55 * n)); }
    // đèn đá
    if n > 0.15 { for (i, &(x, y)) in DEN_DA.iter().enumerate() { let q = 0.85 + 0.15 * (t * 2.2 + i as f32 * 1.9).sin(); g.fx_quang(ox + x, oy + y - 16.0, 34.0, Color::new(1.0, 0.68, 0.30, 0.80 * n * q)); g.ell(ox + x, oy + y - 16.0, 2.4, 2.9, 0.0, Color::new(1.0, 0.90, 0.60, n)); } }
    for (l, st) in LAU.iter().zip(st) {
        let (khoa, viec, cham) = *st; let (x, y) = (ox + l.x, oy + l.y + if cham { 2.0 } else { 0.0 }); let q = tranh_lau(l.t); let (w, h) = q.map_or((104.0, 70.0), |q| (q[4] * l.k, q[5] * l.k));
        if viec && !khoa { g.fx_quang(x, y - h * 0.42, w * (0.86 + 0.05 * (t * 2.6).sin()), Color::new(1.0, 0.84, 0.40, 0.55)); }
        if let Some(q) = q { g.ell(x, y + 1.0, w * 0.44, 5.5, 0.0, Color::new(0.02, 0.06, 0.05, 0.30)); let c = if cham { mix(mau, WHITE, 0.4) } else if khoa { mix(mau, WHITE, 0.25) } else { mau }; if l.t == "l_phi" && !khoa { g.fx_pillar(x, y - 262.0, y - 18.0, 26.0, Color::new(1.0, 0.82, 0.40, 0.20 + 0.12 * n), Color::new(1.0, 0.96, 0.80, 1.0)); } g.nui(q, x - w / 2.0, y - h + 11.0 * l.k, w, h, c, if khoa { 0.92 } else { 0.0 }, if khoa { 0.0 } else { n.max(rang * 0.6) });
            if n > 0.15 && !khoa { g.fx_quang(x, y - h * 0.26, w * 0.62, Color::new(1.0, 0.62, 0.26, 0.34 * n)); } }
        match l.t { // chi tiết động
            "l_dan" if !khoa => for i in 0..4 { let u = (t * 0.20 + i as f32 * 0.25).fract(); g.nui_giua("m_may2", x + 32.0 * l.k + (u * 5.0 + i as f32).sin() * 4.0, y - 66.0 - u * 40.0, 0.07 + 0.22 * u, alpha(mix(Color::new(0.95, 0.90, 1.0, 1.0), mau, 0.7), 0.95 * (1.0 - u))); },
            "l_khi" if !khoa => { for i in 0..3 { let u = (t * 0.24 + i as f32 * 0.33).fract(); g.nui_giua("m_may2", x + 30.0 + (u * 4.0 + i as f32).sin() * 3.0, y - 92.0 - u * 34.0, 0.07 + 0.20 * u, alpha(mix(Color::new(0.62, 0.62, 0.68, 1.0), mau, 0.5), 0.95 * (1.0 - u))); } let u = (t * 1.1).fract(); for i in 0..5 { let a = -2.6 + i as f32 * 0.5; g.fx_star(x - 34.0 + a.cos() * 18.0 * u, y - 15.0 + a.sin() * 18.0 * u + 12.0 * u * u, 7.0 * (1.0 - u), Color::new(1.0, 0.80, 0.35, 1.0)); } }
            "l_cong" if !khoa => { g.fx_vortex(x, y - 27.0, 17.0, 1.35, Color::new(0.55, 0.80, 1.0, 0.65), WHITE, 0.7); }
            "l_dong" if !khoa => g.fx_quang(x, y - 20.0, 32.0, Color::new(0.45, 1.0, 0.86, 0.35 + 0.18 * (t * 1.8).sin())),
            "l_mo" if !khoa => for (i, (dx, dy)) in [(-38.0f32, -20.0f32), (-30.0, -10.0), (26.0, -56.0), (42.0, -36.0), (40.0, -20.0)].iter().enumerate() { let q = (t * 1.5 + i as f32 * 1.7).sin(); if q > 0.2 { g.fx_star(x + dx, y + dy, 17.0 * (q - 0.2), Color::new(0.80, 0.96, 1.0, 1.0)); } },
            _ => {}
        }
        if !bien { continue; } // biển tên
        let tw = g.tw(l.n, 12.5) + 20.0; let bx = x.clamp(ox + 3.0 + tw / 2.0, ox + MW - 3.0 - tw / 2.0); g.hop(bx - tw / 2.0, y + 4.0, tw, 21.0, da::VANG, if khoa { Color::from_hex(0x3a4046) } else { Color::from_hex(0x6a2418) }, if khoa { Color::from_hex(0x23282c) } else { Color::from_hex(0x34100c) }); g.text_c(l.n, bx, y + 19.0, 12.5, if khoa { Color::from_hex(0xb4bcc2) } else { Color::from_hex(0xffe6ae) });
        if khoa { g.bt("u_khoa", x, y - h * 0.36, 36.0, 1.0, 0.0); } else if viec { g.bt("u_canh", x + w * 0.40, y - h * 0.62 + (t * 3.4).sin() * 2.4, 27.0, 1.0, 0.0); }
    }
    // cánh hoa ban ngày, đom đóm ban đêm
    if n < 0.6 { for i in 0..12 { let k = i as f32; let q = (t * 0.05 * (0.8 + (k * 0.37).fract()) + k * 0.0833).fract(); let x = ox + (k * 71.0 + t * 7.0 + (t * 0.9 + k).sin() * 14.0).rem_euclid(MW); let y = oy + 330.0 + q * 600.0; let a = t * 1.7 + k; let d = vec2(a.cos(), a.sin()) * 3.6; let m = vec2(-d.y, d.x) * 0.5; let p = vec2(x, y); g.tri(p - d, p + m, p + d, Color::new(1.0, 0.72, 0.84, 0.95 * (1.0 - n) * (q * 3.14).sin())); } }
    if n > 0.4 { for i in 0..22 { let k = i as f32; let x = ox + (k * 61.0 + (t * 0.4 + k).sin() * 16.0).rem_euclid(MW); let y = oy + 340.0 + (k * 83.0) % 560.0 + (t * 0.6 + k * 2.0).cos() * 9.0; let q = (0.5 + 0.5 * (t * 2.0 + k).sin()) * n; g.fx_quang(x, y, 9.0, Color::new(0.80, 1.0, 0.40, q)); g.fx_quang(x, y, 3.0, Color::new(1.0, 1.0, 0.85, q)); } }
}

impl App {
    /// các ô của một lầu
    pub fn lau_items(&self, i: usize) -> Vec<(&'static str, Panel)> {
        let all: Vec<_> = act_all().into_iter().flat_map(|(_, v)| v).collect();
        LAU[i].it.iter().filter_map(|n| match *n { "Rèn pháp bảo" => Some((*n, Panel::Shop(3))), "Kho pháp bảo" => Some((*n, Panel::Bag)), _ => all.iter().find(|(m, _)| m == n).cloned() }).collect()
    }
    /// mở bảng từ bảng hiện tại, nút Đóng sẽ quay về đây
    pub fn go(&mut self, p: Panel) { let c = self.panel.clone(); if c != Panel::None { self.back.push(c); } self.open(p); }
    pub fn e_map(&mut self, ui: &mut eg::Ui) {
        let (r, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), MH), eg::Sense::hover());
        let o = eg::pos2(r.center().x - MW / 2.0, r.min.y);
        let mut st = vec![]; let mut hit = None;
        for (i, l) in LAU.iter().enumerate() {
            let lock = !l.it.is_empty() && l.it.iter().all(|n| self.st.khoa(n).is_some()); let need = l.it.iter().filter_map(|n| self.st.khoa(n)).min().unwrap_or(0);
            let bd = l.it.iter().any(|n| self.st.khoa(n).is_none() && !self.act_badge(n).is_empty());
            let v = vung(l); let q = eg::Rect::from_min_size(eg::pos2(o.x + v.x, o.y + v.y), eg::vec2(v.w, v.h));
            let resp = ui.interact(q, eg::Id::new(("lau", i)), eg::Sense::click()); if ui.clip_rect().contains(q.center()) { reg(&resp, l.n, true); }
            st.push((lock, bd, resp.is_pointer_button_down_on()));
            if resp.clicked() { hit = Some((i, need, lock)); }
        }
        let clip = ui.clip_rect().intersect(r); let ca = self.ca_ho();
        self.ov.push((clip, Box::new(move |g: &Gfx, t: f32| { draw(g, t, o, &st, &ca, true); g.khung(o.x, o.y, MW, MH); })));
        if let Some((i, need, lock)) = hit {
            sfx("tap");
            if lock { self.say(format!("{} mở khi có cá đạt {}.", LAU[i].n, cg_name(need))); }
            else if LAU[i].t.is_empty() { self.back.clear(); self.panel = Panel::None; }
            else { let it = self.lau_items(i); if it.len() == 1 { self.go(it[0].1.clone()); } else { self.go(Panel::Lau(i)); } }
        }
    }
    /// cảnh đầu trang của một lầu: chính chỗ đó trên bản đồ, nhìn gần
    pub fn lau_canh(&mut self, ui: &mut eg::Ui, i: usize) {
        let w = ui.available_width(); let h = 176.0; let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let clip = ui.clip_rect().intersect(r); if !clip.is_positive() { return; }
        let ca = self.ca_ho(); let l = &LAU[i]; let q = tranh_lau(l.t).map_or(90.0, |q| q[5] * l.k); let z = (150.0 / q).clamp(1.0, 1.55); let (mx, my) = (l.x.clamp(w / 2.0 / z, MW - w / 2.0 / z), (l.y - q * 0.44).clamp(h / 2.0 / z, MH - h / 2.0 / z)); let st: Vec<(bool, bool, bool)> = LAU.iter().map(|_| (false, false, false)).collect(); let c = r.center();
        self.ov.push((clip, Box::new(move |g: &Gfx, t: f32| { thu_nho(g, c.x, c.y, z, || draw(g, t, eg::pos2(c.x - mx, c.y - my), &st, &ca, false)); g.khung(r.min.x, r.min.y, w, h); })));
    }
    /// năm đệ tử mạnh nhất, để bơi trong hồ
    fn ca_ho(&self) -> Vec<(String, Look)> { let mut ds: Vec<&Fish> = self.st.fish.iter().collect(); ds.sort_by(|a, b| b.cp().partial_cmp(&a.cp()).unwrap_or(std::cmp::Ordering::Equal)); ds.iter().take(5).map(|f| (f.k.clone(), look(f))).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn du_tinh_nang() {
        // mọi ô của danh sách (trừ nhóm Khác) phải có trong đúng một lầu, và mọi tên trong lầu phải mở được
        let all: Vec<&str> = act_all().into_iter().filter(|(g, _)| *g != "Khác").flat_map(|(_, v)| v).map(|x| x.0).collect();
        for n in &all { assert_eq!(LAU.iter().filter(|l| l.it.contains(n)).count(), 1, "{}", n); }
        for l in LAU.iter() { for n in l.it { assert!(all.contains(n) || ["Rèn pháp bảo", "Kho pháp bảo"].contains(n), "{}", n); } }
    }
    #[test]
    fn du_tranh_lau() { for l in LAU.iter() { assert!(l.t.is_empty() || tranh_lau(l.t).is_some(), "{}", l.t); let v = vung(l); assert!(v.x > -14.0 && v.x + v.w < MW + 14.0 && v.y + v.h < MH + 6.0, "{}", l.n); } }
    #[test]
    fn troi() { for i in 0..240 { let (_, _, n) = sky(i as f32 / 10.0); assert!((0.0..=1.0).contains(&n)); } assert_eq!(sky(12.0).2, 0.0); assert_eq!(sky(23.0).2, 1.0); }
}
