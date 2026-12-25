// Màn hình chính một con: chủ tướng đứng giữa bể thật to, đồng đội nằm ở thanh đội hình bên dưới, chạm vào là mở trang Xếp trận (ba vị trí, chọn cá, nơi đem đội đi đánh).
// Muốn ngắm cả đàn thì có nút chuyển (State.mh). Thủy quái vào thì cả đàn vẫn bơi vào đánh, xong lại lui ra.
use super::*;
use crate::da::{self, rgb, K};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// bề cao thanh đội hình nằm ngay trên thanh dưới
pub const THANH: f32 = 78.0;
/// ba vị trí trong đội: tên, tác dụng khi đánh, biểu tượng. Fish.vt là số thứ tự cộng 1
pub const VT: [(&str, &str, &str); 3] = [("Chủ tướng", "Công +6%, đứng giữa màn hình chính", "sn0"), ("Tiên phong", "Máu +10%, địch hay nhắm vào trước", "sn1"), ("Hộ pháp", "Linh lực +8%, nộ tích nhanh hơn 10%", "sn3")];
/// phần cộng của từng vị trí: công, máu, linh lực, nộ; phần đòn thường của địch dồn vào tiên phong
pub const VT_X: (f64, f64, f64, f64, f64) = (0.06, 0.10, 0.08, 10.0, 0.40);

impl State {
    /// ghi vị trí vào từng con để vào trận còn biết
    pub fn vt_dong(&mut self) { let t = self.team.clone(); for f in self.fish.iter_mut() { f.vt = t.iter().take(3).position(|x| *x == f.id).map_or(0, |j| j as u8 + 1); } }
    /// cá đang ở ba vị trí
    pub fn doi_o(&self) -> [Option<usize>; 3] { std::array::from_fn(|j| self.team.get(j).and_then(|id| self.find(id))) }
    fn dat_doi(&mut self, t: [String; 3]) { let mut v = t.to_vec(); while v.last().map_or(false, |x| x.is_empty()) { v.pop(); } self.team = v; self.vt_dong(); }
    fn doi_ten(&self) -> [String; 3] { let o = self.doi_o(); std::array::from_fn(|j| o[j].map_or(String::new(), |i| self.fish[i].id.clone())) }
    /// đặt con id vào vị trí o. Nó đang ở vị trí khác thì hai con đổi chỗ, con cũ ở o thì rời đội
    pub fn xep(&mut self, o: usize, id: &str) { let mut t = self.doi_ten(); let cu = t[o].clone(); if let Some(p) = t.iter().position(|x| x == id) { t[p] = cu; } t[o] = id.into(); self.dat_doi(t); }
    pub fn xep_bo(&mut self, o: usize) { let mut t = self.doi_ten(); t[o].clear(); self.dat_doi(t); }
    /// ba con khỏe nhất: con đầu làm chủ tướng, hai con còn lại con nào dày máu hơn thì đi trước
    pub fn xep_tot(&mut self) { let l = self.doi_manh(); let id = |j: usize| l.get(j).map_or(String::new(), |&i| self.fish[i].id.clone()); let day = |j: usize| l.get(j).map_or(0.0, |&i| { let b = self.fish[i].bst(); b[0] / (b[1] + b[2] * 1.4).max(1.0) }); let t = if day(2) > day(1) { [id(0), id(2), id(1)] } else { [id(0), id(1), id(2)] }; self.dat_doi(t); }
    /// số hệ khác nhau trong đội (đủ ba thì có Tam Hành Trận)
    pub fn doi_he(&self) -> usize { let mut l: Vec<&str> = self.team_a().iter().flat_map(|&j| { let f = &self.fish[j]; [f.le.as_str(), f.le2.as_str()] }).filter(|x| !x.is_empty()).collect(); l.sort(); l.dedup(); l.len() }
}

fn em(q: f32) -> f32 { let q = q.clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) }
impl App {
    /// đang ở màn hình một con
    pub fn don(&self) -> bool { self.st.mh == 0 }
    fn chu_tim(&self) -> Option<usize> { let s = &self.st; s.team.first().and_then(|id| s.find(id)).or_else(|| (0..s.fish.len()).filter(|&i| !away(&s.fish[i])).max_by(|&a, &b| s.fish[a].cp().partial_cmp(&s.fish[b].cp()).unwrap_or(std::cmp::Ordering::Equal))).or(if s.fish.is_empty() { None } else { Some(0) }) }
    /// mỗi khung: ai đứng giữa, đang phóng to hay thu về cỡ thường
    pub fn chu_buoc(&mut self, dt: f32) {
        let id = self.chu_tim().map_or(String::new(), |i| self.st.fish[i].id.clone()); if id != self.chu { self.chu = id; }
        if self.don() && self.mon.is_none() && self.cur != "chinh" { self.cur = "chinh".into(); }
        let d = if self.don() && self.mon.is_none() { 1.0 } else { 0.0 }; self.mhz += (d - self.mhz).clamp(-dt * 1.5, dt * 1.5);
        let d = if self.don() && self.kp.is_none() { THANH } else { 0.0 }; static CHUP: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); let v = if self.t < 0.5 || *CHUP.get_or_init(|| std::env::var("NGU_SHOT").is_ok()) { THANH } else { dt * 260.0 }; self.thanh += (d - self.thanh).clamp(-v, v);
        if let Some(m) = &self.mon { if self.mon_d.len() != m.doi.len() { self.mon_d = m.doi.clone(); } } else if self.mhz >= 1.0 || !self.don() { self.mon_d.clear(); }
    }
    /// mức phóng to của chủ tướng, 0 là cỡ thường trong đàn
    pub fn chu_e(&self) -> f32 { em(self.mhz) }
    /// cỡ của chủ tướng khi đứng một mình giữa bể
    pub fn chu_co(&self, f: &Fish) -> f32 {
        let t = self.tank(); let k = (t.w / 420.0).min(t.h / 560.0).clamp(0.6, 1.6); if !f.hh.is_empty() && f.ng == 0 { return k * 122.0; } let c = k * (vf(&sp(&f.k)["s"]) as f32 * 1.7).clamp(34.0, 50.0) * 1.95 * [0.62, 0.82, 1.0][f.stage()];
        let (a, b) = ca::dai(&f.k, &look(f), c); c * ((t.w - 24.0) / (a + b)).min(1.0)
    }
    /// chỗ chủ tướng thong thả bơi qua bơi lại
    pub fn chu_cho(&self) -> Vec2 {
        let t = self.tank(); let mut x = t.x + t.w * (0.5 + 0.085 * (self.t * 0.33).sin());
        // cá đuôi dài thì nhích về phía mũi cho đuôi không lòi khỏi màn hình
        if let Some(i) = self.st.find(&self.chu) { let f = &self.st.fish[i]; if f.hh.is_empty() || f.ng != 0 { let (a, b) = ca::dai(&f.k, &look(f), self.fsize(f)); let (l, r) = if f.face >= 0.0 { (a, b) } else { (b, a) }; let (lo, hi) = (t.x + l + 8.0, t.x + t.w - r - 8.0); x = if lo > hi { (lo + hi) / 2.0 } else { x.clamp(lo, hi) }; } }
        vec2(x, t.y + t.h * (if self.st.tut == Some(0) { 0.22 } else { 0.50 } + 0.014 * (self.t * 0.9).sin()))
    }
    /// con f có hiện trong bể không
    pub fn hien_ca(&self, f: &Fish) -> bool {
        if !self.don() && self.mhz <= 0.0 { return self.here(f); } if f.id == self.chu { return self.kp.is_none(); } if self.play.as_ref().map_or(false, |p| p.0 == f.id) { return true; } if self.mhz >= 1.0 || away(f) { return false; }
        if !self.don() { self.here(f) } else if let Some(m) = &self.mon { m.doi.contains(&f.id) } else { self.mon_d.is_empty() || self.mon_d.contains(&f.id) }
    }
    /// nút chuyển giữa một con và cả đàn
    fn o_doi_man(&self) -> Rect { Rect::new(self.g.lw - 68.0, DINH + 44.0, 60.0, 50.0) }
    /// chạm vào thanh đội hình, nút chuyển: để phần vẽ xử lý, không rải mồi
    pub fn chu_chan(&self, c: Vec2) -> bool { self.panel == Panel::None && self.kp.is_none() && self.mon.is_none() && (self.o_doi_man().contains(c) || self.dt_mo() && self.o_dt().contains(c)) }
    /// tên, phẩm, cảnh giới, chiến lực của chủ tướng ở đầu bể
    pub fn chu_bang(&mut self) {
        if self.panel != Panel::None || self.kp.is_some() { return; } let r = self.o_doi_man();
        if self.mon.is_none() { let don = self.don(); if self.nut_lon(r.x, r.y, r.w, r.h, if don { "t_detu" } else { "u_sao" }, if don { "Cả đàn" } else { "Một con" }, 0) { self.st.mh = 1 - self.st.mh.min(1); self.food.clear(); self.play = None; self.inp.click = None; self.st.save(); } self.dt_nut(); }
        let e = self.chu_e(); if e < 0.05 || matches!(self.upd, Upd::Avail(_)) { return; } let Some(f) = self.st.find(&self.chu).map(|i| self.st.fish[i].clone()) else { return }; let g = &self.g; let cx = g.lw / 2.0; let y = DINH + 6.0; let c = rk_color(f.rk());
        g.fx_suong(cx, y + 30.0, 176.0, 52.0, Color::new(0.0, 0.07, 0.10, 0.62 * e)); let mut z = 23.0; while z > 14.0 && g.ttw_zoom(&f.n, z) > g.lw - 170.0 { z -= 0.5; } g.chu_noi(&f.n, cx, y + 20.0, z, alpha(mix(c, WHITE, 0.55), e));
        let s = format!("{} · {}, cấp {}", rk_name(f.rk()), cg_name(f.cg), f.lv); g.text_c(&s, cx, y + 37.0, 12.5, alpha(INK, e)); let so = fmt_num(f.cp()); let w = g.ttw_zoom(&so, 19.0) + 24.0; g.bt("f_lichluyen", cx - w / 2.0 + 9.0, y + 52.0, 22.0, e, 0.0); g.chu_noi(&so, cx + 12.0, y + 58.5, 19.0, alpha(rgb(0xffe08a), e));
        // thanh kinh nghiệm mảnh
        let q = if f.full9() { 1.0 } else { (f.xp / f.need().max(1.0)).clamp(0.0, 1.0) as f32 }; let (bw, by) = (168.0, y + 66.0); g.hop(cx - bw / 2.0, by, bw, 7.0, da::RANH, alpha(rgb(0x0a1518), e), alpha(rgb(0x14262b), e)); if q * bw > 6.0 { g.hop(cx - bw / 2.0 + 1.0, by + 1.0, (bw - 2.0) * q, 5.0, da::DAY, alpha(if f.full9() { rgb(0xffe08a) } else { rgb(0x7fe0c0) }, e), alpha(if f.full9() { rgb(0xd89a2a) } else { rgb(0x2f9a80) }, e)); }
        let tt = if f.tk == "map" { format!("Đang lịch luyện ở {}", MP[f.mp as usize % MP.len()].n) } else if f.tk == "xa" { "Đang đi thám hiểm".into() } else if f.bq > 0 { "Đang bế quan".into() } else if !f.ill.is_empty() { "Đang bệnh, cần chữa".into() } else if f.full9() && f.cg < CG_MAX { "Đầy cấp, chờ độ kiếp".into() } else if f.hg < 25.0 { "Đang đói".into() } else { String::new() };
        if !tt.is_empty() { let w = g.tw(&tt, 12.0) + 20.0; g.hop(cx - w / 2.0, by + 12.0, w, 21.0, da::VIEN, alpha(rgb(0x3b3016), 0.92 * e), alpha(rgb(0x1c180c), 0.92 * e)); g.text_c(&tt, cx, by + 26.8, 12.0, alpha(rgb(0xffe0a0), e)); }
    }
    /// thanh đội hình ngay trên thanh dưới: ba chân dung, chiến lực đội, nút Xếp trận
    pub fn doi_thanh(&mut self) {
        if self.thanh < 1.0 { return; } let g = &self.g; let lw = g.lw; let y0 = g.lh - 124.0 - self.thanh; g.hop(-12.0, y0, lw + 24.0, THANH + 16.0, da::THE, rgb(0x1f454e), rgb(0x102a30)); g.rect(0.0, y0 - 0.6, lw, 1.3, alpha(rgb(0xd8a94e), 0.75)); let o = self.st.doi_o(); let t = self.t; let mut mo = None;
        for j in 0..3 {
            let r = Rect::new(9.0 + j as f32 * 62.0, y0 + 7.0, 54.0, 54.0); let f = o[j].map(|i| self.st.fish[i].clone()); let giu = self.inp.down && r.contains(self.inp.pos); let c = f.as_ref().map_or(rgb(0x46606a), |f| rk_color(f.rk())); g.hop(r.x, r.y + if giu { 1.0 } else { 0.0 }, r.w, r.h, da::O_DO, c, c);
            if let Some(f) = &f {
                let s = g.s; let k = Rect::new(r.x + 2.5, r.y + 2.5, r.w - 5.0, r.h - 5.0); unsafe { get_internal_gl().quad_gl.scissor(Some(((k.x * s) as i32, (k.y * s) as i32, (k.w * s) as i32, (k.h * s) as i32))); }
                let (lk, dim) = (look(f), if away(f) || !f.ill.is_empty() { 0.55 } else { 1.0 }); let ng = !f.hh.is_empty() && f.ng == 0; if !(ng && g.nguoi_mat(&lk, &nguoi::dang(f), k.x + k.w / 2.0, k.y + k.h / 2.0, k.w / 2.0, t + j as f32, dim)) { g.fish(&f.k, &lk, k.x + k.w / 2.0 + 5.0, k.y + k.h / 2.0, 12.0, 1.0, t + j as f32, 0.0, dim); }
                unsafe { get_internal_gl().quad_gl.scissor(None); } g.bt(&format!("le_{}", f.le), r.x + r.w - 5.0, r.y + r.h - 5.0, 17.0, 1.0, 0.0); if j == 0 { g.bt("f_tongbang", r.x + 8.0, r.y + 7.0, 19.0, 1.0, 0.0); }
            } else { g.bt("t_detu", r.x + r.w / 2.0, r.y + r.h / 2.0, 26.0, 0.35, 1.0); }
            g.text_vua(VT[j].0, r.x + r.w / 2.0, y0 + 69.0, 10.5, 60.0, 0.5, if f.is_some() { INK } else { DIM }); if clicked_t(&self.inp, r.x, r.y, r.w, r.h, VT[j].0) { mo = Some(j); }
        }
        let x = 9.0 + 3.0 * 62.0 + 4.0; let bw = 98.0; let w = lw - x - bw - 18.0; let n = o.iter().flatten().count(); let ta = self.st.cp_doi(); g.text("Chiến lực đội", x, y0 + 21.0, 11.0, DIM); g.text_vua(&fmt_num(ta), x, y0 + 36.0, 19.0, w, 0.0, rgb(0xffe08a)); let he = self.st.doi_he();
        let (s, c) = if n < 3 { (format!("Còn thiếu {} con", 3 - n), rgb(0xffb45a)) } else if he >= 3 { ("Tam Hành Trận".into(), rgb(0x8fe0ac)) } else { (format!("Mới có {} hệ", he), DIM) }; g.text_vua(&s, x, y0 + 57.0, 11.5, w, 0.0, c);
        if button(g, &self.inp, lw - bw - 9.0, y0 + 16.0, bw, 44.0, "Xếp trận", true, true) { mo = Some(self.dh_o); }
        if let Some(j) = mo { sfx("tap"); self.dh_o = j; self.dh_t = 0; self.inp.click = None; self.open(Panel::Doi); }
    }

    // ---- trang Xếp trận ----
    /// phần ghim: trận đồ với ba con đứng đúng vị trí, tổng chiến lực, hai thẻ
    pub fn doi_ghim(&mut self, ui: &mut eg::Ui) {
        let w = ui.available_width(); let h = if self.g.lh >= 800.0 { 244.0 } else { 196.0 }; let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x23505a), rgb(0x0c1a1f)); let o = self.st.doi_o(); let f3: Vec<Option<Fish>> = o.iter().map(|i| i.map(|i| self.st.fish[i].clone())).collect(); let x3 = [0.5f32, 0.835, 0.165].map(|q| r.min.x + w * q); let kk = h / 244.0; let chon = self.dh_o;
        let kep = cat.intersect(eg::Rect::from_min_max(r.min + eg::vec2(2.0, 2.0), eg::pos2(r.max.x - 2.0, r.max.y - 59.0))); if kep.is_positive() { let f3 = f3.clone(); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| {
            let day = r.min.y + 146.0 * kk; g.chieu_det("daitran", vec2(r.center().x, day), w * 0.98, 0.26, t * 0.12, Color::new(1.0, 1.0, 1.0, 0.62), hex("#ffe08a"), 0.0);
            for o in [2usize, 1, 0] {
                let c = x3[o]; let on = o == chon; let sn = day + if o == 0 { 14.0 } else { -4.0 } * kk; g.fx_circle(c, sn, if o == 0 { 58.0 } else { 46.0 } * kk, 0.28, alpha(if on { hex("#ffe08a") } else { hex("#8ad8e0") }, if on { 0.95 } else { 0.45 }));
                let Some(f) = &f3[o] else { g.bt("t_detu", c, sn - 44.0 * kk, 44.0 * kk, 0.30, 1.0); continue }; let ng = !f.hh.is_empty() && f.ng == 0; let lk = look(f); let co = if o == 0 { 1.32 } else { 0.98 } * kk; let p = vec2(c, r.min.y + if o == 0 { 82.0 } else { 88.0 } * kk + (t * 1.3 + o as f32 * 2.0).sin() * 3.0); let mo = if f.ill.is_empty() && f.tk != "xa" && f.bq == 0 { 1.0 } else { 0.6 };
                let sz = if ng { 40.0 } else { (vf(&sp(&f.k)["s"]) as f32 * 1.35).clamp(28.0, 40.0) } * co; g.do_bay(f, p.x, p.y, sz, t + o as f32, mo, true); if ng { g.nguoi(&f.k, &lk, &nguoi::dang(f), p.x, p.y + 4.0, 38.0 * co, 1.0, t + o as f32, 0.0, mo, 0.0); } else { g.fish(&f.k, &lk, p.x + sz * 0.25, p.y, sz, 1.0, t + o as f32, 0.0, mo); } g.do_bay(f, p.x, p.y, sz, t + o as f32, mo, false);
            }
        }))); }
        let mut cham = None;
        for o in 0..3 {
            let q = eg::Rect::from_min_max(eg::pos2(x3[o] - w * 0.160, r.min.y + 5.0), eg::pos2(x3[o] + w * 0.160, r.max.y - 5.0)); let p = ui.interact(q, ui.id().with(("vt", o)), eg::Sense::click()); reg(&p, VT[o].0, true); if p.clicked() { sfx("tap"); cham = Some(o); }
            let b = eg::Rect::from_min_max(eg::pos2(q.min.x, r.max.y - 57.0), eg::pos2(q.max.x, r.max.y - 5.0)); let on = o == chon; da::khoi(cat, b, if on { da::VANG } else { da::THE }, if on { rgb(0x6d5524) } else { rgb(0x1f3d45) }, if on { rgb(0x3b2d14) } else { rgb(0x12262b) });
            da::vua(ui, b.center().x, b.min.y + 11.0, VT[o].0, 12.0, if on { C_GOLD } else { C_DIM }, b.width() - 8.0, 0.5); let (n, s) = f3[o].as_ref().map_or(("Trống".to_string(), "Chạm để chọn".to_string()), |f| (f.n.clone(), fmt_num(f.cp()))); da::vua(ui, b.center().x, b.min.y + 26.0, &n, 13.5, if f3[o].is_some() { C_INK } else { C_DIM }, b.width() - 8.0, 0.5); da::vua(ui, b.center().x, b.min.y + 41.0, &s, 12.0, if f3[o].is_some() { C_GOLD } else { C_DIM }, b.width() - 8.0, 0.5);
        }
        if let Some(o) = cham { self.dh_o = o; self.dh_t = 0; }
        // tổng chiến lực và trận
        let he = self.st.doi_he(); let (q, _) = ui.allocate_exact_size(eg::vec2(w, 24.0), eg::Sense::hover()); let x = q.min.x + 3.0 + da::vua(ui, q.min.x + 3.0, q.center().y, "Chiến lực đội", 12.5, C_DIM, 120.0, 0.0) + 8.0; da::vua(ui, x, q.center().y, &fmt_num(self.st.cp_doi()), 18.0, C_GOLD, 140.0, 0.0);
        let (s, c) = if he >= 3 { ("Tam Hành Trận, công +12%".to_string(), rgb(0x4fae76)) } else { (format!("Đủ ba hệ thì công +12% ({}/3)", he), rgb(0x5a7078)) }; let vw = ui.painter().layout_no_wrap(s.clone(), eg::FontId::proportional(11.0), Color32::WHITE).size().x + 14.0; da::vien_tai(ui, q.max.x - vw - 2.0, q.center().y, &s, c);
        let ten = [("Chọn cá".to_string(), Some("t_detu".to_string())), ("Đi đánh".to_string(), Some("f_lichluyen".to_string()))]; if let Some(j) = ui.allocate_ui(eg::vec2(w, 34.0), |ui| da::the_dau(ui, &ten, self.dh_t, &|_| true, 0)).inner { self.dh_t = j; }
    }
    pub fn e_doi(&mut self, ui: &mut eg::Ui) {
        if self.dh_t == 1 { return self.di_danh(ui); } let o = self.dh_o.min(2); let ds = self.st.doi_o();
        // vị trí đang chọn
        let co = ds[o].is_some(); let nhieu = ds.iter().flatten().count() > 1; let l = da::the_hinh(ui, 38.0, 38.0, da::VANG, None, if co && nhieu { &[("Rời đội", true, K::Xanh)] } else { &[] }, false, |ui| { ui.label(RichText::new(VT[o].0).size(15.0).color(C_GOLD)); note(ui, &format!("{}.", VT[o].1)); }); da::hinh(ui.clip_rect(), VT[o].2, l.anh.center().x, l.anh.center().y, 38.0, 1.0, 0.0); if l.nut.is_some() { self.st.xep_bo(o); self.st.save(); return; }
        if co { let mut doi = None; let khac: Vec<usize> = (0..3).filter(|&j| j != o).collect(); let bw = (ui.available_width() - 7.0) / 2.0; ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; for &j in &khac { if btn(ui, &format!("Đổi chỗ với {}", VT[j].0), ds[j].is_some(), bw) { doi = Some(j); } } }); if let (Some(j), Some(i)) = (doi, ds[o]) { let id = self.st.fish[i].id.clone(); self.st.xep(j, &id); self.dh_o = j; self.st.save(); return; } }
        let hay = self.st.doi_manh(); let (a, b) = (self.st.cp_doi(), hay.iter().map(|&j| self.st.fish[j].cp()).sum::<f64>()); if wide_i(ui, "u_len", &if b > a * 1.005 { format!("Xếp đội mạnh nhất, {}", fmt_num(b)) } else { "Đang là đội mạnh nhất".into() }, b > a * 1.005 || ds.iter().flatten().count() < hay.len(), true) { self.st.xep_tot(); sfx("magic"); self.st.save(); return; }
        // hợp kích của từng cặp trong đội
        let cap: Vec<&'static chieu::Sk> = [(0usize, 1usize), (0, 2), (1, 2)].iter().filter_map(|&(p, q)| Some((ds[p]?, ds[q]?))).filter_map(|(p, q)| chieu::hk_cua(&self.st.fish[p].le, &self.st.fish[q].le)).fold(vec![], |mut v: Vec<&'static chieu::Sk>, s| { if !v.iter().any(|x| x.k == s.k) { v.push(s); } v });
        if !cap.is_empty() { h2(ui, "Hợp kích của đội"); let n = cap.len(); da::luoi(ui, n, n, 86.0, |ui, j, r| { let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x1f3d45), rgb(0x12262b)); let k = eg::Rect::from_center_size(eg::pos2(r.center().x, r.min.y + 26.0), eg::vec2(42.0, 42.0)); da::o_chieu(cat, k, cap[j].k, true); let g = { let mut b = eg::text::LayoutJob::simple(cap[j].n.into(), eg::FontId::proportional(12.0), C_INK, r.width() - 12.0); b.wrap.max_rows = 2; b.halign = eg::Align::Center; ui.painter().layout_job(b) }; let gh = g.size().y; ui.painter().galley(eg::pos2(r.center().x, r.max.y - 20.0 - gh / 2.0), g, C_INK); }); }
        h2(ui, &format!("Chọn cá cho vị trí {}", VT[o].0)); let mut l: Vec<usize> = (0..self.st.fish.len()).collect(); l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap_or(std::cmp::Ordering::Equal));
        if let Some(i) = self.luoi_ca(ui, &l, |a, i| { let f = &a.st.fish[i]; let vt = ds.iter().position(|x| *x == Some(i)); let ly = if f.tk == "xa" { "Đang thám hiểm" } else if f.bq > 0 { "Đang bế quan" } else if !f.ill.is_empty() { "Đang bệnh" } else { "" }; (if !ly.is_empty() { ly.into() } else if let Some(j) = vt { format!("{} · {}", VT[j].0, fmt_num(f.cp())) } else { format!("{} · {}{}", vs(&t("LE")[&f.le][0]), fmt_num(f.cp()), if f.stage() < 2 { ", còn nhỏ" } else { "" }) }, ly.is_empty(), vt.is_some()) }) { let id = self.st.fish[i].id.clone(); if ds[o] == Some(i) { return self.say(format!("{} đang ở vị trí này rồi.", self.st.fish[i].n)); } self.st.xep(o, &id); self.st.save(); if let Some(j) = (0..3).find(|&j| self.st.doi_o()[j].is_none()) { self.dh_o = j; } }
    }
    /// những nơi đem đội đi đánh: đối thủ kế tiếp, chiến lực, dễ hay khó
    fn di_danh(&mut self, ui: &mut eg::Ui) {
        let ta = self.st.cp_doi(); let mut l: Vec<(&str, String, String, f64, Panel)> = vec![]; let kh = |a: &App, n: &str| a.st.khoa(n);
        if !self.st.het_truyen() { let i = self.st.chi(); let he = self.trum_he(i); let con = 4 - self.st.nv_so().min(4); l.push(("Cốt truyện", format!("Chương {}: {}", i + 1, MP[i].boss), if con > 0 && self.st.chx < 2 { format!("Còn {} nhiệm vụ nữa mới gặp", con) } else { "Đã đủ điều kiện khiêu chiến".into() }, sosuc::can_boss(i, he, self.st.trum_thuong(i), ta), Panel::Ht)); }
        { let i = self.st.chi(); let d = self.st.bi_do(i); l.push(("Bí cảnh", format!("{}, {}", MP[i].n, bicanh::DK[d].0.to_lowercase()), format!("Hôm nay còn {} lượt", self.st.bi_con()), sosuc::can_bi(i, d, (1.0, 1.0)), Panel::Bc)); }
        l.push(("Boss thế giới", MP[self.st.tg_ai()].boss.into(), format!("Hôm nay còn {} lượt", self.st.tg_con()), self.st.can_tg(), Panel::Tg));
        if self.st.ai < 225 { let n = self.st.ai; let c = ai_c(n).min(45); l.push(("Vượt ải", format!("Ải {}, cửa {}/5", cg_name(c), n % 5 + 1), "Rơi vật liệu, mở đường phi thăng".into(), sosuc::can_ai(c, n % 5), Panel::Pass)); }
        l.push(("Thí Luyện Tháp", format!("Tầng {}", self.st.th + 1), "Cứ mười tầng gặp một trùm".into(), sosuc::can_thap(self.st.th + 1), Panel::Tower));
        if let Some(j) = self.st.cv_ke() { self.st.qd_fix(); l.push(("Chinh phạt", muoico::VD[j].chu.into(), format!("{}, hạ được thì cả đàn mạnh lên mãi", WD[j].0), self.st.cv_can(j), Panel::Worlds)); }
        l.push(("Vạn Tông Bảng", if self.st.nhat() { "Giữ ngôi đầu".into() } else { format!("Tranh hạng {}", tongbang::hang_chu(tongbang::TONG[self.st.tb as usize].h)) }, "Thắng thì lên hạng, có danh vọng".into(), self.st.can_tb(), Panel::Tb));
        note(ui, "Chiến lực ghi bên cạnh là mức đội cần có để đánh ngang sức."); let mut toi = None;
        for (ten, doi, phu, ho, p) in l { let khoa = kh(self, ten); let (mt, mc) = sosuc::muc(ta, ho); let l = da::the_hinh(ui, 46.0, 46.0, if khoa.is_some() { da::THE } else { da::VANG }, if khoa.is_some() { Some((rgb(0x182427), rgb(0x121c1f))) } else { Some((rgb(0x21424a), rgb(0x152b30))) }, &[("Tới", khoa.is_none(), K::Vang)], false, |ui| {
            da::hang(ui, 19.0, true, |ui| { ui.spacing_mut().item_spacing.x = 7.0; ui.label(RichText::new(ten).size(14.5).color(if khoa.is_some() { C_DIM } else { C_GOLD })); if khoa.is_none() { da::vien(ui, mt, mc); } });
            if let Some(c) = khoa { note(ui, &format!("Mở khi có cá đạt {}", cg_name(c))); } else { ui.label(RichText::new(&doi).size(13.0)); da::dong(ui, &[("f_lichluyen", format!("Chiến lực {}", fmt_num(ho)))], 12.5, C_INK); note(ui, &phu); } });
            da::hinh(ui.clip_rect(), if ten == "Cốt truyện" { "t_hanh" } else { bt_ten(ten) }, l.anh.center().x, l.anh.center().y, 48.0, if khoa.is_some() { 0.6 } else { 1.0 }, if khoa.is_some() { 1.0 } else { 0.0 }); if l.nut.is_some() { toi = Some(p); } }
        if let Some(p) = toi { self.go(p); }
    }
    /// thẻ đội hình gọn dùng ở các trang đánh nhau: ba chân dung và nút Xếp trận
    pub fn the_doi(&mut self, ui: &mut eg::Ui) {
        let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 62.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x1f3d45), rgb(0x12262b)); let o = self.st.doi_o();
        for j in 0..3 { let p = eg::Rect::from_min_size(eg::pos2(r.min.x + 8.0 + j as f32 * 52.0, r.min.y + 8.0), eg::vec2(46.0, 46.0)); if let Some(i) = o[j] { let f = self.st.fish[i].clone(); let mo = if f.ill.is_empty() && f.tk != "xa" && f.bq == 0 { 1.0 } else { 0.4 }; self.chan_dung(cat, p, &f, mo); da::de(cat, &format!("le_{}", f.le), p.max.x - 4.0, p.max.y - 4.0, 16.0); } else { da::khoi(cat, p, da::O_DO, rgb(0x46606a), rgb(0x46606a)); da::hinh(cat, "t_detu", p.center().x, p.center().y, 24.0, 0.35, 1.0); } }
        let x = r.min.x + 8.0 + 3.0 * 52.0 + 6.0; let bw = 98.0; let cw = r.max.x - bw - 16.0 - x; da::vua(ui, x, r.min.y + 21.0, "Đội ra trận", 12.0, C_DIM, cw, 0.0); da::vua(ui, x, r.min.y + 41.0, &fmt_num(self.st.cp_doi()), 16.0, C_GOLD, cw, 0.0);
        let b = eg::Rect::from_min_size(eg::pos2(r.max.x - bw - 8.0, r.min.y + 12.0), eg::vec2(bw, 38.0)); let mut u = ui.new_child(eg::UiBuilder::new().max_rect(b)); if da::nut(&mut u, "Xếp trận", K::Xanh, b.size(), true, None) { self.dh_t = 0; self.go(Panel::Doi); }
    }
}
use eg::Color32;

#[cfg(test)]
mod thu {
    use super::*;
    fn ca(id: &str, cg: u32, x: f64) -> Fish { let mut f = Fish::new("koi"); f.id = id.into(); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.pn = "luoi".into(); f.le = "kim".into(); f.s = vec![x; 6]; f }
    #[test]
    fn xep_doi() {
        let mut s = State::default(); s.fish = vec![ca("a", 8, 60.0), ca("b", 7, 60.0), ca("c", 6, 60.0), ca("d", 1, 60.0)]; s.team.clear();
        s.xep_tot(); assert_eq!(s.team[0], "a"); assert_eq!(s.team.len(), 3); assert_eq!(s.fish[0].vt, 1); assert_eq!(s.fish[3].vt, 0);
        // đổi chỗ hai con trong đội, thay bằng con ngoài đội, bỏ một con rồi vẫn giữ nguyên vị trí của con sau
        let hp = s.team[2].clone(); s.xep(0, &hp); assert_eq!((s.team[0].clone(), s.team[2].clone()), (hp, "a".to_string())); s.xep(1, "d"); assert_eq!(s.team[1], "d"); assert_eq!(s.fish[3].vt, 2); s.xep_bo(1); assert_eq!(s.doi_o()[1], None); assert_eq!(s.fish[0].vt, 3); assert_eq!(s.team_a().len(), 2);
        s.xep_bo(2); assert_eq!(s.team.len(), 1);
    }
    #[test]
    fn vi_tri_co_tac_dung() {
        let e = || crate::battle::unit(ca("dich", 6, 60.0), ca("dich", 6, 60.0).bst(), true, false); let tr = |vt: [u8; 3]| Battle::with_foes(0, (0..3).map(|j| { let mut f = ca(["a", "b", "c"][j], 6, 60.0); f.vt = vt[j]; f }).collect(), vec![e()], None); let (a, b) = (tr([0, 0, 0]), tr([1, 2, 3]));
        assert!((b.u[0].atk / a.u[0].atk - 1.06).abs() < 1e-9 && b.u[0].max == a.u[0].max); assert!((b.u[1].max / a.u[1].max - 1.10).abs() < 1e-9 && b.u[1].hp == b.u[1].max); assert!((b.u[2].lin / a.u[2].lin - 1.08).abs() < 1e-9 && b.u[2].lv[2] > a.u[2].lv[2]);
        // địch nhắm tiên phong nhiều hơn hai con kia
        let mut n = [0; 3]; for _ in 0..3000 { n[b.muc_danh(3, &[0, 1, 2])] += 1; } assert!(n[1] > n[0] * 2 && n[1] > n[2] * 2, "{:?}", n);
    }
}
