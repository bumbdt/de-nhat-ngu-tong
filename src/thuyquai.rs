// Thủy quái xông vào bể. Khí đen của vảy đen tụ thành hắc ảnh của một boss đã gặp, chui ra từ xoáy nước; cả đàn vào đội hình, thay nhau đánh bằng chiêu đúng hệ.
// Người chơi chạm để góp sát thương và đầy thanh hợp lực, đầy thì cả đàn cùng lao vào. Hạ được thì đòi lại gấp đôi số linh thạch bị cướp, không kịp thì nó ôm chạy.
use super::*;
use crate::hinh::Dat;
use std::f32::consts::PI;

pub const VAO: f32 = 2.4; pub const HET: f32 = 26.0; const CHET: f32 = 2.6; const CHAY: f32 = 1.7; const LAO: f32 = 1.15;
/// một con ra chiêu bớt bấy nhiêu phần máu, một cú chạm, một lần cả đàn lao vào
const DAM: (f32, f32, f32) = (0.027, 0.0075, 0.22);
/// đòn bay: từ con cá tới thủy quái
pub struct Dan { pub a: Vec2, pub t: f32, pub d: f32, pub el: usize, pub sat: f32, pub sd: f32, pub so: String, pub trung: bool }
/// cử động của một con cá: 0 vừa ra chiêu, 1 bị hất văng
pub struct Dong { pub id: String, pub k: u8, pub t: f32 }
/// ph: 0 chui ra, 1 đánh nhau, 2 tan biến, 3 bỏ chạy. d: 1 đứng bên phải bể, -1 bên trái
pub struct Mon { pub tk: String, pub sp: &'static str, pub n: String, pub d: f32, pub ph: u8, pub t: f32, pub hp: f32, pub hv: f32, pub hit: f32, pub lao: f32, pub hl: f32, pub xong: f32, pub doi: Vec<String>, pub luot: usize, pub cd: f32, pub pd: f32, pub dan: Vec<Dan>, pub dong: Vec<Dong>, pub lay: f64, pub loi: String, pub rung: f32, pub cham: u32, pub no: Vec<(Vec2, f32, usize, f32)>, /* đại trận trợ lực: đòn của đàn đau gấp mấy */ pub x: f32 }
fn kep(q: f32) -> f32 { q.clamp(0.0, 1.0) }
fn ra(q: f32) -> f32 { 1.0 - (1.0 - kep(q)).powi(3) }
fn nay(q: f32) -> f32 { let u = kep(q) - 1.0; 1.0 + 2.70158 * u * u * u + 1.70158 * u * u }
fn rf(a: f32, b: f32) -> f32 { a + (b - a) * r() as f32 }
impl Mon {
    pub fn moi(tk: &str, i: usize, d: f32, doi: Vec<String>) -> Mon { Mon { tk: tk.into(), sp: crate::chuong::CH[i].sp, n: format!("Hắc ảnh {}", MP[i].boss), d, ph: 0, t: 0.0, hp: 1.0, hv: 1.0, hit: 0.0, lao: 0.0, hl: 0.0, xong: -1.0, doi, luot: 0, cd: 0.4, pd: 3.0, dan: vec![], dong: vec![], lay: 0.0, loi: String::new(), rung: 0.0, cham: 0, no: vec![], x: 1.0 } }
    /// giữa thân thủy quái
    pub fn giua(&self, o: Rect) -> Vec2 { vec2(o.x + o.w * (0.5 + 0.25 * self.d), o.y + o.h * 0.44) }
    /// chỗ đứng của con thứ j trong đội hình, theo phần của bể
    pub fn cho(&self, j: usize) -> Vec2 { let n = self.doi.len().max(1); let cot = j / 4; let hang = (n - cot * 4).min(4); let r = (j % 4) as f32 - (hang as f32 - 1.0) / 2.0; vec2(0.5 - self.d * (0.08 + 0.145 * cot as f32 + 0.035 * r.abs()), 0.46 + r * 0.135) }
    pub fn cho_id(&self, id: &str) -> Option<Vec2> { if self.ph > 1 { return None; } self.doi.iter().position(|x| x == id).map(|j| self.cho(j)) }
    /// lệch chỗ vẽ của con cá: rướn tới khi ra chiêu, văng ra khi bị đánh, lao cả đàn
    pub fn lech(&self, id: &str, p: Vec2, o: Rect) -> Vec2 {
        let g = self.giua(o); let h = (g - p).normalize_or_zero(); let mut v = Vec2::ZERO; for d in &self.dong { if d.id == id { v += match d.k { 0 => h * 22.0 * (kep(d.t / 0.35) * PI).sin(), _ => -h * 74.0 * (kep(d.t / 0.75) * PI).sin().powf(0.7) + vec2(0.0, (d.t * 34.0).sin() * 5.0 * (1.0 - kep(d.t / 0.75))) }; } }
        if self.xong >= 0.0 { if let Some(j) = self.doi.iter().position(|x| x == id) { let q = kep((self.xong - 0.18 - j as f32 * 0.045) / 0.72); let e = if q < 0.45 { (q / 0.45).powi(2) } else { 1.0 - ra((q - 0.45) / 0.55) }; v += (g - p) * 0.90 * e; } } v
    }
    fn bot(&mut self, x: f32) { if self.ph == 1 { self.hp = (self.hp - x * self.x).max(0.0); self.hit = 0.22; } }
    /// người chơi chạm một cái
    pub fn vo(&mut self) -> bool { if self.ph != 1 { return false; } self.cham += 1; self.bot(DAM.1); if self.xong < 0.0 { self.hl = (self.hl + 0.07).min(1.0); } true }
    /// chạy dt giây. `dam(j)`: con thứ j ra chiêu, cho biết hành và số sát thương để hiện; `None` là con đó không đánh được. Trả về việc vừa xảy ra
    pub fn buoc(&mut self, dt: f32, o: Rect, cho: &dyn Fn(&str) -> Option<(Vec2, usize, String)>) -> Vec<Viec> {
        let mut v = vec![]; let t0 = self.t; self.t += dt; self.hit = (self.hit - dt).max(0.0); self.lao = (self.lao - dt * 1.6).max(0.0); self.rung = (self.rung - dt * 1.5).max(0.0); self.hv += (self.hp - self.hv) * (dt * 5.0).min(1.0); for d in self.dong.iter_mut() { d.t += dt; } self.dong.retain(|d| d.t < 0.8); for n in self.no.iter_mut() { n.1 += dt; } self.no.retain(|n| n.1 < 0.55); let g = self.giua(o);
        match self.ph {
            0 => { for (m, k) in [(0.0, Viec::Xoay), (0.95, Viec::Gam), (1.75, Viec::Doi)] { if t0 <= m && self.t > m { if m > 0.0 { self.rung = 1.0; } v.push(k); } } if self.t >= VAO { self.ph = 1; self.t = 0.0; } }
            1 => {
                let n = self.doi.len().max(1); self.cd -= dt;
                if self.xong >= 0.0 { let q = self.xong; self.xong += dt; if q < 0.52 && self.xong >= 0.52 { self.bot(DAM.2); self.rung = 1.0; self.no.push((g, 0.0, 3, 2.2)); v.push(Viec::Hop); } if self.xong > LAO { self.xong = -1.0; } }
                else if self.hl >= 1.0 { self.hl = 0.0; self.xong = 0.0; v.push(Viec::Goi); }
                else if self.cd <= 0.0 { for _ in 0..n { let j = self.luot % n; self.luot += 1; let Some(id) = self.doi.get(j).cloned() else { break }; if let Some((p, el, so)) = cho(&id) { let kh = r() < 0.12; self.dan.push(Dan { a: p, t: 0.0, d: 0.42, el, sat: DAM.0 * rf(0.85, 1.2) * if kh { 1.9 } else { 1.0 }, sd: rf(0.0, 40.0), so: if kh { format!("Bạo kích {}", so) } else { so }, trung: false }); self.dong.push(Dong { id, k: 0, t: 0.0 }); self.hl = (self.hl + 0.03).min(1.0); break; } } self.cd = (2.2 / n as f32).clamp(0.45, 1.6); }
                // đánh trả: quật một luồng nước, hai con đứng đầu văng ra, cướp linh thạch
                self.pd -= dt; if self.pd <= 0.0 && self.xong < 0.0 { self.pd = rf(3.2, 4.2); self.lao = 1.0; self.rung = self.rung.max(0.5); let mut k = vec![]; for _ in 0..2.min(n) { let j = (r() * n as f64) as usize % n; let id = self.doi[j].clone(); if !k.contains(&id) { self.dong.push(Dong { id: id.clone(), k: 1, t: -0.12 }); k.push(id); } } v.push(Viec::Danh(k)); }
                if self.hp <= 0.0 { self.ph = 2; self.t = 0.0; self.rung = 1.0; self.dan.clear(); v.push(Viec::Ha); } else if self.t >= HET && self.xong < 0.0 { self.ph = 3; self.t = 0.0; v.push(Viec::Chay); }
            }
            _ => if self.t >= if self.ph == 2 { CHET } else { CHAY } { v.push(Viec::Het); }
        }
        let mut sat = 0.0; for d in self.dan.iter_mut() { d.t += dt; if !d.trung && d.t >= d.d { d.trung = true; sat += d.sat; v.push(Viec::Trung(d.el, d.so.clone())); self.no.push((g + vec2(rf(-34.0, 34.0), rf(-30.0, 30.0)), 0.0, d.el, 1.0)); } } self.dan.retain(|d| !d.trung); if sat > 0.0 { self.bot(sat); if self.hp <= 0.0 && self.ph == 1 { self.ph = 2; self.t = 0.0; self.rung = 1.0; self.dan.clear(); v.push(Viec::Ha); } } v
    }
}
#[derive(Clone, Debug, PartialEq)] pub enum Viec { Xoay, Gam, Doi, Goi, Hop, Danh(Vec<String>), Trung(usize, String), Ha, Chay, Het }

impl State {
    /// hắc ảnh lần này là của boss nào: một trong các boss vừa gặp, chưa hạ boss nào thì là bóng con cua đầu tiên. Không lấy người nhà của cốt truyện
    pub fn mon_chon(&self) -> usize { let n = (self.ch as usize).min(24); if n == 0 { return 0; } let a = n.saturating_sub(6); let l: Vec<usize> = (a..n).filter(|i| !matches!(crate::chuong::CH[*i].sp, "mac" | "khu" | "quy")).collect(); if l.is_empty() { 0 } else { any(&l) } }
}
impl App {
    pub fn mon_vao(&mut self, tk: &str) {
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| { let f = &self.st.fish[i]; !away(f) && (self.don() || State::home(f) == tk) && f.bq == 0 }).collect(); l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap()); l.truncate(12); if l.is_empty() { return; }
        let tb: f32 = l.iter().map(|&i| self.st.fish[i].x).sum::<f32>() / l.len() as f32; let d = if tb < 0.5 { 1.0 } else { -1.0 }; let i = self.st.mon_chon(); let mut m = Mon::moi(tk, i, d, l.iter().map(|&i| self.st.fish[i].id.clone()).collect()); m.x = 1.0 + self.st.dt_quai() as f32; crate::nhatky::tin(format!("Thủy quái: {} vào bể, đội {} con", m.n, m.doi.len())); self.mon = Some(m); self.play = None;
    }
    pub fn mon_buoc(&mut self, dt: f32) {
        let Some(mut m) = self.mon.take() else { return }; let o = self.tank(); let ds: Vec<(String, Vec2, usize, String)> = self.st.fish.iter().filter(|f| m.doi.contains(&f.id) && f.ill.is_empty() && !away(f)).map(|f| { let b = f.bst(); (f.id.clone(), self.fish_pos(f), LE_KEYS.iter().position(|k| *k == f.le).unwrap_or(0), fmt_num((b[1].max(b[2]) * (0.9 + r() * 0.3)).round())) }).collect();
        let v = m.buoc(dt, o, &|id| ds.iter().find(|x| x.0 == id).map(|x| (x.1, x.2, x.3.clone()))); let g = m.giua(o); let o_day = m.tk == self.cur; let mut het = false;
        for x in v { match x {
            Viec::Xoay => sfx("gather"), Viec::Gam => { sfx("boom"); sfx("thunder"); } Viec::Doi => sfx("magic"), Viec::Goi => sfx("bloom"), Viec::Hop => { sfx("boom"); if o_day { self.burst(g.x, g.y, hex("#ffe08a"), 40, 320.0); self.pops.push(Pop { x: g.x, y: g.y - 70.0, s: "Cả đàn hợp lực!".into(), c: hex("#ffe08a"), t: 1.2 }); } }
            Viec::Trung(_, so) => { sfx("hit"); if o_day { self.pops.push(Pop { x: g.x + rf(-44.0, 44.0), y: g.y - rf(16.0, 60.0), s: format!("-{}", so), c: if so.starts_with('B') { hex("#ffd84a") } else { WHITE }, t: 0.8 }); } }
            Viec::Danh(k) => { sfx("drop"); let l = self.st.xu.min(5.0 + self.st.lv as f64).max(0.0).floor(); self.st.xu -= l; m.lay += l; for f in self.st.fish.iter_mut().filter(|f| k.contains(&f.id)) { f.joy = (f.joy - 4.0).max(0.0); } if l > 0.0 && o_day { self.pops.push(Pop { x: g.x, y: g.y - 84.0, s: format!("Cướp {} hạ thạch", fmt_num(l)), c: hex("#ff9f9f"), t: 1.3 }); } }
            Viec::Ha => { sfx("boom"); sfx("rare"); let tra = m.lay * 2.0; self.st.xu += tra; let s = self.st.mon_kill(&m.tk); m.loi = s; for f in self.st.fish.iter_mut().filter(|f| m.doi.contains(&f.id)) { f.ex = 5.0; f.joy = (f.joy + 8.0).min(100.0); f.tm += 1.0; } if o_day { self.burst(g.x, g.y, hex("#c08aff"), 60, 340.0); self.burst(g.x, g.y, hex("#ffe08a"), 40, 240.0); } self.st.save(); }
            Viec::Chay => { sfx("lose"); m.loi = if m.lay > 0.0 { format!("Thủy quái ôm {} hạ thạch chạy mất", fmt_num(m.lay)) } else { "Thủy quái đã bỏ đi".into() }; self.st.save(); }
            Viec::Het => het = true,
        } }
        if het { crate::nhatky::tin(format!("Thủy quái xong sau {} lần chạm: {}", m.cham, m.loi)); if !o_day || m.ph == 3 { let s = m.loi.clone(); self.say(s); } } else { self.mon = Some(m); }
    }
    /// chạm trong lúc có thủy quái: trúng nó hay không cũng là tiếp sức cho đàn
    pub fn mon_cham(&mut self, c: Vec2) -> bool { let o = self.tank(); let Some(m) = self.mon.as_mut() else { return false }; if m.tk != self.cur || m.ph != 1 { return m.tk == self.cur; } let g = m.giua(o); if m.vo() { sfx("tap"); let gan = c.distance(g) < 110.0; m.no.push((c, 0.12, if gan { 0 } else { 2 }, if gan { 0.8 } else { 0.5 })); } true }

    // ---------------- vẽ ----------------
    /// lớp sau đàn cá: bể tối lại, xoáy nước, thủy quái
    pub fn mon_sau(&self) {
        let Some(m) = &self.mon else { return }; if m.tk != self.cur || self.kp.is_some() { return; } let g = &self.g; let o = self.tank(); let t = self.t; let c = m.giua(o); let toi = match m.ph { 0 => ra(m.t / 0.8), 1 => 1.0, 2 => 1.0 - kep(m.t / 1.4), _ => 1.0 - kep((m.t - 0.6) / 1.0) };
        g.rect(o.x, o.y, o.w, o.h, Color::new(0.03, 0.0, 0.07, 0.50 * toi)); let nh = 0.55 + 0.45 * (t * 5.0).sin(); for (x, s) in [(o.x, 1.0f32), (o.x + o.w, -1.0)] { g.fx_beam(vec2(x, o.y + o.h * 0.5), vec2(x + s * 0.1, o.y + o.h * 0.5), 1.0, Color::new(0.0, 0.0, 0.0, 0.0), 0.0, 0.0); g.fx_quang(x, o.y + o.h * 0.45, o.h * 0.42, Color::new(0.95, 0.08, 0.14, 0.24 * nh * toi)); }
        let rg = vec2((t * 71.0).sin(), (t * 83.0).cos()) * m.rung * 7.0; let c = c + rg;
        // xoáy nước
        let mo = match m.ph { 0 => nay(m.t / 0.9), 1 => 1.0 - 0.55 * kep(m.t / 1.2), 2 => 0.45 * (1.0 - kep(m.t / 0.6)), _ => nay(m.t / 0.4) * (1.0 - kep((m.t - 1.1) / 0.5)) }; let tim_ = hex("#a05aff");
        if mo > 0.01 { let z = 330.0 * mo; g.fx_quang(c.x, c.y, z * 0.62, alpha(tim_, 0.55 * toi)); if crate::hinh::o("k_xoay").is_some() { g.chieu("k_xoay", Dat { g: -t * 1.6, ..Dat::moi(c, z, alpha(WHITE, 0.92 * toi), tim_) }); } else { g.fx_vortex(c.x, c.y, z * 0.5, 0.9, alpha(tim_, 0.9 * toi), hex("#e8d0ff"), 1.0); } }
        if m.ph == 0 && m.t > 0.2 { for j in 0..3 { let q = (t * 2.7 + j as f32 * 0.37).fract(); if q < 0.4 { let b = (t * 2.7 + j as f32 * 0.37).floor() + j as f32 * 7.0; let a = b * 2.4; let e = c + vec2(a.cos(), a.sin() * 0.8) * 190.0; g.fx_bolt(c, e, 20.0, tim_, b % 40.0, 1.0 - q / 0.4); } } }
        // thủy quái: chui ra là bóng đen, hiện dần; chết thì co lại rồi vỡ
        let (rw, rh) = (crate::quai::co(m.sp).0.max(1.0), crate::quai::co(m.sp).1.max(1.0)); let k0 = (o.w * 0.50 / rw).min(o.h * 0.34 / rh); let (k, am, bong) = match m.ph { 0 => { let u = kep((m.t - 0.75) / 0.75); (k0 * (0.12 + 0.88 * nay(u)), kep(u * 3.0), 1.0 - 0.55 * kep((m.t - 1.35) / 0.8)) } 1 => (k0, 1.0, 0.36), 2 => { let u = kep(m.t / 0.9); (k0 * (1.0 + 0.16 * u), 1.0 - kep((m.t - 0.35) / 0.6), 0.36 + 0.64 * u) } _ => { let u = kep((m.t - 0.35) / 0.8); (k0 * (1.0 - 0.9 * u * u), 1.0 - kep((u - 0.8) / 0.2), 0.36 + 0.6 * u) } };
        if am > 0.01 { let lao = (kep(m.lao) * PI).sin(); let chan = c.y + rh * k * 0.46; let x = c.x - m.d * lao * 26.0 + if m.hit > 0.0 { (t * 90.0).sin() * 4.0 } else { 0.0 }; let mau = Color::new(0.80, 0.58, 1.0, am); g.fx_quang(c.x, c.y, rw * k * 0.62, Color::new(0.62, 0.12, 0.95, 0.42 * am * toi)); g.fx_circle(c.x, chan, rw * k * 0.55, 0.24, Color::new(0.85, 0.2, 0.5, 0.65 * am)); g.quai(m.sp, x, chan, k, m.d, t * 1.15, lao, (m.hit / 0.22 * 0.20).min(1.0), bong, mau); for j in 0..7 { let z = j as f32; let u = (t * 0.35 + z * 0.143).fract(); g.fx_cloud(c.x + (z * 2.1).sin() * rw * k * 0.36, chan - u * rh * k * 0.9, 34.0 + 30.0 * u, 26.0 + 22.0 * u, Color::new(0.10, 0.02, 0.16, 0.42 * (u * PI).sin() * am), tim_, 0.25, z); } }
        if m.lao > 0.0 && m.ph == 1 { let u = 1.0 - m.lao; for j in 0..3 { let q = kep(u * 1.7 - j as f32 * 0.16); if q > 0.0 && q < 1.0 { g.fx_wave(c.x - m.d * (60.0 + 230.0 * q), c.y + 40.0, -m.d * 120.0, 74.0, hex("#7a3aff"), hex("#e0c8ff"), q); } } }
    }
    /// lớp trước đàn cá: đòn bay, chỗ trúng, thanh máu, chữ
    pub fn mon_truoc(&self) {
        let Some(m) = &self.mon else { return }; if m.tk != self.cur || self.kp.is_some() { return; } let g = &self.g; let o = self.tank(); let t = self.t; let c = m.giua(o); let cx = o.x + o.w / 2.0;
        for d in &m.dan { let q = kep(d.t / d.d); let e = q * q * (3.0 - 2.0 * q); let h = (c - d.a).normalize_or_zero(); let nn = vec2(-h.y, h.x); let p = d.a.lerp(c, e) + nn * (q * PI).sin() * 34.0 * (d.sd * 7.0).sin(); let (mc, loi) = vfx::el_c(d.el as u8); let duoi: Vec<Vec2> = (0..9).map(|j| { let b = (e - j as f32 * 0.045).max(0.0); let qq = (q - j as f32 * 0.05).max(0.0); d.a.lerp(c, b) + nn * (qq * PI).sin() * 34.0 * (d.sd * 7.0).sin() }).collect(); g.fx_trail(&duoi, 26.0, mc, loi); g.fx_quang(p.x, p.y, 58.0, alpha(mc, 0.75));
            let goc = h.y.atan2(h.x); let (ten, z, gg, lat) = match d.el { 0 => ("kiem", 96.0, goc - PI / 2.0, 1.0), 1 => ("la", 62.0, t * 9.0, 1.0), 2 => ("song", 66.0, 0.0, h.x.signum()), 3 => ("no", 62.0, t * 6.0, 1.0), _ => ("thienthach", 78.0, goc - PI / 4.0, 1.0) }; g.chieu(ten, Dat { g: gg, lat, ..Dat::moi(p, z, WHITE, mc) }); if crate::hinh::o(ten).is_none() { g.fx_star(p.x, p.y, 40.0, loi); } }
        for (p, u, el, z) in &m.no { let q = kep(u / 0.55); let (mc, loi) = vfx::el_c(*el as u8); g.fx_ring(p.x, p.y, 96.0 * z, 96.0 * z, mc, q); g.fx_star(p.x, p.y, 78.0 * z * (1.0 - q), alpha(loi, 0.8)); for j in 0..8 { let a = j as f32 * 0.785 + p.x; g.fx_star(p.x + a.cos() * 70.0 * z * ra(q), p.y + a.sin() * 70.0 * z * ra(q), 14.0 * z.sqrt() * (1.0 - q), mc); } }
        if m.xong >= 0.0 { let q = kep((m.xong - 0.50) / 0.55); if m.xong > 0.50 { g.chieu("no", Dat { tan: kep((q - 0.25) / 0.75), g: t, ..Dat::moi(c, 330.0 * (0.4 + 0.6 * ra(q * 2.0)), WHITE, hex("#ffb040")) }); g.fx_ring(c.x, c.y, 380.0, 380.0, hex("#ffe08a"), q); let f = (1.0 - q * 3.0).max(0.0); if f > 0.0 { g.rect(o.x, o.y, o.w, o.h, Color::new(1.0, 0.95, 0.8, 0.34 * f * if self.st.chop > 0 { 0.2 } else { 1.0 })); } } }
        match m.ph {
            0 => { let v = kep((m.t - 0.9) * 4.0) * kep((VAO - m.t) * 4.0); if v > 0.0 { let z = 38.0 * (1.9 - 0.9 * ra((m.t - 0.9) / 0.4)); let y = o.y + o.h * 0.17; g.hop(o.x - 20.0, y - 40.0, o.w + 40.0, 84.0, da::GACH + 0.0, Color::new(0.0, 0.0, 0.0, 0.0), BLACK); g.rect(o.x, y - 38.0, o.w, 78.0, Color::new(0.10, 0.0, 0.05, 0.62 * v)); g.rect(o.x, y - 38.0, o.w, 2.0, Color::new(1.0, 0.3, 0.35, 0.9 * v)); g.rect(o.x, y + 38.0, o.w, 2.0, Color::new(1.0, 0.3, 0.35, 0.9 * v)); self.otxt("THỦY QUÁI XÂM NHẬP", cx, y + 6.0, z, o.w - 30.0, Color::new(1.0, 0.42, 0.38, v)); self.otxt(&m.n, cx, y + 30.0, 17.0, o.w - 60.0, Color::new(1.0, 0.90, 0.78, v)); } }
            1 => {
                let y = o.y + 66.0; let w = (o.w - 60.0).min(330.0); let x = cx - w / 2.0; let v = kep(m.t * 4.0); g.hop(x - 10.0, y - 26.0, w + 20.0, 66.0, da::THE, alpha(rgb_(0x2a1238), 0.90 * v), alpha(rgb_(0x140a1e), 0.90 * v)); g.chu_noi(&m.n, cx, y - 8.0, 15.0, alpha(hex("#ffc8d0"), v)); let con = (HET - m.t).max(0.0); g.chu_noi(&format!("{}", con.ceil() as i32), x + w - 6.0, y - 8.0, 14.0, alpha(if con < 6.0 { hex("#ff8a7a") } else { hex("#e8dcf4") }, v));
                g.hop(x, y, w, 13.0, da::RANH, rgb_(0x100818), rgb_(0x22142e)); let hv = (w - 2.0) * m.hv; if hv > 6.0 { g.hop(x + 1.0, y + 1.0, hv, 11.0, da::DAY, hex("#fff0c0"), hex("#e0c080")); } let hp = (w - 2.0) * m.hp; if hp > 6.0 { g.hop(x + 1.0, y + 1.0, hp, 11.0, da::DAY, hex("#ff7a8a"), hex("#b8243c")); }
                let day = m.hl >= 1.0 || m.xong >= 0.0; let hl = if m.xong >= 0.0 { 1.0 } else { m.hl }; g.hop(x, y + 18.0, w, 10.0, da::RANH, rgb_(0x100818), rgb_(0x22142e)); let a = (w - 2.0) * hl; if a > 6.0 { g.hop(x + 1.0, y + 19.0, a, 8.0, da::DAY, mix(hex("#ffe28a"), WHITE, if day { 0.5 + 0.5 * (t * 12.0).sin() } else { 0.0 }), hex("#e09a2a")); }
                if m.xong < 0.0 { let q = 0.80 + 0.20 * (t * 6.0).sin(); g.chu_noi("Chạm liên tục để cả đàn hợp lực", cx, o.y + o.h - 24.0, 17.0, alpha(hex("#ffe9b0"), v * q)); } else { let u = m.xong / LAO; self.otxt("HỢP LỰC", cx, o.y + o.h * 0.20, 44.0 * nay(u * 4.0).max(0.2), o.w - 40.0, alpha(hex("#ffe08a"), kep((1.0 - u) * 4.0))); }
            }
            2 => { let v = kep((m.t - 0.25) * 4.0) * kep((CHET - m.t) * 3.0); if m.t < 0.5 { let u = m.t / 0.5; g.fx_star(c.x, c.y, 330.0 * (1.0 - u * 0.4), alpha(WHITE, 1.0 - u)); g.fx_ring(c.x, c.y, 340.0, 340.0, hex("#c08aff"), u); } for j in 0..22 { let z = j as f32; let a = z * 2.4; let u = kep(m.t / 1.2); let p = c + vec2(a.cos(), a.sin()) * (40.0 + 190.0 * ra(u) * (0.5 + (z * 0.37).fract())) + vec2(0.0, 90.0 * u * u); let w = (7.0 + 9.0 * (z * 0.61).fract()) * (1.0 - u); let b = a + u * 7.0; g.tri(p + vec2(b.cos(), b.sin()) * w, p + vec2((b + 2.2).cos(), (b + 2.2).sin()) * w, p + vec2((b + 4.0).cos(), (b + 4.0).sin()) * w, Color::new(0.35, 0.12, 0.5, 0.95 * (1.0 - u))); } if v > 0.0 { let y = o.y + o.h * 0.20; g.fx_star(cx, y - 10.0, 220.0, Color::new(1.0, 0.86, 0.5, 0.35 * v)); self.otxt("ĐÃ HẠ THỦY QUÁI", cx, y, 40.0 * (1.6 - 0.6 * ra((m.t - 0.25) / 0.35)), o.w - 40.0, alpha(hex("#ffe08a"), v)); let dg = g.wrap_deu(&m.loi, 14.5, o.w - 70.0); for (i, s) in dg.iter().enumerate() { g.chu_noi(s, cx, y + 28.0 + i as f32 * 20.0, 15.0, alpha(hex("#fff6dc"), v)); } } }
            _ => { let v = kep(m.t * 4.0) * kep((CHAY - m.t) * 4.0); self.otxt("THỦY QUÁI TẨU THOÁT", cx, o.y + o.h * 0.20, 34.0, o.w - 40.0, Color::new(1.0, 0.5, 0.45, v)); }
        }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    /// chạy một trận với n con cá, mỗi giây chạm `cham` lần; trả về (hạ được không, số giây)
    fn tran(n: usize, cham: f32) -> (bool, f32) {
        let o = Rect::new(0.0, 52.0, 420.0, 640.0); let mut m = Mon::moi("chinh", 3, 1.0, (0..n).map(|i| format!("c{}", i)).collect()); let mut t = 0.0; let mut no = 0.0; let mut ha = false; let dt = 1.0 / 30.0;
        loop { t += dt; if cham > 0.0 { no += dt * cham; if no >= 1.0 { no -= 1.0; m.vo(); } } let v = m.buoc(dt, o, &|id| Some((o.center(), id.len() % 5, "10".into()))); assert!((0.0..=1.0).contains(&m.hp) && (0.0..=1.0).contains(&m.hl)); if v.contains(&Viec::Ha) { ha = true; } if v.contains(&Viec::Het) { return (ha, t); } assert!(t < 60.0, "trận thủy quái không kết thúc"); }
    }
    #[test]
    fn ca_dan_hop_suc() {
        macroquad::rand::srand(3); let tb = |n: usize, c: f32| { let l: Vec<(bool, f32)> = (0..20).map(|_| tran(n, c)).collect(); (l.iter().filter(|x| x.0).count(), l.iter().map(|x| x.1).sum::<f32>() / 20.0) };
        // đàn từ bốn con trở lên tự lo được; một con thì phải có người góp sức; càng chạm càng nhanh
        let (a, t4) = tb(4, 0.0); assert!(a >= 19, "4 con tự đánh thắng {}/20", a); let (b, _) = tb(1, 0.0); assert!(b <= 2, "1 con tự đánh thắng {}/20", b); let (c, _) = tb(1, 4.0); assert!(c >= 19, "1 con có người giúp thắng {}/20", c); let (d, t8) = tb(8, 4.0); assert!(d == 20 && t8 < t4 - 3.0, "{} {}", t8, t4); assert!(t8 > 6.0, "kết thúc quá nhanh: {:.1}", t8);
    }
    #[test]
    fn doi_hinh_khong_de_nhau() {
        let o = Rect::new(0.0, 52.0, 420.0, 640.0); for n in 1..=12 { for d in [1.0, -1.0] { let m = Mon::moi("chinh", 0, d, (0..n).map(|i| i.to_string()).collect()); let p: Vec<Vec2> = (0..n).map(|j| { let q = m.cho(j); assert!(q.x > 0.05 && q.x < 0.95 && q.y > 0.12 && q.y < 0.84); vec2(o.x + q.x * o.w, o.y + q.y * o.h) }).collect(); for a in 0..n { assert!((p[a].x - m.giua(o).x).abs() > 60.0); for b in 0..a { assert!(p[a].distance(p[b]) > 50.0, "{} con: {} và {}", n, a, b); } } } }
        let mut s = State::default(); assert_eq!(s.mon_chon(), 0); for c in 1..=25 { s.ch = c; for _ in 0..30 { let i = s.mon_chon(); assert!(i < 24 && i < c as usize); assert!(crate::quai::o(crate::chuong::CH[i].sp).is_some()); } }
    }
}
