// Các loại thiên kiếp. Cá sắp gặp kiếp gì đã định sẵn theo mã cá và cảnh giới (hàm `loai`), nên xem trước được ở tab Tu luyện mà chuẩn bị.
// Mỗi loại thử một thứ khác nhau (chỉ số, độ no, niềm vui, pháp bảo, tình duyên...), có cách đỡ riêng (Tro) và để lại một ấn trên người cá đã vượt. Cảnh vẽ ở kiep.rs.
use super::*;

/// điều kiếp này thử: chỉ số thứ mấy, độ no, niềm vui, giáp vảy, nghiệp, tình duyên, cân bằng, ngũ hành, hay tất cả
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Thu { Cs(usize), No, Vui, Giap, Nghiep, Tinh, Can, Linh, Het }
/// việc người chơi làm trong một đợt: canh vòng sáng, chạm vật bay tới, chọn bên gió, chạm liên tục, giữ tay, tìm cá thật, chạm sen đỏ, trả lời, canh kim, giữ cân, chọn hành khắc
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tro { Vong, Cham, Huong, Dap, Giu, Tim, Loc, Hoi, Kim, Can, Khac }
/// tên khóa, tên, hành, điều thử, các đợt, tranh biểu tượng, màu, lời kể, cách chuẩn bị, ấn (tên, chỉ số trận 0 máu 1 công 2 linh lực 3 tốc độ 9 tất cả, phần trăm)
pub struct Lk { pub k: &'static str, pub n: &'static str, pub el: &'static str, pub th: Thu, pub tro: &'static [Tro], pub bt: &'static str, pub c: u32, pub y: &'static str, pub cb: &'static str, pub an: (&'static str, usize, f64) }
use Tro::*;
pub const LK: [Lk; 15] = [
    Lk { k: "loi", n: "Thiên Lôi Kiếp", el: "kim", th: Thu::Cs(1), tro: &[Vong, Vong, Vong], bt: "loilong", c: 0x8f9cff, y: "Sét trời đánh thẳng xuống, đạo sau nặng hơn đạo trước.", cb: "Thể lực cao thì đỡ được lâu.", an: ("Lôi ấn", 1, 1.0) },
    Lk { k: "hoa", n: "Âm Hỏa Kiếp", el: "hoa", th: Thu::Cs(3), tro: &[Cham, Cham, Cham], bt: "matroi", c: 0xff8a3a, y: "Lửa không đốt từ ngoài vào mà cháy lên từ dưới bụng, thiêu tới tận nội đan.", cb: "Linh lực cao thì giữ được nội đan không cháy.", an: ("Hỏa ấn", 2, 1.0) },
    Lk { k: "phong", n: "Cương Phong Kiếp", el: "moc", th: Thu::Cs(2), tro: &[Huong, Huong, Huong, Huong], bt: "k_gio", c: 0x7fe8d0, y: "Gió trời thổi xuyên từ đỉnh đầu, thịt xương dễ tan như cát.", cb: "Tốc độ cao thì lách được gió.", an: ("Phong ấn", 3, 1.0) },
    Lk { k: "bang", n: "Huyền Băng Kiếp", el: "thuy", th: Thu::No, tro: &[Dap, Dap], bt: "bang", c: 0x9fe4ff, y: "Nước quanh mình đông lại từng lớp, cái lạnh ngấm vào tận tim.", cb: "Cho ăn thật no trước khi độ kiếp để giữ ấm.", an: ("Băng ấn", 0, 1.0) },
    Lk { k: "nhac", n: "Ngũ Nhạc Kiếp", el: "tho", th: Thu::Cs(0), tro: &[Giu, Giu, Giu], bt: "nui", c: 0xe0b46a, y: "Từng ngọn núi lần lượt đè xuống lưng.", cb: "Sức mạnh cao thì gánh nổi núi.", an: ("Sơn ấn", 0, 1.0) },
    Lk { k: "kiem", n: "Vạn Kiếm Kiếp", el: "kim", th: Thu::Giap, tro: &[Cham, Cham, Cham], bt: "kiemtran", c: 0xffe08a, y: "Trời mở kiếm trận, vạn thanh kiếm cùng lao xuống.", cb: "Đeo Giáp vảy, phẩm càng cao càng đỡ được nhiều.", an: ("Kiếm ấn", 1, 1.0) },
    Lk { k: "ma", n: "Tâm Ma Kiếp", el: "", th: Thu::Vui, tro: &[Tim, Tim, Tim], bt: "k_ma", c: 0xb06aff, y: "Một bản thể khác bước ra từ trong lòng, biết hết mọi nỗi sợ.", cb: "Giữ cho cá vui vẻ thì tâm ma khó lọt vào.", an: ("Tâm ấn", 2, 1.0) },
    Lk { k: "ngu", n: "Ngũ Hành Lôi Kiếp", el: "", th: Thu::Linh, tro: &[Khac, Khac, Khac, Khac], bt: "trongloi", c: 0xd0a8ff, y: "Mỗi đạo sét mang một hành, đỡ sai hành thì coi như không đỡ.", cb: "Cá có hai linh căn dễ qua hơn. Tông môn nuôi đủ năm hành cũng được trợ lực.", an: ("Ngũ hành ấn", 3, 1.0) },
    Lk { k: "lien", n: "Hồng Liên Nghiệp Hỏa", el: "hoa", th: Thu::Nghiep, tro: &[Loc, Loc], bt: "hoalien", c: 0xff4a4a, y: "Sen đỏ nở theo từng mạng đã lấy, lửa nghiệp tới đòi nợ cũ.", cb: "Giúp các tông ở Thỉnh cầu để tích công đức. Cá hiền gặp kiếp này nhẹ hơn cá hung.", an: ("Liên ấn", 1, 1.0) },
    Lk { k: "tinh", n: "Hồng Trần Kiếp", el: "", th: Thu::Tinh, tro: &[Hoi, Hoi], bt: "k_nhan", c: 0xff9ac0, y: "Không sấm không lửa, chỉ có một bến nước quen và tiếng ai gọi ở lại.", cb: "Cá đã có con cháu trong tông thì lòng vững hơn.", an: ("Tình ấn", 0, 1.0) },
    Lk { k: "nien", n: "Tuế Nguyệt Kiếp", el: "", th: Thu::Cs(5), tro: &[Kim, Kim, Kim], bt: "dongho", c: 0xe8d9a0, y: "Một hơi thở dài bằng trăm năm, vảy bạc dần theo từng nhịp đồng hồ.", cb: "Ngộ tính cao thì nhìn thấu được thời gian.", an: ("Thời ấn", 3, 1.0) },
    Lk { k: "duong", n: "Âm Dương Kiếp", el: "", th: Thu::Can, tro: &[Can], bt: "thaicuc", c: 0xc8d4e8, y: "Hai luồng khí đen trắng giằng co trong người, lệch bên nào cũng vỡ.", cb: "Nuôi Sức mạnh và Linh lực cho cân nhau.", an: ("Âm dương ấn", 2, 1.0) },
    Lk { k: "nhan", n: "Nhân Hình Lôi Kiếp", el: "kim", th: Thu::Het, tro: &[Vong, Vong, Khac, Khac, Dap], bt: "k_de1", c: 0xffc84a, y: "Sét tụ thành ba vị Đại Đế thời cổ, từng người một bước tới.", cb: "Kiếp giữ cổng Thập Tam Châu. Đừng để chỉ số nào quá thấp, và nên bày trận trước.", an: ("Đế ấn", 9, 2.0) },
    Lk { k: "tai", n: "Tam Tai Đại Kiếp", el: "", th: Thu::Het, tro: &[Vong, Vong, Cham, Cham, Huong, Huong], bt: "k_xoay", c: 0xff6a5a, y: "Lôi tai, hỏa tai, phong tai đến liền nhau, không cho nghỉ.", cb: "Kiếp giữ cổng Tam Tiên Giới. Đừng để chỉ số nào quá thấp, và nên bày trận trước.", an: ("Tam tai ấn", 9, 2.0) },
    Lk { k: "hon", n: "Cửu Cửu Hỗn Độn Kiếp", el: "", th: Thu::Het, tro: &[Vong, Cham, Khac, Giu, Huong, Dap, Vong], bt: "k_hon", c: 0xe08aff, y: "Tám mươi mốt đạo kiếp dồn làm một, trời đất trở lại lúc chưa chia.", cb: "Kiếp cuối trước Vô Thượng. Đừng để chỉ số nào quá thấp, và nên bày trận trước.", an: ("Hỗn độn ấn", 9, 2.0) },
];
/// số loại thường gặp; ba loại sau chỉ canh ba cổng phi thăng
pub const THUONG_: usize = 12;
pub const AN_DU: (&str, f64) = ("Vạn Kiếp Bất Diệt", 6.0);
/// góp sức trong cảnh cộng nhiều nhất bấy nhiêu phần trăm
pub const GOP: f64 = 10.0;
/// câu nhắc theo cảnh đang diễn (số thứ tự trong LK)
pub fn cach_ve(t: Tro, ve: usize) -> &'static str { match (t, ve) { (Cham, 5) => "Chạm gạt từng thanh kiếm", (Cham, _) => "Chạm dập từng đốm lửa", (Dap, 12) => "Chạm liên tục để đẩy lùi Đại Đế", _ => cach(t) } }
/// câu nhắc cách đỡ
pub fn cach(t: Tro) -> &'static str { match t { Vong => "Chạm khi vòng sáng khớp kết giới", Cham => "Chạm chặn từng cái trước khi nó tới cá", Huong => "Chạm bên gió thổi tới", Dap => "Chạm liên tục để phá băng", Giu => "Giữ tay để đỡ núi", Tim => "Nhìn kỹ rồi chạm con cá thật", Loc => "Chạm sen đỏ, chừa sen xanh", Hoi => "Chọn câu trả lời giữ được lòng mình", Kim => "Chạm khi kim vào vạch sáng", Can => "Chạm bên nhẹ hơn để giữ cân", Khac => "Chọn hành khắc được đạo kiếp" } }

fn bam(s: &str, a: u32, b: u32) -> u64 { let mut h = 0xcbf29ce484222325u64; for c in s.bytes() { h = (h ^ c as u64).wrapping_mul(0x100000001b3); } h ^= ((a as u64) << 32) | b as u64; h = h.wrapping_add(0x9E3779B97F4A7C15); h = (h ^ (h >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); h = (h ^ (h >> 27)).wrapping_mul(0x94D049BB133111EB); h ^ (h >> 31) }
/// hành x khắc hành y
pub fn khac_ko(x: &str, y: &str) -> bool { !x.is_empty() && !y.is_empty() && vs(&t("LK")[x]) == y }
/// kiếp để lên khỏi cảnh giới cg. bo: đã bói lại mấy lần. Không bao giờ gặp một loại hai lần liền
pub fn loai_o(id: &str, cg: u32, bo: u32, le: &str, pn: &str) -> usize {
    match cg { 18 => return 12, 33 => return 13, 42 => return 14, 0 | 1 if bo == 0 => return 0, _ => {} }
    let truoc = if bo > 0 { loai_o(id, cg, bo - 1, le, pn) } else { loai_o(id, cg - 1, 0, le, pn) }; let n = if cg < 4 { 5 } else if cg < 9 { 8 } else { THUONG_ };
    // trời hay chọn chỗ yếu: hành khắc linh căn dễ gặp hơn, tính nào cũng có kiếp của nó
    let w: Vec<f64> = (0..n).map(|j| if j == truoc { 0.0 } else { let l = &LK[j]; (if khac_ko(l.el, le) { 1.5 } else if !l.el.is_empty() && l.el == le { 0.75 } else { 1.0 }) * match (l.k, pn) { ("lien", "hung") | ("tinh", "tinh") | ("ma", "nhat") | ("bang", "tham") | ("nien", "minh") | ("phong", "hieu") | ("nhac", "luoi") | ("duong", "hien") => 1.7, _ => 1.0 } }).collect();
    let mut x = (bam(id, cg, bo) % 1_000_003) as f64 / 1_000_003.0 * w.iter().sum::<f64>(); for (j, v) in w.iter().enumerate() { if *v > 0.0 { if x < *v { return j; } x -= v; } } w.iter().rposition(|v| *v > 0.0).unwrap_or(0)
}
pub fn loai(f: &Fish) -> usize { loai_o(&f.id, f.cg, f.kb as u32, &f.le, &f.pn) }
/// ấn của các kiếp đã qua, tính lại cho cá lên cảnh giới từ trước khi có ấn
pub fn an_cu(f: &Fish) -> u32 { (1..f.cg).fold(0, |a, c| a | 1 << loai_o(&f.id, c, 0, &f.le, &f.pn)) }
pub fn an_du(ka: u32) -> bool { ka & 0xfff == 0xfff }
/// hệ số máu, công, linh lực, tốc độ nhờ kiếp ấn
pub fn an_x(ka: u32) -> [f64; 4] { let mut r = [if an_du(ka) { AN_DU.1 } else { 0.0 }; 4]; for (j, l) in LK.iter().enumerate() { if ka >> j & 1 == 1 { for (s, v) in r.iter_mut().enumerate() { if l.an.1 == s || l.an.1 == 9 { *v += l.an.2; } } } } r.map(|v| 1.0 + v / 100.0) }
pub const CST: [&str; 4] = ["máu", "công", "linh lực", "tốc độ"];
pub fn an_ta(j: usize) -> String { let a = &LK[j].an; format!("{} +{}%", if a.1 == 9 { "mọi chỉ số" } else { CST[a.1] }, a.2) }

// ---------------- vật hộ kiếp ----------------
#[cfg(test)]
thread_local! { /// mô phỏng: bỏ điều kiện vật hộ kiếp để so nhịp
    pub static VK_TAT: std::cell::Cell<bool> = Default::default(); /// mô phỏng: mỗi lần độ kiếp ghi cảnh giới, có trong đội không, số nguyên liệu đang có
    pub static VK_GHI: std::cell::RefCell<Vec<(u32, bool, [i64; 4])>> = Default::default(); }
/// vật hộ kiếp của từng loại (cùng thứ tự với LK): tên, nguyên liệu gốc, dùng thế nào. Không có vật này thì thiên kiếp không giáng, cá đứng lại ở cấp đó
pub const VK: [(&str, &[(&str, f64)], &str); 15] = [
    ("Dẫn Lôi Trụ", &[("khoang", 0.75), ("yd", 0.35)], "cọc đồng cắm giữa bể cho sét đánh vào trước"), ("Hàn Thủy Châu", &[("thao", 0.7), ("yd", 0.4)], "ngậm trong miệng để nội đan không cháy"), ("Định Phong Châu", &[("khoang", 0.5), ("yd", 0.6)], "đeo trước ngực, gió tới đó thì lặng"), ("Noãn Dương Thảo", &[("thao", 1.1)], "bó cỏ ấm lót quanh mình"), ("Thác Sơn Giáp", &[("khoang", 1.2)], "tấm lưng thứ hai để đỡ núi"),
    ("Hóa Kiếm Phù", &[("khoang", 0.6), ("yd", 0.5)], "kiếm bay tới gần thì hóa thành nước"), ("Thanh Tâm Hương", &[("thao", 0.7), ("hon", 0.4)], "nén hương giữ lòng không loạn"), ("Ngũ Hành Kỳ", &[("thao", 0.4), ("khoang", 0.4), ("yd", 0.3)], "năm lá cờ nhỏ, mỗi lá đỡ một hành"), ("Công Đức Đăng", &[("thao", 0.6), ("hon", 0.5)], "ngọn đèn thắp thay cho những mạng đã lấy"), ("Đồng Tâm Kết", &[("thao", 0.8), ("khoang", 0.3)], "sợi chỉ đỏ buộc vào người ở lại"),
    ("Định Thời Sa", &[("khoang", 0.7), ("thao", 0.4)], "nắm cát không chịu chảy"), ("Lưỡng Nghi Bội", &[("yd", 0.6), ("khoang", 0.5)], "hai nửa ngọc giữ cho âm dương khỏi lệch"),
    ("Tam Đế Lệnh", &[("hon", 0.9), ("khoang", 0.8), ("yd", 0.5)], "lệnh bài xin ba vị Đại Đế nương tay"), ("Tam Tai Bảo Tháp", &[("hon", 0.9), ("thao", 0.6), ("yd", 0.6)], "tòa tháp ba tầng, mỗi tầng chặn một tai"), ("Hỗn Độn Thạch", &[("hon", 1.0), ("khoang", 0.8), ("yd", 0.6)], "viên đá có từ trước khi trời đất tách đôi"),
];
/// tranh của từng vật
pub const VK_BT: [&str; 15] = ["vk0", "vk1", "vk2", "vk3", "vk4", "vk5", "vk6", "vk7", "vk8", "vk9", "vk10", "vk11", "vk12", "vk13", "vk14"];
/// cỡ của vật hộ kiếp: mỗi phẩm bắt đầu nhẹ rồi nặng dần tới cuối phẩm, ba cổng phi thăng nặng gấp đôi
pub fn vk_co(c: u32) -> f64 { let t = crate::economy::t_of_c(c); let k = c as f64 - (TL5[t] / 10) as f64; (14.0 + 6.0 * k + 0.6 * k * k) * if t == 1 { 0.6 } else { 1.0 } * if matches!(c, 18 | 33 | 42) { 2.0 } else { 1.0 } }
/// một phần nguyên liệu ứng với bao nhiêu món: khoáng đào được nhiều nên cần nhiều, yêu hồn hiếm nên cần ít
pub fn vk_so(c: u32, k: &str, phan: f64) -> i64 { (vk_co(c) * phan * match k { "khoang" => 8.0, "yd" => 0.8, "hon" => 0.3, _ => 1.0 }).round().max(1.0) as i64 }
pub fn vk_ten(j: usize, t: usize) -> String { format!("{} {}", VK[j].0, rk_name(t)) }
pub fn vk_khoa(j: usize) -> String { format!("vk{}_", j) }
pub fn vk_tim(k: &str) -> Option<usize> { k.strip_prefix("vk")?.trim_end_matches('_').parse().ok().filter(|j| *j < VK.len()) }
impl State {
    /// lần độ kiếp đầu tiên thì khỏi cần vật hộ kiếp
    pub fn vk_mien(f: &Fish) -> bool { #[cfg(test)] if VK_TAT.with(|v| v.get()) { return true; } f.cg <= 1 }
    /// nguyên liệu cho kiếp sắp tới của con i: loại, phẩm, cần bao nhiêu
    pub fn vk_can(&self, i: usize) -> Vec<(&'static str, usize, i64)> { let f = &self.fish[i]; if State::vk_mien(f) || f.cg >= CG_MAX { return vec![]; } let (t, g) = (f.tier(), self.vk_giam(f)); VK[loai(f)].1.iter().map(|(k, n)| (*k, t, ((vk_so(f.cg, k, *n) as f64 * g).round() as i64).max(1))).collect() }
    /// sư huynh hộ pháp: kém con mạnh nhất tông từ bốn cảnh giới trở lên thì bớt nguyên liệu, càng kém xa càng bớt nhiều
    pub fn vk_giam(&self, f: &Fish) -> f64 { (1.0 - 0.07 * (self.max_cg() as f64 - f.cg as f64 - 3.0).max(0.0)).clamp(0.2, 1.0) }
    /// vật luyện sẵn dùng được cho con i: phẩm thấp nhất mà không kém phẩm của cá
    pub fn vk_san(&self, i: usize) -> Option<usize> { let f = &self.fish[i]; let k = vk_khoa(loai(f)); (f.tier()..7).find(|&t| self.has(&k, t) > 0) }
    /// lấy n món loại k từ phẩm t trở lên, phẩm thấp trước: mỗi phẩm lấy mấy món. Không đủ thì None
    pub fn vk_lay(&self, k: &str, t: usize, n: i64) -> Option<Vec<(usize, i64)>> { let mut con = n; let mut l = vec![]; for u in t..7 { let m = self.has(k, u).max(0).min(con); if m > 0 { l.push((u, m)); con -= m; } if con == 0 { return Some(l); } } None }
    /// đang có mấy món loại k dùng được cho phẩm t: phẩm cao hơn bù cho phẩm thấp
    pub fn vk_co_(&self, k: &str, t: usize) -> i64 { (t..7).map(|u| self.has(k, u).max(0)).sum() }
    /// tổng số nguyên liệu mỗi loại, cộng mọi phẩm: thảo, khoáng, yêu đan, yêu hồn
    pub fn nl_tong(&self) -> [i64; 4] { ["thao", "khoang", "yd", "hon"].map(|k| (0..7).map(|t| self.has(k, t).max(0)).sum()) }
    pub fn vk_du(&self, i: usize) -> bool { State::vk_mien(&self.fish[i]) || self.vk_san(i).is_some() || self.vk_can(i).iter().all(|(k, t, n)| self.vk_co_(k, *t) >= *n) }
    fn vk_tru(&mut self, i: usize) -> bool { let mut l = vec![]; for (k, t, n) in self.vk_can(i) { match self.vk_lay(k, t, n) { Some(v) => l.extend(v.into_iter().map(|(u, m)| (k, u, m))), None => return false } } for (k, u, m) in l { self.put(k, u, -m); } true }
    /// dùng một vật hộ kiếp: có sẵn thì lấy, chưa có thì luyện ngay từ nguyên liệu
    pub fn vk_dung(&mut self, i: usize) -> bool { if State::vk_mien(&self.fish[i]) { return true; } if let Some(t) = self.vk_san(i) { let k = vk_khoa(loai(&self.fish[i])); self.put(&k, t, -1); return true; } self.vk_tru(i) }
    /// luyện sẵn vật hộ kiếp cho con i, cất vào túi
    pub fn vk_luyen(&mut self, i: usize) -> bool { if self.vk_can(i).is_empty() || !self.vk_tru(i) { return false; } let f = &self.fish[i]; let (k, t) = (vk_khoa(loai(f)), f.tier()); self.put(&k, t, 1); true }
    /// nguyên liệu đội ra trận còn cần cho kiếp kế tiếp, nên để dành
    pub fn vk_giu(&self, k: &str, t: usize) -> i64 { self.team.iter().filter_map(|id| self.find(id)).filter(|&i| self.vk_san(i).is_none()).flat_map(|i| self.vk_can(i)).filter(|(a, b, _)| *a == k && *b == t).map(|x| x.2).sum() }
    /// con ngoài đội chỉ tự độ kiếp khi dùng xong mà phần để dành cho đội vẫn đủ
    pub fn vk_nhuong(&self, i: usize) -> bool { let f = &self.fish[i]; self.team.contains(&f.id) || State::vk_mien(f) || self.vk_san(i).is_some() || self.vk_can(i).iter().all(|(k, t, n)| self.vk_lay(k, *t, *n).map_or(false, |l| l.iter().all(|(u, m)| self.has(k, *u) - m >= self.vk_giu(k, *u)))) }
    /// nhặt được một vật hộ kiếp luyện sẵn phẩm t
    pub fn vk_roi(&mut self, t: usize) -> String { let j = (r() * THUONG_ as f64) as usize % THUONG_; self.put(&vk_khoa(j), t.min(6), 1); vk_ten(j, t.min(6)) }
    /// câu nói còn thiếu gì, trống là đủ
    pub fn vk_thieu(&self, i: usize) -> String { if self.vk_du(i) { return String::new(); } format!("Thiếu {}", self.vk_can(i).iter().filter(|(k, t, n)| self.vk_co_(k, *t) < *n).map(|(k, t, n)| format!("{} {}", n - self.vk_co_(k, *t), good_name(k, *t))).collect::<Vec<_>>().join(", ")) }
}

/// ngọc để bói lại kiếp
pub const BOI: f64 = 6.0;
impl State {
    /// điều kiếp này thử: câu ghi trong bảng tỉ lệ và điểm cộng trừ
    pub fn kp_thu(&self, f: &Fish, j: usize) -> (String, f64) {
        let tb = (0..6).map(|k| f.sv(k)).sum::<f64>() / 6.0; let so = |v: f64| ((v / tb.max(1.0) - 1.0) * 22.0).clamp(-6.0, 8.0).round();
        match LK[j].th {
            Thu::Cs(k) => (format!("{} {}", SN[k], fmt_num(f.sv(k))), so(f.sv(k))),
            Thu::No => (format!("Độ no {}%", f.hg.round()), if f.hg >= 80.0 { 7.0 } else if f.hg >= 50.0 { 3.0 } else if f.hg >= 25.0 { -2.0 } else { -6.0 }),
            Thu::Vui => (format!("Niềm vui {}%", f.joy.round()), if f.joy >= 80.0 { 7.0 } else if f.joy >= 55.0 { 3.0 } else if f.joy >= 30.0 { -2.0 } else { -6.0 }),
            Thu::Giap => match f.eq.get("1") { Some(e) => { let k = e.r as f64 - f.tier() as f64; (format!("{} {}", EQN[1], vs(&t("TPB")[e.r.min(6)])), (4.0 + 2.0 * k + (e.p as f64 / 3.0).min(3.0)).clamp(0.0, 8.0).round()) } None => (format!("Chưa đeo {}", EQN[1]), -5.0) },
            Thu::Nghiep => { let c = self.st.get("don").copied().unwrap_or(0.0); let v: f64 = match f.pn.as_str() { "hung" => -4.0, "hien" => 4.0, _ => 0.0 }; (format!("Công đức: giúp {} tông", c), (v + (c * 0.8).min(5.0) - if c < 1.0 { 2.0 } else { 0.0 }).clamp(-6.0, 8.0).round()) }
            Thu::Tinh => { let c = self.fish.iter().filter(|x| x.pa.contains(&f.id)).count(); let v: f64 = if f.pn == "tinh" { 3.0 } else { 0.0 }; (if c > 0 { format!("Có {} con trong tông", c) } else { "Chưa có con trong tông".into() }, (v + if c > 0 { 4.0 + c as f64 } else { -3.0 }).clamp(-6.0, 8.0)) }
            Thu::Can => { let (a, b) = (f.sv(0).max(1.0), f.sv(3).max(1.0)); let q = a.min(b) / a.max(b); (format!("Sức mạnh và Linh lực lệch {}%", ((1.0 - q) * 100.0).round()), if q >= 0.85 { 7.0 } else if q >= 0.7 { 3.0 } else if q >= 0.5 { -1.0 } else { -6.0 }) }
            Thu::Linh => { let n = LE_KEYS.iter().filter(|k| self.fish.iter().any(|x| x.le == **k || x.le2 == **k)).count(); (format!("{}, tông có {} hành", if f.le2.is_empty() { "Một linh căn" } else { "Hai linh căn" }, n), { let v: f64 = if f.le2.is_empty() { -2.0 } else { 3.0 }; (v + if n >= 5 { 4.0 } else if n >= 4 { 2.0 } else { 0.0 }).clamp(-6.0, 8.0) }) }
            Thu::Het => { let m = (0..6).map(|k| (k, f.sv(k))).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap_or((0, 0.0)); let q = m.1 / tb.max(1.0); (format!("Thấp nhất là {}", SN[m.0]), if q >= 0.8 { 6.0 } else if q >= 0.65 { 3.0 } else if q >= 0.45 { -1.0 } else { -6.0 }) }
        }
    }
    /// từng phần của tỉ lệ vượt kiếp sắp tới
    pub fn kp_ct(&self, i: usize) -> Vec<(String, f64)> {
        let f = &self.fish[i]; let c = f.cg; let j = loai(f); let l = &LK[j]; let mut o = vec![(cg_name(c).to_string(), if c < 2 { vf(&t("CGP")[c as usize]) } else { (90.0 - c as f64 * 0.6 - if j >= THUONG_ { 8.0 } else { 0.0 }).round() })];
        let (n, v) = self.kp_thu(f, j); if v != 0.0 { o.push((n, v)); }
        if !l.el.is_empty() { let ten = |k: &str| vs(&t("LE")[k][0]).to_string(); if khac_ko(&f.le, l.el) { o.push((format!("{} khắc {}", ten(&f.le), ten(l.el)), 6.0)); } else if khac_ko(l.el, &f.le) { o.push((format!("{} khắc {}", ten(l.el), ten(&f.le)), -6.0)); } else if l.el == f.le { o.push((format!("Cùng hành {}", ten(l.el)), 3.0)); } }
        if f.kt > 0 { o.push(("Đã bày trận".into(), 10.0)); } if f.hk > 0 { o.push(("Phá Cảnh Đan".into(), 14.0)); } if self.now_bf("an") { o.push((vs(&t("BF")["an"][0]).into(), 10.0)); }
        if f.bl() > 0 { o.push(("Thân thiết".into(), f.bl() as f64 * 3.0)); } let m = self.rs("mt"); if m > 0 { o.push(("Mạch Hộ kiếp".into(), 2.0 * m as f64)); } if self.dt_kiep() > 0.0 { o.push(("Hộ Tông Đại Trận".into(), self.dt_kiep())); } { use crate::linhtinh::*; let v = tu(f, TILOI); if v > 0.0 { o.push(("Trang bị Tị Lôi".into(), v)); } if khai(f).iter().any(|x| x.1 == MAKHI) { o.push(("Ma Khí quấn thân".into(), -5.0)); } } if f.ka >> j & 1 == 1 { o.push((format!("Đã có {}", l.an.0), 4.0)); }
        o
    }
    /// giá bày trận: bốn phần mười giá đột phá
    pub fn kt_gia(&self, i: usize) -> (f64, usize) { let (v, g) = brk(self.fish[i].cg); ((v * 0.4).ceil().max(1.0), g) }
    /// bày trận trước khi độ kiếp, phải chừa lại đủ linh thạch để đột phá
    pub fn kt_du(&self, i: usize) -> bool { let (v, g) = self.kt_gia(i); self.fish[i].kt == 0 && self.bal(g) >= v + brk(self.fish[i].cg).0 }
    pub fn kt_bay(&mut self, i: usize) -> bool { if !self.kt_du(i) { return false; } let (v, g) = self.kt_gia(i); self.add_l(-v, g); self.fish[i].kt = 1; true }
    /// bói lại: đổi sang loại kiếp khác. Ba kiếp giữ cổng thì không đổi được
    pub fn kb_boi(&mut self, i: usize) -> bool { if loai(&self.fish[i]) >= THUONG_ || self.ngoc < BOI { return false; } self.ngoc -= BOI; let f = &mut self.fish[i]; f.kb = f.kb.saturating_add(1); true }
}

/// Hồng Trần Kiếp: câu gọi ở lại, ba câu đáp, câu đầu tiên trong mỗi bộ là câu giữ được lòng (lúc hỏi thì xáo lại)
pub const HOI: [(&str, [&str; 3]); 12] = [
    ("Bến nước cũ còn đó. Ở lại đây, không ai bắt con phải mạnh.", ["Con nhớ bến này, nên con mới phải đi", "Vậy con ở lại luôn", "Bến nào cũng như nhau"]),
    ("Người con thương đang chờ. Bước qua cửa này là trăm năm không gặp.", ["Trăm năm con vẫn nhận ra người ấy", "Vậy con không bước nữa", "Con không thương ai cả"]),
    ("Con tu làm gì? Cá vẫn chỉ là cá.", ["Để che được cho những con cá nhỏ hơn", "Để ai cũng phải sợ con", "Con cũng không biết nữa"]),
    ("Bạn cùng lứa đã ở lại từ lâu. Họ đang vui lắm.", ["Con mừng cho họ, và con đi tiếp", "Họ hèn nên mới ở lại", "Con ghen với họ"]),
    ("Nếu quay lại ngày mới nở, con có chọn khác không?", ["Con vẫn chọn cái ao ấy", "Con sẽ chọn làm rồng ngay", "Con không muốn nở nữa"]),
    ("Ai cũng sẽ quên con thôi.", ["Con nhớ họ là đủ", "Vậy con bắt họ phải nhớ", "Vậy con khỏi cần cố"]),
    ("Đau thế này, buông ra là hết.", ["Đau thì con vẫn bơi", "Buông thôi", "Con không thấy đau gì hết"]),
    ("Sư phụ nhặt con về chỉ vì thương hại.", ["Thương hại cũng là thương", "Con ghét sư phụ", "Con không cần ai nhặt"]),
    ("Lấy mạng kẻ kia đi, kiếp này coi như qua.", ["Con không đổi mạng ai để lên trời", "Lấy ngay", "Miễn là không ai biết"]),
    ("Ở đây có đủ mồi, không có lưới.", ["Chỗ nào không có lưới cũng không có biển", "Nghe thích đấy, con ở lại", "Mồi có ngon không?"]),
    ("Con đi rồi, ai trông mấy đứa em?", ["Con đi để có ngày về trông chúng", "Chúng tự lo được", "Vậy con thôi đi"]),
    ("Con có hối hận không?", ["Có, và con mang theo cả điều đó", "Chưa bao giờ", "Con hối hận đã sinh ra"]),
];

#[cfg(test)]
mod thu_ {
    use super::*;
    fn ca(id: &str, cg: u32, le: &str, pn: &str) -> Fish { let mut f = Fish::new("koi"); f.id = id.into(); f.cg = cg; f.lv = cg * 10 + 9; f.le = le.into(); f.pn = pn.into(); f.s = vec![60.0; 6]; f }
    #[test]
    fn loai_kiep_dung_luat() {
        // kiếp đầu tiên luôn là Thiên Lôi, ba cổng có kiếp riêng, không lặp hai lần liền, bói lại thì chắc chắn đổi
        let mut gap = [0u32; 15];
        for m in 0..160 { let id = format!("ca{}", m); let le = LE_KEYS[m % 5]; let pn = PN_KEYS[m % PN_KEYS.len()]; let mut truoc = 99; for c in 1..45 { let j = loai_o(&id, c, 0, le, pn); assert_eq!(j, loai_o(&id, c, 0, le, pn)); assert_ne!(j, truoc, "{} cảnh giới {}", id, c); gap[j] += 1; truoc = j; if c == 1 { assert_eq!(j, 0); } if c < 4 { assert!(j < 5); } if let Some(q) = [18, 33, 42].iter().position(|x| *x == c) { assert_eq!(j, 12 + q); } else { assert!(j < 12); for b in 1..5 { assert_ne!(loai_o(&id, c, b, le, pn), loai_o(&id, c, b - 1, le, pn)); } } } }
        assert!(gap.iter().all(|&n| n >= 150), "{:?}", gap); let (lo, hi) = (gap[..12].iter().min().unwrap(), gap[..12].iter().max().unwrap()); assert!(*hi < lo * 4, "loại kiếp gặp quá lệch: {:?}", gap);
    }
    #[test]
    fn ti_le_va_an() {
        let mut s = State::default(); s.fish = vec![ca("a", 6, "kim", "hien")]; s.xu = 1e9; s.ngoc = 100.0;
        // tỉ lệ bằng tổng các phần, bày trận cộng đúng 10 và chỉ bày được một lần
        let p0: f64 = s.kp_ct(0).iter().map(|x| x.1).sum(); assert_eq!(s.kp_p(0), p0.clamp(5.0, 99.0).round()); assert!(s.kt_bay(0)); assert!(!s.kt_bay(0)); let p1: f64 = s.kp_ct(0).iter().map(|x| x.1).sum(); assert_eq!(p1, p0 + 10.0);
        // bói lại đổi loại và tốn ngọc; độ kiếp xong thì trận tan, ấn được ghi
        let j0 = loai(&s.fish[0]); assert!(s.kb_boi(0)); let j1 = loai(&s.fish[0]); assert_ne!(j0, j1); assert_eq!(s.ngoc, 94.0); let m = s.break_up(0, true); assert!(!m.is_empty()); let f = &s.fish[0]; assert_eq!((f.kt, f.kb, f.cg), (0, 0, 7)); assert!(f.ka >> j1 & 1 == 1);
        // thua thì trận tan nhưng vẫn gặp lại đúng loại kiếp ấy để kịp chuẩn bị
        s.fish[0].kb = 2; let j = loai(&s.fish[0]); s.fish[0].kt = 1; s.break_up(0, false); assert_eq!((loai(&s.fish[0]), s.fish[0].kt), (j, 0));
        // ấn: đủ mười hai loại thì được thưởng thêm
        assert_eq!(an_x(0), [1.0; 4]); let x = an_x(0xfff); assert!(x.iter().all(|v| (*v - 1.09).abs() < 1e-9), "{:?}", x); let y = an_x(0x7fff); assert!(y.iter().all(|v| (*v - 1.15).abs() < 1e-9)); assert!(an_x(0x7ff)[0] < 1.04);
        // cá cũ được tính lại ấn theo cảnh giới đã qua
        let f = ca("b", 20, "hoa", "hung"); let k = an_cu(&f); assert!(k & 1 == 1 && k >> 12 & 1 == 1 && k >> 13 == 0); assert!((k & 0xfff).count_ones() >= 6);
    }
    #[test]
    fn vat_ho_kiep_dung_luat() {
        let mut s = State::default(); s.fish = vec![ca("a", 6, "kim", "hien"), ca("b", 6, "moc", "hien"), ca("c", 1, "moc", "hien")]; for f in s.fish.iter_mut() { f.lv = f.cg * 10 + 9; f.xp = f.need(); } s.team = vec!["a".into()]; s.xu = 1e9;
        // lần đầu được miễn; từ sau thiếu vật thì không độ kiếp được, đủ nguyên liệu thì được
        assert!(s.kp_ok(2) && s.vk_can(2).is_empty()); assert!(!s.kp_ok(0)); assert!(s.vk_thieu(0).starts_with("Thiếu ")); let can = s.vk_can(0); assert!(!can.is_empty()); for (k, t, n) in &can { assert_eq!(*t, s.fish[0].tier()); s.put(k, *t, *n); } assert!(s.kp_ok(0) && s.vk_thieu(0).is_empty());
        // luyện trước thì nguyên liệu mất, vật nằm trong túi, độ kiếp dùng đúng một món
        assert!(s.vk_luyen(0)); assert!(!s.vk_luyen(0)); let k = vk_khoa(loai(&s.fish[0])); let t = s.fish[0].tier(); assert_eq!(s.has(&k, t), 1); for (k, t, _) in &can { assert_eq!(s.has(k, *t), 0); } assert!(s.kp_ok(0)); assert!(s.vk_dung(0)); assert_eq!(s.has(&k, t), 0); assert!(!s.kp_ok(0)); assert!(!s.vk_dung(0));
        // món phẩm cao dùng được cho cá phẩm thấp, món phẩm thấp thì không đỡ nổi cho cá phẩm cao
        s.put(&k, t + 1, 1); assert_eq!(s.vk_san(0), Some(t + 1)); s.put(&k, t + 1, -1); s.put(&k, t - 1, 1); assert_eq!(s.vk_san(0), None);
        // con ngoài đội phải nhường: đủ cho nó mà không đủ cho cả đội thì tự động không độ kiếp
        for (k, t, n) in s.vk_can(1) { s.put(k, t, n); } let chung = s.vk_can(0).iter().any(|a| s.vk_can(1).iter().any(|b| a.0 == b.0)); assert!(s.kp_ok(1)); assert_eq!(s.vk_nhuong(1), !chung); for (k, t, n) in s.vk_can(0) { s.put(k, t, n * 2); } assert!(s.vk_nhuong(1)); assert!(s.vk_nhuong(0) && s.vk_nhuong(2));
        // thiếu phẩm thấp thì phẩm cao bù vào, lấy phẩm thấp trước; phẩm thấp không bù được cho phẩm cao
        { let mut s = State::default(); s.fish = vec![ca("a", 6, "kim", "hien")]; let l = s.vk_can(0); let (k, t, n) = l[0]; for x in &l[1..] { s.put(x.0, x.1, x.2); } s.put(k, t, n - 1); s.put(k, t - 1, 99); assert!(!s.vk_du(0)); s.put(k, t + 2, 5); assert!(s.vk_du(0) && s.vk_dung(0)); assert_eq!((s.has(k, t), s.has(k, t + 2), s.has(k, t - 1)), (0, 4, 99)); }
        // giá tăng dần trong một phẩm, ba cổng cần yêu hồn, tên và khóa đi hai chiều
        for c in 2..45 { for (j, v) in VK.iter().enumerate() { if matches!(c, 18 | 33 | 42) != (j >= 12) { continue; } for (k, n) in v.1 { let a = vk_so(c, k, *n); assert!(a >= 1 && a < 4000, "{} cảnh giới {}: {}", v.0, c, a); } if j >= 12 { assert!(v.1.iter().any(|x| x.0 == "hon")); } } } assert!(vk_co(8) > vk_co(2) && vk_co(32) > vk_co(20) && vk_co(18) > vk_co(17)); for j in 0..15 { assert_eq!(vk_tim(&vk_khoa(j)), Some(j)); assert_eq!(good_name(&vk_khoa(j), 3), vk_ten(j, 3)); } assert_eq!(vk_tim("vk99_"), None); assert_eq!(vk_tim("thao"), None);
        // Thương hội mỗi ngày bán có hạn
        assert_eq!(s.mua_con("yd", 1), crate::economy::MUA_NGAY); let co = s.has("yd", 1); let mut n = 0; while s.mua("yd", 1, 5) { n += 1; assert!(n < 99); } assert_eq!(s.has("yd", 1) - co, crate::economy::MUA_NGAY); assert_eq!(s.mua_con("yd", 1), 0); assert!(s.mua("thao", 1, 5));
    }
    #[test]
    fn kiep_tranh_du() { for l in LK.iter() { assert!(crate::hinh::o(l.bt).is_some(), "thiếu tranh {} cho {}", l.bt, l.n); } for h in HOI.iter() { assert!(h.0.chars().count() < 80 && h.1.iter().all(|x| x.chars().count() < 46)); } }
}
