// Đệ Nhất Ngư Tông — bản Rust (macroquad), đợt 1: bể cá, cho ăn, tu luyện, cảnh giới, lưu trên máy
mod data;
mod draw;
mod game;
mod platform;

use data::*;
use draw::*;
use game::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

const GOLD: Color = Color::new(0.925, 0.84, 0.63, 1.0);
const INK: Color = Color::new(0.91, 0.88, 0.80, 1.0);
const DIM: Color = Color::new(0.65, 0.68, 0.64, 1.0);
const PANEL: Color = Color::new(0.07, 0.11, 0.12, 0.97);
const RED: Color = Color::new(1.0, 0.45, 0.4, 1.0);
const GREEN: Color = Color::new(0.5, 0.9, 0.6, 1.0);

#[derive(Clone, Copy, PartialEq)]
enum Mode { Feed, Wipe }
#[derive(Clone, Copy, PartialEq)]
enum Panel { None, Shop(u8), List, Info(u32), Help, Update }

struct Pellet { x: f32, y: f32, k: usize, t: f32, floor: bool }
struct Coin { x: f32, y: f32, v: f64, t: f32, floor: bool }
const VERSION_URL: &str = "https://raw.githubusercontent.com/bumbdt/de-nhat-ngu-tong/update/version.json";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Default)]
struct UpdInfo { name: String, apk: String, notes: String }
#[derive(Clone)]
enum Upd { Idle, Checking, Latest, CheckFailed, Avail(UpdInfo), Downloading(UpdInfo, i32), Ready(UpdInfo), Failed(UpdInfo) }

struct Pop { x: f32, y: f32, s: String, c: Color, t: f32 }
struct Bub { x: f32, y: f32, r: f32 }

/// Trạng thái chạm/chuột của khung hình
#[derive(Default)]
struct Input {
    pos: Vec2,       // vị trí logic
    down: bool,
    pressed: bool,
    start: Vec2,
    moved: f32,
    click: Option<Vec2>,
    drag_dy: f32,
}

fn button(g: &Gfx, inp: &Input, x: f32, y: f32, w: f32, h: f32, label: &str, on: bool, hi: bool) -> bool {
    let hover = inp.down && inp.pos.x >= x && inp.pos.x <= x + w && inp.pos.y >= y && inp.pos.y <= y + h && inp.moved < 12.0;
    let bg = if !on { Color::new(0.2, 0.22, 0.22, 0.9) } else if hi { Color::new(0.55, 0.42, 0.18, 1.0) } else { Color::new(0.16, 0.30, 0.31, 1.0) };
    let bg = if hover && on { mix(bg, WHITE, 0.15) } else { bg };
    g.rrect(x, y, w, h, 9.0, bg);
    g.rrect(x + 1.0, y + 1.0, w - 2.0, h * 0.45, 8.0, Color::new(1.0, 1.0, 1.0, 0.05));
    let size = if h < 36.0 { 13.0 } else { 15.0 };
    let lines = g.wrap(label, size, w - 10.0);
    let total = lines.len() as f32 * size * 1.25;
    for (i, l) in lines.iter().enumerate() {
        g.text_c(l, x + w / 2.0, y + (h - total) / 2.0 + size * 0.95 + i as f32 * size * 1.25, size, if on { INK } else { DIM });
    }
    on && inp.click.map_or(false, |c| c.x >= x && c.x <= x + w && c.y >= y && c.y <= y + h)
}

fn bar(g: &Gfx, x: f32, y: f32, w: f32, label: &str, v: f32, c: Color, note: &str) {
    g.text(label, x, y + 13.0, 14.0, INK);
    let bx = x + 92.0; let bw = w - 92.0;
    g.rrect(bx, y + 2.0, bw, 14.0, 7.0, Color::new(0.0, 0.0, 0.0, 0.45));
    g.rrect(bx, y + 2.0, (bw * v.clamp(0.0, 1.0)).max(8.0), 14.0, 7.0, c);
    if !note.is_empty() { g.text(note, bx, y + 33.0, 12.5, DIM); }
}

struct App {
    g: Gfx,
    st: State,
    inp: Input,
    mode: Mode,
    panel: Panel,
    scroll: f32,
    content_h: f32,
    food: Vec<Pellet>,
    coins: Vec<Coin>,
    pops: Vec<Pop>,
    bubs: Vec<Bub>,
    toast: (String, f32),
    t: f32,
    sec: f32,
    dirt_t: f32,
    save_t: f32,
    sell_confirm: Option<(u32, f32)>,
    upd: Upd,
    upd_t: f32,
    upd_manual: bool,
}

impl App {
    fn tank(&self) -> Rect { Rect::new(0.0, 56.0, self.g.lw, self.g.lh - 56.0 - 124.0) }
    fn say(&mut self, s: impl Into<String>) { self.toast = (s.into(), 3.2); }
    fn fish_pos(&self, f: &Fish) -> Vec2 { let r = self.tank(); vec2(r.x + f.x * r.w, r.y + f.y * r.h) }
    fn fsize(&self, f: &Fish) -> f32 { f.size() * 1.25 * (self.g.lw.min(self.tank().h * 0.95) / 420.0).clamp(0.85, 1.4) }
    fn find(&self, id: u32) -> Option<usize> { self.st.fish.iter().position(|f| f.id == id) }

    fn read_input(&mut self) {
        let (mx, my) = mouse_position();
        let p = vec2(mx, my) / self.g.s;
        let down = is_mouse_button_down(MouseButton::Left);
        self.inp.click = None;
        self.inp.pressed = is_mouse_button_pressed(MouseButton::Left);
        self.inp.drag_dy = 0.0;
        if self.inp.pressed { self.inp.start = p; self.inp.moved = 0.0; }
        if down && !self.inp.pressed { self.inp.drag_dy = p.y - self.inp.pos.y; self.inp.moved = self.inp.moved.max(p.distance(self.inp.start)); }
        if is_mouse_button_released(MouseButton::Left) && self.inp.moved < 12.0 { self.inp.click = Some(p); }
        self.inp.pos = p;
        self.inp.down = down;
        if self.inp.click.is_some() && std::env::var("NGU_DEBUG").is_ok() { eprintln!("click {:?} panel_before", self.inp.click); }
    }

    // ---------------- logic ----------------
    fn update(&mut self, dt: f32) {
        self.t += dt;
        let tank = self.tank();
        let dirty = self.st.dirt.len();
        // đói, buồn, bệnh
        let mut msgs: Vec<String> = vec![];
        for f in self.st.fish.iter_mut() {
            f.hg = (f.hg - dt / 40.0).max(0.0);
            f.joy = (f.joy - dt * 0.7 / 60.0 * if dirty > 5 { 2.5 } else { 1.0 }).max(0.0);
            if f.hg < 10.0 { f.joy = (f.joy - dt / 60.0).max(0.0); }
            f.happy = (f.happy - dt).max(0.0);
            if f.ill > 0 {
                let el = now() - f.ill_t;
                let heal = match f.ill { 1 => el > 180.0 && f.hg < 70.0, 2 => el > 120.0 && dirty < 3, _ => el > 600.0 };
                if heal { f.ill = 0; msgs.push(format!("{} đã tự khỏi bệnh.", f.name)); }
            }
        }
        // tu luyện mỗi giây
        self.sec += dt;
        while self.sec >= 1.0 {
            self.sec -= 1.0;
            for i in 0..self.st.fish.len() {
                let r = self.st.fish[i].exp_rate();
                if let Some(m) = State::add_exp(&mut self.st.fish[i], r) { msgs.push(m); }
            }
        }
        // bẩn và nấm
        self.dirt_t -= dt;
        if self.dirt_t <= 0.0 {
            self.dirt_t = gen_range(25.0, 40.0);
            self.st.add_dirt();
            if self.st.dirt.len() >= 8 {
                let small: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].lv < 10 && self.st.fish[i].ill == 0).collect();
                if !small.is_empty() && gen_range(0.0, 1.0) < 0.3 {
                    let i = small[gen_range(0, small.len())];
                    let f = &mut self.st.fish[i]; f.ill = 2; f.ill_t = now();
                    msgs.push(format!("{} bị nấm da vì nước bẩn. Lau bể đi!", f.name));
                }
            }
        }
        // bơi
        let food = &mut self.food;
        let mut eaten: Vec<(usize, usize)> = vec![];
        let scale = 1.25 * (self.g.lw.min(tank.h * 0.95) / 420.0).clamp(0.85, 1.4);
        for (fi, f) in self.st.fish.iter_mut().enumerate() {
            let p = vec2(tank.x + f.x * tank.w, tank.y + f.y * tank.h);
            let size = f.size() * scale;
            let mut target = None;
            if f.hg < 100.0 || (f.lv < 10 && f.hg < 115.0) {
                let mut best = f32::MAX;
                for (pi, pl) in food.iter().enumerate() {
                    if !f.can_eat(pl.k) { continue; }
                    let d = p.distance(vec2(pl.x, pl.y));
                    if d < best { best = d; target = Some(pi); }
                }
            }
            let (goal, speed) = if let Some(pi) = target {
                (vec2(food[pi].x, food[pi].y) - vec2(f.face * size * 1.1, 0.0), 95.0)
            } else {
                f.wt -= dt;
                if f.wt <= 0.0 {
                    f.wt = gen_range(3.0, 7.0);
                    f.tx = gen_range(0.08, 0.92);
                    f.ty = if f.ill > 0 { gen_range(0.68, 0.84) } else { gen_range(0.12, 0.8) };
                }
                (vec2(tank.x + f.tx * tank.w, tank.y + f.ty * tank.h), if f.ill > 0 { 14.0 } else { 32.0 + SP[f.k].s * 0.4 })
            };
            let d = goal - p;
            let want = if d.length() > 4.0 { d.normalize() * speed.min(d.length() * 2.0) } else { Vec2::ZERO };
            let k = (dt * 2.2).min(1.0);
            f.vx += (want.x - f.vx) * k;
            f.vy += (want.y - f.vy) * k;
            let mut np = p + vec2(f.vx, f.vy) * dt;
            np.x = np.x.clamp(tank.x + tank.w * 0.05, tank.x + tank.w * 0.95);
            np.y = np.y.clamp(tank.y + tank.h * 0.08, tank.y + tank.h * 0.86);
            f.x = (np.x - tank.x) / tank.w;
            f.y = (np.y - tank.y) / tank.h;
            if f.vx > 6.0 { f.face = 1.0 } else if f.vx < -6.0 { f.face = -1.0 }
            f.ph += dt * (1.0 + vec2(f.vx, f.vy).length() / 40.0);
            // ăn
            if let Some(pi) = target {
                let head = np + vec2(f.face * size * 1.1, 0.0);
                if head.distance(vec2(food[pi].x, food[pi].y)) < size * 0.55 + 8.0 && !eaten.iter().any(|e| e.1 == pi) { eaten.push((fi, pi)); }
            }
        }
        eaten.sort_by(|a, b| b.1.cmp(&a.1));
        for (fi, pi) in eaten {
            let k = self.food[pi].k;
            let (px, py) = (self.food[pi].x, self.food[pi].y);
            self.food.remove(pi);
            let f = &mut self.st.fish[fi];
            let d = f.tier().saturating_sub(FO[k].t).min(3);
            let q = &FO[k];
            let no = q.no * [1.0, 0.6, 0.35, 0.2][d];
            let gr = q.gr * [1.0, 0.35, 0.1, 0.04][d] * (1.0 + 0.6 * q.t as f32);
            let vui = q.vui * if d > 0 { 0.4 } else { 1.0 };
            let over = f.hg > 100.0;
            f.hg = (f.hg + no).min(130.0);
            f.joy = (f.joy + vui).min(100.0);
            f.happy = 1.5;
            let xp = gr as f64 * f.need() * 0.025;
            if let Some(m) = State::add_exp(f, xp) { msgs.push(m); }
            if over && f.lv < 10 && f.ill == 0 && gen_range(0.0, 1.0) < 0.3 { f.ill = 1; f.ill_t = now(); msgs.push(format!("{} bị đầy bụng vì ăn quá no.", f.name)); }
            self.st.fed += 1;
            self.pops.push(Pop { x: px, y: py - 10.0, s: format!("No +{}", no.round()), c: hex("#ffd9a0"), t: 1.0 });
        }
        // mồi chìm
        let fy = tank.y + tank.h * 0.9;
        for p in self.food.iter_mut() {
            if !p.floor { p.y += 38.0 * dt; p.x += (self.t * 2.0 + p.t).sin() * 8.0 * dt; if p.y >= fy { p.y = fy; p.floor = true; p.t = 0.0; } } else { p.t += dt; }
        }
        let before = self.food.len();
        self.food.retain(|p| !(p.floor && p.t > 18.0));
        if self.food.len() < before && gen_range(0.0, 1.0) < 0.5 { self.st.add_dirt(); }
        // linh thạch
        for i in 0..self.st.fish.len() {
            let (drop, v, pos) = {
                let f = &mut self.st.fish[i];
                if f.hg >= 25.0 && f.ill == 0 { f.coin_t -= dt; }
                if f.coin_t <= 0.0 {
                    f.coin_t = gen_range(18.0, 30.0);
                    let v = (SP[f.k].v * (1.0 + 0.3 * f.cg as f64) * [0.5, 0.8, 1.0][f.stage()]).round().max(1.0);
                    (true, v, vec2(tank.x + f.x * tank.w, tank.y + f.y * tank.h))
                } else { (false, 0.0, Vec2::ZERO) }
            };
            if drop && self.coins.len() < 40 { self.coins.push(Coin { x: pos.x, y: pos.y, v, t: 0.0, floor: false }); }
        }
        let mut auto = 0.0;
        for c in self.coins.iter_mut() {
            if !c.floor { c.y += 30.0 * dt; if c.y >= fy - 4.0 { c.y = fy - 4.0; c.floor = true; } }
            c.t += dt;
            if c.t > 40.0 { auto += c.v; }
        }
        if auto > 0.0 { self.st.xu += auto; self.coins.retain(|c| c.t <= 40.0); }
        // bọt
        if gen_range(0.0, 1.0) < dt * 2.5 { self.bubs.push(Bub { x: tank.x + tank.w * gen_range(0.75, 0.8), y: tank.y + tank.h * 0.88, r: gen_range(1.5, 4.0) }); }
        for b in self.bubs.iter_mut() { b.y -= (25.0 + b.r * 8.0) * dt; b.x += (self.t * 3.0 + b.r).sin() * 6.0 * dt; }
        self.bubs.retain(|b| b.y > tank.y + 4.0);
        for p in self.pops.iter_mut() { p.t -= dt / 1.3; p.y -= 26.0 * dt; }
        self.pops.retain(|p| p.t > 0.0);
        self.toast.1 -= dt;
        if let Some((_, t)) = self.sell_confirm.as_mut() { *t -= dt; if *t <= 0.0 { self.sell_confirm = None; } }
        // nhiệm vụ
        if let Some(gl) = GOALS.get(self.st.goal) {
            if self.st.goal_val(self.st.goal) >= gl.target {
                self.st.xu += gl.reward;
                self.st.goal += 1;
                msgs.push(format!("Xong nhiệm vụ, thưởng {} hạ thạch!", fmt_num(gl.reward)));
                self.st.save();
            }
        }
        if let Some(m) = msgs.pop() { self.say(m); }
        self.save_t -= dt;
        if self.save_t <= 0.0 { self.save_t = 6.0; self.st.save(); }
        self.update_check(dt);
    }

    fn start_check(&mut self, manual: bool) {
        platform::check_update(VERSION_URL);
        self.upd = Upd::Checking;
        self.upd_manual = manual;
        self.upd_t = 0.5;
    }

    fn start_download(&mut self, info: UpdInfo) {
        self.st.save();
        if platform::download(&info.apk, &format!("DeNhatNguTong-{}.apk", info.name)) {
            self.upd = Upd::Downloading(info, 0);
        } else {
            self.upd = Upd::Failed(info);
        }
        self.upd_t = 0.5;
    }

    fn update_check(&mut self, dt: f32) {
        self.upd_t -= dt;
        if self.upd_t > 0.0 { return; }
        self.upd_t = 0.5;
        match self.upd.clone() {
            Upd::Idle => self.start_check(false),
            Upd::Checking => match platform::check_state() {
                2 => {
                    let v: serde_json::Value = serde_json::from_str(&platform::version_text()).unwrap_or_default();
                    let code = v["code"].as_i64().unwrap_or(0) as i32;
                    if code > platform::version_code() && v["apk"].is_string() {
                        let info = UpdInfo { name: v["name"].as_str().unwrap_or("?").into(), apk: v["apk"].as_str().unwrap_or("").into(), notes: v["notes"].as_str().unwrap_or("").into() };
                        self.say(format!("Có bản mới {}! Bấm nút Cập nhật ở đầu bể.", info.name));
                        self.upd = Upd::Avail(info);
                    } else {
                        if self.upd_manual { self.say(format!("Bạn đang dùng bản mới nhất ({}).", APP_VERSION)); }
                        self.upd = Upd::Latest;
                    }
                }
                3 => {
                    if self.upd_manual { self.say("Không kiểm tra được bản mới. Kiểm tra kết nối mạng rồi thử lại."); }
                    self.upd = Upd::CheckFailed;
                }
                _ => {}
            },
            Upd::Downloading(info, _) => {
                let p = platform::download_progress();
                if p == 200 {
                    self.st.save();
                    if platform::install() { self.upd = Upd::Ready(info); self.panel = Panel::Update; } else { self.upd = Upd::Failed(info); }
                } else if p == -2 || p == -1 {
                    self.upd = Upd::Failed(info);
                } else {
                    self.upd = Upd::Downloading(info, p);
                }
            }
            _ => {}
        }
    }

    fn tank_input(&mut self) {
        let tank = self.tank();
        match self.mode {
            Mode::Wipe => if self.inp.down && tank.contains(self.inp.pos) {
                let p = self.inp.pos;
                let before = self.st.dirt.len();
                self.st.dirt.retain(|d| vec2(tank.x + d.0 * tank.w, tank.y + d.1 * tank.h).distance(p) > 30.0);
                let n = before - self.st.dirt.len();
                if n > 0 {
                    self.st.wiped += n as u32;
                    for f in self.st.fish.iter_mut() { f.joy = (f.joy + 2.0 * n as f32).min(100.0); }
                    self.pops.push(Pop { x: p.x, y: p.y - 14.0, s: "Sạch!".into(), c: hex("#bff6ff"), t: 1.0 });
                    if self.st.dirt.is_empty() { self.say("Bể sạch bong, cả đàn vui hẳn lên."); }
                }
            },
            Mode::Feed => if let Some(c) = self.inp.click {
                if !tank.contains(c) { return; }
                if matches!(self.upd, Upd::Avail(_)) && c.y < 102.0 && (c.x - self.g.lw / 2.0).abs() < 150.0 { return; }
                // nhặt linh thạch
                if let Some(i) = self.coins.iter().position(|k| vec2(k.x, k.y).distance(c) < 26.0) {
                    let mut got = 0.0; let mut n = 0;
                    self.coins.retain(|k| { if vec2(k.x, k.y).distance(c) < 40.0 { got += k.v; n += 1; false } else { true } });
                    let _ = i;
                    self.st.xu += got; self.st.coins += n;
                    self.pops.push(Pop { x: c.x, y: c.y - 12.0, s: format!("+{}", fmt_num(got)), c: hex("#a8f0d0"), t: 1.0 });
                    return;
                }
                // chạm cá
                let mut hit = None;
                for f in self.st.fish.iter() {
                    let p = self.fish_pos(f); let s = self.fsize(f);
                    if (c.x - p.x).abs() < s * 1.3 && (c.y - p.y).abs() < s * 0.8 { hit = Some(f.id); }
                }
                if let Some(id) = hit { self.panel = Panel::Info(id); self.scroll = 0.0; self.inp.click = None; return; }
                // thả mồi
                let k = self.st.food;
                if self.st.xu < FO[k].c { self.say(format!("Không đủ hạ thạch mua {}.", FO[k].n)); return; }
                if self.st.max_tier() < FO[k].t { self.st.food = 0; return; }
                if self.food.len() >= 30 { return; }
                self.st.xu -= FO[k].c;
                self.food.push(Pellet { x: c.x, y: c.y.min(tank.y + tank.h * 0.85), k, t: gen_range(0.0, 6.0), floor: false });
            },
        }
    }

    // ---------------- vẽ ----------------
    fn render(&mut self) {
        clear_background(hex("#081a1e"));
        let g = &self.g;
        let tank = self.tank();
        g.scene(tank.x, tank.y, tank.w, tank.h, self.t);
        // vết bẩn
        for (i, d) in self.st.dirt.iter().enumerate() {
            let (x, y) = (tank.x + d.0 * tank.w, tank.y + d.1 * tank.h);
            for j in 0..5 {
                let a = (i * 7 + j) as f32 * 1.7;
                g.ell(x + a.cos() * 9.0, y + a.sin() * 6.0, 11.0 - j as f32, 8.0 - j as f32 * 0.8, a, Color::new(0.32, 0.36, 0.18, 0.28));
            }
        }
        // mồi
        for p in &self.food {
            let c = hex(FO[p.k].m);
            g.circ(p.x, p.y, 4.2, mix(c, BLACK, 0.3));
            g.circ(p.x - 0.8, p.y - 0.8, 3.2, c);
            if FO[p.k].t > 0 { g.ring(p.x, p.y, 6.5 + (self.t * 4.0).sin(), 1.0, alpha(c, 0.5)); }
        }
        // cá
        let mut order: Vec<usize> = (0..self.st.fish.len()).collect();
        order.sort_by(|a, b| self.st.fish[*a].size().partial_cmp(&self.st.fish[*b].size()).unwrap());
        for &i in &order {
            let f = &self.st.fish[i];
            let p = self.fish_pos(f);
            let s = self.fsize(f);
            let tilt = (f.vy.atan2(f.vx.abs().max(1.0))).clamp(-0.45, 0.45) * f.face;
            if f.cg > 0 {
                let r = s * 1.6 + (self.t * 2.0 + i as f32).sin() * 3.0;
                g.circ(p.x, p.y, r, Color::new(0.9, 0.85, 0.55, 0.04 + 0.01 * f.cg.min(10) as f32));
            }
            g.fish(f.k, p.x, p.y, s, f.face, f.ph, tilt, if f.ill > 0 { 0.75 } else { 1.0 });
            // ký hiệu trên đầu
            let tag: Option<(&str, Color)> = if f.ill > 0 { Some(("Bệnh", RED)) } else if f.hg < 25.0 { Some(("Đói", hex("#ffb060"))) } else if f.full9() && f.cg < CG_MAX { Some(("Đột phá", GOLD)) } else { None };
            if let Some((t, c)) = tag {
                let w = g.tw(t, 11.0) + 12.0;
                let y = p.y - s * 1.05 - 18.0;
                g.rrect(p.x - w / 2.0, y, w, 17.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.55));
                g.text_c(t, p.x, y + 12.5, 11.0, c);
            }
            if f.happy > 0.0 {
                let a = (f.happy / 1.5).min(1.0);
                let y = p.y - s * 1.1 - (1.5 - f.happy.min(1.5)) * 14.0;
                g.circ(p.x - 3.0, y, 3.5, Color::new(1.0, 0.45, 0.6, a));
                g.circ(p.x + 3.0, y, 3.5, Color::new(1.0, 0.45, 0.6, a));
                g.tri(vec2(p.x - 6.4, y + 1.0), vec2(p.x + 6.4, y + 1.0), vec2(p.x, y + 8.0), Color::new(1.0, 0.45, 0.6, a));
            }
        }
        // linh thạch rơi
        for c in &self.coins {
            let a = if c.t > 34.0 { (40.0 - c.t) / 6.0 } else { 1.0 };
            g.circ(c.x, c.y, 11.0, Color::new(0.6, 1.0, 0.85, 0.12 * a));
            g.gem(c.x, c.y + (self.t * 3.0 + c.x).sin() * 1.5, 7.5, a);
        }
        for b in &self.bubs { g.ring(b.x, b.y, b.r, 1.0, Color::new(0.85, 1.0, 1.0, 0.5)); }
        for p in &self.pops { let w = g.tw(&p.s, 14.0); g.text(&p.s, p.x - w / 2.0, p.y, 14.0, alpha(p.c, p.t.min(1.0))); }
        if self.mode == Mode::Wipe {
            g.rline(tank.x + 2.0, tank.y + 2.0, tank.w - 4.0, tank.h - 4.0, 2.0, Color::new(0.75, 0.95, 1.0, 0.35));
            if self.inp.down && tank.contains(self.inp.pos) { g.circ(self.inp.pos.x, self.inp.pos.y, 26.0, Color::new(1.0, 1.0, 1.0, 0.12)); }
        }
        let before = self.panel;
        self.hud();
        self.toolbar();
        if let Upd::Avail(info) = &self.upd {
            let g = &self.g;
            let lab = format!("Có bản mới {} · Cập nhật", info.name);
            let w = g.tw(&lab, 13.0) + 40.0;
            if button(g, &self.inp, g.lw / 2.0 - w / 2.0, 64.0, w, 34.0, &lab, true, true) && self.panel == Panel::None { self.panel = Panel::Update; self.scroll = 0.0; }
        }
        // cú chạm vừa mở bảng thì không dùng tiếp trong bảng (tránh bảng tự đóng ngay)
        if before == Panel::None && self.panel != Panel::None { self.inp.click = None; }
        if self.panel != Panel::None { self.draw_panel(); }
        let g = &self.g;
        if self.toast.1 > 0.0 {
            let a = self.toast.1.min(0.4) / 0.4;
            let lines = g.wrap(&self.toast.0, 14.0, g.lw - 70.0);
            let h = lines.len() as f32 * 19.0 + 14.0;
            let w = lines.iter().map(|l| g.tw(l, 14.0)).fold(0.0, f32::max) + 28.0;
            let y = g.lh - 140.0 - h;
            g.rrect(g.lw / 2.0 - w / 2.0, y, w, h, 12.0, Color::new(0.04, 0.07, 0.08, 0.92 * a));
            for (i, l) in lines.iter().enumerate() { g.text_c(l, g.lw / 2.0, y + 21.0 + i as f32 * 19.0, 14.0, alpha(INK, a)); }
        }
    }

    fn hud(&mut self) {
        let g = &self.g;
        g.rect(0.0, 0.0, g.lw, 56.0, Color::new(0.04, 0.09, 0.10, 1.0));
        g.rect(0.0, 55.0, g.lw, 1.0, alpha(GOLD, 0.35));
        let xs = fmt_num(self.st.xu);
        g.gem(22.0, 20.0, 8.0, 1.0);
        g.text(&xs, 36.0, 26.0, 18.0, INK);
        g.text("hạ thạch", 42.0 + g.tw(&xs, 18.0), 26.0, 12.5, DIM);
        let gl = match GOALS.get(self.st.goal) {
            Some(q) => format!("Nhiệm vụ: {} ({}/{}) +{}", q.text, self.st.goal_val(self.st.goal).min(q.target), q.target, fmt_num(q.reward)),
            None => "Bạn đã làm xong mọi nhiệm vụ của đợt này".into(),
        };
        let gl = if g.tw(&gl, 12.5) > g.lw - 24.0 { g.wrap(&gl, 12.5, g.lw - 24.0)[0].clone() + "…" } else { gl };
        g.text(&gl, 12.0, 47.0, 12.5, DIM);
        if button(g, &self.inp, g.lw - 48.0, 5.0, 40.0, 30.0, "?", true, false) { self.panel = Panel::Help; self.scroll = 0.0; }
    }

    fn toolbar(&mut self) {
        let g = &self.g;
        let y0 = g.lh - 124.0;
        g.rect(0.0, y0, g.lw, 124.0, Color::new(0.04, 0.09, 0.10, 1.0));
        g.rect(0.0, y0, g.lw, 1.0, alpha(GOLD, 0.35));
        let k = self.st.food;
        let chip = format!("Mồi: {} ({} hạ thạch/viên)  ›", FO[k].n, fmt_num(FO[k].c));
        let mut open_food = false;
        if button(g, &self.inp, 10.0, y0 + 8.0, g.lw * 0.58, 36.0, &chip, true, false) { open_food = true; }
        let hint = match self.mode { Mode::Feed => "Chạm bể: thả mồi, nhặt linh thạch, xem cá", Mode::Wipe => "Kéo ngón tay qua vết bẩn để lau" };
        let lines = g.wrap(hint, 11.5, g.lw * 0.38 - 16.0);
        for (i, l) in lines.iter().enumerate() { g.text(l, g.lw * 0.58 + 18.0, y0 + 22.0 + i as f32 * 14.0, 11.5, DIM); }
        let bw = (g.lw - 50.0) / 4.0;
        let by = y0 + 54.0;
        let labels = ["Cho ăn", "Lau bể", "Cửa hàng", "Đàn cá"];
        let mut act = None;
        for (i, l) in labels.iter().enumerate() {
            let hi = (i == 0 && self.mode == Mode::Feed) || (i == 1 && self.mode == Mode::Wipe);
            let lab = if i == 3 { format!("{} {}/{}", l, self.st.fish.len(), self.st.cap) } else if i == 1 && !self.st.dirt.is_empty() { format!("{} ({})", l, self.st.dirt.len()) } else { l.to_string() };
            if button(g, &self.inp, 10.0 + i as f32 * (bw + 10.0), by, bw, 58.0, &lab, true, hi) { act = Some(i); }
        }
        if open_food { self.panel = Panel::Shop(1); self.scroll = 0.0; }
        match act {
            Some(0) => self.mode = Mode::Feed,
            Some(1) => self.mode = Mode::Wipe,
            Some(2) => { self.panel = Panel::Shop(0); self.scroll = 0.0; }
            Some(3) => { self.panel = Panel::List; self.scroll = 0.0; }
            _ => {}
        }
    }

    fn draw_panel(&mut self) {
        let (lw, lh) = (self.g.lw, self.g.lh);
        self.g.rect(0.0, 0.0, lw, lh, Color::new(0.0, 0.0, 0.0, 0.55));
        let (px, py, pw, ph) = (10.0, 50.0, lw - 20.0, lh - 64.0);
        self.g.rrect(px, py, pw, ph, 16.0, PANEL);
        self.g.rrect(px, py, pw, 50.0, 16.0, Color::new(0.11, 0.17, 0.18, 1.0));
        let title = match self.panel {
            Panel::Shop(_) => "Thương hội".to_string(),
            Panel::List => format!("Đàn cá ({}/{})", self.st.fish.len(), self.st.cap),
            Panel::Info(id) => self.find(id).map(|i| self.st.fish[i].name.clone()).unwrap_or_default(),
            Panel::Help => "Cách chơi".into(),
            Panel::Update => "Cập nhật".into(),
            Panel::None => String::new(),
        };
        self.g.title_text(&title, px + 16.0, py + 33.0, 20.0, GOLD);
        let mut close = button(&self.g, &self.inp, px + pw - 84.0, py + 9.0, 74.0, 32.0, "Đóng", true, false);
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back) { close = true; }
        // nội dung cuộn
        let mut cy = py + 60.0;
        if let Panel::Shop(tab) = self.panel {
            let tw = (pw - 20.0 - 18.0) / 4.0;
            for (i, l) in ["Cá", "Mồi", "Thuốc", "Bể"].iter().enumerate() {
                if button(&self.g, &self.inp, px + 10.0 + i as f32 * (tw + 6.0), cy, tw, 34.0, l, true, i as u8 == tab) { self.panel = Panel::Shop(i as u8); self.scroll = 0.0; }
            }
            cy += 44.0;
        }
        let area = Rect::new(px, cy, pw, py + ph - cy - 10.0);
        if self.inp.down && area.contains(self.inp.start) && self.inp.moved >= 12.0 { self.scroll -= self.inp.drag_dy; }
        self.scroll = self.scroll.clamp(0.0, (self.content_h - area.h).max(0.0));
        let s = self.g.s;
        unsafe { get_internal_gl().quad_gl.scissor(Some(((area.x * s) as i32, (area.y * s) as i32, (area.w * s) as i32, (area.h * s) as i32))); }
        // chạm ngoài vùng cuộn không tính
        let saved_click = self.inp.click;
        if let Some(c) = self.inp.click { if !area.contains(c) { self.inp.click = None; } }
        let y = area.y - self.scroll + 4.0;
        let x = px + 14.0; let w = pw - 28.0;
        let h = match self.panel {
            Panel::Shop(t) => self.shop(t, x, y, w),
            Panel::List => self.list(x, y, w),
            Panel::Info(id) => self.info(id, x, y, w),
            Panel::Help => self.help(x, y, w),
            Panel::Update => self.update_panel(x, y, w),
            Panel::None => 0.0,
        };
        self.content_h = h + 16.0;
        self.inp.click = saved_click;
        unsafe { get_internal_gl().quad_gl.scissor(None); }
        if self.content_h > area.h {
            let r = area.h / self.content_h;
            self.g.rrect(px + pw - 6.0, area.y + self.scroll / self.content_h * area.h, 3.0, area.h * r, 1.5, alpha(GOLD, 0.4));
        }
        if close { self.panel = Panel::None; }
        // chạm ra ngoài khung thì đóng
        if let Some(c) = self.inp.click { if !Rect::new(px, py, pw, ph).contains(c) { self.panel = Panel::None; } }
    }

    fn shop(&mut self, tab: u8, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        match tab {
            0 => {
                let full = self.st.fish.len() >= self.st.cap;
                let ml = self.st.max_lv();
                for k in 0..SP.len() {
                    let sp = &SP[k];
                    self.g.rrect(x, y, w, 70.0, 10.0, Color::new(1.0, 1.0, 1.0, 0.04));
                    self.g.fish(k, x + 42.0, y + 36.0, sp.s * 0.55, 1.0, self.t + k as f32, 0.0, if ml >= sp.lv { 1.0 } else { 0.35 });
                    self.g.text(sp.n, x + 86.0, y + 27.0, 16.0, INK);
                    let d = if ml >= sp.lv { format!("Nhả {} hạ thạch mỗi lần", fmt_num(sp.v)) } else { format!("Cần có cá cấp {}", sp.lv) };
                    self.g.text(&d, x + 86.0, y + 49.0, 12.5, DIM);
                    let lab = if full { "Bể đầy".to_string() } else { fmt_num(sp.c) };
                    let ok = !full && ml >= sp.lv && self.st.xu >= sp.c;
                    if button(&self.g, &self.inp, x + w - 96.0, y + 17.0, 88.0, 36.0, &lab, ok, false) {
                        self.st.xu -= sp.c;
                        let i = self.st.add_fish(k);
                        let n = self.st.fish[i].name.clone();
                        self.say(format!("Mua {} về bể, đặt tên {}.", sp.n, n));
                        self.st.save();
                    }
                    y += 78.0;
                }
            }
            1 => {
                let mt = self.st.max_tier();
                y += self.g.para("Mồi đúng giai đoạn giúp cá lớn nhanh. Cá không ăn mồi cao hơn giai đoạn của mình, và chỉ ăn mồi kém hai bậc khi quá đói.", x, y, 12.5, w, DIM) + 8.0;
                for k in 0..FO.len() {
                    let q = &FO[k];
                    if k > 0 && FO[k - 1].t != q.t || k == 0 {
                        self.g.text(&format!("Giai đoạn {}", TN[q.t]), x, y + 18.0, 15.0, GOLD);
                        if q.t > mt { self.g.text(&format!("Mở khi có cá cấp {}", TL5[q.t]), x + 150.0, y + 18.0, 12.5, DIM); }
                        y += 28.0;
                    }
                    self.g.rrect(x, y, w, 50.0, 10.0, Color::new(1.0, 1.0, 1.0, 0.04));
                    self.g.circ(x + 22.0, y + 25.0, 8.0, hex(q.m));
                    self.g.text(q.n, x + 42.0, y + 21.0, 15.0, if q.t <= mt { INK } else { DIM });
                    self.g.text(&format!("No +{}  Lớn +{}  Vui +{}  · {} hạ thạch", q.no, q.gr, q.vui, fmt_num(q.c)), x + 42.0, y + 40.0, 11.5, DIM);
                    let cur = self.st.food == k;
                    if button(&self.g, &self.inp, x + w - 86.0, y + 9.0, 78.0, 32.0, if cur { "Đang dùng" } else { "Chọn" }, q.t <= mt && !cur, cur) {
                        self.st.food = k; self.mode = Mode::Feed;
                        self.say(format!("Đã chọn {}. Chạm vào bể để thả.", q.n));
                        self.panel = Panel::None;
                    }
                    y += 56.0;
                }
            }
            2 => {
                for n in 0..MED.len() {
                    let m = MED[n];
                    self.g.rrect(x, y, w, 76.0, 10.0, Color::new(1.0, 1.0, 1.0, 0.04));
                    self.g.text(&format!("{}  (có {})", m.0, self.st.med[n]), x + 12.0, y + 24.0, 15.0, INK);
                    for (i, l) in self.g.wrap(m.2, 12.0, w - 120.0).iter().enumerate() { self.g.text(l, x + 12.0, y + 44.0 + i as f32 * 15.0, 12.0, DIM); }
                    if button(&self.g, &self.inp, x + w - 96.0, y + 20.0, 88.0, 36.0, &fmt_num(m.1), self.st.xu >= m.1, false) {
                        self.st.xu -= m.1; self.st.med[n] += 1; self.say(format!("Đã mua {}.", m.0)); self.st.save();
                    }
                    y += 84.0;
                }
                y += self.g.para("Muốn dùng thuốc, chạm vào con cá trong bể hoặc trong Đàn cá.", x, y, 12.5, w, DIM);
            }
            _ => {
                let c = self.st.expand_cost();
                self.g.rrect(x, y, w, 80.0, 10.0, Color::new(1.0, 1.0, 1.0, 0.04));
                self.g.text("Mở rộng bể", x + 12.0, y + 26.0, 16.0, INK);
                let d = if self.st.cap >= 20 { "Bể đã rộng tối đa (20 con)".to_string() } else { format!("Sức chứa {} → {} con", self.st.cap, self.st.cap + 1) };
                self.g.text(&d, x + 12.0, y + 50.0, 12.5, DIM);
                if button(&self.g, &self.inp, x + w - 106.0, y + 22.0, 98.0, 36.0, &fmt_num(c), self.st.cap < 20 && self.st.xu >= c, false) {
                    self.st.xu -= c; self.st.cap += 1; self.st.expand += 1; self.say(format!("Bể giờ chứa được {} con.", self.st.cap)); self.st.save();
                }
                y += 92.0;
            }
        }
        y - y0
    }

    fn list(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let mut open = None;
        for i in 0..self.st.fish.len() {
            let f = &self.st.fish[i];
            let (md, _, bad) = f.mood();
            self.g.rrect(x, y, w, 72.0, 10.0, Color::new(1.0, 1.0, 1.0, 0.045));
            self.g.fish(f.k, x + 42.0, y + 36.0, SP[f.k].s * 0.5, 1.0, self.t + i as f32, 0.0, 1.0);
            self.g.text(&format!("{}  ·  {}", f.name, SP[f.k].n), x + 86.0, y + 24.0, 15.0, INK);
            self.g.text(&format!("Cấp {} · {}", f.lv, f.realm()), x + 86.0, y + 44.0, 12.5, GOLD);
            self.g.text(md, x + 86.0, y + 62.0, 12.0, if bad { RED } else { GREEN });
            if self.inp.click.map_or(false, |c| Rect::new(x, y, w, 72.0).contains(c)) { open = Some(f.id); }
            y += 80.0;
        }
        if let Some(id) = open { self.panel = Panel::Info(id); self.scroll = 0.0; }
        y - y0
    }

    fn info(&mut self, id: u32, x: f32, y0: f32, w: f32) -> f32 {
        let Some(i) = self.find(id) else { self.panel = Panel::None; return 0.0 };
        let mut y = y0;
        let f = self.st.fish[i].clone();
        let cx = x + w / 2.0;
        self.g.circ(cx, y + 64.0, 62.0, Color::new(0.2, 0.45, 0.45, 0.25));
        self.g.fish(f.k, cx, y + 64.0, (SP[f.k].s * 1.5).min(46.0) * [0.8, 0.9, 1.0][f.stage()], 1.0, self.t * 0.8, ((self.t * 0.7).sin()) * 0.08, if f.ill > 0 { 0.75 } else { 1.0 });
        y += 138.0;
        self.g.text_c(&format!("{} · {} · {}", SP[f.k].n, STAGE[f.stage()], format!("Cấp {}", f.lv)), cx, y, 14.0, INK);
        y += 26.0;
        self.g.text_c(&format!("Cảnh giới: {}", f.realm()), cx, y, 16.0, GOLD);
        y += 22.0;
        let (md, desc, bad) = f.mood();
        self.g.text_c(md, cx, y, 14.0, if bad { RED } else { GREEN });
        y += 6.0;
        let lines = self.g.wrap(desc, 12.5, w);
        for l in &lines { y += 17.0; self.g.text_c(l, cx, y, 12.5, DIM); }
        y += 18.0;
        bar(&self.g, x, y, w, "No", f.hg / 100.0, hex("#e8a050"), ""); y += 26.0;
        bar(&self.g, x, y, w, "Vui", f.joy / 100.0, hex("#f07aa0"), ""); y += 26.0;
        let xn = if f.full9() { if f.cg >= CG_MAX { "Đầy kinh nghiệm. Phi thăng mở ở bản sau.".to_string() } else { "Đầy kinh nghiệm, cần đột phá".to_string() } } else { format!("{}/{} · mỗi giây +{:.1}", fmt_num(f.xp.floor()), fmt_num(f.need()), f.exp_rate()) };
        bar(&self.g, x, y, w, "Kinh nghiệm", (f.xp / f.need()) as f32, hex("#c9a45c"), &xn); y += 46.0;
        self.g.text(&format!("Thân mật {} · Bán được {} hạ thạch", f.tm as u32, fmt_num(f.worth())), x, y + 14.0, 12.5, DIM);
        y += 28.0;
        // hành động
        let bw = (w - 10.0) / 2.0;
        let pet_ok = f.pet_cd <= now();
        let pet_l = if pet_ok { "Vuốt ve".to_string() } else { format!("Vuốt ve ({}s)", (f.pet_cd - now()).ceil()) };
        if button(&self.g, &self.inp, x, y, bw, 44.0, &pet_l, pet_ok, false) {
            let ff = &mut self.st.fish[i];
            ff.joy = (ff.joy + 15.0).min(100.0); ff.tm += 3.0; ff.pet_cd = now() + 30.0; ff.happy = 2.0;
            let n = ff.name.clone(); self.say(format!("{} dụi vào tay bạn.", n));
        }
        let can_hand = self.st.xu >= 3.0 && f.hg <= 90.0 && f.ill != 1;
        if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 44.0, "Đút tận miệng (3 hạ thạch)", can_hand, false) {
            self.st.xu -= 3.0;
            let ff = &mut self.st.fish[i];
            ff.hg += 18.0; ff.joy = (ff.joy + 12.0).min(100.0); ff.tm += 5.0; ff.happy = 2.0; self.st.fed += 1;
            let n = ff.name.clone(); self.say(format!("{} rỉa mồi ngay trên đầu ngón tay bạn.", n));
        }
        y += 54.0;
        if f.cg > 0 && f.cg <= CG_MAX {
            let cost = brk(f.cg);
            let ch = self.st.break_chance(i);
            let lab = if f.cg >= CG_MAX { "Đã tới Tiên Đế. Phi thăng mở ở bản sau".to_string() } else { format!("Đột phá {} · {} hạ thạch · {}%", CG[f.cg as usize + 1], fmt_num(cost), ch as u32) };
            let ok = f.full9() && f.cg < CG_MAX && f.ill == 0 && self.st.xu >= cost;
            if button(&self.g, &self.inp, x, y, w, 46.0, &lab, ok, f.full9()) {
                let m = self.st.breakthrough(i);
                self.say(m); self.st.save();
            }
            y += 52.0;
            if f.full9() && !ok && f.cg < CG_MAX { y += self.g.para(if f.ill > 0 { "Chữa bệnh trước rồi mới đột phá." } else { "Chưa đủ hạ thạch để đột phá." }, x, y - 4.0, 12.0, w, DIM) + 4.0; }
        } else {
            y += self.g.para("Đạt cấp 10 là cá trưởng thành và bước vào cảnh giới Khấu Cung. Sau đó cứ 10 cấp phải đột phá một lần.", x, y, 12.5, w, DIM) + 10.0;
        }
        // thuốc
        let mut any_med = false;
        for n in 0..MED.len() {
            if self.st.med[n] == 0 { continue; }
            let usable = if n == 0 { f.lv < 10 && f.ill > 0 } else { f.tier() <= MED[n].3 };
            if !usable { continue; }
            if !any_med { self.g.text("Thuốc", x, y + 16.0, 15.0, GOLD); y += 26.0; any_med = true; }
            if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Dùng {} (còn {})", MED[n].0, self.st.med[n]), true, false) {
                let m = self.st.use_med(i, n); self.say(m); self.st.save();
            }
            y += 48.0;
        }
        if f.ill > 0 && !any_med { y += self.g.para("Mua thuốc ở Thương hội, mục Thuốc.", x, y, 12.5, w, DIM) + 6.0; }
        // bán
        y += 10.0;
        let confirm = self.sell_confirm.map_or(false, |(cid, _)| cid == f.id);
        let lab = if confirm { format!("Chạm lần nữa để bán {}", f.name) } else { format!("Bán {} hạ thạch", fmt_num(f.worth())) };
        if button(&self.g, &self.inp, x, y, w, 40.0, &lab, self.st.fish.len() > 1, confirm) {
            if confirm {
                let v = f.worth();
                self.st.xu += v; self.st.fish.remove(i); self.sell_confirm = None;
                self.say(format!("Đã bán {}, nhận {} hạ thạch.", f.name, fmt_num(v)));
                self.panel = Panel::List; self.st.save();
            } else { self.sell_confirm = Some((f.id, 4.0)); }
        }
        y += 48.0;
        y - y0
    }

    fn update_panel(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        self.g.text(&format!("Bản đang dùng: {}", APP_VERSION), x, y + 16.0, 14.0, DIM);
        y += 28.0;
        let info = match &self.upd { Upd::Avail(i) | Upd::Downloading(i, _) | Upd::Ready(i) | Upd::Failed(i) => Some(i.clone()), _ => None };
        let Some(info) = info else {
            y += self.g.para("Hiện chưa có bản mới.", x, y, 14.0, w, INK) + 10.0;
            return y - y0;
        };
        self.g.title_text(&format!("Bản mới: {}", info.name), x, y + 20.0, 18.0, GOLD);
        y += 32.0;
        if !info.notes.is_empty() { y += self.g.para(&info.notes, x, y, 13.5, w, INK) + 12.0; }
        match self.upd.clone() {
            Upd::Avail(info) => {
                if !platform::can_install() {
                    y += self.g.para("Lần đầu cập nhật, Android cần bạn cho phép Đệ Nhất Ngư Tông cài bản cập nhật. Bấm nút dưới, bật \"Cho phép từ nguồn này\", rồi quay lại game.", x, y, 13.0, w, DIM) + 10.0;
                    if button(&self.g, &self.inp, x, y, w, 44.0, "Mở cài đặt cho phép", true, true) { platform::open_install_settings(); }
                    y += 52.0;
                    if button(&self.g, &self.inp, x, y, w, 40.0, "Tôi đã cho phép, tải về", true, false) { self.start_download(info); }
                    y += 48.0;
                } else {
                    y += self.g.para("Game sẽ tải bản mới rồi mở trình cài của Android. Bạn bấm Cài đặt là xong, dữ liệu cá vẫn giữ nguyên.", x, y, 13.0, w, DIM) + 10.0;
                    if button(&self.g, &self.inp, x, y, w, 46.0, &format!("Tải và cài bản {}", info.name), true, true) { self.start_download(info); }
                    y += 54.0;
                }
            }
            Upd::Downloading(_, p) => {
                bar(&self.g, x, y, w, "Đang tải", p as f32 / 100.0, hex("#7fd0b0"), &format!("{}%", p));
                y += 46.0;
            }
            Upd::Ready(_) => {
                y += self.g.para("Đã tải xong. Bấm Cài đặt trên màn hình Android vừa hiện ra. Nếu lỡ đóng, bấm nút dưới để mở lại.", x, y, 13.0, w, INK) + 10.0;
                if button(&self.g, &self.inp, x, y, w, 44.0, "Mở lại trình cài", true, true) { platform::install(); }
                y += 52.0;
            }
            Upd::Failed(info) => {
                y += self.g.para("Tải hoặc mở trình cài bị lỗi. Thử lại, hoặc tải bằng trình duyệt rồi mở file APK vừa tải.", x, y, 13.0, w, RED) + 10.0;
                if button(&self.g, &self.inp, x, y, w, 44.0, "Thử lại", true, true) { self.start_download(info.clone()); }
                y += 52.0;
                if button(&self.g, &self.inp, x, y, w, 40.0, "Tải bằng trình duyệt", true, false) { platform::open_url(&info.apk); }
                y += 48.0;
            }
            _ => {}
        }
        y - y0
    }

    fn help(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        self.g.text(&format!("Phiên bản {}", APP_VERSION), x, y + 16.0, 14.0, DIM);
        let checking = matches!(self.upd, Upd::Checking | Upd::Downloading(..));
        let has = matches!(self.upd, Upd::Avail(_) | Upd::Ready(_) | Upd::Failed(_));
        if button(&self.g, &self.inp, x + w - 170.0, y, 170.0, 32.0, if has { "Xem bản mới" } else if checking { "Đang kiểm tra…" } else { "Kiểm tra cập nhật" }, !checking, has) {
            if has { self.panel = Panel::Update; self.scroll = 0.0; } else { self.start_check(true); }
        }
        y += 42.0;
        let items = [
            ("Cho ăn", "Chọn mồi ở ô Mồi phía dưới, rồi chạm vào bể để thả. Mỗi viên tốn hạ thạch. Cá no, vui thì tu luyện nhanh; cá dưới cấp 10 ăn quá no dễ bị đầy bụng."),
            ("Linh thạch", "Cá no và khỏe sẽ nhả hạ thạch. Chạm vào viên linh thạch để nhặt; để lâu quá 40 giây thì tự vào túi."),
            ("Tu luyện", "Cá tự tăng kinh nghiệm mỗi giây. Ăn mồi đúng giai đoạn cho thêm kinh nghiệm. Cấp 10 bước vào Khấu Cung; sau đó cứ 10 cấp phải đột phá, tốn hạ thạch và có thể thất bại."),
            ("Lau bể", "Bể bẩn dần theo thời gian và khi mồi thừa thối dưới đáy. Bể bẩn làm cá buồn và dễ bị nấm da. Bấm Lau bể rồi kéo ngón tay qua vết bẩn."),
            ("Khi vắng mặt", "Tắt game đi, cá vẫn tu luyện nửa tốc độ và nhả linh thạch, tối đa 8 tiếng. Nhưng cá sẽ đói và buồn dần, nhớ quay lại chăm."),
            ("Lưu game", "Game tự lưu trên điện thoại vài giây một lần, không cần mạng."),
            ("Bản này", "Bản Rust gồm bể cá, cho ăn, tu luyện và 18 cảnh giới Hạ giới. Kết đạo lữ, Dược viên, Đan phòng, vượt ải và các giới trên sẽ thêm ở các đợt sau."),
        ];
        for (t, d) in items {
            self.g.text(t, x, y + 18.0, 16.0, GOLD);
            y += 24.0;
            y += self.g.para(d, x, y, 13.0, w, INK) + 12.0;
        }
        y - y0
    }
}

fn conf() -> Conf {
    Conf { window_title: "Đệ Nhất Ngư Tông".into(), window_width: 420, window_height: 860, high_dpi: true, sample_count: if cfg!(target_os = "android") { 1 } else { 4 }, ..Default::default() }
}

#[macroquad::main(conf)]
async fn main() {
    macroquad::rand::srand((now() * 1000.0) as u64);
    let font = load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans.ttf")).unwrap();
    let title = load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSerif-Bold.ttf")).unwrap();
    let (mut st, loaded) = State::load();
    let away = if loaded { st.away() } else { None };
    let mut app = App {
        g: Gfx { s: 1.0, lw: 420.0, lh: 860.0, font, title }, st, inp: Input::default(), mode: Mode::Feed, panel: Panel::None,
        scroll: 0.0, content_h: 0.0, food: vec![], coins: vec![], pops: vec![], bubs: vec![], toast: (String::new(), 0.0),
        t: 0.0, sec: 0.0, dirt_t: 30.0, save_t: 6.0, sell_confirm: None, upd: Upd::Idle, upd_t: 2.5, upd_manual: false,
    };
    app.say(away.unwrap_or_else(|| if loaded { "Chào mừng trở lại Đệ Nhất Ngư Tông.".into() } else { "Chào chưởng môn! Chạm vào bể để cho cá ăn. Bấm ? để xem cách chơi.".into() }));
    // chế độ chụp màn hình để kiểm tra (chỉ trên máy tính)
    let shot: Option<String> = std::env::var("NGU_SHOT").ok();
    if let Ok(path) = std::env::var("NGU_ICON") {
        // vẽ biểu tượng ứng dụng
        for i in 0..4 {
            app.g.update();
            clear_background(hex("#0b2a30"));
            let (w, h) = (app.g.lw, app.g.lh);
            app.g.circ(w / 2.0, h / 2.0, w * 0.47, hex("#123f47"));
            app.g.ring(w / 2.0, h / 2.0, w * 0.47, w * 0.025, GOLD);
            app.g.fish(1, w / 2.0 + w * 0.06, h / 2.0, w * 0.2, 1.0, 1.3, -0.1, 1.0);
            if i == 3 { get_screen_data().export_png(&path); }
            next_frame().await;
        }
        return;
    }
    let mut frames = 0u32;
    loop {
        let dt = get_frame_time().min(0.1);
        app.g.update();
        app.read_input();
        if app.panel == Panel::None { app.tank_input(); }
        app.update(if shot.is_some() { 1.0 / 30.0 } else { dt });
        app.render();
        frames += 1;
        if let Some(sh) = &shot {
            if let Ok(p) = std::env::var("NGU_PANEL") {
                if frames == 2 { app.panel = match p.as_str() { "shop" => Panel::Shop(0), "food" => Panel::Shop(1), "list" => Panel::List, "help" => Panel::Help, "update" => Panel::Update, "none" => Panel::None, _ => Panel::Info(app.st.fish[0].id) }; }
            }
            if frames == std::env::var("NGU_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(150) { get_screen_data().export_png(sh); break; }
        }
        next_frame().await;
    }
    app.st.save();
}
