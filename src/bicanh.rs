// Bí cảnh: hoạt động riêng của từng chương. Một chuyến bảy tầng, đường rẽ nhánh, máu giữ nguyên qua các trận, thắng trận được chọn phúc, mỗi vùng một luật.
// Tệp này chỉ có luật chơi: bản đồ, phúc, chuyện lạ, trận, quà, di vật. Trang và hình ở bicanh_ve.rs. Mọi thứ của một chuyến nằm trong `Bi`, lưu cùng tông môn nên tắt game vẫn đi tiếp được.
use super::*;
use crate::chuong::{CH, SO};
use crate::luat::Luat;
use crate::bi_loai::*;
use serde::{Deserialize, Serialize};

/// số chuyến mỗi ngày, số tầng (tầng cuối là trấn thủ)
pub const LUOT: u32 = 5;
pub const TANG: usize = 7;
/// độ khó: tên, máu địch, công địch, quà
pub const DK: [(&str, f64, f64, f64); 5] = [("Dễ", 0.7, 0.8, 0.7), ("Thường", 1.0, 1.0, 1.0), ("Khó", 1.8, 1.35, 1.6), ("Ác mộng", 4.0, 2.0, 2.6), ("Thống khổ", 9.0, 3.0, 4.2)];
#[cfg(test)]
thread_local! { /// thử độ khó khác lúc đo cân bằng
    pub static DKT: std::cell::Cell<Option<(f64, f64)>> = const { std::cell::Cell::new(None) }; }
fn dk_suc(d: usize) -> (f64, f64) { #[cfg(test)] if let Some(x) = DKT.with(|x| x.get()) { return x; } (DK[d].1, DK[d].2) }
/// sức địch từng vùng so với boss của vùng đó (máu, công), đo bằng `do_bi_canh` trong mophong.rs
pub const BX: [(f64, f64); SO] = [(1.99, 1.63), (0.88, 0.99), (0.94, 0.95), (1.28, 1.15), (0.87, 0.91), (0.93, 0.96), (1.14, 1.06), (1.16, 1.1), (1.1, 1.06), (0.69, 0.76), (0.71, 0.8), (0.94, 0.92), (0.83, 0.93), (0.56, 0.67), (0.79, 0.86), (1.21, 1.09), (0.79, 0.8), (0.92, 0.94), (0.62, 0.77), (0.77, 0.88), (0.55, 0.7), (0.68, 0.82), (0.86, 0.94), (0.86, 0.93), (0.65, 0.84)];
#[cfg(test)]
thread_local! { /// hệ số thử khi đo cân bằng
    pub static BXT: std::cell::Cell<(f64, f64)> = std::cell::Cell::new((1.0, 1.0)); }
fn suc(i: usize) -> (f64, f64) { let b = BX[i]; #[cfg(test)] { let t = BXT.with(|t| t.get()); return (b.0 * t.0, b.1 * t.1); } #[cfg(not(test))] b }

/// số ngẫu nhiên riêng của chuyến đi (SplitMix64): cùng hạt thì cùng bản đồ, bản game nào cũng vậy
#[derive(Serialize, Deserialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct Rn(pub u64);
impl Rn {
    pub fn u(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31) }
    pub fn f(&mut self) -> f64 { (self.u() >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn duoi(&mut self, n: usize) -> usize { ((self.f() * n as f64) as usize).min(n.saturating_sub(1)) }
    /// bốc theo cân nặng
    pub fn can<T: Copy>(&mut self, l: &[(T, f64)]) -> T { let s: f64 = l.iter().map(|x| x.1).sum(); let mut v = self.f() * s; for (x, w) in l { if v < *w { return *x; } v -= w; } l[l.len() - 1].0 }
}

// ---------------- luật từng vùng ----------------
#[derive(Clone, Copy)]
pub struct Lp {
    // trong trận, tính cho cả hai bên: nhịp ra đòn, sát thương, hút máu, nộ, tuyệt kỹ, sét mấy giây một lần, độc mỗi giây, ngũ hành ngược, bạo kích, máu dày, cấm khiên, vào trận không có nộ, địch nổi giận khi đồng bọn gục
    pub toc: f64, pub st: f64, pub hut: f64, pub no: f64, pub tk: f64, pub set: f64, pub doc: f64, pub nguoc: bool, pub bao: f64, pub nang: f64, pub nokh: bool, pub no0: bool, pub gian: f64,
    // bản đồ: mù (chỉ thấy tầng kế), phần ô bị che, quái đông, địch mạnh thêm mỗi tầng, ô nào cũng nối, không suối, cân nặng của rương, chuyện lạ, tinh anh
    pub mu: bool, pub an: f64, pub dong: bool, pub leo: f64, pub noi: bool, pub suoi0: bool, pub ruong: f64, pub la: f64, pub tinh: f64,
    // đường đi và quà: máu đổi mỗi bước, sức suối, suối gọi dậy được, mỗi lần uống giảm máu tối đa, số phúc được bày, hệ số quà, gục mất sạch, máu lúc vào, hồi sau mỗi trận, mấy phúc thì cộng hưởng, phúc hiếm tối thiểu, phúc mở đầu, quái thường không cho phúc, công thêm mỗi trận, mỗi trận một luật
    pub buoc: f64, pub suoi: f64, pub song: bool, pub uong: f64, pub phuc: usize, pub qua: f64, pub mat: bool, pub mau0: f64, pub thang: f64, pub ch: usize, pub hiem: u8, pub khoi: u8, pub noph: bool, pub cong: f64, pub moi: bool,
}
pub const L0: Lp = Lp { toc: 1.0, st: 1.0, hut: 0.0, no: 1.0, tk: 1.0, set: 0.0, doc: 0.0, nguoc: false, bao: 0.0, nang: 1.0, nokh: false, no0: false, gian: 0.0, mu: false, an: 0.0, dong: false, leo: 0.0, noi: false, suoi0: false, ruong: 1.0, la: 1.0, tinh: 1.0, buoc: 0.0, suoi: 1.0, song: true, uong: 0.0, phuc: 3, qua: 1.0, mat: false, mau0: 1.0, thang: 0.0, ch: 3, hiem: 1, khoi: 1, noph: false, cong: 0.0, moi: false };
/// luật của một vùng: tên, biểu tượng, tác dụng, có đổi cách đánh trong trận không
pub struct Lu { pub t: &'static str, pub bi: &'static str, pub m: &'static str, pub tr: bool, pub l: Lp }
const fn lu(t: &'static str, bi: &'static str, tr: bool, m: &'static str, l: Lp) -> Lu { Lu { t, bi, m, tr, l } }
pub const LU: [Lu; SO] = [
    lu("Dòng xiết", "u_nhanh", true, "Nước chảy mạnh, cả hai bên ra đòn nhanh hơn 25%.", Lp { toc: 1.25, ..L0 }),
    lu("Bùn độc", "nd_benh", false, "Mỗi bước đi cả đội mất 4% máu. Bù lại, suối hồi gấp rưỡi.", Lp { buoc: -0.04, suoi: 1.5, ..L0 }),
    lu("Rừng rậm", "f_vuon", false, "Chỉ thấy được tầng kế tiếp. Quái đi đông hơn nhưng từng con yếu hơn.", Lp { mu: true, dong: true, ..L0 }),
    lu("Huyết vụ", "sn1", true, "Mọi đòn đau hơn 25%, đánh trúng thì hút lại 10% máu. Cả hai bên như nhau.", Lp { st: 1.25, hut: 0.10, ..L0 }),
    lu("Ảo cảnh", "tr_linh", false, "Một nửa số ô bị sương che, bước vào mới biết là gì.", Lp { an: 0.5, ..L0 }),
    lu("Giá lạnh", "le_thuy", true, "Nộ đầy chậm hơn 30%, nhưng tuyệt kỹ mạnh thêm 50%. Cả hai bên như nhau.", Lp { no: 0.7, tk: 1.5, ..L0 }),
    lu("Đất mộ", "u_so", false, "Suối không gọi dậy được con đã gục. Bù lại, rương nhiều và đầy hơn.", Lp { song: false, ruong: 2.6, qua: 1.25, ..L0 }),
    lu("Sét giăng", "u_set", true, "Cứ 6 giây sét đánh trúng một con bất kỳ trên sàn, mất 15% máu.", Lp { set: 6.0, ..L0 }),
    lu("Long uy", "tr_chien", false, "Vào trận không có sẵn nộ. Mỗi trận thắng, cả đội thêm 8% công tới hết chuyến.", Lp { no0: true, cong: 0.08, ..L0 }),
    lu("Thác đổ", "u_len", false, "Càng lên cao địch càng mạnh. Mỗi lần chọn phúc được bày bốn cái.", Lp { leo: 0.045, phuc: 4, ..L0 }),
    lu("Đảo hành", "f_canhgioi", true, "Ngũ hành chạy ngược: hệ vốn bị khắc nay đánh đau hơn.", Lp { nguoc: true, ..L0 }),
    lu("Chín lối", "f_thamhiem", true, "Ô nào cũng đi tới được mọi ô tầng trên. Trong trận, hơi độc làm hai bên mất 1,2% máu mỗi giây.", Lp { noi: true, doc: 0.012, ..L0 }),
    lu("Chợ nổi", "t_shop", false, "Quà nhiều gấp rưỡi. Nhưng gục giữa đường là mất sạch túi.", Lp { qua: 1.5, mat: true, ..L0 }),
    lu("Sông ngược", "f_linhtuyen", false, "Vào cửa chỉ còn 70% máu, nhưng đi mỗi bước lại hồi 8%.", Lp { mau0: 0.7, buoc: 0.08, ..L0 }),
    lu("Khô hạn", "le_tho", false, "Không có suối. Thắng mỗi trận cả đội hồi 10% máu.", Lp { suoi0: true, thang: 0.10, ..L0 }),
    lu("Vấn đạo", "f_kyngo", false, "Gặp nhiều chuyện lạ hơn, và mở đầu được chọn hai phúc.", Lp { la: 2.6, khoi: 2, ..L0 }),
    lu("Đồ đằng", "rs_dd", false, "Chỉ cần hai phúc cùng hệ là đã cộng hưởng.", Lp { ch: 2, ..L0 }),
    lu("Đêm không trăng", "u_khoa", false, "Chỉ thấy được tầng kế tiếp. Tinh anh đông gấp đôi, quà cũng nhiều hơn.", Lp { mu: true, tinh: 2.4, qua: 1.25, ..L0 }),
    lu("Rối nổi giận", "le_hoa", true, "Địch gục con nào thì những con còn lại đánh mạnh thêm 20%.", Lp { gian: 0.20, ..L0 }),
    lu("Huyết tuyền", "nd_than", false, "Suối chữa đầy máu cả đội, nhưng mỗi lần uống máu tối đa giảm 8%.", Lp { suoi: 9.0, uong: 0.08, ..L0 }),
    lu("Núi nặng", "rs_mt", true, "Cả hai bên ra đòn chậm hơn 25%, máu dày thêm 30%.", Lp { toc: 0.75, nang: 1.3, ..L0 }),
    lu("Trên mây", "xa0", true, "Khiên không đứng được. Bạo kích của cả hai bên thêm 20%.", Lp { nokh: true, bao: 0.20, ..L0 }),
    lu("Khởi nguyên", "bn", false, "Mở đầu được chọn liền ba phúc. Sau đó quái thường không cho phúc nữa.", Lp { khoi: 3, noph: true, ..L0 }),
    lu("Bóng tối", "nbh", false, "Chỉ thấy được tầng kế tiếp, mỗi bước mất 3% máu. Phúc gặp được đều từ hiếm trở lên.", Lp { mu: true, buoc: -0.03, hiem: 2, ..L0 }),
    lu("Quy Khư", "f_phithang", true, "Mỗi trận mượn luật của một vùng khác.", Lp { moi: true, ..L0 }),
];
/// các luật đổi cách đánh, Quy Khư bốc trong số này
const LU_TRAN: [usize; 9] = [0, 3, 5, 7, 10, 11, 18, 20, 21];

// ---------------- phúc ----------------
/// tên, biểu tượng, hệ (0 kim, 1 mộc, 2 thủy, 3 hỏa, 4 thổ), độ hiếm 1..3, tác dụng
pub struct Phuc { pub t: &'static str, pub bi: &'static str, pub e: usize, pub h: u8, pub m: &'static str }
const fn ph(t: &'static str, bi: &'static str, e: usize, h: u8, m: &'static str) -> Phuc { Phuc { t, bi, e, h, m } }
pub const PH: [Phuc; 25] = [
    ph("Kim Phong", "kf_kiem", 0, 1, "Bạo kích thêm 12%"), ph("Phá Giáp", "eq01", 0, 1, "Đánh kẻ còn trên 70% máu đau hơn 25%"), ph("Đoạn Mạch", "u_so", 0, 2, "Kẻ còn dưới 35% máu chịu thêm 40%"), ph("Song Kiếm", "f_lichluyen", 0, 2, "Đòn thường có 25% đánh thêm một nhát"), ph("Vạn Kiếm Quy Tông", "tr_chien", 0, 3, "Bạo kích thêm 10% và đau thêm 60%"),
    ph("Xuân Vũ", "u_nuoc", 1, 1, "Thắng mỗi trận cả đội hồi 12% máu"), ph("Rễ Sâu", "f_vuon", 1, 1, "Máu tối đa thêm 18%"), ph("Hút Nhựa", "kf_hon", 1, 2, "Hồi máu bằng 8% sát thương gây ra"), ph("Cây Khô Gặp Xuân", "nd_than", 1, 2, "Một lần mỗi chuyến, con gục sống lại với 40% máu"), ph("Vạn Mộc Trường Sinh", "tr_duong", 1, 3, "Trong trận cả đội hồi 1% máu mỗi giây"),
    ph("Dòng Nhanh", "u_nhanh", 2, 1, "Tốc độ thêm 15%"), ph("Tụ Linh", "f_linhtuyen", 2, 1, "Vào trận có thêm 35 nộ"), ph("Triều Dâng", "u_len", 2, 2, "Nộ đầy nhanh hơn 35%"), ph("Hàn Lưu", "le_thuy", 2, 2, "Đòn thường có 20% làm chậm địch 3 giây"), ph("Trăm Sông Về Biển", "kf_ngu", 2, 3, "Tuyệt kỹ mạnh thêm 45%"),
    ph("Hỏa Tâm", "le_hoa", 3, 1, "Công thêm 15%"), ph("Tàn Lửa", "f_dan", 3, 1, "Đòn thường có 25% đốt địch 3 giây"), ph("Huyết Nộ", "kf_bao", 3, 2, "Dưới 50% máu thì đánh đau thêm 40%"), ph("Liệt Diễm", "u_set", 3, 2, "Vào trận thiêu ngay 10% máu cả đội địch"), ph("Phần Thiên", "nbh", 3, 3, "Công thêm 35%, máu tối đa giảm 10%"),
    ph("Thạch Phu", "le_tho", 4, 1, "Chịu ít hơn 10% sát thương"), ph("Khiên Đá", "rs_mt", 4, 1, "Vào trận có khiên bằng 18% máu"), ph("Gai Đất", "kf_tam", 4, 2, "Bị đánh thì trả lại 25% sát thương"), ph("Trụ Vững", "kf_bat", 4, 2, "Dưới 30% máu thì chịu ít hơn 35%"), ph("Bất Động Như Sơn", "f_canhgioi", 4, 3, "Vào trận có khiên 30% máu, còn khiên thì đánh đau thêm 20%"),
];
/// cộng hưởng của năm hệ: tên, tác dụng
pub const CHU: [(&str, &str); 5] = [("Kim Qua", "Mỗi lần bạo kích được thêm 12 nộ"), ("Vạn Vật Sinh", "Mọi lượng hồi máu tăng gấp rưỡi"), ("Thủy Triều", "Tung tuyệt kỹ xong giữ lại 25 nộ"), ("Liệu Nguyên", "Kẻ đang bị đốt chịu thêm 30% sát thương"), ("Sơn Băng", "Khiên vỡ thì nổ, đánh cả đội địch")];
pub const HIEM: [&str; 4] = ["", "Thường", "Hiếm", "Cực hiếm"];
/// tổng tác dụng của các phúc đang có, trận đấu đọc trực tiếp
#[derive(Clone, Copy, Default, Debug)]
pub struct Pt { pub cong: f64, pub mau: f64, pub toc: f64, pub kh: f64, pub no0: f64, pub bao: f64, pub baos: f64, pub day: f64, pub ket: f64, pub kep: f64, pub hut: f64, pub giay: f64, pub nog: f64, pub cham: f64, pub tky: f64, pub dot: f64, pub lieu: f64, pub thieu: f64, pub giap: f64, pub gai: f64, pub thap: f64, pub kct: f64, pub xuan: f64, pub song: bool, pub ch: [bool; 5],
    /** chỉ có ở trang bị (bo.rs): bạo kích đánh lan, hạ gục thì đầy nộ, đứng dậy một lần, tuyệt kỹ xong đầy nộ lại, cả đội hồi máu mỗi 8 giây, vạn ngư mỗi 12 giây, tránh đòn (phần trăm), tránh được thì đòn kế bạo kích */ pub lan: f64, pub gie: bool, pub hsr: f64, pub lap: f64, pub chia: f64, pub mua: f64, pub ne: f64, pub dn: bool, /** thần thông đang khai mở (linhtinh.rs) */ pub th: [f32; crate::linhtinh::SO_TN] }
impl Pt {
    pub fn cong_(&self, o: &Pt) -> Pt { let mut c = self.ch; for e in 0..5 { c[e] |= o.ch[e]; } Pt { cong: self.cong + o.cong, mau: self.mau + o.mau, toc: self.toc + o.toc, kh: self.kh + o.kh, no0: self.no0 + o.no0, bao: self.bao + o.bao, baos: self.baos + o.baos, day: self.day + o.day, ket: self.ket + o.ket, kep: self.kep + o.kep, hut: self.hut + o.hut, giay: self.giay + o.giay, nog: self.nog + o.nog, cham: self.cham + o.cham, tky: self.tky + o.tky, dot: self.dot + o.dot, lieu: self.lieu + o.lieu, thieu: self.thieu + o.thieu, giap: 1.0 - (1.0 - self.giap) * (1.0 - o.giap), gai: self.gai + o.gai, thap: self.thap + o.thap, kct: self.kct + o.kct, xuan: self.xuan + o.xuan, song: self.song, ch: c, lan: self.lan + o.lan, gie: self.gie || o.gie, hsr: o.hsr, lap: self.lap + o.lap, chia: o.chia, mua: o.mua, ne: self.ne + o.ne, dn: self.dn || o.dn, th: o.th } }
}
pub fn phuc_tong(l: &[u8], nguong: usize) -> Pt {
    let mut p = Pt::default(); let mut dem = [0usize; 5];
    for &j in l { let j = j as usize; if j >= PH.len() { continue; } dem[PH[j].e] += 1; match j { 0 => p.bao += 0.12, 1 => p.day += 0.25, 2 => p.ket += 0.40, 3 => p.kep += 0.25, 4 => { p.bao += 0.10; p.baos += 0.60; } 5 => p.xuan += 0.12, 6 => p.mau += 0.18, 7 => p.hut += 0.08, 8 => p.song = true, 9 => p.giay += 0.01,
        10 => p.toc += 0.15, 11 => p.no0 += 35.0, 12 => p.nog += 0.35, 13 => p.cham += 0.20, 14 => p.tky += 0.45, 15 => p.cong += 0.15, 16 => p.dot += 0.25, 17 => p.lieu += 0.40, 18 => p.thieu += 0.10, 19 => { p.cong += 0.35; p.mau -= 0.10; } 20 => p.giap += 0.10, 21 => p.kh += 0.18, 22 => p.gai += 0.25, 23 => p.thap += 0.35, _ => { p.kh += 0.30; p.kct += 0.20; } } }
    for e in 0..5 { p.ch[e] = dem[e] >= nguong; } if p.ch[1] { p.hut *= 1.5; p.giay *= 1.5; } p
}

// ---------------- chuyện lạ ----------------
/// tranh nhân vật, tên, lời kể, hai lựa chọn (nút, điều sẽ xảy ra), xuất hiện sau khi xong bao nhiêu chương
pub struct Cl { pub sp: &'static str, pub t: &'static str, pub m: &'static str, pub a: [(&'static str, &'static str); 2], pub tu: usize }
const fn cl(sp: &'static str, tu: usize, t: &'static str, m: &'static str, a: (&'static str, &'static str), b: (&'static str, &'static str)) -> Cl { Cl { sp, t, m, a: [a, b], tu } }
pub const CL: [Cl; 12] = [
    cl("", 0, "Hai cái rương giống hệt nhau", "Một cái có quà. Một cái có răng. Trông thì y như nhau.", ("Mở cái bên trái", "Có thể được quà lớn, có thể bị cắn"), ("Mở cái bên phải", "Có thể được quà lớn, có thể bị cắn")),
    cl("rua", 0, "Cao dán tám trăm năm", "Lão Rùa mở tay nải. Cao dán gia truyền tám trăm năm, mùi cũng tám trăm năm.", ("Dán cho cả đội", "Hồi 35% máu, tốn một phần ba linh thạch trong túi"), ("Xin một lời khuyên", "Thấy rõ mọi ô còn lại")),
    cl("cua", 1, "Quán rêu của cua", "Con cua hiền dựng cái quán bên đường. Thực đơn có đúng một món: rêu.", ("Ăn một bát", "Cả đội hồi 22% máu"), ("Xin học múa càng", "Nhận một phúc hệ Thổ")),
    cl("ha", 2, "Tiếng kêu trong bụi", "Tiểu Hà áp tai xuống nước. Có con gì đang kêu cứu, ngay trong bụi phía trước.", ("Vào cứu", "Đánh một con tinh anh, thắng được phúc hiếm"), ("Chỉ đường cho nó chạy", "Cả đội hồi 6% máu")),
    cl("mac", 1, "Người câu cá áo đen", "Hắn ngồi câu bằng một cái cần không có lưỡi. Muốn mạnh hơn không? Phải trả giá đấy.", ("Trả giá", "Mất 18% máu, được chọn phúc hiếm trở lên"), ("Chia hắn nắm cơm", "Được 4 ngọc")),
    cl("than", 5, "Hơi thở con sò", "Sương tụ lại thành chính bạn, trẻ hơn, tay cầm một thứ lấp lánh.", ("Đổi lấy nó", "Mất phúc đầu tiên, được chọn phúc hiếm trở lên"), ("Nhắm mắt đi qua", "Cả đội hồi 10% máu")),
    cl("phuong", 6, "Quả trứng đang gõ", "Phượng băng nhờ bạn ấp hộ một lúc. Bên trong vỏ có tiếng gõ nhẹ.", ("Ấp hộ", "Mất 8% máu, được 8 ngọc"), ("Hát cho nó nghe", "Con yếu nhất hồi 40% máu")),
    cl("long", 9, "Ván cờ dở", "Con rồng già ngồi trước bàn cờ, chờ Lão Rùa đi nước tiếp theo từ ba trăm năm trước.", ("Đi hộ một nước", "Đi hay thì công thêm 14% tới hết chuyến, đi dở thì mất 10% máu"), ("Rót trà ngồi xem", "Trận sau cả đội vào trận với đầy nộ")),
    cl("ho", 13, "Tiệm của Hổ Sa", "Giảm giá, giảm giá! Hôm nay chú bán đúng bằng giá hôm qua.", ("Mua một phúc", "Tốn nửa linh thạch trong túi, được chọn phúc hiếm trở lên"), ("Rửa nồi hộ chú", "Cả đội hồi 15% máu")),
    cl("hau", 14, "Xích đu của khỉ nước", "Vô Chi Kỳ đang đẩy xích đu cho một đàn cá con. Nó ngoắc bạn lại.", ("Đu một lượt", "Tốc độ thêm 10% tới hết chuyến"), ("Đẩy hộ nó", "Con yếu nhất hồi 40% máu")),
    cl("roi", 19, "Chiếc lá trên sân", "Sân sạch bong, chỉ còn đúng một chiếc lá. Con rối gỗ nhìn bạn, rồi nhìn chiếc lá.", ("Quét nốt giúp nó", "Mất 5% máu, được chọn một phúc"), ("Nhặt lá làm kỷ niệm", "Được một nắm thảo dược")),
    cl("quy", 21, "Núi vừa nhích", "Cả ngọn núi nhích sang một bước. Chỗ nó vừa ngồi có cái gì sáng sáng.", ("Chui vào lấy", "Có thể được rương lớn, có thể bị núi ngồi trúng"), ("Chờ nó ngồi lại", "Trận sau cả đội có khiên 30% máu")),
];

// ---------------- di vật ----------------
/// tên, loại tác dụng, trị số mỗi sao, chuyện nhỏ kèm theo
pub struct Dv { pub t: &'static str, pub k: &'static str, pub v: f64, pub m: &'static str }
const fn dv(t: &'static str, k: &'static str, v: f64, m: &'static str) -> Dv { Dv { t, k, v, m } }
pub const DV: [Dv; SO] = [
    dv("Càng Cua Đỏ", "cong", 0.010, "Cái càng từng đập gãy cầu làng. Giờ nó chỉ dùng để gõ nhịp."), dv("Da Lột Mãng Xà", "mau", 0.010, "Mỗi năm nó lột một lần, vứt luôn cả nỗi buồn năm đó."), dv("Giác Hút Thứ Chín", "khoang", 0.04, "Bạch tuộc có tám tay. Không ai biết cái giác này rơi từ tay nào."), dv("Vảy Cũ Giao Long", "exp", 0.015, "Rụng ở lần nhảy thứ sáu mươi. Mép vảy mòn vẹt."), dv("Đèn Thận Lâu", "bc", 0.04, "Thắp lên là thấy thứ mình nhớ nhất, trong đúng một chớp mắt."),
    dv("Vỏ Trứng Phượng Băng", "no", 0.04, "Chim non đã nở, gửi lại cái vỏ thay lời cảm ơn."), dv("Chén Cám Khô", "mau", 0.015, "Chén thứ ba mươi mốt trong hàng chén trước ngôi mộ trống."), dv("Sợi Râu Lôi Man", "cong", 0.015, "Chạm vào còn tê tê. Nó bảo thế là quý bạn lắm đấy."), dv("Quân Cờ Xanh", "exp", 0.020, "Quân cờ Lão Rùa đi sai ba trăm năm trước, tới giờ vẫn không nhận."), dv("Giọt Thác Vũ Môn", "cong", 0.015, "Nặng bằng một con cá đang nhảy."),
    dv("Vỏ Ốc Nghe Cá Voi", "tg", 0.03, "Áp tai vào: về ăn cơm, về ăn cơm."), dv("Cái Lưỡi Nói Thật", "da", 0.02, "Nó chỉ nói thật một ngày trong chín ngày, và hôm nay là ngày đó."), dv("Răng Vàng Cuối Cùng", "da", 0.03, "Hổ Sa cho không. Chú bảo giờ chú ăn cháo, không cần răng."), dv("Mắt Xích Của Khỉ", "quet", 2.0, "Mắt xích bị thừa khi làm xích đu."), dv("Giọt Mưa Đầu Tiên", "vuon", 0.05, "Rơi xuống một vùng cát đã khô một nghìn năm."),
    dv("Phiến Đá Câu Hỏi", "exp", 0.025, "Trên đá khắc câu thứ tư, chưa ai trả lời."), dv("Điều Thứ Mười Hai", "lua", 0.02, "Các đồ đằng nhớ ra rồi. Điều thứ mười hai là: ăn đúng bữa."), dv("Mảnh Trăng Ướt", "tg", 0.04, "Mẻ một miếng nhỏ khi con Côn nấc."), dv("Chiếc Lá Trên Sân", "bc", 0.05, "Chiếc lá duy nhất nó không quét, vì có người khen đẹp."), dv("Chén Rượu Không Uống", "mau", 0.020, "Bốn nghìn năm, có hai người đặt nó xuống mà đi."),
    dv("Hòn Đá Biết Thở", "mau", 0.020, "Cứ trăm năm thở ra một hơi. Lão Rùa bảo đừng làm phiền."), dv("Lông Đuôi Còn Ướt", "exp", 0.030, "Phơi mấy cũng không khô. Nó thôi giấu rồi."), dv("Lá Thư Nhòe Mực", "cong", 0.020, "Chữ không ngay hàng. Đọc được đúng ba chữ: về ăn cơm."), dv("Ngọn Đèn Bạn Bè", "tam", 0.03, "Hôm đó bóng tối đứng kín bạn bè, con nào cũng mang đèn."), dv("Bàn Tay Đưa Xuống", "cong", 0.030, "Lần này thì với tới."),
];
/// tác dụng theo số sao: hai sao cuối thêm ít hơn
pub fn dv_he(s: u8) -> f64 { [0.0, 1.0, 2.0, 3.0, 3.6, 4.5][s.min(5) as usize] }
/// biểu tượng và tên của một món trong túi, kể cả vật hộ kiếp
pub fn ten_kho(k: &str, t: usize) -> String { if k.starts_with("vk") { k.into() } else { format!("{}{}", k, t) } }
pub fn ten_vat(k: &str, t: usize) -> String { (0..crate::loaikiep::THUONG_).find(|&j| crate::loaikiep::vk_khoa(j) == k).map_or_else(|| good_name(k, t), |j| crate::loaikiep::vk_ten(j, t)) }
/// câu tác dụng của một di vật ở số sao cho trước
pub fn dv_mo(i: usize, s: u8) -> String { let d = &DV[i]; dv_cau(d.k, d.v * dv_he(s.max(1))) }
pub fn dv_cau(k: &str, v: f64) -> String {
    let p = format!("{}%", ((v * 1000.0).round() / 10.0).to_string().replace('.', ","));
    match k { "cong" => format!("Sức mạnh cả đàn +{}", p), "mau" => format!("Máu cả đàn +{}", p), "exp" => format!("Kinh nghiệm +{}", p), "da" => format!("Linh thạch +{}", p), "khoang" => format!("Đào khoáng được thêm {}", p), "no" => format!("Linh noãn nở nhanh hơn {}", p), "vuon" => format!("Thảo dược chín nhanh hơn {}", p), "tg" => format!("Đánh Boss thế giới đau hơn {}", p), "lua" => format!("Boss dễ rơi Niết Bàn Hỏa hơn {}", p), "bc" => format!("Mỗi trận trong Bí cảnh có khiên {} máu", p), "tam" => format!("Tâm ma yếu đi {}", p), _ => format!("Quét ải thêm {} lượt mỗi ngày", v.round() as u32) }
}

// ---------------- một chuyến ----------------
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum O { Quai, Tinh, Ruong, Suoi, Bia, La, Trum }
impl O {
    /// biểu tượng, tên
    pub fn ten(self) -> (&'static str, &'static str) { match self { O::Quai => ("f_lichluyen", "Quái"), O::Tinh => ("bc_tinh", "Tinh anh"), O::Ruong => ("f_kho", "Rương"), O::Suoi => ("f_linhtuyen", "Suối"), O::Bia => ("bc_bia", "Bia phúc"), O::La => ("f_kyngo", "Chuyện lạ"), O::Trum => ("f_thegioi", "Trấn thủ") } }
}
/// quà gom dọc đường: linh thạch (loại tiền của vùng), ngọc, Niết Bàn Hỏa, vật liệu (loại, bậc, số), pháp bảo
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Tui { pub xu: f64, pub ngoc: f64, pub nbh: u32, pub kho: Vec<(String, usize, i64)>, pub eq: Vec<Equip>, /** tinh hoa, mảnh bộ, mảnh chí bảo */ pub tinh: f64, pub bo: i64, pub cb: i64 }
/// đang chờ gì: chọn đường, vào trận, chọn phúc, chuyện lạ, đã thắng trấn thủ, cả đội gục
pub const DUONG: u8 = 0; pub const TRAN: u8 = 1; pub const PHUC: u8 = 2; pub const CHUYEN: u8 = 3; pub const THANG: u8 = 4; pub const GUC: u8 = 5;
#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Bi {
    pub i: usize, /** cửa nào trong sáu cửa (bi_loai.rs) */ pub k: usize, pub d: usize, /** bộ rơi mảnh trong chuyến này */ pub bo: usize, /** số chương đã xong lúc vào, để biết gặp được ai */ pub xong: usize, pub rn: Rn,
    pub ids: Vec<String>, /** phần máu còn của từng con, 0 là gục */ pub hp: Vec<f64>,
    pub b: Vec<Vec<O>>, pub n: Vec<Vec<Vec<u8>>>, pub che: Vec<Vec<bool>>, /** ô đã đi ở mỗi tầng */ pub di: Vec<u8>,
    pub cho: u8, pub ba: Vec<u8>, pub ev: u8, /** còn mấy lần chọn phúc mở đầu */ pub kp: u8, pub ph: Vec<u8>,
    /** tích lũy tới hết chuyến: công, tốc, máu tối đa đã giảm; chỉ cho trận sau: đầy nộ, khiên */ pub cong: f64, pub toc: f64, pub giam: f64, pub no: bool, pub kh: f64,
    pub hs: bool, /** số lần bỏ ngang trận này */ pub dd: u32, pub tui: Tui, /** luật mượn cho trận này (Quy Khư) */ pub lm: usize, /** tinh anh gặp trong chuyện lạ */ pub cuu: bool, /** khiên từ di vật */ pub dv: f64, pub tran: u32,
}
/// bản đồ của một chuyến: loại ô từng tầng, đường nối lên tầng trên. Tầng 2 và 4 hay có tinh anh, tầng 3 và 5 luôn có suối
pub fn ve_ban_do(rn: &mut Rn, l: &Lp) -> (Vec<Vec<O>>, Vec<Vec<Vec<u8>>>) {
    use O::*; let mut b: Vec<Vec<O>> = vec![];
    for r in 0..TANG - 1 {
        let n = if r == 0 { 2 + rn.duoi(2) } else { 2 + (rn.f() < 0.64) as usize }; let suoi = if l.suoi0 { 0.0 } else { 1.0 };
        let w: Vec<(O, f64)> = match r { 0 => vec![(Quai, 1.0)], 1 => vec![(Quai, 0.36), (La, 0.34 * l.la), (Bia, 0.16), (Ruong, 0.14 * l.ruong)], 2 => vec![(Tinh, 0.34 * l.tinh), (Quai, 0.40), (La, 0.26 * l.la)], 3 => vec![(Suoi, 0.38 * suoi), (La, 0.32 * l.la), (Ruong, 0.30 * l.ruong)], 4 => vec![(Tinh, 0.42 * l.tinh), (Quai, 0.36), (Bia, 0.22)], _ => vec![(Suoi, 0.42 * suoi), (Bia, 0.28), (Ruong, 0.30 * l.ruong)] };
        let mut o: Vec<O> = vec![]; for _ in 0..n { let mut k = rn.can(&w); for _ in 0..5 { if k == Quai || !o.contains(&k) { break; } k = rn.can(&w); } o.push(k); }
        if (r == 2 || r == 4) && !o.contains(&Tinh) && rn.f() < 0.75 { let j = rn.duoi(n); o[j] = Tinh; } if (r == 3 || r == 5) && !l.suoi0 && !o.contains(&Suoi) { let j = rn.duoi(n); o[j] = Suoi; }
        b.push(o);
    }
    b.push(vec![Trum]);
    // đường nối: đi dần từ trái sang phải nên không cắt nhau, ô nào cũng có lối vào và lối ra
    let mut n = vec![]; for r in 0..TANG - 1 { let (a, z) = (b[r].len(), b[r + 1].len()); let mut e: Vec<Vec<u8>> = vec![vec![]; a]; if l.noi || z == 1 { for x in e.iter_mut() { *x = (0..z as u8).collect(); } } else { let (mut i, mut j) = (0, 0); e[0].push(0); while i < a - 1 || j < z - 1 { match if i == a - 1 { 1 } else if j == z - 1 { 0 } else { rn.duoi(3) } { 0 => i += 1, 1 => j += 1, _ => { i += 1; j += 1; } } e[i].push(j as u8); } } n.push(e); }
    (b, n)
}
impl Bi {
    pub fn moi(i: usize, k: usize, d: usize, xong: usize, hat: u64, ids: Vec<String>, khien: f64) -> Bi {
        let l = sua_luat(LU[i].l, k, d); let mut rn = Rn(hat); let mut bd = Rn(rn.u()); let (b, n) = ve_ban_do(&mut bd, &l); let che = b.iter().enumerate().map(|(r, o)| o.iter().map(|_| r > 0 && r < TANG - 1 && l.an > 0.0 && bd.f() < l.an).collect()).collect();
        let hp = vec![l.mau0; ids.len()]; let mut s = Bi { i, k, d, bo: bo_ngay(i), xong, rn, ids, hp, b, n, che, kp: l.khoi, dv: khien, ..Default::default() }; s.bay_phuc(1); s
    }
    pub fn l(&self) -> Lp { sua_luat(LU[self.i].l, self.k, self.d) }
    /// luật dùng trong trận: Quy Khư mượn của vùng khác
    pub fn lu_tran(&self) -> &'static Lu { if self.l().moi { &LU[self.lm.min(SO - 1)] } else { &LU[self.i] } }
    pub fn pt(&self) -> Pt { phuc_tong(&self.ph, self.l().ch) }
    pub fn o_day(&self) -> Option<O> { if self.cuu { return Some(O::Tinh); } let r = self.di.len().checked_sub(1)?; self.b.get(r)?.get(self.di[r] as usize).copied() }
    pub fn mau_tb(&self) -> f64 { self.hp.iter().sum::<f64>() / self.hp.len().max(1) as f64 }
    /// các ô bước tới được
    pub fn toi_duoc(&self) -> Vec<usize> { if self.cho != DUONG { return vec![]; } let r = self.di.len(); if r == 0 { (0..self.b[0].len()).collect() } else if r < TANG { self.n[r - 1][self.di[r - 1] as usize].iter().map(|&x| x as usize).collect() } else { vec![] } }
    /// người chơi có thấy ô này là gì không
    pub fn thay(&self, r: usize, c: usize) -> bool { r + 1 == TANG || r < self.di.len() || self.thay_het() || (!self.che[r][c] && (!self.l().mu || r <= self.di.len())) }
    fn hoi_v(&self, v: f64) -> f64 { if self.pt().ch[1] { v * 1.5 } else { v } }
    /// cả đội hồi (hoặc mất) một phần máu; con đã gục thì không
    fn hoi(&mut self, v: f64) { let v = if v > 0.0 { self.hoi_v(v) } else { v }; for h in self.hp.iter_mut().filter(|h| **h > 0.0) { *h = (*h + v).clamp(0.05, 1.0); } }
    fn hoi_yeu(&mut self, v: f64) { let v = self.hoi_v(v); if let Some(j) = (0..self.hp.len()).filter(|&j| self.hp[j] > 0.0).min_by(|&a, &b| self.hp[a].partial_cmp(&self.hp[b]).unwrap_or(std::cmp::Ordering::Equal)) { self.hp[j] = (self.hp[j] + v).min(1.0); } }
    /// bày phúc để chọn, từ độ hiếm `hiem` trở lên, có thể giới hạn một hệ
    fn bay(&mut self, hiem: u8, he: Option<usize>) {
        let l = self.l(); let r = self.di.len() as f64; let d = self.d as f64 * 0.6; let hiem = hiem.max(l.hiem); self.ba.clear();
        for _ in 0..l.phuc { let w: Vec<(u8, f64)> = (0..PH.len()).filter(|&j| PH[j].h >= hiem && he.map_or(true, |e| PH[j].e == e) && !self.ph.contains(&(j as u8)) && !self.ba.contains(&(j as u8))).map(|j| (j as u8, match PH[j].h { 1 => 6.0, 2 => 3.4 + 0.35 * r + 0.6 * d, _ => 1.4 + 0.30 * r + 0.8 * d })).collect(); if w.is_empty() { break; } let j = self.rn.can(&w); self.ba.push(j); }
        if self.ba.is_empty() { self.hoi(0.10); self.cho = DUONG; } else { self.cho = PHUC; }
    }
    fn bay_phuc(&mut self, hiem: u8) { self.bay(hiem, None); }
    /// nhận phúc thứ j trong số đang bày
    pub fn lay(&mut self, j: usize) -> bool { if self.cho != PHUC { return false; } let Some(&p) = self.ba.get(j) else { return false }; self.ph.push(p); self.qua_phuc(); true }
    /// không lấy phúc nào, đổi lại hồi chút máu
    pub fn bo_phuc(&mut self) { if self.cho == PHUC { self.hoi(0.08); self.qua_phuc(); } }
    fn qua_phuc(&mut self) { self.ba.clear(); self.cho = DUONG; self.kp = self.kp.saturating_sub(1); if self.di.is_empty() && self.kp > 0 { self.bay_phuc(1); } }
    /// bước tới ô c của tầng kế; trả về lời báo
    pub fn toi(&mut self, c: usize) -> String {
        if !self.toi_duoc().contains(&c) { return String::new(); } let l = self.l(); self.di.push(c as u8); let r = self.di.len() - 1; self.che[r][c] = false; if l.buoc != 0.0 && r > 0 { self.hoi_buoc(l.buoc); }
        match self.b[r][c] {
            O::Quai | O::Tinh | O::Trum => { self.vao_tran(); String::new() }
            O::Ruong => self.ruong(1.0), O::Suoi => self.suoi(), O::Bia => { self.bay_phuc(1); String::new() }
            O::La => { let l: Vec<(u8, f64)> = (0..CL.len()).filter(|&j| CL[j].tu <= self.xong && !(CL[j].sp == "mac" && self.xong >= 22) && !(j == 5 && self.ph.is_empty())).map(|j| (j as u8, 1.0)).collect(); self.ev = self.rn.can(&l); self.cho = CHUYEN; String::new() }
        }
    }
    fn hoi_buoc(&mut self, v: f64) { for h in self.hp.iter_mut().filter(|h| **h > 0.0) { *h = (*h + v).clamp(0.05, 1.0); } }
    fn vao_tran(&mut self) { self.cho = TRAN; self.dd = 0; if self.l().moi { self.lm = LU_TRAN[self.rn.duoi(LU_TRAN.len())]; } }
    fn them(&mut self, k: &str, t: usize, n: i64) { if n <= 0 { return; } if let Some(x) = self.tui.kho.iter_mut().find(|x| x.0 == k && x.1 == t) { x.2 += n; } else { self.tui.kho.push((k.into(), t, n)); } }
    pub fn he_so(&self) -> f64 { self.l().qua * DK[self.d].3 }
    fn xu(&mut self, v: f64) -> String { let t = m_t(self.i); let v = (U[t] * v * self.he_so()).round(); self.tui.xu += v; format!("{} {}", fmt_num(v), CU[GT[t]]) }
    fn so(&self, n: f64) -> i64 { (n * self.he_so()).round().max(1.0) as i64 }
    /// mở rương; `k` lớn hơn 1 là rương lớn
    fn ruong(&mut self, k: f64) -> String {
        let t = m_t(self.i); match self.k { BINH => return format!("Rương có {}.", self.rot_do(0.5)), TINH => return format!("Rương có {}.", self.rot_tinh(0.9 * k)), DUOC => { let n = self.so(3.0 * k); self.them("hon", t, n); let m = self.so(3.0 * k); self.them("khoang", t, m); return format!("Rương có {} {}, {} {}.", n, good_name("hon", t), m, good_name("khoang", t)); } THU => return format!("Rương có {}.", self.rot_bo(0.16 * k)), _ => {} }
        match self.rn.duoi(4) { 0 => { let s = self.xu(16.0 * k); format!("Rương có {}.", s) } 1 => { let n = self.so(3.0 * k); self.them("thao", t, n); self.them("khoang", t, n); format!("Rương có {} {}, {} {}.", n, good_name("thao", t), n, good_name("khoang", t)) } 2 => { format!("Rương có {}.", self.rot_do(0.35)) } _ => { let n = self.so(3.0 * k); self.them("yd", t, n); self.tui.ngoc += 3.0; format!("Rương có {} {}, 3 ngọc.", n, good_name("yd", t)) } }
    }
    fn suoi(&mut self) -> String {
        let l = self.l(); self.hoi(0.35 * l.suoi); if l.uong > 0.0 { self.giam = (self.giam + l.uong).min(0.5); } let mut n = 0; if l.song { let v = (0.35 * l.suoi).min(1.0); for h in self.hp.iter_mut().filter(|h| **h <= 0.0) { *h = v; n += 1; } }
        format!("Suối mát, cả đội hồi {}% máu{}.", (self.hoi_v(0.35 * l.suoi) * 100.0).round().min(100.0), if n > 0 { ", con gục đã tỉnh" } else { "" })
    }
    /// chọn k trong chuyện lạ
    pub fn chuyen(&mut self, k: usize) -> String {
        if self.cho != CHUYEN { return String::new(); } self.cho = DUONG; let t = m_t(self.i); let xau = |s: &mut Bi, v: f64| s.hoi_buoc(-v); let ty = self.rn.f();
        match (self.ev, k) {
            (0, _) => if ty < 0.45 { self.ruong(1.8) } else if ty < 0.72 { let s = self.xu(7.0); format!("Trong rương chỉ có {}.", s) } else { xau(self, 0.12); "Rương có răng! Cả đội mất 12% máu.".into() },
            (1, 0) => { self.tui.xu = (self.tui.xu * 2.0 / 3.0).round(); self.hoi(0.35); "Mùi hơi nồng, nhưng cả đội khỏe hẳn ra.".into() } (1, _) => { for c in self.che.iter_mut().flatten() { *c = false; } self.xong_khuyen(); "Lão Rùa vẽ cho bạn cả đường lên tới đỉnh.".into() }
            (2, 0) => { self.hoi(0.22); "Rêu dai mà ngọt. Cả đội hồi 22% máu.".into() } (2, _) => { self.bay(1, Some(4)); "Múa càng cũng có bài có bản.".into() }
            (3, 0) => { self.cuu = true; self.vao_tran(); "Bụi rậm rung lên!".into() } (3, _) => { self.hoi(0.06); "Con cá nhỏ chạy thoát, vẫy đuôi chào.".into() }
            (4, 0) => { xau(self, 0.18); self.bay_phuc(2); "Hắn gật đầu, đưa tay ra.".into() } (4, _) => { self.tui.ngoc += 4.0; "Hắn ăn hết, để lại 4 ngọc trên lá sen.".into() }
            (5, 0) => { if !self.ph.is_empty() { self.ph.remove(0); } self.bay_phuc(2); "Sương nhận lấy, rồi mở bàn tay.".into() } (5, _) => { self.hoi(0.10); "Mở mắt ra, sương đã tan.".into() }
            (6, 0) => { xau(self, 0.08); self.tui.ngoc += 8.0; "Quả trứng ấm lên. Phượng băng tặng 8 ngọc.".into() } (6, _) => { self.hoi_yeu(0.40); "Bên trong gõ theo nhịp. Con yếu nhất tỉnh hẳn.".into() }
            (7, 0) => if ty < 0.62 { self.cong += 0.14; "Nước cờ hay! Rồng già cười, công cả đội thêm 14%.".into() } else { xau(self, 0.10); "Nước này dở quá. Rồng già lật bàn, cả đội mất 10% máu.".into() }, (7, _) => { self.no = true; "Trà nóng, tâm tĩnh. Trận sau cả đội đầy nộ.".into() }
            (8, 0) => { self.tui.xu = (self.tui.xu / 2.0).round(); self.bay_phuc(2); "Hàng thật giá thật, chú cười đủ răng.".into() } (8, _) => { self.hoi(0.15); "Nồi sạch bóng, được bát cháo. Cả đội hồi 15% máu.".into() }
            (9, 0) => { self.toc += 0.10; "Gió ù tai. Tốc độ cả đội thêm 10%.".into() } (9, _) => { self.hoi_yeu(0.40); "Đàn cá con vỗ tay. Con yếu nhất khỏe lại.".into() }
            (10, 0) => { xau(self, 0.05); self.bay_phuc(1); "Sân sạch không còn gì để quét. Con rối cúi chào.".into() } (10, _) => { let n = self.so(5.0); self.them("thao", t, n); format!("Con rối gói lá thật cẩn thận, kèm {} {}.", n, good_name("thao", t)) }
            (11, 0) => if ty < 0.58 { let s = self.ruong(2.0); format!("Chui vào kịp! {}", s) } else { xau(self, 0.14); "Núi ngồi xuống. Cả đội mất 14% máu.".into() }, (_, _) => { self.kh = 0.30; "Núi ngồi lại, che cho cả đội. Trận sau có khiên.".into() }
        }
    }
    /// lời khuyên của Lão Rùa: từ đây vùng tối cũng thấy hết đường
    fn xong_khuyen(&mut self) { self.lm = SO; }
    pub fn thay_het(&self) -> bool { self.lm == SO && !self.l().moi }
    fn quai(&self, ten: String, k: usize, h: f64, a: f64, boss: bool) -> Unit {
        let i = self.i; let c = MP[i].b.max(1); let ks = sp_keys(); let sp0 = ks[(i * 13 + k * 5 + self.di.len() * 3) % ks.len()]; let mut f = Fish::new(sp0); let rr = (c / 8).min(6) as usize; let s = sp(sp0); let hu = (i * 47 + k * 23) as f64 % 360.0;
        f.n = ten; f.g = Some(Gene { r: rr, hu: [hu, (hu + 40.0) % 360.0], h: vf(&s["h"]), t: vf(&s["t"]), d: vf(&s["d"]), p: vs(&s["p"]).into(), z: 1.0 + rr as f64 * 0.05, nm: String::new(), x: String::new(), bd: "hac".into() });
        f.cg = c.min(9); f.lv = c * 10; f.le = LE_KEYS[(i + self.di.len() + k * 2) % 5].into(); f.pn = "hung".into(); unit(f, [h.round().max(1.0), a, a * 0.55, 42.0 + c as f64 * 1.1], true, boss)
    }
    fn dich(&self, o: O) -> (Vec<Unit>, Vec<Luat>) {
        let i = self.i; let m = &MP[i]; let l = self.l(); let r = self.di.len().saturating_sub(1); let g = mb_foes(i).remove(0); let (dh, dc) = dk_suc(self.d); let an = self.an(); let them = |mut l: Vec<Luat>| { for x in &an { if !l.contains(x) { l.push(*x); } } l }; let le = 1.0 + (0.03 + l.leo) * r as f64; let bx = suc(i); let (hh, aa) = (g.max * bx.0 * dh * le, g.atk * bx.1 * dc * (1.0 + (le - 1.0) * 0.6)); let vi = r * 5 + self.di.last().copied().unwrap_or(0) as usize;
        match o {
            O::Trum => { let mut u = g; let c = &CH[i]; u.max = (hh * 0.95).round(); u.hp = u.max; u.hv = u.max; u.lin *= aa / u.atk; u.atk = aa; u.f.n = format!("Tàn ảnh {}", m.boss); let mut l = vec![u]; if self.d >= 4 { for k in 0..2 { l.push(self.quai(format!("Hộ vệ {}", m.mobs[k].to_lowercase()), k, hh * 0.07, aa * 0.20, false)); } } (l, them(c.l.to_vec())) }
            O::Tinh => { let ten = m.mobs[vi % 3]; const DT: [Luat; 7] = [Luat::Giap, Luat::Doc, Luat::Han, Luat::Loi, Luat::Cuong, Luat::Hoi, Luat::Phan]; (vec![self.quai(format!("{} tinh anh", ten), 0, hh * 0.46, aa * 0.86, true), self.quai(m.mobs[(vi + 1) % 3].into(), 1, hh * 0.09, aa * 0.26, false)], them(vec![DT[(i + vi) % 7]])) }
            _ => { let n = if r == 0 { 2 } else { 3 } + l.dong as usize; let nn = n as f64; let (h, a) = (hh * (0.26 + 0.03 * nn) / nn, aa * 0.66 / nn.powf(0.75)); ((0..n).map(|k| self.quai(m.mobs[(k + vi) % 3].into(), k, h, a, false)).collect(), vec![]) }
        }
    }
    /// các con còn đứng được (chỉ số trong `ids`)
    fn dung(&self, doi: &[Fish]) -> Vec<usize> { (0..self.hp.len().min(doi.len())).filter(|&j| self.hp[j] > 0.0).collect() }
    /// dựng trận cho ô đang đứng; `doi` cùng thứ tự với `ids`
    pub fn dung_tran(&self, doi: &[Fish]) -> Option<Battle> {
        if self.cho != TRAN { return None; } let o = self.o_day()?; let dg = self.dung(doi); if dg.is_empty() { return None; } let lu = self.lu_tran(); let mut l = Lp { cong: 0.0, ..lu.l }; match self.k { TINH => l.bao += 0.15, DUOC => l.doc += 0.008, THU => l.gian += 0.12, _ => {} } let p = self.pt(); let l0 = self.l(); let (fo, lt) = self.dich(o);
        let mut b = Battle::with_foes(0, dg.iter().map(|&j| doi[j].clone()).collect(), fo, None);
        for (u, &j) in b.u.iter_mut().filter(|u| !u.foe).zip(&dg) { u.max = (u.max * (1.0 + p.mau) * (1.0 - self.giam)).round().max(1.0); u.hp = (u.max * self.hp[j]).max(1.0); let c = 1.0 + p.cong + self.cong; u.atk *= c; u.lin *= c; u.spd *= 1.0 + p.toc + self.toc; if l0.no0 { u.rg = 0.0; } u.rg = (u.rg + p.no0 + if self.no { 100.0 } else { 0.0 }).min(100.0); u.sh = u.max * (p.kh + self.kh + self.dv); }
        for u in b.u.iter_mut() { u.max *= l.nang; u.hp *= l.nang; if u.foe { if self.k == BINH { u.sh = u.max * 0.25; } if self.k == BAO { u.spd *= 1.10; } } if l.nokh { u.sh = 0.0; } if u.foe && p.thieu > 0.0 { u.hp *= 1.0 - p.thieu; } u.hv = u.hp; }
        b.mt = l; b.pt = p; b.bc = Some(self.i); b.hs = self.hs; b.lim = 150.0; b.luat = luat::dang(&lt); if lu.tr { b.ban = Some((lu.t.into(), hex("#ffe08a"), 1.6, String::new())); } Some(b)
    }
    /// ghi kết quả trận; trả về lời báo
    pub fn xong_tran(&mut self, b: &Battle, thang: bool, doi: &[Fish]) -> String {
        if self.cho != TRAN { return String::new(); } let o = self.o_day().unwrap_or(O::Quai); let dg = self.dung(doi); for (u, &j) in b.u.iter().filter(|u| !u.foe).zip(&dg) { self.hp[j] = if u.hp <= 0.0 { 0.0 } else { (u.hp / u.max).clamp(0.02, 1.0) }; } self.hs |= b.hs; self.no = false; self.kh = 0.0; self.cuu = false; self.tran += 1;
        if !thang { for h in self.hp.iter_mut() { *h = 0.0; } self.cho = GUC; return "Cả đội gục giữa đường.".into(); }
        let l = self.l(); let p = self.pt(); self.cong += l.cong; if l.thang + p.xuan > 0.0 { self.hoi(l.thang + p.xuan); } let t = m_t(self.i); let mut s = vec![];
        let d = self.d; let ph = if self.k == DI { 1.0 } else { 0.5 }; let vl = |b: &mut Bi, k: &str, v: f64| { let n = b.so(v); b.them(k, t, n); format!("{} {}", n, good_name(k, t)) };
        match o {
            O::Trum => {
                s.push(self.xu(30.0 * ph)); match self.k {
                    DI => { s.push(vl(self, "hon", 2.0)); for _ in 0..1 + (d >= 3) as usize { s.push(self.rot_do(0.35)); } }
                    BINH => for _ in 0..[2, 2, 3, 4, 5][d] { s.push(self.rot_do(0.70)); },
                    TINH => s.push(self.rot_tinh(5.0)),
                    DUOC => { for (k, v) in [("hon", 5.0), ("khoang", 5.0), ("yd", 5.0), ("thao", 6.0)] { s.push(vl(self, k, v)); } for _ in 0..[1, 1, 2, 3, 5][d] { let j = self.rn.duoi(crate::loaikiep::THUONG_); let k = crate::loaikiep::vk_khoa(j); self.them(&k, t, 1); s.push(format!("1 {}", crate::loaikiep::vk_ten(j, t))); } }
                    THU => s.push(self.rot_bo(0.70)),
                    _ => { self.tui.cb += CB[d]; s.push(format!("{} mảnh {}", CB[d], crate::bo::DQ[self.i % 6].t)); s.push(self.rot_do(0.50)); }
                }
                let g = [2.0, 3.0, 5.0, 7.0, 10.0][d]; self.tui.ngoc += g; s.push(format!("{} ngọc", g)); let n = (self.rn.f() < [0.15, 0.25, 0.5, 1.0, 1.0][d]) as u32 + (d == 4) as u32; if n > 0 { self.tui.nbh += n; s.push(format!("{} Niết Bàn Hỏa", n)); } self.cho = THANG;
            }
            O::Tinh => {
                s.push(self.xu(10.0 * ph)); match self.k {
                    BINH => s.push(self.rot_do(0.50)), TINH => s.push(self.rot_tinh(1.0)), THU => s.push(self.rot_bo(0.16)), BAO => if self.rn.f() < 0.5 { s.push(self.rot_do(0.40)); },
                    DUOC => { s.push(vl(self, "hon", 2.0)); s.push(vl(self, "khoang", 2.0)); }
                    _ => { s.push(vl(self, "khoang", 2.0)); if self.rn.f() < 0.5 { self.them("hon", t, 1); s.push(format!("1 {}", good_name("hon", t))); } if self.rn.f() < 0.22 { s.push(self.rot_do(0.35)); } }
                } self.bay_phuc(2);
            }
            _ => { s.push(self.xu(4.0 * ph)); if self.k == TINH { s.push(self.rot_tinh(0.25)); } else if self.k == THU { s.push(self.rot_bo(0.06)); } else if self.rn.f() < 0.5 { let k = if self.rn.f() < 0.5 { "yd" } else { "khoang" }; s.push(vl(self, k, 1.0)); } if l.noph { self.cho = DUONG; } else { self.bay_phuc(1); } }
        }
        format!("Vào túi: {}.", s.join(", "))
    }
    // ---- máy tự đi: dùng để đoán cơ hội, quét nhanh và mô phỏng ----
    pub fn chon(&self) -> usize { let r = self.di.len(); let m = self.mau_tb(); let guc = self.hp.iter().any(|h| *h <= 0.0); let l = self.toi_duoc(); let diem = |c: usize| match self.b[r][c] { _ if !self.thay(r, c) => 0.5, O::Suoi => if guc && self.l().song { 1.3 } else { 1.15 - m }, O::Bia => 0.75, O::Tinh => if m > 0.62 && !guc { 0.85 } else { 0.05 }, O::Ruong => 0.55, O::La => 0.52, O::Quai => if m > 0.35 { 0.6 } else { 0.2 }, O::Trum => 1.0 }; l.iter().copied().max_by(|&a, &b| diem(a).partial_cmp(&diem(b)).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0) }
    pub fn chon_ph(&self) -> usize { let diem = |p: u8| { let q = &PH[p as usize]; let cung = self.ph.iter().filter(|&&x| PH[x as usize].e == q.e).count() as f64; q.h as f64 * 1.0 + cung * 0.75 + match p { 0 | 6 | 15 | 20 => 0.4, 19 | 14 | 9 => 0.5, 17 => -0.4, _ => 0.0 } + if p == 21 && self.l().nokh || p == 24 && self.l().nokh { -3.0 } else { 0.0 } }; (0..self.ba.len()).max_by(|&a, &b| diem(self.ba[a]).partial_cmp(&diem(self.ba[b])).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0) }
    /// đi tới khi hạ trấn thủ hoặc gục; `gia` là coi như trận nào cũng thắng (quét nhanh)
    pub fn tu_di(&mut self, doi: &[Fish], gia: bool) -> bool {
        for _ in 0..200 { match self.cho { DUONG => { let c = self.chon(); self.toi(c); } TRAN => { let Some(mut b) = self.dung_tran(doi) else { return false }; let mut n = 0; while !gia && b.end == 0 && n < 4000 { b.cut.0 = 0.0; b.step(0.06, true); n += 1; } let w = gia || b.end == 1; self.xong_tran(&b, w, doi); } PHUC => { let j = self.chon_ph(); self.lay(j); } CHUYEN => { let k = (self.mau_tb() < 0.55) as usize; self.chuyen(k); } THANG => return true, _ => return false } } false
    }
}

impl State {
    /// vùng đã tới trong truyện thì vào được
    pub fn bi_mo(&self, i: usize) -> bool { i <= self.chi() }
    pub fn dv_sao(&self, i: usize) -> u8 { self.dvt.get(i).copied().unwrap_or(0) }
    /// độ khó Di Tích đang mở: qua độ khó trước mới tới độ khó sau
    pub fn bi_do(&self, i: usize) -> usize { (self.dv_sao(i) as usize).min(4) }
    pub fn bi_con(&self) -> u32 { if self.bis.0 == today() { LUOT.saturating_sub(self.bis.1) } else { LUOT } }
    /// tổng tác dụng của một loại di vật
    pub fn dvx(&self, k: &str) -> f64 { DV.iter().enumerate().filter(|(_, d)| d.k == k).map(|(i, d)| d.v * dv_he(self.dv_sao(i))).sum::<f64>().min(if k == "bc" { 0.35 } else { 1e9 }) }
    /// đội của chuyến đi theo đúng thứ tự; con đã rời tông môn thì coi như gục
    pub fn bi_doi(&mut self) -> Vec<Fish> { let Some(b) = self.bi.as_ref() else { return vec![] }; let ids = b.ids.clone(); let mut o = vec![]; for (j, id) in ids.iter().enumerate() { match self.find(id) { Some(i) => o.push(self.fish[i].clone()), None => { if let Some(b) = self.bi.as_mut() { b.hp[j] = 0.0; if b.cho == TRAN && b.hp.iter().all(|h| *h <= 0.0) { b.cho = GUC; } } o.push(Fish::new("bay")); } } } o }
    /// một chuyến mới với đội ra trận, chưa ghi vào tông môn
    pub fn bi_thu(&self, i: usize, k: usize, d: usize, hat: u64) -> (Bi, Vec<Fish>) { let l = self.team_a(); let ids = l.iter().map(|&j| self.fish[j].id.clone()).collect(); (Bi::moi(i, k, d, self.ch as usize, hat, ids, self.dvx("bc")), l.iter().map(|&j| self.fish[j].clone()).collect()) }
    pub fn bi_vao(&mut self, i: usize, k: usize, d: usize) -> bool {
        self.cho_doi_an(); if self.bi.is_some() || self.bi_khoa(i, k, d).is_some() || self.bi_con() == 0 || self.team_a().is_empty() { return false; }
        let (b, _) = self.bi_thu(i, k, d, now_ms() as u64 ^ (i as u64) << 48 ^ (macroquad::rand::rand() as u64) << 16); for j in self.team_a() { let f = &mut self.fish[j]; f.hg = (f.hg - 6.0).max(10.0); } self.bi_dem(k); self.bi = Some(b); true
    }
    fn bi_dem(&mut self, k: usize) { if k == BAO { self.cbn = so_ngay(); } let d = today(); if self.bis.0 != d { self.bis = (d, 0); } self.bis.1 += 1; self.st_add("bi", 1.0); }
    /// kết thúc chuyến: đổ túi vào kho. Thắng thì nhận di vật (sao mới), gục thì chỉ giữ được một nửa. Trả về (các món, sao mới nếu có)
    pub fn bi_ket(&mut self) -> (Vec<(String, String)>, Option<(usize, u8)>) {
        let Some(b) = self.bi.take() else { return (vec![], None) }; let l = b.l(); let g = if b.cho == GUC { if l.mat { 0.0 } else { 0.5 } } else { 1.0 }; let t = m_t(b.i); let mut o = vec![]; let x = (b.tui.xu * g).round(); if x > 0.0 { self.add_l(x, GT[t]); o.push((format!("xu{}", GT[t]), format!("{} {}", fmt_num(x), CU[GT[t]]))); }
        let d5 = b.d.min(4); let moi = b.cho == THANG && b.k == DI && self.dv_sao(b.i) <= b.d as u8; let (q, qh) = if moi { ([10.0, 15.0, 30.0, 50.0, 100.0][d5], [0, 1, 2, 3, 5][d5]) } else { (0.0, 0) }; // lần đầu qua độ khó này được thêm ngọc và Niết Bàn Hỏa
        let n = (b.tui.ngoc * g).ceil() + q; if n > 0.0 { self.ngoc += n; o.push(("ngoc".into(), format!("{} ngọc", n))); } let h = (b.tui.nbh as f64 * g).floor() as u32 + qh; if h > 0 { self.nbh += h; o.push(("nbh".into(), format!("{} Niết Bàn Hỏa", h))); }
        for (k, tt, n) in &b.tui.kho { let n = (*n as f64 * g).ceil() as i64; if n > 0 { self.put(k, *tt, n); o.push((ten_kho(k, *tt), format!("{} {}", n, ten_vat(k, *tt)))); } } for (j, e) in b.tui.eq.iter().enumerate() { if g < 1.0 && (g <= 0.0 || j % 2 == 1) { continue; } o.push((e.hinh(), format!("{} {}", e.ten(), rk_name(e.r)))); self.bag.push(e.clone()); }
        let tr = b.di.len() as f64 / TANG as f64; for id in &b.ids { if let Some(i) = self.find(id) { let f = &mut self.fish[i]; let x = f.need() * 0.14 * tr; State::add_exp(f, x); f.tm += 2.0; } }
        if b.cho == THANG { let n = [1.0, 1.0, 2.0, 3.0, 4.0][d5] + if moi { [1.0, 2.0, 4.0, 6.0, 12.0][d5] } else { 0.0 }; self.ti += n; o.push(("ti".into(), format!("{} Thiên Ti", n))); }
        if b.cho == THANG && b.k != DUOC { let j = (r() * crate::loaikiep::THUONG_ as f64) as usize % crate::loaikiep::THUONG_; let n = if b.d >= 3 { 2 } else { 1 }; self.put(&crate::loaikiep::vk_khoa(j), t, n); o.push((crate::loaikiep::vk_khoa(j), format!("{} {}", n, crate::loaikiep::vk_ten(j, t)))); }
        let th = (b.tui.tinh * g).round() + if b.cho == THANG { (20.0 * 1.6f64.powi(t as i32) * DK[d5].3 * if b.k == DI { 1.0 } else { 0.5 }).round() } else { 0.0 }; if th > 0.0 { self.tinh += th; o.push(("khoang4".into(), format!("{} tinh hoa", fmt_num(th)))); }
        let n = (b.tui.bo as f64 * g).floor() as i64; if n > 0 { self.bo_them(b.bo, n); o.push(("f_thuyquan".into(), format!("{} mảnh {}", n, crate::bo::BO[b.bo.clamp(1, 8)].t))); } let n = (b.tui.cb as f64 * g).floor() as i64; if n > 0 { let s = self.dq_them(b.i % 6, n); o.push((format!("dq{}", b.i % 6), s)); } if b.cho == THANG { self.bi_ghi(b.i, b.k, b.d as u8 + 1); }
        let mut sao = None; if b.cho == THANG { self.st_add("bithang", 1.0); let s = b.d as u8 + 1; if moi { if self.dvt.len() < SO { self.dvt.resize(SO, 0); } self.dvt[b.i] = s; sao = Some((b.i, s)); self.push_mods(); } } (o, sao)
    }
    /// quét nhanh độ khó đã qua: tính quà như đi hết một chuyến, không phải đánh
    pub fn bi_quet(&mut self, i: usize, k: usize, d: usize) -> Vec<(String, String)> { if self.bi.is_some() || d > QUET_D || (d as u8) >= self.bi_qua(i, k) || self.bi_khoa(i, k, d).is_some() || self.bi_con() == 0 || self.team_a().is_empty() { return vec![]; } let (mut b, doi) = self.bi_thu(i, k, d, now_ms() as u64); if !b.tu_di(&doi, true) { return vec![]; } self.bi_dem(k); self.bi = Some(b); self.bi_ket().0 }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn doi(cg: u32) -> Vec<Fish> { ["koi", "rong", "vang"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.id = format!("t{}", j); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.le = ["moc", "tho", "hoa"][j].into(); f.g = Some(crate::fx::demo_gene(k, 4, "scale", "", 0.0)); f }).collect() }
    #[test]
    fn hat_giong_co_dinh() { let mut r = Rn(0); assert_eq!([r.u(), r.u(), r.u()], [0xE220_A839_7B1D_CDAF, 0x6E78_9E6A_A1B9_65F4, 0x06C4_5D18_8009_454F]); }
    #[test]
    fn ban_do_di_duoc() { // 300 hạt mỗi vùng: ô nào cũng có lối vào và lối ra, đường không cắt nhau, luật vùng giữ đúng, cùng hạt cùng bản đồ
        for i in 0..SO { let l = LU[i].l; let mut khac = std::collections::HashSet::new(); for h in 0..300u64 { let (b, n) = ve_ban_do(&mut Rn(h), &l); assert!((b.clone(), n.clone()) == ve_ban_do(&mut Rn(h), &l)); khac.insert(format!("{:?}{:?}", b, n)); assert_eq!(b.len(), TANG); assert_eq!(b[TANG - 1], vec![O::Trum]); assert!(b[0].iter().all(|o| *o == O::Quai));
            for r in 0..TANG - 1 { assert!((2..=3).contains(&b[r].len())); let mut vao = vec![0; b[r + 1].len()]; let mut cuoi = 0; for e in &n[r] { assert!(!e.is_empty()); assert!(l.noi || e[0] >= cuoi, "đường cắt nhau"); cuoi = *e.last().unwrap(); for &x in e { vao[x as usize] += 1; } } assert!(vao.iter().all(|v| *v > 0), "ô không có lối vào"); }
            let suoi = b.iter().flatten().filter(|o| **o == O::Suoi).count(); if l.suoi0 { assert_eq!(suoi, 0); } else { assert!(b[3].contains(&O::Suoi) && b[5].contains(&O::Suoi)); } }
            assert!(khac.len() > 285, "vùng {} ít bản đồ khác nhau: {}", i, khac.len()); }
    }
    #[test]
    fn di_het_chuyen() { // mọi vùng, mọi độ khó: chuyến nào cũng có hồi kết, máu và phúc hợp lệ; đọc lại từ bản lưu vẫn như cũ
        macroquad::rand::srand(3); let mut thang = 0; for i in 0..SO { let mut d = doi(MP[i].b.max(1) + 6); for f in d.iter_mut() { f.hb = 5; } for k in 0..5 { // năm lần niết bàn, thay cho pháp bảo của người chơi thật
            for h in 0..4u64 { let mut b = Bi::moi(i, h as usize % 4, k, 25, h * 77 + i as u64, d.iter().map(|f| f.id.clone()).collect(), 0.1); let mut n = 0;
            while b.cho != THANG && b.cho != GUC { n += 1; assert!(n < 120, "vùng {} đi mãi", i); assert!(b.hp.iter().all(|h| (0.0..=1.0).contains(h))); let mut p = b.ph.clone(); p.sort(); p.dedup(); assert_eq!(p.len(), b.ph.len(), "phúc trùng"); if n % 3 == 0 { let s = serde_json::to_string(&b).unwrap(); b = serde_json::from_str(&s).unwrap(); }
                match b.cho { DUONG => { let l = b.toi_duoc(); assert!(!l.is_empty()); let c = l[n % l.len()]; b.toi(c); } TRAN => { let mut t = b.dung_tran(&d).unwrap(); let mut m = 0; while t.end == 0 && m < 9000 { t.cut.0 = 0.0; t.step(0.05, true); m += 1; } assert!(t.end > 0, "trận không dứt, vùng {}", i); let w = t.end == 1; b.xong_tran(&t, w, &d); } PHUC => { assert!((1..=b.l().phuc).contains(&b.ba.len())); if n % 5 == 0 { b.bo_phuc(); } else { let j = n % b.ba.len(); b.lay(j); } } _ => { b.chuyen(n % 2); } } }
            if b.cho == THANG { thang += 1; assert_eq!(b.di.len(), TANG); assert!(b.tui.xu > 0.0 && b.tui.ngoc > 0.0); } } } } assert!((25..400).contains(&thang), "chọn bừa mà thắng {} chuyến trong 500", thang);
    }
    #[test]
    fn suc_dich_co_dinh() { // đội mạnh lên bao nhiêu thì quái bí cảnh vẫn vậy; boss thế giới thì mạnh theo đội, mỗi ngày đo một lần
        macroquad::rand::srand(9); let suc = |hb: u32| { let mut s = State::default(); s.fish = doi(20); for f in s.fish.iter_mut() { f.hb = hb; } s.team = s.fish.iter().map(|f| f.id.clone()).collect(); s.ch = 6; let (mut b, d) = s.bi_thu(2, 0, 2, 5); b.cho = TRAN; b.di = vec![0; TANG]; let t = b.dung_tran(&d).unwrap(); (t.u.iter().filter(|u| u.foe).map(|u| u.max).sum::<f64>(), d, s) }; let (a, _, _) = suc(0); let (b, d, mut s) = suc(60); assert_eq!(a, b);
        assert_eq!(trum_suc(3, &d, 0.0), (1.0, 1.0), "boss chương phải giữ đúng sức"); s.tg_do(&d); assert!(s.tgd.h > 1.0); let c = s.tgd.h; s.fish[0].hb = 0; s.tg_do(&d); assert_eq!(s.tgd.h, c, "đo một lần mỗi ngày");
    }
    #[test]
    #[ignore]
    fn do_nhanh() { // mở trang Bí cảnh tốn bao nhiêu thời gian để đoán cơ hội
        for (cg, hb, i) in [(7u32, 14u32, 2usize), (7, 0, 3), (20, 5, 9), (45, 30, 24)] { let mut s = State::default(); s.fish = doi(cg); for f in s.fish.iter_mut() { f.hb = hb; f.s = vec![90.0; 6]; } s.team = s.fish.iter().map(|f| f.id.clone()).collect(); s.ch = i as u32; for d in [1usize, 2, 4] { let t = std::time::Instant::now(); let mut w = 0; for h in 0..8u64 { let (mut b, f) = s.bi_thu(i, 0, d, h * 7919 + 11); if b.tu_di(&f, false) { w += 1; } } let b = t.elapsed().as_secs_f64() * 1000.0; println!("cg {} vùng {} độ khó {}: tám chuyến {:.1} ms (thắng {})", cg, i + 1, d, b, w); } }
    }
    /// Đội vừa đủ sức ở độ khó Thường (thắng 65%) thì qua được mấy phần ở các độ khó khác, ở từng cửa; và phải mạnh gấp mấy lần mới thắng một nửa. MP_VUNG=vùng,vùng
    #[test]
    #[ignore]
    fn can_bang_do_kho() {
        macroquad::rand::srand(4); let lan: u64 = std::env::var("MP_LAN").ok().and_then(|v| v.parse().ok()).unwrap_or(60); let vung: Vec<usize> = std::env::var("MP_VUNG").unwrap_or("0,4,9,14,19,24".into()).split(',').map(|x| x.parse().unwrap()).collect(); let cua = std::env::var("MP_CUA").is_ok();
        let mk = |i: usize, x: f64, m: u64| -> Vec<Fish> { let le = [["kim", "moc", "thuy"], ["hoa", "tho", "moc"], ["thuy", "hoa", "kim"], ["moc", "moc", "tho"]][m as usize % 4]; let mut l = doi(MP[i].b.max(1)); for (j, f) in l.iter_mut().enumerate() { f.le = le[j].into(); f.s = vec![60.0; 6]; for k in [0usize, 1, 3] { f.s[k] = 60.0 * x; } } l };
        let ti = |i: usize, k: usize, d: usize, x: f64| -> f64 { let mut w = 0; for h in 0..lan { let f = mk(i, x, h); let mut b = Bi::moi(i, k, d, 25, h * 977 + 3, f.iter().map(|q| q.id.clone()).collect(), 0.0); if b.tu_di(&f, false) { w += 1; } } w as f64 / lan as f64 };
        let tim = |i: usize, k: usize, d: usize, m: f64| -> f64 { let (mut lo, mut hi) = (0.05f64, 400.0f64); for _ in 0..10 { let x = (lo * hi).sqrt(); if ti(i, k, d, x) >= m { hi = x; } else { lo = x; } } (lo * hi).sqrt() };
        for i in vung { let x = tim(i, 0, 1, 0.65); if cua { println!("vùng {:>2}: {}", i + 1, (0..6).map(|k| format!("{} {}", LO[k].t, (0..5).map(|d| format!("{:.0}", ti(i, k, d, x) * 100.0)).collect::<Vec<_>>().join("/"))).collect::<Vec<_>>().join(" | ")); } else { println!("vùng {:>2} (x{:.2}): {}", i + 1, x, (0..5).map(|d| format!("{} {:.0}% cần x{:.2}", DK[d].0, ti(i, 0, d, x) * 100.0, tim(i, 0, d, 0.5) / x)).collect::<Vec<_>>().join(" | ")); } }
    }
    #[test]
    fn di_vat_va_luot() { let mut s = State::default(); s.fish = doi(20); s.team = s.fish.iter().map(|f| f.id.clone()).collect(); s.ch = 3; assert!(s.bi_mo(3) && !s.bi_mo(4)); assert!(!s.bi_vao(0, 0, 1)); assert!(s.bi_vao(0, 0, 0)); assert_eq!(s.bi_con(), LUOT - 1); assert!(!s.bi_vao(1, 0, 0)); let d = s.bi_doi(); s.bi.as_mut().unwrap().tu_di(&d, true); let (l, sao) = s.bi_ket(); assert!(!l.is_empty()); assert_eq!(sao, Some((0, 1))); assert_eq!(s.dv_sao(0), 1); assert!(s.dvx("cong") > 0.0 && s.bi.is_none());
        assert!(!s.bi_quet(0, 0, 0).is_empty()); assert!(s.bi_quet(0, 0, 1).is_empty()); assert!(s.bi_vao(0, 0, 1)); s.bi.as_mut().unwrap().cho = GUC; s.bi.as_mut().unwrap().tui.xu = 100.0; let x = s.xu; s.bi_ket(); assert_eq!(s.xu, x + 50.0); assert_eq!(s.bi_con(), LUOT - 3); }
    #[test]
    fn du_bieu_tuong_bi_canh() { for n in LU.iter().map(|l| l.bi).chain(PH.iter().map(|p| p.bi)).chain([O::Quai, O::Tinh, O::Ruong, O::Suoi, O::Bia, O::La, O::Trum].iter().map(|o| o.ten().0)) { assert!(crate::da::o_bt(n).is_some(), "thiếu biểu tượng {}", n); } for c in CL.iter().filter(|c| !c.sp.is_empty()) { assert!(quai::co(c.sp).0 > 0.0, "thiếu tranh {}", c.sp); } for i in 0..SO { assert!(dv_mo(i, 5).len() > 8); } }
}
