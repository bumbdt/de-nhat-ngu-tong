// Các cảnh động nằm trong bảng: vách khoáng, lò đan, đèn thần, vòng quay, Linh Tuyền, bong bóng, đua cá, chiến trường, bản đồ lịch luyện.
// Mỗi trang gồm phần cảnh (`*_ve`, vẽ thẳng bằng macroquad qua LegK, nhận chạm từ self.inp) và phần egui (`e_*`: chữ, nút, danh sách).
use super::*;
use crate::da::{self, rgb, K};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

fn dt() -> f32 { get_frame_time().min(0.1) }
/// hai nút cạnh nhau; trả về 0, 1 hoặc không
pub fn hai_nut(ui: &mut eg::Ui, a: (&str, K, bool), b: (&str, K, bool)) -> Option<usize> { let w = (ui.available_width() - 7.0) / 2.0; let mut r = None; ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; let k = eg::vec2(w, 44.0); if da::nut(ui, a.0, a.1, k, a.2, None) { r = Some(0); } if da::nut(ui, b.0, b.1, k, b.2, None) { r = Some(1); } }); r }
impl Gfx {
    /// chữ có viền tối, canh giữa; dùng cỡ phóng nên không nạp chữ mới khi đổi cỡ
    pub fn chu_noi(&self, t: &str, x: f32, y: f32, z: f32, c: Color) { let w = self.ttw_zoom(t, z); let v = z * 0.07; for (a, b) in [(-v, 0.0), (v, 0.0), (0.0, -v), (0.0, v * 1.3)] { self.title_zoom(t, x - w / 2.0 + a, y + b, z, Color::new(0.04, 0.02, 0.03, 0.85 * c.a)); } self.title_zoom(t, x - w / 2.0, y, z, c); }
    /// nền tối của một cảnh, bo góc như thẻ
    fn san(&self, x: f32, y: f32, w: f32, h: f32, a: u32, b: u32) { self.hop(x, y, w, h, da::THE, rgb(a), rgb(b)); }
}
pub const DA_MAU: [&str; 7] = ["#6a7078", "#8a6a50", "#7a8090", "#8a7a4a", "#4a7a72", "#6a5a88", "#8a8a9a"];

impl App {
    // ---------------- vách khoáng ----------------
    pub fn mine_rock(&mut self, x: f32, y: f32, w: f32) -> f32 {
        let tt = self.stg; let lock = tt > self.st.max_tier(); let h = w * 0.62;
        if self.ore.as_ref().map_or(true, |o| o.t != tt) { self.ore = Some(Ore { t: tt, hp: 10.0, mx: 10.0, hit: 0.0, hi: r() < 0.12, fx: vec![] }); }
        let o = self.ore.as_ref().unwrap(); let g = &self.g; let t = self.t; g.san(x, y, w, h, 0x1c2428, 0x090d0f);
        let (cx, cy) = (x + w * 0.5, y + h * 0.54); let mau = hex(DA_MAU[tt]); let sang = rk_color(tt);
        // hang: đá quanh mép, đèn lồng hắt sáng
        for (px, py, rx, ry, s) in [(0.06f32, 0.92f32, 62.0f32, 50.0f32, 1.0f32), (0.95, 0.90, 66.0, 54.0, 3.0), (0.02, 0.35, 34.0, 62.0, 5.0), (0.98, 0.34, 34.0, 60.0, 7.0), (0.30, 1.0, 50.0, 22.0, 9.0), (0.70, 1.0, 54.0, 22.0, 2.0)] { g.fx_rock(x + w * px, y + h * py, rx, ry, mix(mau, BLACK, 0.55), mix(mau, BLACK, 0.35), s); }
        for (px, s) in [(0.12f32, 1.0f32), (0.88, 2.0)] { let k = 0.62; g.fx_star(x + w * px, y + 30.0, 78.0, alpha(hex("#ff9a4a"), 0.30 + 0.05 * (t * 5.0 + s).sin())); g.tranh("d_den", x + w * px, y, k, (t * 0.8 + s).sin() * 0.05, 1.0, WHITE); }
        let sh = o.hit * 5.0; let (bx, by) = (cx + (r() as f32 - 0.5) * sh, cy + (r() as f32 - 0.5) * sh); let v = 1.0 - o.hp / o.mx;
        g.ell(cx, y + h * 0.88, 118.0, 13.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.5)); if o.hi { g.fx_aura(bx, by, 150.0, alpha(hex("#ffd35a"), 0.75), WHITE, 5, 2.0); } else { g.fx_star(bx, by, 170.0, alpha(sang, 0.16)); }
        g.fx_rock(bx, by, 98.0, 74.0, if o.hi { mix(mau, hex("#ffcf4a"), 0.45) } else { mau }, mix(mau, WHITE, 0.25), 4.0 + tt as f32 * 1.7);
        // vết nứt lan dần
        let n = (v * 9.0).ceil() as usize; for j in 0..n { let a = j as f32 * 2.3 + 0.4; let mut p = vec2(bx, by); let mut d = a; for i in 0..4 { let q = p + vec2(d.cos(), d.sin() * 0.78) * (15.0 + 5.0 * ((j * 3 + i) % 3) as f32); g.line(p.x, p.y, q.x, q.y, 3.0 - i as f32 * 0.6, Color::new(0.02, 0.02, 0.04, 0.85)); g.line(p.x + 1.0, p.y + 1.0, q.x + 1.0, q.y + 1.0, 1.0, alpha(if o.hi { hex("#ffe89a") } else { sang }, 0.55)); p = q; d += if (i + j) % 2 == 0 { 0.6 } else { -0.7 }; } }
        let kh = format!("khoang{}", tt); for (i, (dx, dy, z)) in [(-46.0f32, 6.0f32, 56.0f32), (34.0, -28.0, 60.0), (8.0, 22.0, 66.0), (-14.0, -36.0, 48.0), (60.0, 18.0, 46.0)].iter().enumerate() { g.bt(&kh, bx + dx, by + dy, z * (1.0 + 0.05 * o.hit * (i as f32 * 2.0).sin()), 1.0, 0.0); let q = (t * 1.7 + i as f32 * 1.3).sin(); if q > 0.5 { g.fx_star(bx + dx + 6.0, by + dy - 10.0, 20.0 * (q - 0.5) * 2.0, mix(sang, WHITE, 0.6)); } }
        // cuốc
        let cu = -0.55 + o.hit * 1.15 + (t * 1.4).sin() * 0.03; g.bt_xoay("f_mo", bx + 104.0 - o.hit * 26.0, by - 54.0 + o.hit * 16.0, 84.0, 1.0, cu, 1.0);
        for f in &o.fx { if f.5.is_empty() { g.bt_xoay(&kh, f.0, f.1, 17.0, f.4.min(1.0), f.0 * 0.2, 1.0); } else { g.chu_noi(&f.5, f.0, f.1, 18.0, alpha(hex("#ffe9b0"), f.4.min(1.0))); } }
        g.thanh(x + w * 0.22, y + h - 20.0, w * 0.56, 11.0, o.hp / o.mx, if o.hi { hex("#ffcf4a") } else { hex("#e0905a") });
        if lock { g.rect(x + 2.0, y + 2.0, w - 4.0, h - 4.0, Color::new(0.0, 0.0, 0.0, 0.55)); g.bt("u_khoa", cx, cy - 12.0, 54.0, 1.0, 0.0); g.text_c(&format!("{}: {} mới xuống được", MN[tt], need_t(tt).to_lowercase()), cx, cy + 34.0, 14.0, INK); }
        else { let s = if o.hi { format!("Gặp mạch giàu! Đào {} nào", KN[tt]) } else { format!("Chạm liên tục để đào {}", KN[tt]) }; let tw = g.tw(&s, 13.5) + 28.0; g.hop(cx - tw / 2.0, y + 9.0, tw, 25.0, da::VIEN, alpha(rgb(0x24454d), 0.92), alpha(rgb(0x0d1c20), 0.92)); g.text_c(&s, cx, y + 26.5, 13.5, if o.hi { GOLD } else { INK }); }
        if !lock && clicked(&self.inp, x, y, w, h) {
            let b = self.st.fish.iter().map(State::dig_p).fold(1.0, f64::max); let crit = r() < 0.12; let c = self.inp.click.unwrap(); let o = self.ore.as_mut().unwrap(); o.hp -= (if crit { 3.0 } else { 1.0 }) * (1.0 + (b * 0.15).min(1.2)) as f32; o.hit = 1.0; sfx(if crit { "crack" } else { "hit" });
            for _ in 0..if crit { 12 } else { 6 } { o.fx.push((c.x + (r() as f32 - 0.5) * 54.0, c.y + (r() as f32 - 0.5) * 30.0, 0.0, 0.0, 0.5 + r() as f32 * 0.3, String::new())); } if crit { o.fx.push((c.x, c.y - 26.0, 0.0, 0.0, 0.7, "Chí mạng".into())); }
            if o.hp <= 0.0 { let hi = o.hi; let m = self.st.ore_break(tt, hi); sfx("coin"); let mut fx = vec![(cx, y + h * 0.32, 0.0, 0.0, 1.4, m)]; for _ in 0..14 { fx.push((cx + (r() as f32 - 0.5) * 150.0, cy + (r() as f32 - 0.5) * 100.0, 0.0, 0.0, 0.6 + r() as f32 * 0.4, String::new())); } self.ore = Some(Ore { t: tt, hp: 10.0, mx: 10.0, hit: 0.0, hi: r() < 0.12, fx }); }
        }
        h
    }
    // ---------------- lò luyện đan ----------------
    pub fn e_lo(&mut self, ui: &mut eg::Ui) {
        let Some(l) = self.lo.as_ref() else { self.open(Panel::Alchemy); return }; let (i, tt, end, n) = (l.i, l.t, l.end, l.n); let h = (ui.clip_rect().height() - if end { 150.0 } else { 42.0 }).clamp(330.0, 560.0); self.leg(ui, LegK::Lo, h);
        if !end { note(ui, "Giữ ngón tay để thổi lửa, thả ra thì lửa hạ. Giữ ngọn lửa nằm trong vùng xanh càng lâu, đan ra càng nhiều."); return; }
        ui.label(RichText::new(if n > 0 { format!("{}! Được {} viên {}.", ["", "Hạ phẩm", "Trung phẩm", "Thượng phẩm", "Cực phẩm"][n as usize], n, rcp_name(i, tt)) } else { "Lửa quá loạn, mẻ đan cháy mất rồi.".into() }).size(15.0).color(if n > 0 { C_GOLD } else { C_RED }));
        match hai_nut(ui, ("Quay lại", K::Xanh, true), ("Luyện tiếp", K::Vang, self.st.rc_ok(i, tt))) { Some(0) => { self.lo = None; self.open(Panel::Alchemy); } Some(1) => { self.st.rc_pay(i, tt); self.st.save(); self.lo = Some(Lo { i, t: tt, h: 0.35, z: 0.5, g: 0.0, tm: 9.0, ok: 0.0, all: 0.0, end: false, n: 0 }); } _ => {} }
    }
    fn lo_ve(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let Some(l) = self.lo.as_ref() else { return }; let g = &self.g; let t = self.t; g.san(x, y, w, h, 0x3a2018, 0x0e0706); let cx = x + w * 0.44; let ck = 92.0; let day = y + h - ck - 14.0; let k = ((day - y - 46.0) / 206.0).min(1.12); let lua = if l.end { 0.25 } else { 0.35 + l.h }; let trong = (l.h - l.z).abs() < 0.13 && !l.end; let mau = rk_color(l.t);
        g.fx_star(cx, day - 70.0 * k, 300.0, alpha(hex("#ff7a2a"), 0.22 + 0.20 * lua)); g.ell(cx, day + 3.0, 128.0, 15.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.55)); g.fx_circle(cx, day + 2.0, 138.0, 0.20, alpha(if trong { hex("#8affc0") } else { hex("#ff9a4a") }, 0.75));
        let ngon = |j: i32, sau: bool| { let u = j as f32 / 4.0; let cao = (if sau { 96.0 } else { 58.0 }) * lua * (1.0 - u.abs() * 0.45) * (0.85 + 0.15 * (t * 11.0 + j as f32 * 2.0).sin()) + 14.0; let p = vec2(cx + u * 66.0, day + if sau { 0.0 } else { 5.0 }); g.fx_flame(p, vec2(u * 0.18 + (t * 6.0 + j as f32).sin() * 0.05, -1.0), cao, if sau { 22.0 } else { 15.0 }, if l.h > 0.86 && !l.end { hex("#ff3a2a") } else { hex("#ff7a22") }, hex("#fff2b0"), j as f32 * 3.7 + if sau { 0.0 } else { 9.0 }); };
        for j in -4..=4 { ngon(j, true); } let rung = if l.end { 0.0 } else { l.h * 1.4 }; let (jx, jy) = ((r() as f32 - 0.5) * rung, (r() as f32 - 0.5) * rung); if trong { g.fx_aura(cx, day - 100.0 * k, 150.0 * k, alpha(mau, 0.55), WHITE, 4, 2.0); } g.tranh("lo_dan", cx + jx, day - 12.0 + jy, k, 0.0, 1.0, mix(WHITE, hex("#ffb08a"), (lua - 0.5).clamp(0.0, 0.6))); for j in -4..=4 { ngon(j, false); }
        for j in 0..14 { let z = j as f32; let q = (t * (0.5 + 0.3 * (z * 0.37).fract()) + z * 0.618).fract(); let px = cx + ((z * 0.379).fract() - 0.5) * 130.0 + (t * 2.0 + z).sin() * 6.0; g.fx_star(px, day - q * 150.0, 9.0 * (1.0 - q), alpha(hex("#ffc85a"), 0.9 * (1.0 - q))); }
        if !l.end { for j in 0..3 { let z = j as f32; let q = (t * 0.34 + z * 0.333).fract(); let c = if trong { mix(mau, WHITE, 0.4) } else if l.h > l.z { hex("#4a4048") } else { hex("#8a9aa0") }; g.fx_cloud(cx + (z - 1.0) * 26.0 * k + (t + z).sin() * 6.0, day - (190.0 + q * 60.0) * k, 26.0 + 22.0 * q, 16.0 + 12.0 * q, alpha(c, 0.42 * (1.0 - q)), WHITE, if trong { 0.7 } else { 0.2 }, z * 3.0); } }
        // thước lửa
        let (gx, gy, gh) = (x + w - 52.0, y + 52.0, h - ck - 52.0 - 34.0); g.text_c("Quá lửa", gx + 13.0, gy - 7.0, 10.5, rgb_(0xff9a8a)); g.text_c("Nguội", gx + 13.0, gy + gh + 14.0, 10.5, rgb_(0x9ac8d8)); g.hop(gx, gy, 26.0, gh, da::RANH, rgb(0x140a08), rgb(0x2a1812));
        let z0 = gy + gh * (1.0 - (l.z + 0.13).min(1.0)); let zh = gh * 0.26; if trong { g.hop(gx - 3.0, z0 - 3.0, 32.0, zh + 6.0, da::DAY, alpha(rgb(0xc8ffd8), 0.45), alpha(rgb(0x5ae08a), 0.45)); } g.hop(gx + 2.0, z0, 22.0, zh, da::DAY, if trong { rgb(0x9affb8) } else { rgb(0x4fa876) }, if trong { rgb(0x3ac070) } else { rgb(0x2a6a48) });
        let py = gy + gh * (1.0 - l.h); g.fx_star(gx + 13.0, py, 46.0, alpha(hex("#ffd35a"), 0.7)); g.hop(gx - 9.0, py - 6.5, 44.0, 13.0, da::DAY, rgb(0xfff0b0), rgb(0xe08a2a)); g.bt("f_dan", gx - 18.0, py, 25.0, 1.0, 0.0);
        // thời gian và số viên dự kiến
        g.bt("u_gio", x + 22.0, y + 22.0, 27.0, 1.0, 0.0); g.thanh(x + 39.0, y + 15.0, w - 118.0, 14.0, l.tm / 9.0, if l.tm < 2.5 { hex("#ff6a4a") } else { hex("#f3cb6b") }); let sc = l.ok / l.all.max(0.1); let du = if l.end { l.n as usize } else if l.all < 0.4 { 0 } else { [0.2, 0.42, 0.62, 0.82].iter().filter(|&&q| sc > q).count() };
        let ic = format!("{}{}", RCP[l.i].0, l.t); for j in 0..4 { let on = j < du; g.bt(&ic, x + 26.0 + j as f32 * 30.0, y + 54.0, 29.0, if on { 1.0 } else { 0.28 }, if on { 0.0 } else { 1.0 }); }
        if l.end { let n = l.n as usize; for j in 0..n { let a = -1.57 + (j as f32 - (n as f32 - 1.0) / 2.0) * 0.55; let p = vec2(cx + a.cos() * 108.0 * k, day - 118.0 * k + a.sin() * 96.0 * k + (t * 2.0 + j as f32).sin() * 4.0); g.fx_star(p.x, p.y, 86.0, alpha(mau, 0.8)); g.bt(&ic, p.x, p.y, 60.0, 1.0, 0.0); } if n == 0 { for j in 0..5 { let z = j as f32; g.fx_cloud(cx + (z - 2.0) * 26.0, day - 190.0 * k + (t + z).sin() * 5.0, 40.0, 26.0, Color::new(0.12, 0.10, 0.12, 0.7), WHITE, 0.1, z * 2.0); } } }
        else { let giu = self.inp.down && self.inp.pos.y > y; let (bx, by, bw) = (x + 12.0, y + h - ck + 6.0, w - 24.0); g.nut_ve(bx, by, bw, ck - 18.0, "", K::Vang, giu); let d = if giu { 1.0 } else { 0.0 }; g.bt("the3", bx + bw * 0.5 - 98.0, by + (ck - 18.0) / 2.0 + d, 50.0, 1.0, 0.0); g.text_c(if giu { "Đang thổi lửa" } else { "Giữ để thổi lửa" }, bx + bw * 0.5 + 18.0, by + (ck - 18.0) / 2.0 + 6.5 + d, 18.0, rgb(0x35200a)); note_btn(bx, by, bw, ck - 18.0, "Thổi lửa", false); }
    }
    // ---------------- đèn thần ----------------
    pub fn e_den(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); let w = ui.available_width(); let h = (ui.clip_rect().height() - 250.0).clamp(190.0, 330.0); let pity = self.st.pity.min(9) as f32 / 9.0;
        let o = self.eg_draw(ui, w, h, Box::new(move |g: &Gfx, t: f32, o: eg::Pos2| {
            let (cx, by) = (o.x + w / 2.0, o.y + h - 30.0); let k = ((h - 60.0) / 150.0).min(1.35); g.san(o.x, o.y, w, h, 0x2c2046, 0x0c0918); for j in 0..12 { let a = j as f32 * 0.5236 + t * 0.10; let d = vec2(a.cos(), a.sin()); g.fx_beam(vec2(cx, by - 60.0 * k), vec2(cx, by - 60.0 * k) + d * h * 0.9, 12.0, alpha(hex("#ffd88a"), 0.05 + 0.05 * pity), 1.0, 0.0); }
            g.fx_star(cx, by - 56.0 * k, 260.0 * k, alpha(hex("#ffb84a"), 0.26 + 0.16 * pity)); g.ell(cx, by + 2.0, 92.0 * k, 11.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.5)); g.fx_circle(cx, by + 2.0, 128.0 * k, 0.20, alpha(hex("#ffd88a"), 0.8));
            // khói linh khí bay ra từ vòi
            let voi = vec2(cx - 88.0 * k, by - 76.0 * k); for j in 0..9 { let z = j as f32; let q = (t * 0.17 + z / 9.0).fract(); let p = voi + vec2((q * 5.0 + t * 0.7).sin() * 20.0 * q + q * 58.0, -q * h * 0.52); g.fx_cloud(p.x, p.y, 14.0 + 38.0 * q, 11.0 + 26.0 * q, alpha(mix(hex("#b48aff"), hex("#7ad8ff"), (z * 0.37).fract()), 0.55 * (1.0 - q)), WHITE, 0.75, z * 2.3); }
            g.tranh("den_than", cx, by + (t * 1.4).sin() * 2.0, k, 0.0, 1.0, WHITE); for j in 0..12 { let z = j as f32; let q = (t * 0.22 * (0.6 + (z * 0.37).fract()) + z * 0.618).fract(); g.fx_star(o.x + w * (z * 0.379 + 0.04).fract(), o.y + h * (1.0 - q), 12.0 * (z * 0.43).fract() + 4.0, alpha(hex("#ffe8a8"), (q * 3.14).sin())); }
        }));
        let con = 10 - self.st.pity.min(9); da::thanh(ui, w, 16.0, self.st.pity.min(10) as f32 / 10.0, rgb(0xb47dff), &format!("Còn {} lượt chắc chắn ra Thánh phẩm trở lên", con));
        da::hang(ui, 18.0, true, |ui| { ui.spacing_mut().item_spacing = eg::vec2(4.0, 4.0); for (n, v) in LAMP.iter().enumerate() { da::vien(ui, &format!("{} {}%", rk_name(n).replace(" phẩm", ""), v.to_string().replace('.', ",")), rk_color(n)); } });
        let ok = self.st.ngoc >= 10.0 && self.st.room() && self.st.fish_room();
        if wide_i(ui, "f_denthan", if !self.st.fish_room() { "Các hồ hết chỗ" } else if !self.st.room() { "Hết chỗ cho linh noãn" } else { "Xoa đèn, 10 ngọc" }, ok, true) { if let Some(n) = self.st.lamp() { let i = self.st.eggs.len() - 1; self.hatch(i); self.burst(o.x + w / 2.0, o.y + 60.0, rk_color(n), 30 + n * 8, 240.0); self.st.save(); } }
        note(ui, "Xoa đèn để gọi một con cá ngẫu nhiên, nở ngay không cần ấp.");
    }
    // ---------------- vòng quay ----------------
    pub fn e_quay(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); let w = ui.available_width(); self.leg(ui, LegK::Wheel, w * 0.97); let dang = self.wh.sp > 0.0;
        if wide_i(ui, "f_vongquay", if dang { "Đang quay" } else { "Quay, 20 ngọc" }, !dang && self.st.ngoc >= 20.0, true) {
            self.st.ngoc -= 20.0; let mut q = r() * 100.0; let mut i = 0; while i < 7 { q -= WH[i].1; if q < 0.0 { break; } i += 1; }
            let wh = &mut self.wh; wh.fr = wh.a; let tau = std::f32::consts::TAU; let base = -std::f32::consts::FRAC_PI_2 - i as f32 * std::f32::consts::FRAC_PI_4 + (r() as f32 - 0.5) * 0.5; wh.to = base + tau * (((wh.a - base) / tau).ceil() + 5.0); wh.sp = 3.2; sfx("magic");
            let m = self.st.wh_give(i); self.wh.m = format!("Bạn nhận được {}!", m); self.st.save();
        }
        h2(ui, "Tỉ lệ"); da::luoi(ui, 2, 8, 34.0, |ui, i, r| { let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x1f3f47), rgb(0x14292e)); da::hinh(cat, BT_WH[i], r.min.x + 20.0, r.center().y, 27.0, 1.0, 0.0); let pw = da::vua(ui, r.max.x - 9.0, r.center().y, &format!("{}%", WH[i].1), 13.0, C_GOLD, 50.0, 1.0); da::vua(ui, r.min.x + 37.0, r.center().y, &WH[i].0.replace("Linh noãn", "Noãn"), 12.5, C_INK, r.width() - 54.0 - pw, 0.0); });
    }
    fn quay_ve(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let wh = &mut self.wh; if wh.sp > 0.0 { let cu = (wh.a / std::f32::consts::FRAC_PI_4).floor(); wh.sp -= dt(); let k = (wh.sp / 3.2).max(0.0); wh.a = wh.to - (wh.to - wh.fr) * k * k * k; if (wh.a / std::f32::consts::FRAC_PI_4).floor() != cu { sfx("tap"); } if wh.sp <= 0.0 { wh.a = wh.to; self.toast = (wh.m.clone(), 4.0); sfx("rare"); } }
        let (cx, cy, rr) = (x + w / 2.0, y + h / 2.0 + 5.0, w * 0.415); let g = &self.g; let t = self.t; let a0 = self.wh.a; let dang = self.wh.sp > 0.0; let e = std::f32::consts::FRAC_PI_4;
        g.fx_star(cx, cy, rr * 2.7, alpha(hex("#ffb84a"), if dang { 0.42 } else { 0.26 })); g.hop(cx - rr - 16.0, cy - rr - 11.0, (rr + 16.0) * 2.0, (rr + 16.0) * 2.0, da::VIEN, Color::new(0.0, 0.0, 0.0, 0.5), Color::new(0.0, 0.0, 0.0, 0.5)); g.hop(cx - rr - 16.0, cy - rr - 16.0, (rr + 16.0) * 2.0, (rr + 16.0) * 2.0, da::VIEN, rgb(0xffe08a), rgb(0x8a5418)); g.hop(cx - rr - 5.0, cy - rr - 5.0, (rr + 5.0) * 2.0, (rr + 5.0) * 2.0, da::VIEN, rgb(0x5a3410), rgb(0x2a1606));
        for i in 0..8 { let c = [hex("#c8862e"), hex("#2a8a8a"), hex("#4a9a4a"), hex("#a8487a"), hex("#b8702a"), hex("#6a4ac0"), hex("#2f6fc0"), hex("#c83a34")][i]; let mid = a0 + i as f32 * e; for s in 0..12 { let a1 = mid - e / 2.0 + s as f32 * e / 12.0; let a2 = a1 + e / 12.0 + 0.004; let sang = 1.0 - ((s as f32 - 5.5) / 5.5).abs() * 0.22; let p = |a: f32, r: f32| vec2(cx + a.cos() * r, cy + a.sin() * r); g.tri(p(a1, rr * 0.55), p(a1, rr), p(a2, rr), mix(c, BLACK, 1.0 - sang)); g.tri(p(a1, rr * 0.55), p(a2, rr), p(a2, rr * 0.55), mix(c, BLACK, 1.0 - sang)); g.tri(vec2(cx, cy), p(a1, rr * 0.56), p(a2, rr * 0.56), mix(mix(c, WHITE, 0.10), BLACK, 1.12 - sang)); } }
        for i in 0..8 { let a = a0 + (i as f32 + 0.5) * e; g.line(cx + a.cos() * 20.0, cy + a.sin() * 20.0, cx + a.cos() * rr, cy + a.sin() * rr, 2.4, rgb(0xffe08a)); }
        for i in 0..8 { let mid = a0 + i as f32 * e; let p = vec2(cx + mid.cos() * rr * 0.71, cy + mid.sin() * rr * 0.71); g.fx_star(p.x, p.y, 58.0, Color::new(1.0, 1.0, 1.0, 0.24)); g.bt(BT_WH[i], p.x, p.y - 5.0, 46.0, 1.0, 0.0); g.chu_noi(["Thạch", "5", "x3", "Bùa", "Bảo", "Thánh", "60", "Tiên"][i], p.x, p.y + 27.0, 13.0, WHITE); }
        for i in 0..20 { let a = i as f32 * std::f32::consts::TAU / 20.0; let on = if dang { ((t * 12.0) as usize + i) % 3 == 0 } else { ((t * 2.0) as usize + i) % 2 == 0 }; let p = vec2(cx + a.cos() * (rr + 10.5), cy + a.sin() * (rr + 10.5)); g.circ(p.x, p.y, 4.0, if on { rgb(0xfff6d0) } else { rgb(0xb8682a) }); if on { g.fx_star(p.x, p.y, 20.0, alpha(hex("#ffe89a"), 0.9)); } }
        g.hop(cx - 27.0, cy - 27.0, 54.0, 54.0, da::VIEN, rgb(0xffe89a), rgb(0x9a5c1a)); g.hop(cx - 20.0, cy - 20.0, 40.0, 40.0, da::VIEN, rgb(0xe8483a), rgb(0x7a1418)); g.bt("u_sao", cx, cy, 33.0, 1.0, 0.0);
        let ky = cy - rr - 20.0; let l = if dang { (t * 40.0).sin() * 0.10 } else { 0.0 }; g.tri(vec2(cx + l * 30.0, ky + 39.0), vec2(cx - 17.0, ky), vec2(cx + 17.0, ky), rgb(0x3a1606)); g.tri(vec2(cx + l * 30.0, ky + 34.0), vec2(cx - 13.0, ky + 2.0), vec2(cx + 13.0, ky + 2.0), rgb(0xffd35a)); g.hop(cx - 13.0, ky - 12.0, 26.0, 26.0, da::VIEN, rgb(0xff7a6a), rgb(0xa01c1c)); g.circ(cx - 4.0, ky - 4.0, 3.4, Color::new(1.0, 1.0, 1.0, 0.75));
    }
    // ---------------- Linh Tuyền ----------------
    pub fn e_cau(&mut self, ui: &mut eg::Ui, i: usize) {
        self.e_wallet(ui); let cu = self.cau.is_some(); let mut doi = None; let lv = self.st.lv;
        da::luoi(ui, 3, 3, 66.0, |ui, j, r| { let c = &CAU[j]; let ok = lv >= c.2; let on = i == j; let q = ui.interact(r, ui.id().with(("ho", j)), if ok && !cu { eg::Sense::click() } else { eg::Sense::hover() }); reg(&q, c.0, ok && !cu); if q.clicked() { sfx("tap"); doi = Some(j); } let cat = ui.clip_rect(); let (a, b) = if on { (rgb(0x6d5524), rgb(0x3b2d14)) } else if ok { (rgb(0x21424a), rgb(0x152b30)) } else { (rgb(0x182427), rgb(0x121c1f)) }; da::khoi(cat, r, if on { da::VANG } else { da::THE }, a, b); da::vua(ui, r.center().x, r.min.y + 21.0, c.0, 15.0, if ok { C_INK } else { C_DIM }, r.width() - 10.0, 0.5);
            if ok { let s = fmt_num(c.1); let gw = ui.painter().layout_no_wrap(s.clone(), eg::FontId::proportional(13.0), C_GOLD).size().x; da::hinh(cat, "xu0", r.center().x - gw / 2.0 - 2.0, r.min.y + 45.0, 22.0, 1.0, 0.0); da::vua(ui, r.center().x + 10.0, r.min.y + 45.0, &s, 13.0, C_GOLD, 90.0, 0.5); } else { da::vua(ui, r.center().x, r.min.y + 45.0, &format!("Tông cấp {}", c.2), 12.0, C_DIM, r.width() - 10.0, 0.5); } });
        if let Some(j) = doi { self.panel = Panel::Cau(j); self.cau_msg.clear(); return; }
        let q = &CAU[i]; let w = ui.available_width(); let h = (ui.clip_rect().height() - 330.0).clamp(214.0, 320.0); self.leg(ui, LegK::Cau(i), h);
        if let Some(cg) = self.cau {
            if wide_i(ui, "f_linhtuyen", &format!("Tung linh võng ({}/3)", cg.n + 1), true, true) {
                let p = (cg.ph.sin() * 0.5 + 0.5) as f32; let trung = p >= cg.z && p <= cg.z + cg.zw; let mut c2 = cg; if trung { c2.hits |= 1 << c2.n; sfx("coin"); } else { sfx("drop"); } c2.n += 1; c2.z = 0.1 + r() as f32 * 0.65; self.cau_fx = (0.6, p, trung);
                if c2.n >= 3 { self.cau = None; let s = c2.hits.count_ones(); let (m, egg) = self.st.cau_end(i, s); self.cau_msg = m; self.st.save(); if egg { let n = self.st.eggs.len() - 1; self.hatch(n); return; } } else { self.cau = Some(c2); }
            }
        } else if wide_i(ui, "f_linhtuyen", &format!("Thả câu, {} hạ thạch", fmt_num(q.1)), self.st.xu >= q.1 && self.st.lv >= q.2, true) { self.st.xu -= q.1; self.cau_msg.clear(); self.cau = Some(CauG { n: 0, hits: 0, ph: 0.0, z: 0.1 + r() as f32 * 0.65, zw: 0.18 }); }
        if !self.cau_msg.is_empty() { ui.label(RichText::new(&self.cau_msg).color(C_GOLD).size(14.5)); }
        h2(ui, "Tán tu quanh đây"); let ks: Vec<&str> = q.3.iter().copied().filter(|k| has_sp(k)).collect();
        da::luoi(ui, 4, ks.len(), 84.0, |ui, j, r| { let cat = ui.clip_rect(); if !cat.intersects(r) { return; } let k = ks[j]; let co = self.st.dex_n(k) > 0; let p = eg::Rect::from_min_size(r.min, eg::vec2(r.width(), 58.0)); da::khoi(cat, p, da::O_DO, if co { rgb(0x5f8a92) } else { rgb(0xf3cb6b) }, rgb(0x5f8a92)); let f = Fish { k: k.into(), ..Default::default() }; self.ca_tai(cat, p.shrink(2.5), &f, 1.0); if !co { da::de_chu(cat, "Mới", p.max.x - 2.0, p.min.y + 6.0, 10.5, rgb(0x35200a), 1.0, Some(rgb(0xf3cb6b))); } da::vua(ui, r.center().x, r.max.y - 13.0, sp_name(k), 11.5, C_INK, r.width(), 0.5); });
        let _ = w; note(ui, "Tung linh võng 3 lần, bấm khi võng nằm trong vùng sáng xanh. Trúng cả 3 thì 75% chiêu mộ được, trúng 2 thì 35%.");
    }
    fn cau_ve(&mut self, i: usize, x: f32, y: f32, w: f32, h: f32) {
        if let Some(c) = self.cau.as_mut() { c.ph += dt() * (1.4 + c.n as f32 * 0.35); } self.cau_fx.0 = (self.cau_fx.0 - dt()).max(0.0); let g = &self.g; let t = self.t; let kep = |x: f32, y: f32, w: f32, h: f32| (x, y, w, h); let _ = kep;
        g.scene_nho(x, y, w, h, t, i); let ks: Vec<&str> = CAU[i].3.iter().copied().filter(|k| has_sp(k)).collect();
        for j in 0..4 { if ks.is_empty() { break; } let z = j as f32; let k = ks[(j * 3 + i) % ks.len()]; let dir = if j % 2 == 0 { 1.0 } else { -1.0 }; let u = (t * (0.05 + 0.02 * z) + z * 0.27).fract(); let px = x + w * if dir > 0.0 { u * 1.3 - 0.15 } else { 1.15 - u * 1.3 }; let f = Fish { k: k.into(), ..Default::default() }; g.fish(k, &look(&f), px, y + h * (0.24 + 0.13 * z) + (t * 1.2 + z).sin() * 5.0, 17.0 + 2.0 * z, dir, t * 1.3 + z, 0.0, 0.80); }
        let (bx, bw, by) = (x + 26.0, w - 52.0, y + h - 56.0); g.hop(bx - 14.0, by - 14.0, bw + 28.0, 28.0, da::RANH, alpha(rgb(0x06181e), 0.85), alpha(rgb(0x12323a), 0.85));
        if let Some(c) = self.cau.as_ref() {
            let p = (c.ph.sin() * 0.5 + 0.5) as f32; let trong = p >= c.z && p <= c.z + c.zw; g.hop(bx + c.z * bw, by - 11.0, c.zw * bw, 22.0, da::DAY, if trong { rgb(0xb0ffc8) } else { rgb(0x5ad08a) }, if trong { rgb(0x4ae08a) } else { rgb(0x2a7a50) }); if trong { g.fx_star(bx + (c.z + c.zw / 2.0) * bw, by, 90.0, alpha(hex("#8affb8"), 0.6)); } let q = vec2(bx + p * bw, by); g.fx_star(q.x, q.y, 62.0, alpha(hex("#ffe27a"), 0.7)); g.tranh("vo", q.x, q.y, 0.56, (t * 1.5).sin() * 0.1, 1.0, WHITE);
        } else { g.text_c("Mặt nước Linh Tuyền gợn sóng", x + w / 2.0, by + 5.0, 13.5, DIM); }
        let (con, hits) = self.cau.map_or((0, 0), |c| (c.n, c.hits)); for k in 0..3u32 { let px = x + w / 2.0 + (k as f32 - 1.0) * 34.0; let py = y + 24.0; g.hop(px - 13.0, py - 13.0, 26.0, 26.0, da::VIEN, alpha(rgb(0x24454d), 0.9), alpha(rgb(0x0d1c20), 0.9)); if k < con { g.bt(if hits & (1 << k) != 0 { "u_ok" } else { "u_dong" }, px, py, if hits & (1 << k) != 0 { 24.0 } else { 17.0 }, 1.0, 0.0); } }
        let f = self.cau_fx; if f.0 > 0.0 { let q = 1.0 - f.0 / 0.6; let c = if f.2 { hex("#8affb8") } else { hex("#ff9a8a") }; let px = bx + f.1 * bw; g.fx_ring(px, by, 90.0, 66.0, c, q); g.chu_noi(if f.2 { "Trúng!" } else { "Hụt" }, px.clamp(x + 40.0, x + w - 40.0), by - 26.0 - q * 26.0, 22.0, alpha(c, 1.0 - q * q)); }
    }
    // ---------------- vớt bong bóng ----------------
    pub fn e_bong(&mut self, ui: &mut eg::Ui) {
        let Some(v) = self.bub.as_ref() else { self.open(Panel::Event); return }; let (end, s, con) = (v.end, v.s, v.t); let w = ui.available_width();
        da::hang(ui, 26.0, false, |ui| { ui.spacing_mut().item_spacing.x = 7.0; da::bt(ui, "u_gio", 26.0); da::thanh(ui, w - 130.0, 16.0, con / 20.0, if con < 5.0 { rgb(0xff6a4a) } else { rgb(0xf3cb6b) }, &format!("{} giây", con.max(0.0).ceil())); da::bt(ui, "evp", 26.0); ui.label(RichText::new(format!("{}", s)).size(18.0).color(C_GOLD)); });
        let h = (ui.clip_rect().height() - if end { 104.0 } else { 58.0 }).clamp(300.0, 620.0); self.leg(ui, LegK::Bong, h);
        if end { let l = self.st.ev_left(); match hai_nut(ui, ("Quay lại", K::Xanh, true), (&if l > 0 { format!("Chơi tiếp, còn {}", l) } else { "Hết lượt".into() }, K::Vang, l > 0)) { Some(0) => { self.bub = None; self.open(Panel::Event); } Some(1) => { self.st.evd.n += 1; self.st.save(); self.bub = Some(BubG { t: 20.0, s: 0, b: vec![], n: 0.0, fx: vec![], end: false }); } _ => {} } }
        else { note(ui, "Chạm bong bóng để vớt điểm, tránh nhím biển."); }
    }
    fn bong_ve(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let Some(mut v) = self.bub.take() else { return }; let d = dt(); let e = &EV[day_n(0)]; let k = w / 680.0; let vh = h / k; v.t -= d; v.n -= d;
        if !v.end && v.n < 0.0 { v.n = 0.34; let q = r(); let ty = if q < 0.2 { 2 } else if q < 0.34 { 3 } else if q < 0.42 { 4 } else { 1 }; v.b.push(BubB { x: 60.0 + r() as f32 * 560.0, y: vh + 60.0, r: match ty { 4 => 58.0, 1 => 42.0, _ => 50.0 }, ty, v: [0, 2, 5, -6, 10][ty as usize], sp: (150.0 + r() as f32 * 130.0 + (20.0 - v.t) * 5.0) * vh / 760.0, k: e.1[gen_range(0, 2)], w: r() as f32 * 6.0 }); }
        let tm = self.t; for b in v.b.iter_mut() { b.y -= b.sp * d; b.x += (tm * 2.0 + b.w).sin() * 0.8; } v.b.retain(|b| b.y > -70.0);
        if let Some(c) = self.inp.click { if !v.end && c.y > y && c.y < y + h { let (px, py) = ((c.x - x) / k, (c.y - y) / k); let gan = |i: usize| vec2(v.b[i].x, v.b[i].y).distance(vec2(px, py)); if let Some(bi) = (0..v.b.len()).filter(|&i| gan(i) < v.b[i].r + 20.0).min_by(|a, b2| gan(*a).partial_cmp(&gan(*b2)).unwrap()) { let b = v.b.remove(bi); v.s = (v.s + b.v).max(0); sfx(if b.v < 0 { "hit" } else if b.v > 4 { "rare" } else { "coin" }); v.fx.push((b.x, b.y, format!("{}{}", if b.v > 0 { "+" } else { "" }, b.v), 1.0, b.v > 0)); } self.inp.click = None; } }
        let g = &self.g; let mau = hex(e.2); g.san(x, y, w, h, 0x173a4a, 0x071019); g.fx_star(x + w * 0.5, y + h * 0.15, w * 1.5, alpha(mau, 0.30)); if !g.lq { g.fx_water(x + 1.0, y + 1.0, w - 2.0, h - 2.0, alpha(mix(mau, WHITE, 0.5), 0.8)); }
        for (px, s) in [(0.10f32, 0.62f32), (0.92, 0.7)] { g.fx_kelp(x + w * px, y + h, h * 0.42 * s, 10.0, tm + px, hex("#1f6a4a"), hex("#9fe8a0")); } g.tranh("d_san", x + w * 0.80, y + h + 2.0, 0.9, 0.0, 1.0, Color::new(0.75, 0.85, 0.9, 1.0)); g.tranh("d_cung", x + w * 0.42, y + h + 6.0, 0.86, 0.0, 1.0, Color::new(0.34, 0.50, 0.58, 0.95));
        for b in &v.b { let (bx, by, br) = (x + b.x * k, y + b.y * k, b.r * k); if by > y + h + 40.0 { continue; } let z = br / 34.0; if b.ty == 3 { g.fx_star(bx, by, br * 3.0, alpha(hex("#ff3a5a"), 0.30)); g.tranh("nhim", bx, by, z * 1.02, (tm * 1.5 + b.w).sin() * 0.25, 1.0, WHITE); continue; }
            if b.ty != 1 { g.fx_star(bx, by, br * 3.2, alpha(if b.ty == 4 { mau } else { hex("#ffe27a") }, 0.45)); } match b.ty { 4 => { let lk = look(&Fish { k: b.k.into(), ..Default::default() }); g.fish(b.k, &lk, bx + br * 0.12, by, br * 0.42, 1.0, tm, 0.0, 1.0); } 2 => g.bt("evp", bx, by, br * 1.15, 1.0, 0.0), _ => g.bt("evp", bx, by, br * 0.72, 0.9, 0.0) } g.tranh("bong", bx, by, z * (1.0 + 0.03 * (tm * 4.0 + b.w).sin()), 0.0, 1.0, WHITE); }
        for f in v.fx.iter_mut() { f.3 -= d * 1.5; f.1 -= 70.0 * d; let (px, py) = (x + f.0 * k, y + f.1 * k); g.fx_ring(px, py + (1.0 - f.3) * 30.0, 60.0, 60.0, if f.4 { hex("#ffe96b") } else { hex("#ff6a6a") }, (1.0 - f.3).clamp(0.0, 1.0)); g.chu_noi(&f.2, px, py, 25.0, alpha(if f.4 { hex("#ffe96b") } else { hex("#ff8a8a") }, f.3.max(0.0))); } v.fx.retain(|f| f.3 > 0.0);
        if v.t <= 0.0 && !v.end { v.end = true; v.b.clear(); sfx("rare"); self.st.evp += v.s as f64; self.st.st_add("ev", 1.0); self.st.save(); } if v.end { g.chu_noi(&format!("+{} điểm", v.s), x + w / 2.0, y + h * 0.42, 38.0, hex("#ffe27a")); g.text_c("Đã cộng vào điểm sự kiện", x + w / 2.0, y + h * 0.42 + 30.0, 14.0, INK); } self.bub = Some(v);
    }
    // ---------------- đua cá ----------------
    pub fn e_dua(&mut self, ui: &mut eg::Ui) {
        if self.race.is_none() {
            note(ui, "Phí 50 hạ thạch. Chọn cá trưởng thành rồi bấm thật nhanh nút Bơi. Cá vui và cảnh giới cao bơi nhanh hơn."); let ngheo = self.st.xu < 50.0; self.e_wallet(ui);
            let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| !away(&self.st.fish[i])).collect(); l.sort_by(|a, b| self.st.fish[*b].sv(2).partial_cmp(&self.st.fish[*a].sv(2)).unwrap());
            if let Some(fi) = self.luoi_ca(ui, &l, |a, i| { let f = &a.st.fish[i]; let y = if f.stage() < 2 { "Cần cấp 10" } else if !f.ill.is_empty() { "Đang bệnh" } else if f.hg < 15.0 { "Đang đói" } else if ngheo { "Thiếu 50 hạ thạch" } else { "" }; (if y.is_empty() { format!("Tốc độ {}", f.sv(2)) } else { y.into() }, y.is_empty(), false) }) {
                self.dua_moi(fi);
            } return;
        }
        let xong = !self.race.as_ref().unwrap().done.is_empty(); let w = ui.available_width(); let h = (ui.clip_rect().height() - if xong { 100.0 } else { 130.0 }).clamp(280.0, 460.0); self.leg(ui, LegK::Dua, h);
        let rc = self.race.as_ref().unwrap(); let (cho, done) = (rc.w, rc.done.clone());
        if xong { ui.label(RichText::new(done).size(16.0).color(C_GOLD)); match hai_nut(ui, ("Quay lại", K::Xanh, true), ("Đua tiếp", K::Vang, true)) { Some(0) => { self.race = None; self.open(Panel::Act); } Some(1) => self.race = None, _ => {} } }
        else if da::nut(ui, if cho > 0.0 { "Chuẩn bị" } else { "Bơi! Bấm liên tục" }, K::Vang, eg::vec2(w, 96.0), true, Some("sn2")) && cho <= 0.0 { let p = &mut self.race.as_mut().unwrap().ps[0]; p.b = (p.b + 2.2).min(8.0); }
    }
    /// vào một cuộc đua mới với con cá fi
    pub fn dua_moi(&mut self, fi: usize) {
        self.st.xu -= 50.0; let f = &self.st.fish[fi]; let ks = sp_keys(); let mut ps = vec![RaceP { f: f.clone(), x: 0.0, b: 0.0, v: 5.6 + f.cg as f32 * 0.3 + f.joy / 140.0 + f.rk() as f32 * 0.2 + f.sv(2) as f32 * 0.02, s: r() as f32 * 9.0 }];
        for _ in 0..3 { let k = ks[gen_range(0, ks.len().min(7))]; let mut f = Fish::new(k); f.lv = 10; ps.push(RaceP { f, x: 0.0, b: 0.0, v: 9.2 + r() as f32 * 2.6 + (self.st.lv as f32 * 0.08).min(2.0), s: r() as f32 * 9.0 }); } self.race = Some(Race { ps, w: 3.0, end: vec![], done: String::new() });
    }
    fn dua_ve(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let d = dt(); let tt = self.t; let Some(mut rc) = self.race.take() else { return }; let truoc = rc.w.ceil(); rc.w -= d; if rc.done.is_empty() && rc.w > -0.1 && rc.w.ceil() != truoc { sfx(if rc.w <= 0.0 { "rare" } else { "tap" }); }
        if rc.w <= 0.0 && rc.done.is_empty() { for (i, p) in rc.ps.iter_mut().enumerate() { if p.x >= 100.0 { continue; } if i == 0 { p.b = (p.b - 6.0 * d).max(0.0); } p.x += (p.v + p.b + if i > 0 { (tt * 2.0 + p.s).sin() * 1.6 } else { 0.0 }) * d; if p.x >= 100.0 { rc.end.push(i); } } }
        let g = &self.g; let lh = (h - 16.0) / 4.0; g.san(x, y, w, h, 0x0f3d4c, 0x08202a); let (x0, x1) = (x + 40.0, x + w - 46.0);
        for i in 0..4 { let ly = y + 8.0 + i as f32 * lh; if i == 0 { g.hop(x + 4.0, ly, w - 8.0, lh, da::VANG, alpha(rgb(0x2a7a7a), 0.75), alpha(rgb(0x14444c), 0.75)); } else if i % 2 == 1 { g.rect(x + 4.0, ly, w - 8.0, lh, Color::new(1.0, 1.0, 1.0, 0.035)); }
            for j in 0..9 { let u = ((j as f32 / 9.0) - tt * 0.10 * (1.0 + i as f32 * 0.2)).rem_euclid(1.0); g.fx_star(x + w * u, ly + lh * (0.25 + 0.5 * (j as f32 * 0.618).fract()), 9.0, Color::new(0.7, 1.0, 1.0, 0.35)); } if i > 0 { for j in 0..16 { let px = x + 10.0 + j as f32 * (w - 20.0) / 15.0; g.circ(px, ly, 3.4, if j % 2 == 0 { rgb(0xff6a55) } else { rgb(0xf4f0e0) }); } } }
        for i in 0..((h - 16.0) / 9.0) as usize { for j in 0..2 { g.rect(x1 + 4.0 + j as f32 * 9.0, y + 8.0 + i as f32 * 9.0, 9.0, 9.0, if (i + j) % 2 == 0 { rgb(0xf6f4ea) } else { rgb(0x14202b) }); } } g.bt("f_duaca", x1 + 24.0, y + 12.0, 34.0, 1.0, 0.0); g.rect(x0 - 2.0, y + 8.0, 2.5, h - 16.0, Color::new(1.0, 1.0, 1.0, 0.45));
        for (i, p) in rc.ps.iter().enumerate() { let px = x0 + p.x.min(100.0) / 100.0 * (x1 - x0); let py = y + 8.0 + (i as f32 + 0.5) * lh; let v = if rc.w <= 0.0 && rc.done.is_empty() { p.b } else { 0.0 }; for j in 0..(v * 1.6) as usize { let z = j as f32; g.fx_beam(vec2(px - 24.0 - z * 5.0, py + (z * 2.4).sin() * 11.0), vec2(px - 60.0 - z * 9.0, py + (z * 2.4).sin() * 11.0), 2.0, Color::new(0.8, 1.0, 1.0, 0.5), 1.0, 0.0); }
            g.fish(&p.f.k, &look(&p.f), px, py - 3.0, (lh * 0.25).min(19.0), 1.0, tt * (3.0 + p.b * 1.4 + if rc.w <= 0.0 { 2.0 } else { 0.0 }), 0.0, 1.0); { let ten = if i == 0 { p.f.n.as_str() } else { sp_name(&p.f.k) }; let tw = g.tw(ten, 11.5).min(110.0); let ty = y + 8.0 + i as f32 * lh + lh - 11.0; g.hop(x + 8.0, ty - 13.0, tw + 14.0, 18.0, da::VIEN, Color::new(0.05, 0.13, 0.15, 0.86), Color::new(0.03, 0.08, 0.10, 0.90)); g.text_vua(ten, x + 15.0, ty, 11.5, 110.0, 0.0, if i == 0 { GOLD } else { INK }); } if let Some(h) = rc.end.iter().position(|&e| e == i) { g.chu_noi(&format!("{}", h + 1), x1 - 6.0, py + 8.0, 25.0, [rgb(0xffd84a), rgb(0xd8e4ea), rgb(0xe0a068), WHITE][h.min(3)]); } }
        if rc.w > 0.0 { let q = rc.w.fract(); g.chu_noi(&format!("{}", rc.w.ceil()), x + w / 2.0, y + h / 2.0 + 20.0, 40.0 + 40.0 * q, alpha(hex("#ffe27a"), 0.4 + 0.6 * q)); } else if rc.w > -0.8 { g.chu_noi("Xuất phát!", x + w / 2.0, y + h / 2.0 + 14.0, 36.0, alpha(hex("#9affb8"), (1.0 + rc.w / 0.8).clamp(0.0, 1.0))); }
        if rc.done.is_empty() && rc.w <= 0.0 && rc.end.contains(&0) {
            let pos = rc.end.iter().position(|&i| i == 0).unwrap(); self.st.st_add("dua", 1.0); if pos == 0 { self.st.st_add("thang", 1.0); sfx("rare"); } let id = rc.ps[0].f.id.clone(); let mut bonus = String::new();
            if let Some(fi) = self.st.find(&id) { let f = &mut self.st.fish[fi]; f.joy = (f.joy + 8.0 - pos as f32 * 3.0).min(100.0); f.hg = (f.hg - 8.0).max(5.0); f.tm += 3.0; }
            match pos { 0 => { let (v, g) = self.st.st_pay2(200.0 + self.st.lv as f64 * 10.0); self.st.add_l(v, g); self.st.ngoc += 1.0; bonus = format!(", thưởng {} {} và 1 ngọc", fmt_num(v), CU[g]); } 1 => { self.st.xu += 100.0; bonus = ", thưởng 100 hạ thạch".into(); } 2 => { self.st.xu += 40.0; bonus = ", thưởng 40 hạ thạch".into(); } _ => {} }
            rc.done = format!("Về thứ {}{}", pos + 1, if bonus.is_empty() { ", lần sau cố hơn nhé".to_string() } else { bonus }); self.st.save();
        }
        self.race = Some(rc);
    }
    // ---------------- chinh phạt ----------------
    pub fn e_tran_chien(&mut self, ui: &mut eg::Ui) {
        let Some(wr) = self.war.as_ref() else { self.open(Panel::Worlds); return }; let (end, cho, i) = (wr.end, wr.t > 0.0, wr.i); let h = (ui.clip_rect().height() - 262.0).clamp(260.0, 430.0); self.leg(ui, LegK::War, h); let wr = self.war.as_ref().unwrap();
        if end == 0 {
            if !wr.log.is_empty() { ui.label(RichText::new(&wr.log).size(13.5)); } let goi = wr.hint; Khung_tin(ui, "f_nhiemvu", &format!("Thám báo: “{}”", goi)); let mut tac = None;
            da::luoi(ui, 3, 3, 98.0, |ui, t, r| { let q = ui.interact(r, ui.id().with(("tac", t)), if cho { eg::Sense::hover() } else { eg::Sense::click() }); reg(&q, TA[t], !cho); if q.clicked() { sfx("tap"); tac = Some(t); } let cat = ui.clip_rect(); let an = q.is_pointer_button_down_on() && !cho; let (a, b) = if cho { (rgb(0x182427), rgb(0x121c1f)) } else if an { (rgb(0x8a6a2a), rgb(0x4a3818)) } else { (rgb(0x6d5524), rgb(0x3b2d14)) }; da::khoi(cat, r, if cho { da::THE } else { da::VANG }, a, b); da::hinh(cat, ["eq04", "rs_mt", "u_so"][t], r.center().x, r.min.y + 29.0, 44.0, if cho { 0.5 } else { 1.0 }, 0.0); da::vua(ui, r.center().x, r.min.y + 63.0, TA[t], 14.5, C_INK, r.width() - 8.0, 0.5); da::vua(ui, r.center().x, r.min.y + 81.0, TAD[t], 11.5, C_GOLD, r.width() - 8.0, 0.5); });
            if let Some(t) = tac { if let Some(mut w) = self.war.take() { self.st.war_tac(&mut w, t); sfx("hit"); self.war = Some(w); } } if da::nut(ui, "Rút quân", K::Toi, eg::vec2(ui.available_width(), 38.0), !cho, None) { if let Some(mut w) = self.war.take() { self.wmsg = self.st.war_end(&mut w, false, true); self.st.save(); self.war = Some(w); } }
        } else {
            let (sw, win) = (wr.sw, end == 1); let full = self.st.wd[i].s >= 5 && self.st.wd[i].c.is_empty(); let nua = win && !sw && !full; ui.label(RichText::new(&self.wmsg).size(14.5).color(if win { C_GOLD } else { C_RED }));
            if full { if wide_i(ui, "f_chinhphat", if self.st.co_xem(muoico::CO0 + i) { "Định đoạt vị diện này" } else { "Nhận lá cờ" }, true, true) { self.dinh_doat(i); } }
            else { match hai_nut(ui, ("Về bản đồ", K::Xanh, true), (if nua { "Đánh ải tiếp" } else { "Đánh lại" }, K::Vang, self.st.army_n() > 0.0)) { Some(0) => self.open(Panel::Worlds), Some(1) => { if let Some(n) = self.st.war_start(i) { self.war = Some(n); self.st.save(); } } _ => {} } }
        }
    }
    fn chien_ve(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let Some(mut wr) = self.war.take() else { return }; let d = dt(); let cu = wr.t;
        if wr.t > 0.0 { wr.t -= d; if wr.t <= 0.0 && wr.end == 0 { match self.st.war_check(&wr) { 1 => { self.wmsg = self.st.war_end(&mut wr, true, false); self.st.save(); sfx("rare"); } 2 => { self.wmsg = self.st.war_end(&mut wr, false, false); self.st.save(); } _ => self.st.war_intent(&mut wr) } } }
        let g = &self.g; let t = self.t; let wd = WD[wr.i]; let c = hex(wd.2); vfx::arena(g, x, y, w, h, t, c, wr.i as f32 * 2.3 + 1.0); let pu = if wr.t > 0.0 { ((1.7 - wr.t) / 1.2).clamp(0.0, 1.0) * std::f32::consts::PI } else { 0.0 }; let push = pu.sin() * w * 0.17; if cu > 1.1 && wr.t <= 1.1 && wr.t > 0.0 { sfx("hit"); }
        for s in 0..2 { let ta = s == 0; let sd = if ta { 1.0 } else { -1.0 }; let fr = if ta { wr.o / wr.om } else { wr.e / wr.em }; let n = (fr * 16.0).ceil() as usize; let gx = if ta { x } else { x + w };
            for j in 0..2 { let px = gx + sd * (24.0 + j as f32 * 74.0 + push * 0.6); g.tranh(if ta { "co_ta" } else { "co_dich" }, px, y + h * (0.70 + 0.16 * j as f32), 0.72, (t * 1.6 + j as f32).sin() * 0.03, if ta { 1.0 } else { -1.0 }, WHITE); }
            for j in 0..n { let (cot, hang) = ((j % 4) as f32, (j / 4) as f32); let px = gx + sd * (30.0 + cot * w * 0.088 + hang * 7.0 + push); let py = y + h * (0.36 + hang * 0.155) + (t * 2.0 + j as f32).sin() * 3.0; let sk = if ta { QD[j % 4].3 } else { wd.3 }; g.ell(px, py + 13.0, 13.0, 3.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.25)); g.fish(sk, &look(&Fish { k: sk.into(), ..Default::default() }), px, py, 11.0, sd, t * 1.6 + j as f32, 0.0, 1.0); } }
        if wr.s == 4 && wr.end == 0 { let (px, py) = (x + w * 0.64 - push * 0.7, y + h * 0.55); g.fx_aura(px, py, 96.0, alpha(hex("#ff5a3a"), 0.6), hex("#ffe89a"), 5, 1.0); g.fish(wd.3, &look(&Fish { k: wd.3.into(), ..Default::default() }), px, py, 36.0, -1.0, t, 0.0, 1.0); g.text_c("Thiên Đạo Ý Chí", px, py - 52.0, 12.5, rgb_(0xffd88a)); }
        if pu > 0.9 && pu < 2.4 { let q = (pu - 0.9) / 1.5; let (px, py) = (x + w / 2.0, y + h * 0.58); g.fx_star(px, py, 200.0 * (q * 3.14).sin(), WHITE); g.fx_ring(px, py, 130.0, 100.0, c, q); for j in 0..9 { let a = j as f32 * 0.7; let l = 26.0 + 70.0 * q; g.fx_star(px + a.cos() * l, py + a.sin() * l * 0.7, 26.0 * (1.0 - q), rgb_(0xffe08a)); } }
        vfx::arena_front(g, x, y, w, h, t, c);
        for (j, (v, k, tx)) in [(wr.o / wr.om, hex("#4fe0a0"), fmt_num(wr.o.round())), (wr.e / wr.em, hex("#ff5a4a"), fmt_num(wr.e.round()))].iter().enumerate() { let bw = w / 2.0 - 26.0; let bx = if j == 0 { x + 10.0 } else { x + w / 2.0 + 16.0 }; g.hop(bx - 3.0, y + 8.0, bw + 6.0, 40.0, da::THE, alpha(rgb(0x1a3038), 0.88), alpha(rgb(0x0a1418), 0.88)); g.text(if j == 0 { "Ta" } else { "Địch" }, bx + 5.0, y + 23.0, 12.0, DIM); let l = g.tw(tx, 13.0); g.text(tx, bx + bw - 5.0 - l, y + 23.5, 13.0, INK); g.thanh(bx + 4.0, y + 30.0, bw - 8.0, 11.0, *v as f32, *k); }
        for f in wr.fx.iter_mut() { f.3 -= d; f.1 -= 24.0 * d; if f.3 > 0.0 { g.chu_noi(&f.2, x + f.0 / 680.0 * w, y + f.1 / 400.0 * h, 22.0, alpha(hex("#ffe27a"), f.3.min(1.0))); } } wr.fx.retain(|f| f.3 > 0.0);
        if wr.end > 0 { let win = wr.end == 1; let k = if win { hex("#ffd84a") } else { hex("#ff6a5a") }; g.rect(x + 1.0, y + 1.0, w - 2.0, h - 2.0, Color::new(0.0, 0.0, 0.02, 0.42)); if win { g.fx_aura(x + w / 2.0, y + h * 0.5, h * 0.44, alpha(k, 0.6), WHITE, 5, 1.0); } g.chu_noi(if win { "ĐẠI THẮNG" } else { "RÚT LUI" }, x + w / 2.0, y + h * 0.5 + 12.0, 38.0, k); }
        g.rline(x, y, w, h, 1.5, alpha(mix(c, WHITE, 0.25), 0.6)); self.war = Some(wr);
    }
    // ---------------- bản đồ lịch luyện ----------------
    pub fn e_hmap(&mut self, ui: &mut eg::Ui, i: usize) {
        let w = ui.available_width(); self.leg(ui, LegK::HMap(i), w * 0.56); let m = &MP[i]; let tt = m_t(i);
        note(ui, &format!("{} · quái cấp {}: {}.", cg_r(i), lv_r(i), m.mobs.join(", "))); da::dong(ui, &[("", "Rơi:".into()), (["xu0", "xu0", "xu0", "xu0", "xu1", "xu2", "xu3"][tt], "linh thạch".into()), (&format!("khoang{}", tt), KN[tt].into()), (&format!("thao{}", tt), HN[tt].into()), (&format!("yd{}", tt), "yêu đan".into())], 12.0, C_DIM);
        let gap = (self.st.ch as usize) > i; let mo = self.st.trum_mo(i); let cd = if gap { self.st.bcd.get(&i.to_string()).copied().unwrap_or(0.0) - now_ms() } else { 0.0 }; let team = self.st.team_a(); let ch = &crate::chuong::CH[i]; let lab = if !mo { "Chưa gặp".to_string() } else if cd > 0.0 { format!("Còn {}", mmss(cd)) } else if team.is_empty() { "Chọn đội".into() } else { "Khiêu chiến".into() }; h2(ui, if crate::chuong::la_tg(i) { "Boss chặn cổng" } else { "Boss khu vực" }); let v = if mo && !team.is_empty() { let th = self.st.trum_thuong(i); let q = self.st.quan(); self.du_doan(&format!("ch{}-{}-{}", i, (th * 100.0) as u32, self.st.co_n()), |d| { let mut b = tran_trum(i, d, th); b.quan = q; b }) } else { -1.0 };
        let l = da::the_hinh(ui, 92.0, 78.0, if cd <= 0.0 { da::VANG } else { da::THE }, Some((rgb(0x4a2626), rgb(0x221214))), &[(&lab, mo && cd <= 0.0, K::Vang)], false, |ui| { ui.label(RichText::new(m.boss).size(15.5).color(C_GOLD)); da::dong(ui, &[(&format!("le_{}", ch.le), String::new()), ("sn0", fmt_num(boss_cp(i))), ("eq03", format!("từ {}", rk_name(tt)))], 12.0, C_INK); if v >= 0.0 { let (dc, dm) = App::doan_chu(v); let (r, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), 20.0), eg::Sense::hover()); da::vien_tai(ui, r.min.x, r.center().y, dc, dm); } note(ui, &if !mo { format!("Gặp trong chương {} của Hành trình", i + 1) } else if team.is_empty() { "Chưa có đội hình. Chọn ở Vượt ải.".to_string() } else { format!("Đội: {}", team.iter().map(|&j| self.st.fish[j].n.clone()).collect::<Vec<_>>().join(", ")) }); });
        let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, rgb(0xcf5a4c), rgb(0xcf5a4c)); self.boss_tai(cat, l.anh.shrink(4.0), ch.sp, if mo { 0.0 } else { 0.8 }); if l.nut.is_some() { if team.is_empty() { self.go(Panel::Pass); } else if !gap { self.ke_truyen(i, 1, false); } else { self.start_boss(i); } return; } if gap { note(ui, "Boss khu vực có thể rơi Niết Bàn Hỏa."); }
        let hs: Vec<usize> = (0..self.st.fish.len()).filter(|&j| self.st.fish[j].tk == "map" && self.st.fish[j].mp as usize == i).collect(); let room = self.st.h_max().saturating_sub(self.st.hunters()); h2(ui, &format!("Đang đánh ở đây ({})", hs.len())); let mut act: Option<(usize, usize)> = None;
        for &j in &hs { let f = self.st.fish[j].clone(); let td = f.ah.unwrap_or(0) > 0; let q = (f.xp / f.need()) as f32; let l = da::the_hinh(ui, 78.0, 62.0, da::THE, None, &[("Gọi về", true, K::Xanh), (if td { "Tự đi: bật" } else { "Tự đi: tắt" }, true, if td { K::Vang } else { K::Toi })], false, |ui| { ui.label(RichText::new(&f.n).size(15.0)); note(ui, &format!("Đã diệt {} quái", fmt_num(f.kq))); let ww = ui.available_width(); da::thanh(ui, ww, 12.0, q, rgb(0x3fa7b8), &format!("{}%", (q * 100.0).floor().min(100.0))); if f.lv > lv_top(i) { ui.label(RichText::new("Vượt cấp, kinh nghiệm giảm").size(11.5).color(C_RED)); } }); self.chan_dung(ui.clip_rect(), l.anh, &f, 1.0); if let Some(a) = l.nut { act = Some((j, a)); } }
        if hs.is_empty() { note(ui, "Chưa có cá nào ở đây."); }
        if let Some((j, a)) = act { if a == 0 { self.st.fish[j].ah = Some(0); self.st.recall(j, ""); self.say(format!("{} đã về hồ", self.st.fish[j].n)); } else { let f = &mut self.st.fish[j]; f.ah = Some(if f.ah.unwrap_or(0) > 0 { 0 } else { 1 }); } self.st.save(); return; }
        h2(ui, &format!("Gửi cá tới (còn {} chỗ)", room)); let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&j| !away(&self.st.fish[j])).collect(); l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap()); let mcp = mob_cp(i); let a0 = m.a;
        if let Some(fi) = self.luoi_ca(ui, &l, |a, j| { let f = &a.st.fish[j]; let rr = f.cp() / mcp; let y = if f.cg < a0 { format!("Cần {}", cg_name(a0)) } else if f.full9() { "Chờ độ kiếp".into() } else if rr < 0.5 { "Quá yếu".into() } else if f.bq > 0 { "Đang bế quan".into() } else { String::new() }; let ok = y.is_empty() && room > 0; (if y.is_empty() { format!("Đánh {}", if rr > 2.0 { "rất nhanh" } else if rr > 1.2 { "nhanh" } else if rr > 0.8 { "vừa" } else { "chậm" }) } else { y }, ok, false) }) { self.st.send(fi, i); self.say(format!("{} dịch chuyển tới {}", self.st.fish[fi].n, m.n)); self.st.save(); return; }
        note(ui, "Cá mạnh hơn quái đánh nhanh hơn. Gửi đi là bật Tự đi: sau khi độ kiếp cá tự quay lại map hợp nhất.");
        if !self.st.hlog.is_empty() { h2(ui, "Chiến lợi phẩm gần đây"); for s in self.st.hlog.iter().take(10) { note(ui, s); } }
    }
    /// gọi phần vẽ của một cảnh; h là chiều cao đã chừa
    pub fn canh_ve(&mut self, k: LegK, x: f32, y: f32, w: f32, h: f32) -> f32 {
        match k { LegK::Bc(i) => self.bc_ve(i, x, y, w, h), LegK::Bd => self.bd_ve(x, y, w, h), LegK::Bl(e) => self.bl_ve(e, x, y, w, h), LegK::Bx(v) => self.bx_ve(v, x, y, w, h), LegK::Chuong(i) => self.chuong_ve(i, x, y, w, h), LegK::Lan => self.lan_ve(x, y, w, h), LegK::Tg => self.tg_ve(x, y, w, h), LegK::Ky(i) => self.ky_ve(i, x, y, w, h), LegK::Rock => return self.mine_rock(x, y, w), LegK::Lo => self.lo_ve(x, y, w, h), LegK::Wheel => self.quay_ve(x, y, w, h), LegK::Cau(i) => self.cau_ve(i, x, y, w, h), LegK::Bong => self.bong_ve(x, y, w, h), LegK::Dua => self.dua_ve(x, y, w, h), LegK::War => self.chien_ve(x, y, w, h), LegK::HMap(i) => { self.hscene(i, x, y, w); } LegK::Tran => self.tran_ve(x, y, w, h) } h
    }
}
/// biểu tượng tám ô vòng quay
pub const BT_WH: [&str; 8] = ["xu0", "ngoc", "med1", "bf_xu", "eq03", "noan", "ngoc", "noan"];
#[allow(non_snake_case)]
fn Khung_tin(ui: &mut eg::Ui, b: &str, t: &str) { dong_the(ui, b, WHITE, "", false, |ui| { ui.label(RichText::new(t).size(13.5)); }); }
