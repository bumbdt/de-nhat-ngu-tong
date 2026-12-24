// Đội quá mạnh thì đối thủ dốc toàn lực: đánh thử trong đầu vài trận, rồi tăng máu và công của địch cho trận đủ dài, đủ đau.
// Chỉ tăng, không bao giờ giảm: đội vừa sức hoặc yếu hơn vẫn gặp đúng đối thủ gốc.
use super::*;

/// boss chương: trận ngắn nhất, phần máu đội mất
pub const GIAY_TRUM: f64 = 22.0; pub const MAT_TRUM: f64 = 0.45;
/// boss thế giới: mỗi lượt 60 giây ăn được khoảng 46% máu
pub const GIAY_TG: f64 = 130.0; pub const MAT_TG: f64 = 0.62;
/// kết quả đánh thử: phần máu địch mất mỗi giây, phần máu đội đã mất, có con nào còn đứng không
#[derive(Clone, Copy, Debug)]
struct Thu { v: f64, mat: f64, song: bool }
fn thu(mk: &dyn Fn() -> Battle, h: f64, a: f64) -> Thu {
    let mut o = Thu { v: 0.0, mat: 0.0, song: true };
    for _ in 0..2 {
        let mut b = mk(); nhan(&mut b, h, a); let m0: f64 = b.u.iter().filter(|u| u.foe).map(|u| u.hp).sum(); let mx: f64 = b.u.iter().filter(|u| u.foe).map(|u| u.max).sum(); let d0: f64 = b.u.iter().filter(|u| !u.foe).map(|u| u.hp).sum(); let dx: f64 = b.u.iter().filter(|u| !u.foe).map(|u| u.max).sum();
        let mut n = 0; while b.end == 0 && n < 1500 { b.cut.0 = 0.0; b.step(0.07, true); n += 1; }
        let m1: f64 = b.u.iter().filter(|u| u.foe).map(|u| u.hp.max(0.0)).sum(); let d1: f64 = b.u.iter().filter(|u| !u.foe).map(|u| u.hp.max(0.0)).sum();
        o.v += (m0 - m1).max(0.0) / mx.max(1.0) / b.t.max(0.3) / 2.0; o.mat += (d0 - d1).max(0.0) / dx.max(1.0) / 2.0; o.song &= d1 > 0.0;
    }
    o
}
/// nhân máu và công của địch
pub fn nhan(b: &mut Battle, h: f64, a: f64) { if h == 1.0 && a == 1.0 { return; } for u in b.u.iter_mut().filter(|u| u.foe) { u.max *= h; u.hp *= h; u.hv = u.hp; u.sh *= h; u.atk *= a; u.lin *= a; } }
/// hệ số (máu, công) từ 1 trở lên, để hạ hết địch mất khoảng `giay` giây và đội mất khoảng `mat` phần máu.
/// Trận gốc đã đủ dài hoặc đủ đau thì trả về (1, 1).
pub fn vua_suc(mk: &dyn Fn() -> Battle, giay: f64, mat: f64) -> (f64, f64) {
    let ok = |x: &Thu| x.song && x.mat <= mat; let chia = |mut lo: f64, mut hi: f64, f: &dyn Fn(f64) -> Thu| { for _ in 0..4 { let m = (lo * hi).sqrt(); if ok(&f(m)) { lo = m; } else { hi = m; } } lo };
    let mut q = thu(mk, 1.0, 1.0); if !ok(&q) || q.v * giay <= 1.06 { return (1.0, 1.0); }
    let (mut h, mut a) = (1.0f64, 1.0f64); let mut nang = false;
    for _ in 0..5 { let k = q.v * giay; if (k - 1.0).abs() < 0.06 { break; } let h2 = (h * k).max(1.0); let q2 = thu(mk, h2, 1.0); if ok(&q2) { h = h2; q = q2; } else { h = chia(h.min(h2), h.max(h2), &|m| thu(mk, m, 1.0)); nang = true; break; } }
    // còn khỏe thì tăng công, từng nấc tới khi vượt mức rồi chia đôi khoảng
    if !nang { let mut hi = 1.0; for _ in 0..14 { hi *= 1.7; if ok(&thu(mk, h, hi)) { a = hi; } else { break; } } if hi > a { a = chia(a, hi, &|m| thu(mk, h, m)); } }
    // phải thắng chắc: thử thêm sáu trận, còn trận nào gục thì bớt lại
    for _ in 0..7 { if h <= 1.0 && a <= 1.0 || (0..3).all(|_| thu(mk, h, a).song) { break; } a = 1.0 + (a - 1.0) * 0.72; h = 1.0 + (h - 1.0) * if a < 1.3 { 0.72 } else { 0.95 }; }
    (h, a)
}

#[cfg(test)]
mod thu_ {
    use super::*;
    fn doi(cg: u32, rk: usize, x: f64) -> Vec<Fish> { ["bay", "sac", "koi"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.id = format!("t{}", j); f.cg = cg; f.lv = cg * 10 + 3; f.hg = 90.0; f.le = ["kim", "tho", "hoa"][j].into(); let mut g = crate::fx::demo_gene(k, rk, "scale", "", 0.0); g.x = roll_x(rk); f.g = Some(g); f.hb = ((x - 1.0) / 0.22).max(0.0) as u32; f }).collect() }
    #[test]
    #[ignore]
    fn bang_suc() { for (cg, rk) in [(7u32, 1usize), (7, 5), (12, 1), (20, 5)] { for x in [1.0, 2.0, 4.0, 8.0, 20.0] { let mut s = State::default(); s.fish = doi(cg, rk, x); s.team = s.fish.iter().map(|f| f.id.clone()).collect(); let d = s.fish.clone(); let t0 = std::time::Instant::now();
        let r = thu(&|| s.tg_tran(d.clone()), 1.0, 1.0); let k = vua_suc(&|| s.tg_tran(d.clone()), GIAY_TG, MAT_TG); let ms = t0.elapsed().as_secs_f64() * 1000.0; let r2 = thu(&|| s.tg_tran(d.clone()), k.0, k.1); println!("cg {} p{} x{:<3} CP {:>8}: gốc {:.1} giây hạ, mất {:.0}% | hệ số {:.1} / {:.1} | mỗi lượt {:.0}%, mất {:.0}% {} | {:.1} ms", cg, rk, x, fmt_num(d.iter().map(|f| f.cp()).sum()), 1.0 / r.v.max(1e-9), r.mat * 100.0, k.0, k.1, r2.v * 6000.0, r2.mat * 100.0, if r2.song { "còn đứng" } else { "gục" }, ms);
        for i in [2usize, 3, 6, 11] { let r = thu(&|| tran_trum(i, d.clone(), 0.0), 1.0, 1.0); let t0 = std::time::Instant::now(); let k = vua_suc(&|| tran_trum(i, d.clone(), 0.0), GIAY_TRUM, MAT_TRUM); let ms = t0.elapsed().as_secs_f64() * 1000.0; let r2 = thu(&|| tran_trum(i, d.clone(), 0.0), k.0, k.1); println!("    chương {:>2}: gốc {:.1} giây, mất {:.0}% {} | {:.1} / {:.1} | {:.1} giây, mất {:.0}% {} | {:.1} ms", i + 1, 1.0 / r.v.max(1e-9), r.mat * 100.0, if r.song { "" } else { "gục" }, k.0, k.1, 1.0 / r2.v.max(1e-9), r2.mat * 100.0, if r2.song { "thắng" } else { "gục" }, ms); } } } }
}
