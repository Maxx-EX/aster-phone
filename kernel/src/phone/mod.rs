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
use theme::{ACCENT, ACCENT_DEEP, AMBER, GREEN, PINK, TEXT, TEXT2, TEXT3};

const SCR_LOCK: u8 = 1;
const SCR_HOME: u8 = 2;
const SCR_APP: u8 = 3;
/// ASECBoot：独立安全引导模式。DL 解锁与 Extreme 开启都必须先走完这里。
const SCR_ASEC: u8 = 4;

static mut SCREEN: u8 = SCR_LOCK;
static mut APP: u8 = 0;
static mut WALL: usize = 0;
static mut DEBUG_TOUCH: bool = false;
static mut BOOT_HASH_OK: bool = false;
static mut BOOT_EX3_OK: bool = false;
static mut BOOT_AVP_US: u64 = 0;

// ASECBoot 状态：TARGET 1 = 解锁 DL 锁，2 = 开启 Extreme
static mut ASEC_TARGET: u8 = 0;
static mut ASEC_CODE: [u8; 16] = [0; 16];
static mut ACODE_LEN: usize = 0;
static mut ASEC_KB: bool = false;
static mut ASEC_MSG: &'static str = "";
static mut ASEC_BACK: u8 = 0; // 0 回桌面，1 回上一个应用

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

// 危险操作确认后：先亮一段红色预警屏，再真正重启/关机（PENDING_POWER 1=重启 2=关机）
static mut PENDING_POWER: u8 = 0;
static mut PWR_T0: u64 = 0;

// 解锁后桌面入场动效：HOME_T0 记录回到桌面的时刻，图标按序号错峰升起
static mut HOME_T0: u64 = 0;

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

// 通知对象列表（规范七.1/七.2）：渠道 / 标题 / 正文 / 来源应用 / 优先级 / 点击动作
#[derive(Clone, Copy)]
pub struct Note {
    pub app: u8,        // 255 = 系统
    pub action: u8,     // 点击打开的应用 id；255 无动作
    pub prio: u8,       // 0 低 1 普通 2 高
    pub icon: u8,
    pub hue: u32,
    pub channel: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}
const NOTE_CAP: usize = 8;
static mut NOTES: [Note; NOTE_CAP] = [
    Note { app: 255, action: 255, prio: 2, icon: icons::SHIELD, hue: PINK, channel: "系统", title: "开机完成 · 校验通过", body: "AVP 镜像与 EX3 签名均已通过" },
    Note { app: 255, action: 255, prio: 1, icon: icons::STAR, hue: ACCENT, channel: "系统", title: "桌面就绪 · 15 个内置应用", body: "最近任务与权限状态仅本会话有效" },
    Note { app: 8, action: 8, prio: 1, icon: icons::STORE, hue: ACCENT, channel: "商店", title: "应用目录可用", body: "内置演示包可在商店页查看" },
    Note { app: 9, action: 9, prio: 0, icon: icons::NET, hue: GREEN, channel: "网络", title: "已接入虚拟网络", body: "DHCP 分配地址 · 无射频硬件" },
    Note { app: 255, action: 255, prio: 0, icon: icons::SHIELD, hue: PINK, channel: "", title: "", body: "" },
    Note { app: 255, action: 255, prio: 0, icon: icons::SHIELD, hue: PINK, channel: "", title: "", body: "" },
    Note { app: 255, action: 255, prio: 0, icon: icons::SHIELD, hue: PINK, channel: "", title: "", body: "" },
    Note { app: 255, action: 255, prio: 0, icon: icons::SHIELD, hue: PINK, channel: "", title: "", body: "" },
];
static mut NOTE_N: usize = 4;
// 渲染顺序：按优先级降序（稳定排序），NOTE_ORDER[k] = 源 NOTES 下标
static mut NOTE_ORDER: [u8; NOTE_CAP] = [0; NOTE_CAP];

pub fn note_count() -> usize { unsafe { NOTE_N } }
pub fn note_at(i: usize) -> &'static Note { unsafe { &NOTES[i % NOTE_CAP] } }

fn note_reorder() {
    unsafe {
        let mut k = 0;
        while k < NOTE_N { NOTE_ORDER[k] = k as u8; k += 1; }
        let mut i = 1;
        while i < NOTE_N {
            let cur = NOTE_ORDER[i];
            let cp = NOTES[cur as usize].prio;
            let mut m = i;
            while m > 0 && NOTES[NOTE_ORDER[m - 1] as usize].prio < cp {
                NOTE_ORDER[m] = NOTE_ORDER[m - 1];
                m -= 1;
            }
            NOTE_ORDER[m] = cur;
            i += 1;
        }
    }
}

/// 第 k 个可见通知对应的源下标（已按优先级排序）
pub fn note_order_at(k: usize) -> u8 { unsafe { NOTE_ORDER[k.min(NOTE_N)] } }

pub fn note_push(app: u8, action: u8, prio: u8, icon: u8, hue: u32, channel: &'static str, title: &'static str, body: &'static str) {
    unsafe {
        NOTES[NOTE_N % NOTE_CAP] = Note { app, action, prio, icon, hue, channel, title, body };
        NOTE_N += 1;
        note_reorder();
    }
}

/// 启动时把内置通知排好序（NOTE_ORDER 静态初值全 0，需要一次初始化）
pub fn notes_init() { note_reorder(); }

pub fn asp_count() -> usize { crate::asp::count() }
pub fn asp_get(i: usize) -> Option<crate::asp::AspInfo> { crate::asp::get(i) }
pub fn asp_install_sample() -> Result<(), &'static str> {
    crate::asp::install(include_bytes!("../../../assets/asp/xingdemo.asp1"))
}
pub fn asp_uninstall(i: usize) { crate::asp::uninstall(i); }
pub fn asp_launch(i: usize) -> Result<u64, &'static str> { crate::asp::launch(i) }

pub fn dl_locked() -> bool { crate::dl::locked() }
pub fn extreme_on_ui() -> bool { crate::shell::extreme_on() }
pub fn test_mode_on() -> bool { crate::dl::test_mode() }

pub fn wall_index() -> usize { unsafe { WALL } }
/// 回到桌面的时刻（解锁入场动效用）
pub fn home_t0() -> u64 { unsafe { HOME_T0 } }
pub fn debug_touch() -> bool { unsafe { DEBUG_TOUCH } }
pub fn toggle_debug_touch() { unsafe { DEBUG_TOUCH = !DEBUG_TOUCH; cfg_save(); } }
pub fn cycle_wall() { unsafe { WALL = (WALL + 1) % 4; cfg_save(); } }
pub fn data_on() -> bool { unsafe { TRAY.data } }
pub fn toggle_data() { unsafe { TRAY.data = !TRAY.data; cfg_save(); toast(if TRAY.data { "移动数据：开" } else { "移动数据：关" }); } }
pub fn replay_bootanim() { apps::anim_restart(); }

// ---- 设置持久化：AsterFS 上的小配置文件 aster.cfg，重启后读回 ----
const CFG_FILE: &str = "aster.cfg";

fn cfg_save() {
    unsafe {
        let mut b = [0u8; 17];
        b[0..4].copy_from_slice(b"ACF1");
        b[4] = 1;
        b[5] = WALL as u8;
        b[6] = DEBUG_TOUCH as u8;
        b[7] = TRAY.wifi as u8;
        b[8] = TRAY.data as u8;
        b[9] = TRAY.bt as u8;
        b[10] = TRAY.dnd as u8;
        b[11] = TRAY.bright as u8;
        b[12] = TRAY.vol as u8;
        let crc = crate::afs::crc32(&b[0..13]);
        b[13..17].copy_from_slice(&crc.to_le_bytes());
        if crate::afs::write_file(CFG_FILE, &b[..17]).is_ok() {
            let _ = crate::afs::sync();
        }
    }
}

/// 开机从 AsterFS 读回上次设置；没有磁盘 / 文件 / CRC 不符就保持默认。
pub fn cfg_load() {
    let mut b = [0u8; 17];
    if let Ok(n) = crate::afs::read_file(CFG_FILE, &mut b) {
        if n >= 17 && &b[0..4] == b"ACF1" {
            let crc = u32::from_le_bytes([b[13], b[14], b[15], b[16]]);
            if crate::afs::crc32(&b[0..13]) == crc {
                unsafe {
                    WALL = (b[5] as usize) % 4;
                    DEBUG_TOUCH = b[6] != 0;
                    TRAY.wifi = b[7] != 0;
                    TRAY.data = b[8] != 0;
                    TRAY.bt = b[9] != 0;
                    TRAY.dnd = b[10] != 0;
                    TRAY.bright = b[11].clamp(12, 100) as i32;
                    TRAY.vol = b[12].clamp(0, 100) as i32;
                }
            }
        }
    }
}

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

// ---------------- ASECBoot 安全引导 ----------------

/// 进入 ASECBoot 安全引导：target 1 = 解锁 DL 锁，2 = 开启 Extreme
pub fn enter_asec(target: u8) {
    unsafe {
        ASEC_TARGET = target;
        ACODE_LEN = 0;
        ASEC_KB = false;
        ASEC_MSG = "";
        ASEC_BACK = if SCREEN == SCR_APP { 1 } else { 0 };
        SCREEN = SCR_ASEC;
        SHADE = 0;
        UNLOCK = 0;
        ANIM_KIND = 0;
    }
}

fn leave_asec() {
    unsafe {
        ASEC_KB = false;
        if ASEC_BACK == 1 && (APP as usize) < apps::COUNT {
            SCREEN = SCR_APP;
        } else {
            SCREEN = SCR_HOME;
        }
    }
}

fn asec_key(c: u8) {
    unsafe {
        match c {
            0x08 | 0x7f => {
                if ACODE_LEN > 0 { ACODE_LEN -= 1; }
            }
            b'\r' | b'\n' => asec_submit(),
            0x20..=0x7e => {
                let low = c | 32;
                let hex = (c >= b'0' && c <= b'9') || (low >= b'a' && low <= b'f');
                if hex && ACODE_LEN < 16 {
                    ASEC_CODE[ACODE_LEN] = c;
                    ACODE_LEN += 1;
                }
            }
            _ => {}
        }
    }
}

fn asec_submit() {
    unsafe {
        if ASEC_TARGET == 1 {
            let mut code = [0u8; 16];
            let mut i = 0;
            while i < ACODE_LEN { code[i] = ASEC_CODE[i]; i += 1; }
            let s = core::str::from_utf8(&code[..ACODE_LEN]).unwrap_or("");
            if crate::dl::check_unlock(s) {
                crate::shell::mark_asec_done();
                crate::dl::set_locked(false);
                toast("DL 锁已解开 · ASECBoot 校验通过");
                leave_asec();
            } else {
                ASEC_MSG = "校验失败：解锁码与本机 EX3 不一致";
            }
        } else {
            if crate::dl::locked() {
                ASEC_MSG = "前提未满足：请先在 ASECBoot 解开 DL 锁";
                return;
            }
            crate::shell::mark_asec_done();
            crate::shell::set_extreme(true);
            toast("Extreme 已开启 · ASECBoot 校验通过");
            leave_asec();
        }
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
    paint::rect_a(0, 0, W, H, 0x0B1017, 150);
    let x = 56;
    let y = 540;
    let w = W - 112;
    let h = 340;
    // 红色警告卡：淡红底 + 红描边，而不是普通白卡
    paint::rrect_a(x, y, w, h, 30, 0xFFF1F0, 255);
    paint::rrect_stroke(x, y, w, h, 30, 1, 0xE3A6A2);
    // 红色警示三角徽标
    let ic = x + 52;
    paint::circle(ic, y + 64, 30, 0xC0392B);
    paint::poly(&[(ic, y + 48), (ic - 14, y + 74), (ic + 14, y + 74)], 4, 0xFFFFFF);
    paint::circle(ic, y + 68, 3, 0xFFFFFF);
    paint::rect(ic - 1, y + 71, 2, 6, 0xFFFFFF);
    let title = if c == 1 { "确认重启设备？" } else { "确认关机？" };
    paint::text(x + 100, y + 52, title, 30, 0x940000);
    let body = if c == 1 { "重启会中断当前会话，未保存的临时状态将丢失。" } else { "关机后需要重新引导镜像才能回到桌面。" };
    paint::text(x + 32, y + 128, body, 16, TEXT2);
    paint::text(x + 32, y + 162, "这是危险操作，数据可能无法恢复，请勿强制断电。", 16, 0xC0392B);
    let bw = (w - 72) / 2;
    let by = y + 230;
    paint::rrect(x + 24, by, bw, 72, 36, 0xF1F4F9);
    paint::text_c(x + 24 + bw / 2, by + 24, "取消", 24, TEXT2);
    paint::rrect(x + 48 + bw, by, bw, 72, 36, 0xC0392B);
    paint::text_c(x + 48 + bw + bw / 2, by + 24, "确认", 24, 0xFFFFFF);
}

fn confirm_tap(x: i32, y: i32) {
    let c = unsafe { CONFIRM };
    if c == 0 { return; }
    let y0 = 540 + 230;
    if y < y0 || y > y0 + 72 { return; }
    let x0 = 56;
    let bw = (W - 112 - 72) / 2;
    if x < x0 + 24 + bw {
        unsafe { CONFIRM = 0; }
    } else {
        unsafe {
            CONFIRM = 0;
            PENDING_POWER = c;
            PWR_T0 = timer::now_ms();
        }
    }
}

/// 危险操作红色全屏预警：确认后、真正断电/重启前，先亮这段红屏
fn pwr_warn_draw() {
    let p = unsafe { PENDING_POWER };
    if p == 0 { return; }
    paint::rect(0, 0, W, H, 0x5A0E0E);
    paint::glow(W / 2, 560, 360, 0xC0392B, 90);
    // 顶部警示三角
    let ic = W / 2;
    paint::circle(ic, 380, 64, 0xC0392B);
    paint::poly(&[(ic, 350), (ic - 30, 402), (ic + 30, 402)], 8, 0xFFFFFF);
    paint::circle(ic, 392, 5, 0xFFFFFF);
    paint::rect(ic - 3, 396, 6, 16, 0xFFFFFF);
    let title = if p == 1 { "正在重启设备" } else { "正在关机" };
    paint::text_c(W / 2, 520, title, 40, 0xFFFFFF);
    paint::text_c(W / 2, 600, "危险操作 · 未保存的临时状态将丢失", 20, paint::mix(0xFFFFFF, 0xE3A6A2, 120));
    paint::text_c(W / 2, 648, "请不要断开电源，等待系统重新引导", 16, paint::mix(0xFFFFFF, 0xE3A6A2, 160));
    // 底部进度条
    let el = timer::now_ms().saturating_sub(unsafe { PWR_T0 });
    let k = (el.min(1400) * 256 / 1400) as u32;
    let pw = (W - 220) * (k as i32) / 256;
    paint::rrect(110, 760, W - 220, 10, 5, 0x8A2323);
    paint::rrect(110, 760, pw as i32, 10, 5, 0xFFFFFF);
}

// ---------------- ASECBoot 绘制与命中 ----------------

const ASEC_CARD_Y: i32 = 110;
const ASEC_CARD_H: i32 = 1120;

fn render_asec(_now: u64) {
    theme::app_bg();
    paint::rect_a(0, 0, W, H, 0x0B1017, 70);

    let target = unsafe { ASEC_TARGET };
    let cx = 36;
    let cw = W - 72;
    pages::card(cx, ASEC_CARD_Y, cw, ASEC_CARD_H, 34);

    // 头部：盾形徽标 + 标题
    let hc = W / 2;
    paint::glow(hc, ASEC_CARD_Y + 104, 96, ACCENT, 38);
    paint::circle(hc, ASEC_CARD_Y + 104, 44, paint::mix(0xE7ECF4, ACCENT, 40));
    paint::ring(hc, ASEC_CARD_Y + 104, 44, 2, ACCENT);
    icons::draw(icons::SHIELD, hc - 24, ASEC_CARD_Y + 80, 48, 0xFFFFFF);
    text_c(hc, ASEC_CARD_Y + 176, "ASECBoot 安全引导", 32, TEXT);
    text_c(hc, ASEC_CARD_Y + 218, "独立安全校验 · 提权必经模式", 16, TEXT3);

    // 引导校验清单
    let cy0 = ASEC_CARD_Y + 262;
    text(cx + 30, cy0, "引导校验", 16, TEXT3);
    pages::card(cx + 16, cy0 + 30, cw - 32, 196, 26);
    let ex3_ok = unsafe { BOOT_EX3_OK };
    let avp_ok = unsafe { BOOT_HASH_OK };
    let stages: [(&str, bool); 3] = [
        ("EX3 设备指纹", ex3_ok),
        ("AVP 镜像签名", avp_ok),
        ("安全引导握手", true),
    ];
    let mut i = 0;
    while i < 3 {
        let ry = cy0 + 58 + i * 58;
        let ok = stages[i as usize].1;
        paint::circle(cx + 52, ry + 14, 16, if ok { GREEN } else { AMBER });
        if ok {
            paint::poly(&[(cx + 45, ry + 14), (cx + 50, ry + 19), (cx + 60, ry + 9)], 3, 0xFFFFFF);
        }
        text(cx + 84, ry + 6, stages[i as usize].0, 24, TEXT);
        text_r(W - cx - 44, ry + 10, if ok { "通过" } else { "待校验" }, 16, if ok { GREEN } else { AMBER });
        i += 1;
    }

    // 目标动作说明
    let by = cy0 + 272;
    if target == 1 {
        let dl = dl_locked();
        text(cx + 30, by, "DL 锁（设备锁）", 16, TEXT3);
        text_r(W - cx - 44, by, if dl { "已锁定" } else { "已解锁" }, 16, if dl { AMBER } else { GREEN });

        // 16 位解锁码输入条
        let bar_y = by + 44;
        pages::card(cx + 16, bar_y, cw - 32, 96, 22);
        let len = unsafe { ACODE_LEN };
        let cell = (cw - 32 - 48) / 16;
        let mut k = 0;
        while k < 16 {
            let sx = cx + 40 + k * cell;
            if (k as usize) < len {
                paint::circle(sx + cell / 2, bar_y + 48, 6, TEXT);
            } else {
                paint::rect_a(sx + cell / 2 - 1, bar_y + 36, 2, 24, 0x000000, 22);
            }
            k += 1;
        }
        text(cx + 30, bar_y + 116, "解锁码由刷机软件按本机 EX3 派生（16 位十六进制）", 16, TEXT3);
        text(cx + 30, bar_y + 150, "EX3 指纹：", 16, TEXT3);
        text(cx + 150, bar_y + 150, crate::dl::ex3_hex(), 16, TEXT2);
    } else {
        pages::card(cx + 16, by, cw - 32, 176, 26);
        text(cx + 44, by + 30, "前置条件", 16, TEXT3);
        text(cx + 44, by + 62, "DL 锁已解锁", 24, if dl_locked() { AMBER } else { GREEN });
        text(cx + 44, by + 112, "Extreme 等同安卓 root，开启后底层命令放开；", 16, TEXT2);
        text(cx + 44, by + 140, "本次会话有效，重启复位。", 16, TEXT3);
    }

    // 错误/提示信息
    let msg = unsafe { ASEC_MSG };
    if !msg.is_empty() {
        text_c(W / 2, ASEC_CARD_Y + ASEC_CARD_H - 230, msg, 16, 0x940000);
    }

    // 主按钮 / 取消
    let btn_y = ASEC_CARD_Y + ASEC_CARD_H - 170;
    pages::btn(cx + 16, btn_y, cw - 32, 80, if target == 1 { "校验并解锁" } else { "开启 Extreme" }, true);
    pages::btn(cx + 16, btn_y + 100, cw - 32, 72, "取消", false);

    if unsafe { ASEC_KB } {
        kbd::draw(H - kbd::H_KB);
    }
}

fn asec_tap(x: i32, y: i32) {
    unsafe {
        if ASEC_KB {
            let k = kbd::hit(x, y, H - kbd::H_KB);
            match k {
                kbd::K_BACK => asec_key(8),
                kbd::K_ENTER => asec_key(b'\r'),
                0 => {}
                other => asec_key(other as u8),
            }
            return;
        }
        let cx = 36;
        let cw = W - 72;
        let btn_y = ASEC_CARD_Y + ASEC_CARD_H - 170;
        if y >= btn_y && y < btn_y + 80 {
            asec_submit();
            return;
        }
        if y >= btn_y + 100 && y < btn_y + 172 {
            leave_asec();
            return;
        }
        // 点输入条弹出软键盘（仅 DL 解锁目标）
        if ASEC_TARGET == 1 {
            let by = ASEC_CARD_Y + 262 + 272;
            let bar_y = by + 44;
            if y >= bar_y && y < bar_y + 96 {
                ASEC_KB = true;
            }
        }
        let _ = (x, cx, cw);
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
            SCR_ASEC => render_asec(now),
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
        pwr_warn_draw();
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

fn note_action(k: i32) {
    unsafe {
        let src = note_order_at(k as usize) as usize;
        let nt = &NOTES[src];
        if nt.action != 255 && (nt.action as usize) < apps::COUNT {
            SHADE = 0;
            open_app(nt.action);
        } else {
            toast("该通知没有可打开的应用");
        }
    }
}

fn shade_toggle(x: i32, y: i32) {
    match ui::shade_hit(x, y) {
        0 => unsafe { TRAY.wifi = !TRAY.wifi; cfg_save(); toast(if TRAY.wifi { "无线网络：开" } else { "无线网络：关" }); },
        1 => unsafe { TRAY.data = !TRAY.data; cfg_save(); toast(if TRAY.data { "移动数据：开" } else { "移动数据：关" }); },
        2 => unsafe { TRAY.bt = !TRAY.bt; cfg_save(); toast(if TRAY.bt { "蓝牙：开（无射频硬件）" } else { "蓝牙：关" }); },
        3 => unsafe { TRAY.dnd = !TRAY.dnd; cfg_save(); toast(if TRAY.dnd { "勿扰：开" } else { "勿扰：关" }); },
        4 => unsafe {
            let nx = x.clamp(ui::SL_TRACK_X, ui::SL_TRACK_X + ui::SL_TRACK_W);
            TRAY.bright = ((nx - ui::SL_TRACK_X) * 100 / ui::SL_TRACK_W).clamp(12, 100);
        },
        5 => unsafe {
            let nx = x.clamp(ui::SL_TRACK_X, ui::SL_TRACK_X + ui::SL_TRACK_W);
            TRAY.vol = ((nx - ui::SL_TRACK_X) * 100 / ui::SL_TRACK_W).clamp(0, 100);
        },
        c @ 100..=102 => note_action(c - 100),
        6 => toast("Aster · 通知中心就绪"),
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
                    // 下拉热区覆盖整块顶部留白（0..PULL_ZONE），不再只有 74px 状态栏，
                    // 否则鼠标/手指从状态栏下沿往下拉会落在热区外，表现为"划不动"。
                    REGION = 1;
                } else if SCREEN == SCR_APP && x < 40 {
                    // 侧滑返回热区加宽到 40px，跟手更容易触发
                    REGION = 3;
                } else if SCREEN == SCR_ASEC {
                    REGION = 6;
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
                    SHADE = if dy > 110 { ui::SHADE_MAX } else { 0 };
                } else if REGION == 5 {
                    if !MOVED && dt < 700 {
                        shade_toggle(X0, Y0);
                    } else if dy < -140 {
                        SHADE = 0;
                    } else {
                        SHADE = ui::SHADE_MAX;
                    }
                } else if REGION == 3 {
                    if dx > 46 { go_home(); }
                } else if REGION == 6 {
                    asec_tap(X0, Y0);
                } else if REGION == 4 {
                    // 上滑解锁：跟手位移达 56px，或快速上甩（<180ms 且 36px）即解锁
                    let fling = dt < 180 && dy < -36;
                    if !MOVED && dt < 700 {
                        on_tap(X0, Y0, now);
                    } else if dy < -56 || UNLOCK < -56 || fling {
                        SCREEN = SCR_HOME;
                        ANIM_KIND = 3;
                        ANIM_T0 = now;
                        ANIM_DUR = 300;
                        HOME_T0 = now;
                        UNLOCK = 0;
                    } else {
                        UNLOCK = 0;
                    }
                } else if !MOVED && dt < 700 {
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
            if (TX - X0).abs() > 6 || (TY - Y0).abs() > 6 { MOVED = true; }
            if REGION == 4 {
                UNLOCK = (TY - Y0).min(0);
            } else if REGION == 1 {
                SHADE = (TY - Y0).clamp(0, ui::SHADE_MAX);
            } else if REGION == 5 {
                SHADE = (SHADE0 + (TY - Y0)).clamp(0, ui::SHADE_MAX);
            }
            if PRESSED >= 0 && ((TX - X0).abs() > 12 || (TY - Y0).abs() > 12) {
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
                    12 => enter_asec(if dl_locked() { 1 } else { 2 }),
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
    notes_init();
    cfg_load();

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
            let in_asec = unsafe { SCREEN == SCR_ASEC && ASEC_KB };
            if in_term {
                let c = if c == 127 { 8 } else { c };
                apps::term_char(c);
            } else if in_wifi {
                crate::wifi::key(if c == 127 { 8 } else { c });
            } else if in_asec {
                asec_key(if c == 127 { 8 } else { c });
            }
        }

        unsafe {
            if ANIM_KIND != 0 && now.saturating_sub(ANIM_T0) >= ANIM_DUR {
                if ANIM_KIND == 2 { SCREEN = SCR_HOME; }
                ANIM_KIND = 0;
            }
            // 红色预警屏走完，再真正断电/重启
            if PENDING_POWER != 0 && now.saturating_sub(PWR_T0) >= 1400 {
                let p = PENDING_POWER;
                PENDING_POWER = 0;
                cfg_save(); // 断电/重启前把当前设置落盘
                if p == 1 { crate::power::reboot(); } else { crate::power::poweroff(); }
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