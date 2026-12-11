#!/usr/bin/env python3
"""add12·勘正 G13 对 $4000 的机器说法，并把"口径边界"从源码断言改成现场机器证人

起因＝第九段入库的说法："$4000 经 _dispatchLoad→_regLoad **读 PPU 数据寄存器**，值由 PPU 现场
决定"。这句话**错**，而且错得隐蔽：它当时有源码依据（_dispatchLoad 确实把 $2000..$4017 交给
_regLoad），G13 里那条守卫（`return this._regLoad(addr)` 存在）也**真的过了**——
★**守卫为真不代表结论为真**：_regLoad 里 PPU 那条分支的条件是 `addr<0x4000`，整个函数里没有
`case 0x4000`；$4000 落到最后的 `default: return this.dataBus;`（源码注释自己写着
"APU registers are write-only"）。真正的 PPU 数据寄存器是 $2007。

机器实测（本件把它变成 G13 的现场记账，不再靠读源码）：
  读 $4000 读回的就是**读之前的 CPU 数据总线锁存值**；读操作不改锁存，也不触发 _syncPpu
  ——read() 的守卫 `addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017)` 把 $4000..$4016
  整段排除在外。
  对照组是**入库的可复现件**（tools/io_latch_probe.js，读数原样存 evidence/p5c15_add12_probe.txt）：
  **每个址、每个摆位各用一台新机器**，锁存摆 $5a／$37 两个取值。读数按组：
    锁存段  $4000/$4001/$4005/$4014 读回随摆位走、不改外部锁存、不触发 _syncPpu；
    $4015   读回 $00（摆 5a）/$20（摆 37）＝apu.readReg：通道活动位｜bit5＝dataBus&$20｜IRQ，
            而 read() 不把这个值写回外部锁存 ⇒ 全表只有这一组有"不更新外部总线"的证人；
    $4016/17 (手柄串位&$1f)|(锁存&$e0) ⇒ 摆 5a→$40、摆 37→$20，且 $4017 触发 _syncPpu；
    $2000/07 读回 $00（PPU 内部 open-bus 锁存／readData）且改外部锁存并触发 _syncPpu；
    $4020   值透传（读回随摆位走）但触发 _syncPpu ⇒ 这一组"读后锁存没变"**不可分辨**
            （写回的正是同一个值），所以它不能拿"锁存未改"当证人，分辨只靠 _syncPpu；
    $0040   走 RAM 分支（读回 $ff＝mem[$40&$7ff]）＝探针没把 RAM 算进 io 说法的对照。
  ★对照组第一版写成"同一台机器、同一初始锁存 0x5a"——那两处都不成立：共享一台机器时
  $4016/$4017 的 strobe 移位寄存器与 $2007 的 PPU 内部锁存会在前一次读与后一次读之间互相
  污染；而单摆位分不清"透传锁存"与"恒返回常数"（两个摆位读回同一个值就说明透传说法没证人）。
  ⇒ 这 4 个点留观察的**真正原因**不是"PPU 不可知"，而是 open-bus 锁存＝上一条总线事务的值，
  要判它得把这条历史同时喂进实现②（受限模型）与实现③（闭式律）——82 列里没有"上一条总线
  事务"这一列。这是**候选**，不是既有能力；只改 rdKind 把它当 RAM 判＝假判。

本件四件事：① 现场记账挂钩（含 constVal 透传，见 BODY 注）；② 四条源码形状守卫（PPU 分支条件／
无 case 0x4000／default 返回 dataBus／read() 的 _syncPpu 守卫形状）＋现场一致性判据；③ 文本勘正；
④ **对照组探针入库**（tools/io_latch_probe.js＋evidence/p5c15_add12_probe.txt）——上一批 add11c
刚补过一份"docstring 引用了却从来不存在"的证据件，本件不留第二种形状的同款问题：凡是写进注释的
对照读数，都必须由一份能重跑、断言不过就非零退出的件产出来，而不是由生产者 docstring 转述。
零规则落地：不命名 R-*、Game::tick() 不接线、领域 crate 零改动；观察点数量不变（仍 4 个）。
"""
import hashlib, os, pathlib, subprocess, sys
TOOL = pathlib.Path("tools/arithgrid.js")
GATE = pathlib.Path("tools/.syntax_gate_tmp.js")

E1_OLD = "const MACH=newMachine();"
E1_NEW = r'''const MACH=newMachine();
/* ── 机器侧 io 读记账（G13 的现场证人；add12）───────────────────────────────────
 * 为什么要现场记账而不是读源码：第九段那句"$4000 读 PPU 数据寄存器"当时也有源码依据，而且
 * 那条守卫（_dispatchLoad 里存在 return this._regLoad(addr)）**真的过了**——守卫为真不代表
 * 结论为真，因为 $4000 在 _regLoad 里走的是 default（总线锁存），不是 PPU 分支。
 * 本块只记机器事实，逐址聚合：读了几次、读回值是否＝读前锁存、读操作有没有改锁存、
 * 有没有触发 _syncPpu。范围取整个 io 带 [$2000,$4017]，这样"本通道到底读到过哪些 io 址"
 * 也是读数而不是推测。
 * ★透传 constVal：read(addr,constVal) 的第二个参数是 $8000 段的 PRG 常量口径，包一层若把它
 *   丢了，非 io 段读就换了语义（这会直接改 golden，不是小事）。*/
const IOREAD={}; let IOREAD_SYNC=0;
{ const b=MACH.bus, origRead=b.read, origSync=b._syncPpu;
  b._syncPpu=function(addr){ IOREAD_SYNC++; return origSync.call(this,addr); };
  b.read=function(addr,constVal){
    if(addr<0x2000||addr>0x4017) return origRead.call(this,addr,constVal);
    const lb=this.dataBus, s0=IOREAD_SYNC;
    const v=origRead.call(this,addr,constVal);
    const r=IOREAD[addr]||(IOREAD[addr]={n:0,eq:0,chg:0,sync:0,val:{}});
    r.n++;
    if(v===lb){ r.eq++; }
    if(this.dataBus!==lb) r.chg++;
    if(IOREAD_SYNC>s0) r.sync++;
    r.val[hex(v)]=(r.val[hex(v)]||0)+1;
    return v; }; }'''

E2_OLD = r''' * ★剩下那点属**口径边界**而不是没查：$4000 落在 $2000..$4017，_dispatchLoad() 把它交给
 * _regLoad()＝读 PPU 数据寄存器，值由 PPU 现场决定，而本通道的 82 列里没有任何 PPU 状态。'''
E2_NEW = r''' * ★剩下那点属**口径边界**而不是没查——但本闸门原先给的理由是**错的**，add12 勘正：
 *   原写"$4000 经 _dispatchLoad→_regLoad 读 PPU 数据寄存器，值由 PPU 现场决定"。这句错得隐蔽：
 *   它有源码依据（_dispatchLoad 把 $2000..$4017 交给 _regLoad），G13 那条守卫也真的过了——
 *   ★**守卫为真不代表结论为真**：_regLoad 的 PPU 分支条件是 addr<0x4000，函数里根本没有
 *   case 0x4000，$4000 落到最后的 default:return this.dataBus（源码注释："APU registers are
 *   write-only"）。真正的 PPU 数据寄存器是 $2007，本通道一次也没读到过（读数见闸门文本）。
 *   现场实测：读 $4000 读回的就是**读之前的 CPU 数据总线锁存值**，读操作既不改锁存也不触发
 *   _syncPpu（read() 的守卫 addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017) 把
 *   $4000..$4016 整段排除）。
 *   ⇒ 这 4 点留观察的**真正原因**＝open-bus 锁存是"上一条总线事务"的值，要判它得把这条历史
 *   同时喂进实现②（受限模型）与实现③（闭式律）——82 列里没有"上一条总线事务"这一列。
 *   ★这是候选不是既有能力：只改 rdKind 把它当 RAM 判＝假判，本闸门不接受。
 *   本闸门的 io 说法现在有两层来源：源码形状守卫（下面四条，形状一变即红）＋现场记账一致性
 *   （$4000 每次读都必须"读回＝读前锁存、不改锁存、不同步 PPU"，违反即红）。
 *   ★对照组的可复现件＝tools/io_latch_probe.js，读数原样存 evidence/p5c15_add12_probe.txt
 *   （每址每摆位一台新机器，锁存摆 $5a/$37 两个取值）：$4015 是 APU 状态（bit5 取 dataBus&$20，
 *   但 read() 不写回外部锁存）、$4016/$4017 是 (手柄串位&$1f)|(锁存&$e0) 且 $4017 触发 _syncPpu、
 *   $2000/$2007 是 PPU 口（改锁存＋同步）、$4020 值透传但触发 _syncPpu
 *   ⇒ "锁存"这个说法**不覆盖整段 io**，它只覆盖 _regLoad 落到 default 的那一段。'''

E3_OLD = '''    if(dl.indexOf("return this._regLoad(addr)")<0)
      IBAD.push("_dispatchLoad 里没有 _regLoad＝io-reg 只能留观察这句话没有来源"); } }'''
E3_NEW = '''    if(dl.indexOf("return this._regLoad(addr)")<0)
      IBAD.push("_dispatchLoad 里没有 _regLoad＝io-reg 只能留观察这句话没有来源");
    /* ★add12：上面那条为真**不足以**说"$4000 读的是 PPU 寄存器"——第九段就是这么错的。
     *   下面把 $4000 的真实路径逐条钉住：形状一变，本闸门的说法就没有来源（而不是继续绿着）。*/
    const rl=seg("_regLoad(addr){","_regWrite(addr,value){");
    if(!rl) IBAD.push("_regLoad 函数体定位失败＝$4000 的 io 说法无从核");
    else { if(rl.indexOf("if(addr<0x4000){")<0)
        IBAD.push("_regLoad 的 PPU 分支条件不再是 addr<0x4000＝\\"$4000 不走 PPU 分支\\"这句失效");
      if(rl.indexOf("case 0x4000")>=0)
        IBAD.push("_regLoad 里出现了 case 0x4000＝$4000 有了真寄存器语义，open bus 说法要重写");
      if(rl.indexOf("default: return this.dataBus;")<0)
        IBAD.push("_regLoad 的 default 不再返回 this.dataBus＝\\"读 $4000＝总线锁存\\"没有来源"); }
    if(rd.indexOf("if(addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017)) this._syncPpu(addr);")<0)
      IBAD.push("read() 里 _syncPpu 的守卫形状变了＝\\"读 $4000 不触发 _syncPpu\\"要重核");
    /* 现场一致性：源码形状对了还得机器真的这么走 */
    for(const key of Object.keys(IOREAD)){ const a=Number(key), r=IOREAD[key];
      if(a!==0x4000) continue;
      if(r.eq!==r.n) IBAD.push("$4000 读回值不等于读前总线锁存 "+(r.n-r.eq)+"/"+r.n
        +" 次＝open bus 说法与机器不符");
      if(r.chg) IBAD.push("$4000 的读操作改了总线锁存 "+r.chg+"/"+r.n+" 次");
      if(r.sync) IBAD.push("$4000 的读触发了 _syncPpu "+r.sync+"/"+r.n+" 次＝不该同步 PPU"); }
    if(!IOREAD[0x4000]) IBAD.push("整张网格没读到过 $4000＝io 观察点的记账口径变了（观察域还成立吗）") } }'''

E4_OLD = 'gate("G13-io-domain",IBAD.length===0,'
E4_NEW = 'const R4000=IOREAD[0x4000]||{n:0,eq:0,chg:0,sync:0,val:{}};\ngate("G13-io-domain",IBAD.length===0,'

E5_OLD = '''  +"；逐点 "+IOROWS.map((r)=>"k"+r.k+":$"+r.P).join(" ")
  +"＝io-reg：$4000 经 _dispatchLoad→_regLoad 读 PPU 数据寄存器，本通道 82 列不含 PPU"+
  " ⇒ 按口径留观察（不是没查）"'''
E5_NEW = '''  +"；逐点 "+IOROWS.map((r)=>"k"+r.k+":$"+r.P).join(" ")
  +"＝io-reg：★add12 勘正，$4000 **不是** PPU 数据寄存器（那是 $2007，本通道读到过 "+
  (IOREAD[0x2007]!==undefined?"1":"0")+" 次）：_regLoad 的 PPU 分支条件是 addr<0x4000 且没有"+
  " case 0x4000，$4000 落到 default:return this.dataBus（APU 寄存器只写）⇒ 现场记账 "+R4000.n
  +" 次读 $4000：读回值＝读前总线锁存 "+R4000.eq+"/"+R4000.n+" 次、读操作改锁存 "+R4000.chg
  +" 次、触发 _syncPpu "+R4000.sync+" 次（read() 的守卫把 $4000..$4016 整段排除）；读到的值 "
  +JSON.stringify(R4000.val)+"；本通道读过的 io 址＝"+Object.keys(IOREAD).sort((p,q)=>p-q)
    .map((a)=>"$"+hex4(Number(a))+"×"+IOREAD[a].n+"次").join(" ")
  +" ⇒ 留观察的真正原因＝open-bus 锁存是\\"上一条总线事务\\"的值，判它要同时改实现②与实现③"+
  "（82 列没有这一列），不是 PPU 不可知；只改 rdKind 当 RAM 判＝假判，本闸门不接受"'''

E6_OLD = '''    "io 观察点不打分（add10 起 $0800–$1FFF 已按 &$7ff 当 RAM 镜像进判定域；剩下的 io-reg 那点"
    +"读 PPU 数据寄存器，本通道 82 列不含 PPU 状态＝口径边界）",'''
E6_NEW = '''    "io 观察点不打分（add10 起 $0800–$1FFF 已按 &$7ff 当 RAM 镜像进判定域；剩下的 4 点是 $4000："
    +"参照机 _regLoad 的 PPU 分支条件是 addr<0x4000 且整个函数没有 case 0x4000，$4000 落到"
    +"最后的 default:return this.dataBus ⇒ 读到的是 CPU 数据总线锁存（上一条总线事务的值），"
    +"本通道 82 列没有这一列＝口径边界；★add12 勘正：本条目原先写的是'读 PPU 数据寄存器'，"
    +"那是误读——PPU 数据寄存器是 $2007，本通道读到 0 次，读 $4000 连 _syncPpu 都不触发）",'''

EDITS = [(E1_OLD, E1_NEW), (E2_OLD, E2_NEW), (E3_OLD, E3_NEW), (E4_OLD, E4_NEW), (E5_OLD, E5_NEW), (E6_OLD, E6_NEW)]
def sha(b): return hashlib.sha256(b).hexdigest()
raw = TOOL.read_bytes(); before = sha(raw); src = raw.decode("utf8")
bad = ["锚点命中 %d 次：%s" % (src.count(o), o[:60]) for o, n in EDITS if src.count(o) != 1]
if bad:
    print("PASS1 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS1 ok：%d 处锚点唯一命中" % len(EDITS))
for o, n in EDITS: src = src.replace(o, n)
# 假说法必须从**主张**里彻底消失。但本件要在注释/golden/生产者里**引用**它做勘正记录，
# 所以不能简单禁字符串（那会被自己的引用绊倒＝fix36 那一课的变体）：
#   硬禁＝三处主张形状（它们只可能出现在断言里）；软查＝任何提到"PPU 数据寄存器"的行必须带勘正标记。
HARD = ["_regLoad()＝读 PPU 数据寄存器", "读 PPU 数据寄存器，本通道 82 列不含 PPU",
        "＝io-reg：$4000 经 _dispatchLoad→_regLoad 读 PPU 数据寄存器"]
bad += ["勘正后仍以主张形式存在：%s" % s2 for s2 in HARD if s2 in src]
# 标记判定要往回看若干行：勘正说明是一段多行注释，把"★add12 勘正"写在段首，逐行判会把段内
# 每一行都判成违规（本件第一版就是这样绊倒的，与 fix36 同族）。回溯 10 行仍能保证"远处冒出来
# 的裸主张"被抓——那种情况上下文里不会有勘正痕迹。
LS = src.split("\n")
for i, ln in enumerate(LS):
    if "PPU 数据寄存器" not in ln: continue
    ctx = "\n".join(LS[max(0, i - 10):i + 1])
    if not any(t in ctx for t in ("勘正", "原写", "误读", "add12")):
        bad.append("第 %d 行提到 PPU 数据寄存器而附近没有勘正痕迹：%s" % (i + 1, ln.strip()[:70]))
if src.index("const IOREAD={}") > src.index("function one(ctx)"):
    bad.append("io 记账挂钩装在了 one() 之后＝第一次运行之前没装上")
if "origRead.call(this,addr,constVal)" not in src:
    bad.append("挂钩没透传 constVal（会改 $8000 段读语义，进而改 golden）")
# 相邻字符串字面量（add11b 踩过）：行尾不是 + 结尾而下一行以引号开头。
lines = src.split("\n")
for i in range(len(lines) - 1):
    a, b2 = lines[i].rstrip(), lines[i + 1].strip()
    if a.endswith('"') and not a.endswith('+"') and b2.startswith('"'):
        bad.append("疑似相邻字符串字面量（漏 +）：第 %d/%d 行" % (i + 1, i + 2))
if bad:
    print("PASS2 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS2 ok：假说法清零，挂钩位置/透传正确，无相邻字面量")
out = src.encode("utf8"); after = sha(out); assert after != before
GATE.write_bytes(out)
g = subprocess.run(["node", "--check", str(GATE)], capture_output=True, text=True)
if g.returncode:
    print("语法门 FAIL（正式文件未写）rc=", g.returncode); print(g.stderr[:2500])
    os.remove(GATE); sys.exit(2)
TOOL.write_bytes(out)
assert sha(TOOL.read_bytes()) == after == sha(GATE.read_bytes())
os.remove(GATE)
print("node --check rc= 0  语法门 PASS（临时件已清理）")
print("sha256 改前", before); print("sha256 改后", after)
