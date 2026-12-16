// Trạng thái và luật chơi
use crate::data::*;
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};

pub fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Fish {
    pub id: u32,
    pub k: usize,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub lv: u32,
    pub xp: f64,
    pub hg: f32,
    pub joy: f32,
    pub ill: u8,
    pub ill_t: f64,
    pub cg: u32,
    pub pet_cd: f64,
    pub tm: f32, // thân mật
    #[serde(skip)] pub vx: f32,
    #[serde(skip)] pub vy: f32,
    #[serde(skip)] pub tx: f32,
    #[serde(skip)] pub ty: f32,
    #[serde(skip)] pub face: f32,
    #[serde(skip)] pub wt: f32,     // đếm ngược đổi hướng
    #[serde(skip)] pub ph: f32,     // pha bơi
    #[serde(skip)] pub coin_t: f32,
    #[serde(skip)] pub happy: f32,  // hiệu ứng tim
}

impl Fish {
    pub fn new(k: usize, id: u32) -> Fish {
        let mut f = Fish { id, k, name: NM[gen_range(0, NM.len())].to_string(), x: gen_range(0.2, 0.8), y: gen_range(0.25, 0.65),
            lv: 1, hg: 65.0, joy: 60.0, ..Default::default() };
        f.init();
        f
    }
    pub fn init(&mut self) {
        self.face = if gen_range(0, 2) == 0 { 1.0 } else { -1.0 };
        self.tx = self.x; self.ty = self.y;
        self.ph = gen_range(0.0, 6.28);
        self.coin_t = gen_range(8.0, 25.0);
        if self.k >= SP.len() { self.k = 0; }
        if self.lv == 0 { self.lv = 1; }
    }
    pub fn stage(&self) -> usize { if self.lv >= 10 { 2 } else if self.lv >= 5 { 1 } else { 0 } }
    pub fn tier(&self) -> usize { let mut t = 0; while t < 3 && self.lv >= TL5[t + 1] { t += 1; } t }
    pub fn cap_l(&self) -> u32 { if self.cg > 0 { self.cg * 10 + 9 } else { 10 } }
    pub fn need(&self) -> f64 { need_x(self.lv) }
    pub fn full9(&self) -> bool { self.cg > 0 && self.lv == self.cg * 10 + 9 && self.xp >= self.need() }
    pub fn size(&self) -> f32 { SP[self.k].s * [0.6, 0.82, 1.1][self.stage()] }
    pub fn realm(&self) -> String {
        if self.cg == 0 { return CG[0].to_string(); }
        let q = self.lv % 10;
        format!("{} {}", CG[self.cg as usize], if q < 3 { "sơ kỳ" } else if q < 6 { "trung kỳ" } else if q < 9 { "hậu kỳ" } else { "đỉnh phong" })
    }
    pub fn worth(&self) -> f64 {
        (SP[self.k].c * [0.4, 0.9, 1.7][self.stage()] * if self.ill > 0 { 0.5 } else { 1.0 } * (1.0 + 0.3 * self.cg as f64)).round()
    }
    pub fn exp_rate(&self) -> f64 {
        if self.ill > 0 || self.hg < 5.0 { return 0.0; }
        0.45 * self.lv as f64 * if self.joy > 70.0 { 1.25 } else { 1.0 } * if self.hg < 25.0 { 0.6 } else { 1.0 } * (1.0 + 0.08 * self.cg as f64)
    }
    pub fn can_eat(&self, food: usize) -> bool {
        let t = FO[food].t; let q = self.tier();
        t <= q && (t + 1 >= q || self.hg < 25.0)
    }
    pub fn mood(&self) -> (&'static str, &'static str, bool) {
        match self.ill {
            1 => return ("Đầy bụng", "Ăn quá no nên bị bệnh. Uống thuốc, hoặc để cá nhịn một lúc.", true),
            2 => return ("Nấm da", "Nước bẩn nên bị bệnh. Lau sạch bể rồi chờ một lúc, hoặc uống thuốc.", true),
            3 => return ("Tẩu hỏa nhập ma", "Đột phá hỏng, linh khí chạy loạn. Uống thuốc đúng giai đoạn, hoặc chờ 10 phút.", true),
            _ => {}
        }
        if self.hg < 5.0 { return ("Đói lả", "Cá sắp kiệt sức, không tu luyện được. Cho ăn ngay nhé.", true); }
        if self.hg < 25.0 { return ("Đói", "Cá đói, tu luyện sẽ chậm lại.", true); }
        if self.hg > 100.0 { return if self.lv < 10 { ("Quá no", "Ăn thêm nữa là dễ đầy bụng đấy.", true) } else { ("No căng", "Cá no căng, không cần ăn thêm.", false) }; }
        if self.joy < 25.0 { return ("Buồn", "Vuốt ve, cho ăn ngon và lau bể để cá vui lên.", true); }
        if self.joy > 70.0 { return ("Hạnh phúc", "Cá vui nên tu luyện nhanh hơn 25%.", false); }
        if self.hg > 75.0 { return ("No bụng", "Cá no nê, chưa cần ăn thêm.", false); }
        ("Bình thường", "Cá đang khỏe.", false)
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct State {
    pub xu: f64,
    pub fish: Vec<Fish>,
    pub cap: usize,
    pub med: [u32; 4],
    pub dirt: Vec<(f32, f32)>,
    pub food: usize,
    pub fed: u32,
    pub coins: u32,
    pub wiped: u32,
    pub cured: u32,
    pub expand: u32,
    pub goal: usize,
    pub next_id: u32,
    pub t: f64,
}

impl Default for State {
    fn default() -> State {
        let mut s = State { xu: 200.0, fish: vec![], cap: 6, med: [1, 0, 0, 0], dirt: vec![(0.16, 0.4), (0.83, 0.56)], food: 0,
            fed: 0, coins: 0, wiped: 0, cured: 0, expand: 0, goal: 0, next_id: 1, t: now() };
        for k in [0, 1, 0] { let id = s.next_id; s.next_id += 1; s.fish.push(Fish::new(k, id)); }
        s
    }
}

pub struct Goal { pub text: &'static str, pub target: u32, pub reward: f64 }
pub const GOALS: [Goal; 10] = [
    Goal { text: "Cho cá ăn 10 viên mồi", target: 10, reward: 50. },
    Goal { text: "Nhặt 20 viên linh thạch cá nhả ra", target: 20, reward: 80. },
    Goal { text: "Lau sạch 5 vết bẩn", target: 5, reward: 60. },
    Goal { text: "Nuôi 5 con cá", target: 5, reward: 120. },
    Goal { text: "Có cá đạt cảnh giới Khấu Cung", target: 1, reward: 200. },
    Goal { text: "Mở rộng bể 1 lần", target: 1, reward: 150. },
    Goal { text: "Có cá đạt Chân Mệnh", target: 6, reward: 3000. },
    Goal { text: "Có cá đạt Cổ Thánh", target: 13, reward: 12000. },
    Goal { text: "Có cá đạt Thánh Hoàng", target: 15, reward: 30000. },
    Goal { text: "Có cá đạt Tiên Đế", target: 18, reward: 60000. },
];

impl State {
    pub fn goal_val(&self, i: usize) -> u32 {
        match i {
            0 => self.fed, 1 => self.coins, 2 => self.wiped, 3 => self.fish.len() as u32,
            4 | 6 | 7 | 8 | 9 => self.max_cg(), 5 => self.expand, _ => 0,
        }
    }
    pub fn max_cg(&self) -> u32 { self.fish.iter().map(|f| f.cg).max().unwrap_or(0) }
    pub fn max_lv(&self) -> u32 { self.fish.iter().map(|f| f.lv).max().unwrap_or(1) }
    pub fn max_tier(&self) -> usize { self.fish.iter().map(|f| f.tier()).max().unwrap_or(0) }
    pub fn expand_cost(&self) -> f64 { 300.0 * 2f64.powi(self.cap as i32 - 6) }
    pub fn add_fish(&mut self, k: usize) -> usize {
        let id = self.next_id; self.next_id += 1;
        self.fish.push(Fish::new(k, id));
        self.fish.len() - 1
    }

    /// Thêm kinh nghiệm; trả về thông báo nếu có chuyện lớn
    pub fn add_exp(f: &mut Fish, v: f64) -> Option<String> {
        if !(v > 0.0) || f.full9() { return None; }
        f.xp += v;
        let mut msg = None;
        while f.xp >= f.need() && f.lv < f.cap_l() {
            f.xp -= f.need();
            f.lv += 1;
            if f.lv == 10 && f.cg == 0 {
                f.cg = 1;
                f.ill = 0;
                msg = Some(format!("{} đạt cấp 10, bước vào cảnh giới Khấu Cung!", f.name));
            }
        }
        if f.cg > 0 && f.lv == f.cap_l() && f.xp >= f.need() {
            f.xp = f.need();
            if msg.is_none() && f.cg < CG_MAX { msg = Some(format!("{} đầy kinh nghiệm, có thể đột phá {}", f.name, CG[f.cg as usize + 1])); }
        } else if f.cg == 0 && f.lv >= 10 { f.xp = 0.0; }
        msg
    }

    /// Đột phá: trả về (thành công, thông báo)
    pub fn breakthrough(&mut self, i: usize) -> String {
        let cost = brk(self.fish[i].cg);
        let f = &self.fish[i];
        if !f.full9() { return "Chưa đầy kinh nghiệm.".into(); }
        if f.cg >= CG_MAX { return "Phi thăng Thập Tam Châu sẽ mở ở bản cập nhật sau.".into(); }
        if f.ill > 0 { return format!("{} đang bệnh, chưa đột phá được.", f.name); }
        if self.xu < cost { return format!("Cần {} hạ thạch để đột phá.", fmt_num(cost)); }
        self.xu -= cost;
        let ch = self.break_chance(i);
        let f = &mut self.fish[i];
        if gen_range(0.0, 100.0) < ch {
            f.cg += 1; f.lv += 1; f.xp = 0.0; f.joy = (f.joy + 20.0).min(100.0); f.happy = 3.0;
            format!("Đột phá thành công! {} bước vào {}.", f.name, CG[f.cg as usize])
        } else {
            f.xp *= 0.7; f.ill = 3; f.ill_t = now();
            format!("Đột phá thất bại, {} tẩu hỏa nhập ma.", f.name)
        }
    }
    pub fn break_chance(&self, i: usize) -> f64 {
        let f = &self.fish[i];
        ((95.0 - 2.5 * f.cg as f64).max(50.0) + if f.joy > 70.0 { 5.0 } else { 0.0 }).min(97.0)
    }

    pub fn use_med(&mut self, i: usize, n: usize) -> String {
        if self.med[n] == 0 { return format!("Bạn chưa có {}.", MED[n].0); }
        let ft = self.fish[i].tier();
        if n == 0 && self.fish[i].lv >= 10 || n > 0 && ft > MED[n].3 { return format!("{} quá yếu, không có tác dụng với {}.", MED[n].0, self.fish[i].name); }
        self.med[n] -= 1;
        let targets: Vec<usize> = if n == 3 { (0..self.fish.len()).filter(|&j| self.fish[j].tier() <= 3).collect() } else { vec![i] };
        for j in targets {
            let f = &mut self.fish[j];
            if f.ill > 0 { f.ill = 0; self.cured += 1; }
            if n > 0 { f.hg = f.hg.max(100.0); f.joy = 100.0; }
            f.happy = 3.0;
        }
        if n == 3 { format!("{} lan khắp bể, cả đàn no nê và vui vẻ.", MED[n].0) } else { format!("{} uống {}, khỏe hẳn lên.", self.fish[i].name, MED[n].0) }
    }

    /// Tính phần thời gian vắng mặt; trả về thông báo
    pub fn away(&mut self) -> Option<String> {
        let m = ((now() - self.t) / 60.0).clamp(0.0, 480.0) as f32;
        self.t = now();
        if m < 2.0 { return None; }
        let mut gain = 0.0;
        for f in self.fish.iter_mut() {
            f.init();
            let sec = m as f64 * 60.0;
            // tu luyện nửa tốc độ khi vắng, theo từng chặng để cá đói dần
            let steps = 20;
            for _ in 0..steps {
                let r = f.exp_rate() * 0.5;
                State::add_exp(f, r * sec / steps as f64);
                f.hg = (f.hg - m / steps as f32).max(f.hg.min(20.0));
            }
            f.joy = (f.joy - m * 0.7).max(f.joy.min(30.0));
            if f.ill > 0 && now() - f.ill_t > 600.0 { f.ill = 0; }
            gain += SP[f.k].v * (1.0 + 0.3 * f.cg as f64) * (m as f64 * 60.0 / 25.0) * 0.3;
        }
        let gain = gain.round();
        self.xu += gain;
        for _ in 0..((m / 5.0) as usize).min(6) { self.add_dirt(); }
        Some(format!("Bạn vắng {} phút. Đàn cá tu luyện và nhả ra {} hạ thạch.", m as u32, fmt_num(gain)))
    }
    pub fn add_dirt(&mut self) {
        if self.dirt.len() < 12 { self.dirt.push((gen_range(0.08, 0.92), gen_range(0.15, 0.8))); }
    }

    pub fn save_path() -> std::path::PathBuf {
        #[cfg(target_os = "android")]
        {
            static DIR: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            let d = DIR.get_or_init(|| crate::platform::files_dir().unwrap_or_else(|| "/data/data/vn.denhatngutong.game/files".into()));
            std::path::PathBuf::from(d).join("save.json")
        }
        #[cfg(not(target_os = "android"))]
        { std::path::PathBuf::from("save_denhatngutong.json") }
    }
    pub fn save(&mut self) {
        self.t = now();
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
                for f in s.fish.iter_mut() { f.init(); }
                if s.food >= FO.len() { s.food = 0; }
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
        // lên tới cấp 10 thì vào Khấu Cung
        for _ in 0..2000 { State::add_exp(f, 50.0); }
        assert_eq!(f.cg, 1);
        assert_eq!(f.lv, 19);
        assert!(f.full9());
        s.xu = 1e9;
        let mut ok = false;
        for _ in 0..50 { s.fish[0].ill = 0; let m = s.breakthrough(0); if m.contains("thành công") { ok = true; break; } }
        assert!(ok);
        assert_eq!(s.fish[0].cg, 2);
        assert_eq!(s.fish[0].lv, 20);
        // lưu rồi đọc lại
        let j = serde_json::to_string(&s).unwrap();
        let t: State = serde_json::from_str(&j).unwrap();
        assert_eq!(t.fish[0].cg, 2);
        assert_eq!(t.fish.len(), 3);
    }
    #[test]
    fn vang_mat() {
        let mut s = State::default();
        s.t = now() - 3600.0;
        let xu = s.xu;
        let m = s.away().unwrap();
        assert!(s.xu > xu, "{}", m);
        assert!(s.fish.iter().all(|f| f.hg <= 65.0 && f.hg >= 5.0));
        assert!(s.fish.iter().all(|f| f.lv > 1));
    }
}
