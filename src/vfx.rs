// Hiệu ứng chiêu thức theo ngũ hành và cảnh sàn đấu. Chỉ để nhìn, không đụng tới kết quả trận.
use crate::data::*;
use crate::draw::{alpha, mix, Gfx};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Vk { Hit, Heal, Shield, Buff, Rg, Rev, Ring }
/// một hiệu ứng: t < 0 là lúc chiêu đang bay tới, t = 0 là lúc trúng
#[derive(Clone)] pub struct Vfx { pub k: Vk, pub el: u8, pub a: Vec2, pub b: Vec2, pub t: f32, pub d: f32, pub big: bool, pub sd: f32, pub pow: f32 }
pub fn el_i(e: &str) -> u8 { match e { "kim" => 0, "moc" => 1, "thuy" => 2, "hoa" => 3, _ => 4 } }
/// màu chính và màu lõi của từng hành
pub fn el_c(e: u8) -> (Color, Color) { let (a, b) = [("#ffc94a", "#fffbe0"), ("#4be07a", "#e8ffd0"), ("#3aa8ff", "#d8f6ff"), ("#ff5a1e", "#ffe48a"), ("#d8944a", "#ffe9c0")][e.min(4) as usize]; (hex(a), hex(b)) }
fn rn(s: f32, i: usize) -> f32 { let v = (s * 12.9898 + i as f32 * 78.233).sin() * 43758.547; v - v.floor() }
fn out(q: f32) -> f32 { 1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(3) }

/// đổi từ tọa độ trận (rộng 680) ra màn hình
#[derive(Clone, Copy)] pub struct View { pub o: Vec2, pub k: f32 }
impl View { pub fn p(&self, v: Vec2) -> Vec2 { self.o + v * self.k } }

fn sword(g: &Gfx, p: Vec2, dir: Vec2, l: f32, w: f32, c: Color, core: Color) {
    let n = vec2(-dir.y, dir.x); let tip = p + dir * l; let q = p + dir * l * 0.12;
    g.fx_beam(p - dir * l * 0.9, tip, w * 3.2, alpha(c, 0.55), 0.0, 1.0);
    g.tri(q + n * w, q - n * w, tip, core); g.tri(q + n * w, p + dir * l * 0.1, tip, mix(core, c, 0.55));
    g.line(q.x + n.x * w * 2.4, q.y + n.y * w * 2.4, q.x - n.x * w * 2.4, q.y - n.y * w * 2.4, w * 0.8, c); g.line(q.x, q.y, p.x - dir.x * l * 0.14, p.y - dir.y * l * 0.14, w * 0.7, mix(c, BLACK, 0.4));
}
fn sparks(g: &Gfx, p: Vec2, q: f32, n: usize, r: f32, sd: f32, z: f32, c: Color, up: f32) { for i in 0..n { let a = rn(sd, i) * 6.283; let v = r * (0.35 + 0.65 * rn(sd, i + 50)); let e = out(q); g.fx_star(p.x + a.cos() * v * e, p.y + a.sin() * v * e - up * q * r + (1.0 - up) * q * q * r * 0.45, z * (0.5 + rn(sd, i + 90)) * (1.0 - q), alpha(c, 1.0 - q * 0.4)); } }

pub fn draw(g: &Gfx, v: &Vfx, w: View, t: f32) {
    let k = w.k; let (a, b) = (w.p(v.a), w.p(v.b)); let (c, core) = el_c(v.el); let z = if v.big { 1.0 } else { 0.62 } * k * v.pow; let sd = v.sd;
    if v.t < 0.0 { // đang bay tới
        if v.k != Vk::Hit { return; }
        let fl = if v.big { 0.40 } else { 0.20 }; let q = 1.0 + v.t / fl; if q < 0.0 { return; }
        match v.el {
            0 => { for i in 0..if v.big { 5 } else { 1 } { let d = i as f32 * 0.10; let e = ((q - d) / (1.0 - d)).clamp(0.0, 1.0); if v.big { let ox = (rn(sd, i) - 0.5) * 170.0 * k; let s = vec2(b.x + ox - (b.x - a.x).signum() * 110.0 * k, b.y - 330.0 * k); let e2 = b + vec2(ox * 0.3, 0.0); let dir = (e2 - s).normalize_or_zero(); let p = s + (e2 - s) * e * e; sword(g, p - dir * 60.0 * k, dir, 74.0 * k, 6.5 * k, c, core); } else { let dir = (b - a).normalize_or_zero(); sword(g, a + (b - a) * e - dir * 20.0 * k, dir, 40.0 * k, 4.0 * k, c, core); } } }
            1 if v.big => { g.fx_circle(b.x, b.y - 150.0 * k, 70.0 * k * out(q), 0.35, alpha(c, 0.9)); g.fx_aura(b.x, b.y - 160.0 * k, 90.0 * k * q, alpha(hex("#4a7a90"), 0.9), c, 3, sd); }
            1 => { for i in 0..4 { let e = (q - i as f32 * 0.08).clamp(0.0, 1.0); let p = a.lerp(b, e); leaf(g, p + vec2((e * 9.0 + i as f32).sin(), (e * 8.0 + i as f32 * 2.0).cos()) * 12.0 * k, 11.0 * k, e * 12.0 + i as f32, c, core); } }
            2 if v.big => { let x = a.x + (b.x - a.x) * q; let d = (b.x - a.x).signum(); g.fx_wave(x, b.y, 120.0 * k * d, 120.0 * k, alpha(c, q), core, q); sparks(g, vec2(x, b.y), q * 0.6, 10, 90.0 * k, sd, 12.0 * k, core, 0.4); }
            3 if v.big => { let s = vec2(b.x - (b.x - a.x).signum() * 190.0 * k, b.y - 330.0 * k); let p = s + (b - s) * q * q; let dir = (b - s).normalize_or_zero(); g.fx_flame(p, -dir, 170.0 * k, 52.0 * k, c, core, sd); g.fx_star(p.x, p.y, 62.0 * k, core); g.circ(p.x, p.y, 15.0 * k, core); }
            4 if v.big => { for i in 0..3 { let ox = (i as f32 - 1.0) * 46.0 * k; let e = (q * 1.2 - i as f32 * 0.1).clamp(0.0, 1.0); let y = b.y - 340.0 * k * (1.0 - e * e); let r = (26.0 + 14.0 * rn(sd, i)) * k; g.fx_rock(b.x + ox, y, r, r, hex("#8a6a48"), hex("#d8a868"), sd + i as f32); g.fx_star(b.x + ox, y - r, r * 1.3, alpha(c, 0.5)); } }
            _ => { let p = a.lerp(b, q); let d = (b - a).normalize_or_zero(); g.fx_beam(p - d * 70.0 * k * q, p, 13.0 * k, c, 0.0, 1.0); if v.el == 3 { g.fx_flame(p, -d, 60.0 * k, 18.0 * k, c, core, sd); } g.fx_star(p.x, p.y, 26.0 * k, core); g.circ(p.x, p.y, 5.0 * k, core); }
        }
        return;
    }
    let q = v.t / v.d; let f = 1.0 - q;
    match v.k {
        Vk::Hit => {
            g.fx_ring(b.x, b.y, 118.0 * z, 118.0 * z, c, q); let fq = (1.0 - q * 3.2).max(0.0); if fq > 0.0 { g.fx_star(b.x, b.y, 135.0 * z * (0.6 + 0.4 * fq), alpha(mix(c, core, 0.4), fq * 0.8)); }
            sparks(g, b, q, if v.big { 18 } else { 9 }, 120.0 * z, sd, 17.0 * k, c, if v.el == 3 { 0.6 } else { 0.1 });
            match v.el {
                0 => { g.fx_slash(b.x, b.y, 135.0 * z, rn(sd, 1) * 1.2 - 0.9, c, core, q); if v.big { g.fx_slash(b.x, b.y, 135.0 * z, rn(sd, 2) * 1.2 + 1.2, c, core, (q * 1.25 - 0.18).clamp(0.0, 1.0)); } }
                1 => { if v.big && q < 0.7 { let fk = if ((v.t * 26.0) as i32) % 3 == 1 { 0.45 } else { 1.0 }; for i in 0..3 { let s = vec2(b.x + (rn(sd, i) - 0.5) * 110.0 * k, b.y - 190.0 * k); g.fx_bolt(s, b + vec2((rn(sd, i + 5) - 0.5) * 40.0 * k, 26.0 * k), 34.0 * k, mix(c, hex("#9ad8ff"), 0.35), sd + i as f32 * 3.0 + (v.t * 18.0).floor(), fk * (1.0 - q * 1.3).max(0.0)); } } for i in 0..if v.big { 12 } else { 5 } { let an = rn(sd, i) * 6.28 + q * 4.0; let r = (30.0 + 100.0 * out(q)) * z * (0.5 + rn(sd, i + 9)); leaf(g, b + vec2(an.cos() * r, an.sin() * r * 0.7 - q * 20.0 * k), 13.0 * k * f.sqrt(), an * 2.0, alpha(c, f), core); } }
                2 => { g.fx_ring(b.x, b.y + 26.0 * k, 150.0 * z, 46.0 * z, core, (q * 1.3).min(1.0)); for i in 0..if v.big { 9 } else { 4 } { let an = -2.9 + 2.66 * (i as f32 + rn(sd, i) * 0.6) / if v.big { 9.0 } else { 4.0 }; let r = 95.0 * z * out(q * 2.6) * (0.7 + 0.5 * rn(sd, i + 3)); let d = vec2(an.cos(), an.sin()); let n = vec2(-d.y, d.x) * 9.0 * z * f; let o = b + vec2(0.0, 24.0 * z); g.tri(o + n, o - n, o + d * r, alpha(mix(c, core, 0.45), f.min(0.85))); g.tri(o + n, o, o + d * r, alpha(core, f * 0.9)); } }
                3 => { for i in 0..if v.big { 5 } else { 2 } { let x = b.x + (i as f32 - if v.big { 2.0 } else { 0.5 }) * 34.0 * z; let h = (150.0 + 70.0 * rn(sd, i)) * z * (q * 5.0).min(1.0) * f.powf(0.6); g.fx_flame(vec2(x, b.y + 42.0 * z), vec2(0.0, -1.0), h, 36.0 * z, c, core, sd + i as f32 * 2.0); } g.fx_aura(b.x, b.y - 30.0 * k * q, 130.0 * z, alpha(hex("#ff8a3a"), f), core, 4, sd); }
                _ => { g.fx_ring(b.x, b.y + 36.0 * k, 165.0 * z, 44.0 * z, c, (q * 1.2).min(1.0)); for i in 0..if v.big { 6 } else { 3 } { let a0 = -0.4 - 2.4 * rn(sd, i); let r = 125.0 * z * q * (0.6 + 0.6 * rn(sd, i + 4)); let s = (9.0 + 11.0 * rn(sd, i + 7)) * z * f.sqrt(); g.fx_rock(b.x + a0.cos() * r, b.y + 24.0 * k + a0.sin() * r + 170.0 * z * q * q, s, s, hex("#8a6a48"), hex("#c89a5a"), sd + i as f32); } if v.big { for i in 0..5 { let x = b.x + (i as f32 - 2.0) * 27.0 * k; let h = (92.0 - 20.0 * (i as f32 - 2.0).abs()) * k * out(q * 5.0) * (1.0 - ((q - 0.6) * 2.5).max(0.0)); let y = b.y + 52.0 * k; let w = 14.0 * k; g.tri(vec2(x - w, y), vec2(x, y), vec2(x, y - h), hex("#b88a54")); g.tri(vec2(x + w, y), vec2(x, y), vec2(x, y - h), hex("#75502e")); } } }
            }
        }
        Vk::Heal => { let e = (q * 5.0).min(1.0) * (f * 3.0).min(1.0); g.fx_circle(b.x, b.y + 48.0 * k, 84.0 * k * out(q * 3.0), 0.32, alpha(c, 0.9 * e)); g.fx_aura(b.x, b.y, 92.0 * k, alpha(c, 0.6 * e), core, 3, sd); for i in 0..11 { let u = (q * 1.5 + i as f32 / 11.0).fract(); let an = u * 7.0 + i as f32 * 2.1; let p = b + vec2(an.cos() * 58.0 * k, (52.0 - 150.0 * u) * k + an.sin() * 9.0 * k); if v.el == 1 { leaf(g, p, 11.0 * k, an, alpha(c, e * (1.0 - u)), core); } else { g.fx_star(p.x, p.y, 13.0 * k, alpha(c, e * (1.0 - u))); } } }
        Vk::Shield => { g.fx_ring(b.x, b.y, 100.0 * k, 100.0 * k, c, q); g.fx_star(b.x, b.y, 130.0 * k, alpha(core, (1.0 - q * 2.5).max(0.0))); }
        Vk::Buff => { let e = (f * 2.0).min(1.0); g.fx_circle(b.x, b.y + 48.0 * k, 88.0 * k * out(q * 3.0), 0.32, alpha(c, e)); for i in 0..4 { g.fx_flame(vec2(b.x + (i as f32 - 1.5) * 30.0 * k, b.y + 54.0 * k), vec2(0.0, -1.0), 150.0 * k * e, 30.0 * k, alpha(c, e), core, sd + i as f32); } }
        Vk::Rg => { for i in 0..7 { let u = (q * 1.4 - i as f32 * 0.06).clamp(0.0, 1.0); let m = (a + b) / 2.0 + vec2((rn(sd, i) - 0.5) * 80.0, -110.0) * k; let p = a.lerp(m, u).lerp(m.lerp(b, u), u); if u < 1.0 { g.fx_star(p.x, p.y, 18.0 * k, core); } } }
        Vk::Rev => { let e = (q * 6.0).min(1.0) * (f * 2.0).min(1.0); g.fx_beam(vec2(b.x, b.y - 340.0 * k), vec2(b.x, b.y + 60.0 * k), 70.0 * k * e, hex("#ffe08a"), 0.0, 0.0); g.fx_circle(b.x, b.y + 50.0 * k, 96.0 * k, 0.34, alpha(hex("#ffe08a"), e)); sparks(g, b, q, 20, 130.0 * k, sd, 18.0 * k, hex("#fff0b0"), 0.9); }
        Vk::Ring => { g.fx_ring(b.x, b.y, 105.0 * k * v.pow, 105.0 * k * v.pow, c, q); sparks(g, b, q, 20, 130.0 * k * v.pow, sd, 20.0 * k, core, 0.7); g.fx_star(b.x, b.y - 90.0 * k * q, 110.0 * k * f, core); }
    }
    let _ = t;
}
fn leaf(g: &Gfx, p: Vec2, l: f32, a: f32, c: Color, core: Color) { let d = vec2(a.cos(), a.sin()) * l; let n = vec2(-d.y, d.x) * 0.34 * (0.35 + 0.65 * (a * 1.7).sin().abs()); g.tri(p - d, p + n, p + d, c); g.tri(p - d, p - n, p + d, mix(c, core, 0.4)); }

/// trạng thái còn bám trên cá: đốt, chậm, choáng, khiên, tăng công
pub struct Aff { pub sh: f32, pub burn: bool, pub slow: bool, pub stun: bool, pub buff: bool, pub rage: bool }
pub fn aff_back(g: &Gfx, p: Vec2, l: f32, t: f32, a: &Aff) {
    if a.rage { g.fx_aura(p.x, p.y, l * 2.0, alpha(hex("#ffb83a"), 0.5 + 0.2 * (t * 7.0).sin()), hex("#fff0b0"), 4, 3.0); }
    if a.buff { for i in 0..3 { g.fx_flame(vec2(p.x + (i as f32 - 1.0) * l * 0.6, p.y + l * 0.9), vec2(0.0, -1.0), l * 2.0, l * 0.45, alpha(hex("#ff4a3a"), 0.6), hex("#ffb07a"), i as f32 * 4.0); } }
}
pub fn aff_front(g: &Gfx, p: Vec2, l: f32, t: f32, a: &Aff) {
    if a.slow { g.fx_aura(p.x, p.y, l * 1.5, alpha(hex("#5ac8ff"), 0.45), hex("#e0faff"), 2, 8.0); for i in 0..5 { let u = (t * 0.35 + i as f32 * 0.21).fract(); g.fx_star(p.x + (i as f32 * 2.3).sin() * l, p.y - l * 0.8 + u * l * 1.8, l * 0.2, alpha(hex("#d8f6ff"), 1.0 - u)); } }
    if a.burn { for i in 0..4 { let o = vec2((i as f32 - 1.5) * l * 0.42, l * 0.35 * (i as f32 * 2.0).cos() + l * 0.2); g.fx_flame(p + o, vec2(0.0, -1.0), l * 1.15, l * 0.36, alpha(hex("#ff5a1e"), 0.85), hex("#ffe48a"), i as f32 * 5.0); } }
    if a.sh > 0.0 { g.fx_shield(p.x, p.y, l * 1.55, hex("#ffd98a"), a.sh); }
    if a.stun { for i in 0..4 { let an = t * 4.0 + i as f32 * 1.57; g.fx_star(p.x + an.cos() * l * 0.75, p.y - l * 1.05 + an.sin() * l * 0.2, l * 0.34, hex("#fff36a")); } }
}

/// nền sàn đấu: vực biển, trụ đá, đài tròn khắc pháp trận. th: màu chủ đạo
pub fn arena(g: &Gfx, x: f32, y: f32, w: f32, h: f32, t: f32, th: Color, seed: f32) {
    let s = g.s; let v = |px: f32, py: f32, c: Color| Vertex::new(px * s, py * s, 0.0, 0.0, 0.0, c);
    let (top, bot) = (mix(hex("#1d5a70"), th, 0.22), mix(hex("#06121c"), th, 0.05)); let fy = y + h * 0.66;
    draw_mesh(&Mesh { vertices: vec![v(x, y, top), v(x + w, y, top), v(x + w, y + h, bot), v(x, y + h, bot)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    g.fx_aura(x + w * 0.5, y + h * 0.28, w * 0.55, alpha(th, 0.35), mix(th, WHITE, 0.4), 0, seed);
    for l in 0..3 { let q = l as f32 / 2.0; let c = mix(mix(top, th, 0.12), bot, 0.25 + q * 0.5); let n = 26; let mut vs = vec![]; let mut ids: Vec<u16> = vec![];
        for i in 0..=n { let u = i as f32 / n as f32; let hh = ((u * 9.0 + l as f32 * 2.3 + seed).sin() * 0.5 + (u * 21.0 + seed * 2.0 + l as f32).sin() * 0.28 + (u * 43.0).sin() * 0.1).abs(); let edge = (u * 2.0 - 1.0).abs().powf(1.5); let py = fy - h * (0.10 + (0.34 - q * 0.12) * hh * (0.35 + 0.65 * edge) + 0.12 * edge * (1.0 - q * 0.4)); vs.push(v(x + u * w, py, c)); vs.push(v(x + u * w, fy + 4.0, mix(c, th, 0.10))); }
        for i in 0..n as u16 { let j = i * 2; ids.extend_from_slice(&[j, j + 1, j + 2, j + 1, j + 3, j + 2]); } draw_mesh(&Mesh { vertices: vs, indices: ids, texture: None }); }
    // trụ đá có vòng sáng
    for &(px, hh, k) in &[(0.045f32, 0.46f32, 1.0f32), (0.955, 0.50, 1.0), (0.19, 0.30, 0.62), (0.81, 0.27, 0.62)] { let cw = w * 0.052 * k; let cx = x + w * px; let ty = fy - h * hh; let (a, b) = (mix(hex("#5d7480"), th, 0.15), mix(hex("#1f303a"), th, 0.08));
        for j in 0..6 { let u = j as f32 / 6.0; let c = mix(a, b, (u * 1.15 - 0.1).clamp(0.0, 1.0)); g.rect(cx - cw / 2.0 + u * cw, ty, cw / 6.0 + 0.4, fy - ty + 8.0 * k, c); }
        for o in [0.0f32, 0.94] { let yy = ty + (fy - ty) * o; g.rrect(cx - cw * 0.72, yy, cw * 1.44, 8.0 * k, 2.0, mix(a, BLACK, 0.15)); g.rect(cx - cw * 0.72, yy, cw * 1.44, 1.6, mix(a, WHITE, 0.35)); }
        for j in 0..3 { let yy = ty + (fy - ty) * (0.25 + 0.22 * j as f32); let gl = 0.45 + 0.35 * (t * 1.6 + j as f32 + px * 9.0).sin(); g.rect(cx - cw * 0.16, yy, cw * 0.32, 8.0 * k, alpha(mix(th, WHITE, 0.3), gl)); g.fx_star(cx, yy + 4.0 * k, 17.0 * k, alpha(th, gl * 0.8)); }
        g.fx_flame(vec2(cx, ty + 2.0), vec2(0.0, -1.0), 34.0 * k, 11.0 * k, mix(th, hex("#ff7a2a"), 0.35), WHITE, px * 20.0); }
    san(g, x, y, w, h, t, th);
}
/// sàn đấu: nền đá phối cảnh và trận đồ, bắt đầu từ 66% chiều cao
pub fn san(g: &Gfx, x: f32, y: f32, w: f32, h: f32, t: f32, th: Color) {
    let s = g.s; let fy = y + h * 0.66; let v = |px: f32, py: f32, c: Color| Vertex::new(px * s, py * s, 0.0, 0.0, 0.0, c);
    let (f0, f1) = (mix(hex("#2f4a52"), th, 0.16), hex("#0c1a20"));
    draw_mesh(&Mesh { vertices: vec![v(x, fy, f0), v(x + w, fy, f0), v(x + w, y + h, f1), v(x, y + h, f1)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    let (cx, cy) = (x + w / 2.0, fy + h * 0.165); let (rx, ry) = (w * 0.47, h * 0.145);
    g.ell(cx, cy + 9.0, rx, ry, 0.0, hex("#0a151a")); g.ell(cx, cy + 5.0, rx, ry, 0.0, mix(hex("#24363e"), th, 0.10)); g.ell(cx, cy, rx, ry, 0.0, mix(hex("#4a626c"), th, 0.16)); g.ell(cx, cy, rx * 0.93, ry * 0.92, 0.0, mix(hex("#30464f"), th, 0.12));
    g.fx_circle(cx, cy, rx * 0.92, ry / rx, alpha(mix(th, WHITE, 0.15), 0.5 + 0.12 * (t * 1.2).sin()));
    g.fx_floor(x, fy, w, y + h - fy, alpha(mix(th, WHITE, 0.6), 0.55));
}
pub fn arena_front(g: &Gfx, x: f32, y: f32, w: f32, h: f32, t: f32, th: Color) {
    if !g.lq { g.fx_water(x, y, w, h, alpha(mix(th, hex("#b8fff4"), 0.7), 0.75)); }
    for i in 0..14 { let k = i as f32; let u = (t * 0.05 * (1.0 + (k * 0.7).fract()) + k * 0.37).fract(); g.fx_star(x + (k * 0.618).fract() * w + (t * 0.5 + k).sin() * 14.0, y + h * (1.0 - u), 4.0 + 4.0 * (k * 0.43).fract(), alpha(mix(th, WHITE, 0.4), 0.55 * (u * 3.14).sin())); }
}
