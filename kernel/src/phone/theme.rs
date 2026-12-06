// Aster Phone — 主题：颜色、壁纸、星空
//
// 配色原则：暗色底 + 低饱和，只有"星芒蓝"一个强调色。所有面（面板、卡片、
// Dock）都用同一套半透明白阶，靠叠加层数区分层级，而不是靠不同的灰。
#![allow(static_mut_refs)]

use super::paint::{self, H, W};

pub const BG: u32 = 0xF3F5F8;
pub const TEXT: u32 = 0x14181F;
pub const TEXT2: u32 = 0x4C5666;
pub const TEXT3: u32 = 0x8A93A2;
/// 星芒蓝：全系统唯一强调色（浅色下压深，保证白底可读）
pub const ACCENT: u32 = 0x2F6BD8;
pub const ACCENT_DEEP: u32 = 0x1F4C9E;
pub const PINK: u32 = 0xB56A8C;
pub const GREEN: u32 = 0x2C8F62;
pub const AMBER: u32 = 0xA97825;

/// 玻璃层：浅色下用白而不是灰白，靠透明度叠层级
pub const GLASS_A: u32 = 0xFFFFFF;
pub const GLASS_B: u32 = 0xF7F9FC;
/// 发丝描边
pub const HAIRLINE: u32 = 0xFFFFFF;
/// 玻璃雾：浅色下用白雾把壁纸压淡，深色时是冷雾
pub const FOG: u32 = 0xFFFFFF;

pub struct Wall {
    pub top: u32,
    pub mid: u32,
    pub bot: u32,
    pub glow: u32,
    pub glow2: u32,
}

pub fn wall(i: usize) -> Wall {
    match i % 4 {
        // 星夜（默认）：深海蓝 → 近黑
        0 => Wall { top: 0xE9EFF7, mid: 0xF4F7FB, bot: 0xE6EBF3, glow: 0xC3D8F2, glow2: 0xE9D8EC },
        // 晨蓝
        1 => Wall { top: 0xDDEBF9, mid: 0xEFF6FD, bot: 0xE2EBF6, glow: 0xB6D2F0, glow2: 0xD3E3F7 },
        // 暮色（浅）
        2 => Wall { top: 0xF7EFEA, mid: 0xFBF5F0, bot: 0xF1E7DF, glow: 0xF0D7C0, glow2: 0xE6D6DE },
        // 纸白
        _ => Wall { top: 0xF6F6F4, mid: 0xFAFAF8, bot: 0xF0F0ED, glow: 0xE6E7E1, glow2: 0xEDEAE3 },
    }
}

static mut STARS: [(i16, i16, u8); 170] = [(0, 0, 0); 170];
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
            let y = (rnd(&mut s) % (H as u32 * 3 / 4)) as i16;
            let a = 26 + (rnd(&mut s) % 96) as u8;
            STARS[i] = (x, y, a);
            i += 1;
        }
        STARS_OK = true;
    }
}

/// 壁纸：竖向渐变 + 两团极淡的极光 + 星点 + 四角压暗
///
/// 只在壁纸切换/锁屏/回桌面时整屏画一次；通知中心那种需要"模糊"的地方
/// 走 glass::（低分辨率离屏缓存），不在这里实时算。
pub fn draw_wall(idx: usize) {
    let w = wall(idx);
    paint::vgrad(0, 0, W, H * 55 / 100, w.top, w.mid);
    paint::vgrad(0, H * 55 / 100, W, H - H * 55 / 100, w.mid, w.bot);
    // 极光：大半径、低亮度，避免出现可见的圆形边界
    paint::glow(W * 78 / 100, -40, 480, w.glow, 66);
    paint::glow(W * 12 / 100, H * 34 / 100, 400, w.glow2, 46);
    paint::glow(W * 60 / 100, H * 96 / 100, 420, w.bot, 90);

    init_stars();
    unsafe {
        let mut i = 0;
        while i < STARS.len() {
            let (x, y, a) = STARS[i];
            let r = if a > 100 { 2 } else { 1 };
            // 浅色壁纸上的"星"其实是纸面的细颗粒，用极淡的冷灰点
            paint::rect_a(x as i32, y as i32, r, r, 0x5A6A85, (a as u32 * 5) / 60);
            i += 1;
        }
    }
}

/// 应用页底：比壁纸更暗、更中性，让内容站出来
pub fn draw_solid(top: u32, bot: u32) {
    paint::vgrad(0, 0, W, H, top, bot);
}

/// 应用页统一背景
pub fn app_bg() {
    paint::vgrad(0, 0, W, H, 0xF6F7FA, 0xEDF0F5);
    paint::glow(W * 70 / 100, -60, 420, 0xD7E3F4, 60);
}