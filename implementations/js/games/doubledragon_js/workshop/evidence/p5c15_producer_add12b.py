#!/usr/bin/env python3
"""add12b·把 G13 的 io 判据从"$4000 单址"改成锁存段 $4000..$4014，并把"点数"与"读次数"分开印

起因＝add12 装上现场记账之后的读数：网格读过的 io 址是 $4000/$4001/$4002/$4003/$4005 五个址、
一共八次，而 G13 的判据只压 $4000 一个址——也就是说"锁存"这条主张实际只对八次里的一次机器核过，
其余七次没人管。同时闸门文案里的"逐点 k*:$4000"说的是**流基址 P**（$29:$2A），跟"读到 $4000"
根本是两件事：观察点数与 io 读次数被写在同一句话里，读的人会以为 4 个点＝4 次读 $4000。

适用域不是猜的：tools/io_latch_probe.js（读数已入库 evidence/p5c15_add12_probe.txt）逐组量过——
$4000..$4014 落 _regLoad 的 default（读回随摆位走、不改外部锁存、不触发 _syncPpu）；$4015 有自己
的 case（apu.readReg，bit5 取 dataBus&$20 而 read() 不写回外部锁存）；$4016/$4017 是
(手柄串位&$1f)|(锁存&$e0) 且 $4017 触发 _syncPpu；$2000..$3FFF 走 PPU 分支。⇒ 后三组**不该**满足
那三条判据，把它们圈进适用域就是把"锁存"当成整段 io，跟 add12 刚换掉的那句假说法同一级。

零规则落地：不命名 R-*、Game::tick() 不接线、领域 crate 零改动；观察点仍是 4 个，点行不许变
（本件只改判据的适用域与文案口径——若点行变了，说明我把记账挂钩改成了有侧效的东西）。
"""
import hashlib, os, pathlib, subprocess, sys
TOOL = pathlib.Path("tools/arithgrid.js")
GATE = pathlib.Path("tools/.syntax_gate_tmp.js")
EXPECT_BEFORE = "e2bb84dc9f3531fdd6383d4408758d9d2a73e52b37f92b44489b6a91a90b992d"
A1_OLD = ''' *   现场实测：读 $4000 读回的就是**读之前的 CPU 数据总线锁存值**，读操作既不改锁存也不触发
 *   _syncPpu（read() 的守卫 addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017) 把
 *   $4000..$4016 整段排除）。'''
A1_NEW = ''' *   现场实测：这段址读回的就是**读之前的 CPU 数据总线锁存值**，读操作既不改锁存也不触发
 *   _syncPpu（read() 的守卫 addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017) 把
 *   $4000..$4016 整段排除）。
 *   ★适用域＝_regLoad 落到 default 的那一段 **$4000..$4014**（add12b：本闸门的现场判据原先
 *   只压 $4000 一个址，那是把整条主张拴在最 convenient 的一个点上）：$4015 有自己的那条 case
 *   （apu.readReg：bit5 取 dataBus&$20，但 read() 不把读回值写回外部锁存）、$4016/$4017 是手柄
 *   移位寄存器（(串位&$1f)|(锁存&$e0)，且 $4017 触发 _syncPpu）、$2000..$3FFF 走 PPU 分支
 *   ——三组都不并入，并进来＝把"锁存"当成整段 io 的说法（跟 add12 换掉的那句假说法同级）。
 *   分组依据不是对源码的推理，是 tools/io_latch_probe.js 的现场读数（读数存
 *   evidence/p5c15_add12_probe.txt，断言不过该件非零退出）。
 *   ★另一处容易读错的口径：下面 G13 文案里"逐点 k*:$4000"的那个 $4000 是**流基址 P**
 *   （$29:$2A），实际 io 读落在 **P+Y**（Y 由腿定）⇒ **观察点个数与 io 读次数不是一个量**。
 *   两个数都由现场记账打印（点数与读次数分别来自 IO_CASES.length 与 IOREAD 逐址求和），
 *   本注释不写死读数——写死过一次的地方，换带之后就会变成第二句假话。'''

A2_OLD = '''    /* 现场一致性：源码形状对了还得机器真的这么走 */
    for(const key of Object.keys(IOREAD)){ const a=Number(key), r=IOREAD[key];
      if(a!==0x4000) continue;
      if(r.eq!==r.n) IBAD.push("$4000 读回值不等于读前总线锁存 "+(r.n-r.eq)+"/"+r.n
        +" 次＝open bus 说法与机器不符");
      if(r.chg) IBAD.push("$4000 的读操作改了总线锁存 "+r.chg+"/"+r.n+" 次");
      if(r.sync) IBAD.push("$4000 的读触发了 _syncPpu "+r.sync+"/"+r.n+" 次＝不该同步 PPU"); }
    if(!IOREAD[0x4000]) IBAD.push("整张网格没读到过 $4000＝io 观察点的记账口径变了（观察域还成立吗）") } }'''
A2_NEW = '''    /* 现场一致性：源码形状对了还得机器真的这么走。
     * ★适用域（add12b）＝_regLoad 落到 default 的那一段 $4000..$4014，不是整段 io：
     *   $4015 有自己的 case（apu.readReg）且 read() 不写回外部锁存、$4016/$4017 是手柄移位
     *   寄存器（$4017 还触发 _syncPpu）、$2000..$3FFF 走 PPU 分支——这三组**不该**满足下面
     *   三条；把它们并进来＝把"锁存"当成整段 io。分组依据＝io_latch_probe.js 的现场读数。*/
    let inSeg=0;
    for(const key of Object.keys(IOREAD)){ const a=Number(key), r=IOREAD[key];
      if(a<0x4000||a>0x4014) continue;
      inSeg+=r.n; const tag="$"+hex4(a);
      if(r.eq!==r.n) IBAD.push(tag+" 读回值不等于读前总线锁存 "+(r.n-r.eq)+"/"+r.n
        +" 次＝open bus 说法与机器不符");
      if(r.chg) IBAD.push(tag+" 的读操作改了总线锁存 "+r.chg+"/"+r.n+" 次");
      if(r.sync) IBAD.push(tag+" 的读触发了 _syncPpu "+r.sync+"/"+r.n+" 次＝不该同步 PPU"); }
    if(!inSeg) IBAD.push("整张网格在 $4000..$4014 一次都没读到＝io 观察点的记账口径变了"
      +"（add12 前这条只压 $4000 单址；现在要整段为空才红，单址缺席不算违例）") } }'''

A3_OLD = '''const R4000=IOREAD[0x4000]||{n:0,eq:0,chg:0,sync:0,val:{}};'''
A3_NEW = '''/* add12b：现场读数按**适用域**聚合（$4000..$4014），不按 $4000 单址——G13 的"逐点 k*:$4000"
 * 里那个 $4000 是流基址 P（$29:$2A），实际 io 读落在 P+Y，只看 $4000 会把这段里大多数读漏掉。
 * IOTOT＝整个 io 带 [$2000,$4017] 的读次数；IOCL.n＝其中落在锁存段的那一截。两个数分开印。*/
const IOCL={n:0,eq:0,chg:0,sync:0,val:{}};
for(const key of Object.keys(IOREAD)){ const a=Number(key);
  if(a<0x4000||a>0x4014) continue; const r=IOREAD[key];
  IOCL.n+=r.n; IOCL.eq+=r.eq; IOCL.chg+=r.chg; IOCL.sync+=r.sync;
  for(const vv of Object.keys(r.val)) IOCL.val[vv]=(IOCL.val[vv]||0)+r.val[vv]; }
const IOTOT=Object.keys(IOREAD).reduce((s2,k)=>s2+IOREAD[k].n,0);'''

A4_OLD = '''  +"＝io-reg：★add12 勘正，$4000 **不是** PPU 数据寄存器（那是 $2007，本通道读到过 "+
  (IOREAD[0x2007]!==undefined?"1":"0")+" 次）：_regLoad 的 PPU 分支条件是 addr<0x4000 且没有"+
  " case 0x4000，$4000 落到 default:return this.dataBus（APU 寄存器只写）⇒ 现场记账 "+R4000.n
  +" 次读 $4000：读回值＝读前总线锁存 "+R4000.eq+"/"+R4000.n+" 次、读操作改锁存 "+R4000.chg
  +" 次、触发 _syncPpu "+R4000.sync+" 次（read() 的守卫把 $4000..$4016 整段排除）；读到的值 "
  +JSON.stringify(R4000.val)+"；本通道读过的 io 址＝"+Object.keys(IOREAD).sort((p,q)=>p-q)
    .map((a)=>"$"+hex4(Number(a))+"×"+IOREAD[a].n+"次").join(" ")'''
A4_NEW = '''  +"＝io-reg：★add12 勘正，$4000 **不是** PPU 数据寄存器（那是 $2007，本通道读到过 "+
  (IOREAD[0x2007]!==undefined?"1":"0")+" 次）：_regLoad 的 PPU 分支条件是 addr<0x4000 且没有"+
  " case 0x4000，$4000 落到 default:return this.dataBus（APU 寄存器只写）⇒ 锁存说法的适用域"+
  "＝$4000..$4014（add12b：$4015 有自己的 case 且 read() 不写回外部锁存、$4016/$4017 是手柄位"+
  "且 $4017 触发 _syncPpu、$2000..$3FFF 走 PPU 分支，三组都不并入）⇒ 现场记账这一段共 "+IOCL.n
  +" 次读（其中 $4000 单独 "+((IOREAD[0x4000]||{n:0}).n)+" 次）：读回值＝读前总线锁存 "
  +IOCL.eq+"/"+IOCL.n+" 次、读操作改锁存 "+IOCL.chg+" 次、触发 _syncPpu "+IOCL.sync
  +" 次（read() 的守卫把 $4000..$4016 整段排除）；读到的值 "+JSON.stringify(IOCL.val)
  +"；★点数与读次数不是一个量：上面 "+IO_CASES.length+" 个观察点里的 $4000 是**流基址 P**（$29:$2A）"
  +"，实际 io 读落在 P+Y（Y 由腿定）；io 带 [$2000,$4017] 读总计 "+IOTOT+" 次，逐址＝"
  +Object.keys(IOREAD).sort((p,q)=>p-q).map((a)=>"$"+hex4(Number(a))+"×"+IOREAD[a].n+"次").join(" ")'''

A5_OLD = '''    +"那是误读——PPU 数据寄存器是 $2007，本通道读到 0 次，读 $4000 连 _syncPpu 都不触发）",'''
A5_NEW = '''    +"那是误读——PPU 数据寄存器是 $2007，本通道读到 0 次，读 $4000 连 _syncPpu 都不触发；"
    +"★add12b 收紧两处口径：锁存说法的适用域＝$4000..$4014（$4015 有自己的 case、$4016/$4017 是"
    +"手柄位且 $4017 触发 _syncPpu、$2000..$3FFF 走 PPU 分支，三组都不并入），而'逐点 k*:$4000'"
    +"里的 $4000 是流基址 P（$29:$2A）、实际 io 读落在 P+Y ⇒ 观察点数与 io 读次数不是一个量，"
    +"两个数都由现场记账打印）",'''

EDITS = [(A1_OLD, A1_NEW), (A2_OLD, A2_NEW), (A3_OLD, A3_NEW), (A4_OLD, A4_NEW), (A5_OLD, A5_NEW)]
def sha(b): return hashlib.sha256(b).hexdigest()
raw = TOOL.read_bytes(); before = sha(raw)
if before != EXPECT_BEFORE:
    print("改前哈希不等于 EXPECT_BEFORE＝本件不是接在 add12 入库态上跑的（生产者不幂等，"
          "锚点是改前形状）。\n  期望", EXPECT_BEFORE[:8], "\n  实得", before[:8])
    sys.exit(1)
src = raw.decode("utf8")
bad = ["锚点命中 %d 次：%s" % (src.count(o), o[:60]) for o, n in EDITS if src.count(o) != 1]
if bad:
    print("PASS1 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS1 ok：%d 处锚点唯一命中" % len(EDITS))
for o, n in EDITS: src = src.replace(o, n)
# ── PASS2：本件的缺陷形状＝"判据拴在最方便的一个点上"＋"两个量写在同一句话里" ──────────
if "R4000" in src: bad.append("旧聚合名 R4000 还在＝文案里仍按单址说话")
if "if(a!==0x4000) continue;" in src: bad.append("单址判据还在＝适用域没真的收紧")
# 适用域必须**同时**出现在三处，各用自己的记法：判据循环与 IOCL 聚合用 0x4014（真在比较），
# 闸门文案与 golden 的 head 用 $4000..$4014（给人读）。只数一种记法会把"文案写了、判据没改"
# 或反过来放过去——那正是本件要防的形状，所以两种记法各自设槛。
if src.count("0x4014") < 2:
    bad.append("0x4014 出现少于 2 处＝判据循环与 IOCL 聚合没真的收紧到这一段")
if src.count("$4000..$4014") < 2:
    bad.append("$4000..$4014 出现少于 2 处＝闸门文案与 golden head 没把适用域写出来")
for need in ("IOCL.n", "IOTOT"):
    if need not in src: bad.append("缺 %s：闸门文案没把两个量分别打印" % need)
# ★引用式勘正的老课（fix36 一族，add12 又绊一次）：不提主张，但任何提到"PPU 数据寄存器"的行
#   必须在 10 行回溯窗口内带勘正标记——硬禁会把勘正本身禁掉，逐行硬判会把多行注释段全禁掉。
LS = src.split("\n")
for i, ln in enumerate(LS):
    if "PPU 数据寄存器" not in ln: continue
    ctx = "\n".join(LS[max(0, i - 10):i + 1])
    if not any(t in ctx for t in ("勘正", "原写", "误读", "add12")):
        bad.append("第 %d 行提到 PPU 数据寄存器而附近没有勘正痕迹：%s" % (i + 1, ln.strip()[:70]))
# 相邻字符串字面量（add11b／add10b 各踩过一次，node --check 之前先自己抓）
lines = src.split("\n")
for i in range(len(lines) - 1):
    a, b2 = lines[i].rstrip(), lines[i + 1].strip()
    if a.endswith('"') and not a.endswith('+"') and b2.startswith('"'):
        bad.append("疑似相邻字符串字面量（漏 +）：第 %d/%d 行" % (i + 1, i + 2))
if bad:
    print("PASS2 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS2 ok：单址判据清零，两个量分开打印，勘正标记齐，无相邻字面量")
out = src.encode("utf8"); after = sha(out); assert after != before
GATE.write_bytes(out)                      # ★先过门再写盘（第九段立的规矩，add12 起有实现）
g = subprocess.run(["node", "--check", str(GATE)], capture_output=True, text=True)
if g.returncode:
    print("语法门 FAIL（正式文件未写）rc=", g.returncode); print(g.stderr[:2500])
    os.remove(GATE); sys.exit(2)
TOOL.write_bytes(out)
assert sha(TOOL.read_bytes()) == after == sha(GATE.read_bytes())
os.remove(GATE)
print("node --check rc= 0  语法门 PASS（临时件已清理）")
print("sha256 改前", before); print("sha256 改后", after)
