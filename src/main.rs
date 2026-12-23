// Đệ Nhất Ngư Tông — bản Rust (macroquad). Chuyển dần toàn bộ bản web; xem PORT_PLAN.md
mod battle;
mod data;
mod economy;
mod extras;
mod hunt;
mod deba;
mod ponds;
#[path = "final.rs"] mod final_;
mod more;
mod sound;
mod ui_eg;
mod bando;
mod fx;
mod vfx;
mod kiep;
mod nhac;
mod nhatky;
mod chu;
mod nguoi;
mod nguoi_bang;
mod no;
use kiep::Kp;
use ui_eg::is_eg;
use sound::sfx;
use more::*;
mod draw;
mod fish;
mod game;
mod platform;

use battle::*;
use data::*;
use economy::*;
use extras::*;
use hunt::*;
use deba::*;
use ponds::*;
use final_::*;
use draw::*;
use fish::*;
use game::*;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

const GOLD: Color = Color::new(0.925, 0.84, 0.63, 1.0);
const INK: Color = Color::new(0.91, 0.88, 0.80, 1.0);
const DIM: Color = Color::new(0.65, 0.68, 0.64, 1.0);
const PANEL: Color = Color::new(0.07, 0.11, 0.12, 0.97);
const RED: Color = Color::new(1.0, 0.45, 0.4, 1.0);
const GREEN: Color = Color::new(0.5, 0.9, 0.6, 1.0);
const CARD: Color = Color::new(1.0, 1.0, 1.0, 0.045);

#[derive(Clone, PartialEq, Debug)]
enum Panel { Log, Lau(usize), Don, Dua, Xa, Den, Ng, Ban, Nen, Luu, Cau(usize), Event, Bubble, Dex, Ptb, Realms, Tui(u8), DeBa, Army(usize), Worlds, War, Decide(usize), Tde, Hunt, HMap(usize), DongPhu, Wheel, Quest, Ach, Market(u8), None, Shop(u8), List, Info(String), Breed, Hatched(String), Food, Help, Update, Act, Tower, Fight, Rank, Bag, Mine, Garden, Alchemy, Furnace, Pass, Trade, Bank }

struct Ore { t: usize, hp: f32, mx: f32, hit: f32, hi: bool, fx: Vec<(f32, f32, f32, f32, f32, String)> }
struct Lo { i: usize, t: usize, h: f32, z: f32, g: f32, tm: f32, ok: f32, all: f32, end: bool, n: i64 }

const VERSION_URL: &str = "https://raw.githubusercontent.com/bumbdt/de-nhat-ngu-tong/update/version.json";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Default)]
struct UpdInfo { name: String, apk: String, notes: String }
#[derive(Clone)]
enum Upd { Idle, Checking, Latest, CheckFailed, Avail(UpdInfo), Downloading(UpdInfo, i32), Ready(UpdInfo), Failed(UpdInfo) }


struct Pellet { x: f32, y: f32, k: String, t: f32, floor: bool }
struct Coin { x: f32, y: f32, v: f64, t: f32, floor: bool }
struct Pop { x: f32, y: f32, s: String, c: Color, t: f32 }
struct Bub { x: f32, y: f32, r: f32 }

#[derive(Default)]
struct Input { pos: Vec2, down: bool, pressed: bool, start: Vec2, moved: f32, click: Option<Vec2>, drag_dy: f32 }

// ---- tự chơi để rà lỗi (NGU_BOT) ----
thread_local! {
    static BTNS: std::cell::RefCell<Vec<(Rect, String)>> = std::cell::RefCell::new(vec![]);
    static FIRED: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(vec![]);
}
fn note_btn(x: f32, y: f32, w: f32, h: f32, label: &str, fired: bool) {
    BTNS.with(|b| b.borrow_mut().push((Rect::new(x, y, w, h), label.to_string())));
    if fired { nhatky::bam(label); FIRED.with(|f| f.borrow_mut().push(label.to_string())); }
}
fn button(g: &Gfx, inp: &Input, x: f32, y: f32, w: f32, h: f32, label: &str, on: bool, hi: bool) -> bool {
    let hover = inp.down && inp.pos.x >= x && inp.pos.x <= x + w && inp.pos.y >= y && inp.pos.y <= y + h && inp.moved < 12.0;
    let bg = if !on { Color::new(0.2, 0.22, 0.22, 0.9) } else if hi { Color::new(0.55, 0.42, 0.18, 1.0) } else { Color::new(0.16, 0.30, 0.31, 1.0) };
    let bg = if hover && on { mix(bg, WHITE, 0.15) } else { bg };
    g.rrect(x, y, w, h, 9.0, bg);
    let mut size = if h < 36.0 { 13.0 } else { 15.0 };
    let mut lines = g.wrap(label, size, w - 10.0);
    // chỉ thừa vài chữ mà rớt dòng thì thu chữ lại cho vừa một dòng
    if lines.len() > 1 { if let Some(z) = [size - 1.0, size - 2.0, size - 2.5].into_iter().find(|z| g.tw(label, *z) <= w - 10.0) { size = z; lines = vec![label.to_string()]; } }
    let total = lines.len() as f32 * size * 1.25;
    for (i, l) in lines.iter().enumerate() {
        g.text_c(l, x + w / 2.0, y + (h - total) / 2.0 + size * 0.95 + i as f32 * size * 1.25, size, if on { INK } else { DIM });
    }
    let hit = on && inp.click.map_or(false, |c| c.x >= x && c.x <= x + w && c.y >= y && c.y <= y + h);
    if on { note_btn(x, y, w, h, label, hit); }
    if hit { sfx("tap"); }
    hit
}
fn clicked(inp: &Input, x: f32, y: f32, w: f32, h: f32) -> bool { let hit = inp.click.map_or(false, |c| c.x >= x && c.x <= x + w && c.y >= y && c.y <= y + h); note_btn(x, y, w, h, "(thẻ)", hit); hit }

fn bar(g: &Gfx, x: f32, y: f32, w: f32, label: &str, v: f32, c: Color, note: &str) {
    g.text(label, x, y + 13.0, 14.0, INK);
    let bx = x + 92.0; let bw = w - 92.0;
    g.rrect(bx, y + 2.0, bw, 14.0, 7.0, Color::new(0.0, 0.0, 0.0, 0.45));
    g.rrect(bx, y + 2.0, (bw * v.clamp(0.0, 1.0)).max(8.0), 14.0, 7.0, c);
    if !note.is_empty() { g.text(note, bx, y + 33.0, 12.5, DIM); }
}
/// nhãn màu (phẩm, dị tướng...) ; trả về bề rộng
fn chip(g: &Gfx, x: f32, y: f32, label: &str, bg: Color, fg: Color) -> f32 {
    let w = g.tw(label, 12.5) + 14.0;
    g.rrect(x, y, w, 20.0, 10.0, bg);
    g.text(label, x + 7.0, y + 15.0, 12.5, fg);
    w
}
fn rank_chip(g: &Gfx, x: f32, y: f32, n: usize) -> f32 { chip(g, x, y, rk_name(n), rk_color(n), Color::new(0.08, 0.06, 0.1, 1.0)) }

#[derive(Clone, Copy)] struct CauG { n: u32, hits: u32, ph: f32, z: f32, zw: f32 }
struct BubB { x: f32, y: f32, r: f32, ty: u8, v: i32, sp: f32, k: &'static str, w: f32 }
struct BubG { t: f32, s: i32, b: Vec<BubB>, n: f32, fx: Vec<(f32, f32, String, f32, bool)>, end: bool }
/// hộp nhập chữ (egui)
#[derive(Clone)] enum AskK { Fish(String), DbN, DbP, Gift, Log }
struct Ask { k: AskK, title: String, text: String, opened: bool }
struct RaceP { f: Fish, x: f32, b: f32, v: f32, s: f32 }
struct Race { ps: Vec<RaceP>, w: f32, end: Vec<usize>, done: String }
struct Mon { tk: String, x: f32, y: f32, hp: f32, max: f32, t: f32, c: f32, hit: f32, d: f32 }
#[derive(Debug, Clone, Copy)] enum LegK { Body, Forge(usize), Rock }
struct Part { x: f32, y: f32, vx: f32, vy: f32, t: f32, r: f32, c: Color }
struct Mob { f: Fish, x: f32, y: f32, hp: f32, ph: f32, die: f32 }
struct HScene { v: Vec<vfx::Vfx>, i: usize, mons: Vec<Mob>, fx: Vec<(f32, f32, String, f32, Color)>, h: std::collections::HashMap<String, (f32, f32)>, t: f64 }
/// chuyển động mượt của từng con: hướng quay đầu, độ nghiêng, vệt bơi
#[derive(Default)] struct Mot { f: f32, tl: f32, tr: std::collections::VecDeque<Vec2>, tt: f32 }
#[derive(Default)] struct Wheel { a: f32, fr: f32, to: f32, sp: f32, m: String }
struct App {
    g: Gfx,
    st: State,
    inp: Input,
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
    unl: Vec<(&'static str, Panel)>, feed_t: f32, rings: Vec<(f32, f32, f32, Color)>, pillars: Vec<(f32, f32, Color)>,
    lu: Option<Result<(String, usize, f64), String>>, lu_t: f32, race: Option<Race>, xa_k: usize, mon: Option<Mon>, mon_t: f32, pet_t: [f32; 4], pet_x: [f32; 4],
    ov: Vec<(egui_macroquad::egui::Rect, ui_eg::Ov)>, legs: Vec<(egui_macroquad::egui::Rect, egui_macroquad::egui::Pos2, f32, LegK)>, leg_h: std::collections::HashMap<String, f32>,
    ask: Option<Ask>, db_n: String, db_p: String, egui_ok: bool,
    cau: Option<CauG>, cau_msg: String, bub: Option<BubG>,
    cur: String, orbs: Vec<(f32, f32, bool, f32)>, orb_t: f32, parts: Vec<Part>, play: Option<(String, u8, f32, Vec2, Vec2, u32, f32)>,
    war: Option<War>, wmsg: String, dbn: usize, dbp: usize,
    hs: u32, lkh: bool, hsc: Option<HScene>, wh: Wheel,
    save_t: f32,
    sell_confirm: Option<(String, f32)>,
    /// cuộn bảng: vị trí đã lưu theo từng bảng, vận tốc trượt, đang kéo, bảng của khung trước
    clip: Rect, back: Vec<Panel>, lst: bool, mot: std::collections::HashMap<String, Mot>, fps: (f32, f32), sv: std::collections::HashMap<String, f32>, svel: f32, sdrag: bool, slast: String,
    pick: Vec<String>,  // cá chọn để kết đạo lữ
    itab: u8,
    ft: usize,          // tab giai đoạn mồi
    bmsg: String,
    upd: Upd,
    upd_t: f32,
    upd_manual: bool,
    nk_p: String, nk_lq: bool, nk_t: f32, kp: Option<Kp>, no: Option<no::No>,
    kp_wait: f32,
    hd_r: Option<(String, String)>, // kết quả rút Hỗn Độn Trì đang chờ nhận
    bt: Option<Battle>,
    stg: usize,       // giai đoạn đang xem ở các trang hoạt động
    ore: Option<Ore>,
    lo: Option<Lo>,
    amsg: String,
    dpx: usize, leo: bool, leo_t: f32, // động phủ nâng mấy cấp một lượt; tự leo tháp, tự vượt ải
}


impl App {
    fn tank(&self) -> Rect { Rect::new(0.0, 56.0, self.g.lw, self.g.lh - 56.0 - 124.0) }
    fn say(&mut self, s: impl Into<String>) { let s = s.into(); nhatky::tin(format!("Báo: {}", s)); if s.contains("lên cấp") || s.contains("Tông môn lên") { sfx("lv"); } self.toast = (s, 3.2); }
    fn fish_pos(&self, f: &Fish) -> Vec2 { let r = self.tank(); vec2(r.x + f.x * r.w, r.y + f.y * r.h) }
    fn scale(&self) -> f32 { 1.25 * (self.g.lw.min(self.tank().h * 0.95) / 420.0).clamp(0.85, 1.4) }
    fn fsize(&self, f: &Fish) -> f32 { f.size() * self.scale() * match f.tk.as_str() { "lon" => 0.74, "con" => 1.2, _ => 1.0 } }
    fn here(&self, f: &Fish) -> bool { !away(f) && State::home(f) == self.cur }
    fn eggs_here(&self) -> bool { self.st.egg_t() == self.cur || (self.cur == "chinh" && !self.st.own("ap")) }
    fn egg_pos(&self, i: usize) -> Vec2 { let t = self.tank(); vec2(t.x + t.w * (0.24 + (i % 6) as f32 * 0.11), t.y + t.h * 0.9 - 6.0 - (i / 6) as f32 * 22.0) }
    fn open(&mut self, p: Panel) { self.panel = p; self.scroll = 0.0; }

    fn read_input(&mut self) {
        // điện thoại: đọc thẳng từ cảm ứng (không giả lập chuột, để giao diện không nhận mỗi lần chạm hai lần)
        let ts = touches();
        let (p, down, pressed, released) = if let Some(t) = ts.iter().min_by_key(|t| t.id) {
            let ph = t.phase;
            let rel = matches!(ph, TouchPhase::Ended | TouchPhase::Cancelled);
            (t.position / self.g.s, !rel, ph == TouchPhase::Started || (rel && !self.inp.down), rel && ph == TouchPhase::Ended)
        } else {
            let (mx, my) = mouse_position();
            (vec2(mx, my) / self.g.s, is_mouse_button_down(MouseButton::Left), is_mouse_button_pressed(MouseButton::Left), is_mouse_button_released(MouseButton::Left))
        };
        self.inp.click = None;
        self.inp.pressed = pressed;
        self.inp.drag_dy = 0.0;
        if self.inp.pressed { self.inp.start = p; self.inp.moved = 0.0; }
        if down && !self.inp.pressed { self.inp.drag_dy = p.y - self.inp.pos.y; self.inp.moved = self.inp.moved.max(p.distance(self.inp.start)); }
        if released && self.inp.moved < 12.0 { self.inp.click = Some(p); }
        self.inp.pos = p;
        self.inp.down = down;
    }

    // ---------------- logic ----------------
    fn update(&mut self, dt: f32) {
        self.t += dt;
        let tank = self.tank();
        let mut msgs: Vec<String> = vec![];
        // đói, buồn, bệnh, ngủ
        let has_food = !self.food.is_empty();
        for f in self.st.fish.iter_mut() {
            if away(f) { continue; }
            let rate = match f.pn.as_str() { "hieu" => 1.15, "luoi" => 0.65, "tham" => 1.3, _ => 1.0 };
            let tam = kfh(f, "tam");
            f.hg = (f.hg - 0.14 * rate * if tam { 0.8 } else { 1.0 } * dt).max(0.0);
            f.ex = (f.ex - dt).max(0.0); f.zz = (f.zz - dt).max(0.0);
            let jd = if f.pn == "hien" { 0.5 } else { 1.0 } * (1.0 - 0.12 * f.bl() as f32) * (0.12 + if f.hg < 25.0 { 0.35 } else { 0.0 } + if f.ill.is_empty() { 0.0 } else { 0.3 });
            f.joy = (f.joy - jd * if tam { 0.6 } else { 1.0 } * dt).max(0.0);
            if f.ill == "bung" && f.hg < 55.0 { f.ill.clear(); msgs.push(format!("{} khỏi bệnh rồi.", f.n)); }
            if (f.ill == "ma" || f.ill == "kiep") && now_ms() - f.ill_t > 600000.0 { f.ill.clear(); msgs.push(format!("{} khỏi bệnh rồi.", f.n)); }
            if f.ill.is_empty() && f.zz <= 0.0 && !has_food && f.hg > 55.0 && r() < (dt * 0.008) as f64 { f.zz = (10.0 + r() * 8.0) as f32; }
            if has_food { f.zz = 0.0; }
        }
        self.fx_tick(dt);
        if self.st.tut.is_none() { self.st.tut = Some(if self.st.fish.len() <= 3 && self.st.lv <= 2 && self.st.max_cg() == 0 { 0 } else { 99 }); }
        // tu luyện mỗi giây
        self.sec += dt;
        while self.sec >= 1.0 {
            self.sec -= 1.0;
            for i in 0..self.st.fish.len() {
                if away(&self.st.fish[i]) { continue; }
                let school = self.st.school(&self.st.fish[i].k);
                let _ = school; let rt = self.st.exp_rate(i);
                if let Some(m) = State::add_exp(&mut self.st.fish[i], rt) { msgs.push(m); }
            }
            if let Some(m) = self.st.sect_tick() { msgs.push(m); }
            self.st.new_day(); self.st.push_mods();
            for m in self.st.settle() { msgs.push(m); }
            // tính năng mới mở khóa
            let mc = self.st.max_cg(); let mut nw = vec![];
            for (_, it) in self.act_items() { for (n, p) in it { if let Some(c) = unl_of(n) { if mc >= c && !self.st.unk.iter().any(|x| x == n) { self.st.unk.push(n.to_string()); nw.push((n, p)); } } } }
            if self.st.unk_init { self.unl.extend(nw); } else { self.st.unk_init = true; }
            for m in self.st.hunt_tick(1.0) { if !m.is_empty() { msgs.push(m); } }
            self.hs += 1; if self.hs % 4 == 0 { let n0 = self.st.hunters(); self.st.auto_send(); if self.st.hunters() > n0 { if let Some(f) = self.st.fish.iter().rev().find(|f| f.tk == "map") { msgs.push(format!("{} tự đi lịch luyện ở {}", f.n, MP[f.mp as usize].n)); } } }
        }
        // bơi
        let scale = self.scale();
        let mut eaten: Vec<(usize, usize)> = vec![];
        for (fi, f) in self.st.fish.iter_mut().enumerate() {
            let p = vec2(tank.x + f.x * tank.w, tank.y + f.y * tank.h);
            let size = f.size() * scale;
            let mut target = None;
            let lim = if f.ill == "bung" { 0.0 } else { 118.0 };
            if f.hg < lim {
                let mut best = f32::MAX;
                for (pi, pl) in self.food.iter().enumerate() {
                    if !f.can_eat(&pl.k) || away(f) || State::home(f) != self.cur { continue; }
                    let d = p.distance(vec2(pl.x, pl.y));
                    if f.hg > 90.0 && d > tank.w * 0.35 { continue; }
                    if d < best { best = d; target = Some(pi); }
                }
            }
            let pg = self.play.as_ref().filter(|p| p.0 == f.id).map(|p| p.3);
            let (goal, speed) = if let Some(gp) = pg { (gp, 140.0) } else if let Some(pi) = target {
                (vec2(self.food[pi].x, self.food[pi].y) - vec2(f.face * size * 1.1, 0.0), 120.0)
            } else {
                f.wt -= dt;
                if f.wt <= 0.0 {
                    f.wt = (5.0 + r() * 6.0) as f32;
                    f.tx = (0.1 + r() * 0.8) as f32;
                    f.ty = if f.pn == "nhat" { (0.6 + r() * 0.22) as f32 } else { (0.16 + r() * 0.62) as f32 };
                }
                if f.bq > 0 { f.tx = 0.12 + (f.id.bytes().map(|b| b as u32).sum::<u32>() % 76) as f32 / 100.0; f.ty = 0.78; }
                let sp2 = if f.bq > 0 { 9.0 } else if f.zz > 0.0 { 5.0 } else if !f.ill.is_empty() || f.hg < 5.0 { 14.0 } else if f.hg > 100.0 { 22.0 } else if f.ex > 0.0 { 62.0 } else { match f.pn.as_str() { "hieu" => 60.0, "luoi" => 24.0, "hung" => 54.0, _ => 46.0 } };
                (vec2(tank.x + f.tx * tank.w, tank.y + f.ty * tank.h), sp2)
            };
            let d = goal - p;
            let want = if d.length() > 2.0 { d.normalize() * speed * (d.length() / 30.0).min(1.0) } else { Vec2::ZERO };
            let k = (dt * 2.2).min(1.0);
            f.vx += (want.x - f.vx) * k; f.vy += (want.y - f.vy) * k;
            let mut np = p + vec2(f.vx, f.vy) * dt;
            np.x = np.x.clamp(tank.x + tank.w * 0.05, tank.x + tank.w * 0.95);
            np.y = np.y.clamp(tank.y + tank.h * 0.1, tank.y + tank.h * 0.86);
            f.x = (np.x - tank.x) / tank.w; f.y = (np.y - tank.y) / tank.h;
            if f.vx > 4.0 { f.face = 1.0 } else if f.vx < -4.0 { f.face = -1.0 }
            f.ph += dt * (1.0 + vec2(f.vx, f.vy).length() / 40.0);
            let m = self.mot.entry(f.id.clone()).or_insert_with(|| Mot { f: f.face, ..Default::default() });
            m.f += (f.face - m.f).clamp(-dt * 4.2, dt * 4.2);
            m.tl += ((f.vy.atan2(f.vx.abs().max(8.0))).clamp(-0.5, 0.5) - m.tl) * (dt * 5.0).min(1.0);
            m.tt -= dt; if m.tt <= 0.0 { m.tt = 0.07; m.tr.push_front(np); m.tr.truncate(22); }
            if let Some(pi) = target {
                let head = np + vec2(f.face * size * 1.1, 0.0);
                if head.distance(vec2(self.food[pi].x, self.food[pi].y)) < size * 0.9 + 6.0 && !eaten.iter().any(|e| e.1 == pi) { eaten.push((fi, pi)); }
            }
        }
        eaten.sort_by(|a, b| b.1.cmp(&a.1));
        for (fi, pi) in eaten {
            let pl = self.food.remove(pi);
            let school = self.st.school(&self.st.fish[fi].k);
            let _ = school;
            let f = &mut self.st.fish[fi];
            let (no, gr, vui) = f.food_for(&pl.k);
            let rau = pl.k == "rau";
            let b0 = f.stage();
            if rau && f.ill == "bung" { if r() < 0.5 { f.ill.clear(); msgs.push(format!("{} khỏi đầy bụng.", f.n)); } }
            else {
                let over = f.hg > 100.0;
                f.hg = (f.hg + no as f32).min(130.0);
                if over && !rau && f.lv < 10 && f.ill.is_empty() && r() < 0.45 { f.ill = "bung".into(); f.ill_t = now_ms(); msgs.push(format!("{} bị đầy bụng vì ăn quá no.", f.n)); }
            }
            if f.ill.is_empty() {
                let xp = gr * 4.0 * f.lv as f64 * if f.pn == "tham" { 1.25 } else { 1.0 } * if f.tk == "con" { 1.5 } else { 1.0 };
                if let Some(m) = State::add_exp(f, xp) { msgs.push(m); }
            }
            f.joy = (f.joy + vui as f32).min(100.0); f.tm += 0.2;
            f.ex = if f.ill.is_empty() { 1.5 + vui as f32 * 0.1 } else { 0.0 };
            if f.stage() > b0 { msgs.push(format!("{} lớn rồi!", f.n)); }
            self.st.st_add("fed", 1.0);
            self.pops.push(Pop { x: pl.x, y: pl.y - 10.0, s: format!("No +{}", no.round()), c: hex("#ffd9a0"), t: 1.0 });
        }
        let fy = tank.y + tank.h * 0.9;
        for p in self.food.iter_mut() {
            if !p.floor { p.y += 34.0 * dt; if p.y >= fy { p.y = fy; p.floor = true; } }
            p.t += dt;
        }
        self.food.retain(|p| p.t < 40.0);
        for c in self.coins.iter_mut() { c.t += dt; }
        if r() < (dt * 0.9) as f64 { self.bubs.push(Bub { x: tank.x + tank.w * gen_range(0.06, 0.96), y: tank.y + tank.h * 0.88, r: gen_range(2.0, 5.0) }); }
        for b in self.bubs.iter_mut() { b.y -= (30.0 + b.r * 6.0) * dt; b.x += (self.t * 3.0 + b.r * 9.0).sin() * 0.4; }
        self.bubs.retain(|b| b.y > tank.y + 4.0);
        for p in self.pops.iter_mut() { p.t -= dt / 1.3; p.y -= 26.0 * dt; }
        self.pops.retain(|p| p.t > 0.0);
        self.toast.1 -= dt; if self.panel != Panel::Fight { self.leo = false; }
        // máy yếu: dưới 40 hình/giây liên tục thì tắt bớt ánh nước
        self.fps.0 += (dt - self.fps.0) * 0.03; if self.t > 6.0 && !self.g.lq && std::env::var("NGU_SHOT").is_err() { if self.fps.0 > 0.025 { self.fps.1 += dt; if self.fps.1 > 4.0 { self.g.lq = true; } } else { self.fps.1 = 0.0; } }
        if let Some((_, t)) = self.sell_confirm.as_mut() { *t -= dt; if *t <= 0.0 { self.sell_confirm = None; } }
        // nhiệm vụ (bỏ qua nhiệm vụ của tính năng chưa có)
        let goals = t("GOALS").as_array().map(|a| a.len()).unwrap_or(0);
        while self.st.goal < goals && goal_val(&self.st, self.st.goal).is_none() { self.st.goal += 1; }
        if self.st.goal < goals {
            let q = &t("GOALS")[self.st.goal];
            if goal_val(&self.st, self.st.goal).unwrap_or(0.0) >= vf(&q[2]) {
                self.st.xu += vf(&q[3]);
                msgs.push(format!("Xong nhiệm vụ, thưởng {} hạ thạch!", fmt_num(vf(&q[3]))));
                self.st.goal += 1;
                self.st.save();
            }
        }
        // trận đánh
        if let Some(b) = self.bt.as_mut() {
            let sp = if self.st.sp2 > 0 { 2.0 } else { 1.0 };
            b.step(dt as f64 * sp, self.st.a_sk > 0);
            let mut q = std::mem::take(&mut b.snd); q.dedup(); for k in q.into_iter().take(3) { sfx(k); }
            if b.end > 0 && !b.done && !b.v.iter().any(|v| v.t < 0.0) { self.fight_end(); }
        }
        // lò luyện đan
        let mut lo_done = None;
        if let Some(l) = self.lo.as_mut() { if !l.end {
            l.tm -= dt; l.g += dt;
            l.z = (0.5 + 0.26 * (l.g * 1.1).sin() + 0.12 * (l.g * 2.7).sin()).clamp(0.18, 0.82);
            let dn = self.inp.down && self.panel == Panel::Furnace && self.inp.pos.y > self.g.lh - 200.0;
            l.h = (l.h + if dn { 0.62 } else { -0.46 } * dt).clamp(0.0, 1.0);
            l.all += dt; if (l.h - l.z).abs() < 0.13 { l.ok += dt; }
            if l.tm <= 0.0 { l.end = true; let sc = l.ok / l.all.max(0.1); l.n = if sc > 0.82 { 4 } else if sc > 0.62 { 3 } else if sc > 0.42 { 2 } else if sc > 0.2 { 1 } else { 0 }; lo_done = Some((l.i, l.t, l.n)); }
        } }
        if let Some((i, tt, n)) = lo_done { if n > 0 { self.st.rc_give(i, tt, n); } self.st.st_add("lo", 1.0); self.st.st_add("dan", n as f64); self.st.save(); }
        if let Some(o) = self.ore.as_mut() { o.hit = (o.hit - dt * 5.0).max(0.0); for f in o.fx.iter_mut() { f.4 -= dt; f.1 -= 60.0 * dt; } o.fx.retain(|f| f.4 > 0.0); }
        // thiên kiếp tự giáng xuống
        self.kp_wait -= dt;
        if self.kp.is_none() && self.no.is_none() && self.st.tk_off == 0 && self.kp_wait <= 0.0 && self.panel == Panel::None {
            let ok: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.kp_ok(i)).collect();
            // ưu tiên cá trong hồ đang xem
            if let Some(&i) = ok.iter().find(|&&i| self.here(&self.st.fish[i])).or(ok.first()) { self.kiep(i); self.kp_wait = 6.0; }
        }
        if let Some(m) = self.kp_step(dt) { msgs.push(m); }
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
        let Some(c) = self.inp.click else { return };
        if self.kp.is_some() && self.panel == Panel::None && self.kp_skip_r().contains(c) { self.kp_skip(); self.inp.click = None; return; }
        if !tank.contains(c) { return; }
        if c.y < 92.0 && TK.iter().filter(|t| self.st.own(t.0)).count() > 1 { return; }
        if !self.unl.is_empty() { return; }
        if self.st.tut.map_or(false, |t| (t as usize) < TUT.len()) && c.y > self.g.lh - 400.0 { return; }
        if matches!(self.upd, Upd::Avail(_)) && c.y < 102.0 && (c.x - self.g.lw / 2.0).abs() < 150.0 { return; }
        // nhặt linh thạch
        if self.coins.iter().any(|k| vec2(k.x, k.y).distance(c) < 30.0) {
            let mut got = 0.0; let mut n = 0.0;
            self.coins.retain(|k| { if vec2(k.x, k.y).distance(c) < 40.0 { got += k.v; n += 1.0; false } else { true } });
            if n > 0.0 { sfx("coin"); }
            self.st.xu += got; self.st.st_add("coin", n);
            self.pops.push(Pop { x: c.x, y: c.y - 12.0, s: format!("+{}", fmt_num(got)), c: hex("#a8f0d0"), t: 1.0 });
            return;
        }
        // linh noãn
        // thủy quái
        if let Some(m) = self.mon.as_ref() { if m.tk == self.cur && vec2(m.x, m.y).distance(c) < 55.0 { self.hurt(1.0); self.inp.click = None; return; } }
        // quả cầu linh khí
        if let Some(oi) = self.orbs.iter().position(|o| vec2(o.0, o.1).distance(c) < 40.0) { self.orb_hit(oi); self.inp.click = None; return; }
        let eh = self.eggs_here();
        for i in 0..self.st.eggs.len() {
            if !eh { break; }
            if self.egg_pos(i).distance(c) < 26.0 {
                let w = ((self.st.eggs[i].t - now_ms()) / 1000.0).ceil();
                if w <= 0.0 { self.hatch(i); } else { self.say(format!("Linh noãn nở sau {} giây", w)); }
                self.inp.click = None;
                return;
            }
        }
        if self.cur == "ap" { self.inp.click = None; return; }
        // chạm cá
        let mut hit = None; let mut bd = f32::MAX;
        for f in self.st.fish.iter() {
            if !self.here(f) { continue; }
            let p = self.fish_pos(f); let s = self.fsize(f);
            let d = if !f.hh.is_empty() && f.ng == 0 { vec2(c.x - p.x, (c.y - p.y) * 0.72).length() } else { p.distance(c) };
            if d < (s * 1.3).max(28.0) && d < bd { bd = d; hit = Some(f.id.clone()); }
        }
        if let Some(id) = hit { self.itab = 0; self.open(Panel::Info(id)); self.inp.click = None; return; }
        // thả mồi
        let k = self.st.fk.clone();
        if self.food.len() >= 12 { return self.say("Nhiều mồi quá rồi, đợi cá ăn hết đã"); }
        let c0 = vf(&fo(&k)["c"]); let g0 = GT[fo_tier(&k).unwrap_or(0)];
        if self.st.bal(g0) < c0 { return self.say(format!("Không đủ {} mua {}. Đi đào khoáng hoặc vượt ải để kiếm thêm.", CU[g0], vs(&fo(&k)["n"]).to_lowercase())); }
        if fo_tier(&k).is_some() && !self.st.fish.iter().any(|f| f.can_eat(&k)) { return self.say(format!("Cá ở đây chưa ăn được {}, hãy chọn mồi đúng giai đoạn.", vs(&fo(&k)["n"]).to_lowercase())); }
        self.st.add_l(-c0, g0);
        self.food.push(Pellet { x: c.x.clamp(16.0, tank.w - 16.0), y: c.y.max(tank.y + 8.0), k, t: 0.0, floor: false });
        sfx("drop");
    }

    /// các công tắc nằm trong menu; trả về false nếu không phải công tắc
    fn toggle(&mut self, n: &str) -> bool { match n { "Âm thanh" => { self.st.mute = 1 - self.st.mute.min(1); sound::set_on(self.st.mute == 0); } "Nhạc nền" => self.st.nhac = 1 - self.st.nhac.min(1), "Chớp sáng" => self.st.chop = 1 - self.st.chop.min(1), _ => return false } self.st.save(); true }
    fn hatch(&mut self, i: usize) {
        if i >= self.st.eggs.len() || self.st.eggs[i].t > now_ms() { return; }
        if !self.st.fish_room() { self.say("Hết chỗ cho cá con. Chọn một đệ tử để tiễn xuống núi, hoặc mua thêm hồ ở Cửa hàng, mục Bể."); self.open(Panel::List); return; }
        let e = self.st.eggs.remove(i);
        let mut f = hatch_fish(&e);
        let pm = e.pa.iter().filter(|id| self.st.find(id).map_or(false, |j| self.st.fish[j].mu.is_some())).count();
        let mut mup = self.st.mup;
        let mt = mu_roll(&mut f, &e, pm, &mut mup);
        self.st.mup = mup;
        let n = f.rk();
        let id = format!("{}{}", f.k, n);
        let nw = !self.st.alb.contains_key(&id);
        if nw { self.st.alb.insert(id, 1); self.st.xu += gift(n); }
        self.st.st_add("hatch", 1.0);
        let fid = f.id.clone();
        self.st.fish.push(f); let ni = self.st.fish.len() - 1; self.st.put_new(ni);
        self.bmsg = if nw { format!("Giống mới trong đồ giám, thưởng {} hạ thạch!", fmt_num(gift(n))) } else { String::new() };
        if mt >= 0 { self.bmsg = format!("Dị biến {}! {}", vs(&t("MUT")[mt as usize][0]).to_lowercase(), self.bmsg); }
        self.st.save();
        self.no_start(fid, nw);
    }

    // ---------------- vẽ ----------------
    /// có bảng mở thì bảng che gần hết màn hình: chỉ tô nền tối theo màu bể ở phần mép còn hở, không vẽ cả đàn cá phía sau
    fn render_sau_bang(&mut self) {
        let tank = self.tank(); let pal = bg_pal(&self.st.bg); let toi = |c: Color| mix(c, BLACK, 0.55);
        clear_background(toi(hex("#081a1e")));
        let g = &self.g; let s = g.s;
        let doc = |y0: f32, y1: f32, a: Color, b: Color| { let v = |x: f32, y: f32, c: Color| Vertex::new(x * s, y * s, 0.0, 0.0, 0.0, c); draw_mesh(&Mesh { vertices: vec![v(0.0, y0, a), v(g.lw, y0, a), v(g.lw, y1, b), v(0.0, y1, b)], indices: vec![0, 1, 2, 0, 2, 3], texture: None }); };
        let fy = tank.y + tank.h * 0.88; doc(tank.y, fy, toi(hex(pal[0])), toi(hex(pal[1]))); doc(fy, tank.y + tank.h, toi(hex(pal[4])), toi(hex(pal[5]))); g.rect(0.0, tank.y + tank.h, g.lw, g.lh - tank.y - tank.h, toi(Color::new(0.04, 0.09, 0.10, 1.0)));
        let under = (self.inp.click.take(), std::mem::replace(&mut self.inp.down, false));
        self.hud();
        BTNS.with(|b| b.borrow_mut().clear()); FIRED.with(|f| f.borrow_mut().clear()); self.inp.click = under.0; self.inp.down = under.1;
        self.g.rect(0.0, 0.0, self.g.lw, tank.y, Color::new(0.0, 0.0, 0.0, 0.55));
        if self.panel != Panel::Fight && self.bt.as_ref().map_or(false, |b| b.end > 0) { self.bt = None; }
    }
    fn render(&mut self) {
        if self.panel != Panel::None && self.kp.is_none() && self.no.is_none() { self.render_sau_bang(); return; }
        clear_background(hex("#081a1e"));
        let g = &self.g;
        let tank = self.tank();
        g.scene(tank.x, tank.y, tank.w, tank.h, self.t, &bg_pal(&self.st.bg));
        // đồ trang trí
        if self.cur != "ap" {
            for (k, _) in self.st.de.iter() { let q = &t("DE")[k.as_str()]; if q.is_null() { continue; } let dx = vf(&q["x"]) as f32; let dy = q["y"].as_f64().unwrap_or(0.92) as f32; draw_decor(g, k, tank.x + dx * tank.w, tank.y + dy * tank.h, self.t); }
        }
        for p in &self.food {
            let c = hex(vs(&fo(&p.k)["m"]));
            g.circ(p.x, p.y, 4.2, mix(c, BLACK, 0.3)); g.circ(p.x - 0.8, p.y - 0.8, 3.2, c);
            if fo_tier(&p.k).unwrap_or(0) > 0 { g.ring(p.x, p.y, 6.5 + (self.t * 4.0).sin(), 1.0, alpha(c, 0.5)); }
        }
        // linh noãn
        let eh = self.eggs_here();
        for (i, e) in self.st.eggs.iter().enumerate() {
            if !eh { break; }
            let p = self.egg_pos(i); let ok = e.t <= now_ms();
            let rc = rk_color(e.g.as_ref().map_or(0, |g| g.r).min(2));
            if ok { g.circ(p.x, p.y, 16.0 + (self.t * 4.0).sin() * 2.0, Color::new(1.0, 0.95, 0.7, 0.18)); }
            g.ell(p.x, p.y, 9.0, 12.0, 0.0, mix(rc, hex("#f6efd8"), 0.6));
            g.ell(p.x - 3.0, p.y - 4.0, 3.0, 4.0, 0.0, Color::new(1.0, 1.0, 1.0, 0.5));
        }
        // cá
        let mut order: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.here(&self.st.fish[i])).collect();
        order.sort_by(|a, b| self.st.fish[*a].size().partial_cmp(&self.st.fish[*b].size()).unwrap());
        let mut nhan: Vec<(f32, f32, &str, Color)> = vec![];
        for &i in &order {
            let f = &self.st.fish[i];
            let p = self.fish_pos(f);
            let s = self.fsize(f);
            if self.kp.as_ref().map_or(false, |k| k.id == f.id) || self.no.as_ref().map_or(false, |k| k.id == f.id) { continue; }
            let mo = self.mot.get(&f.id); let fx = g.fx.is_some();
            let (face, tilt) = match mo { Some(m) if fx => (m.f, m.tl * m.f), _ => (f.face, (f.vy.atan2(f.vx.abs().max(1.0))).clamp(-0.45, 0.45) * f.face) };
            let n = f.rk();
            if fx {
                let rc = rk_color(n);
                if n >= 5 && !g.lq { g.fx_circle(p.x, p.y + s * 0.15, s * 2.1, 0.92, alpha(rc, 0.34)); }
                if n >= 3 { if let Some(m) = mo { let v: Vec<Vec2> = std::iter::once(p).chain(m.tr.iter().copied()).collect(); g.fx_trail(&v, s * 0.42, rc, mix(rc, WHITE, 0.6)); } }
                if n >= 2 { g.fx_aura(p.x, p.y, s * (1.75 + 0.09 * n as f32), alpha(rc, 0.16 + 0.07 * n as f32), mix(rc, WHITE, 0.35), n, i as f32 * 3.1); }
                if n >= 4 { for j in 0..(n - 1).min(6) { let q = (self.t * 0.32 + j as f32 * 0.618 + i as f32 * 0.37).fract(); let a = j as f32 * 2.4 + i as f32; g.fx_star(p.x + a.cos() * s * (0.9 + 0.7 * q), p.y + a.sin() * s * 0.6 - q * s * 0.9, s * 0.20 * (q * 3.14).sin(), rc); } }
            }
            if n >= 2 && !fx { let rc = rk_color(n); g.circ(p.x, p.y, s * 1.7 + (self.t * 2.0 + i as f32).sin() * 3.0, alpha(rc, 0.05 + 0.02 * n as f32)); }
            if n > 3 && !fx { for j in 0..3 { let a = self.t * 1.5 + j as f32 * 2.1 + i as f32; g.circ(p.x + a.cos() * s * 1.2, p.y + a.sin() * s * 0.7, 1.6, Color::new(1.0, 0.93, 0.6, 0.7)); } }
            // hào quang huyết mạch (từ cấp 5) và dị biến
            if let Some(h) = &f.hm { if h.l >= 5 { if let Some(d) = hx(&h.k) { let c = hex(vs(&d[3])); if fx { g.fx_circle(p.x, p.y + s * 0.95, s * 1.35, 0.26, alpha(c, 0.75)); } else { g.ring(p.x, p.y, s * 1.35 + (self.t * 2.0).sin() * 2.0, 1.5, alpha(c, 0.45)); } } } }
            if let Some(u) = &f.mu { if let Some(m) = mu_def(&u.k) {
                let tt = vi(&m[1]) as usize; let c = hex(vs(&m[2]));
                let n = (2 + tt).clamp(4, 12);
                for j in 0..n { let a = -self.t * 0.8 + j as f32 * 6.283 / n as f32; if fx { g.fx_star(p.x + a.cos() * s * 1.3, p.y + a.sin() * s * 0.8, 6.0 + 2.0 * (self.t * 3.0 + j as f32).sin(), alpha(c, 0.9)); } else { g.circ(p.x + a.cos() * s * 1.25, p.y + a.sin() * s * 0.8, 1.8, alpha(c, 0.8)); } }
            } }
            if f.hl > 0 { g.ring(p.x, p.y, s * 1.6, 2.0, Color::new(1.0, 0.85, 0.54, 0.5)); }
            if !f.o.is_empty() {
                let hx_ = p.x + f.face * s * 0.75; let hy = p.y - s * 0.55;
                match f.o.as_str() {
                    "no" => { g.tri(vec2(hx_, hy), vec2(hx_ - 7.0, hy - 5.0), vec2(hx_ - 7.0, hy + 5.0), hex("#ff8ab8")); g.tri(vec2(hx_, hy), vec2(hx_ + 7.0, hy - 5.0), vec2(hx_ + 7.0, hy + 5.0), hex("#ff8ab8")); }
                    "non" => { g.tri(vec2(hx_ - 12.0, hy + 2.0), vec2(hx_ + 12.0, hy + 2.0), vec2(hx_, hy - 9.0), hex("#e8d090")); }
                    "kinh" => { g.ring(p.x + f.face * s * 0.95, p.y - s * 0.12, 4.0, 1.4, hex("#202020")); }
                    "hoa" => { for j in 0..6 { let a = j as f32; g.circ(hx_ + a.cos() * 7.0, hy + a.sin() * 3.0, 2.5, hex("#ffb0d0")); } }
                    "mien" => { g.rect(hx_ - 8.0, hy - 2.0, 16.0, 5.0, hex("#ffd84a")); for j in 0..3 { g.tri(vec2(hx_ - 8.0 + j as f32 * 6.0, hy - 2.0), vec2(hx_ - 4.0 + j as f32 * 6.0, hy - 2.0), vec2(hx_ - 6.0 + j as f32 * 6.0, hy - 9.0), hex("#ffd84a")); } }
                    "kiem" => { let a = self.t * 2.0; g.line(p.x + a.cos() * s * 1.3, p.y + a.sin() * s * 0.6, p.x + a.cos() * s * 1.3 + 14.0, p.y + a.sin() * s * 0.6 - 4.0, 2.0, hex("#dfe8ff")); }
                    "lua" => { g.ring(p.x, p.y, s * 1.4, 2.0, Color::new(1.0, 0.5, 0.2, 0.7)); }
                    "canh" => { g.ell(p.x - f.face * s * 0.1, p.y - s * 0.7, s * 0.5, s * 0.22, -0.4 * f.face, Color::new(1.0, 1.0, 1.0, 0.55)); }
                    _ => { g.ell(p.x, p.y + s * 0.8, s * 1.1, s * 0.25, 0.0, Color::new(1.0, 1.0, 1.0, 0.45)); }
                }
            }
            let lk = look(f); let dim = if f.ill.is_empty() && f.hg >= 5.0 { 1.0 } else { 0.72 };
            let ngd = !f.hh.is_empty() && f.ng == 0; let cao = if ngd { nguoi::DINH * 0.86 } else { 1.05 };
            if ngd { g.nguoi(&f.k, &lk, &nguoi::dang(f), p.x, p.y, s * 0.86, face, f.ph, tilt * face.signum(), dim, 0.0); } else { g.fish(&f.k, &lk, p.x, p.y, s, face, f.ph, tilt, dim); }
            let tag: Option<(&str, Color)> = if !f.ill.is_empty() { Some(("Bệnh", RED)) } else if f.hg < 25.0 { Some(("Đói", hex("#ffb060"))) } else if f.full9() && f.cg < CG_MAX { Some(("Đột phá", GOLD)) } else if f.zz > 0.0 { Some(("Zzz", DIM)) } else { None };
            if let Some((t, c)) = tag { nhan.push((p.x, p.y - s * cao - 18.0, t, c)); }
            if f.ex > 0.0 {
                let a = f.ex.min(1.0); let y = p.y - s * (cao + 0.05) - (1.5 - f.ex.min(1.5)) * 14.0;
                let hc = Color::new(1.0, 0.45, 0.6, a);
                g.circ(p.x - 3.0, y, 3.5, hc); g.circ(p.x + 3.0, y, 3.5, hc); g.tri(vec2(p.x - 6.4, y + 1.0), vec2(p.x + 6.4, y + 1.0), vec2(p.x, y + 8.0), hc);
            }
        }
        for n in &nhan { let w = g.tw(n.2, 11.0) + 12.0; g.rrect(n.0 - w / 2.0, n.1, w, 17.0, 8.0, Color::new(0.0, 0.0, 0.0, 0.55)); }
        for n in &nhan { g.text_c(n.2, n.0, n.1 + 12.5, 11.0, n.3); }
        if g.fx.is_some() && !g.lq { g.fx_water(tank.x, tank.y, tank.w, tank.h, Color::new(0.72, 1.0, 0.96, 1.0)); for i in 0..14 { let k = i as f32; let x = tank.x + ((k * 0.618).fract() * tank.w + (self.t * 0.25 + k).sin() * 22.0); let y = tank.y + tank.h * (1.0 - (k * 0.37 + self.t * 0.012 * (1.0 + (k * 0.7).fract())).fract()); g.fx_star(x, y, 3.0 + 3.0 * (k * 0.43).fract(), Color::new(0.75, 1.0, 0.9, 0.30 + 0.25 * (self.t + k * 2.0).sin())); } }
        for c in &self.coins {
            let a = if c.t > 34.0 { (40.0 - c.t) / 6.0 } else { 1.0 };
            if g.fx.is_some() { g.fx_star(c.x, c.y, 17.0 + 3.0 * (self.t * 3.0 + c.x).sin(), Color::new(0.4, 1.0, 0.75, 0.55 * a)); } else { g.circ(c.x, c.y, 11.0, Color::new(0.6, 1.0, 0.85, 0.12 * a)); }
            g.gem(c.x, c.y + (self.t * 3.0 + c.x).sin() * 1.5, 7.5, a);
        }
        for b in &self.bubs { g.ring(b.x, b.y, b.r * 0.8, 0.9, Color::new(0.85, 1.0, 1.0, 0.4)); }
        // trợ thủ, thủy quái
        if self.cur != "ap" {
            for (j, p) in PT.iter().enumerate() { if self.st.pet(p.0) { let px = self.pet_x[j].clamp(20.0, tank.w - 20.0); let py = if p.0 == "muc" { tank.y + tank.h * 0.3 + (self.t * 1.3 + j as f32).sin() * 12.0 } else { tank.y + tank.h * 0.9 }; draw_pet(g, p.0, px, py, if (self.t * 0.3 + j as f32).sin() > 0.0 { 1.0 } else { -1.0 }, self.t); } }
            if let Some(m) = &self.mon { if m.tk == self.cur && self.kp.is_none() {
                let c = if m.hit > 0.0 { WHITE } else { hex("#6a2a4a") };
                g.ell(m.x, m.y, 30.0, 18.0, 0.0, c); g.tri(vec2(m.x - m.d * 26.0, m.y), vec2(m.x - m.d * 46.0, m.y - 16.0), vec2(m.x - m.d * 46.0, m.y + 16.0), c);
                for i in 0..5 { let a = i as f32 * 0.5 - 1.0; g.tri(vec2(m.x + a * 12.0, m.y - 14.0), vec2(m.x + a * 12.0 + 6.0, m.y - 14.0), vec2(m.x + a * 12.0 + 3.0, m.y - 26.0), hex("#3a1a2a")); }
                g.circ(m.x + m.d * 16.0, m.y - 4.0, 5.0, hex("#ffd23f")); g.circ(m.x + m.d * 17.0, m.y - 4.0, 2.0, BLACK);
                for i in 0..4 { g.tri(vec2(m.x + m.d * (22.0 + i as f32 * 0.0), m.y + 4.0 + i as f32 * 2.0), vec2(m.x + m.d * 30.0, m.y + 2.0 + i as f32 * 3.0), vec2(m.x + m.d * 24.0, m.y + 8.0 + i as f32 * 2.0), WHITE); }
                g.rect(m.x - 30.0, m.y + 26.0, 60.0, 6.0, Color::new(0.0, 0.0, 0.0, 0.6)); g.rect(m.x - 30.0, m.y + 26.0, 60.0 * (m.hp / m.max).max(0.0), 6.0, hex("#ff6b5e"));
            } }
        }
        // quả cầu linh khí, hạt sáng, trò chơi
        for o in &self.orbs {
            let rr = if o.2 { 20.0 } else { 9.0 } * (1.0 + (self.t * 4.0 + o.3).sin() * 0.12);
            let c = if o.2 { hex("#ffd98a") } else { hex("#bfe4ff") };
            g.circ(o.0, o.1, rr * 2.0, alpha(c, 0.12)); g.circ(o.0, o.1, rr, alpha(c, 0.55)); g.circ(o.0 - rr * 0.3, o.1 - rr * 0.3, rr * 0.35, Color::new(1.0, 1.0, 1.0, 0.7));
            if o.2 { g.rect(o.0 - 7.0, o.1 - 4.0, 14.0, 9.0, hex("#8a5a20")); g.rect(o.0 - 7.0, o.1 - 1.0, 14.0, 2.0, hex("#ffd84a")); }
        }
        for &(px, t, c) in &self.pillars { let a = (t / 1.6).min(1.0); let w = 34.0 * (1.0 + (1.0 - a) * 0.6); g.rect(px - w / 2.0, tank.y, w, tank.h, alpha(c, 0.18 * a)); g.rect(px - w / 6.0, tank.y, w / 3.0, tank.h, alpha(WHITE, 0.25 * a)); }
        for &(rx, ry, t, c) in &self.rings { let q = 1.0 - t / 1.4; g.ring(rx, ry, 10.0 + q * 160.0, 3.0 * (1.0 - q) + 0.5, alpha(c, (1.0 - q).max(0.0))); }
        for p in &self.parts { if g.fx.is_some() { g.fx_star(p.x, p.y, p.r * 3.4, alpha(p.c, (p.t * 2.5).min(1.0))); } else { g.circ(p.x, p.y, p.r, alpha(p.c, (p.t * 2.5).min(1.0))); } }
        if let Some(pl) = &self.play { if pl.1 == 0 { g.circ(pl.3.x, pl.3.y, 30.0, Color::new(0.75, 0.92, 0.86, 0.25)); g.circ(pl.3.x, pl.3.y, 13.0, hex("#8fc9b0")); g.circ(pl.3.x - 4.0, pl.3.y - 4.0, 5.0, hex("#f4fff8")); } else { g.circ(pl.3.x, pl.3.y, 26.0, Color::new(1.0, 0.95, 0.6, 0.2)); g.circ(pl.3.x, pl.3.y, 8.0, hex("#fff6c0")); } }
        // các hồ
        let owned: Vec<&str> = TK.iter().map(|t| t.0).filter(|t| self.st.own(t)).collect();
        if owned.len() > 1 && self.panel == Panel::None {
            let tw = (g.lw - 20.0 - 6.0 * (owned.len() as f32 - 1.0)) / owned.len() as f32;
            for (j, t) in owned.iter().enumerate() {
                let bx = 10.0 + j as f32 * (tw + 6.0); let on = *t == self.cur;
                let warn = if *t == "ap" { self.st.eggs.iter().any(|e| e.t <= now_ms()) } else { self.st.fish.iter().any(|f| !away(f) && State::home(f) == *t && (!f.ill.is_empty() || f.hg < 25.0)) };
                g.rrect(bx, 60.0, tw, 30.0, 8.0, if on { Color::new(0.55, 0.42, 0.18, 0.9) } else { Color::new(0.04, 0.09, 0.10, 0.75) });
                g.text_c(&format!("{} {}/{}{}", tk_name(t), self.st.cnt(t), self.st.cap_t(t), if warn { " !" } else { "" }), bx + tw / 2.0, 80.0, 11.0, if on { WHITE } else { INK });
                if clicked(&self.inp, bx, 60.0, tw, 30.0) { self.cur = t.to_string(); self.food.clear(); self.play = None; self.inp.click = None; }
            }
        }
        let g = &self.g;
        self.kp_draw();
        let g = &self.g;
        for p in &self.pops { let w = g.tw(&p.s, 14.0); g.text(&p.s, p.x - w / 2.0, p.y, 14.0, alpha(p.c, p.t.min(1.0))); }
        let before = self.panel.clone();
        let under = if self.panel != Panel::None { (self.inp.click.take(), std::mem::replace(&mut self.inp.down, false)) } else { (None, self.inp.down) };
        if self.panel != Panel::None { BTNS.with(|b| b.borrow_mut().clear()); }
        self.hud();
        self.toolbar();
        if before != Panel::None { BTNS.with(|b| b.borrow_mut().clear()); FIRED.with(|f| f.borrow_mut().clear()); self.inp.click = under.0; self.inp.down = under.1; }
        if let Upd::Avail(info) = &self.upd {
            let g = &self.g;
            let lab = format!("Có bản mới {} · Cập nhật", info.name);
            let w = g.tw(&lab, 13.0) + 40.0;
            if button(g, &self.inp, g.lw / 2.0 - w / 2.0, 64.0, w, 34.0, &lab, true, true) && self.panel == Panel::None { self.open(Panel::Update); }
        }
        if !self.unl.is_empty() && self.kp.is_none() && self.panel == Panel::None && self.st.tut.map_or(true, |t| t as usize >= TUT.len()) {
            let g = &self.g; let n = self.unl.len().min(5); let h = 96.0 + n as f32 * 48.0; let y = 120.0;
            g.rrect(14.0, y, g.lw - 28.0, h, 12.0, Color::new(0.08, 0.12, 0.13, 0.97)); g.rrect(14.0, y, g.lw - 28.0, 3.0, 2.0, GOLD);
            g.text("Tính năng mới mở khóa", 28.0, y + 28.0, 17.0, GOLD);
            g.text(&format!("Cá của bạn đã đạt {}", cg_name(self.st.max_cg())), 28.0, y + 48.0, 12.0, DIM);
            let mut go = None;
            for (j, (nm, p)) in self.unl.iter().take(5).enumerate() { let by = y + 60.0 + j as f32 * 48.0; g.text(nm, 28.0, by + 25.0, 15.0, INK); if button(g, &self.inp, g.lw - 132.0, by + 4.0, 104.0, 36.0, "Bắt đầu", true, true) { go = Some(p.clone()); } }
            let later = button(g, &self.inp, 28.0, y + h - 40.0, g.lw - 56.0, 32.0, "Để sau", true, false);
            if let Some(p) = go { self.unl.clear(); self.open(p); self.inp.click = None; } else if later { self.unl.clear(); self.inp.click = None; }
            if self.inp.click.map_or(false, |c| c.y > y && c.y < y + h) { self.inp.click = None; }
        }
        if let (Some(ti), Panel::None) = (self.st.tut, &self.panel) { if (ti as usize) < TUT.len() && self.kp.is_none() {
            let g = &self.g; let (tt, d) = TUT[ti as usize];
            let lines = g.wrap(d, 13.5, g.lw - 56.0); let h = 96.0 + lines.len() as f32 * 18.0; let y = g.lh - 196.0 - h;
            g.rrect(14.0, y, g.lw - 28.0, h, 12.0, Color::new(0.08, 0.12, 0.13, 0.96)); g.rrect(14.0, y, g.lw - 28.0, 3.0, 2.0, GOLD);
            g.text(tt, 28.0, y + 26.0, 16.0, GOLD); g.text(&format!("{}/{}", ti + 1, TUT.len()), g.lw - 60.0, y + 26.0, 12.0, DIM);
            for (j, l) in lines.iter().enumerate() { g.text(l, 28.0, y + 50.0 + j as f32 * 18.0, 13.5, INK); }
            let last = ti as usize + 1 == TUT.len(); let bw = (g.lw - 66.0) / 2.0;
            if !last && button(g, &self.inp, 28.0, y + h - 44.0, bw, 34.0, "Bỏ qua", true, false) { self.st.tut = Some(99); self.st.save(); self.inp.click = None; }
            if button(g, &self.inp, if last { 28.0 } else { 38.0 + bw }, y + h - 44.0, if last { g.lw - 56.0 } else { bw }, 34.0, if last { "Nhận quà tân thủ" } else { "Tiếp" }, true, true) {
                if last { self.st.xu += 300.0; self.st.ngoc += 20.0; self.st.tut = Some(99); self.say("Nhận 300 hạ thạch và 20 ngọc!"); } else { self.st.tut = Some(ti + 1); }
                self.st.save(); self.inp.click = None;
            }
            if self.inp.click.map_or(false, |c| c.y > y && c.y < y + h) { self.inp.click = None; }
        } }
        if before == Panel::None && self.panel != Panel::None { self.inp.click = None; }
        if self.panel == Panel::None && self.bt.is_some() { self.bt = None; }
        if self.panel != Panel::None && !is_eg(&self.panel) { self.draw_panel(); } else if is_eg(&self.panel) { self.g.rect(0.0, 0.0, self.g.lw, self.g.lh, Color::new(0.0, 0.0, 0.0, 0.55)); if self.panel != Panel::Fight && self.bt.as_ref().map_or(false, |b| b.end > 0) { self.bt = None; } }
    }
    /// thông báo: vẽ sau cùng để không bị bảng che
    fn draw_toast(&self) {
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
        let mg = self.st.my_g();
        // số quá dài thì rút gọn (tỷ, triệu, nghìn) để không đè lên Tông cấp
        let gon = |v: f64| { let (d, u) = if v >= 1e9 { (1e9, " tỷ") } else if v >= 1e6 { (1e6, " tr") } else { (1e3, "k") }; format!("{:.1}{}", (v / d * 10.0).floor() / 10.0, u).replace('.', ",") };
        let (mut xs, mut ngs) = (fmt_num(self.st.bal(mg)), fmt_num(self.st.ngoc)); let room = g.lw - 72.0 - g.tw(&format!("Tông cấp {}", self.st.lv), 12.5);
        let wid = |a: &str, b: &str| 70.0 + g.tw(a, 18.0) + g.tw(CU[mg], 12.5) + g.tw(&format!("{} ngọc", b), 14.0);
        if wid(&xs, &ngs) > room && self.st.bal(mg) >= 1e6 { xs = gon(self.st.bal(mg)); } if wid(&xs, &ngs) > room && self.st.ngoc >= 1e4 { ngs = gon(self.st.ngoc); }
        g.gem(22.0, 20.0, 8.0, 1.0);
        g.text(&xs, 36.0, 26.0, 18.0, INK);
        g.text(CU[mg], 42.0 + g.tw(&xs, 18.0), 26.0, 12.5, DIM);
        let ng = format!("{} ngọc", ngs);
        let x2 = 60.0 + g.tw(&xs, 18.0) + g.tw(CU[mg], 12.5);
        g.circ(x2, 20.0, 6.0, hex("#9fd8ff")); g.circ(x2 - 1.5, 18.5, 2.0, Color::new(1.0, 1.0, 1.0, 0.7));
        g.text(&ng, x2 + 10.0, 26.0, 14.0, INK);
        let tl = format!("Tông cấp {}", self.st.lv);
        let x3 = g.lw - 60.0 - g.tw(&tl, 12.5);
        g.text(&tl, x3, 18.0, 12.5, GOLD);
        g.rrect(x3, 23.0, g.tw(&tl, 12.5), 4.0, 2.0, Color::new(0.0, 0.0, 0.0, 0.5));
        g.rrect(x3, 23.0, g.tw(&tl, 12.5) * (self.st.xp / self.st.sect_need()) as f32, 4.0, 2.0, GOLD);
        let goals = t("GOALS");
        let gl = match goals.get(self.st.goal) {
            Some(q) => format!("Nhiệm vụ: {} ({}/{}) +{}", vs(&q[0]), fmt_num(goal_val(&self.st, self.st.goal).unwrap_or(0.0).min(vf(&q[2]))), fmt_num(vf(&q[2])), fmt_num(vf(&q[3]))),
            None => "Bạn đã làm xong mọi nhiệm vụ".into(),
        };
        let gl = if g.tw(&gl, 12.5) > g.lw - 24.0 { g.wrap(&gl, 12.5, g.lw - 24.0)[0].clone() + "…" } else { gl };
        g.text(&gl, 12.0, 47.0, 12.5, DIM);
        if button(g, &self.inp, g.lw - 48.0, 5.0, 40.0, 30.0, "?", true, false) { self.open(Panel::Help); }
    }

    fn toolbar(&mut self) {
        let g = &self.g;
        let y0 = g.lh - 124.0;
        g.rect(0.0, y0, g.lw, 124.0, Color::new(0.04, 0.09, 0.10, 1.0));
        g.rect(0.0, y0, g.lw, 1.0, alpha(GOLD, 0.35));
        let k = &self.st.fk;
        let chip_l = format!("Mồi: {} ({} {}/viên)  ›", vs(&fo(k)["n"]), fmt_num(vf(&fo(k)["c"])), CU[GT[fo_tier(k).unwrap_or(0)]]);
        let mut open_food = false;
        if button(g, &self.inp, 10.0, y0 + 8.0, g.lw * 0.62, 36.0, &chip_l, true, false) { open_food = true; }
        let lines = g.wrap("Chạm bể: thả mồi, nhặt thạch, xem cá", 11.5, g.lw * 0.34 - 16.0);
        for (i, l) in lines.iter().enumerate() { g.text(l, g.lw * 0.62 + 18.0, y0 + 22.0 + i as f32 * 14.0, 11.5, DIM); }
        let bw = (g.lw - 50.0) / 4.0;
        let by = y0 + 54.0;
        let ready = self.st.eggs.iter().filter(|e| e.t <= now_ms()).count();
        let labels = [
            "Đệ tử".to_string(),
            if ready > 0 { format!("Kết đạo lữ ({})", ready) } else { "Kết đạo lữ".to_string() },
            "Cửa hàng".to_string(),
            if self.st.claims() > 0 { format!("Hoạt động ({})", self.st.claims()) } else { "Hoạt động".to_string() },
        ];
        let mut act = None;
        for (i, l) in labels.iter().enumerate() {
            if button(g, &self.inp, 10.0 + i as f32 * (bw + 10.0), by, bw, 58.0, l, true, i == 1 && ready > 0) { act = Some(i); }
        }
        if open_food { self.ft = fo_tier(&self.st.fk).unwrap_or(0); self.open(Panel::Food); }
        match act {
            Some(0) => self.open(Panel::List),
            Some(1) => { let s = &self.st; self.pick.retain(|id| s.find(id).map_or(false, |i| s.fish[i].why().is_empty())); self.open(Panel::Breed); }
            Some(2) => self.open(Panel::Shop(0)),
            Some(3) => self.open(Panel::Act),
            _ => {}
        }
    }

    fn draw_panel(&mut self) {
        let (lw, lh) = (self.g.lw, self.g.lh);
        self.g.rect(0.0, 0.0, lw, lh, Color::new(0.0, 0.0, 0.0, 0.55));
        let (px, py, pw, ph) = (10.0, 50.0, lw - 20.0, lh - 64.0);
        self.g.rrect(px, py, pw, ph, 16.0, PANEL);
        self.g.rrect(px, py, pw, 50.0, 16.0, Color::new(0.11, 0.17, 0.18, 1.0));
        let title = self.panel_title();
        let tl = if self.g.ttw(&title, 19.0) > pw - 120.0 { self.g.wrap(&title, 19.0, pw - 120.0)[0].clone() } else { title };
        self.g.title_text(&tl, px + 16.0, py + 33.0, 19.0, GOLD);
        let mut close = button(&self.g, &self.inp, px + pw - 84.0, py + 9.0, 74.0, 32.0, "Đóng", true, false);
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back) { close = true; }
        let mut cy = py + 60.0;
        let tabs: Option<(Vec<&str>, u8)> = match &self.panel {
            Panel::Shop(t) => Some((vec!["Cá", "Thuốc", "Bể", "Rương, rèn"], *t)),
            Panel::Market(t) => Some((vec!["Phù", "Trận", "Kinh", "Áo", "Đồ", "Noãn", "Chợ"], *t)),
            Panel::Tui(t) => Some((vec!["Pháp bảo", "Đan dược", "Vật liệu"], *t)),
            Panel::Info(_) => Some((vec!["Chăm sóc", "Chỉ số", "Tu luyện"], self.itab)),
            Panel::Food => Some((TN.to_vec(), self.ft as u8)),
            Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade => Some((TN.to_vec(), self.stg as u8)),
            _ => None,
        };
        if let Some((names, cur)) = tabs {
            let n = names.len() as f32;
            let tw = (pw - 20.0 - 6.0 * (n - 1.0)) / n;
            let mt = self.st.max_tier();
            for (i, l) in names.iter().enumerate() {
                let on = !matches!(self.panel, Panel::Food | Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade) || i <= mt;
                if button(&self.g, &self.inp, px + 10.0 + i as f32 * (tw + 6.0), cy, tw, 34.0, l, on, i as u8 == cur) {
                    match &self.panel { Panel::Shop(_) => self.panel = Panel::Shop(i as u8), Panel::Market(_) => self.panel = Panel::Market(i as u8), Panel::Tui(_) => self.panel = Panel::Tui(i as u8), Panel::Info(_) => self.itab = i as u8, Panel::Food => self.ft = i, Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade => { self.stg = i; self.ore = None; } _ => {} }
                    self.scroll = 0.0;
                }
            }
            cy += 44.0;
        }
        let area = Rect::new(px, cy, pw, py + ph - cy - 10.0);
        if self.inp.down && area.contains(self.inp.start) && self.inp.moved >= 12.0 { self.scroll -= self.inp.drag_dy; }
        self.scroll = self.scroll.clamp(0.0, (self.content_h - area.h).max(0.0));
        let s = self.g.s;
        unsafe { get_internal_gl().quad_gl.scissor(Some(((area.x * s) as i32, (area.y * s) as i32, (area.w * s) as i32, (area.h * s) as i32))); }
        self.clip = area;
        let saved_click = self.inp.click;
        if let Some(c) = self.inp.click { if !area.contains(c) { self.inp.click = None; } }
        let y = area.y - self.scroll + 4.0;
        let x = px + 14.0; let w = pw - 28.0;
        let h = self.legacy_body(x, y, w);
        self.content_h = h + 16.0;
        self.inp.click = saved_click;
        unsafe { get_internal_gl().quad_gl.scissor(None); }
        if self.content_h > area.h {
            let r = area.h / self.content_h;
            self.g.rrect(px + pw - 6.0, area.y + self.scroll / self.content_h * area.h, 3.0, area.h * r, 1.5, alpha(GOLD, 0.4));
        }
        if close { self.panel = Panel::None; }
        if self.panel != Panel::Fight && self.bt.as_ref().map_or(false, |b| b.end > 0 || self.panel == Panel::None) { self.bt = None; }
        if let Some(c) = self.inp.click { if !Rect::new(px, py, pw, ph).contains(c) { self.panel = Panel::None; } }
    }

    fn panel_title(&self) -> String {
        match &self.panel { Panel::Lau(_) | Panel::Log => String::new(),
            Panel::Shop(_) => "Cửa hàng".to_string(),
            Panel::List => format!("Đệ tử ({}/{})", self.st.fish.len(), self.st.cap),
            Panel::Info(id) | Panel::Hatched(id) => self.st.find(id).map(|i| self.st.fish[i].full_name()).unwrap_or_default(),
            Panel::Breed => "Kết đạo lữ".into(),
            Panel::Food => "Chọn mồi".into(),
            Panel::Help => "Cách chơi".into(),
            Panel::Update => "Cập nhật".into(),
            Panel::Act => "Hoạt động".into(),
            Panel::Tower => "Thí Luyện Tháp".into(),
            Panel::Fight => match self.bt.as_ref() { Some(b) => if let Some(i) = b.mb { format!("Boss {}", MP[i].boss) } else { match b.ai { Some((c, s)) => format!("Ải {}, cửa {}", cg_name(c), s + 1), None => format!("Tháp tầng {}", b.n) } }, None => String::new() },
            Panel::Rank => "Bảng chiến lực".into(),
            Panel::Bag => "Kho pháp bảo".into(),
            Panel::Mine => "Khoáng mạch".into(),
            Panel::Garden => "Dược viên".into(),
            Panel::Alchemy => "Đan phòng".into(),
            Panel::Furnace => self.lo.as_ref().map_or("Luyện đan".into(), |l| format!("Luyện {}", rcp_name(l.i, l.t))),
            Panel::Pass => "Vượt ải".into(),
            Panel::Trade => "Thương hội".into(),
            Panel::Bank => "Tiền trang".into(),
            Panel::Quest => "Nhiệm vụ".into(),
            Panel::Hunt => "Lịch luyện".into(),
            Panel::Cau(_) => "Linh Tuyền chiêu mộ".into(),
            Panel::Luu => "Sao lưu và mã quà".into(),
            Panel::Don => "Thỉnh cầu các tông môn".into(),
            Panel::Dua => "Đua cá".into(),
            Panel::Xa => "Thám hiểm".into(),
            Panel::Den => "Đèn thần".into(),
            Panel::Ng => "Nghiên cứu".into(),
            Panel::Ban => "Trợ thủ".into(),
            Panel::Nen => "Nền bể".into(),
            Panel::Event => "Sự kiện".into(),
            Panel::Bubble => "Vớt bong bóng báu".into(),
            Panel::Dex => "Đồ giám".into(),
            Panel::Ptb => "Phi Thăng Bảng".into(),
            Panel::Realms => "Cảnh giới".into(),
            Panel::Tui(_) => "Túi đồ".into(),
            Panel::DeBa => if self.st.db.is_some() { "Đế Bá".into() } else { "Đế Bá thức tỉnh".into() },
            Panel::Army(_) => "Thủy quân".into(),
            Panel::Worlds => "Chinh phạt vị diện".into(),
            Panel::War => self.war.as_ref().map_or("Chinh phạt".into(), |w| format!("{}{}", WD[w.i].0, if w.sw { String::new() } else { format!(", ải {}", w.s + 1) })),
            Panel::Decide(i) => format!("Định đoạt {}", WD[*i].0),
            Panel::Tde => "Kỳ ngộ".into(),
            Panel::HMap(i) => MP[*i].n.into(),
            Panel::DongPhu => "Động phủ".into(),
            Panel::Wheel => "Vòng quay thiên mệnh".into(),
            Panel::Ach => "Thành tựu".into(),
            Panel::Market(_) => "Khu chợ".into(),
            Panel::None => String::new(),
        }
    }
    /// thân bảng kiểu cũ (vẽ bằng macroquad) đặt trong khung egui
    fn legacy_body(&mut self, x: f32, y: f32, w: f32) -> f32 {
        match self.panel.clone() { Panel::Lau(_) | Panel::Log => 0.0,
            Panel::Shop(t) => self.shop(t, x, y, w),
            Panel::List => self.list(x, y, w),
            Panel::Info(id) => self.info(&id, x, y, w),
            Panel::Breed => self.breed(x, y, w),
            Panel::Hatched(id) => self.hatched(&id, x, y, w),
            Panel::Food => self.foods(x, y, w),
            Panel::Help => self.help(x, y, w),
            Panel::Update => self.update_panel(x, y, w),
            Panel::Act => self.act_page(x, y, w),
            Panel::Tower => self.tower(x, y, w),
            Panel::Fight => self.fight(x, y, w),
            Panel::Rank => self.rank(x, y, w),
            Panel::Bag => self.bag_page(x, y, w),
            Panel::Mine => self.mine(x, y, w),
            Panel::Garden => self.garden(x, y, w),
            Panel::Alchemy => self.alchemy(x, y, w),
            Panel::Furnace => self.furnace(x, y, w),
            Panel::Pass => self.pass(x, y, w),
            Panel::Trade => self.trade(x, y, w),
            Panel::Bank => self.bank(x, y, w),
            Panel::Quest => self.quest(x, y, w),
            Panel::Hunt => self.hunt(x, y, w),
            Panel::Cau(i) => self.cau_page(i, x, y, w),
            Panel::Luu => self.luu(x, y, w),
            Panel::Don => self.don(x, y, w),
            Panel::Dua => self.dua_page(x, y, w),
            Panel::Xa => self.xa_page(x, y, w),
            Panel::Den => self.den(x, y, w),
            Panel::Ng => self.ng_page(x, y, w),
            Panel::Ban => self.ban(x, y, w),
            Panel::Nen => self.nen(x, y, w),
            Panel::Event => self.event_page(x, y, w),
            Panel::Bubble => self.bubble(x, y, w),
            Panel::Dex => self.dex(x, y, w),
            Panel::Ptb => self.ptb(x, y, w),
            Panel::Realms => self.realms(x, y, w),
            Panel::Tui(t) => self.tui(t, x, y, w),
            Panel::DeBa => self.deba(x, y, w),
            Panel::Army(k) => self.army(k, x, y, w),
            Panel::Worlds => self.worlds(x, y, w),
            Panel::War => self.war_page(x, y, w),
            Panel::Decide(i) => self.decide_page(i, x, y, w),
            Panel::Tde => self.tde_page(x, y, w),
            Panel::HMap(i) => self.hmap(i, x, y, w),
            Panel::DongPhu => self.dong_phu(x, y, w),
            Panel::Wheel => self.wheel(x, y, w),
            Panel::Ach => self.ach_page(x, y, w),
            Panel::Market(t) => self.market_page(t, x, y, w),
            Panel::None => 0.0,
        }
    }
    fn do_breed(&mut self, ia: usize, ib: usize, c: f64) {
            let ps = succ(&self.st.fish[ia], &self.st.fish[ib]);
            self.st.xu -= c;
            let ok = r() * 100.0 < ps;
            let hms = self.st.hatch_ms(); let bp = 1.0 + self.st.bon("p"); let al = 1.0 + 0.05 * self.st.dl("al") as f64;
            let mut tw = false;
            let (na, nb) = (self.st.fish[ia].n.clone(), self.st.fish[ib].n.clone());
            if ok {
                self.st.st_add("lai", 1.0);
                let mut e = kid(&self.st.fish[ia], &self.st.fish[ib]); e.t = now_ms() + hms; e.p = format!("{} và {}", na, nb);
                self.st.eggs.push(e);
                let (a, b) = (&self.st.fish[ia], &self.st.fish[ib]);
                tw = r() < (a.sv(4) + b.sv(4)) / 700.0 + if a.pn == "tinh" || b.pn == "tinh" { 0.06 } else { 0.0 } && self.st.room();
                if tw { let mut e = kid(a, b); e.t = now_ms() + hms; e.p = format!("{} và {}", na, nb); self.st.eggs.push(e); }
            }
            for j in [ia, ib] { let f = &mut self.st.fish[j]; f.cd = now_ms() + rest_ms(f, ok) / bp / al; if ok { f.ex = 5.0; } else { f.joy = (f.joy - 8.0).max(0.0); } }
            self.bmsg = if ok { if tw { "Sinh đôi! Được 2 viên linh noãn.".into() } else { "Kết đạo lữ thành công, đã có linh noãn. Linh noãn nở sau 60 giây.".into() } } else { format!("{} và {} kết đạo lữ thất bại, nghỉ một lúc rồi thử lại.", na, nb) };
            self.pick.clear(); self.st.save(); self.scroll = 0.0;
    }
    fn mini(&self, f: &Fish, x: f32, y: f32, size: f32) {
        let lk = look(f);
        self.g.fish(&f.k, &lk, x, y, size, 1.0, self.t + f.x * 10.0, 0.0, if f.ill.is_empty() { 1.0 } else { 0.7 });
    }

    fn foods(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let tr = t("TR");
        y += self.g.para(&format!("Giai đoạn {}: {}. Cá không ăn mồi cao hơn giai đoạn của mình, và chỉ ăn mồi kém hai bậc khi quá đói.", TN[self.ft], vs(&tr[self.ft])), x, y, 12.5, w, DIM) + 8.0;
        let mut keys: Vec<&str> = fo_keys().into_iter().filter(|k| fo_tier(k) == Some(self.ft) || fo_tier(k).is_none()).collect();
        keys.sort_by_key(|k| fo_tier(k).is_none());
        for k in keys {
            let q = fo(k);
            let tier = fo_tier(k);
            let usable = tier.map_or(true, |t| t <= self.st.max_tier());
            self.g.rrect(x, y, w, 54.0, 10.0, CARD);
            self.g.circ(x + 22.0, y + 27.0, 8.0, hex(vs(&q["m"])));
            self.g.text(vs(&q["n"]), x + 42.0, y + 22.0, 15.0, INK);
            let desc = if tier.is_none() { "Cá nào cũng ăn được, chữa đầy bụng".to_string() } else { format!("No +{}  Kinh nghiệm x{}  Vui +{}", vf(&q["no"]), vf(&q["gr"]), vf(&q["vui"])) };
            self.g.text(&desc, x + 42.0, y + 42.0, 11.5, DIM);
            let cur = self.st.fk == k;
            let lab = if !usable { need_t(tier.unwrap_or(0)) } else if cur { "Đang dùng".to_string() } else { format!("{} {}", fmt_num(vf(&q["c"])), CU[GT[tier.unwrap_or(0)]]) };
            if button(&self.g, &self.inp, x + w - 100.0, y + 10.0, 92.0, 34.0, &lab, usable && !cur, cur) {
                self.st.fk = k.to_string();
                self.say(format!("Đã chọn {}. Chạm vào bể để thả.", vs(&q["n"])));
                self.panel = Panel::None;
            }
            y += 60.0;
        }
        y - y0
    }

    fn shop(&mut self, tab: u8, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        match tab {
            0 => {
                let full = !self.st.fish_room();
                let ml = self.st.lv;
                let mut keys: Vec<&str> = sp_keys().into_iter().filter(|k| sp(k)["src"].is_null() || vs(&sp(k)["src"]).is_empty()).collect();
                keys.sort_by(|a, b| vf(&sp(a)["c"]).partial_cmp(&vf(&sp(b)["c"])).unwrap());
                for k in keys {
                    let s = sp(k);
                    let need = vf(&s["lv"]) as u32;
                    let unlocked = ml >= need;
                    self.g.rrect(x, y, w, 70.0, 10.0, CARD);
                    let tmp = Fish { k: k.into(), lv: 10, ..Default::default() };
                    self.g.fish(k, &look(&tmp), x + 42.0, y + 36.0, (vf(&s["s"]) as f32 * 0.55).min(26.0), 1.0, self.t, 0.0, if unlocked { 1.0 } else { 0.35 });
                    self.g.text(vs(&s["n"]), x + 86.0, y + 27.0, 16.0, INK);
                    let d = if unlocked { format!("Giá trị {}", fmt_num(vf(&s["c"]))) } else { format!("Cần tông cấp {}", need) };
                    self.g.text(&d, x + 86.0, y + 49.0, 12.5, DIM);
                    let c = vf(&s["c"]);
                    let lab = if full { "Bể đầy".to_string() } else { fmt_num(c) };
                    if button(&self.g, &self.inp, x + w - 96.0, y + 17.0, 88.0, 36.0, &lab, !full && unlocked && self.st.xu >= c, false) {
                        self.st.xu -= c;
                        let f = Fish::new(k);
                        self.st.alb.entry(format!("{}0", k)).or_insert(1);
                        self.say(format!("{} gia nhập tông môn, đặt tên {}.", vs(&s["n"]), f.n));
                        self.st.fish.push(f); let ni = self.st.fish.len() - 1; self.st.put_new(ni);
                        self.st.save();
                    }
                    y += 78.0;
                }
            }
            1 => {
                let med = t("MED");
                for n in 0..4usize {
                    let m = &med[n];
                    let c = vf(&m[1]);
                    self.g.rrect(x, y, w, 76.0, 10.0, CARD);
                    self.g.text(&format!("{}  (có {})", vs(&m[0]), self.st.med[n]), x + 12.0, y + 24.0, 15.0, INK);
                    for (i, l) in self.g.wrap(vs(&m[2]), 12.0, w - 120.0).iter().enumerate() { self.g.text(l, x + 12.0, y + 44.0 + i as f32 * 15.0, 12.0, DIM); }
                    let ok = n <= self.st.max_tier();
                    if button(&self.g, &self.inp, x + w - 96.0, y + 20.0, 88.0, 36.0, &if ok { fmt_num(c) } else { "Chưa mở".into() }, ok && self.st.xu >= c, false) {
                        self.st.xu -= c; self.st.med[n] += 1; self.say(format!("Đã mua {}.", vs(&m[0]))); self.st.save();
                    }
                    y += 84.0;
                }
                y += self.g.para("Muốn dùng thuốc, chạm vào con cá trong bể hoặc trong Đệ tử.", x, y, 12.5, w, DIM);
            }
            3 => {
                let tt = self.st.max_tier(); let g = GT[tt];
                y += self.g.para(&format!("Đồ giai đoạn {} (theo cá mạnh nhất). Rương có: linh thạch, pháp bảo, đan dược, vật liệu.", TN[tt]), x, y, 12.5, w, DIM) + 6.0;
                let c1 = U[tt] * 14.0; let c2 = 6.0 + tt as f64 * 5.0;
                if button(&self.g, &self.inp, x, y, w, 42.0, &format!("Mở Rương {}, {} {}", TN[tt], fmt_num(c1), CU[g]), self.st.bal(g) >= c1, false) { self.st.pay_l(c1, g); let m = self.st.chest(tt, false); self.say(format!("Mở rương được {}!", m)); self.st.save(); }
                y += 50.0;
                if button(&self.g, &self.inp, x, y, w, 42.0, &format!("Mở Rương {} thượng hạng, {} ngọc", TN[tt], c2), self.st.ngoc >= c2, true) { self.st.ngoc -= c2; let m = self.st.chest(tt, true); self.say(format!("Mở rương được {}!", m)); self.st.save(); }
                y += 54.0;
                y += self.forge_ui(tt, x, y, w);
            }
            _ => {
                let c = self.st.expand_cost();
                self.g.rrect(x, y, w, 80.0, 10.0, CARD);
                self.g.text("Mở rộng bể", x + 12.0, y + 26.0, 16.0, INK);
                let d = if self.st.cap >= 24 { "Bể đã rộng tối đa (24 chỗ)".to_string() } else { format!("Sức chứa {} → {} chỗ (cá và linh noãn)", self.st.cap, self.st.cap + 1) };
                self.g.text(&d, x + 12.0, y + 50.0, 12.5, DIM);
                if button(&self.g, &self.inp, x + w - 106.0, y + 22.0, 98.0, 36.0, &fmt_num(c), self.st.cap < 24 && self.st.xu >= c, false) {
                    self.st.xu -= c; self.st.cap += 1; self.st.st_add("expand", 1.0); self.say(format!("Bể giờ chứa được {} chỗ.", self.st.cap)); self.st.save();
                }
                y += 92.0;
                self.g.rrect(x, y, w, 56.0, 10.0, CARD);
                self.g.text("Máy cho ăn", x + 12.0, y + 22.0, 15.0, INK); self.g.text("Tự thả mồi đúng giai đoạn ở mọi hồ khi cá đói", x + 12.0, y + 42.0, 11.5, DIM);
                if button(&self.g, &self.inp, x + w - 106.0, y + 10.0, 98.0, 36.0, if self.st.feeder > 0 { "Đã có" } else { "400" }, self.st.feeder == 0 && self.st.xu >= 400.0, false) { self.st.xu -= 400.0; self.st.feeder = 1; self.say("Đã lắp máy cho ăn."); self.st.save(); }
                y += 64.0;
                self.g.text("Các hồ", x, y + 16.0, 16.0, GOLD); y += 24.0;
                for (k, c, n, d) in TS {
                    let own = self.st.own(k);
                    self.g.rrect(x, y, w, 62.0, 10.0, CARD);
                    self.g.text(&format!("{} ({} chỗ)", tk_name(k), if own { self.st.cap_t(k) as u32 } else { n }), x + 12.0, y + 22.0, 15.0, INK);
                    for (j, l) in self.g.wrap(d, 11.5, w - 130.0).iter().enumerate() { self.g.text(l, x + 12.0, y + 40.0 + j as f32 * 13.0, 11.5, DIM); }
                    if button(&self.g, &self.inp, x + w - 106.0, y + 13.0, 98.0, 36.0, &if own { "Đã có".into() } else { fmt_num(c) }, !own && self.st.xu >= c, false) { if self.st.buy_tank(k) { self.say(format!("Đã mở {}. Chạm thẻ hồ trên bể để chuyển qua lại.", tk_name(k))); self.st.save(); } }
                    y += 68.0;
                }
                if self.st.own("lon") { if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Mở rộng Ngoại môn thêm 10 chỗ, 2.500 (đang {}/50)", self.st.cap_t("lon")), self.st.cap_t("lon") < 50 && self.st.xu >= 2500.0, false) { self.st.grow_lon(); self.st.save(); } y += 48.0; }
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
            self.g.rrect(x, y, w, 78.0, 10.0, CARD);
            self.mini(f, x + 42.0, y + 40.0, (vf(&sp(&f.k)["s"]) as f32 * 0.5).min(24.0));
            self.g.text(&format!("{}  ·  {}", f.n, sp_name(&f.k)), x + 86.0, y + 22.0, 15.0, INK);
            let cw = rank_chip(&self.g, x + 86.0, y + 30.0, f.rk());
            let rl = format!("Cấp {} · {}", f.lv, f.realm());
            let rl = if self.g.tw(&rl, 12.5) > w - 100.0 - cw { format!("Cấp {} · {}", f.lv, cg_name(f.cg)) } else { rl };
            self.g.text(&rl, x + 92.0 + cw, y + 45.0, 12.5, GOLD);
            self.g.text(md, x + 86.0, y + 68.0, 12.0, if bad { RED } else { GREEN });
            if clicked(&self.inp, x, y, w, 78.0) { open = Some(f.id.clone()); }
            y += 86.0;
        }
        if let Some(id) = open { self.itab = 0; self.open(Panel::Info(id)); }
        y - y0
    }

    fn radar(&self, f: &Fish, cx: f32, cy: f32, r: f32) {
        let g = &self.g;
        let mx = (0..6).map(|i| f.sv(i)).fold(60.0, f64::max) as f32;
        let pt = |i: usize, rr: f32| { let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 3.0; vec2(cx + a.cos() * rr, cy + a.sin() * rr) };
        for k in 1..=3 { for i in 0..6 { let a = pt(i, r * k as f32 / 3.0); let b = pt((i + 1) % 6, r * k as f32 / 3.0); g.line(a.x, a.y, b.x, b.y, 1.0, Color::new(0.79, 0.64, 0.36, 0.35)); } }
        let col = alpha(hex(vs(&t("LE")[&f.le][1])), 0.75);
        for i in 0..6 { let a = pt(i, r * 0.12 + r * 0.88 * f.sv(i) as f32 / mx); let b = pt((i + 1) % 6, r * 0.12 + r * 0.88 * f.sv((i + 1) % 6) as f32 / mx); g.tri(vec2(cx, cy), a, b, col); }
        for i in 0..6 {
            let p = pt(i, r + 18.0);
            let l = format!("{} {}", f.sv(i), SN[i]);
            let w = g.tw(&l, 12.0);
            let xx = if i == 0 || i == 3 { p.x - w / 2.0 } else if i < 3 { p.x - 6.0 } else { p.x - w + 6.0 };
            g.text(&l, xx, p.y + 4.0, 12.0, INK);
        }
    }

    fn info(&mut self, id: &str, x: f32, y0: f32, w: f32) -> f32 {
        let Some(i) = self.st.find(id) else { self.panel = Panel::None; return 0.0 };
        let mut y = y0;
        let f = self.st.fish[i].clone();
        let cx = x + w / 2.0;
        self.g.circ(cx, y + 64.0, 62.0, Color::new(0.2, 0.45, 0.45, 0.25));
        if f.rk() >= 2 { self.g.circ(cx, y + 64.0, 66.0, alpha(rk_color(f.rk()), 0.12)); }
        if !f.hh.is_empty() && f.ng == 0 { y += 40.0; self.g.nguoi(&f.k, &look(&f), &nguoi::dang(&f), cx, y + 60.0, 56.0, 1.0, self.t, 0.0, if f.ill.is_empty() { 1.0 } else { 0.75 }, 0.0); y += 22.0; }
        else { self.g.fish(&f.k, &look(&f), cx, y + 64.0, (vf(&sp(&f.k)["s"]) as f32 * 1.5).min(46.0) * [0.8, 0.9, 1.0][f.stage()], 1.0, self.t * 0.8, (self.t * 0.7).sin() * 0.08, if f.ill.is_empty() { 1.0 } else { 0.75 }); }
        y += 136.0;
        // nhãn
        let mut cxx = x;
        cxx += rank_chip(&self.g, cxx, y, f.rk()) + 6.0;
        if let Some(b) = f.bd_v() { cxx += chip(&self.g, cxx, y, &format!("Dị tướng: {}", vs(&b["n"])), if f.bd_bad() { hex("#7a3a34") } else { hex("#3a6a8a") }, INK) + 6.0; }
        let _ = cxx;
        y += 28.0;
        y += self.g.para(&format!("{} · {} · Cấp {} · cỡ {}%", f.realm(), STAGE[f.stage()], f.lv, (f.g.as_ref().map_or(1.0, |g| g.z) * 100.0).round()), x, y - 2.0, 14.0, w, GOLD) + 6.0;
        let xn = if f.full9() { if f.cg >= CG_MAX { "Đầy kinh nghiệm, đã tới đỉnh cảnh giới. Có thể phi thăng ở mục Chỉ số.".to_string() } else { format!("Đầy kinh nghiệm, cần đột phá {}", cg_name(f.cg + 1)) } }
            else { format!("{}/{} · mỗi giây +{:.1}", fmt_num(f.xp.floor()), fmt_num(f.need()), self.st.exp_rate(i)) };
        bar(&self.g, x, y, w, "Kinh nghiệm", (f.xp / f.need()) as f32, hex("#c9a45c"), &xn); y += 48.0;
        match self.itab {
            1 => {
                let le = &t("LE")[&f.le];
                let mut cxx = x;
                cxx += chip(&self.g, cxx, y, &format!("Linh căn {}", vs(&le[0])), hex(vs(&le[1])), Color::new(0.1, 0.08, 0.06, 1.0)) + 6.0;
                if !f.le2.is_empty() { let l2 = &t("LE")[&f.le2]; chip(&self.g, cxx, y, &format!("Song linh căn {}", vs(&l2[0])), hex(vs(&l2[1])), Color::new(0.1, 0.08, 0.06, 1.0)); }
                y += 26.0;
                self.g.text(&format!("Chiến lực {}", fmt_num(f.cp())), x, y + 16.0, 16.0, INK);
                y += 30.0;
                self.radar(&f, cx, y + 100.0, 72.0);
                y += 210.0;
                if let Some(b) = f.bd_v() {
                    self.g.text(&format!("Dị tướng: {}", vs(&b["n"])), x, y + 16.0, 15.0, GOLD); y += 22.0;
                    y += self.g.para(&format!("{}.", vs(&b["d"])), x, y, 13.0, w, INK) + 8.0;
                }
                let pn = &t("PN")[&f.pn];
                self.g.text(&format!("Tính cách: {}", vs(&pn[0])), x, y + 16.0, 15.0, GOLD); y += 22.0;
                y += self.g.para(&format!("{}.", vs(&pn[1])), x, y, 13.0, w, INK) + 8.0;
                let xs: Vec<&str> = f.g.as_ref().map_or(vec![], |g| g.x.chars().filter_map(|c| t("XN")[c.to_string()].as_str()).collect());
                if !xs.is_empty() { self.g.text("Ngoại hình", x, y + 16.0, 15.0, GOLD); y += 22.0; y += self.g.para(&xs.join(", "), x, y, 13.0, w, INK) + 8.0; }
                y = self.skills_eq(i, x, y, w);
                y = self.bloodline(i, x, y, w);
                y += self.g.para(&format!("Linh căn {} khắc {}. Linh căn {} sinh {}.", vs(&le[0]), vs(&t("LE")[vs(&t("LK")[&f.le])][0]), vs(&le[0]), vs(&t("LE")[vs(&t("SINH")[&f.le])][0])), x, y, 13.0, w, DIM) + 8.0;
            }
            2 => {
                self.g.title_text(&format!("{}{}", if f.hl > 0 { "Chân Long, " } else { "" }, f.realm()), x, y + 20.0, 19.0, GOLD); y += 32.0;
                let bw = (w - 10.0) / 2.0;
                if button(&self.g, &self.inp, x, y, bw, 40.0, if f.bq > 0 { "Xuất quan" } else { "Bế quan (kinh nghiệm x3)" }, true, f.bq > 0) {
                    let ff = &mut self.st.fish[i]; ff.bq = if ff.bq > 0 { 0 } else { 1 }; ff.zz = 0.0;
                    let m = if ff.bq > 0 { format!("{} bắt đầu bế quan tu luyện.", ff.n) } else { format!("{} xuất quan.", ff.n) }; self.say(m); self.st.save();
                }
                if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 40.0, if self.st.tk_off > 0 { "Tự độ kiếp: tắt" } else { "Tự độ kiếp: bật" }, true, false) { self.st.tk_off = 1 - self.st.tk_off.min(1); self.st.save(); }
                y += 48.0;
                if f.cg == 0 {
                    y += self.g.para("Đạt cấp 10 là cá trưởng thành, kết đạo lữ được và bước vào cảnh giới Khấu Cung. Sau đó cứ đầy kinh nghiệm ở cấp x9 thì thiên kiếp giáng xuống để lên cảnh giới mới.", x, y, 13.0, w, INK) + 10.0;
                } else if f.cg < CG_MAX {
                    let (cost, cg_) = brk(f.cg); let p = self.st.kp_p(i);
                    let cs = format!("{} {}", fmt_num(cost), CU[cg_]);
                    let rd = f.full9();
                    let gt = self.st.gate(f.cg);
                    let gi = ["Hạ giới", "Trung giới", "Thượng giới", "Tiên giới"];
                    let txt = format!("{}{}Tỉ lệ vượt qua {}%, vượt qua mới tốn {}.",
                        if gt { format!("Muốn phi thăng {} phải phá xong ải {} (Vượt ải). ", gi[(self.st.my_g() + 1).min(3)], cg_name(f.cg)) } else { String::new() },
                        if rd { if gt { String::new() } else if self.st.bal(cg_) < cost { format!("Đầy kinh nghiệm rồi, cần {} để độ kiếp. ", cs) } else if self.st.tk_off > 0 { "Đã đủ điều kiện độ kiếp. ".into() } else { "Thiên kiếp sắp giáng xuống. ".into() } }
                        else { format!("Đầy kinh nghiệm ở cấp {} thì thiên kiếp tự giáng xuống để lên {}. ", f.cg * 10 + 9, cg_name(f.cg + 1)) }, p, cs);
                    y += self.g.para(&txt, x, y, 13.0, w, INK) + 8.0;
                    if self.st.tk_off > 0 && rd {
                        if button(&self.g, &self.inp, x, y, w, 44.0, &format!("Độ kiếp ngay, {}", cs), self.st.kp_ok(i) && self.kp.is_none(), true) { self.panel = Panel::None; self.kiep(i); }
                        y += 52.0;
                    }
                    // đan tự luyện
                    let q = f.tier();
                    for tt in 0..=q { for (d, nm) in [("tu", "Tu vi đan"), ("pha", "Phá Cảnh Đan"), ("the", "Thối Thể Đan")] {
                        let n = self.st.has(d, tt); if n <= 0 { continue; }
                        let ok = match d { "tu" => !f.full9() && f.lv < 459, "pha" => tt == q && f.hk == 0, _ => true };
                        if button(&self.g, &self.inp, x, y, w, 38.0, &format!("Dùng {} (còn {})", good_name(d, tt), n), ok, false) { let m = self.st.use_pill(i, d, tt); self.say(m); self.st.save(); }
                        let _ = nm; y += 44.0;
                    } }
                } else {
                    y += self.g.para("Đã thành Chân Tiên, bất tử bất diệt.", x, y, 13.0, w, INK) + 8.0;
                }
                // đan dược
                self.g.text("Đan dược (ngọc)", x, y + 16.0, 15.0, GOLD); y += 24.0;
                let dan = t("DAN");
                for k in 1..7usize {
                    let d = &dan[k]; let c = vf(&d[3]);
                    let ok = self.st.ngoc >= c && !(k == 1 && (f.full9() || f.lv >= 459)) && !(k == 5 && f.hk > 0) && !(k == 6 && !f.bd_bad());
                    self.g.rrect(x, y, w, 46.0, 9.0, CARD);
                    self.g.text(vs(&d[0]), x + 10.0, y + 19.0, 14.0, INK);
                    self.g.text(vs(&d[1]), x + 10.0, y + 37.0, 11.5, DIM);
                    if button(&self.g, &self.inp, x + w - 88.0, y + 7.0, 80.0, 32.0, &format!("{} ngọc", c), ok, false) { let m = self.st.dan(i, k); self.say(m); self.st.save(); }
                    y += 52.0;
                }
                if f.cg > 4 && f.rk() < 6 {
                    let c = 10.0 + 10.0 * f.rk() as f64;
                    self.g.text("Niết bàn trùng sinh", x, y + 18.0, 15.0, GOLD); y += 24.0;
                    y += self.g.para(&format!("Lên {}, mọi chỉ số +10, nhưng tu lại từ cấp 1.", rk_name(f.rk() + 1)), x, y, 12.5, w, DIM) + 4.0;
                    if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Niết bàn, {} ngọc", c), self.st.ngoc >= c, false) { let m = self.st.rebirth(i); self.say(m); self.st.save(); }
                    y += 48.0;
                }
                if f.cg > 8 && f.hl == 0 {
                    self.g.text("Hóa Rồng", x, y + 18.0, 15.0, GOLD); y += 24.0;
                    if f.rk() > 3 { if button(&self.g, &self.inp, x, y, w, 40.0, "Vượt Long Môn hóa rồng (sức mạnh x1,5), 50 ngọc", self.st.ngoc >= 50.0, false) { let m = self.st.dragon(i); self.say(m); self.st.save(); } y += 48.0; }
                    else { y += self.g.para("Cần cá từ Đế phẩm trở lên.", x, y, 12.5, w, DIM) + 6.0; }
                }
                let gi = t("GI"); let gg = self.st.my_g();
                self.g.text(&format!("{} · {}", vs(&gi[gg][0]), vs(&gi[gg][1])), x, y + 16.0, 15.0, GOLD); y += 26.0;
                for c in (vi(&gi[gg][2]) as u32)..=(vi(&gi[gg][3]) as u32) {
                    let col = if c < f.cg { GREEN } else if c == f.cg { GOLD } else { DIM };
                    self.g.text(&format!("{}  ·  cấp {}", cg_name(c), c * 10), x + 8.0, y + 14.0, 13.0, col);
                    y += 20.0;
                }
                y += 6.0;
            }
            _ => {
                let (md, desc, bad) = f.mood();
                self.g.text(md, x, y + 15.0, 15.0, if bad { RED } else { GREEN }); y += 20.0;
                y += self.g.para(&format!("{} {}.", desc, STAGE[f.stage()]), x, y, 12.5, w, DIM) + 8.0;
                bar(&self.g, x, y, w, "Độ no", f.hg / 100.0, if f.hg > 100.0 { hex("#d9542b") } else { hex("#e8a050") }, ""); y += 26.0;
                bar(&self.g, x, y, w, "Vui vẻ", f.joy / 100.0, hex("#d07a78"), ""); y += 26.0;
                let b = f.bl(); let bl = [0.0f32, 30.0, 100.0, 250.0, 500.0]; let bn = t("BN");
                let bv = if b > 3 { 1.0 } else { (f.tm - bl[b]) / (bl[b + 1] - bl[b]) };
                bar(&self.g, x, y, w, "Thân mật", bv, hex("#a596dc"), &if b < 4 { format!("{}, còn {} điểm nữa tới {}", vs(&bn[b]), (bl[b + 1] - f.tm).ceil(), vs(&bn[b + 1])) } else { format!("{}, đã thân hết mức", vs(&bn[b])) }); y += 48.0;
                // chơi cùng
                self.g.text(&format!("Chơi cùng {}", f.n), x, y + 16.0, 15.0, GOLD); y += 26.0;
                let acts = [("pet", 30.0), ("talk", 45.0), ("hand", 60.0), ("show", 120.0), ("ball", 60.0), ("light", 60.0)];
                let bw = (w - 10.0) / 2.0;
                for (j, (k, cd)) in acts.iter().enumerate() {
                    let q = &t("ACT")[*k];
                    let left = (f.cdn.get(*k).copied().unwrap_or(0.0) - now_ms()) / 1000.0;
                    let lab = if left > 0.0 { format!("{} (chờ {}s)", vs(&q[0]), left.ceil()) } else { format!("{} · {}", vs(&q[0]), vs(&q[1])) };
                    let bx = x + (j % 2) as f32 * (bw + 10.0); let by = y + (j / 2) as f32 * 50.0;
                    if button(&self.g, &self.inp, bx, by, bw, 42.0, &lab, left <= 0.0, false) { let m = self.act(i, k, *cd); self.say(m); }
                }
                y += 154.0;
                // thuốc
                let med = t("MED");
                let mut any_med = false;
                for n in 0..7usize {
                    let usable = if n == 0 { f.lv < 10 && !f.ill.is_empty() } else { self.st.med[n] > 0 && f.tier() <= n };
                    if !usable { continue; }
                    if !any_med { self.g.text(if f.ill.is_empty() { "Đan hồi phục" } else { "Thuốc" }, x, y + 16.0, 15.0, GOLD); y += 26.0; any_med = true; }
                    let have = self.st.med[n];
                    let c = vf(&med[n][1]);
                    let lab = if have > 0 { format!("Dùng {} (còn {})", vs(&med[n][0]), have) } else { format!("Mua và dùng {} · {}", vs(&med[n][0]), fmt_num(c)) };
                    if button(&self.g, &self.inp, x, y, w, 40.0, &lab, have > 0 || self.st.xu >= c, false) {
                        if have == 0 { self.st.xu -= c; self.st.med[n] += 1; }
                        let m = self.st.use_med(i, n); self.say(m); self.st.save();
                    }
                    y += 48.0;
                }
                // tên và hồ
                let bw2 = (w - 10.0) / 2.0;
                if button(&self.g, &self.inp, x, y, bw2, 40.0, "Đổi tên", true, false) { self.ask_open(AskK::Fish(f.id.clone()), format!("Đặt tên mới cho {}", f.n), f.n.clone()); } if false { let n = new_name(&f.n); self.st.fish[i].n = n.clone(); self.say(format!("Đã đổi tên thành {}.", n)); self.st.save(); }
                if button(&self.g, &self.inp, x + bw2 + 10.0, y, bw2, 40.0, if f.hh.is_empty() { "Hóa hình ở mục Chỉ số" } else if f.ng > 0 { "Hiện nhân dạng" } else { "Về nguyên hình cá" }, !f.hh.is_empty(), false) { let q = &mut self.st.fish[i]; q.ng = if q.ng > 0 { 0 } else { 1 }; self.st.save(); }
                y += 48.0;
                if !away(&f) {
                    let here = State::home(&f).to_string();
                    let ts: Vec<&str> = ["chinh", "lon", "con"].into_iter().filter(|t| *t != here && self.st.own(t)).collect();
                    for t in ts {
                        let ok = self.st.cnt(t) < self.st.cap_t(t) && !(t == "con" && f.stage() > 1);
                        if button(&self.g, &self.inp, x, y, w, 38.0, &format!("Chuyển sang {} ({}/{})", tk_name(t), self.st.cnt(t), self.st.cap_t(t)), ok, false) { self.st.fish[i].tk = t.into(); self.say(format!("{} đã sang {}.", f.n, tk_name(t))); self.st.save(); }
                        y += 44.0;
                    }
                }
                // bán
                y += 10.0;
                let confirm = self.sell_confirm.as_ref().map_or(false, |(cid, _)| *cid == f.id);
                let lab = if confirm { format!("Chạm lần nữa để tiễn {}", f.n) } else { format!("Tiễn xuống núi, nhận {} hạ thạch", fmt_num(f.worth())) };
                if button(&self.g, &self.inp, x, y, w, 40.0, &lab, self.st.fish.len() > 1, confirm) {
                    if confirm {
                        let v = self.st.sell(i); self.sell_confirm = None;
                        self.say(format!("{} đã xuống núi, tông môn nhận lễ tạ {} hạ thạch.", f.n, fmt_num(v)));
                        self.open(Panel::List); self.st.save();
                    } else { self.sell_confirm = Some((f.id.clone(), 4.0)); }
                }
                y += 48.0;
            }
        }
        y - y0
    }

    /// tuyệt kỹ và pháp bảo của cá
    fn skills_eq(&mut self, i: usize, x: f32, mut y: f32, w: f32) -> f32 {
        let f = self.st.fish[i].clone();
        let h = f.hb.min(6) as usize;
        self.g.text(&format!("Căn cốt: bậc {}", HB[h]), x, y + 16.0, 15.0, hex(HBC[h])); y += 24.0;
        y += self.g.para(&format!("Chiến lực +{}%. Bản nguyên có được khi chinh phạt vị diện, bạn đang có {}.", h * 22, fmt_num(self.st.bn)), x, y, 12.5, w, DIM) + 4.0;
        if h < 6 { if button(&self.g, &self.inp, x, y, w, 36.0, &format!("Thăng lên bậc {}, {} bản nguyên", HB[h + 1], fmt_num(HBX[h])), self.st.bn >= HBX[h], false) { if self.st.hb_up(i) { self.say(format!("{} thăng căn cốt lên bậc {}!", f.n, HB[h + 1])); self.st.save(); } } y += 44.0; }
        if f.cg + 4 >= PTC {
            self.g.text("Phi thăng", x, y + 16.0, 15.0, GOLD); y += 24.0;
            y += self.g.para(&format!("Đệ tử rời tông môn bay lên thượng giới, tên khắc lên Phi Thăng Bảng. Tông môn nhận {} Tiên duyên: mỗi điểm cho mọi đệ tử kinh nghiệm +3%, sức mạnh, máu, linh lực +2% vĩnh viễn.", State::pt_td(&f)), x, y, 12.5, w, DIM) + 4.0;
            let why = self.st.pt_why(i); let cf = self.sell_confirm.as_ref().map_or(false, |(c, _)| *c == format!("pt{}", f.id));
            if button(&self.g, &self.inp, x, y, w, 40.0, &if !why.is_empty() { why.clone() } else if cf { "Bấm lần nữa để phi thăng".into() } else { "Phi thăng".into() }, why.is_empty(), cf) {
                if cf { if self.kp.is_none() && self.kiep_pt(i) { self.sell_confirm = None; return y; } } else { self.sell_confirm = Some((format!("pt{}", f.id), 5.0)); }
            }
            y += 48.0;
        }
        if !f.hh.is_empty() {
            self.g.text(&format!("Hóa hình: {}", hh_name(&f.hh)), x, y + 16.0, 15.0, GOLD); y += 24.0;
            y += self.g.para(&format!("Làm chủ tướng thủy quân: {}.", HH.iter().find(|h| h.0 == f.hh).map_or("", |h| h.2).to_lowercase()), x, y, 12.5, w, DIM) + 6.0;
            if button(&self.g, &self.inp, x, y, w, 38.0, if nguoi::nu(&f) { "Đổi sang dáng nam" } else { "Đổi sang dáng nữ" }, true, false) { self.st.fish[i].gt = if nguoi::nu(&f) { 1 } else { 2 }; self.st.save(); } y += 46.0;
        } else if f.cg >= 5 {
            self.g.text("Hóa hình nhân dạng", x, y + 16.0, 15.0, GOLD); y += 24.0;
            y += self.g.para(&format!("Chọn vai trò, thiên kiếp sẽ giáng xuống. Tốn {} hạ thạch và {} ngọc, tỉ lệ thành {}%. Chọn rồi không đổi được.", fmt_num(HH_COST.0), HH_COST.1, self.st.hh_p(i).round()), x, y, 12.5, w, DIM) + 4.0;
            let ok = self.st.xu >= HH_COST.0 && self.st.ngoc >= HH_COST.1 && f.ill.is_empty() && self.kp.is_none();
            let cw = w / 5.0; for (j, (k, n, _)) in HH.iter().enumerate() { let cx = x + cw * (j as f32 + 0.5); self.g.rrect(cx - cw / 2.0 + 2.0, y, cw - 4.0, 134.0, 8.0, Color::new(0.10, 0.24, 0.28, 0.9)); let mut m = f.clone(); m.hh = k.to_string(); self.g.nguoi(&f.k, &look(&f), &nguoi::dang(&m), cx + 5.0, y + 62.0, 27.0, 1.0, self.t + j as f32 * 1.3, 0.0, 1.0, 0.0); self.g.text_c(n, cx, y + 127.0, 10.5, GOLD); } y += 142.0;
            if button(&self.g, &self.inp, x, y, w, 36.0, if nguoi::nu(&f) { "Đang xem dáng nữ, bấm để đổi sang nam" } else { "Đang xem dáng nam, bấm để đổi sang nữ" }, true, false) { self.st.fish[i].gt = if nguoi::nu(&f) { 1 } else { 2 }; self.st.save(); } y += 44.0;
            for (k, n, d) in HH { if button(&self.g, &self.inp, x, y, w, 38.0, &format!("{}: {}", n, d), ok, false) { self.kiep_hh(i, k); return y; } y += 44.0; }
        } else { y += self.g.para("Hóa hình nhân dạng: đạt Tráng Thọ (cấp 50) là hóa hình được.", x, y, 12.5, w, DIM) + 6.0; }
        self.g.text("Pháp bảo", x, y + 16.0, 15.0, GOLD); y += 24.0;
        for k in 0..3usize {
            let l = match f.eq.get(&k.to_string()) { Some(e) => format!("{}{}: {} +{}", EQN[k], if e.p > 0 { format!(" +{}", e.p) } else { String::new() }, rk_name(e.r), e.val()), None => format!("{}: chưa có", EQN[k]) };
            self.g.text(&l, x + 8.0, y + 22.0, 13.0, INK);
            if let Some(e) = f.eq.get(&k.to_string()) {
                if e.p < 15 {
                    let c = en_x(e); let p = en_p(e);
                    if button(&self.g, &self.inp, x + w - 150.0, y, 150.0, 34.0, &format!("Cường hóa {}% · {}", p, fmt_num(c)), self.st.xu >= c, false) {
                        self.st.xu -= c; let ok = r() * 100.0 < p; let e = self.st.fish[i].eq.get_mut(&k.to_string()).unwrap();
                        if ok { e.p += 1; let p2 = e.p; self.say(format!("{} cường hóa thành công, lên +{}!", EQN[k], p2)); } else { self.say(format!("Cường hóa thất bại, {} vẫn giữ nguyên.", EQN[k].to_lowercase())); }
                        self.st.save();
                    }
                } else { self.g.text("Tối đa", x + w - 60.0, y + 22.0, 12.0, GOLD); }
            }
            y += 40.0;
        }
        if button(&self.g, &self.inp, x, y + 4.0, w, 38.0, &format!("Trang bị đồ tốt nhất (kho có {})", self.st.bag.len()), !self.st.bag.is_empty(), false) { self.st.equip_best(i); self.say(format!("{} đã trang bị pháp bảo tốt nhất.", f.n)); self.st.save(); }
        y += 50.0;
        let kfn = if f.kf.is_empty() { "chưa học".to_string() } else { vs(&t("KF")[&f.kf][0]).to_string() };
        self.g.text(&format!("Công pháp: {}", kfn), x, y + 16.0, 15.0, GOLD); y += 24.0;
        if !f.kf.is_empty() { y += self.g.para(vs(&t("KF")[&f.kf][1]), x, y, 12.5, w, INK) + 4.0; }
        let owned: Vec<String> = self.st.kf.keys().cloned().collect();
        if owned.is_empty() { y += self.g.para("Mua công pháp ở Khu chợ, gian Kinh.", x, y, 12.0, w, DIM) + 4.0; }
        for k in owned { if button(&self.g, &self.inp, x, y, w, 36.0, &format!("Học {}", vs(&t("KF")[&k][0])), f.kf != k, false) { self.st.fish[i].kf = k.clone(); self.st.save(); } y += 42.0; }
        let ofs: Vec<String> = self.st.of.keys().cloned().collect();
        if !ofs.is_empty() { self.g.text(&format!("Trang phục: {}", if f.o.is_empty() { "chưa mặc".to_string() } else { vs(&t("OF")[&f.o][0]).to_string() }), x, y + 16.0, 15.0, GOLD); y += 24.0; }
        for k in ofs { let on = f.o == k; if button(&self.g, &self.inp, x, y, w, 36.0, &if on { format!("Cởi {}", vs(&t("OF")[&k][0]).to_lowercase()) } else { format!("Mặc {}", vs(&t("OF")[&k][0])) }, true, on) { self.st.fish[i].o = if on { String::new() } else { k.clone() }; self.st.save(); } y += 42.0; }
        y += 6.0;
        self.g.text("Tuyệt kỹ", x, y + 16.0, 15.0, GOLD); y += 22.0;
        y += self.g.para("Đủ nộ, cá tung lần lượt từng tuyệt kỹ đang dùng. Tuyệt kỹ tung ngay sau tuyệt kỹ của hành sinh ra nó được cộng 25%, nối chuỗi tối đa 75%.", x, y, 12.0, w, DIM) + 6.0;
        let cur = sk_set(&f);
        for (sl, name) in [("L", "Linh căn"), ("R", "Cảnh giới"), ("B", "Huyết mạch")] {
            self.g.text(name, x, y + 15.0, 13.5, GOLD); y += 20.0;
            let all = sk_all(sl);
            let list: Vec<&str> = match sl {
                "L" => all.into_iter().filter(|k| k.starts_with(&f.le) || (!f.le2.is_empty() && k.starts_with(&f.le2))).collect(),
                "R" => { let ok: Vec<&str> = all.iter().copied().filter(|k| sk_ok(&f, k)).collect(); let nx = all.iter().copied().find(|k| !sk_ok(&f, k)); ok.into_iter().chain(nx).collect() }
                _ => all.into_iter().filter(|k| sk_ok(&f, k)).collect(),
            };
            if list.is_empty() { y += self.g.para(if f.hm.is_some() { "Huyết mạch này chưa có tuyệt kỹ riêng, từ Linh huyết trở lên mới có." } else { "Chưa có huyết mạch. Rút ở Hỗn Độn Trì để có tuyệt kỹ huyết mạch." }, x, y, 12.0, w, DIM) + 4.0; }
            for k in list {
                let ok = sk_ok(&f, k); let on = cur.iter().any(|c| c == k);
                let el = sk_el(k);
                let col = hex(vs(&t("LE")[el][1]));
                let desc = format!("{} · {}.{}", vs(&t("ELN")[el]), sk_desc(k), if ok { String::new() } else { format!(" {}.", sk_req(k)) });
                let lines = self.g.wrap(&desc, 11.5, w - 110.0);
                let h = 24.0 + lines.len() as f32 * 15.0;
                self.g.rrect(x, y, w, h, 8.0, alpha(CARD, if ok { 1.0 } else { 0.5 }));
                self.g.rect(x, y + 4.0, 4.0, h - 8.0, col);
                self.g.text(&format!("{}{}", sk_name(k), if f.sk_i == k { " (kế thừa)" } else { "" }), x + 12.0, y + 18.0, 13.5, if ok { INK } else { DIM });
                for (j, l) in lines.iter().enumerate() { self.g.text(l, x + 12.0, y + 34.0 + j as f32 * 15.0, 11.5, DIM); }
                if ok && button(&self.g, &self.inp, x + w - 92.0, y + h / 2.0 - 16.0, 84.0, 32.0, if on { "Đang dùng" } else { "Dùng" }, !on, on) { self.st.fish[i].sk.insert(sl.into(), k.into()); self.st.save(); }
                y += h + 6.0;
            }
        }
        y + 6.0
    }

    // ---------------- hoạt động ----------------
    fn act_items(&self) -> Vec<(&'static str, Vec<(&'static str, Panel)>)> { act_all() }
    /// trạng thái nhỏ dưới tên ô (có quà, đã đầy…)
    fn act_badge(&self, n: &str) -> String {
        match n {
            "Thành tựu" => { let c = self.st.claims_ach(); if c > 0 { format!("{} quà chưa nhận", c) } else { String::new() } }
            "Nhiệm vụ" => { let c = self.st.claims() - self.st.claims_ach(); if c > 0 { format!("{} quà chưa nhận", c) } else { String::new() } }
            "Đào khoáng" => { let (v, _) = self.st.mo_now(); if v >= RT[self.st.mo.t] * 60.0 { "Có khoáng để thu".into() } else { String::new() } }
            "Dược viên" => { let n = self.st.vuon.iter().filter(|p| p.t.is_some() && p.e <= now_ms()).count(); if n > 0 { format!("{} ô chín", n) } else { String::new() } }
            "Thám hiểm" => { let n = self.st.fish.iter().filter(|f| f.tk == "xa" && f.back <= now_ms()).count(); if n > 0 { format!("{} con đã về", n) } else { String::new() } }
            "Sao lưu, mã quà" => if self.st.adm > 0 { "Quản trị".into() } else { String::new() },
            "Nhật ký lỗi" => String::new(),
            "Nhạc nền" => if self.st.nhac > 0 { "Đang tắt".into() } else { "Đang bật".into() },
            "Chớp sáng" => if self.st.chop > 0 { "Đã giảm".into() } else { "Bình thường".into() },
            "Âm thanh" => if self.st.mute > 0 { "Đang tắt".into() } else { "Đang bật".into() },
            "Lịch luyện" => { let n = self.st.hunters(); if n > 0 { format!("{} con đang đánh", n) } else { String::new() } }
            "Sự kiện" => { let l = self.st.evd.n; if self.st.evd.d != crate::extras::today() || l < 5 { "Còn lượt vớt".into() } else { String::new() } }
            _ => String::new(),
        }
    }
    fn act_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; let mc = if self.st.adm > 0 { 999 } else { self.st.max_cg() };
        let cw = (w - 10.0) / 2.0;
        for (gn, items) in self.act_items() {
            self.g.text(gn, x, y + 16.0, 15.0, GOLD); y += 24.0;
            for (j, (n, p)) in items.iter().enumerate() {
                let bx = x + (j % 2) as f32 * (cw + 10.0); let by = y + (j / 2) as f32 * 58.0;
                let lock = unl_of(n).filter(|&c| mc < c);
                let bd = self.act_badge(n);
                self.g.rrect(bx, by, cw, 52.0, 10.0, if lock.is_some() { Color::new(0.1, 0.1, 0.12, 0.5) } else { CARD });
                self.g.text(n, bx + 12.0, by + 22.0, 14.5, if lock.is_some() { DIM } else { INK });
                let sub = match lock { Some(c) => format!("Mở khi đạt {}", cg_name(c)), None => bd.clone() };
                if !sub.is_empty() { self.g.text(&sub, bx + 12.0, by + 41.0, 11.0, if lock.is_some() { DIM } else { hex("#8fe0ac") }); }
                if lock.is_none() && !bd.is_empty() && !matches!(*n, "Âm thanh" | "Nhạc nền" | "Chớp sáng" | "Sao lưu, mã quà") { self.g.circ(bx + cw - 12.0, by + 12.0, 5.0, hex("#ff7a5e")); }
                if clicked(&self.inp, bx, by, cw, 52.0) { if self.toggle(n) { sfx("tap"); } else { match lock { Some(c) => self.say(format!("{} mở khi có cá đạt {}.", n, cg_name(c))), None => self.open(p.clone()) } } }
            }
            y += ((items.len() + 1) / 2) as f32 * 58.0 + 6.0;
        }
        y - y0
    }
    fn rank(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect();
        l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        for (n, i) in l.into_iter().enumerate() {
            let f = &self.st.fish[i];
            self.g.rrect(x, y, w, 58.0, 9.0, CARD);
            self.mini(f, x + 34.0, y + 29.0, (vf(&sp(&f.k)["s"]) as f32 * 0.4).min(18.0));
            self.g.text(&format!("{}. {}", n + 1, f.n), x + 66.0, y + 22.0, 14.0, INK);
            self.g.text(&format!("Cấp {}, {}", f.lv, cg_name(f.cg)), x + 66.0, y + 42.0, 12.0, DIM);
            let c = fmt_num(f.cp()); self.g.text(&c, x + w - 12.0 - self.g.tw(&c, 15.0), y + 34.0, 15.0, GOLD);
            y += 64.0;
        }
        y - y0
    }
    fn bag_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.g.para("Pháp bảo rơi từ tháp, boss và lịch luyện. Vào Đệ tử, mục Chỉ số để trang bị, cường hóa.", x, y, 12.5, w, DIM) + 8.0;
        // hàng bày bán
        let tt = self.st.max_tier();
        self.g.text("Thương hội bày bán", x, y + 16.0, 15.0, GOLD); y += 24.0;
        y += self.g.para("Hàng đổi mỗi 30 phút. Muốn đồ tốt hơn thì đánh boss lịch luyện hoặc tự rèn.", x, y, 12.0, w, DIM) + 4.0;
        let mut buy = None;
        for (id, e) in self.st.th_off(tt) {
            let c = eq_x(&e) * 3.0; let g = GT[e.r]; let had = self.st.thb.contains_key(&id);
            self.g.rrect(x, y, w, 40.0, 8.0, CARD);
            self.g.text(&format!("{} +{}", EQN[e.i], e.v), x + 10.0, y + 25.0, 13.5, INK); rank_chip(&self.g, x + 110.0, y + 10.0, e.r);
            if button(&self.g, &self.inp, x + w - 120.0, y + 4.0, 114.0, 32.0, &if had { "Đã mua".into() } else { format!("{} {}", fmt_num(c), CU[g]) }, !had && self.st.bal(g) >= c, false) { buy = Some((id, e, c)); }
            y += 46.0;
        }
        if let Some((id, e, c)) = buy { let sl = id.split('-').next().unwrap_or("").to_string(); self.st.thb.retain(|k, _| k.split('-').next() == Some(sl.as_str())); self.st.pay_l(c, GT[e.r]); self.st.thb.insert(id, 1); self.say(format!("Mua được {} {}", EQN[e.i], rk_name(e.r))); self.st.bag.push(e); self.st.save(); }
        self.g.text(&format!("Kho của bạn ({})", self.st.bag.len()), x, y + 18.0, 15.0, GOLD); y += 26.0;
        if self.st.bag.is_empty() { self.g.text("Kho đang trống", x, y + 16.0, 15.0, INK); return y + 30.0 - y0; }
        let mut idx: Vec<usize> = (0..self.st.bag.len()).collect();
        idx.sort_by(|a, b| { let (p, q) = (&self.st.bag[*a], &self.st.bag[*b]); (q.r, q.v as i64).cmp(&(p.r, p.v as i64)) });
        let mut sell = None;
        for &j in idx.iter().take(40) {
            let e = &self.st.bag[j];
            self.g.rrect(x, y, w, 40.0, 8.0, CARD);
            self.g.text(&format!("{}{}", EQN[e.i], if e.p > 0 { format!(" +{}", e.p) } else { String::new() }), x + 10.0, y + 25.0, 13.5, INK);
            rank_chip(&self.g, x + 110.0, y + 10.0, e.r);
            let v = format!("+{}", e.val()); self.g.text(&v, x + w - 130.0 - self.g.tw(&v, 14.0), y + 25.0, 14.0, GOLD);
            if button(&self.g, &self.inp, x + w - 120.0, y + 4.0, 114.0, 32.0, &format!("Bán {} {}", fmt_num(eq_x(e)), CU[GT[e.r]]), true, false) { sell = Some(j); }
            y += 46.0;
        }
        if let Some(j) = sell { let e = self.st.bag.remove(j); self.st.add_l(eq_x(&e), GT[e.r]); self.st.st_add("ban", 1.0); self.st.save(); }
        y - y0
    }
    fn tower(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let n = self.st.th + 1;
        y += self.g.para(&format!("Đã vượt {} tầng. Chọn tối đa 3 cá trưởng thành, khỏe, không đói. Cứ 10 tầng gặp một trùm. Kim khắc Mộc, Mộc khắc Thổ, Thổ khắc Thủy, Thủy khắc Hỏa, Hỏa khắc Kim.", self.st.th), x, y, 12.5, w, DIM) + 6.0;
        let fo = foes(n);
        y += self.g.para(&format!("Tầng {}: {}", n, fo.iter().map(|u| format!("{} ({})", sp_name(&u.f.k), vs(&t("LE")[&u.f.le][0]))).collect::<Vec<_>>().join(", ")), x, y, 13.5, w, INK) + 8.0;
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect();
        l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        let cw = (w - 10.0) / 2.0;
        let mut toggle = None;
        for (j, i) in l.iter().enumerate() {
            let f = &self.st.fish[*i];
            let bx = x + (j % 2) as f32 * (cw + 10.0); let by = y + (j / 2) as f32 * 66.0;
            let ok = fit(f); let on = self.st.team.contains(&f.id);
            self.g.rrect(bx, by, cw, 58.0, 9.0, if on { Color::new(0.55, 0.42, 0.18, 0.6) } else { CARD });
            self.g.fish(&f.k, &look(f), bx + 28.0, by + 29.0, (vf(&sp(&f.k)["s"]) as f32 * 0.38).min(17.0), 1.0, self.t, 0.0, if ok { 1.0 } else { 0.45 });
            self.g.text(&f.n, bx + 56.0, by + 22.0, 13.5, if ok { INK } else { DIM });
            let sub = if ok { format!("{} · {}", vs(&t("LE")[&f.le][0]), fmt_num(f.cp())) } else if f.stage() < 2 { "Chưa trưởng thành".into() } else if f.bq > 0 { "Đang bế quan".into() } else { "Đói hoặc bệnh".into() };
            self.g.text(&sub, bx + 56.0, by + 42.0, 12.0, if ok { GOLD } else { DIM });
            if ok && clicked(&self.inp, bx, by, cw, 58.0) { toggle = Some(f.id.clone()); }
        }
        y += ((l.len() + 1) / 2) as f32 * 66.0 + 6.0;
        if let Some(id) = toggle {
            let s = &mut self.st; s.team.retain(|i| s.fish.iter().any(|f| f.id == *i && fit(f)));
            if let Some(p) = s.team.iter().position(|x| *x == id) { s.team.remove(p); } else { s.team.push(id); if s.team.len() > 3 { s.team.remove(0); } }
            self.st.save();
        }
        let team = self.st.team_fish();
        if button(&self.g, &self.inp, x, y, w, 46.0, &if team.is_empty() { "Chọn cá ra trận".to_string() } else { format!("Đánh tầng {}", n) }, !team.is_empty(), true) { self.start_fight(); }
        y += 56.0;
        y - y0
    }
    fn start_fight(&mut self) {
        let team = self.st.team_fish();
        if team.is_empty() { return; }
        for &i in &team { let f = &mut self.st.fish[i]; f.hg = (f.hg - 4.0).max(10.0); }
        let fs: Vec<Fish> = team.iter().map(|&i| self.st.fish[i].clone()).collect();
        nhatky::tin(format!("Vào trận tháp tầng {}", self.st.th + 1)); self.bt = Some(Battle::new(self.st.th + 1, fs));
        self.open(Panel::Fight);
    }
    fn fight_end(&mut self) {
        let Some(b) = self.bt.as_mut() else { return };
        b.done = true;
        let n = b.n; let win = b.end == 1; nhatky::tin(format!("Hết trận: {} sau {:.0} giây", if win { "thắng" } else { "thua" }, b.t));
        sfx(if win { "win" } else { "lose" });
        if let Some(i) = b.mb {
            let ids: Vec<String> = b.u.iter().filter(|u| !u.foe).map(|u| u.f.id.clone()).collect();
            let msg = if win { let m = self.st.mb_loot(i, &ids); format!("Hạ được {}! Nhận {}.", MP[i].boss, m) } else { "Thua rồi. Rèn pháp bảo ở Luyện khí, cho cá ra map cày thêm cấp rồi quay lại.".into() };
            self.bt.as_mut().unwrap().result = msg; self.st.save(); return;
        }
        if let Some((c, sidx)) = b.ai {
            let msg = if win { let m = self.st.ai_win(c, sidx, false); format!("Thắng! Được {} và kinh nghiệm.", m) } else { "Thua rồi. Cho cá ăn, trang bị pháp bảo, dùng đan hoặc đổi linh căn khắc chế rồi thử lại.".into() };
            self.bt.as_mut().unwrap().result = msg; self.st.save(); return;
        }
        let ids: Vec<String> = b.u.iter().filter(|u| !u.foe).map(|u| u.f.id.clone()).collect();
        if win {
            self.st.th = n; self.st.st_add("thap", 1.0);
            let x = self.st.st_pay(40.0 + n as f64 * 12.0); self.st.xu += x;
            let ng = if n % 5 == 0 { 4.0 } else { 0.0 }; self.st.ngoc += ng;
            let mut d = String::new();
            if r() < 0.45 || n % 10 == 0 {
                let rr = ((r() * r() * 3.0 + n as f64 / 14.0 + if n % 10 == 0 { 1.0 } else { 0.0 }).floor() as usize).min(6);
                let e = Equip { i: macroquad::rand::gen_range(0, 3), r: rr, v: (4.0 + rr as f64 * 7.0 + r() * 6.0).round(), p: 0 };
                d = format!(", nhặt được {} {}", EQN[e.i], rk_name(rr));
                self.st.bag.push(e);
                if self.st.bag.len() > 40 { self.st.bag.sort_by(|a, b| b.v.partial_cmp(&a.v).unwrap()); self.st.bag.pop(); }
            }
            for id in &ids { if let Some(i) = self.st.find(id) { let f = &mut self.st.fish[i]; let v = f.need() * (0.02 + (n as f64 * 0.002).min(0.08)); State::add_exp(f, v); f.tm += 2.0; } }
            let b = self.bt.as_mut().unwrap();
            b.result = format!("Thắng! Thưởng {} hạ thạch{}{} và kinh nghiệm cho cả đội.", fmt_num(x), if ng > 0.0 { format!(", {} ngọc", ng) } else { String::new() }, d);
        } else {
            let b = self.bt.as_mut().unwrap();
            b.result = "Thua rồi. Đột phá cảnh giới, trang bị pháp bảo hoặc đổi linh căn khắc chế rồi thử lại.".into();
        }
        self.st.save();
    }
    fn fight(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let Some(b) = self.bt.as_ref() else { self.open(Panel::Tower); return 0.0 };
        let g = &self.g;
        let (aw, ah) = (w, w * 0.98);
        let k = aw / 680.0; let s = g.s; let tm = self.t;
        let sh = if b.shake > 0.0 { vec2(r() as f32 - 0.5, r() as f32 - 0.5) * b.shake * 44.0 } else { Vec2::ZERO };
        // không cho hiệu ứng tràn khỏi sàn đấu (và khỏi bảng khi cuộn)
        let cl = self.clip; let (cy0, cy1) = (y.max(cl.y), (y + ah).min(cl.y + cl.h));
        let sc = |x: f32, y: f32, w: f32, h: f32| unsafe { get_internal_gl().quad_gl.scissor(Some(((x * s) as i32, (y * s) as i32, (w * s) as i32, (h.max(0.0) * s) as i32))); };
        sc(x, cy0, aw, cy1 - cy0);
        let th = if b.mb.is_some() { hex("#ff5a4a") } else if let Some((c, _)) = b.ai { [hex("#4ad0c8"), hex("#5a9aff"), hex("#b07aff"), hex("#ffb04a"), hex("#ff6a8a")][(c as usize / 3) % 5] } else { [hex("#4ad0c8"), hex("#b07aff"), hex("#5a9aff"), hex("#ffb04a"), hex("#ff6a5a")][(b.n as usize / 5) % 5] };
        vfx::arena(g, x + sh.x * 0.4, y + sh.y * 0.4, aw, ah, tm, th, (b.n % 17) as f32 + b.ai.map_or(0.0, |a| a.0 as f32));
        let vw = vfx::View { o: vec2(x, y + 62.0 * k) + sh, k };
        for (ui, u) in b.u.iter().enumerate() {
            if u.hp <= 0.0 && u.die > 0.55 { continue; }
            let d = if u.foe { -1.0 } else { 1.0 };
            let hit = u.hit > 0.0 && u.hit <= 0.25; let hq = if hit { (u.hit / 0.25) as f32 } else { 0.0 };
            let p = vw.p(vec2(u.x + d * ((u.an / 0.35).min(1.0) as f32 * std::f32::consts::PI).sin() * 60.0 - d * hq * 22.0, u.y + (tm * 2.0 + u.x).sin() * 5.0));
            let l = if u.boss { 88.0 } else { 52.0 } * k; let fd = (1.0 - u.die / 0.55).clamp(0.0, 1.0); let n = u.f.rk();
            let af = vfx::Aff { sh: if u.sh > 0.0 { 1.0 } else { 0.0 }, burn: u.bn > 0.0 && fd == 1.0 && u.hit <= 0.25, slow: u.slow > 0.0 && fd == 1.0 && u.hit <= 0.25, stun: u.stun > 0.0 && fd == 1.0 && u.hit <= 0.25, buff: u.bf > 0.0 && fd == 1.0, rage: u.rg >= 100.0 && fd == 1.0 };
            g.ell(p.x, vw.p(vec2(0.0, u.y)).y + l * 1.25, l * 0.95 * fd, l * 0.16, 0.0, Color::new(0.0, 0.0, 0.0, 0.28 * fd));
            if g.fx.is_some() { if u.boss { g.fx_circle(p.x, p.y, l * 1.9, 0.94, alpha(hex("#ff4a3a"), 0.4 * fd)); } if n >= 2 { g.fx_aura(p.x, p.y, l * 1.8, alpha(rk_color(n), (0.2 + 0.07 * n as f32) * fd), WHITE, n, ui as f32 * 3.0); } } else if n >= 2 { g.circ(p.x, p.y, l * 1.6, alpha(rk_color(n), 0.12)); }
            vfx::aff_back(g, p, l, tm, &af);
            g.fish(&u.f.k, &look(&u.f), p.x, p.y, l * (1.0 - u.die * 0.5), d, tm * if u.stun > 0.0 { 0.3 } else { 1.3 } + ui as f32, -0.3 * d * hq + u.die * 1.4 * d, fd * if af.slow { 0.85 } else { 1.0 });
            if hit { g.fx_star(p.x, p.y, l * 2.1, alpha(WHITE, hq * 0.6)); }
            vfx::aff_front(g, p, l, tm, &af);
            // thanh máu: phần trắng tụt chậm theo sau
            if fd == 1.0 { let bw = if u.boss { 150.0 } else { 104.0 } * k; let (bx, by) = (vw.o.x + u.x * k - bw / 2.0, vw.o.y + u.y * k + l + 12.0 * k); let hq = |v: f64| (v / u.max).clamp(0.0, 1.0) as f32;
                g.rrect(bx - 2.0, by - 2.0, bw + 4.0, 21.0 * k + 3.0, 3.0, Color::new(0.02, 0.04, 0.06, 0.8));
                g.rect(bx, by, bw * hq(u.hv), 11.0 * k, Color::new(1.0, 1.0, 0.9, 0.85)); let c = if u.foe { hex("#ff5a4a") } else { hex("#4fe0a0") }; g.rect(bx, by, bw * hq(u.hp.max(0.0).min(u.hv).max(if u.hit > 0.25 { u.hv } else { 0.0 })), 11.0 * k, c); g.rect(bx, by, bw * hq(u.hp.max(0.0).min(u.hv)), 4.0 * k, alpha(WHITE, 0.3));
                g.rect(bx, by + 14.0 * k, bw * (u.rg / 100.0).min(1.0) as f32, 5.0 * k, if u.rg >= 100.0 { mix(hex("#ffd84a"), WHITE, 0.5 + 0.5 * (tm * 9.0).sin()) } else { hex("#ffc23a") });
                let ec = vfx::el_c(vfx::el_i(&u.f.le)).0; g.circ(bx - 9.0 * k, by + 8.0 * k, 11.0 * k, Color::new(0.02, 0.04, 0.06, 0.9)); g.circ(bx - 9.0 * k, by + 8.0 * k, 8.0 * k, ec); }
        }
        for v in &b.v { vfx::draw(g, v, vw, tm); }
        vfx::arena_front(g, x, y, aw, ah, tm, th);
        for e in &b.fx {
            if e.t > 1.0 { continue; }
            let pop = 1.0 + 0.55 * ((e.t - 0.82) * 5.5).max(0.0) * if e.z > 1.0 { 1.0 } else { 0.4 };
            let sz = if e.z > 2.0 { 22.0 } else if e.z > 1.0 { 17.0 } else { 14.0 } * pop; let p = vw.p(vec2(e.x, e.y)); let a = (e.t * 2.2).min(1.0);
            let tw = g.ttw_zoom(&e.s, sz); let px = (p.x - tw / 2.0).clamp(x + 3.0, (x + aw - tw - 3.0).max(x + 3.0)); for (dx, dy) in [(-1.2, 0.0), (1.2, 0.0), (0.0, -1.2), (0.0, 1.4)] { g.title_zoom(&e.s, px + dx, p.y + dy, sz, Color::new(0.05, 0.02, 0.02, a * 0.8)); } g.title_zoom(&e.s, px, p.y, sz, alpha(e.c, a));
        }
        // màn xuất chiêu
        if b.cut.0 > 0.0 { if let Some(u) = b.u.get(b.cut.2) {
            let q = 1.0 - b.cut.0 / b.cut.1; let inn = (q * 5.0).min(1.0); let ou = ((1.0 - q) * 6.0).min(1.0); let e = inn.min(ou); let d = if u.foe { -1.0 } else { 1.0 };
            let ec = b.ban.as_ref().map_or(WHITE, |b| b.1); let cy = y + ah * 0.5; let bh = ah * 0.27 * e;
            g.rect(x, y, aw, ah, Color::new(0.0, 0.01, 0.03, 0.68 * e));
            let sl = ah * 0.07 * d; let dk = mix(ec, BLACK, 0.80); g.tri(vec2(x, cy - bh + sl), vec2(x + aw, cy - bh - sl), vec2(x + aw, cy + bh - sl), dk); g.tri(vec2(x, cy - bh + sl), vec2(x + aw, cy + bh - sl), vec2(x, cy + bh + sl), dk);
            for (o, t) in [(-bh, 2.6), (bh, 2.6), (-bh + 6.0, 0.8), (bh - 6.0, 0.8)] { g.line(x, cy + o + sl, x + aw, cy + o - sl, t, ec); }
            for i in 0..16 { let h = (i as f32 * 0.618).fract(); let yy = cy - bh * 0.9 + bh * 1.8 * h; let u = (tm * (1.8 + h) + i as f32 * 0.37).fract(); let xx = if d > 0.0 { x + aw * (1.2 - 1.5 * u) } else { x + aw * (-0.2 + 1.5 * u) }; g.fx_beam(vec2(xx, yy), vec2(xx + d * aw * 0.28, yy), 1.6 + 2.0 * h, alpha(ec, 0.65 * e), 0.0, 1.0); }
            let fx = x + aw * (0.5 - d * (0.24 + 0.55 * (1.0 - inn).powi(2)) + d * q * 0.035); let fs = ah * 0.19;
            g.fx_circle(fx, cy, fs * 1.75, 1.0, alpha(ec, 0.75 * e)); g.fx_aura(fx, cy, fs * 1.8, alpha(ec, 0.9 * e), WHITE, 6, 2.0);
            sc(x, (cy - bh - sl.abs()).max(cy0), aw, ((cy + bh + sl.abs()).min(cy1) - (cy - bh - sl.abs()).max(cy0)).max(0.0));
            g.fish(&u.f.k, &look(&u.f), fx, cy + 4.0, fs, d, tm * 1.6, -0.06 * d, 1.0);
            sc(x, cy0, aw, cy1 - cy0);
            if let Some((tx, c, _, sub)) = &b.ban { let mut z = 27.0; let mw = aw * 0.48; let ls = loop { let l: Vec<&str> = tx.split(' ').collect(); let m = (l.len() + 1) / 2; let v = if g.ttw(tx, z) > mw && l.len() > 1 { vec![l[..m].join(" "), l[m..].join(" ")] } else { vec![tx.clone()] }; if z < 14.0 || v.iter().all(|s| g.ttw(s, z) <= mw) { break v; } z -= 1.0; };
                let tcx = x + aw * (0.5 + d * 0.24) + d * (1.0 - inn).powi(2) * aw * 0.5; let mut ty = cy + z * 0.35 - (ls.len() as f32 - 1.0) * z * 0.6 - if sub.is_empty() { 0.0 } else { 9.0 };
                for l in &ls { let lx = tcx - g.ttw(l, z) / 2.0; for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 2.0)] { g.title_text(l, lx + dx, ty + dy, z, Color::new(0.0, 0.0, 0.0, 0.8 * e)); } g.title_text(l, lx, ty, z, alpha(mix(*c, WHITE, 0.45), e)); ty += z * 1.2; }
                if !sub.is_empty() { g.text_c(sub, tcx, ty + 2.0, 12.5, alpha(hex("#fff6c0"), e)); } }
        } } else if let Some((tx, c, lf, sub)) = &b.ban {
            let a = (lf * 3.0).min(1.0); let z = 20.0; let tw = g.ttw(tx, z); g.rrect(x + aw / 2.0 - tw / 2.0 - 18.0, y + 8.0, tw + 36.0, if sub.is_empty() { 32.0 } else { 50.0 }, 8.0, Color::new(0.02, 0.05, 0.07, 0.6 * a)); g.title_text(tx, x + aw / 2.0 - tw / 2.0, y + 31.0, z, alpha(*c, a));
            if !sub.is_empty() { g.text_c(sub, x + aw / 2.0, y + 50.0, 12.5, alpha(hex("#fff6c0"), a)); }
        }
        if b.end > 0 && b.done && b.cut.0 <= 0.0 { let win = b.end == 1; let c = if win { hex("#ffd84a") } else { hex("#ff6a5a") }; let tx = if win { "ĐẠI THẮNG" } else { "BẠI TRẬN" }; let (cx, cy) = (x + aw / 2.0, y + ah * 0.42); g.rect(x, y, aw, ah, Color::new(0.0, 0.0, 0.02, 0.35)); if win { g.fx_circle(cx, cy, ah * 0.36, 1.0, alpha(c, 0.55)); g.fx_aura(cx, cy, ah * 0.46, alpha(c, 0.5), WHITE, 5, 1.0); for i in 0..10 { let u = (tm * 0.4 + i as f32 * 0.31).fract(); g.fx_star(x + aw * (i as f32 * 0.618).fract(), y + ah * (1.0 - u), 15.0 * (1.0 - u), c); } } let z = 38.0; let tw = g.ttw(tx, z); for (dx, dy) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 3.0)] { g.title_text(tx, cx - tw / 2.0 + dx, cy + 13.0 + dy, z, Color::new(0.1, 0.03, 0.0, 0.9)); } g.title_text(tx, cx - tw / 2.0, cy + 13.0, z, c); }
        g.rline(x, y, aw, ah, 1.5, alpha(mix(th, WHITE, 0.2), 0.6));
        sc(cl.x, cl.y, cl.w, cl.h);
        y += ah + 10.0;
        // nút tuyệt kỹ
        let mine: Vec<usize> = (0..b.u.len()).filter(|&i| !b.u[i].foe).collect();
        let bw = (w - 10.0 * (mine.len() as f32 - 1.0)) / mine.len().max(1) as f32;
        let mut cast = None;
        for (j, &i) in mine.iter().enumerate() {
            let u = &b.u[i];
            let nk = u.sks.get(u.si % u.sks.len().max(1)).map(|k| sk_name(k)).unwrap_or("");
            let ok = u.hp > 0.0 && u.rg >= 100.0 && b.end == 0;
            if button(&self.g, &self.inp, x + j as f32 * (bw + 10.0), y, bw, 50.0, nk, ok, ok) { cast = Some(i); }
        }
        y += 58.0;
        let bw2 = (w - 10.0) / 2.0;
        if button(&self.g, &self.inp, x, y, bw2, 36.0, &format!("Tốc độ x{}", if self.st.sp2 > 0 { 2 } else { 1 }), true, false) { self.st.sp2 = 1 - self.st.sp2.min(1); }
        if button(&self.g, &self.inp, x + bw2 + 10.0, y, bw2, 36.0, &format!("Tự chiêu: {}", if self.st.a_sk > 0 { "bật" } else { "tắt" }), true, false) { self.st.a_sk = 1 - self.st.a_sk.min(1); }
        y += 44.0;
        // thắng thì tự sang tầng, sang cửa kế tiếp; thua hoặc bấm dừng thì thôi
        if self.bt.as_ref().map_or(false, |b| b.mb.is_none()) {
            if button(&self.g, &self.inp, x, y, w, 36.0, if self.leo { "Đang tự đánh tiếp, bấm để dừng" } else { "Tự đánh tiếp khi thắng" }, true, self.leo) { self.leo = !self.leo; self.leo_t = self.t; }
            y += 44.0;
            let (xong, thang, ai) = self.bt.as_ref().map_or((false, false, false), |b| (b.end > 0 && b.done && b.cut.0 <= 0.0, b.end == 1, b.ai.is_some()));
            if !xong { self.leo_t = self.t; } else if self.leo && !thang { self.leo = false; }
            else if self.leo && self.t - self.leo_t > if self.st.sp2 > 0 { 0.7 } else { 1.1 } {
                self.leo_t = self.t; self.st.cho_doi_an();
                if (if ai { self.st.team_a() } else { self.st.team_fish() }).is_empty() { self.leo = false; self.say("Đội hình bị bệnh hoặc hết sức, dừng tự đánh."); }
                else if !ai { self.start_fight(); } else if self.st.ai < 225 { let n = self.st.ai; self.start_ai(ai_c(n).min(45), n % 5); } else { self.leo = false; }
                return y - y0;
            }
        }
        let b = self.bt.as_ref().unwrap();
        if b.end > 0 {
            let res = b.result.clone(); let win = b.end == 1;
            y += self.g.para(&res, x, y, 14.0, w, if win { GOLD } else { RED }) + 6.0;
            let is_ai = b.ai.is_some();
            if let Some(i) = b.mb {
                if button(&self.g, &self.inp, x, y, bw2, 44.0, "Về map", true, false) { self.bt = None; self.open(Panel::HMap(i)); return y - y0; }
                if !win && button(&self.g, &self.inp, x + bw2 + 10.0, y, bw2, 44.0, "Đánh lại", !self.st.team_a().is_empty(), true) { self.start_boss(i); }
                return y + 52.0 - y0;
            }
            if button(&self.g, &self.inp, x, y, bw2, 44.0, "Quay lại", true, false) { self.bt = None; self.open(if is_ai { Panel::Pass } else { Panel::Tower }); return y - y0; }
            if is_ai {
                let n = self.st.ai; let (c, s) = (ai_c(n).min(45), n % 5);
                if button(&self.g, &self.inp, x + bw2 + 10.0, y, bw2, 44.0, &if win { if s == 0 { format!("Sang ải {}", cg_name(c)) } else { "Cửa tiếp theo".into() } } else { "Đánh lại".into() }, !self.st.team_a().is_empty() && n < 225, true) { self.start_ai(c, s); }
            } else if button(&self.g, &self.inp, x + bw2 + 10.0, y, bw2, 44.0, &if win { format!("Lên tầng {}", self.st.th + 1) } else { "Đánh lại".into() }, !self.st.team_fish().is_empty(), true) { self.start_fight(); }
            y += 52.0;
        } else {
            y += self.g.para("Nút tuyệt kỹ sáng lên (đủ nộ) thì bấm để tung.", x, y, 12.5, w, DIM);
        }
        if let Some(i) = cast { if let Some(b) = self.bt.as_mut() { b.skill(i); } }
        y - y0
    }


    // ---------------- bốn giới ----------------
    fn wallet(&self, x: f32, y: f32, w: f32) -> f32 {
        let mut parts = vec![];
        for g in 0..4 { if g <= self.st.my_g() || self.st.bal(g) > 0.0 { parts.push(format!("{} {}", fmt_num(self.st.bal(g).floor()), CU[g])); } }
        parts.push(format!("{} ngọc", fmt_num(self.st.ngoc)));
        self.g.para(&parts.join(" · "), x, y, 13.0, w, GOLD) + 6.0
    }
    fn stage_note(&self, x: f32, y: f32, w: f32) -> f32 {
        let tt = self.stg;
        let txt = if tt > self.st.max_tier() { format!("Giai đoạn {}: chưa mở, {}.", TN[tt], need_t(tt).to_lowercase()) } else { format!("Giai đoạn {}: {}. Dùng {}.", TN[tt], vs(&t("TR")[tt]), CU[GT[tt]]) };
        self.g.para(&txt, x, y, 12.5, w, DIM) + 6.0
    }
    fn mine_rock(&mut self, x: f32, y: f32, w: f32) -> f32 {
        let tt = self.stg; let lock = tt > self.st.max_tier();
        // vách đá
        let h = w * 0.56;
        self.g.rrect(x, y, w, h, 12.0, hex("#141c1e"));
        if self.ore.as_ref().map_or(true, |o| o.t != tt) { self.ore = Some(Ore { t: tt, hp: 10.0, mx: 10.0, hit: 0.0, hi: r() < 0.12, fx: vec![] }); }
        let o = self.ore.as_ref().unwrap();
        let sh = o.hit * 6.0;
        let (cx, cy) = (x + w / 2.0 + (r() as f32 - 0.5) * sh, y + h * 0.48 + (r() as f32 - 0.5) * sh);
        let col = if o.hi { hex("#ffd84a") } else { [hex("#5a5e66"), hex("#c98a4a"), hex("#d8dde8"), hex("#ffcf4a"), hex("#7fe0c8"), hex("#c88aff"), hex("#ffffff")][tt] };
        for j in 0..9 { let a = j as f32 * 0.7; self.g.ell(cx + a.cos() * 50.0, cy + a.sin() * 30.0, 46.0, 34.0, a, hex("#2a3234")); }
        self.g.ell(cx, cy, 58.0, 44.0, 0.0, hex("#3a4446"));
        for j in 0..6 { let a = j as f32 * 1.1 + 0.3; self.g.tri(vec2(cx + a.cos() * 14.0, cy + a.sin() * 10.0), vec2(cx + a.cos() * 36.0 + 8.0, cy + a.sin() * 26.0), vec2(cx + a.cos() * 30.0 - 6.0, cy + a.sin() * 30.0), col); }
        let cr = ((1.0 - o.hp / o.mx) * 9.0) as usize;
        for j in 0..cr { let a = j as f32 * 2.3; self.g.line(cx, cy, cx + a.cos() * 50.0, cy + a.sin() * 36.0, 2.0, Color::new(0.0, 0.0, 0.0, 0.6)); }
        self.g.rrect(x + w * 0.25, y + h - 18.0, w * 0.5, 7.0, 3.0, Color::new(0.0, 0.0, 0.0, 0.6));
        self.g.rrect(x + w * 0.25, y + h - 18.0, w * 0.5 * o.hp / o.mx, 7.0, 3.0, GOLD);
        for f in &o.fx { if f.5.is_empty() { self.g.rect(f.0, f.1, 4.0, 4.0, alpha(col, f.4.min(1.0))); } else { let tw = self.g.tw(&f.5, 15.0); self.g.text(&f.5, f.0 - tw / 2.0, f.1, 15.0, alpha(hex("#ffe9b0"), f.4.min(1.0))); } }
        if lock { self.g.text_c(&format!("{}: {} mới xuống được.", MN[tt], need_t(tt).to_lowercase()), x + w / 2.0, y + 24.0, 13.0, RED); }
        else { self.g.text_c(&format!("Chạm liên tục vào vách đá để đào {}", KN[tt]), x + w / 2.0, y + 22.0, 13.0, INK); }
        if !lock && clicked(&self.inp, x, y, w, h) {
            let b = self.st.fish.iter().map(State::dig_p).fold(1.0, f64::max);
            let crit = r() < 0.12;
            let c = self.inp.click.unwrap();
            let o = self.ore.as_mut().unwrap();
            o.hp -= (if crit { 3.0 } else { 1.0 }) * (1.0 + (b * 0.15).min(1.2)) as f32; o.hit = 1.0;
            for _ in 0..6 { o.fx.push((c.x + (r() as f32 - 0.5) * 40.0, c.y + (r() as f32 - 0.5) * 20.0, 0.0, 0.0, 0.5 + r() as f32 * 0.3, String::new())); }
            if o.hp <= 0.0 {
                let hi = o.hi;
                let m = self.st.ore_break(tt, hi);
                self.ore = Some(Ore { t: tt, hp: 10.0, mx: 10.0, hit: 0.0, hi: r() < 0.12, fx: vec![(x + w / 2.0, y + h * 0.3, 0.0, 0.0, 1.2, m)] });
            }
        }
        h + 10.0
    }
    fn mine(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        y += self.stage_note(x, y, w);
        let tt = self.stg; let lock = tt > self.st.max_tier();
        y += self.mine_rock(x, y, w);
        // thợ mỏ
        let here = tt == self.st.mo.t;
        if here {
            let (v, _) = self.st.mo_now();
            y += self.g.para(&format!("Cá thợ mỏ đang đào ở {}: mỗi phút {:.1} {}. Tích tối đa 8 giờ, tắt game vẫn đào.", MN[tt], self.st.mo_rate(), CU[GT[tt]]), x, y, 13.0, w, INK) + 6.0;
            if button(&self.g, &self.inp, x, y, w, 42.0, &format!("Thu {} {}", fmt_num(v.floor()), CU[GT[tt]]), v >= 1.0 || self.st.mo_now().1 >= 1.0, true) { let m = self.st.mo_take(); self.say(m); self.st.save(); }
            y += 50.0;
        } else {
            y += self.g.para(&format!("Đội thợ đang ở {}.", MN[self.st.mo.t]), x, y, 13.0, w, INK) + 4.0;
            if button(&self.g, &self.inp, x, y, w, 42.0, "Chuyển cả đội sang mỏ này", !lock, false) { let _ = self.st.mo_take(); self.st.mo.t = tt; self.st.mo.v = 0.0; self.st.mo.o = 0.0; self.st.mo.ts = now_ms(); self.st.save(); }
            y += 50.0;
        }
        let miners = self.st.miners();
        self.g.text(&format!("Đội thợ {}/{} (cá từ giai đoạn {})", miners.len(), self.st.mo_slot(), TN[self.st.mo.t]), x, y + 16.0, 15.0, GOLD); y += 26.0;
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].tier() >= self.st.mo.t).collect();
        l.sort_by(|a, b| State::dig_p(&self.st.fish[*b]).partial_cmp(&State::dig_p(&self.st.fish[*a])).unwrap());
        let mut tog = None;
        for i in l {
            let f = &self.st.fish[i]; let on = miners.contains(&i);
            self.g.rrect(x, y, w, 44.0, 8.0, if on { Color::new(0.55, 0.42, 0.18, 0.5) } else { CARD });
            self.g.text(&format!("{} · sức đào {:.1}", f.n, State::dig_p(f)), x + 10.0, y + 27.0, 13.5, INK);
            if clicked(&self.inp, x, y, w, 44.0) { tog = Some(f.id.clone()); }
            y += 50.0;
        }
        if let Some(id) = tog {
            let _ = self.st.mo_take();
            let mut l: Vec<String> = self.st.miners().iter().map(|&i| self.st.fish[i].id.clone()).collect();
            if let Some(p) = l.iter().position(|x| *x == id) { l.remove(p); } else { l.push(id); let sl = self.st.mo_slot(); if l.len() > sl { l.remove(0); } }
            self.st.mo.m = l; self.st.save();
        }
        y - y0
    }
    fn garden(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        y += self.stage_note(x, y, w);
        let tt = self.stg; let lock = tt > self.st.max_tier(); let g = GT[tt];
        let seed = State::seed_x(tt);
        y += self.g.para(&format!("{}: chín sau {} phút, mỗi ô 3 đến 5 cây. Đang có {}. Tưới nước để chín nhanh hơn.", HN[tt], GM[tt].to_string().replace('.', ","), self.st.has("thao", tt)), x, y, 13.0, w, INK) + 6.0;
        let emp = self.st.vuon.iter().filter(|p| p.t.is_none()).count();
        let ripe = self.st.vuon.iter().filter(|p| p.t.is_some() && p.e <= now_ms()).count();
        let bw = (w - 10.0) / 2.0;
        if button(&self.g, &self.inp, x, y, bw, 42.0, &if lock { need_t(tt) } else { format!("Gieo hết {} ô, {} {}", emp, fmt_num(seed * emp as f64), CU[g]) }, !lock && emp > 0 && self.st.bal(g) >= seed, true) {
            for i in 0..self.st.vuon.len() { if self.st.vuon[i].t.is_none() && self.st.pay_l(seed, g) { self.st.plant(i, tt); } } self.st.save();
        }
        if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 42.0, &format!("Thu hoạch ({})", ripe), ripe > 0, false) {
            let mut got = std::collections::BTreeMap::new();
            for i in 0..self.st.vuon.len() { if self.st.vuon[i].t.is_some() && self.st.vuon[i].e <= now_ms() { let (k, n) = self.st.reap(i); *got.entry(k).or_insert(0) += n; } }
            self.say(format!("Thu được {}", got.iter().map(|(k, n)| format!("{} {}", n, HN[*k])).collect::<Vec<_>>().join(", "))); self.st.save();
        }
        y += 50.0;
        let cw = (w - 20.0) / 3.0;
        let mut act = None;
        for (i, p) in self.st.vuon.iter().enumerate() {
            let bx = x + (i % 3) as f32 * (cw + 10.0); let by = y + (i / 3) as f32 * 92.0;
            let (lab, sub, ok) = match p.t {
                None => ("Ô trống".to_string(), if lock { String::new() } else { format!("{} {}", fmt_num(seed), CU[g]) }, false),
                Some(k) => { let left = p.e - now_ms(); if left <= 0.0 { (HN[k].to_string(), "Chín, chạm để thu".into(), true) } else { (HN[k].to_string(), format!("{}{}", if p.w > 0 { "" } else { "Tưới · " }, mmss(left)), false) } }
            };
            self.g.rrect(bx, by, cw, 84.0, 10.0, if ok { Color::new(0.3, 0.5, 0.25, 0.6) } else { CARD });
            if let Some(k) = p.t { let gp = (1.0 - (p.e - now_ms()) / p.d).clamp(0.0, 1.0) as f32; let hh = 10.0 + gp * 26.0; self.g.line(bx + cw / 2.0, by + 46.0, bx + cw / 2.0, by + 46.0 - hh, 3.0, hex("#5fb85a")); self.g.ell(bx + cw / 2.0 - 7.0, by + 46.0 - hh * 0.6, 7.0, 3.5, -0.5, hex("#7bd94a")); self.g.ell(bx + cw / 2.0 + 7.0, by + 46.0 - hh * 0.8, 7.0, 3.5, 0.5, hex("#7bd94a")); if gp >= 1.0 { self.g.circ(bx + cw / 2.0, by + 46.0 - hh, 5.0, [hex("#9fe0a0"), hex("#e0485a"), hex("#ff9fc0"), hex("#ffd84a"), hex("#ff6a3a"), hex("#c88aff"), hex("#ffffff")][k]); } }
            self.g.rect(bx + 8.0, by + 46.0, cw - 16.0, 6.0, hex("#5a4a30"));
            self.g.text_c(&lab, bx + cw / 2.0, by + 66.0, 11.5, INK);
            self.g.text_c(&sub, bx + cw / 2.0, by + 79.0, 10.5, DIM);
            if clicked(&self.inp, bx, by, cw, 84.0) { act = Some(i); }
        }
        y += ((self.st.vuon.len() + 2) / 3) as f32 * 92.0;
        if let Some(i) = act {
            let p = self.st.vuon[i].clone();
            match p.t {
                None => { if lock { self.say(need_t(tt)); } else if self.st.pay_l(seed, g) { self.st.plant(i, tt); } else { self.say(format!("Không đủ {}", CU[g])); } }
                Some(_) if p.e <= now_ms() => { let (k, n) = self.st.reap(i); self.say(format!("Thu được {} {}", n, HN[k])); }
                Some(_) => if p.w == 0 { self.st.water(i); },
            }
            self.st.save();
        }
        let px = self.st.plot_x();
        if self.st.vuon.len() < 12 { if button(&self.g, &self.inp, x, y + 4.0, w, 40.0, &format!("Mở thêm ô đất, {} hạ thạch", fmt_num(px)), self.st.xu >= px, false) { self.st.xu -= px; self.st.vuon.push(Default::default()); self.st.save(); } y += 50.0; }
        y - y0
    }
    fn alchemy(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        y += self.stage_note(x, y, w);
        let tt = self.stg;
        y += self.g.para("Thảo dược trồng ở Dược viên, yêu đan rơi khi vượt ải, khoáng thạch đào ở Khoáng mạch. Luyện: giữ lửa khéo tay ra tới 4 viên. Nhanh: ra 1 viên.", x, y, 12.5, w, DIM) + 6.0;
        for i in 0..4 {
            let need = RCP[i].2.iter().map(|(k, n)| format!("{} {}/{}", good_name(k, tt), self.st.has(k, tt), n)).collect::<Vec<_>>().join(", ");
            let ok = self.st.rc_ok(i, tt);
            self.g.rrect(x, y, w, 96.0, 10.0, CARD);
            self.g.text(&rcp_name(i, tt), x + 10.0, y + 20.0, 15.0, INK);
            self.g.para(&format!("{}. Đang có {}.", rcp_desc(i, tt), self.st.rc_n(i, tt)), x + 10.0, y + 24.0, 11.5, w - 120.0, DIM);
            self.g.para(&need, x + 10.0, y + 58.0, 11.5, w - 120.0, if ok { GREEN } else { RED });
            if button(&self.g, &self.inp, x + w - 100.0, y + 10.0, 92.0, 36.0, "Luyện", ok, true) { self.st.rc_pay(i, tt); self.st.save(); self.lo = Some(Lo { i, t: tt, h: 0.35, z: 0.5, g: 0.0, tm: 9.0, ok: 0.0, all: 0.0, end: false, n: 0 }); self.open(Panel::Furnace); return y - y0; }
            if button(&self.g, &self.inp, x + w - 100.0, y + 52.0, 92.0, 36.0, "Nhanh", ok, false) { self.st.rc_pay(i, tt); self.st.rc_give(i, tt, 1); self.st.st_add("lo", 1.0); self.st.st_add("dan", 1.0); self.say(format!("Luyện được 1 {}", rcp_name(i, tt))); self.st.save(); }
            y += 104.0;
        }
        y - y0
    }
    fn furnace(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let Some(l) = self.lo.as_ref() else { self.open(Panel::Alchemy); return 0.0 };
        let h = 300.0;
        self.g.rrect(x, y, w, h, 12.0, hex("#1a1512"));
        let fire = 0.7 + l.h;
        for j in 0..10 { let fx = x + w * 0.42 + (j as f32 - 4.5) * 18.0 + (self.t * 7.0 + j as f32).sin() * 6.0; let fh = (40.0 + 40.0 * (self.t * 9.0 + j as f32 * 2.0).sin().abs()) * fire * (1.0 - (j as f32 - 4.5).abs() * 0.09); self.g.tri(vec2(fx - 14.0, y + h - 20.0), vec2(fx + 14.0, y + h - 20.0), vec2(fx, y + h - 20.0 - fh), Color::new(1.0, 0.5, 0.15, 0.5)); }
        self.g.ell(x + w * 0.42, y + h * 0.45, 70.0, 60.0, 0.0, hex("#6a4a2a")); self.g.ell(x + w * 0.42, y + h * 0.4, 54.0, 18.0, 0.0, hex("#8a6a3a"));
        let inz = (l.h - l.z).abs() < 0.13;
        if inz { self.g.circ(x + w * 0.42, y + h * 0.4, 80.0, Color::new(1.0, 0.85, 0.5, 0.15)); }
        let (bx, bh) = (x + w - 50.0, h - 40.0);
        self.g.rect(bx, y + 20.0, 34.0, bh, Color::new(0.0, 0.0, 0.0, 0.6));
        self.g.rect(bx, y + 20.0 + bh * (1.0 - (l.z + 0.13)), 34.0, bh * 0.26, Color::new(0.5, 0.9, 0.67, if inz { 0.75 } else { 0.4 }));
        self.g.rect(bx - 6.0, y + 20.0 + bh * (1.0 - l.h) - 3.0, 46.0, 6.0, hex("#ffd98a"));
        self.g.rect(x + 16.0, y + 12.0, (w - 90.0) * (l.tm / 9.0).clamp(0.0, 1.0), 6.0, GOLD);
        y += h + 10.0;
        if !l.end {
            y += self.g.para(&format!("Giữ nút dưới cùng để thổi lửa, sao cho vạch vàng nằm trong vùng xanh. Độ lửa chuẩn {}%, còn {} giây.", (l.ok / l.all.max(0.1) * 100.0).round(), l.tm.ceil()), x, y, 13.5, w, INK) + 6.0;
            let by = self.g.lh - 150.0;
            let hold = self.inp.down && self.inp.pos.y > self.g.lh - 200.0;
            self.g.rrect(x, by, w, 70.0, 12.0, if hold { hex("#a8742a") } else { hex("#8a5a1a") });
            self.g.text_c("Giữ để thổi lửa", x + w / 2.0, by + 44.0, 20.0, INK);
        } else {
            let (i, tt, n) = (l.i, l.t, l.n);
            y += self.g.para(&if n > 0 { format!("{}! Được {} viên {}.", ["", "Hạ phẩm", "Trung phẩm", "Thượng phẩm", "Cực phẩm"][n as usize], n, rcp_name(i, tt)) } else { "Lửa quá loạn, mẻ đan cháy mất rồi.".into() }, x, y, 15.0, w, if n > 0 { GOLD } else { RED }) + 8.0;
            let bw = (w - 10.0) / 2.0;
            if button(&self.g, &self.inp, x, y, bw, 44.0, "Quay lại", true, false) { self.lo = None; self.open(Panel::Alchemy); return y - y0; }
            if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 44.0, "Luyện tiếp", self.st.rc_ok(i, tt), true) { self.st.rc_pay(i, tt); self.lo = Some(Lo { i, t: tt, h: 0.35, z: 0.5, g: 0.0, tm: 9.0, ok: 0.0, all: 0.0, end: false, n: 0 }); }
            y += 52.0;
        }
        y - y0
    }
    fn pass(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        if !self.amsg.is_empty() { y += self.g.para(&self.amsg.clone(), x, y, 13.5, w, GOLD) + 6.0; }
        y += self.wallet(x, y, w);
        let n = self.st.ai; let c = ai_c(n).min(45);
        let team = self.st.team_a();
        if n < 225 {
            let s = n % 5;
            let fo = ai_foes(c, s);
            let mine: f64 = team.iter().map(|&i| self.st.fish[i].cp()).sum();
            self.g.rrect(x, y, w, 92.0, 10.0, CARD);
            self.g.title_text(&format!("Ải {}, cửa {}", cg_name(c), s + 1), x + 12.0, y + 26.0, 17.0, GOLD);
            self.g.para(&format!("{}, linh căn {}. Chiến lực địch {}, đội bạn {}.", if s == 4 { "Yêu vương".to_string() } else { format!("{} yêu thú", fo.len()) }, { let mut e: Vec<&str> = fo.iter().map(|u| vs(&t("LE")[&u.f.le][0])).collect(); e.dedup(); e.join(", ") }, fmt_num(fo.iter().map(cp_u).sum()), fmt_num(mine)), x + 12.0, y + 32.0, 12.5, w - 24.0, INK);
            y += 100.0;
            if button(&self.g, &self.inp, x, y, w, 46.0, if team.is_empty() { "Chọn cá ra trận bên dưới" } else { "Xông ải" }, !team.is_empty(), true) { self.start_ai(c, s); return y - y0; }
            y += 54.0;
        } else { y += self.g.para("Đã vượt hết mọi cửa ải.", x, y, 14.0, w, GOLD) + 6.0; }
        // quét ải đã qua
        if n > 0 {
            let pc = ai_c(n.saturating_sub(1)); let ps = (n - 1) % 5;
            let bw = (w - 10.0) / 2.0;
            for (k, cnt) in [(0, 1), (1, 10)] {
                if button(&self.g, &self.inp, x + k as f32 * (bw + 10.0), y, bw, 40.0, &format!("Quét {} cửa {} ải {}", if cnt == 1 { "1 lần".to_string() } else { "10 lần".into() }, ps + 1, cg_name(pc)), !team.is_empty(), false) {
                    let mut done = 0; let mut last = String::new();
                    for _ in 0..cnt { let tm = self.st.team_a(); if tm.is_empty() { break; } for i in tm { self.st.fish[i].hg -= 4.0; } last = self.st.ai_win(pc, ps, true); done += 1; }
                    self.amsg = if done > 0 { format!("Quét {} lần: lần cuối được {}.", done, last) } else { "Đội đói hoặc bệnh, cho ăn rồi quét tiếp.".into() };
                    self.st.save(); self.scroll = 0.0;
                }
            }
            y += 48.0;
        }
        // chọn đội
        y += self.g.para("Đội ra trận (tối đa 3, cá không bệnh, không đói, không bế quan):", x, y, 12.5, w, DIM) + 4.0;
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect();
        l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        let cw = (w - 10.0) / 2.0; let mut toggle = None;
        for (j, i) in l.iter().enumerate() {
            let f = &self.st.fish[*i];
            let bx = x + (j % 2) as f32 * (cw + 10.0); let by = y + (j / 2) as f32 * 58.0;
            let ok = f.ill.is_empty() && f.hg >= 15.0 && f.bq == 0; let on = self.st.team.contains(&f.id);
            self.g.rrect(bx, by, cw, 50.0, 9.0, if on { Color::new(0.55, 0.42, 0.18, 0.6) } else { CARD });
            self.g.text(&f.n, bx + 10.0, by + 20.0, 13.5, if ok { INK } else { DIM });
            self.g.text(&format!("{} · {}", vs(&t("LE")[&f.le][0]), fmt_num(f.cp())), bx + 10.0, by + 40.0, 12.0, if ok { GOLD } else { DIM });
            if ok && clicked(&self.inp, bx, by, cw, 50.0) { toggle = Some(f.id.clone()); }
        }
        y += ((l.len() + 1) / 2) as f32 * 58.0;
        if let Some(id) = toggle { let s = &mut self.st; if let Some(p) = s.team.iter().position(|x| *x == id) { s.team.remove(p); } else { s.team.push(id); if s.team.len() > 3 { s.team.remove(0); } } self.st.save(); }
        y - y0
    }

    fn quest(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        self.g.text("Điểm danh", x, y + 16.0, 16.0, GOLD); y += 24.0;
        let i = (self.st.streak % 7) as usize;
        let cw = (w - 36.0) / 7.0;
        for j in 0..7 {
            let l = &t("LOGIN")[j];
            let lab = if let Some(x0) = l["x"].as_f64() { let (v, _) = self.st.st_pay2(x0); fmt_num(v) } else if !l["m"].is_null() { format!("{} thuốc", l["c"].as_u64().unwrap_or(1)) } else { format!("{} ngọc", vf(&l["n"])) };
            let done = j < i || (self.st.day.got > 0 && j as u32 == (self.st.streak + 6) % 7);
            let now_ = j == i && self.st.day.got == 0;
            let bx = x + j as f32 * (cw + 6.0);
            self.g.rrect(bx, y, cw, 54.0, 8.0, if now_ { Color::new(0.55, 0.42, 0.18, 0.8) } else if done { Color::new(0.2, 0.4, 0.3, 0.6) } else { CARD });
            self.g.text_c(&format!("Ngày {}", j + 1), bx + cw / 2.0, y + 18.0, 10.5, DIM);
            for (k, ln) in self.g.wrap(&lab, 10.5, cw - 4.0).iter().enumerate() { self.g.text_c(ln, bx + cw / 2.0, y + 34.0 + k as f32 * 12.0, 10.5, INK); }
        }
        y += 62.0;
        if button(&self.g, &self.inp, x, y, w, 42.0, if self.st.day.got > 0 { "Hôm nay đã nhận" } else { "Nhận quà hôm nay" }, self.st.day.got == 0, true) { let m = self.st.login(); self.say(format!("Điểm danh: {}", m)); self.st.save(); }
        y += 52.0;
        self.g.text("Nhiệm vụ hôm nay", x, y + 16.0, 16.0, GOLD); y += 26.0;
        let (rv, rg) = self.st.st_pay2(100.0 + self.st.lv as f64 * 10.0);
        for j in self.st.day.q.clone() {
            let q = &t("DQ")[j]; let n = self.st.dq_n(j); let need = vf(&q[2]);
            let done = self.st.day.ok.contains_key(&j.to_string());
            self.g.rrect(x, y, w, 54.0, 9.0, CARD);
            self.g.text(&format!("{} {} {}", vs(&q[1]), need, vs(&q[3])), x + 10.0, y + 22.0, 14.0, INK);
            self.g.text(&format!("{}/{}, thưởng {} {} và 2 ngọc", n.min(need), need, fmt_num(rv), CU[rg]), x + 10.0, y + 42.0, 11.5, DIM);
            if button(&self.g, &self.inp, x + w - 86.0, y + 10.0, 78.0, 34.0, if done { "Đã nhận" } else { "Nhận" }, !done && n >= need, true) { let m = self.st.dq_claim(j); self.say(m); self.st.save(); }
            y += 60.0;
        }
        y - y0
    }
    fn ach_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let a = t("ACH").as_array().unwrap().clone();
        for (i, q) in a.iter().enumerate() {
            let k = vs(&q[0]); if !ach_ok(k) { continue; }
            let tier = self.st.ach.get(k).copied().unwrap_or(0) as usize;
            let goal = vf(&q[2][tier.min(2)]); let v = self.st.ach_v(k);
            self.g.rrect(x, y, w, 54.0, 9.0, CARD);
            self.g.text(&format!("{}{}", vs(&q[1]), if tier > 0 { format!(" ({}/3)", tier) } else { String::new() }), x + 10.0, y + 22.0, 14.0, INK);
            self.g.text(&if tier > 2 { "Đã hoàn thành".to_string() } else { format!("{}/{} {}, thưởng {} ngọc", fmt_num(v.min(goal)), fmt_num(goal), vs(&q[3]), [3, 8, 20][tier]) }, x + 10.0, y + 42.0, 11.5, DIM);
            if button(&self.g, &self.inp, x + w - 76.0, y + 10.0, 68.0, 34.0, if tier > 2 { "Xong" } else { "Nhận" }, tier < 3 && v >= goal, true) { let m = self.st.ach_claim(i); self.say(m); self.st.save(); }
            y += 60.0;
        }
        y - y0
    }
    fn market_page(&mut self, tab: u8, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        let mt = self.st.max_tier();
        let row = |me: &Self, y: f32, name: &str, desc: &str| -> f32 {
            let lines = me.g.wrap(desc, 11.5, w - 120.0); let h = (30.0 + lines.len() as f32 * 14.0).max(52.0);
            me.g.rrect(x, y, w, h, 9.0, CARD); me.g.text(name, x + 10.0, y + 20.0, 14.0, INK);
            for (j, l) in lines.iter().enumerate() { me.g.text(l, x + 10.0, y + 36.0 + j as f32 * 14.0, 11.5, DIM); }
            h
        };
        match tab {
            0 => {
                for (i, (k, b)) in BFT.iter().enumerate() {
                    if *k == "sach" { continue; }
                    for tt in *b..=mt.max(*b) {
                        let on = self.st.now_bf(k);
                        let d = format!("{} trong {} phút{}", vs(&t("BF")[*k][1]).split(" trong").next().unwrap_or(""), bf_m(k, tt), if on { format!(". Đang còn {} phút", ((self.st.bf[*k] - now_ms()) / 60000.0).ceil()) } else { String::new() });
                        let h = row(self, y, &format!("{} {} cấp", vs(&t("BF")[*k][0]), TN[tt]), &d);
                        let c = bf_x(i, tt); let g = GT[tt]; let lock = tt > mt;
                        if button(&self.g, &self.inp, x + w - 100.0, y + h / 2.0 - 17.0, 92.0, 34.0, &if lock { need_t(tt) } else { format!("{} {}", fmt_num(c), CU[g]) }, !lock && self.st.bal(g) >= c, false) { self.st.pay_l(c, g); let m = bf_m(k, tt); self.st.use_bf(k, m); self.say(format!("Đã dán {}.", vs(&t("BF")[*k][0]))); self.st.save(); }
                        y += h + 6.0;
                        if tt >= mt { break; }
                    }
                }
            }
            1 => {
                y += self.g.para("Mỗi lúc bày được một trận. Bậc cao hơn tăng hiệu quả.", x, y, 12.5, w, DIM) + 6.0;
                for (k, b) in TRT.iter() {
                    let own = self.st.tr_o.get(*k).copied().unwrap_or(0) as usize;
                    let tt = own.max(*b).min(6);
                    let e = ((0.15 + 0.06 * tt as f64) * 100.0).round();
                    let d = format!("{} +{}%{}", vs(&t("TRN")[*k][1]), e, if own > 0 { format!(". Đang có {} cấp{}", TN[own - 1], if self.st.tr_a == *k { ", đang bày" } else { "" }) } else { String::new() });
                    let h = row(self, y, &format!("{} {} cấp", vs(&t("TRN")[*k][0]), TN[tt]), &d);
                    let lock = tt > mt; let c = U[tt] * 30.0; let g = GT[tt];
                    if own > tt { if button(&self.g, &self.inp, x + w - 100.0, y + h / 2.0 - 17.0, 92.0, 34.0, if self.st.tr_a == *k { "Thu trận" } else { "Bày trận" }, true, false) { self.st.tr_a = if self.st.tr_a == *k { String::new() } else { k.to_string() }; self.st.save(); } }
                    else if button(&self.g, &self.inp, x + w - 100.0, y + h / 2.0 - 17.0, 92.0, 34.0, &if lock { need_t(tt) } else { format!("{} {}", fmt_num(c), CU[g]) }, !lock && self.st.bal(g) >= c, false) { self.st.pay_l(c, g); self.st.tr_o.insert(k.to_string(), tt as u32 + 1); self.st.tr_a = k.to_string(); self.say(format!("Đã bày {}.", vs(&t("TRN")[*k][0]))); self.st.save(); }
                    y += h + 6.0;
                }
            }
            2 => {
                y += self.g.para("Mua một lần, con nào cũng học được. Vào Đệ tử, mục Chỉ số để học.", x, y, 12.5, w, DIM) + 6.0;
                for k in t("KF").as_object().unwrap().keys().cloned().collect::<Vec<_>>() {
                    let tt = kft(&k); let q = &t("KF")[&k];
                    let h = row(self, y, vs(&q[0]), vs(&q[1]));
                    let lock = tt > mt; let c = kf_x(&k); let g = GT[tt]; let has = self.st.kf.contains_key(&k);
                    if button(&self.g, &self.inp, x + w - 100.0, y + h / 2.0 - 17.0, 92.0, 34.0, &if has { "Đã có".to_string() } else if lock { need_t(tt) } else { format!("{} {}", fmt_num(c), CU[g]) }, !has && !lock && self.st.bal(g) >= c, false) { self.st.pay_l(c, g); self.st.kf.insert(k.clone(), 1); self.st.save(); }
                    y += h + 6.0;
                }
            }
            3 => {
                for k in t("OF").as_object().unwrap().keys().cloned().collect::<Vec<_>>() {
                    let tt = oft(&k);
                    let h = row(self, y, vs(&t("OF")[&k][0]), "Trang phục. Vào Đệ tử, mục Chỉ số để mặc.");
                    let lock = tt > mt; let c = of_x(&k); let g = GT[tt]; let has = self.st.of.contains_key(&k);
                    if button(&self.g, &self.inp, x + w - 100.0, y + h / 2.0 - 17.0, 92.0, 34.0, &if has { "Đã có".to_string() } else if lock { need_t(tt) } else { format!("{} {}", fmt_num(c), CU[g]) }, !has && !lock && self.st.bal(g) >= c, false) { self.st.pay_l(c, g); self.st.of.insert(k.clone(), 1); self.st.save(); }
                    y += h + 6.0;
                }
            }
            4 => {
                y += self.g.para(&format!("Trang trí bày trong bể. Đang được: cá lớn nhanh +{}%, linh noãn nở nhanh +{}%, nghỉ kết đạo lữ ngắn hơn {}%.", (self.st.bon("l") * 100.0).round(), (self.st.bon("a") * 100.0).round(), (self.st.bon("p") * 100.0).round()), x, y, 12.5, w, DIM) + 6.0;
                let mut keys: Vec<String> = t("DE").as_object().unwrap().keys().cloned().collect();
                keys.sort_by_key(|k| det(k));
                for k in keys {
                    let tt = det(&k).min(6); let q = &t("DE")[&k];
                    let h = row(self, y, &format!("{} · {}", vs(&q["n"]), rk_name(tt)), &format!("{} {}%", vs(&t("DN")[vs(&q["e"])]), DP[tt]));
                    let lock = tt > mt; let c = de_price(&k); let g = GT[tt]; let has = self.st.de.contains_key(&k);
                    if button(&self.g, &self.inp, x + w - 100.0, y + h / 2.0 - 17.0, 92.0, 34.0, &if has { "Đã có".to_string() } else if lock { need_t(tt) } else { format!("{} {}", fmt_num(c), CU[g]) }, !has && !lock && self.st.bal(g) >= c, false) { self.st.pay_l(c, g); self.st.de.insert(k.clone(), 1); self.st.save(); }
                    y += h + 6.0;
                }
            }
            5 => {
                for tt in 0..=mt {
                    let o = egg_o(tt);
                    let d = (0..7).filter(|&n| o[n] > 0.0).map(|n| format!("{} {}%", rk_name(n), o[n].to_string().replace('.', ","))).collect::<Vec<_>>().join(", ");
                    let h = row(self, y, EGG_N[tt], &d);
                    let c = U[tt] * 40.0; let g = GT[tt];
                    if button(&self.g, &self.inp, x + w - 100.0, y + h / 2.0 - 17.0, 92.0, 34.0, &if self.st.room() { format!("{} {}", fmt_num(c), CU[g]) } else { "Hết chỗ".into() }, self.st.room() && self.st.bal(g) >= c, false) {
                        self.st.pay_l(c, g); let n = roll_n(&o); let k = self.st.rnd_k(); self.st.egg1(&k, n, "khu chợ"); self.say(format!("Đã đặt {} vào bể, chờ nở nhé.", EGG_N[tt])); self.st.save();
                    }
                    y += h + 6.0;
                }
            }
            _ => {
                self.st.market(false);
                y += self.g.para(&format!("Thương lái vãng lai, hàng giảm giá, đổi mới sau {} phút.", ((self.st.cho.t - now_ms()) / 60000.0).ceil().max(1.0)), x, y, 12.5, w, DIM) + 6.0;
                for i in 0..self.st.cho.l.len() {
                    let it = self.st.cho.l[i].clone();
                    let h = row(self, y, &State::it_name(&it), &format!("{} · giảm {}%", rk_name(it.t), (100.0 - it.d * 100.0).round()));
                    let g = GT[it.t];
                    if button(&self.g, &self.inp, x + w - 100.0, y + h / 2.0 - 17.0, 92.0, 34.0, &if it.s > 0 { "Đã mua".to_string() } else { format!("{} {}", fmt_num(it.x), CU[g]) }, it.s == 0 && self.st.bal(g) >= it.x, false) {
                        if self.st.give(&it) { self.st.pay_l(it.x, g); self.st.cho.l[i].s = 1; self.say(format!("Đã mua {}.", State::it_name(&it))); self.st.save(); } else { self.say("Hết chỗ cho linh noãn."); }
                    }
                    y += h + 6.0;
                }
                if button(&self.g, &self.inp, x, y + 4.0, w, 40.0, "Làm mới ngay, 2 ngọc", self.st.ngoc >= 2.0, false) { self.st.ngoc -= 2.0; self.st.market(true); self.st.save(); }
                y += 50.0;
            }
        }
        y - y0
    }

    // ---------------- lịch luyện ----------------
    fn hunt(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        y += self.g.para("Cá ra map tự đánh quái, kiếm kinh nghiệm, linh thạch, vật liệu, pháp bảo. Tắt game vẫn đánh tối đa 8 giờ. Đầy kinh nghiệm cần độ kiếp thì cá tự về hồ, độ xong lại tự đi.", x, y, 12.5, w, DIM) + 4.0;
        y += self.g.para(&format!("Đang lịch luyện {}/{} con. Cảnh giới càng cao càng gửi được nhiều.", self.st.hunters(), self.st.h_max()), x, y, 13.5, w, INK) + 6.0;
        let mc = self.st.max_cg();
        for i in 0..MP.len() {
            let m = &MP[i]; let ok = mc >= m.a;
            let h = self.st.fish.iter().filter(|f| f.tk == "map" && f.mp as usize == i).count();
            let cd = self.st.bcd.get(&i.to_string()).copied().unwrap_or(0.0) - now_ms();
            self.g.rrect(x, y, w, 70.0, 10.0, if ok { CARD } else { Color::new(0.1, 0.1, 0.12, 0.5) });
            self.g.rect(x, y + 8.0, 4.0, 54.0, rk_color(m_t(i)));
            self.g.text(m.n, x + 14.0, y + 22.0, 15.0, if ok { GOLD } else { DIM });
            self.g.text(&format!("{}, quái cấp {}", cg_r(i), lv_r(i)), x + 14.0, y + 40.0, 11.5, DIM);
            let mut l3 = format!("Chiến lực quái {}", fmt_num(mob_cp(i)));
            if h > 0 { l3 += &format!(", {} con đang đánh", h); }
            if ok && cd <= 0.0 { l3 += ", boss đã xuất hiện"; }
            self.g.text(&l3, x + 14.0, y + 58.0, 11.5, if h > 0 { hex("#8fe0ac") } else { DIM });
            if button(&self.g, &self.inp, x + w - 84.0, y + 17.0, 76.0, 36.0, &if ok { "Vào".to_string() } else { format!("Cần {}", cg_name(m.a)) }, ok, h > 0) { self.open(Panel::HMap(i)); self.hsc = None; }
            y += 76.0;
        }
        y - y0
    }
    fn hscene(&mut self, i: usize, x: f32, y: f32, w: f32) -> f32 {
        let k = w / 680.0; let h = 380.0 * k; let dt = get_frame_time().min(0.1) as f64;
        if self.hsc.as_ref().map_or(true, |s| s.i != i) { self.hsc = Some(HScene { i, mons: vec![], fx: vec![], v: vec![], h: Default::default(), t: 0.0 }); }
        let hs: Vec<Fish> = self.st.fish.iter().filter(|f| f.tk == "map" && f.mp as usize == i).take(5).cloned().collect();
        let g = &self.g;
        let tt = m_t(i); let c0 = alpha(rk_color(tt), 0.16);
        let _ = c0; vfx::arena(g, x, y, w, h, self.t, mix(rk_color(tt), hex("#4ad0c8"), 0.4), i as f32 * 1.7 + 1.0);
        let s = self.hsc.as_mut().unwrap(); s.t += dt;
        while s.mons.len() < (hs.len() + 1).max(2) { let mut f = ai_foes(m_cm(i), 1 + gen_range(0, 3))[0].f.clone(); f.n = any(&MP[i].mobs).to_string(); s.mons.push(Mob { f, x: 720.0 + r() as f32 * 80.0, y: 90.0 + r() as f32 * 220.0, hp: 1.0, ph: r() as f32 * 6.0, die: 0.0 }); }
        for (j, mo) in s.mons.iter_mut().enumerate() { if mo.die > 0.0 { mo.die += dt as f32; } else { mo.x += ((430.0 + (j % 3) as f32 * 80.0) - mo.x) * (dt as f32 * 1.4).min(1.0); } }
        let n = hs.len();
        for (j, f) in hs.iter().enumerate() {
            let a = s.h.entry(f.id.clone()).or_insert((r() as f32, 0.0)); a.0 -= dt as f32; a.1 = (a.1 - dt as f32).max(0.0);
            if a.0 <= 0.0 {
                let tg = s.mons.iter().position(|m| m.die == 0.0 && m.x < 640.0);
                a.0 = if tg.is_some() { 0.8 + r() as f32 * 0.7 } else { 0.3 };
                if let Some(ti) = tg { a.1 = 0.35; let mo = &mut s.mons[ti]; mo.hp -= 0.25 + r() as f32 * 0.35;
                    s.v.push(vfx::Vfx { k: vfx::Vk::Hit, el: vfx::el_i(&f.le), a: vec2(200.0, if n == 1 { 190.0 } else { 80.0 + j as f32 * 240.0 / (n as f32 - 1.0).max(1.0) }), b: vec2(mo.x, mo.y), t: -0.18, d: 0.45, big: false, sd: r() as f32 * 40.0, pow: 1.1 });
                    s.fx.push((mo.x + (r() as f32 - 0.5) * 20.0, mo.y - 34.0, format!("-{}", fmt_num((f.cp() * (0.05 + r() * 0.04)).round().max(1.0))), 1.0, WHITE));
                    if mo.hp <= 0.0 { mo.die = 0.001; s.fx.push((mo.x, mo.y - 56.0, "Diệt!".into(), 1.2, hex("#ffe9b0"))); } }
            }
            let hx = 140.0 + (j % 2) as f32 * 70.0 + (a.1 / 0.35 * std::f32::consts::PI).sin() * 60.0 * if a.1 > 0.0 { 1.0 } else { 0.0 };
            let hy = if n == 1 { 190.0 } else { 80.0 + j as f32 * 240.0 / (n as f32 - 1.0).max(1.0) } + (s.t as f32 * 2.0 + j as f32).sin() * 5.0;
            g.fish(&f.k, &look(f), x + hx * k, y + hy * k, 34.0 * k, 1.0, s.t as f32 * 1.2, 0.0, 1.0);
        }
        for mo in &s.mons {
            if mo.die > 0.45 { continue; }
            let my = mo.y + (s.t as f32 * 2.0 + mo.ph).sin() * 6.0;
            g.fish(&mo.f.k, &look(&mo.f), x + mo.x * k, y + my * k, 36.0 * k, -1.0, s.t as f32 * 1.2, 0.0, if mo.die > 0.0 { 1.0 - mo.die / 0.45 } else { 1.0 });
            if mo.die == 0.0 { g.rect(x + (mo.x - 30.0) * k, y + (my + 40.0) * k, 60.0 * k, 6.0 * k, Color::new(0.0, 0.0, 0.0, 0.6)); g.rect(x + (mo.x - 30.0) * k, y + (my + 40.0) * k, 60.0 * k * mo.hp.max(0.0), 6.0 * k, hex("#ff6b5e")); }
        }
        s.mons.retain(|m| m.die <= 0.45);
        for v in s.v.iter_mut() { v.t += dt as f32; } s.v.retain(|v| v.t < v.d); for v in &s.v { vfx::draw(g, v, vfx::View { o: vec2(x, y), k }, self.t); } vfx::arena_front(g, x, y, w, h, self.t, rk_color(tt));
        for e in s.fx.iter_mut() { e.3 -= dt as f32; e.1 -= 36.0 * dt as f32; g.text_c(&e.2, x + e.0 * k, y + e.1 * k, 15.0, alpha(e.4, (e.3 * 2.0).clamp(0.0, 1.0))); }
        s.fx.retain(|e| e.3 > 0.0);
        if hs.is_empty() { g.text_c("Chưa có cá nào ở map này", x + w / 2.0, y + h / 2.0, 16.0, hex("#ecd6a0")); }
        h + 8.0
    }
    fn hmap(&mut self, i: usize, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.hscene(i, x, y, w);
        let m = &MP[i]; let tt = m_t(i);
        y += self.g.para(&format!("{}, quái cấp {}: {}. Rơi linh thạch, {}, {}, yêu đan, đôi khi pháp bảo {}.", cg_r(i), lv_r(i), m.mobs.join(", "), KN[tt], HN[tt], rk_name(tt)), x, y, 12.5, w, DIM) + 8.0;
        // boss
        self.g.text("Boss", x, y + 16.0, 16.0, GOLD); y += 24.0;
        let cd = self.st.bcd.get(&i.to_string()).copied().unwrap_or(0.0) - now_ms();
        let team = self.st.team_a();
        let bl = self.g.wrap(&format!("Chiến lực {}. Thắng chắc chắn rơi pháp bảo {} trở lên và Yêu hồn. Hồi sinh sau 20 phút.", fmt_num(boss_cp(i)), rk_name(tt)), 11.5, w - 130.0);
        let bh = 32.0 + bl.len() as f32 * 14.0;
        self.g.rrect(x, y, w, bh, 10.0, CARD);
        self.g.text(m.boss, x + 12.0, y + 22.0, 15.0, INK);
        for (j, l) in bl.iter().enumerate() { self.g.text(l, x + 12.0, y + 40.0 + j as f32 * 14.0, 11.5, DIM); }
        if button(&self.g, &self.inp, x + w - 112.0, y + bh / 2.0 - 18.0, 104.0, 36.0, &if cd > 0.0 { format!("Còn {}", mmss(cd)) } else { "Khiêu chiến".into() }, cd <= 0.0 && !team.is_empty(), true) { self.start_boss(i); return y - y0; }
        y += bh + 6.0;
        y += self.g.para(&format!("Đánh boss bằng đội hình Vượt ải: {}.", if team.is_empty() { "chưa có, vào Vượt ải để chọn".to_string() } else { team.iter().map(|&j| self.st.fish[j].n.clone()).collect::<Vec<_>>().join(", ") }), x, y, 12.5, w, DIM) + 8.0;
        // đang đánh
        let hs: Vec<usize> = (0..self.st.fish.len()).filter(|&j| self.st.fish[j].tk == "map" && self.st.fish[j].mp as usize == i).collect();
        self.g.text(&format!("Đang đánh ở đây ({})", hs.len()), x, y + 16.0, 16.0, GOLD); y += 24.0;
        let mut act: Option<(usize, u8)> = None;
        for &j in &hs {
            let f = &self.st.fish[j];
            self.g.rrect(x, y, w, 62.0, 10.0, CARD);
            self.g.fish(&f.k, &look(f), x + 24.0, y + 31.0, 10.0, 1.0, self.t, 0.0, 1.0);
            self.g.text(&f.n, x + 50.0, y + 20.0, 14.0, INK);
            self.g.text(&format!("Đã diệt {} quái, kinh nghiệm {}%", fmt_num(f.kq), ((f.xp / f.need()) * 100.0).floor().min(100.0)), x + 50.0, y + 38.0, 11.5, DIM);
            if f.lv > lv_top(i) { self.g.text("Vượt cấp map, kinh nghiệm giảm", x + 50.0, y + 54.0, 11.0, hex("#e58a74")); }
            let bw = 80.0;
            if button(&self.g, &self.inp, x + w - bw - 6.0, y + 4.0, bw, 26.0, "Gọi về", true, false) { act = Some((j, 0)); }
            if button(&self.g, &self.inp, x + w - bw - 6.0, y + 32.0, bw, 26.0, if f.ah.unwrap_or(0) > 0 { "Tự đi: bật" } else { "Tự đi: tắt" }, true, false) { act = Some((j, 1)); }
            y += 68.0;
        }
        if hs.is_empty() { self.g.text("Chưa có cá nào ở đây.", x, y + 14.0, 13.0, DIM); y += 24.0; }
        if let Some((j, a)) = act { if a == 0 { self.st.fish[j].ah = Some(0); self.st.recall(j, ""); self.say(format!("{} đã về hồ", self.st.fish[j].n)); } else { let f = &mut self.st.fish[j]; f.ah = Some(if f.ah.unwrap_or(0) > 0 { 0 } else { 1 }); } self.st.save(); }
        // gửi cá
        y += 6.0;
        self.g.text("Gửi cá tới", x, y + 16.0, 16.0, GOLD); y += 24.0;
        let room = self.st.h_max().saturating_sub(self.st.hunters());
        y += self.g.para(&format!("Còn {} chỗ. Cá mạnh hơn quái đánh nhanh hơn. Gửi đi là bật Tự đi: sau khi độ kiếp cá tự quay lại map hợp nhất.", room), x, y, 12.5, w, DIM) + 6.0;
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&j| !away(&self.st.fish[j])).collect();
        l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        let mcp = mob_cp(i); let cw = (w - 10.0) / 2.0; let mut send = None;
        for (j, &fi) in l.iter().enumerate() {
            let f = &self.st.fish[fi]; let rr = f.cp() / mcp;
            let why = if f.cg < m.a { format!("Cần {}", cg_name(m.a)) } else if f.full9() { "Chờ độ kiếp".into() } else if rr < 0.5 { "Quá yếu".into() } else if f.bq > 0 { "Đang bế quan".into() } else { String::new() };
            let ok = why.is_empty() && room > 0;
            let bx = x + (j % 2) as f32 * (cw + 10.0); let by = y + (j / 2) as f32 * 56.0;
            self.g.rrect(bx, by, cw, 50.0, 9.0, CARD);
            self.g.text(&f.n, bx + 10.0, by + 20.0, 13.5, if ok { INK } else { DIM });
            self.g.text(&if why.is_empty() { format!("Đánh {}", if rr > 2.0 { "rất nhanh" } else if rr > 1.2 { "nhanh" } else if rr > 0.8 { "vừa" } else { "chậm" }) } else { why }, bx + 10.0, by + 40.0, 12.0, if ok { GOLD } else { DIM });
            if ok && clicked(&self.inp, bx, by, cw, 50.0) { send = Some(fi); }
        }
        y += ((l.len() + 1) / 2) as f32 * 56.0;
        if let Some(fi) = send { self.st.send(fi, i); self.say(format!("{} dịch chuyển tới {}", self.st.fish[fi].n, m.n)); self.st.save(); }
        if !self.st.hlog.is_empty() {
            self.g.text("Chiến lợi phẩm gần đây", x, y + 18.0, 16.0, GOLD); y += 26.0;
            let t = self.st.hlog.iter().take(10).cloned().collect::<Vec<_>>().join("\n");
            for l in t.lines() { y += self.g.para(l, x, y, 12.0, w, DIM); }
        }
        y += 6.0;
        if button(&self.g, &self.inp, x, y, w, 40.0, "Quay lại danh sách map", true, false) { self.open(Panel::Hunt); }
        y + 46.0 - y0
    }
    fn start_boss(&mut self, i: usize) {
        let team = self.st.team_a(); if team.is_empty() { return; }
        for &j in &team { let f = &mut self.st.fish[j]; f.hg = (f.hg - 4.0).max(10.0); }
        let fs: Vec<Fish> = team.iter().map(|&j| self.st.fish[j].clone()).collect();
        let mut b = Battle::with_foes(0, fs, mb_foes(i), None); b.mb = Some(i);
        self.bt = Some(b); self.open(Panel::Fight);
    }
    fn forge_ui(&mut self, tt: usize, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; let g = GT[tt];
        self.g.text("Luyện khí: rèn pháp bảo", x, y + 16.0, 15.0, GOLD); y += 24.0;
        y += self.g.para(&format!("Rèn từ khoáng thạch, yêu đan, thảo dược. Thêm 1 {} (rơi từ boss lịch luyện, bán ở Thương hội) thì chắc chắn lên một phẩm và mạnh hơn 25%. Mỗi lần rèn tốn {} {}.", HON[tt], fmt_num(U[tt] * 10.0), CU[g]), x, y, 12.5, w, DIM) + 6.0;
        if button(&self.g, &self.inp, x, y, w, 36.0, &format!("Thêm Yêu hồn: {} (có {})", if self.lkh { "bật" } else { "tắt" }, self.st.has("hon", tt)), true, self.lkh) { self.lkh = !self.lkh; }
        y += 42.0;
        let hon = self.lkh; let rr = (tt + if hon { 1 } else { 0 }).min(6); let m = if hon { 1.25 } else { 1.0 };
        for i in 0..3 {
            let need = CR[i].iter().map(|(k, v)| format!("{} {}/{}", good_name(k, tt), self.st.has(k, tt), v)).collect::<Vec<_>>().join(", ");
            self.g.rrect(x, y, w, 66.0, 10.0, CARD);
            self.g.text(&format!("{} {}", EQN[i], rk_name(rr)), x + 12.0, y + 20.0, 14.0, INK);
            self.g.text(&format!("+{} đến +{}, 8% ra phẩm cao hơn", ((4 + rr * 7) as f64 * m).round(), ((10 + rr * 7) as f64 * m).round()), x + 12.0, y + 38.0, 11.5, DIM);
            self.g.text(&need, x + 12.0, y + 55.0, 11.0, DIM);
            if button(&self.g, &self.inp, x + w - 76.0, y + 14.0, 68.0, 36.0, "Rèn", self.st.lk_ok(i, tt, hon), false) {
                if let Some(e) = self.st.forge(i, tt, hon) { self.say(format!("Rèn được {} {} +{}. Vào Đệ tử, mục Chỉ số để trang bị.", EQN[i], rk_name(e.r), e.v)); self.st.save(); }
            }
            y += 72.0;
        }
        self.g.text("Phân giải", x, y + 16.0, 15.0, GOLD); y += 24.0;
        y += self.g.para("Đập pháp bảo trong kho thành khoáng thạch cùng phẩm. Đồ đang mặc trên cá không bị đập.", x, y, 12.5, w, DIM) + 4.0;
        for xr in 0..5usize {
            let n = self.st.bag.iter().filter(|e| e.r <= xr).count();
            if button(&self.g, &self.inp, x, y, w, 36.0, &format!("Đập đồ {}{} ({} món)", TN[xr], if xr > 0 { " trở xuống" } else { "" }, n), n > 0, false) { let m = self.st.smash(xr); self.say(m); self.st.save(); }
            y += 42.0;
        }
        y - y0
    }
    // ---------------- động phủ ----------------
    fn dong_phu(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        y += self.g.para("Xây càng cao càng tốn, nhưng cộng thêm vĩnh viễn cho cả đàn.", x, y, 12.5, w, DIM) + 6.0;
        for i in 0..DL.len() {
            let (c, n) = (self.st.dl_x(i), self.st.dl_n(i));
            self.g.rrect(x, y, w, 58.0, 10.0, CARD);
            self.g.text(&format!("{}, cấp {}", DL[i].n, self.st.dl(DL[i].k)), x + 12.0, y + 22.0, 14.5, INK);
            for (j, l) in self.g.wrap(DL[i].d, 11.5, w - 140.0).iter().enumerate() { self.g.text(l, x + 12.0, y + 40.0 + j as f32 * 13.0, 11.5, DIM); }
            if button(&self.g, &self.inp, x + w - 120.0, y + 11.0, 112.0, 36.0, &if n > 0.0 { format!("{} + {} ngọc", fmt_num(c), n) } else { fmt_num(c) }, self.st.xu >= c && self.st.ngoc >= n, false) { if self.st.dl_up(i) { self.say(format!("{} lên cấp {}!", DL[i].n, self.st.dl(DL[i].k))); self.st.save(); } }
            y += 64.0;
        }
        self.g.text("Túi Càn Khôn", x, y + 16.0, 16.0, GOLD); y += 24.0;
        self.g.rrect(x, y, w, 50.0, 10.0, CARD); self.g.text("Mỏ tích được 24 giờ thay vì 8 giờ", x + 12.0, y + 30.0, 13.0, INK);
        if button(&self.g, &self.inp, x + w - 106.0, y + 7.0, 98.0, 36.0, if self.st.tui > 0 { "Đã có" } else { "20.000" }, self.st.tui == 0 && self.st.xu >= 2e4, false) { let m0 = self.st.mo_take(); let _ = m0; self.st.xu -= 2e4; self.st.tui = 1; self.say("Đã có Túi Càn Khôn."); self.st.save(); }
        y += 56.0;
        self.g.text("Danh hiệu", x, y + 16.0, 16.0, GOLD); y += 24.0;
        for (i, (n, c)) in TIT.iter().enumerate() {
            if i as u32 > self.st.tit + 1 { break; }
            let have = (i as u32) < self.st.tit;
            self.g.rrect(x, y, w, 50.0, 10.0, CARD);
            self.g.text(n, x + 12.0, y + 21.0, 14.0, INK);
            self.g.text(if have { "Đã có" } else { "Kinh nghiệm cá +3%" }, x + 12.0, y + 39.0, 11.5, DIM);
            if button(&self.g, &self.inp, x + w - 120.0, y + 7.0, 112.0, 36.0, &if have { "Đã có".into() } else { fmt_num(*c) }, i as u32 == self.st.tit && self.st.xu >= *c, false) { self.st.xu -= c; self.st.tit += 1; self.say(format!("Tông môn được phong danh hiệu {}!", n)); self.st.save(); }
            y += 56.0;
        }
        y - y0
    }
    fn wheel(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        let dt = get_frame_time().min(0.1);
        let wh = &mut self.wh;
        if wh.sp > 0.0 { wh.sp -= dt; let k = (wh.sp / 3.2).max(0.0); wh.a = wh.to - (wh.to - wh.fr) * k * k * k; if wh.sp <= 0.0 { wh.a = wh.to; self.toast = (wh.m.clone(), 4.0); } }
        let (cx, cy, rr) = (x + w / 2.0, y + w * 0.42, w * 0.4);
        let g = &self.g; let a0 = self.wh.a;
        g.circ(cx, cy, rr + 8.0, hex("#8a6a30"));
        for (i, q) in WH.iter().enumerate() {
            let c = hex(q.2); let mid = a0 + i as f32 * std::f32::consts::FRAC_PI_4;
            for s in 0..8 { let a1 = mid - std::f32::consts::FRAC_PI_8 + s as f32 * std::f32::consts::FRAC_PI_4 / 8.0; let a2 = a1 + std::f32::consts::FRAC_PI_4 / 8.0;
                g.tri(vec2(cx, cy), vec2(cx + a1.cos() * rr, cy + a1.sin() * rr), vec2(cx + a2.cos() * rr, cy + a2.sin() * rr), c); }
            let words: Vec<&str> = q.0.split(' ').collect();
            let (l1, l2) = if words.len() > 2 { (words[..2].join(" "), words[2..].join(" ")) } else { (q.0.to_string(), String::new()) };
            let (tx, ty) = (cx + mid.cos() * rr * 0.62, cy + mid.sin() * rr * 0.62);
            g.text_c(&l1, tx, ty + if l2.is_empty() { 4.0 } else { -3.0 }, 10.5, hex("#f0e4c4"));
            if !l2.is_empty() { g.text_c(&l2, tx, ty + 10.0, 10.0, hex("#f0e4c4")); }
        }
        g.circ(cx, cy, 20.0, hex("#c9a45c"));
        g.tri(vec2(cx, cy - rr + 12.0), vec2(cx - 12.0, cy - rr - 14.0), vec2(cx + 12.0, cy - rr - 14.0), hex("#e8d09a"));
        y += w * 0.84 + 6.0;
        let spinning = self.wh.sp > 0.0;
        if button(&self.g, &self.inp, x, y, w, 44.0, if spinning { "Đang quay..." } else { "Quay, 20 ngọc" }, !spinning && self.st.ngoc >= 20.0, true) {
            self.st.ngoc -= 20.0; let mut q = r() * 100.0; let mut i = 0; while i < 7 { q -= WH[i].1; if q < 0.0 { break; } i += 1; }
            let wh = &mut self.wh; wh.fr = wh.a; let tau = std::f32::consts::TAU;
            let base = -std::f32::consts::FRAC_PI_2 - i as f32 * std::f32::consts::FRAC_PI_4 + (r() as f32 - 0.5) * 0.5;
            wh.to = base + tau * (((wh.a - base) / tau).ceil() + 5.0); wh.sp = 3.2;
            let m = self.st.wh_give(i); self.wh.m = format!("Bạn nhận được {}!", m); self.st.save();
        }
        y += 52.0;
        y += self.g.para(&format!("Tỉ lệ: {}.", WH.iter().map(|q| format!("{} {}%", q.0, q.1)).collect::<Vec<_>>().join(", ")), x, y, 12.5, w, DIM);
        y - y0
    }

    // ---------------- đế bá ----------------
    fn bn_line(&self, x: f32, y: f32, w: f32) -> f32 { self.g.para(&format!("Bạn có {} hạ thạch, {} ngọc, {} bản nguyên.", fmt_num(self.st.xu), fmt_num(self.st.ngoc), fmt_num(self.st.bn)), x, y, 13.0, w, INK) + 6.0 }
    fn bang(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; let Some(db) = self.st.db.clone() else { return 0.0 };
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect(); l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        let won = self.st.wd.iter().filter(|w| w.s >= 5).count(); let cur = (0..10).find(|&i| self.st.wd[i].s < 5);
        let tp = TP.iter().find(|t| t.0 == db.tp).map_or("", |t| t.1);
        let rows = [
            ("Chủ nhân", format!("{}, {}, {}", db.n, cg_name(self.st.max_cg().min(CG_MAX)), tp)),
            ("Tiên ao", format!("{}, cấp {}", db.p, self.st.ao)),
            ("Vị diện", format!("{}{}", if won > 0 { format!("Đã chiếm {}, ", won) } else { String::new() }, cur.map_or("đã phá mọi vị diện".to_string(), |i| format!("đang nhắm {}", WD[i].0)))),
            ("Thần ngư", l.iter().take(5).map(|&i| { let f = &self.st.fish[i]; format!("{} ({}{}, {})", f.n, if f.hh.is_empty() { String::new() } else { format!("{}, ", hh_name(&f.hh)) }, HB[f.hb.min(6) as usize], cg_name(f.cg)) }).collect::<Vec<_>>().join("; ")),
            ("Thủy quân", format!("{} quân, sức chiến đấu {}", fmt_num(self.st.army_n()), fmt_num(self.st.army_p()))),
        ];
        let mut h = 34.0; let mut lines = vec![];
        for (k, v) in &rows { let ls = self.g.wrap(v, 12.5, w - 110.0); h += ls.len() as f32 * 15.0 + 6.0; lines.push((*k, ls)); }
        self.g.rrect(x, y, w, h, 10.0, Color::new(0.25, 0.2, 0.1, 0.55));
        self.g.text("Bảng trạng thái vạn cổ", x + 12.0, y + 22.0, 15.0, GOLD); y += 34.0;
        for (k, ls) in lines { self.g.text(k, x + 12.0, y + 12.0, 12.0, DIM); for (j, l) in ls.iter().enumerate() { self.g.text(l, x + 98.0, y + 12.0 + j as f32 * 15.0, 12.5, INK); } y += ls.len() as f32 * 15.0 + 6.0; }
        y - y0 + 8.0
    }
    fn deba(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        if self.st.db.is_none() {
            y += self.g.para("Bạn là một tồn tại cổ xưa vừa tỉnh giấc bên bờ tiên ao. Hãy chọn danh hiệu, tên ao và một thiên phú. Thiên phú tăng theo tông cấp, chọn rồi không đổi được.", x, y, 13.0, w, INK) + 8.0;
            let bw = (w - 10.0) / 2.0;
            if button(&self.g, &self.inp, x, y, bw, 38.0, &format!("Danh hiệu: {}", self.db_n), true, false) { let t = self.db_n.clone(); self.ask_open(AskK::DbN, "Danh hiệu của bạn".into(), t); }
            if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 38.0, &format!("Ao: {}", self.db_p), true, false) { let t = self.db_p.clone(); self.ask_open(AskK::DbP, "Tên tiên ao".into(), t); }
            y += 48.0;
            for (k, n, d) in TP {
                self.g.rrect(x, y, w, 58.0, 10.0, CARD);
                self.g.text(n, x + 12.0, y + 22.0, 14.5, GOLD);
                self.g.text(&format!("{} +{}%", d, (self.st.tp_v() * 100.0).round()), x + 12.0, y + 42.0, 12.0, DIM);
                if button(&self.g, &self.inp, x + w - 76.0, y + 11.0, 68.0, 36.0, "Chọn", true, true) { self.st.db = Some(Db { n: self.db_n.clone(), p: self.db_p.clone(), tp: k.into() }); self.st.cong = now_ms(); self.say(format!("{} thức tỉnh!", self.db_n)); self.st.save(); }
                y += 64.0;
            }
            return y - y0;
        }
        y += self.bang(x, y, w);
        let db = self.st.db.clone().unwrap(); let tp = TP.iter().find(|t| t.0 == db.tp).unwrap();
        self.g.text(tp.1, x, y + 16.0, 16.0, GOLD); y += 24.0;
        y += self.g.para(&format!("{} +{}%, tăng theo tông cấp.", tp.2, (self.st.tp_v() * 100.0).round()), x, y, 12.5, w, DIM) + 8.0;
        self.g.text(&format!("Mở rộng {}", db.p), x, y + 16.0, 16.0, GOLD); y += 24.0;
        y += self.g.para(&format!("Cấp {}: kinh nghiệm cá và linh thạch kiếm được +{}%, mỗi quân đoàn chứa {} quân. Bạn có {} bản nguyên.", self.st.ao, self.st.ao * 3, fmt_num(self.st.cap_q()), fmt_num(self.st.bn)), x, y, 12.5, w, DIM) + 6.0;
        let c = self.st.ao_x();
        if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Nâng tiên ao, {} bản nguyên", fmt_num(c)), self.st.bn >= c, true) { self.st.bn -= c; self.st.ao += 1; self.st.save(); }
        y += 48.0;
        y += self.g.para("Bản nguyên có được khi chinh phạt vị diện và gặp kỳ ngộ. Dùng để nâng tiên ao và thăng căn cốt cho cá (Đệ tử, mục Chỉ số).", x, y, 12.5, w, DIM);
        y - y0
    }
    fn army(&mut self, k: usize, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; self.st.qd_fix();
        y += self.bn_line(x, y, w);
        y += self.g.para(&format!("Tổng {} quân, sức chiến đấu {}.", fmt_num(self.st.army_n()), fmt_num(self.st.army_p())), x, y, 13.5, w, GOLD) + 6.0;
        let cw = (w - 10.0) / 2.0;
        for i in 0..4 {
            let bx = x + (i % 2) as f32 * (cw + 10.0); let by = y + (i / 2) as f32 * 60.0;
            self.g.rrect(bx, by, cw, 54.0, 9.0, if i == k { alpha(hex(QD[i].2), 0.7) } else { alpha(hex(QD[i].2), 0.3) });
            for (j, l) in self.g.wrap(QD[i].0, 11.5, cw - 12.0).iter().take(2).enumerate() { self.g.text(l, bx + 8.0, by + 16.0 + j as f32 * 13.0, 11.5, WHITE); }
            self.g.text(&format!("{} quân, {}", fmt_num(self.st.qd[i].n), fmt_num(self.st.pw_q(i).round())), bx + 8.0, by + 46.0, 11.0, INK);
            if clicked(&self.inp, bx, by, cw, 54.0) { self.panel = Panel::Army(i); }
        }
        y += 126.0;
        let q = self.st.qd[k].clone(); let cap = self.st.cap_q();
        self.g.text(QD[k].0, x, y + 16.0, 16.0, GOLD); y += 24.0;
        y += self.g.para(&format!("{}. Quân số {}/{}. Mỗi quân 30 hạ thạch.", QD[k].1, fmt_num(q.n), fmt_num(cap)), x, y, 12.5, w, DIM) + 6.0;
        let can = (cap - q.n).min((self.st.xu / 30.0).floor()).max(0.0);
        let bw = (w - 10.0) / 2.0;
        if button(&self.g, &self.inp, x, y, bw, 40.0, "Chiêu 10 quân, 300", can >= 10.0, false) { self.st.recruit(k, 10.0); self.st.save(); }
        if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 40.0, &if can > 0.0 { format!("Chiêu {} quân", fmt_num(can)) } else { "Đã đủ quân".into() }, can > 0.0, false) { self.st.recruit(k, can); self.st.save(); }
        y += 48.0;
        let (tx, wn) = (self.st.tr_x(k), self.st.wp_n(k));
        if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Luyện binh cấp {} (+12% mỗi cấp), {} hạ thạch", q.l, fmt_num(tx)), self.st.xu >= tx, false) { self.st.xu -= tx; self.st.qd[k].l += 1; self.st.save(); }
        y += 46.0;
        if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Binh khí cấp {} (+10% mỗi cấp), {} ngọc", q.e, wn), self.st.ngoc >= wn, false) { self.st.ngoc -= wn; self.st.qd[k].e += 1; self.st.save(); }
        y += 50.0;
        let gn = self.st.gen(k).map(|f| format!("{}{}", f.n, if f.hh.is_empty() { String::new() } else { format!(", {}", hh_name(&f.hh)) })).unwrap_or("chưa có".into());
        self.g.text(&format!("Chủ tướng: {}", gn), x, y + 16.0, 16.0, GOLD); y += 24.0;
        y += self.g.para("Cá mạnh làm chủ tướng giúp quân mạnh hơn; cá đã hóa hình cầm quân giỏi hơn hẳn. Chạm vào cá đang chọn để cho nghỉ.", x, y, 12.5, w, DIM) + 6.0;
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].stage() > 1).collect();
        l.sort_by(|a, b| { let (p, q) = (&self.st.fish[*a], &self.st.fish[*b]); (!q.hh.is_empty()).cmp(&!p.hh.is_empty()).then(q.cp().partial_cmp(&p.cp()).unwrap()) });
        let mut pick = None;
        for (j, &fi) in l.iter().take(12).enumerate() {
            let f = &self.st.fish[fi]; let o = (0..4).find(|&q| self.st.qd[q].g == f.id);
            let bx = x + (j % 2) as f32 * (cw + 10.0); let by = y + (j / 2) as f32 * 56.0; let other = o.map_or(false, |q| q != k);
            self.g.rrect(bx, by, cw, 50.0, 9.0, if o == Some(k) { Color::new(0.55, 0.42, 0.18, 0.6) } else { CARD });
            self.g.text(&f.n, bx + 10.0, by + 20.0, 13.5, if other { DIM } else { INK });
            self.g.text(&if other { "Quân khác".to_string() } else if !f.hh.is_empty() { hh_name(&f.hh).to_string() } else { fmt_num(f.cp()) }, bx + 10.0, by + 40.0, 12.0, if other { DIM } else { GOLD });
            if !other && clicked(&self.inp, bx, by, cw, 50.0) { pick = Some(f.id.clone()); }
        }
        y += ((l.len().min(12) + 1) / 2) as f32 * 56.0;
        if let Some(id) = pick { let g = &mut self.st.qd[k].g; *g = if *g == id { String::new() } else { id }; self.st.save(); }
        y - y0
    }
    fn worlds(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; self.st.qd_fix();
        y += self.bn_line(x, y, w);
        y += self.g.para(&format!("Sức chiến đấu thủy quân: {}.", fmt_num(self.st.army_p())), x, y, 13.5, w, GOLD) + 6.0;
        let (cx, cb, any_) = self.st.cong();
        if any_ {
            self.g.rrect(x, y, w, 52.0, 10.0, CARD);
            self.g.text("Cống phẩm ao vệ tinh", x + 12.0, y + 21.0, 14.0, INK);
            self.g.text(&format!("{} hạ thạch, {} bản nguyên, tích tối đa 12 giờ", fmt_num(cx), cb), x + 12.0, y + 40.0, 11.5, DIM);
            if button(&self.g, &self.inp, x + w - 76.0, y + 8.0, 68.0, 36.0, "Thu", cx > 0.0, true) { self.st.take_cong(); self.st.save(); }
            y += 58.0;
        }
        let an = self.st.army_n();
        for i in 0..10 {
            let q = self.st.wd[i].clone(); let o = self.st.w_open(i); let done = q.s >= 5;
            self.g.rrect(x, y, w, 76.0, 10.0, if o { CARD } else { Color::new(0.1, 0.1, 0.12, 0.5) });
            self.g.rect(x, y + 8.0, 4.0, 60.0, hex(WD[i].2));
            self.g.text(WD[i].0, x + 14.0, y + 21.0, 14.5, if o { GOLD } else { DIM });
            self.g.text(&if o { WD[i].1.to_string() } else { format!("Phá {} để mở", WD[i - 1].0) }, x + 14.0, y + 39.0, 11.5, DIM);
            for s in 0..5 { self.g.circ(x + 20.0 + s as f32 * 14.0, y + 52.0, 4.5, if s < q.s { hex("#ffd84a") } else { Color::new(1.0, 1.0, 1.0, 0.2) }); }
            let sub = if done && !q.c.is_empty() { wc_name(&q.c).to_string() } else if o && !done { format!("Địch {}{}", fmt_num(self.st.w_p(i, q.s)), if q.s == 4 { ", Thiên Đạo Ý Chí" } else { "" }) } else { String::new() };
            self.g.text(&sub, x + 14.0, y + 70.0, 11.0, DIM);
            if o {
                let (lab, ok, act) = if done { if q.c.is_empty() { ("Định đoạt".to_string(), true, 1) } else if q.cd > now_ms() { (format!("Chờ {} phút", ((q.cd - now_ms()) / 60000.0).ceil()), false, 0) } else { ("Càn quét".into(), an > 0.0, 0) } } else { ("Xuất chinh".into(), an > 0.0, 0) };
                if button(&self.g, &self.inp, x + w - 100.0, y + 20.0, 92.0, 36.0, &lab, ok, !done) {
                    if act == 1 { self.open(Panel::Decide(i)); } else if let Some(wr) = self.st.war_start(i) { self.war = Some(wr); self.open(Panel::War); self.st.save(); }
                    return y - y0;
                }
            }
            y += 82.0;
        }
        if an <= 0.0 { y += self.g.para("Chưa có quân. Vào Thủy quân để chiêu binh trước.", x, y, 13.0, w, RED); }
        y - y0
    }
    fn decide_page(&mut self, i: usize, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.g.para("Chọn một cách xử trí, chọn rồi không đổi được.", x, y, 13.0, w, INK) + 6.0;
        for (k, n, d) in WC {
            self.g.rrect(x, y, w, 58.0, 10.0, CARD);
            self.g.text(n, x + 12.0, y + 22.0, 14.5, INK);
            for (j, l) in self.g.wrap(d, 11.5, w - 100.0).iter().enumerate() { self.g.text(l, x + 12.0, y + 40.0 + j as f32 * 13.0, 11.5, DIM); }
            let ok = k != "phuc" || self.st.room();
            if button(&self.g, &self.inp, x + w - 76.0, y + 11.0, 68.0, 36.0, if ok { "Chọn" } else { "Hết chỗ" }, ok, false) { if self.st.decide(i, k) { self.say(format!("{}: {}", WD[i].0, n)); self.st.save(); self.open(Panel::Worlds); return y - y0; } }
            y += 64.0;
        }
        y - y0
    }
    fn war_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let Some(mut wr) = self.war.take() else { self.open(Panel::Worlds); return 0.0 };
        let dt = get_frame_time().min(0.1);
        if wr.t > 0.0 { wr.t -= dt; if wr.t <= 0.0 && wr.end == 0 { match self.st.war_check(&wr) { 1 => { self.wmsg = self.st.war_end(&mut wr, true, false); self.st.save(); } 2 => { self.wmsg = self.st.war_end(&mut wr, false, false); self.st.save(); } _ => self.st.war_intent(&mut wr) } } }
        // cảnh
        let k = w / 680.0; let h = 400.0 * k; let d = WD[wr.i];
        let g = &self.g;
        g.rrect(x, y, w, h, 8.0, hex("#070d12")); g.rrect(x, y, w, h, 8.0, alpha(hex(d.2), 0.18));
        let pu = if wr.t > 0.0 { ((1.7 - wr.t) / 1.2).min(1.0).max(0.0) * std::f32::consts::PI } else { 0.0 }; let push = pu.sin() * 95.0;
        for s in 0..2 {
            let fr = if s == 1 { wr.e / wr.em } else { wr.o / wr.om }; let n = (fr * 16.0).ceil() as usize;
            for j in 0..n {
                let side = if s == 1 { -1.0 } else { 1.0 };
                let x0 = if s == 1 { 680.0 } else { 0.0 } + side * (40.0 + (j % 4) as f32 * 46.0 + (j / 4) as f32 * 9.0) + if s == 1 { -push } else { push };
                let yy = 110.0 + (j / 4) as f32 * 72.0 + (self.t * 2.0 + j as f32).sin() * 6.0;
                let sk = if s == 1 { d.3 } else { QD[j % 4].3 };
                let lk = look(&Fish { k: sk.into(), ..Default::default() });
                g.fish(sk, &lk, x + x0 * k, y + yy * k, 12.0 * k, side, self.t * 1.3 + j as f32, 0.0, 1.0);
            }
        }
        if wr.s == 4 && wr.end == 0 { g.circ(x + 425.0 * k, y + 225.0 * k, 70.0 * k, Color::new(1.0, 0.85, 0.5, 0.15)); let lk = look(&Fish { k: d.3.into(), ..Default::default() }); g.fish(d.3, &lk, x + (425.0 - push * 0.7) * k, y + 225.0 * k, 48.0 * k, -1.0, self.t, 0.0, 1.0); }
        for (j, (v, col, txt)) in [(wr.o / wr.om, hex("#5fe8a8"), format!("Ta {}", fmt_num(wr.o.round()))), (wr.e / wr.em, hex("#ff6b5e"), format!("Địch {}", fmt_num(wr.e.round())))].iter().enumerate() {
            let bx = x + if j == 0 { 10.0 } else { w / 2.0 + 5.0 }; let bw = w / 2.0 - 15.0;
            g.rect(bx, y + 10.0, bw, 22.0, Color::new(0.0, 0.0, 0.0, 0.6));
            let ww = (bw - 2.0) * (*v as f32).max(0.0); g.rect(if j == 1 { bx + bw - 1.0 - ww } else { bx + 1.0 }, y + 11.0, ww, 20.0, *col);
            g.text(txt, bx + 6.0, y + 26.0, 12.5, WHITE);
        }
        for f in wr.fx.iter_mut() { f.3 -= dt; f.1 -= 24.0 * dt; if f.3 > 0.0 { g.text_c(&f.2, x + f.0 * k, y + f.1 * k, 20.0, alpha(hex("#ffe27a"), f.3.min(1.0))); } }
        wr.fx.retain(|f| f.3 > 0.0);
        y += h + 8.0;
        let msg = if wr.end > 0 { self.wmsg.clone() } else { format!("{}{}Thám báo: “{}”", wr.log, if wr.log.is_empty() { "" } else { " " }, wr.hint) };
        y += self.g.para(&msg, x, y, 14.0, w, if wr.end == 1 { GOLD } else if wr.end == 2 { RED } else { INK }) + 8.0;
        if wr.end == 0 {
            let bw = (w - 20.0) / 3.0;
            for t in 0..3 { if button(&self.g, &self.inp, x + t as f32 * (bw + 10.0), y, bw, 50.0, &format!("{}: {}", TA[t], TAD[t]), wr.t <= 0.0, true) { self.st.war_tac(&mut wr, t); } }
            y += 58.0;
            if button(&self.g, &self.inp, x, y, w, 40.0, "Rút quân", wr.t <= 0.0, false) { self.wmsg = self.st.war_end(&mut wr, false, true); self.st.save(); }
            y += 48.0;
        } else {
            let i = wr.i; let full = self.st.wd[i].s >= 5 && self.st.wd[i].c.is_empty(); let again = wr.end == 1 && !wr.sw && !full;
            let bw = (w - 10.0) / 2.0;
            if full { if button(&self.g, &self.inp, x, y, w, 44.0, "Định đoạt vị diện này", true, true) { self.open(Panel::Decide(i)); return y - y0; } }
            else {
                if button(&self.g, &self.inp, x, y, bw, 44.0, "Về bản đồ", true, false) { self.open(Panel::Worlds); return y - y0; }
                if again && button(&self.g, &self.inp, x + bw + 10.0, y, bw, 44.0, "Đánh ải tiếp", self.st.army_n() > 0.0, true) { if let Some(n) = self.st.war_start(i) { self.war = Some(n); self.st.save(); return y - y0; } }
            }
            y += 52.0;
        }
        self.war = Some(wr);
        y - y0
    }
    fn tde_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let left = self.st.td_turn();
        y += self.bn_line(x, y, w);
        y += self.g.para(&format!("Kỳ ngộ: mỗi lựa chọn có thể thành hoặc hỏng. Hôm nay còn {} lượt có thưởng.", left), x, y, 12.5, w, DIM) + 8.0;
        match self.st.tde.clone() {
            None => { if button(&self.g, &self.inp, x, y, w, 44.0, "Gặp kỳ ngộ", true, true) { self.st.td_new(); self.st.save(); } y += 52.0; }
            Some(e) => {
                let ev = &TDE[e.i.min(TDE.len() - 1)];
                let lines = self.g.wrap(ev.d, 14.0, w - 24.0); let h = 20.0 + lines.len() as f32 * 19.0;
                self.g.rrect(x, y, w, h, 10.0, Color::new(0.25, 0.2, 0.1, 0.55));
                for (j, l) in lines.iter().enumerate() { self.g.text(l, x + 12.0, y + 24.0 + j as f32 * 19.0, 14.0, INK); }
                y += h + 10.0;
                if e.r.is_empty() {
                    for c in 0..3 { if button(&self.g, &self.inp, x, y, w, 42.0, ev.c[c].t, true, false) { self.st.td_pick(c); self.st.save(); } y += 48.0; }
                } else {
                    y += self.g.para(&e.r, x, y, 14.0, w, GOLD) + 10.0;
                    let wait = e.t > now_ms();
                    if button(&self.g, &self.inp, x, y, w, 42.0, &if wait { format!("Kỳ ngộ mới sau {} phút", ((e.t - now_ms()) / 60000.0).ceil()) } else { "Gặp kỳ ngộ mới".into() }, !wait, true) { self.st.td_new(); self.st.save(); }
                    y += 50.0;
                }
            }
        }
        if self.st.db.is_some() { y += 6.0; y += self.bang(x, y, w); }
        y - y0
    }

    // ---------------- linh tuyền, sự kiện, đồ giám, phi thăng ----------------
    fn cau_page(&mut self, i: usize, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let bw = (w - 20.0) / 3.0;
        for (j, c) in CAU.iter().enumerate() {
            let ok = self.st.lv >= c.2;
            if button(&self.g, &self.inp, x + j as f32 * (bw + 10.0), y, bw, 46.0, &if ok { format!("{} · {}", c.0, fmt_num(c.1)) } else { format!("{} · tông cấp {}", c.0, c.2) }, ok, j == i) && self.cau.is_none() { self.panel = Panel::Cau(j); }
        }
        y += 54.0;
        let q = &CAU[i];
        y += self.g.para("Tán tu thường lui tới Linh Tuyền. Tung linh võng 3 lần, bấm khi vạch nằm trong vùng xanh. Trúng cả 3 thì 75% chiêu mộ được, trúng 2 thì 35%.", x, y, 12.5, w, DIM) + 4.0;
        let names: Vec<String> = q.3.iter().filter(|k| has_sp(k)).map(|k| if self.st.dex_n(k) > 0 { sp_name(k).to_string() } else { format!("{} (mới)", sp_name(k)) }).collect();
        y += self.g.para(&format!("Tán tu quanh đây: {}.", names.join(", ")), x, y, 12.5, w, INK) + 8.0;
        // hồ câu
        let h = 110.0; let dt = get_frame_time().min(0.1);
        self.g.rrect(x, y, w, h, 12.0, hex("#12343c")); self.g.rrect(x, y, w, h * 0.4, 12.0, Color::new(1.0, 1.0, 1.0, 0.04));
        if let Some(cg) = self.cau.as_mut() {
            cg.ph += dt * (1.4 + cg.n as f32 * 0.35);
            let p = (cg.ph.sin() * 0.5 + 0.5) as f32;
            self.g.rect(x + 16.0 + cg.z * (w - 32.0), y + 40.0, cg.zw * (w - 32.0), 30.0, Color::new(0.37, 0.9, 0.6, 0.45));
            self.g.rect(x + 16.0, y + 54.0, w - 32.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.25));
            self.g.rect(x + 16.0 + p * (w - 32.0) - 2.0, y + 32.0, 4.0, 46.0, hex("#ffe27a"));
            for k in 0..3 { self.g.circ(x + w / 2.0 - 24.0 + k as f32 * 24.0, y + 92.0, 7.0, if k < cg.n as usize { if cg.hits & (1 << k) != 0 { hex("#5fe8a8") } else { RED } } else { Color::new(1.0, 1.0, 1.0, 0.2) }); }
        } else { self.g.text_c("Mặt nước Linh Tuyền gợn sóng...", x + w / 2.0, y + 60.0, 14.0, DIM); }
        y += h + 8.0;
        if !self.cau_msg.is_empty() { y += self.g.para(&self.cau_msg.clone(), x, y, 14.0, w, GOLD) + 6.0; }
        if let Some(cg) = self.cau {
            if button(&self.g, &self.inp, x, y, w, 48.0, &format!("Tung linh võng ({}/3)", cg.n + 1), true, true) {
                let p = (cg.ph.sin() * 0.5 + 0.5) as f32; let hit = p >= cg.z && p <= cg.z + cg.zw;
                let mut c2 = cg; if hit { c2.hits |= 1 << c2.n; } c2.n += 1; c2.z = 0.1 + r() as f32 * 0.65;
                if c2.n >= 3 { self.cau = None; let s = c2.hits.count_ones(); let (m, egg) = self.st.cau_end(i, s); self.cau_msg = m; self.st.save(); if egg { let n = self.st.eggs.len() - 1; self.hatch(n); return y - y0; } }
                else { self.cau = Some(c2); }
            }
        } else if button(&self.g, &self.inp, x, y, w, 48.0, &format!("Thả câu, {} hạ thạch", fmt_num(q.1)), self.st.xu >= q.1 && self.st.lv >= q.2, true) {
            self.st.xu -= q.1; self.cau_msg.clear(); self.cau = Some(CauG { n: 0, hits: 0, ph: 0.0, z: 0.1 + r() as f32 * 0.65, zw: 0.18 });
        }
        y + 56.0 - y0
    }
    fn event_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; let e = &EV[day_n(0)];
        let el = self.g.wrap(&format!("Hôm nay gọi về {}. Ngày mai: {}.", e.1.iter().map(|k| sp_name(k)).collect::<Vec<_>>().join(" và "), EV[day_n(1)].0), 12.5, w - 24.0);
        let eh = 44.0 + el.len() as f32 * 16.0;
        self.g.rrect(x, y, w, eh, 10.0, alpha(hex(e.2), 0.3));
        self.g.text(e.0, x + 12.0, y + 26.0, 18.0, GOLD);
        for (j, l) in el.iter().enumerate() { self.g.text(l, x + 12.0, y + 46.0 + j as f32 * 16.0, 12.5, INK); }
        y += eh + 8.0;
        y += self.g.para(&format!("Bạn có {} điểm sự kiện. Vượt ải, đào khoáng, luyện đan, kết đạo lữ đều được cộng điểm. Điểm dư giữ sang ngày sau.", fmt_num(self.st.evp.floor())), x, y, 13.0, w, INK) + 6.0;
        let l = self.st.ev_left();
        if button(&self.g, &self.inp, x, y, w, 44.0, &if l > 0 { format!("Vớt bong bóng báu (còn {} lượt)", l) } else { "Hết lượt vớt hôm nay".into() }, l > 0, true) { self.st.evd.n += 1; self.st.save(); self.bub = Some(BubG { t: 20.0, s: 0, b: vec![], n: 0.0, fx: vec![], end: false }); self.open(Panel::Bubble); return y - y0; }
        y += 52.0;
        let t0 = self.st.max_tier();
        self.g.text(&format!("Đổi quà giai đoạn {}", TN[t0]), x, y + 16.0, 16.0, GOLD); y += 26.0;
        let xx = (EVP[t0] * 0.3).round();
        let mut rows: Vec<(char, usize, String, String, f64)> = vec![];
        for (j, k) in e.1.iter().enumerate() { if has_sp(k) { rows.push(('e', j, format!("Linh noãn {}", sp_name(k)), "Phẩm ngẫu nhiên theo giai đoạn".into(), EVP[t0])); } }
        for j in 0..RCP.len() { rows.push(('p', j, format!("2 {}", rcp_name(j, t0)), rcp_desc(j, t0), xx)); }
        rows.push(('y', 0, format!("10 {}", good_name("yd", t0)), format!("Nguyên liệu luyện đan giai đoạn {}", TN[t0]), xx));
        rows.push(('b', 0, format!("Một lá bùa {} cấp", TN[t0]), "Ngẫu nhiên".into(), (xx * 0.5).round()));
        rows.push(('n', 0, "5 ngọc".into(), String::new(), 100.0));
        for (c, j, n, d, cost) in rows {
            self.g.rrect(x, y, w, 52.0, 9.0, CARD);
            self.g.text(&n, x + 12.0, y + 21.0, 14.0, INK);
            let dl = self.g.wrap(&d, 11.0, w - 130.0); if let Some(l0) = dl.first() { self.g.text(l0, x + 12.0, y + 39.0, 11.0, DIM); }
            if button(&self.g, &self.inp, x + w - 110.0, y + 8.0, 102.0, 36.0, &format!("{} điểm", fmt_num(cost)), self.st.evp >= cost, false) { if let Some(m) = self.st.ev_ex(c, j, t0) { self.say(format!("Đổi được {}", m)); self.st.save(); } else { self.say("Chưa đổi được: hết chỗ hoặc thiếu điểm."); } }
            y += 58.0;
        }
        y - y0
    }
    fn bubble(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let Some(mut v) = self.bub.take() else { self.open(Panel::Event); return 0.0 };
        let dt = get_frame_time().min(0.1); let e = &EV[day_n(0)];
        let k = w / 680.0; let h = 760.0 * k;
        y += self.g.para(&if v.end { format!("Được {} điểm sự kiện", v.s) } else { format!("Còn {} giây, {} điểm. Tránh nhím biển!", v.t.max(0.0).ceil(), v.s) }, x, y, 14.0, w, GOLD) + 4.0;
        v.t -= dt; v.n -= dt;
        if !v.end && v.n < 0.0 { v.n = 0.34; let q = r(); let ty = if q < 0.2 { 2 } else if q < 0.34 { 3 } else if q < 0.42 { 4 } else { 1 };
            v.b.push(BubB { x: 60.0 + r() as f32 * 560.0, y: 820.0, r: match ty { 4 => 52.0, 1 => 38.0, _ => 44.0 }, ty, v: [0, 2, 5, -6, 10][ty as usize], sp: 150.0 + r() as f32 * 130.0 + (20.0 - v.t) * 5.0, k: e.1[gen_range(0, 2)], w: r() as f32 * 6.0 }); }
        let tm = self.t;
        for b in v.b.iter_mut() { b.y -= b.sp * dt; b.x += (tm * 2.0 + b.w).sin() * 0.8; }
        v.b.retain(|b| b.y > -60.0);
        if let Some(c) = self.inp.click { if !v.end && c.y > y && c.y < y + h { let (px, py) = ((c.x - x) / k, (c.y - y) / k);
            if let Some(bi) = (0..v.b.len()).filter(|&i| vec2(v.b[i].x, v.b[i].y).distance(vec2(px, py)) < v.b[i].r + 18.0).min_by(|a, b2| vec2(v.b[*a].x, v.b[*a].y).distance(vec2(px, py)).partial_cmp(&vec2(v.b[*b2].x, v.b[*b2].y).distance(vec2(px, py))).unwrap()) {
                let b = v.b.remove(bi); v.s = (v.s + b.v).max(0); v.fx.push((b.x, b.y, format!("{}{}", if b.v > 0 { "+" } else { "" }, b.v), 1.0, b.v > 0)); }
            self.inp.click = None; } }
        let g = &self.g;
        g.rrect(x, y, w, h, 12.0, hex("#071219")); g.rrect(x, y, w, h * 0.5, 12.0, alpha(hex(e.2), 0.18));
        for b in &v.b {
            let (bx, by, br) = (x + b.x * k, y + b.y * k, b.r * k);
            if b.y * k > h + 40.0 { continue; }
            if b.ty == 3 { for j in 0..12 { let a = j as f32 * 0.5236; g.line(bx, by, bx + a.cos() * br, by + a.sin() * br, 2.0, hex("#2a1a3a")); } g.circ(bx, by, br * 0.55, hex("#2a1a3a")); g.circ(bx, by, 9.0 * k, hex("#ff6a6a")); continue; }
            g.circ(bx, by, br, Color::new(1.0, 1.0, 1.0, 0.22)); g.ring(bx, by, br, 2.0, WHITE);
            if b.ty == 4 { let lk = look(&Fish { k: b.k.into(), ..Default::default() }); g.fish(b.k, &lk, bx, by, 22.0 * k, 1.0, tm, 0.0, 1.0); } else { g.circ(bx, by, if b.ty == 2 { 14.0 } else { 7.0 } * k, if b.ty == 2 { hex("#ffe96b") } else { WHITE }); }
        }
        for f in v.fx.iter_mut() { f.3 -= dt * 1.5; f.1 -= 50.0 * dt; g.text_c(&f.2, x + f.0 * k, y + f.1 * k, 22.0, alpha(if f.4 { hex("#ffe96b") } else { hex("#ff8a8a") }, f.3.max(0.0))); }
        v.fx.retain(|f| f.3 > 0.0);
        y += h + 8.0;
        if v.t <= 0.0 && !v.end { v.end = true; v.b.clear(); self.st.evp += v.s as f64; self.st.st_add("ev", 1.0); self.st.save(); }
        if v.end {
            let bw = (w - 10.0) / 2.0; let l = self.st.ev_left();
            if button(&self.g, &self.inp, x, y, bw, 44.0, "Quay lại", true, false) { self.open(Panel::Event); return y - y0; }
            if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 44.0, &if l > 0 { format!("Chơi tiếp, còn {}", l) } else { "Hết lượt".into() }, l > 0, true) { self.st.evd.n += 1; self.st.save(); self.bub = Some(BubG { t: 20.0, s: 0, b: vec![], n: 0.0, fx: vec![], end: false }); return y - y0; }
            y += 52.0;
        }
        self.bub = Some(v);
        y - y0
    }
    fn dex(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        let ks = sp_keys(); let got = ks.iter().filter(|k| self.st.dex_n(k) > 0).count();
        y += self.g.para(&format!("Đã có {}/{} loài, {}/{} giống theo độ hiếm.", got, ks.len(), self.st.alb.len(), ks.len() * 7), x, y, 14.0, w, INK) + 6.0;
        let cw = (w - 10.0) / 2.0;
        for (s, tt) in [("", "Mua ở cửa hàng"), ("cau", "Chỉ câu được ở Linh Tuyền"), ("sk", "Chỉ có ở sự kiện"), ("mu", "Chỉ có khi dị biến lúc nở")] {
            let l: Vec<&str> = ks.iter().copied().filter(|k| vs(&sp(k)["src"]) == s).collect();
            if l.is_empty() { continue; }
            self.g.text(tt, x, y + 16.0, 15.0, GOLD); y += 24.0;
            for (j, k) in l.iter().enumerate() {
                let bx = x + (j % 2) as f32 * (cw + 10.0); let by = y + (j / 2) as f32 * 66.0; let has = self.st.dex_n(k) > 0;
                self.g.rrect(bx, by, cw, 60.0, 9.0, CARD);
                let lk = look(&Fish { k: k.to_string(), ..Default::default() });
                self.g.fish(k, &lk, bx + 26.0, by + 26.0, (vf(&sp(k)["s"]) as f32 * 0.35).min(15.0), 1.0, self.t, 0.0, if has { 1.0 } else { 0.25 });
                self.g.text(sp_name(k), bx + 52.0, by + 20.0, 12.5, if has { INK } else { DIM });
                let st_ = src_t(k); let sl = self.g.wrap(&st_, 10.0, cw - 58.0); if let Some(s0) = sl.first() { self.g.text(s0, bx + 52.0, by + 35.0, 10.0, DIM); }
                for n in 0..7 { let on = self.st.alb.contains_key(&format!("{}{}", k, n)); self.g.circ(bx + 56.0 + n as f32 * 11.0, by + 48.0, 4.0, if on { rk_color(n) } else { Color::new(1.0, 1.0, 1.0, 0.15) }); }
            }
            y += ((l.len() + 1) / 2) as f32 * 66.0 + 6.0;
        }
        y - y0
    }
    fn ptb(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.g.para(&format!("Tiên duyên của tông môn: {}. {}.", self.st.tdu, self.st.td_txt()), x, y, 14.0, w, GOLD) + 6.0;
        y += self.g.para(&format!("Đệ tử từ {} trở lên có thể phi thăng ở Đệ tử, mục Chỉ số: rời tông môn, khắc tên lên bảng này và để lại Tiên duyên cho cả đàn.", cg_name(PTC)), x, y, 12.5, w, DIM) + 8.0;
        if self.st.pt.is_empty() { self.g.text("Chưa có đệ tử nào phi thăng.", x, y + 16.0, 14.0, DIM); return y + 30.0 - y0; }
        for p in self.st.pt.clone() {
            self.g.rrect(x, y, w, 58.0, 10.0, CARD);
            let lk = look(&Fish { k: p.k.clone(), g: p.g.clone(), ..Default::default() });
            self.g.fish(&p.k, &lk, x + 30.0, y + 29.0, 16.0, 1.0, self.t, 0.0, 1.0);
            self.g.text(&p.n, x + 60.0, y + 22.0, 14.5, INK);
            self.g.text(&format!("{}, cấp {}, {}, để lại {} Tiên duyên", cg_name(p.cg), p.lv, rk_name(p.r), p.td), x + 60.0, y + 42.0, 11.5, DIM);
            y += 64.0;
        }
        y - y0
    }
    fn realms(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; let mc = self.st.max_cg();
        y += self.g.para("Đầy kinh nghiệm ở cấp cuối mỗi cảnh giới thì thiên kiếp giáng xuống để lên cảnh giới mới. Ải cuối mỗi giới phải phá ở Vượt ải mới phi thăng lên giới trên được.", x, y, 12.5, w, DIM) + 6.0;
        for c in 1..=CG_MAX {
            let (v, g) = brk(c - 1); let gate = matches!(c - 1, 18 | 33 | 42);
            let on = c <= mc; let nx = c == mc + 1;
            self.g.rrect(x, y, w, 44.0, 8.0, if nx { Color::new(0.55, 0.42, 0.18, 0.5) } else { CARD });
            self.g.text(&format!("{}. {}", c, cg_name(c)), x + 12.0, y + 19.0, 14.0, if on { GOLD } else { INK });
            self.g.text(&format!("Cấp {} đến {} · độ kiếp {} {}{}", c * 10, (c * 10 + 9).min(459), fmt_num(v), CU[g], if gate { " · cần phá ải" } else { "" }), x + 12.0, y + 36.0, 11.0, DIM);
            if on { self.g.text("Đã đạt", x + w - 60.0, y + 26.0, 11.5, hex("#8fe0ac")); }
            y += 48.0;
        }
        y - y0
    }
    fn tui(&mut self, tab: u8, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        match tab {
            0 => { y += self.bag_page(x, y, w); }
            1 => {
                y += self.g.para("Đan dược trong túi. Chạm vào cá trong bể hoặc vào Đệ tử để cho cá dùng.", x, y, 12.5, w, DIM) + 6.0;
                let mut any_ = false;
                for t0 in 0..7 {
                    let n = self.st.med.get(t0).copied().unwrap_or(0) as i64; if n > 0 { any_ = true; self.g.rrect(x, y, w, 36.0, 8.0, CARD); self.g.text(vs(&t("MED")[t0][0]), x + 12.0, y + 23.0, 13.5, INK); self.g.text(&format!("x{}", n), x + w - 50.0, y + 23.0, 13.5, GOLD); y += 42.0; }
                    for k in ["tu", "pha", "the"] { let n = self.st.has(k, t0); if n > 0 { any_ = true; self.g.rrect(x, y, w, 36.0, 8.0, CARD); self.g.text(&good_name(k, t0), x + 12.0, y + 23.0, 13.5, INK); self.g.text(&format!("x{}", n), x + w - 50.0, y + 23.0, 13.5, GOLD); y += 42.0; } }
                }
                if !any_ { self.g.text("Chưa có đan dược.", x, y + 16.0, 14.0, DIM); y += 28.0; }
            }
            _ => {
                let mut any_ = false;
                for (k, nm) in [("thao", "Thảo dược"), ("khoang", "Khoáng thạch"), ("yd", "Yêu đan"), ("hon", "Yêu hồn")] {
                    let l: Vec<usize> = (0..7).filter(|&t0| self.st.has(k, t0) > 0).collect(); if l.is_empty() { continue; } any_ = true;
                    self.g.text(nm, x, y + 16.0, 15.0, GOLD); y += 24.0;
                    for t0 in l { self.g.rrect(x, y, w, 34.0, 8.0, CARD); self.g.text(&good_name(k, t0), x + 12.0, y + 22.0, 13.0, INK); self.g.text(&format!("x{}", self.st.has(k, t0)), x + w - 60.0, y + 22.0, 13.0, GOLD); y += 40.0; }
                }
                if !any_ { self.g.text("Chưa có vật liệu.", x, y + 16.0, 14.0, DIM); y += 28.0; }
            }
        }
        y - y0
    }

    // ---------------- sao lưu ----------------
    fn luu(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.g.para("Mã sao lưu chứa toàn bộ tiến trình. Chép mã rồi dán vào ghi chú hoặc tin nhắn để giữ, hoặc để chuyển sang máy khác. Bản web cũng khôi phục được bằng mã này, và ngược lại.", x, y, 13.0, w, INK) + 8.0;
        if button(&self.g, &self.inp, x, y, w, 46.0, "Chép mã sao lưu", true, true) { self.st.save(); let c = self.st.export_code(); crate::platform::copy(&c); self.say(format!("Đã chép mã ({} ký tự). Dán vào nơi an toàn nhé.", c.len())); }
        y += 56.0;
        self.g.text("Khôi phục", x, y + 16.0, 16.0, GOLD); y += 26.0;
        y += self.g.para("Chép mã ở máy cũ hoặc bản web, rồi bấm Đọc mã. Khôi phục sẽ thay toàn bộ bể hiện tại.", x, y, 12.5, w, DIM) + 6.0;
        if self.lu_t > 0.0 { self.lu_t -= get_frame_time(); if self.lu_t <= 0.0 { let c = crate::platform::paste(); self.lu = Some(match State::import_code(&c) { Ok(s) => Ok((c, s.fish.len(), s.xu)), Err(e) => Err(e) }); } }
        if button(&self.g, &self.inp, x, y, w, 44.0, if self.lu_t > 0.0 { "Đang đọc..." } else { "Đọc mã đã chép" }, self.lu_t <= 0.0, false) { let _ = crate::platform::paste(); self.lu_t = 0.4; self.lu = None; }
        y += 52.0;
        match self.lu.clone() {
            Some(Ok((c, n, xu))) => {
                y += self.g.para(&format!("Mã hợp lệ: {} con cá, {} hạ thạch.", n, fmt_num(xu)), x, y, 13.5, w, hex("#8fe0ac")) + 6.0;
                let cf = self.sell_confirm.as_ref().map_or(false, |(k, _)| k == "luu");
                if button(&self.g, &self.inp, x, y, w, 44.0, if cf { "Bấm lần nữa để thay bể hiện tại" } else { "Khôi phục, thay bể hiện tại" }, true, cf) {
                    if cf { if let Ok(s) = State::import_code(&c) { self.st = s; self.st.save(); self.lu = None; self.sell_confirm = None; self.cur = "chinh".into(); self.food.clear(); self.play = None; self.panel = Panel::None; self.say("Đã khôi phục bể cá."); return y - y0; } }
                    else { self.sell_confirm = Some(("luu".into(), 5.0)); }
                }
                y += 52.0;
            }
            Some(Err(e)) => { y += self.g.para(&e, x, y, 13.5, w, RED) + 6.0; }
            None => {}
        }
        self.g.text("Mã quà", x, y + 16.0, 16.0, GOLD); y += 26.0;
        if button(&self.g, &self.inp, x, y, w, 44.0, "Nhập mã quà", true, false) { self.ask_open(AskK::Gift, "Nhập mã quà".into(), String::new()); }
        y += 52.0;
        y - y0
    }

    // ---------------- mở rộng: thỉnh cầu, đua, thám hiểm, đèn, nghiên cứu, trợ thủ, nền ----------------
    /// lưới chọn cá; why trả về lý do không chọn được (rỗng là chọn được)
    fn fish_grid(&mut self, x: f32, y0: f32, w: f32, ok_lab: &str, why: &dyn Fn(&State, &Fish) -> String) -> (f32, Option<usize>) {
        let cw = (w - 10.0) / 2.0; let mut pick = None; let mut j = 0;
        for fi in 0..self.st.fish.len() {
            let f = &self.st.fish[fi]; if away(f) { continue; }
            let wy = why(&self.st, f); let ok = wy.is_empty();
            let bx = x + (j % 2) as f32 * (cw + 10.0); let by = y0 + (j / 2) as f32 * 56.0; j += 1;
            self.g.rrect(bx, by, cw, 50.0, 9.0, CARD);
            self.g.fish(&f.k, &look(f), bx + 22.0, by + 25.0, 9.0, 1.0, self.t, 0.0, if ok { 1.0 } else { 0.4 });
            self.g.text(&f.n, bx + 42.0, by + 20.0, 13.0, if ok { INK } else { DIM });
            self.g.text(if ok { ok_lab } else { &wy }, bx + 42.0, by + 39.0, 11.5, if ok { GOLD } else { DIM });
            if ok && clicked(&self.inp, bx, by, cw, 50.0) { pick = Some(fi); }
        }
        (((j + 1) / 2) as f32 * 56.0, pick)
    }
    fn don(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; self.st.fill_orders();
        y += self.g.para("Các tông môn khác xin rước đệ tử về giúp sức, trả lễ hậu hơn tiễn xuống núi thường. Chỉ nhận đệ tử trưởng thành, khỏe mạnh, đúng loài và đạt độ hiếm yêu cầu trở lên.", x, y, 12.5, w, DIM) + 8.0;
        for i in 0..self.st.od.len() {
            let o = self.st.od[i].clone();
            self.g.rrect(x, y, w, 70.0, 10.0, CARD);
            if o.t > now_ms() { self.g.text("Khách mới đang tới", x + 12.0, y + 28.0, 14.0, INK); self.g.text(&format!("Chờ khoảng {} phút", ((o.t - now_ms()) / 60000.0).ceil()), x + 12.0, y + 48.0, 12.0, DIM); y += 76.0; continue; }
            let lk = look(&Fish { k: o.k.clone(), ..Default::default() });
            self.g.fish(&o.k, &lk, x + 30.0, y + 35.0, 13.0, 1.0, self.t, 0.0, 1.0);
            self.g.text(sp_name(&o.k), x + 58.0, y + 24.0, 14.5, INK); rank_chip(&self.g, x + 58.0, y + 32.0, o.r);
            let (v, g) = self.st.st_pay2(o.x);
            self.g.text(&format!("Trả {} {} và {} ngọc", fmt_num(v), CU[g], o.n), x + 58.0, y + 64.0, 11.5, DIM);
            let m = self.st.od_match(i);
            let cf = self.sell_confirm.as_ref().map_or(false, |(k, _)| *k == format!("od{}", i));
            if button(&self.g, &self.inp, x + w - 112.0, y + 6.0, 104.0, 30.0, &match m { Some(fi) => if cf { "Chạm lần nữa".into() } else { format!("Giao {}", self.st.fish[fi].n) }, None => "Chưa có".into() }, m.is_some(), cf) {
                if cf { if let Some(t) = self.st.deliver(i) { self.say(t); self.st.save(); self.sell_confirm = None; } } else { self.sell_confirm = Some((format!("od{}", i), 5.0)); }
            }
            if button(&self.g, &self.inp, x + w - 112.0, y + 38.0, 104.0, 26.0, "Bỏ qua", true, false) { self.st.od_skip(i); self.st.save(); }
            y += 76.0;
        }
        y - y0
    }
    fn dua_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        if self.race.is_none() {
            y += self.g.para("Phí 50 hạ thạch. Chọn cá trưởng thành rồi bấm thật nhanh nút Bơi. Cá vui và cảnh giới cao bơi nhanh hơn.", x, y, 12.5, w, DIM) + 8.0;
            let poor = self.st.xu < 50.0;
            let (h, p) = self.fish_grid(x, y, w, "Đua", &|_s, f| if f.stage() < 2 { "Cần cấp 10".into() } else if !f.ill.is_empty() { "Đang bệnh".into() } else if f.hg < 15.0 { "Đang đói".into() } else if poor { "Thiếu 50 hạ thạch".into() } else { String::new() });
            y += h;
            if let Some(fi) = p { self.st.xu -= 50.0; let f = &self.st.fish[fi]; let ks = sp_keys();
                let mut ps = vec![RaceP { f: f.clone(), x: 0.0, b: 0.0, v: 5.6 + f.cg as f32 * 0.3 + f.joy / 140.0 + f.rk() as f32 * 0.2 + f.sv(2) as f32 * 0.02, s: r() as f32 * 9.0 }];
                for _ in 0..3 { let k = ks[gen_range(0, ks.len().min(7))]; ps.push(RaceP { f: Fish { k: k.into(), lv: 10, ..Default::default() }, x: 0.0, b: 0.0, v: 9.2 + r() as f32 * 2.6 + (self.st.lv as f32 * 0.08).min(2.0), s: r() as f32 * 9.0 }); }
                self.race = Some(Race { ps, w: 2.0, end: vec![], done: String::new() }); }
            return y - y0;
        }
        let dt = get_frame_time().min(0.1); let tt = self.t;
        let mut rc = self.race.take().unwrap();
        rc.w -= dt;
        if rc.w <= 0.0 && rc.done.is_empty() { for (i, p) in rc.ps.iter_mut().enumerate() { if p.x >= 100.0 { continue; } if i == 0 { p.b = (p.b - 6.0 * dt).max(0.0); } p.x += (p.v + p.b + if i > 0 { (tt * 2.0 + p.s).sin() * 1.6 } else { 0.0 }) * dt; if p.x >= 100.0 { rc.end.push(i); } } }
        let k = w / 680.0; let h = 420.0 * k;
        for i in 0..4 { self.g.rect(x, y + i as f32 * 105.0 * k, w, 105.0 * k, if i == 0 { hex("#2a4a40") } else if i % 2 == 1 { hex("#153a42") } else { hex("#1b4750") }); }
        for i in 0..14 { let c = if i % 2 == 1 { WHITE } else { hex("#14202b") }; self.g.rect(x + 600.0 * k, y + i as f32 * 30.0 * k, 14.0 * k, 30.0 * k, c); }
        for (i, p) in rc.ps.iter().enumerate() { let px = x + (50.0 + p.x.min(100.0) * 5.5) * k; let py = y + (i as f32 * 105.0 + 53.0) * k; self.g.fish(&p.f.k, &look(&p.f), px, py, 26.0 * k, 1.0, tt * (6.0 + p.b * 2.0), 0.0, 1.0); }
        y += h + 8.0;
        let msg = if rc.w > 0.0 { format!("Chuẩn bị... {}", rc.w.ceil()) } else if !rc.done.is_empty() { rc.done.clone() } else { "Bấm liên tục! Cá của bạn ở làn trên cùng".into() };
        y += self.g.para(&msg, x, y, 15.0, w, GOLD) + 6.0;
        if rc.done.is_empty() {
            if button(&self.g, &self.inp, x, y, w, 84.0, "Bơi!", true, true) && rc.w <= 0.0 { rc.ps[0].b = (rc.ps[0].b + 2.2).min(8.0); }
            y += 92.0;
            if rc.w <= 0.0 && rc.end.contains(&0) {
                let pos = rc.end.iter().position(|&i| i == 0).unwrap();
                self.st.st_add("dua", 1.0); if pos == 0 { self.st.st_add("thang", 1.0); }
                let id = rc.ps[0].f.id.clone(); let mut bonus = String::new();
                if let Some(fi) = self.st.find(&id) { let f = &mut self.st.fish[fi]; f.joy = (f.joy + 8.0 - pos as f32 * 3.0).min(100.0); f.hg = (f.hg - 8.0).max(5.0); f.tm += 3.0; }
                match pos { 0 => { let (v, g) = self.st.st_pay2(200.0 + self.st.lv as f64 * 10.0); self.st.add_l(v, g); self.st.ngoc += 1.0; bonus = format!(", thưởng {} {} và 1 ngọc", fmt_num(v), CU[g]); } 1 => { self.st.xu += 100.0; bonus = ", thưởng 100 hạ thạch".into(); } 2 => { self.st.xu += 40.0; bonus = ", thưởng 40 hạ thạch".into(); } _ => {} }
                rc.done = format!("Về thứ {}{}", pos + 1, if bonus.is_empty() { ", lần sau cố hơn nhé".to_string() } else { bonus }); self.st.save();
            }
        } else {
            let bw = (w - 10.0) / 2.0;
            if button(&self.g, &self.inp, x, y, bw, 44.0, "Quay lại", true, false) { self.open(Panel::Act); return y - y0; }
            if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 44.0, "Đua tiếp", true, true) { return y - y0; }
            y += 52.0;
        }
        self.race = Some(rc);
        y - y0
    }
    fn xa_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.g.para("Cử cá đi tìm kho báu, tối đa 3 con cùng lúc. Cá càng hiếm, cảnh giới càng cao thì mang về càng nhiều.", x, y, 12.5, w, DIM) + 8.0;
        let out: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].tk == "xa").collect();
        for fi in out.clone() {
            let f = &self.st.fish[fi]; let wt = f.back - now_ms();
            self.g.rrect(x, y, w, 54.0, 10.0, CARD);
            self.g.fish(&f.k, &look(f), x + 26.0, y + 27.0, 11.0, 1.0, self.t, 0.0, 1.0);
            self.g.text(&f.n, x + 52.0, y + 22.0, 14.0, INK); self.g.text(XA[(f.xa as usize).min(2)].0, x + 52.0, y + 41.0, 12.0, DIM);
            if button(&self.g, &self.inp, x + w - 120.0, y + 9.0, 112.0, 36.0, &if wt > 0.0 { format!("Còn {} phút", (wt / 60000.0).ceil()) } else { "Đón về".into() }, wt <= 0.0, true) { if let Some(m) = self.st.xa_back(fi) { self.say(m); self.st.save(); } }
            y += 60.0;
        }
        if out.len() < 3 {
            self.g.text("Chọn nơi đến", x, y + 16.0, 16.0, GOLD); y += 24.0;
            let bw = (w - 20.0) / 3.0;
            for (i, z) in XA.iter().enumerate() { if button(&self.g, &self.inp, x + i as f32 * (bw + 10.0), y, bw, 44.0, &format!("{}, {} phút", z.0, z.1), true, i == self.xa_k) { self.xa_k = i; } }
            y += 52.0;
            let (h, p) = self.fish_grid(x, y, w, "Cử đi", &|s, f| if f.stage() < 2 { "Cần cấp 10".into() } else if !f.ill.is_empty() { "Đang bệnh".into() } else if f.hg < 25.0 { "Đang đói".into() } else if s.fish.len() - s.xa_out() < 2 { "Phải giữ 1 con ở nhà".into() } else { String::new() });
            y += h;
            if let Some(fi) = p { let z = self.xa_k; if self.st.xa_send(fi, z) { self.say(format!("{} lên đường tới {}", self.st.fish[fi].n, XA[z].0)); self.st.save(); } }
        }
        y - y0
    }
    fn den(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        let cx = x + w / 2.0; let glow = 0.5 + 0.5 * (self.t * 2.0).sin();
        self.g.circ(cx, y + 70.0, 60.0, Color::new(1.0, 0.85, 0.4, 0.08 + 0.08 * glow));
        self.g.ell(cx, y + 92.0, 54.0, 18.0, 0.0, hex("#b8892f")); self.g.ell(cx, y + 84.0, 44.0, 22.0, 0.0, hex("#e0b14f"));
        self.g.tri(vec2(cx + 40.0, y + 80.0), vec2(cx + 78.0, y + 62.0), vec2(cx + 42.0, y + 90.0), hex("#e0b14f"));
        self.g.ell(cx, y + 62.0, 14.0, 8.0, 0.0, hex("#f5d27a")); self.g.circ(cx + 80.0, y + 58.0, 4.0 + 3.0 * glow, hex("#fff0b0"));
        y += 120.0;
        y += self.g.para(&format!("Xoa đèn để gọi một con cá ngẫu nhiên. Sau {} lượt nữa chắc chắn ra Thánh phẩm trở lên.", 10 - self.st.pity.min(9)), x, y, 13.0, w, INK) + 6.0;
        y += self.g.para(&LAMP.iter().enumerate().map(|(n, v)| format!("{} {}%", rk_name(n), v)).collect::<Vec<_>>().join(", "), x, y, 12.0, w, DIM) + 8.0;
        let ok = self.st.ngoc >= 10.0 && self.st.room() && self.st.fish_room();
        if button(&self.g, &self.inp, x, y, w, 48.0, if self.st.fish_room() { "Xoa đèn, 10 ngọc" } else { "Các hồ hết chỗ" }, ok, true) { if let Some(n) = self.st.lamp() { let i = self.st.eggs.len() - 1; self.hatch(i); self.burst(cx, y0 + 60.0, rk_color(n), 30 + n * 8, 240.0); self.st.save(); return y - y0; } }
        y + 56.0 - y0
    }
    fn ng_page(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; y += self.wallet(x, y, w);
        for (k, n, d) in RS {
            let l = self.st.rs(k) as usize;
            self.g.rrect(x, y, w, 58.0, 10.0, CARD);
            self.g.text(&format!("{}, bậc {}/5", n, l), x + 12.0, y + 22.0, 14.5, INK);
            for (j, s) in self.g.wrap(d, 11.5, w - 130.0).iter().enumerate() { self.g.text(s, x + 12.0, y + 40.0 + j as f32 * 13.0, 11.5, DIM); }
            if button(&self.g, &self.inp, x + w - 108.0, y + 11.0, 100.0, 36.0, &if l > 4 { "Tối đa".into() } else { fmt_num(RC5[l]) }, l < 5 && self.st.xu >= RC5[l.min(4)], false) { if self.st.research(k) { self.st.save(); } }
            y += 64.0;
        }
        y - y0
    }
    fn ban(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; y += self.wallet(x, y, w);
        y += self.g.para("Trợ thủ sống trong bể và làm việc ở mọi hồ.", x, y, 12.5, w, DIM) + 6.0;
        for (k, n, d, cx, cn) in PT {
            let has = self.st.pet(k);
            self.g.rrect(x, y, w, 62.0, 10.0, CARD);
            draw_pet(&self.g, k, x + 32.0, y + 34.0, 1.0, self.t);
            self.g.text(n, x + 64.0, y + 22.0, 14.5, INK);
            for (j, s) in self.g.wrap(d, 11.5, w - 190.0).iter().enumerate() { self.g.text(s, x + 64.0, y + 40.0 + j as f32 * 13.0, 11.5, DIM); }
            let lab = if has { "Đã có".to_string() } else if cx > 0.0 { fmt_num(cx) } else { format!("{} ngọc", cn) };
            if button(&self.g, &self.inp, x + w - 100.0, y + 13.0, 92.0, 36.0, &lab, !has && self.st.xu >= cx && self.st.ngoc >= cn, false) { if self.st.buy_pet(k) { self.say(format!("{} đã vào bể!", n)); self.st.save(); } }
            y += 68.0;
        }
        y - y0
    }
    fn nen(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0; y += self.wallet(x, y, w);
        for (k, n, c, p) in BG {
            let on = self.st.bg == k; let own = k.is_empty() || self.st.bgs.contains_key(k);
            self.g.rrect(x, y, w, 56.0, 10.0, CARD);
            for (j, col) in p.iter().enumerate() { self.g.rect(x + 10.0 + j as f32 * 14.0, y + 10.0, 14.0, 36.0, hex(col)); }
            self.g.text(n, x + 104.0, y + 33.0, 15.0, INK);
            if button(&self.g, &self.inp, x + w - 108.0, y + 10.0, 100.0, 36.0, &if on { "Đang dùng".into() } else if own { "Dùng".into() } else { format!("{} ngọc", c) }, !on && (own || self.st.ngoc >= c), false) { if self.st.set_bg(k) { self.st.save(); } }
            y += 62.0;
        }
        y - y0
    }

    fn start_ai(&mut self, c: u32, s: u32) {
        let team = self.st.team_a(); if team.is_empty() { return; }
        for &i in &team { let f = &mut self.st.fish[i]; f.hg = (f.hg - 4.0).max(10.0); }
        let fs: Vec<Fish> = team.iter().map(|&i| self.st.fish[i].clone()).collect();
        nhatky::tin(format!("Vào trận ải {} khu {}", c, s)); self.bt = Some(Battle::new_ai(c, s, fs));
        self.open(Panel::Fight);
    }
    fn trade(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.wallet(x, y, w);
        y += self.stage_note(x, y, w);
        let tt = self.stg; let g = GT[tt]; let lock = tt > self.st.max_tier();
        y += self.g.para(&format!("Thương lái bốn phương mua bán vật liệu. Giá đổi mỗi 30 phút: mua lúc rẻ, bán lúc đắt. Còn {} phút tới đợt giá mới.", ((1.8e6 - now_ms() % 1.8e6) / 60000.0).ceil()), x, y, 12.5, w, DIM) + 6.0;
        for (k, _) in GOODS {
            let p = (State::g_px(k, tt, 0) * 100.0).round(); let up = State::g_px(k, tt, 0) > State::g_px(k, tt, 1);
            let n = self.st.has(k, tt);
            self.g.rrect(x, y, w, 84.0, 10.0, CARD);
            self.g.text(&good_name(k, tt), x + 10.0, y + 20.0, 15.0, INK);
            self.g.text(&format!("Giá {}%, {}. Có {}.", p, if up { "đang tăng" } else { "đang giảm" }, n), x + 10.0, y + 40.0, 12.0, if p > 105.0 { GREEN } else if p < 90.0 { RED } else { DIM });
            self.g.text(&format!("Bán {} · Mua {} {}", fmt_num(State::sel_x(k, tt)), fmt_num(State::buy_x(k, tt)), CU[g]), x + 10.0, y + 60.0, 12.0, DIM);
            if button(&self.g, &self.inp, x + w - 100.0, y + 6.0, 92.0, 34.0, "Bán hết", n > 0, true) { let v = State::sel_x(k, tt) * n as f64; self.st.put(k, tt, -n); self.st.add_l(v, g); self.st.st_add("ban", n as f64); self.say(format!("Bán được {} {}", fmt_num(v), CU[g])); self.st.save(); }
            if button(&self.g, &self.inp, x + w - 100.0, y + 44.0, 92.0, 34.0, "Mua 5", !lock && self.st.bal(g) >= State::buy_x(k, tt) * 5.0, false) { self.st.pay_l(State::buy_x(k, tt) * 5.0, g); self.st.put(k, tt, 5); self.st.save(); }
            y += 92.0;
        }
        y - y0
    }
    fn bank(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        y += self.g.para("Mỗi giới dùng một loại linh thạch. Hàng của giới nào thì trả bằng tiền giới đó.", x, y, 12.5, w, DIM) + 6.0;
        let gi = t("GI");
        for g in 0..4 { y += self.g.para(&format!("{} {} · {}, dùng ở {} ({})", fmt_num(self.st.bal(g).floor()), CU[g], CUF[g], vs(&gi[g][0]), vs(&gi[g][1])), x, y, 13.5, w, INK) + 4.0; }
        y += 8.0;
        for g in 0..3 {
            self.g.text(&format!("Đổi {} ↔ {}", CU[g], CU[g + 1]), x, y + 15.0, 14.0, GOLD); y += 22.0;
            let bw = (w - 20.0) / 3.0;
            if button(&self.g, &self.inp, x, y, bw, 40.0, &format!("1.100 → 1"), self.st.bal(g) >= 1100.0, false) { self.st.pay_l(1100.0, g); self.st.add_l(1.0, g + 1); self.st.save(); }
            if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 40.0, "Đổi lên hết", self.st.bal(g) >= 1100.0, false) { let m = (self.st.bal(g) / 1100.0).floor(); self.st.pay_l(m * 1100.0, g); self.st.add_l(m, g + 1); self.st.save(); }
            if button(&self.g, &self.inp, x + 2.0 * (bw + 10.0), y, bw, 40.0, "1 → 950", self.st.bal(g + 1) >= 1.0, false) { self.st.pay_l(1.0, g + 1); self.st.add_l(950.0, g); self.st.save(); }
            y += 48.0;
        }
        y - y0
    }

    /// huyết mạch, dị biến, Hỗn Độn Trì; trả về y mới
    fn bloodline(&mut self, i: usize, x: f32, mut y: f32, w: f32) -> f32 {
        let f = self.st.fish[i].clone();
        // dị biến
        if let Some(u) = &f.mu { if let Some(m) = mu_def(&u.k) {
            let tt = vi(&m[1]) as usize;
            self.g.text(&format!("Dị biến {}: {}", vs(&t("MUT")[tt][0]).to_lowercase(), vs(&m[0])), x, y + 16.0, 15.0, hex(vs(&m[2]))); y += 22.0;
            y += self.g.para(&format!("{}.{}", mu_desc(&u.k), if f.mo.is_empty() { String::new() } else { format!(" Vốn nở từ linh noãn {}.", sp_name(&f.mo)) }), x, y, 13.0, w, INK) + 4.0;
            if let Some(b) = t("TPB")[&u.b].as_array() { y += self.g.para(&format!("{}: {}: {}.", vs(&t("BLS")[vi(&b[1]) as usize]), vs(&b[0]), eff_txt(&b[2].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), vf(v))).collect::<Vec<_>>()).unwrap_or_default())), x, y, 13.0, w, hex("#9fe0ff")) + 4.0; }
            if u.c == "seal" {
                let lv_need = 10 + 20 * (u.big_l - u.n);
                y += self.g.para(&format!("Nguyền rủa: {} {} tầng. Sức mạnh quá lớn, trời đất không dung nên bị phong ấn, còn {} tầng.", seal_n(tt), u.big_l, u.n), x, y, 13.0, w, RED) + 4.0;
                if u.n > 0 {
                    let c = seal_x(u, tt);
                    if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Giải tầng phong ấn (cần cấp {}), {} ngọc", lv_need, c), f.lv >= lv_need && self.st.ngoc >= c, false) {
                        self.st.ngoc -= c; let ff = &mut self.st.fish[i]; if let Some(u) = ff.mu.as_mut() { u.n -= 1; } self.say("Giải được một tầng phong ấn, sức mạnh dị biến tăng lên."); self.st.save();
                    }
                    y += 48.0;
                }
            } else if let Some(c) = t("NGR")[&u.c].as_array() {
                y += self.g.para(&format!("Nguyền rủa {}: {}, {}.", vs(&c[0]), vs(&c[2]), eff_txt(&c[3].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), vf(v))).collect::<Vec<_>>()).unwrap_or_default())), x, y, 13.0, w, RED) + 4.0;
                let cst = cu_x(tt);
                if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Giải nguyền, {} ngọc", cst), self.st.ngoc >= cst, false) {
                    self.st.ngoc -= cst; let ff = &mut self.st.fish[i]; if let Some(u) = ff.mu.as_mut() { u.c.clear(); u.g = 1; } self.say(format!("Đã giải {}.", vs(&c[0]))); self.st.save();
                }
                y += 48.0;
            } else if u.g > 0 { y += self.g.para("Đã giải nguyền.", x, y, 13.0, w, GREEN) + 4.0; }
            y += 6.0;
        } }
        // huyết mạch
        let hm = f.hm.as_ref().filter(|h| hx(&h.k).is_some());
        self.g.text(&match hm { Some(h) => format!("Huyết mạch: {} cấp {}", vs(&hx(&h.k).unwrap()[0]), h.l), None => "Huyết mạch thần thú".into() }, x, y + 16.0, 15.0, GOLD); y += 24.0;
        if let Some(h) = hm {
            let d = hx(&h.k).unwrap(); let tt = hx_tier(&h.k);
            let mut cx = x;
            cx += chip(&self.g, cx, y, vs(&t("HXT")[tt][0]), hex(vs(&t("HXT")[tt][1])), Color::new(0.1, 0.06, 0.12, 1.0)) + 6.0;
            chip(&self.g, cx, y, vs(&t("HXL")[vi(&d[2]) as usize]), hex("#d8c8a0"), Color::new(0.1, 0.06, 0.12, 1.0));
            y += 26.0;
            y += self.g.para(&format!("{}.", hx_desc(&h.k, h.l)), x, y, 13.0, w, INK) + 6.0;
            if h.l < 20 {
                let c = hm_cost(h.l);
                if button(&self.g, &self.inp, x, y, w, 40.0, &format!("Nâng huyết mạch, {} ngọc", c), self.st.ngoc >= c, false) { self.st.ngoc -= c; if let Some(h) = self.st.fish[i].hm.as_mut() { h.l += 1; } self.st.save(); }
                y += 48.0;
            }
        } else {
            y += self.g.para("Chưa có huyết mạch. Rút từ Hỗn Độn Trì bên dưới, gặp dị biến khi nở, hoặc thừa hưởng từ cá cha mẹ.", x, y, 13.0, w, DIM) + 6.0;
        }
        self.g.text("Hỗn Độn Trì", x, y + 16.0, 15.0, GOLD); y += 24.0;
        y += self.g.para(&format!("Rút một sợi huyết mạch từ Hỗn Độn, đổi sang huyết mạch mới vẫn giữ nguyên cấp. Rút thêm {} lần chắc chắn ra Thánh huyết trở lên (thượng phẩm: Thần huyết trở lên).", 10 - self.st.hdp as i32), x, y, 12.5, w, DIM) + 6.0;
        let pending = self.hd_r.clone().filter(|(id, _)| *id == f.id);
        if let Some((_, k)) = pending {
            let tt = hx_tier(&k);
            y += self.g.para(&format!("Hỗn Độn cuộn trào, ngưng tụ thành {} {}: {}.", vs(&t("HXT")[tt][0]), vs(&hx(&k).unwrap()[0]), hx_desc(&k, hm.map_or(1, |h| h.l))), x, y, 13.0, w, hex(vs(&t("HXT")[tt][1]))) + 6.0;
            let bw = (w - 10.0) / 2.0;
            if button(&self.g, &self.inp, x, y, bw, 40.0, "Nhận huyết mạch mới", true, true) { let l = hm.map_or(1, |h| h.l); self.st.fish[i].hm = Some(Hm { k: k.clone(), l }); self.hd_r = None; self.say(format!("{} đổi sang huyết mạch {}.", f.n, vs(&hx(&k).unwrap()[0]))); self.st.save(); }
            if button(&self.g, &self.inp, x + bw + 10.0, y, bw, 40.0, "Giữ huyết mạch cũ", true, false) { self.hd_r = None; }
            y += 48.0;
        } else {
            let bw = (w - 10.0) / 2.0;
            for q in 0..2usize {
                let c = vf(&t("HDC")[q]);
                if button(&self.g, &self.inp, x + q as f32 * (bw + 10.0), y, bw, 40.0, &format!("{}, {} ngọc", if q == 0 { "Rút thường" } else { "Rút thượng phẩm" }, c), self.st.ngoc >= c, q == 1) {
                    self.st.ngoc -= c; let mut hdp = self.st.hdp; let k = hd_roll(q, &mut hdp); self.st.hdp = hdp; self.hd_r = Some((f.id.clone(), k)); self.st.save();
                }
            }
            y += 48.0;
        }
        y + 6.0
    }

    fn ask_open(&mut self, k: AskK, title: String, text: String) { self.ask = Some(Ask { k, title, text, opened: false }); }
    fn burst(&mut self, x: f32, y: f32, c: Color, n: usize, sp: f32) { for _ in 0..n { let a = r() as f32 * 6.283; let v = sp * (0.3 + r() as f32 * 0.7); self.parts.push(Part { x, y, vx: a.cos() * v, vy: a.sin() * v, t: 0.5 + r() as f32 * 0.6, r: 1.4 + r() as f32 * 2.4, c }); } }
    fn orb_hit(&mut self, oi: usize) {
        let o = self.orbs.remove(oi); sfx(if o.2 { "rare" } else { "magic" });
        if !o.2 {
            for f in self.st.fish.iter_mut() { if !away(f) && State::home(f) == self.cur && !f.full9() { let v = need_x(f.lv) * (0.015 + r() * 0.015); State::add_exp(f, v); } }
            let (v, gg) = self.st.st_pay2(15.0); self.st.add_l(v, gg); self.st.st_add("orb", 1.0);
            self.burst(o.0, o.1, hex("#bfe4ff"), 28, 230.0);
            self.pops.push(Pop { x: o.0, y: o.1 - 26.0, s: format!("Linh khí! +{} {}", fmt_num(v), CU[gg]), c: hex("#cfeaff"), t: 1.4 });
        } else {
            let m = self.st.chest(self.st.max_tier(), false); let n = 1.0 + gen_range(0, 3) as f64; self.st.ngoc += n;
            self.burst(o.0, o.1, hex("#ffd98a"), 44, 270.0);
            self.say(format!("Kỳ ngộ! Nhặt được {} và {} ngọc", m, n));
        }
        self.st.save();
    }
    fn hurt(&mut self, n: f32) {
        let Some(m) = self.mon.as_mut() else { return };
        m.hp -= n; m.hit = 0.25; sfx("hit"); let (x, y, tk) = (m.x, m.y, m.tk.clone());
        if tk == self.cur { self.pops.push(Pop { x: x + (r() as f32 - 0.5) * 30.0, y: y - 26.0, s: format!("-{}", n), c: WHITE, t: 0.6 }); }
        if self.mon.as_ref().unwrap().hp <= 0.0 { self.mon = None; let s = self.st.mon_kill(&tk); self.burst(x, y, hex("#ff9a6a"), 36, 260.0); self.say(s); self.st.save(); }
    }
    /// trợ thủ và thủy quái
    fn pet_mon_tick(&mut self, dt: f32) {
        let tank = self.tank();
        // máy cho ăn
        self.feed_t -= dt;
        if self.st.feeder > 0 && self.feed_t < 0.0 {
            self.feed_t = 6.0;
            for t in ["chinh", "lon", "con"] {
                if !self.st.own(t) { continue; }
                let h = (0..self.st.fish.len()).filter(|&i| { let f = &self.st.fish[i]; !away(f) && State::home(f) == t && f.hg < 45.0 }).min_by(|a, b| self.st.fish[*a].hg.partial_cmp(&self.st.fish[*b].hg).unwrap());
                let Some(fi) = h else { continue };
                let k = ["cam", "coc", "lthao", "ntuy", "tlo", "dtin", "hdon"][self.st.fish[fi].tier().min(6)];
                if t == self.cur { if self.food.len() < 3 { self.food.push(Pellet { x: tank.w * (0.2 + r() as f32 * 0.6), y: tank.y + 8.0, k: k.into(), t: 0.0, floor: false }); } }
                else { let f = &mut self.st.fish[fi]; f.hg = (f.hg + 25.0).min(100.0); self.st.st_add("fed", 1.0); }
            }
        }
        for (j, p) in PT.iter().enumerate() {
            if !self.st.pet(p.0) { continue; }
            let tx = if p.0 == "muc" { self.mon.as_ref().filter(|m| m.tk == self.cur).map(|m| m.x) } else { None }.unwrap_or(tank.w * (0.5 + 0.42 * (self.t * 0.05 + j as f32 * 1.7).sin()));
            let v = if p.0 == "muc" && self.mon.is_some() { 90.0 } else { 18.0 };
            if (tx - self.pet_x[j]).abs() > 3.0 { self.pet_x[j] += (tx - self.pet_x[j]).signum() * v * dt; }
            self.pet_t[j] += dt;
            match p.0 {
                "rua" if self.pet_t[j] > 40.0 => { self.pet_t[j] = 0.0;
                    if let Some(f) = self.st.fish.iter_mut().find(|f| !f.ill.is_empty()) { f.ill.clear(); self.st.st_add("cure", 1.0); }
                    else if let Some(f) = self.st.fish.iter_mut().filter(|f| !away(f)).min_by(|a, b| a.hg.partial_cmp(&b.hg).unwrap()) { if f.hg < 70.0 { f.hg += 30.0; } } }
                "cua" if self.pet_t[j] > 600.0 => { self.pet_t[j] = 0.0; self.st.ngoc += 1.0; self.say("Cua Thợ Ngọc đào được 1 ngọc"); }
                "muc" if self.mon.is_some() && self.pet_t[j] > 1.0 => { self.pet_t[j] = 0.0; self.hurt(1.0); }
                _ => {}
            }
        }
        if self.mon.is_none() {
            self.mon_t -= dt;
            if self.mon_t < 0.0 { self.mon_t = 240.0 + r() as f32 * 150.0;
                let t = if self.cur == "lon" { "lon" } else { "chinh" };
                if self.st.fish.iter().filter(|f| !away(f) && State::home(f) == t).count() > 1 && self.play.is_none() {
                    let h = 8.0 + (self.st.lv as f32).min(22.0);
                    self.mon = Some(Mon { tk: t.into(), x: tank.x - 40.0, y: tank.y + tank.h * 0.3, hp: h, max: h, t: 28.0, c: 2.0, hit: 0.0, d: 1.0 });
                    self.say(format!("Thủy quái vào {}! Chạm liên tục vào nó", tk_name(t).to_lowercase()));
                } }
            return;
        }
        if self.kp.is_some() || self.no.is_some() { return; } // đang diễn cảnh lớn thì thuỷ quái đứng yên, không cướp linh thạch
        let m = self.mon.as_mut().unwrap(); m.t -= dt; m.c -= dt; m.hit = (m.hit - dt).max(0.0);
        let tk = m.tk.clone();
        let tgt = self.st.fish.iter().enumerate().filter(|(_, f)| !away(f) && State::home(f) == tk).map(|(i, f)| (i, vec2(tank.x + f.x * tank.w, tank.y + f.y * tank.h))).min_by(|a, b| a.1.distance(vec2(m.x, m.y)).partial_cmp(&b.1.distance(vec2(m.x, m.y))).unwrap());
        if let Some((fi, p)) = tgt {
            let d = p.distance(vec2(m.x, m.y)).max(1.0); let s = if m.hit > 0.0 { 15.0 } else { 46.0 };
            m.d = if p.x > m.x { 1.0 } else { -1.0 }; m.x += (p.x - m.x) / d * s * dt; m.y += (p.y - m.y) / d * s * dt;
            if d < 44.0 && m.c < 0.0 { m.c = 2.5; let f = &mut self.st.fish[fi]; f.joy = (f.joy - 12.0).max(0.0); let l = self.st.xu.min(5.0 + self.st.lv as f64); self.st.xu -= l;
                if tk == self.cur { let (mx, my) = (m.x, m.y); self.pops.push(Pop { x: mx, y: my - 30.0, s: format!("Mất {} hạ thạch", fmt_num(l)), c: hex("#ff9f9f"), t: 1.2 }); } }
        }
        if self.mon.as_ref().unwrap().t < 0.0 { self.mon = None; self.say("Thủy quái đã bỏ đi"); }
    }
    /// cầu linh khí, hạt sáng, trò chơi với cá
    fn fx_tick(&mut self, dt: f32) {
        self.pet_mon_tick(dt);
        for r_ in self.rings.iter_mut() { r_.2 -= dt; } self.rings.retain(|r_| r_.2 > 0.0);
        for p in self.pillars.iter_mut() { p.1 -= dt; } self.pillars.retain(|p| p.1 > 0.0);
        let tank = self.tank();
        for p in self.parts.iter_mut() { p.t -= dt; p.x += p.vx * dt; p.y += p.vy * dt; p.vx *= 1.0 - dt * 2.5; p.vy = p.vy * (1.0 - dt * 2.5) - 10.0 * dt; }
        self.parts.retain(|p| p.t > 0.0); if self.parts.len() > 300 { let n = self.parts.len() - 300; self.parts.drain(0..n); }
        self.orb_t -= dt;
        if self.orb_t < 0.0 { self.orb_t = 14.0 + r() as f32 * 16.0; if self.cur != "ap" && self.orbs.len() < 2 && self.st.fish.iter().any(|f| self.here(f)) { self.orbs.push((tank.x + tank.w * (0.15 + r() as f32 * 0.7), tank.y + tank.h + 10.0, r() < 0.1, r() as f32 * 6.0)); } }
        let tm = self.t;
        for o in self.orbs.iter_mut() { o.1 -= if o.2 { 15.0 } else { 21.0 } * dt; o.0 += (tm * 1.3 + o.3).sin() * 12.0 * dt; }
        self.orbs.retain(|o| o.1 > tank.y + 10.0);
        // trò chơi
        let Some(mut pl) = self.play.take() else { return };
        let Some(fi) = self.st.find(&pl.0) else { return };
        pl.2 -= dt; pl.6 -= dt;
        if pl.1 == 0 {
            pl.4.y += 70.0 * dt; pl.4 *= 1.0 - 0.35 * dt; pl.3 += pl.4 * dt;
            if pl.3.x < tank.x + 20.0 || pl.3.x > tank.x + tank.w - 20.0 { pl.3.x = pl.3.x.clamp(tank.x + 20.0, tank.x + tank.w - 20.0); pl.4.x *= -0.9; }
            if pl.3.y < tank.y + 40.0 { pl.3.y = tank.y + 40.0; pl.4.y = pl.4.y.abs(); }
            if pl.3.y > tank.y + tank.h * 0.86 { pl.3.y = tank.y + tank.h * 0.86; pl.4.y = -pl.4.y.abs() * 0.75; }
            if let Some(c) = self.inp.click { if c.distance(pl.3) < 60.0 { pl.4 = vec2((pl.3.x - c.x) * 6.0, -220.0); self.inp.click = None; } }
        } else if self.inp.down && self.panel == Panel::None && tank.contains(self.inp.pos) { pl.3 += (self.inp.pos - pl.3) * (dt * 6.0).min(1.0); }
        let f = &self.st.fish[fi]; let fp = self.fish_pos(f); let s = self.fsize(f);
        if fp.distance(pl.3) < s * 0.9 + 18.0 && pl.6 <= 0.0 {
            pl.6 = if pl.1 == 0 { 0.9 } else { 1.4 }; pl.5 = (pl.5 + 1).min(12);
            self.pops.push(Pop { x: fp.x, y: fp.y - s, s: "Thân +1".into(), c: hex("#ffb3c8"), t: 1.0 });
            if pl.1 == 0 { pl.4 = vec2((r() as f32 - 0.5) * 320.0, -160.0 - r() as f32 * 120.0); }
        }
        if pl.2 <= 0.0 || !f.ill.is_empty() {
            let f = &mut self.st.fish[fi]; let b0 = f.bl(); f.joy = (f.joy + pl.5 as f32 * 2.0).min(100.0); f.ex = 5.0; f.tm += pl.5 as f32;
            let up = if f.bl() > b0 { format!(" {} và bạn giờ đã {}!", f.n, vs(&t("BN")[f.bl()]).to_lowercase()) } else { String::new() };
            let m = if pl.5 > 0 { format!("{} chơi rất vui, thân mật +{}.{}", f.n, pl.5, up) } else { format!("{} chưa chạm được lần nào.", f.n) };
            self.say(m); self.st.save(); return;
        }
        self.play = Some(pl);
    }
    fn act(&mut self, i: usize, k: &str, cd: f64) -> String {
        if k == "ball" || k == "light" {
            let f = &self.st.fish[i];
            if !f.ill.is_empty() || f.hg < 10.0 { return format!("{}{}", f.n, if f.ill.is_empty() { " đói quá, cho ăn trước đã." } else { " đang bệnh, để cá nghỉ đã." }); }
            let fid = f.id.clone(); let n = f.n.clone(); self.cur = State::home(f).to_string();
            let f = &mut self.st.fish[i]; f.cdn.insert(k.into(), now_ms() + cd * 1000.0); f.zz = 0.0; self.st.st_add("play", 1.0);
            let tank = self.tank();
            self.play = Some((fid, if k == "ball" { 0 } else { 1 }, if k == "ball" { 20.0 } else { 15.0 }, vec2(tank.x + tank.w / 2.0, tank.y + tank.h * 0.35), vec2(60.0, 0.0), 0, 0.0));
            self.panel = Panel::None;
            return if k == "ball" { format!("Chạm gần quả bóng để hất cho {}", n) } else { format!("Giữ và kéo ngón tay để {} đuổi theo ánh sáng", n) };
        }
        let f = &mut self.st.fish[i];
        if k == "show" && (f.bl() < 2 || !f.ill.is_empty()) { return if f.ill.is_empty() { format!("{} chưa đủ thân để biểu diễn (cần Thân thiết).", f.n) } else { format!("{} đang bệnh, chưa biểu diễn được.", f.n) }; }
        if k == "hand" {
            if self.st.xu < 3.0 { return "Bạn không đủ 3 hạ thạch.".into(); }
            if f.hg > 90.0 || f.ill == "bung" { return format!("{} no rồi, quay mặt đi.", f.n); }
            self.st.xu -= 3.0; f.hg += 18.0; *self.st.st.entry("fed".into()).or_insert(0.0) += 1.0;
        }
        f.cdn.insert(k.into(), now_ms() + cd * 1000.0);
        *self.st.st.entry("play".into()).or_insert(0.0) += 1.0;
        let f = &mut self.st.fish[i];
        f.zz = 0.0; f.ex = 4.0;
        let bond = |f: &mut Fish, j: f32, b: f32| -> String {
            let b0 = f.bl(); f.joy = (f.joy + j).min(100.0); f.tm += b;
            if f.bl() > b0 { format!(" {} và bạn giờ đã {}!", f.n, vs(&t("BN")[f.bl()]).to_lowercase()) } else { String::new() }
        };
        match k {
            "pet" => { let u = bond(f, 15.0, 3.0); format!("{} dụi vào tay bạn.{}", f.n, u) }
            "talk" => {
                let key = if !f.ill.is_empty() { "ill" } else if f.hg < 25.0 { "doi" } else if f.joy < 25.0 { "buon" } else if f.hg > 100.0 { "no" } else if f.bl() > 2 { "best" } else { "ok" };
                let arr = t("SAY")[key].as_array().cloned().unwrap_or_default();
                let line = if arr.is_empty() { "Blub blub!".to_string() } else { vs(&arr[gen_range(0, arr.len())]).to_string() };
                let u = bond(f, 8.0, 2.0); format!("“{}”{}", line, u)
            }
            "hand" => { let u = bond(f, 12.0, 5.0); format!("{} rỉa mồi ngay trên đầu ngón tay bạn.{}", f.n, u) }
            _ => {
                let v = f.need() * 0.01 * f.bl() as f64;
                if !f.full9() { State::add_exp(f, v); }
                let u = bond(f, 10.0, 4.0); format!("{} biểu diễn nhào lộn, ngộ ra đôi điều.{}", f.n, u)
            }
        }
    }

    fn breed(&mut self, x: f32, y0: f32, w: f32) -> f32 {
        let mut y = y0;
        if !self.bmsg.is_empty() { y += self.g.para(&self.bmsg.clone(), x, y, 14.0, w, GOLD) + 8.0; }
        // linh noãn
        let mut hatch_i = None;
        for (i, e) in self.st.eggs.iter().enumerate() {
            self.g.rrect(x, y, w, 50.0, 10.0, CARD);
            self.g.text(&format!("Linh noãn của {}", e.p), x + 12.0, y + 30.0, 14.0, INK);
            let left = ((e.t - now_ms()) / 1000.0).ceil();
            if button(&self.g, &self.inp, x + w - 96.0, y + 8.0, 88.0, 34.0, &if left > 0.0 { format!("{} giây", left) } else { "Nở".into() }, left <= 0.0, left <= 0.0) { hatch_i = Some(i); }
            y += 58.0;
        }
        if let Some(i) = hatch_i { self.hatch(i); return y - y0; }
        y += self.g.para("Chọn 2 con cá từ cấp 10. Cha mẹ càng hiếm, con càng dễ hiếm, nhưng càng khó thành. Khác loài thì khó thành hơn nhưng dễ ra dị tướng. Hai linh căn tương sinh thì con mang hành được sinh ra; tương khắc có thể ra song linh căn. Con nở ra mang sẵn khoảng 35 đến 42% cấp của cha mẹ.", x, y, 12.5, w, DIM) + 10.0;
        // danh sách chọn
        let cw = (w - 10.0) / 2.0;
        let mut toggle = None;
        for (i, f) in self.st.fish.iter().enumerate() {
            let bx = x + (i % 2) as f32 * (cw + 10.0); let by = y + (i / 2) as f32 * 76.0;
            let why = f.why();
            let on = self.pick.contains(&f.id);
            self.g.rrect(bx, by, cw, 68.0, 10.0, if on { Color::new(0.55, 0.42, 0.18, 0.6) } else { CARD });
            self.g.fish(&f.k, &look(f), bx + 30.0, by + 34.0, (vf(&sp(&f.k)["s"]) as f32 * 0.4).min(18.0), 1.0, self.t, 0.0, if why.is_empty() { 1.0 } else { 0.45 });
            self.g.text(&f.n, bx + 60.0, by + 24.0, 14.0, if why.is_empty() { INK } else { DIM });
            if why.is_empty() { rank_chip(&self.g, bx + 60.0, by + 34.0, f.rk()); } else { self.g.text(&why, bx + 60.0, by + 48.0, 12.0, DIM); }
            if why.is_empty() && clicked(&self.inp, bx, by, cw, 68.0) { toggle = Some(f.id.clone()); }
        }
        y += ((self.st.fish.len() + 1) / 2) as f32 * 76.0 + 6.0;
        if let Some(id) = toggle { if let Some(p) = self.pick.iter().position(|x| *x == id) { self.pick.remove(p); } else { self.pick.push(id); if self.pick.len() > 2 { self.pick.remove(0); } } }
        // tỉ lệ
        let pair: Vec<usize> = self.pick.iter().filter_map(|id| self.st.find(id)).collect();
        let two = pair.len() == 2;
        if two {
            let (a, b) = (&self.st.fish[pair[0]], &self.st.fish[pair[1]]);
            let rel = le_rel(a, b);
            let mut line = format!("Thành công {}% · Dị tướng {}% · Con khoảng cấp {} đến {}", succ(a, b), format!("{}", mut_p(a, b)).replace('.', ","), ((a.lv.min(b.lv) as f64) * 0.34).floor().max(1.0), ((a.lv.min(b.lv) as f64) * 0.42).floor());
            if rel == "sinh" { line += " · Ngũ hành tương sinh"; } else if rel == "khac" { line += " · Tương khắc: có thể ra song linh căn"; }
            if kin(a, b) { line += " · Huyết duyên quá gần: khó thành, dễ ra dị tướng xấu"; }
            y += self.g.para(&line, x, y, 13.0, w, INK) + 6.0;
            let od = odds(a, b);
            let colw = w / 7.0;
            for n in 0..7 {
                let v = od[n];
                let bx = x + n as f32 * colw;
                self.g.rrect(bx + 2.0, y, colw - 4.0, 44.0, 6.0, alpha(rk_color(n), 0.25));
                let nm = rk_name(n).replace(" phẩm", "");
                self.g.text_c(&nm, bx + colw / 2.0, y + 17.0, 11.0, INK);
                self.g.text_c(&if v < 1.0 { format!("{:.2}%", v).replace('.', ",") } else { format!("{}%", v.round()) }, bx + colw / 2.0, y + 35.0, 11.0, GOLD);
            }
            y += 52.0;
        }
        let c = if two { price(&self.st.fish[pair[0]], &self.st.fish[pair[1]]) } else { 0.0 };
        let room = self.st.room();
        let lab = if !two { "Chọn 2 con cá".to_string() } else if !room { "Bể hết chỗ cho linh noãn, hãy nới bể".to_string() } else if self.st.xu < c { format!("Cần {} hạ thạch", fmt_num(c)) } else { format!("Kết đạo lữ, {} hạ thạch", fmt_num(c)) };
        if button(&self.g, &self.inp, x, y, w, 46.0, &lab, two && room && self.st.xu >= c, two) { self.do_breed(pair[0], pair[1], c); }
        y += 56.0;
        self.g.text(&format!("Đồ giám: {}/{} giống", self.st.alb.len(), sp_keys().len() * 7), x, y + 14.0, 13.0, DIM);
        y += 24.0;
        y - y0
    }

    fn hatched(&mut self, id: &str, x: f32, y0: f32, w: f32) -> f32 {
        let Some(i) = self.st.find(id) else { self.panel = Panel::None; return 0.0 };
        let f = self.st.fish[i].clone();
        let mut y = y0;
        let cx = x + w / 2.0;
        let n = f.rk();
        self.g.circ(cx, y + 70.0, 66.0, alpha(rk_color(n), 0.18 + 0.03 * (self.t * 3.0).sin()));
        self.g.fish(&f.k, &look(&f), cx, y + 70.0, (vf(&sp(&f.k)["s"]) as f32 * 1.5).min(46.0) * 0.85, 1.0, self.t * 0.8, 0.0, 1.0);
        y += 150.0;
        let wch = self.g.tw(rk_name(n), 12.5) + 14.0;
        rank_chip(&self.g, cx - wch / 2.0, y, n); y += 28.0;
        if let Some(b) = f.bd_v() {
            let l = format!("Dị tướng: {}", vs(&b["n"]));
            let wb = self.g.tw(&l, 12.5) + 14.0;
            chip(&self.g, cx - wb / 2.0, y, &l, if f.bd_bad() { hex("#7a3a34") } else { hex("#3a6a8a") }, INK); y += 26.0;
            y += self.g.para(&format!("{}.", vs(&b["d"])), x, y, 13.0, w, INK) + 6.0;
        }
        if let Some(u) = &f.mu { if let Some(m) = mu_def(&u.k) {
            let l = format!("Dị biến {}: {}", vs(&t("MUT")[vi(&m[1]) as usize][0]).to_lowercase(), vs(&m[0]));
            let wb = self.g.tw(&l, 12.5) + 14.0;
            chip(&self.g, cx - wb / 2.0, y, &l, hex(vs(&m[2])), Color::new(0.1, 0.06, 0.12, 1.0)); y += 26.0;
            y += self.g.para(&format!("{}.{}", mu_desc(&u.k), if f.mo.is_empty() { String::new() } else { format!(" Linh noãn {} đã hóa thành {}!", sp_name(&f.mo), sp_name(&f.k)) }), x, y, 13.0, w, INK) + 6.0;
        } }
        if let Some(h) = &f.hm { if let Some(d) = hx(&h.k) { y += self.g.para(&format!("Mang huyết mạch {} cấp {}.", vs(&d[0]), h.l), x, y, 13.0, w, hex(vs(&t("HXT")[hx_tier(&h.k)][1]))) + 6.0; } }
        let pn = vs(&t("PN")[&f.pn][0]).to_lowercase();
        let mut txt = format!("Cỡ {}%, {}, linh căn {}. Giá bán gấp {} lần.", (f.g.as_ref().map_or(1.0, |g| g.z) * 100.0).round(), pn, vs(&t("LE")[&f.le][0]), wm(n));
        if !f.le2.is_empty() { txt += &format!(" Song linh căn {} và {}.", vs(&t("LE")[&f.le][0]), vs(&t("LE")[&f.le2][0])); }
        if f.lv >= 10 { txt += &format!(" Truyền thừa tu vi: nở ra đã cấp {}, {}.", f.lv, cg_name(f.cg)); }
        y += self.g.para(&txt, x, y, 13.5, w, INK) + 6.0;
        if !self.bmsg.is_empty() { y += self.g.para(&self.bmsg.clone(), x, y, 13.5, w, GOLD) + 6.0; }
        let bw = (w - 10.0) / 2.0;
        if button(&self.g, &self.inp, x, y + 6.0, bw, 44.0, "Kết đạo lữ tiếp", true, false) { self.bmsg.clear(); self.open(Panel::Breed); }
        if button(&self.g, &self.inp, x + bw + 10.0, y + 6.0, bw, 44.0, "Thả vào bể", true, true) { self.bmsg.clear(); self.panel = Panel::None; }
        y += 60.0;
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
            if has { self.open(Panel::Update); } else { self.start_check(true); }
        }
        y += 42.0;
        let items = [
            ("Cho ăn", "Chọn mồi ở ô Mồi phía dưới, rồi chạm vào bể để thả. Mồi chia theo giai đoạn Phàm, Linh, Thánh, Hoàng: cá chỉ ăn mồi đúng giai đoạn của mình. Cá dưới cấp 10 ăn quá no dễ bị đầy bụng, cho ăn rau để chữa."),
            ("Đệ tử", "Mỗi con cá là một đệ tử: có phẩm (Phàm đến Tiên), tính cách, linh căn ngũ hành và 6 chỉ số. Chạm vào cá để chăm sóc, xem chỉ số và tu luyện. Chơi cùng cá để tăng thân mật."),
            ("Kết đạo lữ", "Ghép 2 con cá từ cấp 10 để ra linh noãn. Linh noãn nở sau 60 giây, có thể ra phẩm cao hơn cha mẹ, dị tướng hoặc đột biến ngoại hình. Giống mới trong đồ giám được thưởng."),
            ("Tu luyện", "Cá tự tăng kinh nghiệm mỗi giây; ăn mồi đúng giai đoạn cho thêm kinh nghiệm. Cấp 10 bước vào Khấu Cung; sau đó cứ 10 cấp phải đột phá, tốn hạ thạch và có thể thất bại."),
            ("Linh thạch", "Tạm thời cá no và khỏe sẽ nhả hạ thạch; chạm để nhặt. Đào khoáng, vượt ải và thương hội sẽ thay thế ở bản cập nhật tới."),
            ("Khi vắng mặt", "Tắt game đi, cá vẫn tu luyện nửa tốc độ, tối đa 8 tiếng. Nhưng cá sẽ đói và buồn dần, nhớ quay lại chăm."),
            ("Bản này", "Đang chuyển dần toàn bộ bản web sang. Huyết mạch, tuyệt kỹ, độ kiếp, dược viên, đan phòng, vượt ải, đệ bá, lịch luyện, túi đồ và các giới trên sẽ đến qua các bản cập nhật."),
        ];
        for (tt, d) in items {
            self.g.text(tt, x, y + 18.0, 16.0, GOLD);
            y += 24.0;
            y += self.g.para(d, x, y, 13.0, w, INK) + 12.0;
        }
        y - y0
    }
}

fn mmss(ms: f64) -> String { let s = (ms / 1000.0).ceil().max(0.0) as u64; if s >= 60 { format!("{}:{:02}", s / 60, s % 60) } else { format!("{} giây", s) } }

fn conf() -> Conf {
    Conf { window_title: "Đệ Nhất Ngư Tông".into(), window_width: std::env::var("NGU_W").ok().and_then(|v| v.parse().ok()).unwrap_or(420), window_height: std::env::var("NGU_H").ok().and_then(|v| v.parse().ok()).unwrap_or(860), high_dpi: true, sample_count: if cfg!(target_os = "android") { 1 } else { 4 }, ..Default::default() }
}

struct Bot { seed: u64, wait: u32, acts: u32, bugs: Vec<String>, seen: std::collections::BTreeMap<String, u32>, last: String }
impl Bot {
    fn new(seed: u64) -> Bot { macroquad::rand::srand(seed); Bot { seed, wait: 0, acts: 0, bugs: vec![], seen: Default::default(), last: String::new() } }
    fn bug(&mut self, m: String) { let k = format!("{} | sau khi bấm: {}", m, self.last); if !self.bugs.contains(&k) { println!("BUG: {}", k); self.bugs.push(k); } }
    fn act(&mut self, app: &mut App, btns: &[(Rect, String)], _frame: u32) {
        if self.wait > 0 { self.wait -= 1; return; }
        if let Some(a) = app.ask.as_mut() { if r() < 0.5 { a.text = format!("Bot{}", gen_range(0, 99)); if let AskK::Fish(id) = a.k.clone() { if let Some(i) = app.st.find(&id) { app.st.fish[i].n = a.text.clone(); } } } app.ask = None; self.last = "đóng hộp nhập tên".into(); return; }
        self.wait = 5 + gen_range(0, 6);
        let lh = app.g.lh; let lw = app.g.lw;
        let vis: Vec<&(Rect, String)> = btns.iter().filter(|(r, _)| r.y + r.h / 2.0 > 56.0 && r.y + r.h / 2.0 < lh && r.x + r.w / 2.0 < lw).collect();
        let q = r();
        if q < 0.08 && app.panel != Panel::None {
            if std::env::var("NGU_BOT_X").is_ok() {
                let s = app.g.s; let (x0, y0) = ((lw / 2.0 * s) as i32, (lh * 0.6 * s) as i32); let dy = if r() < 0.5 { -250 } else { 250 };
                let _ = std::process::Command::new("sh").args(["-c", &format!("xdotool mousemove {x0} {y0} mousedown 1 mousemove {x0} {} mousemove {x0} {} mouseup 1", y0 + dy / 2, y0 + dy)]).spawn();
            } else { app.inp.down = true; app.inp.start = vec2(lw / 2.0, lh / 2.0); app.inp.moved = 40.0; app.inp.drag_dy = if r() < 0.5 { -300.0 } else { 200.0 }; }
            self.last = format!("cuộn ({:?})", app.panel); return;
        }
        let (p, lab) = if !vis.is_empty() && q < 0.8 {
            // ưu tiên nút ít được bấm
            let mut best = vis[gen_range(0, vis.len())];
            for _ in 0..3 { let c = vis[gen_range(0, vis.len())]; if self.seen.get(&c.1).copied().unwrap_or(0) < self.seen.get(&best.1).copied().unwrap_or(0) { best = c; } }
            (vec2(best.0.x + best.0.w * (0.2 + r() as f32 * 0.6), best.0.y + best.0.h * (0.2 + r() as f32 * 0.6)), best.1.clone())
        } else { (vec2(r() as f32 * lw, 60.0 + r() as f32 * (lh - 60.0)), "chạm ngẫu nhiên".to_string()) };
        *self.seen.entry(lab.clone()).or_insert(0) += 1;
        if std::env::var("NGU_BOT_X").is_ok() {
            // bấm thật qua X11 để cả egui cũng nhận
            let s = app.g.s; let (px, py) = ((p.x * s) as i32, (p.y * s) as i32);
            let _ = std::process::Command::new("xdotool").args(["mousemove", &px.to_string(), &py.to_string(), "click", "1"]).spawn();
        } else { app.inp.click = Some(p); app.inp.pos = p; app.inp.down = false; app.inp.moved = 0.0; }
        self.acts += 1;
        self.last = format!("“{}” tại ({:.0},{:.0}) trên {:?}", lab, p.x, p.y, app.panel);
    }
    fn report(&self, app: &App) {
        println!("== Bot seed {}: {} lần bấm, {} nút khác nhau, {} lỗi. Cá {}, linh noãn {}, xu {:.0}, ngọc {:.0}", self.seed, self.acts, self.seen.len(), self.bugs.len(), app.st.fish.len(), app.st.eggs.len(), app.st.xu, app.st.ngoc);
    }
}
/// kiểm tra số liệu luôn đúng
fn check_state(s: &State) -> Vec<String> {
    let mut b = vec![];
    for (n, v) in [("hạ thạch", s.xu), ("ngọc", s.ngoc), ("bản nguyên", s.bn), ("điểm sự kiện", s.evp)] { if !v.is_finite() || v < -0.5 { b.push(format!("{} sai: {}", n, v)); } }
    for (i, v) in s.lt.iter().enumerate() { if !v.is_finite() || *v < -0.5 { b.push(format!("linh thạch giới {} sai: {}", i, v)); } }
    for (k, v) in &s.kho { for (t, n) in v.iter().enumerate() { if *n < 0 { b.push(format!("kho {} bậc {} âm: {}", k, t, n)); } } }
    for f in &s.fish {
        if !(f.hg.is_finite() && f.joy.is_finite() && f.xp.is_finite() && f.x.is_finite() && f.y.is_finite()) { b.push(format!("cá {} có số NaN", f.n)); }
        if f.xp < -0.5 { b.push(format!("cá {} kinh nghiệm âm", f.n)); }
        if !["chinh", "lon", "con", "map", "xa", ""].contains(&f.tk.as_str()) { b.push(format!("cá {} ở hồ lạ {}", f.n, f.tk)); }
        if !away(f) && !s.own(State::home(f)) { b.push(format!("cá {} ở hồ chưa mua {}", f.n, f.tk)); }
        if f.lv > 459 || f.cg > CG_MAX { b.push(format!("cá {} vượt cấp tối đa", f.n)); }
    }
    for id in &s.team { if s.find(id).is_none() { b.push("đội hình có cá không còn tồn tại".into()); } }
    if s.fish.is_empty() { b.push("tông môn không còn con cá nào".into()); }
    if s.fish.len() > s.total_cap() { b.push(format!("số cá {} vượt sức chứa các hồ {}", s.fish.len(), s.total_cap())); }
    if s.own("ap") && s.eggs.len() > s.cap_t("ap") { b.push(format!("linh noãn {} vượt sức chứa Ôn dưỡng trì {}", s.eggs.len(), s.cap_t("ap"))); }
    b
}

/// vẽ trợ thủ
fn draw_pet(g: &Gfx, k: &str, x: f32, y: f32, d: f32, t: f32) {
    match k {
        "oc" => { g.ell(x, y + 6.0, 16.0, 6.0, 0.0, hex("#c9a27a")); g.circ(x - d * 2.0, y - 4.0, 11.0, hex("#a8744a")); g.ring(x - d * 2.0, y - 4.0, 6.0, 2.0, hex("#7a4e2e")); g.line(x + d * 12.0, y + 2.0, x + d * 18.0, y - 8.0, 1.5, hex("#c9a27a")); }
        "rua" => { g.ell(x, y, 18.0, 11.0, 0.0, hex("#4f8a5a")); g.ell(x, y - 2.0, 13.0, 8.0, 0.0, hex("#6fb07a")); g.circ(x + d * 20.0, y, 6.0, hex("#8fc89a")); g.circ(x + d * 22.0, y - 1.0, 1.4, BLACK); g.rect(x - 12.0, y + 8.0, 5.0, 5.0, hex("#8fc89a")); g.rect(x + 7.0, y + 8.0, 5.0, 5.0, hex("#8fc89a")); g.circ(x, y - 6.0, 3.0, RED); }
        "muc" => { g.ell(x, y - 6.0, 9.0, 13.0, 0.0, hex("#c86aa8")); for i in 0..5 { let a = i as f32 * 0.6 - 1.2; g.line(x + a * 6.0, y + 5.0, x + a * 8.0 + (t * 4.0 + i as f32).sin() * 3.0, y + 16.0, 2.0, hex("#c86aa8")); } g.circ(x - 3.0, y - 6.0, 2.0, WHITE); g.circ(x + 3.0, y - 6.0, 2.0, WHITE); }
        _ => { g.ell(x, y, 14.0, 9.0, 0.0, hex("#d86a4a")); for s in [-1.0f32, 1.0] { g.line(x + s * 12.0, y - 2.0, x + s * 20.0, y - 10.0, 2.0, hex("#d86a4a")); g.circ(x + s * 20.0, y - 11.0, 4.0, hex("#e88a6a")); for l in 0..3 { g.line(x + s * (4.0 + l as f32 * 4.0), y + 6.0, x + s * (8.0 + l as f32 * 4.0), y + 12.0, 1.5, hex("#d86a4a")); } } g.circ(x - 3.0, y - 8.0, 2.0, WHITE); g.circ(x + 3.0, y - 8.0, 2.0, WHITE); }
    }
}

/// mọi tính năng, xếp theo nhóm
fn act_all() -> Vec<(&'static str, Vec<(&'static str, Panel)>)> {
    vec![
        ("Nhiệm vụ và kỳ ngộ", vec![("Nhiệm vụ", Panel::Quest), ("Thành tựu", Panel::Ach), ("Thỉnh cầu", Panel::Don), ("Linh Tuyền", Panel::Cau(0)), ("Thám hiểm", Panel::Xa), ("Sự kiện", Panel::Event), ("Đèn thần", Panel::Den), ("Đua cá", Panel::Dua)]),
        ("Tài nguyên", vec![("Đào khoáng", Panel::Mine), ("Dược viên", Panel::Garden), ("Đan phòng", Panel::Alchemy), ("Thương hội", Panel::Trade), ("Tiền trang", Panel::Bank), ("Khu chợ", Panel::Market(0)), ("Túi đồ", Panel::Tui(0)), ("Vòng quay", Panel::Wheel)]),
        ("Tu luyện và chiến đấu", vec![("Lịch luyện", Panel::Hunt), ("Vượt ải", Panel::Pass), ("Thí Luyện Tháp", Panel::Tower), ("Cảnh giới", Panel::Realms), ("Động phủ", Panel::DongPhu), ("Nghiên cứu", Panel::Ng), ("Bảng chiến lực", Panel::Rank)]),
        ("Đế Bá nghiệp", vec![("Đế Bá", Panel::DeBa), ("Thủy quân", Panel::Army(0)), ("Chinh phạt", Panel::Worlds), ("Kỳ ngộ", Panel::Tde)]),
        ("Sưu tầm", vec![("Phi Thăng Bảng", Panel::Ptb), ("Đồ giám", Panel::Dex), ("Trợ thủ", Panel::Ban), ("Nền bể", Panel::Nen)]),
        ("Khác", vec![("Sao lưu, mã quà", Panel::Luu), ("Hướng dẫn", Panel::Help), ("Nhật ký lỗi", Panel::Log), ("Âm thanh", Panel::Act), ("Nhạc nền", Panel::Act), ("Chớp sáng", Panel::Act)]),
    ]
}
/// tính năng mở khóa theo cảnh giới (như bản web)
/// màu theo giới của cảnh giới
fn gcol(c: u32) -> Color { hex(if c > 42 { "#ffe9b0" } else if c > 33 { "#d8b8ff" } else if c > 18 { "#a8d4ff" } else { "#e6e2d2" }) }
fn unl_of(n: &str) -> Option<u32> {
    match n { "Lịch luyện" | "Vượt ải" | "Đan phòng" | "Thương hội" | "Cảnh giới" => Some(1), "Thí Luyện Tháp" | "Động phủ" | "Thám hiểm" | "Sự kiện" | "Đèn thần" => Some(2),
        "Nghiên cứu" | "Tiền trang" | "Trợ thủ" | "Bảng chiến lực" | "Nền bể" => Some(3), "Kỳ ngộ" | "Chinh phạt" | "Thủy quân" | "Đế Bá" => Some(5), _ => None }
}
/// đồ trang trí trong bể
fn draw_decor(g: &Gfx, k: &str, x: f32, y: f32, t: f32) {
    let c = |s: &str| hex(s);
    match k {
        "rong" => { for i in 0..4 { let bx = x + i as f32 * 7.0 - 10.0; let mut px = bx; let mut py = y; for j in 0..8 { let nx = bx + (t * 1.2 + j as f32 * 0.6 + i as f32).sin() * 4.0; let ny = py - 9.0; g.line(px, py, nx, ny, 3.0 - j as f32 * 0.25, c("#3f8a4a")); px = nx; py = ny; } } }
        "da" => { for (dx, r) in [(-14.0, 11.0), (2.0, 14.0), (16.0, 9.0), (-4.0, 8.0)] { g.ell(x + dx, y - r * 0.6, r, r * 0.7, 0.0, c("#7a7466")); g.ell(x + dx - r * 0.3, y - r * 0.8, r * 0.4, r * 0.25, 0.0, c("#9a9484")); } }
        "sao" => { for i in 0..5 { let a = i as f32 * 1.2566 - 1.57; g.tri(vec2(x, y - 6.0), vec2(x + a.cos() * 14.0, y - 6.0 + a.sin() * 9.0), vec2(x + (a + 0.6).cos() * 5.0, y - 6.0 + (a + 0.6).sin() * 4.0), c("#ff8a5e")); } g.circ(x, y - 6.0, 4.0, c("#ffb08a")); }
        "so" => { g.ell(x, y - 8.0, 16.0, 9.0, 0.0, c("#e8d8c8")); for i in 0..5 { g.line(x, y - 2.0, x - 14.0 + i as f32 * 7.0, y - 14.0, 1.0, c("#b8a898")); } g.circ(x + 3.0, y - 12.0, 4.0 + (t * 2.0).sin(), c("#fff8f0")); }
        "san" => { for (dx, h, col) in [(-10.0, 40.0, "#ff6a7a"), (0.0, 56.0, "#ff8a6a"), (12.0, 34.0, "#e85a8a")] { g.line(x + dx, y, x + dx, y - h, 5.0, c(col)); g.line(x + dx, y - h * 0.5, x + dx - 9.0, y - h * 0.8, 4.0, c(col)); g.line(x + dx, y - h * 0.6, x + dx + 9.0, y - h * 0.9, 4.0, c(col)); } }
        "neo" => { g.line(x, y - 50.0, x, y - 6.0, 5.0, c("#6a6e78")); g.ring(x, y - 54.0, 6.0, 3.0, c("#6a6e78")); g.line(x - 16.0, y - 40.0, x + 16.0, y - 40.0, 4.0, c("#6a6e78")); g.line(x - 20.0, y - 14.0, x, y - 4.0, 5.0, c("#6a6e78")); g.line(x + 20.0, y - 14.0, x, y - 4.0, 5.0, c("#6a6e78")); }
        "sui" => { g.rect(x - 8.0, y - 14.0, 16.0, 14.0, c("#5a6a74")); for i in 0..4 { let p = ((t * 0.8 + i as f32 * 0.25) % 1.0) as f32; g.ring(x + (p * 9.0 + i as f32).sin() * 4.0, y - 16.0 - p * 120.0, 2.0 + p * 3.0, 1.0, Color::new(0.9, 1.0, 1.0, 0.5 * (1.0 - p))); } }
        "ruong" => { g.rect(x - 18.0, y - 22.0, 36.0, 22.0, c("#7a4a20")); g.ell(x, y - 22.0, 18.0, 8.0, 0.0, c("#8a5a28")); g.rect(x - 18.0, y - 16.0, 36.0, 3.0, c("#e0b14f")); g.rect(x - 3.0, y - 18.0, 6.0, 8.0, c("#ffd84a")); g.circ(x, y - 26.0, 6.0 + (t * 3.0).sin() * 2.0, Color::new(1.0, 0.9, 0.4, 0.25)); }
        "cau" => { for i in 0..9 { let a = 3.1416 + i as f32 * 0.3927; g.circ(x + a.cos() * 40.0, y + a.sin() * 30.0, 7.0, c("#8a8478")); } g.rect(x - 46.0, y - 4.0, 10.0, 6.0, c("#8a8478")); g.rect(x + 36.0, y - 4.0, 10.0, 6.0, c("#8a8478")); }
        "den" => { g.line(x, y - 30.0, x, y - 6.0, 1.0, c("#8a8a8a")); g.circ(x, y, 22.0, Color::new(1.0, 0.92, 0.6, 0.12 + 0.05 * (t * 2.0).sin())); g.ell(x, y, 9.0, 11.0, 0.0, c("#ffe7a0")); g.rect(x - 6.0, y - 13.0, 12.0, 4.0, c("#8a6a30")); }
        "sua" => { let yy = y + (t * 0.8).sin() * 8.0; g.circ(x, yy, 16.0, Color::new(0.7, 0.6, 1.0, 0.15)); g.ell(x, yy, 12.0, 9.0, 0.0, Color::new(0.8, 0.7, 1.0, 0.6)); for i in 0..5 { g.line(x - 8.0 + i as f32 * 4.0, yy + 5.0, x - 8.0 + i as f32 * 4.0 + (t * 3.0 + i as f32).sin() * 3.0, yy + 22.0, 1.5, Color::new(0.8, 0.7, 1.0, 0.5)); } }
        "thap" => { for i in 0..4 { let w = 26.0 - i as f32 * 5.0; g.rect(x - w / 2.0, y - 18.0 * (i + 1) as f32, w, 16.0, c("#7a7060")); g.tri(vec2(x - w / 2.0 - 4.0, y - 18.0 * (i + 1) as f32), vec2(x + w / 2.0 + 4.0, y - 18.0 * (i + 1) as f32), vec2(x, y - 18.0 * (i + 1) as f32 - 5.0), c("#5a5040")); } }
        "tau" => { g.tri(vec2(x - 60.0, y - 30.0), vec2(x + 50.0, y - 20.0), vec2(x + 40.0, y), c("#4a3a2a")); g.tri(vec2(x - 60.0, y - 30.0), vec2(x + 40.0, y), vec2(x - 50.0, y), c("#5a4630")); g.line(x - 10.0, y - 26.0, x - 30.0, y - 90.0, 4.0, c("#4a3a2a")); g.tri(vec2(x - 28.0, y - 84.0), vec2(x - 14.0, y - 40.0), vec2(x + 10.0, y - 70.0), Color::new(0.85, 0.8, 0.7, 0.35)); }
        "chau" => { g.circ(x, y, 22.0 + (t * 2.0).sin() * 3.0, Color::new(0.6, 0.9, 1.0, 0.15)); g.circ(x, y, 11.0, c("#a8e8ff")); g.circ(x - 3.0, y - 3.0, 4.0, WHITE); }
        "sen" => { g.ell(x, y - 4.0, 26.0, 6.0, 0.0, c("#3f8a5a")); for i in 0..6 { let a = i as f32 * 0.5 - 1.25; g.ell(x + a.sin() * 8.0, y - 14.0, 5.0, 12.0, a * 0.6, c("#ffb0c8")); } g.circ(x, y - 12.0, 4.0, c("#ffe27a")); }
        "mon" => { g.rect(x - 34.0, y - 60.0, 10.0, 60.0, c("#c84a3a")); g.rect(x + 24.0, y - 60.0, 10.0, 60.0, c("#c84a3a")); g.rect(x - 42.0, y - 68.0, 84.0, 10.0, c("#a83a2a")); g.rect(x - 36.0, y - 52.0, 72.0, 5.0, c("#a83a2a")); g.circ(x, y - 30.0, 14.0, Color::new(1.0, 0.85, 0.4, 0.12 + 0.06 * (t * 2.0).sin())); }
        "cay" => { g.line(x, y + 20.0, x, y - 60.0, 9.0, c("#6a4a30")); for (dx, dy, r) in [(0.0, -80.0, 34.0), (-26.0, -60.0, 22.0), (26.0, -62.0, 22.0)] { g.circ(x + dx, y + dy, r, c("#3f8a5a")); g.circ(x + dx - r * 0.2, y + dy - r * 0.3, r * 0.4, c("#6fb07a")); } for i in 0..6 { let a = t * 0.5 + i as f32; g.circ(x + a.cos() * 40.0, y - 70.0 + a.sin() * 24.0, 2.0, Color::new(1.0, 1.0, 0.7, 0.7)); } }
        "nui" => { g.tri(vec2(x - 50.0, y), vec2(x + 50.0, y), vec2(x, y - 70.0), c("#c9a23f")); g.tri(vec2(x - 14.0, y - 50.0), vec2(x + 14.0, y - 50.0), vec2(x, y - 70.0), c("#ffe27a")); g.circ(x, y - 40.0, 30.0, Color::new(1.0, 0.85, 0.3, 0.08)); }
        "quang" => { for i in 0..3 { let yy = y + i as f32 * 10.0; let cl = [Color::new(0.4, 1.0, 0.7, 0.12), Color::new(0.6, 0.6, 1.0, 0.1), Color::new(1.0, 0.6, 0.9, 0.08)][i]; for j in 0..20 { let px = x - 200.0 + j as f32 * 20.0; g.line(px, yy + (t * 0.7 + j as f32 * 0.4 + i as f32).sin() * 8.0, px + 20.0, yy + (t * 0.7 + (j + 1) as f32 * 0.4 + i as f32).sin() * 8.0, 14.0, cl); } } }
        "cung" => { g.rect(x - 50.0, y - 30.0, 100.0, 30.0, c("#d8c8a0")); g.tri(vec2(x - 60.0, y - 30.0), vec2(x + 60.0, y - 30.0), vec2(x, y - 58.0), c("#3f8a8a")); g.rect(x - 8.0, y - 22.0, 16.0, 22.0, c("#6a4a30")); for i in 0..4 { g.rect(x - 44.0 + i as f32 * 28.0, y - 28.0, 6.0, 28.0, c("#f0e0b8")); } g.circ(x, y - 64.0, 5.0, c("#ffd84a")); }
        _ => {}
    }
}

#[macroquad::main(conf)]
async fn main() {
    macroquad::rand::srand(now_ms() as u64);
    simulate_mouse_with_touch(false);
    sound::init().await; nhac::init().await;
    nhatky::mo();
    let (mut st, loaded) = State::load();
    sound::set_on(st.mute == 0 && (std::env::var("NGU_BOT").is_err() || std::env::var("NGU_SOUND").is_ok()));
    let away = if loaded { st.away() } else { None };
    macroquad::window::gl_set_drawcall_buffer_capacity(60000, 240000); // gom được nhiều cá vào một lệnh vẽ
    let fx = fx::load(); let ng = nguoi::load(&fx); let mut kc = chu::Chu::new(); kc.gan(&fx);
    let mut app = App {
        g: Gfx { s: 1.0, lw: 420.0, lh: 860.0, chu: kc, fx, lq: false, ng }, st, inp: Input::default(), panel: Panel::None,
        scroll: 0.0, content_h: 0.0, food: vec![], coins: vec![], pops: vec![], bubs: vec![], toast: (String::new(), 0.0),
        t: 0.0, sec: 0.0, unl: vec![], feed_t: 6.0, rings: vec![], pillars: vec![], lu: None, lu_t: 0.0, race: None, xa_k: 0, mon: None, mon_t: 150.0, pet_t: [0.0; 4], pet_x: [60.0, 200.0, 260.0, 310.0], ov: vec![], legs: vec![], leg_h: Default::default(), ask: None, db_n: DB_N[0].into(), db_p: DB_P[0].into(), egui_ok: false, cau: None, cau_msg: String::new(), bub: None, cur: "chinh".into(), orbs: vec![], orb_t: 8.0, parts: vec![], play: None, war: None, wmsg: String::new(), dbn: 0, dbp: 0, hs: 0, lkh: false, hsc: None, wh: Wheel::default(), save_t: 6.0, sell_confirm: None, clip: Rect::new(0.0, 0.0, 9999.0, 9999.0), back: vec![], lst: false, mot: Default::default(), fps: (0.0, 0.0), sv: Default::default(), svel: 0.0, sdrag: false, slast: String::new(), pick: vec![], itab: 0, ft: 0, bmsg: String::new(),
        upd: Upd::Idle, upd_t: 2.5, upd_manual: false, nk_p: String::new(), nk_lq: false, nk_t: 0.0, kp: None, no: None, kp_wait: 4.0, hd_r: None, bt: None, stg: 0, ore: None, lo: None, amsg: String::new(), dpx: 0, leo: false, leo_t: 0.0,
    };
    app.say(away.unwrap_or_else(|| if loaded { "Chào mừng trở lại Đệ Nhất Ngư Tông.".into() } else { "Chào chưởng môn! Chạm vào bể để cho cá ăn. Bấm ? để xem cách chơi.".into() }));
    if nhatky::da_vang() { app.say("Lần trước game bị văng. Vào Hoạt động, mục Khác, Nhật ký lỗi để chép gửi."); app.toast.1 = 7.0; }
    let shot: Option<String> = std::env::var("NGU_SHOT").ok();
    if let Ok(path) = std::env::var("NGU_ICON") {
        for i in 0..4 {
            app.g.update();
            clear_background(hex("#0b2a30"));
            let (w, h) = (app.g.lw, app.g.lh);
            app.g.circ(w / 2.0, h / 2.0, w * 0.47, hex("#123f47"));
            app.g.ring(w / 2.0, h / 2.0, w * 0.47, w * 0.025, GOLD);
            let f = Fish::new("vang");
            app.g.fish("vang", &look(&Fish { g: None, ..f }), w / 2.0 + w * 0.06, h / 2.0, w * 0.2, 1.0, 1.3, -0.1, 1.0);
            if i == 3 { get_screen_data().export_png(&path); }
            next_frame().await;
        }
        return;
    }
    // chế độ thử: NGU_DEMO=1 cho đàn cá đủ phẩm để chụp màn hình
    if std::env::var("NGU_DEMO").is_ok() {
        let mut a = Fish::new("koi"); a.lv = 40; a.cg = 4; let mut b = Fish::new("vang"); b.lv = 35; b.cg = 3;
        app.st.fish.clear();
        for n in 0..7 { let mut e = kid(&a, &b); if let Some(g) = e.g.as_mut() { g.r = n; } e.t = 0.0; let mut f = hatch_fish(&e); f.lv = 12 + n as u32 * 5; f.cg = f.lv / 10; app.st.fish.push(f); }
        app.st.fish[0].hm = Some(Hm { k: "long".into(), l: 6 });
        mu_apply(&mut app.st.fish[1], "kiemcot");
        app.st.fish.push(a); app.st.fish.push(b); app.st.cap = 12; app.st.xu = 99999.0; app.st.ngoc = 500.0;
        app.st.put("thao", 0, 20); app.st.put("yd", 0, 5); app.st.put("khoang", 0, 9); app.st.plant(0, 0); app.st.ai = 7;
        app.st.mo.m = app.st.fish.iter().take(2).map(|f| f.id.clone()).collect(); app.st.mo.ts = now_ms() - 600000.0;
    }
    let mut frames = 0u32; let mut frames_live = 0u32; let mut nap = (0.0f32, 0u8);
    // NGU_BOT=số khung hình: tự chơi bằng cách bấm ngẫu nhiên các nút đang hiện, ghi lại lỗi
    let bot_n: u32 = std::env::var("NGU_BOT").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut bot = Bot::new(std::env::var("NGU_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1));
    if bot_n > 0 {
        if std::env::var("NGU_RICH").is_ok() { app.st.xu = 5e6; app.st.ngoc = 5000.0; app.st.lt = vec![0.0, 5e4, 5e4, 5e4]; app.st.bn = 5000.0; app.st.evp = 5e4; for f in app.st.fish.iter_mut() { f.lv = 120 + gen_range(0, 100); f.cg = f.lv / 10; } app.st.tut = Some(99); }
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |p| { println!("BUG: PANIC {}", p); hook(p); }));
    }
    loop {
        let t_dau = macroquad::miniquad::date::now();
        let dt = get_frame_time().min(0.1);
        app.g.update();
        // nạp chữ theo đúng cỡ màn hình; chỉ hai lần, phòng khi khung đầu máy chưa báo đúng bề rộng
        if nap.1 < 2 && nap.0 != app.g.s { nap = (app.g.s, nap.1 + 1); let t0 = get_time(); let (n, tr) = app.g.nap_chu(); nhatky::tin(format!("Nạp sẵn {} chữ (cỡ {:.2}), {} trang, {:.0} ms", n, app.g.s, tr, (get_time() - t0) * 1000.0)); }
        app.read_input();
        if app.no.is_some() { app.no_step(get_frame_time().min(0.1)); }
        if app.st.nhac == 0 && sound::is_on() { let md = if app.panel == Panel::Fight && app.bt.as_ref().map_or(false, |b| b.end == 0) || app.panel == Panel::War { 1 } else if app.kp.as_ref().map_or(false, |k| k.ph < 3 && k.m != 2) { 2 } else { 0 }; nhac::play(get_frame_time(), md); }
        let prev_btns = BTNS.with(|b| std::mem::take(&mut *b.borrow_mut()));
        FIRED.with(|f| f.borrow_mut().clear());
        if bot_n > 0 { bot.act(&mut app, &prev_btns, frames); }
        let asking = app.ask.is_some();
        if asking { app.inp.click = None; app.inp.down = false; app.inp.drag_dy = 0.0; }
        if app.panel == Panel::None && !asking { app.tank_input(); }
        app.update(if shot.is_some() || bot_n > 0 { 1.0 / 30.0 } else { dt });
        app.render();
        // thử độ kiếp chạy thật: NGU_LIVE=0 thiên kiếp, 1 hóa hình, 2 phi thăng, 3 nở trứng
        if frames_live == 5 { if let Some(m) = std::env::var("NGU_LIVE").ok().and_then(|v| v.parse::<u8>().ok()) { app.st.tut = Some(99); app.st.xu = 1e9; app.st.ngoc = 1e5; { let f = &mut app.st.fish[0]; f.cg = if m == 2 { 20 } else { 6 }; f.lv = f.cg * 10 + 9; } match m { 7 => { app.itab = 1; let id = app.st.fish[0].id.clone(); app.st.fish[0].hb = 8; app.open(Panel::Info(id)); } 8 => app.open(Panel::Log), 10 => { for f in app.st.fish.iter_mut() { f.lv = 260; f.cg = 26; } app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); app.leo = true; app.st.sp2 = 1; if std::env::var("NGU_AI").is_ok() { let n = app.st.ai; app.start_ai(ai_c(n).min(45), n % 5); } else { app.start_fight(); } } 9 => { app.panel = Panel::List; let v: Vec<u8> = vec![]; nhatky::bam("Nút gây văng thử"); let i = app.st.fish.len(); let _ = v[i]; } 3 => { let mut e = kid(&app.st.fish[2], &app.st.fish[5]); e.t = 0.0; app.st.eggs = vec![e]; app.hatch(0); } 1 => app.kiep_hh(0, HH[0].0), 2 => { app.kiep_pt(0); } _ => { app.kiep(0); if let Some(k) = app.kp.as_mut() { k.ok = true; } } } } }
        if frames_live == 1 && std::env::var("NGU_HH").is_ok() { for (i, f) in app.st.fish.iter_mut().enumerate() { f.cg = f.cg.max(6); f.lv = f.lv.max(65); f.hh = if std::env::var("NGU_HH").unwrap() == "0" { String::new() } else { HH[i % 5].0.into() }; } } // thử: cho cả bể hóa hình
        frames_live += 1;
        app.eg_frame();
        if std::env::var("NGU_PANEL").map_or(false, |p| p == "ngu") { // trưng bày: loài theo hàng, phẩm theo cột
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#10363c"));
            let ks = ["koi", "vang", "xiem", "tien", "rong", "bay", "he", "map"]; let pt = ["patch", "scale", "flame", "tiger", "dot", "star", "band"]; let xs = ["", "", "b", "r", "k", "rs", "rsm"];
            for (i, k) in ks.iter().enumerate() { for j in 0..4 { let r = [0, 2, 4, 6][j]; let r = if i % 2 == 1 { [1, 3, 5, 4][j] } else { r }; let mut f = Fish::new(k); f.g = Some(fx::demo_gene(k, r, pt[(i + j * 2) % 7], xs[r], (i * 47 + j * 80) as f64)); let lk = look(&f); let (x, y) = (62.0 + j as f32 * 102.0, 60.0 + i as f32 * 104.0); if r >= 5 { g.fx_circle(x, y, 50.0, 0.92, alpha(rk_color(r), 0.34)); } if r >= 2 { g.fx_aura(x, y, 46.0, alpha(rk_color(r), 0.16 + 0.07 * r as f32), WHITE, r, 0.0); } g.fish(k, &lk, x + 4.0, y, 21.0, 1.0, app.t * 1.3 + i as f32 + j as f32, 0.0, 1.0); } }
        }
        if let Some(j) = std::env::var("NGU_PANEL").ok().and_then(|p| p.strip_prefix("nguoi").map(|v| v.parse::<usize>().unwrap_or(0))) { // trưng bày nhân dạng: nguoi0, nguoi1 (sáu dáng mỗi trang), nguoi2 là cỡ trong bể
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#10303e")); let ks = ["koi", "rong", "xiem", "tien", "vang", "he", "bay", "map", "dia", "long"]; let pt = ["patch", "scale", "flame", "tiger", "dot", "star", "band"];
            let n = if j == 2 { 10 } else { 6 }; for i in 0..n { let q = if j == 2 { i } else { (i + j * 5) % 10 }; let r = [0, 6, 2, 4, 1, 3, 5, 2, 4, 6][q]; let mut f = Fish::new(ks[q]); f.g = Some(fx::demo_gene(ks[q], r, pt[q % 7], "", q as f64 * 67.0)); f.hh = HH[q % 5].0.into(); f.gt = if (q / 5 + q) % 2 == 0 { 1 } else { 2 }; f.cg = if q % 3 == 1 { 20 } else { 6 };
                let (x, y, sz) = if j == 2 { (55.0 + (i % 4) as f32 * 104.0, 90.0 + (i / 4) as f32 * 150.0, 34.0) } else { (108.0 + (i % 2) as f32 * 205.0, 150.0 + (i / 2) as f32 * 285.0, 82.0) }; g.nguoi(ks[q], &look(&f), &nguoi::dang(&f), x, y, sz, if j == 2 && i % 2 == 1 { -1.0 } else { 1.0 }, app.t * 1.3 + i as f32, 0.0, 1.0, 0.0); }
        }
        app.no_draw();
        app.nk_fps(); if app.no.is_none() { app.draw_toast(); }
        app.nk_step(get_frame_time());
        frames += 1;
        if bot_n > 0 {
            let fired = FIRED.with(|f| f.borrow().clone());
            if fired.len() > 1 { bot.bug(format!("một lần bấm trúng {} nút cùng lúc: {} (đang ở {:?})", fired.len(), fired.join(" + "), app.panel)); }
            for m in check_state(&app.st) { bot.bug(m); }
            if frames >= bot_n { bot.report(&app); break; }
            next_frame().await; continue;
        }
        if let Some(sh) = &shot {
            if let Ok(p) = std::env::var("NGU_PANEL") {
                if frames == 2 { let id = app.st.fish[0].id.clone(); app.panel = match p.as_str() { "shop" => Panel::Shop(0), "food" => Panel::Food, "list" => Panel::List, "help" => Panel::Help, "update" => Panel::Update, "breed" => Panel::Breed, "stats" => { app.itab = 1; let q = Panel::Info(id); q } , "tu" => { app.itab = 2; Panel::Info(id) }, "hatched" => Panel::Hatched(id), "tower" => Panel::Tower, "fight" => { app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); app.start_fight(); if let (Some(b), Ok(k)) = (app.bt.as_mut(), std::env::var("NGU_SK")) { for u in b.u.iter_mut() { u.max *= 9.0; u.hp = u.max; u.hv = u.max; u.sks = vec![k.clone()]; } b.skill(0); if std::env::var("NGU_CUT").is_err() { b.cut.0 = 0.0; } } Panel::Fight }, "act" => Panel::Act, "no" => { let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; let id = app.st.fish[e("NGU_KI", 6.0) as usize].id.clone(); app.no_start(id, true); let mut t = 0.0; while t < e("NGU_KT", 1.0) { app.no_step(1.0 / 60.0); t += 1.0 / 60.0; } Panel::None } "kiep" => { let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; let i = e("NGU_KI", 0.0) as usize; app.st.xu = 1e9; app.st.ngoc = 1e5; let c = e("NGU_KC", 4.0) as u32; { let f = &mut app.st.fish[i]; f.cg = c; f.lv = c * 10 + 9; f.x = 0.2; f.y = 0.7; } for g in 1..4 { app.st.add_l(1e12, g); } match e("NGU_KM", 0.0) as i32 { 1 => { let g = app.st.fish[i].clone(); for _ in 0..40 { app.st.fish[i] = g.clone(); app.kiep_hh(i, HH[e("NGU_HR", 0.0) as usize % 5].0); if app.kp.as_ref().map_or(false, |k| k.ok) == (e("NGU_KOK", 1.0) > 0.5) { break; } } } 2 => { app.kiep_pt(i); } _ => app.kiep(i) } if let Some(k) = app.kp.as_mut() { if k.m == 0 { k.ok = e("NGU_KOK", 1.0) > 0.5; } } let mut t = 0.0; while t < e("NGU_KT", 1.0) { app.kp_step(1.0 / 60.0); t += 1.0 / 60.0; } Panel::None } "log" => { for i in 0..3 { nhatky::bam(&format!("Nút {}", i)); } nhatky::canh("Khựng 180 ms ở Fight"); nhatky::loi("Lỗi thử"); app.st.fpsv = 1; Panel::Log } "act2" => { app.sv.insert("Act".into(), 9999.0); Panel::Act }, "actl" => { app.lst = true; Panel::Act }, "lau" => { app.say("Thử thông báo trên bảng"); Panel::Lau(3) }, "fx" => { app.st.tut = Some(99); let p = vec2(200.0, 380.0); app.pillars.push((p.x, 1.2, hex("#d8b8ff"))); app.rings.push((p.x, p.y, 0.9, hex("#d8b8ff"))); app.burst(p.x, p.y, hex("#ffd98a"), 60, 300.0); Panel::None }, "deco" => { for k in ["da","sao","so","san","neo","sui","ruong","den","sua","thap","chau","sen","cay"] { app.st.de.insert(k.into(), 1); } app.st.tut = Some(99); Panel::None }, "deco2" => { for k in ["cau","tau","mon","nui","quang","cung"] { app.st.de.insert(k.into(), 1); } app.st.tut = Some(99); Panel::None }, "unl" => { app.st.tut = Some(99); app.unl = vec![("Lịch luyện", Panel::Hunt), ("Vượt ải", Panel::Pass), ("Thương hội", Panel::Trade)]; Panel::None }, "don" => Panel::Don, "dua" => Panel::Dua, "xa" => { let n = app.st.fish.len(); app.st.fish[n - 1].lv = 20; app.st.fish[n - 1].hg = 80.0; app.st.xa_send(n - 1, 1); Panel::Xa }, "den" => { app.st.ngoc = 100.0; Panel::Den }, "ng" => Panel::Ng, "ban" => { app.st.xu = 1e5; app.st.ngoc = 100.0; for k in ["oc", "rua", "muc", "cua"] { app.st.buy_pet(k); } Panel::Ban }, "nen" => Panel::Nen, "mon" => { app.mon_t = 0.5; app.st.xu = 1e5; app.st.ngoc = 100.0; for k in ["oc", "rua", "muc", "cua"] { app.st.buy_pet(k); } app.st.set_bg("dem"); app.st.tut = Some(99); Panel::None }, "luu" => Panel::Luu, "ask" => { app.itab = 0; let id = app.st.fish[0].id.clone(); let n = app.st.fish[0].n.clone(); app.ask_open(AskK::Fish(id.clone()), format!("Đặt tên mới cho {}", n), "Tiểu Long Nữ".into()); Panel::Info(id) }, "cau" => { app.cau = Some(CauG { n: 1, hits: 1, ph: 0.6, z: 0.4, zw: 0.18 }); Panel::Cau(0) }, "event" => Panel::Event, "bubble" => { app.bub = Some(BubG { t: 20.0, s: 0, b: vec![], n: 0.0, fx: vec![], end: false }); Panel::Bubble }, "dex" => Panel::Dex, "ptb" => { app.st.fish[0].cg = 20; app.st.fish[0].lv = 205; let _ = app.st.ascend(0); Panel::Ptb }, "realms" => Panel::Realms, "tui" => { app.st.put("khoang", 0, 5); app.st.put("hon", 1, 2); Panel::Tui(2) }, "ponds" => { app.st.xu = 1e6; app.st.buy_tank("con"); app.st.buy_tank("lon"); app.st.buy_tank("ap"); app.st.fish[0].hh = "tuong".into(); app.st.fish[0].lv = 60; app.st.fish[0].cg = 6; app.st.tut = Some(99); let tk = app.tank(); app.orbs.push((tk.x + 120.0, tk.y + 200.0, false, 0.0)); app.orbs.push((tk.x + 280.0, tk.y + 260.0, true, 1.0)); let id = app.st.fish[1].id.clone(); app.play = Some((id, 0, 20.0, vec2(tk.x + 200.0, tk.y + 150.0), vec2(60.0, 0.0), 0, 0.0)); Panel::None }, "tut" => { app.st.tut = Some(1); Panel::None }, "hh" => { app.st.fish[0].lv = 60; app.st.fish[0].cg = 6; app.itab = 1; app.st.xu = 1e6; app.st.ngoc = 100.0; Panel::Info(app.st.fish[0].id.clone()) }, "deba" => { app.st.db = Some(Db { n: DB_N[0].into(), p: DB_P[0].into(), tp: "sat".into() }); app.st.bn = 50.0; Panel::DeBa }, "deba0" => Panel::DeBa, "army" => { app.st.qd_fix(); app.st.qd[0].n = 120.0; app.st.qd[0].g = app.st.fish[0].id.clone(); Panel::Army(0) }, "worlds" => { app.st.qd_fix(); app.st.qd[0].n = 200.0; app.st.wd[0].s = 5; app.st.wd[0].c = "ve".into(); app.st.cong = now_ms() - 3.6e6; Panel::Worlds }, "war" => { app.st.qd_fix(); app.st.qd[0].n = 200.0; app.war = app.st.war_start(0); Panel::War }, "tde" => { app.st.td_new(); Panel::Tde }, "hunt" => Panel::Hunt, "hmap" => { let i = app.st.fish.len() - 1; app.st.send(i, 0); Panel::HMap(0) }, "dp" => Panel::DongPhu, "wheel" => Panel::Wheel, "bag" => Panel::Bag, "quest" => Panel::Quest, "ach" => Panel::Ach, "market" => Panel::Market(6), "phu" => Panel::Market(0), "mine" => Panel::Mine, "garden" => Panel::Garden, "alchemy" => Panel::Alchemy, "pass" => { app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); Panel::Pass }, "trade" => Panel::Trade, "bank" => Panel::Bank, "furnace" => { app.lo = Some(Lo { i: 1, t: 0, h: 0.35, z: 0.5, g: 0.0, tm: 9.0, ok: 0.0, all: 0.0, end: false, n: 0 }); Panel::Furnace }, "none" => Panel::None, _ => Panel::Info(id) }; }
            }
            if frames == std::env::var("NGU_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(150) { get_screen_data().export_png(sh); break; }
        }
        let t_ve = macroquad::miniquad::date::now(); unsafe { get_internal_gl().flush(); } let t_nop = macroquad::miniquad::date::now();
        nhatky::pha(t_ve - t_dau, t_nop - t_ve); if frames % 2 == 0 { platform::cong(((t_nop - t_dau) * 1e6) as i32); }
        next_frame().await;
    }
    app.st.save(); game::cho_ghi();
}
