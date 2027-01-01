// Tuyệt kỹ: ai dùng được chiêu nào, lời tả, và luật chạy từng tác dụng trong trận: trạng thái trên người, phản ứng ngũ hành, hợp kích hai người.
// Bảng chiêu ở chieu_bang.rs, hình chiêu ở hinh.rs. Đòn đánh thường, tính sát thương và nhịp trận ở battle.rs.
use crate::battle::{Battle, Fx, Unit};
pub use crate::chieu_bang::{Hq, Kieu, Ng, Sk, SK};
use crate::deba::hh_name;
use crate::data::*;
use crate::fish::*;
use crate::vfx::Vk;
use macroquad::prelude::Color;

pub fn sk(k: &str) -> Option<&'static Sk> { SK.iter().find(|s| s.k == k) }
pub fn sk_name(k: &str) -> &'static str { sk(k).map_or("", |s| s.n) }
pub fn sk_el(k: &str) -> &'static str { sk(k).map_or("kim", |s| s.el) }
/// ngăn của chiêu: L linh căn, R cảnh giới, S bản mệnh, B huyết mạch, H nhân dạng, T hợp kích, Q của boss
pub fn sk_slot(k: &str) -> &'static str { sk(k).map_or("", |s| ngan(s.ng)) }
fn ngan(n: Ng) -> &'static str { match n { Ng::L(_) => "L", Ng::R(_) => "R", Ng::B(..) => "B", Ng::H(..) => "H", Ng::S(_) => "S", Ng::T(..) => "T", Ng::Q => "Q" } }
/// các ngăn, đúng thứ tự tung chiêu; ngăn S, B, H có thể để trống
pub const NGAN: [&str; 5] = ["L", "R", "S", "B", "H"];

pub fn sk_ok(f: &Fish, k: &str) -> bool {
    let Some(s) = sk(k) else { return false }; if f.sk_i == k { return true; }
    match s.ng {
        Ng::L(c) => (s.el == f.le || !f.le2.is_empty() && s.el == f.le2) && f.cg >= c, Ng::R(c) => f.cg >= c,
        Ng::B(l, c) => f.xan == 0 && f.hm.as_ref().map_or(false, |h| l.contains(&h.k.as_str()) && h.l >= c),
        Ng::H(v, c) => f.hh == v && f.cg >= c, Ng::S(l) => f.cg >= 1 && l.contains(&f.k.as_str()), _ => false,
    }
}
pub fn sk_all(slot: &str) -> Vec<&'static str> { SK.iter().filter(|s| ngan(s.ng) == slot).map(|s| s.k).collect() }
/// chiêu máy chọn khi người chơi chưa chọn: mở càng muộn càng mạnh, cùng hành với cá thì hơn một bậc
fn hop(f: &Fish, s: &Sk) -> i64 { let moc = match s.ng { Ng::L(c) | Ng::R(c) | Ng::B(_, c) | Ng::H(_, c) => c as i64 * 10, _ => 0 }; moc + if s.el == f.le { 85 } else if vs(&t("SINH")[&f.le]) == s.el { 40 } else { 0 } + if f.sk_i == s.k { 25 } else { 0 } }
/// những chiêu cá đang mang ra trận, đúng thứ tự tung
pub fn sk_set(f: &Fish) -> Vec<String> {
    let mut r: Vec<String> = vec![];
    for sl in NGAN {
        let chon = f.sk.get(sl); if sl != "L" && sl != "R" && chon.map_or(false, |k| k == "-") { continue; }
        let k = match chon.filter(|k| sk_slot(k) == sl && sk_ok(f, k)) { Some(k) => Some(k.clone()), None => SK.iter().filter(|s| ngan(s.ng) == sl && sk_ok(f, s.k)).max_by_key(|s| hop(f, s)).map(|s| s.k.to_string()) };
        if let Some(k) = k { r.push(k); }
    }
    if r.is_empty() { r.push(format!("{}1", f.le)); } r
}
/// hệ số uy lực theo nguồn
pub fn sk_pw(f: &Fish, k: &str) -> f64 {
    let Some(s) = sk(k) else { return 1.0 };
    match s.ng {
        Ng::L(c) => match c { 0..=3 => 1.0, 4..=9 => 1.15, 10..=13 => 1.35, 14..=18 => 1.5, 19..=27 => 1.8, _ => 2.1 }, Ng::R(c) => 1.0 + c as f64 / 30.0,
        Ng::B(_, c) => { let (tt, l) = f.hm.as_ref().map_or((0, 1), |h| (hx_tier(&h.k), h.l)); (1.0 + 0.15 * tt as f64) * (1.0 + 0.03 * l as f64) * if c > 1 { 1.1 } else { 1.0 } }
        Ng::H(_, c) => 1.1 + (f.cg.max(c) as f64) / 38.0, Ng::S(_) => 0.95 + 0.07 * vi(&t("SPT")[&f.k]) as f64 + f.cg as f64 / 42.0, Ng::T(..) | Ng::Q => 1.0 + f.cg as f64 / 45.0,
    }
}
fn pt(v: f64) -> String { format!("{}%", (v * 100.0).round()) }
fn gy(v: f64) -> String { format!("{:.1}", v).trim_end_matches(".0").replace('.', ",") + " giây" }
fn ta(q: &Hq) -> String {
    let u = |v: f64| format!("{} uy lực", pt(v));
    match *q {
        Hq::St(x) => format!("đánh một kẻ địch {}", u(x)), Hq::Aoe(x) => format!("đánh cả đội địch {}", u(x)), Hq::Mul(n, y) => format!("{} đòn ngẫu nhiên, mỗi đòn {}", n, u(y)), Hq::Exe(x) => format!("kẻ địch dưới 35% máu chịu thêm {}", pt(x - 1.0)),
        Hq::Lay(n, y) => format!("sét nhảy {} lần giữa các kẻ địch, lần đầu {}", n, u(y)), Hq::Xuyen(x) => format!("đánh một kẻ địch {}, xuyên qua khiên", u(x)), Hq::Lieu(x) => format!("đánh một kẻ địch {}, càng mất máu càng mạnh, tối đa gấp đôi", u(x)), Hq::Khien(x) => format!("nện cả đội địch bằng {} lượng khiên đang có", pt(x)),
        Hq::Kich(x) => format!("kích nổ lửa, độc và vết thương đang có trên địch, gây ngay {} phần sát thương còn lại", pt(x)), Hq::Dem(x, y) => format!("đánh cả đội địch {}, thêm {} với mỗi trạng thái xấu trên người nó", u(x), pt(y)), Hq::Dinh(p) => format!("chém mất {} máu hiện có của một kẻ địch, với boss thì có mức trần", pt(p)),
        Hq::Lien(x) => format!("cả đội cùng lao vào một mục tiêu, mỗi con đánh {} công", pt(x)), Hq::Te(p) => format!("đổi {} máu hiện có lấy sức mạnh", pt(p)), Hq::Tich(x) => format!("mỗi lần tung trong trận lại mạnh thêm {}, tối đa 5 lần", pt(x)), Hq::An(s, y) => format!("đặt ấn, {} sau nổ {} cộng 35% sát thương đã chịu trong lúc đó", gy(s), u(y)),
        Hq::Hoan(x) => format!("hạ được địch thì hồi {} nộ", x), Hq::Drain(x) => format!("hút máu cả đội địch {}, hồi lại một nửa", u(x)),
        Hq::Slow(x) => format!("làm chậm {}", gy(x)), Hq::Stun(x) => format!("gây choáng {}", gy(x)), Hq::Burn(x, y) => format!("đốt {}, tổng {}", gy(x), u(y)), Hq::Doc(n, y) => format!("hạ {} lớp độc, mỗi lớp {}", n, u(y)), Hq::Mau(n, y) => format!("gây chảy máu: {} lần ra đòn tới của địch, mỗi lần mất {}", n, u(y)),
        Hq::Bang(x) => format!("đóng băng {}, tuyệt kỹ kế tiếp đánh vỡ băng thêm 40%", gy(x)), Hq::Pha(x, y) => format!("địch chịu thêm {} sát thương trong {}", pt(y), gy(x)), Hq::Yeu(x, y) => format!("địch đánh yếu đi {} trong {}", pt(y), gy(x)), Hq::Cam(x) => format!("cấm tuyệt kỹ {}", gy(x)),
        Hq::Hutno(x) => format!("rút {} nộ của mỗi kẻ địch, chia một nửa cho đội mình", x), Hq::Giai => "xóa khiên và phép tốt của địch".into(),
        Hq::Heal(x) => format!("hồi máu cả đội {}", u(x)), Hq::Sh(x) => format!("khiên cả đội {}", u(x)), Hq::Buff(x, y) => format!("đội mình tăng {} công trong {}", pt(y), gy(x)), Hq::Rg(x) => format!("đồng đội được {} nộ", x), Hq::Rev(x) => format!("hồi sinh một đồng đội với {} máu", pt(x)),
        Hq::Phan(x, y) => format!("đội mình phản lại {} sát thương trong {}", pt(y), gy(x)), Hq::Ne(x, y) => format!("đội mình né {} đòn đánh trong {}", pt(y), gy(x)), Hq::Huyet(x, y) => format!("đội mình đánh trúng thì hồi {} sát thương gây ra trong {}", pt(y), gy(x)), Hq::Nhanh(x, y) => format!("đội mình nhanh thêm {} trong {}", pt(y), gy(x)),
        Hq::Tay => "xóa trạng thái xấu của đội mình".into(), Hq::Hoi(x, y) => format!("đội mình hồi dần {} trong {}", u(y), gy(x)), Hq::Khieu(x, y) => format!("chịu đòn thay cả đội trong {}, nhận ít hơn {} sát thương", gy(x), pt(y)), Hq::Bat(x) => format!("cả đội không thể gục trong {}", gy(x)),
        Hq::Anh(x, n, y) => format!("gọi {} phân thân trong {}, mỗi cái đánh theo bằng {} công", n, gy(x), pt(y)), Hq::Bao(x, y) => format!("đội mình thêm {} bạo kích trong {}", pt(y), gy(x)),
    }
}
pub fn sk_desc(k: &str) -> String { sk(k).map_or(String::new(), |s| cap1(&s.q.iter().map(ta).collect::<Vec<_>>().join("; "))) }
pub fn sk_req(k: &str) -> String {
    let Some(s) = sk(k) else { return String::new() };
    match s.ng {
        Ng::L(c) => format!("Linh căn {}{}", vs(&t("ELN")[s.el]), if c > 0 { format!(", từ {}", cg_name(c)) } else { String::new() }), Ng::R(c) => format!("Từ {}", cg_name(c)),
        Ng::B(l, c) => format!("Huyết mạch {}{}", l.iter().map(|b| hx(b).map_or(b.to_string(), |h| vs(&h[0]).to_string())).collect::<Vec<_>>().join(" hoặc "), if c > 1 { format!(" cấp {}", c) } else { String::new() }),
        Ng::H(v, c) => format!("Nhân dạng {}{}", hh_name(v), if c > 5 { format!(", từ {}", cg_name(c)) } else { String::new() }), Ng::S(l) => format!("Bản mệnh của {}", l.iter().map(|k| sp_name(k)).collect::<Vec<_>>().join(", ")),
        Ng::T(a, b) => if a == b { format!("Hai con cùng hệ {}", vs(&t("ELN")[a])) } else { format!("Một con hệ {}, một con hệ {}", vs(&t("ELN")[a]), vs(&t("ELN")[b])) }, Ng::Q => "Chiêu riêng của boss".into(),
    }
}
/// tranh dùng làm biểu tượng của chiêu, và màu nhân vào
pub fn hinh_bt(s: &Sk) -> (&'static str, Color) { (if !s.sp.is_empty() { s.sp } else if s.ki == Kieu::Phun { "lua" } else { "tia" }, if s.m != 0 { Color::from_hex(s.m) } else { Color::new(1.0, 1.0, 1.0, 1.0) }) }
/// chiêu hợp kích của hai hành
pub fn hk_cua(a: &str, b: &str) -> Option<&'static Sk> { SK.iter().find(|s| matches!(s.ng, Ng::T(x, y) if x == a && y == b || x == b && y == a)) }
/// chiêu của boss chương i (từ 0): chiêu riêng, rồi chiêu linh căn và cảnh giới hợp với nó
/// bộ chiêu của chủ vị diện j: chiêu riêng rồi tới chiêu linh căn, cảnh giới
pub fn chu_sk(j: usize, f: &Fish) -> Vec<String> { let mut r = vec![format!("v{}", j + 1)]; r.extend(sk_set(f).into_iter().filter(|k| matches!(sk_slot(k), "L" | "R"))); r }
pub fn trum_sk(i: usize, f: &Fish) -> Vec<String> { let mut r = vec![format!("q{}", i + 1)]; r.extend(sk_set(f).into_iter().filter(|k| matches!(sk_slot(k), "L" | "R"))); r }

// ---------------- trạng thái ----------------
/// ấn nổ chậm: còn mấy giây, sát thương gốc, đã tích thêm, hành
#[derive(Clone, Copy)] pub struct AnNo { pub t: f64, pub d: f64, pub tich: f64, pub el: &'static str }
/// trạng thái đang mang. Cặp (giây còn lại, độ mạnh)
#[derive(Clone, Default)]
pub struct Tt {
    pub doc: (u8, f64, f64), pub mau: (u8, f64), pub bang: f64, pub pha: (f64, f64), pub yeu: (f64, f64), pub cam: f64, pub an: Option<AnNo>,
    pub phan: (f64, f64), pub ne: (f64, f64), pub huyet: (f64, f64), pub nhanh: (f64, f64), pub hoi: (f64, f64), pub khieu: (f64, f64), pub bat: f64, pub anh: (f64, u8, f64), pub bao: (f64, f64),
    /// miễn trạng thái xấu, đã quen bị khống chế (lần sau ngắn hơn), vừa có phản ứng, số lần đã tích uy, đồng hồ hiện số
    pub mien: f64, pub khang: f64, pub pu: f64, pub tich: u8, pub so: f64, pub gop: f64,
}
impl Tt {
    fn xau(&self) -> usize { (self.doc.0 > 0) as usize + (self.mau.0 > 0) as usize + (self.bang > 0.0) as usize + (self.pha.0 > 0.0) as usize + (self.yeu.0 > 0.0) as usize + (self.cam > 0.0) as usize + self.an.is_some() as usize }
}
/// số trạng thái xấu trên người
pub fn so_xau(u: &Unit) -> usize { u.tt.xau() + (u.bn > 0.0) as usize + (u.slow > 0.0) as usize + (u.stun > 0.0) as usize }
/// để vẽ: biểu tượng, số hiện kèm, màu; trạng thái xấu trước
pub fn tt_ds(u: &Unit) -> Vec<(&'static str, u8, u32)> {
    const X: u32 = 0xff6a5a; const Y: u32 = 0x7fe0a0; let q = &u.tt; let mut o = vec![]; let mut f = |b: bool, k: &'static str, n: u8, c: u32| if b { o.push((k, n, c)); };
    f(u.bn > 0.0, "t_dot", 0, X); f(q.doc.0 > 0, "t_doc", q.doc.0, X); f(q.mau.0 > 0, "t_mau", q.mau.0, X); f(q.bang > 0.0, "t_bang", 0, X); f(u.stun > 0.0, "t_choang", 0, X); f(u.slow > 0.0, "t_cham", 0, X); f(q.pha.0 > 0.0, "t_pha", 0, X); f(q.yeu.0 > 0.0, "t_yeu", 0, X); f(q.cam > 0.0, "t_cam", 0, X); f(q.an.is_some(), "t_an", q.an.map_or(0, |a| a.t.ceil() as u8), X);
    f(u.bf > 0.0, "t_cong", 0, Y); f(q.phan.0 > 0.0, "t_phan", 0, Y); f(q.ne.0 > 0.0, "t_ne", 0, Y); f(q.huyet.0 > 0.0, "t_hut", 0, Y); f(q.nhanh.0 > 0.0, "t_nhanh", 0, Y); f(q.hoi.0 > 0.0, "t_hoi", 0, Y); f(q.khieu.0 > 0.0, "t_khieu", 0, Y); f(q.bat > 0.0, "t_bat", 0, Y); f(q.anh.0 > 0.0, "t_anh", q.anh.1, Y); f(q.bao.0 > 0.0, "t_bao", 0, Y); o
}
/// tên và tác dụng của từng trạng thái, cho trang hướng dẫn trận
pub const TT_TEN: [(&str, &str, &str); 20] = [
    ("t_dot", "Thiêu đốt", "Mất máu từng giây."), ("t_doc", "Trúng độc", "Mất máu từng giây, càng nhiều lớp càng đau, tối đa 8 lớp."), ("t_mau", "Chảy máu", "Mỗi lần ra đòn là mất máu."), ("t_bang", "Đóng băng", "Không làm được gì. Tuyệt kỹ đánh vào sẽ vỡ băng, đau thêm 40%."), ("t_choang", "Choáng", "Không làm được gì."), ("t_cham", "Chậm", "Ra đòn chậm gần một nửa."), ("t_pha", "Phá giáp", "Chịu thêm sát thương."), ("t_yeu", "Suy yếu", "Đánh nhẹ hơn."), ("t_cam", "Cấm chiêu", "Không tích được nộ, không tung được tuyệt kỹ."), ("t_an", "Ấn nổ", "Hết giờ thì nổ. Càng bị đánh trong lúc đó nổ càng to."),
    ("t_cong", "Tăng công", "Đánh đau hơn."), ("t_phan", "Phản đòn", "Trả lại một phần sát thương cho kẻ đánh."), ("t_ne", "Né", "Có lúc tránh hẳn được đòn. Tuyệt kỹ khó né bằng nửa đòn thường."), ("t_hut", "Hút máu", "Đánh trúng thì hồi máu."), ("t_nhanh", "Thần tốc", "Ra đòn nhanh hơn."), ("t_hoi", "Hồi dần", "Hồi máu từng giây."), ("t_khieu", "Khiêu khích", "Kẻ địch chỉ đánh vào nó."), ("t_bat", "Bất tử", "Máu không xuống dưới 1."), ("t_anh", "Phân thân", "Bóng đánh theo mỗi đòn thường."), ("t_bao", "Tụ thần", "Dễ ra bạo kích hơn."),
];
/// năm phản ứng ngũ hành: tên, hành của trạng thái, hành của tuyệt kỹ, tác dụng
pub const PU: [(&str, &str, &str, &str); 5] = [
    ("Độc Hỏa Bạo", "moc", "hoa", "Tuyệt kỹ Hỏa trúng kẻ đang nhiễm độc: độc nổ tung ngay một lúc"),
    ("Dung Nham Phá", "hoa", "tho", "Tuyệt kỹ Thổ trúng kẻ đang cháy: giáp chảy ra, chịu thêm 25% sát thương"),
    ("Kim Thạch Liệt", "tho", "kim", "Tuyệt kỹ Kim trúng kẻ đang choáng, bị cấm chiêu hoặc phá giáp: chắc chắn bạo kích"),
    ("Huyết Băng", "kim", "thuy", "Tuyệt kỹ Thủy trúng kẻ đang chảy máu: máu đông thành băng, đóng băng 1,2 giây"),
    ("Lôi Dẫn", "thuy", "moc", "Tuyệt kỹ Mộc trúng kẻ đang chậm hoặc đóng băng: sét lan sang cả đội địch"),
];
/// nộ hợp kích đầy ở mức này
pub const HK: f64 = 100.0;

impl Battle {
    pub fn chu_noi(&mut self, i: usize, s: &str, c: Color, z: f32) { if !self.nhin { return; } let (x, y) = (self.u[i].x, self.u[i].y); let dl = self.dl; let so = s.starts_with(|c: char| c == '+' || c == '-' || c.is_ascii_digit()); let mut y = y - if so { 62.0 } else { 88.0 } + dl * 40.0; for _ in 0..5 { if self.fx.iter().any(|f| f.t > 0.75 && (f.x - x).abs() < 34.0 && (f.y - y).abs() < 15.0) { y -= 17.0; } else { break; } } self.fx.push(Fx { x, y, s: s.into(), c, t: 1.0 + dl * 1.2, z }); }
    /// cộng nộ, trừ khi đang bị cấm chiêu
    pub fn them_no(&mut self, i: usize, v: f64) { let u = &mut self.u[i]; if u.tt.cam > 0.0 && v > 0.0 { return; } let v = if v > 0.0 { v * (1.0 + u.lv[2] / 100.0) } else { v }; u.rg = (u.rg + v).clamp(0.0, 100.0); }
    /// khống chế (choáng, băng, cấm chiêu): lần sau ngắn hơn lần trước, boss quen nhanh gấp rưỡi. Trả về số giây thật
    fn khong(&mut self, i: usize, t: f64) -> f64 { let u = &mut self.u[i]; if u.tt.mien > 0.0 { return 0.0; } let r = t / (1.0 + 0.8 * u.tt.khang) * (1.0 - (u.lv[4] / 100.0).min(0.6)); u.tt.khang += if u.boss { 1.5 } else { 1.0 }; r }
    /// ai đang khiêu khích thì phải đánh nó trước
    pub fn muc_khieu(&self, foe_a: bool) -> Option<usize> { (0..self.u.len()).find(|&i| self.u[i].foe != foe_a && self.u[i].hp > 0.0 && self.u[i].tt.khieu.0 > 0.0 && self.u[i].nuot <= 0.0) }
    /// chiêu sắp tung của một con. Máy tự đánh thì bỏ qua chiêu chỉ hồi máu khi cả đội còn khỏe, chiêu hồi sinh khi chưa ai gục
    pub fn chieu_ke(&self, a: usize, may: bool) -> usize {
        let u = &self.u[a]; let n = u.sks.len().max(1); if !may { return u.si % n; } let ta = self.phe(u.foe); let khoe = ta.iter().all(|&i| self.u[i].hp >= self.u[i].max * 0.9 && so_xau(&self.u[i]) == 0); if !khoe { return u.si % n; }
        for d in 0..n { let j = (u.si + d) % n; let Some(s) = u.sks.get(j).and_then(|k| sk(k)) else { continue }; if s.q.iter().any(|q| !matches!(q, Hq::Heal(_) | Hq::Hoi(..) | Hq::Tay | Hq::Rev(_))) { return j; } } u.si % n
    }
    pub fn phe(&self, foe: bool) -> Vec<usize> { (0..self.u.len()).filter(|&i| self.u[i].foe == foe && self.u[i].hp > 0.0).collect() }
    /// tung tuyệt kỹ kế tiếp của a
    pub fn skill(&mut self, a: usize) { self.chieu(a, false); }
    pub fn chieu(&mut self, a: usize, may: bool) {
        let j = self.chieu_ke(a, may); self.u[a].si = j + 1; self.u[a].rg = 0.0; self.u[a].an = 0.6; self.chay_mau(a); if self.u[a].hp <= 0.0 { return; }
        let k = self.u[a].sks.get(j).cloned().unwrap_or_default(); let Some(s) = sk(&k).or_else(|| sk(&format!("{}1", self.u[a].f.le))) else { return };
        let foe = self.u[a].foe; let sd = foe as usize; let mut v = (self.u[a].atk * 1.5 + self.u[a].lin * 1.4) * sk_pw(&self.u[a].f, s.k); let mut cb = String::new();
        // nối chuỗi tương sinh: chiêu trước sinh ra hành của chiêu này
        if !self.le[sd].is_empty() && vs(&t("SINH")[&self.le[sd]]) == s.el { self.ch[sd] = (self.ch[sd] + 1).min(3); v *= 1.0 + 0.25 * self.ch[sd] as f64; self.hk[sd] += 8.0; cb = format!("Tương sinh: {} sinh {}{}", vs(&t("ELN")[&self.le[sd]]), vs(&t("ELN")[s.el]), if self.ch[sd] > 1 { format!(" x{}", self.ch[sd]) } else { String::new() }); } else { self.ch[sd] = 0; }
        self.le[sd] = s.el.into(); self.hk[sd] = (self.hk[sd] + 13.0).min(HK); self.ban = Some((s.n.into(), hex(vs(&t("LE")[s.el][1])), 1.2, cb));
        let ct = if !foe { 0.8 } else if self.u[a].boss { 0.7 } else { 0.0 }; self.cut = (ct, ct.max(0.01), a); self.cut2 = None; if ct > 0.0 { self.snd.push("cast"); }
        self.thi_trien(a, s, v); if !foe { let p = self.pt_cua(a); if p.ch[2] { self.u[a].rg = 25.0; } if p.lap > 0.0 && r() < p.lap { self.u[a].rg = 100.0; self.chu_noi(a, "Đầy nộ lại", hex("#9fe0ff"), 1.4); } self.tn_chieu(a); }
    }
    /// một con còn sức hợp kích: chưa gục, không bị khống chế
    fn ranh(&self, i: usize) -> bool { let u = &self.u[i]; u.hp > 0.0 && u.stun <= 0.0 && u.tt.bang <= 0.0 && u.nuot <= 0.0 }
    /// cặp sắp hợp kích và chiêu của cặp đó. Ưu tiên tương sinh, rồi tương khắc, rồi đồng hành; mỗi lần đổi một cặp
    pub fn hk_doi(&self, foe: bool) -> Option<(usize, usize, &'static Sk)> {
        let l: Vec<usize> = (0..self.u.len()).filter(|&i| self.u[i].foe == foe && self.ranh(i)).collect(); let mut o: Vec<(i32, usize, usize, &'static Sk)> = vec![]; let sinh = t("SINH");
        for (x, &i) in l.iter().enumerate() { for &j in &l[x + 1..] { let (p, q) = (&self.u[i].f.le, &self.u[j].f.le); if let Some(s) = hk_cua(p, q) { let b = if p == q { 0 } else if vs(&sinh[p.as_str()]) == q || vs(&sinh[q.as_str()]) == p { 2 } else { 1 }; o.push((b, i, j, s)); } } }
        if o.is_empty() { return None; } o.sort_by(|a, b| b.0.cmp(&a.0)); let (_, i, j, s) = o[self.hkn[foe as usize] as usize % o.len()]; Some((i, j, s))
    }
    pub fn hk_san(&self, foe: bool) -> bool { self.end == 0 && self.cut.0 <= 0.0 && self.hk[foe as usize] >= HK && self.hk_doi(foe).is_some() }
    /// hai con cùng ra một chiêu
    pub fn hop_kich(&mut self, foe: bool) {
        if !self.hk_san(foe) { return; } let sd = foe as usize; let Some((i, j, s)) = self.hk_doi(foe) else { return }; self.hk[sd] = 0.0; self.hkn[sd] += 1; let suc = |u: &Unit| u.atk * 1.5 + u.lin * 1.4; let v = (suc(&self.u[i]) + suc(&self.u[j])) * sk_pw(&self.u[i].f, s.k).max(sk_pw(&self.u[j].f, s.k));
        // người cùng hành với chiêu đứng tên
        let (a, b) = if self.u[j].f.le == s.el { (j, i) } else { (i, j) }; self.u[a].an = 0.6; self.u[b].an = 0.6; self.le[sd] = s.el.into(); self.ban = Some((s.n.into(), hex(vs(&t("LE")[s.el][1])), 1.4, format!("Hợp kích: {} và {}", self.u[a].f.n, self.u[b].f.n))); self.cut = (1.1, 1.1, a); self.cut2 = Some(b); self.snd.push("cast"); self.snd.push("rare"); self.thi_trien(a, s, v);
    }
    /// chạy mọi tác dụng của một chiêu
    pub fn thi_trien(&mut self, a: usize, s: &'static Sk, v0: f64) {
        let foe = self.u[a].foe; let el = s.el; let mut v = v0; let exe = s.q.iter().find_map(|q| if let Hq::Exe(x) = q { Some(*x) } else { None }).unwrap_or(1.0); let lon = self.big; self.big = true; self.nhe = true; let t0 = self.dien(s, a); self.dl = t0;
        // những con vừa trúng đòn của chiêu này; trạng thái xấu chỉ bám vào chúng, chiêu không có đòn thì bám cả đội địch
        let mut trung: Vec<usize> = vec![]; let song0 = self.phe(!foe).len();
        for q in s.q {
            let es = self.phe(!foe); let al = self.phe(foe); let dich: Vec<usize> = if trung.is_empty() { es.clone() } else { trung.iter().copied().filter(|&i| self.u[i].hp > 0.0).collect() }; let yeu = || es.iter().copied().min_by(|&p, &q| self.u[p].hp.partial_cmp(&self.u[q].hp).unwrap()); let mot = self.muc_khieu(foe).or_else(yeu);
            match *q {
                Hq::St(x) | Hq::Xuyen(x) | Hq::Lieu(x) => if let Some(b) = mot { let thieu = 1.0 - (self.u[a].hp / self.u[a].max).clamp(0.0, 1.0); let k = if let Hq::Lieu(_) = q { 1.0 + thieu } else { 1.0 } * if self.u[b].hp < self.u[b].max * 0.35 { exe } else { 1.0 }; self.xk = matches!(q, Hq::Xuyen(_)); self.dl = t0; self.dmg(a, b, v * x * k, Some(el)); self.xk = false; trung = vec![b]; },
                Hq::Aoe(x) | Hq::Dem(x, _) => { self.dl = t0; for &b in &es { let k = if self.u[b].hp < self.u[b].max * 0.35 { exe } else { 1.0 } * if let Hq::Dem(_, y) = q { 1.0 + y * so_xau(&self.u[b]) as f64 } else { 1.0 }; self.dmg(a, b, v * x * k, Some(el)); self.dl += 0.06; } trung = es; }
                Hq::Mul(n, y) => { trung.clear(); self.dl = t0; for _ in 0..n { let l = self.phe(!foe); if l.is_empty() { break; } let b = any(&l); self.dmg(a, b, v * y, Some(el)); self.dl += 0.11; if !trung.contains(&b) { trung.push(b); } } }
                Hq::Lay(n, y) => { trung.clear(); let mut tr = usize::MAX; let mut k = 1.0; self.dl = t0; for _ in 0..n { let l = self.phe(!foe); if l.is_empty() { break; } let xa: Vec<usize> = l.iter().copied().filter(|&i| i != tr).collect(); let b = if xa.is_empty() { l[0] } else { any(&xa) }; let tu = if tr == usize::MAX { a } else { tr }; self.set_noi(tu, b); self.dmg(a, b, v * y * k, Some(el)); k *= if xa.is_empty() { 0.86 } else { 0.92 }; self.dl += 0.10; tr = b; if !trung.contains(&b) { trung.push(b); } } }
                Hq::Khien(x) => { let m = self.u[a].sh.max(v * 0.4) * x; self.dl = t0; for &b in &es { self.dmg(a, b, m, Some(el)); } trung = es; }
                Hq::Dinh(p) => if let Some(b) = es.iter().copied().max_by(|&p, &q| self.u[p].hp.partial_cmp(&self.u[q].hp).unwrap()) { let m = (self.u[b].hp * p).min(v * if self.u[b].boss { 1.8 } else { 3.0 }); self.dl = t0; self.dmg(a, b, m, Some(el)); trung = vec![b]; },
                Hq::Lien(x) => if let Some(b) = mot { let mut n = 0; for &i in &al { if !self.ranh(i) { continue; } self.u[i].an = 0.5; self.dl = t0 + 0.12 * n as f32; let m = self.u[i].atk * x * sk_pw(&self.u[a].f, s.k); self.dmg(i, b, m, None); n += 1; } trung = vec![b]; },
                Hq::Kich(x) => { self.dl = t0 + 0.18; for &b in &es { let m = self.rut_dot(b) * x; if m >= 1.0 { self.thang(b, m, hex("#ffb84a"), "Kích nổ "); self.vis(Vk::Ring, el, b, b, 0.7); } } }
                Hq::Drain(x) => { let mut sum = 0.0; self.dl = t0; for &b in &es { sum += self.dmg(a, b, v * x, Some(el)); self.dl += 0.06; } trung = es; if let Some(w) = al.iter().copied().min_by(|&p, &q| (self.u[p].hp / self.u[p].max).partial_cmp(&(self.u[q].hp / self.u[q].max)).unwrap()) { if sum > 0.0 { let h = (sum * 0.5).round(); self.u[w].hp = (self.u[w].hp + h).min(self.u[w].max); self.dl = 0.0; self.vis(Vk::Rg, el, a, w, 1.1); self.chu_noi(w, &format!("+{}", h), hex("#9fffb0"), 1.0); } } }
                Hq::Te(p) => { let u = &mut self.u[a]; let m = (u.hp * p).round(); u.hp = (u.hp - m).max(1.0); self.dl = 0.0; self.chu_noi(a, &format!("-{}", m), hex("#ff7a8a"), 1.0); }
                Hq::Tich(x) => { let n = self.u[a].tt.tich; v *= 1.0 + x * n as f64; self.u[a].tt.tich = (n + 1).min(5); if n > 0 { self.dl = 0.0; self.chu_noi(a, &format!("Tích uy x{}", n), hex("#ffe08a"), 1.0); } }
                Hq::Hoan(x) => if self.phe(!foe).len() < song0 { self.them_no(a, x); self.dl = 0.0; self.vis(Vk::Rg, el, a, a, 0.9); },
                Hq::Exe(_) => {}
                // ---- hại địch ----
                Hq::Slow(x) => for i in dich { if self.xau_duoc(i) { self.u[i].slow = self.u[i].slow.max(x); } },
                Hq::Stun(x) => for i in dich { let t = self.khong(i, x); if t > 0.0 { self.u[i].stun = self.u[i].stun.max(t); self.dl = t0; self.chu_noi(i, "Choáng", hex("#fff36a"), 1.0); } },
                Hq::Bang(x) => for i in dich { self.dong_bang(i, x); },
                Hq::Cam(x) => for i in dich { let t = self.khong(i, x); if t > 0.0 { self.u[i].tt.cam = self.u[i].tt.cam.max(t); self.dl = t0; self.chu_noi(i, "Cấm chiêu", hex("#ffd27a"), 1.0); } },
                Hq::Burn(x, y) => for i in dich { if self.xau_duoc(i) { let d = v * y / x; let u = &mut self.u[i]; u.bd = if u.bn > 0.0 { u.bd.max(d) } else { d }; u.bn = u.bn.max(x); } },
                Hq::Doc(n, y) => for i in dich { if self.xau_duoc(i) { let q = &mut self.u[i].tt.doc; q.2 = q.2.max(v * y / 6.0); q.0 = (q.0 + n).min(8); q.1 = 6.0; self.dl = t0; self.chu_noi(i, "Trúng độc", hex("#a8f07a"), 1.0); } },
                Hq::Mau(n, y) => for i in dich { if self.xau_duoc(i) { let q = &mut self.u[i].tt.mau; q.0 = q.0.max(n); q.1 = q.1.max(v * y); self.dl = t0; self.chu_noi(i, "Chảy máu", hex("#ff6a7a"), 1.0); } },
                Hq::Pha(x, y) => for i in dich { if self.xau_duoc(i) { let q = &mut self.u[i].tt.pha; *q = (q.0.max(x), q.1.max(y)); self.dl = t0; self.chu_noi(i, "Phá giáp", hex("#ffb07a"), 1.0); } },
                Hq::Yeu(x, y) => for i in dich { if self.xau_duoc(i) { let q = &mut self.u[i].tt.yeu; *q = (q.0.max(x), q.1.max(y)); self.dl = t0; self.chu_noi(i, "Suy yếu", hex("#c8a8ff"), 1.0); } },
                Hq::An(x, y) => for i in dich { if self.xau_duoc(i) { self.u[i].tt.an = Some(AnNo { t: x + t0 as f64, d: v * y, tich: 0.0, el }); } },
                Hq::Hutno(x) => { let mut n = 0.0; for i in dich { let m = self.u[i].rg.min(x); self.u[i].rg -= m; n += m; self.dl = 0.0; if m > 0.5 { self.vis(Vk::Rg, el, i, a, 0.9); } } let l = al.len().max(1) as f64; for i in al { self.them_no(i, n * 0.5 / l); } }
                Hq::Giai => { let mut co = false; for i in dich { let u = &mut self.u[i]; if u.sh > 0.0 || u.bf > 0.0 || u.tt.tot() { co = true; } u.sh = 0.0; u.gkh = 0.0; u.bf = 0.0; u.tt.xoa_tot(); if co { self.dl = t0; self.chu_noi(i, "Phá phép", hex("#e8d8ff"), 1.0); } } }
                // ---- giúp ta ----
                Hq::Heal(x) => for i in al { self.dl = 0.0; self.vis(Vk::Heal, el, a, i, 1.3); let h = (v * x * if !foe && self.pt.ch[1] { 1.5 } else { 1.0 }).round(); let u = &mut self.u[i]; u.hp = (u.hp + h).min(u.max); self.chu_noi(i, &format!("+{}", h), hex("#9fffb0"), 1.0); },
                Hq::Sh(x) => if !self.mt.nokh { for i in al { self.dl = 0.0; self.vis(Vk::Shield, el, a, i, 0.6); self.u[i].sh = self.u[i].sh.max(v * x); } },
                Hq::Buff(x, y) => for i in al { self.dl = 0.0; self.vis(Vk::Buff, "hoa", a, i, 1.0); let u = &mut self.u[i]; u.bm = if u.bf > 0.0 { u.bm.max(1.0 + y) } else { 1.0 + y }; u.bf = u.bf.max(x); },
                Hq::Rg(x) => for i in al { if i != a { self.dl = 0.0; self.vis(Vk::Rg, el, a, i, 0.9); self.them_no(i, x); } },
                Hq::Rev(x) => if let Some(d) = (0..self.u.len()).find(|&i| self.u[i].foe == foe && self.u[i].hp <= 0.0) { let u = &mut self.u[d]; u.hp = u.max * x; u.dd = false; u.rg = 0.0; u.die = 0.0; u.bn = 0.0; u.tt = Tt::default(); self.dl = 0.0; self.chu_noi(d, "Hồi sinh", hex("#ffe08a"), 1.0); self.vis(Vk::Rev, el, a, d, 1.4); },
                Hq::Phan(x, y) => for i in al { self.u[i].tt.phan = (x, y); }, Hq::Ne(x, y) => for i in al { self.u[i].tt.ne = (x, y); }, Hq::Huyet(x, y) => for i in al { self.u[i].tt.huyet = (x, y); }, Hq::Nhanh(x, y) => for i in al { self.u[i].tt.nhanh = (x, y); }, Hq::Bao(x, y) => for i in al { self.u[i].tt.bao = (x, y); },
                Hq::Hoi(x, y) => for i in al { let d = v * y / x; let q = &mut self.u[i].tt.hoi; *q = (x, if q.0 > 0.0 { q.1.max(d) } else { d }); self.dl = 0.0; self.vis(Vk::Heal, el, a, i, 1.1); },
                Hq::Tay => for i in al { let u = &mut self.u[i]; let co = so_xau(u) > 0; u.bn = 0.0; u.slow = 0.0; u.stun = 0.0; u.tt.xoa_xau(); u.tt.mien = 1.8; if co { self.dl = 0.0; self.chu_noi(i, "Thanh tẩy", hex("#c8f8ff"), 1.0); } },
                Hq::Khieu(x, y) => { self.u[a].tt.khieu = (x, y); self.dl = 0.0; self.chu_noi(a, "Khiêu khích", hex("#ffd98a"), 1.0); }
                Hq::Bat(x) => for i in al { self.u[i].tt.bat = self.u[i].tt.bat.max(x); }, Hq::Anh(x, n, y) => self.u[a].tt.anh = (x, n, y),
            }
        }
        self.dl = 0.0; self.big = lon; self.nhe = false;
    }
    /// còn miễn nhiễm thì trạng thái xấu không bám được
    fn xau_duoc(&self, i: usize) -> bool { self.u[i].tt.mien <= 0.0 }
    pub fn dong_bang(&mut self, i: usize, x: f64) { let t = self.khong(i, x); if t > 0.0 { self.u[i].tt.bang = self.u[i].tt.bang.max(t); self.chu_noi(i, "Đóng băng", hex("#a8e8ff"), 1.0); } }
    /// lấy hết sát thương còn lại của lửa, độc, vết thương trên người i
    fn rut_dot(&mut self, i: usize) -> f64 { let u = &mut self.u[i]; let m = if u.bn > 0.0 { u.bn * u.bd } else { 0.0 } + u.tt.doc.0 as f64 * u.tt.doc.1 * u.tt.doc.2 + u.tt.mau.0 as f64 * u.tt.mau.1; u.bn = 0.0; u.tt.doc = (0, 0.0, 0.0); u.tt.mau = (0, 0.0); m }
    /// mất máu thẳng, không qua khiên, né, ngũ hành (kích nổ, ấn, chảy máu, phản đòn)
    pub fn thang(&mut self, i: usize, m: f64, c: Color, dau: &str) {
        let m = m.round(); if m < 1.0 || self.u[i].hp <= 0.0 { return; } let dl = self.dl; let bat = self.u[i].tt.bat > 0.0; let u = &mut self.u[i]; if u.boss && u.foe { if let Some(g) = self.tg.as_mut() { *g += m.min(u.hp.max(0.0)); } } u.hp -= m; if bat { u.hp = u.hp.max(1.0); } u.hit = u.hit.max(0.2 + dl as f64);
        let z = if dau.is_empty() { 1.0 } else { 1.6 }; self.chu_noi(i, &format!("{}-{}", dau, m), c, z);
    }
    /// đang chảy máu mà cử động thì mất máu
    pub fn chay_mau(&mut self, i: usize) { let (n, d) = self.u[i].tt.mau; if n == 0 { return; } self.u[i].tt.mau.0 = n - 1; let o = self.dl; self.dl = 0.0; self.thang(i, d, hex("#ff6a7a"), ""); self.dl = o; }
    /// trạng thái trôi theo giờ, gọi một lần mỗi bước cho mỗi con còn sống
    pub fn tt_buoc(&mut self, i: usize, dt: f64) {
        let u = &mut self.u[i]; let q = &mut u.tt; let g = |v: &mut f64| *v = (*v - dt).max(0.0);
        for v in [&mut q.bang, &mut q.pha.0, &mut q.yeu.0, &mut q.cam, &mut q.phan.0, &mut q.ne.0, &mut q.huyet.0, &mut q.nhanh.0, &mut q.khieu.0, &mut q.bat, &mut q.anh.0, &mut q.bao.0, &mut q.mien, &mut q.pu] { g(v); } q.khang = (q.khang - dt * 0.12).max(0.0);
        if q.pha.0 <= 0.0 { q.pha.1 = 0.0; } if q.yeu.0 <= 0.0 { q.yeu.1 = 0.0; }
        let mut m = 0.0; if q.doc.0 > 0 { m += q.doc.0 as f64 * q.doc.2 * dt; q.doc.1 -= dt; if q.doc.1 <= 0.0 { q.doc = (0, 0.0, 0.0); } } let h = if q.hoi.0 > 0.0 { q.hoi.0 -= dt; q.hoi.1 * dt } else { 0.0 };
        q.gop += m - h; q.so += dt; let bat = q.bat > 0.0; if u.boss && u.foe && m > 0.0 { if let Some(g) = self.tg.as_mut() { *g += m.min(u.hp.max(0.0)); } } u.hp = (u.hp - m + h).min(u.max); if bat { u.hp = u.hp.max(1.0); }
        if q.so >= 1.0 { q.so = 0.0; let v = q.gop.round(); q.gop = 0.0; if v >= 1.0 { self.chu_noi(i, &format!("-{}", v), hex("#a8f07a"), 1.0); } else if v <= -1.0 { self.chu_noi(i, &format!("+{}", -v), hex("#9fffb0"), 1.0); } }
        // ấn hết giờ thì nổ
        if let Some(mut n) = self.u[i].tt.an { n.t -= dt; if n.t > 0.0 { self.u[i].tt.an = Some(n); } else { self.u[i].tt.an = None; self.dl = 0.0; self.thang(i, n.d + n.tich, hex("#ffb84a"), "Ấn nổ "); self.vis(Vk::Ring, n.el, i, i, 0.8); let lon = self.big; self.big = true; self.vis(Vk::Hit, n.el, i, i, 0.7); self.big = lon; self.shake = self.shake.max(0.32); self.snd.push(["kim", "loi", "thuy", "hoa", "tho"][crate::vfx::el_i(n.el) as usize]); } }
    }
    /// phản ứng ngũ hành khi tuyệt kỹ hành `el` trúng kẻ đang mang trạng thái của hành sinh ra nó. Trả về (nhân sát thương, chắc chắn bạo kích, có lan sét không)
    pub fn phan_ung(&mut self, a: usize, b: usize, el: &str) -> (bool, bool) {
        let u = &self.u[b]; if u.tt.pu > 0.0 { return (false, false); } let q = &u.tt;
        let j = match el { "hoa" if q.doc.0 > 0 => 0, "tho" if u.bn > 0.0 => 1, "kim" if u.stun > 0.0 || q.cam > 0.0 || q.pha.0 > 0.0 => 2, "thuy" if q.mau.0 > 0 => 3, "moc" if u.slow > 0.0 || q.bang > 0.0 => 4, _ => return (false, false) };
        self.u[b].tt.pu = 1.6; let sd = self.u[a].foe as usize; self.hk[sd] = (self.hk[sd] + 7.0).min(HK); self.pun[j] += 1; let c = hex(vs(&t("LE")[PU[j].2][1])); let o = self.dl; self.chu_noi(b, PU[j].0, c, 1.6); self.phan_hinh(j, b);
        match j { 0 => { let d = self.u[b].tt.doc; self.u[b].tt.doc = (0, 0.0, 0.0); self.thang(b, d.0 as f64 * d.1 * d.2 * 1.35, hex("#c8f05a"), ""); } 1 => { let q = &mut self.u[b].tt.pha; *q = (q.0.max(5.0), q.1.max(0.25)); } 3 => { self.u[b].tt.mau = (0, 0.0); self.dong_bang(b, 1.2); } _ => {} }
        self.dl = o; (j == 2, j == 4)
    }
}
impl Tt {
    fn tot(&self) -> bool { self.phan.0 > 0.0 || self.ne.0 > 0.0 || self.huyet.0 > 0.0 || self.nhanh.0 > 0.0 || self.hoi.0 > 0.0 || self.khieu.0 > 0.0 || self.bat > 0.0 || self.anh.0 > 0.0 || self.bao.0 > 0.0 }
    fn xoa_tot(&mut self) { self.phan.0 = 0.0; self.ne.0 = 0.0; self.huyet.0 = 0.0; self.nhanh.0 = 0.0; self.hoi.0 = 0.0; self.khieu.0 = 0.0; self.bat = 0.0; self.anh.0 = 0.0; self.bao.0 = 0.0; }
    pub fn xoa_xau(&mut self) { self.doc = (0, 0.0, 0.0); self.mau = (0, 0.0); self.bang = 0.0; self.pha = (0.0, 0.0); self.yeu = (0.0, 0.0); self.cam = 0.0; self.an = None; }
}
#[cfg(test)]
mod thu {
    use super::*;
    use crate::battle::*;
    fn ca(k: &str, le: &str, cg: u32) -> Fish { let mut f = Fish::new(k); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.le = le.into(); f.s = vec![50.0; 6]; f.id = format!("{}{}", k, le); f }
    fn tran(cg: u32) -> Battle { let doi: Vec<Fish> = [("koi", "kim"), ("rong", "moc"), ("vang", "thuy")].iter().map(|(k, l)| ca(k, l, cg)).collect(); let dich: Vec<Unit> = [("map", "hoa"), ("noc", "tho"), ("he", "kim")].iter().map(|(k, l)| { let f = ca(k, l, cg); let b = f.bst(); unit(f, [b[0] * 6.0, b[1] * 0.4, b[2] * 0.4, b[3]], true, false) }).collect(); Battle::with_foes(0, doi, dich, None) }
    #[test]
    fn bang_chieu_du() { // mã và tên không trùng, loài nào cũng có đúng một chiêu bản mệnh, đủ mười lăm cặp hợp kích, đủ chiêu cho 25 boss
        let mut k: Vec<&str> = SK.iter().map(|s| s.k).collect(); let mut n: Vec<&str> = SK.iter().map(|s| s.n).collect(); let l = SK.len(); k.sort(); k.dedup(); n.sort(); n.dedup(); assert_eq!((k.len(), n.len()), (l, l));
        for sp_ in sp_keys() { let c = SK.iter().filter(|s| matches!(s.ng, Ng::S(l) if l.contains(&sp_))).count(); assert_eq!(c, 1, "loài {}", sp_); } for s in SK.iter() { if let Ng::S(l) = s.ng { for k in l { assert!(sp_keys().contains(k), "không có loài {}", k); } } if let Ng::B(l, _) = s.ng { for k in l { assert!(hx(k).is_some(), "không có huyết mạch {}", k); } } }
        for h in t("HX").as_object().unwrap().keys() { assert!(SK.iter().any(|s| matches!(s.ng, Ng::B(l, 1) if l.contains(&h.as_str()))), "huyết mạch {} chưa có chiêu", h); }
        for a in LE_KEYS { for b in LE_KEYS { assert!(hk_cua(a, b).is_some(), "{} {}", a, b); } } for i in 1..=25 { assert!(sk(&format!("q{}", i)).is_some()); } for i in 1..=10 { assert!(sk(&format!("v{}", i)).is_some()); } for h in crate::deba::HH.iter() { assert_eq!(SK.iter().filter(|s| matches!(s.ng, Ng::H(v, _) if v == h.0)).count(), 2); }
    }
    #[test]
    fn moi_chieu_deu_chay() { // chiêu nào cũng tung được, máu không vượt mức, không sinh số vô lý
        macroquad::rand::srand(3); for s in SK.iter() { let mut b = tran(20); b.u[0].hp *= 0.5; b.u[2].hp = 0.0; b.u[3].tt.doc = (3, 4.0, 1.0); b.u[3].tt.mau = (3, 2.0); b.u[3].bn = 3.0; b.u[3].bd = 2.0; let m0: f64 = b.u.iter().filter(|u| u.foe).map(|u| u.hp).sum(); for u in b.u.iter_mut().filter(|u| !u.foe) { u.sks = vec![s.k.into()]; } b.skill(0); assert_eq!(b.ban.as_ref().map(|x| x.0.as_str()), Some(s.n));
            for _ in 0..240 { b.cut.0 = 0.0; b.step(0.05, true); for u in &b.u { assert!(u.hp.is_finite() && u.hp <= u.max * 1.0001 && u.rg.is_finite() && u.rg <= 100.0, "{}", s.k); } } let m1: f64 = b.u.iter().filter(|u| u.foe).map(|u| u.hp.max(0.0)).sum(); assert!(m1 < m0, "{}", s.k); }
    }
    #[test]
    fn trang_thai_dung_luat() {
        let mut b = tran(20); for u in b.u.iter_mut() { u.cd = 1e9; u.rg = 0.0; }
        // đóng băng thì đứng yên, tuyệt kỹ đánh vào là vỡ
        b.dong_bang(3, 1.4); assert!(b.u[3].tt.bang > 1.3); b.big = true; b.dmg(0, 3, 10.0, Some("hoa")); b.big = false; assert_eq!(b.u[3].tt.bang, 0.0);
        // khống chế nhiều lần thì ngắn dần
        let t: Vec<f64> = (0..3).map(|_| b.khong(4, 2.0)).collect(); assert!(t[0] == 2.0 && t[1] < 1.2 && t[2] < 0.8, "{:?}", t);
        // cấm chiêu thì không tích nộ
        b.u[1].tt.cam = 2.0; b.them_no(1, 30.0); assert_eq!(b.u[1].rg, 0.0);
        // bất tử giữ một máu, hết giờ mới gục được
        b.u[1].tt.bat = 1.0; for _ in 0..40 { b.dmg(3, 1, 1e9, None); } assert_eq!(b.u[1].hp, 1.0); b.u[1].tt.bat = 0.0; b.u[1].tt.ne = (0.0, 0.0); for _ in 0..40 { b.dmg(3, 1, 1e9, None); } assert!(b.u[1].hp <= 0.0);
        // khiêu khích: đòn thường của địch dồn vào một con
        let mut b = tran(20); b.u[2].tt.khieu = (99.0, 0.5); b.u[2].tt.bat = 99.0; for u in b.u.iter_mut() { u.rg = -1e9; if !u.foe { u.cd = 1e9; } } for _ in 0..60 { b.step(0.05, true); } assert!(b.u[0].hp == b.u[0].max && b.u[1].hp == b.u[1].max && b.u[2].hp < b.u[2].max);
        // độc hết lớp thì thôi, chảy máu theo số lần ra đòn
        let mut b = tran(20); for u in b.u.iter_mut() { u.cd = 1e9; } b.u[3].tt.doc = (4, 2.0, 10.0); let h = b.u[3].hp; for _ in 0..80 { b.step(0.05, false); } assert!((h - b.u[3].hp - 80.0).abs() < 4.0, "{}", h - b.u[3].hp); assert_eq!(b.u[3].tt.doc.0, 0); b.u[3].tt.mau = (2, 7.0); let h = b.u[3].hp; for _ in 0..4 { b.chay_mau(3); } assert!((h - b.u[3].hp - 14.0).abs() < 0.1);
        // ấn nổ sau đúng số giây, cộng phần đã tích
        let mut b = tran(20); for u in b.u.iter_mut() { u.cd = 1e9; } b.u[4].tt.an = Some(AnNo { t: 1.0, d: 20.0, tich: 5.0, el: "hoa" }); let h = b.u[4].hp; for _ in 0..10 { b.step(0.05, false); } assert_eq!(b.u[4].hp, h); for _ in 0..14 { b.step(0.05, false); } assert_eq!(b.u[4].hp, h - 25.0);
    }
    #[test]
    fn phan_ung_ngu_hanh() {
        let dat: [fn(&mut Unit); 5] = [|u| u.tt.doc = (4, 5.0, 3.0), |u| { u.bn = 5.0; u.bd = 1.0 }, |u| u.stun = 2.0, |u| u.tt.mau = (3, 2.0), |u| u.slow = 3.0];
        for j in 0..5 { let mut b = tran(20); for u in b.u.iter_mut() { u.cd = 1e9; } dat[j](&mut b.u[3]); let h: Vec<f64> = b.u.iter().map(|u| u.hp).collect(); b.big = true; b.dmg(0, 3, 20.0, Some(PU[j].2)); b.big = false; assert_eq!(b.pun[j], 1, "{}", PU[j].0);
            match j { 0 => assert!(b.u[3].tt.doc.0 == 0 && h[3] - b.u[3].hp > 60.0), 1 => assert!(b.u[3].tt.pha.1 >= 0.25), 3 => assert!(b.u[3].tt.bang > 1.0 && b.u[3].tt.mau.0 == 0), 4 => assert!(b.u[4].hp < h[4] && b.u[5].hp < h[5]), _ => {} }
            // vừa nổ xong thì chưa nổ lại ngay
            b.big = true; dat[j](&mut b.u[3]); b.dmg(0, 3, 20.0, Some(PU[j].2)); b.big = false; assert_eq!(b.pun[j], 1); }
    }
    #[test]
    fn hop_kich_va_ngan() {
        macroquad::rand::srand(11); let mut b = tran(20); assert!(!b.hk_san(false)); b.hk[0] = HK; assert!(b.hk_san(false)); let (i, j, s) = b.hk_doi(false).unwrap(); assert!(i != j && matches!(s.ng, Ng::T(..))); let m0: f64 = b.u.iter().filter(|u| u.foe).map(|u| u.hp).sum(); b.hop_kich(false); assert!(b.hk[0] < 60.0 && b.hkn[0] == 1 && b.cut2.is_some()); let m1: f64 = b.u.iter().filter(|u| u.foe).map(|u| u.hp).sum(); assert!(m1 < m0);
        // còn một con thì không hợp kích được
        b.cut.0 = 0.0; b.hk[0] = HK; b.u[1].hp = 0.0; b.u[2].hp = 0.0; assert!(!b.hk_san(false));
        // ngăn chiêu: đủ năm ngăn, tắt được bản mệnh, chiêu chọn sai thì bỏ qua
        let mut f = ca("map", "kim", 20); f.hm = Some(Hm { k: "ho".into(), l: 9 }); f.hh = "sat".into(); let l = sk_set(&f); assert_eq!(l.iter().map(|k| sk_slot(k)).collect::<Vec<_>>(), ["L", "R", "S", "B", "H"]); assert_eq!(l[0], "kim3"); assert_eq!(l[3], "b37"); f.sk.insert("S".into(), "-".into()); assert_eq!(sk_set(&f).len(), 4); f.sk.insert("B".into(), "b10".into()); assert!(sk_set(&f).contains(&"b10".to_string())); f.sk.insert("R".into(), "r45".into()); assert!(!sk_set(&f).contains(&"r45".to_string()));
        assert_eq!(sk_set(&ca("koi", "hoa", 0)), vec!["hoa1".to_string()]);
    }
}
