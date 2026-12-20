#!/usr/bin/env python3
"""Aster Phone 电脑端专用刷机 / 解锁工具（CLI + Tk 图形向导）。

集中做三件事，算法与设备侧 `kernel/src/dl.rs`、`kernel/src/asp.rs` 完全一致：

  1. 算码：按本机 EX3 派生 DL 锁解锁码 / 开发者测试激活码；
  2. 校验：镜像 SHA-256 与清单比对；提供 `--key` 时复算 HMAC-MAC 与链绑定；
  3. 刷写：把镜像写入块设备 / SD 卡，可选写入后回读校验。

CLI 示例：
  python3 tools/aster-tool.py codes                         # 读 build/manifest.txt 的 EX3
  python3 tools/aster-tool.py codes --ex3 888F...EE --id 123456
  python3 tools/aster-tool.py verify dist/aster-os-1.3.0.iso
  python3 tools/aster-tool.py verify img --key boot/keys/boot.key
  python3 tools/aster-tool.py list
  sudo python3 tools/aster-tool.py flash --image aster-os-*.img --device /dev/sdX --yes --verify
  python3 tools/aster-tool.py gui
  python3 tools/aster-tool.py selftest

安全策略：不指定 --device 只列盘；CLI 必须显式 --yes 才写盘；GUI 二次确认。
"""
from __future__ import annotations

import argparse
import hashlib
import hmac
import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# 复用仓库内既有的算码与刷写实现，避免两处算法漂移；文件名带连字符，走 importlib
import importlib.util  # noqa: E402


def _load(mod_name: str, file_name: str):
    spec = importlib.util.spec_from_file_location(mod_name, Path(__file__).resolve().parent / file_name)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


aster_dev = _load("aster_dev", "aster-dev.py")
flash_pi = _load("flash_pi", "flash_pi.py")

BOOT_ID = b"ASTER-BOOT-ARM64-V1"
VERSION = "1.3.1"


# ------------------------------ 算码 ------------------------------

def read_manifest_ex3(manifest: Path) -> bytes:
    text = manifest.read_text(encoding="utf-8")
    m = re.search(r"ex3=EX3-([0-9A-Fa-f]{16})-([0-9A-Fa-f]{16})", text)
    if not m:
        raise SystemExit(f"清单 {manifest} 里没有 ex3 行")
    return bytes.fromhex(m.group(1) + m.group(2))


def read_ex3_full() -> bytes | None:
    """链绑定需要完整 32 字节 EX3；清单标签只暴露 16 字节，从 ex3.rs 源码取。"""
    rs = ROOT / "kernel" / "src" / "ex3.rs"
    if not rs.exists():
        return None
    text = rs.read_text(encoding="utf-8")
    m = re.search(r"EX3[^=]*=\s*\[([^\]]*)\]", text)
    if not m:
        return None
    vals = re.findall(r"0x([0-9A-Fa-f]{2})", m.group(1))
    if len(vals) != 32:
        return None
    return bytes(int(v, 16) for v in vals)


def resolve_ex3(ex3_arg: str | None, manifest_arg: str | None) -> bytes:
    if ex3_arg:
        return aster_dev.ex3_bytes(ex3_arg)
    manifest = Path(manifest_arg) if manifest_arg else ROOT / "build" / "manifest.txt"
    if not manifest.exists():
        raise SystemExit(f"找不到清单 {manifest}，可用 --ex3 直接给 32 字节 EX3")
    return read_manifest_ex3(manifest)


def cmd_codes(a: argparse.Namespace) -> int:
    ex3 = resolve_ex3(a.ex3, a.manifest)
    print(f"Aster Phone 刷机工具 {VERSION}")
    print(f"EX3      {ex3.hex().upper()}")
    print(f"DL 解锁码 {aster_dev.unlock_code(ex3)}")
    print(f"用法     在设备 ASECBoot 输入上述 16 位码；或终端 dl unlock <码>")
    if a.id:
        print(f"测试编号  {a.id:06d}")
        print(f"测试激活码 {aster_dev.dev_code(ex3, a.id)}")
        print(f"用法     dev <激活码>")
    return 0


# ------------------------------ 镜像校验 ------------------------------

def parse_manifest(text: str) -> dict[str, str]:
    out: dict[str, str] = {}
    for line in text.splitlines():
        if "=" in line and not line.startswith("#"):
            k, v = line.split("=", 1)
            out[k.strip()] = v.strip()
    return out


def cmd_verify(a: argparse.Namespace) -> int:
    image = Path(a.image)
    if not image.exists():
        raise SystemExit(f"找不到镜像：{image}")
    data = image.read_bytes()
    digest = hashlib.sha256(data).hexdigest()

    print(f"镜像      {image.name}")
    print(f"大小      {len(data):,} bytes")
    print(f"SHA-256   {digest}")

    # 1) 优先对照发行目录里的 SHA256SUMS（ISO / IMG / ELF 都走这里）
    sums_ref = None
    for sums in image.parent.glob("SHA256SUMS*"):
        for line in sums.read_text(encoding="utf-8").splitlines():
            parts = line.split()
            if len(parts) == 2 and Path(parts[1]).name == image.name:
                sums_ref = (parts[0], sums.name)
                break
        if sums_ref:
            break
    if sums_ref:
        ok = digest == sums_ref[0]
        print(f"完整性    {'✅ 与 ' + sums_ref[1] + ' 一致' if ok else '❌ 与 ' + sums_ref[1] + ' 不一致'}")
        return 0 if ok else 1

    # 2) 对照构建清单：尺寸吻合才比 sha256 / HMAC / 链绑定（清单记的是内核载荷）
    manifest_path = Path(a.manifest) if a.manifest else ROOT / "build" / "manifest.txt"
    if not manifest_path.exists():
        print("（既无 SUMS 也无清单文件，仅给出本镜像摘要）")
        return 0
    man = parse_manifest(manifest_path.read_text(encoding="utf-8"))
    msize = int(man.get("size", "0") or "0")
    if msize and msize != len(data):
        print("完整性    与清单尺寸不符（清单记的是内核载荷，本镜像为发行介质/盘），仅列出摘要")
        return 0

    expected = man.get("sha256")
    if expected:
        if digest == expected:
            print("完整性    ✅ SHA-256 与清单一致")
        else:
            print("完整性    ❌ SHA-256 与清单不一致！镜像可能被改动或损坏")
            return 1

    key_path = Path(a.key) if a.key else ROOT / "boot" / "keys" / "boot.key"
    if key_path.exists():
        key = bytes.fromhex(key_path.read_text().strip())
        mac = hmac.new(key, data, hashlib.sha256).digest().hex()
        ok_mac = man.get("mac") == mac
        print(f"HMAC-MAC  {'✅ 一致' if ok_mac else '❌ 不一致'}")
        ex3_full = read_ex3_full()
        if ex3_full is not None:
            chain = hmac.new(key, BOOT_ID + b"|CHAIN|" + ex3_full + bytes.fromhex(mac),
                             hashlib.sha256).digest().hex()
            ok_chain = man.get("chain") == chain
            print(f"链绑定    {'✅ 一致' if ok_chain else '❌ 不一致'}")
            if not (ok_mac and ok_chain):
                return 1
        else:
            print("链绑定    未找到 ex3.rs，跳过链绑定复核（需完整 32 字节 EX3）")
            if not ok_mac:
                return 1
    else:
        print("签名链    未提供 boot.key，跳过 HMAC / 链绑定复核（发布包不带开发密钥）")
    return 0


# ------------------------------ 刷写 ------------------------------

def cmd_list(_a: argparse.Namespace) -> int:
    disks = flash_pi.list_disks()
    if not disks:
        print("没有枚举到磁盘（Linux 装 util-linux；macOS/Windows 需权限）。")
        return 1
    print(f"{'设备':<24}{'容量':>10}  {'类型':<6} 型号/挂载")
    for d in disks:
        kind = "可移动" if d["removable"] else "固定"
        extra = ",".join(d["mounts"]) or d["model"]
        print(f"{d['device']:<24}{flash_pi.human(d['size']):>10}  {kind:<6} {extra}")
    return 0


def cmd_flash(a: argparse.Namespace) -> int:
    image = Path(a.image)
    if not image.exists():
        raise SystemExit(f"找不到镜像：{image}")
    if not a.device:
        print("必须用 --device 指定目标盘；先 list 查看。")
        return 2
    if not a.yes and not a.dry_run:
        print("危险操作：必须加 --yes 才会真正写入。先 list 确认设备。")
        return 2
    if a.dry_run:
        print(f"[dry-run] {image} → {a.device}，回读校验={a.verify}")
        return 0
    ok = flash_pi.write_image(image, a.device, a.verify)
    return 0 if ok else 1


# ------------------------------ 自校验 ------------------------------

def selftest() -> int:
    # RFC 4231 第一条：key=20×0x0b, data="Hi There"
    k = bytes([0x0B] * 20)
    rfc = hmac.new(k, b"Hi There", hashlib.sha256).hexdigest()
    assert rfc == "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7", rfc

    # 已知 EX3 → 解锁码（与设备侧 dl.rs 同算法）
    ex3 = bytes.fromhex("888F3A04AB846611DDDA2A4F44917AEE")
    code = aster_dev.unlock_code(ex3)
    assert code == "0D7652D171FDE234", code
    print("✅ 自校验通过：RFC HMAC 向量一致；已知 EX3 解锁码一致")
    return 0


# ------------------------------ 图形向导 ------------------------------

def gui() -> int:
    import tkinter as tk
    from tkinter import filedialog, messagebox, ttk

    root = tk.Tk()
    root.title(f"Aster Phone 刷机工具 {VERSION}")
    root.geometry("760x600")
    root.configure(bg="#101318")
    style = ttk.Style()
    try:
        style.theme_use("clam")
    except tk.TclError:
        pass
    style.configure("TLabel", background="#101318", foreground="#dce3ea")
    style.configure("TButton", background="#243a5e", foreground="#ffffff", padding=8)
    style.configure("TNotebook", background="#101318")

    log = tk.Text(root, height=18, bg="#0b0e12", fg="#b8c2cc", relief="flat",
                  font=("Monospace", 9))
    log.pack(fill="both", expand=True, padx=14, pady=(12, 14))

    def say(msg: str) -> None:
        log.insert("end", msg + "\n")
        log.see("end")
        root.update_idletasks()

    nb = ttk.Notebook(root)
    nb.pack(fill="x", padx=14, pady=(0, 8))

    # ---- 页 1：解锁码 ----
    t1 = tk.Frame(nb, bg="#101318")
    nb.add(t1, text="解锁码")
    ex3_var = tk.StringVar()
    id_var = tk.StringVar()
    tk.Label(t1, text="EX3（64 hex，留空读清单）：").grid(row=0, column=0, padx=10, pady=10, sticky="w")
    tk.Entry(t1, textvariable=ex3_var, width=48).grid(row=0, column=1, padx=10)
    tk.Label(t1, text="测试编号（可选）：").grid(row=1, column=0, padx=10, pady=10, sticky="w")
    tk.Entry(t1, textvariable=id_var, width=16).grid(row=1, column=1, sticky="w")

    def do_codes() -> None:
        try:
            ex3 = resolve_ex3(ex3_var.get().strip() or None, None)
            say(f"EX3       {ex3.hex().upper()}")
            say(f"DL 解锁码 {aster_dev.unlock_code(ex3)}")
            if id_var.get().strip():
                n = int(id_var.get())
                say(f"测试激活码 {aster_dev.dev_code(ex3, n)}")
        except Exception as e:  # noqa: BLE001
            say(f"出错：{e}")

    tk.Button(t1, text="派生解锁码", command=do_codes).grid(row=2, column=1, padx=10, pady=10, sticky="w")

    # ---- 页 2：校验镜像 ----
    t2 = tk.Frame(nb, bg="#101318")
    nb.add(t2, text="校验镜像")
    img_var = tk.StringVar()
    key_var = tk.StringVar()

    def pick_img() -> None:
        p = filedialog.askopenfilename(title="选择镜像", filetypes=[("镜像", "*.iso *.img *.elf"), ("所有文件", "*.*")])
        if p:
            img_var.set(p)

    tk.Button(t2, text="选择镜像", command=pick_img).grid(row=0, column=0, padx=10, pady=10)
    tk.Entry(t2, textvariable=img_var, width=56).grid(row=0, column=1, padx=10)
    tk.Label(t2, text="boot.key（可选，验 HMAC/链）：").grid(row=1, column=0, padx=10, pady=10, sticky="w")
    tk.Entry(t2, textvariable=key_var, width=56).grid(row=1, column=1, padx=10)

    def do_verify() -> None:
        if not img_var.get().strip():
            messagebox.showerror("缺少镜像", "请先选择要校验的镜像。")
            return
        ns = argparse.Namespace(image=img_var.get().strip(), manifest=None,
                               key=key_var.get().strip() or None)
        try:
            rc = cmd_verify(ns)
            say("校验通过" if rc == 0 else "校验未通过")
        except SystemExit as e:
            say(str(e))

    tk.Button(t2, text="开始校验", command=do_verify).grid(row=2, column=1, padx=10, pady=10, sticky="w")

    # ---- 页 3：刷写 ----
    t3 = tk.Frame(nb, bg="#101318")
    nb.add(t3, text="刷写")
    fimg_var = tk.StringVar()
    fdev_var = tk.StringVar()
    verify_var = tk.BooleanVar(value=True)

    def pick_fimg() -> None:
        p = filedialog.askopenfilename(title="选择镜像", filetypes=[("镜像", "*.img *.iso"), ("所有文件", "*.*")])
        if p:
            fimg_var.set(p)

    def refresh_dev() -> None:
        disks = flash_pi.list_disks()
        fdev_box["values"] = [f"{d['device']}  {flash_pi.human(d['size'])}  {d['model']}" for d in disks]
        if disks:
            fdev_box.current(0)
        say(f"发现 {len(disks)} 块磁盘；请仔细确认设备名。")

    tk.Button(t3, text="选择镜像", command=pick_fimg).grid(row=0, column=0, padx=10, pady=10)
    tk.Entry(t3, textvariable=fimg_var, width=56).grid(row=0, column=1, padx=10)
    tk.Label(t3, text="目标盘").grid(row=1, column=0, padx=10, pady=10)
    fdev_box = ttk.Combobox(t3, textvariable=fdev_var, width=54)
    fdev_box.grid(row=1, column=1, padx=10)
    tk.Button(t3, text="刷新磁盘", command=refresh_dev).grid(row=1, column=2, padx=6)
    tk.Checkbutton(t3, text="写入后回读校验（推荐）", variable=verify_var,
                   bg="#101318", fg="#dce3ea", selectcolor="#1b1f26",
                   activebackground="#101318").grid(row=2, column=1, sticky="w")

    def do_flash() -> None:
        image = fimg_var.get().strip()
        dev = fdev_var.get().split("  ")[0].strip()
        if not image or not Path(image).exists():
            messagebox.showerror("缺少镜像", "请先选择有效的镜像。")
            return
        if not dev:
            messagebox.showerror("缺少设备", "请选择目标盘。")
            return
        if not messagebox.askyesno("最后确认", f"将覆盖 {dev} 上的全部数据！\n\n镜像：{image}\n\n确定继续？"):
            return
        ok = flash_pi.write_image(Path(image), dev, verify_var.get(), log=say)
        say("刷写完成" if ok else "刷写失败，看日志")

    tk.Button(t3, text="开始刷写", command=do_flash, bg="#2f6fed", fg="white",
              font=("Sans", 12, "bold")).grid(row=3, column=1, padx=10, pady=12, sticky="w")

    refresh_dev()
    root.mainloop()
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="Aster Phone 电脑端刷机 / 解锁工具")
    ap.add_argument("--version", action="version", version=f"Aster Tool {VERSION}")
    sub = ap.add_subparsers(dest="cmd", required=True)

    p = sub.add_parser("codes", help="派生 DL 解锁码 / 测试激活码")
    p.add_argument("--ex3", help="32 字节 EX3（64 hex）；不给读清单")
    p.add_argument("--manifest", help="清单 manifest.txt 路径")
    p.add_argument("--id", type=int, help="测试模式 6 位编号")
    p.set_defaults(func=cmd_codes)

    p = sub.add_parser("verify", help="校验镜像摘要与签名链")
    p.add_argument("image")
    p.add_argument("--manifest", help="清单 manifest.txt 路径")
    p.add_argument("--key", help="boot.key 路径（可选，验 HMAC/链）")
    p.set_defaults(func=cmd_verify)

    p = sub.add_parser("list", help="列出可用磁盘")
    p.set_defaults(func=cmd_list)

    p = sub.add_parser("flash", help="把镜像写入目标盘")
    p.add_argument("--image", required=True)
    p.add_argument("--device", required=True)
    p.add_argument("--yes", action="store_true", help="CLI 真正写入（必须显式确认）")
    p.add_argument("--verify", action="store_true", help="写入后回读比较")
    p.add_argument("--dry-run", action="store_true", help="只检查参数，不写盘")
    p.set_defaults(func=cmd_flash)

    p = sub.add_parser("selftest", help="算法一致性自校验")
    p.set_defaults(func=lambda _a: selftest())

    p = sub.add_parser("gui", help="打开图形向导")
    p.set_defaults(func=lambda _a: gui())

    args = ap.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
