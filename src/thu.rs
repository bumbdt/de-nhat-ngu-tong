// Công cụ thử, chỉ chạy khi có biến môi trường NGU_*: mở thẳng một trang với dữ liệu mẫu, bot bấm thật, kiểm số liệu.
use super::*;

/// mở trang p (tên dùng ở NGU_PANEL) với dữ liệu mẫu
pub fn trang(app: &mut App, p: &str) -> Panel {
    let id = app.st.fish[0].id.clone();
    match p {
        "shop" => Panel::Shop(0),
        "food" => Panel::Food,
        "list" => Panel::List,
        "help" => Panel::Help,
        "update" => Panel::Update,
        "breed" => Panel::Breed,
        "stats" => { app.itab = 1; let q = Panel::Info(id); q } ,
        "tu" => { app.itab = 2; Panel::Info(id) },
        "do" | "mach" | "ky" => { app.itab = match p { "do" => 3, "mach" => 4, _ => 5 }; let q = &mut app.st.fish[0]; q.hm = Some(Hm { k: "giaol".into(), l: 4 }); if p == "do" { for k in 0..2 { let e = mk_eq(2 + k); q.eq.insert(k.to_string(), e); } for k in ["ngu", "thon", "kiem"] { app.st.kf.insert(k.into(), 1); } for k in ["no", "mien", "canh"] { app.st.of.insert(k.into(), 1); } app.st.fish[0].kf = "thon".into(); } if p == "mach" { app.hd_r = std::env::var("NGU_HD").ok().map(|k| (id.clone(), k)); } Panel::Info(id) },
        "rank" => Panel::Rank,
        "ptt" => { for _ in 0..14 { let e = mk_eq((r() * 5.0) as usize); app.st.bag.push(e); } app.tc = Some(3); app.tmac = std::env::var("NGU_MAC").is_ok(); Panel::Tui(0) },
        "ren" => { app.lkh = true; Panel::Shop(3) },
        "sthuoc" => Panel::Shop(1),
        "sbe" => Panel::Shop(2),
        "cho0" => Panel::Market(0),
        "cho1" => Panel::Market(1),
        "cho2" => Panel::Market(2),
        "cho3" => Panel::Market(3),
        "cho4" => Panel::Market(4),
        "cho5" => Panel::Market(5),
        "hatched" => Panel::Hatched(id),
        "tb" | "tb1" => { app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); if p == "tb1" { app.st.tb = std::env::var("NGU_TB").ok().and_then(|v| v.parse().ok()).unwrap_or(20); } Panel::Tb },
        "tbf" => { app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); app.st.tb = std::env::var("NGU_TB").ok().and_then(|v| v.parse().ok()).unwrap_or(7); if app.st.tb > 0 { for f in app.st.fish.iter_mut() { f.cg = 12; f.lv = 125; } } app.tb_vao(); Panel::Fight },
        // màn toàn cảnh: NGU_KT là giây chạy tới
        "dau" | "mo0" | "mo1" | "mo2" | "mo3" | "ngoi" => { app.st.tut = Some(99); let k = match p { "dau" => dinh::Canh::Dau, "ngoi" => dinh::Canh::Ngoi, _ => dinh::Canh::Mo(p[2..].parse().unwrap_or(0)) }; app.man = Some(dinh::Man { k, t: std::env::var("NGU_KT").ok().and_then(|v| v.parse().ok()).unwrap_or(3.0), ra: 0.0 }); if k == dinh::Canh::Ngoi { app.st.tb = 37; } Panel::None },
        "tower" => Panel::Tower,
        "fight" => { app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); app.start_fight(); if let (Some(b), Ok(k)) = (app.bt.as_mut(), std::env::var("NGU_SK")) { for u in b.u.iter_mut() { u.max *= 9.0; u.hp = u.max; u.hv = u.max; u.sks = vec![k.clone()]; } b.skill(0); if std::env::var("NGU_CUT").is_err() { b.cut.0 = 0.0; } } Panel::Fight },
        "act" => Panel::Act,
        "no" => { let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; let id = app.st.fish[e("NGU_KI", 6.0) as usize].id.clone(); app.no_start(id, true); let mut t = 0.0; while t < e("NGU_KT", 1.0) { app.no_step(1.0 / 60.0); t += 1.0 / 60.0; } Panel::None }
        "kiep" => { let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; let i = e("NGU_KI", 0.0) as usize; app.st.xu = 1e9; app.st.ngoc = 1e5; let c = e("NGU_KC", 4.0) as u32; { let f = &mut app.st.fish[i]; f.cg = c; f.lv = c * 10 + 9; f.x = 0.2; f.y = 0.7; } for g in 1..4 { app.st.add_l(1e12, g); } match e("NGU_KM", 0.0) as i32 { 1 => { let g = app.st.fish[i].clone(); for _ in 0..40 { app.st.fish[i] = g.clone(); app.kiep_hh(i, HH[e("NGU_HR", 0.0) as usize % 5].0); if app.kp.as_ref().map_or(false, |k| k.ok) == (e("NGU_KOK", 1.0) > 0.5) { break; } } } 2 => { app.kiep_pt(i); } _ => app.kiep(i) } if let Some(k) = app.kp.as_mut() { if k.m == 0 { k.ok = e("NGU_KOK", 1.0) > 0.5; } } let mut t = 0.0; while t < e("NGU_KT", 1.0) { app.kp_step(1.0 / 60.0); t += 1.0 / 60.0; } Panel::None }
        "log" => { for i in 0..3 { nhatky::bam(&format!("Nút {}", i)); } nhatky::canh("Khựng 180 ms ở Fight"); nhatky::loi("Lỗi thử"); app.st.fpsv = 1; Panel::Log }
        "act2" => { app.sv.insert("Act".into(), 9999.0); Panel::Act },
        "actl" => { app.lst = true; Panel::Act },
        "lau" => { app.say("Thử thông báo trên bảng"); Panel::Lau(3) },
        q if q.starts_with("lau") => Panel::Lau(q[3..].parse().unwrap_or(3)),
        q if q.starts_with("kyngo") => { app.st.tde = Some(deba::Tde { i: q[5..].parse().unwrap_or(0), r: String::new(), t: 0.0 }); Panel::Tde },
        "fx" => { app.st.tut = Some(99); let p = vec2(200.0, 380.0); app.pillars.push((p.x, 1.2, hex("#d8b8ff"))); app.rings.push((p.x, p.y, 0.9, hex("#d8b8ff"))); app.burst(p.x, p.y, hex("#ffd98a"), 60, 300.0); Panel::None },
        "deco" => { for k in ["da","sao","so","san","neo","sui","ruong","den","sua","thap","chau","sen","cay"] { app.st.de.insert(k.into(), 1); } app.st.tut = Some(99); Panel::None },
        "deco2" => { for k in ["cau","tau","mon","nui","quang","cung"] { app.st.de.insert(k.into(), 1); } app.st.tut = Some(99); Panel::None },
        "deco3" | "sap" => { for m in tranh::BAY.iter() { app.st.de.insert(m.k.into(), 1); } app.st.tut = Some(99); app.st.fish.truncate(4); { let ids: Vec<String> = app.st.fish.iter().map(|f| f.id.clone()).collect(); app.st.team.retain(|t| ids.contains(t)); } if p == "sap" { app.sap = Some(("ruong".into(), Vec2::ZERO)); } Panel::None },
        "unl" => { app.st.tut = Some(99); app.unl = vec![("Lịch luyện", Panel::Hunt), ("Vượt ải", Panel::Pass), ("Thương hội", Panel::Trade)]; Panel::None },
        "don" => Panel::Don,
        "dua" => Panel::Dua,
        "dua1" => { app.st.xu += 50.0; app.dua_moi(0); app.race.as_mut().unwrap().ps[0].b = 6.0; Panel::Dua },
        "xa" => { let n = app.st.fish.len(); app.st.fish[n - 1].lv = 20; app.st.fish[n - 1].hg = 80.0; app.st.xa_send(n - 1, 1); Panel::Xa },
        "den" => { app.st.ngoc = 100.0; Panel::Den },
        "ng" => Panel::Ng,
        "ban" => { app.st.xu = 1e5; app.st.ngoc = 100.0; for k in ["oc", "rua", "muc", "cua"] { app.st.buy_pet(k); } Panel::Ban },
        "nen" => Panel::Nen,
        "mon" => { app.mon_t = 0.5; app.st.xu = 1e5; app.st.ngoc = 100.0; for k in ["oc", "rua", "muc", "cua"] { app.st.buy_pet(k); } app.st.set_bg("dem"); app.st.tut = Some(99); Panel::None },
        "luu" => Panel::Luu,
        "ask" => { app.itab = 0; let id = app.st.fish[0].id.clone(); let n = app.st.fish[0].n.clone(); app.ask_open(AskK::Fish(id.clone()), format!("Đặt tên mới cho {}", n), "Tiểu Long Nữ".into()); Panel::Info(id) },
        "cau1" => { app.st.lv = 30; Panel::Cau(1) },
        "cau2" => { app.st.lv = 30; Panel::Cau(2) },
        "cau" => { app.cau = Some(CauG { n: 1, hits: 1, ph: 0.6, z: 0.4, zw: 0.18 }); Panel::Cau(0) },
        "event" => Panel::Event,
        "bubble" => { app.bub = Some(BubG { t: 20.0, s: 0, b: vec![], n: 0.0, fx: vec![], end: false }); Panel::Bubble },
        "dex" => Panel::Dex,
        "ptb" => { app.st.fish[0].cg = 20; app.st.fish[0].lv = 205; let _ = app.st.ascend(0); Panel::Ptb },
        "realms" => Panel::Realms,
        "tui" => { app.st.put("khoang", 0, 5); app.st.put("hon", 1, 2); Panel::Tui(2) },
        "ponds" => { app.st.xu = 1e6; app.st.buy_tank("con"); app.st.buy_tank("lon"); app.st.buy_tank("ap"); app.st.fish[0].hh = "tuong".into(); app.st.fish[0].lv = 60; app.st.fish[0].cg = 6; app.st.tut = Some(99); let tk = app.tank(); app.orbs.push((tk.x + 120.0, tk.y + 200.0, false, 0.0)); app.orbs.push((tk.x + 280.0, tk.y + 260.0, true, 1.0)); let id = app.st.fish[1].id.clone(); app.play = Some((id, 0, 20.0, vec2(tk.x + 200.0, tk.y + 150.0), vec2(60.0, 0.0), 0, 0.0)); Panel::None },
        "tut0" | "tut1" | "tut2" | "tut3" | "tut4" | "tut5" => { app.st.tut = p[3..].parse().ok(); app.toast.1 = 0.0; Panel::None },
        "tien" => { let l: Vec<String> = app.st.fish.iter().skip(4).step_by(2).map(|f| f.id.clone()).collect(); app.panel = Panel::List; app.tien = Some(l); Panel::List },
        "tut" => { app.st.tut = Some(1); Panel::None },
        "hh" => { app.st.fish[0].lv = 60; app.st.fish[0].cg = 6; app.itab = 1; app.st.xu = 1e6; app.st.ngoc = 100.0; Panel::Info(app.st.fish[0].id.clone()) },
        "deba" => { app.st.db = Some(Db { n: DB_N[0].into(), p: DB_P[0].into(), tp: "sat".into() }); app.st.bn = 50.0; Panel::DeBa },
        "deba0" => Panel::DeBa,
        "army" => { app.st.qd_fix(); app.st.qd[0].n = 120.0; app.st.qd[0].g = app.st.fish[0].id.clone(); Panel::Army(0) },
        "worlds" => { app.st.qd_fix(); app.st.qd[0].n = 200.0; app.st.wd[0].s = 5; app.st.wd[0].c = "ve".into(); app.st.cong = now_ms() - 3.6e6; Panel::Worlds },
        "war" => { app.st.qd_fix(); app.st.qd[0].n = 200.0; app.war = app.st.war_start(0); Panel::War },
        "tde" => { app.st.td_new(); Panel::Tde },
        "hunt" => Panel::Hunt,
        "hmap" => { let i = app.st.fish.len() - 1; app.st.send(i, 0); Panel::HMap(0) },
        "dp" => Panel::DongPhu,
        "wheel" => Panel::Wheel,
        "bag" => Panel::Bag,
        "quest" => Panel::Quest,
        "ach" => Panel::Ach,
        "market" => Panel::Market(6),
        "phu" => Panel::Market(0),
        "mine" => Panel::Mine,
        "garden" => Panel::Garden,
        "alchemy" => Panel::Alchemy,
        "pass" => { app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); Panel::Pass },
        "trade" => Panel::Trade,
        "bank" => Panel::Bank,
        "furnace" => { app.lo = Some(Lo { i: 1, t: 0, h: 0.35, z: 0.5, g: 0.0, tm: 9.0, ok: 0.0, all: 0.0, end: false, n: 0 }); Panel::Furnace },
        "none" => Panel::None,
        // bể với nền và giờ cho trước: NGU_NEN, NGU_HOUR
        "tuthan" => { app.st.tut = Some(99); app.toast.1 = 0.0; if let Ok(k) = std::env::var("NGU_NEN") { app.st.bg = k; } Panel::None },
        // truyện: ht<chương> trang hành trình đang làm nhiệm vụ, hts<chương> đủ nhiệm vụ, htx đã xong hết; tr<chương>_<phần>_<câu>; vay<chương>; trum<chương> vào trận; tg, nb, tamma
        q if q == "tg" || q == "nb" || q == "tamma" || q == "htx" || q == "tgf" || ["ht", "tr", "vay", "trum", "the"].iter().any(|k| q.strip_prefix(k).map_or(false, |v| v.starts_with(|c: char| c.is_ascii_digit() || c == 's'))) => {
            app.st.tut = Some(99); app.toast.1 = 0.0; let so = |s: &str| s.trim_start_matches(|c: char| !c.is_ascii_digit()).split('_').map(|v| v.parse::<usize>().unwrap_or(0)).collect::<Vec<_>>(); let v = so(q); let n = v.first().copied().unwrap_or(1).clamp(1, 25) - 1;
            let cap = |app: &mut App, c: u32| { for (j, f) in app.st.fish.iter_mut().enumerate() { f.cg = c.saturating_sub(j as u32 % 3).max(1); f.lv = f.cg * 10 + 6; f.hg = 80.0; } app.st.team = app.st.fish.iter().rev().take(3).map(|f| f.id.clone()).collect(); };
            app.st.ch = n as u32; let kt = std::env::var("NGU_KT").ok().and_then(|v| v.parse::<f32>().ok());
            if q == "htx" { app.st.ch = 25; cap(app, 45); return Panel::Ht; } if q == "tg" || q == "tgf" { cap(app, 30); app.st.ch = std::env::var("NGU_CH").ok().and_then(|v| v.parse().ok()).unwrap_or(11); if q == "tgf" { app.tg_vao(); return Panel::Fight; } app.st.tg_ngay(); app.st.tgd.m = 0.47; app.st.tgd.n = 1; app.st.tgd.q = 1; return Panel::Tg; }
            if q == "nb" || q == "tamma" { cap(app, 12); app.st.nbh = 9; for t in 0..7 { app.st.put("hon", t, 40); app.st.put("thao", t, 99); } let i = 0; { let f = &mut app.st.fish[i]; f.cg = 10; f.lv = 109; f.xp = f.need(); } let id = app.st.fish[i].id.clone(); app.itab = 2; if q == "tamma" { app.bt = app.st.nb_vao(i); return Panel::Fight; } return Panel::Info(id); }
            cap(app, MP[n].b.max(1)); if q.starts_with("tr_") || q.starts_with("tr") && !q.starts_with("trum") { app.man = Some(dinh::Man { k: dinh::Canh::Tr { i: n, phan: v.get(1).copied().unwrap_or(0).min(2), cau: v.get(2).copied().unwrap_or(0), lai: false }, t: kt.unwrap_or(4.0), ra: 0.0 }); return Panel::None; }
            if q.starts_with("vay") { app.st.chx = 2; app.qua = app.st.ch_nhan(); app.man = Some(dinh::Man { k: dinh::Canh::Vay { i: n }, t: kt.unwrap_or(5.0), ra: 0.0 }); return Panel::None; }
            app.st.ch_mo(); if q.starts_with("trum") || q.contains('s') { app.st.chq = 15; } else { app.st.ch_kiem(); } if q.starts_with("trum") { app.start_boss(n); return Panel::Fight; } if q.starts_with("the") { return Panel::None; } Panel::Ht
        }
        _ => Panel::Info(id)
    }
}

pub struct Bot { seed: u64, wait: u32, acts: u32, bugs: Vec<String>, seen: std::collections::BTreeMap<String, u32>, last: String }
impl Bot {
    pub fn new(seed: u64) -> Bot { macroquad::rand::srand(seed); Bot { seed, wait: 0, acts: 0, bugs: vec![], seen: Default::default(), last: String::new() } }
    pub fn bug(&mut self, m: String) { let k = format!("{} | sau khi bấm: {}", m, self.last); if !self.bugs.contains(&k) { println!("BUG: {}", k); self.bugs.push(k); } }
    pub fn act(&mut self, app: &mut App, btns: &[(Rect, String)], _frame: u32) {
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
    pub fn report(&self, app: &App) {
        println!("== Bot seed {}: {} lần bấm, {} nút khác nhau, {} lỗi. Cá {}, linh noãn {}, xu {:.0}, ngọc {:.0}", self.seed, self.acts, self.seen.len(), self.bugs.len(), app.st.fish.len(), app.st.eggs.len(), app.st.xu, app.st.ngoc);
    }
}
/// kiểm tra số liệu luôn đúng
pub fn check_state(s: &State) -> Vec<String> {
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
