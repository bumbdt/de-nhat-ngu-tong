// Ghi bản lưu cho chắc và giữ vài mốc gần đây để quay lại. Ý tưởng giữ nhiều bản và báo khi lưu lỗi liên tiếp học từ ProfileStore (Roblox), cách làm là của game này.
// Tệp mốc nằm cạnh save2.json: moc_<phút>.json, phút tính từ 1970. Trong một giờ đổ lại giữ mỗi 10 phút, trong tám giờ giữ mỗi giờ, trong ba ngày giữ mỗi ngày một bản.
use super::*;
use crate::da::K;
use crate::ui_eg::*;
use egui_macroquad::egui as eg;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

const NHIP: i64 = 10;
/// số lần ghi hỏng liền nhau, ghi được một lần là về 0
static HONG: AtomicU32 = AtomicU32::new(0);
pub fn hong() -> u32 { HONG.load(Relaxed) }

/// ghi ra tệp tạm, ép xuống bộ nhớ máy rồi mới đổi tên: mất điện lúc nào cũng còn nguyên bản cũ hoặc bản mới
pub fn ghi(p: &Path, j: &str) -> std::io::Result<()> {
    let r = (|| { use std::io::Write; if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); } let tmp = p.with_extension("tmp"); { let mut f = std::fs::File::create(&tmp)?; f.write_all(j.as_bytes())?; f.sync_all()?; } std::fs::rename(&tmp, p)?;
        #[cfg(unix)] if let Some(d) = p.parent() { if let Ok(d) = std::fs::File::open(if d.as_os_str().is_empty() { Path::new(".") } else { d }) { let _ = d.sync_all(); } } Ok(()) })();
    if r.is_ok() { HONG.store(0, Relaxed) } else { HONG.fetch_add(1, Relaxed); } r
}
fn thu_muc(p: &Path) -> PathBuf { p.parent().filter(|d| !d.as_os_str().is_empty()).map_or_else(|| PathBuf::from("."), |d| d.to_path_buf()) }
fn tep(p: &Path, phut: i64) -> PathBuf { thu_muc(p).join(format!("moc_{}.json", phut)) }
/// các mốc đang có, mới nhất trước
pub fn cac_moc(p: &Path) -> Vec<i64> {
    let mut l: Vec<i64> = std::fs::read_dir(thu_muc(p)).map(|d| d.flatten().filter_map(|e| e.file_name().to_str()?.strip_prefix("moc_")?.strip_suffix(".json")?.parse().ok()).collect()).unwrap_or_default(); l.sort_unstable_by(|a, b| b.cmp(a)); l
}
/// mốc nào thừa thì bỏ: mỗi khoảng chỉ giữ bản cũ nhất, để lúc nào cũng có bản đủ xa
pub fn thua(l: &[i64], nay: i64) -> Vec<i64> {
    let mut o = vec![]; let mut co = std::collections::BTreeSet::new(); let mut l = l.to_vec(); l.sort_unstable();
    for m in l { let q = nay - m; let k = if q < -60 || q >= 3 * 1440 { None } else if q < 60 { Some((0, m.div_euclid(NHIP))) } else if q < 480 { Some((1, m.div_euclid(60))) } else { Some((2, (m + 420).div_euclid(1440))) }; match k { Some(k) if co.insert(k) => {} _ => o.push(m) } } o
}
/// gọi sau mỗi lần lưu xong, ở luồng ghi tệp: đủ 10 phút thì cất thêm một mốc
pub fn cat(p: &Path, j: &str, nay: i64) { let l = cac_moc(p); if l.first().map_or(false, |&m| m <= nay && nay - m < NHIP) { return; } if ghi(&tep(p, nay), j).is_ok() { let mut l = l; l.push(nay); for m in thua(&l, nay) { if m != nay { let _ = std::fs::remove_file(tep(p, m)); } } } }
/// bản lưu chính hỏng: tìm trong các mốc và bản dự phòng bản mới nhất còn đọc được
pub fn cuu(p: &Path, bak: &Path) -> Option<State> {
    let mut l: Vec<PathBuf> = cac_moc(p).into_iter().take(4).map(|m| tep(p, m)).collect(); l.push(bak.to_path_buf());
    l.iter().filter_map(|q| serde_json::from_str::<State>(&std::fs::read_to_string(q).ok()?).ok()).max_by(|a, b| a.t.total_cmp(&b.t))
}
fn cach(phut: i64) -> String { if phut < 60 { format!("{} phút trước", phut.max(1)) } else if phut < 1440 { format!("{} giờ trước", phut / 60) } else { format!("{} ngày trước", phut / 1440) } }

#[derive(Default)]
struct Kho { luc: i64, l: Vec<(i64, usize, f64, u32)> }
thread_local! { static KHO: std::cell::RefCell<Kho> = std::cell::RefCell::new(Kho::default()); }
impl App {
    /// danh sách mốc ở trang Sao lưu: chạm Xem rồi bấm khôi phục như một bản sao lưu thường
    pub fn e_moc(&mut self, ui: &mut eg::Ui) {
        let nay = (now_ms() / 60000.0) as i64; let p = State::save_path();
        let l = KHO.with(|k| { let mut k = k.borrow_mut(); let luc = (now_ms() / 10000.0) as i64; if k.luc != luc { k.luc = luc; k.l = cac_moc(&p).into_iter().filter_map(|m| { let s: State = serde_json::from_str(&std::fs::read_to_string(tep(&p, m)).ok()?).ok()?; Some((m, s.fish.len(), s.xu, s.lv as u32)) }).collect(); } k.l.clone() });
        h2(ui, "Quay lại mốc trước"); note(ui, "Game tự giữ vài bản trong ba ngày gần đây, phòng khi bấm nhầm hoặc gặp lỗi."); if l.is_empty() { note(ui, "Chưa có mốc nào, chơi thêm 10 phút là có."); }
        let mut chon = None; for (m, n, xu, lv) in l { if row_i(ui, "f_saoluu", &cach(nay - m), &format!("Tông cấp {}, {} con cá, {} hạ thạch", lv, n, fmt_num(xu)), "Xem", true) { chon = Some(m); } }
        if let Some(m) = chon { self.lu = Some(match std::fs::read_to_string(tep(&p, m)).ok().and_then(|j| serde_json::from_str::<State>(&j).ok()) { Some(mut s) => { s.fixup(); let c = s.export_code(); Ok((c, s.fish.len(), s.xu)) } None => Err("Mốc này không đọc được.".into()) }); self.say("Xem ở phần Khôi phục phía trên, rồi bấm thay bể nếu đúng bản bạn cần."); }
        let _ = K::Xanh;
    }
    /// lưu hỏng thì nói ngay cho người chơi, nhắc lại mỗi phút cho tới khi lưu được
    pub fn bao_hong(&mut self) { if hong() < 2 { self.hong_t = 0.0; return; } self.hong_t -= 5.0; if self.hong_t <= 0.0 { self.hong_t = 60.0; sfx("bad"); self.say("Game chưa lưu được! Máy có thể đã đầy bộ nhớ, bạn dọn bớt rồi chơi tiếp nhé."); self.toast.1 = 8.0; } }
}

#[cfg(test)]
mod thu {
    use super::*;
    fn cho(t: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("ngu_moc_{}_{}", t, std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d.join("save2.json") }
    #[test]
    fn giu_moc_du_xa() { // chơi liền bốn ngày, lưu mỗi phút: số mốc có hạn, luôn có bản trong 20 phút, bản vài giờ và bản hôm trước
        let mut l: Vec<i64> = vec![]; for t in 30_000_000..30_000_000 + 4 * 1440 { if l.iter().max().map_or(true, |m| t - m >= NHIP) { l.push(t); let b = thua(&l, t); l.retain(|m| !b.contains(m) || *m == t); } assert!(l.len() <= 20, "{}", l.len()); let q = |a: i64, b: i64| l.iter().any(|m| (a..=b).contains(&(t - m))); let d = t - 30_000_000; assert!(q(0, 20)); if d > 300 { assert!(q(100, 300), "{} {:?}", d, l.iter().map(|m| t - m).collect::<Vec<_>>()); } if d > 3000 { assert!(q(900, 2900)); } }
    }
    #[test]
    fn cuu_ban_moi_nhat() { // bản chính hỏng: lấy mốc mới nhất đọc được, mốc hỏng thì bỏ qua
        let p = cho("cuu"); let bak = p.with_extension("bak.json"); let luu = |q: &Path, xu: f64, t: f64| { let mut s = State::default(); s.xu = xu; s.t = t; ghi(q, &serde_json::to_string(&s).unwrap()).unwrap(); };
        luu(&bak, 1.0, 100.0); luu(&tep(&p, 50), 2.0, 200.0); std::fs::write(tep(&p, 60), "{hỏng").unwrap(); assert_eq!(cuu(&p, &bak).unwrap().xu, 2.0); luu(&bak, 3.0, 300.0); assert_eq!(cuu(&p, &bak).unwrap().xu, 3.0); let _ = std::fs::remove_dir_all(p.parent().unwrap());
    }
    #[test]
    fn ghi_hong_thi_dem() { let p = cho("hong"); std::fs::write(p.parent().unwrap().join("tep"), "x").unwrap(); let sai = p.parent().unwrap().join("tep").join("a.json"); let a = hong(); assert!(ghi(&sai, "1").is_err()); assert!(hong() > a); assert!(ghi(&p, "1").is_ok()); assert_eq!(hong(), 0); cat(&p, "1", 100); cat(&p, "1", 105); cat(&p, "1", 111); assert_eq!(cac_moc(&p), vec![111, 100]); let _ = std::fs::remove_dir_all(p.parent().unwrap()); }
}
