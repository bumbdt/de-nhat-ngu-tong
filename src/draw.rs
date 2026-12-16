// Vẽ: tỉ lệ màn hình, chữ, cá, cảnh bể
use crate::data::*;
use macroquad::prelude::*;

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}
pub fn alpha(c: Color, a: f32) -> Color { Color::new(c.r, c.g, c.b, c.a * a) }

pub struct Gfx {
    pub s: f32,
    pub lw: f32,
    pub lh: f32,
    pub font: Font,
    pub title: Font,
}

impl Gfx {
    pub fn update(&mut self) {
        let (w, h) = (screen_width(), screen_height());
        self.s = (w / 420.0).max(0.5);
        self.lw = w / self.s;
        self.lh = h / self.s;
    }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) { draw_rectangle(x * self.s, y * self.s, w * self.s, h * self.s, c); }
    pub fn rrect(&self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        // một đa giác lồi duy nhất để màu trong suốt không bị chồng
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        let s = self.s;
        let mut vs = vec![Vertex::new((x + w / 2.0) * s, (y + h / 2.0) * s, 0.0, 0.0, 0.0, c)];
        let corners = [(x + w - r, y + h - r, 0.0f32), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0), (x + w - r, y + r, 270.0)];
        for (cx, cy, a0) in corners {
            for i in 0..=6 {
                let a = (a0 + i as f32 * 15.0).to_radians();
                vs.push(Vertex::new((cx + a.cos() * r) * s, (cy + a.sin() * r) * s, 0.0, 0.0, 0.0, c));
            }
        }
        let n = vs.len() as u16;
        let mut ids = vec![];
        for i in 1..n { ids.extend_from_slice(&[0, i, if i + 1 < n { i + 1 } else { 1 }]); }
        draw_mesh(&Mesh { vertices: vs, indices: ids, texture: None });
    }
    pub fn rline(&self, x: f32, y: f32, w: f32, h: f32, t: f32, c: Color) {
        draw_rectangle_lines(x * self.s, y * self.s, w * self.s, h * self.s, t * self.s, c);
    }
    pub fn circ(&self, x: f32, y: f32, r: f32, c: Color) { draw_circle(x * self.s, y * self.s, r * self.s, c); }
    pub fn ring(&self, x: f32, y: f32, r: f32, t: f32, c: Color) { draw_circle_lines(x * self.s, y * self.s, r * self.s, t * self.s, c); }
    pub fn line(&self, x1: f32, y1: f32, x2: f32, y2: f32, t: f32, c: Color) { draw_line(x1 * self.s, y1 * self.s, x2 * self.s, y2 * self.s, t * self.s, c); }
    pub fn tri(&self, a: Vec2, b: Vec2, c: Vec2, col: Color) { draw_triangle(a * self.s, b * self.s, c * self.s, col); }
    pub fn ell(&self, x: f32, y: f32, rx: f32, ry: f32, rot: f32, c: Color) { draw_ellipse(x * self.s, y * self.s, rx * self.s, ry * self.s, rot, c); }

    fn fs(&self, size: f32) -> u16 { (size * self.s).round().clamp(6.0, 200.0) as u16 }
    pub fn text(&self, t: &str, x: f32, y: f32, size: f32, c: Color) {
        draw_text_ex(t, x * self.s, y * self.s, TextParams { font: Some(&self.font), font_size: self.fs(size), color: c, ..Default::default() });
    }
    pub fn title_text(&self, t: &str, x: f32, y: f32, size: f32, c: Color) {
        draw_text_ex(t, x * self.s, y * self.s, TextParams { font: Some(&self.title), font_size: self.fs(size), color: c, ..Default::default() });
    }
    pub fn tw(&self, t: &str, size: f32) -> f32 { measure_text(t, Some(&self.font), self.fs(size), 1.0).width / self.s }
    pub fn ttw(&self, t: &str, size: f32) -> f32 { measure_text(t, Some(&self.title), self.fs(size), 1.0).width / self.s }
    pub fn text_c(&self, t: &str, cx: f32, y: f32, size: f32, c: Color) { self.text(t, cx - self.tw(t, size) / 2.0, y, size, c); }
    /// Ngắt dòng theo bề rộng; trả về các dòng
    pub fn wrap(&self, t: &str, size: f32, w: f32) -> Vec<String> {
        let mut lines = vec![];
        let mut cur = String::new();
        for word in t.split(' ') {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
            if self.tw(&cand, size) > w && !cur.is_empty() { lines.push(cur); cur = word.to_string(); } else { cur = cand; }
        }
        if !cur.is_empty() { lines.push(cur); }
        lines
    }
    /// Vẽ đoạn văn, trả về chiều cao đã dùng
    pub fn para(&self, t: &str, x: f32, y: f32, size: f32, w: f32, c: Color) -> f32 {
        let l = self.wrap(t, size, w);
        for (i, s) in l.iter().enumerate() { self.text(s, x, y + size + i as f32 * size * 1.35, size, c); }
        l.len() as f32 * size * 1.35
    }

    /// Viên linh thạch (hạ phẩm)
    pub fn gem(&self, x: f32, y: f32, r: f32, a: f32) {
        let c1 = Color::new(0.62, 0.93, 0.80, a);
        let c2 = Color::new(0.30, 0.70, 0.58, a);
        let c3 = Color::new(0.92, 1.0, 0.96, a);
        self.tri(vec2(x, y - r), vec2(x + r * 0.75, y - r * 0.2), vec2(x, y + r), c1);
        self.tri(vec2(x, y - r), vec2(x - r * 0.75, y - r * 0.2), vec2(x, y + r), c2);
        self.tri(vec2(x - r * 0.75, y - r * 0.2), vec2(x - r * 0.25, y - r * 0.2), vec2(x, y + r), alpha(c1, 0.6));
        self.tri(vec2(x, y - r), vec2(x - r * 0.35, y - r * 0.2), vec2(x + r * 0.2, y - r * 0.2), c3);
    }

    // ---------------- cá ----------------
    /// Vẽ một con cá. (x,y) logic, size: nửa thân, face: 1 phải / -1 trái, t: thời gian, tilt: góc nghiêng
    pub fn fish(&self, k: usize, x: f32, y: f32, size: f32, face: f32, t: f32, tilt: f32, dim: f32) {
        let sp = &SP[k];
        let (ca, cb, cf, ck) = (alpha(hex(sp.a), dim), alpha(hex(sp.b), dim), alpha(hex(sp.f), dim), alpha(hex(sp.k), dim));
        let len = size * 2.3 * sp.len;
        let (cs, sn) = (tilt.cos(), tilt.sin());
        let s = self.s;
        // đổi toạ độ thân cá (lx dọc thân từ -len/2 đuôi tới +len/2 mũi) sang màn hình
        let tp = |lx: f32, ly: f32| -> Vec2 {
            let lx = lx * face;
            vec2((x + lx * cs - ly * sn) * s, (y + lx * sn + ly * cs) * s)
        };
        let wave = |u: f32| (t * 7.0 - u * 3.5).sin() * size * 0.07 * (1.0 - u).powf(1.5);
        let prof = |u: f32| -> (f32, f32) {
            let pf = sp.pf;
            for i in 1..pf.len() {
                if u <= pf[i][0] {
                    let a = pf[i - 1]; let b = pf[i];
                    let q = ((u - a[0]) / (b[0] - a[0]).max(1e-4)).clamp(0.0, 1.0);
                    let q = q * q * (3.0 - 2.0 * q);
                    return (a[1] + (b[1] - a[1]) * q, a[2] + (b[2] - a[2]) * q);
                }
            }
            (pf[pf.len() - 1][1], pf[pf.len() - 1][2])
        };
        let ux = |u: f32| (u - 0.5) * len;
        let hgt = size * 0.95;

        // đuôi
        let (top0, bot0) = prof(0.0);
        let wag = (t * 7.0).sin() * 0.35;
        let tl = sp.tl * size * 0.95;
        let base = vec2(ux(0.0) + size * 0.05, wave(0.0));
        let mut pts = vec![];
        let n = 14;
        let spread = match sp.tail { Tail::Fork | Tail::Moon => 1.05, Tail::Half | Tail::Veil => 1.3, _ => 0.95 };
        for i in 0..=n {
            let kq = i as f32 / n as f32 * 2.0 - 1.0;
            let r = tl * match sp.tail {
                Tail::Fan => 1.0 + 0.06 * (kq * 13.0).cos(),
                Tail::Half => 1.0 + 0.07 * (kq * 22.0).cos(),
                Tail::Veil => 0.78 + 0.4 * (kq * 4.2 + 0.4).sin().abs(),
                Tail::Fork => 0.5 + 0.55 * kq.abs().powf(1.3),
                Tail::Moon => 0.28 + 0.8 * kq * kq,
                Tail::Round => 0.95 - 0.14 * kq * kq,
                Tail::Flame => 0.5 + 0.55 * (kq * 5.0 + t * 0.4).sin().abs(),
            };
            let a = std::f32::consts::PI + kq * spread * 0.62 + wag;
            pts.push(vec2(base.x + a.cos() * r, base.y + a.sin() * r * 1.1));
        }
        let root_t = vec2(base.x + size * 0.12, base.y - top0 * hgt * 0.9);
        let root_b = vec2(base.x + size * 0.12, base.y + bot0 * hgt * 0.9);
        let mut vs = vec![]; let mut ids: Vec<u16> = vec![];
        let p0 = tp(base.x + size * 0.15, base.y);
        vs.push(Vertex::new(p0.x, p0.y, 0.0, 0.0, 0.0, alpha(cf, 0.95)));
        let ta = tp(root_t.x, root_t.y); vs.push(Vertex::new(ta.x, ta.y, 0.0, 0.0, 0.0, alpha(cf, 0.95)));
        for p in &pts { let q = tp(p.x, p.y); vs.push(Vertex::new(q.x, q.y, 0.0, 0.0, 0.0, alpha(mix(cf, ck, 0.25), 0.7))); }
        let tb = tp(root_b.x, root_b.y); vs.push(Vertex::new(tb.x, tb.y, 0.0, 0.0, 0.0, alpha(cf, 0.95)));
        for i in 1..vs.len() as u16 - 1 { ids.extend_from_slice(&[0, i, i + 1]); }
        draw_mesh(&Mesh { vertices: vs, indices: ids, texture: None });
        // tia vây đuôi
        for p in pts.iter().step_by(3) {
            let a = tp(base.x + size * 0.1, base.y); let b = tp(p.x * 0.92 + base.x * 0.08, p.y * 0.92 + base.y * 0.08);
            draw_line(a.x, a.y, b.x, b.y, 0.8 * s, alpha(mix(cf, BLACK, 0.25), 0.35 * dim));
        }

        // vây lưng và vây bụng
        let fin = |spec: [f32; 3], top: bool| {
            let (u0, u1, h) = (spec[0], spec[1], spec[2]);
            let m = 10;
            let mut vs = vec![]; let mut ids: Vec<u16> = vec![];
            for i in 0..=m {
                let q = i as f32 / m as f32;
                let u = u0 + (u1 - u0) * q;
                let (pt, pb) = prof(u);
                let edge = if top { -pt * hgt } else { pb * hgt };
                let fh = (std::f32::consts::PI * (0.08 + 0.86 * q)).sin().powf(0.7) * h * size * (1.0 + 0.1 * (t * 5.0 + q * 6.0).sin());
                let back = q * q * size * 0.25;
                let y0 = edge * 0.85 + wave(u);
                let y1 = edge + if top { -fh } else { fh } + wave(u);
                let a = tp(ux(u), y0); let b = tp(ux(u) - back, y1);
                vs.push(Vertex::new(a.x, a.y, 0.0, 0.0, 0.0, alpha(cf, 0.92)));
                vs.push(Vertex::new(b.x, b.y, 0.0, 0.0, 0.0, alpha(mix(cf, ck, 0.3), 0.6)));
            }
            for i in 0..m as u16 { let j = i * 2; ids.extend_from_slice(&[j, j + 1, j + 2, j + 1, j + 3, j + 2]); }
            draw_mesh(&Mesh { vertices: vs, indices: ids, texture: None });
        };
        fin(sp.dor, true);
        fin(sp.an, false);

        // thân: lưng màu a, bụng màu b
        let m = 24;
        let mut vs = vec![]; let mut ids: Vec<u16> = vec![];
        for i in 0..=m {
            let u = i as f32 / m as f32;
            let (pt, pb) = prof(u);
            let w = wave(u);
            let lx = ux(u);
            let a = tp(lx, w - pt * hgt); let mid = tp(lx, w + (pb - pt) * hgt * 0.15); let b = tp(lx, w + pb * hgt);
            vs.push(Vertex::new(a.x, a.y, 0.0, 0.0, 0.0, mix(ca, BLACK, 0.15)));
            vs.push(Vertex::new(mid.x, mid.y, 0.0, 0.0, 0.0, mix(ca, cb, 0.55)));
            vs.push(Vertex::new(b.x, b.y, 0.0, 0.0, 0.0, cb));
        }
        for i in 0..m as u16 { let j = i * 3; ids.extend_from_slice(&[j, j + 3, j + 1, j + 1, j + 3, j + 4, j + 1, j + 4, j + 2, j + 2, j + 4, j + 5]); }
        draw_mesh(&Mesh { vertices: vs, indices: ids, texture: None });

        // hoa văn
        let body_y = |u: f32, f: f32| { let (pt, pb) = prof(u); wave(u) + (-pt + (pt + pb) * f) * hgt };
        match sp.p {
            Pat::Dot => for i in 0..9 {
                let u = 0.2 + 0.6 * ((i as f32 * 0.618).fract());
                let f = 0.15 + 0.5 * ((i as f32 * 0.37 + 0.2).fract());
                let p = tp(ux(u), body_y(u, f)); draw_circle(p.x, p.y, size * 0.055 * s, alpha(ck, 0.85));
            },
            Pat::Band => for &u in &[0.32f32, 0.58, 0.83] {
                let w = 0.05;
                let a = tp(ux(u - w), body_y(u - w, 0.06)); let b = tp(ux(u + w), body_y(u + w, 0.06));
                let c = tp(ux(u + w), body_y(u + w, 0.94)); let d = tp(ux(u - w), body_y(u - w, 0.94));
                draw_triangle(a, b, c, alpha(ck, 0.9)); draw_triangle(a, c, d, alpha(ck, 0.9));
            },
            Pat::Patch => for &(u, f, r) in &[(0.4f32, 0.25f32, 0.2f32), (0.65, 0.3, 0.16), (0.82, 0.22, 0.1)] {
                let p = tp(ux(u), body_y(u, f)); draw_ellipse(p.x, p.y, size * r * 1.3 * s, size * r * s, tilt.to_degrees(), alpha(ck, 0.9));
            },
            Pat::Stripe => {
                let mut prev: Option<Vec2> = None;
                for i in 0..=12 { let u = 0.2 + 0.65 * i as f32 / 12.0; let p = tp(ux(u), body_y(u, 0.38)); if let Some(q) = prev { draw_line(q.x, q.y, p.x, p.y, size * 0.13 * s, alpha(ck, 0.9)); } prev = Some(p); }
            }
            Pat::Scale => for i in 0..18 {
                let u = 0.25 + 0.55 * (i % 6) as f32 / 5.0; let f = 0.2 + 0.25 * (i / 6) as f32;
                let p = tp(ux(u), body_y(u, f)); draw_circle_lines(p.x, p.y, size * 0.09 * s, 0.8 * s, alpha(ck, 0.35));
            },
            Pat::None => {}
        }
        // ánh sáng trên lưng
        let mut prev: Option<Vec2> = None;
        for i in 0..=10 { let u = 0.3 + 0.55 * i as f32 / 10.0; let p = tp(ux(u), body_y(u, 0.16)); if let Some(q) = prev { draw_line(q.x, q.y, p.x, p.y, size * 0.06 * s, Color::new(1.0, 1.0, 1.0, 0.22 * dim)); } prev = Some(p); }
        // vây ngực
        let (pt, pb) = prof(0.68);
        let fp = tp(ux(0.68), wave(0.68) + (pb - pt) * hgt * 0.3);
        let flap = (t * 9.0).sin() * 0.4;
        let tip = tp(ux(0.68) - size * 0.45, wave(0.68) + (pb - pt) * hgt * 0.3 + size * (0.25 + flap * 0.3));
        let tip2 = tp(ux(0.68) - size * 0.2, wave(0.68) + (pb - pt) * hgt * 0.3 + size * 0.05);
        draw_triangle(fp, tip, tip2, alpha(cf, 0.75));
        // mắt
        let (pt, _) = prof(0.86);
        let e = tp(ux(0.86), wave(0.86) - pt * hgt * 0.25);
        let er = size * 0.11 * s;
        draw_circle(e.x, e.y, er, alpha(WHITE, dim));
        draw_circle(e.x + face * er * 0.2, e.y, er * 0.62, alpha(Color::new(0.06, 0.06, 0.1, 1.0), dim));
        draw_circle(e.x + face * er * 0.35 - er * 0.1, e.y - er * 0.3, er * 0.22, alpha(WHITE, dim));
    }

    // ---------------- cảnh ----------------
    pub fn scene(&self, x: f32, y: f32, w: f32, h: f32, t: f32) {
        let s = self.s;
        let top = hex("#123f47"); let bot = hex("#06222a");
        let v = |px: f32, py: f32, c: Color| Vertex::new(px * s, py * s, 0.0, 0.0, 0.0, c);
        draw_mesh(&Mesh { vertices: vec![v(x, y, top), v(x + w, y, top), v(x + w, y + h, bot), v(x, y + h, bot)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        // núi thủy mặc xa
        for (layer, (col, amp, base)) in [(hex("#1d5a5f"), 0.16f32, 0.55f32), (hex("#174a50"), 0.12, 0.66), (hex("#0f3a40"), 0.09, 0.76)].iter().enumerate() {
            let mut vs = vec![]; let mut ids: Vec<u16> = vec![];
            let n = 30;
            for i in 0..=n {
                let q = i as f32 / n as f32;
                let px = x + q * w;
                let hh = ((q * 7.0 + layer as f32 * 2.1).sin() * 0.5 + (q * 17.0 + layer as f32).sin() * 0.25 + (q * 3.0).cos() * 0.4).abs();
                let py = y + h * (base - amp * hh);
                vs.push(v(px, py, alpha(*col, 0.85)));
                vs.push(v(px, y + h * 0.9, alpha(*col, 0.0)));
            }
            for i in 0..n as u16 { let j = i * 2; ids.extend_from_slice(&[j, j + 1, j + 2, j + 1, j + 3, j + 2]); }
            draw_mesh(&Mesh { vertices: vs, indices: ids, texture: None });
        }
        // tia sáng
        for i in 0..4 {
            let px = x + w * (0.15 + 0.25 * i as f32) + (t * 0.3 + i as f32).sin() * 12.0;
            let a = 0.05 + 0.03 * (t * 0.7 + i as f32 * 1.3).sin();
            let c0 = Color::new(0.8, 1.0, 0.95, a); let c1 = Color::new(0.8, 1.0, 0.95, 0.0);
            draw_mesh(&Mesh { vertices: vec![v(px - 14.0, y, c0), v(px + 14.0, y, c0), v(px + 70.0, y + h * 0.85, c1), v(px - 30.0, y + h * 0.85, c1)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        }
        // đáy cát
        let fy = y + h * 0.88;
        let sa = hex("#5a5238"); let sb = hex("#2e2a1d");
        draw_mesh(&Mesh { vertices: vec![v(x, fy, sa), v(x + w, fy, sa), v(x + w, y + h, sb), v(x, y + h, sb)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        for i in 0..40 { let q = (i as f32 * 0.6180339).fract(); let r = (i as f32 * 0.4142).fract(); self.circ(x + q * w, fy + 3.0 + r * (h * 0.11), 1.2 + r * 1.5, Color::new(0.85, 0.8, 0.6, 0.25)); }
        // đá
        self.ell(x + w * 0.12, fy + 4.0, 34.0, 16.0, 0.0, hex("#2a3534"));
        self.ell(x + w * 0.2, fy + 6.0, 20.0, 10.0, 0.0, hex("#3a4544"));
        self.ell(x + w * 0.86, fy + 3.0, 40.0, 20.0, 0.0, hex("#273130"));
        self.ell(x + w * 0.8, fy - 2.0, 18.0, 12.0, 0.0, hex("#36413f"));
        // rong
        for (i, &(px, hh)) in [(0.08f32, 0.34f32), (0.14, 0.24), (0.9, 0.4), (0.84, 0.28), (0.5, 0.18), (0.56, 0.26)].iter().enumerate() {
            let segs = 9;
            let mut prev = vec2(x + w * px, fy + 4.0);
            for j in 1..=segs {
                let q = j as f32 / segs as f32;
                let sway = (t * 1.3 + i as f32 + q * 2.5).sin() * 10.0 * q;
                let p = vec2(x + w * px + sway, fy + 4.0 - q * h * hh);
                self.line(prev.x, prev.y, p.x, p.y, 5.0 * (1.0 - q * 0.7), mix(hex("#2f7a4a"), hex("#6fc07a"), q));
                prev = p;
            }
        }
    }
}
