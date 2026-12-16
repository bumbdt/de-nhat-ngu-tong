// Cá (đệ tử): gen, độ hiếm, ngoại hình, chỉ số, tâm trạng, kết đạo lữ. Chuyển từ 01-khoi-dau.js, 07-tu-tien.js, 07b-tuyet-ky.js
use crate::data::*;
use macroquad::prelude::Color;
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub fn r() -> f64 { gen_range(0.0f64, 1.0) }
pub fn any<T: Clone>(a: &[T]) -> T { a[gen_range(0, a.len())].clone() }
pub fn now_ms() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}
fn clamp(v: f64, a: f64, b: f64) -> f64 { v.max(a).min(b) }

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Gene {
    pub r: usize,
    pub hu: [f64; 2],
    pub h: f64,
    pub t: f64,
    pub d: f64,
    pub p: String,
    pub z: f64,
    pub nm: String,
    pub x: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub bd: String,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Fish {
    pub id: String,
    pub k: String,
    pub n: String,
    pub x: f32,
    pub y: f32,
    pub hg: f32,
    pub joy: f32,
    pub ill: String,
    pub ill_t: f64,
    pub lv: u32,
    pub xp: f64,
    pub cg: u32,
    pub tm: f32,
    pub g: Option<Gene>,
    pub s: Vec<f64>,
    pub pn: String,
    pub le: String,
    pub le2: String,
    pub pa: Vec<String>,
    pub cd: f64,                     // hết nghỉ kết đạo lữ (ms)
    pub cdn: BTreeMap<String, f64>,  // hồi chiêu hoạt động chơi (ms)
    pub tk: String,                  // hồ đang ở
    /// các trường của bản web chưa dùng tới, giữ nguyên khi lưu
    #[serde(flatten)]
    pub extra: Map<String, Value>,
    // ---- chỉ dùng khi chạy ----
    #[serde(skip)] pub vx: f32,
    #[serde(skip)] pub vy: f32,
    #[serde(skip)] pub tx: f32,
    #[serde(skip)] pub ty: f32,
    #[serde(skip)] pub face: f32,
    #[serde(skip)] pub wt: f32,
    #[serde(skip)] pub ph: f32,
    #[serde(skip)] pub coin_t: f32,
    #[serde(skip)] pub ex: f32,  // vừa vui (tim)
    #[serde(skip)] pub zz: f32,  // đang ngủ
}

pub fn new_id() -> String {
    const C: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    (0..7).map(|_| C[gen_range(0, C.len())] as char).collect()
}
pub fn roll_s(n: usize) -> Vec<f64> { (0..6).map(|_| (14.0 + r() * 26.0 + n as f64 * 8.0).round()).collect() }
// đột biến: r râu, s sừng, m bờm, b vây bướm, k đuôi đôi
pub fn roll_x(n: usize) -> String { "rsmbk".chars().filter(|_| r() < 0.04 + n as f64 * 0.06).collect() }

impl Fish {
    pub fn new(k: &str) -> Fish {
        let nm = t("NM");
        let names: Vec<&str> = nm.as_array().map(|a| a.iter().map(vs).collect()).unwrap_or(vec!["Bống"]);
        let mut f = Fish { k: k.into(), n: any(&names).to_string(), x: (0.2 + r() * 0.6) as f32, y: (0.25 + r() * 0.4) as f32,
            hg: 65.0, joy: 60.0, lv: 1, ..Default::default() };
        f.ensure();
        f
    }
    pub fn ensure(&mut self) {
        if self.id.is_empty() { self.id = new_id(); }
        if sp(&self.k).is_null() || t("SP")[&self.k].is_null() { self.k = "bay".into(); }
        if self.s.len() != 6 { self.s = roll_s(self.rk()); }
        if t("PN")[&self.pn].is_null() { self.pn = any(&PN_KEYS).into(); }
        if t("LE")[&self.le].is_null() { self.le = any(&LE_KEYS).into(); }
        if self.lv == 0 { self.lv = 1; }
        if self.tk.is_empty() { self.tk = "chinh".into(); }
        if let Some(g) = &mut self.g { if g.z <= 0.0 { g.z = 1.0; } }
        if self.face == 0.0 { self.init_rt(); }
    }
    pub fn init_rt(&mut self) {
        self.face = if r() < 0.5 { 1.0 } else { -1.0 };
        self.tx = self.x; self.ty = self.y;
        self.ph = (r() * 6.0) as f32;
        self.coin_t = (8.0 + r() * 17.0) as f32;
    }
    pub fn rk(&self) -> usize { self.g.as_ref().map_or(0, |g| g.r.min(6)) }
    pub fn bd(&self) -> &str { self.g.as_ref().map_or("", |g| if t("BD")[&g.bd].is_null() { "" } else { g.bd.as_str() }) }
    pub fn bd_v(&self) -> Option<&'static Value> { let b = self.bd(); if b.is_empty() { None } else { Some(&t("BD")[b]) } }
    pub fn bd_bad(&self) -> bool { self.bd_v().map_or(false, |v| !v["bad"].is_null()) }
    pub fn full_name(&self) -> String { format!("{}{}", sp_name(&self.k), self.g.as_ref().map_or(String::new(), |g| format!(" {}", g.nm))) }
    pub fn stage(&self) -> usize { if self.lv >= 10 { 2 } else if self.lv >= 5 { 1 } else { 0 } }
    pub fn tier(&self) -> usize { let mut t = 0; while t < 6 && self.lv >= TL5[t + 1] { t += 1; } t }
    pub fn cap_l(&self) -> u32 { if self.cg > 0 { (self.cg * 10 + 9).min(459) } else { 10 } }
    pub fn need(&self) -> f64 { need_x(self.lv) }
    pub fn full9(&self) -> bool { self.cg > 0 && self.lv == self.cg * 10 + 9 && self.xp >= self.need() }
    pub fn size(&self) -> f32 { (vf(&sp(&self.k)["s"]) as f32) * [0.6, 0.82, 1.1][self.stage()] * self.g.as_ref().map_or(1.0, |g| g.z as f32) }
    pub fn sv(&self, i: usize) -> f64 { self.s.get(i).copied().unwrap_or(20.0).round() }
    pub fn bl(&self) -> usize { let bl = [0.0, 30.0, 100.0, 250.0, 500.0]; let mut n = 0; while n < 4 && self.tm as f64 >= bl[n + 1] { n += 1; } n }
    pub fn worth(&self) -> f64 {
        let bdg = self.bd_v().map_or(1.0, |v| vf(&v["g"]));
        (vf(&sp(&self.k)["c"]) * wm(self.rk()) * [0.4, 0.9, 1.7][self.stage()] * if self.ill.is_empty() { 1.0 } else { 0.5 } * bdg * (1.0 + 0.3 * self.cg as f64)).round()
    }
    /// tên cảnh giới chi tiết (kyOf)
    pub fn realm(&self) -> String {
        let c = self.cg; let q = self.lv % 10;
        if c == 0 { return cg_name(0).into(); }
        let n12 = 1 + q * 11 / 9;
        if c == 32 { return format!("Thượng Thần {} Đồ Đằng", n12); }
        if c == 33 { return format!("{} {} Thiên Mệnh", if self.pn == "hung" { "Ma Thần" } else if self.pn == "minh" || self.pn == "hien" { "Tiên Vương" } else { "Đại Đế" }, n12); }
        let sub = &t("SUB")[c.to_string()];
        if let Some(b) = sub.as_array() {
            let x = vs(&b[(q as usize * b.len() / 10).min(b.len() - 1)]);
            return if c == 17 || c == 42 { format!("{} {}", x, cg_name(c)).trim().to_string() } else { format!("{} {}", cg_name(c), x) };
        }
        format!("{} {}", cg_name(c), if self.lv >= 459 { "viên mãn" } else if q < 3 { "sơ kỳ" } else if q < 6 { "trung kỳ" } else if q < 9 { "hậu kỳ" } else { "đỉnh phong" })
    }
    // ---- chiến lực (bst, cp) ----
    pub fn pw(&self) -> f64 {
        (1.0 + 0.32 * self.cg as f64 + 0.025 * (self.lv % 10) as f64) * (1.0 + 0.14 * self.rk() as f64) * [0.5, 0.75, 1.0][self.stage()]
    }
    pub fn bst(&self) -> [f64; 4] {
        let p = self.pw();
        let b = self.bd();
        let hp = (80.0 + self.sv(1) * 4.0) * p * if self.pn == "hien" { 1.1 } else { 1.0 } * if b == "lon" { 1.3 } else { 1.0 };
        let atk = (8.0 + self.sv(0) * 0.45) * p * if self.pn == "hung" { 1.15 } else { 1.0 } * if b == "hac" { 1.25 } else { 1.0 };
        let lin = (5.0 + self.sv(3) * 0.4) * p * if b == "luu" { 1.3 } else { 1.0 };
        let spd = (30.0 + self.sv(2)) * if self.pn == "hieu" { 1.15 } else { 1.0 } * if b == "ti" { 1.3 } else { 1.0 };
        [hp, atk, lin, spd]
    }
    pub fn cp(&self) -> f64 { let b = self.bst(); (b[0] * 0.25 + b[1] * 4.0 + b[2] * 3.0 + b[3]).round() }

    pub fn exp_rate(&self, school: usize, decor: usize) -> f64 {
        if !self.ill.is_empty() || self.hg < 5.0 { return 0.0; }
        0.45 * if school > 2 { 1.15 } else { 1.0 } * if self.joy > 70.0 { 1.25 } else { 1.0 } * (1.0 + 0.02 * decor as f64)
            * self.lv as f64 * (1.0 + self.sv(5) / 300.0) * if self.pn == "minh" { 1.3 } else { 1.0 }
            * if self.tk == "con" { 1.5 } else { 1.0 } * if self.bd() == "song" { 1.2 } else { 1.0 }
            * if self.hg < 25.0 { 0.6 } else { 1.0 }
    }
    /// đồ ăn quá cấp: không ăn; kém 2 bậc trở lên: chỉ ăn khi quá đói
    pub fn can_eat(&self, k: &str) -> bool {
        match fo_tier(k) { None => true, Some(t) => { let q = self.tier(); t <= q && (t + 1 >= q || self.hg < 25.0) } }
    }
    /// (no, kinh nghiệm, vui) khi ăn một viên
    pub fn food_for(&self, k: &str) -> (f64, f64, f64) {
        let q = fo(k);
        let (no, gr, vui) = (vf(&q["no"]), vf(&q["gr"]), vf(&q["vui"]));
        match fo_tier(k) {
            None => (no, gr * 0.5, vui),
            Some(t) => {
                let d = self.tier().saturating_sub(t).min(6);
                (no * [1.0, 0.6, 0.35, 0.2, 0.12, 0.08, 0.05][d], gr * [1.0, 0.35, 0.1, 0.04, 0.02, 0.01, 0.01][d] * (1.0 + 0.6 * t as f64), vui * if d > 0 { 0.4 } else { 1.0 })
            }
        }
    }
    pub fn mood(&self) -> (&'static str, &'static str, bool) {
        match self.ill.as_str() {
            "bung" => return ("Đầy bụng", "Ăn quá no nên bị bệnh. Cho ăn rau, uống thuốc, hoặc để cá nhịn một lúc.", true),
            "ma" => return ("Tẩu hỏa nhập ma", "Linh khí chạy loạn sau khi đột phá hỏng. Uống thuốc đúng giai đoạn, hoặc chờ 10 phút.", true),
            "kiep" => return ("Kiếp thương", "Bị thiên lôi đánh trọng thương. Uống thuốc đúng giai đoạn, hoặc chờ 10 phút.", true),
            "" => {}
            _ => return ("Bệnh", "Uống thuốc hoặc chờ một lúc.", true),
        }
        if self.hg < 5.0 { return ("Đói lả", "Cá sắp kiệt sức, cho ăn ngay nhé.", true); }
        if self.hg < 25.0 { return ("Đói", "Cá đói, tu luyện sẽ chậm lại.", true); }
        if self.ex > 0.0 { return ("Hạnh phúc", "Cá vừa được ăn ngon hoặc vuốt ve.", false); }
        if self.hg > 100.0 { return if self.lv < 10 { ("Quá no", "Ăn thêm nữa là dễ đầy bụng đấy.", true) } else { ("No căng", "Cá no căng, không cần ăn thêm.", false) }; }
        if self.zz > 0.0 { return ("Đang ngủ", "Suỵt, cá đang chợp mắt. Có mồi là dậy.", false); }
        if self.joy < 25.0 { return ("Buồn", "Vuốt ve và cho ăn ngon để cá vui lên.", true); }
        if self.joy > 70.0 { return ("Hạnh phúc", "Cá vui nên tu luyện nhanh hơn 25%.", false); }
        if self.hg > 75.0 { return ("No bụng", "Cá no nê, chưa cần ăn thêm.", false); }
        ("Bình thường", "Cá đang khỏe.", false)
    }
    /// lý do chưa kết đạo lữ được (rỗng = được)
    pub fn why(&self) -> String {
        if self.lv < 10 { return format!("Cấp {}/10", self.lv); }
        if self.bd() == "vo" { return "Vô sinh".into(); }
        if !self.ill.is_empty() { return "Đang bệnh".into(); }
        if self.hg < 25.0 { return "Đang đói".into(); }
        if self.cd > now_ms() { return format!("Nghỉ {} giây", ((self.cd - now_ms()) / 1000.0).ceil()); }
        String::new()
    }
}

// ---------------- ngoại hình ----------------
#[derive(Clone)]
pub struct Look {
    pub a: Color, pub b: Color, pub f: Color, pub k: Color,
    pub m: Vec<Color>,   // dải màu thân (nếu có)
    pub fm: Vec<Color>,  // dải màu vây (nếu có)
    pub h: f32, pub t: f32, pub d: f32, // hệ số so với dáng gốc của loài
    pub p: String,
    pub x: String,
    pub r: usize,
    pub bd: String,
}

pub fn look(f: &Fish) -> Look {
    let s = sp(&f.k);
    let base = Look { a: hex(vs(&s["a"])), b: hex(vs(&s["b"])), f: hex(vs(&s["f"])), k: hex(vs(&s["k"])), m: vec![], fm: vec![],
        h: 1.0, t: 1.0, d: 1.0, p: vs(&s["p"]).into(), x: String::new(), r: 0, bd: String::new() };
    let Some(o) = &f.g else { return base };
    let (h0, t0, d0) = (vf(&s["h0"]).max(0.05), vf(&s["t0"]).max(0.05), vf(&s["d0"]).max(0.05));
    let rr = o.r as f64;
    let mut q = Look { h: (o.h / h0) as f32, t: (o.t * (1.0 + 0.07 * rr) / t0) as f32, d: (o.d * (1.0 + 0.1 * rr) / d0) as f32, p: o.p.clone(), x: o.x.clone(), r: o.r, ..base };
    let (x, y) = (o.hu[0], o.hu[1]);
    let hs = hsl;
    match o.r {
        0 => { q.a = hs(x, 44., 36.); q.b = hs(x + 18., 34., 78.); q.f = hs(y, 40., 52.); q.k = hs(y + 25., 46., if o.p == "star" { 82. } else { 30. }); }
        1 => { q.a = hs(x, 58., 34.); q.b = hs(x + 16., 46., 80.); q.f = hs(y, 52., 54.); q.k = hs(x + 170., 42., 82.); q.fm = vec![hs(y, 40., 78.), hs(y, 58., 42.)]; }
        2 => { q.a = hs(x, 62., 32.); q.b = hs(x + 30., 50., 70.); q.f = hs(y, 60., 56.); q.k = hs(y + 30., 60., 80.); q.m = vec![hs(x + 45., 58., 38.), hs(x, 64., 32.), hs(x - 25., 60., 44.)]; q.fm = vec![hs(y + 25., 70., 80.), hs(y, 62., 50.), hs(x, 60., 30.)]; }
        3 => { q.a = hs(28., 62., 30.); q.b = hs(40., 60., 76.); q.f = hs(y, 58., 54.); q.k = hs(x, 50., 78.); q.m = vec![hs(18., 62., 28.), hs(30., 66., 40.), hs(x, 44., 42.)]; q.fm = vec![hex("#ffe6b8"), hs(26., 62., 46.), hs(y, 50., 30.)]; }
        4 => { q.a = hex("#8a5a14"); q.b = hex("#f6e2a8"); q.f = hex("#e8c06a"); q.k = hs(x, 60., 32.); q.m = ["#7a4a10", "#b98424", "#e6bf62", "#f3dc9a"].iter().map(|c| hex(c)).collect(); q.fm = vec![hex("#fff1c4"), hex("#e0ae4a"), hs(x, 55., 34.)]; }
        5 => { q.a = hex("#1c1230"); q.b = hex("#5a3f90"); q.f = hex("#8f68d8"); q.k = hex("#f0d080"); q.m = ["#0f0a1c", "#2c1a52", "#4a2f86", "#1a1030"].iter().map(|c| hex(c)).collect(); q.fm = vec![hex("#f4dc98"), hex("#8a5ad8"), hex("#1f1238")]; }
        _ => { q.a = hex("#cfdbe4"); q.b = hex("#ffffff"); q.f = hex("#eaf2f8"); q.k = hs(x, 55., 62.); q.m = ["#b8cad8", "#eef5fa", "#dfe9f2", "#ffffff"].iter().map(|c| hex(c)).collect(); q.fm = vec![hex("#ffffff"), hs(y, 45., 86.), hs(x, 38., 74.)]; }
    }
    let c: Option<(Vec<Color>, Vec<Color>, Color)> = match o.bd.as_str() {
        "bach" => Some((vec![hex("#f3e6e4"), hex("#fffaf8"), hex("#f6eeea")], vec![hex("#ffe9e8"), hex("#f3cfd0")], hex("#e8b4b8"))),
        "hac" => Some((vec![hex("#17131f"), hex("#0c0a12"), hex("#241b33")], vec![hex("#5a4a86"), hex("#15101f")], hex("#4a3a70"))),
        "kim" => Some((vec![hex("#7a4c08"), hex("#d9a32e"), hex("#f7dd8c"), hex("#fff3c4")], vec![hex("#fff0b8"), hex("#c98f22")], hex("#fff6d8"))),
        "luu" => Some((vec![hex("#bfe6ea"), hex("#e6fbfa"), hex("#cfe9f3")], vec![hex("#f4ffff"), hex("#b4dfe6")], hex("#ffffff"))),
        "song" => Some((vec![hs(x, 52., 40.), hs(x, 50., 44.), hex("#1b1a22"), hex("#15141c")], vec![hex("#2a2832"), hs(x, 50., 46.)], hs(x, 40., 70.))),
        _ => None,
    };
    if let Some((m, fm, k)) = c {
        q.f = fm[0]; q.k = k; q.a = m[0]; q.b = m[1]; q.m = m; q.fm = fm; q.bd = o.bd.clone();
    }
    if vs(&s["src"]) == "mu" { q.a = hex(vs(&s["a"])); q.b = hex(vs(&s["b"])); q.f = hex(vs(&s["f"])); q.k = hex(vs(&s["k"])); }
    q
}

// ---------------- kết đạo lữ ----------------
pub fn kin(a: &Fish, b: &Fish) -> bool {
    a.pa.contains(&b.id) || b.pa.contains(&a.id) || (!a.pa.is_empty() && a.pa.iter().any(|i| b.pa.contains(i)))
}
pub fn le_rel(a: &Fish, b: &Fish) -> &'static str {
    let sinh = t("SINH"); let lk = t("LK");
    if vs(&sinh[&a.le]) == b.le || vs(&sinh[&b.le]) == a.le { "sinh" }
    else if vs(&lk[&a.le]) == b.le || vs(&lk[&b.le]) == a.le { "khac" }
    else if a.le == b.le { "dong" } else { "" }
}
/// tỉ lệ đậu thai (%)
pub fn succ(a: &Fish, b: &Fish) -> f64 {
    let t5 = [60.0, 50.0, 41.0, 33.0, 26.0, 19.0, 13.0, 13.0];
    let av = (a.rk() + b.rk()) as f64 / 2.0; let i = av.floor() as usize;
    let base = t5[i] + (t5[i + 1] - t5[i]) * (av - i as f64);
    clamp(base + (a.sv(4) + b.sv(4) - 50.0) * 0.12 + if a.joy > 70.0 && b.joy > 70.0 { 6.0 } else { 0.0 } + 1.5 * (a.bl() + b.bl()) as f64
        + if a.k != b.k { -12.0 } else { 0.0 } + if a.pn == "tinh" || b.pn == "tinh" { 6.0 } else { 0.0 } - if kin(a, b) { 25.0 } else { 0.0 }, 5.0, 95.0).round()
}
/// tỉ lệ dị tướng (%)
pub fn mut_p(a: &Fish, b: &Fish) -> f64 {
    ((4.0f64 + if a.k != b.k { 3.0 } else { 0.0 } + if a.bd().is_empty() { 0.0 } else { 3.0 } + if b.bd().is_empty() { 0.0 } else { 3.0 } + if kin(a, b) { 10.0 } else { 0.0 }) * 10.0).round().min(600.0) / 10.0
}
/// tỉ lệ ra từng phẩm (%)
pub fn odds(a: &Fish, b: &Fish) -> [f64; 7] {
    let e = clamp((a.rk() + b.rk()) as f64 / 2.0 + (if a.k != b.k { 0.2 } else { 0.0 } + if a.joy > 70.0 && b.joy > 70.0 { 0.2 } else { 0.0 } + 0.05 * (a.bl() + b.bl()) as f64).min(0.9), 0.0, 6.0);
    let i = e.floor() as usize; let u = e - i as f64; let j = (i + 1).min(6);
    let od = t("ODDS");
    let mut o = [0.0; 7];
    for n in 0..7 { o[n] = vf(&od[i][n]) * (1.0 - u) + vf(&od[j][n]) * u; }
    o
}
pub fn price(a: &Fish, b: &Fish) -> f64 { 100.0 * (1.0 + (a.rk() + b.rk()) as f64).powi(2) }
pub fn rest_ms(f: &Fish, ok: bool) -> f64 { 45000.0 * (1.0 + 0.4 * f.rk() as f64) * if f.pn == "tinh" { 0.6 } else { 1.0 } / (1.0 + f.sv(4) / 150.0) * if ok { 1.0 } else { 0.5 } }
pub const HATCH_MS: f64 = 60000.0;

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Egg {
    pub k: String,
    pub g: Option<Gene>,
    pub s: Vec<f64>,
    pub pn: String,
    pub le: String,
    pub le2: String,
    pub pa: Vec<String>,
    pub t: f64,   // lúc nở (ms)
    pub p: String,
    pub tl: u32,  // truyền thừa tu vi
    pub sinh: bool,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn breed_genes(a: &Fish, b: &Fish) -> Egg {
    let o = odds(a, b);
    let mut q = r() * 100.0; let mut n = 0;
    while n < 6 { q -= o[n]; if q < 0.0 { break; } n += 1; }
    let (par, oth) = if r() < 0.5 { (a, b) } else { (b, a) };
    let (la, lb) = (look(a), look(b));
    let hue = |f: &Fish| -> [f64; 2] { match &f.g { Some(g) => g.hu, None => { let h = &t("HUE")[&f.k]; [vf(&h[0]), vf(&h[1])] } } };
    let mut_h = |h: f64| if r() < 0.3 { r() * 360.0 } else { h + r() * 70.0 - 35.0 };
    let gv = |f: &Fish, x: &str| -> f64 { match &f.g { Some(g) => match x { "h" => g.h, "t" => g.t, _ => g.d }, None => vf(&sp(&f.k)[x]) } };
    let mx = |x: &str| { let tt = 0.2 + r() * 0.6; if std::ptr::eq(par, a) { gv(a, x) * (1.0 - tt * 0.6) + gv(b, x) * tt * 0.6 } else { gv(b, x) * (1.0 - tt * 0.6) + gv(a, x) * tt * 0.6 } };
    let pats = ["dot", "scale", "band", "patch", "tiger", "flame", "star"];
    let var = &t("VAR")[n];
    let mut xs = roll_x(n);
    let px = format!("{}{}", a.g.as_ref().map_or("", |g| g.x.as_str()), b.g.as_ref().map_or("", |g| g.x.as_str()));
    for c in px.chars() { if !xs.contains(c) && r() < 0.45 { xs.push(c); } }
    let g = Gene { r: n, hu: [mut_h(hue(par)[0]), mut_h(hue(oth)[1])], h: mx("h"), t: mx("t"), d: mx("d"),
        p: if r() < 0.2 { any(&pats).into() } else if r() < 0.5 { la.p.clone() } else { lb.p.clone() },
        z: ((0.8 + r() * 0.4 + n as f64 * 0.05) * 100.0).round() / 100.0, nm: vs(&var[gen_range(0, 4)]).into(), x: xs, bd: String::new() };
    // childOf: chỉ số, tính cách, linh căn
    let s: Vec<f64> = (0..6).map(|i| clamp(((if r() < 0.5 { a.sv(i) } else { b.sv(i) }) * 0.55 + (a.sv(i) + b.sv(i)) * 0.225 + (r() * 16.0 - 6.0) + (n as f64 - a.rk().max(b.rk()) as f64).max(0.0) * 8.0).round(), 5.0, 160.0)).collect();
    let pn = if r() < 0.2 { any(&PN_KEYS).to_string() } else { (if r() < 0.5 { a } else { b }).pn.clone() };
    let le = if r() < 0.12 { any(&LE_KEYS).to_string() } else { (if r() < 0.5 { a } else { b }).le.clone() };
    Egg { k: par.k.clone(), g: Some(g), s, pn, le, ..Default::default() }
}

/// tạo linh noãn từ cha mẹ (kid + tuyenThuaE)
pub fn kid(a: &Fish, b: &Fish) -> Egg {
    let mut e = breed_genes(a, b);
    let bad = kin(a, b);
    e.pa = vec![a.id.clone(), b.id.clone()];
    // ngũ hành
    match le_rel(a, b) {
        "sinh" => { e.le = if vs(&t("SINH")[&a.le]) == b.le { b.le.clone() } else { a.le.clone() }; e.sinh = true; }
        "khac" if r() < 0.12 => { e.le = a.le.clone(); e.le2 = b.le.clone(); }
        _ => {}
    }
    let lv = (a.lv.min(b.lv) as f64 * (0.34 + r() * 0.08)).floor() as u32;
    if lv >= 10 { e.tl = lv; }
    // dị tướng
    let bdt = t("BD").as_object().unwrap();
    let mut k = String::new();
    if r() * 100.0 < mut_p(a, b) {
        let l: Vec<(&String, f64)> = bdt.iter().map(|(k, v)| (k, vf(&v["w"]) * if !v["bad"].is_null() && bad { 4.0 } else { 1.0 })).collect();
        let mut q = r() * l.iter().map(|x| x.1).sum::<f64>();
        for (n, w) in l { q -= w; if q < 0.0 { k = n.clone(); break; } }
    } else {
        let c: Vec<String> = [a, b].iter().map(|f| f.bd().to_string()).filter(|x| !x.is_empty() && t("BD")[x]["bad"].is_null() && x != "chung" && x != "tai" && x != "huyet").collect();
        if !c.is_empty() && r() < 0.2 { k = any(&c); }
    }
    if k.is_empty() { return e; }
    let g = e.g.as_mut().unwrap();
    g.bd = k.clone();
    match k.as_str() {
        "lon" => g.z = (g.z * 1.5 * 100.0).round() / 100.0,
        "ti" => g.z = (g.z * 0.55 * 100.0).round() / 100.0,
        "tai" => e.s = e.s.iter().map(|v| (v * 1.25).round()).collect(),
        "yeu" => e.s = e.s.iter().map(|v| (v * 0.7).round()).collect(),
        "chung" => {
            let keys: Vec<&str> = sp_keys().into_iter().filter(|x| *x != a.k && *x != b.k && vs(&sp(x)["src"]) != "sk" && vs(&sp(x)["src"]) != "mu").collect();
            e.k = any(&keys).to_string();
            let p = sp(&e.k);
            g.h = vf(&p["h"]); g.t = vf(&p["t"]); g.d = vf(&p["d"]); g.p = vs(&p["p"]).into();
        }
        _ => {}
    }
    e
}

/// nở linh noãn thành cá
pub fn hatch_fish(e: &Egg) -> Fish {
    let mut f = Fish::new(&e.k);
    f.g = e.g.clone();
    if e.s.len() == 6 { f.s = e.s.clone(); f.pn = e.pn.clone(); f.le = e.le.clone(); f.pa = e.pa.clone(); } else { f.s.clear(); }
    if !e.le2.is_empty() { f.le2 = e.le2.clone(); }
    if e.tl >= 10 && e.tl > f.lv { f.lv = e.tl; f.cg = e.tl / 10; f.xp = 0.0; }
    f.ensure();
    f.joy = 80.0; f.x = 0.5; f.y = 0.7;
    f
}
