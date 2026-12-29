// Ba cảnh toàn màn hình: màn mở đầu khi vào game, chuyện mở đầu cho người mới, lễ đăng cơ khi lên hạng nhất Vạn Tông Bảng.
use super::*;
use crate::da::{self, rgb, K};

#[derive(Clone, Copy, PartialEq)] pub enum Canh { /** bước sang giới mới */ Gi(usize), Dau, Mo(usize), Ngoi, /* chương, phần, câu, đang xem lại */ Tr { i: usize, phan: usize, cau: usize, lai: bool }, Vay { i: usize }, /* nhận di vật: vùng, số sao */ Dv { i: usize, s: u8 } }
/// t: đã chạy bao lâu, ra: lớn hơn 0 là đang mờ dần để vào game
pub struct Man { pub k: Canh, pub t: f32, pub ra: f32 }
const MO: [(&str, [&str; 3]); 4] = [
    ("tien", ["Vạn Tông đại lục, trăm ngàn tông môn.", "Ai cũng muốn đứng đầu một tấm bảng:", "Vạn Tông Bảng."]),
    ("hoang", ["Sư phụ của bạn cả đời chỉ nuôi cá.", "Thiên hạ cười: tông môn gì", "mà toàn vảy với vây."]),
    ("dem", ["Đêm phi thăng, người để lại", "một hồ nước, ba con cá nhỏ, và một câu:", "“Cá cũng hóa được rồng.”"]),
    ("", ["Hạng 10.000, chót bảng.", "Từ hôm nay bạn là chưởng môn.", "Hãy đặt tên cho tông môn của mình."]),
];
pub fn eo(q: f32) -> f32 { 1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(3) }
pub fn hien(t: f32, a: f32, d: f32) -> f32 { ((t - a) / d).clamp(0.0, 1.0) }

impl State {
    pub fn ten_tong(&self) -> String { if self.tong.is_empty() { "Tiểu Ngư Tông".into() } else { self.tong.clone() } }
}
impl App {
    pub fn dang_co(&mut self) { self.st.dau = 2; self.man = Some(Man { k: Canh::Ngoi, t: 0.0, ra: 0.0 }); self.panel = Panel::None; self.back.clear(); sfx("magic"); }
    /// một bước của cảnh toàn màn hình; nuốt cú chạm
    pub fn man_step(&mut self, dt: f32) {
        if self.ask.is_some() { return; } let tap = self.inp.click.take(); self.inp.down = false; let (w, h) = (self.g.lw, self.g.lh); let Some(m) = self.man.as_mut() else { return }; let cu = m.t; m.t += dt; let mut xong = false; let mut dat = false; let mut cham = None;
        if m.ra > 0.0 { m.ra += dt; if m.ra > 0.40 { xong = true; } }
        else { match m.k {
            Canh::Dau => if tap.is_some() && m.t > 0.25 { m.ra = 0.01; sfx("bloom"); },
            Canh::Mo(i) => if let Some(p) = tap {
                if i == 3 { let (y, bw) = (h - 150.0, w - 60.0); if p.y > y && p.y < y + 46.0 && p.x > 30.0 && p.x < 30.0 + bw { dat = true; } else if p.y > y + 54.0 && p.y < y + 106.0 { m.ra = 0.01; sfx("bloom"); } } else if m.t < 2.0 { m.t = 2.0; } else { m.k = Canh::Mo(i + 1); m.t = 0.0; sfx("tap"); }
            },
            Canh::Gi(_) => { for (q, n) in [(0.4, "magic"), (1.4, "rare"), (1.9, "tick"), (2.05, "tick"), (2.2, "tick"), (2.35, "bloom")] { if cu < q && m.t >= q { sfx(n); } } cham = tap; }
            Canh::Tr { .. } | Canh::Vay { .. } => { if let Canh::Vay { .. } = m.k { for (q, s) in [(0.3, "tick"), (1.25, "thunder"), (1.4, "rare"), (2.0, "bloom")] { if cu < q && m.t >= q { sfx(s); } } } cham = tap; }
            Canh::Dv { s, .. } => { for (q, n) in [(0.2, "cast"), (0.9, "rare"), (1.3, "tick"), (1.52, if s > 1 { "tick" } else { "" }), (1.74, if s > 2 { "tick" } else { "" }), (2.1, "bloom")] { if cu < q && m.t >= q && !n.is_empty() { sfx(n); } } cham = tap; }
            Canh::Ngoi => { for (q, s) in [(1.2, "thunder"), (2.6, "bloom"), (3.4, "rare"), (4.6, "win")] { if cu < q && m.t >= q { sfx(s); } } if tap.is_some() { if m.t < 5.2 { m.t = 5.2; } else if m.t > 6.2 { m.ra = 0.01; } } }
        } }
        if let Some(p) = cham { match self.man { Some(Man { k: Canh::Gi(_), .. }) => self.gi_cham(p), Some(Man { k: Canh::Vay { .. }, .. }) => self.vay_cham(p), Some(Man { k: Canh::Dv { .. }, .. }) => self.dv_cham(p), _ => self.tr_cham(p) } return; }
        if dat { let t = self.st.ten_tong(); self.ask_open(AskK::Tong, "Đặt tên tông môn".into(), t); }
        if xong { let k = self.man.take().unwrap().k; match k { Canh::Tr { i, phan, lai, .. } => self.tr_xong(i, phan, lai), Canh::Dv { .. } => { self.qua.clear(); self.back = std::mem::take(&mut self.bdu.ve); self.open(Panel::Bc); } Canh::Gi(g) => self.gi_xong(g), Canh::Vay { i } => { self.qua.clear(); if self.st.gioi() > self.st.gx as usize { self.man = Some(Man { k: Canh::Gi(self.st.gioi()), t: 0.0, ra: 0.0 }); } else if self.vay_moi { if i + 1 < crate::chuong::SO { self.ke_truyen(i + 1, 0, false); } else { self.open(Panel::Ht); } } } Canh::Mo(_) => { self.st.dau = 1; self.st.save(); self.ke_truyen(0, 0, false); } Canh::Ngoi => { self.say(format!("{} đứng đầu thiên hạ! Mỗi ngày có {} lượt thủ ngôi, giữ càng lâu danh vọng càng cao.", self.st.ten_tong(), tongbang::THU)); self.toast.1 = 6.0; self.st.save(); } _ => { if self.st.dau == 0 && self.st.tut.map_or(true, |t| t == 0) { self.man = Some(Man { k: Canh::Mo(0), t: 0.0, ra: 0.0 }); } } } }
    }
    pub fn man_draw(&self) {
        let Some(m) = &self.man else { return }; let g = &self.g; let (w, h) = (g.lw, g.lh); let t = m.t; let tt = self.t; let ra = hien(m.ra, 0.0, 0.38); let gl: f32 = if self.st.chop > 0 { 0.35 } else { 1.0 };
        // cá mạnh nhất đứng trước
        let mut ds: Vec<usize> = (0..self.st.fish.len()).collect(); ds.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap_or(std::cmp::Ordering::Equal));
        match m.k {
            Canh::Tr { i, phan, cau, .. } => self.tr_ve(i, phan, cau, t, m.ra),
            Canh::Vay { i } => self.vay_ve(i, t, m.ra), Canh::Gi(g) => self.gi_ve(g, t, m.ra),
            Canh::Dv { i, s } => self.dv_ve(i, s, t, m.ra),
            Canh::Dau => {
                let (d, r) = self.st.dem_nay(); let bg = if self.st.nhat() && self.st.bg.is_empty() { "tien" } else { self.st.bg.as_str() }; g.nen(0.0, 0.0, w, h, tt, bg, d, r); let y = h * 0.21; g.fx_star(w / 2.0, y + 26.0, 330.0, Color::new(1.0, 0.86, 0.55, 0.40 * phong::tia().a));
                for (j, &i) in ds.iter().skip(1).take(5).enumerate() { let z = j as f32; let dir = if j % 2 == 0 { 1.0 } else { -1.0 }; let u = (tt * (0.018 + 0.006 * z) + z * 0.21 + 0.1).fract(); let px = if dir > 0.0 { u * 1.4 - 0.2 } else { 1.2 - u * 1.4 }; let f = &self.st.fish[i]; g.fish(&f.k, &look(f), w * px, h * (0.42 + 0.085 * z) + (tt + z * 2.0).sin() * 9.0, 17.0 + 3.0 * z, dir, tt * 1.3 + z, 0.0, 0.86); }
                if let Some(&i) = ds.first() { let f = &self.st.fish[i]; let c = rk_color(f.rk()); let (x, yy) = (w * 0.5 + (tt * 0.5).sin() * 14.0, h * 0.60 + (tt * 1.1).sin() * 7.0); g.fx_circle(x, yy + 86.0, 150.0, 0.20, alpha(mix(c, rgb(0xffe08a), 0.4), 0.7)); g.fx_aura(x, yy, 135.0, alpha(c, 0.45), WHITE, f.rk().max(2), 1.0); let ng = !f.hh.is_empty() && f.ng == 0; g.nguoi_hoac_ca(f, x + if ng { 0.0 } else { 16.0 }, yy, if ng { 86.0 } else { 66.0 }, 1.0, tt); }
                g.nen_truoc(0.0, 0.0, w, h, tt, bg, d, r); { let den = |a: f32| Color::new(0.01, 0.07, 0.09, a); g.mo_dan(0.0, h * 0.20, den(0.50), den(0.42)); g.mo_dan(h * 0.20, h * 0.44, den(0.42), den(0.0)); g.mo_dan(h - 210.0, h, den(0.0), den(0.72)); }
                let q = eo(hien(t, 0.0, 0.5)); let dy = (1.0 - q) * -26.0; self.otxt("ĐỆ NHẤT", w / 2.0, y + dy, 40.0, w - 40.0, Color::new(1.0, 0.93, 0.72, q)); self.otxt("NGƯ TÔNG", w / 2.0, y + 58.0 + dy, 62.0, w - 30.0, Color::new(1.0, 0.80, 0.36, q)); for s in [-1.0f32, 1.0] { g.hop(w / 2.0 + s * 128.0 - 44.0, y - 20.0 + dy, 88.0, 14.0, da::GACH, rgb(0xffd98a), rgb(0xffd98a)); }
                let hang = if self.st.nhat() { "Đệ nhất thiên hạ".to_string() } else { format!("Hạng {}", tongbang::hang_chu(self.st.hang())) }; let s = format!("{} · {}", self.st.ten_tong(), hang); let tw = g.tw(&s, 14.5) + 34.0; let ry = y + 78.0; g.hop(w / 2.0 - tw / 2.0, ry, tw, 30.0, da::VIEN, alpha(rgb(0x24454d), 0.86 * q), alpha(rgb(0x0d1c20), 0.86 * q)); g.text_c(&s, w / 2.0, ry + 20.5, 14.5, alpha(INK, q));
                let n = 0.80 + 0.20 * (tt * 2.6).sin(); g.chu_noi("Chạm để vào tông môn", w / 2.0, h - 84.0, 19.0, Color::new(1.0, 0.95, 0.82, n * hien(t, 0.4, 0.4))); g.text_c(&format!("Bản {}", APP_VERSION), w / 2.0, h - 32.0, 11.0, Color::new(1.0, 1.0, 1.0, 0.45)); if ra > 0.0 { g.fx_star(w / 2.0, h * 0.55, w * 3.0 * ra, Color::new(1.0, 0.95, 0.8, 0.8 * gl)); g.rect(0.0, 0.0, w, h, Color::new(0.02, 0.08, 0.10, ra)); }
            }
            Canh::Mo(i) => {
                let (bg, l) = &MO[i]; g.nen(0.0, 0.0, w, h, tt, bg, 0.0, 0.0); let c = vec2(w / 2.0, h * 0.42); let q = eo(hien(t, 0.0, 0.8));
                match i {
                    0 => { for j in 0..14 { let a = j as f32 * 0.4488 + tt * 0.1; g.fx_beam(c, c + vec2(a.cos(), a.sin()) * h * 0.55, 20.0, Color::new(1.0, 0.86, 0.5, 0.16 * q), 1.0, 0.0); } g.fx_circle(c.x, c.y + 96.0, 190.0 * q, 0.22, alpha(rgb(0xffe08a), 0.8)); g.fx_star(c.x, c.y, 300.0, Color::new(1.0, 0.85, 0.5, 0.5 * q)); g.bt("f_tongbang", c.x, c.y + (tt * 1.4).sin() * 5.0, 210.0 * q, 1.0, 0.0); }
                    1 => { g.fx_star(c.x, c.y, 240.0, Color::new(1.0, 0.85, 0.6, 0.35 * q)); g.fx_circle(c.x, c.y + 128.0, 150.0, 0.18, alpha(rgb(0xffd0a0), 0.6)); g.quai("su", c.x + 12.0, c.y + 134.0, 1.12 + 0.08 * q, 1.0, tt, 0.0, 0.0, 0.0, Color::new(1.0, 1.0, 1.0, q)); for j in 0..7 { let a = tt * 0.35 + j as f32 * 0.8976; let (x, y) = (c.x + a.cos() * 158.0, c.y + 20.0 + a.sin() * 92.0); let k = ["bay", "vang", "koi", "bay", "xiem", "vang", "he"][j]; let f = Fish { k: k.into(), ..Default::default() }; g.fish(k, &look(&f), x, y, 15.0 + 4.0 * a.sin(), if a.sin() > 0.0 { -1.0 } else { 1.0 }, tt * 2.0 + j as f32, 0.0, 0.9 * q); } }
                    2 => { g.fx_pillar(c.x, -20.0, h * 0.86, 120.0 * q, alpha(rgb(0xbcd4ff), 0.5), WHITE); g.fx_vortex(c.x, h * 0.16, 120.0 * q, 0.4, alpha(rgb(0xd8e4ff), 0.7), WHITE, 0.6); let u = (t * 0.16).min(1.0); g.fx_star(c.x, h * (0.36 - 0.22 * u), 90.0, Color::new(1.0, 1.0, 1.0, 0.9)); for (j, k) in ["bay", "vang", "bay"].iter().enumerate() { let f = Fish { k: (*k).into(), g: Some(crate::fx::demo_gene(k, 0, "scale", "", 20.0 + j as f64 * 130.0)), ..Default::default() }; let z = j as f32 - 1.0; g.fish(k, &look(&f), c.x + z * 84.0, h * 0.60 + z.abs() * 22.0 + (tt * 1.3 + z).sin() * 5.0, 27.0, if j == 2 { -1.0 } else { 1.0 }, tt * 1.8 + z, -0.22 * if j == 2 { -1.0 } else { 1.0 }, q); } }
                    _ => { for (j, &i) in ds.iter().take(3).enumerate() { let z = j as f32; let f = &self.st.fish[i]; g.fish(&f.k, &look(f), w * (0.5 + 0.26 * (tt * 0.4 + z * 2.1).sin()), h * (0.36 + 0.09 * z) + (tt + z).sin() * 8.0, 34.0, if (tt * 0.4 + z * 2.1).cos() > 0.0 { 1.0 } else { -1.0 }, tt * 1.6 + z, 0.0, q); } }
                }
                g.nen_truoc(0.0, 0.0, w, h, tt, bg, 0.0, 0.0); let y0 = if i == 3 { h - 262.0 } else { h - 196.0 }; g.hop(16.0, y0, w - 32.0, 98.0, da::VANG, Color::new(0.10, 0.20, 0.23, 0.90), Color::new(0.03, 0.07, 0.09, 0.94)); for (j, s) in l.iter().enumerate() { let q = hien(t, 0.35 + 0.55 * j as f32, 0.45); let z = if j == 2 && i < 3 { 18.0 } else { 15.5 }; if j == 2 && i < 3 { g.chu_noi(s, w / 2.0, y0 + 80.0 - (1.0 - q) * 6.0, z + 2.0, alpha(GOLD, q)); } else { g.text_c(s, w / 2.0, y0 + 28.0 + j as f32 * 24.0 - (1.0 - q) * 6.0, z, alpha(INK, q)); } }
                if i == 3 { let y = h - 150.0; g.nut_ve(30.0, y, w - 60.0, 46.0, &format!("Tên: {}", self.st.ten_tong()), K::Xanh, false); note_btn(30.0, y, w - 60.0, 46.0, "Đặt tên tông môn", false); g.nut_ve(30.0, y + 54.0, w - 60.0, 50.0, "Vào tông môn", K::Vang, false); note_btn(30.0, y + 54.0, w - 60.0, 50.0, "Vào tông môn", false); } else { for j in 0..4 { let on = j == i; g.hop(w / 2.0 - 34.0 + j as f32 * 18.0, h - 74.0, 12.0, 12.0, da::DAY, if on { rgb(0xffe08a) } else { rgb(0x5f8a92) }, if on { rgb(0xb27a28) } else { rgb(0x2a454d) }); } g.chu_noi("Chạm để tiếp", w / 2.0, h - 34.0, 15.0, Color::new(1.0, 0.95, 0.82, (0.70 + 0.30 * (tt * 2.6).sin()) * hien(t, 1.6, 0.4))); }
                let den = (1.0 - hien(t, 0.0, 0.35)).max(ra); if den > 0.0 { g.rect(0.0, 0.0, w, h, Color::new(0.01, 0.04, 0.05, den)); }
            }
            Canh::Ngoi => {
                let c = vec2(w / 2.0, h * 0.52); g.phong(phong::VUNG + 8, 0.0, 0.0, w, h, c.y + 150.0, tt, Color::new(0.80, 0.78, 0.80, 1.0)); let toi = 0.62 * (1.0 - hien(t, 1.0, 0.9)); let q = eo(hien(t, 1.1, 0.9)); let vang = rgb(0xffd98a);
                for j in 0..18 { let a = j as f32 * 0.349 + tt * 0.09; let l = h * (0.45 + 0.20 * ((j * 7 % 5) as f32 / 4.0)); g.fx_beam(c - vec2(0.0, 60.0), c - vec2(0.0, 60.0) + vec2(a.cos(), a.sin()) * l, 16.0 + 10.0 * (j % 3) as f32, alpha(vang, 0.20 * q), 1.0, 0.0); } g.fx_star(c.x, c.y - 60.0, 400.0, alpha(vang, 0.34 * q)); g.fx_circle(c.x, c.y + 112.0, 215.0 * q, 0.22, alpha(rgb(0xffe08a), 0.95)); g.fx_circle(c.x, c.y - 60.0, 180.0 * q, 1.0, alpha(vang, 0.28));
                let z = 1.35 * (1.0 + 0.25 * (1.0 - q)); g.ell(c.x, c.y + 112.0, 110.0 * q, 14.0 * q, 0.0, Color::new(0.0, 0.0, 0.0, 0.4)); g.tranh("ngai", c.x, c.y + 112.0, z, 0.0, 1.0, Color::new(1.0, 1.0, 1.0, q));
                // ba đệ tử mạnh nhất: con đầu ngồi giữa, hai con đứng hầu
                let e = eo(hien(t, 2.4, 0.8)); if e > 0.0 { for (j, &i) in ds.iter().take(3).enumerate().rev() { let f = &self.st.fish[i]; let ng = !f.hh.is_empty() && f.ng == 0; let s = [0.0, -1.0, 1.0][j]; let x = c.x + s * (128.0 + 60.0 * (1.0 - e)); let y = if j == 0 { c.y - 8.0 } else { c.y + if ng { 44.0 } else { 58.0 } } + (tt * 1.3 + j as f32).sin() * 4.0; let sz = if j == 0 { if ng { 66.0 } else { 44.0 } } else { if ng { 56.0 } else { 34.0 } }; g.fx_star(x, y, sz * 3.0, alpha(rk_color(f.rk()), 0.40 * e)); g.nguoi_hoac_ca(f, x, y, sz * (0.6 + 0.4 * e), if j == 2 { -1.0 } else { 1.0 }, tt + j as f32); } }
                for j in 0..34 { let k = j as f32; let v = (tt * 0.10 * (0.7 + (k * 0.37).fract()) + (k * 0.618).fract()).fract(); let x = w * (k * 0.379).fract() + (tt * 0.8 + k).sin() * 16.0; let y = h * (v * 1.1 - 0.05); if j % 3 == 0 { g.fx_star(x, y, 9.0, alpha(vang, 0.9 * q)); } else { let a = tt * (1.0 + (k * 0.21).fract()) + k; let d = vec2(a.cos(), a.sin()) * 6.0; let n = vec2(-d.y, d.x) * (0.2 + 0.5 * (a * 1.3).sin().abs()); let cc = Color::new(1.0, 0.72, 0.80, 0.9 * q); let p = vec2(x, y); g.tri(p - d, p + n, p + d, cc); g.tri(p - d, p - n, p + d, Color::new(1.0, 0.86, 0.90, 0.9 * q)); } }
                g.nen_truoc(0.0, 0.0, w, h, tt, "tien", 0.0, 0.3); if toi > 0.0 { g.rect(0.0, 0.0, w, h, Color::new(0.0, 0.01, 0.03, toi)); }
                // chữ
                let k = eo(hien(t, 3.4, 0.35)); if k > 0.0 { let y = h * 0.16; g.fx_ring(w / 2.0, y - 14.0, w * 0.9, w * 0.9, vang, hien(t, 3.6, 1.0)); if k < 1.0 { g.chu_noi("ĐỆ NHẤT NGƯ TÔNG", w / 2.0, y, 41.0 * (2.4 - 1.4 * k), Color::new(1.0, 0.84, 0.42, k)); } else { self.otxt("ĐỆ NHẤT NGƯ TÔNG", w / 2.0, y, 41.0, w - 26.0, Color::new(1.0, 0.84, 0.42, 1.0)); } }
                let o = hien(t, 4.4, 0.5); g.chu_noi(&format!("{} đứng đầu vạn tông", self.st.ten_tong()), w / 2.0, h * 0.16 + 34.0, 18.0, Color::new(1.0, 0.96, 0.84, o)); let st = |k: &str| self.st.st.get(k).copied().unwrap_or(0.0); let y = h - 208.0; let p = hien(t, 5.0, 0.5); if p > 0.0 { g.hop(20.0, y, w - 40.0, 118.0, da::VANG, Color::new(0.20, 0.15, 0.06, 0.88 * p), Color::new(0.07, 0.05, 0.03, 0.92 * p)); for (j, (b, s)) in [("noan", format!("{} linh noãn đã nở", fmt_num(st("hatch")))), ("fo_cam", format!("{} viên mồi đã cho ăn", fmt_num(st("fed")))), ("f_thap", format!("{} tầng tháp, {} cửa ải đã qua", fmt_num(self.st.th as f64), fmt_num(self.st.ai as f64)))].iter().enumerate() { let yy = y + 24.0 + j as f32 * 25.0; g.bt(b, 48.0, yy, 27.0, p, 0.0); g.text(s, 68.0, yy + 5.0, 14.0, alpha(INK, p)); } g.text_c("Ở cõi trên, sư phụ chắc đang cười.", w / 2.0, y + 105.0, 13.0, alpha(GOLD, p)); }
                g.chu_noi("Chạm để tiếp tục", w / 2.0, h - 48.0, 16.0, Color::new(1.0, 0.95, 0.82, hien(t, 6.2, 0.4) * (0.7 + 0.3 * (tt * 2.6).sin()))); if t > 3.4 && t < 3.9 { g.rect(0.0, 0.0, w, h, Color::new(1.0, 0.95, 0.8, (3.9 - t) * 1.5 * gl)); } if ra > 0.0 { g.rect(0.0, 0.0, w, h, Color::new(0.02, 0.08, 0.10, ra)); }
            }
        }
    }
}
impl Gfx {
    /// đệ tử theo dáng đang hiện: người nếu đã hóa hình, cá nếu chưa
    pub fn nguoi_hoac_ca(&self, f: &Fish, x: f32, y: f32, z: f32, d: f32, t: f32) { let lk = look(f); if !f.hh.is_empty() && f.ng == 0 { self.nguoi(&f.k, &lk, &nguoi::dang(f), x, y, z, d, t * 1.3, 0.0, 1.0, 0.0); } else { self.fish(&f.k, &lk, x, y, z, d, t * 1.4, 0.0, 1.0); } }
}
