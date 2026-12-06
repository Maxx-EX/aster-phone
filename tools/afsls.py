#!/usr/bin/env python3
"""列出 AsterFS 磁盘镜像里的文件（只读，不依赖内核）。

用法：
    python3 tools/afsls.py aster-os-1.1.1-virt.img            # 列根目录
    python3 tools/afsls.py aster-os-1.1.1-virt.img kernel.0    # 导出某个文件到当前目录

布局与 kernel/src/disk.rs、kernel/src/afs.rs 一致：
    扇区 0  磁盘头 ADSK
    扇区 1  分区表 4×64B
    分区    从 LBA 2 起，AFS1 以 4 KiB 为块
"""
import struct
import sys

SEC = 512
BS = 4096
PART_LBA = 2
NDIRECT = 10


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    path = argv[1]
    want = argv[2] if len(argv) > 2 else None
    with open(path, "rb") as f:
        data = f.read()

    if data[0:4] != b"ADSK":
        print("不是 AsterDisk 镜像（扇区 0 没有 ADSK）：%s" % path)
        return 1
    total = struct.unpack_from("<I", data, 12)[0]
    name = data[16:48].split(b"\x00")[0].decode("utf-8", "replace")
    print("磁盘    : %s" % name)
    print("扇区数  : %d（%.1f MiB）" % (total, total * SEC / 1048576))

    # 分区表：4 × 64B
    parts = []
    for i in range(4):
        off = SEC + i * 64
        pname = data[off:off + 16].split(b"\x00")[0].decode("utf-8", "replace")
        start, sectors = struct.unpack_from("<II", data, off + 16)
        if sectors:
            parts.append((pname, start, sectors))
            print("分区 %d  : %-8s LBA %d  %d 扇区（%.1f MiB）"
                  % (i, pname, start, sectors, sectors * SEC / 1048576))
    if not parts:
        print("没有分区")
        return 1

    base = parts[0][1] * SEC
    sb = data[base:base + BS]
    if sb[0:4] != b"AFS1":
        print("分区 0 不是 AsterFS（超级块没有 AFS1）")
        return 1
    blocks, inodes, root = struct.unpack_from("<III", sb, 12)
    inode_table, itb, ibm, bbm, data_start = struct.unpack_from("<IIIII", sb, 24)
    free = struct.unpack_from("<I", sb, 48)[0]
    print("文件系统: AFS1  块 %d × 4 KiB  已用 %d  空闲 %d  inode %d"
          % (blocks, blocks - free, free, inodes))

    def inode(n):
        off = base + (inode_table + n // (BS // 64)) * BS + (n % (BS // 64)) * 64
        mode = struct.unpack_from("<I", data, off)[0]
        size = struct.unpack_from("<I", data, off + 4)[0]
        direct = struct.unpack_from("<%dI" % NDIRECT, data, off + 8)
        return mode, size, direct

    def read_file(n):
        mode, size, direct = inode(n)
        out = bytearray()
        for b in direct:
            if not b or len(out) >= size:
                break
            out += data[base + b * BS: base + (b + 1) * BS]
        return bytes(out[:size])

    # 根目录：块 7 起（DATA_START=7 固定），每项 32B
    root_data = data[base + data_start * BS: base + (data_start + 1) * BS]
    entries = []
    for i in range(0, BS, 32):
        ent = root_data[i:i + 32]
        nm = ent[0:24].split(b"\x00")[0].decode("utf-8", "replace")
        if not nm:
            continue
        ino = struct.unpack_from("<I", ent, 24)[0]
        typ = struct.unpack_from("<I", ent, 28)[0]
        entries.append((nm, ino, typ))

    print("根目录  : %d 项" % len(entries))
    for nm, ino, typ in entries:
        mode, size, _ = inode(ino)
        kind = "dir " if typ == 2 else "file"
        print("  %s  %-16s %8d B  inode %d" % (kind, nm, size, ino))

    if want:
        for nm, ino, typ in entries:
            if nm == want:
                blob = read_file(ino)
                out = nm.replace("/", "_")
                with open(out, "wb") as f:
                    f.write(blob)
                print("\n已导出 %s（%d 字节）" % (out, len(blob)))
                return 0
        print("\n根目录里没有 %s" % want)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))