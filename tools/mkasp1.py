#!/usr/bin/env python3
"""ASP1 应用分发包打包器（规范四.3：应用清单 + 载荷校验 + 签名槽）

包格式（定长 164 字节头 + 载荷，小端）：

  0..4    magic `"ASP1"`
  4..8    格式版本 u32 = 1
  8..12   flags u32（bit0：已签名）
  12..16  保留 u32
  16..32  应用 id（ASCII，NUL 填充，16 字节）
  32..48  显示名（UTF-8，NUL 填充，16 字节）
  48..52  版本号 u32
  52..56  最低系统版本 u32
  56..60  类别 u32（0 系统 1 工具 2 网络 3 媒体 4 开发 5 安卓）
  60..64  权限位掩码 u32（bit0 相机 1 麦克风 2 位置 3 存储 4 通知）
  64..68  载荷偏移 u32（= 168）
  68..72  载荷长度 u32
  72..104 载荷 SHA-256（32 字节，打包时实算）
  104..168 签名槽（64 字节，预留；全 0 = 未签名，安装器不得标 PASS）

载荷可以是星语源码、ELF 或后续定义的运行产物；本格式只负责清单、边界与
载荷完整性校验。签名校验链接入前，签名槽保持全 0，包状态如实标「未签名」。

用法：
  python3 tools/mkasp1.py <载荷文件> <id> <标题> <版本号> <最低系统> \
      <类别> <权限掩码> <输出.asp1>
"""
import struct, sys, hashlib

HDR = 168
MAGIC = b"ASP1"
VERSION = 1


def _fix(b: bytes, n: int) -> bytes:
    b = b[:n]
    return b + b"\x00" * (n - len(b))


def build(payload: bytes, app_id: str, title: str, ver: int, min_os: int,
          cat: int, perms: int, signed: bool, out: str) -> None:
    if len(payload) == 0:
        raise SystemExit("载荷为空")
    digest = hashlib.sha256(payload).digest()
    flags = 1 if signed else 0
    hdr = struct.pack(
        "<4sIII16s16sIIIIII32s64s",
        MAGIC, VERSION, flags, 0,
        _fix(app_id.encode("ascii", "replace"), 16),
        _fix(title.encode("utf-8"), 16),
        ver, min_os, cat, perms,
        HDR, len(payload), digest,
        b"\x00" * 64,
    )
    assert len(hdr) == HDR, len(hdr)
    with open(out, "wb") as f:
        f.write(hdr + payload)
    print("[ASP1] %s  id=%s 标题=%s 载荷=%d 字节 sha256=%s…"
          % (out, app_id, title, len(payload), digest.hex()[:16]))


if __name__ == "__main__":
    if len(sys.argv) != 9:
        print(__doc__)
        raise SystemExit(2)
    payload = open(sys.argv[1], "rb").read()
    build(payload, sys.argv[2], sys.argv[3], int(sys.argv[4]), int(sys.argv[5]),
          int(sys.argv[6]), int(sys.argv[7]), False, sys.argv[8])
