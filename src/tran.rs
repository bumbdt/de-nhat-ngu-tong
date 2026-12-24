// Trang trận đấu: sàn đấu cao gần hết bảng, cá đã hóa hình ra trận bằng dáng người, nút tuyệt kỹ có chân dung và thanh nộ, bốn công tắc nhanh.
use super::*;
use crate::da::{self, rgb, K};
use crate::tro::hai_nut;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

impl App {
    pub fn e_fight(&mut self, ui: &mut eg::Ui) {
        let Some(b) = self.bt.as_ref() else { self.open(Panel::Tower); return }; let w = ui.available_width(); let het = b.end > 0 && b.done && b.cut.0 <= 0.0; let h = (ui.clip_rect().height() - if het { 210.0 } else { 162.0 }).clamp(w * 0.98, w * 1.42); self.leg(ui, LegK::Tran, h);
        // tuyệt kỹ
        let b = self.bt.as_ref().unwrap(); let ds: Vec<(usize, Fish, String, String, f32, bool, bool)> = b.u.iter().enumerate().filter(|(_, u)| !u.foe).map(|(i, u)| { let k = u.sks.get(u.si % u.sks.len().max(1)).cloned().unwrap_or_default(); (i, u.f.clone(), sk_name(&k).to_string(), sk_el(&k).to_string(), (u.rg / 100.0).min(1.0) as f32, u.hp > 0.0, u.hp > 0.0 && u.rg >= 100.0 && b.end == 0) }).collect();
        let mut tung = None; let tg = self.t; let auto = self.st.a_sk > 0;
        if !het { da::luoi(ui, ds.len().max(1), ds.len(), 78.0, |ui, j, r| {
            let (i, f, ten, he, no, song, san) = &ds[j]; let q = ui.interact(r, ui.id().with(("chieu", j)), if *san { eg::Sense::click() } else { eg::Sense::hover() }); reg(&q, ten, *san); if q.clicked() { tung = Some(*i); } let cat = ui.clip_rect(); let nhay = if *san { 0.5 + 0.5 * (tg * 8.0).sin() } else { 0.0 };
            let (a, b) = if *san { (mix(rgb(0x8a6a2a), rgb(0xd8a845), nhay * 0.6), rgb(0x4a3414)) } else if *song { (rgb(0x21424a), rgb(0x152b30)) } else { (rgb(0x182427), rgb(0x121c1f)) }; da::khoi(cat, r, if *san { da::VANG } else { da::THE }, a, b);
            let p = eg::Rect::from_min_size(r.min + eg::vec2(6.0, 6.0), eg::vec2(48.0, 48.0)); self.chan_dung(cat, p, f, if *song { 1.0 } else { 0.35 }); da::de(cat, &format!("le_{}", he), p.max.x - 4.0, p.max.y - 3.0, 19.0); if !*song { da::de(cat, "u_so", p.center().x, p.center().y, 28.0); }
            let x = p.max.x + 7.0; let tw = r.max.x - x - 5.0; let mau = if *song { C_INK } else { C_DIM }; let g = { let mut jb = eg::text::LayoutJob::simple(ten.clone(), eg::FontId::proportional(12.0), mau, tw); jb.wrap.max_rows = 3; ui.painter().layout_job(jb) }; let gh = g.size().y; ui.painter().galley(eg::pos2(x, r.min.y + 30.0 - gh / 2.0), g, mau);
            let t0 = eg::Rect::from_min_size(eg::pos2(r.min.x + 7.0, r.max.y - 17.0), eg::vec2(r.width() - 14.0, 10.0)); da::khoi(cat, t0, da::RANH, rgb(0x0a1518), rgb(0x14262b)); if *no > 0.02 && *song { da::khoi(cat, eg::Rect::from_min_size(t0.min + eg::vec2(1.0, 1.0), eg::vec2(((t0.width() - 2.0) * no).max(8.0), 8.0)), da::DAY, if *san { rgb(0xfff0a8) } else { rgb(0xffc84a) }, if *san { rgb(0xf0a02a) } else { rgb(0xb87a1a) }); }
        }); }
        if let (Some(i), Some(b)) = (tung, self.bt.as_mut()) { b.skill(i); }
        // công tắc nhanh
        let trum = self.bt.as_ref().map_or(false, |b| b.mb.is_some() || b.tb.is_some()); let ct: Vec<(&str, String, bool)> = vec![("u_nhanh", if self.st.sp2 > 0 { "Tốc độ x2".into() } else { "Tốc độ x1".into() }, self.st.sp2 > 0), ("u_tu", "Tự tung chiêu".into(), auto), ("u_len", "Tự đánh tiếp".into(), self.leo), ("f_chop", "Cảnh tuyệt kỹ".into(), self.st.kocat == 0)]; let mut bam = None;
        da::luoi(ui, 4, 4, 58.0, |ui, j, r| { let (b, ten, on) = &ct[j]; let co = !(j == 2 && trum); let q = ui.interact(r, ui.id().with(("ct", j)), if co { eg::Sense::click() } else { eg::Sense::hover() }); reg(&q, ten, co); if q.clicked() { sfx("tap"); bam = Some(j); } let cat = ui.clip_rect(); let on = *on && co; da::khoi(cat, r, if on { da::VANG } else { da::THE }, if on { rgb(0x2a6a5a) } else { rgb(0x1c3338) }, if on { rgb(0x163a34) } else { rgb(0x122125) }); da::hinh(cat, b, r.center().x, r.min.y + 20.0, 28.0, if on { 1.0 } else { 0.55 }, if on { 0.0 } else { 0.8 }); da::vua(ui, r.center().x, r.max.y - 13.0, ten, 11.0, if on { C_INK } else { C_DIM }, r.width() - 4.0, 0.5); });
        match bam { Some(0) => { self.st.sp2 = 1 - self.st.sp2.min(1); } Some(1) => { self.st.a_sk = 1 - self.st.a_sk.min(1); } Some(2) => { self.leo = !self.leo; self.leo_t = self.t; } Some(3) => { self.st.kocat = 1 - self.st.kocat.min(1); if self.st.kocat > 0 { if let Some(b) = self.bt.as_mut() { b.cut.0 = 0.0; } } } _ => {} }
        if self.leo_buoc(het) { return; }
        // kết quả
        let Some(b) = self.bt.as_ref() else { return }; if b.end == 0 || !het { return; } let (win, res, mb, ai, tb) = (b.end == 1, b.result.clone(), b.mb, b.ai.is_some(), b.tb);
        ui.label(RichText::new(res).size(14.0).color(if win { C_GOLD } else { C_RED }));
        if tb.is_some() { let nhat = self.st.nhat(); let moi = nhat && self.st.tbn == 0 && win; let co = !self.st.team_a().is_empty() && (!nhat || self.st.thu_con() > 0) && !moi; match hai_nut(ui, (if moi { "Đăng cơ" } else { "Về bảng" }, if moi { K::Vang } else { K::Xanh }, true), (if nhat { "Thủ lượt nữa" } else if win { "Đấu tông kế" } else { "Đấu lại" }, K::Vang, co)) { Some(0) => { self.bt = None; self.open(Panel::Tb); if moi { self.dang_co(); } } Some(1) => self.tb_vao(), _ => {} } return; }
        if let Some(i) = mb { let co = !win && !self.st.team_a().is_empty(); match hai_nut(ui, ("Về bản đồ", K::Xanh, true), (if win { "Đã hạ trùm" } else { "Đánh lại" }, K::Vang, co)) { Some(0) => { self.bt = None; self.open(Panel::HMap(i)); } Some(1) => self.start_boss(i), _ => {} } return; }
        let n = self.st.ai; let (c, s) = (ai_c(n).min(45), n % 5); let lab = if ai { if !win { "Đánh lại".into() } else if s == 0 { format!("Sang ải {}", cg_name(c)) } else { "Cửa tiếp theo".into() } } else if win { format!("Lên tầng {}", self.st.th + 1) } else { "Đánh lại".into() }; let co = if ai { !self.st.team_a().is_empty() && n < 225 } else { !self.st.team_fish().is_empty() };
        match hai_nut(ui, ("Quay lại", K::Xanh, true), (&lab, K::Vang, co)) { Some(0) => { self.bt = None; self.open(if ai { Panel::Pass } else { Panel::Tower }); } Some(1) => if ai { self.start_ai(c, s) } else { self.start_fight() }, _ => {} }
    }
    /// tự đánh tiếp: thắng thì sang tầng, sang cửa kế; thua hoặc hết sức thì dừng. Trả về true khi vừa vào trận mới
    fn leo_buoc(&mut self, xong: bool) -> bool {
        let (thang, ai, trum) = self.bt.as_ref().map_or((false, false, true), |b| (b.end == 1, b.ai.is_some(), b.mb.is_some() || b.tb.is_some())); if trum { return false; }
        if !xong { self.leo_t = self.t; return false; } if !self.leo { return false; } if !thang { self.leo = false; return false; }
        if self.t - self.leo_t <= if self.st.sp2 > 0 { 0.7 } else { 1.1 } { return false; } self.leo_t = self.t; self.st.cho_doi_an();
        if (if ai { self.st.team_a() } else { self.st.team_fish() }).is_empty() { self.leo = false; self.say("Đội hình bị bệnh hoặc hết sức, dừng tự đánh."); }
        else if !ai { self.start_fight(); } else if self.st.ai < 225 { let n = self.st.ai; self.start_ai(ai_c(n).min(45), n % 5); } else { self.leo = false; } true
    }
    /// sàn đấu, vẽ thẳng bằng macroquad. Toạ độ trận là khung 680 x 666, phần cao dư dồn lên trên làm trời
    pub fn tran_ve(&mut self, x: f32, y: f32, aw: f32, ah: f32) {
        let Some(b) = self.bt.as_ref() else { return }; let g = &self.g; let k = aw / 680.0; let s = g.s; let tm = self.t; let sh = if b.shake > 0.0 { vec2(r() as f32 - 0.5, r() as f32 - 0.5) * b.shake * 44.0 } else { Vec2::ZERO };
        let cl = self.clip; let (cy0, cy1) = (y.max(cl.y), (y + ah).min(cl.y + cl.h)); let sc = |x: f32, y: f32, w: f32, h: f32| unsafe { get_internal_gl().quad_gl.scissor(Some(((x * s) as i32, (y * s) as i32, (w * s) as i32, (h.max(0.0) * s) as i32))); }; sc(x, cy0, aw, cy1 - cy0);
        let th = if let Some(i) = b.tb { let l = tongbang::TONG[i].le; if l.is_empty() { hex("#ffd84a") } else { hex(vs(&t("LE")[l][1])) } } else if b.mb.is_some() { hex("#ff5a4a") } else if let Some((c, _)) = b.ai { [hex("#4ad0c8"), hex("#5a9aff"), hex("#b07aff"), hex("#ffb04a"), hex("#ff6a8a")][(c as usize / 3) % 5] } else { [hex("#4ad0c8"), hex("#b07aff"), hex("#5a9aff"), hex("#ffb04a"), hex("#ff6a5a")][(b.n as usize / 5) % 5] };
        vfx::arena(g, x + sh.x * 0.4, y + sh.y * 0.4, aw, ah, tm, th, (b.n % 17) as f32 + b.ai.map_or(0.0, |a| a.0 as f32));
        let du = (ah - aw * 0.98).max(0.0); let vw = vfx::View { o: vec2(x, y + 62.0 * k + du * 0.78) + sh, k };
        // cá đứng dưới vẽ sau
        let mut tt: Vec<usize> = (0..b.u.len()).collect(); tt.sort_by(|p, q| b.u[*p].y.partial_cmp(&b.u[*q].y).unwrap_or(std::cmp::Ordering::Equal));
        for &ui in &tt { let u = &b.u[ui];
            if u.hp <= 0.0 && u.die > 0.55 { continue; }
            let d = if u.foe { -1.0 } else { 1.0 }; let hit = u.hit > 0.0 && u.hit <= 0.25; let hq = if hit { (u.hit / 0.25) as f32 } else { 0.0 };
            let p = vw.p(vec2(u.x + d * ((u.an / 0.35).min(1.0) as f32 * std::f32::consts::PI).sin() * 60.0 - d * hq * 22.0, u.y + (tm * 2.0 + u.x).sin() * 5.0)); let l = if u.boss { 92.0 } else { 55.0 } * k; let fd = (1.0 - u.die / 0.55).clamp(0.0, 1.0); let n = u.f.rk(); let ng = !u.f.hh.is_empty() && u.f.ng == 0;
            let af = vfx::Aff { sh: if u.sh > 0.0 { 1.0 } else { 0.0 }, burn: u.bn > 0.0 && fd == 1.0 && u.hit <= 0.25, slow: u.slow > 0.0 && fd == 1.0 && u.hit <= 0.25, stun: u.stun > 0.0 && fd == 1.0 && u.hit <= 0.25, buff: u.bf > 0.0 && fd == 1.0, rage: u.rg >= 100.0 && fd == 1.0 };
            g.ell(p.x, vw.p(vec2(0.0, u.y)).y + l * 1.25, l * 0.95 * fd, l * 0.16, 0.0, Color::new(0.0, 0.0, 0.0, 0.28 * fd));
            if g.fx.is_some() { if u.boss { g.fx_circle(p.x, p.y, l * 1.9, 0.94, alpha(hex("#ff4a3a"), 0.4 * fd)); } if n >= 2 { g.fx_aura(p.x, p.y, l * 1.8, alpha(rk_color(n), (0.2 + 0.07 * n as f32) * fd), WHITE, n, ui as f32 * 3.0); } } else if n >= 2 { g.circ(p.x, p.y, l * 1.6, alpha(rk_color(n), 0.12)); }
            vfx::aff_back(g, p, l, tm, &af); let toc = tm * if u.stun > 0.0 { 0.3 } else { 1.3 } + ui as f32; let ng_ = -0.3 * d * hq + u.die * 1.4 * d; let mo = fd * if af.slow { 0.85 } else { 1.0 };
            if ng { g.nguoi(&u.f.k, &look(&u.f), &nguoi::dang(&u.f), p.x, p.y - l * 0.34, l * 1.0 * (1.0 - u.die * 0.4), d, toc, ng_ * 0.7, mo, 0.0); } else { g.fish(&u.f.k, &look(&u.f), p.x, p.y, l * (1.0 - u.die * 0.5), d, toc, ng_, mo); }
            if hit { g.fx_star(p.x, p.y, l * 2.1, alpha(WHITE, hq * 0.6)); } vfx::aff_front(g, p, l, tm, &af);
            // thanh máu: phần trắng tụt chậm theo sau; thanh nộ mảnh bên dưới
            if fd == 1.0 { let bw = if u.boss { 156.0 } else { 108.0 } * k; let (bx, by) = (vw.o.x + u.x * k - bw / 2.0, vw.o.y + u.y * k + l + 12.0 * k); let q = |v: f64| (v / u.max).clamp(0.0, 1.0) as f32; let c = if u.foe { hex("#ff5a4a") } else { hex("#4fe0a0") };
                g.hop(bx - 2.5, by - 2.5, bw + 5.0, 13.5, da::RANH, rgb(0x080f12), rgb(0x18282e)); let hv = (bw * q(u.hv)).max(0.0); if hv > 5.0 { g.hop(bx, by, hv, 8.5, da::DAY, rgb(0xfffbe0), rgb(0xe8e0b8)); } let hp = bw * q(u.hp.max(0.0).min(u.hv).max(if u.hit > 0.25 { u.hv } else { 0.0 })); if hp > 5.0 { g.hop(bx, by, hp, 8.5, da::DAY, mix(c, WHITE, 0.25), mix(c, BLACK, 0.2)); }
                let nw = bw * (u.rg / 100.0).min(1.0) as f32; g.rect(bx + 3.0, by + 12.5, bw - 6.0, 3.2, Color::new(0.02, 0.04, 0.06, 0.8)); g.rect(bx + 3.0, by + 12.5, (nw - 6.0).max(0.0), 3.2, if u.rg >= 100.0 { mix(hex("#ffd84a"), WHITE, 0.5 + 0.5 * (tm * 9.0).sin()) } else { hex("#ffc23a") }); g.bt(&format!("le_{}", u.f.le), bx - 8.0, by + 5.0, 21.0, 1.0, 0.0); }
        }
        for v in &b.v { vfx::draw(g, v, vw, tm); } vfx::arena_front(g, x, y, aw, ah, tm, th);
        for e in &b.fx { if e.t > 1.0 { continue; } let pop = 1.0 + 0.55 * ((e.t - 0.82) * 5.5).max(0.0) * if e.z > 1.0 { 1.0 } else { 0.4 }; let sz = if e.z > 2.0 { 23.0 } else if e.z > 1.0 { 18.0 } else { 15.0 } * pop; let p = vw.p(vec2(e.x, e.y)); let a = (e.t * 2.2).min(1.0); let hw = g.ttw_zoom(&e.s, sz) / 2.0; g.chu_noi(&e.s, p.x.clamp(x + 3.0 + hw, (x + aw - 3.0 - hw).max(x + 3.0 + hw)), p.y, sz, alpha(e.c, a)); }
        // tổng máu hai bên ở đỉnh sàn
        if b.end == 0 { for foe in [false, true] { let (hp, mx) = b.u.iter().filter(|u| u.foe == foe).fold((0.0, 0.0), |a, u| (a.0 + u.hp.max(0.0), a.1 + u.max)); if mx <= 0.0 { continue; } let bw = aw / 2.0 - 34.0; let bx = if foe { x + aw / 2.0 + 24.0 } else { x + 10.0 }; let q = (hp / mx) as f32; let c = if foe { hex("#ff5a4a") } else { hex("#4fe0a0") }; g.hop(bx, y + 10.0, bw, 15.0, da::RANH, rgb(0x080f12), rgb(0x18282e)); let fw = (bw - 2.0) * q; if fw > 8.0 { g.hop(if foe { bx + bw - 1.0 - fw } else { bx + 1.0 }, y + 11.0, fw, 13.0, da::DAY, mix(c, WHITE, 0.2), mix(c, BLACK, 0.22)); } let tx = fmt_num(hp.ceil()); g.text_c(&tx, bx + bw / 2.0, y + 22.0, 11.5, WHITE); } g.bt("f_lichluyen", x + aw / 2.0, y + 18.0, 38.0, 1.0, 0.0); }
        // màn xuất chiêu
        if b.cut.0 > 0.0 { if let Some(u) = b.u.get(b.cut.2) {
            let q = 1.0 - b.cut.0 / b.cut.1; let inn = (q * 5.0).min(1.0); let ou = ((1.0 - q) * 6.0).min(1.0); let e = inn.min(ou); let d = if u.foe { -1.0 } else { 1.0 }; let ec = b.ban.as_ref().map_or(WHITE, |b| b.1); let cy = y + ah * 0.5; let bh = aw * 0.27 * e; let ng = !u.f.hh.is_empty() && u.f.ng == 0;
            g.rect(x, y, aw, ah, Color::new(0.0, 0.01, 0.03, 0.68 * e)); let sl = aw * 0.07 * d; let dk = mix(ec, BLACK, 0.80); g.tri(vec2(x, cy - bh + sl), vec2(x + aw, cy - bh - sl), vec2(x + aw, cy + bh - sl), dk); g.tri(vec2(x, cy - bh + sl), vec2(x + aw, cy + bh - sl), vec2(x, cy + bh + sl), dk);
            for (o, t) in [(-bh, 2.6), (bh, 2.6), (-bh + 6.0, 0.8), (bh - 6.0, 0.8)] { g.line(x, cy + o + sl, x + aw, cy + o - sl, t, ec); }
            for i in 0..16 { let h = (i as f32 * 0.618).fract(); let yy = cy - bh * 0.9 + bh * 1.8 * h; let u = (tm * (1.8 + h) + i as f32 * 0.37).fract(); let xx = if d > 0.0 { x + aw * (1.2 - 1.5 * u) } else { x + aw * (-0.2 + 1.5 * u) }; g.fx_beam(vec2(xx, yy), vec2(xx + d * aw * 0.28, yy), 1.6 + 2.0 * h, alpha(ec, 0.65 * e), 0.0, 1.0); }
            let fx = x + aw * (0.5 - d * (0.24 + 0.55 * (1.0 - inn).powi(2)) + d * q * 0.035); let fs = aw * 0.19; g.fx_circle(fx, cy, fs * 1.75, 1.0, alpha(ec, 0.75 * e)); g.fx_aura(fx, cy, fs * 1.8, alpha(ec, 0.9 * e), WHITE, 6, 2.0);
            sc(x, (cy - bh - sl.abs()).max(cy0), aw, ((cy + bh + sl.abs()).min(cy1) - (cy - bh - sl.abs()).max(cy0)).max(0.0)); if ng { g.nguoi(&u.f.k, &look(&u.f), &nguoi::dang(&u.f), fx, cy + fs * 0.35, fs * 0.92, d, tm * 1.4, -0.04 * d, 1.0, 0.0); } else { g.fish(&u.f.k, &look(&u.f), fx, cy + 4.0, fs, d, tm * 1.6, -0.06 * d, 1.0); } sc(x, cy0, aw, cy1 - cy0);
            if let Some((tx, c, _, sub)) = &b.ban { let mut z = 27.0; let mw = aw * 0.48; let ls = loop { let l: Vec<&str> = tx.split(' ').collect(); let m = (l.len() + 1) / 2; let v = if g.ttw_zoom(tx, z) > mw && l.len() > 1 { vec![l[..m].join(" "), l[m..].join(" ")] } else { vec![tx.clone()] }; if z < 14.0 || v.iter().all(|s| g.ttw_zoom(s, z) <= mw) { break v; } z -= 1.0; };
                let tcx = x + aw * (0.5 + d * 0.24) + d * (1.0 - inn).powi(2) * aw * 0.5; let mut ty = cy + z * 0.35 - (ls.len() as f32 - 1.0) * z * 0.6 - if sub.is_empty() { 0.0 } else { 9.0 }; for l in &ls { g.chu_noi(l, tcx, ty, z, alpha(mix(*c, WHITE, 0.45), e)); ty += z * 1.2; } if !sub.is_empty() { g.text_c(sub, tcx, ty + 2.0, 12.5, alpha(hex("#fff6c0"), e)); } }
        } } else if let Some((tx, c, lf, sub)) = &b.ban { let a = (lf * 3.0).min(1.0); let z = 21.0; let tw = g.ttw_zoom(tx, z); let by = y + 34.0; g.hop(x + aw / 2.0 - tw / 2.0 - 20.0, by, tw + 40.0, if sub.is_empty() { 34.0 } else { 52.0 }, da::VANG, alpha(rgb(0x24454d), 0.86 * a), alpha(rgb(0x0a1418), 0.86 * a)); g.chu_noi(tx, x + aw / 2.0, by + 24.5, z, alpha(*c, a)); if !sub.is_empty() { g.text_c(sub, x + aw / 2.0, by + 43.0, 12.5, alpha(hex("#fff6c0"), a)); } }
        if b.end > 0 && b.done && b.cut.0 <= 0.0 { let win = b.end == 1; let c = if win { hex("#ffd84a") } else { hex("#ff6a5a") }; let (cx, cy) = (x + aw / 2.0, y + ah * 0.44); g.rect(x, y, aw, ah, Color::new(0.0, 0.0, 0.02, 0.38)); if win { g.fx_circle(cx, cy, aw * 0.36, 1.0, alpha(c, 0.55)); g.fx_aura(cx, cy, aw * 0.46, alpha(c, 0.5), WHITE, 5, 1.0); for i in 0..12 { let u = (tm * 0.4 + i as f32 * 0.31).fract(); g.fx_star(x + aw * (i as f32 * 0.618).fract(), y + ah * (1.0 - u), 17.0 * (1.0 - u), c); } } g.chu_noi(if win { "ĐẠI THẮNG" } else { "BẠI TRẬN" }, cx, cy + 14.0, 42.0, c); }
        g.rline(x, y, aw, ah, 1.5, alpha(mix(th, WHITE, 0.2), 0.6)); sc(cl.x, cl.y, cl.w, cl.h);
    }
}
