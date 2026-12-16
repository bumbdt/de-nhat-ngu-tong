// Trạng thái game và luật chung (tu luyện, đột phá, thuốc, vắng mặt, lưu)
use crate::data::*;
use crate::fish::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub fn now() -> f64 { now_ms() / 1000.0 }

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct State {
    pub xu: f64,
    pub ngoc: f64,
    pub fish: Vec<Fish>,
    pub eggs: Vec<Egg>,
    pub alb: BTreeMap<String, u8>,
    pub med: Vec<u32>,
    pub cap: usize,
    pub st: BTreeMap<String, f64>,
    pub goal: usize,
    pub fk: String,   // mồi đang chọn
    pub t: f64,       // lần lưu cuối (ms)
    pub ver: u32,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for State {
    fn default() -> State {
        let mut s = State { xu: 200.0, ngoc: 5.0, fish: vec![Fish::new("bay"), Fish::new("vang"), Fish::new("bay")], eggs: vec![], alb: BTreeMap::new(),
            med: vec![1, 0, 0, 0, 0, 0, 0], cap: 6, st: BTreeMap::new(), goal: 0, fk: "cam".into(), t: now_ms(), ver: 3, extra: Map::new() };
        for f in s.fish.clone() { s.alb.insert(format!("{}{}", f.k, f.rk()), 1); }
        s
    }
}

/// nhiệm vụ của bản web; nhiệm vụ của tính năng chưa có thì bỏ qua
pub fn goal_val(s: &State, i: usize) -> Option<f64> {
    let st = |k: &str| s.st.get(k).copied().unwrap_or(0.0);
    let maxc = s.max_cg() as f64;
    Some(match i {
        0 => st("fed"),
        4 => s.fish.len() as f64,
        7 => s.fish.iter().filter(|f| f.cg > 0).count() as f64,
        9 => st("hatch"),
        11 => s.fish.iter().filter(|f| f.rk() > 1).count() as f64,
        13 | 15 | 16 => maxc,
        19 => s.fish.iter().filter(|f| f.rk() > 5).count() as f64,
        _ => return None,
    })
}

impl State {
    pub fn st_add(&mut self, k: &str, v: f64) { *self.st.entry(k.into()).or_insert(0.0) += v; }
    pub fn max_cg(&self) -> u32 { self.fish.iter().map(|f| f.cg).max().unwrap_or(0) }
    pub fn max_lv(&self) -> u32 { self.fish.iter().map(|f| f.lv).max().unwrap_or(1) }
    pub fn max_tier(&self) -> usize { self.fish.iter().map(|f| f.tier()).max().unwrap_or(0) }
    pub fn expand_cost(&self) -> f64 { 300.0 * 2f64.powi(self.cap as i32 - 6) }
    pub fn room(&self) -> bool { self.fish.len() + self.eggs.len() < self.cap }
    pub fn school(&self, k: &str) -> usize { self.fish.iter().filter(|f| f.k == k).count() }
    pub fn find(&self, id: &str) -> Option<usize> { self.fish.iter().position(|f| f.id == id) }

    /// Thêm kinh nghiệm; trả về thông báo nếu có chuyện lớn
    pub fn add_exp(f: &mut Fish, v: f64) -> Option<String> {
        if !(v > 0.0) || f.full9() || f.lv >= 459 { return None; }
        f.xp += v;
        let mut msg = None;
        while f.xp >= f.need() && f.lv < f.cap_l() {
            f.xp -= f.need();
            f.lv += 1;
            let i = macroquad::rand::gen_range(0, 6);
            if let Some(s) = f.s.get_mut(i) { *s += 1.0; }
            if f.lv == 10 && f.cg == 0 {
                f.cg = 1;
                f.ill.clear();
                msg = Some(format!("{} đạt cấp 10, bước vào cảnh giới Khấu Cung!", f.n));
            }
        }
        if f.xp >= f.need() {
            f.xp = f.need();
            if msg.is_none() && f.full9() && f.cg < CG_MAX { msg = Some(format!("{} đầy kinh nghiệm, có thể đột phá {}", f.n, cg_name(f.cg + 1))); }
        }
        msg
    }

    pub fn break_chance(&self, i: usize) -> f64 {
        let f = &self.fish[i];
        ((95.0 - 2.5 * f.cg as f64).max(50.0) + if f.joy > 70.0 { 5.0 } else { 0.0 }).min(97.0)
    }
    pub fn breakthrough(&mut self, i: usize) -> String {
        let cost = brk(self.fish[i].cg);
        let f = &self.fish[i];
        if !f.full9() { return "Chưa đầy kinh nghiệm.".into(); }
        if f.cg >= CG_MAX { return "Phi thăng Thập Tam Châu sẽ mở ở bản cập nhật sau.".into(); }
        if !f.ill.is_empty() { return format!("{} đang bệnh, chưa đột phá được.", f.n); }
        if self.xu < cost { return format!("Cần {} hạ thạch để đột phá.", fmt_num(cost)); }
        self.xu -= cost;
        let ch = self.break_chance(i);
        let f = &mut self.fish[i];
        if r() * 100.0 < ch {
            f.cg += 1; f.lv += 1; f.xp = 0.0; f.joy = (f.joy + 20.0).min(100.0); f.ex = 3.0;
            format!("Đột phá thành công! {} bước vào {}.", f.n, cg_name(f.cg))
        } else {
            f.xp *= 0.7; f.ill = "ma".into(); f.ill_t = now_ms();
            format!("Đột phá thất bại, {} tẩu hỏa nhập ma.", f.n)
        }
    }

    pub fn use_med(&mut self, i: usize, n: usize) -> String {
        let name = vs(&t("MED")[n][0]).to_string();
        if self.med.get(n).copied().unwrap_or(0) == 0 { return format!("Bạn chưa có {}.", name); }
        let ft = self.fish[i].tier();
        if n < ft { return format!("{} quá yếu, không có tác dụng với {}.", name, self.fish[i].n); }
        self.med[n] -= 1;
        let targets: Vec<usize> = if n > 2 { (0..self.fish.len()).filter(|&j| self.fish[j].tier() <= n).collect() } else { vec![i] };
        for j in targets {
            let f = &mut self.fish[j];
            if !f.ill.is_empty() { f.ill.clear(); f.joy = (f.joy + 15.0).min(100.0); *self.st.entry("cure".into()).or_insert(0.0) += 1.0; }
            if n > 0 { f.hg = f.hg.max(100.0); f.joy = 100.0; f.ex = 4.0; }
        }
        if n == 6 { let f = &mut self.fish[i]; if !f.full9() { let v = f.need() * 0.3; State::add_exp(f, v); } }
        if n > 2 { format!("{} lan khắp bể, cả đàn no nê và vui vẻ.", name) }
        else if n > 0 { format!("{} uống {}, no nê và vui hẳn lên.", self.fish[i].n, name) }
        else { format!("{} uống xong Thuốc cỏ và thấy khỏe hẳn.", self.fish[i].n) }
    }

    /// Tính phần thời gian vắng mặt; trả về thông báo
    pub fn away(&mut self) -> Option<String> {
        let m = ((now_ms() - self.t) / 60000.0).clamp(0.0, 480.0) as f32;
        self.t = now_ms();
        if m < 2.0 { return None; }
        let decor = 1;
        let mut gain = 0.0;
        for i in 0..self.fish.len() {
            let school = self.school(&self.fish[i].k);
            let f = &mut self.fish[i];
            f.init_rt();
            let sec = m as f64 * 60.0;
            let steps = 20;
            for _ in 0..steps {
                let r = f.exp_rate(school, decor) * 0.5;
                State::add_exp(f, r * sec / steps as f64);
                f.hg = (f.hg - m / steps as f32).max(f.hg.min(20.0));
            }
            f.joy = (f.joy - m * 0.7).max(f.joy.min(30.0));
            if (f.ill == "ma" || f.ill == "kiep") && now_ms() - f.ill_t > 600000.0 { f.ill.clear(); }
            gain += vf(&sp(&f.k)["v"]) * (1.0 + 0.3 * f.cg as f64) * (m as f64 * 60.0 / 25.0) * 0.3;
        }
        let gain = gain.round();
        self.xu += gain;
        Some(format!("Bạn vắng {} phút. Đàn cá tu luyện và nhả ra {} hạ thạch.", m as u32, fmt_num(gain)))
    }

    pub fn save_path() -> std::path::PathBuf {
        #[cfg(target_os = "android")]
        {
            static DIR: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            let d = DIR.get_or_init(|| crate::platform::files_dir().unwrap_or_else(|| "/data/data/vn.denhatngutong.game/files".into()));
            std::path::PathBuf::from(d).join("save2.json")
        }
        #[cfg(not(target_os = "android"))]
        { std::path::PathBuf::from("save_denhatngutong2.json") }
    }
    pub fn save(&mut self) {
        self.t = now_ms();
        let p = State::save_path();
        if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
        if let Ok(j) = serde_json::to_string(self) {
            let tmp = p.with_extension("tmp");
            if std::fs::write(&tmp, j).is_ok() { let _ = std::fs::rename(&tmp, &p); }
        }
    }
    pub fn load() -> (State, bool) {
        if let Ok(j) = std::fs::read_to_string(State::save_path()) {
            if let Ok(mut s) = serde_json::from_str::<State>(&j) {
                for f in s.fish.iter_mut() { f.ensure(); f.init_rt(); }
                if t("FO")[&s.fk].is_null() { s.fk = "cam".into(); }
                if s.med.len() < 7 { s.med.resize(7, 0); }
                if s.fish.is_empty() { s.fish.push(Fish::new("bay")); }
                return (s, true);
            }
        }
        (State::default(), false)
    }
}

pub fn fmt_num(v: f64) -> String {
    let v = v.round() as i64;
    let s = v.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push('.'); }
        out.push(c);
    }
    if v < 0 { format!("-{}", out) } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tu_luyen_va_dot_pha() {
        let mut s = State::default();
        let f = &mut s.fish[0];
        for _ in 0..2000 { State::add_exp(f, 50.0); }
        assert_eq!(f.cg, 1);
        assert_eq!(f.lv, 19);
        assert!(f.full9());
        s.xu = 1e9;
        let mut ok = false;
        for _ in 0..50 { s.fish[0].ill.clear(); let m = s.breakthrough(0); if m.contains("thành công") { ok = true; break; } }
        assert!(ok);
        assert_eq!(s.fish[0].cg, 2);
        let j = serde_json::to_string(&s).unwrap();
        let t: State = serde_json::from_str(&j).unwrap();
        assert_eq!(t.fish[0].cg, 2);
    }
    #[test]
    fn ket_dao_lu() {
        let mut a = Fish::new("koi"); let mut b = Fish::new("vang");
        a.lv = 30; b.lv = 25; a.cg = 3; b.cg = 2;
        let mut ranks = [0; 7];
        for _ in 0..500 { let e = kid(&a, &b); ranks[e.g.as_ref().unwrap().r] += 1; let f = hatch_fish(&e); assert_eq!(f.s.len(), 6); assert!(f.lv >= 1); }
        assert!(ranks[0] > 200, "{:?}", ranks);
        let s = succ(&a, &b); assert!(s >= 5.0 && s <= 95.0);
        let o = odds(&a, &b); assert!((o.iter().sum::<f64>() - 100.0).abs() < 1.0);
    }
}
