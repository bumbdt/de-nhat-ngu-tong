// Linh văn của pháp bảo và uy của phẩm: những thứ chỉ thấy khi ra trận.
// Pháp bảo loại nào có linh văn loại đó, mạnh theo phẩm và cấp cường hóa. Cá từ Hoàng phẩm có uy riêng, phẩm sau có cả uy của phẩm trước.
use crate::battle::Battle;
use crate::data::*;
use crate::fish::*;
use crate::vfx::Vk;

/// linh văn của sáu loại pháp bảo theo thứ tự EQN: tên, trị số ở Linh phẩm (phần trăm)
pub const LV: [(&str, f64); 6] = [("Kiếm khí", 4.0), ("Phản chấn", 2.5), ("Tụ linh", 4.0), ("Vân ảnh", 1.6), ("Tĩnh tâm", 7.0), ("Hộ mệnh", 5.0)];
/// mỗi phẩm mạnh gấp mấy lần Linh phẩm; Phàm phẩm chưa có linh văn
const BAC: [f64; 7] = [0.0, 1.0, 1.6, 2.3, 3.2, 4.2, 5.5];
/// trị số linh văn của món loại i, phẩm r, cường hóa p
pub fn lv_so(i: usize, r: usize, p: u32) -> f64 { LV[i.min(5)].1 * BAC[r.min(6)] * (1.0 + 0.03 * p.min(15) as f64) }
/// phần trăm ghi gọn, một số lẻ
pub fn pt(v: f64) -> String { let s = format!("{:.1}", v); s.trim_end_matches('0').trim_end_matches('.').replace('.', ",") }
pub fn lv_ta(i: usize, r: usize, p: u32) -> String {
    let v = pt(lv_so(i, r, p)); if r == 0 { return "Phàm phẩm chưa có linh văn, từ Linh phẩm trở lên mới có".into(); }
    match i { 0 => format!("{}% đòn thường chém thêm một nhát bằng 60% công", v), 1 => format!("dội lại {}% sát thương phải nhận", v), 2 => format!("vào trận có sẵn {} nộ, nộ tích nhanh hơn {}%", v, v), 3 => format!("{}% tránh hẳn được đòn", v), 4 => format!("bị choáng, đóng băng, cấm chiêu ngắn đi {}%", v), _ => format!("máu xuống dưới 35% lần đầu thì hiện khiên bằng {}% máu", v) }
}
/// trị số sáu linh văn đang có trên người
pub fn lv_cua(f: &Fish) -> [f64; 6] { let mut o = [0.0; 6]; for (i, v) in o.iter_mut().enumerate() { if let Some(e) = f.eq.get(&i.to_string()) { *v = lv_so(i, e.r, e.p); } } o }
/// phần mà món ở ô k cộng cho con f khi ra trận: máu, công, linh lực, tốc độ, chiến lực
pub fn eq_cong(f: &Fish, k: usize) -> ([f64; 4], f64) { let mut g = f.clone(); g.eq.remove(&k.to_string()); eq_hon(&g, f) }
/// con b hơn con a bao nhiêu
pub fn eq_hon(a: &Fish, b: &Fish) -> ([f64; 4], f64) { let (x, y) = (a.bst(), b.bst()); ([y[0] - x[0], y[1] - x[1], y[2] - x[2], y[3] - x[3]], b.cp() - a.cp()) }

/// sức của từng phẩm so với Phàm phẩm: phẩm cao giãn ra rõ rệt
pub const PHAM_X: [f64; 7] = [1.0, 1.14, 1.30, 1.50, 1.78, 2.14, 2.60];
/// uy của phẩm: từ phẩm nào, tên, tác dụng
pub const UY: [(usize, &str, &str); 4] = [
    (3, "Hoàng uy", "vào trận có sẵn khiên bằng 10% máu"), (4, "Đế uy", "mười giây đầu cả phe địch đánh nhẹ đi 8%"),
    (5, "Tổ uy", "gục lần đầu thì đứng dậy với 30% máu"), (6, "Tiên uy", "vào trận đầy nộ, tung được tuyệt kỹ ngay"),
];
/// uy và linh văn không nằm trong bốn chỉ số nhưng ra trận đáng thêm bấy nhiêu phần sức, đo bằng mophong::gia_uy; cộng vào chiến lực cho con số nói đúng sức thật
const UY_X: [f64; 7] = [1.0, 1.0, 1.0, 1.02, 1.05, 1.32, 1.42]; const LV_X: [f64; 6] = [0.0012, 0.0012, 0.0078, 0.0043, 0.0010, 0.0029];
pub fn cp_them(f: &Fish) -> f64 { UY_X[f.rk().min(6)] * (1.0 + f.eq.values().map(|e| lv_so(e.i, e.r, e.p) * LV_X[e.i.min(5)]).sum::<f64>()) * crate::bo::cp_x(&crate::bo::tong(f)) }
const KHIEN: f64 = 0.10; const YEU: (f64, f64) = (10.0, 0.08); const DAY: f64 = 0.30; const NHAT: f64 = 0.60;

impl Battle {
    /// lúc vào trận: nộ của Tụ linh, uy của từng con
    pub fn uy_vao(&mut self) {
        self.bo_vao();
        for i in 0..self.u.len() {
            let u = &mut self.u[i]; if u.lv[2] > 0.0 { u.rg = (u.rg + u.lv[2]).min(100.0); } let (foe, uy) = (u.foe, u.uy);
            if uy >= 3 && !self.mt.nokh { u.sh = u.sh.max(u.max * KHIEN); } if uy >= 6 { u.rg = 100.0; }
            if uy >= 4 { for v in self.u.iter_mut().filter(|v| v.foe != foe) { v.tt.yeu = (v.tt.yeu.0.max(YEU.0), v.tt.yeu.1.max(YEU.1)); } }
        }
    }
    /// đánh thường xong: phi kiếm có lúc chém thêm một nhát
    pub fn kiem_khi(&mut self, a: usize, b: usize) {
        if self.u[a].lv[0] <= 0.0 || self.u[b].hp <= 0.0 || r() * 100.0 >= self.u[a].lv[0] { return; }
        let v = self.u[a].atk * NHAT; let o = self.dl; self.dl = o + 0.16; self.vis(Vk::Kiem, "kim", a, b, 0.5); self.chu_noi(a, "Kiếm khí", hex("#ffe08a"), 1.0); self.dmg(a, b, v, Some("kim")); self.dl = o;
    }
    /// con b vừa mất d máu vì đòn của a: giáp dội lại, ngọc bội hiện khiên
    pub fn giap_ngoc(&mut self, a: usize, b: usize, d: f64) {
        if d <= 0.0 { return; }
        if self.u[b].lv[1] > 0.0 && self.u[a].hp > 1.0 { let m = (d * self.u[b].lv[1] / 100.0).min(self.u[a].max / 14.0).min(self.u[a].hp - 1.0); if m >= 1.0 { if self.t - self.u[b].lvt > 1.2 { self.u[b].lvt = self.t; self.vis(Vk::Phan, "tho", b, a, 0.35); } self.thang(a, m, hex("#ffc07a"), ""); } }
        let u = &mut self.u[b]; if u.lv[5] > 0.0 && !u.hm && u.hp > 0.0 && u.hp < u.max * 0.35 && !self.mt.nokh { u.hm = true; u.sh = u.sh.max(u.max * u.lv[5] / 100.0); self.vis(Vk::Shield, "thuy", b, b, 0.8); self.chu_noi(b, "Hộ mệnh", hex("#a8f0ff"), 1.6); }
    }
    /// Tổ uy: vừa gục thì đứng dậy, mỗi trận một lần
    pub fn day_lai(&mut self) {
        for i in 0..self.u.len() { let u = &mut self.u[i]; if u.uy < 5 || u.hd || u.hp > 0.0 { continue; } u.hd = true; u.hp = (u.max * DAY).max(1.0); u.hv = u.hp; u.die = 0.0; u.bn = 0.0; u.stun = 0.0; u.slow = 0.0; u.tt.xoa_xau(); let o = self.dl; self.dl = 0.0; self.vis(Vk::Rev, "hoa", i, i, 1.4); self.chu_noi(i, "Tổ uy, đứng dậy", hex("#e0b0ff"), 1.8); self.dl = o; self.snd.push("bloom"); }
    }
}
#[cfg(test)]
mod thu {
    use super::*;
    fn ca(id: &str, rk: usize) -> Fish { let mut f = Fish::new("koi"); f.id = id.into(); f.cg = 12; f.lv = 125; f.hg = 90.0; f.le = "kim".into(); f.s = vec![60.0; 6]; f.g = Some(crate::fx::demo_gene("koi", rk, "scale", "", 0.0)); f }
    fn deo(f: &mut Fish, i: usize, r: usize) { f.eq.insert(i.to_string(), Equip { i, r, v: 40.0, p: 0, ..Default::default() }); }
    fn tran(f: Fish) -> Battle { let mut e = ca("dich", 0); e.le = "kim".into(); let b = e.bst(); Battle::with_foes(0, vec![f], vec![crate::battle::unit(e, [b[0] * 50.0, b[1], b[2], b[3]], true, false)], None) }
    #[test]
    fn linh_van_co_that() {
        // phẩm cao hơn, cường hóa hơn thì mạnh hơn; Phàm phẩm không có
        for i in 0..6 { assert_eq!(lv_so(i, 0, 15), 0.0); for r in 1..6 { assert!(lv_so(i, r + 1, 0) > lv_so(i, r, 0) && lv_so(i, r, 5) > lv_so(i, r, 0)); } }
        // Kiếm khí: nhiều đòn thì có đòn chém thêm, không đeo kiếm thì không
        let dem = |co: bool| { let mut f = ca("a", 2); if co { deo(&mut f, 0, 6); } let mut b = tran(f); b.nhin = true; let mut n = 0; for _ in 0..400 { b.u[1].hp = b.u[1].max; let m = b.fx.len(); b.kiem_khi(0, 1); if b.fx.len() > m { n += 1; } b.fx.clear(); } n }; assert_eq!(dem(false), 0); let n = dem(true); assert!(n > 50 && n < 130, "{}", n);
        // Phản chấn: kẻ đánh mất máu; Hộ mệnh: máu thấp thì có khiên, chỉ một lần
        let mut f = ca("a", 2); deo(&mut f, 1, 6); deo(&mut f, 5, 6); let mut b = tran(f); let h = b.u[1].hp; b.u[0].hp = b.u[0].max * 0.30; b.giap_ngoc(1, 0, 100.0); assert!(b.u[1].hp < h && b.u[0].sh > b.u[0].max * 0.2); b.u[0].sh = 0.0; b.giap_ngoc(1, 0, 100.0); assert_eq!(b.u[0].sh, 0.0);
        // Tụ linh: vào trận nhiều nộ hơn
        let r0 = tran(ca("a", 2)).u[0].rg; let mut f = ca("a", 2); deo(&mut f, 2, 6); assert!(tran(f).u[0].rg > r0 + 20.0);
    }
    #[test]
    fn uy_theo_pham() {
        let b = tran(ca("a", 2)); assert!(b.u[0].sh == 0.0 && b.u[1].tt.yeu.0 == 0.0); let b = tran(ca("a", 3)); assert!(b.u[0].sh > 0.0 && b.u[1].tt.yeu.0 == 0.0); let b = tran(ca("a", 4)); assert!(b.u[1].tt.yeu.0 > 0.0 && b.u[0].rg < 100.0);
        let mut b = tran(ca("a", 5)); b.u[0].hp = -5.0; b.step(0.05, false); assert!(b.end == 0 && b.u[0].hp > 0.0 && b.u[0].hd); b.u[0].hp = -5.0; for _ in 0..3 { b.step(0.05, false); } assert_eq!(b.end, 2); assert_eq!(tran(ca("a", 6)).u[0].rg, 100.0);
        for w in PHAM_X.windows(2) { assert!(w[1] > w[0] * 1.1); } let (a, b) = (ca("a", 3).cp(), ca("a", 6).cp()); assert!(b / a > 1.6, "Tiên chỉ hơn Hoàng {}", b / a);
    }
    #[test]
    fn mon_do_cong_dung() { let mut f = ca("a", 2); deo(&mut f, 0, 3); let (d, cp) = eq_cong(&f, 0); assert!(d[1] > 0.0 && d[0] == 0.0 && cp > 0.0); let mut g = f.clone(); g.eq.clear(); assert!((f.cp() - g.cp() - cp).abs() < 2.0); }
}
