// Aster Phone — 玻璃与离屏模糊
//
// 天玑 700 上实时高斯模糊 = 掉帧，所以这里用"预模糊缓存"：
//   · 壁纸切换时，用解析式把壁纸**按 1/8 分辨率**算进一张 96×208 的缓冲
//   · 再做两遍盒式模糊，等效大半径高斯
//   · 需要玻璃面板时，把这张小图双线性放大铺进面板范围
// 一块 720×820 的控制中心面板 ≈ 2 万次填充，约 3~5ms，全程无随机访问。
#![allow(static_mut_refs)]

use super::paint::{self, isq, H, W};
use super::theme;

const BC: usize = 96;
const BR: usize = 208;
static mut BUF: [u32; BC * BR] = [0; BC * BR];
static mut TMP: [u32; BC * BR] = [0; BC * BR];
static mut CUR: i32 = -1;

fn wall_at(idx: usize, nx: i32, ny: i32) -> u32 {
    // nx/ny 用 0..1000 的定点，避免 no_std 里没有 f32::sqrt
    let w = theme::wall(idx);
    let c = if ny < 550 {
        paint::mix(w.top, w.mid, ((ny as u32) * 256 / 550).min(256))
    } else {
        paint::mix(w.mid, w.bot, (((ny - 550) as u32) * 256 / 450).min(256))
    };
    let gs: [(i32, i32, i32, u32, u32); 3] = [
        (780, -30, 440, w.glow, 186),
        (120, 340, 380, w.glow2, 132),
        (600, 960, 400, w.bot, 128),
    ];
    let mut out = c;
    let mut i = 0;
    while i < 3 {
        let (gx, gy, gr, gc, ga) = gs[i];
        let dx = nx - gx;
        let dy = (ny - gy) * 62 / 100;
        let d2 = (dx * dx + dy * dy) as u32;
        let gr2 = (gr * gr) as u32;
        if d2 < gr2 {
            // (1 - d/gr)^2 * ga，d/gr 用 0..256 的定点表示
            let ratio = ((paint::isq(d2 * 65536 / gr2) * 256) / 256) as u32; // 0..256
            let k = (256 - ratio).min(256);
            let a = (k * k / 256) * ga / 256;
            out = paint::mix(out, gc, a);
        }
        i += 1;
    }
    out
}

fn blur_pass(horizontal: bool) {
    unsafe {
        let mut y = 0;
        while y < BR {
            let mut x = 0;
            while x < BC {
                let mut r = 0u32;
                let mut g = 0u32;
                let mut b = 0u32;
                let mut n = 0u32;
                let mut k = -3i32;
                while k <= 3 {
                    let (sx, sy) = if horizontal { (x as i32 + k, y as i32) } else { (x as i32, y as i32 + k) };
                    if sx >= 0 && sx < BC as i32 && sy >= 0 && sy < BR as i32 {
                        let c = BUF[sy as usize * BC + sx as usize];
                        r += (c >> 16) & 0xFF;
                        g += (c >> 8) & 0xFF;
                        b += c & 0xFF;
                        n += 1;
                    }
                    k += 1;
                }
                TMP[y * BC + x] = ((r / n) << 16) | ((g / n) << 8) | (b / n);
                x += 1;
            }
            y += 1;
        }
        BUF.copy_from_slice(&TMP);
    }
}

pub fn ensure(idx: usize) {
    unsafe {
        if CUR == idx as i32 { return; }
    }
    let mut y = 0;
    while y < BR {
        let ny = (y as i32 * 1000 + 500) / BR as i32;
        let mut x = 0;
        while x < BC {
            let nx = (x as i32 * 1000 + 500) / BC as i32;
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            let mut i = -1i32;
            while i <= 1 {
                let mut j = -1i32;
                while j <= 1 {
                    let c = wall_at(idx, (nx + j * 1000 / BC as i32).clamp(0, 1000), (ny + i * 1000 / BR as i32).clamp(0, 1000));
                    r += (c >> 16) & 0xFF;
                    g += (c >> 8) & 0xFF;
                    b += c & 0xFF;
                    j += 1;
                }
                i += 1;
            }
            unsafe { BUF[y * BC + x] = ((r / 9) << 16) | ((g / 9) << 8) | (b / 9); }
            x += 1;
        }
        y += 1;
    }
    blur_pass(true);
    blur_pass(false);
    unsafe { CUR = idx as i32; }
}

fn sample(sx: i32, sy: i32) -> u32 {
    let sx = sx.clamp(0, BC as i32 - 1);
    let sy = sy.clamp(0, BR as i32 - 1);
    unsafe { BUF[sy as usize * BC + sx as usize] }
}

fn inset(y: i32, h: i32, r: i32) -> i32 {
    if r <= 0 { return 0; }
    if y < r {
        let dy = r - y;
        r - isq((r * r - dy * dy).max(0) as u32) as i32
    } else if y >= h - r {
        let dy = (y - (h - r) + 1).min(r);
        r - isq((r * r - dy * dy).max(0) as u32) as i32
    } else {
        0
    }
}

/// 玻璃面板：预模糊壁纸 + 冷色薄雾，边缘 1px 高光 / 1px 暗边
pub fn glass(x: i32, y: i32, w: i32, h: i32, r: i32, dim: u32) {
    let r = r.min(w / 2).min(h / 2);
    // 之前锁屏/桌面直接调 glass 而没先 ensure，缓冲全 0，玻璃其实是"黑玻璃"；
    // 深色主题下看不出来，浅色下立刻暴露。这里自己保证一次。
    ensure(super::wall_index());
    // 面板底：逐行采样（壁纸的横向变化极弱，纵向渐变才是主体）。
    // 早先按 16px 横条采样会出现可见的竖条纹，这里改成整行同色 + 一层柔光。
    let sx = (x + w / 2) * BC as i32 / W as i32;
    let mut yy = 0;
    while yy < h {
        let sy = (y + yy) * BR as i32 / H as i32;
        let c = sample(sx, sy);
        let dx = inset(yy, h, r);
        paint::rect(x + dx, y + yy, w - dx * 2, 1, c);
        yy += 1;
    }
    // 冷色薄雾：让玻璃里的壁纸"退后"，内容才清晰
    if dim > 0 {
        paint::rrect_a(x, y, w, h, r, theme::FOG, dim.min(255));
    }
}

/// 发丝描边 + 内高光：玻璃边缘的"反光"
pub fn edge(x: i32, y: i32, w: i32, h: i32, r: i32, strength: u32) {
    let r = r.min(w / 2).min(h / 2);
    // 外圈 1px：上亮下暗，模拟侧光
    let mut yy = 0;
    while yy < h {
        let dx = inset(yy, h, r);
        let a = if yy < h / 3 { strength } else { strength / 2 };
        paint::rect_a(x + dx, y + yy, 1, 1, 0x000000, a);
        paint::rect_a(x + w - dx - 1, y + yy, 1, 1, 0x000000, a / 2);
        yy += 1;
    }
    let dx0 = inset(0, h, r);
    paint::rect_a(x + dx0 + 2, y, w - dx0 * 2 - 4, 1, 0x000000, strength);
    paint::rect_a(x + dx0 + 2, y + h - 1, w - dx0 * 2 - 4, 1, 0xFFFFFF, strength + 18);
}

/// 一圈 1px 描边（圆角矩形，视觉上贴边）
pub fn hairline(x: i32, y: i32, w: i32, h: i32, r: i32, white: u32) {
    paint::rrect_stroke(x, y, w, h, r, 1, white);
}