#!/usr/bin/env python3
"""add11b·撤销 G14 的两条无证人登记，并随撤销勘正旧登记里一句抄错的因果

形状＝add11 造出交叉层 S43X 之后，G14 按设计红了 2 条：
    "3@af0b 无证人声明已过时：现在区分证人 6 条" / "4@af5c …"
这条"声明过时即红"的判据当初是和登记一起立的，目的就是**不许登记变成永久豁免**。
本件只做撤销登记与注释勘正，不加新判据、不改任何数值口径。

①★抄错的因果（本会话逐字节反汇编核出来的，形状＝把"同形"读成"同站"）：
   旧登记写"（同一站的另一条腿 over=1）"。disph.js（与执行语义共用 core/cpu/mos6502.js 的 SPEC 表）
   显示 $af0b 只能从成员判定到达（cmp #$4c/#$44/#$18/#$0d 命中 beq，或 cmp #$03 bcc ＋ cmp #$06 bcs
   都不成立而落穿），它**没有第二条腿**；读数里的 over=1 属于**另一个站** $aee4 —— 那是
   $aedc lda $4a,X 的 bpl **不落穿**（bit7=1）那条路上的同形 sta $43,X。旧登记把两件事写成一件，
   撤销时一起清掉，不带进新注释。（k4 同形段 $af2b/$af2d/$af3c/$af58/$af5c 已同样核过。）
②清掉旧注释的**悬空引用**"见证据文档 §10"：本通道还没有 findings 文档，§10 无从谈起。
   新注释只引用真实存在的产物；静态字节证据由 add11c 落成 evidence/p5c15_add11.txt。
③G14 文本里"无证人必须显式登记 {}"这句在登记空集时会被读成"这条判据正在守着什么"，而实际
   声明侧两条判据（过时即红／悬空即红）**当前零证人**——这个数改由机器打出来，不写死。

★本件首版自陷两处，按纪律登记（本版已修）：
  (a) 注入的闸门文本后两行漏写行首 `+` ⇒ 相邻两个字符串字面量 SyntaxError（node --check 拦下，
      该门第四次救场，与 add10b 的 `"),`／少 `+` 同一形状）；
  (b) ★更要紧的是**顺序**：首版先 TOOL.write_bytes 再跑语法门，于是语法错的文件已经留在盘上，
      与"语法门不过就不写盘"这句话相反（这句话此前只写在 add10b 的叙述里，实现其实一直是先写的）。
      本版先把待写内容落到 tools/.syntax_gate_tmp.js 过门，过门后才写正式文件并核对两边字节相同；
      留下的半成品用"逐块退回 + sha256 等于改前读数"复原（已验：回退后 sha 与 add11 态逐字符相同，
      且 G14 重新红在那 2 条），不是手工敲回去。
"""
import hashlib, os, pathlib, subprocess, sys
TOOL = pathlib.Path("tools/arithgrid.js")
GATE = pathlib.Path("tools/.syntax_gate_tmp.js")
OLD_CMT = r'''/* 无证人登记：这两站是**成员腿上的 sta $43,x**——本带这条腿的 X 最大 $81，base $43 加上
 * 之后仍不越页 ⇒ 回绕与不回绕给同一个 EA。同一站点在另一条腿上有证人（over=1），所以这
 * **不是几何不可能**，而是本观测带没覆盖 ⇒ 换观测带候选（见证据文档 §10）。*/
const EA_NOWIT={"3@af0b":"成员腿 sta $43,x：本带该腿 X≤$81，未越页（同一站的另一条腿 over=1）",
                "4@af5c":"成员腿 sta $43,x：同上"};'''
NEW_CMT = r'''/* 无证人登记＝空集。这两站（k3 $af0b／k4 $af5c＝成员判定通过后那条 sta $43,x）此前登记的是
 * 一句诚实的覆盖不足："本带这条腿的 X 上界不够，$43+X 从不越页 ⇒ 两套口径给同一个 EA"——
 * **不是几何不可能，只是没观测到**。add11 的交叉层 S43X 把 X 推到越页一侧、并把流块本体摆在
 * $43,X 的回绕落点上（构造见该层注释与 add11 生产者；静态字节逐条核见 evidence/p5c15_add11.txt），
 * 两站的区分证人都不再是零 ⇒ 登记随之撤销。
 * ★随撤销勘正旧登记里一句抄错的因果（形状＝把"同形"读成"同站"）：原文写"同一站的另一条腿
 *   over=1"。逐字节反汇编（tools/disph.js，与执行语义共用 core/cpu/mos6502.js 那张 SPEC 表）显示
 *   $af0b 只能从成员判定到达（cmp #$4c/#$44/#$18/#$0d 命中 beq，或 cmp #$03 的 bcc 与 cmp #$06 的
 *   bcs 都不成立而落穿），它自己没有第二条腿；读数里那个 over=1 属于**另一个站** $aee4——它是
 *   $aedc lda $4a,X 的 bpl **不落穿**（bit7=1）那条路上的同形 sta $43,X。两件事被旧登记写成一件。
 * ★撤销的**方式**才是本件要留名的地方：不是我发现旧声明过时之后手工删掉，而是 add11 跑完 G14
 *   先自己红了"无证人声明已过时"两条。那条判据（下面 if(decl&&g.dist>0)）与登记同时存在才有意义：
 *   登记一旦过时必然变成违例，所以它永远只是"当前观测带的豁免"，不是永久豁免。
 * ★登记为空 ≠ 这两条声明侧判据有证人——闸门文本把这个数机器打出来（命中站点 0 条）。零证人就明写
 *   零证人，不许因为代码还写着就当成守卫已验证；换带必然再出现登记站，故保留。当前观测带里一直
 *   生效的只有 if(!decl&&g.dist===0)：任何站既没登记又没证人 ⇒ 立刻红。*/
const EA_NOWIT={};'''
OLD_GT = '  " EA），无证人必须显式登记 "+JSON.stringify(EA_NOWIT)+"；读数 "'
NEW_GT = ('  " EA），无证人必须显式登记（当前登记 "+JSON.stringify(EA_NOWIT)+"，其中命中站点 "+\n'
          '  EAROWS.filter((r)=>r.decl).length+" 条＝声明侧两条判据（声明过时即红／悬空豁免即红）此刻"+\n'
          '  "的证人条数：登记为空时这两条恒不触发，此处明写零证人，不许把还写着的代码当成已验证的守卫；"+\n'
          '  "一直生效的是未登记且无证人即红这一条）；读数 "')
EDITS = [(OLD_CMT, NEW_CMT), (OLD_GT, NEW_GT)]
def sha(b): return hashlib.sha256(b).hexdigest()
raw = TOOL.read_bytes(); before = sha(raw); src = raw.decode("utf8")
bad = ["锚点命中 %d 次：%s" % (src.count(o), o[:70]) for o, n in EDITS if src.count(o) != 1]
if bad:
    print("PASS1 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS1 ok：%d 处锚点唯一命中" % len(EDITS))
for o, n in EDITS: src = src.replace(o, n)
# 撤销必须撤销干净：站点键字面量、悬空引用、抄错的因果原话都不许留在文件里。
FORBID = ['"3@af0b"', '"4@af5c"', "见证据文档 §10", "$81，未越页",
          "同一站点在另一条腿上有证人"]
bad = ["撤销后仍存在：%s" % s for s in FORBID if s in src]
if "const EA_NOWIT={};" not in src: bad.append("const EA_NOWIT={} 未落下去")
# 新注释引用的产物必须真实存在（本件引用 add11c 的静态证据件）。
for ref in ("evidence/p5c15_add11.txt", "tools/disph.js", "core/cpu/mos6502.js"):
    if not pathlib.Path(ref).exists(): bad.append("新注释引用的产物不存在：" + ref)
# 相邻字符串字面量（本件首版踩的那个形状）：行尾不是 + 结尾而下一行以引号开头。
lines = src.split("\n")
for i in range(len(lines) - 1):
    a, b = lines[i].rstrip(), lines[i + 1].strip()
    if a.endswith('"') and not a.endswith('+"') and b.startswith('"'):
        bad.append("疑似相邻字符串字面量（漏 +）：第 %d/%d 行" % (i + 1, i + 2))
# 代码行级守卫（fix36 口径：区分"代码里的形状"与"注释里提到它"）。
code = [l for l in lines if not l.strip().startswith(("*", "//", "/*"))]
refs = [l.strip()[:60] for l in code if "EA_NOWIT" in l]
if len(refs) != 3: bad.append("EA_NOWIT 代码行引用数 %d（应 3）：%s" % (len(refs), refs))
if bad:
    print("PASS2 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS2 ok：撤销干净（禁形 0 处，引用件齐备，代码行引用 3 处，无相邻字面量）")
out = src.encode("utf8"); after = sha(out); assert after != before
# ★语法门在写盘**之前**。
GATE.write_bytes(out)
g = subprocess.run(["node", "--check", str(GATE)], capture_output=True, text=True)
if g.returncode:
    print("语法门 FAIL（正式文件未写）rc=", g.returncode); print(g.stderr[:2000])
    os.remove(GATE); sys.exit(2)
TOOL.write_bytes(out)
assert sha(TOOL.read_bytes()) == after == sha(GATE.read_bytes())
os.remove(GATE)
print("node --check rc= 0  语法门 PASS（临时件已清理）")
print("sha256 改前", before); print("sha256 改后", after)
