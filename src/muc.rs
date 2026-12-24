// Nhiệm vụ dẫn đường (dòng ở thanh trên, chạm để tới đúng chỗ) và hướng dẫn tân thủ (từng bước, có vùng sáng chỉ chỗ bấm).
use super::*;
use crate::da::{self, rgb};

/// câu, loại, cần bao nhiêu, thưởng hạ thạch
pub struct Muc { pub t: &'static str, pub k: &'static str, pub n: f64, pub x: f64 }
const fn m(t: &'static str, k: &'static str, n: f64, x: f64) -> Muc { Muc { t, k, n, x } }
pub const MUC: [Muc; 27] = [
    m("Cho cá ăn 10 viên mồi", "fed", 10.0, 50.0), m("Đào vỡ 5 khối khoáng", "coin", 5.0, 80.0), m("Vượt 2 cửa ải", "ai", 2.0, 100.0), m("Gieo 3 hạt ở Dược viên", "gieo", 3.0, 60.0),
    m("Nuôi 5 con cá", "ca", 5.0, 120.0), m("Luyện 1 lò đan", "lo", 1.0, 150.0), m("Bán 5 vật liệu ở Thương hội", "ban", 5.0, 120.0), m("Có cá đạt Khấu Cung", "cg", 1.0, 200.0),
    m("Thắng một tông trên Vạn Tông Bảng", "tb", 1.0, 300.0), m("Vượt xong 5 cửa ải Khấu Cung", "ai", 10.0, 300.0), m("Nở 2 viên linh noãn", "hatch", 2.0, 300.0), m("Bày 2 món trang trí trong bể", "de", 2.0, 250.0),
    m("Có cá Thánh phẩm trở lên", "rk2", 1.0, 1500.0), m("Lên hạng 3.000 Vạn Tông Bảng", "tb", 5.0, 2000.0), m("Vượt 25 cửa ải", "ai", 25.0, 2000.0), m("Có cá đạt Chân Mệnh", "cg", 6.0, 3000.0),
    m("Có đệ tử hóa hình người", "hh", 1.0, 5000.0), m("Luyện 20 viên đan", "dan", 20.0, 3000.0), m("Lên hạng 900 Vạn Tông Bảng", "tb", 9.0, 8000.0), m("Có cá đạt Cổ Thánh", "cg", 13.0, 12000.0),
    m("Vào 100 hạng đầu Vạn Tông Bảng", "tb", 18.0, 40000.0), m("Phi thăng Thập Tam Châu", "cg", 19.0, 100000.0), m("Phi thăng Tam Tiên Giới", "cg", 34.0, 500000.0), m("Vào 10 hạng đầu Vạn Tông Bảng", "tb", 28.0, 500000.0),
    m("Có cá Tiên phẩm", "rk6", 1.0, 500000.0), m("Chứng đạo Chân Tiên", "cg", 45.0, 1000000.0), m("Đứng đầu Vạn Tông Bảng", "tb", 37.0, 2000000.0),
];
/// vị trí cũ (21 nhiệm vụ của bản trước 1.15) sang vị trí mới
const CU_MOI: [usize; 22] = [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 14, 15, 17, 19, 21, 21, 22, 24, 25, 26];

impl State {
    pub fn muc_v(&self, k: &str) -> f64 {
        let st = |k: &str| self.st.get(k).copied().unwrap_or(0.0); let dem = |r: usize| self.fish.iter().filter(|f| f.rk() >= r).count() as f64;
        match k { "ai" => self.ai as f64, "ca" => self.fish.len() as f64, "cg" => self.max_cg() as f64, "tb" => self.tb as f64, "de" => self.de.len() as f64, "rk2" => dem(2), "rk6" => dem(6), "hh" => self.fish.iter().filter(|f| !f.hh.is_empty()).count() as f64 + st("pt"), k => st(k) }
    }
    /// bản lưu cũ: dời dòng nhiệm vụ sang danh sách mới
    pub fn nang_ban(&mut self) { if self.ver < 4 { self.goal = CU_MOI[self.goal.min(21)]; self.ver = 4; self.dau = 1; } }
}

/// một bước hướng dẫn: biểu tượng, tên, lời
const BUOC: [(&str, &str, &str); 6] = [
    ("u_tha", "Cho cá ăn", "Chạm vào mặt nước để rải mồi. Cá ăn thì lớn, vui và lên cấp nhanh."),
    ("fo_cam", "Cho cả hồ ăn", "Khi nhiều con đói, nút này cho cả hồ ăn no một lượt."),
    ("t_detu", "Xem đệ tử", "Mỗi con cá là một đệ tử, có linh căn, sức mạnh và cảnh giới riêng. Mở ra xem thử."),
    ("t_map", "Bản đồ tông môn", "Mỗi tòa lầu là một việc: đào khoáng, luyện đan, vượt ải. Lầu mới mở dần khi cá đột phá."),
    ("f_mo", "Đào khoáng", "Vào Khoáng Mạch ở bản đồ, chạm vách đá cho tới khi vỡ để lấy linh thạch."),
    ("f_nhiemvu", "Không biết làm gì tiếp?", "Chạm dòng nhiệm vụ này, game đưa bạn tới đúng chỗ. Đi hết dòng này là tới ngôi đầu Vạn Tông Bảng."),
];
pub const SO_BUOC: u32 = BUOC.len() as u32;
impl App {
    /// chạm dòng nhiệm vụ: mở đúng trang cần tới
    pub fn muc_toi(&mut self) {
        let Some(q) = MUC.get(self.st.goal) else { return }; let (p, ten) = match q.k { "coin" => (Panel::Mine, ""), "ai" => (Panel::Pass, "Vượt ải"), "gieo" => (Panel::Garden, ""), "ca" => (Panel::Shop(0), ""), "lo" | "dan" => (Panel::Alchemy, "Đan phòng"), "ban" => (Panel::Trade, "Thương hội"), "tb" => (Panel::Tb, "Vạn Tông Bảng"), "hatch" => (Panel::Breed, ""), "de" => (Panel::Market(4), ""), "rk2" | "rk6" => (Panel::Breed, ""), "cg" | "hh" => (Panel::List, ""), _ => { self.say("Chạm vào mặt nước để rải mồi cho cá."); return } };
        if let Some(c) = unl_of(ten) { if self.st.max_cg() < c && self.st.adm == 0 { self.say(format!("{} mở khi có cá đạt {}. Cho cá ăn đều để lên cấp nhanh.", ten, cg_name(c))); return; } } self.open(p);
    }
    /// bước hướng dẫn đang hiện: số thứ tự, vùng sáng, thẻ lời
    fn tut_o(&self) -> Option<(usize, Rect, Rect)> {
        let i = self.st.tut? as usize; if i >= BUOC.len() || self.panel != Panel::None || self.kp.is_some() || self.no.is_some() || self.man.is_some() || self.ask.is_some() { return None; }
        let g = &self.g; let (lw, lh) = (g.lw, g.lh); let y0 = lh - 124.0; let mw = lw * 0.55 - 10.0; let w4 = (lw - 44.0) / 4.0; let nut = |j: usize| Rect::new(10.0 + j as f32 * (w4 + 8.0), y0 + 56.0, w4, 60.0);
        let o = match i { 0 => Rect::new(lw * 0.12, 150.0, lw * 0.76, lh * 0.26), 1 => Rect::new(18.0 + mw, y0 + 8.0, lw - 28.0 - mw, 40.0), 2 => nut(0), 3 | 4 => nut(3), _ => Rect::new(60.0, 33.0, lw - 114.0, 18.0) };
        let n = g.wrap(BUOC[i].2, 14.0, lw - 28.0 - 92.0).len(); let h = (62.0 + n as f32 * 19.0).max(98.0) + 48.0; let y = match i { 0 => o.y + o.h + 40.0, 5 => 112.0, _ => y0 - h - 84.0 }; Some((i, o, Rect::new(14.0, y, lw - 28.0, h)))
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
        let nay = (t * 5.0).sin() * 5.0; let cx = o.x + o.w / 2.0; if i == 0 { let q = (t * 0.7).fract(); g.fx_ring(cx, o.y + o.h / 2.0, 60.0, 34.0, rgb(0xffe9a0), q); g.bt("fo_cam", cx, o.y + o.h / 2.0 - 40.0 * (1.0 - q), 30.0, 1.0 - q * 0.5, 0.0); } else if i == 5 { g.bt("u_len", cx, o.y + o.h + 26.0 + nay, 38.0, 1.0, 0.0); } else { g.bt_xoay("u_len", cx, o.y - 28.0 - nay, 38.0, 1.0, std::f32::consts::PI, 1.0); }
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
    fn du_muc() { // mỗi nhiệm vụ có loại hợp lệ, cảnh giới và hạng cần tới đều đạt được; chỉ số dời hợp lệ
        for q in MUC.iter() { assert!(q.n > 0.0 && q.x > 0.0); if q.k == "tb" { assert!(q.n as usize <= tongbang::TONG.len()); } if q.k == "cg" { assert!(q.n as u32 <= CG_MAX); } }
        for i in CU_MOI { assert!(i < MUC.len()); } let mut s = State::default(); s.ver = 3; s.goal = 16; s.nang_ban(); assert_eq!(MUC[s.goal].k, "cg");
        for i in 1..tongbang::TONG.len() { assert!(tongbang::TONG[i].h < tongbang::TONG[i - 1].h && tongbang::TONG[i].c >= tongbang::TONG[i - 1].c); }
    }
    #[test]
    fn leo_bang() { // thắng đủ 37 tông thì đứng đầu, có ngai; thủ ngôi có hạn mỗi ngày và khó dần
        let mut s = State::default(); assert_eq!(s.hang(), 10000); for i in 0..37 { let u = s.tb_doi(); assert!(!u.is_empty() && u.iter().all(|u| u.hp.is_finite() && u.hp > 0.0 && u.atk > 0.0), "tông {}", i); s.tb_thang(); } assert!(s.nhat() && s.hang() == 1 && s.de.contains_key("ngai"));
        let a: f64 = s.tb_doi().iter().map(cp_u).sum(); assert_eq!(s.thu_con(), 3); for _ in 0..3 { s.tb_thang(); } assert_eq!(s.thu_con(), 0); let b: f64 = s.tb_doi().iter().map(cp_u).sum(); assert!(b > a);
    }
}
