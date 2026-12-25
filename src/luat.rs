// Đặc tính của boss trong trận: mai giáp, nọc độc, triệu hồi... Mỗi đặc tính có nhịp riêng, lời báo trên sàn và một mẹo đối phó.
use super::*;
use crate::vfx::Vk;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Luat { Giap, Doc, Goi, Han, Loi, Cuong, Hoi, Phan, Ao, Nuot, Dau }
use Luat::*;
impl Luat {
    /// tên, biểu tượng, tác dụng, mẹo
    pub fn mo_ta(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Giap => ("Mai giáp", "rs_mt", "Cứ 12 giây dựng một lớp khiên dày", "Mang chiêu xuyên khiên hoặc xóa khiên, không thì chờ khiên vỡ rồi hãy ra tuyệt kỹ"),
            Doc => ("Nọc độc", "nd_benh", "Cả đội trúng độc, mất máu từng giây", "Mang một cá biết hồi máu hoặc thanh tẩy, thường là hệ Mộc, hệ Thủy"),
            Goi => ("Triệu hồi", "f_thuyquan", "Còn 75%, 50%, 25% máu thì gọi thêm lính", "Dùng tuyệt kỹ đánh cả đội địch để dọn lính"),
            Han => ("Hàn khí", "le_thuy", "Cả đội bị chậm, con chậm nhất đông cứng", "Cá hệ Hỏa không sợ lạnh"),
            Loi => ("Lôi kích", "u_set", "Sét đánh con đang nhiều nộ nhất, làm mất nộ", "Đầy nộ thì tung tuyệt kỹ ngay; cấm chiêu nó thì nó không gọi sét được"),
            Cuong => ("Cuồng nộ", "le_hoa", "Dưới 40% máu thì đánh mạnh và nhanh hơn hẳn", "Để dành tuyệt kỹ cho đoạn cuối, kết liễu thật nhanh"),
            Hoi => ("Hồi sinh lực", "sn1", "Cứ 11 giây hồi 5% máu, đang bị đốt thì chỉ hồi 2%", "Đánh dồn, hoặc giữ cho nó luôn bị đốt"),
            Phan => ("Phản kích", "tr_chien", "Trả lại một phần sát thương cho con vừa đánh", "Cho cá nhiều máu hoặc cá có khiên ra trận"),
            Ao => ("Huyễn ảnh", "tr_linh", "Có lúc hóa thành ảo ảnh, phần lớn đòn đánh hụt", "Thấy nó mờ đi thì giữ tuyệt kỹ lại"),
            Nuot => ("Nuốt chửng", "u_so", "Nuốt con yếu nhất đội trong vài giây", "Giữ máu cả ba con đồng đều, đừng để con nào quá yếu"),
            Dau => ("Nhiều đầu", "yd1", "Mỗi lượt cắn ba miếng vào ba chỗ khác nhau", "Khiên cả đội rất lợi, chiêu khiêu khích và phản đòn càng lợi"),
        }
    }
    /// nhịp lặp lại (giây) và lần đầu
    fn nhip(self) -> (f64, f64) { match self { Giap => (12.0, 5.0), Doc => (9.5, 4.0), Han => (10.0, 6.0), Loi => (8.0, 5.0), Hoi => (11.0, 9.0), Ao => (10.0, 6.0), Nuot => (15.0, 8.0), _ => (1e9, 1e9) } }
}
/// đặc tính đang chạy trong trận: loại, đồng hồ, số lần đã dùng
pub struct Dang { pub l: Luat, pub t: f64, pub n: u32 }
pub fn dang(l: &[Luat]) -> Vec<Dang> { l.iter().enumerate().map(|(i, &l)| Dang { l, t: l.nhip().1 + i as f64 * 1.7, n: 0 }).collect() }

impl Battle {
    fn trum(&self) -> Option<usize> { self.u.iter().position(|u| u.foe && u.boss && u.hp > 0.0) }
    fn co_luat(&self, l: Luat) -> bool { self.luat.iter().any(|d| d.l == l) }
    fn bao(&mut self, l: Luat) { if self.ban.is_none() && self.t > 0.5 { self.ban = Some((l.mo_ta().0.into(), hex("#ff9a7a"), 1.1, String::new())); } }
    fn chu(&mut self, i: usize, s: &str, c: Color) { let (x, y) = (self.u[i].x, self.u[i].y); self.fx.push(Fx { x, y: y - 64.0, s: s.into(), c, t: 1.0, z: 1.0 }); }
    /// đòn đánh vào boss: hụt vì ảo ảnh, hoặc bị trả lại một phần. Trả về hệ số sát thương
    pub fn luat_trung(&mut self, a: usize, b: usize) -> f64 {
        if self.luat.is_empty() || !self.u[b].boss || self.u[a].foe { return 1.0; }
        if self.u[b].ao > 0.0 && r() < 0.75 { let (x, y) = (self.u[b].x, self.u[b].y); self.fx.push(Fx { x: x + (r() as f32 - 0.5) * 60.0, y: y - 40.0, s: "Hụt".into(), c: hex("#c8d8ff"), t: 1.0, z: 1.0 }); return 0.0; } 1.0
    }
    pub fn luat_tra(&mut self, a: usize, b: usize, d: f64) { if d > 0.0 && self.u[b].boss && !self.u[a].foe && self.co_luat(Phan) { let m = (d * 0.10).min(self.u[a].max * 0.09).round(); let u = &mut self.u[a]; u.hp = (u.hp - m).max(1.0); let (x, y) = (u.x, u.y); self.fx.push(Fx { x, y: y - 30.0, s: format!("-{}", m), c: hex("#ff9a5a"), t: 0.8, z: 1.0 }); } }
    /// số miếng cắn mỗi lượt thường của boss và sức mỗi miếng
    pub fn luat_can(&self, a: usize) -> (usize, f64) { if self.u[a].foe && self.u[a].boss && self.co_luat(Dau) { (3, 0.46) } else { (1, 1.0) } }
    pub fn luat_buoc(&mut self, dt: f64) {
        for u in self.u.iter_mut() { u.ao = (u.ao - dt).max(0.0); if u.nuot > 0.0 { u.nuot -= dt; if u.hp > 0.0 { u.hp = (u.hp - u.max * 0.055 * dt).max(1.0); } if u.nuot <= 0.0 { u.nuot = 0.0; } } if u.gkh > 0.0 { u.gkh -= dt; if u.gkh <= 0.0 { u.sh = 0.0; } } }
        if self.luat.is_empty() { return; } let Some(b) = self.trum() else { for u in self.u.iter_mut() { if u.foe && u.hp > 0.0 && !u.boss { u.hp = 0.0; } u.nuot = 0.0; } return };
        for j in 0..self.luat.len() {
            let l = self.luat[j].l; self.luat[j].t -= dt; let toi = self.luat[j].t <= 0.0; let ti = self.u[b].hp / self.u[b].max; let ta: Vec<usize> = (0..self.u.len()).filter(|&i| !self.u[i].foe && self.u[i].hp > 0.0).collect(); if ta.is_empty() { return; } let el = self.u[b].f.le.clone();
            match l {
                Goi => { let n = self.luat[j].n; if n < 3 && ti < 0.75 - 0.25 * n as f64 { self.luat[j].n += 1; self.bao(l); self.goi_linh(b); } continue; }
                Cuong => { if self.luat[j].n == 0 && ti < 0.40 { self.luat[j].n = 1; let u = &mut self.u[b]; u.atk *= 1.32; u.lin *= 1.32; u.spd *= 1.35; u.cuong = true; self.bao(l); self.dl = 0.0; self.vis(Vk::Buff, "hoa", b, b, 1.2); self.shake = 0.4; self.snd.push("thunder"); } continue; }
                _ => if !toi { continue; }
            }
            if self.u[b].stun > 0.0 || self.u[b].tt.bang > 0.0 || self.u[b].tt.cam > 0.0 { self.luat[j].t = 0.4; continue; } // bị choáng, đóng băng, cấm chiêu thì chưa dùng được
            self.luat[j].t = l.nhip().0; self.luat[j].n += 1; self.dl = 0.0; self.bao(l); self.u[b].an = 0.35;
            match l {
                Giap => { let m = self.u[b].max * 0.09; let u = &mut self.u[b]; u.sh = u.sh.max(m); u.gkh = 5.5; self.vis(Vk::Shield, &el, b, b, 0.8); }
                Doc => { let d = self.u[b].atk * 0.17; for &i in &ta { self.vis(Vk::Hit, "moc", b, i, 0.5); if self.u[i].tt.mien > 0.0 { continue; } let q = &mut self.u[i].tt.doc; q.2 = q.2.max(d / 3.0); q.0 = (q.0 + 3).min(8); q.1 = 5.0; self.chu(i, "Trúng độc", hex("#a8f07a")); } }
                Han => { let cham = ta.iter().copied().filter(|&i| self.u[i].f.le != "hoa").min_by(|&x, &y| self.u[x].spd.partial_cmp(&self.u[y].spd).unwrap()); for &i in &ta { if self.u[i].f.le == "hoa" { continue; } self.vis(Vk::Hit, "thuy", b, i, 0.5); self.u[i].slow = self.u[i].slow.max(4.0); } if let Some(i) = cham { self.dong_bang(i, 1.3); } }
                Loi => { let i = *ta.iter().max_by(|&&x, &&y| self.u[x].rg.partial_cmp(&self.u[y].rg).unwrap()).unwrap(); self.vis(Vk::Hit, "moc", b, i, 0.6); let v = self.u[b].atk * 1.1; self.big = true; self.dmg(b, i, v, Some("kim")); self.big = false; let u = &mut self.u[i]; if u.rg > 45.0 { u.rg -= 45.0; } else { u.rg = 0.0; } self.chu(i, "Mất nộ", hex("#ffe84a")); self.snd.push("thunder"); }
                Hoi => { let u = &mut self.u[b]; let h = (u.max * if u.bn > 0.0 { 0.02 } else { 0.05 }).round(); u.hp = (u.hp + h).min(u.max); self.vis(Vk::Heal, "moc", b, b, 1.2); let (x, y) = (self.u[b].x, self.u[b].y); self.fx.push(Fx { x, y: y - 50.0, s: format!("+{}", h), c: hex("#9fffb0"), t: 1.0, z: 1.6 }); }
                Ao => { self.u[b].ao = 3.2; }
                Nuot => { let i = *ta.iter().min_by(|&&x, &&y| (self.u[x].hp / self.u[x].max).partial_cmp(&(self.u[y].hp / self.u[y].max)).unwrap()).unwrap(); if ta.len() > 1 { self.u[i].nuot = 3.6; self.u[i].stun = self.u[i].stun.max(3.6); self.chu(i, "Bị nuốt!", hex("#ffb0c8")); } }
                _ => {}
            }
        }
    }
    /// boss gọi hai con lính
    fn goi_linh(&mut self, b: usize) {
        let (mx, at, le) = (self.u[b].max, self.u[b].atk, self.u[b].f.le.clone()); let ten = self.mb.or(self.bc).map_or("Lính", |i| any(&MP[i].mobs)); let mau = self.u[b].f.clone();
        for s in 0..2 { let mut f = mau.clone(); let ks = sp_keys(); f.k = ks[(self.u.len() * 7 + s * 11) % ks.len()].into(); f.id = format!("linh{}", self.u.len()); f.n = ten.into(); f.le = le.clone(); let mut u = unit(f, [mx * 0.055, at * 0.30, at * 0.12, 44.0], true, false); u.x = 432.0 + 26.0 * s as f32; u.y = if s == 0 { 120.0 } else { 410.0 }; self.u.push(u); let i = self.u.len() - 1; self.vis(Vk::Rev, &le, b, i, 1.0); }
        self.snd.push("cast");
    }
}
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn du_dac_tinh() { for l in [Giap, Doc, Goi, Han, Loi, Cuong, Hoi, Phan, Ao, Nuot, Dau] { let m = l.mo_ta(); assert!(crate::da::o_bt(m.1).is_some(), "thiếu biểu tượng {}", m.1); assert!(m.2.len() > 10 && m.3.len() > 10); } }
    #[test]
    fn tran_boss_ket_thuc() { // trận nào cũng có hồi kết, máu không âm vô lý, lính chết theo trùm
        for i in 0..chuong::SO { let cg = MP[i].b.max(1); let doi: Vec<Fish> = ["koi", "rong", "vang"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.le = ["moc", "tho", "hoa"][j].into(); f.g = Some(crate::fx::demo_gene(k, 4, "scale", "", 0.0)); f }).collect();
            let mut b = hunt::tran_trum(i, doi, 0.0); let mut n = 0; while b.end == 0 && n < 6000 { b.cut.0 = 0.0; b.step(0.05, true); n += 1; for u in &b.u { assert!(u.hp.is_finite() && u.hp <= u.max * 1.001); } } assert!(b.end > 0, "chương {}", i + 1); if b.end == 1 { for u in b.u.iter().filter(|u| u.foe) { assert!(u.hp <= 0.0); } } }
    }
    #[test]
    #[ignore]
    fn do_du_doan() { for i in [0usize, 3, 9, 17, 22, 24] { let cg = MP[i].b.max(1); let doi: Vec<Fish> = ["koi", "rong", "vang"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.le = ["moc", "tho", "hoa"][j].into(); f.g = Some(crate::fx::demo_gene(k, 4, "scale", "", 0.0)); f }).collect();
        let t = std::time::Instant::now(); let mut nn = 0; for _ in 0..7 { let mut b = hunt::tran_trum(i, doi.clone(), 0.0); let mut n = 0; while b.end == 0 && n < 1500 { b.cut.0 = 0.0; b.step(0.07, true); n += 1; } nn += n; } println!("chương {}: {:.2} ms, {} bước", i + 1, t.elapsed().as_secs_f64() * 1000.0, nn); } }
}
