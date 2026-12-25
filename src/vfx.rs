// Hiệu ứng chiêu thức theo ngũ hành và cảnh sàn đấu. Chỉ để nhìn, không đụng tới kết quả trận.
use crate::data::*;
use crate::draw::{alpha, mix, Gfx};
use crate::fx::draw_mesh;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Vk { Hit, Heal, Shield, Buff, Rg, Rev, Ring, Noi, Pu(u8), Ne, Vo, Phan, /** kiếm khí của phi kiếm bay từ a tới b */ Kiem }
/// một hiệu ứng: t < 0 là lúc chiêu đang bay tới, t = 0 là lúc trúng
#[derive(Clone)] pub struct Vfx { pub k: Vk, pub el: u8, pub a: Vec2, pub b: Vec2, pub t: f32, pub d: f32, pub big: bool, pub sd: f32, pub pow: f32, /** đòn của tuyệt kỹ đã có màn diễn riêng: chỉ vẽ chỗ chạm, không vẽ đường bay */ pub nhe: bool }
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
    let k = w.k; let (a, b) = (w.p(v.a), w.p(v.b)); let (c, core) = el_c(v.el); let big = v.big && !v.nhe; let z = if big { 1.0 } else if v.nhe { 0.72 } else { 0.62 } * k * v.pow; let sd = v.sd;
    if v.t < 0.0 { // đang bay tới
        if v.k != Vk::Hit || v.nhe { return; }
        let fl = if big { 0.40 } else { 0.20 }; let q = 1.0 + v.t / fl; if q < 0.0 { return; }
        match v.el {
            0 => { for i in 0..if big { 5 } else { 1 } { let d = i as f32 * 0.10; let e = ((q - d) / (1.0 - d)).clamp(0.0, 1.0); if big { let ox = (rn(sd, i) - 0.5) * 170.0 * k; let s = vec2(b.x + ox - (b.x - a.x).signum() * 110.0 * k, b.y - 330.0 * k); let e2 = b + vec2(ox * 0.3, 0.0); let dir = (e2 - s).normalize_or_zero(); let p = s + (e2 - s) * e * e; sword(g, p - dir * 60.0 * k, dir, 74.0 * k, 6.5 * k, c, core); } else { let dir = (b - a).normalize_or_zero(); sword(g, a + (b - a) * e - dir * 20.0 * k, dir, 40.0 * k, 4.0 * k, c, core); } } }
            1 if big => { g.fx_circle(b.x, b.y - 150.0 * k, 70.0 * k * out(q), 0.35, alpha(c, 0.9)); g.fx_aura(b.x, b.y - 160.0 * k, 90.0 * k * q, alpha(hex("#4a7a90"), 0.9), c, 3, sd); }
            1 => { for i in 0..4 { let e = (q - i as f32 * 0.08).clamp(0.0, 1.0); let p = a.lerp(b, e); leaf(g, p + vec2((e * 9.0 + i as f32).sin(), (e * 8.0 + i as f32 * 2.0).cos()) * 12.0 * k, 11.0 * k, e * 12.0 + i as f32, c, core); } }
            2 if big => { let x = a.x + (b.x - a.x) * q; let d = (b.x - a.x).signum(); g.fx_wave(x, b.y, 120.0 * k * d, 120.0 * k, alpha(c, q), core, q); sparks(g, vec2(x, b.y), q * 0.6, 10, 90.0 * k, sd, 12.0 * k, core, 0.4); }
            3 if big => { let s = vec2(b.x - (b.x - a.x).signum() * 190.0 * k, b.y - 330.0 * k); let p = s + (b - s) * q * q; let dir = (b - s).normalize_or_zero(); g.fx_flame(p, -dir, 170.0 * k, 52.0 * k, c, core, sd); g.fx_star(p.x, p.y, 62.0 * k, core); g.circ(p.x, p.y, 15.0 * k, core); }
            4 if big => { for i in 0..3 { let ox = (i as f32 - 1.0) * 46.0 * k; let e = (q * 1.2 - i as f32 * 0.1).clamp(0.0, 1.0); let y = b.y - 340.0 * k * (1.0 - e * e); let r = (26.0 + 14.0 * rn(sd, i)) * k; g.fx_rock(b.x + ox, y, r, r, hex("#8a6a48"), hex("#d8a868"), sd + i as f32); g.fx_star(b.x + ox, y - r, r * 1.3, alpha(c, 0.5)); } }
            _ => { let p = a.lerp(b, q); let d = (b - a).normalize_or_zero(); g.fx_beam(p - d * 70.0 * k * q, p, 13.0 * k, c, 0.0, 1.0); if v.el == 3 { g.fx_flame(p, -d, 60.0 * k, 18.0 * k, c, core, sd); } g.fx_star(p.x, p.y, 26.0 * k, core); g.circ(p.x, p.y, 5.0 * k, core); }
        }
        return;
    }
    let q = v.t / v.d; let f = 1.0 - q;
    match v.k {
        Vk::Hit => {
            g.fx_ring(b.x, b.y, 118.0 * z, 118.0 * z, c, q); let fq = (1.0 - q * 3.2).max(0.0); if fq > 0.0 { g.fx_star(b.x, b.y, 135.0 * z * (0.6 + 0.4 * fq), alpha(mix(c, core, 0.4), fq * 0.8)); }
            sparks(g, b, q, if big { 18 } else { 9 }, 120.0 * z, sd, 17.0 * k, c, if v.el == 3 { 0.6 } else { 0.1 });
            match v.el {
                0 => { g.fx_slash(b.x, b.y, 135.0 * z, rn(sd, 1) * 1.2 - 0.9, c, core, q); if big { g.fx_slash(b.x, b.y, 135.0 * z, rn(sd, 2) * 1.2 + 1.2, c, core, (q * 1.25 - 0.18).clamp(0.0, 1.0)); } }
                1 => { if big && q < 0.7 { let fk = if ((v.t * 26.0) as i32) % 3 == 1 { 0.45 } else { 1.0 }; for i in 0..3 { let s = vec2(b.x + (rn(sd, i) - 0.5) * 110.0 * k, b.y - 190.0 * k); g.fx_bolt(s, b + vec2((rn(sd, i + 5) - 0.5) * 40.0 * k, 26.0 * k), 34.0 * k, mix(c, hex("#9ad8ff"), 0.35), sd + i as f32 * 3.0 + (v.t * 18.0).floor(), fk * (1.0 - q * 1.3).max(0.0)); } } for i in 0..if big { 12 } else { 5 } { let an = rn(sd, i) * 6.28 + q * 4.0; let r = (30.0 + 100.0 * out(q)) * z * (0.5 + rn(sd, i + 9)); leaf(g, b + vec2(an.cos() * r, an.sin() * r * 0.7 - q * 20.0 * k), 13.0 * k * f.sqrt(), an * 2.0, alpha(c, f), core); } }
                2 => { g.fx_ring(b.x, b.y + 26.0 * k, 150.0 * z, 46.0 * z, core, (q * 1.3).min(1.0)); for i in 0..if big { 9 } else { 4 } { let an = -2.9 + 2.66 * (i as f32 + rn(sd, i) * 0.6) / if big { 9.0 } else { 4.0 }; let r = 95.0 * z * out(q * 2.6) * (0.7 + 0.5 * rn(sd, i + 3)); let d = vec2(an.cos(), an.sin()); let n = vec2(-d.y, d.x) * 9.0 * z * f; let o = b + vec2(0.0, 24.0 * z); g.tri(o + n, o - n, o + d * r, alpha(mix(c, core, 0.45), f.min(0.85))); g.tri(o + n, o, o + d * r, alpha(core, f * 0.9)); } }
                3 => { for i in 0..if big { 5 } else { 2 } { let x = b.x + (i as f32 - if big { 2.0 } else { 0.5 }) * 34.0 * z; let h = (150.0 + 70.0 * rn(sd, i)) * z * (q * 5.0).min(1.0) * f.powf(0.6); g.fx_flame(vec2(x, b.y + 42.0 * z), vec2(0.0, -1.0), h, 36.0 * z, c, core, sd + i as f32 * 2.0); } g.fx_aura(b.x, b.y - 30.0 * k * q, 130.0 * z, alpha(hex("#ff8a3a"), f), core, 4, sd); }
                _ => { g.fx_ring(b.x, b.y + 36.0 * k, 165.0 * z, 44.0 * z, c, (q * 1.2).min(1.0)); for i in 0..if big { 6 } else { 3 } { let a0 = -0.4 - 2.4 * rn(sd, i); let r = 125.0 * z * q * (0.6 + 0.6 * rn(sd, i + 4)); let s = (9.0 + 11.0 * rn(sd, i + 7)) * z * f.sqrt(); g.fx_rock(b.x + a0.cos() * r, b.y + 24.0 * k + a0.sin() * r + 170.0 * z * q * q, s, s, hex("#8a6a48"), hex("#c89a5a"), sd + i as f32); } if big { for i in 0..5 { let x = b.x + (i as f32 - 2.0) * 27.0 * k; let h = (92.0 - 20.0 * (i as f32 - 2.0).abs()) * k * out(q * 5.0) * (1.0 - ((q - 0.6) * 2.5).max(0.0)); let y = b.y + 52.0 * k; let w = 14.0 * k; g.tri(vec2(x - w, y), vec2(x, y), vec2(x, y - h), hex("#b88a54")); g.tri(vec2(x + w, y), vec2(x, y), vec2(x, y - h), hex("#75502e")); } } }
            }
        }
        Vk::Heal => { let e = (q * 5.0).min(1.0) * (f * 3.0).min(1.0); g.fx_circle(b.x, b.y + 48.0 * k, 84.0 * k * out(q * 3.0), 0.32, alpha(c, 0.9 * e)); g.fx_aura(b.x, b.y, 92.0 * k, alpha(c, 0.6 * e), core, 3, sd); for i in 0..11 { let u = (q * 1.5 + i as f32 / 11.0).fract(); let an = u * 7.0 + i as f32 * 2.1; let p = b + vec2(an.cos() * 58.0 * k, (52.0 - 150.0 * u) * k + an.sin() * 9.0 * k); if v.el == 1 { leaf(g, p, 11.0 * k, an, alpha(c, e * (1.0 - u)), core); } else { g.fx_star(p.x, p.y, 13.0 * k, alpha(c, e * (1.0 - u))); } } }
        Vk::Shield => { g.fx_ring(b.x, b.y, 100.0 * k, 100.0 * k, c, q); g.fx_star(b.x, b.y, 130.0 * k, alpha(core, (1.0 - q * 2.5).max(0.0))); }
        Vk::Buff => { let e = (f * 2.0).min(1.0); g.fx_circle(b.x, b.y + 48.0 * k, 88.0 * k * out(q * 3.0), 0.32, alpha(c, e)); for i in 0..4 { g.fx_flame(vec2(b.x + (i as f32 - 1.5) * 30.0 * k, b.y + 54.0 * k), vec2(0.0, -1.0), 150.0 * k * e, 30.0 * k, alpha(c, e), core, sd + i as f32); } }
        Vk::Rg => { for i in 0..7 { let u = (q * 1.4 - i as f32 * 0.06).clamp(0.0, 1.0); let m = (a + b) / 2.0 + vec2((rn(sd, i) - 0.5) * 80.0, -110.0) * k; let p = a.lerp(m, u).lerp(m.lerp(b, u), u); if u < 1.0 { g.fx_star(p.x, p.y, 18.0 * k, core); } } }
        Vk::Rev => { let e = (q * 6.0).min(1.0) * (f * 2.0).min(1.0); g.fx_beam(vec2(b.x, b.y - 340.0 * k), vec2(b.x, b.y + 60.0 * k), 70.0 * k * e, hex("#ffe08a"), 0.0, 0.0); g.fx_circle(b.x, b.y + 50.0 * k, 96.0 * k, 0.34, alpha(hex("#ffe08a"), e)); sparks(g, b, q, 20, 130.0 * k, sd, 18.0 * k, hex("#fff0b0"), 0.9); }
        // sét nhảy từ con này sang con kia: hai nhánh, đổi hình liên tục
        Vk::Noi => { let e = f.powf(0.7); let b2 = if (a - b).length() < 8.0 * k { b + vec2(0.0, 40.0 * k) } else { b }; let a2 = if (a - b).length() < 8.0 * k { b - vec2(0.0, 240.0 * k) } else { a }; let n = (v.t * 22.0).floor(); g.fx_bolt(a2, b2, 46.0 * k, hex("#5ab8ff"), sd + n, e * 1.2); g.fx_bolt(a2, b2, 26.0 * k, hex("#d8ffe8"), sd + 5.0 + n, e); g.fx_star(b2.x, b2.y, 90.0 * k * e, hex("#c8f0ff")); g.fx_ring(b2.x, b2.y, 90.0 * k, 90.0 * k, hex("#7ad8ff"), q); }
        Vk::Ne => { for s in [-1.0f32, 1.0] { g.fx_slash(b.x, b.y, 92.0 * k, s * 1.4 + q * 2.0, hex("#a8f0e8"), WHITE, q); } }
        // băng vỡ: mảnh nhọn bắn ra
        Vk::Vo => { g.fx_star(b.x, b.y, 190.0 * k * (1.0 - q * 2.4).max(0.0), hex("#e0faff")); g.fx_ring(b.x, b.y, 150.0 * k, 150.0 * k, hex("#a8e8ff"), q); for i in 0..18 { let an = rn(sd, i) * 6.283; let r = (30.0 + 150.0 * out(q) * (0.4 + 0.6 * rn(sd, i + 5))) * k; let p = b + vec2(an.cos() * r, an.sin() * r + 90.0 * k * q * q); let z = (9.0 + 13.0 * rn(sd, i + 9)) * k * f; let d = vec2((an + q * 5.0).cos(), (an + q * 5.0).sin()); let n = vec2(-d.y, d.x); g.tri(p + d * z * 1.7, p + n * z * 0.55, p - n * z * 0.55, alpha(hex("#d8f8ff"), 0.95)); g.tri(p - d * z, p + n * z * 0.55, p - n * z * 0.55, alpha(hex("#7ac8f0"), 0.9)); } }
        // gai phản đòn: chùm tia nhọn chĩa về kẻ đánh
        Vk::Kiem => { let d = b - a; let goc = d.y.atan2(d.x) - std::f32::consts::FRAC_PI_2; let p = a.lerp(b, out(q * 1.15)); for j in 0..3 { let u = j as f32 * 0.10; let p = a.lerp(b, out((q * 1.15 - u).max(0.0))); g.chieu("kiem", crate::hinh::Dat { g: goc, ..crate::hinh::Dat::moi(p, 128.0 * k, Color::new(1.0, 1.0, 1.0, f * (0.85 - 0.28 * j as f32)), hex("#ffe08a")) }); } g.fx_quang(p.x, p.y, 40.0 * k, alpha(hex("#ffd86a"), 0.5 * f)); }
        Vk::Phan => { let d = (b - a).normalize_or_zero(); for i in 0..5 { let an = (i as f32 - 2.0) * 0.30; let e = vec2(d.x * an.cos() - d.y * an.sin(), d.x * an.sin() + d.y * an.cos()); let o = a + e * (46.0 + 40.0 * out(q)) * k; g.fx_beam(o, o + e * 64.0 * k, 8.0 * k * f, hex("#ffc06a"), 0.0, 1.0); } g.fx_ring(a.x, a.y, 100.0 * k, 100.0 * k, hex("#ffb04a"), q); }
        Vk::Pu(j) => {
            let (c, core) = [(hex("#8af03a"), hex("#ffd24a")), (hex("#ff6a1e"), hex("#ffd08a")), (hex("#ffd84a"), hex("#ffffff")), (hex("#ff5a7a"), hex("#c8f4ff")), (hex("#5ac8ff"), hex("#e8ffd8"))][(j as usize).min(4)];
            g.fx_ring(b.x, b.y, 230.0 * k, 230.0 * k, c, q); g.fx_ring(b.x, b.y, 150.0 * k, 150.0 * k, core, (q * 1.4).min(1.0)); g.fx_star(b.x, b.y, 260.0 * k * (1.0 - q * 2.2).max(0.0), core); sparks(g, b, q, 26, 210.0 * k, sd, 24.0 * k, c, 0.2);
            match j {
                0 => { for i in 0..9 { let an = i as f32 * 0.698 + sd; let r = 150.0 * k * out(q) * (0.6 + 0.5 * rn(sd, i)); g.fx_cloud(b.x + an.cos() * r, b.y + an.sin() * r * 0.8, 66.0 * k * (0.6 + q), 56.0 * k * (0.6 + q), alpha(hex("#4a8a1e"), 0.8 * f), hex("#d8ff5a"), 0.5 * f, i as f32 + sd); } for i in 0..4 { g.fx_flame(b + vec2((i as f32 - 1.5) * 36.0 * k, 50.0 * k), vec2(0.0, -1.0), 210.0 * k * f, 40.0 * k, hex("#ff8a1e"), hex("#e8ff7a"), sd + i as f32); } }
                1 => { g.ell(b.x, b.y + 62.0 * k, 120.0 * k * out(q * 2.0), 32.0 * k * out(q * 2.0), 0.0, alpha(hex("#ff4a0a"), 0.7 * f)); for i in 0..9 { let a0 = -0.3 - 2.55 * rn(sd, i); let r = 180.0 * k * q * (0.6 + 0.6 * rn(sd, i + 4)); let s = (11.0 + 12.0 * rn(sd, i + 7)) * k * f.sqrt(); let p = b + vec2(a0.cos() * r, 40.0 * k + a0.sin() * r + 210.0 * k * q * q); g.fx_rock(p.x, p.y, s, s, hex("#5a2a14"), hex("#ff8a2a"), sd + i as f32); g.fx_star(p.x, p.y, s * 2.2, alpha(hex("#ff6a1e"), 0.8 * f)); } }
                2 => { for i in 0..7 { let an = i as f32 * 0.898 + sd; let d = vec2(an.cos(), an.sin()); let r = 190.0 * k * out(q * 1.6); g.fx_beam(b, b + d * r, 12.0 * k * f, core, 0.0, 1.0); let n = vec2(-d.y, d.x); let e = b + d * r * 0.75; g.tri(e + d * 34.0 * k * f, e + n * 9.0 * k * f, e - n * 9.0 * k * f, c); } }
                3 => { for i in 0..8 { let an = i as f32 * 0.785 + sd; let d = vec2(an.cos(), an.sin()); let r = 60.0 * k + 90.0 * k * out(q * 2.0); let n = vec2(-d.y, d.x) * 13.0 * k * f; let o = b + d * r * 0.35; g.tri(o + n, o - n, b + d * r * 1.25, alpha(mix(c, core, 0.4), f)); g.tri(o + n, o, b + d * r * 1.25, alpha(core, f)); } }
                _ => { for i in 0..8 { let an = i as f32 * 0.785 + (v.t * 9.0).floor() * 0.4; let e = b + vec2(an.cos(), an.sin()) * 170.0 * k * out(q * 2.0); g.fx_bolt(b, e, 30.0 * k, c, sd + i as f32 * 3.0 + (v.t * 18.0).floor(), f); } }
            }
        }
        Vk::Ring => { g.fx_ring(b.x, b.y, 105.0 * k * v.pow, 105.0 * k * v.pow, c, q); sparks(g, b, q, 20, 130.0 * k * v.pow, sd, 20.0 * k, core, 0.7); g.fx_star(b.x, b.y - 90.0 * k * q, 110.0 * k * f, core); }
    }
    let _ = t;
}
fn leaf(g: &Gfx, p: Vec2, l: f32, a: f32, c: Color, core: Color) { let d = vec2(a.cos(), a.sin()) * l; let n = vec2(-d.y, d.x) * 0.34 * (0.35 + 0.65 * (a * 1.7).sin().abs()); g.tri(p - d, p + n, p + d, c); g.tri(p - d, p - n, p + d, mix(c, core, 0.4)); }

/// trạng thái còn bám trên cá: khiên, đốt, chậm, choáng, tăng công, đầy nộ; độc mấy lớp, chảy máu, đóng băng, cấm chiêu, ấn nổ còn mấy giây, phản đòn, né, nhanh, khiêu khích, bất tử, hút máu
#[derive(Default)]
pub struct Aff { pub sh: f32, pub burn: bool, pub slow: bool, pub stun: bool, pub buff: bool, pub rage: bool, pub doc: u8, pub mau: bool, pub bang: bool, pub cam: bool, pub an: f32, pub phan: bool, pub ne: bool, pub nhanh: bool, pub khieu: bool, pub bat: bool, pub huyet: bool }
/// lấy trạng thái của một con để vẽ; fd < 1 là đang tan biến
pub fn aff(u: &crate::battle::Unit, fd: f32) -> Aff {
    if fd < 1.0 { return Aff { sh: if u.sh > 0.0 { 1.0 } else { 0.0 }, ..Default::default() }; } let q = &u.tt; let on = u.hit <= 0.25 || !u.sp.is_empty();
    Aff { sh: if u.sh > 0.0 { 1.0 } else { 0.0 }, burn: u.bn > 0.0 && on, slow: u.slow > 0.0 && on, stun: u.stun > 0.0 && on, buff: u.bf > 0.0, rage: u.rg >= 100.0, doc: if on { q.doc.0 } else { 0 }, mau: q.mau.0 > 0 && on, bang: q.bang > 0.0 && on, cam: q.cam > 0.0 && on, an: q.an.map_or(0.0, |a| if on { a.t as f32 } else { 0.0 }), phan: q.phan.0 > 0.0, ne: q.ne.0 > 0.0, nhanh: q.nhanh.0 > 0.0, khieu: q.khieu.0 > 0.0, bat: q.bat > 0.0, huyet: q.huyet.0 > 0.0 }
}
pub fn aff_back(g: &Gfx, p: Vec2, l: f32, t: f32, a: &Aff) {
    if a.rage { g.fx_aura(p.x, p.y, l * 2.0, alpha(hex("#ffb83a"), 0.5 + 0.2 * (t * 7.0).sin()), hex("#fff0b0"), 4, 3.0); }
    if a.bat { g.fx_circle(p.x, p.y, l * 1.75, 1.0, alpha(hex("#ffe08a"), 0.8)); g.fx_aura(p.x, p.y, l * 2.1, alpha(hex("#ffd060"), 0.6), WHITE, 6, 5.0); }
    if a.khieu { g.fx_circle(p.x, p.y + l * 0.9, l * 1.7, 0.34, alpha(hex("#ff7a3a"), 0.95)); g.fx_ring(p.x, p.y + l * 0.9, l * 2.0, l * 0.7, hex("#ff9a5a"), (t * 0.9).fract()); }
    if a.nhanh { for i in 0..5 { let u = (t * 2.4 + i as f32 * 0.2).fract(); let y = p.y + (i as f32 - 2.0) * l * 0.36; g.fx_beam(vec2(p.x - l * (0.4 + 1.5 * u), y), vec2(p.x + l * (0.5 - 1.5 * u), y), l * 0.05, alpha(hex("#9ff0e0"), 0.9 * (1.0 - u)), 1.0, 0.0); } }
    if a.huyet { g.fx_aura(p.x, p.y, l * 1.7, alpha(hex("#ff2a4a"), 0.45 + 0.15 * (t * 5.0).sin()), hex("#ff9aa8"), 3, 4.0); }
    if a.buff { for i in 0..3 { g.fx_flame(vec2(p.x + (i as f32 - 1.0) * l * 0.6, p.y + l * 0.9), vec2(0.0, -1.0), l * 2.0, l * 0.45, alpha(hex("#ff4a3a"), 0.6), hex("#ffb07a"), i as f32 * 4.0); } }
}
pub fn aff_front(g: &Gfx, p: Vec2, l: f32, t: f32, a: &Aff) {
    if a.slow { g.fx_aura(p.x, p.y, l * 1.5, alpha(hex("#5ac8ff"), 0.45), hex("#e0faff"), 2, 8.0); for i in 0..5 { let u = (t * 0.35 + i as f32 * 0.21).fract(); g.fx_star(p.x + (i as f32 * 2.3).sin() * l, p.y - l * 0.8 + u * l * 1.8, l * 0.2, alpha(hex("#d8f6ff"), 1.0 - u)); } }
    if a.burn { for i in 0..4 { let o = vec2((i as f32 - 1.5) * l * 0.42, l * 0.35 * (i as f32 * 2.0).cos() + l * 0.2); g.fx_flame(p + o, vec2(0.0, -1.0), l * 1.15, l * 0.36, alpha(hex("#ff5a1e"), 0.85), hex("#ffe48a"), i as f32 * 5.0); } }
    if a.doc > 0 { g.fx_aura(p.x, p.y, l * 1.4, alpha(hex("#5ac81e"), 0.25 + 0.05 * a.doc as f32), hex("#d8ff8a"), 2, 6.0); for i in 0..(2 + a.doc.min(6)) { let u = (t * 0.55 + i as f32 * 0.171).fract(); g.circ(p.x + (i as f32 * 2.1).sin() * l * 0.85, p.y + l * 0.6 - u * l * 1.6, l * 0.085 * (1.0 - u * 0.5), alpha(hex("#9ff04a"), 0.85 * (1.0 - u))); } }
    if a.mau { for i in 0..4 { let u = (t * 0.9 + i as f32 * 0.27).fract(); let x = p.x + (i as f32 * 2.7).sin() * l * 0.6; let y = p.y + l * 0.1 + u * u * l * 1.1; g.tri(vec2(x - l * 0.05, y), vec2(x + l * 0.05, y), vec2(x, y - l * 0.16), alpha(hex("#e8203a"), 1.0 - u)); g.circ(x, y + l * 0.02, l * 0.055, alpha(hex("#e8203a"), 1.0 - u)); } }
    if a.ne { for s in 0..2 { g.fx_slash(p.x, p.y, l * 1.5, t * 3.0 + s as f32 * 3.14, alpha(hex("#a8f0e0"), 0.55), WHITE, 0.35); } }
    if a.phan { for i in 0..10 { let an = i as f32 * 0.628 + t * 0.7; let d = vec2(an.cos(), an.sin()); let n = vec2(-d.y, d.x) * l * 0.07; let o = p + d * l * 1.22; g.tri(o + n, o - n, o + d * l * (0.34 + 0.06 * (t * 6.0 + i as f32).sin()), alpha(hex("#ffc07a"), 0.9)); } }
    if a.bang { let d = crate::hinh::Dat { p: p - vec2(0.0, l * 0.10), z: vec2(l * 2.75, l * 2.75), ..crate::hinh::Dat::moi(p, l, Color::new(0.85, 0.95, 1.0, 0.72), WHITE) }; g.chieu("bang", d); g.fx_star(p.x - l * 0.3, p.y - l * 0.5, l * 0.6 * (0.6 + 0.4 * (t * 3.0).sin()), hex("#e8fbff")); }
    if a.cam { let y = p.y - l * 1.25 + (t * 2.5).sin() * l * 0.06; g.fx_quang(p.x, y, l * 0.62, alpha(hex("#ffd24a"), 0.7)); g.chieu("phu", crate::hinh::Dat::moi(vec2(p.x, y), l * 0.95, WHITE, WHITE)); }
    if a.an > 0.0 { let e = 0.5 + 0.5 * (t * (6.0 + 10.0 / (0.4 + a.an))).sin(); g.fx_circle(p.x, p.y, l * (1.15 + 0.10 * e), 1.0, alpha(hex("#ff5a1e"), 0.95)); g.fx_star(p.x, p.y, l * (0.7 + 0.5 * e), hex("#ffb04a")); }
    if a.sh > 0.0 { g.fx_shield(p.x, p.y, l * 1.55, hex("#ffd98a"), a.sh * 0.62); }
    if a.stun { for i in 0..4 { let an = t * 4.0 + i as f32 * 1.57; g.fx_star(p.x + an.cos() * l * 0.75, p.y - l * 1.05 + an.sin() * l * 0.2, l * 0.34, hex("#fff36a")); } }
}

/// sàn đấu: nền đá phối cảnh và trận đồ, bắt đầu từ 66% chiều cao, mép trên tan vào mặt đất của phông cảnh. dat: màu đất của phông
pub fn san(g: &Gfx, x: f32, y: f32, w: f32, h: f32, t: f32, th: Color, dat: Color) {
    let s = g.s; let fy = y + h * 0.66; let v = |px: f32, py: f32, c: Color| Vertex::new(px * s, py * s, 0.0, 0.0, 0.0, c);
    let (f0, f1) = (mix(dat, hex("#16262c"), 0.35), mix(dat, hex("#070f13"), 0.78)); let m = fy + h * 0.10;
    draw_mesh(&Mesh { vertices: vec![v(x, fy - h * 0.03, alpha(f0, 0.0)), v(x + w, fy - h * 0.03, alpha(f0, 0.0)), v(x + w, m, f0), v(x, m, f0), v(x + w, y + h, f1), v(x, y + h, f1)], indices: vec![0, 1, 2, 0, 2, 3, 3, 2, 4, 3, 4, 5], texture: None });
    let (cx, cy) = (x + w / 2.0, fy + h * 0.165); let (rx, ry) = (w * 0.47, h * 0.145);
    g.ell(cx, cy + 9.0, rx, ry, 0.0, hex("#0a151a")); g.ell(cx, cy + 5.0, rx, ry, 0.0, mix(hex("#24363e"), th, 0.10)); g.ell(cx, cy, rx, ry, 0.0, mix(hex("#4a626c"), th, 0.16)); g.ell(cx, cy, rx * 0.93, ry * 0.92, 0.0, mix(hex("#30464f"), th, 0.12));
    g.fx_circle(cx, cy, rx * 0.92, ry / rx, alpha(mix(th, WHITE, 0.15), 0.5 + 0.12 * (t * 1.2).sin()));
    g.fx_floor(x, fy, w, y + h - fy, alpha(mix(th, WHITE, 0.6), 0.55));
}
pub fn arena_front(g: &Gfx, x: f32, y: f32, w: f32, h: f32, t: f32, th: Color) {
    if !g.lq { let tia = crate::phong::tia(); g.fx_water(x, y, w, h, alpha(mix(th, tia, 0.7), 0.75 * tia.a)); }
    for i in 0..14 { let k = i as f32; let u = (t * 0.05 * (1.0 + (k * 0.7).fract()) + k * 0.37).fract(); g.fx_star(x + (k * 0.618).fract() * w + (t * 0.5 + k).sin() * 14.0, y + h * (1.0 - u), 4.0 + 4.0 * (k * 0.43).fract(), alpha(mix(th, WHITE, 0.4), 0.55 * (u * 3.14).sin())); }
}
