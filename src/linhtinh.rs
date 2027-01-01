// Linh tính của trang bị: hệ ngũ hành của món và thần thông (một dòng đổi cách đánh, hoặc được cái này mất cái kia).
// Mỗi con chỉ khai mở được hai thần thông chiến đấu, chọn hai cái nào là chọn lối đánh. Thần thông tu luyện thì đeo là có.
use crate::battle::Battle;
use super::*;
use crate::vfx::Vk;
use crate::da::{self, rgb, K};
use crate::linhvan::pt;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// nhóm: điều kiện, cơ chế, đánh đổi, tu luyện
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nh { Dk, Cc, Dd, Tl }
/// thần thông: tên, câu ghi ({} là trị số ở Hoàng phẩm, nhân theo phẩm), nhóm, trị số, phần sức đáng thêm ở trị số đó (đo bằng do_gia), biểu tượng
pub struct Tn { pub t: &'static str, pub m: &'static str, pub nh: Nh, pub v: f64, pub g: f64, pub bi: &'static str }
const fn n(t: &'static str, m: &'static str, nh: Nh, v: f64, g: f64, bi: &'static str) -> Tn { Tn { t, m, nh, v, g, bi } }
pub const SO_TN: usize = 26;
pub const TRUY: usize = 1; pub const TAM: usize = 2; pub const KHAI: usize = 3; pub const TRUONG: usize = 4; pub const NGHICH: usize = 5; pub const UYAP: usize = 6; pub const THUA: usize = 7;
pub const PHAN: usize = 8; pub const XUYEN: usize = 9; pub const VANPHAP: usize = 10; pub const CUONGNO: usize = 11; pub const HUYETTE: usize = 12; pub const HOCHU: usize = 13; pub const BAOLIET: usize = 14;
pub const CUONGDAO: usize = 15; pub const TRONGPHAP: usize = 16; pub const BATHOAI: usize = 17; pub const MAKHI: usize = 18; pub const DOCHANH: usize = 19; pub const PHALE: usize = 20;
pub const TULINH: usize = 21; pub const TILOI: usize = 22; pub const DANLOI: usize = 23; pub const KHIVAN: usize = 24; pub const VANTUONG: usize = 25;
pub const TN: [Tn; SO_TN] = [
    n("", "", Nh::Dk, 0.0, 0.0, ""),
    n("Truy Hồn", "Đánh kẻ đang choáng, đóng băng, bị chậm, cháy, trúng độc hay chảy máu thì đau thêm {}%", Nh::Dk, 60.0, 0.068, "t_doc"),
    n("Tam Liên Trảm", "Cứ đòn đánh thường thứ ba thì mạnh thêm {}%", Nh::Dk, 220.0, 0.062, "t_cong"),
    n("Khai Trận", "8 giây đầu trận, mọi đòn đau thêm {}%", Nh::Dk, 45.0, 0.063, "t_nhanh"),
    n("Trường Hà", "Càng đánh lâu càng mạnh: cứ 5 giây thêm {}% sát thương, tới 8 lần", Nh::Dk, 7.0, 0.03, "t_hanh"),
    n("Nghịch Cảnh", "Đánh kẻ cảnh giới cao hơn, hoặc nhiều máu gấp đôi mình, thì đau thêm {}%", Nh::Dk, 18.0, 0.045, "t_ket"),
    n("Uy Áp", "Đòn đánh thường có {}% cơ hội làm chậm kẻ cảnh giới ngang hoặc thấp hơn mình 3 giây", Nh::Dk, 10.0, 0.076, "t_cham"),
    n("Thừa Thắng", "Hạ gục một kẻ thì hồi {}% máu và nhanh thêm 30% trong 4 giây", Nh::Dk, 40.0, 0.024, "t_nhanh"),
    n("Phân Quang", "Đòn đánh thường tách thêm một tia sang kẻ khác, mạnh {}% đòn gốc", Nh::Cc, 95.0, 0.028, "t_anh"),
    n("Chân Thương", "Sát thương +{}%, một nửa xuyên thẳng qua khiên", Nh::Cc, 20.0, 0.059, "t_pha"),
    n("Vạn Pháp", "{}% số đòn được tính là khắc hệ, dù kẻ địch hệ gì", Nh::Cc, 80.0, 0.063, "t_bao"),
    n("Cuồng Nộ", "Mỗi lần bạo kích được thêm {} nộ", Nh::Cc, 5.0, 0.07, "t_bao"),
    n("Huyết Tế", "Tung tuyệt kỹ xong giữ lại {} nộ, đổi bằng 6% máu đang có", Nh::Cc, 14.0, 0.078, "t_mau"),
    n("Hộ Chủ", "Lần đầu sắp gục thì trang bị đỡ thay: còn 1 máu và có khiên {}% máu tối đa. Mỗi trận cả đội chỉ một lần", Nh::Cc, 8.0, 0.13, "t_bat"),
    n("Bạo Liệt", "Kẻ bị hạ gục nổ tung, cả phe địch chịu {}% công, mình được thêm 30 nộ", Nh::Cc, 200.0, 0.014, "t_dot"),
    n("Cuồng Đao", "Sát thương gây ra +{}%, nhưng phải chịu thêm 15%", Nh::Dd, 54.0, 0.056, "t_cong"),
    n("Trọng Pháp", "Tuyệt kỹ mạnh thêm {}%, nhưng tốc độ giảm 12%", Nh::Dd, 60.0, -0.177, "t_choang"),
    n("Bất Hoại", "Còn trên 60% máu thì không bị choáng, đóng băng, làm chậm, giảm {}% sát thương phải nhận. Đổi lại mọi nguồn hồi máu chỉ còn một nửa", Nh::Dd, 26.0, 0.058, "t_khieu"),
    n("Ma Khí", "Bạo kích +{}%, hút máu +6%, nhưng khi độ kiếp thì khó hơn 5%", Nh::Dd, 11.0, -0.052, "t_hut"),
    n("Độc Hành", "Cứ một đồng đội đã gục thì sát thương +{}%. Cả đội còn đủ thì giảm 3%", Nh::Dd, 70.0, 0.068, "t_an"),
    n("Pha Lê", "Sát thương gây ra +{}%, nhưng máu tối đa giảm 20%", Nh::Dd, 70.0, 0.113, "t_bang"),
    n("Tụ Linh", "Tu luyện nhanh thêm {}%", Nh::Tl, 10.0, 0.0, "bf_exp"),
    n("Tị Lôi", "Độ kiếp dễ thêm {}%", Nh::Tl, 4.0, 0.0, "f_canhgioi"),
    n("Dẫn Lôi", "Mỗi lần chủ nhân qua thiên kiếp, món này mạnh thêm mãi 2%, tới 15 lần", Nh::Tl, 2.0, 0.0, "f_canhgioi"),
    n("Khí Vận", "Đeo trên con ra trận thì cả tông môn kiếm thêm {}% linh thạch. Nhiều con cùng có thì lấy món cao nhất", Nh::Tl, 7.0, 0.0, "xu0"),
    n("Vạn Tượng", "Món này tính thêm là một món của bộ đang mặc nhiều nhất", Nh::Tl, 1.0, 0.0, "f_kho"),
];
/// số thần thông chiến đấu khai mở cùng lúc
pub const KHAI_TOI: usize = 2;
const PX: [f64; 7] = [0.0, 0.7, 0.85, 1.0, 1.12, 1.25, 1.4];
/// tinh hoa để tẩy luyện một món theo phẩm; đổi hệ thì một nửa
pub const TAY: [f64; 7] = [0.0, 4.0, 20.0, 45.0, 100.0, 220.0, 480.0];
/// số lần Dẫn Lôi lớn lên được
pub const LON: u8 = 15;

pub fn so(k: usize, r: usize) -> f64 { let k = k.min(SO_TN - 1); if matches!(k, DANLOI | VANTUONG) { TN[k].v } else { let v = TN[k].v * PX[r.min(6)]; if v >= 10.0 { v.round() } else { (v * 10.0).round() / 10.0 } } }
pub fn ta(k: usize, r: usize) -> String { TN[k.min(SO_TN - 1)].m.replace("{}", &pt(so(k, r))) }
pub fn nhom(n: Nh) -> (&'static str, Color) { match n { Nh::Dk => ("Điều kiện", hex("#7fd0ff")), Nh::Cc => ("Đổi cách đánh", hex("#ffc860")), Nh::Dd => ("Đánh đổi", hex("#ff8a7a")), Nh::Tl => ("Tu luyện", hex("#9fe8a0")) } }
fn hang(e: &str) -> &'static str { LE_KEYS.iter().copied().find(|x| *x == e).unwrap_or("") }
/// bốc thần thông cho món phẩm r, khác cái đang có: Thánh và Hoàng phẩm chỉ có loại điều kiện, từ Đế phẩm mới đổi được cách đánh
pub fn boc(r: usize, cu: usize, f: &mut dyn FnMut() -> f64) -> usize {
    if r < 2 { return 0; } let x = f(); let nh: &[Nh] = if r < 4 { if x < 0.75 { &[Nh::Dk] } else { &[Nh::Tl] } } else if x < 0.22 { &[Nh::Dk] } else if x < 0.52 { &[Nh::Cc] } else if x < 0.80 { &[Nh::Dd] } else { &[Nh::Tl] };
    let l: Vec<usize> = (1..SO_TN).filter(|&k| k != cu && nh.contains(&TN[k].nh) && (r >= 4 || !matches!(k, DANLOI | KHIVAN | VANTUONG))).collect(); l[((f() * l.len() as f64) as usize).min(l.len() - 1)]
}
/// gắn hệ và thần thông cho món chưa có; he: hệ muốn có (món cá đang đeo thì theo linh căn của nó)
pub fn gan(e: &mut Equip, he: &str, f: &mut dyn FnMut() -> f64) { if e.m >= 2 { return; } e.m = 2; if e.d > 0 { return; } e.h = LE_KEYS.iter().position(|x| *x == he).map_or_else(|| 1 + ((f() * 5.0) as u8).min(4), |j| j as u8 + 1); e.n = boc(e.r, 0, f) as u8; }

impl Equip {
    pub fn he(&self) -> &'static str { if self.h == 0 { "" } else { LE_KEYS[(self.h as usize - 1).min(4)] } }
    /// món hợp linh căn thì mạnh hơn, khắc thì yếu đi
    pub fn hop(&self, le: &str) -> f64 { let h = self.he(); if h.is_empty() || le.is_empty() { 1.0 } else if h == le { 1.15 } else if vs(&t("SINH")[h]) == le { 1.08 } else if vs(&t("LK")[h]) == le { 0.92 } else { 1.0 } }
    pub fn hop_ta(&self, le: &str) -> String { let ten = |k: &str| vs(&t("ELN")[k]).to_string(); let h = self.he(); if h.is_empty() { return String::new(); } let x = self.hop(le); format!("Hệ {}{}", ten(h), if x > 1.1 { ", cùng linh căn +15%".into() } else if x > 1.0 { format!(", sinh {} +8%", ten(le)) } else if x < 1.0 { format!(", khắc {} -8%", ten(le)) } else { String::new() }) }
}
impl Fish {
    /// trị số của một món khi con này đeo
    pub fn gia(&self, e: &Equip) -> f64 { (e.val() * e.hop(&self.le)).round() }
}
/// hai thần thông chiến đấu đang khai mở của một con: (ô, loại, phẩm). Người chơi chọn trước, còn trống thì lấy theo thứ tự ô; trùng loại chỉ tính một
pub fn khai(f: &Fish) -> Vec<(usize, usize, usize)> {
    let mut l: Vec<(bool, usize, usize, usize)> = f.eq.values().filter(|e| e.n > 0 && (e.n as usize) < SO_TN && TN[e.n as usize].nh != Nh::Tl).map(|e| (e.u == 0, e.i, e.n as usize, e.r)).collect(); l.sort(); let mut o: Vec<(usize, usize, usize)> = vec![];
    for (_, i, k, r) in l { if o.len() >= KHAI_TOI { break; } if o.iter().any(|x| x.1 == k) { continue; } o.push((i, k, r)); } o
}
/// trị số cao nhất của một thần thông tu luyện trên người, phần trăm
pub fn tu(f: &Fish, k: usize) -> f64 { f.eq.values().filter(|e| e.n as usize == k).map(|e| so(k, e.r)).fold(0.0, f64::max) }
/// mấy hành khác nhau đang đeo
pub fn hanh(f: &Fish) -> [bool; 5] { let mut o = [false; 5]; for e in f.eq.values() { if e.h > 0 { o[(e.h as usize - 1).min(4)] = true; } } o }
pub fn du_hanh(f: &Fish) -> bool { f.eq.len() >= 5 && hanh(f).iter().all(|x| *x) }
/// cộng thần thông và vòng ngũ hành vào tác dụng của trang bị
pub fn vao(f: &Fish, p: &mut crate::bicanh::Pt) {
    for (_, k, r) in khai(f) { let v = so(k, r); p.th[k] = match k { CUONGNO | HUYETTE => v, _ => v / 100.0 } as f32; let v = v / 100.0; match k { TRONGPHAP => { p.tky += v; p.toc -= 0.12; } MAKHI => { p.bao += v; p.hut += 0.06; } PHALE => p.mau -= 0.20, _ => {} } }
    if du_hanh(f) { p.nog += 0.12; p.giay += 0.006; p.giap += 0.05; }
}
/// phần sức của thần thông không nằm trong chỉ số khác (Trọng Pháp, Ma Khí, Pha Lê đã tính một phần ở trên)
pub fn suc(p: &crate::bicanh::Pt) -> f64 { (1..SO_TN).filter(|&k| p.th[k] > 0.0 && TN[k].g != 0.0).map(|k| TN[k].g * p.th[k] as f64 / match k { CUONGNO | HUYETTE => TN[k].v, _ => TN[k].v / 100.0 }).sum() }

impl Battle {
    /// hệ số sát thương của đòn a đánh b do thần thông hai bên
    pub fn tn_don(&self, a: usize, b: usize) -> f64 {
        let (x, y) = (&self.u[a], &self.u[b]); if x.foe { return if y.pt.th[CUONGDAO] > 0.0 { 1.15 } else if y.pt.th[BATHOAI] > 0.0 && y.hp > y.max * 0.6 { 1.0 - y.pt.th[BATHOAI] as f64 } else { 1.0 }; }
        let h = &x.pt.th; let g = |k: usize| h[k] as f64; let mut v = 1.0;
        if h[TRUY] > 0.0 && (y.stun > 0.0 || y.slow > 0.0 || y.bn > 0.0 || y.tt.bang > 0.0 || y.tt.doc.0 > 0 || y.tt.mau.0 > 0) { v += g(TRUY); } if h[KHAI] > 0.0 && self.t < 8.0 { v += g(KHAI); } if h[TRUONG] > 0.0 { v += g(TRUONG) * (self.t / 5.0).floor().min(8.0); } if h[NGHICH] > 0.0 && (y.f.cg > x.f.cg || y.max > x.max * 2.0) { v += g(NGHICH); }
        v += g(CUONGDAO) + g(PHALE) + g(XUYEN); if h[DOCHANH] > 0.0 { let m = self.u.iter().filter(|u| !u.foe && u.hp <= 0.0).count(); v += if m == 0 { -0.03 } else { g(DOCHANH) * m.min(2) as f64 }; } v
    }
    /// đòn của a vừa xong trên b: bạo kích thêm nộ, hạ gục thì thừa thắng và bạo liệt
    pub fn tn_trung(&mut self, a: usize, b: usize, cr: bool, ha: bool) {
        let h = self.u[a].pt.th; if cr && h[CUONGNO] > 0.0 { let u = &mut self.u[a]; u.rg = (u.rg + h[CUONGNO] as f64).min(100.0); } if !ha { return; }
        if h[THUA] > 0.0 && self.u[a].hp > 0.0 { let u = &mut self.u[a]; u.hp = (u.hp + u.max * h[THUA] as f64).min(u.max); u.tt.nhanh = (u.tt.nhanh.0.max(4.0), u.tt.nhanh.1.max(0.30)); self.chu_noi(a, "Thừa thắng", hex("#9fffb0"), 1.3); }
        if h[BAOLIET] > 0.0 { let u = &mut self.u[a]; u.rg = (u.rg + 30.0).min(100.0); let v = self.u[a].atk * h[BAOLIET] as f64; let l: Vec<usize> = self.alive(true).into_iter().filter(|&i| i != b).collect(); if !l.is_empty() { let o = self.dl; self.dl += 0.12; self.vis(Vk::Ring, "hoa", b, b, 0.8); for i in l { self.vis(Vk::Hit, "hoa", b, i, 0.6); self.thang(i, v, hex("#ff9a5a"), "Bạo liệt "); } self.dl = o; self.shake = self.shake.max(0.3); } }
    }
    /// đòn đánh thường: hệ số của đòn thứ ba
    pub fn tn_thuong(&mut self, a: usize) -> f64 { let x = self.u[a].pt.th[TAM] as f64; if x <= 0.0 { return 1.0; } self.u[a].d3 += 1; if self.u[a].d3 >= 3 { self.u[a].d3 = 0; self.chu_noi(a, "Tam liên", hex("#ffe08a"), 1.2); 1.0 + x } else { 1.0 } }
    /// sau đòn đánh thường: tia phụ, uy áp
    pub fn tn_sau(&mut self, a: usize, b: usize, v: f64) {
        let h = self.u[a].pt.th; if h[UYAP] > 0.0 && self.u[b].hp > 0.0 && self.u[b].f.cg <= self.u[a].f.cg && r() < h[UYAP] as f64 { let u = &mut self.u[b]; if u.slow <= 0.0 { u.slow = 3.0; self.chu_noi(b, "Uy áp", hex("#c8b0ff"), 1.0); } else { u.slow = u.slow.max(3.0); } }
        if h[PHAN] > 0.0 { let l: Vec<usize> = self.alive(true).into_iter().filter(|&i| i != b).collect(); if !l.is_empty() { let i = any(&l); let o = self.dl; self.dl += 0.10; self.vis(Vk::Kiem, "thuy", a, i, 0.45); self.thang(i, v * h[PHAN] as f64, hex("#bfe8ff"), "Phân quang "); self.dl = o; } }
    }
    /// tung tuyệt kỹ xong
    pub fn tn_chieu(&mut self, a: usize) { let x = self.u[a].pt.th[HUYETTE] as f64; if x > 0.0 && self.u[a].hp > 0.0 { let u = &mut self.u[a]; u.hp -= u.hp * 0.06; u.rg = (u.rg + x).min(100.0); self.chu_noi(a, "Huyết tế", hex("#ff7a8a"), 1.1); } }
    /// mỗi bước: Bất Hoại giữ thân, hồi máu còn một nửa
    pub fn tn_buoc(&mut self) { for u in self.u.iter_mut().filter(|u| !u.foe && u.hp > 0.0 && u.pt.th[BATHOAI] > 0.0) { if u.hpt > 0.0 && u.hp > u.hpt { u.hp = u.hpt + (u.hp - u.hpt) * 0.5; } u.hpt = u.hp; if u.hp > u.max * 0.6 { u.stun = 0.0; u.slow = 0.0; u.tt.bang = 0.0; } } }
    /// sắp gục lần đầu thì trang bị đỡ thay
    pub fn tn_day(&mut self) { if self.u.iter().any(|u| u.hc) { return; } for i in 0..self.u.len() { let u = &mut self.u[i]; if u.foe || u.hp > 0.0 || u.hc || u.pt.th[HOCHU] <= 0.0 { continue; } u.hc = true; u.hp = 1.0; u.die = 0.0; u.bn = 0.0; if !self.mt.nokh { u.sh = u.sh.max(0.0) + u.max * u.pt.th[HOCHU] as f64; } let o = self.dl; self.dl = 0.0; self.vis(Vk::Shield, "kim", i, i, 1.0); self.chu_noi(i, "Hộ chủ", hex("#ffe8a0"), 1.7); self.dl = o; return; } }
}
impl State {
    /// món bản cũ: nhận hệ và thần thông một lần; món đang đeo thì theo linh căn của chủ
    pub fn tn_chuan(&mut self) { let mut f = || r(); for e in self.bag.iter_mut() { gan(e, "", &mut f); } for c in self.fish.iter_mut() { let le = c.le.clone(); for e in c.eq.values_mut() { gan(e, &le, &mut f); } } }
    /// khai mở thần thông ở ô k: con đã khai đủ thì thay cái khai trước, giữ lại cái chọn gần nhất
    pub fn tn_khai(&mut self, fi: usize, k: usize) { let dang: Vec<usize> = khai(&self.fish[fi]).into_iter().map(|x| x.0).filter(|&i| i != k).collect(); let giu = dang.iter().copied().max_by_key(|&i| self.fish[fi].eq[&i.to_string()].u); let f = &mut self.fish[fi]; for (i, e) in f.eq.iter_mut() { let i: usize = i.parse().unwrap_or(9); e.u = if i == k { 2 } else if Some(i) == giu { 1 } else { 0 }; } }
    /// tẩy luyện: ra một thần thông khác để người chơi chọn nhận hay bỏ
    pub fn tn_tay(&mut self, fi: usize, k: usize) -> bool { let Some(e) = self.fish[fi].eq.get_mut(&k.to_string()) else { return false }; let g = TAY[e.r.min(6)]; if e.r < 2 || e.d > 0 || e.nn > 0 || self.tinh < g { return false; } self.tinh -= g; e.nn = boc(e.r, e.n as usize, &mut || r()) as u8; true }
    /// nhận thần thông mới hay giữ cái cũ. Bỏ Dẫn Lôi thì phần đã lớn cũng mất
    pub fn tn_nhan(&mut self, fi: usize, k: usize, moi: bool) { if let Some(e) = self.fish[fi].eq.get_mut(&k.to_string()) { if moi && e.nn > 0 { if e.n as usize == DANLOI { e.g = 0; } e.n = e.nn; } e.nn = 0; } }
    pub fn tn_he(&mut self, fi: usize, k: usize, h: u8) -> bool { let Some(e) = self.fish[fi].eq.get_mut(&k.to_string()) else { return false }; let g = doi_he(e.r); if e.d > 0 || e.h == h || self.tinh < g { return false; } self.tinh -= g; e.h = h; true }
    /// qua một thiên kiếp: món có Dẫn Lôi lớn lên
    pub fn tn_kiep(&mut self, fi: usize) { for e in self.fish[fi].eq.values_mut() { if e.n as usize == DANLOI { e.g = (e.g + 1).min(LON); } } }
    /// Khí Vận của đội ra trận
    pub fn tn_van(&self) -> f64 { self.team.iter().filter_map(|id| self.find(id)).map(|i| tu(&self.fish[i], KHIVAN)).fold(0.0, f64::max) / 100.0 }
    /// trong túi có món làm con này mạnh lên không; nhớ kết quả tới khi túi, đồ đeo hay cấp đổi
    pub fn do_hon(&self, fi: usize) -> bool {
        thread_local! { static NHO: std::cell::RefCell<std::collections::HashMap<String, (u64, bool)>> = Default::default(); }
        let f = &self.fish[fi]; let mut k = 1469598103934665603u64; let mut tron = |x: u64| { k ^= x; k = k.wrapping_mul(1099511628211); }; for e in self.bag.iter().chain(f.eq.values()) { tron((e.val() * 8.0) as u64 ^ (e.n as u64) << 40 ^ (e.h as u64) << 48 ^ (e.b as u64) << 52 ^ (e.u as u64) << 58 ^ (e.i as u64) << 36); } tron(self.bag.len() as u64); tron(f.lv as u64); tron(f.cg as u64 + 7);
        if let Some(x) = NHO.with(|n| n.borrow().get(&f.id).copied()).filter(|x| x.0 == k) { return x.1; } let v = (0..EQN.len()).any(|i| self.do_nhat(fi, i).is_some()); NHO.with(|n| n.borrow_mut().insert(f.id.clone(), (k, v))); v
    }
    /// món trong túi đáng đeo nhất ở ô i, xét bằng chiến lực (tính cả bộ, hệ, thần thông); chỉ thử sáu món trị số cao nhất và các món cùng bộ đang mặc
    pub fn do_nhat(&self, fi: usize, i: usize) -> Option<usize> {
        let f = &self.fish[fi]; let mut l: Vec<usize> = (0..self.bag.len()).filter(|&j| self.bag[j].i == i).collect(); if l.is_empty() { return None; } l.sort_by(|a, b| f.gia(&self.bag[*b]).partial_cmp(&f.gia(&self.bag[*a])).unwrap()); let bo: Vec<usize> = crate::bo::dem(f).into_iter().map(|x| x.0).collect(); let l: Vec<usize> = l.iter().enumerate().filter(|(n, j)| *n < 6 || self.bag[**j].b > 0 && bo.contains(&(self.bag[**j].b as usize))).map(|x| *x.1).collect();
        let (c0, v0) = (f.cp(), f.eqv(i)); let mut g = f.clone(); let mut o: Option<(f64, f64, usize)> = None; for j in l { g.eq.insert(i.to_string(), self.bag[j].clone()); let c = (g.cp(), f.gia(&self.bag[j])); if o.is_none_or(|x| c.0 > x.0 + 0.5 || (c.0 - x.0).abs() <= 0.5 && c.1 > x.1) { o = Some((c.0, c.1, j)); } } let (c, v, j) = o?; (c > c0 + 0.5 || (c - c0).abs() <= 0.5 && v > v0).then_some(j)
    }
}
pub fn doi_he(r: usize) -> f64 { (TAY[r.min(6)].max(2.0) / 2.0).ceil() }

impl App {
    /// hệ và thần thông của món đang đeo ở ô k
    pub fn the_tn(&mut self, ui: &mut eg::Ui, fi: usize, k: usize, e: &Equip) {
        if e.d > 0 { return; } let f = self.st.fish[fi].clone(); let mut lam: Option<(u8, u8)> = None; // (việc, hệ)
        // thần thông
        if e.n == 0 { let l = da::the_hinh(ui, 30.0, 26.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new("Từ Thánh phẩm trở lên, trang bị có thêm một thần thông.").size(12.8).color(C_DIM)); }); da::hinh(ui.clip_rect(), "u_khoa", l.anh.center().x, l.anh.center().y, 27.0, 1.0, 0.0); }
        else {
            let q = &TN[(e.n as usize).min(SO_TN - 1)]; let (nt, c) = nhom(q.nh); let mo = khai(&f); let on = mo.iter().any(|x| x.0 == k); let tl = q.nh == Nh::Tl; let trung = !on && !tl && mo.iter().any(|x| x.1 == e.n as usize); let g = TAY[e.r.min(6)]; let lt = format!("Tẩy luyện\n{} tinh hoa", fmt_num(g)); let mut nut = vec![]; if !on && !tl && !trung { nut.push(("Khai mở", true, K::Vang)); } if e.nn == 0 { nut.push((lt.as_str(), self.st.tinh >= g, K::Xanh)); }
            let l = da::the_hinh(ui, 40.0, 40.0, if on || tl { da::VANG } else { da::THE }, Some((mix(rgb(0x1a2428), c, if on || tl { 0.24 } else { 0.10 }), mix(rgb(0x0e1619), c, 0.06))), &nut, false, |ui| {
                da::hang(ui, 19.0, true, |ui| { ui.spacing_mut().item_spacing.x = 7.0; ui.label(RichText::new(q.t).size(14.5).color(da::e32(mix(c, WHITE, 0.35)))); da::vien(ui, nt, c); }); ui.label(RichText::new(ta(e.n as usize, e.r)).size(12.8).color(if on || tl { C_INK } else { C_DIM }));
                note(ui, &if e.n as usize == DANLOI { format!("Đã lớn {}/{} lần, +{}%.", e.g, LON, e.g as u32 * 2) } else if tl { "Đeo là có, không chiếm chỗ khai mở.".into() } else if on { format!("Đang khai mở ({}/{}).", mo.len(), KHAI_TOI) } else if trung { "Món khác đã có thần thông này, trùng thì chỉ tính một.".into() } else { format!("Chưa khai mở. Mỗi con khai được {} thần thông chiến đấu.", KHAI_TOI) });
            }); bieu(ui, q.bi, l.anh.center(), on || tl);
            if let Some(j) = l.nut { lam = Some((if nut[j].0 == "Khai mở" { 0 } else { 1 }, 0)); }
            if e.nn > 0 { let q = &TN[(e.nn as usize).min(SO_TN - 1)]; let (nt, c) = nhom(q.nh); let l = da::the_hinh(ui, 40.0, 40.0, da::VANG, Some((mix(rgb(0x2a2414), c, 0.18), rgb(0x171309))), &[("Nhận mới", true, K::Vang), ("Giữ cũ", true, K::Xanh)], false, |ui| { da::hang(ui, 19.0, true, |ui| { ui.spacing_mut().item_spacing.x = 7.0; ui.label(RichText::new(format!("Mới: {}", q.t)).size(14.5).color(C_GOLD)); da::vien(ui, nt, c); }); ui.label(RichText::new(ta(e.nn as usize, e.r)).size(12.8)); if e.n as usize == DANLOI && e.g > 0 { note(ui, "Nhận mới thì phần Dẫn Lôi đã lớn sẽ mất."); } }); bieu(ui, q.bi, l.anh.center(), true); if let Some(j) = l.nut { lam = Some((2 + j as u8, 0)); } }
        }
        // hệ của món: chạm một hành để đổi
        let g = doi_he(e.r); let co = hanh(&f); let w = ui.available_width(); ui.label(RichText::new(format!("{}. Đổi hệ: {} tinh hoa.", if e.h > 0 { e.hop_ta(&f.le) } else { "Chưa có hệ".into() }, fmt_num(g))).size(13.0).color(if e.hop(&f.le) > 1.0 { C_GREEN } else if e.hop(&f.le) < 1.0 { C_RED } else { C_INK })); let _ = w;
        da::luoi(ui, 5, 5, 40.0, |ui, j, r| { let on = e.h as usize == j + 1; let du = self.st.tinh >= g; let q = ui.interact(r, ui.id().with(("tnh", j)), eg::Sense::click()); reg(&q, &format!("Hệ {}", vs(&t("ELN")[LE_KEYS[j]])), du && !on); if q.clicked() && du && !on { lam = Some((4, j as u8 + 1)); } let cat = ui.clip_rect(); da::khoi(cat, r, if on { da::VANG } else { da::THE }, if on { rgb(0x5a4720) } else { rgb(0x21424a) }, if on { rgb(0x2a2110) } else { rgb(0x152b30) }); da::hinh(cat, &format!("le_{}", LE_KEYS[j]), r.min.x + 20.0, r.center().y, 24.0, if on || du { 1.0 } else { 0.5 }, 0.0); da::vua(ui, r.min.x + 35.0, r.center().y, vs(&t("ELN")[LE_KEYS[j]]), 12.8, if on { C_GOLD } else { C_INK }, r.width() - 38.0, 0.0); });
        let nh = co.iter().filter(|x| **x).count(); ui.label(RichText::new(format!("Ngũ hành tuần hoàn {}/5: đeo đủ năm hành thì nộ nhanh hơn 12%, mỗi giây hồi 0,6% máu, giảm 5% sát thương.", nh)).size(12.5).color(if du_hanh(&f) { C_GREEN } else { C_DIM }));
        match lam {
            Some((0, _)) => { self.st.tn_khai(fi, k); sfx("magic"); self.say(format!("{} khai mở {}.", f.n, TN[e.n as usize].t)); self.st.save(); }
            Some((1, _)) => if self.st.tn_tay(fi, k) { sfx("ren"); let m = self.st.fish[fi].eq[&k.to_string()].nn as usize; self.say(format!("Tẩy luyện ra {}. Chọn nhận hoặc giữ cái cũ.", TN[m].t)); self.st.save(); },
            Some((x @ (2 | 3), _)) => { self.st.tn_nhan(fi, k, x == 2); sfx(if x == 2 { "rare" } else { "tap" }); self.st.save(); }
            Some((_, h)) => if self.st.tn_he(fi, k, h) { sfx("magic"); self.say(format!("{} đổi sang hệ {}.", e.ten(), vs(&t("ELN")[LE_KEYS[h as usize - 1]]))); self.st.save(); },
            None => {}
        }
    }
}
fn bieu(ui: &eg::Ui, k: &str, o: eg::Pos2, on: bool) { if k.starts_with("t_") { da::hinh_ch(ui.clip_rect(), k, o.x, o.y, 38.0, if on { WHITE } else { Color::new(0.5, 0.56, 0.6, 0.75) }, false); } else { da::hinh(ui.clip_rect(), k, o.x, o.y, 38.0, if on { 1.0 } else { 0.7 }, if on { 0.0 } else { 0.5 }); } }
/// hai dòng hệ và thần thông cho thẻ xem món
pub fn ke(ui: &mut eg::Ui, e: &Equip, le: &str) { if e.h > 0 { let h = format!("le_{}", hang(e.he())); let x = e.hop(le); da::dong(ui, &[(h.as_str(), if le.is_empty() { format!("Hệ {}", vs(&t("ELN")[e.he()])) } else { e.hop_ta(le) })], 12.8, if le.is_empty() || x == 1.0 { C_INK } else if x > 1.0 { C_GREEN } else { C_RED }); } if e.n > 0 { let q = &TN[(e.n as usize).min(SO_TN - 1)]; ui.label(RichText::new(format!("{}: {}", q.t, ta(e.n as usize, e.r))).size(12.8).color(da::e32(mix(nhom(q.nh).1, WHITE, 0.35)))); } }

#[cfg(test)]
mod thu {
    use super::*;
    fn ca(h: u8, nn: [usize; 2], r: usize) -> Fish { let mut f = Fish::new("koi"); f.id = "a".into(); f.cg = 24; f.lv = 245; f.hg = 90.0; f.pn = "hien".into(); f.s = vec![70.0; 6]; f.le = "hoa".into(); for i in 0..6 { f.eq.insert(i.to_string(), Equip { i, r, v: 46.0, l: 10, p: 3, m: 2, h, n: nn.get(i).copied().unwrap_or(0) as u8, ..Default::default() }); } f }
    #[test]
    fn he_va_vong() {
        let (a, b, c) = (ca(4, [0, 0], 4), ca(2, [0, 0], 4), ca(3, [0, 0], 4)); assert!(a.eqv(0) > b.eqv(0) && b.eqv(0) > c.eqv(0), "cùng hệ hơn sinh, sinh hơn khắc"); assert!(a.cp() > c.cp());
        let mut v = a.clone(); assert!(!du_hanh(&v)); for j in 0..5 { v.eq.get_mut(&j.to_string()).unwrap().h = j as u8 + 1; } assert!(du_hanh(&v) && crate::bo::tong(&v).giay > 0.0);
    }
    #[test]
    fn khai_mo_va_tay_luyen() {
        macroquad::rand::srand(3); let mut s = State::default(); let mut f = ca(4, [CUONGDAO, PHALE], 5); f.eq.get_mut("2").unwrap().n = HOCHU as u8; f.eq.get_mut("3").unwrap().n = TULINH as u8; s.fish = vec![f];
        let d = |s: &State| khai(&s.fish[0]).iter().map(|x| x.1).collect::<Vec<_>>(); assert_eq!(d(&s), vec![CUONGDAO, PHALE]); s.tn_khai(0, 2); assert!(d(&s).contains(&HOCHU) && d(&s).len() == 2); s.tn_khai(0, 1); let l = d(&s); assert!(l.contains(&PHALE) && l.contains(&HOCHU), "{:?}", l); assert!(tu(&s.fish[0], TULINH) > 0.0);
        assert!(!s.tn_tay(0, 0)); s.tinh = 1e4; assert!(s.tn_tay(0, 0)); let m = s.fish[0].eq["0"].nn; assert!(m > 0 && m as usize != CUONGDAO); assert!(!s.tn_tay(0, 0), "chưa chọn thì không tẩy tiếp"); s.tn_nhan(0, 0, false); assert_eq!(s.fish[0].eq["0"].n as usize, CUONGDAO); assert!(s.tn_tay(0, 0)); let m = s.fish[0].eq["0"].nn; s.tn_nhan(0, 0, true); assert_eq!(s.fish[0].eq["0"].n, m);
        s.fish[0].eq.get_mut("4").unwrap().n = DANLOI as u8; let v = s.fish[0].eqv(4); for _ in 0..20 { s.tn_kiep(0); } assert!(s.fish[0].eq["4"].g == LON && s.fish[0].eqv(4) > v * 1.25);
    }
    #[test]
    fn ban_cu_va_boc() {
        macroquad::rand::srand(4); let mut s = State::default(); let mut f = ca(0, [0, 0], 3); for e in f.eq.values_mut() { e.m = 1; } s.fish = vec![f]; s.bag = vec![Equip { i: 0, r: 0, v: 8.0, l: 1, m: 1, ..Default::default() }]; let v = s.fish[0].eqv(0); s.tn_chuan(); assert!(s.fish[0].eq.values().all(|e| e.h == 4 && e.n > 0 && TN[e.n as usize].nh != Nh::Cc)); assert!(s.fish[0].eqv(0) >= v, "món cũ không được yếu đi"); assert!(s.bag[0].n == 0 && s.bag[0].h > 0); let c = serde_json::to_string(&s.fish[0].eq).unwrap(); s.tn_chuan(); assert_eq!(c, serde_json::to_string(&s.fish[0].eq).unwrap());
        let mut co = [false; SO_TN]; for _ in 0..3000 { co[boc(6, 0, &mut || r())] = true; } assert!(co[1..].iter().all(|x| *x)); for k in 1..SO_TN { assert!(crate::hinh::o(TN[k].bi).is_some() || crate::da::o_bt(TN[k].bi).is_some(), "thiếu hình {}", TN[k].bi); assert!(!ta(k, 3).contains('{')); }
    }
    /// mỗi thần thông đáng bao nhiêu phần sức: đội ba con cùng có nó so với không có, đội phải mạnh gấp mấy lần để thắng một nửa
    #[test]
    #[ignore]
    fn do_gia() {
        macroquad::rand::srand(17); let doi = |cg: u32, m: usize, k: usize| -> Vec<Fish> { let le = [["kim", "moc", "thuy"], ["hoa", "tho", "moc"], ["thuy", "hoa", "kim"], ["moc", "moc", "tho"]][m % 4]; (0..3).map(|j| { let mut f = ca(0, [k, 0], 3); f.id = format!("d{j}"); f.cg = cg; f.lv = cg * 10 + 5; f.le = le[j].into(); f }).collect() };
        let tim = |mk: &dyn Fn(Vec<Fish>) -> Battle, cg: u32, k: usize| -> f64 { let (mut lo, mut hi) = (0.02f64, 60.0f64); for _ in 0..12 { let x = (lo * hi).sqrt(); let mut w = 0; for i in 0..240 { let mut b = mk(doi(cg, i, k)); for u in b.u.iter_mut().filter(|u| !u.foe) { u.max *= x; u.hp = u.max; u.atk *= x; u.lin *= x; } let mut n = 0; while b.end == 0 && n < 3600 { b.cut.0 = 0.0; b.step(0.05, true); n += 1; } w += (b.end == 1) as u32; } if w >= 120 { hi = x; } else { lo = x; } } (lo * hi).sqrt() };
        let tr: Vec<(u32, Box<dyn Fn(Vec<Fish>) -> Battle>)> = vec![(MP[9].b, Box::new(|d| crate::hunt::tran_trum(9, d, 0.0))), (MP[15].b, Box::new(|d| crate::hunt::tran_trum(15, d, 0.0))), (13, Box::new(|d| Battle::new_ai(13, 3, d))), (28, Box::new(|d| Battle::new_ai(28, 2, d)))];
        let g: Vec<f64> = tr.iter().map(|(c, m)| tim(m, *c, 0)).collect(); for k in 1..=PHALE { let l: Vec<f64> = tr.iter().zip(&g).map(|((c, m), g)| g / tim(m, *c, k)).collect(); println!("TN {:<14} {} tb {:.3} | chiến lực đang tính {:.3}", TN[k].t, l.iter().map(|x| format!("{:.2}", x)).collect::<Vec<_>>().join(" "), l.iter().product::<f64>().powf(0.25), { let f = |k| { let d = doi(20, 0, k); d[0].cp() }; f(k) / f(0) }); }
    }
}
