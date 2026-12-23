// Giao diện bảng bằng egui: khung bảng, chủ đề màu, các ô thông dụng, và các bảng đã chuyển sang.
// Hình tự vẽ (cá, trợ thủ…) trong bảng egui: chừa chỗ bằng egui rồi vẽ đè bằng macroquad sau khi egui vẽ xong.
use super::*;
use egui_macroquad::egui as eg;
use eg::{Color32, RichText};

pub const C_GOLD: Color32 = Color32::from_rgb(232, 200, 120);
pub const C_INK: Color32 = Color32::from_rgb(230, 236, 230);
pub const C_DIM: Color32 = Color32::from_rgb(150, 170, 168);
pub const C_CARD: Color32 = Color32::from_rgb(22, 40, 44);
pub const C_PANEL: Color32 = Color32::from_rgb(12, 24, 27);
pub const C_GREEN: Color32 = Color32::from_rgb(143, 224, 172);
pub const C_RED: Color32 = Color32::from_rgb(255, 130, 120);
pub fn c32(c: Color) -> Color32 { Color32::from_rgba_unmultiplied((c.r * 255.0) as u8, (c.g * 255.0) as u8, (c.b * 255.0) as u8, (c.a * 255.0) as u8) }

/// cài phông chữ và màu cho egui (gọi một lần)
pub fn setup(ctx: &eg::Context) {
    let mut fd = eg::FontDefinitions::default();
    fd.font_data.insert("vn".into(), std::sync::Arc::new(eg::FontData::from_static(include_bytes!("../assets/DejaVuSans.ttf"))));
    fd.font_data.insert("serif".into(), std::sync::Arc::new(eg::FontData::from_static(include_bytes!("../assets/DejaVuSerif-Bold.ttf"))));
    for f in [eg::FontFamily::Proportional, eg::FontFamily::Monospace] { fd.families.entry(f).or_default().insert(0, "vn".into()); }
    fd.families.insert(eg::FontFamily::Name("serif".into()), vec!["serif".into(), "vn".into()]);
    ctx.set_fonts(fd);
    let mut v = eg::Visuals::dark();
    v.panel_fill = C_PANEL; v.window_fill = C_PANEL; v.extreme_bg_color = Color32::from_rgb(8, 16, 18);
    v.override_text_color = Some(C_INK);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(40, 66, 70); v.widgets.inactive.bg_fill = Color32::from_rgb(40, 66, 70);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(56, 88, 92); v.widgets.hovered.bg_fill = Color32::from_rgb(56, 88, 92);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(150, 116, 52); v.widgets.active.bg_fill = Color32::from_rgb(150, 116, 52);
    v.selection.bg_fill = Color32::from_rgb(150, 116, 52); v.selection.stroke = eg::Stroke::new(1.0, C_GOLD);
    let r = eg::CornerRadius::same(9);
    v.widgets.inactive.corner_radius = r; v.widgets.hovered.corner_radius = r; v.widgets.active.corner_radius = r; v.widgets.noninteractive.corner_radius = r;
    v.widgets.noninteractive.bg_stroke = eg::Stroke::NONE;
    // điện thoại không có con trỏ: sau khi nhấc tay egui vẫn coi ngón tay đang "rê" trên nút cuối cùng,
    // nên trạng thái rê phải trông y như lúc thường (không viền, không phình, cùng màu)
    v.widgets.hovered = v.widgets.inactive.clone();
    v.widgets.inactive.bg_stroke = eg::Stroke::NONE; v.widgets.hovered.bg_stroke = eg::Stroke::NONE; v.widgets.active.bg_stroke = eg::Stroke::NONE;
    v.widgets.hovered.expansion = 0.0; v.widgets.active.expansion = 0.0;
    ctx.set_visuals(v);
    ctx.style_mut(|st| {
        use eg::{FontId, TextStyle};
        st.text_styles.insert(TextStyle::Body, FontId::proportional(14.5));
        st.text_styles.insert(TextStyle::Button, FontId::proportional(14.5));
        st.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
        st.text_styles.insert(TextStyle::Heading, FontId::new(18.0, eg::FontFamily::Name("serif".into())));
        st.spacing.button_padding = eg::vec2(12.0, 8.0);
        st.spacing.item_spacing = eg::vec2(8.0, 7.0);
        st.spacing.interact_size.y = 34.0;
        st.spacing.scroll = eg::style::ScrollStyle::thin();
        // chữ không bôi chọn được: kéo trên chữ là cuộn bảng, không bôi vàng
        st.interaction.selectable_labels = false;
    });
}

/// ghi lại nút egui đang hiện để bot tự chơi bấm được
pub fn reg(r: &eg::Response, label: &str, on: bool) { if r.clicked() { crate::nhatky::bam(label); } if on && r.rect.min.y < 2000.0 { let c = r.rect; super::note_btn(c.min.x, c.min.y, c.width(), c.height(), label, false); } }
// ---------- ô thông dụng ----------
pub fn h2(ui: &mut eg::Ui, t: &str) { ui.add_space(4.0); ui.label(RichText::new(t).color(C_GOLD).size(16.0).strong()); }
pub fn note(ui: &mut eg::Ui, t: &str) { ui.label(RichText::new(t).color(C_DIM).size(12.5)); }
pub fn txt(ui: &mut eg::Ui, t: &str) { ui.label(RichText::new(t).size(14.0)); }
/// nút rộng hết bề ngang
pub fn wide(ui: &mut eg::Ui, t: &str, on: bool, hi: bool) -> bool {
    let mut b = eg::Button::new(RichText::new(t).size(15.0)).min_size(eg::vec2(ui.available_width(), 42.0));
    if hi { b = b.fill(Color32::from_rgb(150, 116, 52)); }
    let resp = ui.add_enabled(on, b); reg(&resp, t, on); let r = resp.clicked(); if r { sfx("tap"); } r
}
pub fn btn(ui: &mut eg::Ui, t: &str, on: bool, w: f32) -> bool {
    let resp = ui.add_enabled(on, eg::Button::new(RichText::new(t).size(13.5)).min_size(eg::vec2(w, 34.0))); reg(&resp, t, on); let r = resp.clicked(); if r { sfx("tap"); } r
}
/// hàng nút chọn một trong nhiều; trả về ô vừa bấm
pub fn chon(ui: &mut eg::Ui, ten: &[&str], cur: usize) -> Option<usize> {
    let mut kq = None; let n = ten.len() as f32; let w = (ui.available_width() - 6.0 * (n - 1.0)) / n;
    ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 6.0; for (i, t) in ten.iter().enumerate() { let r = ui.add(eg::Button::new(RichText::new(*t).size(13.0)).selected(i == cur).corner_radius(9).min_size(eg::vec2(w, 32.0))); reg(&r, t, true); if r.clicked() { sfx("tap"); kq = Some(i); } } }); kq
}
pub fn card<R>(ui: &mut eg::Ui, f: impl FnOnce(&mut eg::Ui) -> R) -> R {
    eg::Frame::NONE.fill(C_CARD).corner_radius(10).inner_margin(eg::Margin::symmetric(10, 8)).show(ui, |ui| { ui.set_width(ui.available_width()); f(ui) }).inner
}
/// một dòng: tiêu đề, mô tả, nút bên phải; trả về true khi bấm nút
pub fn row(ui: &mut eg::Ui, title: &str, sub: &str, lab: &str, on: bool) -> bool {
    card(ui, |ui| {
        let mut hit = false;
        ui.horizontal(|ui| {
            let bw = (ui.available_width() * 0.36).clamp(90.0, 130.0);
            ui.allocate_ui_with_layout(eg::vec2(ui.available_width() - bw - 8.0, 0.0), eg::Layout::top_down(eg::Align::Min), |ui| {
                ui.label(RichText::new(title).size(14.5));
                if !sub.is_empty() { note(ui, sub); }
            });
            ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { if !lab.is_empty() { hit = btn(ui, lab, on, bw); } });
        });
        hit
    })
}

/// hình vẽ đè sau egui
pub type Ov = Box<dyn Fn(&Gfx, f32)>;

/// mọi bảng đều dùng khung egui; bảng chưa chuyển thân thì vẽ thân kiểu cũ bên trong
pub fn is_eg(p: &Panel) -> bool { !matches!(p, Panel::None) }

impl App {
    fn eg_title(&self) -> String {
        match &self.panel {
            p if !matches!(p, Panel::Act | Panel::Log | Panel::Lau(_) | Panel::Quest | Panel::Ach | Panel::Ng | Panel::Ban | Panel::Nen | Panel::DongPhu | Panel::Realms | Panel::Ptb | Panel::Luu | Panel::Bank | Panel::Tui(_) | Panel::Don | Panel::Help | Panel::Update | Panel::Food | Panel::Market(_)) => self.panel_title(),
            Panel::Act => "Bản đồ tông môn".into(), Panel::Lau(i) => crate::bando::LAU[*i].n.into(), Panel::Quest => "Nhiệm vụ".into(), Panel::Ach => "Thành tựu".into(), Panel::Ng => "Nghiên cứu".into(),
            Panel::Ban => "Trợ thủ".into(), Panel::Nen => "Nền bể".into(), Panel::DongPhu => "Động phủ".into(), Panel::Realms => "Cảnh giới".into(),
            Panel::Ptb => "Phi Thăng Bảng".into(), Panel::Luu => "Sao lưu và mã quà".into(), Panel::Log => "Nhật ký lỗi".into(), Panel::Bank => "Tiền trang".into(), Panel::Tui(_) => "Túi đồ".into(),
            Panel::Don => "Thỉnh cầu các tông môn".into(), Panel::Help => "Cách chơi".into(), Panel::Update => "Cập nhật".into(), Panel::Food => "Chọn mồi".into(),
            Panel::Market(_) => "Khu chợ".into(), _ => String::new(),
        }
    }
    /// chừa ô vẽ cá trong egui
    fn eg_fish(&mut self, ui: &mut eg::Ui, f: &Fish, w: f32, h: f32, dim: f32) {
        let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover());
        let (k, lk) = (f.k.clone(), look(f)); let c = r.center() + eg::vec2(w * 0.09, 0.0); let sz = (h * 0.36).min(w * 0.255); let ph = f.x * 10.0;
        let clip = ui.clip_rect();
        if clip.intersects(r) { self.ov.push((clip, Box::new(move |g: &Gfx, t: f32| g.fish(&k, &lk, c.x, c.y, sz, 1.0, t + ph, 0.0, dim)))); }
    }
    fn eg_draw(&mut self, ui: &mut eg::Ui, w: f32, h: f32, f: Box<dyn Fn(&Gfx, f32, eg::Pos2)>) -> eg::Pos2 {
        let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover());
        let clip = ui.clip_rect(); let o = r.min;
        if clip.intersects(r) { self.ov.push((clip, Box::new(move |g: &Gfx, t: f32| f(g, t, o)))); }
        o
    }

    /// mỗi khung hình: bảng egui (nếu có) và hộp nhập chữ
    pub fn eg_frame(&mut self) {
        if !self.egui_ok { self.egui_ok = true; egui_macroquad::cfg(|ctx| setup(ctx)); }
        self.ov.clear();
        if self.panel == Panel::None { self.back.clear(); }
        let ppp = self.g.s;
        let show_panel = is_eg(&self.panel);
        let mut ask_res: Option<(bool, bool, bool)> = None;
        egui_macroquad::ui(|ctx| {
            ctx.set_pixels_per_point(ppp);
            if show_panel { self.eg_panel(ctx); }
            if self.ask.is_some() { ask_res = Some(self.eg_ask(ctx)); }
        });
        if show_panel || self.ask.is_some() {
            if self.ask.is_some() && !show_panel { draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.45)); }
            egui_macroquad::draw();
        }
        if self.ask.is_none() {
            let s = self.g.s; let t = self.t;
            for (clip, f) in &self.ov {
                unsafe { get_internal_gl().quad_gl.scissor(Some(((clip.min.x * s) as i32, (clip.min.y * s) as i32, (clip.width() * s) as i32, (clip.height() * s) as i32))); }
                f(&self.g, t);
            }
            unsafe { get_internal_gl().quad_gl.scissor(None); }
        }
        // phần vẽ kiểu cũ trong bảng
        if self.ask.is_none() { self.run_legs(); } else { self.legs.clear(); }
        if let Some((done, cancel, _)) = ask_res { self.ask_finish(done, cancel); }
    }

    fn eg_panel(&mut self, ctx: &eg::Context) {
        let (lw, lh) = (self.g.lw, self.g.lh);
        let rect = eg::Rect::from_min_size(eg::pos2(10.0, 50.0), eg::vec2(lw - 20.0, lh - 64.0));
        // chạm ra ngoài bảng thì đóng
        let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().map_or(false, |p| !rect.contains(p)));
        let back = ctx.input(|i| i.key_pressed(eg::Key::Escape)) || is_key_pressed(KeyCode::Back);
        let mut close = outside || back;
        let title = self.eg_title();
        eg::Area::new(eg::Id::new("bang")).fixed_pos(rect.min).order(eg::Order::Middle).show(ctx, |ui| {
            eg::Frame::NONE.fill(C_PANEL).corner_radius(16).inner_margin(eg::Margin::same(12)).show(ui, |ui| {
                ui.set_width(rect.width() - 24.0); ui.set_min_height(rect.height() - 24.0); ui.set_max_height(rect.height() - 24.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&title).color(C_GOLD).heading());
                    ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { if btn(ui, "Đóng", true, 70.0) { close = true; }
                        if let Panel::Info(id) = &self.panel { let n = self.st.fish.len(); if let (Some(i), true) = (self.st.find(id), n > 1) { ui.spacing_mut().item_spacing.x = 5.0; let mut toi = None; if btn(ui, "›", true, 36.0) { toi = Some((i + 1) % n); } if btn(ui, "‹", true, 36.0) { toi = Some((i + n - 1) % n); } if let Some(j) = toi { self.panel = Panel::Info(self.st.fish[j].id.clone()); } } } });
                });
                // các thẻ
                let tabs: Option<(Vec<&str>, u8)> = match &self.panel {
                    Panel::Market(t) => Some((vec!["Phù", "Trận", "Kinh", "Áo", "Đồ", "Noãn", "Chợ"], *t)),
                    Panel::Tui(t) => Some((vec!["Pháp bảo", "Đan dược", "Vật liệu"], *t)),
                    Panel::Food => Some((TN.to_vec(), self.ft as u8)),
                    Panel::Shop(t) => Some((vec!["Cá", "Thuốc", "Bể", "Rương, rèn"], *t)),
                    Panel::Info(_) => Some((vec!["Chăm sóc", "Chỉ số", "Tu luyện"], self.itab)),
                    Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade => Some((TN.to_vec(), self.stg as u8)),
                    _ => None,
                };
                if let Some((names, cur)) = tabs {
                    let n = names.len() as f32; let tw = (ui.available_width() - 4.0 * (n - 1.0)) / n;
                    ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 4.0;
                        for (i, l) in names.iter().enumerate() {
                            let on = !matches!(self.panel, Panel::Food | Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade) || i <= self.st.max_tier();
                            let resp = ui.add_enabled(on, eg::Button::new(RichText::new(*l).size(13.0)).selected(i as u8 == cur).corner_radius(9).min_size(eg::vec2(tw, 32.0))); reg(&resp, l, on);
                            if resp.clicked() {
                                sfx("tap");
                                match &self.panel { Panel::Market(_) => self.panel = Panel::Market(i as u8), Panel::Tui(_) => self.panel = Panel::Tui(i as u8), Panel::Food => self.ft = i, Panel::Shop(_) => self.panel = Panel::Shop(i as u8), Panel::Info(_) => self.itab = i as u8, Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade => self.stg = i, _ => {} }
                            }
                        } });
                }
                ui.add_space(4.0);
                // cuộn tự làm: egui trượt quá xa sau mỗi lần vuốt và còn trôi tiếp cả khi bảng đã đóng
                let key = format!("{:?}", self.panel);
                if key != self.slast { self.svel = 0.0; self.sdrag = false; self.slast = key.clone(); }
                let off0 = self.sv.get(&key).copied().unwrap_or(0.0);
                let out = eg::ScrollArea::vertical().auto_shrink([false, false]).id_salt(&key).drag_to_scroll(false).vertical_scroll_offset(off0).show(ui, |ui| {
                    ui.set_width(ui.available_width() - 6.0);
                    match self.panel.clone() {
                        Panel::Act => self.e_act(ui), Panel::Lau(i) => self.e_lau(ui, i), Panel::Quest => self.e_quest(ui), Panel::Ach => self.e_ach(ui), Panel::Ng => self.e_ng(ui),
                        Panel::Ban => self.e_ban(ui), Panel::Nen => self.e_nen(ui), Panel::DongPhu => self.e_dp(ui), Panel::Realms => self.e_realms(ui),
                        Panel::Ptb => self.e_ptb(ui), Panel::Luu => self.e_luu(ui), Panel::Log => self.e_log(ui), Panel::Bank => self.e_bank(ui), Panel::Tui(t) => self.e_tui(ui, t),
                        Panel::Don => self.e_don(ui), Panel::Help => self.e_help(ui), Panel::Update => self.e_update(ui), Panel::Food => self.e_food(ui),
                        Panel::Market(t) => self.e_market(ui, t),
                        Panel::Event => self.e_event(ui), Panel::Den => self.e_den(ui),
                        Panel::Hunt => self.e_hunt(ui), Panel::DeBa => self.e_deba(ui), Panel::Army(k) => self.e_army(ui, k), Panel::Worlds => self.e_worlds(ui),
                        Panel::Bag => self.e_bag(ui), Panel::Tower => self.e_tower(ui), Panel::Pass => self.e_pass(ui), Panel::Garden => self.e_garden(ui), Panel::Alchemy => self.e_alchemy(ui), Panel::Trade => self.e_trade(ui), Panel::Mine => self.e_mine(ui),
                        Panel::Shop(t) => self.e_shop(ui, t), Panel::List => self.e_list(ui), Panel::Breed => self.e_breed(ui), Panel::Hatched(id) => self.e_hatched(ui, &id),
                        Panel::Rank => self.e_rank(ui), Panel::Dex => self.e_dex(ui), Panel::Decide(i) => self.e_decide(ui, i), Panel::Tde => self.e_tde(ui), Panel::Xa => self.e_xa(ui),
                        _ => self.leg(ui, LegK::Body),
                    }
                    ui.add_space(16.0);
                });
                let max = (out.content_size.y - out.inner_rect.height()).max(0.0);
                let (down, pressed, origin, dy, dt, dragging) = ui.input(|i| (i.pointer.primary_down(), i.pointer.any_pressed(), i.pointer.press_origin(), i.pointer.delta().y, i.stable_dt.clamp(0.001, 0.1), i.pointer.is_decidedly_dragging()));
                let mut off = out.state.offset.y;
                if pressed { self.svel = 0.0; self.sdrag = false; }
                if down && origin.map_or(false, |p| out.inner_rect.contains(p)) {
                    if dragging { self.sdrag = true; }
                    if self.sdrag && !pressed { off -= dy; self.svel = self.svel * 0.6 + (-dy / dt) * 0.4; }
                } else {
                    if self.sdrag { self.sdrag = false; self.svel = self.svel.clamp(-2200.0, 2200.0); }
                    if self.svel != 0.0 {
                        off += self.svel * dt;
                        let fr = 3200.0 * dt;
                        self.svel = if self.svel.abs() <= fr { 0.0 } else { self.svel - fr * self.svel.signum() };
                        ui.ctx().request_repaint();
                    }
                }
                if off <= 0.0 || off >= max { off = off.clamp(0.0, max); if !self.sdrag { self.svel = 0.0; } }
                self.sv.insert(key, off);
            });
        });
        if close && self.ask.is_none() { self.panel = if outside { self.back.clear(); Panel::None } else { self.back.pop().unwrap_or(Panel::None) }; }
    }

    fn e_wallet(&self, ui: &mut eg::Ui) {
        let mut s = format!("{} hạ thạch, {} ngọc", fmt_num(self.st.xu.floor()), fmt_num(self.st.ngoc.floor()));
        for g in 1..4 { let v = self.st.bal(g); if v >= 1.0 { s += &format!(", {} {}", fmt_num(v.floor()), CU[g]); } }
        ui.label(RichText::new(format!("Bạn có {}.", s)).size(13.5));
    }

    // ---------------- các bảng ----------------
    fn e_act(&mut self, ui: &mut eg::Ui) {
        if self.lst { for (gn, items) in self.act_items() { h2(ui, gn); self.tiles(ui, &items); } }
        else { self.e_map(ui); for (gn, items) in self.act_items() { if gn == "Khác" { h2(ui, gn); self.tiles(ui, &items); } } }
        ui.add_space(4.0);
        if wide(ui, if self.lst { "Xem dạng bản đồ" } else { "Xem dạng danh sách" }, true, false) { self.lst = !self.lst; self.sv.insert("Act".into(), 0.0); }
    }
    /// các ô tính năng xếp hai cột
    pub fn tiles(&mut self, ui: &mut eg::Ui, items: &[(&'static str, Panel)]) {
        let mc = if self.st.adm > 0 { 999 } else { self.st.max_cg() };
        let cw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0;
        for pair in items.chunks(2) {
            ui.horizontal(|ui| {
                for (n, p) in pair {
                    let lock = unl_of(n).filter(|&c| mc < c);
                    let bd = self.act_badge(n);
                    let sub = match lock { Some(c) => format!("Mở khi đạt {}", cg_name(c)), None => bd.clone() };
                    let mut lab = RichText::new(format!("{}{}", n, if sub.is_empty() { String::new() } else { format!("\n{}", sub) })).size(14.0);
                    if lock.is_some() { lab = lab.color(C_DIM); }
                    let b = eg::Button::new(lab).min_size(eg::vec2(cw, 52.0)).fill(if lock.is_some() { Color32::from_rgb(20, 26, 30) } else if !bd.is_empty() && !matches!(*n, "Âm thanh" | "Nhạc nền" | "Chớp sáng" | "Sao lưu, mã quà") { Color32::from_rgb(52, 70, 50) } else { C_CARD });
                    let resp = ui.add(b); reg(&resp, n, true);
                    if resp.clicked() {
                        sfx("tap");
                        if self.toggle(n) {}
                        else { match lock { Some(c) => self.say(format!("{} mở khi có cá đạt {}.", n, cg_name(c))), None => self.go(p.clone()) } }
                    }
                }
            });
        }
    }
    fn e_quest(&mut self, ui: &mut eg::Ui) {
        h2(ui, "Điểm danh");
        let i = (self.st.streak % 7) as usize;
        let cw = (ui.available_width() - 6.0 * 4.0) / 7.0;
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 4.0;
            for j in 0..7 {
                let l = &t("LOGIN")[j];
                let lab = if let Some(x0) = l["x"].as_f64() { let (v, _) = self.st.st_pay2(x0); fmt_num(v) } else if !l["m"].is_null() { format!("{} thuốc", l["c"].as_u64().unwrap_or(1)) } else { format!("{} ngọc", vf(&l["n"])) };
                let done = j < i || (self.st.day.got > 0 && j as u32 == (self.st.streak + 6) % 7);
                let now_ = j == i && self.st.day.got == 0;
                let fill = if now_ { Color32::from_rgb(140, 107, 46) } else if done { Color32::from_rgb(40, 90, 70) } else { C_CARD };
                eg::Frame::NONE.fill(fill).corner_radius(8).inner_margin(4).show(ui, |ui| { ui.set_width(cw - 8.0); ui.vertical_centered(|ui| { ui.label(RichText::new(format!("Ngày {}", j + 1)).size(10.5).color(C_DIM)); ui.label(RichText::new(lab).size(10.5)); }); });
            } });
        if wide(ui, if self.st.day.got > 0 { "Hôm nay đã nhận" } else { "Nhận quà hôm nay" }, self.st.day.got == 0, true) { let m = self.st.login(); self.say(format!("Điểm danh: {}", m)); self.st.save(); }
        h2(ui, "Nhiệm vụ hôm nay");
        let (rv, rg) = self.st.st_pay2(100.0 + self.st.lv as f64 * 10.0);
        for j in self.st.day.q.clone() {
            let q = &t("DQ")[j]; let n = self.st.dq_n(j); let need = vf(&q[2]);
            let done = self.st.day.ok.contains_key(&j.to_string());
            if row(ui, &format!("{} {} {}", vs(&q[1]), need, vs(&q[3])), &format!("{}/{}, thưởng {} {} và 2 ngọc", n.min(need), need, fmt_num(rv), CU[rg]), if done { "Đã nhận" } else { "Nhận" }, !done && n >= need) { let m = self.st.dq_claim(j); self.say(m); self.st.save(); }
        }
    }
    fn e_ach(&mut self, ui: &mut eg::Ui) {
        let a = t("ACH").as_array().unwrap().clone();
        for (i, q) in a.iter().enumerate() {
            let k = vs(&q[0]); if !crate::extras::ach_ok(k) { continue; }
            let tier = self.st.ach.get(k).copied().unwrap_or(0) as usize;
            let goal = vf(&q[2][tier.min(2)]); let v = self.st.ach_v(k);
            let sub = if tier > 2 { "Đã hoàn thành".to_string() } else { format!("{}/{} {}, thưởng {} ngọc", fmt_num(v.min(goal)), fmt_num(goal), vs(&q[3]), [3, 8, 20][tier]) };
            if row(ui, &format!("{}{}", vs(&q[1]), if tier > 0 { format!(" ({}/3)", tier) } else { String::new() }), &sub, if tier > 2 { "Xong" } else { "Nhận" }, tier < 3 && v >= goal) { let m = self.st.ach_claim(i); self.say(m); self.st.save(); }
        }
    }
    fn e_ng(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui);
        for (k, n, d) in RS {
            let l = self.st.rs(k) as usize;
            if row(ui, &format!("{}, bậc {}/5", n, l), d, &if l > 4 { "Tối đa".into() } else { fmt_num(RC5[l]) }, l < 5 && self.st.xu >= RC5[l.min(4)]) { if self.st.research(k) { self.st.save(); } }
        }
    }
    fn e_ban(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); note(ui, "Trợ thủ sống trong bể và làm việc ở mọi hồ.");
        for (k, n, d, cx, cn) in PT {
            let has = self.st.pet(k);
            let lab = if has { "Đã có".to_string() } else if cx > 0.0 { fmt_num(cx) } else { format!("{} ngọc", cn) };
            let ok = !has && self.st.xu >= cx && self.st.ngoc >= cn;
            let hit = card(ui, |ui| { let mut hit = false; ui.horizontal(|ui| {
                self.eg_draw(ui, 52.0, 44.0, Box::new({ let k = k.to_string(); move |g: &Gfx, t: f32, o: eg::Pos2| draw_pet(g, &k, o.x + 26.0, o.y + 24.0, 1.0, t) }));
                ui.vertical(|ui| { ui.set_width(ui.available_width() - 110.0); ui.label(RichText::new(n).size(14.5)); note(ui, d); });
                ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { hit = btn(ui, &lab, ok, 96.0); });
            }); hit });
            if hit && self.st.buy_pet(k) { self.say(format!("{} đã vào bể!", n)); self.st.save(); }
        }
    }
    fn e_nen(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui);
        for (k, n, c, p) in BG {
            let on = self.st.bg == k; let own = k.is_empty() || self.st.bgs.contains_key(k);
            let lab = if on { "Đang dùng".into() } else if own { "Dùng".into() } else { format!("{} ngọc", c) };
            let hit = card(ui, |ui| { let mut hit = false; ui.horizontal(|ui| {
                for col in p { let (r, _) = ui.allocate_exact_size(eg::vec2(12.0, 34.0), eg::Sense::hover()); ui.painter().rect_filled(r, 2, c32(hex(col))); }
                ui.add_space(8.0); ui.label(RichText::new(n).size(14.5));
                ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { hit = btn(ui, &lab, !on && (own || self.st.ngoc >= c), 96.0); });
            }); hit });
            if hit && self.st.set_bg(k) { self.st.save(); }
        }
    }
    fn e_dp(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); note(ui, "Xây càng cao càng tốn, nhưng cộng thêm vĩnh viễn cho cả đàn.");
        if let Some(k) = chon(ui, &["Nâng 1 cấp", "10 cấp", "Tối đa"], self.dpx) { self.dpx = k; }
        for i in 0..DL.len() {
            let (k, mut c, mut g) = self.st.dl_nhieu(i, [1, 10, 999][self.dpx]); if k == 0 { c = self.st.dl_x(i); g = self.st.dl_n(i); }
            let mut lab = fmt_num(c); if g > 0.0 { lab += &format!(" + {} ngọc", g); } if self.dpx > 0 && k > 0 { lab = format!("+{} cấp\n{}", k, lab); }
            if row(ui, &format!("{}, cấp {}", DL[i].n, self.st.dl(DL[i].k)), DL[i].d, &lab, k > 0) { let mut m = 0; while m < k && self.st.dl_up(i) { m += 1; } if m > 0 { self.say(format!("{} lên cấp {}!", DL[i].n, self.st.dl(DL[i].k))); self.st.save(); } }
        }
        h2(ui, "Túi Càn Khôn");
        if row(ui, "Mỏ tích được 24 giờ thay vì 8 giờ", "", if self.st.tui > 0 { "Đã có" } else { "20.000" }, self.st.tui == 0 && self.st.xu >= 2e4) { let _ = self.st.mo_take(); self.st.xu -= 2e4; self.st.tui = 1; self.say("Đã có Túi Càn Khôn."); self.st.save(); }
        h2(ui, "Danh hiệu");
        for (i, (n, c)) in TIT.iter().enumerate() {
            if i as u32 > self.st.tit + 1 { break; }
            let have = (i as u32) < self.st.tit;
            if row(ui, n, if have { "Đã có" } else { "Kinh nghiệm cá +3%" }, &if have { "Đã có".into() } else { fmt_num(*c) }, i as u32 == self.st.tit && self.st.xu >= *c) { self.st.xu -= c; self.st.tit += 1; self.say(format!("Tông môn được phong danh hiệu {}!", n)); self.st.save(); }
        }
    }
    fn e_realms(&mut self, ui: &mut eg::Ui) {
        let mc = self.st.max_cg();
        note(ui, "Đầy kinh nghiệm ở cấp cuối mỗi cảnh giới thì thiên kiếp giáng xuống để lên cảnh giới mới. Ải cuối mỗi giới phải phá ở Vượt ải mới phi thăng lên giới trên được.");
        for c in 1..=CG_MAX {
            let (v, g) = brk(c - 1); let gate = matches!(c - 1, 18 | 33 | 42);
            card(ui, |ui| { ui.horizontal(|ui| {
                ui.vertical(|ui| { ui.label(RichText::new(format!("{}. {}", c, cg_name(c))).color(if c <= mc { C_GOLD } else { C_INK })); note(ui, &format!("Cấp {} đến {} · độ kiếp {} {}{}", c * 10, (c * 10 + 9).min(459), fmt_num(v), CU[g], if gate { " · cần phá ải" } else { "" })); });
                if c <= mc { ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| ui.label(RichText::new("Đã đạt").color(C_GREEN).size(12.0))); }
            }); });
        }
    }
    fn e_ptb(&mut self, ui: &mut eg::Ui) {
        ui.label(RichText::new(format!("Tiên duyên của tông môn: {}. {}.", self.st.tdu, self.st.td_txt())).color(C_GOLD));
        note(ui, &format!("Đệ tử từ {} trở lên có thể phi thăng ở Đệ tử, mục Chỉ số.", cg_name(PTC)));
        if self.st.pt.is_empty() { txt(ui, "Chưa có đệ tử nào phi thăng."); return; }
        for p in self.st.pt.clone() {
            card(ui, |ui| { ui.horizontal(|ui| {
                let f = Fish { k: p.k.clone(), g: p.g.clone(), ..Default::default() };
                self.eg_fish(ui, &f, 54.0, 40.0, 1.0);
                ui.vertical(|ui| { ui.label(&p.n); note(ui, &format!("{}, cấp {}, {}, để lại {} Tiên duyên", cg_name(p.cg), p.lv, rk_name(p.r), p.td)); });
            }); });
        }
    }
    fn e_luu(&mut self, ui: &mut eg::Ui) {
        txt(ui, "Mã sao lưu chứa toàn bộ tiến trình. Chép mã rồi dán vào ghi chú hoặc tin nhắn để giữ, hoặc để chuyển sang máy khác. Bản web cũng khôi phục được bằng mã này, và ngược lại.");
        if wide(ui, "Chép mã sao lưu", true, true) { self.st.save(); let c = self.st.export_code(); crate::platform::copy(&c); self.say(format!("Đã chép mã ({} ký tự). Dán vào nơi an toàn nhé.", c.len())); }
        h2(ui, "Khôi phục");
        note(ui, "Chép mã ở máy cũ hoặc bản web, rồi bấm Đọc mã. Khôi phục sẽ thay toàn bộ bể hiện tại.");
        if self.lu_t > 0.0 { self.lu_t -= get_frame_time(); if self.lu_t <= 0.0 { let c = crate::platform::paste(); self.lu = Some(match State::import_code(&c) { Ok(s) => Ok((c, s.fish.len(), s.xu)), Err(e) => Err(e) }); } }
        if wide(ui, if self.lu_t > 0.0 { "Đang đọc..." } else { "Đọc mã đã chép" }, self.lu_t <= 0.0, false) { let _ = crate::platform::paste(); self.lu_t = 0.4; self.lu = None; }
        match self.lu.clone() {
            Some(Ok((c, n, xu))) => {
                ui.label(RichText::new(format!("Mã hợp lệ: {} con cá, {} hạ thạch.", n, fmt_num(xu))).color(C_GREEN));
                let cf = self.sell_confirm.as_ref().map_or(false, |(k, _)| k == "luu");
                if wide(ui, if cf { "Bấm lần nữa để thay bể hiện tại" } else { "Khôi phục, thay bể hiện tại" }, true, cf) {
                    if cf { if let Ok(s) = State::import_code(&c) { self.st = s; self.st.save(); self.lu = None; self.sell_confirm = None; self.cur = "chinh".into(); self.food.clear(); self.play = None; self.panel = Panel::None; self.say("Đã khôi phục bể cá."); } }
                    else { self.sell_confirm = Some(("luu".into(), 5.0)); }
                }
            }
            Some(Err(e)) => { ui.label(RichText::new(e).color(C_RED)); }
            None => {}
        }
        h2(ui, "Mã quà");
        if wide(ui, "Nhập mã quà", true, false) { self.ask_open(AskK::Gift, "Nhập mã quà".into(), String::new()); }
        if self.st.adm > 0 {
            h2(ui, "Quản trị");
            note(ui, "Chỉ chủ game dùng. Mọi tính năng đã mở, không cần đạt cảnh giới.");
            for (k, n) in [("tien", "Thêm tài nguyên"), ("trung", "Thêm 3 linh noãn"), ("cap", "Mọi đệ tử lên 10 cấp"), ("ngay", "Làm mới nhiệm vụ hôm nay"), ("tat", "Tắt quyền quản trị")] {
                if wide(ui, n, true, false) { let m = self.st.adm_do(k); self.st.save(); self.say(m); }
            }
        }
    }
    fn e_bank(&mut self, ui: &mut eg::Ui) {
        note(ui, "Mỗi giới dùng một loại linh thạch. Hàng của giới nào thì trả bằng tiền giới đó.");
        let gi = t("GI");
        for g in 0..4 { txt(ui, &format!("{} {} · {}, dùng ở {} ({})", fmt_num(self.st.bal(g).floor()), CU[g], CUF[g], vs(&gi[g][0]), vs(&gi[g][1]))); }
        for g in 0..3 {
            h2(ui, &format!("Đổi {} ↔ {}", CU[g], CU[g + 1]));
            let bw = (ui.available_width() - 16.0) / 3.0;
            ui.horizontal(|ui| {
                if btn(ui, "1.100 → 1", self.st.bal(g) >= 1100.0, bw) { self.st.pay_l(1100.0, g); self.st.add_l(1.0, g + 1); self.st.save(); }
                if btn(ui, "Đổi lên hết", self.st.bal(g) >= 1100.0, bw) { let m = (self.st.bal(g) / 1100.0).floor(); self.st.pay_l(m * 1100.0, g); self.st.add_l(m, g + 1); self.st.save(); }
                if btn(ui, "1 → 950", self.st.bal(g + 1) >= 1.0, bw) { self.st.pay_l(1.0, g + 1); self.st.add_l(950.0, g); self.st.save(); }
            });
        }
    }
    fn e_tui(&mut self, ui: &mut eg::Ui, tab: u8) {
        match tab {
            0 => {
                let mut idx: Vec<usize> = (0..self.st.bag.len()).collect();
                idx.sort_by(|a, b| { let (p, q) = (&self.st.bag[*a], &self.st.bag[*b]); (q.r, q.v as i64).cmp(&(p.r, p.v as i64)) });
                note(ui, &format!("{} pháp bảo. Vào Đệ tử, mục Chỉ số để trang bị, cường hóa.", self.st.bag.len()));
                let mut sell = None;
                for &j in idx.iter().take(60) {
                    let e = &self.st.bag[j];
                    if row(ui, &format!("{}{} +{}", EQN[e.i], if e.p > 0 { format!(" +{}", e.p) } else { String::new() }, e.val()), rk_name(e.r), &format!("Bán {} {}", fmt_num(eq_x(e)), CU[GT[e.r]]), true) { sell = Some(j); }
                }
                if let Some(j) = sell { let e = self.st.bag.remove(j); self.st.add_l(eq_x(&e), GT[e.r]); self.st.st_add("ban", 1.0); self.st.save(); }
            }
            1 => {
                let mut any_ = false;
                for t0 in 0..7 {
                    let n = self.st.med.get(t0).copied().unwrap_or(0) as i64; if n > 0 { any_ = true; row(ui, vs(&t("MED")[t0][0]), "", &format!("x{}", n), false); }
                    for k in ["tu", "pha", "the"] { let n = self.st.has(k, t0); if n > 0 { any_ = true; row(ui, &good_name(k, t0), "", &format!("x{}", n), false); } }
                }
                if !any_ { txt(ui, "Chưa có đan dược."); } else { note(ui, "Chạm vào cá trong bể hoặc vào Đệ tử để cho cá dùng."); }
            }
            _ => {
                let mut any_ = false;
                for (k, nm) in [("thao", "Thảo dược"), ("khoang", "Khoáng thạch"), ("yd", "Yêu đan"), ("hon", "Yêu hồn")] {
                    let l: Vec<usize> = (0..7).filter(|&t0| self.st.has(k, t0) > 0).collect(); if l.is_empty() { continue; } any_ = true;
                    h2(ui, nm);
                    for t0 in l { row(ui, &good_name(k, t0), "", &format!("x{}", self.st.has(k, t0)), false); }
                }
                if !any_ { txt(ui, "Chưa có vật liệu."); }
            }
        }
    }
    fn e_don(&mut self, ui: &mut eg::Ui) {
        self.st.fill_orders();
        note(ui, "Các tông môn khác xin rước đệ tử về giúp sức, trả lễ hậu hơn tiễn xuống núi thường. Chỉ nhận đệ tử trưởng thành, khỏe mạnh, đúng loài và đạt độ hiếm yêu cầu trở lên.");
        for i in 0..self.st.od.len() {
            let o = self.st.od[i].clone();
            if o.t > now_ms() { row(ui, "Khách mới đang tới", &format!("Chờ khoảng {} phút", ((o.t - now_ms()) / 60000.0).ceil()), "", false); continue; }
            let m = self.st.od_match(i); let (v, g) = self.st.st_pay2(o.x);
            let cf = self.sell_confirm.as_ref().map_or(false, |(k, _)| *k == format!("od{}", i));
            let (mut give, mut skip) = (false, false);
            card(ui, |ui| { ui.horizontal(|ui| {
                let f = Fish { k: o.k.clone(), ..Default::default() }; self.eg_fish(ui, &f, 50.0, 40.0, 1.0);
                ui.vertical(|ui| { ui.set_width(ui.available_width() - 116.0); ui.label(format!("{} · {}", sp_name(&o.k), rk_name(o.r))); note(ui, &format!("Trả {} {} và {} ngọc", fmt_num(v), CU[g], o.n)); });
                ui.vertical(|ui| {
                    give = btn(ui, &match m { Some(fi) => if cf { "Chạm lần nữa".into() } else { format!("Giao {}", self.st.fish[fi].n) }, None => "Chưa có".into() }, m.is_some(), 108.0);
                    skip = btn(ui, "Bỏ qua", true, 108.0);
                });
            }); });
            if give { if cf { if let Some(t) = self.st.deliver(i) { self.say(t); self.st.save(); self.sell_confirm = None; } } else { self.sell_confirm = Some((format!("od{}", i), 5.0)); } }
            if skip { self.st.od_skip(i); self.st.save(); }
        }
    }
    fn e_help(&mut self, ui: &mut eg::Ui) {
        let checking = matches!(self.upd, Upd::Checking | Upd::Downloading(..));
        let has = matches!(self.upd, Upd::Avail(_) | Upd::Ready(_) | Upd::Failed(_));
        ui.horizontal(|ui| { note(ui, &format!("Phiên bản {}", APP_VERSION));
            ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { if btn(ui, if has { "Xem bản mới" } else if checking { "Đang kiểm tra…" } else { "Kiểm tra cập nhật" }, !checking, 150.0) { if has { self.open(Panel::Update); } else { self.start_check(true); } } }); });
        let items = [
            ("Cho ăn", "Chọn mồi ở ô Mồi phía dưới, rồi chạm vào bể để thả. Mồi chia theo giai đoạn: cá chỉ ăn mồi đúng giai đoạn của mình. Có thể mua máy cho ăn ở Cửa hàng, mục Bể."),
            ("Đệ tử", "Mỗi con cá là một đệ tử: có phẩm (Phàm đến Tiên), tính cách, linh căn và 6 chỉ số. Chạm vào cá để chăm sóc, xem chỉ số, tu luyện, đổi tên, hóa hình, phi thăng."),
            ("Kết đạo lữ", "Ghép 2 con cá từ cấp 10 để ra linh noãn. Linh noãn có thể ra phẩm cao hơn cha mẹ, dị biến hoặc huyết mạch. Giống mới trong đồ giám được thưởng."),
            ("Tu luyện", "Cá tự tăng kinh nghiệm. Đầy kinh nghiệm ở cấp cuối mỗi cảnh giới thì độ kiếp để lên cảnh giới mới. 45 cảnh giới, 4 giới."),
            ("Hoạt động", "Mọi tính năng nằm ở nút Hoạt động, chia theo nhóm. Tính năng mở dần theo cảnh giới cao nhất của đàn cá. Ô có chấm đỏ là đang có việc cần làm."),
            ("Khi vắng mặt", "Tắt game đi, cá vẫn tu luyện, lịch luyện vẫn đánh và mỏ vẫn đào (tối đa 8 giờ). Nhớ quay lại cho cá ăn."),
            ("Sao lưu", "Vào Hoạt động, mục Sao lưu, mã quà để chép mã tiến trình, giữ ở nơi an toàn phòng khi đổi máy."),
        ];
        for (tt, d) in items { h2(ui, tt); txt(ui, d); }
    }
    fn e_update(&mut self, ui: &mut eg::Ui) {
        note(ui, &format!("Bản đang dùng: {}", APP_VERSION));
        let info = match &self.upd { Upd::Avail(i) | Upd::Downloading(i, _) | Upd::Ready(i) | Upd::Failed(i) => Some(i.clone()), _ => None };
        let Some(info) = info else { txt(ui, "Hiện chưa có bản mới."); return; };
        ui.label(RichText::new(format!("Bản mới: {}", info.name)).color(C_GOLD).heading());
        if !info.notes.is_empty() { txt(ui, &info.notes); }
        match self.upd.clone() {
            Upd::Avail(info) => {
                if !platform::can_install() {
                    note(ui, "Lần đầu cập nhật, Android cần bạn cho phép Đệ Nhất Ngư Tông cài bản cập nhật. Bấm nút dưới, bật \"Cho phép từ nguồn này\", rồi quay lại game.");
                    if wide(ui, "Mở cài đặt cho phép", true, true) { platform::open_install_settings(); }
                    if wide(ui, "Tôi đã cho phép, tải về", true, false) { self.start_download(info); }
                } else {
                    note(ui, "Game sẽ tải bản mới rồi mở trình cài của Android. Bạn bấm Cài đặt là xong, dữ liệu cá vẫn giữ nguyên.");
                    if wide(ui, &format!("Tải và cài bản {}", info.name), true, true) { self.start_download(info); }
                }
            }
            Upd::Downloading(_, p) => { ui.add(eg::ProgressBar::new(p as f32 / 100.0).text(format!("Đang tải {}%", p))); }
            Upd::Ready(_) => { txt(ui, "Đã tải xong. Bấm Cài đặt trên màn hình Android vừa hiện ra. Nếu lỡ đóng, bấm nút dưới để mở lại."); if wide(ui, "Mở lại trình cài", true, true) { platform::install(); } }
            Upd::Failed(info) => {
                ui.label(RichText::new("Tải hoặc mở trình cài bị lỗi. Thử lại, hoặc tải bằng trình duyệt rồi mở file APK vừa tải.").color(C_RED));
                if wide(ui, "Thử lại", true, true) { self.start_download(info.clone()); }
                if wide(ui, "Tải bằng trình duyệt", true, false) { platform::open_url(&info.apk); }
            }
            _ => {}
        }
    }
    fn e_food(&mut self, ui: &mut eg::Ui) {
        let tr = t("TR");
        note(ui, &format!("Giai đoạn {}: {}. Cá không ăn mồi cao hơn giai đoạn của mình, và chỉ ăn mồi kém hai bậc khi quá đói.", TN[self.ft], vs(&tr[self.ft])));
        let mut keys: Vec<&str> = fo_keys().into_iter().filter(|k| fo_tier(k) == Some(self.ft) || fo_tier(k).is_none()).collect();
        keys.sort_by_key(|k| fo_tier(k).is_none());
        for k in keys {
            let q = fo(k); let tier = fo_tier(k);
            let usable = tier.map_or(true, |t| t <= self.st.max_tier());
            let desc = if tier.is_none() { "Cá nào cũng ăn được, chữa đầy bụng".to_string() } else { format!("No +{}  Kinh nghiệm x{}  Vui +{}", vf(&q["no"]), vf(&q["gr"]), vf(&q["vui"])) };
            let cur = self.st.fk == k;
            let lab = if !usable { need_t(tier.unwrap_or(0)) } else if cur { "Đang dùng".to_string() } else { format!("{} {}", fmt_num(vf(&q["c"])), CU[GT[tier.unwrap_or(0)]]) };
            if row(ui, vs(&q["n"]), &desc, &lab, usable && !cur) { self.st.fk = k.to_string(); self.say(format!("Đã chọn {}. Chạm vào bể để thả.", vs(&q["n"]))); self.panel = Panel::None; }
        }
    }
    fn e_market(&mut self, ui: &mut eg::Ui, tab: u8) {
        use crate::extras::*;
        self.e_wallet(ui);
        let mt = self.st.max_tier();
        let pr = |me: &State, c: f64, g: usize, lock: bool, tt: usize| -> (String, bool) { (if lock { need_t(tt) } else { format!("{} {}", fmt_num(c), CU[g]) }, !lock && me.bal(g) >= c) };
        match tab {
            0 => {
                for (i, (k, b)) in BFT.iter().enumerate() {
                    if *k == "sach" { continue; }
                    for tt in *b..=mt.max(*b) {
                        let on = self.st.now_bf(k);
                        let d = format!("{} trong {} phút{}", vs(&t("BF")[*k][1]).split(" trong").next().unwrap_or(""), bf_m(k, tt), if on { format!(". Đang còn {} phút", ((self.st.bf[*k] - now_ms()) / 60000.0).ceil()) } else { String::new() });
                        let c = bf_x(i, tt); let g = GT[tt]; let (l, ok) = pr(&self.st, c, g, tt > mt, tt);
                        if row(ui, &format!("{} {} cấp", vs(&t("BF")[*k][0]), TN[tt]), &d, &l, ok) { self.st.pay_l(c, g); let m = bf_m(k, tt); self.st.use_bf(k, m); self.say(format!("Đã dán {}.", vs(&t("BF")[*k][0]))); self.st.save(); }
                        if tt >= mt { break; }
                    }
                }
            }
            1 => {
                note(ui, "Mỗi lúc bày được một trận. Bậc cao hơn tăng hiệu quả.");
                for (k, b) in TRT.iter() {
                    let own = self.st.tr_o.get(*k).copied().unwrap_or(0) as usize; let tt = own.max(*b).min(6);
                    let e = ((0.15 + 0.06 * tt as f64) * 100.0).round();
                    let d = format!("{} +{}%{}", vs(&t("TRN")[*k][1]), e, if own > 0 { format!(". Đang có {} cấp{}", TN[own - 1], if self.st.tr_a == *k { ", đang bày" } else { "" }) } else { String::new() });
                    let name = format!("{} {} cấp", vs(&t("TRN")[*k][0]), TN[tt]);
                    if own > tt { if row(ui, &name, &d, if self.st.tr_a == *k { "Thu trận" } else { "Bày trận" }, true) { self.st.tr_a = if self.st.tr_a == *k { String::new() } else { k.to_string() }; self.st.save(); } }
                    else { let c = U[tt] * 30.0; let g = GT[tt]; let (l, ok) = pr(&self.st, c, g, tt > mt, tt); if row(ui, &name, &d, &l, ok) { self.st.pay_l(c, g); self.st.tr_o.insert(k.to_string(), tt as u32 + 1); self.st.tr_a = k.to_string(); self.say(format!("Đã bày {}.", vs(&t("TRN")[*k][0]))); self.st.save(); } }
                }
            }
            2 => {
                note(ui, "Mua một lần, con nào cũng học được. Vào Đệ tử, mục Chỉ số để học.");
                for k in t("KF").as_object().unwrap().keys().cloned().collect::<Vec<_>>() {
                    let tt = kft(&k); let q = &t("KF")[&k]; let has = self.st.kf.contains_key(&k); let c = kf_x(&k); let g = GT[tt];
                    let (l, ok) = if has { ("Đã có".to_string(), false) } else { pr(&self.st, c, g, tt > mt, tt) };
                    if row(ui, vs(&q[0]), vs(&q[1]), &l, ok) { self.st.pay_l(c, g); self.st.kf.insert(k.clone(), 1); self.st.save(); }
                }
            }
            3 => {
                for k in t("OF").as_object().unwrap().keys().cloned().collect::<Vec<_>>() {
                    let tt = oft(&k); let has = self.st.of.contains_key(&k); let c = of_x(&k); let g = GT[tt];
                    let (l, ok) = if has { ("Đã có".to_string(), false) } else { pr(&self.st, c, g, tt > mt, tt) };
                    if row(ui, vs(&t("OF")[&k][0]), "Trang phục. Vào Đệ tử, mục Chỉ số để mặc.", &l, ok) { self.st.pay_l(c, g); self.st.of.insert(k.clone(), 1); self.st.save(); }
                }
            }
            4 => {
                note(ui, &format!("Trang trí bày trong bể. Đang được: cá lớn nhanh +{}%, linh noãn nở nhanh +{}%, nghỉ kết đạo lữ ngắn hơn {}%.", (self.st.bon("l") * 100.0).round(), (self.st.bon("a") * 100.0).round(), (self.st.bon("p") * 100.0).round()));
                let mut keys: Vec<String> = t("DE").as_object().unwrap().keys().cloned().collect(); keys.sort_by_key(|k| det(k));
                for k in keys {
                    let tt = det(&k).min(6); let q = &t("DE")[&k]; let has = self.st.de.contains_key(&k); let c = de_price(&k); let g = GT[tt];
                    let (l, ok) = if has { ("Đã có".to_string(), false) } else { pr(&self.st, c, g, tt > mt, tt) };
                    if row(ui, &format!("{} · {}", vs(&q["n"]), rk_name(tt)), &format!("{} {}%", vs(&t("DN")[vs(&q["e"])]), DP[tt]), &l, ok) { self.st.pay_l(c, g); self.st.de.insert(k.clone(), 1); self.st.save(); }
                }
            }
            5 => {
                for tt in 0..=mt {
                    let o = egg_o(tt);
                    let d = (0..7).filter(|&n| o[n] > 0.0).map(|n| format!("{} {}%", rk_name(n), o[n].to_string().replace('.', ","))).collect::<Vec<_>>().join(", ");
                    let c = U[tt] * 40.0; let g = GT[tt]; let room = self.st.room();
                    if row(ui, EGG_N[tt], &d, &if room { format!("{} {}", fmt_num(c), CU[g]) } else { "Hết chỗ".into() }, room && self.st.bal(g) >= c) {
                        self.st.pay_l(c, g); let n = roll_n(&o); let k = self.st.rnd_k(); self.st.egg1(&k, n, "khu chợ"); self.say(format!("Đã đặt {} vào bể, chờ nở nhé.", EGG_N[tt])); self.st.save();
                    }
                }
            }
            _ => {
                self.st.market(false);
                note(ui, &format!("Thương lái vãng lai, hàng giảm giá, đổi mới sau {} phút.", ((self.st.cho.t - now_ms()) / 60000.0).ceil().max(1.0)));
                for i in 0..self.st.cho.l.len() {
                    let it = self.st.cho.l[i].clone(); let g = GT[it.t];
                    if row(ui, &State::it_name(&it), &format!("{} · giảm {}%", rk_name(it.t), (100.0 - it.d * 100.0).round()), &if it.s > 0 { "Đã mua".to_string() } else { format!("{} {}", fmt_num(it.x), CU[g]) }, it.s == 0 && self.st.bal(g) >= it.x) {
                        if self.st.give(&it) { self.st.pay_l(it.x, g); self.st.cho.l[i].s = 1; self.say(format!("Đã mua {}.", State::it_name(&it))); self.st.save(); } else { self.say("Hết chỗ cho linh noãn."); }
                    }
                }
                if wide(ui, "Làm mới ngay, 2 ngọc", self.st.ngoc >= 2.0, false) { self.st.ngoc -= 2.0; self.st.market(true); self.st.save(); }
            }
        }
    }


    fn e_rank(&mut self, ui: &mut eg::Ui) {
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect();
        l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        for (n, i) in l.into_iter().enumerate() {
            let f = self.st.fish[i].clone();
            card(ui, |ui| { ui.horizontal(|ui| {
                self.eg_fish(ui, &f, 56.0, 40.0, 1.0);
                ui.vertical(|ui| { ui.set_width(ui.available_width() - 90.0); ui.label(format!("{}. {}", n + 1, f.n)); note(ui, &format!("Cấp {}, {}", f.lv, cg_name(f.cg))); });
                ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| ui.label(RichText::new(fmt_num(f.cp())).color(C_GOLD).size(15.0)));
            }); });
        }
    }
    fn e_dex(&mut self, ui: &mut eg::Ui) {
        let ks = sp_keys(); let got = ks.iter().filter(|k| self.st.dex_n(k) > 0).count();
        txt(ui, &format!("Đã có {}/{} loài, {}/{} giống theo độ hiếm.", got, ks.len(), self.st.alb.len(), ks.len() * 7));
        for (s, tt) in [("", "Mua ở cửa hàng"), ("cau", "Chỉ câu được ở Linh Tuyền"), ("sk", "Chỉ có ở sự kiện"), ("mu", "Chỉ có khi dị biến lúc nở")] {
            let l: Vec<&str> = ks.iter().copied().filter(|k| vs(&sp(k)["src"]) == s).collect();
            if l.is_empty() { continue; }
            h2(ui, tt);
            let cw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0;
            for pair in l.chunks(2) {
                ui.horizontal(|ui| { for k in pair {
                    let has = self.st.dex_n(k) > 0;
                    eg::Frame::NONE.fill(C_CARD).corner_radius(9).inner_margin(6).show(ui, |ui| { ui.set_width(cw - 12.0); ui.horizontal(|ui| {
                        let f = Fish { k: k.to_string(), ..Default::default() }; self.eg_fish(ui, &f, 44.0, 36.0, if has { 1.0 } else { 0.25 });
                        ui.vertical(|ui| {
                            ui.label(RichText::new(sp_name(k)).size(13.0).color(if has { C_INK } else { C_DIM }));
                            ui.label(RichText::new(src_t(k)).size(10.5).color(C_DIM));
                            ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 3.0; for n in 0..7 { let on = self.st.alb.contains_key(&format!("{}{}", k, n)); let (r, _) = ui.allocate_exact_size(eg::vec2(8.0, 8.0), eg::Sense::hover()); ui.painter().circle_filled(r.center(), 3.5, if on { c32(rk_color(n)) } else { Color32::from_white_alpha(38) }); } });
                        });
                    }); });
                } });
            }
        }
    }
    fn e_decide(&mut self, ui: &mut eg::Ui, i: usize) {
        txt(ui, "Chọn một cách xử trí, chọn rồi không đổi được.");
        for (k, n, d) in WC {
            let ok = k != "phuc" || self.st.room();
            if row(ui, n, d, if ok { "Chọn" } else { "Hết chỗ" }, ok) { if self.st.decide(i, k) { self.say(format!("{}: {}", WD[i].0, n)); self.st.save(); self.open(Panel::Worlds); return; } }
        }
    }
    fn e_tde(&mut self, ui: &mut eg::Ui) {
        let left = self.st.td_turn();
        self.e_wallet(ui);
        note(ui, &format!("Kỳ ngộ: mỗi lựa chọn có thể thành hoặc hỏng. Hôm nay còn {} lượt có thưởng.", left));
        match self.st.tde.clone() {
            None => { if wide(ui, "Gặp kỳ ngộ", true, true) { self.st.td_new(); self.st.save(); } }
            Some(e) => {
                let ev = &TDE[e.i.min(TDE.len() - 1)];
                eg::Frame::NONE.fill(Color32::from_rgb(64, 52, 26)).corner_radius(10).inner_margin(10).show(ui, |ui| { ui.set_width(ui.available_width()); ui.label(RichText::new(ev.d).size(15.0)); });
                if e.r.is_empty() { for c in 0..3 { if wide(ui, ev.c[c].t, true, false) { self.st.td_pick(c); self.st.save(); } } }
                else {
                    ui.label(RichText::new(&e.r).color(C_GOLD).size(15.0));
                    let wait = e.t > now_ms();
                    if wide(ui, &if wait { format!("Kỳ ngộ mới sau {} phút", ((e.t - now_ms()) / 60000.0).ceil()) } else { "Gặp kỳ ngộ mới".into() }, !wait, true) { self.st.td_new(); self.st.save(); }
                }
            }
        }
    }
    fn e_xa(&mut self, ui: &mut eg::Ui) {
        note(ui, "Cử cá đi tìm kho báu, tối đa 3 con cùng lúc. Cá càng hiếm, cảnh giới càng cao thì mang về càng nhiều.");
        let out: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].tk == "xa").collect();
        for fi in out.clone() {
            let f = self.st.fish[fi].clone(); let wt = f.back - now_ms();
            let hit = card(ui, |ui| { let mut hit = false; ui.horizontal(|ui| {
                self.eg_fish(ui, &f, 50.0, 38.0, 1.0);
                ui.vertical(|ui| { ui.set_width(ui.available_width() - 120.0); ui.label(&f.n); note(ui, XA[(f.xa as usize).min(2)].0); });
                ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { hit = btn(ui, &if wt > 0.0 { format!("Còn {} phút", (wt / 60000.0).ceil()) } else { "Đón về".into() }, wt <= 0.0, 110.0); });
            }); hit });
            if hit { if let Some(m) = self.st.xa_back(fi) { self.say(m); self.st.save(); } }
        }
        if out.len() >= 3 { return; }
        h2(ui, "Chọn nơi đến");
        let bw = (ui.available_width() - 16.0) / 3.0;
        ui.horizontal(|ui| { for (i, z) in XA.iter().enumerate() { let r = ui.add(eg::Button::new(RichText::new(format!("{}\n{} phút", z.0, z.1)).size(12.5)).selected(i == self.xa_k).min_size(eg::vec2(bw, 44.0))); reg(&r, z.0, true); if r.clicked() { self.xa_k = i; } } });
        h2(ui, "Chọn cá");
        let l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| !away(&self.st.fish[i])).collect();
        let cw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let mut pick = None;
        for pair in l.chunks(2) {
            ui.horizontal(|ui| { for &fi in pair {
                let f = self.st.fish[fi].clone();
                let why = if f.stage() < 2 { "Cần cấp 10".to_string() } else if !f.ill.is_empty() { "Đang bệnh".into() } else if f.hg < 25.0 { "Đang đói".into() } else if self.st.fish.len() - self.st.xa_out() < 2 { "Phải giữ 1 con ở nhà".into() } else { String::new() };
                let ok = why.is_empty();
                let r = eg::Frame::NONE.fill(C_CARD).corner_radius(9).inner_margin(6).show(ui, |ui| { ui.set_width(cw - 12.0); ui.horizontal(|ui| {
                    self.eg_fish(ui, &f, 40.0, 32.0, if ok { 1.0 } else { 0.4 });
                    ui.vertical(|ui| { ui.label(RichText::new(&f.n).size(13.0).color(if ok { C_INK } else { C_DIM })); ui.label(RichText::new(if ok { "Cử đi".to_string() } else { why.clone() }).size(11.5).color(if ok { C_GOLD } else { C_DIM })); });
                }); }).response.interact(eg::Sense::click());
                if ok { reg(&r, &f.n, true); if r.clicked() { pick = Some(fi); } }
            } });
        }
        if let Some(fi) = pick { let z = self.xa_k; if self.st.xa_send(fi, z) { sfx("tap"); self.say(format!("{} lên đường tới {}", self.st.fish[fi].n, XA[z].0)); self.st.save(); } }
    }


    // ---------------- ô vẽ kiểu cũ nhúng trong bảng egui ----------------
    /// chừa chỗ cho một phần vẽ bằng macroquad (cảnh động, lò rèn…), vẽ sau khi egui vẽ xong
    fn leg(&mut self, ui: &mut eg::Ui, k: LegK) {
        let id = format!("{:?}{:?}", k, self.panel); let w = ui.available_width(); let h = self.leg_h.get(&id).copied().unwrap_or(80.0).max(20.0);
        let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover());
        self.legs.push((ui.clip_rect(), r.min, w, k));
    }
    pub fn run_legs(&mut self) {
        let legs = std::mem::take(&mut self.legs); let s = self.g.s;
        for (clip, o, w, k) in legs {
            unsafe { get_internal_gl().quad_gl.scissor(Some(((clip.min.x * s) as i32, (clip.min.y * s) as i32, (clip.width() * s) as i32, (clip.height() * s) as i32))); }
            let saved = self.inp.click;
            if let Some(c) = self.inp.click { if !clip.contains(eg::pos2(c.x, c.y)) { self.inp.click = None; } }
            let id = format!("{:?}{:?}", k, self.panel);
            let h = match k { LegK::Forge(t) => self.forge_ui(t, o.x, o.y, w), LegK::Rock => self.mine_rock(o.x, o.y, w), LegK::Body => self.legacy_body(o.x, o.y, w) };
            self.leg_h.insert(id, h + 6.0);
            if self.inp.click.is_none() || saved.is_none() { self.inp.click = saved; } else { self.inp.click = saved; }
            unsafe { get_internal_gl().quad_gl.scissor(None); }
        }
    }
    /// ô chip phẩm
    fn rk_chip(ui: &mut eg::Ui, n: usize) { eg::Frame::NONE.fill(c32(rk_color(n))).corner_radius(6).inner_margin(eg::Margin::symmetric(6, 1)).show(ui, |ui| ui.label(RichText::new(rk_name(n)).size(11.0).color(Color32::from_rgb(20, 15, 25)))); }
    /// ô cá chọn được (thẻ); trả về true khi chạm
    fn fish_tile(&mut self, ui: &mut eg::Ui, f: &Fish, w: f32, sub: &str, ok: bool, sel: bool) -> bool {
        let r = eg::Frame::NONE.fill(if sel { Color32::from_rgb(140, 107, 46) } else { C_CARD }).corner_radius(9).inner_margin(6).show(ui, |ui| { ui.set_width(w - 12.0); ui.set_max_width(w - 12.0); ui.horizontal(|ui| {
            self.eg_fish(ui, f, 44.0, 38.0, if ok { 1.0 } else { 0.4 });
            ui.vertical(|ui| { ui.label(RichText::new(&f.n).size(13.0).color(if ok { C_INK } else { C_DIM })); if ok && sub.is_empty() { App::rk_chip(ui, f.rk()); } else { ui.label(RichText::new(sub).size(11.5).color(if ok { C_GOLD } else { C_DIM })); } });
        }); }).response.interact(eg::Sense::click());
        if ok { reg(&r, &f.n, true); }
        let c = ok && r.clicked(); if c { sfx("tap"); } c
    }

    fn e_shop(&mut self, ui: &mut eg::Ui, tab: u8) {
        self.e_wallet(ui);
        match tab {
            0 => {
                let full = !self.st.fish_room(); let ml = self.st.lv;
                let mut keys: Vec<&str> = sp_keys().into_iter().filter(|k| sp(k)["src"].is_null() || vs(&sp(k)["src"]).is_empty()).collect();
                keys.sort_by(|a, b| vf(&sp(a)["c"]).partial_cmp(&vf(&sp(b)["c"])).unwrap());
                for k in keys {
                    let s = sp(k); let need = vf(&s["lv"]) as u32; let unlocked = ml >= need; let c = vf(&s["c"]);
                    let hit = card(ui, |ui| { let mut hit = false; ui.horizontal(|ui| {
                        let tmp = Fish { k: k.into(), lv: 10, ..Default::default() }; self.eg_fish(ui, &tmp, 64.0, 44.0, if unlocked { 1.0 } else { 0.35 });
                        ui.vertical(|ui| { ui.set_width(ui.available_width() - 100.0); ui.label(RichText::new(vs(&s["n"])).size(15.0)); note(ui, &if unlocked { format!("Giá trị {}", fmt_num(c)) } else { format!("Cần tông cấp {}", need) }); });
                        ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { hit = btn(ui, &if full { "Hồ đầy".to_string() } else { fmt_num(c) }, !full && unlocked && self.st.xu >= c, 90.0); });
                    }); hit });
                    if hit { self.st.xu -= c; let f = Fish::new(k); self.st.alb.entry(format!("{}0", k)).or_insert(1); self.say(format!("{} gia nhập tông môn, đặt tên {}.", vs(&s["n"]), f.n)); self.st.fish.push(f); let ni = self.st.fish.len() - 1; self.st.put_new(ni); self.st.save(); }
                }
            }
            1 => {
                let med = t("MED");
                for n in 0..4usize {
                    let m = &med[n]; let c = vf(&m[1]); let ok = n <= self.st.max_tier();
                    if row(ui, &format!("{} (có {})", vs(&m[0]), self.st.med[n]), vs(&m[2]), &if ok { fmt_num(c) } else { "Chưa mở".into() }, ok && self.st.xu >= c) { self.st.xu -= c; self.st.med[n] += 1; self.say(format!("Đã mua {}.", vs(&m[0]))); self.st.save(); }
                }
                note(ui, "Muốn dùng thuốc, chạm vào con cá trong bể hoặc trong Đệ tử.");
            }
            3 => {
                let tt = self.st.max_tier(); let g = GT[tt];
                note(ui, &format!("Đồ giai đoạn {} (theo cá mạnh nhất). Rương có: linh thạch, pháp bảo, đan dược, vật liệu.", TN[tt]));
                let c1 = U[tt] * 14.0; let c2 = 6.0 + tt as f64 * 5.0;
                if wide(ui, &format!("Mở Rương {}, {} {}", TN[tt], fmt_num(c1), CU[g]), self.st.bal(g) >= c1, false) { self.st.pay_l(c1, g); let m = self.st.chest(tt, false); self.say(format!("Mở rương được {}", m)); self.st.save(); }
                if wide(ui, &format!("Mở Rương {} thượng hạng, {} ngọc", TN[tt], c2), self.st.ngoc >= c2, true) { self.st.ngoc -= c2; let m = self.st.chest(tt, true); self.say(format!("Mở rương được {}", m)); self.st.save(); }
                self.leg(ui, LegK::Forge(tt));
            }
            _ => {
                let c = self.st.expand_cost();
                let d = if self.st.cap >= 24 { "Nội môn đã rộng tối đa (24 chỗ)".to_string() } else { format!("Sức chứa Nội môn {} → {} chỗ", self.st.cap, self.st.cap + 1) };
                if row(ui, "Mở rộng Nội môn", &d, &fmt_num(c), self.st.cap < 24 && self.st.xu >= c) { self.st.xu -= c; self.st.cap += 1; self.st.st_add("expand", 1.0); self.say(format!("Nội môn giờ chứa được {} chỗ.", self.st.cap)); self.st.save(); }
                if row(ui, "Máy cho ăn", "Tự thả mồi đúng giai đoạn ở mọi hồ khi cá đói", if self.st.feeder > 0 { "Đã có" } else { "400" }, self.st.feeder == 0 && self.st.xu >= 400.0) { self.st.xu -= 400.0; self.st.feeder = 1; self.say("Đã lắp máy cho ăn."); self.st.save(); }
                h2(ui, "Các hồ");
                for (k, c, n, d) in TS {
                    let own = self.st.own(k);
                    if row(ui, &format!("{} ({} chỗ)", tk_name(k), if own { self.st.cap_t(k) as u32 } else { n }), d, &if own { "Đã có".into() } else { fmt_num(c) }, !own && self.st.xu >= c) { if self.st.buy_tank(k) { self.say(format!("Đã mở {}. Chạm thẻ hồ trên bể để chuyển qua lại.", tk_name(k))); self.st.save(); } }
                }
                if self.st.own("lon") && wide(ui, &format!("Mở rộng Ngoại môn thêm 10 chỗ, 2.500 (đang {}/50)", self.st.cap_t("lon")), self.st.cap_t("lon") < 50 && self.st.xu >= 2500.0, false) { self.st.grow_lon(); self.st.save(); }
            }
        }
    }
    fn e_list(&mut self, ui: &mut eg::Ui) {
        let dp = (0..self.st.fish.len()).filter(|&i| self.st.kp_ok(i)).count(); let (nb, ng) = self.st.niet_ban_ds();
        if dp > 0 && wide(ui, &format!("Đột phá cả đàn ({} con)", dp), true, true) {
            let (a, b) = self.st.dot_pha_het(); self.say(if b == 0 { format!("{} đệ tử vượt thiên kiếp!", a) } else { format!("{} đệ tử vượt thiên kiếp, {} con thất bại, hao 30% kinh nghiệm.", a, b) }); self.st.save();
        }
        if nb.len() > 1 {
            let chac = self.sell_confirm.as_ref().map_or(false, |s| s.0 == "nietban"); let du = self.st.ngoc >= ng;
            if wide(ui, &if chac { format!("Bấm lần nữa: {} con về cấp 1, tốn {} ngọc", nb.len(), fmt_num(ng)) } else { format!("Niết bàn cả đàn ({} con, {} ngọc)", nb.len(), fmt_num(ng)) }, du, chac) {
                if chac { self.sell_confirm = None; let mut n = 0; for i in nb { if !self.st.rebirth(i).is_empty() { n += 1; } } self.say(format!("{} đệ tử niết bàn, mỗi con lên một phẩm và mọi chỉ số +10.", n)); self.st.save(); } else { self.sell_confirm = Some(("nietban".into(), 4.0)); }
            }
        }
        let mut open = None;
        for i in 0..self.st.fish.len() {
            let f = self.st.fish[i].clone(); let (md, _, bad) = f.mood();
            let r = eg::Frame::NONE.fill(C_CARD).corner_radius(10).inner_margin(eg::Margin::symmetric(8, 6)).show(ui, |ui| { ui.set_width(ui.available_width()); ui.horizontal(|ui| {
                self.eg_fish(ui, &f, 70.0, 50.0, if f.ill.is_empty() { 1.0 } else { 0.7 });
                ui.vertical(|ui| {
                    ui.label(RichText::new(format!("{} · {}", f.n, sp_name(&f.k))).size(14.5));
                    ui.horizontal(|ui| { App::rk_chip(ui, f.rk()); ui.label(RichText::new(format!("Cấp {} · {}", f.lv, cg_name(f.cg))).color(C_GOLD).size(12.5)); });
                    let where_ = if f.tk == "map" { " · đang lịch luyện".to_string() } else if f.tk == "xa" { " · đang thám hiểm".into() } else if self.st.own("lon") || self.st.own("con") { format!(" · {}", tk_name(State::home(&f))) } else { String::new() };
                    ui.label(RichText::new(format!("{}{}", md, where_)).size(12.0).color(if bad { C_RED } else { C_GREEN }));
                });
            }); }).response.interact(eg::Sense::click());
            reg(&r, &f.n, true);
            if r.clicked() { sfx("tap"); open = Some(f.id.clone()); }
        }
        if let Some(id) = open { self.itab = 0; self.go(Panel::Info(id)); }
    }
    fn e_breed(&mut self, ui: &mut eg::Ui) {
        if !self.bmsg.is_empty() { ui.label(RichText::new(&self.bmsg).color(C_GOLD).size(14.5)); }
        let mut hatch_i = None;
        for (i, e) in self.st.eggs.iter().enumerate() {
            let left = ((e.t - now_ms()) / 1000.0).ceil();
            if row(ui, &format!("Linh noãn của {}", e.p), "", &if left > 0.0 { format!("{} giây", left) } else { "Nở".into() }, left <= 0.0) { hatch_i = Some(i); }
        }
        if let Some(i) = hatch_i { self.hatch(i); return; }
        note(ui, "Chọn 2 con cá từ cấp 10. Cha mẹ càng hiếm, con càng dễ hiếm, nhưng càng khó thành. Khác loài thì khó thành hơn nhưng dễ ra dị tướng. Hai linh căn tương sinh thì con mang hành được sinh ra; tương khắc có thể ra song linh căn.");
        let cw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let mut toggle = None;
        let ids: Vec<usize> = (0..self.st.fish.len()).collect();
        for pair in ids.chunks(2) {
            ui.horizontal(|ui| { for &i in pair {
                let f = self.st.fish[i].clone(); let why = f.why(); let sel = self.pick.contains(&f.id);
                if self.fish_tile(ui, &f, cw, &why, why.is_empty(), sel) { toggle = Some(f.id.clone()); }
            } });
        }
        if let Some(id) = toggle { if let Some(p) = self.pick.iter().position(|x| *x == id) { self.pick.remove(p); } else { self.pick.push(id); if self.pick.len() > 2 { self.pick.remove(0); } } }
        let pair: Vec<usize> = self.pick.iter().filter_map(|id| self.st.find(id)).collect();
        let two = pair.len() == 2;
        if two {
            let (a, b) = (&self.st.fish[pair[0]], &self.st.fish[pair[1]]);
            let rel = le_rel(a, b);
            let mut line = format!("Thành công {}% · Dị tướng {}% · Con khoảng cấp {} đến {}", succ(a, b), format!("{}", mut_p(a, b)).replace('.', ","), ((a.lv.min(b.lv) as f64) * 0.34).floor().max(1.0), ((a.lv.min(b.lv) as f64) * 0.42).floor());
            if rel == "sinh" { line += " · Ngũ hành tương sinh"; } else if rel == "khac" { line += " · Tương khắc: có thể ra song linh căn"; }
            if kin(a, b) { line += " · Huyết duyên quá gần: khó thành, dễ ra dị tướng xấu"; }
            txt(ui, &line);
            let od = odds(a, b); let colw = (ui.available_width() - 6.0 * 3.0) / 7.0;
            ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 3.0; for n in 0..7 {
                let v = od[n];
                eg::Frame::NONE.fill(c32(alpha(rk_color(n), 0.25))).corner_radius(6).inner_margin(2).show(ui, |ui| { ui.set_width(colw - 4.0); ui.vertical_centered(|ui| { ui.label(RichText::new(rk_name(n).replace(" phẩm", "")).size(10.5)); ui.label(RichText::new(if v < 1.0 { format!("{:.2}%", v).replace('.', ",") } else { format!("{}%", v.round()) }).size(11.0).color(C_GOLD)); }); });
            } });
        }
        let c = if two { price(&self.st.fish[pair[0]], &self.st.fish[pair[1]]) } else { 0.0 };
        let room = self.st.room();
        let lab = if !two { "Chọn 2 con cá".to_string() } else if !room { "Hết chỗ cho linh noãn".to_string() } else if self.st.xu < c { format!("Cần {} hạ thạch", fmt_num(c)) } else { format!("Kết đạo lữ, {} hạ thạch", fmt_num(c)) };
        if wide(ui, &lab, two && room && self.st.xu >= c, two) { self.do_breed(pair[0], pair[1], c); }
        note(ui, &format!("Đồ giám: {}/{} giống", self.st.alb.len(), sp_keys().len() * 7));
    }
    fn e_hatched(&mut self, ui: &mut eg::Ui, id: &str) {
        let Some(i) = self.st.find(id) else { self.panel = Panel::None; return };
        let f = self.st.fish[i].clone(); let n = f.rk();
        let w = ui.available_width();
        self.eg_draw(ui, w, 150.0, Box::new({ let k = f.k.clone(); let lk = look(&f); let sz = (vf(&sp(&f.k)["s"]) as f32 * 1.5).min(46.0) * 0.85; let c = rk_color(n);
            move |g: &Gfx, t: f32, o: eg::Pos2| { if g.fx.is_some() { g.fx_circle(o.x + w / 2.0, o.y + 72.0, 72.0, 1.0, alpha(c, 0.45)); g.fx_aura(o.x + w / 2.0, o.y + 72.0, 84.0, alpha(c, 0.5), alpha(WHITE, 1.0), 3, 0.0); } else { g.circ(o.x + w / 2.0, o.y + 72.0, 66.0, alpha(c, 0.18 + 0.03 * (t * 3.0).sin())); } g.fish(&k, &lk, o.x + w / 2.0, o.y + 72.0, sz, 1.0, t * 0.8, 0.0, 1.0); } }));
        ui.vertical_centered(|ui| { ui.label(RichText::new(format!(" {} ", rk_name(n))).size(12.0).background_color(c32(rk_color(n))).color(Color32::from_rgb(20, 15, 25))); });
        if let Some(b) = f.bd_v() { ui.label(RichText::new(format!("Dị tướng: {}", vs(&b["n"]))).color(if f.bd_bad() { C_RED } else { Color32::from_rgb(140, 200, 255) })); txt(ui, &format!("{}.", vs(&b["d"]))); }
        if let Some(u) = &f.mu { if let Some(m) = mu_def(&u.k) {
            ui.label(RichText::new(format!("Dị biến {}: {}", vs(&t("MUT")[vi(&m[1]) as usize][0]).to_lowercase(), vs(&m[0]))).color(c32(hex(vs(&m[2])))).strong());
            txt(ui, &format!("{}.{}", mu_desc(&u.k), if f.mo.is_empty() { String::new() } else { format!(" Linh noãn {} đã hóa thành {}!", sp_name(&f.mo), sp_name(&f.k)) }));
        } }
        if let Some(h) = &f.hm { if let Some(d) = hx(&h.k) { ui.label(RichText::new(format!("Mang huyết mạch {} cấp {}.", vs(&d[0]), h.l)).color(c32(hex(vs(&t("HXT")[hx_tier(&h.k)][1]))))); } }
        let pn = vs(&t("PN")[&f.pn][0]).to_lowercase();
        let mut s = format!("Cỡ {}%, {}, linh căn {}. Giá bán gấp {} lần.", (f.g.as_ref().map_or(1.0, |g| g.z) * 100.0).round(), pn, vs(&t("LE")[&f.le][0]), wm(n));
        if !f.le2.is_empty() { s += &format!(" Song linh căn {} và {}.", vs(&t("LE")[&f.le][0]), vs(&t("LE")[&f.le2][0])); }
        if f.lv >= 10 { s += &format!(" Truyền thừa tu vi: nở ra đã cấp {}, {}.", f.lv, cg_name(f.cg)); }
        txt(ui, &s);
        if !self.bmsg.is_empty() { ui.label(RichText::new(&self.bmsg).color(C_GOLD)); }
        let bw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0;
        ui.horizontal(|ui| {
            if btn(ui, "Kết đạo lữ tiếp", true, bw) { self.bmsg.clear(); self.open(Panel::Breed); }
            if btn(ui, "Thả vào bể", true, bw) { self.bmsg.clear(); self.panel = Panel::None; }
        });
        // tiễn ngay cá vừa nở (khi bể chật hoặc cá không ưng)
        let cf = self.sell_confirm.as_ref().map_or(false, |(k, _)| *k == f.id);
        let lab = if cf { format!("Chạm lần nữa để tiễn {}", f.n) } else { format!("Tiễn xuống núi, nhận {} hạ thạch", fmt_num(f.worth())) };
        if wide(ui, &lab, self.st.fish.len() > 1, cf) {
            if cf {
                self.sell_confirm = None; self.bmsg.clear();
                let v = self.st.sell(i);
                self.say(format!("{} đã xuống núi, tông môn nhận lễ tạ {} hạ thạch.", f.n, fmt_num(v)));
                self.st.save(); self.panel = Panel::None;
            } else { self.sell_confirm = Some((f.id.clone(), 4.0)); }
        }
    }


    fn e_stage(&self, ui: &mut eg::Ui) {
        let tt = self.stg;
        note(ui, &if tt > self.st.max_tier() { format!("Giai đoạn {}: chưa mở, {}.", TN[tt], need_t(tt).to_lowercase()) } else { format!("Giai đoạn {}: {}. Dùng {}.", TN[tt], vs(&t("TR")[tt]), CU[GT[tt]]) });
    }
    /// lưới chọn đội cá (tối đa 3); ok(f) quyết định cá được chọn
    fn e_team(&mut self, ui: &mut eg::Ui, ok: fn(&Fish) -> bool, why: fn(&Fish) -> String) {
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect();
        l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        let cw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let mut toggle = None;
        for pair in l.chunks(2) {
            ui.horizontal(|ui| { for &i in pair {
                let f = self.st.fish[i].clone(); let o = ok(&f);
                let sub = if o { format!("{} · {}", vs(&t("LE")[&f.le][0]), fmt_num(f.cp())) } else { why(&f) };
                if self.fish_tile(ui, &f, cw, &sub, o, self.st.team.contains(&f.id)) { toggle = Some(f.id.clone()); }
            } });
        }
        if let Some(id) = toggle {
            let s = &mut self.st; s.team.retain(|i| s.fish.iter().any(|f| f.id == *i && ok(f)));
            if let Some(p) = s.team.iter().position(|x| *x == id) { s.team.remove(p); } else { s.team.push(id); if s.team.len() > 3 { s.team.remove(0); } }
            self.st.save();
        }
    }
    fn e_bag(&mut self, ui: &mut eg::Ui) {
        note(ui, "Pháp bảo rơi từ tháp, boss và lịch luyện. Vào Đệ tử, mục Chỉ số để trang bị, cường hóa.");
        h2(ui, "Thương hội bày bán");
        note(ui, "Hàng đổi mỗi 30 phút. Muốn đồ tốt hơn thì đánh boss lịch luyện hoặc tự rèn.");
        let tt = self.st.max_tier(); let mut buy = None;
        for (id, e) in self.st.th_off(tt) {
            let c = eq_x(&e) * 3.0; let g = GT[e.r]; let had = self.st.thb.contains_key(&id);
            if row(ui, &format!("{} +{}", EQN[e.i], e.v), &rk_name(e.r), &if had { "Đã mua".into() } else { format!("{} {}", fmt_num(c), CU[g]) }, !had && self.st.bal(g) >= c) { buy = Some((id, e, c)); }
        }
        if let Some((id, e, c)) = buy { let sl = id.split('-').next().unwrap_or("").to_string(); self.st.thb.retain(|k, _| k.split('-').next() == Some(sl.as_str())); self.st.pay_l(c, GT[e.r]); self.st.thb.insert(id, 1); self.say(format!("Mua được {} {}", EQN[e.i], rk_name(e.r))); self.st.bag.push(e); self.st.save(); }
        h2(ui, &format!("Kho của bạn ({})", self.st.bag.len()));
        if self.st.bag.is_empty() { txt(ui, "Kho đang trống"); return; }
        let mut idx: Vec<usize> = (0..self.st.bag.len()).collect();
        idx.sort_by(|a, b| { let (p, q) = (&self.st.bag[*a], &self.st.bag[*b]); (q.r, q.v as i64).cmp(&(p.r, p.v as i64)) });
        let mut sell = None;
        for &j in idx.iter().take(40) {
            let e = &self.st.bag[j];
            if row(ui, &format!("{}{} · +{}", EQN[e.i], if e.p > 0 { format!(" +{}", e.p) } else { String::new() }, e.val()), &rk_name(e.r), &format!("Bán {} {}", fmt_num(eq_x(e)), CU[GT[e.r]]), true) { sell = Some(j); }
        }
        if let Some(j) = sell { let e = self.st.bag.remove(j); self.st.add_l(eq_x(&e), GT[e.r]); self.st.st_add("ban", 1.0); self.st.save(); }
    }
    fn e_tower(&mut self, ui: &mut eg::Ui) {
        let n = self.st.th + 1;
        note(ui, &format!("Đã vượt {} tầng. Chọn tối đa 3 cá trưởng thành, khỏe, không đói. Cứ 10 tầng gặp một trùm. Kim khắc Mộc, Mộc khắc Thổ, Thổ khắc Thủy, Thủy khắc Hỏa, Hỏa khắc Kim.", self.st.th));
        let fo = foes(n);
        card(ui, |ui| { ui.label(RichText::new(format!("Tầng {}", n)).color(C_GOLD).size(16.0).family(eg::FontFamily::Name("serif".into()))); txt(ui, &fo.iter().map(|u| format!("{} ({})", sp_name(&u.f.k), vs(&t("LE")[&u.f.le][0]))).collect::<Vec<_>>().join(", ")); });
        self.e_team(ui, fit, |f| if f.stage() < 2 { "Chưa trưởng thành".into() } else if f.bq > 0 { "Đang bế quan".into() } else { "Đói hoặc bệnh".into() });
        let team = self.st.team_fish();
        if wide(ui, &if team.is_empty() { "Chọn cá ra trận".to_string() } else { format!("Đánh tầng {}", n) }, !team.is_empty(), true) { self.start_fight(); }
    }
    fn e_pass(&mut self, ui: &mut eg::Ui) {
        if !self.amsg.is_empty() { ui.label(RichText::new(&self.amsg).color(C_GOLD).size(14.0)); }
        self.e_wallet(ui);
        let n = self.st.ai; let c = ai_c(n).min(45); let team = self.st.team_a();
        if n < 225 {
            let s = n % 5; let fo = ai_foes(c, s);
            let mine: f64 = team.iter().map(|&i| self.st.fish[i].cp()).sum();
            card(ui, |ui| {
                ui.label(RichText::new(format!("Ải {}, cửa {}", cg_name(c), s + 1)).color(C_GOLD).size(17.0).family(eg::FontFamily::Name("serif".into())));
                txt(ui, &format!("{}, linh căn {}. Chiến lực địch {}, đội bạn {}.", if s == 4 { "Yêu vương".to_string() } else { format!("{} yêu thú", fo.len()) }, { let mut e: Vec<&str> = fo.iter().map(|u| vs(&t("LE")[&u.f.le][0])).collect(); e.dedup(); e.join(", ") }, fmt_num(fo.iter().map(cp_u).sum()), fmt_num(mine)));
            });
            if wide(ui, if team.is_empty() { "Chọn cá ra trận bên dưới" } else { "Xông ải" }, !team.is_empty(), true) { self.start_ai(c, s); return; }
        } else { ui.label(RichText::new("Đã vượt hết mọi cửa ải.").color(C_GOLD)); }
        if n > 0 {
            let pc = ai_c(n.saturating_sub(1)); let ps = (n - 1) % 5;
            note(ui, &format!("Quét lại cửa {} ải {} đã qua:", ps + 1, cg_name(pc)));
            let bw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let mut q = 0;
            ui.horizontal(|ui| { for cnt in [1, 10] { if btn(ui, &format!("Quét {} lần", cnt), !team.is_empty(), bw) { q = cnt; } } });
            if q > 0 {
                let mut done = 0; let mut last = String::new();
                for _ in 0..q { let tm = self.st.team_a(); if tm.is_empty() { break; } for i in tm { self.st.fish[i].hg -= 4.0; } last = self.st.ai_win(pc, ps, true); done += 1; }
                self.amsg = if done > 0 { format!("Quét {} lần: lần cuối được {}.", done, last) } else { "Đội đói hoặc bệnh, cho ăn rồi quét tiếp.".into() };
                self.st.save();
            }
        }
        note(ui, "Đội ra trận (tối đa 3, cá không bệnh, không đói, không bế quan):");
        self.e_team(ui, |f| f.ill.is_empty() && f.hg >= 15.0 && f.bq == 0, |f| if f.bq > 0 { "Đang bế quan".into() } else { "Đói hoặc bệnh".into() });
    }
    fn e_garden(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); self.e_stage(ui);
        let tt = self.stg; let lock = tt > self.st.max_tier(); let g = GT[tt]; let seed = State::seed_x(tt);
        txt(ui, &format!("{}: chín sau {} phút, mỗi ô 3 đến 5 cây. Đang có {}. Tưới nước để chín nhanh hơn.", HN[tt], GM[tt].to_string().replace('.', ","), self.st.has("thao", tt)));
        let emp = self.st.vuon.iter().filter(|p| p.t.is_none()).count();
        let ripe = self.st.vuon.iter().filter(|p| p.t.is_some() && p.e <= now_ms()).count();
        let bw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let (mut sow, mut reap) = (false, false);
        ui.horizontal(|ui| {
            sow = btn(ui, &if lock { need_t(tt) } else { format!("Gieo hết {} ô, {} {}", emp, fmt_num(seed * emp as f64), CU[g]) }, !lock && emp > 0 && self.st.bal(g) >= seed, bw);
            reap = btn(ui, &format!("Thu hoạch ({})", ripe), ripe > 0, bw);
        });
        if sow { for i in 0..self.st.vuon.len() { if self.st.vuon[i].t.is_none() && self.st.pay_l(seed, g) { self.st.plant(i, tt); } } self.st.save(); }
        if reap {
            let mut got = std::collections::BTreeMap::new();
            for i in 0..self.st.vuon.len() { if self.st.vuon[i].t.is_some() && self.st.vuon[i].e <= now_ms() { let (k, n) = self.st.reap(i); *got.entry(k).or_insert(0) += n; } }
            self.say(format!("Thu được {}", got.iter().map(|(k, n)| format!("{} {}", n, HN[*k])).collect::<Vec<_>>().join(", "))); self.st.save();
        }
        let cw = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0 - 1.0; let mut act = None;
        let plots = self.st.vuon.clone();
        for (ri, ch) in plots.chunks(3).enumerate() {
            ui.horizontal(|ui| { for (j, p) in ch.iter().enumerate() {
                let i = ri * 3 + j;
                let (lab, sub, ok) = match p.t {
                    None => ("Ô trống".to_string(), if lock { String::new() } else { format!("{} {}", fmt_num(seed), CU[g]) }, false),
                    Some(k) => { let left = p.e - now_ms(); if left <= 0.0 { (HN[k].to_string(), "Chín, chạm để thu".into(), true) } else { (HN[k].to_string(), format!("{}{}", if p.w > 0 { "" } else { "Tưới · " }, mmss(left)), false) } }
                };
                let r = eg::Frame::NONE.fill(if ok { Color32::from_rgb(55, 90, 50) } else { C_CARD }).corner_radius(10).inner_margin(4).show(ui, |ui| { ui.set_width(cw - 8.0); ui.vertical_centered(|ui| {
                    let gp = p.t.map(|_| (1.0 - (p.e - now_ms()) / p.d).clamp(0.0, 1.0) as f32); let k = p.t.unwrap_or(0); let ww = cw - 8.0;
                    self.eg_draw(ui, ww, 48.0, Box::new(move |g: &Gfx, _t: f32, o: eg::Pos2| {
                        let (bx, by) = (o.x, o.y - 2.0);
                        if let Some(gp) = gp { let hh = 10.0 + gp * 26.0; let cx = bx + ww / 2.0; g.line(cx, by + 46.0, cx, by + 46.0 - hh, 3.0, hex("#5fb85a")); g.ell(cx - 7.0, by + 46.0 - hh * 0.6, 7.0, 3.5, -0.5, hex("#7bd94a")); g.ell(cx + 7.0, by + 46.0 - hh * 0.8, 7.0, 3.5, 0.5, hex("#7bd94a")); if gp >= 1.0 { g.circ(cx, by + 46.0 - hh, 5.0, [hex("#9fe0a0"), hex("#e0485a"), hex("#ff9fc0"), hex("#ffd84a"), hex("#ff6a3a"), hex("#c88aff"), hex("#ffffff")][k]); } }
                        g.rect(bx + 8.0, by + 46.0, ww - 16.0, 6.0, hex("#5a4a30"));
                    }));
                    ui.label(RichText::new(&lab).size(12.0)); ui.label(RichText::new(&sub).size(10.5).color(C_DIM));
                }); }).response.interact(eg::Sense::click());
                reg(&r, &format!("o{}", i), true);
                if r.clicked() { sfx("tap"); act = Some(i); }
            } });
        }
        if let Some(i) = act {
            let p = self.st.vuon[i].clone();
            match p.t {
                None => { if lock { self.say(need_t(tt)); } else if self.st.pay_l(seed, g) { self.st.plant(i, tt); } else { self.say(format!("Không đủ {}", CU[g])); } }
                Some(_) if p.e <= now_ms() => { let (k, n) = self.st.reap(i); self.say(format!("Thu được {} {}", n, HN[k])); }
                Some(_) => if p.w == 0 { self.st.water(i); },
            }
            self.st.save();
        }
        let px = self.st.plot_x();
        if self.st.vuon.len() < 12 && wide(ui, &format!("Mở thêm ô đất, {} hạ thạch", fmt_num(px)), self.st.xu >= px, false) { self.st.xu -= px; self.st.vuon.push(Default::default()); self.st.save(); }
    }
    fn e_alchemy(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); self.e_stage(ui);
        let tt = self.stg;
        note(ui, "Thảo dược trồng ở Dược viên, yêu đan rơi khi vượt ải, khoáng thạch đào ở Khoáng mạch. Luyện: giữ lửa khéo tay ra tới 4 viên. Nhanh: ra 1 viên.");
        for i in 0..4 {
            let need = RCP[i].2.iter().map(|(k, n)| format!("{} {}/{}", good_name(k, tt), self.st.has(k, tt), n)).collect::<Vec<_>>().join(", ");
            let ok = self.st.rc_ok(i, tt);
            let (mut a, mut b) = (false, false);
            card(ui, |ui| { ui.horizontal(|ui| {
                ui.vertical(|ui| { ui.set_width(ui.available_width() - 100.0); ui.label(RichText::new(rcp_name(i, tt)).size(15.0)); note(ui, &format!("{}. Đang có {}.", rcp_desc(i, tt), self.st.rc_n(i, tt))); ui.label(RichText::new(&need).size(12.0).color(if ok { C_GREEN } else { C_RED })); });
                ui.vertical(|ui| { a = btn(ui, "Luyện", ok, 90.0); b = btn(ui, "Nhanh", ok, 90.0); });
            }); });
            if a { self.st.rc_pay(i, tt); self.st.save(); self.lo = Some(Lo { i, t: tt, h: 0.35, z: 0.5, g: 0.0, tm: 9.0, ok: 0.0, all: 0.0, end: false, n: 0 }); self.open(Panel::Furnace); return; }
            if b { self.st.rc_pay(i, tt); self.st.rc_give(i, tt, 1); self.st.st_add("lo", 1.0); self.st.st_add("dan", 1.0); self.say(format!("Luyện được 1 {}", rcp_name(i, tt))); self.st.save(); }
        }
    }
    fn e_trade(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); self.e_stage(ui);
        let tt = self.stg; let g = GT[tt]; let lock = tt > self.st.max_tier();
        note(ui, &format!("Thương lái bốn phương mua bán vật liệu. Giá đổi mỗi 30 phút: mua lúc rẻ, bán lúc đắt. Còn {} phút tới đợt giá mới.", ((1.8e6 - now_ms() % 1.8e6) / 60000.0).ceil()));
        for (k, _) in GOODS {
            let p = (State::g_px(k, tt, 0) * 100.0).round(); let up = State::g_px(k, tt, 0) > State::g_px(k, tt, 1);
            let n = self.st.has(k, tt); let (mut a, mut b) = (false, false);
            card(ui, |ui| { ui.horizontal(|ui| {
                ui.vertical(|ui| { ui.set_width(ui.available_width() - 100.0); ui.label(RichText::new(good_name(k, tt)).size(15.0));
                    ui.label(RichText::new(format!("Giá {}%, {}. Có {}.", p, if up { "đang tăng" } else { "đang giảm" }, n)).size(12.0).color(if p > 105.0 { C_GREEN } else if p < 90.0 { C_RED } else { C_DIM }));
                    note(ui, &format!("Bán {} · Mua {} {}", fmt_num(State::sel_x(k, tt)), fmt_num(State::buy_x(k, tt)), CU[g])); });
                ui.vertical(|ui| { a = btn(ui, "Bán hết", n > 0, 90.0); b = btn(ui, "Mua 5", !lock && self.st.bal(g) >= State::buy_x(k, tt) * 5.0, 90.0); });
            }); });
            if a { let v = State::sel_x(k, tt) * n as f64; self.st.put(k, tt, -n); self.st.add_l(v, g); self.st.st_add("ban", n as f64); self.say(format!("Bán được {} {}", fmt_num(v), CU[g])); self.st.save(); }
            if b { self.st.pay_l(State::buy_x(k, tt) * 5.0, g); self.st.put(k, tt, 5); self.st.save(); }
        }
    }
    fn e_mine(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); self.e_stage(ui);
        let tt = self.stg; let lock = tt > self.st.max_tier();
        self.leg(ui, LegK::Rock);
        if tt == self.st.mo.t {
            let (v, o) = self.st.mo_now();
            txt(ui, &format!("Cá thợ mỏ đang đào ở {}: mỗi phút {:.1} {}. Tích tối đa 8 giờ, tắt game vẫn đào.", MN[tt], self.st.mo_rate(), CU[GT[tt]]));
            if wide(ui, &format!("Thu {} {}", fmt_num(v.floor()), CU[GT[tt]]), v >= 1.0 || o >= 1.0, true) { let m = self.st.mo_take(); self.say(m); self.st.save(); }
        } else {
            txt(ui, &format!("Đội thợ đang ở {}.", MN[self.st.mo.t]));
            if wide(ui, "Chuyển cả đội sang mỏ này", !lock, false) { let _ = self.st.mo_take(); self.st.mo.t = tt; self.st.mo.v = 0.0; self.st.mo.o = 0.0; self.st.mo.ts = now_ms(); self.st.save(); }
        }
        let miners = self.st.miners();
        h2(ui, &format!("Đội thợ {}/{} (cá từ giai đoạn {})", miners.len(), self.st.mo_slot(), TN[self.st.mo.t]));
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].tier() >= self.st.mo.t).collect();
        l.sort_by(|a, b| State::dig_p(&self.st.fish[*b]).partial_cmp(&State::dig_p(&self.st.fish[*a])).unwrap());
        let cw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let mut tog = None;
        for pair in l.chunks(2) { ui.horizontal(|ui| { for &i in pair {
            let f = self.st.fish[i].clone();
            if self.fish_tile(ui, &f, cw, &format!("sức đào {:.1}", State::dig_p(&f)), true, miners.contains(&i)) { tog = Some(f.id.clone()); }
        } }); }
        if let Some(id) = tog {
            let _ = self.st.mo_take();
            let mut l: Vec<String> = self.st.miners().iter().map(|&i| self.st.fish[i].id.clone()).collect();
            if let Some(p) = l.iter().position(|x| *x == id) { l.remove(p); } else { l.push(id); let sl = self.st.mo_slot(); if l.len() > sl { l.remove(0); } }
            self.st.mo.m = l; self.st.save();
        }
    }


    fn e_hunt(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui);
        note(ui, "Cá ra map tự đánh quái, kiếm kinh nghiệm, linh thạch, vật liệu, pháp bảo. Tắt game vẫn đánh tối đa 8 giờ. Đầy kinh nghiệm cần độ kiếp thì cá tự về hồ, độ xong lại tự đi.");
        txt(ui, &format!("Đang lịch luyện {}/{} con. Cảnh giới càng cao càng gửi được nhiều.", self.st.hunters(), self.st.h_max()));
        let mc = self.st.max_cg(); let mut go = None;
        for i in 0..MP.len() {
            let m = &MP[i]; let ok = mc >= m.a;
            let h = self.st.fish.iter().filter(|f| f.tk == "map" && f.mp as usize == i).count();
            let cd = self.st.bcd.get(&i.to_string()).copied().unwrap_or(0.0) - now_ms();
            let mut l3 = format!("Chiến lực quái {}", fmt_num(mob_cp(i)));
            if h > 0 { l3 += &format!(", {} con đang đánh", h); }
            if ok && cd <= 0.0 { l3 += ", boss đã xuất hiện"; }
            eg::Frame::NONE.fill(if ok { C_CARD } else { Color32::from_rgba_unmultiplied(25, 25, 30, 130) }).corner_radius(10).inner_margin(eg::Margin { left: 4, right: 8, top: 6, bottom: 6 }).show(ui, |ui| { ui.set_width(ui.available_width()); ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(eg::vec2(4.0, 50.0), eg::Sense::hover()); ui.painter().rect_filled(r, 2.0, c32(rk_color(m_t(i))));
                ui.vertical(|ui| { ui.set_width(ui.available_width() - 90.0);
                    ui.label(RichText::new(m.n).size(15.0).color(if ok { C_GOLD } else { C_DIM }));
                    note(ui, &format!("{}, quái cấp {}", cg_r(i), lv_r(i)));
                    ui.label(RichText::new(&l3).size(11.5).color(if h > 0 { Color32::from_rgb(143, 224, 172) } else { C_DIM }));
                });
                ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { if btn(ui, &if ok { "Vào".to_string() } else { format!("Cần {}", cg_name(m.a)) }, ok, 80.0) { go = Some(i); } });
            }); });
        }
        if let Some(i) = go { self.open(Panel::HMap(i)); self.hsc = None; }
    }
    fn e_bn(&self, ui: &mut eg::Ui) { ui.label(RichText::new(format!("Bạn có {} hạ thạch, {} ngọc, {} bản nguyên.", fmt_num(self.st.xu), fmt_num(self.st.ngoc), fmt_num(self.st.bn))).color(C_GOLD).size(13.0)); }
    fn e_deba(&mut self, ui: &mut eg::Ui) {
        if self.st.db.is_none() {
            txt(ui, "Bạn là một tồn tại cổ xưa vừa tỉnh giấc bên bờ tiên ao. Hãy chọn danh hiệu, tên ao và một thiên phú. Thiên phú tăng theo tông cấp, chọn rồi không đổi được.");
            let bw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let (mut a, mut b) = (false, false);
            ui.horizontal(|ui| { a = btn(ui, &format!("Danh hiệu: {}", self.db_n), true, bw); b = btn(ui, &format!("Ao: {}", self.db_p), true, bw); });
            if a { let t = self.db_n.clone(); self.ask_open(AskK::DbN, "Danh hiệu của bạn".into(), t); }
            if b { let t = self.db_p.clone(); self.ask_open(AskK::DbP, "Tên tiên ao".into(), t); }
            for (k, n, d) in TP {
                if row(ui, n, &format!("{} +{}%", d, (self.st.tp_v() * 100.0).round()), "Chọn", true) { self.st.db = Some(Db { n: self.db_n.clone(), p: self.db_p.clone(), tp: k.into() }); self.st.cong = now_ms(); self.say(format!("{} thức tỉnh!", self.db_n)); self.st.save(); return; }
            }
            return;
        }
        let db = self.st.db.clone().unwrap();
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect(); l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        let won = self.st.wd.iter().filter(|w| w.s >= 5).count(); let cur = (0..10).find(|&i| self.st.wd[i].s < 5);
        let tp = TP.iter().find(|t| t.0 == db.tp).unwrap();
        let rows = [
            ("Chủ nhân", format!("{}, {}, {}", db.n, cg_name(self.st.max_cg().min(CG_MAX)), tp.1)),
            ("Tiên ao", format!("{}, cấp {}", db.p, self.st.ao)),
            ("Vị diện", format!("{}{}", if won > 0 { format!("Đã chiếm {}, ", won) } else { String::new() }, cur.map_or("đã phá mọi vị diện".to_string(), |i| format!("đang nhắm {}", WD[i].0)))),
            ("Thần ngư", l.iter().take(5).map(|&i| { let f = &self.st.fish[i]; format!("{} ({}{}, {})", f.n, if f.hh.is_empty() { String::new() } else { format!("{}, ", hh_name(&f.hh)) }, HB[f.hb.min(6) as usize], cg_name(f.cg)) }).collect::<Vec<_>>().join("; ")),
            ("Thủy quân", format!("{} quân, sức chiến đấu {}", fmt_num(self.st.army_n()), fmt_num(self.st.army_p()))),
        ];
        eg::Frame::NONE.fill(Color32::from_rgba_unmultiplied(64, 51, 26, 150)).corner_radius(10).inner_margin(10).show(ui, |ui| { ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| ui.label(RichText::new("Đế Bá Bảng").color(C_GOLD).size(18.0).family(eg::FontFamily::Name("serif".into()))));
            eg::Grid::new("bang").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| { for (k, v) in &rows { ui.label(RichText::new(*k).color(C_GOLD).size(12.5)); ui.add(eg::Label::new(RichText::new(v).size(12.5)).wrap()); ui.end_row(); } });
        });
        h2(ui, tp.1); note(ui, &format!("{} +{}%, tăng theo tông cấp.", tp.2, (self.st.tp_v() * 100.0).round()));
        h2(ui, &format!("Mở rộng {}", db.p));
        note(ui, &format!("Cấp {}: kinh nghiệm cá và linh thạch kiếm được +{}%, mỗi quân đoàn chứa {} quân. Bạn có {} bản nguyên.", self.st.ao, self.st.ao * 3, fmt_num(self.st.cap_q()), fmt_num(self.st.bn)));
        let c = self.st.ao_x();
        if wide(ui, &format!("Nâng tiên ao, {} bản nguyên", fmt_num(c)), self.st.bn >= c, true) { self.st.bn -= c; self.st.ao += 1; self.st.save(); }
        note(ui, "Bản nguyên có được khi chinh phạt vị diện và gặp kỳ ngộ. Dùng để nâng tiên ao và thăng căn cốt cho cá (Đệ tử, mục Chỉ số).");
    }
    fn e_army(&mut self, ui: &mut eg::Ui, k: usize) {
        self.st.qd_fix(); self.e_bn(ui);
        ui.label(RichText::new(format!("Tổng {} quân, sức chiến đấu {}.", fmt_num(self.st.army_n()), fmt_num(self.st.army_p()))).color(C_GOLD));
        let cw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let mut sw = None;
        for p in [[0usize, 1], [2, 3]] { ui.horizontal(|ui| { for i in p {
            let c = hex(QD[i].2);
            let r = eg::Frame::NONE.fill(c32(alpha(c, if i == k { 0.7 } else { 0.3 }))).corner_radius(9).inner_margin(6).show(ui, |ui| { ui.set_width(cw - 12.0); ui.set_max_width(cw - 12.0); ui.vertical(|ui| {
                ui.add(eg::Label::new(RichText::new(QD[i].0).size(12.0).color(Color32::WHITE)).truncate()); ui.label(RichText::new(format!("{} quân, {}", fmt_num(self.st.qd[i].n), fmt_num(self.st.pw_q(i).round()))).size(11.0));
            }); }).response.interact(eg::Sense::click());
            reg(&r, QD[i].0, true); if r.clicked() { sw = Some(i); }
        } }); }
        if let Some(i) = sw { sfx("tap"); self.panel = Panel::Army(i); return; }
        let q = self.st.qd[k].clone(); let cap = self.st.cap_q();
        h2(ui, QD[k].0); note(ui, &format!("{}. Quân số {}/{}. Mỗi quân 30 hạ thạch.", QD[k].1, fmt_num(q.n), fmt_num(cap)));
        let can = (cap - q.n).min((self.st.xu / 30.0).floor()).max(0.0);
        let bw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0; let (mut a, mut b) = (false, false);
        ui.horizontal(|ui| { a = btn(ui, "Chiêu 10 quân, 300", can >= 10.0, bw); b = btn(ui, &if can > 0.0 { format!("Chiêu {} quân", fmt_num(can)) } else { "Đã đủ quân".into() }, can > 0.0, bw); });
        if a { self.st.recruit(k, 10.0); self.st.save(); }
        if b { self.st.recruit(k, can); self.st.save(); }
        let (tx, wn) = (self.st.tr_x(k), self.st.wp_n(k));
        if wide(ui, &format!("Luyện binh cấp {} (+12% mỗi cấp), {} hạ thạch", q.l, fmt_num(tx)), self.st.xu >= tx, false) { self.st.xu -= tx; self.st.qd[k].l += 1; self.st.save(); }
        if wide(ui, &format!("Binh khí cấp {} (+10% mỗi cấp), {} ngọc", q.e, wn), self.st.ngoc >= wn, false) { self.st.ngoc -= wn; self.st.qd[k].e += 1; self.st.save(); }
        let gn = self.st.gen(k).map(|f| format!("{}{}", f.n, if f.hh.is_empty() { String::new() } else { format!(", {}", hh_name(&f.hh)) })).unwrap_or("chưa có".into());
        h2(ui, &format!("Chủ tướng: {}", gn));
        note(ui, "Cá mạnh làm chủ tướng giúp quân mạnh hơn; cá đã hóa hình cầm quân giỏi hơn hẳn. Chạm vào cá đang chọn để cho nghỉ.");
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].stage() > 1).collect();
        l.sort_by(|a, b| { let (p, q) = (&self.st.fish[*a], &self.st.fish[*b]); (!q.hh.is_empty()).cmp(&!p.hh.is_empty()).then(q.cp().partial_cmp(&p.cp()).unwrap()) });
        l.truncate(12); let mut pick = None;
        for pair in l.chunks(2) { ui.horizontal(|ui| { for &fi in pair {
            let f = self.st.fish[fi].clone(); let o = (0..4).find(|&q| self.st.qd[q].g == f.id); let other = o.map_or(false, |q| q != k);
            let sub = if other { "Quân khác".to_string() } else if !f.hh.is_empty() { hh_name(&f.hh).to_string() } else { fmt_num(f.cp()) };
            if self.fish_tile(ui, &f, cw, &sub, !other, o == Some(k)) { pick = Some(f.id.clone()); }
        } }); }
        if let Some(id) = pick { let g = &mut self.st.qd[k].g; *g = if *g == id { String::new() } else { id }; self.st.save(); }
    }
    fn e_worlds(&mut self, ui: &mut eg::Ui) {
        self.st.qd_fix(); self.e_bn(ui);
        ui.label(RichText::new(format!("Sức chiến đấu thủy quân: {}.", fmt_num(self.st.army_p()))).color(C_GOLD));
        let (cx, cb, any_) = self.st.cong();
        if any_ && row(ui, "Cống phẩm ao vệ tinh", &format!("{} hạ thạch, {} bản nguyên, tích tối đa 12 giờ", fmt_num(cx), cb), "Thu", cx > 0.0) { self.st.take_cong(); self.st.save(); }
        let an = self.st.army_n(); let mut act = None;
        for i in 0..10 {
            let q = self.st.wd[i].clone(); let o = self.st.w_open(i); let done = q.s >= 5;
            let sub = if done && !q.c.is_empty() { wc_name(&q.c).to_string() } else if o && !done { format!("Địch {}{}", fmt_num(self.st.w_p(i, q.s)), if q.s == 4 { ", Thiên Đạo Ý Chí" } else { "" }) } else { String::new() };
            eg::Frame::NONE.fill(if o { C_CARD } else { Color32::from_rgba_unmultiplied(25, 25, 30, 130) }).corner_radius(10).inner_margin(eg::Margin { left: 4, right: 8, top: 6, bottom: 6 }).show(ui, |ui| { ui.set_width(ui.available_width()); ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(eg::vec2(4.0, 58.0), eg::Sense::hover()); ui.painter().rect_filled(r, 2.0, c32(hex(WD[i].2)));
                ui.vertical(|ui| { ui.set_width(ui.available_width() - 100.0);
                    ui.label(RichText::new(WD[i].0).size(14.5).color(if o { C_GOLD } else { C_DIM }));
                    note(ui, &if o { WD[i].1.to_string() } else { format!("Phá {} để mở", WD[i - 1].0) });
                    ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 4.0; for s in 0..5 { let (r, _) = ui.allocate_exact_size(eg::vec2(10.0, 10.0), eg::Sense::hover()); ui.painter().circle_filled(r.center(), 4.5, if s < q.s { Color32::from_rgb(255, 216, 74) } else { Color32::from_white_alpha(50) }); } });
                    if !sub.is_empty() { ui.label(RichText::new(&sub).size(11.0).color(C_DIM)); }
                });
                if o {
                    let (lab, ok, a) = if done { if q.c.is_empty() { ("Định đoạt".to_string(), true, 1) } else if q.cd > now_ms() { (format!("Chờ {} phút", ((q.cd - now_ms()) / 60000.0).ceil()), false, 0) } else { ("Càn quét".into(), an > 0.0, 0) } } else { ("Xuất chinh".into(), an > 0.0, 0) };
                    ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { if btn(ui, &lab, ok, 92.0) { act = Some((i, a)); } });
                }
            }); });
        }
        if let Some((i, a)) = act { if a == 1 { self.open(Panel::Decide(i)); } else if let Some(wr) = self.st.war_start(i) { self.war = Some(wr); self.open(Panel::War); self.st.save(); } return; }
        if an <= 0.0 { ui.label(RichText::new("Chưa có quân. Vào Thủy quân để chiêu binh trước.").color(C_RED)); }
    }


    fn e_event(&mut self, ui: &mut eg::Ui) {
        let e = &EV[day_n(0)];
        eg::Frame::NONE.fill(c32(alpha(hex(e.2), 0.3))).corner_radius(10).inner_margin(10).show(ui, |ui| { ui.set_width(ui.available_width());
            ui.label(RichText::new(e.0).color(C_GOLD).size(18.0).family(eg::FontFamily::Name("serif".into())));
            txt(ui, &format!("Hôm nay gọi về {}. Ngày mai: {}.", e.1.iter().map(|k| sp_name(k)).collect::<Vec<_>>().join(" và "), EV[day_n(1)].0));
        });
        txt(ui, &format!("Bạn có {} điểm sự kiện. Vượt ải, đào khoáng, luyện đan, kết đạo lữ đều được cộng điểm. Điểm dư giữ sang ngày sau.", fmt_num(self.st.evp.floor())));
        let l = self.st.ev_left();
        if wide(ui, &if l > 0 { format!("Vớt bong bóng báu (còn {} lượt)", l) } else { "Hết lượt vớt hôm nay".into() }, l > 0, true) { self.st.evd.n += 1; self.st.save(); self.bub = Some(BubG { t: 20.0, s: 0, b: vec![], n: 0.0, fx: vec![], end: false }); self.open(Panel::Bubble); return; }
        let t0 = self.st.max_tier();
        h2(ui, &format!("Đổi quà giai đoạn {}", TN[t0]));
        let xx = (EVP[t0] * 0.3).round();
        let mut rows: Vec<(char, usize, String, String, f64)> = vec![];
        for (j, k) in e.1.iter().enumerate() { if has_sp(k) { rows.push(('e', j, format!("Linh noãn {}", sp_name(k)), "Phẩm ngẫu nhiên theo giai đoạn".into(), EVP[t0])); } }
        for j in 0..RCP.len() { rows.push(('p', j, format!("2 {}", rcp_name(j, t0)), rcp_desc(j, t0), xx)); }
        rows.push(('y', 0, format!("10 {}", good_name("yd", t0)), format!("Nguyên liệu luyện đan giai đoạn {}", TN[t0]), xx));
        rows.push(('b', 0, format!("Một lá bùa {} cấp", TN[t0]), "Ngẫu nhiên".into(), (xx * 0.5).round()));
        rows.push(('n', 0, "5 ngọc".into(), String::new(), 100.0));
        for (c, j, n, d, cost) in rows {
            if row(ui, &n, &d, &format!("{} điểm", fmt_num(cost)), self.st.evp >= cost) { if let Some(m) = self.st.ev_ex(c, j, t0) { self.say(format!("Đổi được {}", m)); self.st.save(); } else { self.say("Chưa đổi được: hết chỗ hoặc thiếu điểm."); } }
        }
    }
    fn e_den(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui);
        let w = ui.available_width();
        let o = self.eg_draw(ui, w, 120.0, Box::new(move |g: &Gfx, t: f32, o: eg::Pos2| {
            let (cx, y) = (o.x + w / 2.0, o.y); let glow = 0.5 + 0.5 * (t * 2.0).sin();
            g.circ(cx, y + 70.0, 60.0, Color::new(1.0, 0.85, 0.4, 0.08 + 0.08 * glow));
            g.ell(cx, y + 92.0, 54.0, 18.0, 0.0, hex("#b8892f")); g.ell(cx, y + 84.0, 44.0, 22.0, 0.0, hex("#e0b14f"));
            g.tri(vec2(cx + 40.0, y + 80.0), vec2(cx + 78.0, y + 62.0), vec2(cx + 42.0, y + 90.0), hex("#e0b14f"));
            g.ell(cx, y + 62.0, 14.0, 8.0, 0.0, hex("#f5d27a")); g.circ(cx + 80.0, y + 58.0, 4.0 + 3.0 * glow, hex("#fff0b0"));
        }));
        txt(ui, &format!("Xoa đèn để gọi một con cá ngẫu nhiên. Sau {} lượt nữa chắc chắn ra Thánh phẩm trở lên.", 10 - self.st.pity.min(9)));
        note(ui, &LAMP.iter().enumerate().map(|(n, v)| format!("{} {}%", rk_name(n), v)).collect::<Vec<_>>().join(", "));
        let ok = self.st.ngoc >= 10.0 && self.st.room() && self.st.fish_room();
        if wide(ui, if self.st.fish_room() { "Xoa đèn, 10 ngọc" } else { "Các hồ hết chỗ" }, ok, true) { if let Some(n) = self.st.lamp() { let i = self.st.eggs.len() - 1; self.hatch(i); self.burst(o.x + w / 2.0, o.y + 60.0, rk_color(n), 30 + n * 8, 240.0); self.st.save(); } }
    }

    // ---------------- hộp nhập chữ ----------------
    fn eg_ask(&mut self, ctx: &eg::Context) -> (bool, bool, bool) {
        let Some(a) = self.ask.as_mut() else { return (false, false, false) };
        let (mut done, mut cancel, mut suggest) = (false, false, false);
        let first = !a.opened;
        if first { a.opened = true; macroquad::miniquad::window::show_keyboard(true); }
        let lw = self.g.lw;
        eg::Window::new(a.title.as_str()).collapsible(false).resizable(false).order(eg::Order::Foreground)
            .anchor(eg::Align2::CENTER_TOP, [0.0, 120.0]).fixed_size([lw - 70.0, 0.0])
            .show(ctx, |ui| {
                let r = ui.add(eg::TextEdit::singleline(&mut a.text).char_limit(if matches!(a.k, AskK::Log) { 120 } else { 24 }).desired_width(f32::INFINITY).font(eg::TextStyle::Heading));
                if first { r.request_focus(); }
                if r.lost_focus() && ui.input(|i| i.key_pressed(eg::Key::Enter)) { done = true; }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if btn(ui, "Lưu", true, 80.0) { done = true; }
                    if btn(ui, "Gợi ý", true, 80.0) { suggest = true; }
                    if btn(ui, "Hủy", true, 80.0) { cancel = true; }
                });
            });
        if suggest { a.text = match a.k { AskK::Fish(_) => new_name(&a.text), AskK::DbN => DB_N[(DB_N.iter().position(|x| *x == a.text).map_or(0, |p| p + 1)) % DB_N.len()].into(), AskK::DbP => DB_P[(DB_P.iter().position(|x| *x == a.text).map_or(0, |p| p + 1)) % DB_P.len()].into(), AskK::Gift => a.text.clone(), AskK::Log => ["Bị giật", "Bị đứng", "Chữ bị tràn", "Bấm không ăn", "Hình hiển thị sai", "Mất đồ hoặc tiền"][(a.text.len() * 7 + 1) % 6].into() }; }
        (done, cancel, suggest)
    }
    fn ask_finish(&mut self, done: bool, cancel: bool) {
        let Some(a) = self.ask.as_ref() else { return };
        let name: String = a.text.chars().filter(|c| !c.is_control() && *c != '<' && *c != '>').collect::<String>().trim().to_string();
        if done && !name.is_empty() {
            let k = a.k.clone(); self.ask = None; macroquad::miniquad::window::show_keyboard(false);
            match k {
                AskK::Fish(id) => if let Some(i) = self.st.find(&id) { self.st.fish[i].n = name.clone(); self.say(format!("Đã đổi tên thành {}.", name)); self.st.save(); },
                AskK::DbN => self.db_n = name,
                AskK::DbP => self.db_p = name,
                AskK::Log => self.nk_dau(&name),
                AskK::Gift => { let m = self.st.gift(&name); self.say(m); self.st.save(); }
            }
        } else if cancel || done { self.ask = None; macroquad::miniquad::window::show_keyboard(false); }
    }
}
