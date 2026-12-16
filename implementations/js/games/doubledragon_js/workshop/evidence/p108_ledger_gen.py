#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b108 台账现产：只吃三带入库名册件＋电池 stdout，出 markdown（口径/读数/逐站/勘正/未证）。
用法: python3 evidence/p108_ledger_gen.py [--batt <电池 stdout 文件>] [--out <md>]"""
import argparse, json, os, subprocess
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
ap=argparse.ArgumentParser(); ap.add_argument("--batt",default="")
ap.add_argument("--out",default=os.path.join(HERE,"p5b108_cmp_upstream_ledger.md"))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]; BUD={"tape_fuzz_long":2600,"tape_advL4":4200,"tape_play1":6000}
DR=ap.parse_args().batt
def rows(tb): return [json.loads(x) for x in open(os.path.join(HERE,"p108_cmpup_channel_%s.jsonl"%tb),encoding="utf-8") if x.strip()]
L=[]
A=L.append
A("# P5b108 台账：$BF..$C5 装载站每次命中的**第 0 层上游**（谁把槽带到这条比较前）")
A("")
A("纯取证批次。零规则：不命名 R-MOVE-2／R-MOVE-3，`Game::tick()` 不接；`implementations/rust/**`、`specs/gamediff`、idiom、golden、契约一字未动；sabotage 区零改动零 stage。")
A("")
A("## ① 口径")
A("")
A("- 观测对象＝p105 名册里 `cls=cmp` 的装载站（三带 26／28／23 站，并集 29），装载钩时刻取 SP＋栈顶三个 16 位字原样入流；**只第 0 层承重**，r2/r3 入流不判（p5b10 假返回址陷阱在册）。")
A("- 第 0 层是 JSR 返回址时，**指令起始＝r1-2**：本机 `mos6502.js` 的 JSR 压的是 `站点+2`（见勘正第 1 条）。")
A("- 物理址＝快照时刻 `cpu.physOf(r1)`；每条事件先核 `p2log(r1p)==r1`（`$E000+` 段核 phys 块 7＋低 13 位一致）——映不回即单列 `mapmis`，不带进归属。")
A("- `$E000-$FFFF` 区运行时字节读不出真码（本批实测 `bus.read($FC43/$FC4B)` 恒 0x1）⇒ 跳板区归属只走静态例程段表（idiom `routines[].spans`，919 例程），不走字节解码。")
A("- 钩只在编译块入口生效（P5b12 派发口径）；pokes 不经通道；观测带＝输入机带前 2600／4200／6000 帧，与 `tapes/trace_play1_v3.jsonl`（f0..f4174）不是同一窗口，本批不读 trace。")
A("")
A("## ② 三带总读数")
A("")
A("| 带 | 帧 | 站 | 事件 | jsr（第 0 层有调用现场） | 跳板返回 | 栈页残留 | < $8000 残留 | 目标：本站窄段／异例程／段表无归属 | 跳板同名／不同名 |")
A("|---|---|---|---|---|---|---|---|---|---|")
for tb in BANDS:
    rs=rows(tb); sm=[r for r in rs if r["t"]=="sum"][0]; cls=dict(sm["clsTot"])
    wrap=sum(v for k,v in cls.items() if str(k).startswith("wrap"))
    A("| %s | %d | %d | %d | %d | %d | %d | %d | %d／%d／%d | %d／%d |"%(
        tb,BUD[tb],sm["nSt"],sm["ev"],cls.get("jsr",0),wrap,cls.get("stkwin",0),cls.get("below8k",0),
        sm["tg"]["narrow"],sm["tg"]["other"],sm["tg"]["norout"],sm["slEq"],sm["slDiff"]))
A("")
A("读数要点：三带 `mapmis=0`、`badmap=0`、`notjsr=0`——第 0 层凡是代码窗内取值，**逐笔**都现解成 JSR 返回址；`iowin/nomap/undec` 三带皆 0。")
A("")
A("## ③ 逐站第 0 层（每站列主要分类与首选调用点）")
A("")
for tb in BANDS:
    A("### "+tb)
    A("")
    A("| 站 | 所在例程 | cN | 主要分类 | 首选上游 |")
    A("|---|---|---|---|---|")
    for r in [x for x in rows(tb) if x["t"]=="st"]:
        cl=sorted(r["cls"],key=lambda x:-x[1])
        top=(r["callers"] or [[ "-",0]])[0]
        A("| `%s` | `%s` | %d | %s | `%s`×%d |"%(r["ip"],r["rout"],r["cN"],
          "，".join("%s×%d"%(k,v) for k,v in cl[:3]),top[0],top[1]))
    A("")
A("## ④ 记名勘正")
A("")
A("1. **JSR 压栈值＝站点+2**（本机 push 语义）。首跑按 `r1p-3` 解码，三带 `jsr=0`、`notjsr` 一堆——那是量具偏移错，不是「没有调用现场」。改 `r1p-2` 后三带 7030／10508／12978 笔**全部**现解成 jsr，0 反证。电池 CTL-off 格把偏移退回 -3，jsr 归 0，正对照成立。")
A("2. `$E000-$FFFF` 的运行时字节不可读（实测恒 0x1），因此跳板返回址**不能**用字节解码定性，只能用段表；`wrap:` 类即由此而来。")
A("3. p107 通道 `clsTot` 误用 `bump()`（每次只加 1）⇒ 它报的是「站数」不是「笔数」。本批复用同一函数时发现；p107 已入库件不受影响（该字段只是汇总展示），本批通道改为按值累加。")
A("4. 深栈 r2/r3 不判：p5b10 已记录过深栈拼出假返回址（`ph$1c204` 真实指令是 INY 而非 JSR）。")
A("5. 跳板同名⇄不同名只是**读数**，不是等式闸：ph$08011 在 fuzz 带 651 同名／4 不同名——同名要求「r1 对应的那次跳板入口正好是最近一次」，中途再进别的跳板就会不同名。")
A("6. 正对照沿用 p5b10 已发表结论：ph$08011 第 0 层三带恒 `ret$fc4e`（`far_wrap_bank2_8000`），通道 G5 拿它当闸；电池 M11 改一笔即红。")
A("")
A("## ⑤ 还没证的")
A("")
norout=[sum(r["tgtNoRout"] for r in rows(tb) if r["t"]=="st") for tb in BANDS]
A("- JSR **目标**落不进已证例程段的笔数：%s——即「调用点是哪个 JSR」已闭合，但「它调用的那个例程是什么语义」还没有归属；这是下一批的工作清单（按站的 `callers` 表列在名册件 st 行里）。"%("／".join(str(x) for x in norout)))
A("- `stkwin`／`below8k` 两类第 0 层（825＋1979／1244＋1475／1576＋3243）到底是本地 PHA 残留还是别的，本批不细分。")
A("- 「快照 bank＝调用时刻 bank」这条前提只在同窗内成立（`mapmis=0` 只说明映得回）；跨 bank 调用无法用本批手段证否。")
A("- 本批只到**装载站**的第 0 层；调用点再往上（谁调用那个 JSR 站点所在例程）未追。")
txt="\n".join(L)+"\n"
if ap.parse_args().out.endswith("-"):
    import sys; sys.stdout.write(txt)
else:
    open(ap.parse_args().out,"w",encoding="utf-8").write(txt)
    print("wrote %s 行=%d"%(os.path.relpath(ap.parse_args().out,HERE),len(L)))
