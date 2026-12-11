#!/usr/bin/env python3
"""add11·给 G14 的两条无证人腿补证人（换观测带：新交叉层 S43X）

现状＝G14 登记 {"3@af0b","4@af5c"} 两条"没有区分证人"的腿，理由是成员腿上 X≤$81 从不越页。
本件不去改声明，先造出证人：**证人出现了，那条登记就必须变红**（这条"声明过时即红"的判据
是当初立登记时一起写的），红了才说明新观测带真的够到了那两条腿。

为什么本带够不到（静态核过，见 evidence/p5c15_add11.txt）：
    $aeda ldx $11        ⇒ X＝RAM[$11]（不是 ctx.x）
    $aedc lda $4a,X / bpl ⇒ bit7=0 才进成员腿
    $aeeb lda $43,X / and #$7f / cmp 四字面量 ∪ 带 [3,6)
    $af07 ldy #$04 / lda ($29),Y / $af0b sta $43,X   ← 无证人腿（k4 同形：$af2b/$af2d/$af3c/$af58/$af5c）
所以一次"有区分力"的执行要同时凑齐三件事：① X≥$BD（$43+X 越页，两套口径才会分手）
② $43,X 回绕落点的值是成员值 ③ $4a,X 落点 bit7=0。两个落点相差正好 7（$4a−$43），
于是唯一省事的摆法＝**把流块本体 P 摆在 $43+X 的回绕落点上**：P＝(X−$BD)，
t1＝P+0＝sb[0]（当成员值）、t2＝P+7＝sb[7]（给 bit7=0）。X 取 $fd/$fe/$ff 三点，
f29 跟着 X 走，f2a=0。控制侧：同站另一条腿（$aee4／$af35）本带已有 over 证人，
非越页一侧也有 399 点 ⇒ 本层只补"越页那一侧"，不重复已有覆盖。
"""
import hashlib, subprocess, sys, pathlib
TOOL = pathlib.Path("tools/arithgrid.js")
LAYER = r'''  /* 交叉层 S43X（add11）＝给 G14 的 $af0b／$af5c 两条无证人腿补证人。构造见
   * evidence/p5c15_producer_add11.py 的 docstring：X＝$11 装载，要越页就得 X≥$BD，而越页后
   * $43,X 与 $4a,X 两个回绕落点相差正好 7 ⇒ 把流块 P 摆到 $43,X 的落点上（P＝X−$BD），
   * sb[0] 给成员值、sb[7] 给 bit7=0，三条条件才同时成立。
   * 诚实边界：本层的点**没有**同格的非越页对照组——非越页一侧要求 $43+X≤$FF，那时落点
   * 落在不受控的 RAM 上，本工具的 ctx 给不出那个值。所以"越页/不越页"的对照来自同站的
   * 另一条腿与既有 399 点，不来自本层内部。*/
  if(m.k===3||m.k===4){ const fsx=L("S43X");
    for(const [x11v,carr] of [[0xfd,0x4c],[0xfe,0x44],[0xff,0x18],
                              [0xfd,0x0d],[0xfd,0x03],[0xfd,0x05]]){
      const sb=BASE[m.k].sb.slice(); sb[0]=carr; sb[7]=0x00;
      fsx(B({x11:x11v,f29:(x11v-0xbd)&0xff,f2a:0x00,sb})); } }
'''
EDITS = [
 ("  const f3e=L(\"S3E\"); for(const v of SW64) f3e(B({s3e:v}));",
  "  const f3e=L(\"S3E\"); for(const v of SW64) f3e(B({s3e:v}));\n" + LAYER),
 ('  P29:{1:1,2:1,3:1,4:1}, P2A:{1:1,2:1,3:1,4:1},',
  '  P29:{1:1,2:1,3:1,4:1}, P2A:{1:1,2:1,3:1,4:1},\n'
  '  /* S43X 是**多变量交叉层**（一次同时动 x11/f29/sb0/sb7），单格归因不成立 ⇒ 不进\n'
  '   * LAYER_CLASS，在声明表里登记成 null＝只登记不判据（G11 的读集交叉判据跳过它）。*/\n'
  '  S43X:{3:null,4:null},'),
]
def sha(b): return hashlib.sha256(b).hexdigest()
raw=TOOL.read_bytes(); before=sha(raw); src=raw.decode("utf8")
bad=["锚点命中 %d 次：%s"%(src.count(o),o[:60]) for o,n in EDITS if src.count(o)!=1]
if bad:
    print("PASS1 FAIL"); [print("  ",x) for x in bad]; sys.exit(1)
print("PASS1 ok：%d 处锚点唯一命中"%len(EDITS))
for o,n in EDITS: src=src.replace(o,n)
out=src.encode("utf8"); after=sha(out); assert after!=before
TOOL.write_bytes(out)
print("sha256 改前",before); print("sha256 改后",after)
g=subprocess.run(["node","--check","tools/arithgrid.js"],capture_output=True,text=True)
print("node --check rc=",g.returncode)
if g.returncode: print(g.stderr[:2000]); sys.exit(2)
print("语法门 PASS")
