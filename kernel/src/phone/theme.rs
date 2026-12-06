// Aster Phone — 主题：颜色、壁纸、星空
//
// 配色原则：暗色底 + 低饱和，只有"星芒蓝"一个强调色。所有面（面板、卡片、
// Dock）都用同一套半透明白阶，靠叠加层数区分层级，而不是靠不同的灰。
#![allow(static_mut_refs)]

use super::paint::{self, H, W};

pub const BG: u32 = 0x05070C;
pub const TEXT: u32 = 0xEDF2FA;
pub const TEXT2: u32 = 0x9DABC2;
pub const TEXT3: u32 = 0x6D7C93;
/// 星芒蓝：全系统唯一强调色
pub const ACCENT: u32 = 0x8FB6F5;
pub const ACCENT_DEEP: u32 = 0x4B6FA8;
pub const PINK: u32 = 0xD9A3BE;
pub const GREEN: u32 = 0x7ED0A8;
pub const AMBER: u32 = 0xD9B87C;

/// 玻璃层：三档白，按 2%/4%/6% 叠出层级
pub const GLASS_A: u32 = 0xFFFFFF;
pub const GLASS_B: u32 = 0xDCE6F5;
/// 发丝描边
pub const HAIRLINE: u32 = 0xFFFFFF;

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
        0 => Wall { top: 0x0D1524, mid: 0x080C14, bot: 0x04060A, glow: 0x2F5C93, glow2: 0x6E4A7A },
        // 极光
        1 => Wall { top: 0x08202A, mid: 0x071118, bot: 0x04060A, glow: 0x1E7C80, glow2: 0x2E5B8C },
        // 暮色
        2 => Wall { top: 0x241428, mid: 0x14101C, bot: 0x07060A, glow: 0x8E4A70, glow2: 0x3A3766 },
        // 石墨
        _ => Wall { top: 0x0C0E13, mid: 0x080A0E, bot: 0x040507, glow: 0x3B465C, glow2: 0x2A3242 },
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
    paint::vgrad(0, 0, W, H, w.top, w.mid);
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
            paint::rect_a(x as i32, y as i32, r, r, 0xFFFFFF, (a as u32 * 7) / 10);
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
    paint::vgrad(0, 0, W, H, 0x0B0F16, 0x05070B);
    paint::glow(W * 70 / 100, -60, 420, 0x30507E, 34);
}