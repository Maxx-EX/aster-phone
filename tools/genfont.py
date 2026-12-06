#!/usr/bin/env python3
"""把系统字体渲染成内核可用的点阵字模

输出两个文件（都入库，构建时不依赖本机字体）：
- kernel/src/font.rs    终端用：ASCII 8x16（JetBrains Mono）、汉字 16x16（Noto Sans CJK SC Medium）
- kernel/src/font_ui.rs 界面用：ASCII 10x16（Inter）

图标不在这里生成：kernel/src/icons.rs 由 tools/genicons.py 单独负责，
改图标不必重跑整套字形。

重新生成：python3 tools/genfont.py
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ASCII_W, ASCII_H = 8, 16
UI_W, UI_H = 10, 16
CJK_PX = 16
# 大字号：32px 原生渲染，避免 16px 放大两倍后的台阶
UI_W32, UI_H32 = 20, 32
CJK_PX32 = 32
UI_W24, UI_H24 = 16, 24
CJK_PX24 = 24

# DejaVu Sans Mono 的 p/g/y 在 8x16 里降部清楚；JetBrains Mono 的
# 双层 g 会被糊成一个 9，所以默认换掉，仍留作回退。
TERM_FONT = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/home/user/fonts/JetBrainsMono-Regular.ttf",
    "/usr/share/fonts/truetype/jetbrains/JetBrainsMono-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
]
UI_FONT = [
    "/home/user/fonts/Inter.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
]
# 大字号用细一档：标题/大时钟要修长，正文（16px）仍用 Regular 保证可读
CJK_FONT_BIG = [
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Light.ttc", 2),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-DemiLight.ttc", 2),
]
CJK_FONT = [
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 2),
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Medium.ttc", 2),
    ("/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc", 0),
]

CJK_CHARS = list("·×—‖←→、。一三上下不与且东丢两个中串临为主举么之也习了事二于互些交人仅仍从他代令以们件价任份优会传伪但位低住体何余作使供依侧便保信借值偏做停像允充先光免兜入全共关其具兼内再写冲准减几出分切列则创初别到制刷刻削前剩力加务动助勿包化区十升协单占卡印即历原去参又反发取受变口另只可右号各合同名后向否含启命和哈响商喊嗓器回因固图在地场址坐坑块型基塞填壁处备复外多够大太失头套好如始子字存学它安完定实容宽宿寄密察对导射小少就尾局层屏属崩嵌工左己已布希带帧帮常幕平并广序库应底度建开异弃式引张弱强归当录形影往径待很得循必忙快态性总恒恢息恰意成我或户所扁手才打执扫批找把抢报抬拆拒拟拷拼拿持挂指按捕换据掉排接控描握搬搭摆摘播支收改放故效数整文断新方无旦旧时明易星映是显普暂替最有服未本机杀权束条来极构枚果某染柔查标栈栏校样核根格桌检槽模次止正此步死残段母每比毫气求汉没沿法注派流测浏浮消深混清渐渲源滚满演点然照片版物特状独率环现理生用由画界留登白的盖盘目直相看真着知短码硬确碎碰示离种秒积移稀程空穿窗立端符第等答简算管类粒粗系索累繁约级纯纸纹线组细终经绑结绘给络绝统继绪续缓编网置翻者而能自致色节芒若英获落蓝虚行表被装西要覆见观规视览角解触言计认让议记许设访证识诊译试询该语说请读调负责败费赖走起超越足跑跨路跳踩转轮软载辑输辨边达过运返还这进远连述退送选逐通造逻遍道避那部都配释里重量针钥钮钱链锁错键镜长闭问闲间阈队阱防阴阵阶阻限陷隔障零需静非靠面页顶项顺须预频题首驱验高默鼠齐（），：；？–…↑↓≥─│└├●七万专丝严义乎乱亚亡亮什似你例修倍倒候假储儿元克八公六兵决况冷冻击函划刚删判剥剪副办功匹半卓危却卷卸厂压及双叠句台史吃吐吗吸呈告周呼品哨哪唯喂喘四团围国圆圈均坏域堆境增墨声壳夏天央奇媒宁守宏宜客室寸封将尖尝尺尽居展差干年废座弄弹律微心志念怎悬情想感慢懂懒截扇扩扰承抄投抗折抛抹抽拉拍拖拦择拽挑挡挪损探推提插摊摸撕撞操擦攒敏散敲族既日早昨晕景暗暮更月望期末术松板析林架柄树框案档桥植概殊毛水永池汰波洁洋洞活浪海涂淘淡渡温游溃溯滑滤激灰烁热焦父玻璃瓣申电略疑百监省眼瞎瞬矩石砂砍研础磁磨租称稍稳突窄竖笔签箭精素紧紫红绕绿缀缘缩缺老考耗联聚背脆脏脚脱脸至航芯花范莓藏融补裁裂裸觉订讲论词话详误谁谈象贝账贴贵资赶距跟踪身车轨轴轻较辅近适透递途速遇遮采金钟铺锯门闪闸阅附际降除险随隐隙集雨雾露音颗颜饰饱马驻骨魔黄黑齿尚糊")

ROOT = Path(__file__).resolve().parent.parent


def source_cjk():
    chars = set()
    for pat in ("kernel/src/*.rs", "kernel/src/**/*.rs"):
        for f in ROOT.glob(pat):
            if f.name in ("font.rs", "font_ui.rs", "icons.rs"):
                continue
            for ch in f.read_text(encoding="utf-8", errors="ignore"):
                if ord(ch) > 0x7f and ch not in "\n\r\t":
                    chars.add(ch)
    return chars


def pick(cands):
    for c in cands:
        p = c if isinstance(c, str) else c[0]
        if Path(p).exists():
            return c
    raise SystemExit("找不到字体：" + str(cands))


def quantize(img, w, h):
    """灰度图 → 4-bit 点阵，每行 w/2 字节"""
    rows = []
    for yy in range(h):
        ba = bytearray(w // 2)
        for xx in range(w):
            v = img.getpixel((xx, yy))
            q = min(15, (v * 15 + 120) // 255)
            if xx % 2 == 0:
                ba[xx // 2] |= q << 4
            else:
                ba[xx // 2] |= q
        rows.append(bytes(ba))
    return rows


def render(ch, font, w, h, baseline):
    """定宽格子：按墨迹居中，基线对齐"""
    img = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(img)
    bbox = d.textbbox((0, 0), ch, font=font)
    tw = bbox[2] - bbox[0]
    x = (w - tw) // 2 - bbox[0]
    # 统一按基线对齐：以前用 bbox[3]（墨迹底）会按每个字的降部各自上移，
    # 结果 p/g/y 的降部被裁掉，p 看起来像 P、g 像 9。
    y = baseline - font.getmetrics()[0]
    d.text((x, y), ch, fill=255, font=font)
    return quantize(img, w, h)


def render_cjk(ch, font, w, h):
    """汉字：两倍画布按墨迹裁剪再居中"""
    big = Image.new("L", (w * 2, h * 2), 0)
    d = ImageDraw.Draw(big)
    d.text((w // 2, h // 2), ch, font=font, fill=255)
    bbox = big.getbbox()
    if not bbox:
        return [bytes(w // 2) for _ in range(h)]
    crop = big.crop(bbox)
    cw, chh = crop.size
    if cw > w or chh > h:
        sc = min(w / cw, h / chh)
        crop = crop.resize((max(1, int(cw * sc)), max(1, int(chh * sc))), Image.LANCZOS)
        cw, chh = crop.size
    out = Image.new("L", (w, h), 0)
    out.paste(crop, ((w - cw) // 2, (h - chh) // 2))
    return quantize(out, w, h)



def tier_metrics(rows_list, w, pad):
    """从点阵反推 (左偏移, 推进宽度)。

    - 推进 = 墨迹宽 + pad，Inter 本身带侧边距，pad 取 1~2 才不松散；
    - 数字 0-9 强制 tabular：统一推进取最宽者，并把窄字（1）在字框内重新居中，
      否则 176px 时钟跳分钟时整行会左右抖。
    """
    ls, advs = [], []
    for rows in rows_list:
        l, r = ink_lr(rows, w)
        if r < l:
            ls.append(0)
            advs.append(w // 2)
            continue
        ls.append(l)
        advs.append(max(3, r - l + pad))
    dig = list(range(48 - 32, 58 - 32))
    target = max(advs[i] for i in dig)
    for i in dig:
        ink = advs[i] - pad
        ls[i] = max(0, ls[i] - (target - ink) // 2)
        advs[i] = target
    return ls, advs

def ink_lr(rows, w):
    """墨迹左右边界（4bit 点阵，每行 w/2 字节）"""
    l, r = w, -1
    for row in rows:
        for x in range(w):
            b = row[x // 2]
            v = (b >> 4) if x % 2 == 0 else (b & 0x0f)
            if v:
                if x < l:
                    l = x
                if x > r:
                    r = x
    if r < 0:
        return (0, 0)
    return (l, r)



DIGIT_H = 176  # 大数字原生像素高（cap height），调用侧再缩放到需要的高度
DIGIT_CHARS = "0123456789:"


def gen_digits():
    """生成 kernel/src/digits.rs：Inter Light 的 0-9 与冒号，176px 原生点阵。

    以前大时钟是 paint::digit 手绘矢量笔画，'3' 的两段弧在接缝处有凹口、
    '5' 的竖笔和碗形接不顺，放大到 176px 很显眼。改用真字体点阵后，
    形状即 Inter 的形状，只在需要更小的场合做轻微缩小（不吃放大糊）。
    """
    path = "/home/user/fonts/Inter-Light.ttf"
    if not Path(path).exists():
        path = "/home/user/fonts/Inter.ttf"
    # 先量一次 cap height，再把字号标到 DIGIT_H
    probe = ImageFont.truetype(path, 200)
    img = Image.new("L", (400, 400), 0)
    ImageDraw.Draw(img).text((40, 300), "0", font=probe, fill=255, anchor="ls")
    bb = img.getbbox()
    cap = bb[3] - bb[1]
    size = int(round(200 * DIGIT_H / cap))
    font = ImageFont.truetype(path, size)

    out = []
    out.append("// 由 tools/genfont.py 生成，勿手改。")
    out.append("// 大数字：Inter Light，cap height 176px 原生点阵（4bit/像素，行宽补齐偶数）。")
    out.append(f"pub const DG_H: usize = {DIGIT_H};")
    out.append(f"pub const DG_N: usize = {len(DIGIT_CHARS)};")
    out.append("pub static DG_CH: [char; DG_N] = [" + ", ".join(f"'{c}'" for c in DIGIT_CHARS) + "];")

    ws, hs, dxs, dys, advs, offs, blob = [], [], [], [], [], [], []
    nib = 0
    for ch in DIGIT_CHARS:
        canvas = Image.new("L", (420, 360), 0)
        d = ImageDraw.Draw(canvas)
        base = 260
        d.text((40, base), ch, font=font, fill=255, anchor="ls")
        bb = canvas.getbbox()
        crop = canvas.crop(bb)
        w, h = crop.size
        if w % 2:
            pad = Image.new("L", (w + 1, h), 0)
            pad.paste(crop, (0, 0))
            crop, w = pad, w + 1
        rows = quantize(crop, w, h)
        ws.append(w)
        hs.append(h)
        dxs.append(bb[0] - 40)
        dys.append(bb[1] - (base - DIGIT_H))
        advs.append(int(round(font.getlength(ch))))
        offs.append(nib)
        for r in rows:
            for b in r:
                blob.append(b)
            nib += len(r)
    offs.append(nib)

    out.append("pub static DG_W: [u16; DG_N] = [" + ", ".join(str(v) for v in ws) + "];")
    out.append("pub static DG_HH: [u16; DG_N] = [" + ", ".join(str(v) for v in hs) + "];")
    out.append("pub static DG_DX: [i16; DG_N] = [" + ", ".join(str(v) for v in dxs) + "];")
    out.append("pub static DG_DY: [i16; DG_N] = [" + ", ".join(str(v) for v in dys) + "];")
    out.append("pub static DG_ADV: [u16; DG_N] = [" + ", ".join(str(v) for v in advs) + "];")
    out.append("pub static DG_OFF: [u32; DG_N + 1] = [" + ", ".join(str(v) for v in offs) + "];")
    out.append(f"pub static DG_DATA: [u8; {len(blob)}] = [")
    for i in range(0, len(blob), 32):
        out.append("    " + " ".join(f"0x{b:02x}," for b in blob[i:i + 32]))
    out.append("];")
    (ROOT / "kernel/src/digits.rs").write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"[genfont] digits.rs: {len(DIGIT_CHARS)} 字形, {len(blob)} bytes")


def main():
    term_path = pick(TERM_FONT)
    # 13px 时 JetBrains Mono 的双层 g 在 8x16 里糊成一个 9；降到 12px 让
    # g/p/q/y 的下伸环有足够像素，字形才认得出。
    term_font = ImageFont.truetype(term_path, 11)
    baseline = ASCII_H - 3

    ui_path = pick(UI_FONT)
    ui_font = ImageFont.truetype(ui_path, 13)
    ui_ascent = ui_font.getmetrics()[0]

    cjk_path, cjk_idx = pick(CJK_FONT)
    cjk_font = ImageFont.truetype(cjk_path, CJK_PX, index=cjk_idx)
    big_path, big_idx = pick(CJK_FONT_BIG)
    cjk_font32 = ImageFont.truetype(big_path, CJK_PX32, index=big_idx)
    ui_font32 = ImageFont.truetype(ui_path, 26)
    cjk_font24 = ImageFont.truetype(big_path, CJK_PX24, index=big_idx)
    ui_font24 = ImageFont.truetype(ui_path, 20)

    out = []
    out.append("// 由 tools/genfont.py 生成，勿手改。")
    out.append("// ASCII: Inter（13/20/26px，tabular 数字）；汉字: Noto Sans CJK SC（16px Medium / 24-32px Light）。")
    out.append(f"pub const ASCII_W: usize = {ASCII_W};")
    out.append(f"pub const ASCII_H: usize = {ASCII_H};")
    out.append(f"pub const CJK_W: usize = {CJK_PX};")
    out.append(f"pub const CJK_H: usize = {CJK_PX};")
    out.append("pub const ASCII_FIRST: u8 = 32;")
    out.append("pub const ASCII_LAST: u8 = 126;")
    out.append("pub static ASCII: [[u8; 64]; 95] = [")
    for code in range(32, 127):
        ch = chr(code)
        rows = render(ch, term_font, ASCII_W, ASCII_H, baseline)
        flat = " ".join(f"0x{b:02x}," for r in rows for b in r)
        out.append(f"    [{flat}], // '{ch}'" if code != 32 else f"    [{flat}], // space")
    out.append("];")
    cjk = sorted(set(CJK_CHARS) | source_cjk())
    out.append(f"pub static CJK_CHARS: [char; {len(cjk)}] = [")
    out.append("    " + ", ".join(f"'{c}'" for c in cjk))
    out.append("];")
    out.append(f"pub static CJK_BITS: [[u8; 128]; {len(cjk)}] = [")
    for c in cjk:
        rows = render_cjk(c, cjk_font, CJK_PX, CJK_PX)
        flat = [b for r in rows for b in r]
        out.append("    [" + " ".join(f"0x{b:02x}," for b in flat) + f"], // '{c}'")
    out.append("];")
    # 32px 汉字
    out.append(f"pub const CJK_W32: usize = {CJK_PX32};")
    out.append(f"pub const CJK_H32: usize = {CJK_PX32};")
    out.append(f"pub static CJK_BITS32: [[u8; 512]; {len(cjk)}] = [")
    for c in cjk:
        rows = render_cjk(c, cjk_font32, CJK_PX32, CJK_PX32)
        flat = [b for r in rows for b in r]
        out.append("    [" + " ".join(f"0x{b:02x}," for b in flat) + f"], // '{c}'")
    out.append("];")
    # 24px 汉字与 ASCII
    out.append(f"pub const CJK_W24: usize = {CJK_PX24};")
    out.append(f"pub const CJK_H24: usize = {CJK_PX24};")
    out.append(f"pub static CJK_BITS24: [[u8; 288]; {len(cjk)}] = [")
    for c in cjk:
        rows = render_cjk(c, cjk_font24, CJK_PX24, CJK_PX24)
        flat = [b for r in rows for b in r]
        out.append("    [" + " ".join(f"0x{b:02x}," for b in flat) + f"], // '{c}'")
    out.append("];")
    out.append(f"pub const ASCII24_W: usize = {UI_W24};")
    out.append(f"pub const ASCII24_H: usize = {UI_H24};")
    out.append("pub static ASCII24: [[u8; 192]; 95] = [")
    b24 = UI_H24 - 4
    rows24 = []
    for code in range(32, 127):
        ch = chr(code)
        rows = render(ch, ui_font24, UI_W24, UI_H24, b24)
        rows24.append(rows)
        flat = " ".join(f"0x{b:02x}," for r in rows for b in r)
        out.append(f"    [{flat}], // '{ch}'" if code != 32 else f"    [{flat}], // space")
    out.append("];")
    l24, a24 = tier_metrics(rows24, UI_W24, 1)
    # 墨迹度量：左偏移 + 推进宽度，用于比例字宽排版
    out.append("pub static ASCII24_L: [u8; 95] = [" + ", ".join(str(v) for v in l24) + "];")
    out.append("pub static ASCII24_ADV: [u8; 95] = [" + ", ".join(str(v) for v in a24) + "];")
    # 32px ASCII（20x32 格子）
    out.append(f"pub const ASCII32_W: usize = {UI_W32};")
    out.append(f"pub const ASCII32_H: usize = {UI_H32};")
    out.append("pub static ASCII32: [[u8; 320]; 95] = [")
    b32 = UI_H32 - 6
    rows32 = []
    for code in range(32, 127):
        ch = chr(code)
        rows = render(ch, ui_font32, UI_W32, UI_H32, b32)
        rows32.append(rows)
        flat = " ".join(f"0x{b:02x}," for r in rows for b in r)
        out.append(f"    [{flat}], // '{ch}'" if code != 32 else f"    [{flat}], // space")
    out.append("];")
    l32, a32 = tier_metrics(rows32, UI_W32, 1)
    out.append("pub static ASCII32_L: [u8; 95] = [" + ", ".join(str(v) for v in l32) + "];")
    out.append("pub static ASCII32_ADV: [u8; 95] = [" + ", ".join(str(v) for v in a32) + "];")
    (ROOT / "kernel/src/font.rs").write_text("\n".join(out) + "\n", encoding="utf-8")

    ui = []
    ui.append("// 由 tools/genfont.py 生成，勿手改。")
    ui.append("// 界面 ASCII：Inter 13px，10x16 灰度，每字符 80 字节；推进=墨迹宽（Inter 侧边距已在字形里）。汉字取 font.rs 的 16x16。")
    ui.append(f"pub const UI_W: usize = {UI_W};")
    ui.append(f"pub const UI_H: usize = {UI_H};")
    ui.append("pub static UI_ASCII: [[u8; 80]; 95] = [")
    ub = min(UI_H - 3, max(ui_ascent, 12))
    rowsu = []
    for code in range(32, 127):
        ch = chr(code)
        rows = render(ch, ui_font, UI_W, UI_H, ub)
        rowsu.append(rows)
        flat = " ".join(f"0x{b:02x}," for r in rows for b in r)
        ui.append(f"    [{flat}], // '{ch}'" if code != 32 else f"    [{flat}], // space")
    ui.append("];")
    lu, au = tier_metrics(rowsu, UI_W, 0)  # Inter 自带侧边距，再加 2px 就成了字距过宽
    ui.append("pub static UI_L: [u8; 95] = [" + ", ".join(str(v) for v in lu) + "];")
    ui.append("pub static UI_ADV: [u8; 95] = [" + ", ".join(str(v) for v in au) + "];")
    (ROOT / "kernel/src/font_ui.rs").write_text("\n".join(ui) + "\n", encoding="utf-8")
    gen_digits()



if __name__ == "__main__":
    main()
