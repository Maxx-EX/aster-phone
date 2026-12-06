#!/usr/bin/env sh
# Aster Phone 1.1.1 · 从 IMG（AsterFS 数据盘）启动
# 用法：
#   sh start-img.sh                  # 本机桌面/服务器：VNC 5901
#   PORT=5902 sh start-img.sh        # 换端口
#   NOVNC=1 sh start-img.sh          # 只用串口，不开 VNC（服务器无图形调试）
# 前置：qemu-system-aarch64（Termux: pkg install qemu-system-aarch64-headless）
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
PORT=${PORT:-5901}
MEM=${MEM:-512M}
SMP=${SMP:-1}
LOG=${LOG:-$HERE/aster-img.log}
# 自动挑最新的盘与盘引导器，避免版本对不上导致 L2/L3 FAIL
IMG=${IMG:-$(ls -1 "$HERE"/aster-os-*-virt.img 2>/dev/null | sort -V | tail -1)}
ELF=${ELF:-$(ls -1 "$HERE"/aster-boot-disk-*.elf 2>/dev/null | sort -V | tail -1)}

[ -f "$IMG" ] || { echo "缺少数据盘：$IMG"; exit 1; }
[ -f "$ELF" ] || { echo "缺少盘引导器：$ELF"; exit 1; }
command -v qemu-system-aarch64 >/dev/null 2>&1 || {
  echo "缺少 qemu-system-aarch64。Termux: pkg install qemu-system-aarch64-headless"; exit 1; }

echo "数据盘 : $IMG ($(wc -c <"$IMG") bytes)"
echo "引导器 : $ELF"
echo "串口   : $LOG"
echo "显示   : vnc://127.0.0.1:$PORT   （手机 VNC 客户端连 127.0.0.1:${PORT}）"
echo

exec qemu-system-aarch64 \
  -M virt -cpu cortex-a72 -m "$MEM" -smp "$SMP" \
  -accel tcg,thread=multi \
  -global virtio-mmio.force-legacy=false \
  -device virtio-gpu-device \
  -device virtio-keyboard-device \
  -device virtio-tablet-device \
  -display none \
  -vnc 127.0.0.1:$((PORT - 5900)) \
  -serial file:"$LOG" \
  -drive if=none,file="$IMG",format=raw,id=d0,file.locking=off,cache=writethrough \
  -device virtio-blk-device,drive=d0 \
  -kernel "$ELF"
