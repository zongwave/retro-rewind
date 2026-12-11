#!/usr/bin/env python3
"""add14·G13 里那句"读回值＝上一条总线事务的值"只是一句 prose——给它一条独立口径的机器闸门

G13 已经绿了很久，可它的 io 现场判据比的是**读回值＝机器自己的 dataBus**：拿被检对象自己的
状态当依据。第九段那个教训（"守卫为真不代表结论为真"）在这里的孪生形状就是**锁存为真不代表
血缘为真**——dataBus 恰好等于读回值，并不证明那个值真的来自"上一条总线事务"。
⇒ 本件加 G19-io-openbus-lineage：挂钩自己按**事务流**复算（写事务、非 io 段读、io 段读各算
   一条事务，值取该事务驱动到总线上的那个字节），io 段读之前取快照，读回来跟复算值比。

四处改动：
  ① io 挂钩扩展：早退分支（非 io 段读）**也记账**——那才是绝大多数"上一条事务"（取指、零页、
     RAM 镜像）；原样 `return origRead.call(...)` 就是不记账。另加 write 包装与 LASTCNT。
     ★值取**调用后的 dataBus**，不取 read() 返回值：memory.js 的 $4015 分支明确"doesn't update
       the external data bus"，取返回值＝把内部读当成驱动过总线（这条依据另上一条源码形状守卫）。
  ② execMachine 里给 io 记账归上成员（IO_K=ctx.k，与 G14 的 EA_K 同一形状）。
  ③ G19：复算＝读回（8/8 那一列由读数现算）＋ 归属集合恒等恰为 k1..k4 且求和＝段内读次数
     （fix39 同族的"两条计数路径必须撞上"）＋ 挂钩两类计数都不为零（挂钩自己是不是死的）＋
     至少一条证人的上一条事务落在 io 带之外（早退分支被改回不记账时，这一条会红）。
  ④ head.notJudged 的 io 条目加一个**指针**（指向 G19），不复述读数——同一个说法有两份数字，
     就是 add13 刚清掉的那个形状。

★零观察点搬迁：那 4 点仍不判（末行"观察="一列不变），点行不许变；要判仍得把这条历史同时喂进
  实现②与实现③（82 列没有这一列）。本件零规则落地：不命名 R-*、Game::tick() 不接线、领域 crate 零改动。
★反向验证不是转述：tools/openbus_lineage_falsify.js（入库可复现件，每种错法各起一台机器跑，
  断言不过非零退出），读数存 evidence/p5c15_add14_falsify.txt。
"""
import hashlib, os, pathlib, subprocess, sys

TOOL = pathlib.Path("tools/arithgrid.js")
GATE = pathlib.Path("tools/.syntax_gate_tmp.js")
EXPECT_TOOL = "9ad9824befe9d957bdcc14c0b5ed5e7f8a1bdd84299f3eb09d5e7e4c0c6b8f38"

S1_OLD = r'''const IOREAD={}; let IOREAD_SYNC=0;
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

S1_NEW = r'''const IOREAD={}; let IOREAD_SYNC=0;
/* add14：上一条总线事务的账（G19 的证人来源）。为什么不直接读 dataBus——G13 已经在比
 * "读回值＝dataBus"，那还是拿被检对象自己的状态当依据；G19 换一个独立口径：挂钩按事务流
 * 复算一份，写事务、非 io 段读、io 段读各算一条，值取该事务**驱动到总线上的那个字节**。
 * ★值取**调用之后的 dataBus**，不取 read() 的返回值：memory.js 的 read() 在 $4015 那条分支上
 *   明确不写回外部锁存，两者在那个址上不同；取返回值＝把一次内部读当成"驱动过总线"。
 * ★早退分支也必须记账：非 io 段读（取指、零页、RAM 镜像）恰恰是绝大多数"上一条事务"，
 *   原样写 `return origRead.call(...)` 就是不记账，血缘从此没有上一条。
 * ★LASTCNT 是对仪器自己的检查：某一类为零＝挂钩是死的（CPU 换了引用方式／包装被删），
 *   那时"血缘"全是空谈 ⇒ G19 会红，不会绿着骗人。
 * ★仍要透传 constVal（见 add12 注记）：丢了它非 io 段读就换了语义，会直接改 golden。*/
const LASTTX={kind:"none",addr:0,value:0}; const LASTCNT={write:0,read:0}; let IO_K=null;
{ const b=MACH.bus, origRead=b.read, origSync=b._syncPpu, origWrite=b.write;
  b._syncPpu=function(addr){ IOREAD_SYNC++; return origSync.call(this,addr); };
  b.write=function(addr,value){ const v=origWrite.call(this,addr,value);
    LASTTX.kind="write"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.write++;
    return v; };
  b.read=function(addr,constVal){
    if(addr<0x2000||addr>0x4017){ const v=origRead.call(this,addr,constVal);
      LASTTX.kind="read"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.read++;
      return v; }
    const lb=this.dataBus, s0=IOREAD_SYNC;
    const prev={kind:LASTTX.kind,addr:LASTTX.addr,value:LASTTX.value};
    const v=origRead.call(this,addr,constVal);
    const r=IOREAD[addr]||(IOREAD[addr]={n:0,eq:0,chg:0,sync:0,val:{},prev:{},ks:{},bad:0});
    r.n++;
    if(v===lb){ r.eq++; }
    if(this.dataBus!==lb) r.chg++;
    if(IOREAD_SYNC>s0) r.sync++;
    r.val[hex(v)]=(r.val[hex(v)]||0)+1;
    const pk=prev.kind+"$"+hex4(prev.addr)+"="+hex(prev.value);
    r.prev[pk]=(r.prev[pk]||0)+1;
    r.ks["k"+IO_K]=(r.ks["k"+IO_K]||0)+1;
    if(v!==prev.value) r.bad++;      /* ★比的是复算值；比 dataBus 的那一条是 G13 的 eq */
    LASTTX.kind="read"; LASTTX.addr=addr; LASTTX.value=this.dataBus&0xff; LASTCNT.read++;
    return v; }; }'''

S2_OLD = r'''  EA_K=ctx.k;                    /* 变址记账的归属（G14）*/'''
S2_NEW = r'''  EA_K=ctx.k;                    /* 变址记账的归属（G14）*/
  IO_K=ctx.k;                    /* io 血缘记账的归属（G19，同一种形状）*/'''

S3_OLD = r'''/* ── 落盘：golden ＋闸门文本（add9）'''

S3_NEW = r'''/* ── G19 io 开总线的**血缘**：读回值＝上一条总线事务的值（add14）───────────────────
 * G13 绿了不等于这句话有依据。G13 的 io 现场判据比的是"读回值＝机器自己的 dataBus"＝拿被检
 * 对象自己的状态当依据；本闸门换一个独立口径——挂钩按事务流复算（见上面 io 挂钩的注记），
 * io 段读之前先取快照，读回来跟快照里复算的值比。
 * ★两条通道不是一条：把复算故意写成 prev.value+1，G13 仍全绿而本闸门红。这不是设想——
 *   tools/openbus_lineage_falsify.js 是入库可复现件（每种错法各起一台机器跑完，断言不过非零退出），
 *   读数原样存 evidence/p5c15_add14_falsify.txt。
 * ★四条判据各挡一种空转：① 复算＝读回；② 归属键集合恒等（恰为 k1..k4、求和＝段内读次数＝
 *   fix39 那两条计数路径必须撞上）；③ 挂钩两类计数都不为零（仪器自己是不是死的）；
 *   ④ 至少一条证人的上一条事务落在 io 带之外——挡的是"事务流里其实只剩 io 读自己"这种退化：那种
 *     "上一条"只是前一次 io 读，跟"上一条总线事务"不是一回事，光看①未必看得见。反向验证的
 *     nonIoNoAccount 一行是这条的证人（每行红的原因由 G19 注记自己印，本注释不复述哪条触发）。
 * ★边界，不许顺嘴说过头：本闸门证的是**血缘关系**，不是把 io 观察点搬进判定域——那 4 点仍然
 *   不判（末行"观察="一列没变），要判仍得把这条历史同时喂进实现②与实现③（82 列没有这一列）。*/
const LNBAD=[]; const LNSEG={n:0,bad:0}; const LNPREV={}; const LNKIND={}; const LNK={};
for(const key of Object.keys(IOREAD)){ const a=Number(key), r=IOREAD[key];
  if(a<0x4000||a>0x4014) continue;
  LNSEG.n+=r.n; LNSEG.bad+=r.bad;
  for(const p of Object.keys(r.prev)){ const c=r.prev[p]; LNPREV[p]=(LNPREV[p]||0)+c;
    const kd=p.slice(0,p.indexOf("$")); LNKIND[kd]=(LNKIND[kd]||0)+c; }
  for(const kk of Object.keys(r.ks)) LNK[kk]=(LNK[kk]||0)+r.ks[kk]; }
if(!LNSEG.n) LNBAD.push("$4000..$4014 一次都没读到＝一条血缘证人也没有：本闸门空转（缺席不能当判据）");
if(LNSEG.bad) LNBAD.push("事务流复算的上一条总线事务值与实际读回值不符 "+LNSEG.bad+"/"+LNSEG.n
  +" 次＝\"读回值＝上一条总线事务的值\"这句话与机器不符");
if(LNPREV["none$0000=00"]) LNBAD.push("有 "+LNPREV["none$0000=00"]
  +" 条 io 读之前事务流还是空的（kind=none）＝没有上一条事务可谈，复算无从谈起");
{ let outBand=0;
  for(const p of Object.keys(LNPREV)){ const kd=p.slice(0,p.indexOf("$"));
    if(kd==="none") continue;   /* ★none 不是事务（上面另有一条专门挡它），拿它凑"带外证人"＝假过门 */
    const a=parseInt(p.slice(p.indexOf("$")+1,p.indexOf("=")),16);
    if(!(a>=0x4000&&a<=0x4017)) outBand+=LNPREV[p]; }
  if(!outBand) LNBAD.push("没有一条血缘证人的上一条事务落在 io 带之外＝事务流里只剩 io 读自己"
    +"（取指／零页／镜像读／写全没记账，那种『上一条』只是前一次 io 读，不是上一条总线事务）"); }
if(!LASTCNT.read||!LASTCNT.write) LNBAD.push("事务流挂钩有一类是死的：read 记 "+LASTCNT.read
  +" 条、write 记 "+LASTCNT.write+" 条（任一类为零＝包装被删或 CPU 换了引用方式，血缘全是空谈）");
{ const want=["k1","k2","k3","k4"];
  for(const kk of Object.keys(LNK)) if(!want.includes(kk))
    LNBAD.push("血缘证人归属出现非成员键 "+kk+"＝IO_K 没归上（归属挂钩漏了某条执行路径）");
  for(const kk of want) if(!LNK[kk])
    LNBAD.push("成员 "+kk+" 在 $4000..$4014 一条血缘证人也没有＝本闸门对它空转");
  const lnSum=Object.keys(LNK).reduce((s2,kk)=>s2+LNK[kk],0);
  if(lnSum!==LNSEG.n) LNBAD.push("归属求和 "+lnSum+" ≠ 段内读次数 "+LNSEG.n
    +"＝两条计数路径分家（有一条读没归上，或被归了两次）"); }
{ const rsrc=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
  if(rsrc.indexOf("else if(addr===0x4015){")<0)
    LNBAD.push("memory.js 的 $4015 分支形状变了＝\"值要取调用后的 dataBus、不能取 read() 返回值\""
      +"这条记账依据要重核"); }
/* ★"本带血缘单一"这句话由分布现算：分布不再是那一项，句子自动不再印——读数不写死。*/
const LN_SOLO=(Object.keys(LNPREV).length===1&&LNPREV["read$002a=40"]===LNSEG.n);
gate("G19-io-openbus-lineage",LNBAD.length===0,
  "io 开总线的血缘（add14）：挂钩按事务流复算\"上一条总线事务的值\"（写事务在 write() 之后记，"
  +"非 io 段读在早退分支里也记——那才是绝大多数上一条事务），$4000..$4014 每次读先取快照再比："
  +"复算值＝实际读回值 "+(LNSEG.n-LNSEG.bad)+"/"+LNSEG.n+" 次；挂钩自计事务条数 "
  +JSON.stringify(LASTCNT)+"（任一类为零即红＝先怀疑仪器而不是相信结论）"
  +"；上一条事务分布 "+JSON.stringify(LNPREV)+"，按事务种类 "+JSON.stringify(LNKIND)
  +"，按成员归属 "+JSON.stringify(LNK)+"（判据＝归属键集合恰为 k1..k4，且求和＝段内读次数）"
  +(LN_SOLO?"；本带血缘单一（这句由上面那项分布现算，分布一变即不再印）：每条 io 读的上一条事务"
    +"都是同一条零页读，也就是产生这个 io 址的那条间接读刚把流指针 $29:$2A 的高字节搬上总线"
    +"⇒ 读回来的那个字节是**指针高字节**，不是任何外设驱动的值；本闸门不写死这个地址与值":"")
  +"；★与 G13 的分工：G13 比\"读回值＝机器自己的 dataBus\"（被检对象自己的状态），本闸门比事务流"
  +"复算（独立口径）——故意把复算写成 prev.value+1 时 G13 仍全绿而本闸门红；错法清单的可复现件"
  +"＝tools/openbus_lineage_falsify.js，读数＝evidence/p5c15_add14_falsify.txt（本注记不复述读数）"
  +"；★边界：本闸门只证血缘，不搬观察点——那 4 点仍不判（末行 观察= 一列未变），要判仍得把这条"
  +"历史同时喂进实现②与实现③（82 列没有\"上一条总线事务\"这一列）"
  +"；违例 "+LNBAD.length+" "+JSON.stringify(LNBAD));

''' + S3_OLD

S4_OLD = r'''    +"两个数都由现场记账打印）",'''
S4_NEW = r'''    +"两个数都由现场记账打印）；★add14：\"上一条总线事务的值\"这句血缘说法另有独立口径的机器证人"
    +"＝G19-io-openbus-lineage（分布与边界都写在那条注记里，本条目只留指针不复述读数）",'''


def sha(b):
    return hashlib.sha256(b).hexdigest()

raw = TOOL.read_bytes()
before = sha(raw)
if before != EXPECT_TOOL:
    print("工具改前哈希不等于 EXPECT_TOOL＝本件没接在 add13 入库态上跑（生产者不幂等，锚点是改前形状）。"
          "\n  期望", EXPECT_TOOL[:8], "\n  实得", before[:8])
    sys.exit(1)
src = raw.decode("utf8")

bad = []
for tag, o in (("S1", S1_OLD), ("S2", S2_OLD), ("S3", S3_OLD), ("S4", S4_OLD)):
    if src.count(o) != 1:
        bad.append("%s 锚点命中 %d 次：%s" % (tag, src.count(o), o[:70]))
# ★锚点必须落在行首：S3 是"整行注释的开头"，插在它前面才在函数之外
if src.index(S3_OLD) and src[src.index(S3_OLD) - 1] != "\n":
    bad.append("S3 锚点不在行首＝插入点会落在别的语句中间")
if bad:
    print("PASS1 FAIL")
    for x in bad:
        print("  ", x)
    sys.exit(1)
print("PASS1 ok：四处锚点各唯一命中，S3 锚点在行首")

src = src.replace(S1_OLD, S1_NEW).replace(S2_OLD, S2_NEW)
src = src.replace(S3_OLD, S3_NEW).replace(S4_OLD, S4_NEW)

# ── PASS2：本件的缺陷形状＝"说法比判据跑得快"＋"读数写死"＋"挂钩自己死了没人发现" ─────
if "if(addr<0x2000||addr>0x4017) return origRead.call(this,addr,constVal);" in src:
    bad.append("早退分支还是原样不记账＝事务流缺了绝大多数上一条事务，G19 的\"血缘\"是空的")
for need in ("LASTCNT.write++", "LASTCNT.read++", "IO_K=ctx.k;", 'r.ks["k"+IO_K]',
             "if(v!==prev.value) r.bad++;"):
    if need not in src:
        bad.append("缺 %s：记账／归属／复算没落地" % need)
if src.count('gate("G19-io-openbus-lineage"') != 1:
    bad.append("G19 登记条数不是 1（%d）" % src.count('gate("G19-io-openbus-lineage"'))
for need in ('"k1","k2","k3","k4"', "lnSum!==LNSEG.n", "!LASTCNT.read||!LASTCNT.write", "outBand",
             'if(kd==="none") continue;'):
    if need not in src:
        bad.append("缺 %s：G19 的一条防空转判据没落地" % need)
# 写死读数的形状：单一血缘那句话必须由 LN_SOLO 现算，且那句里不许出现具体次数
if src.count('LNPREV["read$002a=40"]') != 1:
    bad.append("单一血缘那句话没由分布现算（LNPREV[\"read$002a=40\"] 出现 %d 次）"
               % src.count('LNPREV["read$002a=40"]'))
# ★槛的形状＝"结论写在字符串里却不由读数条件化"：注释里提这句话是允许的（它正是解释机制的），
#   所以只查注记里那句以"；本带血缘单一"开头的**结论**是否挂在 LN_SOLO 上。
for i, line in enumerate(src.split("\n")):
    if "\uff1b本带血缘单一" in line and "LN_SOLO" not in line:
        bad.append("第 %d 行的\u201c本带血缘单一\u201d结论没挂在分布条件 LN_SOLO 上＝写死的读数" % (i + 1))
if "观察=" not in src:
    bad.append("末行的 观察= 列不见了（本件不许动观察点归属）")
if "PPU 数据寄存器" in S1_NEW + S3_NEW + S4_NEW:
    bad.append("新块里出现\"PPU 数据寄存器\"却没带勘正标记＝把 add12 勘正过的假说法又抄回来")
lines = src.split("\n")
for i in range(len(lines) - 1):
    a, b2 = lines[i].rstrip(), lines[i + 1].strip()
    if a.endswith('"') and not a.endswith('+"') and b2.startswith('"'):
        bad.append("疑似相邻字符串字面量（漏 +）：第 %d/%d 行" % (i + 1, i + 2))
if bad:
    print("PASS2 FAIL")
    for x in bad:
        print("  ", x)
    sys.exit(1)
print("PASS2 ok：早退分支记账／归属／复算／四条防空转判据都在，单一结论由分布现算，无相邻字面量")

out = src.encode("utf8")
after = sha(out)
assert after != before
GATE.write_bytes(out)                      # ★先过语法门再写盘（清单第十段那条守卫的由来）
g = subprocess.run(["node", "--check", str(GATE)], capture_output=True, text=True)
if g.returncode:
    print("语法门 FAIL（正式文件未写）rc=", g.returncode)
    print(g.stderr[:3000])
    os.remove(GATE)
    sys.exit(2)
TOOL.write_bytes(out)
assert sha(TOOL.read_bytes()) == after == sha(GATE.read_bytes())
os.remove(GATE)
print("node --check rc= 0  语法门 PASS（临时件已清理）")
print("工具 sha256 改前", before)
print("工具 sha256 改后", after)
print("下一步：重跑 node tools/arithgrid.js（应为 20 条全 PASS）→ 点行 cmp → 重建证据闸门文本 → "
      "跑 tools/openbus_lineage_falsify.js")
