// Sáu cửa bí cảnh, năm độ khó, kiếp ấn và mảnh bộ. Luật đi đường ở bicanh.rs, trang ở bicanh_ve.rs.
// Sức địch cố định theo vùng và độ khó, không bao giờ chạy theo đội: chiến lực ghi trên thẻ là mốc thật để luyện tới.
use super::*;
use crate::bicanh::{Bi, Lp, DK};
use crate::chuong::{CH, SO};
use crate::luat::Luat;

pub struct Loai { pub t: &'static str, pub bi: &'static str, /** cửa này khác gì */ pub m: &'static str, /** quà chính */ pub q: &'static str }
const fn lo(t: &'static str, bi: &'static str, m: &'static str, q: &'static str) -> Loai { Loai { t, bi, m, q } }
pub const DI: usize = 0; pub const BINH: usize = 1; pub const TINH: usize = 2; pub const DUOC: usize = 3; pub const THU: usize = 4; pub const BAO: usize = 5;
pub const LO: [Loai; 6] = [
    lo("Di Tích", "f_bicanh", "Đủ mọi loại ô. Vượt độ khó nào ở đây thì các cửa khác mở độ khó đó.", "Di vật, mỗi độ khó thêm một sao"),
    lo("Binh Khố", "eq01", "Tinh anh đông gấp đôi, lính canh vào trận đã có khiên bằng 25% máu.", "Trang bị, hay ra đồ bộ"),
    lo("Tinh Mạch", "khoang4", "Nhiều rương. Linh khí dày, hai bên đều thêm 15% bạo kích.", "Tinh hoa để lên cấp trang bị"),
    lo("Dược Cốc", "thao4", "Suối hồi gấp rưỡi, nhưng chướng khí rút 0,8% máu mỗi giây của cả hai bên.", "Vật liệu hiếm, vật hộ kiếp"),
    lo("Thú Sào", "f_thuyquan", "Thú đi bầy đông hơn. Một con gục thì cả bầy còn lại mạnh thêm 12%.", "Mảnh của bộ hôm nay, ghép ra đồ bộ"),
    lo("Chí Bảo Điện", "dq0", "Tinh anh canh kín đường, ra đòn nhanh hơn 10%. Mở một lần mỗi ngày, từ độ khó Khó.", "Mảnh chí bảo độc bản"),
];
/// số kiếp ấn theo độ khó
pub const AN: [usize; 5] = [0, 0, 1, 2, 3];
/// điều riêng của từng độ khó, ghi trên trang
pub const DKM: [&str; 5] = ["Để làm quen với vùng này", "Đúng sức của vùng", "Đội vừa sức vẫn dễ gục giữa đường", "Quà hơn một phẩm, không quét nhanh được", "Trấn thủ có hộ vệ, suối yếu và không gọi dậy con đã gục"];
/// độ khó cao nhất còn quét nhanh được
pub const QUET_D: usize = 2;
/// kiếp ấn của một cửa: cố định theo vùng, cửa, độ khó; độ khó cao giữ ấn của độ khó thấp rồi thêm ấn mới
pub fn kiep_an(i: usize, k: usize, d: usize) -> Vec<Luat> {
    use Luat::*; let co = CH[i].l; let mut l: Vec<Luat> = [Giap, Doc, Han, Loi, Cuong, Hoi, Phan, Ao, Nuot, Goi].into_iter().filter(|x| !co.contains(x)).collect(); let mut r = crate::bicanh::Rn((i * 6 + k) as u64 * 7907 + 5); let mut o = vec![];
    while o.len() < AN[d.min(4)] && !l.is_empty() { let j = r.duoi(l.len()); let x = l.remove(j); if (x == Hoi && o.contains(&Ao)) || (x == Ao && o.contains(&Hoi)) { continue; } o.push(x); } o
}
pub fn so_ngay() -> i64 { ((now_ms() / 1000.0) as i64 + 7 * 3600).div_euclid(86400) }
/// bộ rơi mảnh ở Thú Sào vùng i hôm nay: mỗi ngày dời một bộ, tám vùng liền nhau luôn đủ tám bộ
pub fn bo_ngay(i: usize) -> usize { ((i as i64 + so_ngay()).rem_euclid(8) + 1) as usize }

/// mảnh bộ một chuyến vừa sức ở độ khó Thường, theo bậc của vùng
pub const BS: [f64; 7] = [6.0, 8.0, 10.0, 14.0, 19.0, 26.0, 36.0];
/// mảnh cần để ghép một món bộ theo phẩm; bộ bắt đầu từ Thánh phẩm
pub const GHEP: [i64; 7] = [0, 0, 30, 42, 58, 80, 110];
/// mảnh chí bảo khi qua Chí Bảo Điện
pub const CB: [i64; 5] = [0, 0, 4, 7, 12];

/// luật đường đi của từng cửa và độ khó, chồng lên luật vùng
pub fn sua_luat(mut l: Lp, k: usize, d: usize) -> Lp {
    match k { BINH => l.tinh *= 2.4, TINH => { l.ruong *= 2.6; l.la *= 0.4; } DUOC => { l.suoi *= 1.5; l.la *= 0.7; } THU => { l.dong = true; l.la *= 0.4; } BAO => { l.tinh *= 4.0; l.ruong *= 0.5; } _ => {} }
    if d >= 4 { l.song = false; if l.suoi < 5.0 { l.suoi *= 0.6; } } l
}
impl State {
    /// số độ khó đã qua ở một cửa của vùng i
    pub fn bi_qua(&self, i: usize, k: usize) -> u8 { if k == DI { self.dv_sao(i) } else { self.blo.get(k - 1).and_then(|l| l.get(i)).copied().unwrap_or(0) } }
    pub fn bi_ghi(&mut self, i: usize, k: usize, s: u8) { if k == DI { return; } if self.blo.len() < 5 { self.blo.resize(5, vec![]); } let l = &mut self.blo[k - 1]; if l.len() < SO { l.resize(SO, 0); } l[i] = l[i].max(s); }
    /// vì sao chưa vào được; None là vào được
    pub fn bi_khoa(&self, i: usize, k: usize, d: usize) -> Option<String> {
        if !self.bi_mo(i) { return Some("Chưa tới vùng này".into()); } let s = self.dv_sao(i) as usize;
        if k == DI { return if d <= s { None } else { Some(format!("Qua {} ở Di Tích trước", DK[d - 1].0)) }; }
        if k == BAO && d < 2 { return Some("Chí Bảo Điện mở từ độ khó Khó".into()); } if d >= s { return Some(format!("Qua {} ở Di Tích trước", DK[d].0)); }
        if k == BAO && self.cbn == so_ngay() { return Some("Hôm nay đã vào Chí Bảo Điện rồi".into()); } None
    }
    /// phẩm cao nhất ghép được: hơn bậc của vùng đang đi một phẩm
    pub fn bo_hang(&self) -> usize { (hunt::m_t(self.chi()) + 1).clamp(2, 6) }
    pub fn bo_manh(&self, b: usize) -> i64 { self.manh.get(&format!("b{b}")).copied().unwrap_or(0) }
    pub fn bo_them(&mut self, b: usize, n: i64) { *self.manh.entry(format!("b{b}")).or_insert(0) += n; }
    /// ghép một món của bộ, tự chọn ô
    pub fn bo_ghep(&mut self, b: usize, o: usize, r: usize) -> Option<Equip> {
        if !(1..=8).contains(&b) || o > 5 || !(2..=self.bo_hang()).contains(&r) || self.bo_manh(b) < GHEP[r] { return None; } self.bo_them(b, -GHEP[r]); let mut e = crate::bo::moi(o, r, 0.5 + 0.5 * r_(), 0.0); e.b = b as u8; self.bag.push(e.clone()); self.st_add("boghep", 1.0); Some(e)
    }
    /// bản cũ có ba độ khó Thường, Khó, Hiểm: nay là độ khó thứ hai, thứ ba
    pub fn bi_chuan(&mut self) { if self.bi5 { return; } self.bi5 = true; for s in self.dvt.iter_mut() { if *s > 0 { *s = (*s + 1).min(3); } } if let Some(b) = self.bi.as_mut() { b.d = (b.d + 1).min(2); } }
}
fn r_() -> f64 { r() }
impl Bi {
    pub fn an(&self) -> Vec<Luat> { kiep_an(self.i, self.k, self.d) }
    /// phẩm của trang bị rơi ra: từ Thường trở lên không còn đồ Phàm, từ Ác mộng hơn vùng một phẩm
    pub fn hang(&mut self) -> usize { let t = hunt::m_t(self.i); let c = match self.d { 0 | 1 => 0, 2 => (self.rn.f() < 0.30) as usize, 3 => 1, _ => 1 + (self.rn.f() < 0.35) as usize }; (t.max((self.d >= 1) as usize) + c).min(6) }
    pub fn rot_do(&mut self, bo: f64) -> String { let r = self.hang(); let q = (0.12 * self.d as f64 + self.rn.f() * (1.0 - 0.12 * self.d as f64)).min(1.0); let i = if self.rn.f() < 0.62 { self.rn.duoi(3) } else { 3 + self.rn.duoi(3) }; let e = crate::bo::moi(i, r, q, bo); let s = format!("{} {}", e.ten(), rk_name(e.r)); self.tui.eq.push(e); s }
    pub fn rot_tinh(&mut self, v: f64) -> String { let n = (20.0 * 1.6f64.powi(hunt::m_t(self.i) as i32) * v * self.he_so()).round().max(1.0); self.tui.tinh += n; format!("{} tinh hoa", fmt_num(n)) }
    pub fn rot_bo(&mut self, v: f64) -> String { let n = (BS[hunt::m_t(self.i)] * v * self.he_so()).round().max(1.0) as i64; self.tui.bo += n; format!("{} mảnh {}", n, crate::bo::BO[self.bo.clamp(1, 8)].t) }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn kiep_an_dung() { // độ khó cao giữ ấn cũ và thêm ấn mới, không trùng nhau, không trùng đặc tính của trấn thủ
        for i in 0..SO { for k in 0..6 { let mut cu = vec![]; for d in 0..5 { let l = kiep_an(i, k, d); assert_eq!(l.len(), AN[d]); assert!(l.starts_with(&cu)); for (a, x) in l.iter().enumerate() { assert!(!CH[i].l.contains(x) && !l[..a].contains(x)); } cu = l; } } }
        let mut co = [false; 9]; for i in 0..8 { co[bo_ngay(i)] = true; } assert!(co[1..].iter().all(|x| *x), "tám vùng liền nhau phải đủ tám bộ");
    }
    #[test]
    fn cua_va_mo_khoa() {
        let mut s = State::default(); s.ch = 4; assert!(s.bi_khoa(0, DI, 0).is_none() && s.bi_khoa(0, DI, 1).is_some() && s.bi_khoa(0, BINH, 0).is_some() && s.bi_khoa(5, DI, 0).is_some()); s.dvt = vec![3]; for k in 1..5 { assert!(s.bi_khoa(0, k, 2).is_none() && s.bi_khoa(0, k, 3).is_some()); }
        assert!(s.bi_khoa(0, BAO, 1).is_some() && s.bi_khoa(0, BAO, 2).is_none()); s.cbn = so_ngay(); assert!(s.bi_khoa(0, BAO, 2).is_some());
        let mut c = State::default(); c.dvt = vec![0, 1, 2, 3]; c.bi_chuan(); assert_eq!(c.dvt, vec![0, 2, 3, 3]); c.bi_chuan(); assert_eq!(c.dvt, vec![0, 2, 3, 3]);
    }
    #[test]
    fn ghep_bo() { let mut s = State::default(); assert!(s.bo_ghep(3, 1, 2).is_none()); s.bo_them(3, 35); assert!(s.bo_ghep(3, 1, 3).is_none()); let e = s.bo_ghep(3, 1, 2).unwrap(); assert!(e.b == 3 && e.i == 1 && e.r == 2); assert_eq!(s.bo_manh(3), 5); assert!(s.bag.iter().any(|x| x.b == 3)); }
    #[test]
    fn cua_nao_ra_qua_nay() { // đi hết mỗi cửa ở mỗi độ khó: quà chính phải có và tăng theo độ khó
        macroquad::rand::srand(5); let f: Vec<Fish> = (0..3).map(|j| { let mut f = Fish::new("koi"); f.id = format!("t{j}"); f.cg = 20; f }).collect();
        for k in 0..6 { let mut cu = 0.0; for d in 0..5 { if k == BAO && d < 2 { continue; } let mut v = 0.0; for h in 0..40u64 { let mut b = Bi::moi(9, k, d, 25, h * 91 + 7, f.iter().map(|x| x.id.clone()).collect(), 0.0); b.bo = 2; assert!(b.tu_di(&f, true)); let t = &b.tui; assert!(t.eq.iter().all(|e| d == 0 || e.r >= 1)); v += match k { DI | BINH => t.eq.iter().map(|e| e.v).sum(), TINH => t.tinh, DUOC => t.kho.iter().map(|x| x.2 as f64).sum(), THU => t.bo as f64, _ => t.cb as f64 }; } assert!(v > cu, "cửa {} độ khó {}: {} sau {}", k, d, v, cu); cu = v; } }
    }
}
