// Hành trình: thẻ chương dưới thanh trên, trang chương đang đi (nhiệm vụ, boss, quà), Long Lân Đồ ghép từ vảy rồng, danh sách 25 chương.
use super::*;
use crate::chuong::{la_tg, nv_thuong, quyen, CH, QUYEN, SO};
use crate::da::{self, rgb, K};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// chỗ thẻ chương ở màn chính
pub fn o_the(lw: f32) -> Rect { Rect::new(7.0, 52.0, lw - 14.0, 51.0) }
/// việc nên làm tiếp theo
#[derive(Clone, Copy, PartialEq)] pub enum Buoc { Mo, Lam(usize), Trum, Vay, Het }
impl State {
    pub fn buoc_ke(&self) -> Buoc { if self.het_truyen() { Buoc::Het } else if self.chx == 0 { Buoc::Mo } else if self.chx == 2 { Buoc::Vay } else if self.nv_so() == 4 { Buoc::Trum } else {
        // nhiệm vụ gần xong nhất đứng trước, riêng việc lên cảnh giới để sau cùng
        let mut ds: Vec<usize> = (0..4).filter(|&j| self.chq & 1 << j == 0).collect(); ds.sort_by(|&a, &b| { let q = |j: usize| { let (v, n) = self.nv_tien(j); (v / n).min(1.0) - if CH[self.chi()].nv[j].k == "cg" { 2.0 } else { 0.0 } }; q(b).partial_cmp(&q(a)).unwrap_or(std::cmp::Ordering::Equal) }); Buoc::Lam(ds.first().copied().unwrap_or(0)) } }
}
impl Gfx {
    /// một vảy rồng xoay góc g; bong: 1 là bóng đen
    pub fn lan(&self, vang: bool, x: f32, y: f32, k: f32, g: f32, bong: f32, a: f32) {
        let Some(q) = quai::o(if vang { "lan" } else { "landen" }) else { return }; if self.fx.is_none() { self.circ(x, y, 14.0 * k, if vang { rgb(0xffc23a) } else { rgb(0x4a3a78) }); return; } let s = self.s; let (cs, sn) = (g.cos(), g.sin()); let (u0, v0, u1, v1) = (q[0] / boss_bang::RONG, q[1] / boss_bang::CAO, (q[0] + q[2]) / boss_bang::RONG, (q[1] + q[3]) / boss_bang::CAO); let n = vec4(fx::QUAI, 0.0, 0.0, bong); let c = Color::new(1.0, 1.0, 1.0, a);
        let p = |a: f32, b: f32| { let (a, b) = ((a - q[6]) * k, (b - q[7]) * k); vec2(x + a * cs - b * sn, y + a * sn + b * cs) * s }; let (w, h) = (q[4], q[5]); draw_mesh(&Mesh { vertices: vec![fx::vx(p(0.0, 0.0), u0, v0, c, n), fx::vx(p(w, 0.0), u1, v0, c, n), fx::vx(p(w, h), u1, v1, c, n), fx::vx(p(0.0, h), u0, v1, c, n)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }
}

/// việc giúp đội mạnh lên trước khi gặp boss
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Kh { An, Doi, Deo, Cap, He, Ren }
impl State {
    /// ba con khỏe nhất gọi ra trận được ngay
    pub fn doi_manh(&self) -> Vec<usize> { let mut l: Vec<(usize, f64)> = self.fish.iter().enumerate().filter(|(_, f)| f.ill.is_empty() && f.bq == 0 && f.tk != "xa").map(|(i, f)| (i, f.cp())).collect(); l.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)); l.into_iter().take(3).map(|x| x.0).collect() }
    /// lời khuyên khi boss còn quá sức, việc có lợi ngay đứng trước: (biểu tượng, việc, ghi chú, nhãn nút, loại)
    pub fn meo_manh(&self, i: usize) -> Vec<(String, String, String, &'static str, Kh)> {
        let mut o = vec![]; let nay = self.team_a(); let hay = self.doi_manh(); let cp = |l: &[usize]| l.iter().map(|&j| self.fish[j].cp()).sum::<f64>(); let (a, b) = (cp(&nay), cp(&hay));
        if self.team.iter().filter_map(|id| self.find(id)).any(|j| { let f = &self.fish[j]; f.hg < 15.0 && f.ill.is_empty() && f.tk != "xa" }) { o.push(("nd_no".into(), "Cho đội ăn no".into(), "Con đói thì không chịu ra trận".into(), "Cho ăn", Kh::An)); }
        else if b > a * 1.04 { o.push(("t_detu".into(), "Đưa ba con khỏe nhất ra trận".into(), if a > 0.0 { format!("Chiến lực đội từ {} lên {}", fmt_num(a), fmt_num(b)) } else { format!("Chiến lực đội {}", fmt_num(b)) }, "Đổi đội", Kh::Doi)); }
        if nay.iter().any(|&j| (0..3).any(|k| self.bag.iter().any(|e| e.i == k && e.v > self.fish[j].eqv(k)))) { o.push(("f_kho".into(), "Đeo pháp bảo tốt hơn".into(), "Trong túi có món mạnh hơn món đang đeo".into(), "Đeo ngay", Kh::Deo)); }
        let c = MP[i].b; if let Some(&y) = nay.iter().min_by_key(|&&j| self.fish[j].cg) { let f = &self.fish[y]; if f.cg < c { o.push(("f_lichluyen".into(), format!("Luyện cả đội tới {}", cg_name(c)), format!("{} mới {}, còn {} cảnh giới", f.n, cg_name(f.cg), c - f.cg), "Luyện", Kh::Cap)); } }
        let k = tongbang::khac_he(CH[i].le); if !nay.is_empty() && !nay.iter().any(|&j| self.fish[j].le == k) { let ten = |k: &str| vs(&t("LE")[k][0]).to_string(); o.push((format!("le_{}", k), format!("Mang theo một con hệ {}", ten(k)), format!("{} khắc {}, đánh boss này đau hơn 30%", ten(k), ten(CH[i].le)), "Tìm cá", Kh::He)); }
        o.push(("f_ren".into(), "Rèn pháp bảo cho cả đội".into(), "Mỗi con đeo đủ kiếm, giáp, linh châu".into(), "Rèn", Kh::Ren)); o.truncate(3); o
    }
}

impl App {
    /// làm theo lời khuyên
    fn lam_kh(&mut self, k: Kh) {
        match k {
            Kh::An => { let n = self.st.cho_doi_an(); self.say(if n > 0 { "Cả đội đã ăn no." } else { "Không đủ linh thạch mua mồi." }); self.st.save(); }
            Kh::Doi => { let hay = self.st.doi_manh(); let ten = hay.iter().map(|&j| self.st.fish[j].n.clone()).collect::<Vec<_>>().join(", "); self.st.team = hay.iter().map(|&j| self.st.fish[j].id.clone()).collect(); self.st.cho_doi_an(); self.say(format!("Đội ra trận: {}. Đã cho ăn no.", ten)); self.st.save(); }
            Kh::Deo => { let mut l = self.st.team_a(); l.sort_by(|&a, &b| self.st.fish[b].cp().partial_cmp(&self.st.fish[a].cp()).unwrap_or(std::cmp::Ordering::Equal)); for j in l { self.st.equip_best(j); } self.say("Cả đội đã đeo món tốt nhất trong túi."); self.st.save(); }
            Kh::Cap => { let l = self.st.team_a(); let v = l.iter().min_by_key(|&&j| self.st.fish[j].cg).map_or(0, |&j| self.st.best_map(&self.st.fish[j])); self.go(Panel::HMap(v)); self.say("Gửi cá vào vùng này, cá tự đánh quái lên cấp mà vẫn ở trong đội."); }
            Kh::He => { self.go(Panel::List); self.say("Mở từng con để xem linh căn, thẻ Chỉ số."); }
            Kh::Ren => self.go(Panel::Shop(3)),
        }
    }
    /// tới đúng trang để làm một loại nhiệm vụ
    pub fn nv_toi(&mut self, k: &str) {
        let k = k.trim_start_matches('+'); let (p, ten): (Panel, &str) = match k {
            "coin" => (Panel::Mine, ""), "ai" => (Panel::Pass, "Vượt ải"), "gieo" | "hai" => (Panel::Garden, ""), "lo" | "dan" => (Panel::Alchemy, "Đan phòng"), "ban" => (Panel::Trade, "Thương hội"), "tb" => (Panel::Tb, "Vạn Tông Bảng"), "th" => (Panel::Tower, "Thí Luyện Tháp"), "hatch" | "lai" => (Panel::Breed, ""), "quai" => (Panel::HMap(self.st.chi()), "Lịch luyện"), "boss" => (Panel::Hunt, "Lịch luyện"),
            "ren" => (Panel::Shop(3), ""), "xa" => (Panel::Xa, "Thám hiểm"), "ev" => (Panel::Event, "Sự kiện"), "don" => (Panel::Don, "Thỉnh cầu"), "dl" => (Panel::DongPhu, "Động phủ"), "wdn" => (Panel::Worlds, "Chinh phạt"), "tg" => (Panel::Tg, "Boss thế giới"), "thang" => (Panel::Dua, "Đua cá"), "td" => (Panel::Tde, "Kỳ ngộ"), "fed" => { self.open(Panel::None); self.say("Chạm vào mặt nước để rải mồi cho cá."); return }
            _ => (if k.starts_with("rk") { Panel::Breed } else { Panel::List }, "") };
        if let Some(c) = self.st.khoa(ten) { self.say(format!("{} mở khi có cá đạt {}. Cho cá ăn đều để lên cấp nhanh.", ten, cg_name(c))); return; } let p2 = p.clone(); self.go(p);
        match k { "hh" => self.say("Mở một con cá từ Tráng Thọ trở lên, thẻ Hóa hình."), "cg" => self.say("Cho cá ăn, dùng đan, gửi đi lịch luyện để đầy kinh nghiệm rồi đột phá."), "hatch" => self.say("Ghép hai con cá từ cấp 10 để có linh noãn, hoặc mua ở Khu chợ."), "ren" => self.say("Rèn ở trang này, tốn khoáng thạch và yêu đan."), k if k.starts_with("rk") => self.say("Kết đạo lữ cá phẩm cao, hoặc niết bàn trùng sinh."), _ => {} } let _ = p2;
    }
    /// chạm thẻ chương: làm đúng việc kế tiếp
    pub fn chuong_toi(&mut self) {
        let i = self.st.chi(); match self.st.buoc_ke() { Buoc::Mo => self.ke_truyen(i, 0, false), Buoc::Vay => self.ke_truyen(i, 2, false), Buoc::Lam(j) => { let k = CH[i].nv[j].k; if k == "+fed" { self.nv_toi(k); } else { self.back.clear(); self.nv_toi(k); } } Buoc::Trum | Buoc::Het => self.open(Panel::Ht) }
    }
    /// thẻ chương: ảnh boss, tên chương, việc đang làm và tiến độ
    pub fn the_chuong(&mut self) {
        let g = &self.g; let o = o_the(g.lw); let t = self.t; let i = self.st.chi(); let c = &CH[i]; let b = self.st.buoc_ke(); let goi = matches!(b, Buoc::Mo | Buoc::Trum | Buoc::Vay); let trong = |p: Vec2| o.contains(p); let giu = self.inp.down && trong(self.inp.pos) && self.inp.moved < 12.0; let n = if goi { 0.5 + 0.5 * (t * 3.4).sin() } else { 0.0 };
        let (a, d) = match b { Buoc::Trum => (mix(rgb(0x6a2a26), rgb(0xa8453a), n), rgb(0x2c1214)), Buoc::Mo | Buoc::Vay => (mix(rgb(0x5a4720), rgb(0x8a6c2e), n), rgb(0x2a2110)), _ => (rgb(0x21484f), rgb(0x11282d)) }; g.hop(o.x, o.y + if giu { 1.0 } else { 0.0 }, o.w, o.h, da::VANG, a, d);
        // ảnh
        let r = Rect::new(o.x + 5.0, o.y + 5.0, 41.0, 41.0); g.hop(r.x, r.y, r.w, r.h, da::O_DO, if b == Buoc::Trum { rgb(0xcf5a4c) } else { rgb(0xc9a050) }, rgb(0x3a4a50)); let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        match b { Buoc::Vay => { g.fx_quang(cx, cy, 30.0, Color::new(1.0, 0.85, 0.5, 0.6)); g.lan(true, cx, cy, 0.72, (t * 1.4).sin() * 0.15, 0.0, 1.0); } Buoc::Het => g.bt("f_tongbang", cx, cy, 38.0, 1.0, 0.0), _ => g.quai_o(c.sp, r.x + 3.0, r.y + 3.0, r.w - 6.0, r.h - 6.0, 0.0, if b == Buoc::Trum { 0.0 } else { 0.45 }, WHITE) }
        let x = r.x + r.w + 9.0; let w = o.x + o.w - x - 30.0; let y1 = o.y + 16.0; let y2 = o.y + 35.5;
        match b {
            Buoc::Het => { g.text_vua("Hành trình viên mãn", x, y1, 14.0, w, 0.0, rgb(0xfbe3a6)); g.text_vua(&if self.st.nhat() { "Thủ ngôi đầu và săn boss thế giới mỗi ngày".to_string() } else { format!("Đích cuối: Vạn Tông Bảng, đang hạng {}", tongbang::hang_chu(self.st.hang())) }, x, y2, 12.5, w, 0.0, INK); }
            _ => {
                let so = self.st.nv_so(); let l = g.text_vua(&format!("Chương {} · {}", i + 1, c.t), x, y1, 14.0, w - 48.0, 0.0, rgb(0xfbe3a6)); let _ = l;
                if matches!(b, Buoc::Lam(_)) { for j in 0..4 { let on = self.st.chq & 1 << j != 0; g.hop(o.x + o.w - 72.0 + j as f32 * 11.0, y1 - 4.5, 9.0, 9.0, da::DAY, if on { rgb(0xf3cb6b) } else { rgb(0x2a4148) }, if on { rgb(0xb27a28) } else { rgb(0x1a2a2f) }); } }
                match b { Buoc::Lam(j) => { let (v, m) = self.st.nv_tien(j); let q = (v / m) as f32; let pw = w - 4.0; g.hop(x, y2 - 8.5, pw, 17.0, da::RANH, rgb(0x0a1518), rgb(0x14262b)); let f = ((pw - 2.0) * q).max(if v > 0.0 { 15.0 } else { 0.0 }); if f > 0.0 { g.hop(x + 1.0, y2 - 7.5, f, 15.0, da::DAY, rgb(0x3f8f86), rgb(0x22585a)); } let r = format!("{}/{}", fmt_num(v.floor()), fmt_num(m)); let rw = g.tw(&r, 11.5); g.text(&r, x + pw - rw - 7.0, y2 + 4.0, 11.5, GOLD); g.text_vua(c.nv[j].t, x + 8.0, y2, 12.0, pw - rw - 24.0, 0.0, INK); let _ = so; }
                    _ => { let s = match b { Buoc::Mo => format!("Chuyện mới: {}", c.dan), Buoc::Trum => if self.st.st.get("thuach").copied().unwrap_or(0.0) as usize == i + 1 { format!("Chưa thắng {}, xem cách mạnh lên", MP[i].boss) } else { format!("{} đang chờ bạn", MP[i].boss) }, _ => format!("Nhận vảy rồng thứ {}", i + 1) }; g.text_vua(&s, x, y2, 12.8, w, 0.0, INK); } }
            }
        }
        g.bt("u_toi", o.x + o.w - 15.0 + if goi { n * 2.0 } else { 0.0 }, o.y + o.h / 2.0, 16.0, 0.95, 0.0);
        let hit = self.inp.click.map_or(false, trong); note_btn(o.x, o.y, o.w, o.h, "Thẻ chương", hit); if hit { sfx("tap"); self.inp.click = None; self.chuong_toi(); }
    }
    /// hệ số của boss chương với đội đang chọn; boss cũ đánh lại thì giữ nguyên sức gốc. Nhớ theo đội, đội đổi thì đo lại
    pub fn trum_he(&mut self, i: usize) -> (f64, f64) {
        if self.st.het_truyen() || self.st.ch as usize != i { return (1.0, 1.0); } let l = self.st.team_a(); if l.is_empty() { return (1.0, 1.0); } let doi: Vec<Fish> = l.iter().map(|&j| self.st.fish[j].clone()).collect(); let th = self.st.trum_thuong(i);
        let khoa = format!("{}|{:.0}|{:.0}|{}", i, th * 100.0, doi.iter().map(|f| f.cp()).sum::<f64>().max(1.0).ln() * 40.0, doi.iter().map(|f| f.id.as_str()).collect::<Vec<_>>().join(",")); if self.trk.0 != khoa { self.trk = (khoa, trum_suc(i, &doi, th)); } self.trk.1
    }
    /// đánh thử trong đầu vài trận để đoán cơ hội thắng; nhớ kết quả theo đội và đối thủ
    pub fn du_doan(&mut self, ten: &str, f: impl Fn(Vec<Fish>) -> Battle) -> f32 {
        let doi: Vec<Fish> = self.st.team_a().iter().map(|&j| self.st.fish[j].clone()).collect(); let khoa = format!("{}|{:.0}|{}", ten, doi.iter().map(|f| f.cp()).sum::<f64>().max(1.0).ln() * 40.0, doi.iter().map(|f| f.id.as_str()).collect::<Vec<_>>().join(",")); if self.dd.0 == khoa { return self.dd.1; }
        let mut w = 0; if !doi.is_empty() { for _ in 0..7 { let mut b = f(doi.clone()); let mut n = 0; while b.end == 0 && n < 1500 { b.cut.0 = 0.0; b.step(0.07, true); n += 1; } if b.end == 1 { w += 1; } } } let v = if doi.is_empty() { -1.0 } else { w as f32 / 7.0 }; self.dd = (khoa, v); v
    }
    /// chữ và màu của mức dự đoán
    pub fn doan_chu(v: f32) -> (&'static str, Color) { if v < 0.0 { ("Chưa có đội", rgb(0x7a8a8e)) } else if v > 0.92 { ("Nắm chắc", rgb(0x4fae76)) } else if v > 0.6 { ("Vừa sức", rgb(0x3f9f96)) } else if v > 0.25 { ("Khó", rgb(0xd08a2a)) } else { ("Rất khó", rgb(0xcf5a4c)) } }
    /// tranh boss trong một ô của bảng
    pub fn boss_tai(&mut self, cat: eg::Rect, r: eg::Rect, sp: &'static str, bong: f32) { if cat.intersects(r) { self.ov.push((cat, Box::new(move |g: &Gfx, t: f32| g.quai_o(sp, r.min.x, r.min.y, r.width(), r.height(), t, bong, WHITE)))); } }
    /// đặc tính của boss: biểu tượng, tác dụng, mẹo
    pub fn e_luat(&mut self, ui: &mut eg::Ui, l: &[luat::Luat]) { for q in l { let (ten, bi, td, meo) = q.mo_ta(); let l = da::the_hinh(ui, 34.0, 34.0, da::THE, Some((rgb(0x2a2d38), rgb(0x181b23))), &[], false, |ui| { ui.label(RichText::new(format!("{}: {}", ten, td)).size(13.0)); note(ui, &format!("Mẹo: {}", meo)); }); da::hinh(ui.clip_rect(), bi, l.anh.center().x, l.anh.center().y, 36.0, 1.0, 0.0); } }
    pub fn e_ht(&mut self, ui: &mut eg::Ui) {
        let i = self.st.chi(); let c = &CH[i]; let m = &MP[i]; let w = ui.available_width(); let het = self.st.het_truyen(); let b = self.st.buoc_ke();
        if het { self.leg(ui, LegK::Lan, w * 0.64); let nhat = self.st.nhat(); ui.label(RichText::new("Hai mươi lăm vảy đã về đủ. Hồ nhà hôm nào cũng đông.").size(14.5).color(C_GOLD)); note(ui, if nhat { "Bạn đang giữ ngôi đầu Vạn Tông Bảng. Mỗi ngày còn có lượt thủ ngôi và boss thế giới." } else { "Đích cuối cùng: đưa tông môn lên hạng nhất Vạn Tông Bảng." }); match crate::tro::hai_nut(ui, ("Boss thế giới", K::Xanh, true), ("Vạn Tông Bảng", K::Vang, true)) { Some(0) => self.go(Panel::Tg), Some(1) => self.go(Panel::Tb), _ => {} } }
        else {
            self.leg(ui, LegK::Chuong(i), w * 0.58);
            let nut = match b { Buoc::Mo => "Mở chương", _ => "Nghe lại" }; let l = da::the_hinh(ui, 44.0, 44.0, if b == Buoc::Mo { da::VANG } else { da::THE }, if b == Buoc::Mo { Some((rgb(0x4a3c1c), rgb(0x241d10))) } else { None }, &[(nut, true, if b == Buoc::Mo { K::Vang } else { K::Xanh })], false, |ui| { ui.label(RichText::new(c.dan).size(14.5)); note(ui, &format!("Quyển {}, {}. Cấp {}", quyen(i) + 1, QUYEN[quyen(i)].0, lv_r(i))); }); da::hinh(ui.clip_rect(), "t_hanh", l.anh.center().x, l.anh.center().y, 48.0, 1.0, 0.0); if l.nut.is_some() { if b == Buoc::Mo { self.ke_truyen(i, 0, false); } else { self.ke_truyen(i, 0, true); } return; }
            if matches!(b, Buoc::Trum | Buoc::Vay) { let (r, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), 26.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::hinh(cat, "u_ok", r.min.x + 12.0, r.center().y, 21.0, 1.0, 0.0); da::vua(ui, r.min.x + 28.0, r.center().y, "Đã xong cả bốn nhiệm vụ của chương", 13.5, C_GREEN, r.width() - 30.0, 0.0); }
            else if b != Buoc::Mo {
                h2(ui, &format!("Nhiệm vụ ({}/4)", self.st.nv_so())); let mut toi = None;
                for j in 0..4 { let q = &c.nv[j]; let (v, n) = self.st.nv_tien(j); let xong = self.st.chq & 1 << j != 0; let (x, gt, ng) = nv_thuong(i, j); let l = da::the_hinh(ui, 40.0, 40.0, da::THE, if xong { Some((rgb(0x1b3a30), rgb(0x12271f))) } else { None }, if xong { &[] } else { &[("Tới", true, K::Vang)] }, false, |ui| {
                        ui.label(RichText::new(q.t).size(14.2).color(if xong { C_DIM } else { C_INK })); if xong { ui.label(RichText::new("Đã xong").size(12.0).color(C_GREEN)); } else { let ww = ui.available_width(); da::thanh(ui, ww, 13.0, (v / n) as f32, rgb(0xd9a441), &format!("{}/{}", fmt_num(v.floor()), fmt_num(n))); da::dong(ui, &[(xu_bt(gt), fmt_num(x)), ("ngoc", format!("{}", ng))], 12.0, C_GOLD); } });
                    let cat = ui.clip_rect(); da::hinh(cat, bt_viec(q.k.trim_start_matches('+')), l.anh.center().x, l.anh.center().y, 42.0, if xong { 0.55 } else { 1.0 }, 0.0); if xong { da::de(cat, "u_ok", l.anh.max.x - 5.0, l.anh.max.y - 5.0, 20.0); } if l.nut.is_some() { toi = Some(q.k); } }
                if let Some(k) = toi { self.nv_toi(k); return; }
            }
            // hoạt động của chương: bí cảnh
            if b != Buoc::Mo && self.st.khoa("Bí cảnh").is_none() { h2(ui, "Hoạt động của chương"); let s = self.st.dv_sao(i); let di = self.st.bi.is_some(); let con = self.st.bi_con(); let l = da::the_hinh(ui, 58.0, 58.0, if s == 0 { da::VANG } else { da::THE }, Some((rgb(0x24386a), rgb(0x121a34))), &[(if di { "Đi tiếp" } else if con > 0 { "Vào" } else { "Xem" }, true, K::Vang)], false, |ui| { ui.label(RichText::new(format!("Bí cảnh {}", m.n)).size(14.8).color(C_GOLD)); note(ui, &if s == 0 { "Tìm di vật của vùng. Qua được thì boss của chương bớt 8% máu.".to_string() } else if s < 3 { format!("Đã có {}. Qua độ khó cao hơn để thêm sao.", crate::bicanh::DV[i].t) } else { format!("{} đã đủ ba sao.", crate::bicanh::DV[i].t) }); });
                let o = l.anh; let bong = if s > 0 { 0.0 } else { 0.9 }; self.ov.push((ui.clip_rect(), Box::new(move |g: &Gfx, t: f32| { g.fx_vortex(o.center().x, o.center().y, 28.0, 0.96, Color::new(0.22, 0.40, 1.0, 0.9), Color::new(0.75, 1.0, 1.0, 1.0), 0.8); g.quai_o(&format!("dv{}", i), o.min.x + 6.0, o.min.y + 6.0, o.width() - 12.0, o.height() - 12.0, t, bong, WHITE); if bong > 0.0 { g.chu_noi("?", o.center().x, o.center().y + 8.0, 23.0, Color::new(0.88, 0.95, 1.0, 0.95)); } })));
                if l.nut.is_some() { if !di { self.bdu.i = Some(i); self.bdu.d = None; } self.go(if di { Panel::Bd } else { Panel::Bc }); return; } }
            // boss
            h2(ui, if la_tg(i) { "Boss thế giới chặn cổng" } else { "Boss khu vực" }); let san = b == Buoc::Trum; let v = if b == Buoc::Vay { 1.0 } else { { let th = self.st.trum_thuong(i); let (h, a) = self.trum_he(i); let q = self.st.quan(); self.du_doan(&format!("ch{}-{}-{}", i, (th * 100.0) as u32, self.st.co_n()), |d| { let mut b = tran_trum(i, d, th); suc::nhan(&mut b, h, a); b.quan = q; b }) } }; let (dc, dm) = App::doan_chu(v); let co = san && v >= 0.0; let cb = { let he = self.trum_he(i); sosuc::can_boss(i, he, self.st.trum_thuong(i), self.st.cp_doi()) }; let ta = self.st.cp_doi();
            let lab = if b == Buoc::Vay { "Nhận vảy" } else if san && v < 0.0 { "Chọn đội" } else if san { "Khiêu chiến" } else { "Chưa đủ" }; let l = da::the_hinh(ui, 92.0, 84.0, if san { da::VANG } else { da::THE }, Some((rgb(0x4a2626), rgb(0x221214))), &[(lab, san || b == Buoc::Vay, K::Vang)], false, |ui| { ui.label(RichText::new(m.boss).size(15.5).color(C_GOLD)); da::dong(ui, &[(&format!("le_{}", c.le), vs(&t("LE")[c.le][0]).to_string())], 12.5, C_INK); if !san && b != Buoc::Vay { note(ui, "Xong bốn nhiệm vụ thì gặp được"); } else if san && self.trk.1.0 * self.trk.1.1 > 2.0 { note(ui, "Đội bạn quá mạnh, nó sẽ dốc toàn lực"); } else if san && self.st.cht > 0 { note(ui, &format!("Đang bị thương, bớt {:.0}% máu", self.st.trum_thuong(i) * 100.0)); } else if san && self.st.dv_sao(i) > 0 { note(ui, "Bí cảnh đã lộ chỗ yếu, bớt 8% máu"); } });
            let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, rgb(0xcf5a4c), rgb(0xcf5a4c)); self.boss_tai(cat, l.anh.shrink(4.0), c.sp, if san || b == Buoc::Vay { 0.0 } else { 0.72 }); if l.nut.is_some() { if b == Buoc::Vay { self.ke_truyen(i, 2, false); } else if !co { self.go(Panel::Pass); } else { self.ke_truyen(i, 1, false); } return; }
            sosuc::the_so(ui, m.boss, cb, ta, if b == Buoc::Vay { None } else { Some((dc, dm)) }, &format!("Nên có cá từ cấp {}", lv_top(i)));
            if san && v <= 0.6 { let mut lam = None; h2(ui, "Muốn thắng, làm trước"); for (bi, a, d, nut, k) in self.st.meo_manh(i) { let l = da::the_hinh(ui, 38.0, 38.0, da::THE, None, &[(nut, true, if matches!(k, Kh::An | Kh::Doi | Kh::Deo) { K::Vang } else { K::Xanh })], false, |ui| { ui.label(RichText::new(a).size(14.0)); note(ui, &d); }); da::hinh(ui.clip_rect(), &bi, l.anh.center().x, l.anh.center().y, 40.0, 1.0, 0.0); if l.nut.is_some() { lam = Some(k); } } if let Some(k) = lam { self.lam_kh(k); return; } h2(ui, "Biết trước về nó"); }
            if b != Buoc::Mo { self.e_luat(ui, c.l); }
            let tt = m_t(i); let tg = la_tg(i); da::dong(ui, &[("", "Hạ xong được:".into()), ("lan", "vảy rồng, +2% sức cả đàn".into()), ("ngoc", if tg { "80".into() } else { "20".into() }), ("nbh", if tg { "3".into() } else { "1".into() }), ("ti", format!("{}", skin::ti_chuong(i))), ("eq03", rk_name((tt + if tg { 2 } else { 1 }).min(6)).into())], 12.5, C_GOLD);
            h2(ui, &format!("Long Lân Đồ ({}/25)", self.st.vay())); self.leg(ui, LegK::Lan, w * 0.60); note(ui, &format!("Mỗi vảy rồng thêm 2% sức mạnh và máu cho cả đàn. Đang có +{}%.", 2 * self.st.vay()));
        }
        // các chương
        let co = self.st.ch as usize; let mut chon = None;
        for (k, (ten, a, z)) in QUYEN.iter().enumerate() {
            h2(ui, &format!("Quyển {}: {}", k + 1, ten)); if co < *a { note(ui, &format!("Mở sau khi hạ {}.", MP[*a - 1].boss)); continue; } let ds: Vec<usize> = (*a..=*z).collect();
            da::luoi(ui, 5, ds.len(), 92.0, |ui, j, r| { let n = ds[j]; let xong = n < co; let nay = n == co && !het; let q = ui.interact(r, ui.id().with(("ch", n)), eg::Sense::click()); reg(&q, CH[n].t, true); if q.clicked() { sfx("tap"); chon = Some(n); } let cat = ui.clip_rect(); let duoc = self.ht_j == Some(n);
                let (c1, c2) = if xong { (rgb(0x2b5e66), rgb(0x173a40)) } else if nay { (rgb(0x5a4720), rgb(0x2a2110)) } else { (rgb(0x182427), rgb(0x121c1f)) }; da::khoi(cat, r, if duoc || nay { da::VANG } else { da::THE }, c1, c2); let o = eg::Rect::from_min_size(r.min + eg::vec2(6.0, 6.0), eg::vec2(r.width() - 12.0, 50.0)); if cat.intersects(o) { let sp = CH[n].sp; let bo = if xong { 0.0 } else if nay { 0.55 } else { 0.94 }; self.ov.push((cat, Box::new(move |g: &Gfx, _| g.quai_o(sp, o.min.x, o.min.y, o.width(), o.height(), 0.0, bo, WHITE)))); }
                if xong { da::de(cat, "lan", r.max.x - 9.0, r.min.y + 10.0, 21.0); } else if !nay { da::de(cat, "u_khoa", r.center().x, o.center().y, 20.0); } chu2(ui, r.center().x, r.min.y + 59.0, &if xong || nay { format!("{}. {}", n + 1, CH[n].t) } else { format!("Chương {}", n + 1) }, 10.5, if xong || nay { C_INK } else { C_DIM }, r.width() - 6.0); });
            if let Some(n) = self.ht_j.filter(|n| ds.contains(n)) { let xong = n < co; let l = da::the_hinh(ui, 0.0, 34.0, da::VANG, None, if xong { &[("Nghe lại", true, K::Xanh), ("Tới vùng", true, K::Vang)] } else { &[] }, false, |ui| { if xong { ui.label(RichText::new(format!("{}, {}", MP[n].n, MP[n].boss)).size(14.0).color(C_GOLD)); note(ui, CH[n].dan); } else if n == co { ui.label(RichText::new("Chương đang đi").size(14.0).color(C_GOLD)); note(ui, CH[n].dan); } else { ui.label(RichText::new("Chưa tới").size(14.0).color(C_DIM)); note(ui, &format!("Vùng này dành cho cá cấp {}.", lv_r(n))); } }); match l.nut { Some(0) => { self.ke_truyen(n, 0, true); return; } Some(1) => { self.go(Panel::HMap(n)); return; } _ => {} } }
        }
        if let Some(n) = chon { self.ht_j = if self.ht_j == Some(n) { None } else { Some(n) }; }
    }
    /// cảnh đầu trang: vùng của chương, boss đứng bên phải
    pub fn chuong_ve(&self, i: usize, x: f32, y: f32, w: f32, h: f32) {
        let g = &self.g; let t = self.t; let c = &CH[i]; let day = y + h - 14.0; self.nen_chuong(i, x, y, w, h); self.canh_chuong(i, x, y, w, h, day - 2.0, 0.62); let b = self.st.buoc_ke(); let mo = matches!(b, Buoc::Trum | Buoc::Vay) || self.st.ch as usize > i; let (bw, bh, _, _) = quai::co(c.sp); let k = ((w * 0.52) / bw.max(1.0)).min((h - 26.0) / bh.max(1.0)); g.fx_quang(x + w * 0.70, day - bh * k * 0.5, 120.0, Color::new(1.0, 0.35, 0.25, if mo { 0.45 } else { 0.25 })); g.quai(c.sp, x + w * 0.70, day, k, 1.0, t, 0.0, 0.0, if mo { 0.0 } else { 0.80 }, WHITE);
        if let Some(f) = self.ca_chinh() { let ng = !f.hh.is_empty() && f.ng == 0; let (px, py) = (x + w * 0.20, day - if ng { 50.0 } else { 44.0 } + (t * 1.4).sin() * 4.0); g.fx_quang(px, py, 60.0, alpha(rk_color(f.rk()), 0.35)); g.nguoi_hoac_ca(f, px, py, if ng { 41.0 } else { 27.0 }, 1.0, t); } g.nen_truoc(x, y, w, h, t, c.nen.0, c.nen.1, c.nen.2);
        let s = format!("Chương {} · {}", i + 1, c.t); let mut z = 23.0; while g.ttw_zoom(&s, z) > w - 34.0 && z > 13.0 { z -= 0.5; } let tw = g.ttw_zoom(&s, z); g.chu_noi(&s, x + 14.0 + tw / 2.0, y + 32.0, z, rgb(0xfbe3a6)); let r = MP[i].n; let rw = g.ttw_zoom(r, 14.0); g.chu_noi(r, x + 14.0 + rw / 2.0, y + 52.0, 14.0, rgb(0xe8f0ea));
    }
    /// Long Lân Đồ: rồng vàng uốn trong nước, 25 vảy nằm dọc sống lưng, vảy nào có rồi thì sáng, khúc thân dưới vảy đó cũng sáng theo
    pub fn lan_ve(&self, x: f32, y: f32, w: f32, h: f32) {
        let g = &self.g; let t = self.t; let co = self.st.vay() as usize; let du = co >= SO; g.nen(x, y, w, h, t, "dem", if du { 0.35 } else { 0.9 }, if du { 0.4 } else { 0.0 }); for j in 0..16 { let z = j as f32; g.fx_star(x + w * (z * 0.618).fract(), y + h * (z * 0.37).fract(), 7.0, Color::new(1.0, 0.95, 0.8, 0.4 + 0.35 * (t * 1.3 + z).sin())); }
        let p = |s: f32| { let u = s * 8.2 + 0.7 + t * 0.35; vec2(x + w * (0.800 - 0.440 * s + 0.018 * (u * 2.0).sin()), y + h * (0.60 + 0.200 * u.sin() * (1.0 - 0.45 * s))) }; let huong = |s: f32| (p((s + 0.01).min(1.0)) - p((s - 0.01).max(0.0))).normalize_or_zero(); if du { let c = p(0.5); g.fx_quang(c.x, c.y, w * 0.46, Color::new(1.0, 0.78, 0.35, 0.30)); }
        let toi_ca = 1.0 - co as f32 / SO as f32; let sang = |s: f32| if s * (SO as f32) < co as f32 { 0.0 } else { 0.66 };
        // đuôi nằm dưới thân
        let q0 = p(0.0); g.quai("duoirong", q0.x + 1.0, q0.y + 5.0, 0.60, 1.0, t * 0.8, 0.0, 0.0, if co > 0 { 0.0 } else { 0.66 }, WHITE);
        if let Some(q) = quai::o("thanrong").filter(|_| g.fx.is_some()) { // thân: một khúc tranh lặp lại, khúc sau soi gương khúc trước nên nối liền
            let (n, lan) = (72usize, 4.0f32); let s_ = g.s; let mut v = Vec::with_capacity((n + 1) * 2); for j in 0..=n { let s = j as f32 / n as f32; let c = p(s); let d = huong(s); let len = vec2(-d.y, d.x); let r = (8.5 + 9.5 * (s * 3.1416).sin().max(0.0).powf(0.7) + 5.0 * s) * 1.30 * (1.0 - 0.42 * ((s - 0.90) / 0.10).clamp(0.0, 1.0).powi(2)); let z = (s * lan).rem_euclid(2.0); let u = 0.02 + 0.96 * if z < 1.0 { z } else { 2.0 - z }; let m = vec4(fx::QUAI, 0.0, 0.0, sang(s));
                for (b, o) in [(0.0f32, 1.18f32), (1.0, -0.90)] { v.push(fx::vx((c + len * r * o) * s_, (q[0] + u * q[2]) / boss_bang::RONG, (q[1] + b * q[3]) / boss_bang::CAO, WHITE, m)); } } fx::grid(v, 2);
        } else { let n = 60; for j in 0..n { let (a, b) = (p(j as f32 / n as f32), p((j + 1) as f32 / n as f32)); g.line(a.x, a.y, b.x, b.y, 22.0, mix(rgb(0x8a5a1a), rgb(0x1b1430), toi_ca)); } }
        for j in 0..SO { let s = (j as f32 + 0.6) / SO as f32; let q = p(s); let d = huong(s); let on = j < co; let nay = j == co; let k = 0.25 + 0.09 * (s * 3.1416).sin() + 0.03 * s; if on && (j + (t * 2.0) as usize) % 9 == 0 { g.fx_quang(q.x, q.y, 18.0, Color::new(1.0, 0.9, 0.6, 0.6)); } if nay { g.fx_quang(q.x, q.y, 24.0, Color::new(0.7, 0.45, 1.0, 0.45 + 0.30 * (t * 3.0).sin())); } g.lan(on, q.x, q.y, k, d.y.atan2(d.x) + std::f32::consts::FRAC_PI_2, if on { 0.0 } else { 0.30 }, if on || nay { 1.0 } else { 0.72 }); }
        let q1 = p(1.0); let k = 0.70; g.quai("daurong", q1.x - 24.0 * k, q1.y + 10.0 * k, k, 1.0, t, 0.0, 0.0, 0.88 * toi_ca, WHITE); if du { let v = vec2(q1.x - 24.0 * k - 62.0 * k, q1.y + 10.0 * k - 84.0 * k); g.fx_star(v.x, v.y, 26.0, Color::new(1.0, 0.86, 0.45, 0.45 + 0.3 * (t * 2.0).sin())); } g.nen_truoc(x, y, w, h, t, "dem", 0.6, 0.0);
    }
}
