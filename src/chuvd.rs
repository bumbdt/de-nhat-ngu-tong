// Chủ vị diện: đội cá đánh thẳng mười chủ vị diện của Đế Bá nghiệp. Thủy quân phá thủy trại trước thì chủ vị diện yếu đi. Hạ được thì nhận cờ, mỗi lá cờ cả đàn mạnh lên mãi; đã quy phục thì mỗi ngày luận võ được vài lượt.
use super::*;
use crate::da::{self, rgb, K};
use crate::luat::Luat::{self, *};
use crate::muoico::{self, CO0, MO_DIEN, VD};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// cảnh giới nên có, linh căn, đặc tính, loài của hai vệ tướng, hệ số (máu, công) do mophong::chinh_chu tính ra
pub struct Cv { pub c: u32, pub le: &'static str, pub l: &'static [Luat], pub ve: [&'static str; 2], pub x: (f64, f64) }
const fn cv(c: u32, le: &'static str, l: &'static [Luat], ve: [&'static str; 2], x: (f64, f64)) -> Cv { Cv { c, le, l, ve, x } }
pub const CV: [Cv; 10] = [
    cv(8, "thuy", &[Hoi], ["koi", "chep"], (8.02, 3.48)), cv(11, "tho", &[Cuong], ["chach", "he"], (9.8, 3.93)), cv(14, "thuy", &[Ao], ["lden", "noc"], (10.73, 4.15)), cv(17, "kim", &[Phan], ["co", "kiemd"], (7.86, 3.45)), cv(21, "hoa", &[Giap], ["mao", "he"], (10.19, 4.03)),
    cv(26, "tho", &[Goi], ["map", "bua"], (18.44, 5.75)), cv(31, "kim", &[Loi, Giap], ["rong", "tien"], (9.97, 3.97)), cv(36, "moc", &[Nuot, Hoi], ["vtay", "dia"], (17.36, 5.55)), cv(40, "hoa", &[Doc, Ao], ["mvoi", "lden"], (15.39, 5.06)), cv(44, "kim", &[Han, Loi, Cuong], ["long", "rong"], (9.6, 3.84)),
];
/// tranh của chủ vị diện trong boss.webp
pub const TR: [&str; 10] = ["c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9", "c10"];
/// số thủy trại quanh mỗi vị diện; mỗi trại bị phá thì chủ vị diện bớt bấy nhiêu phần máu, công
pub const TRAI: u32 = 4; const BOT: (f64, f64) = (0.07, 0.05);
/// mỗi lá cờ thêm bấy nhiêu phần công, máu cho cả đàn; số lượt luận võ mỗi ngày
pub const CO_SUC: f64 = 0.02; pub const LUOT: u8 = 3;

/// chủ vị diện còn mấy phần máu, công khi đã mất n thủy trại
pub fn con_lai(n: u32) -> (f64, f64) { (1.0 - BOT.0 * n as f64, 1.0 - BOT.1 * n as f64) }
/// chủ vị diện j và hai vệ tướng
pub fn dich(j: usize) -> Vec<Unit> {
    let c = &CV[j]; let (mau, _) = muoico::chu(j); let mut u = crate::economy::ai_foes(c.c, 4).remove(0); u.f.k = mau.k.clone(); u.f.g = mau.g.clone(); u.f.id = mau.id.clone(); u.f.n = VD[j].chu.into(); u.f.le = c.le.into(); u.f.le2 = String::new(); u.boss = true; u.sks = crate::chieu::chu_sk(j, &u.f); if quai::o(TR[j]).is_some() { u.sp = TR[j]; }
    u.hp *= 1.5 * c.x.0; u.atk *= 1.1 * c.x.1; u.lin *= 1.1 * c.x.1; u.max = u.hp; u.hv = u.hp; let mut o = vec![u];
    for (i, mut v) in crate::economy::ai_foes(c.c, 1).into_iter().take(2).enumerate() { v.f.k = c.ve[i].into(); v.f.g = Some(crate::fx::demo_gene(c.ve[i], (c.c as usize / 9).min(4), VD[j].hoa, "", VD[j].hue + 24.0 * i as f64)); v.f.n = "Vệ tướng".into(); v.f.le2 = String::new(); v.sks = crate::chieu::sk_set(&v.f); v.hp *= 0.80 * c.x.0; v.max = v.hp; v.hv = v.hp; v.atk *= 0.62 * c.x.1; v.lin *= 0.62 * c.x.1; o.push(v); }
    o
}
pub fn tran(j: usize, doi: Vec<Fish>, trai: u32) -> Battle {
    let (h, a) = con_lai(trai); let mut l = dich(j); for u in l.iter_mut() { u.hp *= h; u.max = u.hp; u.hv = u.hp; u.atk *= a; u.lin *= a; } let mut b = Battle::with_foes(0, doi, l, None); let mut n = 0;
    for u in b.u.iter_mut().filter(|u| u.foe) { let (x, y) = if u.boss { (520.0, 260.0) } else { n += 1; if n == 1 { (392.0, 104.0) } else { (386.0, 476.0) } }; u.x = x; u.y = y; } b.vd = Some(j); b.lim = 120.0; b.luat = luat::dang(CV[j].l); b
}
/// quà hạ được lần đầu; `ke` là biểu tượng, dòng lớn, dòng nhỏ
pub struct Qua { pub ngoc: f64, pub ti: f64, pub bn: f64, pub da: (usize, f64), pub eq: usize }
impl Qua { pub fn ke(&self) -> Vec<(String, String, String)> { vec![("ngoc".into(), format!("{:.0}", self.ngoc), "ngọc".into()), (xu_bt(self.da.0).into(), fmt_num(self.da.1), CU[self.da.0].into()), ("ti".into(), format!("{:.0}", self.ti), "Thiên Ti".into()), ("bn".into(), format!("{:.0}", self.bn), "bản nguyên".into()), (format!("eq0{}", self.eq), "Pháp bảo".into(), rk_name(self.eq).into())] } }

impl State {
    /// vị diện kế tiếp còn chưa quy phục
    pub fn cv_ke(&self) -> Option<usize> { (0..10).find(|&i| self.wd.get(i).map_or(true, |w| w.s < 5)) }
    pub fn cv_trai(&self, j: usize) -> u32 { self.wd.get(j).map_or(0, |w| w.s.min(TRAI)) }
    /// chiến lực cần có để đánh ngang sức lúc này
    pub fn cv_can(&self, j: usize) -> f64 { let (h, a) = con_lai(self.cv_trai(j)); (can::CHU[j] * (h * a).sqrt()).round() }
    pub fn cv_qua(&self, j: usize) -> Qua { let t = t_of_c(CV[j].c); let g = (GT[t] + 1).min(3); Qua { ngoc: 30.0 + 10.0 * j as f64, ti: 15.0 + 5.0 * j as f64, bn: (self.w_bn(j, 4) * 3.0).round(), da: (g, (self.dt_gia(g) * 24.0).round()), eq: (t + 1).min(6) } }
    /// hạ xong: phát quà, nhận cờ
    pub fn cv_thang(&mut self, j: usize) -> String {
        let q = self.cv_qua(j); self.ngoc += q.ngoc; self.ti += q.ti; self.bn += q.bn; self.add_l(q.da.1, q.da.0); let e = mk_eq(q.eq); let ten = format!("{} {} +{}", EQN[e.i], rk_name(e.r), e.v); self.bag.push(e); self.wd[j].s = 5; self.st_add("wd", 1.0); self.push_mods();
        format!("{} chịu thua, trao cờ cho bạn! Được {:.0} ngọc, {} {}, {:.0} Thiên Ti, {:.0} bản nguyên và {}.", VD[j].chu, q.ngoc, fmt_num(q.da.1), CU[q.da.0], q.ti, q.bn, ten)
    }
    pub fn lvo_con(&self) -> u8 { LUOT.saturating_sub(self.day.ok.get("lvo").copied().unwrap_or(0)) }
    pub fn lvo_qua(&self, j: usize) -> (f64, f64, f64) { (2.0 + (j / 3) as f64, 3.0, (self.w_bn(j, 3) * 0.5).round()) }
    pub fn lvo_thang(&mut self, j: usize) -> String { let (t, n, b) = self.lvo_qua(j); self.ti += t; self.ngoc += n; self.bn += b; self.st_add("wd", 1.0); format!("{} cười lớn: “Hôm nay ngươi thắng, mai lại tới.” Được {:.0} Thiên Ti, {:.0} ngọc, {:.0} bản nguyên.", VD[j].chu, t, n, b) }
}

impl App {
    /// vào trận: chưa quy phục thì đánh thật, quy phục rồi thì luận võ, đối thủ dốc sức theo đội mình
    pub fn vd_vao(&mut self, j: usize) {
        self.st.qd_fix(); self.st.cho_doi_an(); let team = self.st.team_a(); if team.is_empty() { self.say("Chưa có đội, vào Xếp trận chọn ba con."); return; } let lai = self.st.wd[j].s >= 5; if lai && self.st.lvo_con() == 0 { return; } if !lai && !self.st.w_open(j) { return; }
        for &i in &team { let f = &mut self.st.fish[i]; f.hg = (f.hg - 4.0).max(10.0); } let fs: Vec<Fish> = team.iter().map(|&i| self.st.fish[i].clone()).collect(); let ta = self.st.cp_doi(); let trai = if lai { 0 } else { self.st.cv_trai(j) }; let mut b = tran(j, fs.clone(), trai);
        b.cpd = if lai { let he = suc::vua_suc(&|| tran(j, fs.clone(), 0), suc::GIAY_TRUM, suc::MAT_TRUM); suc::nhan(&mut b, he.0, he.1); *self.st.day.ok.entry("lvo".into()).or_insert(0) += 1; sosuc::nang_len(can::CHU[j], he, ta) } else { self.st.cv_can(j) }; b.quan = self.st.quan(); b.tto = self.st.tt_moi();
        nhatky::tin(format!("{} {}, đã phá {} trại, chiến lực {} gặp {}", if lai { "Luận võ với" } else { "Đánh" }, VD[j].chu, trai, fmt_num(ta), fmt_num(b.cpd))); self.bt = Some(b); self.vd_i = Some(j); self.st.save(); self.open(Panel::Fight); sfx("thunder");
    }
    /// hết trận với chủ vị diện j
    pub fn vd_het(&mut self, j: usize, win: bool) -> String {
        if self.st.wd[j].s >= 5 { return if win { self.st.lvo_thang(j) } else { format!("{} thu chiêu: “Khá lắm, dưỡng sức rồi quay lại.”", VD[j].chu) }; } if win { return self.st.cv_thang(j); }
        let con = self.bt.as_ref().and_then(|b| b.u.iter().find(|u| u.foe && u.boss).map(|u| (u.hp / u.max).max(0.0))).unwrap_or(1.0); let t = self.st.cv_trai(j); format!("Thua rồi, {} còn {:.0}% máu. {}", VD[j].chu, con * 100.0, if t < TRAI { format!("Cho thủy quân phá nốt {} thủy trại thì nó yếu đi nhiều.", TRAI - t) } else { "Lên cấp, đeo pháp bảo tốt hơn rồi quay lại.".into() })
    }
    /// chủ vị diện trong một ô vẽ: tranh nếu có, không thì dáng cá của vị diện
    fn vd_hinh(g: &Gfx, j: usize, x: f32, day: f32, w: f32, h: f32, t: f32, bong: f32) { if quai::o(TR[j]).is_some() { let (rw, rh, _, _) = quai::co(TR[j]); let k = (w / rw).min(h / rh); g.quai(TR[j], x, day, k, 1.0, t, 0.0, 0.0, bong, WHITE); } else { let (f, l) = muoico::chu(j); g.fish(&f.k, &l, x, day - h * 0.5, h * 0.30, -1.0, t, 0.0, 1.0 - bong); } }

    // ---------------- Chinh phạt ----------------
    pub fn e_worlds(&mut self, ui: &mut eg::Ui) {
        self.st.qd_fix(); let w = ui.available_width(); let j = self.vd_i.unwrap_or(self.st.cv_ke().unwrap_or(9)).min(9); let mo = self.st.w_open(j); let xong = self.st.wd[j].s >= 5; let c = hex(WD[j].2); let ta = self.st.cp_doi();
        let (cx, cb, any_) = self.st.cong(); if any_ && cx >= 100.0 && dong_the(ui, "u_qua", WHITE, "Thu", true, |ui| { ui.label(RichText::new("Quà các vị diện gửi về").size(14.5)); da::dong(ui, &[("xu0", fmt_num(cx)), ("bn", fmt_num(cb as f64))], 13.0, C_GOLD); note(ui, "Tích tối đa 12 giờ"); }) { self.st.take_cong(); sfx("coin"); self.st.save(); }
        // sân khấu
        let h = 252.0; let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::VANG, mix(c, BLACK, 0.55), mix(c, BLACK, 0.80)); let kep = cat.intersect(r.shrink(2.5));
        if kep.is_positive() { let (rx, ry) = (r.min.x, r.min.y); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| { let (pi, pc) = muoico::phong(CO0 + j); let day = ry + h - 26.0; g.phong(pi, rx, ry, w, h, day - 6.0, t, if mo { pc } else { mix(pc, BLACK, 0.45) }); let x = rx + w * if xong { 0.57 } else { 0.5 }; g.fx_quang(x, day - 92.0, 150.0, alpha(c, if mo { 0.42 } else { 0.18 })); App::vd_hinh(g, j, x, day, w * 0.70, h - 62.0, t, if mo { 0.0 } else { 0.82 }); if xong { g.co_bay(rx + 30.0, day + 4.0, 1.02, t, c, true, 1.0); } g.nen_truoc(rx, ry, w, h, t, VD[j].nen.0, VD[j].nen.1, VD[j].nen.2); }))); }
        da::de_chu(cat, VD[j].chu, r.center().x, r.min.y + 18.0, 17.0, rgb(0xffe6a8), 0.5, Some(rgb(0x14181f))); da::de_chu(cat, &format!("{} · {}", WD[j].0, if xong { "đã quy phục".to_string() } else if mo { format!("đã phá {}/{} thủy trại", self.st.cv_trai(j), TRAI) } else { format!("hạ {} thì mở", VD[j - 1].chu) }), r.center().x, r.max.y - 15.0, 12.0, WHITE, 0.5, Some(rgb(0x14181f)));
        // mười vị diện, chạm để xem
        let mut chon = None; da::luoi(ui, 10, 10, 48.0, |ui, i, q| { let (o, x) = (self.st.w_open(i), self.st.wd[i].s >= 5); let e = ui.interact(q, ui.id().with(("vd", i)), eg::Sense::click()); reg(&e, WD[i].0, true); if e.clicked() { chon = Some(i); } let cat = ui.clip_rect(); let ci = hex(WD[i].2); let on = i == j; da::khoi(cat, q, if on { da::VANG } else { da::THE }, if on { mix(rgb(0x6d5524), ci, 0.25) } else if o { mix(rgb(0x1f3c43), ci, 0.22) } else { rgb(0x182427) }, if on { rgb(0x2f2612) } else { rgb(0x121c1f) }); if x { let (px, py) = (q.center().x - 8.0, q.max.y - 7.0); self.ov.push((cat, Box::new(move |g: &Gfx, t: f32| g.co_bay(px, py, 0.24, t + i as f32, ci, true, 1.0)))); } else if o { da::vua(ui, q.center().x, q.center().y, &format!("{}", i + 1), 15.0, C_GOLD, q.width(), 0.5); } else { da::hinh(cat, "u_khoa", q.center().x, q.center().y, 20.0, 0.8, 0.0); } });
        if let Some(i) = chon { sfx("tap"); self.vd_i = Some(i); }
        if xong { self.vd_xong(ui, j); return; }
        // so sức và nút đánh
        let dich = self.st.cv_can(j); let trai = self.st.cv_trai(j); let co = mo && !self.st.team_a().is_empty(); let v = if co { self.du_doan(&format!("vd{}.{}", j, trai), |d| tran(j, d, trai)) } else { -1.0 }; let cap = format!("Nên có cấp {}", CV[j].c * 10);
        sosuc::the_so(ui, VD[j].chu, dich, ta, if co { Some(App::doan_chu(v)) } else { None }, &cap); if mo && self.st.team_a().is_empty() { self.the_doi(ui); }
        if mo { if wide_i(ui, "f_lichluyen", &format!("Đánh {}", VD[j].chu), co, true) { self.vd_vao(j); return; } }
        // phần thưởng
        h2(ui, "Hạ được thì nhận"); let q = self.st.cv_qua(j).ke(); da::luoi(ui, 5, 5, 74.0, |ui, i, r| { let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x21424a), rgb(0x152b30)); da::hinh(cat, &q[i].0, r.center().x, r.min.y + 25.0, 36.0, 1.0, 0.0); da::vua(ui, r.center().x, r.min.y + 51.0, &q[i].1, 12.5, C_GOLD, r.width() - 4.0, 0.5); da::vua(ui, r.center().x, r.min.y + 65.0, &q[i].2, 10.5, C_DIM, r.width() - 4.0, 0.5); });
        da::dong(ui, &[("f_chinhphat", format!("Lá cờ {}: cả đàn công, máu +{:.0}% mãi mãi", VD[j].n, CO_SUC * 100.0))], 13.0, C_GREEN);
        // thủy trại
        if mo { let quan = self.st.army_n(); let nut = if trai >= TRAI { vec![] } else if quan > 0.0 { vec![("Phá trại", true, K::Xanh)] } else { vec![("Chiêu binh", true, K::Xanh)] }; let (tp, ap) = (self.st.w_p(j, trai.min(3)), self.st.army_p()); h2(ui, "Thủy trại");
            let l = da::the_hinh(ui, 46.0, 46.0, da::THE, None, &nut, false, |ui| { ui.label(RichText::new(if trai >= TRAI { "Bốn trại đã phá sạch".to_string() } else { format!("Đã phá {}/{} trại", trai, TRAI) }).size(14.5)); da::cham(ui, trai as usize, TRAI as usize, rgb(0xf3cb6b)); note(ui, &if trai >= TRAI { format!("{} yếu hẳn đi, giờ là lúc đánh.", VD[j].chu) } else { format!("Không phá cũng đánh được. Mỗi trại mất đi, {} bớt {:.0}% máu, {:.0}% công.", VD[j].chu, BOT.0 * 100.0, BOT.1 * 100.0) }); if trai < TRAI { da::dong(ui, &[("f_thuyquan", format!("Quân ta {}, trại kế {}", fmt_num(ap), fmt_num(tp)))], 12.5, if ap >= tp { C_GREEN } else { C_DIM }); } }); da::hinh(ui.clip_rect(), "f_thuyquan", l.anh.center().x, l.anh.center().y, 46.0, 1.0, 0.0);
            if l.nut.is_some() { if quan <= 0.0 { self.go(Panel::Army(0)); return; } if let Some(wr) = self.st.war_start(j) { self.war = Some(wr); self.vd_i = Some(j); self.open(Panel::War); self.st.save(); return; } } }
        h2(ui, "Đặc tính"); self.e_luat(ui, CV[j].l);
    }
    /// phần dưới của một vị diện đã quy phục
    fn vd_xong(&mut self, ui: &mut eg::Ui, j: usize) {
        let ch = self.st.wd[j].c.clone(); if ch.is_empty() { txt(ui, &format!("{} đã chịu thua. Nhận cờ rồi định đoạt vị diện này.", VD[j].chu)); if wide_i(ui, "f_chinhphat", if self.st.co_xem(CO0 + j) { "Định đoạt vị diện" } else { "Nhận lá cờ" }, true, true) { self.dinh_doat(j); } return; }
        da::dong(ui, &[("u_ok", format!("{}. Cả đàn công, máu +{:.0}%.", wc_name(&ch), CO_SUC * 100.0))], 13.0, C_GREEN);
        let con = self.st.lvo_con(); let (t, n, b) = self.st.lvo_qua(j); let co = con > 0 && !self.st.team_a().is_empty(); let l = da::the_hinh(ui, 46.0, 46.0, if co { da::VANG } else { da::THE }, None, &[("Luận võ", co, K::Vang)], false, |ui| { ui.label(RichText::new(format!("Luận võ với {}", VD[j].chu)).size(14.5)); da::dong(ui, &[("ti", format!("{:.0}", t)), ("ngoc", format!("{:.0}", n)), ("bn", format!("{:.0}", b))], 13.0, C_GOLD); note(ui, &format!("Đối thủ dốc sức theo đội bạn. Hôm nay còn {}/{} lượt, dùng chung cho mười vị diện.", con, LUOT)); }); da::hinh(ui.clip_rect(), "f_lichluyen", l.anh.center().x, l.anh.center().y, 46.0, 1.0, 0.0); if l.nut.is_some() { self.vd_vao(j); return; }
        let cd = self.st.wd[j].cd; let cho = cd > now_ms(); let an = self.st.army_n(); let nh = if cho { format!("Chờ {:.0} phút", ((cd - now_ms()) / 60000.0).ceil()) } else { "Tuần tra".into() }; let l = da::the_hinh(ui, 46.0, 46.0, da::THE, None, &[(&nh, !cho && an > 0.0, K::Xanh)], false, |ui| { ui.label(RichText::new("Cho thủy quân tuần tra").size(14.5)); note(ui, "Đánh dẹp thủy quái quanh vị diện, thu hạ thạch và bản nguyên."); }); da::hinh(ui.clip_rect(), "f_thuyquan", l.anh.center().x, l.anh.center().y, 46.0, 1.0, 0.0);
        if l.nut.is_some() { if let Some(wr) = self.st.war_start(j) { self.war = Some(wr); self.vd_i = Some(j); self.open(Panel::War); self.st.save(); return; } }
        if wide_i(ui, "t_hanh", "Nghe lại chuyện lá cờ", true, false) { self.ke_truyen(CO0 + j, 0, true); }
    }

    // ---------------- Đế Bá ----------------
    pub fn e_deba(&mut self, ui: &mut eg::Ui) {
        if let Some(i) = self.co_cho() { self.ke_truyen(i, 0, false); return; } self.st.qd_fix(); let w = ui.available_width(); let n = self.st.co_n(); let ke = self.st.cv_ke();
        // gian điện, cờ cắm hai bên
        let h = 188.0; let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::VANG, rgb(0x3b2d4c), rgb(0x141222)); let kep = cat.intersect(r.shrink(2.5)); let co: Vec<usize> = (0..10).filter(|&i| self.st.wd[i].s >= 5).collect();
        if kep.is_positive() { let (rx, ry) = (r.min.x, r.min.y); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| { let (pi, pc) = muoico::phong(MO_DIEN); let day = ry + h - 14.0; g.phong(pi, rx, ry, w, h, day - 8.0, t, pc); g.fx_quang(rx + w / 2.0, day - 80.0, 130.0, Color::new(1.0, 0.80, 0.45, 0.36)); for (z, &j) in co.iter().enumerate().skip(4) { let z = z - 4; g.co_bay(rx + w * (0.05 + 0.155 * z as f32), day - 78.0 - 12.0 * (z % 2) as f32, 0.62, t + z as f32, hex(WD[j].2), true, 1.0); } g.quai("dien", rx + w / 2.0, day, 0.50, 1.0, 0.0, 0.0, 0.0, 0.0, WHITE); for (z, &j) in co.iter().enumerate().take(4) { g.co_bay(rx + w * [0.05, 0.16, 0.75, 0.86][z], day + [0.0, 8.0, 8.0, 0.0][z], 0.80, t + 3.0 * z as f32, hex(WD[j].2), true, 1.0); } g.nen_truoc(rx, ry, w, h, t, "tien", 0.55, 0.45); }))); }
        let Some(db) = self.st.db.clone() else { return self.db_chon(ui, r) }; da::de_chu(cat, &db.n, r.center().x, r.min.y + 18.0, 17.0, rgb(0xffe6a8), 0.5, Some(rgb(0x1a1526)));
        // đang được lợi gì
        h2(ui, "Đế Bá nghiệp đang cho cả tông"); let mat = self.st.quan().map_or("chưa có cờ".to_string(), |q| q.ngan()); let o: [(&str, &str, String); 4] = [("bf_exp", "Tu luyện", format!("+{:.0}%", (self.st.db_exp() - 1.0) * 100.0)), ("xu0", "Linh thạch", format!("+{:.0}%", (self.st.db_gain() - 1.0) * 100.0)), ("sn0", "Công, máu cả đàn", format!("+{:.0}%", CO_SUC * 100.0 * n as f64)), ("f_thuyquan", "Trợ chiến trận boss", mat)];
        da::luoi(ui, 2, 4, 56.0, |ui, i, r| { let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x21424a), rgb(0x152b30)); da::hinh(cat, o[i].0, r.min.x + 27.0, r.center().y, 38.0, 1.0, 0.0); da::vua(ui, r.min.x + 52.0, r.center().y - 10.0, o[i].1, 12.0, C_DIM, r.width() - 58.0, 0.0); da::vua(ui, r.min.x + 52.0, r.center().y + 9.0, &o[i].2, 15.5, C_GOLD, r.width() - 58.0, 0.0); });
        // đích kế tiếp
        if let Some(j) = ke { h2(ui, "Chủ vị diện kế tiếp"); let (ta, dich) = (self.st.cp_doi(), self.st.cv_can(j)); let (mt, mc) = sosuc::muc(ta, dich); let c = hex(WD[j].2); let l = da::the_hinh(ui, 74.0, 74.0, da::VANG, Some((mix(rgb(0x2a4a50), c, 0.22), rgb(0x152b30))), &[("Tới đánh", true, K::Vang)], false, |ui| { da::hang(ui, 19.0, true, |ui| { ui.spacing_mut().item_spacing.x = 7.0; ui.label(RichText::new(VD[j].chu).size(15.0).color(C_GOLD)); }); da::vien(ui, mt, mc); da::dong(ui, &[("f_lichluyen", format!("Chiến lực {}", fmt_num(dich)))], 12.8, C_INK); note(ui, &format!("Nên có cấp {}. Đội bạn {}.", CV[j].c * 10, fmt_num(ta))); }); let a = l.anh; da::khoi(cat, a, da::O_DO, c, mix(c, BLACK, 0.3)); let kep = cat.intersect(a.shrink(2.5)); if kep.is_positive() { self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| App::vd_hinh(g, j, a.center().x, a.max.y - 6.0, a.width() - 6.0, a.height() - 10.0, t, 0.0)))); } if l.nut.is_some() { self.vd_i = Some(j); self.go(Panel::Worlds); return; } }
        // tiên ao
        h2(ui, "Mở rộng tiên ao"); let c = self.st.ao_x(); let du = self.st.bn >= c; let nut = format!("Nâng\n{} bản nguyên", fmt_num(c)); let l = da::the_hinh(ui, 46.0, 46.0, da::THE, None, &[(&nut, du, K::Vang)], false, |ui| { ui.label(RichText::new(format!("{}, cấp {}", db.p, self.st.ao)).size(14.5)); note(ui, "Mỗi cấp: tu luyện và linh thạch +3%, mỗi quân đoàn chứa thêm 60 quân."); da::dong(ui, &[("bn", format!("Đang có {}", fmt_num(self.st.bn.floor())))], 12.5, if du { C_GREEN } else { C_DIM }); }); da::hinh(ui.clip_rect(), "bn", l.anh.center().x, l.anh.center().y, 46.0, 1.0, 0.0); if l.nut.is_some() { self.st.bn -= c; self.st.ao += 1; self.st.push_mods(); sfx("bloom"); self.say(format!("{} lên cấp {}.", db.p, self.st.ao)); self.st.save(); }
        note(ui, "Bản nguyên có từ các chủ vị diện, thủy trại và kỳ ngộ. Còn dùng để thăng căn cốt cho cá: Đệ tử, mục Chỉ số.");
        self.e_co(ui); if self.man.is_some() { return; } let tp = TP.iter().find(|t| t.0 == db.tp).unwrap_or(&TP[0]); h2(ui, tp.1); note(ui, &format!("{} +{}%, tăng theo tông cấp.", tp.2, (self.st.tp_v() * 100.0).round()));
    }
    /// lần đầu ngồi vào ghế: đặt tên, chọn thiên phú
    fn db_chon(&mut self, ui: &mut eg::Ui, r: eg::Rect) {
        da::de_chu(ui.clip_rect(), "Đế Bá thức tỉnh", r.center().x, r.min.y + 18.0, 17.0, rgb(0xffe6a8), 0.5, Some(rgb(0x1a1526)));
        txt(ui, "Cái ghế này trống từ ngày Tổ Long mất. Hạ mười chủ vị diện, gom đủ mười lá cờ: mỗi lá cờ cả đàn mạnh lên mãi, thủy quân mười phương tới giúp mỗi trận boss.");
        let bw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let (mut a, mut b) = (false, false); ui.horizontal(|ui| { a = btn(ui, &format!("Danh hiệu: {}", self.db_n), true, bw); b = btn(ui, &format!("Ao: {}", self.db_p), true, bw); });
        if a { let t = self.db_n.clone(); self.ask_open(AskK::DbN, "Danh hiệu của bạn".into(), t); } if b { let t = self.db_p.clone(); self.ask_open(AskK::DbP, "Tên tiên ao".into(), t); }
        h2(ui, "Chọn một thiên phú"); note(ui, "Tăng theo tông cấp, chọn rồi không đổi được.");
        for (k, n, d) in TP { if row_i(ui, match k { "thon" => "bn", "sat" => "f_thuyquan", _ => "bf_exp" }, n, &format!("{} +{}%", d, (self.st.tp_v() * 100.0).round()), "Chọn", true) { self.st.db = Some(Db { n: self.db_n.clone(), p: self.db_p.clone(), tp: k.into() }); self.st.cong = now_ms(); self.say(format!("{} thức tỉnh!", self.db_n)); self.st.save(); return; } }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn mot_vong() { // phá trại thì yếu đi, hạ xong thì có cờ, có quà, cả đàn mạnh lên, vị diện kế mở ra
        let mut s = State::default(); s.qd_fix(); assert_eq!(s.cv_ke(), Some(0)); let c0 = s.cv_can(0); s.wd[0].s = 2; assert!(s.cv_can(0) < c0 && s.cv_can(0) > c0 * 0.85); assert!(!s.w_open(1)); let (n, t, b, d) = (s.ngoc, s.ti, s.bn, s.bal(1)); s.push_mods(); let f = s.fish[0].clone(); let m = f.bst()[0]; s.cv_thang(0); assert!(s.ngoc > n && s.ti > t && s.bn > b && s.bal(1) > d && s.w_open(1) && s.co_n() == 1 && s.cv_ke() == Some(1)); let m1 = f.bst()[0]; assert!(m1 > m * 1.01, "{} {}", m, m1); s.wd[0].s = 0; s.push_mods();
    }
    #[test]
    fn dich_du() { // mỗi chủ vị diện có hai vệ tướng, chiêu riêng, và chiến lực cần có tăng dần
        for j in 0..10 { let l = dich(j); assert_eq!(l.len(), 3); assert!(l[0].boss && !l[1].boss && l[0].hp > l[1].hp * 1.5); assert_eq!(l[0].sks[0], format!("v{}", j + 1)); assert!(crate::chieu::sk(&l[0].sks[0]).is_some()); for u in &l { assert!(!sp(&u.f.k).is_null(), "{}", u.f.k); } if j > 0 { assert!(can::CHU[j] > can::CHU[j - 1] && CV[j].c > CV[j - 1].c); } }
    }
    #[test]
    fn luan_vo() { let mut s = State::default(); s.qd_fix(); assert_eq!(s.lvo_con(), LUOT); s.day.ok.insert("lvo".into(), 2); assert_eq!(s.lvo_con(), 1); s.day.ok.insert("lvo".into(), 9); assert_eq!(s.lvo_con(), 0); }
}
