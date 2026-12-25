// Linh Tuyền chiêu mộ, sự kiện, đồ giám, phi thăng
use crate::data::*;
use crate::economy::*;
use crate::fish::*;
use crate::game::*;
use serde::{Deserialize, Serialize};

/// chỗ câu: tên, giá, tông cấp cần, loài
pub const CAU: [(&str, f64, u32, [&str; 7]); 3] = [
    ("Ao làng", 20.0, 1, ["ro", "loc", "tre", "chep", "thatlat", "bay", "vang"]),
    ("Sông lớn", 120.0, 4, ["chep", "thatlat", "chach", "hoi", "tre", "koi", "chinhd"]),
    ("Biển khơi", 500.0, 8, ["thu", "mu", "ngu", "co", "chinhd", "he", "bap"]),
];
pub const EV: [(&str, [&str; 2], &str); 5] = [
    ("Hội Trăng Rằm", ["trang", "tam"], "#8fb4ff"), ("Vực Sâu Thức Giấc", ["lden", "vtay"], "#b48fff"), ("Lễ Hội San Hô", ["mao", "tnguyen"], "#ff9fa8"),
    ("Cuộc Đi Săn Của Mập", ["bua", "mvoi"], "#8fd0e0"), ("Thủy Quái Sông Thần", ["htuong", "rbien"], "#b8e08f"),
];
pub const EVP: [f64; 7] = [200.0, 350.0, 550.0, 800.0, 1200.0, 1700.0, 2500.0];
pub const PTC: u32 = 19;

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Pt { pub n: String, pub k: String, pub g: Option<Gene>, pub cg: u32, pub lv: u32, pub r: usize, pub mu: String, pub hm: String, pub td: u32, pub t: f64,
    /// để vẽ lại đúng dáng (mã cá, vai nhân dạng, nam nữ, thiên y, linh căn); ngày giáng lâm gần nhất
    pub id: String, pub hh: String, pub gt: u8, pub ao: String, pub aos: u8, pub le: String, pub gl: String }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Evd { pub d: String, pub n: u32 }

pub fn day_n(o: i64) -> usize { (((now_ms() + 7.0 * 3.6e6) / 864e5).floor() as i64 + o).rem_euclid(5) as usize }
pub fn has_sp(k: &str) -> bool { !sp(k).is_null() }
pub fn src_t(k: &str) -> String {
    match vs(&sp(k)["src"]) {
        "mu" => "Dị biến khi nở".into(),
        "cau" => format!("Câu ở {}", CAU.iter().filter(|c| c.3.contains(&k)).map(|c| c.0).collect::<Vec<_>>().join(", ")),
        "sk" => format!("Sự kiện {}", EV.iter().find(|e| e.1.contains(&k)).map_or("", |e| e.0)),
        _ => "Ngư các".into(),
    }
}

impl State {
    pub fn dex_n(&self, k: &str) -> usize { (0..7).filter(|n| self.alb.contains_key(&format!("{}{}", k, n))).count() }
    /// kết quả câu: s = số lần trúng (0..3)
    pub fn cau_end(&mut self, i: usize, s: u32) -> (String, bool) {
        let q = &CAU[i]; let x = q.1; self.st_add("cau", 1.0);
        if s > 1 && r() < if s > 2 { 0.75 } else { 0.35 } {
            if self.room() {
                let o: [f64; 7] = if s > 2 { [55.0, 30.0, 11.0, 3.0, 0.8, 0.15, 0.05] } else { [80.0, 17.0, 3.0, 0.0, 0.0, 0.0, 0.0] };
                let n = crate::extras::roll_n(&o);
                let l: Vec<&str> = q.3.iter().copied().filter(|k| has_sp(k)).collect();
                let k = if r() < 0.75 { any(&l[..l.len().min(6)]) } else { any(&l) };
                self.egg1(k, n, q.0); if let Some(e) = self.eggs.last_mut() { e.t = now_ms(); }
                return ("Cắn câu rồi! Một tán tu xin gia nhập, linh noãn đã sẵn sàng nở.".into(), true);
            }
            self.xu += x * 2.0; return (format!("Cá cắn câu nhưng các hồ đã hết chỗ, đành thả đi. Được {} hạ thạch.", fmt_num(x * 2.0)), false);
        }
        if s == 0 { let v = (x * 0.15).ceil(); self.xu += v; return (format!("Câu được chiếc giày cũ, bán được {} hạ thạch.", fmt_num(v)), false); }
        if s > 2 && r() < 0.5 { self.xu += x * 3.0; let n = 1.0 + i as f64; self.ngoc += n; return (format!("Câu được mẻ tôm tép, bán được {} hạ thạch và {} ngọc.", fmt_num(x * 3.0), n), false); }
        let v = (x * (0.8 + s as f64 * 0.6)).round(); self.xu += v; (format!("Câu được mẻ tôm tép, bán được {} hạ thạch.", fmt_num(v)), false)
    }
    pub fn ev_left(&mut self) -> u32 { let d = crate::extras::today(); if self.evd.d != d { self.evd = Evd { d, n: 0 }; } 5u32.saturating_sub(self.evd.n) }
    /// đổi quà sự kiện; y: e trứng, p đan dược, y yêu đan, b bùa, n ngọc
    pub fn ev_ex(&mut self, y: char, j: usize, tt: usize) -> Option<String> {
        if tt > self.max_tier() { return None; }
        let x = (EVP[tt] * 0.3).round();
        let cost = match y { 'e' => EVP[tt], 'b' => (x * 0.5).round(), 'n' => 100.0, _ => x };
        if self.evp < cost { return None; }
        let m = match y {
            'n' => { self.ngoc += 5.0; "5 ngọc".to_string() }
            'b' => { let l: Vec<&str> = crate::extras::BFT.iter().filter(|b| b.0 != "sach" && b.1 <= tt).map(|b| b.0).collect(); if l.is_empty() { return None; } let b = any(&l); let m = crate::extras::bf_m(b, tt); self.use_bf(b, m); format!("{} {} cấp", vs(&t("BF")[b][0]), TN[tt]) }
            'y' => { self.put("yd", tt, 10); format!("10 {}", good_name("yd", tt)) }
            'p' => { self.rc_give(j, tt, 2); format!("2 {}", rcp_name(j, tt)) }
            _ => { let k = EV[day_n(0)].1[j]; if !self.room() || !has_sp(k) { return None; } let n = crate::extras::roll_n(&crate::extras::egg_o(tt)); self.egg1(k, n, "sự kiện"); format!("linh noãn {}", sp_name(k)) }
        };
        self.evp -= cost; Some(m)
    }
    // ---- phi thăng ----
    pub fn pt_td(f: &Fish) -> u32 { (f.cg as i64 - PTC as i64 + 1).max(1) as u32 + f.rk() as u32 + f.mu.as_ref().and_then(|m| mu_def(&m.k)).map_or(0, |d| (vi(&d[1]) / 2) as u32) }
    pub fn pt_why(&self, i: usize) -> String {
        let f = &self.fish[i];
        if f.cg < PTC { format!("Cần đạt {} trở lên", cg_name(PTC)) } else if f.tk == "map" { "Đệ tử đang lịch luyện, gọi về trước".into() } else if self.fish.len() < 2 { "Tông môn cần giữ ít nhất một đệ tử".into() } else { String::new() }
    }
    pub fn ascend(&mut self, i: usize) -> Option<String> {
        if !self.pt_why(i).is_empty() { return None; }
        let td = State::pt_td(&self.fish[i]);
        self.unequip(i);
        let f = self.fish.remove(i);
        self.team.retain(|x| *x != f.id); for q in self.qd.iter_mut() { if q.g == f.id { q.g.clear(); } }
        self.pt.insert(0, Pt { n: f.n.clone(), k: f.k.clone(), g: f.g.clone(), cg: f.cg, lv: f.lv, r: f.rk(), mu: f.mu.as_ref().map_or(String::new(), |m| m.k.clone()), hm: f.hm.as_ref().map_or(String::new(), |h| h.k.clone()), td, t: now_ms(), id: f.id.clone(), hh: f.hh.clone(), gt: f.gt, ao: f.ao.clone(), aos: f.aos, le: f.le.clone(), gl: String::new() }); if self.pt.len() == 1 || self.ptq <= 0.0 { self.ptq = now_ms(); }
        self.tdu += td; self.st_add("pt", 1.0);
        Some(format!("{} phá không mà đi! Cả tông nhận {} tiên duyên, từ nay mỗi ngày có linh thạch gửi về.", f.n, td))
    }
}
