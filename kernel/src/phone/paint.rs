// Aster Phone — 绘制层
//
// 设计坐标系固定 720x1560（19.5:9 竖屏），实际帧缓冲可以是它的任意倍率，
// 所有对外接口都吃设计坐标，内部换算成像素。这样换分辨率不用改布局代码。
#![allow(static_mut_refs)]

use crate::fb;
use crate::font_ui;
use crate::timer;

pub const W: i32 = 720;
pub const H: i32 = 1560;

#[inline]
pub fn sc(v: i32) -> i32 {
    let pw = fb::width() as i32;
    if pw == W || pw <= 0 { v } else { (v * pw + W / 2) / W }
}

#[inline]
pub fn isq64(v: u64) -> u32 {
    if v == 0 { return 0; }
    let mut r = 0u64;
    let mut b = 1u64 << 31;
    while b > 0 {
        let t = r + b;
        if t * t <= v { r = t; }
        b >>= 1;
    }
    r as u32
}

#[inline]
pub fn isq(v: u32) -> u32 {
    if v == 0 { return 0; }
    let mut r = 0u32;
    let mut b = 1u32 << 15;
    while b > 0 {
        let t = r + b;
        if t * t <= v { r = t; }
        b >>= 1;
    }
    r
}

// ---------------- 颜色 ----------------

#[inline]
pub fn mix(a: u32, b: u32, t: u32) -> u32 {
    let t = t.min(256);
    let inv = 256 - t;
    let ch = |s: u32| -> u32 {
        let ca = (a >> s) & 0xff;
        let cb = (b >> s) & 0xff;
        ((ca * inv + cb * t) >> 8) & 0xff
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

pub fn light(c: u32, t: u32) -> u32 { mix(c, 0x000000, t) }
pub fn dark(c: u32, t: u32) -> u32 { mix(c, 0xFFFFFF, t) }

// ---------------- 基本图元 ----------------

pub fn clear(c: u32) {
    fb::fill_rect(0, 0, fb::width(), fb::height(), c);
}

pub fn rect(x: i32, y: i32, w: i32, h: i32, c: u32) {
    if w <= 0 || h <= 0 { return; }
    let (x0, y0) = (sc(x), sc(y));
    let (x1, y1) = (sc(x + w), sc(y + h));
    if x1 <= x0 || y1 <= y0 { return; }
    fb::fill_rect(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32, c);
}

pub fn rect_a(x: i32, y: i32, w: i32, h: i32, c: u32, a: u32) {
    if w <= 0 || h <= 0 || a == 0 { return; }
    let (x0, y0) = (sc(x), sc(y));
    let (x1, y1) = (sc(x + w), sc(y + h));
    if x1 <= x0 || y1 <= y0 { return; }
    fb::blend_rect(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32, c, a.min(255));
}

pub fn rrect(x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
    if w <= 0 || h <= 0 { return; }
    fb::rounded_rect(sc(x), sc(y), sc(w) as u32, sc(h) as u32, sc(r.max(0)) as u32, c);
}

pub fn rrect_a(x: i32, y: i32, w: i32, h: i32, r: i32, c: u32, a: u32) {
    if w <= 0 || h <= 0 || a == 0 { return; }
    fb::rounded_rect_alpha(sc(x), sc(y), sc(w) as u32, sc(h) as u32, sc(r.max(0)) as u32, c, a.min(255));
}

pub fn circle(cx: i32, cy: i32, r: i32, c: u32) {
    if r <= 0 { return; }
    fb::circle(sc(cx), sc(cy), sc(r) as u32, c, 255);
}

pub fn circle_a(cx: i32, cy: i32, r: i32, c: u32, a: u32) {
    if r <= 0 || a == 0 { return; }
    fb::circle(sc(cx), sc(cy), sc(r) as u32, c, a.min(255));
}

// ---------------- 渐变 ----------------

pub fn vgrad(x: i32, y: i32, w: i32, h: i32, top: u32, bot: u32) {
    if w <= 0 || h <= 0 { return; }
    let (x0, y0) = (sc(x), sc(y));
    let (x1, y1) = (sc(x + w), sc(y + h));
    if x1 <= x0 || y1 <= y0 { return; }
    let hh = (y1 - y0).max(1) as u32;
    let mut i = 0u32;
    while i < hh {
        let t = i * 256 / hh;
        fb::fill_rect(x0 as u32, y0 as u32 + i, (x1 - x0) as u32, 1, mix(top, bot, t));
        i += 1;
    }
}

fn corner_inset(yy: i32, h: i32, r: i32) -> i32 {
    if r <= 0 { return 0; }
    if yy < r {
        let dy = r - yy;
        r - isq((r * r - dy * dy).max(0) as u32) as i32
    } else if yy >= h - r {
        let dy = (yy - (h - r) + 1).min(r);
        r - isq((r * r - dy * dy).max(0) as u32) as i32
    } else {
        0
    }
}

/// 圆角矩形竖渐变（图标底、按钮底）
pub fn rrect_grad(x: i32, y: i32, w: i32, h: i32, r: i32, top: u32, bot: u32) {
    if w <= 0 || h <= 0 { return; }
    let r = r.min(w / 2).min(h / 2).max(0);
    let mut yy = 0;
    while yy < h {
        let t = (yy * 256 / h.max(1)) as u32;
        let c = mix(top, bot, t);
        let dx = corner_inset(yy, h, r);
        rect(x + dx, y + yy, w - dx * 2, 1, c);
        yy += 1;
    }
    let dx = corner_inset(0, h, r);
    rect_a(x + dx + 3, y, w - dx * 2 - 6, 1, light(top, 70), 110);
}

/// 玻璃卡片
pub fn panel(x: i32, y: i32, w: i32, h: i32, r: i32, fill_a: u32) {
    // 浅色主题下卡片是"白瓷"：白底 + 1px 冷发丝边 + 顶部内高光。
    // 原来的半透明黑（深色主题的玻璃底）在白底上只会变成一块灰。
    rrect_a(x, y, w, h, r, 0xFFFFFF, (fill_a + 180).min(234));
    rrect_stroke(x, y, w, h, r, 1, 0xE3E8F0);
    let dx = corner_inset(0, h, r.min(w / 2));
    rect_a(x + dx + 1, y + 1, w - dx * 2 - 2, 1, 0xFFFFFF, 200);
}

// ---------------- 三角函数（整数查表） ----------------

static SIN_T: [i32; 91] = [0, 17, 35, 52, 70, 87, 105, 122, 139, 156, 174, 191, 208, 225, 242, 259, 276, 292, 309, 326, 342, 358, 375, 391, 407, 423, 438, 454, 469, 485, 500, 515, 530, 545, 559, 574, 588, 602, 616, 629, 643, 656, 669, 682, 695, 707, 719, 731, 743, 755, 766, 777, 788, 799, 809, 819, 829, 839, 848, 857, 866, 875, 883, 891, 899, 906, 914, 921, 927, 934, 940, 946, 951, 956, 961, 966, 970, 974, 978, 982, 985, 988, 990, 993, 995, 996, 998, 999, 999, 1000, 1000];

pub fn sin_deg(d: i32) -> i32 {
    let mut d = d % 360;
    if d < 0 { d += 360; }
    match d {
        0..=90 => SIN_T[d as usize],
        91..=180 => SIN_T[(180 - d) as usize],
        181..=270 => -SIN_T[(d - 180) as usize],
        _ => -SIN_T[(360 - d) as usize],
    }
}

pub fn cos_deg(d: i32) -> i32 { sin_deg(d + 90) }

// ---------------- 线与弧 ----------------

fn plot(x: i32, y: i32, c: u32, a: u32) {
    if a == 0 { return; }
    let px = sc(x);
    let py = sc(y);
    if px < 0 || py < 0 { return; }
    if px as u32 >= fb::width() || py as u32 >= fb::height() { return; }
    fb::blend_px(px as u32, py as u32, c, a.min(255));
}

/// 有宽度的线段：沿轴线按 1px 步进盖圆刷子（比逐像素算距离快得多）
pub fn line(x0: i32, y0: i32, x1: i32, y1: i32, wid: i32, c: u32) {
    let r = (wid.max(1) + 1) / 2;
    let dx = x1 - x0;
    let dy = y1 - y0;
    let steps = dx.abs().max(dy.abs()).max(1);
    let mut i = 0;
    while i <= steps {
        let x = x0 + dx * i / steps;
        let y = y0 + dy * i / steps;
        stamp(x, y, r, c);
        i += 1;
    }
}

fn stamp(cx: i32, cy: i32, r: i32, c: u32) {
    let r2 = (r as i64) * (r as i64);
    let x0 = cx - r;
    let y0 = cy - r;
    let x1 = cx + r + 1;
    let y1 = cy + r + 1;
    let mut y = y0;
    while y < y1 {
        let dy = (y - cy) as i64;
        let mut x = x0;
        while x < x1 {
            let dx = (x - cx) as i64;
            if dx * dx + dy * dy <= r2 { plot(x, y, c, 255); }
            x += 1;
        }
        y += 1;
    }
}

pub fn poly(points: &[(i32, i32)], wid: i32, c: u32) {
    let mut i = 0;
    while i + 1 < points.len() {
        line(points[i].0, points[i].1, points[i + 1].0, points[i + 1].1, wid, c);
        i += 1;
    }
}

/// 圆弧（角度制，0 = 正右，顺时针，屏幕 y 向下）
pub fn arc(cx: i32, cy: i32, r: i32, a0: i32, a1: i32, wid: i32, c: u32) {
    let steps = r.max(12);
    let mut i = 0;
    let mut prev: Option<(i32, i32)> = None;
    while i <= steps {
        let ang = a0 + (a1 - a0) * i / steps;
        let x = cx + r * cos_deg(ang) / 1000;
        let y = cy + r * sin_deg(ang) / 1000;
        if let Some((px, py)) = prev { line(px, py, x, y, wid, c); }
        prev = Some((x, y));
        i += 1;
    }
}

/// 圆环（粗细独立）
pub fn ring(cx: i32, cy: i32, r: i32, wid: i32, c: u32) {
    let half = (wid.max(1) * 128) as i64;
    let rr = (r * 256) as i64;
    let pad = wid + 2;
    let mut y = cy - r - pad;
    while y <= cy + r + pad {
        let mut x = cx - r - pad;
        while x <= cx + r + pad {
            let dx = ((x - cx) as i64) << 8;
            let dy = ((y - cy) as i64) << 8;
            let d2 = dx * dx + dy * dy;
            let d = isq64(d2.max(0) as u64) as i64;
            let cov = ((half + 128 - (d - rr).abs()) * 255 / 256).clamp(0, 255);
            if cov > 4 { plot(x, y, c, cov as u32); }
            x += 1;
        }
        y += 1;
    }
}


/// 圆角矩形描边
pub fn rrect_stroke(x: i32, y: i32, w: i32, h: i32, r: i32, wid: i32, c: u32) {
    if w <= 0 || h <= 0 { return; }
    let r = r.min(w / 2).min(h / 2).max(1);
    let hw = (wid.max(1) + 1) / 2;
    line(x + r, y + hw, x + w - r, y + hw, wid, c);
    line(x + r, y + h - hw, x + w - r, y + h - hw, wid, c);
    line(x + hw, y + r, x + hw, y + h - r, wid, c);
    line(x + w - hw, y + r, x + w - hw, y + h - r, wid, c);
    arc(x + r, y + r, r - hw, 180, 270, wid, c);
    arc(x + w - r, y + r, r - hw, 270, 360, wid, c);
    arc(x + r, y + h - r, r - hw, 90, 180, wid, c);
    arc(x + w - r, y + h - r, r - hw, 0, 90, wid, c);
}

/// 柔光晕：单遍半径衰减（不用 sqrt，也不叠几十个圆）
const BAYER4: [[u8; 4]; 4] = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
];

/// 光晕：二次衰减 + 有序抖动，避免暗底上出现明显的方形边界
pub fn glow(cx: i32, cy: i32, r: i32, c: u32, a: u32) {
    if r <= 0 || a == 0 { return; }
    let r2 = (r as i64) * (r as i64);
    let x0 = (cx - r).max(0);
    let y0 = (cy - r).max(0);
    let x1 = (cx + r).min(W);
    let y1 = (cy + r).min(H);
    let mut y = y0;
    while y < y1 {
        let dy = (y - cy) as i64;
        let mut x = x0;
        while x < x1 {
            let dx = (x - cx) as i64;
            let d2 = dx * dx + dy * dy;
            if d2 < r2 {
                let k = r2 - d2;
                let al = (a as i64 * k / r2) * k / r2;
                let base = al / 16;
                let frac = al % 16;
                let dth = if frac > BAYER4[(y & 3) as usize][(x & 3) as usize] as i64 { 1 } else { 0 };
                let aa = (base + dth) as u32;
                if aa > 0 { plot(x, y, c, aa); }
            }
            x += 1;
        }
        y += 1;
    }
}

// ---------------- 文字 ----------------

/// 字号档位：16 / 24 / 32 三套原生点阵，其它字号按最近档位缩放
fn tier(size: i32) -> i32 {
    if size >= 28 { 32 } else if size >= 20 { 24 } else { 16 }
}

fn glyph_of(c: char, t: i32) -> Option<(&'static [u8], i32, i32)> {
    if c.is_ascii() {
        let code = c as u8;
        if code >= crate::font::ASCII_FIRST && code <= crate::font::ASCII_LAST {
            let idx = (code - crate::font::ASCII_FIRST) as usize;
            return match t {
                32 => Some((&crate::font::ASCII32[idx][..], 20, 32)),
                24 => Some((&crate::font::ASCII24[idx][..], 16, 24)),
                _ => Some((&font_ui::UI_ASCII[idx][..], 10, 16)),
            };
        }
        return None;
    }
    let mut i = 0;
    while i < crate::font::CJK_CHARS.len() {
        if crate::font::CJK_CHARS[i] == c {
            return match t {
                32 => Some((&crate::font::CJK_BITS32[i][..], 32, 32)),
                24 => Some((&crate::font::CJK_BITS24[i][..], 24, 24)),
                _ => Some((&crate::font::CJK_BITS[i][..], 16, 16)),
            };
        }
        i += 1;
    }
    None
}

#[inline]
fn nib(bits: &[u8], gw: i32, gh: i32, x: i32, y: i32) -> u32 {
    if x < 0 || y < 0 || x >= gw || y >= gh { return 0; }
    let bpr = (gw / 2) as usize;
    let idx = y as usize * bpr + (x / 2) as usize;
    if idx >= bits.len() { return 0; }
    let b = bits[idx];
    let v = if x % 2 == 0 { b >> 4 } else { b & 0x0f };
    (v as u32) * 17
}

fn draw_glyph_scaled(x: i32, y: i32, bits: &[u8], gw: i32, gh: i32, size: i32, color: u32) {
    let dw = size * gw / gh;
    let dh = size;
    let mut dy = 0;
    while dy < dh {
        let sy = dy * gh * 256 / dh.max(1);
        let sy0 = sy >> 8;
        let fy = (sy & 0xff) as u32;
        let mut dx = 0;
        while dx < dw {
            let sx = dx * gw * 256 / dw.max(1);
            let sx0 = sx >> 8;
            let fx = (sx & 0xff) as u32;
            let a00 = nib(bits, gw, gh, sx0, sy0);
            let a10 = nib(bits, gw, gh, sx0 + 1, sy0);
            let a01 = nib(bits, gw, gh, sx0, sy0 + 1);
            let a11 = nib(bits, gw, gh, sx0 + 1, sy0 + 1);
            let top = a00 * (256 - fx) + a10 * fx;
            let bot = a01 * (256 - fx) + a11 * fx;
            let a = ((top * (256 - fy) + bot * fy) >> 16).min(255);
            if a > 6 { plot(x + dx, y + dy, color, a); }
            dx += 1;
        }
        dy += 1;
    }
}

/// 画一段文字，返回结束的 x 坐标。size 是字身高度（16 = 源点阵一像素对一像素）
/// ASCII 比例字宽：返回 (墨迹左偏移, 推进宽度, 格子高)，均为该字号档的原生像素。
/// 之前每个字符都按整格推进，英文看起来像等宽字体；改成按墨迹度量后，
/// i/l 收窄、m/w 放宽，观感才接近真正的无衬线正文。
#[inline]
fn ascii_metric(code: u8, t: i32) -> (i32, i32, i32) {
    let i = (code - crate::font::ASCII_FIRST) as usize;
    match t {
        32 => (crate::font::ASCII32_L[i] as i32, crate::font::ASCII32_ADV[i] as i32, 32),
        24 => (crate::font::ASCII24_L[i] as i32, crate::font::ASCII24_ADV[i] as i32, 24),
        _ => (font_ui::UI_L[i] as i32, font_ui::UI_ADV[i] as i32, 16),
    }
}

#[inline]
fn char_adv(ch: char, t: i32, size: i32) -> i32 {
    if ch == ' ' { return (size * 5 / 16).max(3); }
    if ch.is_ascii() {
        let (_, adv, gh) = ascii_metric(ch as u8, t);
        // 窄字母（i/l/r/t/f/./括号）墨迹本来就窄，下限取 3/16 字高即可；
        // 以前用 5/16 会把这些字强行顶宽，英文单词被拉成一字一空隙。
        return (size * adv / gh).max(size * 3 / 16) + (size / 16).max(1);
    }
    size
}

pub fn text(x: i32, y: i32, s: &str, size: i32, color: u32) -> i32 {
    if size <= 0 { return x; }
    let mut cx = x;
    let t = tier(size);
    for ch in s.chars() {
        if ch == ' ' { cx += char_adv(' ', t, size); continue; }
        match glyph_of(ch, t) {
            Some((bits, gw, gh)) => {
                let dx = if ch.is_ascii() {
                    size * ascii_metric(ch as u8, t).0 / gh
                } else { 0 };
                if t == 16 && size <= 16 && sc(size) == size {
                    let mut tmp = [0u8; 4];
                    let st = ch.encode_utf8(&mut tmp);
                    if cx - dx >= 0 && y >= 0 {
                        fb::draw_text_ui((cx - dx) as u32, y as u32, st, color);
                    }
                } else {
                    draw_glyph_scaled(cx - dx, y, bits, gw, gh, size, color);
                }
                cx += char_adv(ch, t, size);
            }
            None => { cx += size * 3 / 4; }
        }
    }
    cx
}

pub fn text_w(s: &str, size: i32) -> i32 {
    let mut w = 0;
    let t = tier(size);
    for ch in s.chars() {
        if ch == ' ' { w += char_adv(' ', t, size); continue; }
        if glyph_of(ch, t).is_none() { w += size * 3 / 4; continue; }
        w += char_adv(ch, t, size);
    }
    w
}

pub fn text_c(cx: i32, y: i32, s: &str, size: i32, color: u32) {
    text(cx - text_w(s, size) / 2, y, s, size, color);
}

pub fn text_r(rx: i32, y: i32, s: &str, size: i32, color: u32) {
    text(rx - text_w(s, size), y, s, size, color);
}

// ---------------- 数字 ----------------

/// 把数字写进调用方给的缓冲，返回切片长度；返回的是 &str
pub fn num_str(buf: &mut [u8], mut v: u64, pad: usize) -> &str {
    let mut tmp = [0u8; 20];
    let mut n = 0usize;
    if v == 0 { tmp[0] = b'0'; n = 1; }
    while v > 0 { tmp[n] = b'0' + (v % 10) as u8; v /= 10; n += 1; }
    let mut out = 0usize;
    while out + n < pad { buf[out] = b'0'; out += 1; }
    while n > 0 {
        buf[out] = tmp[n - 1];
        out += 1;
        n -= 1;
    }
    core::str::from_utf8(&buf[..out]).unwrap_or("?")
}

// ---------------- 缓动 ----------------

pub fn now_ms() -> u64 { timer::now_ms() }

pub fn ease_out(t: u32) -> u32 {
    let t = t.min(256) as i32;
    let inv = 256 - t;
    (256 - (inv * inv / 256)) as u32
}

pub fn ease_io(t: u32) -> u32 {
    let t = t.min(256) as i32;
    if t < 128 { (2 * t * t / 256) as u32 } else { let u = 256 - t; (256 - 2 * u * u / 256) as u32 }
}

// ---------------- 矢量数字（大时钟用） ----------------

/// 在 (x,y) 起、高 h 的位置画一个数字/冒号，返回结束 x
/// 全局笔画权重（%），供细体大时钟临时调细；默认 9 与设计稿一致
static mut SW_PCT: i32 = 9;
pub fn stroke_pct(p: i32) { unsafe { SW_PCT = if p < 4 { 4 } else if p > 14 { 14 } else { p }; } }
fn sw_pct() -> i32 { unsafe { SW_PCT } }

/// 大数字：直接取 Inter Light 的 176px 点阵缩小，不再手绘矢量。
/// 以前 '3' 的两段圆弧接缝有凹口、'5' 的竖笔接不上碗形，放大到 176px 很显眼。
fn nib255(bits: &[u8], w: usize, x: usize, y: usize, sh: usize) -> u32 {
    let stride = (w + 1) / 2;
    let x = x.min(w.saturating_sub(1));
    let y = y.min(sh.saturating_sub(1));
    let idx = y * stride + x / 2;
    if idx >= bits.len() { return 0; }
    let b = bits[idx];
    let v = if x % 2 == 0 { b >> 4 } else { b & 0x0f };
    (v as u32) * 17
}

fn draw_digit_scaled(x: i32, y: i32, gi: usize, dw: i32, dh: i32, color: u32) {
    if dw <= 0 || dh <= 0 { return; }
    let w = crate::digits::DG_W[gi] as usize;
    let sh = crate::digits::DG_HH[gi] as usize;
    let stride = (w + 1) / 2;
    let off = crate::digits::DG_OFF[gi] as usize;
    let end = (off + stride * sh).min(crate::digits::DG_DATA.len());
    if off >= end { return; }
    let bits = &crate::digits::DG_DATA[off..end];
    let mut dy = 0;
    while dy < dh {
        let sy = (dy as usize * sh * 256) / dh as usize;
        let sy0 = sy >> 8;
        let fy = (sy & 0xff) as u32;
        let mut dx = 0;
        while dx < dw {
            let sx = (dx as usize * w * 256) / dw as usize;
            let sx0 = sx >> 8;
            let fx = (sx & 0xff) as u32;
            let a00 = nib255(bits, w, sx0, sy0, sh);
            let a10 = nib255(bits, w, sx0 + 1, sy0, sh);
            let a01 = nib255(bits, w, sx0, sy0 + 1, sh);
            let a11 = nib255(bits, w, sx0 + 1, sy0 + 1, sh);
            let top = a00 * (256 - fx) + a10 * fx;
            let bot = a01 * (256 - fx) + a11 * fx;
            let a = ((top * (256 - fy) + bot * fy) >> 16).min(255);
            if a > 6 { plot(x + dx, y + dy, color, a); }
            dx += 1;
        }
        dy += 1;
    }
}

/// 数字墨迹占调用方 h 的 88%（与旧矢量版占位一致，调用点不用改）
const DIGIT_INK_PCT: i32 = 88;

pub fn digit(c: char, x: i32, y: i32, h: i32, color: u32) -> i32 {
    let gi = match c {
        '0'..='9' => Some((c as u8 - b'0') as usize),
        ':' => Some(10),
        _ => None,
    };
    let gi = match gi {
        Some(v) => v,
        None => return x + digit_w(c, h),
    };
    let ih = (h * DIGIT_INK_PCT / 100).max(4);
    let top = y + h * 6 / 100;
    let sc = |v: i32| (v * ih / crate::digits::DG_H as i32).max(1);
    let dw = sc(crate::digits::DG_W[gi] as i32);
    let dh = sc(crate::digits::DG_HH[gi] as i32);
    let pitch = digit_w(c, h);
    let adv_i = crate::digits::DG_ADV[gi] as i32 * ih / crate::digits::DG_H as i32;
    // tabular：窄字（1）在自己的推进框里居中，整行才不会左右抖
    let dx = (pitch - adv_i) / 2 + crate::digits::DG_DX[gi] as i32 * ih / crate::digits::DG_H as i32;
    let dy = crate::digits::DG_DY[gi] as i32 * ih / crate::digits::DG_H as i32;
    draw_digit_scaled(x + dx, top + dy, gi, dw, dh, color);
    x + pitch
}

pub fn digit_w(c: char, h: i32) -> i32 {
    let ih = (h * DIGIT_INK_PCT / 100).max(4);
    let adv = match c {
        ':' => 67,
        ' ' => return h * 22 / 100,
        _ => 150, // tabular 推进：0-9 统一取最宽
    };
    (adv * ih / crate::digits::DG_H as i32).max(2)
}

pub fn digit_str(s: &str, x: i32, y: i32, h: i32, color: u32) -> i32 {
    let mut cx = x;
    for c in s.chars() {
        cx = digit(c, cx, y, h, color);
    }
    cx
}

pub fn digit_str_w(s: &str, h: i32) -> i32 {
    let mut w = 0;
    for c in s.chars() { w += digit_w(c, h); }
    w
}

pub fn digit_center(cx: i32, y: i32, s: &str, h: i32, color: u32) {
    digit_str(s, cx - digit_str_w(s, h) / 2, y, h, color);
}

/// 实心四芒星（小尺寸标志）
pub fn sparkle(cx: i32, cy: i32, r: i32, color: u32) {
    let k = (r * 26 / 100).max(1);
    tri(cx, cy - r, cx + k, cy - k, cx - k, cy - k, color);
    tri(cx, cy + r, cx + k, cy + k, cx - k, cy + k, color);
    tri(cx - r, cy, cx - k, cy - k, cx - k, cy + k, color);
    tri(cx + r, cy, cx + k, cy - k, cx + k, cy + k, color);
}

pub fn tri(ax: i32, ay: i32, bx: i32, by: i32, cx: i32, cy: i32, color: u32) {
    let ymin = ay.min(by).min(cy);
    let ymax = ay.max(by).max(cy);
    let mut y = ymin;
    while y <= ymax {
        let mut xl = i32::MAX;
        let mut xr = i32::MIN;
        let edges = [(ax, ay, bx, by), (bx, by, cx, cy), (cx, cy, ax, ay)];
        for &(x0, y0, x1, y1) in edges.iter() {
            if (y0 <= y && y1 >= y) || (y1 <= y && y0 >= y) {
                if y1 == y0 {
                    xl = xl.min(x0).min(x1);
                    xr = xr.max(x0).max(x1);
                } else {
                    let t = (y - y0) as i64 * 256 / (y1 - y0) as i64;
                    let xx = x0 as i64 + ((x1 - x0) as i64 * t) / 256;
                    xl = xl.min(xx as i32);
                    xr = xr.max(xx as i32);
                }
            }
        }
        if xl <= xr { rect(xl, y, xr - xl + 1, 1, color); }
        y += 1;
    }
}
