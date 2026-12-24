// Màn hội thoại toàn màn hình và cảnh nhận vảy rồng. Lời ở assets/truyen.txt: "# chương phần" (mo, boss, ra) rồi từng dòng "người|lời", có thể kèm tên hiện ra: "mac:Người áo đen|lời".
// Từ số 26 trở đi là chuyện Đế Bá Điện (muoico.rs). Dòng có dấu ở đầu chỉ hiện khi: "+" đủ mười lá cờ, "<" truyện chính chưa kết, ">" truyện chính đã kết.
use super::*;
use crate::chuong::{la_tg, CH, QUYEN, SO};
use crate::da::{self, rgb, K};
use crate::dinh::{eo, hien, Canh, Man};

/// ai nói, tên hiện ra (rỗng thì lấy tên mặc định), lời
pub struct Loi { pub ai: &'static str, pub ten: &'static str, pub loi: &'static str }
const PHAN: [&str; 3] = ["mo", "boss", "ra"];
/// bản lời đang dùng: bit 0 đủ mười lá cờ, bit 1 truyện chính đã kết. Chốt lúc mở đoạn truyện để đang đọc không bị đổi
pub static BAN: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
type Sach = Vec<[Vec<Loi>; 3]>;
fn sach() -> &'static Sach { static S: std::sync::OnceLock<[Sach; 4]> = std::sync::OnceLock::new(); &S.get_or_init(|| [0, 1, 2, 3].map(doc))[BAN.load(std::sync::atomic::Ordering::Relaxed) as usize & 3] }
fn doc(ban: u8) -> Sach {
    { let mut v: Sach = (0..muoico::HET).map(|_| [vec![], vec![], vec![]]).collect(); let mut cho = (0usize, 0usize);
        for l in include_str!("../assets/truyen.txt").lines() { if let Some(h) = l.strip_prefix("# ") { let mut p = h.split(' '); cho = (p.next().and_then(|n| n.parse::<usize>().ok()).unwrap_or(1) - 1, p.next().and_then(|k| PHAN.iter().position(|x| *x == k)).unwrap_or(0)); }
            else if let Some((a, b)) = l.split_once('|') { let a = match a.as_bytes().first() { Some(b'+') if ban & 1 == 0 => continue, Some(b'<') if ban & 2 != 0 => continue, Some(b'>') if ban & 2 == 0 => continue, Some(b'+' | b'<' | b'>') => &a[1..], _ => a }; let (ai, ten) = a.split_once(':').unwrap_or((a, "")); if let Some(c) = v.get_mut(cho.0) { c[cho.1].push(Loi { ai, ten, loi: b }); } } } v }
}
/// lời thoại của chương i (từ 0), phần 0 mở chương, 1 gặp boss, 2 sau trận
pub fn doan(i: usize, phan: usize) -> &'static [Loi] { sach().get(i).map_or(&[], |c| &c[phan.min(2)]) }
/// dáng Mặc Lân khi máy không chạy được tranh boss
pub fn mac_lan(f: &mut Fish) { f.k = "chep".into(); f.g = Some(crate::fx::demo_gene("chep", 5, "scale", "", 265.0)); f.id = "maclan".into(); }
/// con cá đen nhỏ (Mặc Lân lúc chưa ngã, và lúc về nhà)
fn tieu_mac() -> Fish { let mut f = Fish::new("chep"); f.g = Some(crate::fx::demo_gene("chep", 1, "scale", "k", 250.0)); f.id = "tieumac".into(); f }
/// nền của đoạn truyện i
fn nen_cua(i: usize) -> (&'static str, f32, f32) { if i < SO { CH[i].nen } else { muoico::nen(i) } }
/// phe đứng bên phải
fn doi_dien(ai: &str) -> bool { matches!(ai, "boss" | "mac" | "cua" | "ho") }

impl App {
    /// đệ tử mạnh nhất, con cá nói chuyện trong truyện
    pub fn ca_chinh(&self) -> Option<&Fish> { self.st.fish.iter().max_by(|a, b| a.cp().partial_cmp(&b.cp()).unwrap_or(std::cmp::Ordering::Equal)) }
    fn thay(&self, s: &str) -> String { let ta = self.ca_chinh().map_or("Cá nhỏ", |f| f.n.as_str()); s.replace("{ta}", ta).replace("{tong}", &self.st.ten_tong()) }
    fn ten_vai(&self, l: &Loi, i: usize) -> String { if !l.ten.is_empty() { return l.ten.into(); } match l.ai { "rua" => "Lão Rùa".into(), "ha" => "Tiểu Hà".into(), "su" => "Sư phụ".into(), "mac" => "Mặc Lân".into(), "ta" => self.ca_chinh().map_or("Cá nhỏ".into(), |f| f.n.clone()), "boss" if i >= SO => muoico::VD[(i - SO).clamp(1, 10) - 1].chu.into(), "boss" => MP[i].boss.into(), "cua" => MP[0].boss.into(), "ho" => MP[12].boss.into(), _ => String::new() } }
    /// mở một đoạn truyện
    pub fn ke_truyen(&mut self, i: usize, phan: usize, xem_lai: bool) { self.ban_loi(); self.panel = Panel::None; self.back.clear(); self.man = Some(Man { k: Canh::Tr { i, phan, cau: 0, lai: xem_lai }, t: 0.0, ra: 0.0 }); self.tr_bo = false; sfx("magic"); }
    /// chọn bản lời theo tiến độ hiện tại
    pub fn ban_loi(&self) { BAN.store((self.st.co_n() >= 10) as u8 | (self.st.het_truyen() as u8) << 1, std::sync::atomic::Ordering::Relaxed); }
    /// chạm trong màn hội thoại: đang gõ chữ thì hiện hết, hiện hết rồi thì sang câu
    pub fn tr_cham(&mut self, p: Vec2) {
        let (w, _) = (self.g.lw, self.g.lh); let Some(m) = self.man.as_mut() else { return }; let Canh::Tr { i, phan, cau, .. } = m.k else { return }; let dau = phan == 0 && cau == 0 && m.t < TIT;
        if p.y < 74.0 && p.x > w - 118.0 { m.ra = 0.01; self.tr_bo = true; sfx("tap"); return; } let d = doan(i, phan); if dau { m.t = TIT; return; } let l = d[cau].loi.chars().count() as f32; let t = m.t - if phan == 0 && cau == 0 { TIT } else { 0.0 };
        if t * GO < l { m.t += l / GO; } else if cau + 1 < d.len() { if let Canh::Tr { cau, .. } = &mut m.k { *cau += 1; } m.t = 0.0; sfx("tap"); } else { m.ra = 0.01; sfx("bloom"); }
    }
    /// đọc xong một đoạn
    pub fn tr_xong(&mut self, i: usize, phan: usize, lai: bool) {
        if i >= SO { self.man = None; self.co_xong(i, lai); return; }
        if lai { self.man = None; if phan < 2 && i < self.st.ch as usize && !self.tr_bo { self.ke_truyen(i, phan + 1, true); } else { self.open(Panel::Ht); } return; } self.man = None;
        match phan { 0 => { self.st.ch_mo(); self.ch_t = 0.0; let q = self.st.ch_kiem(); self.st.save(); if let Some(m) = q { self.say(m); } else { self.say(format!("Chương {}: {}", i + 1, CH[i].dan)); } self.toast.1 = 4.5; }
            1 => self.start_boss(i),
            _ => { let q = self.st.ch_nhan(); self.st.save(); if !q.is_empty() { self.man = Some(Man { k: Canh::Vay { i }, t: 0.0, ra: 0.0 }); self.qua = q; } } }
    }
    /// nền của một chương, dùng cho màn thoại và trang hành trình
    pub fn nen_chuong(&self, i: usize, x: f32, y: f32, w: f32, h: f32) { let (bg, d, r) = nen_cua(i); self.g.nen(x, y, w, h, self.t, bg, d, r); }
    /// đồ bày riêng của từng vùng, vẽ sau nền; day: chỗ chân cảnh
    pub fn canh_chuong(&self, i: usize, x: f32, y: f32, w: f32, h: f32, day: f32, k: f32) {
        if i >= SO { self.canh_co(i, x, y, w, h, day, k); return; } let g = &self.g; let t = self.t; let c = |r: f32, gg: f32, b: f32, a: f32| Color::new(r, gg, b, a); let cx = x + w / 2.0;
        match i {
            1 => { for j in 0..5 { let z = j as f32; g.fx_suong(x + w * (0.1 + 0.2 * z), day - 30.0 * k + (t * 0.6 + z).sin() * 8.0, 90.0 * k, 46.0 * k, c(0.05, 0.07, 0.05, 0.55)); } }
            2 => { for j in 0..9 { let z = j as f32; g.fx_kelp(x + w * (0.05 + 0.115 * z), day + 16.0 * k, (120.0 + 50.0 * (z * 1.7).sin()) * k, 12.0 * k, t + z, rgb(0x1f6a4a), rgb(0x9af0a0)); } }
            3 | 19 => { for j in 0..6 { let z = j as f32; g.fx_suong(x + w * (z * 0.19 + 0.04), day - (20.0 + 30.0 * (z * 2.1).sin().abs()) * k, 100.0 * k, 60.0 * k, c(0.62, 0.05, 0.10, 0.30)); } }
            4 => { g.tranh("d_cung", x + w * 0.70, day - 60.0 * k, 0.85 * k, 0.0, 1.0, c(0.85, 0.78, 1.0, 0.75)); for j in 0..7 { let z = j as f32; g.fx_suong(x + w * ((z * 0.17 + t * 0.008).fract() * 1.2 - 0.1), day - (20.0 + 26.0 * z) * k, 130.0 * k, 40.0 * k, c(0.86, 0.84, 0.96, 0.30)); } }
            5 => { for j in 0..8 { let z = j as f32; let p = x + w * (0.03 + 0.135 * z); let hh = (60.0 + 46.0 * (z * 1.9).sin().abs()) * k; let b = 15.0 * k; let yy = day + 14.0 * k; g.tri(vec2(p - b, yy), vec2(p + 4.0, yy - hh), vec2(p + b, yy), c(0.62, 0.86, 1.0, 0.85)); g.tri(vec2(p + 2.0, yy), vec2(p + 4.0, yy - hh), vec2(p + b, yy), c(0.30, 0.55, 0.85, 0.85)); } for j in 0..14 { let z = j as f32; g.fx_star(x + w * (z * 0.618).fract(), y + h * ((z * 0.37 + t * 0.04).fract()), 7.0, c(0.9, 1.0, 1.0, 0.8)); } }
            6 => { for j in 0..6 { let z = j as f32; let (p, yy) = (x + w * (0.07 + 0.172 * z), day - 6.0 * k + 12.0 * k * (z * 1.3).sin()); g.fx_rock(p, yy - 16.0 * k, 15.0 * k, 25.0 * k, rgb(0x6a7680), rgb(0x5a8a6a), z * 3.1); g.fx_quang(p, yy - 46.0 * k, 26.0 * k, c(0.35, 1.0, 0.8, 0.30 + 0.12 * (t * 2.0 + z).sin())); } }
            7 => { let n = (t * 1.3).floor(); let q = (t * 1.3).fract(); if q < 0.35 { let a = x + w * (n * 0.618).fract(); g.fx_bolt(vec2(a, y), vec2(a + 30.0 * (n * 2.3).sin(), day), 22.0 * k, c(0.8, 0.85, 1.0, 1.0), n % 40.0, 1.0 - q / 0.35); if self.st.chop == 0 { g.rect(x, y, w, h, c(0.8, 0.85, 1.0, 0.10 * (1.0 - q / 0.35))); } } for j in 0..5 { let z = j as f32; g.fx_cloud(x + w * (0.1 + 0.2 * z), y + 40.0 * k, 90.0 * k, 34.0 * k, rgb(0x2a3050), rgb(0x8a9ad0), if q < 0.2 { 0.8 } else { 0.1 }, z * 3.0); } }
            8 => { g.fx_quang(cx, y + h * 0.3, 190.0 * k, c(1.0, 0.75, 0.3, 0.35)); g.tranh("d_ruong", x + w * 0.16, day + 8.0 * k, 0.8 * k, 0.0, 1.0, WHITE); g.tranh("d_ruong", x + w * 0.88, day + 14.0 * k, 0.7 * k, 0.0, -1.0, WHITE); }
            9 | 24 => { let q = if i == 24 { c(1.0, 0.86, 0.55, 0.9) } else { WHITE }; g.quai("mon", cx, day + 4.0 * k, 1.05 * k, 1.0, 0.0, 0.0, 0.0, 0.0, q); g.fx_quang(cx, day - 250.0 * k, 90.0 * k, c(1.0, 0.92, 0.6, 0.5)); if i == 24 { g.fx_vortex(cx, day - 6.0 * k, 190.0 * k, 0.34, c(1.0, 0.45, 0.25, 0.9), c(1.0, 0.9, 0.7, 1.0), 0.8); } }
            10 => { for j in 0..4 { let z = j as f32; g.ring(cx, day - 80.0 * k, (40.0 + 60.0 * ((t * 0.18 + z * 0.25).fract() * 4.0)) * k, 2.0, c(0.7, 0.85, 1.0, 0.30 * (1.0 - (t * 0.18 + z * 0.25).fract()))); } }
            12 => { g.tranh("d_tau", x + w * 0.20, day + 6.0 * k, 0.9 * k, (t * 0.7).sin() * 0.03, 1.0, WHITE); g.tranh("d_ruong", x + w * 0.86, day + 12.0 * k, 0.8 * k, 0.0, 1.0, WHITE); }
            14 => { for j in 0..5 { let z = j as f32; g.ell(x + w * (0.05 + 0.24 * z), day + 26.0 * k, 90.0 * k, 32.0 * k, 0.0, mix(rgb(0xe8b868), rgb(0xa8703a), (z * 0.37).fract())); } for j in 0..10 { let z = j as f32; g.fx_star(x + w * ((z * 0.31 + t * 0.09).fract()), day - 60.0 * k * (z * 0.61).fract(), 5.0, c(1.0, 0.85, 0.5, 0.7)); } }
            15 => { for j in 0..6 { let z = j as f32; g.fx_rock(x + w * (0.08 + 0.17 * z), day - 10.0 * k * z + (t + z).sin() * 4.0, 34.0 * k, 12.0 * k, rgb(0xb8b0c8), rgb(0x8ab08a), z * 2.0); } for j in 0..5 { let z = j as f32; g.fx_suong(x + w * (z * 0.24), day + 26.0 * k, 110.0 * k, 34.0 * k, c(1.0, 1.0, 1.0, 0.5)); } }
            17 => { g.nui_giua("m_dem", x + w * 0.24, y + h * 0.16, 1.2 * k, c(0.30, 0.34, 0.5, 0.6)); for j in 0..12 { let z = j as f32; g.fx_star(x + w * (z * 0.618).fract(), y + h * 0.4 * (z * 0.37).fract(), 9.0, c(0.8, 0.9, 1.0, 0.5 + 0.4 * (t * 1.4 + z).sin())); } }
            18 => { g.tranh("d_cung", x + w * 0.5, day - 26.0 * k, 0.95 * k, 0.0, 1.0, c(0.70, 0.66, 0.72, 0.9)); }
            20 => { for j in 0..5 { let z = j as f32; g.tranh("d_cay", x + w * (0.02 + 0.25 * z), day + 6.0 * k, (0.7 + 0.2 * (z * 1.7).sin()) * k, 0.0, if j % 2 == 0 { 1.0 } else { -1.0 }, WHITE); } }
            21 => { for j in 0..6 { let z = j as f32; g.fx_cloud(x + w * ((z * 0.21 + t * 0.012).fract() * 1.3 - 0.15), day - 10.0 * k + 12.0 * k * (z * 2.0).sin(), 110.0 * k, 40.0 * k, c(1.0, 0.97, 0.92, 0.95), WHITE, 0.0, z * 2.3); } }
            22 => { for j in 0..3 { let q = (t * 0.22 + j as f32 * 0.333).fract(); g.fx_ring(cx, day - 60.0 * k, 200.0 * k, 90.0 * k, c(0.6, 0.75, 1.0, 0.8), q); } }
            23 => { for j in 0..9 { let z = j as f32; let nh = ((t * 0.35 + z * 0.37).fract() * 14.0 - 13.0).max(0.0); let r = (13.0 + 7.0 * (z * 1.7).sin()) * k * (1.0 - nh).max(0.06); let (p, q) = (x + w * (0.08 + 0.84 * (z * 0.618).fract()), y + h * (0.10 + 0.42 * (z * 0.37).fract())); g.fx_quang(p, q, r * 3.0, c(1.0, 0.3, 0.8, 0.30)); g.fx_mat(p, q, r, rgb(0xff4ad0)); } }
            _ => {}
        }
    }
    /// một nhân vật; hien_: 1 đang nói (sáng, nhích lên), 0 đang nghe
    fn ve_vai(&self, ai: &str, i: usize, x: f32, day: f32, trai: bool, dn: f32) {
        let g = &self.g; let t = self.t; let lat = if trai { -1.0 } else { 1.0 }; let m = 0.62 + 0.38 * dn; let c = Color::new(m, m, m + (1.0 - m) * 0.25, 1.0); let y = day - 8.0 * dn;
        match ai {
            "ta" => { if let Some(f) = self.ca_chinh() { let ng = !f.hh.is_empty() && f.ng == 0; let yy = y - if ng { 102.0 } else { 96.0 } + (t * 1.4).sin() * 5.0; let rong = i == SO - 1; g.fx_quang(x, yy, 96.0, alpha(rk_color(f.rk()), 0.35 * m)); let lk = look(f); if ng { g.nguoi(&f.k, &lk, &nguoi::dang(f), x, yy, 82.0, -lat, t * 1.3, 0.0, 0.5 + 0.5 * dn, 0.0); } else { g.fish(&f.k, &lk, x, yy, 55.0, -lat, t * 1.4, 0.0, 0.55 + 0.45 * dn); } if rong { for j in 0..5 { let a = t * 0.9 + j as f32 * 1.2566; g.quai("lan", x + a.cos() * 78.0, yy + a.sin() * 30.0, 0.42, 1.0, 0.0, 0.0, 0.0, 0.0, c); } } } }
            "mac" => { g.fx_quang(x, y - 130.0, 150.0, Color::new(0.45, 0.25, 0.95, 0.30 * m)); if i >= 21 || i == 17 { g.quai("giao", x + 16.0, y - 4.0, 1.02, lat, t * 0.7, 0.0, 0.0, 0.72, Color::new(0.75, 0.6, 1.0, 0.50 * m)); } g.quai("mac", x + 4.0, y, 1.08, lat, t, 0.0, 0.0, 0.0, c); }
            "rua" | "ha" | "su" => { let k = match ai { "rua" => 1.10, "ha" => 1.04, _ => 1.10 }; g.quai(ai, x, y, k, lat, t, 0.0, 0.0, 0.0, c); }
            "cua" | "ho" => { let (_, h, _, _) = quai::co(ai); g.quai(ai, x, y, (190.0 / h.max(1.0)).min(0.72), lat, t, 0.0, 0.0, 0.0, c); }
            _ if i >= SO => { let j = (i - SO).clamp(1, 10) - 1; let (f, lk) = muoico::chu(j); let c = hex(WD[j].2); let yy = y - 104.0 + (t * 1.2).sin() * 6.0; g.fx_quang(x, yy, 150.0, alpha(c, 0.38 * m)); g.fx_aura(x, yy, 128.0, alpha(c, 0.45 * m), WHITE, 5, 1.0); g.fish(&f.k, &lk, x, yy, 60.0, -lat, t * 1.3, 0.0, 0.5 + 0.5 * dn); }
            _ => { let sp = CH[i].sp; let (w, h, _, _) = quai::co(sp); let k = (276.0 / w.max(1.0)).min(310.0 / h.max(1.0)); g.fx_quang(x, y - h * k * 0.5, 170.0, Color::new(1.0, 0.35, 0.25, 0.22 * m)); g.quai(sp, x, y, k, lat, t, 0.0, 0.0, 0.0, c); }
        }
    }
    pub fn tr_ve(&self, i: usize, phan: usize, cau: usize, t0: f32, ra: f32) {
        let g = &self.g; let (w, h) = (g.lw, g.lh); let tt = self.t; let d = doan(i, phan); let Some(l) = d.get(cau) else { return }; let tua = phan == 0; let t = t0 - if tua && cau == 0 { TIT } else { 0.0 };
        let hop = 178.0; let day = h - hop - 46.0; self.nen_chuong(i, 0.0, 0.0, w, h); self.canh_chuong(i, 0.0, 0.0, w, h, day, 1.0);
        // ai đang đứng ở hai bên: người nói gần nhất của mỗi phe tính tới câu này
        let mut tr = ""; let mut ph = if phan == 0 { "" } else { "boss" }; for q in &d[..=cau] { if q.ai == "ke" { continue; } if doi_dien(q.ai) { ph = q.ai; } else { tr = q.ai; } }
        if i == 22 && ph == "boss" { ph = "mac"; } let noi_ph = doi_dien(l.ai); let noi_tr = l.ai != "ke" && !noi_ph; let v = eo(hien(t0, 0.0, 0.3));
        if i == 4 && phan == 1 && cau <= 2 { let f = tieu_mac(); g.fx_quang(w * 0.66, day - 40.0, 90.0, Color::new(0.8, 0.85, 1.0, 0.4)); g.fish("chep", &look(&f), w * 0.66, day - 40.0 + (tt * 1.6).sin() * 3.0, 24.0, -1.0, tt * 1.8, 0.0, 1.0); if cau < 2 || cau == 2 { self.ve_vai("su", i, w * 0.27, day, true, 1.0); } ph = ""; tr = ""; }
        if i == 24 && phan == 2 && cau >= 6 { let f = tieu_mac(); g.fish("chep", &look(&f), w * 0.72 + (tt * 0.8).sin() * 26.0, day - 150.0 + (tt * 1.3).cos() * 10.0, 21.0, if (tt * 0.8).cos() > 0.0 { 1.0 } else { -1.0 }, tt * 1.8, 0.0, 1.0); }
        if i == 23 && phan == 2 { if BAN.load(std::sync::atomic::Ordering::Relaxed) & 1 != 0 { for j in 0..10 { let z = j as f32; let c = hex(WD[j].2); let (px, py) = (w * (0.0 + 0.098 * z), day - 262.0 - 22.0 * (z * 2.1).sin()); g.fx_quang(px + 22.0, py - 40.0, 34.0, alpha(c, 0.5)); g.co_bay(px, py, 0.60, tt + z, c, true, 1.0); } } for (j, s) in ["ran", "muc", "huyet", "than", "phuong", "co"].iter().enumerate() { let z = j as f32; let (sw, sh, _, _) = quai::co(s); let k = (90.0 / sw).min(98.0 / sh); let (px, py) = (w * (0.13 + 0.15 * z), day - 176.0 - 26.0 * (z * 1.7).sin()); g.fx_quang(px, py - 40.0, 70.0, Color::new(1.0, 0.85, 0.5, 0.55)); g.quai(s, px, py, k, if j < 3 { -1.0 } else { 1.0 }, tt + z, 0.0, 0.0, 0.0, Color::new(0.92, 0.88, 0.85, 1.0)); } }
        let an = i == 24 && phan == 2; if !ph.is_empty() && !(an && ph == "boss") { let dx = if noi_ph && cau > 0 && !doi_dien(d[cau - 1].ai) { (1.0 - v) * 12.0 } else { 0.0 }; self.ve_vai(ph, i, w * 0.69 + dx, day, false, if noi_ph { 1.0 } else { 0.0 }); } if !tr.is_empty() { let dx = if noi_tr { (1.0 - v) * -12.0 } else { 0.0 }; self.ve_vai(tr, i, w * 0.28 + dx, day, true, if noi_tr { 1.0 } else { 0.0 }); }
        { let q = nen_cua(i); g.nen_truoc(0.0, 0.0, w, h, tt, q.0, q.1, q.2); }
        // hộp lời
        let (bx, by, bw) = (12.0, h - hop - 18.0, w - 24.0); let ke = l.ai == "ke"; g.hop(bx, by, bw, hop, if ke { da::THE } else { da::VANG }, Color::new(0.09, 0.19, 0.22, 0.95), Color::new(0.03, 0.07, 0.09, 0.97));
        let ten = self.ten_vai(l, i); if !ke { let z = 16.5; let tw = g.ttw(&ten, z) + 34.0; let nx = if noi_ph { bx + bw - tw - 14.0 } else { bx + 14.0 }; let (a, b) = if noi_ph { (rgb(0x8a3a34), rgb(0x451a1c)) } else { (rgb(0x7a5e28), rgb(0x3f3016)) }; g.hop(nx, by - 17.0, tw, 32.0, da::VANG, a, b); g.title_text(&ten, nx + 17.0, by + 4.5, z, rgb(0xfbe3a6)); }
        let s = self.thay(l.loi); let z = 17.0; let ls = g.wrap(&s, z, bw - 40.0); let mut con = if t0 >= 90.0 { usize::MAX } else { (t.max(0.0) * GO) as usize }; let y0 = by + if ke { 40.0 } else { 46.0 }; let het = con >= s.chars().count();
        for (j, q) in ls.iter().enumerate() { if con == 0 { break; } let n = q.chars().count(); let p: String = if con >= n { q.clone() } else { q.chars().take(con).collect() }; con = con.saturating_sub(n + 1); let c = if ke { rgb(0xc8dcd8) } else { INK }; if ke { g.text(&p, w / 2.0 - g.tw(q, z) / 2.0, y0 + j as f32 * 25.0, z, c); } else { g.text(&p, bx + 20.0, y0 + j as f32 * 25.0, z, c); } }
        if het { let n = (tt * 4.0).sin() * 2.0; g.bt_xoay("u_toi", bx + bw - 22.0, by + hop - 18.0 + n, 17.0, 0.9, std::f32::consts::FRAC_PI_2, 1.0); } for j in 0..d.len() { let on = j <= cau; g.hop(bx + 16.0 + j as f32 * 9.0, by + hop - 21.0, 7.0, 7.0, da::DAY, if on { rgb(0xf3cb6b) } else { rgb(0x2a4148) }, if on { rgb(0xb27a28) } else { rgb(0x1a2a2f) }); }
        // đầu trang: tên chương, nút bỏ qua
        let nh = if i >= SO { "Đế Bá Điện".to_string() } else { format!("Chương {}", i + 1) }; let tw = g.tw(&nh, 13.0) + 26.0; g.hop(12.0, 26.0, tw, 28.0, da::VIEN, alpha(rgb(0x24454d), 0.8), alpha(rgb(0x0d1c20), 0.8)); g.text(&nh, 25.0, 45.0, 13.0, INK); g.nut_ve(w - 104.0, 22.0, 92.0, 36.0, "Bỏ qua", K::Toi, false); note_btn(w - 104.0, 22.0, 92.0, 36.0, "Bỏ qua", false);
        // tựa chương
        if tua && cau == 0 && t0 < TIT + 0.45 { let q = 1.0 - hien(t0, TIT, 0.45); let a = q * hien(t0, 0.15, 0.5); g.rect(0.0, 0.0, w, h, Color::new(0.01, 0.04, 0.05, 0.86 * q)); let (cx, cy) = (w / 2.0, h * 0.40); let e = eo(hien(t0, 0.1, 0.7)); if i >= SO { self.tua_co(i, cx, cy, e, a, w); } else { g.fx_star(cx, cy - 74.0, 190.0 * e, Color::new(1.0, 0.8, 0.4, 0.5 * a)); g.bt("t_hanh", cx, cy - 74.0, 92.0 * e, a, 0.0);
            let k = chuong::quyen(i); g.text_c(&format!("Quyển {} · {}", k + 1, QUYEN[k].0), cx, cy, 14.0, alpha(DIM, a)); self.otxt(&format!("CHƯƠNG {}", i + 1), cx, cy + 38.0, 26.0, w - 60.0, Color::new(1.0, 0.93, 0.72, a)); self.otxt(CH[i].t, cx, cy + 84.0 + (1.0 - e) * 16.0, 40.0, w - 36.0, Color::new(1.0, 0.80, 0.36, a)); g.text_c(MP[i].n, cx, cy + 116.0, 15.0, alpha(INK, a)); } }
        let den = ((1.0 - hien(t0, 0.0, 0.3)) * if cau == 0 { 1.0 } else { 0.0 }).max(hien(ra, 0.0, 0.38)); if den > 0.0 { g.rect(0.0, 0.0, w, h, Color::new(0.01, 0.04, 0.05, den)); }
    }
    /// vảy đen vỡ ra, hiện vảy vàng, rồi liệt kê quà
    pub fn vay_ve(&self, i: usize, t: f32, ra: f32) {
        let g = &self.g; let (w, h) = (g.lw, g.lh); let tt = self.t; let gl: f32 = if self.st.chop > 0 { 0.3 } else { 1.0 }; self.nen_chuong(i, 0.0, 0.0, w, h); g.rect(0.0, 0.0, w, h, Color::new(0.0, 0.02, 0.04, 0.62)); let (cx, cy) = (w / 2.0, h * 0.30); let cuoi = i == SO - 1;
        let no = hien(t, 1.25, 0.25); let e = eo(hien(t, 1.25, 0.6)); let rung = if t < 1.25 { (t * 60.0).sin() * 5.0 * (t / 1.25).powi(2) } else { 0.0 };
        if no <= 0.0 { let k = 1.5 + 0.25 * (t / 1.25); g.fx_quang(cx, cy, 150.0, Color::new(0.5, 0.25, 1.0, 0.45)); g.quai("landen", cx + rung, cy, k, 1.0, 0.0, 0.0, (t - 0.9).max(0.0) * 1.6, 0.0, WHITE); let n = ((t / 1.25) * 5.0) as usize; for j in 0..n { let a = j as f32 * 1.26 + 0.4; g.fx_bolt(vec2(cx, cy), vec2(cx + a.cos() * 62.0, cy + a.sin() * 66.0), 9.0, Color::new(1.0, 0.85, 0.45, 1.0), j as f32 * 5.0, 0.9); } }
        else { for j in 0..16 { let a = j as f32 * 0.3927 + tt * 0.12; g.fx_beam(vec2(cx, cy), vec2(cx, cy) + vec2(a.cos(), a.sin()) * h * 0.42, 14.0 + 8.0 * (j % 3) as f32, Color::new(1.0, 0.84, 0.45, 0.30 * e), 1.0, 0.0); } g.fx_circle(cx, cy, 128.0 * e, 1.0, Color::new(1.0, 0.86, 0.5, 0.7)); g.fx_star(cx, cy, 250.0 * e, Color::new(1.0, 0.85, 0.5, 0.75)); g.quai("lan", cx, cy + (tt * 1.6).sin() * 4.0, 1.7 * (0.6 + 0.4 * e), 1.0, 0.0, 0.0, 1.0 - no, 0.0, WHITE);
            for j in 0..10 { let z = j as f32; let q = ((t - 1.25) * 0.9 + z * 0.1).min(1.4); let a = z * 0.628 + 0.3; let r = 200.0 * eo(q.min(1.0)); g.fx_star(cx + a.cos() * r, cy + a.sin() * r * 0.9, 20.0 * (1.4 - q).max(0.0), Color::new(1.0, 0.9, 0.6, 1.0)); }
            let a = hien(t, 1.7, 0.4); self.otxt(&format!("VẢY RỒNG THỨ {}", i + 1), cx, cy + 118.0, 30.0, w - 40.0, Color::new(1.0, 0.86, 0.45, a)); g.text_c(&format!("Cả đàn thêm 2% sức mạnh và máu, tổng cộng {}%", 2 * (i + 1)), cx, cy + 144.0, 14.5, alpha(INK, a));
            // quà
            let y0 = cy + 166.0; for (j, (b, s)) in self.qua.iter().enumerate() { let a = eo(hien(t, 2.0 + 0.16 * j as f32, 0.35)); if a <= 0.0 { continue; } let y = y0 + j as f32 * 45.0; let dx = (1.0 - a) * 40.0; g.hop(34.0 + dx, y, w - 68.0, 40.0, da::THE, alpha(rgb(0x24454d), 0.95 * a), alpha(rgb(0x10262b), 0.95 * a)); g.bt(b, 60.0 + dx, y + 20.0, 33.0, a, 0.0); g.text_vua(s, 84.0 + dx, y + 20.0, 15.0, w - 68.0 - 62.0, 0.0, alpha(INK, a)); }
            let a = hien(t, 2.6, 0.4); if a > 0.0 { let y = h - 124.0; let (tr, ph) = if cuoi { ("Về tông môn", "Xem Long Lân Đồ") } else { ("Để sau", "Sang chương mới") }; let bw = (w - 52.0) / 2.0; g.nut_ve(20.0, y, bw, 50.0, tr, K::Xanh, false); note_btn(20.0, y, bw, 50.0, tr, false); g.nut_ve(32.0 + bw, y, bw, 50.0, ph, K::Vang, false); note_btn(32.0 + bw, y, bw, 50.0, ph, false); let s = if cuoi { "Hết truyện chính. Vạn Tông Bảng và boss thế giới vẫn chờ bạn.".to_string() } else if la_tg(i) { format!("Cổng {} đã mở. Vượt thiên kiếp là phi thăng.", QUYEN[(chuong::quyen(i) + 1).min(3)].0) } else { format!("Kế tiếp: {}", CH[(i + 1).min(SO - 1)].dan) }; for (j, l) in g.wrap(&s, 13.5, w - 60.0).iter().enumerate() { g.text_c(l, cx, y - 28.0 + j as f32 * 18.0, 13.5, alpha(GOLD, a)); } }
        }
        if t > 1.2 && t < 1.6 { g.rect(0.0, 0.0, w, h, Color::new(1.0, 0.95, 0.8, (1.6 - t) * 1.8 * gl)); } if ra > 0.0 { g.rect(0.0, 0.0, w, h, Color::new(0.02, 0.08, 0.10, hien(ra, 0.0, 0.38))); }
    }
    pub fn vay_cham(&mut self, p: Vec2) { let (w, h) = (self.g.lw, self.g.lh); let Some(m) = self.man.as_mut() else { return }; if m.t < 2.6 { m.t = m.t.max(3.0); return; } let y = h - 124.0; if p.y < y - 6.0 || p.y > y + 56.0 { return; } self.vay_moi = p.x > w / 2.0; m.ra = 0.01; sfx("tap"); }
}
/// tựa chương hiện bao lâu; tốc độ gõ chữ mỗi giây
pub const TIT: f32 = 2.4;
pub const GO: f32 = 46.0;

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn loi_hop_le() { // người nói đều có dáng và tên, câu không quá dài để vừa hộp, không sót dấu thay tên lạ
        let mut n = 0; for ban in 0..4u8 { for (i, c) in doc(ban).iter().enumerate() { for q in c { for l in q { n += 1; assert!(["ke", "rua", "ha", "su", "mac", "ta", "boss", "cua", "ho"].contains(&l.ai), "chương {}: người lạ {}", i + 1, l.ai); assert!(l.loi.chars().count() <= 112, "chương {}: câu dài {}", i + 1, l.loi); let s = l.loi.replace("{ta}", "").replace("{tong}", ""); assert!(!s.contains('{') && !s.contains('|')); if ["rua", "ha", "su", "mac"].contains(&l.ai) { assert!(quai::o(l.ai).is_some()); } } } } } assert!(n > 1200);
    }
}
