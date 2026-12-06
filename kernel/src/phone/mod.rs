// Aster Phone —— 手机形态的系统外壳
//
// 这个模块把 Aster 内核从"桌面 + 鼠标"带到"竖屏 + 触摸"：
// 开机体检 → 星芒动画 → 锁屏 → 桌面 → 应用，整条链路都在这里。
#![allow(static_mut_refs)]

pub mod apps;
pub mod glass;
pub mod icons;
pub mod kbd;
pub mod pages;
pub mod paint;
pub mod theme;
pub mod ui;

use crate::timer;
use paint::{text, text_c, text_r, H, W};
use theme::{PINK, TEXT, TEXT2};

const SCR_LOCK: u8 = 1;
const SCR_HOME: u8 = 2;
const SCR_APP: u8 = 3;

static mut SCREEN: u8 = SCR_LOCK;
static mut APP: u8 = 0;
static mut WALL: usize = 0;
static mut DEBUG_TOUCH: bool = false;
static mut BOOT_HASH_OK: bool = false;
static mut BOOT_EX3_OK: bool = false;
static mut BOOT_AVP_US: u64 = 0;

// 动画：1 开应用 2 关应用 3 解锁
static mut ANIM_KIND: u8 = 0;
static mut ANIM_T0: u64 = 0;
static mut ANIM_DUR: u64 = 240;

// 触摸
static mut DOWN: bool = false;
static mut REGION: u8 = 0;
static mut X0: i32 = 0;
static mut Y0: i32 = 0;
static mut TX: i32 = 0;
static mut TY: i32 = 0;
static mut T0: u64 = 0;
static mut MOVED: bool = false;
static mut SHADE: i32 = 0;
static mut SHADE0: i32 = 0;
static mut TRAY: ui::Tray = ui::Tray { wifi: true, data: true, bt: false, dnd: false, bright: 68, vol: 42 };
static mut UNLOCK: i32 = 0;
static mut PRESSED: i8 = -1;

// 提示
static mut TOAST_MSG: &str = "";
static mut TOAST_T0: u64 = 0;

pub fn wall_index() -> usize { unsafe { WALL } }
pub fn debug_touch() -> bool { unsafe { DEBUG_TOUCH } }
pub fn toggle_debug_touch() { unsafe { DEBUG_TOUCH = !DEBUG_TOUCH; } }
pub fn cycle_wall() { unsafe { WALL = (WALL + 1) % 4; } }
pub fn data_on() -> bool { unsafe { TRAY.data } }
pub fn toggle_data() { unsafe { TRAY.data = !TRAY.data; toast(if TRAY.data { "移动数据：开" } else { "移动数据：关" }); } }
pub fn replay_bootanim() { apps::anim_restart(); }

/// 串口自检/演示用：shell 里 `phone home|lock|shade|app <n>`。
/// 只改 UI 状态，不伪造系统能力，方便截图与回归。
pub fn shell_cmd(a: &str) -> bool {
    let a = a.trim();
    unsafe {
        if a == "home" || a == "unlock" {
            SCREEN = SCR_HOME;
            ANIM_KIND = 0;
            SHADE = 0;
            UNLOCK = 0;
            return true;
        }
        if a == "lock" {
            SCREEN = SCR_LOCK;
            ANIM_KIND = 0;
            SHADE = 0;
            UNLOCK = 0;
            return true;
        }
        if a == "shade" {
            SCREEN = SCR_HOME;
            SHADE = ui::SHADE_MAX;
            return true;
        }
        if let Some(rest) = a.strip_prefix("app ") {
            if let Ok(n) = rest.trim().parse::<u8>() {
                if (n as usize) < apps::COUNT {
                    APP = n;
                    SCREEN = SCR_APP;
                    ANIM_KIND = 0;
                    SHADE = 0;
                    apps::set_kb(n == 4);
                    return true;
                }
            }
        }
    }
    false
}

pub fn boot_ok() -> bool {
    unsafe { BOOT_HASH_OK && BOOT_EX3_OK }
}

// 开发者选项：规范 8.6 / 10.5 —— 默认隐藏，只能从「关于本机」连点版本号解锁
static mut DEV_ON: bool = false;
static mut DEV_TAPS: u8 = 0;

pub fn dev_on() -> bool { unsafe { DEV_ON } }

/// 返回 true 表示这一次点击刚好解锁（调用方刷新并弹提示）
pub fn dev_tap() -> bool {
    unsafe {
        if DEV_ON { return false; }
        DEV_TAPS += 1;
        if DEV_TAPS >= 5 {
            DEV_ON = true;
            toast("开发者选项已解锁");
            return true;
        }
        if DEV_TAPS >= 3 { toast("再点两次解锁开发者选项"); }
        false
    }
}

fn toast(msg: &'static str) {
    unsafe {
        TOAST_MSG = msg;
        TOAST_T0 = timer::now_ms();
    }
}

// ---------------- 开机流程 ----------------

fn boot_frame(t: u64) {
    paint::clear(0xF5F7FB);
    let (hash_ok, ex3_ok, avp) = unsafe { (BOOT_HASH_OK, BOOT_EX3_OK, BOOT_AVP_US) };

    let grow = if t < 500 { 0 } else { ((t - 500) * 256 / 1100).min(256) } as i32;
    let cx = W / 2;
    let cy = 620;
    let r = 30 + grow * 140 / 256;
    paint::glow(cx, cy, r + 120, PINK, 70);
    let mut i = 0;
    while i < 6 {
        let a = i * 60 + (t / 40) as i32;
        let len = if grow <= 0 { 0 } else { r };
        let x1 = cx + paint::cos_deg(a) * len / 1000;
        let y1 = cy + paint::sin_deg(a) * len / 1000;
        if len > 4 {
            paint::line(cx, cy, x1, y1, 4, paint::mix(0xF5F7FB, PINK, (140 + grow / 3) as u32));
        }
        i += 1;
    }
    if grow > 20 { paint::circle(cx, cy, 8, TEXT); }

    let name_a = ((t.saturating_sub(700)) * 255 / 500).min(255) as u32;
    if name_a > 8 {
        text_c(cx, 860, "ASTER PHONE", 34, paint::mix(0xF5F7FB, TEXT, name_a));
        text_c(cx, 912, "手机系统 · 星芒 1.0", 18, paint::mix(0xF5F7FB, TEXT2, name_a));
    }

    let rows: [(&str, bool, u64); 4] = [
        ("引导器 ASTER-BOOT", true, 0),
        ("AVP 镜像 SHA-256", hash_ok, avp / 1000),
        ("EX3 签名链", ex3_ok, 0),
        ("内核接管 · 图形输出", true, 0),
    ];
    let mut k = 0;
    while k < 4 {
        let app_t = 1000 + k as u64 * 260;
        if t > app_t {
            let a = ((t - app_t) * 255 / 260).min(255) as u32;
            let y = 1010 + k as i32 * 46;
            let col = if rows[k].1 { paint::mix(0xF5F7FB, theme::GREEN, a) } else { paint::mix(0xF5F7FB, 0x940000, a) };
            paint::circle(186, y + 12, 4, col);
            text(204, y, rows[k].0, 15, paint::mix(0xF5F7FB, TEXT2, a));
            text_r(534, y, if rows[k].1 { "PASS" } else { "FAIL" }, 15, col);
            if rows[k].2 > 0 {
                let mut b = [0u8; 12];
                let s = paint::num_str(&mut b, rows[k].2, 1);
                text_r(W - 186 - 20, y, s, 13, paint::mix(0xF5F7FB, theme::TEXT3, a));
                text_r(W - 186, y, "ms", 13, paint::mix(0xF5F7FB, theme::TEXT3, a));
            }
        }
        k += 1;
    }

    if t > 2150 {
        let a = ((t - 2150) * 255 / 350).min(255) as u32;
        paint::rect_a(0, 0, W, H, 0xFFFFFF, a);
    }
}

// ---------------- 渲染 ----------------

fn anim_dy(now: u64) -> i32 {
    unsafe {
        if ANIM_KIND == 0 { return 0; }
        let el = now.saturating_sub(ANIM_T0);
        let p = ((el * 256 / ANIM_DUR).min(256)) as u32;
        let e = paint::ease_io(p);
        match ANIM_KIND {
            1 => ((256 - e) as i32) * H / 256,
            2 => (e as i32) * H / 256,
            _ => 0,
        }
    }
}

fn unlock_slide(now: u64) -> i32 {
    unsafe {
        let el = now.saturating_sub(ANIM_T0);
        let p = ((el * 256 / ANIM_DUR).min(256)) as u32;
        let e = paint::ease_io(p);
        -((e as i32) * 560 / 256)
    }
}

fn render(now: u64) {
    unsafe {
        match SCREEN {
            SCR_LOCK => {
                let slide = if ANIM_KIND == 3 { unlock_slide(now) } else { UNLOCK };
                if slide < 0 {
                    let hi = ui::HomeInfo { page_x: 0, pressed_app: -1 };
                    ui::home_screen(&hi);
                } else {
                    theme::draw_wall(WALL);
                }
                let li = ui::LockInfo { slide, pressed: DOWN && REGION == 4 };
                ui::lock_screen(&li);
            }
            SCR_HOME => {
                let hi = ui::HomeInfo { page_x: 0, pressed_app: PRESSED };
                ui::home_screen(&hi);
                if SHADE > 0 {
                    ui::shade(SHADE, WALL, &*(&raw const TRAY));
                }
            }
            _ => {
                let dy = anim_dy(now);
                if dy > 0 {
                    let hi = ui::HomeInfo { page_x: 0, pressed_app: -1 };
                    ui::home_screen(&hi);
                }
                if APP == 7 { crate::shell::apk_step(); }
                apps::draw(APP, dy);
                if APP == 4 && apps::kb_open() {
                    kbd::draw(H - kbd::H_KB + dy / 3);
                }
            }
        }

        if DEBUG_TOUCH {
            paint::ring(TX, TY, 26, 2, PINK);
            paint::circle(TX, TY, 4, PINK);
        }

        let el = now.saturating_sub(TOAST_T0);
        if el < 1500 && !TOAST_MSG.is_empty() {
            let a = if el < 1100 { 255 } else { ((1500 - el) * 255 / 400) as u32 };
            ui::toast(TOAST_MSG, a);
        }
    }
}

// ---------------- 触摸 ----------------

fn app_cell(x: i32, y: i32) -> i8 {
    let s = ui::ICON_S;
    let mut i: i32 = 0;
    while i < apps::HOME_COUNT {
        let (ix, iy) = ui::grid_pos(i);
        // 命中区比图标略大：左右各 20、上 18、下留出标签高度
        if x >= ix - 20 && x < ix + s + 20 && y >= iy - 18 && y < iy + s + 46 {
            return i as i8;
        }
        i += 1;
    }
    -1
}

fn shade_toggle(x: i32, y: i32) {
    match ui::shade_hit(x, y) {
        0 => unsafe { TRAY.wifi = !TRAY.wifi; toast(if TRAY.wifi { "无线网络：开" } else { "无线网络：关" }); },
        1 => unsafe { TRAY.data = !TRAY.data; toast(if TRAY.data { "移动数据：开" } else { "移动数据：关" }); },
        2 => unsafe { TRAY.bt = !TRAY.bt; toast(if TRAY.bt { "蓝牙：开（无射频硬件）" } else { "蓝牙：关" }); },
        3 => unsafe { TRAY.dnd = !TRAY.dnd; toast(if TRAY.dnd { "勿扰：开" } else { "勿扰：关" }); },
        4 => unsafe {
            let nx = x.clamp(ui::SL_TRACK_X, ui::SL_TRACK_X + ui::SL_TRACK_W);
            TRAY.bright = ((nx - ui::SL_TRACK_X) * 100 / ui::SL_TRACK_W).clamp(12, 100);
        },
        5 => unsafe {
            let nx = x.clamp(ui::SL_TRACK_X, ui::SL_TRACK_X + ui::SL_TRACK_W);
            TRAY.vol = ((nx - ui::SL_TRACK_X) * 100 / ui::SL_TRACK_W).clamp(0, 100);
        },
        6 => toast("Aster 1.1 · 触摸与校验就绪"),
        9 => {
            // 控制中心右上角的设置钮：真进设置，不是装饰
            unsafe { SHADE = 0; }
            open_app(3);
        },
        8 => unsafe { SHADE = 0; },
        _ => {}
    }
}

fn open_app(a: u8) {
    unsafe {
        if a == 15 {
            SCREEN = SCR_LOCK;
            UNLOCK = 0;
            SHADE = 0;
            return;
        }
        APP = a;
        SCREEN = SCR_APP;
        ANIM_KIND = 1;
        ANIM_T0 = timer::now_ms();
        ANIM_DUR = 260;
        if a == 4 {
            apps::set_kb(true);
            if !apps::term_inited() { apps::tl_init(); }
        }
    }
}

fn go_home() {
    unsafe {
        if SCREEN == SCR_APP {
            ANIM_KIND = 2;
            ANIM_T0 = timer::now_ms();
            ANIM_DUR = 220;
            apps::set_kb(false);
        }
    }
}

fn handle_touch(now: u64) {
    unsafe {
        while let Some((x, y, down)) = crate::input::take_click() {
            if down {
                DOWN = true;
                X0 = x;
                Y0 = y;
                TX = x;
                TY = y;
                T0 = now;
                MOVED = false;
                PRESSED = -1;
                REGION = 0;
                if SCREEN == SCR_LOCK {
                    REGION = 4;
                } else if SCREEN == SCR_HOME && SHADE > 0 {
                    REGION = 5;
                    SHADE0 = SHADE;
                } else if SCREEN == SCR_HOME && y < ui::PULL_ZONE && SHADE == 0 {
                    // 下拉热区覆盖整块顶部留白（0..330），不再只有 74px 状态栏，
                    // 否则鼠标/手指从状态栏下沿往下拉会落在热区外，表现为"划不动"。
                    REGION = 1;
                } else if SCREEN == SCR_APP && x < 30 {
                    REGION = 3;
                } else if SCREEN == SCR_HOME {
                    let c = app_cell(x, y);
                    if c >= 0 {
                        PRESSED = c;
                    } else {
                        let d = ui::dock_hit(x, y);
                        if d >= 0 { PRESSED = d; }
                    }
                }
            } else {
                DOWN = false;
                let dx = TX - X0;
                let dy = TY - Y0;
                let dt = now.saturating_sub(T0);
                if REGION == 1 {
                    SHADE = if dy > 180 { ui::SHADE_MAX } else { 0 };
                } else if REGION == 5 {
                    if !MOVED && dt < 600 {
                        shade_toggle(X0, Y0);
                    } else if dy < -240 {
                        SHADE = 0;
                    } else {
                        SHADE = ui::SHADE_MAX;
                    }
                } else if REGION == 3 {
                    if dx > 70 { go_home(); }
                } else if REGION == 4 {
                    if !MOVED && dt < 600 {
                        on_tap(X0, Y0, now);
                    } else if dy < -90 || UNLOCK < -90 {
                        SCREEN = SCR_HOME;
                        ANIM_KIND = 3;
                        ANIM_T0 = now;
                        ANIM_DUR = 300;
                        UNLOCK = 0;
                    } else {
                        UNLOCK = 0;
                    }
                } else if !MOVED && dt < 600 {
                    on_tap(X0, Y0, now);
                }
                PRESSED = -1;
            }
        }

        if DOWN {
            let (mx, my) = crate::input::mouse_pos();
            if (mx - TX).abs() > 2 || (my - TY).abs() > 2 {
                TX = mx;
                TY = my;
            }
            if (TX - X0).abs() > 10 || (TY - Y0).abs() > 10 { MOVED = true; }
            if REGION == 4 {
                UNLOCK = (TY - Y0).min(0);
            } else if REGION == 1 {
                SHADE = (TY - Y0).clamp(0, ui::SHADE_MAX);
            } else if REGION == 5 {
                SHADE = (SHADE0 + (TY - Y0)).clamp(0, ui::SHADE_MAX);
            }
            if PRESSED >= 0 && ((TX - X0).abs() > 18 || (TY - Y0).abs() > 18) {
                PRESSED = -1;
            }
            if SCREEN == SCR_APP && APP == 14 { apps::touch_trail(TX, TY); }
        }
    }
}

fn on_tap(x: i32, y: i32, now: u64) {
    unsafe {
        match SCREEN {
            SCR_LOCK => {
                if y > 1300 && y < 1420 {
                    toast(if x < W / 2 { "闪光灯：无硬件" } else { "相机：无镜头" });
                }
            }
            SCR_HOME => {
                if SHADE > 0 {
                    shade_toggle(x, y);
                    return;
                }
                let c = app_cell(x, y);
                if c >= 0 {
                    open_app(c as u8);
                    return;
                }
                let d = ui::dock_hit(x, y);
                if d >= 0 {
                    open_app(d as u8);
                    return;
                }
            }
            _ => {
                let r = apps::tap(APP, x, y, 0);
                match r {
                    1 => go_home(),
                    3 => { APP = 12; }
                    4 => { toast("正在重启…"); timer::spin_ms(300); crate::power::reboot(); }
                    5 => { toast("系统已挂起"); }
                    7 => { APP = 16; }
                    8 => { APP = 17; }
                    9 => { APP = 9; }
                    10 => { APP = 10; }
                    11 => { APP = 11; }
                    _ => {}
                }
            }
        }
        let _ = now;
    }
}

// ---------------- 主循环 ----------------

pub fn start(hash_ok: bool, ex3_ok: bool, avp_us: u64) -> ! {
    unsafe {
        BOOT_HASH_OK = hash_ok;
        BOOT_EX3_OK = ex3_ok;
        BOOT_AVP_US = avp_us;
    }
    theme::init_stars();

    let t0 = timer::now_ms();
    loop {
        let t = timer::now_ms().saturating_sub(t0);
        if t >= 2500 { break; }
        boot_frame(t);
        crate::fb::present();
        crate::println!("[PHONE] boot frame t={}ms dt={}ms", t, timer::now_ms() - t0 - t);
    }

    unsafe { SCREEN = SCR_LOCK; }
    let mut last = 0u64;
    let mut second = u64::MAX;

    loop {
        let now = timer::now_ms();
        crate::input::poll();
        handle_touch(now);

        // 物理键盘（QEMU send-key / USB 键盘）直接进终端输入缓冲
        while let Some(c) = crate::input::read_char() {
            let in_term = unsafe { SCREEN == SCR_APP && APP == 4 };
            if in_term {
                let c = if c == 127 { 8 } else { c };
                apps::term_char(c);
            }
        }

        unsafe {
            if ANIM_KIND != 0 && now.saturating_sub(ANIM_T0) >= ANIM_DUR {
                if ANIM_KIND == 2 { SCREEN = SCR_HOME; }
                ANIM_KIND = 0;
            }
        }

        let s = now / 1000;
        let animating = unsafe { ANIM_KIND != 0 };
        let live = unsafe {
            SCREEN == SCR_LOCK
                || (SCREEN == SCR_APP && (APP == 0 || APP == 5 || APP == 7 || APP == 9 || APP == 14))
                || (SCREEN == SCR_HOME && DOWN)
        };
        let due = s != second || animating || live;

        if due || now.saturating_sub(last) >= 200 {
            render(now);
            crate::fb::present();
            last = now;
            second = s;
        }

        let next = now + 8;
        while timer::now_ms() < next {}
    }
}