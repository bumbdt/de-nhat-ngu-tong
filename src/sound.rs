// Tiếng trong game: bộ tiếng trộn sẵn trong assets/am.bin (tools/am_thanh/lam.py), mỗi tên có vài bản để nghe không lặp. Kèm rung máy.
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use std::cell::{Cell, RefCell};

struct Tieng { k: &'static str, b: Vec<Sound>, cu: usize, luc: f64 }
thread_local! { static SND: RefCell<Vec<Tieng>> = RefCell::new(vec![]); static ON: Cell<bool> = Cell::new(true); static RUNG: Cell<(bool, f64, i32)> = Cell::new((true, -9.0, 0)); }
const SR: u32 = 22050;
/// đóng gói mẫu tiếng thành tệp wav 16 bit
pub fn pcm(b: &[f32]) -> Vec<u8> { let dl = (b.len() * 2) as u32; let mut o = Vec::with_capacity(44 + b.len() * 2); o.extend_from_slice(b"RIFF"); o.extend_from_slice(&(36 + dl).to_le_bytes()); o.extend_from_slice(b"WAVEfmt "); for v in [16u32, 0x0001_0001, SR, SR * 2, 0x0010_0002] { o.extend_from_slice(&v.to_le_bytes()); } o.extend_from_slice(b"data"); o.extend_from_slice(&dl.to_le_bytes()); for s in b { o.extend_from_slice(&((s.clamp(-1.0, 1.0) * 30000.0) as i16).to_le_bytes()); } o }
/// tách gói: số tiếng, rồi từng tiếng gồm tên và tệp ogg
fn goi() -> Vec<(&'static str, &'static [u8])> {
    let b: &'static [u8] = include_bytes!("../assets/am.bin"); let so = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize; let mut i = 4; let mut o = vec![];
    for _ in 0..so(0) { let n = b[i] as usize; let k = std::str::from_utf8(&b[i + 1..i + 1 + n]).unwrap_or(""); i += 1 + n; let l = so(i); o.push((k, &b[i + 4..i + 4 + l])); i += 4 + l; } o
}
pub async fn init() {
    let mut out: Vec<Tieng> = vec![];
    for (k, b) in goi() { if let Ok(s) = load_sound_from_bytes(b).await { match out.iter_mut().find(|t| t.k == k) { Some(t) => t.b.push(s), None => out.push(Tieng { k, b: vec![s], cu: 0, luc: -9.0 }) } } }
    SND.with(|s| *s.borrow_mut() = out);
}
pub fn set_on(v: bool) { ON.with(|o| o.set(v)); }
pub fn is_on() -> bool { ON.with(|o| o.get()) }
pub fn set_rung(v: bool) { RUNG.with(|r| r.set((v, -9.0, 0))); }
/// máy rung theo tiếng: (mili giây, độ mạnh 1..255). Chỉ những cú nặng
fn rung_cua(k: &str) -> Option<(i32, i32)> { Some(match k { "boom" => (110, 255), "thunder" => (80, 220), "gam" => (160, 170), "loi" => (40, 150), "crit" => (30, 190), "tho" | "hoa" => (30, 110), "ren" => (25, 160), "crack" => (18, 120), "bloom" => (60, 90), _ => return None }) }
/// rung máy; đang rung cú mạnh hơn thì bỏ qua cú nhẹ
pub fn rung(ms: i32, manh: i32) { let t = macroquad::time::get_time(); RUNG.with(|r| { let (on, den, cu) = r.get(); if !on || t < den && manh <= cu || t < den - 0.9 { return; } r.set((on, t + ms as f64 / 1000.0 + 0.05, manh)); crate::platform::rung(ms, manh); }); }
pub fn sfx(k: &str) {
    if let Some((ms, a)) = rung_cua(k) { rung(ms, a); } if !is_on() { return; } let t = macroquad::time::get_time();
    SND.with(|s| if let Some(x) = s.borrow_mut().iter_mut().find(|x| x.k == k) {
        // cùng một tiếng dồn dập trong nháy mắt thì chỉ phát một lần, khỏi chồng thành tiếng chói
        if t - x.luc < 0.045 { return; } x.luc = t; let n = x.b.len(); if n > 1 { x.cu = (x.cu + 1 + macroquad::rand::gen_range(0, n as i32 - 1) as usize) % n; }
        play_sound(&x.b[x.cu], PlaySoundParams { looped: false, volume: 0.86 + 0.14 * (t * 97.3).fract() as f32 });
    });
}

#[cfg(test)]
mod thu {
    use super::*;
    /// mọi tên tiếng dùng trong mã đều phải có trong gói, tệp nào cũng là ogg
    #[test]
    fn du_tieng() {
        let g = goi(); assert!(g.len() > 50); for (k, b) in &g { assert!(b.starts_with(b"OggS"), "{k}"); } let co = |k: &str| g.iter().any(|x| x.0 == k);
        for f in std::fs::read_dir("src").unwrap() { let p = f.unwrap().path(); let s = std::fs::read_to_string(&p).unwrap_or_default(); for dau in ["sfx(\"", "snd.push(\""] { for m in s.split(dau).skip(1) { let k = m.split('"').next().unwrap(); assert!(k.contains('\\') || co(k), "{:?} thiếu tiếng {k}", p); } } }
        for k in ["kim", "loi", "thuy", "hoa", "tho", "tick", "chieng", "gam", "crit", "crack", "hit", "drop", "boom", "bloom"] { assert!(co(k), "{k}"); }
    }
}
