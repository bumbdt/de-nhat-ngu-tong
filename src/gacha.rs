// Linh Noãn Đài: quay trứng (gacha), gom noãn trùng, ghép hai noãn giống nhau, ép phẩm cho đệ tử; và chỉ chỗ kiếm món còn thiếu.
// Noãn quay ra nằm trong kho theo "loài|phẩm" (State.kn), không chiếm chỗ hồ. Muốn nuôi thì ấp, muốn nâng phẩm thì giữ làm đôi.
use super::*;
use crate::da::{self, rgb, K};
use crate::economy::{good_name, CU, GT, U};
use crate::more::LAMP;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// tỉ lệ từng phẩm khi quay bằng linh thạch; quay bằng ngọc dùng LAMP
pub const TI_DA: [f64; 7] = [46.0, 32.0, 15.0, 5.3, 1.4, 0.28, 0.02];
pub const NGOC: f64 = 10.0;
/// quay bằng linh thạch có hạn mỗi ngày
pub const DA_NGAY: u32 = 30;
/// chắc chắn: cứ mười lượt có Thánh phẩm trở lên, tám mươi lượt có Đế phẩm trở lên
pub const CHAC: (u32, usize) = (10, 2); pub const CHAC2: (u32, usize) = (80, 4);
/// phần cơ hội ra đúng loài đang nhắm
pub const NHAM: f64 = 0.5;
/// ép phẩm r lên r+1: tỉ lệ gốc, yêu hồn và yêu đan phẩm r, linh thạch (nhân với U[r]). Hỏng một lần thì lần sau thêm 10%
pub const EP: [(f64, i64, i64, f64); 6] = [(90.0, 1, 4, 25.0), (75.0, 2, 8, 25.0), (60.0, 3, 12, 25.0), (45.0, 4, 16, 25.0), (30.0, 6, 22, 500.0), (18.0, 8, 30, 500.0)];
pub const EP_THEM: f64 = 10.0;

fn khoa(k: &str, r: usize) -> String { format!("{}|{}", k, r) }
/// giống không quay ra được: thần thú phải tự tìm
fn quay_duoc(k: &str) -> bool { vs(&sp(k)["src"]) != "mu" }
/// giá một lượt quay bằng linh thạch theo giới đang ở: (giá, loại tiền)
pub fn gia_da(t: usize) -> (f64, usize) { let t = t.min(6); (U[t] * if t < 4 { 10.0 } else { 100.0 }, GT[t]) }
/// ghép hai noãn phẩm r: (giá, loại tiền)
pub fn gia_noan(r: usize) -> (f64, usize) { (U[r] * if r < 4 { 5.0 } else { 60.0 }, GT[r]) }

impl State {
    pub fn kn_co(&self, k: &str, r: usize) -> u32 { self.kn.get(&khoa(k, r)).copied().unwrap_or(0) }
    pub fn kn_them(&mut self, k: &str, r: usize, n: i64) { let q = khoa(k, r); let v = self.kn.get(&q).copied().unwrap_or(0) as i64 + n; if v > 0 { self.kn.insert(q, v as u32); } else { self.kn.remove(&q); } }
    /// kho noãn: (loài, phẩm, số viên), phẩm cao đứng trước
    pub fn kn_ds(&self) -> Vec<(String, usize, u32)> { let mut l: Vec<_> = self.kn.iter().filter_map(|(q, n)| { let (k, r) = q.split_once('|')?; Some((k.to_string(), r.parse().ok()?, *n)) }).filter(|x: &(String, usize, u32)| crate::data::sp_keys().contains(&x.0.as_str())).collect(); l.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)).then(a.0.cmp(&b.0))); l }
    /// loài đang có trong tông mà quay ra được, để chọn làm đích
    pub fn ga_loai(&self) -> Vec<String> { let mut l: Vec<String> = vec![]; for id in &self.team { if let Some(i) = self.find(id) { l.push(self.fish[i].k.clone()); } } l.extend(self.fish.iter().map(|f| f.k.clone())); let mut o: Vec<String> = vec![]; for k in l { if quay_duoc(&k) && !o.contains(&k) { o.push(k); } } o }
    pub fn ga_da_con(&self) -> u32 { DA_NGAY.saturating_sub(self.day.ok.get("ga").copied().unwrap_or(0) as u32) }
    /// quay n lượt. da: trả bằng linh thạch
    pub fn ga_quay(&mut self, da: bool, n: u32) -> Result<Vec<(String, usize)>, String> {
        if da { let (x, g) = gia_da(self.max_tier()); if self.ga_da_con() < n { return Err("Hôm nay hết lượt quay bằng linh thạch, mai lại có.".into()); } if !self.pay_l(x * n as f64, g) { return Err(format!("Cần {} {}.", fmt_num(x * n as f64), CU[g])); } *self.day.ok.entry("ga".into()).or_insert(0) += n as u8; }
        else { let x = NGOC * n as f64; if self.ngoc < x { return Err(format!("Cần {} ngọc.", x)); } self.ngoc -= x; }
        let ti = if da { TI_DA } else { LAMP }; let thuong: Vec<String> = crate::data::sp_keys().into_iter().filter(|k| quay_duoc(k) && vs(&sp(k)["src"]) != "sk").map(String::from).collect(); let hiem: Vec<String> = crate::data::sp_keys().into_iter().filter(|k| vs(&sp(k)["src"]) == "sk").map(String::from).collect();
        let mut o = vec![];
        for _ in 0..n {
            self.pity += 1; self.pk += 1; let mut q = r() * 100.0; let mut p = 0; while p < 6 { q -= ti[p]; if q < 0.0 { break; } p += 1; }
            if self.pity >= CHAC.0 { p = p.max(CHAC.1); } if self.pk >= CHAC2.0 { p = p.max(CHAC2.1); } if p >= CHAC.1 { self.pity = 0; } if p >= CHAC2.1 { self.pk = 0; }
            let nham = !self.gn.is_empty() && quay_duoc(&self.gn) && r() < NHAM;
            let k = if nham { self.gn.clone() } else { let l = if p >= 4 && r() < 0.35 { &hiem } else { &thuong }; l[(r() * l.len() as f64) as usize % l.len()].clone() };
            self.kn_them(&k, p, 1); o.push((k, p));
        }
        self.st_add("gacha", n as f64); Ok(o)
    }
    /// ghép hai noãn giống hệt nhau thành một viên phẩm cao hơn
    pub fn kn_ghep(&mut self, k: &str, r: usize) -> Result<(), String> { if r >= 6 { return Err("Tiên phẩm đã là cao nhất.".into()); } if self.kn_co(k, r) < 2 { return Err("Cần hai viên giống hệt nhau.".into()); } let (x, g) = gia_noan(r); if !self.pay_l(x, g) { return Err(format!("Cần {} {}.", fmt_num(x), CU[g])); } self.kn_them(k, r, -2); self.kn_them(k, r + 1, 1); Ok(()) }
    /// lấy một viên trong kho ra ấp, nở ngay
    pub fn kn_ap(&mut self, k: &str, r: usize) -> Result<usize, String> { if self.kn_co(k, r) == 0 { return Err("Không còn viên này.".into()); } if !self.fish_room() || !self.room() { return Err("Các hồ hết chỗ. Tiễn bớt đệ tử hoặc mở thêm hồ.".into()); } self.kn_them(k, r, -1); self.egg1(k, r, "Linh Noãn Đài"); if let Some(e) = self.eggs.last_mut() { e.t = 0.0; } Ok(self.eggs.len() - 1) }

    // ---------- ép phẩm ----------
    /// con khác giống hệt (cùng loài, cùng phẩm) đang rảnh, con yếu nhất
    pub fn ep_doi(&self, i: usize) -> Option<usize> { let f = &self.fish[i]; (0..self.fish.len()).filter(|&j| { let g = &self.fish[j]; j != i && g.k == f.k && g.rk() == f.rk() && !self.team.contains(&g.id) && !crate::more::away(g) && g.eq.is_empty() }).min_by_key(|&j| self.fish[j].lv) }
    /// nguyên liệu: loại, phẩm, số cần
    pub fn ep_can(&self, i: usize) -> Vec<(&'static str, usize, i64)> { let r = self.fish[i].rk(); if r >= 6 { return vec![]; } vec![("hon", r, EP[r].1), ("yd", r, EP[r].2)] }
    pub fn ep_gia(r: usize) -> (f64, usize) { (U[r] * EP[r].3, GT[r]) }
    pub fn ep_ti(&self, i: usize) -> f64 { let f = &self.fish[i]; if f.rk() >= 6 { return 0.0; } (EP[f.rk()].0 + EP_THEM * self.ep.get(&f.id).copied().unwrap_or(0) as f64).min(100.0) }
    /// ép phẩm: con được giữ là con i, còn nguyên cấp và đồ. Được thì mất noãn (hoặc con) trùng, hỏng thì chỉ mất nguyên liệu và linh thạch
    pub fn ep_lam(&mut self, i: usize) -> Result<bool, String> {
        let (id, k, r) = { let f = &self.fish[i]; (f.id.clone(), f.k.clone(), f.rk()) }; if r >= 6 { return Err("Đã là Tiên phẩm.".into()); }
        if crate::more::away(&self.fish[i]) { return Err("Gọi nó về đã.".into()); }
        let noan = self.kn_co(&k, r) > 0; let doi = self.ep_doi(i).map(|j| self.fish[j].id.clone()); if !noan && doi.is_none() { return Err(format!("Cần thêm một {} {} nữa.", sp_name(&k), rk_name(r))); }
        let can = self.ep_can(i); let mut lay = vec![]; for (a, t, n) in &can { match self.vk_lay(a, *t, *n) { Some(l) => lay.extend(l.into_iter().map(|(u, m)| (*a, u, m))), None => return Err(format!("Thiếu {}.", good_name(a, *t))) } }
        let (x, g) = State::ep_gia(r); let ti = self.ep_ti(i); if !self.pay_l(x, g) { return Err(format!("Cần {} {}.", fmt_num(x), CU[g])); }
        for (a, u, m) in lay { self.put(a, u, -m); }
        if macroquad::rand::gen_range(0.0, 100.0) >= ti { *self.ep.entry(id).or_insert(0) += 1; return Ok(false); }
        self.ep.remove(&id); if noan { self.kn_them(&k, r, -1); } else if let Some(j) = doi.and_then(|d| self.find(&d)) { let d = self.fish.remove(j).id; for q in self.qd.iter_mut() { if q.g == d { q.g.clear(); } } self.mo.m.retain(|x| *x != d); }
        if let Some(j) = self.find(&id) { self.nang_pham(j); } self.st_add("ep", 1.0); self.push_mods(); Ok(true)
    }
    fn nang_pham(&mut self, j: usize) {
        let k = self.fish[j].k.clone(); if self.fish[j].g.is_none() { self.egg1(&k, 0, ""); let g = self.eggs.pop().and_then(|e| e.g); self.fish[j].g = g; }
        let f = &mut self.fish[j]; if let Some(g) = f.g.as_mut() { g.r = (g.r + 1).min(6); g.z = ((g.z + 0.05) * 100.0).round() / 100.0; g.nm = vs(&t("VAR")[g.r][macroquad::rand::gen_range(0, 4)]).into(); } for v in f.s.iter_mut() { *v += 8.0; }
    }
}

/// kiếm món này ở đâu: (câu chỉ chỗ, trang mở)
pub fn cho_kiem(k: &str) -> (&'static str, Panel) {
    match k { "thao" => ("Trồng ở Dược viên", Panel::Garden), "khoang" => ("Đào ở Khoáng mạch", Panel::Mine), "yd" => ("Rơi ở Vượt ải và Lịch luyện", Panel::Pass), "hon" => ("Trùm Lịch luyện và boss rơi ra", Panel::Hunt), "noan" => ("Quay ở Linh Noãn Đài", Panel::Den), _ => ("Đổi ở Tiền trang", Panel::Bank) }
}
impl App {
    /// mỗi món còn thiếu một dòng: thiếu bao nhiêu, kiếm ở đâu, nút đi tới. Trả về true nếu vừa chuyển trang
    pub fn chi_cho(&mut self, ui: &mut eg::Ui, can: &[(&str, usize, i64)]) -> bool {
        for (k, t, n) in can { let co = self.st.vk_co_(k, *t); if co >= *n { continue; } if self.dong_cho(ui, k, &format!("{}{}", k, t), &format!("Thiếu {} {}", n - co, good_name(k, *t))) { return true; } } false
    }
    fn dong_cho(&mut self, ui: &mut eg::Ui, k: &str, bt: &str, cau: &str) -> bool {
        let (o, p) = cho_kiem(k); let l = da::the_hinh(ui, 40.0, 40.0, da::THE, Some((rgb(0x3a2a26), rgb(0x1c1614))), &[("Đi tới", true, K::Xanh)], false, |ui| { ui.label(RichText::new(cau).size(13.8)); note(ui, &format!("{}.", o)); });
        da::hinh(ui.clip_rect(), bt, l.anh.center().x, l.anh.center().y, 38.0, 1.0, 0.0); if l.nut.is_some() { sfx("tap"); self.open(p); return true; } false
    }
    /// thẻ ép phẩm trong hồ sơ cá
    pub fn the_ep(&mut self, ui: &mut eg::Ui, i: usize) {
        let f = self.st.fish[i].clone(); let r = f.rk(); if r >= 6 { return; } h2(ui, "Ép phẩm");
        let (x, g) = State::ep_gia(r); let noan = self.st.kn_co(&f.k, r); let doi = self.st.ep_doi(i).map(|j| self.st.fish[j].n.clone()); let can = self.st.ep_can(i); let du_l = can.iter().all(|(k, t, n)| self.st.vk_co_(k, *t) >= *n); let du_d = noan > 0 || doi.is_some(); let du_x = self.st.bal(g) >= x; let ti = self.st.ep_ti(i); let hong = self.st.ep.get(&f.id).copied().unwrap_or(0);
        let chac = self.sell_confirm.as_ref().map_or(false, |c| c.0 == format!("ep{}", f.id)); let mat_ca = noan == 0 && doi.is_some();
        let l = da::the_hinh(ui, 78.0, 62.0, da::VANG, Some((mix(rgb(0x1f3d45), rk_color(r + 1), 0.24), rgb(0x12262b))), &[(if chac && mat_ca { "Chắc chưa?" } else { "Ép phẩm" }, du_l && du_d && du_x, K::Vang)], false, |ui| {
            ui.label(RichText::new(format!("{} lên {}", rk_name(r), rk_name(r + 1))).size(15.0).color(c32(mix(rk_color(r + 1), WHITE, 0.35)))); da::dong(ui, &[("u_ok", format!("Thành công {:.0}%", ti)), (xu_bt(g), fmt_num(x))], 12.8, if ti >= 60.0 { C_GREEN } else { C_GOLD });
            can_do(ui, &can.iter().map(|(k, t, n)| (format!("{}{}", k, t), self.st.vk_co_(k, *t), *n)).collect::<Vec<_>>());
        });
        self.ca_tai(ui.clip_rect(), l.anh, &f, 1.0);
        note(ui, &if noan > 0 { format!("Dùng 1 linh noãn {} {}, trong kho có {}.", sp_name(&f.k), rk_name(r), noan) } else if let Some(d) = &doi { format!("Sẽ hòa {} vào, {} biến mất.", d, d) } else { format!("Cần một {} {} nữa.", sp_name(&f.k), rk_name(r)) });
        note(ui, &format!("{} giữ nguyên cấp, pháp bảo và skin. Hỏng thì mất nguyên liệu và linh thạch, noãn trùng còn nguyên, lần sau thêm {:.0}%{}.", f.n, EP_THEM, if hong > 0 { format!(" (đã hỏng {} lần)", hong) } else { String::new() }));
        if l.nut.is_some() {
            if mat_ca && !chac { sfx("tap"); self.sell_confirm = Some((format!("ep{}", f.id), 5.0)); return; } self.sell_confirm = None;
            match self.st.ep_lam(i) { Ok(true) => { sfx("bloom"); sfx("rare"); nhatky::tin(format!("Ép phẩm {} lên {}", f.k, r + 1)); self.say(format!("{} lên {}!", f.n, rk_name(r + 1))); } Ok(false) => { sfx("magic"); nhatky::tin(format!("Ép phẩm {} hỏng ở {}", f.k, r)); self.say(format!("Chưa thành. Lần sau tỉ lệ thêm {:.0}%.", EP_THEM)); } Err(m) => self.say(m) } self.st.save(); return;
        }
        if !du_d && self.dong_cho(ui, "noan", "noan", &format!("Thiếu {} {}", sp_name(&f.k), rk_name(r))) { if quay_duoc(&f.k) { self.st.gn = f.k.clone(); } return; }
        if self.chi_cho(ui, &can) { return; } if !du_x { self.dong_cho(ui, "tien", xu_bt(g), &format!("Thiếu {} {}", fmt_num((x - self.st.bal(g)).ceil()), CU[g])); }
    }
    /// trang Linh Noãn Đài
    pub fn e_den(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); let w = ui.available_width(); let h = 236.0; let dang = self.ga_kq.clone(); let t1 = self.t; let nay = self.ga_t; let pity = self.st.pity.min(10) as f32 / 10.0;
        let cao = dang.iter().map(|x| x.1).max().unwrap_or(0); let mc = rk_color(cao); let het = nay + 0.35 + 0.16 * dang.len() as f32; let co = !dang.is_empty();
        let o = self.eg_draw(ui, w, h, Box::new(move |g: &Gfx, t: f32, o: eg::Pos2| {
            let (cx, by) = (o.x + w / 2.0, o.y + h - 26.0); g.san(phong::VUNG + 4, o.x, o.y, w, h, t, 0x7c6a98); g.fx_star(cx, by - 70.0, 250.0, alpha(if co { mc } else { hex("#ffb84a") }, 0.22 + 0.14 * pity)); g.fx_circle(cx, by, 150.0, 0.22, alpha(hex("#ffd88a"), 0.8));
            if !co { for j in 0..5 { let a = t * 0.5 + j as f32 * 1.2566; let (x, y) = (cx + a.cos() * 104.0, by - 62.0 + a.sin() * 24.0); let c = rk_color(j + 2); g.fx_quang(x, y, 40.0, alpha(c, 0.55)); g.bt("noan", x, y + (t * 1.7 + j as f32).sin() * 4.0, 44.0 + 9.0 * a.sin(), 1.0, 0.0); } }
            g.khung(o.x, o.y, w, h);
        }));
        // kết quả: từng ô lật lần lượt
        if co { let n = dang.len(); let cot = if n == 1 { 1 } else { 5 }; let b = if n == 1 { 128.0 } else { (w - 24.0) / 5.0 }; let hg = n.div_ceil(cot); let x0 = o.x + (w - b * cot as f32) / 2.0; let y0 = o.y + (h - hg as f32 * (b + 4.0)) / 2.0; let cat = ui.clip_rect();
            for (j, (k, r)) in dang.iter().enumerate() { let c = eg::Rect::from_min_size(eg::pos2(x0 + (j % cot) as f32 * b + 3.0, y0 + (j / cot) as f32 * (b + 4.0)), eg::vec2(b - 6.0, b - 6.0)); let mo = t1 - nay - 0.35 - 0.16 * j as f32; let m = rk_color(*r);
                let (p, z, cot_y) = (c.center(), c.width(), c.max.y); let (tm, r6) = (rk_name(*r), *r); self.ov.push((cat, Box::new(move |g: &Gfx, t| { if mo < 0.0 { let l = (t * 9.0 + j as f32).sin() * 2.0; g.fx_quang(p.x, p.y, z * 0.7, alpha(hex("#c9a6ff"), 0.35)); g.bt("noan", p.x + l, p.y, z * 0.66, 1.0, 0.0); return; } g.rrect(p.x - z / 2.0, p.y - z / 2.0, z, z, 9.0, alpha(m, 0.95)); g.rrect(p.x - z / 2.0 + 2.0, p.y - z / 2.0 + 2.0, z - 4.0, z - 4.0, 7.5, mix(hex("#12202c"), m, 0.22)); g.fx_quang(p.x, p.y, z * (0.42 + r6 as f32 * 0.03), alpha(m, 0.45)); g.text_c(tm.trim_end_matches(" phẩm"), p.x, cot_y - 6.0, 12.0, mix(m, WHITE, 0.55)); }))); if mo < 0.0 { continue; }
                self.ca_tai(cat, eg::Rect::from_min_max(c.min + eg::vec2(2.5, 1.0), c.max - eg::vec2(2.5, 12.0)), &Fish::new(k), 1.0);
                let sang = (1.0 - mo * 1.6).max(0.0); if sang > 0.0 || *r >= 4 { let (p, z) = (c.center(), b * (0.9 + *r as f32 * 0.14)); let a = (sang * 0.9).max(if *r >= 4 { 0.22 } else { 0.0 }); self.ov.push((cat, Box::new(move |g: &Gfx, _| g.fx_quang(p.x, p.y, z * 1.3, alpha(m, a * 0.7))))); } }
        }
        let quay = co && t1 < het; let mut chay: Option<(bool, u32)> = None; let nua = (w - 8.0) / 2.0; let (gx, gg) = gia_da(self.st.max_tier()); let con = self.st.ga_da_con();
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 8.0; for n in [1u32, 10] { if da::nut(ui, &format!("Quay {}\n{} ngọc", n, NGOC * n as f64), K::Vang, eg::vec2(nua, 52.0), !quay && self.st.ngoc >= NGOC * n as f64, None) { chay = Some((false, n)); } } });
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 8.0; for n in [1u32, 10] { if da::nut(ui, &format!("Quay {}\n{} {}", n, fmt_num(gx * n as f64), CU[gg]), K::Xanh, eg::vec2(nua, 52.0), !quay && con >= n && self.st.bal(gg) >= gx * n as f64, None) { chay = Some((true, n)); } } });
        note(ui, &format!("Quay bằng linh thạch còn {}/{} lượt hôm nay.", con, DA_NGAY));
        if let Some((d, n)) = chay { match self.st.ga_quay(d, n) { Ok(l) => { sfx("magic"); let m = l.iter().map(|x| x.1).max().unwrap_or(0); if m >= 3 { sfx("rare"); } nhatky::tin(format!("Quay noãn {} lượt, cao nhất phẩm {}", n, m)); self.ga_kq = l; self.ga_t = self.t; self.st.save(); } Err(m) => self.say(m) } return; }
        da::thanh(ui, w, 16.0, pity, rgb(0x7a46c8), &format!("Còn {} lượt chắc chắn Thánh phẩm trở lên", CHAC.0 - self.st.pity.min(CHAC.0 - 1))); da::thanh(ui, w, 16.0, self.st.pk.min(CHAC2.0) as f32 / CHAC2.0 as f32, rgb(0xa8741a), &format!("Còn {} lượt chắc chắn Đế phẩm trở lên", CHAC2.0 - self.st.pk.min(CHAC2.0 - 1)));
        // nhắm loài
        h2(ui, "Nhắm loài"); note(ui, "Chọn loài của đệ tử muốn nâng phẩm, một nửa số noãn sẽ ra đúng loài đó."); let ds = self.st.ga_loai(); let mut chon = None;
        da::luoi(ui, 5, ds.len(), 66.0, |ui, j, r| { let on = self.st.gn == ds[j]; let cat = ui.clip_rect(); da::khoi(cat, r, if on { da::VANG } else { da::THE }, rgb(0x1f3d45), rgb(0x12262b)); let f = Fish::new(&ds[j]); self.ca_tai(cat, eg::Rect::from_min_max(r.min + eg::vec2(3.0, 3.0), r.max - eg::vec2(3.0, 17.0)), &f, 1.0); da::vua(ui, r.center().x, r.max.y - 10.0, &sp_name(&ds[j]), 10.5, if on { C_GOLD } else { C_DIM }, r.width() - 4.0, 0.5); if ui.interact(r, ui.id().with(("nham", j)), eg::Sense::click()).clicked() { chon = Some(j); } });
        if let Some(j) = chon { sfx("tap"); self.st.gn = if self.st.gn == ds[j] { String::new() } else { ds[j].clone() }; self.st.save(); }
        // kho noãn
        let kho = self.st.kn_ds(); h2(ui, &format!("Kho noãn ({})", kho.iter().map(|x| x.2).sum::<u32>())); if kho.is_empty() { note(ui, "Noãn quay ra nằm ở đây, không chiếm chỗ hồ."); } else { note(ui, "Ấp để nuôi. Hai viên giống hệt nhau ghép được một viên phẩm cao hơn. Giữ lại viên trùng loài, trùng phẩm với đệ tử để ép phẩm ở hồ sơ cá, thẻ Chỉ số."); }
        for (k, r, n) in kho.into_iter().take(40) {
            let (x, g) = gia_noan(r); let gh = format!("Ghép 2\n{} {}", fmt_num(x), CU[g]); let mut nut = vec![("Ấp", self.st.fish_room() && self.st.room(), K::Xanh)]; if r < 6 { nut.push((gh.as_str(), n >= 2 && self.st.bal(g) >= x, K::Vang)); }
            let hop = self.st.fish.iter().filter(|f| f.k == k && f.rk() == r).max_by_key(|f| f.lv).map(|f| f.n.clone()); let l = da::the_hinh(ui, 56.0, 52.0, da::THE, Some((mix(rgb(0x1f3d45), rk_color(r), 0.16), rgb(0x12262b))), &nut, false, |ui| { ui.label(RichText::new(format!("{} x{}", sp_name(&k), n)).size(14.2)); ui.label(RichText::new(rk_name(r)).size(12.8).color(c32(mix(rk_color(r), WHITE, 0.35)))); if let Some(m) = &hop { if r < 6 { note(ui, &format!("Ép phẩm được cho {}.", m)); } } });
            let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, rk_color(r), rk_color(r)); self.ca_tai(cat, l.anh.shrink(2.5), &Fish::new(&k), 1.0);
            match l.nut { Some(0) => { match self.st.kn_ap(&k, r) { Ok(i) => { self.hatch(i); } Err(m) => self.say(m) } return; } Some(_) => { match self.st.kn_ghep(&k, r) { Ok(()) => { sfx("bloom"); self.say(format!("Được 1 linh noãn {} {}.", sp_name(&k), rk_name(r + 1))); self.st.save(); } Err(m) => self.say(m) } return; } None => {} }
        }
        h2(ui, "Tỉ lệ mỗi lượt"); for (ten, ti) in [("Ngọc", LAMP), ("Linh thạch", TI_DA)] { note(ui, ten); da::hang(ui, 18.0, true, |ui| { ui.spacing_mut().item_spacing = eg::vec2(4.0, 4.0); for (n, v) in ti.iter().enumerate() { da::vien(ui, &format!("{} {}%", rk_name(n).replace(" phẩm", ""), v.to_string().replace('.', ",")), rk_color(n)); } }); }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn ti_le_du_tram() { for l in [LAMP, TI_DA] { assert!((l.iter().sum::<f64>() - 100.0).abs() < 1e-6); } }
    #[test]
    fn quay_co_chac_chan() {
        let mut s = State::default(); s.ngoc = 1e6; s.gn = "koi".into(); let mut khong2 = 0; let mut khong4 = 0; let mut koi = 0; let mut n = 0;
        for _ in 0..200 { for (k, r) in s.ga_quay(false, 10).unwrap() { n += 1; if r >= 2 { khong2 = 0; } else { khong2 += 1; } if r >= 4 { khong4 = 0; } else { khong4 += 1; } assert!(khong2 < 10 && khong4 < 80); assert_ne!(vs(&sp(&k)["src"]), "mu"); if k == "koi" { koi += 1; } } }
        assert!((0.44..0.60).contains(&(koi as f64 / n as f64))); assert_eq!(s.kn.values().sum::<u32>(), 2000); assert_eq!(s.ngoc, 1e6 - 20000.0);
        let mut s = State::default(); s.xu = 1e9; for _ in 0..3 { s.ga_quay(true, 10).unwrap(); } assert!(s.ga_quay(true, 1).is_err());
    }
    #[test]
    fn ghep_noan_va_ep_pham() {
        let mut s = State::default(); s.xu = 1e9; for g in 1..4 { s.add_l(1e9, g); } s.kn_them("koi", 0, 2); s.kn_ghep("koi", 0).unwrap(); assert_eq!((s.kn_co("koi", 0), s.kn_co("koi", 1)), (0, 1)); assert!(s.kn_ghep("koi", 1).is_err());
        let mut f = Fish::new("koi"); f.id = "a".into(); f.lv = 55; f.cg = 5; s.fish = vec![f]; assert!(s.ep_lam(0).is_err()); for r in 0..7 { s.put("hon", r, 999); s.put("yd", r, 9999); }
        for r in 0..6 { s.kn_them("koi", r, 1); let mut lan = 0; loop { lan += 1; assert!(lan < 12); let c = s.kn_co("koi", r); if s.ep_lam(0).unwrap() { assert_eq!(s.kn_co("koi", r), c - 1); break; } assert_eq!(s.kn_co("koi", r), c); } assert_eq!(s.fish[0].rk(), r + 1); }
        assert_eq!((s.fish[0].lv, s.fish[0].cg), (55, 5)); assert!(s.ep_lam(0).is_err());
        // không có noãn thì hòa con trùng ngoài đội
        let mk = |id: &str| { let mut f = Fish::new("he"); f.id = id.into(); f }; s.fish = vec![mk("x"), mk("y")]; s.team = vec!["x".into()]; while !s.ep_lam(0).unwrap() {} assert_eq!(s.fish.len(), 1); assert_eq!(s.fish[0].id, "x");
    }
}
