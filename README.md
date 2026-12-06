# Aster Phone · 星芒手机系统

把 [Aster OS](https://github.com/Maxx-EX/aster-os) 从 1024×768 的桌面改造成一台**竖屏、可触摸的手机系统**：
720×1560（19.5:9）真实帧缓冲、完整开机流程、锁屏上滑解锁、3×4 桌面网格与 Dock、下拉通知中心、
应用打开/返回的转场动画，以及 12 个内置应用。全部运行在自研引导器 + Rust 内核之上，
没有 Linux、没有 Android、没有 GPU 加速库——每一个像素都是内核里的整数光栅代码画出来的。

![home](docs/shots/03-home.jpg)

## 演示

约 30 秒实录：引导器 → 星芒开机动画 → 锁屏 → 上滑解锁 → 桌面 → 计算器 `12*3=36` → 终端 → 下拉通知中心 → 触控画板。
全程由 QMP 注入真实触摸事件驱动，无剪辑、无加速。

[`docs/aster-phone-demo.mp4`](docs/aster-phone-demo.mp4)（357 帧 / 12fps / 540×1170）

## 它可以做什么

- **开机**：`ASTER-BOOT` 引导 → AVP 镜像 SHA-256 校验 / EX3 签名链校验 → 内核接管 → 2.4s 星芒开机动画（逐行打印校验结果）→ 锁屏。
- **锁屏**：矢量数字大时钟、日期、通知卡、系统状态条（内核 / 显示 / 签名）、上滑解锁、手电与相机圆钮、底部手势条。
- **桌面**：顶部状态栏（时间 / WiFi / 电量）、矢量时钟 + 日期、3×4 应用网格、底部毛玻璃 Dock。
- **手势**：锁屏上滑解锁；顶部下拉出通知中心（可拖拽高度）；应用页左边缘右滑返回；点击/长按的按压反馈。
- **通知中心**：快捷开关（WiFi / 触控调试 / 勿扰 / 壁纸 / 重启 / 锁屏）、通知卡、拖拽跟手。
- **12 个应用**：时钟（真实表针）、日历（蔡勒公式月历）、计算器（递归下降求值，支持括号与负号）、
  设置（分组列表 + 开关）、终端（`help/ver/date/ip/tasks/ex3/uptime/wall/clear/echo/reboot` + 软键盘）、
  任务（调度器统计）、文件、关于、星语（代码高亮浏览器）、触控（轨迹画板）、动画（星芒重播）、锁屏。

| 锁屏 | 通知中心 | 终端 |
|---|---|---|
| ![lock](docs/shots/02-lock.jpg) | ![shade](docs/shots/15-shade.jpg) | ![term](docs/shots/08-terminal.jpg) |

| 计算器 | 设置 | 时钟 |
|---|---|---|
| ![calc](docs/shots/06-calc.jpg) | ![settings](docs/shots/07-settings.jpg) | ![clock](docs/shots/04-clock.jpg) |

全部 15 张截图在 [`docs/shots/`](docs/shots)，都是从 QEMU 里 `screendump` 出来的原始画面（720×1560），
没有后期合成。

## 怎么跑

依赖：`qemu-system-aarch64`、`aarch64-linux-gnu-gcc`、`rustc` + `aarch64-unknown-none` target。

```bash
rustup target add aarch64-unknown-none
make image                 # 产出 build/aster-boot.elf（内核 + ASTER-BOOT 引导 ELF）
```

启动（竖屏 720×1560、virtio-gpu、virtio-tablet 绝对坐标触摸）：

```bash
qemu-system-aarch64 -M virt -cpu cortex-a72 -m 512M -smp 1 \
  -accel tcg,thread=multi -global virtio-mmio.force-legacy=false \
  -device virtio-gpu-device -device virtio-keyboard-device -device virtio-tablet-device \
  -display none -kernel build/aster-boot.elf
```

用 VNC 看画面就加 `-vnc :0`，本仓库的脚本用 QMP 注入触摸（QEMU 6.2 的 HMP 没有 `input-send-event`，
必须走 QMP）：`python3 tools/phone-qmp.py` 里封装了 `shot / tap / drag / key`。

想直接看效果，`tools/phone-demo.py` 会依次截图开机、锁屏、桌面切换与各应用页。

## 结构

```
kernel/src/phone/
  mod.rs      状态机（开机 / 锁屏 / 桌面 / 应用）、手势、主循环、转场动画
  paint.rs    整数光栅层：圆角矩形、渐变、光晕、抗锯齿线、矢量数字、星芒
  theme.rs    配色、壁纸、星空
  icons.rs    20 种矢量图标 + 图标配色
  ui.rs       锁屏 / 桌面 / 状态栏 / 通知中心 / 提示条
  apps.rs     12 个内置应用
  kbd.rs      终端软键盘（矢量 ⇧ / ⌫ / ⏎）
kernel/src/fb.rs          帧缓冲改成 720×1560
kernel/src/virtio_gpu.rs  命令缓冲 16 KiB → 64 KiB（720×1560 双缓冲需要的 attach 页数超出旧上限）
kernel/src/main.rs        开机后交给 phone::start()
```

### 为什么是 720×1560

TCG 模拟下实测：全屏清屏 27ms、竖向渐变 15ms/帧、8 个渐变图标 47ms、整帧 present ≈ 12ms。
1080×2340 会让整帧重绘掉到 100ms 以上，所以定在 720×1560：设计坐标 = 像素坐标（1:1），
重绘稳定在 15–40ms，交互跟手。

### 几个踩过的坑

- **virtio-gpu 的 attach_backing 有命令长度上限**：旧缓冲 16 KiB 只够 1022 个描述符页，720×1560 需要 1097 页，
  失败后静默退回 ramfb（没有 ramfb 就没有画面）。把命令缓冲加到 64 KiB 才吃下。
- **定点距离单位**：线段最初把 Q8 定点的半宽和像素距离混用，导致所有线条覆盖半径 256px，
  图标和星芒全变成大色块。现在线段是沿轴线 1px 步进盖圆刷子，既正确又快。
- **光晕不能逐圈叠**：早期用 68 个叠加圆，单帧近 1 秒，开机动画直接卡死。改成单遍二次衰减 + 有序抖动。
- **字号只取整数倍**：16px 位图字放大 2× = 32px 清晰，17–30px 会糊。所以正文/标题只用 16/32，
  大时钟改成矢量描边数字（`paint::digit`）。
- **触摸走绝对坐标**：`EV_ABS` 把 0..32767 映射到当前帧缓冲尺寸，改分辨率不用改驱动。

## 与桌面版的关系

内核、引导器、`AVP/EX3` 校验、网络、文件系统、星语解释器全部沿用原项目；
`phone/` 是新增的一层，接管开机之后的显示与输入，不修改原有桌面代码路径（原 `shell.rs` 保持可用）。
桌面版说明见 [`docs/aster-os-desktop.md`](docs/aster-os-desktop.md)。

## 许可证

MIT。基于 [Maxx-EX/aster-os](https://github.com/Maxx-EX/aster-os)。
手机界面与 `phone/` 模块由 **无定工作室（Null Sector）** 完成。