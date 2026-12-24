// Mô phỏng tiến trình nhiều ngày với đồng hồ giả, để dò chỗ quá nhanh hoặc quá chậm.
// Chạy: cargo test --release mo_phong -- --ignored --nocapture     (MP_NGAY=30 số ngày, MP_KIEU=cham|vua|luoi)
use super::*;
use crate::fish::GIO_GIA;

struct Nguoi { ngay: u32, gio: &'static [f64], phut: f64 }
fn kieu() -> Nguoi { let n = std::env::var("MP_NGAY").ok().and_then(|v| v.parse().ok()).unwrap_or(30); match std::env::var("MP_KIEU").as_deref() { Ok("cham") => Nguoi { ngay: n, gio: &[7.0, 10.0, 12.5, 16.0, 19.0, 21.5, 23.5], phut: 20.0 }, Ok("luoi") => Nguoi { ngay: n, gio: &[8.0, 21.0], phut: 8.0 }, _ => Nguoi { ngay: n, gio: &[7.5, 12.0, 18.5, 22.5], phut: 14.0 } } }
/// một giây trong game, giống App::update
fn giay(s: &mut State, k: u32) {
    for f in s.fish.iter_mut() { if away(f) { continue; } f.hg = (f.hg - 0.14).max(0.0); f.joy = (f.joy - 0.12 * (1.0 - 0.12 * f.bl() as f32)).max(0.0); if f.ill == "bung" { f.ill.clear(); } }
    for i in 0..s.fish.len() { if away(&s.fish[i]) { continue; } let rt = s.exp_rate(i); State::add_exp(&mut s.fish[i], rt); }
    s.sect_tick(); s.new_day(); s.push_mods(); s.settle(); s.hunt_tick(1.0); if k % 4 == 0 { s.auto_send(); }
}
/// đánh một trận, trả về (thắng, giây chơi ở tốc độ x2)
fn danh(mut b: Battle) -> (bool, f64) { let mut t = 0.0; while b.end == 0 && t < 200.0 { b.cut.0 = 0.0; b.step(0.05, true); t += 0.05; } (b.end == 1, t / 2.0 + 2.5) }
fn doi(s: &State) -> Vec<Fish> { s.team_a().iter().map(|&i| s.fish[i].clone()).collect() }
fn cp3(s: &State) -> f64 { let mut v: Vec<f64> = s.fish.iter().map(|f| f.cp()).collect(); v.sort_by(|a, b| b.partial_cmp(a).unwrap()); v.iter().take(3).sum() }

#[test]
#[ignore]
fn mo_phong() {
    let p = kieu(); macroquad::rand::srand(std::env::var("MP_HAT").ok().and_then(|v| v.parse().ok()).unwrap_or(7)); let t0 = 1.8e12; GIO_GIA.with(|g| g.set(t0)); let mut s = State::default(); s.fixup(); s.tut = Some(99); let mut gio_choi = 0.0f64; let mut moc: Vec<String> = vec![]; let mut cu = (0u32, 0u32); let dat = |t: f64| GIO_GIA.with(|g| g.set(t));
    for d in 0..p.ngay {
        for (_pi, &h) in p.gio.iter().enumerate() {
            let bd = t0 + (d as f64 * 24.0 + h) * 3.6e6; dat(bd); s.away(); s.new_day(); let mut con = p.phut * 60.0; gio_choi += p.phut / 60.0; let mut k = 0u32; let mut now = bd; let mut thua_ai = false; let mut thua_th = false; let mut thua_tb = false; let mut lan = 0;
            while con > 0.0 {
                // việc nhà mỗi 60 giây
                if k % 60 == 0 {
                    s.login(); for i in 0..s.day.q.clone().len() { let q = s.day.q[i]; s.dq_claim(q); } for i in 0..t("ACH").as_array().unwrap().len() { s.ach_claim(i); }
                    while let Some(q) = muc::MUC.get(s.goal) { if s.muc_v(q.k) >= q.n { s.xu += q.x; s.goal += 1; if std::env::var("MP_DAU").is_ok() { println!("phút {:>6.1}: xong nhiệm vụ {} ({}), cg {}, xu {:.0}", gio_choi * 60.0 - con / 60.0, s.goal, q.t, s.max_cg(), s.xu); } } else { break; } }
                    s.mo_take(); let mt = s.max_tier(); s.mo.t = mt; let mut v: Vec<usize> = (0..s.fish.len()).filter(|&i| !away(&s.fish[i]) && s.fish[i].tier() >= mt).collect(); v.truncate(s.mo_slot()); s.mo.m = v.iter().map(|&i| s.fish[i].id.clone()).collect(); if s.mo.ts <= 0.0 { s.mo.ts = now; }
                    for i in 0..s.vuon.len() { if s.vuon[i].t.is_some() && s.vuon[i].e <= now { s.reap(i); s.st_add("hai", 1.0); } if s.vuon[i].t.is_none() { let g = GT[mt]; let x = State::seed_x(mt); if s.pay_l(x, g) { s.plant(i, mt); s.st_add("gieo", 1.0); s.water(i); } } }
                    let ds: Vec<usize> = (0..s.fish.len()).filter(|&i| !away(&s.fish[i])).collect(); s.cho_an_ds(&ds, 90.0); s.dot_pha_het();
                    // luyện đan: phá cảnh cho con sắp độ kiếp, tu vi cho con mạnh nhất
                    for i in [2usize, 1] { if s.rc_ok(i, mt) { s.rc_pay(i, mt); s.rc_give(i, mt, 3); s.st_add("lo", 1.0); s.st_add("dan", 3.0); con -= 14.0; } }
                    let mut l: Vec<usize> = (0..s.fish.len()).filter(|&i| !away(&s.fish[i])).collect(); l.sort_by(|a, b| s.fish[*b].cp().partial_cmp(&s.fish[*a].cp()).unwrap()); if let Some(&i) = l.first() { while s.has("tu", mt) > 0 && !s.fish[i].full9() { s.use_pill(i, "tu", mt); } if s.fish[i].full9() && s.has("pha", mt) > 0 && s.fish[i].hk == 0 { s.use_pill(i, "pha", mt); } }
                    // đội: ba con mạnh nhất, giữ ở nhà; còn lại đi lịch luyện
                    let mut l: Vec<usize> = (0..s.fish.len()).collect(); l.sort_by(|a, b| s.fish[*b].cp().partial_cmp(&s.fish[*a].cp()).unwrap()); let ba: Vec<String> = l.iter().take(3).map(|&i| s.fish[i].id.clone()).collect(); for id in &ba { let i = s.find(id).unwrap(); if s.fish[i].tk == "map" { s.recall(i, ""); s.fish[i].ah = Some(0); } } s.team = ba.clone(); for &i in l.iter().take(3) { s.equip_best(i); }
                    for i in 0..s.fish.len() { if !ba.contains(&s.fish[i].id) && !away(&s.fish[i]) && s.fish[i].cg > 0 { s.fish[i].ah = Some(1); } }
                    // sinh sản và nở; hồ đầy thì tiễn con yếu nhất
                    while let Some(i) = (0..s.eggs.len()).find(|&i| s.eggs[i].t <= now) { if s.no_trung(i).is_none() { let y = (0..s.fish.len()).filter(|&j| !ba.contains(&s.fish[j].id) && !away(&s.fish[j])).min_by(|a, b| (s.fish[*a].rk(), s.fish[*a].lv).cmp(&(s.fish[*b].rk(), s.fish[*b].lv))); match y { Some(j) => { s.sell(j); } None => break } } }
                    let c: Vec<usize> = { let mut c: Vec<usize> = (0..s.fish.len()).filter(|&i| s.fish[i].why().is_empty()).collect(); c.sort_by_key(|&i| 6 - s.fish[i].rk()); c }; if c.len() >= 2 { let x = price(&s.fish[c[0]], &s.fish[c[1]]); if s.xu > x * 2.0 && s.room() { s.ket(c[0], c[1], x); } }
                    if s.fish.len() < 5 && s.xu > 400.0 && s.fish_room() { s.xu -= 120.0; let mut f = Fish::new("vang"); f.tk = "chinh".into(); s.fish.push(f); }
                    if s.xu > s.expand_cost() * 2.0 && s.cap < 12 { s.xu -= s.expand_cost(); s.cap += 1; }
                    // xây động phủ khi dư gấp ba
                    for i in 0..DL.len() { if s.xu > s.dl_x(i) * 3.0 && s.ngoc >= s.dl_n(i) * 2.0 { s.dl_up(i); } } for q in ["qc", "mt", "dt"] { let l = s.rs(q) as usize; if l < 5 && s.xu > RC5[l] * 3.0 { s.research(q); } }
                    // ngọc: niết bàn con phẩm thấp đã cao cấp, dư thì xoa đèn
                    let nb = (0..s.fish.len()).find(|&i| !away(&s.fish[i]) && s.fish[i].cg >= 6 && s.fish[i].rk() < 6 && !ba.contains(&s.fish[i].id)); if let Some(i) = nb { s.rebirth(i); } if s.ngoc > 80.0 && s.room() && s.fish_room() { s.lamp(); }
                    // đánh: mỗi phút tối đa vài trận
                    for _ in 0..6 { if thua_ai || doi(&s).is_empty() || s.ai >= 225 { break; } s.cho_doi_an(); let n = s.ai; let (ok, t) = danh(Battle::new_ai(ai_c(n).min(45), n % 5, doi(&s))); con -= t; for i in s.team_a() { s.fish[i].hg -= 4.0; } if ok { s.ai_win(ai_c(n).min(45), n % 5, false); } else { thua_ai = true; } }
                    for _ in 0..3 { if thua_tb || doi(&s).is_empty() || s.nhat() { break; } let ta: f64 = doi(&s).iter().map(|f| f.cp()).sum(); let ho: f64 = s.tb_doi().iter().map(cp_u).sum(); if ta < ho * 0.75 { break; } let (ok, t) = danh(Battle::with_foes(0, doi(&s), s.tb_doi(), None)); con -= t; if ok { s.tb_thang(); } else { thua_tb = true; } }
                    for _ in 0..4 { if thua_th || s.team_fish().is_empty() { break; } let fs: Vec<Fish> = s.team_fish().iter().map(|&i| s.fish[i].clone()).collect(); let (ok, t) = danh(Battle::new(s.th + 1, fs)); con -= t; if ok { s.th += 1; let x = s.st_pay(40.0 + s.th as f64 * 12.0); s.xu += x; if s.th % 5 == 0 { s.ngoc += 4.0; } if r() < 0.45 { let e = mk_eq(((s.th as f64 / 14.0) as usize).min(6)); s.bag.push(e); } } else { thua_th = true; } }
                    if s.bag.len() > 40 { s.bag.sort_by(|a, b| b.v.partial_cmp(&a.v).unwrap()); s.bag.truncate(30); }
                    lan += 1; let _ = lan;
                }
                giay(&mut s, k); k += 1; con -= 1.0; now += 1000.0; dat(now);
                let m = (s.max_cg(), s.tb / 5); if m.0 > cu.0 && [1, 3, 6, 9, 13, 18, 19, 24, 29, 34, 39, 42, 45].iter().any(|&c| c > cu.0 && c <= m.0) { moc.push(format!("ngày {:>5.1} ({:>5.1} giờ chơi): {} (cảnh giới {}), ải {}, tháp {}, tông {}, CP3 {}", (now - t0) / 864e5, gio_choi, cg_name(m.0), m.0, s.ai, s.th, s.tb, fmt_num(cp3(&s)))); } cu.0 = cu.0.max(m.0);
            }
            // hết phiên: gửi cả đội đi lịch luyện, chỗ nào còn trống thì con mạnh trước
            let ba = s.team.clone(); let mut ds: Vec<usize> = (0..s.fish.len()).filter(|&i| s.fish[i].tk == "map").collect(); ds.sort_by(|a, b| s.fish[*a].cp().partial_cmp(&s.fish[*b].cp()).unwrap()); let mut thua: Vec<usize> = ds.into_iter().take((s.hunters() + 3).saturating_sub(s.h_max())).collect(); while let Some(i) = thua.pop() { s.recall(i, ""); }
            for id in &ba { if let Some(i) = s.find(id) { if !s.fish[i].full9() && s.hunters() < s.h_max() && s.fish[i].cg > 0 { let b = s.best_map(&s.fish[i]); s.fish[i].ah = Some(1); s.send(i, b); } } }
            s.t = now;
        }
        let rks: Vec<String> = { let mut v: Vec<&Fish> = s.fish.iter().collect(); v.sort_by(|a, b| b.cp().partial_cmp(&a.cp()).unwrap()); v.iter().take(3).map(|f| format!("c{}p{}", f.cg, f.rk())).collect() };
        if d < 7 || d % 5 == 4 { println!("== hết ngày {:>2}: cg {:>2}, ải {:>3}, tháp {:>3}, tông {:>2} (hạng {}), cá {} [{}], CP3 {}, xu {}, trung {}, thượng {}, tiên {}, ngọc {}, tông cấp {}", d + 1, s.max_cg(), s.ai, s.th, s.tb, s.hang(), s.fish.len(), rks.join(" "), fmt_num(cp3(&s)), fmt_num(s.xu), fmt_num(s.bal(1)), fmt_num(s.bal(2)), fmt_num(s.bal(3)), fmt_num(s.ngoc), s.lv); }
    }
    for m in moc { println!("{}", m); }
}
/// bảng chiến lực: quân ải, tông bảng theo cảnh giới
#[test]
#[ignore]
fn bang_luc() { for c in (1..=45).step_by(4) { let a: f64 = ai_foes(c, 3).iter().map(cp_u).sum(); let b: f64 = ai_foes(c, 4).iter().map(cp_u).sum(); println!("cg {:>2}: ải cửa 4 {:>8}, cửa 5 {:>8}", c, fmt_num(a), fmt_num(b)); } for (i, s) in tongbang::TONG.iter().enumerate() { println!("tông {:>2} hạng {:>5} c{:>2} {:<12} {:>8} (người 1: máu {:.0} công {:.0})", i, s.h, s.c, tongbang::DT[s.t].0, fmt_num(tongbang::tb_foes(i, 1.0).iter().map(cp_u).sum()), tongbang::tb_foes(i, 1.0)[0].hp, tongbang::tb_foes(i, 1.0)[0].atk); } }
