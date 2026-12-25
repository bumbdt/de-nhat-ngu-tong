// Niết bàn trùng sinh: lên một phẩm, tu lại từ cấp 1. Không mua được bằng ngọc: phải viên mãn cảnh giới, có Niết Bàn Hỏa (chỉ boss rơi), rồi một mình thắng tâm ma.
use super::*;
use crate::da::{self, rgb};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// cảnh giới phải viên mãn, theo phẩm hiện tại
pub const NB_CG: [u32; 6] = [6, 10, 14, 18, 26, 36];
/// số Niết Bàn Hỏa mỗi lần thử
pub const NB_LUA: [i64; 6] = [1, 2, 4, 6, 8, 10];
/// thua tâm ma thì dưỡng thương bao lâu mới thử lại (ms)
pub const NB_CHO: f64 = 12.0 * 3.6e6;
/// tâm ma mạnh hơn thân xác bao nhiêu, theo phẩm hiện tại
pub const TAM: [f64; 6] = [1.25, 1.30, 1.50, 1.65, 1.60, 1.65];

impl State {
    /// vật liệu: bậc, Niết Bàn Hỏa, yêu hồn, thảo dược
    pub fn nb_can(&self, i: usize) -> (usize, i64, i64, i64) { let r = self.fish[i].rk().min(5); (t_of_c(NB_CG[r]), NB_LUA[r], 5 + 3 * r as i64, 20 + 10 * r as i64) }
    /// đã viên mãn cảnh giới cần thiết chưa
    pub fn nb_man(&self, i: usize) -> bool { let f = &self.fish[i]; let c = NB_CG[f.rk().min(5)]; f.cg > c || f.cg == c && f.full9() }
    pub fn nb_doi(&self, i: usize) -> f64 { (self.fish[i].nbt - now_ms()).max(0.0) }
    pub fn nb_ok(&self, i: usize) -> bool { let f = &self.fish[i]; let (t, l, h, d) = self.nb_can(i); f.rk() < 6 && self.nb_man(i) && f.ill.is_empty() && f.hg >= 15.0 && !crate::more::away(f) && self.nb_doi(i) <= 0.0 && self.nbh as i64 >= l && self.has("hon", t) >= h && self.has("thao", t) >= d }
    /// tâm ma: chép thân xác và công pháp, không chép được pháp bảo
    pub fn tam_ma(&self, i: usize) -> Unit { let mut f = self.fish[i].clone(); let x = TAM[f.rk().min(5)] * (1.0 - self.dvx("tam")); f.eq.clear(); f.o = String::new(); let b = f.bst(); f.id = format!("{}-ma", f.id); f.n = format!("Tâm ma của {}", self.fish[i].n); if let Some(g) = f.g.as_mut() { g.hu = [262.0, 285.0]; if !g.x.contains('k') { g.x.push('k'); } } let mut u = unit(f, [b[0] * x, b[1] * x, b[2] * x, b[3]], true, false); u.rg = 30.0; u }
    pub fn nb_tran(&self, i: usize) -> Battle { let mut b = Battle::with_foes(0, vec![self.fish[i].clone()], vec![self.tam_ma(i)], None); b.nb = Some(self.fish[i].id.clone()); b }
    /// vào trận là đốt Niết Bàn Hỏa, thắng thua gì cũng mất; tính luôn thời gian chờ từ đây để bỏ trận giữa chừng cũng không lách được
    pub fn nb_vao(&mut self, i: usize) -> Option<Battle> { if !self.nb_ok(i) { return None; } let b = self.nb_tran(i); self.nbh -= self.nb_can(i).1 as u32; let f = &mut self.fish[i]; f.hg = (f.hg - 6.0).max(10.0); f.nbt = now_ms() + NB_CHO; Some(b) }
    /// thắng tâm ma: trả vật liệu, lên một phẩm, về cấp 1
    pub fn rebirth(&mut self, i: usize) -> String {
        if self.fish[i].rk() >= 6 { return String::new(); } let (t, _, h, d) = self.nb_can(i); self.put("hon", t, -h.min(self.has("hon", t))); self.put("thao", t, -d.min(self.has("thao", t)));
        let f = &mut self.fish[i]; let n = f.rk() + 1; let s = sp(&f.k);
        let mut g = f.g.clone().unwrap_or(Gene { r: 0, hu: { let h = &t_("HUE")[&f.k]; [vf(&h[0]), vf(&h[1])] }, h: vf(&s["h"]), t: vf(&s["t"]), d: vf(&s["d"]), p: vs(&s["p"]).into(), z: 1.0, nm: String::new(), x: String::new(), bd: String::new() });
        g.r = n; g.nm = vs(&t_("VAR")[n][gen_range(0, 4)]).into(); g.z = ((g.z + 0.07) * 100.0).round() / 100.0; f.g = Some(g); f.cg = 0; f.lv = 1; f.xp = 0.0; f.rb = 1; f.bq = 0; f.nbt = 0.0; for v in f.s.iter_mut() { *v += 10.0; }
        let msg = format!("{} niết bàn trùng sinh, thành {}!", f.n, rk_name(n)); let key = format!("{}{}", f.k, n); self.alb.insert(key, 1); self.st_add("nb", 1.0); msg
    }
    /// thua tâm ma: bị thương, nửa ngày sau mới thử lại
    pub fn nb_thua(&mut self, i: usize) -> String { let f = &mut self.fish[i]; f.ill = "kiep".into(); f.ill_t = now_ms(); f.joy = (f.joy - 20.0).max(0.0); f.nbt = now_ms() + NB_CHO; format!("{} thua tâm ma. Niết Bàn Hỏa đã cháy hết, cá bị thương, 12 giờ sau mới thử lại được. Yêu hồn và thảo dược vẫn còn.", f.n) }
}
/// giờ và phút còn lại
fn con_gio(ms: f64) -> String { let p = (ms / 60000.0).ceil() as u32; if p >= 60 { format!("{} giờ {} phút", p / 60, p % 60) } else { format!("{} phút", p) } }
impl App {
    /// mục niết bàn trong trang cá: điều kiện, vật liệu, cơ hội thắng tâm ma
    pub fn e_nb(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); let r = f.rk(); let (t, l, h, d) = self.st.nb_can(i); let c = NB_CG[r.min(5)]; h2(ui, "Niết bàn trùng sinh"); let man = self.st.nb_man(i); let cho = self.st.nb_doi(i);
        let the = da::the_hinh(ui, 46.0, 46.0, da::VANG, Some((rgb(0x4a2438), rgb(0x22121c))), &[], false, |ui| {
            ui.label(RichText::new(format!("Lên {}", rk_name(r + 1))).size(15.5).color(c32(rk_color(r + 1)))); note(ui, "Mọi chỉ số +10, tu lại từ cấp 1. Cá phải một mình thắng tâm ma."); ui.label(RichText::new(format!("{} Viên mãn {} (hết cấp {})", if man { "Đã" } else { "Cần" }, cg_name(c), c * 10 + 9)).size(12.8).color(if man { C_GREEN } else { C_RED }));
            can_do(ui, &[("nbh".into(), self.st.nbh as i64, l), (format!("hon{}", t), self.st.has("hon", t), h), (format!("thao{}", t), self.st.has("thao", t), d)]); }); da::hinh(ui.clip_rect(), "nbh", the.anh.center().x, the.anh.center().y, 52.0, 1.0, 0.0);
        if cho > 0.0 { note(ui, &format!("Vừa thua tâm ma, còn dưỡng thương {}.", con_gio(cho))); } else if man { let khoa = format!("nb|{}|{:.0}", f.id, f.cp()); if self.dd.0 != khoa { let mut w = 0; for _ in 0..9 { let mut b = self.st.nb_tran(i); let mut n = 0; while b.end == 0 && n < 1500 { b.cut.0 = 0.0; b.step(0.07, true); n += 1; } if b.end == 1 { w += 1; } } self.dd = (khoa, w as f32 / 9.0); } let (dc, dm) = App::doan_chu(self.dd.1); let (q, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), 20.0), eg::Sense::hover()); let x = q.min.x + 2.0 + da::vua(ui, q.min.x + 2.0, q.center().y, "Đấu với tâm ma:", 13.0, C_INK, 200.0, 0.0) + 8.0; da::vien_tai(ui, x, q.center().y, dc, dm); }
        else if self.st.nbh == 0 { note(ui, "Niết Bàn Hỏa chỉ có từ boss khu vực, boss thế giới và vảy rồng mỗi chương."); }
        let ok = self.st.nb_ok(i); if wide_i(ui, "nbh", if ok { "Đốt lửa, đối mặt tâm ma" } else { "Chưa đủ điều kiện" }, ok, true) { let ten = self.st.fish[i].n.clone(); if let Some(b) = self.st.nb_vao(i) { nhatky::tin(format!("{} vào trận tâm ma", ten)); self.st.save(); self.bt = Some(b); self.back.clear(); self.open(Panel::Fight); sfx("thunder"); } return; }
        note(ui, "Vào trận là mất Niết Bàn Hỏa. Thua thì cá bị thương và phải nghỉ 12 giờ. Tâm ma không chép được pháp bảo: đeo đồ tốt nhất trước khi thử.");
    }
}
fn t_(k: &str) -> &'static serde_json::Value { crate::data::t(k) }

#[cfg(test)]
mod thu {
    use super::*;
    fn ca(r: usize, cg: u32) -> Fish { let mut f = Fish::new("koi"); f.g = Some(crate::fx::demo_gene("koi", r, "scale", "", 0.0)); f.cg = cg; f.lv = cg * 10 + 9; f.xp = f.need(); f.hg = 90.0; f }
    #[test]
    fn khong_mua_bang_ngoc() { // nhiều ngọc mấy cũng không niết bàn được nếu thiếu lửa, thiếu cấp, đang dưỡng thương
        let mut s = State::default(); s.ngoc = 1e6; s.xu = 1e9; s.fish[0] = ca(0, 6); assert!(s.nb_man(0) && !s.nb_ok(0)); let (t, l, h, d) = s.nb_can(0); s.put("hon", t, h); s.put("thao", t, d); assert!(!s.nb_ok(0)); s.nbh = l as u32; assert!(s.nb_ok(0));
        s.fish[0].xp = 0.0; assert!(!s.nb_ok(0)); s.fish[0].xp = s.fish[0].need(); let b = s.nb_vao(0).unwrap(); assert!(b.nb.is_some() && b.u.len() == 2); assert_eq!(s.nbh, 0); assert!(s.nb_thua(0).contains("12 giờ")); s.nbh = 99; s.fish[0].ill.clear(); assert!(!s.nb_ok(0)); s.fish[0].nbt = 0.0; assert!(s.nb_ok(0)); let n0 = s.ngoc; assert!(!s.rebirth(0).is_empty()); assert_eq!((s.fish[0].rk(), s.fish[0].lv, s.fish[0].cg), (1, 1, 0)); assert_eq!(s.ngoc, n0); assert_eq!(s.has("hon", t), 0);
        for r in 0..6 { s.fish[0] = ca(r, NB_CG[r]); assert!(s.nb_man(0), "phẩm {}", r); s.fish[0].lv -= 9; assert!(!s.nb_man(0)); } s.fish[0] = ca(6, 45); s.nbh = 99; assert!(!s.nb_ok(0));
    }
    #[test]
    fn tam_ma_vua_suc() { // không pháp bảo thì khó, có pháp bảo hợp cấp thì thắng quá nửa; lấy trung bình trên nhiều con vì mỗi con một bộ tuyệt kỹ
        macroquad::rand::srand(5); let do_ = std::env::var("NB_DO").is_ok(); for r in 0..6 {
            let danh = |s: &State, m: f64| { let mut w = 0; for _ in 0..15 { let mut b = s.nb_tran(0); for u in b.u.iter_mut().filter(|u| u.foe) { u.hp *= m; u.max = u.hp; u.atk *= m; u.lin *= m; } let mut n = 0; while b.end == 0 && n < 4000 { b.cut.0 = 0.0; b.step(0.05, true); n += 1; } if b.end == 1 { w += 1; } } w as f64 / 15.0 };
            let t = t_of_c(NB_CG[r]); let l: Vec<(State, State)> = (0..24).map(|_| { let mut s = State::default(); s.fish[0] = ca(r, NB_CG[r]); let mut c = State::default(); c.fish[0] = s.fish[0].clone(); for i in 0..3 { c.fish[0].eq.insert(i.to_string(), Equip { i, r: t, v: 7.0 + t as f64 * 7.0, p: 2 }); } (s, c) }).collect();
            let tb = |co: bool, m: f64| l.iter().map(|x| danh(if co { &x.1 } else { &x.0 }, m)).sum::<f64>() / l.len() as f64; let (a, b) = (tb(false, 1.0), tb(true, 1.0)); println!("phẩm {} cg {}: không đồ {:.2}, có đồ {:.2}", r, NB_CG[r], a, b);
            if do_ { for co in [true, false] { println!("   {} {}", if co { "có đồ" } else { "không đồ" }, [0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5].iter().map(|&m| format!("{:.2}:{:.0}%", TAM[r] * m, tb(co, m) * 100.0)).collect::<Vec<_>>().join(" ")); } }
            assert!(b > a + 0.10 && b > 0.45 && a < 0.45, "phẩm {}: không đồ {:.2}, có đồ {:.2}", r, a, b); }
    }
}
