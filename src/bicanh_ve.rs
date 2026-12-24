// Trang Bí cảnh: chọn vùng và di vật (`e_bc`), chuyến đang đi (`e_bd`: bản đồ, thẻ phúc, chuyện lạ, tổng kết) và cảnh nhận di vật. Luật chơi ở bicanh.rs.
use super::*;
use crate::bicanh::*;
use crate::chuong::{CH, SO};
use crate::da::{self, rgb, K};
use crate::tro::hai_nut;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// màu nền thẻ và màu nhấn của năm hệ phúc
const HE: [(u32, u32, u32); 5] = [(0x8a6c2a, 0x33270f, 0xffdc7a), (0x2c7242, 0x10291a, 0x9affa8), (0x215f92, 0x0d2540, 0x8ad8ff), (0x94382a, 0x36120f, 0xffa07a), (0x74582f, 0x2a1f12, 0xf0cc8a)];
const HEB: [&str; 5] = ["le_kim", "le_moc", "le_thuy", "le_hoa", "le_tho"];
const HEN: [&str; 5] = ["Kim", "Mộc", "Thủy", "Hỏa", "Thổ"];
/// trạng thái của trang: vùng, độ khó đang chọn; lời báo; lúc bước, từ ô nào; giờ vào trận; lần chạm rút lui đầu tiên
#[derive(Default)]
pub struct Tt { pub i: Option<usize>, pub d: Option<usize>, pub loi: String, pub t0: f32, pub tu: Option<(usize, usize)>, pub ht: f32, pub rut: f32, pub he: (f64, f64), /** các trang đứng sau, nhớ lại trong lúc diễn cảnh nhận di vật */ pub ve: Vec<Panel> }

/// chữ canh giữa, tối đa `n` dòng; trả về bề cao
fn chu_n(ui: &eg::Ui, cx: f32, y: f32, t: &str, z: f32, c: eg::Color32, w: f32, n: usize) -> f32 { let mut j = eg::text::LayoutJob::simple(t.into(), eg::FontId::proportional(z), c, w); j.halign = eg::Align::Center; j.wrap.max_rows = n; let g = ui.painter().layout_job(j); let h = g.size().y; ui.painter().galley(eg::pos2(cx, y), g, c); h }

impl App {
    fn bc_i(&self) -> usize { self.bdu.i.unwrap_or(self.st.chi()).min(self.st.chi()) }
    fn bc_d(&self, i: usize) -> usize { self.bdu.d.unwrap_or(self.st.bi_do(i)).min(self.st.bi_do(i)) }
    /// đoán cơ hội đi hết chuyến: cho máy đi thử tám lần, nhớ kết quả
    fn du_bi(&mut self, i: usize, d: usize) -> f32 {
        let doi = self.st.team_a(); if doi.is_empty() { return -1.0; } let khoa = format!("bc{}-{}|{:.0}|{}", i, d, doi.iter().map(|&j| self.st.fish[j].cp()).sum::<f64>().max(1.0).ln() * 40.0, doi.iter().map(|&j| self.st.fish[j].id.as_str()).collect::<Vec<_>>().join(",")); if self.dd.0 == khoa { return self.dd.1; }
        let he = self.st.bi_he(i); self.bdu.he = he; let w = (0..8u64).filter(|h| { let (mut b, f) = self.st.bi_thu(i, d, h * 7919 + 11, he); b.tu_di(&f, false) }).count(); let v = w as f32 / 8.0; self.dd = (khoa, v); v
    }
    pub fn e_bc(&mut self, ui: &mut eg::Ui) {
        let w = ui.available_width(); let i = self.bc_i(); let d = self.bc_d(i); let lu = &LU[i]; let sao = self.st.dv_sao(i);
        if let Some(b) = self.st.bi.as_ref() { let (n, r, k) = (MP[b.i].n, b.di.len(), DK[b.d].0); let l = da::the_hinh(ui, 44.0, 44.0, da::VANG, Some((rgb(0x4a3c1c), rgb(0x241d10))), &[("Đi tiếp", true, K::Vang)], false, |ui| { ui.label(RichText::new(format!("Đang đi dở: {}", n)).size(14.5)); note(ui, &format!("Tầng {}/{}, độ khó {}", r, TANG, k)); }); da::hinh(ui.clip_rect(), "f_bicanh", l.anh.center().x, l.anh.center().y, 48.0, 1.0, 0.0); if l.nut.is_some() { self.go(Panel::Bd); return; } }
        self.leg(ui, LegK::Bc(i), w * 0.60);
        let l = da::the_hinh(ui, 36.0, 36.0, da::THE, Some((rgb(0x2a2d38), rgb(0x181b23))), &[], false, |ui| { ui.label(RichText::new(format!("Luật vùng: {}", lu.t)).size(14.0)); note(ui, lu.m); }); da::hinh(ui.clip_rect(), lu.bi, l.anh.center().x, l.anh.center().y, 38.0, 1.0, 0.0);
        // độ khó
        let mo = self.st.bi_do(i); let mut chon = None; da::luoi(ui, 3, 3, 52.0, |ui, j, r| { let co = j <= mo; let on = j == d; let q = ui.interact(r, ui.id().with(("bcd", j)), if co { eg::Sense::click() } else { eg::Sense::hover() }); reg(&q, DK[j].0, co); if q.clicked() { sfx("tap"); chon = Some(j); } let cat = ui.clip_rect(); let c = [0x2f7a5a, 0x8a6a2a, 0x8a3428][j]; da::khoi(cat, r, if on { da::VANG } else { da::THE }, if on { rgb(c) } else if co { rgb(0x1f3c43) } else { rgb(0x182427) }, if on { mix(rgb(c), BLACK, 0.55) } else { rgb(0x121c1f) }); da::vua(ui, r.center().x, r.min.y + 17.0, DK[j].0, 14.5, if co { C_INK } else { C_DIM }, r.width() - 8.0, 0.5); for k in 0..=j { let x = r.center().x + (k as f32 - j as f32 / 2.0) * 17.0; da::hinh(cat, if co { "u_sao" } else { "u_khoa" }, x, r.max.y - 14.0, 16.0, if co { 1.0 } else { 0.6 }, if (j as u8) < sao { 0.0 } else { 0.9 }); } });
        if let Some(j) = chon { self.bdu.d = Some(j); }
        // di vật của vùng và cơ hội
        let v = self.du_bi(i, d); let (dc, dm) = App::doan_chu(v); let s2 = (d as u8 + 1).max(sao); let l = da::the_hinh(ui, 56.0, 56.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new(if sao > 0 { DV[i].t } else { "Di vật chưa rõ" }).size(14.5).color(C_GOLD)); note(ui, &if sao >= 3 { format!("{}. Đã đủ ba sao.", dv_mo(i, 3)) } else if sao > d as u8 { format!("{}. Qua độ khó cao hơn để thêm sao.", dv_mo(i, sao)) } else { format!("Qua độ khó này: {}", dv_mo(i, s2)) }); });
        let cat = ui.clip_rect(); let o = l.anh; let bong = if sao > 0 { 0.0 } else { 0.9 }; self.ov.push((cat, Box::new(move |g: &Gfx, t: f32| g.quai_o(&format!("dv{}", i), o.min.x, o.min.y, o.width(), o.height(), t, bong, WHITE))));
        let (r, _) = ui.allocate_exact_size(eg::vec2(w, 22.0), eg::Sense::hover()); let x = r.min.x + 2.0 + da::vua(ui, r.min.x + 2.0, r.center().y, "Cơ hội đi hết:", 13.0, C_INK, 200.0, 0.0) + 8.0; da::vien_tai(ui, x, r.center().y, dc, dm);
        if v >= 0.0 && v <= 0.25 { note(ui, if i > 0 { "Đội còn yếu so với vùng này. Thử vùng trước, hoặc luyện thêm rồi quay lại." } else { "Đội còn non. Cho cá ăn, lên cấp thêm rồi hãy vào." }); }
        if v >= 0.0 && self.bdu.he.0 * self.bdu.he.1 > 1.6 { note(ui, "Đội bạn mạnh vượt xa vùng này nên quái trong bí cảnh cũng mạnh lên theo."); }
        let con = self.st.bi_con(); let co = con > 0 && self.st.bi.is_none(); let doi = !self.st.team_a().is_empty();
        let lab = if self.st.bi.is_some() { "Còn chuyến đang dở".to_string() } else if con == 0 { "Hết lượt hôm nay".into() } else if !doi { "Chọn đội ra trận".into() } else { format!("Vào bí cảnh, còn {} lượt", con) };
        if wide_i(ui, "f_bicanh", &lab, co, true) { if !doi { self.go(Panel::Pass); return; } if self.st.bi_vao(i, d) { nhatky::tin(format!("Vào bí cảnh {} độ khó {}", MP[i].n, DK[d].0)); self.st.save(); self.bdu.loi = String::new(); self.bdu.tu = None; self.bdu.ht = 0.0; self.go(Panel::Bd); sfx("bloom"); } return; }
        if (d as u8) < sao { if wide_i(ui, "u_nhanh", "Quét nhanh, nhận quà ngay", co && doi, false) { let q = self.st.bi_quet(i, d); if !q.is_empty() { self.say(format!("Quét xong: {}.", q.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(", "))); sfx("coin"); self.st.save(); } } }
        note(ui, "Bảy tầng, tự chọn đường. Máu giữ nguyên qua các trận, thắng thì được chọn phúc. Gục giữa đường chỉ giữ được nửa túi quà.");
        // 25 vùng
        let tong: u32 = self.st.dvt.iter().map(|x| *x as u32).sum(); h2(ui, &format!("25 di vật ({}/75 sao)", tong)); let chi = self.st.chi(); let mut toi = None;
        da::luoi(ui, 5, SO, 84.0, |ui, j, r| { let co = j <= chi; let s = self.st.dv_sao(j); let on = j == i; let q = ui.interact(r, ui.id().with(("bcv", j)), if co { eg::Sense::click() } else { eg::Sense::hover() }); reg(&q, MP[j].n, co); if q.clicked() { sfx("tap"); toi = Some(j); } let cat = ui.clip_rect(); if !cat.intersects(r) { return; } da::khoi(cat, r, if on { da::VANG } else { da::THE }, if on { rgb(0x5a4720) } else if s > 0 { rgb(0x2b5e66) } else if co { rgb(0x1f3c43) } else { rgb(0x182427) }, if on { rgb(0x2a2110) } else if s > 0 { rgb(0x173a40) } else { rgb(0x121c1f) });
            let o = eg::Rect::from_center_size(eg::pos2(r.center().x, r.min.y + 33.0), eg::vec2(50.0, 50.0)); if co { let bo = if s > 0 { 0.0 } else { 0.88 }; self.ov.push((cat, Box::new(move |g: &Gfx, _| g.quai_o(&format!("dv{}", j), o.min.x, o.min.y, 50.0, 50.0, 0.0, bo, WHITE)))); } else { da::hinh(cat, "u_khoa", o.center().x, o.center().y, 24.0, 0.7, 0.4); }
            for k in 0..3u8 { da::hinh(cat, "u_sao", r.center().x + (k as f32 - 1.0) * 15.0, r.max.y - 11.0, 14.0, if co { 1.0 } else { 0.4 }, if k < s { 0.0 } else { 0.95 }); } da::vua(ui, r.min.x + 9.0, r.min.y + 11.0, &format!("{}", j + 1), 11.0, C_DIM, 22.0, 0.0); });
        if let Some(j) = toi { self.bdu.i = Some(j); self.bdu.d = None; self.sv.insert(format!("{:?}", self.panel), 0.0); }
        if tong > 0 { h2(ui, "Tác dụng đang có"); let mut da_ = vec![]; for x in DV.iter() { if da_.contains(&x.k) { continue; } da_.push(x.k); let v = self.st.dvx(x.k); if v > 0.0 { let l = DV.iter().position(|d| d.k == x.k).unwrap(); let bi = match x.k { "cong" => "sn0", "mau" => "sn1", "exp" => "bf_exp", "da" => "xu0", "khoang" => "f_mo", "no" => "noan", "vuon" => "f_vuon", "tg" => "f_thegioi", "lua" => "nbh", "bc" => "f_bicanh", "tam" => "nd_than", _ => "f_vuotai" }; let _ = l; dong_the(ui, bi, WHITE, "", false, |ui| { ui.label(RichText::new(dv_cau(x.k, v)).size(13.5)); }); } } }
    }
    /// cửa vào của vùng: xoáy nước giữa cảnh, di vật nổi bên trong
    pub fn bc_ve(&self, i: usize, x: f32, y: f32, w: f32, h: f32) {
        let g = &self.g; let t = self.t; let c = &CH[i]; self.nen_chuong(i, x, y, w, h); self.canh_chuong(i, x, y, w, h, y + h - 14.0, 0.62); g.rect(x, y, w, h, Color::new(0.0, 0.02, 0.05, 0.34)); let (cx, cy) = (x + w / 2.0, y + h * 0.56); let sao = self.st.dv_sao(i);
        g.fx_quang(cx, cy, 150.0, Color::new(0.45, 0.75, 1.0, 0.55)); g.fx_vortex(cx, cy, 84.0, 0.94, Color::new(0.25, 0.45, 1.0, 0.95), Color::new(0.75, 1.0, 1.0, 1.0), 1.0); g.fx_circle(cx, cy, 92.0, 0.96, Color::new(0.7, 0.95, 1.0, 0.75)); for j in 0..12 { let z = j as f32; let q = (t * 0.22 + z * 0.083).fract(); let a = z * 2.4 + t * 0.5; let r = 96.0 * (1.0 - q) + 8.0; g.fx_star(cx + a.cos() * r, cy + a.sin() * r * 0.92, 13.0 * q.min(1.0 - q) * 2.0, Color::new(0.85, 0.97, 1.0, 0.9)); }
        let k = 1.12; let yy = cy + (t * 1.5).sin() * 4.0; if sao > 0 { g.fx_star(cx, yy, 120.0, Color::new(1.0, 0.92, 0.6, 0.45)); } g.quai(&format!("dv{}", i), cx, yy, k, 1.0, 0.0, 0.0, 0.0, if sao > 0 { 0.0 } else { 0.92 }, WHITE); if sao == 0 { g.chu_noi("?", cx, yy + 13.0, 38.0, Color::new(0.85, 0.95, 1.0, 0.95)); }
        g.nen_truoc(x, y, w, h, t, c.nen.0, c.nen.1, c.nen.2); let s = MP[i].n; let mut z = 23.0; while g.ttw_zoom(s, z) > w - 34.0 && z > 13.0 { z -= 0.5; } let tw = g.ttw_zoom(s, z); g.chu_noi(s, x + 14.0 + tw / 2.0, y + 32.0, z, rgb(0xfbe3a6)); for j in 0..3u8 { g.bt("u_sao", x + 23.0 + j as f32 * 21.0, y + 52.0, 20.0, 1.0, if j < sao { 0.0 } else { 0.95 }); }
    }

    // ---------------- chuyến đang đi ----------------
    pub fn e_bd(&mut self, ui: &mut eg::Ui) {
        if self.bt.as_ref().map_or(false, |b| b.bc.is_some() && b.end == 0) { self.open(Panel::Fight); return; }
        let Some(b) = self.st.bi.clone() else { self.open(Panel::Bc); return }; match b.cho { PHUC => self.e_bd_phuc(ui, &b), CHUYEN => self.e_bd_la(ui, &b), THANG | GUC => self.e_bd_het(ui, &b), _ => self.e_bd_duong(ui, &b) }
    }
    /// ba con trong đội với thanh máu
    fn e_bd_doi(&mut self, ui: &mut eg::Ui, b: &Bi) {
        let ds: Vec<(Option<Fish>, f64)> = b.ids.iter().zip(&b.hp).map(|(id, h)| (self.st.find(id).map(|i| self.st.fish[i].clone()), *h)).collect(); let n = ds.len().max(1);
        da::luoi(ui, n.max(2), n, 50.0, |ui, j, r| { let (f, h) = &ds[j]; let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, if *h > 0.0 { rgb(0x21424a) } else { rgb(0x2a1a1c) }, if *h > 0.0 { rgb(0x152b30) } else { rgb(0x170f11) }); let p = eg::Rect::from_min_size(r.min + eg::vec2(5.0, 5.0), eg::vec2(40.0, 40.0)); if let Some(f) = f { self.chan_dung(cat, p, f, if *h > 0.0 { 1.0 } else { 0.35 }); } if *h <= 0.0 { da::de(cat, "u_so", p.center().x, p.center().y, 26.0); }
            let x = p.max.x + 6.0; let tw = r.max.x - x - 7.0; da::vua(ui, x, r.min.y + 16.0, f.as_ref().map_or("Đã rời đi", |f| f.n.as_str()), 12.5, if *h > 0.0 { C_INK } else { C_DIM }, tw, 0.0); let t0 = eg::Rect::from_min_size(eg::pos2(x, r.max.y - 19.0), eg::vec2(tw, 11.0)); da::khoi(cat, t0, da::RANH, rgb(0x0a1518), rgb(0x14262b)); if *h > 0.02 { let c = if *h > 0.5 { rgb(0x4fe0a0) } else if *h > 0.25 { rgb(0xffc84a) } else { rgb(0xff6a5a) }; da::khoi(cat, eg::Rect::from_min_size(t0.min + eg::vec2(1.0, 1.0), eg::vec2(((t0.width() - 2.0) * *h as f32).max(9.0), 9.0)), da::DAY, mix(c, WHITE, 0.2), mix(c, BLACK, 0.2)); } });
    }
    /// hàng phúc đang có, chạm để xem; năm ô cộng hưởng khi đủ
    fn e_bd_co(&mut self, ui: &mut eg::Ui, b: &Bi) {
        if b.ph.is_empty() { return; } let p = b.pt(); let cot = 9; let mut xem = None; let n = b.ph.len();
        da::luoi(ui, cot, n, 36.0, |ui, j, r| { let q = &PH[b.ph[j] as usize]; let c = HE[q.e]; let k = ui.interact(r, ui.id().with(("phc", j)), eg::Sense::click()); reg(&k, q.t, true); if k.clicked() { sfx("tap"); xem = Some(j); } let cat = ui.clip_rect(); da::khoi(cat, r, if p.ch[q.e] { da::VANG } else { da::O_DO }, rgb(c.0), rgb(c.1)); da::hinh(cat, q.bi, r.center().x, r.center().y, 27.0, 1.0, 0.0); });
        if let Some(j) = xem { let q = &PH[b.ph[j] as usize]; self.bdu.loi = format!("{} (hệ {}): {}.", q.t, HEN[q.e], q.m); }
        for e in 0..5 { if p.ch[e] { let (r, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), 18.0), eg::Sense::hover()); da::hinh(ui.clip_rect(), HEB[e], r.min.x + 9.0, r.center().y, 17.0, 1.0, 0.0); da::vua(ui, r.min.x + 22.0, r.center().y, &format!("Cộng hưởng {}: {}", CHU[e].0, CHU[e].1), 12.0, c32(rgb(HE[e].2)), r.width() - 24.0, 0.0); } }
    }
    fn e_bd_tui(&self, ui: &mut eg::Ui, b: &Bi) { let l = tui_dong(b); if l.is_empty() { return; } let mut v: Vec<(&str, String)> = vec![("", "Túi quà:".into())]; v.extend(l.iter().map(|(a, c)| (a.as_str(), c.clone()))); da::dong(ui, &v, 12.5, C_GOLD); }
    fn e_bd_duong(&mut self, ui: &mut eg::Ui, b: &Bi) {
        let hang = (b.ph.len() + 8) / 9; let ch = b.pt().ch.iter().filter(|x| **x).count(); let duoi = 50.0 + 44.0 + 40.0 + 24.0 + 44.0 + hang as f32 * 43.0 + ch as f32 * 25.0; let h = (ui.clip_rect().height() - duoi).clamp(330.0, 560.0); self.leg(ui, LegK::Bd, h);
        let tr = b.cho == TRAN; if tr && self.bdu.ht > 0.0 && self.t >= self.bdu.ht { self.bdu.ht = 0.0; self.bd_danh(); return; }
        let s = if tr { let o = b.o_day().unwrap_or(O::Quai).ten().1; if b.bo > 0 { format!("Trận với {} còn dở. Vào lại thì cả đội mất 10% máu.", o.to_lowercase()) } else { format!("Gặp {} chặn đường!", o.to_lowercase()) } } else if self.bdu.loi.is_empty() { if b.di.is_empty() { format!("Luật vùng {}: {}", LU[b.i].t, LU[b.i].m) } else { "Chạm một ô sáng để đi tiếp.".into() } } else { self.bdu.loi.clone() };
        let (r, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), 34.0), eg::Sense::hover()); let mut j = eg::text::LayoutJob::simple(s, eg::FontId::proportional(13.2), C_INK, r.width()); j.wrap.max_rows = 2; let g = ui.painter().layout_job(j); let gh = g.size().y; ui.painter().galley(eg::pos2(r.min.x, r.center().y - gh / 2.0), g, C_INK);
        self.e_bd_doi(ui, b); self.e_bd_co(ui, b); self.e_bd_tui(ui, b);
        if tr && self.bdu.ht <= 0.0 { if wide_i(ui, "f_lichluyen", "Vào trận", true, true) { self.bd_danh(); } return; }
        let hoi = self.bdu.rut > 0.0 && self.t - self.bdu.rut < 3.5; let co = !b.di.is_empty() && !tr; match hai_nut(ui, ("Xem luật vùng", K::Xanh, true), (if hoi { "Chạm nữa để rút" } else { "Rút lui, giữ quà" }, if hoi { K::Vang } else { K::Toi }, co)) { Some(0) => { let l = b.lu_tran(); self.bdu.loi = format!("{}: {}", l.t, l.m); } Some(1) => if hoi { self.bdu.rut = 0.0; self.bd_nhan(); } else { self.bdu.rut = self.t; }, _ => {} }
    }
    /// bước tới ô c của tầng kế
    fn bd_toi(&mut self, c: usize) {
        let tu = self.st.bi.as_ref().and_then(|b| b.di.len().checked_sub(1).map(|r| (r, b.di[r] as usize))); let Some(b) = self.st.bi.as_mut() else { return }; let s = b.toi(c); let tr = b.cho == TRAN; self.bdu.tu = tu; self.bdu.t0 = self.t; self.bdu.loi = s; self.bdu.rut = 0.0; self.bdu.ht = if tr { self.t + 0.85 } else { 0.0 }; sfx(match b.o_day() { Some(O::Ruong) => "coin", Some(O::Suoi) => "drop", Some(O::Bia) => "bloom", Some(O::La) => "tick", _ => "cast" }); self.st.save();
    }
    fn bd_danh(&mut self) {
        let doi = self.st.bi_doi(); let Some(b) = self.st.bi.as_mut() else { return }; if b.cho != TRAN { return; } if b.bo > 0 { for h in b.hp.iter_mut().filter(|h| **h > 0.0) { *h = (*h - 0.10).max(0.05); } } b.bo += 1; let ten = b.o_day().unwrap_or(O::Quai).ten().1; let Some(t) = b.dung_tran(&doi) else { b.cho = GUC; self.st.save(); return };
        nhatky::tin(format!("Bí cảnh tầng {}: {}", b.di.len(), ten)); self.st.save(); self.bt = Some(t); self.open(Panel::Fight); sfx("thunder");
    }
    /// ghi kết quả trận trong bí cảnh, gọi từ `fight_end`
    pub fn bd_xong(&mut self, thang: bool) -> String { let doi = self.st.bi_doi(); let (Some(b), Some(t)) = (self.st.bi.as_mut(), self.bt.as_ref()) else { return String::new() }; let s = b.xong_tran(t, thang, &doi); self.bdu.loi = String::new(); s }
    /// các thẻ phúc
    fn e_bd_phuc(&mut self, ui: &mut eg::Ui, b: &Bi) {
        let w = ui.available_width(); let dau = b.di.is_empty(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 54.0), eg::Sense::hover()); let (cx, y) = (r.center().x, r.min.y); let tua = if dau { "Chọn phúc mở đầu" } else { "Chọn một phúc" }; let phu = if dau && b.kp > 1 { format!("Còn {} lần chọn trước khi lên đường", b.kp) } else if dau { "Phúc theo cả đội tới hết chuyến".to_string() } else if self.bdu.loi.is_empty() { format!("{} phúc cùng hệ thì cộng hưởng", b.l().ch) } else { self.bdu.loi.clone() };
        self.ov.push((ui.clip_rect(), Box::new(move |g: &Gfx, _| { g.chu_noi(tua, cx, y + 26.0, 25.0, rgb(0xfbe3a6)); }))); da::vua(ui, cx, y + 45.0, &phu, 12.8, C_DIM, w - 10.0, 0.5);
        let n = b.ba.len(); let (cot, cao) = if n == 4 { (2, 178.0) } else { (n.max(1), 226.0) }; let mut chon = None; let tg = self.t; let nguong = b.l().ch;
        da::luoi(ui, cot, n, cao, |ui, j, r| {
            let q = &PH[b.ba[j] as usize]; let c = HE[q.e]; let k = ui.interact(r, ui.id().with(("the", b.ph.len(), j)), eg::Sense::click()); reg(&k, q.t, true); if k.clicked() { chon = Some(j); } let cat = ui.clip_rect(); let nhan = k.is_pointer_button_down_on(); let d = if nhan { 0.12 } else { 0.0 };
            da::khoi(cat, r, if q.h >= 2 { da::VANG } else { da::THE }, mix(rgb(c.0), WHITE, d), mix(rgb(c.1), WHITE, d)); let x = r.center().x; let yi = r.min.y + if n == 4 { 46.0 } else { 62.0 }; let z = if n == 4 { 54.0 } else { 66.0 }; let (h, sang) = (q.h, rgb(c.2)); let bi = q.bi; let pha = j as f32 * 1.7;
            self.ov.push((cat, Box::new(move |g: &Gfx, t: f32| { g.fx_quang(x, yi, z * (0.95 + 0.25 * h as f32 / 3.0), alpha(sang, 0.30 + 0.10 * h as f32)); if h >= 2 { g.fx_circle(x, yi, z * 0.74, 1.0, alpha(sang, 0.55)); } if h >= 3 { for s in 0..6 { let a = s as f32 * 1.047 + t * 0.8 + pha; g.fx_star(x + a.cos() * z * 0.8, yi + a.sin() * z * 0.8, 13.0, alpha(WHITE, 0.55 + 0.4 * (t * 3.0 + s as f32).sin())); } } g.bt(bi, x, yi + (tg * 1.8 + pha).sin() * 2.0, z, 1.0, 0.0); })));
            da::hinh(cat, HEB[q.e], r.min.x + 16.0, r.min.y + 17.0, 21.0, 1.0, 0.0); let co = b.ph.iter().filter(|&&p| PH[p as usize].e == q.e).count(); for s in 0..nguong { da::hinh(cat, "u_sao", r.max.x - 14.0 - (nguong - 1 - s) as f32 * 13.0, r.min.y + 16.0, 13.0, 1.0, if s < co { 0.0 } else { 0.95 }); }
            let mut y = r.min.y + if n == 4 { 82.0 } else { 108.0 }; y += chu_n(ui, x, y, q.t, 15.0, C_INK, r.width() - 10.0, 2) + 2.0; y += chu_n(ui, x, y, HIEM[q.h as usize], 11.5, if q.h >= 3 { C_GOLD } else if q.h == 2 { c32(sang) } else { C_DIM }, r.width() - 10.0, 1) + 5.0; chu_n(ui, x, y, q.m, 12.8, C_INK, r.width() - 14.0, 5);
            // chọn thêm phúc này là đủ cộng hưởng
            if co + 1 == nguong { da::khoi(cat, eg::Rect::from_min_max(eg::pos2(r.min.x + 6.0, r.max.y - 23.0), eg::pos2(r.max.x - 6.0, r.max.y - 6.0)), da::VIEN, mix(sang, BLACK, 0.45), mix(sang, BLACK, 0.62)); da::vua(ui, x, r.max.y - 14.5, "Đủ cộng hưởng", 11.0, C_INK, r.width() - 18.0, 0.5); }
        });
        if let Some(j) = chon { let t = PH[b.ba[j] as usize].t; if let Some(b) = self.st.bi.as_mut() { let e = PH[b.ba[j] as usize].e; let cu = b.pt().ch[e]; b.lay(j); let moi = b.pt().ch[e] && !cu; self.bdu.loi = if moi { format!("Cộng hưởng {}: {}.", CHU[e].0, CHU[e].1) } else { format!("Đã nhận phúc {}.", t) }; sfx(if moi { "rare" } else { "bloom" }); } self.st.save(); return; }
        if btn(ui, "Không lấy, cả đội hồi 8% máu", true, w) { if let Some(b) = self.st.bi.as_mut() { b.bo_phuc(); } self.bdu.loi = "Cả đội nghỉ một lát.".into(); self.st.save(); return; }
        ui.add_space(4.0); self.e_bd_doi(ui, b); self.e_bd_co(ui, b); self.e_bd_tui(ui, b);
        if dau { let lu = &LU[b.i]; let l = da::the_hinh(ui, 36.0, 36.0, da::THE, Some((rgb(0x2a2d38), rgb(0x181b23))), &[], false, |ui| { ui.label(RichText::new(format!("Luật vùng: {}", lu.t)).size(14.0)); note(ui, lu.m); }); da::hinh(ui.clip_rect(), lu.bi, l.anh.center().x, l.anh.center().y, 38.0, 1.0, 0.0); let ch = (0..5).map(|e| (HEB[e], HEN[e].to_string())).collect::<Vec<_>>(); let mut v: Vec<(&str, String)> = vec![("", format!("{} phúc cùng hệ là cộng hưởng:", b.l().ch))]; v.extend(ch); da::dong(ui, &v, 12.5, C_DIM); }
    }
    /// chuyện lạ: cảnh nhỏ, lời kể, hai lựa chọn
    fn e_bd_la(&mut self, ui: &mut eg::Ui, b: &Bi) {
        let w = ui.available_width(); let c = &CL[(b.ev as usize).min(CL.len() - 1)]; self.leg(ui, LegK::Bl(b.ev as usize), w * 0.70); ui.label(RichText::new(c.m).size(14.8)); ui.add_space(2.0); let mut chon = None;
        for (k, (nut, sau)) in c.a.iter().enumerate() { let l = da::the_hinh(ui, 0.0, 40.0, da::VANG, Some(if k == 0 { (rgb(0x4a3c1c), rgb(0x241d10)) } else { (rgb(0x21484f), rgb(0x11282d)) }), &[], true, |ui| { ui.label(RichText::new(*nut).size(15.0).color(C_GOLD)); note(ui, sau); }); reg(&l.cham, nut, true); if l.cham.clicked() { chon = Some(k); } }
        if let Some(k) = chon { sfx("tap"); if let Some(b) = self.st.bi.as_mut() { let s = b.chuyen(k); let tr = b.cho == TRAN; self.bdu.loi = s; self.bdu.ht = if tr { self.t + 1.1 } else { 0.0 }; } self.st.save(); return; }
        ui.add_space(4.0); self.e_bd_doi(ui, b); self.e_bd_co(ui, b); self.e_bd_tui(ui, b);
    }
    pub fn bl_ve(&self, ev: usize, x: f32, y: f32, w: f32, h: f32) {
        let Some(b) = self.st.bi.as_ref() else { return }; let g = &self.g; let t = self.t; let c = &CL[ev.min(CL.len() - 1)]; let i = b.i; let day = y + h - 16.0; self.nen_chuong(i, x, y, w, h); self.canh_chuong(i, x, y, w, h, day, 0.62); let px = x + w * 0.68;
        g.fx_quang(px, day - 80.0, 130.0, Color::new(1.0, 0.86, 0.5, 0.42)); if c.sp.is_empty() { for (j, dx) in [-52.0f32, 34.0].iter().enumerate() { let cx = px - 40.0 + dx * 1.3; let r = (t * 2.2 + j as f32 * 2.6).sin().max(0.0).powi(6) * 0.09; g.ell(cx, day - 4.0, 44.0, 8.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.4)); g.bt_xoay("f_kho", cx, day - 40.0, 92.0, 1.0, (t * 30.0).sin() * r, 1.0); } } else { let (bw, bh, _, _) = quai::co(c.sp); let k = ((w * 0.56) / bw.max(1.0)).min((h - 48.0) / bh.max(1.0)); g.quai(c.sp, px, day, k, 1.0, t, 0.0, 0.0, 0.0, WHITE); if let Some((bi, a, b, z)) = match c.sp { "cua" => Some(("thao2", 6.0, -72.0, 48.0)), "roi" => Some(("thao4", 17.0, -81.0, 42.0)), "quy" => Some(("thao2", -115.0, -137.0, 38.0)), _ => None } { let q = g.quai_diem(c.sp, px, day, k, t, a, b); g.bt(bi, q.x, q.y, z * k, 1.0, 0.0); } } // chỗ vảy đen rụng, giờ cài bông hoa
        if let Some(f) = b.ids.iter().zip(&b.hp).find(|(_, h)| **h > 0.0).and_then(|(id, _)| self.st.find(id)).map(|j| &self.st.fish[j]) { let ng = !f.hh.is_empty() && f.ng == 0; g.nguoi_hoac_ca(f, x + w * 0.20, day - if ng { 52.0 } else { 58.0 } + (t * 1.4).sin() * 4.0, if ng { 43.0 } else { 30.0 }, 1.0, t); } g.nen_truoc(x, y, w, h, t, CH[i].nen.0, CH[i].nen.1, CH[i].nen.2);
        let mut z = 23.0; while g.ttw_zoom(c.t, z) > w - 34.0 && z > 13.0 { z -= 0.5; } g.fx_suong(x + w / 2.0, y + 16.0, w * 0.62, 40.0, Color::new(0.02, 0.07, 0.11, 0.8)); g.chu_noi(c.t, x + w / 2.0, y + 32.0, z, rgb(0xfbe3a6));
    }
    /// hết chuyến: thắng hay gục, túi quà, nhận
    fn e_bd_het(&mut self, ui: &mut eg::Ui, b: &Bi) {
        let w = ui.available_width(); let th = b.cho == THANG; self.leg(ui, LegK::Bx(th), w * 0.72); let nua = if th { 1.0 } else if b.l().mat { 0.0 } else { 0.5 };
        ui.label(RichText::new(if th { "Trấn thủ đã tan, cửa ra ở ngay sau lưng nó.".to_string() } else if nua > 0.0 { format!("Đội gục ở tầng {}. Đàn cá dìu nhau về, đánh rơi mất nửa túi quà.", b.di.len()) } else { format!("Đội gục ở tầng {}. Luật Chợ nổi: gục là mất sạch túi.", b.di.len()) }).size(14.5).color(if th { C_GOLD } else { C_RED }));
        h2(ui, "Túi quà"); let l2 = tui_ten(b); if l2.is_empty() { note(ui, "Chưa có gì trong túi."); } da::luoi(ui, 2, l2.len(), 40.0, |ui, j, r| { let (bi, s) = &l2[j]; let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x21424a), rgb(0x152b30)); da::hinh(cat, bi, r.min.x + 22.0, r.center().y, 30.0, if nua < 1.0 { 0.6 } else { 1.0 }, 0.0); da::vua(ui, r.min.x + 42.0, r.center().y, s, 12.8, C_INK, r.width() - 48.0, 0.0); });
        if th && self.st.dv_sao(b.i) <= b.d as u8 { let l = da::the_hinh(ui, 54.0, 54.0, da::VANG, Some((rgb(0x4a3c1c), rgb(0x241d10))), &[], false, |ui| { ui.label(RichText::new(if b.d == 0 { "Có di vật đang phát sáng" } else { "Di vật sáng thêm một sao" }).size(14.5).color(C_GOLD)); note(ui, &dv_mo(b.i, b.d as u8 + 1)); }); let o = l.anh; let i = b.i; self.ov.push((ui.clip_rect(), Box::new(move |g: &Gfx, t: f32| { g.fx_quang(o.center().x, o.center().y, 40.0, Color::new(1.0, 0.85, 0.5, 0.6)); g.quai_o(&format!("dv{}", i), o.min.x, o.min.y, o.width(), o.height(), t, 0.0, WHITE); }))); }
        if wide_i(ui, "u_qua", if th { "Nhận hết và về" } else { "Về dưỡng sức" }, true, true) { self.bd_nhan(); return; } self.e_bd_co(ui, b);
    }
    /// đổ túi vào kho; có di vật mới thì diễn cảnh nhận
    fn bd_nhan(&mut self) {
        let (l, sao) = self.st.bi_ket(); self.st.save(); self.bdu.loi = String::new(); self.bdu.ht = 0.0; self.bdu.d = None; let ve = Panel::Bc; self.back.retain(|p| !matches!(p, Panel::Bd | Panel::Bc)); if let Some((i, s)) = sao { self.bdu.i = Some(i); self.qua = l; self.bdu.ve = std::mem::take(&mut self.back); self.panel = Panel::None; self.man = Some(dinh::Man { k: dinh::Canh::Dv { i, s }, t: 0.0, ra: 0.0 }); return; }
        self.say(if l.is_empty() { "Về tay không, nhưng cả đội vẫn đủ mặt.".to_string() } else { format!("Mang về: {}.", l.iter().map(|x| x.1.clone()).collect::<Vec<_>>().join(", ")) }); sfx("coin"); self.open(ve);
    }
    pub fn bx_ve(&self, thang: bool, x: f32, y: f32, w: f32, h: f32) {
        let Some(b) = self.st.bi.as_ref() else { return }; let g = &self.g; let t = self.t; let i = b.i; let day = y + h - 18.0; self.nen_chuong(i, x, y, w, h); self.canh_chuong(i, x, y, w, h, day, 0.7); g.rect(x, y, w, h, Color::new(0.0, 0.02, 0.05, if thang { 0.20 } else { 0.55 })); let cx = x + w / 2.0; let cy = y + h * 0.58;
        if thang { for j in 0..14 { let a = j as f32 * 0.449 + t * 0.15; g.fx_beam(vec2(cx, cy), vec2(cx, cy) + vec2(a.cos(), a.sin()) * w * 0.6, 13.0 + 6.0 * (j % 3) as f32, Color::new(1.0, 0.84, 0.45, 0.26), 1.0, 0.0); } g.fx_circle(cx, cy, 104.0, 0.96, Color::new(1.0, 0.86, 0.5, 0.6)); }
        let ds: Vec<&Fish> = b.ids.iter().filter_map(|id| self.st.find(id)).map(|j| &self.st.fish[j]).collect(); let n = ds.len(); for (j, f) in ds.iter().enumerate() { let ng = !f.hh.is_empty() && f.ng == 0; let guc = b.hp.get(j).map_or(true, |h| *h <= 0.0); let fx = cx + (j as f32 - (n as f32 - 1.0) / 2.0) * 102.0; let fy = cy + if thang { (t * 2.6 + j as f32 * 1.4).sin().abs() * -14.0 } else { 30.0 } + if ng { 6.0 } else { 0.0 }; if guc && !ng { g.fish(&f.k, &look(f), fx, fy + 8.0, 27.0, 1.0, t * 0.5, 0.5, 0.7); } else { g.nguoi_hoac_ca(f, fx, fy, if ng { 42.0 } else { 29.0 }, 1.0, if guc { t * 0.3 } else { t }); } }
        g.nen_truoc(x, y, w, h, t, CH[i].nen.0, CH[i].nen.1, CH[i].nen.2); g.fx_suong(cx, y + 22.0, w * 0.62, 50.0, Color::new(0.02, 0.07, 0.11, 0.8)); g.chu_noi(if thang { "QUA BÍ CẢNH" } else { "GỤC GIỮA ĐƯỜNG" }, cx, y + 42.0, 31.0, if thang { rgb(0xffdc7a) } else { rgb(0xff8a7a) });
    }

    // ---------------- bản đồ ----------------
    /// chỗ của ô (tầng, thứ tự) trong khung cảnh
    fn bd_cho(b: &Bi, r: usize, c: usize, x: f32, y: f32, w: f32, h: f32) -> Vec2 {
        if r + 1 >= TANG { return vec2(x + w / 2.0, y + 76.0); } let n = b.b[r].len(); let lech = |k: usize| (((r * 7 + c * 13 + k * 5 + b.i * 3 + (b.rn.0 >> 40) as usize % 11) % 9) as f32 - 4.0) / 4.0; let u = match n { 1 => 0.5, 2 => [0.30, 0.70][c.min(1)], _ => [0.18, 0.50, 0.82][c.min(2)] } + lech(0) * 0.035; let bc = (h - 60.0 - 178.0) / (TANG - 2) as f32; vec2(x + w * u, y + h - 60.0 - r as f32 * bc + lech(1) * bc * 0.08)
    }
    pub fn bd_ve(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let Some(b) = self.st.bi.clone() else { return }; let g = &self.g; let t = self.t; let i = b.i; let c = &CH[i]; let l = b.l(); self.nen_chuong(i, x, y, w, h); g.rect(x, y, w, h, Color::new(0.01, 0.04, 0.07, 0.52)); let toi = b.toi_duoc(); let tang = b.di.len(); let p = |r: usize, k: usize| App::bd_cho(&b, r, k, x, y, w, h); let dau = vec2(x + w / 2.0, y + h - 20.0);
        // trấn thủ: tàn ảnh boss chiếm đỉnh bản đồ
        let tp = p(TANG - 1, 0); let (bw, bh, _, _) = quai::co(c.sp); let k = (150.0 / bw.max(1.0)).min(100.0 / bh.max(1.0)); let gan = tang + 1 >= TANG; g.fx_quang(tp.x, tp.y - 14.0, 130.0, Color::new(0.75, 0.25, 0.85, 0.40 + 0.10 * (t * 2.0).sin())); g.quai(c.sp, tp.x, tp.y + 34.0, k, 1.0, t, 0.0, 0.0, if gan { 0.15 } else { 0.55 }, Color::new(0.86, 0.78, 1.0, 0.95)); let ten = format!("Tàn ảnh {}", MP[i].boss); let mut z = 17.0; while g.ttw_zoom(&ten, z) > w - 40.0 { z -= 0.5; } g.chu_noi(&ten, tp.x, tp.y + 51.0, z, if gan { rgb(0xffd0a0) } else { rgb(0xd8c8f0) });
        // đường nối: chấm sáng dần theo lối đã đi
        let noi = |a: Vec2, z: Vec2, mau: Color, co: f32| { let d = z - a; let n = (d.length() / 11.0).max(3.0) as usize; let v = vec2(-d.y, d.x) * 0.07; for s in 1..n { let u = s as f32 / n as f32; let q = a + d * u + v * (u * 3.1416).sin(); if q.distance(a) < 23.0 || q.distance(z) < 23.0 { continue; } g.hop(q.x - co, q.y - co, co * 2.0, co * 2.0, da::VIEN, mau, mau); } };
        let sang = 0.55 + 0.45 * (t * 3.6).sin(); let mo = Color::new(0.62, 0.74, 0.82, 0.34); let vang = Color::new(1.0, 0.82, 0.42, 0.95);
        for r in 0..TANG - 1 { for (k, e) in b.n[r].iter().enumerate() { for &z in e { let z = z as usize; let di = r + 1 < tang && b.di[r] as usize == k && b.di[r + 1] as usize == z; let sap = r + 1 == tang && b.di[r] as usize == k && toi.contains(&z); if l.mu && !b.thay_het() && r > tang { continue; } let dich = if r + 2 == TANG { tp + vec2(0.0, 44.0) } else { p(r + 1, z) }; if di { noi(p(r, k), dich, vang, 2.3); } else if sap { noi(p(r, k), dich, Color::new(1.0, 0.93, 0.7, 0.45 + 0.5 * sang), 2.2); } else { noi(p(r, k), dich, mo, 1.5); } } } }
        if tang == 0 { for &k in &toi { noi(dau, p(0, k), Color::new(1.0, 0.93, 0.7, 0.45 + 0.5 * sang), 2.2); } }
        // các ô
        let mut cham = None; for r in 0..TANG { for k in 0..b.b[r].len() { let q = p(r, k); let duoc = r == tang && toi.contains(&k); let da_di = r < tang && b.di[r] as usize == k; let bo = r < tang && !da_di; let thay = b.thay(r, k); let o = b.b[r][k];
            if r + 1 == TANG { if duoc { g.fx_circle(tp.x, tp.y - 8.0, 78.0, 0.92, Color::new(1.0, 0.8, 0.5, 0.5 + 0.4 * sang)); if clicked_t(&self.inp, tp.x - 80.0, tp.y - 74.0, 160.0, 140.0, "Ô Trấn thủ") { cham = Some(k); } } continue; }
            let kn = 20.0 + if duoc { 1.6 * sang } else { 0.0 }; let (a1, a2) = if da_di { (rgb(0x3f8f86), rgb(0x1b4a4a)) } else if duoc { match o { _ if !thay => (rgb(0x5a6a80), rgb(0x2a3444)), O::Tinh => (rgb(0xb0483a), rgb(0x4a1a18)), O::Suoi => (rgb(0x3a9ac0), rgb(0x1a4a6a)), O::Bia => (rgb(0x3aa878), rgb(0x1a4a3a)), O::Ruong => (rgb(0xb88a3a), rgb(0x54401c)), O::La => (rgb(0x8a62c0), rgb(0x3a2858)), _ => (rgb(0x5a7a88), rgb(0x26363e)) } } else { (rgb(0x33474e), rgb(0x1a272b)) };
            if duoc { g.fx_quang(q.x, q.y, 40.0, Color::new(1.0, 0.88, 0.55, 0.35 + 0.35 * sang)); } let al = if bo { 0.42 } else { 1.0 }; let vien = if duoc { vang } else if da_di { Color::new(0.55, 0.95, 0.85, 0.9) } else { Color::new(0.55, 0.66, 0.70, 0.55 * al) }; g.hop(q.x - kn - 2.2, q.y - kn - 2.2, kn * 2.0 + 4.4, kn * 2.0 + 4.4, da::VIEN, vien, vien); g.hop(q.x - kn, q.y - kn, kn * 2.0, kn * 2.0, da::VIEN, alpha(a1, if bo { 0.6 } else { 1.0 }), alpha(a2, if bo { 0.6 } else { 1.0 }));
            if thay { g.bt(o.ten().0, q.x, q.y, 31.0, al * if duoc || da_di { 1.0 } else { 0.86 }, if duoc { 0.0 } else if da_di { 0.25 } else { 0.35 }); } else { g.fx_suong(q.x, q.y, 34.0, 22.0, Color::new(0.75, 0.84, 0.92, 0.30)); g.chu_noi("?", q.x, q.y + 8.0, 23.0, Color::new(0.88, 0.94, 1.0, 0.95)); } if da_di { g.bt("u_ok", q.x + 14.0, q.y + 14.0, 15.0, 1.0, 0.0); }
            if duoc && clicked_t(&self.inp, q.x - 30.0, q.y - 30.0, 60.0, 60.0, &format!("Ô {}", if b.thay(r, k) { b.b[r][k].ten().1 } else { "bị che" })) { cham = Some(k); }
        } }
        // sương che phần chưa thấy
        if l.mu && !b.thay_het() { let y1 = if tang + 1 < TANG - 1 { p(tang + 1, 0).y.max(p(tang + 1, b.b[tang + 1].len() - 1).y) + 10.0 } else { 0.0 }; let y0 = tp.y + 74.0; if y1 > y0 { let n = ((y1 - y0) / 26.0).ceil().max(1.0) as usize; for j in 0..=n { let yy = y0 + (y1 - y0) * j as f32 / n as f32; for s in 0..6 { let z = s as f32 * 1.3 + j as f32 * 2.1; g.fx_suong(x + w * (0.02 + 0.19 * s as f32) + (t * 0.4 + z).sin() * 9.0, yy + (t * 0.3 + z * 1.7).cos() * 4.0, 78.0, 40.0, Color::new(0.09, 0.14, 0.19, 0.66)); } } for j in 0..7 { let z = j as f32; g.fx_suong(x + w * ((z * 0.37 + t * 0.012).fract()), y0 + (y1 - y0) * (z * 0.618).fract(), 74.0, 17.0, Color::new(0.62, 0.74, 0.84, 0.16)); } } }
        // con dẫn đầu bơi tới ô mới
        let q1 = if tang == 0 { dau } else if tang == TANG { tp + vec2(-70.0, 30.0) } else { p(tang - 1, b.di[tang - 1] as usize) }; let q0 = self.bdu.tu.filter(|_| tang > 0).map_or(dau, |(r, k)| p(r, k)); let u = ((t - self.bdu.t0) / 0.6).clamp(0.0, 1.0); let u = u * u * (3.0 - 2.0 * u); let ke = if toi.is_empty() { q1.x } else { toi.iter().map(|&k| p(tang, k).x).sum::<f32>() / toi.len() as f32 }; let ben = if q1.x < x + 74.0 { 1.0 } else if q1.x > x + w - 74.0 { -1.0 } else if ke > q1.x + 4.0 { -1.0 } else { 1.0 }; let v = q0.lerp(q1, u) + vec2(if tang == 0 || tang == TANG { 0.0 } else { ben * 39.0 * u }, if tang == 0 { -3.0 } else { -2.0 } - (u * 3.1416).sin() * 16.0 + (t * 2.0).sin() * 2.5); // đậu cạnh ô đang đứng, tránh phía các lối đi tiếp
        if let Some(f) = b.ids.iter().zip(&b.hp).find(|(_, h)| **h > 0.0).and_then(|(id, _)| self.st.find(id)).map(|j| &self.st.fish[j]) { let d = if u < 1.0 { if q1.x < q0.x - 4.0 { -1.0 } else { 1.0 } } else if tang == 0 || ke >= v.x { 1.0 } else { -1.0 }; g.fx_quang(v.x, v.y, 34.0, alpha(rk_color(f.rk()), 0.55)); g.fish(&f.k, &look(f), v.x, v.y, 15.0, d, t * 1.4, 0.0, 1.0); }
        // tầng và độ khó ở góc
        let s = format!("Tầng {}/{}", tang, TANG); let tw = g.tw(&s, 12.5) + 20.0; g.hop(x + 9.0, y + 9.0, tw, 22.0, da::VIEN, rgb(0x24454d), rgb(0x0d1c20)); g.text_vua(&s, x + 9.0 + tw / 2.0, y + 20.0, 12.5, tw, 0.5, INK); let s = DK[b.d].0; let tw = g.tw(s, 12.5) + 20.0; let cc = [0x2f7a5a, 0x8a6a2a, 0x8a3428][b.d]; g.hop(x + w - 9.0 - tw, y + 9.0, tw, 22.0, da::VIEN, rgb(cc), mix(rgb(cc), BLACK, 0.5)); g.text_vua(s, x + w - 9.0 - tw / 2.0, y + 20.0, 12.5, tw, 0.5, INK);
        if let Some(k) = cham { self.inp.click = None; self.bd_toi(k); }
    }

    // ---------------- cảnh nhận di vật ----------------
    pub fn dv_ve(&self, i: usize, s: u8, t: f32, ra: f32) {
        let g = &self.g; let (w, h) = (g.lw, g.lh); let tt = self.t; self.nen_chuong(i, 0.0, 0.0, w, h); g.rect(0.0, 0.0, w, h, Color::new(0.0, 0.02, 0.05, 0.60)); let (cx, cy) = (w / 2.0, h * 0.31); let hi = |a: f32, d: f32| ((t - a) / d).clamp(0.0, 1.0); let e = { let q = hi(0.5, 0.7); 1.0 - (1.0 - q).powi(3) }; let nay = if e < 1.0 { 1.0 + 0.35 * (e * 3.1416).sin() } else { 1.0 };
        for j in 0..16 { let a = j as f32 * 0.3927 + tt * 0.10; g.fx_beam(vec2(cx, cy), vec2(cx, cy) + vec2(a.cos(), a.sin()) * h * 0.40 * e, 13.0 + 8.0 * (j % 3) as f32, Color::new(0.65, 0.88, 1.0, 0.26 * e), 1.0, 0.0); } g.fx_vortex(cx, cy, 122.0 * (0.3 + 0.7 * e), 0.96, Color::new(0.20, 0.36, 0.95, 0.75), Color::new(0.75, 1.0, 1.0, 1.0), 0.9); g.fx_circle(cx, cy, 120.0 * e, 1.0, Color::new(0.75, 0.95, 1.0, 0.8)); g.fx_quang(cx, cy, 130.0 * e, Color::new(1.0, 0.92, 0.65, 0.6)); g.quai(&format!("dv{}", i), cx, cy + (tt * 1.6).sin() * 4.0, 2.05 * e * nay, 1.0, 0.0, 0.0, (1.0 - hi(0.9, 0.5)) * 0.9, 0.0, WHITE);
        for j in 0..10 { let z = j as f32; let q = ((t - 0.7) * 0.9 + z * 0.06).clamp(0.0, 1.4); let a = z * 0.628 + 0.3; let r = 210.0 * (1.0 - (1.0 - q.min(1.0)).powi(3)); g.fx_star(cx + a.cos() * r, cy + a.sin() * r * 0.9, 20.0 * (1.4 - q).max(0.0), Color::new(0.85, 0.97, 1.0, 1.0)); }
        let a = hi(1.0, 0.4); g.text_c(if s == 1 { "Di vật mới" } else { "Di vật sáng thêm" }, cx, cy + 143.0, 14.5, alpha(rgb(0xbfe0ea), a)); self.otxt(DV[i].t, cx, cy + 176.0, 31.0, w - 40.0, Color::new(1.0, 0.88, 0.5, a)); for k in 0..3u8 { let q = hi(1.3 + 0.22 * k as f32, 0.3); if k < s && q > 0.0 && q < 1.0 { g.fx_star(cx + (k as f32 - 1.0) * 34.0, cy + 200.0, 90.0 * (1.0 - q), Color::new(1.0, 0.9, 0.5, 1.0)); } g.bt("u_sao", cx + (k as f32 - 1.0) * 34.0, cy + 200.0, 30.0 * if k < s { 0.4 + 0.6 * q + 0.5 * (q * 3.1416).sin() } else { 1.0 }, a, if k < s && q > 0.0 { 0.0 } else { 0.95 }); }
        let a = hi(1.9, 0.4); g.text_c(&dv_mo(i, s), cx, cy + 236.0, 16.5, alpha(rgb(0x9affc0), a)); for (j, l) in g.wrap(&format!("“{}”", DV[i].m), 14.0, w - 84.0).iter().enumerate() { g.text_c(l, cx, cy + 261.0 + j as f32 * 19.0, 14.0, alpha(INK, 0.85 * a)); }
        // quà
        let y0 = cy + 310.0; let cot = 2; let bw = (w - 52.0) / 2.0; for (j, (b, s)) in self.qua.iter().take(8).enumerate() { let a = hi(2.2 + 0.1 * j as f32, 0.3); if a <= 0.0 { continue; } let (px, py) = (20.0 + (j % cot) as f32 * (bw + 12.0), y0 + (j / cot) as f32 * 41.0); g.hop(px, py, bw, 36.0, da::THE, alpha(rgb(0x24454d), 0.95 * a), alpha(rgb(0x10262b), 0.95 * a)); g.bt(b, px + 21.0, py + 18.0, 28.0, a, 0.0); g.text_vua(s, px + 39.0, py + 18.0, 12.8, bw - 46.0, 0.0, alpha(INK, a)); }
        let a = hi(2.5, 0.4); if a > 0.0 { let y = h - 92.0; g.nut_ve(60.0, y, w - 120.0, 50.0, "Cất vào tông môn", K::Vang, false); note_btn(60.0, y, w - 120.0, 50.0, "Cất vào tông môn", false); } if ra > 0.0 { g.rect(0.0, 0.0, w, h, Color::new(0.02, 0.08, 0.10, (ra / 0.38).clamp(0.0, 1.0))); }
    }
    pub fn dv_cham(&mut self, p: Vec2) { let h = self.g.lh; let Some(m) = self.man.as_mut() else { return }; if m.t < 2.5 { m.t = m.t.max(3.4); return; } if p.y > h - 110.0 { m.ra = 0.01; sfx("tap"); } }
}
/// các món trong túi: biểu tượng, chữ
fn tui_dong(b: &Bi) -> Vec<(String, String)> { let t = m_t(b.i); let mut l = vec![]; if b.tui.xu > 0.0 { l.push((format!("xu{}", GT[t]), fmt_num(b.tui.xu))); } if b.tui.ngoc > 0.0 { l.push(("ngoc".into(), fmt_num(b.tui.ngoc))); } if b.tui.nbh > 0 { l.push(("nbh".into(), b.tui.nbh.to_string())); } for (k, t, n) in &b.tui.kho { l.push((format!("{}{}", k, t), n.to_string())); } for e in &b.tui.eq { l.push((format!("eq{}{}", e.i, e.r), format!("+{}", e.v))); } l }
/// như trên nhưng có tên món, dùng ở trang tổng kết
fn tui_ten(b: &Bi) -> Vec<(String, String)> { let t = m_t(b.i); let mut l = vec![]; if b.tui.xu > 0.0 { l.push((format!("xu{}", GT[t]), format!("{} {}", fmt_num(b.tui.xu), CU[GT[t]]))); } if b.tui.ngoc > 0.0 { l.push(("ngoc".into(), format!("{} ngọc", b.tui.ngoc))); } if b.tui.nbh > 0 { l.push(("nbh".into(), format!("{} Niết Bàn Hỏa", b.tui.nbh))); } for (k, t, n) in &b.tui.kho { l.push((format!("{}{}", k, t), format!("{} {}", n, good_name(k, *t)))); } for e in &b.tui.eq { l.push((format!("eq{}{}", e.i, e.r), format!("{} {} +{}", EQN[e.i], rk_name(e.r), e.v))); } l }
