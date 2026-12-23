// Các hồ (Nội môn, Ngoại môn, Ấu đồ trì, Ôn dưỡng trì), hóa hình, tên cá, tân thủ
use crate::fish::*;
use crate::game::*;

pub const TK: [(&str, &str); 4] = [("chinh", "Nội môn"), ("lon", "Ngoại môn"), ("con", "Ấu đồ trì"), ("ap", "Ôn dưỡng trì")];
pub fn tk_name(k: &str) -> &'static str { TK.iter().find(|t| t.0 == k).map_or("Nội môn", |t| t.1) }
/// giá, sức chứa, mô tả
pub const TS: [(&str, f64, u32, &str); 3] = [
    ("con", 600.0, 10, "10 cá con, lớn nhanh hơn 50%. Lớn xong tự sang bể khác"),
    ("ap", 900.0, 6, "6 linh noãn, nở nhanh hơn 40%, không chiếm chỗ trong bể"),
    ("lon", 3000.0, 20, "Nuôi thêm 20 con cá"),
];
pub const NAMES: [&str; 40] = ["Bống", "Tép", "Mắm", "Bông", "Cam", "Mít", "Sữa", "Đậu", "Na", "Gạo", "Bưởi", "Kẹo", "Thanh Vân", "Bích Thủy", "Huyền Băng", "Lạc Hà", "Tử Vi", "Kim Lân", "Ngọc Hồ", "Phong Lôi", "Vân Long", "Hàn Nguyệt", "Thiên Ca", "Linh Lung", "Tiểu Hắc", "Tiểu Bạch", "Đại Hoàng", "Mặc Uyên", "Xích Diễm", "Lam Ảnh", "Băng Tâm", "Tuyết Liên", "Kiếm Tâm", "Hỏa Vũ", "Thủy Kính", "Lưu Ly", "Hồng Liên", "Thanh Phong", "Minh Châu", "Cẩm Tú"];
pub const HH_COST: (f64, f64) = (5000.0, 20.0);

/// các bước tân thủ: tiêu đề, nội dung
pub const TUT: [(&str, &str); 7] = [
    ("Chào mừng Tông chủ!", "Linh trì này là tông môn của bạn, mỗi con cá là một đệ tử. Đệ tử ăn, lớn, tu luyện, độ kiếp, cuối cùng phi thăng thành tiên. Mình chỉ bạn vài bước đầu nhé."),
    ("Cho cá ăn", "Bấm nút Cho ăn để cả hồ ăn no một lượt, hoặc chạm vào mặt nước để thả từng viên. Ô bên trái để đổi loại mồi. Cá ăn sẽ lớn và lên cấp."),
    ("Mục tiêu", "Dòng nhiệm vụ trên cùng luôn cho biết việc nên làm tiếp và phần thưởng."),
    ("Đệ tử", "Xem chỉ số, cảnh giới, pháp bảo, huyết mạch của từng con. Chạm thẳng vào một con cá trong bể cũng được."),
    ("Kết đạo lữ", "Ghép 2 con cá từ cấp 10 để ra linh noãn. Linh noãn nở ra có thể gặp dị biến cực hiếm."),
    ("Hoạt động", "Nhiệm vụ ngày, đào khoáng, lịch luyện, vượt ải, Đế Bá và nhiều thứ khác đều ở đây. Thỉnh thoảng có quả cầu linh khí nổi lên trong bể, chạm vào để nhận quà."),
    ("Bắt đầu tu luyện", "Mục tiêu đầu tiên: nuôi một con cá lên cấp 10 để bước vào cảnh giới Khấu Cung. Nhận quà tân thủ: 300 hạ thạch và 20 ngọc. Chúc đạo hữu sớm vấn đỉnh Đế Bá!"),
];

impl State {
    pub fn own(&self, t: &str) -> bool { t == "chinh" || self.tanks.get(t).copied().unwrap_or(0) > 0 }
    pub fn cap_t(&self, t: &str) -> usize { if t == "chinh" { self.cap } else { self.tanks.get(t).copied().unwrap_or(0) as usize } }
    pub fn home(f: &Fish) -> &str { if f.tk == "xa" && !f.home.is_empty() && f.home != "xa" { f.home.as_str() } else if f.tk.is_empty() || f.tk == "map" || f.tk == "ap" || f.tk == "xa" { "chinh" } else { f.tk.as_str() } }
    pub fn cnt(&self, t: &str) -> usize { if t == "ap" { self.eggs.len() } else { self.fish.iter().filter(|f| f.tk != "map" && State::home(f) == t).count() + self.fish.iter().filter(|f| f.tk == "map" && t == "chinh").count() } }
    pub fn egg_t(&self) -> &'static str { if self.own("ap") { "ap" } else { "chinh" } }
    pub fn place_ok(&self, t: &str) -> bool { self.free(t) }
    fn free(&self, t: &str) -> bool { t != "ap" && self.own(t) && self.cnt(t) + if t == "chinh" && !self.own("ap") { self.eggs.len() } else { 0 } < self.cap_t(t) }
    pub fn place(&self) -> Option<&'static str> { ["con", "chinh", "lon"].into_iter().find(|t| self.free(t)) }
    pub fn total_cap(&self) -> usize { self.cap + self.cap_t("lon") + self.cap_t("con") }
    /// sắp lại cá: con đã lớn rời Ấu đồ trì, hồ quá tải thì chuyển bớt
    pub fn settle(&mut self) -> Vec<String> {
        let mut out = vec![];
        for i in 0..self.fish.len() {
            if crate::more::away(&self.fish[i]) { continue; }
            let h = State::home(&self.fish[i]).to_string();
            if self.fish[i].tk != h { self.fish[i].tk = h.clone(); }
            let grown = h == "con" && self.fish[i].stage() > 1;
            let over = self.cnt(&h) > self.cap_t(&h) || !self.own(&h);
            if grown || over {
                if let Some(t) = ["chinh", "lon"].into_iter().find(|t| *t != h && self.free(t)) {
                    self.fish[i].tk = t.into(); self.fish[i].x = 0.2 + r() as f32 * 0.6;
                    if grown { out.push(format!("{} đã lớn, chuyển sang {}", self.fish[i].n, tk_name(t))); }
                }
            }
        }
        out
    }
    /// chỗ cho cá mới: đặt vào hồ còn trống
    pub fn put_new(&mut self, i: usize) { if let Some(t) = self.place() { self.fish[i].tk = t.into(); } }
    pub fn buy_tank(&mut self, k: &str) -> bool {
        let Some(q) = TS.iter().find(|q| q.0 == k) else { return false };
        if self.own(k) || self.xu < q.1 { return false; }
        self.xu -= q.1; self.tanks.insert(k.into(), q.2); true
    }
    pub fn grow_lon(&mut self) -> bool { let c = self.cap_t("lon"); if c == 0 || c >= 50 || self.xu < 2500.0 { return false; } self.xu -= 2500.0; self.tanks.insert("lon".into(), c as u32 + 10); true }
    /// tỉ lệ vượt hóa hình kiếp
    pub fn hh_p(&self, i: usize) -> f64 { let f = &self.fish[i]; (60.0 + 4.0 * f.hb as f64 + 2.0 * f.bl() as f64 + f.cg as f64 * 0.5).min(92.0) }
    pub fn hh_try(&mut self, i: usize, k: &str) -> Option<String> {
        let f = &self.fish[i];
        if !f.hh.is_empty() || f.cg < 5 || !f.ill.is_empty() || self.xu < HH_COST.0 || self.ngoc < HH_COST.1 { return None; }
        self.xu -= HH_COST.0; self.ngoc -= HH_COST.1;
        let ok = r() * 100.0 < self.hh_p(i);
        let f = &mut self.fish[i];
        Some(if ok { f.hh = k.into(); f.ng = 0; f.ex = 6.0; self.st_add("hh", 1.0); format!("{} hóa hình thành công, trở thành {} dưới trướng của bạn!", self.fish[i].n, crate::deba::hh_name(k)) }
        else { f.joy = (f.joy - 15.0).max(0.0); self.ngoc += 20.0; format!("{} chưa chịu nổi hóa hình kiếp, hoàn lại 20 ngọc, thử lại nhé.", f.n) })
    }
}
pub fn new_name(old: &str) -> String { loop { let n = any(&NAMES); if n != old { return n.to_string(); } } }
