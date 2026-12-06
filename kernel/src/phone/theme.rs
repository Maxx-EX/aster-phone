// Aster Phone — 主题：颜色、壁纸、星空
#![allow(static_mut_refs)]

use super::paint::{self, H, W};

pub const BG: u32 = 0x07090E;
pub const TEXT: u32 = 0xF3F7FF;
pub const TEXT2: u32 = 0x96A5BB;
pub const TEXT3: u32 = 0x5C6A80;
pub const ACCENT: u32 = 0x74B4FF;
pub const PINK: u32 = 0xE68FB6;
pub const GREEN: u32 = 0x5AD6A0;
pub const AMBER: u32 = 0xF2C063;

pub struct Wall {
    pub top: u32,
    pub mid: u32,
    pub bot: u32,
    pub glow: u32,
}

pub fn wall(i: usize) -> Wall {
    match i % 4 {
        // 星夜
        0 => Wall { top: 0x101A2C, mid: 0x0A1018, bot: 0x05070B, glow: 0x2A5C97 },
        // 极光
        1 => Wall { top: 0x0B2430, mid: 0x0A1520, bot: 0x04060A, glow: 0x1F8E8A },
        // 暮色
        2 => Wall { top: 0x2A1730, mid: 0x1A1020, bot: 0x08060A, glow: 0xB0507F },
        // 深空
        _ => Wall { top: 0x0A0C10, mid: 0x07080B, bot: 0x040507, glow: 0x3A4A6A },
    }
}

static mut STARS: [(i16, i16, u8); 150] = [(0, 0, 0); 150];
static mut STARS_OK: bool = false;

fn rnd(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed >> 8
}

pub fn init_stars() {
    unsafe {
        if STARS_OK { return; }
        let mut s = 0x5EED_1234u32;
        let mut i = 0;
        while i < STARS.len() {
            let x = (rnd(&mut s) % W as u32) as i16;
            let y = (rnd(&mut s) % (H as u32 * 2 / 3)) as i16;
            let a = 40 + (rnd(&mut s) % 110) as u8;
            STARS[i] = (x, y, a);
            i += 1;
        }
        STARS_OK = true;
    }
}

/// 画壁纸（竖渐变 + 顶部光晕 + 星点）
pub fn draw_wall(idx: usize) {
    let w = wall(idx);
    paint::vgrad(0, 0, W, H * 52 / 100, w.top, w.mid);
    paint::vgrad(0, H * 52 / 100, W, H - H * 52 / 100, w.mid, w.bot);
    paint::glow(W - 90, 40, 320, w.glow, 80);
    init_stars();
    unsafe {
        let mut i = 0;
        while i < STARS.len() {
            let (x, y, a) = STARS[i];
            paint::rect_a(x as i32, y as i32, 2, 2, 0xFFFFFF, a as u32 / 2);
            i += 1;
        }
    }
}

/// 应用页/设置页用的纯色底
pub fn draw_solid(top: u32, bot: u32) {
    paint::vgrad(0, 0, W, H, top, bot);
}