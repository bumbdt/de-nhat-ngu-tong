// Nhiệm vụ ngày, điểm danh, thành tựu, phù lục, trận pháp, công pháp, trang phục, trang trí, linh noãn, phường thị
// (06-mo-rong.js, 08-khu-cho.js, 12-bon-gioi.js)
use crate::data::*;
use crate::economy::*;
use crate::fish::*;
use crate::game::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Day { pub d: String, pub q: Vec<usize>, pub b: BTreeMap<String, f64>, pub ok: BTreeMap<String, u8>, #[serde(rename = "in")] pub got: u8 }

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct MarketItem { pub y: String, pub t: usize, pub k: String, pub r: usize, pub n: f64, pub i: usize, pub c: i64, pub e: Option<Equip>, pub d: f64, pub x: f64, pub s: u8 }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Market { pub t: f64, pub l: Vec<MarketItem> }

/// ngày hôm nay theo giờ máy (y-m-d)
pub fn today() -> String {
    let secs = (now_ms() / 1000.0) as i64 + 7 * 3600; // giờ Việt Nam
    let days = secs.div_euclid(86400);
    // đổi số ngày ra năm-tháng-ngày (thuật toán civil_from_days)
    let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{}-{}-{}", if m <= 2 { y + 1 } else { y }, m, d)
}
/// nhiệm vụ ngày chưa có tính năng thì bỏ (lau rêu, linh tuyền, thỉnh cầu)
const DQ_SKIP: [&str; 1] = ["wipe"];
const ACH_SKIP: [&str; 1] = ["wipe"];
pub fn ach_ok(k: &str) -> bool { !ACH_SKIP.contains(&k) }

// ---- phù lục ----
pub const BFT: [(&str, usize); 6] = [("sach", 0), ("exp", 0), ("an", 1), ("xu", 1), ("dao", 2), ("bien", 3)];
pub fn bf_x(i: usize, tt: usize) -> f64 { (U[tt] * [4.0, 5.0, 4.0, 5.0, 10.0, 14.0][i]).round() }
pub fn bf_m(k: &str, tt: usize) -> f64 { let b = BFT.iter().find(|x| x.0 == k).map_or(0, |x| x.1); (vf(&t("BF")[k][3]) * (1.0 + 0.5 * (tt as f64 - b as f64))).round() }
// ---- trận pháp ----
pub const TRT: [(&str, usize); 6] = [("linh", 0), ("tai", 1), ("mach", 1), ("duong", 2), ("duoc", 2), ("chien", 3)];
// ---- công pháp ----
pub fn kft(k: &str) -> usize { match k { "ngu" | "tam" => 0, "bao" | "thon" => 1, "hoan" | "kiem" => 2, "bat" => 3, "hon" => 4, "to" => 5, _ => 6 } }
pub fn kf_x(k: &str) -> f64 { U[kft(k)] * 45.0 }
// ---- trang phục ----
pub fn oft(k: &str) -> usize { match k { "no" | "non" => 0, "kinh" | "hoa" => 1, "mien" => 2, "kiem" => 3, "lua" => 4, "canh" => 5, _ => 6 } }
pub fn of_x(k: &str) -> f64 { U[oft(k)] * 25.0 }
// ---- trang trí ----
pub fn det(k: &str) -> usize { vi(&t("DE")[k]["r"]) as usize }
pub fn de_price(k: &str) -> f64 { vf(&t("DE")[k]["c"]) }
pub const DP: [f64; 7] = [2.0, 4.0, 7.0, 12.0, 18.0, 26.0, 36.0];
// ---- linh noãn ----
pub const EGG_N: [&str; 7] = ["Linh noãn Phàm", "Linh noãn Linh", "Linh noãn Thánh", "Linh noãn Hoàng", "Linh noãn Đế", "Linh noãn Tổ", "Linh noãn Tiên"];
pub fn egg_o(tt: usize) -> [f64; 7] {
    let base = [25.0, 50.0, 20.0, 4.0, 1.0];
    let mut o = [0.0; 7];
    for n in 0..7 { if n + 1 >= tt { let j = n + 1 - tt; if j < 5 { o[n] = base[j]; } } }
    let s: f64 = o.iter().sum();
    for v in o.iter_mut() { *v = (*v * 100.0 / s * 10.0).round() / 10.0; }
    o
}
pub fn roll_n(o: &[f64]) -> usize { let mut q = r() * o.iter().sum::<f64>(); let mut n = 0; while n < o.len() - 1 { q -= o[n]; if q < 0.0 { break; } n += 1; } n }
pub fn spt(k: &str) -> usize { let c = vf(&sp(k)["c"]); if c < 170.0 { 0 } else if c < 650.0 { 1 } else if c < 1600.0 { 2 } else if c < 4000.0 { 3 } else { 4 } }

impl State {
    pub fn now_bf(&self, k: &str) -> bool { self.bf.get(k).map_or(false, |&e| e > now_ms()) }
    pub fn tr_v(&self, k: &str) -> f64 { if self.tr_a == k { 0.15 + 0.06 * (self.tr_o.get(k).copied().unwrap_or(1).max(1) - 1) as f64 } else { 0.0 } }
    /// trang trí theo loại hiệu ứng: l lớn nhanh, a nở nhanh, p nghỉ ngắn
    pub fn bon(&self, e: &str) -> f64 { self.de.keys().filter(|k| vs(&t("DE")[k.as_str()]["e"]) == e).map(|k| DP[det(k).min(6)]).sum::<f64>() / 100.0 }
    pub fn hatch_ms(&self) -> f64 { 60000.0 / (1.0 + self.bon("a")) / (1.0 + self.tr_v("duong")) / (1.0 + 0.05 * self.dl("al") as f64) * if self.own("ap") { 0.6 } else { 1.0 } / (1.0 + self.dvx("no")) }
    pub fn use_bf(&mut self, k: &str, m: f64) { let cur = self.bf.get(k).copied().unwrap_or(0.0).max(now_ms()); self.bf.insert(k.into(), cur + m * 60000.0); }
    pub fn rnd_k(&self) -> String { let mt = self.max_tier(); let l: Vec<&str> = sp_keys().into_iter().filter(|k| spt(k) <= mt && sp(k)["src"].is_null()).collect(); any(&l).to_string() }
    pub fn egg1(&mut self, k: &str, rr: usize, from: &str) {
        let s = sp(k); let v = || 0.88 + r() * 0.24;
        let g = Gene { r: rr, hu: [r() * 360.0, r() * 360.0], h: vf(&s["h"]) * v(), t: vf(&s["t"]) * v(), d: vf(&s["d"]) * v(),
            p: if rr > 0 && r() < 0.5 { any(&["tiger", "flame", "star", "patch", "dot"]).to_string() } else { vs(&s["p"]).into() },
            z: ((0.85 + r() * 0.3 + rr as f64 * 0.05) * 100.0).round() / 100.0, nm: vs(&t("VAR")[rr][macroquad::rand::gen_range(0, 4)]).into(), x: roll_x(rr), bd: String::new() };
        let t0 = now_ms() + self.hatch_ms();
        self.eggs.push(Egg { k: k.into(), g: Some(g), t: t0, p: from.into(), ..Default::default() });
    }

    // ---- nhiệm vụ ngày ----
    pub fn new_day(&mut self) {
        let td = today();
        if self.day.d == td { return; }
        let mut n: i64 = 7; for c in td.chars() { n = (n.wrapping_mul(31).wrapping_add(c as i64)) & 0xffffffff; if n > 0x7fffffff { n -= 0x100000000; } }
        let dq = t("DQ").as_array().unwrap();
        let mut p: Vec<usize> = (0..dq.len()).filter(|&i| !DQ_SKIP.contains(&vs(&dq[i][0]))).collect();
        let mut q = vec![];
        while q.len() < 4 && !p.is_empty() { n = (n * 16807).abs() % 2147483647; let i = (n as usize) % p.len(); q.push(p.remove(i)); }
        if self.day.got > 0 && !self.day.d.is_empty() {
            // ngắt chuỗi điểm danh nếu bỏ qua một ngày
            let y = { let save = now_ms(); let _ = save; yesterday() };
            if self.day.d != y { self.streak = 0; }
        }
        self.day = Day { d: td, q, b: self.st.clone(), ok: BTreeMap::new(), got: 0 };
    }
    pub fn dq_n(&self, i: usize) -> f64 { let k = vs(&t("DQ")[i][0]); (self.st.get(k).copied().unwrap_or(0.0) - self.day.b.get(k).copied().unwrap_or(0.0)).max(0.0) }
    pub fn login(&mut self) -> String {
        if self.day.got > 0 { return String::new(); }
        let l = &t("LOGIN")[(self.streak % 7) as usize];
        let mut o = vec![];
        if let Some(x) = l["x"].as_f64() { let (v, g) = self.st_pay2(x); self.add_l(v, g); o.push(format!("{} {}", fmt_num(v), CU[g])); }
        if let Some(n) = l["n"].as_f64() { self.ngoc += n; o.push(format!("{} ngọc", n)); }
        if let Some(m) = l["m"].as_u64() { let c = l["c"].as_u64().unwrap_or(1); let m = (m as usize).min(self.max_tier()); self.med[m] += c as u32; o.push(format!("{} {}", c, vs(&t("MED")[m][0]))); }
        self.day.got = 1; self.streak += 1;
        o.join(", ")
    }
    pub fn dq_claim(&mut self, i: usize) -> String {
        let key = i.to_string();
        if self.day.ok.contains_key(&key) || self.dq_n(i) < vf(&t("DQ")[i][2]) { return String::new(); }
        self.day.ok.insert(key, 1);
        let (v, g) = self.st_pay2(100.0 + self.lv as f64 * 10.0); self.add_l(v, g); self.ngoc += 2.0;
        format!("Nhận {} {} và 2 ngọc.", fmt_num(v), CU[g])
    }
    pub fn ach_v(&self, k: &str) -> f64 { if k == "alb" { self.alb.len() as f64 } else { self.st.get(k).copied().unwrap_or(0.0) } }
    pub fn ach_claim(&mut self, i: usize) -> String {
        let a = &t("ACH")[i]; let k = vs(&a[0]); let tier = self.ach.get(k).copied().unwrap_or(0) as usize;
        if tier >= 3 || self.ach_v(k) < vf(&a[2][tier]) { return String::new(); }
        let n = [3.0, 8.0, 20.0][tier]; self.ngoc += n; self.ach.insert(k.into(), tier as u8 + 1);
        format!("Thành tựu {}: nhận {} ngọc.", vs(&a[1]), n)
    }
    /// số việc có thể nhận thưởng (hiện trên nút Hoạt động)
    pub fn claims_ach(&self) -> usize {
        let a = t("ACH").as_array().unwrap();
        a.iter().filter(|x| { let k = vs(&x[0]); let tr = self.ach.get(k).copied().unwrap_or(0) as usize; ach_ok(k) && tr < 3 && self.ach_v(k) >= vf(&x[2][tr]) }).count()
    }
    pub fn claims(&self) -> usize {
        (if self.day.got > 0 { 0 } else { 1 })
            + self.day.q.iter().filter(|&&i| !self.day.ok.contains_key(&i.to_string()) && self.dq_n(i) >= vf(&t("DQ")[i][2])).count()
            + self.claims_ach()
    }

    // ---- phường thị ----
    pub fn rnd_it(&self, hi: bool) -> MarketItem {
        let mt = self.max_tier();
        let tt = mt.saturating_sub(if r() < 0.35 { 1 } else { 0 });
        let q = r();
        let kfs: Vec<String> = t("KF").as_object().unwrap().keys().filter(|k| kft(k) == tt && !self.kf.contains_key(*k)).cloned().collect();
        let mut it = MarketItem { t: tt, ..Default::default() };
        if q < 0.24 { it.y = "eq".into(); it.e = Some(mk_eq((tt + if hi { 1 } else { 0 }).min(6))); }
        else if q < 0.42 { it.y = "egg".into(); it.k = self.rnd_k(); it.r = (tt + if hi || r() < 0.3 { 1 } else { 0 }).min(6); }
        else if q < 0.62 && !kfs.is_empty() { it.y = "kf".into(); it.k = any(&kfs); }
        else if q < 0.76 { it.y = "rc".into(); it.i = macroquad::rand::gen_range(0, 4); it.c = 1 + macroquad::rand::gen_range(0, 3) as i64; }
        else if q < 0.88 { it.y = "bf".into(); let l: Vec<&str> = BFT.iter().filter(|b| b.1 <= tt && b.0 != "sach").map(|b| b.0).collect(); it.k = any(&l).into(); }
        else { it.y = "vl".into(); it.k = any(&["thao", "khoang", "yd"]).into(); it.c = 4 + macroquad::rand::gen_range(0, 6) as i64; }
        it
    }
    pub fn it_name(it: &MarketItem) -> String {
        match it.y.as_str() {
            "eq" => { let e = it.e.as_ref().unwrap(); format!("{} {} +{}", EQN[e.i], rk_name(e.r), e.v) }
            "egg" => format!("Linh noãn {} ({})", sp_name(&it.k), rk_name(it.r)),
            "ng" => format!("{} ngọc", it.n),
            "kf" => format!("Công pháp {}", vs(&t("KF")[&it.k][0])),
            "bf" => format!("{} {} cấp", vs(&t("BF")[&it.k][0]), TN[it.t]),
            "rc" => format!("{} {}", it.c, rcp_name(it.i, it.t)),
            _ => format!("{} {}", it.c, good_name(&it.k, it.t)),
        }
    }
    pub fn it_v(it: &MarketItem) -> f64 {
        let tt = it.t;
        match it.y.as_str() {
            "eq" => U[tt] * 16.0 + it.e.as_ref().unwrap().v,
            "egg" => U[tt] * 38.0 * (1.0 + 0.6 * (it.r as f64 - tt as f64).max(0.0)),
            "ng" => (it.n * [300.0, 300.0, 400.0, 500.0, 2.0, 1.0, 1.0][tt]).round().max(1.0),
            "kf" => kf_x(&it.k),
            "bf" => { let i = BFT.iter().position(|b| b.0 == it.k).unwrap_or(0); bf_x(i, tt) }
            "rc" => ((if it.i > 0 { U[tt] * [0.0, 4.0, 8.0, 11.0][it.i] } else { vf(&t("MED")[tt][1]) }) * it.c as f64).max(1.0),
            _ => (good_base(&it.k, tt) * it.c as f64).max(1.0),
        }
    }
    pub fn give(&mut self, it: &MarketItem) -> bool {
        match it.y.as_str() {
            "eq" => self.bag.push(it.e.clone().unwrap()),
            "egg" => { if !self.room() { return false; } let k = it.k.clone(); self.egg1(&k, it.r, "phường thị"); }
            "ng" => self.ngoc += it.n,
            "kf" => { self.kf.insert(it.k.clone(), 1); }
            "bf" => { let m = bf_m(&it.k, it.t); let k = it.k.clone(); self.use_bf(&k, m); }
            "rc" => self.rc_give(it.i, it.t, it.c),
            _ => { let k = it.k.clone(); self.put(&k, it.t, it.c); }
        }
        true
    }
    pub fn market(&mut self, force: bool) {
        if !force && self.cho.t > now_ms() && !self.cho.l.is_empty() { return; }
        let mut l = vec![MarketItem { y: "ng".into(), t: self.max_tier(), n: 3.0 + macroquad::rand::gen_range(0, 5) as f64, ..Default::default() }];
        let mut seen = std::collections::HashSet::new();
        for _ in 0..40 { if l.len() >= 7 { break; } let o = self.rnd_it(false); let id = State::it_name(&o); if seen.insert(id) { l.push(o); } }
        for it in l.iter_mut() { let d = [0.9, 0.8, 0.7, 0.6, 0.5][((r() * r() * 5.0) as usize).min(4)]; it.d = d; it.x = (State::it_v(it) * d).round().max(1.0); }
        self.cho = Market { t: now_ms() + 30.0 * 60000.0, l };
    }
}
fn yesterday() -> String {
    // hôm qua theo cùng cách tính với today()
    let secs = (now_ms() / 1000.0) as i64 + 7 * 3600 - 86400;
    let days = secs.div_euclid(86400);
    let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{}-{}-{}", if m <= 2 { y + 1 } else { y }, m, d)
}

/// công pháp: cá có công pháp k (học, bẩm sinh từ huyết mạch/dị biến, hoặc công pháp gộp)
pub fn kfh(f: &Fish, k: &str) -> bool {
    if f.kf == k || f.kf == "hon" || f.kf == "to" || f.kf == "tien" { return true; }
    let a = [f.hm.as_ref().and_then(|h| hx(&h.k)).map(|h| vs(&h[5]).to_string()), f.mu.as_ref().and_then(|u| mu_def(&u.k)).map(|m| vs(&m[5]).to_string())];
    a.iter().flatten().any(|x| x == k || x == "hon")
}
