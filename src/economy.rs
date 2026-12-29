// Bốn giới: tiền tệ, kho vật liệu, khoáng mạch, dược viên, đan phòng, vượt ải, thương hội (12-bon-gioi.js)
use crate::battle::*;
use crate::data::*;
use crate::fish::*;
use crate::game::*;
use serde::{Deserialize, Serialize};

pub const CU: [&str; 4] = ["hạ thạch", "trung thạch", "thượng thạch", "tiên thạch"];
pub const GT: [usize; 7] = [0, 0, 0, 0, 1, 2, 3];
pub const U: [f64; 7] = [20.0, 80.0, 300.0, 1000.0, 8.0, 8.0, 8.0];
pub const RT: [f64; 7] = [10.0, 30.0, 100.0, 300.0, 2.0, 2.0, 2.0];
/// tu vi đan bậc t đầy thêm bao nhiêu phần trăm một cấp
pub const TU_P: [f64; 7] = [15.0, 12.0, 10.0, 8.0, 7.0, 6.0, 5.0];
pub const QUET: u32 = 40;
pub const GM: [f64; 7] = [1.5, 4.0, 8.0, 15.0, 20.0, 25.0, 30.0];
pub const MN: [&str; 7] = ["Hắc Thiết Động", "Linh Đồng Mạch", "Thánh Ngân Cốc", "Hoàng Kim Uyên", "Huyền Ngọc Châu", "Tổ Mạch Thâm Cốc", "Tiên Kim Hải"];
pub const HN: [&str; 7] = ["Thanh Linh Thảo", "Huyết Linh Sâm", "Thánh Tâm Liên", "Hoàng Kim Quả", "Đế Huyết Hoa", "Tổ Long Chi", "Bất Tử Tiên Đằng"];
pub const KN: [&str; 7] = ["Hắc Thiết", "Linh Đồng", "Thánh Ngân", "Hoàng Kim Tinh", "Đế Huyền Ngọc", "Tổ Mạch Tinh", "Tiên Kim"];
pub const TUN: [&str; 7] = ["Dưỡng Sinh Đan", "Tụ Khí Đan", "Thánh Nguyên Đan", "Hoàng Cực Đan", "Đế Nguyên Đan", "Tổ Khí Đan", "Tiên Nguyên Đan"];
/// số món mỗi loại mỗi phẩm Thương hội bán ra trong một ngày
pub const MUA_NGAY: i64 = 30;
pub const GOODS: [(&str, &str); 5] = [("thao", "Thảo dược"), ("khoang", "Khoáng thạch"), ("yd", "Yêu đan"), ("hon", "Yêu hồn"), ("tu", "Tu vi đan")];
pub fn good_base(k: &str, t: usize) -> f64 {
    (match k { "thao" => [5.0, 14.0, 45.0, 140.0, 3.0, 3.0, 3.0], "khoang" => [6.0, 18.0, 60.0, 180.0, 4.0, 4.0, 4.0], "yd" => [15.0, 45.0, 150.0, 450.0, 8.0, 8.0, 8.0], "hon" => [40.0, 120.0, 400.0, 1200.0, 25.0, 25.0, 25.0], _ => [50.0, 150.0, 500.0, 1600.0, 25.0, 25.0, 25.0] })[t]
}
pub fn good_name(k: &str, t: usize) -> String {
    if let Some(j) = crate::loaikiep::vk_tim(k) { return crate::loaikiep::vk_ten(j, t); }
    match k { "thao" => HN[t].into(), "khoang" => KN[t].into(), "yd" => format!("Yêu đan {}", rk_name(t).split(' ').next().unwrap_or("")), "tu" => TUN[t].into(), "hon" => crate::hunt::HON[t].into(),
        "pha" => format!("Phá Cảnh Đan {}", TN[t]), "the" => format!("Thối Thể Đan {}", TN[t]), _ => k.into() }
}
/// tên một bậc giai đoạn và cảnh giới cần để mở
pub fn need_t(t: usize) -> String { if t == 0 { String::new() } else { format!("Cần {}", cg_name(TL5[t] / 10)) } }

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Mine { pub t: usize, pub m: Vec<String>, pub ts: f64, pub v: f64, pub o: f64 }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Plot { pub t: Option<usize>, pub e: f64, pub d: f64, pub w: u8 }

// ---- công thức đan phòng: (khóa kho, tên, nguyên liệu) ----
pub const RCP: [(&str, &str, &[(&str, i64)]); 4] = [
    ("med", "Đan hồi phục", &[("thao", 2)]),
    ("tu", "Tu vi đan", &[("thao", 3), ("yd", 1)]),
    ("pha", "Phá Cảnh Đan", &[("thao", 4), ("yd", 2)]),
    ("the", "Thối Thể Đan", &[("thao", 5), ("yd", 3), ("khoang", 3)]),
];
pub fn rcp_name(i: usize, tt: usize) -> String { if i == 0 { vs(&t("MED")[tt][0]).into() } else { good_name(RCP[i].0, tt) } }
pub fn rcp_desc(i: usize, tt: usize) -> String { match i { 0 => vs(&t("MED")[tt][2]).into(), 1 => format!("Đầy thêm {}% thanh kinh nghiệm", TU_P[tt.min(6)]), 2 => "Thiên kiếp tới: tỉ lệ vượt qua +14%".into(), _ => format!("Mọi chỉ số +{}", 2 + tt) } }

impl State {
    pub fn bal(&self, g: usize) -> f64 { if g == 0 { self.xu } else { self.lt.get(g).copied().unwrap_or(0.0) } }
    pub fn add_l(&mut self, v: f64, g: usize) { let v = v.round(); if g == 0 { self.xu += v } else { if self.lt.len() < 4 { self.lt.resize(4, 0.0); } self.lt[g] += v; } }
    pub fn pay_l(&mut self, v: f64, g: usize) -> bool { if self.bal(g) >= v { self.add_l(-v, g); true } else { false } }
    pub fn my_g(&self) -> usize { let c = self.max_cg(); if c > 42 { 3 } else if c > 33 { 2 } else if c > 18 { 1 } else { 0 } }
    pub fn has(&self, k: &str, t: usize) -> i64 { self.kho.get(k).and_then(|v| v.get(t)).copied().unwrap_or(0) }
    pub fn put(&mut self, k: &str, t: usize, n: i64) { #[cfg(test)] if n > 0 { crate::mophong::THU_NHAP.with(|m| *m.borrow_mut().entry((k.to_string(), t)).or_insert(0) += n); } let v = self.kho.entry(k.into()).or_insert_with(|| vec![0; 7]); if v.len() < 7 { v.resize(7, 0); } v[t] += n; }
    pub fn gain_x(&self) -> f64 { (if self.now_bf("xu") { 2.0 } else { 1.0 }) * (1.0 + self.tr_v("tai")) * (1.0 + 0.05 * self.dl("tb") as f64) * self.db_gain() * self.danh() * (1.0 + self.dvx("da")) }
    /// thưởng theo giai đoạn: [giá trị, loại tiền]
    pub fn st_pay2(&self, v: f64) -> (f64, usize) { let t = self.max_tier(); if t < 4 { ((v * [1.0, 2.0, 4.0, 8.0][t]).round(), 0) } else { ((v / 60.0).round().max(1.0), GT[t]) } }

    // ---------- khoáng mạch ----------
    pub fn mo_cap(&self) -> f64 { if self.tui > 0 { 1440.0 } else { 480.0 } }
    pub fn mo_slot(&self) -> usize { if self.pet("oc") { 4 } else { 3 } }
    pub fn dig_p(f: &Fish) -> f64 { (0.6 + f.sv(0) / 120.0) * (1.0 + 0.15 * f.rk() as f64) * f.bd_v().map_or(1.0, |b| vf(&b["x"]).max(1.0)) * f.hm_f("d") * if crate::extras::kfh(f, "bao") { 1.2 } else { 1.0 } }
    pub fn miners(&self) -> Vec<usize> { self.mo.m.iter().filter_map(|id| self.find(id)).filter(|&i| self.fish[i].tier() >= self.mo.t).collect() }
    pub fn mo_rate(&self) -> f64 { RT[self.mo.t] * self.miners().iter().map(|&i| State::dig_p(&self.fish[i])).sum::<f64>() * self.gain_x() * (1.0 + self.dvx("khoang")) * (1.0 + self.tr_v("mach")) * (1.0 + 0.08 * self.rs("dd") as f64) }
    pub fn mo_now(&self) -> (f64, f64) {
        let m = ((now_ms() - self.mo.ts) / 60000.0).clamp(0.0, self.mo_cap());
        (self.mo.v + self.mo_rate() * m, self.mo.o + self.miners().len() as f64 * m / 2.0)
    }
    pub fn mo_take(&mut self) -> String {
        let (qv, qo) = self.mo_now(); let (v, o) = (qv.floor(), qo.floor()); let t = self.mo.t;
        self.mo.v = qv - v; self.mo.o = qo - o; self.mo.ts = now_ms();
        if v > 0.0 { self.add_l(v, GT[t]); }
        if o > 0.0 { self.put("khoang", t, o as i64); self.st_add("coin", o); }
        if v > 0.0 || o > 0.0 { format!("Thu được {} {}{}", fmt_num(v), CU[GT[t]], if o > 0.0 { format!(" và {} {}", o, KN[t]) } else { String::new() }) } else { String::new() }
    }
    /// một khối khoáng vỡ khi đào tay
    pub fn ore_break(&mut self, t: usize, hi: bool) -> String {
        let v = (RT[t] * 0.5 * (0.7 + r() * 0.6) * self.gain_x() * (1.0 + self.dvx("khoang")) * if hi { 4.0 } else { 1.0 }).round().max(1.0);
        let k = r() < 0.4 || hi; let n0 = r() < 0.012;
        self.add_l(v, GT[t]);
        if k { self.put("khoang", t, 1); }
        self.st_add("coin", 1.0);
        if n0 { self.ngoc += 1.0; }
        format!("+{} {}{}{}", fmt_num(v), CU[GT[t]], if k { format!(", 1 {}", KN[t]) } else { String::new() }, if n0 { ", 1 ngọc" } else { "" })
    }

    // ---------- dược viên ----------
    pub fn plot_x(&self) -> f64 { (300.0 * 2.2f64.powi(self.vuon.len() as i32 - 4)).round() }
    pub fn seed_x(t: usize) -> f64 { (good_base("thao", t) * 1.2).round().max(1.0) }
    pub fn plant(&mut self, i: usize, t: usize) { let d = GM[t] * 60000.0 / (1.0 + self.tr_v("duoc")) / (1.0 + self.dvx("vuon")); let p = &mut self.vuon[i]; p.t = Some(t); p.d = d; p.e = now_ms() + d; p.w = 0; self.st_add("gieo", 1.0); }
    pub fn water(&mut self, i: usize) { let p = &mut self.vuon[i]; p.w = 1; let l = p.e - now_ms(); p.e -= l * 0.25; }
    pub fn reap(&mut self, i: usize) -> (usize, i64) {
        let n = 3 + macroquad::rand::gen_range(0, 3) as i64 + if r() < 0.1 { 3 } else { 0 };
        let t = self.vuon[i].t.unwrap_or(0);
        self.put("thao", t, n); self.st_add("hai", n as f64); self.vuon[i].t = None;
        (t, n)
    }

    // ---------- đan phòng ----------
    pub fn rc_n(&self, i: usize, t: usize) -> i64 { if i == 0 { self.med.get(t).copied().unwrap_or(0) as i64 } else { self.has(RCP[i].0, t) } }
    pub fn rc_give(&mut self, i: usize, t: usize, n: i64) { if i == 0 { if self.med.len() < 7 { self.med.resize(7, 0); } self.med[t] += n as u32; } else { self.put(RCP[i].0, t, n); } }
    pub fn rc_ok(&self, i: usize, t: usize) -> bool { t <= self.max_tier() && RCP[i].2.iter().all(|(k, n)| self.has(k, t) >= *n) }
    pub fn rc_pay(&mut self, i: usize, t: usize) { for (k, n) in RCP[i].2 { self.put(k, t, -n); } }
    /// dùng đan tự luyện lên cá; trả về thông báo
    pub fn use_pill(&mut self, fi: usize, d: &str, t: usize) -> String {
        if self.has(d, t) <= 0 { return String::new(); }
        self.put(d, t, -1);
        let f = &mut self.fish[fi];
        let m = match d {
            "tu" => { let v = f.need() * TU_P[t.min(6)] / 100.0 * 0.4f64.powi(f.tier() as i32 - t as i32); State::add_exp(f, v); "linh khí cuộn trào" }
            "pha" => { f.hk = 1; "đã sẵn sàng đột phá" }
            _ => { for v in f.s.iter_mut() { *v += 2.0 + t as f64; } *f.extra.entry("td").or_insert(0.into()) = (f.extra.get("td").and_then(|v| v.as_i64()).unwrap_or(0) + 1).into(); "thân thể cường tráng hơn" }
        };
        format!("{} dùng đan, {}.", f.n, m)
    }

    /// quét ải: mỗi ngày QUET lượt, còn lại bao nhiêu
    pub fn quet_con(&self) -> u32 { let m = QUET + self.dvx("quet").round() as u32; if self.quet.d == crate::extras::today() { m.saturating_sub(self.quet.n) } else { m } }
    pub fn quet_dung(&mut self) { let d = crate::extras::today(); if self.quet.d != d { self.quet = crate::final_::Evd { d, n: 0 }; } self.quet.n += 1; }
    pub fn gate(&self, c: u32) -> bool { (c == 18 || c == 33 || c == 42) && (self.ai < c * 5 || self.cong_boss(c).is_some()) }
    /// đội ra trận; con đang lịch luyện vẫn gọi về đánh được, chỉ con đi thám hiểm là không
    pub fn team_a(&self) -> Vec<usize> { self.team.iter().filter_map(|id| self.find(id)).filter(|&i| { let f = &self.fish[i]; f.tk != "xa" && f.ill.is_empty() && f.hg >= 15.0 && f.bq == 0 }).take(3).collect() }
    /// thưởng ải c cửa s; sweep: quét lại
    pub fn ai_win(&mut self, c: u32, s: u32, sweep: bool) -> String {
        let t = ai_t(c); let g = GT[t]; let b = s == 4;
        let in0 = (c as f64 - 1.0) - (TL5[t] / 10) as f64;
        let v = (RT[t] * 2.5 * (1.0 + 0.06 * in0) * (1.0 + 0.1 * s as f64) * if b { 3.0 } else { 1.0 } * self.gain_x() * if sweep { 0.7 } else { 1.0 }).round().max(1.0);
        let yd = if b { 3 } else if r() < 0.7 { 1 } else { 0 };
        let kh = if r() < 0.5 { 1 } else { 0 };
        self.add_l(v, g);
        let mut o = vec![format!("{} {}", fmt_num(v), CU[g])];
        let first = !sweep && self.ai == (c - 1) * 5 + s;
        if yd > 0 { self.put("yd", t, yd); o.push(format!("{} {}", yd, good_name("yd", t))); }
        if kh > 0 { self.put("khoang", t, 1); o.push(format!("1 {}", KN[t])); }
        if first { self.ai += 1; self.st_add("ai", 1.0); if b { let n = 1.0 + g as f64; self.ngoc += n; o.push(format!("{} ngọc", n)); } }
        if !sweep && (b || r() < 0.12) && self.bag.len() < 60 {
            let rr = (t as i64 - if r() < 0.5 { 1 } else { 0 }).clamp(0, 6) as usize;
            let e = mk_eq(rr); o.push(format!("{} {}", EQN[e.i], rk_name(e.r))); self.bag.push(e);
        }
        let lv = (c - 1) * 10 + s * 2 + 1;
        for i in self.team_a() { let f = &mut self.fish[i]; let v = f.need() * 0.06 * (1.15 - (f.lv as f64 - lv as f64) / 22.0).clamp(0.04, 1.4) * if sweep { 0.8 } else { 1.0 }; State::add_exp(f, v); f.tm += 0.5; }
        self.st_add("giet", 1.0);
        o.join(", ")
    }

    // ---------- thương hội ----------
    pub fn g_px(k: &str, t: usize, o: i64) -> f64 {
        let h = GOODS.iter().position(|g| g.0 == k).unwrap_or(0) as f64 * 13.0 + t as f64 * 7.0;
        let x = (now_ms() / 1.8e6).floor() - o as f64;
        0.62 + 1.0 * (0.5 + 0.5 * (x * 1.7 + h).sin() * 0.55 + 0.5 * (hsh((x as i64 % 9973) as f64, h) - 0.5) * 0.9)
    }
    pub fn sel_x(k: &str, t: usize) -> f64 { (good_base(k, t) * State::g_px(k, t, 0)).round().max(1.0) }
    pub fn buy_x(k: &str, t: usize) -> f64 { (good_base(k, t) * State::g_px(k, t, 0) * 1.15).ceil().max(2.0) }

    /// Thương hội mỗi ngày chỉ bán ra bấy nhiêu món mỗi loại, mỗi phẩm: hôm nay còn mua được mấy món
    pub fn mua_con(&self, k: &str, t: usize) -> i64 { (MUA_NGAY - self.day.ok.get(&format!("m{}{}", k, t)).copied().unwrap_or(0) as i64).max(0) }
    /// mua n món ở Thương hội, thiếu tiền hoặc hết hàng thì thôi
    pub fn mua(&mut self, k: &str, t: usize, n: i64) -> bool { let n = n.min(self.mua_con(k, t)); if n <= 0 || t > self.max_tier() || !self.pay_l(State::buy_x(k, t) * n as f64, GT[t]) { return false; } self.put(k, t, n); *self.day.ok.entry(format!("m{}{}", k, t)).or_insert(0) += n as u8; true }

    /// rương: trả về mô tả phần thưởng
    pub fn chest(&mut self, t: usize, hi: bool) -> String {
        let q = r(); let rr = (t + if hi || r() < 0.12 { 1 } else { 0 }).min(6);
        if q < 0.22 { let e = mk_eq(rr); let s = format!("{} {}", EQN[e.i], rk_name(e.r)); self.bag.push(e); return s; }
        if q < 0.4 { let i = macroquad::rand::gen_range(0, 4); let c = if hi { 3 } else { 2 }; self.rc_give(i, t, c); return format!("{} {}", c, rcp_name(i, t)); }
        if q < 0.58 { let k = any(&["thao", "khoang", "yd"]); let c = if hi { 14 } else { 8 }; self.put(k, t, c); return format!("{} {}", c, good_name(k, t)); }
        let x = (U[t] * if hi { 24.0 } else { 14.0 } * (0.6 + r() * 0.9)).round().max(1.0);
        self.add_l(x, GT[t]);
        format!("{} {}", fmt_num(x), CU[GT[t]])
    }
}

/// ba loại chính (công, máu, linh lực) dễ rơi hơn ba loại phụ
pub fn mk_eq(rr: usize) -> Equip { Equip { i: if r() < 0.70 { macroquad::rand::gen_range(0, 3) } else { macroquad::rand::gen_range(3, 6) }, r: rr, v: (4.0 + rr as f64 * 7.0 + r() * 6.0).round(), p: 0 } }
pub fn hsh(a: f64, b: f64) -> f64 { let x = (a * 127.1 + b * 311.7).sin() * 43758.5453; x - x.floor() }
/// cảnh giới c thuộc giới nào
pub fn gioi_c(c: u32) -> usize { crate::fish::GV_TRAN.iter().position(|z| c <= *z).unwrap_or(3) }
pub fn ai_c(n: u32) -> u32 { n / 5 + 1 }
pub fn t_of_c(c: u32) -> usize { let mut t = 0; while t < 6 && c * 10 >= TL5[t + 1] { t += 1; } t }
pub fn ai_t(c: u32) -> usize { t_of_c(c.saturating_sub(1)) }

/// quân địch ở ải c, cửa s
pub fn ai_foes(c: u32, s: u32) -> Vec<Unit> {
    let boss = s == 4; let lv = (c - 1) * 10 + s * 2 + 1; let k0 = c - 1;
    let sf = 24.0 + lv as f64 / 6.0 + 2.0 * k0 as f64;
    // từ Thánh Tôn trở lên địch mạnh nhanh hơn, vì lúc đó đàn cá đã nhiều phẩm cao và pháp bảo tốt
    // bộ chiêu đánh mới (1.23.0) làm đội người chơi khỏe hơn, nên địch cũng khỏe thêm tới 12%
    let p = (1.0 + 0.12 * (c as f64 / 18.0).min(1.0)) * (1.0 + 0.024 * (c as f64 - 12.0).max(0.0)) * (1.0 + 0.32 * k0 as f64 + 0.025 * (lv % 10) as f64) * if c == 1 { 0.5 + 0.04 * s as f64 } else { 1.0 };
    // giới vực, cộng thêm phần dày hơn hẳn của Tam Tiên Giới và Vô Thượng
    let (gh, ga) = if c > 42 { (1.5, 1.2) } else if c > 33 { (1.3, 1.12) } else { (1.0, 1.0) }; let p = p * gv(c);
    let n = if boss { 1 } else if c == 1 { 1 + if s > 1 { 1 } else { 0 } } else if s > 0 { 3 } else { 2 };
    let ks = sp_keys(); let rr = (c / 8).min(6) as usize;
    let m = if c == 1 { 0.8 } else { 1.0 + 0.07 * s as f64 } / (n as f64).powf(0.62);
    (0..n).map(|i| {
        let k = ks[((c * 11 + s * 5 + i * 3) as usize) % ks.len()];
        let mut f = Fish::new(k); f.n = sp_name(k).into();
        let mut g = Gene { r: rr, hu: [r() * 360.0, r() * 360.0], h: vf(&sp(k)["h"]), t: vf(&sp(k)["t"]), d: vf(&sp(k)["d"]), p: vs(&sp(k)["p"]).into(), z: 1.0, nm: String::new(), x: roll_x(rr), bd: "hac".into() };
        if rr > 0 { g.z = 1.0 + rr as f64 * 0.05; }
        f.g = Some(g); f.cg = k0.min(9); f.le = LE_KEYS[((c + s + i * 2) % 5) as usize].into(); f.pn = "hung".into(); f.lv = lv;
        let hp = (80.0 + sf * 4.0) * p * m * if boss { 3.1 } else { 1.6 } * if c < 2 { 1.0 } else { 1.7 * (1.0 + 0.085 * c as f64) } * gh;
        let atk = (8.0 + sf * 0.45) * p * m * if boss { 1.75 } else { 1.35 } * if c < 2 { 1.0 } else { 1.0 + 0.045 * c as f64 } * if c < 4 { 0.7 + 0.075 * c as f64 } else { 1.0 } * ga;
        unit(f, [hp, atk, (5.0 + sf * 0.4) * p * m, 42.0 + lv as f64 * 0.12], true, boss)
    }).collect()
}
pub fn cp_u(u: &Unit) -> f64 { (u.hp * 0.25 + u.atk * 4.0 + u.lin * 3.0 + u.spd).round() }
