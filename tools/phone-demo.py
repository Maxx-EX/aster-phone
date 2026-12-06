#!/usr/bin/env python3
"""按剧本操作 Aster Phone 并截帧，用于生成演示视频。

用法：
    python3 tools/phone-demo.py build/aster-boot.elf /tmp/phone-frames 10
之后：
    ffmpeg -framerate 10 -i /tmp/phone-frames/%04d.png -pix_fmt yuv420p aster-phone.mp4
"""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import importlib.util

spec = importlib.util.spec_from_file_location("qmp", os.path.join(os.path.dirname(os.path.abspath(__file__)), "phone-qmp.py"))
qmp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qmp)

KERNEL = sys.argv[1] if len(sys.argv) > 1 else "build/aster-boot.elf"
OUT = sys.argv[2] if len(sys.argv) > 2 else "/tmp/phone-frames"
FPS = float(sys.argv[3]) if len(sys.argv) > 3 else 10.0

os.makedirs(OUT, exist_ok=True)
for f in os.listdir(OUT):
    os.unlink(os.path.join(OUT, f))

n = 0
q = qmp.Qemu(KERNEL)
t_start = time.time()


def cap(seconds):
    """按目标帧率实时截帧（截屏本身比帧间隔快，这里主动限速）"""
    global n
    end = time.time() + seconds
    period = 1.0 / FPS
    while time.time() < end:
        t0 = time.time()
        n += 1
        q.shot(os.path.join(OUT, "%04d.png" % n))
        rest = period - (time.time() - t0)
        if rest > 0:
            time.sleep(rest)


try:
    time.sleep(1.6)                # 等 QEMU 初始化显示器
    cap(5.4)                       # 星芒开机动画
    cap(2.6)                       # 锁屏
    q.swipe_up(); cap(1.0)
    q.swipe_up(); cap(1.8)         # 上滑解锁 → 桌面（补一次，防止首次手势落在开机动画上）
    cap(1.0)
    q.tap(600, 414); cap(1.4)      # 计算器
    for p in [(107, 945), (275, 945), (611, 617), (443, 945), (443, 1109)]:
        q.tap(*p); cap(0.42)       # 12 * 3 = 36
    cap(2.0)
    q.drag(6, 780, 320, 780, steps=8, delay=0.03); cap(1.4)   # 左边缘返回
    q.tap(360, 618); cap(1.5)      # 终端
    q.text("help"); cap(0.8)
    q.key("ret"); cap(2.0)         # 回车执行
    q.drag(6, 780, 320, 780, steps=8, delay=0.03); cap(1.4)   # 返回
    q.drag(360, 40, 360, 720, steps=14, delay=0.03); cap(2.2) # 下拉通知中心
    q.drag(360, 720, 360, 60, steps=12, delay=0.03); cap(1.6) # 收回
    q.tap(360, 1240); cap(0.4)     # 空处轻点，确保通知中心完全收起
    q.tap(120, 1026); cap(1.6)     # 触控画板
    q.drag(180, 380, 540, 620, steps=16, delay=0.03)
    q.drag(540, 620, 240, 900, steps=16, delay=0.03)
    cap(1.8)
finally:
    q.close()

print("frames=%d  wall=%.1fs  ~%.1fs @ %g fps" % (n, time.time() - t_start, n / FPS, FPS))
