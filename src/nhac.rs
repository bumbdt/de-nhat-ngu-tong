// Nhạc nền tự sinh: mẫu tiếng đàn tranh, sáo, trống tạo bằng code; bộ gõ nhịp chạy theo khung hình
// nên thoát ra màn hình chính là nhạc dừng ngay. Giai điệu do mình đặt, ngũ cung Rê trưởng / Si thứ.
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use std::cell::RefCell;
const SR: f32 = 22050.0;
pub const PL: usize = 0; pub const FL: usize = 15; pub const DR: usize = 21; pub const PAD: usize = 25;
fn hz(i: i32) -> f32 { let s = [0, 2, 4, 7, 9]; let o = i.div_euclid(5); 146.83 * 2f32.powf((s[i.rem_euclid(5) as usize] + 12 * o) as f32 / 12.0) }
struct Rn(u32); impl Rn { fn f(&mut self) -> f32 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); (self.0 >> 8) as f32 / 16777216.0 } }
/// dây gảy Karplus-Strong, có tiếng móng và hơi nhấn dây
fn pluck(f: f32, len: f32) -> Vec<f32> {
    let n = (len * SR) as usize; let p = SR / f + 0.45; let m = (p - 0.3) as usize; // bù trễ của bộ lọc
    let fr = p - m as f32; let mut r = Rn(f as u32 * 77 + 5); let mut d: Vec<f32> = (0..m + 1).map(|i| { let q = i as f32 / m as f32; (r.f() * 2.0 - 1.0) * 0.6 + if q < 0.18 { 1.0 - q / 0.09 } else { 0.0 } }).collect();
    for _ in 0..2 { let l = d.len(); for i in 0..l { d[i] = (d[i] + d[(i + 1) % l]) * 0.5; } }
    let (mut o, mut i, mut ap, mut px) = (Vec::with_capacity(n), 0usize, 0.0f32, 0.0f32); let k = (1.0 - fr) / (1.0 + fr); let g = 0.9975 - f / 250000.0; let mm = d.len() - 1;
    for j in 0..n { let a = d[i % mm]; let b = d[(i + 1) % mm]; let x = (a * 0.55 + b * 0.45) * g; let y = k * x + px - k * ap; px = x; ap = y; d[i % mm] = y; i += 1; let e = 1.0 - (j as f32 / n as f32).powi(4); o.push(a * e); }
    norm(o, 0.8)
}
fn norm(mut v: Vec<f32>, a: f32) -> Vec<f32> { let m = v.iter().fold(0.001f32, |m, x| m.max(x.abs())); for x in v.iter_mut() { *x *= a / m; } v }
fn flute(f: f32, len: f32) -> Vec<f32> { let mut r = Rn(9); let (mut ph, mut lp) = (0.0f32, 0.0f32); let n = (len * SR) as usize; norm((0..n).map(|i| { let t = i as f32 / SR; let q = i as f32 / n as f32; let vb = (t * 5.2 * 6.283).sin() * 0.006 * (t * 1.6).min(1.0); let sl = 1.0 - 0.03 * (-t * 14.0).exp(); ph += f * sl * (1.0 + vb) / SR; let p = ph * 6.283; lp += (r.f() * 2.0 - 1.0 - lp) * 0.3; (p.sin() + 0.28 * (2.0 * p).sin() + 0.10 * (3.0 * p).sin() + lp * 0.10) * (t * 9.0).min(1.0) * (1.0 - q).powf(0.8) }).collect(), 0.7) }
fn drum(f0: f32, f1: f32, len: f32, nz: f32) -> Vec<f32> { let mut r = Rn(3); let (mut ph, mut lp) = (0.0f32, 0.0f32); norm((0..(len * SR) as usize).map(|i| { let t = i as f32 / SR; ph += (f1 + (f0 - f1) * (-t * 26.0).exp()) / SR; lp += (r.f() * 2.0 - 1.0 - lp) * 0.45; (ph * 6.283).sin() * (-t * 5.5 / len).exp() + lp * nz * (-t * 40.0).exp() }).collect(), 0.9) }
fn pad(fs: &[f32], len: f32) -> Vec<f32> { let n = (len * SR) as usize; norm((0..n).map(|i| { let t = i as f32 / SR; let q = i as f32 / n as f32; fs.iter().enumerate().map(|(j, f)| { let a = t * f * 6.283; ((a * 0.998).sin() + (a * 1.003).sin() + 0.25 * (a * 2.0).sin()) / (1.0 + j as f32 * 0.4) }).sum::<f32>() * (q * 3.14159).sin().powf(0.8) }).collect(), 0.7) }
pub fn bank() -> Vec<Vec<f32>> {
    let mut b: Vec<Vec<f32>> = (0..15).map(|i| pluck(hz(i), 2.4 - i as f32 * 0.07)).collect();
    b.extend((0..6).map(|i| flute(hz(i + 6), 2.1)));
    b.push(drum(120.0, 52.0, 0.9, 0.5)); b.push(drum(210.0, 105.0, 0.4, 0.7)); b.push(drum(900.0, 620.0, 0.09, 1.6)); b.push(drum(70.0, 34.0, 1.8, 0.2));
    b.extend([[73.4, 110.0, 146.8], [61.7, 123.5, 185.0], [49.0, 98.0, 146.8], [55.0, 110.0, 164.8]].iter().map(|c| pad(c, 6.4)));
    b
}
/// kiểu nhạc: 0 bể cá, 1 trận đấu, 2 độ kiếp
pub struct Seq { pub t: f32, pub st: u32, pub mood: u8, sd: Rn, mel: [i32; 8], fl: bool }
const CALM: [[i32; 8]; 10] = [[5, -1, 7, 8, 7, -1, 5, 3], [5, -1, 3, 2, 3, -1, -1, -1], [8, -1, 10, 9, 8, 7, 5, -1], [7, 8, 7, 5, 3, -1, 5, -1], [2, 3, 5, -1, 7, -1, 5, -1], [10, -1, 8, -1, 7, 8, 5, -1], [3, -1, 5, 7, 5, 3, 2, -1], [12, 10, 8, 10, 8, 7, 5, -1], [5, -1, -1, 7, 8, -1, -1, -1], [9, 8, 7, 5, 4, -1, 3, -1]];
const WAR: [[i32; 8]; 6] = [[4, 4, 7, 4, 9, 7, 5, 4], [9, -1, 9, 7, 5, 7, 4, -1], [4, 5, 7, 9, 10, 9, 7, 5], [12, 10, 9, -1, 10, 9, 7, 9], [4, -1, 4, 5, 7, -1, 5, 4], [9, 9, 10, 9, 12, 10, 9, 7]];
impl Seq {
    pub fn new(s: u32) -> Seq { Seq { t: 0.0, st: 0, mood: 0, sd: Rn(s), mel: CALM[0], fl: false } }
    /// trả về các tiếng cần phát ở khung này: (mẫu, âm lượng)
    pub fn tick(&mut self, dt: f32, mood: u8) -> Vec<(usize, f32)> {
        let mut o = vec![]; if mood != self.mood { self.mood = mood; self.st = 0; self.t = 0.0; }
        let step = match mood { 0 => 0.40, 1 => 0.205, _ => 0.5 }; self.t -= dt; if self.t > 0.0 { return o; } self.t = (self.t + step).max(step * 0.5);
        let i = (self.st % 8) as usize; let bar = self.st / 8; self.st += 1;
        match mood {
            0 => {
                let ch = [0usize, 1, 2, 3, 0, 2, 3, 0][(bar / 2 % 8) as usize];
                if i == 0 { // câu: bốn ô nhịp, ô cuối nghỉ
                    if bar % 2 == 0 { o.push((PAD + ch, 0.20)); } self.mel = if bar % 4 == 3 { [CALM[(self.sd.f() * 10.0) as usize][0], -1, -1, -1, -1, -1, -1, -1] } else { CALM[(self.sd.f() * 9.99) as usize] }; self.fl = bar % 8 >= 4 && self.sd.f() < 0.6; }
                let root = [0, 4, 3, 3][ch]; if i == 0 { o.push((PL + root, 0.30)); } if i == 4 { o.push((PL + root + if ch == 0 { 3 } else { 2 }, 0.17)); }
                let m = self.mel[i]; if m >= 0 { let v = 0.26 + 0.10 * self.sd.f() + if i == 0 { 0.06 } else { 0.0 }; o.push((PL + m as usize, v)); if self.sd.f() < 0.12 && m >= 5 { o.push((PL + m as usize - 5, v * 0.6)); } }
                if self.fl && (i == 0 || i == 4) && self.sd.f() < 0.75 { let c = [[0, 2, 4], [1, 3, 5], [2, 4, 0], [3, 0, 5]][ch]; o.push((FL + c[(self.sd.f() * 2.99) as usize], 0.13)); }
            }
            1 => {
                if i == 0 { self.mel = WAR[(self.sd.f() * 5.99) as usize]; if bar % 4 == 0 { o.push((PAD + [1, 2, 3, 1][(bar / 4 % 4) as usize], 0.20)); } }
                if [0, 3, 6].contains(&i) { o.push((DR, if i == 0 { 0.62 } else { 0.42 })); } if i == 4 { o.push((DR + 1, 0.40)); } if i % 2 == 1 { o.push((DR + 2, 0.10)); } if bar % 4 == 3 && i >= 4 { o.push((DR + 1, 0.22 + 0.06 * (i - 4) as f32)); }
                let r = [4, 3, 3, 4][(bar / 4 % 4) as usize]; if i % 2 == 0 { o.push((PL + r, 0.22)); } if bar % 8 >= 2 { let m = self.mel[i]; if m >= 0 { o.push((PL + m as usize, 0.30)); } }
            }
            _ => { if i % 4 == 0 { o.push((DR + 3, 0.60)); } if i % 4 == 1 { o.push((DR + 3, 0.34)); } if i == 0 { o.push((PAD + if bar % 2 == 0 { 1 } else { 2 }, 0.30)); } if i == 6 && self.sd.f() < 0.7 { o.push((FL + [0, 1, 3][(self.sd.f() * 2.99) as usize], 0.09)); } }
        }
        o
    }
}
thread_local! { static B: RefCell<Vec<Sound>> = RefCell::new(vec![]); static Q: RefCell<Seq> = RefCell::new(Seq::new(2027)); }
pub async fn init() { let mut v = vec![]; for s in bank() { match load_sound_from_bytes(&super::sound::pcm(&s)).await { Ok(x) => v.push(x), Err(_) => return } } B.with(|b| *b.borrow_mut() = v); }
pub fn play(dt: f32, mood: u8) { for (i, v) in Q.with(|q| q.borrow_mut().tick(dt.min(0.25), mood)) { B.with(|b| if let Some(s) = b.borrow().get(i) { play_sound(s, PlaySoundParams { looped: false, volume: v * [0.95, 0.6, 0.62][mood.min(2) as usize] }); }); } }

#[cfg(test)]
mod tests {
    use super::*;
    /// đo chu kỳ bằng tự tương quan: đàn và sáo không được lệch quá 12 cent
    #[test]
    fn dung_cao_do() {
        let b = bank(); for (i, want) in (0..15).map(|i| (i, hz(i as i32))).chain((0..6).map(|i| (FL + i, hz(i as i32 + 6)))) {
            let x = &b[i][1500..7500]; let c = |l: usize| -> f32 { (0..4000).map(|j| x[j] * x[j + l]).sum() }; let m = (SR / want * 8.0) as usize; let w = (m as f32 * 0.035) as usize + 2;
            let l = (m - w..=m + w).max_by(|a, b| c(*a).partial_cmp(&c(*b)).unwrap()).unwrap(); let (p, q, r) = (c(l - 1), c(l), c(l + 1)); let lf = l as f32 + 0.5 * (p - r) / (p - 2.0 * q + r); let got = SR * 8.0 / lf; let cent = 1200.0 * (got / want).log2(); println!("tieng {} {:.1} {:.1} lech {:.1}", i, want, got, cent); assert!(cent.abs() < 12.0, "{}", i);
        }
    }
    /// trộn thử từng kiểu nhạc để đo độ lớn; NGU_WAV=thư mục thì ghi ra tệp nghe thử
    #[test]
    fn tron_nhac() {
        let b = bank(); assert_eq!(b.len(), PAD + 4);
        for (m, sec) in [(0u8, 52.0f32), (1, 26.0), (2, 14.0)] {
            let mut q = Seq::new(2027); q.mood = 9; let mut mx = vec![0f32; ((sec + 7.0) * SR) as usize]; let mut t = 0.0;
            while t < sec { for (i, v) in q.tick(1.0 / 120.0, m) { let a = (t * SR) as usize; for (j, x) in b[i].iter().enumerate() { if a + j < mx.len() { mx[a + j] += x * v * [0.95, 0.6, 0.62][m as usize]; } } } t += 1.0 / 120.0; }
            let pk = mx.iter().fold(0f32, |m, x| m.max(x.abs())); let rms = (mx.iter().map(|x| x * x).sum::<f32>() / mx.len() as f32).sqrt(); println!("nhac {} dinh {:.2} rms {:.3}", m, pk, rms); assert!(pk < 1.0 && rms > 0.02);
            if let Ok(d) = std::env::var("NGU_WAV") { std::fs::write(format!("{}/nhac{}.wav", d, m), crate::sound::pcm(&mx)).unwrap(); }
        }
    }
}
