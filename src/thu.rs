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
        // màn trang bị: NGU_TBO ô đang chọn (0..8), NGU_AO thiên y đang mặc, NGU_XEM thiên y đang mặc thử, NGU_KI con thứ mấy
        "tbi" => { let e = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok()); app.st.tut = Some(99); app.toast.1 = 0.0; let i = e("NGU_KI").unwrap_or(0); app.st.ti = 260.0; app.st.xu = 5e6; app.st.ch = 12; for k in ["cham", "ngoc", "long", "hai", "sao"] { app.st.sy.insert(k.into(), 2); } for k in ["ngu", "thon"] { app.st.kf.insert(k.into(), 1); } for k in ["no", "mien"] { app.st.of.insert(k.into(), 1); } { let q = &mut app.st.fish[i]; q.cg = 12; q.lv = 125; q.kf = "thon".into(); q.o = std::env::var("NGU_DO").unwrap_or("mien".into()); if let Ok(h) = std::env::var("NGU_HH") { q.hh = h; q.ng = 0; } for k in 0..5 { let mut x = Equip { i: k, r: 1 + k % 4, v: 20.0 + 6.0 * k as f64, p: 0, ..Default::default() }; if k < 2 { x.p = 4 + k as u32; } q.eq.insert(k.to_string(), x); } } for n in 0..26usize { let e = Equip { i: n % 6, r: n % 7, v: 9.0 + 3.0 * (n % 13) as f64, p: 0, ..Default::default() }; app.st.bag.push(e); } if let Ok(a) = std::env::var("NGU_AO") { let j = skin::tim(&a).unwrap_or(0); app.st.sy.insert(a, 3); app.st.sy_mac(i, j); } let o = e("NGU_TBO").unwrap_or(0); app.tb_da = o == 8; app.tb_o = o % 8; app.tb_xem = std::env::var("NGU_XEM").ok().and_then(|k| skin::tim(&k)); app.itab = 3; Panel::Info(app.st.fish[i].id.clone()) }
        "do" | "mach" | "ky" => { app.itab = match p { "do" => 3, "mach" => 4, _ => 5 }; let q = &mut app.st.fish[0]; q.hm = Some(Hm { k: "giaol".into(), l: 4 }); if p == "do" { for k in 0..2 { let e = mk_eq(2 + k); q.eq.insert(k.to_string(), e); } for k in ["ngu", "thon", "kiem"] { app.st.kf.insert(k.into(), 1); } for k in ["no", "mien", "canh"] { app.st.of.insert(k.into(), 1); } app.st.fish[0].kf = "thon".into(); if let Some(rk) = std::env::var("NGU_RK").ok().and_then(|v| v.parse::<usize>().ok()) { app.st.fish[0].o = "mien".into(); for i in 0..6usize { let r = if rk > 6 { i + 1 } else { rk }; let pp = std::env::var("NGU_CH").ok().and_then(|v| v.parse().ok()).unwrap_or(0); let bo = std::env::var("NGU_BO").ok().and_then(|v| v.parse::<u8>().ok()).unwrap_or(0); let mut e = if bo == 9 { bo::chi_bao(i) } else { bo::moi(i, r, 0.5, 0.0) }; e.p = pp; e.l = 12; if bo > 0 { e.b = bo; } app.st.tinh = 2820.0; if let Some(n) = std::env::var("NGU_TN").ok().and_then(|v| v.parse::<u8>().ok()) { if bo != 9 { e.n = (n + i as u8 - 1) % 25 + 1; e.h = i as u8 % 5 + 1; if i == 0 && std::env::var("NGU_TAY").is_ok() { e.nn = 19; } } } app.st.fish[0].eq.insert(i.to_string(), e); for r in 1..7 { app.st.bag.push(bo::moi(i, r, 0.3, 0.6)); } } } } if p == "mach" { app.hd_r = std::env::var("NGU_HD").ok().map(|k| (id.clone(), k)); } Panel::Info(id) },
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
        // màn hình chính: "chu" một con (NGU_RK phẩm của ba con đầu, NGU_HH=1 dáng người), "dan" cả đàn; "doi" trang Xếp trận, NGU_TAB thẻ, NGU_O vị trí đang chọn
        "chu" | "dan" | "doi" => { let e = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok()); app.st.tut = Some(99); app.toast.1 = 0.0; if let Some(k) = e("NGU_RK") { for (j, f) in app.st.fish.iter_mut().take(3).enumerate() { let g = fx::demo_gene(&f.k.clone(), (k + j).min(6), "scale", ["r", "b", ""][j], j as f64 * 70.0 + 20.0); f.g = Some(g); f.cg = 12 + j as u32; f.lv = f.cg * 10 + 5; f.xp = f.need() * 0.6; if e("NGU_HH").is_some() { f.hh = HH[j].0.into(); } for i in 0..6usize { f.eq.insert(i.to_string(), Equip { i, r: (k + j).min(6), v: 40.0, p: 2, ..Default::default() }); } } } app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); app.st.vt_dong(); app.st.mh = (p == "dan") as u8; app.mhz = 1.0 - app.st.mh as f32; app.dh_t = e("NGU_TAB").unwrap_or(0); app.dh_o = e("NGU_O").unwrap_or(0); if p == "doi" { Panel::Doi } else { Panel::None } }
        // đại trận: "dt" trang, "dtb" ngoài bể; NGU_G phẩm đá (4 là đang tắt)
        "dt" | "dtb" => { let g = std::env::var("NGU_G").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(3); app.st.tut = Some(99); app.toast.1 = 0.0; for i in 1..4 { app.st.add_l(5000.0, i); } if let Ok(v) = std::env::var("NGU_NH") { for (i, x) in v.split('.').enumerate().take(3) { app.st.dtn[i] = x.parse().unwrap_or(0); } } app.st.team = app.st.fish.iter().rev().take(3).map(|f| f.id.clone()).collect(); app.st.vt_dong(); app.st.unk.push("Hộ Tông Đại Trận".into()); app.dt_g = g.min(3); if g < 4 { let _ = app.st.dt_them(g, 8.0); } if p == "dt" { Panel::Dt } else { Panel::None } }
        "tower" => Panel::Tower,
        // một chiêu: NGU_SK=<mã>, NGU_CUT=1 xem cả màn xuất chiêu, NGU_HK=1 hợp kích, NGU_LE=kim,moc,thuy hệ của đội, NGU_TT=1 mang đủ trạng thái, NGU_TR=<chương> đánh boss
        "fight" => { let co = |k: &str| std::env::var(k).is_ok(); app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); if let Some(k) = std::env::var("NGU_RK").ok().and_then(|v| v.parse::<usize>().ok()) { for (j, f) in app.st.fish.iter_mut().take(3).enumerate() { f.g = Some(fx::demo_gene(&f.k.clone(), (k + j).min(6), "scale", "", j as f64 * 70.0)); for i in 0..6usize { f.eq.insert(i.to_string(), Equip { i, r: (k + j).min(6), v: 40.0, p: 2, ..Default::default() }); } } } if let Ok(l) = std::env::var("NGU_LE") { for (f, e) in app.st.fish.iter_mut().zip(l.split(',')) { f.le = e.into(); f.le2 = String::new(); } } if let Some(c) = std::env::var("NGU_TO").ok().and_then(|v| v.parse::<usize>().ok()) { let k = ["rong", "koi", "long"][c % 3]; let mut f = Fish::new(k); f.id = "pt".into(); f.n = "Bạch Vân".into(); f.cg = 36; f.lv = 365; f.g = Some(fx::demo_gene(k, 5, "scale", ["rsm", "r", "b"][c % 3], 30.0)); if c > 2 { f.hh = HH[0].0.into(); } app.st.fish.push(f); let i = app.st.fish.len() - 1; let _ = app.st.ascend(i); }
            if let Some(c) = std::env::var("NGU_TR").ok().and_then(|v| v.parse::<usize>().ok()) { app.start_boss(c - 1); } else { app.start_fight(); }
            if co("NGU_TO") { let kt = std::env::var("NGU_KT").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(1.0); if let Some(b) = app.bt.as_mut() { b.nhin = true; for u in b.u.iter_mut() { u.max *= 9.0; u.hp = u.max * 0.6; u.hv = u.hp; u.cd = 99.0; } if !co("NGU_CHO") { b.goi_to(); let mut t = 0.0; while t < kt { b.step(1.0 / 60.0, false); t += 1.0 / 60.0; } } } }
            if let Some(b) = app.bt.as_mut() { b.nhin = true; if let Ok(k) = std::env::var("NGU_SK") { for u in b.u.iter_mut() { u.max *= 9.0; u.hp = u.max * 0.7; u.hv = u.hp; u.sks = vec![k.clone()]; u.cd = 9.0; } let a = if co("NGU_DICH") { b.u.iter().position(|u| u.foe).unwrap_or(0) } else { 0 }; b.skill(a); if !co("NGU_CUT") { b.cut.0 = 0.0; } } if co("NGU_HK") { for u in b.u.iter_mut() { u.max *= 9.0; u.hp = u.max; u.hv = u.max; u.cd = 9.0; } b.hk[0] = chieu::HK; if !co("NGU_CHO") { b.hop_kich(false); if !co("NGU_CUT") { b.cut.0 = 0.0; } } }
                if co("NGU_TT") { for u in b.u.iter_mut() { u.max *= 9.0; u.hp = u.max * 0.6; u.hv = u.hp; u.cd = 99.0; let q = &mut u.tt; if u.foe { u.bn = 9.0; u.bd = 1.0; q.doc = (5, 9.0, 1.0); q.mau = (4, 1.0); q.pha = (9.0, 0.2); q.yeu = (9.0, 0.2); q.cam = 9.0; } else { u.bf = 9.0; u.bm = 1.3; q.phan = (9.0, 0.3); q.ne = (9.0, 0.2); q.nhanh = (9.0, 0.3); q.bat = 9.0; q.bao = (9.0, 0.2); q.hoi = (9.0, 1.0); q.anh = (9.0, 2, 0.4); } } if let Some(u) = b.u.iter_mut().filter(|u| u.foe).nth(1) { u.tt = Tt::default(); u.bn = 0.0; u.tt.bang = 9.0; } if let Some(u) = b.u.iter_mut().filter(|u| u.foe).nth(2) { u.tt = Tt::default(); u.bn = 0.0; u.stun = 9.0; u.tt.an = Some(chieu::AnNo { t: 8.0, d: 5.0, tich: 0.0, el: "hoa" }); } } } Panel::Fight },
        "act" => Panel::Act,
        "no" => { let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; let id = app.st.fish[e("NGU_KI", 6.0) as usize].id.clone(); app.no_start(id, true); let mut t = 0.0; while t < e("NGU_KT", 1.0) { app.no_step(1.0 / 60.0); t += 1.0 / 60.0; } Panel::None }
        "kiep" => { if std::env::var("NGU_BM").is_ok() { app.upd = Upd::Avail(UpdInfo { name: "9.9.9".into(), apk: String::new(), notes: "Thử".into() }); } let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; let i = e("NGU_KI", 0.0) as usize; app.st.xu = 1e9; app.st.ngoc = 1e5; let c = e("NGU_KC", 4.0) as u32; { let f = &mut app.st.fish[i]; f.cg = c; f.lv = c * 10 + 9; f.x = 0.2; f.y = 0.7; } for g in 1..4 { app.st.add_l(1e12, g); } match e("NGU_KM", 0.0) as i32 { 1 => { let g = app.st.fish[i].clone(); for _ in 0..40 { app.st.fish[i] = g.clone(); app.kiep_hh(i, HH[e("NGU_HR", 0.0) as usize % 5].0); if app.kp.as_ref().map_or(false, |k| k.ok) == (e("NGU_KOK", 1.0) > 0.5) { break; } } } 2 => { app.kiep_pt(i); } _ => { let mu = e("NGU_LK", -1.0); if mu >= 0.0 { for _ in 0..250 { let f = &mut app.st.fish[i]; if loaikiep::loai(f) == mu as usize { break; } f.kb = f.kb.wrapping_add(1); } } if e("NGU_KTR", 0.0) > 0.0 { app.st.fish[i].kt = 1; } app.st.st.insert(format!("kl{}", loaikiep::loai(&app.st.fish[i])), e("NGU_KX", 0.0) as f64); app.kiep(i) } } if let Some(mut k) = app.kp.take() { if k.m == 0 { k.rol = if e("NGU_KOK", 1.0) > 0.5 { 0.0 } else { 100.0 }; } let d = e("NGU_DOT", -1.0); if d >= 0.0 && !k.w.is_empty() { let o = app.kp_san(&k); k.ph = 1; k.t = 0.0; k.a = 1.0; k.i = (d as usize).min(k.w.len() - 1); k.s = vec![1.0; k.i]; k.vao(&o); } app.kp = Some(k); } let mut t = 0.0; while t < e("NGU_KT", 1.0) { app.kp_step(1.0 / 60.0); t += 1.0 / 60.0; } Panel::None }
        // Xuất Thế Kiếp: NGU_HM huyết mạch, NGU_KT giây chạy tới, NGU_KOK=0/1 kết quả, NGU_XB bậc
        "xt" => { let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; let k = std::env::var("NGU_HM").unwrap_or("tolong".into()); let i = (e("NGU_KI", 3.0) as usize).min(app.st.fish.len().max(1) - 1); app.st.fish[i].hm = Some(Hm { k, l: 1 }); app.st.fish[i].mu = None; app.st.fish[i].cg = 0; app.st.fish[i].lv = 1; let b = xuatthe::bac_ca(&app.st.fish[i]).max(2); let ok = e("NGU_KOK", 1.0) > 0.5; app.st.xt_ghi(i, b, ok); let id = app.st.fish[i].id.clone(); app.st.xt_moi = Some((id.clone(), b, 52.0, if ok { 1.0 } else { 99.0 })); app.no_hoac_kiep(id, true); let mut t = 0.0; while t < e("NGU_KT", 1.0) { app.t += 1.0 / 60.0; if app.no.is_some() { app.no_step(1.0 / 60.0); } else { app.kp_step(1.0 / 60.0); } t += 1.0 / 60.0; } Panel::None }
        // vật hộ kiếp: vk0 trang Tu luyện (còn thiếu), vk1 đủ nguyên liệu, vk2 túi, vk3 lò rèn, vk4 danh sách, vk5 bể
        "vk0" | "vk1" | "vk2" | "vk3" | "vk4" | "vk5" => { app.st.tut = Some(99); app.toast.1 = 0.0; app.st.tk_off = 1; app.st.xu = 2e6; for (j, f) in app.st.fish.iter_mut().enumerate() { f.cg = [7, 6, 5, 7, 4, 1, 3, 2, 6][j % 9]; f.lv = f.cg * 10 + 9; f.xp = if j % 4 == 3 { 10.0 } else { f.need() }; } app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); let id0 = app.st.fish[0].id.clone(); let n = if p == "vk0" { 11 } else { 260 }; for (k, q) in [("thao", 2), ("khoang", 5), ("yd", 1), ("hon", 1)] { app.st.put(k, 1, n * q); } if p != "vk0" && p != "vk1" { app.st.vk_luyen(0); app.st.vk_luyen(1); for _ in 0..4 { app.st.vk_roi(2); } } match p { "vk0" | "vk1" => { app.itab = 2; Panel::Info(id0) } "vk2" => Panel::Tui(2), "vk3" => Panel::Shop(3), "vk4" => Panel::List, _ => Panel::None } }
        "trung" | "trung1" => { app.st.tut = Some(99); app.toast.1 = 0.0; for (j, k) in ["long", "tolong", "xichd", "loib", "thaicuc", ""].iter().enumerate() { let mut g = Egg::default(); g.k = "koi".into(); g.p = format!("Trứng {}", j + 1); g.t = if j % 2 == 0 { 0.0 } else { now_ms() + 9e5 }; if !k.is_empty() { g.hm = Some(Hm { k: k.to_string(), l: 1 }); } app.st.eggs.push(g); } if p == "trung" { Panel::Breed } else { app.st.fish.truncate(3); Panel::None } }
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
        // Linh Noãn Đài: NGU_N số viên vừa quay; ép phẩm: NGU_EP=0 thiếu đồ, 1 đủ nhờ noãn, 2 hòa con trùng
        // bản đồ: NGU_CH chương đang đi (từ 0), NGU_GG giới, NGU_GV vùng đang chọn; "gich": cảnh bước sang giới NGU_GG, NGU_KT giây
        "gioi" | "gich" => { let e = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok()); app.st.tut = Some(99); app.toast.1 = 0.0; let c = e("NGU_CH").unwrap_or(4); app.st.ch = c as u32; app.st.chx = 1; app.st.gx = app.st.gioi() as u8; for i in 0..c as u32 { app.st.tck.insert(i, 40.0 + 40.0 * i as f64); app.st.tcb.insert(i, i % 4); } app.st.dvt = (0..25).map(|i| (i < c) as u8).collect(); if p == "gich" { app.man = Some(dinh::Man { k: dinh::Canh::Gi(e("NGU_GG").unwrap_or(1)), t: std::env::var("NGU_KT").ok().and_then(|v| v.parse().ok()).unwrap_or(4.0), ra: 0.0 }); return Panel::None; } app.gg = e("NGU_GG").unwrap_or(app.st.gioi()); app.gv = e("NGU_GV"); Panel::Gioi }
        "gac" => { let n = std::env::var("NGU_N").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0); app.st.tut = Some(99); app.toast.1 = 0.0; app.st.ngoc = 1260.0; app.st.xu = 5e6; app.st.pity = 6; app.st.pk = 41; let ks = app.st.ga_loai(); app.st.gn = ks[0].clone(); for (j, k) in ks.iter().take(5).enumerate() { app.st.kn_them(k, [0, 1, 2, 4, 5][j], [6, 3, 2, 2, 1][j]); } app.ga_kq = [(0, 1), (1, 0), (2, 2), (0, 0), (3, 1), (0, 3), (1, 1), (4, 0), (0, 5), (2, 1)].iter().rev().take(n).rev().map(|(j, r)| (ks[*j % ks.len()].clone(), *r)).collect(); app.ga_t = std::env::var("NGU_GT").ok().and_then(|v| v.parse().ok()).unwrap_or(-9.0); Panel::Den }
        "ep" => { let n = std::env::var("NGU_EP").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0); app.st.tut = Some(99); app.toast.1 = 0.0; app.itab = 1; app.st.xu = 5e6; let (k, r, id) = { let f = &app.st.fish[0]; (f.k.clone(), f.rk(), f.id.clone()) }; if n > 0 { app.st.put("hon", r, 20); app.st.put("yd", r, 60); } if n == 1 { app.st.kn_them(&k, r, 2); app.st.ep.insert(id.clone(), 1); } if n == 2 { let mut f = app.st.fish[0].clone(); f.id = "doi".into(); f.n = "Bạch Vân".into(); f.eq.clear(); app.st.fish.push(f); } Panel::Info(id) }
        "ng" => Panel::Ng,
        "ban" => { app.st.xu = 1e5; app.st.ngoc = 100.0; for k in ["oc", "rua", "muc", "cua"] { app.st.buy_pet(k); } Panel::Ban },
        "nen" => Panel::Nen,
        // thủy quái: NGU_KT giây chạy tới, NGU_CH số chương đã xong (chọn hắc ảnh), NGU_CHAM số lần chạm mỗi giây, NGU_SO số cá
        "mon" => { let e = |k: &str, d: f32| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; app.st.xu = 1e5; app.st.ch = e("NGU_CH", 5.0) as _; app.st.fish.truncate(e("NGU_SO", 9.0) as usize); let ids: Vec<String> = app.st.fish.iter().map(|f| f.id.clone()).collect(); app.st.team.retain(|t| ids.contains(t)); app.mon_vao("chinh"); let (mut t, mut no) = (0.0, 0.0f32); let g = app.tank().center(); while t < e("NGU_KT", 1.0) { let dt = 1.0 / 60.0; app.t += dt; app.mon_buoc(dt); no += dt * e("NGU_CHAM", 3.0); if no >= 1.0 { no -= 1.0; app.mon_cham(g); } for f in app.st.fish.iter_mut() { if let Some(q) = app.mon.as_ref().and_then(|m| m.cho_id(&f.id)) { f.x += (q.x - f.x) * dt * 2.2; f.y += (q.y - f.y) * dt * 2.2; } } for p in app.pops.iter_mut() { p.t -= dt; } app.pops.retain(|p| p.t > 0.0); for p in app.parts.iter_mut() { p.t -= dt; p.x += p.vx * dt; p.y += p.vy * dt; } app.parts.retain(|p| p.t > 0.0); app.dong_do(dt); t += dt; } Panel::None }
        "luu" => Panel::Luu,
        "ask" => { app.itab = 0; let id = app.st.fish[0].id.clone(); let n = app.st.fish[0].n.clone(); app.ask_open(AskK::Fish(id.clone()), format!("Đặt tên mới cho {}", n), "Tiểu Long Nữ".into()); Panel::Info(id) },
        "cau1" => { app.st.lv = 30; Panel::Cau(1) },
        "cau2" => { app.st.lv = 30; Panel::Cau(2) },
        "cau" => { app.cau = Some(CauG { n: 1, hits: 1, ph: 0.6, z: 0.4, zw: 0.18 }); Panel::Cau(0) },
        "event" => Panel::Event,
        "bubble" => { app.bub = Some(BubG { t: 20.0, s: 0, b: vec![], n: 0.0, fx: vec![], end: false }); Panel::Bubble },
        "dex" => Panel::Dex,
        // Phi Thăng Bảng: NGU_N mấy tiên tổ (0 là chưa có ai)
        "ptb" => { let n = std::env::var("NGU_N").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(4); app.st.tut = Some(99); app.toast.1 = 0.0; if n > 0 { for (j, k) in ["rong", "koi", "long", "map"].iter().enumerate().take(n) { let mut f = Fish::new(k); f.id = format!("pt{}", j); f.n = ["Bạch Vân", "Mắm", "Thanh Uyên", "Tép"][j].into(); f.cg = [44, 21, 36, 19][j]; f.lv = f.cg * 10 + 9; f.g = Some(fx::demo_gene(k, [6, 3, 5, 2][j], "scale", ["rsm", "r", "b", ""][j], j as f64 * 80.0)); if j == 1 { f.hh = HH[0].0.into(); } app.st.fish.push(f); let i = app.st.fish.len() - 1; let _ = app.st.ascend(i); } app.st.pt[0].gl = extras::today(); app.st.ptq = now_ms() - 1.4 * 864e5; for (j, f) in app.st.fish.iter_mut().enumerate().take(2) { f.cg = 20 + j as u32; f.lv = f.cg * 10 + 3; } } Panel::Ptb },
        "realms" => Panel::Realms,
        "tui" => { app.st.put("khoang", 0, 5); app.st.put("hon", 1, 2); Panel::Tui(2) },
        "ponds" => { app.st.xu = 1e6; app.st.buy_tank("con"); app.st.buy_tank("lon"); app.st.buy_tank("ap"); app.st.fish[0].hh = "tuong".into(); app.st.fish[0].lv = 60; app.st.fish[0].cg = 6; app.st.tut = Some(99); let tk = app.tank(); app.orbs.push((tk.x + 120.0, tk.y + 200.0, false, 0.0)); app.orbs.push((tk.x + 280.0, tk.y + 260.0, true, 1.0)); let id = app.st.fish[1].id.clone(); app.play = Some((id, 0, 20.0, vec2(tk.x + 200.0, tk.y + 150.0), vec2(60.0, 0.0), 0, 0.0)); Panel::None },
        "tut0" | "tut1" | "tut2" | "tut3" | "tut4" | "tut5" => { app.st.tut = p[3..].parse().ok(); app.toast.1 = 0.0; Panel::None },
        "tien" => { let l: Vec<String> = app.st.fish.iter().skip(4).step_by(2).map(|f| f.id.clone()).collect(); app.panel = Panel::List; app.tien = Some(l); Panel::List },
        "tut" => { app.st.tut = Some(1); Panel::None },
        "hh" => { app.st.fish[0].lv = 60; app.st.fish[0].cg = 6; app.itab = 1; app.st.xu = 1e6; app.st.ngoc = 100.0; Panel::Info(app.st.fish[0].id.clone()) },
        "deba" => { app.st.cof = 1 | 7 << 1; app.st.qd_fix(); let n = std::env::var("NGU_CO").ok().and_then(|v| v.parse().ok()).unwrap_or(4usize); for j in 0..n.min(10) { app.st.wd[j].s = 5; app.st.wd[j].c = "ve".into(); } for q in app.st.qd.iter_mut() { q.n = 90.0; } app.st.db = Some(Db { n: DB_N[0].into(), p: DB_P[0].into(), tp: "sat".into() }); app.st.bn = 50.0; Panel::DeBa },
        "deba0" => { app.st.cof = 1; Panel::DeBa },
        // chuyện Đế Bá Điện: db<đoạn 0..11>_<câu>; qb<chương>: trận boss vừa gọi thủy quân
        q if q.starts_with("db") => { app.st.tut = Some(99); app.toast.1 = 0.0; let v: Vec<usize> = q[2..].split('_').map(|x| x.parse().unwrap_or(0)).collect(); app.st.qd_fix(); if std::env::var("NGU_DU").is_ok() { for w in app.st.wd.iter_mut() { w.s = 5; } } app.ban_loi(); app.man = Some(dinh::Man { k: dinh::Canh::Tr { i: chuong::SO + v[0].min(11), phan: 0, cau: v.get(1).copied().unwrap_or(0), lai: false }, t: std::env::var("NGU_KT").ok().and_then(|v| v.parse().ok()).unwrap_or(4.0), ra: 0.0 }); Panel::None },
        q if q.starts_with("qb") => { app.st.tut = Some(99); app.toast.1 = 0.0; let n = q[2..].parse::<usize>().unwrap_or(10).clamp(1, 25) - 1; app.st.ch = n as u32; app.st.qd_fix(); for w in app.st.wd.iter_mut().take(7) { w.s = 5; } for q in app.st.qd.iter_mut() { q.n = 300.0; } for f in app.st.fish.iter_mut() { f.cg = MP[n].b.max(1); f.lv = f.cg * 10 + 6; f.hg = 80.0; } app.st.team = app.st.fish.iter().rev().take(3).map(|f| f.id.clone()).collect(); app.st.ch_mo(); app.st.chq = 15; app.start_boss(n); if let Some(b) = app.bt.as_mut() { b.goi_quan(); if let Some(q) = b.quan.as_mut() { q.t = std::env::var("NGU_KT").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0); } } Panel::Fight },
        "army" => { app.st.qd_fix(); app.st.qd[0].n = 120.0; app.st.qd[0].g = app.st.fish[0].id.clone(); Panel::Army(0) },
        // Chinh phạt: NGU_VD vị diện đang xem (1..10), NGU_CO đã có mấy cờ, NGU_TRAI đã phá mấy trại, NGU_RK phẩm của đội; "vdf" vào trận luôn, NGU_KT giây chạy tới
        "worlds" | "vdf" => { let e = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(d); app.st.tut = Some(99); app.toast.1 = 0.0; app.st.qd_fix(); app.st.cof = 1 | 2047 << 1; for q in app.st.qd.iter_mut() { q.n = 90.0; } let n = e("NGU_CO", 1).min(10); for w in app.st.wd.iter_mut().take(n) { w.s = 5; w.c = "ve".into(); } if n < 10 { app.st.wd[n].s = e("NGU_TRAI", 0).min(4) as u32; } app.st.cong = now_ms() - if e("NGU_QUA", 0) > 0 { 7.2e6 } else { 0.0 }; let j = e("NGU_VD", n + 1).clamp(1, 10) - 1; app.vd_i = Some(j); let cg = e("NGU_KC", chuvd::CV[j].c as usize) as u32; for (z, f) in app.st.fish.iter_mut().take(3).enumerate() { f.cg = cg; f.lv = cg * 10 + 5; f.g = Some(fx::demo_gene(&f.k.clone(), (e("NGU_RK", 3) + z).min(6), "scale", "", z as f64 * 70.0)); if e("NGU_HH", 0) > 0 { f.hh = HH[z].0.into(); } for i in 0..6usize { f.eq.insert(i.to_string(), Equip { i, r: (cg / 8).min(6) as usize, v: 40.0 + cg as f64, p: 4, ..Default::default() }); } } app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); app.st.vt_dong(); app.st.push_mods(); if e("NGU_PT", 0) > 0 { let mut f = Fish::new("rong"); f.id = "pt".into(); f.n = "Bạch Vân".into(); f.cg = 36; f.lv = 365; app.st.fish.push(f); let i = app.st.fish.len() - 1; let _ = app.st.ascend(i); } if p == "vdf" { app.vd_vao(j); let kt = std::env::var("NGU_KT").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(2.0); if let Some(b) = app.bt.as_mut() { b.nhin = true; let mut t = 0.0; while t < kt { b.step(1.0 / 60.0, true); t += 1.0 / 60.0; } } Panel::Fight } else { Panel::Worlds } },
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
        "pass" => { if let Some(a) = std::env::var("NGU_AI").ok().and_then(|v| v.parse().ok()) { app.st.ai = a; app.st.ch = 18; for f in app.st.fish.iter_mut() { f.cg = 34; f.lv = 341; } app.st.push_mods(); } app.st.team = app.st.fish.iter().take(3).map(|f| f.id.clone()).collect(); Panel::Pass },
        "trade" => Panel::Trade,
        "bank" => Panel::Bank,
        "furnace" => { app.lo = Some(Lo { i: 1, t: 0, h: 0.35, z: 0.5, g: 0.0, tm: 9.0, ok: 0.0, all: 0.0, end: false, n: 0 }); Panel::Furnace },
        "none" => Panel::None,
        // bể với nền và giờ cho trước: NGU_NEN, NGU_HOUR
        "tuthan" => { app.st.tut = Some(99); app.toast.1 = 0.0; if let Ok(k) = std::env::var("NGU_NEN") { app.st.bg = k; } Panel::None },
        // truyện: ht<chương> trang hành trình đang làm nhiệm vụ, hts<chương> đủ nhiệm vụ, htx đã xong hết; tr<chương>_<phần>_<câu>; vay<chương>; trum<chương> vào trận; tg, nb, tamma
        // bí cảnh: bc<vùng> trang chọn; bd<vùng>_<bước> bản đồ sau vài bước (máy tự đi); bp<vùng>_<bước> tới lúc chọn phúc; bl<chuyện> chuyện lạ; bf<vùng>_<bước> vào trận; bx thắng, bg gục; dv<vùng>_<sao> cảnh nhận di vật
        q if q == "bx" || q == "bg" || ["bc", "bd", "bp", "bl", "bf", "dv"].iter().any(|k| q.strip_prefix(k).map_or(false, |v| v.starts_with(|c: char| c.is_ascii_digit()))) => {
            use crate::bicanh::*; let e = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok()); let (kk, dk) = (e("NGU_CUA").unwrap_or(0), e("NGU_KHO").unwrap_or(1)); app.st.bi = None; app.bdu.k = kk; app.bdu.d = e("NGU_KHO"); app.st.bo_them(1, 64); app.st.tut = Some(99); app.toast.1 = 0.0; app.st.dau = 1; app.st.ch = 24; app.st.chx = 1; let v: Vec<usize> = q[2..].split('_').map(|x| x.parse().unwrap_or(0)).collect(); let i = v.first().copied().unwrap_or(3).clamp(1, 25) - 1; let k = v.get(1).copied().unwrap_or(0);
            for (j, f) in app.st.fish.iter_mut().enumerate() { f.cg = (MP[i].b + 3).min(45).saturating_sub(j as u32 % 2).max(1); f.lv = f.cg * 10 + 6; f.hg = 80.0; } let mut l: Vec<usize> = (0..app.st.fish.len()).collect(); l.sort_by_key(|&j| std::cmp::Reverse(app.st.fish[j].rk())); app.st.team = l.iter().take(3).map(|&j| app.st.fish[j].id.clone()).collect(); app.st.dvt = (0..25).map(|j| if j < 12 { (5 - j / 3) as u8 } else { 0 }).collect(); app.bdu.i = Some(i);
            if q.starts_with("bc") { if k > 0 { app.st.ch = i as u32; app.st.dvt = vec![]; } return Panel::Bc; } if q.starts_with("dv") { app.st.dvt = vec![0; 25]; let (mut b, d) = app.st.bi_thu(i, 0, (k.max(1) - 1).min(4), 5); b.tu_di(&d, true); app.st.bi = Some(b); let (q, _) = app.st.bi_ket(); app.qua = q; app.man = Some(dinh::Man { k: dinh::Canh::Dv { i, s: k.clamp(1, 5) as u8 }, t: std::env::var("NGU_KT").ok().and_then(|v| v.parse().ok()).unwrap_or(5.0), ra: 0.0 }); return Panel::None; }
            let hat = std::env::var("NGU_HAT").ok().and_then(|v| v.parse().ok()).unwrap_or(7u64); let la = q.starts_with("bl"); let (mut b, d) = app.st.bi_thu(if la { 2 } else { i }, kk, dk, hat); let mut n = 0;
            if q == "bx" || q == "bg" { if q == "bx" { app.st.dvt = vec![0; 25]; } b.tu_di(&d, true); if q == "bg" { b.cho = GUC; b.di.truncate(5); b.hp = vec![0.0; 3]; } app.st.bi = Some(b); return Panel::Bd; }
            if la { while b.di.len() < 2 { if b.cho == PHUC { b.lay(0); } else if b.cho == DUONG { let c = b.chon(); b.toi(c); } else if b.cho == TRAN { let t = b.dung_tran(&d).unwrap(); b.xong_tran(&t, true, &d); } else { b.chuyen(1); } } b.cho = CHUYEN; b.ev = v[0].min(CL.len() - 1) as u8; app.st.bi = Some(b); return Panel::Bd; }
            while n < 200 { n += 1; let du = b.di.len() >= k; if q.starts_with("bp") && du && b.cho == PHUC { break; } if q.starts_with("bd") && du && b.cho == DUONG { break; } if q.starts_with("bf") && du && b.cho == TRAN { break; } match b.cho { DUONG => { let c = b.chon(); b.toi(c); } TRAN => { let mut t = b.dung_tran(&d).unwrap(); for u in t.u.iter_mut().filter(|u| !u.foe) { u.hp *= 0.86; } b.xong_tran(&t, true, &d); } PHUC => { let j = b.chon_ph(); b.lay(j); } CHUYEN => { b.chuyen(1); } _ => break } }
            if b.di.len() > 1 { app.bdu.tu = Some((b.di.len() - 2, b.di[b.di.len() - 2] as usize)); } let tr = b.cho == TRAN; app.st.bi = Some(b); if q.starts_with("bf") && tr { let d = app.st.bi_doi(); app.bt = app.st.bi.as_ref().and_then(|b| b.dung_tran(&d)); return Panel::Fight; } Panel::Bd
        }
        q if q == "tg" || q == "nb" || q == "tamma" || q == "htx" || q == "tgf" || ["ht", "tr", "vay", "trum", "the"].iter().any(|k| q.strip_prefix(k).map_or(false, |v| v.starts_with(|c: char| c.is_ascii_digit() || c == 's'))) => {
            app.st.tut = Some(99); app.toast.1 = 0.0; let so = |s: &str| s.trim_start_matches(|c: char| !c.is_ascii_digit()).split('_').map(|v| v.parse::<usize>().unwrap_or(0)).collect::<Vec<_>>(); let v = so(q); let n = v.first().copied().unwrap_or(1).clamp(1, 25) - 1;
            let cap = |app: &mut App, c: u32| { for (j, f) in app.st.fish.iter_mut().enumerate() { f.cg = c.saturating_sub(j as u32 % 3).max(1); f.lv = f.cg * 10 + 6; f.hg = 80.0; } app.st.team = app.st.fish.iter().rev().take(3).map(|f| f.id.clone()).collect(); };
            app.st.ch = n as u32; let kt = std::env::var("NGU_KT").ok().and_then(|v| v.parse::<f32>().ok());
            if q == "htx" { app.st.ch = 25; cap(app, 45); return Panel::Ht; } if q == "tg" || q == "tgf" { cap(app, 30); app.st.ch = std::env::var("NGU_CH").ok().and_then(|v| v.parse().ok()).unwrap_or(11); if q == "tgf" { app.tg_vao(); return Panel::Fight; } app.st.tg_ngay(); app.st.tgd.m = 0.47; app.st.tgd.n = 1; app.st.tgd.q = 1; return Panel::Tg; }
            if q == "nb" || q == "tamma" { cap(app, 12); app.st.nbh = 9; for t in 0..7 { app.st.put("hon", t, 40); app.st.put("thao", t, 99); } let i = 0; { let f = &mut app.st.fish[i]; f.cg = 10; f.lv = 109; f.xp = f.need(); } let id = app.st.fish[i].id.clone(); app.itab = 2; if q == "tamma" { app.bt = app.st.nb_vao(i); return Panel::Fight; } return Panel::Info(id); }
            cap(app, MP[n].b.max(1)); if std::env::var("NGU_DU").is_ok() { app.st.qd_fix(); for w in app.st.wd.iter_mut() { w.s = 5; } } if q.starts_with("tr_") || q.starts_with("tr") && !q.starts_with("trum") { app.ban_loi(); app.man = Some(dinh::Man { k: dinh::Canh::Tr { i: n, phan: v.get(1).copied().unwrap_or(0).min(2), cau: v.get(2).copied().unwrap_or(0), lai: false }, t: kt.unwrap_or(4.0), ra: 0.0 }); return Panel::None; }
            if q.starts_with("vay") { app.st.chx = 2; app.qua = app.st.ch_nhan(); app.man = Some(dinh::Man { k: dinh::Canh::Vay { i: n }, t: kt.unwrap_or(5.0), ra: 0.0 }); return Panel::None; }
            app.st.ch_mo(); if q.starts_with("trum") || q.contains('s') { app.st.chq = 15; } else { app.st.ch_kiem(); } if q.starts_with("trum") { app.start_boss(n); return Panel::Fight; } if q.starts_with("the") { return Panel::None; } Panel::Ht
        }
        _ => Panel::Info(id)
    }
}

/// kịch bản bấm theo tên nút: NGU_KB="Hành trình;Vào;di" cùng NGU_BOT=<số khung> và NGU_BOT_X=1. Mỗi bước chờ nút có tên bắt đầu như vậy hiện ra, chụp ảnh kbNN.png rồi bấm thật.
/// "~30" chờ 30 khung, "?tên" không có thì thôi, "di" đi hết một chuyến bí cảnh, "di3" đi tới tầng 3, "luu" ghi lại bản lưu hiện tại thành kb.json, "@x,y" chạm một điểm (khung rộng 420), "^-300" vuốt lên 300
#[derive(Default)]
pub struct Kb { l: Vec<String>, j: usize, cho: u32, doi: u32, n: u32, pub chup: Option<String>, bam: Option<(Vec2, String)> }
impl Kb {
    pub fn moi() -> Option<Kb> { std::env::var("NGU_KB").ok().map(|v| Kb { l: v.split(';').map(String::from).collect(), cho: 20, ..Default::default() }) }
    /// vuốt dọc một đoạn dy, ngay giữa vùng cuộn
    fn keo(&mut self, app: &App, dy: f32) { let s = app.g.s; let (a, b) = if app.vung.1 > app.vung.0 { app.vung } else { (60.0, app.g.lh) }; let dy = dy.clamp(-(b - a) * 0.8, (b - a) * 0.8); let (x0, y0) = ((app.g.lw * 0.5 * s) as i32, (((a + b) * 0.5 - dy * 0.5) * s) as i32); let d = (dy * s) as i32; let _ = std::process::Command::new("sh").args(["-c", &format!("xdotool mousemove {x0} {y0} mousedown 1; for i in 1 2 3 4 5 6; do xdotool mousemove {x0} $(({y0}+({d})*$i/6)); sleep 0.05; done; sleep 0.2; xdotool mouseup 1")]).spawn(); self.cho = 60; }
    pub fn xong(&self) -> bool { self.j >= self.l.len() && self.bam.is_none() && self.chup.is_none() && self.cho == 0 }
    pub fn buoc(&mut self, app: &mut App, btns: &[(Rect, String)], khuat: &[(Rect, String)]) {
        let s = app.g.s; if self.cho > 0 { self.cho -= 1; return; }
        if let Some((p, _)) = self.bam.take() { let _ = std::process::Command::new("xdotool").args(["mousemove", &((p.x * s) as i32).to_string(), &((p.y * s) as i32).to_string(), "click", "1"]).status(); self.cho = 14; return; }
        let Some(v) = self.l.get(self.j).cloned() else { return }; if let Some(n) = v.strip_prefix('~') { self.cho = n.parse().unwrap_or(30); self.j += 1; return; } if let Some((x, y)) = v.strip_prefix('@').and_then(|q| q.split_once(',')) { let p = vec2(x.parse().unwrap_or(210.0), y.parse().unwrap_or(400.0)); self.n += 1; println!("KB {:02}: chạm {},{} ({:?})", self.n, p.x, p.y, app.panel); self.chup = Some(format!("kb{:02}.png", self.n)); self.bam = Some((p, String::new())); self.j += 1; return; }
        if let Some(d) = v.strip_prefix('^').and_then(|q| q.parse::<f32>().ok()) { self.keo(app, d); self.j += 1; return; } if v == "luu" { app.st.save(); game::cho_ghi(); let _ = std::fs::copy("save_denhatngutong2.json", "kb.json"); self.j += 1; return; }
        let (thoi, ten) = match v.strip_prefix('?') { Some(t) => (true, t.to_string()), None => (false, v.clone()) };
        let tim = |f: &dyn Fn(&str) -> bool| btns.iter().rev().find(|(_, t)| f(t)).map(|x| (x.0, x.1.clone(), false)).or_else(|| khuat.iter().find(|(_, t)| f(t)).map(|x| (x.0, x.1.clone(), true)));
        let nut = if ten.starts_with("di") && ten[2..].parse::<usize>().is_ok() || ten == "di" {
            let den = ten[2..].parse::<usize>().unwrap_or(99); if !matches!(app.panel, Panel::Bd | Panel::Fight) || app.st.bi.as_ref().map_or(true, |b| b.di.len() >= den && b.cho == crate::bicanh::DUONG && app.panel == Panel::Bd) { self.j += 1; self.doi = 0; return; }
            if app.panel == Panel::Fight { tim(&|t| ["Chọn phúc", "Ra khỏi bí cảnh", "Xem túi quà", "Đi tiếp"].contains(&t)) } else { let b = app.st.bi.clone().unwrap(); match b.cho { crate::bicanh::PHUC => { let t = crate::bicanh::PH[b.ba[b.chon_ph()] as usize].t; tim(&|x| x == t) } crate::bicanh::CHUYEN => { let c = crate::bicanh::CL[b.ev as usize].a[(self.n % 2) as usize].0; tim(&|x| x == c) } crate::bicanh::DUONG => { let loc = |v: &[(Rect, String)], an: bool| v.iter().filter(|(_, t)| t.starts_with("Ô ")).map(|x| (x.0, x.1.clone(), an)).collect::<Vec<_>>(); let mut l = loc(btns, false); if l.is_empty() { l = loc(khuat, true); } let k = b.chon(); l.get(b.toi_duoc().iter().position(|&x| x == k).unwrap_or(0)).cloned() } _ => tim(&|t| t == "Nhận hết và về" || t == "Về dưỡng sức" || t == "Cất vào tông môn") } }
        } else { tim(&|t| t.starts_with(ten.as_str())) };
        match nut {
            Some((r, t, an)) => { let y = r.y + r.h / 2.0; if an { let dy = (app.vung.0 + app.vung.1) * 0.5 - y; self.keo(app, dy); self.doi += 1; if self.doi > 30 { println!("KB: không cuộn tới được “{}”", ten); self.j = self.l.len(); } return; }
                self.n += 1; self.doi = 0; println!("KB {:02}: {} ({:?})", self.n, t, app.panel); self.chup = Some(format!("kb{:02}.png", self.n)); self.bam = Some((vec2(r.x + r.w / 2.0, y), t)); if !ten.starts_with("di") || ten.len() > 2 && ten[2..].parse::<usize>().is_err() { self.j += 1; } }
            None => { self.doi += 1; if self.doi > if thoi { 20 } else { 900 } { if !thoi { println!("KB: không thấy nút “{}” ở {:?}. Đang có: {}", ten, app.panel, btns.iter().map(|b| b.1.as_str()).collect::<Vec<_>>().join(" | ")); self.j = self.l.len(); } else { self.j += 1; } self.doi = 0; } }
        }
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
    for id in s.team.iter().filter(|x| !x.is_empty()) { if s.find(id).is_none() { b.push("đội hình có cá không còn tồn tại".into()); } }
    if s.fish.is_empty() { b.push("tông môn không còn con cá nào".into()); }
    if s.fish.len() > s.total_cap() { b.push(format!("số cá {} vượt sức chứa các hồ {}", s.fish.len(), s.total_cap())); }
    if s.own("ap") && s.eggs.len() > s.cap_t("ap") { b.push(format!("linh noãn {} vượt sức chứa Ôn dưỡng trì {}", s.eggs.len(), s.cap_t("ap"))); }
    b
}
