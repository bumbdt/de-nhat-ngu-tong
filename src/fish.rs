// Cá (đệ tử): gen, độ hiếm, ngoại hình, chỉ số, tâm trạng, kết đạo lữ. Chuyển từ 01-khoi-dau.js, 07-tu-tien.js, 07b-tuyet-ky.js
use crate::data::*;
use macroquad::prelude::Color;
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub fn r() -> f64 { gen_range(0.0f64, 1.0) }

// hệ số toàn cục do phù lục, trận pháp đặt (cập nhật mỗi giây từ State)
use std::sync::atomic::{AtomicU64, Ordering};
static MOD_ODDS: AtomicU64 = AtomicU64::new(0);
static MOD_MUT: AtomicU64 = AtomicU64::new(0x3FF0000000000000); // 1.0
static MOD_ATK: AtomicU64 = AtomicU64::new(0x3FF0000000000000);
static MOD_HP: AtomicU64 = AtomicU64::new(0x3FF0000000000000);
pub fn set_hp(v: f64) { MOD_HP.store(v.to_bits(), Ordering::Relaxed); }
static MOD_TDU: AtomicU64 = AtomicU64::new(0);
static MOD_QC: AtomicU64 = AtomicU64::new(0);
pub fn set_qc(v: u32) { MOD_QC.store(v as u64, Ordering::Relaxed); }
pub fn set_tdu(v: u32) { MOD_TDU.store(v as u64, Ordering::Relaxed); }
pub fn mod_tdu() -> f64 { MOD_TDU.load(Ordering::Relaxed) as f64 }
/// tiên duyên v điểm cộng bao nhiêu phần tu luyện, bao nhiêu phần công máu linh lực: điểm sau cộng ít dần, không bao giờ quá +120% và +70%
pub fn td_x(v: f64) -> (f64, f64) { let q = v / (v + 60.0); (1.2 * q, 0.7 * q) }
/// giới vực: sức nhân thêm ở cảnh giới c. Qua mỗi giới nhảy vọt (gấp 5, 20, 30 lần), trong giới càng cao càng dốc. Cá và địch dùng chung một thước,
/// nên ngang cảnh giới thì cân như cũ, còn kém nhau một giới là một trời một vực
pub fn gv(c: u32) -> f64 { let c = c.min(45); if c > 42 { 25800.0 * 1.35f64.powi(c as i32 - 43) } else if c > 33 { 200.0 * 1.2f64.powi(c as i32 - 34) } else if c > 18 { 5.0 * 1.05f64.powi(c as i32 - 19) } else { 1.0 } }
/// cảnh giới cao nhất của từng giới
pub const GV_TRAN: [u32; 4] = [18, 33, 42, 45];
static GV_CAP: AtomicU64 = AtomicU64::new(45);
/// chưa bước vào giới nào trong cốt truyện thì sức của giới đó còn bị phong
pub fn set_gv(g: usize) { GV_CAP.store(GV_TRAN[g.min(3)] as u64, Ordering::Relaxed); }
pub fn gv_cap() -> u32 { GV_CAP.load(Ordering::Relaxed) as u32 }
pub fn mod_hp() -> f64 { f64::from_bits(MOD_HP.load(Ordering::Relaxed)) }
pub fn set_mods(odds: f64, mutm: f64, atk: f64) { MOD_ODDS.store(odds.to_bits(), Ordering::Relaxed); MOD_MUT.store(mutm.to_bits(), Ordering::Relaxed); MOD_ATK.store(atk.to_bits(), Ordering::Relaxed); }
pub fn mod_odds() -> f64 { f64::from_bits(MOD_ODDS.load(Ordering::Relaxed)) }
pub fn mod_mut() -> f64 { f64::from_bits(MOD_MUT.load(Ordering::Relaxed)) }
pub fn mod_atk() -> f64 { f64::from_bits(MOD_ATK.load(Ordering::Relaxed)) }
pub fn any<T: Clone>(a: &[T]) -> T { a[gen_range(0, a.len())].clone() }
pub fn now_ms() -> f64 {
    #[cfg(test)] { let v = GIO_GIA.with(|g| g.get()); if v > 0.0 { return v; } }
    let n = macroquad::time::khung_gia(); if n > 0 { return 1.8e12 + n as f64 * 1000.0 / 60.0; } // ảnh thử đứng giờ (NGU_DUNG)
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0)
}
// đồng hồ giả cho mô phỏng tiến trình (mophong.rs)
#[cfg(test)] thread_local! { pub static GIO_GIA: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) }; }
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
    /// vị trí trong đội hình (1 chủ tướng, 2 tiên phong, 3 hộ pháp, 0 ngoài đội); tính lại từ State.team, không lưu
    #[serde(skip)] pub vt: u8,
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
    pub hm: Option<Hm>,              // huyết mạch
    pub mu: Option<Mu>,              // dị biến
    pub hhx: u8,                     // số lần hóa hình hụt, mỗi lần làm lần sau dễ hơn
    pub hk: u8,                      // đã uống Hộ Kiếp Đan
    pub hl: u8,                      // đã hóa rồng
    pub bq: u8,                      // đang bế quan
    pub rb: u8,                      // đã niết bàn
    pub mo: String,                  // loài gốc trước khi dị biến hóa loài
    pub sk: BTreeMap<String, String>, // tuyệt kỹ chọn theo ô L/R/B
    #[serde(rename = "skI")] pub sk_i: String, // tuyệt kỹ kế thừa
    pub eq: BTreeMap<String, Equip>, // pháp bảo theo loại trong EQN: "0" phi kiếm tới "5" ngọc bội
    pub kf: String,                  // công pháp đã học
    pub o: String,
    pub mp: u32, pub hq: f64, pub kq: f64, pub ah: Option<u8>, pub aht: f64, // lịch luyện
    pub hb: u32, pub hh: String, pub ng: u8, // căn cốt, hóa hình
    pub nbt: f64,                    // thua tâm ma: tới lúc nào mới niết bàn lại được (ms)
    pub gt: u8,                      // dáng nhân dạng: 0 theo mã cá, 1 nam, 2 nữ
    pub xt: u8, pub xan: u32, // vượt Xuất Thế Kiếp lúc nở (1 kiếp nhỏ, 2 kiếp lớn), cảnh giới mà phong ấn của trời vỡ (0 là không bị)
    pub ao: String, pub aos: u8,     // thiên y đang mặc, số sao của nó
    pub ka: u32, pub kt: u8, pub kb: u8, // kiếp ấn đã có (mỗi loại kiếp một bit), đã bày trận cho kiếp tới, đã bói lại mấy lần
    pub xa: u32, pub back: f64, pub home: String, // thám hiểm                   // trang phục đang mặc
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

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
/// i loại, r phẩm, v trị số gốc, p cường hóa, l cấp, b bộ (0 không), a ẩn văn (loại, độ tốt), d chí bảo độc bản, m thang chỉ số (0 là bản cũ). Luật ở bo.rs
pub struct Equip { pub i: usize, pub r: usize, pub v: f64, pub p: u32, pub l: u32, pub b: u8, pub a: Vec<(u8, u8)>, pub d: u8, pub m: u8, /** linhtinh.rs: hệ (1..5), thần thông, thần thông vừa tẩy ra đang chờ chọn, chọn khai mở, số lần Dẫn Lôi đã lớn */ pub h: u8, pub n: u8, pub nn: u8, pub u: u8, pub g: u8 }
pub const EQN: [&str; 6] = ["Phi kiếm", "Giáp vảy", "Linh châu", "Vân bào", "Ngọc quan", "Ngọc bội"];
/// mỗi loại pháp bảo cộng vào chỉ số thứ mấy của SN
pub const EQS: [usize; 6] = [0, 1, 3, 2, 5, 4];

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Hm { pub k: String, pub l: u32 }

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Mu {
    pub k: String,
    pub v: u8,
    #[serde(skip_serializing_if = "String::is_empty")] pub b: String,   // thiên phú
    #[serde(skip_serializing_if = "String::is_empty")] pub c: String,   // nguyền rủa ("seal" = phong ấn)
    #[serde(rename = "L")] pub big_l: u32,                               // số tầng phong ấn
    pub n: u32,                                                          // tầng còn lại
    pub g: u8,                                                           // đã giải nguyền
}

// ---- huyết mạch ----
pub fn hx(k: &str) -> Option<&'static Value> { let v = &t("HX")[k]; if v.is_null() { None } else { Some(v) } }
pub fn hx_tier(k: &str) -> usize { hx(k).map_or(0, |h| vi(&h[1]) as usize) }
pub fn hx_inh(k: &str) -> f64 { hx(k).map_or(0.0, |h| h[6].as_f64().unwrap_or(0.2)) }
pub fn hx_rand(tier: usize) -> String {
    let l: Vec<String> = t("HX").as_object().unwrap().iter().filter(|(_, v)| vi(&v[1]) as usize == tier).map(|(k, _)| k.clone()).collect();
    any(&l)
}
pub fn hm_cost(l: u32) -> f64 { 6.0 + l as f64 * 4.0 }
pub fn hx_desc(k: &str, l: u32) -> String {
    let Some(h) = hx(k) else { return String::new() };
    let en = t("EN");
    let mut o: Vec<String> = h[4].as_object().map(|m| m.iter().map(|(e, v)| format!("{} +{}%", vs(&en[e]), (vf(v) * l as f64 * 100.0).round())).collect()).unwrap_or_default();
    if let Some(kf) = h[5].as_str() { if !kf.is_empty() { o.push(format!("bẩm sinh {}", vs(&t("KF")[kf][0]))); } }
    o.push(format!("{} truyền cho cá con, {}%", if vi(&h[2]) == 2 { "rất dễ" } else { "có thể" }, (hx_inh(k) * 100.0).round()));
    cap1(&o.join(", "))
}
pub fn cap1(s: &str) -> String { let mut c = s.chars(); match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => String::new() } }

// ---- dị biến ----
pub fn mu_def(k: &str) -> Option<&'static Value> { let v = &t("MU")[k]; if v.is_null() { None } else { Some(v) } }
fn ptxt(v: f64) -> String { if v < 1.0 { format!("-{}%", ((1.0 - v) * 100.0).round()) } else if v >= 1.995 { format!("x{}", (v * 10.0).round() / 10.0).replace('.', ",") } else { format!("+{}%", ((v - 1.0) * 100.0).round()) } }
pub fn eff_txt(e: &[(String, f64)]) -> String {
    let enx = t("ENX");
    e.iter().map(|(q, v)| if q == "nb" { "không thể kết đạo lữ".to_string() } else { format!("{} {}", vs(&enx[q]), ptxt(*v)) }).collect::<Vec<_>>().join(", ")
}
pub fn mu_base(k: &str, old: bool) -> Vec<(String, f64)> {
    let Some(m) = mu_def(k) else { return vec![] };
    let t_ = vi(&m[1]) as usize; let c = vs(&m[4]);
    let p = vf(&t("MPW")[t_]);
    let ms: Vec<char> = c.chars().filter(|q| "ahlxd".contains(*q)).collect();
    let w = if ms.len() < 2 { 1.0 } else if ms.len() < 3 { 0.75 } else { 0.6 };
    let mut e: Vec<(String, f64)> = ms.iter().map(|q| (q.to_string(), 1.0 + p * w * if *q == 'd' { 1.5 } else { 1.0 })).collect();
    if !old {
        if c.contains('s') { e.push(("s".into(), 1.0 + p * 0.5)); }
        if c.contains('v') { e.push(("v".into(), 1.0 + p)); }
        if c.contains('f') { e.push(("f".into(), 1.0 + p)); }
    }
    e
}
pub fn mu_desc(k: &str) -> String {
    let Some(m) = mu_def(k) else { return String::new() };
    let t_ = vi(&m[1]) as usize; let c = vs(&m[4]); let kf = vs(&m[5]);
    let mut l = vec![eff_txt(&mu_base(k, false))];
    if c.contains('S') { l.push("hóa thành giống dị chủng".into()); }
    if c.contains('B') { l.push(format!("sinh ra có {} cấp {}", vs(&t("HXT")[(t_ >> 1).min(4)][0]).to_lowercase(), (1 + t_).min(20))); }
    if !kf.is_empty() { l.push(format!("bẩm sinh {}", vs(&t("KF")[kf][0]))); }
    format!("{}. {}", vs(&m[3]), cap1(&l.into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ")))
}
pub fn seal_n(t_: usize) -> &'static str { if t_ < 5 { "Thiên Phong Ấn" } else if t_ < 8 { "Thiên Đạo Phong Ấn" } else { "Hỗn Độn Phong Ấn" } }
pub fn cub(t_: usize) -> usize { if t_ < 4 { 0 } else if t_ < 7 { 1 } else { 2 } }
pub fn seal_x(u: &Mu, t_: usize) -> f64 { (15.0 * (u.big_l - u.n + 1) as f64 * (1.0 + t_ as f64 / 2.0)).round() }
pub fn cu_x(t_: usize) -> f64 { 20.0 * (t_ + 1) as f64 * (cub(t_) + 1) as f64 }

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
        if self.ka == 0 && self.cg > 0 && !self.id.is_empty() { self.ka = crate::loaikiep::an_cu(self); }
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
    pub fn stage(&self) -> usize { if self.rb > 0 || self.lv >= 10 { 2 } else if self.lv >= 5 { 1 } else { 0 } }
    pub fn tier(&self) -> usize { let mut t = 0; while t < 6 && self.lv >= TL5[t + 1] { t += 1; } t }
    pub fn cap_l(&self) -> u32 { if self.cg > 0 { (self.cg * 10 + 9).min(459) } else { 10 } }
    pub fn need(&self) -> f64 { need_x(self.lv) }
    pub fn full9(&self) -> bool { self.cg > 0 && self.lv == self.cg * 10 + 9 && self.xp >= self.need() }
    pub fn size(&self) -> f32 { (vf(&sp(&self.k)["s"]) as f32) * [0.6, 0.82, 1.1][self.stage()] * self.g.as_ref().map_or(1.0, |g| g.z as f32) }
    /// hệ số dị biến (muE): khóa a, h, l, x, d, s, v, f, nb
    pub fn mu_e(&self, q: &str) -> f64 {
        let Some(u) = &self.mu else { return 1.0 };
        if mu_def(&u.k).is_none() { return 1.0; }
        let sp = if u.c == "seal" && u.big_l > 0 { 0.15 + 0.85 * (u.big_l - u.n) as f64 / u.big_l as f64 } else { 1.0 };
        let mut m = 1.0;
        for (k, v) in mu_base(&u.k, u.v == 0) { if k == q { m *= if v > 1.0 { 1.0 + (v - 1.0) * sp } else { v }; } }
        if let Some(b) = t("TPB")[&u.b].as_array() { if let Some(v) = b[2][q].as_f64() { m *= v; } }
        if let Some(c) = t("NGR")[&u.c].as_array() { if let Some(v) = c[3][q].as_f64() { m *= v; } }
        m
    }
    pub fn no_breed(&self) -> bool { self.mu.as_ref().map_or(false, |u| t("NGR")[&u.c].as_array().map_or(false, |c| !c[3]["nb"].is_null())) }
    /// hệ số huyết mạch theo thần thú: long=x, ho=a, vu=h, tuoc=l, lan=d
    pub fn hm_f(&self, q: &str) -> f64 {
        let td = td_x(mod_tdu()); let mut m = if q == "x" { 1.0 + td.0 } else if q == "a" || q == "h" || q == "l" { 1.0 + td.1 } else { 1.0 };
        if let Some(h) = &self.hm { if let Some(d) = hx(&h.k) { if let Some(v) = d[4][q].as_f64() { m *= 1.0 + v * h.l as f64 * self.xt_hm(); } } }
        m * self.mu_e(q)
    }
    pub fn mu_s(&self, i: usize) -> f64 {
        if self.mu.as_ref().map_or(true, |u| u.v == 0) { return 1.0; }
        self.mu_e("s") * if i == 2 { self.mu_e("v") } else { 1.0 } * if i == 4 { self.mu_e("f") } else { 1.0 }
    }
    pub fn eqv(&self, i: usize) -> f64 { self.eq.get(&i.to_string()).map_or(0.0, |e| self.gia(e)) }
    pub fn sv(&self, i: usize) -> f64 { (self.s.get(i).copied().unwrap_or(20.0) * self.mu_s(i)).round() + EQS.iter().position(|&k| k == i).map_or(0.0, |k| self.eqv(k)) }
    pub fn bl(&self) -> usize { let bl = [0.0, 30.0, 100.0, 250.0, 500.0]; let mut n = 0; while n < 4 && self.tm as f64 >= bl[n + 1] { n += 1; } n }
    pub fn worth(&self) -> f64 {
        let bdg = self.bd_v().map_or(1.0, |v| vf(&v["g"]));
        (vf(&sp(&self.k)["c"]) * wm(self.rk()) * [0.4, 0.9, 1.7][self.stage()] * if self.ill.is_empty() { 1.0 } else { 0.5 } * bdg * (1.0 + 0.3 * self.cg as f64) * (1.0 + 0.1 * MOD_QC.load(Ordering::Relaxed) as f64)).round()
    }
    /// tên cảnh giới chi tiết (kyOf)
    pub fn realm(&self) -> String {
        let c = self.cg; let q = self.lv % 10;
        if c == 0 { return if self.rb > 0 { format!("Trùng sinh, cấp {}", self.lv) } else { cg_name(0).into() }; }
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
        (1.0 + 0.32 * self.cg as f64 + 0.025 * (self.lv % 10) as f64) * crate::linhvan::PHAM_X[self.rk().min(6)] * [0.5, 0.75, 1.0][self.stage()] * match self.hl { 0 => 1.0, 1 => 1.5, _ => 1.8 } * match self.kf.as_str() { "to" => 1.15, "tien" => 1.3, _ => 1.0 }
    }
    pub fn bst(&self) -> [f64; 4] {
        let p = self.pw();
        let b = self.bd();
        let hp = (80.0 + self.sv(1) * 4.0) * p * if self.pn == "hien" { 1.1 } else { 1.0 } * if b == "lon" { 1.3 } else { 1.0 } * self.hm_f("h") * if crate::extras::kfh(self, "bat") { 1.25 } else { 1.0 } * mod_hp() * (1.0 + 0.22 * self.hb as f64);
        let atk = (8.0 + self.sv(0) * 0.45) * p * if self.pn == "hung" { 1.15 } else { 1.0 } * if b == "hac" { 1.25 } else { 1.0 } * self.hm_f("a") * if crate::extras::kfh(self, "kiem") { 1.2 } else { 1.0 } * mod_atk() * (1.0 + 0.22 * self.hb as f64);
        let lin = (5.0 + self.sv(3) * 0.4) * p * if b == "luu" { 1.3 } else { 1.0 } * self.hm_f("l");
        let spd = (30.0 + self.sv(2)) * if self.pn == "hieu" { 1.15 } else { 1.0 } * if crate::extras::kfh(self, "ngu") { 1.2 } else { 1.0 } * if b == "ti" { 1.3 } else { 1.0 };
        let k = crate::loaikiep::an_x(self.ka); let x = self.xt_tat() * crate::skin::he_so(self); let g = self.gv_x(); let q = crate::bo::tong(self); [hp * k[0] * x * g * (1.0 + q.mau), atk * k[1] * x * g * (1.0 + q.cong), lin * k[2] * x * g * (1.0 + q.cong), spd * k[3] * x * (1.0 + q.toc)]
    }
    /// giới vực đang hưởng
    pub fn gv_x(&self) -> f64 { gv(self.cg.min(gv_cap())) }
    /// sức của giới cao hơn đang bị phong
    pub fn gv_phong(&self) -> bool { self.cg > gv_cap() }
    pub fn cp(&self) -> f64 { let b = self.bst(); ((b[0] * 0.25 + b[1] * 4.0 + b[2] * 3.0 + b[3]) * crate::linhvan::cp_them(self)).round() }

    pub fn exp_rate(&self, school: usize, decor: usize) -> f64 {
        if !self.ill.is_empty() || self.hg < 5.0 { return 0.0; }
        0.45 * if school > 2 { 1.15 } else { 1.0 } * if self.joy > 70.0 { 1.25 } else { 1.0 } * (1.0 + 0.02 * decor as f64)
            * self.lv as f64 * (1.0 + self.sv(5) / 300.0) * if self.pn == "minh" { 1.3 } else { 1.0 }
            * if self.tk == "con" { 1.5 } else { 1.0 } * if self.bd() == "song" { 1.2 } else { 1.0 }
            * if self.hg < 25.0 { 0.6 } else { 1.0 } * self.hm_f("x") * if self.bq > 0 { 3.0 } else { 1.0 }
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
        if self.tk == "map" { return "Đang lịch luyện".into(); }
        if self.tk == "xa" { return "Đang thám hiểm".into(); }
        if self.lv < 10 { return format!("Cấp {}/10", self.lv); }
        if self.bd() == "vo" { return "Vô sinh".into(); }
        if self.no_breed() { return "Bị nguyền tuyệt tự".into(); }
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
    pub sk: u8, // bộ thiên y đang mặc: 0 không, còn lại là số thứ tự trong skin::SY cộng 1
    pub mac: crate::mac::Mac, // đồ đang đeo, để vẽ lên người
    pub van: bool, // có vẽ pháp tướng của phẩm sau lưng không
}

pub fn look(f: &Fish) -> Look {
    let s = sp(&f.k);
    let base = Look { a: hex(vs(&s["a"])), b: hex(vs(&s["b"])), f: hex(vs(&s["f"])), k: hex(vs(&s["k"])), m: vec![], fm: vec![],
        h: 1.0, t: 1.0, d: 1.0, p: vs(&s["p"]).into(), x: String::new(), r: 0, bd: String::new(), sk: 0, mac: crate::mac::cua(f), van: true };
    let Some(o) = &f.g else { return look_y(base, f) };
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
    look_y(q, f)
}
/// phủ màu và chất liệu của thiên y đang mặc
fn look_y(mut l: Look, f: &Fish) -> Look { if let Some(j) = crate::skin::tim(&f.ao) { crate::skin::mac(&mut l, j); } l }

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
    ((4.0f64 + if a.k != b.k { 3.0 } else { 0.0 } + if a.bd().is_empty() { 0.0 } else { 3.0 } + if b.bd().is_empty() { 0.0 } else { 3.0 } + if kin(a, b) { 10.0 } else { 0.0 }) * mod_mut() * 10.0).round().min(600.0) / 10.0
}
/// tỉ lệ ra từng phẩm (%)
pub fn odds(a: &Fish, b: &Fish) -> [f64; 7] {
    let e = clamp((a.rk() + b.rk()) as f64 / 2.0 + (if a.k != b.k { 0.2 } else { 0.0 } + if a.joy > 70.0 && b.joy > 70.0 { 0.2 } else { 0.0 } + 0.05 * (a.bl() + b.bl()) as f64 + mod_odds() + if crate::extras::kfh(a, "hoan") || crate::extras::kfh(b, "hoan") { 0.15 } else { 0.0 }).min(0.9), 0.0, 6.0);
    let i = e.floor() as usize; let u = e - i as f64; let j = (i + 1).min(6);
    let od = t("ODDS");
    let mut o = [0.0; 7];
    for n in 0..7 { o[n] = vf(&od[i][n]) * (1.0 - u) + vf(&od[j][n]) * u; }
    o
}
pub fn price(a: &Fish, b: &Fish) -> f64 { 100.0 * (1.0 + (a.rk() + b.rk()) as f64).powi(2) }
pub fn rest_ms(f: &Fish, ok: bool) -> f64 { 45000.0 * (1.0 + 0.4 * f.rk() as f64) * if f.pn == "tinh" { 0.6 } else { 1.0 } / (1.0 + f.sv(4) / 150.0) * if ok { 1.0 } else { 0.5 } }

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
    pub hm: Option<Hm>,
    #[serde(rename = "skI")] pub sk_i: String,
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
    // huyết mạch: con thừa hưởng từ cha mẹ có huyết mạch cao hơn trước
    let mut ps: Vec<&Fish> = [a, b].into_iter().filter(|x| x.hm.as_ref().map_or(false, |h| hx(&h.k).is_some())).collect();
    ps.sort_by_key(|x| std::cmp::Reverse(hx_tier(&x.hm.as_ref().unwrap().k)));
    for p in ps { let h = p.hm.as_ref().unwrap(); if r() < hx_inh(&h.k) { let d = hx(&h.k).unwrap(); e.hm = Some(Hm { k: h.k.clone(), l: ((h.l as f64 * if vi(&d[2]) == 2 { 0.6 } else { 0.3 }).floor() as u32).max(1) }); break; } }
    // ngũ hành
    match le_rel(a, b) {
        "sinh" => { e.le = if vs(&t("SINH")[&a.le]) == b.le { b.le.clone() } else { a.le.clone() }; e.sinh = true; }
        "khac" if r() < 0.12 => { e.le = a.le.clone(); e.le2 = b.le.clone(); }
        _ => {}
    }
    let lv = (a.lv.min(b.lv) as f64 * (0.34 + r() * 0.08)).floor() as u32;
    if lv >= 10 { e.tl = lv; }
    let mut c: Vec<String> = crate::battle::sk_set(a).into_iter().chain(crate::battle::sk_set(b)).filter(|k| matches!(crate::battle::sk_slot(k), "R" | "S" | "B")).collect();
    c.sort(); c.dedup();
    if !c.is_empty() && r() < 0.35 { e.sk_i = any(&c); }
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
        "huyet" => { let tt = { let p = &t("HDO")[1]; let w: Vec<f64> = (0..5).map(|i| vf(&p[i])).collect(); let mut q = r() * w.iter().sum::<f64>(); let mut i = 0; while i < 4 { q -= w[i]; if q < 0.0 { break; } i += 1; } i }; e.hm = Some(Hm { k: hx_rand(tt), l: 3 }); }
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
    if e.hm.is_some() { f.hm = e.hm.clone(); }
    if !e.sk_i.is_empty() { f.sk_i = e.sk_i.clone(); }
    f.ensure();
    f.joy = 80.0; f.x = 0.5; f.y = 0.7;
    f
}


/// tung dị biến cho cá vừa nở; trả về bậc (-1 nếu không)
pub fn mu_roll(f: &mut Fish, e: &Egg, parents_mu: usize, mup: &mut f64) -> i32 {
    let m = mod_mut() * (1.0 + 0.03 * mup.min(100.0)) * (1.0 + 0.3 * parents_mu as f64) * if e.sinh { 1.5 } else { 1.0 };
    let mut q = r() * 100.0; let mut tt: i32 = -1;
    for i in (0..10).rev() { let p = vf(&t("MUP")[i]) * m; if q < p { tt = i as i32; break; } q -= p; }
    if tt < 0 { *mup += 1.0; return -1; }
    *mup = 0.0;
    let l: Vec<String> = t("MU").as_object().unwrap().iter().filter(|(_, v)| vi(&v[1]) == tt as i64).map(|(k, _)| k.clone()).collect();
    mu_apply(f, &any(&l));
    tt
}
pub fn mu_apply(f: &mut Fish, k: &str) {
    let Some(u) = mu_def(k) else { return };
    let t_ = vi(&u[1]) as usize; let c = vs(&u[4]).to_string();
    let mut mu = Mu { k: k.into(), v: 2, ..Default::default() };
    // thiên phú hoặc nguyền rủa
    if r() < [0.2, 0.2, 0.22, 0.25, 0.28, 0.32, 0.36, 0.4, 0.45, 0.5][t_] {
        if t_ >= 3 && r() < 0.45 + 0.04 * t_ as f64 { mu.c = "seal".into(); mu.big_l = t_ as u32; mu.n = t_ as u32; }
        else { let l: Vec<String> = t("NGR").as_object().unwrap().iter().filter(|(_, v)| vi(&v[1]) as usize == cub(t_)).map(|(k, _)| k.clone()).collect(); mu.c = any(&l); }
    } else {
        let mut s = if t_ <= 3 { 0 } else if t_ <= 6 { 1 } else { 2 };
        if s > 0 && r() < 0.2 { s -= 1; }
        let l: Vec<String> = t("TPB").as_object().unwrap().iter().filter(|(_, v)| vi(&v[1]) == s).map(|(k, _)| k.clone()).collect();
        mu.b = any(&l);
    }
    f.mu = Some(mu);
    if c.contains('S') {
        let mt = vi(&t("MSP")[t_]);
        let l: Vec<&str> = sp_keys().into_iter().filter(|x| vs(&sp(x)["src"]) == "mu" && vi(&sp(x)["mt"]) == mt && *x != f.k).collect();
        if !l.is_empty() {
            let o = f.k.clone(); let n = any(&l).to_string(); let p = sp(&n);
            f.mo = o.clone(); f.k = n.clone();
            if let Some(g) = f.g.as_mut() { g.h = vf(&p["h"]); g.t = vf(&p["t"]); g.d = vf(&p["d"]); g.p = vs(&p["p"]).into(); let h = &t("HUE")[&n]; g.hu = [vf(&h[0]), vf(&h[1])]; }
            if f.n == sp_name(&o) { f.n = sp_name(&n).into(); }
        }
    }
    if c.contains('B') {
        let q = (t_ >> 1).min(4); let l = (1 + t_ as u32).min(20);
        if f.hm.as_ref().map_or(true, |h| hx(&h.k).is_none() || hx_tier(&h.k) <= q) { let old = f.hm.as_ref().map_or(0, |h| h.l); f.hm = Some(Hm { k: hx_rand(q), l: l.max(old) }); }
    }
}
/// rút huyết mạch ở Hỗn Độn Trì (q: 0 thường, 1 thượng phẩm), có bảo hiểm sau 10 lần
pub fn hd_roll(q: usize, hdp: &mut f64) -> String {
    let g2 = if q > 0 { 3 } else { 2 };
    *hdp += 1.0;
    let p = &t("HDO")[q]; let w: Vec<f64> = (0..5).map(|i| vf(&p[i])).collect();
    let mut x = r() * w.iter().sum::<f64>(); let mut tt = 0;
    while tt < 4 { x -= w[tt]; if x < 0.0 { break; } tt += 1; }
    if *hdp >= 10.0 { tt = tt.max(g2); }
    if tt >= g2 { *hdp = 0.0; }
    hx_rand(tt)
}
