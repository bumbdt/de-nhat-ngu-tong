// Màn trang bị trong hồ sơ cá: cá đứng giữa mặc đúng đồ đang có, hai bên là các ô, dưới chân là hai thẻ Đồ đeo và Skin (thiên y).
// Sân khấu, hai thẻ và thẻ skin đang xem được ghim, chỉ danh sách bên dưới cuộn: chạm món nào, bộ nào cũng thấy cá đổi ngay trước mắt.
use super::*;
use crate::da::{self, rgb, K};
use crate::skin::{self, BAC, GIA, SAO, SY};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::{Color32, RichText};

/// các ô: 0 tới 5 là pháp bảo theo thứ tự EQN, 6 công pháp, 7 trang phục
const TRAI: [usize; 4] = [0, 1, 2, 6];
const PHAI: [usize; 4] = [3, 4, 5, 7];
pub const TEN_O: [&str; 8] = ["Phi kiếm", "Giáp vảy", "Linh châu", "Vân bào", "Ngọc quan", "Ngọc bội", "Công pháp", "Trang phục"];
/// biểu tượng chỉ số mà loại pháp bảo k cộng vào
pub fn bt_cs(k: usize) -> String { format!("sn{}", EQS[k.min(5)]) }
pub fn ten_cs(k: usize) -> &'static str { SN[EQS[k.min(5)]] }
use crate::linhvan::{self, pt};
use crate::bo;
/// tên món, cấp cường hóa và phẩm trên một hàng
pub fn ten_mon(ui: &mut eg::Ui, e: &Equip) { da::hang(ui, 19.0, true, |ui| { ui.spacing_mut().item_spacing.x = 7.0; ui.label(RichText::new(format!("{}{}", e.ten(), if e.p > 0 { format!(" +{}", e.p) } else { String::new() })).size(15.0)); if e.d > 0 { da::vien(ui, "Độc bản", rgb(0xff9ad0)); } else { da::vien(ui, rk_name(e.r), rk_color(e.r)); } }); }
/// phần cộng khi ra trận ghi thành dòng có biểu tượng: công, máu, linh lực, tốc độ nào khác không thì ghi; món không cộng vào trận thì ghi việc nó làm được. Phần lẻ (dưới một phần năm chiến lực thêm được) thì bỏ cho đỡ rối
fn cong_ds(i: usize, d: &[f64; 4], cp: f64, dv: f64) -> Vec<(&'static str, String)> {
    let dau = |v: f64| format!("{}{}", if v > 0.0 { "+" } else { "" }, fmt_num(v.round())); let mut o = vec![]; for (k, bt, n) in [(1usize, "sn0", "Công"), (0, "sn1", "Máu"), (2, "sn3", "Linh lực"), (3, "sn2", "Tốc độ")] { let phan = d[k] * [0.25, 4.0, 3.0, 1.0][k]; if d[k].abs() >= 0.5 && phan.abs() >= cp.abs() * 0.2 { o.push((bt, format!("{} {}", n, dau(d[k])))); } }
    if i == 4 && dv != 0.0 { o.push(("sn5", format!("Tu luyện {}{}%", if dv > 0.0 { "+" } else { "" }, pt(dv / 3.0)))); } if i == 5 && dv != 0.0 { o.push(("sn4", format!("Dễ kết đạo lữ {}{}%", if dv > 0.0 { "+" } else { "" }, pt(dv * 0.12)))); }
    if cp.abs() >= 1.0 { o.push(("f_lichluyen", format!("Chiến lực {}", dau(cp)))); } o
}
fn mau_bac(b: usize) -> Color { Color::from_hex(BAC[b].2) }

impl Gfx {
    /// phần trang phục nằm sau lưng cá: quầng lửa, đôi cánh, đụn mây (x, y là tâm cá, s là cỡ cá)
    pub fn mac_sau(&self, o: &str, x: f32, y: f32, s: f32, face: f32, tilt: f32, t: f32, hat: f32) {
        match o { "lua" => self.fx_aura(x, y, s * 1.9, alpha(hex("#ff6a1e"), 0.75), hex("#ffe27a"), 3, hat), "canh" => self.bt_xoay("of_canh", x - face * s * 0.12, y - s * 0.78, s * 2.1, 0.95, tilt + (t * 3.0).sin() * 0.05, face), "may" => self.bt_xoay("of_may", x, y + s * 1.0 + (t * 1.6).sin() * 1.5, s * 2.0, 0.92, 0.0, 1.0), _ => {} }
    }
    /// phần nằm trước: mũ, nơ, kính, hoa, vương miện gắn đúng đầu từng loài; thanh kiếm bay quanh thì dáng người cũng có
    pub fn mac_truoc(&self, f: &Fish, lk: &fish::Look, x: f32, y: f32, s: f32, face: f32, ph: f32, tilt: f32, t: f32) {
        let o = f.o.as_str(); if o == "kiem" { let a = t * 1.6; self.bt_xoay("of_kiem", x + a.cos() * s * 1.45, y + a.sin() * s * 0.55, s * 0.95, 1.0, a.sin() * 0.5, 1.0); return; } if !f.hh.is_empty() && f.ng == 0 { return; }
        // cỡ so với cá, nhấc khỏi trán (phần của cỡ), xích về phía mũi
        let (z, nhac, xich) = match o { "no" => (0.95, 0.24, -0.10), "non" => (1.35, 0.17, 0.02), "kinh" => (0.85, 0.0, 0.20), "hoa" => (1.05, 0.24, -0.04), "mien" => (1.0, 0.27, 0.0), _ => return };
        let Some(d) = crate::ca::dau(&f.k, lk, x, y, s, face, ph, tilt) else { return }; let z = z * s * (d.day / (s * 0.8)).clamp(0.70, 1.15); let m = d.mui; let len = if face < 0.0 { vec2(-m.y, m.x) } else { vec2(m.y, -m.x) }; let goc = if face < 0.0 { (-m.y).atan2(-m.x) } else { m.y.atan2(m.x) };
        let p = if o == "kinh" { d.mat } else { d.dinh } + len * nhac * z + m * xich * z; self.bt_xoay(&format!("of_{}", o), p.x, p.y, z, 1.0, if o == "kinh" { tilt } else { goc }, face);
    }
}

impl App {
    /// màn hình đủ cao để ghim cả thẻ skin; máy thấp thì thẻ này cuộn cùng danh sách và sân khấu nhỏ lại
    fn tb_cao(&self) -> bool { self.g.lh >= 800.0 }
    /// phần ghim đầu tab Trang bị: sân khấu, hai thẻ Đồ đeo và Skin, thẻ skin đang xem
    pub fn tb_ghim(&mut self, ui: &mut eg::Ui, i: usize) {
        self.tb_san(ui, i); let (w, vw) = (ui.available_width(), 82.0); let f = &self.st.fish[i];
        let bao = (0..EQN.len()).any(|k| self.st.bag.iter().any(|e| e.i == k && e.val() > f.eqv(k))) as u32 | (self.st.sy_bao(i) as u32) << 1; let ten = [("Đồ đeo".to_string(), Some("eq13".to_string())), (format!("Skin {}/{}", self.st.sy.len(), SY.len()), Some("ao".to_string()))];
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 7.0; if let Some(j) = ui.allocate_ui(eg::vec2(w - vw - 7.0, 34.0), |ui| da::the_dau(ui, &ten, self.tb_da as usize, &|_| true, bao)).inner { self.tb_da = j == 1; self.tb_xem = None; }
            let (v, _) = ui.allocate_exact_size(eg::vec2(vw, 34.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, v, da::RANH, rgb(0x0a1518), rgb(0x14262b)); da::hinh(cat, "ti", v.min.x + 19.0, v.center().y, 28.0, 1.0, 0.0); da::vua(ui, v.min.x + 35.0, v.center().y, &fmt_num(self.st.ti.floor()), 15.0, C_GOLD, vw - 42.0, 0.0);
        });
        if self.tb_da && self.tb_cao() { self.the_y(ui, i); }
    }
    /// sân khấu: cá đứng giữa, tám ô hai bên
    fn tb_san(&mut self, ui: &mut eg::Ui, i: usize) {
        let mut f = self.st.fish[i].clone(); let that = f.clone(); if let Some(j) = self.tb_xem.filter(|_| self.tb_da) { f.ao = SY[j].k.into(); f.aos = self.st.sy.get(SY[j].k).copied().unwrap_or(0); }
        if let Some(e) = self.tb_mon.filter(|_| !self.tb_da && self.tb_o < 6).and_then(|j| self.st.bag.get(j)).filter(|e| e.i == self.tb_o) { f.eq.insert(e.i.to_string(), e.clone()); } // đang xem một món trong túi thì mặc thử luôn
        let ng = !f.hh.is_empty() && f.ng == 0; let w = ui.available_width(); let (z, nhan) = if self.tb_cao() { (54.0, 17.0) } else { (45.0, 15.0) }; let co = (z + nhan) / 71.0; let h = 16.0 + 4.0 * (z + nhan); let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let cat = ui.clip_rect(); let c = rk_color(f.rk()); let sj = skin::tim(&f.ao); let nen = sj.map_or(c, |j| mau_bac(SY[j].b));
        da::khoi(cat, r, da::THE, mix(rgb(0x23505a), nen, 0.26), rgb(0x0c1a1f));
        // cá giữa vầng sáng
        let kep = cat.intersect(eg::Rect::from_min_max(eg::pos2(r.min.x + 12.0 + z, r.min.y + 2.0), eg::pos2(r.max.x - 12.0 - z, r.max.y - 2.0))); if kep.is_positive() {
            let f = f.clone(); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| {
                let (cx, cy) = (r.center().x, r.min.y + 14.0 + 2.0 * (z + nhan) + if ng { 14.0 } else { -4.0 } * co); let day = r.min.y + 256.0 * co; let lk = look(&f); let n = sj.map_or(f.rk(), |j| SY[j].b + 1);
                g.fx_circle(cx, day, 104.0 * co, 0.26, alpha(mix(nen, WHITE, 0.2), 0.7)); g.fx_aura(cx, cy, 118.0 * co, alpha(nen, if f.rk() >= 3 { 0.22 } else { 0.40 }), mix(nen, WHITE, 0.6), n.clamp(1, 6), 3.0); if n >= 4 { g.fx_pillar(cx, r.min.y - 10.0, day, 78.0 * co, alpha(nen, 0.16), WHITE); }
                for j in 0..(8 + n * 3) { let q0 = j as f32; let q = (t * 0.16 * (0.7 + (q0 * 0.37).fract()) + q0 * 0.618).fract(); g.fx_star(kep.min.x + kep.width() * (q0 * 0.379 + 0.05).fract(), r.max.y - q * 250.0 * co, 5.0 + 8.0 * (q0 * 0.43).fract(), alpha(mix(nen, WHITE, 0.35), (q * 3.14).sin() * 0.8)); }
                let sz = if ng { 86.0 } else { (vf(&sp(&f.k)["s"]) as f32 * 1.7).clamp(34.0, 50.0) * [0.82, 0.92, 1.0][f.stage()] } * co; let (x, y, ng_) = if ng { (cx, cy, 0.0) } else { (cx + sz * 0.40, cy + (t * 1.3).sin() * 4.0, (t * 0.7).sin() * 0.06) };
                g.mac_sau(&f.o, x, y, sz, 1.0, ng_, t, 3.0);
                if ng { g.nguoi(&f.k, &lk, &nguoi::dang(&f), x, y, 74.0 * co, 1.0, t, 0.0, 1.0, 0.0); } else { g.fish(&f.k, &lk, x, y, sz, 1.0, t * 0.9, ng_, 1.0); }
                g.mac_truoc(&f, &lk, x, y, sz, 1.0, t * 0.9, ng_, t); let c = fmt_num(f.cp()); let cw = g.ttw_zoom(&c, 18.0); g.hop(cx - cw / 2.0 - 27.0, r.min.y + 6.0, cw + 44.0, 24.0, da::RANH, alpha(rgb(0x080f12), 0.55), alpha(rgb(0x080f12), 0.55)); g.bt("sn0", cx - cw / 2.0 - 11.0, r.min.y + 18.0, 26.0, 1.0, 0.0); g.chu_noi(&c, cx + 5.0, r.min.y + 24.5, 18.0, hex("#ffd98a"));
            })));
        }
        // dưới chân cá: đang mặc thử thì ghi khỏe hơn hay yếu đi bao nhiêu, còn lại ghi tên skin (ở thẻ Skin thì thẻ bên dưới đã ghi rồi)
        let duoi = if f.ao != that.ao { let d = f.cp() / that.cp().max(1.0) - 1.0; Some((format!("Mặc thử {}{}% sức", if d >= 0.0 { "+" } else { "" }, pt(d * 100.0)), if d >= 0.0 { rgb(0x8fe0ac) } else { rgb(0xff8278) })) } else { sj.filter(|_| !self.tb_da).map(|j| (format!("{} +{}%", SY[j].n, pt(skin::cong(j, f.aos))), mix(nen, WHITE, 0.35))) };
        if let Some((t, c)) = duoi { da::de_chu(cat, &t, r.center().x, r.max.y - 14.0, 12.5, c, 0.5, Some(rgb(0x0c1b1f))); }
        // hai cột ô
        let mut cham = None;
        for (cot, l) in [TRAI, PHAI].iter().enumerate() { for (hg, &o) in l.iter().enumerate() {
            let q = eg::Rect::from_min_size(eg::pos2(if cot == 0 { r.min.x + 11.0 } else { r.max.x - 11.0 - z }, r.min.y + 12.0 + hg as f32 * (z + nhan)), eg::vec2(z, z)); let p = ui.interact(q.expand(3.0), ui.id().with(("tbo", o)), eg::Sense::click()); reg(&p, TEN_O[o], true); if p.clicked() { sfx("tap"); cham = Some(o); } let on = self.tb_o == o && !self.tb_da;
            if on { da::khoi(cat, q.expand(3.0), da::VANG, rgb(0x6d5524), rgb(0x3b2d14)); }
            match o {
                0..=5 => { match that.eq.get(&o.to_string()) { Some(e) => { da::o_song(cat, q, &e.hinh(), o, e.bac(), e.p, rk_color(e.r), &format!("+{}", e.val())); if e.p > 0 { da::de_chu(cat, &format!("+{}", e.p), q.min.x + 2.0, q.min.y + 6.0, 10.5, rgb(0xffe08a), 0.0, Some(rgb(0x4a3410))); } } None => da::o_tai(cat, q, &format!("eq{}0", o), rgb(0x46606a), "", false) }
                    if self.st.bag.iter().any(|e| e.i == o && e.val() > that.eqv(o)) { da::de(cat, "u_canh", q.max.x - 4.0, q.min.y + 4.0, 17.0); } }
                6 => if that.kf.is_empty() { da::o_tai(cat, q, "kf_ngu", rgb(0x46606a), "", false); if !self.st.kf.is_empty() { da::de(cat, "u_canh", q.max.x - 4.0, q.min.y + 4.0, 17.0); } } else { let b = crate::extras::kft(&that.kf); da::o_song(cat, q, &format!("kf_{}", that.kf), 6, b.min(6), 0, rk_color(b), ""); },
                _ => if that.o.is_empty() { da::o_tai(cat, q, "of_non", rgb(0x46606a), "", false); } else { let b = crate::extras::oft(&that.o); da::o_song(cat, q, &format!("of_{}", that.o), 7, b.min(6), 0, rk_color(b), ""); },
            }
            da::de_chu(cat, TEN_O[o], q.center().x, q.max.y + 9.0 * co, 11.0, if on { rgb(0xffd98a) } else { rgb(0xe8f2ee) }, 0.5, None);
        } }
        if let Some(o) = cham { self.tb_o = o; self.tb_da = false; self.tb_xem = None; self.tb_mon = None; }
    }
    /// năm ngôi sao thêu, canh phải tại x
    fn sao(&self, ui: &mut eg::Ui, x: f32, y: f32, n: u8) { let cat = ui.clip_rect(); for j in 0..SAO { let on = j < n; da::hinh(cat, "u_sao", x - 7.0 - (SAO - 1 - j) as f32 * 14.0, y, 15.0, if on { 1.0 } else { 0.35 }, if on { 0.0 } else { 1.0 }); } }

    /// phần cuộn dưới sân khấu
    pub fn hs_do(&mut self, ui: &mut eg::Ui, i: usize) {
        if self.tb_da { return self.tb_y(ui, i); }
        let f = self.st.fish[i].clone(); let bw = (ui.available_width() - 7.0) / 2.0; let (mut a, mut b) = (false, false); let hon = (0..EQN.len()).any(|k| self.st.bag.iter().any(|e| e.i == k && e.val() > f.eqv(k))) || f.ao.is_empty() && self.st.sy_nhat(i).is_some();
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; a = da::nut(ui, "Đeo đồ tốt nhất", K::Vang, eg::vec2(bw, 40.0), hon, None); b = da::nut(ui, "Tháo hết", K::Xanh, eg::vec2(bw, 40.0), !f.eq.is_empty(), None); });
        if a { self.st.equip_best(i); if f.ao.is_empty() { if let Some(j) = self.st.sy_nhat(i) { self.st.sy_mac(i, j); } } sfx("deo"); self.say(format!("{} đã đeo đồ tốt nhất đang có.", f.n)); self.st.save(); }
        if b { self.st.unequip(i); self.say(format!("Đã tháo hết pháp bảo của {}, cất vào túi.", f.n)); self.st.save(); }
        let (pc, n, rr) = skin::du_bo(&f); let k6 = f.eq.len(); the_nho(ui, "f_kho", if pc > 0.0 { C_GOLD } else { C_DIM }, &if n >= 6 { format!("Đồng phẩm: sáu món đều từ {} trở lên, mọi chỉ số +{}%", rk_name(rr), pt(pc)) } else if n >= 3 && pc > 0.0 { format!("Đồng phẩm: ba món từ {} trở lên, mọi chỉ số +{}%. Đeo đủ sáu món thì cộng nhiều hơn ({}/6)", rk_name(rr), pt(pc), k6) } else { format!("Đồng phẩm: đeo từ ba món trở lên thì mọi chỉ số được cộng thêm ({}/3)", k6) });
        match self.tb_o { 6 => self.tb_kf(ui, i), 7 => self.tb_of(ui, i), o => self.tb_eq(ui, i, o.min(5)) }
    }
    /// một ô pháp bảo: món đang đeo cộng được gì khi ra trận, linh văn của nó, rồi mọi món trong túi hợp ô này. Chạm một món để so trước khi đeo
    fn tb_eq(&mut self, ui: &mut eg::Ui, i: usize, k: usize) {
        let f = self.st.fish[i].clone(); let ok = k.to_string(); h2(ui, EQN[k]);
        match f.eq.get(&ok).cloned() {
            Some(e) => {
                let (c, p) = (en_x(&e), en_p(&e)); let lab = if e.p < 15 { format!("Cường hóa\n{}", fmt_num(c)) } else { "Tối đa".into() }; let (d, cp) = linhvan::eq_cong(&f, k);
                let l = da::the_hinh(ui, 66.0, 74.0, da::VANG, None, &[(&lab, e.p < 15 && self.st.xu >= c, K::Vang), ("Tháo", true, K::Xanh)], false, |ui| {
                    ten_mon(ui, &e); da::dong(ui, &[(&bt_cs(k), format!("{} +{}", ten_cs(k), fmt_num(e.val()))), ("u_len", format!("Cấp {}/{}", e.cv(), e.cap()))], 12.8, C_INK); da::dong(ui, &cong_ds(k, &d, cp, e.val()), 12.8, C_GREEN); if e.p < 15 { note(ui, &format!("Cường hóa thành công {}%", p)); }
                });
                da::o_song(ui.clip_rect(), l.anh, &e.hinh(), k, e.bac(), e.p, rk_color(e.r), ""); if e.d > 0 { the_nho(ui, "u_sao", C_GOLD, &format!("{}. Chỉ có một trong cả tông môn.\n{}", bo::DQ[k].m, bo::DQ[k].y)); }
                // cấp của món
                let (bw, max) = ((ui.available_width() - 7.0) / 2.0, e.cv() >= e.cap()); let can = e.len(); let du = self.st.tinh >= can; let mut n = 0;
                if max { note(ui, &format!("Đã đạt cấp cao nhất của {}.", rk_name(e.r).to_lowercase())); } else { da::dong(ui, &[("u_len", format!("Lên cấp {}: {} tinh hoa", e.cv() + 1, fmt_num(can))), ("khoang4", format!("đang có {}", fmt_num(self.st.tinh.floor())))], 12.8, if du { C_INK } else { C_RED }); ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; if da::nut(ui, "Lên 1 cấp", K::Xanh, eg::vec2(bw, 38.0), du, None) { n = 1; } if da::nut(ui, "Lên hết mức", K::Vang, eg::vec2(bw, 38.0), du, None) { n = 99; } }); if !du { note(ui, "Tinh hoa có khi phân giải trang bị thừa ở Cửa hàng, mục Rương, nhiều nhất là ở cửa Tinh Mạch trong Bí cảnh."); } }
                if n > 0 { let m = self.st.eq_len(i, k, n); if m > 0 { sfx("ren"); self.say(format!("{} lên {} cấp.", e.ten(), m)); self.st.save(); } }
                self.the_an(ui, &e); self.the_lv(ui, k, e.r, e.p);
                match l.nut {
                    Some(0) => { self.st.xu -= c; let ok = r() * 100.0 < p; let q = self.st.fish[i].eq.get_mut(&k.to_string()).unwrap(); if ok { q.p += 1; let p2 = q.p; sfx("ren"); sfx("magic"); let an = bo::MO.iter().position(|m| *m == p2).filter(|n| *n < bo::DONG[e.r.min(6)]).and_then(|n| e.dong().get(n).map(|d| format!(" Ẩn văn hiện ra: {} {}%.", bo::AV[d.0].0, pt(d.1)))); if an.is_some() { sfx("rare"); } self.say(format!("{} cường hóa thành công, lên +{}!{}", e.ten(), p2, an.unwrap_or_default())); } else { sfx("bad"); self.say(format!("Cường hóa thất bại, {} vẫn giữ nguyên.", EQN[k].to_lowercase())); } self.st.save(); }
                    Some(_) => { if let Some(e) = self.st.fish[i].eq.remove(&ok) { self.st.bag.push(e); } self.st.save(); return; }
                    None => {}
                }
            }
            None => { let l = da::the_hinh(ui, 62.0, 62.0, da::THE, Some((rgb(0x182427), rgb(0x121c1f))), &[], false, |ui| { ui.label(RichText::new(format!("Chưa đeo {}", EQN[k].to_lowercase())).size(15.0).color(C_DIM)); da::dong(ui, &[(&bt_cs(k), format!("Tăng {}", ten_cs(k).to_lowercase()))], 12.8, C_DIM); note(ui, &format!("Linh văn {}: {}", linhvan::LV[k].0, linhvan::lv_ta(k, 1, 0))); }); da::o_tai(ui.clip_rect(), l.anh, &format!("eq{}0", k), rgb(0x46606a), "", false); }
        }
        self.the_bo(ui, &f); if !self.st.dq_co(k) { let (q, co) = (&bo::DQ[k], self.st.dq_manh(k)); let l = da::the_hinh(ui, 58.0, 58.0, da::VANG, Some((rgb(0x3a2440), rgb(0x1a1226))), &[("Ghép", co >= bo::MANH, K::Vang)], false, |ui| { ui.label(RichText::new(format!("Chí bảo: {}", q.t)).size(15.0).color(C_GOLD)); note(ui, &format!("{}.", q.m)); da::dong(ui, &[("u_sao", format!("{}/{} mảnh", co, bo::MANH))], 12.8, if co >= bo::MANH { C_GREEN } else { C_INK }); note(ui, "Mảnh rơi ở Chí Bảo Điện trong Bí cảnh và ở boss thế giới."); }); let g = if co > 0 { 1.0 } else { 0.35 }; da::hinh_ch(ui.clip_rect(), &format!("dq{k}"), l.anh.center().x, l.anh.center().y, 58.0, Color::new(g, g, g, 1.0), false); if l.nut.is_some() && self.st.dq_ghep(k) { sfx("boom"); sfx("bloom"); self.say(format!("Chí bảo xuất thế: {}!", q.t)); self.st.save(); } }
        let mut l: Vec<usize> = (0..self.st.bag.len()).filter(|&j| self.st.bag[j].i == k).collect(); l.sort_by(|a, b| self.st.bag[*b].val().partial_cmp(&self.st.bag[*a].val()).unwrap()); let cu = f.eqv(k);
        if l.is_empty() { note(ui, &format!("Trong túi chưa có {} nào. Rèn ở Cửa hàng, mục Rương, hoặc nhặt ở Thí Luyện Tháp, lịch luyện và bí cảnh.", EQN[k].to_lowercase())); if wide_i(ui, "f_kho", "Tới lò rèn", true, false) { self.go(Panel::Shop(3)); } return; }
        h2(ui, &format!("Trong túi ({})", l.len())); let mut deo = None;
        // món đang xem: đeo vào thì hơn kém bao nhiêu
        match self.tb_mon.filter(|j| l.contains(j)) {
            Some(j) => { let e = self.st.bag[j].clone(); let mut g = f.clone(); g.eq.insert(ok.clone(), e.clone()); let (d, cp) = linhvan::eq_hon(&f, &g); let dv = e.val() - cu;
                let l = da::the_hinh(ui, 62.0, 62.0, da::VANG, Some((rgb(0x2a3324), rgb(0x161d16))), &[("Đeo", true, K::Vang)], false, |ui| { ten_mon(ui, &e); let mut v = vec![]; let bt = bt_cs(k); v.push((bt.as_str(), format!("{} +{}", ten_cs(k), fmt_num(e.val())))); v.push(("u_len", format!("Cấp {}/{}", e.cv(), e.cap()))); da::dong(ui, &v, 12.8, C_INK); note(ui, if cu > 0.0 { "So với món đang đeo:" } else { "Đeo vào thì được:" }); let c = cong_ds(k, &d, cp, dv); if c.is_empty() { note(ui, "ngang nhau"); } else { da::dong(ui, &c, 12.8, if cp > 0.0 || cp == 0.0 && dv >= 0.0 { C_GREEN } else { C_RED }); } note(ui, &format!("{}: {}", linhvan::LV[k].0, linhvan::lv_ta(k, e.r, e.p))); for (a, v, mo) in e.dong() { if e.p >= mo { note(ui, &format!("Ẩn văn: {} {}%", bo::AV[a].0, pt(v))); } } if e.b > 0 { note(ui, &format!("Thuộc bộ {}, mặc 2, 4, 6 món cùng bộ được thưởng thêm.", bo::BO[(e.b as usize).min(bo::DE)].t)); } });
                da::o_song(ui.clip_rect(), l.anh, &e.hinh(), k, e.bac(), e.p, rk_color(e.r), ""); if l.nut.is_some() { deo = Some(j); } }
            None => note(ui, "Chạm một món để xem nó cộng được gì, rồi bấm Đeo."),
        }
        let bag = &self.st.bag; let dang = self.tb_mon; let mut xem = None;
        da::luoi(ui, 5, l.len(), 82.0, |ui, n, r| { let j = l[n]; let e = &bag[j]; let q = ui.interact(r, ui.id().with(("tbk", n)), eg::Sense::click()); reg(&q, EQN[k], true); if q.clicked() { sfx("tap"); xem = Some(j); } let cat = ui.clip_rect(); if !cat.intersects(r) { return; } let z = (r.width() - 2.0).min(60.0); let o = eg::Rect::from_center_size(eg::pos2(r.center().x, r.min.y + z / 2.0 + 2.0), eg::vec2(z, z)); if dang == Some(j) { da::khoi(cat, o.expand(3.0), da::VANG, rgb(0x6d5524), rgb(0x3b2d14)); } da::o_song(cat, o, &e.hinh(), k, e.bac(), e.p, rk_color(e.r), ""); if e.p > 0 { da::de_chu(cat, &format!("+{}", e.p), o.min.x + 2.0, o.min.y + 6.0, 10.5, rgb(0xffe08a), 0.0, Some(rgb(0x4a3410))); } dau_bo(cat, o, e); let d = e.val() - cu; da::vua(ui, r.center().x, o.max.y + 11.0, &if cu <= 0.0 { format!("+{}", e.val()) } else if d == 0.0 { "bằng".into() } else { format!("{}{}", if d > 0.0 { "+" } else { "" }, d) }, 13.0, if d > 0.0 { C_GREEN } else if d < 0.0 { C_RED } else { C_DIM }, r.width(), 0.5); });
        if let Some(j) = xem { self.tb_mon = Some(j); }
        if let Some(j) = deo { sfx("deo"); let e = self.st.bag.remove(j); let s = format!("{} đeo {} {} +{}.", f.n, EQN[k].to_lowercase(), rk_name(e.r), e.val()); if let Some(cu) = self.st.fish[i].eq.insert(ok, e) { self.st.bag.push(cu); } self.tb_mon = None; self.say(s); self.st.save(); }
    }
    /// thẻ linh văn: tên, tác dụng khi đánh, phẩm sau thì được bao nhiêu
    /// ẩn văn của món: dòng đã mở ghi trị số, dòng chưa mở chỉ ghi mốc cường hóa
    fn the_an(&mut self, ui: &mut eg::Ui, e: &Equip) {
        let l = e.dong(); if l.is_empty() { the_nho(ui, "u_khoa", C_DIM, "Phàm phẩm không có ẩn văn. Từ Linh phẩm trở lên, cường hóa cao thì chỉ số ẩn hiện ra."); return; }
        let o = da::the_hinh(ui, 34.0, 34.0, da::THE, Some((rgb(0x2c2440), rgb(0x161226))), &[], false, |ui| { ui.label(RichText::new("Ẩn văn").size(13.5).color(da::e32(rgb(0xd8b8ff)))); for (k, v, mo) in &l { if e.p >= *mo { ui.label(RichText::new(format!("{} {}%", bo::AV[*k].0, pt(*v))).size(12.8).color(C_GREEN)); } else { note(ui, &format!("??? Hiện ra khi cường hóa tới +{}", mo)); } } }); da::hinh(ui.clip_rect(), "u_sao", o.anh.center().x, o.anh.center().y, 30.0, 1.0, if l.iter().any(|x| e.p >= x.2) { 0.0 } else { 1.0 });
    }
    /// các bộ đang mặc dở: đã đủ mấy món, mức nào đã có
    fn the_bo(&mut self, ui: &mut eg::Ui, f: &Fish) {
        let d = bo::dem(f); if d.is_empty() { the_nho(ui, "f_kho", C_DIM, "Trang bị từ Thánh phẩm có thể thuộc một trong tám bộ linh thú. Mặc 2, 4, 6 món cùng bộ thì được thưởng thêm, đủ sáu món thì linh thú hiện hình sau lưng."); return; }
        for (k, n, r) in d.into_iter().take(3) { let b = &bo::BO[k]; let c = Color::from_hex(b.c); let l = da::the_hinh(ui, 52.0, 52.0, if n >= 6 { da::VANG } else { da::THE }, Some((mix(rgb(0x1a2c30), c, 0.22), mix(rgb(0x0e181c), c, 0.08))), &[], false, |ui| { ui.label(RichText::new(format!("Bộ {} ({}/6)", b.t, n)).size(14.5).color(da::e32(mix(c, WHITE, 0.45)))); for (j, can) in [2usize, 4, 6].into_iter().enumerate() { ui.label(RichText::new(format!("{} món: {}", can, bo::bo_ta(k, j, r))).size(12.5).color(if n >= can { C_GREEN } else { C_DIM })); } }); da::hinh_ch(ui.clip_rect(), b.sp, l.anh.center().x, l.anh.center().y, 54.0, mix(c, WHITE, 0.55), false); }
    }
    pub fn the_lv(&mut self, ui: &mut eg::Ui, k: usize, r: usize, p: u32) {
        let c = if r > 0 { rk_color(r) } else { rgb(0x46606a) }; let l = da::the_hinh(ui, 34.0, 34.0, da::THE, Some((mix(rgb(0x1c2c30), c, 0.14), rgb(0x121d21))), &[], false, |ui| { ui.label(RichText::new(format!("Linh văn {}", linhvan::LV[k].0)).size(13.5).color(if r > 0 { da::e32(mix(c, WHITE, 0.35)) } else { C_DIM })); note(ui, &format!("Khi đánh: {}.", linhvan::lv_ta(k, r, p))); if r > 0 && r < 6 { note(ui, &format!("{} thì {}%.", rk_name(r + 1), pt(linhvan::lv_so(k, r + 1, p)))); } });
        da::hinh_ch(ui.clip_rect(), ["kiem", "t_phan", "t_nhanh", "t_ne", "t_bat", "t_khieu"][k], l.anh.center().x, l.anh.center().y, 32.0, if r > 0 { WHITE } else { Color::new(0.5, 0.56, 0.6, 0.7) }, false);
    }
    fn tb_kf(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); h2(ui, "Công pháp"); let mut kf: Vec<String> = self.st.kf.keys().cloned().collect(); kf.sort_by_key(|k| crate::extras::kft(k)); if kf.is_empty() { if row_i(ui, "kf_ngu", "Chưa có công pháp", "Mua một lần, con nào cũng học được", "Khu chợ", true) { self.go(Panel::Market(2)); } return; }
        for k in kf { let on = f.kf == k; let q = &t("KF")[&k]; if row_c(ui, &format!("kf_{}", k), rk_color(crate::extras::kft(&k)), vs(&q[0]), vs(&q[1]), if on { "Đang học" } else { "Học" }, !on) { self.st.fish[i].kf = k.clone(); sfx("magic"); self.st.save(); } }
    }
    fn tb_of(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); h2(ui, "Trang phục"); note(ui, "Đồ đeo cho vui, không cộng chỉ số, mặc chung với skin được. Cá trong bể đội ngay."); let mut ofs: Vec<String> = self.st.of.keys().cloned().collect(); ofs.sort_by_key(|k| crate::extras::oft(k)); if ofs.is_empty() { if row_i(ui, "of_non", "Chưa có trang phục", "Mua một lần, con nào cũng mặc được", "Khu chợ", true) { self.go(Panel::Market(3)); } return; }
        for k in ofs { let on = f.o == k; if row_c(ui, &format!("of_{}", k), rk_color(crate::extras::oft(&k)), vs(&t("OF")[&k][0]), if on { "Đang mặc" } else { "" }, if on { "Cởi ra" } else { "Mặc" }, true) { self.st.fish[i].o = if on { String::new() } else { k.clone() }; self.st.save(); } }
    }
    /// tủ skin: mỗi bậc một hàng, chạm bộ nào thì con cá ở trên mặc thử bộ đó
    fn tb_y(&mut self, ui: &mut eg::Ui, i: usize) {
        if !self.tb_cao() { self.the_y(ui, i); }
        let f = self.st.fish[i].clone(); let xem = self.tb_xem.or(skin::tim(&f.ao)); let mut chon = None; let k = f.k.clone(); let w = ui.available_width();
        for b in 0..BAC.len() {
            let (r, _) = ui.allocate_exact_size(eg::vec2(w, 18.0), eg::Sense::hover()); let nw = da::vien_tai(ui, r.min.x + 1.0, r.center().y, BAC[b].0, mau_bac(b)); da::vua(ui, r.min.x + nw + 9.0, r.center().y, &format!("mọi chỉ số +{}%", pt(BAC[b].1)), 12.5, C_INK, 150.0, 0.0);
            let l: Vec<usize> = (0..SY.len()).filter(|&j| SY[j].b == b).collect(); da::luoi(ui, 4, l.len(), 104.0, |ui, n, r| {
                let j = l[n]; let s = &SY[j]; let co = self.st.sy.get(s.k).copied(); let q = ui.interact(r, ui.id().with(("ty", j)), eg::Sense::click()); reg(&q, s.n, true); if q.clicked() { sfx("tap"); chon = Some(j); } let cat = ui.clip_rect(); if !cat.intersects(r) { return; }
                let m = mau_bac(s.b); let dang = xem == Some(j); if dang { da::khoi(cat, r, da::VANG, mix(m, rgb(0x14282e), 0.55), mix(m, rgb(0x0c1a1f), 0.72)); } else { da::khoi(cat, r, da::O_DO, m, m); }
                let o = eg::Rect::from_min_size(r.min + eg::vec2(3.0, 3.0), eg::vec2(r.width() - 6.0, 64.0)); let kep = cat.intersect(o); if kep.is_positive() { let k = k.clone(); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| { let mut l = look(&Fish::new(&k)); skin::mac(&mut l, j); let c = o.center(); g.fish(&k, &l, c.x + 6.0, c.y, 19.0, 1.0, t * 0.8 + j as f32, 0.0, if co.is_some() { 1.0 } else { 0.62 }); }))); }
                da::vua(ui, r.center().x, r.max.y - 28.0, s.n, 11.0, if co.is_some() || dang { C_INK } else { C_DIM }, r.width() - 6.0, 0.5);
                // dòng cuối: ai đang mặc, đã có, hay giá may
                let (y, x) = (r.max.y - 12.0, r.center().x); match (co, self.st.sy_ai(s.k)) { (_, Some(a)) if a == i => { da::vua(ui, x, y, "Đang mặc", 11.0, C_GOLD, r.width() - 6.0, 0.5); } (_, Some(a)) => { da::vua(ui, x, y, &format!("{} đang mặc", self.st.fish[a].n), 11.0, C_DIM, r.width() - 6.0, 0.5); } (Some(_), None) => { da::vua(ui, x, y, "Đã có", 11.0, C_GREEN, r.width() - 6.0, 0.5); }
                    _ => { let gia = GIA[s.b]; let du = self.st.ti >= gia; let gw = da::vua(ui, x + 9.0, y, &fmt_num(gia), 12.0, if du { C_GOLD } else { C_DIM }, r.width() - 26.0, 0.5); da::hinh(cat, "ti", x + 9.0 - gw / 2.0 - 11.0, y, 18.0, if du { 1.0 } else { 0.7 }, 0.0); if !self.st.sy_dk(j).1 { da::de(cat, "u_khoa", r.max.x - 11.0, r.min.y + 11.0, 17.0); } } }
            });
        }
        if let Some(j) = chon { self.tb_xem = Some(j); }
        note(ui, "Mỗi bộ chỉ có một, con khác mặc thì con này cởi. Có Thiên Ti khi qua chương, hạ boss khu vực, boss thế giới, trùm lịch luyện, đi trọn bí cảnh, thắng tông môn khác, vượt kiếp hoàn mỹ.");
    }
    /// thẻ bộ đang xem: tên, bậc, phần cộng, điều kiện, may, mặc, thêu sao. Cao cố định để đổi bộ mà danh sách bên dưới không nhảy
    fn the_y(&mut self, ui: &mut eg::Ui, i: usize) {
        let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 88.0), eg::Sense::hover()); let cat = ui.clip_rect(); let x = r.min.x + 13.0;
        let Some(j) = self.tb_xem.or(skin::tim(&self.st.fish[i].ao)) else { da::khoi(cat, r, da::THE, rgb(0x1d3a42), rgb(0x101f24)); da::hinh(cat, "ao", r.min.x + 40.0, r.center().y, 58.0, 0.9, 0.0); da::vua(ui, r.min.x + 78.0, r.center().y - 11.0, &format!("{} chưa mặc skin nào", self.st.fish[i].n), 15.0, C_INK, w - 92.0, 0.0); da::vua(ui, r.min.x + 78.0, r.center().y + 11.0, "Chạm một bộ bên dưới để mặc thử", 12.5, C_DIM, w - 92.0, 0.0); return };
        let s = &SY[j]; let co = self.st.sy.get(s.k).copied(); let m = mau_bac(s.b); let dang = self.st.fish[i].ao == s.k; let (dk, dat) = self.st.sy_dk(j); let gia = GIA[s.b]; let gs = State::sy_gia_sao(j); let ti = self.st.ti; let sao = co.unwrap_or(0); let bw = 116.0; let tw = w - bw - 34.0;
        da::khoi(cat, r, da::VANG, mix(rgb(0x1d3a42), m, 0.30), mix(rgb(0x101f24), m, 0.10));
        let nw = da::vua(ui, x, r.min.y + 18.0, s.n, 16.5, da::e32(mix(m, WHITE, 0.35)), tw - 62.0, 0.0); da::vien_tai(ui, x + nw + 8.0, r.min.y + 18.0, BAC[s.b].0, m);
        da::vua(ui, x, r.min.y + 39.0, &format!("Mọi chỉ số +{}%", pt(skin::cong(j, sao))), 14.0, C_GREEN, tw - 74.0, 0.0); if co.is_some() { self.sao(ui, x + tw, r.min.y + 39.0, sao); }
        let (t, c) = if co.is_none() && !dk.is_empty() { (format!("Cần: {}", dk), if dat { C_GREEN } else { C_RED }) } else { (s.y.to_string(), C_DIM) }; let g = ui.painter().layout(t, eg::FontId::proportional(12.0), c, tw); ui.painter().galley(eg::pos2(x, r.min.y + 52.0), g, c);
        let o = |a: f32, b: f32| eg::Rect::from_min_max(eg::pos2(r.max.x - bw - 9.0, r.min.y + a), eg::pos2(r.max.x - 9.0, r.min.y + b)); let id = |k: u8| eg::Id::new(("the_y", k));
        if co.is_none() {
            if da::nut_tai(ui, id(0), o(20.0, 68.0), &format!("May áo\n{} Thiên Ti", gia), K::Vang, dat && ti >= gia, None) && self.st.sy_mua(j) { self.st.sy_mac(i, j); sfx("rare"); self.tb_xem = None; let n = self.st.fish[i].n.clone(); self.say(format!("May xong {}, {} mặc ngay.", s.n, n)); self.st.save(); }
        } else {
            if da::nut_tai(ui, id(1), o(8.0, 42.0), if dang { "Cởi ra" } else { "Mặc" }, if dang { K::Xanh } else { K::Vang }, true, None) { if dang { self.st.sy_coi(i); } else { let cu = self.st.sy_ai(s.k).map(|a| self.st.fish[a].n.clone()); self.st.sy_mac(i, j); sfx("magic"); if let Some(c) = cu { self.say(format!("{} cởi {} nhường cho {}.", c, s.n, self.st.fish[i].n)); } } self.tb_xem = None; self.st.save(); }
            if da::nut_tai(ui, id(2), o(46.0, 80.0), &if sao >= SAO { "Đủ năm sao".to_string() } else { format!("Thêu {} Thiên Ti", gs) }, K::Xanh, sao < SAO && ti >= gs, None) && self.st.sy_theu(j) { sfx("magic"); self.say(format!("Thêu thêm một sao lên {}, mỗi sao thêm 5% phần cộng.", s.n)); self.st.save(); }
        }
    }
}
/// thẻ mỏng một dòng chữ có biểu tượng
/// dấu linh thú ở góc ô cho biết món thuộc bộ nào
pub fn dau_bo(cat: eg::Rect, o: eg::Rect, e: &Equip) { if e.b > 0 && e.d == 0 { let b = &bo::BO[(e.b as usize).min(bo::DE)]; let c = eg::pos2(o.max.x - 7.0, o.min.y + 7.0); da::de_chu(cat, " ", c.x, c.y, 13.0, WHITE, 0.5, Some(mix(Color::from_hex(b.c), BLACK, 0.55))); da::hinh_ch(cat, b.sp, c.x, c.y, 17.0, mix(Color::from_hex(b.c), WHITE, 0.6), true); } }
fn the_nho(ui: &mut eg::Ui, bt: &str, c: Color32, s: &str) { let l = da::the_hinh(ui, 30.0, 26.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new(s).size(12.8).color(c)); }); da::hinh(ui.clip_rect(), bt, l.anh.center().x, l.anh.center().y, 27.0, 1.0, 0.0); }
