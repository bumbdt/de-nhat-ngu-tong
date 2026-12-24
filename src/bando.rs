// Bản đồ tông môn: màn Hoạt động dạng núi có các lầu, chạm lầu để mở tính năng.
use super::*;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;

#[derive(Clone, Copy, PartialEq)] pub enum Sh { Hall, Tower, Garden, Cave, Mine, Gate, Pier, Lake }
/// một lầu: tên, tâm x, chân y, bề rộng, số tầng, màu mái, dáng, các tính năng bên trong
pub struct Lau { pub n: &'static str, pub x: f32, pub y: f32, pub w: f32, pub f: usize, pub c: u8, pub s: Sh, pub it: &'static [&'static str] }
pub const MW: f32 = 366.0;
pub const MH: f32 = 940.0;
pub const LAU: [Lau; 16] = [
    Lau { n: "Phi Thăng Đài", x: 183.0, y: 188.0, w: 66.0, f: 3, c: 2, s: Sh::Hall, it: &["Phi Thăng Bảng"] },
    Lau { n: "Tàng Kinh Các", x: 80.0, y: 306.0, w: 78.0, f: 2, c: 1, s: Sh::Hall, it: &["Cảnh giới", "Nghiên cứu", "Đồ giám"] },
    Lau { n: "Đế Bá Điện", x: 288.0, y: 298.0, w: 82.0, f: 2, c: 3, s: Sh::Hall, it: &["Đế Bá", "Thủy quân", "Chinh phạt", "Kỳ ngộ"] },
    Lau { n: "Chính Điện", x: 183.0, y: 424.0, w: 116.0, f: 2, c: 2, s: Sh::Hall, it: &["Vạn Tông Bảng", "Nhiệm vụ", "Thành tựu", "Thỉnh cầu"] },
    Lau { n: "Luyện Đan Phòng", x: 66.0, y: 436.0, w: 70.0, f: 1, c: 0, s: Sh::Hall, it: &["Đan phòng"] },
    Lau { n: "Thí Luyện Tháp", x: 306.0, y: 446.0, w: 56.0, f: 3, c: 1, s: Sh::Tower, it: &["Thí Luyện Tháp", "Vượt ải", "Bảng chiến lực"] },
    Lau { n: "Luyện Khí Các", x: 183.0, y: 548.0, w: 78.0, f: 1, c: 1, s: Sh::Hall, it: &["Rèn pháp bảo", "Kho pháp bảo", "Túi đồ"] },
    Lau { n: "Dược Viên", x: 62.0, y: 558.0, w: 88.0, f: 1, c: 1, s: Sh::Garden, it: &["Dược viên"] },
    Lau { n: "Động Phủ", x: 306.0, y: 562.0, w: 84.0, f: 1, c: 1, s: Sh::Cave, it: &["Động phủ", "Trợ thủ", "Nền bể"] },
    Lau { n: "Thương Hội", x: 66.0, y: 672.0, w: 84.0, f: 2, c: 0, s: Sh::Hall, it: &["Thương hội", "Khu chợ"] },
    Lau { n: "Hội Tiên Đài", x: 183.0, y: 664.0, w: 74.0, f: 1, c: 0, s: Sh::Hall, it: &["Sự kiện", "Đèn thần", "Đua cá", "Vòng quay"] },
    Lau { n: "Tiền Trang", x: 302.0, y: 676.0, w: 68.0, f: 1, c: 2, s: Sh::Hall, it: &["Tiền trang"] },
    Lau { n: "Lịch Luyện", x: 183.0, y: 776.0, w: 86.0, f: 1, c: 3, s: Sh::Gate, it: &["Lịch luyện", "Thám hiểm"] },
    Lau { n: "Linh Tuyền", x: 66.0, y: 826.0, w: 92.0, f: 1, c: 0, s: Sh::Pier, it: &["Linh Tuyền"] },
    Lau { n: "Khoáng Mạch", x: 306.0, y: 792.0, w: 84.0, f: 1, c: 1, s: Sh::Mine, it: &["Đào khoáng"] },
    Lau { n: "Linh Trì", x: 183.0, y: 884.0, w: 130.0, f: 1, c: 1, s: Sh::Lake, it: &[] },
];

/// màu trời theo giờ Việt Nam: (trên, dưới, độ tối 0..1)
fn sky(h: f32) -> (Color, Color, f32) {
    const P: [(f32, &str, &str, f32); 9] = [(0.0, "#141c44", "#33457c", 1.0), (4.5, "#141c44", "#33457c", 1.0), (6.0, "#7a9cd0", "#ffc9a4", 0.35), (7.5, "#7cc2ea", "#d3eef6", 0.0), (16.0, "#7cc2ea", "#d3eef6", 0.0), (17.5, "#7f9fd0", "#ffcf94", 0.2), (18.5, "#54508c", "#f08a62", 0.5), (19.6, "#141c44", "#33457c", 1.0), (24.0, "#141c44", "#33457c", 1.0)];
    for i in 0..8 { let (a, b) = (P[i], P[i + 1]); if h >= a.0 && h < b.0 { let k = (h - a.0) / (b.0 - a.0); return (mix(hex(a.1), hex(b.1), k), mix(hex(a.2), hex(b.2), k), a.3 + (b.3 - a.3) * k); } }
    (hex("#141c44"), hex("#33457c"), 1.0)
}
pub fn hour() -> f32 { if let Ok(v) = std::env::var("NGU_HOUR") { return v.parse().unwrap_or(12.0); } ((now_ms() / 1000.0 + 7.0 * 3600.0).rem_euclid(86400.0) / 3600.0) as f32 }

/// cọ vẽ: dời theo gốc bản đồ, nhuộm màu theo đêm
struct Br<'a> { g: &'a Gfx, ox: f32, oy: f32, n: f32, dim: f32 }
impl Br<'_> {
    fn c(&self, s: &str) -> Color { self.t(hex(s)) }
    fn t(&self, c: Color) -> Color { let m = |v: f32, k: f32| v * (1.0 - self.n * (1.0 - k)); let d = Color::new(m(c.r, 0.36), m(c.g, 0.42), m(c.b, 0.62), c.a); if self.dim > 0.0 { let l = d.r * 0.3 + d.g * 0.5 + d.b * 0.2; mix(d, Color::new(l * 0.8, l * 0.84, l * 0.9, d.a), self.dim) } else { d } }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) { self.g.rect(self.ox + x, self.oy + y, w, h, c); }
    fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) { self.g.rrect(self.ox + x, self.oy + y, w, h, r, c); }
    fn circ(&self, x: f32, y: f32, r: f32, c: Color) { self.g.circ(self.ox + x, self.oy + y, r, c); }
    fn ell(&self, x: f32, y: f32, a: f32, b: f32, c: Color) { self.g.ell(self.ox + x, self.oy + y, a, b, 0.0, c); }
    fn line(&self, a: f32, b: f32, c: f32, d: f32, t: f32, col: Color) { self.g.line(self.ox + a, self.oy + b, self.ox + c, self.oy + d, t, col); }
    fn tri(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) { let v = |p: (f32, f32)| vec2(self.ox + p.0, self.oy + p.1); self.g.tri(v(a), v(b), v(c), col); }
    /// dải giữa hai đường cong, t chạy 0..1, f trả về (x, trên, dưới)
    fn band(&self, n: usize, col: Color, f: impl Fn(f32) -> (f32, f32, f32)) {
        let mut p = f(0.0);
        for i in 1..=n { let q = f(i as f32 / n as f32); self.tri((p.0, p.1), (q.0, q.1), (q.0, q.2), col); self.tri((p.0, p.1), (q.0, q.2), (p.0, p.2), col); p = q; }
    }
    /// núi gãy khúc: các đỉnh, chân núi, màu sườn sáng và sườn tối
    fn peaks(&self, ps: &[(f32, f32)], bot: f32, lit: Color, sha: Color) {
        for w in ps.windows(2) { let c = if w[1].1 < w[0].1 { lit } else { sha }; self.tri(w[0], w[1], (w[1].0, bot), c); self.tri(w[0], (w[1].0, bot), (w[0].0, bot), c); }
    }
    fn pine(&self, x: f32, y: f32, s: f32) {
        self.ell(x, y, 9.0 * s, 2.5 * s, self.t(Color::new(0.1, 0.25, 0.12, 0.35)));
        self.rect(x - 1.3 * s, y - 8.0 * s, 2.6 * s, 8.0 * s, self.c("#5d4128"));
        for (i, w) in [10.0, 8.0, 5.5].iter().enumerate() { let b = y - 6.0 * s - i as f32 * 8.0 * s; let w = w * s; self.tri((x, b - 14.0 * s), (x - w, b), (x, b), self.c("#4a9a62")); self.tri((x, b - 14.0 * s), (x, b), (x + w, b), self.c("#2f7350")); }
    }
    /// đường lát đá nối các lầu
    fn path(&self, p: &[(f32, f32)], w: f32) {
        for (k, c) in [(w + 3.0, "#b9a67c"), (w, "#ead9b4")] { let c = self.c(c); for q in p.windows(2) { self.line(q[0].0, q[0].1, q[1].0, q[1].1, k, c); self.circ(q[1].0, q[1].1, k / 2.0, c); } self.circ(p[0].0, p[0].1, k / 2.0, c); }
    }
    fn glow(&self, x: f32, y: f32, r: f32, a: f32) { for k in 1..=4 { self.circ(x, y, r * k as f32 / 4.0, Color::new(1.0, 0.82, 0.42, a / 4.0)); } }
    /// một tầng lầu, trả về đỉnh mái
    fn tier(&self, x: f32, y: f32, w: f32, h: f32, c: u8) -> f32 {
        let (hi, lo, ed) = match c { 0 => ("#cf4a38", "#962c20", "#6b1b13"), 1 => ("#3c9a8e", "#23685f", "#154640"), 2 => ("#e0ae45", "#a87a1e", "#73500f"), _ => ("#5f6688", "#3b4160", "#23273f") };
        let bw = w * 0.74; let l = x - bw / 2.0;
        self.rect(l, y - h, bw, h, self.c("#f4e6c6")); self.rect(l + bw * 0.62, y - h, bw * 0.38, h, self.c("#dccba6"));
        let np = if w > 90.0 { 6 } else { 4 };
        let lit = self.n > 0.45 && self.dim == 0.0;
        for i in 0..np { let a = l + bw * i as f32 / np as f32 + 4.0; let ww = bw / np as f32 - 5.0; self.rect(a, y - h * 0.72, ww, h * 0.44, if lit { hex("#ffd778") } else { self.c("#8a5a3a") }); self.line(a + ww / 2.0, y - h * 0.72, a + ww / 2.0, y - h * 0.28, 0.8, self.c("#5e2a1a")); }
        for i in 0..=np { self.rect(l + (bw - 2.6) * i as f32 / np as f32, y - h, 2.6, h, self.c("#a5342a")); }
        self.rect(l - 1.0, y - 2.6, bw + 2.0, 2.6, self.c("#7b4630"));
        // mái cong vút hai đầu
        let (rb, rh, hw) = (y - h, 6.0 + w * 0.13, w / 2.0 + 5.0);
        let bot = |t: f32| { let u = (t * 2.0 - 1.0).abs(); rb + 2.5 - u.powi(4) * 9.0 };
        let top = |t: f32| { let u = (t * 2.0 - 1.0).abs(); if u < 0.62 { rb - rh } else { let k = (u - 0.62) / 0.38; rb - rh + (rh - 7.5) * k.powf(0.75) } };
        self.band(24, self.c(lo), |t| (x - hw + 2.0 * hw * t, top(t), bot(t)));
        self.band(24, self.c(hi), |t| (x - hw + 2.0 * hw * t, top(t), top(t) + (bot(t) - top(t)) * 0.6));
        for i in 1..12 { let t = i as f32 / 12.0; let xx = x - hw + 2.0 * hw * t; let tx = x + (xx - x) * 0.86; self.line(tx, top(t) + 1.0, xx, bot(t) - 1.0, 0.7, self.c(ed)); }
        self.band(24, self.c(ed), |t| (x - hw + 2.0 * hw * t, bot(t) - 1.8, bot(t)));
        self.rect(x - hw * 0.62, rb - rh - 2.2, hw * 1.24, 3.0, self.c(ed));
        for s in [-1.0, 1.0] { self.circ(x + s * hw * 0.62, rb - rh - 2.0, 2.4, self.c("#f0cf70")); self.line(x + s * hw * 0.94, rb - 6.0, x + s * hw * 0.94, rb + 1.0, 0.8, self.c(ed)); self.circ(x + s * hw * 0.94, rb + 3.0, 2.3, if lit { hex("#ff9a4a") } else { self.c("#e2442f") }); if lit { self.glow(x + s * hw * 0.94, rb + 3.0, 10.0, 0.35); } }
        rb - rh - 2.0
    }
    /// thềm đá có bậc
    fn base(&self, x: f32, y: f32, w: f32) {
        self.ell(x, y + 1.0, w * 0.62, 6.0, self.t(Color::new(0.12, 0.25, 0.12, 0.3)));
        self.rect(x - w * 0.5, y - 5.0, w, 6.0, self.c("#b9b1a0")); self.rect(x - w * 0.5, y - 5.0, w, 1.6, self.c("#ddd6c6")); self.rect(x - w * 0.43, y - 9.0, w * 0.86, 4.0, self.c("#cfc7b6"));
        for i in 0..3 { self.rect(x - 9.0 - i as f32, y - 8.0 + i as f32 * 3.0, 18.0 + 2.0 * i as f32, 2.0, self.c("#f0eadb")); }
    }
    fn rock(&self, x: f32, y: f32, w: f32, hi: &str, lo: &str) {
        let k = w / 84.0; let p = |a: f32, b: f32| (x + a * k, y + b * k);
        self.ell(x, y + 1.0, w * 0.55, 5.0, self.t(Color::new(0.12, 0.25, 0.12, 0.3)));
        let (a, b, c, d, e, f) = (p(-44.0, 0.0), p(-34.0, -34.0), p(-12.0, -58.0), p(14.0, -50.0), p(36.0, -28.0), p(44.0, 0.0));
        let m = p(0.0, 0.0);
        self.tri(a, b, m, self.c(hi)); self.tri(b, c, m, self.c(hi)); self.tri(c, d, m, self.t(mix(hex(hi), hex(lo), 0.45))); self.tri(d, e, m, self.c(lo)); self.tri(e, f, m, self.c(lo));
        self.tri(p(-34.0, -34.0), p(-12.0, -58.0), p(-20.0, -26.0), self.t(mix(hex(hi), WHITE, 0.22)));
        self.ell(x, y - 13.0 * k, 15.0 * k, 17.0 * k, self.c("#1d1a18")); self.rect(x - 15.0 * k, y - 13.0 * k, 30.0 * k, 13.0 * k, self.c("#1d1a18"));
    }
    fn lau(&self, l: &Lau, t: f32) {
        let (x, y) = (l.x, l.y);
        match l.s {
            Sh::Hall => {
                self.base(x, y, l.w * 1.04);
                let (mut b, mut w) = (y - 9.0, l.w);
                for i in 0..l.f { b = self.tier(x, b, w, if i == 0 { 20.0 } else { 14.0 }, l.c) + 1.5; w *= 0.7; }
                self.line(x, b, x, b - 12.0, 2.0, self.c("#a87a1e")); self.circ(x, b - 5.0, 3.0, self.c("#f0cf70")); self.circ(x, b - 11.0, 2.0, self.c("#fbe7a0"));
                if l.n == "Phi Thăng Đài" { for i in 0..5 { let q = (t * 0.25 + i as f32 * 0.2).fract(); self.circ(x + (i as f32 * 2.4 + t).sin() * 14.0, b - 12.0 - q * 46.0, 2.6 * (1.0 - q), Color::new(1.0, 0.92, 0.6, 0.8 * (1.0 - q))); } }
                if l.n == "Luyện Đan Phòng" { for i in 0..4 { let q = (t * 0.22 + i as f32 * 0.25).fract(); self.circ(x + 20.0 + (q * 5.0 + i as f32).sin() * 4.0, b - 4.0 - q * 34.0, 3.0 + q * 6.0, Color::new(0.93, 0.9, 0.98, 0.34 * (1.0 - q))); } }
            }
            Sh::Tower => { self.base(x, y, l.w); let (mut b, mut w) = (y - 9.0, l.w); for i in 0..l.f { b = self.tier(x, b, w, if i == 0 { 17.0 } else { 13.0 }, l.c) + 1.5; w *= 0.86; } self.line(x, b, x, b - 16.0, 2.0, self.c("#a87a1e")); for i in 0..3 { self.circ(x, b - 3.0 - i as f32 * 5.0, 3.2 - i as f32 * 0.7, self.c("#f0cf70")); } }
            Sh::Garden => {
                self.tier(x + 24.0, y - 26.0, 40.0, 13.0, 1);
                for r in 0..2 { for i in 0..3 { let (a, b) = (x - 42.0 + i as f32 * 28.0, y - 30.0 + r as f32 * 15.0); if r == 0 && i == 2 { continue; } self.rrect(a, b, 25.0, 12.0, 2.0, self.c("#6d4c2e")); for j in 0..4 { let xx = a + 4.0 + j as f32 * 5.6; let sw = (t * 1.6 + xx).sin() * 0.8; self.circ(xx + sw, b + 3.0, 3.0, self.c("#5fbf5a")); self.circ(xx + sw, b + 1.4, 1.5, self.c(["#ff9ac0", "#ffe07a", "#b8a0ff"][(i + r) % 3])); } } }
                for i in 0..11 { self.rect(x - 46.0 + i as f32 * 9.0, y - 5.0, 2.4, 8.0, self.c("#b08a58")); } self.rect(x - 47.0, y - 2.5, 94.0, 1.8, self.c("#c9a26c"));
            }
            Sh::Cave => { self.rock(x, y, l.w, "#a09c92", "#6d6a66"); self.pine(x - 32.0, y - 26.0, 0.6); self.pine(x + 26.0, y - 34.0, 0.7); self.glow(x, y - 8.0, 16.0, 0.35 + 0.12 * (t * 2.0).sin()); for s in [-1.0, 1.0] { self.circ(x + s * 20.0, y - 20.0, 3.4, hex(if self.dim > 0.0 { "#777777" } else { "#ff9a4a" })); } }
            Sh::Mine => {
                self.rock(x, y, l.w, "#93867a", "#5e554f");
                for (a, b, k) in [(-28.0, -8.0, 1.0), (27.0, -10.0, 1.2), (-20.0, -36.0, 0.7), (18.0, -38.0, 0.8)] { let (a, b) = (x + a, y + b); self.tri((a, b - 13.0 * k), (a - 4.0 * k, b), (a, b), self.c("#b4f0ff")); self.tri((a, b - 13.0 * k), (a, b), (a + 4.0 * k, b), self.c("#4fb8e0")); let s = ((t * 2.0 + a).sin() * 0.5 + 0.5).powi(3); self.circ(a, b - 9.0 * k, 5.0 * s, Color::new(0.8, 0.97, 1.0, 0.45 * s)); }
                self.rect(x - 17.0, y - 26.0, 3.0, 26.0, self.c("#7a5534")); self.rect(x + 14.0, y - 26.0, 3.0, 26.0, self.c("#7a5534")); self.rect(x - 20.0, y - 28.0, 40.0, 4.0, self.c("#94683f"));
            }
            Sh::Gate => {
                self.ell(x, y + 1.0, 46.0, 5.0, self.t(Color::new(0.12, 0.25, 0.12, 0.3)));
                for a in [-36.0, -14.0, 11.0, 33.0] { self.rect(x + a, y - 44.0, 4.4, 44.0, self.c("#b23a2c")); self.rect(x + a - 1.5, y - 5.0, 7.4, 5.0, self.c("#cfc7b6")); }
                self.rect(x - 39.0, y - 40.0, 78.0, 5.0, self.c("#8f2b20")); self.rect(x - 39.0, y - 31.0, 78.0, 2.5, self.c("#e0ae45"));
                self.tier(x, y - 41.0, 60.0, 4.0, 3);
                let f = (t * 2.0).sin() * 3.0; for s in [-1.0, 1.0] { let a = x + s * 50.0; self.line(a, y, a, y - 46.0, 2.0, self.c("#6b4a2b")); self.tri((a, y - 46.0), (a + 15.0, y - 40.0 + f * 0.5), (a, y - 30.0), self.c("#e2442f")); }
            }
            Sh::Pier => {
                self.rect(x - 46.0, y - 6.0, 84.0, 6.0, self.c("#b08a58")); for i in 0..9 { self.rect(x - 46.0 + i as f32 * 9.4, y - 6.0, 1.2, 6.0, self.c("#7a5534")); } for i in 0..4 { self.rect(x - 42.0 + i as f32 * 24.0, y, 3.4, 13.0, self.c("#7a5534")); }
                self.tier(x - 12.0, y - 6.0, 46.0, 18.0, 0);
                let b = (t * 1.8).sin() * 1.5; let mut p = (x + 24.0, y - 8.0); for i in 1..=8 { let k = i as f32 / 8.0; let q = (x + 24.0 + 26.0 * k, y - 8.0 - 26.0 * (k * 2.4).sin().max(0.0) * (1.0 - k * 0.3)); self.line(p.0, p.1, q.0, q.1, 1.4, self.c("#4a3a28")); p = q; } self.line(p.0, p.1, p.0, y + 14.0 + b, 0.7, self.c("#f0f0f0")); self.circ(p.0, y + 14.0 + b, 2.6, self.c("#e2442f"));
            }
            Sh::Lake => {}
        }
    }
    fn plaque(&self, x: f32, y: f32, t: &str, lock: bool) {
        let w = self.g.tw(t, 12.0) + 16.0;
        self.rrect(x - w / 2.0 - 1.2, y - 1.2, w + 2.4, 21.4, 5.0, if lock { hex("#6d7078") } else { hex("#e0b04e") });
        self.rrect(x - w / 2.0, y, w, 19.0, 4.0, if lock { hex("#2b2e36") } else { hex("#551c15") });
        self.g.text_c(t, self.ox + x, self.oy + y + 14.0, 12.0, if lock { hex("#b9bcc4") } else { hex("#ffe3a0") });
    }
}

/// vẽ trọn bản đồ; st: trạng thái từng lầu (khóa, có việc, đang chạm)
fn draw(g: &Gfx, t: f32, o: eg::Pos2, st: &[(bool, bool, bool)], lv: u32) {
    let (s0, s1, n) = sky(hour());
    let b = Br { g, ox: o.x, oy: o.y, n, dim: 0.0 };
    for i in 0..30 { b.rect(0.0, i as f32 * 12.0, MW, 12.5, mix(s0, s1, i as f32 / 29.0)); }
    if n > 0.3 { for i in 0..46 { let (a, c) = ((i as f32 * 97.3) % MW, (i as f32 * 53.7) % 190.0); b.circ(a, c, 0.7 + (i % 3) as f32 * 0.4, Color::new(1.0, 1.0, 0.92, (n - 0.3) * (0.7 + 0.5 * (t * 1.5 + i as f32).sin()))); } b.circ(304.0, 52.0, 30.0, Color::new(1.0, 0.97, 0.8, 0.1 * n)); b.circ(304.0, 52.0, 19.0, Color::new(1.0, 0.97, 0.84, n)); }
    else { b.circ(304.0, 52.0, 34.0, Color::new(1.0, 0.95, 0.7, 0.22)); b.circ(304.0, 52.0, 20.0, hex("#fff3c4")); }
    let cloud = |x: f32, y: f32, k: f32, a: f32| { let c = alpha(b.t(hex("#ffffff")), a); for (dx, dy, r, h) in [(-24.0, 2.0, 22.0, 7.0), (0.0, -4.0, 22.0, 12.0), (22.0, 1.0, 24.0, 8.0)] { b.ell(x + dx * k, y + dy * k, r * k, h * k, c); } };
    let wrap = |x: f32| (x + 60.0).rem_euclid(MW + 120.0) - 60.0;
    cloud(wrap(50.0 + t * 3.0), 50.0, 1.0, 0.9); cloud(wrap(240.0 + t * 2.0), 92.0, 0.8, 0.75); cloud(wrap(150.0 + t * 4.0), 24.0, 0.6, 0.7);
    // núi xa, núi chính, sườn
    b.peaks(&[(0.0, 190.0), (44.0, 118.0), (92.0, 176.0), (130.0, 128.0), (190.0, 180.0), (246.0, 112.0), (286.0, 170.0), (326.0, 104.0), (MW, 160.0)], 420.0, b.t(mix(hex("#a9cbdc"), s1, 0.35)), b.t(mix(hex("#86aec6"), s1, 0.3)));
    b.peaks(&[(0.0, 300.0), (60.0, 226.0), (100.0, 246.0), (142.0, 186.0), (228.0, 184.0), (264.0, 236.0), (310.0, 214.0), (MW, 268.0)], 480.0, b.c("#7fb89a"), b.c("#5c987f"));
    b.rect(142.0, 184.0, 86.0, 7.0, b.c("#a8d49a"));
    // thác nước bên sườn núi
    for (x, y0, y1) in [(128.0, 212.0, 330.0), (240.0, 206.0, 322.0)] { b.rect(x - 5.0, y0, 10.0, y1 - y0, b.t(Color::new(0.86, 0.96, 1.0, 0.85))); for i in 0..7 { let q = ((t * 0.7 + i as f32 / 7.0).fract()) * (y1 - y0 - 12.0); b.rect(x - 4.0 + (i * 3 % 8) as f32, y0 + q, 1.4, 12.0, WHITE); } for i in 0..4 { b.circ(x - 9.0 + i as f32 * 6.0, y1 + (t * 3.0 + i as f32).sin() * 1.5, 5.0, Color::new(1.0, 1.0, 1.0, 0.45)); } }
    let terr = |y: f32, a: f32, ph: f32, c: &str, e: &str| { let f = move |u: f32| y + (u * 6.0 + ph).sin() * a; b.band(26, b.c(e), |u| (u * MW, f(u) - 3.0, f(u) + 6.0)); b.band(26, b.c(c), |u| (u * MW, f(u), MH)); };
    terr(322.0, 9.0, 0.4, "#8fcf86", "#c4ecaa"); terr(452.0, 7.0, 2.0, "#84c67c", "#bbe6a2"); terr(572.0, 7.0, 4.0, "#93d085", "#c8eeb0"); terr(690.0, 6.0, 1.0, "#a3d88c", "#d3f2b6");
    // đường núi
    let bend = |x0: f32, y0: f32, x1: f32, y1: f32, k: f32| -> Vec<(f32, f32)> { (0..=10).map(|i| { let u = i as f32 / 10.0; (x0 + (x1 - x0) * u + (u * std::f32::consts::PI).sin() * k, y0 + (y1 - y0) * u) }).collect() };
    b.path(&bend(183.0, 214.0, 183.0, 330.0, 16.0), 7.0); b.path(&bend(183.0, 448.0, 183.0, 490.0, -4.0), 9.0); b.path(&bend(183.0, 572.0, 183.0, 612.0, 4.0), 9.0); b.path(&bend(183.0, 688.0, 183.0, 712.0, -3.0), 9.0); b.path(&bend(183.0, 800.0, 183.0, 832.0, 3.0), 9.0);
    let side = |y: f32| -> Vec<(f32, f32)> { (0..=12).map(|i| { let u = i as f32 / 12.0; (58.0 + 252.0 * u, y + (u * 6.3).sin() * 4.0) }).collect() };
    b.path(&side(333.0), 6.0); b.path(&side(464.0), 7.0); b.path(&side(588.0), 7.0); b.path(&side(702.0), 7.0);
    // hồ dưới chân núi
    let sh = |u: f32| 838.0 - (u * 2.0 - 1.0).powi(2) * 28.0 + (u * 14.0).sin() * 2.0;
    b.band(30, b.c("#efe0b4"), |u| (u * MW, sh(u) - 6.0, sh(u) + 6.0)); b.band(30, b.c("#5cc0cf"), |u| (u * MW, sh(u), MH)); b.band(30, b.c("#3a9fbd"), |u| (u * MW, sh(u) + 22.0, MH)); b.band(30, b.c("#2b83a8"), |u| (u * MW, sh(u) + 58.0, MH));
    for i in 0..12 { let x = wrap(i as f32 * 41.0 + (t * 0.6 + i as f32).sin() * 8.0); let y = 850.0 + (i as f32 * 37.0) % 84.0; b.line(x, y, x + 16.0, y, 1.2, Color::new(0.9, 1.0, 1.0, 0.28)); }
    for (i, c) in ["#ff8a3d", "#fff0e0", "#ffcf4a", "#ff5a4a", "#8fd0ff"].iter().enumerate() { let d = if i % 2 == 0 { 1.0 } else { -1.0 }; let x = wrap(i as f32 * 90.0 + d * t * (9.0 + i as f32 * 2.0)); let y = 862.0 + (i as f32 * 29.0) % 66.0 + (t * 1.4 + i as f32 * 2.0).sin() * 3.0; let w = (t * 7.0 + i as f32).sin() * 2.5; let c = b.c(c); b.ell(x, y, 9.0, 4.0, c); b.tri((x - d * 7.0, y), (x - d * 15.0, y - 5.0 + w), (x - d * 15.0, y + 5.0 + w), c); b.circ(x + d * 5.0, y - 1.0, 1.0, b.c("#222222")); }
    for (x, y) in [(26.0, 900.0), (56.0, 914.0), (324.0, 898.0), (346.0, 922.0), (290.0, 926.0)] { b.ell(x, y, 13.0, 5.0, b.c("#4fae6a")); b.circ(x + 3.0, y - 3.0, 4.0, b.c("#ff9ac0")); b.circ(x + 3.0, y - 4.0, 2.0, b.c("#ffe0ec")); }
    for (x, y, k) in [(18.0, 344.0, 1.0), (134.0, 350.0, 0.8), (232.0, 348.0, 0.8), (352.0, 350.0, 1.0), (116.0, 474.0, 0.8), (252.0, 478.0, 0.9), (356.0, 470.0, 0.8), (12.0, 470.0, 0.8), (124.0, 552.0, 0.9), (246.0, 556.0, 0.9), (12.0, 596.0, 0.9), (356.0, 602.0, 1.0), (124.0, 668.0, 0.8), (244.0, 674.0, 0.8), (356.0, 706.0, 1.0), (14.0, 718.0, 1.0), (112.0, 744.0, 0.9), (252.0, 742.0, 0.9)] { b.pine(x, y, k); }
    // đèn đá dọc đường, thêm dần theo tông cấp
    for i in 0..((lv / 4) as usize).min(8) { let (x, y) = [(160.0, 470.0), (206.0, 470.0), (160.0, 594.0), (206.0, 594.0), (160.0, 706.0), (206.0, 706.0), (162.0, 820.0), (204.0, 820.0)][i]; b.rect(x - 1.5, y - 10.0, 3.0, 10.0, b.c("#a8a294")); b.rrect(x - 4.0, y - 17.0, 8.0, 7.0, 1.5, hex("#ffcf70")); b.tri((x - 6.5, y - 16.0), (x + 6.5, y - 16.0), (x, y - 22.0), b.c("#7d776a")); if n > 0.2 { b.glow(x, y - 13.0, 20.0, 0.4 * n); } }
    // mây vắt ngang núi
    cloud(wrap(320.0 - t * 5.0), 330.0, 0.9, 0.5); cloud(wrap(90.0 + t * 4.0), 216.0, 0.9, 0.55);
    // hạc bay
    for i in 0..3 { let x = wrap(t * 16.0 + i as f32 * 26.0); let y = 142.0 - i as f32 * 9.0 + (t * 0.8).sin() * 5.0; let w = (t * 5.0 + i as f32).sin() * 5.0; let c = b.t(WHITE); b.line(x - 9.0, y - w, x, y, 1.8, c); b.line(x, y, x + 9.0, y - w, 1.8, c); b.line(x - 2.0, y, x + 6.0, y + 0.8, 1.6, c); }
    for (l, s) in LAU.iter().zip(st) {
        let q = Br { g, ox: b.ox, oy: b.oy + if s.2 { 1.5 } else { 0.0 }, n, dim: if s.0 { 0.75 } else { 0.0 } };
        if s.1 && !s.0 { let a = 0.16 + 0.08 * (t * 3.0).sin(); b.ell(l.x, l.y - 20.0, l.w * 0.72, 42.0, Color::new(1.0, 0.88, 0.45, a)); }
        q.lau(l, t); q.plaque(l.x, l.y + 5.0, l.n, s.0);
        if s.0 { let (x, y) = (l.x, l.y - 26.0); q.circ(x, y, 14.0, Color::new(0.08, 0.1, 0.15, 0.82)); g.ring(q.ox + x, q.oy + y - 3.0, 4.2, 2.0, hex("#e9e4d8")); q.rrect(x - 6.0, y - 2.0, 12.0, 9.0, 2.0, hex("#e9e4d8")); q.circ(x, y + 2.4, 1.6, hex("#2b2e36")); }
        else if s.1 { let (x, y) = (l.x + l.w * 0.5 + 2.0, l.y - 34.0 + (t * 3.0).sin() * 1.5); q.circ(x, y, 9.0, WHITE); q.circ(x, y, 7.4, hex("#e5322d")); q.rect(x - 1.1, y - 4.4, 2.2, 5.4, WHITE); q.circ(x, y + 3.2, 1.3, WHITE); }
    }
    if n > 0.4 { for i in 0..18 { let k = i as f32; let x = (k * 61.0 + (t * 0.4 + k).sin() * 16.0).rem_euclid(MW); let y = 340.0 + (k * 83.0) % 480.0 + (t * 0.6 + k * 2.0).cos() * 9.0; let a = (0.5 + 0.5 * (t * 2.0 + k).sin()) * n; b.circ(x, y, 4.0, Color::new(0.85, 1.0, 0.6, 0.18 * a)); b.circ(x, y, 1.4, Color::new(0.95, 1.0, 0.75, a)); } }
}

impl App {
    /// các ô của một lầu
    pub fn lau_items(&self, i: usize) -> Vec<(&'static str, Panel)> {
        let all: Vec<_> = act_all().into_iter().flat_map(|(_, v)| v).collect();
        LAU[i].it.iter().filter_map(|n| match *n { "Rèn pháp bảo" => Some((*n, Panel::Shop(3))), "Kho pháp bảo" => Some((*n, Panel::Bag)), _ => all.iter().find(|(m, _)| m == n).cloned() }).collect()
    }
    /// mở bảng từ bảng hiện tại, nút Đóng sẽ quay về đây
    pub fn go(&mut self, p: Panel) { let c = self.panel.clone(); if c != Panel::None { self.back.push(c); } self.open(p); }
    pub fn e_map(&mut self, ui: &mut eg::Ui) {
        let mc = if self.st.adm > 0 { 999 } else { self.st.max_cg() };
        let (r, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), MH), eg::Sense::hover());
        let o = eg::pos2(r.center().x - MW / 2.0, r.min.y);
        let mut st = vec![]; let mut hit = None;
        for (i, l) in LAU.iter().enumerate() {
            let need = l.it.iter().map(|n| unl_of(n).unwrap_or(0)).min().unwrap_or(0); let lock = mc < need;
            let bd = l.it.iter().any(|n| unl_of(n).map_or(true, |c| mc >= c) && !self.act_badge(n).is_empty());
            let h = if l.s == Sh::Lake { 30.0 } else if l.f > 1 { 84.0 } else { 58.0 };
            let q = eg::Rect::from_min_max(eg::pos2(o.x + l.x - l.w / 2.0 - 4.0, o.y + l.y - h), eg::pos2(o.x + l.x + l.w / 2.0 + 4.0, o.y + l.y + 26.0));
            let resp = ui.interact(q, eg::Id::new(("lau", i)), eg::Sense::click()); if ui.clip_rect().contains(q.center()) { reg(&resp, l.n, true); }
            st.push((lock, bd, resp.is_pointer_button_down_on()));
            if resp.clicked() { hit = Some((i, need, lock)); }
        }
        let clip = ui.clip_rect().intersect(r); let lv = self.st.lv;
        self.ov.push((clip, Box::new(move |g: &Gfx, t: f32| draw(g, t, o, &st, lv))));
        if let Some((i, need, lock)) = hit {
            sfx("tap");
            if lock { self.say(format!("{} mở khi có cá đạt {}.", LAU[i].n, cg_name(need))); }
            else if LAU[i].s == Sh::Lake { self.back.clear(); self.panel = Panel::None; }
            else { let it = self.lau_items(i); if it.len() == 1 { self.go(it[0].1.clone()); } else { self.go(Panel::Lau(i)); } }
        }
    }
    pub fn e_lau(&mut self, ui: &mut eg::Ui, i: usize) { let it = self.lau_items(i); self.tiles(ui, &it); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn du_tinh_nang() {
        // mọi ô của danh sách (trừ nhóm Khác) phải có trong đúng một lầu, và mọi tên trong lầu phải mở được
        let all: Vec<&str> = act_all().into_iter().filter(|(g, _)| *g != "Khác").flat_map(|(_, v)| v).map(|x| x.0).collect();
        for n in &all { assert_eq!(LAU.iter().filter(|l| l.it.contains(n)).count(), 1, "{}", n); }
        for l in LAU.iter() { for n in l.it { assert!(all.contains(n) || ["Rèn pháp bảo", "Kho pháp bảo"].contains(n), "{}", n); } }
    }
    #[test]
    fn troi() { for i in 0..240 { let (_, _, n) = sky(i as f32 / 10.0); assert!((0.0..=1.0).contains(&n)); } assert_eq!(sky(12.0).2, 0.0); assert_eq!(sky(23.0).2, 1.0); }
}
