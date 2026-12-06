"""Aster Phone 的 QEMU 控制台（QMP）

QEMU 6.2 的 HMP 没有 input-send-event，必须走 QMP 才能注入触摸/按键，
所以这里统一用 -qmp unix 通道：截图、点击、拖动、按键都通过 JSON 命令。
"""
import socket
import time
import os
import subprocess
import json


class Qemu:
    def __init__(self, kernel, args_extra=None, mem="512M", gpu=True, tab=True,
                 kbd=True, nographic=False, serial="/tmp/aster.log"):
        self.sock_path = "/tmp/aster-qmp-%d.sock" % os.getpid()
        try:
            os.unlink(self.sock_path)
        except FileNotFoundError:
            pass
        cmd = ["qemu-system-aarch64", "-M", "virt", "-cpu", "cortex-a72", "-m", mem, "-smp", "1",
               "-accel", "tcg,thread=multi", "-global", "virtio-mmio.force-legacy=false",
               "-qmp", "unix:%s,server,nowait" % self.sock_path,
               "-serial", "file:" + serial]
        cmd += ["-display", "none"]
        if gpu:
            cmd += ["-device", "virtio-gpu-device"]
        if kbd:
            cmd += ["-device", "virtio-keyboard-device"]
        if tab:
            cmd += ["-device", "virtio-tablet-device"]
        if args_extra:
            cmd += args_extra
        cmd += ["-kernel", kernel]
        self.cmd = cmd
        self.p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)
        self.s = None
        self.buf = b""
        for _ in range(120):
            if os.path.exists(self.sock_path):
                try:
                    self.s = socket.socket(socket.AF_UNIX)
                    self.s.connect(self.sock_path)
                    self.s.settimeout(10)
                    break
                except Exception:
                    self.s = None
            time.sleep(0.1)
        self._read()
        self.execute("qmp_capabilities")

    def _read(self, timeout=10):
        self.s.settimeout(timeout)
        while b"\n" not in self.buf:
            try:
                d = self.s.recv(1 << 20)
            except socket.timeout:
                return None
            if not d:
                return None
            self.buf += d
        line, self.buf = self.buf.split(b"\n", 1)
        try:
            return json.loads(line)
        except Exception:
            return None

    def execute(self, name, args=None):
        req = {"execute": name}
        if args is not None:
            req["arguments"] = args
        self.s.sendall((json.dumps(req) + "\n").encode())
        deadline = time.time() + 20
        while time.time() < deadline:
            msg = self._read(max(0.2, deadline - time.time()))
            if msg is None:
                continue
            if "event" in msg:
                continue
            if "return" in msg or "error" in msg:
                return msg
        return {"error": {"desc": "timeout"}}

    def shot(self, path):
        try:
            os.unlink(path)
        except FileNotFoundError:
            pass
        self.execute("screendump", {"filename": path})
        for _ in range(60):
            if os.path.exists(path) and os.path.getsize(path) > 1000:
                return path
            time.sleep(0.05)
        return None

    def _abs(self, x, y, nx, ny):
        ax = int(x * 32767 / max(1, nx - 1))
        ay = int(y * 32767 / max(1, ny - 1))
        self.execute("input-send-event", {"events": [
            {"type": "abs", "data": {"axis": "x", "value": ax}},
            {"type": "abs", "data": {"axis": "y", "value": ay}},
        ]})

    def _btn(self, down):
        self.execute("input-send-event", {"events": [
            {"type": "btn", "data": {"down": bool(down), "button": "left"}},
        ]})

    def touch(self, x, y, nx=720, ny=1560, down=True):
        self._abs(x, y, nx, ny)
        self._btn(down)

    def tap(self, x, y, nx=720, ny=1560, h=0.07):
        self._abs(x, y, nx, ny)
        self._btn(True)
        time.sleep(h)
        self._abs(x, y, nx, ny)
        self._btn(False)

    def long_press(self, x, y, nx=720, ny=1560, h=0.7):
        self._abs(x, y, nx, ny)
        self._btn(True)
        time.sleep(h)
        self._btn(False)

    def drag(self, x0, y0, x1, y1, nx=720, ny=1560, steps=14, delay=0.03,
             hold=0.05, release=True):
        self._abs(x0, y0, nx, ny)
        self._btn(True)
        time.sleep(hold)
        for i in range(1, steps + 1):
            t = i / steps
            self._abs(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, nx, ny)
            time.sleep(delay)
        if release:
            time.sleep(0.06)
            self._btn(False)

    def swipe_up(self, y0=1400, y1=700, x=360, steps=14, delay=0.03):
        self.drag(x, y0, x, y1, steps=steps, delay=delay)

    _KEYMAP = {
        " ": "spc", ".": "dot", ",": "comma", "-": "minus", "/": "slash",
        "=": "equal", ";": "semicolon", "'": "apostrophe", "(": "shift-9",
        ")": "shift-0", ":": "shift-semicolon", "?": "shift-slash",
        "_": "shift-minus", "+": "shift-equal", "!": "shift-1", "*": "shift-8",
    }

    def key(self, k, hold=0.03):
        self.execute("send-key", {"keys": [{"type": "qcode", "data": k}]})
        time.sleep(hold)

    def text(self, s):
        for ch in s:
            if ch.isalpha() and ch.islower():
                self.key(ch)
            elif ch.isalpha():
                self.key("shift-" + ch.lower())
            elif ch.isdigit():
                self.key(ch)
            elif ch in self._KEYMAP:
                self.key(self._KEYMAP[ch])
            elif ch == "\n":
                self.key("ret")
            time.sleep(0.02)

    def close(self):
        try:
            self.execute("quit")
        except Exception:
            pass
        time.sleep(0.2)
        try:
            self.p.terminate()
        except Exception:
            pass
