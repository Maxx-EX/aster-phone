// Aster Kernel — ASP1 应用分发包：清单解析 / 载荷完整性校验 / 安装登记
//
// 格式规范见 docs/asp1-format.md。本模块只做三件事：
//   1. 解析 ASP1 定长头（魔数 / 版本 / 清单 / 载荷偏移长度 / SHA-256 / 签名槽）；
//   2. 复算载荷 SHA-256 与头内摘要比对（完整性校验，不是签名校验）；
//   3. 维护已登记包注册表（安装 / 卸载 / 列举）。
//
// 诚实边界：签名槽当前恒为全 0，`signed` 只反映槽位非空；真正的签名链校验
// 还没接入，未签名包在 UI 上必须标「未签名」，不得标 PASS。载荷运行接入
// （ELF 加载 / 星语解释器拉起）不在本模块范围。
#![allow(static_mut_refs)]

const HDR: usize = 168;
const VERSION: u32 = 1;
const MAX: usize = 8;

/// 已登记应用的只读信息（拷贝出栈，供 UI 层读取）。
#[derive(Clone, Copy)]
pub struct AspInfo {
    pub id: [u8; 16],
    pub title: [u8; 16],
    pub ver: u32,
    pub min_os: u32,
    pub cat: u32,
    pub perms: u32,
    pub payload_len: u32,
    pub sha: [u8; 32],
    pub signed: bool,
    /// 预置包（随镜像带入注册表），区别于本机装入。
    pub staged: bool,
}

#[derive(Clone, Copy)]
struct Slot {
    info: AspInfo,
    used: bool,
}

static mut SLOTS: [Slot; MAX] = [Slot {
    info: AspInfo {
        id: [0; 16],
        title: [0; 16],
        ver: 0,
        min_os: 0,
        cat: 0,
        perms: 0,
        payload_len: 0,
        sha: [0; 32],
        signed: false,
        staged: false,
    },
    used: false,
}; MAX];

fn le_u32(b: &[u8], off: usize) -> u32 {
    (b[off] as u32) | ((b[off + 1] as u32) << 8) | ((b[off + 2] as u32) << 16) | ((b[off + 3] as u32) << 24)
}

fn fixed_str(b: &[u8], off: usize, n: usize) -> &str {
    let end = b[off..off + n].iter().position(|&c| c == 0).unwrap_or(n);
    core::str::from_utf8(&b[off..off + end]).unwrap_or("?")
}

/// 解析并校验一个 ASP1 缓冲。返回清单信息；失败给静态错误串。
pub fn parse(buf: &[u8]) -> Result<AspInfo, &'static str> {
    if buf.len() < HDR { return Err("包体不足头部长度"); }
    if &buf[0..4] != b"ASP1" { return Err("魔数不是 ASP1"); }
    let ver = le_u32(buf, 4);
    if ver != VERSION { return Err("不支持的格式版本"); }
    let flags = le_u32(buf, 8);
    let payload_off = le_u32(buf, 64) as usize;
    let payload_len = le_u32(buf, 68) as usize;
    if payload_off != HDR { return Err("载荷偏移非法"); }
    if payload_off + payload_len != buf.len() { return Err("载荷长度与包体不符"); }
    if payload_len == 0 { return Err("载荷为空"); }

    let payload = &buf[payload_off..payload_off + payload_len];
    let digest = crate::dl::sha256(payload);
    let head_sha = &buf[72..104];
    if digest.as_slice() != head_sha { return Err("载荷 SHA-256 校验失败"); }

    let mut id = [0u8; 16];
    id.copy_from_slice(&buf[16..32]);
    let mut title = [0u8; 16];
    title.copy_from_slice(&buf[32..48]);
    let mut sha = [0u8; 32];
    sha.copy_from_slice(head_sha);

    // 签名槽 104..168：非空才算“带签名”；链校验未接入，不在这里宣称可信。
    let signed = buf[104..168].iter().any(|&c| c != 0);
    if flags & 1 != 0 && !signed { return Err("签名标志置位但签名槽为空"); }

    Ok(AspInfo {
        id,
        title,
        ver: le_u32(buf, 48),
        min_os: le_u32(buf, 52),
        cat: le_u32(buf, 56),
        perms: le_u32(buf, 60),
        payload_len: payload_len as u32,
        sha,
        signed,
        staged: false,
    })
}

fn id_index(id: &[u8; 16]) -> Option<usize> {
    let mut i = 0;
    unsafe {
        while i < MAX {
            if SLOTS[i].used && SLOTS[i].info.id == *id { return Some(i); }
            i += 1;
        }
    }
    None
}

/// 本机装入：解析 → 去重 → 登记。重复装入同名包会刷新清单。
pub fn install(buf: &[u8]) -> Result<(), &'static str> {
    let mut info = parse(buf)?;
    info.staged = false;
    unsafe {
        if let Some(i) = id_index(&info.id) {
            SLOTS[i].info = info;
            return Ok(());
        }
        let mut i = 0;
        while i < MAX {
            if !SLOTS[i].used {
                SLOTS[i].info = info;
                SLOTS[i].used = true;
                return Ok(());
            }
            i += 1;
        }
    }
    Err("注册表已满（8 个）")
}

/// 预置：随镜像带入，标记为 staged。
fn preseed(buf: &[u8]) -> Result<(), &'static str> {
    let mut info = parse(buf)?;
    info.staged = true;
    unsafe {
        let mut i = 0;
        while i < MAX {
            if !SLOTS[i].used {
                SLOTS[i].info = info;
                SLOTS[i].used = true;
                return Ok(());
            }
            i += 1;
        }
    }
    Err("预置注册表已满")
}

pub fn uninstall(i: usize) {
    unsafe {
        if i < MAX { SLOTS[i].used = false; }
    }
}

pub fn count() -> usize {
    let mut n = 0;
    unsafe {
        let mut i = 0;
        while i < MAX { if SLOTS[i].used { n += 1; } i += 1; }
    }
    n
}

pub fn get(i: usize) -> Option<AspInfo> {
    unsafe {
        if i < MAX && SLOTS[i].used { Some(SLOTS[i].info) } else { None }
    }
}

/// 清单里的固定字段转字符串（供 UI 与日志）。
pub fn id_str(info: &AspInfo) -> &str { fixed_str(&info.id, 0, 16) }
pub fn title_str(info: &AspInfo) -> &str { fixed_str(&info.title, 0, 16) }

pub fn cat_label(cat: u32) -> &'static str {
    match cat {
        0 => "系统",
        1 => "工具",
        2 => "网络",
        3 => "媒体",
        4 => "开发",
        5 => "安卓",
        _ => "其他",
    }
}

/// 权限位：bit0 相机 1 麦克风 2 位置 3 存储 4 通知。
pub fn perms_label(perms: u32) -> &'static str {
    if perms == 0 { return "无敏感权限"; }
    // 只有单一常见组合时给短名；位图组合由 UI 另行展开。
    match perms {
        1 => "相机",
        2 => "麦克风",
        4 => "位置",
        8 => "存储",
        16 => "通知",
        _ => "组合权限",
    }
}

/// 开机预置内置示例包。示例载荷是星语源码，仅打通「打包 → 校验 → 登记」链路。
pub fn init() {
    let sample = include_bytes!("../../assets/asp/xingdemo.asp1");
    match preseed(sample) {
        Ok(()) => crate::println!("[ASP] 预置示例包登记成功，count={}", count()),
        Err(e) => crate::println!("[ASP] 预置示例包失败：{}", e),
    }
}
