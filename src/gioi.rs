// Bản đồ thế giới: mỗi giới (quyển) một tấm bản đồ, một loại linh thạch, các vùng xếp theo đường đi của chương; vùng chưa tới thì mây che.
// Mỗi vùng có ba việc thám cảnh (ba sao); đủ sao trong giới thì mở rương. Bước sang giới mới có cảnh chào và đổi nền bể.
use super::*;
use crate::chuong::{quyen, CH, QUYEN, SO};
use crate::da::{self, rgb, K};
use crate::economy::CU;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;

/// tâm từng đảo trên bản đồ, phần của bề rộng và bề cao (tools/tranh_ai/bando.py dùng đúng bảng này để ghép tranh)
pub const CHO: [(f32, f32); SO] = [
    (0.25, 0.915), (0.72, 0.865), (0.28, 0.755), (0.74, 0.690), (0.26, 0.590), (0.73, 0.520), (0.27, 0.425), (0.74, 0.350), (0.28, 0.255), (0.68, 0.150),
    (0.27, 0.905), (0.72, 0.835), (0.27, 0.710), (0.73, 0.620), (0.27, 0.510), (0.73, 0.405), (0.28, 0.300), (0.64, 0.160),
    (0.31, 0.880), (0.69, 0.710), (0.31, 0.535), (0.69, 0.360), (0.42, 0.165),
    (0.40, 0.740), (0.55, 0.310),
];
/// bề cao bản đồ khi bề rộng là 1
pub const CAO: f32 = 16.0 / 9.0;
/// nền bể hợp với từng giới, tặng khi bước vào
const NEN: [&str; 4] = ["", "hoang", "tien", "dem"];
fn so_vung(g: usize) -> usize { QUYEN[g].2 - QUYEN[g].1 + 1 }

impl State {
    /// giới đang ở, theo cốt truyện
    pub fn gioi(&self) -> usize { quyen(self.chi()) }
    /// ba việc thám cảnh của vùng i: câu, biểu tượng, đã được, cần
    pub fn tc_ds(&self, i: usize) -> [(String, &'static str, f64, f64); 3] {
        let k = (60 + 20 * i) as f64; let b = self.tcb.get(&(i as u32)).copied().unwrap_or(0).max(((self.ch as usize) > i) as u32) as f64;
        [(format!("Diệt {} quái ở vùng này", fmt_num(k)), "f_lichluyen", self.tck.get(&(i as u32)).copied().unwrap_or(0.0).min(k), k), ("Qua bí cảnh, được một sao".into(), "f_bicanh", self.dv_sao(i).min(1) as f64, 1.0), (format!("Hạ {} 3 lần", MP[i].boss), "f_thegioi", b.min(3.0), 3.0)]
    }
    pub fn tc_sao(&self, i: usize) -> u32 { if i > self.chi() { return 0; } self.tc_ds(i).iter().filter(|q| q.2 >= q.3).count() as u32 }
    fn tc_da(&self, i: usize, j: usize) -> bool { self.tcn.get(&(i as u32)).copied().unwrap_or(0) & 1 << j != 0 }
    pub fn tc_co(&self, i: usize) -> bool { i <= self.chi() && self.tc_ds(i).iter().enumerate().any(|(j, q)| q.2 >= q.3 && !self.tc_da(i, j)) }
    /// quà một sao của vùng i: linh thạch, loại, ngọc
    pub fn tc_qua(i: usize) -> (f64, usize, f64) { let (x, g, _) = crate::chuong::nv_thuong(i, 0); (x, g, 3.0) }
    pub fn tc_nhan(&mut self, i: usize) -> u32 { if i > self.chi() { return 0; } let ds = self.tc_ds(i); let mut n = 0; for (j, q) in ds.iter().enumerate() { if q.2 >= q.3 && !self.tc_da(i, j) { *self.tcn.entry(i as u32).or_insert(0) |= 1 << j; let (x, g, ng) = State::tc_qua(i); self.add_l(x, g); self.ngoc += ng; n += 1; } } n }
    /// vùng đủ ba sao thì lịch luyện ở đó được thêm
    pub fn tc_x(&self, i: usize) -> f64 { if self.tc_sao(i) >= 3 { 1.2 } else { 1.0 } }
    pub fn g_sao(&self, g: usize) -> u32 { (QUYEN[g].1..=QUYEN[g].2).map(|i| self.tc_sao(i)).sum() }
    /// rương của giới: ba mốc sao
    pub fn g_moc(g: usize) -> [u32; 3] { let n = so_vung(g) as u32; [n, 2 * n, 3 * n] }
    fn g_da(&self, g: usize, j: usize) -> bool { self.tcg.get(&(g as u32)).copied().unwrap_or(0) & 1 << j != 0 }
    fn g_co(&self, g: usize, j: usize) -> bool { !self.g_da(g, j) && self.g_sao(g) >= State::g_moc(g)[j] }
    /// quà trong rương j của giới g: ngọc, Niết Bàn Hỏa, phẩm linh noãn (nếu có)
    pub fn g_qua(g: usize, j: usize) -> (f64, u32, Option<usize>) { ([30.0, 60.0, 120.0][j], [1, 1, 2][j], [None, Some(2 + g), Some(3 + g)][j]) }
    pub fn g_nhan(&mut self, g: usize, j: usize) -> Option<String> {
        if !self.g_co(g, j) { return None; } *self.tcg.entry(g as u32).or_insert(0) |= 1 << j; let (n, h, p) = State::g_qua(g, j); self.ngoc += n; self.nbh += h; let mut s = format!("{} ngọc, {} Niết Bàn Hỏa", n, h);
        if let Some(p) = p { let l = self.ga_loai(); let k = if !self.gn.is_empty() { self.gn.clone() } else { l.first().cloned().unwrap_or("koi".into()) }; self.kn_them(&k, p, 1); s += &format!(", 1 linh noãn {} {}", sp_name(&k), rk_name(p)); } Some(s)
    }
    /// số việc nhận được ngay trên bản đồ
    pub fn g_viec(&self) -> usize { (0..=self.gioi()).map(|g| (0..3).filter(|&j| self.g_co(g, j)).count()).sum::<usize>() + (0..=self.chi()).filter(|&i| self.tc_co(i)).count() }
    /// bước vào giới g: tặng linh thạch của giới, ngọc, nền bể
    pub fn g_vao(&mut self, g: usize) { self.gx = g as u8; if g == 0 { return; } self.add_l(500.0, g); self.ngoc += 50.0; let k = NEN[g]; self.bgs.insert(k.into(), 1); self.bg = k.into(); }
}

impl Gfx {
    /// vẽ bản đồ giới g vào ô x, y, bề rộng w. st: 0 đã qua, 1 đang tới, 2 bị mây che
    pub fn ban_do_gioi(&self, g: usize, x: f32, y: f32, w: f32, t: f32, chi: usize, chon: Option<usize>, viec: &[bool]) {
        let h = w * CAO; self.phong(phong::GIOI + g, x, y, w, h, y + h * 0.9, t, WHITE); let (a, z) = (QUYEN[g].1, QUYEN[g].2); let p = |i: usize| vec2(x + CHO[i].0 * w, y + CHO[i].1 * h);
        // đốm sáng chạy dọc đường tới vùng đang đi
        for i in a..z { if i >= chi { break; } let (u, v) = (p(i), p(i + 1)); let c = vec2(v.x, u.y).lerp(u.lerp(v, 0.5), 0.45); for j in 0..3 { let q = (t * 0.28 + j as f32 / 3.0 + i as f32 * 0.17).fract(); let m = u.lerp(c, q).lerp(c.lerp(v, q), q); self.fx_star(m.x, m.y, 13.0, Color::new(1.0, 0.92, 0.55, 0.9 * (q * 3.1416).sin())); } }
        for i in a..=z {
            let q = p(i); let khoa = i > chi; let nay = i == chi; let k = if nay { 25.0 } else { 20.0 }; let nhan;
            if khoa { // mây che, ổ khóa
                let co = [0.80, 0.86, 1.05, 1.5][g]; for (j, (dx, dy, s, al)) in [(-0.13f32, 0.010f32, 1.15f32, 0.92f32), (0.12, 0.016, 1.10, 0.92), (0.0, -0.022, 1.25, 0.96), (0.02, 0.030, 1.20, 0.90)].iter().enumerate() { let l = (t * 0.35 + i as f32 * 1.7 + j as f32 * 2.1).sin() * 4.0; self.fx_suong(q.x + dx * w * co + l, q.y + dy * h * co, 74.0 * s * co, 32.0 * s * co, Color::new(0.93, 0.96, 1.0, 0.85 * al)); self.nui_giua(if j % 2 == 0 { "m_may1" } else { "m_may2" }, q.x + dx * w * co + l, q.y + dy * h * co, 0.92 * s * co, Color::new(1.0, 1.0, 1.0, *al)); }
                self.bt("u_khoa", q.x, q.y - 6.0, 27.0, 1.0, 0.0); nhan = format!("Chương {}", i + 1);
            } else {
                if nay { self.fx_star(q.x, q.y, 96.0 + 8.0 * (t * 2.6).sin(), Color::new(1.0, 0.86, 0.42, 0.75)); self.fx_circle(q.x, q.y, 36.0, 1.0, Color::new(1.0, 0.88, 0.5, 0.8)); }
                self.hop(q.x - k, q.y - k, 2.0 * k, 2.0 * k, da::VIEN, if chon == Some(i) { rgb(0xfff2c0) } else { rgb(0xe0b25a) }, rgb(0x7a5420)); self.hop(q.x - k + 2.5, q.y - k + 2.5, 2.0 * k - 5.0, 2.0 * k - 5.0, da::VIEN, rgb(0x2c4a55), rgb(0x0c1c22)); let r = k * 0.80; self.quai_o(CH[i].sp, q.x - r, q.y - r, 2.0 * r, 2.0 * r, t, 0.0, WHITE); nhan = MP[i].n.to_string();
                if i < chi { self.bt("u_ok", q.x + k - 3.0, q.y - k + 5.0, 17.0, 1.0, 0.0); } if viec.get(i).copied().unwrap_or(false) { self.bt("u_qua", q.x - k + 1.0, q.y - k + 3.0 + (t * 3.4).sin() * 2.0, 21.0, 1.0, 0.0); }
            }
            let tw = self.tw(&nhan, 11.5) + 15.0; let bx = q.x.clamp(x + 3.0 + tw / 2.0, x + w - 3.0 - tw / 2.0); let by = q.y + if khoa { 9.0 } else { k - 3.0 }; if khoa { self.text_c(&nhan, bx, by + 13.0, 11.5, rgb(0x2c3b55)); } else { self.hop(bx - tw / 2.0, by, tw, 19.0, da::VANG, if nay { rgb(0x8a4a1c) } else { rgb(0x5a2418) }, rgb(0x2c100c)); self.text_c(&nhan, bx, by + 13.8, 11.5, rgb(0xffe6ae)); }
        }
    }
}

impl App {
    /// phần ghim: bốn giới
    pub fn gioi_ghim(&mut self, ui: &mut eg::Ui) {
        let toi = self.st.gioi(); let ten: Vec<(&str, &str)> = (0..4).map(|g| (["Cửu Giới", "Thập Tam", "Tam Tiên", "Vô Thượng"][g], if g <= toi { ["xu0", "xu1", "xu2", "xu3"][g] } else { "u_khoa" })).collect(); let g = self.gg.min(3); let bao = (0..=toi).filter(|&g| (QUYEN[g].1..=QUYEN[g].2).any(|i| self.st.tc_co(i)) || (0..3).any(|j| self.st.g_co(g, j))).fold(0, |a, g| a | 1 << g);
        if let Some(i) = da::the_hai_dong(ui, &ten, g, bao) { if i > toi { self.say(format!("{} mở sau khi hạ {}.", QUYEN[i].0, MP[QUYEN[i].1 - 1].boss)); } else if i != g { self.gg = i; self.gv = None; } }
        let w = ui.available_width() - 6.0;
        // sao thám cảnh và ba rương của giới
        let moc = State::g_moc(g); let co = self.st.g_sao(g); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 44.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::hinh(cat, "u_sao", r.min.x + 13.0, r.center().y, 24.0, 1.0, 0.0); da::vua(ui, r.min.x + 28.0, r.center().y, &format!("{}/{}", co, moc[2]), 13.5, C_GOLD, 60.0, 0.0);
        let (x0, x1) = (r.min.x + 78.0, r.max.x - 20.0); let th = eg::Rect::from_min_max(eg::pos2(x0, r.center().y - 5.0), eg::pos2(x1, r.center().y + 5.0)); da::khoi(cat, th, da::RANH, rgb(0x0a1518), rgb(0x14262b)); let f = (x1 - x0) * co as f32 / moc[2] as f32; if f > 8.0 { da::khoi(cat, eg::Rect::from_min_size(th.min + eg::vec2(1.0, 1.0), eg::vec2(f - 2.0, 8.0)), da::DAY, rgb(0xf3cb6b), rgb(0xb27a28)); }
        for j in 0..3 { let x = x0 + (x1 - x0) * (j + 1) as f32 / 3.0; let q = eg::Rect::from_center_size(eg::pos2(x, r.center().y), eg::vec2(42.0, 42.0)); let p = ui.interact(q, ui.id().with(("ruong", g, j)), eg::Sense::click()); reg(&p, &format!("Rương {}", moc[j]), true); let (da_, duoc) = (self.st.g_da(g, j), self.st.g_co(g, j)); da::de(cat, if da_ { "u_ok" } else { "f_kho" }, x, r.center().y - 3.0 - if duoc { (self.t * 5.0).sin().abs() * 4.0 } else { 0.0 }, if da_ { 24.0 } else { 34.0 }); da::de_chu(cat, &moc[j].to_string(), x, r.max.y - 5.0, 10.5, WHITE, 0.5, Some(if duoc { rgb(0xcf5a4c) } else { rgb(0x2a4a52) }));
            if p.clicked() { if let Some(s) = self.st.g_nhan(g, j) { sfx("rare"); self.say(format!("Mở rương: {}.", s)); self.st.save(); } else { sfx("tap"); let (n, h, p) = State::g_qua(g, j); self.say(if da_ { "Rương này đã mở.".to_string() } else { format!("Đủ {} sao thì mở được: {} ngọc, {} Niết Bàn Hỏa{}.", moc[j], n, h, p.map_or(String::new(), |p| format!(", linh noãn {}", rk_name(p)))) }); } } }
    }
    pub fn e_gioi(&mut self, ui: &mut eg::Ui) {
        let g = self.gg.min(3); let chi = self.st.chi(); let chi_v = if self.st.het_truyen() { SO } else { chi }; let w = ui.available_width();
        // bản đồ
        let h = w * CAO; let (r, nen) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::click()); let clip = ui.clip_rect().intersect(r); let (a, z) = (QUYEN[g].1, QUYEN[g].2); let mut chon = None;
        // thẻ vùng nằm ở nửa không che vùng đang chọn
        let the = self.gv.filter(|i| (a..=z).contains(i)).map(|i| { let hh = 262.0; let hien = clip; if CHO[i].1 * h + r.min.y > hien.center().y { eg::Rect::from_min_size(eg::pos2(r.min.x + 5.0, hien.min.y + 5.0), eg::vec2(w - 10.0, hh)) } else { eg::Rect::from_min_size(eg::pos2(r.min.x + 5.0, hien.max.y - hh - 5.0), eg::vec2(w - 10.0, hh)) } });
        for i in a..=z { let c = eg::pos2(r.min.x + CHO[i].0 * w, r.min.y + CHO[i].1 * h); if the.map_or(false, |t| t.contains(c)) { continue; } let q = eg::Rect::from_center_size(c, eg::vec2(118.0, 62.0)); let p = ui.interact(q, eg::Id::new(("vung", i)), eg::Sense::click()); if clip.contains(c) { reg(&p, MP[i].n, true); } if p.clicked() { chon = Some(i); } }
        let viec: Vec<bool> = (0..SO).map(|i| self.st.tc_co(i)).collect(); let dang = self.gv;
        let mut mieng = vec![clip]; if let Some(t) = the { mieng = vec![eg::Rect::from_min_max(clip.min, eg::pos2(clip.max.x, t.min.y)), eg::Rect::from_min_max(eg::pos2(clip.min.x, t.max.y), clip.max)]; }
        for c in mieng { if c.is_positive() && c.height() > 1.0 { let viec = viec.clone(); self.ov.push((c, Box::new(move |gx: &Gfx, t: f32| { gx.ban_do_gioi(g, r.min.x, r.min.y, w, t, chi_v, dang, &viec); gx.khung(r.min.x, r.min.y, w, h); }))); } }
        if let (Some(t), Some(i)) = (the, self.gv) { if self.the_vung(ui, t, i) { return; } }
        if let Some(i) = chon { sfx("tap"); self.gv = if self.gv == Some(i) { None } else { Some(i) }; } else if nen.clicked() && !the.map_or(false, |t| nen.interact_pointer_pos().map_or(false, |p| t.contains(p))) { self.gv = None; }
    }
    /// thẻ của vùng i: quái, boss, đồ rơi, ba việc thám cảnh, ba nút. Trả về true nếu đã chuyển trang
    fn the_vung(&mut self, ui: &mut eg::Ui, o: eg::Rect, i: usize) -> bool {
        let cat = ui.clip_rect(); let m = &MP[i]; let chi = self.st.chi(); let toi = i <= chi; let gap = (self.st.ch as usize) > i; let tt = m_t(i); da::khoi(cat, o, da::VANG, rgb(0x1f454e), rgb(0x0b1a1f));
        let _ = ui.interact(o, eg::Id::new("the_vung"), eg::Sense::click()); let b = eg::Rect::from_min_size(o.min + eg::vec2(10.0, 10.0), eg::vec2(66.0, 66.0)); da::khoi(cat, b, da::O_DO, rgb(0xcf8a4c), rgb(0xcf5a4c)); self.boss_tai(cat, b.shrink(3.0), CH[i].sp, if toi { 0.0 } else { 0.9 });
        let x = b.max.x + 10.0; let ww = o.max.x - x - 34.0; da::vua(ui, x, o.min.y + 21.0, m.n, 17.0, C_GOLD, ww, 0.0); da::vua(ui, x, o.min.y + 40.0, &format!("Chương {} · quái cấp {}", i + 1, lv_r(i)), 12.5, C_DIM, ww + 24.0, 0.0); da::vua(ui, x, o.min.y + 56.0, &m.mobs.join(", "), 12.5, C_INK, ww + 24.0, 0.0); da::vua(ui, x, o.min.y + 72.0, &format!("Boss: {}", m.boss), 12.5, C_INK, ww + 24.0, 0.0);
        if da::nut_tai(ui, ui.id().with("dongvung"), eg::Rect::from_min_size(eg::pos2(o.max.x - 38.0, o.min.y + 7.0), eg::vec2(31.0, 28.0)), "", K::Toi, true, Some("u_dong")) { sfx("tap"); self.gv = None; return true; }
        // đồ rơi
        let y = o.min.y + 94.0; let x0 = o.min.x + 12.0; let dw = da::vua(ui, x0, y, "Rơi ra", 12.5, C_DIM, 60.0, 0.0); for (j, k) in [format!("yd{}", tt), format!("hon{}", tt), format!("khoang{}", tt), format!("thao{}", tt), xu_bt(GT[tt]).to_string(), format!("eq0{}", tt)].iter().enumerate() { da::hinh(cat, k, x0 + dw + 20.0 + j as f32 * 31.0, y, 27.0, 1.0, 0.0); }
        let day = eg::Rect::from_min_max(eg::pos2(o.min.x + 9.0, o.max.y - 49.0), eg::pos2(o.max.x - 9.0, o.max.y - 9.0)); let bw = (day.width() - 12.0) / 3.0; let nut = |j: usize| eg::Rect::from_min_size(eg::pos2(day.min.x + j as f32 * (bw + 6.0), day.min.y), eg::vec2(bw, 40.0));
        if toi { // ba việc thám cảnh
            let ds = self.st.tc_ds(i); let nh = self.st.tc_co(i); for (j, (s, bi, v, n)) in ds.iter().enumerate() { let y = o.min.y + 121.0 + j as f32 * 25.0; let xong = v >= n; da::hinh(cat, if xong { "u_sao" } else { bi }, x0 + 10.0, y, 21.0, if xong { 1.0 } else { 0.75 }, if xong { 0.0 } else { 0.6 }); da::vua(ui, x0 + 25.0, y, s, 13.0, if xong { C_DIM } else { C_INK }, o.width() - 128.0, 0.0); da::vua(ui, o.max.x - if nh { 92.0 } else { 14.0 }, y, &format!("{}/{}", fmt_num(v.floor()), fmt_num(*n)), 13.0, if xong { C_GREEN } else { C_GOLD }, 80.0, 1.0); }
            if nh { let r = eg::Rect::from_min_size(eg::pos2(o.max.x - 84.0, o.min.y + 126.0), eg::vec2(74.0, 40.0)); if da::nut_tai(ui, ui.id().with("nhansao"), r, "Nhận", K::Vang, true, None) { let n = self.st.tc_nhan(i); sfx("rare"); let (x, g, ng) = State::tc_qua(i); self.say(format!("{} sao: {} {}, {} ngọc.", n, fmt_num(x * n as f64), CU[g], ng * n as f64)); self.st.save(); } }
            da::vua(ui, x0, o.min.y + 196.0, if self.st.tc_sao(i) >= 3 { "Đủ ba sao: lịch luyện ở đây được thêm 20%" } else { "Đủ ba sao thì lịch luyện ở đây được thêm 20%" }, 11.8, C_DIM, o.width() - 24.0, 0.0);
        } else { da::vua(ui, x0, o.min.y + 128.0, &format!("Hạ {} thì mây tan", MP[i - 1].boss), 14.0, C_GOLD, o.width() - 24.0, 0.0); da::vua(ui, x0, o.min.y + 150.0, "Đủ cảnh giới thì vẫn gửi cá tới lịch luyện trước được.", 12.5, C_DIM, o.width() - 24.0, 0.0); }
        // ba nút
        let ll = self.st.khoa("Lịch luyện").is_none() && self.st.max_cg() >= m.a; let bc = toi && self.st.khoa("Bí cảnh").is_none() && !(i == chi && self.st.chx == 0 && !gap); let cd = if gap { self.st.bcd.get(&i.to_string()).copied().unwrap_or(0.0) - now_ms() } else { 0.0 };
        let n0 = if ll { "Lịch luyện".to_string() } else { format!("Cần {}", cg_name(m.a)) }; if da::nut_tai(ui, ui.id().with("vll"), nut(0), &n0, K::Xanh, ll, None) { sfx("tap"); self.go(Panel::HMap(i)); self.hsc = None; return true; }
        let di = self.st.bi.is_some(); if da::nut_tai(ui, ui.id().with("vbc"), nut(1), if di { "Bí cảnh dở" } else { "Bí cảnh" }, K::Xanh, bc || di && toi, None) { sfx("tap"); if !di { self.bdu.i = Some(i); self.bdu.d = None; } self.go(if di { Panel::Bd } else { Panel::Bc }); return true; }
        let n2 = if !toi { "Chưa tới".to_string() } else if !gap { "Tới chương".into() } else if cd > 0.0 { format!("Còn {}", mmss(cd)) } else { "Đánh boss".into() }; if da::nut_tai(ui, ui.id().with("vbo"), nut(2), &n2, K::Vang, toi && cd <= 0.0, None) { sfx("tap"); if !gap { self.go(Panel::Ht); } else if self.st.team_a().is_empty() { self.go(Panel::Doi); } else { self.start_boss(i); } return true; }
        false
    }
    /// mở bản đồ ở giới đang đi
    pub fn mo_gioi(&mut self) { self.gg = self.st.gioi(); self.gv = None; let y = CHO[self.st.chi()].1; self.sv.insert("Gioi".into(), if y > 0.45 { 9999.0 } else { 0.0 }); self.open(Panel::Gioi); }

    // ---------- cảnh bước sang giới mới ----------
    /// tới giới mới mà chưa chào thì mở cảnh
    pub fn gioi_chao(&mut self) { let g = self.st.gioi(); if g > self.st.gx as usize && self.panel == Panel::None && self.man.is_none() && self.kp.is_none() && self.no.is_none() && self.mon.is_none() && self.ask.is_none() && self.sap.is_none() && self.unl.is_empty() && self.st.tut.map_or(true, |t| t >= crate::muc::SO_BUOC) { self.man = Some(dinh::Man { k: dinh::Canh::Gi(g), t: 0.0, ra: 0.0 }); sfx("rare"); } }
    pub fn gi_ve(&self, gi: usize, t: f32, ra: f32) {
        let g = &self.g; let (w, h) = (g.lw, g.lh); let e = |a: f32, d: f32| { let q = ((t - a) / d).clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) }; let bw = (h / CAO).max(w) * (1.22 - 0.20 * e(0.0, 2.6)); let bh = bw * CAO; let (x, y) = ((w - bw) / 2.0, (h - bh) * (0.95 - 0.45 * e(0.2, 2.6)));
        g.phong(phong::GIOI + gi, x, y, bw, bh, y + bh * 0.9, self.t, WHITE);
        // mây rẽ sang hai bên
        for j in 0..14 { let z = j as f32; let s = if j % 2 == 0 { -1.0 } else { 1.0 }; let q = e(0.35 + 0.03 * z, 1.7); let px = w / 2.0 + s * (30.0 + (z * 37.0) % 120.0 + q * w * 0.95); let py = h * (0.05 + z * 0.07); g.fx_suong(px, py, 230.0, 90.0, Color::new(0.94, 0.97, 1.0, 0.95 * (1.0 - q * 0.7))); g.nui_giua(if j % 3 == 0 { "m_may2" } else { "m_may1" }, px, py, 3.2, Color::new(1.0, 1.0, 1.0, 1.0 - q * 0.8)); }
        let a = e(1.3, 0.6); g.mo_dan(0.0, h * 0.40, Color::new(0.02, 0.05, 0.08, 0.78 * a), Color::new(0.02, 0.05, 0.08, 0.0)); g.mo_dan(h * 0.52, h, Color::new(0.02, 0.05, 0.08, 0.0), Color::new(0.02, 0.05, 0.08, 0.92 * a)); let cx = w / 2.0;
        if a > 0.0 { g.text_c("Bước sang giới mới", cx, h * 0.12, 16.0, alpha(INK, a)); g.fx_star(cx, h * 0.12 + 34.0, 260.0 * a, Color::new(1.0, 0.85, 0.5, 0.45 * a)); let ten = QUYEN[gi].0; self.otxt(&ten.to_uppercase(), cx, h * 0.12 + 48.0, 40.0, w - 30.0, Color::new(1.0, 0.86, 0.45, a)); }
        let y0 = h - 330.0; for (j, (b, s)) in [("t_map", format!("Bản đồ mới: {} vùng, {} boss", so_vung(gi), so_vung(gi))), (xu_bt(gi), format!("Dùng {}, tặng 500 viên", CU[gi])), ("ngoc", "Tặng 50 ngọc".to_string()), ("f_nen", format!("Nền bể mới: {}", BG.iter().find(|q| q.0 == NEN[gi]).map_or("", |q| q.1)))].iter().enumerate() { let a = e(1.9 + 0.15 * j as f32, 0.35); if a <= 0.0 { continue; } let y = y0 + j as f32 * 47.0; let dx = (1.0 - a) * 40.0; g.hop(30.0 + dx, y, w - 60.0, 41.0, da::THE, alpha(rgb(0x24454d), 0.94 * a), alpha(rgb(0x10262b), 0.94 * a)); g.bt(b, 56.0 + dx, y + 20.5, 34.0, a, 0.0); g.text_vua(s, 82.0 + dx, y + 20.5, 15.0, w - 124.0, 0.0, alpha(INK, a)); }
        let a = e(2.6, 0.4); if a > 0.0 { g.text_c("Linh thạch cũ vẫn giữ, đổi qua lại ở Tiền trang", cx, y0 + 206.0, 13.0, alpha(DIM, a)); let o = self.gi_nut(); g.nut_ve(o.x, o.y, o.w, o.h, "Mở bản đồ", K::Vang, false); note_btn(o.x, o.y, o.w, o.h, "Mở bản đồ", false); }
        if t < 0.5 { g.rect(0.0, 0.0, w, h, Color::new(0.95, 0.98, 1.0, 1.0 - t * 2.0)); } if ra > 0.0 { g.rect(0.0, 0.0, w, h, Color::new(0.02, 0.08, 0.10, (ra / 0.38).min(1.0))); }
    }
    fn gi_nut(&self) -> Rect { Rect::new(40.0, self.g.lh - 104.0, self.g.lw - 80.0, 52.0) }
    pub fn gi_cham(&mut self, p: Vec2) { let o = self.gi_nut(); let Some(m) = self.man.as_mut() else { return }; if m.t < 2.6 { m.t = 3.0; return; } if m.ra == 0.0 && o.contains(p) { m.ra = 0.01; sfx("tap"); } }
    pub fn gi_xong(&mut self, g: usize) { self.st.g_vao(g); nhatky::tin(format!("Vào giới {}", g + 1)); self.st.save(); self.mo_gioi(); }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn dao_nam_trong_ban_do() { for (g, q) in QUYEN.iter().enumerate() { for i in q.1..=q.2 { let (x, y) = CHO[i]; assert!((0.2..0.8).contains(&x) && (0.1..0.95).contains(&y)); if i > q.1 { assert!(CHO[i - 1].1 > y, "giới {} vùng {}", g, i); } for j in q.1..i { let d = ((CHO[j].0 - x) * 366.0).hypot((CHO[j].1 - y) * 650.0); assert!(d > 60.0, "{} {} {}", i, j, d); } } } }
    #[test]
    fn tham_canh() {
        let mut s = State::default(); s.ch = 2; assert_eq!(s.tc_sao(0), 0); assert_eq!(s.tc_sao(5), 0); s.tck.insert(0, 1e4); s.tcb.insert(0, 3); s.dvt = vec![1]; assert_eq!(s.tc_sao(0), 3); assert!(s.tc_co(0) && s.tc_x(0) > 1.0); let ng = s.ngoc; assert_eq!(s.tc_nhan(0), 3); assert_eq!(s.ngoc, ng + 9.0); assert_eq!(s.tc_nhan(0), 0);
        s.ch = 10; for i in 0..10 { s.tck.insert(i, 1e4); s.tcb.insert(i, 3); } s.dvt = vec![1; 10]; assert_eq!(s.g_sao(0), 30); for j in 0..3 { assert!(s.g_nhan(0, j).is_some() && s.g_nhan(0, j).is_none()); } assert!(!s.kn.is_empty());
        assert_eq!(s.gioi(), 1); s.g_vao(1); assert_eq!((s.gx, s.bg.as_str()), (1, "hoang")); let v = serde_json::to_string(&s).unwrap(); let z: State = serde_json::from_str(&v).unwrap(); assert_eq!((z.g_sao(0), z.gx), (30, 1));
    }
}
