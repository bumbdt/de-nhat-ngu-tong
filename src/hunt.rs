// Lịch luyện (map cày quái, boss, luyện khí) và Động phủ (công trình, danh hiệu, vòng quay, cường hóa)
use crate::battle::*;
use crate::data::*;
use crate::economy::*;
use crate::fish::*;
use crate::game::*;

pub struct Map { pub n: &'static str, pub a: u32, pub b: u32, pub mobs: [&'static str; 3], pub boss: &'static str }
const fn mp(n: &'static str, a: u32, b: u32, mobs: [&'static str; 3], boss: &'static str) -> Map { Map { n, a, b, mobs, boss } }
/// 25 vùng, mỗi vùng ứng với một chương trong chuong.rs
pub const MP: [Map; 25] = [
    mp("Thanh Khê Thủy Vực", 0, 1, ["Tôm gai", "Cua đá", "Lươn bùn"], "Cự Cua Vương"), mp("Hắc Thủy Đầm", 2, 3, ["Thủy xà", "Hắc ngư", "Cá sấu non"], "Hắc Thủy Mãng"), mp("Vạn Yêu Lâm Hải", 4, 5, ["Hải yêu", "Bạch tuộc độc", "Sứa lửa"], "Vạn Yêu Hải Vương"),
    mp("Huyết Sắc Hải Câu", 6, 7, ["Huyết sa", "Quỷ ngư", "Huyết giao"], "Huyết Giao Long"), mp("Thận Lâu Mê Vụ", 8, 9, ["Sò ma", "Ảo ngư", "Vụ linh"], "Huyễn Thận"), mp("Cửu U Hàn Đàm", 10, 11, ["Hàn băng quy", "U linh ngư", "Băng giao"], "Cửu U Băng Phượng"),
    mp("Cổ Thánh Di Tích", 12, 13, ["Thạch khôi", "Tàn hồn thánh thú", "Cổ giáp ngư"], "Cổ Thánh Tàn Hồn"), mp("Lôi Trạch", 14, 15, ["Điện ngư", "Lôi man", "Chớp thú"], "Lôi Man Vương"), mp("Thần Hoàng Long Uyên", 16, 17, ["Long tôm", "Giao long", "Thần hoàng xà"], "Thần Hoàng Cổ Long"),
    mp("Vũ Môn Cửu Giới", 18, 18, ["Thác linh", "Hắc lân ngư", "Môn thú"], "Hắc Lân Ma Giao"),
    mp("Hỗn Độn Hải", 19, 20, ["Hỗn độn ngư", "Hư không trùng", "Đạo thú"], "Hỗn Độn Cự Kình"), mp("Đạo Xà Cốc", 21, 22, ["Đạo xà", "Cửu đầu trăn", "Hóa xà"], "Vạn Xà Chi Mẫu"), mp("Hổ Sa Quần Đảo", 23, 24, ["Hổ sa", "Kiếm ngư", "Cua cướp biển"], "Kim Nha Hổ Sa"),
    mp("Vạn Hóa Tinh Hà", 25, 26, ["Tinh ngư", "Thủy hầu", "Tinh hà giao"], "Vô Chi Kỳ"), mp("Lưu Sa Hải", 27, 28, ["Sa trùng", "Ốc sa mạc", "Cát ảnh"], "Lưu Sa Cự Trùng"), mp("Thánh Hiền Thiên Lộ", 29, 30, ["Thiên binh hồn", "Thánh hiền ảnh", "Kim giáp thú"], "Thiên Lộ Thủ Hộ"),
    mp("Đồ Đằng Cổ Địa", 31, 32, ["Đồ đằng thú", "Ma thần tàn ảnh", "Cổ vương ngư"], "Thập Nhị Đồ Đằng Thú"), mp("Vũ Môn Trung Giới", 33, 33, ["Nguyệt ngư", "Ám triều", "Côn tử"], "Thôn Nguyệt Côn"),
    mp("Tiên Đạo Phế Tích", 34, 35, ["Mộc khôi", "Phế khí", "Thai tức thú"], "Phế Tích Tiên Khôi"), mp("Huyết Tuyền Cung", 36, 37, ["Huyết tuyền yêu", "Huyết sứa", "Cung nữ ảnh"], "Huyết Tuyền Yêu Hậu"), mp("Bất Hủ Thần Sơn", 38, 39, ["Bất hủ yêu", "Thần sơn quy", "Chân tôn ảnh"], "Bất Hủ Thần Quy"),
    mp("Ngự Thiên Vân Hải", 40, 41, ["Vân ngư", "Ngự thiên thú", "Phong điểu"], "Vân Hải Kim Bằng"), mp("Thủy Tổ Đạo Trường", 42, 42, ["Đạo trường hộ vệ", "Đạo thống ảnh", "Mặc ảnh"], "Mặc Lân"),
    mp("Vô Thượng Hắc Ám Vực", 43, 44, ["Hắc ám sinh linh", "Ngụy tiên tàn hồn", "Cự đầu tàn ảnh"], "Hắc Ám Cự Đầu"), mp("Quy Khư", 45, 45, ["Quy khư tàn niệm", "Vô diện ngư", "Ma long tử"], "Quy Khư Ma Long"),
];
pub fn m_cm(i: usize) -> u32 { ((MP[i].a + MP[i].b) as f64 / 2.0).round().max(1.0) as u32 }
pub fn m_t(i: usize) -> usize { if MP[i].a > 0 { t_of_c(m_cm(i)) } else { 0 } }
pub fn lv_top(i: usize) -> u32 { (MP[i].b * 10 + 9).min(459) }
pub fn lv_r(i: usize) -> String { format!("{} đến {}", if MP[i].a > 0 { MP[i].a * 10 } else { 1 }, lv_top(i)) }
pub fn cg_r(i: usize) -> String { if MP[i].a == MP[i].b { cg_name(MP[i].a).into() } else if MP[i].a > 0 { format!("{} đến {}", cg_name(MP[i].a), cg_name(MP[i].b)) } else { format!("Phàm ngư đến {}", cg_name(MP[i].b)) } }
pub fn mob_cp(i: usize) -> f64 { (cp_u(&ai_foes(m_cm(i), 2)[0]) * if MP[i].a > 0 { 1.0 } else { 0.45 }).round() }
/// boss giữ vùng i: một mình, máu dày, có tranh và đặc tính riêng (chuong::CH)
pub fn mb_foes(i: usize) -> Vec<Unit> {
    let m = &MP[i]; let c = &crate::chuong::CH[i]; let tg = crate::chuong::la_tg(i); let mut u = ai_foes(m.b.max(1), 4); let n = i.min(20) as f64; let (hq, aq) = (1.0 + 0.022 * n, 1.0 + 0.008 * n); // bù cho di vật và pháp bảo từ bí cảnh
    for x in u.iter_mut() { x.hp *= if m.a > 0 { 1.5 } else { 0.62 } * if tg { 1.75 } else { 1.0 } * c.x.0 * hq; x.max = x.hp; x.hv = x.hp; x.atk *= if m.a > 0 { 1.15 } else { 0.70 } * if tg { 1.20 } else { 1.0 } * c.x.1 * aq; x.f.n = m.boss.into(); x.f.le = c.le.into(); x.f.le2 = String::new(); x.sks = crate::chieu::trum_sk(i, &x.f); x.sp = c.sp; if c.sp == "mac" { crate::truyen::mac_lan(&mut x.f); } }
    u
}
impl State { /// đã hạ trong truyện thì đánh lại được, boss của chương đang đi thì phải đủ nhiệm vụ
    pub fn trum_mo(&self, i: usize) -> bool { (self.ch as usize) > i || self.chi() == i && self.ch_san() }
    /// boss của chương thua hụt thì còn mang thương tích: mỗi trận đánh mất hơn 40% máu bớt 5% máu trận sau, nhiều nhất 50%. Nhờ vậy không ai kẹt mãi một chương
    /// Đã qua bí cảnh của vùng thì biết trước chỗ yếu, bớt thêm 8%
    pub fn vet(&self) -> f64 { self.cht.min(10) as f64 * 0.05 }
    pub fn trum_thuong(&self, i: usize) -> f64 { if !self.het_truyen() && self.ch as usize == i { self.vet() + if self.dv_sao(i) > 0 { 0.08 } else { 0.0 } } else { 0.0 } }
    /// ghi một trận thua, `con` là phần máu boss còn lại; trả về phần thương tích đang mang
    pub fn trum_thua(&mut self, i: usize, con: f64) -> f64 { if !self.het_truyen() && self.ch as usize == i && self.ch_san() && con < 0.6 { self.cht = (self.cht + 1).min(10); } self.trum_thuong(i) } }
/// trận với boss vùng i, boss đang bớt `thuong` phần máu
pub fn tran_trum(i: usize, doi: Vec<Fish>, thuong: f64) -> Battle { let mut l = mb_foes(i); for u in l.iter_mut() { u.hp *= 1.0 - thuong; u.max = u.hp; u.hv = u.hp; } let mut b = Battle::with_foes(0, doi, l, None); b.mb = Some(i); b.luat = crate::luat::dang(crate::chuong::CH[i].l); b }
/// boss của chương đang đi gặp đội quá mạnh: nó dốc toàn lực, hệ số (máu, công)
/// từ 1.30: boss chương giữ đúng sức của nó, đội vượt xa thì thắng nhanh (người chơi: cá mạnh mà đánh không thấy lợi)
pub fn trum_suc(_i: usize, _doi: &[Fish], _thuong: f64) -> (f64, f64) { (1.0, 1.0) }
#[cfg(test)]
pub fn boss_cp(i: usize) -> f64 { cp_u(&mb_foes(i)[0]) }
pub const HON: [&str; 7] = ["Phàm phẩm Yêu Hồn", "Linh phẩm Yêu Hồn", "Thánh phẩm Yêu Hồn", "Hoàng phẩm Yêu Hồn", "Đế phẩm Yêu Hồn", "Tổ phẩm Yêu Hồn", "Tiên phẩm Yêu Hồn"];
/// công thức rèn, theo thứ tự EQN
pub const CR: [[(&str, i64); 2]; 6] = [[("khoang", 8), ("yd", 2)], [("khoang", 6), ("thao", 4)], [("khoang", 4), ("yd", 4)], [("thao", 6), ("yd", 3)], [("khoang", 5), ("yd", 3)], [("khoang", 4), ("thao", 6)]];

// ---- động phủ ----
pub struct Dl { pub k: &'static str, pub n: &'static str, pub d: &'static str, pub c: f64 }
pub const DL: [Dl; 5] = [
    Dl { k: "lm", n: "Linh Mạch", d: "Kinh nghiệm cá +5% mỗi cấp", c: 1500.0 },
    Dl { k: "tb", n: "Tàng Bảo Khố", d: "Linh thạch từ mỏ và ải +5% mỗi cấp", c: 8000.0 },
    Dl { k: "dv", n: "Diễn Võ Đường", d: "Sức mạnh và máu +4% mỗi cấp", c: 6000.0 },
    Dl { k: "al", n: "Ấp Linh Đài", d: "Linh noãn nở và cha mẹ hồi sức nhanh hơn 5% mỗi cấp", c: 5000.0 },
    Dl { k: "tc", n: "Thiên Cơ Các", d: "Kết đạo lữ dễ ra cá hiếm hơn mỗi cấp", c: 12000.0 },
];
pub const TIT: [(&str, f64); 7] = [("Tiểu môn", 1e4), ("Tam lưu tông", 1e5), ("Nhị lưu tông", 5e5), ("Nhất lưu tông", 2e6), ("Đại tông môn", 1e7), ("Thánh địa", 5e7), ("Tiên tông", 5e8)];
pub const WH: [(&str, f64, &str); 8] = [("Hạ thạch", 28.0, "#5c4a26"), ("5 ngọc", 18.0, "#1f4a4a"), ("3 thuốc", 15.0, "#33502f"), ("Bùa", 14.0, "#5a3344"), ("Pháp bảo", 11.0, "#6a4a20"), ("Linh noãn Thánh phẩm", 8.0, "#3f3868"), ("60 ngọc", 4.0, "#264566"), ("Linh noãn Tiên sự kiện", 2.0, "#7a2c22")];
pub fn en_x(e: &Equip) -> f64 { (1500.0 * 1.6f64.powi(e.p as i32) * (1.0 + e.r as f64) / 100.0).round() * 100.0 }
pub fn en_p(e: &Equip) -> f64 { [100.0, 100.0, 95.0, 90.0, 80.0, 70.0, 60.0, 55.0, 50.0, 45.0, 40.0, 35.0, 30.0, 25.0, 20.0, 0.0][(e.p as usize).min(15)] }
pub fn eq_x(e: &Equip) -> f64 { (U[e.r] * (1.5 + (7.0 + 7.0 * e.r as f64) * e.tot() / 12.0) * (1.0 + 0.15 * e.p as f64)).round().max(1.0) }

/// càng lên cao, một cấp càng cần nhiều quái: 40 con ở Phàm ngư, khoảng 160 ở Tiên Đế, 560 ở Chân Tiên
pub fn cham(c: u32) -> f64 { 1.0 + (c as f64 / 9.0).powf(1.6) }
impl State {
    pub fn h_max(&self) -> usize { 3 + (self.max_cg() / 5) as usize }
    pub fn hunters(&self) -> usize { self.fish.iter().filter(|f| f.tk == "map").count() }
    pub fn best_map(&self, f: &Fish) -> usize {
        let mut b = 0; let c = f.cp();
        for i in 0..MP.len() { if f.cg < MP[i].a { break; } if c / mob_cp(i) >= 0.8 || i == 0 { b = i; } }
        b
    }
    pub fn send(&mut self, fi: usize, i: usize) {
        let f = &mut self.fish[fi]; f.tk = "map".into(); // vẫn ở trong đội ra trận: có trận thì gọi về đánh, xong lại đi tiếp
        f.mp = i as u32; f.hq = 0.0; if f.ah.is_none() { f.ah = Some(1); }
    }
    pub fn recall(&mut self, fi: usize, why: &str) -> String {
        let f = &mut self.fish[fi]; f.tk = "chinh".into(); f.x = 0.2 + r() as f32 * 0.6; f.y = 0.3 + r() as f32 * 0.4; f.aht = now_ms() + 25000.0;
        if why.is_empty() { String::new() } else { format!("{} trở về hồ để {}", f.n, why) }
    }
    pub fn hlog(&mut self, m: String) { self.hlog.insert(0, m); self.hlog.truncate(12); }
    /// đánh quái tự động trong `sec` giây
    pub fn hunt_tick(&mut self, sec: f64) -> Vec<String> {
        let mut out = vec![];
        let mods = self.gain_x(); let bfe = if self.now_bf("exp") { 2.0 } else { 1.0 } * (1.0 + self.dvx("exp"));
        for fi in 0..self.fish.len() {
            if self.fish[fi].tk != "map" { continue; }
            let i = self.fish[fi].mp as usize;
            if i >= MP.len() { self.recall(fi, ""); continue; }
            if self.fish[fi].full9() { out.push(self.recall(fi, "độ kiếp")); continue; }
            let rr = self.fish[fi].cp() / mob_cp(i); let sx = self.tc_x(i);
            let f = &mut self.fish[fi];
            f.hq += 1.2 * rr.clamp(0.4, 3.0) * sec.min(8.0 * 3600.0) / 60.0;
            let n = f.hq.floor().min(3000.0); if n < 1.0 { continue; }
            f.hq -= n; f.kq += n;
            let t = m_t(i); let top = lv_top(i);
            let o = if f.lv > top { (1.0 - (f.lv - top) as f64 * 0.08).max(0.1) } else { 1.0 };
            if let Some(m) = State::add_exp(f, xp_doi(f.lv) * n * need_cu(top) * 0.025 / cham(MP[i].b) * o * bfe * sx) { out.push(m); }
            let nm = f.n.clone();
            self.st_add("quai", n); *self.tck.entry(i as u32).or_insert(0.0) += n;
            self.add_l(n * RT[t] * 0.3 * mods * sx, GT[t]);
            let mt = (n * 0.06 + r()).floor() as usize;
            for _ in 0..mt { let k = any(&["thao", "khoang", "yd"]); self.put(k, t, 1); }
            let eq = (n * 0.004 + r()).floor() as usize;
            for _ in 0..eq { if self.bag.len() >= 80 { break; } let e = mk_eq((t + if r() < 0.1 { 1 } else { 0 }).min(6)); let s = format!("{} nhặt được {} {} +{}", nm, EQN[e.i], rk_name(e.r), e.v); self.bag.push(e); self.hlog(s); }
            let hn = (n * 0.0025 + r()).floor() as i64;
            if hn > 0 { self.put("hon", t, hn); self.hlog(format!("{} thu được {} {}", nm, hn, HON[t])); }
            if self.fish[fi].full9() { out.push(self.recall(fi, "độ kiếp")); }
        }
        out
    }
    /// tự gửi cá đi lịch luyện
    pub fn auto_send(&mut self) {
        if self.hunters() >= self.h_max() { return; }
        for fi in 0..self.fish.len() {
            let f = &self.fish[fi];
            if f.ah.unwrap_or(0) > 0 && !crate::more::away(f) && !f.full9() && f.bq == 0 && now_ms() > f.aht && f.ill.is_empty() {
                let b = self.best_map(f);
                if f.cp() / mob_cp(b) >= 0.5 { self.send(fi, b); return; }
            }
        }
    }
    /// thắng boss
    pub fn mb_loot(&mut self, i: usize, team: &[String]) -> String {
        let t = m_t(i); let rr = (t + if r() < 0.35 { 1 } else { 0 } + if r() < 0.05 { 1 } else { 0 }).min(6);
        let mut e = mk_eq(rr); e.v = (e.v * 1.3).round(); let d = format!("{} {} +{}", EQN[e.i], rk_name(rr), e.v); self.bag.push(e);
        let n = 1 + if r() < 0.5 { 1 } else { 0 }; self.put("hon", t, n);
        let lua = if r() < if crate::chuong::la_tg(i) { 0.30 } else { 0.12 } + self.dvx("lua") { 1 } else { 0 }; self.nbh += lua;
        let v = (RT[t] * 6.0 * self.gain_x()).round(); self.add_l(v, GT[t]);
        for id in team { if let Some(fi) = self.find(id) { let f = &mut self.fish[fi]; let x = f.need() * 0.08; State::add_exp(f, x); f.tm += 1.0; } }
        let mut ex = if lua > 0 { ", 1 Niết Bàn Hỏa".to_string() } else { String::new() };
        if r() < 0.30 { ex += &format!(", {}", self.vk_roi(t)); }
        if self.ti_boss() { ex += ", 1 Thiên Ti"; }
        if !self.bk.contains_key(&i.to_string()) { self.bk.insert(i.to_string(), 1); self.ngoc += 10.0; ex += ", 10 ngọc lần đầu hạ boss"; }
        self.bcd.insert(i.to_string(), now_ms() + 20.0 * 60000.0); self.st_add("boss", 1.0); *self.tcb.entry(i as u32).or_insert(0) += 1;
        self.hlog(format!("Hạ {}: {}", MP[i].boss, d));
        format!("{}, {} {}, {} {}{} và kinh nghiệm cho cả đội", d, n, HON[t], fmt_num(v), CU[GT[t]], ex)
    }
    pub fn lk_ok(&self, i: usize, t: usize, hon: bool) -> bool {
        t <= self.max_tier() && CR[i].iter().all(|(k, v)| self.has(k, t) >= *v) && (!hon || self.has("hon", t) >= 1) && self.bal(GT[t]) >= U[t] * 10.0
    }
    pub fn forge(&mut self, i: usize, t: usize, hon: bool) -> Option<Equip> {
        if !self.lk_ok(i, t, hon) { return None; }
        for (k, v) in CR[i] { self.put(k, t, -v); }
        if hon { self.put("hon", t, -1); }
        self.pay_l(U[t] * 10.0, GT[t]);
        let rr = (t + if hon { 1 } else { 0 } + if r() < 0.08 { 1 } else { 0 }).min(6);
        let mut e = mk_eq(rr); e.i = i; if hon { e.v = (e.v * 1.25).round(); }
        self.bag.push(e.clone()); self.st_add("ren", 1.0);
        Some(e)
    }
    pub fn smash(&mut self, x: usize) -> String {
        let mut n = 0; let mut o = [0i64; 7]; let mut keep = vec![];
        let mut th = 0.0; for e in std::mem::take(&mut self.bag) { if e.r <= x && e.d == 0 { let q = 2 + e.p as i64; o[e.r] += q; n += 1; th += e.ra(); } else { keep.push(e); } }
        self.bag = keep; self.tinh += th;
        for r_ in 0..7 { if o[r_] > 0 { self.put("khoang", r_, o[r_]); } }
        if n == 0 { return String::new(); }
        format!("Phân giải {} món, được {} tinh hoa, {}", n, fmt_num(th), (0..7).filter(|&r_| o[r_] > 0).map(|r_| format!("{} {}", o[r_], KN[r_])).collect::<Vec<_>>().join(", "))
    }
    pub fn th_off(&self, t: usize) -> Vec<(String, Equip)> {
        let sl = (now_ms() / 1.8e6).floor() as u64;
        (0..4).map(|j| {
            let rr = (t + if hsh(((sl % 9973) + j * 7) as f64, (t * 13 + 5) as f64) < 0.15 { 1 } else { 0 }).min(6);
            (format!("{}-{}-{}", sl, t, j), { let q = hsh((j + 3) as f64, ((sl % 991) + t as u64) as f64); let mut e = Equip { i: (j % 3) as usize, r: rr, v: (crate::bo::NEN[rr] * (0.9 + 0.25 * q)).round(), l: 1, m: 1, ..Default::default() }; for n in 0..3u64 { e.a.push((((sl + j * 5 + n * 4) % 13) as u8, (hsh((j + n) as f64, (sl % 877) as f64) * 100.0) as u8)); } if rr >= 2 && q > 0.6 { e.b = 1 + ((sl + j) % 8) as u8; } let mut n = 0u64; crate::linhtinh::gan(&mut e, "", &mut || { n += 1; hsh((j + n * 3) as f64, (sl % 811) as f64) }); e })
        }).collect()
    }
    // ---- động phủ ----
    pub fn dl(&self, k: &str) -> u32 { self.dl.get(k).copied().unwrap_or(0) }
    pub fn dl_x(&self, i: usize) -> f64 { (DL[i].c * 1.32f64.powi(self.dl(DL[i].k) as i32) / 100.0).round() * 100.0 }
    pub fn dl_n(&self, i: usize) -> f64 { let l = self.dl(DL[i].k); if (l + 1) % 5 != 0 { 0.0 } else { 3.0 + l as f64 } }
    pub fn dl_up(&mut self, i: usize) -> bool {
        let (x, n) = (self.dl_x(i), self.dl_n(i));
        if self.xu < x || self.ngoc < n { return false; }
        self.xu -= x; self.ngoc -= n; *self.dl.entry(DL[i].k.into()).or_insert(0) += 1; true
    }
    /// xem trước nâng nhiều cấp một lượt: lên được mấy cấp (nhiều nhất `muon`), tốn bao nhiêu hạ thạch và ngọc
    pub fn dl_nhieu(&self, i: usize, muon: u32) -> (u32, f64, f64) {
        let l0 = self.dl(DL[i].k); let (mut n, mut x, mut g) = (0, 0.0, 0.0);
        while n < muon { let l = l0 + n; let cx = (DL[i].c * 1.32f64.powi(l as i32) / 100.0).round() * 100.0; let cg = if (l + 1) % 5 != 0 { 0.0 } else { 3.0 + l as f64 }; if x + cx > self.xu || g + cg > self.ngoc { break; } x += cx; g += cg; n += 1; }
        (n, x, g)
    }
    /// hệ số kinh nghiệm từ động phủ và danh hiệu
    pub fn dp_exp(&self) -> f64 { (1.0 + 0.05 * self.dl("lm") as f64) * (1.0 + 0.03 * self.tit as f64) }
    pub fn wh_give(&mut self, i: usize) -> String {
        match i {
            0 => { let v = ((3000.0 + self.lv as f64 * 1500.0) * (0.6 + r())).round(); self.xu += v; format!("{} hạ thạch", fmt_num(v)) }
            1 => { self.ngoc += 5.0; "5 ngọc".into() }
            2 => { let t = self.max_tier().min(6); self.med[t] += 3; format!("3 {}", vs(&t_med(t))) }
            3 => { let b = any(&["exp", "an", "xu", "dao", "bien"]); let m = crate::extras::bf_m(b, self.max_tier()); self.use_bf(b, m); vs(&t("BF")[b][0]).to_string() }
            4 => { let e = mk_eq(4); let s = format!("{} Đế phẩm +{}", EQN[e.i], e.v); self.bag.push(e); s }
            5 | 7 if !self.room() => { self.ngoc += if i == 5 { 15.0 } else { 80.0 }; format!("{} ngọc (các hồ hết chỗ cho linh noãn)", if i == 5 { 15 } else { 80 }) }
            5 => { let k = self.rnd_k(); self.egg1(&k, 2, "vòng quay"); format!("linh noãn {} Thánh phẩm", sp_name(&k)) }
            6 => { self.ngoc += 60.0; "60 ngọc".into() }
            _ => {
                let l: Vec<&str> = sp_keys().into_iter().filter(|k| vs(&sp(k)["src"]) == "sk").collect();
                let k = if l.is_empty() { self.rnd_k() } else { any(&l).to_string() };
                self.egg1(&k, 6, "vòng quay"); format!("linh noãn {} Tiên phẩm", sp_name(&k))
            }
        }
    }
}
fn t_med(n: usize) -> serde_json::Value { t("MED")[n][0].clone() }
