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
