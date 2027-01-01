// Đệ Nhất Ngư Tông — bản Rust (macroquad). Chuyển dần toàn bộ bản web; xem PORT_PLAN.md
mod battle;
mod bosh; mod anhsang; mod moc; mod khung; mod mac; mod mac_bang;
mod chieu;
mod chieu_bang;
mod hinh;
mod chieu_anh;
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
mod loaikiep;
mod thuyquai;
mod xuatthe;
mod skin;
mod linhvan;
mod sosuc;
mod xeptran;
mod chuvd;
mod tiento;
mod daitran;
mod can;
mod phaptuong;
mod trangbi;
mod nhac;
mod nhatky;
mod chu;
mod nguoi;
mod nguoi_bang;
mod no;
use kiep::Kp;
use ui_eg::is_eg;
use fx::draw_mesh;
use sound::sfx;
use more::*;
mod draw;
mod da;
mod tro;
mod thu;
mod nen;
mod tongbang;
mod dinh;
mod muc;
mod muoico;
mod phong;
mod phong_bang;
mod saoluu;
#[cfg(test)] mod mophong;
mod tran;
mod tranh;
mod canh_bang;
mod nui_bang;
mod boss_bang;
mod ca;
mod ca_bang;
mod quai;
mod chuong;
mod luat;
mod truyen;
mod hanhtrinh;
mod thegioi;
mod nietban;
mod bicanh; mod bi_loai; mod linhtinh; mod bo;
mod bicanh_ve;
mod suc;
mod ky;
use da::rgb as rgb_;
mod hud;
mod ho_so;
mod bt_bang;
mod fish;
mod gacha;
mod gioi;
mod man;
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

/// bề cao thanh trên (tiền và thẻ chương)
const DINH: f32 = 107.0;
const GOLD: Color = Color::new(0.925, 0.84, 0.63, 1.0);
const INK: Color = Color::new(0.91, 0.88, 0.80, 1.0);
const DIM: Color = Color::new(0.65, 0.68, 0.64, 1.0);

#[derive(Clone, PartialEq, Debug)]
enum Panel { Gioi, Doi, Dt, Bc, Bd, Ht, Tg, Tb, Log, Lau(usize), Don, Dua, Xa, Den, Ng, Ban, Nen, Luu, Cau(usize), Event, Bubble, Dex, Ptb, Realms, Tui(u8), DeBa, Army(usize), Worlds, War, Decide(usize), Tde, Hunt, HMap(usize), DongPhu, Wheel, Quest, Ach, Market(u8), None, Shop(u8), List, Info(String), Breed, Hatched(String), Food, Help, Update, Act, Tower, Fight, Rank, Bag, Mine, Garden, Alchemy, Furnace, Pass, Trade, Bank }

struct Ore { t: usize, hp: f32, mx: f32, hit: f32, hi: bool, fx: Vec<(f32, f32, f32, f32, f32, String)> }
struct Lo { i: usize, t: usize, h: f32, z: f32, g: f32, tm: f32, ok: f32, all: f32, end: bool, n: i64 }

const VERSION_URL: &str = "https://raw.githubusercontent.com/bumbdt/de-nhat-ngu-tong/update/version.json";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Default)]
struct UpdInfo { name: String, apk: String, notes: String }
#[derive(Clone)]
enum Upd { Idle, Checking, Latest, CheckFailed, Avail(UpdInfo), Downloading(UpdInfo, i32), Ready(UpdInfo), Failed(UpdInfo) }


struct Pellet { x: f32, y: f32, k: String, t: f32, floor: bool }
struct Pop { x: f32, y: f32, s: String, c: Color, t: f32 }
struct Bub { x: f32, y: f32, r: f32 }

#[derive(Default)]
struct Input { pos: Vec2, down: bool, pressed: bool, start: Vec2, moved: f32, click: Option<Vec2>, drag_dy: f32 }

// ---- tự chơi để rà lỗi (NGU_BOT) ----
thread_local! {
    static BTNS: std::cell::RefCell<Vec<(Rect, String)>> = std::cell::RefCell::new(vec![]);
    static FIRED: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(vec![]);
    /// nút đang bị cuộn khuất, kịch bản bấm phải vuốt tới mới bấm được
    static KHUAT: std::cell::RefCell<Vec<(Rect, String)>> = std::cell::RefCell::new(vec![]);
}
fn note_btn(x: f32, y: f32, w: f32, h: f32, label: &str, fired: bool) {
    BTNS.with(|b| b.borrow_mut().push((Rect::new(x, y, w, h), label.to_string())));
    if fired { nhatky::bam(label); FIRED.with(|f| f.borrow_mut().push(label.to_string())); }
}
fn button(g: &Gfx, inp: &Input, x: f32, y: f32, w: f32, h: f32, label: &str, on: bool, hi: bool) -> bool {
    let giu = on && inp.down && inp.pos.x >= x && inp.pos.x <= x + w && inp.pos.y >= y && inp.pos.y <= y + h && inp.moved < 12.0;
    g.nut_ve(x, y, w, h, label, if !on { da::K::Tat } else if hi { da::K::Vang } else { da::K::Xanh }, giu);
    let hit = on && inp.click.map_or(false, |c| c.x >= x && c.x <= x + w && c.y >= y && c.y <= y + h);
    if on { note_btn(x, y, w, h, label, hit); }
    if hit { sfx("tap"); }
    hit
}
fn clicked(inp: &Input, x: f32, y: f32, w: f32, h: f32) -> bool { clicked_t(inp, x, y, w, h, "(thẻ)") }
/// như trên, có tên để nhật ký ghi rõ người chơi bấm vào đâu
fn clicked_t(inp: &Input, x: f32, y: f32, w: f32, h: f32, ten: &str) -> bool { let hit = inp.click.map_or(false, |c| c.x >= x && c.x <= x + w && c.y >= y && c.y <= y + h); note_btn(x, y, w, h, ten, hit); hit }


#[derive(Clone, Copy)] struct CauG { n: u32, hits: u32, ph: f32, z: f32, zw: f32 }
struct BubB { x: f32, y: f32, r: f32, ty: u8, v: i32, sp: f32, k: &'static str, w: f32 }
struct BubG { t: f32, s: i32, b: Vec<BubB>, n: f32, fx: Vec<(f32, f32, String, f32, bool)>, end: bool }
/// hộp nhập chữ (egui)
#[derive(Clone)] enum AskK { Tong, Fish(String), DbN, DbP, Gift, Log }
struct Ask { k: AskK, title: String, text: String, opened: bool }
struct RaceP { f: Fish, x: f32, b: f32, v: f32, s: f32 }
struct Race { ps: Vec<RaceP>, w: f32, end: Vec<usize>, done: String }
use thuyquai::Mon;
#[derive(Debug, Clone, Copy)] enum LegK { Bc(usize), Bd, Bl(usize), Bx(bool), Chuong(usize), Lan, Tg, Ky(usize), Rock, Tran, Lo, Cau(usize), Dua, Bong, War, HMap(usize), Wheel }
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
    
    food: Vec<Pellet>,
    pops: Vec<Pop>,
    bubs: Vec<Bub>,
    toast: (String, f32),
    t: f32,
    sec: f32,
    unl: Vec<(&'static str, Panel)>, feed_t: f32, rings: Vec<(f32, f32, f32, Color)>, pillars: Vec<(f32, f32, Color)>,
    lu: Option<Result<(String, usize, f64), String>>, lu_t: f32, /* sao lưu ra tệp: đang chờ việc gì, bấm chọn tệp lúc nào */ sl: saoluu::Sl, sl_t: f32, race: Option<Race>, xa_k: usize, mon: Option<Mon>, mon_t: f32, pet_t: [f32; 4], pet_x: [f32; 4],
    ov: Vec<(egui_macroquad::egui::Rect, ui_eg::Ov)>, legs: Vec<(egui_macroquad::egui::Rect, egui_macroquad::egui::Rect, LegK)>,
    ask: Option<Ask>, db_n: String, db_p: String, egui_ok: bool,
    cau: Option<CauG>, cau_msg: String, bub: Option<BubG>,
    cur: String, orbs: Vec<(f32, f32, bool, f32)>, orb_t: f32, parts: Vec<Part>, play: Option<(String, u8, f32, Vec2, Vec2, u32, f32)>,
    war: Option<War>, wmsg: String,
    hs: u32, lkh: bool, hsc: Option<HScene>, wh: Wheel,
    save_t: f32,
    sell_confirm: Option<(String, f32)>, /* đếm lùi tới lần nhắc lưu hỏng */ hong_t: f32, tien: Option<Vec<String>>,
    /// túi đồ: món đang chọn, đang chọn cá để đeo; danh sách đệ tử: cách xếp
    tc: Option<usize>, tmac: bool, lsx: usize,
    /// đang sắp xếp đồ trong bể: món đang kéo (rỗng là chưa kéo) và khoảng lệch với ngón tay
    sap: Option<(String, Vec2)>,
    /// linh võng vừa tung: thời gian còn lại, chỗ, trúng hay hụt
    tb_dem: (f32, u32), man: Option<dinh::Man>, cau_fx: (f32, f32, bool),
    /// cuộn bảng: vị trí đã lưu theo từng bảng, vận tốc trượt, đang kéo, bảng của khung trước
    clip: Rect, back: Vec<Panel>, lst: bool, mot: std::collections::HashMap<String, Mot>, fps: (f32, f32), sv: std::collections::HashMap<String, f32>, svel: f32, sdrag: bool, slast: String,
    pick: Vec<String>,  // cá chọn để kết đạo lữ
    itab: u8,
    /// thẻ Tuyệt kỹ: ngăn đang xem, có mở sổ tay không
    ga_kq: Vec<(String, usize)>, ga_t: f32, nv_tab: u8, gg: usize, gv: Option<usize>, ky_ng: u8, ky_st: bool, so_k: bool, /* ô đang chọn ở màn trang bị, thiên y đang mặc thử */ /* khoảng y của vùng cuộn đang hiện */ vung: (f32, f32), tb_o: usize, tb_da: bool, /* món trong túi đang xem trước khi đeo */ tb_mon: Option<usize>, /* màn hình một con: mức phóng to của chủ tướng, ai là chủ tướng, đàn vừa vào đánh thủy quái; trang Xếp trận: vị trí đang chọn, thẻ đang mở */ mhz: f32, /* bề cao thanh đội hình đang hiện, trượt xuống khi độ kiếp hoặc xem cả đàn */ thanh: f32, chu: String, mon_d: Vec<String>, dh_o: usize, dh_t: usize, /* Hộ Tông Đại Trận: phẩm đá đang chọn */ dt_g: usize, /* tiên tổ đang xem trên Phi Thăng Bảng, vị diện đang xem ở Chinh phạt */ pt_i: usize, vd_i: Option<usize>, tb_xem: Option<usize>, vk_nh: std::collections::BTreeSet<String>,
    ft: usize,          // tab giai đoạn mồi
    bmsg: String,
    upd: Upd,
    upd_t: f32,
    upd_manual: bool,
    nk_p: String, nk_lq: bool, nk_t: f32, kp: Option<Kp>, no: Option<no::No>,
    kp_wait: f32, /* bỏ qua cảnh độ kiếp mấy lần liền */ bo_lien: u8,
    hd_r: Option<(String, String)>, // kết quả rút Hỗn Độn Trì đang chờ nhận
    bt: Option<Battle>,
    stg: usize,       // giai đoạn đang xem ở các trang hoạt động
    ore: Option<Ore>,
    lo: Option<Lo>,
    amsg: String,
    /// quà vừa nhận sau một chương, bấm sang chương mới hay để sau, thời gian từ lúc mở chương, kết quả đánh thử (khóa, tỉ lệ thắng), chương đang xem trong danh sách
    qua: Vec<(String, String)>, vay_moi: bool, tr_bo: bool, ch_t: f32, dd: (String, f32), trk: (String, (f64, f64)), /** bể đang xem và mức thu nhỏ vì đông cá */ dong: (String, f32), ht_j: Option<usize>, bdu: bicanh_ve::Tt,
    dpx: usize, leo: bool, leo_t: f32, // động phủ nâng mấy cấp một lượt; tự leo tháp, tự vượt ải
}


impl App {
    fn tank(&self) -> Rect { Rect::new(0.0, 0.0, self.g.lw, self.g.lh - man::DAY - self.thanh) }
    fn say(&mut self, s: impl Into<String>) { let s = s.into(); nhatky::tin(format!("Báo: {}", s)); if s.contains("lên cấp") || s.contains("Tông môn lên") { sfx("lv"); } self.toast = (s, 3.2); }
    fn fish_pos(&self, f: &Fish) -> Vec2 { let r = self.tank(); vec2(r.x + f.x * r.w, r.y + f.y * r.h) }
    fn scale(&self) -> f32 { 1.25 * (self.g.lw.min(self.tank().h * 0.95) / 420.0).clamp(0.85, 1.4) }
    fn fsize(&self, f: &Fish) -> f32 { let a = f.size() * self.scale() * self.dong.1 * match f.tk.as_str() { "lon" => 0.74, "con" => 1.2, _ => 1.0 }; if self.mhz > 0.0 && f.id == self.chu { a + (self.chu_co(f) - a) * self.chu_e() } else { a } }
    /// bể đông cá lớn thì thu nhỏ cả đàn một chút cho có chỗ bơi: đàn chiếm quá khoảng 15% mặt bể là bắt đầu thu, nhỏ nhất còn 0.66
    fn dong_do(&mut self, dt: f32) {
        let t = self.tank(); let cu = std::mem::replace(&mut self.dong.1, 1.0); let phu: f32 = self.st.fish.iter().filter(|f| self.here(f)).map(|f| { let s = self.fsize(f); 2.9 * s * s }).sum::<f32>() / (t.w * t.h).max(1.0); let dich = (0.15 / phu.max(0.001)).sqrt().clamp(0.66, 1.0) * self.mon.as_ref().filter(|m| m.tk == self.cur && m.ph < 2).map_or(1.0, |m| (4.5 / m.doi.len().max(1) as f32).sqrt().clamp(0.60, 1.0));
        self.dong = if self.dong.0 != self.cur { (self.cur.clone(), dich) } else { (std::mem::take(&mut self.dong.0), cu + (dich - cu) * (dt * 1.6).min(1.0)) };
    }
    /// cá cùng bể đẩy nhẹ nhau ra để không chồng thành một đống; trả về vận tốc thêm cho từng con
    fn tranh_nhau(&self) -> Vec<Vec2> {
        let o: Vec<(usize, Vec2, f32)> = self.st.fish.iter().enumerate().filter(|(_, f)| self.here(f)).map(|(i, f)| (i, self.fish_pos(f), self.fsize(f))).collect(); let mut v = vec![Vec2::ZERO; self.st.fish.len()];
        for a in 0..o.len() { for b in a + 1..o.len() { let d = o[a].1 - o[b].1; let r = (o[a].2 + o[b].2) * 1.15; let q = vec2(d.x * 0.72, d.y * 1.15); let l = q.length(); if l < r { let u = if l < 0.5 { let g = a as f32 * 2.4; vec2(g.cos(), g.sin()) } else { q / l }; let m = u * (1.0 - l / r) * 48.0; v[o[a].0] += m; v[o[b].0] -= m; } } }
        for x in v.iter_mut() { *x = x.clamp_length_max(62.0); } v
    }
    fn here(&self, f: &Fish) -> bool { !away(f) && (self.don() || State::home(f) == self.cur) }
    fn eggs_here(&self) -> bool { self.don() || self.st.egg_t() == self.cur || (self.cur == "chinh" && !self.st.own("ap")) }
    fn egg_pos(&self, i: usize) -> Vec2 { let t = self.tank(); vec2(t.x + t.w * (0.24 + (i % 6) as f32 * 0.11), t.y + t.h * 0.9 - 6.0 - (i / 6) as f32 * 22.0) }
    /// mở một trang; nếu đó chính là trang vừa rời thì coi như quay lại, không để dư trong ngăn nhớ
    fn open(&mut self, p: Panel) { if p != Panel::List { self.tien = None; } while self.back.last() == Some(&p) { self.back.pop(); } self.panel = p; self.scroll = 0.0; }
    /// trang để quay về khi bấm Đóng: bỏ qua trang trùng với trang đang mở và trang của con cá đã rời tông môn
    fn lui(&mut self) -> Panel { while let Some(p) = self.back.pop() { if p == self.panel { continue; } if let Panel::Info(id) | Panel::Hatched(id) = &p { if self.st.find(id).is_none() { continue; } } return p; } Panel::None }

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
            self.st.new_day(); self.st.push_mods(); if self.st.team.iter().all(|x| self.st.find(x).is_none()) && self.st.fish.len() > 0 { self.st.xep_tot(); } self.st.vt_dong();
            for m in self.st.settle() { msgs.push(m); }
            // tính năng mới mở khóa
            let mc = self.st.max_cg(); let mut nw = vec![];
            for (_, it) in self.act_items() { for (n, p) in it { if let Some(c) = unl_of(n) { if mc >= c && !self.st.unk.iter().any(|x| x == n) { self.st.unk.push(n.to_string()); nw.push((n, p)); } } } }
            if self.st.unk_init { self.unl.extend(nw); } else { self.st.unk_init = true; }
            for m in self.st.hunt_tick(1.0) { if !m.is_empty() { msgs.push(m); } }
            self.hs += 1; if self.hs % 4 == 0 { let n0 = self.st.hunters(); self.st.auto_send(); if self.st.hunters() > n0 { if let Some(f) = self.st.fish.iter().rev().find(|f| f.tk == "map") { msgs.push(format!("{} tự đi lịch luyện ở {}", f.n, MP[f.mp as usize].n)); } } }
        }
        // bơi
        self.dong_do(dt); self.chu_buoc(dt); let scale = self.scale() * self.dong.1; let mut day = self.tranh_nhau(); let (don, chu, mh1, cho, cho_co) = (self.don(), self.chu.clone(), self.mhz > 0.5, self.chu_cho(), self.st.find(&self.chu).map_or(40.0, |i| self.fsize(&self.st.fish[i]))); if mh1 { for v in day.iter_mut() { *v = Vec2::ZERO; } }
        let mut eaten: Vec<(usize, usize)> = vec![];
        for (fi, f) in self.st.fish.iter_mut().enumerate() {
            let p = vec2(tank.x + f.x * tank.w, tank.y + f.y * tank.h);
            let la_chu = mh1 && f.id == chu; let size = if la_chu { cho_co } else { f.size() * scale };
            let mut target = None;
            let lim = if f.ill == "bung" { 0.0 } else { 118.0 };
            if f.hg < lim {
                let mut best = f32::MAX;
                for (pi, pl) in self.food.iter().enumerate() {
                    if !f.can_eat(&pl.k) || away(f) || if don { f.id != chu } else { State::home(f) != self.cur } { continue; }
                    let d = p.distance(vec2(pl.x, pl.y));
                    if f.hg > 90.0 && d > tank.w * 0.35 { continue; }
                    if d < best { best = d; target = Some(pi); }
                }
            }
            let pg = self.play.as_ref().filter(|p| p.0 == f.id).map(|p| p.3);
            let dh = if f.ill.is_empty() && !away(f) { self.mon.as_ref().filter(|m| m.tk == self.cur).and_then(|m| m.cho_id(&f.id).map(|c| (vec2(tank.x + c.x * tank.w, tank.y + c.y * tank.h), m.d))) } else { None };
            let (goal, speed) = if let Some(gp) = pg { (gp, 140.0) } else if let Some((c, _)) = dh { (c, 190.0) } else if let Some(pi) = target {
                (vec2(self.food[pi].x, self.food[pi].y) - vec2(f.face * size * 1.1, 0.0), 120.0)
            } else if la_chu { (cho, if cho.distance(p) > 90.0 { 110.0 } else { 34.0 }) } else {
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
            let want = if d.length() > 2.0 { d.normalize() * speed * (d.length() / 30.0).min(1.0) } else { Vec2::ZERO } + day[fi] * if pg.is_some() { 0.0 } else if target.is_some() { 0.5 } else { 1.0 };
            let k = (dt * 2.2).min(1.0);
            f.vx += (want.x - f.vx) * k; f.vy += (want.y - f.vy) * k;
            let mut np = p + vec2(f.vx, f.vy) * dt;
            np.x = np.x.clamp(tank.x + tank.w * 0.05, tank.x + tank.w * 0.95);
            np.y = np.y.clamp(tank.y + tank.h * 0.17, tank.y + tank.h * 0.86);
            f.x = (np.x - tank.x) / tank.w; f.y = (np.y - tank.y) / tank.h;
            if let Some((c, d)) = dh.filter(|x| x.0.distance(np) < 46.0) { let _ = c; f.face = d; } else if f.vx > 4.0 { f.face = 1.0 } else if f.vx < -4.0 { f.face = -1.0 }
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
                let xp = xp_doi(f.lv) * gr * 4.0 * f.lv as f64 * if f.pn == "tham" { 1.25 } else { 1.0 } * if f.tk == "con" { 1.5 } else { 1.0 };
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
        if r() < (dt * 0.9) as f64 { self.bubs.push(Bub { x: tank.x + tank.w * gen_range(0.06, 0.96), y: tank.y + tank.h * 0.88, r: gen_range(2.0, 5.0) }); }
        for b in self.bubs.iter_mut() { b.y -= (30.0 + b.r * 6.0) * dt; b.x += (self.t * 3.0 + b.r * 9.0).sin() * 0.4; }
        self.bubs.retain(|b| b.y > tank.y + 4.0);
        for p in self.pops.iter_mut() { p.t -= dt / 1.3; p.y -= 26.0 * dt; }
        self.pops.retain(|p| p.t > 0.0);
        self.toast.1 -= dt; if self.panel != Panel::Fight { self.leo = false; }
        // máy yếu: dưới 40 hình/giây liên tục thì tắt bớt ánh nước
        self.fps.0 += (dt - self.fps.0) * 0.03; if self.t > 6.0 && !self.g.lq && std::env::var("NGU_SHOT").is_err() { if self.fps.0 > 0.025 { self.fps.1 += dt; if self.fps.1 > 4.0 { self.g.lq = true; } } else { self.fps.1 = 0.0; } }
        if let Some((_, t)) = self.sell_confirm.as_mut() { *t -= dt; if *t <= 0.0 { self.sell_confirm = None; } }
        self.tut_buoc(); self.gioi_chao();
        // nhiệm vụ của chương
        self.ch_t += dt; if let Some(m) = self.st.ch_kiem() { sfx("rare"); msgs.push(m); self.st.save(); }
        if self.panel == Panel::Tb { self.tb_dem.0 = (self.tb_dem.0 - dt).max(0.0); }
        // trận đánh
        if let Some(b) = self.bt.as_mut() {
            let sp = if self.st.sp2 > 0 { 2.0 } else { 1.0 };
            b.nhin = true; if self.st.kocat > 0 { b.cut.0 = 0.0; }
            b.step(dt as f64 * sp, self.st.a_sk > 0); if let Some(i) = b.tto.as_ref().filter(|q| q.t >= 0.0).map(|q| q.i) { self.st.tt_dung(i); }
            let mut q = std::mem::take(&mut b.snd); q.dedup(); for k in q.into_iter().take(3) { sfx(k); }
            if b.end > 0 && !b.done && !b.v.iter().any(|v| v.t < 0.0) { self.fight_end(); }
        }
        // lò luyện đan
        let mut lo_done = None;
        if let Some(l) = self.lo.as_mut() { if !l.end {
            l.tm -= dt; l.g += dt;
            l.z = (0.5 + 0.26 * (l.g * 1.1).sin() + 0.12 * (l.g * 2.7).sin()).clamp(0.18, 0.82);
            let dn = self.inp.down && self.panel == Panel::Furnace && self.inp.pos.y > 110.0;
            l.h = (l.h + if dn { 0.62 } else { -0.46 } * dt).clamp(0.0, 1.0);
            l.all += dt; if (l.h - l.z).abs() < 0.13 { l.ok += dt; }
            if l.tm <= 0.0 { l.end = true; let sc = l.ok / l.all.max(0.1); l.n = if sc > 0.82 { 4 } else if sc > 0.62 { 3 } else if sc > 0.42 { 2 } else if sc > 0.2 { 1 } else { 0 }; lo_done = Some((l.i, l.t, l.n)); }
        } }
        if let Some((i, tt, n)) = lo_done { if n > 0 { self.st.rc_give(i, tt, n); } self.st.st_add("lo", 1.0); self.st.st_add("dan", n as f64); self.st.save(); }
        if let Some(o) = self.ore.as_mut() { o.hit = (o.hit - dt * 5.0).max(0.0); for f in o.fx.iter_mut() { f.4 -= dt; f.1 -= 60.0 * dt; } o.fx.retain(|f| f.4 > 0.0); }
        // thiên kiếp tự giáng xuống
        self.kp_wait -= dt;
        if self.kp.is_none() && self.no.is_none() && self.man.is_none() && self.mon.is_none() && self.st.tk_off == 0 && self.kp_wait <= 0.0 && self.panel == Panel::None {
            let ok: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.kp_ok(i) && self.st.vk_nhuong(i)).collect();
            // con trong đội đầy cấp mà thiếu vật hộ kiếp: nhắc một lần cho mỗi cảnh giới
            if ok.is_empty() && self.toast.1 <= 0.0 { let nhac = self.st.team.iter().filter_map(|id| self.st.find(id)).find(|&i| { let f = &self.st.fish[i]; f.full9() && f.cg < CG_MAX && !self.st.vk_du(i) && !self.vk_nh.contains(&format!("{}:{}", f.id, f.cg)) }); if let Some(i) = nhac { let f = &self.st.fish[i]; let m = format!("{} đã đầy cấp nhưng chưa có {}, thiên kiếp chưa giáng. {}.", f.n, loaikiep::VK[loaikiep::loai(f)].0, self.st.vk_thieu(i)); self.vk_nh.insert(format!("{}:{}", f.id, f.cg)); self.say(m); } }
            // ưu tiên cá trong hồ đang xem
            // rồi tới con trong đội ra trận, con cảnh giới cao: vật hộ kiếp có hạn
            if let Some(&i) = ok.iter().max_by_key(|&&i| { let f = &self.st.fish[i]; (self.here(f), self.st.team.contains(&f.id), f.cg) }) { if self.st.kpc == 0 || self.kiep_nen_xem(i) { self.kiep(i); self.kp_wait = 6.0; } else { self.kiep_lang(i); self.kp_wait = 4.0; } }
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
        if self.sap.is_none() && self.panel == Panel::None && matches!(self.upd, Upd::Avail(_)) && c.y > self.y_tin() - 4.0 && c.y < self.y_tin() + 46.0 && (c.x - self.g.lw / 2.0).abs() < 150.0 { return; }// phải xét trước thiên kiếp, không thì kiếp nuốt mất cú chạm
        if self.kp.is_some() && self.panel == Panel::None { if self.kp_skip_r().contains(c) { self.kp_skip(); } if tank.contains(c) { self.inp.click = None; return; } }
        if !tank.contains(c) { return; }
        if !self.don() && c.y > self.y_ho() - 3.0 && TK.iter().filter(|t| self.st.own(t.0)).count() > 1 { return; } if self.noi_chan(c) { return; }
        if !self.unl.is_empty() { return; }
        // nhặt linh thạch
        // linh noãn
        // thủy quái
        if self.mon_cham(c) { self.inp.click = None; return; }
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
            if !self.hien_ca(f) || self.st.tut == Some(0) { continue; } // bước đầu hướng dẫn: chạm đâu cũng rải mồi
            let p = self.fish_pos(f); let s = self.fsize(f);
            let d = if !f.hh.is_empty() && f.ng == 0 { vec2(c.x - p.x, (c.y - p.y) * 0.72).length() } else { p.distance(c) };
            if d < (s * 1.3).max(28.0) && d < bd { bd = d; hit = Some(f.id.clone()); }
        }
        if let Some(id) = hit { self.itab = 0; self.open(Panel::Info(id)); self.inp.click = None; return; }
        // thả mồi; màn hình một con thì tự lấy đúng mồi của chủ tướng
        let mut k = self.st.fk.clone();
        if let Some(i) = self.st.find(&self.chu).filter(|_| self.don() && self.st.tut.map_or(true, |t| t >= crate::muc::SO_BUOC)) { let f = &self.st.fish[i]; if away(f) { let m = format!("{} đang đi vắng, chưa ai ăn mồi. Bấm Cho ăn để cho các con ở nhà ăn.", f.n); return self.say(m); } if !f.can_eat(&k) { k = game::MOI[f.tier().min(6)].into(); self.st.fk = k.clone(); } }
        if self.food.len() >= 12 { return self.say("Nhiều mồi quá rồi, đợi cá ăn hết đã"); }
        let c0 = vf(&fo(&k)["c"]); let g0 = GT[fo_tier(&k).unwrap_or(0)];
        if self.st.bal(g0) < c0 { return self.say(format!("Không đủ {} mua {}. Đi đào khoáng hoặc vượt ải để kiếm thêm.", CU[g0], vs(&fo(&k)["n"]).to_lowercase())); }
        if fo_tier(&k).is_some() && !self.st.fish.iter().any(|f| f.can_eat(&k)) { return self.say(format!("Cá ở đây chưa ăn được {}, hãy chọn mồi đúng giai đoạn.", vs(&fo(&k)["n"]).to_lowercase())); }
        self.st.add_l(-c0, g0);
        self.food.push(Pellet { x: c.x.clamp(16.0, tank.w - 16.0), y: c.y.max(tank.y + 8.0), k, t: 0.0, floor: false });
        sfx("drop");
    }

    /// các công tắc nằm trong menu; trả về false nếu không phải công tắc
    fn toggle(&mut self, n: &str) -> bool { match n { "Âm thanh" => { self.st.mute = 1 - self.st.mute.min(1); sound::set_on(self.st.mute == 0); } "Nhạc nền" => self.st.nhac = 1 - self.st.nhac.min(1), "Rung máy" => { self.st.rung0 = 1 - self.st.rung0.min(1); sound::set_rung(self.st.rung0 == 0); sound::rung(60, 180); } "Chớp sáng" => self.st.chop = 1 - self.st.chop.min(1), _ => return false } self.st.save(); true }
    fn hatch(&mut self, i: usize) {
        if i >= self.st.eggs.len() || self.st.eggs[i].t > now_ms() { return; }
        if !self.st.fish_room() { self.say("Hết chỗ cho cá con. Chọn một đệ tử để tiễn xuống núi, hoặc mua thêm hồ ở Cửa hàng, mục Bể."); self.open(Panel::List); return; }
        let Some((fid, nw, m)) = self.st.no_trung(i) else { return }; self.bmsg = m; self.st.save();
        self.no_hoac_kiep(fid, nw);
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
        let (dem, rang) = self.st.dem_nay(); g.nen(tank.x, tank.y, tank.w, tank.h, self.t, &self.st.bg, dem, rang);
        // đồ trang trí
        if self.cur != "ap" {
            self.ve_do(); self.dt_be();
        }
        for p in &self.food {
            g.bt(&format!("fo_{}", p.k), p.x, p.y, 23.0, 1.0, 0.0);
        }
        // linh noãn
        let eh = self.eggs_here();
        for (i, e) in self.st.eggs.iter().enumerate() {
            if !eh { break; }
            let p = self.egg_pos(i); let ok = e.t <= now_ms();
            let rc = e.hm.as_ref().filter(|h| hx_tier(&h.k) > 0).and_then(|h| hx(&h.k)).map_or(rk_color(e.g.as_ref().map_or(0, |g| g.r).min(2)), |d| hex(vs(&d[3])));
            let sd = i as f32 * 2.3 + 1.0; let lac = if ok { (self.t * 9.0 + sd).sin() * 0.12 * (self.t * 1.7 + sd).sin().max(0.0) } else { (self.t * 1.3 + sd).sin() * 0.03 };
            self.trung_hao(e, p, sd); if ok { g.fx_star(p.x, p.y, 44.0 + 6.0 * (self.t * 4.0).sin(), alpha(rgb_(0xffe9a8), 0.75)); } g.fx_egg(p.x, p.y, 15.0, lac, mix(rc, hex("#f6efd8"), 0.6), rc, 0.0, sd);
        }
        if self.cur != "ap" { self.mon_sau(); }
        // cá
        let mut order: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.sap.is_none() && self.hien_ca(&self.st.fish[i])).collect(); let he = self.chu_e();
        order.sort_by(|a, b| self.st.fish[*a].size().partial_cmp(&self.st.fish[*b].size()).unwrap());
        let mut nhan: Vec<(f32, f32, &str)> = vec![];
        // hào quang cộng sáng: con nào đang chen giữa đám đông thì hạ bớt, không thì cả đám cháy trắng
        let cho: Vec<(Vec2, f32)> = order.iter().map(|&i| (self.fish_pos(&self.st.fish[i]), self.fsize(&self.st.fish[i]))).collect();
        for (j, &i) in order.iter().enumerate() { let f = &self.st.fish[i]; if self.kp.as_ref().map_or(false, |k| k.id == f.id) || self.no.as_ref().map_or(false, |k| k.id == f.id) { continue; } let face = self.mot.get(&f.id).map_or(f.face, |m| m.f); let gan = cho.iter().enumerate().filter(|(q, c)| *q != j && (c.0.x - cho[j].0.x).abs() < cho[j].1 * 1.8).count(); g.bong_ca(cho[j].0, cho[j].1, face, f.ph, tank, i as f32, dem, 1.0 / (1.0 + 0.45 * gan as f32)); }
        for (thu, &i) in order.iter().enumerate() {
            let f = &self.st.fish[i];
            let mut p = self.fish_pos(f); if let Some(m) = self.mon.as_ref().filter(|m| m.tk == self.cur) { p += m.lech(&f.id, p, tank); }
            let hz = if f.id == self.chu || self.play.as_ref().map_or(false, |p| p.0 == f.id) { 0.0 } else { he }; let s = self.fsize(f) * (1.0 - 0.65 * hz);
            if self.kp.as_ref().map_or(false, |k| k.id == f.id) || self.no.as_ref().map_or(false, |k| k.id == f.id) { continue; }
            let mo = self.mot.get(&f.id); let fx = g.fx.is_some();
            let (face, tilt) = match mo { Some(m) if fx => (m.f, m.tl * m.f), _ => (f.face, (f.vy.atan2(f.vx.abs().max(1.0))).clamp(-0.45, 0.45) * f.face) };
            let n = f.rk(); let chen: f32 = cho.iter().enumerate().filter(|(j, _)| *j != thu).map(|(_, q)| (1.0 - q.0.distance(p) / ((q.1 + s) * 2.4)).max(0.0)).sum(); let sg = (1.0 - hz) / (1.0 + 0.28 * chen);
            if fx {
                let rc = alpha(rk_color(n), sg);
                                if n >= 3 { if let Some(m) = mo { let v: Vec<Vec2> = std::iter::once(p).chain(m.tr.iter().copied()).collect(); g.fx_trail(&v, s * 0.42, rc, alpha(mix(rc, WHITE, 0.6), sg)); } }
                if n >= 2 { g.fx_aura(p.x, p.y, s * (1.75 + 0.09 * n as f32), alpha(rc, if n >= 3 { 0.20 } else { 0.30 } * sg), mix(rk_color(n), WHITE, 0.35 * sg), n, i as f32 * 3.1); }
                            }
            if n >= 2 && !fx { let rc = rk_color(n); g.circ(p.x, p.y, s * 1.7 + (self.t * 2.0 + i as f32).sin() * 3.0, alpha(rc, 0.05 + 0.02 * n as f32)); }
            if n > 3 && !fx { for j in 0..3 { let a = self.t * 1.5 + j as f32 * 2.1 + i as f32; g.circ(p.x + a.cos() * s * 1.2, p.y + a.sin() * s * 0.7, 1.6, Color::new(1.0, 0.93, 0.6, 0.7)); } }
            // hào quang huyết mạch (từ cấp 5) và dị biến
            if let Some(h) = &f.hm { if h.l >= 5 { if let Some(d) = hx(&h.k) { let c = hex(vs(&d[3])); if fx { g.fx_circle(p.x, p.y + s * 0.95, s * 1.35, 0.26, alpha(c, 0.75 * sg)); } else { g.ring(p.x, p.y, s * 1.35 + (self.t * 2.0).sin() * 2.0, 1.5, alpha(c, 0.45)); } } } }
            if let Some(u) = &f.mu { if let Some(m) = mu_def(&u.k) {
                let tt = vi(&m[1]) as usize; let c = hex(vs(&m[2]));
                let n = (2 + tt).clamp(4, 12);
                for j in 0..n { let a = -self.t * 0.8 + j as f32 * 6.283 / n as f32; if fx { g.fx_star(p.x + a.cos() * s * 1.3, p.y + a.sin() * s * 0.8, 6.0 + 2.0 * (self.t * 3.0 + j as f32).sin(), alpha(c, 0.9 * sg.max(0.4))); } else { g.circ(p.x + a.cos() * s * 1.25, p.y + a.sin() * s * 0.8, 1.8, alpha(c, 0.8)); } }
            } }
            if f.hl == 1 { g.ring(p.x, p.y, s * 1.6, 2.0, Color::new(1.0, 0.85, 0.54, 0.5)); } else if f.hl > 1 { g.fx_circle(p.x, p.y, s * 1.9, 0.9, Color::new(1.0, 0.84, 0.45, 0.55 * sg)); for j in 0..5 { let a = self.t * 0.8 + j as f32 * 1.2566; g.lan(true, p.x + a.cos() * s * 1.7, p.y + a.sin() * s * 0.75, s * 0.014, a.sin() * 0.4, 0.0, 0.95); } }
            g.mac_sau(&f.o, p.x, p.y, s, face, tilt, self.t, i as f32);
            if fx && !g.lq { g.vet_nuoc(p, s, face, mo.map(|m| &m.tr), tank, self.t, i as f32, dem, order.len()); }
            let mut lk = look(f); let dim = if f.ill.is_empty() && f.hg >= 5.0 { 1.0 } else { 0.72 } * (1.0 - hz); lk.mac.nhe = !(f.id == self.chu && he > 0.3); let lk = lk;
            let ngd = !f.hh.is_empty() && f.ng == 0; let cao = if ngd { nguoi::DINH * 0.86 } else { 1.05 };
            if ngd { g.nguoi(&f.k, &lk, &nguoi::dang(f), p.x, p.y, s * 0.86, face, f.ph, tilt * face.signum(), dim, 0.0); } else { g.fish(&f.k, &lk, p.x, p.y, s, face, f.ph, tilt, dim); }
            g.mac_truoc(f, &lk, p.x, p.y, s, face, f.ph, tilt, self.t);
            let tag = if !f.ill.is_empty() { "nd_benh" } else if f.hg < 25.0 { "nd_no" } else if f.full9() && f.cg < CG_MAX { if self.st.vk_du(i) { "u_set" } else { loaikiep::VK_BT[loaikiep::loai(f)] } } else if f.zz > 0.0 { "Zzz" } else { "" };
            if !tag.is_empty() && hz < 0.5 { nhan.push((p.x, p.y - s * cao - 16.0 + (self.t * 2.4 + i as f32).sin() * 1.6, tag)); }
            if f.ex > 0.0 { let a = f.ex.min(1.0); g.bt("nd_than", p.x + (self.t * 3.0).sin() * 2.0, p.y - s * (cao + 0.05) - (1.5 - f.ex.min(1.5)) * 18.0, 19.0, a, 0.0); }
        }
        // cả bể cùng đói hoặc cùng chờ độ kiếp thì chỉ nhắc vài con, số còn lại đã có ở nút Cho ăn và trang Đệ tử
        let (mut doi, mut set) = (0, 0); nhan.retain(|n| match n.2 { "nd_no" => { doi += 1; doi <= 4 } "u_set" => { set += 1; set <= 5 } v if v.starts_with("vk") => { set += 1; set <= 5 } _ => true });
        for &(x, y, t) in &nhan { if t == "Zzz" { let q = (self.t * 0.6 + x * 0.01).fract(); for j in 0..3 { let k = (q + j as f32 / 3.0).fract(); g.text_c("z", x + 4.0 + k * 11.0, y + 8.0 - k * 16.0, 9.0 + k * 5.0, alpha(rgb_(0xcfe8f0), (k * 3.14).sin())); } } else { g.hop(x - 14.0, y - 14.0, 28.0, 28.0, da::VIEN, alpha(if t == "u_set" { rgb_(0x8a6a2a) } else { rgb_(0x27444b) }, 0.92), alpha(rgb_(0x0f1f23), 0.92)); g.bt(t, x, y, 23.0, 1.0, 0.0); } }
        g.nen_truoc(tank.x, tank.y, tank.w, tank.h, self.t, &self.st.bg, dem, rang);
        for b in &self.bubs { g.ring(b.x, b.y, b.r * 0.8, 0.9, Color::new(0.85, 1.0, 1.0, 0.4)); }
        // trợ thủ, thủy quái
        if self.cur != "ap" {
            for (j, p) in PT.iter().enumerate() { if self.st.pet(p.0) { let px = self.pet_x[j].clamp(20.0, tank.w - 20.0); let py = if p.0 == "muc" { tank.y + tank.h * 0.3 + (self.t * 1.3 + j as f32).sin() * 12.0 } else { tank.y + tank.h * 0.9 }; g.bt_xoay(&format!("pt_{}", p.0), px, py - 6.0 + (self.t * 2.2 + j as f32).sin() * 1.5, 48.0, 1.0, (self.t * 2.6 + j as f32).sin() * 0.05, if (self.t * 0.3 + j as f32).sin() > 0.0 { 1.0 } else { -1.0 }); } }
            self.mon_truoc();
        }
        // quả cầu linh khí, hạt sáng, trò chơi
        for o in &self.orbs {
            let k = if o.2 { 0.66 } else { 0.44 } * (1.0 + (self.t * 3.0 + o.3).sin() * 0.05); g.fx_star(o.0, o.1, 60.0 * k, alpha(if o.2 { hex("#ffd98a") } else { hex("#9fe4ff") }, 0.55 + 0.2 * (self.t * 4.0 + o.3).sin())); g.bt(if o.2 { "f_kho" } else { "u_sao" }, o.0, o.1, 46.0 * k, 1.0, 0.0); g.tranh("bong", o.0, o.1, k, 0.0, 1.0, WHITE);
        }
        for &(px, t, c) in &self.pillars { let a = (t / 1.6).min(1.0); let w = 34.0 * (1.0 + (1.0 - a) * 0.6); g.rect(px - w / 2.0, tank.y, w, tank.h, alpha(c, 0.18 * a)); g.rect(px - w / 6.0, tank.y, w / 3.0, tank.h, alpha(WHITE, 0.25 * a)); }
        for &(rx, ry, t, c) in &self.rings { let q = 1.0 - t / 1.4; g.ring(rx, ry, 10.0 + q * 160.0, 3.0 * (1.0 - q) + 0.5, alpha(c, (1.0 - q).max(0.0))); }
        for p in &self.parts { if g.fx.is_some() { g.fx_star(p.x, p.y, p.r * 3.4, alpha(p.c, (p.t * 2.5).min(1.0))); } else { g.circ(p.x, p.y, p.r, alpha(p.c, (p.t * 2.5).min(1.0))); } }
        if let Some(pl) = &self.play { let c = pl.3; if pl.1 == 0 { g.fx_star(c.x, c.y, 58.0, Color::new(1.0, 1.0, 1.0, 0.35)); g.bt_xoay("ac_ball", c.x, c.y, 52.0, 1.0, c.x * 0.05, 1.0); } else { g.fx_star(c.x, c.y, 120.0 + 12.0 * (self.t * 5.0).sin(), Color::new(1.0, 0.95, 0.6, 0.8)); g.bt_xoay("ac_light", c.x, c.y, 50.0, 1.0, self.t * 0.8, 1.0); } }
        if self.sap.is_none() { if !self.don() { self.the_ho(); } }
        self.kp_draw();
        let g = &self.g;
        for p in &self.pops { let w = g.tw(&p.s, 14.0); g.text(&p.s, p.x - w / 2.0, p.y, 14.0, alpha(p.c, p.t.min(1.0))); }
        let before = self.panel.clone();
        let under = if self.panel != Panel::None { (self.inp.click.take(), std::mem::replace(&mut self.inp.down, false)) } else { (None, self.inp.down) };
        if self.panel != Panel::None { BTNS.with(|b| b.borrow_mut().clear()); }
        let bam = if self.sap.is_some() { (self.inp.click.take(), std::mem::replace(&mut self.inp.down, false)) } else { (None, false) };
        self.man_tren();
        self.doi_thanh(); self.toolbar();
        if self.sap.is_some() { BTNS.with(|b| b.borrow_mut().clear()); self.inp.click = bam.0; self.inp.down = bam.1; self.sap_ve(); return; }
        if before != Panel::None { BTNS.with(|b| b.borrow_mut().clear()); FIRED.with(|f| f.borrow_mut().clear()); self.inp.click = under.0; self.inp.down = under.1; }
        self.hop_tin();
        if before == Panel::None && self.panel != Panel::None { self.inp.click = None; }
        if self.panel == Panel::None && self.bt.is_some() { self.bt = None; }
        if is_eg(&self.panel) { self.g.rect(0.0, 0.0, self.g.lw, self.g.lh, Color::new(0.0, 0.0, 0.0, 0.55)); if self.panel != Panel::Fight && self.bt.as_ref().map_or(false, |b| b.end > 0) { self.bt = None; } }
    }
    /// thông báo: vẽ sau cùng để không bị bảng che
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
            Panel::Fight => match self.bt.as_ref() { Some(b) => if let Some(i) = b.bc { format!("Bí cảnh {}", MP[i].n) } else if b.tg.is_some() { "Boss thế giới".into() } else if b.nb.is_some() { "Tâm ma".into() } else if let Some(i) = b.tb { format!("{} {}", if self.st.nhat() { "Thủ ngôi:" } else { "Khiêu chiến" }, tongbang::TONG[i].n) } else if let Some(i) = b.mb { MP[i].boss.into() } else if let Some(j) = b.vd { format!("{}{}", if self.st.wd[j].s >= 5 && b.end == 0 { "Luận võ: " } else { "" }, muoico::VD[j].chu) } else { match b.ai { Some((c, s)) => format!("Ải {}, cửa {}", cg_name(c), s + 1), None => format!("Tháp tầng {}", b.n) } }, None => String::new() },
            Panel::Rank => "Bảng chiến lực".into(),
            Panel::Bag => "Kho pháp bảo".into(),
            Panel::Mine => "Khoáng mạch".into(),
            Panel::Garden => "Dược viên".into(),
            Panel::Alchemy => "Đan phòng".into(),
            Panel::Furnace => self.lo.as_ref().map_or("Luyện đan".into(), |l| format!("Luyện {}", rcp_name(l.i, l.t))),
            Panel::Pass => "Vượt ải".into(), Panel::Doi => "Xếp trận".into(), Panel::Dt => "Hộ Tông Đại Trận".into(),
            Panel::Trade => "Thương hội".into(),
            Panel::Bank => "Tiền trang".into(),
            Panel::Quest => "Nhiệm vụ".into(),
            Panel::Hunt => "Lịch luyện".into(),
            Panel::Cau(_) => "Linh Tuyền chiêu mộ".into(),
            Panel::Luu => "Sao lưu và mã quà".into(),
            Panel::Don => "Thỉnh cầu các tông môn".into(),
            Panel::Dua => "Đua cá".into(),
            Panel::Xa => "Thám hiểm".into(),
            Panel::Den => "Linh Noãn Đài".into(),
            Panel::Ng => "Nghiên cứu".into(),
            Panel::Ban => "Trợ thủ".into(),
            Panel::Nen => "Nền bể".into(),
            Panel::Event => "Sự kiện".into(),
            Panel::Bubble => "Vớt bong bóng báu".into(),
            Panel::Dex => "Đồ giám".into(),
            Panel::Ptb => "Phi Thăng Bảng".into(), Panel::Gioi => "Thế giới".into(), Panel::Tb => "Vạn Tông Bảng".into(), Panel::Ht => "Hành trình".into(), Panel::Tg => "Boss thế giới".into(), Panel::Bc => "Bí cảnh".into(), Panel::Bd => self.st.bi.as_ref().map_or("Bí cảnh".into(), |b| MP[b.i].n.into()),
            Panel::Realms => "Cảnh giới".into(),
            Panel::Tui(_) => "Túi đồ".into(),
            Panel::DeBa => if self.st.db.is_some() { "Đế Bá".into() } else { "Đế Bá thức tỉnh".into() },
            Panel::Army(_) => "Thủy quân".into(),
            Panel::Worlds => "Chinh phạt vị diện".into(),
            Panel::War => self.war.as_ref().map_or("Chinh phạt".into(), |w| format!("{}{}", WD[w.i].0, if w.sw { String::new() } else { format!(", thủy trại {}", w.s + 1) })),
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
    fn do_breed(&mut self, ia: usize, ib: usize, c: f64) {
            let (na, nb) = (self.st.fish[ia].n.clone(), self.st.fish[ib].n.clone()); let (ok, tw) = self.st.ket(ia, ib, c);
            self.bmsg = if ok { if tw { "Sinh đôi! Được 2 viên linh noãn.".into() } else { "Kết đạo lữ thành công, đã có linh noãn. Linh noãn nở sau 60 giây.".into() } } else { format!("{} và {} kết đạo lữ thất bại, nghỉ một lúc rồi thử lại.", na, nb) };
            self.pick.clear(); self.st.save(); self.scroll = 0.0;
    }







    // ---------------- hoạt động ----------------
    fn act_items(&self) -> Vec<(&'static str, Vec<(&'static str, Panel)>)> { act_all() }
    /// trạng thái nhỏ dưới tên ô (có quà, đã đầy…)
    fn act_badge(&self, n: &str) -> String {
        match n {
            "Thành tựu" => { let c = self.st.claims_ach(); if c > 0 { format!("{} quà chưa nhận", c) } else { String::new() } }
            "Nhiệm vụ" => { let c = self.st.claims() - self.st.claims_ach(); if c > 0 { format!("{} quà chưa nhận", c) } else { String::new() } }
            "Đào khoáng" => { let (v, _) = self.st.mo_now(); if v >= RT[self.st.mo.t] * 60.0 { "Có khoáng để thu".into() } else { String::new() } }
            "Chinh phạt" => { if self.st.team_a().is_empty() { String::new() } else if let Some(j) = self.st.cv_ke() { if self.st.cp_doi() >= self.st.cv_can(j) { format!("Đủ sức hạ {}", muoico::VD[j].chu) } else { String::new() } } else { String::new() } }
            "Phi Thăng Bảng" => if self.st.pt_ngay() >= 1.0 { "Tiên tổ gửi quà về".into() } else { String::new() },
            "Dược viên" => { let n = self.st.vuon.iter().filter(|p| p.t.is_some() && p.e <= now_ms()).count(); if n > 0 { format!("{} ô chín", n) } else { String::new() } }
            "Vạn Tông Bảng" => { let t = self.st.team_a(); if t.is_empty() { String::new() } else if self.st.nhat() { let n = self.st.thu_con(); if n > 0 { format!("Còn {} lượt thủ ngôi", n) } else { String::new() } } else if self.st.cp_doi() >= self.st.can_tb() * 0.95 { format!("Lên được hạng {}", tongbang::hang_chu(tongbang::TONG[self.st.tb as usize].h)) } else { String::new() } }
            "Thám hiểm" => { let n = self.st.fish.iter().filter(|f| f.tk == "xa" && f.back <= now_ms()).count(); if n > 0 { format!("{} con đã về", n) } else { String::new() } }
            "Sao lưu, mã quà" => if self.st.adm > 0 { "Quản trị".into() } else { String::new() },
            "Nhật ký lỗi" => String::new(),
            "Nhạc nền" => if self.st.nhac > 0 { "Đang tắt".into() } else { "Đang bật".into() },
            "Rung máy" => if self.st.rung0 > 0 { "Đang tắt".into() } else { "Đang bật".into() },
            "Chớp sáng" => if self.st.chop > 0 { "Đã giảm".into() } else { "Bình thường".into() },
            "Âm thanh" => if self.st.mute > 0 { "Đang tắt".into() } else { "Đang bật".into() },
            "Bí cảnh" => { if self.st.bi.is_some() { "Đang đi dở".into() } else { let n = self.st.bi_con(); if n > 0 { format!("Còn {} lượt", n) } else { String::new() } } }
            "Boss thế giới" => { let n = self.st.tg_cho(); if n > 0 { format!("{} rương chưa mở", n) } else if self.st.tg_con() > 0 && self.st.tg_mat() < 1.0 { format!("Còn {} lượt", self.st.tg_con()) } else { String::new() } }
            "Lịch luyện" => { let n = self.st.hunters(); if n > 0 { format!("{} con đang đánh", n) } else { String::new() } }
            "Sự kiện" => { let l = self.st.evd.n; if self.st.evd.d != crate::extras::today() || l < 5 { "Còn lượt vớt".into() } else { String::new() } }
            _ => String::new(),
        }
    }
    fn start_fight(&mut self) {
        self.st.cho_doi_an(); let team = self.st.team_fish();
        if team.is_empty() { return; }
        for &i in &team { let f = &mut self.st.fish[i]; f.hg = (f.hg - 4.0).max(10.0); }
        let fs: Vec<Fish> = team.iter().map(|&i| self.st.fish[i].clone()).collect();
        nhatky::tin(format!("Vào trận tháp tầng {}", self.st.th + 1)); let mut b = Battle::new(self.st.th + 1, fs); b.cpd = sosuc::can_thap(self.st.th + 1); self.bt = Some(b);
        self.open(Panel::Fight);
    }
    fn fight_end(&mut self) {
        let Some(b) = self.bt.as_mut() else { return };
        b.done = true;
        let n = b.n; let win = b.end == 1; nhatky::tin(format!("Hết trận: {} sau {:.0} giây", if win { "thắng" } else { "thua" }, b.t));
        sfx(if win { "win" } else { "lose" });
        if b.bc.is_some() { let m = self.bd_xong(win); self.bt.as_mut().unwrap().result = m; self.st.save(); return; }
        if let Some(i) = b.tb {
            let cu = self.st.hang(); let nhat = self.st.nhat(); let s = &tongbang::TONG[i]; let msg = if win { let m = self.st.tb_thang(); self.tb_dem = (1.4, cu); if nhat { format!("Giữ được ngôi đầu! {} lui bước. Được {}.", s.n, m) } else { format!("{}: “{}” Lên hạng {}! Được {}.", s.chu, s.s, tongbang::hang_chu(self.st.hang()), m) } } else if nhat { "Suýt mất ngôi. Dưỡng sức rồi đón lượt khác, ghế vẫn là của bạn.".into() } else { format!("Chưa thắng nổi {}. {}", s.n, tongbang::DT[s.t].1) };
            self.bt.as_mut().unwrap().result = msg; self.st.save(); return;
        }
        if let Some(dmg) = b.tg {
            let ids: Vec<String> = b.u.iter().filter(|u| !u.foe).map(|u| u.f.id.clone()).collect(); let (mx, hp) = b.u.iter().find(|u| u.foe && u.boss).map_or((1.0, 0.0), |u| (u.max, u.hp.max(0.0))); let dmg = dmg.max(mx * (1.0 - self.st.tg_mat()) - hp); let p = self.st.tg_xong(dmg, mx, &ids); let con = 100.0 * (1.0 - self.st.tg_mat()); let r = self.st.tg_cho();
            let msg = format!("{} {}{}", if con <= 0.0 { "Boss thế giới đã gục!".to_string() } else { format!("Gây {} sát thương, đánh mất {:.0}% máu, nó còn {:.0}%.", fmt_num(dmg), p, con) }, if r > 0 { format!("Có {} rương chờ nhận.", r) } else { String::new() }, "").trim().to_string(); self.bt.as_mut().unwrap().result = msg; self.st.save(); return;
        }
        if let Some(j) = b.vd { let msg = self.vd_het(j, win); self.bt.as_mut().unwrap().result = msg; if win { sfx("rare"); } self.st.save(); return; }
        if let Some(id) = b.nb.clone() { let msg = match self.st.find(&id) { Some(i) => if win { self.st.rebirth(i) } else { self.st.nb_thua(i) }, None => String::new() }; if win { sfx("rare"); } self.bt.as_mut().unwrap().result = msg; self.st.save(); return; }
        if let Some(i) = b.mb {
            let ids: Vec<String> = b.u.iter().filter(|u| !u.foe).map(|u| u.f.id.clone()).collect();
            let msg = if win { let m = self.st.mb_loot(i, &ids); let moi = self.st.ch_thang(i); format!("Hạ được {}! Nhận {}.{}", MP[i].boss, m, if moi { " Vảy đen trên mình nó đang nứt ra." } else { "" }) } else { let con = b.u.iter().find(|u| u.foe && u.boss).map_or(1.0, |u| (u.hp / u.max).max(0.01)); self.st.trum_thua(i, con); let bot = if self.st.ch as usize == i { self.st.vet() } else { 0.0 }; if self.st.ch as usize == i { self.st.st.insert("thuach".into(), (i + 1) as f64); } let q = crate::chuong::CH[i].l.first().map_or("", |l| l.mo_ta().3); format!("Thua rồi, nó còn {:.0}% máu.{} {}. Rèn pháp bảo, lên cấp thêm rồi quay lại.", con * 100.0, if bot > 0.0 { format!(" Nó cũng bị thương, lần sau yếu đi {:.0}% máu.", bot * 100.0) } else { String::new() }, q) };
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
                let mut e = mk_eq(rr); e.i = macroquad::rand::gen_range(0, 3);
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
    fn hscene(&mut self, i: usize, x: f32, y: f32, w: f32) -> f32 {
        let k = w / 680.0; let h = 380.0 * k; let dt = get_frame_time().min(0.1) as f64;
        if self.hsc.as_ref().map_or(true, |s| s.i != i) { self.hsc = Some(HScene { i, mons: vec![], fx: vec![], v: vec![], h: Default::default(), t: 0.0 }); }
        let hs: Vec<Fish> = self.st.fish.iter().filter(|f| f.tk == "map" && f.mp as usize == i).take(5).cloned().collect();
        let g = &self.g;
        let tt = m_t(i); self.nen_dat(i, x, y, w, h * 0.78, y + h * 0.70); vfx::san(g, x, y, w, h, self.t, mix(rk_color(tt), hex("#4ad0c8"), 0.4), phong::dat(phong::VUNG + i));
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
                    s.v.push(vfx::Vfx { k: vfx::Vk::Hit, el: vfx::el_i(&f.le), a: vec2(200.0, if n == 1 { 190.0 } else { 80.0 + j as f32 * 240.0 / (n as f32 - 1.0).max(1.0) }), b: vec2(mo.x, mo.y), t: -0.18, d: 0.45, big: false, sd: r() as f32 * 40.0, pow: 1.1, nhe: false });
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
    fn start_boss(&mut self, i: usize) {
        self.st.cho_doi_an(); let team = self.st.team_a(); if team.is_empty() { return; }
        let (h, a) = self.trum_he(i); for &j in &team { let f = &mut self.st.fish[j]; f.hg = (f.hg - 4.0).max(10.0); }
        let fs: Vec<Fish> = team.iter().map(|&j| self.st.fish[j].clone()).collect(); nhatky::tin(format!("Vào trận boss {}, sức x{:.1}/{:.1}", MP[i].boss, h, a));
        let mut b = tran_trum(i, fs, self.st.trum_thuong(i)); suc::nhan(&mut b, h, a); b.quan = self.st.quan(); b.tto = self.st.tt_moi(); b.cpd = sosuc::can_boss(i, (h, a), self.st.trum_thuong(i), self.st.cp_doi()); if h * a > 2.0 { b.ban = Some(("Dốc toàn lực".into(), hex("#ff8a6a"), 1.8, String::new())); } self.bt = Some(b); self.open(Panel::Fight);
    }
    fn start_ai(&mut self, c: u32, s: u32) {
        self.st.cho_doi_an(); let team = self.st.team_a(); if team.is_empty() { return; }
        for &i in &team { let f = &mut self.st.fish[i]; f.hg = (f.hg - 4.0).max(10.0); }
        let fs: Vec<Fish> = team.iter().map(|&i| self.st.fish[i].clone()).collect();
        nhatky::tin(format!("Vào trận ải {} khu {}", c, s)); let mut b = Battle::new_ai(c, s, fs); b.cpd = sosuc::can_ai(c, s); self.bt = Some(b);
        self.open(Panel::Fight);
    }


    fn ask_open(&mut self, k: AskK, title: String, text: String) { self.ask = Some(Ask { k, title, text, opened: false }); }
    fn burst(&mut self, x: f32, y: f32, c: Color, n: usize, sp: f32) { for _ in 0..n { let a = r() as f32 * 6.283; let v = sp * (0.3 + r() as f32 * 0.7); self.parts.push(Part { x, y, vx: a.cos() * v, vy: a.sin() * v, t: 0.5 + r() as f32 * 0.6, r: 1.4 + r() as f32 * 2.4, c }); } }
    fn orb_hit(&mut self, oi: usize) {
        let o = self.orbs.remove(oi); sfx(if o.2 { "rare" } else { "magic" });
        if !o.2 {
            for f in self.st.fish.iter_mut() { if !away(f) && (self.st.mh == 0 || State::home(f) == self.cur) && !f.full9() { let v = need_x(f.lv) * (0.015 + r() * 0.015); State::add_exp(f, v); } }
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
                let k = game::MOI[self.st.fish[fi].tier().min(6)];
                if t == self.cur && self.st.mh > 0 { if self.food.len() < 3 { self.food.push(Pellet { x: tank.w * (0.2 + r() as f32 * 0.6), y: tank.y + 8.0, k: k.into(), t: 0.0, floor: false }); } }
                else { let f = &mut self.st.fish[fi]; f.hg = (f.hg + 25.0).min(100.0); self.st.st_add("fed", 1.0); }
            }
        }
        for (j, p) in PT.iter().enumerate() {
            if !self.st.pet(p.0) { continue; }
            let tx = if p.0 == "muc" { self.mon.as_ref().filter(|m| m.tk == self.cur).map(|m| m.giua(tank).x - m.d * 90.0) } else { None }.unwrap_or(tank.w * (0.5 + 0.42 * (self.t * 0.05 + j as f32 * 1.7).sin()));
            let v = if p.0 == "muc" && self.mon.is_some() { 90.0 } else { 18.0 };
            if (tx - self.pet_x[j]).abs() > 3.0 { self.pet_x[j] += (tx - self.pet_x[j]).signum() * v * dt; }
            self.pet_t[j] += dt;
            match p.0 {
                "rua" if self.pet_t[j] > 40.0 => { self.pet_t[j] = 0.0;
                    if let Some(f) = self.st.fish.iter_mut().find(|f| !f.ill.is_empty()) { f.ill.clear(); self.st.st_add("cure", 1.0); }
                    else if let Some(f) = self.st.fish.iter_mut().filter(|f| !away(f)).min_by(|a, b| a.hg.partial_cmp(&b.hg).unwrap()) { if f.hg < 70.0 { f.hg += 30.0; } } }
                "cua" if self.pet_t[j] > 600.0 => { self.pet_t[j] = 0.0; self.st.ngoc += 1.0; self.say("Cua Thợ Ngọc đào được 1 ngọc"); }
                "muc" if self.mon.is_some() && self.pet_t[j] > 1.0 => { self.pet_t[j] = 0.0; if let Some(m) = self.mon.as_mut() { for _ in 0..2 { m.vo(); } } }
                _ => {}
            }
        }
        if self.mon.is_none() {
            self.mon_t -= dt;
            // chỉ vào lúc người chơi đang nhìn bể, không chen ngang bảng, trận đấu hay cảnh lớn
            if self.mon_t < 0.0 { let ranh = self.panel == Panel::None && self.bt.is_none() && self.kp.is_none() && self.no.is_none() && self.man.is_none() && self.ask.is_none() && self.unl.is_empty() && self.st.tut.map_or(true, |t| t >= crate::muc::SO_BUOC); if !ranh { self.mon_t = 4.0; return; }
                self.mon_t = 260.0 + r() as f32 * 160.0; let t = if self.cur == "lon" { "lon" } else { "chinh" };
                if self.st.fish.iter().filter(|f| !away(f) && (self.don() || State::home(f) == t)).count() > 1 && self.play.is_none() { if self.cur != t { self.cur = t.into(); self.food.clear(); } self.mon_vao(t); } }
            return;
        }
        if self.kp.is_some() || self.no.is_some() || self.man.is_some() || self.panel != Panel::None { return; } // đang mở bảng hoặc diễn cảnh lớn thì thuỷ quái đứng yên
        self.mon_buoc(dt);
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
            let fid = f.id.clone(); let n = f.n.clone(); if self.st.mh > 0 { self.cur = State::home(f).to_string(); }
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





}

fn mmss(ms: f64) -> String { let s = (ms / 1000.0).ceil().max(0.0) as u64; if s >= 60 { format!("{}:{:02}", s / 60, s % 60) } else { format!("{} giây", s) } }

fn conf() -> Conf {
    Conf { window_title: "Đệ Nhất Ngư Tông".into(), window_width: std::env::var("NGU_W").ok().and_then(|v| v.parse().ok()).unwrap_or(420), window_height: std::env::var("NGU_H").ok().and_then(|v| v.parse().ok()).unwrap_or(860), high_dpi: true, sample_count: if cfg!(target_os = "android") { 1 } else { 4 }, ..Default::default() }
}

/// mọi tính năng, xếp theo nhóm
fn act_all() -> Vec<(&'static str, Vec<(&'static str, Panel)>)> {
    vec![
        ("Nhiệm vụ và kỳ ngộ", vec![("Nhiệm vụ", Panel::Quest), ("Thành tựu", Panel::Ach), ("Thỉnh cầu", Panel::Don), ("Linh Tuyền", Panel::Cau(0)), ("Thám hiểm", Panel::Xa), ("Sự kiện", Panel::Event), ("Linh Noãn Đài", Panel::Den), ("Đua cá", Panel::Dua)]),
        ("Tài nguyên", vec![("Đào khoáng", Panel::Mine), ("Dược viên", Panel::Garden), ("Đan phòng", Panel::Alchemy), ("Thương hội", Panel::Trade), ("Hộ Tông Đại Trận", Panel::Dt), ("Tiền trang", Panel::Bank), ("Khu chợ", Panel::Market(0)), ("Túi đồ", Panel::Tui(0)), ("Vòng quay", Panel::Wheel)]),
        ("Tu luyện và chiến đấu", vec![("Xếp trận", Panel::Doi), ("Vạn Tông Bảng", Panel::Tb), ("Boss thế giới", Panel::Tg), ("Bí cảnh", Panel::Bc), ("Lịch luyện", Panel::Hunt), ("Vượt ải", Panel::Pass), ("Thí Luyện Tháp", Panel::Tower), ("Cảnh giới", Panel::Realms), ("Động phủ", Panel::DongPhu), ("Nghiên cứu", Panel::Ng), ("Bảng chiến lực", Panel::Rank)]),
        ("Đế Bá nghiệp", vec![("Đế Bá", Panel::DeBa), ("Thủy quân", Panel::Army(0)), ("Chinh phạt", Panel::Worlds), ("Kỳ ngộ", Panel::Tde)]),
        ("Sưu tầm", vec![("Phi Thăng Bảng", Panel::Ptb), ("Đồ giám", Panel::Dex), ("Trợ thủ", Panel::Ban), ("Nền bể", Panel::Nen)]),
        ("Khác", vec![("Sao lưu, mã quà", Panel::Luu), ("Hướng dẫn", Panel::Help), ("Nhật ký lỗi", Panel::Log), ("Âm thanh", Panel::Act), ("Nhạc nền", Panel::Act), ("Rung máy", Panel::Act), ("Chớp sáng", Panel::Act)]),
    ]
}
/// tính năng mở khóa theo cảnh giới (như bản web)
/// màu theo giới của cảnh giới
fn gcol(c: u32) -> Color { hex(if c > 42 { "#ffe9b0" } else if c > 33 { "#d8b8ff" } else if c > 18 { "#a8d4ff" } else { "#e6e2d2" }) }
/// cảnh giới mở từng tính năng, rải theo chương để người mới không ngợp
fn unl_of(n: &str) -> Option<u32> {
    match n { "Lịch luyện" | "Vượt ải" | "Cảnh giới" | "Linh Tuyền" => Some(1), "Đan phòng" | "Thương hội" | "Vạn Tông Bảng" | "Vòng quay" | "Bí cảnh" => Some(2), "Thí Luyện Tháp" | "Bảng chiến lực" | "Thỉnh cầu" | "Hộ Tông Đại Trận" => Some(3), "Động phủ" | "Thám hiểm" | "Linh Noãn Đài" => Some(4), "Sự kiện" | "Trợ thủ" | "Đua cá" | "Nền bể" => Some(5),
        "Đế Bá" | "Thủy quân" | "Chinh phạt" => Some(6), "Nghiên cứu" | "Kỳ ngộ" => Some(7), "Boss thế giới" => Some(8), "Tiền trang" => Some(12), "Phi Thăng Bảng" => Some(10), _ => None }
}
impl State {
    /// tính năng còn khóa thì trả về cảnh giới cần đạt; đã từng mở thì không khóa lại
    fn khoa(&self, n: &str) -> Option<u32> { unl_of(n).filter(|&c| self.adm == 0 && self.max_cg() < c && !self.unk.iter().any(|x| x == n)) }
}
/// vẽ thu nhỏ (hoặc phóng) quanh điểm (x, y)
fn thu_nho(g: &Gfx, x: f32, y: f32, z: f32, f: impl FnOnce()) { let o = vec2(x * g.s, y * g.s); let m = Mat4::from_translation(o.extend(0.0)) * Mat4::from_scale(vec3(z, z, 1.0)) * Mat4::from_translation((-o).extend(0.0)); unsafe { get_internal_gl().quad_gl.push_model_matrix(m); } f(); unsafe { get_internal_gl().quad_gl.pop_model_matrix(); } }
#[macroquad::main(conf)]
async fn main() {
    let dung = std::env::var("NGU_DUNG").is_ok(); if dung { macroquad::time::dat_khung_gia(1); } /* ảnh thử đứng giờ: chạy mấy lần cũng ra đúng một ảnh */ macroquad::rand::srand(now_ms() as u64);
    simulate_mouse_with_touch(false);
    sound::init().await; nhac::init().await;
    nhatky::mo();
    let (mut st, loaded) = State::load();
    sound::set_rung(st.rung0 == 0); sound::set_on(st.mute == 0 && (std::env::var("NGU_BOT").is_err() || std::env::var("NGU_SOUND").is_ok()));
    let away = if loaded { st.away() } else { None };
    macroquad::window::gl_set_drawcall_buffer_capacity(60000, 240000); // gom được nhiều cá vào một lệnh vẽ
    let fx = fx::load(); let ng = tranh::nap(&fx); phong::cho(phong::be(&st.bg)); let mut kc = chu::Chu::new(); kc.gan(&fx);
    let mut app = App {
        g: Gfx { s: 1.0, lw: 420.0, lh: 860.0, chu: kc, fx, lq: false, ng, chop: false }, st, inp: Input::default(), panel: Panel::None,
        scroll: 0.0, food: vec![], pops: vec![], bubs: vec![], toast: (String::new(), 0.0),
        ky_ng: 0, ky_st: false, so_k: false, vung: (0.0, 0.0), hong_t: 0.0, tb_o: 0, tb_da: false, tb_mon: None, mhz: 1.0, thanh: 0.0, chu: String::new(), mon_d: vec![], dh_o: 0, dh_t: 0, dt_g: 9, ga_kq: vec![], ga_t: -9.0, nv_tab: 0, gg: 0, gv: None, pt_i: 0, vd_i: None, tb_xem: None, vk_nh: Default::default(), t: 0.0, sec: 0.0, unl: vec![], feed_t: 6.0, rings: vec![], pillars: vec![], lu: None, lu_t: 0.0, sl: Default::default(), sl_t: 0.0, race: None, xa_k: 0, mon: None, mon_t: 150.0, pet_t: [0.0; 4], pet_x: [60.0, 200.0, 260.0, 310.0], ov: vec![], legs: vec![], ask: None, db_n: DB_N[0].into(), db_p: DB_P[0].into(), egui_ok: false, cau: None, cau_msg: String::new(), bub: None, cur: "chinh".into(), orbs: vec![], orb_t: 8.0, parts: vec![], play: None, war: None, wmsg: String::new(), hs: 0, lkh: false, hsc: None, wh: Wheel::default(), save_t: 6.0, tc: None, tmac: false, lsx: 0, sap: None, tb_dem: (0.0, 0), man: None, tien: None, cau_fx: (0.0, 0.0, false), sell_confirm: None, clip: Rect::new(0.0, 0.0, 9999.0, 9999.0), back: vec![], lst: false, mot: Default::default(), fps: (0.0, 0.0), sv: Default::default(), svel: 0.0, sdrag: false, slast: String::new(), pick: vec![], itab: 0, ft: 0, bmsg: String::new(),
        upd: Upd::Idle, upd_t: 2.5, upd_manual: false, nk_p: String::new(), nk_lq: false, nk_t: 0.0, kp: None, no: None, kp_wait: 4.0, bo_lien: 0, hd_r: None, bt: None, stg: 0, ore: None, lo: None, amsg: String::new(), qua: vec![], vay_moi: false, tr_bo: false, ch_t: 0.0, dd: (String::new(), 0.0), trk: (String::new(), (1.0, 1.0)), dong: (String::new(), 1.0), bdu: Default::default(), ht_j: None, dpx: 0, leo: false, leo_t: 0.0,
    };
    app.say(away.unwrap_or_else(|| if loaded { "Chào mừng trở lại Đệ Nhất Ngư Tông.".into() } else { "Chào chưởng môn! Chạm vào bể để cho cá ăn. Bấm ? để xem cách chơi.".into() }));
    if nhatky::da_vang() { app.say("Lần trước game bị văng. Vào Tông môn, mục Khác, Nhật ký lỗi để chép gửi."); app.toast.1 = 7.0; }
    let shot: Option<String> = std::env::var("NGU_SHOT").ok(); if shot.is_some() { app.toast.1 = 0.0; } if shot.is_none() && std::env::var("NGU_BOT").is_err() { app.man = Some(dinh::Man { k: dinh::Canh::Dau, t: 0.0, ra: 0.0 }); }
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
    let mut frames = 0u32; let mut t20 = 0.0f64; let mut frames_live = 0u32; let mut nap = (0.0f32, 0u8);
    // NGU_BOT=số khung hình: tự chơi bằng cách bấm ngẫu nhiên các nút đang hiện, ghi lại lỗi
    let bot_n: u32 = std::env::var("NGU_BOT").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let tour: Vec<String> = std::env::var("NGU_BOT_TRANG").map(|v| v.split(',').map(String::from).collect()).unwrap_or_default();
    let mut bot = thu::Bot::new(std::env::var("NGU_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(1)); let mut kb = thu::Kb::moi();
    if bot_n > 0 {
        if std::env::var("NGU_RICH").is_ok() { app.st.xu = 5e6; app.st.ngoc = 5000.0; app.st.lt = vec![0.0, 5e4, 5e4, 5e4]; app.st.bn = 5000.0; app.st.evp = 5e4; app.st.ti = 900.0; for f in app.st.fish.iter_mut() { f.lv = 120 + gen_range(0, 100); f.cg = f.lv / 10; } app.st.tut = Some(99); }
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |p| { println!("BUG: PANIC {}", p); hook(p); }));
    }
    loop {
        let t_dau = macroquad::miniquad::date::now();
        let dt = get_frame_time().min(0.1);
        app.g.chop = app.st.chop > 0; app.g.update();
        // nạp chữ theo đúng cỡ màn hình; chỉ hai lần, phòng khi khung đầu máy chưa báo đúng bề rộng
        if nap.1 < 2 && nap.0 != app.g.s { nap = (app.g.s, nap.1 + 1); let t0 = get_time(); let (n, tr) = app.g.nap_chu(); nhatky::tin(format!("Nạp sẵn {} chữ (cỡ {:.2}), {} trang, {:.0} ms", n, app.g.s, tr, (get_time() - t0) * 1000.0)); }
        app.read_input(); phong::don(); app.sl_buoc();
        if app.no.is_some() { app.no_step(get_frame_time().min(0.1)); }
        if app.man.is_some() { app.man_step(get_frame_time().min(0.1)); }
        // vừa cập nhật xong: mở trang có gì mới một lần
        else if app.st.bv != APP_VERSION && app.panel == Panel::None && app.kp.is_none() && app.no.is_none() && app.st.tut.map_or(true, |t| t >= crate::muc::SO_BUOC) && std::env::var("NGU_SHOT").is_err() && std::env::var("NGU_BOT").is_err() { app.st.bv = APP_VERSION.into(); app.st.save(); app.open(Panel::Update); }
        // chuyện chương một tự mở: người mới ngay sau màn mở đầu, người cũ sau khi đóng trang có gì mới
        else if app.st.ch == 0 && app.st.chx == 0 && (app.st.dau > 0 || app.st.tut.map_or(false, |t| t > 0)) && app.panel == Panel::None && app.ask.is_none() && app.kp.is_none() && app.no.is_none() && std::env::var("NGU_SHOT").is_err() && std::env::var("NGU_BOT").is_err() { app.ke_truyen(0, 0, false); }
        if app.st.nhac == 0 && sound::is_on() { let md = if app.panel == Panel::Fight && app.bt.as_ref().map_or(false, |b| b.end == 0) || app.panel == Panel::War { 1 } else if app.kp.as_ref().map_or(false, |k| k.ph < 3 && k.m != 2) { 2 } else { 0 }; nhac::play(get_frame_time(), md); }
        let prev_btns = BTNS.with(|b| std::mem::take(&mut *b.borrow_mut())); let khuat = KHUAT.with(|b| std::mem::take(&mut *b.borrow_mut()));
        FIRED.with(|f| f.borrow_mut().clear());
        if bot_n > 0 && !tour.is_empty() && frames % 300 == 10 { // đi lần lượt các trang kê trong NGU_BOT_TRANG
            let p = tour[(frames / 300) as usize % tour.len()].clone(); app.back.clear(); app.bt = None; app.lo = None; app.bub = None; app.race = None; app.war = None; app.cau = None; println!("-- trang {}", p); app.panel = thu::trang(&mut app, &p); app.st.tut = Some(99);
        }
        if let Some(k) = kb.as_mut() { k.buoc(&mut app, &prev_btns, &khuat); } else if bot_n > 0 { bot.act(&mut app, &prev_btns, frames); }
        let asking = app.ask.is_some();
        if asking { app.inp.click = None; app.inp.down = false; app.inp.drag_dy = 0.0; }
        app.tut_chan();
        if app.panel == Panel::None && !asking { if app.sap.is_some() { app.sap_buoc(); } else { app.tank_input(); } }
        app.update(if shot.is_some() || bot_n > 0 { 1.0 / 30.0 } else { dt });
        if app.man.is_some() { clear_background(hex("#081a1e")); app.man_draw(); } else { app.render(); }
        // thử độ kiếp chạy thật: NGU_LIVE=0 thiên kiếp, 1 hóa hình, 2 phi thăng, 3 nở trứng
        if frames_live == 5 { if let Some(m) = std::env::var("NGU_LIVE").ok().and_then(|v| v.parse::<u8>().ok()) { app.st.tut = Some(99); app.st.xu = 1e9; app.st.ngoc = 1e5; { let f = &mut app.st.fish[0]; f.cg = if m == 2 { 20 } else { 6 }; f.lv = f.cg * 10 + 9; } match m { 7 => { app.itab = 1; let id = app.st.fish[0].id.clone(); app.st.fish[0].hb = 8; app.open(Panel::Info(id)); } 8 => app.open(Panel::Log), 10 => { for f in app.st.fish.iter_mut() { f.lv = 260; f.cg = 26; } app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); app.leo = true; app.st.sp2 = 1; if std::env::var("NGU_AI").is_ok() { let n = app.st.ai; app.start_ai(ai_c(n).min(45), n % 5); } else { app.start_fight(); } } 9 => { app.panel = Panel::List; let v: Vec<u8> = vec![]; nhatky::bam("Nút gây văng thử"); let i = app.st.fish.len(); let _ = v[i]; } 3 => { let mut e = kid(&app.st.fish[2], &app.st.fish[5]); e.t = 0.0; app.st.eggs = vec![e]; app.hatch(0); } 1 => app.kiep_hh(0, HH[0].0), 2 => { app.kiep_pt(0); } _ => { app.kiep(0); if let Some(k) = app.kp.as_mut() { k.ok = true; } } } } }
        if frames_live == 1 && std::env::var("NGU_HH").is_ok() { for (i, f) in app.st.fish.iter_mut().enumerate() { f.cg = f.cg.max(6); f.lv = f.lv.max(65); f.hh = if std::env::var("NGU_HH").unwrap() == "0" { String::new() } else { HH[i % 5].0.into() }; } } // thử: cho cả bể hóa hình
        if frames_live == 1 { if let Some(n) = std::env::var("NGU_Y").ok().and_then(|v| v.parse::<usize>().ok()) { for (i, f) in app.st.fish.iter_mut().enumerate() { let y = &skin::SY[(n + i * 5) % 24]; f.ao = y.k.into(); f.aos = 3; } } } // thử: cho cả bể mặc thiên y
        frames_live += 1;
        app.eg_frame();
        if std::env::var("NGU_PANEL").map_or(false, |p| p == "ngu") { // trưng bày: loài theo hàng, phẩm theo cột
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#10363c"));
            let ds = std::env::var("NGU_LOAI").unwrap_or("koi,vang,xiem,tien,rong,bay,he,map".into()); let ks: Vec<&str> = ds.split(',').collect(); let co: f32 = std::env::var("NGU_CO").ok().and_then(|v| v.parse().ok()).unwrap_or(21.0); let cot = if co > 30.0 { 2 } else { 4 }; let pt = ["patch", "scale", "flame", "tiger", "dot", "star", "band"]; let xs = ["", "", "b", "r", "k", "rs", "rsm"]; let (bw, bh) = (420.0 / cot as f32, if co > 30.0 { 172.0 } else { 104.0 });
            for (i, k) in ks.iter().enumerate() { for j in 0..cot { let r = [0, 2, 4, 6, 1, 3, 5, 4][(j + i * cot) % 8]; let mut f = Fish::new(k); f.g = Some(fx::demo_gene(k, r, pt[(i + j * 2) % 7], if std::env::var("NGU_TRON").is_ok() { "" } else { xs[r] }, (i * 47 + j * 80) as f64)); let lk = look(&f); let (x, y) = (bw * (j as f32 + 0.5), 66.0 + i as f32 * bh); if r >= 5 { g.fx_circle(x, y, bh * 0.48, 0.92, alpha(rk_color(r), 0.34)); } if r >= 2 { g.fx_aura(x, y, bh * 0.44, alpha(rk_color(r), 0.16 + 0.07 * r as f32), WHITE, r, 0.0); } g.fish(k, &lk, x + co * 0.3, y, co, 1.0, app.t * 1.3 + i as f32 + j as f32, 0.0, 1.0); } }
        }
        if std::env::var("NGU_PANEL").map_or(false, |p| p == "mu") { // trưng bày: mọi loài đội trang phục, NGU_DO chọn một món, bỏ trống thì lần lượt
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#0f3a46")); let ks: Vec<&str> = ca_bang::T.iter().map(|x| x.0).filter(|k| !k.starts_with('_')).collect(); let d = std::env::var("NGU_DO").ok();
            for (i, k) in ks.iter().enumerate() { let mut f = Fish::new(k); f.g = Some(fx::demo_gene(k, 2, "scale", "", i as f64 * 37.0)); f.o = d.clone().unwrap_or(["mien", "non", "no", "kinh", "hoa"][i % 5].into()); let l = look(&f); let (x, y) = (42.0 + (i % 6) as f32 * 68.0, 50.0 + (i / 6) as f32 * 76.0); let face = if i / 6 % 2 == 0 { 1.0 } else { -1.0 }; let ph = app.t * 1.3 + i as f32; g.fish(k, &l, x, y, 25.0, face, ph, 0.12 * (i as f32).sin(), 1.0); g.mac_truoc(&f, &l, x, y, 25.0, face, ph, 0.12 * (i as f32).sin(), app.t); }
        }
        if std::env::var("NGU_PANEL").map_or(false, |p| p == "pht") { // trưng bày pháp tướng: bốn phẩm cao, hàng dưới là dáng người và con mặc skin
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#0f3a46")); let co: f32 = std::env::var("NGU_CO").ok().and_then(|v| v.parse().ok()).unwrap_or(46.0);
            for i in 0..8 { let r = 3 + i % 4; let k = ["koi", "rong", "xiem", "long"][i % 4]; let mut f = Fish::new(k); f.g = Some(fx::demo_gene(k, r, "scale", ["", "r", "b", "rsm"][i % 4], i as f64 * 60.0)); if i > 5 { f.ao = "kinh".into(); } else if i > 3 { f.hh = HH[i % 5].0.into(); f.cg = 12; } for j in 0..6usize { f.eq.insert(j.to_string(), Equip { i: j, r, v: 40.0, p: 0, ..Default::default() }); } let (x, y) = (108.0 + (i % 2) as f32 * 204.0, 108.0 + (i / 2) as f32 * 212.0); let l = look(&f); if f.hh.is_empty() { g.fish(k, &l, x, y, co, 1.0, app.t * 1.3 + i as f32, 0.0, 1.0); } else { g.nguoi(k, &l, &nguoi::dang(&f), x, y, co * 1.5, 1.0, app.t + i as f32, 0.0, 1.0, 0.0); } g.text_c(rk_name(r), x, y + 100.0, 13.0, rk_color(r)); }
        }
        if let Some(n) = std::env::var("NGU_PANEL").ok().and_then(|p| p.strip_prefix("mac").and_then(|v| v.parse::<usize>().ok())) { // trưng bày trang bị: mac0 cá đeo từng loại, mac1 cá đủ bộ từng phẩm, mac2 người mặc từng loại, mac3 người đủ bộ. NGU_RK phẩm, NGU_CH cấp cường hóa, NGU_LOAI loài hoặc vai
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#1d5a68")); let so = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d); let (rk, ch) = (so("NGU_RK", 4), so("NGU_CH", 6)); let ds = std::env::var("NGU_LOAI").unwrap_or(if n < 2 { "koi".into() } else { "tuong,su,tran,sat,ve,su".into() }); let ks: Vec<&str> = ds.split(',').collect();
            for i in 0..6usize { let k = ks[i % ks.len()]; let mut f = Fish::new(if n < 2 { k } else { "koi" }); f.g = Some(fx::demo_gene(if n < 2 { k } else { "koi" }, 2, "patch", "", 20.0)); if n >= 2 { f.hh = k.into(); f.cg = 6; f.gt = 1 + (i % 2) as u8; } for j in 0..6usize { if n % 2 == 1 || j == i { let r = if n == 1 || n == 3 && so("NGU_RK", 9) > 6 { i + 1 } else { rk }; f.eq.insert(j.to_string(), Equip { i: j, r, v: 40.0, p: ch as u32, ..Default::default() }); } }
                let (x, y) = (108.0 + (i % 2) as f32 * 205.0, 150.0 + (i / 2) as f32 * 290.0); let l = look(&f); if n < 2 { g.fish(k, &l, x + 10.0, y, 52.0, if i % 2 == 0 { 1.0 } else { -1.0 }, app.t * 1.3 + i as f32, 0.0, 1.0); } else { g.nguoi("koi", &l, &nguoi::dang(&f), x, y, 78.0, 1.0, app.t + i as f32, 0.0, 1.0, 0.0); } g.text_c(if n % 2 == 0 { EQN[i] } else { rk_name(i + 1) }, x, y + 134.0, 14.0, WHITE); }
        }
        if let Some(n) = std::env::var("NGU_PANEL").ok().and_then(|p| p.strip_prefix("ao").and_then(|v| v.parse::<usize>().ok())) { // trưng bày thiên y: ao0 mười hai bộ đầu, ao1 mười hai bộ sau, ao2 mặc lên người
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#0f3a46")); let ks: Vec<String> = std::env::var("NGU_LOAI").unwrap_or("koi".into()).split(',').map(|x| x.to_string()).collect(); let co: f32 = std::env::var("NGU_CO").ok().and_then(|v| v.parse().ok()).unwrap_or(46.0);
            for i in 0..12 { if n == 3 && i >= 8 { break; } let j = if n == 2 { i * 2 + 1 } else if n == 3 { 24 + i % 4 } else { n * 12 + i }; let nn = n; let n = if n == 3 { if i >= 4 { 2 } else { 1 } } else { n }; let _ = nn; let k = &ks[i % ks.len()]; let mut f = Fish::new(k); f.g = Some(fx::demo_gene(k, 2, "scale", "", 0.0)); f.ao = skin::SY[j].k.into(); if n == 2 { f.hh = HH[i % 5].0.into(); f.cg = 12; f.gt = 1 + (i % 2) as u8; } let (x, y) = (72.0 + (i % 3) as f32 * 138.0, 100.0 + (i / 3) as f32 * 205.0); let l = look(&f); if n == 2 { g.nguoi(k, &l, &nguoi::dang(&f), x, y, 58.0, 1.0, app.t + i as f32, 0.0, 1.0, 0.0); } else { g.fish(k, &l, x, y, co, 1.0, app.t * 1.3 + i as f32, 0.0, 1.0); } g.text_c(skin::SY[j].n, x, y + 88.0, 13.0, Color::from_hex(skin::BAC[skin::SY[j].b].2)); }
        }
        if let Some(j) = std::env::var("NGU_PANEL").ok().and_then(|p| p.strip_prefix("nguoi").map(|v| v.parse::<usize>().unwrap_or(0))) { // trưng bày nhân dạng: nguoi0, nguoi1 (sáu dáng mỗi trang), nguoi2 là cỡ trong bể
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#10303e")); let ks = ["koi", "rong", "xiem", "tien", "vang", "he", "bay", "map", "dia", "long"]; let pt = ["patch", "scale", "flame", "tiger", "dot", "star", "band"];
            let n = if j == 2 { 10 } else { 6 }; for i in 0..n { let q = if j == 2 { i } else { (i + j * 5) % 10 }; let r = [0, 6, 2, 4, 1, 3, 5, 2, 4, 6][q]; let mut f = Fish::new(ks[q]); f.g = Some(fx::demo_gene(ks[q], r, pt[q % 7], "", q as f64 * 67.0)); f.hh = HH[q % 5].0.into(); f.gt = if (q / 5 + q) % 2 == 0 { 1 } else { 2 }; f.cg = if q % 3 == 1 { 20 } else { 6 };
                let (x, y, sz) = if j == 2 { (55.0 + (i % 4) as f32 * 104.0, 90.0 + (i / 4) as f32 * 150.0, 34.0) } else { (108.0 + (i % 2) as f32 * 205.0, 150.0 + (i / 2) as f32 * 285.0, 82.0) }; g.nguoi(ks[q], &look(&f), &nguoi::dang(&f), x, y, sz, if j == 2 && i % 2 == 1 { -1.0 } else { 1.0 }, app.t * 1.3 + i as f32, 0.0, 1.0, 0.0); }
        }
        if let Some(j) = std::env::var("NGU_PANEL").ok().and_then(|p| p.strip_prefix("quai").map(|v| v.parse::<usize>().unwrap_or(0))) { // trưng bày boss: 9 tranh mỗi trang
            let g = &app.g; g.rect(0.0, 0.0, g.lw, g.lh, hex("#2a5a66")); for (n, (ten, _)) in boss_bang::T.iter().skip(j * 9).take(9).enumerate() { let (x, y) = (8.0 + (n % 3) as f32 * 137.0, 20.0 + (n / 3) as f32 * 270.0); g.quai_o(ten, x, y, 130.0, 200.0, app.t, 0.0, WHITE); g.text_c(ten, x + 65.0, y + 220.0, 14.0, WHITE); }
        }
        app.no_draw();
        app.nk_fps(); if app.no.is_none() && app.man.is_none() { app.draw_toast(); }
        app.nk_step(get_frame_time());
        frames += 1; if dung { macroquad::time::dat_khung_gia(frames + 1); }
        if bot_n > 0 {
            let fired = FIRED.with(|f| f.borrow().clone());
            if fired.len() > 1 { bot.bug(format!("một lần bấm trúng {} nút cùng lúc: {} (đang ở {:?})", fired.len(), fired.join(" + "), app.panel)); }
            for m in thu::check_state(&app.st) { bot.bug(m); }
            if let Some(k) = kb.as_mut() { if let Some(p) = k.chup.take() { get_screen_data().export_png(&p); } if k.xong() { get_screen_data().export_png("kb99.png"); println!("KB xong ở {:?}", app.panel); break; } }
            if frames >= bot_n { bot.report(&app); break; }
            next_frame().await; continue;
        }
        if let Some(sh) = &shot {
            if let Ok(p) = std::env::var("NGU_PANEL") {
                if frames == 2 { app.panel = thu::trang(&mut app, &p); if let Ok(v) = std::env::var("NGU_TIN") { app.toast = (v.replace('_', " "), 99.0); } } if frames == 6 { if let Some(y) = std::env::var("NGU_Y").ok().and_then(|v| v.parse::<f32>().ok()) { let k = app.khoa_cuon(); app.sv.insert(k, y); } }
            }
            if frames == 20 { t20 = macroquad::miniquad::date::now(); }
            if frames == std::env::var("NGU_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(150) { get_screen_data().export_png(sh); if std::env::var("NGU_DEM").is_ok() { println!("VE {:.1}, {:.2} ms, tô {}", nhatky::dem_ve(), (macroquad::miniquad::date::now() - t20) * 1e3 / (frames as f64 - 20.0).max(1.0), fx::ke_to(frames as f64)); } break; }
        }
        let t_ve = macroquad::miniquad::date::now(); unsafe { get_internal_gl().flush(); } let t_nop = macroquad::miniquad::date::now();
        nhatky::pha(t_ve - t_dau, t_nop - t_ve); if frames % 2 == 0 { platform::cong(((t_nop - t_dau) * 1e6) as i32); }
        next_frame().await;
    }
    app.st.save(); game::cho_ghi();
}
