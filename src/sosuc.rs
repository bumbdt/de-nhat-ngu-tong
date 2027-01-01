// So sức: chiến lực đội bạn và đối thủ đặt cạnh nhau, mức dễ khó, cấp nên có. Trang nào có nút đánh cũng dùng chung thẻ này.
use super::*;
use crate::da::{self, rgb};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;

// Con số chiến lực ghi cho đối thủ là chiến lực đội cần có để đánh năm ăn năm thua (bảng can.rs, đo bằng mô phỏng): boss một mình mà dày máu nên cộng thô ra con số to gấp mấy lần sức thật.
/// giữa hai mốc thì nội suy theo tỉ lệ, quá mốc cuối thì kéo dài theo đà hai mốc cuối
fn noi(l: &[(f64, f64)], n: f64) -> f64 { let j = l.iter().position(|x| x.0 >= n).unwrap_or(l.len() - 1).max(1); let (a, b) = (l[j - 1], l[j]); let q = (n.max(1.0) / a.0).ln() / (b.0 / a.0).ln(); (a.1.ln() + (b.1 / a.1).ln() * q.max(0.0)).exp() }
pub fn can_thap(n: u32) -> f64 { noi(if n % 10 == 0 { &can::TRUM } else { &can::THAP }, n as f64).round() }
pub fn can_ai(c: u32, s: u32) -> f64 { can::AI[((c.max(1) - 1) * 5 + s).min(224) as usize] }
/// boss chương i, he là hệ số (máu, công) khi nó dốc toàn lực theo đội có chiến lực ta (lúc ấy nó chỉ mạnh tới mức đội còn thắng được), thuong là phần máu bị bớt
pub fn can_boss(i: usize, he: (f64, f64), thuong: f64, ta: f64) -> f64 { nang_len(can::BOSS[i] * (1.0 - thuong).sqrt(), he, ta) }
/// đối thủ gốc cần g, đang dốc sức theo đội có chiến lực ta
pub fn nang_len(g: f64, he: (f64, f64), ta: f64) -> f64 { if he.0 * he.1 > 1.0 { (g * (he.0 * he.1).sqrt()).min(g.max(ta * 0.93)).round() } else { g.round() } }
pub fn can_bi(i: usize, d: usize, he: (f64, f64)) -> f64 { (can::BI[d.min(2)][i] * (he.0 * he.1).sqrt()).round() }
/// chiến lực đầy máu của một bên trong trận, cùng công thức với chiến lực của cá
pub fn cp_phe(u: &[Unit], foe: bool) -> f64 { u.iter().filter(|u| u.foe == foe).map(|u| u.max * 0.25 + u.atk * 4.0 + u.lin * 3.0 + u.spd).sum::<f64>().round() }
/// đối thủ không có trong bảng: ước theo máu nhân sát thương, địch gục lần lượt. Đội ba con ngang nhau có máu h, sát thương d mỗi con thì là 6hd
pub fn cp_dich(u: &[Unit]) -> f64 { let mut l: Vec<(f64, f64)> = u.iter().filter(|u| u.foe).map(|u| (u.max, (u.atk * 4.0 + u.lin * 3.0) / 7.0)).collect(); l.sort_by(|a, b| (b.1 / b.0).partial_cmp(&(a.1 / a.0)).unwrap_or(std::cmp::Ordering::Equal)); let mut d: f64 = l.iter().map(|x| x.1).sum(); let mut t = 0.0; for (h, q) in l { t += h * d; d -= q; } (t / 6.0 / 9.0).sqrt() * 3.0 * 9.25 * 0.55 }
/// chiến lực của một con cá đúng tầm ở cảnh giới c: phẩm và ba món pháp bảo của giai đoạn ấy
pub fn cp_mau(c: u32) -> f64 {
    let t = crate::economy::t_of_c(c.max(1)); let mut f = Fish::new("koi"); f.cg = c; f.lv = c * 10 + 5; f.s = vec![46.0 + 2.0 * c as f64; 6]; f.pn = "luoi".into(); f.g = Some(crate::fx::demo_gene("koi", (t + 1).min(5), "scale", "", 0.0));
    for k in 0..3usize { f.eq.insert(k.to_string(), Equip { i: k, r: t, v: crate::bo::NEN[t.min(6)], p: 2, l: (c / 3).max(1), m: 1, ..Default::default() }); } f.cp()
}
/// đội ba con ở cấp nào thì ngang chiến lực này
pub fn cap_hop(dich: f64) -> u32 { (1..=CG_MAX).find(|&c| cp_mau(c) * 3.0 >= dich).unwrap_or(CG_MAX) * 10 }

/// thẻ so sức. muc: chữ và màu của mức dễ khó; cap: câu nhắc cấp nên có, trống thì thôi
pub fn the_so(ui: &mut eg::Ui, ten: &str, dich: f64, ta: f64, muc: Option<(&str, Color)>, cap: &str) {
    let w = ui.available_width(); let hai = muc.is_some() || !cap.is_empty(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, if hai { 76.0 } else { 52.0 }), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x1f3f47), rgb(0x14292e));
    let nua = w / 2.0 - 34.0; let hon = ta >= dich; let mt = muc.map_or(if hon { C_GREEN } else { C_RED }, |m| if m.0 == "Nắm chắc" || m.0 == "Vừa sức" { C_GREEN } else if m.0 == "Khó" { da::e32(rgb(0xffb45a)) } else { C_RED }); da::hinh(cat, "f_lichluyen", r.center().x, r.min.y + 21.0, 34.0, 1.0, 0.0);
    da::vua(ui, r.min.x + 12.0, r.min.y + 12.0, "Đội bạn", 11.5, C_DIM, nua, 0.0); da::vua(ui, r.max.x - 12.0, r.min.y + 12.0, ten, 11.5, C_DIM, nua, 1.0);
    for (x, canh, v, c) in [(r.min.x + 12.0, 0.0, ta, mt), (r.max.x - 12.0, 1.0, dich, C_INK)] { da::vua(ui, x, r.min.y + 28.5, &if v > 0.0 { fmt_num(v) } else { "chưa có".into() }, 17.0, c, nua, canh); }
    let q = (ta / (ta + dich).max(1.0)) as f32; let (x0, y0, bw) = (r.min.x + 12.0, r.min.y + 41.0, w - 24.0); let khung = |a: f32, b: f32| eg::Rect::from_min_max(eg::pos2(x0 + bw * a, y0), eg::pos2(x0 + bw * b, y0 + 5.0));
    da::khoi(cat, khung(0.0, 1.0), da::DAY, rgb(0xd0564a), rgb(0x9a3a32)); if q > 0.03 { da::khoi(cat, khung(0.0, q.min(1.0)), da::DAY, rgb(0x5fd6a0), rgb(0x2f9a6a)); }
    if hai { let y = r.max.y - 14.0; let mut x = r.min.x + 12.0; if let Some((t, c)) = muc { x += da::vien_tai(ui, x, y, t, c) + 9.0; } da::vua(ui, if muc.is_some() { x } else { r.min.x + 12.0 }, y, cap, 12.5, C_INK, r.max.x - 12.0 - x, 0.0); }
}
/// mức dễ khó khi không đánh thử: chỉ so hai con số
pub fn muc(ta: f64, dich: f64) -> (&'static str, Color) { let k = ta / dich.max(1.0); App::doan_chu(if ta <= 0.0 { -1.0 } else if k > 1.5 { 1.0 } else if k > 0.95 { 0.7 } else if k > 0.65 { 0.4 } else { 0.1 }) }

impl State {
    /// tổng chiến lực đội ra trận
    pub fn cp_doi(&self) -> f64 { self.team_a().iter().map(|&j| self.fish[j].cp()).sum() }
    /// đối thủ kế tiếp trên Vạn Tông Bảng, hoặc kẻ thách ngôi
    pub fn can_tb(&self) -> f64 { if self.nhat() { (can::TONG[36] * (0.92 + 0.04 * self.tbn as f64)).round() } else { can::TONG[self.tb as usize] } }
    /// boss thế giới: chiến lực đủ để hạ nó trong ba lượt của một ngày
    pub fn can_tg(&self) -> f64 { (can_ai(self.max_cg().max(1).min(45), 4) * 1.25 * (5.2 / 3.0 * 1.05 * self.tgd.h.max(1.0) * self.tgd.a.max(1.0)).sqrt()).round() }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn cap_nen_co() { // mạnh hơn thì cần cấp cao hơn, và một đội đúng tầm thì ra đúng cấp của nó
        for n in 1..400 { let (a, b) = (can_thap(n), can_thap(n + 10)); assert!(a > 0.0 && b > a, "tầng {}: {} {}", n, a, b); } assert!(can_thap(5000) > can_thap(3000)); for i in 1..25 { assert!(can::BOSS[i] > can::BOSS[i - 1]); } assert!(can_ai(1, 0) < can_ai(1, 4) && can_ai(45, 4) >= can_ai(44, 4)); assert!((can_boss(3, (4.0, 1.0), 0.0, 1e9) - can::BOSS[3] * 2.0).abs() < 1.0 && can_boss(3, (9.0, 1.0), 0.0, can::BOSS[3] * 2.0) < can::BOSS[3] * 2.0);
        for c in 1..CG_MAX { assert!(cp_mau(c + 1) > cp_mau(c), "cảnh giới {}", c); } for c in [3u32, 11, 20, 40] { assert_eq!(cap_hop(cp_mau(c) * 3.0), c * 10); } assert_eq!(muc(0.0, 5.0).0, "Chưa có đội"); assert_eq!(muc(20.0, 5.0).0, "Nắm chắc"); assert_eq!(muc(2.0, 5.0).0, "Rất khó");
    }
}
