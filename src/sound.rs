// Âm thanh tạo bằng code (không cần tệp nhạc): mỗi tiếng là vài nốt sóng sin/vuông có bao biên
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use std::cell::RefCell;

thread_local! {
    static SND: RefCell<Vec<(&'static str, Sound)>> = RefCell::new(vec![]);
    static ON: RefCell<bool> = RefCell::new(true);
}
const SR: u32 = 22050;
/// nốt: (tần số đầu, tần số cuối, giây bắt đầu, độ dài, dạng sóng 0 sin 1 vuông 2 tam giác 3 nhiễu, âm lượng)
type Note = (f32, f32, f32, f32, u8, f32);
fn wav(notes: &[Note]) -> Vec<u8> {
    let len = notes.iter().map(|n| n.2 + n.3).fold(0.0, f32::max) + 0.05;
    let n = (len * SR as f32) as usize; let mut buf = vec![0f32; n];
    let mut seed = 12345u32;
    for &(f0, f1, st, d, w, v) in notes {
        let (a, b) = ((st * SR as f32) as usize, ((st + d) * SR as f32) as usize);
        let mut ph = 0f32;
        for i in a..b.min(n) {
            let q = (i - a) as f32 / (b - a).max(1) as f32;
            let f = f0 + (f1 - f0) * q; ph += f / SR as f32; let p = ph.fract();
            let s = match w { 0 => (p * std::f32::consts::TAU).sin(), 1 => if p < 0.5 { 0.6 } else { -0.6 }, 2 => 4.0 * (p - 0.5).abs() - 1.0, _ => { seed = seed.wrapping_mul(1103515245).wrapping_add(12345); (seed >> 16) as f32 / 32768.0 - 1.0 } };
            let env = (q * 40.0).min(1.0) * (1.0 - q).powf(1.6);
            buf[i] += s * env * v;
        }
    }
    let mut o = Vec::with_capacity(44 + n * 2);
    let dl = (n * 2) as u32;
    o.extend_from_slice(b"RIFF"); o.extend_from_slice(&(36 + dl).to_le_bytes()); o.extend_from_slice(b"WAVEfmt ");
    o.extend_from_slice(&16u32.to_le_bytes()); o.extend_from_slice(&1u16.to_le_bytes()); o.extend_from_slice(&1u16.to_le_bytes());
    o.extend_from_slice(&SR.to_le_bytes()); o.extend_from_slice(&(SR * 2).to_le_bytes()); o.extend_from_slice(&2u16.to_le_bytes()); o.extend_from_slice(&16u16.to_le_bytes());
    o.extend_from_slice(b"data"); o.extend_from_slice(&dl.to_le_bytes());
    for s in buf { o.extend_from_slice(&((s.clamp(-1.0, 1.0) * 30000.0) as i16).to_le_bytes()); }
    o
}
/// đóng gói mẫu tiếng thành tệp wav 16 bit
pub fn pcm(b: &[f32]) -> Vec<u8> { let dl = (b.len() * 2) as u32; let mut o = Vec::with_capacity(44 + b.len() * 2); o.extend_from_slice(b"RIFF"); o.extend_from_slice(&(36 + dl).to_le_bytes()); o.extend_from_slice(b"WAVEfmt "); for v in [16u32, 0x0001_0001, SR, SR * 2, 0x0010_0002] { o.extend_from_slice(&v.to_le_bytes()); } o.extend_from_slice(b"data"); o.extend_from_slice(&dl.to_le_bytes()); for s in b { o.extend_from_slice(&((s.clamp(-1.0, 1.0) * 30000.0) as i16).to_le_bytes()); } o }
fn arp(fs: &[f32], step: f32, d: f32, w: u8, v: f32) -> Vec<Note> { fs.iter().enumerate().map(|(i, &f)| (f, f, i as f32 * step, d, w, v)).collect() }
pub async fn init() {
    let list: Vec<(&'static str, Vec<Note>)> = vec![
        ("tap", vec![(900.0, 700.0, 0.0, 0.05, 0, 0.25)]),
        ("coin", vec![(988.0, 988.0, 0.0, 0.07, 1, 0.18), (1319.0, 1319.0, 0.06, 0.16, 1, 0.18)]),
        ("eat", vec![(420.0, 260.0, 0.0, 0.08, 0, 0.35)]),
        ("drop", vec![(600.0, 1200.0, 0.0, 0.08, 0, 0.2)]),
        ("lv", arp(&[523.0, 659.0, 784.0, 1047.0], 0.09, 0.22, 2, 0.35)),
        ("rare", { let mut v = arp(&[659.0, 784.0, 988.0, 1319.0, 1568.0], 0.08, 0.35, 0, 0.3); v.push((2093.0, 2093.0, 0.42, 0.6, 0, 0.18)); v }),
        ("hit", vec![(180.0, 90.0, 0.0, 0.09, 3, 0.35), (220.0, 120.0, 0.0, 0.08, 1, 0.15)]),
        ("win", arp(&[523.0, 659.0, 784.0, 1047.0, 1319.0], 0.1, 0.3, 1, 0.16)),
        ("lose", arp(&[392.0, 330.0, 262.0], 0.16, 0.35, 2, 0.35)),
        ("thunder", vec![(120.0, 40.0, 0.0, 0.9, 3, 0.55), (90.0, 50.0, 0.05, 0.7, 1, 0.12)]),
        ("cast", vec![(160.0, 900.0, 0.0, 0.5, 0, 0.22), (320.0, 1800.0, 0.05, 0.45, 2, 0.12), (900.0, 1200.0, 0.0, 0.55, 3, 0.10)]),
        ("kim", vec![(2600.0, 1500.0, 0.0, 0.22, 1, 0.10), (3300.0, 2900.0, 0.02, 0.4, 0, 0.14), (500.0, 200.0, 0.0, 0.10, 3, 0.35)]),
        ("thuy", vec![(700.0, 200.0, 0.0, 0.5, 3, 0.32), (500.0, 160.0, 0.0, 0.35, 0, 0.2), (1900.0, 2600.0, 0.08, 0.18, 0, 0.08)]),
        ("hoa", vec![(150.0, 50.0, 0.0, 0.55, 3, 0.5), (110.0, 45.0, 0.0, 0.4, 0, 0.45)]),
        ("tho", vec![(90.0, 34.0, 0.0, 0.5, 0, 0.6), (140.0, 60.0, 0.0, 0.25, 3, 0.5), (70.0, 40.0, 0.12, 0.3, 2, 0.35)]),
        ("die", vec![(700.0, 120.0, 0.0, 0.45, 2, 0.2), (1200.0, 2400.0, 0.05, 0.3, 0, 0.08)]),
        ("crack", vec![(1500.0, 500.0, 0.0, 0.05, 3, 0.5), (2300.0, 900.0, 0.05, 0.05, 3, 0.35), (520.0, 780.0, 0.02, 0.25, 0, 0.14)]),
        ("gather", vec![(60.0, 110.0, 0.0, 1.5, 3, 0.28), (55.0, 82.0, 0.0, 1.6, 0, 0.4), (220.0, 330.0, 0.5, 1.1, 2, 0.08)]),
        ("boom", vec![(130.0, 26.0, 0.0, 1.4, 3, 0.8), (70.0, 28.0, 0.0, 1.2, 0, 0.7), (1800.0, 300.0, 0.0, 0.25, 3, 0.35)]),
        ("bloom", vec![(262.0, 262.0, 0.0, 1.6, 0, 0.22), (392.0, 392.0, 0.06, 1.6, 0, 0.2), (523.0, 523.0, 0.12, 1.7, 0, 0.2), (659.0, 659.0, 0.18, 1.7, 0, 0.16), (1047.0, 1047.0, 0.3, 1.6, 0, 0.12), (300.0, 2400.0, 0.0, 0.7, 0, 0.08)]),
        ("magic", { let mut v = arp(&[784.0, 1047.0, 1319.0, 1568.0, 2093.0, 2637.0], 0.05, 0.25, 0, 0.18); v.push((400.0, 1600.0, 0.0, 0.35, 0, 0.1)); v }),
        ("bad", vec![(220.0, 140.0, 0.0, 0.25, 1, 0.18)]),
    ];
    let mut out = vec![];
    for (k, n) in list { if let Ok(s) = load_sound_from_bytes(&wav(&n)).await { out.push((k, s)); } }
    SND.with(|s| *s.borrow_mut() = out);
}
pub fn set_on(v: bool) { ON.with(|o| *o.borrow_mut() = v); }
pub fn is_on() -> bool { ON.with(|o| *o.borrow()) }
pub fn sfx(k: &str) {
    if !ON.with(|o| *o.borrow()) { return; }
    SND.with(|s| { if let Some((_, snd)) = s.borrow().iter().find(|x| x.0 == k) { play_sound(snd, PlaySoundParams { looped: false, volume: 0.7 }); } });
}
