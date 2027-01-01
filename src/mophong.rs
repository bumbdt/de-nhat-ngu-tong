// Mô phỏng tiến trình nhiều ngày với đồng hồ giả, để dò chỗ quá nhanh hoặc quá chậm.
// Chạy: cargo test --release mo_phong -- --ignored --nocapture     (MP_NGAY=30 số ngày, MP_KIEU=cham|vua|luoi)
use super::*;
use crate::fish::GIO_GIA;

struct Nguoi { ngay: u32, gio: &'static [f64], phut: f64 }
fn kieu() -> Nguoi { let n = std::env::var("MP_NGAY").ok().and_then(|v| v.parse().ok()).unwrap_or(30); match std::env::var("MP_KIEU").as_deref() { Ok("cham") => Nguoi { ngay: n, gio: &[7.0, 10.0, 12.5, 16.0, 19.0, 21.5, 23.5], phut: 20.0 }, Ok("luoi") => Nguoi { ngay: n, gio: &[8.0, 21.0], phut: 8.0 }, _ => Nguoi { ngay: n, gio: &[7.5, 12.0, 18.5, 22.5], phut: 14.0 } } }
/// làm việc mà nhiệm vụ của chương đang đòi, mỗi phút một chút như người chơi thật; trả về số giây tốn
const TR_G: [f64; 4] = [1.0, 1.0, 1.0, 1.0];
fn lam_viec(s: &mut State, ba: &[String]) -> f64 {
    if s.chx != 1 { return 0.0; } let i = s.chi(); let mut t = 0.0;
    for j in 0..4 { if s.chq & 1 << j != 0 { continue; } let k = chuong::CH[i].nv[j].k.trim_start_matches('+');
        match k {
            "hh" => { if let Some(f) = (0..s.fish.len()).filter(|&f| s.fish[f].cg >= 5 && s.fish[f].hh.is_empty() && s.fish[f].ill.is_empty()).max_by_key(|&f| s.fish[f].cg) { s.hh_try(f, "tuong"); t += 15.0; } }
            "ren" => { let mt = s.max_tier(); for e in 0..3 { if s.lk_ok(e, mt, false) { s.forge(e, mt, false); t += 6.0; break; } } }
            "ev" => { if s.ev_left() > 0 { s.evd.n += 1; s.st_add("ev", 1.0); t += 40.0; } }
            "xa" => { for f in 0..s.fish.len() { if s.fish[f].tk == "xa" { s.xa_back(f); } } if !s.fish.iter().any(|f| f.tk == "xa") { if let Some(f) = (0..s.fish.len()).filter(|&f| !away(&s.fish[f]) && !ba.contains(&s.fish[f].id)).min_by_key(|&f| s.fish[f].cg) { s.xa_send(f, 0); t += 6.0; } } }
            "don" => { s.fill_orders(); for o in 0..3 { if let Some(f) = s.od_match(o) { if !ba.contains(&s.fish[f].id) { s.deliver(o); t += 8.0; break; } } } if r() < 0.05 { s.st_add("don", 1.0); } }
            "thang" => { if r() < 0.5 { s.st_add("thang", 1.0); } t += 25.0; } "td" => { if r() < 0.12 { s.st_add("td", 1.0); } t += 5.0; }
            "wdn" => { if s.db.is_none() { s.db = Some(Db { n: "A".into(), p: "B".into(), tp: "thon".into() }); } for q in 0..4 { s.recruit(q, 1e9); } for (q, id) in ba.iter().enumerate() { s.qd[q].g = id.clone(); }
                if let Some(z) = (0..10).find(|&z| s.wd[z].s < 5) { if s.army_p() > s.w_p(z, s.wd[z].s) * 0.9 { if let Some(mut w) = s.war_start(z) { loop { let k = if r() < 0.6 { (w.inn + 2) % 3 } else { w.inn }; s.war_tac(&mut w, k); w.t = 0.0; match s.war_check(&w) { 1 => { s.war_end(&mut w, true, false); break } 2 => { s.war_end(&mut w, false, false); break } _ => s.war_intent(&mut w) } } t += 15.0; } } if s.wd[z].s >= 5 { s.decide(z, "ve"); } } }
            "boss" => { if let Some(b) = (0..s.ch as usize).rev().find(|b| s.bcd.get(&b.to_string()).copied().unwrap_or(0.0) <= now_ms()) { if !s.team_a().is_empty() { let (ok, d) = danh(tran_trum(b, doi(s), 0.0)); t += d; if ok { let l = s.team.clone(); s.mb_loot(b, &l); } } } }
            _ => {}
        } }
    t
}
/// đo bí cảnh của chương đang đi: MP_BI=1 in tỉ lệ đi hết ba độ khó, số trận, giây mỗi trận; MP_BI=2 tìm luôn hệ số sức địch m (máu nhân m^1.2, công nhân m^0.8) để độ khó Thường qua được 76%
fn do_bi(s: &State, i: usize) {
    use crate::bicanh::*; let lan = 60; let di = |d: usize, m: (f64, f64)| { BXT.with(|t| t.set(m)); let mut w = 0; let (mut tr, mut tang) = (0.0, 0.0); for h in 0..lan { let (mut b, doi) = s.bi_thu(i, 0, d, h * 7919 + i as u64); if b.tu_di(&doi, false) { w += 1; } tr += b.tran as f64; tang += b.di.len() as f64; } BXT.with(|t| t.set((1.0, 1.0))); (w as f64 / lan as f64, tr / lan as f64, tang / lan as f64) };
    let k: Vec<String> = (0..5).map(|d| { let (w, t, g) = di(d, (1.0, 1.0)); format!("{} {:.0}% ({:.1} trận, tầng {:.1})", DK[d].0, w * 100.0, t, g) }).collect(); let d3: String = s.team_a().iter().map(|&j| { let f = &s.fish[j]; let b = f.bst(); format!("{}{}p{} m{:.0} c{:.0} l{:.0} {}; ", f.le, f.cg, f.rk(), b[0], b[1], b[2], crate::battle::sk_set(f).join("+")) }).collect(); let mut o = format!("== bí cảnh {:>2} {:<14} {} | {}", i + 1, LU[i].t, k.join(", "), d3);
    if std::env::var("MP_BI").as_deref() == Ok("2") { let (mut lo, mut hi) = (0.25f64, 4.0f64); for _ in 0..7 { let m = (lo * hi).sqrt(); if di(1, (m.powf(1.2), m.powf(0.8))).0 >= 0.76 { lo = m; } else { hi = m; } } o += &format!("  he {:.3}", (lo * hi).sqrt()); } println!("{}", o);
}
/// boss chương, boss thế giới, niết bàn
fn danh_truyen(s: &mut State, ba: &[String], thua: &mut u32) -> f64 {
    let mut t = 0.0; if s.ch_san() && *thua < 2 && !s.team_a().is_empty() { let i = s.chi(); s.cho_doi_an(); if std::env::var("MP_BI").is_ok() && s.st.get("mp_bi").copied().unwrap_or(-1.0) != i as f64 { s.st.insert("mp_bi".into(), i as f64); do_bi(s, i); } if std::env::var("MP_DO").is_ok() && s.st.get("mp_do").copied().unwrap_or(-1.0) != i as f64 { s.st.insert("mp_do".into(), i as f64); let dich = if chuong::la_tg(i) { 0.45 } else { 0.62 }; let l: Vec<String> = [0.5, 0.65, 0.8, 1.0].iter().map(|a| { let thu = |h: f64| { let mut w = 0; let mut tg = 0.0; for _ in 0..30 { let mut b = tran_trum(i, doi(s), 0.0); for u in b.u.iter_mut().filter(|u| u.foe) { u.hp *= h; u.max = u.hp; u.atk *= a; u.lin *= a; } let (ok, d) = danh(b); if ok { w += 1; } tg += (d - 2.5) * 2.0; } (w as f64 / 30.0, tg / 30.0) }; let (mut lo, mut hi) = (0.2f64, 14.0f64); for _ in 0..7 { let m = (lo * hi).sqrt(); if thu(m).0 >= dich { lo = m; } else { hi = m; } } let h = (lo * hi).sqrt(); let (w, t) = thu(h); format!("a{} h{:.2} {:.0}%/{:.0}s", a, h, w * 100.0, t) }).collect(); println!("== đo chương {:>2}: {}", i + 1, l.join("  ")); }
        let dd = doi(s); let he = trum_suc(i, &dd, s.trum_thuong(i)); let mut b = tran_trum(i, dd, s.trum_thuong(i)); suc::nhan(&mut b, he.0, he.1); b.quan = s.quan(); b.tto = s.tt_moi(); let (ok, d) = danh_x(&mut b); if let Some(q) = b.tto.as_ref().filter(|q| q.t >= 0.0) { s.tt_dung(q.i); } t += d + 25.0; s.st_add("mp_danh", 1.0); if ok { let l = s.team.clone(); s.mb_loot(i, &l); s.ch_thang(i); s.ch_nhan(); } else { *thua += 1; let con = b.u.iter().find(|u| u.foe && u.boss).map_or(1.0, |u| u.hp / u.max); s.trum_thua(i, con); } }
    // bí cảnh: Di Tích vùng cao nhất còn thiếu sao mà có cơ hội từ một nửa; hết thì luân phiên các cửa, chọn độ khó cao nhất còn thắng được
    for n in 0..crate::bicanh::LUOT { use crate::bi_loai::*; if s.max_cg() < 2 || s.bi_con() == 0 || s.team_a().is_empty() { break; } s.cho_doi_an(); let duoc = |s: &State, i: usize, k: usize, d: usize, du: usize| s.bi_khoa(i, k, d).is_none() && (0..8u64).filter(|h| { let (mut b, doi) = s.bi_thu(i, k, d, h * 31 + 7); b.tu_di(&doi, false) }).count() >= du;
        let mut chon = (0..=s.chi()).rev().filter(|&i| s.dv_sao(i) < 5).take(9).find(|&i| duoc(s, i, DI, s.dv_sao(i) as usize, 4)).map(|i| (i, DI, s.dv_sao(i) as usize)); if chon.is_none() || n >= 3 { let k = [BAO, BINH, THU, TINH, DUOC][((n + so_ngay() as u32) % 5) as usize]; let l: Vec<(usize, usize)> = (0..=s.chi()).rev().take(5).flat_map(|i| (0..s.dv_sao(i) as usize).rev().map(move |d| (i, d))).filter(|&(_, d)| k != BAO || d >= 2).collect(); let mut l = l; l.sort_by(|a, b| { let g = |x: &(usize, usize)| crate::bicanh::DK[x.1].3 * 1.15f64.powi(x.0 as i32); g(b).partial_cmp(&g(a)).unwrap() }); if let Some(x) = l.into_iter().take(6).find(|&(i, d)| duoc(s, i, k, d, 6)) { chon = Some((x.0, k, x.1)); } }
        let Some((i, k, d)) = chon else { break }; if k != DI && d <= QUET_D && (d as u8) < s.bi_qua(i, k) { s.bi_quet(i, k, d); s.st_add("mp_biq", 1.0); t += 5.0; } else { if !s.bi_vao(i, k, d) { break; } let doi = s.bi_doi(); let w = s.bi.as_mut().unwrap().tu_di(&doi, false); let n = s.bi.as_ref().unwrap().tran; t += 25.0 + n as f64 * 16.0; s.st_add(if w { "mp_biw" } else { "mp_bil" }, 1.0); s.bi_ket(); }
        for b in 1..=8 { let r = s.bo_hang(); while s.bo_manh(b) >= GHEP[r] { let o = (0..6).find(|&o| !s.bag.iter().chain(s.fish.iter().flat_map(|f| f.eq.values())).any(|e| e.b as usize == b && e.i == o && e.r >= r)).unwrap_or(0); s.bo_ghep(b, o, r); } } }
    if s.max_cg() >= 8 && s.tg_con() > 0 && s.tg_mat() < 1.0 && !s.team_a().is_empty() { s.tg_ngay(); s.cho_doi_an(); let dd = doi(s); s.tg_do(&dd); let mut b = s.tg_tran(dd); let mut d = 0.0; while b.end == 0 && d < 80.0 { b.cut.0 = 0.0; b.step(0.05, true); d += 0.05; } let mx = b.u.iter().find(|u| u.boss).map_or(1.0, |u| u.max); s.tgd.n += 1; s.st_add("tg", 1.0); let l = s.team.clone(); let p = s.tg_xong(b.tg.unwrap_or(0.0), mx, &l); s.st_add("mp_tg", p); for j in 0..5 { s.tg_nhan(j); } t += d / 2.0 + 3.0; }
    // niết bàn: con không ở đội chính, đủ điều kiện thì thử, đeo đồ tốt nhất
    if let Some(i) = (0..s.fish.len()).find(|&i| !ba.contains(&s.fish[i].id) && s.nb_ok(i)) { s.equip_best(i); if let Some(b) = s.nb_vao(i) { let (ok, d) = danh(b); t += d; if ok { s.rebirth(i); } else { s.nb_thua(i); s.st_add("mp_nbt", 1.0); } } s.unequip(i); }
    t
}
/// thiên y: đủ Thiên Ti thì may bộ cao nhất may được nếu hơn bộ đang có, ba con trong đội mặc ba bộ tốt nhất
fn mac_dep(s: &mut State, ba: &[String]) {
    use crate::skin::*; let ds = |s: &State| { let mut l: Vec<usize> = (0..SY.len()).filter(|&j| s.sy.contains_key(SY[j].k)).collect(); l.sort_by(|a, b| cong(*b, s.sy[SY[*b].k]).partial_cmp(&cong(*a, s.sy[SY[*a].k])).unwrap()); l };
    loop { let co = ds(s); let kem = co.get(2).map_or(0.0, |&j| cong(j, s.sy[SY[j].k])); let Some(j) = (0..SY.len()).rev().find(|&j| !s.sy.contains_key(SY[j].k) && s.sy_dk(j).1 && s.ti >= GIA[SY[j].b] && BAC[SY[j].b].1 > kem) else { break }; s.sy_mua(j); s.st_add("mp_sy", 1.0); }
    for (n, j) in ds(s).into_iter().take(3).enumerate() { if let Some(i) = ba.get(n).and_then(|id| s.find(id)) { if s.fish[i].ao != SY[j].k { s.sy_mac(i, j); } } }
}
/// một giây trong game, giống App::update
fn giay(s: &mut State, k: u32) {
    for f in s.fish.iter_mut() { if away(f) { continue; } f.hg = (f.hg - 0.14).max(0.0); f.joy = (f.joy - 0.12 * (1.0 - 0.12 * f.bl() as f32)).max(0.0); if f.ill == "bung" { f.ill.clear(); } }
    for i in 0..s.fish.len() { if away(&s.fish[i]) { continue; } let rt = s.exp_rate(i); State::add_exp(&mut s.fish[i], rt); }
    s.sect_tick(); s.new_day(); s.push_mods(); s.settle(); s.hunt_tick(1.0); if k % 4 == 0 { s.auto_send(); }
}
/// đánh một trận, trả về (thắng, giây chơi ở tốc độ x2)
fn danh(mut b: Battle) -> (bool, f64) { danh_x(&mut b) }
fn danh_x(b: &mut Battle) -> (bool, f64) { let mut t = 0.0; while b.end == 0 && t < 200.0 { b.cut.0 = 0.0; b.step(0.05, true); t += 0.05; } (b.end == 1, t / 2.0 + 2.5) }
fn doi(s: &State) -> Vec<Fish> { s.team_a().iter().map(|&i| s.fish[i].clone()).collect() }
fn cp3(s: &State) -> f64 { let mut v: Vec<f64> = s.fish.iter().map(|f| f.cp()).collect(); v.sort_by(|a, b| b.partial_cmp(a).unwrap()); v.iter().take(3).sum() }

/// Linh Noãn Đài như người chơi thường làm: nhắm loài của con yếu phẩm nhất đội, quay khi dư, ghép đôi, ép phẩm khi đủ
fn gom_noan(s: &mut State, ba: &[String]) {
    if let Some(i) = ba.iter().filter_map(|x| s.find(x)).filter(|&i| vs(&sp(&s.fish[i].k)["src"]) != "mu").min_by_key(|&i| s.fish[i].rk()) { s.gn = s.fish[i].k.clone(); }
    while s.ngoc > 80.0 && s.ga_quay(false, 1).is_ok() {} let (x, g) = crate::gacha::gia_da(s.max_tier()); while s.ga_da_con() > 0 && s.bal(g) > x * 6.0 { if s.ga_quay(true, 1).is_err() { break; } }
    if std::env::var("MP_KEP").is_ok() { return; }
    let co = |s: &State, k: &str, r: usize| s.fish.iter().any(|f| ba.contains(&f.id) && f.k == k && f.rk() == r);
    for (k, r, n) in s.kn_ds().into_iter().rev() { let giu = if co(s, &k, r) { 1 } else { 0 }; for _ in 0..(n.saturating_sub(giu)) / 2 { let _ = s.kn_ghep(&k, r); } }
    // viên phẩm cao hơn con yếu nhất nhà thì ấp
    if let Some((k, r, _)) = s.kn_ds().into_iter().next() { let m = ba.iter().filter_map(|x| s.find(x)).map(|i| s.fish[i].rk()).min().unwrap_or(0); if r > m && s.fish_room() && s.room() { let _ = s.kn_ap(&k, r); } }
    for id in ba { if let Some(i) = s.find(id) { if s.ep_can(i).iter().all(|(k, t, n)| s.vk_co_(k, *t) - n >= s.vk_giu(k, *t)) && s.ep_lam(i) == Ok(true) { s.st_add("mp_ep", 1.0); } } }
}
thread_local! { /// tổng vật liệu kiếm được trong mô phỏng, theo loại và phẩm
    pub static THU_NHAP: std::cell::RefCell<std::collections::BTreeMap<(String, usize), i64>> = Default::default(); }
#[test]
#[ignore]
fn mo_phong() {
    if std::env::var("MP_KVK").is_ok() { crate::loaikiep::VK_TAT.with(|v| v.set(true)); }
    let p = kieu(); macroquad::rand::srand(std::env::var("MP_HAT").ok().and_then(|v| v.parse().ok()).unwrap_or(7)); let t0 = 1.8e12; GIO_GIA.with(|g| g.set(t0)); let mut s = State::default(); s.fixup(); s.tut = Some(99); let mut gio_choi = 0.0f64; let mut moc: Vec<String> = vec![]; let mut cu = (0u32, 0u32); let mut chm: Vec<String> = vec![]; let mut cch = 0u32; let mut cda = 0.0; let dat = |t: f64| GIO_GIA.with(|g| g.set(t));
    for d in 0..p.ngay {
        for (_pi, &h) in p.gio.iter().enumerate() {
            let bd = t0 + (d as f64 * 24.0 + h) * 3.6e6; dat(bd); s.away(); s.new_day(); let mut con = p.phut * 60.0; gio_choi += p.phut / 60.0; let mut k = 0u32; let mut now = bd; let mut thua_ai = false; let mut thua_th = false; let mut thua_tb = false; let mut lan = 0; let mut thua_ch = 0u32; let mut thua_vd = false;
            while con > 0.0 {
                // việc nhà mỗi 60 giây
                if k % 60 == 0 {
                    s.login(); for i in 0..s.day.q.clone().len() { let q = s.day.q[i]; s.dq_claim(q); } for i in 0..t("ACH").as_array().unwrap().len() { s.ach_claim(i); }
                    s.ch_mo(); if let Some(m) = s.ch_kiem() { if std::env::var("MP_DAU").is_ok() { println!("phút {:>6.1}: chương {}, {}", gio_choi * 60.0 - con / 60.0, s.ch + 1, m); } }
                    s.mo_take(); let mt = s.max_tier(); s.mo.t = (1..mt).rev().find(|&t| s.has("khoang", t) < s.vk_giu("khoang", t)).unwrap_or(mt); let mt = s.mo.t; let mut v: Vec<usize> = (0..s.fish.len()).filter(|&i| !away(&s.fish[i]) && s.fish[i].tier() >= mt).collect(); v.truncate(s.mo_slot()); s.mo.m = v.iter().map(|&i| s.fish[i].id.clone()).collect(); if s.mo.ts <= 0.0 { s.mo.ts = now; }
                    for i in 0..s.vuon.len() { if s.vuon[i].t.is_some() && s.vuon[i].e <= now { s.reap(i); s.st_add("hai", 1.0); } if s.vuon[i].t.is_none() { let mt = (1..mt).rev().find(|&t| s.has("thao", t) < s.vk_giu("thao", t)).unwrap_or(mt); let g = GT[mt]; let x = State::seed_x(mt); if s.pay_l(x, g) { s.plant(i, mt); s.st_add("gieo", 1.0); s.water(i); } } }
                    let ds: Vec<usize> = (0..s.fish.len()).filter(|&i| !away(&s.fish[i])).collect(); s.cho_an_ds(&ds, 90.0);
                    // con trong đội đầy cấp mà thiếu nguyên liệu hộ kiếp thì mua ở Thương hội, mỗi ngày có hạn
                    for i in 0..s.fish.len() { if !s.fish[i].full9() || !s.team.contains(&s.fish[i].id) || s.vk_du(i) { continue; } for (k, t, n) in s.vk_can(i) { let thieu = n - s.vk_co_(k, t); if thieu > 0 && s.bal(GT[t]) > State::buy_x(k, t) * thieu as f64 * 2.0 && s.mua(k, t, thieu) { s.st_add("mp_mua", thieu as f64); con -= thieu as f64 / 5.0; } } }
                    s.dot_pha_het(true);
                    // luyện đan: phá cảnh cho con sắp độ kiếp, tu vi cho con mạnh nhất
                    for i in [2usize, 1] { if s.rc_ok(i, mt) && crate::economy::RCP[i].2.iter().all(|(k, n)| s.has(k, mt) - n >= s.vk_giu(k, mt)) { s.rc_pay(i, mt); s.rc_give(i, mt, 3); s.st_add("lo", 1.0); s.st_add("dan", 3.0); con -= 14.0; } }
                    let mut l: Vec<usize> = (0..s.fish.len()).filter(|&i| !away(&s.fish[i])).collect(); l.sort_by(|a, b| s.fish[*b].cp().partial_cmp(&s.fish[*a].cp()).unwrap()); if let Some(&i) = l.first() { while s.has("tu", mt) > 0 && !s.fish[i].full9() { s.use_pill(i, "tu", mt); } if s.fish[i].full9() && s.has("pha", mt) > 0 && s.fish[i].hk == 0 { s.use_pill(i, "pha", mt); } }
                    // đội: ba con mạnh nhất, giữ ở nhà; còn lại đi lịch luyện
                    let mut l: Vec<usize> = (0..s.fish.len()).collect(); l.sort_by(|a, b| s.fish[*b].cp().partial_cmp(&s.fish[*a].cp()).unwrap()); let ba: Vec<String> = l.iter().take(3).map(|&i| s.fish[i].id.clone()).collect(); for id in &ba { let i = s.find(id).unwrap(); if s.fish[i].tk == "map" { s.recall(i, ""); s.fish[i].ah = Some(0); } } s.team = ba.clone(); for &i in l.iter().take(3) { s.equip_best(i); }
                    if std::env::var("MP_KSK").is_err() { mac_dep(&mut s, &ba); }
                    for i in 0..s.fish.len() { if !ba.contains(&s.fish[i].id) && !away(&s.fish[i]) && s.fish[i].cg > 0 { s.fish[i].ah = Some(1); } }
                    // sinh sản và nở; hồ đầy thì tiễn con yếu nhất
                    while let Some(i) = (0..s.eggs.len()).find(|&i| s.eggs[i].t <= now) { if s.no_trung(i).is_none() { let y = (0..s.fish.len()).filter(|&j| !ba.contains(&s.fish[j].id) && !away(&s.fish[j])).min_by(|a, b| (s.fish[*a].rk(), s.fish[*a].lv).cmp(&(s.fish[*b].rk(), s.fish[*b].lv))); match y { Some(j) => { s.sell(j); } None => break } } }
                    let c: Vec<usize> = { let mut c: Vec<usize> = (0..s.fish.len()).filter(|&i| s.fish[i].why().is_empty()).collect(); c.sort_by_key(|&i| 6 - s.fish[i].rk()); c }; if c.len() >= 2 { let x = price(&s.fish[c[0]], &s.fish[c[1]]); if s.xu > x * 2.0 && s.room() { s.ket(c[0], c[1], x); } }
                    // con ngoài đội đã đủ sức thì cho phi thăng, nhận quà của tiên tổ
                    if std::env::var("MP_KPT").is_err() { while s.fish.len() > 6 { let Some(i) = (0..s.fish.len()).filter(|&i| !ba.contains(&s.fish[i].id) && s.fish[i].cg >= crate::final_::PTC).max_by_key(|&i| State::pt_td(&s.fish[i])) else { break }; if s.fish[i].tk == "map" { s.recall(i, ""); } if s.ascend(i).is_none() { break; } } if s.pt_ngay() >= 1.0 { s.pt_nhan(); } }
                    if s.fish.len() < 5 && s.xu > 400.0 && s.fish_room() { s.xu -= 120.0; let mut f = Fish::new("vang"); f.tk = "chinh".into(); s.fish.push(f); }
                    if s.xu > s.expand_cost() * 2.0 && s.cap < 12 { s.xu -= s.expand_cost(); s.cap += 1; }
                    // xây động phủ khi dư gấp ba
                    for i in 0..DL.len() { if s.xu > s.dl_x(i) * 3.0 && s.ngoc >= s.dl_n(i) * 2.0 { s.dl_up(i); } } for q in ["qc", "mt", "dt"] { let l = s.rs(q) as usize; if l < 5 && s.xu > RC5[l] * 3.0 { s.research(q); } }
                    // ngọc: niết bàn con phẩm thấp đã cao cấp, dư thì xoa đèn
                    gom_noan(&mut s, &ba);
                    if std::env::var("MP_KDT").is_err() && s.max_cg() >= 3 && s.dt_con() < 1.0 { for g in (0..4).rev() { let c = s.dt_gia(g); let n = if s.bal(g) >= c * 24.0 * 2.5 { 24.0 } else if s.bal(g) >= c * 8.0 * 2.5 { 8.0 } else { continue }; let _ = s.dt_them(g, n); *s.st.entry("mp_dt".into()).or_insert(0.0) += n * TR_G[g]; break; } }
                    if std::env::var("MP_KNH").is_err() && s.max_cg() >= 3 { for i in 0..3 { while s.nh_gia(i).map_or(false, |c| s.bal(crate::daitran::NH[i].1) >= c * 1.5) { let _ = s.nh_len(i); } } }
                    con -= lam_viec(&mut s, &ba); con -= danh_truyen(&mut s, &ba, &mut thua_ch);
                    if std::env::var("MP_KVD").is_err() && s.max_cg() >= 6 { s.qd_fix(); if s.db.is_none() { s.db = Some(crate::deba::Db { n: "A".into(), p: "B".into(), tp: "dao".into() }); } while s.bn >= s.ao_x() { s.bn -= s.ao_x(); s.ao += 1; }
                        for _ in 0..2 { let Some(j) = s.cv_ke() else { break }; if thua_vd || doi(&s).is_empty() || s.cp_doi() < s.cv_can(j) * 0.95 { break; } s.cho_doi_an(); let mut b = crate::chuvd::tran(j, doi(&s), s.cv_trai(j)); b.quan = s.quan(); b.tto = s.tt_moi(); let (ok, d) = danh_x(&mut b); if let Some(q) = b.tto.as_ref().filter(|q| q.t >= 0.0) { s.tt_dung(q.i); } con -= d + 20.0; s.st_add("mp_vd", 1.0); if ok { s.cv_thang(j); s.wd[j].c = "ve".into(); chm.push(format!("vị diện {:>2} hạ ngày {:>5.1} ({:>4.1} giờ), cg {}, đội {} / cần {}", j + 1, (now - t0) / 864e5, gio_choi, s.max_cg(), fmt_num(s.cp_doi()), fmt_num(can::CHU[j]))); } else { thua_vd = true; } }
                        while s.cv_ke().is_none() && s.lvo_con() > 0 && !doi(&s).is_empty() { *s.day.ok.entry("lvo".into()).or_insert(0) += 1; s.lvo_thang(9); con -= 40.0; } }
                    // đánh: mỗi phút tối đa vài trận
                    for _ in 0..6 { if thua_ai || doi(&s).is_empty() || s.ai >= 225 { break; } s.cho_doi_an(); let n = s.ai; let (ok, t) = danh(Battle::new_ai(ai_c(n).min(45), n % 5, doi(&s))); con -= t; for i in s.team_a() { s.fish[i].hg -= 4.0; } if ok { s.ai_win(ai_c(n).min(45), n % 5, false); } else { thua_ai = true; } }
                    for _ in 0..3 { if thua_tb || doi(&s).is_empty() || s.nhat() { break; } let ta: f64 = doi(&s).iter().map(|f| f.cp()).sum(); let ho: f64 = s.tb_doi().iter().map(cp_u).sum(); if ta < ho * 0.75 { break; } let (ok, t) = danh({ let mut b = Battle::with_foes(0, doi(&s), s.tb_doi(), None); b.hkd = true; b }); con -= t; if ok { s.tb_thang(); } else { thua_tb = true; } }
                    for _ in 0..4 { if thua_th || s.team_fish().is_empty() { break; } let fs: Vec<Fish> = s.team_fish().iter().map(|&i| s.fish[i].clone()).collect(); let (ok, t) = danh(Battle::new(s.th + 1, fs)); con -= t; if ok { s.th += 1; let x = s.st_pay(40.0 + s.th as f64 * 12.0); s.xu += x; if s.th % 5 == 0 { s.ngoc += 4.0; } if r() < 0.45 { let e = mk_eq(((s.th as f64 / 14.0) as usize).min(6)); s.bag.push(e); } } else { thua_th = true; } }
                    if s.bag.len() > 40 { s.bag.sort_by(|a, b| b.v.partial_cmp(&a.v).unwrap()); s.bag.truncate(30); }
                    lan += 1; let _ = lan;
                }
                giay(&mut s, k); k += 1; con -= 1.0; now += 1000.0; dat(now);
                if s.ch > cch { chm.push(format!("chương {:>2} xong ngày {:>5.1} ({:>4.1} giờ), cg {}, thử boss {} lần, CP3 {} / boss {}", s.ch, (now - t0) / 864e5, gio_choi, s.max_cg(), s.st.get("mp_danh").copied().unwrap_or(0.0) - cda, fmt_num(cp3(&s)), fmt_num(boss_cp(s.ch as usize - 1)))); cch = s.ch; cda = s.st.get("mp_danh").copied().unwrap_or(0.0); }
                let m = (s.max_cg(), s.tb / 5); if m.0 > cu.0 && [1, 3, 6, 9, 13, 18, 19, 24, 29, 34, 39, 42, 45].iter().any(|&c| c > cu.0 && c <= m.0) { moc.push(format!("ngày {:>5.1} ({:>5.1} giờ chơi): {} (cảnh giới {}), ải {}, tháp {}, tông {}, CP3 {}", (now - t0) / 864e5, gio_choi, cg_name(m.0), m.0, s.ai, s.th, s.tb, fmt_num(cp3(&s)))); } cu.0 = cu.0.max(m.0);
            }
            // hết phiên: gửi cả đội đi lịch luyện, chỗ nào còn trống thì con mạnh trước
            let ba = s.team.clone(); let mut ds: Vec<usize> = (0..s.fish.len()).filter(|&i| s.fish[i].tk == "map").collect(); ds.sort_by(|a, b| s.fish[*a].cp().partial_cmp(&s.fish[*b].cp()).unwrap()); let mut thua: Vec<usize> = ds.into_iter().take((s.hunters() + 3).saturating_sub(s.h_max())).collect(); while let Some(i) = thua.pop() { s.recall(i, ""); }
            for id in &ba { if let Some(i) = s.find(id) { if !s.fish[i].full9() && s.hunters() < s.h_max() && s.fish[i].cg > 0 { let b = s.best_map(&s.fish[i]); s.fish[i].ah = Some(1); s.send(i, b); } } }
            s.t = now;
        }
        let rks: Vec<String> = { let mut v: Vec<&Fish> = s.fish.iter().collect(); v.sort_by(|a, b| b.cp().partial_cmp(&a.cp()).unwrap()); v.iter().take(3).map(|f| format!("c{}p{}", f.cg, f.rk())).collect() };
        if std::env::var("MP_VL").is_ok() { let l: Vec<String> = ["thao", "khoang", "yd", "hon"].iter().map(|k| format!("{} {}", k, (0..7).map(|t| { let x = THU_NHAP.with(|m| m.borrow().get(&(k.to_string(), t)).copied().unwrap_or(0)); format!("{}({})", x, s.has(k, t)) }).collect::<Vec<_>>().join(" "))).collect(); println!("VL ngày {} cg {}: {}", d + 1, s.max_cg(), l.join(" | ")); }
        if d < 7 || d % 5 == 4 { println!("== hết ngày {:>2}: cg {:>2}, ải {:>3}, tháp {:>3}, tông {:>2} (hạng {}), cá {} [{}], CP3 {}, xu {}, trung {}, thượng {}, tiên {}, ngọc {}, tông cấp {}, ch {} ({}/4), lửa {}, nb {}+{}, bí {}/{}/{} sao {}, tg {:.0}%, ti {:.0} áo {}, trận {:.0} giờ {} nhãn {:?}, cờ {} ao {}, tiên tổ {} duyên {}", d + 1, s.max_cg(), s.ai, s.th, s.tb, s.hang(), s.fish.len(), rks.join(" "), fmt_num(cp3(&s)), fmt_num(s.xu), fmt_num(s.bal(1)), fmt_num(s.bal(2)), fmt_num(s.bal(3)), fmt_num(s.ngoc), s.lv, s.ch, s.nv_so(), s.nbh, s.st.get("nb").copied().unwrap_or(0.0), s.st.get("mp_nbt").copied().unwrap_or(0.0), s.st.get("mp_biw").copied().unwrap_or(0.0), s.st.get("mp_bil").copied().unwrap_or(0.0), s.st.get("mp_biq").copied().unwrap_or(0.0), s.dvt.iter().map(|x| *x as u32).sum::<u32>(), s.st.get("mp_tg").copied().unwrap_or(0.0) / (d + 1) as f64, s.ti, s.fish.iter().filter(|f| !f.ao.is_empty()).map(|f| f.ao.clone()).collect::<Vec<_>>().join("+"), s.st.get("mp_dt").copied().unwrap_or(0.0), s.dt_chay().map_or("tắt".into(), |g| format!("phẩm {}", g)), s.dtn, s.co_n(), s.ao, s.pt.len(), s.tdu); if s.chx == 1 { println!("      còn: {}", (0..4).filter(|&j| s.chq & 1 << j == 0).map(|j| { let (v, n) = s.nv_tien(j); format!("{} {}/{}", chuong::CH[s.chi()].nv[j].t, v, n) }).collect::<Vec<_>>().join("; ")); } }
    }
    for m in moc { println!("{}", m); } for m in chm { println!("{}", m); }
    if std::env::var("MP_VL").is_ok() { crate::loaikiep::VK_GHI.with(|v| { let v = v.borrow(); for c in 1..45u32 { for d in [true, false] { let l: Vec<&(u32, bool, [i64; 4])> = v.iter().filter(|x| x.0 == c && x.1 == d).collect(); if l.is_empty() { continue; } let g = |k: usize| { let mut a: Vec<i64> = l.iter().map(|x| x.2[k]).collect(); a.sort(); format!("{}/{}/{}", l[0].2[k], a[0], a[a.len() / 2]) }; println!("KV cg {:>2} {} {:>3} lần | thảo {} | khoáng {} | yêu đan {} | yêu hồn {}", c, if d { "đội" } else { "nhà" }, l.len(), g(0), g(1), g(2), g(3)); } } }); }
}
/// bảng chiến lực: quân ải, tông bảng theo cảnh giới
#[test]
#[ignore]
fn bang_luc() { for c in (1..=45).step_by(4) { let a: f64 = ai_foes(c, 3).iter().map(cp_u).sum(); let b: f64 = ai_foes(c, 4).iter().map(cp_u).sum(); println!("cg {:>2}: ải cửa 4 {:>8}, cửa 5 {:>8}", c, fmt_num(a), fmt_num(b)); } for (i, s) in tongbang::TONG.iter().enumerate() { println!("tông {:>2} hạng {:>5} c{:>2} {:<12} {:>8} (người 1: máu {:.0} công {:.0})", i, s.h, s.c, tongbang::DT[s.t].0, fmt_num(tongbang::tb_foes(i, 1.0).iter().map(cp_u).sum()), tongbang::tb_foes(i, 1.0)[0].hp, tongbang::tb_foes(i, 1.0)[0].atk); } }
/// sức đội cần có (nhân vào máu, công, linh lực của đội chuẩn) để thắng một nửa số trận, dùng so hai bản game: DO_X50=1 cargo test do_x50 -- --ignored --nocapture
#[test]
#[ignore]
fn do_x50() {
    macroquad::rand::srand(17);
    let doi = |cg: u32, m: usize| -> Vec<Fish> { let le = [["kim", "moc", "thuy"], ["hoa", "tho", "moc"], ["thuy", "hoa", "kim"], ["moc", "moc", "tho"]][m % 4]; ["koi", "rong", "map"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.id = format!("d{}", j); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.pn = "hien".into(); f.s = vec![60.0; 6]; f.le = le[j].into(); f.le2 = String::new(); f.g = Some(crate::fx::demo_gene(k, (cg / 9) as usize, "scale", "", 0.0)); if cg >= 8 { f.hm = Some(Hm { k: ["giaol", "ho", "tuoc"][j].into(), l: (cg / 4).min(12) }); } f }).collect() };
    let thang = |mk: &dyn Fn(Vec<Fish>) -> Battle, cg: u32, x: f64, n: usize| -> f64 { let mut w = 0.0; for i in 0..n { let mut b = mk(doi(cg, i)); for u in b.u.iter_mut().filter(|u| !u.foe) { u.max *= x; u.hp = u.max; u.atk *= x; u.lin *= x; } let mut k = 0; while b.end == 0 && k < 3000 { b.cut.0 = 0.0; b.step(0.05, true); k += 1; } if b.end == 1 { w += 1.0; } } w / n as f64 };
    let tim = |mk: &dyn Fn(Vec<Fish>) -> Battle, cg: u32| -> f64 { let (mut lo, mut hi) = (0.05f64, 60.0f64); for _ in 0..9 { let m = (lo * hi).sqrt(); if thang(mk, cg, m, 48) >= 0.5 { hi = m; } else { lo = m; } } (lo * hi).sqrt() };
    let in_ = |ten: &str, l: Vec<(String, f64)>| println!("X50 {}: {}", ten, l.iter().map(|(a, b)| format!("{}={:.2}", a, b)).collect::<Vec<_>>().join(" "));
    in_("boss", (0..25).map(|i| (format!("{}", i + 1), tim(&|d| tran_trum(i, d, 0.0), MP[i].b.max(1)))).collect());
    in_("ai", [3u32, 8, 13, 18, 23, 28, 33, 38, 43].iter().flat_map(|&c| [2u32, 4].iter().map(move |&s| (c, s))).map(|(c, s)| (format!("{}.{}", c, s), tim(&|d| Battle::new_ai(c, s, d), c))).collect());
    in_("thap", [20u32, 45, 63, 110, 185, 270, 390, 520].iter().map(|&n| (format!("{}", n), tim(&|d| Battle::new(n, d), (n / 12).min(45)))).collect());
    in_("tong", [3usize, 7, 12, 18, 23, 28, 33, 36].iter().map(|&i| (format!("{}", i), { let c = tongbang::TONG[i].c; tim(&|d| danh_tong(i, d), c) })).collect());
}
/// Sinh src/can.rs: chiến lực đội cần có để đánh năm ăn năm thua với từng boss, cửa ải, tông môn, tầng tháp, bí cảnh. Đó là con số "chiến lực" ghi cạnh đối thủ (sosuc.rs).
/// Chiến lực cộng thô của boss gấp 2 tới 6 lần con số này vì boss dày máu mà chỉ có một mình. Đổi luật đánh hay sức địch thì chạy lại: QD_RA=src/can.rs <bản thử> quy_doi --ignored
#[test]
#[ignore]
fn quy_doi() {
    macroquad::rand::srand(17); use std::fmt::Write;
    let doi = |cg: u32, m: usize| -> Vec<Fish> { let le = [["kim", "moc", "thuy"], ["hoa", "tho", "moc"], ["thuy", "hoa", "kim"], ["moc", "moc", "tho"]][m % 4]; ["koi", "rong", "map"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.id = format!("d{}", j); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.pn = "hien".into(); f.s = vec![60.0; 6]; f.le = le[j].into(); f.le2 = String::new(); f.g = Some(crate::fx::demo_gene(k, (cg / 9) as usize, "scale", "", 0.0)); if cg >= 8 { f.hm = Some(Hm { k: ["giaol", "ho", "tuoc"][j].into(), l: (cg / 4).min(12) }); } f }).collect() };
    let cp_x = |cg: u32, x: f64| -> f64 { (0..4).map(|m| doi(cg, m).iter().map(|f| { let b = f.bst(); ((b[0] * 0.25 + b[1] * 4.0 + b[2] * 3.0) * x + b[3]) * crate::linhvan::cp_them(f) }).sum::<f64>()).sum::<f64>() / 4.0 };
    let thang = |mk: &dyn Fn(Vec<Fish>) -> Battle, cg: u32, x: f64, n: usize| -> f64 { let mut w = 0.0; for i in 0..n { let mut b = mk(doi(cg, i)); for u in b.u.iter_mut().filter(|u| !u.foe) { u.max *= x; u.hp = u.max; u.atk *= x; u.lin *= x; } let mut k = 0; while b.end == 0 && k < 3000 { b.cut.0 = 0.0; b.step(0.05, true); k += 1; } if b.end == 1 { w += 1.0; } } w / n as f64 };
    let tim = |mk: &dyn Fn(Vec<Fish>) -> Battle, cg: u32| -> f64 { let (mut lo, mut hi) = (0.05f64, 300.0f64); for _ in 0..12 { let m = (lo * hi).sqrt(); if thang(mk, cg, m, 96) >= 0.5 { hi = m; } else { lo = m; } } cp_x(cg, (lo * hi).sqrt()) };
    // làm mịn (trung bình nhân ba ô kề), rồi bắt tăng dần để ải sau không bao giờ ghi yếu hơn ải trước
    // làm mịn riêng từng giới, để bước nhảy giữa hai giới không bị san phẳng
    let min_g = |v: &[f64], rong: usize, cg: &dyn Fn(usize) -> u32| -> Vec<f64> { let n = v.len(); let g = |i: usize| crate::economy::gioi_c(cg(i)); let mut o: Vec<f64> = (0..n).map(|i| { let l: Vec<f64> = (i.saturating_sub(rong)..=(i + rong).min(n - 1)).filter(|&j| g(j) == g(i)).map(|j| (v[j] / gv(cg(j))).ln()).collect(); (l.iter().sum::<f64>() / l.len() as f64).exp() * gv(cg(i)) }).collect(); for i in 1..n { o[i] = o[i].max(o[i - 1] * 1.01); } o };
    let min_ = |v: &[f64], rong: usize| -> Vec<f64> { let n = v.len(); let mut o: Vec<f64> = (0..n).map(|i| { let (a, b) = (i.saturating_sub(rong), (i + rong).min(n - 1)); ((a..=b).map(|j| v[j].ln()).sum::<f64>() / (b - a + 1) as f64).exp() }).collect(); for i in 1..n { o[i] = o[i].max(o[i - 1] * 1.01); } o };
    let tron = |x: f64| { let k = 10f64.powi((x.max(1.0).log10().floor() as i32 - 2).max(0)); (x / k).round() * k }; let hang = |v: &[f64]| v.iter().map(|x| format!("{:.1}", tron(*x))).collect::<Vec<_>>().join(", ");
    // bí cảnh: cả chuyến bảy tầng, đội mạnh yếu theo tư chất
    let bi = |i: usize, d: usize| -> f64 { let cg = MP[i].b.max(1); let mk = |x: f64, m: usize| -> Vec<Fish> { let mut l = doi(cg, m); for f in l.iter_mut() { for k in [0usize, 1, 3] { f.s[k] = 60.0 * x; } } l }; let (mut lo, mut hi) = (0.05f64, 3000.0f64); for _ in 0..11 { let x = (lo * hi).sqrt(); let mut w = 0; for h in 0..40u64 { let f = mk(x, h as usize); let mut b = crate::bicanh::Bi::moi(i, 0, d, 25, h * 977 + 3, f.iter().map(|q| q.id.clone()).collect(), 0.0); if b.tu_di(&f, false) { w += 1; } } if w >= 20 { hi = x; } else { lo = x; } } let x = (lo * hi).sqrt(); (0..4).map(|m| mk(x, m).iter().map(|f| f.cp()).sum::<f64>()).sum::<f64>() / 4.0 };
    let b: Vec<Vec<f64>> = (0..5).map(|d| min_g(&(0..25).map(|i| bi(i, d)).collect::<Vec<_>>(), 1, &|j| MP[j].b)).collect(); let bang_bi = format!("/// 25 bí cảnh, năm độ khó\npub const BI: [[f64; 25]; 5] = [{}];\n", b.iter().map(|v| format!("[{}]", hang(v))).collect::<Vec<_>>().join(", "));
    if std::env::var("QD_BI").is_ok() { let p = "src/can.rs"; let c = std::fs::read_to_string(p).unwrap(); let a = c.find("/// 25 bí cảnh").unwrap(); let z = c.find("/// mười chủ").unwrap(); std::fs::write(p, format!("{}{}{}", &c[..a], bang_bi, &c[z..])).unwrap(); return; } // chỉ đo lại bí cảnh
    let mut o = String::from("// Sinh ra bởi mophong::quy_doi, đừng sửa tay. Chiến lực đội cần có để đánh năm ăn năm thua.\n");
    let l: Vec<f64> = (0..25).map(|i| tim(&|d| tran_trum(i, d, 0.0), MP[i].b.max(1))).collect(); writeln!(o, "/// boss của 25 chương\npub const BOSS: [f64; 25] = [{}];", hang(&min_(&l, 0))).unwrap();
    let mut a = vec![0.0; 225]; for s in 0..5u32 { let v: Vec<f64> = (1..=45u32).map(|c| tim(&|d| Battle::new_ai(c, s, d), c)).collect(); for (c, x) in min_g(&v, 2, &|j| j as u32 + 1).into_iter().enumerate() { a[c * 5 + s as usize] = x; } } for i in 1..225 { a[i] = a[i].max(a[i - 1] * 1.005); } writeln!(o, "/// 45 ải, mỗi ải năm cửa\npub const AI: [f64; 225] = [{}];", hang(&a)).unwrap();
    let l: Vec<f64> = (0..tongbang::TONG.len()).map(|i| tim(&|d| danh_tong(i, d), tongbang::TONG[i].c.max(1))).collect(); writeln!(o, "/// các tông trên Vạn Tông Bảng\npub const TONG: [f64; {}] = [{}];", l.len(), hang(&min_(&l, 1))).unwrap();
    for (ten, ta, ns) in [("THAP", "tầng tháp thường", [1u32, 5, 9, 15, 25, 35, 55, 75, 105, 145, 205, 295, 405, 555, 755, 1005, 1405, 2005, 3005]), ("TRUM", "tầng tháp có trùm, cứ mười tầng một lần", [10, 20, 30, 40, 50, 60, 80, 100, 130, 170, 220, 300, 400, 550, 750, 1000, 1400, 2000, 3000])] { let v: Vec<f64> = ns.iter().map(|&n| { let g: Vec<f64> = (0..3u32).map(|k| tim(&|d| Battle::new(if n % 10 == 0 { n } else { n + k }, d), (n / 12).clamp(1, 45))).collect(); (g.iter().map(|x| x.ln()).sum::<f64>() / 3.0).exp() }).collect(); let v = min_(&v, 0); writeln!(o, "/// {}: số tầng, chiến lực; giữa hai mốc thì nội suy\npub const {}: [(f64, f64); {}] = [{}];", ta, ten, v.len(), ns.iter().zip(&v).map(|(n, x)| format!("({}.0, {:.1})", n, tron(*x))).collect::<Vec<_>>().join(", ")).unwrap(); }
    o += &bang_bi;
    let l: Vec<f64> = (0..10).map(|i| tim(&|d| crate::chuvd::tran(i, d, 0), crate::chuvd::CV[i].c)).collect(); writeln!(o, "/// mười chủ vị diện, khi thủy trại còn nguyên\npub const CHU: [f64; 10] = [{}];", hang(&min_(&l, 0))).unwrap();
    print!("{}", o); if let Ok(p) = std::env::var("QD_RA") { std::fs::write(p, o).unwrap(); }
}
/// uy của phẩm và linh văn đáng giá bao nhiêu phần sức: đội có thì cần ít sức hơn mấy phần để thắng một nửa số trận. Dùng để cộng vào chiến lực (linhvan::cp_them)
#[test]
#[ignore]
fn gia_uy() {
    macroquad::rand::srand(17);
    let doi = |cg: u32, m: usize| -> Vec<Fish> { let le = [["kim", "moc", "thuy"], ["hoa", "tho", "moc"], ["thuy", "hoa", "kim"], ["moc", "moc", "tho"]][m % 4]; ["koi", "rong", "map"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.id = format!("d{}", j); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.pn = "hien".into(); f.s = vec![60.0; 6]; f.le = le[j].into(); f.g = Some(crate::fx::demo_gene(k, 2, "scale", "", 0.0)); f }).collect() };
    let tim = |mk: &dyn Fn(Vec<Fish>) -> Battle, cg: u32, uy: usize, lv: [f64; 6]| -> f64 { let (mut lo, mut hi) = (0.1f64, 40.0f64); for _ in 0..11 { let x = (lo * hi).sqrt(); let mut w = 0; for i in 0..160 { let mut b = mk(doi(cg, i)); for u in b.u.iter_mut().filter(|u| !u.foe) { u.max *= x; u.hp = u.max; u.atk *= x; u.lin *= x; u.uy = uy; u.lv = lv; } b.uy_vao(); let mut k = 0; while b.end == 0 && k < 3000 { b.cut.0 = 0.0; b.step(0.05, true); k += 1; } if b.end == 1 { w += 1; } } if w >= 80 { hi = x; } else { lo = x; } } (lo * hi).sqrt() };
    let tr: Vec<(String, u32, Box<dyn Fn(Vec<Fish>) -> Battle>)> = vec![("boss 6".into(), MP[5].b, Box::new(|d| tran_trum(5, d, 0.0))), ("boss 13".into(), MP[12].b, Box::new(|d| tran_trum(12, d, 0.0))), ("boss 21".into(), MP[20].b, Box::new(|d| tran_trum(20, d, 0.0))), ("ải 13".into(), 13, Box::new(|d| Battle::new_ai(13, 3, d))), ("ải 28".into(), 28, Box::new(|d| Battle::new_ai(28, 4, d)))];
    let mut lv = vec![]; for i in 0..6 { let mut v = [0.0; 6]; v[i] = crate::linhvan::lv_so(i, 4, 0); lv.push(v); } lv.push(std::array::from_fn(|i| crate::linhvan::lv_so(i, 4, 0)));
    for (ten, cg, mk) in &tr { let g = tim(mk, *cg, 0, [0.0; 6]); println!("GU {:<8} uy {} | linh văn Đế phẩm {}", ten, (3..7).map(|u| format!("{:.2}", g / tim(mk, *cg, u, [0.0; 6]))).collect::<Vec<_>>().join(" "), lv.iter().map(|v| format!("{:.2}", g / tim(mk, *cg, 0, *v))).collect::<Vec<_>>().join(" ")); }
}
/// Đội mẫu phải mạnh gấp mấy lần để thắng một nửa số trận với từng boss. Đây là mức khó mong muốn, đổi luật đánh thì chạy lại chinh_boss để boss khớp với bảng này.
const SUC_BOSS: [f64; 25] = [0.24, 0.65, 1.4, 2.69, 4.1, 4.79, 8.65, 8.5, 8.95, 9.78, 12.76, 14.89, 17.27, 20.63, 17.71, 20.82, 24.33, 31.9, 41.75, 36.69, 42.59, 45.68, 47.54, 54.23, 49.3];
#[test]
#[ignore]
fn chinh_boss() {
    macroquad::rand::srand(29);
    let doi = |cg: u32, m: usize| -> Vec<Fish> { let le = [["kim", "moc", "thuy"], ["hoa", "tho", "moc"], ["thuy", "hoa", "kim"], ["moc", "moc", "tho"]][m % 4]; ["koi", "rong", "map"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.id = format!("d{}", j); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.pn = "hien".into(); f.s = vec![60.0; 6]; f.le = le[j].into(); f.le2 = String::new(); f.g = Some(crate::fx::demo_gene(k, (cg / 9) as usize, "scale", "", 0.0)); if cg >= 8 { f.hm = Some(Hm { k: ["giaol", "ho", "tuoc"][j].into(), l: (cg / 4).min(12) }); } f }).collect() };
    let mut o = vec![];
    for i in 0..25 {
        let cg = MP[i].b.max(1); let muc = SUC_BOSS[i]; let (mut h, mut a) = (1.0f64, 1.0f64); let mut x = 0.0;
        for _ in 0..5 {
            let (mut lo, mut hi) = (muc / 2.6, muc * 2.6);
            for _ in 0..7 { let m = (lo * hi).sqrt(); let mut w = 0; for j in 0..64 { let mut b = tran_trum(i, doi(cg, j), 0.0); crate::suc::nhan(&mut b, h, a); for u in b.u.iter_mut().filter(|u| !u.foe) { u.max *= m; u.hp = u.max; u.atk *= m; u.lin *= m; } let mut k = 0; while b.end == 0 && k < 3000 { b.cut.0 = 0.0; b.step(0.05, true); k += 1; } if b.end == 1 { w += 1; } } if w >= 32 { hi = m; } else { lo = m; } }
            x = (lo * hi).sqrt(); let s = muc / x; if s.ln().abs() < 0.045 { break; } h *= s.powf(1.25); a *= s.powf(0.75);
        }
        let c = &crate::chuong::CH[i]; println!("CB {} {} x=({:.2}, {:.2}) cũ ({}, {}) đo {:.2} muốn {:.2}", i + 1, c.sp, c.x.0 * h, c.x.1 * a, c.x.0, c.x.1, x, muc); o.push((c.x.0 * h, c.x.1 * a));
    }
    println!("CBX {:?}", o.iter().map(|x| ((x.0 * 100.0).round() / 100.0, (x.1 * 100.0).round() / 100.0)).collect::<Vec<_>>());
}
/// chiến lực muốn có của mười chủ vị diện: ngang đội của người chơi giả ở cảnh giới ghi trong chuvd::CV (đội thật mạnh gấp hai ba lần đội mẫu)
const SUC_CHU: [f64; 10] = [27000.0, 52000.0, 82000.0, 120000.0, 200000.0, 390000.0, 640000.0, 950000.0, 1350000.0, 2000000.0];
/// tìm hệ số (máu, công) cho chuvd::CV: rt/ghi_cvx.py chép dòng CVX vào bảng và chiến lực đo được vào can::CHU
#[test]
#[ignore]
fn chinh_chu() {
    macroquad::rand::srand(31); let mut o = vec![];
    let doi = |cg: u32, m: usize| -> Vec<Fish> { let le = [["kim", "moc", "thuy"], ["hoa", "tho", "moc"], ["thuy", "hoa", "kim"], ["moc", "moc", "tho"]][m % 4]; ["koi", "rong", "map"].iter().enumerate().map(|(j, k)| { let mut f = Fish::new(k); f.id = format!("d{}", j); f.cg = cg; f.lv = cg * 10 + 5; f.hg = 90.0; f.pn = "hien".into(); f.s = vec![60.0; 6]; f.le = le[j].into(); f.le2 = String::new(); f.g = Some(crate::fx::demo_gene(k, (cg / 9) as usize, "scale", "", 0.0)); if cg >= 8 { f.hm = Some(Hm { k: ["giaol", "ho", "tuoc"][j].into(), l: (cg / 4).min(12) }); } f }).collect() };
    let cp_x = |cg: u32, x: f64| -> f64 { (0..4).map(|m| doi(cg, m).iter().map(|f| { let b = f.bst(); ((b[0] * 0.25 + b[1] * 4.0 + b[2] * 3.0) * x + b[3]) * crate::linhvan::cp_them(f) }).sum::<f64>()).sum::<f64>() / 4.0 };
    for j in 0..10 {
        let c = &crate::chuvd::CV[j]; let (mut h, mut a) = (1.0f64, 1.0f64); let mut can = 0.0;
        for _ in 0..7 {
            let (mut lo, mut hi) = (0.1f64, 400.0f64); for _ in 0..11 { let m = (lo * hi).sqrt(); let mut w = 0; for z in 0..64 { let mut b = crate::chuvd::tran(j, doi(c.c, z), 0); crate::suc::nhan(&mut b, h, a); for u in b.u.iter_mut().filter(|u| !u.foe) { u.max *= m; u.hp = u.max; u.atk *= m; u.lin *= m; } let mut k = 0; while b.end == 0 && k < 3000 { b.cut.0 = 0.0; b.step(0.05, true); k += 1; } if b.end == 1 { w += 1; } } if w >= 32 { hi = m; } else { lo = m; } }
            can = cp_x(c.c, (lo * hi).sqrt()); let s = SUC_CHU[j] / can; if s.ln().abs() < 0.035 { break; } h *= s.powf(1.25); a *= s.powf(0.75);
        }
        println!("CV {} đo {:.0} muốn {:.0}, hệ số ({:.2}, {:.2})", j + 1, can, SUC_CHU[j], c.x.0 * h, c.x.1 * a); o.push(((c.x.0 * h * 100.0).round() / 100.0, (c.x.1 * a * 100.0).round() / 100.0));
    }
    println!("CVX {:?}", o);
}
fn danh_tong(i: usize, d: Vec<Fish>) -> Battle { let mut b = Battle::with_foes(0, d, tongbang::tb_foes(i, 1.0), None); b.hkd = true; b }
