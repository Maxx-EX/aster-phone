// Aster Phone — 软键盘（终端用）
#![allow(static_mut_refs)]

use super::paint::{self, text_c, W};
use super::theme::{ACCENT, TEXT, TEXT2};

pub const K_BACK: u16 = 300;
pub const K_ENTER: u16 = 301;
pub const K_SHIFT: u16 = 302;
pub const K_MODE: u16 = 303;
pub const K_SPACE: u16 = 304;

pub const H_KB: i32 = 470;

static mut SYM: bool = false;
static mut SHIFT: bool = false;

const ROW0: [&str; 10] = ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"];
const ROW1: [&str; 9] = ["a", "s", "d", "f", "g", "h", "j", "k", "l"];
const ROW2: [&str; 7] = ["z", "x", "c", "v", "b", "n", "m"];
const SROW0: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
const SROW1: [&str; 10] = ["-", "/", ":", ";", "(", ")", "$", "&", "@", "\""];
const SROW2: [&str; 7] = [".", ",", "?", "!", "'", "*", "+"];

fn glyph(x: i32, y: i32, w: i32, k: u8, col: u32) {
    let cx = x + w / 2;
    let cy = y + 42;
    match k {
        0 => {
            // shift：上箭头
            paint::poly(&[(cx - 15, cy + 2), (cx, cy - 13), (cx + 15, cy + 2)], 4, col);
            paint::rect(cx - 2, cy - 2, 5, 16, col);
        }
        1 => {
            // 退格
            paint::poly(&[(cx - 17, cy), (cx - 6, cy - 12), (cx + 17, cy - 12),
                          (cx + 17, cy + 12), (cx - 6, cy + 12)], 3, col);
            paint::line(cx - 1, cy - 5, cx + 10, cy + 5, 3, col);
            paint::line(cx + 10, cy - 5, cx - 1, cy + 5, 3, col);
        }
        _ => {
            // 回车
            paint::poly(&[(cx + 12, cy - 12), (cx + 12, cy + 4), (cx - 10, cy + 4)], 3, col);
            paint::poly(&[(cx - 4, cy - 3), (cx - 12, cy + 4), (cx - 4, cy + 11)], 3, col);
        }
    }
}

fn key(x: i32, y: i32, w: i32, label: &str, special: bool, active: bool) {
    let bg = if active { ACCENT } else if special { 0xDEE4EE } else { 0xFFFFFF };
    let fg = if active { 0xFFFFFF } else { TEXT };
    paint::rrect(x, y, w, 84, 18, bg);
    let fs = if label.len() > 2 { 17 } else if label.len() > 1 { 20 } else { 26 };
    text_c(x + w / 2, y + 24, label, fs, fg);
}

pub fn draw(top: i32) {
    paint::rect(0, top, W, H_KB_PAD, 0xF2F5FA);
    paint::rect(0, top, W, 1, 0xCFD8E5);
    let kw = 64;
    let gap = 6;
    let x0 = (W - (kw * 10 + gap * 9)) / 2;
    let mut y = top + 16;
    unsafe {
        let sym = SYM;
        let shift = SHIFT;
        let mut i: i32 = 0;
        while i < 10 {
            let l = if sym { SROW0[i as usize] } else { up(ROW0[i as usize], shift) };
            key(x0 + i * (kw + gap), y, kw, l, false, false);
            i += 1;
        }
        y += 92;
        i = 0;
        let r1w = kw + gap;
        let x1 = (W - (r1w * 9 - gap)) / 2;
        while i < 9 {
            let l = if sym { SROW1[i as usize] } else { up(ROW1[i as usize], shift) };
            key(x1 + i * r1w, y, r1w - gap, l, false, false);
            i += 1;
        }
        y += 92;
        // shift + 7 + backspace
        paint::rrect(x0, y, kw, 84, 18, if shift { ACCENT } else { 0xDEE4EE });
        glyph(x0, y, kw, 0, if shift { 0xFFFFFF } else { TEXT });
        i = 0;
        while i < 7 {
            let l = if sym { SROW2[i as usize] } else { up(ROW2[i as usize], shift) };
            key(x0 + (i + 1) * (kw + gap), y, kw, l, false, false);
            i += 1;
        }
        paint::rrect(x0 + 8 * (kw + gap), y, kw, 84, 18, 0xDEE4EE);
        glyph(x0 + 8 * (kw + gap), y, kw, 1, TEXT);
        y += 92;
        key(x0, y, 96, if sym { "ABC" } else { "123" }, true, false);
        key(x0 + 104, y, 150, ",", true, false);
        key(x0 + 262, y, 218, "空格", true, false);
        key(x0 + 488, y, 96, ".", true, false);
        paint::rrect(x0 + 592, y, 64, 84, 18, ACCENT);
        glyph(x0 + 592, y, 64, 2, 0xFFFFFF);
    }
}

const H_KB_PAD: i32 = H_KB;

fn up(s: &str, shift: bool) -> &'static str {
    // 只处理 A-Z 的 26 个字母，用静态表避免分配
    if !shift { return leak(s); }
    match s {
        "q" => "Q", "w" => "W", "e" => "E", "r" => "R", "t" => "T", "y" => "Y", "u" => "U",
        "i" => "I", "o" => "O", "p" => "P", "a" => "A", "s" => "S", "d" => "D", "f" => "F",
        "g" => "G", "h" => "H", "j" => "J", "k" => "K", "l" => "L", "z" => "Z", "x" => "X",
        "c" => "C", "v" => "V", "b" => "B", "n" => "N", "m" => "M", _ => leak(s),
    }
}

fn leak(s: &str) -> &'static str {
    // 输入表全是静态字面量
    unsafe { core::mem::transmute::<&str, &'static str>(s) }
}

/// 命中键盘，返回键值；0 表示没点中
pub fn hit(x: i32, y: i32, top: i32) -> u16 {
    let kw = 64;
    let gap = 6;
    let x0 = (W - (kw * 10 + gap * 9)) / 2;
    unsafe {
        let sym = SYM;
        let shift = SHIFT;
        let mut r = 0;
        while r < 4 {
            let ry = top + 16 + r * 92;
            if y >= ry && y < ry + 84 {
                if r == 3 {
                    if x >= x0 && x < x0 + 96 { SYM = !sym; return 0; }
                    if x >= x0 + 104 && x < x0 + 254 { return b',' as u16; }
                    if x >= x0 + 262 && x < x0 + 480 { return K_SPACE; }
                    if x >= x0 + 488 && x < x0 + 584 { return b'.' as u16; }
                    if x >= x0 + 592 { return K_ENTER; }
                    return 0;
                }
                if r == 2 {
                    if x >= x0 && x < x0 + kw { SHIFT = !shift; return K_SHIFT; }
                    if x >= x0 + 8 * (kw + gap) { return K_BACK; }
                    let i = (x - x0 - kw - gap) / (kw + gap);
                    if i >= 0 && i < 7 {
                        let s = if sym { SROW2[i as usize] } else { ROW2[i as usize] };
                        let s = up(s, shift);
                        return s.as_bytes()[0] as u16;
                    }
                    return 0;
                }
                if r == 1 {
                    let r1w = kw + gap;
                    let x1 = (W - (r1w * 9 - gap)) / 2;
                    let i = (x - x1) / r1w;
                    if i >= 0 && i < 9 {
                        let s = if sym { SROW1[i as usize] } else { ROW1[i as usize] };
                        let s = up(s, shift);
                        return s.as_bytes()[0] as u16;
                    }
                    return 0;
                }
                let i = (x - x0) / (kw + gap);
                if i >= 0 && i < 10 {
                    let s = if sym { SROW0[i as usize] } else { ROW0[i as usize] };
                    let s = up(s, shift);
                    return s.as_bytes()[0] as u16;
                }
            }
            r += 1;
        }
    }
    0
}

/// 顶栏提示当前输入法状态
pub fn hint(y: i32) {
    unsafe {
        if SHIFT { text_c(W / 2, y, "SHIFT", 13, TEXT2); }
        if SYM { text_c(W / 2, y, "符号", 13, TEXT2); }
    }
}