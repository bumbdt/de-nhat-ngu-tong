// Trang của từng lầu trên bản đồ (cảnh, lời giới thiệu tính năng), cảnh của sáu kỳ ngộ, trang "có gì mới" sau khi cập nhật.
use super::*;
use crate::da::{self, rgb};
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// một dòng giới thiệu cho mỗi tính năng trên bản đồ
pub fn mo_ta(n: &str) -> &'static str {
    match n {
        "Phi Thăng Bảng" => "Tiên tổ phù hộ cả tông, gửi quà, xuống đánh boss", "Cảnh giới" => "45 cảnh giới, 4 giới và các mốc thiên kiếp", "Nghiên cứu" => "Tăng lễ tạ, đào khoáng, độ kiếp, di truyền", "Đồ giám" => "Các loài cá và phẩm đã gặp",
        "Đế Bá" => "Mười lá cờ cho cả đàn mạnh mãi, nâng tiên ao", "Thủy quân" => "Phá thủy trại, trợ chiến mỗi trận boss", "Chinh phạt" => "Đội cá đánh mười chủ vị diện, thắng thì nhận cờ", "Kỳ ngộ" => "Chuyện lạ tìm tới, chọn đúng thì có thưởng",
        "Xếp trận" => "Chọn ba con ra trận, đứng vị trí nào, đi đánh đâu", "Hộ Tông Đại Trận" => "Đốt linh thạch, luyện trận nhãn, cả tông mạnh lên", "Vạn Tông Bảng" => "Khiêu chiến các tông, leo tới hạng nhất", "Nhiệm vụ" => "Điểm danh và việc trong ngày", "Thành tựu" => "Mốc dài hạn, thưởng ngọc", "Thỉnh cầu" => "Tông khác xin rước đệ tử, trả lễ hậu",
        "Đan phòng" => "Luyện đan từ thảo dược và yêu đan", "Thí Luyện Tháp" => "Leo từng tầng, cứ 10 tầng gặp một trùm", "Vượt ải" => "Phá ải lấy vật liệu, mở đường phi thăng", "Bảng chiến lực" => "Xếp hạng đệ tử theo chiến lực",
        "Rèn pháp bảo" => "Mở rương, rèn từ khoáng thạch và yêu đan", "Kho pháp bảo" => "Mua, bán, phân giải pháp bảo", "Túi đồ" => "Pháp bảo, đan dược, vật liệu đang có", "Dược viên" => "Trồng thảo dược để luyện đan",
        "Động phủ" => "Xây công trình, cộng vĩnh viễn cho cả đàn", "Trợ thủ" => "Ốc, rùa, mực, cua làm việc trong bể", "Nền bể" => "Đổi nền, chọn ngày đêm, sắp đồ trang trí", "Thương hội" => "Mua bán vật liệu theo giá lên xuống", "Khu chợ" => "Phù, trận đồ, kinh thư, áo, linh noãn",
        "Sự kiện" => "Vớt bong bóng báu, đổi quà theo ngày", "Linh Noãn Đài" => "Quay trứng, gom viên trùng để nâng phẩm cho cá", "Đua cá" => "Bấm thật nhanh để về đích trước", "Vòng quay" => "Thử vận may lấy linh noãn, ngọc, bùa", "Tiền trang" => "Đổi qua lại bốn loại linh thạch",
        "Lịch luyện" => "Gửi cá đi đánh quái, tắt game vẫn đánh", "Bí cảnh" => "Bảy tầng rẽ nhánh, chọn phúc, tìm di vật", "Boss thế giới" => "Mỗi ngày ba lượt, đánh càng đau quà càng nhiều", "Thám hiểm" => "Cử cá đi tìm kho báu theo giờ", "Linh Tuyền" => "Tung linh võng chiêu mộ cá hoang", "Đào khoáng" => "Đập đá lấy khoáng, cá thợ tự đào linh thạch", _ => "",
    }
}
/// các bản đã ra, mới nhất ở đầu: số bản, tên, nội dung
pub fn lich_su() -> Vec<(&'static str, &'static str, &'static str)> { include_str!("../ci/lich_su.txt").lines().filter_map(|l| { let mut p = l.splitn(3, '|'); Some((p.next()?, p.next()?, p.next()?)) }).collect() }
/// một nhân vật phụ trong cảnh
fn vai(k: &str, hh: &str, gt: u8, r: usize, hue: f64, id: &str) -> Fish { Fish { k: k.into(), hh: hh.into(), gt, g: Some(crate::fx::demo_gene(k, r, "scale", "", hue)), id: id.into(), ..Default::default() } }

impl App {
    pub fn e_lau(&mut self, ui: &mut eg::Ui, i: usize) {
        self.lau_canh(ui, i); let it = self.lau_items(i);
        for (n, p) in it {
            let lock = self.st.khoa(n); let bd = self.act_badge(n); let co = !bd.is_empty() && lock.is_none();
            let l = da::the_hinh(ui, 52.0, 48.0, if co { da::VANG } else { da::THE }, if lock.is_some() { Some((rgb(0x182427), rgb(0x121c1f))) } else { None }, &[], true, |ui| {
                ui.set_max_width(ui.available_width() - 20.0); ui.label(RichText::new(n).size(15.5).color(if lock.is_some() { C_DIM } else { C_INK })); note(ui, mo_ta(n));
                if let Some(c) = lock { ui.label(RichText::new(format!("Mở khi có cá đạt {}", cg_name(c))).size(12.0).color(C_GOLD)); } else if co { ui.label(RichText::new(&bd).size(12.0).color(C_GREEN)); }
            });
            let cat = ui.clip_rect(); let a = l.anh.center(); reg(&l.cham, n, true); da::hinh(cat, bt_ten(n), a.x, a.y, 50.0, if lock.is_some() { 0.6 } else { 1.0 }, if lock.is_some() { 1.0 } else { 0.0 }); if lock.is_some() { da::de(cat, "u_khoa", a.x + 15.0, a.y + 13.0, 22.0); } else { da::vua(ui, l.cham.rect.max.x - 15.0, l.cham.rect.center().y, "›", 24.0, C_DIM, 20.0, 0.5); }
            if co { da::de(cat, "u_canh", l.cham.rect.max.x - 6.0, l.cham.rect.min.y + 6.0, 19.0); }
            if l.cham.clicked() { sfx("tap"); match lock { Some(c) => self.say(format!("{} mở khi có cá đạt {}.", n, cg_name(c))), None => self.go(p) } }
        }
    }
    /// trang có gì mới: các bản gần đây, bản đang dùng ở đầu
    pub fn e_moi(&mut self, ui: &mut eg::Ui) {
        for (i, (so, ten, nd)) in lich_su().into_iter().enumerate() {
            if i == 1 { h2(ui, "Các bản trước"); }
            da::the_hinh(ui, 0.0, 26.0, if i == 0 { da::VANG } else { da::THE }, if i == 0 { Some((rgb(0x4a3c1c), rgb(0x241d10))) } else { None }, &[], false, |ui| { ui.label(RichText::new(ten).size(if i == 0 { 17.0 } else { 14.5 }).color(C_GOLD)); note(ui, &format!("Bản {}", so)); if i == 0 { for c in nd.split(". ") { ui.label(RichText::new(format!("· {}", c.trim_end_matches('.'))).size(13.5)); } } else { ui.label(RichText::new(nd).size(12.8).color(C_INK)); } });
        }
    }
    /// cảnh minh họa của kỳ ngộ thứ i
    pub fn ky_ve(&self, i: usize, x: f32, y: f32, w: f32, h: f32) {
        let g = &self.g; let t = self.t; let (cx, cy) = (x + w / 2.0, y + h / 2.0); let (d, r) = self.st.dem_nay(); let bg = ["dem", "hoang", "dem", "", "rung", "tien"][i.min(5)]; let (d, r) = match i { 0 | 2 => (1.0, 0.0), 5 => (0.25, 0.3), _ => (d * 0.6, r) };
        g.nen(x, y, w, h, t, bg, d, r); let mut ds: Vec<&Fish> = self.st.fish.iter().collect(); ds.sort_by(|a, b| b.cp().partial_cmp(&a.cp()).unwrap_or(std::cmp::Ordering::Equal));
        let ta = |z: f32, px: f32, py: f32, huong: f32| { if let Some(f) = ds.first() { let ng = !f.hh.is_empty() && f.ng == 0; g.fx_quang(px, py, 74.0, alpha(rk_color(f.rk()), 0.35)); g.nguoi_hoac_ca(f, px, py + (t * 1.3).sin() * 3.0, if ng { z * 1.35 } else { z }, huong, t); } };
        match i {
            0 => { // sao băng rơi, linh noãn đá phát sáng
                for j in 0..6 { let z = j as f32; let q = (t * 0.30 + z * 0.167).fract(); let p = vec2(x + w * (0.30 + 0.155 * z), y - 22.0) + vec2(-96.0, 124.0) * q; let a = (q * 3.14).sin(); g.fx_beam(p + vec2(38.0, -49.0), p, 7.0, Color::new(1.0, 0.82, 0.45, 0.95 * a), 0.0, 1.0); g.fx_star(p.x, p.y, 17.0, Color::new(1.0, 0.92, 0.70, a)); }
                let (ex, ey) = (x + w * 0.66, y + h - 46.0); g.fx_star(ex, ey, 128.0 + 10.0 * (t * 2.0).sin(), Color::new(1.0, 0.74, 0.35, 0.55)); g.fx_circle(ex, y + h - 14.0, 74.0, 0.22, Color::new(1.0, 0.84, 0.5, 0.8)); g.fx_egg(ex, ey, 31.0, (t * 2.3).sin() * 0.05, rgb(0x8a7a78), rgb(0xffb04a), 0.40, 3.0); for j in 0..6 { let z = j as f32; let q = (t * 0.45 + z * 0.167).fract(); g.fx_star(ex + (z * 1.9).sin() * 34.0, ey + 24.0 - q * 84.0, 10.0 * (1.0 - q), Color::new(1.0, 0.86, 0.5, 1.0)); }
                ta(25.0, x + w * 0.27, y + h * 0.60, 1.0);
            }
            1 => { // sứ giả Đế Chủ đòi cống nạp
                g.tranh("d_mon", cx, y + h - 6.0, 0.86, 0.0, 1.0, Color::new(0.86, 0.80, 0.80, 1.0)); g.co_bay(x + 8.0, y + h - 6.0, 0.52, t, hex("#3aa0e8"), true, 1.0); g.co_bay(x + w - 62.0, y + h - 6.0, 0.52, t + 1.0, hex("#e0483a"), true, 1.0);
                let f = vai("xiem", "sat", 1, 4, 350.0, "suagia"); g.fx_quang(x + w * 0.72, cy, 92.0, Color::new(1.0, 0.30, 0.20, 0.42)); g.nguoi_hoac_ca(&f, x + w * 0.72, cy + 4.0 + (t * 1.5).sin() * 2.0, 43.0, -1.0, t + 2.0); ta(27.0, x + w * 0.29, y + h * 0.56, 1.0);
            }
            2 => { // cá già kể chuyện dưới trăng
                g.fx_quang(cx + 60.0, y + 42.0, 120.0, Color::new(0.55, 0.70, 1.0, 0.45)); for (r, q) in [(64.0, 0.30), (27.0, 0.95)] { g.fx_quang(cx + 60.0, y + 42.0, r, Color::new(0.86, 0.93, 1.0, q)); } g.tranh("d_sen", x + w * 0.80, y + h - 4.0, 0.62, 0.0, 1.0, Color::new(0.72, 0.78, 0.96, 1.0));
                let f = Fish { k: "vtay".into(), g: Some(crate::fish::Gene { hu: [210.0, 40.0], ..crate::fx::demo_gene("vtay", 2, "scale", "", 210.0) }), ..Default::default() }; let (fx, fy) = (x + w * 0.62, y + h * 0.66 + (t * 0.9).sin() * 3.0); g.fx_aura(fx, fy, 74.0, Color::new(0.65, 0.78, 1.0, 0.35), WHITE, 3, 2.0); g.fish("vtay", &look(&f), fx, fy, 41.0, -1.0, t * 0.8, 0.0, 0.92);
                for j in 0..5 { let z = j as f32; let q = (t * 0.22 + z * 0.2).fract(); g.ring(fx - 50.0 + (q * 8.0 + z).sin() * 5.0, fy - 6.0 - q * 76.0, 2.0 + 4.5 * q, 1.2, Color::new(0.85, 0.95, 1.0, 0.8 * (1.0 - q))); } ta(22.0, x + w * 0.22, y + h * 0.70, 1.0);
            }
            3 => { // khe nứt giới bích
                let (vx, vy) = (cx + 18.0, cy - 8.0); g.fx_suong(vx, vy, 150.0, 96.0, Color::new(0.06, 0.02, 0.14, 0.75)); g.fx_vortex(vx, vy, 78.0 + 3.0 * (t * 2.0).sin(), 0.92, Color::new(0.62, 0.40, 1.0, 1.0), Color::new(1.0, 0.86, 1.0, 1.0), 0.9); for j in 0..6 { let z = j as f32; let a = z * 1.047 + (t * 0.7).floor() * 0.6; let q = ((t * 1.6 + z * 0.37).fract() - 0.55).max(0.0) / 0.45; if q > 0.0 { let p = vec2(vx, vy) + vec2(a.cos() * 112.0, a.sin() * 80.0); g.fx_bolt(vec2(vx, vy) + vec2(a.cos(), a.sin()) * 34.0, p, 13.0, Color::new(0.76, 0.60, 1.0, 1.0), z * 7.0 + (t * 9.0).floor(), 1.0 - q); } }
                for (j, b) in ["ngoc", "bn", "xu0", "ngoc"].iter().enumerate() { let z = j as f32; let q = (t * 0.17 + z * 0.25).fract(); let a = z * 1.7 + q * 2.6; g.bt(b, vx + a.cos() * (16.0 + 88.0 * q), vy + a.sin() * (10.0 + 54.0 * q), 13.0 + 15.0 * q, (q * 3.14).sin(), 0.0); } ta(22.0, x + w * 0.17, y + h * 0.72, 1.0);
            }
            4 => { // hai bầy tranh gốc sen
                g.tranh("d_sen", cx, y + h - 4.0, 0.92, 0.0, 1.0, WHITE); let xo = (t * 1.5).sin(); for j in 0..12 { let z = (j / 2) as f32; let s = if j % 2 == 0 { -1.0f32 } else { 1.0 }; let k = if s < 0.0 { "hong" } else { "neon" }; let k = if sp_keys().contains(&k) { k } else if s < 0.0 { "vang" } else { "bay" }; let f = vai(k, "", 0, 0, if s < 0.0 { 8.0 } else { 212.0 }, "bay"); let px = cx + s * (46.0 + 21.0 * z - 13.0 * xo.max(0.0) + 4.0 * (t * 5.0 + z).sin()); let py = y + h * 0.40 + ((z * 2.4 + s).sin()) * 34.0 + (t * 3.0 + z * 1.4).sin() * 3.0; g.fish(k, &look(&f), px, py, 15.0, -s, t * 3.4 + z, 0.0, 1.0); }
                if xo > 0.55 { let q = (xo - 0.55) / 0.45; for j in 0..4 { let z = j as f32; g.fx_star(cx + (z * 2.4).sin() * 16.0, y + h * 0.40 + (z * 1.7).cos() * 26.0, 34.0 * q, Color::new(1.0, 0.85, 0.5, q)); } }
            }
            _ => { // Thiên Đạo mở mắt
                let (ex, ey) = (cx, y + 46.0); for j in 0..16 { let a = j as f32 * 0.3927 + t * 0.07; g.fx_beam(vec2(ex, ey), vec2(ex, ey) + vec2(a.cos() * 210.0, a.sin() * 150.0), 13.0 + 8.0 * (j % 3) as f32, Color::new(1.0, 0.86, 0.50, 0.34), 1.0, 0.0); } g.fx_quang(ex, ey, 120.0, Color::new(1.0, 0.72, 0.30, 0.34));
                let mo = 1.0 - ((t * 0.21).fract() - 0.93).max(0.0) / 0.07 * if (t * 0.21).fract() > 0.93 { 1.0 } else { 0.0 }; let ho = 22.0 * mo.max(0.06); for (k, cc) in [(1.16f32, rgb(0xb07a28)), (1.0, rgb(0xfff6dc))] { let n = 22; for q in 0..n { let u0 = q as f32 / n as f32 * 2.0 - 1.0; let u1 = (q + 1) as f32 / n as f32 * 2.0 - 1.0; let c = |u: f32| (1.0 - u * u).max(0.0).powf(0.85) * (ho + if k > 1.0 { 4.0 } else { 0.0 }); let l = 60.0 * k; for s in [-1.0f32, 1.0] { g.tri(vec2(ex + u0 * l, ey), vec2(ex + u0 * l, ey + s * c(u0)), vec2(ex + u1 * l, ey + s * c(u1)), cc); g.tri(vec2(ex + u0 * l, ey), vec2(ex + u1 * l, ey + s * c(u1)), vec2(ex + u1 * l, ey), cc); } } }
                if mo > 0.45 { g.fx_mat(ex + (t * 0.6).sin() * 9.0, ey, 20.0, rgb(0xffb52e)); } g.fx_pillar(cx, ey + 24.0, y + h, 54.0, Color::new(1.0, 0.80, 0.42, 0.20), Color::new(1.0, 0.94, 0.80, 1.0)); g.fx_circle(cx, y + h - 16.0, 84.0, 0.20, Color::new(1.0, 0.86, 0.5, 0.85)); ta(20.0, cx, y + h - 38.0, 1.0);
            }
        }
        g.nen_truoc(x, y, w, h, t, bg, d, r);
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn du_mo_ta() { for l in crate::bando::LAU.iter() { for n in l.it { assert!(!mo_ta(n).is_empty(), "thiếu lời giới thiệu {}", n); } } }
    #[test]
    fn ban_luu_cu_thay_co_gi_moi() { let mut v = serde_json::to_value(State::default()).unwrap(); v.as_object_mut().unwrap().remove("bv"); let s: State = serde_json::from_value(v).unwrap(); assert!(s.bv.is_empty()); assert_eq!(State::default().bv, APP_VERSION); }
    #[test]
    fn dung_lich_su() { let l = lich_su(); assert!(l.len() > 5); assert_eq!(l[0].0, env!("CARGO_PKG_VERSION"), "ci/lich_su.txt chưa có mục cho bản này"); assert_eq!(l[0].2.trim(), include_str!("../ci/notes.txt").trim(), "ci/notes.txt phải trùng mục đầu của ci/lich_su.txt"); }
}
