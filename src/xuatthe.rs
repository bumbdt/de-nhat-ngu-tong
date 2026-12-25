// Xuất Thế Kiếp: linh noãn mang huyết mạch quá mạnh, hoặc vừa nở đã dị biến cực hiếm, thì trời ghen, kiếp giáng đúng lúc vỏ nứt.
// Loại kiếp theo huyết mạch. Đỡ được thì huyết mạch được tôi luyện; đỡ hụt thì cá vẫn nở bình an nhưng bị trời phong ấn tới một cảnh giới.
use super::*;
use crate::kiep::{rf, Dot};
use crate::loaikiep::{Tro, LK};

/// huyết mạch, tranh thần thú hiện sau lưng trứng, loại kiếp ứng với nó (chỗ trong LK)
pub const MACH: [(&str, &str, usize); 32] = [
    ("lyngu", "song", 0), ("thachg", "giap", 4), ("phongl", "gio", 2), ("thuyl", "xoay", 3), ("hoangt", "nui", 4),
    ("ngang", "loilong", 0), ("bangtam", "tuyet", 3), ("kimsa", "chuongvang", 5), ("thanhm", "cay", 2), ("xichd", "hoalien", 1), ("uanh", "nguyet", 11),
    ("giaol", "thuylong", 0), ("loib", "con", 0), ("huyenm", "quy", 3), ("bachtr", "lan", 7), ("ngocth", "tho", 11), ("tukim", "batquai", 5), ("thanhl", "phuong", 2),
    ("long", "rong", 0), ("ho", "ho", 5), ("vu", "quy", 3), ("tuoc", "phuong", 1), ("lan", "lan", 4), ("conb", "con", 2), ("kimo", "matroi", 1), ("ungl", "loilong", 0),
    ("thanma", "mat", 14), ("banco", "riu", 4), ("thaicuc", "thaicuc", 11), ("tolong", "hoalong", 0), ("tophg", "phuong", 1), ("thaoth", "mieng", 7),
];
/// kiếp cho trứng dị biến không có huyết mạch mạnh
const BIEN: [usize; 8] = [0, 1, 2, 3, 4, 5, 7, 11];
/// góp sức đủ thì thêm bấy nhiêu phần trăm: che cho trứng quan trọng hơn khi cá tự độ kiếp
pub const GOPT: f64 = 25.0;
pub fn mach(k: &str) -> Option<&'static (&'static str, &'static str, usize)> { MACH.iter().find(|m| m.0 == k) }
/// trời ghen tới đâu: 0 không, 1 chỉ có dị tượng, 2 ba đạo kiếp, 3 năm đạo kiếp. bien: bậc dị biến, dưới 0 là không có
pub fn bac(hm: Option<&str>, bien: i64) -> u8 { let a = hm.map_or(0, |k| match hx_tier(k) { 4 => 3, 3 => 2, 2 => 1, _ => 0 }); let b = if bien >= 8 { 3 } else if bien >= 6 { 2 } else if bien >= 4 { 1 } else { 0 }; a.max(b) }
pub fn bac_ca(f: &Fish) -> u8 { bac(f.hm.as_ref().map(|h| h.k.as_str()), f.mu.as_ref().and_then(|u| mu_def(&u.k)).map_or(-1, |m| vi(&m[1]))) }
/// loại kiếp của con vừa nở
pub fn loai_x(f: &Fish) -> usize { if let Some(m) = f.hm.as_ref().filter(|h| hx_tier(&h.k) >= 3).and_then(|h| mach(&h.k)) { return m.2; } let s: usize = f.id.bytes().fold(7usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize)); BIEN[s % BIEN.len()] }
/// các đợt: sét trời đi xen với kiếp riêng của huyết mạch, đợt cuối là đợt nặng nhất
pub fn cac_dot_x(lk: usize, bac: u8) -> Vec<(Tro, usize, usize)> {
    let rieng: Vec<(Tro, usize)> = if lk == 14 { vec![(Tro::Cham, 5), (Tro::Khac, 7), (Tro::Giu, 4)] } else { LK[lk].tro.iter().filter(|x| !matches!(x, Tro::Tim | Tro::Hoi)).map(|x| (*x, lk)).collect() };
    let rieng = if rieng.is_empty() { vec![(Tro::Vong, 0)] } else { rieng }; let r = |i: usize| rieng[i % rieng.len()]; let mut o = vec![]; let n = if bac >= 3 { 5 } else { 3 }; let mut a = 0;
    for i in 0..n { if i + 1 == n { o.push(if lk == 14 || lk == 0 { (Tro::Vong, 0, 3) } else { (rieng[0].0, rieng[0].1, 2) }); } else if i % 2 == 0 { let (t, v) = r(a); a += 1; o.push((t, v, i / 2)); } else { o.push((Tro::Vong, 0, i)); } } o
}
impl Fish {
    /// huyết mạch được tôi luyện thì mạnh hơn, bị phong ấn thì ngủ yên
    pub fn xt_hm(&self) -> f64 { if self.xan > 0 { 0.0 } else if self.xt > 0 { 1.25 } else { 1.0 } }
    /// mọi chỉ số trận nhân thêm: Thiên Đố Ấn, hoặc dị biến bị trời đè
    pub fn xt_tat(&self) -> f64 { if self.xan > 0 { if self.hm.as_ref().map_or(true, |h| hx_tier(&h.k) < 3) { 0.90 } else { 1.0 } } else { match self.xt { 0 => 1.0, 1 => 1.06, _ => 1.10 } } }
    /// câu tả trên thẻ cá, trống là không có gì
    pub fn xt_ta(&self) -> String { if self.xan > 0 { format!("Bị trời phong ấn lúc ra đời, lên {} thì ấn vỡ", cg_name(self.xan)) } else if self.xt > 0 { format!("Thiên Đố Ấn: mọi chỉ số +{}%{}", if self.xt == 1 { 6 } else { 10 }, if self.hm.is_some() { ", huyết mạch mạnh thêm 25%" } else { "" }) } else { String::new() } }
}
impl State {
    /// tỉ lệ trứng tự trụ được: gốc theo bậc, tông môn càng mạnh càng che được nhiều
    pub fn xt_p(&self, bac: u8) -> f64 { (if bac >= 3 { 32.0 } else { 48.0 } + (self.max_cg() as f64).min(30.0) + if self.own("ap") { 5.0 } else { 0.0 }).clamp(15.0, 85.0) }
    /// ghi kết quả lên con thứ i. Gọi lại với kết quả khác thì đổi được
    pub fn xt_ghi(&mut self, i: usize, bac: u8, qua: bool) { let f = &mut self.fish[i]; if qua { f.xan = 0; if f.xt == 0 { if let Some(h) = f.hm.as_mut() { h.l += 2; } } f.xt = if bac >= 3 { 2 } else { 1 }; } else { f.xt = 0; f.xan = if bac >= 3 { 19 } else { 9 }; } }
    /// lên cảnh giới mà tới hạn thì phong ấn vỡ
    pub fn xt_mo(&mut self, i: usize) -> bool { let f = &mut self.fish[i]; if f.xan > 0 && f.cg >= f.xan { f.xan = 0; true } else { false } }
}
impl App {
    /// mở trứng xong: trời có ghen thì diễn kiếp trước rồi mới tới cảnh nở
    pub fn no_hoac_kiep(&mut self, id: String, nw: bool) { match self.st.xt_moi.take().filter(|x| x.0 == id) { Some((_, b, p, rol)) => self.kiep_xt(id, nw, b, p, rol), None => self.no_start(id, nw) } }
    fn kiep_xt(&mut self, id: String, nw: bool, b: u8, p: f64, rol: f64) {
        let Some(i) = self.st.find(&id) else { return }; let mut k = self.kp_new(i, 3); k.lk = loai_x(&k.f); k.p0 = p; k.rol = rol; k.ok = rol < p; k.xt = (b, nw); k.nhanh = false; k.tu = 3.0; k.tran = false;
        let el = LE_KEYS.iter().position(|e| *e == LK[k.lk].el).unwrap_or(0); k.w = cac_dot_x(k.lk, b).into_iter().map(|(tro, ve, so)| { let (t0, d) = crate::kiep::nhip(tro, so); Dot { tro, ve, so, el: if tro == Tro::Khac { (r() * 5.0) as usize % 5 } else { el }, d, t0, sd: rf(0.0, 40.0) } }).collect(); self.kp = Some(k);
    }
    /// linh noãn trong hồ: có huyết mạch thì tỏa sáng theo màu huyết mạch, bậc cao thì có đám mây kiếp nhỏ lơ lửng, thỉnh thoảng chớp
    pub fn trung_hao(&self, e: &Egg, p: Vec2, sd: f32) { let g = &self.g; let Some(h) = &e.hm else { return }; let Some(d) = hx(&h.k) else { return }; let q = hx_tier(&h.k); let mau = hex(vs(&d[3])); let t = self.t; g.fx_quang(p.x, p.y, 26.0 + 7.0 * q as f32, alpha(mau, 0.35 + 0.10 * q as f32)); for j in 0..q { let a = t * 1.1 + j as f32 * 6.283 / q as f32 + sd; g.fx_star(p.x + a.cos() * 21.0, p.y + a.sin() * 8.0, 10.0, alpha(mau, 0.9)); }
        if q >= 3 { let y = p.y - 36.0 + (t * 1.4 + sd).sin() * 2.0; g.fx_cloud(p.x, y, 27.0, 13.0, alpha(mix(rgb_(0x1a1a34), mau, 0.15), 0.92), mau, 0.3, sd); let c = (t * 0.55 + sd * 0.37).fract(); if c < 0.10 { g.fx_bolt(vec2(p.x + (sd * 5.0).sin() * 6.0, y + 5.0), vec2(p.x, p.y - 12.0), 8.0, mix(mau, WHITE, 0.4), (t * 14.0).floor(), 1.0 - c * 6.0); } } }
    /// thần thú của huyết mạch hiện lên sau lưng: u là độ rõ 0..1
    pub fn mach_ve(&self, f: &Fish, c: Vec2, cao: f32, u: f32) { let g = &self.g; let Some(h) = &f.hm else { return }; let (Some(m), Some(d)) = (mach(&h.k), hx(&h.k)) else { return }; let q = hx_tier(&h.k); if q == 0 || u <= 0.01 { return; } let mau = hex(vs(&d[3])); let t = self.t; let a = u * (0.30 + 0.12 * q as f32); g.fx_quang(c.x, c.y, cao * 0.62, alpha(mau, 0.5 * a)); g.chieu(m.1, crate::hinh::Dat { sang: 0.10 + 0.08 * (t * 2.0).sin(), uon: if q >= 3 { (3.0, t * 1.6) } else { (0.0, 0.0) }, ..crate::hinh::Dat::moi(c + vec2((t * 0.7).sin() * 6.0, (t * 1.1).sin() * 5.0), cao * (0.92 + 0.08 * u), alpha(mix(WHITE, mau, 0.30), a.min(0.85)), mau) }); }
}
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn trung_ba_dao_thi_troi_ghen() {
        // đủ mọi huyết mạch, tranh có thật, loại kiếp có thật
        let hx_ = t("HX").as_object().unwrap(); assert_eq!(hx_.len(), MACH.len()); for k in hx_.keys() { let m = mach(k).unwrap_or_else(|| panic!("thiếu huyết mạch {}", k)); assert!(crate::hinh::o(m.1).is_some(), "thiếu tranh {}", m.1); assert!(m.2 < LK.len()); }
        // thường thì không sao, bậc cao mới có kiếp; dị biến cực hiếm cũng vậy
        assert_eq!([bac(None, -1), bac(Some("lyngu"), 3), bac(Some("loib"), -1), bac(Some("long"), -1), bac(Some("tolong"), -1), bac(None, 6), bac(Some("lyngu"), 9)], [0, 0, 1, 2, 3, 2, 3]);
        for lk in 0..15 { for b in [2u8, 3] { let l = cac_dot_x(lk, b); assert_eq!(l.len(), if b == 3 { 5 } else { 3 }); assert!(l.iter().all(|x| !matches!(x.0, Tro::Tim | Tro::Hoi)), "{}", LK[lk].k); } }
        let mut s = State::default(); s.fish[0].hm = Some(Hm { k: "tolong".into(), l: 1 }); let (a0, h0) = (s.fish[0].bst(), s.fish[0].hm_f("a"));
        // vượt qua: huyết mạch lên cấp và mạnh hơn; bị phong ấn: huyết mạch ngủ yên tới hạn thì mở, không phạt mãi
        s.xt_ghi(0, 3, false); assert_eq!(s.fish[0].hm_f("a"), hm0(&s.fish[0], "a")); assert!(s.fish[0].bst()[1] < a0[1]); assert_eq!(s.fish[0].hm.as_ref().unwrap().l, 1); assert!(!s.xt_mo(0)); s.fish[0].cg = 19; assert!(s.xt_mo(0)); assert_eq!(s.fish[0].hm_f("a"), h0); assert!(s.fish[0].xt_ta().is_empty());
        s.fish[0].cg = 0; s.xt_ghi(0, 3, false); s.xt_ghi(0, 3, true); let f = &s.fish[0]; assert_eq!((f.xt, f.xan, f.hm.as_ref().unwrap().l), (2, 0, 3)); assert!(f.hm_f("a") > h0 && f.bst()[1] > a0[1]); s.xt_ghi(0, 3, true); assert_eq!(s.fish[0].hm.as_ref().unwrap().l, 3);
        // tỉ lệ trong khoảng hợp lý và tông mạnh thì che được nhiều hơn
        let p = s.xt_p(3); assert!(p >= 15.0 && p < s.xt_p(2)); s.fish[0].cg = 30; assert!(s.xt_p(3) > p && s.xt_p(2) <= 85.0);
    }
    fn hm0(f: &Fish, q: &str) -> f64 { let mut g = f.clone(); g.hm = None; g.hm_f(q) }
}
