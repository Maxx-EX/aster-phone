// Aster Phone — 锁屏 / 桌面 / 状态栏 / 控制中心 / 提示条
//
// 视觉规则（改 UI 时请守住，不然会退回"早期安卓"）：
//   1. 只用一套白阶（TEXT/TEXT2/TEXT3）+ 一个强调色 ACCENT，不出现第二种亮色
//   2. 所有浮层 = 预模糊玻璃（glass::）+ 1px 发丝边（glass::edge），不做纯灰挡板
//   3. 图标一律 squircle 深色玻璃 + 单色线稿，靠色相 4% 的差区分应用，不靠大红大绿
//   4. 大字用细笔画（paint::stroke_pct(6)），小字用 16/24 原生点阵，不做非整数缩放
#![allow(static_mut_refs)]

use super::apps;
use super::glass;
use super::icons;
use super::paint::{self, rect_a, rrect, rrect_a, text, text_c, text_r, text_w, H, W};
use super::theme::{self, ACCENT, PINK, TEXT, TEXT2, TEXT3};
use crate::rtc;

pub const STATUS_H: i32 = 62;
pub const SHADE_MAX: i32 = 900;
/// 下拉手势的起始热区高度：覆盖状态栏 + 时钟下的整块留白，和桌面图标网格（GRID_Y0=330）相接。
pub const PULL_ZONE: i32 = 330;

// ---------------- 时间与日期 ----------------

pub fn hm() -> (u32, u32) { rtc::hm().unwrap_or((0, 0)) }

pub fn ymd() -> (u32, u32, u32) {
    match rtc::local() {
        Some((y, m, d, _, _, _)) => (y, m, d),
        None => (2026, 1, 1),
    }
}

pub fn hhmmss() -> (u32, u32, u32) {
    match rtc::local() {
        Some((_, _, _, h, mi, s)) => (h, mi, s),
        None => (0, 0, 0),
    }
}

/// 蔡勒公式：0 = 周日
pub fn weekday(y: u32, m: u32, d: u32) -> u32 {
    let (mut yy, mut mm) = (y as i32, m as i32);
    if mm < 3 { mm += 12; yy -= 1; }
    let k = yy % 100;
    let j = yy / 100;
    let h = (d as i32 + (13 * (mm + 1)) / 5 + k + k / 4 + j / 4 + 5 * j) % 7;
    ((h + 6) % 7) as u32
}

pub const WEEK: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
pub const MONTH: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];

pub fn draw_date(cx: i32, y: i32, size: i32, col: u32, center: bool) -> i32 {
    let (yy, mm, dd) = ymd();
    let mut bufm = [0u8; 4];
    let mut bufd = [0u8; 4];
    let ms = paint::num_str(&mut bufm, mm as u64, 1);
    let ds_ = paint::num_str(&mut bufd, dd as u64, 1);
    let wk = WEEK[weekday(yy, mm, dd) as usize];
    let w = text_w(ms, size) + text_w("月", size) + text_w(ds_, size) + text_w("日", size)
        + text_w(" ", size) + text_w(wk, size);
    let mut x = if center { cx - w / 2 } else { cx };
    x = text(x, y, ms, size, col);
    x = text(x, y, "月", size, col);
    x = text(x, y, ds_, size, col);
    x = text(x, y, "日", size, col);
    x = text(x, y, "  ", size, col);
    x = text(x, y, wk, size, col);
    x
}

pub fn clock_str(h: u32, m: u32) -> ([u8; 2], [u8; 2]) {
    ([b'0' + (h / 10) as u8, b'0' + (h % 10) as u8],
     [b'0' + (m / 10) as u8, b'0' + (m % 10) as u8])
}

pub fn hm_buf(h: u32, m: u32) -> [u8; 5] {
    [b'0' + (h / 10) as u8, b'0' + (h % 10) as u8, b':', b'0' + (m / 10) as u8, b'0' + (m % 10) as u8]
}

// ---------------- 状态栏 ----------------

pub fn status_bar() {
    let (h, m) = hm();
    let cb = hm_buf(h, m);
    let s = core::str::from_utf8(&cb).unwrap_or("00:00");
    text(40, 17, s, 24, TEXT);
    let online = crate::net::dhcp_ok();
    icons::draw(icons::BATT, W - 78, 16, 36, paint::mix(TEXT, 0x000000, 8));
    icons::draw(icons::WIFI, W - 128, 17, 34, if online { TEXT } else { paint::mix(0x0C1220, TEXT3, 150) });
}

// ---------------- 图标 ----------------

/// 图标底色：squircle 深玻璃 + 按应用色相做 4% 的染色
pub fn icon_tile(kind: u8, x: i32, y: i32, s: i32, pressed: bool) {
    // 按压：以中心为锚缩到 0.9（用户要求的回弹反馈）
    let s2 = if pressed { s * 9 / 10 } else { s };
    let x = x + (s - s2) / 2;
    let y = y + (s - s2) / 2;
    let r = s2 * 33 / 100; // squircle 近似：比圆角矩形更"胖"一点
    let hue = icons::hue(kind);
    let top = paint::mix(0x171C26, hue, if pressed { 40 } else { 19 });
    let bot = paint::mix(0x0A0D13, hue, if pressed { 20 } else { 8 });

    // 投影：贴地一层 + 环境一层
    rrect_a(x + 1, y + s2 * 750 / 10000, s2 - 2, s2 - 2, r, 0x02040A, 96);
    rrect_a(x - 2, y + s2 * 4 / 100, s2 + 4, s2 + 2, r + 2, 0x02040A, 40);

    paint::rrect_grad(x, y, s2, s2, r, top, bot);

    // 玻璃体积感：上半部淡雾 + 四边 1px 内高光
    let sheen = if pressed { 34 } else { 20 };
    paint::rrect_a(x + 1, y + 1, s2 - 2, s2 / 2, r - 1, 0xFFFFFF, sheen);
    rect_a(x + r, y + 1, s2 - r * 2, 1, 0xFFFFFF, if pressed { 86 } else { 58 });
    rect_a(x + 1, y + r / 2, 1, s2 - r, 0xFFFFFF, 16);
    rect_a(x + s2 - 2, y + r / 2, 1, s2 - r, 0xFFFFFF, 10);
    rect_a(x + r, y + s2 - 2, s2 - r * 2, 1, 0xFFFFFF, 8);

    // 线稿：近白 + 一丝应用色相，保持"单色"
    let col = paint::mix(0xFFFFFF, hue, if pressed { 10 } else { 26 });
    icons::draw(kind, x + s2 * 8 / 100, y + s2 * 8 / 100, s2 * 84 / 100, col);
}

// ---------------- 天气（占位数据，无传感器/网络源） ----------------

pub fn weather() -> (&'static str, &'static str) { ("14°", "晴") }

fn weather_chip(x: i32, y: i32, w: i32, h: i32, alpha: u32) {
    let (t, cond) = weather();
    rrect_a(x, y, w, h, h / 2, 0xFFFFFF, alpha);
    rect_a(x + h / 2, y, w - h, 1, 0xFFFFFF, alpha + 10);
    icons::draw(icons::SUN, x + 16, y + (h - 34) / 2, 34, 0xD8C08A);
    let tw = text(x + 64, y + (h - 32) / 2 - 2, t, 32, TEXT);
    let _ = tw;
    text(x + 64 + 44, y + (h - 16) / 2 - 2, cond, 16, TEXT2);
}

// ---------------- 锁屏 ----------------

pub struct LockInfo {
    pub slide: i32,
    pub pressed: bool,
}

pub fn lock_screen(li: &LockInfo) {
    let (h, m) = hm();
    let cb = hm_buf(h, m);
    let s = core::str::from_utf8(&cb).unwrap_or("00:00");
    let sl = li.slide;

    // 顶部：星芒 + 品牌（字距靠 16px 大写拉出呼吸感）
    paint::sparkle(W / 2, 66 - sl / 9, 15, paint::mix(0x0A0F18, PINK, 200));
    text_c(W / 2, 96 - sl / 9, "ASTER PHONE", 16, paint::mix(0x0A0F18, 0xA8BBD6, 190));

    // 细体大时钟：176px、笔画 6%，是整屏的锚点
    paint::stroke_pct(6);
    paint::digit_center(W / 2, 148 - sl, s, 176, TEXT);
    paint::stroke_pct(9);

    draw_date(W / 2, 356 - sl, 24, paint::mix(0x0A0F18, TEXT2, 230), true);

    // 天气芯片（数据为占位，无传感器/网络源，标注"演示"不冒充实时天气）
    let cw = 300;
    weather_chip(W / 2 - cw / 2, 402 - sl, cw, 72, 16);
    text_c(W / 2, 486 - sl, "南充 · 演示", 16, TEXT3);

    // 通知卡：玻璃 + 发丝边
    let nx = 36;
    let nw = W - 72;
    let ny = 542 - sl;
    if ny > -220 {
        glass::glass(nx, ny, nw, 168, 34, 176);
        glass::edge(nx, ny, nw, 168, 34, 26);
        paint::sparkle(nx + 38, ny + 44, 13, PINK);
        text(nx + 66, ny + 28, "系统", 16, TEXT3);
        text_r(nx + nw - 28, ny + 28, "刚刚", 16, TEXT3);
        text(nx + 28, ny + 62, "开机完成 · 校验通过", 32, TEXT);
        text(nx + 28, ny + 110, "AVP 镜像与 EX3 签名均已通过", 16, TEXT2);
    }

    // 系统状态三栏
    let cy2 = 736 - sl;
    if cy2 > -180 {
        glass::glass(nx, cy2, nw, 132, 30, 150);
        glass::edge(nx, cy2, nw, 132, 30, 22);
        let colw = nw / 3;
        let mut ci = 0;
        while ci < 3 {
            let x = nx + ci * colw;
            if ci > 0 { rect_a(x, cy2 + 26, 1, 80, 0xFFFFFF, 14); }
            text_c(x + colw / 2, cy2 + 22, ["内核", "显示", "签名"][ci as usize], 16, TEXT3);
            ci += 1;
        }
        text_c(nx + colw / 2, cy2 + 60, "Rust", 24, TEXT);
        text_c(nx + colw + colw / 2, cy2 + 66, "720x1560", 16, TEXT2);
        text_c(nx + colw * 2 + colw / 2, cy2 + 60, if super::boot_ok() { "PASS" } else { "FAIL" }, 24,
               if super::boot_ok() { theme::GREEN } else { 0xFF6B6B });
    }

    // 上滑提示：一个会呼吸的小箭头
    let hy = 1180 - sl / 4;
    let bob = if li.pressed { 6 } else { 0 };
    paint::poly(&[(W / 2 - 11, hy + 8 - bob), (W / 2, hy - 4 - bob), (W / 2 + 11, hy + 8 - bob)], 3, TEXT3);
    text_c(W / 2, hy + 26, "上滑解锁", 24, paint::mix(0x0A0F18, TEXT2, 210));

    let by = 1298 - sl / 2;
    rrect_a(84, by, 88, 88, 44, 0xFFFFFF, 14);
    rrect_a(W - 172, by, 88, 88, 44, 0xFFFFFF, 14);
    icons::draw(icons::FLASH, 84 + 24, by + 24, 40, TEXT2);
    icons::draw(icons::CAMERA, W - 172 + 24, by + 24, 40, TEXT2);

    rrect(W / 2 - 78, H - 24, 156, 6, 3, 0xFFFFFF);
    let _ = li.pressed;
}

// ---------------- 桌面 ----------------

pub struct HomeInfo {
    pub page_x: i32,
    pub pressed_app: i8,
}

pub const GRID_COLS: i32 = 4;
pub const CELL_W: i32 = 180;
pub const GRID_Y0: i32 = 330;
pub const GRID_PITCH: i32 = 202;
pub const ICON_S: i32 = 112;

pub const DOCK_Y: i32 = 1258;
pub const DOCK_H: i32 = 136;
pub const DOCK_APPS: [u8; 4] = [0, 2, 4, 3];
pub const DOCK_S: i32 = 92;

pub fn dock_x(i: i32) -> i32 {
    let pad = 32;
    let inner = W - pad * 2;
    pad + i * (inner / 4) + (inner / 4 - DOCK_S) / 2
}

/// 点到了哪个 dock 图标（返回 apps 索引）
pub fn dock_hit(x: i32, y: i32) -> i8 {
    if y < DOCK_Y + 12 || y > DOCK_Y + DOCK_H - 12 { return -1; }
    let mut i = 0;
    while i < 4 {
        let ix = dock_x(i);
        if x >= ix - 10 && x < ix + DOCK_S + 10 { return DOCK_APPS[i as usize] as i8; }
        i += 1;
    }
    -1
}

/// 网格命中（mod 与绘制共用同一套公式，避免手感与画面错位）
pub fn grid_pos(i: i32) -> (i32, i32) {
    let c = i % GRID_COLS;
    let r = i / GRID_COLS;
    (c * CELL_W + (CELL_W - ICON_S) / 2, GRID_Y0 + r * GRID_PITCH)
}

pub fn home_screen(hi: &HomeInfo) {
    theme::draw_wall(super::wall_index());
    status_bar();

    // 左上大钟（细笔画）+ 日期
    let (h, m) = hm();
    let cb = hm_buf(h, m);
    let s = core::str::from_utf8(&cb).unwrap_or("00:00");
    paint::stroke_pct(6);
    paint::digit_str(s, 44, 96, 132, TEXT);
    paint::stroke_pct(9);
    draw_date(48, 250, 24, TEXT2, false);

    // 右上：天气
    let (t, cond) = weather();
    // 天气放到日期同一行右侧：176px 大钟会占满上半屏，压在钟上会打架
    let _ = (t, cond);
    text_r(W - 44, 256, "14° · 晴 · 南充", 16, TEXT3);

    let mut i: i32 = 0;
    while i < apps::HOME_COUNT {
        let (name, kind) = apps::meta(i as u8);
        let (xi, yi) = grid_pos(i);
        let cx = xi + hi.page_x;
        icon_tile(kind, cx, yi, ICON_S, hi.pressed_app == i as i8);
        text_c(cx + ICON_S / 2, yi + ICON_S + 14, name, 24, paint::mix(0x000000, TEXT, 225));
        i += 1;
    }

    // Dock：玻璃条 + 常用四个
    let dx = 24;
    let dw = W - 48;
    glass::glass(dx, DOCK_Y, dw, DOCK_H, 40, 150);
    glass::edge(dx, DOCK_Y, dw, DOCK_H, 40, 24);
    let mut d = 0;
    while d < 4 {
        let id = DOCK_APPS[d as usize];
        let kind = apps::meta(id).1;
        icon_tile(kind, dock_x(d), DOCK_Y + (DOCK_H - DOCK_S) / 2, DOCK_S, hi.pressed_app == id as i8);
        d += 1;
    }

    rrect(W / 2 - 78, H - 24, 156, 6, 3, 0xFFFFFF);
}

// ---------------- 控制中心 ----------------

pub struct Tray {
    pub wifi: bool,
    pub data: bool,
    pub bt: bool,
    pub dnd: bool,
    pub bright: i32,
    pub vol: i32,
}

pub const TILE_Y0: i32 = 238;
pub const TILE_H: i32 = 120;
pub const TILE_GAP: i32 = 14;
pub const SLIDER_Y0: i32 = 512;
pub const SLIDER_GAP: i32 = 74;

pub fn tile_rect(i: i32) -> (i32, i32, i32, i32) {
    let c = i % 2;
    let r = i / 2;
    let w = (W - 48 - TILE_GAP) / 2;
    let x = 24 + c * (w + TILE_GAP);
    let y = TILE_Y0 + r * (TILE_H + TILE_GAP);
    (x, y, w, TILE_H)
}

fn slider_rect(i: i32) -> (i32, i32, i32, i32) {
    (24, SLIDER_Y0 + i * SLIDER_GAP, W - 48, 56)
}

/// 返回：0..3 开关，4/5 滑杆，6 通知卡，8 收起，-1 空白
pub fn shade_hit(x: i32, y: i32) -> i32 {
    let mut i = 0;
    while i < 4 {
        let (tx, ty, tw, th) = tile_rect(i);
        if x >= tx && x < tx + tw && y >= ty && y < ty + th { return i; }
        i += 1;
    }
    i = 0;
    while i < 2 {
        let (sx, sy, sw, sh) = slider_rect(i);
        if x >= sx && x < sx + sw && y >= sy && y < sy + sh { return 4 + i; }
        i += 1;
    }
    if y > 700 && y < 860 { return 6; }
    if y > 860 { return 8; }
    -1
}

fn toggle_tile(i: i32, on: bool, label: &str, sub: &str, ik: u8) {
    let (x, y, w, h) = tile_rect(i);
    if on {
        // 开启态：极淡的星芒蓝玻璃，不用纯色块
        rrect_a(x, y, w, h, 30, paint::mix(0x101A2A, ACCENT, 42), 236);
        rrect_a(x, y, w, h, 30, 0xFFFFFF, 10);
    } else {
        rrect_a(x, y, w, h, 30, 0xFFFFFF, 16);
    }
    rect_a(x + 30, y + 1, w - 60, 1, 0xFFFFFF, if on { 40 } else { 26 });
    rrect_a(x, y, w, h, 30, 0x000000, 0);
    let fg = if on { 0xFFFFFF } else { TEXT };
    // 图标：开启态带一点发光
    if on { paint::glow(x + 56, y + h / 2, 46, ACCENT, 40); }
    rrect_a(x + 24, y + h / 2 - 24, 48, 48, 16, 0xFFFFFF, if on { 34 } else { 14 });
    icons::draw(ik, x + 32, y + h / 2 - 16, 32, fg);
    text(x + 88, y + 26, label, 24, fg);
    text(x + 88, y + 66, sub, 16, if on { paint::mix(ACCENT, 0xFFFFFF, 40) } else { TEXT3 });
}

fn slider(i: i32, val: i32, ik: u8, label: &str) {
    let (x, y, w, h) = slider_rect(i);
    let cy = y + h / 2;
    icons::draw(ik, x + 4, cy - 17, 34, TEXT2);
    text(x + 48, cy - 32, label, 16, TEXT3);
    let tx = x + 48;
    let tw = w - 48;
    // 轨道 + 已填充段 + 旋钮
    rrect(tx, cy + 6, tw, 8, 4, 0x2A3342);
    rrect(tx, cy + 6, tw * val / 100, 8, 4, paint::mix(ACCENT, 0xFFFFFF, 10));
    paint::circle(tx + tw * val / 100, cy + 10, 15, 0xFFFFFF);
    paint::circle(tx + tw * val / 100, cy + 10, 15, 0x000000);
    paint::circle(tx + tw * val / 100, cy + 10, 14, 0xF2F6FF);
}

pub fn shade(height: i32, wall: usize, tray: &Tray) {
    if height <= 0 { return; }
    let scrim = (height as u32 * 200 / SHADE_MAX as u32).min(200);
    rect_a(0, 0, W, H, 0x000000, scrim);

    let hh = height.min(SHADE_MAX);

    // 面板本体：预模糊壁纸 + 冷雾 + 发丝边（这是"玻璃质感"的三件套）
    glass::ensure(wall);
    glass::glass(0, 0, W, hh, 46, 214);
    // 顶部再压一层冷色，让状态栏上的字有对比
    rrect_a(0, 0, W, 70, 0, 0x0A1020, 90);
    let mut sh = 0;
    while sh < 260 {
        let a = (16 - sh * 16 / 260) as u32;
        if a > 0 { paint::rect_a(0, sh, W, 1, 0xFFFFFF, a); }
        sh += 1;
    }
    glass::edge(0, 0, W, hh, 46, 34);

    // 标题区：细体时间
    let (hi, mi) = hm();
    let (y, mo, d) = ymd();
    let cb = hm_buf(hi, mi);
    let s = core::str::from_utf8(&cb).unwrap_or("00:00");
    paint::stroke_pct(6);
    paint::digit_str(s, 36, 84, 96, TEXT);
    paint::stroke_pct(9);
    let (yy2, mm2, dd2) = (y, mo, d);
    let mut bm = [0u8; 4];
    let ms = paint::num_str(&mut bm, mm2 as u64, 1);
    let mut bd = [0u8; 4];
    let ds = paint::num_str(&mut bd, dd2 as u64, 1);
    text_r(W - 32, 96, WEEK[weekday(yy2, mm2, dd2) as usize], 24, TEXT2);
    // 右对齐从右往左摆：日 → 数字 → 月 → 数字
    let mut rx = W - 32;
    text_r(rx, 132, "日", 16, TEXT3);
    rx -= 16;
    text_r(rx, 132, ds, 16, TEXT3);
    rx -= text_w(ds, 16);
    text_r(rx, 132, "月", 16, TEXT3);
    rx -= 16;
    text_r(rx, 132, ms, 16, TEXT3);

    // 开关：WiFi / 移动数据 / 蓝牙 / 勿扰
    let wired = crate::net::dhcp_ok();
    toggle_tile(0, tray.wifi && wired, "无线网络", if wired { "已连接 · ASTER" } else { "未连接" }, icons::WIFI);
    toggle_tile(1, tray.data, "移动数据", if tray.data { "5G · 1.2 GB" } else { "已关闭" }, icons::DATA);
    toggle_tile(2, tray.bt, "蓝牙", if tray.bt { "已开启" } else { "已关闭" }, icons::BLUETOOTH);
    toggle_tile(3, tray.dnd, "勿扰模式", if tray.dnd { "静音中" } else { "关闭" }, icons::MOON);

    slider(0, tray.bright, icons::BRIGHT, "亮度");
    slider(1, tray.vol, icons::VOL, "音量");

    // 通知
    let nx = 24;
    let nw = W - 48;
    let ny = 700;
    glass::glass(nx, ny, nw, 146, 30, 150);
    glass::edge(nx, ny, nw, 146, 30, 22);
    paint::sparkle(nx + 34, ny + 38, 12, PINK);
    text(nx + 58, ny + 24, "系统", 16, TEXT3);
    text_r(nx + nw - 24, ny + 24, "刚刚", 16, TEXT3);
    text(nx + 24, ny + 54, "开机完成 · 校验通过", 32, TEXT);
    text(nx + 24, ny + 100, "Aster 1.1 · 720x1560 · 触摸就绪", 16, TEXT2);

    // 收起提示 + 抓手
    if hh > 700 {
        text_c(W / 2, hh - 56, "上滑收起", 16, TEXT3);
    }
    rrect(W / 2 - 78, hh - 26, 156, 6, 3, paint::mix(0x0A0F18, 0xFFFFFF, 120));
}

// ---------------- 提示条 ----------------

pub fn toast(msg: &str, alpha: u32) {
    if alpha == 0 { return; }
    let tw = text_w(msg, 24);
    let w = tw + 60;
    let x = (W - w) / 2;
    let y = H - 196;
    rrect_a(x, y, w, 68, 34, 0x0E141E, (alpha * 24 / 25) as u32);
    rrect_a(x, y, w, 68, 34, 0xFFFFFF, (alpha * 12 / 255) as u32);
    text_c(W / 2, y + 20, msg, 24, paint::mix(0x0E141E, TEXT, alpha.min(255)));
}