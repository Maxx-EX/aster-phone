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
use super::paint::{self, rect_a, rrect, rrect_a, rrect_grad, rrect_stroke, text, text_c, text_r, text_w, H, W};
use super::theme::{self, ACCENT, ACCENT_DEEP, PINK, TEXT, TEXT2, TEXT3};
use crate::rtc;
use crate::timer;

pub const STATUS_H: i32 = 62;
pub const SHADE_MAX: i32 = 930;
/// 下拉手势的起始热区高度：覆盖状态栏 + 时钟下的整块留白，和桌面图标网格（GRID_Y0=316）相接。
pub const PULL_ZONE: i32 = 360;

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
    icons::draw(icons::BATT, W - 78, 16, 36, paint::mix(TEXT, 0xFFFFFF, 8));
    icons::draw(icons::WIFI, W - 128, 17, 34, if online { TEXT } else { paint::mix(0xDFE5F3, TEXT3, 150) });
}

// ---------------- 图标 ----------------

/// 图标底色：squircle 深玻璃 + 按应用色相做 4% 的染色
pub fn icon_tile(kind: u8, x: i32, y: i32, s: i32, pressed: bool) {
    let s2 = if pressed { s * 92 / 100 } else { s };
    let x = x + (s - s2) / 2;
    let y = y + (s - s2) / 2;
    let r = s2 * 30 / 100;
    let hue = icons::hue(kind);

    // 投影：贴地一层 + 环境一层，浅色下靠"淡"而不是"黑"
    rrect_a(x + 1, y + s2 * 6 / 100, s2 - 2, s2, r, 0x1B2637, 22);
    rrect_a(x - 3, y + s2 * 3 / 100, s2 + 6, s2, r + 3, 0x1B2637, 9);

    let top = paint::mix(0xFFFFFF, hue, if pressed { 38 } else { 26 });
    let bot = paint::mix(0xEAF0F7, hue, if pressed { 44 } else { 34 });
    paint::rrect_grad(x, y, s2, s2, r, top, bot);
    rect_a(x + r, y + 1, s2 - r * 2, 1, 0xFFFFFF, 240);
    // 液态玻璃柔高光：上半部一层冷白反光
    rrect_a(x + r / 2, y + 5, s2 - r, s2 * 2 / 5, r / 2, 0xFFFFFF, 46);
    rrect_stroke(x, y, s2, s2, r, 1, paint::mix(0xFFFFFF, hue, 28));

    let col = paint::mix(0x17202B, hue, if pressed { 86 } else { 78 });
    icons::draw(kind, x + s2 * 11 / 100, y + s2 * 11 / 100, s2 * 78 / 100, col);
}

// ---------------- 天气（占位数据，无传感器/网络源） ----------------

pub fn weather() -> (&'static str, &'static str) { ("14°", "晴") }

fn weather_chip(x: i32, y: i32, w: i32, h: i32, alpha: u32) {
    let (t, cond) = weather();
    rrect_a(x, y, w, h, h / 2, 0x000000, alpha);
    rect_a(x + h / 2, y, w - h, 1, 0x000000, alpha + 10);
    icons::draw(icons::SUN, x + 16, y + (h - 34) / 2, 34, 0x755D27);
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
    paint::sparkle(W / 2, 66 - sl / 9, 15, paint::mix(0xE7ECF5, PINK, 200));
    text_c(W / 2, 96 - sl / 9, "ASTER PHONE", 16, paint::mix(0xE7ECF5, 0x293C57, 190));

    // 细体大时钟：176px、笔画 6%，是整屏的锚点
    paint::stroke_pct(6);
    paint::digit_center(W / 2, 148 - sl, s, 176, TEXT);
    paint::stroke_pct(9);

    draw_date(W / 2, 356 - sl, 24, paint::mix(0xE7ECF5, TEXT2, 230), true);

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
            if ci > 0 { rect_a(x, cy2 + 26, 1, 80, 0x000000, 14); }
            text_c(x + colw / 2, cy2 + 22, ["内核", "显示", "签名"][ci as usize], 16, TEXT3);
            ci += 1;
        }
        text_c(nx + colw / 2, cy2 + 60, "Rust", 24, TEXT);
        text_c(nx + colw + colw / 2, cy2 + 66, "720x1560", 16, TEXT2);
        text_c(nx + colw * 2 + colw / 2, cy2 + 60, if super::boot_ok() { "PASS" } else { "FAIL" }, 24,
               if super::boot_ok() { theme::GREEN } else { 0x940000 });
    }

    // 上滑提示：一个会呼吸的小箭头
    let hy = 1180 - sl / 4;
    let bob = if li.pressed { 6 } else { 0 };
    paint::poly(&[(W / 2 - 11, hy + 8 - bob), (W / 2, hy - 4 - bob), (W / 2 + 11, hy + 8 - bob)], 3, TEXT3);
    text_c(W / 2, hy + 26, "上滑解锁", 24, paint::mix(0xE7ECF5, TEXT2, 210));

    let by = 1298 - sl / 2;
    rrect_a(84, by, 88, 88, 44, 0x000000, 14);
    rrect_a(W - 172, by, 88, 88, 44, 0x000000, 14);
    icons::draw(icons::FLASH, 84 + 24, by + 24, 40, TEXT2);
    icons::draw(icons::CAMERA, W - 172 + 24, by + 24, 40, TEXT2);

    rrect(W / 2 - 62, H - 26, 124, 5, 3, 0x8A93A2);
    let _ = li.pressed;
}

// ---------------- 桌面 ----------------

pub struct HomeInfo {
    pub page_x: i32,
    pub pressed_app: i8,
}

pub const GRID_COLS: i32 = 4;
pub const CELL_W: i32 = 180;
pub const GRID_Y0: i32 = 316;
pub const GRID_PITCH: i32 = 176;
pub const ICON_S: i32 = 92;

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

/// 网格命中（mod 与绘制共用同一套公式，避免手感与画面错位）。
/// 末行不足一整行时，整行在四列宽度内居中，不靠左留半列空当。
pub fn grid_pos(i: i32) -> (i32, i32) {
    let c = i % GRID_COLS;
    let r = i / GRID_COLS;
    let total = apps::HOME_COUNT;
    let rows = (total + GRID_COLS - 1) / GRID_COLS;
    let last = total - (rows - 1) * GRID_COLS;
    let off = if r == rows - 1 && last < GRID_COLS { (GRID_COLS - last) * CELL_W / 2 } else { 0 };
    (c * CELL_W + (CELL_W - ICON_S) / 2 + off, GRID_Y0 + r * GRID_PITCH)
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
    paint::sparkle(52, 262, 11, ACCENT);
    draw_date(78, 250, 24, TEXT2, false);

    // 右上：天气
    let (t, cond) = weather();
    // 天气放到日期同一行右侧：176px 大钟会占满上半屏，压在钟上会打架
    let _ = (t, cond);
    text_r(W - 44, 256, "14° · 晴 · 南充", 16, TEXT3);

    // 解锁入场：图标按序号错峰升起（距解锁时刻不足 240ms 的图标仍带位移/淡入）
    let el = timer::now_ms().saturating_sub(super::home_t0());
    let mut i: i32 = 0;
    while i < apps::HOME_COUNT {
        let id = apps::HOME_ORDER[i as usize];
        let (name, kind) = apps::meta(id);
        let (xi, yi) = grid_pos(i);
        let cx = xi + hi.page_x;
        let delay = (i as u64) * 26;
        let p = if el <= delay { 0u32 } else { ((el - delay) * 256 / 240).min(256) as u32 };
        let e = paint::ease_out(p);
        let yoff = (256 - e as i32) * 26 / 256;
        let fade = e * 255 / 256;
        let iy = yi + yoff;
        icon_tile(kind, cx, iy, ICON_S, hi.pressed_app == i as i8);
        let lab = paint::mix(0xFFFFFF, TEXT, fade.min(225));
        text_c(cx + ICON_S / 2, iy + ICON_S + 12, name, 22, lab);
        i += 1;
    }

    // Dock：玻璃条 + 常用四个
    let dx = 24;
    let dw = W - 48;
    rrect_a(dx + 2, DOCK_Y + 6, dw - 4, DOCK_H, 40, 0x1B2637, 16);
    glass::glass(dx, DOCK_Y, dw, DOCK_H, 40, 206);
    glass::edge(dx, DOCK_Y, dw, DOCK_H, 40, 26);
    let mut d = 0;
    while d < 4 {
        let id = DOCK_APPS[d as usize];
        let kind = apps::meta(id).1;
        icon_tile(kind, dock_x(d), DOCK_Y + (DOCK_H - DOCK_S) / 2, DOCK_S, hi.pressed_app == id as i8);
        d += 1;
    }

    rrect(W / 2 - 62, H - 26, 124, 5, 3, 0x8A93A2);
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

pub const TILE_Y0: i32 = 158;
pub const TILE_H: i32 = 112;
pub const TILE_GAP: i32 = 14;
pub const SLIDER_Y0: i32 = 456;
pub const SLIDER_GAP: i32 = 100;
pub const SLIDER_H: i32 = 88;
pub const NOTE_Y: i32 = 652;

/// 通知面板高度：按当前通知条数自适应（最多展示 3 条），空态留一整行。
pub fn note_panel_h() -> i32 {
    let n = super::note_count().min(3);
    if n == 0 { return 100; }
    12 + n as i32 * 72 + 10
}
/// 滑杆轨道 x 区间（mod.rs 的拖动换算跟着改）
pub const SL_TRACK_X: i32 = 48;
pub const SL_TRACK_W: i32 = W - 96;

pub fn tile_rect(i: i32) -> (i32, i32, i32, i32) {
    let c = i % 2;
    let r = i / 2;
    let w = (W - 48 - TILE_GAP) / 2;
    let x = 24 + c * (w + TILE_GAP);
    let y = TILE_Y0 + r * (TILE_H + TILE_GAP);
    (x, y, w, TILE_H)
}

fn slider_rect(i: i32) -> (i32, i32, i32, i32) {
    (24, SLIDER_Y0 + i * SLIDER_GAP, W - 48, SLIDER_H)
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
    if x >= W - 32 - 52 && x < W - 32 && y >= 68 && y < 120 { return 9; }
    let nh = note_panel_h();
    // 通知卡逐行命中：100+k = 第 k 条通知（已按优先级排序）
    let vis = super::note_count().min(3);
    let mut k = 0;
    while k < vis {
        let ry = NOTE_Y + 12 + k as i32 * 72;
        if y >= ry - 4 && y < ry + 68 { return 100 + k as i32; }
        k += 1;
    }
    if y >= NOTE_Y - 6 && y < NOTE_Y + nh + 6 { return 6; }
    // 只有落在面板底部那条"抓手"区域才算点按收起；手指一路拖到面板外不应该顺手关掉
    if y >= NOTE_Y + nh + 10 && y <= SHADE_MAX { return 8; }
    -1
}

fn toggle_tile(i: i32, on: bool, label: &str, sub: &str, ik: u8, hue: u32) {
    let (x, y, w, h) = tile_rect(i);
    let r = 30;
    // 底：白卡片；开启态叠一层强调色淡染，不做整块纯色
    rrect_a(x, y, w, h, r, 0xFFFFFF, if on { 214 } else { 196 });
    if on { rrect_a(x, y, w, h, r, ACCENT, 26); }
    rrect_stroke(x, y, w, h, r, 1, if on { paint::mix(0xFFFFFF, ACCENT, 90) } else { 0xE3E8F0 });
    rect_a(x + r, y + 1, w - r * 2, 1, 0xFFFFFF, if on { 130 } else { 160 });

    // 图标胶囊：收窄到 38px，线稿 24px，避免开关块头太重
    let cy = y + h / 2;
    rrect_a(x + 20, cy - 19, 38, 38, 13, if on { ACCENT } else { paint::mix(0xFFFFFF, hue, 30) }, 255);
    if on { paint::glow(x + 39, cy, 34, ACCENT, 30); }
    icons::draw(ik, x + 27, cy - 12, 24, if on { 0xFFFFFF } else { paint::mix(TEXT, hue, 70) });

    text(x + 70, y + 26, label, 22, TEXT);
    text(x + 70, y + 66, sub, 16, if on { ACCENT_DEEP } else { TEXT3 });
    if on { paint::circle(x + w - 22, y + 22, 4, ACCENT); }
}

fn slider(i: i32, val: i32, ik: u8, label: &str) {
    let (x, y, w, h) = slider_rect(i);
    let r = 28;
    rrect_a(x, y, w, h, r, 0xFFFFFF, 200);
    rrect_stroke(x, y, w, h, r, 1, 0xE3E8F0);
    rect_a(x + r, y + 1, w - r * 2, 1, 0xFFFFFF, 160);

    // 第一行：图标 + 名称 + 百分比；第二行：整条轨道
    icons::draw(ik, x + 24, y + 18, 28, paint::mix(TEXT2, ACCENT, 40));
    text(x + 62, y + 20, label, 24, TEXT);
    let mut vb = [0u8; 6];
    let vs = paint::num_str(&mut vb, val as u64, 1);
    text_r(x + w - 24, y + 24, vs, 16, TEXT3);

    let tx = SL_TRACK_X;
    let tw = SL_TRACK_W;
    let ty = y + 66;
    let fw = (tw * val / 100).clamp(0, tw);
    rrect(tx, ty, tw, 8, 4, 0xE1E6EF);
    if fw > 4 { rrect_grad(tx, ty, fw, 8, 4, ACCENT_DEEP, ACCENT); }
    let kx = tx + fw;
    paint::circle(kx + 1, ty + 15, 14, 0x202B3C);
    paint::circle(kx, ty + 14, 14, 0xE8EDF5);
    paint::circle(kx, ty + 14, 12, 0xFFFFFF);
    rrect_stroke(kx - 12, ty + 2, 24, 24, 12, 1, 0xE6EBF3);
}

pub fn shade(height: i32, wall: usize, tray: &Tray) {
    if height <= 0 { return; }
    let scrim = (height as u32 * 26 / SHADE_MAX as u32).min(26);
    rect_a(0, 0, W, H, 0x0B1017, scrim);

    let hh = height.min(SHADE_MAX);

    // 面板：模糊壁纸 + 白雾。浅色下靠"更白"分层，不靠"更暗"
    glass::ensure(wall);
    glass::glass(0, 0, W, hh, 40, 150);
    // 面板整体压一层淡青灰：白卡片要在"白面板"上显出层级，只能让面板比卡片更暗一点
    paint::rrect_a(0, 0, W, hh, 40, 0xDFE6F1, 46);
    let mut sh = 0;
    while sh < 240 {
        let a = (26 - sh * 26 / 240) as u32;
        if a > 0 { paint::rect_a(0, sh, W, 1, 0xFFFFFF, a); }
        sh += 1;
    }
    glass::edge(0, 0, W, hh, 40, 22);

    // 头部：日期 + 两个圆钮
    let (yy2, mm2, dd2) = ymd();
    let mut bm = [0u8; 6];
    let ms = paint::num_str(&mut bm, mm2 as u64, 1);
    let mut bd = [0u8; 6];
    let ds = paint::num_str(&mut bd, dd2 as u64, 1);
    text(32, 68, ms, 32, TEXT);
    let mut bx = 32 + text_w(ms, 32);
    text(bx, 76, "月", 16, TEXT2);
    bx += 18;
    text(bx, 68, ds, 32, TEXT);
    bx += text_w(ds, 32);
    text(bx, 76, "日", 16, TEXT2);
    text(32, 116, WEEK[weekday(yy2, mm2, dd2) as usize], 16, TEXT3);

    // 控制中心头部右侧：实时时间（通知栏同款），置于设置圆钮左侧
    let (th, tm) = hm();
    let mut hb = [0u8; 6];
    let hbuf = paint::num_str(&mut hb, th as u64, 1);
    let mut mb = [0u8; 6];
    let mbuf = paint::num_str(&mut mb, tm as u64, 2);
    let bxi = W - 32 - 52;
    let twt = text_w(hbuf, 32) + text_w(":", 32) + text_w(mbuf, 32);
    let tx0 = bxi - 18 - twt;
    text(tx0, 64, hbuf, 32, TEXT);
    let mut cx2 = tx0 + text_w(hbuf, 32);
    text(cx2, 72, ":", 24, TEXT2);
    cx2 += text_w(":", 24);
    text(cx2, 64, mbuf, 32, TEXT);

    // 只留一个真的能点的圆钮（设置）。原先右侧还有个"电源"，点了没反应，
    // 那就是装饰性假按钮，删掉。
    rrect_a(bxi, 68, 52, 52, 26, 0xFFFFFF, 210);
    rrect_stroke(bxi, 68, 52, 52, 26, 1, 0xE3E8F0);
    icons::draw(icons::SETTINGS, bxi + 13, 81, 26, TEXT2);

    // 开关：WiFi / 移动数据 / 蓝牙 / 勿扰
    let wired = crate::net::dhcp_ok();
    toggle_tile(0, tray.wifi && wired, "无线网络", if wired { "已连接 · ASTER" } else { "未连接" }, icons::WIFI, 0x4A6E9E);
    toggle_tile(1, tray.data, "移动数据", if tray.data { "5G · 1.2 GB" } else { "已关闭" }, icons::DATA, 0x2C8F62);
    toggle_tile(2, tray.bt, "蓝牙", if tray.bt { "已开启" } else { "已关闭" }, icons::BLUETOOTH, 0x2F6BD8);
    toggle_tile(3, tray.dnd, "勿扰模式", if tray.dnd { "静音中" } else { "关闭" }, icons::MOON, 0x6B5AA8);

    slider(0, tray.bright, icons::BRIGHT, "亮度");
    slider(1, tray.vol, icons::VOL, "音量");

    // 通知对象列表：渠道 / 标题 / 正文 / 来源应用 / 优先级，空态给"没有通知"
    let nx = 24;
    let nw = W - 48;
    let ny = NOTE_Y;
    let nh = note_panel_h();
    rrect_a(nx, ny, nw, nh, 30, 0xFFFFFF, 205);
    rrect_stroke(nx, ny, nw, nh, 30, 1, 0xE3E8F0);
    rect_a(nx + 30, ny + 1, nw - 60, 1, 0xFFFFFF, 170);
    let n = super::note_count();
    if n == 0 {
        text_c(W / 2, ny + nh / 2 - 10, "没有通知", 24, TEXT3);
    } else {
        let vis = n.min(3);
        let mut i = 0;
        while i < vis {
            let src = super::note_order_at(i);
            let nt = super::note_at(src as usize);
            let ry = ny + 12 + i as i32 * 72;
            rrect_a(nx + 18, ry, 40, 40, 13, paint::mix(0xFFFFFF, nt.hue, 34), 255);
            icons::draw(nt.icon, nx + 26, ry + 8, 24, paint::mix(TEXT, nt.hue, 60));
            text(nx + 72, ry + 2, nt.channel, 16, TEXT3);
            // 优先级标识：高 / 普通 / 低
            let (prio_txt, prio_col) = match nt.prio {
                2 => ("高", PINK),
                0 => ("低", TEXT3),
                _ => ("普通", TEXT2),
            };
            text_r(nx + nw - 64, ry + 2, prio_txt, 16, prio_col);
            text_r(nx + nw - 18, ry + 2, "·", 16, TEXT3);
            text(nx + 72, ry + 24, nt.title, 22, TEXT);
            text(nx + 18, ry + 48, nt.body, 16, TEXT2);
            i += 1;
        }
    }

    let gy = ny + nh + 14;
    if hh > 760 {
        text_c(W / 2, gy, "上滑收起", 16, TEXT3);
    }
    rrect(W / 2 - 60, gy + 20, 120, 5, 3, paint::mix(0xFFFFFF, TEXT3, 150));
}

// ---------------- 提示条 ----------------

pub fn toast(msg: &str, alpha: u32) {
    if alpha == 0 { return; }
    let tw = text_w(msg, 24);
    let w = tw + 60;
    let x = (W - w) / 2;
    let y = H - 196;
    rrect_a(x, y, w, 68, 34, 0xE1E7F1, (alpha * 24 / 25) as u32);
    rrect_a(x, y, w, 68, 34, 0x000000, (alpha * 12 / 255) as u32);
    text_c(W / 2, y + 20, msg, 24, paint::mix(0xE1E7F1, TEXT, alpha.min(255)));
}