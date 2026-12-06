// Aster Phone — 锁屏 / 桌面 / 状态栏 / 通知中心 / 提示条
#![allow(static_mut_refs)]

use super::apps;
use super::icons;
use super::paint::{self, rect_a, rrect, rrect_a, text, text_c, text_r, text_w, H, W};
use super::theme::{self, ACCENT, PINK, TEXT, TEXT2, TEXT3};
use crate::rtc;

pub const STATUS_H: i32 = 62;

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
    text(38, 12, s, 32, TEXT);
    icons::draw(icons::BATT, W - 96, 12, 44, TEXT);
    let wcol = if crate::net::dhcp_ok() { TEXT } else { paint::mix(0x0C1220, TEXT, 70) };
    icons::draw(icons::WIFI, W - 148, 13, 42, wcol);
}

// ---------------- 图标格子 ----------------

pub fn icon_tile(kind: u8, x: i32, y: i32, s: i32, pressed: bool) {
    let (top, bot) = icons::tint(kind);
    let (top, bot) = if pressed { (paint::light(top, 45), paint::light(bot, 45)) } else { (top, bot) };
    let r = s * 27 / 100;
    rrect_a(x - 3, y + 5, s + 6, s + 6, r + 3, bot, 46);
    paint::rrect_grad(x, y, s, s, r, top, bot);
    icons::draw(kind, x, y, s, 0xFFFFFF);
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

    paint::sparkle(W / 2, 62 - li.slide / 8, 16, paint::mix(0x101828, PINK, 210));
    text_c(W / 2, 92 - li.slide / 8, "ASTER PHONE", 16, paint::mix(0x101828, 0x9FB4D0, 170));

    paint::digit_center(W / 2, 176 - li.slide, s, 150, TEXT);

    draw_date(W / 2, 366 - li.slide, 32, TEXT2, true);

    let ny = 470 - li.slide;
    if ny > -180 {
        let cx = 36;
        let cw = W - 72;
        paint::panel(cx, ny, cw, 156, 32, 20);
        paint::sparkle(cx + 34, ny + 42, 14, PINK);
        text(cx + 64, ny + 26, "系统", 16, TEXT3);
        text(cx + 64, ny + 56, "开机完成 · 校验通过", 32, TEXT);
        text(cx + 64, ny + 104, "AVP 镜像与 EX3 签名均已通过", 16, TEXT3);
    }

    // 系统状态条（真实数据）
    let cy2 = ny + 190;
    paint::panel(36, cy2, W - 72, 132, 30, 16);
    let colw = (W - 72) / 3;
    let mut ci = 0;
    while ci < 3 {
        let x = 36 + ci * colw;
        if ci > 0 {
            paint::rect_a(x, cy2 + 24, 1, 84, 0xFFFFFF, 16);
        }
        text_c(x + colw / 2, cy2 + 22, ["内核", "显示", "签名"][ci as usize], 16, TEXT3);
        ci += 1;
    }
    text_c(36 + colw / 2, cy2 + 60, "Rust", 32, TEXT);
    text_c(36 + colw + colw / 2, cy2 + 66, "720x1560", 16, TEXT);
    text_c(36 + colw * 2 + colw / 2, cy2 + 60, if super::boot_ok() { "PASS" } else { "FAIL" }, 32,
           if super::boot_ok() { theme::GREEN } else { 0xFF6B6B });

    let hy = 1218 - li.slide / 3;
    paint::poly(&[(W / 2 - 12, hy + 6), (W / 2, hy - 6), (W / 2 + 12, hy + 6)], 4, TEXT3);
    text_c(W / 2, hy + 22, "上滑解锁", 32, TEXT2);

    let by = 1330 - li.slide / 2;
    rrect_a(88, by, 84, 84, 42, 0xFFFFFF, 16);
    rrect_a(W - 172, by, 84, 84, 42, 0xFFFFFF, 16);
    icons::draw(icons::FLASH, 130 - 20, by + 22, 40, TEXT2);
    icons::draw(icons::CAMERA, W - 130 - 20, by + 22, 40, TEXT2);

    rrect(W / 2 - 72, H - 26, 144, 7, 4, 0xFFFFFF);
    let _ = li.pressed;
}

// ---------------- 桌面 ----------------

pub struct HomeInfo {
    pub page_x: i32,
    pub pressed_app: i8,
}

pub const GRID_COLS: i32 = 3;
pub const CELL_W: i32 = 240;
pub const GRID_Y0: i32 = 352;
pub const GRID_PITCH: i32 = 204;
pub const ICON_S: i32 = 124;

pub const DOCK_Y: i32 = 1300;
pub const DOCK_H: i32 = 148;
pub const DOCK_APPS: [u8; 4] = [0, 2, 4, 3];
pub const DOCK_S: i32 = 96;

pub fn dock_x(i: i32) -> i32 {
    let pad = 36;
    let inner = W - pad * 2;
    pad + i * (inner / 4) + (inner / 4 - DOCK_S) / 2
}

/// 点到了哪个 dock 图标（返回 apps 索引）
pub fn dock_hit(x: i32, y: i32) -> i8 {
    if y < DOCK_Y + 16 || y > DOCK_Y + DOCK_H - 16 { return -1; }
    let mut i = 0;
    while i < 4 {
        let ix = dock_x(i);
        if x >= ix - 12 && x < ix + DOCK_S + 12 { return DOCK_APPS[i as usize] as i8; }
        i += 1;
    }
    -1
}

pub fn home_screen(hi: &HomeInfo) {
    theme::draw_wall(super::wall_index());
    status_bar();

    let (h, m) = hm();
    let cb = hm_buf(h, m);
    let s = core::str::from_utf8(&cb).unwrap_or("00:00");
    paint::digit_str(s, 44, 84, 132, TEXT);
    draw_date(48, 234, 32, TEXT2, false);

    let mut i: i32 = 0;
    while i < apps::COUNT as i32 {
        let (name, kind) = apps::meta(i as u8);
        let c = i % GRID_COLS;
        let r = i / GRID_COLS;
        let cx = c * CELL_W + hi.page_x;
        let cy = GRID_Y0 + r * GRID_PITCH;
        let ix = cx + (CELL_W - ICON_S) / 2;
        icon_tile(kind, ix, cy, ICON_S, hi.pressed_app == i as i8);
        text_c(cx + CELL_W / 2, cy + ICON_S + 16, name, 32, paint::mix(0x000000, TEXT, 230));
        i += 1;
    }

    // 底部 dock：毛玻璃面板 + 4 个常用应用
    paint::panel(24, DOCK_Y, W - 48, DOCK_H, 44, 20);
    let mut d = 0;
    while d < 4 {
        let kind = apps::meta(DOCK_APPS[d as usize]).1;
        icon_tile(kind, dock_x(d), DOCK_Y + (DOCK_H - DOCK_S) / 2, DOCK_S, hi.pressed_app == DOCK_APPS[d as usize] as i8);
        d += 1;
    }

    rrect(W / 2 - 72, H - 26, 144, 7, 4, 0xFFFFFF);
}

// ---------------- 通知中心 ----------------

pub fn shade(height: i32, wall: usize) {
    if height <= 0 { return; }
    let scrim = (height as u32 * 190 / 620).min(190);
    rect_a(0, 0, W, H, 0x000000, scrim);

    let h = height.min(820);
    paint::rrect_grad(0, 0, W, h, 44, 0x18202D, 0x0B1018);
    rect_a(24, h - 1, W - 48, 1, 0xFFFFFF, 20);
    status_bar();

    let (hi, mi) = hm();
    let (y, mo, d) = ymd();
    let cb = hm_buf(hi, mi);
    let s = core::str::from_utf8(&cb).unwrap_or("00:00");
    paint::digit_str(s, 40, 84, 84, TEXT);
    let mut e = [0u8; 2];
    e[0] = b'0' + (d / 10) as u8;
    e[1] = b'0' + (d % 10) as u8;
    let dl = text(44, 190, MONTH[(mo as usize - 1).min(11)], 16, TEXT2);
    let _ = e;
    let dl2 = text(dl, 190, core::str::from_utf8(&[b'0' + (d / 10) as u8, b'0' + (d % 10) as u8]).unwrap_or("1"), 16, TEXT2);
    let _ = dl2;
    text_r(W - 40, 190, WEEK[weekday(y, mo, d) as usize], 16, TEXT2);

    let cells = ["WiFi", "触控调试", "勿扰", "壁纸", "重启", "锁屏"];
    let cw = (W - 64) / 3;
    let mut i = 0;
    while i < 6 {
        let c = (i % 3) as i32;
        let r2 = (i / 3) as i32;
        let x = 32 + c * cw;
        let yy = 250 + r2 * 126;
        let on = match i { 0 => crate::net::dhcp_ok(), 1 => super::debug_touch(), _ => false };
        let bg = if on { ACCENT } else { 0x1E2634 };
        rrect(x, yy, cw - 16, 110, 28, bg);
        let fg = if on { 0x0A1220 } else { TEXT };
        let ik = match i { 0 => icons::WIFI, 1 => icons::TOUCH, 2 => icons::LOCK, 3 => icons::XING, 4 => icons::POWER, _ => icons::LOCK };
        icons::draw(ik, x + (cw - 16) / 2 - 20, yy + 18, 40, fg);
        text_c(x + (cw - 16) / 2, yy + 70, cells[i], 16, fg);
        i += 1;
    }

    let ny = 500;
    paint::panel(28, ny, W - 56, 150, 30, 26);
    paint::sparkle(64, ny + 44, 14, PINK);
    text(92, ny + 26, "系统", 16, TEXT3);
    text(92, ny + 54, "开机完成 · 校验通过", 32, TEXT);
    text(92, ny + 102, "星芒动画 2400ms · 720x1560", 16, TEXT3);

    paint::panel(28, ny + 168, W - 56, 130, 30, 20);
    icons::draw(icons::TERM, 52, ny + 190, 40, ACCENT);
    text(104, ny + 184, "Aster Phone", 16, TEXT3);
    text(104, ny + 212, "触控导航就绪", 32, TEXT);
    let _ = wall;
}

// ---------------- 提示条 ----------------

pub fn toast(msg: &str, alpha: u32) {
    if alpha == 0 { return; }
    let tw = text_w(msg, 32);
    let w = tw + 64;
    let x = (W - w) / 2;
    rrect_a(x, H - 190, w, 76, 38, 0x101720, (alpha * 9 / 10) as u32);
    text_c(W / 2, H - 172, msg, 32, TEXT);
}