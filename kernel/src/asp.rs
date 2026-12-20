// Aster Kernel — ASP1 应用分发包：清单解析 / 签名链验签 / 载荷保留 / 注册表
//
// 格式规范见 docs/asp1-format.md。本模块做四件事：
//   1. 解析 ASP1 定长头（魔数 / 版本 / 清单 / 载荷偏移长度 / SHA-256 / 签名槽）；
//   2. 复算载荷 SHA-256（完整性），再用 EX3 派生的 HMAC 密钥复核签名槽（签名链）；
//   3. 把通过校验的载荷保留在内存槽位，XCE1 原生载荷可经 xce 加载器拉起；
//   4. 注册表元数据写入 AsterFS（asp.reg），重启后恢复登记条目。
//
// 诚实边界：载荷文件本身只在内存保留，重启后不再保留；星语源码 / ELF 等非
// XCE1 载荷尚未接入解释器或加载器，拉起时会如实报错，不冒充可运行。
#![allow(static_mut_refs)]

const HDR: usize = 168;
const VERSION: u32 = 1;
const MAX: usize = 8;
const PAYLOAD_CAP: usize = 6144;
const REG_MAGIC: &[u8; 8] = b"ASPREG10";
// 记录：id16 + title16 + ver4 + min_os4 + cat4 + perms4 + payload_len4 + sha32 + signed1 + held1 = 86，再加 CRC32 4
const RECORD: usize = 86;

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
    /// 签名链已复核通过（HMAC 与签名槽逐字节一致）；false = 未签名或验签失败被拒。
    pub signed: bool,
    /// 预置包（随镜像带入注册表），区别于本机装入。
    pub staged: bool,
    /// 载荷仍保留在内存槽位；重启后恢复的条目为 false，不能直接拉起。
    pub held: bool,
}

#[derive(Clone, Copy)]
struct Slot {
    info: AspInfo,
    used: bool,
    payload: [u8; PAYLOAD_CAP],
    payload_len: usize,
}

const EMPTY_INFO: AspInfo = AspInfo {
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
    held: false,
};

static mut SLOTS: [Slot; MAX] = [Slot {
    info: EMPTY_INFO,
    used: false,
    payload: [0; PAYLOAD_CAP],
    payload_len: 0,
}; MAX];

fn le_u32(b: &[u8], off: usize) -> u32 {
    (b[off] as u32) | ((b[off + 1] as u32) << 8) | ((b[off + 2] as u32) << 16) | ((b[off + 3] as u32) << 24)
}

fn fixed_str(b: &[u8], off: usize, n: usize) -> &str {
    let end = b[off..off + n].iter().position(|&c| c == 0).unwrap_or(n);
    core::str::from_utf8(&b[off..off + end]).unwrap_or("?")
}

/// ASP 签名密钥：SHA256("ASTER-ASP-V1" ‖ EX3[0..16])，只在本次构建内有效。
fn asp_key() -> [u8; 32] {
    let mut buf = [0u8; 16 + 16];
    buf[..16].copy_from_slice(b"ASTER-ASP-V1");
    buf[16..].copy_from_slice(&crate::ex3::EX3[..16]);
    crate::dl::sha256(&buf)
}

/// 参与签名的消息体：魔数 + id + 标题 + 四个 u32 清单字段 + 载荷摘要。
fn signed_message(buf: &[u8]) -> [u8; 84] {
    let mut m = [0u8; 84];
    m[0..4].copy_from_slice(&buf[0..4]);
    m[4..20].copy_from_slice(&buf[16..32]);
    m[20..36].copy_from_slice(&buf[32..48]);
    m[36..40].copy_from_slice(&buf[48..52]);
    m[40..44].copy_from_slice(&buf[52..56]);
    m[44..48].copy_from_slice(&buf[56..60]);
    m[48..52].copy_from_slice(&buf[60..64]);
    m[52..84].copy_from_slice(&buf[72..104]);
    m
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

    // 签名槽 104..168：全 0 = 未签名；非空则必须通过 HMAC 链复核，否则拒绝。
    let sig_slot = &buf[104..136];
    let has_sig = buf[104..168].iter().any(|&c| c != 0);
    let signed = if !has_sig {
        false
    } else {
        let key = asp_key();
        let mac = crate::dl::hmac(&key, &signed_message(buf));
        if mac.as_slice() != sig_slot {
            return Err("签名链校验失败（HMAC 不符）");
        }
        true
    };
    if flags & 1 != 0 && !signed { return Err("签名标志置位但签名无效"); }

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
        held: false,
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

fn hold_payload(s: &mut Slot, buf: &[u8], payload_off: usize, payload_len: usize) -> bool {
    if payload_len <= PAYLOAD_CAP {
        s.payload[..payload_len].copy_from_slice(&buf[payload_off..payload_off + payload_len]);
        s.payload_len = payload_len;
        s.info.payload_len = payload_len as u32;
        s.info.held = true;
        true
    } else {
        s.payload_len = 0;
        s.info.held = false;
        false
    }
}

/// 本机装入：解析 → 去重 → 登记 → 保留载荷。重复装入同名包会刷新清单与载荷。
pub fn install(buf: &[u8]) -> Result<(), &'static str> {
    let mut info = parse(buf)?;
    info.staged = false;
    let payload_off = HDR;
    let payload_len = info.payload_len as usize;
    unsafe {
        if let Some(i) = id_index(&info.id) {
            let held = hold_payload(&mut SLOTS[i], buf, payload_off, payload_len);
            info.held = held;
            SLOTS[i].info = info;
            save_registry();
            return Ok(());
        }
        let mut i = 0;
        while i < MAX {
            if !SLOTS[i].used {
                let held = hold_payload(&mut SLOTS[i], buf, payload_off, payload_len);
                info.held = held;
                SLOTS[i].info = info;
                SLOTS[i].used = true;
                save_registry();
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
    let payload_off = HDR;
    let payload_len = info.payload_len as usize;
    unsafe {
        let mut i = 0;
        while i < MAX {
            if !SLOTS[i].used {
                let held = hold_payload(&mut SLOTS[i], buf, payload_off, payload_len);
                info.held = held;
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
        if i < MAX {
            SLOTS[i].used = false;
            SLOTS[i].payload_len = 0;
        }
    }
    save_registry();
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

/// 取第 i 个槽位保留的载荷（未保留返回 None）。
pub fn payload(i: usize) -> Option<&'static [u8]> {
    unsafe {
        if i < MAX && SLOTS[i].used && SLOTS[i].info.held {
            Some(&SLOTS[i].payload[..SLOTS[i].payload_len])
        } else {
            None
        }
    }
}

/// 拉起第 i 个已登记包。XCE1 原生载荷交给 xce 加载器；其余类型如实报错。
pub fn launch(i: usize) -> Result<u64, &'static str> {
    let p = payload(i).ok_or("载荷未保留（重启后需重新安装）")?;
    if p.len() >= 4 && &p[0..4] == b"XCE1" {
        crate::xce::run(p)
    } else {
        Err("载荷类型暂不支持直接运行（星语源码需解释器）")
    }
}

// ---------------- 注册表落盘（AsterFS: asp.reg） ----------------

fn put_u32(b: &mut [u8], off: usize, v: u32) {
    b[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

fn record_bytes(info: &AspInfo, out: &mut [u8; RECORD]) {
    out[..16].copy_from_slice(&info.id);
    out[16..32].copy_from_slice(&info.title);
    put_u32(out, 32, info.ver);
    put_u32(out, 36, info.min_os);
    put_u32(out, 40, info.cat);
    put_u32(out, 44, info.perms);
    put_u32(out, 48, info.payload_len);
    out[52..84].copy_from_slice(&info.sha);
    out[84] = info.signed as u8;
    out[85] = info.held as u8;
}

fn save_registry() {
    let mut buf = [0u8; 8 + MAX * (RECORD + 4)];
    buf[..8].copy_from_slice(REG_MAGIC);
    let mut nrec = 0usize;
    unsafe {
        let mut i = 0;
        while i < MAX {
            if SLOTS[i].used && !SLOTS[i].info.staged {
                let base = 8 + nrec * (RECORD + 4);
                let mut rec = [0u8; RECORD];
                record_bytes(&SLOTS[i].info, &mut rec);
                let crc = crate::afs::crc32(&rec);
                buf[base..base + RECORD].copy_from_slice(&rec);
                put_u32(&mut buf, base + RECORD, crc);
                nrec += 1;
            }
            i += 1;
        }
    }
    let len = 8 + nrec * (RECORD + 4);
    if crate::afs::write_file("asp.reg", &buf[..len]).is_ok() {
        let _ = crate::afs::sync();
    }
}

fn load_registry() {
    let mut buf = [0u8; 8 + MAX * (RECORD + 4)];
    let n = match crate::afs::read_file("asp.reg", &mut buf) {
        Ok(n) => n,
        Err(_) => return,
    };
    if n < 8 || &buf[..8] != REG_MAGIC { return; }
    let per = RECORD + 4;
    let total = (n - 8) / per;
    let mut k = 0;
    while k < total {
        let base = 8 + k * per;
        let mut rec = [0u8; RECORD];
        rec.copy_from_slice(&buf[base..base + RECORD]);
        let crc = u32::from_le_bytes([buf[base + RECORD], buf[base + RECORD + 1], buf[base + RECORD + 2], buf[base + RECORD + 3]]);
        if crate::afs::crc32(&rec) != crc { k += 1; continue; }
        let mut id = [0u8; 16];
        id.copy_from_slice(&rec[..16]);
        let mut title = [0u8; 16];
        title.copy_from_slice(&rec[16..32]);
        let mut sha = [0u8; 32];
        sha.copy_from_slice(&rec[52..84]);
        let info = AspInfo {
            id,
            title,
            ver: u32::from_le_bytes(rec[32..36].try_into().unwrap()),
            min_os: u32::from_le_bytes(rec[36..40].try_into().unwrap()),
            cat: u32::from_le_bytes(rec[40..44].try_into().unwrap()),
            perms: u32::from_le_bytes(rec[44..48].try_into().unwrap()),
            payload_len: u32::from_le_bytes(rec[48..52].try_into().unwrap()),
            sha,
            signed: rec[84] != 0,
            staged: false,
            held: false, // 重启后载荷未保留，需重新安装才能拉起
        };
        unsafe {
            if id_index(&id).is_none() {
                let mut i = 0;
                while i < MAX {
                    if !SLOTS[i].used {
                        SLOTS[i].info = info;
                        SLOTS[i].used = true;
                        SLOTS[i].payload_len = 0;
                        break;
                    }
                    i += 1;
                }
            }
        }
        k += 1;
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

/// 开机预置内置示例包，再恢复 AsterFS 里登记过的包。示例载荷是星语源码，
/// 仅打通「打包 → 校验 → 登记 → 落盘」链路。
pub fn init() {
    let sample = include_bytes!("../../assets/asp/xingdemo.asp1");
    match preseed(sample) {
        Ok(()) => crate::println!("[ASP] 预置示例包登记成功，count={}", count()),
        Err(e) => crate::println!("[ASP] 预置示例包失败：{}", e),
    }
    load_registry();
    crate::println!("[ASP] 注册表恢复完成，count={}", count());
}
