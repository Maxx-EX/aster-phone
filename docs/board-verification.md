# 在开发板上验证 Aster Phone（1.3.0）

这份说明讲清楚：**从编译到上机，每一步怎么启动、接什么线、看到什么算通过、哪些还不能算通过**。
Aster 是自研引导器 + Rust no_std 内核 + 720×1560 帧缓冲手机界面，没有 Linux / Android / GPU 库；
验证必须分层做，**QEMU 跑通不等于真机验收通过**。

> 刷写流程（镜像分区、`flash_pi.py`、手工 `dd`）见 [PI_FLASH.md](PI_FLASH.md)；
> 本文件只讲验证顺序、接线、预期现象与判据。

---

## 0. 三层验证，不要跳层

| 层级 | 环境 | 验证什么 | 不能证明什么 |
|---|---|---|---|
| L1 | QEMU `virt`（TCG 软件模拟） | 手机 UI 回归：开机链、锁屏、桌面、应用跳转、排版字距、密码切换、触摸命中 | 真机外设时序、真实 SDHCI/SDIO、真实射频、物理触摸与屏幕 |
| L2 | QEMU `raspi3b` | 板级驱动代理：盘引导 → 验签 → 拼内核、SDHCI 块读、MBR/AsterFS 探测 | 真实 SD 卡信号质量、BCM43438 上电时序、真机 PLL/时钟 |
| L3 | 真机树莓派 3B / 3B+ / 4B | 串口引导日志、SD 卡上电、内核接管；屏幕与触摸按当前适配状态逐项核对 | 除下列「已上机核对」项外，WiFi / 音频 / 传感器均未验收 |

当前发行物（Release 里的 ISO / IMG / ELF）只含 L1 用的 `virt` 镜像；真机镜象要在本机按第 4 节构建。

---

## 1. 准备与构建

### 1.1 工具链

在开发机（x86 Linux 或 ARM64 Linux）上准备：

- `rustc / cargo`（`aarch64-unknown-none` 目标）
- `aarch64-linux-gnu-gcc`、`aarch64-linux-gnu-objcopy`
- `qemu-system-aarch64`
- `python3` + Pillow（字模生成、打包脚本用）

环境被回收后，在仓库根目录执行一次：

```sh
sudo bash tools/setup-env.sh
```

脚本末尾「14 项就绪 2 项缺失」属正常；缺的两项是本机才有的可选件，不影响裸机构建。

### 1.2 编译链（顺序不能乱）

```sh
cd aster-os
export PATH=$HOME/.cargo/bin:$PATH

python3 tools/genfont.py     # 字模入库产物，本机字体只在这一步用
make image                   # 编译内核 → 签 .ast → 链接自包含引导器 aster-boot.elf
make img                     # 打 8 MiB AsterFS 数据盘 aster.img
make sign                    # 重算 HMAC / EX3 绑定
make boot-disk               # 盘引导器 aster-boot-disk.elf
```

产物（`build/`）：

| 文件 | 作用 | 大小参考 |
|---|---|---:|
| `aster-boot.elf` | 自包含引导器，内核已内嵌；L1 直接 `-kernel` 用 | ~2.29 MB |
| `aster-boot-disk.elf` | 盘引导器，从 AsterFS 读分段内核并验签 | 156,688 B |
| `aster-kernel.ast` | 签名后的内核镜像（HMAC / EX3 槽） | ~2.13 MB |
| `aster.img` | 8 MiB AsterFS 数据盘 | 8 MiB |

### 1.3 校验产物指纹

打包前先记录本次构建的 SHA-256，真机对比用：

```sh
sha256sum build/aster-boot.elf build/aster-boot-disk.elf build/aster-kernel.ast build/aster.img
```

Release 资产里的 `SHA256SUMS` 应能 `sha256sum -c` 通过；回下载的二进制要和记录值一致，不一致说明拉到了旧件或被改动。

---

## 2. L1：QEMU `virt` 手机界面回归

### 2.1 启动命令

```sh
qemu-system-aarch64 \
  -M virt -cpu cortex-a72 -m 512M -smp 1 \
  -global virtio-mmio.force-legacy=false \
  -kernel build/aster-boot.elf \
  -drive if=none,file=build/aster.img,format=raw,id=d0,file.locking=off,cache=writethrough \
  -device virtio-blk-device \
  -device virtio-gpu-device \
  -device virtio-keyboard-device \
  -device virtio-tablet-device \
  -serial stdio -display none -vnc 127.0.0.1:1
```

- 显示：无图形环境用 VNC 客户端连 `127.0.0.1:5901`（脚本默认端口）；有桌面环境可去掉 `-display none` 开窗口。
- 触摸：必须带 `-device virtio-tablet-device`，漏了会「有画面没触摸」。
- 显卡：必须是 `virtio-gpu-device`（virtio-mmio）；用 `virtio-gpu-pci` 会一直 `Guest has not initialized the display`。

### 2.2 预期启动过程

1. 串口先出现引导器 banner 与 AVP / HMAC / EX3 三级校验记录；
2. 内核接管 → 星芒开机动画 → 锁屏页（细体大钟 + 日期 + 状态卡）；
3. **从下往上滑**解锁（不是点按），进入 4×4 桌面，应看到 15 个用户应用图标，末行不足一排时整行居中。

### 2.3 逐项验收清单

| # | 操作 | 通过判据 | 本轮（1.3.0）重点 |
|---|---|---|---|
| 1 | 上滑解锁 | 进入桌面，图标 / 日期 / 状态栏时间正常 | — |
| 2 | 进「安卓」页 | `classes.dex`、`stored+deflate`、`frame()` 英文成组紧凑，**不再一字一空隙** | ✅ 字距修复 |
| 3 | 进「文件」页 | `aster-kernel.ast`、`user/*.elf`、`demo.xce`、`update.aup` 词距正常 | ✅ 字距修复 |
| 4 | 进「更新」页 | `aster-phone.img`、`magic`、`SHA-256`、`boot/kernel` 紧凑；版本号显示 **1.3.0** | ✅ 版本 |
| 5 | 进「商店」切三个页签 | 原生包 / ASP 包 / 安卓包列表不裁切、按钮不压字；底栏页码与翻页钮不重叠 | — |
| 6 | 进「网络」→ 扫描 → 选第一行 WPA2 热点 | 弹出密码条，掩码点随输入增减；不足 8 位提示「至少 8 位」 | — |
| 7 | 软键盘输入 3 个字母 | 密码条显示 3 个掩码点；点右侧「显示」→ 出明文 `asd`，按钮变「隐藏」；再点回掩码 | ✅ 明文 / 掩码切换 |
| 8 | 设置 → 安全权限 | 进入 ASECBoot 安全引导：EX3 指纹 / AVP 签名 / 握手三道通过；DL 锁 / Extreme 必须经此模式；设置行右侧显示「DL 已锁定」「DL 已解锁」「Extreme 已开」等真实状态。QEMU 实测：按本机 EX3 派生的 16 位码解 DL → 状态「DL 已解锁」；再进 ASECBoot 开 Extreme → 状态「Extreme 已开」；未过 ASECBoot 时终端 `ex` / `dl unlock` 直接拒绝 | ✅ ASECBoot 门禁 · 链路实测 |
| 9 | 设置 → 系统与更新 | 分组卡片、真实时钟、更新记录 1.3.0 / 1.2.3 / 1.2.2；底部重启 / 关机二次确认，确认后先亮红色预警屏再断电 | ✅ 红色预警 |
| 10 | 设置 → 关于本机 → 连点版本号 5 次 | 解锁开发者选项；返回设置可见「开发者选项」行，进入后调试开关 / 安全态 / 诊断四项布局正常 | — |
| 11 | 各子页面左上角返回 | 按返回栈回到父页面，不直接跳桌面 | — |

串口可核对的关键日志（出现即对应子系统上线）：`[BLK] virtio-blk 已就绪`、AsterFS 挂载记录、EX3 绑定记录。
日志里标注「未实现 / 占位 / 演示数据」的项，界面上也应是同样措辞，**不能出现一律 PASS 的假通过**。

### 2.4 常见 L1 问题

| 现象 | 原因 | 处理 |
|---|---|---|
| 一直 `Guest has not initialized the display` | 用了 `virtio-gpu-pci` | 换成 `-device virtio-gpu-device` |
| 有画面点不动 | 漏了 tablet | 加 `-device virtio-tablet-device` |
| 挂 ISO 起不来 | ISO 是发行介质，不是 UEFI 引导盘 | 用 `-kernel` 传 `aster-boot.elf` |
| 盘引导报地址重叠 | `-device loader` 撞 DTB 区（0x40000000） | 盘引导也用 `-kernel aster-boot-disk.elf` |

---

## 3. L2：QEMU `raspi3b` 盘启动代理验证

这一层不看手机界面，只验证「引导器从盘读内核 → 验签 → 拼接 → 跳 EL1」与 SDHCI / AsterFS 链路。

```sh
make run-rpi3
```

该目标会先构建 `build/aster-sdcard.img`（MBR + FAT32 启动分区 + AsterFS 数据分区），再用 `raspi3b` 启动、串口接 stdio。

### 3.1 预期日志（逐条对上才算通过）

```text
[SD] 就绪 rca=0x4567 sectors=2097152
[BLK] SDHCI 块设备已就绪  2097152 扇区 / 1024 MiB
[SD-RD] 首块读取成功 lba=0 first=00000000
  AsterFS  2047 块 × 4 KiB = 8188 KiB，空闲 1562 块
  分区 1 : asterfs  LBA 133120+1964032  类型 131
```

串口进内核 shell 后可输入：

```text
disk      # 块设备 / 分区探测
df        # AsterFS 块占用与空闲
ls        # 根目录条目
help      # 可用命令
```

手动等价命令：

```sh
qemu-system-aarch64 -M raspi3b -m 1G \
  -kernel build/aster-boot.elf \
  -drive if=sd,format=raw,file=build/aster-sdcard.img \
  -serial stdio -display none -monitor none
```

退出：`Ctrl+A X`；`halt` 在部分 QEMU 机型上不会自动收进程，必要时 `timeout` 或关终端。

---

## 4. L3：真机树莓派上电

### 4.1 硬件清单

- 树莓派 3B / 3B+ / 4B（当前板级特性按 `rpi3` / `rpi4` 两个 feature 区分）；
- ≥ 4 GB SD 卡（镜像数据分区约 959 MiB）；
- USB-TTL 串口线（**3.3 V 电平**，别接 5 V）；
- 供电：推荐官方 5 V 电源；串口线取电不足以带动板子时，板子独立供电；
- 显示 / 触摸：当前界面走帧缓冲直写，真机屏幕与触摸驱动属于待核对项，见第 5 节。

### 4.2 构建真机镜像

```sh
# 整卡镜像（MBR + FAT32 启动分区 + AsterFS 数据分区）
make sdcard

# 或单出 kernel8.img（3B/3B+）：拷到 SD 卡 FAT32 启动分区即可
make rpi3

# 4B 单独出内核镜像
make rpi4
```

`make sdcard` 会先拉树莓派固件（`tools/fetch-fw.sh build/fw`），再签 EX3、编 `rpi3` 内核、打 SD 镜像。

### 4.3 烧录 SD 卡

图形 / 命令行 / 手工 `dd` 三种方式与回读校验见 [PI_FLASH.md](PI_FLASH.md)。摘要：

```sh
# 列本机可写磁盘
python3 tools/flash_pi.py --list

# 写入并回读分块校验（把 /dev/sdX 换成 SD 卡节点）
sudo python3 tools/flash_pi.py \
  --image build/aster-sdcard.img --device /dev/sdX --yes --verify
```

写完 `sync`，拔卡前确认回读校验通过。

### 4.4 串口接线

PL011 UART0，**115200 8N1**（无流控）：

| 树莓派 GPIO | 接 USB-TTL | 说明 |
|---|---|---|
| GPIO14（TXD，pin 8） | RXD | 板子发 → 串口收 |
| GPIO15（RXD，pin 10） | TXD | 串口发 → 板子收 |
| GND（pin 6 / 9） | GND | 共地，必须接 |

- 串口工具：`minicom -b 115200 -8 -D /dev/ttyUSB0` 或 `picocom /dev/ttyUSB0 -b 115200`；
- 板级 UART 基址：rpi3 `0x3F201000`，rpi4 `0xFE201000`，virt `0x09000000`；
- **TX/RX 交叉接**，只接 GND 不交叉会出现「板子有输出、主机收不到」。

### 4.5 上电观察与判据

1. 插 SD 卡、接好串口后再上电；
2. 串口先出引导器输出；无输出先查接线、电平、TX/RX 是否交叉、TX 脚是否被蓝牙占用（3B/4B 串口复用需在固件配置里切到 GPIO）；
3. 出现「内核已接管」与 AsterFS 记录，即算 **L3 引导链路通过**；
4. 屏幕 / 触摸 / WiFi 等外设按第 5 节现状逐项标注，不在引导通过时一并算通过。

---

## 5. 真机现状与尚未验收项（诚实边界）

| 子系统 | 当前状态 | 上机要看什么 / 缺口 |
|---|---|---|
| 引导 + 三级校验 | 真机链路按 PL011 / SDHCI 代码路径编译；L2 已在 `raspi3b` 代理验证 | 真机 SD 卡首块读、MBR p2 探测、AsterFS CRC；L3 待实机记录 |
| 存储（SDHCI / SD 卡） | L2 验证 CMD17 单块读、1 GiB SDSC 字节寻址 | 真机 SD 卡时序、不同容量 / 品牌兼容性 |
| 显示 | 帧缓冲整数光栅直写；QEMU 走 virtio-gpu mmio | 真机屏驱（HDMI / MIPI DSI）未接；当前不承诺真机画面可显 |
| 触摸 | QEMU 走 virtio-tablet 绝对坐标 | 真机电容屏 / 触摸控制器驱动未接；触控画板页仅在 tablet 代理下可用 |
| WiFi（BCM43438） | **未完成**：SDHCI → SDIO 枚举 → 固件上传 → WPA2 四步握手四步都缺 | 热点列表 / 信号 / 连接态是界面演示数据；真机不会扫到真实 AP，不要据此判断射频已通 |
| 基带 / 蜂窝 | 模拟占位 | 无射频硬件，不接真实蜂窝 |
| 音频 / 振动 | 界面音效占位 | 无编解码器驱动 |
| 传感器（环境光 / 天气） | 占位文案 | 无传感器，天气标「演示」 |
| 存储加密 / 锁屏 PIN | 未实现，关于页 / 开发者页直接标「未实现」 | 上机也应保持此标注，不补假 PASS |
| 密码落盘 / 忘记网络 | 未做；密码只在内存缓冲，切换显示不持久化 | 真机连接后密码仍不落盘 |

### 5.1 已知 QEMU 与真机的设备替换关系

| QEMU `virt` 设备 | 真机对应 | 现状 |
|---|---|---|
| `virtio-blk-device` | SDHCI + SD 卡 | 代码路径已分板级；真机兼容性待验 |
| `virtio-gpu-device` | HDMI / DSI 显示控制器 | 真机屏驱未接 |
| `virtio-tablet-device` | 电容触摸控制器 | 真机触摸未接 |
| `virtio-net` 有线 | 板载以太网（如有） | 内核有线栈沿用桌面版；手机页流量计数为演示 |

---

## 6. 验收记录模板

每次上机留一份记录，避免把 QEMU 结论带到真机结论里：

| 项 | 记录 |
|---|---|
| 日期 / 操作员 | |
| 板型（3B / 3B+ / 4B / QEMU virt / raspi3b） | |
| 镜像文件 + SHA-256 | |
| 串口波特率 / 接线 | 115200 8N1，TX/RX 交叉，共地 |
| 引导日志关键字 | banner / 三级校验 / 内核接管 / AsterFS 记录 |
| 界面现象（L1 清单逐条） | 通过 / 现象 / 截图 |
| 外设现象 | 显示 / 触摸 / WiFi / 音频 分别标注 |
| 遗留问题 | |
| 结论 | L1 通过 / L2 通过 / L3 引导通过 / 未通过（写明卡在哪一层） |

---

## 7. 本轮（1.2.3）改动对应到验证点

- **英文字距**：第 2.3 节 #2 / #3 / #4——含窄字母（i/l/r/t/f/./括号）的英文词成组紧凑，不再被拉散；根因是窄字推进宽被统一下限抬高，已把下限从 `5/16` 字高降到 `3/16`，保留 1px 发丝间距。
- **密码明文切换**：第 2.3 节 #7——密码条右侧「显示 / 隐藏」来回切掩码与明文；状态随连接 / 断开复位，不落盘。
- **探针复核覆盖**：安卓 / 文件 / 更新 / 商店三页签 / 设置 / 系统与更新 / 开发者页，均在 L1 截图目检；触控画板 / 锁屏两个调试页不上桌面，从开发者或终端入口进入，单独核对。
