// Hộ Tông Đại Trận: đặt linh thạch vào trận ở đáy bể, trận đốt dần và che chở cả tông: tu luyện nhanh hơn, vượt kiếp dễ hơn, cả đàn khỏe hơn, đánh thủy quái đau hơn.
// Đá phẩm nào cũng dùng được ngay từ đầu, đá càng quý trận càng mạnh, nên trung thạch, thượng thạch, tiên thạch nhặt được sớm vẫn có việc để dùng.
use super::*;
use crate::da::{self, rgb, K};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;
use serde::{Deserialize, Serialize};

/// phẩm đá đang đốt (0 hạ, 3 tiên), lúc cháy hết (ms)
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Dtr { pub g: u8, pub e: f64 }
/// tên trận, tu luyện, vượt kiếp (điểm phần trăm), sức cả đàn, sát thương lên thủy quái, màu
pub const TR: [(&str, f64, f64, f64, f64, u32); 4] = [("Thanh Linh Trận", 0.15, 0.0, 0.0, 0.20, 0x6fe8b8), ("Huyền Thủy Trận", 0.30, 3.0, 0.03, 0.40, 0x62b4ff), ("Tử Vi Trận", 0.45, 5.0, 0.06, 0.60, 0xc48aff), ("Hỗn Nguyên Tiên Trận", 0.60, 8.0, 0.10, 1.00, 0xffdc7a)];
/// ba trận nhãn, mỗi nhãn tốn một loại đá và lo một việc: tên, phẩm đá, giá cấp đầu, mỗi cấp đắt lên mấy lần. Đá quý dồn lại hàng vạn viên mà trận đốt không hết thì luyện vào đây
pub const NH: [(&str, usize, f64, f64); 3] = [("Linh Nhãn", 1, 2000.0, 2.6), ("Chiến Nhãn", 2, 800.0, 2.5), ("Thiên Nhãn", 3, 200.0, 2.8)];
pub const NH_TOI: u8 = 10;
/// mỗi cấp trận nhãn cộng thêm cho trận đang cháy: tu luyện (Linh), sức cả đàn (Chiến), vượt kiếp và đánh thủy quái (Thiên)
const NH_X: [f64; 4] = [0.06, 0.01, 1.0, 0.10];
/// đặt trước được nhiều nhất bấy nhiêu giờ
pub const TOI: f64 = 48.0;
const GIO: f64 = 3.6e6;
/// làm tròn hai chữ số đầu cho dễ đọc
fn tron(v: f64) -> f64 { let k = 10f64.powi((v.max(1.0).log10().floor() as i32 - 1).max(0)); (v / k).round() * k }
/// đá phẩm g cháy bao nhiêu viên mỗi giờ khi tông môn có cá cảnh giới c. Đá của giới chưa tới thì tốn rất ít, tới giới ấy rồi thì tăng dần theo cảnh giới
pub fn gia(g: usize, c: u32) -> f64 {
    let t = crate::economy::t_of_c(c.max(1)); let m = |a: u32, x: f64| x.powi(c.saturating_sub(a) as i32);
    tron(match g { 0 => crate::economy::U[t.min(3)] * 25.0 * m(18, 1.15), 1 => 30.0 * m(18, 1.35).min(420.0), 2 => 12.0 * m(33, 1.45), _ => 6.0 * m(42, 8.0) })
}
/// "12 giờ 30 phút"
pub fn gio(h: f64) -> String { let p = (h * 60.0).ceil().max(0.0) as u32; if p >= 60 { if p % 60 == 0 { format!("{} giờ", p / 60) } else { format!("{} giờ {} phút", p / 60, p % 60) } } else { format!("{} phút", p) } }

impl State {
    /// trận nào đang chạy
    pub fn dt_chay(&self) -> Option<usize> { if self.dtr.e > now_ms() { Some(self.dtr.g.min(3) as usize) } else { None } }
    pub fn dt_con(&self) -> f64 { ((self.dtr.e - now_ms()) / GIO).max(0.0) }
    pub fn dt_gia(&self, g: usize) -> f64 { gia(g, self.max_cg()) }
    /// trận g mang lại những gì, đã tính trận nhãn: tu luyện, vượt kiếp (điểm phần trăm), sức cả đàn, sát thương lên thủy quái
    pub fn dt_cong(&self, g: usize) -> [f64; 4] { let q = TR[g.min(3)]; let n = |i: usize| self.dtn[i].min(NH_TOI) as f64; [q.1 + NH_X[0] * n(0), q.2 + NH_X[2] * n(2), q.3 + NH_X[1] * n(1), q.4 + NH_X[3] * n(2)] }
    fn dt_lay(&self, i: usize) -> f64 { self.dt_chay().map_or(0.0, |g| self.dt_cong(g)[i]) }
    pub fn dt_exp(&self) -> f64 { self.dt_lay(0) }
    pub fn dt_kiep(&self) -> f64 { self.dt_lay(1) }
    pub fn dt_suc(&self) -> f64 { self.dt_lay(2) }
    pub fn dt_quai(&self) -> f64 { self.dt_lay(3) }
    /// giá lên cấp kế của trận nhãn i, None nếu đã tột cùng
    pub fn nh_gia(&self, i: usize) -> Option<f64> { let n = self.dtn[i]; if n >= NH_TOI { None } else { Some(tron(NH[i].2 * NH[i].3.powi(n as i32))) } }
    pub fn nh_len(&mut self, i: usize) -> Result<(), String> { let g = NH[i].1; let Some(c) = self.nh_gia(i) else { return Err(format!("{} đã tới cấp cao nhất.", NH[i].0)) }; if !self.pay_l(c, g) { return Err(format!("Cần {} {}, đang có {}.", fmt_num(c), crate::economy::CU[g], fmt_num(self.bal(g).floor()))); } self.dtn[i] += 1; self.st_add("nhan", 1.0); self.push_mods(); Ok(()) }
    /// có trận nhãn nào lên cấp được mà chỉ tốn chưa tới nửa số đá đang có không (để chấm đỏ nhắc)
    pub fn nh_bao(&self) -> bool { (0..3).any(|i| self.nh_gia(i).map_or(false, |c| c * 2.0 <= self.bal(NH[i].1))) }
    /// trận nên đặt lúc này: trận đang cháy, không thì đá quý nhất còn đủ cháy tám giờ
    pub fn dt_nen(&self) -> usize { self.dt_chay().unwrap_or_else(|| (1..4).rev().find(|&g| self.bal(g) >= self.dt_gia(g) * 8.0).unwrap_or(0)) }
    /// phần của khoảng vắng mặt (từ lúc t0 tới giờ) mà trận còn cháy, nhân với mức cộng tu luyện
    pub fn dt_vang(&self, t0: f64) -> f64 { let n = now_ms(); if n <= t0 { return 0.0; } self.dt_cong(self.dtr.g as usize)[0] * ((self.dtr.e.min(n) - t0) / (n - t0)).clamp(0.0, 1.0) }
    /// số đá trả lại nếu đổi sang trận khác lúc này
    pub fn dt_tra(&self) -> f64 { if self.dt_chay().is_some() { (self.dt_con() * self.dt_gia(self.dtr.g.min(3) as usize)).floor() } else { 0.0 } }
    /// đặt thêm h giờ bằng đá phẩm g. Khác phẩm thì phần chưa cháy của trận cũ được trả lại. Sai thì trả về lý do
    pub fn dt_them(&mut self, g: usize, h: f64) -> Result<(), String> {
        let cung = self.dt_chay() == Some(g); let con = if cung { self.dt_con() } else { 0.0 }; if con + h > TOI + 0.01 { return Err(format!("Trận chỉ chứa được {} giờ một lượt.", TOI)); } let c = (self.dt_gia(g) * h).round(); if self.bal(g) < c { return Err(format!("Cần {} {}, đang có {}.", fmt_num(c), crate::economy::CU[g], fmt_num(self.bal(g).floor()))); }
        if !cung { let (cu, t) = (self.dtr.g.min(3) as usize, self.dt_tra()); if t > 0.0 { self.add_l(t, cu); } } self.pay_l(c, g); self.dtr = Dtr { g: g as u8, e: now_ms() + (con + h) * GIO }; self.st_add("dtr", 1.0); self.push_mods(); Ok(())
    }
}

impl Gfx {
    /// trận đồ nằm ở đáy: tâm (x, y), bề rộng w, dẹt det. g phẩm đá, m độ đậm, mat cấp ba trận nhãn. Tám tinh thể trên vành tỏa tia sáng, linh khí bốc lên từ khắp mặt trận, trận nhãn là ba viên đá quý bay vòng
    pub fn dai_tran(&self, x: f32, y: f32, w: f32, det: f32, g: usize, t: f32, m: f32, mat: [u8; 3]) {
        if self.fx.is_none() || m <= 0.01 { return; } let c = Color::from_hex(TR[g.min(3)].5); let nh = 0.88 + 0.12 * (t * 1.6).sin(); let goc = t * (0.05 + 0.02 * g as f32);
        // nền đáy sáng thì nét vàng chìm mất: lót một lớp tối mềm trước
        self.fx_suong(x, y, w * 0.60, w * 0.62 * det, Color::new(0.0, 0.07, 0.12, 0.62 * m)); self.fx_circle(x, y, w * 0.56, det * 1.05, alpha(c, 0.70 * m * nh)); for k in [0.45f32, 1.0] { self.chieu_det("daitran", vec2(x, y), w, det, goc, alpha(mix(c, WHITE, 0.30), 0.95 * m * nh * k), c, 0.0); }
        // trận nhãn: cấp càng cao viên đá càng to, càng sáng; viên ở xa vẽ trước
        let mut v: Vec<(f32, usize)> = (0..3).filter(|&i| mat[i] > 0).map(|i| (t * 0.42 + i as f32 * 2.0944, i)).collect(); v.sort_by(|a, b| a.0.sin().total_cmp(&b.0.sin()));
        for (a, i) in v { let n = mat[i] as f32; let q = Color::from_hex(TR[NH[i].1].5); let p = vec2(x + a.cos() * w * 0.29, y + a.sin() * w * 0.29 * det); let z = w * (0.050 + 0.0045 * n) * (1.0 + 0.16 * a.sin()); let c = vec2(p.x, p.y - z * 1.15 - w * 0.012 * (t * 1.9 + a).sin());
            self.fx_circle(p.x, p.y, z * 1.05, det * 1.05, alpha(q, 0.75 * m)); self.fx_beam(p, c, z * (0.20 + 0.03 * n), alpha(q, (0.35 + 0.05 * n) * m), 0.0, 1.0); self.fx_quang(c.x, c.y, z * (1.5 + 0.10 * n), alpha(q, (0.34 + 0.03 * n) * m)); self.bt(xu_bt(NH[i].1), c.x, c.y, z * 1.5, 0.35 + 0.65 * m, 0.0); if n > 4.0 { self.fx_star(c.x + z * 0.35, c.y - z * 0.40, z * (0.30 + 0.05 * n) * (0.7 + 0.3 * (t * 3.0 + a).sin()), alpha(WHITE, 0.9 * m)); } }
        if self.lq { return; }
        for j in 0..8 { let a = goc + j as f32 * 0.7854 - 1.5708; let p = vec2(x + a.cos() * w * 0.425, y + a.sin() * w * 0.425 * det); let h = w * (0.16 + 0.03 * g as f32) * (0.8 + 0.2 * (t * 2.1 + j as f32 * 1.9).sin()); self.fx_beam(p, p - vec2(0.0, h), 5.0 + 1.8 * g as f32, alpha(c, 0.80 * m), 0.0, 1.0); self.fx_star(p.x, p.y, 11.0 + 2.5 * g as f32, alpha(mix(c, WHITE, 0.5), 0.8 * m)); }
        for j in 0..(10 + 5 * g) { let z = j as f32; let q = (t * (0.10 + 0.07 * (z * 0.37).fract()) + z * 0.618).fract(); let a = z * 2.399; let r = w * 0.44 * ((z * 0.731).fract()).sqrt(); let p = vec2(x + a.cos() * r + (t * 0.9 + z).sin() * 5.0, y + a.sin() * r * det - q * w * 0.62); self.fx_star(p.x, p.y, 4.0 + 6.0 * (z * 0.43).fract(), alpha(mix(c, WHITE, 0.4), (q * 3.1416).sin() * 0.85 * m)); }
    }
}

impl App {
    /// nút Đại trận ở mép trái đầu bể, chỉ có khi đã mở tính năng
    pub fn o_dt(&self) -> Rect { Rect::new(8.0, DINH + 44.0, 60.0, 50.0) }
    pub fn dt_mo(&self) -> bool { self.st.khoa("Hộ Tông Đại Trận").is_none() }
    /// trận đồ ở đáy bể, vẽ trước đàn cá
    pub fn dt_be(&self) { if let Some(g) = self.st.dt_chay() { let o = self.tank(); let m = (self.st.dt_con() as f32 * 60.0).clamp(0.35, 1.0); self.g.dai_tran(o.x + o.w / 2.0, o.y + o.h * 0.865, o.w * 0.98, 0.25, g, self.t, m, self.st.dtn); } }
    pub fn dt_nut(&mut self) {
        if !self.dt_mo() { return; } let r = self.o_dt(); let chay = self.st.dt_chay(); let nhan = match chay { Some(_) => { let p = (self.st.dt_con() * 60.0).ceil() as u32; if p >= 60 { format!("Còn {}g", p / 60) } else { format!("Còn {}p", p) } } None => "Đại trận".into() }; let tat = chay.is_none() && self.st.dtr.e > 0.0 || self.st.nh_bao();
        if self.nut_lon(r.x, r.y, r.w, r.h, "dtr", &nhan, tat as usize) { self.inp.click = None; self.open(Panel::Dt); }
    }
    pub fn e_dt(&mut self, ui: &mut eg::Ui) {
        let w = ui.available_width(); let chay = self.st.dt_chay(); let ch = if self.dt_g > 3 { self.st.dt_nen() } else { self.dt_g }; let nh = self.st.dtn; let h = 206.0; let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let cat = ui.clip_rect(); let mau = Color::from_hex(TR[chay.unwrap_or(ch)].5); da::khoi(cat, r, da::THE, mix(rgb(0x17414b), mau, 0.16), rgb(0x081418));
        let kep = cat.intersect(r.shrink(2.0)); if kep.is_positive() { let f = self.chu_ca(); let g0 = chay.unwrap_or(ch); let m = if chay.is_some() { 1.0 } else { 0.40 }; self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| {
            let (cx, cy) = (r.center().x, r.max.y - 62.0); g.fx_quang(cx, cy - 40.0, 190.0, alpha(Color::from_hex(TR[g0].5), 0.30 * m)); g.dai_tran(cx, cy, w * 0.94, 0.30, g0, t, m, nh); if let Some(f) = &f { let lk = look(f); let ng = !f.hh.is_empty() && f.ng == 0; let y = cy - 62.0 + (t * 1.2).sin() * 4.0; if ng { g.nguoi(&f.k, &lk, &nguoi::dang(f), cx, y, 46.0, 1.0, t, 0.0, 1.0, 0.0); } else { g.fish(&f.k, &lk, cx + 10.0, y, 42.0, 1.0, t, 0.0, 1.0); } }
        }))); }
        let s = match chay { Some(g) => format!("{}, còn {}", TR[g].0, gio(self.st.dt_con())), None => "Trận đang tắt".into() }; da::de_chu(cat, &s, r.center().x, r.min.y + 18.0, 14.5, mix(mau, WHITE, 0.55), 0.5, Some(rgb(0x0c1b1f)));
        note(ui, "Đặt linh thạch vào trận thì trận cháy dần và che chở cả tông, tắt game vẫn cháy. Đá càng quý trận càng mạnh.");
        // bốn loại đá, chạm để chọn
        let mut chon = None; da::luoi(ui, 4, 4, 82.0, |ui, g, r| { let on = g == ch; let c = Color::from_hex(TR[g].5); let q = ui.interact(r, ui.id().with(("dtg", g)), eg::Sense::click()); reg(&q, crate::economy::CU[g], true); if q.clicked() { sfx("tap"); chon = Some(g); } let cat = ui.clip_rect(); da::khoi(cat, r, if on { da::VANG } else { da::THE }, if on { mix(rgb(0x6d5524), c, 0.22) } else { mix(rgb(0x1f3d45), c, 0.10) }, if on { rgb(0x2f2612) } else { rgb(0x12262b) });
            da::hinh(cat, xu_bt(g), r.center().x, r.min.y + 26.0, 42.0, 1.0, 0.0); da::vua(ui, r.center().x, r.max.y - 28.0, crate::economy::CU[g], 12.0, if on { C_GOLD } else { C_INK }, r.width() - 6.0, 0.5); let v = self.st.bal(g).floor(); da::vua(ui, r.center().x, r.max.y - 12.0, &if v >= 1e6 { crate::hud::gon(v) } else { fmt_num(v) }, 12.0, if v >= self.st.dt_gia(g) { C_GREEN } else { C_DIM }, r.width() - 6.0, 0.5); if chay == Some(g) { da::de(cat, "u_ok", r.max.x - 9.0, r.min.y + 9.0, 18.0); } });
        if let Some(g) = chon { self.dt_g = g; }
        { let g = ch; let (ten, .., c) = TR[g]; let [ex, ki, su, qu] = self.st.dt_cong(g); let c = Color::from_hex(c); let l = da::the_hinh(ui, 50.0, 50.0, da::THE, Some((mix(rgb(0x1f3d45), c, 0.18), rgb(0x12262b))), &[], false, |ui| {
            da::hang(ui, 19.0, true, |ui| { ui.spacing_mut().item_spacing.x = 7.0; ui.label(RichText::new(ten).size(15.5).color(c32(mix(c, WHITE, 0.45)))); if chay == Some(g) { da::vien(ui, "Đang chạy", rgb(0x4fae76)); } });
            let mut v = vec![("bf_exp", format!("Tu luyện +{:.0}%", ex * 100.0))]; if ki > 0.0 { v.push(("u_set", format!("Vượt kiếp +{:.0}%", ki))); } if su > 0.0 { v.push(("sn0", format!("Công, máu cả đàn +{:.0}%", su * 100.0))); } v.push(("eq03", format!("Đánh thủy quái +{:.0}%", qu * 100.0))); da::dong(ui, &v, 12.8, C_INK);
            da::dong(ui, &[(xu_bt(g), format!("Cháy {} viên mỗi giờ", fmt_num(self.st.dt_gia(g))))], 12.8, C_GOLD);
        }); da::hinh(ui.clip_rect(), "dtr", l.anh.center().x, l.anh.center().y, 52.0, 1.0, 0.0); }
        // đặt đá
        let g = ch; let gi = self.st.dt_gia(g); let con = if chay == Some(g) { self.st.dt_con() } else { 0.0 }; let mut them = None; let bw = (ui.available_width() - 14.0) / 3.0;
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; for x in [1.0f64, 8.0, 24.0] { let c = gi * x; if da::nut(ui, &format!("{} giờ\n{} {}", x, fmt_num(c), crate::economy::CU[g]), K::Vang, eg::vec2(bw, 46.0), self.st.bal(g) >= c && con + x <= TOI + 0.01, None) { them = Some(x); } } });
        if let Some(x) = them { let cu = self.st.dt_tra(); let doi = chay.filter(|&c| c != g); match self.st.dt_them(g, x) { Ok(()) => { sfx("bloom"); sfx("magic"); nhatky::tin(format!("Đại trận: {} thêm {} giờ, còn {:.1} giờ", TR[g].0, x, self.st.dt_con())); self.say(match doi { Some(c) => format!("{} đã khởi động. Trả lại {} {} chưa cháy.", TR[g].0, fmt_num(cu), crate::economy::CU[c]), None => format!("{} sáng thêm {} giờ.", TR[g].0, x) }); self.st.save(); } Err(m) => self.say(m) } }
        if let Some(c) = chay.filter(|&c| c != g) { note(ui, &format!("Đổi sang trận này thì {} {} chưa cháy của {} được trả lại.", fmt_num(self.st.dt_tra()), crate::economy::CU[c], TR[c].0)); } else { note(ui, &format!("Trận chứa được nhiều nhất {} giờ một lượt. Cá lên cảnh giới cao thì trận tốn nhiều đá hơn.", TOI)); }
        // ba trận nhãn
        h2(ui, "Ba trận nhãn"); note(ui, "Luyện một lần dùng mãi, trận nào đang cháy cũng được cộng thêm. Trận tắt thì trận nhãn cũng ngủ.");
        for i in 0..3 {
            let (ten, da_, ..) = NH[i]; let n = self.st.dtn[i].min(NH_TOI); let gia = self.st.nh_gia(i); let c = Color::from_hex(TR[da_].5); let ke = |n: f64| match i { 0 => vec![("bf_exp", format!("Tu luyện +{:.0}%", NH_X[0] * 100.0 * n))], 1 => vec![("sn0", format!("Công, máu +{:.0}%", NH_X[1] * 100.0 * n))], _ => vec![("u_set", format!("Vượt kiếp +{:.0}%", NH_X[2] * n)), ("eq03", format!("Đánh thủy quái +{:.0}%", NH_X[3] * 100.0 * n))] };
            let nhan = match gia { Some(c) => format!("{}\n{} {}", if n == 0 { "Khai nhãn" } else { "Luyện" }, fmt_num(c), crate::economy::CU[da_]), None => "Tột cùng".into() }; let nut = [(nhan.as_str(), gia.map_or(false, |c| self.st.bal(da_) >= c), K::Vang)];
            let l = da::the_hinh(ui, 46.0, 50.0, da::THE, Some((mix(rgb(0x1f3d45), c, 0.14), rgb(0x12262b))), &nut, false, |ui| {
                da::hang(ui, 19.0, true, |ui| { ui.spacing_mut().item_spacing.x = 8.0; ui.label(RichText::new(ten).size(15.0).color(c32(mix(c, WHITE, 0.45)))); ui.label(RichText::new(if n > 0 { format!("cấp {}", n) } else { "chưa khai".into() }).size(12.8).color(C_DIM)); });
                da::cham(ui, n as usize, NH_TOI as usize, c); if n > 0 { da::dong(ui, &ke(n as f64), 12.8, C_INK); } if gia.is_some() { note(ui, &format!("Cấp {}: {}", n + 1, ke(n as f64 + 1.0).iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(", ").to_lowercase())); }
            });
            da::hinh(ui.clip_rect(), xu_bt(da_), l.anh.center().x, l.anh.center().y, 50.0, if n > 0 { 1.0 } else { 0.55 }, 0.0);
            if l.nut.is_some() { match self.st.nh_len(i) { Ok(()) => { sfx("bloom"); sfx("magic"); nhatky::tin(format!("Trận nhãn: {} lên cấp {}", ten, self.st.dtn[i])); self.say(format!("{} lên cấp {}. {}{}.", ten, self.st.dtn[i], ke(self.st.dtn[i] as f64).iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(", "), if chay.is_some() { "" } else { " khi trận cháy" })); self.st.save(); } Err(m) => self.say(m) } }
        }
        if wide_i(ui, "f_tientrang", "Tiền trang, đổi các loại linh thạch", self.st.khoa("Tiền trang").is_none(), false) { self.go(Panel::Bank); }
    }
    /// con cá đang đứng giữa màn hình chính
    pub fn chu_ca(&self) -> Option<Fish> { self.st.find(&self.chu).map(|i| self.st.fish[i].clone()) }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn dat_da_vao_tran() {
        let mut s = State::default(); let e0 = s.exp_rate(0); assert_eq!(s.dt_chay(), None); assert!(s.dt_them(1, 8.0).is_err()); s.add_l(1000.0, 1); let c = s.dt_gia(1); s.dt_them(1, 8.0).unwrap(); assert_eq!(s.dt_chay(), Some(1)); assert_eq!(s.bal(1), 1000.0 - c * 8.0); assert!((s.dt_con() - 8.0).abs() < 0.01); assert!((s.exp_rate(0) / e0 - 1.30).abs() < 1e-6);
        // cùng phẩm thì cộng dồn, có trần; khác phẩm thì trả lại phần chưa cháy
        s.dt_them(1, 24.0).unwrap(); assert!((s.dt_con() - 32.0).abs() < 0.01); assert!(s.dt_them(1, 24.0).is_err()); s.add_l(100.0, 3); s.dt_them(3, 1.0).unwrap(); assert_eq!(s.dt_chay(), Some(3)); assert!((s.bal(1) - 1000.0).abs() <= 1.0, "{}", s.bal(1)); assert!(s.kp_ct(0).iter().any(|x| x.0 == "Hộ Tông Đại Trận" && x.1 == 8.0));
        s.dtr.e = now_ms() - 1.0; assert_eq!(s.dt_chay(), None); assert_eq!(s.exp_rate(0), e0); assert_eq!(s.dt_tra(), 0.0);
    }
    #[test]
    fn vang_mat_tinh_dung_phan() { let mut s = State::default(); let n = now_ms(); s.dtr = Dtr { g: 2, e: n - GIO }; assert!((s.dt_vang(n - 4.0 * GIO) - TR[2].1 * 0.75).abs() < 1e-3); s.dtr.e = n + GIO; assert!((s.dt_vang(n - 4.0 * GIO) - TR[2].1).abs() < 1e-6); s.dtr = Dtr::default(); assert_eq!(s.dt_vang(n - GIO), 0.0); }
    #[test]
    fn luyen_tran_nhan() {
        let mut s = State::default(); let e0 = s.exp_rate(0); assert!(s.nh_len(0).is_err()); s.add_l(1e6, 1); s.add_l(1e6, 2); s.add_l(1e6, 3); let c = s.nh_gia(0).unwrap(); s.nh_len(0).unwrap(); assert_eq!(s.bal(1), 1e6 - c); assert!(s.nh_gia(0).unwrap() > c * 2.0);
        assert_eq!(s.exp_rate(0), e0, "trận tắt thì trận nhãn không cộng gì"); s.dt_them(1, 1.0).unwrap(); assert!((s.exp_rate(0) / e0 - 1.36).abs() < 1e-6); s.nh_len(1).unwrap(); s.nh_len(2).unwrap(); assert!((s.dt_suc() - 0.04).abs() < 1e-9 && (s.dt_kiep() - 4.0).abs() < 1e-9 && (s.dt_quai() - 0.50).abs() < 1e-9);
        s.dtn = [NH_TOI; 3]; assert!((0..3).all(|i| s.nh_gia(i).is_none() && s.nh_len(i).is_err())); let mut s = State::default(); assert_eq!(s.dt_nen(), 0); s.add_l(1e4, 1); s.add_l(1e4, 3); assert_eq!(s.dt_nen(), 3);
    }
    #[test]
    fn gia_tang_dan() { for g in 0..4 { for c in 1..45u32 { assert!(gia(g, c + 1) >= gia(g, c), "{} {}", g, c); } } for g in 0..3 { assert!(TR[g + 1].1 > TR[g].1 && TR[g + 1].3 > TR[g].3); } }
}
