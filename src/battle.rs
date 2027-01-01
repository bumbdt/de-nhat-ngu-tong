// Trận đánh và Thí Luyện Tháp: nhịp ra đòn, tính sát thương. Tuyệt kỹ, trạng thái, hợp kích ở chieu.rs.
use crate::data::*;
use crate::fish::*;
use macroquad::prelude::{vec2, Color};
use crate::vfx::{el_i, Vfx, Vk};

pub use crate::chieu::{sk_all, sk_desc, sk_el, sk_name, sk_ok, sk_req, sk_set, sk_slot, Tt};

// ---------------- trận đánh ----------------
pub struct Unit {
    pub f: Fish,
    pub hp: f64, pub max: f64, pub atk: f64, pub lin: f64, pub spd: f64,
    pub cd: f64, pub rg: f64, pub foe: bool, pub boss: bool,
    pub sh: f64, pub an: f64, pub hit: f64, pub slow: f64, pub stun: f64,
    pub bn: f64, pub bd: f64, pub bt2: f64, pub bf: f64, pub bm: f64, pub tri: f64,
    pub sks: Vec<String>, pub si: usize, pub x: f32, pub y: f32, pub dd: bool,
    pub hv: f64, pub die: f32, // máu đang hiện trên thanh, thời gian tan biến
    /// boss: tranh (rỗng là vẽ cá), còn là ảo ảnh bao lâu, đang bị nuốt bao lâu, khiên mai giáp còn bao lâu, đã cuồng nộ
    pub sp: &'static str, pub ao: f64, pub nuot: f64, pub gkh: f64, pub cuong: bool,
    /// trạng thái của tuyệt kỹ mới (độc, băng, phản đòn...)
    pub tt: Tt,
    /// linh văn sáu ô pháp bảo, lúc phản chấn gần nhất, đã dùng hộ mệnh chưa; uy của phẩm, đã đứng dậy chưa (linhvan.rs)
    pub lv: [f64; 6], pub lvt: f64, pub hm: bool, pub uy: usize, pub hd: bool, /* tác dụng của trang bị, nhịp của nó, đã đứng dậy chưa, đòn kế chắc chắn bạo kích */ pub pt: crate::bicanh::Pt, pub bd8: f64, pub hsd: bool, pub cb: bool, /* thần thông: đòn thường thứ mấy, máu bước trước, đã được đỡ thay chưa */ pub d3: u8, pub hpt: f64, pub hc: bool, /* vị trí trong đội: 1 chủ tướng, 2 tiên phong, 3 hộ pháp (xeptran.rs) */ pub vt: u8,
}
pub struct Fx { pub x: f32, pub y: f32, pub s: String, pub c: Color, pub t: f32, pub z: f32 }
pub struct Battle {
    pub n: u32,
    pub u: Vec<Unit>,
    pub fx: Vec<Fx>,
    pub t: f64,
    pub end: u8,            // 0 đang đánh, 1 thắng, 2 thua
    pub ban: Option<(String, Color, f32, String)>,
    pub le: [String; 2],
    pub ch: [u32; 2],
    pub shake: f32,
    /// hiệu ứng hình; dl: độ trễ của đòn đang tính; big: đòn tuyệt kỹ; cut: thời gian còn lại của màn xuất chiêu và ai tung; snd: tiếng cần phát
    pub v: Vec<Vfx>, pub dl: f32, pub big: bool, pub cut: (f32, f32, usize), pub snd: Vec<&'static str>, pub amc: Vec<f32>,
    pub result: String,
    pub done: bool,         // đã phát thưởng
    pub mb: Option<usize>, // boss lịch luyện
    pub ai: Option<(u32, u32)>, // vượt ải: (ải, cửa)
    pub tb: Option<usize>, // vạn tông bảng: tông thứ mấy
    /// boss thế giới hằng ngày: tổng sát thương đã gây; tâm ma: mã cá đang niết bàn; giới hạn giờ; đặc tính của boss
    pub tg: Option<f64>, pub nb: Option<String>, pub lim: f64, pub luat: Vec<crate::luat::Dang>,
    /// bí cảnh: vùng, luật vùng (cả hai bên), phúc của phe mình, đã dùng lượt sống lại chưa, đồng hồ sét
    pub bc: Option<usize>, pub mt: crate::bicanh::Lp, pub pt: crate::bicanh::Pt, pub hs: bool, pub set: f64,
    /// thủy quân mười lá cờ chờ gọi (muoico.rs)
    pub quan: Option<crate::muoico::Quan>, /* tiên tổ chờ mời (tiento.rs) */ pub tto: Option<crate::tiento::Tto>, /* chủ vị diện thứ mấy (chuvd.rs) */ pub vd: Option<usize>,
    /// hợp kích: nộ chung của mỗi bên (ta, địch), đã dùng mấy lần, địch có dùng được không; người thứ hai trong màn xuất chiêu
    pub hk: [f64; 2], pub hkn: [u32; 2], pub hkd: bool, pub cut2: Option<usize>,
    /// đòn đang tính xuyên khiên; số lần mỗi phản ứng ngũ hành; hình chiêu đang diễn; khựng lại khi đòn lớn trúng
    pub xk: bool, pub pun: [u32; 5], pub dv: Vec<crate::hinh::Dien>, pub dung: (f32, f32),
    /// có người đang xem (đánh thử trong đầu thì khỏi dựng hình)
    pub nhin: bool, pub nhe: bool,
    /// chiến lực ghi cho phe địch ở đỉnh sàn đấu (0: tự tính)
    pub cpd: f64,
}

pub fn unit(f: Fish, b: [f64; 4], foe: bool, boss: bool) -> Unit {
    let sks = sk_set(&f); let (mut lv, uy, vt) = if foe { ([0.0; 6], 0, 0) } else { (crate::linhvan::lv_cua(&f), f.rk(), f.vt) }; let pt = if foe { Default::default() } else { crate::bo::tong(&f) }; lv[3] += pt.ne;
    Unit { f, hp: b[0], max: b[0], atk: b[1], lin: b[2], spd: b[3], cd: 0.6 + r() * 1.2, rg: if foe { 0.0 } else { 30.0 }, foe, boss,
        sh: 0.0, an: 0.0, hit: 0.0, slow: 0.0, stun: 0.0, bn: 0.0, bd: 0.0, bt2: 0.0, bf: 0.0, bm: 1.0, tri: 1.0, sks, si: 0, x: 0.0, y: 0.0, dd: false, hv: b[0], die: 0.0, sp: "", ao: 0.0, nuot: 0.0, gkh: 0.0, cuong: false, tt: Tt::default(), lv, lvt: -9.0, hm: false, uy, hd: false, pt, bd8: 0.0, hsd: false, cb: false, d3: 0, hpt: 0.0, hc: false, vt }
}
fn genes(k: &str, n: usize) -> Gene {
    let s = sp(k); let v = || 0.88 + r() * 0.24;
    Gene { r: n, hu: [r() * 360.0, r() * 360.0], h: vf(&s["h"]) * v(), t: vf(&s["t"]) * v(), d: vf(&s["d"]) * v(),
        p: if n > 0 && r() < 0.5 { any(&["tiger", "flame", "star", "patch", "dot"]).to_string() } else { vs(&s["p"]).to_string() },
        z: ((0.85 + r() * 0.3 + n as f64 * 0.05) * 100.0).round() / 100.0, nm: vs(&t("VAR")[n][macroquad::rand::gen_range(0, 4)]).into(), x: roll_x(n), bd: String::new() }
}
/// quái của tầng tháp n
/// tầng tháp n ngang sức đội ở cảnh giới nào, để tháp cũng theo giới vực
pub fn cg_thap(n: u32) -> u32 { (31.0 * (n as f64 / 1000.0).powf(0.62)).min(45.0) as u32 }
pub fn foes(n: u32) -> Vec<Unit> {
    let boss = n % 10 == 0;
    let c = if boss { 1 } else { (1 + n / 3).min(3) };
    let p = (0.5 + 0.085 * n as f64 + 0.0016 * (n * n) as f64) * (1.0 - 0.08 * ((n as f64 - 90.0) / 60.0).clamp(0.0, 1.0)) * gv(cg_thap(n));
    let ks = sp_keys();
    (0..c).map(|i| {
        let rr = (n / 12).min(6) as usize;
        let k = ks[((n * 7 + i * 5) as usize) % ks.len()];
        let mut f = Fish::new(k);
        f.g = Some(genes(k, rr)); f.cg = (n / 8).min(9); f.lv = 10 + f.cg * 10; f.le = LE_KEYS[((n + i * 2) % 5) as usize].into(); f.pn = "hung".into(); f.n = sp_name(k).into();
        let m = if boss { 2.6 } else { 1.0 } * p;
        unit(f, [170.0 * m, 17.0 * p * if boss { 1.5 } else { 1.0 }, 14.0 * p, 48.0 + n as f64 * 0.6], true, boss)
    }).collect()
}
pub fn fit(f: &Fish) -> bool { f.tk != "xa" && f.stage() > 1 && f.ill.is_empty() && f.hg >= 15.0 && f.bq == 0 }

impl Battle {
    pub fn new(n: u32, team: Vec<Fish>) -> Battle {
        Battle::with_foes(n, team, foes(n), None)
    }
    pub fn new_ai(c: u32, s: u32, team: Vec<Fish>) -> Battle { Battle::with_foes(0, team, crate::economy::ai_foes(c, s), Some((c, s))) }
    pub fn with_foes(n: u32, team: Vec<Fish>, fs: Vec<Unit>, ai: Option<(u32, u32)>) -> Battle {
        let mut u: Vec<Unit> = team.into_iter().map(|f| { let b = f.bst(); unit(f, b, false, false) }).collect();
        u.extend(fs);
        let mut b = Battle { n, u, fx: vec![], t: 0.0, end: 0, ban: None, le: [String::new(), String::new()], ch: [0, 0], shake: 0.0, v: vec![], dl: 0.0, big: false, cut: (0.0, 1.0, 0), snd: vec![], amc: vec![], result: String::new(), done: false, ai, mb: None, tb: None, tg: None, nb: None, lim: 90.0, luat: vec![], bc: None, mt: crate::bicanh::L0, pt: Default::default(), hs: false, set: 4.0, quan: None, tto: None, vd: None, hk: [0.0; 2], hkn: [0; 2], hkd: false, cut2: None, xk: false, pun: [0; 5], dv: vec![], dung: (0.0, 0.0), nhin: false, nhe: false, cpd: 0.0 };
        for side in [false, true] {
            let idx: Vec<usize> = (0..b.u.len()).filter(|&i| b.u[i].foe == side).collect();
            let l = idx.len();
            for (j, &i) in idx.iter().enumerate() {
                let un = &mut b.u[i];
                un.x = if side { 520.0 } else { 160.0 } + if l > 1 { if j % 2 == 1 { -24.0 } else { 24.0 } } else { 0.0 };
                un.y = 260.0 + (j as f32 - (l as f32 - 1.0) / 2.0) * if l > 3 { 118.0 } else { 150.0 };
            }
        }
        // Tam Hành Trận: đội đủ 3 hệ
        let mine: Vec<usize> = (0..b.u.len()).filter(|&i| !b.u[i].foe).collect();
        let mut els: Vec<String> = mine.iter().flat_map(|&i| { let f = &b.u[i].f; let mut v = vec![f.le.clone()]; if !f.le2.is_empty() { v.push(f.le2.clone()); } v }).collect();
        els.sort(); els.dedup();
        if mine.len() >= 3 && els.len() >= 3 { for &i in &mine { b.u[i].tri = 1.12; } b.ban = Some(("Tam Hành Trận".into(), hex("#ffe08a"), 1.8, "Đội đủ 3 hệ, công +12%".into())); }
        let x = crate::xeptran::VT_X; for u in b.u.iter_mut().filter(|u| !u.foe) { match u.vt { 1 => u.atk *= 1.0 + x.0, 2 => { u.max *= 1.0 + x.1; u.hp = u.max; u.hv = u.max; } 3 => { u.lin *= 1.0 + x.2; u.lv[2] += x.3; } _ => {} } }
        b.uy_vao(); b
    }
    pub fn vis(&mut self, k: Vk, el: &str, a: usize, b: usize, d: f32) { if !self.nhin { return; } let p = |u: &Unit| vec2(u.x, u.y); let pow = if self.u[b].boss { 1.35 } else { 1.0 }; let v = Vfx { k, el: el_i(el), a: p(&self.u[a]), b: p(&self.u[b]), t: -self.dl, d, big: self.big, sd: (r() * 40.0) as f32, pow, nhe: self.nhe }; self.v.push(v); if self.v.len() > 60 { self.v.remove(0); } }
    pub fn alive(&self, foe: bool) -> Vec<usize> { self.phe(foe) }
    /// đòn thường của a nhắm vào ai: kẻ đang khiêu khích, rồi tiên phong (địch đánh mình), còn lại hú họa
    pub fn muc_danh(&self, a: usize, es: &[usize]) -> usize { if let Some(i) = self.muc_khieu(self.u[a].foe) { return i; } if self.u[a].foe && es.len() > 1 { if let Some(&i) = es.iter().find(|&&i| self.u[i].vt == 2) { if r() < crate::xeptran::VT_X.4 { return i; } } } any(es) }
    pub fn dmg(&mut self, a: usize, b: usize, mut v: f64, el: Option<&str>) -> f64 {
        let e0 = el.map(|s| s.to_string()).unwrap_or_else(|| self.u[a].f.le.clone());
        let ble = self.u[b].f.le.clone();
        let lk = t("LK");
        let mt = self.mt; let ta = !self.u[a].foe; let p = self.pt_cua(if ta { a } else { b }); let (kh, bk) = if mt.nguoc { (0.8, 1.3) } else { (1.3, 0.8) }; let k = if vs(&lk[&e0]) == ble { kh } else if vs(&lk[&ble]) == e0 { bk } else { 1.0 };
        v *= mt.st * if self.big { mt.tk } else { 1.0 };
        if ta { let q = self.u[b].hp / self.u[b].max; if self.big { v *= 1.0 + p.tky; } if q > 0.7 { v *= 1.0 + p.day; } if q < 0.35 { v *= 1.0 + p.ket; } if self.u[a].hp < self.u[a].max * 0.5 { v *= 1.0 + p.lieu; } if self.u[a].sh > 0.0 { v *= 1.0 + p.kct; } if p.ch[3] && self.u[b].bn > 0.0 { v *= 1.3; } }
        else { v *= 1.0 - p.giap; if self.u[b].hp < self.u[b].max * 0.3 { v *= 1.0 - p.thap; } }
        v *= self.tn_don(a, b); let vph = self.u[a].pt.th[crate::linhtinh::VANPHAP] as f64; let k = if vph > 0.0 && k < kh && r() < vph { kh } else { k }; let con = self.u[b].hp > 0.0;
        if self.u[a].bf > 0.0 { v *= self.u[a].bm; }
        v *= self.u[a].tri; if self.u[a].tt.yeu.0 > 0.0 { v *= 1.0 - self.u[a].tt.yeu.1; } if self.u[b].tt.pha.0 > 0.0 { v *= 1.0 + self.u[b].tt.pha.1; } if self.u[b].tt.khieu.0 > 0.0 { v *= 1.0 - self.u[b].tt.khieu.1; }
        let ne = self.u[b].tt.ne; if ne.0 > 0.0 && self.u[b].tt.bang <= 0.0 && self.u[b].stun <= 0.0 && r() < ne.1 * if self.big { 0.5 } else { 1.0 } { self.vis(Vk::Ne, "thuy", b, b, 0.45); self.chu_noi(b, "Né", Color::new(1.0, 1.0, 1.0, 1.0), 1.0); return 0.0; }
        if self.u[b].lv[3] > 0.0 && self.u[b].tt.bang <= 0.0 && self.u[b].stun <= 0.0 && r() * 100.0 < self.u[b].lv[3] * if self.big { 0.5 } else { 1.0 } { self.vis(Vk::Ne, "thuy", b, b, 0.45); self.chu_noi(b, "Vân ảnh", hex("#c8f0ff"), 1.0); if self.u[b].pt.dn { self.u[b].cb = true; } return 0.0; }
        if self.u[b].f.pn == "nhat" && !self.u[b].foe && r() < 0.2 { let (x, y) = (self.u[b].x, self.u[b].y); self.fx.push(Fx { x, y: y - 40.0, s: "Né".into(), c: Color::new(1.0, 1.0, 1.0, 1.0), t: 1.0, z: 1.0 }); return 0.0; }
        let lt = self.luat_trung(a, b); if lt <= 0.0 { return 0.0; } v *= lt;
        self.vis(Vk::Hit, &e0, a, b, if self.big { 0.75 } else { 0.42 }); let dl = self.dl; let (mut chac, mut lan) = (false, false);
        // tuyệt kỹ đánh vỡ băng, và phản ứng ngũ hành với trạng thái đang bám trên người địch
        if self.big { if el.is_some() { (chac, lan) = self.phan_ung(a, b, &e0); } if self.u[b].tt.bang > 0.0 && self.u[b].tt.pu < 1.6 { self.u[b].tt.bang = 0.0; v *= 1.4; self.vis(Vk::Vo, "thuy", b, b, 0.7); self.chu_noi(b, "Vỡ băng", hex("#c8f4ff"), 1.6); } }
        let bao = if self.u[a].tt.bao.0 > 0.0 { self.u[a].tt.bao.1 } else { 0.0 }; let cb = std::mem::take(&mut self.u[a].cb); let cr = chac || cb || r() < (0.06 + self.u[a].lin / 500.0).min(0.4) + mt.bao + bao + if ta { p.bao } else { 0.0 };
        let mut d = (v * k * (0.88 + r() * 0.24) * if cr { 1.7 + if ta { p.baos } else { 0.0 } } else { 1.0 }).round();
        let xk = self.xk; let xt = self.u[a].pt.th[crate::linhtinh::XUYEN] > 0.0; let tb = &mut self.u[b]; let mut vo = false;
        if tb.sh > 0.0 && !xk { let s = tb.sh.min(if ta && xt { (d * 0.5).round() } else { d }); tb.sh -= s; d -= s; if tb.sh <= 0.0 { tb.gkh = 0.0; vo = true; } }
        if tb.boss && tb.foe { if let Some(g) = self.tg.as_mut() { *g += d.min(tb.hp.max(0.0)); } }
        tb.hp -= d; if tb.tt.bat > 0.0 { tb.hp = tb.hp.max(1.0); } tb.hit = 0.25 + dl as f64; if tb.tt.cam <= 0.0 { tb.rg = (tb.rg + 9.0 * mt.no * if ta { 1.0 } else { 1.0 + p.nog }).min(100.0); } if let Some(n) = tb.tt.an.as_mut() { n.tich += d * 0.35; }
        let (x, y) = (tb.x, tb.y); let yy = y - 34.0 + dl * 40.0; let chong = self.fx.iter().filter(|e| (e.x - x).abs() < 90.0 && (e.y - yy).abs() < 70.0 && e.t > 0.62).count().min(4) as f32; // số mới xếp lên trên số còn đang hiện
        self.fx.push(Fx { x: x + (r() as f32 - 0.5) * 30.0, y: yy - chong * 24.0, s: if d < 0.5 { "Chặn".into() } else { format!("{}-{}", if cr { "Bạo kích " } else { "" }, d.round()) }, c: if d < 0.5 { hex("#9fe8ff") } else if cr { hex("#ffd84a") } else if k > 1.0 { hex("#ff9f6b") } else { Color::new(1.0, 1.0, 1.0, 1.0) }, t: 1.0 + dl * 1.2, z: if d < 0.5 { 1.0 } else if cr { 2.1 } else { 1.5 } });
        if cr && d >= 0.5 { self.amc.push(dl); }
        self.luat_tra(a, b, d);
        // phản đòn: không chết vì đòn của chính mình, mỗi lần mất nhiều nhất một phần mười hai máu
        if d > 0.0 && self.u[b].tt.phan.0 > 0.0 && self.u[a].hp > 1.0 { let m = (d * self.u[b].tt.phan.1).min(self.u[a].max / 12.0).min(self.u[a].hp - 1.0); self.vis(Vk::Phan, "tho", b, a, 0.35); self.thang(a, m, hex("#ffc07a"), ""); }
        self.giap_ngoc(a, b, d);
        if lan && d > 0.0 { let l: Vec<usize> = self.phe(!self.u[a].foe).into_iter().filter(|&i| i != b).collect(); let o = self.dl; if l.is_empty() { self.dl += 0.12; self.set_noi(b, b); self.thang(b, d * 0.35, hex("#b8f0ff"), "Lôi dẫn "); } else { for i in l { self.dl += 0.10; self.set_noi(b, i); self.thang(i, d * 0.45, hex("#b8f0ff"), "Lôi dẫn "); } } self.dl = o; }
        let hut = mt.hut + if ta { p.hut } else { 0.0 } + if self.u[a].tt.huyet.0 > 0.0 { self.u[a].tt.huyet.1 } else { 0.0 }; if hut > 0.0 && d > 0.0 && self.u[a].hp > 0.0 { let u = &mut self.u[a]; u.hp = (u.hp + d * hut).min(u.max); }
        if ta && self.u[b].hp <= 0.0 && p.gie { self.u[a].rg = 100.0; } if ta && cr { self.bo_lan(a, b, d); } if ta { let ha = con && self.u[b].hp <= 0.0; if cr || ha { self.tn_trung(a, b, cr, ha); } } if ta { if cr && p.ch[0] { let u = &mut self.u[a]; u.rg = (u.rg + 12.0).min(100.0); } }
        else { if p.gai > 0.0 && !self.big && d > 0.0 { let m = (d * p.gai).round(); let u = &mut self.u[a]; u.hp -= m; let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 30.0, s: format!("-{}", m), c: hex("#d8b070"), t: 0.8 + dl, z: 1.0 }); } if vo && p.ch[4] { self.vo_khien(b); } self.song_lai(); }
        d
    }
    /// khiên vỡ thì nổ (cộng hưởng Thổ)
    fn vo_khien(&mut self, b: usize) { let v = self.u[b].atk * 0.8; let (o, dl) = (self.big, self.dl); self.big = false; for e in self.alive(true) { self.dmg(b, e, v, Some("tho")); } self.big = o; self.dl = dl; self.shake = self.shake.max(0.3); }
    /// phúc Cây Khô Gặp Xuân: một lần mỗi chuyến, con vừa gục sống lại
    fn song_lai(&mut self) { if !self.pt.song || self.hs { return; } if let Some(i) = (0..self.u.len()).find(|&i| !self.u[i].foe && self.u[i].hp <= 0.0) { self.hs = true; let u = &mut self.u[i]; u.hp = u.max * 0.4; u.die = 0.0; u.bn = 0.0; let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 40.0, s: "Sống lại".into(), c: hex("#9fffb0"), t: 1.0, z: 1.6 }); let dl = self.dl; self.dl = 0.0; self.vis(Vk::Rev, "moc", i, i, 1.4); self.dl = dl; } }
    /// một bước mô phỏng; auto: tự tung tuyệt kỹ cho phe mình
    pub fn step(&mut self, dt: f64, auto: bool) {
        // màn xuất chiêu: trận đứng lại, hình vẫn chạy
        if self.cut.0 > 0.0 { self.cut.0 -= dt as f32; return; } self.cut2 = None; if self.t == 0.0 { self.snd.push(if self.co_trum() { "gam" } else { "chieng" }); }
        let mut no = false; self.amc.retain_mut(|c| { *c -= dt as f32; no |= *c <= 0.0; *c > 0.0 }); if no { self.snd.push("crit"); }
        // đòn lớn vừa trúng thì khựng một nhịp rất ngắn
        self.dung.1 = (self.dung.1 - dt as f32).max(0.0); if self.dung.0 > 0.0 { self.dung.0 -= dt as f32; return; }
        self.t += dt; self.dien_buoc(dt as f32);
        for i in 0..self.v.len() { let v = &mut self.v[i]; let o = v.t; v.t += dt as f32; if o < 0.0 && v.t >= 0.0 && v.k == Vk::Hit { let (b, el) = (v.big, v.el as usize); if b { self.shake = self.shake.max(0.3); } self.snd.push(if b { ["kim", "loi", "thuy", "hoa", "tho"][el] } else { "hit" }); } }
        self.v.retain(|v| v.t < v.d);
        let mut dead = vec![];
        for (i, un) in self.u.iter_mut().enumerate() { un.an = (un.an - dt).max(0.0); un.hit = (un.hit - dt).max(0.0); if un.hit <= 0.25 { un.hv += (un.hp.max(0.0) - un.hv) * (dt * 9.0).min(1.0); if un.hp <= 0.0 { if un.die == 0.0 { dead.push(i); } un.die += dt as f32; } } }
        for i in dead { self.dl = 0.0; let e = self.u[i].f.le.clone(); self.vis(Vk::Ring, &e, i, i, 0.8); self.snd.push("die"); if self.mt.gian > 0.0 && self.u[i].foe { for j in self.alive(true) { self.u[j].atk *= 1.0 + self.mt.gian; let (x, y) = (self.u[j].x, self.u[j].y); self.fx.push(Fx { x, y: y - 58.0, s: "Nổi giận".into(), c: hex("#ff9a5a"), t: 1.0, z: 1.0 }); self.vis(Vk::Buff, "hoa", j, j, 0.8); } } }
        self.shake = (self.shake - dt as f32).max(0.0);
        if let Some(b) = self.ban.as_mut() { b.2 -= dt as f32; if b.2 <= 0.0 { self.ban = None; } }
        for e in self.fx.iter_mut() { e.t -= dt as f32 * 1.2; e.y -= 40.0 * dt as f32; }
        self.fx.retain(|e| e.t > 0.0);
        if self.end > 0 { return; }
        self.quan_buoc(dt, auto); self.to_buoc(dt, auto); self.luat_buoc(dt); self.bo_buoc(dt); let mt = self.mt;
        if mt.set > 0.0 { self.set -= dt; if self.set <= 0.0 { self.set = mt.set; let l: Vec<usize> = (0..self.u.len()).filter(|&i| self.u[i].hp > 0.0).collect(); if !l.is_empty() { let i = any(&l); self.dl = 0.0; self.vis(Vk::Hit, "moc", i, i, 0.7); let u = &mut self.u[i]; let m = (u.max * 0.15).round(); u.hp = (u.hp - m).max(1.0); u.hit = 0.25; let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 40.0, s: format!("Sét -{}", m), c: hex("#ffe84a"), t: 1.0, z: 1.6 }); self.shake = self.shake.max(0.25); self.snd.push("thunder"); } } }
        // hợp kích: máy tự tung khi đầy, bên địch chỉ có ở Vạn Tông Bảng
        if auto && self.hk_san(false) { self.hop_kich(false); return; } if self.hkd && self.hk_san(true) { self.hop_kich(true); return; }
        for a in 0..self.u.len() {
            if self.u[a].hp <= 0.0 || self.end > 0 { continue; } let p = self.pt_cua(a);
            {
                let un = &mut self.u[a];
                un.slow = (un.slow - dt).max(0.0);
                if un.bf > 0.0 { un.bf -= dt; }
                if un.bn > 0.0 { un.bn -= dt; un.hp -= un.bd * dt; un.bt2 += dt; }
                if un.stun > 0.0 { un.stun -= dt; }
                un.cd -= dt * mt.toc * if un.slow > 0.0 { 0.55 } else { 1.0 } * if un.stun > 0.0 || un.tt.bang > 0.0 { 0.0 } else { 1.0 } * if un.tt.nhanh.0 > 0.0 { 1.0 + un.tt.nhanh.1 } else { 1.0 };
                if mt.doc > 0.0 { un.hp -= un.max * mt.doc * dt; } if p.giay > 0.0 && !un.foe && un.hp > 0.0 { un.hp = (un.hp + un.max * p.giay * dt).min(un.max); }
            }
            self.tt_buoc(a, dt); if self.u[a].hp <= 0.0 { continue; } let ke = self.u[a].stun > 0.0 || self.u[a].tt.bang > 0.0; let cam = self.u[a].tt.cam > 0.0;
            if self.u[a].bt2 >= 1.0 { self.u[a].bt2 = 0.0; let (x, y, d) = (self.u[a].x, self.u[a].y, self.u[a].bd); self.fx.push(Fx { x, y: y - 30.0, s: format!("-{}", d.round()), c: hex("#ff9a5a"), t: 0.8, z: 1.0 }); }
            if (!self.u[a].foe && auto || self.u[a].foe && self.nb.is_some()) && self.u[a].rg >= 100.0 && !ke && !cam { self.chieu(a, true); } // tâm ma ra chiêu nhanh như chính chủ
            if self.u[a].cd <= 0.0 {
                let es = self.alive(!self.u[a].foe);
                if !es.is_empty() {
                    if self.u[a].rg >= 100.0 && self.u[a].foe && !cam { self.chieu(a, true); }
                    else { let (mut n, q) = self.luat_can(a); let ta = !self.u[a].foe; if ta && p.kep > 0.0 && r() < p.kep { n += 1; } self.chay_mau(a); if self.u[a].hp <= 0.0 { continue; } for j in 0..n { let es = self.alive(!self.u[a].foe); if es.is_empty() { break; } let t0 = self.muc_danh(a, &es); let v = self.u[a].atk * q * self.tn_thuong(a); let anh = self.u[a].tt.anh; if anh.0 > 0.0 && j == 0 { for m in 0..anh.1 { self.dl = 0.30 + 0.09 * m as f32; self.dmg(a, t0, self.u[a].atk * anh.2, None); } } self.dl = 0.2 + 0.12 * j as f32; self.dmg(a, t0, v, None); if ta { self.tn_sau(a, t0, v); } if j == 0 { self.kiem_khi(a, t0); } if ta && self.u[t0].hp > 0.0 { if p.dot > 0.0 && r() < p.dot { let d = self.u[a].atk * 0.24; let u = &mut self.u[t0]; u.bn = 3.0; u.bd = u.bd.max(d); } if p.cham > 0.0 && r() < p.cham { self.u[t0].slow = self.u[t0].slow.max(3.0); } } } self.dl = 0.0; self.them_no(a, 24.0 * mt.no * if ta { 1.0 + p.nog } else { 1.0 }); self.u[a].an = 0.35; }
                }
                self.u[a].cd = (2.4 / (0.6 + self.u[a].spd / 70.0)).max(0.5);
            }
            if self.pt.song && !self.hs { self.song_lai(); }
            if self.xong() { break; }
        }
        self.xong();
    }
    /// một bên gục hết hoặc hết giờ thì trận kết thúc (hai bên cùng gục thì tính là thắng)
    fn xong(&mut self) -> bool { self.bo_day(); self.day_lai(); if self.end == 0 && (self.alive(true).is_empty() || self.alive(false).is_empty() || self.t > self.lim) { self.end = if self.alive(true).is_empty() { 1 } else { 2 }; } self.end > 0 }
}
