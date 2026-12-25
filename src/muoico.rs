// Mười lá cờ: chiếm xong một vị diện thì nhận lá cờ của nó kèm một đoạn chuyện. Cờ cắm ở Đế Bá Điện; đánh boss chương và boss thế giới được gọi thủy quân của các vị diện tới giúp một lần mỗi trận.
use super::*;
use crate::chuong::SO;
use crate::da::{self, rgb};
use crate::ui_eg::*;
use crate::vfx::Vk;
use egui_macroquad::egui as eg;
use eg::RichText;

/// số thứ tự đoạn chuyện trong assets/truyen.txt (tính từ 0): mở cửa điện, lá cờ của vị diện đầu tiên, đủ mười lá, hết
pub const MO_DIEN: usize = SO; pub const CO0: usize = SO + 1; pub const DU: usize = SO + 11; pub const HET: usize = SO + 12;
/// tên ngắn, chủ vị diện, nền cảnh (nền, độ đêm, độ ráng), đồ bày mượn của chương nào (tính từ 0), hoa văn và sắc của chủ vị diện
pub struct Vd { pub n: &'static str, pub chu: &'static str, pub nen: (&'static str, f32, f32), pub canh: usize, pub hoa: &'static str, pub hue: f64 }
const fn v(n: &'static str, chu: &'static str, nen: (&'static str, f32, f32), canh: usize, hoa: &'static str, hue: f64) -> Vd { Vd { n, chu, nen, canh, hoa, hue } }
pub const VD: [Vd; 10] = [
    v("Thanh Hà", "Hà Bá Thanh Hà", ("", 0.0, 0.0), 2, "scale", 158.0), v("Huyết Sa", "Huyết Sa Vương", ("hoang", 0.0, 0.5), 14, "line", 8.0),
    v("U Minh", "U Minh Đăng Chủ", ("dem", 1.0, 0.0), 17, "none", 268.0), v("Vạn Kiếm", "Kiếm Chủ", ("", 0.45, 0.35), 99, "band", 214.0),
    v("Phù Tang", "Đảo Chủ Phù Tang", ("tien", 0.0, 0.7), 20, "band", 342.0), v("Chư Thiên", "Vạn Tộc Minh Chủ", ("tien", 0.1, 0.1), 15, "none", 42.0),
    v("Tiên Giới", "Thiên Môn Tướng", ("tien", 0.0, 0.0), 21, "scale", 200.0), v("Cổ Thần", "Cổ Thần Vây Tay", ("rung", 0.35, 0.2), 6, "dot", 30.0),
    v("Hỗn Độn", "Hỗn Độn Chi Chủ", ("dem", 0.5, 0.8), 22, "star", 285.0), v("Kỷ Nguyên", "Thiên Đạo Ý Chí", ("dem", 0.8, 0.9), 10, "flame", 48.0),
];
/// nền của một đoạn chuyện Đế Bá
pub fn nen(i: usize) -> (&'static str, f32, f32) { if i >= CO0 && i < DU { VD[i - CO0].nen } else { ("tien", 0.55, 0.45) } }
/// phông cảnh của một đoạn chuyện Đế Bá: tranh của vùng nào, nhân màu gì
pub fn phong(i: usize) -> (usize, Color) { let v = |c: usize| phong::VUNG + c - 1; if i < CO0 || i >= DU { return (v(19), Color::new(0.86, 0.80, 0.98, 1.0)); } let (c, m) = [(1, 0xffffff), (4, 0xffffff), (18, 0xe8dcff), (7, 0xffffff), (14, 0xffffff), (16, 0xffffff), (22, 0xffffff), (11, 0xffe8d0), (24, 0xffffff), (25, 0xffffff)][i - CO0]; (v(c), rgb(m)) }
/// chủ vị diện j: dáng cá theo loài, màu theo sắc riêng của vị diện, viền vàng
pub fn chu(j: usize) -> (Fish, Look) {
    let mut f = Fish::new(WD[j].3); f.g = Some(crate::fx::demo_gene(WD[j].3, 5, VD[j].hoa, "", VD[j].hue)); f.id = format!("chu{}", j); let mut l = look(&f); let h = VD[j].hue; let vang = hex("#f4dc98");
    l.a = hsl(h, 62.0, 27.0); l.b = hsl(h + 12.0, 42.0, 80.0); l.f = hsl(h + 22.0, 64.0, 54.0); l.k = vang; l.m = vec![hsl(h - 8.0, 62.0, 22.0), hsl(h, 64.0, 36.0), hsl(h + 16.0, 60.0, 47.0)]; l.fm = vec![vang, hsl(h + 20.0, 64.0, 52.0), hsl(h, 60.0, 24.0)]; (f, l)
}

/// thủy quân trong một trận: số lá cờ, đã gọi bao lâu (âm là chưa gọi), bốn quân đoàn đủ mấy phần quân
#[derive(Clone, Copy)]
pub struct Quan { pub co: u32, pub t: f64, pub d: [f64; 4] }
/// quân chạy tới nơi lúc nào, và cảnh kéo dài bao lâu
const DOT: [f64; 3] = [0.62, 0.88, 1.14]; pub const DAI: f64 = 2.1;
/// mỗi lá cờ đánh mất nhiều nhất bấy nhiêu phần máu boss; khiên, hồi máu khi đủ quân; nộ boss bị cướp
const PHAN: f64 = 0.012; const KHIEN: f64 = 0.15; const HOI: f64 = 0.15; const NO: f64 = 40.0;

impl State {
    /// số lá cờ đang có
    pub fn co_n(&self) -> u32 { self.wd.iter().filter(|w| w.s >= 5).count() as u32 }
    /// đã nghe đoạn chuyện thứ i chưa
    pub fn co_xem(&self, i: usize) -> bool { self.cof & 1 << (i - SO) != 0 }
    pub fn quan(&self) -> Option<Quan> { let co = self.co_n(); if co == 0 { return None; } let c = self.cap_q().max(1.0); let mut d = [0.0; 4]; for (o, q) in d.iter_mut().zip(&self.qd) { *o = (q.n / c).clamp(0.0, 1.0); } Some(Quan { co, t: -1.0, d }) }
    /// nghe xong đoạn cuối: quà của mười vị diện
    fn qua_muoi_co(&mut self) -> String { self.ngoc += 300.0; self.nbh += 5; let mut s = "300 ngọc, 5 Niết Bàn Hỏa".to_string(); if self.room() { self.egg1("hondonn", 6, "mười vị diện"); s += &format!(" và linh noãn {} {}", sp_name("hondonn"), rk_name(6)); } else { self.ngoc += 300.0; s = "600 ngọc và 5 Niết Bàn Hỏa".into(); } s }
}
/// một chữ số lẻ, dấu phẩy
fn so_vn(v: f64) -> String { format!("{:.1}", v).replace('.', ",").trim_end_matches(",0").to_string() }
impl Quan {
    /// quân số còn mấy phần: hết quân thì cờ vẫn tới nhưng chỉ còn nửa sức
    fn suc(&self) -> f64 { (0.5 + 0.5 * self.d.iter().sum::<f64>() / 4.0) * (1.0 + 0.3 * self.d[2]) }
    /// thật ngắn, cho ô nhỏ
    pub fn ngan(&self) -> String { format!("mất tới {}% máu", so_vn(self.co as f64 * PHAN * self.suc() * 100.0)) }
    pub fn mo_ta(&self) -> String { format!("đánh mất tới {}% máu boss, khiên {:.0}% và hồi {:.0}% máu cho đội, cướp {:.0} nộ của boss", so_vn(self.co as f64 * PHAN * self.suc() * 100.0), KHIEN * self.d[0] * 100.0, HOI * self.d[3] * 100.0, NO * self.d[1]) }
}
impl Battle {
    /// còn gọi được không
    pub fn quan_san(&self) -> bool { self.end == 0 && self.quan.map_or(false, |q| q.t < 0.0) }
    pub fn goi_quan(&mut self) { if !self.quan_san() { return; } if let Some(q) = self.quan.as_mut() { q.t = 0.0; self.ban = Some(("Thủy quân ứng chiến".into(), hex("#ffe08a"), 1.9, format!("{} lá cờ cùng tới", q.co))); } self.snd.push("cast"); }
    /// mỗi bước của trận: tự gọi khi đang bật tự tung chiêu mà trận gay go; quân tới nơi thì đánh ba đợt
    pub fn quan_buoc(&mut self, dt: f64, auto: bool) {
        let Some(mut q) = self.quan else { return }; if q.t > DAI { return; }
        if q.t < 0.0 { let gay = self.t > 14.0 || self.u.iter().any(|u| !u.foe && u.hp < u.max * 0.5) || self.u.iter().any(|u| u.foe && u.hp < u.max * 0.6); if auto && self.t > 1.5 && gay { self.goi_quan(); } return; }
        let o = q.t; q.t += dt; self.quan = Some(q);
        for (j, m) in DOT.iter().enumerate() { if o < *m && q.t >= *m { self.quan_danh(j, &q); } }
    }
    fn quan_danh(&mut self, j: usize, q: &Quan) {
        let ta: Vec<usize> = (0..self.u.len()).filter(|&i| !self.u[i].foe && self.u[i].hp > 0.0).collect(); let Some(b) = (0..self.u.len()).find(|&i| self.u[i].foe && self.u[i].hp > 0.0) else { return }; let Some(&a) = ta.first() else { return };
        let cong: f64 = ta.iter().map(|&i| self.u[i].atk).sum(); let c = q.co as f64; let d = ((cong * 0.6 * c).min(self.u[b].max * PHAN * c) * q.suc() / 3.0).round().max(1.0);
        let (lon, tre) = (self.big, self.dl); self.big = true; self.dl = 0.0; self.vis(Vk::Hit, ["thuy", "kim", "thuy"][j], a, b, 0.75);
        { let t = &mut self.u[b]; if let Some(g) = self.tg.as_mut() { *g += d.min(t.hp.max(0.0)); } t.hp -= d; t.hit = 0.25; let (x, y) = (t.x, t.y); self.fx.push(Fx { x: x + (j as f32 - 1.0) * 46.0, y: y - 66.0 - 22.0 * j as f32, s: format!("-{}", d), c: hex("#8fe8ff"), t: 1.15, z: 2.1 }); } self.shake = self.shake.max(0.34);
        match j {
            0 if q.d[0] > 0.02 && !self.mt.nokh => for &i in &ta { self.vis(Vk::Shield, "tho", i, i, 0.7); let u = &mut self.u[i]; u.sh = u.sh.max(u.max * KHIEN * q.d[0]); },
            1 if q.d[1] > 0.02 => { let u = &mut self.u[b]; u.rg = (u.rg - NO * q.d[1]).max(0.0); }
            2 if q.d[3] > 0.02 => for &i in &ta { self.vis(Vk::Heal, "thuy", i, i, 1.2); let u = &mut self.u[i]; let h = (u.max * HOI * q.d[3]).round(); u.hp = (u.hp + h).min(u.max); let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 34.0, s: format!("+{}", h), c: hex("#9fffb0"), t: 1.0, z: 1.0 }); },
            _ => {}
        }
        self.big = lon; self.dl = tre;
    }
}
impl App {
    /// chiếm xong vị diện i: lần đầu nghe chuyện của lá cờ, sau đó mới định đoạt
    pub fn dinh_doat(&mut self, i: usize) { if self.st.co_xem(CO0 + i) { self.open(Panel::Decide(i)); } else { self.ke_truyen(CO0 + i, 0, false); } }
    /// nghe xong một đoạn chuyện Đế Bá
    pub fn co_xong(&mut self, i: usize, lai: bool) {
        let moi = !self.st.co_xem(i); self.st.cof |= 1 << (i - SO); if i == DU && moi { let s = self.st.qua_muoi_co(); self.say(format!("Mười vị diện gửi tặng {}.", s)); self.toast.1 = 6.0; sfx("rare"); } self.st.save();
        if !lai && i >= CO0 && i < DU { let j = i - CO0; if self.st.wd[j].c.is_empty() { self.open(Panel::Decide(j)); return; } } self.open(Panel::DeBa);
    }
    /// đoạn chuyện đang chờ khi vào Đế Bá Điện
    pub fn co_cho(&self) -> Option<usize> { if !self.st.co_xem(MO_DIEN) { Some(MO_DIEN) } else if self.st.co_n() >= 10 && self.st.wd.iter().all(|w| !w.c.is_empty()) && !self.st.co_xem(DU) { Some(DU) } else { None } }
    /// mười lá cờ trên trang Đế Bá: chạm để nghe lại chuyện
    pub fn e_co(&mut self, ui: &mut eg::Ui) {
        let n = self.st.co_n(); h2(ui, &format!("Mười lá cờ ({}/10)", n)); note(ui, if n == 0 { "Chiếm xong vị diện nào ở Chinh phạt thì nhận lá cờ của vị diện đó." } else { "Chạm vào lá cờ để nghe chuyện của vị diện." }); let mut mo = None;
        da::luoi(ui, 5, 10, 92.0, |ui, i, r| {
            let co = self.st.wd[i].s >= 5; let moi = co && !self.st.co_xem(CO0 + i); let q = ui.interact(r, ui.id().with(("co", i)), if co { eg::Sense::click() } else { eg::Sense::hover() }); reg(&q, VD[i].n, co); if q.clicked() { mo = Some(i); } let cat = ui.clip_rect(); let c = hex(WD[i].2);
            da::khoi(cat, r, if moi { da::VANG } else { da::THE }, if co { mix(rgb(0x1f3c43), c, 0.30) } else { rgb(0x182427) }, if co { mix(rgb(0x12262b), c, 0.12) } else { rgb(0x121c1f) });
            let (x, y) = (r.center().x - 17.0, r.max.y - 21.0); self.ov.push((cat, Box::new(move |g: &Gfx, t: f32| { if co { g.fx_quang(x + 19.0, y - 38.0, 34.0, alpha(c, 0.30)); } g.co_bay(x, y, 0.41, t + i as f32 * 1.7, c, co, 1.0); })));
            da::vua(ui, r.center().x, r.max.y - 11.0, VD[i].n, 11.5, if co { C_INK } else { C_DIM }, r.width() - 4.0, 0.5); if moi { da::de_chu(cat, "Mới", r.max.x - 16.0, r.min.y + 3.0, 9.5, WHITE, 0.5, Some(rgb(0xcf5a4c))); }
        });
        if let Some(i) = mo { sfx("tap"); let cu = self.st.co_xem(CO0 + i); self.ke_truyen(CO0 + i, 0, cu); return; }
        if let Some(q) = self.st.quan() { h2(ui, "Thủy quân ra trận"); ui.label(RichText::new(format!("Đánh boss chương hoặc boss thế giới, bấm Gọi thủy quân được một lần: {}.", q.mo_ta())).size(13.5)); note(ui, "Thêm lá cờ thì đánh đau hơn. Đủ quân ở bốn quân đoàn thì khiên, hồi máu và cướp nộ mới mạnh nhất."); }
    }
    /// đồ bày của một đoạn chuyện Đế Bá
    pub fn canh_co(&self, i: usize, x: f32, y: f32, w: f32, h: f32, day: f32, k: f32) {
        let g = &self.g; let t = self.t; let cx = x + w / 2.0;
        if i >= CO0 && i < DU {
            let j = i - CO0; let c = hex(WD[j].2); if VD[j].canh < SO { self.canh_chuong(VD[j].canh, x, y, w, h, day, k); }
            if j == 3 { for z in 0..7 { let f = z as f32; g.fx_quang(x + w * (0.06 + 0.148 * f), day - 26.0 * k, 34.0 * k, Color::new(0.6, 0.75, 1.0, 0.22)); g.bt_xoay("eq04", x + w * (0.06 + 0.148 * f), day - (12.0 + 10.0 * (f * 2.1).sin()) * k, (92.0 + 16.0 * (f * 1.3).sin()) * k, 0.95, 2.36 + 0.16 * (f * 1.9).sin(), 1.0); } }
            g.fx_quang(cx + 40.0 * k, day - 210.0 * k, 130.0 * k, alpha(c, 0.40)); g.co_bay(cx - 34.0 * k, day + 10.0 * k, 1.78 * k, t, c, true, 1.0);
        } else {
            let co = |j: usize, px: f32, yy: f32, kk: f32| { let c = hex(WD[j].2); g.fx_quang(px + 44.0 * kk, yy - 116.0 * kk, 50.0 * kk, alpha(c, 0.30)); g.co_bay(px, yy, kk, t + j as f32 * 1.3, c, true, 1.0); };
            g.fx_quang(cx, day - 150.0 * k, 210.0 * k, Color::new(1.0, 0.80, 0.45, 0.34)); if i == DU { for (z, j) in [0usize, 2, 4, 5, 7, 9].into_iter().enumerate() { co(j, x + w * (0.035 + 0.150 * z as f32), day - (190.0 + 26.0 * (z % 2) as f32) * k, 1.30 * k); } } // sáu lá sau mái điện
            g.quai("dien", cx, day + 6.0 * k, 1.04 * k, 1.0, 0.0, 0.0, 0.0, 0.0, Color::new(0.86, 0.86, 0.94, 1.0));
            if i == DU { for (z, j) in [1usize, 3, 6, 8].into_iter().enumerate() { co(j, x + w * [0.0, 0.10, 0.775, 0.885][z], day + [2.0, 16.0, 16.0, 2.0][z] * k, 1.02 * k); } } // bốn lá hai bên thềm, chừa cái ghế ở giữa
            for j in 0..16 { let z = j as f32; g.fx_star(x + w * (z * 0.618).fract(), y + h * ((z * 0.37 - t * 0.012).rem_euclid(1.0)) * 0.7, 5.0 + 3.0 * (z * 0.7).sin(), Color::new(1.0, 0.9, 0.65, 0.35 + 0.25 * (t + z * 2.0).sin())); }
        }
    }
    /// tựa của một đoạn chuyện Đế Bá: biểu tượng, dòng nhỏ, dòng lớn, dòng tả
    pub fn tua_co(&self, i: usize, cx: f32, cy: f32, e: f32, a: f32, w: f32) {
        let g = &self.g; let t = self.t; let (nho, lon, ta, c) = if i == MO_DIEN { ("Đế Bá nghiệp".to_string(), "Mười lá cờ", "Cái ghế trống tám trăm năm", hex("#ffd98a")) } else if i == DU { ("Đế Bá nghiệp".to_string(), "Đủ mười lá cờ", "Gọi một tiếng, mười phương cùng tới", hex("#ffd98a")) } else { let j = i - CO0; (format!("Lá cờ thứ {}", j + 1), WD[j].0, WD[j].1, hex(WD[j].2)) };
        g.fx_star(cx, cy - 74.0, 190.0 * e, alpha(c, 0.5 * a)); g.co_bay(cx - 34.0 * e, cy - 12.0, 0.94 * e, t, c, true, a); g.text_c(&nho, cx, cy + 14.0, 15.0, alpha(DIM, a)); self.otxt(lon, cx, cy + 66.0 + (1.0 - e) * 16.0, 40.0, w - 36.0, Color::new(1.0, 0.80, 0.36, a)); g.text_c(ta, cx, cy + 98.0, 15.0, alpha(INK, a));
    }
    /// thủy quân lướt ngang sàn đấu: bốn quân đoàn chạy trước, cờ của từng vị diện theo sau
    pub fn quan_ve(&self, q: &Quan, x: f32, y: f32, aw: f32, ah: f32) {
        let t = q.t as f32; if !(0.0..DAI as f32).contains(&t) { return; } let g = &self.g; let k = aw / 380.0; let tm = self.t; let mo = (t * 5.0).min(1.0) * ((DAI as f32 - t) * 3.0).min(1.0); g.rect(x, y, aw, ah, Color::new(0.0, 0.05, 0.10, 0.34 * mo));
        let chay = |tre: f32| -> Option<f32> { let u = (t - tre) / 1.05; if (0.0..1.0).contains(&u) { Some(x - 60.0 * k + (aw + 140.0 * k) * (u * 0.35 + u * u * 0.65)) } else { None } };
        for j in 0..10 { if j >= q.co as usize { break; } let f = j as f32; if let Some(px) = chay(0.30 + 0.055 * f) { let py = y + ah * (0.40 + 0.052 * f); let c = hex(WD[j].2); g.fx_beam(vec2(px - 90.0 * k, py - 30.0 * k), vec2(px, py - 30.0 * k), 9.0 * k, alpha(c, 0.55 * mo), 0.0, 1.0); g.co_bay(px - 20.0 * k, py + 30.0 * k, 0.62 * k, tm * 2.4 + f, c, true, mo); } }
        for j in 0..28 { let hang = j % 4; let cot = (j / 4) as f32; let f = j as f32; if let Some(px) = chay(0.02 + 0.085 * cot + 0.03 * (f * 1.7).sin().abs()) { let py = y + ah * (0.36 + 0.125 * hang as f32 + 0.045 * (cot * 2.3 + hang as f32).sin()) + (tm * 9.0 + f).sin() * 3.0 * k; let c = hex(QD[hang].2); g.fx_beam(vec2(px - 74.0 * k, py), vec2(px - 8.0 * k, py), 7.0 * k, alpha(mix(c, WHITE, 0.3), 0.62 * mo), 0.0, 1.0); let lk = look(&Fish { k: QD[hang].3.into(), ..Default::default() }); g.fish(QD[hang].3, &lk, px, py, (13.0 + 2.5 * (f * 2.9).sin()) * k, 1.0, tm * 4.0 + f, 0.0, mo); } }
        if t > DOT[0] as f32 && t < DOT[2] as f32 + 0.45 { let q = ((t - DOT[0] as f32) / 0.97).clamp(0.0, 1.0); g.fx_ring(x + aw * 0.70, y + ah * 0.58, 190.0 * k, 120.0 * k, Color::new(0.6, 0.95, 1.0, 0.9), q); }
    }
}

impl Gfx {
    /// lá cờ lụa phấp phới, chân cán đặt tại (x, y); c màu vị diện, co: đã nhận hay còn trống
    pub fn co_bay(&self, x: f32, y: f32, k: f32, t: f32, c: Color, co: bool, a: f32) {
        if self.fx.is_none() || k <= 0.0 { return; } let s = self.s; let (nx, ny) = (9usize, 5usize); let nor = vec4(crate::fx::QUAI, 0.0, 0.0, 0.0);
        for (ten, mau) in [("phuon_vai", if co { mix(c, WHITE, 0.10) } else { Color::new(0.17, 0.24, 0.26, 1.0) }), ("phuon_can", if co { WHITE } else { Color::new(0.24, 0.30, 0.31, 1.0) })] {
            let Some(q) = quai::o(ten) else { return }; let (w, h, ox, oy) = (q[4], q[5], q[6], q[7]); let mut v = Vec::with_capacity((nx + 1) * (ny + 1));
            for i in 0..=ny { let fy = i as f32 / ny as f32; for j in 0..=nx { let fx_ = j as f32 / nx as f32; let (p, b) = (fx_ * w - ox, fy * h - oy); let xa = (p / (w - ox).max(1.0)).max(0.0); let g = if co { t * 3.4 - p * 0.062 + fy * 0.9 } else { 0.0 }; let song = if co { xa * 7.5 * g.sin() } else { 0.0 }; let toi = if co { 0.86 + 0.14 * (g + 0.9).cos() * xa.min(1.0) } else { 1.0 };
                v.push(crate::fx::vx(vec2(x + (p - xa * 2.0 * g.cos().abs()) * k, y + (b + song) * k) * s, (q[0] + fx_ * q[2]) / crate::boss_bang::RONG, (q[1] + fy * q[3]) / crate::boss_bang::CAO, Color::new(mau.r * toi, mau.g * toi, mau.b * toi, mau.a * a), nor)); } }
            crate::fx::grid(v, nx + 1);
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn doi() -> Vec<Fish> { ["bay", "sac", "koi"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.id = format!("t{}", j); f.cg = 20; f.lv = 205; f.hg = 90.0; f.le = ["kim", "tho", "hoa"][j].into(); f }).collect() }
    #[test]
    fn goi_mot_lan() { // không cờ thì không có quân; có cờ thì gọi đúng một lần, mất máu không quá mức, được khiên và hồi máu
        let mut s = State::default(); assert!(s.quan().is_none()); s.qd_fix(); for j in 0..7 { s.wd[j].s = 5; } for q in s.qd.iter_mut() { q.n = 1e9; } let q = s.quan().unwrap(); assert_eq!(q.co, 7); assert!(q.d.iter().all(|d| *d == 1.0));
        let mut b = tran_trum(9, doi(), 0.0); b.quan = Some(q); for u in b.u.iter_mut() { u.cd = 1e9; u.rg = 50.0; if !u.foe { u.atk = 1e9; u.hp = u.max * 0.5; } } let i = b.u.iter().position(|u| u.foe).unwrap(); let (h0, mx) = (b.u[i].hp, b.u[i].max); assert!(b.quan_san()); b.goi_quan(); assert!(!b.quan_san()); for _ in 0..60 { b.step(0.05, false); }
        let mat = (h0 - b.u[i].hp) / mx; assert!(mat > 0.08 && mat < 0.12, "mất {}", mat); assert!(b.u[i].rg < 11.0); assert!(b.u.iter().filter(|u| !u.foe).all(|u| u.sh > 0.0 && u.hp > u.max * 0.6)); let h1 = b.u[i].hp; b.goi_quan(); for _ in 0..60 { b.step(0.05, false); } assert_eq!(h1, b.u[i].hp);
    }
    #[test]
    fn tu_goi() { // bật tự tung chiêu thì máy tự gọi khi trận gay go
        let mut b = tran_trum(9, doi(), 0.0); b.quan = Some(Quan { co: 3, t: -1.0, d: [0.0; 4] }); for u in b.u.iter_mut() { u.cd = 1e9; u.rg = 0.0; if !u.foe { u.hp = u.max * 0.4; } } for _ in 0..80 { b.step(0.05, true); } assert!(b.quan.unwrap().t > 0.0);
    }
    #[test]
    fn du_chuyen() { // mười hai đoạn chuyện đều có lời, chủ vị diện có tranh cá, chuyện nào cũng ghi nhớ được là đã nghe
        for i in MO_DIEN..HET { assert!(!truyen::doan(i, 0).is_empty(), "thiếu đoạn {}", i + 1); } for j in 0..10 { assert!(has_sp(WD[j].3)); assert_eq!(chu(j).0.k, WD[j].3); assert!(t("BG").get(VD[j].nen.0).is_some()); }
        let mut s = State::default(); for i in MO_DIEN..HET { assert!(!s.co_xem(i)); s.cof |= 1 << (i - SO); assert!(s.co_xem(i)); }
    }
}
