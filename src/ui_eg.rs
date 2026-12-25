// Giao diện bảng bằng egui: khung bảng, chủ đề màu, các ô thông dụng, và các bảng đã chuyển sang.
// Hình tự vẽ (cá, trợ thủ…) trong bảng egui: chừa chỗ bằng egui rồi vẽ đè bằng macroquad sau khi egui vẽ xong.
use super::*;
use egui_macroquad::egui as eg;
use eg::{Color32, RichText};
use crate::da::{self, rgb, Khung, K};

pub const C_GOLD: Color32 = Color32::from_rgb(232, 200, 120);
pub const C_INK: Color32 = Color32::from_rgb(230, 236, 230);
pub const C_DIM: Color32 = Color32::from_rgb(150, 170, 168);
pub const C_PANEL: Color32 = Color32::from_rgb(12, 24, 27);
pub const C_GREEN: Color32 = Color32::from_rgb(143, 224, 172);
pub const C_RED: Color32 = Color32::from_rgb(255, 130, 120);
pub fn c32(c: Color) -> Color32 { Color32::from_rgba_unmultiplied((c.r * 255.0) as u8, (c.g * 255.0) as u8, (c.b * 255.0) as u8, (c.a * 255.0) as u8) }

/// cài phông chữ và màu cho egui (gọi một lần)
pub fn setup(ctx: &eg::Context) {
    let mut fd = eg::FontDefinitions::default();
    fd.font_data.insert("vn".into(), std::sync::Arc::new(eg::FontData::from_static(include_bytes!("../assets/chu_thuong.ttf"))));
    fd.font_data.insert("serif".into(), std::sync::Arc::new(eg::FontData::from_static(include_bytes!("../assets/chu_tieu_de.ttf"))));
    for f in [eg::FontFamily::Proportional, eg::FontFamily::Monospace] { fd.families.entry(f).or_default().insert(0, "vn".into()); }
    fd.families.insert(eg::FontFamily::Name("serif".into()), vec!["serif".into(), "vn".into()]);
    ctx.set_fonts(fd);
    let mut v = eg::Visuals::dark();
    v.panel_fill = C_PANEL; v.window_fill = C_PANEL; v.extreme_bg_color = Color32::from_rgb(8, 16, 18);
    v.override_text_color = Some(C_INK);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(40, 66, 70); v.widgets.inactive.bg_fill = Color32::from_rgb(40, 66, 70);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(56, 88, 92); v.widgets.hovered.bg_fill = Color32::from_rgb(56, 88, 92);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(150, 116, 52); v.widgets.active.bg_fill = Color32::from_rgb(150, 116, 52);
    v.selection.bg_fill = Color32::from_rgb(150, 116, 52); v.selection.stroke = eg::Stroke::new(1.0_f32, C_GOLD);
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
pub fn reg(r: &eg::Response, label: &str, on: bool) {
    if r.clicked() { crate::nhatky::bam(label); } if !on || r.rect.min.y > 4000.0 { return; }
    // phần còn thấy của nút; bị cuộn khuất quá nửa thì ghi riêng
    let (c, q) = (r.rect, r.interact_rect); if q.is_positive() && q.height() > c.height() * 0.5 { super::note_btn(q.min.x, q.min.y, q.width(), q.height(), label, false); } else { super::KHUAT.with(|b| b.borrow_mut().push((Rect::new(c.min.x, c.min.y, c.width(), c.height()), label.to_string()))); }
}
// ---------- ô thông dụng ----------
pub fn h2(ui: &mut eg::Ui, t: &str) { da::muc(ui, t); }
pub fn note(ui: &mut eg::Ui, t: &str) { ui.label(RichText::new(t).color(C_DIM).size(12.5)); }
pub fn txt(ui: &mut eg::Ui, t: &str) { ui.label(RichText::new(t).size(14.0)); }
/// nút rộng hết bề ngang
pub fn wide(ui: &mut eg::Ui, t: &str, on: bool, hi: bool) -> bool { let w = ui.available_width(); da::nut(ui, t, if hi { K::Vang } else { K::Xanh }, eg::vec2(w, 44.0), on, None) }
/// như `wide`, có biểu tượng đứng trước
pub fn wide_i(ui: &mut eg::Ui, b: &str, t: &str, on: bool, hi: bool) -> bool { let w = ui.available_width(); da::nut(ui, t, if hi { K::Vang } else { K::Xanh }, eg::vec2(w, 44.0), on, Some(b)) }
pub fn btn(ui: &mut eg::Ui, t: &str, on: bool, w: f32) -> bool { da::nut(ui, t, K::Xanh, eg::vec2(w, 34.0), on, None) }
/// hàng nút chọn một trong nhiều; trả về ô vừa bấm
pub fn chon(ui: &mut eg::Ui, ten: &[&str], cur: usize) -> Option<usize> { let v: Vec<(String, Option<String>)> = ten.iter().map(|t| (t.to_string(), None)).collect(); da::the_dau(ui, &v, cur, &|_| true, 0) }
/// một dòng: tiêu đề, mô tả, nút bên phải; trả về true khi bấm nút
pub fn row(ui: &mut eg::Ui, title: &str, sub: &str, lab: &str, on: bool) -> bool { row_i(ui, "", title, sub, lab, on) }
/// như `row`, có ô biểu tượng ở đầu dòng
pub fn row_i(ui: &mut eg::Ui, bieu: &str, title: &str, sub: &str, lab: &str, on: bool) -> bool { row_c(ui, bieu, WHITE, title, sub, lab, on) }
/// `mau`: màu viền ô biểu tượng (trắng là không có ô)
pub fn row_c(ui: &mut eg::Ui, bieu: &str, mau: Color, title: &str, sub: &str, lab: &str, on: bool) -> bool {
    da::ngu(title); let r = dong_the(ui, bieu, mau, lab, on, |ui| { ui.label(RichText::new(title).size(14.5)); if !sub.is_empty() { note(ui, sub); } }); da::ngu(""); r
}

/// biểu tượng của một tính năng theo tên
pub fn bt_ten(n: &str) -> &'static str {
    match n { "Nhiệm vụ" => "f_nhiemvu", "Thành tựu" => "f_thanhtuu", "Thỉnh cầu" => "f_thinhcau", "Linh Tuyền" => "f_linhtuyen", "Thám hiểm" => "f_thamhiem", "Sự kiện" => "f_sukien", "Đèn thần" => "f_denthan", "Đua cá" => "f_duaca", "Đào khoáng" => "f_mo", "Dược viên" => "f_vuon", "Đan phòng" => "f_dan", "Thương hội" => "f_thuonghoi", "Tiền trang" => "f_tientrang", "Khu chợ" => "f_cho", "Túi đồ" => "f_tui", "Vòng quay" => "f_vongquay",
        "Lịch luyện" => "f_lichluyen", "Vượt ải" => "f_vuotai", "Thí Luyện Tháp" => "f_thap", "Cảnh giới" => "f_canhgioi", "Động phủ" => "f_dongphu", "Nghiên cứu" => "f_nghiencuu", "Bảng chiến lực" => "f_banglc", "Đế Bá" => "f_deba", "Thủy quân" => "f_thuyquan", "Chinh phạt" => "f_chinhphat", "Kỳ ngộ" => "f_kyngo", "Phi Thăng Bảng" => "f_phithang", "Đồ giám" => "f_dogiam", "Trợ thủ" => "pt_oc", "Nền bể" => "f_nen",
        "Sao lưu, mã quà" => "f_saoluu", "Hướng dẫn" => "f_huongdan", "Nhật ký lỗi" => "f_nhatky", "Âm thanh" => "f_amthanh", "Nhạc nền" => "f_nhac", "Chớp sáng" => "f_chop", "Rèn pháp bảo" => "f_ren", "Kho pháp bảo" => "f_kho", "Vạn Tông Bảng" => "f_tongbang", "Bí cảnh" => "f_bicanh", "Boss thế giới" => "f_thegioi", _ => "" }
}
/// thẻ có biểu tượng, nội dung tự chọn và một nút; trả về true khi bấm nút
pub fn dong_the(ui: &mut eg::Ui, bieu: &str, mau: Color, lab: &str, on: bool, f: impl FnOnce(&mut eg::Ui)) -> bool {
    let co = !bieu.is_empty(); let nut = [(lab, on, K::Vang)]; let l = da::the_hinh(ui, if co { 44.0 } else { 0.0 }, if co { 44.0 } else { 26.0 }, da::THE, None, if lab.is_empty() { &[] } else { &nut }, false, f); let cat = ui.clip_rect();
    if co { if mau == WHITE { da::hinh(cat, bieu, l.anh.center().x, l.anh.center().y, 48.0, 1.0, 0.0); } else { da::o_tai(cat, l.anh, bieu, mau, "", true); } }
    l.nut.is_some()
}
/// thẻ việc cần làm: tên, thanh tiến độ, quà và nút nhận
pub fn dong_viec(ui: &mut eg::Ui, bieu: &str, ten: &str, co: f64, can: f64, qua: &[(&str, String)], xong: bool) -> bool {
    let du = co >= can; dong_the(ui, bieu, WHITE, if xong { "Đã nhận" } else if du { "Nhận" } else { "" }, du && !xong, |ui| {
        ui.label(RichText::new(ten).size(14.5).color(if xong { C_DIM } else { C_INK })); let w = ui.available_width(); da::thanh(ui, w, 13.0, if xong { 1.0 } else { (co / can.max(1.0)) as f32 }, if du || xong { rgb(0x4fae76) } else { rgb(0xd9a441) }, &format!("{}/{}", fmt_num(co.min(can)), fmt_num(can)));
        if !qua.is_empty() { da::dong(ui, qua, 12.5, C_GOLD); }
    })
}
pub fn xu_bt(g: usize) -> &'static str { ["xu0", "xu1", "xu2", "xu3"][g.min(3)] }
/// biểu tượng của việc trong nhiệm vụ và thành tựu
pub fn bt_viec(k: &str) -> &'static str { match k { "fed" => "nd_no", "coin" => "f_mo", "ai" => "f_vuotai", "giet" => "f_lichluyen", "hai" => "f_vuon", "dan" => "f_dan", "play" => "nd_than", "hatch" => "noan", "cau" => "f_linhtuyen", "don" => "f_thinhcau", "sold" => "t_detu", "thap" => "f_thap", "lai" => "t_ket", "cure" => "med1", "kill" => "eq03", "tu" => "sn3", "dex" => "f_dogiam", "cg" => "f_canhgioi", "th" => "f_thap", "tb" => "f_tongbang", "hh" => "t_detu", "gieo" => "f_vuon", "lo" => "f_dan", "quai" | "boss" => "f_lichluyen", "ren" => "f_ren", "xa" => "f_thamhiem", "ev" => "f_sukien", "dl" => "f_dongphu", "ban" => "f_thuonghoi", "wdn" => "f_chinhphat", "tg" => "f_thegioi", "thang" => "f_duaca", "td" => "f_kyngo", k if k.starts_with("rk") => "u_sao", _ => "f_nhiemvu" } }
/// chỗ trống: biểu tượng mờ và một câu gợi ý
pub fn trong(ui: &mut eg::Ui, bieu: &str, t: &str) { ui.add_space(18.0); let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 64.0), eg::Sense::hover()); da::hinh(ui.clip_rect(), bieu, r.center().x, r.center().y, 60.0, 0.55, 0.6); ui.vertical_centered(|ui| { ui.set_max_width(w * 0.86); ui.label(RichText::new(t).size(13.5).color(C_DIM)); }); ui.add_space(10.0); }
/// chữ nhỏ canh giữa, tối đa hai dòng, bắt đầu từ y
pub fn chu2(ui: &eg::Ui, cx: f32, y: f32, t: &str, z: f32, c: Color32, w: f32) { let mut j = eg::text::LayoutJob::simple(t.into(), eg::FontId::proportional(z), c, w); j.halign = eg::Align::Center; j.wrap.max_rows = 2; let g = ui.painter().layout_job(j); ui.painter().galley(eg::pos2(cx, y), g, c); }
/// nguyên liệu cần: biểu tượng và số có/cần, đủ thì xanh, thiếu thì đỏ
pub fn can_do(ui: &mut eg::Ui, l: &[(String, i64, i64)]) { da::hang(ui, 20.0, true, |ui| { ui.spacing_mut().item_spacing = eg::vec2(8.0, 2.0); for (b, co, can) in l { let c = if co >= can { C_GREEN } else { C_RED }; let g = ui.painter().layout_no_wrap(format!("{}/{}", fmt_num(*co as f64), can), eg::FontId::proportional(12.0), c); let (r, _) = ui.allocate_exact_size(eg::vec2(g.size().x + 24.0, 22.0), eg::Sense::hover()); da::hinh(ui.clip_rect(), b, r.min.x + 11.0, r.center().y, 24.0, 1.0, 0.0); let h = g.size().y; ui.painter().galley(eg::pos2(r.min.x + 23.0, r.center().y - h / 2.0), g, c); } }); }
/// vòng ngũ hành khắc chế
pub fn khac_che(ui: &mut eg::Ui) { h2(ui, "Ngũ hành tương khắc"); let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 40.0), eg::Sense::hover()); let cat = ui.clip_rect(); let l = ["kim", "moc", "tho", "thuy", "hoa", "kim"]; let b = w / 6.0; for (i, k) in l.iter().enumerate() { let x = r.min.x + b * (i as f32 + 0.5); da::hinh(cat, &format!("le_{}", k), x, r.center().y - 6.0, 26.0, 1.0, 0.0); da::vua(ui, x, r.max.y - 5.0, vs(&t("LE")[*k][0]), 11.0, C_DIM, b, 0.5); if i < 5 { da::hinh(cat, "u_toi", x + b / 2.0, r.center().y - 6.0, 14.0, 0.7, 0.0); } } }
/// hình vẽ đè sau egui
pub type Ov = Box<dyn Fn(&Gfx, f32)>;

/// mọi bảng đều dùng khung egui; bảng chưa chuyển thân thì vẽ thân kiểu cũ bên trong
pub fn is_eg(p: &Panel) -> bool { !matches!(p, Panel::None) }

impl App {
    fn eg_title(&self) -> String {
        match &self.panel {
            p if !matches!(p, Panel::Act | Panel::Log | Panel::Lau(_) | Panel::Quest | Panel::Ach | Panel::Ng | Panel::Ban | Panel::Nen | Panel::DongPhu | Panel::Realms | Panel::Ptb | Panel::Luu | Panel::Bank | Panel::Tui(_) | Panel::Don | Panel::Help | Panel::Update | Panel::Food | Panel::Market(_)) => self.panel_title(),
            Panel::Act => self.st.ten_tong(), Panel::Lau(i) => crate::bando::LAU[*i].n.into(), Panel::Quest => "Nhiệm vụ".into(), Panel::Ach => "Thành tựu".into(), Panel::Ng => "Nghiên cứu".into(),
            Panel::Ban => "Trợ thủ".into(), Panel::Nen => "Nền bể".into(), Panel::DongPhu => "Động phủ".into(), Panel::Realms => "Cảnh giới".into(),
            Panel::Ptb => "Phi Thăng Bảng".into(), Panel::Luu => "Sao lưu và mã quà".into(), Panel::Log => "Nhật ký lỗi".into(), Panel::Bank => "Tiền trang".into(), Panel::Tui(_) => "Túi đồ".into(),
            Panel::Don => "Thỉnh cầu các tông môn".into(), Panel::Help => "Cách chơi".into(), Panel::Update => "Cập nhật".into(), Panel::Food => "Chọn mồi".into(),
            Panel::Market(_) => "Khu chợ".into(), _ => String::new(),
        }
    }
    /// biểu tượng cạnh tiêu đề của từng bảng
    fn bt_bang(&self) -> &'static str {
        match &self.panel { Panel::Lau(i) => crate::bando::LAU[*i].it.first().map_or("t_map", |n| bt_ten(n)), Panel::Info(_) | Panel::List | Panel::Hatched(_) => "t_detu", Panel::Breed => "t_ket", Panel::Bag => "f_kho", Panel::Rank => "f_banglc", Panel::Shop(_) => "t_shop", Panel::Act => "t_map", Panel::Food => "nd_no", Panel::Ht => "t_hanh", Panel::Bd => "f_bicanh", Panel::Fight => "f_lichluyen", Panel::Furnace => "f_dan", Panel::War => "f_chinhphat", Panel::HMap(_) => "f_lichluyen", Panel::Bubble => "f_sukien", Panel::Update => "f_capnhat", Panel::Decide(_) => "f_thuyquan",
            p => { let q = format!("{:?}", p); let q = q.split('(').next().unwrap_or(""); super::act_all().into_iter().flat_map(|g| g.1).find(|(n, p)| !matches!(*n, "Âm thanh" | "Nhạc nền" | "Chớp sáng") && format!("{:?}", p).split('(').next() == Some(q)).map_or("", |(n, _)| bt_ten(n)) } }
    }
    /// chỗ vẽ tự do trong bảng, cắt gọn trong ô
    pub fn eg_draw(&mut self, ui: &mut eg::Ui, w: f32, h: f32, f: Box<dyn Fn(&Gfx, f32, eg::Pos2)>) -> eg::Pos2 {
        let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover());
        let clip = ui.clip_rect().intersect(r); let o = r.min;
        if clip.intersects(r) { self.ov.push((clip, Box::new(move |g: &Gfx, t: f32| f(g, t, o)))); }
        o
    }

    /// mỗi khung hình: bảng egui (nếu có) và hộp nhập chữ
    pub fn eg_frame(&mut self) {
        if !self.egui_ok { self.egui_ok = true; egui_macroquad::cfg(|ctx| setup(ctx)); }
        self.ov.clear(); da::xoa();
        if self.panel == Panel::None { self.back.clear(); }
        let ppp = self.g.s;
        let show_panel = is_eg(&self.panel) && self.ask.is_none(); // đang nhập chữ thì chỉ hiện hộp nhập
        let mut ask_res: Option<(bool, bool, bool)> = None;
        egui_macroquad::ui(|ctx| {
            ctx.set_pixels_per_point(ppp);
            if show_panel { self.eg_panel(ctx); }
            if self.ask.is_some() { ask_res = Some(self.eg_ask(ctx)); }
        });
        let s = self.g.s; let kep = |c: &eg::Rect| unsafe { get_internal_gl().quad_gl.scissor(Some(((c.min.x * s) as i32, (c.min.y * s) as i32, (c.width() * s).ceil() as i32, (c.height() * s).ceil() as i32))); };
        if show_panel || self.ask.is_some() {
            if self.ask.is_some() && !show_panel { self.g.rect(0.0, 0.0, self.g.lw, self.g.lh, Color::new(0.0, 0.0, 0.0, 0.45)); }
            for k in da::lay_duoi() { if k.st < 0.0 { continue; } kep(&k.cat); self.g.hop(k.r.min.x, k.r.min.y, k.r.width(), k.r.height(), k.st, k.c, k.c2); }
            unsafe { get_internal_gl().quad_gl.scissor(None); }
            egui_macroquad::draw();
        }
        let t = self.t;
        for (c, h) in da::lay_tren() { kep(&c); self.g.ve_tren(&h); }
        for (clip, f) in &self.ov { kep(clip); f(&self.g, t); }
        for (c, h) in da::lay_cuoi() { kep(&c); self.g.ve_tren(&h); }
        unsafe { get_internal_gl().quad_gl.scissor(None); }
        // phần vẽ kiểu cũ trong bảng
        if self.ask.is_none() { self.run_legs(); } else { self.legs.clear(); }
        if let Some((done, cancel, _)) = ask_res { self.ask_finish(done, cancel); }
    }

    /// khóa nhớ chỗ cuộn của trang đang mở. Trang có nhiều thẻ thì mỗi thẻ một chỗ, đổi thẻ không bị kéo theo chỗ cũ
    pub fn khoa_cuon(&self) -> String {
        match &self.panel {
            Panel::Info(_) => format!("{:?}/{}/{}", self.panel, self.itab, if self.itab != 3 { 0 } else if self.tb_da { 9 } else { self.tb_o }), Panel::Food => format!("Food/{}", self.ft),
            Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade => format!("{:?}/{}", self.panel, self.stg), _ => format!("{:?}", self.panel),
        }
    }
    fn eg_panel(&mut self, ctx: &eg::Context) {
        let (lw, lh) = (self.g.lw, self.g.lh);
        let rect = eg::Rect::from_min_size(eg::pos2(10.0, 50.0), eg::vec2(lw - 20.0, lh - 64.0));
        // chạm ra ngoài bảng thì đóng
        let outside = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().map_or(false, |p| !rect.contains(p)));
        let back = ctx.input(|i| i.key_pressed(eg::Key::Escape)) || is_key_pressed(KeyCode::Back);
        let mut close = outside || back;
        let title = self.eg_title();
        let bieu = self.bt_bang(); let man = eg::Rect::from_min_size(eg::pos2(0.0, 0.0), eg::vec2(lw, lh)); da::khoi(man, rect, da::BANG, rgb(0x173840), rgb(0x0a181c));
        eg::Area::new(eg::Id::new("bang")).fixed_pos(rect.min).order(eg::Order::Middle).show(ctx, |ui| {
            eg::Frame::NONE.inner_margin(eg::Margin { left: 13, right: 13, top: 11, bottom: 12 }).show(ui, |ui| {
                ui.set_width(rect.width() - 26.0); ui.set_min_height(rect.height() - 23.0); ui.set_max_height(rect.height() - 23.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    if !bieu.is_empty() { da::bt(ui, bieu, 32.0); }
                    let phai = if matches!(self.panel, Panel::Info(_)) { 128.0 } else { 46.0 }; let cho = ui.available_width() - phai; let mut z = 21.0; let f = |z: f32| eg::FontId::new(z, eg::FontFamily::Name("serif".into())); while z > 14.0 && ui.painter().layout_no_wrap(title.clone(), f(z), C_GOLD).size().x > cho { z -= 0.5; }
                    ui.add(eg::Label::new(RichText::new(&title).color(Color32::from_rgb(250, 222, 150)).font(f(z))).truncate());
                    ui.with_layout(eg::Layout::right_to_left(eg::Align::Center), |ui| { if da::nut_bt(ui, "u_dong", "Đóng", K::Do, eg::vec2(38.0, 34.0)) { close = true; }
                        if let Panel::Info(id) = &self.panel { let n = self.st.fish.len(); if let (Some(i), true) = (self.st.find(id), n > 1) { ui.spacing_mut().item_spacing.x = 5.0; let mut toi = None; if da::nut_bt(ui, "u_toi", "›", K::Xanh, eg::vec2(34.0, 34.0)) { toi = Some((i + 1) % n); } if da::nut_bt(ui, "u_lui", "‹", K::Xanh, eg::vec2(34.0, 34.0)) { toi = Some((i + n - 1) % n); } if let Some(j) = toi { let v = self.sv.get(&self.khoa_cuon()).copied().unwrap_or(0.0); self.panel = Panel::Info(self.st.fish[j].id.clone()); self.sv.insert(self.khoa_cuon(), v); } } } });
                });
                { let (r, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), 7.0), eg::Sense::hover()); da::khoi(man, r, da::GACH, rgb(0xe6bb58), WHITE); }
                // các thẻ
                let giai = |n: &str| (n.to_string(), None); let co = |n: &str, b: &str| (n.to_string(), Some(b.to_string()));
                let tabs: Option<(Vec<(String, Option<String>)>, u8)> = match &self.panel {
                    Panel::Market(t) => Some((["Phù", "Trận", "Kinh", "Áo", "Đồ", "Noãn", "Chợ"].map(giai).to_vec(), *t)),
                    Panel::Tui(t) => Some((vec![co("Pháp bảo", "eq02"), co("Đan dược", "tu3"), co("Vật liệu", "khoang4")], *t)),
                    Panel::Food => Some((TN.map(giai).to_vec(), self.ft as u8)),
                    Panel::Shop(t) => Some((vec![co("Cá", "t_detu"), co("Thuốc", "med1"), co("Bể", "f_nen"), co("Rương", "f_kho")], *t)),
                    
                    Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade => Some((TN.map(giai).to_vec(), self.stg as u8)),
                    _ => None,
                };
                if let Panel::Info(id) = &self.panel { let bao = self.hs_bao(id); if let Some(i) = da::the_hai_dong(ui, &crate::ho_so::THE_HS, self.itab as usize, bao) { self.itab = i as u8; } }
                if let Some((names, cur)) = tabs {
                    let theo = matches!(self.panel, Panel::Food | Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade); let mt = self.st.max_tier();
                    if let Some(i) = da::the_dau(ui, &names, cur as usize, &|i| !theo || i <= mt, 0) {
                        match &self.panel { Panel::Market(_) => self.panel = Panel::Market(i as u8), Panel::Tui(_) => self.panel = Panel::Tui(i as u8), Panel::Food => self.ft = i, Panel::Shop(_) => self.panel = Panel::Shop(i as u8), Panel::Mine | Panel::Garden | Panel::Alchemy | Panel::Trade => self.stg = i, _ => {} }
                    }
                }
                ui.add_space(4.0);
                // cuộn tự làm: egui trượt quá xa sau mỗi lần vuốt và còn trôi tiếp cả khi bảng đã đóng
                if let (Panel::Info(id), 3) = (self.panel.clone(), self.itab) { if let Some(i) = self.st.find(&id) { self.tb_ghim(ui, i); } }
                let key = self.khoa_cuon();
                if key != self.slast { self.svel = 0.0; self.sdrag = false; self.slast = key.clone(); }
                let off0 = self.sv.get(&key).copied().unwrap_or(0.0);
                let out = eg::ScrollArea::vertical().auto_shrink([false, false]).id_salt(&key).drag_to_scroll(false).vertical_scroll_offset(off0).show(ui, |ui| {
                    ui.set_width(ui.available_width() - 6.0);
                    match self.panel.clone() {
                        Panel::Act => self.e_act(ui), Panel::Lau(i) => self.e_lau(ui, i), Panel::Quest => self.e_quest(ui), Panel::Ach => self.e_ach(ui), Panel::Ng => self.e_ng(ui),
                        Panel::Ban => self.e_ban(ui), Panel::Nen => self.e_nen(ui), Panel::DongPhu => self.e_dp(ui), Panel::Realms => self.e_realms(ui),
                        Panel::Ht => self.e_ht(ui), Panel::Bc => self.e_bc(ui), Panel::Bd => self.e_bd(ui), Panel::Tg => self.e_tg(ui), Panel::Tb => self.e_tb(ui), Panel::Ptb => self.e_ptb(ui), Panel::Luu => self.e_luu(ui), Panel::Log => self.e_log(ui), Panel::Bank => self.e_bank(ui), Panel::Tui(t) => self.e_tui(ui, t),
                        Panel::Don => self.e_don(ui), Panel::Help => self.e_help(ui), Panel::Update => self.e_update(ui), Panel::Food => self.e_food(ui),
                        Panel::Market(t) => self.e_market(ui, t),
                        Panel::Event => self.e_event(ui), Panel::Den => self.e_den(ui),
                        Panel::Hunt => self.e_hunt(ui), Panel::DeBa => self.e_deba(ui), Panel::Army(k) => self.e_army(ui, k), Panel::Worlds => self.e_worlds(ui),
                        Panel::Bag => self.e_bag(ui), Panel::Tower => self.e_tower(ui), Panel::Pass => self.e_pass(ui), Panel::Garden => self.e_garden(ui), Panel::Alchemy => self.e_alchemy(ui), Panel::Trade => self.e_trade(ui), Panel::Mine => self.e_mine(ui),
                        Panel::Shop(t) => self.e_shop(ui, t), Panel::List => self.e_list(ui), Panel::Breed => self.e_breed(ui), Panel::Hatched(id) => self.e_hatched(ui, &id),
                        Panel::Rank => self.e_rank(ui), Panel::Dex => self.e_dex(ui), Panel::Decide(i) => self.e_decide(ui, i), Panel::Tde => self.e_tde(ui), Panel::Xa => self.e_xa(ui),
                        Panel::Info(id) => self.e_info(ui, &id), Panel::Fight => self.e_fight(ui), Panel::Furnace => self.e_lo(ui), Panel::Cau(i) => self.e_cau(ui, i), Panel::Dua => self.e_dua(ui), Panel::Bubble => self.e_bong(ui),
                        Panel::War => self.e_tran_chien(ui), Panel::HMap(i) => self.e_hmap(ui, i), Panel::Wheel => self.e_quay(ui), Panel::None => {}
                    }
                    ui.add_space(16.0);
                });
                let max = (out.content_size.y - out.inner_rect.height()).max(0.0); self.vung = (out.inner_rect.min.y, out.inner_rect.max.y);
                let (down, pressed, origin, dy, dt, dragging) = ui.input(|i| (i.pointer.primary_down(), i.pointer.any_pressed(), i.pointer.press_origin(), i.pointer.delta().y, i.stable_dt.clamp(0.001, 0.1), i.pointer.is_decidedly_dragging()));
                let mut off = match self.sv.get(&key) { Some(&v) if v != off0 => v, _ => out.state.offset.y }; // trang vừa tự đặt chỗ cuộn (về đầu trang) thì theo trang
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
        // giữa trận: chạm ra ngoài khung không thoát; bấm Đóng ở boss thế giới thì dừng lượt này và vẫn ghi sát thương đã gây
        let tran = self.panel == Panel::Fight && self.bt.as_ref().map_or(false, |b| b.end == 0); let dung = tran && !outside && self.bt.as_ref().map_or(false, |b| b.tg.is_some());
        if dung && close { if let Some(b) = self.bt.as_mut() { b.end = 2; b.cut.0 = 0.0; } }
        if close && self.ask.is_none() && !dung && !(tran && outside) { self.panel = if outside { self.back.clear(); Panel::None } else { self.lui() }; }
    }

    /// vẽ cá vừa trong khung r, phần thừa bị cắt ở mép khung
    pub fn ca_tai(&mut self, cat: eg::Rect, r: eg::Rect, f: &Fish, dim: f32) {
        let la_ng = !f.hh.is_empty() && f.ng == 0; let clip = cat.intersect(if la_ng { r.shrink(0.8) } else { r.expand(1.0) }); if !clip.is_positive() { return; } let (k, lk) = (f.k.clone(), look(f)); let sz = (r.height() * 0.37).min(r.width() * 0.225); let c = r.center() + eg::vec2(sz * 0.42, 0.0); let ph = f.x * 10.0;
        let ng = la_ng.then(|| nguoi::dang(f)); let nua = r.width().min(r.height()) * 0.5; let gi = r.center(); // đã hóa hình thì hiện khuôn mặt người
        self.ov.push((clip, Box::new(move |g: &Gfx, t: f32| { if let Some(d) = &ng { if g.nguoi_mat(&lk, d, gi.x, gi.y, nua, t + ph, dim) { return; } } g.fish(&k, &lk, c.x, c.y, sz, 1.0, t + ph, 0.0, dim) })));
    }
    /// khung chân dung viền màu phẩm, có cá bơi (hay khuôn mặt người đã hóa hình) bên trong
    pub fn chan_dung(&mut self, cat: eg::Rect, r: eg::Rect, f: &Fish, dim: f32) { if !cat.intersects(r) { return; } let c = rk_color(f.rk()); da::khoi(cat, r, da::O_DO, if dim < 0.6 { mix(c, rgb(0x2a383b), 0.7) } else { c }, c); self.ca_tai(cat, r.shrink(2.5), f, dim); }
    /// lưới hai cột các ô cá; `sub(self, i)` cho dòng phụ, chọn được không, đang chọn không. Trả về cá vừa chạm
    pub fn luoi_ca(&mut self, ui: &mut eg::Ui, l: &[usize], sub: impl Fn(&App, usize) -> (String, bool, bool)) -> Option<usize> {
        let mut hit = None; da::luoi(ui, 2, l.len(), 56.0, |ui, j, r| {
            let cat = ui.clip_rect(); let i = l[j]; let id = ui.id().with(("oca", self.st.fish[i].id.as_str())); let (s, ok, sel) = sub(self, i); let q = ui.interact(r, id, if ok { eg::Sense::click() } else { eg::Sense::hover() }); if ok { reg(&q, &self.st.fish[i].n, true); } if q.clicked() { sfx("tap"); hit = Some(i); }
            if !cat.intersects(r) { return; } let f = self.st.fish[i].clone(); let an = ok && q.is_pointer_button_down_on();
            let (a, b) = if sel { (rgb(0x6d5524), rgb(0x3b2d14)) } else if !ok { (rgb(0x182427), rgb(0x121c1f)) } else if an { (rgb(0x2f626a), rgb(0x1f454b)) } else { (rgb(0x21424a), rgb(0x152b30)) }; da::khoi(cat, r, if sel { da::VANG } else { da::THE }, a, b);
            let p = eg::Rect::from_min_size(r.min + eg::vec2(5.0, 5.0), eg::vec2(58.0, r.height() - 10.0)); self.chan_dung(cat, p, &f, if ok { 1.0 } else { 0.4 }); let x = p.max.x + 7.0; let w = r.max.x - x - 6.0;
            da::vua(ui, x, r.center().y - 9.0, &f.n, 13.5, if ok { C_INK } else { C_DIM }, w, 0.0);
            if s.is_empty() { da::vien_tai(ui, x, r.center().y + 10.0, rk_name(f.rk()), rk_color(f.rk())); } else { da::vua(ui, x, r.center().y + 10.0, &s, 11.5, if ok { C_GOLD } else { C_DIM }, w, 0.0); }
            if sel { da::de(cat, "u_ok", r.max.x - 9.0, r.min.y + 9.0, 18.0); }
        }); hit
    }
    /// lưới ô vật phẩm: biểu tượng, số lượng, tên hai dòng bên dưới; trả về ô vừa chạm
    fn luoi_do(&mut self, ui: &mut eg::Ui, l: &[(String, String, i64, usize)], chon: Option<usize>) -> Option<usize> {
        let mut hit = None; da::luoi(ui, 4, l.len(), 98.0, |ui, j, r| {
            let (b, ten, n, tt) = &l[j]; let q = ui.interact(r, ui.id().with(("do", b.as_str())), eg::Sense::click()); reg(&q, ten, true); if q.clicked() { sfx("tap"); hit = Some(j); } let cat = ui.clip_rect(); if !cat.intersects(r) { return; }
            let z = (r.width() - 4.0).min(60.0); let o = eg::Rect::from_center_size(eg::pos2(r.center().x, r.min.y + z / 2.0), eg::vec2(z, z)); if chon == Some(j) { da::khoi(cat, o.expand(3.0), da::VANG, rgb(0x6d5524), rgb(0x3b2d14)); } da::o_tai(cat, o, b, rk_color(*tt), &if *n > 0 { format!("x{}", fmt_num(*n as f64)) } else { String::new() }, true); chu2(ui, r.center().x, o.max.y + 4.0, ten, 11.0, C_INK, r.width());
        }); hit
    }
    /// quả trứng tự đung đưa trong khung r
    pub fn trung_tai(&mut self, cat: eg::Rect, r: eg::Rect, c: Color, sd: f32) { let kep = cat.intersect(r); if !kep.is_positive() { return; } self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| { let z = (r.width() * 0.40).min(r.height() * 0.40); let q = r.center(); g.fx_egg(q.x, q.y, z, (t * 2.0 + sd).sin() * 0.05, mix(c, hex("#f6efd8"), 0.55), c, 0.0, sd * 3.0 + 1.0); }))); }
    /// luyện khí: rèn, thêm yêu hồn, phân giải
    fn e_ren(&mut self, ui: &mut eg::Ui, tt: usize) {
        let g = GT[tt]; h2(ui, "Luyện khí"); note(ui, &format!("Rèn từ khoáng thạch, yêu đan, thảo dược. Mỗi lần rèn tốn {} {}.", fmt_num(U[tt] * 10.0), CU[g]));
        let co = self.st.has("hon", tt); if row_c(ui, &format!("hon{}", tt), rk_color(tt), &format!("Thêm {} (có {})", HON[tt], co), "Chắc chắn lên một phẩm và mạnh hơn 25%", if self.lkh { "Đang thêm" } else { "Thêm vào" }, true) { self.lkh = !self.lkh; }
        let hon = self.lkh; let rr = (tt + if hon { 1 } else { 0 }).min(6); let m = if hon { 1.25 } else { 1.0 };
        for i in 0..EQN.len() {
            let can: Vec<(String, i64, i64)> = CR[i].iter().map(|(k, v)| (format!("{}{}", k, tt), self.st.has(k, tt), *v as i64)).collect(); let ok = self.st.lk_ok(i, tt, hon);
            let l = da::the_hinh(ui, 58.0, 58.0, da::THE, None, &[("Rèn", ok, K::Vang)], false, |ui| { ui.label(RichText::new(format!("{} +{} đến {}", EQN[i], ((4 + rr * 7) as f64 * m).round(), ((10 + rr * 7) as f64 * m).round())).size(14.5)); da::vien(ui, rk_name(rr), rk_color(rr)); can_do(ui, &can); });
            da::o_tai(ui.clip_rect(), l.anh, &format!("eq{}{}", i, rr), rk_color(rr), "", true);
            if l.nut.is_some() { if let Some(e) = self.st.forge(i, tt, hon) { self.say(format!("Rèn được {} {} +{}. Vào Túi đồ để trang bị.", EQN[i], rk_name(e.r), e.v)); self.st.save(); } }
        }
        note(ui, "Có 8% ra phẩm cao hơn một bậc.");
        // vật hộ kiếp của đội ra trận và các con đang chờ
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| { let f = &self.st.fish[i]; !State::vk_mien(f) && f.cg < CG_MAX && (f.full9() || self.st.team.contains(&f.id)) }).collect(); l.sort_by_key(|&i| { let f = &self.st.fish[i]; (!self.st.team.contains(&f.id), !f.full9(), std::cmp::Reverse(f.cg)) }); l.truncate(8);
        if !l.is_empty() { h2(ui, "Vật hộ kiếp"); note(ui, "Thiếu vật này thì thiên kiếp không giáng. Đội ra trận xếp trước, tự độ kiếp cũng để dành nguyên liệu cho đội trước."); for i in l { self.the_vk(ui, i, true); } }
        h2(ui, "Phân giải"); note(ui, "Đập pháp bảo trong kho thành khoáng thạch cùng phẩm. Đồ đang mặc trên cá không bị đập."); let mut dap = None;
        for xr in 0..5usize { let n = self.st.bag.iter().filter(|e| e.r <= xr).count(); if n == 0 && xr > 0 && self.st.bag.iter().filter(|e| e.r == xr).count() == 0 { continue; } if row_c(ui, &format!("khoang{}", xr), rk_color(xr), &format!("Đồ {}{}", TN[xr], if xr > 0 { " trở xuống" } else { "" }), &format!("{} món trong kho", n), "Đập", n > 0) { dap = Some(xr); } }
        if let Some(xr) = dap { let m = self.st.smash(xr); self.say(m); self.st.save(); }
    }
    /// hai đội đối mặt: bên trái đội mình, bên phải địch, giữa là chiến lực
    pub fn doi_dau(&mut self, ui: &mut eg::Ui, ten: &str, minh: &[usize], dich: &[Unit], v: f32, ho: f64) {
        let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 154.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x33283a), rgb(0x1a1822)); da::vua(ui, r.center().x, r.min.y + 17.0, ten, 16.0, C_GOLD, w - 20.0, 0.5);
        let pw = ((w - 74.0) / 2.0 / 3.0 - 4.0).min(58.0); let y = r.min.y + 34.0; let ta: f64 = minh.iter().map(|&i| self.st.fish[i].cp()).sum();
        for j in 0..3 {
            let p = eg::Rect::from_min_size(eg::pos2(r.min.x + 8.0 + j as f32 * (pw + 4.0), y), eg::vec2(pw, 62.0)); if let Some(&i) = minh.get(j) { let f = self.st.fish[i].clone(); self.chan_dung(cat, p, &f, 1.0); da::de(cat, &format!("le_{}", f.le), p.max.x - 7.0, p.max.y - 5.0, 18.0); } else { da::khoi(cat, p, da::O_DO, rgb(0x46606a), rgb(0x46606a)); da::hinh(cat, "t_detu", p.center().x, p.center().y, 26.0, 0.3, 1.0); }
            if let Some(u) = dich.get(j) { let p = eg::Rect::from_min_size(eg::pos2(r.max.x - 8.0 - pw - j as f32 * (pw + 4.0), y), eg::vec2(pw, 62.0)); da::khoi(cat, p, da::O_DO, rgb(0xcf5a4c), rgb(0xcf5a4c)); self.ca_tai(cat, p.shrink(2.5), &u.f, 1.0); da::de(cat, &format!("le_{}", u.f.le), p.min.x + 7.0, p.max.y - 5.0, 18.0); if u.boss { da::de_chu(cat, "Trùm", p.center().x, p.min.y + 2.0, 10.0, WHITE, 0.5, Some(rgb(0xcf5a4c))); } }
        }
        da::hinh(cat, "f_lichluyen", r.center().x, y + 31.0, 46.0, 1.0, 0.0); let hon = ta >= ho; da::vua(ui, r.min.x + 10.0, r.max.y - 34.0, "Đội bạn", 11.0, C_DIM, w / 2.0, 0.0); da::vua(ui, r.max.x - 10.0, r.max.y - 34.0, "Địch", 11.0, C_DIM, w / 2.0, 1.0);
        da::vua(ui, r.min.x + 10.0, r.max.y - 17.0, &fmt_num(ta), 16.0, if hon { C_GREEN } else { C_RED }, w / 2.0 - 66.0, 0.0); da::vua(ui, r.max.x - 10.0, r.max.y - 17.0, &fmt_num(ho), 16.0, C_INK, w / 2.0 - 66.0, 1.0);
        // giữa hai con số: mức dễ khó và cấp nên có
        let (dc, dm) = if v < 0.0 { sosuc::muc(ta, ho) } else { App::doan_chu(v) }; let vw = ui.painter().layout_no_wrap(dc.into(), eg::FontId::proportional(11.0), Color32::WHITE).size().x + 14.0; da::vien_tai(ui, r.center().x - vw / 2.0, r.max.y - 34.0, dc, dm); da::vua(ui, r.center().x, r.max.y - 14.0, &format!("nên từ cấp {}", sosuc::cap_hop(ho)), 11.5, C_INK, 120.0, 0.5);
    }
    pub fn e_wallet(&self, ui: &mut eg::Ui) {
        let mut l = vec![("xu0", fmt_num(self.st.xu.floor())), ("ngoc", fmt_num(self.st.ngoc.floor()))];
        for g in 1..4 { let v = self.st.bal(g); if v >= 1.0 { l.push((xu_bt(g), fmt_num(v.floor()))); } }
        da::vi_tien(ui, &l);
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
        let cw = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0 - 1.0;
        for pair in items.chunks(2) {
            ui.horizontal(|ui| {
                for (n, p) in pair {
                    let lock = self.st.khoa(n);
                    let bd = self.act_badge(n);
                    let sub = match lock { Some(c) => format!("Mở khi đạt {}", cg_name(c)), None => bd.clone() };
                    let (r, resp) = ui.allocate_exact_size(eg::vec2(cw, 54.0), eg::Sense::click()); reg(&resp, n, true); let cat = ui.clip_rect(); let co = !bd.is_empty() && !matches!(*n, "Âm thanh" | "Nhạc nền" | "Chớp sáng" | "Sao lưu, mã quà"); let giu = resp.is_pointer_button_down_on();
                    let (a, b) = if lock.is_some() { (rgb(0x182427), rgb(0x121c1f)) } else if giu { (rgb(0x2f626a), rgb(0x1f454b)) } else { (rgb(0x244b53), rgb(0x16313a)) }; da::khoi(cat, r, if co { da::VANG } else { da::THE }, a, b);
                    da::hinh(cat, bt_ten(n), r.min.x + 28.0, r.center().y, 44.0, if lock.is_some() { 0.6 } else { 1.0 }, if lock.is_some() { 1.0 } else { 0.0 }); if lock.is_some() { da::hinh(cat, "u_khoa", r.min.x + 40.0, r.center().y + 12.0, 20.0, 1.0, 0.0); } if co { da::hinh(cat, "u_canh", r.max.x - 5.0, r.min.y + 5.0, 18.0, 1.0, 0.0); }
                    let tx = r.min.x + 54.0; let tw = r.max.x - tx - 6.0; let mut z = 14.5; let pt = ui.painter(); let mau = if lock.is_some() { C_DIM } else { C_INK }; while z > 11.0 && pt.layout_no_wrap(n.to_string(), eg::FontId::proportional(z), mau).size().x > tw { z -= 0.5; }
                    let g = pt.layout_no_wrap(n.to_string(), eg::FontId::proportional(z), mau); if sub.is_empty() { pt.galley(eg::pos2(tx, r.center().y - g.size().y / 2.0), g, mau); } else { let gs = pt.layout(sub.clone(), eg::FontId::proportional(11.0), if lock.is_some() { C_DIM } else { C_GREEN }, tw); let h = g.size().y + gs.size().y; let y = r.center().y - h / 2.0; let gy = g.size().y; pt.galley(eg::pos2(tx, y), g, mau); pt.galley(eg::pos2(tx, y + gy), gs, C_GREEN); }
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
        let i = (self.st.streak % 7) as usize; let roi = self.st.day.got > 0; let qua: Vec<(&str, String)> = (0..7).map(|j| { let l = &t("LOGIN")[j]; if let Some(x0) = l["x"].as_f64() { let (v, g) = self.st.st_pay2(x0); (xu_bt(g), fmt_num(v)) } else if let Some(m) = l["m"].as_u64() { (["med0", "med1", "med2", "med3", "med4", "med5", "med6"][m.min(6) as usize], format!("x{}", l["c"].as_u64().unwrap_or(1))) } else { ("ngoc", format!("x{}", vf(&l["n"]))) } }).collect();
        let str_ = self.st.streak; da::luoi(ui, 7, 7, 78.0, |ui, j, r| {
            let cat = ui.clip_rect(); let done = j < i || (roi && j as u32 == (str_ + 6) % 7); let nay = j == i && !roi; let (a, b) = if nay { (rgb(0x6d5524), rgb(0x3b2d14)) } else if done { (rgb(0x1d4a3c), rgb(0x143028)) } else { (rgb(0x21424a), rgb(0x152b30)) };
            da::khoi(cat, r, if nay { da::VANG } else { da::THE }, a, b); let cx = r.center().x; da::vua(ui, cx, r.min.y + 13.0, &format!("Ngày {}", j + 1), 11.0, if nay { C_GOLD } else { C_DIM }, r.width() - 4.0, 0.5);
            da::hinh(cat, qua[j].0, cx, r.min.y + 38.0, 34.0, if done { 0.35 } else { 1.0 }, 0.0); if done { da::de(cat, "u_ok", cx, r.min.y + 38.0, 26.0); } da::vua(ui, cx, r.max.y - 13.0, &qua[j].1, 12.0, C_INK, r.width() - 4.0, 0.5);
        });
        if wide_i(ui, "u_qua", if roi { "Hôm nay đã nhận" } else { "Nhận quà hôm nay" }, !roi, true) { let m = self.st.login(); self.say(format!("Điểm danh: {}", m)); self.st.save(); }
        h2(ui, "Nhiệm vụ hôm nay");
        let (rv, rg) = self.st.st_pay2(100.0 + self.st.lv as f64 * 10.0);
        for j in self.st.day.q.clone() {
            let q = &t("DQ")[j]; let n = self.st.dq_n(j); let need = vf(&q[2]); let done = self.st.day.ok.contains_key(&j.to_string());
            if dong_viec(ui, bt_viec(vs(&q[0])), &format!("{} {} {}", vs(&q[1]), need, vs(&q[3])), n, need, &[(xu_bt(rg), fmt_num(rv)), ("ngoc", "2".into())], done) { let m = self.st.dq_claim(j); self.say(m); self.st.save(); }
        }
    }
    fn e_ach(&mut self, ui: &mut eg::Ui) {
        let a = t("ACH").as_array().unwrap().clone();
        // việc nhận được đưa lên đầu, việc đã xong xuống cuối
        let mut l: Vec<(u8, usize)> = a.iter().enumerate().filter(|(_, q)| crate::extras::ach_ok(vs(&q[0]))).map(|(i, q)| { let k = vs(&q[0]); let tier = self.st.ach.get(k).copied().unwrap_or(0) as usize; (if tier > 2 { 2 } else if self.st.ach_v(k) >= vf(&q[2][tier]) { 0 } else { 1 }, i) }).collect(); l.sort();
        for (_, i) in l {
            let q = &a[i]; let k = vs(&q[0]); let tier = self.st.ach.get(k).copied().unwrap_or(0) as usize; let goal = vf(&q[2][tier.min(2)]); let v = self.st.ach_v(k);
            let ten = format!("{}{} · {}", vs(&q[1]), if tier > 0 { format!(" ({}/3)", tier) } else { String::new() }, vs(&q[3])); let qua = [("ngoc", format!("{}", [3, 8, 20][tier.min(2)]))];
            if dong_viec(ui, bt_viec(k), &ten, v, goal, if tier > 2 { &[] } else { &qua }, tier > 2) { let m = self.st.ach_claim(i); self.say(m); self.st.save(); }
        }
    }
    fn e_ng(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui);
        for (k, n, d) in RS {
            let l = self.st.rs(k) as usize; let gia = if l > 4 { "Tối đa".into() } else { fmt_num(RC5[l]) };
            if dong_the(ui, &format!("rs_{}", k), WHITE, &gia, l < 5 && self.st.xu >= RC5[l.min(4)], |ui| { ui.label(RichText::new(format!("{} · bậc {}", n, l)).size(14.5)); da::cham(ui, l, 5, rgb(0xe0b252)); note(ui, d); }) { if self.st.research(k) { self.st.save(); } }
        }
    }
    fn e_ban(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); note(ui, "Trợ thủ sống trong bể và làm việc ở mọi hồ.");
        for (k, n, d, cx, cn) in PT {
            let has = self.st.pet(k); let lab = if has { "Đã có".to_string() } else if cx > 0.0 { fmt_num(cx) } else { format!("{} ngọc", cn) }; let ok = !has && self.st.xu >= cx && self.st.ngoc >= cn;
            let mau = if has { rgb(0x4fae76) } else { rgb(0x5f8a92) }; let l = da::the_hinh(ui, 62.0, 62.0, da::THE, None, &[(&lab, ok, K::Vang)], false, |ui| { ui.label(RichText::new(n).size(15.0)); note(ui, d); }); da::o_tai(ui.clip_rect(), l.anh, &format!("pt_{}", k), mau, "", true);
            if l.nut.is_some() && self.st.buy_pet(k) { self.say(format!("{} đã vào bể!", n)); self.st.save(); }
        }
    }
    fn e_nen(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); if row_i(ui, "u_tu", "Sắp xếp đồ trong bể", "Kéo từng món trang trí tới chỗ bạn thích", "Sắp xếp", !self.st.de.is_empty()) { self.sap_vao(); return; }
        h2(ui, "Trời trong bể"); if let Some(i) = chon(ui, &["Theo giờ thật", "Ban ngày", "Ban đêm"], self.st.ngd as usize) { self.st.ngd = i as u8; self.st.save(); } note(ui, "Dạ nguyệt luôn là đêm, Hoàng hôn luôn là chiều."); let (dem, rang) = self.st.dem_nay(); h2(ui, "Nền bể");
        for (k, n, c, _) in BG {
            let on = self.st.bg == k; let own = k.is_empty() || self.st.bgs.contains_key(k); let lab = if on { "Đang dùng".into() } else if own { "Dùng".into() } else { format!("{} ngọc", c) };
            let l = da::the_hinh(ui, 116.0, 84.0, if on { da::VANG } else { da::THE }, None, &[(&lab, !on && (own || self.st.ngoc >= c), K::Vang)], false, |ui| { ui.label(RichText::new(n).size(15.0)); if on { note(ui, "Đang bày trong bể"); } });
            let r = l.anh; let cat = ui.clip_rect(); da::khoi(cat, r, da::O_DO, rgb(0xc9a050), rgb(0x14262b)); let kep = cat.intersect(r.shrink(3.0)); if kep.is_positive() { self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| thu_nho(g, r.min.x, r.min.y, r.width() / 380.0, || g.nen(r.min.x, r.min.y, 380.0, r.height() * 380.0 / r.width(), t, k, dem, rang))))); }
            if l.nut.is_some() && self.st.set_bg(k) { self.st.save(); }
        }
    }
    fn e_dp(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); note(ui, "Xây càng cao càng tốn, nhưng cộng thêm vĩnh viễn cho cả đàn.");
        if let Some(k) = chon(ui, &["Nâng 1 cấp", "10 cấp", "Tối đa"], self.dpx) { self.dpx = k; }
        for i in 0..DL.len() {
            let (k, mut c, mut g) = self.st.dl_nhieu(i, [1, 10, 999][self.dpx]); if k == 0 { c = self.st.dl_x(i); g = self.st.dl_n(i); }
            let mut lab = fmt_num(c); if g > 0.0 { lab += &format!(" + {} ngọc", g); } if self.dpx > 0 && k > 0 { lab = format!("+{} cấp\n{}", k, lab); }
            if row_i(ui, &format!("dl_{}", DL[i].k), &format!("{} · cấp {}", DL[i].n, self.st.dl(DL[i].k)), DL[i].d, &lab, k > 0) { let mut m = 0; while m < k && self.st.dl_up(i) { m += 1; } if m > 0 { self.say(format!("{} lên cấp {}!", DL[i].n, self.st.dl(DL[i].k))); self.st.save(); } }
        }
        h2(ui, "Túi Càn Khôn");
        if row_i(ui, "f_tui", "Mỏ tích được 24 giờ thay vì 8 giờ", "", if self.st.tui > 0 { "Đã có" } else { "20.000" }, self.st.tui == 0 && self.st.xu >= 2e4) { let _ = self.st.mo_take(); self.st.xu -= 2e4; self.st.tui = 1; self.say("Đã có Túi Càn Khôn."); self.st.save(); }
        h2(ui, "Danh hiệu");
        for (i, (n, c)) in TIT.iter().enumerate() {
            if i as u32 > self.st.tit + 1 { break; }
            let have = (i as u32) < self.st.tit;
            if row_i(ui, "le_kim", n, if have { "" } else { "Kinh nghiệm cá +3%" }, &if have { "Đã có".into() } else { fmt_num(*c) }, i as u32 == self.st.tit && self.st.xu >= *c) { self.st.xu -= c; self.st.tit += 1; self.say(format!("Tông môn được phong danh hiệu {}!", n)); self.st.save(); }
        }
    }
    fn e_realms(&mut self, ui: &mut eg::Ui) {
        let mc = self.st.max_cg(); let gi = t("GI");
        note(ui, "Đầy kinh nghiệm ở cấp cuối mỗi cảnh giới thì thiên kiếp giáng xuống để lên cảnh giới mới. Ải cuối mỗi giới phải phá ở Vượt ải mới phi thăng lên giới trên được.");
        for c in 1..=CG_MAX {
            for g in 0..4 { if vf(&gi[g][2]) as u32 == c { h2(ui, &format!("{} · {}", vs(&gi[g][0]), vs(&gi[g][1]))); } }
            let (v, g) = brk(c - 1); let gate = matches!(c - 1, 18 | 33 | 42); let dat = c <= mc; let nay = c == mc; let m = rk_color(crate::economy::t_of_c(c)); let nen = if nay { Some((rgb(0x6d5524), rgb(0x3b2d14))) } else if dat { None } else { Some((rgb(0x182427), rgb(0x121c1f))) };
            let l = da::the_hinh(ui, 38.0, 38.0, if nay { da::VANG } else { da::THE }, nen, &[], false, |ui| { ui.label(RichText::new(cg_name(c)).size(15.0).color(if dat { C_GOLD } else { C_INK })); note(ui, &format!("Cấp {} đến {}{}", c * 10, (c * 10 + 9).min(459), if gate { " · cần phá ải" } else { "" })); if !dat { da::dong(ui, &[("t_ket", String::new()), (xu_bt(g), fmt_num(v))][1..], 12.0, C_DIM); } });
            let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::VIEN, if dat { mix(m, WHITE, 0.1) } else { rgb(0x2a383b) }, if dat { mix(m, BLACK, 0.25) } else { rgb(0x1a2629) }); da::vua(ui, l.anh.center().x, l.anh.center().y, &c.to_string(), 15.0, if dat { da::e32(rgb(0x1c1420)) } else { C_DIM }, 34.0, 0.5); if dat && !nay { da::de(cat, "u_ok", l.anh.max.x - 3.0, l.anh.max.y - 3.0, 17.0); }
        }
    }
    fn e_ptb(&mut self, ui: &mut eg::Ui) {
        da::vi_tien(ui, &[("td", format!("{} tiên duyên", self.st.tdu))]); ui.label(RichText::new(format!("{}.", self.st.td_txt())).color(C_GOLD).size(13.5));
        note(ui, &format!("Đệ tử từ {} trở lên có thể phi thăng ở Đệ tử, mục Chỉ số.", cg_name(PTC)));
        if self.st.pt.is_empty() { trong(ui, "f_phithang", "Chưa có đệ tử nào phi thăng."); return; }
        for p in self.st.pt.clone() {
            let f = Fish { k: p.k.clone(), g: p.g.clone(), n: p.n.clone(), ..Default::default() }; let l = da::the_hinh(ui, 74.0, 54.0, da::THE, None, &[], false, |ui| { ui.label(RichText::new(&p.n).size(15.0)); note(ui, &format!("{} · cấp {} · {}", cg_name(p.cg), p.lv, rk_name(p.r))); da::dong(ui, &[("td", format!("+{} tiên duyên", p.td))], 12.5, C_GOLD); });
            let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, rk_color(p.r), rk_color(p.r)); self.ca_tai(cat, l.anh.shrink(2.5), &f, 1.0);
        }
    }
    fn e_luu(&mut self, ui: &mut eg::Ui) {
        self.e_sao_luu(ui);
        h2(ui, "Mã quà");
        if wide(ui, "Nhập mã quà", true, false) { self.ask_open(AskK::Gift, "Nhập mã quà".into(), String::new()); }
        if self.st.adm > 0 {
            h2(ui, "Quản trị");
            note(ui, "Chỉ chủ game dùng. Mọi tính năng đã mở, không cần đạt cảnh giới.");
            for (k, n) in [("tien", "Thêm tài nguyên"), ("skin", "Mở hết 24 skin"), ("trung", "Thêm 3 linh noãn"), ("cap", "Mọi đệ tử lên 10 cấp"), ("ngay", "Làm mới nhiệm vụ hôm nay"), ("tat", "Tắt quyền quản trị")] {
                if wide(ui, n, true, false) { let m = self.st.adm_do(k); self.st.save(); self.say(m); }
            }
        }
    }
    fn e_bank(&mut self, ui: &mut eg::Ui) {
        note(ui, "Mỗi giới dùng một loại linh thạch. Hàng của giới nào thì trả bằng tiền giới đó.");
        let gi = t("GI"); let so: Vec<f64> = (0..4).map(|g| self.st.bal(g).floor()).collect();
        da::luoi(ui, 2, 4, 66.0, |ui, g, r| { let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x21424a), rgb(0x152b30)); da::hinh(cat, xu_bt(g), r.min.x + 28.0, r.center().y, 46.0, 1.0, 0.0); let x = r.min.x + 54.0; let w = r.max.x - x - 6.0; da::vua(ui, x, r.center().y - 15.0, &fmt_num(so[g]), 16.0, C_GOLD, w, 0.0); da::vua(ui, x, r.center().y + 3.0, CU[g], 12.0, C_INK, w, 0.0); da::vua(ui, x, r.center().y + 18.0, vs(&gi[g][0]), 11.0, C_DIM, w, 0.0); });
        for g in 0..3 {
            h2(ui, &format!("Đổi {} và {}", CU[g], CU[g + 1])); let bw = (ui.available_width() - 14.0) / 3.0; let k = 1100.0; let (co, tren) = (self.st.bal(g), self.st.bal(g + 1)); let mut chon = 0;
            ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; if da::nut(ui, "Đổi 1.100", K::Xanh, eg::vec2(bw, 38.0), co >= k, Some(xu_bt(g))) { chon = 1; } if da::nut(ui, "Đổi hết", K::Vang, eg::vec2(bw, 38.0), co >= k, Some(xu_bt(g))) { chon = 2; } if da::nut(ui, "Đổi 1", K::Xanh, eg::vec2(bw, 38.0), tren >= 1.0, Some(xu_bt(g + 1))) { chon = 3; } });
            note(ui, &format!("1.100 {} đổi lấy 1 {}; 1 {} đổi lấy 950 {}.", CU[g], CU[g + 1], CU[g + 1], CU[g]));
            match chon { 1 => { self.st.pay_l(k, g); self.st.add_l(1.0, g + 1); self.st.save(); } 2 => { let m = (co / k).floor(); self.st.pay_l(m * k, g); self.st.add_l(m, g + 1); self.st.save(); } 3 => { self.st.pay_l(1.0, g + 1); self.st.add_l(950.0, g); self.st.save(); } _ => {} }
        }
    }
    fn e_tui(&mut self, ui: &mut eg::Ui, tab: u8) {
        match tab {
            0 => {
                let mut idx: Vec<usize> = (0..self.st.bag.len()).collect(); idx.sort_by(|a, b| { let (p, q) = (&self.st.bag[*a], &self.st.bag[*b]); (q.r, q.v as i64).cmp(&(p.r, p.v as i64)) });
                if idx.is_empty() { trong(ui, "f_kho", "Chưa có pháp bảo nào. Pháp bảo rơi từ tháp, trùm và lịch luyện, hoặc tự rèn ở Luyện Khí Các."); return; }
                note(ui, &format!("{} pháp bảo. Chạm vào một món để xem, trang bị cho cá hoặc bán.", self.st.bag.len()));
                if let Some(j) = self.tc.filter(|&j| j < self.st.bag.len()) {
                    let e = self.st.bag[j].clone(); let gia = format!("Bán {} {}", fmt_num(eq_x(&e)), CU[GT[e.r]]); let (d0, d1) = (EQN[e.i], crate::trangbi::ten_cs(e.i));
                    let l = da::the_hinh(ui, 64.0, 64.0, da::VANG, Some((rgb(0x3a4a34), rgb(0x1c2c26))), &[(if self.tmac { "Đang chọn cá" } else { "Trang bị" }, !self.tmac, K::Vang), (&gia, true, K::Xanh)], false, |ui| { ui.label(RichText::new(format!("{}{}", d0, if e.p > 0 { format!(" +{}", e.p) } else { String::new() })).size(16.0)); da::vien(ui, rk_name(e.r), rk_color(e.r)); da::dong(ui, &[(&crate::trangbi::bt_cs(e.i), format!("{} +{}", d1, e.val()))], 13.0, C_GREEN); });
                    da::o_tai(ui.clip_rect(), l.anh, &format!("eq{}{}", e.i, e.r), rk_color(e.r), "", true); self.the_lv(ui, e.i, e.r, e.p);
                    match l.nut { Some(0) => self.tmac = true, Some(1) => { let e = self.st.bag.remove(j); self.st.add_l(eq_x(&e), GT[e.r]); self.st.st_add("ban", 1.0); self.tc = None; self.tmac = false; self.st.save(); return; } _ => {} }
                    if self.tmac {
                        let i = e.i; let mut ca: Vec<usize> = (0..self.st.fish.len()).collect(); ca.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
                        h2(ui, "Trang bị cho con nào?"); if let Some(fi) = self.luoi_ca(ui, &ca, |a, k| { let f = &a.st.fish[k]; let mut g = f.clone(); g.eq.insert(i.to_string(), e.clone()); let d = (g.cp() - f.cp()).round(); (if d.abs() < 1.0 && f.eqv(i) > 0.0 { format!("Đang đeo +{}", f.eqv(i)) } else { format!("Chiến lực {}{}", if d >= 0.0 { "+" } else { "" }, fmt_num(d)) }, true, false) }) {
                            let e = self.st.bag.remove(j); if let Some(cu) = self.st.fish[fi].eq.insert(i.to_string(), e) { self.st.bag.push(cu); } self.say(format!("{} đã đeo {}.", self.st.fish[fi].n, EQN[i].to_lowercase())); self.tc = None; self.tmac = false; self.st.save(); return;
                        }
                        h2(ui, "Kho pháp bảo");
                    }
                } else { self.tc = None; self.tmac = false; }
                let cu = self.tc; let mut hit = None; let bag = &self.st.bag;
                da::luoi(ui, 5, idx.len(), 66.0, |ui, k, r| { let j = idx[k]; let e = &bag[j]; let q = ui.interact(r, ui.id().with(("pb", k)), eg::Sense::click()); reg(&q, EQN[e.i], true); if q.clicked() { sfx("tap"); hit = Some(j); } let cat = ui.clip_rect(); if !cat.intersects(r) { return; } let z = (r.width() - 2.0).min(62.0); let o = eg::Rect::from_center_size(r.center(), eg::vec2(z, z)); if cu == Some(j) { da::khoi(cat, o.expand(2.5), da::VANG, rgb(0x6d5524), rgb(0x3b2d14)); } da::o_tai(cat, o, &format!("eq{}{}", e.i, e.r), rk_color(e.r), &format!("+{}", e.val()), true); if e.p > 0 { da::de_chu(cat, &format!("+{}", e.p), o.min.x + 1.0, o.min.y + 6.0, 10.5, rgb(0x35200a), 0.0, Some(rgb(0xf3cb6b))); } });
                if let Some(j) = hit { self.tmac = false; self.tc = if cu == Some(j) { None } else { Some(j) }; }
            }
            1 => {
                let mut l: Vec<(String, String, i64, usize)> = vec![];
                for t0 in 0..7 { let n = self.st.med.get(t0).copied().unwrap_or(0) as i64; if n > 0 { l.push((format!("med{}", t0), vs(&t("MED")[t0][0]).into(), n, t0)); } }
                for k in ["tu", "pha", "the"] { for t0 in 0..7 { let n = self.st.has(k, t0); if n > 0 { l.push((format!("{}{}", k, t0), good_name(k, t0), n, t0)); } } }
                if l.is_empty() { trong(ui, "f_dan", "Chưa có đan dược. Luyện ở Đan phòng hoặc mua ở Cửa hàng."); return; }
                note(ui, "Chạm vào cá trong bể, hoặc vào Đệ tử, để cho cá dùng.");
                if let Some(j) = self.luoi_do(ui, &l, None) { let b = l[j].0.clone(); let t0 = l[j].3; let d = if b.starts_with("med") { vs(&t("MED")[t0][2]).to_string() } else { rcp_desc(match &b[..b.len() - 1] { "tu" => 1, "pha" => 2, _ => 3 }, t0) }; self.say(format!("{}: {}.", l[j].1, d)); }
            }
            _ => {
                let mut co = false;
                for (k, nm, noi) in [("thao", "Thảo dược", "trồng ở Dược viên, dùng luyện đan"), ("khoang", "Khoáng thạch", "đào ở Khoáng mạch, dùng rèn pháp bảo"), ("yd", "Yêu đan", "rơi khi vượt ải, dùng luyện đan và rèn"), ("hon", "Yêu hồn", "rơi từ trùm lịch luyện, giúp rèn lên một phẩm")] {
                    let l: Vec<(String, String, i64, usize)> = (0..7).filter(|&t0| self.st.has(k, t0) > 0).map(|t0| (format!("{}{}", k, t0), good_name(k, t0), self.st.has(k, t0), t0)).collect(); if l.is_empty() { continue; } co = true;
                    h2(ui, nm); if let Some(j) = self.luoi_do(ui, &l, None) { self.say(format!("{}: {}.", l[j].1, noi)); }
                }
                let mut l: Vec<(String, String, i64, usize)> = vec![]; for j in 0..loaikiep::VK.len() { let k = loaikiep::vk_khoa(j); for t0 in 0..7 { let n = self.st.has(&k, t0); if n > 0 { l.push((format!("{}{}", k, t0), loaikiep::vk_ten(j, t0), n, t0)); } } }
                if !l.is_empty() { co = true; h2(ui, "Vật hộ kiếp"); if let Some(j) = self.luoi_do(ui, &l, None) { let k = loaikiep::vk_tim(l[j].0.rsplit_once('_').map_or("", |x| x.0)).unwrap_or(0); self.say(format!("{}: đỡ {}, cho cá từ phẩm này trở xuống.", l[j].1, loaikiep::LK[k].n)); } }
                if !co { trong(ui, "khoang2", "Chưa có vật liệu nào."); }
            }
        }
    }
    fn e_don(&mut self, ui: &mut eg::Ui) {
        self.st.fill_orders();
        note(ui, "Các tông môn khác xin rước đệ tử về giúp sức, trả lễ hậu hơn tiễn xuống núi thường. Chỉ nhận đệ tử trưởng thành, khỏe mạnh, đúng loài và đạt độ hiếm yêu cầu trở lên.");
        for i in 0..self.st.od.len() {
            let o = self.st.od[i].clone();
            if o.t > now_ms() { row_i(ui, "f_thinhcau", "Khách mới đang tới", &format!("Chờ khoảng {} phút", ((o.t - now_ms()) / 60000.0).ceil()), "", false); continue; }
            let m = self.st.od_match(i); let (v, g) = self.st.st_pay2(o.x); let cf = self.sell_confirm.as_ref().map_or(false, |(k, _)| *k == format!("od{}", i));
            let giao = match m { Some(fi) => if cf { "Chạm lần nữa".into() } else { format!("Giao {}", self.st.fish[fi].n) }, None => "Chưa có".into() };
            let l = da::the_hinh(ui, 78.0, 62.0, if m.is_some() { da::VANG } else { da::THE }, None, &[(&giao, m.is_some(), K::Vang), ("Bỏ qua", true, K::Toi)], false, |ui| { ui.label(RichText::new(sp_name(&o.k)).size(15.0)); da::vien(ui, &format!("{} trở lên", rk_name(o.r)), rk_color(o.r)); da::dong(ui, &[(xu_bt(g), fmt_num(v)), ("ngoc", format!("{}", o.n))], 13.0, C_GOLD); });
            let f = Fish { k: o.k.clone(), ..Default::default() }; let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, rk_color(o.r), rk_color(o.r)); self.ca_tai(cat, l.anh.shrink(2.5), &f, 1.0);
            if l.nut == Some(0) { if cf { if let Some(t) = self.st.deliver(i) { self.say(t); self.st.save(); self.sell_confirm = None; } } else { self.sell_confirm = Some((format!("od{}", i), 5.0)); } }
            if l.nut == Some(1) { self.st.od_skip(i); self.st.save(); }
        }
    }
    fn e_help(&mut self, ui: &mut eg::Ui) {
        let checking = matches!(self.upd, Upd::Checking | Upd::Downloading(..)); let has = matches!(self.upd, Upd::Avail(_) | Upd::Ready(_) | Upd::Failed(_));
        if row_i(ui, "f_capnhat", &format!("Phiên bản {}", APP_VERSION), if has { "Có bản mới" } else { "" }, if has { "Xem bản mới" } else if checking { "Đang kiểm tra" } else { "Kiểm tra" }, !checking) { if has { self.open(Panel::Update); } else { self.start_check(true); } }
        let items = [
            ("t_hanh", "Hành trình", "Cốt truyện 25 chương, cứ 20 cấp một chương: xem chuyện, làm bốn nhiệm vụ, hạ boss giữ vảy đen. Mỗi vảy rồng thu về thêm mãi 2% sức mạnh và máu cho cả đàn. Chạm thẻ chương ở đầu màn hình là tới đúng việc cần làm."),
            ("f_bicanh", "Bí cảnh", "Mỗi chương có một bí cảnh với luật riêng, mỗi ngày ba lượt. Đi bảy tầng, tự chọn đường, thắng trận thì chọn phúc; ba phúc cùng hệ là cộng hưởng. Qua lần đầu nhận di vật, tăng sức cho cả đàn mãi mãi. Qua độ khó cao hơn thì di vật thêm sao."),
            ("f_thegioi", "Boss thế giới", "Mỗi ngày một con, ba lượt đánh, sát thương cộng dồn. Đây là nguồn Niết Bàn Hỏa đều nhất. Boss chặn cổng phi thăng thì chỉ gặp trong Hành trình."),
            ("f_lichluyen", "Trận đấu", "Mỗi con mang tối đa năm tuyệt kỹ: linh căn, cảnh giới, bản mệnh, huyết mạch, nhân dạng. Đầy nộ là tung được. Đồng đội tung chiêu làm đầy thanh hợp kích, đầy thì hai con cùng ra một chiêu. Chọn chiêu ở thẻ Tuyệt kỹ của từng con; ý nghĩa các trạng thái nằm trong Sổ tay chiến đấu cuối trang này."),
            ("f_tongbang", "Vạn Tông Bảng", "Đích cuối: đưa tông môn từ hạng 10.000 lên hạng nhất. Thắng tông nào thì chiếm hạng của tông đó, mỗi bậc thêm mãi 1% kinh nghiệm và linh thạch. Xem hệ và đặc tính của đối thủ để chọn đội."),
            ("nd_no", "Cho ăn", "Chạm mặt nước để rải mồi, hoặc bấm nút Cho ăn để cả hồ no một lượt. Mồi chia theo giai đoạn: cá chỉ ăn mồi đúng giai đoạn của mình."),
            ("t_detu", "Đệ tử", "Mỗi con cá là một đệ tử: có phẩm (Phàm đến Tiên), tính cách, linh căn và 6 chỉ số. Chạm vào cá để chăm sóc, đeo pháp bảo, rút huyết mạch, chọn tuyệt kỹ, hóa hình, phi thăng."),
            ("sn3", "Lên cấp nhanh", "Cá trong hồ tự tăng kinh nghiệm, nhưng nhanh nhất là gửi đi Lịch luyện: đánh quái liên tục, tắt game vẫn đánh. Tu vi đan và vượt ải cũng cho kinh nghiệm. Càng lên cao, mỗi cấp càng cần nhiều quái."),
            ("f_canhgioi", "Độ kiếp", "Đầy kinh nghiệm ở cấp cuối mỗi cảnh giới và có vật hộ kiếp đúng loại thì độ kiếp để lên cảnh giới mới. Xem trước loại kiếp ở tab Tu luyện. Phá Cảnh Đan tăng tỉ lệ vượt qua, thua thì hao kinh nghiệm và mất vật hộ kiếp. Có 45 cảnh giới, 4 giới."),
            ("t_ket", "Kết đạo lữ", "Ghép 2 con cá từ cấp 10 để ra linh noãn. Linh noãn có thể ra phẩm cao hơn cha mẹ, dị biến hoặc huyết mạch. Đây là đường nâng phẩm chính."),
            ("nbh", "Niết bàn trùng sinh", "Nâng phẩm một con cá, đổi lại phải tu từ cấp 1. Cá phải viên mãn cảnh giới yêu cầu, có Niết Bàn Hỏa do boss rơi, rồi một mình thắng tâm ma. Thua thì mất lửa và nghỉ 12 giờ. Tâm ma không chép được pháp bảo, nên đeo đồ tốt trước khi thử."),
            ("t_map", "Hoạt động", "Mọi tính năng nằm ở nút Hoạt động, trên bản đồ tông môn. Tính năng mở dần theo cảnh giới cao nhất của đàn cá. Ô có dấu chấm than là đang có việc cần làm."),
            ("u_gio", "Khi vắng mặt", "Tắt game đi, cá vẫn tu luyện, lịch luyện vẫn đánh và mỏ vẫn đào (tối đa 8 giờ). Nhớ quay lại cho cá ăn."),
            ("f_saoluu", "Sao lưu", "Vào Hoạt động, mục Sao lưu, mã quà để chép mã tiến trình, giữ ở nơi an toàn phòng khi đổi máy."),
        ];
        for (b, tt, d) in items { dong_the(ui, b, WHITE, "", false, |ui| { ui.label(RichText::new(tt).size(15.0).color(C_GOLD)); ui.label(RichText::new(d).size(13.0)); }); }        if wide_i(ui, "f_huongdan", if self.ky_st { "Đóng sổ tay chiến đấu" } else { "Sổ tay chiến đấu" }, true, false) { self.ky_st = !self.ky_st; } if self.ky_st { ho_so::so_tay(ui); }
    }
    fn e_update(&mut self, ui: &mut eg::Ui) {
        note(ui, &format!("Bản đang dùng: {}", APP_VERSION));
        let info = match &self.upd { Upd::Avail(i) | Upd::Downloading(i, _) | Upd::Ready(i) | Upd::Failed(i) => Some(i.clone()), _ => None };
        let Some(info) = info else { h2(ui, "Có gì mới"); self.e_moi(ui); return; };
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
        let tr = t("TR"); let mc = rk_color(self.ft);
        note(ui, &format!("Giai đoạn {}: {}. Cá không ăn mồi cao hơn giai đoạn của mình, và chỉ ăn mồi kém hai bậc khi quá đói.", TN[self.ft], vs(&tr[self.ft])));
        let mut keys: Vec<&str> = fo_keys().into_iter().filter(|k| fo_tier(k) == Some(self.ft) || fo_tier(k).is_none()).collect(); keys.sort_by_key(|k| fo_tier(k).is_none());
        for k in keys {
            let q = fo(k); let tier = fo_tier(k); let usable = tier.map_or(true, |t| t <= self.st.max_tier()); let cur = self.st.fk == k; let g = GT[tier.unwrap_or(0)];
            let lab = if !usable { need_t(tier.unwrap_or(0)) } else if cur { "Đang dùng".to_string() } else { format!("{} {}", fmt_num(vf(&q["c"])), CU[g]) };
            let l = da::the_hinh(ui, 54.0, 54.0, if cur { da::VANG } else { da::THE }, if cur { Some((rgb(0x6d5524), rgb(0x3b2d14))) } else { None }, &[(&lab, usable && !cur, K::Vang)], false, |ui| { ui.label(RichText::new(vs(&q["n"])).size(15.0)); if tier.is_none() { note(ui, "Cá nào cũng ăn được, chữa đầy bụng"); } else { da::dong(ui, &[("nd_no", format!("+{}", vf(&q["no"]))), ("sn3", format!("x{}", vf(&q["gr"]))), ("nd_vui", format!("+{}", vf(&q["vui"])))], 13.0, C_INK); } });
            da::o_tai(ui.clip_rect(), l.anh, &format!("fo_{}", k), if tier.is_none() { rgb(0x6fb868) } else { mc }, "", usable);
            if l.nut.is_some() { self.st.fk = k.to_string(); self.say(format!("Đã chọn {}. Chạm vào bể để thả.", vs(&q["n"]))); self.panel = Panel::None; }
        }
        da::dong(ui, &[("nd_no", "Độ no".into()), ("sn3", "Kinh nghiệm".into()), ("nd_vui", "Vui vẻ".into())], 12.0, C_DIM);
    }
    fn e_market(&mut self, ui: &mut eg::Ui, tab: u8) {
        use crate::extras::*;
        self.e_wallet(ui); let mt = self.st.max_tier();
        let pr = |me: &State, c: f64, g: usize, lock: bool, tt: usize| -> (String, bool) { (if lock { need_t(tt) } else { format!("{} {}", fmt_num(c), CU[g]) }, !lock && me.bal(g) >= c) };
        match tab {
            0 => {
                for (i, (k, b)) in BFT.iter().enumerate() {
                    if *k == "sach" { continue; }
                    for tt in *b..=mt.max(*b) {
                        let on = self.st.now_bf(k); let d = format!("{} trong {} phút{}", vs(&t("BF")[*k][1]).split(" trong").next().unwrap_or(""), bf_m(k, tt), if on { format!(". Đang còn {} phút", ((self.st.bf[*k] - now_ms()) / 60000.0).ceil()) } else { String::new() });
                        let c = bf_x(i, tt); let g = GT[tt]; let (l, ok) = pr(&self.st, c, g, tt > mt, tt);
                        if row_c(ui, &format!("bf_{}", k), rk_color(tt), &format!("{} {} cấp", vs(&t("BF")[*k][0]), TN[tt]), &d, &l, ok) { self.st.pay_l(c, g); let m = bf_m(k, tt); self.st.use_bf(k, m); self.say(format!("Đã dán {}.", vs(&t("BF")[*k][0]))); self.st.save(); }
                        if tt >= mt { break; }
                    }
                }
            }
            1 => {
                note(ui, "Mỗi lúc bày được một trận. Bậc cao hơn tăng hiệu quả.");
                for (k, b) in TRT.iter() {
                    let own = self.st.tr_o.get(*k).copied().unwrap_or(0) as usize; let tt = own.max(*b).min(6); let e = ((0.15 + 0.06 * tt as f64) * 100.0).round();
                    let d = format!("{} +{}%{}", vs(&t("TRN")[*k][1]), e, if own > 0 { format!(". Đang có {} cấp{}", TN[own - 1], if self.st.tr_a == *k { ", đang bày" } else { "" }) } else { String::new() });
                    let name = format!("{} {} cấp", vs(&t("TRN")[*k][0]), TN[tt]); let bieu = format!("tr_{}", k);
                    if own > tt { if row_c(ui, &bieu, rk_color(tt), &name, &d, if self.st.tr_a == *k { "Thu trận" } else { "Bày trận" }, true) { self.st.tr_a = if self.st.tr_a == *k { String::new() } else { k.to_string() }; self.st.save(); } }
                    else { let c = U[tt] * 30.0; let g = GT[tt]; let (l, ok) = pr(&self.st, c, g, tt > mt, tt); if row_c(ui, &bieu, rk_color(tt), &name, &d, &l, ok) { self.st.pay_l(c, g); self.st.tr_o.insert(k.to_string(), tt as u32 + 1); self.st.tr_a = k.to_string(); self.say(format!("Đã bày {}.", vs(&t("TRN")[*k][0]))); self.st.save(); } }
                }
            }
            2 => {
                note(ui, "Mua một lần, con nào cũng học được. Vào Đệ tử, mục Trang bị để học."); let mut ks: Vec<String> = t("KF").as_object().unwrap().keys().cloned().collect(); ks.sort_by_key(|k| kft(k));
                for k in ks {
                    let tt = kft(&k); let q = &t("KF")[&k]; let has = self.st.kf.contains_key(&k); let c = kf_x(&k); let g = GT[tt]; let (l, ok) = if has { ("Đã có".to_string(), false) } else { pr(&self.st, c, g, tt > mt, tt) };
                    if row_c(ui, &format!("kf_{}", k), rk_color(tt), vs(&q[0]), vs(&q[1]), &l, ok) { self.st.pay_l(c, g); self.st.kf.insert(k.clone(), 1); self.st.save(); }
                }
            }
            3 => {
                note(ui, "Trang phục đeo cho vui. Vào Đệ tử, mục Trang bị để mặc."); let mut ks: Vec<String> = t("OF").as_object().unwrap().keys().cloned().collect(); ks.sort_by_key(|k| oft(k));
                for k in ks {
                    let tt = oft(&k); let has = self.st.of.contains_key(&k); let c = of_x(&k); let g = GT[tt]; let (l, ok) = if has { ("Đã có".to_string(), false) } else { pr(&self.st, c, g, tt > mt, tt) };
                    if row_c(ui, &format!("of_{}", k), rk_color(tt), vs(&t("OF")[&k][0]), rk_name(tt), &l, ok) { self.st.pay_l(c, g); self.st.of.insert(k.clone(), 1); self.st.save(); }
                }
            }
            4 => {
                note(ui, &format!("Trang trí bày trong bể. Đang được: cá lớn nhanh +{}%, linh noãn nở nhanh +{}%, nghỉ kết đạo lữ ngắn hơn {}%.", (self.st.bon("l") * 100.0).round() + 0.0, (self.st.bon("a") * 100.0).round() + 0.0, (self.st.bon("p") * 100.0).round() + 0.0));
                if self.st.de.len() > 0 && wide_i(ui, "u_tu", "Sắp xếp đồ trong bể", true, false) { self.sap_vao(); return; }
                let mut keys: Vec<String> = t("DE").as_object().unwrap().keys().cloned().collect(); keys.sort_by_key(|k| det(k));
                for k in keys {
                    let tt = det(&k).min(6); let q = &t("DE")[&k]; let has = self.st.de.contains_key(&k); let c = de_price(&k); let g = GT[tt]; let (l, ok) = if has { ("Đã có".to_string(), false) } else { pr(&self.st, c, g, tt > mt, tt) };
                    let (d, e, v) = (vs(&q["n"]).to_string(), vs(&q["e"]).to_string(), DP[tt]);
                    let w = da::the_hinh(ui, 60.0, 60.0, da::THE, None, &[(&l, ok, K::Vang)], false, |ui| { ui.label(RichText::new(&d).size(14.5)); da::vien(ui, rk_name(tt), rk_color(tt)); note(ui, &format!("{} {}%", vs(&t("DN")[&e]), v)); });
                    let cat = ui.clip_rect(); da::khoi(cat, w.anh, da::O_DO, rk_color(tt), rk_color(tt)); let r = w.anh; let kep = cat.intersect(r.shrink(3.0)); if kep.is_positive() { let k = k.clone(); self.ov.push((kep, Box::new(move |g: &Gfx, t: f32| crate::tranh::mon_trong_khung(g, &k, Rect::new(r.min.x + 5.0, r.min.y + 5.0, r.width() - 10.0, r.height() - 10.0), t)))); }
                    if w.nut.is_some() { self.st.pay_l(c, g); self.st.de.insert(k.clone(), 1); self.st.save(); }
                }
            }
            5 => {
                for tt in 0..=mt {
                    let o = egg_o(tt); let c = U[tt] * 40.0; let g = GT[tt]; let room = self.st.room(); let lab = if room { format!("{} {}", fmt_num(c), CU[g]) } else { "Hết chỗ".into() };
                    let w = da::the_hinh(ui, 56.0, 64.0, da::THE, None, &[(&lab, room && self.st.bal(g) >= c, K::Vang)], false, |ui| { ui.label(RichText::new(EGG_N[tt]).size(14.5)); da::hang(ui, 18.0, true, |ui| { ui.spacing_mut().item_spacing = eg::vec2(4.0, 3.0); for n in (0..7).filter(|&n| o[n] > 0.0) { da::vien(ui, &format!("{}%", o[n].to_string().replace('.', ",")), rk_color(n)); } }); });
                    self.trung_tai(ui.clip_rect(), w.anh, rk_color(tt), tt as f32 * 1.7);
                    if w.nut.is_some() { self.st.pay_l(c, g); let n = roll_n(&o); let k = self.st.rnd_k(); self.st.egg1(&k, n, "khu chợ"); self.say(format!("Đã đặt {} vào bể, chờ nở nhé.", EGG_N[tt])); self.st.save(); }
                }
                da::hang(ui, 18.0, true, |ui| { ui.spacing_mut().item_spacing = eg::vec2(4.0, 3.0); for n in 0..7 { da::vien(ui, rk_name(n), rk_color(n)); } });
            }
            _ => {
                self.st.market(false);
                note(ui, &format!("Thương lái vãng lai, hàng giảm giá, đổi mới sau {} phút.", ((self.st.cho.t - now_ms()) / 60000.0).ceil().max(1.0)));
                for i in 0..self.st.cho.l.len() {
                    let it = self.st.cho.l[i].clone(); let g = GT[it.t]; let bieu = match it.y.as_str() { "eq" => it.e.as_ref().map_or(String::new(), |e| format!("eq{}{}", e.i, e.r)), "egg" => String::new(), "ng" => "ngoc".into(), "kf" => format!("kf_{}", it.k), "bf" => format!("bf_{}", it.k), "rc" => format!("{}{}", RCP[it.i].0, it.t), _ => format!("{}{}", it.k, it.t) };
                    let hang = if it.y == "eq" || it.y == "egg" { it.e.as_ref().map_or(it.r, |e| e.r) } else { it.t }; let lab = if it.s > 0 { "Đã mua".to_string() } else { format!("{} {}", fmt_num(it.x), CU[g]) };
                    let w = da::the_hinh(ui, 48.0, 48.0, da::THE, None, &[(&lab, it.s == 0 && self.st.bal(g) >= it.x, K::Vang)], false, |ui| { ui.label(RichText::new(State::it_name(&it)).size(14.5)); da::vien(ui, &format!("Giảm {}%", (100.0 - it.d * 100.0).round()), rgb(0xcf5a4c)); });
                    let cat = ui.clip_rect(); if bieu.is_empty() { da::khoi(cat, w.anh, da::O_DO, rk_color(hang), rk_color(hang)); self.trung_tai(cat, w.anh.shrink(2.0), rk_color(hang), i as f32); } else { da::o_tai(cat, w.anh, &bieu, rk_color(hang), "", it.s == 0); }
                    if w.nut.is_some() { if self.st.give(&it) { self.st.pay_l(it.x, g); self.st.cho.l[i].s = 1; self.say(format!("Đã mua {}.", State::it_name(&it))); self.st.save(); } else { self.say("Hết chỗ cho linh noãn."); } }
                }
                if wide(ui, "Làm mới ngay, 2 ngọc", self.st.ngoc >= 2.0, false) { self.st.ngoc -= 2.0; self.st.market(true); self.st.save(); }
            }
        }
    }


    fn e_rank(&mut self, ui: &mut eg::Ui) {
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect(); l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap());
        let tong: f64 = self.st.fish.iter().map(|f| f.cp()).sum(); da::vi_tien(ui, &[("f_banglc", format!("Tổng chiến lực {}", fmt_num(tong)))]); let mut mo = None;
        for (n, i) in l.into_iter().enumerate() {
            let f = self.st.fish[i].clone(); let hm = [rgb(0xf3cb6b), rgb(0xc9d6dc), rgb(0xd0905a)]; let w = da::the_hinh(ui, 112.0, 54.0, if n < 3 { da::VANG } else { da::THE }, None, &[], true, |ui| {
                let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 42.0), eg::Sense::hover()); let cw = da::vua(ui, r.max.x, r.center().y, &fmt_num(f.cp()), 16.0, C_GOLD, 110.0, 1.0); let q = w - cw - 10.0; da::vua(ui, r.min.x, r.center().y - 10.0, &f.n, 15.0, C_INK, q, 0.0); da::vua(ui, r.min.x, r.center().y + 10.0, &format!("Cấp {} · {}", f.lv, cg_name(f.cg)), 12.0, C_DIM, q, 0.0);
            });
            let cat = ui.clip_rect(); let o = eg::Rect::from_center_size(eg::pos2(w.anh.min.x + 15.0, w.anh.center().y), eg::vec2(30.0, 30.0)); let c = if n < 3 { hm[n] } else { rgb(0x2a4148) }; da::khoi(cat, o, da::VIEN, mix(c, WHITE, 0.1), mix(c, BLACK, 0.25)); da::vua(ui, o.center().x, o.center().y, &format!("{}", n + 1), 15.0, if n < 3 { da::e32(rgb(0x2a1804)) } else { C_INK }, 28.0, 0.5);
            self.chan_dung(cat, eg::Rect::from_min_max(eg::pos2(w.anh.min.x + 38.0, w.anh.min.y), w.anh.max), &f, 1.0); reg(&w.cham, &f.n, true); if w.cham.clicked() { sfx("tap"); mo = Some(f.id.clone()); }
        }
        if let Some(id) = mo { self.itab = 0; self.go(Panel::Info(id)); }
    }
    fn e_dex(&mut self, ui: &mut eg::Ui) {
        let ks = sp_keys(); let got = ks.iter().filter(|k| self.st.dex_n(k) > 0).count(); let w = ui.available_width();
        txt(ui, &format!("Đã có {}/{} loài", got, ks.len())); da::thanh(ui, w, 14.0, self.st.alb.len() as f32 / (ks.len() * 7) as f32, rgb(0xd9a441), &format!("{}/{} giống theo độ hiếm", self.st.alb.len(), ks.len() * 7));
        for (s, tt) in [("", "Mua ở cửa hàng"), ("cau", "Chỉ câu được ở Linh Tuyền"), ("sk", "Chỉ có ở sự kiện"), ("mu", "Chỉ có khi dị biến lúc nở")] {
            let l: Vec<&str> = ks.iter().copied().filter(|k| vs(&sp(k)["src"]) == s).collect(); if l.is_empty() { continue; } h2(ui, tt);
            da::luoi(ui, 2, l.len(), 66.0, |ui, j, r| {
                let cat = ui.clip_rect(); if !cat.intersects(r) { return; } let k = l[j]; let has = self.st.dex_n(k) > 0; let cao = (0..7).rev().find(|n| self.st.alb.contains_key(&format!("{}{}", k, n))); let (a, b) = if has { (rgb(0x21424a), rgb(0x152b30)) } else { (rgb(0x182427), rgb(0x121c1f)) }; da::khoi(cat, r, da::THE, a, b);
                let p = eg::Rect::from_min_size(r.min + eg::vec2(5.0, 5.0), eg::vec2(62.0, r.height() - 10.0)); let c = cao.map_or(rgb(0x3a4a4e), rk_color); da::khoi(cat, p, da::O_DO, c, c); let f = Fish { k: k.to_string(), ..Default::default() }; self.ca_tai(cat, p.shrink(2.5), &f, if has { 1.0 } else { 0.18 }); if !has { da::de(cat, "u_khoa", p.center().x, p.center().y, 22.0); }
                let x = p.max.x + 7.0; let w = r.max.x - x - 5.0; da::vua(ui, x, r.min.y + 15.0, sp_name(k), 13.5, if has { C_INK } else { C_DIM }, w, 0.0); da::vua(ui, x, r.min.y + 32.0, &src_t(k), 11.0, C_DIM, w, 0.0);
                let bw = ((w - 6.0 * 2.5) / 7.0).min(12.0); for n in 0..7 { let on = self.st.alb.contains_key(&format!("{}{}", k, n)); let q = eg::Rect::from_min_size(eg::pos2(x + n as f32 * (bw + 2.5), r.max.y - 17.0), eg::vec2(bw, 8.0)); if on { let c = rk_color(n); da::khoi(cat, q, da::DAY, mix(c, WHITE, 0.15), mix(c, BLACK, 0.2)); } else { da::khoi(cat, q, da::RANH, rgb(0x0a1518), rgb(0x1a2f35)); } }
            });
        }
    }
    fn e_decide(&mut self, ui: &mut eg::Ui, i: usize) {
        txt(ui, &format!("{} đã về với tông môn. Chọn một việc nhờ họ làm, chọn rồi không đổi được.", WD[i].0));
        for (k, n, d) in WC {
            let ok = k != "phuc" || self.st.room(); let b = match k { "thon" => "bn", "ve" => "xu0", "loan" => "bf_bien", _ => "f_thuyquan" };
            if row_i(ui, b, n, d, if ok { "Chọn" } else { "Hết chỗ" }, ok) { if self.st.decide(i, k) { self.say(format!("{}: {}", WD[i].0, n)); self.st.save(); if self.co_cho() == Some(muoico::DU) { self.ke_truyen(muoico::DU, 0, false); } else { self.open(Panel::Worlds); } return; } }
        }
    }
    fn e_tde(&mut self, ui: &mut eg::Ui) {
        let left = self.st.td_turn(); self.e_bn(ui);
        note(ui, &format!("Kỳ ngộ: mỗi lựa chọn có thể thành hoặc hỏng. Hôm nay còn {} lượt có thưởng.", left));
        match self.st.tde.clone() {
            None => { trong(ui, "f_kyngo", "Thiên địa rộng lớn, cơ duyên ở khắp nơi."); if wide(ui, "Gặp kỳ ngộ", true, true) { self.st.td_new(); self.st.save(); } }
            Some(e) => {
                let ev = &TDE[e.i.min(TDE.len() - 1)]; self.leg(ui, LegK::Ky(e.i), 178.0);
                Khung::the().kieu(da::VANG).fill(Color32::from_rgb(64, 52, 26)).inner_margin(14).show(ui, |ui| { ui.set_width(ui.available_width()); ui.label(RichText::new(ev.d).size(16.0)); });
                if e.r.is_empty() { for c in 0..3 { if wide(ui, ev.c[c].t, true, false) { self.st.td_pick(c); self.st.save(); } } }
                else {
                    ui.label(RichText::new(&e.r).color(C_GOLD).size(15.0)); let wait = e.t > now_ms();
                    if wide(ui, &if wait { format!("Kỳ ngộ mới sau {} phút", ((e.t - now_ms()) / 60000.0).ceil()) } else { "Gặp kỳ ngộ mới".into() }, !wait, true) { self.st.td_new(); self.st.save(); }
                }
            }
        }
    }
    fn e_xa(&mut self, ui: &mut eg::Ui) {
        note(ui, "Cử cá đi tìm kho báu, tối đa 3 con cùng lúc. Cá càng hiếm, cảnh giới càng cao thì mang về càng nhiều.");
        let out: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].tk == "xa").collect(); let mut ve = None;
        for fi in out.clone() {
            let f = self.st.fish[fi].clone(); let wt = f.back - now_ms(); let z = &XA[(f.xa as usize).min(2)]; let lab = if wt > 0.0 { format!("Còn {} phút", (wt / 60000.0).ceil()) } else { "Đón về".into() };
            let l = da::the_hinh(ui, 78.0, 58.0, if wt <= 0.0 { da::VANG } else { da::THE }, None, &[(&lab, wt <= 0.0, K::Vang)], false, |ui| { ui.label(RichText::new(&f.n).size(15.0)); note(ui, z.0); let w = ui.available_width(); da::thanh(ui, w, 10.0, (1.0 - wt / (z.1 * 60000.0)).clamp(0.02, 1.0) as f32, rgb(0x3fa7b8), ""); });
            self.chan_dung(ui.clip_rect(), l.anh, &f, 1.0); if l.nut.is_some() { ve = Some(fi); }
        }
        if let Some(fi) = ve { if let Some(m) = self.st.xa_back(fi) { self.say(m); self.st.save(); } return; }
        if out.len() >= 3 { return; }
        h2(ui, "Chọn nơi đến"); let cu = self.xa_k; let mut z = None;
        da::luoi(ui, 3, 3, 78.0, |ui, i, r| { let q = ui.interact(r, ui.id().with(("noi", i)), eg::Sense::click()); reg(&q, XA[i].0, true); if q.clicked() { sfx("tap"); z = Some(i); } let cat = ui.clip_rect(); let on = i == cu; da::khoi(cat, r, if on { da::VANG } else { da::THE }, if on { rgb(0x6d5524) } else { rgb(0x21424a) }, if on { rgb(0x3b2d14) } else { rgb(0x152b30) }); da::hinh(cat, ["xa0", "xa1", "xa2"][i], r.center().x, r.min.y + 25.0, 44.0, 1.0, 0.0); da::vua(ui, r.center().x, r.min.y + 50.0, XA[i].0, 13.0, C_INK, r.width() - 8.0, 0.5); da::vua(ui, r.center().x, r.min.y + 66.0, &format!("{} phút", XA[i].1), 11.5, C_DIM, r.width() - 8.0, 0.5); });
        if let Some(i) = z { self.xa_k = i; }
        h2(ui, "Chọn cá"); let l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| !away(&self.st.fish[i])).collect(); let giu1 = self.st.fish.len() - self.st.xa_out() < 2;
        if let Some(fi) = self.luoi_ca(ui, &l, |a, i| { let f = &a.st.fish[i]; let why = if f.stage() < 2 { "Cần cấp 10" } else if !f.ill.is_empty() { "Đang bệnh" } else if f.hg < 25.0 { "Đang đói" } else if giu1 { "Phải giữ 1 con ở nhà" } else { "" }; (if why.is_empty() { "Cử đi".into() } else { why.into() }, why.is_empty(), false) }) {
            let z = self.xa_k; if self.st.xa_send(fi, z) { self.say(format!("{} lên đường tới {}", self.st.fish[fi].n, XA[z].0)); self.st.save(); }
        }
    }


    // ---------------- ô vẽ kiểu cũ nhúng trong bảng egui ----------------
    /// chừa chỗ cao h cho một cảnh vẽ bằng macroquad, vẽ sau khi egui vẽ xong
    pub fn leg(&mut self, ui: &mut eg::Ui, k: LegK, h: f32) { let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, h), eg::Sense::hover()); self.legs.push((ui.clip_rect(), r, k)); }
    pub fn run_legs(&mut self) {
        let legs = std::mem::take(&mut self.legs); let s = self.g.s;
        for (clip, r, k) in legs {
            let clip = clip.intersect(if matches!(k, LegK::Wheel) { r.expand2(eg::vec2(12.0, 26.0)) } else { r }); if !clip.is_positive() { continue; } unsafe { get_internal_gl().quad_gl.scissor(Some(((clip.min.x * s) as i32, (clip.min.y * s) as i32, (clip.width() * s).ceil() as i32, (clip.height() * s).ceil() as i32))); }
            self.clip = Rect::new(clip.min.x, clip.min.y, clip.width(), clip.height()); let saved = self.inp.click; if let Some(c) = self.inp.click { if !clip.contains(eg::pos2(c.x, c.y)) { self.inp.click = None; } }
            let quay = matches!(k, LegK::Wheel); let cao = self.canh_ve(k, r.min.x, r.min.y, r.width(), r.height()); if !quay { self.g.khung(r.min.x, r.min.y, r.width(), cao.min(r.height())); } self.inp.click = saved; unsafe { get_internal_gl().quad_gl.scissor(None); }
        }
    }

    fn e_shop(&mut self, ui: &mut eg::Ui, tab: u8) {
        self.e_wallet(ui);
        match tab {
            0 => {
                let full = !self.st.fish_room(); let ml = self.st.lv; if full { ui.label(RichText::new("Các hồ đã đầy. Mở rộng ở mục Bể, hoặc tiễn bớt cá xuống núi.").color(C_RED).size(13.0)); }
                let mut keys: Vec<&str> = sp_keys().into_iter().filter(|k| sp(k)["src"].is_null() || vs(&sp(k)["src"]).is_empty()).collect(); keys.sort_by(|a, b| vf(&sp(a)["c"]).partial_cmp(&vf(&sp(b)["c"])).unwrap());
                let mut mua = None;
                da::luoi(ui, 2, keys.len(), 132.0, |ui, j, r| {
                    let k = keys[j]; let s = sp(k); let need = vf(&s["lv"]) as u32; let mo = ml >= need; let c = vf(&s["c"]); let cat = ui.clip_rect(); let b = eg::Rect::from_min_size(eg::pos2(r.min.x + 8.0, r.max.y - 40.0), eg::vec2(r.width() - 16.0, 32.0)); let ok = mo && !full && self.st.xu >= c; let ten = vs(&s["n"]);
                    let lab = if !mo { format!("Tông cấp {}", need) } else if full { "Hồ đầy".into() } else { fmt_num(c) }; let q = ui.interact(b, ui.id().with(("mua", k)), if ok { eg::Sense::click() } else { eg::Sense::hover() }); reg(&q, ten, ok); if q.clicked() { sfx("tap"); mua = Some(k); } if !cat.intersects(r) { return; }
                    da::khoi(cat, r, da::THE, rgb(0x21424a), rgb(0x152b30)); let p = eg::Rect::from_min_size(r.min + eg::vec2(8.0, 8.0), eg::vec2(r.width() - 16.0, 58.0)); da::khoi(cat, p, da::O_DO, if mo { rgb(0x5f8a92) } else { rgb(0x33464b) }, rgb(0x5f8a92)); let f = Fish { k: k.into(), lv: 10, ..Default::default() }; self.ca_tai(cat, p.shrink(2.5), &f, if mo { 1.0 } else { 0.25 }); if !mo { da::de(cat, "u_khoa", p.center().x, p.center().y, 24.0); }
                    da::vua(ui, r.center().x, r.min.y + 79.0, ten, 14.0, if mo { C_INK } else { C_DIM }, r.width() - 12.0, 0.5); da::ve_nut_phang(ui, b, &q, &lab, if ok { K::Vang } else { K::Tat });
                });
                if let Some(k) = mua { let c = vf(&sp(k)["c"]); self.st.xu -= c; let f = Fish::new(k); self.st.alb.entry(format!("{}0", k)).or_insert(1); self.say(format!("{} gia nhập tông môn, đặt tên {}.", vs(&sp(k)["n"]), f.n)); self.st.fish.push(f); let ni = self.st.fish.len() - 1; self.st.put_new(ni); self.st.save(); }
            }
            1 => {
                let med = t("MED");
                for n in 0..4usize {
                    let m = &med[n]; let c = vf(&m[1]); let ok = n <= self.st.max_tier();
                    if row_c(ui, &format!("med{}", n), rk_color(n), &format!("{} (có {})", vs(&m[0]), self.st.med[n]), vs(&m[2]), &if ok { fmt_num(c) } else { "Chưa mở".into() }, ok && self.st.xu >= c) { self.st.xu -= c; self.st.med[n] += 1; self.say(format!("Đã mua {}.", vs(&m[0]))); self.st.save(); }
                }
                note(ui, "Muốn dùng thuốc, chạm vào con cá trong bể hoặc trong Đệ tử.");
            }
            3 => {
                let tt = self.st.max_tier(); let g = GT[tt]; let c1 = U[tt] * 14.0; let c2 = 6.0 + tt as f64 * 5.0;
                note(ui, &format!("Đồ giai đoạn {} (theo cá mạnh nhất). Rương có linh thạch, pháp bảo, đan dược, vật liệu.", TN[tt]));
                if row_c(ui, "f_kho", rk_color(tt), &format!("Rương {}", TN[tt]), "Một phần thưởng ngẫu nhiên", &format!("{} {}", fmt_num(c1), CU[g]), self.st.bal(g) >= c1) { self.st.pay_l(c1, g); let m = self.st.chest(tt, false); self.say(format!("Mở rương được {}", m)); self.st.save(); }
                if row_c(ui, "f_kho", rgb(0xf3cb6b), &format!("Rương {} thượng hạng", TN[tt]), "Dễ ra pháp bảo và đan quý hơn", &format!("{} ngọc", c2), self.st.ngoc >= c2) { self.st.ngoc -= c2; let m = self.st.chest(tt, true); self.say(format!("Mở rương được {}", m)); self.st.save(); }
                self.e_ren(ui, tt);
            }
            _ => {
                let c = self.st.expand_cost(); let d = if self.st.cap >= 24 { "Nội môn đã rộng tối đa (24 chỗ)".to_string() } else { format!("Sức chứa Nội môn {} › {} chỗ", self.st.cap, self.st.cap + 1) };
                if row_i(ui, "f_dongphu", "Mở rộng Nội môn", &d, &fmt_num(c), self.st.cap < 24 && self.st.xu >= c) { self.st.xu -= c; self.st.cap += 1; self.st.st_add("expand", 1.0); self.say(format!("Nội môn giờ chứa được {} chỗ.", self.st.cap)); self.st.save(); }
                if row_i(ui, "nd_no", "Máy cho ăn", "Tự thả mồi đúng giai đoạn ở mọi hồ khi cá đói", if self.st.feeder > 0 { "Đã có" } else { "400" }, self.st.feeder == 0 && self.st.xu >= 400.0) { self.st.xu -= 400.0; self.st.feeder = 1; self.say("Đã lắp máy cho ăn."); self.st.save(); }
                h2(ui, "Các hồ");
                for (k, c, n, d) in TS {
                    let own = self.st.own(k);
                    if row_i(ui, "f_nen", &format!("{} ({} chỗ)", tk_name(k), if own { self.st.cap_t(k) as u32 } else { n }), d, &if own { "Đã có".into() } else { fmt_num(c) }, !own && self.st.xu >= c) { if self.st.buy_tank(k) { self.say(format!("Đã mở {}. Chạm thẻ hồ trên bể để chuyển qua lại.", tk_name(k))); self.st.save(); } }
                }
                if self.st.own("lon") && row_i(ui, "f_dongphu", "Mở rộng Ngoại môn", &format!("Thêm 10 chỗ, đang {}/50", self.st.cap_t("lon")), "2.500", self.st.cap_t("lon") < 50 && self.st.xu >= 2500.0) { self.st.grow_lon(); self.st.save(); }
            }
        }
    }
    /// con cá có được tiễn hàng loạt không: chừa đội ra trận, thống lĩnh, con đi vắng, con đã hóa hình
    fn tien_ok(&self, f: &Fish) -> &'static str { if away(f) { "Đang đi vắng" } else if !f.hh.is_empty() { "Đã hóa hình" } else if self.st.team.contains(&f.id) { "Trong đội ra trận" } else if self.st.qd.iter().any(|q| q.g == f.id) { "Đang thống lĩnh" } else { "" } }
    fn e_tien(&mut self, ui: &mut eg::Ui) {
        let mut ch = self.tien.take().unwrap_or_default(); ch.retain(|id| self.st.find(id).map_or(false, |i| self.tien_ok(&self.st.fish[i]).is_empty())); let w = ui.available_width(); note(ui, "Chạm để chọn. Đội ra trận, thống lĩnh, con đi vắng và con đã hóa hình thì không chọn được. Pháp bảo trên người trả về túi.");
        let cao = self.st.fish.iter().map(|f| f.rk()).max().unwrap_or(0); let bw = (w - 21.0) / 4.0; let mut nhom = None; ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; for n in 0..3usize { if da::nut(ui, &format!("Mọi con\n{}", rk_name(n)), K::Xanh, eg::vec2(bw, 42.0), n < cao.max(1), None) { nhom = Some(n); } } if da::nut(ui, "Bỏ chọn", K::Toi, eg::vec2(bw, 42.0), !ch.is_empty(), None) { nhom = Some(9); } });
        match nhom { Some(9) => ch.clear(), Some(n) => { for f in &self.st.fish { if f.rk() == n && self.tien_ok(f).is_empty() && !ch.contains(&f.id) { ch.push(f.id.clone()); } } } _ => {} }
        if ch.len() >= self.st.fish.len() { ch.pop(); } let tong: f64 = ch.iter().filter_map(|id| self.st.find(id)).map(|i| self.st.fish[i].worth()).sum(); let cf = self.sell_confirm.as_ref().map_or(false, |(c, _)| c == "tiennhieu"); let mut ra = false; let mut thoi = false;
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; if da::nut(ui, "Thôi", K::Toi, eg::vec2(74.0, 46.0), true, None) { thoi = true; } if da::nut(ui, &if ch.is_empty() { "Chưa chọn con nào".into() } else if cf { format!("Chạm lần nữa: tiễn {} con", ch.len()) } else { format!("Tiễn {} con, {} hạ thạch", ch.len(), fmt_num(tong)) }, if cf { K::Do } else { K::Vang }, eg::vec2(w - 81.0, 46.0), !ch.is_empty(), None) { ra = true; } });
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect(); l.sort_by_key(|&i| (self.st.fish[i].rk(), self.st.fish[i].lv)); let q = ch.clone();
        if let Some(i) = self.luoi_ca(ui, &l, |a, i| { let f = &a.st.fish[i]; let y = a.tien_ok(f); (if y.is_empty() { format!("{} · cấp {}", rk_name(f.rk()).replace(" phẩm", ""), f.lv) } else { y.into() }, y.is_empty(), q.contains(&f.id)) }) { let id = self.st.fish[i].id.clone(); if let Some(p) = ch.iter().position(|x| *x == id) { ch.remove(p); } else { ch.push(id); } self.sell_confirm = None; }
        if thoi { self.sell_confirm = None; return; } if ra { if cf { let mut n = 0; for id in &ch { if self.st.fish.len() < 2 { break; } if let Some(i) = self.st.find(id) { self.st.sell(i); n += 1; } } self.sell_confirm = None; self.say(format!("{} đệ tử đã xuống núi, tông môn nhận lễ tạ {} hạ thạch.", n, fmt_num(tong))); self.st.save(); return; } self.sell_confirm = Some(("tiennhieu".into(), 4.0)); } self.tien = Some(ch);
    }
    fn e_list(&mut self, ui: &mut eg::Ui) {
        if self.tien.is_some() { self.e_tien(ui); return; }
        let dp = (0..self.st.fish.len()).filter(|&i| self.st.kp_ok(i)).count();
        if dp > 0 && wide_i(ui, "f_canhgioi", &format!("Đột phá cả đàn ({} con)", dp), true, true) {
            let cu = self.st.nl_tong(); let (a, b) = self.st.dot_pha_het(false); let moi = self.st.nl_tong(); let ton: Vec<String> = [(0, "thảo dược"), (1, "khoáng thạch"), (2, "yêu đan"), (3, "yêu hồn")].iter().filter(|(k, _)| cu[*k] > moi[*k]).map(|(k, n)| format!("{} {}", fmt_num((cu[*k] - moi[*k]) as f64), n)).collect(); let ton = if ton.is_empty() { String::new() } else { format!(" Hết {}.", ton.join(", ")) }; self.say(if b == 0 { format!("{} đệ tử vượt thiên kiếp!{}", a, ton) } else { format!("{} đệ tử vượt thiên kiếp, {} con thất bại, hao 30% kinh nghiệm.{}", a, b, ton) }); self.st.save();
        }
        if self.st.fish.len() > 4 { if let Some(k) = chon(ui, &["Mới nhận", "Chiến lực", "Phẩm"], self.lsx) { self.lsx = k; } let w = ui.available_width(); if da::nut(ui, "Tiễn nhiều con một lượt", K::Toi, eg::vec2(w, 36.0), true, Some("u_qua")) { self.tien = Some(vec![]); return; } }
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect(); match self.lsx { 1 => l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap()), 2 => l.sort_by_key(|&i| (6 - self.st.fish[i].rk(), 999 - self.st.fish[i].lv)), _ => {} }
        let mut open = None; let nhieu = self.st.own("lon") || self.st.own("con");
        for i in l {
            let f = self.st.fish[i].clone(); let (md, _, bad) = f.mood(); let kp = self.st.kp_ok(i); let noi = if f.tk == "map" { " · đang lịch luyện".to_string() } else if f.tk == "xa" { " · đang thám hiểm".into() } else if nhieu { format!(" · {}", tk_name(State::home(&f))) } else { String::new() };
            let w = da::the_hinh(ui, 88.0, 68.0, if kp { da::VANG } else { da::THE }, None, &[], true, |ui| {
                let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 70.0), eg::Sense::hover()); let (x, y) = (r.min.x, r.min.y);
                let cw = da::vua(ui, r.max.x, y + 9.0, &fmt_num(f.cp()), 13.5, C_GOLD, 90.0, 1.0); da::hinh(ui.clip_rect(), "sn0", r.max.x - cw - 10.0, y + 9.0, 18.0, 1.0, 0.0); let nw = da::vua(ui, x, y + 9.0, &f.n, 15.5, C_INK, w - cw - 28.0, 0.0); if w - cw - 34.0 - nw > 46.0 { da::vua(ui, x + nw + 6.0, y + 10.0, sp_name(&f.k), 11.5, C_DIM, w - cw - 34.0 - nw, 0.0); }
                let vw = da::vien_tai(ui, x, y + 30.0, rk_name(f.rk()), rk_color(f.rk())); da::vua(ui, x + vw + 7.0, y + 30.0, &format!("Cấp {} · {}", f.lv, cg_name(f.cg)), 12.5, C_GOLD, w - vw - 7.0, 0.0);
                let (q, cat) = ((f.xp / f.need()) as f32, ui.clip_rect()); let b = eg::Rect::from_min_size(eg::pos2(x, y + 43.0), eg::vec2(w, 7.0)); da::khoi(cat, b, da::RANH, rgb(0x0a1518), rgb(0x14262b)); let bw = ((w - 2.0) * q.clamp(0.0, 1.0)).max(if q > 0.0 { 5.0 } else { 0.0 }); if bw > 0.0 { let c = if kp { rgb(0xf3cb6b) } else { rgb(0x3fa7b8) }; da::khoi(cat, eg::Rect::from_min_size(b.min + eg::vec2(1.0, 1.0), eg::vec2(bw, 5.0)), da::DAY, mix(c, WHITE, 0.2), mix(c, BLACK, 0.15)); }
                da::vua(ui, x, y + 61.0, &format!("{}{}", if kp { "Sẵn sàng độ kiếp".to_string() } else if !bad && f.full9() && !self.st.vk_du(i) { format!("Chờ {}", loaikiep::VK[loaikiep::loai(&f)].0) } else { md.into() }, noi), 12.0, if kp { C_GOLD } else if bad { C_RED } else { C_GREEN }, w, 0.0);
            });
            let cat = ui.clip_rect(); self.chan_dung(cat, w.anh, &f, if f.ill.is_empty() { 1.0 } else { 0.7 }); if !f.ill.is_empty() { da::de(cat, "med0", w.anh.max.x - 9.0, w.anh.max.y - 9.0, 22.0); } else if f.hg < 25.0 { da::de(cat, "nd_no", w.anh.max.x - 9.0, w.anh.max.y - 9.0, 20.0); } if kp { da::de(cat, "u_canh", w.anh.min.x + 7.0, w.anh.min.y + 7.0, 18.0); }
            reg(&w.cham, &f.n, true); if w.cham.clicked() { sfx("tap"); open = Some(f.id.clone()); }
        }
        if let Some(id) = open { self.itab = 0; self.go(Panel::Info(id)); }
    }
    fn e_breed(&mut self, ui: &mut eg::Ui) {
        if !self.bmsg.is_empty() { ui.label(RichText::new(&self.bmsg).color(C_GOLD).size(14.5)); }
        // linh noãn đang ấp
        let ne = self.st.eggs.len(); if ne > 0 {
            h2(ui, &format!("Linh noãn ({})", ne)); let mut no = None; let l: Vec<(String, f64, u8, Color)> = self.st.eggs.iter().map(|e| (e.p.clone(), ((e.t - now_ms()) / 1000.0).ceil(), crate::xuatthe::bac(e.hm.as_ref().map(|h| h.k.as_str()), -1), e.hm.as_ref().and_then(|h| hx(&h.k)).map_or(rgb(0x7fc8d8), |d| hex(vs(&d[3]))))).collect(); let ghen = l.iter().map(|x| x.2).max().unwrap_or(0);
            da::luoi(ui, 4, ne, 104.0, |ui, j, r| { let (p, con, xb, mau) = &l[j]; let ok = *con <= 0.0; let q = ui.interact(r, ui.id().with(("trung", j)), if ok { eg::Sense::click() } else { eg::Sense::hover() }); reg(&q, "Nở", ok); if q.clicked() { sfx("tap"); no = Some(j); } let cat = ui.clip_rect(); if !cat.intersects(r) { return; } let (a, b) = if ok { (rgb(0x6d5524), rgb(0x3b2d14)) } else { (rgb(0x21424a), rgb(0x152b30)) }; da::khoi(cat, r, if ok { da::VANG } else { da::THE }, a, b); self.trung_tai(cat, eg::Rect::from_min_size(r.min + eg::vec2(4.0, 3.0), eg::vec2(r.width() - 8.0, 62.0)), if ok && *xb == 0 { rgb(0xf3cb6b) } else { *mau }, j as f32 * 1.3); if *xb >= 2 { da::de(cat, "u_set", r.min.x + 13.0, r.min.y + 13.0, 21.0); } da::vua(ui, r.center().x, r.max.y - 31.0, p, 10.5, C_DIM, r.width() - 8.0, 0.5); da::vua(ui, r.center().x, r.max.y - 14.0, &if ok { "Chạm để nở".to_string() } else if *con >= 60.0 { format!("{} phút", (con / 60.0).ceil()) } else { format!("{} giây", con) }, 12.0, if ok { C_GOLD } else { C_INK }, r.width() - 6.0, 0.5); });
            if ghen >= 2 { note(ui, &format!("Trứng có dấu sét mang huyết mạch quá bá đạo: lúc nở trời giáng Xuất Thế Kiếp. Tông môn đang che được {}%, cứu thêm tối đa {}% nếu góp sức đúng lúc. Đỡ được thì huyết mạch lên cấp và mạnh thêm, đỡ hụt thì cá vẫn nở nhưng huyết mạch bị phong ấn một thời gian.", self.st.xt_p(ghen).round(), crate::xuatthe::GOPT)); }
            if let Some(i) = no { self.hatch(i); return; }
        }
        let pair: Vec<usize> = self.pick.iter().filter_map(|id| self.st.find(id)).collect(); let two = pair.len() == 2;
        // đôi đang chọn
        let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 112.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::THE, rgb(0x2c3a4a), rgb(0x18232e)); let pw = (w - 84.0) / 2.0; let mut bo = None;
        for j in 0..2 {
            let p = eg::Rect::from_min_size(eg::pos2(r.min.x + 8.0 + j as f32 * (pw + 68.0), r.min.y + 8.0), eg::vec2(pw, 74.0));
            if let Some(&i) = pair.get(j) { let f = self.st.fish[i].clone(); self.chan_dung(cat, p, &f, 1.0); da::vua(ui, p.center().x, p.max.y + 13.0, &f.n, 13.5, C_INK, pw, 0.5); let q = ui.interact(p, ui.id().with(("bo", j)), eg::Sense::click()); if q.clicked() { sfx("tap"); bo = Some(j); } }
            else { da::khoi(cat, p, da::O_DO, rgb(0x46606a), rgb(0x46606a)); da::hinh(cat, "t_detu", p.center().x, p.center().y, 40.0, 0.35, 1.0); da::vua(ui, p.center().x, p.max.y + 13.0, if j == 0 { "Chọn con thứ nhất" } else { "Chọn con thứ hai" }, 11.5, C_DIM, pw, 0.5); }
        }
        da::hinh(cat, "nd_than", r.center().x, r.min.y + 36.0, if two { 44.0 } else { 34.0 }, if two { 1.0 } else { 0.5 }, if two { 0.0 } else { 1.0 }); if two { da::vua(ui, r.center().x, r.min.y + 67.0, &format!("{}%", succ(&self.st.fish[pair[0]], &self.st.fish[pair[1]])), 15.0, C_GOLD, 60.0, 0.5); da::vua(ui, r.center().x, r.min.y + 82.0, "thành công", 10.5, C_DIM, 64.0, 0.5); }
        if let Some(j) = bo { self.pick.remove(j); }
        if two {
            let (a, b) = (&self.st.fish[pair[0]], &self.st.fish[pair[1]]); let rel = le_rel(a, b); let od = odds(a, b);
            da::luoi(ui, 7, 7, 40.0, |ui, n, r| { let cat = ui.clip_rect(); let c = rk_color(n); da::khoi(cat, r, da::THE, mix(rgb(0x1a343a), c, 0.38), mix(rgb(0x122428), c, 0.22)); da::vua(ui, r.center().x, r.min.y + 13.0, &rk_name(n).replace(" phẩm", ""), 11.0, C_INK, r.width() - 4.0, 0.5); let v = od[n]; da::vua(ui, r.center().x, r.min.y + 28.0, &if v < 1.0 { format!("{:.2}%", v).replace('.', ",") } else { format!("{}%", v.round()) }, 11.5, C_GOLD, r.width() - 4.0, 0.5); });
            let mut line = format!("Dị tướng {}% · con nở ra khoảng cấp {} đến {}", format!("{}", mut_p(a, b)).replace('.', ","), ((a.lv.min(b.lv) as f64) * 0.34).floor().max(1.0), ((a.lv.min(b.lv) as f64) * 0.42).floor());
            if rel == "sinh" { line += " · ngũ hành tương sinh"; } else if rel == "khac" { line += " · tương khắc: có thể ra song linh căn"; } if kin(a, b) { line += " · huyết duyên quá gần: khó thành, dễ ra dị tướng xấu"; } txt(ui, &line);
        }
        let c = if two { price(&self.st.fish[pair[0]], &self.st.fish[pair[1]]) } else { 0.0 }; let room = self.st.room();
        let lab = if !two { "Chọn 2 con cá bên dưới".to_string() } else if !room { "Hết chỗ cho linh noãn".to_string() } else if self.st.xu < c { format!("Cần {} hạ thạch", fmt_num(c)) } else { format!("Kết đạo lữ, {} hạ thạch", fmt_num(c)) };
        if wide_i(ui, "t_ket", &lab, two && room && self.st.xu >= c, two) { self.do_breed(pair[0], pair[1], c); }
        h2(ui, "Chọn cá từ cấp 10"); let ids: Vec<usize> = (0..self.st.fish.len()).collect(); let ch = self.pick.clone();
        if let Some(i) = self.luoi_ca(ui, &ids, |a, i| { let f = &a.st.fish[i]; let why = f.why(); let ok = why.is_empty(); (why, ok, ch.contains(&f.id)) }) { let id = self.st.fish[i].id.clone(); if let Some(p) = self.pick.iter().position(|x| *x == id) { self.pick.remove(p); } else { self.pick.push(id); if self.pick.len() > 2 { self.pick.remove(0); } } }
        note(ui, "Cha mẹ càng hiếm, con càng dễ hiếm, nhưng càng khó thành. Khác loài thì khó thành hơn nhưng dễ ra dị tướng. Hai linh căn tương sinh thì con mang hành được sinh ra; tương khắc có thể ra song linh căn.");
        note(ui, &format!("Đồ giám: {}/{} giống", self.st.alb.len(), sp_keys().len() * 7));
    }
    fn e_hatched(&mut self, ui: &mut eg::Ui, id: &str) {
        let Some(i) = self.st.find(id) else { self.panel = Panel::None; return };
        self.hs_dau(ui, i); let f = self.st.fish[i].clone(); let n = f.rk();
        if let Some(b) = f.bd_v() { crate::ho_so::the_chu(ui, "u_sao", &format!("Dị tướng: {}", vs(&b["n"])), if f.bd_bad() { C_RED } else { Color32::from_rgb(140, 200, 255) }, &format!("{}.", vs(&b["d"]))); }
        if let Some(u) = &f.mu { if let Some(m) = mu_def(&u.k) { crate::ho_so::the_chu(ui, "sn5", &format!("Dị biến {}: {}", vs(&t("MUT")[vi(&m[1]) as usize][0]).to_lowercase(), vs(&m[0])), c32(hex(vs(&m[2]))), &format!("{}.{}", mu_desc(&u.k), if f.mo.is_empty() { String::new() } else { format!(" Linh noãn {} đã hóa thành {}!", sp_name(&f.mo), sp_name(&f.k)) })); } }
        if let Some(h) = &f.hm { if let Some(d) = hx(&h.k) { crate::ho_so::the_chu(ui, "t_ket", &format!("Mang huyết mạch {} cấp {}", vs(&d[0]), h.l), c32(hex(vs(&t("HXT")[hx_tier(&h.k)][1]))), &if f.xt_ta().is_empty() { String::new() } else { format!("{}.", f.xt_ta()) }); } } else if !f.xt_ta().is_empty() { crate::ho_so::the_chu(ui, "u_set", "Xuất Thế Kiếp", C_GOLD, &format!("{}.", f.xt_ta())); }
        let pn = vs(&t("PN")[&f.pn][0]).to_lowercase(); let le = vs(&t("LE")[&f.le][0]);
        let mut s = format!("Tính {}, linh căn {}. Giá bán gấp {} lần.", pn, if f.le2.is_empty() { le.to_string() } else { format!("{} và {}", le, vs(&t("LE")[&f.le2][0])) }, wm(n));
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
    pub fn e_team(&mut self, ui: &mut eg::Ui, ok: fn(&Fish) -> bool, why: fn(&Fish) -> String) {
        let mut l: Vec<usize> = (0..self.st.fish.len()).collect(); l.sort_by(|a, b| self.st.fish[*b].cp().partial_cmp(&self.st.fish[*a].cp()).unwrap()); let team = self.st.team.clone();
        if let Some(i) = self.luoi_ca(ui, &l, |a, i| { let f = &a.st.fish[i]; let o = ok(f); (if o { format!("{} · {}", vs(&t("LE")[&f.le][0]), fmt_num(f.cp())) } else { why(f) }, o, team.contains(&f.id)) }) {
            let id = self.st.fish[i].id.clone(); let s = &mut self.st; s.team.retain(|i| s.fish.iter().any(|f| f.id == *i && ok(f)));
            if let Some(p) = s.team.iter().position(|x| *x == id) { s.team.remove(p); } else { s.team.push(id); if s.team.len() > 3 { s.team.remove(0); } } self.st.save();
        }
    }
    fn e_bag(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); h2(ui, "Thương hội bày bán"); note(ui, "Hàng đổi mỗi 30 phút. Muốn đồ tốt hơn thì đánh trùm lịch luyện hoặc tự rèn.");
        let tt = self.st.max_tier(); let mut buy = None;
        for (id, e) in self.st.th_off(tt) {
            let c = eq_x(&e) * 3.0; let g = GT[e.r]; let had = self.st.thb.contains_key(&id);
            if row_c(ui, &format!("eq{}{}", e.i, e.r), rk_color(e.r), &format!("{} +{}", EQN[e.i], e.v), &rk_name(e.r), &if had { "Đã mua".into() } else { format!("{} {}", fmt_num(c), CU[g]) }, !had && self.st.bal(g) >= c) { buy = Some((id, e, c)); }
        }
        if let Some((id, e, c)) = buy { let sl = id.split('-').next().unwrap_or("").to_string(); self.st.thb.retain(|k, _| k.split('-').next() == Some(sl.as_str())); self.st.pay_l(c, GT[e.r]); self.st.thb.insert(id, 1); self.say(format!("Mua được {} {}", EQN[e.i], rk_name(e.r))); self.st.bag.push(e); self.st.save(); }
        h2(ui, &format!("Kho của bạn ({})", self.st.bag.len())); self.e_tui(ui, 0);
    }
    fn e_tower(&mut self, ui: &mut eg::Ui) {
        let n = self.st.th + 1; let fo = foes(n); let team = self.st.team_fish(); let v = if team.is_empty() { -1.0 } else { let d: Vec<Fish> = team.iter().map(|&j| self.st.fish[j].clone()).collect(); self.du_doan(&format!("th{}", n), |_| Battle::new(n, d.clone())) }; self.doi_dau(ui, &format!("Tầng {}", n), &team, &fo, v, sosuc::can_thap(n));
        if wide_i(ui, "f_lichluyen", &if team.is_empty() { "Chọn cá ra trận bên dưới".to_string() } else { format!("Đánh tầng {}", n) }, !team.is_empty(), true) { self.start_fight(); return; }
        note(ui, &format!("Đã vượt {} tầng. Chọn tối đa 3 cá trưởng thành, khỏe, không đói. Cứ 10 tầng gặp một trùm.", self.st.th));
        self.e_team(ui, fit, |f| if f.stage() < 2 { "Chưa trưởng thành".into() } else if f.bq > 0 { "Đang bế quan".into() } else if f.tk == "xa" { "Đang thám hiểm".into() } else { "Đói hoặc bệnh".into() });
        khac_che(ui);
    }
    fn e_pass(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); if !self.amsg.is_empty() { ui.label(RichText::new(&self.amsg).color(C_GOLD).size(14.0)); }
        let n = self.st.ai; let c = ai_c(n).min(45); let team = self.st.team_a();
        if n < 225 {
            let s = n % 5; let fo = ai_foes(c, s); let v = if team.is_empty() { -1.0 } else { self.du_doan(&format!("ai{}", n), |d| Battle::new_ai(c, s, d)) }; self.doi_dau(ui, &format!("Ải {} · cửa {}/5", cg_name(c), s + 1), &team, &fo, v, sosuc::can_ai(c, s));
            if wide_i(ui, "f_vuotai", if team.is_empty() { "Chọn cá ra trận bên dưới" } else { "Xông ải" }, !team.is_empty(), true) { self.start_ai(c, s); return; }
        } else { ui.label(RichText::new("Đã vượt hết mọi cửa ải.").color(C_GOLD)); }
        if n > 0 {
            let pc = ai_c(n.saturating_sub(1)); let ps = (n - 1) % 5; let mut q = 0; let bw = (ui.available_width() - 7.0) / 2.0;
            let con = self.st.quet_con(); note(ui, &format!("Quét lại cửa {} ải {} đã qua, hôm nay còn {} lượt:", ps + 1, cg_name(pc), con)); ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; for cnt in [1, 10] { if btn(ui, &format!("Quét {} lần", cnt), !team.is_empty() && con > 0, bw) { q = cnt; } } });
            if q > 0 {
                let mut done = 0; let mut last = String::new();
                for _ in 0..q { if self.st.quet_con() == 0 { break; } let tm = self.st.team_a(); if tm.is_empty() { break; } self.st.quet_dung(); for i in tm { self.st.fish[i].hg -= 4.0; } last = self.st.ai_win(pc, ps, true); done += 1; }
                self.amsg = if done > 0 { format!("Quét {} lần: lần cuối được {}.", done, last) } else { "Đội đói hoặc bệnh, cho ăn rồi quét tiếp.".into() }; self.st.save();
            }
        }
        h2(ui, "Đội ra trận"); note(ui, "Tối đa 3 cá, không bệnh, không đói, không bế quan. Con đang lịch luyện vẫn chọn được.");
        self.e_team(ui, |f| f.ill.is_empty() && f.hg >= 15.0 && f.bq == 0 && f.tk != "xa", |f| if f.bq > 0 { "Đang bế quan".into() } else if f.tk == "xa" { "Đang thám hiểm".into() } else { "Đói hoặc bệnh".into() }); khac_che(ui);
    }
    fn e_garden(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); self.e_stage(ui); let tt = self.stg; let lock = tt > self.st.max_tier(); let g = GT[tt]; let seed = State::seed_x(tt);
        row_c(ui, &format!("thao{}", tt), rk_color(tt), &format!("{} (có {})", HN[tt], self.st.has("thao", tt)), &format!("Chín sau {} phút, mỗi ô 3 đến 5 cây. Tưới nước để chín nhanh hơn.", GM[tt].to_string().replace('.', ",")), "", false);
        let emp = self.st.vuon.iter().filter(|p| p.t.is_none()).count(); let ripe = self.st.vuon.iter().filter(|p| p.t.is_some() && p.e <= now_ms()).count(); let kho = self.st.vuon.iter().filter(|p| p.t.is_some() && p.w == 0 && p.e > now_ms()).count();
        let bw = (ui.available_width() - 14.0) / 3.0; let (mut sow, mut reap, mut tuoi) = (false, false, false);
        ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; let k = eg::vec2(bw, 44.0);
            sow = da::nut(ui, &if lock { need_t(tt) } else { format!("Gieo {} ô\n{} {}", emp, fmt_num(seed * emp.max(1) as f64), CU[g]) }, K::Xanh, k, !lock && emp > 0 && self.st.bal(g) >= seed, None);
            tuoi = da::nut(ui, &format!("Tưới ({})", kho), K::Xanh, k, kho > 0, Some("u_nuoc")); reap = da::nut(ui, &format!("Thu ({})", ripe), K::Vang, k, ripe > 0, Some("u_qua")); });
        if sow { for i in 0..self.st.vuon.len() { if self.st.vuon[i].t.is_none() && self.st.pay_l(seed, g) { self.st.plant(i, tt); } } self.st.save(); }
        if tuoi { for i in 0..self.st.vuon.len() { let p = &self.st.vuon[i]; if p.t.is_some() && p.w == 0 && p.e > now_ms() { self.st.water(i); } } self.st.save(); }
        if reap {
            let mut got = std::collections::BTreeMap::new(); for i in 0..self.st.vuon.len() { if self.st.vuon[i].t.is_some() && self.st.vuon[i].e <= now_ms() { let (k, n) = self.st.reap(i); *got.entry(k).or_insert(0) += n; } }
            self.say(format!("Thu được {}", got.iter().map(|(k, n)| format!("{} {}", n, HN[*k])).collect::<Vec<_>>().join(", "))); self.st.save();
        }
        let plots = self.st.vuon.clone(); let mut act = None; let tg = self.t;
        da::luoi(ui, 3, plots.len(), 122.0, |ui, i, r| {
            let p = &plots[i]; let q = ui.interact(r, ui.id().with(("odat", i)), eg::Sense::click()); reg(&q, &format!("o{}", i), true); if q.clicked() { sfx("tap"); act = Some(i); } let cat = ui.clip_rect(); if !cat.intersects(r) { return; } let con = p.e - now_ms(); let chin = p.t.is_some() && con <= 0.0; let (a, b) = if chin { (rgb(0x46602a), rgb(0x24361a)) } else { (rgb(0x21424a), rgb(0x152b30)) }; da::khoi(cat, r, if chin { da::VANG } else { da::THE }, a, b);
            let cx = r.center().x; let dat = r.min.y + 76.0; da::khoi(cat, eg::Rect::from_min_max(eg::pos2(r.min.x + 9.0, dat - 9.0), eg::pos2(r.max.x - 9.0, dat + 8.0)), da::DAY, if p.w > 0 { rgb(0x5a4230) } else { rgb(0x8a6a48) }, if p.w > 0 { rgb(0x2e2018) } else { rgb(0x4a3624) });
            match p.t {
                Some(k) => { let gp = (1.0 - con / p.d).clamp(0.0, 1.0) as f32; let z = 26.0 + 36.0 * gp; let lac = if chin { (tg * 3.0 + i as f32).sin() * 1.5 } else { 0.0 }; da::hinh(cat, &format!("thao{}", k), cx + lac, dat - 1.0 - z * 0.42, z, 0.55 + 0.45 * gp, 0.0); if chin { da::de(cat, "u_sao", r.max.x - 12.0, r.min.y + 12.0, 18.0); } else { if p.w == 0 { da::de(cat, "u_nuoc", r.max.x - 12.0, r.min.y + 13.0, 20.0); } let b = eg::Rect::from_min_size(eg::pos2(r.min.x + 9.0, r.max.y - 34.0), eg::vec2(r.width() - 18.0, 7.0)); da::khoi(cat, b, da::RANH, rgb(0x0a1518), rgb(0x14262b)); da::khoi(cat, eg::Rect::from_min_size(b.min + eg::vec2(1.0, 1.0), eg::vec2(((b.width() - 2.0) * gp).max(5.0), 5.0)), da::DAY, rgb(0x8fd66a), rgb(0x4f9a3a)); }
                    da::vua(ui, cx, r.max.y - 15.0, &if chin { "Chạm để thu".to_string() } else { mmss(con) }, 12.0, if chin { C_GOLD } else { C_INK }, r.width() - 8.0, 0.5); }
                None => { da::hinh(cat, "u_mua", cx, r.min.y + 40.0, 30.0, 0.25, 1.0); da::vua(ui, cx, r.max.y - 27.0, "Ô trống", 12.0, C_DIM, r.width() - 8.0, 0.5); if !lock { da::vua(ui, cx, r.max.y - 12.0, "Chạm để gieo", 11.0, C_GOLD, r.width() - 8.0, 0.5); } }
            }
        });
        if let Some(i) = act {
            let p = self.st.vuon[i].clone();
            match p.t {
                None => { if lock { self.say(need_t(tt)); } else if self.st.pay_l(seed, g) { self.st.plant(i, tt); } else { self.say(format!("Không đủ {}", CU[g])); } }
                Some(_) if p.e <= now_ms() => { let (k, n) = self.st.reap(i); self.say(format!("Thu được {} {}", n, HN[k])); }
                Some(_) => if p.w == 0 { self.st.water(i); },
            }
            self.st.save();
        }
        let px = self.st.plot_x(); if self.st.vuon.len() < 12 && wide(ui, &format!("Mở thêm ô đất, {} hạ thạch", fmt_num(px)), self.st.xu >= px, false) { self.st.xu -= px; self.st.vuon.push(Default::default()); self.st.save(); }
    }
    fn e_alchemy(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); self.e_stage(ui); let tt = self.stg;
        for i in 0..4 {
            let can: Vec<(String, i64, i64)> = RCP[i].2.iter().map(|(k, n)| (format!("{}{}", k, tt), self.st.has(k, tt), *n)).collect(); let ok = self.st.rc_ok(i, tt); let co = self.st.rc_n(i, tt);
            let l = da::the_hinh(ui, 60.0, 60.0, da::THE, None, &[("Luyện", ok, K::Vang), ("Nhanh", ok, K::Xanh)], false, |ui| { ui.label(RichText::new(rcp_name(i, tt)).size(15.0)); note(ui, &format!("{}.", rcp_desc(i, tt))); can_do(ui, &can); });
            da::o_tai(ui.clip_rect(), l.anh, &format!("{}{}", RCP[i].0, tt), rk_color(tt), &if co > 0 { format!("x{}", co) } else { String::new() }, true);
            if l.nut == Some(0) { self.st.rc_pay(i, tt); self.st.save(); self.lo = Some(Lo { i, t: tt, h: 0.35, z: 0.5, g: 0.0, tm: 9.0, ok: 0.0, all: 0.0, end: false, n: 0 }); self.open(Panel::Furnace); return; }
            if l.nut == Some(1) { self.st.rc_pay(i, tt); self.st.rc_give(i, tt, 1); self.st.st_add("lo", 1.0); self.st.st_add("dan", 1.0); self.say(format!("Luyện được 1 {}", rcp_name(i, tt))); self.st.save(); }
        }
        note(ui, "Luyện: tự tay giữ lửa, khéo thì ra tới 4 viên. Nhanh: ra ngay 1 viên. Thảo dược trồng ở Dược viên, yêu đan rơi khi vượt ải, khoáng thạch đào ở Khoáng mạch.");
    }
    fn e_trade(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); self.e_stage(ui); let tt = self.stg; let g = GT[tt]; let lock = tt > self.st.max_tier();
        note(ui, &format!("Giá đổi mỗi 30 phút: mua lúc rẻ, bán lúc đắt. Còn {} phút tới đợt giá mới. Mỗi ngày chỉ bán ra 30 món mỗi loại, mỗi phẩm.", ((1.8e6 - now_ms() % 1.8e6) / 60000.0).ceil()));
        for (k, _) in GOODS {
            let con = self.st.mua_con(k, tt); let p = (State::g_px(k, tt, 0) * 100.0).round(); let up = State::g_px(k, tt, 0) > State::g_px(k, tt, 1); let n = self.st.has(k, tt); let mau = if p > 105.0 { C_GREEN } else if p < 90.0 { C_RED } else { C_INK };
            let l = da::the_hinh(ui, 58.0, 58.0, da::THE, None, &[("Bán hết", n > 0, K::Vang), (if con > 0 { "Mua 5" } else { "Hết hàng" }, !lock && con > 0 && self.st.bal(g) >= State::buy_x(k, tt) * 5.0, K::Xanh)], false, |ui| { ui.label(RichText::new(good_name(k, tt)).size(15.0)); ui.label(RichText::new(format!("Giá {}%, {}, còn {}", p, if up { "đang lên" } else { "đang xuống" }, con)).size(12.5).color(mau)); da::dong(ui, &[("", "Bán".into()), (xu_bt(g), fmt_num(State::sel_x(k, tt))), ("", "Mua".into()), (xu_bt(g), fmt_num(State::buy_x(k, tt)))], 12.0, C_DIM); });
            da::o_tai(ui.clip_rect(), l.anh, &format!("{}{}", k, tt), rk_color(tt), &if n > 0 { format!("x{}", fmt_num(n as f64)) } else { String::new() }, true);
            if l.nut == Some(0) { let v = State::sel_x(k, tt) * n as f64; self.st.put(k, tt, -n); self.st.add_l(v, g); self.st.st_add("ban", n as f64); self.say(format!("Bán được {} {}", fmt_num(v), CU[g])); self.st.save(); }
            if l.nut == Some(1) { self.st.mua(k, tt, 5); self.st.save(); }
        }
    }
    fn e_mine(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); self.e_stage(ui); let tt = self.stg; let lock = tt > self.st.max_tier(); { let w = ui.available_width(); self.leg(ui, LegK::Rock, w * 0.62 + 4.0); }
        if tt == self.st.mo.t {
            let (v, o) = self.st.mo_now(); txt(ui, &format!("Cá thợ mỏ đang đào ở {}: mỗi phút {:.1} {}. Tích tối đa {} giờ, tắt game vẫn đào.", MN[tt], self.st.mo_rate(), CU[GT[tt]], if self.st.tui > 0 { 24 } else { 8 }));
            if wide(ui, &format!("Thu {} {}", fmt_num(v.floor()), CU[GT[tt]]), v >= 1.0 || o >= 1.0, true) { let m = self.st.mo_take(); self.say(m); self.st.save(); }
        } else {
            txt(ui, &format!("Đội thợ đang ở {}.", MN[self.st.mo.t]));
            if wide(ui, "Chuyển cả đội sang mỏ này", !lock, false) { let _ = self.st.mo_take(); self.st.mo.t = tt; self.st.mo.v = 0.0; self.st.mo.o = 0.0; self.st.mo.ts = now_ms(); self.st.save(); }
        }
        let miners = self.st.miners(); h2(ui, &format!("Đội thợ {}/{} (cá từ giai đoạn {})", miners.len(), self.st.mo_slot(), TN[self.st.mo.t]));
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].tier() >= self.st.mo.t).collect(); l.sort_by(|a, b| State::dig_p(&self.st.fish[*b]).partial_cmp(&State::dig_p(&self.st.fish[*a])).unwrap());
        if let Some(i) = self.luoi_ca(ui, &l, |a, i| (format!("Sức đào {:.1}", State::dig_p(&a.st.fish[i])).replace('.', ","), true, miners.contains(&i))) {
            let id = self.st.fish[i].id.clone(); let _ = self.st.mo_take(); let mut l: Vec<String> = self.st.miners().iter().map(|&i| self.st.fish[i].id.clone()).collect();
            if let Some(p) = l.iter().position(|x| *x == id) { l.remove(p); } else { l.push(id); let sl = self.st.mo_slot(); if l.len() > sl { l.remove(0); } } self.st.mo.m = l; self.st.save();
        }
    }


    fn e_hunt(&mut self, ui: &mut eg::Ui) {
        self.e_wallet(ui); note(ui, "Cá ra map tự đánh quái, kiếm kinh nghiệm, linh thạch, vật liệu, pháp bảo. Tắt game vẫn đánh tối đa 8 giờ. Đầy kinh nghiệm cần độ kiếp thì cá tự về hồ, độ xong lại tự đi. Con trong đội ra trận vẫn đi được, có trận thì tự về đánh.");
        da::vi_tien(ui, &[("t_detu", format!("Đang lịch luyện {}/{}", self.st.hunters(), self.st.h_max()))]); let mc = self.st.max_cg(); let mut go = None;
        for i in 0..MP.len() {
            let m = &MP[i]; let ok = mc >= m.a; let h = self.st.fish.iter().filter(|f| f.tk == "map" && f.mp as usize == i).count(); let cd = self.st.bcd.get(&i.to_string()).copied().unwrap_or(0.0) - now_ms(); let boss = ok && cd <= 0.0 && self.st.trum_mo(i); let c = rk_color(m_t(i));
            let l = da::the_hinh(ui, 82.0, 66.0, if h > 0 { da::VANG } else { da::THE }, if ok { None } else { Some((rgb(0x182427), rgb(0x121c1f))) }, &[(&if ok { "Vào".to_string() } else { format!("Cần {}", cg_name(m.a)) }, ok, K::Vang)], false, |ui| {
                ui.label(RichText::new(m.n).size(15.0).color(if ok { C_GOLD } else { C_DIM })); note(ui, &format!("{} · quái cấp {}", cg_r(i), lv_r(i))); let mut v = vec![("sn0", fmt_num(mob_cp(i)))]; if h > 0 { v.push(("t_detu", format!("{} con", h))); } da::dong(ui, &v, 12.0, if h > 0 { C_GREEN } else { C_DIM });
            });
            let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, if ok { c } else { rgb(0x33464b) }, c); let gap = (self.st.ch as usize) > i; self.boss_tai(cat, l.anh.shrink(4.0), crate::chuong::CH[i].sp, if gap { 0.0 } else if ok { 0.72 } else { 0.94 }); if !ok { da::de(cat, "u_khoa", l.anh.center().x, l.anh.center().y, 24.0); } if boss { da::de_chu(cat, "Có boss", l.anh.center().x, l.anh.min.y + 3.0, 10.0, WHITE, 0.5, Some(rgb(0xcf5a4c))); }
            if l.nut.is_some() { go = Some(i); }
        }
        if let Some(i) = go { self.open(Panel::HMap(i)); self.hsc = None; }
    }
    pub fn e_bn(&self, ui: &mut eg::Ui) { da::vi_tien(ui, &[("xu0", fmt_num(self.st.xu.floor())), ("ngoc", fmt_num(self.st.ngoc.floor())), ("bn", fmt_num(self.st.bn.floor()))]); }
    fn e_deba(&mut self, ui: &mut eg::Ui) {
        if let Some(i) = self.co_cho() { self.ke_truyen(i, 0, false); return; }
        if self.st.db.is_none() {
            txt(ui, "Cái ghế ở Đế Bá Điện bỏ trống từ ngày Tổ Long mất, giờ là của bạn. Hãy chọn danh hiệu, tên ao và một thiên phú. Thiên phú tăng theo tông cấp, chọn rồi không đổi được.");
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
        crate::da::Khung::the().fill(Color32::from_rgba_unmultiplied(64, 51, 26, 150)).corner_radius(10).inner_margin(10).show(ui, |ui| { ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| ui.label(RichText::new("Đế Bá Bảng").color(C_GOLD).size(18.0).family(eg::FontFamily::Name("serif".into()))));
            eg::Grid::new("bang").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| { for (k, v) in &rows { ui.label(RichText::new(*k).color(C_GOLD).size(12.5)); ui.add(eg::Label::new(RichText::new(v).size(12.5)).wrap()); ui.end_row(); } });
        });
        self.e_co(ui); if self.man.is_some() { return; }
        h2(ui, tp.1); note(ui, &format!("{} +{}%, tăng theo tông cấp.", tp.2, (self.st.tp_v() * 100.0).round()));
        h2(ui, &format!("Mở rộng {}", db.p));
        note(ui, &format!("Cấp {}: kinh nghiệm cá và linh thạch kiếm được +{}%, mỗi quân đoàn chứa {} quân. Bạn có {} bản nguyên.", self.st.ao, self.st.ao * 3, fmt_num(self.st.cap_q()), fmt_num(self.st.bn)));
        let c = self.st.ao_x();
        if wide(ui, &format!("Nâng tiên ao, {} bản nguyên", fmt_num(c)), self.st.bn >= c, true) { self.st.bn -= c; self.st.ao += 1; self.st.save(); }
        note(ui, "Bản nguyên có được khi chinh phạt vị diện và gặp kỳ ngộ. Dùng để nâng tiên ao và thăng căn cốt cho cá (Đệ tử, mục Chỉ số).");
    }
    fn e_army(&mut self, ui: &mut eg::Ui, k: usize) {
        self.st.qd_fix(); self.e_bn(ui); da::vi_tien(ui, &[("f_thuyquan", format!("{} quân", fmt_num(self.st.army_n()))), ("sn0", format!("Sức chiến đấu {}", fmt_num(self.st.army_p())))]);
        let mut sw = None; let so: Vec<(f64, f64)> = (0..4).map(|i| (self.st.qd[i].n, self.st.pw_q(i).round())).collect();
        da::luoi(ui, 2, 4, 76.0, |ui, i, r| {
            let q = ui.interact(r, ui.id().with(("quan", i)), eg::Sense::click()); reg(&q, QD[i].0, true); if q.clicked() { sw = Some(i); } let cat = ui.clip_rect(); let c = hex(QD[i].2); let on = i == k; da::khoi(cat, r, if on { da::VANG } else { da::THE }, mix(rgb(0x1f3c43), c, if on { 0.45 } else { 0.18 }), mix(rgb(0x12262b), c, if on { 0.25 } else { 0.08 }));
            let p = eg::Rect::from_min_size(r.min + eg::vec2(6.0, 8.0), eg::vec2(58.0, r.height() - 16.0)); da::khoi(cat, p, da::O_DO, c, c); let f = Fish { k: QD[i].3.into(), ..Default::default() }; self.ca_tai(cat, p.shrink(2.5), &f, 1.0); let x = p.max.x + 7.0; let w = r.max.x - x - 5.0; let ten: Vec<&str> = QD[i].0.splitn(3, ' ').collect(); let (a, b) = if ten.len() > 2 { (format!("{} {}", ten[0], ten[1]), ten[2].to_string()) } else { (QD[i].0.to_string(), String::new()) };
            da::vua(ui, x, r.min.y + 15.0, &a, 12.5, C_INK, w, 0.0); da::vua(ui, x, r.min.y + 31.0, &b, 12.5, C_INK, w, 0.0); da::vua(ui, x, r.min.y + 47.0, &format!("{} quân", fmt_num(so[i].0)), 11.5, C_GOLD, w, 0.0); da::vua(ui, x, r.min.y + 62.0, &format!("Sức {}", fmt_num(so[i].1)), 11.5, C_DIM, w, 0.0);
        });
        if let Some(i) = sw { sfx("tap"); self.panel = Panel::Army(i); return; }
        let q = self.st.qd[k].clone(); let cap = self.st.cap_q(); let can = (cap - q.n).min((self.st.xu / 30.0).floor()).max(0.0); let w = ui.available_width();
        h2(ui, QD[k].0); note(ui, &format!("{}. Mỗi quân 30 hạ thạch.", QD[k].1)); da::thanh(ui, w, 14.0, (q.n / cap.max(1.0)) as f32, hex(QD[k].2), &format!("Quân số {}/{}", fmt_num(q.n), fmt_num(cap)));
        let bw = (w - 7.0) / 2.0; let (mut a, mut b) = (false, false); ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; a = btn(ui, "Chiêu 10 quân, 300", can >= 10.0, bw); b = da::nut(ui, &if can > 0.0 { format!("Chiêu {} quân", fmt_num(can)) } else if q.n >= cap { "Đã đủ quân".into() } else { "Thiếu linh thạch".into() }, K::Vang, eg::vec2(bw, 34.0), can > 0.0, None); });
        if a { self.st.recruit(k, 10.0); self.st.save(); } if b { self.st.recruit(k, can); self.st.save(); }
        let (tx, wn) = (self.st.tr_x(k), self.st.wp_n(k));
        if row_i(ui, "sn1", &format!("Luyện binh cấp {}", q.l), "+12% sức chiến đấu mỗi cấp", &fmt_num(tx), self.st.xu >= tx) { self.st.xu -= tx; self.st.qd[k].l += 1; self.st.save(); }
        if row_i(ui, "eq03", &format!("Binh khí cấp {}", q.e), "+10% sức chiến đấu mỗi cấp", &format!("{} ngọc", wn), self.st.ngoc >= wn) { self.st.ngoc -= wn; self.st.qd[k].e += 1; self.st.save(); }
        let gn = self.st.gen(k).map(|f| format!("{}{}", f.n, if f.hh.is_empty() { String::new() } else { format!(", {}", hh_name(&f.hh)) })).unwrap_or("chưa có".into());
        h2(ui, &format!("Chủ tướng: {}", gn)); note(ui, "Cá mạnh làm chủ tướng giúp quân mạnh hơn; cá đã hóa hình cầm quân giỏi hơn hẳn. Chạm vào cá đang chọn để cho nghỉ.");
        let mut l: Vec<usize> = (0..self.st.fish.len()).filter(|&i| self.st.fish[i].stage() > 1).collect(); l.sort_by(|a, b| { let (p, q) = (&self.st.fish[*a], &self.st.fish[*b]); (!q.hh.is_empty()).cmp(&!p.hh.is_empty()).then(q.cp().partial_cmp(&p.cp()).unwrap()) }); l.truncate(12);
        if let Some(fi) = self.luoi_ca(ui, &l, |a, i| { let f = &a.st.fish[i]; let o = (0..4).find(|&q| a.st.qd[q].g == f.id); let khac = o.map_or(false, |q| q != k); (if khac { "Quân khác".to_string() } else if !f.hh.is_empty() { hh_name(&f.hh).to_string() } else { fmt_num(f.cp()) }, !khac, o == Some(k)) }) { let id = self.st.fish[fi].id.clone(); let g = &mut self.st.qd[k].g; *g = if *g == id { String::new() } else { id }; self.st.save(); }
    }
    fn e_worlds(&mut self, ui: &mut eg::Ui) {
        self.st.qd_fix(); self.e_bn(ui); let an = self.st.army_n(); da::vi_tien(ui, &[("f_thuyquan", format!("{} quân", fmt_num(an))), ("sn0", format!("Sức chiến đấu {}", fmt_num(self.st.army_p())))]); if an <= 0.0 { if row_i(ui, "f_thuyquan", "Chưa có quân", "Chiêu binh trước rồi mới chinh phạt được", "Chiêu binh", true) { self.go(Panel::Army(0)); return; } }
        let (cx, cb, any_) = self.st.cong(); if any_ && dong_the(ui, "u_qua", WHITE, "Thu", cx > 0.0, |ui| { ui.label(RichText::new("Quà các vị diện gửi về").size(14.5)); da::dong(ui, &[("xu0", fmt_num(cx)), ("bn", fmt_num(cb as f64))], 13.0, C_GOLD); note(ui, "Tích tối đa 12 giờ"); }) { self.st.take_cong(); self.st.save(); }
        let mut act = None;
        for i in 0..10 {
            let q = self.st.wd[i].clone(); let o = self.st.w_open(i); let done = q.s >= 5; let c = hex(WD[i].2); let sub = if done && !q.c.is_empty() { wc_name(&q.c).to_string() } else if o && !done { format!("{}{}", fmt_num(self.st.w_p(i, q.s)), if q.s == 4 { " · Thiên Đạo Ý Chí" } else { "" }) } else { String::new() };
            let nut: Option<(String, bool, usize)> = if !o { None } else if done { Some(if q.c.is_empty() { (if self.st.co_xem(muoico::CO0 + i) { "Định đoạt" } else { "Nhận cờ" }.into(), true, 1) } else if q.cd > now_ms() { (format!("Chờ {} phút", ((q.cd - now_ms()) / 60000.0).ceil()), false, 0) } else { ("Càn quét".into(), an > 0.0, 0) }) } else { Some(("Xuất chinh".into(), an > 0.0, 0)) }; let ns: Vec<(&str, bool, K)> = nut.iter().map(|n| (n.0.as_str(), n.1, K::Vang)).collect();
            let l = da::the_hinh(ui, 82.0, 68.0, if o && !done { da::VANG } else { da::THE }, if o { None } else { Some((rgb(0x182427), rgb(0x121c1f))) }, &ns, false, |ui| { ui.label(RichText::new(WD[i].0).size(15.0).color(if o { C_GOLD } else { C_DIM })); note(ui, &if o { WD[i].1.to_string() } else { format!("Phá {} để mở", WD[i - 1].0) }); if o { da::cham(ui, q.s as usize, 5, rgb(0xf3cb6b)); } if !sub.is_empty() { da::dong(ui, &[(if done { "u_ok" } else { "sn0" }, sub.clone())], 12.0, if done { C_GREEN } else { C_DIM }); } });
            let cat = ui.clip_rect(); da::khoi(cat, l.anh, da::O_DO, if o { c } else { rgb(0x33464b) }, c); let f = Fish { k: WD[i].3.into(), ..Default::default() }; self.ca_tai(cat, l.anh.shrink(2.5), &f, if o { 1.0 } else { 0.2 }); if !o { da::de(cat, "u_khoa", l.anh.center().x, l.anh.center().y, 24.0); }
            if l.nut.is_some() { act = Some((i, nut.unwrap().2)); }
        }
        if let Some((i, a)) = act { if a == 1 { self.dinh_doat(i); } else if let Some(wr) = self.st.war_start(i) { self.war = Some(wr); self.open(Panel::War); self.st.save(); } }
    }


    fn e_event(&mut self, ui: &mut eg::Ui) {
        let e = &EV[day_n(0)]; let c = hex(e.2); let w = ui.available_width(); let (r, _) = ui.allocate_exact_size(eg::vec2(w, 118.0), eg::Sense::hover()); let cat = ui.clip_rect(); da::khoi(cat, r, da::VANG, mix(c, BLACK, 0.35), mix(c, BLACK, 0.72));
        da::vua(ui, r.center().x, r.min.y + 19.0, e.0, 19.0, C_GOLD, w - 24.0, 0.5); let pw = 92.0; for (j, k) in e.1.iter().enumerate() { let p = eg::Rect::from_min_size(eg::pos2(r.center().x + if j == 0 { -pw - 6.0 } else { 6.0 }, r.min.y + 34.0), eg::vec2(pw, 54.0)); da::khoi(cat, p, da::O_DO, rgb(0xf3cb6b), rgb(0xf3cb6b)); let f = Fish { k: k.to_string(), ..Default::default() }; self.ca_tai(cat, p.shrink(2.5), &f, 1.0); da::vua(ui, p.center().x, p.max.y + 13.0, sp_name(k), 12.0, C_INK, pw + 20.0, 0.5); }
        da::vi_tien(ui, &[("evp", format!("{} điểm sự kiện", fmt_num(self.st.evp.floor())))]); note(ui, &format!("Vượt ải, đào khoáng, luyện đan, kết đạo lữ đều được cộng điểm. Điểm dư giữ sang ngày sau. Ngày mai: {}.", EV[day_n(1)].0));
        let l = self.st.ev_left();
        if wide_i(ui, "f_sukien", &if l > 0 { format!("Vớt bong bóng báu (còn {} lượt)", l) } else { "Hết lượt vớt hôm nay".into() }, l > 0, true) { self.st.evd.n += 1; self.st.save(); self.bub = Some(BubG { t: 20.0, s: 0, b: vec![], n: 0.0, fx: vec![], end: false }); self.open(Panel::Bubble); return; }
        let t0 = self.st.max_tier(); h2(ui, &format!("Đổi quà giai đoạn {}", TN[t0])); let xx = (EVP[t0] * 0.3).round();
        let mut rows: Vec<(char, usize, String, String, String, f64)> = vec![];
        for (j, k) in e.1.iter().enumerate() { if has_sp(k) { rows.push(('e', j, String::new(), format!("Linh noãn {}", sp_name(k)), "Phẩm ngẫu nhiên theo giai đoạn".into(), EVP[t0])); } }
        for j in 0..RCP.len() { rows.push(('p', j, format!("{}{}", RCP[j].0, t0), format!("2 {}", rcp_name(j, t0)), rcp_desc(j, t0), xx)); }
        rows.push(('y', 0, format!("yd{}", t0), format!("10 {}", good_name("yd", t0)), format!("Nguyên liệu luyện đan giai đoạn {}", TN[t0]), xx)); rows.push(('b', 0, "bf_exp".into(), format!("Một lá bùa {} cấp", TN[t0]), "Ngẫu nhiên".into(), (xx * 0.5).round())); rows.push(('n', 0, "ngoc".into(), "5 ngọc".into(), String::new(), 100.0));
        for (c, j, b, n, d, cost) in rows {
            let lab = format!("{} điểm", fmt_num(cost)); let l = da::the_hinh(ui, 48.0, 48.0, da::THE, None, &[(&lab, self.st.evp >= cost, K::Vang)], false, |ui| { ui.label(RichText::new(&n).size(14.5)); if !d.is_empty() { note(ui, &d); } }); let cat = ui.clip_rect(); if b.is_empty() { da::khoi(cat, l.anh, da::O_DO, rk_color(t0), rk_color(t0)); self.trung_tai(cat, l.anh.shrink(2.0), rk_color(t0), j as f32); } else { da::o_tai(cat, l.anh, &b, rk_color(t0), "", true); }
            if l.nut.is_some() { if let Some(m) = self.st.ev_ex(c, j, t0) { self.say(format!("Đổi được {}", m)); self.st.save(); } else { self.say("Chưa đổi được: hết chỗ hoặc thiếu điểm."); } }
        }
    }
    // ---------------- hộp nhập chữ ----------------
    fn eg_ask(&mut self, ctx: &eg::Context) -> (bool, bool, bool) {
        let Some(a) = self.ask.as_mut() else { return (false, false, false) };
        let (mut done, mut cancel, mut suggest) = (false, false, false);
        let first = !a.opened;
        if first { a.opened = true; macroquad::miniquad::window::show_keyboard(true); }
        let (lw, lh) = (self.g.lw, self.g.lh); let man = eg::Rect::from_min_size(eg::pos2(0.0, 0.0), eg::vec2(lw, lh)); let w = (lw - 36.0).min(420.0); let r = eg::Rect::from_min_size(eg::pos2((lw - w) / 2.0, 96.0), eg::vec2(w, 172.0)); da::khoi(man, r, da::BANG, rgb(0x173840), rgb(0x0a181c)); let nhat = matches!(a.k, AskK::Log | AskK::Gift);
        eg::Area::new(eg::Id::new("nhap")).fixed_pos(r.min).order(eg::Order::Foreground).show(ctx, |ui| { eg::Frame::NONE.inner_margin(16).show(ui, |ui| { ui.set_width(w - 32.0);
            let mut z = 18.0; let f = |z: f32| eg::FontId::new(z, eg::FontFamily::Name("serif".into())); while z > 13.0 && ui.painter().layout_no_wrap(a.title.clone(), f(z), C_GOLD).size().x > w - 34.0 { z -= 0.5; } ui.label(RichText::new(a.title.as_str()).font(f(z)).color(Color32::from_rgb(250, 222, 150)));
            { let (r, _) = ui.allocate_exact_size(eg::vec2(ui.available_width(), 6.0), eg::Sense::hover()); da::khoi(man, r, da::GACH, rgb(0xe6bb58), WHITE); } ui.add_space(2.0);
            let (o, _) = ui.allocate_exact_size(eg::vec2(w - 32.0, 44.0), eg::Sense::hover()); da::khoi(man, o, da::RANH, rgb(0x081316), rgb(0x12262b)); let r = ui.put(o.shrink2(eg::vec2(16.0, 6.0)), eg::TextEdit::singleline(&mut a.text).char_limit(if matches!(a.k, AskK::Log) { 120 } else { 24 }).frame(false).vertical_align(eg::Align::Center).text_color(C_INK).font(eg::FontId::proportional(18.0)));
            if first { r.request_focus(); } if r.lost_focus() && ui.input(|i| i.key_pressed(eg::Key::Enter)) { done = true; } ui.add_space(6.0);
            let n = if nhat { 2.0 } else { 3.0 }; let bw = (w - 32.0 - 7.0 * (n - 1.0)) / n; let k = eg::vec2(bw, 40.0);
            ui.horizontal(|ui| { ui.spacing_mut().item_spacing.x = 7.0; if da::nut(ui, "Hủy", K::Toi, k, true, None) { cancel = true; } if !nhat && da::nut(ui, "Gợi ý", K::Xanh, k, true, None) { suggest = true; } if da::nut(ui, if nhat { "Xác nhận" } else { "Lưu" }, K::Vang, k, true, None) { done = true; } });
        }); });
        if suggest { a.text = match a.k { AskK::Tong => { const L: [&str; 10] = ["Tiểu Ngư Tông", "Long Môn Tông", "Bích Ba Ngư Tông", "Thương Hải Tông", "Hóa Long Môn", "Linh Ngư Các", "Vạn Lân Tông", "Ngư Dược Môn", "Lưu Ly Trì", "Kình Thiên Tông"]; L[(L.iter().position(|x| *x == a.text).map_or(0, |p| p + 1)) % L.len()].into() } AskK::Fish(_) => new_name(&a.text), AskK::DbN => DB_N[(DB_N.iter().position(|x| *x == a.text).map_or(0, |p| p + 1)) % DB_N.len()].into(), AskK::DbP => DB_P[(DB_P.iter().position(|x| *x == a.text).map_or(0, |p| p + 1)) % DB_P.len()].into(), AskK::Gift => a.text.clone(), AskK::Log => ["Bị giật", "Bị đứng", "Chữ bị tràn", "Bấm không ăn", "Hình hiển thị sai", "Mất đồ hoặc tiền"][(a.text.len() * 7 + 1) % 6].into() }; }
        (done, cancel, suggest)
    }
    fn ask_finish(&mut self, done: bool, cancel: bool) {
        let Some(a) = self.ask.as_ref() else { return };
        let name: String = a.text.chars().filter(|c| !c.is_control() && *c != '<' && *c != '>').collect::<String>().trim().to_string();
        if done && !name.is_empty() {
            let k = a.k.clone(); self.ask = None; macroquad::miniquad::window::show_keyboard(false);
            match k {
                AskK::Fish(id) => if let Some(i) = self.st.find(&id) { self.st.fish[i].n = name.clone(); self.say(format!("Đã đổi tên thành {}.", name)); self.st.save(); },
                AskK::Tong => { self.st.tong = name.clone(); self.say(format!("Từ nay gọi là {}.", name)); self.st.save(); }
                AskK::DbN => self.db_n = name,
                AskK::DbP => self.db_p = name,
                AskK::Log => self.nk_dau(&name),
                AskK::Gift => { let m = self.st.gift(&name); self.say(m); self.st.save(); }
            }
        } else if cancel || done { self.ask = None; macroquad::miniquad::window::show_keyboard(false); }
    }
}
