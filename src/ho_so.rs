// Hồ sơ một con cá: đầu trang là sân khấu có cá bơi, bên dưới chia sáu thẻ: chăm sóc, chỉ số, tu luyện, trang bị, huyết mạch, tuyệt kỹ.
use super::*;
use crate::da::{self, rgb, K};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::{Color32, RichText};
use serde_json::Value;

pub const THE_HS: [(&str, &str); 6] = [("Chăm sóc", "nd_than"), ("Chỉ số", "sn0"), ("Tu luyện", "sn3"), ("Trang bị", "eq13"), ("Huyết mạch", "rs_dt"), ("Tuyệt kỹ", "f_chop")];
fn hieu(o: &Value) -> String { eff_txt(&o.as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), vf(v))).collect::<Vec<_>>()).unwrap_or_default()) }
/// thẻ chữ thường: tiêu đề vàng, nội dung dưới
pub fn the_chu(ui: &mut eg::Ui, bieu: &str, tt: &str, c: Color32, nd: &str) { dong_the(ui, bieu, WHITE, "", false, |ui| { ui.label(RichText::new(tt).size(14.5).color(c)); if !nd.is_empty() { ui.label(RichText::new(nd).size(12.8)); } }); }
/// dòng có công tắc bật tắt ở bên phải; trả về true khi chạm
pub fn cong_tac(ui: &mut eg::Ui, bieu: &str, ten: &str, sub: &str, bat: bool) -> bool {
    let l = da::the_hinh(ui, 40.0, 40.0, da::THE, None, &[], true, |ui| { ui.set_max_width(ui.available_width() - 60.0); ui.label(RichText::new(ten).size(14.5)); if !sub.is_empty() { note(ui, sub); } });
    let cat = ui.clip_rect(); da::hinh(cat, bieu, l.anh.center().x, l.anh.center().y, 42.0, if bat { 1.0 } else { 0.7 }, if bat { 0.0 } else { 0.7 }); let r = l.cham.rect; let o = eg::Rect::from_center_size(eg::pos2(r.max.x - 37.0, r.center().y), eg::vec2(50.0, 26.0));
    da::khoi(cat, o, da::VIEN, if bat { rgb(0x4fae76) } else { rgb(0x2a383b) }, if bat { rgb(0x2a6e48) } else { rgb(0x1a2427) }); let k = eg::Rect::from_center_size(eg::pos2(if bat { o.max.x - 13.0 } else { o.min.x + 13.0 }, o.center().y), eg::vec2(21.0, 21.0)); da::khoi(cat, k, da::VIEN, rgb(0xf4f8f2), rgb(0xb8c8c4));
    reg(&l.cham, ten, true); let c = l.cham.clicked(); if c { sfx("tap"); } c
}

impl App {
    /// chấm đỏ trên các thẻ: Tu luyện khi độ kiếp được ngay; Trang bị khi con trong đội còn đồ tốt hơn trong túi hay có thiên y đáng mặc
    pub fn hs_bao(&self, id: &str) -> u32 {
        let Some(i) = self.st.find(id) else { return 0 }; let f = &self.st.fish[i]; let kiep = f.full9() && f.cg < CG_MAX && f.ill.is_empty() && self.st.vk_du(i);
        let do_ = self.st.team.iter().any(|t| t == id) && (self.st.sy_bao(i) || (0..EQN.len()).any(|k| self.st.bag.iter().any(|e| e.i == k && e.val() > f.eqv(k)))); (kiep as u32) << 2 | (do_ as u32) << 3
    }
    pub fn e_info(&mut self, ui: &mut eg::Ui, id: &str) {
        let Some(i) = self.st.find(id) else { self.panel = Panel::None; return };
        if self.itab != 3 { self.tb_xem = None; self.hs_dau(ui, i); } // thẻ Trang bị có phần đầu riêng, ghim ở ngoài vùng cuộn
        match self.itab { 1 => self.hs_chi_so(ui, i), 2 => self.hs_tu(ui, i), 3 => self.hs_do(ui, i), 4 => self.hs_mach(ui, i), 5 => self.hs_ky(ui, i), _ => self.hs_cham(ui, i) }
    }
    /// sân khấu: cá (hoặc nhân dạng) giữa vầng sáng màu phẩm, cảnh giới và kinh nghiệm
    pub fn hs_dau(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); let ng = !f.hh.is_empty() && f.ng == 0; let w = ui.available_width(); let h = if ng { 266.0 } else { 168.0 }; let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); let cat = ui.clip_rect(); let c = rk_color(f.rk());
        da::khoi(cat, r, da::THE, mix(rgb(0x23505a), c, 0.24), rgb(0x0c1a1f));
        let kep = cat.intersect(r.shrink(2.0)); if kep.is_positive() {
            let f = f.clone(); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| {
                let (cx, cy) = (r.center().x, r.center().y + if ng { 12.0 } else { -2.0 }); let lk = look(&f); let dim = if f.ill.is_empty() { 1.0 } else { 0.75 }; let n = f.rk(); let le = hex(vs(&t_("LE")[&f.le][1]));
                g.fx_circle(cx, r.max.y - 27.0, r.width() * 0.29, 0.24, alpha(mix(c, WHITE, 0.15), 0.55)); g.fx_aura(cx, cy, 104.0, alpha(mix(c, le, 0.35), 0.42), mix(c, WHITE, 0.6), n.clamp(1, 6), 3.0);
                for j in 0..(8 + n * 2) { let z = j as f32; let q = (t * 0.16 * (0.7 + (z * 0.37).fract()) + z * 0.618).fract(); g.fx_star(r.min.x + r.width() * (z * 0.379 + 0.05).fract(), r.max.y - q * r.height(), 5.0 + 8.0 * (z * 0.43).fract(), alpha(mix(c, WHITE, 0.3), (q * 3.14).sin() * 0.8)); }
                if ng { g.nguoi(&f.k, &lk, &nguoi::dang(&f), cx, cy, 77.0, 1.0, t, 0.0, dim, 0.0); } else { let sz = (vf(&sp(&f.k)["s"]) as f32 * 1.55).min(46.0) * [0.8, 0.9, 1.0][f.stage()]; let y = cy + (t * 1.3).sin() * 3.0; let ve = || g.fish(&f.k, &lk, cx + sz * 0.42, y, sz, 1.0, t * 0.9, (t * 0.7).sin() * 0.06, dim); if g.fx.is_some() { let mat = r.max.y - 34.0; anhsang::guong(mat * g.s, 0.55, t, 1.3 * g.s, || anhsang::mo(0.55, &ve)); g.bong_mem(cx, mat + 5.0, sz * 1.5, sz * 0.26, 0.42); } ve(); }
            })));
        }
        let (x, mut y) = (r.min.x + 9.0, r.min.y + 17.0); let _ = da::vien_tai(ui, x, y, rk_name(f.rk()), c); y += 22.0;
        if let Some(b) = f.bd_v() { da::vien_tai(ui, x, y, vs(&b["n"]), if f.bd_bad() { rgb(0xb04a40) } else { rgb(0x3f86b8) }); y += 22.0; } if let Some(m) = f.mu.as_ref().and_then(|u| mu_def(&u.k)) { da::vien_tai(ui, x, y, vs(&m[0]), hex(vs(&m[2]))); }
        for (j, l) in [&f.le, &f.le2].iter().enumerate() { if !l.is_empty() { da::hinh(cat, &format!("le_{}", l), r.max.x - 22.0 - j as f32 * 30.0, r.min.y + 21.0, 32.0, 1.0, 0.0); } }
        da::hinh(cat, "sn0", r.min.x + 20.0, r.max.y - 18.0, 28.0, 1.0, 0.0); da::vua(ui, r.min.x + 36.0, r.max.y - 18.0, &fmt_num(f.cp()), 18.0, C_GOLD, 120.0, 0.0); da::vua(ui, r.max.x - 11.0, r.max.y - 17.0, &format!("Cỡ {}%", (f.g.as_ref().map_or(1.0, |g| g.z) * 100.0).round()), 12.0, C_INK, 120.0, 1.0);
        let (r2, _) = ui.allocate_exact_size(eg::vec2(w, 20.0), eg::Sense::hover()); let rw = da::vua(ui, r2.max.x, r2.center().y, &format!("Cấp {} · {}", f.lv, STAGE[f.stage()]), 13.0, C_INK, 150.0, 1.0); da::vua(ui, r2.min.x + 2.0, r2.center().y, &format!("{}{}", match f.hl { 0 => "", 1 => "Giao Long, ", _ => "Chân Long, " }, f.realm()), 15.5, C_GOLD, w - rw - 12.0, 0.0);
        let day = f.full9(); let xn = if day { if f.cg >= CG_MAX { "Đã tới đỉnh cảnh giới".to_string() } else { format!("Đầy, chờ độ kiếp lên {}", cg_name(f.cg + 1)) } } else { format!("{}/{} · mỗi giây +{}", so_gon(f.xp.floor()), so_gon(f.need()), so_gon(self.st.exp_rate(i) / xp_cham(f.lv))) };
        da::thanh(ui, w, 17.0, (f.xp / f.need()) as f32, if day { rgb(0xf3b93b) } else { rgb(0x3fa7b8) }, &xn);
    }
    fn hs_cham(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); let (md, desc, bad) = f.mood(); let w = ui.available_width();
        dong_the(ui, if !f.ill.is_empty() { "nd_benh" } else if f.hg < 25.0 { "nd_no" } else { "nd_vui" }, WHITE, "", false, |ui| { ui.label(RichText::new(md).size(15.0).color(if bad { C_RED } else { C_GREEN })); note(ui, desc); });
        let b = f.bl(); let bl = [0.0f32, 30.0, 100.0, 250.0, 500.0]; let bn = t("BN"); let bv = if b > 3 { 1.0 } else { (f.tm - bl[b]) / (bl[b + 1] - bl[b]) };
        for (bt, q, c, s) in [("nd_no", f.hg / 100.0, if f.hg > 100.0 { rgb(0xe0562e) } else { rgb(0xe8a050) }, format!("Độ no {}%", f.hg.round())), ("nd_vui", f.joy / 100.0, rgb(0xd9727a), format!("Vui vẻ {}%", f.joy.round())), ("nd_than", bv, rgb(0xa596dc), if b < 4 { format!("{} · còn {} điểm tới {}", vs(&bn[b]), (bl[b + 1] - f.tm).ceil(), vs(&bn[b + 1])) } else { format!("{} · đã thân hết mức", vs(&bn[b])) })] {
            da::hang(ui, 26.0, false, |ui| { ui.spacing_mut().item_spacing.x = 7.0; da::bt(ui, bt, 26.0); let ww = ui.available_width(); da::thanh(ui, ww, 17.0, q, c, &s); });
        }
        if !away(&f) && f.ill != "bung" { let du = f.hg < 90.0; if wide_i(ui, "u_tha", if du { "Cho ăn no" } else { "Cá đang no" }, du, true) { sfx("drop"); let (_, n, thieu) = self.st.cho_an_ds(&[i], 95.0); self.say(if n == 0 { "Không đủ linh thạch mua mồi.".into() } else { format!("{} ăn {} viên mồi{}", f.n, n, if thieu { ", hết linh thạch." } else { ", no bụng rồi." }) }); self.st.save(); } }
        h2(ui, &format!("Chơi cùng {}", f.n)); let acts = [("pet", 30.0), ("talk", 45.0), ("hand", 60.0), ("show", 120.0), ("ball", 60.0), ("light", 60.0)]; let mut lam = None;
        da::luoi(ui, 3, 6, 88.0, |ui, j, r| {
            let (k, cd) = acts[j]; let q = &t("ACT")[k]; let left = (f.cdn.get(k).copied().unwrap_or(0.0) - now_ms()) / 1000.0; let ok = left <= 0.0; let resp = ui.interact(r, ui.id().with(("choi", k)), if ok { eg::Sense::click() } else { eg::Sense::hover() }); reg(&resp, vs(&q[0]), ok); if resp.clicked() { sfx("tap"); lam = Some((k, cd)); } let cat = ui.clip_rect(); if !cat.intersects(r) { return; }
            let an = ok && resp.is_pointer_button_down_on(); let (a, b) = if !ok { (rgb(0x182427), rgb(0x121c1f)) } else if an { (rgb(0x2f626a), rgb(0x1f454b)) } else { (rgb(0x244b53), rgb(0x16313a)) }; da::khoi(cat, r, da::THE, a, b); da::hinh(cat, &format!("ac_{}", k), r.center().x, r.min.y + 28.0, 42.0, if ok { 1.0 } else { 0.45 }, if ok { 0.0 } else { 1.0 });
            da::vua(ui, r.center().x, r.min.y + 58.0, vs(&q[0]), 13.0, if ok { C_INK } else { C_DIM }, r.width() - 6.0, 0.5); da::vua(ui, r.center().x, r.min.y + 74.0, &if ok { ["Thân +3", "Thân +2", "Thân +5, tốn 3", "Kinh nghiệm", "20 giây", "15 giây"][j].to_string() } else { format!("Chờ {} giây", left.ceil()) }, 11.0, if ok { C_GOLD } else { C_DIM }, r.width() - 6.0, 0.5);
        });
        if let Some((k, cd)) = lam { let m = self.act(i, k, cd); self.say(m); if self.panel == Panel::None { return; } }
        // thuốc
        let med = t("MED"); let ds: Vec<usize> = (0..7).filter(|&n| if n == 0 { f.lv < 10 && !f.ill.is_empty() } else { self.st.med[n] > 0 && f.tier() <= n }).collect(); if !ds.is_empty() { h2(ui, if f.ill.is_empty() { "Đan hồi phục" } else { "Thuốc chữa bệnh" }); }
        for n in ds { let have = self.st.med[n]; let c = vf(&med[n][1]); if row_c(ui, &format!("med{}", n), rk_color(n), &format!("{} (có {})", vs(&med[n][0]), have), vs(&med[n][2]), &if have > 0 { "Dùng".to_string() } else { fmt_num(c) }, have > 0 || self.st.xu >= c) { if have == 0 { self.st.xu -= c; self.st.med[n] += 1; } let m = self.st.use_med(i, n); self.say(m); self.st.save(); } }
        h2(ui, "Sắp xếp"); let bw = (w - 7.0) / 2.0; let (mut a, mut b2) = (false, false);
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; let k = eg::vec2(bw, 40.0); a = da::nut(ui, "Đổi tên", K::Xanh, k, true, None); b2 = da::nut(ui, if f.hh.is_empty() { "Hóa hình ở Tu luyện" } else if f.ng > 0 { "Hiện nhân dạng" } else { "Về nguyên hình cá" }, K::Xanh, k, true, None); });
        if a { self.ask_open(AskK::Fish(f.id.clone()), format!("Đặt tên mới cho {}", f.n), f.n.clone()); } if b2 { if f.hh.is_empty() { self.itab = 2; } else { let q = &mut self.st.fish[i]; q.ng = if q.ng > 0 { 0 } else { 1 }; self.st.save(); } }
        if !away(&f) { let here = State::home(&f).to_string(); for tk in ["chinh", "lon", "con"] { if tk == here || !self.st.own(tk) { continue; } let ok = self.st.cnt(tk) < self.st.cap_t(tk) && !(tk == "con" && f.stage() > 1); if wide(ui, &format!("Chuyển sang {} ({}/{})", tk_name(tk), self.st.cnt(tk), self.st.cap_t(tk)), ok, false) { self.st.fish[i].tk = tk.into(); self.say(format!("{} đã sang {}.", f.n, tk_name(tk))); self.st.save(); } } }
        let cf = self.sell_confirm.as_ref().map_or(false, |(c, _)| *c == f.id); let lab = if cf { format!("Chạm lần nữa để tiễn {}", f.n) } else { format!("Tiễn xuống núi, nhận {} hạ thạch", fmt_num(f.worth())) };
        if da::nut(ui, &lab, if cf { K::Do } else { K::Toi }, eg::vec2(w, 42.0), self.st.fish.len() > 1, None) {
            if cf { let v = self.st.sell(i); self.sell_confirm = None; self.say(format!("{} đã xuống núi, tông môn nhận lễ tạ {} hạ thạch.", f.n, fmt_num(v))); self.open(Panel::List); self.st.save(); } else { self.sell_confirm = Some((f.id.clone(), 4.0)); }
        }
    }
    fn hs_chi_so(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); let w = ui.available_width(); let mx = (0..6).map(|k| f.sv(k)).fold(60.0, f64::max) as f32;
        let (r, _) = ui.allocate_exact_size(eg::vec2(w, 196.0), eg::Sense::hover()); let cat = ui.clip_rect(); let c = hex(vs(&t("LE")[&f.le][1])); let v: Vec<f32> = (0..6).map(|k| f.sv(k) as f32).collect();
        if cat.intersects(r) {
            let v2 = v.clone(); self.ov.push((cat, Box::new(move |g: &Gfx, t: f32| {
                let (cx, cy, rr) = (r.center().x, r.center().y, 72.0); let pt = |i: usize, q: f32| { let a = -1.5708 + i as f32 * 1.0472; vec2(cx + a.cos() * q, cy + a.sin() * q) }; g.fx_aura(cx, cy, 92.0, alpha(c, 0.16), c, 1, 5.0);
                for k in 1..=3 { for i in 0..6 { let (a, b) = (pt(i, rr * k as f32 / 3.0), pt((i + 1) % 6, rr * k as f32 / 3.0)); g.line(a.x, a.y, b.x, b.y, if k == 3 { 1.6 } else { 1.0 }, alpha(rgb(0xd8a94e), if k == 3 { 0.7 } else { 0.28 })); } } for i in 0..6 { let a = pt(i, rr); g.line(cx, cy, a.x, a.y, 1.0, alpha(rgb(0xd8a94e), 0.22)); }
                let q = |i: usize| pt(i, rr * (0.12 + 0.88 * v2[i] / mx) * (1.0 + 0.012 * (t * 2.0 + i as f32).sin())); for i in 0..6 { let (a, b) = (q(i), q((i + 1) % 6)); g.tri(vec2(cx, cy), a, b, alpha(c, 0.50)); } for i in 0..6 { let (a, b) = (q(i), q((i + 1) % 6)); g.line(a.x, a.y, b.x, b.y, 2.2, mix(c, WHITE, 0.35)); } for i in 0..6 { let a = q(i); g.fx_star(a.x, a.y, 9.0, mix(c, WHITE, 0.5)); }
            })));
        }
        for k in 0..6 { let a = -1.5708 + k as f32 * 1.0472; let (px, py) = (r.center().x + a.cos() * 96.0, r.center().y + a.sin() * 88.0); let canh = if k == 0 || k == 3 { 0.5 } else if k < 3 { 0.0 } else { 1.0 }; let x = if k == 0 || k == 3 { px } else if k < 3 { px - 8.0 } else { px + 8.0 }; let s = fmt_num(v[k] as f64); let bw = ui.painter().layout_no_wrap(s.clone(), eg::FontId::proportional(15.0), C_INK).size().x + 24.0; let x0 = x - bw * canh; da::hinh(cat, &format!("sn{}", k), x0 + 10.0, py, 23.0, 1.0, 0.0); da::vua(ui, x0 + 23.0, py, &s, 15.0, C_INK, 80.0, 0.0); if k != 0 && k != 3 { da::vua(ui, if k < 3 { x0 + 2.0 } else { x0 + bw }, py + 15.0, SN[k], 11.0, C_DIM, 90.0, if k < 3 { 0.0 } else { 1.0 }); } else { da::vua(ui, x0 + bw + 5.0, py, SN[k], 11.0, C_DIM, 90.0, 0.0); } }
        // chỉ số thật khi ra trận, đã tính phẩm, cảnh giới, pháp bảo, skin, huyết mạch
        let b = f.bst(); da::luoi(ui, 4, 4, 52.0, |ui, k, r| { let (bt, n, v) = [("sn0", "Công", b[1]), ("sn1", "Máu", b[0]), ("sn3", "Linh lực", b[2]), ("sn2", "Tốc độ", b[3])][k]; let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x1f3d45), rgb(0x12262b)); da::hinh(cat, bt, r.min.x + 16.0, r.center().y, 24.0, 1.0, 0.0); da::vua(ui, r.min.x + 30.0, r.center().y - 8.0, &fmt_num(v.round()), 14.5, C_GOLD, r.width() - 34.0, 0.0); da::vua(ui, r.min.x + 30.0, r.center().y + 10.0, n, 11.0, C_DIM, r.width() - 34.0, 0.0); });
        if f.gv_phong() { let g = self.st.gioi(); note(ui, &format!("Sức {} đang bị phong. Hạ {} trong Hành trình thì giải phong, sức gấp {} lần.", chuong::QUYEN[g + 1].0, MP[chuong::QUYEN[g].2].boss, fmt_num((gv(f.cg.min(GV_TRAN[g + 1])) / f.gv_x()).round()))); } else if f.gv_x() > 1.0 { note(ui, &format!("Giới vực: sức gấp {} lần nhờ đã phi thăng.", so_gon((f.gv_x() * 10.0).round() / 10.0))); }
        self.the_ep(ui, i); if i >= self.st.fish.len() || self.panel != Panel::Info(f.id.clone()) || self.st.fish[i].id != f.id { return; }
        // phẩm: sức gấp mấy lần Phàm phẩm, uy đang có và uy của phẩm sau
        let rk = f.rk(); h2(ui, &if rk == 0 { "Phẩm càng cao càng khỏe".into() } else { format!("{}: sức gấp {} lần Phàm phẩm", rk_name(rk), format!("{:.2}", crate::linhvan::PHAM_X[rk]).trim_end_matches('0').trim_end_matches('.').replace('.', ",")) });
        for (tu, ten, ta) in crate::linhvan::UY { let co = rk >= tu; let c = rk_color(tu); let l = da::the_hinh(ui, 34.0, 30.0, da::THE, Some(if co { (mix(rgb(0x1f3d45), c, 0.26), rgb(0x12262b)) } else { (rgb(0x182427), rgb(0x121c1f)) }), &[], false, |ui| { da::hang(ui, 18.0, true, |ui| { ui.spacing_mut().item_spacing.x = 7.0; ui.label(RichText::new(ten).size(14.0).color(if co { c32(mix(c, WHITE, 0.35)) } else { C_DIM })); if !co { ui.label(RichText::new(format!("cần {}", rk_name(tu))).size(12.0).color(C_DIM)); } }); note(ui, &format!("Khi đánh: {}.", ta)); }); da::hinh_ch(ui.clip_rect(), ["ph3", "ph4", "ph5", "ph6"][tu - 3], l.anh.center().x, l.anh.center().y, 38.0, if co { WHITE } else { Color::new(0.45, 0.50, 0.54, 0.6) }, false); }
        // căn cốt
        let h = f.hb.min(6) as usize; let co = h < 6; let gia = if co { format!("{} bản nguyên", fmt_num(HBX[h])) } else { "Tối đa".into() };
        if dong_the(ui, "bn", WHITE, &gia, co && self.st.bn >= HBX[h.min(5)], |ui| { ui.label(RichText::new(format!("Căn cốt bậc {}", HB[h])).size(14.5).color(c32(hex(HBC[h])))); da::cham(ui, h, 6, hex(HBC[h])); note(ui, &format!("Chiến lực +{}%, thêm 22% mỗi bậc. Đang có {} bản nguyên.", h * 22, fmt_num(self.st.bn))); }) { if self.st.hb_up(i) { self.say(format!("{} thăng căn cốt lên bậc {}!", f.n, HB[h + 1])); self.st.save(); } }
        let le = &t("LE")[&f.le]; the_chu(ui, &format!("le_{}", f.le), &if f.le2.is_empty() { format!("Linh căn {}", vs(&le[0])) } else { format!("Song linh căn {} và {}", vs(&le[0]), vs(&t("LE")[&f.le2][0])) }, c32(hex(vs(&le[1]))), &format!("Khắc {}, sinh {}.", vs(&t("LE")[vs(&t("LK")[&f.le])][0]), vs(&t("LE")[vs(&t("SINH")[&f.le])][0])));
        let pn = &t("PN")[&f.pn]; the_chu(ui, "nd_vui", &format!("Tính cách: {}", vs(&pn[0])), C_GOLD, &format!("{}.", vs(&pn[1])));
        if let Some(b) = f.bd_v() { the_chu(ui, "bf_bien", &format!("Dị tướng: {}", vs(&b["n"])), if f.bd_bad() { C_RED } else { Color32::from_rgb(140, 200, 255) }, &format!("{}.", vs(&b["d"]))); }
        let xs: Vec<&str> = f.g.as_ref().map_or(vec![], |g| g.x.chars().filter_map(|c| t("XN")[c.to_string()].as_str()).collect()); if !xs.is_empty() { the_chu(ui, "f_dogiam", "Ngoại hình", C_GOLD, &format!("{}.", xs.join(", "))); }
    }
    fn hs_tu(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); let w = ui.available_width();
        if f.cg == 0 { the_chu(ui, "f_canhgioi", "Chưa vào cảnh giới", C_GOLD, "Đạt cấp 10 là cá trưởng thành, kết đạo lữ được và bước vào cảnh giới Khấu Cung. Sau đó cứ đầy kinh nghiệm ở cấp x9 thì thiên kiếp giáng xuống để lên cảnh giới mới."); }
        else if f.cg < CG_MAX {
            let (cost, cg_) = brk(f.cg); let p = self.st.kp_p(i); let rd = f.full9(); let gt = self.st.gate(f.cg); let gi = ["Hạ giới", "Trung giới", "Thượng giới", "Tiên giới"]; let du = self.st.bal(cg_) >= cost;
            // bậc thang: cảnh giới này sang cảnh giới sau
            let (r, _) = ui.allocate_exact_size(eg::vec2(w, 92.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, if rd { da::VANG } else { da::THE }, rgb(0x2a3350), rgb(0x141a2c)); let y = r.min.y + 30.0;
            for (c, x) in [(f.cg, r.min.x + 42.0), (f.cg + 1, r.max.x - 42.0)] { let m = rk_color(crate::economy::t_of_c(c)); let o = eg::Rect::from_center_size(eg::pos2(x, y), eg::vec2(40.0, 40.0)); let sau = c > f.cg; da::khoi(cat, o, da::VIEN, if sau { mix(m, BLACK, 0.45) } else { mix(m, WHITE, 0.1) }, if sau { mix(m, BLACK, 0.75) } else { mix(m, BLACK, 0.25) }); da::vua(ui, x, y, &c.to_string(), 16.0, if sau { C_INK } else { da::e32(rgb(0x1c1420)) }, 36.0, 0.5); da::vua(ui, x, y + 33.0, cg_name(c), 12.0, if sau { C_DIM } else { C_GOLD }, 84.0, 0.5); }
            da::hinh(cat, "u_set", r.center().x, y - 4.0, 34.0, 1.0, 0.0); da::vua(ui, r.center().x, y + 20.0, &format!("Vượt qua {}%", p), 13.0, if p >= 70.0 { C_GREEN } else { C_GOLD }, 120.0, 0.5); let gia = fmt_num(cost); let gw = ui.painter().layout_no_wrap(gia.clone(), eg::FontId::proportional(12.5), C_INK).size().x; da::hinh(cat, xu_bt(cg_), r.center().x - gw / 2.0 - 2.0, y + 38.0, 19.0, 1.0, 0.0); da::vua(ui, r.center().x + 9.0, y + 38.0, &gia, 12.5, if du { C_INK } else { C_RED }, 120.0, 0.5);
            note(ui, &if gt { let moi = gi[(self.st.my_g() + 1).min(3)]; match self.st.cong_boss(f.cg) { Some(b) => format!("Muốn phi thăng {} phải hạ {} ở Hành trình và phá xong ải {} ở Vượt ải.", moi, MP[b].boss, cg_name(f.cg)), None => format!("Muốn phi thăng {} phải phá xong ải {} ở Vượt ải.", moi, cg_name(f.cg)) } } else if rd { if !du { format!("Đầy kinh nghiệm rồi, cần {} {} để độ kiếp.", fmt_num(cost), CU[cg_]) } else if !self.st.vk_du(i) { format!("Đầy kinh nghiệm rồi nhưng chưa có {}, thiên kiếp chưa giáng. {}.", loaikiep::VK[loaikiep::loai(&f)].0, self.st.vk_thieu(i)) } else if self.st.tk_off > 0 { "Đã đủ điều kiện độ kiếp.".into() } else { "Thiên kiếp sắp giáng xuống.".into() } } else { format!("Đầy kinh nghiệm ở cấp {} thì thiên kiếp giáng xuống để lên {}. Vượt qua mới tốn linh thạch.", f.cg * 10 + 9, cg_name(f.cg + 1)) });
            let vk_tren = rd && !State::vk_mien(&f) && self.st.vk_san(i).is_none(); if vk_tren { self.the_vk(ui, i, false); }
            if rd && (self.st.tk_off > 0 || gt || !du || !self.st.vk_du(i)) { if wide_i(ui, "u_set", "Độ kiếp ngay", self.st.kp_ok(i) && self.kp.is_none(), true) { self.panel = Panel::None; self.kiep(i); return; } }
        } else { the_chu(ui, "f_phithang", "Chân Tiên", C_GOLD, "Bất tử bất diệt."); }
        if cong_tac(ui, "sn3", "Bế quan", "Kinh nghiệm x3, cá không bơi ra ngoài", f.bq > 0) { let ff = &mut self.st.fish[i]; ff.bq = if ff.bq > 0 { 0 } else { 1 }; ff.zz = 0.0; let m = if ff.bq > 0 { format!("{} bắt đầu bế quan tu luyện.", ff.n) } else { format!("{} xuất quan.", ff.n) }; self.say(m); self.st.save(); }
        if cong_tac(ui, "u_tu", "Tự độ kiếp", "Mọi đệ tử tự vượt kiếp khi đủ điều kiện", self.st.tk_off == 0) { self.st.tk_off = 1 - self.st.tk_off.min(1); self.st.save(); }
        if self.st.tk_off == 0 && cong_tac(ui, "u_set", "Xem đủ cảnh độ kiếp", "Tắt thì chỉ diễn cảnh cho đội ra trận, loại kiếp chưa gặp và kiếp giữ cổng", self.st.kpc == 0) { self.st.kpc = 1 - self.st.kpc.min(1); self.st.save(); }
        if f.cg > 0 && f.cg < CG_MAX { self.kiep_sap(ui, i); }
        // đan tự luyện
        let q = f.tier(); let mut co = false;
        if f.cg < CG_MAX { for tt in 0..=q { for d in ["tu", "pha", "the"] { let n = self.st.has(d, tt); if n <= 0 { continue; } if !co { h2(ui, "Đan dược trong túi"); co = true; } let ok = match d { "tu" => !f.full9() && f.lv < 459, "pha" => tt == q && f.hk == 0, _ => true }; if row_c(ui, &format!("{}{}", d, tt), rk_color(tt), &format!("{} (còn {})", good_name(d, tt), n), &rcp_desc(match d { "tu" => 1, "pha" => 2, _ => 3 }, tt), "Dùng", ok) { let m = self.st.use_pill(i, d, tt); self.say(m); self.st.save(); } } } }
        // hóa hình
        if f.rk() < 6 { self.e_nb(ui, i); if self.panel == Panel::Fight { return; } }
        if !f.hh.is_empty() { h2(ui, "Nhân dạng"); if dong_the(ui, "f_thuyquan", WHITE, if nguoi::nu(&f) { "Đổi dáng nam" } else { "Đổi dáng nữ" }, true, |ui| { ui.label(RichText::new(hh_name(&f.hh)).size(14.5).color(C_GOLD)); note(ui, &format!("Làm chủ tướng thủy quân: {}.", HH.iter().find(|h| h.0 == f.hh).map_or("", |h| h.2).to_lowercase())); }) { self.st.fish[i].gt = if nguoi::nu(&f) { 1 } else { 2 }; self.st.save(); } }
        else if f.cg >= 5 {
            h2(ui, "Hóa hình nhân dạng"); note(ui, "Chọn một vai trò, hóa hình kiếp sẽ giáng xuống ngay. Chọn rồi không đổi được. Hụt thì hoàn lại 20 ngọc và lần sau dễ hơn.");
            bang_ti(ui, &self.st.hh_ct(i), "Thành người, góp sức được thêm tới 10%", self.st.hh_p(i));
            if f.kt == 0 { let (v, lt) = self.st.kt_gia(i); if row_i(ui, "u_tu", "Bày trận trước khi hóa hình", "Tỉ lệ +10%, dùng cho lần kiếp kế tiếp", &format!("{} {}", fmt_num(v), CU[lt]), self.st.kt_du(i)) && self.st.kt_bay(i) { sfx("magic"); self.say(format!("Đã bày trận cho {}, tỉ lệ +10%.", f.n)); self.st.save(); } }
            da::dong(ui, &[("", "Tốn".into()), ("xu0", fmt_num(HH_COST.0)), ("ngoc", format!("{}", HH_COST.1))], 13.0, C_GOLD);
            let ok = self.st.xu >= HH_COST.0 && self.st.ngoc >= HH_COST.1 && f.ill.is_empty() && self.kp.is_none(); let mut chon_ = None; if cong_tac(ui, "f_thuyquan", if nguoi::nu(&f) { "Dáng nữ" } else { "Dáng nam" }, "Chạm để đổi dáng", nguoi::nu(&f)) { self.st.fish[i].gt = if nguoi::nu(&f) { 1 } else { 2 }; self.st.save(); }
            for (j, (k, n, d)) in HH.iter().enumerate() { let l = da::the_hinh(ui, 78.0, 118.0, da::THE, None, &[("Hóa hình", ok, K::Vang)], false, |ui| { ui.label(RichText::new(*n).size(15.0).color(C_GOLD)); note(ui, d); }); let cat = ui.clip_rect(); let a = l.anh; da::khoi(cat, a, da::O_DO, rgb(0xd8a94e), rgb(0x5f8a92)); let kep = cat.intersect(a.shrink(2.5)); if kep.is_positive() { let mut m = f.clone(); m.hh = k.to_string(); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| g.nguoi(&m.k, &look(&m), &nguoi::dang(&m), a.center().x + 1.0, a.center().y + 2.0, 35.0, 1.0, t + j as f32 * 1.3, 0.0, 1.0, 0.0)))); } if l.nut.is_some() { chon_ = Some(*k); } }
            if let Some(k) = chon_ { self.kiep_hh(i, k); return; }
        } else { h2(ui, "Hóa hình nhân dạng"); note(ui, "Đạt Tráng Thọ (cấp 50) là hóa hình được."); }
        h2(ui, "Đan dược đặc biệt"); let dan = t("DAN");
        for k in 1..7usize { let d = &dan[k]; let c = vf(&d[3]); let ok = self.st.ngoc >= c && !(k == 1 && (f.full9() || f.lv >= 459)) && !(k == 5 && f.hk > 0) && !(k == 6 && !f.bd_bad()); if row_i(ui, &format!("dan{}", k), vs(&d[0]), vs(&d[1]), &format!("{} ngọc", c), ok) { let m = self.st.dan(i, k); self.say(m); self.st.save(); } }
        if f.cg > 8 && f.hl == 0 { h2(ui, "Hóa giao"); if row_i(ui, "of_lua", "Vượt Long Môn", if f.rk() > 3 { "Thành giao long, sức mạnh x1,5. Muốn thành rồng thật thì đi hết Hành trình" } else { "Cần cá từ Đế phẩm trở lên" }, "50 ngọc", f.rk() > 3 && self.st.ngoc >= 50.0) { let m = self.st.dragon(i); self.say(m); self.st.save(); } }
        if f.cg + 4 >= PTC { h2(ui, "Phi thăng"); if row_i(ui, "f_phithang", &format!("Nhận {} tiên duyên", State::pt_td(&f)), "Cả tông mạnh lên mãi, mỗi ngày có linh thạch gửi về, gặp boss thì mời xuống đánh giúp", "Xem", true) { self.go(Panel::Ptb); return; } }
    }
    fn hs_mach(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); let w = ui.available_width();
        if let Some(u) = &f.mu { if let Some(m) = mu_def(&u.k) {
            let tt = vi(&m[1]) as usize; h2(ui, "Dị biến"); let mut s = format!("{}.{}", mu_desc(&u.k), if f.mo.is_empty() { String::new() } else { format!(" Vốn nở từ linh noãn {}.", sp_name(&f.mo)) }); if let Some(b) = t("TPB")[&u.b].as_array() { s += &format!("\n{}: {}: {}.", vs(&t("BLS")[vi(&b[1]) as usize]), vs(&b[0]), hieu(&b[2])); }
            the_chu(ui, "bf_bien", &format!("{} · {}", vs(&m[0]), vs(&t("MUT")[tt][0]).to_lowercase()), c32(hex(vs(&m[2]))), &s);
            if u.c == "seal" {
                let can = 10 + 20 * (u.big_l - u.n); let c = seal_x(u, tt); let lab = if u.n > 0 { format!("{} ngọc", c) } else { "Đã giải hết".into() };
                if dong_the(ui, "u_khoa", WHITE, &lab, u.n > 0 && f.lv >= can && self.st.ngoc >= c, |ui| { ui.label(RichText::new(format!("{} {} tầng", seal_n(tt), u.big_l)).size(14.5).color(C_RED)); da::cham(ui, (u.big_l - u.n) as usize, u.big_l as usize, rgb(0x6fd08a)); note(ui, &if u.n > 0 { format!("Sức mạnh quá lớn, trời đất không dung nên bị phong ấn, còn {} tầng. Giải tầng tới cần cấp {}.", u.n, can) } else { "Mọi tầng phong ấn đã được giải.".into() }); }) { self.st.ngoc -= c; if let Some(u) = self.st.fish[i].mu.as_mut() { u.n -= 1; } self.say("Giải được một tầng phong ấn, sức mạnh dị biến tăng lên."); self.st.save(); }
            } else if let Some(c) = t("NGR")[&u.c].as_array() {
                let cst = cu_x(tt); if dong_the(ui, "u_so", WHITE, &format!("Giải, {} ngọc", cst), self.st.ngoc >= cst, |ui| { ui.label(RichText::new(format!("Nguyền rủa {}", vs(&c[0]))).size(14.5).color(C_RED)); note(ui, &format!("{}, {}.", vs(&c[2]), hieu(&c[3]))); }) { self.st.ngoc -= cst; if let Some(u) = self.st.fish[i].mu.as_mut() { u.c.clear(); u.g = 1; } self.say(format!("Đã giải {}.", vs(&c[0]))); self.st.save(); }
            } else if u.g > 0 { note(ui, "Đã giải nguyền."); }
        } }
        h2(ui, "Huyết mạch thần thú"); let hm = f.hm.as_ref().filter(|h| hx(&h.k).is_some());
        if let Some(h) = hm {
            let d = hx(&h.k).unwrap(); let tt = hx_tier(&h.k); let c = hm_cost(h.l); let mau = hex(vs(&t("HXT")[tt][1])); let co = h.l < 20;
            if dong_the(ui, "rs_dt", WHITE, &if co { format!("Nâng cấp\n{} ngọc", c) } else { "Tối đa".into() }, co && self.st.ngoc >= c, |ui| { ui.label(RichText::new(format!("{} cấp {}", vs(&d[0]), h.l)).size(15.0).color(c32(mau))); da::hang(ui, 18.0, true, |ui| { ui.spacing_mut().item_spacing = eg::vec2(5.0, 3.0); da::vien(ui, vs(&t("HXT")[tt][0]), mau); da::vien(ui, vs(&t("HXL")[vi(&d[2]) as usize]), rgb(0xd8c8a0)); }); note(ui, &format!("{}.", hx_desc(&h.k, h.l))); if !f.xt_ta().is_empty() { ui.label(RichText::new(format!("{}.", f.xt_ta())).size(12.8).color(if f.xan > 0 { C_RED } else { C_GOLD })); } }) { self.st.ngoc -= c; if let Some(h) = self.st.fish[i].hm.as_mut() { h.l += 1; } self.st.save(); }
        } else { the_chu(ui, "rs_dt", "Chưa có huyết mạch", C_DIM, "Rút từ Hỗn Độn Trì bên dưới, gặp dị biến khi nở, hoặc thừa hưởng từ cá cha mẹ."); }
        // hồ hỗn độn: khung kết quả cao cố định nên các nút không bao giờ nhảy chỗ
        h2(ui, "Hỗn Độn Trì"); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 176.0), eg::Sense::hover()); let cat = ui.clip_rect(); let cho = self.hd_r.clone().filter(|(id, _)| *id == f.id); let mau = cho.as_ref().map_or(rgb(0x7a5ae0), |(_, k)| hex(vs(&t("HXT")[hx_tier(k)][1])));
        da::khoi(cat, r, if cho.is_some() { da::VANG } else { da::THE }, mix(rgb(0x1c1a3c), mau, 0.16), rgb(0x0c0b1c)); let kep = cat.intersect(r.shrink(2.0)); let sang = cho.is_some(); if kep.is_positive() { self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| { let (cx, cy) = (r.min.x + 62.0, r.min.y + 62.0); g.fx_vortex(cx, cy, 58.0, 0.86, mau, mix(mau, WHITE, 0.55), if sang { 1.0 } else { 0.65 }); if sang { g.fx_star(cx, cy, 46.0 + 5.0 * (t * 3.0).sin(), mix(mau, WHITE, 0.4)); } }))); }
        let (x, tw) = (r.min.x + 128.0, w - 140.0); let bw = (w - 24.0 - 7.0) / 2.0; let nut = |j: usize| eg::Rect::from_min_size(eg::pos2(r.min.x + 12.0 + j as f32 * (bw + 7.0), r.max.y - 50.0), eg::vec2(bw, 40.0)); let id = ui.id().with("hondon");
        if let Some((_, k)) = cho {
            let tt = hx_tier(&k); da::vua(ui, x, r.min.y + 20.0, vs(&hx(&k).unwrap()[0]), 17.0, c32(mau), tw, 0.0); da::vien_tai(ui, x, r.min.y + 41.0, vs(&t("HXT")[tt][0]), mau); let g = ui.painter().layout(format!("{}.", hx_desc(&k, hm.map_or(1, |h| h.l))), eg::FontId::proportional(12.0), C_INK, tw); ui.painter().with_clip_rect(cat.intersect(eg::Rect::from_min_size(eg::pos2(x, r.min.y + 54.0), eg::vec2(tw, 68.0)))).galley(eg::pos2(x, r.min.y + 55.0), g, C_INK);
            if da::nut_tai(ui, id.with(0), nut(0), "Nhận huyết mạch", K::Vang, true, None) { let l = hm.map_or(1, |h| h.l); self.st.fish[i].hm = Some(Hm { k: k.clone(), l }); self.hd_r = None; self.say(format!("{} đổi sang huyết mạch {}.", f.n, vs(&hx(&k).unwrap()[0]))); self.st.save(); }
            if da::nut_tai(ui, id.with(1), nut(1), "Bỏ, giữ cái cũ", K::Xanh, true, None) { self.hd_r = None; }
        } else {
            da::vua(ui, x, r.min.y + 22.0, "Ngưng tụ huyết mạch", 15.0, C_GOLD, tw, 0.0); let g = ui.painter().layout(format!("Đổi sang huyết mạch mới vẫn giữ nguyên cấp. Còn {} lần nữa chắc chắn ra Thánh huyết trở lên (thượng phẩm: Thần huyết trở lên).", 10 - self.st.hdp as i32), eg::FontId::proportional(12.0), C_DIM, tw); ui.painter().galley(eg::pos2(x, r.min.y + 35.0), g, C_DIM);
            da::vua(ui, r.center().x, r.max.y - 30.0, "Chọn cách rút bên dưới", 12.5, C_DIM, w - 20.0, 0.5);
        }
        let rut = self.hd_r.is_none(); let mut lam = None;
        da::luoi(ui, 2, 4, 44.0, |ui, j, r| { let q = j % 2; let n = if j < 2 { 1.0 } else { 10.0 }; let c = vf(&t("HDC")[q]) * n; if da::nut_tai(ui, ui.id().with(("rut", j)), r, &format!("{}{}\n{} ngọc", if q == 0 { "Rút thường" } else { "Thượng phẩm" }, if j < 2 { "" } else { " x10" }, fmt_num(c)), if q == 0 { K::Xanh } else { K::Vang }, rut && self.st.ngoc >= c, None) { lam = Some((q, n as usize, c)); } });
        if let Some((q, n, c)) = lam { self.st.ngoc -= c; let mut hdp = self.st.hdp; let mut tot: Option<String> = None; for _ in 0..n { let k = hd_roll(q, &mut hdp); if tot.as_ref().map_or(true, |a| hx_tier(&k) > hx_tier(a)) { tot = Some(k); } } self.st.hdp = hdp; sfx("magic"); self.hd_r = tot.map(|k| (f.id.clone(), k)); self.st.save(); }
        note(ui, "Rút 10 lần thì giữ lại sợi tốt nhất trong mười sợi.");
    }
    /// tuyệt kỹ: năm ngăn mang ra trận ở trên, chạm ngăn nào thì hiện những chiêu lắp được vào ngăn đó
    fn hs_ky(&mut self, ui: &mut eg::Ui, i: usize) {
        const TEN: [(&str, &str); 5] = [("Linh căn", "Theo hệ của cá, mở dần theo cảnh giới."), ("Cảnh giới", "Cứ lên vài cảnh giới lại ngộ ra một chiêu. Chỉ mang được một."), ("Bản mệnh", "Loài nào có chiêu của loài đó, từ Khấu Cung. Cá con có thể thừa hưởng chiêu của cha mẹ khác loài."), ("Huyết mạch", "Huyết mạch nào cũng có chiêu riêng. Từ Thánh huyết trở lên, tới cấp 8 thì thức tỉnh thêm chiêu thứ hai."), ("Nhân dạng", "Chỉ cá đã hóa hình người mới dùng được, mỗi vai trò hai chiêu.")];
        let f = self.st.fish[i].clone(); let cur = sk_set(&f); let ng = (self.ky_ng as usize).min(4); let dang: Vec<Option<String>> = chieu::NGAN.iter().map(|sl| cur.iter().find(|k| sk_slot(k) == *sl).cloned()).collect(); let mut mo = None;
        da::luoi(ui, 5, 5, 98.0, |ui, j, r| {
            let q = ui.interact(r, ui.id().with(("ngan", j)), eg::Sense::click()); reg(&q, TEN[j].0, true); if q.clicked() { mo = Some(j); } let cat = ui.clip_rect(); let on = j == ng; da::khoi(cat, r, if on { da::VANG } else { da::THE }, if on { rgb(0x2a5a62) } else { rgb(0x1c3338) }, if on { rgb(0x16343a) } else { rgb(0x122125) });
            let z = (r.width() - 14.0).min(56.0); let o = eg::Rect::from_center_size(eg::pos2(r.center().x, r.min.y + 7.0 + z / 2.0), eg::vec2(z, z)); match &dang[j] { Some(k) => da::o_chieu(cat, o, k, true), None => { da::khoi(cat, o, da::O_DO, rgb(0x2a383b), rgb(0x141d20)); da::hinh(cat, if j == 2 && f.cg >= 1 || j == 4 && !f.hh.is_empty() { "u_dong" } else { "u_khoa" }, o.center().x, o.center().y, z * 0.5, 0.6, 1.0); } }
            da::de_chu(cat, &(j + 1).to_string(), o.min.x + 7.0, o.min.y + 7.0, 10.5, WHITE, 0.5, Some(rgb(0x3a6a72))); da::vua(ui, r.center().x, r.max.y - 23.0, TEN[j].0, 11.0, if on { C_GOLD } else { C_INK }, r.width() - 1.0, 0.5); da::vua(ui, r.center().x, r.max.y - 10.0, dang[j].as_deref().map_or("Trống", |k| vs(&t("ELN")[sk_el(k)])), 10.5, C_DIM, r.width() - 4.0, 0.5);
        });
        if let Some(j) = mo { sfx("tap"); self.ky_ng = j as u8; }
        note(ui, "Đầy nộ thì tung lần lượt từ trái sang phải."); let sl = chieu::NGAN[ng]; h2(ui, &format!("Tuyệt kỹ {}", TEN[ng].0.to_lowercase())); note(ui, TEN[ng].1);
        let all = sk_all(sl); let list: Vec<&str> = match sl {
            "L" => all.into_iter().filter(|k| sk_el(k) == f.le || !f.le2.is_empty() && sk_el(k) == f.le2).collect(),
            // chiêu cảnh giới: mới mở lên đầu, kèm hai chiêu sắp mở
            "R" => { let mut ok: Vec<&str> = all.iter().copied().filter(|k| sk_ok(&f, k)).collect(); ok.reverse(); let sap: Vec<&str> = all.iter().copied().filter(|k| !sk_ok(&f, k)).take(2).collect(); ok.into_iter().chain(sap).collect() }
            "S" => all.into_iter().filter(|k| sk_ok(&f, k) || matches!(chieu::sk(k).map(|s| s.ng), Some(chieu::Ng::S(l)) if l.contains(&f.k.as_str()))).collect(),
            "B" => all.into_iter().filter(|k| sk_ok(&f, k) || matches!(chieu::sk(k).map(|s| s.ng), Some(chieu::Ng::B(l, _)) if f.hm.as_ref().map_or(false, |h| l.contains(&h.k.as_str())))).collect(),
            _ => all.into_iter().filter(|k| matches!(chieu::sk(k).map(|s| s.ng), Some(chieu::Ng::H(v, _)) if v == f.hh)).collect(),
        };
        if list.is_empty() { the_chu(ui, if ng == 3 { "rs_dt" } else { "f_thuyquan" }, if ng == 3 { "Chưa có huyết mạch" } else { "Chưa hóa hình" }, C_GOLD, if ng == 3 { "Rút ở Hỗn Độn Trì trong thẻ Huyết mạch, hoặc thừa hưởng từ cha mẹ." } else { "Đạt Tráng Thọ (cấp 50) thì hóa hình được ở thẻ Tu luyện." }); }
        let b = f.bst(); let goc = b[1] * 1.5 + b[2] * 1.4; let tat = f.sk.get(sl).map_or(false, |k| k == "-");
        for k in list {
            let ok = sk_ok(&f, k); let on = cur.iter().any(|c| c == k); let nut = [(if on { "Đang dùng" } else { "Dùng" }, !on, K::Vang)]; let l = da::the_hinh(ui, 58.0, 58.0, if on { da::VANG } else { da::THE }, if ok { None } else { Some((rgb(0x182427), rgb(0x121c1f))) }, if ok { &nut } else { &[] }, false, |ui| {
                ui.label(RichText::new(format!("{}{}", sk_name(k), if f.sk_i == k { " (kế thừa)" } else { "" })).size(14.5).color(if ok { C_INK } else { C_DIM })); note(ui, &format!("{}.", sk_desc(k)));
                if ok { da::dong(ui, &[("sn0", format!("100% uy lực là {}", fmt_num((goc * chieu::sk_pw(&f, k)).round())))], 12.0, C_GOLD); } else { ui.label(RichText::new(sk_req(k)).size(12.0).color(C_GOLD)); } });
            da::o_chieu(ui.clip_rect(), l.anh, k, ok); if l.nut.is_some() { self.st.fish[i].sk.insert(sl.into(), k.into()); self.st.save(); }
        }
        if ng >= 2 && (dang[ng].is_some() || tat) && cong_tac(ui, "f_chop", "Mang chiêu này ra trận", "Tắt thì ngăn này để trống, các chiêu khác quay vòng nhanh hơn", !tat) { if tat { self.st.fish[i].sk.remove(sl); } else { self.st.fish[i].sk.insert(sl.into(), "-".into()); } self.st.save(); }
        // hợp kích hệ này làm được với năm hệ
        h2(ui, "Hợp kích"); note(ui, "Mỗi lần đồng đội tung tuyệt kỹ, thanh hợp kích lại dâng lên. Đầy thì hai con cùng ra một chiêu, hệ của hai con quyết định đó là chiêu gì."); let team: Vec<String> = self.st.team_fish().iter().filter(|&&j| j != i).map(|&j| self.st.fish[j].le.clone()).collect(); let co_doi = self.st.team.contains(&f.id);
        for e in LE_KEYS { let Some(s) = chieu::hk_cua(&f.le, e) else { continue }; let co = co_doi && team.iter().any(|x| x == e); let l = da::the_hinh(ui, 48.0, 48.0, if co { da::VANG } else { da::THE }, None, &[], false, |ui| { ui.label(RichText::new(s.n).size(14.5).color(if co { C_GOLD } else { C_INK })); note(ui, &format!("Cùng một con hệ {}{}. {}.", vs(&t("ELN")[e]), if co { ", đội hiện tại làm được" } else { "" }, sk_desc(s.k))); }); da::o_chieu(ui.clip_rect(), l.anh, s.k, true); }
        if wide_i(ui, "f_huongdan", if self.ky_st { "Đóng sổ tay chiến đấu" } else { "Sổ tay chiến đấu" }, true, false) { self.ky_st = !self.ky_st; }
        if self.ky_st { so_tay(ui); }
    }
}
/// một ô kiếp: nền màu của kiếp, tranh ở giữa; mờ khi chưa có ấn
fn o_kiep(cat: eg::Rect, r: eg::Rect, j: usize, co: bool) { let l = &loaikiep::LK[j]; let m = Color::from_hex(l.c); da::khoi(cat, r, da::O_DO, if co { mix(m, BLACK, 0.35) } else { rgb(0x22343a) }, if co { mix(m, BLACK, 0.72) } else { rgb(0x142024) }); da::hinh_ch(cat, l.bt, r.center().x, r.center().y, r.width().min(r.height()) * 0.86, if co { WHITE } else { Color::new(0.42, 0.50, 0.54, 0.55) }, false); }
/// sổ thiên kiếp: đủ mười lăm loại, cách chuẩn bị, cách đỡ, ấn được gì
fn so_kiep(ui: &mut eg::Ui, ka: u32) {
    h2(ui, "Sổ thiên kiếp"); note(ui, "Góp sức đúng lúc trong cảnh độ kiếp thì tỉ lệ vượt cộng thêm tới 10%. Không làm gì cũng không bị trừ.");
    for (j, l) in loaikiep::LK.iter().enumerate() { let co = ka >> j & 1 == 1; let t = da::the_hinh(ui, 62.0, 78.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new(l.n).size(14.5).color(if co { C_GOLD } else { C_INK })); note(ui, l.y); ui.label(RichText::new(l.cb).size(12.5)); let mut c: Vec<&str> = vec![]; for x in l.tro { let s = loaikiep::cach(*x); if !c.contains(&s) { c.push(s); } } ui.label(RichText::new(format!("{}.", if j < loaikiep::THUONG_ { c.join(". ") } else { "Nhiều đợt, mỗi đợt một cách đỡ".into() })).size(12.5).color(C_GREEN)); note(ui, &format!("{}: {}{}", l.an.0, loaikiep::an_ta(j), if co { ", đã có" } else { "" })); }); o_kiep(ui.clip_rect(), t.anh, j, co); }
}
impl App {
    /// thẻ kiếp sắp tới: loại gì, tỉ lệ gồm những phần nào, bày trận, bói lại; rồi hàng kiếp ấn
    /// thẻ vật hộ kiếp của con i: có sẵn hay còn thiếu gì, bấm để luyện trước. ca: ghi cả tên cá và loại kiếp
    pub fn the_vk(&mut self, ui: &mut eg::Ui, i: usize, ca: bool) {
        let f = self.st.fish[i].clone(); let j = loaikiep::loai(&f); let v = &loaikiep::VK[j]; let san = self.st.vk_san(i); let t = san.unwrap_or(f.tier()); let co = san.map_or(0, |t| self.st.has(&loaikiep::vk_khoa(j), t)); let can: Vec<(String, i64, i64)> = self.st.vk_can(i).iter().map(|(k, t, n)| (format!("{}{}", k, t), self.st.vk_co_(k, *t), *n)).collect(); let du = can.iter().all(|x| x.1 >= x.2);
        let l = da::the_hinh(ui, 62.0, 66.0, if san.is_some() { da::VANG } else { da::THE }, None, &[(if san.is_some() { "Đã sẵn" } else { "Luyện" }, san.is_none() && du, K::Vang)], false, |ui| { ui.label(RichText::new(loaikiep::vk_ten(j, t)).size(15.0).color(c32(mix(rk_color(t), WHITE, 0.25)))); note(ui, &if ca { format!("Cho {}, sắp gặp {}.", f.n, loaikiep::LK[j].n) } else { format!("{}.", hoa_dau(v.2)) }); if san.is_none() { can_do(ui, &can); } });
        da::o_tai(ui.clip_rect(), l.anh, loaikiep::VK_BT[j], rk_color(t), &if co > 0 { format!("x{}", co) } else { String::new() }, san.is_some() || du);
        if l.nut == Some(0) && self.st.vk_luyen(i) { sfx("magic"); self.say(format!("Luyện xong {}.", loaikiep::vk_ten(j, f.tier()))); self.st.save(); }
        if san.is_none() && !du { let l = self.st.vk_can(i); self.chi_cho(ui, &l); }
    }
    fn kiep_sap(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); let j = loaikiep::loai(&f); let l = &loaikiep::LK[j]; h2(ui, "Kiếp sắp tới"); let (gia, lt) = self.st.kt_gia(i); let mut nut: Vec<(&str, bool, K)> = vec![]; let nt = if f.kt > 0 { "Đã bày trận" } else { "Bày trận" }; nut.push((nt, self.st.kt_du(i), K::Vang)); if j < loaikiep::THUONG_ { nut.push(("Bói lại", self.st.ngoc >= loaikiep::BOI, K::Xanh)); }
        let t = da::the_hinh(ui, 74.0, 92.0, da::THE, None, &nut, false, |ui| { ui.label(RichText::new(l.n).size(16.0).color(c32(mix(Color::from_hex(l.c), WHITE, 0.30)))); note(ui, l.y); ui.label(RichText::new(l.cb).size(12.8)); }); o_kiep(ui.clip_rect(), t.anh, j, true);
        match t.nut { Some(0) => { if self.st.kt_bay(i) { sfx("magic"); self.say(format!("Đã bày trận cho {}, tỉ lệ vượt kiếp +10%.", f.n)); self.st.save(); } } Some(_) => { if self.st.kb_boi(i) { sfx("magic"); let n = loaikiep::LK[loaikiep::loai(&self.st.fish[i])].n; self.say(format!("Quẻ mới: {} sẽ gặp {}.", f.n, n)); self.st.save(); } } None => {} }
        let mut gc: Vec<(&str, String)> = vec![]; if f.kt == 0 { gc.push(("", "Bày trận".into())); gc.push((xu_bt(lt), fmt_num(gia))); } if j < loaikiep::THUONG_ { gc.push(("", "Bói lại".into())); gc.push(("ngoc", format!("{}", loaikiep::BOI))); } if !gc.is_empty() { da::dong(ui, &gc, 13.0, C_DIM); }
        // vật hộ kiếp: chưa có thì thiên kiếp không giáng
        h2(ui, "Vật hộ kiếp");
        if State::vk_mien(&f) { note(ui, "Lần đầu độ kiếp trời còn nương tay. Từ cảnh giới sau, thiếu vật hộ kiếp thì thiên kiếp không giáng, cá đứng lại ở cấp đó."); }
        else { if !(f.full9() && self.st.vk_san(i).is_none()) { self.the_vk(ui, i, false); } note(ui, "Độ kiếp là dùng hết một món, thua cũng mất. Thiếu nguyên liệu phẩm này thì phẩm cao hơn bù vào được. Thảo dược trồng ở Dược viên, khoáng thạch đào ở Khoáng mạch, yêu đan rơi ở Vượt ải và Lịch luyện, yêu hồn rơi từ trùm. Đánh trùm lịch luyện, thủy quái, bí cảnh có khi nhặt được món luyện sẵn."); }
        bang_ti(ui, &self.st.kp_ct(i), "Vượt qua, góp sức được thêm tới 10%", self.st.kp_p(i));
        // kiếp ấn
        let n = (f.ka & 0xfff).count_ones(); h2(ui, "Kiếp ấn"); let w = ui.available_width(); let cot = 8usize; let b = w / cot as f32; let (r, _) = ui.allocate_exact_size(eg::vec2(w, b * 2.0), eg::Sense::hover()); let cat = ui.clip_rect();
        for j in 0..15 { let (cx, cy) = (r.min.x + (j % cot) as f32 * b + b / 2.0, r.min.y + (j / cot) as f32 * b + b / 2.0); o_kiep(cat, eg::Rect::from_center_size(eg::pos2(cx, cy), eg::vec2(b - 5.0, b - 5.0)), j, f.ka >> j & 1 == 1); }
        let x = loaikiep::an_x(f.ka); let td: Vec<String> = (0..4).filter(|&s| x[s] > 1.0001).map(|s| format!("{} +{}%", loaikiep::CST[s], ((x[s] - 1.0) * 100.0).round())).collect();
        note(ui, &format!("{} Mỗi loại kiếp vượt lần đầu để lại một ấn. Đủ mười hai ấn thường gặp thì được {}: mọi chỉ số +{}% ({}/12).", if td.is_empty() { "Chưa có ấn nào.".into() } else { format!("Đang được: {}.", td.join(", ")) }, loaikiep::AN_DU.0, loaikiep::AN_DU.1, n));
        if wide_i(ui, "u_set", if self.so_k { "Đóng sổ thiên kiếp" } else { "Sổ thiên kiếp" }, true, false) { self.so_k = !self.so_k; } if self.so_k { so_kiep(ui, f.ka); }
    }
}
/// bảng từng phần của một tỉ lệ, dòng cuối là tổng
fn bang_ti(ui: &mut eg::Ui, ct: &[(String, f64)], cuoi: &str, tong: f64) {
    let w = ui.available_width(); let cao = 24.0; let (r, _) = ui.allocate_exact_size(eg::vec2(w, (ct.len() + 1) as f32 * cao + 14.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x1a343b), rgb(0x112328));
    for (k, (ten, v)) in ct.iter().enumerate() { let y = r.min.y + 7.0 + (k as f32 + 0.5) * cao; da::vua(ui, r.min.x + 14.0, y, &if k == 0 && !ten.starts_with("Gốc") { format!("Gốc ở {}", ten) } else { ten.clone() }, 13.5, C_INK, w - 100.0, 0.0); da::vua(ui, r.max.x - 14.0, y, &if k == 0 { format!("{}%", v) } else { format!("{}{}%", if *v > 0.0 { "+" } else { "" }, v) }, 14.0, if k == 0 { C_INK } else if *v > 0.0 { C_GREEN } else { C_RED }, 80.0, 1.0); }
    let y = r.min.y + 7.0 + (ct.len() as f32 + 0.5) * cao; da::vua(ui, r.min.x + 14.0, y, cuoi, 13.5, C_GOLD, w - 90.0, 0.0); da::vua(ui, r.max.x - 14.0, y, &format!("{}%", tong.round()), 16.0, C_GOLD, 80.0, 1.0);
}
/// phản ứng ngũ hành và các trạng thái trong trận
pub fn so_tay(ui: &mut eg::Ui) {
    h2(ui, "Phản ứng ngũ hành"); note(ui, "Trạng thái trên người địch gặp tuyệt kỹ của hành mà nó sinh ra thì bùng lên. Xếp đội có hai hệ tương sinh là dễ gặp nhất.");
    for (ten, a, b, d) in chieu::PU { let l = da::the_hinh(ui, 56.0, 40.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new(ten).size(14.5).color(c32(hex(vs(&t("LE")[b][1]))))); note(ui, &format!("{}.", d)); }); let cat = ui.clip_rect(); da::hinh(cat, &format!("le_{}", a), l.anh.min.x + 15.0, l.anh.center().y, 30.0, 1.0, 0.0); da::hinh(cat, &format!("le_{}", b), l.anh.max.x - 15.0, l.anh.center().y, 30.0, 1.0, 0.0); }
    h2(ui, "Trạng thái trong trận"); note(ui, "Viền đỏ là trạng thái xấu, viền xanh là trạng thái tốt. Choáng, đóng băng, cấm chiêu lặp lại liên tục thì mỗi lần một ngắn hơn.");
    for (j, (k, ten, d)) in chieu::TT_TEN.iter().enumerate() { let l = da::the_hinh(ui, 36.0, 36.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new(*ten).size(14.0).color(if j < 10 { C_RED } else { C_GREEN })); note(ui, d); }); da::hinh_ch(ui.clip_rect(), k, l.anh.center().x, l.anh.center().y, 34.0, WHITE, false); }
}
fn t_(k: &str) -> &'static Value { t(k) }
/// viết hoa chữ đầu câu
fn hoa_dau(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str()) }
