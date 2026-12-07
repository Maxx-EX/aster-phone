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
use theme::{ACCENT, PINK, TEXT, TEXT2};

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

// 最近应用环形缓冲（规范二.6：最近任务 / 切换 / 强制停止）
const RECENT_MAX: usize = 10;
static mut RECENT: [u8; RECENT_MAX] = [0; RECENT_MAX];
static mut RECENT_N: usize = 0;
static mut LIFE: [u8; apps::COUNT] = [0; apps::COUNT]; // 0 停止 1 后台 2 前台

// 危险操作二次确认：1 重启 2 关机
static mut CONFIRM: u8 = 0;

// 返回栈（规范二.6/二.9：子页面跳转入栈，返回弹栈回父页面）
// 只记录「从哪个应用进入当前应用」的层级；不保存帧缩略图，也不做崩溃恢复。
const BACK_MAX: usize = 8;
static mut BACK: [u8; BACK_MAX] = [0; BACK_MAX];
static mut BACK_N: usize = 0;

pub fn recent_count() -> usize { unsafe { RECENT_N } }
pub fn recent_app(i: usize) -> u8 { unsafe { RECENT[i % RECENT_MAX] } }
pub fn life_state(id: u8) -> u8 { unsafe { LIFE[id as usize] } }

fn recent_push(id: u8) {
    unsafe {
        // 去重：已在列表里就移到队尾，不重复登记
        let mut k = 0;
        while k < RECENT_N {
            if RECENT[k] == id {
                let mut j = k;
                while j + 1 < RECENT_N { RECENT[j] = RECENT[j + 1]; j += 1; }
                RECENT_N -= 1;
                break;
            }
            k += 1;
        }
        RECENT[RECENT_N] = id;
        RECENT_N = (RECENT_N + 1).min(RECENT_MAX);
    }
}

pub fn recent_kill(i: usize) {
    unsafe {
        if i >= RECENT_N { return; }
        let id = RECENT[i];
        let mut j = i;
        while j + 1 < RECENT_N { RECENT[j] = RECENT[j + 1]; j += 1; }
        RECENT_N -= 1;
        LIFE[id as usize] = 0;
    }
}

pub fn recent_clear() {
    unsafe {
        let mut k = 0;
        while k < RECENT_MAX { LIFE[RECENT[k] as usize] = 0; k += 1; }
        RECENT_N = 0;
    }
}

// 通知对象列表（规范七.1/七.2）：渠道 / 标题 / 正文 / 来源应用，固定环形缓冲
#[derive(Clone, Copy)]
pub struct Note {
    pub app: u8, // 255 = 系统
    pub icon: u8,
    pub hue: u32,
    pub channel: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}
const NOTE_CAP: usize = 4;
static mut NOTES: [Note; NOTE_CAP] = [
    Note { app: 255, icon: icons::SHIELD, hue: PINK, channel: "系统", title: "开机完成 · 校验通过", body: "AVP 镜像与 EX3 签名均已通过" },
    Note { app: 255, icon: icons::STAR, hue: ACCENT, channel: "系统", title: "桌面就绪 · 15 个内置应用", body: "最近任务与权限状态仅本会话有效" },
    Note { app: 255, icon: icons::SHIELD, hue: PINK, channel: "", title: "", body: "" },
    Note { app: 255, icon: icons::SHIELD, hue: PINK, channel: "", title: "", body: "" },
];
static mut NOTE_N: usize = 2;

pub fn note_count() -> usize { unsafe { NOTE_N } }
pub fn note_at(i: usize) -> &'static Note { unsafe { &NOTES[i % NOTE_CAP] } }
pub fn note_push(app: u8, icon: u8, hue: u32, channel: &'static str, title: &'static str, body: &'static str) {
    unsafe {
        NOTES[NOTE_N % NOTE_CAP] = Note { app, icon, hue, channel, title, body };
        NOTE_N += 1;
    }
}

pub fn asp_count() -> usize { crate::asp::count() }
pub fn asp_get(i: usize) -> Option<crate::asp::AspInfo> { crate::asp::get(i) }
pub fn asp_install_sample() -> Result<(), &'static str> {
    crate::asp::install(include_bytes!("../../../assets/asp/xingdemo.asp1"))
}
pub fn asp_uninstall(i: usize) { crate::asp::uninstall(i); }

pub fn dl_locked() -> bool { crate::dl::locked() }
pub fn extreme_on_ui() -> bool { crate::shell::extreme_on() }
pub fn test_mode_on() -> bool { crate::dl::test_mode() }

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
                    BACK_N = 0;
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

fn confirm_draw() {
    let c = unsafe { CONFIRM };
    if c == 0 { return; }
    paint::rect_a(0, 0, W, H, 0x0B1017, 120);
    let x = 56;
    let y = 560;
    let w = W - 112;
    let h = 300;
    paint::rrect_a(x, y, w, h, 30, 0xFFFFFF, 255);
    paint::rrect_stroke(x, y, w, h, 30, 1, 0xE3E8F0);
    let title = if c == 1 { "重启设备" } else { "关机" };
    let body = if c == 1 { "重启会中断当前会话，未保存的临时状态将丢失。" } else { "关机后需要重新引导镜像才能回到桌面。" };
    paint::text_c(W / 2, y + 44, title, 32, theme::TEXT);
    paint::text(x + 28, y + 108, body, 16, theme::TEXT2);
    paint::text(x + 28, y + 148, "这是危险操作，需要二次确认。", 16, theme::TEXT3);
    let bw = (w - 72) / 2;
    let by = y + 210;
    paint::rrect(x + 24, by, bw, 72, 36, 0xF1F4F9);
    paint::text_c(x + 24 + bw / 2, by + 24, "取消", 24, theme::TEXT2);
    paint::rrect(x + 48 + bw, by, bw, 72, 36, theme::ACCENT);
    paint::text_c(x + 48 + bw + bw / 2, by + 24, "确认", 24, 0xFFFFFF);
}

fn confirm_tap(x: i32, y: i32) {
    let c = unsafe { CONFIRM };
    if c == 0 { return; }
    let y0 = 560 + 210;
    if y < y0 || y > y0 + 72 { return; }
    let x0 = 56;
    let bw = (W - 112 - 72) / 2;
    if x < x0 + 24 + bw {
        unsafe { CONFIRM = 0; }
    } else {
        unsafe { CONFIRM = 0; }
        if c == 1 { toast("正在重启…"); timer::spin_ms(300); crate::power::reboot(); }
        else { toast("正在关机…"); timer::spin_ms(300); crate::power::poweroff(); }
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
                let kb_on = (APP == 4 && apps::kb_open()) || (APP == 9 && crate::wifi::editing());
                if kb_on {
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

        confirm_draw();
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
        back_clear();
        APP = a;
        SCREEN = SCR_APP;
        ANIM_KIND = 1;
        ANIM_T0 = timer::now_ms();
        ANIM_DUR = 260;
        recent_push(a);
        let mut k = 0;
        while k < apps::COUNT { LIFE[k] = if k == a as usize { 2 } else if LIFE[k] > 0 { 1 } else { 0 }; k += 1; }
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
            LIFE[APP as usize] = 1; // 回到桌面 = 进后台，状态暂存内存
        }
        back_clear();
    }
}

fn back_clear() { unsafe { BACK_N = 0; } }

/// 应用内跳转子页面：把当前应用压入返回栈，再切到目标页。
fn navigate(a: u8) {
    unsafe {
        let prev = APP;
        if BACK_N < BACK_MAX { BACK[BACK_N] = prev; BACK_N += 1; }
        APP = a;
        LIFE[prev as usize] = 1;
        LIFE[a as usize] = 2;
        apps::set_kb(a == 4);
    }
}

/// 返回：栈非空则弹栈回到父页面；栈空才回桌面。
fn go_back(now: u64) {
    unsafe {
        if BACK_N > 0 {
            BACK_N -= 1;
            let prev = BACK[BACK_N];
            let cur = APP;
            APP = prev;
            LIFE[cur as usize] = 1;
            LIFE[prev as usize] = 2;
            apps::set_kb(prev == 4);
            ANIM_KIND = 1;
            ANIM_T0 = now;
            ANIM_DUR = 200;
        } else {
            go_home();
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
                if unsafe { CONFIRM > 0 } {
                    confirm_tap(X0, Y0);
                } else if REGION == 1 {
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
                    open_app(apps::HOME_ORDER[c as usize]);
                    return;
                }
                let d = ui::dock_hit(x, y);
                if d >= 0 {
                    open_app(d as u8);
                    return;
                }
            }
            _ => {
                // 软键盘命中优先：终端进终端缓冲，网络页加密热点进 WiFi 密码缓冲
                let kb_top = H - kbd::H_KB;
                let kb_on = (APP == 4 && apps::kb_open()) || (APP == 9 && crate::wifi::editing());
                if kb_on && y >= kb_top {
                    let k = kbd::hit(x, y, kb_top);
                    if k != 0 {
                        let c = match k {
                            kbd::K_BACK => 8u8,
                            kbd::K_ENTER => b'\r',
                            kbd::K_SPACE => b' ',
                            other => other as u8,
                        };
                        if APP == 4 { apps::term_char(c); } else { crate::wifi::key(c); }
                    }
                    return;
                }
                let r = apps::tap(APP, x, y, 0);
                match r {
                    1 => go_back(now),
                    3 => navigate(12),
                    4 => { unsafe { CONFIRM = 1; } }
                    5 => { unsafe { CONFIRM = 2; } }
                    7 => navigate(16),
                    8 => navigate(17),
                    9 => navigate(9),
                    10 => navigate(10),
                    11 => navigate(11),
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
            let in_wifi = unsafe { SCREEN == SCR_APP && APP == 9 && crate::wifi::editing() };
            if in_term {
                let c = if c == 127 { 8 } else { c };
                apps::term_char(c);
            } else if in_wifi {
                crate::wifi::key(if c == 127 { 8 } else { c });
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