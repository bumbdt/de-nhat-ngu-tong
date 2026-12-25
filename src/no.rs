// Cảnh nở linh noãn: trứng rung, nứt dần, ánh sáng đổi màu lên tới phẩm của cá, vỡ ra rồi hiện cá.
use super::*;
pub struct No { pub id: String, pub n: usize, pub mu: bool, pub ph: u8, pub t: f32, pub st: usize, pub fl: f32, pub a: f32, pub b: Color, pub nw: bool }
fn eo(q: f32) -> f32 { 1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(3) }
const STEP: f32 = 0.52;
impl App {
    pub fn no_start(&mut self, id: String, nw: bool) {
        let Some(i) = self.st.find(&id) else { return }; let f = &self.st.fish[i]; let lk = look(f);
        crate::nhatky::tin(format!("Nở trứng ra {} phẩm {}", f.k, f.rk()));
        self.no = Some(No { id, n: f.rk(), mu: f.mu.is_some(), ph: 0, t: 0.0, st: 0, fl: 0.0, a: lk.a.r, b: mix(lk.a, hex("#f6efd8"), 0.62), nw }); self.panel = Panel::None; self.back.clear(); sfx("drop");
    }
    /// số nhịp nứt: phẩm càng cao trứng càng lâu nở, ánh sáng đổi màu từng bậc
    fn no_k(n: &No) -> usize { (n.n + 1).clamp(2, 7) }
    pub fn no_step(&mut self, dt: f32) {
        let tap = self.inp.click.take().is_some(); self.inp.down = false;
        let Some(n) = self.no.as_mut() else { return }; n.t += dt; n.fl = (n.fl - dt * 2.4).max(0.0); let k = App::no_k(n);
        let mut end = false;
        match n.ph {
            0 => { if n.t > 0.55 || tap { n.ph = 1; n.t = 0.0; } }
            1 => { if tap { n.st = k; } else if n.t >= STEP { n.t = 0.0; n.st += 1; n.fl = 0.35; sfx("crack"); } if n.st >= k { n.ph = 2; n.t = 0.0; n.fl = 1.0; sfx("bloom"); sfx(if n.n >= 3 || n.mu { "rare" } else { "magic" }); } }
            _ => { if n.t > 0.5 && tap { end = true; } if n.t > 3.4 + 0.3 * n.n as f32 { end = true; } }
        }
        if end { let id = self.no.take().unwrap().id; if let Some(i) = self.st.find(&id) { self.st.fish[i].x = 0.5; self.st.fish[i].y = 0.5; } self.open(Panel::Hatched(id)); }
    }
    pub fn no_draw(&self) {
        let Some(n) = &self.no else { return }; let Some(i) = self.st.find(&n.id) else { return }; let g = &self.g; let t = self.t; let (w, h) = (g.lw, g.lh); let c = vec2(w / 2.0, h * 0.45); let k = App::no_k(n); let gl: f32 = if self.st.chop > 0 { 0.25 } else { 1.0 };
        // màu ánh sáng leo dần tới phẩm thật
        let cr = |j: usize| rk_color(j.min(n.n)); let lc = if n.ph < 2 { let q = (n.t / 0.25).min(1.0); mix(cr(n.st.saturating_sub(1)), cr(n.st), if n.ph == 1 { q } else { 0.0 }) } else { rk_color(n.n) };
        let e0 = if n.ph == 0 { eo(n.t / 0.5) } else { 1.0 }; let u = if n.ph == 1 { (n.st as f32 + n.t / STEP) / k as f32 } else if n.ph == 2 { 1.0 } else { 0.0 };
        g.rect(0.0, 0.0, w, h, Color::new(0.01, 0.03, 0.06, 0.93 * e0)); let es = (w * 0.23).min(105.0);
        // tia sáng xoay sau lưng
        let ra = if n.ph == 2 { 0.75 } else { 0.10 + 0.45 * u }; for j in 0..12 { let a = j as f32 * 0.5236 + t * if n.ph == 2 { 0.22 } else { 0.10 }; let d = vec2(a.cos(), a.sin()); let l = h * 0.62 * e0 * (0.65 + 0.35 * ((j * 7 % 5) as f32 / 4.0)); g.fx_beam(c, c + d * l, 16.0 + 14.0 * ((j * 3 % 4) as f32), alpha(lc, ra * e0), 1.0, 0.0); }
        g.fx_aura(c.x, c.y, es * (2.6 + u), alpha(lc, 0.55 * e0), mix(lc, WHITE, 0.6), 4, 6.0);
        g.fx_circle(c.x, c.y + es * 1.32, es * 2.3 * e0, 0.26, alpha(lc, 0.85));
        self.mach_ve(&self.st.fish[i], c - vec2(0.0, es * 0.7), h * 0.46, if n.ph < 2 { e0 * (0.35 + 0.55 * u) } else { 1.35 * (1.0 - ((n.t - 1.6) / 1.6).clamp(0.0, 1.0) * 0.55) });
        if n.ph < 2 {
            for j in 0..16 { let z = j as f32; let q = (t * (0.4 + u) * (0.7 + (z * 0.37).fract()) + z * 0.13).fract(); let a = z * 2.4 + q * 2.0; let r = es * 3.0 * (1.0 - q) + es * 0.5; g.fx_star(c.x + a.cos() * r, c.y + a.sin() * r, 13.0 * q, alpha(lc, q * e0)); }
            let kick = if n.ph == 1 { (1.0 - n.t / 0.32).max(0.0) } else { 0.0 }; let rot = (t * 34.0).sin() * 0.16 * kick + (t * 2.2).sin() * 0.03; let y = c.y - (kick * 3.14).sin().abs() * 9.0 - (1.0 - e0) * -h * 0.3;
            g.ell(c.x, c.y + es * 1.30, es * 0.72, es * 0.12, 0.0, Color::new(0.0, 0.0, 0.0, 0.45 * e0));
            g.fx_egg(c.x, y, es * e0, rot, n.b, lc, if n.ph == 1 { u } else { 0.0 }, n.a * 20.0 + 1.0);
            if n.ph == 1 && kick > 0.0 && n.st > 0 { g.fx_ring(c.x, c.y, es * 2.2, es * 2.2, lc, 1.0 - kick); for j in 0..8 { let a = j as f32 * 0.785 + n.st as f32; let r = es * (0.8 + 1.2 * (1.0 - kick)); g.fx_star(c.x + a.cos() * r, c.y + a.sin() * r, 18.0 * kick, lc); } }
            self.otxt("LINH NOÃN KHAI", c.x, h * 0.80, 24.0, w - 60.0, alpha(mix(lc, WHITE, 0.4), e0));
        } else {
            let f = &self.st.fish[i]; let lk = look(f); let o = eo(n.t / 0.6); let rc = rk_color(n.n);
            if n.n >= 3 { g.fx_pillar(c.x, -10.0, c.y + es * 1.5, es * 1.7 * o, alpha(rc, 0.45), WHITE); }
            if n.n >= 5 { g.fx_circle(c.x, c.y, es * 2.0 * o, 1.0, alpha(rc, 0.6)); }
            g.fx_ring(c.x, c.y, w * 0.85, w * 0.85, lc, (n.t / 0.9).min(1.0)); if n.n >= 3 { g.fx_ring(c.x, c.y, w * 1.1, w * 1.1, WHITE, ((n.t - 0.18) / 1.1).clamp(0.0, 1.0)); }
            for j in 0..26 { let z = j as f32; let a = z * 2.4; let q = (n.t / 1.3).min(1.0); let d = vec2(a.cos(), a.sin()) * es * (0.7 + 2.6 * eo(q) * (0.5 + (z * 0.37).fract())); let p = c + d + vec2(0.0, 190.0 * q * q); let s = (8.0 + 11.0 * (z * 0.61).fract()) * (1.0 - q); let b = a + q * 9.0 * if j % 2 == 0 { 1.0 } else { -1.0 }; let v = |x: f32| p + vec2((b + x).cos(), (b + x).sin()) * s; g.tri(v(0.0), v(2.0), v(3.9), alpha(if j % 3 == 0 { mix(n.b, BLACK, 0.2) } else { n.b }, 1.0 - q)); }
            for j in 0..(10 + n.n * 4) { let z = j as f32; let q = (t * 0.3 * (0.7 + (z * 0.37).fract()) + (z * 0.618).fract()).fract(); g.fx_star(w * (z * 0.379).fract(), h * (1.0 - q), 6.0 + 10.0 * (z * 0.43).fract(), alpha(rc, (q * 3.14).sin() * o)); }
            let sz = es * 0.62 * (0.3 + 0.7 * o) * (1.0 + 0.16 * (1.0 - eo(n.t / 1.1))); g.fish(&f.k, &lk, c.x + sz * 0.35, c.y + (t * 1.7).sin() * 5.0, sz, 1.0, t * 1.4, 0.0, 1.0);
            if n.t < 0.7 { g.fx_star(c.x, c.y, es * 4.5 * (1.0 - n.t / 0.7), alpha(WHITE, gl.max(0.4))); }
            // tên và phẩm
            let q = eo((n.t - 0.35) / 0.4); let y = h * 0.17; if q > 0.0 { self.otxt(&rk_name(n.n).to_uppercase(), c.x, y, 40.0 * (1.9 - 0.9 * q), w - 40.0, alpha(mix(rc, WHITE, 0.12), q)); }
            let q2 = ((n.t - 0.7) * 3.0).clamp(0.0, 1.0); self.otxt(&f.full_name(), c.x, h * 0.70, 25.0, w - 40.0, alpha(hex("#fff3d0"), q2));
            let mut yy = h * 0.70 + 30.0; if let Some((d, l)) = f.hm.as_ref().and_then(|u| hx(&u.k).map(|d| (d, u.l))) { let mc = hex(vs(&d[3])); let q = ((n.t - 0.9) * 3.0).clamp(0.0, 1.0); self.otxt(&format!("Huyết mạch {} cấp {}", vs(&d[0]), l), c.x, yy, 19.0, w - 40.0, alpha(mix(mc, WHITE, 0.2), q)); yy += 26.0; if !f.xt_ta().is_empty() { self.otxt(&if f.xan > 0 { format!("Bị trời phong ấn tới {}", cg_name(f.xan)) } else { "Đã vượt Xuất Thế Kiếp".into() }, c.x, yy - 3.0, 14.5, w - 40.0, alpha(if f.xan > 0 { hex("#ff9a8a") } else { GOLD }, q)); yy += 24.0; } } if let Some(m) = f.mu.as_ref().and_then(|u| mu_def(&u.k)) { let mc = hex(vs(&m[2])); let q = ((n.t - 1.1) * 3.0).clamp(0.0, 1.0); if q > 0.0 { g.fx_ring(c.x, c.y, es * 3.0, es * 3.0, mc, ((n.t - 1.1) / 0.9).clamp(0.0, 1.0)); } self.otxt(&format!("Dị biến: {}", vs(&m[0])), c.x, yy, 19.0, w - 40.0, alpha(mix(mc, WHITE, 0.2), q)); yy += 27.0; }
            if n.nw { self.otxt("Giống mới trong đồ giám", c.x, yy, 15.0, w - 40.0, alpha(GOLD, ((n.t - 1.3) * 3.0).clamp(0.0, 1.0))); }
            g.text_c("Chạm để tiếp tục", c.x, h - 46.0, 13.0, alpha(DIM, ((n.t - 1.4) * 2.0).clamp(0.0, 1.0) * (0.7 + 0.3 * (t * 3.0).sin())));
        }
        if n.fl > 0.0 { g.rect(0.0, 0.0, w, h, alpha(if n.ph == 2 { mix(lc, WHITE, 0.7) } else { lc }, n.fl * if n.ph == 2 { 0.75 } else { 0.4 } * gl)); }
    }
}
