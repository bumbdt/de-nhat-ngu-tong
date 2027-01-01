// Nhật ký: ghi lại việc vừa làm, lỗi, tốc độ khung hình vào tệp, để người chơi chép gửi khi gặp lỗi.
// Tệp nhatky.txt là phiên này, nhatky_truoc.txt là phiên trước (còn nguyên cả khi game bị văng).
use super::*;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::Write;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)] pub enum Lv { Tin, Bam, Nhanh, Canh, Loi }
impl Lv { fn tag(self) -> &'static str { match self { Lv::Tin => "TIN ", Lv::Bam => "BẤM ", Lv::Nhanh => "MÁY ", Lv::Canh => "CẢNH", Lv::Loi => "LỖI " } } }
#[derive(Default)] pub struct Log { l: VecDeque<(u8, String)>, buf: String, t0: f64, fl: f32, rep: u32, last: String, pub loi: u32, pub canh: u32, seen: Vec<String>, wrote: usize,
    n: u32, sum: f32, worst: f32, slow: u32, hist: Vec<f32>, pub fps: f32, pub low: f32, sec: f32, min: f32, pub prev: Option<String>, pha: [f64; 3], ve: u32 }
thread_local! { static L: RefCell<Log> = RefCell::new(Log::default()); }
fn path(n: &str) -> PathBuf { State::save_path().with_file_name(n) }
fn clock() -> String { let s = (now_ms() / 1000.0 + 7.0 * 3600.0).rem_euclid(86400.0) as u32; format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) }
const CAP: usize = 500; const FILE_MAX: usize = 600_000;

pub fn ghi(lv: Lv, m: impl Into<String>) {
    let m: String = m.into().replace('\n', " / ").chars().take(400).collect();
    // đang ở giữa một lần ghi khác (ví dụ văng ngay trong hàm này) thì bỏ qua thay vì văng chồng
    let _ = L.try_with(|l| { let Ok(mut l) = l.try_borrow_mut() else { return };
        let body = format!("{} {}", lv.tag(), m); if body == l.last { l.rep += 1; return; }
        if l.rep > 0 { let r = format!("{}      (lặp thêm {} lần)", clock(), l.rep); l.rep = 0; l.push(0, r); }
        l.last = body.clone(); if lv == Lv::Loi { l.loi += 1; } if lv == Lv::Canh { l.canh += 1; }
        let s = format!("{} {}", clock(), body); l.push(lv as u8, s); if lv == Lv::Loi { l.flush(); } });
}
pub fn tin(m: impl Into<String>) { ghi(Lv::Tin, m) }
pub fn bam(m: &str) { ghi(Lv::Bam, m) }
pub fn da_vang() -> bool { L.with(|l| l.borrow().prev.is_some()) }
pub fn canh(m: impl Into<String>) { ghi(Lv::Canh, m) }
pub fn loi(m: impl Into<String>) { ghi(Lv::Loi, m) }
/// lỗi lặp lại mỗi khung hình chỉ ghi một lần mỗi phiên
pub fn loi1(m: String) { let new = L.with(|l| { let mut l = l.borrow_mut(); if l.seen.contains(&m) || l.seen.len() > 200 { false } else { l.seen.push(m.clone()); true } }); if new { loi(m); } }
impl Log {
    fn push(&mut self, k: u8, s: String) { self.buf += &s; self.buf.push('\n'); self.l.push_back((k, s)); if self.l.len() > CAP { self.l.pop_front(); } }
    fn flush(&mut self) {
        self.fl = 0.0; if self.buf.is_empty() { return; } let p = path("nhatky.txt");
        if self.wrote > FILE_MAX { let s: String = self.l.iter().map(|x| format!("{}\n", x.1)).collect(); let _ = std::fs::write(&p, &s); self.wrote = s.len(); self.buf.clear(); return; }
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) { if f.write_all(self.buf.as_bytes()).is_ok() { self.wrote += self.buf.len(); self.buf.clear(); } }
        if self.buf.len() > 100_000 { self.buf.clear(); }
    }
}
/// bắt đầu phiên: cất nhật ký cũ, móc vào chỗ văng game
pub fn mo() {
    if let Some(d) = path("x").parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::rename(path("nhatky.txt"), path("nhatky_truoc.txt"));
    let prev = std::fs::read_to_string(path("nhatky_truoc.txt")).ok().and_then(|s| s.lines().rev().find(|l| l.contains("GAME VĂNG")).map(|l| l.to_string()));
    L.with(|l| { let mut l = l.borrow_mut(); l.t0 = now_ms(); l.prev = prev; });
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| { let m = p.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.payload().downcast_ref::<String>().cloned()).unwrap_or_default(); let at = p.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        loi(format!("GAME VĂNG tại {}: {}", at, m)); // đường dự phòng: ghi thẳng tệp nếu nhật ký đang bận
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path("nhatky.txt")) { let _ = writeln!(f, "{} GAME VĂNG tại {}: {}", clock(), at, m); } old(p); }));
    tin(format!("Mở game bản {}, {}", APP_VERSION, may()));
}
#[cfg(target_os = "android")] fn prop(k: &str) -> String { extern "C" { fn __system_property_get(n: *const std::os::raw::c_char, v: *mut std::os::raw::c_char) -> i32; } let c = std::ffi::CString::new(k).unwrap(); let mut b = [0u8; 128]; let n = unsafe { __system_property_get(c.as_ptr(), b.as_mut_ptr() as *mut _) }; String::from_utf8_lossy(&b[..(n.max(0) as usize).min(92)]).into_owned() }
#[cfg(not(target_os = "android"))] fn prop(k: &str) -> String { if k.contains("model") { "máy tính".into() } else { String::new() } }
fn gls(n: u32) -> String { unsafe { let p = macroquad::miniquad::gl::glGetString(n); if p.is_null() { "?".into() } else { std::ffi::CStr::from_ptr(p as *const _).to_string_lossy().into_owned() } } }
/// tên máy, hệ điều hành, chip đồ họa
pub fn may() -> String { format!("{} {}, Android {}, chip {}, đồ họa {} ({}), màn hình {}x{}", prop("ro.product.manufacturer"), prop("ro.product.model"), prop("ro.build.version.release"), prop("ro.soc.model"), gls(0x1F01), gls(0x1F02), screen_width() as i32, screen_height() as i32) }

/// gọi cuối mỗi khung hình: tính (giây) là phần game tự tính, nộp là đưa lệnh vẽ cho card đồ họa, chờ là đợi card đồ họa và màn hình.
/// Chờ nhiều mà vẫn dưới 120 là nghẽn ở card đồ họa; chờ ít là nghẽn ở CPU.
/// cứ bao lâu ghi một dòng tốc độ; NGU_NHIP rút ngắn khi đo thử
fn nhip() -> f32 { static N: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *N.get_or_init(|| std::env::var("NGU_NHIP").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0)) }
pub fn pha(tinh: f64, nop: f64) { L.with(|l| { let mut l = l.borrow_mut(); l.pha[0] += tinh; l.pha[1] += nop; l.pha[2] += 1.0; l.ve += macroquad::window::take_draw_count(); }) }
/// số lệnh vẽ trung bình mỗi khung từ lần ghi tốc độ trước (cho kịch bản thử)
pub fn dem_ve() -> f64 { L.with(|l| { let l = l.borrow(); l.ve as f64 / l.pha[2].max(1.0) }) }
impl App {
    /// gọi mỗi khung hình: đo tốc độ, theo dõi đổi màn, soát dữ liệu
    pub fn nk_step(&mut self, raw: f32) {
        let pn = format!("{:?}", self.panel); if pn != self.nk_p { if self.nk_p != "" { tin(format!("Màn {} sang {}", self.nk_p, pn)); } self.nk_p = pn.clone(); }
        if self.g.lq != self.nk_lq { self.nk_lq = self.g.lq; canh("Dưới 40 hình/giây kéo dài, đã tự giảm hiệu ứng"); }
        let where_ = || -> String { format!("{}{}, {} cá trong hồ {}", pn, if self.kp.is_some() { " + độ kiếp" } else if self.no.is_some() { " + nở trứng" } else { "" }, self.st.fish.iter().filter(|f| self.here(f)).count(), self.cur) };
        if raw > 2.0 { tin(format!("Quay lại game sau {:.0} giây (hoặc máy đứng)", raw)); }
        else if raw > 0.12 && self.t > 3.0 { canh(format!("Khựng {:.0} ms ở {}", raw * 1000.0, where_())); }
        let line = L.with(|l| { let mut l = l.borrow_mut(); l.fl += raw; if l.fl > 2.0 { l.flush(); }
            // ba giây đầu là lúc nạp game, không tính vào tốc độ chơi
            if raw > 2.0 || self.t < 3.0 { return None; } l.n += 1; l.sum += raw; l.sec += raw; l.min += raw; l.worst = l.worst.max(raw); if raw > 1.0 / 45.0 { l.slow += 1; } if l.hist.len() < 9000 { l.hist.push(raw); }
            if l.sec >= 1.0 { l.fps = l.n as f32 / l.sum.max(1e-4); l.sec = 0.0; if l.min < nhip() { return None; } l.hist.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal)); let k = (l.hist.len() / 100).max(1); let av = l.hist[..k].iter().sum::<f32>() / k as f32; l.low = 1.0 / av.max(1e-4);
                let k = l.pha[2].max(1.0); let (tinh, nop) = (l.pha[0] / k * 1000.0, l.pha[1] / k * 1000.0); let ve = l.ve as f64 / k; let cho = (l.sum as f64 * 1000.0 - (l.pha[0] + l.pha[1]) * 1000.0).max(0.0) / k; l.pha = [0.0; 3]; l.ve = 0;
                let s = format!("Tốc độ {:.0} hình/giây, 1% chậm nhất {:.0}, khựng lâu nhất {:.0} ms, {} khung dưới 45, mỗi khung tính {:.1} nộp {:.1} chờ {:.1} ms, {:.0} lệnh vẽ, màn hình {} Hz, ở {}", l.fps, l.low, l.worst * 1000.0, l.slow, tinh, nop, cho, ve, crate::platform::hz(), where_()); l.n = 0; l.sum = 0.0; l.min = 0.0; l.worst = 0.0; l.slow = 0; l.hist.clear(); return Some(s); } None });
        if let Some(s) = line { ghi(Lv::Nhanh, s); }
        self.nk_t += raw; if self.nk_t > 5.0 { self.nk_t = 0.0; if let Some(e) = crate::game::loi_ghi() { loi1(format!("Không lưu được game: {}", e)); } self.bao_hong(); for m in thu::check_state(&self.st) { loi1(format!("Dữ liệu bất thường: {}", m)); } }
    }
    /// báo cáo đầy đủ để dán gửi
    pub fn nk_bao(&self) -> String {
        let s = &self.st; let mut o = format!("=== NHẬT KÝ ĐỆ NHẤT NGƯ TÔNG {} (mã {}) ===\nMáy: {}\n", APP_VERSION, crate::platform::version_code(), may());
        o += &L.with(|l| { let l = l.borrow(); format!("Phiên này: {:.0} phút, {} lỗi, {} cảnh báo, {:.0} hình/giây, 1% chậm nhất {:.0}\n", (now_ms() - l.t0) / 60000.0, l.loi, l.canh, l.fps, l.low) });
        o += &format!("Shader: {}, giảm hiệu ứng: {}, tỉ lệ {:.2}, nhạc tắt {}, tiếng tắt {}, giảm chớp {}, màn hình {} Hz (cao nhất {}), giữ nhịp CPU: {}\n", if self.g.fx.is_some() { "có" } else { "không" }, self.g.lq, self.g.s, s.nhac, s.mute, s.chop, crate::platform::hz(), crate::platform::hz_max(), crate::platform::nhip());
        o += &format!("Tông cấp {}, hạ thạch {}, ngọc {}, linh thạch {:?}, Thiên Ti {}, skin {}, tiên duyên {}, trứng {}, tháp {}, quản trị {}\nĐang ở: {:?}, hồ {}\n", s.lv, fmt_num(s.xu), fmt_num(s.ngoc), s.lt.iter().map(|v| v.round()).collect::<Vec<_>>(), s.ti.floor(), s.sy.len(), s.tdu, s.eggs.len(), s.th, s.adm, self.panel, self.cur);
        o += &format!("Đội: {}, vượt ải {}, chương {} ({}/4), sao bí cảnh {}\n", s.team.iter().filter_map(|id| s.find(id)).map(|j| { let f = &s.fish[j]; let b = f.bst(); format!("{}/{}/g{}/nb{} máu {} công {} linh {} pháp bảo {} skin {} chiêu {}", f.k, f.rk(), f.cg, f.hb, fmt_num(b[0].round()), fmt_num(b[1].round()), fmt_num(b[2].round()), (0..EQN.len()).map(|k| format!("{}", f.eqv(k))).collect::<Vec<_>>().join("/"), if f.ao.is_empty() { "không".into() } else { format!("{}{}", f.ao, f.aos) }, battle::sk_set(f).join("+")) }).collect::<Vec<_>>().join("; "), s.ai, s.ch + 1, s.nv_so(), s.dvt.iter().map(|x| *x as u32).sum::<u32>());
        o += &format!("Cá ({}): {}\n", s.fish.len(), s.fish.iter().take(40).map(|f| format!("{}/{}/c{}/g{}", f.k, f.rk(), f.lv, f.cg)).collect::<Vec<_>>().join(", "));
        if let Ok(p) = std::fs::read_to_string(path("nhatky_truoc.txt")) { let v: Vec<&str> = p.lines().collect(); let k = if L.with(|l| l.borrow().prev.is_some()) { 80 } else { 25 }; o += &format!("--- PHIÊN TRƯỚC, {} dòng cuối ---\n{}\n", k.min(v.len()), v[v.len().saturating_sub(k)..].join("\n")); }
        o += "--- PHIÊN NÀY ---\n"; L.with(|l| { let l = l.borrow(); for x in l.l.iter().skip(l.l.len().saturating_sub(300)) { o += &x.1; o.push('\n'); } }); o
    }
    pub fn nk_dau(&mut self, t: &str) { loi(format!("NGƯỜI CHƠI BÁO: {}", if t.trim().is_empty() { "(không ghi gì)" } else { t.trim() })); self.say("Đã ghi vào nhật ký. Bấm Chép nhật ký để gửi."); }
    pub fn e_log(&mut self, ui: &mut eg::Ui) {
        let (lo, ca, fps, low, prev, rows) = L.with(|l| { let l = l.borrow(); (l.loi, l.canh, l.fps, l.low, l.prev.clone(), l.l.iter().rev().take(60).cloned().collect::<Vec<_>>()) });
        if let Some(p) = prev { ui.label(eg::RichText::new(format!("Lần trước game bị văng. {}", p)).color(C_RED)); note(ui, "Chép nhật ký rồi gửi để được sửa."); }
        txt(ui, &format!("{} lỗi, {} cảnh báo. Tốc độ {:.0} hình/giây{}.", lo, ca, fps, if low > 0.0 { format!(", lúc chậm nhất {:.0}", low) } else { String::new() }));
        if wide(ui, "Chép nhật ký để gửi", true, true) { let r = self.nk_bao(); let n = r.len(); crate::platform::copy(&r); tin("Đã chép nhật ký"); self.say(format!("Đã chép {} KB. Dán vào khung chat để gửi.", n / 1024 + 1)); }
        if wide(ui, "Ghi chú lỗi vừa gặp", true, false) { self.ask_open(AskK::Log, "Mô tả lỗi vừa gặp".into(), String::new()); }
        if wide(ui, if self.st.fpsv > 0 { "Ẩn số hình/giây trên bể" } else { "Hiện số hình/giây trên bể" }, true, false) { self.st.fpsv = 1 - self.st.fpsv.min(1); self.st.save(); }
        note(ui, "Nhật ký chỉ nằm trong máy, không tự gửi đi đâu. Nội dung gồm tên máy, các nút đã bấm và tình trạng bể.");
        h2(ui, "Gần đây");
        for (k, s) in rows { ui.label(eg::RichText::new(s).size(11.5).color(match k { 4 => C_RED, 3 => C_GOLD, 2 => C_GREEN, 1 => eg::Color32::from_rgb(150, 190, 210), _ => C_DIM })); }
    }
    pub fn nk_fps(&self) { if self.st.fpsv == 0 { return; } let (f, w) = L.with(|l| { let l = l.borrow(); (l.fps, l.loi) }); let t = self.tank(); let s = format!("{:.0} fps{}", f, if w > 0 { format!(", {} lỗi", w) } else { String::new() }); let g = &self.g; let tw = g.tw(&s, 12.0); let y = g.lh - 17.0; g.rrect(t.x + 6.0, y, tw + 12.0, 16.0, 4.0, Color::new(0.0, 0.0, 0.0, 0.7)); g.text(&s, t.x + 12.0, y + 12.5, 12.0, if f >= 55.0 { hex("#7be0a0") } else if f >= 40.0 { GOLD } else { hex("#ff7a6a") }); }
}
