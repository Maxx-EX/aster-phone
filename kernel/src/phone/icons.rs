// Aster Phone — 图标（全部矢量手绘，无位图资源）
#![allow(static_mut_refs)]

use super::paint::{self, line, poly};

pub const CLOCK: u8 = 0;
pub const CAL: u8 = 1;
pub const CALC: u8 = 2;
pub const SETTINGS: u8 = 3;
pub const TERM: u8 = 4;
pub const TASKS: u8 = 5;
pub const FILES: u8 = 6;
pub const ABOUT: u8 = 7;
pub const XING: u8 = 8;
pub const TOUCH: u8 = 9;
pub const ANIM: u8 = 10;
pub const LOCK: u8 = 11;
pub const WIFI: u8 = 12;
pub const BATT: u8 = 13;
pub const BACK: u8 = 14;
pub const POWER: u8 = 15;
pub const CHEV: u8 = 16;
pub const SEARCH: u8 = 17;
pub const STAR: u8 = 18;
pub const FLASH: u8 = 19;
pub const CAMERA: u8 = 20;

/// 在 (x,y,s,s) 的方框里画一个图标，col 为线色
pub fn draw(k: u8, x: i32, y: i32, s: i32, col: u32) {
    let cx = x + s / 2;
    let cy = y + s / 2;
    let u = s as f32 / 100.0;
    let px = |v: f32| (v * u + 0.5) as i32;
    let w = (s / 11).max(2);
    match k {
        CLOCK => {
            paint::ring(cx, cy, px(34.0), w, col);
            line(cx, cy, cx, cy - px(20.0), w, col);
            line(cx, cy, cx + px(15.0), cy + px(8.0), w, col);
        }
        CAL => {
            paint::rrect_stroke(cx - px(30.0), cy - px(26.0), px(60.0), px(56.0), px(10.0), w, col);
            line(cx - px(30.0), cy - px(10.0), cx + px(30.0), cy - px(10.0), (w - 1).max(1), col);
            line(cx - px(17.0), cy - px(33.0), cx - px(17.0), cy - px(24.0), w, col);
            line(cx + px(17.0), cy - px(33.0), cx + px(17.0), cy - px(24.0), w, col);
            let mut i = 0;
            while i < 3 {
                let mut j = 0;
                while j < 3 {
                    paint::circle(cx - px(17.0) + i * px(17.0), cy + px(3.0) + j * px(13.0), px(3.2), col);
                    j += 1;
                }
                i += 1;
            }
        }
        CALC => {
            paint::rrect_stroke(cx - px(27.0), cy - px(32.0), px(54.0), px(64.0), px(11.0), w, col);
            line(cx - px(15.0), cy - px(18.0), cx + px(15.0), cy - px(18.0), w, col);
            let mut j = 0;
            while j < 3 {
                paint::circle(cx - px(12.0) + j * px(12.0), cy + px(0.0), px(3.6), col);
                paint::circle(cx - px(12.0) + j * px(12.0), cy + px(14.0), px(3.6), col);
                j += 1;
            }
        }
        SETTINGS => {
            let rows = [-16.0f32, 0.0, 16.0];
            let knobs = [7.0f32, -11.0, 3.0];
            let mut i = 0;
            while i < 3 {
                let yy = cy + px(rows[i]);
                line(cx - px(28.0), yy, cx + px(28.0), yy, (w - 1).max(1), col);
                paint::circle(cx + px(knobs[i]), yy, px(5.5), col);
                i += 1;
            }
        }
        TERM => {
            paint::rrect_stroke(cx - px(31.0), cy - px(26.0), px(62.0), px(52.0), px(13.0), w, col);
            poly(&[(cx - px(15.0), cy - px(9.0)), (cx - px(5.0), cy), (cx - px(15.0), cy + px(9.0))], (w - 1).max(2), col);
            line(cx + px(3.0), cy + px(9.0), cx + px(15.0), cy + px(9.0), (w - 1).max(2), col);
        }
        TASKS => {
            let mut i = 0;
            while i < 3 {
                let yy = cy - px(18.0) + i * px(18.0);
                paint::circle(cx - px(23.0), yy, px(3.6), col);
                line(cx - px(12.0), yy, cx + px(25.0) - i * px(7.0), yy, (w - 1).max(2), col);
                i += 1;
            }
        }
        FILES => {
            poly(&[
                (cx - px(30.0), cy - px(6.0)),
                (cx - px(30.0), cy - px(24.0)),
                (cx - px(12.0), cy - px(24.0)),
                (cx - px(6.0), cy - px(16.0)),
                (cx + px(30.0), cy - px(16.0)),
                (cx + px(30.0), cy + px(22.0)),
                (cx - px(30.0), cy + px(22.0)),
                (cx - px(30.0), cy - px(6.0)),
            ], w, col);
        }
        ABOUT => {
            paint::ring(cx, cy, px(31.0), w, col);
            paint::circle(cx, cy - px(14.0), px(3.6), col);
            line(cx, cy - px(4.0), cx, cy + px(15.0), w, col);
        }
        XING => {
            poly(&[(cx, cy - px(32.0)), (cx + px(9.0), cy - px(9.0)), (cx + px(32.0), cy), (cx + px(9.0), cy + px(9.0))], 2, col);
            poly(&[(cx, cy + px(32.0)), (cx - px(9.0), cy + px(9.0)), (cx - px(32.0), cy), (cx - px(9.0), cy - px(9.0))], 2, col);
        }
        TOUCH => {
            paint::ring(cx - px(4.0), cy - px(4.0), px(7.0), w, col);
            paint::arc(cx - px(4.0), cy - px(4.0), px(19.0), 120, 400, (w - 1).max(1), col);
            paint::arc(cx - px(4.0), cy - px(4.0), px(31.0), 150, 420, (w - 1).max(1), col);
        }
        ANIM => {
            let mut i = 0;
            while i < 6 {
                let a = i * 60;
                let x1 = cx + paint::cos_deg(a) * px(33.0) / 1000;
                let y1 = cy + paint::sin_deg(a) * px(33.0) / 1000;
                let x0 = cx + paint::cos_deg(a) * px(7.0) / 1000;
                let y0 = cy + paint::sin_deg(a) * px(7.0) / 1000;
                line(x0, y0, x1, y1, 2, col);
                i += 1;
            }
            paint::circle(cx, cy, px(4.5), col);
        }
        LOCK => {
            paint::arc(cx, cy - px(12.0), px(14.0), 180, 360, (w - 1).max(2), col);
            paint::rrect_stroke(cx - px(23.0), cy - px(2.0), px(46.0), px(34.0), px(10.0), w, col);
        }
        WIFI => {
            paint::arc(cx, cy + px(11.0), px(26.0), 218, 322, 2, col);
            paint::arc(cx, cy + px(11.0), px(17.0), 218, 322, 2, col);
            paint::arc(cx, cy + px(11.0), px(8.0), 218, 322, 2, col);
            paint::circle(cx, cy + px(11.0), 2, col);
        }
        BATT => {
            let bw = s * 54 / 100;
            let bh = s * 26 / 100;
            let bx = cx - bw / 2 - 1;
            let by = cy - bh / 2;
            paint::rrect_stroke(bx, by, bw, bh, bh / 3, 2, col);
            paint::rrect(bx + 3, by + 3, (bw - 6) * 3 / 4, bh - 6, (bh - 6) / 3, col);
            paint::rrect(bx + bw + 1, by + bh / 3, 3, bh / 3, 1, col);
        }
        BACK => {
            poly(&[(cx + px(8.0), cy - px(14.0)), (cx - px(8.0), cy), (cx + px(8.0), cy + px(14.0))], 2, col);
        }
        CHEV => {
            poly(&[(cx - px(5.0), cy - px(10.0)), (cx + px(6.0), cy), (cx - px(5.0), cy + px(10.0))], 2, col);
        }
        POWER => {
            paint::arc(cx, cy + px(3.0), px(24.0), 300, 240, (w - 1).max(2), col);
            line(cx, cy - px(30.0), cx, cy - px(4.0), (w - 1).max(2), col);
        }
        SEARCH => {
            paint::ring(cx - px(6.0), cy - px(6.0), px(16.0), 2, col);
            line(cx + px(5.0), cy + px(5.0), cx + px(18.0), cy + px(18.0), 2, col);
        }
        FLASH => {
            poly(&[(cx - px(8.0), cy - px(30.0)), (cx + px(16.0), cy - px(2.0)), (cx + px(2.0), cy - px(2.0)),
                   (cx + px(8.0), cy + px(30.0)), (cx - px(16.0), cy + px(2.0)), (cx - px(2.0), cy + px(2.0))],
                 (w - 1).max(2), col);
        }
        CAMERA => {
            paint::rrect_stroke(cx - px(30.0), cy - px(20.0), px(60.0), px(44.0), px(10.0), w, col);
            paint::ring(cx, cy + px(2.0), px(13.0), w, col);
            paint::rect(cx - px(10.0), cy - px(27.0), px(20.0), w + 2, col);
        }
        STAR => {
            let mut i = 0;
            while i < 6 {
                let a = i * 60;
                let x1 = cx + paint::cos_deg(a) * px(30.0) / 1000;
                let y1 = cy + paint::sin_deg(a) * px(30.0) / 1000;
                line(cx, cy, x1, y1, 3, col);
                i += 1;
            }
        }
        _ => {}
    }
}

/// 图标配色：返回 (顶色, 底色)
pub fn tint(k: u8) -> (u32, u32) {
    match k {
        CLOCK => (0x6E7DFF, 0x3B3F9E),
        CAL => (0xFF8A7A, 0xC0443C),
        CALC => (0x69D2A0, 0x2C7A57),
        SETTINGS => (0x8E9BB2, 0x4A5468),
        TERM => (0x3FD2C7, 0x166F6B),
        TASKS => (0xF2B45E, 0xA66A16),
        FILES => (0x7FB2FF, 0x2E5FA8),
        ABOUT => (0x9D8CFF, 0x5140A8),
        XING => (0xE68FB6, 0x9C3F69),
        TOUCH => (0x63C7FF, 0x1E6E9E),
        ANIM => (0xFFD27F, 0xB07A1E),
        LOCK => (0xB9C4D6, 0x5B6577),
        _ => (0x8E9BB2, 0x4A5468),
    }
}