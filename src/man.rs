// Màn chính: khung chủ tướng góc trái, tiền góc phải, ô nhiệm vụ Chính và Phụ, cột nút tròn bên phải. Bể vẽ tràn lên tận đỉnh màn hình.
use super::*;
use crate::chuong::CH;
use crate::da::{self, rgb, K};
use crate::hanhtrinh::Buoc;

/// bề cao thanh năm nút dưới cùng
pub const DAY: f32 = 84.0;
/// khung chủ tướng
const KH: Rect = Rect { x: 8.0, y: 10.0, w: 232.0, h: 74.0 };
/// ô nhiệm vụ nằm ngay dưới khung chủ tướng
pub fn o_nv() -> Rect { Rect::new(8.0, 91.0, 192.0, 128.0) }
/// tâm nút tròn thứ j ở mép phải
pub fn o_tron(lw: f32, j: usize) -> Vec2 { vec2(lw - 32.0, 118.0 + j as f32 * 70.0) }
/// nút Cho ăn, cho phần hướng dẫn tân thủ
pub fn o_an(lw: f32) -> Rect { let c = o_tron(lw, 0); Rect::new(c.x - 29.0, c.y - 27.0, 58.0, 66.0) }

impl App {
    /// các ô nổi trên bể có đang hiện không
    pub fn noi(&self) -> bool { self.panel == Panel::None && self.kp.is_none() && self.no.is_none() && self.mon.is_none() && self.sap.is_none() }
    /// chạm trúng ô nổi thì không rải mồi
    pub fn noi_chan(&self, c: Vec2) -> bool { self.noi() && (KH.contains(c) || o_nv().contains(c) || c.y < 84.0 && c.x > self.g.lw - 130.0 || (0..4).any(|j| { let o = o_tron(self.g.lw, j); (c.x - o.x).abs() < 30.0 && c.y > o.y - 28.0 && c.y < o.y + 40.0 })) }
    /// nút tròn có biểu tượng, chữ dưới, chấm đỏ
    fn tron(&self, c: Vec2, b: &str, nhan: &str, so: &str, sang: bool) -> bool {
        let g = &self.g; let o = Rect::new(c.x - 29.0, c.y - 27.0, 58.0, 66.0); let giu = self.inp.down && o.contains(self.inp.pos) && self.inp.moved < 12.0; let d = if giu { 1.5 } else { 0.0 };
        g.fx_suong(c.x, c.y + 4.0, 33.0, 31.0, Color::new(0.0, 0.05, 0.08, 0.45)); g.hop(c.x - 23.0, c.y - 23.0 + d, 46.0, 46.0, da::VIEN, if sang { rgb(0xf0c871) } else { rgb(0xc99a48) }, rgb(0x6b4a1c)); g.hop(c.x - 21.0, c.y - 21.0 + d, 42.0, 42.0, da::VIEN, if giu { rgb(0x3a7a86) } else { rgb(0x2b616d) }, rgb(0x0e262d)); g.bt(b, c.x, c.y + d, 36.0, 1.0, 0.0);
        let w = g.tw(nhan, 11.5); for (a, z) in [(-0.8f32, 0.0f32), (0.8, 0.0), (0.0, 0.9)] { g.text(nhan, c.x - w / 2.0 + a, c.y + 36.0 + z, 11.5, Color::new(0.0, 0.04, 0.06, 0.85)); } g.text(nhan, c.x - w / 2.0, c.y + 36.0, 11.5, WHITE);
        if !so.is_empty() { let bw = (g.tw(so, 11.0) + 10.0).max(18.0); g.hop(c.x + 22.0 - bw / 2.0, c.y - 27.0, bw, 18.0, da::VIEN, rgb(0xff6a55), rgb(0xc22a22)); g.text_c(so, c.x + 22.0, c.y - 14.2, 11.0, WHITE); }
        let hit = self.inp.click.map_or(false, |p| o.contains(p)); note_btn(o.x, o.y, o.w, o.h, nhan, hit); if hit { sfx("tap"); } hit
    }
    /// viên tiền canh phải
    fn tien_phai(&self, xp: f32, y: f32, b: &str, v: f64) -> Rect { let g = &self.g; let t = if v >= 1e6 { crate::hud::gon(v) } else { fmt_num(v.floor()) }; let w = g.tw(&t, 14.0) + 35.0; let o = Rect::new(xp - w, y, w, 25.0); g.hop(o.x, y, w, 25.0, da::VIEN, alpha(rgb(0x0b181c), 0.90), alpha(rgb(0x18353c), 0.90)); g.bt(b, o.x + 14.0, y + 12.5, 25.0, 1.0, 0.0); g.text(&t, o.x + 27.0, y + 17.6, 14.0, INK); o }
    /// phần trên của màn chính
    pub fn man_tren(&mut self) {
        if !self.noi() { return; } let g = &self.g; let lw = g.lw; g.mo_dan(0.0, 150.0, Color::new(0.01, 0.07, 0.10, 0.62), Color::new(0.01, 0.07, 0.10, 0.0));
        // khung chủ tướng
        let mut mo = None; if let Some(f) = self.st.find(&self.chu).map(|i| self.st.fish[i].clone()) {
            let c = rk_color(f.rk()); let giu = self.inp.down && KH.contains(self.inp.pos); let o = Rect { y: KH.y + if giu { 1.0 } else { 0.0 }, ..KH }; g.hop(o.x, o.y, o.w, o.h, da::VANG, Color::new(0.12, 0.27, 0.31, 0.95), Color::new(0.05, 0.13, 0.16, 0.95));
            let r = Rect::new(o.x + 7.0, o.y + 7.0, 60.0, 60.0); g.hop(r.x, r.y, r.w, r.h, da::O_DO, c, c); let s = g.s; let k = Rect::new(r.x + 2.5, r.y + 2.5, r.w - 5.0, r.h - 5.0); unsafe { get_internal_gl().quad_gl.scissor(Some(((k.x * s) as i32, (k.y * s) as i32, (k.w * s) as i32, (k.h * s) as i32))); }
            let lk = look(&f); let ng = !f.hh.is_empty() && f.ng == 0; if !(ng && g.nguoi_mat(&lk, &nguoi::dang(&f), k.x + k.w / 2.0, k.y + k.h / 2.0, k.w / 2.0, self.t, 1.0)) { g.fish(&f.k, &lk, k.x + k.w / 2.0 + 5.0, k.y + k.h / 2.0, 13.0, 1.0, self.t, 0.0, 1.0); } unsafe { get_internal_gl().quad_gl.scissor(None); }
            let x = r.x + r.w + 9.0; let xp = o.x + o.w - 10.0; let cap = format!("Cấp {}", f.lv); let cw = g.tw(&cap, 11.0) + 14.0; g.hop(xp - cw, o.y + 9.0, cw, 18.0, da::VIEN, rgb(0xf0c66a), rgb(0xb8802c)); g.text(&cap, xp - cw + 7.0, o.y + 22.0, 11.0, rgb(0x2c1c05)); let mut z = 17.0; while z > 11.0 && g.ttw(&f.n, z) > xp - cw - x - 6.0 { z -= 0.5; } g.title_text(&f.n, x, o.y + 24.0, z, rgb(0xfbe3a6));
            let p = rk_name(f.rk()); let pw = g.text_vua(p, x, o.y + 35.5, 12.0, 90.0, 0.0, mix(c, WHITE, 0.45)); g.text_vua(&format!(" · {}", cg_name(f.cg)), x + pw, o.y + 35.5, 12.0, xp - x - pw, 0.0, INK);
            let day = f.full9(); let q = if day { 1.0 } else { (f.xp / f.need().max(1.0)).clamp(0.0, 1.0) as f32 }; g.thanh(x, o.y + 45.0, xp - x, 8.0, q, if day { rgb(0xf0b23a) } else { rgb(0x4fb4e0) });
            let tt = if f.tk == "map" { format!("Lịch luyện ở {}", MP[f.mp as usize % MP.len()].n) } else if f.tk == "xa" { "Đang đi thám hiểm".into() } else if f.bq > 0 { "Đang bế quan".into() } else if !f.ill.is_empty() { "Đang bệnh, cần chữa".into() } else if day && f.cg < CG_MAX { "Đầy cấp, chờ độ kiếp".into() } else if f.hg < 25.0 { "Đang đói".into() } else { String::new() }; let bao = !tt.is_empty();
            g.text_vua(&if bao { tt } else if day { "Đã tới cảnh giới cao nhất".into() } else { format!("{} / {}", so_gon(f.xp.floor()), so_gon(f.need())) }, x, o.y + 62.0, 11.0, xp - x, 0.0, if bao { rgb(0xffd58a) } else { DIM }); let hit = self.inp.click.map_or(false, |p| KH.contains(p)); note_btn(KH.x, KH.y, KH.w, KH.h, "Khung chủ tướng", hit); if hit { mo = Some(f.id.clone()); }
        }
        // tiền và nút trợ giúp
        let gi = self.st.gioi(); let xp = lw - 46.0; let a = self.tien_phai(xp, 12.0, ["xu0", "xu1", "xu2", "xu3"][gi], self.st.bal(gi)); let b = self.tien_phai(xp, 42.0, "ngoc", self.st.ngoc); let cham = |o: Rect| self.inp.click.map_or(false, |p| o.contains(p)); let tien = cham(a) && self.st.khoa("Tiền trang").is_none(); note_btn(a.x, a.y, a.w, a.h, "Tiền trang", tien); let _ = b;
        let hd = self.nut_tron(lw - 23.0, 26.0, 34.0, "f_huongdan", "?");
        if let Some(id) = mo { sfx("tap"); self.inp.click = None; self.itab = 0; self.open(Panel::Info(id)); return; } if tien { sfx("tap"); self.inp.click = None; self.open(Panel::Bank); return; } if hd { self.inp.click = None; self.open(Panel::Help); return; }
        if !self.unl.is_empty() && self.st.tut.map_or(true, |t| t >= crate::muc::SO_BUOC) { return; } // hộp tính năng mới đang che
        if self.o_nhiem_vu() { return; } self.cot_nut();
    }
    /// ô nhiệm vụ: việc chính theo chương, việc phụ theo ngày và sao của vùng. Trả về true nếu đã chuyển trang
    fn o_nhiem_vu(&mut self) -> bool {
        let g = &self.g; let o = o_nv(); let i = self.st.chi(); let b = self.st.buoc_ke(); let goi = matches!(b, Buoc::Mo | Buoc::Trum | Buoc::Vay); let phu: Vec<usize> = self.st.day.q.iter().copied().filter(|j| !self.st.day.ok.contains_key(&j.to_string())).collect(); let nhan = phu.iter().filter(|&&j| self.st.dq_n(j) >= vf(&t("DQ")[j][2])).count() + (self.st.day.got == 0) as usize; let sao = self.st.tc_ds(i);
        g.hop(o.x, o.y, o.w, o.h, da::THE, Color::new(0.09, 0.22, 0.26, 0.90), Color::new(0.03, 0.10, 0.13, 0.92)); let tab = self.nv_tab.min(1); let hw = (o.w - 14.0) / 2.0; let mut doi = None; g.hop(o.x + 5.0, o.y + 5.0, o.w - 10.0, 25.0, da::RANH, rgb(0x061418), rgb(0x0a1c21));
        for (j, ten) in ["Chính", "Phụ"].iter().enumerate() { let r = Rect::new(o.x + 7.0 + j as f32 * hw, o.y + 7.0, hw, 21.0); let on = tab == j as u8; if on { g.hop(r.x, r.y, r.w, r.h, da::VIEN, rgb(0xf0c66a), rgb(0xb8802c)); } g.text_c(ten, r.x + r.w / 2.0, r.y + 15.0, 12.5, if on { rgb(0x2c1c05) } else { DIM }); let bao = if j == 0 { goi } else { nhan > 0 }; if bao { g.circ(r.x + r.w / 2.0 + g.tw(ten, 12.5) / 2.0 + 7.0, r.y + 7.0, 3.6, rgb(0xff5a48)); } if clicked_t(&self.inp, r.x, r.y - 4.0, r.w, r.h + 8.0, ten) { doi = Some(j as u8); } }
        if let Some(j) = doi { sfx("tap"); self.nv_tab = j; self.inp.click = None; return false; }
        // nội dung: tựa vàng, tối đa hai dòng việc kèm số đếm, một nút
        let (tua, dong, nut, kieu): (String, Vec<(String, String, bool)>, &str, K) = if tab == 0 { let ten = format!("Chương {}: {}", i + 1, CH[i].t); match b {
            Buoc::Het => ("Hành trình viên mãn".into(), vec![(if self.st.nhat() { "Thủ ngôi đầu mỗi ngày".into() } else { format!("Vạn Tông Bảng, {}", tongbang::hang_chu(self.st.hang())) }, String::new(), false)], "Xem", K::Xanh),
            Buoc::Mo => (ten, vec![(CH[i].dan.into(), String::new(), false)], "Nghe chuyện", K::Vang), Buoc::Trum => (ten, vec![(format!("{} đang chờ bạn", MP[i].boss), String::new(), false)], "Đánh boss", K::Vang), Buoc::Vay => (ten, vec![(format!("Nhận vảy rồng thứ {}", i + 1), String::new(), true)], "Nhận", K::Vang),
            Buoc::Lam(dau) => { let mut l = vec![dau]; l.extend((0..4).filter(|&j| j != dau && self.st.chq & 1 << j == 0)); (ten, l.into_iter().take(2).map(|j| { let (v, n) = self.st.nv_tien(j); (CH[i].nv[j].t.to_string(), format!("{}/{}", so_gon(v.floor()), so_gon(n)), v >= n) }).collect(), "Đi tới", K::Xanh) } } }
        else if !phu.is_empty() || self.st.day.got == 0 { let mut l: Vec<(String, String, bool)> = phu.iter().map(|&j| { let q = &t("DQ")[j]; let (v, n) = (self.st.dq_n(j), vf(&q[2])); (format!("{} {} {}", vs(&q[1]), n, vs(&q[3])), format!("{}/{}", fmt_num(v.min(n)), fmt_num(n)), v >= n) }).collect(); l.sort_by_key(|q| !q.2); if self.st.day.got == 0 { l.insert(0, ("Điểm danh hôm nay".into(), "1/1".into(), true)); } l.truncate(2); ("Việc hôm nay".into(), l, if nhan > 0 { "Nhận quà" } else { "Xem" }, if nhan > 0 { K::Vang } else { K::Xanh }) }
        else { (format!("Thám cảnh {}", MP[i].n), sao.iter().filter(|q| q.2 < q.3).take(2).map(|q| (q.0.clone(), format!("{}/{}", fmt_num(q.2.floor()), fmt_num(q.3)), false)).collect(), "Bản đồ", K::Xanh) };
        g.text_vua(&tua, o.x + 9.0, o.y + 41.0, 12.5, o.w - 18.0, 0.0, rgb(0xfbe3a6)); let mut y = o.y + 57.0; if dong.len() == 1 { let (s, d, _) = &dong[0]; let dw = if d.is_empty() { 0.0 } else { g.tw(d, 11.5) + 8.0 }; for l in g.wrap(s, 12.0, o.w - 18.0 - dw).iter().take(2) { g.text(l, o.x + 9.0, y + 4.0, 12.0, INK); y += 16.0; } if dw > 0.0 { g.text(d, o.x + o.w - 9.0 - dw + 8.0, o.y + 61.0, 11.5, rgb(0x8fe0ac)); } }
        else { for (s, d, x) in &dong { let dw = g.tw(d, 11.5); g.text_vua(s, o.x + 9.0, y, 12.0, o.w - 26.0 - dw, 0.0, INK); g.text(d, o.x + o.w - 9.0 - dw, y + 4.0, 11.5, if *x { rgb(0x8fe0ac) } else { rgb(0xffe08a) }); y += 17.5; } if dong.is_empty() { g.text("Đã xong hết việc phụ", o.x + 9.0, y + 4.0, 12.0, DIM); } }
        let r = Rect::new(o.x + 8.0, o.y + o.h - 37.0, o.w - 16.0, 30.0); let trong = |p: Vec2| r.contains(p); g.nut_ve(r.x, r.y, r.w, r.h, nut, kieu, self.inp.down && trong(self.inp.pos)); let bam = self.inp.click.map_or(false, trong); note_btn(r.x, r.y, r.w, r.h, "Thẻ chương", bam); let than = !bam && self.inp.click.map_or(false, |p| o.contains(p)); note_btn(o.x, o.y + 32.0, o.w, 54.0, "Ô nhiệm vụ", than);
        if bam || than { sfx("tap"); self.inp.click = None; if tab == 0 { if bam { self.chuong_toi(); } else { self.open(Panel::Ht); } } else if phu.is_empty() && self.st.day.got > 0 { self.mo_gioi(); self.gv = Some(i); } else { self.open(Panel::Quest); } return true; } false
    }
    fn cot_nut(&mut self) {
        let lw = self.g.lw; let doi: Vec<usize> = (0..self.st.fish.len()).filter(|&i| { let f = &self.st.fish[i]; !away(f) && self.here(f) && f.hg < 75.0 && f.ill != "bung" }).collect(); let moi = format!("fo_{}", self.st.fk); let mut j = 0;
        if self.tron(o_tron(lw, j), &moi, "Cho ăn", &if doi.is_empty() { String::new() } else { doi.len().to_string() }, !doi.is_empty()) { self.inp.click = None; if doi.is_empty() { self.ft = fo_tier(&self.st.fk).unwrap_or(0); self.open(Panel::Food); } else { self.cho_ho_an(&doi); } return; } j += 1;
        let don = self.don(); if self.tron(o_tron(lw, j), if don { "t_detu" } else { "u_sao" }, if don { "Cả đàn" } else { "Một con" }, "", false) { self.st.mh = 1 - self.st.mh.min(1); self.food.clear(); self.play = None; self.inp.click = None; self.st.save(); return; } j += 1;
        if self.st.khoa("Linh Noãn Đài").is_none() { let co = self.st.ngoc >= 100.0 && self.st.day.ok.get("ga").is_none(); if self.tron(o_tron(lw, j), "noan", "Linh noãn", if co { "!" } else { "" }, false) { self.inp.click = None; self.open(Panel::Den); return; } j += 1; }
        if self.dt_mo() { let chay = self.st.dt_chay(); let nhan = match chay { Some(_) => { let p = (self.st.dt_con() * 60.0).ceil() as u32; if p >= 60 { format!("Còn {}g", p / 60) } else { format!("Còn {}p", p) } } None => "Đại trận".into() }; let tat = chay.is_none() && self.st.dtr.e > 0.0 || self.st.nh_bao(); if self.tron(o_tron(lw, j), "dtr", &nhan, if tat { "!" } else { "" }, chay.is_some()) { self.inp.click = None; self.open(Panel::Dt); } }
    }
}
