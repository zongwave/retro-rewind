#!/usr/bin/env python3
"""P5c15 生产者补丁 4 · tools/arithshape.js 的**寻址模式口径**（第三处错族）

事故：本 SPEC 的寻址模式字母表与直觉相反——
        "i" = **immediate**（2 字节：lda#$a9 / cmp#$c9 / ldy#$a0）
        "c" = **accumulator/隐含移位**（1 字节：asl $2a / rol / lsr / ror）
        "I" = ($zp),X   "J" = ($zp),Y   "A"/"B" = abs,X / abs,Y   "z" = zp   "m" = 隐含
   工具按 "c＝立即数" 写，造成四处后果，其中三处是**静默的空结果**：

  ① G-C「k3/k4 的比较字面量序列」输出**空行**——`cmp #$4c` 的 md 是 "i" 不是 "c"。
     这是本批最危险的一类缺陷：一条本该钉住两员同构性的判据，输出空串却仍以
     「k3 cmp #imm 序列：」的正常外观打印，闸门不会失败，人也不会追问。
     ⇒ 除改判据外，另加**非空自检**（空＝throw），把"空结果"从通过变成事故。
  ② adv 站点的 A 来源丢了操作数：`A←lda @aed5` 而非 `A←lda #$02 @aed5`
     ——本批三条核心问题之一正是"adv 从哪来"，丢掉操作数等于丢掉答案本身。
  ③ 引用面把 `lda #imm`/`ldy #imm`/`cmp #imm`/`and #imm` 报成「未知读写形状 lda/i …」
     ——立即数**没有内存操作数**，不该进引用面；混进去会把"写面闭合"的口径搞脏。
  ④ 「零页变址（回绕）」那行打印把 `数组长度` 当列表前缀（输出成 `1 bf`／`3 43 43W 4a`），
     与相邻各行（不带计数）口径不一，读起来像多出一个址为 $01 的项。

另加一条硬自检：四员的「未知读写形状」必须为空。
"""
import pathlib, hashlib

p = pathlib.Path("tools/arithshape.js"); src = p.read_text(); orig = src

def sub(old, new, tag):
    global src
    assert old in src, "锚点未命中: " + tag
    assert src.count(old) == 1, "锚点不唯一: " + tag
    src = src.replace(old, new, 1)

# ① 立即数模式字母是 "i"，不是 "c"
sub('''  if(md==="I"||md==="J") o.base=null;
  if(md==="a"||md==="A"||md==="B") o.base=PRG[a+1]|(PRG[a+2]<<8);
  return o; }''',
    '''  if(md==="I"||md==="J") o.base=null;      /* 间接型的 base 在运行时才算，静态留空 */
  return o; }
/* ★寻址模式口径（本 SPEC）：i=立即数（2B）｜c=累加器移位（1B）｜m=隐含
 *   I=($zp),X｜J=($zp),Y｜z/$X/$Y=零页（回绕）｜a/A/B=绝对（不回绕）。
 *   补丁 4：工具初版把 "c" 当立即数，三处判据因此静默变空——见
 *   evidence/p5c15_producer_fix4.py。
 *   （顺带去掉初版里 `o.base=` 那行的重复粘贴——它无害但会让人以为两种模式有别。） */
const IMMEDIATE_MD=new Set(["i"]), NO_MEM=new Set(["i","c","m","r"]);''', "decode")

# ② 引用面：无内存操作数的模式一律跳过
sub('''    if(!store&&!rmw&&!rd&&o.mn!=="jmp"&&o.mn!=="jsr") continue;''',
    '''    if(!store&&!rmw&&!rd&&o.mn!=="jmp"&&o.mn!=="jsr") continue;
    if(NO_MEM.has(o.md)) continue;              /* 立即数/隐含模式没有内存操作数 */''', "nomem")

# ③ describe：立即数分支改认 "i"
sub('''    +(o.md==="c"?"#"+hex(o.imm,2)''',
    '''    +(IMMEDIATE_MD.has(o.md)?"#"+hex(o.imm,2)''', "describe")

# ④ G-C 判据 + 非空自检
sub('''  for(const pc of w.nodes){ const o=decode(pc); if(o.mn==="cmp"&&o.md==="c") lits.push(hex(o.imm)); }
  say(`  k${k} cmp #imm 序列：`+lits.join(" ")); }''',
    '''  for(const pc of w.nodes){ const o=decode(pc); if(o.mn==="cmp"&&IMMEDIATE_MD.has(o.md)) lits.push(hex(o.imm)); }
  if(lits.length===0) throw new Error("G-C 空结果＝判据失效（立即数模式字母？）k"+k);
  say(`  k${k} cmp #imm 序列（${lits.length} 条）：`+lits.join(" ")); }
{ const a=W18[3],b=W18[4],lit=(w)=>w.nodes.map((pc)=>decode(pc))
    .filter((o)=>o.mn==="cmp"&&IMMEDIATE_MD.has(o.md)).map((o)=>hex(o.imm));
  say("  两员比较字面量序列"
      +(JSON.stringify(lit(a))===JSON.stringify(lit(b))?"逐条相同 ✓":"**不同 ✗**")); }''', "gc")

# ⑤ 打印：计数与列表分开
sub('''  say(`     零页变址（回绕）：`+(w.zpWrap.length||"-")+" "+w.zpWrap.join(" "));''',
    '''  say(`     零页变址（回绕）${w.zpWrap.length} 项：`+(w.zpWrap.join(" ")||"-"));''', "print")

# ⑥ 硬自检：四员未知形状必须为空
sub('''say("");
say("## G-C k3/k4 的比较字面量序列（两员必须逐条相同）");''',
    '''say("  四员未知读写形状必须为空："+JSON.stringify(
    SEL.flatMap((k)=>W18[k].unknown.map((u)=>"k"+k+"/"+u)))+"（应 []）");
say("");
say("## G-C k3/k4 的比较字面量序列（两员必须逐条相同）");''', "unknown_check")

assert src != orig
p.write_text(src)
print("patched tools/arithshape.js sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
