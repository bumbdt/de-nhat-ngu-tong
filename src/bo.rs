// Trang bị: chỉ số gốc theo phẩm, cấp của món, ẩn văn mở khi cường hóa cao, thưởng mặc theo bộ, chí bảo độc bản.
// Mọi thứ quy về `Pt` (cùng loại với phúc của bí cảnh) gắn trên từng con khi ra trận, nên trận đấu chỉ đọc một chỗ.
use crate::battle::Battle;
use crate::bicanh::Pt;
use super::*;
use crate::vfx::Vk;

/// chỉ số gốc của món cấp 1 theo phẩm: mỗi phẩm hơn phẩm trước từ một phần ba tới gấp rưỡi
pub const NEN: [f64; 7] = [8.0, 15.0, 23.0, 33.0, 46.0, 62.0, 82.0];
/// cấp cao nhất của món theo phẩm
pub const CAP: [u32; 7] = [10, 15, 20, 25, 30, 40, 50];
/// số dòng ẩn văn theo phẩm; dòng thứ n mở ở cường hóa MO[n]
pub const DONG: [usize; 7] = [0, 1, 1, 2, 2, 3, 3];
pub const MO: [u32; 3] = [5, 10, 15];
/// ẩn văn mạnh gấp mấy lần Linh phẩm
const AX: [f64; 7] = [0.0, 1.0, 1.4, 1.9, 2.5, 3.2, 4.0];
/// loại ẩn văn: câu ghi, trị số ở Linh phẩm (phần trăm)
pub const AV: [(&str, f64); 13] = [("Bạo kích", 1.5), ("Bạo kích đau thêm", 5.0), ("Tuyệt kỹ mạnh thêm", 2.5), ("Hút máu", 0.8), ("Giảm sát thương phải nhận", 0.9), ("Đánh kẻ dưới 35% máu đau thêm", 4.0), ("Đánh kẻ trên 70% máu đau thêm", 3.0), ("Máu", 1.6), ("Công và linh lực", 1.6), ("Tốc độ", 1.2), ("Hồi máu mỗi giây", 0.06), ("Nộ tích nhanh hơn", 2.5), ("Khiên lúc vào trận", 1.5)];
/// món nặng về đánh hay về đỡ thì dễ ra dòng hợp với nó
const HOP: [&[u8]; 6] = [&[0, 1, 2, 5, 6, 8], &[4, 7, 10, 12], &[2, 8, 11, 1], &[9, 3, 7, 11], &[2, 11, 0, 8], &[7, 10, 3, 12, 4]];

pub struct Bo { pub t: &'static str, /** tranh linh thú, màu, màu lõi */ pub sp: &'static str, pub c: u32, pub c2: u32, /** tác dụng khi đủ 2, 4, 6 món ở Hoàng phẩm */ pub m: [&'static str; 3] }
const fn b(t: &'static str, sp: &'static str, c: u32, c2: u32, m: [&'static str; 3]) -> Bo { Bo { t, sp, c, c2, m } }
pub const DE: usize = 9;
pub const BO: [Bo; 10] = [
    b("", "", 0, 0, ["", "", ""]),
    b("Thanh Long", "rong", 0x3fe0a0, 0xd8ffe8, ["Công và linh lực +{10}%", "Bạo kích +{12}%", "Bạo kích phóng long ảnh, đánh lan {40}% sát thương sang kẻ khác"]),
    b("Bạch Hổ", "ho", 0xb8d4ff, 0xffffff, ["Tốc độ +{10}%", "Bạo kích đau thêm {40}%", "Kẻ dưới 35% máu chịu thêm {50}%, hạ gục một con thì đầy nộ ngay"]),
    b("Chu Tước", "phuong", 0xff5a24, 0xffe08a, ["Tuyệt kỹ mạnh thêm {12}%", "Đòn thường có {25}% đốt địch 3 giây", "Gục lần đầu thì niết bàn, đứng dậy với {50}% máu"]),
    b("Huyền Vũ", "quy", 0x3f86e0, 0xc8ecff, ["Máu +{15}%", "Giảm {12}% sát thương phải nhận", "Vào trận có khiên {40}% máu, khiên vỡ thì nổ vào cả phe địch"]),
    b("Kỳ Lân", "lan", 0xffc040, 0xfff4c0, ["Nộ tích nhanh hơn {15}%", "Mỗi giây hồi {0.8}% máu", "Cứ 8 giây cả đội hồi {5}% máu"]),
    b("Cổ Thụ", "cay", 0x6ae070, 0xe8ffc0, ["Máu +{10}%", "Hút máu {8}%", "Dội lại {30}% đòn thường phải nhận, giảm thêm {10}% sát thương"]),
    b("Côn Bằng", "con", 0x58bcff, 0xe0f8ff, ["Công, linh lực và máu +{8}%", "Tuyệt kỹ mạnh thêm {25}%", "Tung tuyệt kỹ xong có {35}% đầy nộ lại ngay"]),
    b("Nguyệt Ảnh", "nguyet", 0xb080ff, 0xf4e4ff, ["Tốc độ +{8}%", "Tránh đòn thêm {8}%", "Tránh đòn thêm {6}%, tránh được thì đòn kế chắc chắn bạo kích"]),
    b("Đệ Nhất Ngư Tông", "yngu", 0xffb84a, 0xfff0c0, ["Mọi chỉ số +{8}%", "Vào trận đầy nộ", "Cứ 12 giây vạn ngư triều tông, cả phe địch chịu {80}% công"]),
];
/// chí bảo độc bản, mỗi ô một món, cả game chỉ có một: tên, tác dụng riêng, tích truyện
pub struct Dq { pub t: &'static str, pub m: &'static str, pub y: &'static str }
pub const DQ: [Dq; 6] = [
    Dq { t: "Vảy Ngược", m: "Bạo kích +10%, bạo kích còn đánh lan 40% sang kẻ khác", y: "Chiếc vảy mọc ngược duy nhất trên mình rồng già. Nó tự bứt ra đưa cho bạn, bảo từ nay không cần giận nữa." },
    Dq { t: "Vạn Ngư Giáp", m: "Giảm 12% sát thương, vào trận có khiên 20% máu", y: "Một vạn con cá nhỏ từng được tông môn thả về sông, nay bơi ngược lên kết thành giáp." },
    Dq { t: "Giọt Nước Đầu Tiên", m: "Cứ 8 giây cả đội hồi 5% máu", y: "Mọi con sông đều bắt đầu từ nó. Ghé mắt nhìn, bên trong có con cá voi đang hát." },
    Dq { t: "Áo Đêm Không Trăng", m: "Tránh đòn thêm 10%, tránh được thì đòn kế chắc chắn bạo kích", y: "Tiểu Hà may từ một đêm mất điện. Mấy con sứa là nó thêu thêm cho đỡ tối." },
    Dq { t: "Vương Miện San Hô", m: "Tung tuyệt kỹ xong có 30% đầy nộ lại ngay", y: "Rạn san hô cuối cùng đồng ý làm vương miện, với điều kiện đàn cá ngựa được ở lại." },
    Dq { t: "Nửa Mảnh Gương Hồ", m: "Gục lần đầu thì đứng dậy với 50% máu", y: "Lão Rùa giữ nửa kia. Hai nửa soi vào nhau sẽ thấy cái hồ của ngày đầu tiên." },
];
/// số mảnh để ghép một chí bảo
pub const MANH: i64 = 60;

fn ng() -> f64 { r() }
fn r01(x: u8) -> f64 { 0.70 + 0.60 * x as f64 / 100.0 }
/// bậc của thưởng bộ theo phẩm kém nhất trong các món cùng bộ
fn bx(r: usize) -> f64 { [0.5, 0.6, 0.78, 1.0, 1.15, 1.3, 1.5][r.min(6)] }
impl Equip {
    pub fn cap(&self) -> u32 { CAP[self.r.min(6)] }
    pub fn cv(&self) -> u32 { self.l.clamp(1, self.cap()) }
    /// trị số chính khi đã tính cấp và cường hóa
    pub fn val(&self) -> f64 { (self.v * (1.0 + 0.015 * (self.cv() - 1) as f64 + 0.10 * self.p as f64) * (1.0 + 0.02 * self.g as f64)).round() }
    /// so với món trung bình cùng phẩm
    pub fn tot(&self) -> f64 { self.v / NEN[self.r.min(6)] }
    pub fn ten(&self) -> String { if self.d > 0 { DQ[self.i.min(5)].t.into() } else if self.b > 0 && (self.b as usize) < DE { format!("{} {}", BO[self.b as usize].t, EQN[self.i].to_lowercase()) } else { EQN[self.i].into() } }
    pub fn hinh(&self) -> String { if self.d > 0 { format!("dq{}", self.i) } else { format!("eq{}{}", self.i, self.r) } }
    /// bậc dùng để vẽ ô: chí bảo đứng trên Tiên phẩm
    pub fn bac(&self) -> usize { if self.d > 0 { 7 } else { self.r } }
    /// các dòng ẩn văn: (loại, trị số phần trăm, mở ở cường hóa mấy)
    pub fn dong(&self) -> Vec<(usize, f64, u32)> { self.a.iter().take(DONG[self.r.min(6)]).enumerate().map(|(n, &(k, q))| { let k = (k as usize).min(AV.len() - 1); (k, AV[k].1 * AX[self.r.min(6)] * r01(q), MO[n.min(2)]) }).collect() }
    /// tinh hoa cần để lên một cấp
    pub fn len(&self) -> f64 { ([1.0, 2.0, 3.0, 5.0, 8.0, 12.0, 18.0][self.r.min(6)] * (1.0 + 0.25 * self.cv() as f64)).ceil() }
    /// tinh hoa nhận khi phân giải: phần của món và tám phần mười số đã bỏ vào để lên cấp
    pub fn ra(&self) -> f64 { let mut e = self.clone(); let mut da = 0.0; for l in 1..self.cv() { e.l = l; da += e.len(); } ([1.0, 3.0, 7.0, 15.0, 32.0, 70.0, 150.0][self.r.min(6)] * (1.0 + 0.1 * self.p as f64) + da * 0.8).round() }
}
/// một món mới: gốc theo phẩm, chênh nhau tối đa một phần năm; từ Thánh phẩm có thể thuộc một bộ
pub fn moi(i: usize, r: usize, q: f64, co_bo: f64) -> Equip {
    let r = r.min(6); let mut e = Equip { i, r, v: (NEN[r] * (0.90 + 0.25 * q)).round(), l: 1, m: 1, ..Default::default() }; an_van(&mut e); if r >= 2 && ng() < co_bo { e.b = 1 + macroquad::rand::gen_range(0, 8) as u8; } crate::linhtinh::gan(&mut e, "", &mut || ng()); e
}
/// bốc ba dòng ẩn văn khác nhau
fn an_van(e: &mut Equip) { e.a.clear(); while e.a.len() < 3 { let k = if r() < 0.7 { let l = HOP[e.i.min(5)]; l[macroquad::rand::gen_range(0, l.len() as i32) as usize] } else { macroquad::rand::gen_range(0, AV.len() as i32) as u8 }; if e.a.iter().all(|x| x.0 != k) { e.a.push((k, (r() * 100.0) as u8)); } } }
pub fn chi_bao(i: usize) -> Equip { let mut e = moi(i, 6, 1.0, 0.0); e.v = (NEN[6] * 1.30).round(); e.b = DE as u8; e.d = 1; e.h = 0; e.n = 0; for x in e.a.iter_mut() { x.1 = 100; } e }
/// món của bản cũ: giữ nguyên phần hơn kém của nó, đổi sang thang mới
pub fn doi_cu(e: &mut Equip) { if e.m >= 1 { return; } e.r = e.r.min(6); let q = (e.v / (7.0 + 7.0 * e.r as f64)).clamp(0.8, 1.9); e.v = (NEN[e.r] * q).round(); e.l = 1; e.m = 1; if e.a.is_empty() { an_van(e); } if e.r >= 2 && e.b == 0 && r() < 0.35 { e.b = 1 + macroquad::rand::gen_range(0, 8) as u8; } }

/// số món và phẩm kém nhất của từng bộ đang mặc
pub fn dem(f: &Fish) -> Vec<(usize, usize, usize)> { let mut o: Vec<(usize, usize, usize)> = vec![]; for e in f.eq.values().filter(|e| e.b > 0) { let k = (e.b as usize).min(DE); match o.iter_mut().find(|x| x.0 == k) { Some(x) => { x.1 += 1; x.2 = x.2.min(e.r); } None => o.push((k, 1, e.r)) } } o.sort_by(|a, b| b.1.cmp(&a.1)); if let Some(x) = o.first_mut() { if f.eq.values().any(|e| e.n as usize == crate::linhtinh::VANTUONG && e.b as usize != x.0) { x.1 = (x.1 + 1).min(6); } } o }
/// câu ghi một mức thưởng của bộ, số đã nhân theo phẩm
pub fn bo_ta(k: usize, j: usize, r: usize) -> String { let s = BO[k].m[j]; let (Some(a), Some(z)) = (s.find('{'), s.find('}')) else { return s.into() }; let _ = z; let mut o = String::new(); let mut c = s; let _ = a; while let (Some(a), Some(z)) = (c.find('{'), c.find('}')) { o += &c[..a]; let v: f64 = c[a + 1..z].parse().unwrap_or(0.0); o += &crate::linhvan::pt(v * bx(r)); c = &c[z + 1..]; } o + c }

/// tổng tác dụng của trang bị trên người một con
pub fn tong(f: &Fish) -> Pt {
    let mut p = Pt::default(); if f.eq.is_empty() { return p; }
    for e in f.eq.values() {
        for (k, v, mo) in e.dong() { if e.p < mo { continue; } let v = v / 100.0; match k { 0 => p.bao += v, 1 => p.baos += v, 2 => p.tky += v, 3 => p.hut += v, 4 => p.giap += v, 5 => p.ket += v, 6 => p.day += v, 7 => p.mau += v, 8 => p.cong += v, 9 => p.toc += v, 10 => p.giay += v, 11 => p.nog += v, _ => p.kh += v } }
        if e.d > 0 { match e.i { 0 => { p.bao += 0.10; p.lan += 0.40; } 1 => { p.giap += 0.12; p.kh += 0.20; } 2 => p.chia += 0.05, 3 => { p.ne += 10.0; p.dn = true; } 4 => p.lap += 0.30, _ => p.hsr = p.hsr.max(0.50) } }
    }
    for (k, n, r) in dem(f) {
        let x = bx(r); let (b2, b4, b6) = (n >= 2, n >= 4, n >= 6);
        match k {
            1 => { if b2 { p.cong += 0.10 * x; } if b4 { p.bao += 0.12 * x; } if b6 { p.lan += 0.40 * x; } }
            2 => { if b2 { p.toc += 0.10 * x; } if b4 { p.baos += 0.40 * x; } if b6 { p.ket += 0.50 * x; p.gie = true; } }
            3 => { if b2 { p.tky += 0.12 * x; } if b4 { p.dot += 0.25 * x; } if b6 { p.hsr = p.hsr.max(0.50 * x); } }
            4 => { if b2 { p.mau += 0.15 * x; } if b4 { p.giap += 0.12 * x; } if b6 { p.kh += 0.40 * x; p.ch[4] = true; } }
            5 => { if b2 { p.nog += 0.15 * x; } if b4 { p.giay += 0.008 * x; } if b6 { p.chia += 0.05 * x; } }
            6 => { if b2 { p.mau += 0.10 * x; } if b4 { p.hut += 0.08 * x; } if b6 { p.gai += 0.30 * x; p.giap += 0.10 * x; } }
            7 => { if b2 { p.cong += 0.08 * x; p.mau += 0.08 * x; } if b4 { p.tky += 0.25 * x; } if b6 { p.lap += 0.35 * x; } }
            8 => { if b2 { p.toc += 0.08 * x; } if b4 { p.ne += 8.0 * x; } if b6 { p.ne += 6.0 * x; p.dn = true; } }
            _ => { if b2 { p.cong += 0.08 * x; p.mau += 0.08 * x; p.toc += 0.08 * x; } if b4 { p.no0 += 100.0; } if b6 { p.mua += 0.80 * x; } }
        }
    }
    crate::linhtinh::vao(f, &mut p); p.bao = p.bao.min(0.50); p.giap = p.giap.min(0.55); p.hut = p.hut.min(0.30); p.ne = p.ne.min(30.0); p.hsr = p.hsr.min(0.9); p.lap = p.lap.min(0.6); p.giay = p.giay.min(0.03); p
}
/// phần sức không nằm trong bốn chỉ số, cộng vào chiến lực
pub fn cp_x(p: &Pt) -> f64 { 1.0 + p.bao * 0.55 + p.baos * 0.14 + p.tky * 0.40 + p.hut * 0.9 + p.giap * 0.75 + p.ket * 0.16 + p.day * 0.14 + p.giay * 7.0 + p.nog * 0.25 + p.kh * 0.35 + p.lan * 0.22 + p.dot * 0.12 + p.gai * 0.20 + p.lap * 0.30 + p.ne * 0.0045 + p.hsr * 0.35 + p.chia * 1.6 + p.mua * 0.16 + if p.gie { 0.03 } else { 0.0 } + if p.dn { 0.03 } else { 0.0 } + p.no0 * 0.0004 + crate::linhtinh::suc(p) }

impl Battle {
    /// phúc của cả đội cộng trang bị của con a
    pub fn pt_cua(&self, a: usize) -> Pt { if self.u[a].foe { Pt::default() } else { self.pt.cong_(&self.u[a].pt) } }
    /// lúc vào trận: khiên và nộ từ trang bị
    pub fn bo_vao(&mut self) { for u in self.u.iter_mut().filter(|u| !u.foe) { u.rg = (u.rg + u.pt.no0).min(100.0); if u.pt.kh > 0.0 && !self.mt.nokh { u.sh = u.sh.max(0.0) + u.max * u.pt.kh; } } }
    /// mỗi bước: hồi máu theo nhịp, vạn ngư triều tông
    pub fn bo_buoc(&mut self, dt: f64) {
        self.tn_buoc();
        for a in 0..self.u.len() {
            if self.u[a].foe || self.u[a].hp <= 0.0 { continue; } let p = self.u[a].pt; if p.chia <= 0.0 && p.mua <= 0.0 { continue; } let o = self.u[a].bd8; self.u[a].bd8 += dt; let n = self.u[a].bd8; let qua = |k: f64| (o / k).floor() != (n / k).floor();
            if p.chia > 0.0 && qua(8.0) { let dl = self.dl; self.dl = 0.0; for i in self.alive(false) { let u = &mut self.u[i]; let h = (u.max * p.chia).round(); u.hp = (u.hp + h).min(u.max); self.vis(Vk::Heal, "thuy", a, i, 1.0); self.chu_noi(i, &format!("+{}", fmt_num(h)), hex("#9fffe0"), 1.0); } self.dl = dl; }
            if p.mua > 0.0 && qua(12.0) { let dl = self.dl; self.chu_noi(a, "Vạn ngư triều tông", hex("#ffd870"), 1.9); self.snd.push("cast"); for (m, e) in self.alive(true).into_iter().enumerate() { self.dl = 0.15 + 0.12 * m as f32; for _ in 0..1 { self.vis(Vk::Kiem, "kim", a, e, 0.6); } let v = self.u[a].atk * p.mua; self.dmg(a, e, v, Some("thuy")); } self.dl = dl; self.shake = self.shake.max(0.35); }
        }
    }
    /// bạo kích đánh lan
    pub fn bo_lan(&mut self, a: usize, b: usize, d: f64) {
        let x = self.pt_cua(a).lan; if x <= 0.0 || d < 1.0 { return; } let l: Vec<usize> = self.alive(true).into_iter().filter(|&i| i != b).collect(); let o = self.dl; if l.is_empty() { self.dl += 0.10; self.vis(Vk::Kiem, "moc", a, b, 0.45); self.thang(b, d * x * 0.5, hex("#9fffd0"), "Long ảnh "); } else { for i in l { self.dl += 0.08; self.vis(Vk::Kiem, "moc", a, i, 0.45); self.thang(i, d * x, hex("#9fffd0"), "Long ảnh "); } } self.dl = o;
    }
    /// gục lần đầu thì đứng dậy nhờ trang bị
    pub fn bo_day(&mut self) { self.tn_day(); for i in 0..self.u.len() { let u = &mut self.u[i]; if u.foe || u.hp > 0.0 || u.pt.hsr <= 0.0 || u.hsd { continue; } u.hsd = true; u.hp = (u.max * u.pt.hsr).max(1.0); u.hv = u.hp; u.die = 0.0; u.bn = 0.0; u.stun = 0.0; u.slow = 0.0; u.tt.xoa_xau(); let o = self.dl; self.dl = 0.0; self.vis(Vk::Rev, "hoa", i, i, 1.4); self.chu_noi(i, "Niết bàn", hex("#ffb060"), 1.8); self.dl = o; self.snd.push("bloom"); } }
}
impl State {
    pub fn eq_chuan(&mut self) { for e in self.bag.iter_mut() { doi_cu(e); } for f in self.fish.iter_mut() { for e in f.eq.values_mut() { doi_cu(e); } } }
    /// món chí bảo ô i đã có chưa (trong túi hoặc đang đeo)
    pub fn dq_co(&self, i: usize) -> bool { self.bag.iter().any(|e| e.d > 0 && e.i == i) || self.fish.iter().any(|f| f.eq.values().any(|e| e.d > 0 && e.i == i)) }
    pub fn dq_manh(&self, i: usize) -> i64 { self.manh.get(&format!("dq{i}")).copied().unwrap_or(0) }
    /// thêm mảnh chí bảo; món đã có rồi thì mảnh hóa thành tinh hoa
    pub fn dq_them(&mut self, i: usize, n: i64) -> String { if self.dq_co(i) { let t = n as f64 * 40.0; self.tinh += t; format!("{} tinh hoa", fmt_num(t)) } else { *self.manh.entry(format!("dq{i}")).or_insert(0) += n; format!("{} mảnh {}", n, DQ[i].t) } }
    pub fn dq_ghep(&mut self, i: usize) -> bool { if self.dq_co(i) || self.dq_manh(i) < MANH { return false; } *self.manh.get_mut(&format!("dq{i}")).unwrap() -= MANH; self.bag.push(chi_bao(i)); self.st_add("dq", 1.0); true }
    /// lên cấp món đang đeo; trả về số cấp lên được
    pub fn eq_len(&mut self, fi: usize, k: usize, n: u32) -> u32 { let mut da = 0; for _ in 0..n { let Some(e) = self.fish[fi].eq.get_mut(&k.to_string()) else { break }; let g = e.len(); if e.cv() >= e.cap() || self.tinh < g { break; } self.tinh -= g; e.l = e.cv() + 1; da += 1; } da }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn chi_so_theo_pham() {
        macroquad::rand::srand(5); for i in 0..6 { for r in 0..6 { let (mut a, mut b) = (moi(i, r, 1.0, 0.0), moi(i, r + 1, 0.0, 0.0)); assert!(b.val() > a.val(), "phẩm {} dở nhất phải hơn phẩm {} tốt nhất", r + 1, r); assert!(b.ra() > a.ra()); a.l = a.cap(); b.l = b.cap(); assert!(b.val() > a.val() * 1.05); } }
        // món cũ đổi sang thang mới giữ nguyên hơn kém, đổi một lần
        let mut e = Equip { i: 0, r: 6, v: 49.0, p: 3, ..Default::default() }; doi_cu(&mut e); assert_eq!(e.v, NEN[6]); let v = e.v; doi_cu(&mut e); assert_eq!(e.v, v); let c = serde_json::to_string(&e).unwrap(); let d: Equip = serde_json::from_str(&c).unwrap(); assert_eq!((d.v, d.a.clone(), d.b), (e.v, e.a.clone(), e.b)); let d: Equip = serde_json::from_str(r#"{"i":1,"r":3,"v":30.0,"p":2}"#).unwrap(); assert_eq!(d.m, 0);
    }
    #[test]
    fn an_van_va_bo() {
        macroquad::rand::srand(6); let mut f = Fish::new("koi"); f.id = "a".into(); f.cg = 20; f.lv = 205; f.s = vec![80.0; 6]; let b0 = f.cp();
        for i in 0..6 { let mut e = moi(i, 4, 0.5, 0.0); e.b = 1; f.eq.insert(i.to_string(), e); } let c0 = f.cp(); assert!(c0 > b0); let p = tong(&f); assert!(p.lan > 0.0 && p.bao > 0.1 && p.cong > 0.1); assert_eq!(dem(&f), vec![(1, 6, 4)]);
        for e in f.eq.values_mut() { e.p = 15; e.b = 0; } let q = tong(&f); assert!(q.lan == 0.0); assert!(cp_x(&q) > 1.0 || q.cong + q.mau + q.toc > 0.0, "ẩn văn phải mở ở +15"); for e in f.eq.values() { assert_eq!(e.dong().len(), 2); }
        for k in 1..=DE { for j in 0..3 { let s = bo_ta(k, j, 3); assert!(!s.is_empty() && !s.contains('{')); } assert!(crate::hinh::o(BO[k].sp).is_some(), "thiếu tranh {}", BO[k].sp); } for i in 0..6 { assert!(crate::hinh::o(&format!("dq{i}")).is_some()); }
    }
    #[test]
    fn chi_bao_chi_mot() {
        let mut s = State::default(); assert!(!s.dq_ghep(2)); s.dq_them(2, MANH + 5); assert!(s.dq_ghep(2)); assert!(s.dq_co(2) && s.bag.len() == 1); s.dq_them(2, 100); assert!(s.tinh > 0.0 && s.dq_manh(2) == 5); assert!(!s.dq_ghep(2)); s.smash(6); assert_eq!(s.bag.len(), 1, "phân giải không đụng tới chí bảo");
        let mut f = Fish::new("koi"); f.id = "x".into(); f.eq.insert("0".into(), moi(0, 1, 0.5, 0.0)); s.fish.push(f); let i = s.fish.len() - 1; s.tinh = 1e6; assert_eq!(s.eq_len(i, 0, 99), CAP[1] - 1); assert_eq!(s.eq_len(i, 0, 1), 0);
    }
    #[test]
    fn bo_co_that_trong_tran() {
        macroquad::rand::srand(8); let ca = |b: u8| { let mut f = Fish::new("koi"); f.id = "a".into(); f.cg = 12; f.lv = 125; f.s = vec![60.0; 6]; f.le = "kim".into(); for i in 0..6 { let mut e = moi(i, 4, 0.5, 0.0); e.b = b; e.a.clear(); f.eq.insert(i.to_string(), e); } f };
        let danh = |b: u8, mau: f64, cong: f64| { let (mut w, mut t) = (0, 0.0); for _ in 0..40 { let e = ca(0); let q = e.bst(); let foe = |k: f64| crate::battle::unit({ let mut g = e.clone(); g.id = format!("e{k}"); g }, [q[0] * mau, q[1] * cong, q[2] * cong, q[3]], true, false); let mut a = Battle::with_foes(0, vec![ca(b)], vec![foe(1.0), foe(2.0)], None); let mut n = 0; while a.end == 0 && n < 6000 { a.cut.0 = 0.0; a.step(0.05, true); n += 1; } w += (a.end == 1) as u32; t += a.t; } (w, t / 40.0) };
        let (w0, t0) = danh(0, 0.9, 0.52); for b in 1..=DE as u8 { let (w, t) = danh(b, 0.9, 0.52); println!("bộ {} {:<18} thắng {:>2}/40 trong {:.1}s (không bộ {}/40, {:.1}s)", b, BO[b as usize].t, w, t, w0, t0); assert!(w as i32 >= w0 as i32 - 3, "bộ {} không giúp được gì", b); }
    }
}
