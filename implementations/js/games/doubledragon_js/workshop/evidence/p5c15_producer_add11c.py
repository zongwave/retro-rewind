#!/usr/bin/env python3
"""add11c·把 add11 docstring 引用的静态字节证据真正落成文件（消悬空引用）

起因＝add11 的 docstring 写着"静态核过，见 evidence/p5c15_add11.txt"，而本会话核对目录时发现
**该文件从来不存在**（本通道 evidence/ 里只有 shape/gate/checksums 与生产者）。形状＝声明指向
不存在的产物，与 fix30（声明地址形状与工具构造口径不撞上）、fix37（差点把"码定宽 82"写进 head）
同一族；这次引用的不是数字而是**一份没写出来的证据**，比数字错更危险：下一批人会以为静态一半
已经证过。本件补上这份证据，并让 add11b 的注释引用它。

做法＝用 tools/disph.js 线性反汇编两条成员判定段（它与 core/cpu/mos6502.js 共用同一张 SPEC 表，
所以"反汇编读到的助记符/模式"与"机器实际执行的解码"同源，不是我另抄一份表），然后**逐条断言**
add11 赖以构造的那些指令确实存在——断言不过就不写盘。另把构造用到的地址算术一并算出来写进文件，
这样读者不必自己心算 $BD/$B6 是怎么来的。
"""
import hashlib, pathlib, re, subprocess, sys
OUT = pathlib.Path("evidence/p5c15_add11.txt")
def dump(lo, hi):
    r = subprocess.run(["node", "tools/disph.js", lo, hi], capture_output=True, text=True)
    if r.returncode: print("disph FAIL", r.stderr[:800]); sys.exit(2)
    rows = []
    for line in r.stdout.splitlines():
        m = re.match(r"^\$([0-9a-f]{4})\s+ph\$([0-9a-f]{5})\s+((?:[0-9a-f]{2} )+)\s*(\S+)(.*)$", line.strip())
        if m: rows.append({"ad": m.group(1), "bytes": m.group(3).strip(),
                           "mn": m.group(4), "arg": m.group(5).strip()})
    if len(rows) < 5: print("disph 解析出 0 行，文本形状变了"); sys.exit(2)
    return rows
K3 = dump("aeda", "af15"); K4 = dump("af2b", "af61")
AT = lambda rows, ad: next((r for r in rows if r["ad"] == ad), None)
EXPECT = [
    (K3, "aeda", "ldx", "$11"), (K3, "aedc", "lda", "$4a,X"), (K3, "aede", "bpl", "ph$0aeeb"),
    (K3, "aee0", "ldy", "#$05"), (K3, "aee2", "lda", "($29),Y"), (K3, "aee4", "sta", "$43,X"),
    (K3, "aeeb", "lda", "$43,X"), (K3, "aeed", "and", "#$7f"), (K3, "aeef", "cmp", "#$4c"),
    (K3, "aef3", "cmp", "#$44"), (K3, "aef7", "cmp", "#$18"), (K3, "aefb", "cmp", "#$0d"),
    (K3, "aeff", "cmp", "#$03"), (K3, "af01", "bcc", "ph$0af12"), (K3, "af03", "cmp", "#$06"),
    (K3, "af05", "bcs", "ph$0af12"), (K3, "af07", "ldy", "#$04"), (K3, "af09", "lda", "($29),Y"),
    (K3, "af0b", "sta", "$43,X"),
    (K4, "af2b", "ldx", "$11"), (K4, "af2d", "lda", "$4a,X"), (K4, "af2f", "bpl", "ph$0af3c"),
    (K4, "af31", "ldy", "#$07"), (K4, "af33", "lda", "($29),Y"), (K4, "af35", "sta", "$43,X"),
    (K4, "af3c", "lda", "$43,X"), (K4, "af3e", "and", "#$7f"), (K4, "af40", "cmp", "#$4c"),
    (K4, "af50", "cmp", "#$03"), (K4, "af52", "bcc", "ph$0af63"), (K4, "af54", "cmp", "#$06"),
    (K4, "af56", "bcs", "ph$0af63"), (K4, "af58", "ldy", "#$06"), (K4, "af5a", "lda", "($29),Y"),
    (K4, "af5c", "sta", "$43,X"),
]
bad = []
for rows, ad, mn, arg in EXPECT:
    r = AT(rows, ad)
    if r is None: bad.append("$%s 没出现在反汇编输出里" % ad)
    elif r["mn"] != mn or r["arg"] != arg:
        bad.append("$%s 实为 %s %s（应 %s %s）" % (ad, r["mn"], r["arg"], mn, arg))
# 构造用到的算术（写进文件，读者不必心算）。
GEO = [(x, 0x43 + x, (0x43 + x) & 0xff, (0x4a + x) & 0xff) for x in (0xfd, 0xfe, 0xff)]
for x, raw, t1, t2 in GEO:
    assert raw >= 0x100 and t1 == (x - 0xbd) & 0xff and t2 == (x - 0xb6) & 0xff
    assert (t2 - t1) == 7
if bad:
    print("断言 FAIL（不写盘）"); [print("  ", b) for b in bad]; sys.exit(1)
L = []
w = L.append
w("# P5c15 add11c·G14 两条无证人腿 $af0b／$af5c 的**静态字节**证据（add11 构造的前提；零规则落地）")
w("# 生成＝python3 evidence/p5c15_producer_add11c.py（反汇编器 tools/disph.js，与执行语义共用")
w("#   core/cpu/mos6502.js 那张 SPEC 表 ⇒ 这里读到的助记符/寻址模式与机器解码同源，不是另抄一份表）")
w("# 本文件只回答**静态**一半：站内指令形状与越页算术。动态一半（证人真的出现过）在")
w("#   tapes/dd2_arith_grid_v1.gate.txt 的 G14 行（两站 dist/over 由机器打出来），不在这里主张。")
w("")
w("## 1. k3 $AEDA 段（k4 $AF2B 段与之逐指令同形，只有 #$05/#$07、#$04/#$06 与出口 #$06/#$08 不同）")
w("")
for r in K3: w("$%s  %-9s  %-7s %s" % (r["ad"], r["bytes"], r["mn"], r["arg"]))
w("")
w("## 2. 从上面这段读出来的四个事实（每条都可在 §1/§3 的字节里核）")
w("")
w("(F1) X 来自 RAM 而不是 CPU 寄存器：$aeda a6 11 = ldx $11 ⇒ X＝RAM[$11]。")
w("     所以观测带要控制 X，只能改 $11 这一格（本工具 ctx 的 x11 字段），改入口 X 寄存器没用。")
w("(F2) 成员判定之前先有一道 bit7 门：$aedc lda $4a,X / $aede bpl $aeeb ⇒ 只有 RAM[$4a,X] 的")
w("     bit7=0 才走得到成员判定；bit7=1 落穿到 $aee0（ldy #$05 / lda ($29),Y / $aee4 sta $43,X）。")
w("     ★$aee4 是**另一个站**，只是与 $af0b 同形（都是 sta $43,X）。旧登记把这两件事写成")
w("     \"同一站的另一条腿 over=1\"，是抄错的因果；随 add11b 撤销登记时勘正（见其 docstring ①）。")
w("(F3) 成员判定＝lda $43,X / and #$7f / 四字面量 #$4c,#$44,#$18,#$0d / 带 [3,6)（cmp #$03 bcc 出、")
w("     cmp #$06 bcs 出）。⇒ 判定读的是 **RAM[$43,X]**：越页与否直接决定它读哪一格。")
w("(F4) 两条 sta $43,X 腿各读一个不同的流字节再写回（$af09 lda ($29),Y,Y=#$04／$af5a Y=#$06），")
w("     写回本身不改变 X ⇒ 一次\"到达 $af0b\"要同时凑齐 (F1)(F2)(F3) 三件事。")
w("")
w("## 3. k4 $AF2B 段")
w("")
for r in K4: w("$%s  %-9s  %-7s %s" % (r["ad"], r["bytes"], r["mn"], r["arg"]))
w("")
w("## 4. 越页算术：为什么证人只能这样造（add11 的 S43X 层按此摆位）")
w("")
w("  两套口径的分歧点＝零页变址 $43,X 回绕 vs 不回绕。分歧出现 ⟺ $43+X ≥ $100 ⟺ X ≥ $BD。")
w("  回绕落点 t1＝($43+X)&$FF＝X−$BD；bit7 门读的 $4a,X 落点 t2＝($4a+X)&$FF＝X−$B6；")
w("  t2−t1＝$4a−$43＝7（与 X 无关）。所以只要把**流块本体**摆在 P＝t1，就有")
w("  RAM[P]＝sb[0] 充当 (F3) 要的成员值，RAM[P+7]＝sb[7] 充当 (F2) 要的 bit7=0——")
w("  两个受控落点同时成立，靠的是\"流块基址 $29:$2A 也设成 P\"这个自指摆位。")
w("")
w("  X($11)   $43+X    t1=$43,X回绕   t2=$4a,X回绕   P=$29:$2A   sb[0]→成员值   sb[7]→bit7")
for x, raw, t1, t2 in GEO:
    w("  $%02x     $%03x     $%02x           $%02x           $%02x:$00     %s          0"
      % (x, raw, t1, t2, t1, "见 tools/arithgrid.js 的 S43X 层 carr 列表"))
w("")
w("  本层 X 取 $fd/$fe/$ff 三点（对应 P＝$40/$41/$42），成员值取 4C/44/18/0D/03/05 六种 ⇒ 每员 6 点。")
w("  ★诚实边界：本层**没有**同格的非越页对照组。非越页一侧要求 $43+X≤$FF，那时 (F2)(F3) 读的是")
w("    不受本工具 ctx 控制的 RAM 格，摆不出成员值 ⇒ 越页/不越页的对照来自同形的另一站")
w("    （$aee4/$af35，读数见 G14）与既有非越页点，不来自 S43X 层内部。这句话与 S43X 层注释同口径。")
w("")
w("## 5. 断言（生成时逐条核过，任一不过就不写盘）")
w("")
w("  共 %d 条 (址,助记符,操作数) 断言全过：k3 19 条＋k4 16 条，覆盖 F1..F4 与两条 sta $43,X 腿。" % len(EXPECT))
w("  算术断言：三个 X 都满足 $43+X≥$100、t1＝X−$BD、t2＝X−$B6、t2−t1＝7。")
OUT.write_text("\n".join(L) + "\n", encoding="utf8")
print("写出", OUT, "sha256", hashlib.sha256(OUT.read_bytes()).hexdigest())
print("断言 %d 条全过；k3 %d 行／k4 %d 行反汇编" % (len(EXPECT), len(K3), len(K4)))
