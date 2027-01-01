// Sao lưu mã, mã quà và các tính năng mở rộng sau 1.1
use crate::data::*;
use crate::game::*;

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
pub fn b64e(d: &[u8]) -> String {
    let mut o = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { if i <= c.len() { o.push(B64[(n >> (18 - 6 * i) & 63) as usize] as char); } else { o.push('='); } }
    }
    o
}
pub fn b64d(s: &str) -> Option<Vec<u8>> {
    let mut o = vec![]; let (mut buf, mut bits) = (0u32, 0);
    for ch in s.bytes() {
        if ch == b'=' || ch.is_ascii_whitespace() { continue; }
        let v = match ch { b'A'..=b'Z' => ch - b'A', b'a'..=b'z' => ch - b'a' + 26, b'0'..=b'9' => ch - b'0' + 52, b'+' | b'-' => 62, b'/' | b'_' => 63, _ => return None } as u32;
        buf = buf << 6 | v; bits += 6;
        if bits >= 8 { bits -= 8; o.push((buf >> bits & 255) as u8); }
    }
    Some(o)
}
/// mã bật quyền quản trị cho chủ game
pub const ADM_CODE: &str = "1111";
pub const GIFT: [(&str, f64); 1] = [("TUTIEN999", 999.0)];

impl State {
    pub fn export_code(&self) -> String { format!("{}.r", b64e(serde_json::to_string(self).unwrap_or_default().as_bytes())) }
    /// đọc mã sao lưu (của bản web hoặc bản APK)
    pub fn import_code(code: &str) -> Result<State, String> {
        let c0 = code.trim().split('.').next().unwrap_or("");
        let raw = b64d(c0).ok_or("Mã không đúng: có ký tự lạ.")?;
        let t = String::from_utf8(raw).map_err(|_| "Mã không đúng: hỏng dữ liệu.".to_string())?;
        if t.contains('<') || t.contains('>') { return Err("Mã không đúng.".into()); }
        let mut v: serde_json::Value = serde_json::from_str(&t).map_err(|_| "Mã không đúng: không đọc được.".to_string())?;
        let fl = v["fish"].as_array().ok_or("Mã không có đàn cá.")?;
        if fl.is_empty() || fl.iter().any(|f| sp(vs(&f["k"])).is_null()) { return Err("Mã có loài cá lạ, không khôi phục được.".into()); }
        strip_null(&mut v);
        // trường nào sai kiểu thì bỏ trường đó (dùng mặc định) rồi đọc lại
        let mut s: State = loop {
            match serde_path_to_error::deserialize::<_, State>(v.clone()) {
                Ok(s) => break s,
                Err(e) => {
                    let path = e.path().to_string();
                    if !drop_path(&mut v, &path) || path == "." { return Err(format!("Mã không đọc được: {}", e.inner())); }
                }
            }
        };
        s.fixup();
        Ok(s)
    }
    pub fn gift(&mut self, code: &str) -> String {
        let c: String = code.trim().to_uppercase().split_whitespace().collect();
        if c == ADM_CODE { self.adm = 1; return "Đã bật quyền quản trị. Vào Tông môn, mục Sao lưu, mã quà để dùng công cụ quản trị.".into(); }
        match GIFT.iter().find(|g| g.0 == c) {
            None => "Mã không đúng.".into(),
            Some(_) if self.gc.contains_key(&c) => "Bể này đã nhận mã này rồi.".into(),
            Some(g) => { self.gc.insert(c, 1); self.ngoc += g.1; format!("Nhận được {} ngọc!", g.1) }
        }
    }
}

/// bỏ các trường null (bản web hay để null), để dùng giá trị mặc định
fn strip_null(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(m) => { m.retain(|_, x| !x.is_null()); for x in m.values_mut() { strip_null(x); } }
        serde_json::Value::Array(a) => { for x in a.iter_mut() { strip_null(x); } }
        _ => {}
    }
}

/// xóa một trường theo đường dẫn kiểu "fish[2].eq.0.r"
fn drop_path(v: &mut serde_json::Value, path: &str) -> bool {
    let mut parts: Vec<String> = vec![];
    for seg in path.split('.') { let mut cur = seg.to_string(); while let Some(i) = cur.find('[') { let (a, b) = cur.split_at(i); if !a.is_empty() { parts.push(a.to_string()); } let j = b.find(']').unwrap_or(b.len()); parts.push(format!("#{}", &b[1..j])); cur = b[(j + 1).min(b.len())..].to_string(); } if !cur.is_empty() { parts.push(cur); } }
    if parts.is_empty() { return false; }
    let last = parts.pop().unwrap(); let mut cur = v;
    for p in &parts { cur = match p.strip_prefix('#') { Some(i) => match cur.get_mut(i.parse::<usize>().unwrap_or(usize::MAX)) { Some(x) => x, None => return false }, None => match cur.get_mut(p.as_str()) { Some(x) => x, None => return false } }; }
    match last.strip_prefix('#') {
        Some(i) => if let Some(a) = cur.as_array_mut() { let i: usize = i.parse().unwrap_or(usize::MAX); if i < a.len() { a.remove(i); return true; } false } else { false },
        None => cur.as_object_mut().map_or(false, |m| m.remove(&last).is_some()),
    }
}

// ================= thỉnh cầu, nghiên cứu, đèn thần, thám hiểm, trợ thủ, nền bể, thủy quái =================
use crate::fish::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
pub struct Order { pub k: String, pub r: usize, pub x: f64, pub n: f64, pub t: f64 }
pub const RS: [(&str, &str, &str); 4] = [("qc", "Danh tiếng", "Lễ tạ khi tiễn đệ tử xuống núi +10% mỗi bậc"), ("dd", "Địa chất", "Đào khoáng nhanh hơn 8% mỗi bậc"), ("mt", "Hộ kiếp", "Tỉ lệ vượt thiên kiếp +2% mỗi bậc"), ("dt", "Di truyền", "Kết đạo lữ dễ ra cá hiếm hơn")];
pub const RC5: [f64; 5] = [300.0, 900.0, 2500.0, 7000.0, 18000.0];
pub const LAMP: [f64; 7] = [40.0, 32.0, 17.0, 7.0, 3.0, 0.9, 0.1];
pub const XA: [(&str, f64, f64, f64); 3] = [("Rạn san hô", 5.0, 100.0, 1.0), ("Xác tàu cổ", 20.0, 450.0, 3.0), ("Vực thẳm", 60.0, 1500.0, 8.0)];
/// trợ thủ: tên, việc, giá hạ thạch, giá ngọc (Tôm Vệ Sinh bỏ vì bể không cần dọn)
pub const PT: [(&str, &str, &str, f64, f64); 4] = [("oc", "Ốc Thợ Mỏ", "Thêm một suất đào khoáng", 800.0, 0.0), ("rua", "Rùa Y Sĩ", "Cứ 40 giây chữa cá bệnh hoặc cho con đói nhất ăn", 3000.0, 0.0), ("muc", "Mực Hộ Vệ", "Tự đánh thủy quái xâm nhập", 0.0, 20.0), ("cua", "Cua Thợ Ngọc", "Cứ 10 phút chơi đào được 1 ngọc", 0.0, 30.0)];
/// nền bể: tên, giá ngọc, nước trên, nước dưới, núi 1, núi 2, cát 1, cát 2
pub const BG: [(&str, &str, f64, [&str; 6]); 5] = [
    ("", "Bích Hải", 0.0, ["#123f47", "#06222a", "#1d5a5f", "#0f3a40", "#5a5238", "#2e2a1d"]),
    ("hoang", "Hoàng hôn", 8.0, ["#6f4450", "#1d1826", "#8a5a58", "#45303f", "#9a7a5a", "#2e221f"]),
    ("rung", "Cổ lâm", 8.0, ["#33583f", "#0e211b", "#4b7350", "#22422f", "#7d7a50", "#23241a"]),
    ("dem", "Dạ nguyệt", 15.0, ["#121f40", "#050915", "#1d3157", "#0d1830", "#5a6274", "#14161f"]),
    ("tien", "Tiên cảnh", 25.0, ["#6f6f9c", "#272a4a", "#9290b8", "#51517f", "#a39ba8", "#34313f"]),
];
pub fn bg_pal(k: &str) -> [&'static str; 6] { BG.iter().find(|b| b.0 == k).map_or(BG[0].3, |b| b.3) }

/// cá đang đi xa (lịch luyện, thám hiểm)
pub fn away(f: &Fish) -> bool { f.tk == "map" || f.tk == "xa" }

impl State {
    pub fn rs(&self, k: &str) -> u32 { self.rs.get(k).copied().unwrap_or(0) }
    pub fn research(&mut self, k: &str) -> bool { let l = self.rs(k) as usize; if l >= 5 || self.xu < RC5[l] { return false; } self.xu -= RC5[l]; self.rs.insert(k.into(), l as u32 + 1); true }
    fn new_order(&self) -> Order {
        let mt = self.max_tier();
        let ks: Vec<&str> = sp_keys().into_iter().filter(|k| { let s = vs(&sp(k)["src"]); crate::extras::spt(k) <= mt && s != "sk" && s != "mu" && (s != "cau" || (0..7).any(|n| self.alb.contains_key(&format!("{}{}", k, n)))) }).collect();
        let k = if ks.is_empty() { "bay" } else { any(&ks) };
        let q = r(); let rr = if q < 0.68 { 0 } else if q < 0.93 { 1 } else { 2 };
        Order { k: k.into(), r: rr, x: (vf(&sp(k)["c"]) * wm(rr) * 1.7 * 1.6 / 10.0).round() * 10.0, n: (rr * 2 + 1) as f64, t: 0.0 }
    }
    pub fn fill_orders(&mut self) { while self.od.len() < 3 { let o = self.new_order(); self.od.push(o); } for i in 0..self.od.len() { if self.od[i].t > 0.0 && self.od[i].t <= now_ms() { self.od[i] = self.new_order(); } } }
    pub fn od_match(&self, i: usize) -> Option<usize> {
        let o = &self.od[i]; if o.t > now_ms() { return None; }
        (0..self.fish.len()).filter(|&j| { let f = &self.fish[j]; f.k == o.k && f.rk() >= o.r && f.stage() > 1 && f.ill.is_empty() && !away(f) }).min_by(|a, b| self.fish[*a].worth().partial_cmp(&self.fish[*b].worth()).unwrap())
    }
    /// công cụ quản trị: thêm tài nguyên, thêm linh noãn, tăng cấp, làm mới nhiệm vụ ngày
    pub fn adm_do(&mut self, k: &str) -> String {
        match k {
            "tien" => { self.xu += 1e6; self.ngoc += 1000.0; if self.lt.len() < 4 { self.lt.resize(4, 0.0); } for g in 1..4 { self.lt[g] += 1e4; } for k in ["thao", "khoang", "yd", "hon"] { for t in 0..=self.max_tier() { self.put(k, t, 200); } } self.ti += 100.0; "Thêm 1 triệu hạ thạch, 1000 ngọc, 10 nghìn linh thạch mỗi giới, 200 nguyên liệu mỗi loại, 100 Thiên Ti.".into() }
            "skin" => { for s in crate::skin::SY.iter() { self.sy.entry(s.k.into()).or_insert(0); } format!("Đã mở đủ {} skin, vào Đệ tử, Trang bị, Skin để mặc.", crate::skin::SY.len()) }
            "do" => { let b = 1 + (self.st.get("adm_bo").copied().unwrap_or(0.0) as u8 % 8); self.st_add("adm_bo", 1.0); for i in 0..6 { let mut e = crate::bo::moi(i, 6, 1.0, 0.0); e.b = b; self.bag.push(e); } format!("Thêm sáu món bộ {} Tiên phẩm vào túi. Bấm nữa để nhận bộ kế.", crate::bo::BO[b as usize].t) }
            "dq" => { let mut n = 0; for i in 0..6 { if !self.dq_co(i) { self.bag.push(crate::bo::chi_bao(i)); n += 1; } } if n == 0 { "Đã có đủ sáu chí bảo.".into() } else { format!("Thêm {} chí bảo độc bản vào túi.", n) } }
            "do15" => { let l = self.team_a(); for j in l { for e in self.fish[j].eq.values_mut() { e.p = 15; e.l = e.cap(); } } "Mọi món đội ra trận đang đeo lên +15 và cấp tối đa.".into() }
            "tinh" => { self.tinh += 1e5; for i in 0..6 { self.dq_them(i, 60); } "Thêm 100 nghìn tinh hoa và 60 mảnh mỗi chí bảo.".into() }
            "trung" => {
                if self.fish.len() < 2 { return "Cần ít nhất 2 đệ tử để tạo linh noãn.".into(); }
                for i in 0..3 { let mut e = crate::fish::kid(&self.fish[i % self.fish.len()], &self.fish[(i + 1) % self.fish.len()]); e.t = 0.0; self.eggs.push(e); }
                "Thêm 3 linh noãn, nở được ngay.".into()
            }
            "cap" => { for f in self.fish.iter_mut() { f.lv = (f.lv + 10).min(459); f.cg = f.cg.max(f.lv / 10).min(CG_MAX); } "Mọi đệ tử lên 10 cấp (cao nhất là cấp 459).".into() }
            "ngay" => { self.day.d.clear(); self.day.got = 0; self.new_day(); "Đã làm mới điểm danh và nhiệm vụ hôm nay.".into() }
            "tat" => { self.adm = 0; "Đã tắt quyền quản trị.".into() }
            _ => String::new(),
        }
    }
    /// tiễn một đệ tử xuống núi: trả đồ về túi, gỡ khỏi đội hình và thủy quân, nhận hạ thạch
    pub fn sell(&mut self, fi: usize) -> f64 {
        let v = self.fish[fi].worth();
        self.unequip(fi); let f = self.fish.remove(fi); self.team.retain(|x| *x != f.id); for q in self.qd.iter_mut() { if q.g == f.id { q.g.clear(); } }
        self.xu += v; self.st_add("sold", 1.0); v
    }
    pub fn deliver(&mut self, i: usize) -> Option<String> {
        let fi = self.od_match(i)?; if self.fish.len() < 2 { return None; }
        let o = self.od[i].clone(); let n = self.fish[fi].n.clone();
        self.unequip(fi); let f = self.fish.remove(fi); self.team.retain(|x| *x != f.id); for q in self.qd.iter_mut() { if q.g == f.id { q.g.clear(); } }
        let (v, g) = self.st_pay2(o.x); self.add_l(v, g); self.ngoc += o.n; self.st_add("don", 1.0);
        self.od[i] = Order { t: now_ms() + 60000.0, ..o };
        Some(format!("{} theo tông môn bạn đi, nhận {} {} và {} ngọc.", n, fmt_num(v), crate::economy::CU[g], o.n))
    }
    pub fn od_skip(&mut self, i: usize) { self.od[i].t = now_ms() + 120000.0; }
    pub fn xa_out(&self) -> usize { self.fish.iter().filter(|f| f.tk == "xa").count() }
    pub fn xa_send(&mut self, fi: usize, z: usize) -> bool {
        let f = &self.fish[fi];
        if self.xa_out() >= 3 || away(f) || f.stage() < 2 || !f.ill.is_empty() || f.hg < 25.0 || self.fish.len() - self.xa_out() < 2 { return false; }
        let id = f.id.clone(); self.team.retain(|x| *x != id);
        let f = &mut self.fish[fi]; f.home = State::home(f).to_string(); f.tk = "xa".into(); f.xa = z as u32; f.back = now_ms() + XA[z].1 * 60000.0; true
    }
    pub fn xa_back(&mut self, fi: usize) -> Option<String> {
        let f = &self.fish[fi]; if f.tk != "xa" || f.back > now_ms() { return None; }
        let x = XA[(f.xa as usize).min(2)]; let m = 1.0 + f.rk() as f64 * 0.4 + f.cg as f64 * 0.15;
        let (v, g) = self.st_pay2((x.2 * m).round()); self.add_l(v, g); let n = (x.3 * m).round(); self.ngoc += n;
        let mut t = format!("{} {} và {} ngọc", fmt_num(v), crate::economy::CU[g], n);
        if r() < 0.35 { let tt = self.max_tier(); self.med[tt] += 1; t += &format!(", 1 {}", vs(&crate::data::t("MED")[tt][0])); }
        let h = self.fish[fi].home.clone(); let to = if !h.is_empty() && self.place_ok(&h) { h } else { self.place().unwrap_or("chinh").to_string() };
        let f = &mut self.fish[fi]; f.tk = to; f.hg = f.hg.min(40.0); f.tm += 5.0; self.st_add("xa", 1.0);
        Some(format!("{} mang về {}", self.fish[fi].n, t))
    }
    pub fn buy_pet(&mut self, k: &str) -> bool {
        let Some(p) = PT.iter().find(|p| p.0 == k) else { return false };
        if self.pets.contains_key(k) || self.xu < p.3 || self.ngoc < p.4 { return false; }
        self.xu -= p.3; self.ngoc -= p.4; self.pets.insert(k.into(), 1); true
    }
    pub fn pet(&self, k: &str) -> bool { self.pets.contains_key(k) }
    pub fn set_bg(&mut self, k: &str) -> bool {
        let Some(b) = BG.iter().find(|b| b.0 == k) else { return false };
        if !k.is_empty() && !self.bgs.contains_key(k) { if self.ngoc < b.2 { return false; } self.ngoc -= b.2; self.bgs.insert(k.into(), 1); }
        self.bg = k.into(); true
    }
    /// đánh bại thủy quái
    pub fn mon_kill(&mut self, tk: &str) -> String {
        self.st_add("kill", 1.0); let t = self.max_tier(); self.put("yd", t, 2);
        for f in self.fish.iter_mut() { if !away(f) && State::home(f) == tk { let v = need_x(f.lv) * 0.03; State::add_exp(f, v); } }
        let (v, g) = self.st_pay2(40.0 + self.lv as f64 * 6.0); self.add_l(v, g); self.ngoc += 2.0;
        let vk = if r() < 0.35 { format!(", {}", self.vk_roi(t)) } else { String::new() };
        format!("Đuổi được thủy quái, thưởng {} {}, 2 ngọc, 2 yêu đan{}", fmt_num(v), crate::economy::CU[g], vk)
    }
}
