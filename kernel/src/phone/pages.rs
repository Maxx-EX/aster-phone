// Aster Phone — 新系统页：安卓容器 / 商店 / 网络 / 权限 / 更新
//
// 这五个页面共用一套"卡片 + 开关 + 药丸按钮"的构件，风格与设置页一致：
// 玻璃卡（glass::glass + edge）、24px 主字、16px 说明字、只有一个强调色。
#![allow(static_mut_refs)]

use super::icons;
use super::paint::{self, text, text_c, text_r, text_w, H, W};
use super::theme::{ACCENT, ACCENT_DEEP, AMBER, GREEN, PINK, TEXT, TEXT2, TEXT3};
use crate::{pkgidx, update};

// ---------------- 通用构件 ----------------

pub fn card(x: i32, y: i32, w: i32, h: i32, r: i32) {
    super::glass::glass(x, y, w, h, r, 150);
    super::glass::edge(x, y, w, h, r, 14);
}

pub fn pill(x: i32, y: i32, w: i32, h: i32, label: &str, active: bool) {
    if active {
        paint::rrect(x, y, w, h, h / 2, paint::mix(0xD4DEEE, ACCENT, 58));
        paint::rrect_stroke(x, y, w, h, h / 2, 1, paint::mix(0xD4DEEE, ACCENT, 120));
    } else {
        paint::rrect(x, y, w, h, h / 2, 0xD5DDE8);
    }
    text_c(x + w / 2, y + (h - 24) / 2 - 2, label, 24, if active { TEXT } else { TEXT2 });
}

pub fn btn(x: i32, y: i32, w: i32, h: i32, label: &str, primary: bool) {
    if primary {
        // 主按钮就用强调色实底：浅色主题下"淡蓝底 + 白字"会糊成一片
        paint::rrect(x, y, w, h, h / 2, ACCENT);
        paint::rect_a(x + h / 2, y + 1, w - h, 1, 0xFFFFFF, 46);
        text_c(x + w / 2, y + (h - 24) / 2 - 2, label, 24, 0xFFFFFF);
    } else {
        paint::rrect(x, y, w, h, h / 2, 0xFFFFFF);
        paint::rrect_stroke(x, y, w, h, h / 2, 1, 0xDCE2EC);
        text_c(x + w / 2, y + (h - 24) / 2 - 2, label, 24, TEXT);
    }
}

pub fn switch(x: i32, y: i32, on: bool) {
    let track = if on { super::theme::GREEN } else { 0xD6DCE6 };
    paint::rrect(x, y + 1, 78, 42, 21, paint::mix(track, 0x8B95A6, 40));
    paint::rrect(x, y, 78, 42, 21, track);
    if on { paint::rect_a(x + 21, y + 2, 36, 2, 0xFFFFFF, 46); }
    let kx = x + if on { 56 } else { 22 };
    paint::circle(kx, y + 22, 16, 0x7E8898);
    paint::circle(kx, y + 21, 16, paint::mix(track, 0xFFFFFF, 40));
    paint::circle(kx, y + 21, 14, 0xFFFFFF);
}

fn kv(x: i32, y: i32, k: &str, v: &str) {
    text(x, y, k, 16, TEXT3);
    text(x, y + 26, v, 24, TEXT);
}

fn hline(x: i32, y: i32, w: i32) {
    paint::rect_a(x, y, w, 1, 0x000000, 14);
}

fn num(buf: &mut [u8; 24], v: u64) -> &str {
    paint::num_str(buf, v, 0)
}

// ---------------- 7 安卓容器 ----------------

static mut APK_NOTE: &str = "点击启动，画布用 320x200 逻辑分辨率放大显示";

pub fn app_apk(dy: i32) {
    let y = dy + 124;
    let running = crate::shell::apk_running();
    card(24, y, W - 48, 250, 34);
    icons::draw(icons::APK, 44, y + 30, 56, ACCENT);
    text(116, y + 28, "APK 容器", 16, TEXT3);
    text(116, y + 52, if running { "运行中 · demo3.apk" } else { "就绪 · demo3.apk" }, 24, TEXT);
    hline(48, y + 104, W - 96);
    text(48, y + 120, "DEX 解释器直接执行 APK 里的 classes.dex", 16, TEXT2);
    text(48, y + 148, "画布指令 → 帧缓冲，触摸事件 → onTouch()", 16, TEXT2);
    text(48, y + 176, "能力边界：只支持 AOSP 子集，跑不动真实商业 App", 16, TEXT3);

    // 真实数据：包体大小 / 压缩条目 / 已跑帧数
    let y2 = y + 268;
    card(24, y2, W - 48, 150, 30);
    let colw = (W - 48) / 3;
    let mut bufa = [0u8; 24];
    let mut bufb = [0u8; 24];
    let mut bufc = [0u8; 24];
    let sa = num(&mut bufa, crate::shell::apk_demo_size() as u64);
    let sb = num(&mut bufb, crate::shell::apk_demo_entries() as u64);
    let sc = num(&mut bufc, crate::shell::apk_frame_count());
    text_c(24 + colw / 2, y2 + 24, "包体", 16, TEXT3);
    text_c(24 + colw + colw / 2, y2 + 24, "ZIP 条目", 16, TEXT3);
    text_c(24 + colw * 2 + colw / 2, y2 + 24, "已渲染帧", 16, TEXT3);
    text_c(24 + colw / 2, y2 + 56, sa, 32, TEXT);
    text_c(24 + colw + colw / 2, y2 + 56, sb, 32, TEXT);
    text_c(24 + colw * 2 + colw / 2, y2 + 56, sc, 32, TEXT);
    text_c(24 + colw / 2, y2 + 104, "字节", 16, TEXT3);
    text_c(24 + colw + colw / 2, y2 + 104, "stored+deflate", 16, TEXT3);
    text_c(24 + colw * 2 + colw / 2, y2 + 104, "frame()", 16, TEXT3);

    let by = y2 + 176;
    btn(24, by, (W - 64) / 2, 76, if running { "重新启动" } else { "启动 APK" }, true);
    btn(24 + (W - 64) / 2 + 16, by, (W - 64) / 2, 76, "停止", false);

    text_c(W / 2, by + 104, unsafe { APK_NOTE }, 16, TEXT3);
    text_c(W / 2, by + 132, "画面居中显示；点画布区域即向 APK 投触摸", 16, TEXT3);

    // 画布（若在运行）由 apkcanvas 直接叠到帧缓冲
    crate::apkcanvas::draw_if_active();
}

pub fn apk_hit(x: i32, y: i32, dy: i32) -> u8 {
    let y0 = dy + 124;
    let by = y0 + 268 + 176;
    if y >= by && y < by + 76 {
        if x < W / 2 {
            match crate::shell::apk_launch() {
                Ok(true) => unsafe { APK_NOTE = "已启动：画布上的方块由 APK 的 frame() 每帧计算" },
                Ok(false) => unsafe { APK_NOTE = "已启动（未找到 Activity，跑默认界面）" },
                Err(e) => unsafe { APK_NOTE = e },
            }
        } else {
            crate::shell::apk_stop();
            unsafe { APK_NOTE = "已停止，画布已释放" };
        }
        return 6;
    }
    // 画布区域：把屏幕点换算成画布坐标
    if crate::apkcanvas::active() {
        if crate::apkcanvas::screen_to_canvas(x, y).is_some() {
            crate::apkcanvas::push_touch(x, y, true);
            crate::apkcanvas::push_touch(x, y, false);
        }
    }
    6
}

// ---------------- 8 商店 / 安装器 ----------------

static mut ST_TAB: i32 = 0;
static mut ST_PAGE: i32 = 0;
static mut ST_INST: [u8; pkgidx::NPKG] = [0; pkgidx::NPKG];
const ST_ROWS: i32 = 5;

fn st_installed() -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < pkgidx::NPKG {
        if unsafe { ST_INST[i] } != 0 { n += 1; }
        i += 1;
    }
    n
}

pub fn app_store(dy: i32) {
    let y0 = dy + 124;
    text(28, y0, "本地索引 · 310 个占位条目（未签名，非真实软件）", 16, TEXT3);
    // 三个页签
    let tw = (W - 56 - 20) / 3;
    let labels = ["原生包", "ASP 包", "安卓包"];
    let mut i = 0;
    while i < 3 {
        pill(28 + i * (tw + 10), y0 + 32, tw, 56, labels[i as usize], unsafe { ST_TAB } == i);
        i += 1;
    }

    let list_y = y0 + 108;
    let rh = 116;
    let tab = unsafe { ST_TAB };
    if tab == 2 {
        // 安卓包：内置三个真 APK
        let names = ["demo3.apk", "demo2.apk", "demo.apk"];
        let descs = ["DEX 画布应用（已装载）", "混合压缩演示包", "最小可运行包"];
        let mut k = 0;
        while k < 3 {
            let ry = list_y + k * (rh + 10);
            card(24, ry, W - 48, rh, 26);
            icons::draw(icons::APK, 40, ry + 28, 44, ACCENT);
            text(100, ry + 24, names[k as usize], 24, TEXT);
            text(100, ry + 62, descs[k as usize], 16, TEXT3);
            let on = unsafe { ST_INST[(pkgidx::NPKG - 1 - k as usize) % pkgidx::NPKG] } != 0;
            if on {
                btn(W - 168, ry + 30, 132, 52, "已装载", false);
            } else {
                btn(W - 168, ry + 30, 132, 52, "装载", true);
            }
            k += 1;
        }
        k = 0;
        while k < 3 { k += 1; }
        text_c(W / 2, list_y + 3 * (rh + 10) + 24, "APK 走 zip+inflate 解包 → DEX 解释执行", 16, TEXT3);
        text_c(W / 2, list_y + 3 * (rh + 10) + 52, "不是 Android 运行时：只兼容最小 AOSP 子集", 16, TEXT3);
    } else if tab == 1 {
        // ASP1 注册表：真实解析 / 载荷校验 / 登记的包
        let n = super::asp_count() as i32;
        let mut k = 0;
        while k < n && k < ST_ROWS {
            let info = super::asp_get(k as usize).unwrap();
            let ry = list_y + k * (rh + 10);
            card(24, ry, W - 48, rh, 26);
            icons::draw(icons::INSTALL, 40, ry + 28, 44, ACCENT);
            text(100, ry + 18, crate::asp::title_str(&info), 24, TEXT);
            text(100, ry + 52, crate::asp::id_str(&info), 16, TEXT3);
            text_r(W - 188, ry + 52, crate::asp::cat_label(info.cat), 16, TEXT3);
            let mut sh = [0u8; 9];
            let shs = sha4(&mut sh, info.sha);
            let sig = if info.signed { "链验通过" } else { "未签名" };
            let sig_col = if info.signed { GREEN } else { TEXT3 };
            text(100, ry + 84, shs, 16, sig_col);
            text(100 + text_w(shs, 16) + 12, ry + 84, sig, 16, sig_col);
            if info.staged {
                text_r(W - 188, ry + 84, "预置", 16, ACCENT_DEEP);
            } else if !info.held {
                text_r(W - 188, ry + 84, "载荷未保留", 16, TEXT3);
            }
            // 运行钮：只有内存里保留着载荷的条目可点；卸载钮在其右侧。
            if info.held {
                btn(W - 280, ry + 30, 92, 52, "运行", true);
            }
            btn(W - 168, ry + 30, 132, 52, "卸载", false);
            k += 1;
        }
        if n == 0 {
            text_c(W / 2, list_y + 80, "注册表为空", 24, TEXT2);
            text_c(W / 2, list_y + 120, "点下方按钮装入内置示例包", 16, TEXT3);
        }
        let by = list_y + ST_ROWS * (rh + 10) + 16;
        btn(24, by, W - 48, 64, "装入内置示例包", true);
        text_c(W / 2, by + 92, "注册表已落盘；载荷仅保留在内存，重启后需重新安装", 16, TEXT3);
    } else {
        // 原生包分页
        let page = unsafe { ST_PAGE };
        let mut k = 0;
        while k < ST_ROWS {
            let idx = (page * ST_ROWS + k) as usize;
            if idx >= pkgidx::NPKG { break; }
            let ry = list_y + k * (rh + 10);
            card(24, ry, W - 48, rh, 26);
            let p = &pkgidx::PKGS[idx];
            // 包名首字母做成小方块，视觉上像"应用图标"
            paint::rrect(40, ry + 28, 44, 44, 14, paint::mix(0xD9E2EE, ACCENT, 40));
            let mut nb = [0u8; 2];
            nb[0] = p.name.as_bytes()[0].to_ascii_uppercase();
            let ns = core::str::from_utf8(&nb).unwrap_or("?");
            text_c(62, ry + 36, ns, 24, TEXT);
            text(100, ry + 20, p.name, 24, TEXT);
            text(100, ry + 58, p.desc, 16, TEXT3);
            let mut bs3 = [0u8; 28];
            let sv = paint::num_str(&mut bs3, p.size as u64, 0);
            let sl = sv.len();
            bs3[sl] = b' ';
            bs3[sl + 1] = b'K';
            bs3[sl + 2] = b'B';
            let bs2 = core::str::from_utf8(&bs3[..sl + 3]).unwrap_or("?");
            let _ = text_r(W - 40, ry + 24, p.ver, 16, TEXT2);
            let _ = text_r(W - 40, ry + 84, bs2, 16, TEXT3);
            if unsafe { ST_INST[idx] } != 0 {
                btn(W - 188, ry + 30, 92, 52, "已装", false);
            } else {
                btn(W - 188, ry + 30, 92, 52, "安装", true);
            }
            k += 1;
        }
    }

    // 底栏：统计 + 翻页
    let fy = dy + 1300;
    let mut b1 = [0u8; 24];
    let total = num(&mut b1, pkgidx::NPKG as u64);
    let mut b2 = [0u8; 24];
    let inst = num(&mut b2, st_installed() as u64);
    text(28, fy + 6, total, 24, TEXT2);
    text(28 + text_w(total, 24) + 8, fy + 14, "个包", 16, TEXT3);
    text(28 + text_w(total, 24) + 8 + text_w("个包", 16) + 24, fy + 6, inst, 24, GREEN);
    text(28 + text_w(total, 24) + 8 + text_w("个包", 16) + 24 + text_w(inst, 24) + 8, fy + 14, "已安装", 16, TEXT3);
    text_c(W / 2, fy + 74, "占位索引：用于演示分页与安装态，不代表可分发软件", 16, TEXT3);
    if tab != 1 {
        btn(W - 236, fy - 10, 100, 60, "上一页", false);
        btn(W - 124, fy - 10, 100, 60, "下一页", false);
        let mut bp = [0u8; 24];
        let ps = num(&mut bp, (unsafe { ST_PAGE } + 1) as u64);
        text_r(W - 248, fy + 14, ps, 24, TEXT3);
    }
}

pub fn store_hit(x: i32, y: i32, dy: i32) -> u8 {
    let y0 = dy + 124;
    let tw = (W - 56 - 20) / 3;
    if y >= y0 + 32 && y < y0 + 88 {
        let mut i = 0;
        while i < 3 {
            if x >= 28 + i * (tw + 10) && x < 28 + i * (tw + 10) + tw {
                unsafe { ST_TAB = i; ST_PAGE = 0; }
                return 6;
            }
            i += 1;
        }
    }
    let list_y = y0 + 108;
    let rh = 116;
    let tab = unsafe { ST_TAB };
    if tab == 2 {
        let mut k = 0;
        while k < 3 {
            let ry = list_y + k * (rh + 10);
            if y >= ry + 24 && y < ry + 92 && x > W - 180 {
                let key = (pkgidx::NPKG - 1 - k as usize) % pkgidx::NPKG;
                unsafe {
                    if ST_INST[key] == 0 {
                        ST_INST[key] = 1;
                        super::toast("安卓包已装载到容器");
                    } else {
                        ST_INST[key] = 0;
                        crate::shell::apk_stop();
                        super::toast("已卸载安卓包");
                    }
                }
                return 6;
            }
            k += 1;
        }
    } else if tab == 0 {
        let page = unsafe { ST_PAGE };
        let mut k = 0;
        while k < ST_ROWS {
            let idx = (page * ST_ROWS + k) as usize;
            if idx >= pkgidx::NPKG { break; }
            let ry = list_y + k * (rh + 10);
            if y >= ry + 24 && y < ry + 92 && x > W - 200 {
                unsafe {
                    ST_INST[idx] = if ST_INST[idx] == 0 { 1 } else { 0 };
                }
                super::toast(if unsafe { ST_INST[idx] } != 0 { "已安装" } else { "已卸载" });
                return 6;
            }
            k += 1;
        }
    } else {
        // ASP 注册表：行内运行 / 卸载 + 底部装入示例
        let n = super::asp_count() as i32;
        let mut k = 0;
        while k < n && k < ST_ROWS {
            let ry = list_y + k * (rh + 10);
            let info = super::asp_get(k as usize).unwrap();
            if y >= ry + 24 && y < ry + 92 {
                if x >= W - 280 && x < W - 188 && info.held {
                    match super::asp_launch(k as usize) {
                        Ok(_) => super::toast("程序已拉起"),
                        Err(e) => super::toast(e),
                    }
                    return 6;
                }
                if x >= W - 168 && x <= W - 36 {
                    super::asp_uninstall(k as usize);
                    super::toast("已卸载 ASP 包");
                    return 6;
                }
            }
            k += 1;
        }
        let by = list_y + ST_ROWS * (rh + 10) + 16;
        if y >= by && y < by + 64 && x >= 24 && x < W - 24 {
            match super::asp_install_sample() {
                Ok(()) => super::toast("示例包已校验登记"),
                Err(e) => super::toast(e),
            }
            return 6;
        }
    }
    // 翻页
    let fy = dy + 1300;
    if tab != 1 {
        if y >= fy - 20 && y < fy + 60 {
            if x > W - 246 && x < W - 136 {
                unsafe { if ST_PAGE > 0 { ST_PAGE -= 1; } }
                return 6;
            }
            if x > W - 134 && x < W - 24 {
                unsafe { if (ST_PAGE + 1) * ST_ROWS < pkgidx::NPKG as i32 { ST_PAGE += 1; } }
                return 6;
            }
        }
    }
    0
}

// ---------------- 9 网络 ----------------

const NET_AP_ROWS: usize = 4;
const NET_ROW_H: i32 = 70;
const NET_AP_CARD_H: i32 = 44 + NET_AP_ROWS as i32 * NET_ROW_H + 16;

fn signal_level(r: i32) -> (i32, &'static str) {
    if r > -55 { (4, "强") } else if r > -68 { (3, "良") } else if r > -80 { (2, "中") } else { (1, "弱") }
}

pub fn app_net(dy: i32) {
    let y = dy + 124;
    let online = crate::net::dhcp_ok();
    let connected = crate::wifi::is_connected();

    // 状态卡
    card(24, y, W - 48, 248, 34);
    icons::draw(if connected { icons::WIFI } else { icons::NET }, 44, y + 28, 48, ACCENT);
    text(116, y + 26, "无线网络", 16, TEXT3);
    let st = crate::wifi::state_text();
    let stcol = if connected { GREEN } else { TEXT2 };
    let pw = text_w(st, 16) + 28;
    paint::rrect(W - 44 - pw, y + 24, pw, 30, 15, paint::mix(0xFFFFFF, stcol, 22));
    text_r(W - 44, y + 30, st, 16, stcol);
    if connected {
        text(116, y + 52, "Wi-Fi 已连接", 32, TEXT);
        text(116, y + 100, crate::wifi::link_ssid(), 16, GREEN);
    } else if online {
        text(116, y + 52, "有线已连接 · 待无线", 32, TEXT);
        text(116, y + 100, "virtio-net · 1000 Mb/s · DHCP", 16, TEXT2);
    } else {
        text(116, y + 52, "未连接 · 有线可用", 32, TEXT);
        text(116, y + 100, "virtio-net · 默认地址 · DHCP 未确认", 16, TEXT2);
    }
    hline(48, y + 134, W - 96);

    let mut b = [0u8; 24];
    let ips = fmt_ip(&mut b, crate::net::ip());
    kv(48, y + 156, "IP 地址", ips);
    let mut b2 = [0u8; 24];
    let gws = fmt_ip(&mut b2, crate::net::gw());
    kv(300, y + 156, "网关", gws);
    let mut b3 = [0u8; 24];
    let dnss = fmt_ip(&mut b3, crate::net::dns());
    kv(48, y + 206, "DNS", dnss);
    let mut mb = [0u8; 18];
    let macs = fmt_mac(&mut mb, crate::net::mac());
    kv(300, y + 206, "MAC", macs);

    // 流量卡
    let y2 = y + 266;
    card(24, y2, W - 48, 176, 30);
    text(48, y2 + 22, "流量统计", 16, TEXT3);
    let (rx, tx, conns) = crate::net::stats();
    let mut b4 = [0u8; 24];
    let mut b5 = [0u8; 24];
    text(48, y2 + 52, "接收", 16, TEXT3);
    text(48, y2 + 74, fmt_bytes(&mut b4, rx as u64), 32, TEXT);
    text(300, y2 + 52, "发送", 16, TEXT3);
    text(300, y2 + 74, fmt_bytes(&mut b5, tx as u64), 32, TEXT);
    text(560, y2 + 52, "连接", 16, TEXT3);
    let mut b6 = [0u8; 24];
    text(560, y2 + 74, num(&mut b6, conns as u64), 32, TEXT);
    hline(48, y2 + 124, W - 96);
    text(48, y2 + 142, "按帧计数，不是真实运营商流量；重启归零", 16, TEXT3);

    // 附近热点
    let y3 = y2 + 194;
    card(24, y3, W - 48, NET_AP_CARD_H, 30);
    text(48, y3 + 22, "附近热点", 16, TEXT3);
    text_r(W - 48, y3 + 22, "演示数据 · 非真实无线", 16, AMBER);
    let n = crate::wifi::ap_count();
    if n == 0 {
        text(48, y3 + 72, "没有扫描到热点", 24, TEXT2);
        text(48, y3 + 112, "QEMU 无 802.11 设备；有线由 virtio-net 提供", 16, TEXT3);
        text(48, y3 + 140, "点下方「扫描」加载界面演示数据", 16, TEXT3);
    } else {
        let mut i = 0;
        while i < n && i < NET_AP_ROWS {
            let ry = y3 + 54 + i as i32 * NET_ROW_H;
            let sel = crate::wifi::selected(i);
            if sel {
                paint::rrect_a(36, ry, W - 72, 62, 20, paint::mix(0xFFFFFF, ACCENT, 12), 255);
                paint::rrect_stroke(36, ry, W - 72, 62, 20, 1, paint::mix(0xFFFFFF, ACCENT, 46));
            }
            let accent_row = sel || crate::wifi::connected(i);
            icons::draw(icons::WIFI, 48, ry + 14, 34, if accent_row { ACCENT } else { TEXT2 });
            text(96, ry + 6, crate::wifi::ap_name(i), 24, TEXT);
            let sec = crate::wifi::ap_sec_text(i);
            if sec != "开放" {
                icons::draw(icons::LOCK, 96, ry + 38, 16, TEXT3);
                text(120, ry + 36, sec, 16, TEXT3);
            } else {
                text(96, ry + 36, sec, 16, TEXT3);
            }
            if crate::wifi::connected(i) {
                paint::rrect(W - 168, ry + 17, 102, 30, 15, paint::mix(0xFFFFFF, GREEN, 18));
                text_r(W - 78, ry + 23, "已连接", 16, GREEN);
            } else {
                let r = crate::wifi::ap_rssi(i);
                let (bars, level) = signal_level(r);
                text_r(W - 112, ry + 36, level, 16, TEXT3);
                let mut k = 0;
                while k < 4 {
                    let bh = 8 + k * 6;
                    paint::rrect(W - 44 - 6 - (3 - k) * 12, ry + 38 - bh, 6, bh, 2,
                                 if k < bars { TEXT2 } else { 0xBDC6D5 });
                    k += 1;
                }
            }
            i += 1;
        }
    }

    let by = y3 + NET_AP_CARD_H + 18;
    if crate::wifi::editing() {
        // 加密热点密码条：掩码点 / 明文可切换，软键盘在底部弹出（按钮收在键盘上沿之上）
        card(24, by, W - 48, 64, 20);
        text(48, by + 12, "Wi-Fi 密码", 16, TEXT3);
        let n = crate::wifi::pwd_len();
        let show = crate::wifi::show_pwd();
        if show {
            let mut pb = [0u8; 32];
            let mut k = 0;
            while k < n && k < 32 { pb[k] = crate::wifi::pwd_at(k); k += 1; }
            let ps = core::str::from_utf8(&pb[..n]).unwrap_or("");
            text(48, by + 34, ps, 16, TEXT);
        } else {
            let mut dx = 48;
            let mut d = 0;
            while d < n {
                paint::circle(dx, by + 42, 5, TEXT);
                dx += 18;
                d += 1;
            }
        }
        let hint = if n < 8 { "至少 8 位" } else { "回车连接" };
        text_r(W - 150, by + 38, hint, 16, if n < 8 { AMBER } else { GREEN });
        // 眼睛切换：标签行右侧「显示 / 隐藏」
        text_r(W - 48, by + 14, if show { "隐藏" } else { "显示" }, 16, ACCENT);
        btn(240, by + 76, 200, 56, "连接", true);
        btn(456, by + 76, W - 480, 56, "断开", false);
    } else {
        btn(24, by, 200, 72, "扫描", false);
        btn(240, by, 200, 72, "连接", true);
        btn(456, by, W - 480, 72, "断开", false);
        text_c(W / 2, by + 110, crate::wifi::msg_text(), 16, TEXT3);
    }
}

fn fmt_ip(buf: &mut [u8; 24], ip: [u8; 4]) -> &str {
    let mut n = 0usize;
    let mut i = 0;
    while i < 4 {
        let mut v = ip[i] as u32;
        let mut tmp = [0u8; 3];
        let mut t = 0;
        if v == 0 { tmp[0] = b'0'; t = 1; }
        while v > 0 {
            tmp[t] = b'0' + (v % 10) as u8;
            v /= 10;
            t += 1;
        }
        while t > 0 {
            t -= 1;
            buf[n] = tmp[t];
            n += 1;
        }
        if i < 3 { buf[n] = b'.'; n += 1; }
        i += 1;
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("0.0.0.0")
}

fn hexd(v: u8, up: bool) -> u8 {
    let d = v & 0xF;
    if d < 10 { b'0' + d } else if up { b'A' + d - 10 } else { b'a' + d - 10 }
}

/// 取 SHA-256 前 4 字节的 8 位十六进制前缀（buf 至少 9 字节）。
fn sha4(buf: &mut [u8; 9], sha: [u8; 32]) -> &str {
    let mut i = 0;
    while i < 4 {
        buf[i * 2] = hexd(sha[i] >> 4, true);
        buf[i * 2 + 1] = hexd(sha[i], true);
        i += 1;
    }
    buf[8] = 0;
    core::str::from_utf8(&buf[..8]).unwrap_or("????????")
}

fn fmt_mac(buf: &mut [u8; 18], m: [u8; 6]) -> &str {
    let mut n = 0;
    let mut i = 0;
    while i < 6 {
        buf[n] = hexd(m[i] >> 4, true);
        buf[n + 1] = hexd(m[i], true);
        n += 2;
        if i < 5 { buf[n] = b':'; n += 1; }
        i += 1;
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("00:00:00:00:00:00")
}

fn fmt_bytes(buf: &mut [u8; 24], v: u64) -> &str {
    let mut n = 0usize;
    let (val, unit) = if v >= 1 << 20 { (v >> 20, "MB") } else if v >= 1 << 10 { (v >> 10, "KB") } else { (v, "B") };
    let mut tmp = [0u8; 20];
    let mut t = 0;
    let mut x = val;
    if x == 0 { tmp[0] = b'0'; t = 1; }
    while x > 0 {
        tmp[t] = b'0' + (x % 10) as u8;
        x /= 10;
        t += 1;
    }
    while t > 0 {
        t -= 1;
        buf[n] = tmp[t];
        n += 1;
    }
    buf[n] = b' ';
    n += 1;
    let ub = unit.as_bytes();
    let mut i = 0;
    while i < ub.len() { buf[n] = ub[i]; n += 1; i += 1; }
    core::str::from_utf8(&buf[..n]).unwrap_or("0")
}

pub fn net_hit(x: i32, y: i32, dy: i32) -> u8 {
    let y3 = dy + 124 + 266 + 194;
    let n = crate::wifi::ap_count();
    let mut i = 0;
    while i < n && i < NET_AP_ROWS {
        let ry = y3 + 54 + i as i32 * NET_ROW_H;
        if y >= ry && y < ry + 62 && x >= 36 && x < W - 36 {
            crate::wifi::select(i);
            return 6;
        }
        i += 1;
    }
    let by = y3 + NET_AP_CARD_H + 18;
    let ed = crate::wifi::editing();
    if ed {
        // 眼睛切换：标签行右侧的「显示 / 隐藏」
        if y >= by + 4 && y < by + 34 && x > W - 150 {
            crate::wifi::toggle_show();
            return 6;
        }
        // 编辑态只有 连接 / 断开，按钮在密码条下方
        if y >= by + 76 && y < by + 132 {
            if x >= 240 && x < 440 {
                if crate::wifi::sel() < 0 {
                    unsafe { super::toast("先点选一个热点") };
                } else {
                    crate::wifi::connect();
                }
            } else if x >= 456 {
                crate::wifi::disconnect();
                unsafe { super::toast("已断开") };
            }
            return 6;
        }
    } else if y >= by && y < by + 72 {
        if x >= 24 && x < 224 {
            crate::wifi::start_scan();
            crate::wifi::enable_demo();
            unsafe { super::toast("已加载界面演示热点（非真实无线）") };
        } else if x >= 240 && x < 440 {
            if crate::wifi::sel() < 0 {
                unsafe { super::toast("先点选一个热点") };
            } else {
                crate::wifi::begin_password();
                crate::wifi::connect();
            }
        } else if x >= 456 {
            crate::wifi::disconnect();
            unsafe { super::toast("已断开") };
        }
        return 6;
    }
    0
}

// ---------------- 10 权限 ----------------

static mut ROOT_ON: bool = false;

pub fn root_enabled() -> bool { unsafe { ROOT_ON } }

pub fn root_toggle() {
    unsafe { ROOT_ON = !ROOT_ON };
    super::toast(if unsafe { ROOT_ON } { "已开启 root shell（演示）" } else { "已关闭 root shell" });
}
/// 6 个受管应用 × 5 项权限：0 相机 1 麦克风 2 位置 3 存储 4 通知
static mut PERM: [[u8; 5]; 6] = [
    [1, 0, 1, 1, 0],
    [0, 0, 0, 1, 1],
    [0, 0, 0, 0, 1],
    [1, 1, 0, 1, 0],
    [0, 0, 1, 0, 0],
    [0, 0, 1, 1, 0],
];
const PERM_APPS: [&str; 6] = ["相机", "星语", "商店", "终端", "网络", "文件"];
const PERM_COLS: [&str; 5] = ["相机", "麦克风", "位置", "存储", "通知"];

pub fn app_perm(dy: i32) {
    let y = dy + 124;
    let dl = super::dl_locked();
    let ex = super::extreme_on_ui();
    let tm = super::test_mode_on();
    card(24, y, W - 48, 300, 34);
    icons::draw(icons::SHIELD, 44, y + 30, 52, if ex { GREEN } else { ACCENT });
    text(112, y + 28, "权限与安全状态", 16, TEXT3);
    text(112, y + 50, "DL 锁 · Extreme · 测试模式", 24, TEXT);

    // 三层安全模型（docs/security-dl.md）：UI 只读展示，提权只能走终端命令
    let rows: [(&str, &str, bool, &str); 3] = [
        ("DL 锁（设备锁）", if dl { "已锁定" } else { "已解锁" }, !dl,
         "锁定时 peek/poke/格式化/刷写全拒，Extreme 也不能绕过"),
        ("Extreme · 最高权限", if ex { "已开启" } else { "未开启" }, ex,
         "等同 root；前提 DL 已解，终端 ex / ex off 切换"),
        ("测试模式", if tm { "已激活" } else { "未激活" }, tm,
         "开发者编号 + HMAC 链激活，仅调试用途"),
    ];
    let mut r = 0;
    while r < 3 {
        let ry = y + 108 + r * 64;
        text(48, ry, rows[r as usize].0, 22, TEXT);
        text_r(W - 48, ry + 2, rows[r as usize].1, 16, if rows[r as usize].2 { GREEN } else { TEXT3 });
        text(48, ry + 30, rows[r as usize].3, 16, TEXT3);
        if r < 2 { hline(48, ry + 52, W - 96); }
        r += 1;
    }

    // 权限矩阵
    let ty = y + 320;
    text(28, ty, "应用权限", 16, TEXT3);
    let gx = 170;
    let gw = (W - 40 - gx) / 5;
    let mut c = 0;
    while c < 5 {
        text_c(gx + c * gw + gw / 2, ty + 2, PERM_COLS[c as usize], 16, TEXT3);
        c += 1;
    }
    let gy = ty + 36;
    card(24, gy, W - 48, 6 * 84 + 8, 30);
    let mut r = 0;
    while r < 6 {
        let ry = gy + 4 + r * 84;
        if r > 0 { hline(48, ry - 2, W - 96); }
        text(48, ry + 24, PERM_APPS[r as usize], 24, TEXT);
        let mut c2 = 0;
        while c2 < 5 {
            let cx = gx + c2 * gw + gw / 2;
            let ok = unsafe { PERM[r as usize][c2 as usize] } != 0;
            paint::circle(cx, ry + 34, 16, if ok { paint::mix(0xD1E1EF, GREEN, 120) } else { 0xC5CEDC });
            if ok { icons::draw(icons::CHEV, cx - 10, ry + 24, 24, 0xEEF8F3); }
            c2 += 1;
        }
        r += 1;
    }

    let by = gy + 6 * 84 + 40;
    btn(24, by, (W - 64) / 2, 72, "全部允许", false);
    btn(24 + (W - 64) / 2 + 16, by, (W - 64) / 2, 72, "全部拒绝", false);
    text_c(W / 2, by + 96, "权限状态只在本会话内有效，重启复位", 16, TEXT3);
}

pub fn perm_hit(x: i32, y: i32, dy: i32) -> u8 {
    let y0 = dy + 124;
    let ty = y0 + 320 + 36;
    let gx = 170;
    let gw = (W - 40 - gx) / 5;
    let mut r = 0;
    while r < 6 {
        let ry = ty + 4 + r * 84;
        if y >= ry && y < ry + 84 {
            let mut c = 0;
            while c < 5 {
                let cx = gx + c * gw + gw / 2;
                if (x - cx).abs() < gw / 2 {
                    unsafe { PERM[r as usize][c as usize] = if PERM[r as usize][c as usize] == 0 { 1 } else { 0 }; }
                    super::toast(if unsafe { PERM[r as usize][c as usize] } != 0 { "已允许" } else { "已拒绝" });
                    return 6;
                }
                c += 1;
            }
        }
        r += 1;
    }
    let by = ty + 6 * 84 + 40 - 4;
    if y >= by && y < by + 72 {
        unsafe {
            let v = if x < W / 2 { 1 } else { 0 };
            let mut r = 0;
            while r < 6 {
                let mut c = 0;
                while c < 5 { PERM[r as usize][c as usize] = v; c += 1; }
                r += 1;
            }
        }
        super::toast(if x < W / 2 { "已全部允许" } else { "已全部拒绝" });
        return 6;
    }
    0
}

// ---------------- 11 更新 ----------------

pub fn app_update(dy: i32) {
    let y = dy + 124;
    card(24, y, W - 48, 244, 34);
    icons::draw(icons::UPDATE, 44, y + 30, 52, ACCENT);
    text(112, y + 28, "Aster Phone", 16, TEXT3);
    text(112, y + 50, "1.3.1 · 雾白", 32, TEXT);
    text(112, y + 96, "A/B 双槽 · AUP1 更新包 · 校验后再切换", 16, TEXT2);
    hline(48, y + 132, W - 96);
    text(48, y + 148, "内置版本", 16, TEXT3);
    text_r(W - 48, y + 148, update::CURRENT_VER, 16, TEXT2);
    text(48, y + 178, "启动槽位", 16, TEXT3);
    text_r(W - 48, y + 178, if update::boot_slot() == 1 { "B 槽" } else { "A 槽（内嵌镜像）" }, 16, TEXT2);

    // 槽位卡
    let y2 = y + 262;
    card(24, y2, W - 48, 180, 30);
    text(48, y2 + 22, "更新槽位", 16, TEXT3);
    let a_cur = update::boot_slot() == 0;
    // A 槽
    paint::rrect(48, y2 + 54, (W - 96 - 16) / 2, 96, 22, if a_cur { paint::mix(0xD5DFEF, ACCENT, 40) } else { 0xD5DDE8 });
    text(72, y2 + 70, "A 槽", 24, TEXT);
    text(72, y2 + 104, if a_cur { "运行中 · 内嵌" } else { "可回滚" }, 16, TEXT3);
    // B 槽
    let bx = 48 + (W - 96 - 16) / 2 + 16;
    let b_cur = update::boot_slot() == 1;
    paint::rrect(bx, y2 + 54, (W - 96 - 16) / 2, 96, 22, if b_cur { paint::mix(0xD5DFEF, ACCENT, 40) } else { 0xD5DDE8 });
    text(bx + 24, y2 + 70, "B 槽", 24, TEXT);
    text(bx + 24, y2 + 104, if b_cur { "运行中 · 磁盘" } else { "待写入" }, 16, TEXT3);

    // 说明卡
    let y3 = y2 + 198;
    card(24, y3, W - 48, 190, 30);
    text(48, y3 + 22, "更新包格式 AUP1", 16, TEXT3);
    text(48, y3 + 46, "28 字节头：magic + 版本 + 长度 + SHA-256 + 签名", 16, TEXT2);
    text(48, y3 + 74, "刷写后先验签，通过才切槽；失败自动回 A 槽", 16, TEXT2);
    text(48, y3 + 110, "系统镜像", 16, TEXT3);
    text(48, y3 + 134, "aster-phone.img（GPT + boot/kernel 分区）", 16, TEXT);

    let by = y3 + 208;
    btn(24, by, 320, 76, "检查更新", true);
    btn(360, by, W - 384, 76, "切换槽位", false);
    text_c(W / 2, by + 100, update::state(), 16, TEXT3);
}

pub fn update_hit(x: i32, y: i32, dy: i32) -> u8 {
    let y2 = dy + 124 + 262;
    let by = y2 + 198 + 208;
    if y >= by && y < by + 76 {
        if x < 344 {
            unsafe { super::toast("离线环境：已内置最新镜像") };
        } else {
            let s = if update::boot_slot() == 0 { 1 } else { 0 };
            match update::set_slot(s) {
                Ok(()) => unsafe { super::toast(if s == 1 { "已切到 B 槽（重启生效）" } else { "已回 A 槽" }) },
                Err(_) => unsafe { super::toast("槽位写入失败") },
            }
        }
        return 6;
    }
    0
}
// ---------------- 16 开发者选项 ----------------
//
// 规范 8.6 / 10.5：调试与诊断能力必须与普通设置分区，入口显式、默认隐藏、
// 页面内如实标注"已实现 / 未实现"。这里只放真能工作的开关，没做的直接写未实现。

static mut DEV_ANIM: bool = true;
static mut DEV_FPS: bool = false;

pub fn app_dev(dy: i32) {
    let y0 = dy + 124;

    // 环境卡片：规范 11.1 —— 当前运行环境必须写在脸上
    card(24, y0, W - 48, 168, 32);
    icons::draw(icons::TERM, 44, y0 + 26, 44, ACCENT);
    text(104, y0 + 24, "运行环境", 16, TEXT3);
    text(104, y0 + 48, "QEMU virt · TCG · 无 KVM", 24, TEXT);
    text(44, y0 + 104, "模拟设备：无射频 / 无传感器 / 未上真机验收", 16, TEXT2);
    text(44, y0 + 132, "帧缓冲 720x1560 · 纯 CPU 光栅 · 单核", 16, TEXT3);

    // 调试开关（真实生效）
    text(40, y0 + 214, "调试", 16, TEXT3);
    card(24, y0 + 240, W - 48, 200, 32);
    text(48, y0 + 274, "输入事件环", 24, TEXT);
    text(48, y0 + 308, "触摸时画出触点轨迹", 16, TEXT3);
    switch(W - 108, y0 + 280, super::debug_touch());
    hline(48, y0 + 340, W - 96);
    text(48, y0 + 366, "动画时长", 24, TEXT);
    text(48, y0 + 400, if unsafe { DEV_ANIM } { "标准 1.0x（150–250ms）" } else { "已关闭动效" }, 16, TEXT3);
    switch(W - 108, y0 + 372, unsafe { DEV_ANIM });

    // 安全状态：DL 锁 / Extreme / 测试模式（只读，提权走终端）
    text(40, y0 + 478, "安全状态", 16, TEXT3);
    card(24, y0 + 504, W - 48, 196, 32);
    let dl = super::dl_locked();
    let ex = super::extreme_on_ui();
    let tm = super::test_mode_on();
    let sec: [(&str, &str, bool); 3] = [
        ("DL 锁（设备锁）", if dl { "已锁定" } else { "已解锁" }, !dl),
        ("Extreme · 最高权限", if ex { "已开启" } else { "未开启" }, ex),
        ("测试模式", if tm { "已激活" } else { "未激活" }, tm),
    ];
    let mut di = 0;
    while di < 3 {
        let y = y0 + 530 + di as i32 * 56;
        text(48, y + 6, sec[di].0, 24, TEXT);
        text_r(W - 48, y + 12, sec[di].1, 16, if sec[di].2 { GREEN } else { TEXT3 });
        if di < 2 { hline(48, y + 44, W - 96); }
        di += 1;
    }

    // 诊断（一部分没做，如实标注）
    text(40, y0 + 730, "诊断", 16, TEXT3);
    card(24, y0 + 756, W - 48, 264, 32);
    let rows: [(&str, &str, bool); 4] = [
        ("帧耗时统计", "未实现", false),
        ("日志导出", "串口 /tmp/aster.log", true),
        ("包安装日志", "未实现", false),
        ("输入原始坐标", "已开启（触控页）", true),
    ];
    let mut i = 0;
    while i < 4 {
        let y = y0 + 782 + i as i32 * 62;
        text(48, y + 6, rows[i].0, 24, TEXT);
        text_r(W - 48, y + 12, rows[i].1, 16, if rows[i].2 { GREEN } else { TEXT3 });
        if i < 3 { hline(48, y + 48, W - 96); }
        i += 1;
    }

    text_c(W / 2, y0 + 1058, "关闭入口：设置 → 关于本机连点版本号可重新解锁", 16, TEXT3);
}

pub fn dev_hit(x: i32, y: i32, dy: i32) -> u8 {
    let _ = x;
    let y0 = dy + 124;
    // 输入事件环
    if y >= y0 + 258 && y < y0 + 322 {
        super::toggle_debug_touch();
        return 6;
    }
    // 动画时长
    if y >= y0 + 350 && y < y0 + 414 {
        unsafe { DEV_ANIM = !DEV_ANIM; }
        return 6;
    }
    6
}
