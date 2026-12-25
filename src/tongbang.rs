// Vạn Tông Bảng: đích cuối của game. 37 tông môn từ hạng 8.000 tới hạng nhất, thắng tông nào thì chiếm hạng của tông đó.
// Lên hạng nhất thì có lễ đăng cơ (dinh.rs), sau đó mỗi ngày thủ ngôi ba lượt, đối thủ mạnh dần.
use super::*;
use crate::da::{self, rgb, K};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// hạng, tên, hệ (rỗng: đủ ngũ hành), đặc tính, cảnh giới ngang sức, tông chủ, lời thách đấu, lời khi thua
pub struct Tong { pub h: u32, pub n: &'static str, pub le: &'static str, pub t: usize, pub c: u32, pub chu: &'static str, pub l: &'static str, pub s: &'static str }
const fn g(h: u32, n: &'static str, le: &'static str, t: usize, c: u32, chu: &'static str, l: &'static str, s: &'static str) -> Tong { Tong { h, n, le, t, c, chu, l, s } }
/// đặc tính: tên, mô tả, hệ số máu, công, linh lực, tốc độ, nộ lúc vào trận, số người
pub const DT: [(&str, &str, [f64; 4], f64, usize); 8] = [
    ("Bình thường", "Không có tuyệt học riêng.", [1.0, 1.0, 1.0, 1.0], 0.0, 3),
    ("Kiếm khí", "Công rất cao, máu mỏng. Cho cá máu dày hoặc có khiên ra trước.", [0.90, 1.28, 1.0, 1.0], 0.0, 3),
    ("Kim thân", "Máu rất dày, đánh nhẹ. Cần công cao, trận dài quá 90 giây là thua.", [1.45, 0.88, 1.0, 1.0], 0.0, 3),
    ("Tốc ảnh", "Ra đòn rất nhanh. Tuyệt kỹ làm chậm và gây choáng sẽ khắc chế.", [0.92, 0.92, 1.0, 1.55], 0.0, 3),
    ("Nộ hải", "Vào trận đã gần đầy nộ, tuyệt kỹ tới rất sớm. Chiêu rút nộ hoặc cấm chiêu sẽ khắc chế.", [1.0, 0.95, 1.18, 1.0], 78.0, 3),
    ("Quần chiến", "Bốn người cùng lên. Tuyệt kỹ đánh cả đội địch rất lợi.", [0.76, 0.76, 0.80, 1.0], 0.0, 4),
    ("Độc tôn", "Một mình tông chủ ra trận, rất mạnh.", [4.7, 2.75, 2.0, 1.10], 0.0, 1),
    ("Vạn pháp", "Đủ mọi tuyệt học: nhanh, bền, đánh đau, vào trận đã có nộ.", [1.22, 1.08, 1.15, 1.20], 60.0, 3),
];
pub const TONG: [Tong; 37] = [
    g(8000, "Thanh Ba Môn", "thuy", 0, 2, "Thanh Ba Tử", "Ồ, cái ao ngoài trấn cũng đòi lên bảng à? Vào đây, ta nhường ba chiêu.", "Nhường nhầm rồi."),
    g(6500, "Hắc Nê Động", "tho", 2, 3, "Nê Đạo Nhân", "Bùn của ta nuốt kiếm, nuốt người, nuốt cả cá. Cẩn thận kẻo lún.", "Cá gì mà bơi được cả trong bùn thế này!"),
    g(5000, "Liễu Diệp Cốc", "moc", 3, 4, "Liễu Tam Nương", "Lá liễu của ta rơi trước khi ngươi kịp chớp mắt.", "Cá không bao giờ chớp mắt. Ta quên mất."),
    g(4000, "Xích Sa Bang", "hoa", 1, 5, "Sa Bá Thiên", "Bang ta có món cá nướng sa mạc ngon lắm.", "Thôi, từ nay bang ta ăn chay."),
    g(3000, "Đồng Lư Phái", "kim", 2, 6, "Đồng Lư Thượng Nhân", "Mình đồng da sắt, cứ đánh thoải mái.", "Móp mất rồi."),
    g(2200, "Hàn Nguyệt Am", "thuy", 4, 7, "Hàn Nguyệt Sư Thái", "Nước lạnh, cá cũng đông. Thí chủ quay về đi.", "Trong lòng cá của ngươi có lửa."),
    g(1600, "Bách Thảo Viên", "moc", 0, 8, "Thảo Dược Ông", "Thuốc của ta chữa được trăm bệnh, trừ bệnh kiêu ngạo.", "Xem ra người mắc bệnh ấy là ta."),
    g(1200, "Lưu Hỏa Đường", "hoa", 5, 9, "Hỏa Lão Đại", "Anh em đâu, ra cả đây! Đông thì vui.", "Đông mà chẳng vui."),
    g(900, "Thiết Quy Trại", "tho", 2, 10, "Quy Trại Chủ", "Rùa sống ngàn năm vì không bao giờ vội.", "Lần này đáng ra ta nên vội."),
    g(700, "Ngân Kiếm Lâu", "kim", 1, 11, "Bạch Ngân Lâu Chủ", "Một kiếm một con, ba kiếm là xong bữa.", "Kiếm gãy. Bữa cũng không còn."),
    g(550, "Thủy Kính Hồ", "thuy", 3, 12, "Kính Hồ Tiên Tử", "Gương của ta đã soi thấy trước ngươi sẽ thua.", "Gương này hình như soi ngược."),
    g(430, "Cửu Đằng Sơn", "moc", 4, 13, "Đằng Vương", "Chín sợi dây leo của ta trói được cả rồng.", "Hóa ra ta chưa từng thử với rồng nước."),
    g(330, "Phượng Vũ Đài", "hoa", 1, 14, "Phượng Vũ", "Múa cùng ta một khúc. Khúc cuối của ngươi.", "Khúc này ta múa sai nhịp."),
    g(250, "Huyền Thổ Thành", "tho", 2, 15, "Huyền Thổ Thành Chủ", "Thành này chưa từng đổ.", "Việc gì cũng có lần đầu."),
    g(190, "Kim Phong Tháp", "kim", 3, 16, "Phong Tháp Chủ", "Gió vàng thổi qua, chỉ còn lại xương cá.", "Gió đổi chiều mất rồi."),
    g(150, "Vụ Hải Các", "thuy", 4, 17, "Vụ Hải Chân Nhân", "Trong sương ngươi thấy mấy người? Đoán đi.", "Ngươi không đoán. Ngươi đánh hết."),
    g(120, "Trường Sinh Lâm", "moc", 2, 19, "Trường Sinh Lão Tổ", "Ta sống tám trăm năm, chờ được cho mọi đối thủ già đi.", "Lần này chờ không nổi."),
    g(95, "Viêm Ngục Môn", "hoa", 4, 20, "Viêm Khôi Ngục Chủ", "Nước sôi rồi, mời cá vào nồi.", "Thủng nồi!"),
    g(75, "Trấn Nhạc Tông", "tho", 6, 21, "Nhạc Sơn Cuồng Nhân", "Không cần đệ tử. Một mình ta là đủ.", "Lần sau ta sẽ rủ thêm người."),
    g(60, "Thất Tinh Kiếm Phái", "kim", 5, 23, "Thất Tinh Kiếm Chủ", "Bảy sao cùng sáng, ngươi chạy đâu cho thoát.", "Sao rụng mất mấy ngôi."),
    g(48, "Bích Lạc Cung", "thuy", 3, 24, "Bích Lạc Cung Chủ", "Nghe nói đệ tử của ngươi đều có vảy. Thú vị.", "Rất thú vị. Ta nhận thua."),
    g(38, "Vạn Mộc Linh Cốc", "moc", 5, 25, "Mộc Linh Cốc Chủ", "Mỗi gốc cây ở đây đều là người của ta.", "Rừng vẫn đứng, chỉ mình ta đổ."),
    g(30, "Phần Thiên Giáo", "hoa", 1, 27, "Phần Thiên Giáo Chủ", "Ta đốt được cả trời, lẽ nào không đun cạn một cái ao?", "Cái ao này không có đáy."),
    g(24, "Địa Mạch Đường", "tho", 2, 28, "Địa Mạch Đường Chủ", "Đất không dời, ta không lùi.", "Ta lùi. Đất cũng dời."),
    g(19, "Thái Bạch Kiếm Lâu", "kim", 1, 30, "Thái Bạch Kiếm Tiên", "Kiếm của ta say rồi, không biết nương tay.", "Say thật rồi."),
    g(15, "Thương Lan Thủy Phủ", "thuy", 4, 31, "Thương Lan Phủ Quân", "Muôn dòng nước đều chảy về phủ ta. Cá của ngươi cũng vậy.", "Hóa ra ta mới là dòng nước chảy về phía ngươi."),
    g(12, "Thanh Đế Viện", "moc", 2, 33, "Thanh Đế", "Mùa xuân tới thì vạn vật phục tùng.", "Mùa xuân này thuộc về ngươi."),
    g(10, "Kim Ô Thần Điện", "hoa", 1, 34, "Kim Ô Điện Chủ", "Vào được tới mười hạng đầu à? Vậy ta dùng thật sức.", "Đó đúng là thật sức của ta."),
    g(9, "Bất Động Minh Sơn", "tho", 2, 35, "Minh Sơn Tôn Giả", "Ta ngồi đây ba trăm năm, chưa ai làm ta đứng dậy.", "Ta đứng dậy rồi. Mời ngồi."),
    g(8, "Vô Cực Kiếm Vực", "kim", 3, 36, "Kiếm Vực Chi Chủ", "Kiếm ra khỏi vỏ là nhìn thấy sống chết.", "Ta thấy sống. May quá."),
    g(7, "U Minh Hàn Uyên", "thuy", 4, 37, "Hàn Uyên Minh Chủ", "Dưới đáy vực không có ánh sáng, cũng không có đường về.", "Cá của ngươi tự phát sáng. Không công bằng."),
    g(6, "Vạn Cổ Thần Mộc", "moc", 6, 38, "Thần Mộc Lão Nhân", "Ta mọc ở đây từ trước khi có tấm bảng này.", "Tấm bảng này xứng đáng có tên ngươi."),
    g(5, "Chu Thiên Hỏa Vực", "hoa", 5, 40, "Hỏa Vực Nữ Đế", "Quỳ xuống, ta cho làm cá cảnh trong cung.", "Tông môn của ngươi còn thiếu người nhóm lửa không?"),
    g(4, "Hậu Thổ Hoàng Đình", "tho", 2, 41, "Hậu Thổ Nương Nương", "Muốn qua đây phải nhấc nổi cả mặt đất.", "Ngươi nhấc nổi thật."),
    g(3, "Thái Sơ Kiếm Tông", "kim", 1, 42, "Thái Sơ Kiếm Tổ", "Năm xưa sư phụ ngươi cũng đứng ở chỗ này, rồi quay về nuôi cá.", "Hắn không bỏ cuộc. Hắn về để chuẩn bị ngươi."),
    g(2, "Hải Thần Cung", "thuy", 4, 43, "Hải Thần", "Mọi loài cá trong thiên hạ đều là con dân của ta.", "Con dân của ta đã chọn ngươi."),
    g(1, "Vạn Cổ Thiên Tông", "", 7, 45, "Thiên Tông Chí Tôn", "Vạn năm nay, ghế này chỉ có một người ngồi.", "Ngồi đi. Nhớ cho cá ăn."),
];
pub const HANG0: u32 = 10000;
/// số lượt thủ ngôi mỗi ngày
pub const THU: u32 = 3;
pub fn hang_chu(h: u32) -> String { let s = h.to_string(); if s.len() > 3 { format!("{}.{}", &s[..s.len() - 3], &s[s.len() - 3..]) } else { s } }

/// đội của tông thứ i; x: hệ số sức mạnh thêm (thủ ngôi)
pub fn tb_foes(i: usize, x: f64) -> Vec<Unit> {
    let x = x * if i == 36 { 0.78 } else { 1.0 }; // tông đứng đầu có đủ năm hành, đánh hợp kích liên tục
    let s = &TONG[i]; let s_ = s; let (_, _, m, no, n) = DT[s.t]; let mau = ai_foes(s.c, 3); let ks = sp_keys(); let dau = s.h <= 10;
    (0..n).map(|j| {
        let mut f = mau[j % mau.len()].f.clone(); let b = &mau[0]; let chu = j == 0; f.k = ks[(i * 5 + j * 4 + 2) % ks.len()].into(); if let Some(q) = f.g.as_mut() { let s = sp(&f.k); q.h = vf(&s["h"]); q.t = vf(&s["t"]); q.d = vf(&s["d"]); q.p = vs(&s["p"]).into(); q.r = (s_rank(i) + if chu { 1 } else { 0 }).min(6); q.bd = String::new(); q.x = ["", "r", "", "k", "b", ""][(i + j) % 6].into(); let goc = match s_.le { "kim" => 44.0, "moc" => 128.0, "thuy" => 206.0, "hoa" => 6.0, "tho" => 28.0, _ => 282.0 }; let h = goc + hsh(i as f64, j as f64) * 44.0 - 22.0; q.hu = [h, h + 150.0]; }
        f.le = if s.le.is_empty() { LE_KEYS[(j * 2 + 3) % 5].into() } else { s.le.into() }; f.le2 = String::new(); f.id = format!("tb{}-{}", i, j); f.hh = HH[(i + j * 2) % 5].0.into(); f.ng = 0; f.gt = if (i * 3 + j) % 2 == 0 { 1 } else { 2 }; f.pn = "hung".into();
        f.n = if chu { s.chu.into() } else { ["", "Đại trưởng lão", "Chân truyền", "Hộ pháp"][j].into() }; if chu { f.cg = s.c.saturating_sub(1); }
        let v = if chu && n > 1 { if dau { [2.0, 1.32] } else { [1.6, 1.22] } } else { [1.0, 1.0] }; let mut u = unit(f, [b.max * m[0] * v[0] * x, b.atk * m[1] * v[1] * x, b.lin * m[2] * v[1] * x, b.spd * m[3]], true, chu); u.rg = no; u
    }).collect()
}
fn s_rank(i: usize) -> usize { i / 7 }

/// chiến lực cả đội của tông thứ i, tính một lần rồi nhớ
pub fn tb_cp(i: usize) -> f64 { static L: std::sync::OnceLock<Vec<f64>> = std::sync::OnceLock::new(); L.get_or_init(|| (0..TONG.len()).map(|i| tb_foes(i, 1.0).iter().map(cp_u).sum()).collect())[i] }

impl State {
    /// hạng hiện tại trên bảng
    pub fn hang(&self) -> u32 { if self.tb == 0 { HANG0 } else { TONG[(self.tb as usize - 1).min(36)].h } }
    pub fn nhat(&self) -> bool { self.tb as usize >= TONG.len() }
    /// danh vọng: mỗi tông đã thắng thêm 1% kinh nghiệm và linh thạch, giữ ngôi mỗi lần thêm 0,2% (tối đa 20%)
    pub fn danh(&self) -> f64 { 1.0 + 0.01 * self.tb as f64 + (0.002 * self.tbn as f64).min(0.20) }
    /// còn bao nhiêu lượt thủ ngôi hôm nay
    pub fn thu_con(&self) -> u32 { if self.tbd.d == crate::extras::today() { THU.saturating_sub(self.tbd.n) } else { THU } }
    /// chiến lực của đối thủ kế tiếp
    pub fn tb_doi_cp(&self) -> f64 { if self.nhat() { tb_cp(36) * (0.92 + 0.04 * self.tbn as f64) } else { tb_cp(self.tb as usize) } }
    /// đối thủ thủ ngôi: đổi theo số lần đã giữ
    pub fn thu_doi(&self) -> (usize, f64) { let i = 18 + ((self.tbn as usize * 7 + 5) % 18); (i, 1.0) }
    pub fn tb_doi(&self) -> Vec<Unit> {
        if !self.nhat() { return tb_foes(self.tb as usize, 1.0); }
        // kẻ thách ngôi: tông cũ quay lại, mạnh ngang hạng nhất rồi tăng 4% mỗi lần giữ được
        let (i, _) = self.thu_doi(); let mut u = tb_foes(i, 1.0); let k = tb_cp(36) / tb_cp(i) * (0.92 + 0.04 * self.tbn as f64); for v in u.iter_mut() { v.hp *= k; v.max = v.hp; v.hv = v.hp; v.atk *= k; v.lin *= k; } u
    }
    /// thắng một trận trên bảng; trả về lời mô tả phần thưởng
    pub fn tb_thang(&mut self) -> String {
        self.st_add("tb", 1.0);
        if self.nhat() { if self.tbd.d != crate::extras::today() { self.tbd = crate::final_::Evd { d: crate::extras::today(), n: 0 }; } self.tbd.n += 1; self.tbn += 1; let ng = (8 + self.tbn.min(32)) as f64; self.ngoc += ng; let t = 6; let v = (RT[t] * 30.0 * self.gain_x()).round(); self.add_l(v, GT[t]); self.ti += 1.0; return format!("{} ngọc, {} {}, 1 Thiên Ti", ng, fmt_num(v), CU[GT[t]]); }
        let i = self.tb as usize; let c = TONG[i].c; let t = ai_t(c); let g = GT[t]; let v = (RT[t] * 40.0 * self.gain_x()).round().max(1.0); self.add_l(v, g); self.tb += 1; let ng = if self.nhat() { 200.0 } else { 5.0 + (i / 2) as f64 }; self.ngoc += ng;
        self.ti += 2.0; let mut o = vec![format!("{} ngọc", ng), format!("{} {}", fmt_num(v), CU[g]), "2 Thiên Ti".to_string()]; if i % 3 == 2 && !self.nhat() { let e = mk_eq((t + 1).min(6)); o.push(format!("{} {}", EQN[e.i], rk_name(e.r))); self.bag.push(e); } if self.nhat() { self.de.insert("ngai".into(), 1); o.push("Ngai Đệ Nhất bày trong bể".into()); }
        for j in self.team_a() { let f = &mut self.fish[j]; let v = f.need() * 0.10; State::add_exp(f, v); f.tm += 2.0; } o.join(", ")
    }
}

impl App {
    pub fn tb_vao(&mut self) {
        self.st.cho_doi_an(); let team = self.st.team_a(); if team.is_empty() || (self.st.nhat() && self.st.thu_con() == 0) { return; } for &j in &team { let f = &mut self.st.fish[j]; f.hg = (f.hg - 4.0).max(10.0); }
        let fs: Vec<Fish> = team.iter().map(|&j| self.st.fish[j].clone()).collect(); let i = if self.st.nhat() { self.st.thu_doi().0 } else { self.st.tb as usize }; let mut b = Battle::with_foes(0, fs, self.st.tb_doi(), None); b.tb = Some(i); b.hkd = true;
        b.ban = Some((TONG[i].n.into(), rgb(0xffe08a), 2.4, if self.st.nhat() { "đến thách ngôi".into() } else { format!("hạng {}", hang_chu(TONG[i].h)) })); nhatky::tin(format!("Vào trận tông bảng {}", TONG[i].n)); self.bt = Some(b); self.open(Panel::Fight);
    }
    pub fn e_tb(&mut self, ui: &mut eg::Ui) {
        if self.st.nhat() && self.st.dau < 2 { self.dang_co(); return; } self.e_wallet(ui); let w = ui.available_width(); let nhat = self.st.nhat(); let cat = ui.clip_rect();
        // thẻ tông môn mình
        let (r, _) = ui.allocate_exact_size(eg::vec2(w, 96.0), eg::Sense::hover()); da::khoi(cat, r, da::VANG, rgb(0x5a4218), rgb(0x241a10)); let q = self.tb_dem; if cat.intersects(r) { let c = eg::pos2(r.min.x + 50.0, r.center().y); self.ov.push((cat.intersect(r.shrink(2.0)), Box::new(move |g: &Gfx, t: f32| { for j in 0..10 { let a = j as f32 * 0.628 + t * 0.16; g.fx_beam(vec2(c.x, c.y), vec2(c.x + a.cos() * 150.0, c.y + a.sin() * 150.0), 9.0, alpha(rgb(0xffd98a), 0.10), 1.0, 0.0); } g.fx_star(c.x, c.y, 82.0, alpha(rgb(0xffb84a), 0.5)); g.bt("f_tongbang", c.x, c.y, 74.0 + 2.0 * (t * 1.8).sin(), 1.0, 0.0); }))); }
        let hien = if q.0 > 0.0 { let k = (q.0 / 1.4).clamp(0.0, 1.0); let k = k * k; (self.st.hang() as f32 + (q.1 as f32 - self.st.hang() as f32) * k).round() as u32 } else { self.st.hang() }; let x = r.min.x + 104.0; let ten = self.st.ten_tong(); let tw = w - 104.0 - 46.0;
        da::vua(ui, x, r.min.y + 23.0, &ten, 18.0, C_GOLD, tw, 0.0); da::vua(ui, x, r.min.y + 48.0, &if nhat { "Đệ nhất thiên hạ".into() } else { format!("Hạng {} trong vạn tông", hang_chu(hien)) }, 15.5, C_INK, w - 114.0, 0.0); da::vua(ui, x, r.min.y + 73.0, &format!("Danh vọng: kinh nghiệm và linh thạch +{}%", format!("{:.1}", (self.st.danh() - 1.0) * 100.0).replace(".0", "").replace('.', ",")), 12.0, C_DIM, w - 112.0, 0.0);
        let b = eg::Rect::from_center_size(eg::pos2(r.max.x - 22.0, r.min.y + 22.0), eg::vec2(34.0, 34.0)); if da::nut_tai(ui, ui.id().with("doiten"), b, "", K::Xanh, true, Some("u_but")) { self.ask_open(AskK::Tong, "Đặt tên tông môn".into(), ten); return; }
        // đối thủ kế tiếp
        let team = self.st.team_a(); let con = self.st.thu_con(); let (i, fo) = if nhat { (self.st.thu_doi().0, self.st.tb_doi()) } else { (self.st.tb as usize, self.st.tb_doi()) }; let s = &TONG[i]; h2(ui, &if nhat { format!("Thủ ngôi lần {}", self.st.tbn + 1) } else { format!("Đối thủ kế tiếp: hạng {}", hang_chu(s.h)) });
        let mau = if s.le.is_empty() { rgb(0xffe08a) } else { hex(vs(&t_("LE")[s.le][1])) }; let (r, _) = ui.allocate_exact_size(eg::vec2(w, 208.0), eg::Sense::hover()); da::khoi(cat, r, da::THE, mix(mau, rgb(0x14202a), 0.74), rgb(0x0a1016));
        if cat.intersects(r) { let ds: Vec<(String, Look, crate::nguoi::Dang)> = fo.iter().map(|u| (u.f.k.clone(), look(&u.f), nguoi::dang(&u.f))).collect(); let o = r.min; self.ov.push((cat.intersect(r.shrink(2.0)), Box::new(move |g: &Gfx, t: f32| {
            let (cx, by) = (o.x + w / 2.0, o.y + 190.0); g.fx_star(cx, by - 90.0, 250.0, alpha(mau, 0.26)); for j in 0..7 { let a = -2.75 + j as f32 * 0.39 + (t * 0.2).sin() * 0.05; g.fx_beam(vec2(cx, by - 40.0), vec2(cx + a.cos() * 260.0, by - 40.0 + a.sin() * 260.0), 13.0, alpha(mau, 0.13), 1.0, 0.0); } g.fx_circle(cx, by + 2.0, 170.0, 0.16, alpha(mau, 0.6));
            let n = ds.len(); let xs: &[f32] = match n { 1 => &[0.0], 4 => &[0.0, -78.0, 78.0, -142.0], _ => &[0.0, -100.0, 100.0] }; for j in (0..n).rev() { let (k, lk, d) = &ds[j]; let z = if j == 0 { 53.0 } else { 40.0 }; let x = cx + xs[j.min(xs.len() - 1)] + if n == 4 { 30.0 } else { 0.0 }; g.ell(x, by, z * 0.8, z * 0.13, 0.0, Color::new(0.0, 0.0, 0.0, 0.45)); g.nguoi(k, lk, d, x, by - z * 1.18, z, if j == 1 || j == 3 { 1.0 } else { -1.0 }, t * 1.2 + j as f32 * 1.7, 0.0, if j == 0 { 1.0 } else { 0.86 }, 0.0); }
        }))); }
        da::de_chu(cat, s.n, r.min.x + 12.0, r.min.y + 19.0, 17.0, mix(mau, WHITE, 0.5), 0.0, None); da::de_chu(cat, s.chu, r.min.x + 12.0, r.min.y + 39.0, 12.5, rgb(0xa9bfc4), 0.0, None); let mut vx = r.max.x - 10.0; if s.le.is_empty() { vx -= da::vien_phai(ui, vx, r.min.y + 19.0, "Ngũ hành", mau) + 5.0; } else { vx -= da::vien_phai(ui, vx, r.min.y + 19.0, &format!("Hệ {}", vs(&t_("LE")[s.le][0])), mau) + 5.0; } da::vien_phai(ui, vx, r.min.y + 19.0, DT[s.t].0, rgb(0xe0b870));
        ui.label(RichText::new(format!("“{}”", if nhat { "Ngôi cao gió lớn. Nhường ghế đi." } else { s.l })).size(14.0).italics().color(C_INK)); note(ui, &format!("{}: {}", DT[s.t].0, DT[s.t].1)); if !s.le.is_empty() { let k = khac_he(s.le); note(ui, &format!("Toàn môn hệ {}. Mang cá hệ {} sẽ đánh mạnh hơn 30%.", vs(&t_("LE")[s.le][0]), vs(&t_("LE")[k][0]))); }
        let ta: f64 = team.iter().map(|&j| self.st.fish[j].cp()).sum(); let ho: f64 = fo.iter().map(cp_u).sum(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 40.0), eg::Sense::hover()); da::khoi(cat, r, da::THE, rgb(0x1f3f47), rgb(0x14292e)); da::hinh(cat, "f_lichluyen", r.center().x, r.center().y, 34.0, 1.0, 0.0); da::vua(ui, r.min.x + 12.0, r.min.y + 12.0, "Đội bạn", 11.0, C_DIM, 90.0, 0.0); da::vua(ui, r.min.x + 12.0, r.min.y + 27.0, &fmt_num(ta), 15.0, if ta >= ho { C_GREEN } else { C_RED }, w / 2.0 - 40.0, 0.0); da::vua(ui, r.max.x - 12.0, r.min.y + 12.0, "Đối thủ", 11.0, C_DIM, 90.0, 1.0); da::vua(ui, r.max.x - 12.0, r.min.y + 27.0, &fmt_num(ho), 15.0, C_INK, w / 2.0 - 40.0, 1.0);
        let lab = if team.is_empty() { "Chọn cá ra trận bên dưới".to_string() } else if nhat { if con > 0 { format!("Thủ ngôi, còn {} lượt", con) } else { "Hôm nay không còn ai dám đến".into() } } else { "Khiêu chiến".into() }; if wide_i(ui, "f_tongbang", &lab, !team.is_empty() && (!nhat || con > 0), true) { self.tb_vao(); return; }
        // bảng
        h2(ui, "Bảng xếp hạng"); let me = self.st.tb as usize; let mut dong: Vec<Option<usize>> = vec![]; let tren: Vec<usize> = (me..TONG.len()).rev().collect(); for (j, &k) in tren.iter().enumerate() { if j < 5 || k < me + 4 { dong.push(Some(k)); } else if j == 5 { dong.push(None); } }
        for d in &dong { match d { None => { let (r, _) = ui.allocate_exact_size(eg::vec2(w, 14.0), eg::Sense::hover()); for j in 0..3 { da::khoi(cat, eg::Rect::from_center_size(r.center() + eg::vec2((j as f32 - 1.0) * 12.0, 0.0), eg::vec2(5.0, 5.0)), da::DAY, rgb(0x5f8a92), rgb(0x5f8a92)); } } Some(k) => self.tb_dong(ui, *k, 0) } }
        let (r, _) = ui.allocate_exact_size(eg::vec2(w, 42.0), eg::Sense::hover()); da::khoi(cat, r, da::VANG, rgb(0x6d5524), rgb(0x3b2d14)); da::vua(ui, r.min.x + 38.0, r.center().y, &if nhat { "1".into() } else { hang_chu(self.st.hang()) }, 15.5, C_GOLD, 58.0, 0.5); da::vua(ui, r.min.x + 78.0, r.center().y, &self.st.ten_tong(), 15.0, C_INK, w - 150.0, 0.0); da::vua(ui, r.max.x - 12.0, r.center().y, "Bạn", 12.5, C_GOLD, 60.0, 1.0);
        for k in (0..me).rev().take(3) { self.tb_dong(ui, k, 1); }
        h2(ui, "Đội ra trận"); self.e_team(ui, |f| f.ill.is_empty() && f.hg >= 15.0 && f.bq == 0 && f.tk != "xa", |f| if f.bq > 0 { "Đang bế quan".into() } else if f.tk == "xa" { "Đang thám hiểm".into() } else { "Đói hoặc bệnh".into() }); khac_che(ui);
    }
    fn tb_dong(&self, ui: &mut eg::Ui, k: usize, thua: u8) {
        let s = &TONG[k]; let w = ui.available_width(); let cat = ui.clip_rect(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 36.0), eg::Sense::hover()); if !cat.intersects(r) { return; } let dau = s.h <= 3 && thua == 0; let m = [rgb(0xffd84a), rgb(0xd8e4ea), rgb(0xe0a068)][(s.h.max(1) as usize - 1).min(2)];
        da::khoi(cat, r, da::THE, if dau { mix(m, rgb(0x1a2a30), 0.78) } else { rgb(0x1b3940) }, rgb(0x122529)); da::vua(ui, r.min.x + 38.0, r.center().y, &if thua > 0 { "Bại".into() } else { hang_chu(s.h) }, 14.0, if thua > 0 { C_DIM } else if dau { da::e32(m) } else { C_INK }, 58.0, 0.5); if !s.le.is_empty() { da::hinh(cat, &format!("le_{}", s.le), r.min.x + 86.0, r.center().y, 21.0, if thua > 0 { 0.5 } else { 1.0 }, 0.0); } else { da::hinh(cat, "f_tongbang", r.min.x + 86.0, r.center().y, 24.0, 1.0, 0.0); }
        da::vua(ui, r.min.x + 102.0, r.center().y, s.n, 14.0, if thua > 0 { C_DIM } else { C_INK }, w - 200.0, 0.0); da::vua(ui, r.max.x - 12.0, r.center().y, &if k as u32 > self.st.tb + 3 && self.st.adm == 0 { cg_name(s.c).to_string() } else { fmt_num(tb_cp(k)) }, 12.0, C_DIM, 96.0, 1.0);
    }
}
fn t_(k: &str) -> &'static serde_json::Value { crate::data::t(k) }
/// hệ khắc hệ k
pub fn khac_he(k: &str) -> &'static str { LE_KEYS.iter().copied().find(|x| vs(&t_("LK")[*x]) == k).unwrap_or("thuy") }
