// Hướng dẫn tân thủ: từng bước, có vùng sáng chỉ chỗ bấm. Việc dẫn đường về sau do thẻ chương lo (hanhtrinh.rs).
use super::*;
use crate::da::{self, rgb};

impl State {
    /// nâng bản lưu cũ lên cấu trúc mới
    pub fn nang_ban(&mut self) { if self.ver < 4 { self.dau = 1; } if self.ver < 5 { self.nang_chuong(); self.ver = 5; } }
}

/// một bước hướng dẫn: biểu tượng, tên, lời
const BUOC: [(&str, &str, &str); 6] = [
    ("u_tha", "Cho cá ăn", "Chạm vào mặt nước để rải mồi. Cá ăn thì lớn, vui và lên cấp nhanh."),
    ("fo_cam", "Cho cả hồ ăn", "Khi nhiều con đói, nút này cho cả hồ ăn no một lượt. Cá đang no thì bấm để đổi mồi."),
    ("t_detu", "Xem đệ tử", "Mỗi con cá là một đệ tử, có linh căn, sức mạnh và cảnh giới riêng. Mở ra xem thử."),
    ("t_map", "Bản đồ tông môn", "Mỗi tòa lầu là một việc: đào khoáng, luyện đan, vượt ải. Lầu mới mở dần khi cá đột phá."),
    ("f_mo", "Đào khoáng", "Vào Khoáng Mạch ở bản đồ, chạm vách đá cho tới khi vỡ để lấy linh thạch."),
    ("t_hanh", "Không biết làm gì tiếp?", "Bấm Đi tới ở ô nhiệm vụ này, game đưa bạn tới đúng việc cần làm. Đi hết 25 chương là đón được sư phụ về."),
];
pub const SO_BUOC: u32 = BUOC.len() as u32;
impl App {
    /// bước hướng dẫn đang hiện: số thứ tự, vùng sáng, thẻ lời
    fn tut_o(&self) -> Option<(usize, Rect, Rect)> {
        let i = self.st.tut? as usize; if i >= BUOC.len() || self.panel != Panel::None || self.kp.is_some() || self.no.is_some() || self.man.is_some() || self.ask.is_some() { return None; }
        let g = &self.g; let (lw, lh) = (g.lw, g.lh); let y0 = lh - crate::man::DAY; let nut = |j: usize| crate::hud::o_nut(lw, lh, j);
        let o = match i { 0 => Rect::new(lw * 0.12, 236.0, lw * 0.62, lh * 0.22), 1 => crate::man::o_an(lw), 2 => nut(0), 3 | 4 => nut(4), _ => crate::man::o_nv() };
        let n = g.wrap(BUOC[i].2, 14.0, lw - 28.0 - 92.0).len(); let h = (62.0 + n as f32 * 19.0).max(98.0) + 48.0; let y = match i { 0 => o.y + o.h + 40.0, 1 => o.y + o.h + 70.0, 5 => o.y + o.h + 60.0, _ => y0 - h - 84.0 }; Some((i, o, Rect::new(14.0, y, lw - 28.0, h)))
    }
    /// chặn chạm ngoài vùng sáng trong lúc hướng dẫn (gọi trước mọi xử lý chạm)
    pub fn tut_chan(&mut self) { if let Some((i, o, t)) = self.tut_o() { if let Some(c) = self.inp.click { if !(o.contains(c) || t.contains(c) || i == 0 && self.tank().contains(c)) { self.inp.click = None; } } } }
    /// tự sang bước khi người chơi làm xong
    pub fn tut_buoc(&mut self) {
        let Some(i) = self.st.tut else { return }; let st = |k: &str| self.st.st.get(k).copied().unwrap_or(0.0); let xong = match i { 0 => st("fed") >= 3.0, 1 => st("anho") >= 1.0, 2 => matches!(self.panel, Panel::List | Panel::Info(_)), 3 => matches!(self.panel, Panel::Act | Panel::Lau(_)), 4 => st("coin") >= 1.0, _ => false };
        if xong { self.st.tut = Some(i + 1); sfx("bloom"); self.st.save(); }
    }
    pub fn tut_ve(&mut self) {
        let Some((i, o, c)) = self.tut_o() else { return }; let g = &self.g; let (lw, lh) = (g.lw, g.lh); let t = self.t; let toi = Color::new(0.0, 0.03, 0.05, 0.50); let (b, tt, _) = BUOC[i];
        g.rect(0.0, 0.0, lw, o.y, toi); g.rect(0.0, o.y + o.h, lw, lh - o.y - o.h, toi); g.rect(0.0, o.y, o.x, o.h, toi); g.rect(o.x + o.w, o.y, lw - o.x - o.w, o.h, toi);
        let n = 2.0 + 2.0 * (t * 4.0).sin(); g.rline(o.x - n, o.y - n, o.w + 2.0 * n, o.h + 2.0 * n, 2.4, rgb(0xffe08a)); for (x, y) in [(o.x - n, o.y - n), (o.x + o.w + n, o.y - n), (o.x - n, o.y + o.h + n), (o.x + o.w + n, o.y + o.h + n)] { g.fx_star(x, y, 20.0, alpha(rgb(0xffe9a0), 0.9)); }
        let nay = (t * 5.0).sin() * 5.0; let cx = o.x + o.w / 2.0; if i == 0 { let q = (t * 0.7).fract(); g.fx_ring(cx, o.y + o.h / 2.0, 60.0, 34.0, rgb(0xffe9a0), q); g.bt("fo_cam", cx, o.y + o.h / 2.0 - 40.0 * (1.0 - q), 30.0, 1.0 - q * 0.5, 0.0); } else if i == 5 || i == 1 { g.bt("u_len", cx, o.y + o.h + 26.0 + nay, 38.0, 1.0, 0.0); } else { g.bt_xoay("u_len", cx, o.y - 28.0 - nay, 38.0, 1.0, std::f32::consts::PI, 1.0); }
        g.hop(c.x, c.y, c.w, c.h, da::BANG, rgb(0x1d464f), rgb(0x0a181c)); g.hop(c.x + 14.0, c.y + 16.0, 58.0, 58.0, da::O_DO, rgb(0xd8a94e), rgb(0x5f8a92)); g.bt(b, c.x + 43.0, c.y + 45.0, 48.0, 1.0, 0.0); g.title_text(tt, c.x + 82.0, c.y + 34.0, 18.0, rgb(0xfbe3a6));
        for j in 0..BUOC.len() { let on = j <= i; g.hop(c.x + c.w - 18.0 - (BUOC.len() - j) as f32 * 9.0, c.y + 14.0, 7.0, 7.0, da::DAY, if on { rgb(0xf3cb6b) } else { rgb(0x2a4148) }, if on { rgb(0xb27a28) } else { rgb(0x1a2a2f) }); }
        for (j, l) in g.wrap(BUOC[i].2, 14.0, c.w - 92.0).iter().enumerate() { g.text(l, c.x + 82.0, c.y + 57.0 + j as f32 * 19.0, 14.0, INK); }
        let cuoi = i + 1 == BUOC.len(); let bw = (c.w - 36.0) / 2.0; let by = c.y + c.h - 47.0;
        if !cuoi && button(g, &self.inp, c.x + 14.0, by, bw, 36.0, "Bỏ hướng dẫn", true, false) { self.st.tut = Some(99); self.st.save(); self.inp.click = None; return; }
        if button(g, &self.inp, if cuoi { c.x + 14.0 } else { c.x + 22.0 + bw }, by, if cuoi { c.w - 28.0 } else { bw }, 36.0, if cuoi { "Nhận quà tân thủ" } else { "Bước sau" }, true, true) {
            if cuoi { self.st.xu += 300.0; self.st.ngoc += 20.0; self.st.tut = Some(99); self.say("Nhận 300 hạ thạch và 20 ngọc!"); sfx("rare"); } else { self.st.tut = Some(i as u32 + 1); } self.st.save(); self.inp.click = None; return;
        }
        if self.inp.click.map_or(false, |p| c.contains(p)) { self.inp.click = None; }
    }
}
#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn hang_tong() { for i in 1..tongbang::TONG.len() { assert!(tongbang::TONG[i].h < tongbang::TONG[i - 1].h && tongbang::TONG[i].c >= tongbang::TONG[i - 1].c); } }
    #[test]
    fn leo_bang() { // thắng đủ 37 tông thì đứng đầu, có ngai; thủ ngôi có hạn mỗi ngày và khó dần
        let mut s = State::default(); assert_eq!(s.hang(), 10000); for i in 0..37 { let u = s.tb_doi(); assert!(!u.is_empty() && u.iter().all(|u| u.hp.is_finite() && u.hp > 0.0 && u.atk > 0.0), "tông {}", i); s.tb_thang(); } assert!(s.nhat() && s.hang() == 1 && s.de.contains_key("ngai"));
        let a: f64 = s.tb_doi().iter().map(cp_u).sum(); assert_eq!(s.thu_con(), 3); for _ in 0..3 { s.tb_thang(); } assert_eq!(s.thu_con(), 0); let b: f64 = s.tb_doi().iter().map(cp_u).sum(); assert!(b > a);
    }
}
