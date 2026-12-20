# Aster PC 刷机 / 解锁工具（aster-tool.py）

`tools/aster-tool.py` 是面向电脑端的一站式工具：算解锁码、校验镜像、枚举磁盘、
写盘刷入，另带一个 Tkinter 图形向导。底层复用仓库内 `aster-dev.py`（算码）与
`flash_pi.py`（刷写），避免两处算法漂移。

署名：无定工作室。

## 运行环境

- Python 3.8+，无第三方依赖；图形向导需要 Tkinter（Linux 通常随发行包自带）。
- 写盘在 Linux/macOS 需要 root；Windows 走磁盘设备枚举。

## 命令一览

| 子命令 | 作用 |
|---|---|
| `codes` | 读当前构建 EX3，派生 DL 解锁码 / 测试激活码 |
| `verify <镜像>` | 复核 SHA-256；有开发密钥时复算 HMAC-MAC 与链绑定 |
| `list` | 枚举可写块设备（刷写前确认目标盘） |
| `flash` | 把镜像写入选定设备，支持 `--dry-run` 与回读校验 |
| `selftest` | RFC HMAC 向量 + 已知 EX3 解锁码断言，自检算法一致 |
| `gui` | 打开三页签图形向导：解锁码 / 校验镜像 / 刷写 |

## 常用操作

```bash
# 1. 自检：确认本机工具算法与内核一致
python3 tools/aster-tool.py selftest

# 2. 算当前构建的 DL 解锁码（进 ASECBoot 输入，或终端 dl unlock <码>）
python3 tools/aster-tool.py codes

# 3. 校验发行镜像（先对照同目录 SHA256SUMS，再对照构建清单）
python3 tools/aster-tool.py verify dist/aster-os-1.3.1.iso

# 4. 枚举磁盘，认准目标盘后再写（dry-run 不落盘）
python3 tools/aster-tool.py list
python3 tools/aster-tool.py flash --image build/aster.img --device /dev/sdX --dry-run

# 5. 图形向导
python3 tools/aster-tool.py gui
```

## 校验规则

- **SHA-256**：镜像整体摘要，与发行目录 `SHA256SUMS` 或构建清单比对。
- **HMAC-MAC / 链绑定**：需要 `boot/keys/boot.key`（开发密钥，不随发布包分发）；
  无密钥时只列摘要，不冒充已验签。
- 构建清单记录的是内核载荷摘要；发行介质（ISO/IMG）优先对照同目录 SUMS 文件，
  尺寸与清单不符时不强行比对。

## 解锁码算法（与设备侧一致）

```
key = SHA256("ASTER-DL-UNLOCK-V1" ‖ EX3[0:16])
mac = HMAC-SHA256(key, "UNLOCK")
code = hex8(mac).upper()
```

换构建 / 换 EX3 后旧码作废，重跑 `codes` 取新码。
