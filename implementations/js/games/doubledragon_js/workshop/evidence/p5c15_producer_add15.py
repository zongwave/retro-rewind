#!/usr/bin/env python3
"""add15·G19 证的是**机器那边**的血缘——那这条血缘在模型侧能不能自己算出来？给 G20 量它

上一批把"读回值＝上一条总线事务的值"变成机器闸门，但那条注记同时留了一句话：那 4 个 io 观察点
仍不判，因为"要判它得把这条历史同时喂进实现②与实现③"。这句话当时只是**声称**，没量过——
本批就是去量它，结果发现那句话把缺口说粗了，它其实是**两半**：

  ② 受限模型（execModel）：能算。给它一份最小总线锁存 lastTx（只记"最后一次驱动总线的事务"，
     次序＝取指最后一个操作数字节 → 间接读的指针低/高字节 → 目标读，写在 wr() 之后），
     在 io 栅栏处把 lastTx 交出去——机器在同一次运行的**首次 io 读**上四个点逐点同意。
     ★但栅栏之后模型照旧停住（判定域一致性由 LAWBAD.domain 与 one() 那句 throw 守着，本批不动），
       所以②只覆盖每次运行的首读：4 个点 8 次实读，②能交出的只有 4 次。**这是缺口的第二半**，
       先前那句"喂进②与③"把它盖住了。
  ③ 闭式律（lawRoute）：不能算。它不走指令流，压根没有"总线历史"这个输入——这是第一半，
     本批不硬造（82 列里没有这一列，硬造＝把本带那一项分布当成律）。

⇒ 判定域一字未动（观察仍 4，那 4 点仍不判），本批只把缺口从一句话切成两个可验收的子问题。

G20-io-lineage-model-side 三条判据：
  ① 每个观察点都至少有一次 $4000..$4014 的机器实读，且各点实读次数之和＝G19 的段内读次数
     （观察点与机器事实闭合：谁也不许多出一笔、也不许少一笔）；
  ② 模型侧预测**全部**命中机器实测，且覆盖点数＝观察点数（少了＝模型认不出那条 io 读是哪条指令
     做的 ⇒ 换带之后要红就红，逼下一批补访问次序或明写降级）；
  ③ 绑定表行数＝IO_CASES 数＝OBS_WHY.io（三者必须一路相等＝有一笔观察没进绑定表就是表自己在漏），
     且每一行都是 law 与 model **同时** IOFENCE（判定域没被这批悄悄搬动）。
★反向验证：tools/openbus_lineage_falsify.js 新增 modelLatchLow（把锁存停在指针低字节上）与
  runIoNoReset（逐次清单不清零）两行，两行都必须只红 G20。
零规则落地：不命名 R-*、Game::tick() 不接线、领域 crate 零改动；点行不许变。
"""
import hashlib, os, pathlib, subprocess, sys

TOOL = pathlib.Path("tools/arithgrid.js")
GATE = pathlib.Path("tools/.syntax_gate_tmp.js")
EXPECT_TOOL = "1fa29daacc6582dc3578c03826c89daf69fd098bf692577a27bf1cccbfaeee02"

EDITS = []

EDITS.append(("A1", r'''const IOREAD={}; let IOREAD_SYNC=0;''', r'''const IOREAD={}; let IOREAD_SYNC=0;
/* add15：逐次运行的 io 实读清单（G20 用它把"观察点 ↔ 机器实读 ↔ 模型预测"三样绑在一起）。
 * 与 IOREAD 的分工＝聚合与顺序两件事：IOREAD 逐址求和（G13/G19 用），RUN_IO 保运行内顺序
 * （G20 用）。每次 execMachine 开头清空 ⇒ 一行＝一次运行，这一点是闭合判据的前提。*/
const RUN_IO=[];'''))

EDITS.append(("A2", r'''    const pk=prev.kind+"$"+hex4(prev.addr)+"="+hex(prev.value);''',
 r'''    const pk=prev.kind+"$"+hex4(prev.addr)+"="+hex(prev.value);
    RUN_IO.push({addr:addr,v:v,prev:pk});'''))

EDITS.append(("A3", r'''  IO_K=ctx.k;                    /* io 血缘记账的归属（G19，同一种形状）*/''',
 r'''  IO_K=ctx.k;                    /* io 血缘记账的归属（G19，同一种形状）*/
  RUN_IO.length=0;               /* 一行＝一次运行（G20 的闭合判据靠它）*/'''))

EDITS.append(("A4", r'''  const rdAbs=(at)=>{ if(at>=0x8000) return romAt(ctx,at);
    if(at>=MIRROR_TOP) throw new Error("IOFENCE 模型读到 io 区 $"+hex4(at));
    return ram[at&MIRROR_MASK]; };   /* add10：与参照机 memory.js:67 同式（&$7ff）*/''',
 r'''  /* add15：模型侧的**最小总线锁存**。只管一件事——"最后一次驱动总线的事务"，因为那正是 io 栅栏
   * 处要交出去的东西。次序照参照机记：取指（最后一个操作数字节）→ 间接读的指针低字节 → 指针高字节
   * → 目标读；写事务在 wr() 之后记。★它不是完整总线时序模型，除"栅栏处的上一条"以外不作任何主张。*/
  let lastTx={kind:"none",addr:0,v:0};
  const rdAbs=(at)=>{ if(at>=0x8000){ const v=romAt(ctx,at);
      lastTx={kind:"fetch",addr:at,v:v}; return v; }
    if(at>=MIRROR_TOP) throw Object.assign(new Error("IOFENCE 模型读到 io 区 $"+hex4(at)),
      {ioPred:{addr:at,v:lastTx.v,kind:lastTx.kind,tx:lastTx.addr}});
    const v=ram[at&MIRROR_MASK]; lastTx={kind:"read",addr:at,v:v}; return v; };'''))

EDITS.append(("A5", r'''    if(at<0x100||at>=0x200) stores.push({ea:at,dv:v&0xff}); ram[at]=v&0xff; };''',
 r'''    if(at<0x100||at>=0x200) stores.push({ea:at,dv:v&0xff}); ram[at]=v&0xff;
    lastTx={kind:"write",addr:at,v:v&0xff}; };   /* 写也算一条总线事务（add15）*/'''))

EDITS.append(("A6", r'''    const o=decode(pc); tpath.push(hex4(pc)); pc=(pc+o.len)&0xffff; steps++;''',
 r'''    const o=decode(pc);
    lastTx={kind:"fetch",addr:(pc+o.len-1)&0xffff,v:romAt(ctx,(pc+o.len-1)&0xffff)};
    tpath.push(hex4(pc)); pc=(pc+o.len)&0xffff; steps++;'''))

EDITS.append(("A7", r'''      case 0xb1:{ const base=ram[o.zp]|(ram[(o.zp+1)&0xff]<<8);   /* lda (zp),Y */''',
 r'''      case 0xb1:{ const lo=ram[o.zp]; lastTx={kind:"read",addr:o.zp,v:lo};
        const hi=ram[(o.zp+1)&0xff]; lastTx={kind:"read",addr:(o.zp+1)&0xff,v:hi};
        const base=lo|(hi<<8);   /* lda (zp),Y：指针两格各读一次，次序＝低→高（add15 记账）*/'''))

EDITS.append(("A8", r'''    try{ md=execModel(ctx,ram); }catch(e){ if(/^IOFENCE/.test(e.message)) modelIo=true; else throw e; }''',
 r'''    let mdIoPred=null;
    try{ md=execModel(ctx,ram); }catch(e){ if(/^IOFENCE/.test(e.message)){ modelIo=true;
        mdIoPred=e.ioPred||null; } else throw e; }   /* 栅栏照旧抛，预测只是顺带交出来 */'''))

EDITS.append(("A9", r'''const IO_CASES=[];                /* 每个 io 观察点的 {k,P,cls}：G13 按 P 拆成因 */''',
 r'''const IO_CASES=[];                /* 每个 io 观察点的 {k,P,cls}：G13 按 P 拆成因 */
const IO_LINK=[];                 /* 同一个点的绑定行：机器实读序列＋模型侧预测（G20）*/'''))

EDITS.append(("A10", r'''      IO_CASES.push({k:m.k,P:ram[0x29]|(ram[0x2a]<<8),cls:mm.cls}); } }''',
 r'''      const PP=ram[0x29]|(ram[0x2a]<<8);
      IO_CASES.push({k:m.k,P:PP,cls:mm.cls});
      IO_LINK.push({k:m.k,P:PP,cls:mm.cls,both:lawIo&&modelIo,
        reads:RUN_IO.slice(),pred:mdIoPred}); } }'''))

EDITS.append(("A12", r'''    +"＝G19-io-openbus-lineage（分布与边界都写在那条注记里，本条目只留指针不复述读数）",''',
 r'''    +"＝G19-io-openbus-lineage（分布与边界都写在那条注记里，本条目只留指针不复述读数）；"
    +"★add15 把'判它要喂进实现②与实现③'这句话量成了两个可验收的子问题（②能算出栅栏处的上一条"
    +"事务但栅栏后停住；③根本没有总线历史这个输入）＝G20-io-lineage-model-side，读数在那条注记里",'''))

EDITS.append(("A11", r'''/* ── 落盘：golden ＋闸门文本（add9）''', r'''/* ── G20 观察点 ↔ 机器实读 ↔ 模型侧总线锁存（add15）──────────────────────────────
 * G19 只回答了"机器那边的血缘对不对"。本闸门回答下一个问题：**这条血缘模型侧能不能自己算出来**。
 * 量完的结果是把上一批那句"判它要喂进②与③"切成两半（细节见 execModel 里 lastTx 的注记）：
 *   ② 受限模型能算——最小总线锁存在栅栏处交出"上一条事务"，机器在同一次运行的**首次** io 读上
 *      逐点同意；但栅栏之后它照旧停住（判定域一致性由 LAWBAD.domain 与 one() 那句 throw 守着，
 *      本批一字未动），所以它交不出第二次 io 读的预测，也交不出整点出口码。
 *   ③ 闭式律不能算——lawRoute 不走指令流，没有"总线历史"这个输入；82 列里也没有这一列。
 *      硬把本带那一项分布写成一条律＝把观测带当规则，本闸门不接受。
 * 三条判据＝① 每个观察点都至少有一次 $4000..$4014 实读且各点之和＝G19 段内读次数（闭合）；
 * ② 预测全部命中机器且覆盖点数＝观察点数（少一个＝模型认不出那条 io 是哪条指令做的，宁可红）；
 * ③ 绑定表行数＝IO_CASES＝OBS_WHY.io，且每行都是 law 与 model **同时** IOFENCE（判定域没被搬动）。
 * ★反向验证＝tools/openbus_lineage_falsify.js 的 modelLatchLow／runIoNoReset 两行，各自只红本闸门。*/
const IO2BAD=[]; const IO2ROWS=[]; let IO2SEG=0, IO2PRED=0, IO2HIT=0, IO2READS=0;
const LNTXKIND={};
for(const row of IO_LINK){
  const seg=row.reads.filter((x)=>x.addr>=0x4000&&x.addr<=0x4014);
  IO2READS+=row.reads.length; IO2SEG+=seg.length;
  if(!seg.length) IO2BAD.push("观察点 k"+row.k+" P=$"+hex4(row.P)+" 一次 $4000..$4014 的机器实读都没有"
    +"＝观察点的成因说法与机器事实脱钩（这点的 io 归属要重写）");
  let hit=null;
  if(row.pred){ IO2PRED++; LNTXKIND[row.pred.kind]=(LNTXKIND[row.pred.kind]||0)+1;
    hit=!!(seg.length&&seg[0].v===row.pred.v); if(hit) IO2HIT++;
    if(!hit) IO2BAD.push("模型预测 k"+row.k+" 给 $"+hex(row.pred.v)+"（来自 "+row.pred.kind+" $"
      +hex4(row.pred.tx)+"），机器实读是 "+(seg.length?"$"+hex(seg[0].v):"无")
      +"＝模型以为的上一条事务不是机器的那个"); }
  else IO2BAD.push("观察点 k"+row.k+" P=$"+hex4(row.P)+" 没拿到模型侧预测＝模型认不出这条 io 读是哪条"
    +"指令做的（访问次序要补进 lastTx，或者把这条明确降级成不预测并登记）");
  if(!row.both) IO2BAD.push("观察点 k"+row.k+" 不是 law 与 model 同时 IOFENCE＝判定域被搬动了"
    +"（本批声明：观察点一字未动）");
  IO2ROWS.push({k:row.k,P:hex4(row.P),cls:row.cls,n:seg.length,
    reads:seg.map((x)=>"$"+hex4(x.addr)+"="+hex(x.v)).join(" "),
    pred:row.pred?(row.pred.kind+"$"+hex4(row.pred.tx)+"="+hex(row.pred.v)):"none",
    hit:hit}); }
if(IO2SEG!==LNSEG.n) IO2BAD.push("观察点 io 实读合计 "+IO2SEG+" ≠ G19 段内读次数 "+LNSEG.n
    +"＝有 io 读不属于任何观察点，或者观察点这边少记了一笔（闭合判据：两边必须是同一批读）");
if(IO_LINK.length!==IO_CASES.length)
  IO2BAD.push("绑定表 "+IO_LINK.length+" 行 ≠ 观察点 "+IO_CASES.length+" 个＝有一笔观察没进表，表自己在漏");
if(IO_CASES.length!==(OBS_WHY.io||0))
  IO2BAD.push("观察点 "+IO_CASES.length+" 个 ≠ io 归属计数 "+(OBS_WHY.io||0)
    +"＝观察原因的口径分家（fix39 同族：两条计数路径必须撞上）");
gate("G20-io-lineage-model-side",IO2BAD.length===0,
  "观察点 ↔ 机器实读 ↔ 模型锁存（add15）：绑定 "+IO_LINK.length+" 行，逐行 "
  +IO2ROWS.map((r)=>"k"+r.k+":$"+r.P+" 实读"+r.n+"["+r.reads+"] 模型"+r.pred
    +(r.hit===null?"(无预测)":(r.hit?"(命中首读)":"(不命中)"))).join(" ")
  +"；★实读合计 "+IO2SEG+" 次必须＝G19 段内读次数 "+LNSEG.n+"（观察点与机器事实闭合：谁也不许多一笔"
  +"或少一笔；io 带整段 [$2000,$4017] 实读 "+IO2READS+" 次一并公开）"
  +"；模型侧 "+IO2HIT+"/"+IO2PRED+" 命中机器首读，上一条事务种类 "+JSON.stringify(LNTXKIND)
  +"；★覆盖率是判据，但覆盖**次数**不是全部：模型在栅栏处停住，所以一次运行有几次 io 读它就只交"
  +"出第一次的预测——本带 "+IO_LINK.length+" 个点共 "+IO2SEG+" 次实读，模型只覆盖 "+IO2PRED+" 次，"
  +"剩下那半与「闭式律没有总线历史输入」这一半一起＝那 4 点仍不判的确切原因，两半都不许说成已完成"
  +"；★判定域一字未动：观察 "+obsOnly+" 点（io 归属 "+(OBS_WHY.io||0)+"），每行都是 law 与 model"
  +" 同时 IOFENCE；本闸门不搬观察点，只把缺口切成两个可验收的子问题"
  +"；违例 "+IO2BAD.length+" "+JSON.stringify(IO2BAD));

''' + r'''/* ── 落盘：golden ＋闸门文本（add9）'''))


def sha(b):
    return hashlib.sha256(b).hexdigest()

raw = TOOL.read_bytes()
before = sha(raw)
if before != EXPECT_TOOL:
    print("工具改前哈希不等于 EXPECT_TOOL＝本件没接在 add14 入库态上跑（生产者不幂等）。"
          "\n  期望", EXPECT_TOOL[:8], "\n  实得", before[:8])
    sys.exit(1)
src = raw.decode("utf8")
bad = []
for tag, o, n in EDITS:
    if src.count(o) != 1:
        bad.append("%s 锚点命中 %d 次：%s" % (tag, src.count(o), o[:70]))
if src.count("io 归属计数") > 1:
    bad.append("G20 注记似乎被插了两次")
if bad:
    print("PASS1 FAIL")
    for x in bad:
        print("  ", x)
    sys.exit(1)
print("PASS1 ok：%d 处锚点各唯一命中" % len(EDITS))
for tag, o, n in EDITS:
    src = src.replace(o, n)

# ── PASS2：本件的缺陷形状＝"声称能算却没量"＋"覆盖率当全部"＋"判定域被悄悄搬动" ─────────
for need in ("const RUN_IO=[];", "RUN_IO.length=0;", "RUN_IO.push({addr:addr,v:v,prev:pk});",
             "let lastTx={kind:\"none\",addr:0,v:0};", "lastTx={kind:\"write\",addr:at,v:v&0xff};",
             "lastTx={kind:\"read\",addr:(o.zp+1)&0xff,v:hi};", "ioPred:{addr:at,v:lastTx.v",
             "mdIoPred=e.ioPred||null;", "IO_LINK.push({k:m.k,P:PP,cls:mm.cls,both:lawIo&&modelIo"):
    if need not in src:
        bad.append("缺 %s：记账／锁存／预测／绑定没落地" % need)
if src.count('gate("G20-io-lineage-model-side"') != 1:
    bad.append("G20 登记条数不是 1（%d）" % src.count('gate("G20-io-lineage-model-side"'))
for need in ("IO2SEG!==LNSEG.n", "IO2HIT+\"/\"+IO2PRED", "!row.both", "LNTXKIND[row.pred.kind]",
             "IO2READS+=row.reads.length"):
    if need not in src:
        bad.append("缺 %s：G20 的一条判据没落地" % need)
for banned in ('"4/4"', '"8 次"', '"8/8"'):
    if banned in src:
        bad.append("出现了写死的读数 %s（覆盖与次数一律由读数现算）" % banned)
if "覆盖" not in src or "栅栏" not in src:
    bad.append("G20 注记里没写清'栅栏处停住'这个覆盖边界")
if "const lastTx" in src:
    bad.append("lastTx 被写成 const（每轮都要换，const 会让第一次之后不再更新——正是本批要防的形状）")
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
print("PASS2 ok：记账／锁存／预测／绑定都在，G20 三条判据落地，无写死读数，无相邻字面量")

out = src.encode("utf8")
after = sha(out)
assert after != before
GATE.write_bytes(out)                      # ★先过语法门再写盘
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
print("下一步：跑工具（应 21 条全 PASS）→ 点行 cmp → 扩跑反向验证 → 重建证据闸门文本 → 更新清单")
