#!/usr/bin/env python3
"""按剧本操作 Aster Phone 并截帧，生成演示视频（720×1560 竖屏）。

用法：
    python3 tools/phone-demo.py build/aster-boot.elf /tmp/phone-frames 6
    ffmpeg -framerate 6 -i /tmp/phone-frames/%04d.png -c:v libx264 -pix_fmt yuv420p \
           -crf 22 -vf scale=540:1170:flags=lanczos docs/aster-phone-demo.mp4

要点：QEMU 的 screendump 会抢 vCPU，截帧和注入触摸同时进行时手势容易丢。
所以每个动作后先静默 0.5 秒让内核处理完，再开始截帧（act()）。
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
FPS = float(sys.argv[3]) if len(sys.argv) > 3 else 6.0

os.makedirs(OUT, exist_ok=True)
for f in os.listdir(OUT):
    os.unlink(os.path.join(OUT, f))

n = 0
q = qmp.Qemu(KERNEL)
t_start = time.time()


def cap(seconds):
    """按目标帧率实时截帧（截屏比帧间隔快时主动限速）"""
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


def act(fn, settle=0.55, dwell=1.9):
    """先做动作，让内核安静地把触摸处理完，再开始截帧"""
    fn()
    time.sleep(settle)
    cap(dwell)


def back():
    q.tap(40, 40)


def _ahash(path):
    from PIL import Image
    im = Image.open(path).convert("L").resize((16, 16))
    px = list(im.getdata())
    avg = sum(px) / len(px)
    return [1 if v > avg else 0 for v in px]


def _ref(name):
    here = os.path.dirname(os.path.abspath(__file__))
    p = os.path.join(here, "..", "docs", "shots", name)
    return _ahash(p) if os.path.exists(p) else None


def ensure_home(tries=3):
    """确认真在桌面：没到就再滑一次（首次上滑常被锁屏入场动画吃掉）"""
    ref = _ref("02-home.jpg")
    for _ in range(tries):
        if ref is not None:
            q.shot("/tmp/_home_probe.png")
            h = _ahash("/tmp/_home_probe.png")
            if sum(a == b for a, b in zip(h, ref)) >= 228:
                return True
        q.swipe_up()
        time.sleep(1.0)
    return False


try:
    cap(11.0)                                  # 星芒开机（AVP 校验逐行打印）+ 锁屏入场
    act(q.swipe_up, 0.7, 2.0)                  # 上滑解锁 → 桌面
    ensure_home()
    cap(1.8)
    act(lambda: q.drag(360, 60, 360, 940, steps=18, delay=0.02), 0.6, 1.8)   # 控制中心
    act(lambda: q.tap(300, 546), 0.5, 1.0)     # 亮度滑杆
    act(lambda: q.tap(190, 300), 0.5, 1.1)     # 移动数据开关
    act(lambda: q.drag(360, 940, 360, 150, steps=18, delay=0.02), 0.6, 1.6)  # 收起
    act(lambda: q.long_press(630, 386, h=0.34), 0.8, 2.4)  # 长按设置：按压 → 0.9 → 回弹
    act(lambda: q.tap(270, 790), 0.7, 2.0)     # 网络
    act(back, 0.7, 1.6)
    act(lambda: q.tap(450, 790), 0.7, 2.0)     # 权限矩阵
    act(back, 0.7, 1.6)
    act(lambda: q.tap(90, 790), 0.7, 1.8)      # 商店
    act(lambda: q.tap(560, 172), 0.6, 2.0)     # 安卓包页签
    act(back, 0.7, 1.6)
    act(lambda: q.tap(630, 588), 0.7, 1.8)     # 安卓容器
    act(lambda: q.tap(190, 600), 0.9, 2.6)     # 启动 APK
    act(back, 0.7, 1.6)
    act(lambda: q.tap(450, 386), 0.6, 1.6)     # 计算器
    for pos in [(180, 1020), (300, 780), (180, 900)]:
        act(lambda p=pos: q.tap(*p), 0.35, 0.45)
    cap(1.6)
    act(back, 0.7, 1.6)
    act(lambda: (q.text("ex3"), q.key("ret")), 0.9, 2.4)   # 终端
    act(back, 0.7, 1.6)
    act(lambda: q.tap(270, 386), 0.7, 2.6)     # 日历：今日卡
    act(back, 0.7, 1.6)
    act(lambda: q.drag(360, 60, 360, 880, steps=18, delay=0.02), 0.6, 2.8)   # 收尾：控制中心
finally:
    q.close()

print("frames=%d  wall=%.1fs  ~%.1fs @ %g fps" % (n, time.time() - t_start, n / FPS, FPS))
