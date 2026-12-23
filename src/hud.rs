// Phần khung quanh bể: thanh trên (tông cấp, tiền, nhiệm vụ), thanh dưới (mồi, bốn nút lớn), thẻ các hồ, dòng thông báo.
use super::*;
use crate::da::{self, rgb, K};

/// số dài rút gọn thành nghìn, triệu, tỷ
pub fn gon(v: f64) -> String { let (d, u) = if v >= 1e9 { (1e9, " tỷ") } else if v >= 1e6 { (1e6, " tr") } else { (1e3, "k") }; format!("{:.1}{}", (v / d * 10.0).floor() / 10.0, u).replace('.', ",") }

impl Gfx {
    /// vòng cung tiến độ, bắt đầu từ đỉnh, theo chiều kim đồng hồ
    pub fn cung(&self, x: f32, y: f32, r: f32, z: f32, q: f32, c: Color) { let n = (44.0 * q.clamp(0.0, 1.0)).ceil() as usize; let p = |i: usize| { let a = (i as f32 / 44.0).min(q) * 6.2832 - 1.5708; vec2(x + a.cos() * r, y + a.sin() * r) }; for i in 0..n { let (a, b) = (p(i), p(i + 1)); self.line(a.x, a.y, b.x, b.y, z, c); } }
    /// chữ vừa bề rộng w: thu nhỏ tới 11, vẫn dài thì cắt
    pub fn text_vua(&self, t: &str, x: f32, cy: f32, z: f32, w: f32, canh: f32, c: Color) -> f32 {
        let mut z = z; while z > 11.0 && self.tw(t, z) > w { z -= 0.5; } let mut s = t.to_string(); while self.tw(&s, z) > w && s.chars().count() > 2 { let mut k: Vec<char> = s.trim_end_matches('…').chars().collect(); k.pop(); s = k.into_iter().collect::<String>().trim_end().to_string() + "…"; }
        let l = self.tw(&s, z); self.text(&s, x - l * canh, cy + z * 0.36, z, c); l
    }
}

/// biểu tượng từng bước hướng dẫn tân thủ
const BT_TUT: [&str; 7] = ["f_tongbang", "u_tha", "f_nhiemvu", "t_detu", "t_ket", "t_map", "u_qua"];
impl App {
    /// tiền: viên bo tròn có biểu tượng; trả về bề rộng
    fn vien_tien(&self, x: f32, y: f32, b: &str, t: &str) -> f32 { let g = &self.g; let w = g.tw(t, 15.0) + 37.0; g.hop(x, y, w, 25.0, da::VIEN, rgb(0x0b181c), rgb(0x18353c)); g.bt(b, x + 14.0, y + 12.5, 26.0, 1.0, 0.0); g.text(t, x + 28.0, y + 18.0, 15.0, INK); w }
    pub fn hud(&mut self) {
        let g = &self.g; let lw = g.lw; g.hop(-12.0, -14.0, lw + 24.0, 69.0, da::THE, rgb(0x1a3a42), rgb(0x0a171b)); g.rect(0.0, 54.4, lw, 1.3, alpha(rgb(0xd8a94e), 0.75));
        // huy hiệu tông cấp với vòng kinh nghiệm
        let (cx, cy) = (30.0, 27.5); g.hop(cx - 23.0, cy - 23.0, 46.0, 46.0, da::VIEN, rgb(0x2c565f), rgb(0x0c1b1f)); g.ring(cx, cy, 19.5, 3.4, Color::new(0.0, 0.0, 0.0, 0.45)); g.cung(cx, cy, 19.5, 3.4, (self.st.xp / self.st.sect_need()) as f32, rgb(0xf3cb6b));
        let s = self.st.lv.to_string(); let z = if s.len() > 2 { 15.0 } else { 19.0 }; g.title_text(&s, cx - g.ttw(&s, z) / 2.0, cy + 4.5, z, rgb(0xfbe3a6)); g.text_c("cấp", cx, cy + 13.5, 8.5, DIM);
        // tiền
        let mg = self.st.my_g(); let phai = 50.0; let cho = lw - 60.0 - phai; let (mut xs, mut ns) = (fmt_num(self.st.bal(mg).floor()), fmt_num(self.st.ngoc.floor())); let rong = |a: &str, b: &str| g.tw(a, 15.0) + g.tw(b, 15.0) + 80.0;
        if rong(&xs, &ns) > cho && self.st.bal(mg) >= 1e6 { xs = gon(self.st.bal(mg)); } if rong(&xs, &ns) > cho && self.st.ngoc >= 1e4 { ns = gon(self.st.ngoc); }
        let w = self.vien_tien(60.0, 4.0, ["xu0", "xu1", "xu2", "xu3"][mg.min(3)], &xs); self.vien_tien(66.0 + w, 4.0, "ngoc", &ns);
        // nhiệm vụ dẫn đường: thanh tiến độ có chữ
        let goals = t("GOALS"); let gw = lw - 60.0 - phai - 4.0; g.hop(60.0, 33.0, gw, 18.0, da::RANH, rgb(0x0a1518), rgb(0x14262b));
        if let Some(q) = goals.get(self.st.goal) {
            let (v, n) = (goal_val(&self.st, self.st.goal).unwrap_or(0.0).min(vf(&q[2])), vf(&q[2])); let f = ((gw - 2.0) * (v / n.max(1.0)) as f32).max(if v > 0.0 { 16.0 } else { 0.0 }); if f > 0.0 { g.hop(61.0, 34.0, f, 16.0, da::DAY, rgb(0x3f8f86), rgb(0x22585a)); }
            let r = format!("+{}", fmt_num(vf(&q[3]))); let rw = g.tw(&r, 11.5); g.text(&r, 60.0 + gw - 8.0 - rw, 46.0, 11.5, GOLD); g.bt("xu0", 60.0 + gw - rw - 17.0, 42.0, 17.0, 1.0, 0.0);
            g.text_vua(&format!("{} {}/{}", vs(&q[0]), fmt_num(v), fmt_num(n)), 69.0, 42.0, 12.0, gw - rw - 44.0, 0.0, INK);
        } else { g.text_vua("Đã xong mọi nhiệm vụ dẫn đường", 69.0, 42.0, 12.0, gw - 20.0, 0.0, DIM); }
        if self.nut_tron(lw - 25.0, 28.0, 38.0, "f_huongdan", "?") { self.open(Panel::Help); }
    }
    /// nút tròn chỉ có biểu tượng
    fn nut_tron(&self, x: f32, y: f32, z: f32, b: &str, nhan: &str) -> bool { let r = z / 2.0; let giu = self.inp.down && self.inp.pos.distance(vec2(x, y)) < r + 4.0; self.g.bt(b, x, y + if giu { 1.0 } else { 0.0 }, z * if giu { 1.0 } else { 1.08 }, 1.0, 0.0); let hit = self.inp.click.map_or(false, |c| c.distance(vec2(x, y)) < r + 6.0); note_btn(x - r, y - r, z, z, nhan, hit); if hit { sfx("tap"); } hit }
    /// nút lớn ở thanh dưới: biểu tượng trên, chữ dưới, số việc ở góc
    fn nut_lon(&self, x: f32, y: f32, w: f32, h: f32, b: &str, nhan: &str, so: usize) -> bool {
        let g = &self.g; let trong = |p: Vec2| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h; let giu = self.inp.down && trong(self.inp.pos) && self.inp.moved < 12.0; let d = if giu { 1.0 } else { 0.0 };
        let (a, c) = if so > 0 { (rgb(0x7a5e28), rgb(0x3f3016)) } else { (rgb(0x2b5e66), rgb(0x173a40)) }; g.hop(x, y + d, w, h, da::NUT, if giu { mix(a, BLACK, 0.2) } else { a }, if giu { mix(c, BLACK, 0.12) } else { c });
        g.bt(b, x + w / 2.0, y + d + h * 0.37, h * 0.62, 1.0, 0.0); g.text_vua(nhan, x + w / 2.0, y + d + h - 12.5, 13.0, w - 8.0, 0.5, INK);
        if so > 0 { let s = if so > 99 { "99+".into() } else { so.to_string() }; let bw = (g.tw(&s, 11.5) + 11.0).max(19.0); g.hop(x + w - bw + 3.0, y - 5.0, bw, 19.0, da::VIEN, rgb(0xff6a55), rgb(0xc22a22)); g.text_c(&s, x + w - bw / 2.0 + 3.0, y + 8.6, 11.5, WHITE); }
        let hit = self.inp.click.map_or(false, trong); note_btn(x, y, w, h, nhan, hit); if hit { sfx("tap"); } hit
    }
    pub fn toolbar(&mut self) {
        let g = &self.g; let lw = g.lw; let y0 = g.lh - 124.0; g.hop(-12.0, y0, lw + 24.0, 140.0, da::THE, rgb(0x1a3a42), rgb(0x0a171b)); g.rect(0.0, y0 - 0.6, lw, 1.3, alpha(rgb(0xd8a94e), 0.75));
        // chọn mồi
        let k = self.st.fk.clone(); let tt = fo_tier(&k).unwrap_or(0); let mw = lw * 0.55 - 10.0; let (mx, my, mh) = (10.0, y0 + 8.0, 40.0); let trong = |p: Vec2| p.x >= mx && p.x <= mx + mw && p.y >= my && p.y <= my + mh; let giu = self.inp.down && trong(self.inp.pos);
        g.hop(mx, my, mw, mh, da::THE, if giu { rgb(0x2f626a) } else { rgb(0x244b53) }, rgb(0x14292e)); g.hop(mx + 4.0, my + 4.0, 32.0, 32.0, da::O_DO, rk_color(tt), rk_color(tt)); g.bt(&format!("fo_{}", k), mx + 20.0, my + 20.0, 29.0, 1.0, 0.0);
        g.text_vua(vs(&fo(&k)["n"]), mx + 43.0, my + 13.0, 14.0, mw - 66.0, 0.0, INK); g.bt(["xu0", "xu1", "xu2", "xu3"][GT[tt].min(3)], mx + 50.0, my + 28.5, 17.0, 1.0, 0.0); g.text(&format!("{} mỗi viên", fmt_num(vf(&fo(&k)["c"]))), mx + 60.0, my + 32.8, 11.5, DIM); g.bt("u_toi", mx + mw - 13.0, my + 20.0, 15.0, 0.8, 0.0);
        let mo_moi = self.inp.click.map_or(false, trong); note_btn(mx, my, mw, mh, "Chọn mồi", mo_moi); if mo_moi { sfx("tap"); }
        // cho cả hồ ăn
        let doi: Vec<usize> = (0..self.st.fish.len()).filter(|&i| { let f = &self.st.fish[i]; !away(f) && self.here(f) && f.hg < 75.0 && f.ill != "bung" }).collect(); let bx = mx + mw + 8.0; let bw = lw - 10.0 - bx; let co = !doi.is_empty();
        let trong = |p: Vec2| p.x >= bx && p.x <= bx + bw && p.y >= my && p.y <= my + mh; let giu = co && self.inp.down && trong(self.inp.pos); g.nut_ve(bx, my, bw, mh, "", if co { K::Vang } else { K::Tat }, giu); let d = if giu { 1.0 } else { 0.0 };
        let nh = if self.cur == "ap" { "Hồ linh noãn".to_string() } else if co { format!("Cho ăn ({})", doi.len()) } else { "Cá đang no".into() }; g.bt("u_tha", bx + 19.0, my + mh / 2.0 + d, 30.0, if co { 1.0 } else { 0.45 }, if co { 0.0 } else { 1.0 }); g.text_vua(&nh, bx + 36.0 + (bw - 42.0) / 2.0, my + mh / 2.0 + d, 14.0, bw - 44.0, 0.5, if co { rgb(0x35200a) } else { rgb(0x86979a) });
        let an = co && self.inp.click.map_or(false, trong); if co { note_btn(bx, my, bw, mh, "Cho cả hồ ăn", an); }
        // bốn nút lớn
        let w = (lw - 20.0 - 24.0) / 4.0; let by = y0 + 56.0; let no = self.st.eggs.iter().filter(|e| e.t <= now_ms()).count(); let kiep = (0..self.st.fish.len()).filter(|&i| self.st.kp_ok(i)).count(); let mut act = None;
        for (i, (b, l, n)) in [("t_detu", "Đệ tử", kiep), ("t_ket", "Kết đạo lữ", no), ("t_shop", "Cửa hàng", 0), ("t_map", "Hoạt động", self.st.claims() as usize)].into_iter().enumerate() { if self.nut_lon(10.0 + i as f32 * (w + 8.0), by, w, 60.0, b, l, n) { act = Some(i); } }
        if an { self.cho_ho_an(&doi); }
        if mo_moi { self.ft = tt; self.open(Panel::Food); }
        match act {
            Some(0) => self.open(Panel::List),
            Some(1) => { let s = &self.st; self.pick.retain(|id| s.find(id).map_or(false, |i| s.fish[i].why().is_empty())); self.open(Panel::Breed); }
            Some(2) => self.open(Panel::Shop(0)),
            Some(3) => self.open(Panel::Act),
            _ => {}
        }
    }
    /// cho mọi con đói trong hồ ăn no một lượt, trả tiền như thả từng viên
    fn cho_ho_an(&mut self, ds: &[usize]) {
        sfx("drop"); let (con, vien, thieu) = self.st.cho_an_ds(ds, 90.0);
        if con == 0 { return self.say("Không đủ linh thạch mua mồi. Đi đào khoáng hoặc vượt ải để kiếm thêm."); }
        for &i in ds { let f = &self.st.fish[i]; if f.ex > 0.0 { let p = self.fish_pos(f); self.burst(p.x, p.y - 10.0, rgb(0xffd9a0), 7, 90.0); } }
        self.say(if thieu { format!("Đã cho {} con ăn, hết linh thạch mua mồi cho số còn lại.", con) } else { format!("Đã cho {} con ăn no, hết {} viên mồi.", con, vien) }); self.st.save();
    }
    /// thẻ các hồ trên mặt bể
    pub fn the_ho(&mut self) {
        let owned: Vec<&str> = TK.iter().map(|t| t.0).filter(|t| self.st.own(t)).collect(); if owned.len() < 2 || self.panel != Panel::None { return; }
        let g = &self.g; let tw = (g.lw - 20.0 - 6.0 * (owned.len() as f32 - 1.0)) / owned.len() as f32;
        for (j, t) in owned.iter().enumerate() {
            let bx = 10.0 + j as f32 * (tw + 6.0); let on = *t == self.cur; let warn = if *t == "ap" { self.st.eggs.iter().any(|e| e.t <= now_ms()) } else { self.st.fish.iter().any(|f| !away(f) && State::home(f) == *t && (!f.ill.is_empty() || f.hg < 25.0)) };
            if on { g.hop(bx, 61.0, tw, 32.0, da::VANG, alpha(rgb(0x7a5e28), 0.96), alpha(rgb(0x3f3016), 0.96)); } else { g.hop(bx, 61.0, tw, 32.0, da::THE, alpha(rgb(0x1f454c), 0.86), alpha(rgb(0x0f2327), 0.86)); }
            g.text_vua(tk_name(t), bx + tw / 2.0, 71.5, 12.0, tw - 8.0, 0.5, if on { rgb(0xfbe3a6) } else { INK }); g.text_c(&format!("{}/{}", self.st.cnt(t), self.st.cap_t(t)), bx + tw / 2.0, 88.0, 10.5, DIM); if warn { g.bt("u_canh", bx + tw - 4.0, 63.0, 17.0, 1.0, 0.0); }
            if clicked(&self.inp, bx, 61.0, tw, 32.0) { sfx("tap"); self.cur = t.to_string(); self.food.clear(); self.play = None; self.inp.click = None; }
        }
    }
    /// các hộp tin nổi trên bể: có bản mới, tính năng vừa mở, hướng dẫn tân thủ
    pub fn hop_tin(&mut self) {
        if self.panel != Panel::None { return; }
        if let Upd::Avail(info) = &self.upd {
            let g = &self.g; let lab = format!("Có bản mới {}", info.name); let w = g.tw(&lab, 14.0) + 118.0; let x = (g.lw - w) / 2.0; let y = if TK.iter().filter(|t| self.st.own(t.0)).count() > 1 { 100.0 } else { 66.0 };
            g.hop(x, y, w, 40.0, da::VANG, rgb(0x2c5a62), rgb(0x10262b)); g.bt("f_capnhat", x + 22.0, y + 20.0, 32.0, 1.0, 0.0); g.text(&lab, x + 42.0, y + 25.0, 14.0, INK);
            if button(g, &self.inp, x + w - 70.0, y + 5.0, 63.0, 30.0, "Xem", true, true) { self.open(Panel::Update); self.inp.click = None; return; }
        }
        if !self.unl.is_empty() && self.kp.is_none() && self.st.tut.map_or(true, |t| t as usize >= TUT.len()) {
            let g = &self.g; let n = self.unl.len().min(5); let h = 122.0 + n as f32 * 56.0; let y = 112.0; let (x, w) = (14.0, g.lw - 28.0);
            g.hop(x, y, w, h, da::BANG, rgb(0x1d464f), rgb(0x0a181c)); let tt = "Tính năng mới"; g.title_text(tt, g.lw / 2.0 - g.ttw(tt, 21.0) / 2.0, y + 34.0, 21.0, rgb(0xfbe3a6)); g.hop(x + 16.0, y + 42.0, w - 32.0, 6.0, da::GACH, rgb(0xe6bb58), WHITE); g.text_c(&format!("Cá của bạn đã đạt {}", cg_name(self.st.max_cg())), g.lw / 2.0, y + 63.0, 12.5, DIM);
            let mut go = None;
            for (j, (nm, p)) in self.unl.iter().take(5).enumerate() { let by = y + 72.0 + j as f32 * 56.0; g.the(x + 13.0, by, w - 26.0, 50.0); g.bt(crate::ui_eg::bt_ten(nm), x + 40.0, by + 25.0, 42.0, 1.0, 0.0); g.text(nm, x + 68.0, by + 30.0, 15.0, INK); if button(g, &self.inp, x + w - 113.0, by + 8.0, 92.0, 34.0, "Bắt đầu", true, true) { go = Some(p.clone()); } }
            let later = button(g, &self.inp, x + 13.0, y + h - 46.0, w - 26.0, 34.0, "Để sau", true, false);
            if let Some(p) = go { self.unl.clear(); self.open(p); self.inp.click = None; return; } else if later { self.unl.clear(); self.inp.click = None; }
            if self.inp.click.map_or(false, |c| c.y > y && c.y < y + h) { self.inp.click = None; }
        }
        if let Some(ti) = self.st.tut { if (ti as usize) < TUT.len() && self.kp.is_none() {
            let g = &self.g; let (tt, d) = TUT[ti as usize]; let (x, w) = (14.0, g.lw - 28.0); let lines = g.wrap(d, 14.0, w - 92.0); let h = (62.0 + lines.len() as f32 * 19.0).max(98.0) + 48.0; let y = g.lh - 192.0 - h;
            g.hop(x, y, w, h, da::BANG, rgb(0x1d464f), rgb(0x0a181c)); g.hop(x + 14.0, y + 16.0, 58.0, 58.0, da::O_DO, rgb(0xd8a94e), rgb(0x5f8a92)); g.bt(BT_TUT[(ti as usize).min(BT_TUT.len() - 1)], x + 43.0, y + 45.0, 48.0, 1.0, 0.0);
            g.title_text(tt, x + 82.0, y + 34.0, 18.0, rgb(0xfbe3a6)); for j in 0..TUT.len() { g.hop(x + w - 18.0 - (TUT.len() - j) as f32 * 9.0, y + 22.0, 7.0, 7.0, da::DAY, if j <= ti as usize { rgb(0xf3cb6b) } else { rgb(0x2a4148) }, if j <= ti as usize { rgb(0xb27a28) } else { rgb(0x1a2a2f) }); }
            for (j, l) in lines.iter().enumerate() { g.text(l, x + 82.0, y + 57.0 + j as f32 * 19.0, 14.0, INK); }
            let last = ti as usize + 1 == TUT.len(); let bw = (w - 28.0 - 8.0) / 2.0; let by = y + h - 47.0;
            if !last && button(g, &self.inp, x + 14.0, by, bw, 36.0, "Bỏ qua", true, false) { self.st.tut = Some(99); self.st.save(); self.inp.click = None; }
            if button(g, &self.inp, if last { x + 14.0 } else { x + 22.0 + bw }, by, if last { w - 28.0 } else { bw }, 36.0, if last { "Nhận quà tân thủ" } else { "Tiếp" }, true, true) {
                if last { self.st.xu += 300.0; self.st.ngoc += 20.0; self.st.tut = Some(99); self.say("Nhận 300 hạ thạch và 20 ngọc!"); } else { self.st.tut = Some(ti + 1); }
                self.st.save(); self.inp.click = None;
            }
            if self.inp.click.map_or(false, |c| c.y > y && c.y < y + h) { self.inp.click = None; }
        } }
    }
    pub fn draw_toast(&self) {
        let g = &self.g; if self.toast.1 <= 0.0 { return; }
        let a = (self.toast.1.min(0.4) / 0.4).clamp(0.0, 1.0); let lines = g.wrap(&self.toast.0, 14.0, g.lw - 80.0); let h = lines.len() as f32 * 19.0 + 17.0; let w = lines.iter().map(|l| g.tw(l, 14.0)).fold(0.0, f32::max) + 36.0; let y = g.lh - if self.panel == Panel::None { 138.0 } else { 34.0 } - h;
        g.hop(g.lw / 2.0 - w / 2.0, y, w, h, da::VANG, alpha(rgb(0x24454d), 0.97 * a), alpha(rgb(0x0d1c20), 0.97 * a)); for (i, l) in lines.iter().enumerate() { g.text_c(l, g.lw / 2.0, y + 22.5 + i as f32 * 19.0, 14.0, alpha(INK, a)); }
    }
}
