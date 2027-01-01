// Boss thế giới hằng ngày: một ống máu dùng cho cả ngày, ba lượt đánh, mỗi lượt 60 giây. Gây càng nhiều sát thương càng mở nhiều rương.
use super::*;
use crate::chuong::CH;
use crate::da::{self, rgb, K};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;
use serde::{Deserialize, Serialize};

pub const LUOT: u32 = 3;
pub const GIAY: f64 = 60.0;
/// ngày, số lượt đã đánh, phần máu đã đánh mất (0..1), rương đã nhận (bit), hệ số máu và công của boss hôm nay (0 là chưa đo)
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Tgd { pub d: String, pub n: u32, pub m: f64, pub q: u8, pub h: f64, pub a: f64 }
/// mốc phần trăm của năm rương
pub const MOC: [f64; 5] = [0.2, 0.4, 0.6, 0.8, 1.0];

impl State {
    /// sang ngày mới thì boss đầy máu lại
    pub fn tg_ngay(&mut self) { let d = today(); if self.tgd.d != d { self.tgd = Tgd { d, ..Default::default() }; } }
    pub fn tg_con(&self) -> u32 { if self.tgd.d == today() { LUOT.saturating_sub(self.tgd.n) } else { LUOT } }
    pub fn tg_mat(&self) -> f64 { if self.tgd.d == today() { self.tgd.m } else { 0.0 } }
    /// boss hôm nay: xoay vòng các boss thế giới đã gặp trong truyện (số chương từ 0)
    pub fn tg_ai(&self) -> usize { let l: Vec<usize> = [9usize, 17, 22, 24].into_iter().filter(|&i| i == 9 || self.ch as usize > i).collect(); let ng = ((now_ms() + 7.0 * 3.6e6) / 864e5).floor() as usize; l[ng % l.len()] }
    /// boss theo sức đàn cá hiện tại, máu là phần còn lại trong ngày
    pub fn tg_foe(&self) -> Vec<Unit> {
        let i = self.tg_ai(); let c = &CH[i]; let mut u = ai_foes(self.max_cg().clamp(1, crate::fish::GV_TRAN[self.gioi()]), 4); let con = (1.0 - self.tg_mat()).max(0.0);
        for x in u.iter_mut() { x.max = x.hp * 5.2 * self.tgd.h.max(1.0); x.hp = (x.max * con).max(1.0); x.hv = x.hp; x.atk *= 1.05 * self.tgd.a.max(1.0); x.lin *= self.tgd.a.max(1.0); x.f.n = MP[i].boss.into(); x.f.le = c.le.into(); x.f.le2 = String::new(); x.sks = chieu::trum_sk(i, &x.f); x.sp = c.sp; if c.sp == "mac" { truyen::mac_lan(&mut x.f); } } u
    }
    pub fn tg_tran(&self, doi: Vec<Fish>) -> Battle { let mut b = Battle::with_foes(0, doi, self.tg_foe(), None); let x = 1.0 + self.dvx("tg"); for u in b.u.iter_mut().filter(|u| !u.foe) { u.atk *= x; u.lin *= x; } b.tg = Some(0.0); b.lim = GIAY; b.luat = luat::dang(CH[self.tg_ai()].l); b }
    /// lượt đầu trong ngày: đo sức đội rồi chốt máu và công của boss tới hết ngày, để đội rất mạnh cũng phải đánh vài lượt
    pub fn tg_do(&mut self, doi: &[Fish]) { self.tg_ngay(); if self.tgd.h > 0.0 || self.tgd.n > 0 { return; } let (h, a) = suc::vua_suc(&|| self.tg_tran(doi.to_vec()), suc::GIAY_TG, suc::MAT_TG); self.tgd.h = h; self.tgd.a = a; }
    /// ghi nhận một lượt đánh; trả về phần trăm vừa gây
    pub fn tg_xong(&mut self, dmg: f64, mx: f64, team: &[String]) -> f64 { self.tg_ngay(); let q = (dmg / mx.max(1.0)).clamp(0.0, 1.0); let m0 = self.tgd.m; self.tgd.m = (m0 + q).min(1.0); if self.tgd.m > 0.9995 { self.tgd.m = 1.0; } for id in team { if let Some(fi) = self.find(id) { let f = &mut self.fish[fi]; let x = f.need() * 0.06; State::add_exp(f, x); f.tm += 1.0; } } (self.tgd.m - m0) * 100.0 }
    /// quà của rương thứ j: biểu tượng, chữ
    pub fn tg_qua(&self, j: usize) -> Vec<(String, String)> { let t = self.max_tier().min(6); let g = GT[t]; let l = |x: f64| (format!("xu{}", g), fmt_num(U[t] * x)); let ng = |x: f64| ("ngoc".to_string(), format!("{}", x)); match j { 0 => vec![l(20.0), ng(5.0)], 1 => vec![("nbh".into(), "1".into()), ng(5.0)], 2 => vec![(format!("hon{}", t), "3".into()), l(25.0), ("ti".into(), "2".into())], 3 => vec![(format!("eq0{}", t), rk_name(t).to_string()), ng(8.0)], _ => vec![("nbh".into(), "1".into()), l(40.0), ng(12.0), ("ti".into(), "4".into()), (format!("dq{}", self.tg_ai() % 6), "3 mảnh".into())] } }
    pub fn tg_mo(&self, j: usize) -> bool { self.tg_mat() >= MOC[j] - 1e-6 && self.tgd.q & 1 << j == 0 }
    pub fn tg_nhan(&mut self, j: usize) -> bool {
        self.tg_ngay(); if !self.tg_mo(j) { return false; } self.tgd.q |= 1 << j; let t = self.max_tier().min(6); let g = GT[t];
        match j { 0 => { self.add_l(U[t] * 20.0, g); self.ngoc += 5.0; } 1 => { self.nbh += 1; self.ngoc += 5.0; } 2 => { self.put("hon", t, 3); self.add_l(U[t] * 25.0, g); self.ti += 2.0; } 3 => { let mut e = mk_eq(t); e.v = (e.v * 1.25).round(); self.bag.push(e); self.ngoc += 8.0; } _ => { self.nbh += 1; self.add_l(U[t] * 40.0, g); self.ngoc += 12.0; self.ti += 4.0; let d = self.tg_ai() % 6; self.dq_them(d, 3); } } true
    }
    pub fn tg_cho(&self) -> usize { (0..5).filter(|&j| self.tg_mo(j)).count() }
}
impl App {
    pub fn tg_vao(&mut self) {
        self.st.tg_ngay(); self.st.cho_doi_an(); let team = self.st.team_a(); if team.is_empty() || self.st.tg_con() == 0 || self.st.tg_mat() >= 1.0 { return; } for &j in &team { let f = &mut self.st.fish[j]; f.hg = (f.hg - 4.0).max(10.0); } let fs: Vec<Fish> = team.iter().map(|&j| self.st.fish[j].clone()).collect();
        self.st.tg_do(&fs); let mut b = self.st.tg_tran(fs); b.quan = self.st.quan(); b.tto = self.st.tt_moi(); b.cpd = self.st.can_tg(); self.st.tgd.n += 1; self.st.st_add("tg", 1.0); self.st.save(); nhatky::tin(format!("Vào trận boss thế giới {}, sức x{:.1}/{:.1}", MP[self.st.tg_ai()].boss, self.st.tgd.h.max(1.0), self.st.tgd.a.max(1.0))); self.bt = Some(b); self.open(Panel::Fight); sfx("thunder");
    }
    pub fn e_tg(&mut self, ui: &mut eg::Ui) {
        self.st.tg_ngay(); let i = self.st.tg_ai(); let w = ui.available_width(); self.leg(ui, LegK::Tg, w * 0.86); let con = self.st.tg_con(); let mat = self.st.tg_mat(); let team = self.st.team_a();
        note(ui, "Mỗi ngày một con, mạnh theo đàn cá của bạn. Ba lượt đánh, mỗi lượt 60 giây, sát thương cộng dồn cả ngày.");
        let het = mat >= 1.0; let lab = if het { "Hôm nay đã hạ xong".to_string() } else if con == 0 { "Hết lượt hôm nay".into() } else if team.is_empty() { "Chọn đội hình".into() } else { format!("Khiêu chiến, còn {} lượt", con) }; if wide_i(ui, "f_thegioi", &lab, !het && con > 0, true) { if team.is_empty() { self.go(Panel::Doi); } else { self.tg_vao(); } return; }
        { let (ho, ta) = (self.st.can_tg(), self.st.cp_doi()); sosuc::the_so(ui, MP[i].boss, ho, ta, None, if ta >= ho { "Đủ sức hạ nó trong hôm nay" } else { "Chưa đủ sức hạ hẳn, đánh tới đâu nhận quà tới đó" }); } self.the_doi(ui);
        h2(ui, "Rương sát thương"); let mut nhan = None;
        for j in 0..5 { let mo = self.st.tg_mo(j); let da_ = self.st.tgd.q & 1 << j != 0; let q = self.st.tg_qua(j); let l = da::the_hinh(ui, 38.0, 38.0, if mo { da::VANG } else { da::THE }, None, &[(if da_ { "Đã nhận" } else if mo { "Nhận" } else { "Chưa tới" }, mo, K::Vang)], false, |ui| { ui.label(RichText::new(format!("Đánh mất {}% máu", (MOC[j] * 100.0) as u32)).size(14.0).color(if da_ { C_DIM } else { C_INK })); let v: Vec<(&str, String)> = q.iter().map(|(b, s)| (b.as_str(), s.clone())).collect(); da::dong(ui, &v, 12.5, C_GOLD); }); da::hinh(ui.clip_rect(), "f_kho", l.anh.center().x, l.anh.center().y, 42.0, if da_ { 0.5 } else { 1.0 }, if da_ { 0.7 } else { 0.0 }); if l.nut.is_some() { nhan = Some(j); } }
        if let Some(j) = nhan { if self.st.tg_nhan(j) { let s = self.st.tg_qua(j).iter().map(|(b, s)| format!("{}{}", s, match b.as_str() { "ngoc" => " ngọc", "nbh" => " Niết Bàn Hỏa", "ti" => " Thiên Ti", "xu0" => " hạ thạch", "xu1" => " trung thạch", "xu2" => " thượng thạch", "xu3" => " tiên thạch", b if b.starts_with("hon") => " Yêu Hồn", _ => " pháp bảo" })).collect::<Vec<_>>().join(", "); self.say(format!("Nhận {}.", s)); sfx("rare"); self.st.save(); } }
        h2(ui, "Đặc tính"); self.e_luat(ui, CH[i].l); if self.st.ch < 10 { note(ui, "Đây mới là cái bóng của Hắc Lân Ma Giao. Bản thật chờ ở chương 10."); }
    }
    pub fn tg_ve(&self, x: f32, y: f32, w: f32, h: f32) {
        let g = &self.g; let t = self.t; let i = self.st.tg_ai(); let c = &CH[i]; let day = y + h - 18.0; self.nen_chuong(i, x, y, w, h); self.canh_chuong(i, x, y, w, h, day, 0.8); let (bw, bh, _, _) = quai::co(c.sp); let k = ((w * 0.80) / bw.max(1.0)).min((h - 92.0) / bh.max(1.0)); let mat = self.st.tg_mat(); let chet = mat >= 1.0;
        g.fx_quang(x + w / 2.0, day - bh * k * 0.5, w * 0.48, Color::new(1.0, 0.30, 0.20, if chet { 0.12 } else { 0.42 + 0.08 * (t * 2.0).sin() })); g.fx_circle(x + w / 2.0, day - 4.0, w * 0.34, 0.20, Color::new(1.0, 0.45, 0.30, 0.6)); g.quai(c.sp, x + w / 2.0, day, k, 1.0, if chet { 0.0 } else { t }, 0.0, 0.0, if chet { 0.7 } else { 0.0 }, WHITE); g.nen_truoc(x, y, w, h, t, c.nen.0, c.nen.1, c.nen.2);
        g.fx_suong(x + w / 2.0, y + 20.0, w * 0.66, 58.0, Color::new(0.02, 0.07, 0.11, 0.92)); let ten = MP[i].boss; let mut z = 25.0; while g.ttw_zoom(ten, z) > w - 40.0 { z -= 0.5; } g.chu_noi(ten, x + w / 2.0, y + 33.0, z, rgb(0xffd9a0)); let bx = x + 20.0; let bw2 = w - 40.0; g.thanh(bx, y + 44.0, bw2, 17.0, (1.0 - mat) as f32, rgb(0xff5a4a)); for m in MOC.iter().take(4) { let px = bx + bw2 * (1.0 - *m as f32); g.rect(px - 0.8, y + 45.0, 1.6, 15.0, Color::new(0.0, 0.0, 0.0, 0.6)); }
        g.text_c(&if chet { "Đã hạ, mai có con khác".to_string() } else { format!("Còn {}% máu", ((1.0 - mat) * 100.0).ceil()) }, x + w / 2.0, y + 56.8, 12.0, WHITE);
    }
}
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn mot_ngay() { // ba lượt cộng dồn, đủ mốc mới nhận, nhận một lần, qua ngày đầy lại
        let mut s = State::default(); s.fish[0].cg = 12; s.fish[0].lv = 125; s.ch = 25; assert_eq!(s.tg_con(), 3); for i in 0..4 { s.ch = [0, 18, 23, 25][i]; assert!([9usize, 17, 22, 24].contains(&s.tg_ai())); } s.ch = 0; assert_eq!(s.tg_ai(), 9);
        assert!(!s.tg_nhan(0)); let p = s.tg_xong(30.0, 100.0, &[]); assert!((p - 30.0).abs() < 1e-6); assert!(s.tg_nhan(0) && !s.tg_nhan(0) && !s.tg_nhan(1)); let f = &s.tg_foe()[0]; assert!((f.hp / f.max - 0.7).abs() < 0.01); s.tg_xong(90.0, 100.0, &[]); assert!(s.tg_mat() >= 1.0); let h = s.nbh; for j in 1..5 { assert!(s.tg_nhan(j)); } assert_eq!(s.nbh, h + 2); s.tgd.d = "hôm qua".into(); assert_eq!(s.tg_mat(), 0.0); s.tg_ngay(); assert_eq!(s.tgd.q, 0);
    }
}
