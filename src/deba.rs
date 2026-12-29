// Đế Bá: thiên phú, tiên ao, căn cốt, thủy quân, chinh phạt vị diện, kỳ ngộ. Chuyện và mười lá cờ ở muoico.rs
use crate::data::*;
use crate::fish::*;
use crate::game::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Db { pub n: String, pub p: String, pub tp: String }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Qd { pub n: f64, pub l: u32, pub e: u32, pub g: String }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Wd { pub s: u32, pub c: String, pub cd: f64 }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Tde { pub i: usize, pub r: String, pub t: f64 }
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Tdr { pub d: String, pub n: u32 }

pub const TP: [(&str, &str, &str); 3] = [("thon", "Thôn Thiên Cổ Thể", "Bản nguyên và chiến lợi phẩm"), ("sat", "Sát Đế Bá Thể", "Sức chiến đấu của thủy quân"), ("dao", "Vạn Đạo Trận Tâm", "Kinh nghiệm của cả đàn cá")];
pub const DB_N: [&str; 4] = ["Vạn Cổ Ngư Đế", "Hỗn Độn Ngư Tôn", "Thái Cổ Hải Hoàng", "Cửu Thiên Ngư Thánh"];
pub const DB_P: [&str; 4] = ["Hỗn Độn Linh Trì", "Vạn Cổ Tiên Ao", "Thái Hư Thủy Cung", "Cửu U Linh Hồ"];
pub const HB: [&str; 7] = ["Phàm", "Linh", "Vương", "Hoàng", "Đế", "Thái Cổ", "Hỗn Độn"];
pub const HBX: [f64; 6] = [10.0, 40.0, 120.0, 350.0, 900.0, 2500.0];
pub const HBC: [&str; 7] = ["#d3dce0", "#9fe8c0", "#8fd0ff", "#ffd84a", "#ff9a6a", "#ff8ad8", "#c8a0ff"];
pub const HH: [(&str, &str, &str); 5] = [("tuong", "Chiến Tướng", "Toàn quân mạnh thêm 12%"), ("su", "Quân Sư", "Đoán đúng ý địch 95%"), ("tran", "Trận Sư", "Thương vong giảm 35%"), ("sat", "Sát Thủ", "Địch mất 8% quân trước khi đánh"), ("ve", "Thị Vệ", "Chịu ít sát thương hơn 12%")];
pub fn hh_name(k: &str) -> &'static str { HH.iter().find(|h| h.0 == k).map_or("", |h| h.1) }
pub const QD: [(&str, &str, &str, &str); 4] = [("Huyền Minh Thiết Giáp Quân", "Giáp dày, giảm thương vong", "#7a9ab8", "map"), ("Thôn Thiên Côn Bằng Vệ", "Cướp thêm bản nguyên", "#7a94ff", "mvoi"), ("U Minh Ám Ngư Sát Đội", "Sát thương cao hơn 30%", "#a06ae0", "lden"), ("Vạn Hải Trận Linh Sư", "Cứu chữa thương binh", "#4fc8a8", "long")];
pub const WD: [(&str, &str, &str, &str); 10] = [("Thanh Hà Hạ Giới", "Sông nước hiền hòa, linh khí mỏng", "#7fc8a0", "chep"), ("Huyết Sa Giới", "Biển cát đỏ, thủy quái khát máu", "#d8705a", "chach"), ("U Minh Thủy Vực", "Vực tối không ánh sáng", "#6a5a9a", "lden"), ("Vạn Kiếm Giới", "Cá cờ tu kiếm, sát khí ngút trời", "#8fa8d8", "co"), ("Phù Tang Tiên Đảo", "Tiên đảo trôi giữa mây và san hô", "#ff9fb8", "mao"), ("Chư Thiên Vạn Vực", "Vạn tộc tranh hùng", "#d8b04a", "bua"), ("Tiên Giới", "Tiên quân canh giữ cổng trời", "#a8e0ff", "rong"), ("Cổ Thần Hoang Vực", "Cổ thần ngủ say dưới hoang hải", "#b8905a", "vtay"), ("Hỗn Độn Hải", "Nơi trật tự tan rã", "#9a5ad0", "mvoi"), ("Kỷ Nguyên Cực Hạn", "Tận cùng của mọi Thiên Đạo", "#ffe9a0", "long")];
pub const WC: [(&str, &str, &str); 4] = [("thon", "Nhận bản nguyên tạ lễ", "Nhận ngay thật nhiều bản nguyên"), ("ve", "Nối dòng nước về hồ", "Mỗi giờ gửi về linh thạch và bản nguyên"), ("loan", "Nhờ dẫn đường", "Vị diện kế tiếp yếu đi 25%"), ("phuc", "Mời thủy thần về tông", "Nhận một viên linh noãn Hoàng phẩm và 100 quân")];
pub fn wc_name(k: &str) -> &'static str { WC.iter().find(|w| w.0 == k).map_or("", |w| w.1) }
pub const TA: [&str; 3] = ["Xung phong", "Bày trận", "Mai phục"];
pub const TAD: [&str; 3] = ["phá Bày trận", "phá Mai phục", "phá Xung phong"];
pub const TAH: [&str; 3] = ["Địch gióng trống, dồn quân lên trước.", "Địch lùi lại, kết thành trận thế.", "Mặt nước im lìm, không thấy bóng quân địch."];

pub struct Choice { pub t: &'static str, pub p: f64, pub k: [f64; 4], pub ok: &'static str, pub no: &'static str } // k: xu, ngọc, bản nguyên, quân
pub struct Event { pub d: &'static str, pub c: [Choice; 3] }
pub const TDE: [Event; 6] = [
    Event { d: "Một dải sao băng rơi xuống Linh Trì. Mặt nước sôi lên, dưới đáy lộ ra một viên linh noãn đá phát sáng.", c: [
        Choice { t: "Cho cá nuốt lấy tinh hoa", p: 0.7, k: [0.0, 0.0, 3.0, 0.0], ok: "Đàn cá gầm vang, linh khí cuộn trào.", no: "Tinh hoa quá mạnh, cá nôn ra hết." },
        Choice { t: "Đem bán cho thương hội", p: 1.0, k: [4000.0, 0.0, 0.0, 0.0], ok: "Thương hội trả giá hậu hĩnh.", no: "" },
        Choice { t: "Đập vỡ xem bên trong", p: 0.45, k: [0.0, 6.0, 0.0, 0.0], ok: "Bên trong toàn linh ngọc!", no: "Chỉ là một cục đá rỗng." }] },
    Event { d: "Sứ giả của một Đế Chủ lạ mặt tới, đòi ao của bạn cống nạp.", c: [
        Choice { t: "Đuổi thẳng", p: 0.55, k: [0.0, 0.0, 2.0, 25.0], ok: "Khí thế của bạn khiến thủy tộc bốn phương kéo tới đầu quân.", no: "Sứ giả nổi giận, đánh úp một toán lính gác." },
        Choice { t: "Vờ thuận theo, ngầm dò la", p: 0.75, k: [0.0, 4.0, 0.0, 0.0], ok: "Bạn moi được vị trí một kho ngọc.", no: "Sứ giả sinh nghi, bỏ đi." },
        Choice { t: "Nộp chút hạ thạch cho yên", p: 1.0, k: [-1500.0, 0.0, 0.0, 0.0], ok: "Sứ giả hài lòng rời đi.", no: "" }] },
    Event { d: "Đêm trăng tròn, một con cá già xin được kể bí mật của Cổ Thần.", c: [
        Choice { t: "Ngồi nghe tới sáng", p: 0.8, k: [0.0, 0.0, 2.0, 0.0], ok: "Bạn ngộ ra một phần đạo.", no: "Cá già ngủ quên giữa chừng." },
        Choice { t: "Mời cá già làm quân sư", p: 0.4, k: [0.0, 0.0, 0.0, 40.0], ok: "Cá già dẫn theo cả tộc tới đầu quân.", no: "Cá già lắc đầu từ chối." },
        Choice { t: "Hỏi chỗ chôn kho báu", p: 0.6, k: [6000.0, 0.0, 0.0, 0.0], ok: "Cá già chỉ ra một rương cổ.", no: "Rương đã bị lấy từ trước." }] },
    Event { d: "Giới bích rung chuyển, một khe nứt mở ra ngay trên mặt ao.", c: [
        Choice { t: "Cho quân trinh sát chui vào", p: 0.5, k: [0.0, 0.0, 5.0, 0.0], ok: "Quân trinh sát mang về một khối bản nguyên.", no: "Khe nứt khép lại, vài người lính không kịp về." },
        Choice { t: "Bịt khe nứt lại", p: 1.0, k: [0.0, 2.0, 0.0, 0.0], ok: "Năng lượng dư ngưng thành ngọc.", no: "" },
        Choice { t: "Thả câu qua khe nứt", p: 0.5, k: [8000.0, 0.0, 0.0, 0.0], ok: "Câu được cả một rương châu báu!", no: "Dây câu đứt, tay trắng." }] },
    Event { d: "Hai bầy linh ngư đánh nhau giành chỗ dưới gốc sen.", c: [
        Choice { t: "Bắt cả hai nhập ngũ", p: 0.7, k: [0.0, 0.0, 0.0, 30.0], ok: "Cả hai bầy răm rắp nghe lệnh.", no: "Cả hai bầy bỏ trốn trong đêm." },
        Choice { t: "Tổ chức đấu võ phân xử", p: 0.8, k: [3000.0, 0.0, 0.0, 0.0], ok: "Khán giả tới xem đông nghẹt, bán vé được khối hạ thạch.", no: "Trời mưa, không ai tới xem." },
        Choice { t: "Để chúng tự giải quyết", p: 0.5, k: [0.0, 0.0, 2.0, 0.0], ok: "Kẻ thắng đột phá, linh khí tỏa khắp ao.", no: "Cả hai cùng kiệt sức." }] },
    Event { d: "Thiên Đạo giáng xuống một câu hỏi: đạo của ngươi là gì?", c: [
        Choice { t: "Siêu thoát", p: 0.5, k: [0.0, 0.0, 4.0, 0.0], ok: "Thiên Đạo im lặng hồi lâu rồi ban thưởng.", no: "Thiên Đạo cười nhạt." },
        Choice { t: "Lợi ích", p: 0.8, k: [7000.0, 0.0, 0.0, 0.0], ok: "Thẳng thắn đấy. Thiên Đạo ném cho bạn một túi hạ thạch.", no: "Thiên Đạo quay lưng." },
        Choice { t: "Nuôi cá", p: 0.6, k: [0.0, 7.0, 0.0, 0.0], ok: "Thiên Đạo bật cười, tặng bạn một nắm ngọc.", no: "Thiên Đạo không hiểu." }] },
];

/// một trận chinh phạt
pub struct War { pub i: usize, pub s: u32, pub sw: bool, pub o: f64, pub om: f64, pub e: f64, pub em: f64, pub rd: u32, pub t: f32, pub inn: usize, pub hint: &'static str, pub log: String, pub end: u8, pub fx: Vec<(f32, f32, String, f32)> }

impl State {
    pub fn tp_v(&self) -> f64 { 0.2 + 0.01 * self.lv as f64 }
    pub fn tp(&self, k: &str) -> f64 { if self.db.as_ref().map_or(false, |d| d.tp == k) { self.tp_v() } else { 0.0 } }
    pub fn ao_x(&self) -> f64 { (15.0 * 1.3f64.powi(self.ao as i32)).round() }
    pub fn cap_q(&self) -> f64 { 100.0 + self.ao as f64 * 60.0 + self.lv as f64 * 5.0 }
    /// hệ số Đế Bá cho kinh nghiệm cá và linh thạch
    pub fn db_exp(&self) -> f64 { (1.0 + self.tp("dao")) * (1.0 + 0.03 * self.ao as f64) }
    pub fn db_gain(&self) -> f64 { 1.0 + 0.03 * self.ao as f64 }
    pub fn qd_fix(&mut self) { while self.qd.len() < 4 { self.qd.push(Qd::default()); } while self.wd.len() < 10 { self.wd.push(Wd::default()); } }
    pub fn gen(&self, i: usize) -> Option<&Fish> { let g = &self.qd[i].g; if g.is_empty() { None } else { self.fish.iter().find(|f| f.id == *g) } }
    pub fn roles(&self) -> Vec<String> { (0..4).filter_map(|i| self.gen(i)).filter(|f| !f.hh.is_empty()).map(|f| f.hh.clone()).collect() }
    pub fn has_r(&self, k: &str) -> bool { self.roles().iter().any(|x| x == k) }
    pub fn tr_x(&self, i: usize) -> f64 { (2000.0 * 1.35f64.powi(self.qd[i].l as i32) / 100.0).round() * 100.0 }
    pub fn wp_n(&self, i: usize) -> f64 { 8.0 + self.qd[i].e as f64 * 4.0 }
    pub fn pw_q(&self, i: usize) -> f64 {
        let q = &self.qd[i];
        let gf = self.gen(i).map_or(0.0, |f| (f.cp() / f.gv_x()).sqrt() / 40.0 * if f.hh.is_empty() { 0.4 } else { 1.0 });
        q.n * if i == 2 { 13.0 } else { 10.0 } * (1.0 + 0.12 * q.l as f64) * (1.0 + 0.1 * q.e as f64) * (1.0 + gf)
    }
    pub fn army_n(&self) -> f64 { self.qd.iter().map(|q| q.n).sum() }
    pub fn army_p(&self) -> f64 { ((0..self.qd.len()).map(|i| self.pw_q(i)).sum::<f64>() * (1.0 + self.tp("sat")) * (1.0 + 0.12 * self.roles().iter().filter(|x| *x == "tuong").count() as f64)).round() }
    pub fn recruit(&mut self, i: usize, n: f64) -> f64 { let n = n.min(self.cap_q() - self.qd[i].n).min((self.xu / 30.0).floor()).max(0.0); self.xu -= n * 30.0; self.qd[i].n += n; n }
    pub fn w_open(&self, i: usize) -> bool { i == 0 || self.wd[i - 1].s >= 5 }
    pub fn w_p(&self, i: usize, s: u32) -> f64 { (900.0 * 2.4f64.powi(i as i32) * (1.0 + 0.3 * s as f64) * if i > 0 && self.wd[i - 1].c == "loan" { 0.75 } else { 1.0 }).round() }
    pub fn w_bn(&self, i: usize, s: u32) -> f64 { let an = self.army_n(); ((3.0 + i as f64 * 4.0 + s as f64 * 2.0) * (1.0 + self.tp("thon")) * (1.0 + if an > 0.0 { 0.25 * self.qd[1].n / an } else { 0.0 })).round() }
    pub fn w_xu(&self, i: usize, s: u32) -> f64 { (1500.0 * 1.8f64.powi(i as i32) * (1.0 + 0.2 * s as f64)).round() }
    pub fn cong(&self) -> (f64, f64, bool) {
        let h = ((now_ms() - if self.cong > 0.0 { self.cong } else { now_ms() }) / 3.6e6).min(12.0);
        let (mut x, mut b) = (0.0, 0.0);
        for (i, w) in self.wd.iter().enumerate() { if w.c == "ve" { x += 1500.0 * 1.6f64.powi(i as i32); b += 1.0 + i as f64; } }
        ((x * h).floor(), (b * h).floor(), x > 0.0)
    }
    pub fn take_cong(&mut self) { let (x, b, _) = self.cong(); self.xu += x; self.bn += b; self.cong = now_ms(); }
    pub fn war_start(&mut self, i: usize) -> Option<War> {
        let sw = self.wd[i].s >= 5; let s = if sw { 3 } else { self.wd[i].s }; let p = self.army_p();
        if p <= 0.0 || !sw && s >= crate::chuvd::TRAI { return None; }
        let em = self.w_p(i, s); let e = em * if self.has_r("sat") { 0.92 } else { 1.0 };
        if sw { self.wd[i].cd = now_ms() + 10.0 * 60000.0; }
        let mut w = War { i, s, sw, o: p, om: p, e, em, rd: 0, t: 0.0, inn: 0, hint: "", log: String::new(), end: 0, fx: vec![] };
        self.war_intent(&mut w); Some(w)
    }
    pub fn war_intent(&self, w: &mut War) {
        w.inn = macroquad::rand::gen_range(0, 3);
        let h = if r() < if self.has_r("su") { 0.95 } else { 0.7 } { w.inn } else { macroquad::rand::gen_range(0, 3) };
        w.hint = TAH[h];
    }
    /// chọn chiến thuật k; trả về true nếu trận kết thúc
    pub fn war_tac(&mut self, w: &mut War, k: usize) {
        if w.t > 0.0 || w.end > 0 { return; }
        let rr: i32 = if k == w.inn { 0 } else if (k + 1) % 3 == w.inn { 1 } else { -1 };
        let a = if rr > 0 { 0.55 } else if rr < 0 { 0.17 } else { 0.34 }; let b = if rr > 0 { 0.14 } else if rr < 0 { 0.42 } else { 0.3 };
        let ed = w.o * a * (0.85 + r() * 0.3); let od = w.e * b * (0.85 + r() * 0.3) * if self.has_r("ve") { 0.88 } else { 1.0 };
        w.e = (w.e - ed).max(0.0); w.o = (w.o - od).max(0.0); w.t = 1.7; w.rd += 1;
        w.log = format!("Địch {}. {}", TA[w.inn].to_lowercase(), if rr > 0 { "Ta khắc chế hoàn toàn!" } else if rr < 0 { "Ta bị khắc chế, tổn thất nặng." } else { "Hai bên ngang sức." });
        w.fx.push((480.0, 120.0, format!("-{}", fmt_num(ed.round())), 1.6)); w.fx.push((200.0, 120.0, format!("-{}", fmt_num(od.round())), 1.6));
    }
    /// sau mỗi đợt: 0 tiếp tục, 1 thắng, 2 thua
    pub fn war_check(&self, w: &War) -> u8 { if w.e < w.em * 0.03 { 1 } else if w.o < w.om * 0.05 { 2 } else { 0 } }
    pub fn war_end(&mut self, w: &mut War, ok: bool, ret: bool) -> String {
        w.end = if ok { 1 } else { 2 };
        let an = self.army_n();
        let lose = (1.0 - w.o / w.om) * 0.45 * if self.has_r("tran") { 0.65 } else { 1.0 } * (1.0 - 0.3 * if an > 0.0 { (self.qd[0].n + self.qd[3].n) / an } else { 0.0 });
        let mut dead = 0.0;
        for q in self.qd.iter_mut() { let d = q.n.min((q.n * lose).round()); q.n -= d; dead += d; }
        let m = if w.sw { 0.4 } else { 1.0 };
        let mut t = if ok {
            let b = (self.w_bn(w.i, w.s) * m).round().max(1.0); let x = (self.w_xu(w.i, w.s) * m * (1.0 + self.tp("thon"))).round(); let ng = if w.sw { 0.0 } else { 1.0 + w.i as f64 };
            self.bn += b; self.xu += x; self.ngoc += ng; self.st_add("wd", 1.0);
            if !w.sw { self.wd[w.i].s = (self.wd[w.i].s + 1).min(crate::chuvd::TRAI); }
            for gi in 0..4 { let g = self.qd[gi].g.clone(); if let Some(fi) = self.find(&g) { let f = &mut self.fish[fi]; let v = f.need() * 0.05; State::add_exp(f, v); f.tm += 2.0; } }
            format!("{} Thu {} hạ thạch{} và {} bản nguyên.", if w.sw { "Dẹp yên thủy quái!".to_string() } else if self.wd[w.i].s >= crate::chuvd::TRAI { format!("Phá sạch bốn thủy trại, {} yếu hẳn đi!", crate::muoico::VD[w.i].chu) } else { format!("Phá xong thủy trại thứ {}!", self.wd[w.i].s) }, fmt_num(x), if ng > 0.0 { format!(", {} ngọc", ng) } else { String::new() }, b)
        } else if ret { "Đã rút quân an toàn.".into() } else { "Đại quân tan vỡ. Hãy chiêu thêm quân, luyện binh hoặc đổi chủ tướng.".into() };
        if dead > 0.0 { t += &format!(" Thương vong {} quân.", fmt_num(dead)); }
        t
    }
    pub fn decide(&mut self, i: usize, c: &str) -> bool {
        if self.wd[i].s < 5 || !self.wd[i].c.is_empty() { return false; }
        if c == "phuc" && !self.room() { return false; }
        if self.cong().2 { self.take_cong(); }
        self.cong = now_ms(); self.wd[i].c = c.into();
        if c == "thon" { self.bn += self.w_bn(i, 5) * 8.0; }
        if c == "phuc" {
            let l: Vec<&str> = sp_keys().into_iter().filter(|k| vs(&sp(k)["src"]) == "sk").collect();
            let k = if l.is_empty() { self.rnd_k() } else { any(&l).to_string() };
            self.egg1(&k, 4, "thủy thần"); self.qd[0].n += 100.0;
        }
        true
    }
    pub fn hb_up(&mut self, fi: usize) -> bool {
        let h = self.fish[fi].hb as usize;
        if h >= 6 || self.bn < HBX[h] { return false; }
        self.bn -= HBX[h]; self.fish[fi].hb += 1; true
    }
    pub fn td_turn(&mut self) -> u32 { let d = crate::extras::today(); if self.tdr.d != d { self.tdr = Tdr { d, n: 0 }; } 12u32.saturating_sub(self.tdr.n) }
    pub fn td_give(&mut self, k: [f64; 4]) -> String {
        if self.td_turn() == 0 { return String::new(); }
        let mut out = vec![];
        let x = k[0].clamp(-(self.xu.min(3000.0 + self.lv as f64 * 300.0)), 4000.0 + self.lv as f64 * 1500.0);
        let g = k[1].clamp(-(self.ngoc.min(3.0)), 6.0); let b = k[2].clamp(0.0, 3.0 + (self.ao / 2) as f64); let q = k[3].clamp(-20.0, 40.0);
        if x != 0.0 { self.xu += x; out.push(format!("{}{} hạ thạch", if x > 0.0 { "+" } else { "" }, fmt_num(x))); }
        if g != 0.0 { self.ngoc += g; out.push(format!("{}{} ngọc", if g > 0.0 { "+" } else { "" }, g)); }
        if b != 0.0 { self.bn += b; out.push(format!("+{} bản nguyên", b)); }
        if q != 0.0 {
            let li = if q < 0.0 { (0..4).max_by(|a, b| self.qd[*a].n.partial_cmp(&self.qd[*b].n).unwrap()).unwrap() } else { 0 };
            let cap = self.cap_q(); let l = &mut self.qd[li];
            let d = (l.n + q).clamp(0.0, l.n.max(cap)) - l.n;
            if d != 0.0 { l.n += d; out.push(format!("{}{} quân", if d > 0.0 { "+" } else { "" }, d)); }
        }
        if !out.is_empty() { self.tdr.n += 1; }
        out.join(", ")
    }
    pub fn td_new(&mut self) { if self.tde.as_ref().map_or(true, |e| !e.r.is_empty() && e.t <= now_ms()) { self.tde = Some(Tde { i: macroquad::rand::gen_range(0, TDE.len()), r: String::new(), t: 0.0 }); } }
    pub fn td_pick(&mut self, c: usize) {
        let Some(e) = self.tde.clone() else { return }; if !e.r.is_empty() { return; }
        let ch = &TDE[e.i].c[c]; let ok = r() < ch.p; let g = if ok { self.td_give(ch.k) } else { String::new() };
        self.tde = Some(Tde { i: e.i, r: format!("{}{}", if ok { ch.ok } else { ch.no }, if g.is_empty() { String::new() } else { format!(" ({})", g) }), t: now_ms() + 15.0 * 60000.0 });
        self.st_add("td", 1.0);
    }
}
