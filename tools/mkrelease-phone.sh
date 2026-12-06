#!/bin/sh
# 打包 Aster Phone 发行物：ISO（发行介质）+ IMG（AsterFS 数据盘）
# 用法： sh tools/mkrelease-phone.sh [版本]
set -e
cd "$(dirname "$0")/.."
VER=${1:-1.1.0}
B=build
mkdir -p dist
STAGE=dist/aster-os-$VER.iso.d
rm -rf "$STAGE"
mkdir -p "$STAGE/boot" "$STAGE/disk" "$STAGE/tools" "$STAGE/shots"

cp -f "$B/aster-boot.elf"      "$STAGE/boot/aster-boot.elf"
cp -f "$B/aster-boot-disk.elf" "$STAGE/boot/aster-boot-disk.elf" 2>/dev/null || true
cp -f "$B/aster.img"           "$STAGE/disk/aster-data.img"
cp -f tools/flash_pi.py "$STAGE/tools/" 2>/dev/null || true
cp -f docs/shots/*.jpg "$STAGE/shots/" 2>/dev/null || true

cat > "$STAGE/run-qemu.sh" <<'RUN'
#!/bin/sh
# 一键启动：ARM64 裸机内核，QEMU virt 虚拟机。需要宿主机装 qemu-system-aarch64。
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
exec qemu-system-aarch64 -M virt -cpu cortex-a72 -m 512M -smp 1 \
  -accel tcg,thread=multi -global virtio-mmio.force-legacy=false \
  -device virtio-gpu-device -device virtio-keyboard-device -device virtio-tablet-device \
  -netdev user,id=n0 -device virtio-net-device,netdev=n0 \
  -drive if=none,file="$HERE/disk/aster-data.img",format=raw,id=d0,file.locking=off,cache=writethrough \
  -device virtio-blk-device,drive=d0 \
  -kernel "$HERE/boot/aster-boot.elf" "$@"
RUN
chmod +x "$STAGE/run-qemu.sh"

cat > "$STAGE/README.txt" <<TXT
Aster Phone ${VER} —— ARM64 原创移动系统（无 Linux / 无 BSD 代码）
署名：无定工作室（Null Sector）· programmingscience@foxmail.com

【这个 ISO 是什么】
不是 UEFI/GRUB 引导盘。Aster 目前是裸机加载：内核由自带引导器
（AVP/EX3 三级校验）载入，所以 ISO 是"发行介质 + 一键启动脚本"。

【最快跑起来】
  # Linux（装好 qemu-system-aarch64 后）
  ./run-qemu.sh
  # macOS
  ./run-qemu.sh -display cocoa

窗口出现锁屏 → 上滑解锁 → 桌面。首次启动约 15 秒（TCG 软件模拟）。

【目录】
  boot/aster-boot.elf       自包含引导器（内嵌内核，-kernel 直接加载）
  boot/aster-boot-disk.elf  磁盘引导器（从 AsterFS 读 kernel.0..n，验签后启动）
  disk/aster-data.img       8 MiB AsterFS 数据盘
  tools/flash_pi.py         树莓派刷写工具（本版未内含 Pi 内核）
  shots/*.jpg               实机截图（QEMU 720x1560）

【从盘启动（引导器读盘、验签、再跳内核）】
  qemu-system-aarch64 -M virt -cpu cortex-a72 -m 512M \\
    -global virtio-mmio.force-legacy=false -device virtio-gpu-device \\
    -device virtio-keyboard-device -device virtio-tablet-device \\
    -drive if=none,file=disk/aster-data.img,format=raw,id=d0,file.locking=off \\
    -device virtio-blk-device,drive=d0 \\
    -kernel boot/aster-boot-disk.elf

【两个常踩的坑】
  - 别用 -device virtio-gpu-pci：Aster 驱动的是 virtio-mmio，要 -device virtio-gpu-device，
    否则内核找不到 GPU，屏幕一直停在 "Guest has not initialized the display"。
  - 别用 -cdrom 指望 ISO 自己引导：Aster 是裸机加载，ISO 是发行介质，要用 -kernel 传 ELF。
  - 盘引导用 -kernel 加载 aster-boot-disk.elf；用 -device loader 会和 DTB 区重叠报错。

【输入】
触摸：鼠标拖拽即拖动；单击即点按。返回：点应用左上角箭头。

【已知边界】
- 分辨率固定 720x1560，帧缓冲软件渲染，无 GPU 加速。
- APK 容器只实现最小 AOSP 子集（DEX 解释 + Canvas 指令 + onTouch），
  能跑自带 demo APK，跑不动真实商业 App。
- WiFi 为驱动层模拟，热点列表/连接状态是演示数据。
- 天气为占位数据（无传感器/网络源），界面上标了"演示"。
TXT

( cd "$STAGE" && find . -type f -exec sha256sum {} + | sort -k2 > SHA256SUMS )
python3 tools/mkiso.py "dist/aster-os-$VER.iso" "$STAGE" ASTERPHONE
cp -f "$B/aster.img" "dist/aster-os-$VER-virt.img"
rm -rf "$STAGE"
ls -lh "dist/aster-os-$VER.iso" "dist/aster-os-$VER-virt.img"
