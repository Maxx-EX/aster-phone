// Aster Phone — 图标：统一线宽的单色线稿，画在 100×100 的虚拟画布里
//
// 设计约束（改图标时请守住）：
//   · 线宽 = 图块的 5.4%（124px 图块 ≈ 7px），细节线用 3/4 线宽
//   · 所有外轮廓共用同一套圆角（1/3 半径），端点靠 line() 的圆刷子收口
//   · 只用线，不用大色块；实心只留给"点"（直径 ≤ 7）
//   · 内切安全区 92×92，别贴边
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
pub const SHIELD: u8 = 21;
pub const NET: u8 = 22;
pub const INSTALL: u8 = 23;
pub const STORE: u8 = 24;
pub const UPDATE: u8 = 25;
pub const APK: u8 = 26;
pub const SUN: u8 = 27;
pub const CLOUD: u8 = 28;
pub const BLUETOOTH: u8 = 29;
pub const DATA: u8 = 30;
pub const MOON: u8 = 31;
pub const VOL: u8 = 32;
pub const BRIGHT: u8 = 33;
pub const DIAL: u8 = 34;

/// 在 (x,y,s,s) 的方框里画一个图标，col 为线色
pub fn draw(k: u8, x: i32, y: i32, s: i32, col: u32) {
    let cx = x + s / 2;
    let cy = y + s / 2;
    let u = s as f32 / 100.0;
    let px = |v: f32| (v * u + 0.5) as i32;
    let w = ((s as f32) * 0.044 + 0.5) as i32;
    let w = w.max(2);
    let thin = ((s as f32) * 0.033 + 0.4) as i32;
    let thin = thin.max(2);
    match k {
        CLOCK => {
            paint::ring(cx, cy, px(33.0), w, col);
            // 时针 / 分针：端点留出 6 的空隙，视觉上不粘在圆心上
            line(cx, cy, cx, cy - px(19.0), w, col);
            line(cx, cy, cx + px(14.0), cy + px(7.0), w, col);
            paint::circle(cx, cy, px(2.6), col);
        }
        CAL => {
            paint::rrect_stroke(cx - px(30.0), cy - px(27.0), px(60.0), px(56.0), px(14.0), w, col);
            line(cx - px(30.0), cy - px(11.0), cx + px(30.0), cy - px(11.0), w, col);
            line(cx - px(16.0), cy - px(35.0), cx - px(16.0), cy - px(22.0), w, col);
            line(cx + px(16.0), cy - px(35.0), cx + px(16.0), cy - px(22.0), w, col);
            let mut r = 0;
            while r < 2 {
                let mut c = 0;
                while c < 3 {
                    paint::circle(cx - px(15.0) + c * px(15.0), cy + px(3.0) + r * px(15.0), px(2.8), col);
                    c += 1;
                }
                r += 1;
            }
        }
        CALC => {
            paint::rrect_stroke(cx - px(27.0), cy - px(32.0), px(54.0), px(64.0), px(14.0), w, col);
            line(cx - px(16.0), cy - px(19.0), cx + px(16.0), cy - px(19.0), w, col);
            let mut r = 0;
            while r < 2 {
                let mut c = 0;
                while c < 3 {
                    paint::circle(cx - px(13.0) + c * px(13.0), cy + px(2.0) + r * px(16.0), px(3.0), col);
                    c += 1;
                }
                r += 1;
            }
        }
        SETTINGS => {
            let rows = [-16.0f32, 0.0, 16.0];
            let knobs = [9.0f32, -12.0, 5.0];
            let mut i = 0;
            while i < 3 {
                let yy = cy + px(rows[i as usize]);
                line(cx - px(28.0), yy, cx + px(28.0), yy, thin, col);
                paint::circle(cx + px(knobs[i as usize]), yy, px(5.6), col);
                i += 1;
            }
        }
        TERM => {
            paint::rrect_stroke(cx - px(30.0), cy - px(25.0), px(60.0), px(50.0), px(14.0), w, col);
            poly(&[(cx - px(14.0), cy - px(9.0)), (cx - px(4.0), cy), (cx - px(14.0), cy + px(9.0))], thin, col);
            line(cx + px(4.0), cy + px(9.0), cx + px(15.0), cy + px(9.0), thin, col);
        }
        TASKS => {
            let rows = [-16.0f32, 0.0, 16.0];
            let mut i = 0;
            while i < 3 {
                let y = cy + px(rows[i as usize]);
                paint::rrect_stroke(cx - px(26.0), y - px(8.0), px(16.0), px(16.0), px(5.0), thin, col);
                poly(&[(cx - px(23.0), y - px(1.0)), (cx - px(19.0), y + px(3.0)), (cx - px(13.0), y - px(4.0))], thin, col);
                line(cx - px(4.0), y, cx + px(26.0), y, px(6.0), paint::mix(col, 0xFFFFFF, 55));
                i += 1;
            }
        }
        FILES => {
            poly(&[
                (cx - px(29.0), cy + px(23.0)),
                (cx - px(29.0), cy - px(22.0)),
                (cx - px(8.0), cy - px(22.0)),
                (cx - px(2.0), cy - px(13.0)),
                (cx + px(29.0), cy - px(13.0)),
                (cx + px(29.0), cy + px(23.0)),
                (cx - px(29.0), cy + px(23.0)),
            ], w, col);
        }
        ABOUT => {
            paint::ring(cx, cy, px(31.0), w, col);
            paint::circle(cx, cy - px(13.0), px(3.2), col);
            line(cx, cy - px(3.0), cx, cy + px(15.0), w, col);
        }
        XING => {
            poly(&[
                (cx, cy - px(32.0)),
                (cx + px(6.0), cy - px(6.0)),
                (cx + px(32.0), cy),
                (cx + px(6.0), cy + px(6.0)),
                (cx, cy + px(32.0)),
                (cx - px(6.0), cy + px(6.0)),
                (cx - px(32.0), cy),
                (cx - px(6.0), cy - px(6.0)),
                (cx, cy - px(32.0)),
            ], thin, col);
            paint::circle(cx, cy, px(2.8), col);
        }
        TOUCH => {
            paint::circle(cx, cy + px(12.0), px(4.2), col);
            paint::arc(cx, cy + px(12.0), px(15.0), 202, 338, thin, col);
            paint::arc(cx, cy + px(12.0), px(25.0), 206, 334, thin, col);
            paint::arc(cx, cy + px(12.0), px(35.0), 212, 328, thin, col);
        }
        ANIM => {
            let mut i = 0;
            while i < 6 {
                let a = i * 60;
                let x1 = cx + paint::cos_deg(a) * px(33.0) / 1000;
                let y1 = cy + paint::sin_deg(a) * px(33.0) / 1000;
                let x0 = cx + paint::cos_deg(a) * px(8.0) / 1000;
                let y0 = cy + paint::sin_deg(a) * px(8.0) / 1000;
                line(x0, y0, x1, y1, thin, col);
                i += 1;
            }
            paint::circle(cx, cy, px(4.4), col);
        }
        LOCK => {
            paint::arc(cx, cy - px(10.0), px(15.0), 180, 360, thin, col);
            paint::rrect_stroke(cx - px(24.0), cy - px(7.0), px(48.0), px(35.0), px(12.0), w, col);
            paint::circle(cx, cy + px(5.0), px(2.8), col);
            line(cx, cy + px(7.0), cx, cy + px(14.0), thin, col);
        }
        WIFI => {
            let base = cy + px(13.0);
            paint::arc(cx, base, px(27.0), 200, 340, thin, col);
            paint::arc(cx, base, px(18.0), 200, 340, thin, col);
            paint::arc(cx, base, px(9.0), 200, 340, thin, col);
            paint::circle(cx, base, px(2.6), col);
        }
        BATT => {
            let bw = s * 58 / 100;
            let bh = s * 28 / 100;
            let bx = cx - bw / 2 - 1;
            let by = cy - bh / 2;
            paint::rrect_stroke(bx, by, bw, bh, bh / 3, 2, col);
            paint::rrect(bx + 4, by + 4, (bw - 8) * 7 / 10, bh - 8, 2, col);
            paint::rrect(bx + bw + 2, by + bh / 3, 2, bh / 3, 1, col);
        }
        BACK => {
            poly(&[(cx + px(9.0), cy - px(16.0)), (cx - px(8.0), cy), (cx + px(9.0), cy + px(16.0))], w, col);
        }
        CHEV => {
            poly(&[(cx - px(5.0), cy - px(11.0)), (cx + px(7.0), cy), (cx - px(5.0), cy + px(11.0))], thin, col);
        }
        POWER => {
            paint::arc(cx, cy + px(4.0), px(24.0), 300, 240, thin, col);
            line(cx, cy - px(28.0), cx, cy - px(4.0), thin, col);
        }
        SEARCH => {
            paint::ring(cx - px(6.0), cy - px(6.0), px(17.0), thin, col);
            line(cx + px(6.0), cy + px(6.0), cx + px(18.0), cy + px(18.0), thin, col);
        }
        FLASH => {
            poly(&[(cx - px(8.0), cy - px(30.0)), (cx + px(16.0), cy - px(2.0)), (cx + px(2.0), cy - px(2.0)),
                   (cx + px(8.0), cy + px(30.0)), (cx - px(16.0), cy + px(2.0)), (cx - px(2.0), cy + px(2.0))],
                 thin, col);
        }
        CAMERA => {
            paint::rrect_stroke(cx - px(30.0), cy - px(19.0), px(60.0), px(44.0), px(13.0), w, col);
            paint::ring(cx, cy + px(3.0), px(13.0), thin, col);
            line(cx - px(10.0), cy - px(27.0), cx + px(10.0), cy - px(27.0), w, col);
        }
        STAR => {
            let mut i = 0;
            while i < 6 {
                let a = i * 60;
                let x1 = cx + paint::cos_deg(a) * px(32.0) / 1000;
                let y1 = cy + paint::sin_deg(a) * px(32.0) / 1000;
                line(cx, cy, x1, y1, thin, col);
                i += 1;
            }
        }
        SHIELD => {
            poly(&[
                (cx, cy - px(32.0)),
                (cx + px(25.0), cy - px(21.0)),
                (cx + px(25.0), cy + px(3.0)),
                (cx, cy + px(32.0)),
                (cx - px(25.0), cy + px(3.0)),
                (cx - px(25.0), cy - px(21.0)),
                (cx, cy - px(32.0)),
            ], thin, col);
            poly(&[(cx - px(9.0), cy + px(1.0)), (cx - px(2.0), cy + px(9.0)), (cx + px(11.0), cy - px(8.0))], thin, col);
        }
        NET => {
            paint::ring(cx, cy, px(31.0), w, col);
            // 经线：一条竖椭圆 + 上下两条横弧
            paint::poly(&[
                (cx, cy - px(31.0)), (cx + px(13.0), cy - px(16.0)), (cx + px(15.0), cy),
                (cx + px(13.0), cy + px(16.0)), (cx, cy + px(31.0)),
                (cx - px(13.0), cy + px(16.0)), (cx - px(15.0), cy),
                (cx - px(13.0), cy - px(16.0)), (cx, cy - px(31.0)),
            ], thin, col);
            line(cx - px(31.0), cy, cx + px(31.0), cy, thin, col);
            paint::arc(cx, cy + px(31.0), px(28.0), 205, 335, thin, col);
            paint::arc(cx, cy - px(31.0), px(28.0), 25, 155, thin, col);
        }
        INSTALL => {
            paint::rrect_stroke(cx - px(27.0), cy - px(20.0), px(54.0), px(46.0), px(13.0), w, col);
            line(cx, cy - px(12.0), cx, cy + px(8.0), w, col);
            poly(&[(cx - px(9.0), cy - px(1.0)), (cx, cy + px(9.0)), (cx + px(9.0), cy - px(1.0))], w, col);
            line(cx - px(13.0), cy + px(18.0), cx + px(13.0), cy + px(18.0), thin, col);
        }
        STORE => {
            // 购物袋：上方提手 + 圆角袋身
            paint::arc(cx, cy - px(12.0), px(12.0), 185, 355, thin, col);
            poly(&[
                (cx - px(27.0), cy - px(8.0)),
                (cx + px(27.0), cy - px(8.0)),
                (cx + px(23.0), cy + px(28.0)),
                (cx - px(23.0), cy + px(28.0)),
                (cx - px(27.0), cy - px(8.0)),
            ], w, col);
            line(cx - px(9.0), cy + px(3.0), cx - px(9.0), cy + px(10.0), thin, col);
            line(cx + px(9.0), cy + px(3.0), cx + px(9.0), cy + px(10.0), thin, col);
        }
        UPDATE => {
            // 循环箭头
            paint::arc(cx, cy, px(26.0), 35, 300, w, col);
            poly(&[(cx + px(11.0), cy - px(27.0)), (cx + px(27.0), cy - px(17.0)), (cx + px(13.0), cy - px(9.0))], thin, col);
            paint::circle(cx, cy, px(4.0), col);
        }
        APK => {
            // 机器人：圆角头 + 触角 + 双眼 + 躯干
            paint::rrect_stroke(cx - px(18.0), cy - px(16.0), px(36.0), px(28.0), px(10.0), w, col);
            paint::circle(cx - px(7.0), cy - px(3.0), px(2.2), col);
            paint::circle(cx + px(7.0), cy - px(3.0), px(2.2), col);
            line(cx - px(7.0), cy - px(14.0), cx - px(11.0), cy - px(21.0), thin, col);
            line(cx + px(7.0), cy - px(14.0), cx + px(11.0), cy - px(21.0), thin, col);
            paint::rrect_stroke(cx - px(14.0), cy + px(15.0), px(28.0), px(14.0), px(6.0), thin, col);
        }
        SUN => {
            paint::ring(cx, cy, px(14.0), thin, col);
            let mut i = 0;
            while i < 8 {
                let a = i * 45;
                let x0 = cx + paint::cos_deg(a) * px(21.0) / 1000;
                let y0 = cy + paint::sin_deg(a) * px(21.0) / 1000;
                let x1 = cx + paint::cos_deg(a) * px(30.0) / 1000;
                let y1 = cy + paint::sin_deg(a) * px(30.0) / 1000;
                line(x0, y0, x1, y1, thin, col);
                i += 1;
            }
        }
        CLOUD => {
            paint::arc(cx - px(9.0), cy + px(4.0), px(12.0), 150, 360, thin, col);
            paint::arc(cx + px(6.0), cy - px(4.0), px(15.0), 190, 380, thin, col);
            paint::arc(cx + px(18.0), cy + px(5.0), px(10.0), 270, 470, thin, col);
            line(cx - px(20.0), cy + px(16.0), cx + px(27.0), cy + px(16.0), thin, col);
        }
        BLUETOOTH => {
            line(cx, cy - px(30.0), cx, cy + px(30.0), thin, col);
            poly(&[(cx - px(15.0), cy - px(12.0)), (cx + px(15.0), cy + px(12.0)), (cx, cy + px(30.0)),
                   (cx, cy - px(30.0)), (cx + px(15.0), cy - px(12.0)), (cx - px(15.0), cy + px(12.0))], thin, col);
        }
        DATA => {
            // 上下箭头：移动数据
            line(cx - px(12.0), cy - px(26.0), cx - px(12.0), cy + px(26.0), thin, col);
            poly(&[(cx - px(21.0), cy + px(8.0)), (cx - px(12.0), cy + px(20.0)), (cx - px(3.0), cy + px(8.0))], thin, col);
            line(cx + px(12.0), cy - px(26.0), cx + px(12.0), cy + px(26.0), thin, col);
            poly(&[(cx + px(3.0), cy - px(8.0)), (cx + px(12.0), cy - px(20.0)), (cx + px(21.0), cy - px(8.0))], thin, col);
        }
        MOON => {
            paint::arc(cx + px(2.0), cy, px(29.0), 60, 300, thin, col);
            paint::arc(cx + px(14.0), cy - px(6.0), px(26.0), 120, 260, thin, col);
        }
        VOL => {
            poly(&[(cx - px(24.0), cy - px(8.0)), (cx - px(10.0), cy - px(8.0)), (cx + px(4.0), cy - px(22.0)),
                   (cx + px(4.0), cy + px(22.0)), (cx - px(10.0), cy + px(8.0)), (cx - px(24.0), cy + px(8.0)),
                   (cx - px(24.0), cy - px(8.0))], thin, col);
            paint::arc(cx + px(4.0), cy, px(16.0), 300, 60, thin, col);
            paint::arc(cx + px(4.0), cy, px(26.0), 306, 54, thin, col);
        }
        BRIGHT => {
            paint::ring(cx, cy, px(13.0), thin, col);
            let mut i = 0;
            while i < 8 {
                let a = i * 45;
                let x0 = cx + paint::cos_deg(a) * px(20.0) / 1000;
                let y0 = cy + paint::sin_deg(a) * px(20.0) / 1000;
                let x1 = cx + paint::cos_deg(a) * px(29.0) / 1000;
                let y1 = cy + paint::sin_deg(a) * px(29.0) / 1000;
                line(x0, y0, x1, y1, thin, col);
                i += 1;
            }
        }
        DIAL => {
            // 经典电话听筒：对角倾斜的听筒轮廓线稿
            poly(&[
                (cx - px(28.0), cy - px(24.0)),
                (cx - px(12.0), cy - px(24.0)),
                (cx - px(6.0), cy - px(10.0)),
                (cx + px(6.0), cy + px(2.0)),
                (cx + px(12.0), cy - px(2.0)),
                (cx + px(28.0), cy + px(14.0)),
                (cx + px(28.0), cy + px(28.0)),
                (cx + px(12.0), cy + px(28.0)),
                (cx - px(2.0), cy + px(14.0)),
                (cx - px(14.0), cy + px(2.0)),
                (cx - px(28.0), cy + px(2.0)),
            ], w, col);
        }
        _ => {
            // 兜底：未定义编号也画一个环 + 点，避免图标整颗消失
            paint::ring(cx, cy, px(24.0), thin, col);
            paint::circle(cx, cy, px(3.0), col);
        }
    }
}

/// 图标色相：只用来给"深色玻璃底"染一点极淡的颜色差，不是主色
pub fn hue(k: u8) -> u32 {
    match k {
        CLOCK => 0x4766A3,
        CAL => 0x9D574F,
        CALC => 0x61A189,
        SETTINGS => 0x677283,
        TERM => 0x5CB0A9,
        TASKS => 0xAD874F,
        FILES => 0x476FA1,
        ABOUT => 0x503F86,
        XING => 0x874769,
        TOUCH => 0x3F7DA2,
        ANIM => 0x9F8040,
        LOCK => 0x5C6373,
        STORE => 0x3F5791,
        NET => 0x578AA3,
        SHIELD => 0x599076,
        UPDATE => 0x5E4F80,
        WIFI => 0x677283,
        SUN => 0x977B3F,
        CLOUD => 0x4B5C70,
        DATA => 0x659082,
        MOON => 0x474E73,
        DIAL => 0x4F7FA8,
        _ => 0x6F7D95,
    }
}
