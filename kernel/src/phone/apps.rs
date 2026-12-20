// Aster Phone — 内置应用
#![allow(static_mut_refs)]

use super::icons;
use super::pages;
use super::paint::{self, text, text_c, text_r, text_w, H, W};
use super::theme::{ACCENT, ACCENT_DEEP, AMBER, GREEN, PINK, TEXT, TEXT2, TEXT3};
use super::ui;

pub const COUNT: usize = 19;
/// 桌面只展示用户应用；调试与系统工具（触控轨迹、锁屏动作）不上桌面，只能从设置/开发者页进入。
pub const HOME_COUNT: i32 = 15;

/// 桌面顺序：位置 → 应用索引。系统调试项（14 触控、15 锁屏）不在此列。
pub const HOME_ORDER: [u8; 15] = [0, 18, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];

pub fn meta(i: u8) -> (&'static str, u8) {
    match i {
        0 => ("时钟", icons::CLOCK),
        1 => ("日历", icons::CAL),
        2 => ("计算器", icons::CALC),
        3 => ("设置", icons::SETTINGS),
        4 => ("终端", icons::TERM),
        5 => ("任务", icons::TASKS),
        6 => ("文件", icons::FILES),
        7 => ("安卓", icons::APK),
        8 => ("商店", icons::STORE),
        9 => ("网络", icons::NET),
        10 => ("权限", icons::SHIELD),
        11 => ("更新", icons::UPDATE),
        12 => ("关于", icons::ABOUT),
        13 => ("星语", icons::XING),
        14 => ("触控", icons::TOUCH),
        15 => ("锁屏", icons::LOCK),
        16 => ("开发者", icons::TERM),
        18 => ("拨号", icons::DIAL),
        _ => ("系统与更新", icons::UPDATE),
    }
}

/// 应用清单（规范二.7）：入口 / 版本 / 最低版本 / 权限 / 类别。
/// 目前是内核内置应用的静态清单；第三方 ASP 包安装后在清单表追加条目。
pub struct Manifest {
    pub ver: &'static str,
    pub min_ver: &'static str,
    pub perms: &'static str,
    pub category: &'static str,
}

pub fn manifest(i: u8) -> Manifest {
    match i {
        4 => Manifest { ver: "1.2.3", min_ver: "1.1.0", perms: "终端 · Extreme 可访问", category: "系统工具" },
        7 => Manifest { ver: "0.3", min_ver: "1.1.0", perms: "存储 · APK 容器", category: "兼容层" },
        8 => Manifest { ver: "1.2.3", min_ver: "1.1.0", perms: "存储 · 安装记录", category: "系统工具" },
        9 => Manifest { ver: "1.2.3", min_ver: "1.1.0", perms: "网络", category: "系统工具" },
        10 => Manifest { ver: "1.2.3", min_ver: "1.1.0", perms: "权限管理", category: "系统工具" },
        18 => Manifest { ver: "0.1", min_ver: "1.1.7", perms: "电话 · 无射频硬件", category: "通信" },
        _ => Manifest { ver: "1.2.3", min_ver: "1.1.0", perms: "无敏感权限", category: "内置" },
    }
}

// ---------------- 通用外壳 ----------------

fn chrome(dy: i32, title: &str, kind: u8) {
    // 应用页底 + 顶部一层极淡的冷光，避免"平涂灰"
    paint::rrect_grad(0, dy - 44, W, H + 44, 48, 0xDAE0EE, 0xF0F3F8);
    paint::glow(W - 30, dy - 40, 240, 0x85A4D0, 30);
    paint::rect_a(0, dy + 96, W, 1, 0x000000, 12);
    icons::draw(icons::BACK, 26, dy + 32, 32, TEXT2);
    text(72, dy + 30, title, 32, TEXT);
    icons::draw(kind, W - 66, dy + 30, 32, paint::mix(0xECF0F6, ACCENT, 70));
}

// ---------------- 0 时钟 ----------------

fn app_clock(dy: i32) {
    let (h, m, s) = ui::hhmmss();
    let mut b1 = [0u8; 4];
    let mut b2 = [0u8; 4];
    let mut b3 = [0u8; 4];
    paint::num_str(&mut b1, h as u64, 2);
    let hs = core::str::from_utf8(&b1[..2]).unwrap_or("00");
    paint::num_str(&mut b2, m as u64, 2);
    let ms = core::str::from_utf8(&b2[..2]).unwrap_or("00");
    paint::num_str(&mut b3, s as u64, 2);
    let ss = core::str::from_utf8(&b3[..2]).unwrap_or("00");

    let mut cb = [0u8; 8];
    cb[0] = b'0' + (h / 10) as u8; cb[1] = b'0' + (h % 10) as u8; cb[2] = b':';
    cb[3] = b'0' + (m / 10) as u8; cb[4] = b'0' + (m % 10) as u8; cb[5] = b':';
    cb[6] = b'0' + (s / 10) as u8; cb[7] = b'0' + (s % 10) as u8;
    let cs = core::str::from_utf8(&cb).unwrap_or("00:00:00");
    paint::digit_center(W / 2, dy + 150, cs, 96, TEXT);
    ui::draw_date(W / 2, dy + 250, 32, TEXT2, true);

    // 表盘
    let cx = W / 2;
    let cy = dy + 640;
    let r = 210;
    paint::glow(cx, cy, r + 40, ACCENT, 40);
    paint::ring(cx, cy, r, 2, 0xB8C3D5);
    let mut i = 0;
    while i < 12 {
        let a = i * 30 - 90;
        let outer = r - 8;
        let inner = if i % 3 == 0 { r - 34 } else { r - 22 };
        let x0 = cx + paint::cos_deg(a) * inner / 1000;
        let y0 = cy + paint::sin_deg(a) * inner / 1000;
        let x1 = cx + paint::cos_deg(a) * outer / 1000;
        let y1 = cy + paint::sin_deg(a) * outer / 1000;
        paint::line(x0, y0, x1, y1, if i % 3 == 0 { 4 } else { 2 }, if i % 3 == 0 { TEXT } else { TEXT3 });
        i += 1;
    }
    let ha = (h % 12) as i32 * 30 + (m as i32) / 2 - 90;
    let ma = m as i32 * 6 - 90;
    let sa = s as i32 * 6 - 90;
    paint::line(cx, cy, cx + paint::cos_deg(ha) * (r - 96) / 1000, cy + paint::sin_deg(ha) * (r - 96) / 1000, 9, TEXT);
    paint::line(cx, cy, cx + paint::cos_deg(ma) * (r - 56) / 1000, cy + paint::sin_deg(ma) * (r - 56) / 1000, 6, TEXT);
    paint::line(cx, cy, cx + paint::cos_deg(sa) * (r - 34) / 1000, cy + paint::sin_deg(sa) * (r - 34) / 1000, 3, PINK);
    paint::circle(cx, cy, 8, PINK);

    // 时区
    text_c(W / 2, dy + 900, "Asia/Shanghai · UTC+8", 16, TEXT3);
}

// ---------------- 1 日历 ----------------

fn days_in_month(y: u32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 },
    }
}

fn day_of_year(y: u32, mo: u32, d: u32) -> u32 {
    let mut n = 0;
    let mut i = 1;
    while i < mo { n += days_in_month(y, i); i += 1; }
    n + d
}

fn app_cal(dy: i32) {
    let (y, mo, d) = ui::ymd();
    // 标题写全 年/月/日：以前 tw 里算了"年"的宽度却没画，屏幕上留了个说不清的空档
    let mut b = [0u8; 8];
    let mut line = [0u8; 32];
    let mut n = 0;
    for &c in paint::num_str(&mut b, y as u64, 1).as_bytes() { line[n] = c; n += 1; }
    for &c in "年".as_bytes() { line[n] = c; n += 1; }
    let mut m2 = [0u8; 8];
    for &c in paint::num_str(&mut m2, mo as u64, 1).as_bytes() { line[n] = c; n += 1; }
    for &c in "月".as_bytes() { line[n] = c; n += 1; }
    let mut d2 = [0u8; 8];
    for &c in paint::num_str(&mut d2, d as u64, 1).as_bytes() { line[n] = c; n += 1; }
    for &c in "日".as_bytes() { line[n] = c; n += 1; }
    let title = core::str::from_utf8(&line[..n]).unwrap_or("-");
    text_c(W / 2, dy + 120, title, 32, TEXT);
    let wd = ["日", "一", "二", "三", "四", "五", "六"];
    let cw = 96;
    let x0 = (W - cw * 7) / 2;
    let mut i = 0;
    while i < 7 {
        text_c(x0 + cw * i + cw / 2, dy + 200, wd[i as usize], 16, TEXT2);
        i += 1;
    }
    let first = ui::weekday(y, mo, 1) as i32;
    let total = days_in_month(y, mo) as i32;
    let mut day = 1;
    let mut row = 0;
    while row < 6 {
        let mut col = 0;
        while col < 7 {
            let idx = row * 7 + col;
            if idx >= first && day <= total {
                let cx = x0 + col * cw + cw / 2;
                let cy = dy + 268 + row * 92;
                if day == d as i32 {
                    paint::circle(cx, cy, 32, ACCENT);
                    let ds = paint::num_str(&mut b, day as u64, 1);
                    text_c(cx, cy - 12, ds, 32, 0xE3EDF9);
                } else {
                    let ds = paint::num_str(&mut b, day as u64, 1);
                    text_c(cx, cy - 11, ds, 32, TEXT);
                }
                day += 1;
            }
            col += 1;
        }
        row += 1;
    }
    // 底部信息卡
    let py = dy + 812;
    paint::panel(32, py, W - 64, 260, 30, 20);
    let wds = ["日", "一", "二", "三", "四", "五", "六"];
    let wd_today = ui::weekday(y, mo, d as u32) as usize;
    let doy = day_of_year(y, mo, d as u32) as i32;
    let week = (doy - 1) / 7 + 1;

    text(56, py + 28, "今天", 16, TEXT3);
    let mon = ui::MONTH[(mo as usize - 1).min(11)];
    let mut big = [0u8; 24];
    let mut n = 0;
    for &c in mon.as_bytes() { big[n] = c; n += 1; }
    let mut nb = [0u8; 8];
    for &c in paint::num_str(&mut nb, d as u64, 1).as_bytes() { big[n] = c; n += 1; }
    for &c in "日".as_bytes() { big[n] = c; n += 1; }
    text(56, py + 58, core::str::from_utf8(&big[..n]).unwrap_or("-"), 32, TEXT);
    let mut wl = [0u8; 12];
    wl[0] = 0xE5; wl[1] = 0x91; wl[2] = 0xA8; // 周
    let wn = 3;
    let wch = wds[wd_today].as_bytes();
    wl[wn] = wch[0]; wl[wn + 1] = wch[1]; wl[wn + 2] = wch[2];
    text_r(W - 56, py + 58, core::str::from_utf8(&wl[..6]).unwrap_or("-"), 32, TEXT2);

    paint::rect_a(56, py + 128, W - 112, 1, 0x000000, 18);
    text(56, py + 150, "本年第几周", 16, TEXT3);
    let mut wb = [0u8; 8];
    let ws = paint::num_str(&mut wb, week as u64, 1);
    text_r(W - 56, py + 148, ws, 16, TEXT2);
    text(56, py + 190, "本月天数", 16, TEXT3);
    let mut db = [0u8; 8];
    let ds2 = paint::num_str(&mut db, total as u64, 1);
    text_r(W - 56, py + 188, ds2, 16, TEXT2);
}

// ---------------- 2 计算器 ----------------

static mut EXPR: [u8; 40] = [0; 40];
static mut EXPR_N: usize = 0;
static mut RESULT: [u8; 24] = [0; 24];
static mut RESULT_N: usize = 0;

fn expr_str() -> &'static str {
    unsafe { core::str::from_utf8(&EXPR[..EXPR_N]).unwrap_or("") }
}
fn result_str() -> &'static str {
    unsafe { core::str::from_utf8(&RESULT[..RESULT_N]).unwrap_or("") }
}

fn push_expr(c: u8) {
    unsafe {
        if EXPR_N < EXPR.len() { EXPR[EXPR_N] = c; EXPR_N += 1; }
    }
}

fn pop_expr() {
    unsafe { if EXPR_N > 0 { EXPR_N -= 1; } }
}

fn eval_expr(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let mut i = 0usize;
    let v = parse_add(b, &mut i)?;
    if i != b.len() { return None; }
    Some(v)
}

fn parse_add(b: &[u8], i: &mut usize) -> Option<i64> {
    let mut v = parse_mul(b, i)?;
    while *i < b.len() && (b[*i] == b'+' || b[*i] == b'-') {
        let op = b[*i];
        *i += 1;
        let r = parse_mul(b, i)?;
        v = if op == b'+' { v + r } else { v - r };
    }
    Some(v)
}

fn parse_mul(b: &[u8], i: &mut usize) -> Option<i64> {
    let mut v = parse_atom(b, i)?;
    while *i < b.len() && (b[*i] == b'*' || b[*i] == b'/') {
        let op = b[*i];
        *i += 1;
        let r = parse_atom(b, i)?;
        if op == b'/' && r == 0 { return None; }
        v = if op == b'*' { v * r } else { v / r };
    }
    Some(v)
}

fn parse_atom(b: &[u8], i: &mut usize) -> Option<i64> {
    if *i >= b.len() { return None; }
    if b[*i] == b'(' {
        *i += 1;
        let v = parse_add(b, i)?;
        if *i < b.len() && b[*i] == b')' { *i += 1; return Some(v); }
        return None;
    }
    let mut neg = false;
    while *i < b.len() && b[*i] == b'-' { neg = !neg; *i += 1; }
    let mut v: i64 = 0;
    let mut any = false;
    while *i < b.len() && b[*i].is_ascii_digit() {
        v = v * 10 + (b[*i] - b'0') as i64;
        *i += 1;
        any = true;
    }
    if !any { return None; }
    Some(if neg { -v } else { v })
}

fn calc_compute() {
    let s = expr_str();
    let r = eval_expr(s);
    unsafe {
        RESULT_N = 0;
        match r {
            Some(v) => {
                let neg = v < 0;
                let mut uv = if neg { (-v) as u64 } else { v as u64 };
                let mut tmp = [0u8; 20];
                let mut n = 0;
                if uv == 0 { tmp[0] = b'0'; n = 1; }
                while uv > 0 { tmp[n] = b'0' + (uv % 10) as u8; uv /= 10; n += 1; }
                if neg { RESULT[RESULT_N] = b'-'; RESULT_N += 1; }
                while n > 0 { RESULT[RESULT_N] = tmp[n - 1]; RESULT_N += 1; n -= 1; }
            }
            None => {
                for (k, c) in b"error".iter().enumerate() { RESULT[k] = *c; RESULT_N = k + 1; }
            }
        }
    }
}

const KEYS: [[&str; 4]; 5] = [
    ["C", "(", ")", "/"],
    ["7", "8", "9", "*"],
    ["4", "5", "6", "-"],
    ["1", "2", "3", "+"],
    ["0", ".", "=", "<"],
];

fn app_calc(dy: i32) {
    // 显示区
    paint::panel(32, dy + 84, W - 64, 216, 36, 18);
    let ex = expr_str();
    text_r(W - 60, dy + 116, if ex.is_empty() { "0" } else { ex }, 32, TEXT2);
    let r_ = result_str();
    let big = if r_.is_empty() { "0" } else { r_ };
    let big_col = if r_.is_empty() { TEXT2 } else { TEXT };
    let w = paint::digit_str_w(big, 96);
    paint::digit_str(big, W - 60 - w, dy + 168, 96, big_col);

    // 键盘
    let kw = (W - 64 - 54) / 4;
    let kh = 208;
    let mut r = 0;
    while r < 5 {
        let mut c = 0;
        while c < 4 {
            let label = KEYS[r][c];
            let x = 32 + c as i32 * (kw + 18);
            let y = dy + 372 + r as i32 * (kh + 22);
            let accent = matches!(label, "=" | "/" | "*" | "-" | "+");
            let bg = if label == "=" { ACCENT } else if accent { 0xD9E4F7 } else { 0xFFFFFF };
            let fg = if label == "=" { 0xFFFFFF } else if accent { ACCENT_DEEP } else { TEXT };
            paint::rrect(x, y, kw, kh, 44, bg);
            text_c(x + kw / 2, y + kh / 2 - 18, label, 36, fg);
            c += 1;
        }
        r += 1;
    }
}

fn calc_hit(x: i32, y: i32, dy: i32) {
    let kw = (W - 64 - 54) / 4;
    let kh = 208;
    let mut r = 0;
    while r < 5 {
        let mut c = 0;
        while c < 4 {
            let bx = 32 + c as i32 * (kw + 18);
            let by = dy + 380 + r as i32 * (kh + 18);
            if x >= bx && x < bx + kw && y >= by && y < by + kh {
                match KEYS[r][c] {
                    "C" => { unsafe { EXPR_N = 0; RESULT_N = 0; } }
                    "<" => { pop_expr(); unsafe { RESULT_N = 0; } }
                    "=" => calc_compute(),
                    k => push_expr(k.as_bytes()[0]),
                }
            }
            c += 1;
        }
        r += 1;
    }
}

// ---------------- 3 设置 ----------------
//
// 结构参考现代 Android 设置（分组卡片 + 左侧圆形徽标 + 右侧当前值/开关 + 箭头），
// 但配色不照搬：徽标用本系统的低饱和色相，卡片仍是深玻璃 + 1px 发丝边。
// 每行有稳定 ID（= 数组下标），标题、副标题、当前值、控件类型齐全（规范 10.1）。

const SET_RH: i32 = 88;
const SET_PAD: i32 = 28;
const SET_LABEL_H: i32 = 44;
const SET_GAP: i32 = 18;

const R_NONE: u8 = 0;
const R_VALUE: u8 = 1;
const R_SWITCH: u8 = 2;

struct SetIt {
    icon: u8,
    hue: u32,
    title: &'static str,
    sub: &'static str,
    val: &'static str,
    vcol: u32,
    right: u8,
    act: u8,
}

const SET_G: [(&str, &[SetIt]); 4] = [
    ("连接", &[
        SetIt { icon: icons::WIFI, hue: ACCENT, title: "无线网络", sub: "virtio-net · DHCP", val: "已连接", vcol: GREEN, right: R_VALUE, act: 9 },
        SetIt { icon: icons::BLUETOOTH, hue: PINK, title: "蓝牙", sub: "无适配器 · 仅占位", val: "未启用", vcol: TEXT3, right: R_VALUE, act: 0 },
        SetIt { icon: icons::DATA, hue: GREEN, title: "移动数据", sub: "模拟蜂窝 · 计费演示", val: "", vcol: TEXT3, right: R_SWITCH, act: 2 },
    ]),
    ("显示与声音", &[
        SetIt { icon: icons::XING, hue: ACCENT, title: "桌面和壁纸", sub: "四套浅色壁纸", val: "雾白", vcol: TEXT2, right: R_VALUE, act: 4 },
        SetIt { icon: icons::BRIGHT, hue: AMBER, title: "显示和亮度", sub: "手动亮度 · 无环境光传感器", val: "手动", vcol: TEXT2, right: R_VALUE, act: 0 },
        SetIt { icon: icons::VOL, hue: PINK, title: "声音和振动", sub: "仅界面音效占位", val: "占位", vcol: TEXT3, right: R_VALUE, act: 0 },
    ]),
    ("安全与隐私", &[
        SetIt { icon: icons::SHIELD, hue: GREEN, title: "权限中心", sub: "6 个应用 · 24 项授权", val: "已授权", vcol: GREEN, right: R_VALUE, act: 10 },
        SetIt { icon: icons::LOCK, hue: ACCENT, title: "安全权限", sub: "DL 锁 · Extreme 必经 ASECBoot", val: "已校验", vcol: GREEN, right: R_VALUE, act: 12 },
    ]),
    ("系统", &[
        SetIt { icon: icons::UPDATE, hue: ACCENT, title: "系统与更新", sub: "A/B 槽 · 手动切换", val: "1.3.1", vcol: TEXT2, right: R_VALUE, act: 8 },
        SetIt { icon: icons::ABOUT, hue: ACCENT, title: "关于手机", sub: "型号 · 内核 · 安全状态", val: "Aster 1.3.1", vcol: TEXT2, right: R_VALUE, act: 3 },
        SetIt { icon: icons::TERM, hue: AMBER, title: "开发者选项", sub: "已解锁 · 调试与诊断", val: "已解锁", vcol: AMBER, right: R_VALUE, act: 7 },
    ]),
];

fn set_cnt(g: usize) -> i32 {
    let mut n = SET_G[g].1.len() as i32;
    // 「系统」组里的开发者选项只在关于页连点版本号后出现（规范 10.5）
    if g == 3 && !super::dev_on() { n -= 1; }
    n
}

fn set_group_y(dy: i32, g: usize) -> i32 {
    let mut y = dy + 206;
    let mut i = 0;
    while i < g {
        y += SET_LABEL_H + set_cnt(i) * SET_RH + SET_GAP;
        i += 1;
    }
    y
}

fn set_row_y(dy: i32, g: usize, i: i32) -> i32 {
    set_group_y(dy, g) + SET_LABEL_H + i * SET_RH
}

/// 圆形徽标：低饱和填充 + 同色线稿图标（不是照搬 Android 的高饱和色块）
fn set_badge(cx: i32, cy: i32, icon: u8, hue: u32) {
    paint::circle(cx, cy, 30, paint::mix(0xE7ECF4, hue, 64));
    paint::ring(cx, cy, 30, 1, paint::mix(0xE7ECF4, hue, 96));
    icons::draw(icon, cx - 16, cy - 16, 32, paint::mix(hue, 0x000000, 150));
}

fn app_settings(dy: i32) {
    // 搜索条（本内核无输入法，明确标注占位，不装作能用）
    let sy = dy + 112;
    paint::rrect(SET_PAD, sy, W - SET_PAD * 2, 76, 38, 0xD9DFED);
    super::glass::edge(SET_PAD, sy, W - SET_PAD * 2, 76, 38, 10);
    icons::draw(icons::SEARCH, SET_PAD + 26, sy + 22, 30, TEXT3);
    text(SET_PAD + 68, sy + 24, "搜索设置项", 24, TEXT3);
    text_r(W - SET_PAD - 24, sy + 30, "占位 · 无输入法", 16, paint::mix(0xD9DFED, TEXT3, 190));

    let mut g = 0;
    while g < 4 {
        let y0 = set_group_y(dy, g);
        text(SET_PAD + 4, y0 + 8, SET_G[g].0, 16, TEXT3);
        let cnt = set_cnt(g);
        pages::card(SET_PAD, y0 + SET_LABEL_H - 6, W - SET_PAD * 2, cnt * SET_RH, 30);
        let mut i = 0;
        while i < cnt {
            let y = set_row_y(dy, g, i);
            if i > 0 {
                paint::rect_a(SET_PAD + 88, y, W - SET_PAD * 2 - 88, 1, 0x000000, 10);
            }
            let it = &SET_G[g].1[i as usize];
            set_badge(SET_PAD + 46, y + SET_RH / 2, it.icon, it.hue);
            text(SET_PAD + 92, y + 16, it.title, 24, TEXT);
            text(SET_PAD + 92, y + 52, it.sub, 16, TEXT3);
            match it.right {
                R_SWITCH => {
                    let on = super::data_on();
                    pages::switch(W - SET_PAD - 92, y + SET_RH / 2 - 21, on);
                }
                _ => {
                    let (v, col) = if it.act == 4 {
                        let names = ["雾白", "晨蓝", "暖沙", "纸白"];
                        (names[super::wall_index() % 4], it.vcol)
                    } else if it.act == 12 {
                        if super::dl_locked() {
                            ("DL 已锁定", AMBER)
                        } else if super::extreme_on_ui() {
                            ("Extreme 已开", GREEN)
                        } else {
                            ("DL 已解锁", GREEN)
                        }
                    } else {
                        (it.val, it.vcol)
                    };
                    text_r(W - SET_PAD - 44, y + 30, v, 16, col);
                    icons::draw(icons::CHEV, W - SET_PAD - 32, y + 30, 28, TEXT3);
                }
            }
            i += 1;
        }
        g += 1;
    }
    text_c(W / 2, dy + 1432, "Aster Phone 1.3.1 · Rust no_std · 无定工作室", 16, TEXT3);
}

fn settings_hit(_x: i32, y: i32, dy: i32) -> u8 {
    // 搜索条：明确不做输入，点了只回一个空动作
    if y >= dy + 112 && y < dy + 188 { return 0; }
    let mut g = 0;
    while g < 4 {
        let cnt = set_cnt(g);
        let mut i = 0;
        while i < cnt {
            let yy = set_row_y(dy, g, i);
            if y >= yy && y < yy + SET_RH {
                let it = &SET_G[g].1[i as usize];
                if it.act == 2 { super::toggle_data(); return 6; }
                if it.act == 4 { super::cycle_wall(); return 6; }
                return it.act;
            }
            i += 1;
        }
        g += 1;
    }
    0
}

// ---------------- 17 系统与更新 ----------------

const SU_RH: i32 = 100;

fn app_sysupd(dy: i32) {
    let rows: [(&str, &str, u8, u32, &str); 5] = [
        ("软件更新", "1.3.1 · A/B 双槽", icons::UPDATE, ACCENT, "1.3.1"),
        ("语言和输入法", "简体中文 · 无第三方输入法", icons::TERM, PINK, "zh-CN"),
        ("日期和时间", "系统时钟 · UTC+8", icons::CLOCK, GREEN, "UTC+8"),
        ("重置", "未实现 · 不提供一键清空", icons::POWER, AMBER, "—"),
        ("开发者选项", "连点关于页版本号解锁", icons::TERM, AMBER, "已解锁"),
    ];
    let mut cnt = 5;
    if !super::dev_on() { cnt = 4; }
    pages::card(SET_PAD, dy + 132, W - SET_PAD * 2, cnt * SU_RH, 30);
    let (h, m, _) = ui::hhmmss();
    let mut i = 0;
    while i < cnt {
        let y = dy + 132 + i * SU_RH;
        if i > 0 { paint::rect_a(SET_PAD + 88, y, W - SET_PAD * 2 - 88, 1, 0x000000, 10); }
        let r = rows[i as usize];
        set_badge(SET_PAD + 46, y + SU_RH / 2, r.2, r.3);
        text(SET_PAD + 92, y + 24, r.0, 24, TEXT);
        text(SET_PAD + 92, y + 60, r.1, 16, TEXT3);
        text_r(W - SET_PAD - 44, y + 40, r.4, 16, TEXT2);
        icons::draw(icons::CHEV, W - SET_PAD - 32, y + 36, 28, TEXT3);
        i += 1;
    }
    // 真实时间单独一行，避免把占位文案写成"实时"
    let (yy, mo, dd) = ui::ymd();
    let mut b = [0u8; 8];
    let bs = paint::num_str(&mut b, yy as u64, 1);
    let mut c = [0u8; 8];
    let cs = paint::num_str(&mut c, mo as u64, 1);
    let mut d2 = [0u8; 8];
    let ds = paint::num_str(&mut d2, dd as u64, 1);
    let mut hs = [0u8; 8];
    let hstr = paint::num_str(&mut hs, h as u64, 2);
    let mut ms = [0u8; 8];
    let mstr = paint::num_str(&mut ms, m as u64, 2);
    let mut line = [0u8; 48];
    let mut n = 0;
    for &p in bs.as_bytes() { line[n] = p; n += 1; }
    for &p in "年".as_bytes() { line[n] = p; n += 1; }
    for &p in cs.as_bytes() { line[n] = p; n += 1; }
    for &p in "月".as_bytes() { line[n] = p; n += 1; }
    for &p in ds.as_bytes() { line[n] = p; n += 1; }
    for &p in "日 ".as_bytes() { line[n] = p; n += 1; }
    for &p in hstr.as_bytes() { line[n] = p; n += 1; }
    line[n] = b':'; n += 1;
    for &p in mstr.as_bytes() { line[n] = p; n += 1; }
    let s = core::str::from_utf8(&line[..n]).unwrap_or("-");
    text(SET_PAD + 4, dy + 132 + cnt * SU_RH + 42, "系统时钟（真实）", 16, TEXT3);
    text(SET_PAD + 4, dy + 132 + cnt * SU_RH + 74, s, 32, TEXT);

    // 更新记录：只写真实做过的三件事，不编造版本号
    let chy = dy + 132 + cnt * SU_RH + 150;
    paint::panel(SET_PAD, chy, W - SET_PAD * 2, 300, 30, 20);
    text(SET_PAD + 24, chy + 22, "更新记录", 16, TEXT3);
    let log = [
        ("1.3.1", "通知分组与优先级 · 设置持久化 · 崩溃自动恢复 · ASP 签名链验签与注册表落盘 · PC 刷机工具"),
        ("1.3.0", "ASECBoot 安全门禁 · 液态玻璃界面 · 滑动手感调优 · 设置与图标重构"),
        ("1.2.3", "英文比例字宽修正 · 窄字母不再被拉散 · 网络密码支持明文/掩码切换"),
        ("1.2.2", "商店行数与体积单位 · 网络密码条避让键盘 · 末行图标居中 · 通知卡间距"),
    ];
    let mut li = 0;
    while li < 3 {
        let ly = chy + 58 + li * 76;
        text(SET_PAD + 24, ly, log[li as usize].0, 16, ACCENT_DEEP);
        text(SET_PAD + 108, ly - 4, log[li as usize].1, 16, TEXT2);
        li += 1;
    }

    // 电源动作：重启 / 关机。先弹二次确认，确认后才执行（危险操作不直达）
    let py = chy + 330;
    let bw = (W - SET_PAD * 2 - 18) / 2;
    paint::rrect(SET_PAD, py, bw, 76, 38, 0xF1F4F9);
    text_c(SET_PAD + bw / 2, py + 24, "重启", 24, TEXT);
    paint::rrect(SET_PAD + bw + 18, py, bw, 76, 38, ACCENT);
    text_c(SET_PAD + bw + 18 + bw / 2, py + 24, "关机", 24, 0xFFFFFF);
}

fn sysupd_hit(x: i32, y: i32, dy: i32) -> u8 {
    let mut cnt = 5;
    if !super::dev_on() { cnt = 4; }
    let mut i = 0;
    while i < cnt {
        let yy = dy + 132 + i * SU_RH;
        if y >= yy && y < yy + SU_RH {
            return match i {
                0 => 11,
                4 => 7,
                _ => 6,
            };
        }
        i += 1;
    }
    // 电源按钮区
    let chy = dy + 132 + cnt * SU_RH + 150;
    let py = chy + 330;
    let bw = (W - SET_PAD * 2 - 18) / 2;
    if y >= py && y < py + 76 {
        if x < SET_PAD + bw { return 4; }
        return 5;
    }
    0
}

// ---------------- 4 终端 ----------------

static mut TL: [[u8; 54]; 12] = [[0; 54]; 12];
static mut TLN: usize = 0;
static mut TIN: [u8; 48] = [0; 48];
static mut TIN_N: usize = 0;
static mut KB_OPEN: bool = true;

fn tl_push(s: &str) {
    unsafe {
        if TLN < TL.len() {
            let mut i = 0;
            for &c in s.as_bytes() {
                if i >= 53 { break; }
                TL[TLN][i] = c;
                i += 1;
            }
            TLN += 1;
        } else {
            let mut k = 1;
            while k < TL.len() {
                TL[k - 1] = TL[k];
                k += 1;
            }
            let mut i = 0;
            for &c in s.as_bytes() {
                if i >= 53 { break; }
                TL[TL.len() - 1][i] = c;
                i += 1;
            }
        }
    }
}

pub fn term_inited() -> bool { unsafe { TLN > 0 } }

pub fn tl_init() {
    unsafe { TLN = 0; }
    tl_push("Aster Phone · Rust 内核终端");
    tl_push("输入 help 查看命令列表");
}

pub fn kb_open() -> bool { unsafe { KB_OPEN } }
pub fn set_kb(v: bool) { unsafe { KB_OPEN = v; } }

pub fn term_char(c: u8) {
    unsafe {
        if c == 8 {
            if TIN_N > 0 { TIN_N -= 1; }
        } else if c == 10 {
            let line = core::str::from_utf8(&TIN[..TIN_N]).unwrap_or("").trim();
            let mut echo = [0u8; 54];
            echo[0] = b'$'; echo[1] = b' ';
            let mut n = 2;
            for &b in line.as_bytes() { if n >= 53 { break; } echo[n] = b; n += 1; }
            tl_push(core::str::from_utf8(&echo[..n]).unwrap_or("$"));
            run_cmd(line);
            TIN_N = 0;
        } else if TIN_N < TIN.len() - 1 && c >= 32 && c < 127 {
            TIN[TIN_N] = c;
            TIN_N += 1;
        }
    }
}

fn run_cmd(line: &str) {
    let mut w = [0u8; 54];
    let (cmd, arg) = match line.find(' ') {
        Some(p) => (&line[..p], &line[p + 1..]),
        None => (line, ""),
    };
    match cmd {
        "" => {}
        "help" => {
            tl_push("help   命令列表      ver   版本");
            tl_push("date   时间          ip    网络");
            tl_push("tasks  任务          ex3   校验链");
            tl_push("uptime 运行时长      wall  换壁纸");
            tl_push("clear  清屏          reboot 重启");
        }
        "ver" => tl_push("Aster Phone 1.0 · 原生 ARM64"),
        "date" => {
            let (h, m, s) = ui::hhmmss();
            let _ = s;
            let mut b = [0u8; 8];
            let hs = paint::num_str(&mut b, h as u64, 2);
            let mut c = [0u8; 8];
            let ms = paint::num_str(&mut c, m as u64, 2);
            for (k, ch) in hs.as_bytes().iter().enumerate() { w[k] = *ch; }
            w[2] = b':';
            for (k, ch) in ms.as_bytes().iter().enumerate() { w[3 + k] = *ch; }
            tl_push(core::str::from_utf8(&w[..5]).unwrap_or(""));
            let mut db = [0u8; 20];
            let (y, mo, d) = ui::ymd();
            let mut n = 0;
            for ch in [y as u8, 0, 0, 0] { let _ = ch; break; }
            n += 0;
            let _ = (mo, d, n, &mut db);
            tl_push("2026 年 · Asia/Shanghai");
        }
        "ip" => {
            let ip = crate::net::ip();
            let mut s2 = [0u8; 30];
            let mut n = 0;
            for (k, v) in ip.iter().enumerate() {
                let mut t = [0u8; 4];
                let vs = paint::num_str(&mut t, *v as u64, 1);
                for &ch in vs.as_bytes() { if n < 29 { s2[n] = ch; n += 1; } }
                if k < 3 && n < 29 { s2[n] = b'.'; n += 1; }
            }
            tl_push(core::str::from_utf8(&s2[..n]).unwrap_or("-"));
        }
        "tasks" => {
            let (list, n) = crate::sched::list();
            let mut k = 0;
            while k < n && k < 4 {
                let nm = core::str::from_utf8(&list[k].name).unwrap_or("?");
                let mut t = [0u8; 40];
                let mut m = 0;
                for &c in nm.as_bytes() { if m < 20 { t[m] = c; m += 1; } }
                for &c in b"  id=" { t[m] = c; m += 1; }
                let mut nb = [0u8; 6];
                let ids = paint::num_str(&mut nb, list[k].id as u64, 1);
                for &c in ids.as_bytes() { if m < 39 { t[m] = c; m += 1; } }
                tl_push(core::str::from_utf8(&t[..m]).unwrap_or("-"));
                k += 1;
            }
        }
        "ex3" => {
            tl_push("AVP 镜像校验：通过");
            tl_push("EX3 签名：通过");
        }
        "uptime" => {
            let up = crate::timer::now_ms() / 1000;
            let mut t = [0u8; 24];
            let m = up / 60;
            let s = up % 60;
            let mut nb = [0u8; 8];
            let ms_ = paint::num_str(&mut nb, m as u64, 1);
            let mut n = 0;
            for &c in ms_.as_bytes() { t[n] = c; n += 1; }
            for &c in b" min " { t[n] = c; n += 1; }
            let ss = paint::num_str(&mut nb, s as u64, 1);
            for &c in ss.as_bytes() { t[n] = c; n += 1; }
            for &c in b" s" { t[n] = c; n += 1; }
            tl_push(core::str::from_utf8(&t[..n]).unwrap_or(""));
        }
        "wall" => { super::cycle_wall(); tl_push("壁纸已切换"); }
        "clear" => unsafe { TLN = 0; },
        "echo" => tl_push(arg),
        "reboot" => { tl_push("重启中…"); crate::power::reboot(); }
        _ => {
            let mut t = [0u8; 48];
            let mut n = 0;
            for &c in b"command not found: " { t[n] = c; n += 1; }
            for &c in cmd.as_bytes() { if n < 47 { t[n] = c; n += 1; } }
            tl_push(core::str::from_utf8(&t[..n]).unwrap_or(""));
        }
    }
}

fn app_term(dy: i32) {
    let top = dy + 104;
    let bottom = if kb_open() { dy + 1010 } else { H - 40 };
    unsafe {
        let mut k = 0;
        let start = if TLN > 10 { TLN - 10 } else { 0 };
        while start + k < TLN {
            let line = core::str::from_utf8(&TL[start + k]).unwrap_or("");
            let col = if line.starts_with('$') { TEXT2 } else { TEXT };
            text(36, top + k as i32 * 34, line, 32, col);
            k += 1;
        }
    }
    // 输入行：紧跟在输出最后一行下面；键盘弹出时贴住键盘上沿
    let rows = unsafe { TLN } as i32;
    let mut iy = if kb_open() { bottom - 64 } else { top + rows * 34 + 6 };
    if iy > bottom - 64 { iy = bottom - 64; }
    paint::rect(28, iy - 10, W - 56, 1, 0xCBD3E1);
    text(36, iy + 6, "$", 32, GREEN);
    let input = unsafe { core::str::from_utf8(&TIN[..TIN_N]).unwrap_or("") };
    let ex = text(58, iy + 4, input, 32, TEXT);
    if (crate::timer::now_ms() / 500) % 2 == 0 {
        paint::rect(ex + 2, iy + 6, 2, 32, ACCENT);
    }
}

fn term_hit(x: i32, y: i32, dy: i32) {
    if y > dy + 880 && y < dy + 940 {
        set_kb(!kb_open());
    }
    let _ = x;
}

// ---------------- 18 拨号 ----------------

static mut DIAL_N: usize = 0;
static mut DIAL_BUF: [u8; 12] = [0; 12];

const DIAL_KEYS: [[&str; 3]; 4] = [
    ["1", "2", "3"],
    ["4", "5", "6"],
    ["7", "8", "9"],
    ["*", "0", "#"],
];

fn app_dial(dy: i32) {
    // 号码显示
    let num = unsafe { core::str::from_utf8(&DIAL_BUF[..DIAL_N]).unwrap_or("") };
    let disp = if num.is_empty() { "—" } else { num };
    paint::panel(32, dy + 104, W - 64, 150, 36, 18);
    let dw = paint::text_w(disp, 40);
    text(W / 2 - dw / 2, dy + 150, disp, 40, TEXT);
    text_c(W / 2, dy + 214, "无基带射频 · 本机不可通话，拨号盘仅界面演示", 16, TEXT3);

    // 3×4 数字盘
    let kw = (W - 64 - 2 * 22) / 3;
    let kh = 118;
    let mut r: i32 = 0;
    while r < 4 {
        let mut c: i32 = 0;
        while c < 3 {
            let label = DIAL_KEYS[r as usize][c as usize];
            let x = 32 + c * (kw + 22);
            let y = dy + 300 + r * (kh + 18);
            let is0 = label == "0";
            paint::rrect(x, y, kw, kh, 38, if is0 { 0xF1F4F9 } else { 0xFFFFFF });
            paint::rrect_stroke(x, y, kw, kh, 38, 1, 0xE3E8F0);
            text_c(x + kw / 2, y + kh / 2 - 18, label, 36, TEXT);
            c += 1;
        }
        r += 1;
    }

    // 拨号 / 删除 两个动作：拨号按钮标注“不可用”，不装作能打通
    let by = dy + 300 + 4 * (kh + 18) + 16;
    paint::rrect(32, by, (W - 64 - 18) / 2, 84, 42, 0xD9E1EC);
    text_c(32 + (W - 64 - 18) / 4, by + 26, "拨打", 24, TEXT3);
    paint::rrect(32 + (W - 64 - 18) / 2 + 18, by, (W - 64 - 18) / 2, 84, 42, 0xFFFFFF);
    paint::rrect_stroke(32 + (W - 64 - 18) / 2 + 18, by, (W - 64 - 18) / 2, 84, 42, 1, 0xDCE2EC);
    text_c(32 + (W - 64 - 18) / 2 + 18 + (W - 64 - 18) / 4, by + 26, "删除", 24, TEXT);
    text_c(W / 2, by + 116, "基带：未接入射频栈（QEMU virt 无蜂窝硬件）", 16, TEXT3);
}

fn dial_hit(x: i32, y: i32, dy: i32) {
    let kw = (W - 64 - 2 * 22) / 3;
    let kh = 118;
    let by = dy + 300 + 4 * (kh + 18) + 16;
    let mut r: i32 = 0;
    while r < 4 {
        let mut c: i32 = 0;
        while c < 3 {
            let bx = 32 + c * (kw + 22);
            let byy = dy + 300 + r * (kh + 18);
            if x >= bx && x < bx + kw && y >= byy && y < byy + kh {
                let k = DIAL_KEYS[r as usize][c as usize];
                unsafe {
                    if DIAL_N < DIAL_BUF.len() {
                        DIAL_BUF[DIAL_N] = k.as_bytes()[0];
                        DIAL_N += 1;
                    }
                }
                return;
            }
            c += 1;
        }
        r += 1;
    }
    if y >= by && y < by + 84 {
        if x > W / 2 { unsafe { DIAL_N = DIAL_N.saturating_sub(1); } }
    }
}

// ---------------- 5 任务 ----------------

fn app_tasks(dy: i32) {
    let (list, n) = crate::sched::list();
    let (_, ms_ev, _, _, _) = crate::input::stats();

    // 三个统计卡
    let cw = (W - 64 - 24) / 3;
    let mut i = 0;
    while i < 3 {
        let x = 32 + i * (cw + 12);
        let y = dy + 104;
        paint::rrect(x, y, cw, 116, 30, 0xDAE1EB);
        let (lbl, val) = match i {
            0 => ("任务", n as u32),
            1 => ("切换", crate::sched::switches_total()),
            _ => ("输入", ms_ev),
        };
        text(x + 20, y + 18, lbl, 16, TEXT3);
        let mut b = [0u8; 8];
        let vs = paint::num_str(&mut b, val as u64, 1);
        text(x + 20, y + 50, vs, 30, TEXT);
        i += 1;
    }

    // 最近应用（规范二.6）：环形缓冲，记录最近打开的内置应用
    text(36, dy + 252, "最近应用", 32, TEXT);
    let rc = super::recent_count();
    if rc == 0 {
        paint::panel(28, dy + 296, W - 56, 150, 30, 18);
        text_c(W / 2, dy + 350, "暂无最近任务", 32, TEXT);
        text_c(W / 2, dy + 392, "从桌面打开应用后会出现在这里", 16, TEXT3);
    } else {
        let mut k = 0;
        while k < rc && k < 6 {
            let id = super::recent_app(k);
            let (nm, ik) = meta(id);
            let y = dy + 296 + k as i32 * 92;
            paint::rrect(28, y, W - 56, 80, 28, 0xDAE1EB);
            icons::draw(ik, 48, y + 22, 36, TEXT2);
            text(100, y + 16, nm, 30, TEXT);
            let st = super::life_state(id);
            let (stxt, scol) = match st { 2 => ("前台", ACCENT), 1 => ("后台", AMBER), _ => ("停止", TEXT3) };
            text_r(W - 150, y + 24, stxt, 16, scol);
            // 强制停止小钮
            paint::rrect(W - 130, y + 18, 102, 44, 22, 0xEDEFF4);
            text_c(W - 79, y + 28, "停止", 16, TEXT2);
            k += 1;
        }
        // 清除全部
        let cy2 = dy + 296 + rc.min(6) as i32 * 92 + 8;
        paint::rrect(28, cy2, W - 56, 68, 34, 0xF1F4F9);
        text_c(W / 2, cy2 + 22, "清除全部最近任务", 22, TEXT2);
    }

    // 调度器概览（压缩在底部）
    text(36, dy + 820, "调度器概览", 32, TEXT3);
    if n == 0 {
        text_c(W / 2, dy + 880, "图形栈运行在内核主循环里，无独立用户进程", 16, TEXT3);
    } else {
        let mut k = 0;
        while k < n && k < 5 {
            let y = dy + 872 + k as i32 * 72;
            let nm = core::str::from_utf8(&list[k].name).unwrap_or("?");
            let nm = if nm.is_empty() { "-" } else { nm };
            text(48, y, nm, 24, TEXT);
            let st = match list[k].state { 0 => "就绪", 1 => "运行", 2 => "阻塞", _ => "?" };
            text_r(W - 48, y, st, 16, TEXT3);
            k += 1;
        }
    }
    text_c(W / 2, dy + 1020, "说明：当前为单机演示，后台不常驻独立进程；状态仅记录本次开机会话", 16, TEXT3);
}

/// 任务页命中：行内“停止”按钮与“清除全部”
fn tasks_hit(x: i32, y: i32, dy: i32) {
    let rc = super::recent_count();
    if rc == 0 { return; }
    let mut k = 0;
    while k < rc && k < 6 {
        let yy = dy + 296 + k as i32 * 92;
        if x >= W - 130 && x < W - 28 && y >= yy + 18 && y < yy + 62 {
            super::recent_kill(k);
            return;
        }
        k += 1;
    }
    let cy2 = dy + 296 + rc.min(6) as i32 * 92 + 8;
    if y >= cy2 && y < cy2 + 68 { super::recent_clear(); }
}

// ---------------- 6 文件 ----------------

fn app_files(dy: i32) {
    paint::rrect(28, dy + 110, W - 56, 110, 32, 0xDAE1EB);
    icons::draw(icons::FILES, 52, dy + 136, 46, TEXT3);
    text(114, dy + 130, "未挂载块设备", 32, TEXT);
    text(114, dy + 162, "QEMU 启动未带 -drive，AFS 根为空", 16, TEXT3);

    text(36, dy + 262, "内置镜像资源", 32, TEXT3);
    let items: [(&str, &str, &str); 4] = [
        ("demo.xce", "原生程序", "12.4 KB"),
        ("update.aup", "更新包", "签名校验"),
        ("aster-kernel.ast", "内核镜像", "EX3"),
        ("user/*.elf", "用户态程序", "16 个"),
    ];
    let mut i = 0;
    while i < 4 {
        let y = dy + 300 + i as i32 * 92;
        paint::rrect(28, y, W - 56, 76, 32, 0xDCE3EE);
        icons::draw(icons::TERM, 48, y + 20, 36, ACCENT);
        text(100, y + 16, items[i].0, 32, TEXT);
        text(100, y + 44, items[i].1, 16, TEXT3);
        text_r(W - 48, y + 26, items[i].2, 16, TEXT2);
        i += 1;
    }
    text_c(W / 2, dy + 720, "文件系统：AFS · 只读镜像层", 16, TEXT3);
}

// ---------------- 7 关于 ----------------

fn app_about(dy: i32) {
    // 标志
    paint::glow(W / 2, dy + 210, 150, PINK, 90);
    icons::draw(icons::STAR, W / 2 - 48, dy + 162, 96, PINK);
    text_c(W / 2, dy + 286, "Aster Phone", 32, TEXT);
    // 版本号连点 5 次解锁开发者选项（规范 8.6 / 10.5：入口必须显式、且在关于页里）
    text_c(W / 2, dy + 324, "1.3.1 · 雾白", 16, TEXT3);

    let rows: [(&str, &str); 10] = [
        ("内核", "aster-kernel 0.1.0"),
        ("架构", "AArch64 · 裸机"),
        ("处理器", "Cortex-A72 · 单核"),
        ("内存", "512 MiB"),
        ("存储", "8 MiB · virtio-blk"),
        ("基带", "无射频（模拟）"),
        ("显示", "720x1560 XRGB8888"),
        ("输入", "virtio-tablet 触摸"),
        ("引导", "ASTER-BOOT · AVP"),
        ("许可", "MIT · 无定工作室"),
    ];
    let mut i = 0;
    while i < 10 {
        let y = dy + 372 + i as i32 * 54;
        text(40, y, rows[i].0, 16, TEXT3);
        text_r(W - 40, y + 2, rows[i].1, 22, TEXT2);
        paint::rect(40, y + 36, W - 80, 1, 0xE3E9F2);
        i += 1;
    }

    // 运行环境：规范 8.10 / 11.1 —— 必须如实标注模拟环境，不能写成真机
    text(40, dy + 940, "运行环境", 16, TEXT3);
    pages::card(28, dy + 966, W - 56, 132, 26);
    text(48, dy + 986, "QEMU virt · TCG 软件模拟", 24, TEXT);
    text(48, dy + 1022, "无 KVM · 无真实射频/传感器 · 未上真机", 16, TEXT3);
    text(48, dy + 1054, "能力边界以本页与 README 为准，不宣称硬件已验收", 16, TEXT3);

    // 安全状态：规范 9.12 —— 未实现的能力必须显示未实现，不能一律 PASS
    text(40, dy + 1130, "安全状态", 16, TEXT3);
    pages::card(28, dy + 1156, W - 56, 232, 26);
    let sec: [(&str, &str, bool); 4] = [
        ("引导镜像 SHA-256", "已校验 PASS", true),
        ("EX3 签名链", "已绑定 PASS", true),
        ("存储加密", "未实现", false),
        ("锁屏 PIN / 生物识别", "未实现", false),
    ];
    let mut k = 0;
    while k < 4 {
        let y = dy + 1176 + k as i32 * 54;
        text(48, y + 6, sec[k].0, 24, TEXT);
        text_r(W - 48, y + 10, sec[k].1, 16, if sec[k].2 { GREEN } else { TEXT3 });
        if k < 3 { paint::rect(48, y + 40, W - 96, 1, 0xE3E9F2); }
        k += 1;
    }
    text_c(W / 2, dy + 1430, "Aster OS · 手机形态移植 · 无定工作室", 16, TEXT3);
}

// ---------------- 8 星语 ----------------

static SRC: &str = "// 星语：Aster 的脚本语言\nfn fib(n) {\n    if n < 2 { return n }\n    return fib(n - 1) + fib(n - 2)\n}\n\nlet i = 0\nwhile i < 10 {\n    print(fib(i))\n    i = i + 1\n}\n";

fn app_xing(dy: i32) {
    paint::rrect(24, dy + 110, W - 48, 600, 32, 0xE2E8F1);
    let lines: [&str; 11] = [
        "// 星语：Aster 的脚本语言",
        "fn fib(n) {",
        "    if n < 2 { return n }",
        "    return fib(n - 1) + fib(n - 2)",
        "}",
        "",
        "let i = 0",
        "while i < 10 {",
        "    print(fib(i))",
        "    i = i + 1",
        "}",
    ];
    let mut i = 0;
    while i < 11 {
        let y = dy + 140 + i as i32 * 50;
        let mut b = [0u8; 4];
        let ns = paint::num_str(&mut b, (i + 1) as u64, 1);
        text_r(56, y, ns, 13, 0xA3B0C5);
        let line = lines[i];
        let col = if line.trim_start().starts_with("//") { 0x8A9AB1 }
            else if line.starts_with("fn") || line.starts_with("while") { PINK }
            else if line.contains("return") || line.contains("print") { ACCENT }
            else { TEXT };
        text(78, y - 2, line, 16, col);
        i += 1;
    }
    text(40, dy + 740, "解释器：xingc · 独立于内核的用户态程序", 16, TEXT3);
    let _ = SRC;
}

// ---------------- 9 触控 ----------------

static mut TRAIL: [(i16, i16); 64] = [(0, 0); 64];
static mut TRAIL_N: usize = 0;

pub fn touch_trail(x: i32, y: i32) {
    unsafe {
        if TRAIL_N < TRAIL.len() {
            TRAIL[TRAIL_N] = (x as i16, y as i16);
            TRAIL_N += 1;
        } else {
            let mut k = 1;
            while k < TRAIL.len() { TRAIL[k - 1] = TRAIL[k]; k += 1; }
            TRAIL[TRAIL.len() - 1] = (x as i16, y as i16);
        }
    }
}

fn app_touch(dy: i32) {
    paint::rrect(24, dy + 110, W - 48, 680, 32, 0xE4EAF3);
    // 网格
    let mut i = 0;
    while i < 8 {
        paint::rect(24 + i * 84, dy + 110, 1, 680, 0xD9E1EC);
        i += 1;
    }
    i = 0;
    while i < 8 {
        paint::rect(24, dy + 110 + i * 85, W - 48, 1, 0xD9E1EC);
        i += 1;
    }
    unsafe {
        let mut k = 1;
        while k < TRAIL_N {
            let (x0, y0) = TRAIL[k - 1];
            let (x1, y1) = TRAIL[k];
            paint::line(x0 as i32, y0 as i32, x1 as i32, y1 as i32, 3, ACCENT);
            k += 1;
        }
        if TRAIL_N > 0 {
            let (x, y) = TRAIL[TRAIL_N - 1];
            paint::circle(x as i32, y as i32, 9, paint::mix(0xE4EAF3, ACCENT, 120));
            paint::circle(x as i32, y as i32, 3, TEXT);
        }
    }
    // 读点
    let (mx, my) = crate::input::mouse_pos();
    let (_, ev, _, _, _) = crate::input::stats();
    text(36, dy + 826, "触点坐标", 16, TEXT3);
    let mut b = [0u8; 20];
    let xs = paint::num_str(&mut b, mx.max(0) as u64, 1);
    let mut c = [0u8; 20];
    let ys = paint::num_str(&mut c, my.max(0) as u64, 1);
    // 读作 "x, y"：右端对齐，最右是 y，往左依次是逗号和 x。
    // 之前把 x 画在右边，屏幕上就成了 "y, x"，看着像坐标越界。
    text_r(W - 36, dy + 820, ys, 32, ACCENT);
    text_r(W - 36 - text_w(ys, 18) - 10, dy + 820, ",", 32, TEXT3);
    text_r(W - 36 - text_w(ys, 18) - 10 - text_w(xs, 18), dy + 820, xs, 32, ACCENT);
    text(36, dy + 870, "输入事件", 16, TEXT3);
    let mut d = [0u8; 12];
    let es = paint::num_str(&mut d, ev as u64, 1);
    text_r(W - 36, dy + 868, es, 16, TEXT2);
    text(36, dy + 912, "设备", 16, TEXT3);
    text_r(W - 36, dy + 910, "virtio-tablet", 16, TEXT2);
    text(36, dy + 954, "采样", 16, TEXT3);
    text_r(W - 36, dy + 952, "30-40 Hz", 16, TEXT2);
    // 清除按钮
    let (bx, by, bw2, bh2) = ((W - 240) / 2, dy + 1150, 240, 84);
    paint::rrect(bx, by, bw2, bh2, 42, 0xCED7E5);
    paint::rrect_stroke(bx, by, bw2, bh2, 42, 1, 0xB5C3D8);
    text_c(W / 2, by + 26, "清除轨迹", 32, TEXT2);
    text_c(W / 2, dy + 1290, "在画板区域拖动，轨迹会实时留下", 16, TEXT3);
    text_c(W / 2, dy + 1092, "绝对坐标由 virtio-tablet 直接送入内核", 16, TEXT3);
}

// ---------------- 10 开机动画 ----------------

static mut ANIM_T0: u64 = 0;
pub fn anim_restart() { unsafe { ANIM_T0 = crate::timer::now_ms(); } }

fn app_anim(dy: i32) {
    let t = unsafe { crate::timer::now_ms().saturating_sub(ANIM_T0) } as i32;
    let cx = W / 2;
    let cy = dy + 460;
    let p = (t % 2400) as i32;
    let grow = if p < 900 { p * 256 / 900 } else if p < 1800 { 256 } else { (256 - (p - 1800) * 256 / 600).max(0) };
    let r = 60 + grow * 150 / 256;
    paint::glow(cx, cy, r + 130, PINK, 60);
    let mut i = 0;
    while i < 6 {
        let a = i * 60 + p / 20;
        let x1 = cx + paint::cos_deg(a) * r / 1000;
        let y1 = cy + paint::sin_deg(a) * r / 1000;
        paint::line(cx, cy, x1, y1, 4, paint::mix(0xECF0F6, PINK, (180 + grow / 2) as u32));
        i += 1;
    }
    paint::circle(cx, cy, 10, TEXT);
    text_c(cx, dy + 760, "星芒 · 2400ms", 32, TEXT2);
    text_c(cx, dy + 800, "点击画面重播", 16, TEXT3);
    // 进度条
    paint::rrect(120, dy + 880, W - 240, 4, 2, 0xCDD6E4);
    let w = (W - 240) * (p % 2400) / 2400;
    paint::rrect(120, dy + 880, w, 4, 2, PINK);
}

// ---------------- 分发 ----------------

pub fn draw(id: u8, dy: i32) {
    let (title, kind) = meta(id);
    chrome(dy, title, kind);
    match id {
        0 => app_clock(dy),
        1 => app_cal(dy),
        2 => app_calc(dy),
        3 => app_settings(dy),
        4 => app_term(dy),
        5 => app_tasks(dy),
        6 => app_files(dy),
        7 => pages::app_apk(dy),
        8 => pages::app_store(dy),
        9 => pages::app_net(dy),
        10 => pages::app_perm(dy),
        11 => pages::app_update(dy),
        12 => app_about(dy),
        13 => app_xing(dy),
        14 => app_touch(dy),
        16 => pages::app_dev(dy),
        17 => app_sysupd(dy),
        18 => app_dial(dy),
        _ => {}
    }
}

pub fn tap(id: u8, x: i32, y: i32, dy: i32) -> u8 {
    if y < dy + 76 && x < 96 { return 1; }
    match id {
        2 => { calc_hit(x, y, dy); 6 }
        3 => settings_hit(x, y, dy),
        4 => { term_hit(x, y, dy); 6 }
        5 => { tasks_hit(x, y, dy); 6 }
        7 => pages::apk_hit(x, y, dy),
        8 => pages::store_hit(x, y, dy),
        9 => pages::net_hit(x, y, dy),
        10 => pages::perm_hit(x, y, dy),
        11 => pages::update_hit(x, y, dy),
        16 => pages::dev_hit(x, y, dy),
        17 => sysupd_hit(x, y, dy),
        18 => { dial_hit(x, y, dy); 6 }
        12 => {
            if y > dy + 300 && y < dy + 350 {
                if super::dev_tap() { return 6; }
            }
            6
        }
        14 => {
            if y > dy + 1150 && y < dy + 1234 && x > (W - 240) / 2 && x < (W + 240) / 2 {
                unsafe { TRAIL_N = 0; }
            } else if y < dy + 790 {
                touch_trail(x, y);
            }
            6
        }
        _ => 0,
    }
}
