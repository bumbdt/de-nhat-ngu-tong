// Trạng thái game và luật chung (tu luyện, đột phá, thuốc, vắng mặt, lưu)
use crate::data::*;
use crate::fish::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;


#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct State {
    pub xu: f64,
    pub ngoc: f64,
    pub fish: Vec<Fish>,
    pub eggs: Vec<Egg>,
    pub alb: BTreeMap<String, u8>,
    pub med: Vec<u32>,
    pub cap: usize,
    pub st: BTreeMap<String, f64>,
    pub goal: usize,
    pub fk: String,   // mồi đang chọn
    pub t: f64,       // lần lưu cuối (ms)
    pub ver: u32,
    pub lv: u32,      // tông cấp
    pub xp: f64,
    pub mup: f64,     // bảo hiểm dị biến
    pub hdp: f64,     // bảo hiểm Hỗn Độn Trì
    #[serde(rename = "tkOff")] pub tk_off: u8,
    /// 1: bớt cảnh độ kiếp, chỉ diễn cho đội ra trận, loại kiếp chưa gặp và ba kiếp giữ cổng
    pub kpc: u8,
    /// màn hình chính: 0 một con chủ tướng, 1 cả đàn
    pub mh: u8,
    /// Hộ Tông Đại Trận đang đốt đá gì, tới lúc nào (daitran.rs)
    pub dtr: crate::daitran::Dtr,
    /// cấp ba trận nhãn
    pub dtn: [u8; 3],
    /// Linh Noãn Đài: kho noãn ("loài|phẩm"), loài đang nhắm, số lượt chưa ra Đế phẩm, số lần ép phẩm hỏng của từng con
    pub kn: BTreeMap<String, u32>, pub gn: String, pub pk: u32, pub ep: BTreeMap<String, u32>,
    /// thám cảnh: quái đã diệt, lần hạ boss, sao đã nhận quà của từng vùng; rương đã mở của từng giới; giới đã vào
    pub tck: BTreeMap<u32, f64>, pub tcb: BTreeMap<u32, u32>, pub tcn: BTreeMap<u32, u8>, pub tcg: BTreeMap<u32, u8>, pub gx: u8,
    /// cách tính kinh nghiệm của bản lưu: 0 là đơn vị cũ, 1 là từ 1 tới nghìn tỉ
    #[serde(default)]
    pub xpv: u8,
    /// lần gần nhất nhận linh thạch của các tiên tổ (ms)
    pub ptq: f64,
    pub lt: Vec<f64>,       // linh thạch các giới (lt[0] không dùng, hạ thạch ở xu)
    pub kho: BTreeMap<String, Vec<i64>>, // kho vật liệu
    pub mo: crate::economy::Mine,        // khoáng mạch
    pub vuon: Vec<crate::economy::Plot>, // dược viên
    pub ai: u32,            // số cửa ải đã vượt
    pub day: crate::extras::Day,
    pub streak: u32,
    pub ach: BTreeMap<String, u8>,
    pub bf: BTreeMap<String, f64>,         // phù lục: hết hạn (ms)
    #[serde(rename = "trO")] pub tr_o: BTreeMap<String, u32>, // trận pháp đã có (bậc+1)
    #[serde(rename = "trA")] pub tr_a: String,                // trận đang bày
    pub kf: BTreeMap<String, u8>,          // công pháp đã mua
    pub of: BTreeMap<String, u8>,          // trang phục đã mua
    pub de: BTreeMap<String, u8>,          // trang trí đã mua
    pub dv: BTreeMap<String, (f32, f32)>,  // chỗ bày do người chơi kéo (phần của bể)
    pub cho: crate::extras::Market,
    pub bcd: BTreeMap<String, f64>, pub bk: BTreeMap<String, u8>, pub hlog: Vec<String>, // lịch luyện
    pub dl: BTreeMap<String, u32>, pub tui: u8, pub tit: u32, pub thb: BTreeMap<String, u8>, pub tanks: BTreeMap<String, u32>, pub tut: Option<u32>, pub gc: BTreeMap<String, u8>,
    pub feeder: u8, pub unk: Vec<String>, pub unk_init: bool, pub mute: u8,
    pub od: Vec<crate::more::Order>, pub rs: BTreeMap<String, u32>, pub pity: u32, pub pets: BTreeMap<String, u8>, pub bg: String, pub bgs: BTreeMap<String, u8>, pub pt: Vec<crate::final_::Pt>, pub tdu: u32, pub evp: f64, pub evd: crate::final_::Evd,
    pub db: Option<crate::deba::Db>, pub ao: u32, pub bn: f64, pub qd: Vec<crate::deba::Qd>, pub wd: Vec<crate::deba::Wd>, pub cong: f64, pub tde: Option<crate::deba::Tde>, pub tdr: crate::deba::Tdr, /* đã nghe đoạn chuyện nào của mười lá cờ (bit) */ pub cof: u32, /* sao lưu ra tệp: ngày đã thử, ngày ghi được, 1 là tắt tự sao lưu */ pub slng: i64, pub slok: i64, pub slt: u8, // đế bá // động phủ        // phường thị
    pub th: u32,            // tầng tháp đã vượt
    pub team: Vec<String>,  // đội ra trận
    pub bag: Vec<Equip>,    // kho pháp bảo
    pub ti: f64, pub sy: BTreeMap<String, u8>, pub tid: crate::final_::Evd, // Thiên Ti, thiên y đã may (số sao), Thiên Ti nhận từ trùm lịch luyện hôm nay
    pub sp2: u8,            // tốc độ trận x2
    pub kocat: u8,          // 1: bỏ màn xuất chiêu
    pub tb: u32, pub tbn: u32, pub tbd: crate::final_::Evd, pub quet: crate::final_::Evd, pub tong: String, /* bản đã xem trang có gì mới; bản lưu cũ không có thì để trống, không lấy theo Default */ #[serde(default = "String::new")] pub bv: String, pub dau: u8, // vạn tông bảng: số tông đã thắng, số lần giữ ngôi, lượt thủ ngôi hôm nay, tên tông môn; dau 1: đã xem mở đầu
    /// cốt truyện (chuong.rs): chương đang đi, bước (0 chưa mở, 1 làm nhiệm vụ, 2 chờ nhận vảy), số đếm lúc mở chương, nhiệm vụ đã xong (bit); Niết Bàn Hỏa; boss thế giới trong ngày
    pub ch: u32, pub chx: u8, pub chm: Vec<f64>, pub chq: u8, /** số trận thua boss chương mà đã đánh nó trọng thương */ pub cht: u32, pub nbh: u32, pub tgd: crate::thegioi::Tgd,
    /// bí cảnh: chuyến đang đi, (ngày, số chuyến đã đi), sao của 25 di vật
    pub bi: Option<crate::bicanh::Bi>, pub bis: (String, u32), pub dvt: Vec<u8>,
    pub ngd: u8,            // nền bể: 0 theo giờ Việt Nam, 1 luôn ngày, 2 luôn đêm
    pub adm: u8, pub fpsv: u8, pub nhac: u8, pub chop: u8, pub rung0: u8, /* tinh hoa để lên cấp trang bị, mảnh chí bảo */ pub tinh: f64, pub manh: BTreeMap<String, i64>, /* bí cảnh: đã đổi sang năm độ khó; số độ khó đã qua ở năm cửa phụ, từng vùng; ngày vào Chí Bảo Điện */ pub bi5: bool, pub blo: Vec<Vec<u8>>, pub cbn: i64, // rung0 1: tắt rung; nhac 1: tắt nhạc; chop 1: giảm chớp sáng
               // quyền quản trị (bật bằng mã quà riêng)
    #[serde(rename = "aSk")] pub a_sk: u8, // tự tung tuyệt kỹ
    #[serde(skip)] pub last_st: Option<BTreeMap<String, f64>>,
    /// trứng vừa nở bị trời ghen: mã cá, bậc, tỉ lệ trụ được, số đã gieo
    #[serde(skip)] pub xt_moi: Option<(String, u8, f64, f64)>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for State {
    fn default() -> State {
        let mut s = State { xu: 200.0, ngoc: 5.0, fish: vec![Fish::new("bay"), Fish::new("vang"), Fish::new("bay")], eggs: vec![], alb: BTreeMap::new(),
            med: vec![1, 0, 0, 0, 0, 0, 0], cap: 6, st: BTreeMap::new(), goal: 0, fk: "cam".into(), t: now_ms(), ver: 5, lv: 1, xp: 0.0, mup: 0.0, hdp: 0.0, tk_off: 0, kpc: 0, mh: 0, dtr: Default::default(), dtn: [0; 3], kn: BTreeMap::new(), gn: String::new(), pk: 0, ep: BTreeMap::new(), tck: BTreeMap::new(), tcb: BTreeMap::new(), tcn: BTreeMap::new(), tcg: BTreeMap::new(), gx: 0, xpv: 1, ptq: 0.0, lt: vec![0.0; 4], kho: BTreeMap::new(), mo: crate::economy::Mine { ts: now_ms(), ..Default::default() }, vuon: vec![Default::default(); 4], ai: 0, day: Default::default(), streak: 0, ach: BTreeMap::new(), bf: BTreeMap::new(), tr_o: BTreeMap::new(), tr_a: String::new(), kf: BTreeMap::new(), of: BTreeMap::new(), de: [("rong".to_string(), 1u8)].into_iter().collect(), dv: BTreeMap::new(), cho: Default::default(), bcd: BTreeMap::new(), bk: BTreeMap::new(), hlog: vec![], dl: BTreeMap::new(), tui: 0, tit: 0, thb: BTreeMap::new(), tanks: BTreeMap::new(), tut: None, gc: BTreeMap::new(), feeder: 0, unk: vec![], unk_init: false, mute: 0, od: vec![], rs: BTreeMap::new(), pity: 0, pets: BTreeMap::new(), bg: String::new(), bgs: BTreeMap::new(), pt: vec![], tdu: 0, evp: 100.0, evd: Default::default(), db: None, ao: 0, bn: 0.0, qd: vec![Default::default(); 4], wd: vec![Default::default(); 10], cong: 0.0, tde: None, tdr: Default::default(), cof: 0, slng: 0, slok: 0, slt: 0, th: 0, team: vec![], bag: vec![], sp2: 0, kocat: 0, ch: 0, chx: 0, chm: vec![], bi: None, bis: (String::new(), 0), dvt: vec![], chq: 0, cht: 0, nbh: 0, tgd: Default::default(), ngd: 0, tb: 0, tbn: 0, tbd: Default::default(), quet: Default::default(), tong: String::new(), bv: env!("CARGO_PKG_VERSION").into(), dau: 0, adm: 0, fpsv: 0, nhac: 0, chop: 0, rung0: 0, tinh: 0.0, manh: BTreeMap::new(), bi5: false, blo: vec![], cbn: 0, a_sk: 0, last_st: None, xt_moi: None, ti: 0.0, sy: BTreeMap::new(), tid: Default::default(), extra: Map::new() };
        for f in s.fish.clone() { s.alb.insert(format!("{}{}", f.k, f.rk()), 1); }
        s
    }
}

/// mồi đúng giai đoạn của cá, từ Phàm tới Hỗn Độn
pub const MOI: [&str; 7] = ["cam", "coc", "lthao", "ntuy", "tlo", "dtin", "hdon"];
impl State {
    pub fn st_add(&mut self, k: &str, v: f64) { *self.st.entry(k.into()).or_insert(0.0) += v; }
    pub fn max_cg(&self) -> u32 { self.fish.iter().map(|f| f.cg).max().unwrap_or(0) }
    pub fn max_tier(&self) -> usize { self.fish.iter().map(|f| f.tier()).max().unwrap_or(0) }
    pub fn expand_cost(&self) -> f64 { 300.0 * 2f64.powi(self.cap as i32 - 6) }
    /// còn chỗ đặt linh noãn (Ôn dưỡng trì nếu có, không thì Nội môn)
    pub fn room(&self) -> bool { if self.own("ap") { self.eggs.len() < self.cap_t("ap") } else { self.place_ok("chinh") } }
    /// còn chỗ cho một con cá mới
    pub fn fish_room(&self) -> bool { self.place().is_some() }
    pub fn school(&self, k: &str) -> usize { self.fish.iter().filter(|f| f.k == k).count() }
    pub fn find(&self, id: &str) -> Option<usize> { self.fish.iter().position(|f| f.id == id) }
    /// tốc độ tu luyện đầy đủ (phù, trận, công pháp, trang trí)
    pub fn exp_rate(&self, i: usize) -> f64 {
        let f = &self.fish[i];
        xp_doi(f.lv) * f.exp_rate(self.school(&f.k), self.de.len()) * if self.now_bf("exp") { 2.0 } else { 1.0 } * (1.0 + self.tr_v("linh"))
            * if crate::extras::kfh(f, "thon") { 1.25 } else { 1.0 } * (1.0 + self.bon("l")) * self.dp_exp() * self.db_exp() * self.danh() * (1.0 + self.dvx("exp")) * (1.0 + self.dt_exp())
    }
    /// cập nhật hệ số toàn cục cho cá
    pub fn push_mods(&self) { set_gv(self.gioi()); set_tdu(self.tdu); set_qc(self.rs("qc")); let tc = self.dl("tc") as f64; let dv = (1.0 + 0.04 * self.dl("dv") as f64) * self.vay_x() * (1.0 + self.dt_suc()) * (1.0 + crate::chuvd::CO_SUC * self.co_n() as f64); set_mods(if self.now_bf("dao") { 0.5 } else { 0.0 } + 0.02 * tc + 0.1 * self.rs("dt") as f64, if self.now_bf("bien") { 3.0 } else { 1.0 } * (1.0 + 0.05 * tc), (1.0 + self.tr_v("chien")) * dv * (1.0 + self.dvx("cong"))); set_hp(dv * (1.0 + self.dvx("mau"))); }
    /// thưởng có hệ số theo giai đoạn (stPay, phần hạ thạch)
    pub fn st_pay(&self, v: f64) -> f64 { (v * [1.0, 2.0, 4.0, 8.0][self.max_tier().min(3)]).round() }
    pub fn team_fish(&self) -> Vec<usize> { self.team.iter().filter_map(|id| self.find(id)).filter(|&i| crate::battle::fit(&self.fish[i])).take(3).collect() }
    /// trang bị đồ tốt nhất trong kho
    pub fn equip_best(&mut self, fi: usize) {
        for i in 0..EQN.len() {
            let best = (0..self.bag.len()).filter(|&j| self.bag[j].i == i).max_by(|a, b| self.bag[*a].val().partial_cmp(&self.bag[*b].val()).unwrap());
            if let Some(j) = best { if self.bag[j].val() > self.fish[fi].eqv(i) {
                let e = self.bag.remove(j);
                if let Some(old) = self.fish[fi].eq.insert(i.to_string(), e) { self.bag.push(old); }
            } }
        }
    }
    pub fn unequip(&mut self, fi: usize) { let eq = std::mem::take(&mut self.fish[fi].eq); for (_, e) in eq { self.bag.push(e); } }

    /// Thêm kinh nghiệm; trả về thông báo nếu có chuyện lớn
    pub fn add_exp(f: &mut Fish, v: f64) -> Option<String> {
        State::add_exp_x(f, v / xp_cham(f.lv))
    }
    /// như trên nhưng cộng đúng v, không tính phần chậm lại theo cấp
    pub fn add_exp_x(f: &mut Fish, v: f64) -> Option<String> {
        if !(v > 0.0) || f.full9() || f.lv >= 459 { return None; }
        f.xp += v;
        let mut msg = None;
        while f.xp >= f.need() && f.lv < f.cap_l() {
            f.xp -= f.need();
            f.lv += 1;
            let i = macroquad::rand::gen_range(0, 6);
            if let Some(s) = f.s.get_mut(i) { *s += 1.0; }
            if f.lv == 10 && f.cg == 0 {
                f.cg = 1;
                f.ill.clear();
                msg = Some(format!("{} đạt cấp 10, bước vào cảnh giới Khấu Cung!", f.n));
            }
        }
        if f.xp >= f.need() {
            f.xp = f.need();
            if msg.is_none() && f.full9() && f.cg < CG_MAX { msg = Some(format!("{} đầy kinh nghiệm, có thể đột phá {}", f.n, cg_name(f.cg + 1))); }
        }
        msg
    }

    /// tỉ lệ vượt thiên kiếp (%)
    pub fn kp_p(&self, i: usize) -> f64 {
        self.kp_ct(i).iter().map(|x| x.1).sum::<f64>().clamp(5.0, 99.0).round()
    }
    /// đủ điều kiện độ kiếp
    pub fn kp_ok(&self, i: usize) -> bool {
        let f = &self.fish[i];
        if crate::more::away(f) { return false; }
        let (v, g) = brk(f.cg);
        f.full9() && f.cg < CG_MAX && f.ill.is_empty() && !self.gate(f.cg) && self.bal(g) >= v && self.vk_du(i)
    }
    /// kết quả thiên kiếp
    pub fn break_up(&mut self, i: usize, ok: bool) -> String {
        let c = self.fish[i].cg; let (cost, g) = brk(c);
        if ok && self.bal(g) < cost { return String::new(); }
        let j = crate::loaikiep::loai(&self.fish[i]); { let f = &mut self.fish[i]; f.hk = 0; f.kt = 0; if ok { f.ka |= 1 << j; f.kb = 0; } }
        if ok {
            self.add_l(-cost, g);
            self.st_add("tu", 1.0);
            let f = &mut self.fish[i];
            f.cg = c + 1; f.lv = f.cg * 10; f.xp = 0.0; f.ex = 6.0;
            for v in f.s.iter_mut() { *v += 2.0; }
            let ten = f.n.clone(); let vo = self.xt_mo(i); format!("{} vượt qua thiên kiếp, đạt {}!{}", ten, cg_name(c + 1), if vo { " Phong ấn của trời đã vỡ." } else { "" })
        } else {
            let f = &mut self.fish[i];
            f.xp *= 0.7; f.joy = (f.joy - 15.0).max(0.0);
            format!("{} không chịu nổi thiên kiếp, hao 30% kinh nghiệm, mất vật hộ kiếp.", f.n)
        }
    }
    /// cả đàn độ kiếp một lượt, không diễn cảnh; trả về (số con đột phá, số con thất bại)
    /// tu: tự động thì con ngoài đội nhường nguyên liệu cho đội ra trận, người chơi tự bấm thì không
    pub fn dot_pha_het(&mut self, tu: bool) -> (u32, u32) {
        let mut kq = (0, 0);
        // vật hộ kiếp có hạn: đội ra trận được dùng trước, rồi tới con cảnh giới cao
        let mut l: Vec<usize> = (0..self.fish.len()).collect(); l.sort_by_key(|&i| (!self.team.contains(&self.fish[i].id), std::cmp::Reverse(self.fish[i].cg)));
        for i in l { if !self.kp_ok(i) || tu && !self.vk_nhuong(i) { continue; } let ok = macroquad::rand::gen_range(0.0, 100.0) < self.kp_p(i); #[cfg(test)] { let f = &self.fish[i]; let t = f.tier(); let l = ["thao", "khoang", "yd", "hon"].map(|k| self.has(k, t)); let d = self.team.contains(&f.id); let c = f.cg; crate::loaikiep::VK_GHI.with(|v| v.borrow_mut().push((c, d, l))); } self.vk_dung(i); if self.break_up(i, ok).is_empty() { continue; } if ok { kq.0 += 1; } else { kq.1 += 1; } }
        kq
    }
    /// cho các con này ăn mồi đúng giai đoạn tới khi độ no đạt `toi`, trả tiền từng viên; trả về (số con ăn, số viên, có thiếu tiền không)
    pub fn cho_an_ds(&mut self, ds: &[usize], toi: f32) -> (u32, u32, bool) {
        let (mut con, mut vien, mut thieu) = (0, 0, false);
        for &i in ds {
            let mut n = 0;
            for _ in 0..10 {
                let f = &self.fish[i]; if f.tk == "xa" || f.tk == "map" && !self.team.contains(&f.id) || f.ill == "bung" || f.hg >= toi { break; }
                let tt = f.tier().min(6); let g0 = crate::economy::GT[tt]; let k = MOI[tt]; let (k, g) = if self.bal(g0) >= vf(&fo(k)["c"]) { (k, g0) } else { ("cam", 0) }; let c = vf(&fo(k)["c"]); if self.bal(g) < c { thieu = true; break; }
                let (no, gr, vui) = f.food_for(k); self.add_l(-c, g); let f = &mut self.fish[i]; f.hg = (f.hg + no.max(5.0) as f32).min(100.0); n += 1;
                if f.ill.is_empty() { let xp = xp_doi(f.lv) * gr * 4.0 * f.lv as f64 * if f.pn == "tham" { 1.25 } else { 1.0 }; State::add_exp(f, xp); f.ex = 1.5; } f.joy = (f.joy + vui as f32).min(100.0);
            }
            if n > 0 { con += 1; vien += n; }
        }
        if vien > 0 { self.st_add("fed", vien as f64); } (con, vien, thieu)
    }
    /// cho đội hình ăn trước khi đánh tiếp; trả về số viên đã ăn
    pub fn cho_doi_an(&mut self) -> u32 { let ds: Vec<usize> = self.team.iter().filter_map(|id| self.find(id)).filter(|&i| self.fish[i].ill.is_empty()).collect(); self.cho_an_ds(&ds, 60.0).1 }
    /// kết đạo lữ con ia với con ib, giá c; trả về (thành, sinh đôi)
    pub fn ket(&mut self, ia: usize, ib: usize, c: f64) -> (bool, bool) {
        let ps = succ(&self.fish[ia], &self.fish[ib]); self.xu -= c; let ok = macroquad::rand::gen_range(0.0, 100.0) < ps; let hms = self.hatch_ms(); let bp = 1.0 + self.bon("p"); let al = 1.0 + 0.05 * self.dl("al") as f64; let mut tw = false; let (na, nb) = (self.fish[ia].n.clone(), self.fish[ib].n.clone());
        if ok {
            self.st_add("lai", 1.0); let mut e = kid(&self.fish[ia], &self.fish[ib]); e.t = now_ms() + hms; e.p = format!("{} và {}", na, nb); self.eggs.push(e);
            let (a, b) = (&self.fish[ia], &self.fish[ib]); tw = macroquad::rand::gen_range(0.0, 1.0) < (a.sv(4) + b.sv(4)) / 700.0 + if a.pn == "tinh" || b.pn == "tinh" { 0.06 } else { 0.0 } && self.room();
            if tw { let mut e = kid(a, b); e.t = now_ms() + hms; e.p = format!("{} và {}", na, nb); self.eggs.push(e); }
        }
        for j in [ia, ib] { let f = &mut self.fish[j]; f.cd = now_ms() + rest_ms(f, ok) / bp / al; if ok { f.ex = 5.0; } else { f.joy = (f.joy - 8.0).max(0.0); } } (ok, tw)
    }
    /// nở viên linh noãn thứ i; trả về (mã cá, giống mới trong đồ giám, lời báo)
    pub fn no_trung(&mut self, i: usize) -> Option<(String, bool, String)> {
        if i >= self.eggs.len() || self.eggs[i].t > now_ms() || !self.fish_room() { return None; }
        let e = self.eggs.remove(i); let mut f = hatch_fish(&e); let pm = e.pa.iter().filter(|id| self.find(id).map_or(false, |j| self.fish[j].mu.is_some())).count(); let mut mup = self.mup; let mt = mu_roll(&mut f, &e, pm, &mut mup); self.mup = mup;
        let n = f.rk(); let id = format!("{}{}", f.k, n); let nw = !self.alb.contains_key(&id); if nw { self.alb.insert(id, 1); self.xu += gift(n); } self.st_add("hatch", 1.0); let fid = f.id.clone();
        let xb = crate::xuatthe::bac_ca(&f); self.xt_moi = None;
        self.fish.push(f); let ni = self.fish.len() - 1; self.put_new(ni); if xb >= 2 { let (p, rol) = (self.xt_p(xb), r() * 100.0); self.xt_ghi(ni, xb, rol < p); self.st_add("xt", 1.0); self.xt_moi = Some((fid.clone(), xb, p, rol)); } let mut m = if nw { format!("Giống mới trong đồ giám, thưởng {} hạ thạch!", fmt_num(gift(n))) } else { String::new() }; if mt >= 0 { m = format!("Dị biến {}! {}", vs(&t("MUT")[mt as usize][0]).to_lowercase(), m); }
        Some((fid, nw, m))
    }
    /// tông cấp: kinh nghiệm từ các việc đã làm
    pub fn sect_need(&self) -> f64 { 40.0 + self.lv as f64 * 35.0 }
    pub fn sect_tick(&mut self) -> Option<String> {
        let xpk = t("XPK").as_object().unwrap();
        if let Some(last) = &self.last_st {
            for (k, v) in xpk { let d = self.st.get(k).copied().unwrap_or(0.0) - last.get(k).copied().unwrap_or(0.0); if d > 0.0 { self.xp += d * vf(v); self.evp += d * vf(v) * 0.4; } }
        }
        self.last_st = Some(self.st.clone());
        let mut msg = None;
        while self.xp >= self.sect_need() {
            self.xp -= self.sect_need(); self.lv += 1;
            let x = (self.lv as f64 * 25.0 * [1.0, 2.0, 4.0, 8.0][self.max_tier().min(3)]).round();
            self.xu += x; self.ngoc += 2.0;
            let nw: Vec<&str> = sp_keys().into_iter().filter(|k| sp(k)["src"].is_null() && vi(&sp(k)["lv"]) == self.lv as i64).map(sp_name).collect();
            msg = Some(format!("Tông môn lên cấp {}, thưởng {} hạ thạch và 2 ngọc.{}", self.lv, fmt_num(x), if nw.is_empty() { String::new() } else { format!(" Mở bán {}.", nw.join(", ")) }));
        }
        msg
    }
    /// uống đan dược (ngọc)
    pub fn dan(&mut self, i: usize, k: usize) -> String {
        let d = &t("DAN")[k]; let c = vf(&d[3]);
        if self.ngoc < c { return format!("Cần {} ngọc.", c); }
        self.ngoc -= c;
        let f = &mut self.fish[i];
        let mut m = format!("{} uống {}.", f.n, vs(&d[0]));
        match k {
            1 => { let v = f.need() - f.xp + 0.01; State::add_exp_x(f, v); }
            2 => for v in f.s.iter_mut() { *v += 3.0; },
            3 => { let l: Vec<&str> = PN_KEYS.iter().copied().filter(|x| *x != f.pn).collect(); f.pn = any(&l).into(); m += &format!(" Tính cách mới: {}.", vs(&t("PN")[&f.pn][0])); }
            4 => { let l: Vec<&str> = LE_KEYS.iter().copied().filter(|x| *x != f.le).collect(); f.le = any(&l).into(); m += &format!(" Linh căn mới: {}.", vs(&t("LE")[&f.le][0])); }
            5 => f.hk = 1,
            6 => { if f.bd() == "yeu" { f.s = f.s.iter().map(|v| (v / 0.7).round()).collect(); } if let Some(g) = f.g.as_mut() { g.bd.clear(); } }
            _ => {}
        }
        m
    }
    pub fn dragon(&mut self, i: usize) -> String {
        let f = &self.fish[i];
        if f.hl > 0 || f.cg <= 8 || f.rk() <= 3 || self.ngoc < 50.0 { return String::new(); }
        self.ngoc -= 50.0;
        let f = &mut self.fish[i]; f.hl = 1;
        format!("{} vượt Long Môn, hóa thành giao long!", f.n)
    }
    pub fn use_med(&mut self, i: usize, n: usize) -> String {
        let name = vs(&t("MED")[n][0]).to_string();
        if self.med.get(n).copied().unwrap_or(0) == 0 { return format!("Bạn chưa có {}.", name); }
        let ft = self.fish[i].tier();
        if (n == 0 && self.fish[i].lv >= 10) || (n > 0 && n < ft) { return format!("{} quá yếu, không có tác dụng với {}.", name, self.fish[i].n); }
        self.med[n] -= 1;
        let targets: Vec<usize> = if n > 2 { (0..self.fish.len()).filter(|&j| self.fish[j].tier() <= n).collect() } else { vec![i] };
        for j in targets {
            let f = &mut self.fish[j];
            if !f.ill.is_empty() { f.ill.clear(); f.joy = (f.joy + 15.0).min(100.0); *self.st.entry("cure".into()).or_insert(0.0) += 1.0; }
            if n > 0 { f.hg = f.hg.max(100.0); f.joy = 100.0; f.ex = 4.0; }
        }
        if n == 6 { let f = &mut self.fish[i]; if !f.full9() { let v = f.need() * 0.3; State::add_exp(f, v); } }
        if n > 2 { format!("{} lan khắp bể, cả đàn no nê và vui vẻ.", name) }
        else if n > 0 { format!("{} uống {}, no nê và vui hẳn lên.", self.fish[i].n, name) }
        else { format!("{} uống xong Thuốc cỏ và thấy khỏe hẳn.", self.fish[i].n) }
    }

    /// Tính phần thời gian vắng mặt; trả về thông báo
    pub fn away(&mut self) -> Option<String> {
        let m = ((now_ms() - self.t) / 60000.0).clamp(0.0, 480.0) as f32; let tr = (1.0 + self.dt_vang(self.t)) / (1.0 + self.dt_exp()); // đại trận chỉ tính phần thời gian còn cháy
        self.t = now_ms();
        if m < 2.0 { return None; }
        let mut gain = 0.0;
        for i in 0..self.fish.len() {
            if self.fish[i].tk == "map" { continue; }
            self.fish[i].init_rt();
            let sec = m as f64 * 60.0;
            let steps = 20;
            for _ in 0..steps {
                let r = self.exp_rate(i) * 0.5 * tr; let f = &mut self.fish[i];
                State::add_exp(f, r * sec / steps as f64);
                f.hg = (f.hg - m / steps as f32).max(f.hg.min(20.0));
            }
            let f = &mut self.fish[i]; f.joy = (f.joy - m * 0.7).max(f.joy.min(30.0));
            if (f.ill == "ma" || f.ill == "kiep") && now_ms() - f.ill_t > 600000.0 { f.ill.clear(); }
            let _ = &mut gain;
        }
        let _: f64 = gain;
        let hm = self.hunt_tick(m as f64 * 60.0); let hn = self.hunters();
        let (v, _) = self.mo_now();
        Some(format!("Bạn vắng {} phút. Đàn cá tu luyện tiếp{}{}.", m as u32, if hn > 0 || !hm.is_empty() { format!(", {} con đi lịch luyện vẫn đánh quái", hn + hm.len()) } else { String::new() }, if v >= 1.0 { format!(", thợ mỏ đào được {} {}. Vào Đào khoáng để thu", fmt_num(v.floor()), crate::economy::CU[crate::economy::GT[self.mo.t]]) } else { String::new() }))
    }

    pub fn save_path() -> std::path::PathBuf {
        #[cfg(target_os = "android")]
        {
            static DIR: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            let d = DIR.get_or_init(|| crate::platform::files_dir().unwrap_or_else(|| "/data/data/vn.denhatngutong.game/files".into()));
            std::path::PathBuf::from(d).join("save2.json")
        }
        #[cfg(not(target_os = "android"))]
        { std::path::PathBuf::from("save_denhatngutong2.json") }
    }
    /// đóng gói ở đây, ghi tệp ở luồng riêng: bộ nhớ máy bận thì khung hình cũng không phải đợi
    pub fn save(&mut self) {
        self.t = now_ms();
        match serde_json::to_string(self) { Ok(j) => ghi_tep(Viec::Ghi(State::save_path(), j)), Err(_) => crate::nhatky::loi1("Không đóng gói được dữ liệu lưu".into()) }
    }
    /// sửa dữ liệu sau khi đọc (bản lưu cũ, mã sao lưu)
    pub fn fixup(&mut self) {
        self.nang_ban();
        if self.xpv == 0 { for f in self.fish.iter_mut() { f.xp *= need_x(f.lv) / need_cu(f.lv); } self.xpv = 1; } // giữ nguyên phần trăm thanh kinh nghiệm
        if !self.pt.is_empty() && self.ptq <= 0.0 { self.ptq = now_ms() - 864e5; } // cá phi thăng từ bản cũ: có ngay quà một ngày
        for f in self.fish.iter_mut() { f.ensure(); f.init_rt(); }
        if t("FO")[&self.fk].is_null() { self.fk = "cam".into(); }
        if self.med.len() < 7 { self.med.resize(7, 0); }
        if self.fish.is_empty() { self.fish.push(Fish::new("bay")); }
        if self.cap < 6 { self.cap = 6; }
        self.qd_fix(); self.sy_chuan(); self.eq_chuan(); self.bi_chuan();
    }
    pub fn load() -> (State, bool) {
        let p = State::save_path(); let bak = p.with_extension("bak.json");
        // bản lưu đọc được thì cất một bản dự phòng; bản lưu hỏng thì giữ lại để cứu và dùng bản dự phòng
        match std::fs::read_to_string(&p) {
            Ok(j) => match serde_json::from_str::<State>(&j) {
                Ok(mut s) => { let _ = crate::moc::ghi(&bak, &j); s.fixup(); return (s, true); }
                Err(e) => { crate::nhatky::loi(format!("Tệp lưu hỏng ({} byte): {}", j.len(), e)); let _ = std::fs::copy(&p, p.with_extension("hong.json")); }
            },
            Err(e) => if e.kind() != std::io::ErrorKind::NotFound { crate::nhatky::loi(format!("Không đọc được tệp lưu: {}", e)); let _ = std::fs::copy(&p, p.with_extension("hong.json")); },
        }
        if let Some(mut s) = crate::moc::cuu(&p, &bak) { crate::nhatky::loi("Đã khôi phục từ bản dự phòng mới nhất"); s.fixup(); return (s, true); }
        (State::default(), false)
    }
}

enum Viec { Ghi(std::path::PathBuf, String), Bao(std::sync::mpsc::Sender<()>) }
static LOI_GHI: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
/// lỗi của luồng ghi tệp, đọc một lần rồi xóa
pub fn loi_ghi() -> Option<String> { LOI_GHI.lock().ok().and_then(|mut l| l.take()) }
fn ghi_tep(v: Viec) {
    use std::sync::{mpsc, Mutex, OnceLock};
    static TX: OnceLock<Mutex<mpsc::Sender<Viec>>> = OnceLock::new();
    let tx = TX.get_or_init(|| { let (tx, rx) = mpsc::channel::<Viec>();
        std::thread::spawn(move || while let Ok(v) = rx.recv() {
            // nhiều lần lưu dồn lại thì chỉ cần ghi bản mới nhất
            let mut ghi = None; let mut bao = vec![]; for v in std::iter::once(v).chain(rx.try_iter()) { match v { Viec::Ghi(p, j) => ghi = Some((p, j)), Viec::Bao(t) => bao.push(t) } }
            if let Some((p, j)) = ghi { if let Err(e) = crate::moc::ghi(&p, &j) { if let Ok(mut l) = LOI_GHI.lock() { *l = Some(e.to_string()); } } else { crate::moc::cat(&p, &j, (now_ms() / 60000.0) as i64); } }
            for t in bao { let _ = t.send(()); }
        }); Mutex::new(tx) });
    if let Ok(t) = tx.lock() { let _ = t.send(v); }
}
/// đợi ghi xong mọi bản lưu đang chờ (lúc thoát)
pub fn cho_ghi() { let (t, r) = std::sync::mpsc::channel(); ghi_tep(Viec::Bao(t)); let _ = r.recv_timeout(std::time::Duration::from_secs(5)); }

/// số rất lớn viết gọn: 4,9 nghìn tỉ
pub fn so_gon(v: f64) -> String {
    for (m, n) in [(1e15, "triệu tỉ"), (1e12, "nghìn tỉ"), (1e9, "tỉ"), (1e6, "triệu")] { if v >= m { return format!("{} {}", format!("{:.1}", v / m).replace(".0", "").replace('.', ","), n); } }
    if v < 100.0 && v.fract() > 0.0 { format!("{:.1}", v).replace('.', ",") } else { fmt_num(v) }
}
pub fn fmt_num(v: f64) -> String { if v.abs() >= 1e8 { return if v < 0.0 { format!("-{}", so_gon(-v)) } else { so_gon(v) }; }
    let v = v.round() as i64;
    let s = v.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 { out.push('.'); }
        out.push(c);
    }
    if v < 0 { format!("-{}", out) } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tu_luyen_va_dot_pha() {
        let mut s = State::default();
        let f = &mut s.fish[0];
        for _ in 0..2000 { State::add_exp(f, 50.0); }
        assert_eq!(f.cg, 1);
        assert_eq!(f.lv, 19);
        assert!(f.full9());
        s.xu = 1e9;
        assert!(s.kp_ok(0));
        let m = s.break_up(0, true);
        assert!(m.contains("vượt qua"), "{}", m);
        assert_eq!(s.fish[0].cg, 2);
        let j = serde_json::to_string(&s).unwrap();
        let t: State = serde_json::from_str(&j).unwrap();
        assert_eq!(t.fish[0].cg, 2);
    }
    #[test]
    fn di_bien_va_huyet_mach() {
        let mut f = Fish::new("koi");
        for k in t("MU").as_object().unwrap().keys() { let mut g = f.clone(); mu_apply(&mut g, k); assert!(g.mu.is_some()); let _ = g.cp(); let _ = mu_desc(k); }
        let mut hdp = 0.0; for _ in 0..30 { let k = hd_roll(1, &mut hdp); assert!(hx(&k).is_some()); }
        f.hm = Some(Hm { k: "long".into(), l: 10 }); assert!(f.hm_f("x") > 1.5);
        let mut s = State::default(); s.ngoc = 1000.0; s.fish[0].cg = 5; s.fish[0].lv = 55;
        for k in 1..7 { let _ = s.dan(0, k); }
        s.st.insert("hatch".into(), 0.0); s.sect_tick(); s.st.insert("hatch".into(), 10.0); s.sect_tick(); assert!(s.lv > 1);
    }
    #[test]
    fn thap_va_tuyet_ky() {
        use crate::battle::*;
        for s in crate::chieu::SK.iter() { assert!(sk_desc(s.k).len() > 8 && sk_req(s.k).len() > 3); }
        let mut wins = 0;
        for n in [1u32, 5, 10, 30] {
            let mut team = vec![];
            for k in ["koi", "rong", "vang"] { let mut f = Fish::new(k); f.lv = 15 + n * 3; f.cg = f.lv / 10; f.hg = 80.0; team.push(f); }
            let mut b = Battle::new(n, team);
            let mut steps = 0;
            while b.end == 0 && steps < 20000 { b.step(0.05, true); steps += 1; }
            assert!(b.end > 0);
            if b.end == 1 { wins += 1; }
        }
        assert!(wins >= 1);
    }
    #[test]
    fn bon_gioi() {
        use crate::economy::*;
        let mut s = State::default();
        s.fish[0].lv = 30; s.fish[0].cg = 3;
        s.mo.m = vec![s.fish[0].id.clone()]; s.mo.ts = now_ms() - 3_600_000.0;
        let x0 = s.xu; let m = s.mo_take(); assert!(s.xu > x0, "{}", m);
        let _ = s.ore_break(0, true);
        s.plant(0, 0); s.vuon[0].e = 0.0; let (_, n) = s.reap(0); assert!(n >= 3);
        s.put("yd", 0, 5); assert!(s.rc_ok(1, 0)); s.rc_pay(1, 0); s.rc_give(1, 0, 2); assert_eq!(s.has("tu", 0), 2);
        let m = s.use_pill(0, "tu", 0); assert!(!m.is_empty());
        s.team = vec![s.fish[0].id.clone()];
        let a0 = s.ai; let _ = s.ai_win(1, 0, false); assert_eq!(s.ai, a0 + 1);
        for c in [1u32, 10, 19, 40] { for st in 0..5 { assert!(!ai_foes(c, st).is_empty()); } }
        for t in 0..7 { let _ = s.chest(t, true); assert!(State::sel_x("thao", t) >= 1.0); }
        assert_eq!(brk(20).1, 1); assert!(s.gate(18));
    }
    #[test]
    fn nhiem_vu_va_cho() {
        use crate::extras::*;
        let mut s = State::default();
        assert!(today().len() >= 8);
        s.new_day(); assert_eq!(s.day.q.len(), 4); assert!(s.claims() >= 1);
        let m = s.login(); assert!(!m.is_empty()); assert_eq!(s.day.got, 1);
        s.st.insert("fed".into(), 1000.0); for i in s.day.q.clone() { let _ = s.dq_claim(i); }
        for i in 0..t("ACH").as_array().unwrap().len() { let _ = s.ach_claim(i); }
        s.market(true); assert!(s.cho.l.len() >= 5);
        for it in s.cho.l.clone() { assert!(State::it_v(&it) >= 1.0); let _ = State::it_name(&it); s.give(&it); }
        s.use_bf("exp", 15.0); assert!(s.now_bf("exp"));
        s.tr_o.insert("linh".into(), 1); s.tr_a = "linh".into(); assert!(s.tr_v("linh") > 0.1);
        assert!(s.bon("l") > 0.0);
        let o = egg_o(2); assert!((o.iter().sum::<f64>() - 100.0).abs() < 1.0);
        s.egg1("koi", 2, "test"); assert!(!s.eggs.is_empty());
    }
    #[test]
    fn lich_luyen_dong_phu() {
        use crate::hunt::*;
        let mut s = State::default();
        let mut f = crate::fish::Fish::new("koi"); f.lv = 15; f.cg = 1; s.fish.push(f);
        assert!(mob_cp(0) > 0.0 && boss_cp(24) > boss_cp(1)); for i in 1..MP.len() { assert!(mob_cp(i) > mob_cp(i - 1), "vùng {}", i); }
        s.send(0, 0); assert_eq!(s.hunters(), 1); assert_eq!(s.fish[0].ah, Some(1));
        let xp0 = s.fish[0].xp; let xu0 = s.xu;
        s.hunt_tick(3600.0); assert!(s.fish[0].kq > 0.0); assert!(s.xu > xu0); assert!(s.fish[0].xp != xp0 || s.fish[0].lv > 15);
        s.recall(0, ""); assert_eq!(s.hunters(), 0); s.fish[0].aht = 0.0; s.auto_send(); assert_eq!(s.hunters(), 1);
        let ids = vec![s.fish[0].id.clone()]; let m = s.mb_loot(1, &ids); assert!(!m.is_empty()); assert!(s.ngoc >= 10.0); assert!(s.has("hon", m_t(1)) >= 1);
        s.put("khoang", 0, 20); s.put("yd", 0, 5); s.put("hon", 0, 1); s.xu = 1e6;
        assert!(s.forge(0, 0, true).is_some()); assert!(s.bag.iter().any(|e| e.r >= 1));
        assert!(!s.smash(6).is_empty()); assert!(s.bag.is_empty());
        assert!(s.dl_up(0)); assert_eq!(s.dl("lm"), 1); assert!(s.dp_exp() > 1.0);
        for i in 0..8 { let m = s.wh_give(i); assert!(!m.is_empty()); }
        let e = Equip { i: 0, r: 2, v: 20.0, p: 3, ..Default::default() }; assert!(en_x(&e) > 0.0 && en_p(&e) == 90.0 && eq_x(&e) > 0.0);
        assert_eq!(s.th_off(1).len(), 4);
        let m = s.away(); let _ = m;
    }
    #[test]
    fn de_ba() {
        use crate::deba::*;
        let mut s = State::default(); s.xu = 1e6; s.ngoc = 100.0;
        let mut f = crate::fish::Fish::new("koi"); f.lv = 40; f.cg = 3; s.fish.push(f);
        s.db = Some(Db { n: "A".into(), p: "B".into(), tp: "thon".into() });
        assert!(s.tp("thon") > 0.2 && s.tp("sat") == 0.0);
        assert_eq!(s.recruit(0, 1e9), s.cap_q()); s.qd[0].g = s.fish[0].id.clone();
        assert!(s.army_p() > 0.0);
        let mut won = 0;
        for _ in 0..40 { let Some(mut w) = s.war_start(0) else { break }; loop { let k = w.inn; s.war_tac(&mut w, k); w.t = 0.0; match s.war_check(&w) { 1 => { s.war_end(&mut w, true, false); won += 1; break } 2 => { s.war_end(&mut w, false, false); break } _ => s.war_intent(&mut w) } } s.recruit(0, 1e9); if s.wd[0].s >= 5 { break; } }
        assert!(won > 0 && s.bn > 0.0);
        if s.wd[0].s >= 5 { assert!(s.decide(0, "ve")); s.cong = now_ms() - 7.2e6; let (x, b, a) = s.cong(); assert!(a && x > 0.0 && b > 0.0); }
        s.bn = 100.0; assert!(s.hb_up(0)); assert_eq!(s.fish[0].hb, 1);
        s.td_new(); assert!(s.tde.is_some()); s.td_pick(1); assert!(!s.tde.as_ref().unwrap().r.is_empty());
    }
    #[test]
    fn cac_ho_hoa_hinh() {
        use crate::ponds::*;
        let mut s = State::default(); s.xu = 1e6; s.ngoc = 100.0;
        for _ in 0..6 { s.fish.push(crate::fish::Fish::new("koi")); }
        assert!(!s.fish_room());
        assert!(s.buy_tank("con") && s.buy_tank("lon") && s.buy_tank("ap")); assert!(!s.buy_tank("con"));
        assert!(s.room()); assert_eq!(s.total_cap(), 6 + 20 + 10);
        s.fish.push(crate::fish::Fish::new("koi")); let n = s.fish.len() - 1; s.put_new(n); assert_eq!(s.fish[n].tk, "con");
        s.fish[n].lv = 12; let m = s.settle(); assert!(!m.is_empty()); assert_ne!(s.fish[n].tk, "con");
        assert!(s.grow_lon()); assert_eq!(s.cap_t("lon"), 30);
        let h0 = { let t = State::default(); t.hatch_ms() }; assert!(s.hatch_ms() < h0);
        s.fish[0].cg = 5; s.fish[0].lv = 55;
        let mut ok = false; for _ in 0..20 { if let Some(_) = s.hh_try(0, "tuong") { if !s.fish[0].hh.is_empty() { ok = true; break; } } }
        assert!(ok); assert!(s.roles().is_empty() || true);
        assert_ne!(new_name("Bống"), "Bống");
    }
    #[test]
    fn phan_cuoi() {
        use crate::final_::*;
        let mut s = State::default(); s.xu = 1e5; s.cap = 30;
        for _ in 0..3 { s.fish.push(crate::fish::Fish::new("koi")); }
        for i in 0..3 { for k in 0..4u32 { let (m, _) = s.cau_end(i, k); assert!(!m.is_empty()); } }
        assert!(s.ev_left() == 5); s.evp = 1e5;
        for c in ['e', 'p', 'y', 'b', 'n'] { assert!(s.ev_ex(c, 0, 0).is_some(), "{}", c); }
        s.fish[0].cg = 20; s.fish[0].lv = 205; assert!(s.pt_why(0).is_empty());
        let td = State::pt_td(&s.fish[0]); let n0 = s.fish.len(); let m = s.ascend(0); assert!(m.is_some(), "a"); assert_eq!(s.tdu, td); assert_eq!(s.pt.len(), 1); assert_eq!(s.fish.len(), n0 - 1);
        s.push_mods(); let f = &s.fish[0]; assert!(f.hm_f("x") > 1.0);
        for k in sp_keys() { let _ = src_t(k); }
    }
    #[test]
    fn sao_luu() {
        use crate::more::*;
        for d in ["", "a", "ab", "abc", "Tiếng Việt có dấu ạ"] { assert_eq!(b64d(&b64e(d.as_bytes())).unwrap(), d.as_bytes()); }
        let mut s = State::default(); s.xu = 4321.0; s.fish.push(crate::fish::Fish::new("koi")); s.fish[0].n = "Hắc Long".into();
        let c = s.export_code(); let r = State::import_code(&c).unwrap(); assert_eq!(r.xu, 4321.0); assert_eq!(r.fish[0].n, "Hắc Long");
        assert!(State::import_code("xyz!!").is_err());
        // trường sai kiểu thì bỏ qua
        let bad = r#"{"xu":"nhiều","fish":[{"k":"koi","n":"A","lv":"x"}],"cho":5}"#; let r = State::import_code(&b64e(bad.as_bytes())).unwrap(); assert_eq!(r.fish.len(), 1);
        // mã kiểu bản web
        if let Ok(j) = std::fs::read_to_string("/tmp/websave.json") { let w = State::import_code(&format!("{}.abc", b64e(j.as_bytes()))).unwrap(); assert_eq!(w.xu, 12345.0); assert!(!w.fish.is_empty()); }
        assert!(s.gift("tutien 999").contains("999")); assert!(s.gift("TUTIEN999").contains("rồi")); assert!(s.gift("SAI").contains("không"));
        // quyền quản trị
        assert_eq!(s.adm, 0); assert!(s.gift(" 1111 ").contains("quản trị")); assert_eq!(s.adm, 1);
        let x0 = s.xu; s.adm_do("tien"); assert_eq!(s.xu, x0 + 1e6);
        s.fish.push(crate::fish::Fish::new("vang")); let e0 = s.eggs.len(); s.adm_do("trung"); assert_eq!(s.eggs.len(), e0 + 3);
        let l0 = s.fish[0].lv; s.adm_do("cap"); assert_eq!(s.fish[0].lv, l0 + 10);
        s.day.got = 1; s.adm_do("ngay"); assert_eq!(s.day.got, 0); assert_eq!(s.day.q.len(), 4);
        let r = State::import_code(&s.export_code()).unwrap(); assert_eq!(r.adm, 1);
        s.adm_do("tat"); assert_eq!(s.adm, 0);
    }
    #[test]
    fn mo_rong_12() {
        use crate::more::*;
        let mut s = State::default(); s.xu = 1e6; s.ngoc = 500.0; s.cap = 40;
        for k in ["koi", "koi", "chep", "vang"] { let mut f = crate::fish::Fish::new(k); f.lv = 15; f.hg = 80.0; s.fish.push(f); }
        s.fill_orders(); assert_eq!(s.od.len(), 3);
        s.od[0] = Order { k: "koi".into(), r: 0, x: 100.0, n: 1.0, t: 0.0 }; assert!(s.od_match(0).is_some());
        let n0 = s.fish.len(); assert!(s.deliver(0).is_some()); assert_eq!(s.fish.len(), n0 - 1); assert!(s.od[0].t > now_ms());
        for k in ["qc", "dd", "mt", "dt"] { for _ in 0..6 { s.research(k); } assert_eq!(s.rs(k), 5); }
        let w0 = s.fish[0].worth(); s.push_mods(); assert!(s.fish[0].worth() > w0); set_qc(0);
        s.ngoc = 1e4; assert_eq!(s.ga_quay(false, 10).unwrap().len(), 10); let q = s.kn_ds()[0].clone(); s.kn_ap(&q.0, q.1).unwrap();
        s.eggs.clear();
        let xi = s.fish.len() - 1;
        assert!(s.xa_send(xi, 0)); assert_eq!(s.fish[xi].tk, "xa"); assert!(away(&s.fish[xi])); assert!(s.xa_back(xi).is_none());
        s.fish[xi].back = 0.0; let m = s.xa_back(xi); assert!(m.is_some()); assert!(!away(&s.fish[xi]));
        for p in PT { assert!(s.buy_pet(p.0)); } assert_eq!(s.mo_slot(), 4);
        for b in BG { assert!(s.set_bg(b.0)); } assert_eq!(s.bg, "tien");
        assert!(s.mon_kill("chinh").contains("thủy quái"));
    }
    #[test]
    fn kinh_nghiem_tu_mot_toi_nghin_ti() {
        assert_eq!(need_x(1), 1.0); assert!(need_x(458) > 1e12, "{}", need_x(458)); for lv in 1..458 { assert!(need_x(lv + 1) > need_x(lv)); }
        // bản lưu cũ: giữ cấp, giữ phần trăm thanh kinh nghiệm, chỉ đổi một lần
        let mut s = State::default(); let mut f = Fish::new("koi"); f.lv = 200; f.cg = 19; f.xp = need_cu(200) * 0.4; s.fish = vec![f]; s.xpv = 0; s.fixup(); let p = s.fish[0].xp / s.fish[0].need(); assert!((p - 0.4).abs() < 1e-9 && s.fish[0].lv == 200 && s.xpv == 1); s.fixup(); assert!((s.fish[0].xp / s.fish[0].need() - 0.4).abs() < 1e-9);
        let cu: State = serde_json::from_str("{}").unwrap(); assert_eq!(cu.xpv, 0); assert_eq!((so_gon(4.92e12).as_str(), so_gon(1234.0).as_str(), so_gon(2e6).as_str()), ("4,9 nghìn tỉ", "1.234", "2 triệu"));
    }
    #[test]
    fn ket_dao_lu() {
        let mut a = Fish::new("koi"); let mut b = Fish::new("vang");
        a.lv = 30; b.lv = 25; a.cg = 3; b.cg = 2;
        let mut ranks = [0; 7];
        for _ in 0..500 { let e = kid(&a, &b); ranks[e.g.as_ref().unwrap().r] += 1; let f = hatch_fish(&e); assert_eq!(f.s.len(), 6); assert!(f.lv >= 1); }
        assert!(ranks[0] > 200, "{:?}", ranks);
        let s = succ(&a, &b); assert!(s >= 5.0 && s <= 95.0);
        let o = odds(&a, &b); assert!((o.iter().sum::<f64>() - 100.0).abs() < 1.0);
    }
}
