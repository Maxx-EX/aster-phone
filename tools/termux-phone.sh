#!/usr/bin/env sh
# Aster Phone · Termux 一键启动（VNC 显示）
#
#   sh termux-phone.sh [内核ELF]
#   PORT=5902 sh termux-phone.sh                        # 换端口
#   sh termux-phone.sh --disk aster-os-1.1.1-virt.img    # 从数据盘启动（引导器读盘 + 验签）
#
# 依赖：pkg install qemu-system-aarch64-headless   （已装 full 版也能用，脚本会优先复用）
# 显示：手机装任意 VNC 客户端，连 127.0.0.1:5901（本机回环，不需要局域网）
#
# 两个最常见的坑（踩过就别再踩）：
#   1. 不要用 -device virtio-gpu-pci：Aster 驱动的是 virtio-mmio，必须 -device virtio-gpu-device
#   2. 不要 -cdrom 挂 ISO：Aster 是裸机加载，ISO 是发行介质不是引导盘，要 -kernel 传 ELF
set -e

HERE=$(cd "$(dirname "$0")" && pwd)
PORT=${PORT:-5901}
MEM=${MEM:-512M}
LOG=${LOG:-$HERE/aster-termux.log}
MODE=kernel
DISK=""

if [ "$1" = "--disk" ]; then
    MODE=disk
    DISK=${2:-$HERE/aster-os-1.1.1-virt.img}
    KERNEL=${3:-$HERE/aster-boot-disk-1.1.1.elf}
else
    KERNEL=${1:-$HERE/aster-boot-1.1.1.elf}
fi

# 1) 选 QEMU：已有 full 就复用，不硬装互斥变体
QEMU=""
for c in qemu-system-aarch64 qemu-system-aarch64-headless; do
    if command -v "$c" >/dev/null 2>&1; then QEMU=$c; break; fi
done
if [ -z "$QEMU" ]; then
    echo "找不到 qemu-system-aarch64。先装："
    echo "  pkg install qemu-system-aarch64-headless"
    exit 1
fi

# 2) 必需文件检查：缺什么直接说，别让 QEMU 静默黑屏
need() {
    [ -f "$1" ] || {
        echo "缺少文件：$1"
        echo "$2"
        exit 1
    }
}
need "$KERNEL" "从 Release 下载 aster-boot-1.1.1.elf（盘引导用 aster-boot-disk-1.1.1.elf）放到本目录"
if [ "$MODE" = disk ]; then
    need "$DISK" "从 Release 下载 aster-os-1.1.1-virt.img 放到本目录"
fi

VNC_DISPLAY=$((PORT - 5900))

echo "QEMU   : $QEMU"
echo "内核   : $KERNEL"
if [ "$MODE" = disk ]; then echo "数据盘 : $DISK"; fi
echo "串口   : $LOG"
echo "VNC    : 127.0.0.1:${PORT}   （用 VNC 客户端连这个地址）"
echo

if [ "$MODE" = disk ]; then
    # 盘引导版：引导器从 AsterFS 读 kernel.0..n，L1/L2/L3 验签通过才跳 EL1
    "$QEMU" -M virt -cpu cortex-a72 -m "$MEM" -smp 1 \
        -accel tcg,thread=multi \
        -global virtio-mmio.force-legacy=false \
        -device virtio-gpu-device \
        -device virtio-keyboard-device -device virtio-tablet-device \
        -display none -vnc "127.0.0.1:${VNC_DISPLAY}" \
        -serial "file:${LOG}" \
        -drive "if=none,file=${DISK},format=raw,id=d0,file.locking=off,cache=writethrough" \
        -device virtio-blk-device,drive=d0 \
        -kernel "$KERNEL" &
else
    "$QEMU" -M virt -cpu cortex-a72 -m "$MEM" -smp 1 \
        -accel tcg,thread=multi \
        -global virtio-mmio.force-legacy=false \
        -device virtio-gpu-device \
        -device virtio-keyboard-device -device virtio-tablet-device \
        -display none -vnc "127.0.0.1:${VNC_DISPLAY}" \
        -serial "file:${LOG}" \
        -kernel "$KERNEL" &
fi

PID=$!
trap 'kill $PID 2>/dev/null || true' INT TERM EXIT
echo "已启动（PID $PID）。首次进锁屏约 15 秒，Ctrl-C 退出。"
wait $PID