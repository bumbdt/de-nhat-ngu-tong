// Tiên tổ: con cá đã phi thăng không mất đi. Ở Tiên giới nó phù hộ cả tông (tiên duyên), mỗi ngày gửi linh thạch về nuôi Hộ Tông Đại Trận, mỗi ngày giáng lâm đánh giúp một trận boss.
use super::*;
use crate::da::{self, rgb, K};
use crate::final_::{Pt, PTC};
use crate::hinh::Dat;
use crate::ui_eg::*;
use crate::vfx::Vk;
use egui_macroquad::egui as eg;
use eg::RichText;

/// quà mỗi ngày của một tiên tổ: đủ đá cho trận cháy bấy nhiêu giờ, thêm theo phẩm; dồn được nhiều nhất mấy ngày
const QUA: (f64, f64) = (3.0, 0.5); pub const DON: f64 = 3.0; const NGAY: f64 = 864e5;
/// giáng lâm: phần máu boss bị đánh mất (gốc, thêm mỗi tiên duyên, nhiều nhất), phần máu hồi cho đội, công cộng thêm và mấy giây
const DANH: (f64, f64, f64) = (0.04, 0.0025, 0.12); const HOI: f64 = 0.20; const CONG: (f64, f64) = (0.25, 8.0);
/// ba nhát đánh rơi vào lúc nào, lúc ban phúc, cả cảnh dài bao lâu
const NHAT: [f64; 3] = [1.30, 1.52, 1.78]; const PHUC: f64 = 2.05; pub const DAI: f64 = 2.9;

/// một tiên tổ đang chờ gọi trong trận: thứ mấy trên bảng, hình dáng, phần máu boss đánh mất, đã gọi bao lâu (âm là chưa)
#[derive(Clone)]
pub struct Tto { pub i: usize, pub f: Box<Fish>, pub phan: f64, pub t: f64 }

impl Pt {
    /// dựng lại con cá để vẽ
    pub fn ca(&self) -> Fish { Fish { id: self.id.clone(), k: self.k.clone(), g: self.g.clone(), n: self.n.clone(), cg: self.cg, lv: self.lv, hh: self.hh.clone(), gt: self.gt, ao: self.ao.clone(), aos: self.aos, le: self.le.clone(), ..Default::default() } }
    /// phẩm linh thạch gửi về: theo giới của cảnh giới lúc phi thăng
    pub fn da(&self) -> usize { if self.cg >= 43 { 3 } else if self.cg >= 34 { 2 } else { 1 } }
    pub fn gio(&self) -> f64 { QUA.0 + QUA.1 * self.r as f64 }
    pub fn phan(&self) -> f64 { (DANH.0 + DANH.1 * self.td as f64).min(DANH.2) }
}
impl State {
    /// quà dồn được mấy ngày
    pub fn pt_ngay(&self) -> f64 { if self.pt.is_empty() { 0.0 } else { ((now_ms() - self.ptq) / NGAY).clamp(0.0, DON) } }
    /// một ngày cả bảng gửi về bao nhiêu, theo phẩm đá
    pub fn pt_moi_ngay(&self) -> [f64; 4] { let mut o = [0.0; 4]; for p in &self.pt { o[p.da()] += self.dt_gia(p.da()) * p.gio(); } o }
    pub fn pt_qua(&self) -> [f64; 4] { let n = self.pt_ngay(); self.pt_moi_ngay().map(|v| (v * n).floor()) }
    /// nhận quà; trả về câu kể lại, trống nếu chưa có gì
    pub fn pt_nhan(&mut self) -> String { let q = self.pt_qua(); let mut l = vec![]; for g in 1..4 { if q[g] >= 1.0 { self.add_l(q[g], g); l.push(format!("{} {}", fmt_num(q[g]), crate::economy::CU[g])); } } if !l.is_empty() { self.ptq = now_ms(); self.st_add("ptq", 1.0); } l.join(", ") }
    /// những tiên tổ hôm nay chưa giáng lâm, mạnh trước
    pub fn tt_san(&self) -> Vec<usize> { let d = crate::extras::today(); let mut v: Vec<usize> = (0..self.pt.len()).filter(|&i| self.pt[i].gl != d).collect(); v.sort_by_key(|&i| std::cmp::Reverse(self.pt[i].td)); v }
    pub fn tt_moi(&self) -> Option<Tto> { let i = *self.tt_san().first()?; let p = &self.pt[i]; Some(Tto { i, f: Box::new(p.ca()), phan: p.phan(), t: -1.0 }) }
    pub fn tt_dung(&mut self, i: usize) { let d = crate::extras::today(); if let Some(p) = self.pt.get_mut(i) { if p.gl != d { p.gl = d; self.st_add("ttgl", 1.0); } } }
}
/// giáng lâm làm được gì
pub fn ke(phan: f64) -> String { format!("đánh mất tới {}% máu boss, hồi {:.0}% máu cho đội, công +{:.0}% trong {:.0} giây", format!("{:.1}", phan * 100.0).replace('.', ",").trim_end_matches(",0"), HOI * 100.0, CONG.0 * 100.0, CONG.1) }

impl Battle {
    pub fn to_san(&self) -> bool { self.end == 0 && self.tto.as_ref().map_or(false, |q| q.t < 0.0) }
    pub fn goi_to(&mut self) { if !self.to_san() { return; } if let Some(q) = self.tto.as_mut() { q.t = 0.0; let n = q.f.n.clone(); self.ban = Some(("Tiên tổ giáng lâm".into(), hex("#ffe9a8"), 2.0, n)); } self.snd.push("magic"); }
    /// mỗi bước của trận: đang tự tung chiêu mà trận gay go thì tự mời, sau khi thủy quân đã tới
    pub fn to_buoc(&mut self, dt: f64, auto: bool) {
        let Some(q) = self.tto.as_ref() else { return }; let o = q.t; if o > DAI { return; }
        if o < 0.0 { let gay = self.u.iter().any(|u| !u.foe && u.hp < u.max * 0.4) || self.t > 20.0; if auto && self.t > 3.0 && gay && !self.quan_san() { self.goi_to(); } return; }
        let n = o + dt; let phan = q.phan; if let Some(q) = self.tto.as_mut() { q.t = n; }
        for (j, &m) in NHAT.iter().enumerate() { if o < m && n >= m { self.to_danh(j, phan / 3.0); } }
        if o < PHUC && n >= PHUC { for i in 0..self.u.len() { if self.u[i].foe || self.u[i].hp <= 0.0 { continue; } self.dl = 0.0; self.vis(Vk::Heal, "kim", i, i, 1.2); let u = &mut self.u[i]; let h = (u.max * HOI).round(); u.hp = (u.hp + h).min(u.max); u.bm = if u.bf > 0.0 { u.bm.max(1.0 + CONG.0) } else { 1.0 + CONG.0 }; u.bf = u.bf.max(CONG.1); let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 34.0, s: format!("+{}", fmt_num(h)), c: hex("#ffe9a8"), t: 1.1, z: 1.1 }); } self.snd.push("rare"); }
    }
    /// một nhát của tiên tổ: con địch dày máu nhất chịu
    fn to_danh(&mut self, j: usize, phan: f64) {
        let Some(b) = (0..self.u.len()).filter(|&i| self.u[i].foe && self.u[i].hp > 0.0).max_by(|&a, &b| self.u[a].max.partial_cmp(&self.u[b].max).unwrap_or(std::cmp::Ordering::Equal)) else { return }; let Some(a) = (0..self.u.len()).find(|&i| !self.u[i].foe) else { return };
        let d = (self.u[b].max * phan).round().max(1.0); let (lon, tre) = (self.big, self.dl); self.big = true; self.dl = 0.0; self.vis(Vk::Hit, ["kim", "hoa", "kim"][j], a, b, 0.8); self.big = lon; self.dl = tre;
        let t = &mut self.u[b]; if let Some(g) = self.tg.as_mut() { *g += d.min(t.hp.max(0.0)); } t.hp -= d; t.hit = 0.25; let (x, y) = (t.x, t.y); self.fx.push(Fx { x: x + [-70.0, 78.0, 0.0][j], y: y - [40.0, 66.0, 128.0][j], s: format!("-{}", fmt_num(d)), c: hex("#ffe08a"), t: 1.25, z: 2.3 }); self.shake = self.shake.max(0.42); self.snd.push("kim");
    }
}
/// màu của người đã thành tiên: ngả vàng, sáng hơn
fn hoa_tien(mut l: Look) -> Look { let v = rgb(0xffe6a0); l.a = mix(l.a, v, 0.42); l.b = mix(l.b, WHITE, 0.36); l.f = mix(l.f, v, 0.52); l.k = mix(l.k, v, 0.40); for c in l.m.iter_mut().chain(l.fm.iter_mut()) { *c = mix(*c, v, 0.42); } l.van = false; l }
fn em(q: f32) -> f32 { let q = q.clamp(0.0, 1.0); q * q * (3.0 - 2.0 * q) }

impl Gfx {
    /// tiên tổ ở (x, y), cỡ co: người đã hóa hình thì vẽ người
    pub fn to_ca(&self, f: &Fish, x: f32, y: f32, co: f32, lat: f32, t: f32, m: f32) { let l = hoa_tien(look(f)); if f.hh.is_empty() { self.fish(&f.k, &l, x, y, co, lat, t, 0.0, m); } else { self.nguoi(&f.k, &l, &nguoi::dang(f), x, y, co * 1.35, lat, t, 0.0, m, 0.0); } }
    /// tiên môn mở giữa mây: (x, y) là chân cổng, h bề cao, m độ hiện
    pub fn tien_mon(&self, x: f32, y: f32, h: f32, t: f32, m: f32) {
        if m <= 0.01 { return; } self.fx_quang(x, y - h * 0.55, h * 0.85, Color::new(1.0, 0.82, 0.42, 0.42 * m)); self.chieu("tientu", Dat { tan: (1.0 - m).clamp(0.0, 1.0) * 0.9, ..Dat::moi(vec2(x, y - h * 0.46), h, Color::new(1.0, 1.0, 1.0, m), rgb(0xffe6a0)) });
        for j in 0..10 { let z = j as f32; let q = (t * (0.12 + 0.06 * (z * 0.37).fract()) + z * 0.618).fract(); self.fx_star(x + (z * 2.4).sin() * h * 0.42, y - h * (0.05 + 0.95 * q), 4.0 + 5.0 * (z * 0.43).fract(), Color::new(1.0, 0.92, 0.62, (q * 3.1416).sin() * 0.9 * m)); }
    }
}
impl App {
    /// tiên tổ giáng lâm: trời tối đi, cổng mở ra ở phía đội mình, tiên tổ bước ra rồi xuyên qua boss ba lượt
    pub fn to_ve(&self, q: &Tto, vw: vfx::View, x: f32, y: f32, aw: f32, ah: f32) {
        let t = q.t as f32; if !(0.0..DAI as f32).contains(&t) { return; } let g = &self.g; let k = aw / 380.0; let tm = self.t; let mo = em(t * 3.2) * em((DAI as f32 - t) * 2.6); g.rect(x, y, aw, ah, Color::new(0.03, 0.02, 0.08, 0.50 * mo));
        let boss = self.bt.as_ref().and_then(|b| b.u.iter().filter(|u| u.foe).max_by(|a, b| a.max.partial_cmp(&b.max).unwrap_or(std::cmp::Ordering::Equal)).map(|u| vec2(vw.o.x + u.x * vw.k, vw.o.y + u.y * vw.k))).unwrap_or(vec2(x + aw * 0.76, y + ah * 0.6));
        let cong = vec2(x + aw * 0.30, y + ah * 0.60); let mm = em((t - 0.10) * 2.4) * em((DAI as f32 - t) * 2.6);
        for (w, a) in [(46.0, 0.34), (20.0, 0.62), (8.0, 0.9)] { g.fx_beam(vec2(cong.x, y - 20.0), vec2(cong.x, cong.y - 188.0 * k), w * k * em(t * 3.0), Color::new(1.0, 0.86, 0.50, a * mo), 1.0, 1.0); } g.tien_mon(cong.x, cong.y, 250.0 * k, tm, mm);
        // đường đi: hiện ra trước cổng, rồi mỗi nhát là một lượt lao qua boss, lần lượt từ ba phía
        let cua = cong - vec2(-10.0 * k, 92.0 * k); let co = 46.0 * k;
        if t > 0.62 { let hien = em((t - 0.62) * 4.0) * em((DAI as f32 - t) * 3.0);
            let (p, lat, chay) = if t < 1.12 { (cua + vec2(0.0, (1.0 - em((t - 0.62) * 2.4)) * -26.0 * k), 1.0, false) } else if t < 1.96 { let u = (t - 1.12) / 0.28; let j = (u as usize).min(2); let v = u - j as f32; let (a, b) = [(cua, boss + vec2(150.0, -30.0) * k), (boss + vec2(150.0, -30.0) * k, boss + vec2(-130.0, -110.0) * k), (boss + vec2(-130.0, -110.0) * k, boss + vec2(40.0, 120.0) * k)][j]; (a.lerp(b, em(v)), if b.x >= a.x { 1.0 } else { -1.0 }, true) } else { let u = em((t - 1.96) * 2.2); ((boss + vec2(40.0, 120.0) * k).lerp(cua, u), if u > 0.92 { 1.0 } else { -1.0 }, u < 0.9) };
            if chay { let d: Vec<Vec2> = (0..12).map(|j| p - vec2(lat * j as f32 * 15.0 * k, (j as f32 * 0.9 - tm * 14.0).sin() * 5.0 * k)).collect(); g.fx_trail(&d, 30.0 * k, Color::new(1.0, 0.85, 0.42, 0.95 * hien), WHITE); }
            g.fx_quang(p.x, p.y, 105.0 * k, Color::new(1.0, 0.84, 0.45, 0.62 * hien)); g.to_ca(&q.f, p.x, p.y, co, lat, tm * if chay { 3.0 } else { 1.3 }, hien);
        }
        for m in NHAT { let u = (t - m as f32) / 0.42; if (0.0..1.0).contains(&u) { g.fx_ring(boss.x, boss.y - 24.0 * k, 150.0 * k, 100.0 * k, Color::new(1.0, 0.90, 0.55, 0.95), u); g.fx_star(boss.x, boss.y - 24.0 * k, 130.0 * k * (1.0 - u), Color::new(1.0, 0.95, 0.75, 1.0 - u)); } }
        // ban phúc: mưa ánh vàng xuống đội mình
        let u = (t - PHUC as f32) / 0.8; if (0.0..1.0).contains(&u) { for j in 0..18 { let z = j as f32; let px = x + aw * (0.04 + 0.46 * (z * 0.618).fract()); let py = y + ah * (0.30 + 0.62 * (u + (z * 0.37).fract() * 0.4).min(1.0)); g.fx_beam(vec2(px, py - 34.0 * k), vec2(px, py), 3.0 * k, Color::new(1.0, 0.92, 0.6, (u * 3.1416).sin()), 0.0, 1.0); } }
    }

    // ---------------- Phi Thăng Bảng ----------------
    pub fn e_ptb(&mut self, ui: &mut eg::Ui) {
        let w = ui.available_width(); let h = 216.0; let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let cat = ui.clip_rect(); let n = self.st.pt.len(); if self.pt_i >= n { self.pt_i = 0; } let ds: Vec<Fish> = (0..n.min(3)).map(|j| self.st.pt[(self.pt_i + j) % n].ca()).collect(); let ung = if n == 0 { self.chu_ca() } else { None };
        da::khoi(cat, r, da::VANG, rgb(0x3b3a5c), rgb(0x141a2c)); let kep = cat.intersect(r.shrink(2.5));
        if kep.is_positive() { let (rx, ry) = (r.min.x, r.min.y); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| {
            let cx = rx + w / 2.0; g.phong(phong::VUNG + 21, rx, ry, w, h, ry + h - 34.0, t, Color::new(0.92, 0.88, 1.0, 1.0)); g.tien_mon(cx, ry + h - 2.0, 214.0, t, 1.0);
            for (j, f) in ds.iter().enumerate().rev() { let (dx, dy, co) = [(0.0, 0.0, 40.0), (-118.0, -34.0, 21.0), (118.0, -34.0, 21.0)][j]; let y = ry + 126.0 + dy + (t * 1.1 + j as f32 * 1.7).sin() * 4.0; g.fx_quang(cx + dx, y, co * 2.0, Color::new(1.0, 0.86, 0.5, 0.40)); g.to_ca(f, cx + dx, y, co, if j == 2 { -1.0 } else { 1.0 }, t + j as f32, 1.0); }
            // chưa có ai: bóng mờ của chủ tướng trước cổng, để biết đích đến
            if let Some(f) = &ung { g.to_ca(f, cx, ry + 128.0 + (t * 1.1).sin() * 4.0, 38.0, 1.0, t, 0.34); }
        }))); }
        let tua = if n == 0 { "Cổng trời đang chờ".to_string() } else { self.st.pt[self.pt_i].n.clone() }; da::de_chu(cat, &tua, r.center().x, r.min.y + 17.0, 15.0, rgb(0xffe6a0), 0.5, Some(rgb(0x1c1a30)));
        // phi thăng để làm gì
        let (tx, ts) = td_x(self.st.tdu as f64); let pt = |v: f64| format!("{:.1}", v * 100.0).replace('.', ",").trim_end_matches(",0").to_string(); let moi = self.st.pt_moi_ngay(); let san = self.st.tt_san(); let manh = san.first().map(|&i| self.st.pt[i].phan());
        let l = da::the_hinh(ui, 46.0, 46.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new(format!("{} tiên duyên, cả tông mạnh lên mãi", self.st.tdu)).size(14.5)); if n > 0 { da::dong(ui, &[("bf_exp", format!("Tu luyện +{}%", pt(tx))), ("sn0", format!("Công, máu, linh lực +{}%", pt(ts)))], 12.8, C_GOLD); } else { note(ui, "Cộng cho mọi đệ tử, kể cả con mới nở. Mười điểm đầu cho tu luyện +17%, công, máu, linh lực +10%."); } }); da::hinh(cat, "td", l.anh.center().x, l.anh.center().y, 46.0, 1.0, 0.0);
        let q = self.st.pt_qua(); let co = q.iter().any(|v| *v >= 1.0); let ng = self.st.pt_ngay(); let nut: Vec<(&str, bool, K)> = if n > 0 { vec![("Nhận", co, K::Vang)] } else { vec![] };
        let l = da::the_hinh(ui, 46.0, 46.0, if co { da::VANG } else { da::THE }, None, &nut, false, |ui| { ui.label(RichText::new("Quà mỗi ngày").size(14.5)); if n > 0 { let v: Vec<(&str, String)> = (1..4).filter(|&g| moi[g] > 0.0).map(|g| (xu_bt(g), fmt_num(if co { q[g] } else { moi[g].floor() }))).collect(); da::dong(ui, &v, 13.0, C_GOLD); note(ui, &if co { format!("Đã dồn {} ngày, nhiều nhất {:.0} ngày.", if ng < 1.0 { "chưa tới một".into() } else { format!("{:.0}", ng.floor()) }, DON) } else { "Vừa nhận xong, mai lại có.".into() }); } else { note(ui, "Đủ nuôi Hộ Tông Đại Trận từ 3 tới 6 giờ mỗi ngày cho mỗi tiên tổ. Cảnh giới lúc phi thăng càng cao, đá càng quý."); } }); da::hinh(cat, "xu1", l.anh.center().x, l.anh.center().y, 44.0, 1.0, 0.0);
        if l.nut.is_some() { let m = self.st.pt_nhan(); if !m.is_empty() { sfx("coin"); self.say(format!("Tiên tổ gửi về {}.", m)); self.st.save(); } }
        let l = da::the_hinh(ui, 46.0, 46.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new("Giáng lâm đánh giúp trận boss").size(14.5)); note(ui, &match manh { Some(p) => format!("Trong trận boss bấm Mời tiên tổ: {}.", ke(p)), None if n > 0 => "Hôm nay các tiên tổ đã xuống trần cả rồi, mai mời được lại.".into(), None => format!("Mỗi tiên tổ mỗi ngày xuống trần một lần: {}.", ke(DANH.0 + DANH.1 * 6.0)) }); if n > 0 { da::dong(ui, &[("u_ok", format!("Còn mời được {}/{}", san.len(), n))], 12.5, if san.is_empty() { C_DIM } else { C_GREEN }); } }); da::hinh(cat, "tto", l.anh.center().x, l.anh.center().y, 48.0, 1.0, 0.0);
        // ai đi được
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].cg >= PTC).collect(); l.sort_by_key(|&i| (self.st.team.contains(&self.st.fish[i].id), std::cmp::Reverse(State::pt_td(&self.st.fish[i])))); let bam = self.sell_confirm.as_ref().map(|c| c.0.clone()); let mut di = None;
        h2(ui, "Ai đủ sức phi thăng");
        if l.is_empty() { let m = self.st.max_cg(); let lv = self.st.fish.iter().map(|f| f.lv).max().unwrap_or(1); let hang = self.st.fish.iter().max_by_key(|f| f.lv).map(|f| f.n.clone()).unwrap_or_default(); note(ui, &format!("Cần cảnh giới {}, cấp {}. {} đang dẫn đầu ở {}, cấp {}.", cg_name(PTC), PTC * 10, hang, cg_name(m), lv)); da::thanh(ui, w, 16.0, lv as f32 / (PTC * 10) as f32, rgb(0xffd27a), &format!("Cấp {}/{}", lv, PTC * 10)); }
        else { note(ui, "Con phi thăng rời bể mãi mãi, pháp bảo trả về túi. Nên chọn con ngoài đội hình đã lên cao."); for &i in l.iter().take(6) { let f = self.st.fish[i].clone(); let why = self.st.pt_why(i); let doi = self.st.team.contains(&f.id); let cf = bam.as_deref() == Some(&format!("pt{}", f.id)); let l = da::the_hinh(ui, 62.0, 50.0, da::THE, None, &[(if cf { "Chắc chưa?" } else { "Phi thăng" }, why.is_empty(), if cf { K::Vang } else { K::Xanh })], false, |ui| { ui.label(RichText::new(&f.n).size(14.5).color(c32(mix(rk_color(f.rk()), WHITE, 0.4)))); note(ui, &format!("{} · cấp {}{}", rk_name(f.rk()), f.lv, if doi { " · đang trong đội" } else { "" })); da::dong(ui, &[("td", if why.is_empty() { let td = State::pt_td(&f); format!("Được {} tiên duyên, cả tông mạnh thêm {}%", td, pt((1.0 + td_x((self.st.tdu + td) as f64).1) / (1.0 + ts) - 1.0)) } else { why.clone() })], 12.5, if why.is_empty() { C_GOLD } else { C_DIM }); }); let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, rk_color(f.rk()), rk_color(f.rk())); self.ca_tai(cat, l.anh.shrink(2.5), &f, 1.0); if l.nut.is_some() { di = Some((i, f.id.clone(), cf)); } } }
        if let Some((i, id, cf)) = di { if !cf { sfx("tap"); self.sell_confirm = Some((format!("pt{}", id), 5.0)); } else if self.kp.is_none() && self.kiep_pt(i) { self.sell_confirm = None; return; } }
        if n == 0 { return; } let mut chon = None; let nay = crate::extras::today();
        h2(ui, &format!("{} tiên tổ", n));
        for i in 0..n { let p = self.st.pt[i].clone(); let f = p.ca(); let on = i == self.pt_i; let l = da::the_hinh(ui, 74.0, 54.0, if on { da::VANG } else { da::THE }, None, &[], true, |ui| { ui.label(RichText::new(&p.n).size(15.0)); note(ui, &format!("{} · cấp {} · {}", cg_name(p.cg), p.lv, rk_name(p.r))); da::dong(ui, &[("td", format!("+{}", p.td)), (xu_bt(p.da()), format!("{:.0} mỗi ngày", (self.st.dt_gia(p.da()) * p.gio()).floor())), if p.gl == nay { ("u_khoa", "Mai xuống lại".into()) } else { ("tto", "Mời được".into()) }], 12.3, C_GOLD); });
            let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, rk_color(p.r), rk_color(p.r)); self.ca_tai(cat, l.anh.shrink(2.5), &f, 1.0); if l.cham.clicked() { chon = Some(i); } }
        if let Some(i) = chon { sfx("tap"); self.pt_i = i; }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn to(cg: u32, r: usize) -> Pt { let mut f = Fish::new("rong"); f.id = "to".into(); f.n = "Tổ".into(); f.cg = cg; f.lv = cg * 10; f.g = Some(crate::fx::demo_gene("rong", r, "scale", "", 0.0)); let mut s = State::default(); s.fish.push(f); let i = s.fish.len() - 1; s.ascend(i).unwrap(); s.pt[0].clone() }
    #[test]
    fn qua_moi_ngay() { // đá theo giới lúc phi thăng, dồn nhiều nhất ba ngày, nhận xong thì hết
        assert_eq!((to(20, 3).da(), to(34, 3).da(), to(43, 3).da()), (1, 2, 3)); let mut s = State::default(); assert_eq!(s.pt_nhan(), ""); s.pt = vec![to(20, 4), to(35, 4)]; s.ptq = now_ms() - NGAY; let q = s.pt_qua(); assert!((q[1] - s.dt_gia(1) * 5.0).abs() < 1.5 && (q[2] - s.dt_gia(2) * 5.0).abs() < 1.5 && q[3] == 0.0, "{:?}", q);
        s.ptq = now_ms() - 30.0 * NGAY; assert!((s.pt_qua()[1] - s.dt_gia(1) * 15.0).abs() < 1.5); let b = s.bal(1); assert!(!s.pt_nhan().is_empty()); assert!(s.bal(1) > b); assert_eq!(s.pt_nhan(), "");
    }
    #[test]
    fn moi_ngay_mot_lan() { // mạnh xuống trước, xuống rồi thì hôm sau mới mời lại được
        let mut s = State::default(); assert!(s.tt_moi().is_none()); s.pt = vec![to(20, 2), to(40, 6)]; assert_eq!(s.tt_moi().unwrap().i, 1); s.tt_dung(1); assert_eq!(s.tt_moi().unwrap().i, 0); s.tt_dung(0); assert!(s.tt_moi().is_none()); s.pt[1].gl = "hôm qua".into(); assert_eq!(s.tt_moi().unwrap().i, 1);
    }
    #[test]
    fn giang_lam() { // đánh mất đúng phần máu, hồi máu và tăng công cho đội
        let ca = |id: &str, m: f64| { let mut f = Fish::new("koi"); f.id = id.into(); f.cg = 20; f.lv = 205; f.s = vec![m; 6]; f.pn = "luoi".into(); f }; let e = ca("dich", 50.0); let b0 = e.bst(); let mut b = Battle::with_foes(0, vec![ca("a", 50.0), ca("b", 50.0)], vec![crate::battle::unit(e, [b0[0] * 1e4, 1.0, 1.0, 1.0], true, true)], None); let p = to(40, 6); b.tto = Some(Tto { i: 0, f: Box::new(p.ca()), phan: p.phan(), t: -1.0 }); assert!(b.to_san());
        for u in b.u.iter_mut().filter(|u| !u.foe) { u.hp = u.max * 0.5; } let h0 = b.u[2].hp; b.goi_to(); assert!(!b.to_san()); for _ in 0..70 { b.to_buoc(0.05, false); } let mat = (h0 - b.u[2].hp) / b.u[2].max; assert!((mat - p.phan()).abs() < 0.002, "{} {}", mat, p.phan()); assert!((b.u[0].hp / b.u[0].max - 0.7).abs() < 0.02 && b.u[0].bm >= 1.25 && b.u[0].bf > 0.0); assert!(p.phan() <= DANH.2 && to(20, 0).phan() > DANH.0);
    }
}
