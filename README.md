# Aster Phone · 星芒手机系统

把 [Aster OS](https://github.com/Maxx-EX/aster-os) 从 1024×768 的桌面改造成一台**竖屏、可触摸的手机系统**：
720×1560（19.5:9）真实帧缓冲、完整开机流程、锁屏上滑解锁、4×4 桌面与 Dock、可拖拽的控制中心、
白瓷超椭圆图标、5 个新系统页（安卓容器 / 商店 / 网络 / 权限 / 更新）与重构后的设置页。
**1.1.6 起出厂即浅色**：整套调色板、四套壁纸、玻璃面板、开关与按钮都换成浅色语言，控制中心整段重排。
全部跑在自研引导器 + Rust 内核之上，没有 Linux、没有 Android、没有 GPU 加速库——
每一个像素都是内核里的整数光栅代码画出来的。

![home](docs/shots/02-home.jpg)

## 演示

约 60 秒实录：星芒开机（AVP/EX3 三级校验逐行打印）→ 锁屏 → 上滑解锁 → 控制中心（拉亮度、拨开关）→
长按设置图标看按压缩放 → 设置 → 网络 → 权限矩阵 → 商店（切到"安卓包"页签）→ 安卓容器里启动 APK →
计算器 → 桌面。

全程由 QMP 注入真实触摸事件驱动，无剪辑、无加速。

[`docs/aster-phone-demo.mp4`](docs/aster-phone-demo.mp4)（约 60 秒 / 540×1170）

## 界面做了什么

- **一套白瓷超椭圆图标**：26 种线稿图标，统一线宽 `0.044·s`、细节线 `0.033·s`；底色是白瓷渐变
  （`mix(#FFFFFF, hue, 14)` → `mix(#F2F5FA, hue, 22)`）+ 顶部 1px 白高光 + `#E3E8F0` 发丝边 +
  两层淡投影，线稿色 `mix(#17202B, hue, 62)`——浅色底上不糊，也不靠彩色块撑。按压时缩到 **0.9**（以图标中心为锚）。
- **真·毛玻璃**：`phone/glass.rs` 用 96×208 的离屏缓存做**预模糊**（对壁纸解析式取色 + 两遍 7 抽样盒式模糊），
  画面板时逐行采样、再叠 1px 上亮下暗的发丝边。因为模糊是预先算好的，整屏玻璃面板刷新不掉帧。
  16px 竖条纹的坑也在这里解决的：横向改用面板中心单色，不再逐列采样。
- **字体与留白**：`tools/genfont.py` 生成三档点阵（16 / 24 / 32px），英文走 Inter，
  中文 16px 用 Noto Sans CJK Regular、24/32px 用 Light。**ASCII 改成比例字宽**——
  用每字墨迹左右边界算推进宽度，`i/l` 收窄、`m/w` 放宽，不再是等宽观感。
  锁屏大钟是矢量描边数字，笔画权重 6%（细体），而不是位图放大。
- **配色克制（浅色）**：底色 `#F3F5F8`，正文 `#14181F` / `#4C5666` / `#8A93A2` 三级灰，
  只有一个强调色 `#2F6BD8`（深一档 `#1F4C9E`），另加 `#2C8F62` 绿、`#A97825` 琥珀、`#B56A8C` 粉做状态与图标色相。
  四套壁纸（雾白 / 晨蓝 / 暖沙 / 纸白）都是竖向渐变 + 三次极淡光晕 + 纸面细颗粒，没有深色残留。

| 锁屏 | 控制中心 | 设置 |
|---|---|---|
| ![lock](docs/shots/01-lock.jpg) | ![shade](docs/shots/03-shade.jpg) | ![settings](docs/shots/04-settings.jpg) |

| 网络 | 权限（含类 root） | 安卓容器 |
|---|---|---|
| ![net](docs/shots/05-net.jpg) | ![perm](docs/shots/06-perm.jpg) | ![apk](docs/shots/09-apk.jpg) |

| 关于（真实环境与安全状态） | 开发者选项（关于页连点解锁） |
|---|---|
| ![about](docs/shots/14-about.jpg) | ![dev](docs/shots/16-dev.jpg) |

| 系统与更新（真实时钟） | 日历（完整年月日） |
|---|---|
| ![sysupd](docs/shots/17-sysupd.jpg) | ![cal](docs/shots/12-cal.jpg) |

全部 17 张截图在 [`docs/shots/`](docs/shots)，都是 QEMU 里 `screendump` 出来的原始画面（720×1560），没有后期合成，全部为 1.1.6 浅色版。

## 浅色主题（1.1.6）

上一版是深空底色：玻璃面板压 200 的黑色遮罩，白字浮在夜蓝上。1.1.6 把**出厂主题切成浅色**，不是加一个开关
——双主题要能把 `theme.rs` 的颜色常量改成运行时可切函数，会打到 `SET_G` 这类 `const` 数组的每一处调用点，代价不成比例。
这一版的做法是：

- `theme.rs` 直接换浅色调色板，`#F3F5F8` 底 + `#2F6BD8` 单一强调色；四套壁纸重定义为雾白 / 晨蓝 / 暖沙 / 纸白，
  原来的"星点"改成 alpha 压到 1/12 的冷灰颗粒（浅色底上白点会变成噪点，灰点才像纸纹）。
- 其余 `phone/*.rs` 里的硬编码 hex 按 **HSL 保持色相与饱和度、亮度取反（`L' = 1 - L`）** 批量换算，
  一次成体系，再逐页人工校观感；`theme.rs` 不参与批量，单独手写——否则强调色会被一起反相成脏橙。
- 玻璃面板不再压黑：`paint::panel` 从"半透明黑"改成白底 + `#E3E8F0` 发丝边 + 顶部白高光，
  控制中心再叠一层 `#DFE6F1` α46 的淡青灰，让白卡片在白面板上仍有层级。
- 顺手修掉一个潜伏的真 bug：`lock_screen` / `home_screen` 直接调 `glass::glass()`，却从没先 `glass::ensure(wall)`，
  离屏模糊缓冲是全 0。深色主题下"黑玻璃"正好看着像玻璃，所以一直没暴露；浅色下立刻变成灰块。
  修法是在 `glass()` 内部首行补 `ensure`，靠 `CUR` 缓存判重，不增加每帧成本。

## 控制中心（1.1.6）

旧版顶部是"大时钟 + 电源圆钮"，时间和状态栏时间重在一起，而那个电源钮点了没反应——纯装饰。这一版整段重排：

- **头部**：左边两行"12月7日 / 周一"，右边一个 52px 白圆钮进设置（真入口，`shade_hit` 里的 9 号区域）。装饰性电源钮删除。
- **开关**：2×2 白卡（无线网络 / 移动数据 / 蓝牙 / 勿扰），开启态叠 `#2F6BD8` α26 + 描边 + 46px 实底图标胶囊，关闭态是淡色相染。
- **滑杆**：改两行卡片——第一行图标 + 名称 + 百分比（去前导零），第二行整条轨道（8px，`#1F4C9E → #2F6BD8` 渐变）+ 26px 白瓷旋钮。
- **通知**：白卡 + 粉色淡染图标胶囊，标题 32 / 副标 16；底部"上滑收起"抓手 + 指示条。
- **收起热区**收紧到通知卡下方 10px 之下，手指拖出面板范围松手不会顺手把面板关掉。

## 它可以做什么

- **开机**：`ASTER-BOOT` → AVP 镜像 SHA-256（L1）/ HMAC 真实性（L2）/ EX3 签名链绑定（L3）→ 内核接管 → 星芒开机动画 → 锁屏。
  从盘启动也走同一条链：引导器从 AsterFS 读 `kernel.0..n` 分段拼接，验签通过才跳 EL1。
- **锁屏**：细体 176px 大钟、日期、天气 chip、玻璃通知卡、三栏状态（内核 / 显示 / 签名）、上滑解锁、手电与相机圆钮。
- **桌面**：4×4 网格 + 玻璃 Dock、状态栏（时间 / WiFi / 电量）、细体大时钟。
- **控制中心**：从顶部下拉跟手展开（`SHADE_MAX=900`），2×2 开关（无线网络 / 移动数据 / 蓝牙 / 勿扰）、
  亮度与音量滑杆、通知卡，上滑或点抓手收起。
- **16 个应用**：时钟、日历（蔡勒公式月历 + 今日卡）、计算器（递归下降求值）、设置、终端、任务、文件、
  安卓容器、商店、网络、权限、更新、关于、星语、触控画板、锁屏。
- **设置**：连接（无线网络 / 移动数据真开关）、安全与权限（权限中心 / 类 root 真开关）、个性化（壁纸）、
  系统（关于本机 / 开发者选项）。开发者选项默认不出现，要在「关于本机」连点版本号 5 次解锁；
  桌面网格只渲染 16 个用户应用，调试入口不上桌面。
- **关于页说实话**：运行环境写明「QEMU virt · TCG · 无 KVM · 未上真机」；安全状态只对 AVP SHA-256 与
  EX3 签名标 PASS，存储加密与锁屏 PIN 直接写「未实现」。
- **开发者选项**：输入事件环、动画开关、诊断四项（帧耗时与包日志标注「未实现」，不假装有）。
- **网络页**：连接状态、IP / 网关 / DNS / MAC、收发流量与连接数、附近热点列表与扫描 / 连接 / 断开。
- **权限页**：类 root 总开关 + 6 个应用 × 4 项权限（相机 / 通讯录 / 位置 / 存储）矩阵，一键全部允许 / 拒绝。
- **安卓容器**：内置最小 AOSP 子集——ZIP 读取、DEX 解析与解释执行、Canvas 指令、`onTouch` 事件回传，
  能直接跑仓库自带 demo APK（`assets/demo*.apk`），画布 320×200 居中放大直写帧缓冲。
- **更新页**：当前版本 1.1.6 / 内置 1.0.8、A/B 槽位状态与切换（`update::set_slot`）、AUP1 包头说明。

## 镜像：ISO 与 IMG

`dist/` 下是发行物（也在 [Releases](https://github.com/Maxx-EX/aster-phone/releases) 里）：

| 文件 | 说明 |
|---|---|
| `aster-os-1.1.6.iso` | 发行介质：`boot/` 自包含引导器、`disk/aster-data.img`、`run-qemu.sh`、README、截图 |
| `aster-os-1.1.6-virt.img` | 8 MiB AsterFS 数据盘，配合 `aster-boot-disk-1.1.6.elf` 可验证"引导器读盘 → 验签 → 启动" |
| `aster-boot-1.1.6.elf` | 自包含引导器（内嵌内核），Termux / 无 ISO 场景直接 `-kernel` 用 |
| `aster-boot-disk-1.1.6.elf` | 盘引导器（156 KB），从 AsterFS 读内核并验签 |

```bash
sh tools/mkrelease-phone.sh 1.1.6     # 重新打包 ISO + IMG
```

**说明**：Aster 是裸机加载，ISO 目前不是 UEFI/GRUB 引导盘——镜像里带一键启动脚本，
`./run-qemu.sh` 直接拉起 QEMU（`-kernel boot/aster-boot.elf`）。要做成真正的可引导光盘，
得先有 UEFI stub，这条还没做，不吹。

## 怎么跑

依赖：`qemu-system-aarch64`、`aarch64-linux-gnu-gcc`、`rustc` + `aarch64-unknown-none`。

```bash
rustup target add aarch64-unknown-none
sudo bash tools/setup-env.sh     # 一次性装交叉工具链 / QEMU / dosfstools
make image                       # build/aster-boot.elf（内核 + ASTER-BOOT）
make img                         # build/aster.img（AsterFS 数据盘）
```

启动：

```bash
qemu-system-aarch64 -M virt -cpu cortex-a72 -m 512M -smp 1 \
  -accel tcg,thread=multi -global virtio-mmio.force-legacy=false \
  -device virtio-gpu-device -device virtio-keyboard-device -device virtio-tablet-device \
  -kernel build/aster-boot.elf
```

QEMU 6.2 的 HMP 没有 `input-send-event`，触摸必须走 QMP：`tools/phone-qmp.py` 封装了
`shot / tap / drag / key / text`；`tools/phone-demo.py` 是演示视频的录制脚本（动作后静默 0.5s 再截帧，
否则 screendump 抢 vCPU 会丢手势）。

## 字体

| 层级 | 字模 | 用途 |
|---|---|---|
| 32px | Inter 26px，20x32 灰度 | 页面大标题、关于页版本号 |
| 24px | Inter 20px，16x24 | 状态栏时间、列表主行 |
| 16px | Inter 13px，10x16 | 正文、副标题、标签 |
| 汉字 32/24 | Noto Sans CJK SC **Light** | 大标题，修长 |
| 汉字 16 | Noto Sans CJK SC **Regular** | 正文，保证 1x 下不断笔 |

规则：

- 推进宽度取**墨迹宽**（不再 +2），16px 层再省掉多余侧边距 —— 之前英文看起来像等宽、字距发飘，根因就是每个字多给了 2px。
- 数字 0-9 强制 **tabular**：统一到最宽数字的推进，窄字（1）在字框内重新居中，176px 时钟跳分钟时整行不会左右抖。
- 大数字也走字模：`kernel/src/digits.rs` 里是 Inter Light 的 176px 原生点阵（0-9 与冒号，约 95 KB），`paint::digit` 按需缩小绘制。手绘矢量那套已删——`3` 的接缝、`5` 的竖笔在 176px 下修不干净。

换字体后必须 `python3 tools/genfont.py` 再 `make image`，字模是入库产物，构建不依赖本机字体。

## 输入与手势（1.1.2 修正）

两个曾经让人误判"触摸坏了"的点，都已修：

| 现象 | 真实原因 | 处理 |
|---|---|---|
| 日志 `abs=0x0`，怀疑平板不支持绝对坐标 | `virtio-input` 的 select 不是顺序号，`EV_BITS` 是 **0x11** 不是 5；未知 select 回 `size=0`，位图恒 0 | 改 `0x11`，同一设备读出 `abs=0x3`（ABS_X\|ABS_Y）、`rel=0x100`（滚轮） |
| 桌面下拉打不开控制中心，像"划不动" | 热区判定 `y < 74`，只有状态栏一条；从下沿起手会掉出热区被当成点按 | 热区放到 `PULL_ZONE=330`（到图标网格为止），触发阈值 240→180 |

事件分发本身不看能力位图：`mouse_event` 直接处理 `EV_ABS`/`EV_REL`/`EV_KEY`，所以位图错误只影响日志，不影响触摸。判断指针设备靠 `EV_ABS|EV_REL` 位图，读不到时退回设备名匹配（`Tabl`/`Mous`），这条兜底一直有效。

## 设置页结构（1.1.6）

设置页不再是"一列菜单"，改成**分组卡片**：组标题 + 卡片内若干行，每行左侧圆形徽标（低饱和同色填充，不用安卓那种高饱和色块）、中间标题与副标题、右侧当前值/开关 + 箭头。

- 数据驱动：`struct SetIt { icon, hue, title, sub, val, vcol, right }` + `SET_G: [(&str, &[SetIt]); 4]`，加一行只改数组，不动绘制。
- 四组：连接（无线网络 / 蓝牙 / 移动数据）、显示与声音（桌面和壁纸 / 显示和亮度 / 声音和振动）、安全与隐私（权限中心 / 安全）、系统（系统与更新 / 关于手机）。
- 右侧值按语义着色：连接、授权、校验 → 绿；占位 → 灰；版本类 → 普通文字色（"已连接"绿、"Aster 1.1.6" 不绿，避免把版本号当成状态成功）。
- 新增 17 号页「系统与更新」：软件更新 / 语言和输入法 / 日期和时间 / 重置 / 开发者选项，底部单独一行**真实系统时钟**（防止把静态文案当成能跑的时间服务），并附「更新记录」卡（1.1.4 / 1.1.5 / 1.1.6 三条，只写真做过的）。
- 搜索条是**占位**，右侧直接写"占位 · 无输入法"——本版没有输入法框架，不做一个点了没反应的假输入框。

版式借了安卓设置的分组节奏，配色、徽标画法、字号层级全部按 Aster 自己的浅色语言重画（低饱和圆形徽标、白瓷卡片、发丝边），没有照搬配色。

## 日历（1.1.6）

标题从"12月6日"补成完整 `2026年12月6日`（原代码算了"年"的宽度却没画"年"，屏上留了个说不清的空档）；星期几放在底部信息卡里用大字号呈现，避免和星期表头挤在一行。

## 在 Termux / 手机上跑（VNC）

Termux 里不需要 ISO，也不需要 root 挂载：直接下内核 ELF 就行。

```bash
pkg install qemu-system-aarch64-headless
# 从 Release 下 aster-boot-1.1.6.elf 到当前目录
sh tools/termux-phone.sh                     # 或 sh tools/termux-phone.sh /path/to/elf
# 手机装任意 VNC 客户端，连 127.0.0.1:5901
```

脚本会先找 `qemu-system-aarch64`，有 full 版就直接复用，不会硬装互斥的 headless 变体；
找不到才提示装哪个包。

从数据盘启动（引导器读 `kernel.0..n` → L1/L2/L3 验签 → 跳 EL1）：

```bash
sh tools/termux-phone.sh --disk aster-os-1.1.6-virt.img
```

**两个常踩的坑**（黑屏、只显示 `Guest has not initialized the display (yet)` 基本都是这两条）：

| 现象 | 原因 | 正确做法 |
|---|---|---|
| 屏幕一直 `Guest has not initialized the display` | 用了 `-device virtio-gpu-pci` | Aster 驱动的是 **virtio-mmio**，必须 `-device virtio-gpu-device` |
| 挂 ISO 起不来 | ISO 是发行介质，不是 UEFI 引导盘 | 用 `-kernel` 传 `aster-boot-1.1.6.elf` |
| 盘引导报地址重叠 | `-device loader` 加载 ELF 会撞 DTB 区（0x40000000） | 盘引导也用 `-kernel aster-boot-disk-1.1.6.elf` |
| 有画面但没触摸 | 漏了 `-device virtio-tablet-device` | 触摸走 tablet 绝对坐标 |

## 结构

```
kernel/src/phone/
  mod.rs      状态机（开机 / 锁屏 / 桌面 / 应用）、手势、主循环、转场
  paint.rs    整数光栅层：圆角矩形、渐变、光晕、抗锯齿线、矢量数字、比例字宽排版、星芒
  theme.rs    浅色配色、四套浅色壁纸、纸面颗粒
  glass.rs    离屏预模糊玻璃 + 发丝边（96×208 缓存，按壁纸索引失效）
  icons.rs    26 种线稿图标 + 每个应用的色相
  ui.rs       锁屏 / 桌面 / 状态栏 / 控制中心 / 提示条
  apps.rs     16 个应用的外壳、设置页、分发
  pages.rs    安卓容器 / 商店 / 网络 / 权限 / 更新 五个页面
  kbd.rs      终端软键盘（矢量 ⇧ / ⌫ / ⏎）
kernel/src/fb.rs          帧缓冲改成 720×1560
kernel/src/virtio_gpu.rs  命令缓冲 16 KiB → 64 KiB
kernel/src/main.rs        开机后交给 phone::start()
tools/genfont.py          生成 font.rs / font_ui.rs（含 ASCII 墨迹度量表，改文案后必须重跑）
tools/mkrelease-phone.sh  打 ISO + IMG
tools/phone-demo.py       演示视频录制
```

### 为什么是 720×1560

TCG 模拟下实测：全屏清屏 27ms、竖向渐变 15ms/帧、整帧 present ≈ 12ms。1080×2340 会让整帧重绘掉到 100ms 以上。
定在 720×1560 后设计坐标 = 像素坐标（1:1），重绘稳定在 15–40ms，交互跟手。

### 几个踩过的坑

- **镜像过 1.5 MiB 后引导器自伤**：内嵌 payload 拷贝用 `memcpy` 语义会覆盖源区，改成 `memmove`；
  引导器栈原本跟在 `.bss` 后面、正好落在内核落地区间，把它钉到 `0x40070000`（64 KiB），
  `bootinfo` 钉到 `0x40060000`。这两个 bug 不修，镜像一大就开不了机。
- **从盘启动只读 1.25 MiB**：分段循环写死 32 段 × 40 KiB，内核长到 1.98 MiB 后被截断，L1 校验必挂。
  现在循环到 99 段。
- **virtio-gpu attach_backing 有命令长度上限**：720×1560 需要 1097 个描述符页，16 KiB 命令缓冲只够 1022 个，
  失败后静默退回 ramfb（没配 ramfb 就黑屏）。加到 64 KiB 才吃下。
- **光晕不能逐圈叠**：68 个叠加圆单帧近 1 秒。改成单遍二次衰减 + 有序抖动（BAYER4）。
- **玻璃面板的 16px 竖条纹**：逐列采样壁纸在整数除法下产生条带，改成横向单色 + 只做纵向渐变。
- **字号只取整数倍**：16 位图 ×2 = 32 清晰，17–30px 会糊。所以只用 16 / 24 / 32 三档，
  大钟与秒表用矢量描边数字。
- **no_std 没有 `f32::sqrt`**：玻璃取色用 0..1000 定点 + `paint::isq` 整数开方。

## 与《自研生态设计与实现规范》的差距

规范（15 章、190 余条）是目标态，不是一个版本能补齐的。逐条审计在
[`docs/aster-spec-audit.md`](docs/aster-spec-audit.md)：**当前 ✅ 约 12 条、🟡 约 55 条、其余 ❌**。
本轮按规范补的是：开发者选项独立隐藏入口、运行环境与安全状态如实标注、占位包明确标识、移动数据不再暗示真实蜂窝。
下一轮 P0 是 ASP 包格式 + 真实安装器 + 应用清单与生命周期。

## 能力边界（别当它是 iOS）

- **APK 跑不了真实应用**：容器只实现最小 AOSP 子集（ZIP / DEX 解释器 / Canvas 指令 / onTouch），
  自带 demo APK 能跑，微信、抖音这类依赖完整 framework + JNI + native so 的应用跑不动。
- **WiFi / 流量是驱动层模拟**：热点列表、信号强度、连接状态都是演示数据，没有真实射频。
- **天气是占位**：没有网络源也没有传感器，界面上标了"演示"。
- **没有 UEFI 引导**：见上，ISO 是发行介质不是引导盘。
- **刷真机**：Aster 可以引导树莓派 3/4（`make sdcard`），但本版发行物只含 QEMU 用的 virt 镜像。

## 与桌面版的关系

内核、引导器、`AVP/EX3` 校验、网络栈、文件系统、星语解释器、DEX 解释器全部沿用原项目；
`phone/` 是新增的一层，接管开机之后的显示与输入，不改原桌面路径（`shell.rs` 保持可用）。
桌面版说明见 [`docs/aster-os-desktop.md`](docs/aster-os-desktop.md)。

## 许可证

MIT。基于 [Maxx-EX/aster-os](https://github.com/Maxx-EX/aster-os)。
手机界面与 `phone/` 模块由 **无定工作室（Null Sector）** 完成。