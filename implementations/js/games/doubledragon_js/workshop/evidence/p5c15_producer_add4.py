#!/usr/bin/env python3
"""P5c15 生产者新增 4 · 边界探针＋G18「判据可证伪性」

为什么要这一件：G3..G8 的六条闭式律到现在只有**正例**（正解过）。"正解过"本身不是证据，
"任何一处把它写错都会被抓住"才是。本件把九种**故意的错法**注进同一条律路，用**同一份
lawChecks**（不另抄判据，另抄就会出现"正解过、错法也过"的假可证伪）逐探针与机器事实比：

  ① 每种错法在它**应当**影响的每个成员上至少抓住一根探针（否则那条律根本没被探针量到）；
  ② 每种错法在它**不应当**影响的成员上必须一次都抓不住（否则我声明的适用范围是假的，
     错法其实改到了别处＝单变量性质不成立）；
  ③ 正解（w=0）在同一批探针上必须零违例。

为此新增四个探针（每条只服务一个错法，不加没有判据的装饰探针）：
  band6  (s43=$06)  带上界开区间：正解＝带外，bandIncl 错法＝带内
  band2  (s43=$02)  带下界：正解＝带外，bandLo 错法（下界 3→2）＝带内
  mask7f (s43=$CC)  bit7 被 & $7F 掩掉后仍是字面量 $4C；noMask 错法＝整段改走 else 腿
  wrap12 (x12=$50)  $bf,X 真回绕到 $0F（回绕口径唯一的探针证人；zpWide 错法在那里读 $10F）
  wrap11 (x11=$C9)  $43,X→$0C、$4A,X→$13 真回绕（k3/k4）
另把 probeSig 上移到"层"之前：G11 的无关性矩阵要用**决策码**数种数（82 列全码会把
透传列的变动算成活值），而层循环在文件里跑得更早。

补丁按两趟式落地：先把所有锚点校验一遍，全中才统一替换——中途失败绝不留下半成品工具。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))
def apply_edits():
    global src
    for old, new, n in EDITS:
        assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
    for old, new, n in EDITS: src = src.replace(old, new, n)

# ① 错法表：新增三个错法位（bandLo／noMask／advIdx），G18 用它们量三条还没被错法覆盖的律
rep("""const WRONG={absWrap:1,zpWide:2,noClamp:4,bandIncl:8,bmiFlip:16,cmpFlip:32};""",
    """const WRONG={absWrap:1,zpWide:2,noClamp:4,bandIncl:8,bmiFlip:16,cmpFlip:32,
  bandLo:64,noMask:128,advIdx:256};""")
rep("""const inMember=(v,w)=>MEMBER_SET.has(v)||(v>=BAND_LO&&v<=(w&WRONG.bandIncl?BAND_HI:BAND_HI-1));""",
    """const inMember=(v,w)=>MEMBER_SET.has(v)||
  (v>=((w&WRONG.bandLo)?BAND_LO-1:BAND_LO)&&v<=(w&WRONG.bandIncl?BAND_HI:BAND_HI-1));""")
rep("""    if(inMember(s43v&0x7f,w)){ leg="member"; y=(m.k===3)?4:6;
      hitKind=MEMBER_SET.has(s43v&0x7f)?"lit":"band"; }""",
    """    const testV=(w&WRONG.noMask)?s43v:(s43v&0x7f);   /* 正解＝先掩 bit7 */
    if(inMember(testV,w)){ leg="member"; y=(m.k===3)?4:6;
      hitKind=MEMBER_SET.has(testV)?"lit":"band"; }""")
rep("""    adv=m.k===1?st(1):m.advLit; yOut=1; aOut=adv;""",
    """    adv=m.k===1?st((w&WRONG.advIdx)?0:1):m.advLit;   /* 正解＝流第 1 字节 */
    yOut=1; aOut=adv;""")

# ② 边界探针（每个新探针都对应上面一个错法；无判据的探针不加）
rep("""     {tag:"clamp",bfc:0x03,m41:0x02},{tag:"noclamp",bfc:0x03,m41:0x40}],""",
    """     {tag:"clamp",bfc:0x03,m41:0x02},{tag:"noclamp",bfc:0x03,m41:0x40},
     {tag:"wrap12",x12:0x50}],""")
rep("""  3:[{tag:"neg",s4a:0x80},{tag:"lit",s43:0x4c},{tag:"band",s43:0x05},
     {tag:"lt",s43:0x01,s3e:0x00},{tag:"ge",s43:0x01,s3e:0x10}],""",
    """  3:[{tag:"neg",s4a:0x80},{tag:"lit",s43:0x4c},{tag:"band",s43:0x05},
     {tag:"lt",s43:0x01,s3e:0x00},{tag:"ge",s43:0x01,s3e:0x10},
     {tag:"band6",s43:0x06},{tag:"band2",s43:0x02},{tag:"mask7f",s43:0xcc},
     {tag:"wrap11",x11:0xc9}],""")
rep("""     {tag:"ge-inc",s43:0x01,s3e:0x10,sb0:0x80},{tag:"ge-ninc",s43:0x01,s3e:0x10,sb0:0x02}]};""",
    """     {tag:"ge-inc",s43:0x01,s3e:0x10,sb0:0x80},{tag:"ge-ninc",s43:0x01,s3e:0x10,sb0:0x02},
     {tag:"band6",s43:0x06},{tag:"band2",s43:0x02},{tag:"mask7f",s43:0xcc},
     {tag:"wrap11",x11:0xc9}]};""")

# ③ probeSig 上移到「层」之前（const 不提升：定义在后面会在层循环里撞 TDZ）
rep("""/* 探针签名＝决策类输出。**故意不含** r 系/p 系透传观察列（见 add2 说明第三条）。*/
const probeSig=(mm)=>[mm.cls,mm.steps,hex(mm.adv&0xff),hex(mm.aOut),hex(mm.xOut),hex(mm.yOut),
  hex(mm.status),mm.merged.map((x)=>hex4(x.ea)+"="+hex(x.dv)).join(" ")].join("|");
""", "")
rep("""/* ── 层 ─────────────────────────────────────────────────────────────────────── */""",
    """/* 探针签名＝**决策类**输出。**故意不含** r 系/p 系透传观察列（见 add2 说明第三条），
 * 也不含任何"只是把入口值搬到出口"的列：它是 G11 无关性矩阵的数种数口径——
 * 82 列全码会把"某字段只搬动透传列"错判成活值（k3 不读 m41，但 r41e 列会变）。
 * 定义位置必须在层循环之前（const 不提升，写在后面会在层循环里撞 TDZ）。*/
const probeSig=(mm)=>[mm.cls,mm.steps,hex(mm.adv&0xff),hex(mm.aOut),hex(mm.xOut),hex(mm.yOut),
  hex(mm.status),mm.merged.map((x)=>hex4(x.ea)+"="+hex(x.dv)).join(" ")].join("|");
/* ── 层 ─────────────────────────────────────────────────────────────────────── */""")

apply_edits()
after = hashlib.sha256(src.encode()).hexdigest()
assert before != after, "空操作：改前改后同一个 sha256（fix15 教训）"
p.write_text(src)
print("add4 step1（错法表＋边界探针＋probeSig 上移）")
print("  before sha256=" + before)
print("  after  sha256=" + after)
