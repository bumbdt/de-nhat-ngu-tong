// Tuyệt kỹ (07b-tuyet-ky.js) và trận đánh / Tháp thử luyện (07-tu-tien.js)
use crate::data::*;
use crate::fish::*;
use macroquad::prelude::{vec2, Color};
use crate::vfx::{el_i, Vfx, Vk};
use serde_json::Value;

pub const SKT: [u32; 3] = [0, 10, 19];
pub fn sk(k: &str) -> Option<&'static Value> { let v = &t("SK")[k]; if v.is_null() { None } else { Some(v) } }
pub fn sk_name(k: &str) -> &'static str { sk(k).map_or("", |s| vs(&s[0])) }
pub fn sk_el(k: &str) -> &'static str { sk(k).map_or("kim", |s| vs(&s[1])) }
pub fn sk_slot(k: &str) -> &'static str { sk(k).map_or("", |s| vs(&s[2])) }

pub fn sk_ok(f: &Fish, k: &str) -> bool {
    let Some(s) = sk(k) else { return false };
    if f.sk_i == k { return true; }
    match vs(&s[2]) {
        "L" => (k.starts_with(&f.le) || (!f.le2.is_empty() && k.starts_with(&f.le2))) && f.cg >= SKT[vi(&s[3][0]) as usize],
        "R" => f.cg as i64 >= vi(&s[3]),
        _ => f.hm.as_ref().map_or(false, |h| s[3].as_array().map_or(false, |a| a.iter().any(|x| vs(x) == h.k))),
    }
}
pub fn sk_all(slot: &str) -> Vec<&'static str> { t("SK").as_object().unwrap().iter().filter(|(_, v)| vs(&v[2]) == slot).map(|(k, _)| k.as_str()).collect() }
pub fn sk_set(f: &Fish) -> Vec<String> {
    let mut r = vec![];
    for sl in ["L", "R", "B"] {
        let chosen = f.sk.get(sl).filter(|k| sk_ok(f, k)).cloned();
        let k = chosen.or_else(|| sk_all(sl).into_iter().filter(|k| sk_ok(f, k)).last().map(|s| s.to_string()));
        if let Some(k) = k { r.push(k); }
    }
    if r.is_empty() { r.push(format!("{}1", f.le)); }
    r
}
pub fn sk_pw(f: &Fish, k: &str) -> f64 {
    let s = sk(k).unwrap();
    match vs(&s[2]) {
        "L" => [1.0, 1.35, 1.8][vi(&s[3][0]) as usize],
        "R" => 1.0 + vf(&s[3]) / 30.0,
        _ => (1.0 + 0.15 * f.hm.as_ref().map_or(0, |h| hx_tier(&h.k)) as f64) * (1.0 + 0.03 * f.hm.as_ref().map_or(0, |h| h.l) as f64),
    }
}
pub fn sk_desc(k: &str) -> String {
    let Some(s) = sk(k) else { return String::new() };
    let p = |v: f64| format!("{}% uy lực", (v * 100.0).round());
    let o: Vec<String> = s[4].as_array().unwrap().iter().map(|e| {
        let (tt, x, y) = (vs(&e[0]), vf(&e[1]), vf(&e[2]));
        match tt {
            "st" => format!("đánh một kẻ địch {}", p(x)), "aoe" => format!("đánh cả đội địch {}", p(x)),
            "mul" => format!("{} đòn ngẫu nhiên, mỗi đòn {}", x, p(y)), "exe" => format!("kẻ địch dưới 35% máu chịu thêm {}%", ((x - 1.0) * 100.0).round()),
            "heal" => format!("hồi máu cả đội {}", p(x)), "sh" => format!("khiên cả đội {}", p(x)), "slow" => format!("làm chậm {} giây", x),
            "stun" => format!("gây choáng {} giây", x), "burn" => format!("đốt {} giây", x), "buff" => format!("đội mình tăng {}% công trong {} giây", (y * 100.0).round(), x),
            "rg" => format!("đồng đội được {} nộ", x), "drain" => format!("hút máu cả đội địch {}, hồi lại một nửa", p(x)),
            "rev" => format!("hồi sinh một đồng đội với {}% máu", (x * 100.0).round()), _ => String::new(),
        }
    }).collect();
    cap1(&o.join(", "))
}
pub fn sk_req(k: &str) -> String {
    let Some(s) = sk(k) else { return String::new() };
    match vs(&s[2]) {
        "L" => { let i = vi(&s[3][0]) as usize; format!("Linh căn {}{}", vs(&t("ELN")[vs(&s[1])]), if i > 0 { format!(", từ {}", cg_name(SKT[i])) } else { String::new() }) }
        "R" => format!("Từ {}", cg_name(vi(&s[3]) as u32)),
        _ => format!("Huyết mạch {}", s[3].as_array().unwrap().iter().map(|b| hx(vs(b)).map_or(vs(b).to_string(), |h| vs(&h[0]).to_string())).collect::<Vec<_>>().join(" hoặc ")),
    }
}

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
    pub v: Vec<Vfx>, pub dl: f32, pub big: bool, pub cut: (f32, f32, usize), pub snd: Vec<&'static str>,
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
    pub quan: Option<crate::muoico::Quan>,
}

pub fn unit(f: Fish, b: [f64; 4], foe: bool, boss: bool) -> Unit {
    let sks = sk_set(&f);
    Unit { f, hp: b[0], max: b[0], atk: b[1], lin: b[2], spd: b[3], cd: 0.6 + r() * 1.2, rg: if foe { 0.0 } else { 30.0 }, foe, boss,
        sh: 0.0, an: 0.0, hit: 0.0, slow: 0.0, stun: 0.0, bn: 0.0, bd: 0.0, bt2: 0.0, bf: 0.0, bm: 1.0, tri: 1.0, sks, si: 0, x: 0.0, y: 0.0, dd: false, hv: b[0], die: 0.0, sp: "", ao: 0.0, nuot: 0.0, gkh: 0.0, cuong: false }
}
fn genes(k: &str, n: usize) -> Gene {
    let s = sp(k); let v = || 0.88 + r() * 0.24;
    Gene { r: n, hu: [r() * 360.0, r() * 360.0], h: vf(&s["h"]) * v(), t: vf(&s["t"]) * v(), d: vf(&s["d"]) * v(),
        p: if n > 0 && r() < 0.5 { any(&["tiger", "flame", "star", "patch", "dot"]).to_string() } else { vs(&s["p"]).to_string() },
        z: ((0.85 + r() * 0.3 + n as f64 * 0.05) * 100.0).round() / 100.0, nm: vs(&t("VAR")[n][macroquad::rand::gen_range(0, 4)]).into(), x: roll_x(n), bd: String::new() }
}
/// quái của tầng tháp n
pub fn foes(n: u32) -> Vec<Unit> {
    let boss = n % 10 == 0;
    let c = if boss { 1 } else { (1 + n / 3).min(3) };
    let p = 0.5 + 0.085 * n as f64 + 0.0016 * (n * n) as f64;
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
        let mut b = Battle { n, u, fx: vec![], t: 0.0, end: 0, ban: None, le: [String::new(), String::new()], ch: [0, 0], shake: 0.0, v: vec![], dl: 0.0, big: false, cut: (0.0, 1.0, 0), snd: vec![], result: String::new(), done: false, ai, mb: None, tb: None, tg: None, nb: None, lim: 90.0, luat: vec![], bc: None, mt: crate::bicanh::L0, pt: Default::default(), hs: false, set: 4.0, quan: None };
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
        b
    }
    pub fn vis(&mut self, k: Vk, el: &str, a: usize, b: usize, d: f32) { let p = |u: &Unit| vec2(u.x, u.y); let pow = if self.u[b].boss { 1.35 } else { 1.0 }; let v = Vfx { k, el: el_i(el), a: p(&self.u[a]), b: p(&self.u[b]), t: -self.dl, d, big: self.big, sd: (r() * 40.0) as f32, pow }; self.v.push(v); if self.v.len() > 60 { self.v.remove(0); } }
    fn alive(&self, foe: bool) -> Vec<usize> { (0..self.u.len()).filter(|&i| self.u[i].foe == foe && self.u[i].hp > 0.0).collect() }
    pub fn dmg(&mut self, a: usize, b: usize, mut v: f64, el: Option<&str>) -> f64 {
        let e0 = el.map(|s| s.to_string()).unwrap_or_else(|| self.u[a].f.le.clone());
        let ble = self.u[b].f.le.clone();
        let lk = t("LK");
        let mt = self.mt; let p = self.pt; let ta = !self.u[a].foe; let (kh, bk) = if mt.nguoc { (0.8, 1.3) } else { (1.3, 0.8) }; let k = if vs(&lk[&e0]) == ble { kh } else if vs(&lk[&ble]) == e0 { bk } else { 1.0 };
        v *= mt.st * if self.big { mt.tk } else { 1.0 };
        if ta { let q = self.u[b].hp / self.u[b].max; if self.big { v *= 1.0 + p.tky; } if q > 0.7 { v *= 1.0 + p.day; } if q < 0.35 { v *= 1.0 + p.ket; } if self.u[a].hp < self.u[a].max * 0.5 { v *= 1.0 + p.lieu; } if self.u[a].sh > 0.0 { v *= 1.0 + p.kct; } if p.ch[3] && self.u[b].bn > 0.0 { v *= 1.3; } }
        else { v *= 1.0 - p.giap; if self.u[b].hp < self.u[b].max * 0.3 { v *= 1.0 - p.thap; } }
        if self.u[a].bf > 0.0 { v *= self.u[a].bm; }
        v *= self.u[a].tri;
        if self.u[b].f.pn == "nhat" && !self.u[b].foe && r() < 0.2 { let (x, y) = (self.u[b].x, self.u[b].y); self.fx.push(Fx { x, y: y - 40.0, s: "Né".into(), c: Color::new(1.0, 1.0, 1.0, 1.0), t: 1.0, z: 1.0 }); return 0.0; }
        let lt = self.luat_trung(a, b); if lt <= 0.0 { return 0.0; } v *= lt;
        self.vis(Vk::Hit, &e0, a, b, if self.big { 0.75 } else { 0.42 }); let dl = self.dl;
        let cr = r() < (0.06 + self.u[a].lin / 500.0).min(0.4) + mt.bao + if ta { p.bao } else { 0.0 };
        let mut d = (v * k * (0.88 + r() * 0.24) * if cr { 1.7 + if ta { p.baos } else { 0.0 } } else { 1.0 }).round();
        let tb = &mut self.u[b]; let mut vo = false;
        if tb.sh > 0.0 { let s = tb.sh.min(d); tb.sh -= s; d -= s; if tb.sh <= 0.0 { tb.gkh = 0.0; vo = true; } }
        if tb.boss && tb.foe { if let Some(g) = self.tg.as_mut() { *g += d.min(tb.hp.max(0.0)); } }
        tb.hp -= d; tb.hit = 0.25 + dl as f64; tb.rg = (tb.rg + 9.0 * mt.no * if ta { 1.0 } else { 1.0 + p.nog }).min(100.0);
        let (x, y) = (tb.x, tb.y); let yy = y - 34.0 + dl * 40.0; let chong = self.fx.iter().filter(|e| (e.x - x).abs() < 90.0 && (e.y - yy).abs() < 70.0 && e.t > 0.62).count().min(4) as f32; // số mới xếp lên trên số còn đang hiện
        self.fx.push(Fx { x: x + (r() as f32 - 0.5) * 30.0, y: yy - chong * 24.0, s: if d < 0.5 { "Chặn".into() } else { format!("{}-{}", if cr { "Bạo kích " } else { "" }, d.round()) }, c: if d < 0.5 { hex("#9fe8ff") } else if cr { hex("#ffd84a") } else if k > 1.0 { hex("#ff9f6b") } else { Color::new(1.0, 1.0, 1.0, 1.0) }, t: 1.0 + dl * 1.2, z: if d < 0.5 { 1.0 } else if cr { 2.1 } else { 1.5 } });
        self.luat_tra(a, b, d);
        let hut = mt.hut + if ta { p.hut } else { 0.0 }; if hut > 0.0 && d > 0.0 && self.u[a].hp > 0.0 { let u = &mut self.u[a]; u.hp = (u.hp + d * hut).min(u.max); }
        if ta { if cr && p.ch[0] { let u = &mut self.u[a]; u.rg = (u.rg + 12.0).min(100.0); } }
        else { if p.gai > 0.0 && !self.big && d > 0.0 { let m = (d * p.gai).round(); let u = &mut self.u[a]; u.hp -= m; let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 30.0, s: format!("-{}", m), c: hex("#d8b070"), t: 0.8 + dl, z: 1.0 }); } if vo && p.ch[4] { self.vo_khien(b); } self.song_lai(); }
        d
    }
    pub fn skill(&mut self, a: usize) {
        self.u[a].rg = 0.0; self.u[a].an = 0.6;
        let si = self.u[a].si; let n = self.u[a].sks.len().max(1);
        let mut k = self.u[a].sks.get(si % n).cloned().unwrap_or_default();
        if sk(&k).is_none() { k = format!("{}1", self.u[a].f.le); }
        self.u[a].si += 1;
        let s = sk(&k).unwrap();
        let el = vs(&s[1]).to_string();
        let foe = self.u[a].foe;
        let mut v = (self.u[a].atk * 1.5 + self.u[a].lin * 1.4) * sk_pw(&self.u[a].f, &k);
        let sd = if foe { 1 } else { 0 };
        let mut cb = String::new();
        if !self.le[sd].is_empty() && vs(&t("SINH")[&self.le[sd]]) == el {
            self.ch[sd] = (self.ch[sd] + 1).min(3); v *= 1.0 + 0.25 * self.ch[sd] as f64;
            cb = format!("{} sinh {}{}", vs(&t("ELN")[&self.le[sd]]), vs(&t("ELN")[&el]), if self.ch[sd] > 1 { format!(" x{}", self.ch[sd]) } else { String::new() });
        } else { self.ch[sd] = 0; }
        self.le[sd] = el.clone();
        self.ban = Some((vs(&s[0]).into(), hex(vs(&t("LE")[&el][1])), 1.2, if cb.is_empty() { String::new() } else { format!("Tương sinh: {}", cb) }));
        self.big = true; self.dl = 0.42;
        let ct = if !foe { 0.8 } else if self.u[a].boss { 0.7 } else { 0.0 }; self.cut = (ct, ct.max(0.01), a); if ct > 0.0 { self.snd.push("cast"); }
        let effs = s[4].as_array().unwrap().clone();
        let exe = effs.iter().find(|e| vs(&e[0]) == "exe").map(|e| vf(&e[1]));
        let mut tg: Option<usize> = None;
        for e in &effs {
            let (tt, x, y) = (vs(&e[0]), vf(&e[1]), vf(&e[2]));
            let es = self.alive(!foe); let al = self.alive(foe);
            match tt {
                "st" => if !es.is_empty() {
                    let mut l = es.clone(); l.sort_by(|p, q| self.u[*p].hp.partial_cmp(&self.u[*q].hp).unwrap()); let t0 = l[0]; tg = Some(t0);
                    let m = if exe.is_some() && self.u[t0].hp < self.u[t0].max * 0.35 { exe.unwrap() } else { 1.0 };
                    self.dmg(a, t0, v * x * m, Some(&el));
                },
                "aoe" => for e2 in es { self.dl += 0.07; let m = if exe.is_some() && self.u[e2].hp < self.u[e2].max * 0.35 { exe.unwrap() } else { 1.0 }; self.dmg(a, e2, v * x * m, Some(&el)); },
                "mul" => for _ in 0..x as usize { let l = self.alive(!foe); if !l.is_empty() { let t0 = any(&l); self.dl += 0.14; self.dmg(a, t0, v * y, Some(&el)); } },
                "heal" => for i in al { self.dl = 0.0; self.vis(Vk::Heal, &el, a, i, 1.3); let h = (v * x * if !foe && self.pt.ch[1] { 1.5 } else { 1.0 }).round(); let un = &mut self.u[i]; un.hp = (un.hp + h).min(un.max); let (px, py) = (un.x, un.y); self.fx.push(Fx { x: px, y: py - 34.0, s: format!("+{}", h), c: hex("#9fffb0"), t: 1.0, z: 1.0 }); },
                "sh" => for i in if self.mt.nokh { vec![] } else { al } { self.dl = 0.0; self.vis(Vk::Shield, &el, a, i, 0.6); self.u[i].sh = self.u[i].sh.max(v * x); },
                "slow" => for i in tg.map(|t| vec![t]).unwrap_or(es) { self.u[i].slow = self.u[i].slow.max(x); },
                "stun" => for i in tg.map(|t| vec![t]).unwrap_or(es) { self.u[i].stun = self.u[i].stun.max(x); let (px, py) = (self.u[i].x, self.u[i].y); self.fx.push(Fx { x: px, y: py - 60.0, s: "Choáng".into(), c: hex("#fff36a"), t: 1.0 + self.dl * 1.2, z: 1.0 }); },
                "burn" => for i in es { self.u[i].bn = x; self.u[i].bd = v * y / x; },
                "buff" => for i in al { self.dl = 0.0; self.vis(Vk::Buff, "hoa", a, i, 1.0); self.u[i].bf = x; self.u[i].bm = 1.0 + y; },
                "rg" => for i in al { if i != a { self.dl = 0.0; self.vis(Vk::Rg, &el, a, i, 0.9); self.u[i].rg = (self.u[i].rg + x).min(100.0); } },
                "drain" => {
                    let mut sum = 0.0; for e2 in es { self.dl += 0.07; sum += self.dmg(a, e2, v * x, Some(&el)); }
                    let mut l = self.alive(foe); l.sort_by(|p, q| (self.u[*p].hp / self.u[*p].max).partial_cmp(&(self.u[*q].hp / self.u[*q].max)).unwrap());
                    if let Some(&w) = l.first() { if sum > 0.0 { let h = (sum * 0.5).round(); self.u[w].hp = (self.u[w].hp + h).min(self.u[w].max); self.dl = 0.0; self.vis(Vk::Rg, &el, a, w, 1.1); } }
                }
                "rev" => if let Some(d) = (0..self.u.len()).find(|&i| self.u[i].foe == foe && self.u[i].hp <= 0.0) { let un = &mut self.u[d]; un.hp = un.max * x; un.dd = false; un.rg = 0.0; un.die = 0.0; let (px, py) = (un.x, un.y); self.fx.push(Fx { x: px, y: py - 40.0, s: "Hồi sinh".into(), c: hex("#ffe08a"), t: 1.0, z: 1.0 }); self.dl = 0.0; self.vis(Vk::Rev, &el, a, d, 1.4); },
                _ => {}
            }
        }
        self.dl = 0.0; self.big = false; if !foe && self.pt.ch[2] { self.u[a].rg = 25.0; }
    }
    /// khiên vỡ thì nổ (cộng hưởng Thổ)
    fn vo_khien(&mut self, b: usize) { let v = self.u[b].atk * 0.8; let (o, dl) = (self.big, self.dl); self.big = false; for e in self.alive(true) { self.dmg(b, e, v, Some("tho")); } self.big = o; self.dl = dl; self.shake = self.shake.max(0.3); }
    /// phúc Cây Khô Gặp Xuân: một lần mỗi chuyến, con vừa gục sống lại
    fn song_lai(&mut self) { if !self.pt.song || self.hs { return; } if let Some(i) = (0..self.u.len()).find(|&i| !self.u[i].foe && self.u[i].hp <= 0.0) { self.hs = true; let u = &mut self.u[i]; u.hp = u.max * 0.4; u.die = 0.0; u.bn = 0.0; let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 40.0, s: "Sống lại".into(), c: hex("#9fffb0"), t: 1.0, z: 1.6 }); let dl = self.dl; self.dl = 0.0; self.vis(Vk::Rev, "moc", i, i, 1.4); self.dl = dl; } }
    /// một bước mô phỏng; auto: tự tung tuyệt kỹ cho phe mình
    pub fn step(&mut self, dt: f64, auto: bool) {
        // màn xuất chiêu: trận đứng lại, hình vẫn chạy
        if self.cut.0 > 0.0 { self.cut.0 -= dt as f32; return; }
        self.t += dt;
        for i in 0..self.v.len() { let v = &mut self.v[i]; let o = v.t; v.t += dt as f32; if o < 0.0 && v.t >= 0.0 && v.k == Vk::Hit { let (b, el) = (v.big, v.el as usize); if b { self.shake = self.shake.max(0.3); } self.snd.push(if b { ["kim", "thunder", "thuy", "hoa", "tho"][el] } else { "hit" }); } }
        self.v.retain(|v| v.t < v.d);
        let mut dead = vec![];
        for (i, un) in self.u.iter_mut().enumerate() { un.an = (un.an - dt).max(0.0); un.hit = (un.hit - dt).max(0.0); if un.hit <= 0.25 { un.hv += (un.hp.max(0.0) - un.hv) * (dt * 9.0).min(1.0); if un.hp <= 0.0 { if un.die == 0.0 { dead.push(i); } un.die += dt as f32; } } }
        for i in dead { self.dl = 0.0; let e = self.u[i].f.le.clone(); self.vis(Vk::Ring, &e, i, i, 0.8); self.snd.push("die"); if self.mt.gian > 0.0 && self.u[i].foe { for j in self.alive(true) { self.u[j].atk *= 1.0 + self.mt.gian; let (x, y) = (self.u[j].x, self.u[j].y); self.fx.push(Fx { x, y: y - 58.0, s: "Nổi giận".into(), c: hex("#ff9a5a"), t: 1.0, z: 1.0 }); self.vis(Vk::Buff, "hoa", j, j, 0.8); } } }
        self.shake = (self.shake - dt as f32).max(0.0);
        if let Some(b) = self.ban.as_mut() { b.2 -= dt as f32; if b.2 <= 0.0 { self.ban = None; } }
        for e in self.fx.iter_mut() { e.t -= dt as f32 * 1.2; e.y -= 40.0 * dt as f32; }
        self.fx.retain(|e| e.t > 0.0);
        if self.end > 0 { return; }
        self.quan_buoc(dt, auto); self.luat_buoc(dt); let mt = self.mt; let p = self.pt;
        if mt.set > 0.0 { self.set -= dt; if self.set <= 0.0 { self.set = mt.set; let l: Vec<usize> = (0..self.u.len()).filter(|&i| self.u[i].hp > 0.0).collect(); if !l.is_empty() { let i = any(&l); self.dl = 0.0; self.vis(Vk::Hit, "moc", i, i, 0.7); let u = &mut self.u[i]; let m = (u.max * 0.15).round(); u.hp = (u.hp - m).max(1.0); u.hit = 0.25; let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 40.0, s: format!("Sét -{}", m), c: hex("#ffe84a"), t: 1.0, z: 1.6 }); self.shake = self.shake.max(0.25); self.snd.push("thunder"); } } }
        for a in 0..self.u.len() {
            if self.u[a].hp <= 0.0 || self.end > 0 { continue; }
            {
                let un = &mut self.u[a];
                un.slow = (un.slow - dt).max(0.0);
                if un.bf > 0.0 { un.bf -= dt; }
                if un.bn > 0.0 { un.bn -= dt; un.hp -= un.bd * dt; un.bt2 += dt; }
                if un.stun > 0.0 { un.stun -= dt; }
                un.cd -= dt * mt.toc * if un.slow > 0.0 { 0.55 } else { 1.0 } * if un.stun > 0.0 { 0.0 } else { 1.0 };
                if mt.doc > 0.0 { un.hp -= un.max * mt.doc * dt; } if p.giay > 0.0 && !un.foe && un.hp > 0.0 { un.hp = (un.hp + un.max * p.giay * dt).min(un.max); }
            }
            if self.u[a].bt2 >= 1.0 { self.u[a].bt2 = 0.0; let (x, y, d) = (self.u[a].x, self.u[a].y, self.u[a].bd); self.fx.push(Fx { x, y: y - 30.0, s: format!("-{}", d.round()), c: hex("#ff9a5a"), t: 0.8, z: 1.0 }); }
            if (!self.u[a].foe && auto || self.u[a].foe && self.nb.is_some()) && self.u[a].rg >= 100.0 { self.skill(a); } // tâm ma ra chiêu nhanh như chính chủ
            if self.u[a].cd <= 0.0 {
                let es = self.alive(!self.u[a].foe);
                if !es.is_empty() {
                    if self.u[a].rg >= 100.0 && self.u[a].foe { self.skill(a); }
                    else { let (mut n, q) = self.luat_can(a); let ta = !self.u[a].foe; if ta && p.kep > 0.0 && r() < p.kep { n += 1; } for j in 0..n { let es = self.alive(!self.u[a].foe); if es.is_empty() { break; } let t0 = any(&es); let v = self.u[a].atk * q; self.dl = 0.2 + 0.12 * j as f32; self.dmg(a, t0, v, None); if ta && self.u[t0].hp > 0.0 { if p.dot > 0.0 && r() < p.dot { let d = self.u[a].atk * 0.24; let u = &mut self.u[t0]; u.bn = 3.0; u.bd = u.bd.max(d); } if p.cham > 0.0 && r() < p.cham { self.u[t0].slow = self.u[t0].slow.max(3.0); } } } self.dl = 0.0; self.u[a].rg = (self.u[a].rg + 24.0 * mt.no * if ta { 1.0 + p.nog } else { 1.0 }).min(100.0); self.u[a].an = 0.35; }
                }
                self.u[a].cd = (2.4 / (0.6 + self.u[a].spd / 70.0)).max(0.5);
            }
            if self.pt.song && !self.hs { self.song_lai(); }
            if self.alive(true).is_empty() || self.alive(false).is_empty() || self.t > self.lim {
                self.end = if self.alive(true).is_empty() { 1 } else { 2 };
            }
        }
    }
}
