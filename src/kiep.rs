// Cảnh độ kiếp, hóa hình và phi thăng: tụ mây, giáng sét, lôi long, đột phá hoặc thất bại.
use super::*;
use crate::vfx::Vfx;

/// m: 0 thiên kiếp, 1 hóa hình kiếp, 2 phi thăng. ph: 0 tụ mây, 1 giáng sét, 2 lặng, 3 kết quả
pub struct Kp { pub id: String, pub m: u8, pub f: Fish, pub hh: String, pub n: u32, pub i: u32, pub ph: u8, pub t: f32, pub ok: bool, pub from: Vec2, pub fl: f32, pub a: f32, pub shake: f32, pub bolts: Vec<(Vec2, Vec2, f32, f32, f32)>, pub v: Vec<Vfx>, pub big: String, pub sub: String, pub msg: String, pub hit: bool, pub nhanh: bool }
const GATHER: f32 = 1.7; const HUSH: f32 = 0.75; const LONG: f32 = 1.25; const EACH: f32 = 0.62;
fn dur3(k: &Kp) -> f32 { if k.m == 2 { 4.6 } else if k.ok { if k.m == 1 { 4.6 } else { 3.2 } } else { 2.3 } }
/// màu lôi kiếp theo giới: lam tím, vàng kim, đỏ máu, trắng ngũ sắc
fn kcol(c: u32) -> (Color, Color) { if c >= 42 { (hex("#ffe6ff"), hex("#c86aff")) } else if c >= 33 { (hex("#ffc0b0"), hex("#ff3a4a")) } else if c >= 18 { (hex("#fff0b0"), hex("#ffb020")) } else { (hex("#dfe8ff"), hex("#6a7cff")) } }
fn eo(q: f32) -> f32 { 1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(3) }

impl App {
    fn kp_new(&mut self, i: usize, m: u8, ok: bool, n: u32) -> Kp {
        let h = State::home(&self.st.fish[i]).to_string();
        if h != self.cur { self.cur = h; self.food.clear(); self.play = None; }
        // đã xem vài lần thì diễn nhanh gần gấp đôi; vượt giới (18, 33, 42) vẫn diễn đủ
        let kn = ["kp0", "kp1", "kp2"][m as usize]; let da_xem = self.st.st.get(kn).copied().unwrap_or(0.0); self.st.st_add(kn, 1.0); let c = self.st.fish[i].cg; let nhanh = if m == 0 { da_xem >= 3.0 && !matches!(c + 1, 18 | 33 | 42) } else { da_xem >= 1.0 };
        let f = self.st.fish[i].clone(); let from = self.fish_pos(&f); self.panel = Panel::None; self.back.clear(); sfx("gather");
        Kp { id: f.id.clone(), m, f, hh: String::new(), n, i: 0, ph: 0, t: 0.0, ok, from, fl: 0.0, a: 0.0, shake: 0.0, bolts: vec![], v: vec![], big: String::new(), sub: String::new(), msg: String::new(), hit: false, nhanh }
    }
    pub fn kiep(&mut self, i: usize) { let ok = r() * 100.0 < self.st.kp_p(i); let n = (3 + self.st.fish[i].cg / 5).min(9); let k = self.kp_new(i, 0, ok, n); self.kp = Some(k); }
    /// hóa hình: kết quả đã định và đã lưu ngay, cảnh chỉ diễn lại (con cá vẽ theo hình cũ cho tới lúc lộ diện)
    pub fn kiep_hh(&mut self, i: usize, hh: &str) {
        let old = self.st.fish[i].clone(); let Some(m) = self.st.hh_try(i, hh) else { return }; self.st.save();
        let ok = !self.st.fish[i].hh.is_empty(); let mut k = self.kp_new(i, 1, ok, 5); k.f = old; k.hh = hh.into(); k.msg = m; self.kp = Some(k);
    }
    pub fn kiep_pt(&mut self, i: usize) -> bool {
        if !self.st.pt_why(i).is_empty() { return false; }
        let mut k = self.kp_new(i, 2, true, 0); let Some(m) = self.st.ascend(i) else { return false }; self.st.save(); k.msg = m; self.kp = Some(k); true
    }
    pub fn kp_skip_r(&self) -> Rect { let t = self.tank(); Rect::new(t.x + t.w - 88.0, t.y + t.h - 48.0, 78.0, 36.0) }
    pub fn kp_skip(&mut self) { if let Some(k) = self.kp.as_mut() { if k.ph < 3 { k.ph = 2; k.t = HUSH; } else { k.t = 99.0; } } }
    pub fn kp_step(&mut self, dt: f32) -> Option<String> {
        let tank = self.tank(); let c = self.kp_c(); let l = self.kp.as_ref().map(|k| self.kp_l(k))?;
        let k = self.kp.as_mut()?; let dt = if k.nhanh { dt * 1.9 } else { dt };
        k.t += dt; k.fl = (k.fl - dt * 2.6).max(0.0); k.shake = (k.shake - dt * 1.6).max(0.0);
        for b in k.bolts.iter_mut() { b.4 -= dt * 2.7; } k.bolts.retain(|b| b.4 > 0.0);
        for v in k.v.iter_mut() { v.t += dt; } k.v.retain(|v| v.t < v.d);
        let on = if k.ph == 3 { if k.t > dur3(k) - 0.7 { 0.0 } else if k.ok { 0.62 } else { 0.8 } } else { 1.0 }; k.a += (on - k.a) * (dt * 2.6).min(1.0);
        match k.ph {
            0 => if k.t >= GATHER { k.t = 0.0; k.ph = if k.m == 2 { 2 } else { 1 }; }
            1 => {
                let last = k.i + 1 == k.n; let d = if last { LONG } else { EACH };
                // sét giáng ở cuối nhịp tụ lực
                if !k.hit && k.t >= if last { 0.95 } else { 0.24 } {
                    k.hit = true; k.fl = if last { 1.5 } else { 1.0 }; k.shake = if last { 1.0 } else { 0.45 + 0.05 * k.i as f32 }; sfx(if last { "boom" } else { "thunder" });
                    let nb = if last { 7 } else { 1 + (k.i as usize + 1) / 2 };
                    for j in 0..nb.min(7) { let x = c.x + (r() as f32 - 0.5) * tank.w * if j == 0 { 0.35 } else { 1.0 }; let e = if j == 0 { c } else { vec2(c.x + (r() as f32 - 0.5) * tank.w * 0.95, tank.y + tank.h * (0.62 + 0.3 * r() as f32)) }; k.bolts.push((vec2(x, tank.y + 26.0), e, if j == 0 { 34.0 } else { 17.0 }, (r() * 40.0) as f32, if j == 0 { 1.25 } else { 0.8 })); }
                    k.v.push(Vfx { k: vfx::Vk::Ring, el: if k.f.cg >= 33 { 3 } else if k.f.cg >= 18 { 0 } else { 2 }, a: c, b: c, t: 0.0, d: 0.7, big: true, sd: (r() * 40.0) as f32, pow: l / 60.0 * if last { 2.4 } else { 1.4 }, nhe: false });
                }
                if k.t >= d { k.t = 0.0; k.hit = false; k.i += 1; if k.i >= k.n { k.ph = 2; } }
            }
            2 => if k.t >= HUSH {
                k.ph = 3; k.t = 0.0; let (m, ok) = (k.m, k.ok); let id = k.id.clone(); let ix = self.st.find(&id);
                let (mut msg, mut big, mut sub, mut good) = (k.msg.clone(), String::new(), String::new(), ok);
                if m == 0 { let Some(i) = ix else { self.kp = None; return None }; msg = self.st.break_up(i, ok); good = ok && !msg.is_empty(); if ok && !good { msg = "Không còn đủ linh thạch để hoàn tất đột phá.".into(); } big = if good { cg_name(self.st.fish[i].cg).into() } else { "ĐỘ KIẾP THẤT BẠI".into() }; sub = if good { format!("Đột phá thành công · cấp {} · mọi chỉ số +2", self.st.fish[i].lv) } else if ok { "Thiếu linh thạch".into() } else { "Hao 30% kinh nghiệm, tu tiếp rồi thử lại".into() }; self.st.save(); }
                else if m == 1 { big = if ok { "HÓA HÌNH THÀNH CÔNG".into() } else { "HÓA HÌNH THẤT BẠI".into() }; sub = if ok { format!("Trở thành {}", hh_name(&self.kp.as_ref().unwrap().hh)) } else { "Hoàn lại 20 ngọc".into() }; }
                else if m == 2 { big = "PHI THĂNG".into(); sub = "Phá không mà đi, danh lưu Phi Thăng Bảng".into(); }
                let nf = ix.map(|i| self.st.fish[i].clone()); let k = self.kp.as_mut().unwrap(); k.ok = good; crate::nhatky::tin(format!("Kiếp loại {} kết quả: {}", m, big)); k.big = big; k.sub = sub; if m == 1 && good { if let Some(f) = nf { k.f = f; } } else if m == 0 { if let Some(f) = nf { k.f = f; } }
                k.fl = if good { 1.1 } else { 0.5 }; k.shake = if good { 0.7 } else { 0.4 }; sfx(if good { "bloom" } else { "lose" }); if good { sfx("rare"); }
                k.v.push(Vfx { k: vfx::Vk::Ring, el: if good { 0 } else { 4 }, a: c, b: c, t: 0.0, d: 1.0, big: true, sd: 3.0, pow: l / 60.0 * 3.0, nhe: false });
                let _ = msg; return None; // chữ lớn đã báo kết quả
            }
            _ => if k.t >= dur3(k) {
                let k = self.kp.take().unwrap(); self.kp_wait = 2.5;
                if let Some(i) = self.st.find(&k.id) { let f = &mut self.st.fish[i]; f.x = (c.x - tank.x) / tank.w; f.y = (c.y - tank.y) / tank.h; self.mot.remove(&k.id); }
                if k.m == 2 { if self.panel == Panel::None { self.open(Panel::Ptb); } return Some(k.msg); }
            }
        }
        None
    }
    fn kp_c(&self) -> Vec2 { let t = self.tank(); vec2(t.x + t.w * 0.5, t.y + t.h * 0.54) }
    fn kp_l(&self, k: &Kp) -> f32 { (self.fsize(&k.f) * 1.3).clamp(if k.m == 1 { 50.0 } else { 30.0 }, 58.0) }
    pub fn kp_draw(&self) {
        let Some(k) = &self.kp else { return };
        let g = &self.g; let tank = self.tank(); let t = self.t; let s = g.s; let l = self.kp_l(k); let c0 = self.kp_c(); let cg = if k.ph == 3 && k.ok && k.m == 0 { k.f.cg.saturating_sub(1) } else { k.f.cg };
        let (core, kc) = if k.m == 2 { (hex("#fff6d0"), hex("#ffd060")) } else { kcol(cg) }; let last = k.ph == 1 && k.i + 1 == k.n; let q3 = if k.ph == 3 { (k.t / dur3(k)).min(1.0) } else { 0.0 };
        unsafe { get_internal_gl().quad_gl.scissor(Some(((tank.x * s) as i32, (tank.y * s) as i32, (tank.w * s) as i32, (tank.h * s) as i32))); }
        let sh = vec2((r() as f32 - 0.5) * k.shake * 16.0, (r() as f32 - 0.5) * k.shake * 16.0);
        // trời tối, mây kiếp cuộn vào từ hai bên
        g.rect(tank.x, tank.y, tank.w, tank.h, mix(Color::new(0.01, 0.01, 0.06, 0.80 * k.a), Color::new(0.10, 0.0, 0.05, 0.80 * k.a), if cg >= 33 { 0.6 } else { 0.0 }));
        let e0 = if k.ph == 0 { eo(k.t / GATHER) } else { 1.0 }; let open = if k.ph == 3 && k.ok { eo(k.t / 1.2) } else { 0.0 };
        if k.a > 0.02 || open < 1.0 {
            let dk = if k.m == 2 { hex("#c8a870") } else { mix(hex("#1a1a34"), kc, 0.14) };
            if k.m != 2 { g.fx_vortex(tank.x + tank.w / 2.0 + sh.x, tank.y + 66.0, tank.w * 0.46 * e0 * (1.0 - open), 0.36, alpha(kc, 0.9), core, 1.0); }
            for j in 0..9 { let u = j as f32 / 8.0; let d = if u < 0.5 { -1.0 } else { 1.0 }; let x = tank.x + tank.w * (u * 1.1 - 0.05) + d * (1.0 - e0) * tank.w * 0.7 + d * open * tank.w * 0.75 + (t * 0.5 + j as f32 * 2.0).sin() * 9.0; let y = tank.y + 14.0 + (j % 3) as f32 * 17.0; g.fx_cloud(x + sh.x, y, tank.w * 0.27, 62.0, alpha(dk, 0.97 * e0), mix(kc, core, 0.35), (0.22 + k.fl * 0.8).min(1.0), j as f32 * 3.7); }
        }
        // vị trí cá: bơi ra giữa bể, bay lên khi phi thăng, chìm nhẹ khi thua
        let mut p = if k.ph == 0 { k.from.lerp(c0, eo(k.t / (GATHER * 0.8))) } else { c0 } + sh * 0.6; p.y += (t * 1.8).sin() * 3.0;
        let mut fl = l; let mut tilt = 0.0; let mut dim = 1.0;
        if k.ph == 3 { if k.m == 2 { let u = ((k.t - 1.0) / 2.6).clamp(0.0, 1.0); let u = u * u * (3.0 - 2.0 * u); p = c0 + vec2((u * 9.0).sin() * 46.0 * (1.0 - u), (tank.y + 74.0 - c0.y) * u); fl = l * (1.0 - 0.85 * u); tilt = -1.0 * (u * 4.0).min(1.0); } else if k.ok { fl = l * (1.0 + 0.35 * (1.0 - eo(k.t / 0.7))); } else { p.y += 26.0 * eo(q3 * 1.6); tilt = 0.35 * (q3 * 5.0).min(1.0); dim = 0.5; } }
        // pháp trận dưới và quanh thân
        let ca = if k.ph == 3 { if k.ok { 1.0 - q3 * q3 } else { (1.0 - q3 * 4.0).max(0.0) } } else { e0 }; let gc = if k.ph == 3 && k.ok { gcol(k.f.cg) } else { hex("#ffe08a") };
        if ca > 0.0 { g.fx_circle(c0.x, c0.y + l * 1.75, l * 3.1 * e0, 0.27, alpha(mix(gc, hex("#ffd060"), 0.5), 0.8 * ca)); }
        // cột sáng đột phá
        if k.ph == 3 && k.ok {
            let o = eo(k.t / 0.35); let f = (1.0 - ((q3 - 0.72) / 0.28).max(0.0)).min(1.0); let w = l * 2.1 * o * (0.9 + 0.1 * (t * 9.0).sin());
            g.fx_pillar(c0.x, tank.y - 10.0, c0.y + l * 2.1, w, alpha(gc, 0.55 * f), WHITE); g.fx_aura(c0.x, c0.y, l * 4.2 * o, alpha(gc, 0.42 * f), WHITE, 6, 5.0);
            if k.m == 2 { g.fx_vortex(c0.x, tank.y + 74.0, l * 3.2 * o, 0.42, alpha(hex("#ffd060"), f), WHITE, 1.6); g.fx_star(c0.x, tank.y + 74.0, l * 4.2 * o, alpha(hex("#fff3c0"), 0.8 * f)); }
            for j in 0..3 { let u = (k.t * 0.55 + j as f32 / 3.0).fract(); g.fx_circle(c0.x, c0.y + l * 1.7 - u * l * 4.8, l * (2.1 - u * 0.9), 0.25, alpha(gc, (u * 3.14).sin() * f)); }
            // sen vàng nở dưới chân
            self.lotus(c0.x, c0.y + l * 1.85, l * 1.7 * eo((k.t - 0.25) / 1.0), f, gc);
            for j in 0..26 { let z = j as f32; let u = (k.t * 0.26 * (0.7 + (z * 0.37).fract()) + (z * 0.618).fract()).fract(); let x = tank.x + tank.w * (z * 0.379).fract() + (t * 1.4 + z).sin() * 15.0; let y = tank.y + tank.h * u; let a = (u * 3.14).sin() * f * (k.t * 2.0).min(1.0); if j % 2 == 0 { self.petal(vec2(x, y), t * 2.0 + z, 7.0 + (z * 0.7).fract() * 5.0, Color::new(1.0, 0.74 + 0.2 * (z * 0.3).fract(), 0.62, a)); } else { g.fx_star(x, y, 9.0, alpha(hex("#ffe9a0"), a)); } }
        }
        // linh khí hút vào cá lúc tụ lực
        if k.ph < 3 { let sp = if k.ph == 2 { 1.6 } else { 0.7 }; for j in 0..18 { let z = j as f32; let u = (t * sp * (0.6 + (z * 0.37).fract() * 0.6) + z * 0.13).fract(); let an = z * 2.4 + u * 1.6; let rr = l * 4.4 * (1.0 - u) + l * 0.4; g.fx_star(p.x + an.cos() * rr, p.y + an.sin() * rr * 0.8, 11.0 * u, alpha(if j % 3 == 0 { kc } else { hex("#ffe9a0") }, u * e0)); } g.fx_aura(p.x, p.y, l * 2.4, alpha(hex("#ffd98a"), 0.6 * e0), core, 5, 2.0); }
        let lk = look(&k.f);
        let ng = !k.f.hh.is_empty() && k.f.ng == 0;
        if ng && k.m == 1 && k.ph == 3 && k.ok { // lột xác: cá sáng dần rồi co lại, bóng người trắng vươn lên và hiện màu
            let u = (k.t / 0.55).min(1.0); let v = ((k.t - 0.30) / 0.75).clamp(0.0, 1.0); let ve = eo(v);
            if u < 1.0 { let mut l0 = lk.clone(); for c in [&mut l0.a, &mut l0.b, &mut l0.f, &mut l0.k] { *c = mix(*c, WHITE, 0.4 + 0.6 * u); } l0.m.clear(); l0.fm.clear(); g.fish(&k.f.k, &l0, p.x, p.y, l * (1.0 - 0.75 * u * u), 1.0, t * 3.0, -1.1 * u, 1.0); }
            if v > 0.0 { g.nguoi(&k.f.k, &lk, &crate::nguoi::dang(&k.f), p.x, p.y + l * 0.5 * (1.0 - ve) - l * 0.40 * ve, l * 1.46 * (0.35 + 0.65 * ve), 1.0, t * 1.2, 0.0, 1.0, (1.0 - (k.t - 0.75) / 0.8).clamp(0.0, 1.0)); }
            if k.t < 1.6 { g.fx_star(p.x, p.y, l * 3.4 * (k.t * 3.0).min(1.0) * (1.0 - k.t / 1.6), WHITE); }
        } else if ng { g.nguoi(&k.f.k, &lk, &crate::nguoi::dang(&k.f), p.x, p.y - l * 0.18, fl * 1.26, 1.0, t * 1.2, tilt, dim, 0.0); } else { g.fish(&k.f.k, &lk, p.x, p.y, fl, 1.0, t * if k.ph == 3 && k.m == 2 { 2.4 } else { 1.2 }, tilt, dim); }
        // kết giới mòn dần theo số đạo sét
        if k.ph < 3 && k.m != 2 { let u = if k.n > 0 { k.i as f32 / k.n as f32 } else { 0.0 }; let sc = mix(hex("#ffe08a"), hex("#ff7a4a"), u); g.fx_shield(p.x, p.y, l * 1.85 * e0, sc, (1.25 - u * 0.75 + k.fl * 0.9) * e0);
            for j in 0..(k.i as usize * 2).min(12) { let a = j as f32 * 2.1 + 0.6; let d = vec2(a.cos(), a.sin()); let n = vec2(-d.y, d.x); let b = p + d * l * 1.8; let m = p + d * l * 1.35 + n * l * 0.16 * if j % 2 == 0 { 1.0 } else { -1.0 }; let e = p + d * l * (0.95 + 0.2 * (j as f32 * 1.7).sin()); g.line(b.x, b.y, m.x, m.y, 1.5, alpha(WHITE, 0.75)); g.line(m.x, m.y, e.x, e.y, 1.0, alpha(WHITE, 0.55)); } }
        // lôi long ở đạo cuối
        if last && k.t < 1.0 { self.long(k.t / 0.95, vec2(tank.x + tank.w * 0.5, tank.y + 20.0), p, l, core, kc); }
        else if k.ph == 1 && !k.hit { let u = (k.t / 0.24).min(1.0); g.fx_star(c0.x, tank.y + 62.0, 78.0 * u, core); g.fx_star(c0.x, tank.y + 62.0, 38.0 * u, kc); }
        for b in &k.bolts { g.fx_bolt(b.0, b.1, b.2, kc, b.3 + (b.4 * 9.0).floor(), b.4.min(1.0) * 1.3); if b.2 > 20.0 { g.fx_bolt(b.0 + vec2(9.0, 0.0), b.1, b.2 * 0.6, core, b.3 + 7.0 + (b.4 * 9.0).floor(), b.4.min(1.0)); } g.fx_star(b.1.x, b.1.y, b.2 * 1.9 * b.4, alpha(core, 0.7)); }
        for v in &k.v { let (vc, _) = vfx::el_c(v.el); let q = v.t / v.d; g.fx_ring(v.b.x, v.b.y, 118.0 * v.pow, 118.0 * v.pow, vc, q); g.fx_ring(v.b.x, v.b.y + l * 1.7, 150.0 * v.pow, 40.0 * v.pow, core, q); for j in 0..18 { let a = j as f32 * 2.4 + v.sd; let e = eo(q); let d = l * v.pow * (0.9 + (j as f32 * 0.37).fract()); g.fx_star(v.b.x + a.cos() * d * e, v.b.y + a.sin() * d * e + 40.0 * q * q, 15.0 * (1.0 - q), core); } }
        // thất bại: kết giới vỡ, khói đen
        if k.ph == 3 && !k.ok { for j in 0..20 { let z = j as f32; let a = z * 2.4; let u = eo(q3 * 1.5); let q = p + vec2(a.cos(), a.sin()) * l * (1.7 + 2.0 * u * (0.5 + (z * 0.37).fract())) + vec2(0.0, 90.0 * q3 * q3); let z2 = (5.0 + 6.0 * (z * 0.61).fract()) * (1.0 - q3); let b = a + q3 * 7.0; g.tri(q + vec2(b.cos(), b.sin()) * z2, q + vec2((b + 2.2).cos(), (b + 2.2).sin()) * z2, q + vec2((b + 4.0).cos(), (b + 4.0).sin()) * z2, Color::new(1.0, 0.82, 0.55, 0.8 * (1.0 - q3))); } for j in 0..7 { let u = (t * 0.4 + j as f32 / 7.0).fract(); g.fx_cloud(p.x + (j as f32 * 2.0).sin() * l * 0.5, p.y - u * l * 2.4, l * (0.4 + 0.5 * u), l * (0.3 + 0.4 * u), Color::new(0.10, 0.09, 0.12, 0.6 * (1.0 - u) * (1.0 - q3)), hex("#4a4450"), 0.1, j as f32); } }
        // chớp sáng
        if k.fl > 0.0 { let c = if k.ph == 3 { if k.ok { hex("#fff6dc") } else { hex("#ff8a7a") } } else { core }; g.rect(tank.x, tank.y, tank.w, tank.h, alpha(c, (k.fl * if k.ph == 3 { 0.6 } else { 0.16 } * if self.st.chop > 0 { 0.2 } else { 1.0 }).min(0.66))); }
        if k.ph == 2 { g.rect(tank.x, tank.y, tank.w, tank.h, Color::new(0.0, 0.0, 0.02, 0.5 * (k.t / HUSH).min(1.0))); g.fx_star(p.x, p.y, l * (1.0 + 2.6 * (k.t / HUSH).powi(2)), WHITE); }
        // chữ
        let cx = tank.x + tank.w / 2.0;
        if k.ph < 3 { let a = (k.t * 3.0).min(1.0).max(if k.ph > 0 { 1.0 } else { 0.0 }); let ty = tank.y + tank.h - 74.0;
            let nm = match k.m { 0 => ["THIÊN KIẾP", "KIM LÔI KIẾP", "HUYẾT LÔI KIẾP", "TIÊN KIẾP"][if cg >= 42 { 3 } else if cg >= 33 { 2 } else if cg >= 18 { 1 } else { 0 }], 1 => "HÓA HÌNH KIẾP", _ => "THIÊN MÔN MỞ" };
            self.otxt(nm, cx, ty, 30.0, tank.w - 40.0, alpha(mix(kc, WHITE, 0.45), a));
            let sb = match k.m { 0 => format!("{} · {} lên {}", k.f.n, cg_name(k.f.cg), cg_name((k.f.cg + 1).min(CG_MAX))), 1 => format!("{} · hóa thành {}", k.f.n, hh_name(&k.hh)), _ => format!("{} rời tông môn, bay lên thượng giới", k.f.n) }; self.otxt(&sb, cx, ty + 24.0, 14.0, tank.w - 110.0, alpha(hex("#fff0c8"), a));
            if k.n > 0 { let w = 18.0; for j in 0..k.n { let x = cx + (j as f32 - (k.n as f32 - 1.0) / 2.0) * w; let y = ty + 42.0; let on = j < k.i + if k.hit { 1 } else { 0 }; g.circ(x, y, 5.5, Color::new(0.0, 0.0, 0.0, 0.6 * a)); g.circ(x, y, 4.0, if on { alpha(kc, a) } else { Color::new(1.0, 1.0, 1.0, 0.22 * a) }); if on { g.fx_star(x, y, 11.0, alpha(core, a)); } } }
        } else { let e = eo(k.t / 0.45); let f = (1.0 - ((q3 - 0.82) / 0.18).max(0.0)).min(1.0); let z = 46.0 * (2.2 - 1.2 * e); let ty = tank.y + tank.h * 0.24;
            let c = if k.ok { mix(gc, hex("#ffe08a"), 0.55) } else { hex("#ff7a6a") }; if k.ok { g.fx_star(cx, ty - 12.0, 190.0 * e * (0.7 + 0.3 * (t * 2.0).sin()), alpha(c, 0.35 * f)); }
            self.otxt(&k.big, cx, ty, z, tank.w - 36.0, alpha(c, e * f)); self.otxt(&k.sub, cx, ty + 28.0, 15.0, tank.w - 40.0, alpha(hex("#fff6dc"), ((k.t - 0.35) * 3.0).clamp(0.0, 1.0) * f)); }
        let b = self.kp_skip_r(); g.nut_ve(b.x, b.y, b.w, b.h, "Bỏ qua", da::K::Toi, false);
        unsafe { get_internal_gl().quad_gl.scissor(None); }
    }
    /// chữ thư pháp có viền, tự thu cho vừa bề ngang
    pub fn otxt(&self, s: &str, cx: f32, y: f32, z: f32, mw: f32, c: Color) { let g = &self.g; let w = g.ttw(s, z); let z = if w > mw { z * mw / w } else { z }; let x = cx - g.ttw(s, z) / 2.0; let o = (z * 0.055).max(1.0); let k = Color::new(0.07, 0.02, 0.03, 0.85 * c.a); for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o * 1.5), (o * 0.7, o), (-o * 0.7, o)] { g.title_text(s, x + dx, y + dy, z, k); } g.title_text(s, x, y, z, c); }
    fn petal(&self, p: Vec2, a: f32, l: f32, c: Color) { let g = &self.g; let d = vec2(a.cos(), a.sin()) * l; let n = vec2(-d.y, d.x) * (0.15 + 0.4 * (a * 1.3).sin().abs()); g.tri(p - d, p + n, p + d, c); g.tri(p - d, p - n, p + d, mix(c, Color::new(1.0, 1.0, 1.0, c.a), 0.4)); }
    fn lotus(&self, x: f32, y: f32, w: f32, a: f32, tint: Color) {
        if w < 2.0 { return; } let g = &self.g; g.fx_star(x, y - w * 0.2, w * 1.9, alpha(hex("#ffd060"), 0.5 * a));
        for (row, n, h, sp, lo, hi) in [(0, 9, 0.62, 1.18, "#d8862a", "#ffd98a"), (1, 7, 0.60, 0.86, "#e8a03a", "#ffeab0"), (2, 5, 0.52, 0.5, "#f4b850", "#fff6d8")] { for j in 0..n { let u = j as f32 / (n as f32 - 1.0) * 2.0 - 1.0; let an = -1.5708 + u * sp; let d = vec2(an.cos(), an.sin()); let k = w * h * (1.0 - 0.12 * u * u); let o = vec2(x + u * w * 0.30, y - row as f32 * w * 0.03); let nn = vec2(-d.y, d.x) * k * 0.30; let (m, e) = (o + d * k * 0.52, o + d * k + vec2(0.0, -k * 0.06)); let (c0, c1) = (alpha(mix(hex(lo), tint, 0.12), a), alpha(mix(hex(hi), tint, 0.10), a)); g.tri(o, m + nn, m, c0); g.tri(o, m, m - nn, mix(c0, c1, 0.4)); g.tri(m + nn, e, m, c1); g.tri(m, e, m - nn, mix(c1, Color::new(1.0, 1.0, 1.0, a), 0.35)); } }
        g.ell(x, y + w * 0.02, w * 0.42, w * 0.075, 0.0, alpha(hex("#b86a20"), a));
    }
    /// rồng sét uốn từ mây xuống con cá. u: 0..1
    fn long(&self, u: f32, a: Vec2, b: Vec2, l: f32, core: Color, kc: Color) {
        let g = &self.g; let t = self.t; let at = |q: f32| { let q2 = q.max(-0.4); vec2(a.x + (b.x - a.x) * q2 + (q2 * 8.5 + 0.6).sin() * l * 2.5 * (1.0 - q2 * 0.96).max(0.0), a.y + (b.y - a.y) * q2) };
        let hd = u * u * (3.0 - 2.0 * u); let n = 34; let sp = 0.024; let w0 = l * 0.36; let pts: Vec<Vec2> = (0..=n).map(|i| at(hd * 0.97 - i as f32 * sp)).collect();
        g.fx_trail(&pts, w0 * 3.6, mix(kc, core, 0.3), kc);
        for i in (1..=n).rev() { let q = i as f32 / n as f32; let w = w0 * (1.0 - q).powf(0.65) * (0.75 + 0.35 * (q * 9.0).cos().abs() * (1.0 - q)); let p = pts[i]; let d = (pts[i - 1] - p).normalize_or_zero(); let nn = vec2(-d.y, d.x); let sd = if nn.y > 0.0 { -1.0 } else { 1.0 };
            g.circ(p.x, p.y, w * 1.12, mix(kc, BLACK, 0.45)); g.circ(p.x, p.y, w, mix(kc, core, 0.25 + 0.35 * ((i % 2) as f32))); g.circ(p.x - nn.x * sd * w * 0.35, p.y - nn.y * sd * w * 0.35, w * 0.55, core);
            if i % 2 == 0 && w > 2.0 { let o = p + nn * sd * w * 0.9; g.tri(o + d * w * 0.6, o - d * w * 0.6, o + nn * sd * w * 0.95 - d * w * 0.9, core); }
            if i == 9 || i == 19 { for s in [-1.0, 1.0] { let k = p + nn * s * w; let m = k + nn * s * w * 1.1 - d * w * 0.4; let e = m + d * w * 1.2 + nn * s * w * 0.3; g.line(k.x, k.y, m.x, m.y, w * 0.45, kc); for z in [-0.5, 0.0, 0.5] { let f = e + nn * z * w; g.line(m.x, m.y, f.x, f.y, w * 0.2, core); } } } }
        // đầu rồng
        let p = pts[0]; let d = (pts[0] - pts[2]).normalize_or_zero(); let nn = vec2(-d.y, d.x) * if d.x >= 0.0 { 1.0 } else { -1.0 }; let z = w0 * 1.5; let q = |x: f32, y: f32| p + d * x * z + nn * y * z; let dk = mix(kc, BLACK, 0.4);
        for (x, y, ln) in [(-0.2, -0.75, 1.9), (-0.45, -0.35, 1.5), (-0.5, 0.3, 1.4), (-0.3, 0.75, 1.2)] { let f = (t * 14.0 + y * 5.0).sin() * 0.25; g.tri(q(x + 0.35, y), q(x - 0.1, y + 0.3), q(x - ln, y * 1.5 + f), core); }
        g.tri(q(-0.9, -0.62), q(0.55, -0.62), q(-0.9, 0.55), kc); g.tri(q(0.55, -0.62), q(0.55, 0.30), q(-0.9, 0.55), kc); g.tri(q(0.45, -0.60), q(1.75, -0.20), q(0.45, 0.10), mix(kc, core, 0.45)); g.tri(q(1.35, -0.42), q(1.8, -0.18), q(1.3, -0.05), core); g.tri(q(0.2, 0.25), q(1.35, 0.72), q(-0.2, 0.68), mix(kc, core, 0.3)); g.tri(q(0.35, 0.10), q(1.45, 0.0), q(0.55, 0.42), hex("#2a0a14"));
        for x in [0.75, 1.05, 1.35] { g.tri(q(x, 0.0), q(x + 0.16, 0.0), q(x + 0.06, 0.26), WHITE); }
        for s in [0.0f32, 0.22] { let mut o = q(-0.15 - s, -0.6); for j in 1..=5 { let v = j as f32 / 5.0; let e = q(-0.15 - s - v * 1.25, -0.6 - (v * 2.2).sin() * 0.75); g.line(o.x, o.y, e.x, e.y, z * 0.20 * (1.15 - v), if s > 0.0 { dk } else { hex("#fff3c8") }); o = e; } }
        for s in [-0.05f32, 0.18] { let mut o = q(1.6, s); for j in 1..=7 { let v = j as f32 / 7.0; let e = q(1.6 - v * 2.6, s + (s * 4.0 + 0.5) * v + (t * 9.0 - v * 5.0).sin() * 0.25 * v); g.line(o.x, o.y, e.x, e.y, 1.6, core); o = e; } }
        let e = q(0.35, -0.32); g.circ(e.x, e.y, z * 0.17, WHITE); g.circ(e.x + d.x * 1.0, e.y, z * 0.08, hex("#c01020")); g.fx_star(e.x, e.y, z * 1.1, hex("#ff5a4a")); g.fx_star(p.x, p.y, z * 3.0, alpha(kc, 0.5));
    }
}
