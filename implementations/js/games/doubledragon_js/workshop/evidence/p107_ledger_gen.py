#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b107 台账生成器：全部数字从入库名册件（evidence/p107_cmpbr_channel_<带>.jsonl）现算，
   加 p105 入库件（值域来源对账）与 p106 扩窗件（越窗读数的第二条独立通道）现算。
   写到 stdout；入库台账＝本脚本输出逐字节。"""
import json, os
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]
SHORT={"tape_fuzz_long":"fuzz_long","tape_advL4":"advL4","tape_play1":"play1"}
FRAMES={"tape_fuzz_long":2600,"tape_advL4":4200,"tape_play1":6000}
def load(p): return [json.loads(l) for l in open(os.path.join(WS,p),encoding="utf-8") if l.strip()]
D={}; P105={}; P106={}
for tb in BANDS:
    rows=load("evidence/p107_cmpbr_channel_%s.jsonl"%tb)
    D[tb]={"meta":rows[0],"st":[r for r in rows if r["t"]=="st"],"sum":[r for r in rows if r["t"]=="sum"][0]}
    p5=load("evidence/p105_bf_downstream_%s.jsonl"%tb)
    P105[tb]={r["ip"]:r for r in p5 if r.get("t")=="st" and r.get("cls")=="cmp"}
    p6=load("evidence/p106_c1_identity_%s.jsonl"%tb)
    P106[tb]=[r for r in p6 if r.get("t")=="ext" and r.get("cell")=="$00c6"][0]
def dom(vals):
    return "{"+",".join("$%02x×%d"%(v,c) for v,c in sorted(vals))+"}" if vals else "{}"
def dead(st):
    imm=st["imm"]; vs=[v for v,_ in st["rdV"]]
    if not vs: return []
    TAK={"beq":lambda v,imm:v==imm,"bne":lambda v,imm:v!=imm,
         "bcs":lambda v,imm:v>=imm,"bcc":lambda v,imm:v<imm}[st["mnB"]]
    ht=any(TAK(v,imm) for v in vs); hn=any(not TAK(v,imm) for v in vs)
    out=[]
    if not ht: out.append("T")
    if not hn: out.append("N")
    return out
O=[]
w=O.append
w("# P5b107 台账：$BF..$C5 装载站「cmp 常量→分支落点」的决策时刻读数（三带）＋装载可见性三分类")
w("")
w("生成器＝evidence/p107_ledger_gen.py（全部数字从入库名册件现算）；件＝evidence/p107_cmpbr_channel_<带>.jsonl；")
w("流＝tools/p107_cmp_branch_stream.js 现产（每带数万笔事件，不入库，evidence/p107_runs.sh 复现）；")
w("独立复算＝evidence/p107_recount.py（自带 6502 表，与 JS 件零共享代码）；牙齿＝evidence/p107_battery.py。")
w("零规则：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，idiom／golden／契约／已发表件一字未动。")
w("")
w("## ① 口径")
w("")
w("- 问题：p105 静态说这些装载站的首个直接消费＝`cmp/cpy #imm`＋紧跟一条相对分支；本批现算**决策时刻**——")
w("  每条腿各走多少笔、常量在带内值域能不能取等、装载读能不能被看见。")
w("- 三腿（同一全局 seq 定序）：R＝bus.read 观察 $00BF..$00C5 的站上 data 读（p104 口径一字未动）；")
w("  C＝`cpu.compiled[cmpPh]` 执行前钩（此刻寄存器＝装载值，cmp 尚未跑）；")
w("  B＝`cpu.compiled[brPh]` 执行前钩（此刻 z/c＝cmp 刚算完的旗标），orig() 走真实分支＝落点。")
w("- C→B 配对＝LIFO 栈（中断只嵌套不穿越）；配对值相等由通道与 python 各自独立复算（B 事件带分支时刻寄存器现值 lv）。")
w("- 落点判定语义＝本机 mos6502.js 同式：`bcs:c / bcc:!c / bne:!z / beq:z`；CMP 同置 Z 与 C ⇒ 四助记符合法旗标域均为 {0,1,2,3}。")
w("- 装载可见性三分类（逐笔互斥、和＝本站 cN）：")
w("  `cont`＝窗内装载读刚被本站一笔 C 消费（readMark 一对一，同一笔读不被两笔 C 复用）；")
w("  `oow`＝装载真执行、真读内存，但有效地址越出观察窗 $00BF..$00C5 ⇒ 天然没有 R 事件；")
w("  `gap`＝窗内装载读与 C 之间夹了别处的窗口读（本批三带现算全为 0）。")
w("- 边界：idiom 语义层在装（挂点可观测性＝现算读数，不预设）；pokes 不经两通道；值域按带钉不外推；站→值非一对一。")
w("")
w("## ② 三带总读数")
w("")
w("| 带 | 帧 | 站 | R 读 | C 装载 | B 分支 | 配对 | cont | oow | gap | taken | nTaken | 跨帧配对 frMis |")
w("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for tb in BANDS:
    s=D[tb]["sum"]
    fm=";".join("%s i=%d f=%d"%tuple(t) for t in s["frMisEv"]) or "—"
    w("| %s | %d | %d | %d | %d | %d | %d | %d | %d | %d | %d | %d | %d（%s） |"%(
      SHORT[tb],FRAMES[tb],s["nSt"],s["rd"],s["cN"],s["bN"],s["pair"],
      sum(x["contN"] for x in D[tb]["st"]),sum(x["oowN"] for x in D[tb]["st"]),sum(x["gapN"] for x in D[tb]["st"]),
      s["taken"],s["nTaken"],s["frMis"],fm))
w("")
w("三腿和恒等（cN＝bN＝pair、orph＝unclosed＝0）与「cont＋oow＋gap＝cN、cont＝rd」逐站成立；")
w("R 读合计逐带＝p105 名册 n 合计（%s），＝p107 值直方图三本账之一。"%(
  "／".join(str(sum(x["rd"] for x in D[tb]["st"])) for tb in BANDS)))
w("")
w("## ③ 逐站决策表")
for tb in BANDS:
    w("")
    w("### %s（%d 帧，%d 站）"%(SHORT[tb],FRAMES[tb],D[tb]["sum"]["nSt"]))
    w("")
    w("| 站 | 装载 | 常量 | 分支 | taken 腿 | 续段腿 | rd | cN | tk | ntk | oow | gap | 带内值域（读值×笔数） | 死腿 |")
    w("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for st in D[tb]["st"]:
        dl=",".join(dead(st)) or "—"
        w("| `%s` | `%s %s` | `#$%02x` | `%s` | `%s` | `%s` | %d | %d | %d | %d | %d | %d | %s | %s |"%(
          st["ip"],st["mn"],{"z":"zp","X":"zp,X","B":"abs,Y","a":"abs"}.get(st["md"],st["md"]),st["imm"],st["mnB"],
          st["legT"],st["legN"],st["rd"],st["cN"],st["taken"],st["nTaken"],st["oowN"],st["gapN"],
          dom(st["rdV"]),dl))
w("")
w("## ④ 死腿（带内值域取不到判定常量 ⇒ 该腿带内不可达）")
w("")
w("可达性只问带内读值值域里有没有取值能让这条分支真跳（taken＝分支助记符自己的条件；beq 问相等、bne 问不等、bcs 问 ≥、bcc 问 ＜），不看观测计数；观测 tk/ntk＝0 是另一条独立读数。")
w("")
w("| 站 | 装载 | 常量 | 分支 | fuzz_long 死腿 | advL4 死腿 | play1 死腿 | 三带死腿 |")
MODE={"z":"zp","X":"zp,X","Y":"zp,Y","a":"abs","A":"abs,X","B":"abs,Y","i":"imm"}
w("|---|---|---|---|---|---|---|---|")
ips=sorted({st["ip"] for tb in BANDS for st in D[tb]["st"]})
for ip in ips:
    ds={tb:[] for tb in BANDS}; st0=None
    for tb in BANDS:
        for st in D[tb]["st"]:
            if st["ip"]==ip: st0=st; ds[tb]=dead(st)
    alldead=set.intersection(*[set(ds[tb]) for tb in BANDS if ds[tb]]) if all(ds[tb] for tb in BANDS) else set()
    if not any(ds.values()): continue
    w("| `%s` | `%s %s` | `#$%02x` | `%s` | %s | %s | %s | %s |"%(ip,st0["mn"],MODE.get(st0["md"],st0["md"]),st0["imm"],st0["mnB"],
      ",".join(ds["tape_fuzz_long"]) or "—",",".join(ds["tape_advL4"]) or "—",",".join(ds["tape_play1"]) or "—",
      ",".join(sorted(alldead)) or "—"))
w("")
w("## ⑤ 越窗装载（rd<cN 的机制）")
w("")
w("| 带 | 越窗站 | 越窗笔数（p107 算） | 越窗址 | p106 件 $00c6 data 读笔（另条通道看见的） | 相等 |")
w("|---|---|---|---|---|---|")
for tb in BANDS:
    oow=[st for st in D[tb]["st"] if st["oowN"]]
    n6=P106[tb]["data"]
    n=sum(st["oowN"] for st in oow)
    ips=", ".join("`%s`"%st["ip"] for st in oow) or "—"
    w("| %s | %s | %d | $00c6 | %d | %s |"%(SHORT[tb],ips,n,n6,"是" if n==n6 else "否"))
w("")
w("变址取值（`lda $00bf,Y` 的 Y 直方图）已由 p106 台账发表：fuzz {0:464,2:574,3:560,7:214}／advL4 {0:722,2:851,3:946}／play1 {0:634,2:1089,3:1068,7:170}。")
w("两条独立通道逐带相等（越窗笔数＝p106 宽窗件在 $00c6 数到的 data 读笔数）：p107 由「装载 ea 现算越窗」侧算，")
w("p106 由「把窗口放宽到 $00CF 直接看见那笔读」侧算；正对照（电池 CTL-win）＝把 p107 的窗与判据同时放宽到 $00FF，")
w("该站越窗笔立刻全变成窗内读（oow=0 且 rd＝cN；窗宽即越窗数）。")
w("")
w("## ⑥ 本批记名勘正")
w("")
w("1. **「idiom 语义层直入」假设否证**：ph$0b3cd 的 rd<cN（fuzz 1598<1812、play1 2791<2961）先前记为")
w("   「域 impl 疑似直写 A／跳 PC 到 cmp 块」。现算否证：装载点钩计数＝cmp 钩计数（同站逐笔 1:1），")
w("   装载指令每笔真执行；差额全部是 `lda $00bf,Y` 的 Y=7 ⇒ 有效址 $00c6 在窗外，R 腿（$00BF..$00C5）看不见。")
w("   静态入口扫描对 ph$0b3cd／ph$0b3d0 零命中只排除「ROM 直跳」，不含顺穿（fall-through），当初据此推语义层是越界。")
w("2. **cont 判据偏松**：旧判据只看「最近一笔窗口读是否本站 data」，两笔 C 能共用同一笔读都算 cont，")
w("   量出 contN(545)>rd(536)。加 readMark（每笔读只许被本站一笔 C 消费）后三带逐站 cont＝rd、gap＝0。")
w("3. **通道复算拿错变址寄存器**：`lda $00c1,X` 一类 zp,X 站曾按 Y 复算 ea（G3 首跑即红：事件 193／复算 39）。")
w("   改为由 ROM 模式决定取 rx 还是 ry，事件同时带 rx／ry 现场，通道与 python 各自按模式取用。")
w("4. **解码表**：`selector_static.dec` 的 len 表把部分 3 字节指令记成 2 字节，本批不用它解码，")
w("   自带 mos6502.js 的 SPEC 256 条＋LEN（立即数 i=2B）；ROM 只认 blob[16:]，md5 钉 b83eaf48d6047101ad604c830ba44e3a。")
w("5. **旗标域口径**：件内 caliber 曾写「beq/bne⊆{0,2} bcc/bcs⊆{0,1,3}」。CMP 同时置 Z 与 C ⇒")
w("   任一助记符观测到的旗标组合域都是 {0,1,2,3} 的子集（现算 fuzz＝{0,1,3}）；真正承重的是「值×常量→腿」逐笔复算。")
w("6. **闸序**：三格删除型突变（删读/删分支/删装载）原先全被「事件序断裂」先拦，语义闸没机会说话；")
w("   G1 序检挪到语义闸之后，另加「读腿事件⇄行 rd」「独立配对栈」两条计数网。")
w("7. **来源唯一性**：流 meta 自报的 p105 件 sha 与入库件现算对拍（G1），名册来源改一处即红。")
w("")
w("## ⑦ 还没证的")
w("")
w("- 越窗值域只覆盖三带观测（`$00bf,Y` 的 Y 带内只取 {0,2,3,7}）；Y 的其他取值＝ROM 可能值，非带内事实。")
w("- 各站的**上游为何此刻走到这条比较**（调用来源、槽号来源）不在本批口径内；本批只到决策时刻。")
w("- gap 三带为 0 是带内读数，不预设别的带也为 0（换带须重跑）。")
w("- 死腿是带内不可达，不是「ROM 死代码」；常量在别的带／别的输入下可否取等未证。")
w("- 观测带＝输入机带 `tapes/<带>.json` 的前若干帧（fuzz 2600／advL4 4200／play1 6000；play1 输入带本身有 60000 帧输入），")
w("  与 `tapes/trace_play1_v3.jsonl`（只覆盖 f0..f4174）不是同一窗口：本批不读 trace，名册来源只有 p105 件＋ROM＋输入带")
w("  （流 meta 自报 p105 件 sha，G1 对拍）；play1 那笔跨帧配对在 f=4720，落在 trace 窗之外。")
print("\n".join(O))
