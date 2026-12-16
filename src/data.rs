// Dữ liệu lấy từ bản web Đệ Nhất Ngư Tông
use macroquad::prelude::Color;

pub fn hex(s: &str) -> Color {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xffffff);
    Color::from_rgba((v >> 16) as u8, (v >> 8 & 255) as u8, (v & 255) as u8, 255)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pat { Dot, Scale, Band, Patch, Stripe, None }
#[derive(Clone, Copy, PartialEq)]
pub enum Tail { Fan, Veil, Round, Half, Fork, Moon, Flame }

pub struct Species {
    pub n: &'static str,
    pub c: f64,      // giá
    pub v: f64,      // hạ thạch rơi mỗi lần
    pub s: f32,      // cỡ
    pub lv: u32,     // cấp cần có để mua
    pub a: &'static str, pub b: &'static str, pub f: &'static str, pub k: &'static str,
    pub p: Pat,
    pub tail: Tail, pub tl: f32,
    pub pf: &'static [[f32; 3]],
    pub dor: [f32; 3], pub an: [f32; 3],
    pub len: f32,
}

macro_rules! sp {($n:expr,$c:expr,$v:expr,$s:expr,$lv:expr,$a:expr,$b:expr,$f:expr,$k:expr,$p:expr,$t:expr,$tl:expr,$pf:expr,$dor:expr,$an:expr,$len:expr)=>{
    Species{n:$n,c:$c,v:$v,s:$s,lv:$lv,a:$a,b:$b,f:$f,k:$k,p:$p,tail:$t,tl:$tl,pf:$pf,dor:$dor,an:$an,len:$len}}}

pub static SP: [Species; 13] = [
    sp!("Cá bảy màu",30.,2.,22.,1,"#3d6fe0","#b7e3ff","#ff7a3c","#ffd23f",Pat::Dot,Tail::Fan,1.3,&[[0.,0.13,0.13],[0.3,0.23,0.22],[0.62,0.34,0.42],[0.88,0.28,0.3],[1.,0.1,0.12]],[0.4,0.66,0.5],[0.36,0.52,0.28],1.),
    sp!("Cá vàng",80.,4.,28.,1,"#f2641c","#ffc94a","#ff9a3d","#fff0c0",Pat::Scale,Tail::Veil,1.25,&[[0.,0.2,0.2],[0.22,0.5,0.52],[0.55,0.86,0.92],[0.84,0.74,0.7],[1.,0.3,0.3]],[0.3,0.7,0.48],[0.14,0.36,0.36],1.),
    sp!("Cá hề",160.,7.,27.,1,"#f0521a","#ff8b3a","#ffab52","#ffffff",Pat::Band,Tail::Round,0.75,&[[0.,0.2,0.2],[0.3,0.48,0.46],[0.6,0.66,0.64],[0.88,0.52,0.48],[1.,0.18,0.2]],[0.18,0.74,0.26],[0.16,0.46,0.26],1.),
    sp!("Cá xiêm",300.,11.,30.,1,"#7a1fa8","#d8408f","#e83a6b","#49d7e8",Pat::Scale,Tail::Half,1.35,&[[0.,0.2,0.2],[0.3,0.36,0.38],[0.65,0.44,0.46],[0.9,0.34,0.32],[1.,0.1,0.12]],[0.1,0.55,0.8],[0.04,0.64,0.85],1.),
    sp!("Cá thần tiên",550.,18.,31.,1,"#c9d3dc","#ffffff","#f3e2a0","#2a2f45",Pat::Band,Tail::Fork,0.75,&[[0.,0.18,0.18],[0.2,0.5,0.5],[0.52,1.06,1.06],[0.82,0.58,0.54],[1.,0.12,0.12]],[0.14,0.5,0.95],[0.14,0.5,0.95],1.),
    sp!("Cá koi",1000.,30.,38.,1,"#f4ece2","#ffffff","#ffd9c4","#e3311d",Pat::Patch,Tail::Fork,0.95,&[[0.,0.17,0.17],[0.3,0.38,0.38],[0.65,0.53,0.53],[0.88,0.44,0.44],[1.,0.2,0.26]],[0.36,0.72,0.3],[0.16,0.32,0.24],1.),
    sp!("Cá rồng",2200.,60.,48.,1,"#b3121f","#ffb03a","#e0361e","#ffdf7a",Pat::Scale,Tail::Round,0.65,&[[0.,0.2,0.2],[0.25,0.36,0.46],[0.6,0.44,0.58],[0.86,0.38,0.54],[1.,0.26,0.12]],[0.06,0.34,0.4],[0.04,0.44,0.44],1.),
    sp!("Cá neon",120.,5.,20.,2,"#1fc8e8","#f4413c","#9ff0ff","#fff36b",Pat::Stripe,Tail::Fork,0.7,&[[0.,0.13,0.13],[0.35,0.3,0.32],[0.68,0.4,0.42],[0.9,0.32,0.32],[1.,0.12,0.12]],[0.42,0.62,0.36],[0.18,0.45,0.24],1.),
    sp!("Cá đĩa",700.,22.,30.,4,"#18a08c","#ffb14a","#f0653c","#0f5f78",Pat::Band,Tail::Round,0.55,&[[0.,0.22,0.22],[0.18,0.8,0.8],[0.52,1.18,1.18],[0.84,0.78,0.78],[1.,0.16,0.16]],[0.08,0.78,0.24],[0.08,0.78,0.24],1.),
    sp!("Cá vẹt",1400.,38.,36.,6,"#12b59a","#ff7ac0","#ffd23f","#3a6ff0",Pat::Patch,Tail::Moon,0.85,&[[0.,0.24,0.24],[0.3,0.52,0.5],[0.62,0.7,0.64],[0.88,0.68,0.48],[1.,0.3,0.3]],[0.18,0.76,0.24],[0.14,0.46,0.22],1.),
    sp!("Cá nóc",1800.,48.,32.,8,"#c99a3a","#fff6dc","#f0c45a","#6b4a1a",Pat::Dot,Tail::Round,0.5,&[[0.,0.2,0.2],[0.14,0.66,0.78],[0.5,1.,1.14],[0.84,0.8,0.84],[1.,0.34,0.34]],[0.16,0.32,0.28],[0.14,0.3,0.22],1.),
    sp!("Cá mập con",5000.,110.,50.,12,"#4a6078","#f2f6fa","#5c748e","#37495c",Pat::None,Tail::Moon,0.95,&[[0.,0.1,0.1],[0.3,0.3,0.27],[0.62,0.5,0.44],[0.86,0.38,0.28],[1.,0.1,0.02]],[0.44,0.7,0.6],[0.18,0.3,0.18],1.),
    sp!("Kim Long",9000.,180.,52.,15,"#e0a010","#fff0a0","#ff5a2a","#fffbe0",Pat::Scale,Tail::Flame,0.75,&[[0.,0.1,0.1],[0.12,0.17,0.17],[0.25,0.23,0.23],[0.38,0.27,0.27],[0.5,0.3,0.3],[0.62,0.31,0.31],[0.73,0.28,0.28],[0.81,0.33,0.31],[0.9,0.4,0.36],[1.,0.22,0.24]],[0.06,0.72,0.36],[0.08,0.4,0.22],1.6),
];

pub struct Food { pub n: &'static str, pub c: f64, pub t: usize, pub no: f32, pub gr: f32, pub vui: f32, pub m: &'static str }
pub static FO: [Food; 13] = [
    Food{n:"Cám",c:1.,t:0,no:18.,gr:1.,vui:3.,m:"#8a4a1d"},
    Food{n:"Rau",c:2.,t:0,no:10.,gr:1.,vui:2.,m:"#7bd94a"},
    Food{n:"Trùn chỉ",c:4.,t:0,no:32.,gr:2.,vui:10.,m:"#e0485a"},
    Food{n:"Tôm",c:9.,t:0,no:50.,gr:4.,vui:22.,m:"#ff9a62"},
    Food{n:"Linh cốc",c:8.,t:1,no:18.,gr:1.,vui:3.,m:"#f0d060"},
    Food{n:"Huyết trùng",c:20.,t:1,no:32.,gr:2.,vui:10.,m:"#c01f4a"},
    Food{n:"Linh tôm",c:45.,t:1,no:50.,gr:4.,vui:22.,m:"#ff7ab0"},
    Food{n:"Linh thảo",c:40.,t:2,no:18.,gr:1.,vui:3.,m:"#3fd08a"},
    Food{n:"Đan tủy",c:100.,t:2,no:32.,gr:2.,vui:10.,m:"#ff8a2a"},
    Food{n:"Yêu nhục",c:220.,t:2,no:50.,gr:4.,vui:22.,m:"#a04ae0"},
    Food{n:"Ngọc tủy",c:180.,t:3,no:18.,gr:1.,vui:3.,m:"#7fe0ff"},
    Food{n:"Huyền liên",c:450.,t:3,no:32.,gr:2.,vui:10.,m:"#5a7aff"},
    Food{n:"Giao nhục",c:950.,t:3,no:50.,gr:4.,vui:22.,m:"#1fb0a0"},
];

pub const TN: [&str; 4] = ["Phàm", "Linh", "Thánh", "Hoàng"];
pub const TL5: [u32; 5] = [1, 10, 90, 160, 190];

// Thuốc: tên, giá, tác dụng, giai đoạn cao nhất dùng được
pub const MED: [(&str, f64, &str, usize); 4] = [
    ("Thuốc cỏ", 15., "Chữa bệnh cho cá dưới cấp 10", 0),
    ("Hồi Linh Đan", 70., "Chữa bệnh, một con no và vui hết cỡ (đến giai đoạn Linh)", 1),
    ("Thánh Dũ Đan", 300., "Chữa bệnh, một con no và vui hết cỡ (đến giai đoạn Thánh)", 2),
    ("Hoàng Mệnh Đan", 1000., "Cả đàn khỏi bệnh, no và vui hết cỡ", 3),
];

pub const CG: [&str; 46] = ["Phàm ngư","Khấu Cung","Thác Cương","Uẩn Thể","Ích Cung","Tráng Thọ","Chân Mệnh","Hoa Cái","Niết Dục","Thiên Nguyên","Dục Thần","Huyền Mệnh","Trích Tinh","Cổ Thánh","Thánh Tôn","Thánh Hoàng","Đại Hiền","Thần Hoàng","Tiên Đế","Đạo Tơ","Đạo Kiến","Đạo Nghĩ","Đạo Xà","Đạo Hổ","Đạo Trăn","Đạo Hóa","Đạo Hầu","Đạo Hoàng","Đạo Tôn","Đạo Hiền","Đạo Thánh","Đạo Thiên","Thượng Thần","Đại Đế","Chân Đồ","Dũng Tuyền","Dưỡng Huyết","Thai Tức","Chân Tôn","Bất Hủ Thần Tôn","Chân Đế","Ngự Thiên","Thủy Tổ","Cự Đầu Viễn Cổ","Ngụy Tiên","Chân Tiên"];
// Đợt 1: mở hết Hạ giới (Cửu Giới), tới Tiên Đế
pub const CG_MAX: u32 = 18;

pub const NM: [&str; 12] = ["Bống","Tép","Mắm","Bông","Cam","Mít","Sữa","Đậu","Na","Gạo","Bưởi","Kẹo"];
pub const ILL: [&str; 4] = ["", "Đầy bụng", "Nấm da", "Tẩu hỏa nhập ma"];
pub const STAGE: [&str; 3] = ["Cá con", "Cá nhỡ", "Trưởng thành"];

// phí đột phá từ cảnh giới c (hạ thạch)
pub fn brk(c: u32) -> f64 { ((6.0 * 1.5f64.powi(c as i32)).round() * 10.0).max(10.0) }
pub fn need_x(lv: u32) -> f64 { (12.0 * (lv as f64).powf(1.9) * 1.012f64.powi(lv as i32)).round() }
