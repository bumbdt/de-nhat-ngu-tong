// Bảng dữ liệu trích từ bản web (assets/web_data.json, tạo bằng tools/dump_data.js)
use macroquad::prelude::Color;
use serde_json::Value;
use std::sync::OnceLock;

static DATA: OnceLock<Value> = OnceLock::new();

pub fn d() -> &'static Value {
    DATA.get_or_init(|| serde_json::from_str(include_str!("../assets/web_data.json")).expect("web_data.json"))
}
pub fn t(name: &str) -> &'static Value { &d()[name] }

// tiện ích đọc Value
pub fn vf(v: &Value) -> f64 { v.as_f64().unwrap_or(0.0) }
pub fn vs(v: &Value) -> &str { v.as_str().unwrap_or("") }
pub fn vi(v: &Value) -> i64 { v.as_i64().unwrap_or_else(|| v.as_f64().unwrap_or(0.0) as i64) }

pub fn hex(s: &str) -> Color {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(&s[..s.len().min(6)], 16).unwrap_or(0xffffff);
    Color::from_rgba((v >> 16) as u8, (v >> 8 & 255) as u8, (v & 255) as u8, 255)
}
/// hsl(h s% l%) như CSS
pub fn hsl(h: f64, s: f64, l: f64) -> Color {
    let h = ((h % 360.0) + 360.0) % 360.0 / 360.0;
    let (s, l) = (s / 100.0, l / 100.0);
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let f = |mut t: f64| {
        if t < 0.0 { t += 1.0 } if t > 1.0 { t -= 1.0 }
        if t < 1.0 / 6.0 { p + (q - p) * 6.0 * t } else if t < 0.5 { q } else if t < 2.0 / 3.0 { p + (q - p) * (2.0 / 3.0 - t) * 6.0 } else { p }
    };
    Color::new(f(h + 1.0 / 3.0) as f32, f(h) as f32, f(h - 1.0 / 3.0) as f32, 1.0)
}

// ---- loài cá ----
pub fn sp(k: &str) -> &'static Value { let s = &t("SP")[k]; if s.is_null() { &t("SP")["bay"] } else { s } }
pub fn sp_name(k: &str) -> &'static str { vs(&sp(k)["n"]) }
pub fn sp_keys() -> Vec<&'static str> { t("SP").as_object().map(|o| o.keys().map(|k| k.as_str()).collect()).unwrap_or_default() }
pub fn shape(k: &str) -> &'static Value {
    let key = vs(&sp(k)["sh"]);
    let s = &t("FS")[if key.is_empty() { k } else { key }];
    if s.is_null() { &t("FS")["bay"] } else { s }
}

// ---- mồi ----
pub fn fo(k: &str) -> &'static Value { let s = &t("FO")[k]; if s.is_null() { &t("FO")["cam"] } else { s } }
/// giai đoạn của mồi; rau không có giai đoạn
pub fn fo_tier(k: &str) -> Option<usize> { fo(k)["t"].as_u64().map(|x| x as usize) }
pub fn fo_keys() -> Vec<&'static str> { t("FO").as_object().map(|o| o.keys().map(|k| k.as_str()).collect()).unwrap_or_default() }

pub fn cg_name(c: u32) -> &'static str { vs(&t("CG")[c as usize]) }
pub const CG_MAX: u32 = 45; // Chân Tiên
pub const TL5: [u32; 7] = [1, 10, 90, 160, 190, 340, 430];
pub const TN: [&str; 7] = ["Phàm", "Linh", "Thánh", "Hoàng", "Đế", "Tổ", "Tiên"];
pub const STAGE: [&str; 3] = ["Cá con", "Cá nhỡ", "Trưởng thành"];
pub const SN: [&str; 6] = ["Sức mạnh", "Thể lực", "Tốc độ", "Linh lực", "Sinh sản", "Ngộ tính"];
pub const PN_KEYS: [&str; 8] = ["hieu", "luoi", "tham", "nhat", "hung", "hien", "minh", "tinh"];
pub const LE_KEYS: [&str; 5] = ["kim", "moc", "thuy", "hoa", "tho"];
pub fn rk_name(n: usize) -> &'static str { vs(&t("RK")[n.min(6)]) }
pub fn rk_color(n: usize) -> Color { hex(vs(&t("RC")[n.min(6)])) }
pub fn wm(n: usize) -> f64 { vf(&t("WM")[n.min(6)]) }
pub fn gift(n: usize) -> f64 { vf(&t("GIFT")[n.min(6)]) }

// phí đột phá từ cảnh giới c (hạ thạch)
/// phí độ kiếp từ cảnh giới c: (giá, loại tiền)
pub fn brk(c: u32) -> (f64, usize) {
    if c < 18 { (((6.0 * 1.5f64.powi(c as i32)).round() * 10.0).max(10.0), 0) }
    else if c < 33 { ((20.0 * 1.18f64.powi(c as i32 - 18)).round(), 1) }
    else if c < 42 { ((20.0 * 1.3f64.powi(c as i32 - 33)).round(), 2) }
    else { ([40.0, 90.0, 200.0][(c - 42).min(2) as usize], 3) }
}
/// kinh nghiệm để qua cấp lv: 1 ở cấp đầu, vài nghìn tỉ ở cấp cuối
pub fn need_x(lv: u32) -> f64 { ((lv as f64).powf(1.9) * 1.0391f64.powi(lv as i32 - 1)).round().max(1.0) }
/// thước cũ (bản 1.29 trở về trước): các nguồn kinh nghiệm vẫn cân theo thước này rồi đổi sang bằng `xp_doi`
pub fn need_cu(lv: u32) -> f64 { (12.0 * (lv as f64).powf(1.9) * 1.012f64.powi(lv as i32)).round() }
/// một điểm theo thước cũ bằng mấy điểm bây giờ, ở cấp lv
pub fn xp_doi(lv: u32) -> f64 { need_x(lv) / need_cu(lv) }
/// càng lên cao lên cấp càng chậm: mấy lần so với bản 1.29
pub fn xp_cham(lv: u32) -> f64 { 1.0 + 3.0 * ((lv as f64 - 20.0) / 440.0).clamp(0.0, 1.0).powf(0.8) }
