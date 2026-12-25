// Cốt truyện: 25 chương, cứ 20 cấp một chương (vùng luyện và boss cùng số thứ tự trong hunt::MP). Mỗi chương: chuyện mở đầu, bốn nhiệm vụ, boss giữ vảy đen,
// hạ xong nhận một vảy rồng cho cả đàn. Chương cuối của mỗi giới là boss thế giới chặn cổng phi thăng. Lời thoại ở assets/truyen.txt (truyen.rs đọc).
use super::*;
use crate::luat::Luat::{self, *};

/// một nhiệm vụ: câu, loại, cần bao nhiêu. Loại có dấu + đếm từ lúc mở chương, còn lại tính theo hiện trạng
pub struct Nv { pub t: &'static str, pub k: &'static str, pub n: f64 }
/// tên chương, tranh boss, linh căn boss, đặc tính, máu và công nhân thêm, câu dẫn, nền cảnh (nền, độ đêm, độ ráng), bốn nhiệm vụ
pub struct Ch { pub t: &'static str, pub sp: &'static str, pub le: &'static str, pub l: &'static [Luat], pub x: (f64, f64), pub dan: &'static str, pub nen: (&'static str, f32, f32), pub nv: [Nv; 4] }
const fn n(t: &'static str, k: &'static str, n: f64) -> Nv { Nv { t, k, n } }
#[allow(clippy::too_many_arguments)]
const fn c(t: &'static str, sp: &'static str, le: &'static str, l: &'static [Luat], x: (f64, f64), dan: &'static str, nen: (&'static str, f32, f32), nv: [Nv; 4]) -> Ch { Ch { t, sp, le, l, x, dan, nen, nv } }
pub const SO: usize = 25;
/// bốn quyển: tên, chương đầu, chương cuối (tính từ 0)
pub const QUYEN: [(&str, usize, usize); 4] = [("Cửu Giới", 0, 9), ("Thập Tam Châu", 10, 17), ("Tam Tiên Giới", 18, 22), ("Vô Thượng", 23, 24)];
pub const CH: [Ch; SO] = [
    c("Ba con cá nhỏ", "cua", "tho", &[Giap], (13.03, 1.58), "Tìm kẻ khuấy đục con suối đầu nguồn", ("", 0.0, 0.0), [n("Cho cá ăn 10 viên mồi", "+fed", 10.0), n("Đào vỡ 5 khối khoáng", "+coin", 5.0), n("Có cá đạt Khấu Cung (cấp 10)", "cg", 1.0), n("Vượt 3 cửa ải", "ai", 3.0)]),
    c("Nước đen", "ran", "thuy", &[Doc], (0.81, 0.63), "Cứu cái đầm nuôi sống làng chài", ("rung", 0.55, 0.0), [n("Gieo 3 hạt ở Dược viên", "+gieo", 3.0), n("Luyện 2 lò đan giải độc", "+lo", 2.0), n("Nở 1 viên linh noãn", "+hatch", 1.0), n("Có cá đạt Uẩn Thể", "cg", 3.0)]),
    c("Rừng dưới biển", "muc", "moc", &[Goi], (2.19, 0.9), "Theo hai mảnh vảy vàng vào rừng tảo", ("rung", 0.1, 0.0), [n("Cá đi lịch luyện diệt 100 quái", "+quai", 100.0), n("Thắng 3 tông trên Vạn Tông Bảng", "tb", 3.0), n("Vượt 20 cửa ải", "ai", 20.0), n("Có cá đạt Tráng Thọ", "cg", 5.0)]),
    c("Vực máu", "huyet", "hoa", &[Hoi], (4.19, 1.28), "Gặp con giao long nhảy sáu mươi lần", ("hoang", 0.5, 0.6), [n("Có đệ tử hóa hình người", "hh", 1.0), n("Lên tầng 45 Thí Luyện Tháp", "th", 45.0), n("Rèn 2 pháp bảo", "+ren", 2.0), n("Có cá đạt Hoa Cái", "cg", 7.0)]),
    c("Lầu gác trong sương", "than", "thuy", &[Ao], (9.26, 1.65), "Tìm lối ra khỏi thành quách của con sò già", ("tien", 0.5, 0.0), [n("Cử cá thám hiểm 2 chuyến", "+xa", 2.0), n("Có 3 cá Linh phẩm trở lên", "rk1", 3.0), n("Vượt 45 cửa ải", "ai", 45.0), n("Có cá đạt Thiên Nguyên", "cg", 9.0)]),
    c("Dưới lớp băng", "phuong", "thuy", &[Han], (7.83, 1.42), "Lấy lá thư kẹt dưới tổ phượng băng", ("dem", 0.35, 0.0), [n("Hái 12 cây thảo dược", "+hai", 12.0), n("Luyện 10 viên đan", "+dan", 10.0), n("Lên hạng 430 Vạn Tông Bảng", "tb", 12.0), n("Có cá đạt Huyền Mệnh", "cg", 11.0)]),
    c("Người canh mộ", "co", "tho", &[Phan], (9.14, 1.54), "Viếng ngôi mộ không có ai nằm", ("dem", 0.7, 0.0), [n("Lên tầng 110 Thí Luyện Tháp", "th", 110.0), n("Giúp 2 tông môn ở Thỉnh cầu", "+don", 2.0), n("Diệt 600 quái", "+quai", 600.0), n("Có cá đạt Cổ Thánh", "cg", 13.0)]),
    c("Đầm sấm", "loi", "kim", &[Loi], (7.44, 1.57), "Gặp người áo đen giữa đầm sét", ("dem", 0.9, 0.0), [n("Nâng công trình Động phủ 15 cấp", "dl", 15.0), n("Đột phá 4 lần", "+tu", 4.0), n("Vượt 75 cửa ải", "ai", 75.0), n("Có cá đạt Thánh Hoàng", "cg", 15.0)]),
    c("Rồng già", "long", "kim", &[Cuong, Giap], (5.42, 1.34), "Hỏi con rồng từng là cá chép", ("hoang", 0.0, 0.5), [n("Kết đạo lữ 4 lần", "+lai", 4.0), n("Có 2 cá Thánh phẩm trở lên", "rk2", 2.0), n("Vào 75 hạng đầu Vạn Tông Bảng", "tb", 19.0), n("Có cá đạt Thần Hoàng", "cg", 17.0)]),
    c("Vũ Môn", "giao", "thuy", &[Giap, Goi, Cuong], (3.43, 1.31), "Hạ con giao chặn cổng lên Thập Tam Châu", ("", 0.3, 0.2), [n("Thắng boss khu vực 3 lần", "+boss", 3.0), n("Có cá Hoàng phẩm trở lên", "rk3", 1.0), n("Vượt 90 cửa ải", "ai", 90.0), n("Có cá đạt Tiên Đế", "cg", 18.0)]),
    c("Biển chưa có tên", "kinh", "thuy", &[Nuot], (20.58, 2.35), "Tìm con cho cá voi khổng lồ", ("dem", 0.2, 0.0), [n("Đánh Boss thế giới 2 lượt", "+tg", 2.0), n("Diệt 1.500 quái", "+quai", 1500.0), n("Luyện 15 viên đan", "+dan", 15.0), n("Có cá đạt Đạo Kiến", "cg", 20.0)]),
    c("Chín cái đầu", "xa", "moc", &[Dau, Doc], (23.53, 2.29), "Nghe cái đầu duy nhất nói thật", ("rung", 0.25, 0.3), [n("Hạ 1 chủ vị diện ở Chinh phạt", "wdn", 1.0), n("Lên tầng 270 Thí Luyện Tháp", "th", 270.0), n("Rèn 5 pháp bảo", "+ren", 5.0), n("Có cá đạt Đạo Xà", "cg", 22.0)]),
    c("Răng vàng", "ho", "kim", &[Cuong, Phan], (9.31, 1.4), "Đòi lại cái vảy đã bị đem bán", ("", 0.0, 0.7), [n("Bán 20 món ở Thương hội", "+ban", 20.0), n("Vớt bong bóng báu 3 lần", "+ev", 3.0), n("Vào 24 hạng đầu Vạn Tông Bảng", "tb", 24.0), n("Có cá đạt Đạo Trăn", "cg", 24.0)]),
    c("Con khỉ lật sông", "hau", "tho", &[Ao, Cuong], (21.57, 2.38), "Dỡ giúp nó cái đập không còn nữa", ("tien", 0.6, 0.2), [n("Có 2 đệ tử hóa hình người", "hh", 2.0), n("Về nhất đua cá 2 lần", "+thang", 2.0), n("Vượt 130 cửa ải", "ai", 130.0), n("Có cá đạt Đạo Hầu", "cg", 26.0)]),
    c("Cát chảy", "sa", "tho", &[Nuot, Giap], (11.05, 1.69), "Tìm nước cho vùng biển chết nghìn năm", ("hoang", 0.0, 0.2), [n("Gieo 15 hạt xuống biển khô", "+gieo", 15.0), n("Cử cá thám hiểm 4 chuyến", "+xa", 4.0), n("Diệt 2.500 quái", "+quai", 2500.0), n("Có cá đạt Đạo Tôn", "cg", 28.0)]),
    c("Con đường thánh hiền", "ve", "kim", &[Giap, Phan], (6.68, 1.56), "Trả lời ba câu hỏi trên mây", ("tien", 0.0, 0.0), [n("Gặp 2 lần Kỳ ngộ", "+td", 2.0), n("Lên tầng 390 Thí Luyện Tháp", "th", 390.0), n("Đột phá 6 lần", "+tu", 6.0), n("Có cá đạt Đạo Thánh", "cg", 30.0)]),
    c("Mười hai đồ đằng", "do", "moc", &[Dau, Goi], (26.63, 2.85), "Đọc cây cột thứ mười ba", ("rung", 0.0, 0.6), [n("Thắng boss khu vực 5 lần", "+boss", 5.0), n("Có cá Đế phẩm trở lên", "rk4", 1.0), n("Nâng công trình Động phủ 45 cấp", "dl", 45.0), n("Có cá đạt Thượng Thần", "cg", 32.0)]),
    c("Đêm mất trăng", "con", "thuy", &[Nuot, Ao, Cuong], (7.22, 2.24), "Đòi trăng, mở cổng lên Tam Tiên Giới", ("dem", 1.0, 0.0), [n("Đánh Boss thế giới 3 lượt", "+tg", 3.0), n("Giúp 3 tông môn ở Thỉnh cầu", "+don", 3.0), n("Vượt 165 cửa ải", "ai", 165.0), n("Có cá đạt Đại Đế", "cg", 33.0)]),
    c("Con rối biết khóc", "roi", "moc", &[Ao, Goi], (32.26, 3.71), "Ghé thăm người quét sân ba nghìn năm", ("tien", 0.2, 0.5), [n("Hạ 3 chủ vị diện ở Chinh phạt", "wdn", 3.0), n("Luyện 20 viên đan", "+dan", 20.0), n("Nở 3 viên linh noãn", "+hatch", 3.0), n("Có cá đạt Dũng Tuyền", "cg", 35.0)]),
    c("Suối đỏ", "sua", "hoa", &[Doc, Hoi], (22.9, 3.27), "Từ chối lời mời của bà hoàng sứa", ("hoang", 0.75, 0.8), [n("Vào 10 hạng đầu Vạn Tông Bảng", "tb", 28.0), n("Rèn 6 pháp bảo", "+ren", 6.0), n("Diệt 4.000 quái", "+quai", 4000.0), n("Có cá đạt Thai Tức", "cg", 37.0)]),
    c("Ngọn núi biết thở", "quy", "tho", &[Giap, Hoi], (21.65, 3.25), "Đi cùng Lão Rùa về thăm nhà", ("rung", 0.0, 0.0), [n("Lên tầng 520 Thí Luyện Tháp", "th", 520.0), n("Đánh Boss thế giới 3 lượt", "+tg", 3.0), n("Đột phá 5 lần", "+tu", 5.0), n("Có cá đạt Bất Hủ Thần Tôn", "cg", 39.0)]),
    c("Côn hóa Bằng", "bang", "hoa", &[Loi, Ao], (15.9, 3.14), "Nhắc con chim nhớ rằng nó biết bơi", ("tien", 0.0, 0.8), [n("Có cá Tổ phẩm trở lên", "rk5", 1.0), n("Cử cá thám hiểm 5 chuyến", "+xa", 5.0), n("Thắng boss khu vực 6 lần", "+boss", 6.0), n("Có cá đạt Ngự Thiên", "cg", 41.0)]),
    c("Đại sư huynh", "mac", "kim", &[Phan, Loi, Ao, Cuong], (5.14, 1.7), "Trao lá thư cho Mặc Lân", ("dem", 0.5, 0.5), [n("Có 3 đệ tử hóa hình người", "hh", 3.0), n("Hạ 5 chủ vị diện ở Chinh phạt", "wdn", 5.0), n("Vượt 210 cửa ải", "ai", 210.0), n("Có cá đạt Thủy Tổ", "cg", 42.0)]),
    c("Trong bóng tối", "cu", "hoa", &[Dau, Nuot], (18.46, 3.51), "Nắm tay nhau đi qua bóng tối", ("dem", 1.0, 0.3), [n("Vượt đủ 225 cửa ải", "ai", 225.0), n("Đánh Boss thế giới 4 lượt", "+tg", 4.0), n("Diệt 6.000 quái", "+quai", 6000.0), n("Có cá đạt Ngụy Tiên", "cg", 44.0)]),
    c("Cá cũng hóa được rồng", "khu", "hoa", &[Giap, Doc, Loi, Goi, Cuong], (8.9, 2.34), "Đón sư phụ và đại sư huynh về nhà", ("dem", 1.0, 0.9), [n("Có cá Tiên phẩm", "rk6", 1.0), n("Lên tầng 620 Thí Luyện Tháp", "th", 620.0), n("Thắng boss khu vực 8 lần", "+boss", 8.0), n("Có cá đạt Chân Tiên", "cg", 45.0)]),
];
pub fn quyen(i: usize) -> usize { QUYEN.iter().position(|q| i <= q.2).unwrap_or(3) }
/// chương cuối của một quyển, boss là boss thế giới
pub fn la_tg(i: usize) -> bool { QUYEN.iter().any(|q| q.2 == i) }
/// linh noãn tặng ở vài chương: loài, phẩm
fn noan_tang(i: usize) -> Option<(&'static str, usize)> { match i { 1 => Some(("ro", 1)), 4 => Some(("tam", 1)), 7 => Some(("chinhd", 2)), 10 => Some(("mvoi", 2)), 13 => Some(("tnguyen", 3)), 16 => Some(("htuong", 3)), 19 => Some(("trang", 4)), 21 => Some(("rbien", 4)), 24 => Some(("tolongn", 6)), _ => None } }
/// thưởng một nhiệm vụ: linh thạch, loại tiền, ngọc
pub fn nv_thuong(i: usize, j: usize) -> (f64, usize, f64) { const DAU: [[f64; 4]; 3] = [[60.0, 90.0, 200.0, 150.0], [200.0, 300.0, 300.0, 500.0], [500.0, 600.0, 600.0, 900.0]]; if i < 3 { (DAU[i][j], 0, 2.0) } else { let t = m_t(i); (U[t] * 18.0, GT[t], 3.0) } }

impl State {
    pub fn het_truyen(&self) -> bool { self.ch as usize >= SO }
    /// chương đang đi (chương cuối nếu đã xong hết)
    pub fn chi(&self) -> usize { (self.ch as usize).min(SO - 1) }
    /// số vảy rồng đã có; mỗi vảy cộng 2% sức mạnh và máu cho cả đàn
    pub fn vay(&self) -> u32 { self.ch.min(SO as u32) }
    pub fn vay_x(&self) -> f64 { 1.0 + 0.02 * self.vay() as f64 }
    /// hiện trạng của một loại nhiệm vụ
    pub fn nv_v(&self, k: &str) -> f64 {
        let k = k.trim_start_matches('+'); if let Some(r) = k.strip_prefix("rk") { let r: usize = r.parse().unwrap_or(0); return self.fish.iter().filter(|f| f.rk() >= r).count() as f64; }
        match k { "ai" => self.ai as f64, "cg" => self.max_cg() as f64, "tb" => self.tb as f64, "th" => self.th as f64, "dl" => self.dl.values().map(|v| *v as f64).sum(), "wdn" => self.wd.iter().filter(|w| w.s >= 5).count() as f64, "hh" => self.fish.iter().filter(|f| !f.hh.is_empty()).count() as f64 + self.st.get("pt").copied().unwrap_or(0.0), k => self.st.get(k).copied().unwrap_or(0.0) }
    }
    /// đàn cá đã vượt hẳn cấp của chương i: nhiệm vụ coi như xong
    pub fn vuot(&self, i: usize) -> bool { self.max_cg() > MP[i].b }
    /// nhiệm vụ thứ j của chương đang đi: đang có, cần
    pub fn nv_tien(&self, j: usize) -> (f64, f64) {
        let i = self.chi(); let q = &CH[i].nv[j]; if self.vuot(i) || self.chq & 1 << j != 0 { return (q.n, q.n); }
        let v = self.nv_v(q.k) - if q.k.starts_with('+') { self.chm.get(j).copied().unwrap_or(0.0) } else { 0.0 }; (v.clamp(0.0, q.n), q.n)
    }
    pub fn nv_so(&self) -> usize { (0..4).filter(|&j| self.chq & 1 << j != 0).count() }
    /// đủ bốn nhiệm vụ, được gặp boss
    pub fn ch_san(&self) -> bool { !self.het_truyen() && self.chx == 1 && self.nv_so() == 4 }
    /// đọc xong chuyện mở chương: bắt đầu đếm nhiệm vụ
    pub fn ch_mo(&mut self) { if self.het_truyen() || self.chx != 0 { return; } let i = self.chi(); self.chm = CH[i].nv.iter().map(|q| if q.k.starts_with('+') { self.nv_v(q.k) } else { 0.0 }).collect(); self.chq = 0; self.chx = 1; }
    /// kiểm nhiệm vụ, xong thì thưởng ngay; trả về lời báo
    pub fn ch_kiem(&mut self) -> Option<String> {
        if self.het_truyen() || self.chx != 1 || self.nv_so() == 4 { return None; } let i = self.chi(); let mut xong = vec![]; let mut l = [0.0; 4]; let mut ng = 0.0;
        for j in 0..4 { if self.chq & 1 << j != 0 { continue; } let (v, n) = self.nv_tien(j); if v >= n { self.chq |= 1 << j; let (x, g, q) = nv_thuong(i, j); l[g] += x; ng += q; xong.push(j); } }
        if xong.is_empty() { return None; } for g in 0..4 { if l[g] > 0.0 { self.add_l(l[g], g); } } self.ngoc += ng;
        let tien = (0..4).filter(|&g| l[g] > 0.0).map(|g| format!("{} {}", fmt_num(l[g]), CU[g])).collect::<Vec<_>>().join(", ");
        Some(if self.nv_so() == 4 { format!("Đủ điều kiện gặp {}! Nhận {} và {} ngọc.", MP[i].boss, tien, ng) } else { format!("Xong: {}. Nhận {} và {} ngọc.", CH[i].nv[xong[0]].t, tien, ng) })
    }
    /// hạ boss của chương lần đầu: chờ đọc hết chuyện rồi nhận vảy
    pub fn ch_thang(&mut self, i: usize) -> bool { if !self.het_truyen() && self.chi() == i && self.ch_san() { self.chx = 2; true } else { false } }
    /// nhận vảy rồng và quà của chương, sang chương sau; trả về các món (biểu tượng, chữ)
    pub fn ch_nhan(&mut self) -> Vec<(String, String)> {
        if self.het_truyen() || self.chx != 2 { return vec![]; } let i = self.chi(); let t = m_t(i); let tg = la_tg(i); let mut o = vec![];
        let v = U[t] * if tg { 150.0 } else { 60.0 }; self.add_l(v, GT[t]); o.push((format!("xu{}", GT[t]), format!("{} {}", fmt_num(v), CU[GT[t]]))); let g = if tg { 80.0 } else { 20.0 }; self.ngoc += g; o.push(("ngoc".into(), format!("{} ngọc", g)));
        let h = if tg { 3 } else { 1 }; self.nbh += h; o.push(("nbh".into(), format!("{} Niết Bàn Hỏa", h))); let ti = skin::ti_chuong(i); self.ti += ti; o.push(("ti".into(), format!("{} Thiên Ti", ti))); let mut e = mk_eq((t + if tg { 2 } else { 1 }).min(6)); e.v = (e.v * 1.3).round(); o.push((format!("eq{}{}", e.i, e.r), format!("{} {} +{}", EQN[e.i], rk_name(e.r), e.v))); self.bag.push(e);
        if let Some((k, r)) = noan_tang(i) { if self.room() { self.egg1(k, r, CH[i].t); o.push(("noan".into(), format!("Linh noãn {} {}", sp_name(k), rk_name(r)))); } else { let x = 30.0 + 30.0 * r as f64; self.ngoc += x; o.push(("ngoc".into(), format!("{} ngọc (hồ hết chỗ cho linh noãn)", x))); } }
        if i == 1 && self.feeder == 0 { self.feeder = 1; o.push(("nd_no".into(), "Tiểu Hà tự cho cá đói ăn giúp bạn".into())); }
        if i == SO - 1 { if let Some(f) = self.fish.iter_mut().max_by(|a, b| a.cp().partial_cmp(&b.cp()).unwrap_or(std::cmp::Ordering::Equal)) { f.hl = 2; o.push(("lan".into(), format!("{} hóa thành Chân Long", f.n))); } }
        self.ch += 1; self.chx = 0; self.chq = 0; self.cht = 0; self.chm.clear(); self.push_mods(); o
    }
    /// cổng phi thăng ở cảnh giới c cần hạ boss thế giới nào (chỉ khi chưa có con nào qua cổng ấy)
    pub fn cong_boss(&self, c: u32) -> Option<usize> { let i = match c { 18 => 9, 33 => 17, 42 => 22, _ => return None }; if self.max_cg() <= c && (self.ch as usize) <= i { Some(i) } else { None } }
    /// bản lưu trước 1.17: vùng luyện đổi số, chuyện bắt đầu từ chương một
    pub fn nang_chuong(&mut self) {
        const B_CU: [u32; 16] = [0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33, 36, 39, 42, 45]; let doi = |i: usize| { let b = B_CU[i.min(15)]; MP.iter().position(|m| b >= m.a && b <= m.b).unwrap_or(0) };
        for f in self.fish.iter_mut() { if f.tk == "map" { f.mp = doi(f.mp as usize) as u32; } } let cu: Vec<usize> = self.bk.keys().filter_map(|k| k.parse().ok()).collect(); self.bk = cu.into_iter().map(|i| (doi(i).to_string(), 1u8)).collect(); self.bcd.clear();
        if self.unk_init { for n in ["Thỉnh cầu", "Linh Tuyền", "Đua cá", "Vòng quay", "Phi Thăng Bảng"] { if !self.unk.iter().any(|x| x == n) { self.unk.push(n.into()); } } }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn du_chuong() { // vùng nối liền nhau từ 0 tới 45, có tranh, có truyện đủ ba phần, nhiệm vụ đạt được trong cấp của chương
        assert_eq!(MP.len(), SO); assert_eq!(MP[0].a, 0); assert_eq!(MP[SO - 1].b, CG_MAX);
        for i in 0..SO { let c = &CH[i]; if i > 0 { assert_eq!(MP[i].a, MP[i - 1].b + 1, "chương {}", i + 1); } assert!(c.sp == "mac" || quai::o(c.sp).is_some(), "thiếu tranh {}", c.sp); assert!(LE_KEYS.contains(&c.le) && !c.l.is_empty() && t("BG").get(c.nen.0).is_some());
            for q in &c.nv { assert!(q.n > 0.0); if q.k == "cg" { assert!(q.n as u32 <= MP[i].b, "{}", q.t); let ten = cg_name(q.n as u32); assert!(q.t.contains(&ten), "{} không phải {}", q.t, ten); } if q.k == "tb" { assert!(q.n as usize <= tongbang::TONG.len()); } assert!(!ui_eg::bt_viec(q.k.trim_start_matches('+')).is_empty()); }
            for p in 0..3 { let d = truyen::doan(i, p); assert!(!d.is_empty(), "chương {} thiếu phần {}", i + 1, p); } }
    }
    #[test]
    fn di_het_truyen() { // làm đủ nhiệm vụ, hạ boss, nhận vảy từng chương tới hết; mỗi chương một vảy
        let mut s = State::default(); s.cap = 60; for i in 0..SO { assert_eq!(s.chi(), i); assert!(s.ch_kiem().is_none()); s.ch_mo(); assert_eq!(s.chx, 1); s.fish[0].cg = MP[i].b; s.fish[0].lv = MP[i].b * 10; if !s.vuot(i) { for q in &CH[i].nv { let k = q.k.trim_start_matches('+'); if q.k.starts_with('+') { s.st_add(k, q.n); } }
                s.ai = 225; s.th = 700; s.tb = 37; s.dl.insert("lm".into(), 60); s.wd = vec![crate::deba::Wd { s: 5, ..Default::default() }; 10]; for f in s.fish.iter_mut() { f.hh = "su".into(); f.g = Some(crate::fx::demo_gene("koi", 6, "scale", "", 0.0)); } }
            assert!(s.ch_kiem().is_some(), "chương {}", i + 1); assert!(s.ch_san(), "chương {} chưa đủ nhiệm vụ", i + 1); assert!(!s.ch_thang(i + 1)); assert!(s.ch_thang(i)); let q = s.ch_nhan(); assert!(q.len() >= 4); assert_eq!(s.vay() as usize, i + 1); }
        assert!(s.het_truyen() && s.ch_nhan().is_empty()); assert!((s.vay_x() - 1.5).abs() < 1e-9); assert!(s.fish.iter().any(|f| f.hl == 2));
    }
    #[test]
    fn chuyen_ban_luu() { // bản lưu cũ: vùng luyện dời đúng cảnh giới, cổng chỉ chặn khi chưa có con nào qua
        let mut s = State::default(); s.ver = 4; s.fish[0].cg = 20; s.fish[0].lv = 200; s.fish[0].tk = "map".into(); s.fish[0].mp = 7; s.fish[1].cg = 18; s.bk.insert("5".into(), 1); s.nang_ban(); assert_eq!(s.ver, 5); let m = &MP[s.fish[0].mp as usize]; assert!(21 >= m.a && 21 <= m.b); assert!(s.bk.contains_key("7")); assert_eq!(s.ch, 0);
        assert!(s.cong_boss(18).is_none()); s.fish[0].cg = 18; assert_eq!(s.cong_boss(18), Some(9)); s.ch = 10; assert!(s.cong_boss(18).is_none()); assert!(s.vuot(3) && !s.vuot(9));
    }
}
