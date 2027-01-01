// Sao lưu ra tệp: mỗi ngày một lần game tự cất bể cá vào thư mục Tải xuống của máy (gỡ game thì tệp vẫn còn), gửi tệp sang ứng dụng khác, khôi phục từ tệp hoặc từ mã đã chép.
// Ghi và chọn tệp nằm ở phần Java (java/updater_inject.java). Trên máy tính thì dùng thư mục sao_luu để chạy thử.
use super::*;
use crate::da::K;
use crate::platform as may;
use crate::tro::hai_nut;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use eg::RichText;

/// đang chờ việc gì: tự ghi, ghi khi bấm nút, ghi để gửi đi, ghi trước khi khôi phục, chờ chọn tệp
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Sl { #[default] Khong, Tu, Tay, Gui, Truoc, Chon }
/// số ngày theo giờ Việt Nam; ngày 0 là thứ năm
fn so_ngay() -> i64 { ((now_ms() / 1000.0) as i64 + 7 * 3600).div_euclid(86400) }
/// bảy tệp xoay vòng theo thứ trong tuần, nên lúc nào cũng còn bản của mấy hôm trước
fn ten_tep(ngay: i64) -> String { format!("Ngu-Tong-sao-luu-{}.txt", ["thu-2", "thu-3", "thu-4", "thu-5", "thu-6", "thu-7", "chu-nhat"][(ngay + 3).rem_euclid(7) as usize]) }

impl App {
    fn sl_ghi(&mut self, v: Sl) { if v != Sl::Truoc { self.st.save(); } let ten = if v == Sl::Truoc { "Ngu-Tong-truoc-khi-khoi-phuc.txt".into() } else { ten_tep(so_ngay()) }; let ma = self.st.export_code(); may::luu_tep(&ten, &ma, v == Sl::Gui); self.sl = v; }
    /// mỗi khung hình: nhận kết quả của việc đang chờ, sang ngày mới thì tự ghi
    pub fn sl_buoc(&mut self) {
        let hom = so_ngay();
        match self.sl {
            Sl::Khong => { if self.st.slt == 0 && self.st.slng != hom && self.t > 25.0 && self.panel == Panel::None && self.man.is_none() && self.kp.is_none() && self.no.is_none() && !cfg!(test) { self.st.slng = hom; self.sl_ghi(Sl::Tu); } }
            Sl::Chon => match may::chon_state() {
                0 | 1 => {}
                2 => { self.sl = Sl::Khong; let c = may::chon_text(); self.lu = Some(match State::import_code(&c) { Ok(s) => Ok((c, s.fish.len(), s.xu)), Err(e) => Err(e) }); }
                k => { self.sl = Sl::Khong; if k == 4 { self.lu = Some(Err("Không mở được tệp này.".into())); } }
            },
            v => match may::luu_state() {
                0 | 1 => {}
                2 => { let dau = self.st.slok == 0; self.sl = Sl::Khong; if v == Sl::Truoc { return; } self.st.slok = hom; self.st.slng = hom; self.st.save(); nhatky::tin("Đã sao lưu ra tệp"); if v == Sl::Tay || v == Sl::Tu && dau { self.say("Đã cất bản sao lưu vào Tải xuống, thư mục DeNhatNguTong."); } }
                k => { self.sl = Sl::Khong; nhatky::canh(format!("Không sao lưu ra tệp được ({})", k)); if matches!(v, Sl::Tay | Sl::Gui) { self.say(if k == 4 { "Máy này không ghi tệp được, bạn dùng Chép mã nhé." } else { "Không ghi được tệp, bạn dùng Chép mã nhé." }); } }
            },
        }
    }
    /// phần sao lưu và khôi phục của trang Sao lưu, mã quà
    pub fn e_sao_luu(&mut self, ui: &mut eg::Ui) {
        let ban = !matches!(self.sl, Sl::Khong | Sl::Chon); let luc = match so_ngay() - self.st.slok { _ if self.st.slok == 0 => "Chưa sao lưu lần nào".to_string(), 0 => "Đã sao lưu hôm nay".into(), 1 => "Lần gần nhất là hôm qua".into(), n => format!("Lần gần nhất cách đây {} ngày", n) };
        h2(ui, "Tự sao lưu"); if row_i(ui, "f_saoluu", &luc, "Mỗi ngày một lần, game cất bể cá vào Tải xuống, thư mục DeNhatNguTong. Gỡ game thì tệp vẫn còn.", if self.st.slt == 0 { "Đang bật" } else { "Đang tắt" }, true) { self.st.slt ^= 1; self.st.save(); }
        match hai_nut(ui, ("Sao lưu ngay", K::Vang, !ban), ("Gửi đi nơi khác", K::Xanh, !ban)) { Some(0) => self.sl_ghi(Sl::Tay), Some(1) => self.sl_ghi(Sl::Gui), _ => {} }
        note(ui, "Gửi sang Zalo, Gmail hay Google Drive thì mất máy vẫn lấy lại được bể cá.");
        h2(ui, "Khôi phục"); note(ui, "Chọn tệp đã sao lưu, hoặc chép mã ở máy cũ hay bản web rồi bấm Đọc mã. Khôi phục sẽ thay toàn bộ bể hiện tại.");
        if self.lu_t > 0.0 { self.lu_t -= get_frame_time(); if self.lu_t <= 0.0 { let c = may::paste(); self.lu = Some(match State::import_code(&c) { Ok(s) => Ok((c, s.fish.len(), s.xu)), Err(e) => Err(e) }); } }
        match hai_nut(ui, ("Chọn tệp", K::Xanh, self.sl != Sl::Chon || self.t - self.sl_t > 2.0), (if self.lu_t > 0.0 { "Đang đọc..." } else { "Đọc mã đã chép" }, K::Xanh, self.lu_t <= 0.0)) { Some(0) => { may::chon_tep(); self.sl = Sl::Chon; self.sl_t = self.t; self.lu = None; } Some(1) => { let _ = may::paste(); self.lu_t = 0.4; self.lu = None; } _ => {} }
        match self.lu.clone() {
            Some(Ok((c, n, xu))) => {
                ui.label(RichText::new(format!("Đọc được: {} con cá, {} hạ thạch.", n, fmt_num(xu))).color(C_GREEN)); let cf = self.sell_confirm.as_ref().map_or(false, |(k, _)| k == "luu");
                if wide(ui, if cf { "Bấm lần nữa để thay bể hiện tại" } else { "Khôi phục, thay bể hiện tại" }, true, cf) {
                    if cf { if let Ok(mut s) = State::import_code(&c) { self.sl_ghi(Sl::Truoc); (s.slng, s.slok, s.slt) = (self.st.slng, self.st.slok, self.st.slt); self.st = s; self.st.save(); self.lu = None; self.sell_confirm = None; self.cur = "chinh".into(); self.food.clear(); self.play = None; self.panel = Panel::None; self.say("Đã khôi phục bể cá."); } }
                    else { self.sell_confirm = Some(("luu".into(), 5.0)); }
                }
            }
            Some(Err(e)) => { ui.label(RichText::new(e).color(C_RED)); }
            None => {}
        }
        self.e_moc(ui);
        h2(ui, "Mã sao lưu"); note(ui, "Mã chứa toàn bộ tiến trình, dùng để chuyển sang máy khác hoặc bản web.");
        if wide(ui, "Chép mã sao lưu", true, false) { self.st.save(); let c = self.st.export_code(); may::copy(&c); self.say(format!("Đã chép mã ({} ký tự). Dán vào nơi an toàn nhé.", c.len())); }
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    #[test]
    fn ten_theo_thu() { // 25/12/2026 là thứ sáu; bảy ngày liền bảy tên khác nhau rồi quay lại
        assert_eq!(ten_tep(20812), "Ngu-Tong-sao-luu-thu-6.txt"); let v: std::collections::BTreeSet<String> = (20812..20819).map(ten_tep).collect(); assert_eq!(v.len(), 7); assert_eq!(ten_tep(20812), ten_tep(20819)); assert!(v.iter().all(|t| t.is_ascii()));
    }
    #[test]
    fn tep_doc_lai() { // nội dung tệp là mã sao lưu: đọc lại đúng, thừa xuống dòng ở đầu và cuối vẫn đọc được
        let mut s = State::default(); s.xu = 12345.0; s.fish.push(Fish::new("koi")); let c = s.export_code(); let t = State::import_code(&format!("\n{}\n", c)).ok().unwrap(); assert_eq!((t.xu, t.fish.len()), (12345.0, s.fish.len()));
    }
}
