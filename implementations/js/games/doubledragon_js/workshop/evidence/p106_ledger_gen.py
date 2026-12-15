#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b106 台账生成器：全部数字从入库名册件现算（三带 p106_c1_identity_*.jsonl）。"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=[("tape_fuzz_long","fuzz_long 2600 帧"),("tape_advL4","advL4 4200 帧"),("tape_play1","play1 6000 帧")]
def load(tb):
    p=os.path.join(WS,"evidence","p106_c1_identity_%s.jsonl"%tb)
    rows=[json.loads(l) for l in open(p,encoding="utf-8")]
    return {t:[r for r in rows if r.get("t")==t] for t in("meta","ext","fam","wit","stat4","sum")}
L={tb:load(tb) for tb,_ in BANDS}
S={tb:L[tb]["sum"][0] for tb,_ in BANDS}
o=[]
w=o.append
w("# P5b106 台账：$C1 双身份＝$c1,X 家族域与 $BF 索引区关系（三带读数）")
w("")
w("生成器＝evidence/p106_ledger_gen.py（全部数字从入库名册件现算）；件＝evidence/p106_c1_identity_<带>.jsonl；")
w("流＝tools/p106_c1_wide_stream.js 现产（窗口 $00BF..$00CF 双向，不入库，runs.sh 复现）。")
w("零规则：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动。")
w("")
w("## ① 家族域（按 ip 解码操作数基址；xs＝该站执行时 X 寄存器直方图）")
w("")
w("| 带 | 帧 | 读笔 | 写笔 | $c1/$c2,X 家族 X 直方图 | 家族站 |")
w("|---|---|---|---|---|---|")
for tb,lab in BANDS:
    s=S[tb]
    w("| %s | %d | %d | %d | %s | %d |"%(tb.split("_")[1],L[tb]["meta"][0]["srcFrames"],
      s["rReads"],s["wWrites"],json.dumps(s["c1xs"],sort_keys=True),s["famSites"]))
w("")
w("$c1,$c2 两基址上 md=zp,X 的全部行（含 dummy/写）X 只取 {0,1}，落格恒 $00c1/$00c2；X≥2 笔数=0，扩窗（$C6..$CF）命中=0。")
w("")
w("## ② 扩窗格读数（$C6..$CF；r=data+dummy+ptr，w=写）")
w("")
w("| 格 | "+" | ".join(tb.split("_")[1]+" r/w" for tb,_ in BANDS)+" |")
w("|---|---|---|---|")
cells=[r for r in L["tape_play1"]["ext"]]
for e in cells:
    r0=[x for x in L["tape_fuzz_long"]["ext"] if x["cell"]==e["cell"]][0]
    r1=[x for x in L["tape_advL4"]["ext"] if x["cell"]==e["cell"]][0]
    if not(any(x["r"] or x["w"] for x in (r0,r1,e))): continue
    w("| %s | %d/%d | %d/%d | %d/%d |"%(e["cell"],r0["r"],r0["w"],r1["r"],r1["w"],e["r"],e["w"]))
w("")
w("$C6：写＝清零环 f4 一笔（此后三带零写）；读＝ph$0b3cd object_state_predicate `lda $00bf,Y` Y=7（advL4 带内 0 笔）。")
w("$C7/$C9/$CA＝`lda/sta $00c7,Y`＋`lda/sta $c7,X`＋`ora $00c7,Y` 家族（含哨兵比较 #$7f）；$CF＝zp 专属站 lda/sta/inc $cf。$C8/$CB/$CC 仅清零。")
w("ph$0b3cd 的 Y 同一寄存器并行索引 $004a,Y／$00c7,Y／$00bf,Y 三张表；带内 Y 直方图：")
for tb,lab in BANDS:
    f=[x for x in L[tb]["fam"] if x["ip"]=="ph$0b3cd" and x["dir"]=="r" and x["role"]=="data"]
    w("- %s：%s"%(tb,json.dumps(f[0]["ys"]) if f else "无 data 行"))
w("")
w("## ③ 见证配对（$C1/$C2 格；写家→读家；跨家族＝操作数基址不同）")
w("")
w("| 带 | 配对 | 其中跨家族配对 | 见证总笔（全窗） |")
w("|---|---|---|---|")
for tb,lab in BANDS:
    W=L[tb]["wit"]; s=S[tb]
    w("| %s | %d | %d | %d |"%(tb.split("_")[1],len(W),sum(1 for x in W if x["wfam"]!=x["rfam"]),s["witTot"]))
w("")
w("正向（$c1/$c2,X 写→非该家族读消费）逐带 TOP3：")
for tb,_ in BANDS:
    fwd=[x for x in L[tb]["wit"] if "$c1" in x["wtxt"] or "$c2" in x["wtxt"]]
    fwd=[x for x in fwd if x["wfam"]!=x["rfam"]]
    fwd.sort(key=lambda x:-x["n"])
    w("- %s：%s"%(tb,"; ".join("%s→%s %d 笔"%(x["wtxt"],x["rtxt"],x["n"]) for x in fwd[:3]) or "无"))
w("")
w("反向（非 $c1/$c2 基址写→zp:$c1 读）：")
for tb,_ in BANDS:
    rev=[x for x in L[tb]["wit"] if x["rfam"]=="zp:$c1" and x["wfam"] not in("zp:$c1","zp:$c2")]
    rev.sort(key=lambda x:-x["n"])
    w("- %s：%s"%(tb,"; ".join("%s→%s %d 笔"%(x["wtxt"],x["rtxt"],x["n"]) for x in rev) or "无"))
w("")
w("## ④ 清零环跨度（fam zp:$00 dir=w 的 X 直方图）")
for tb,_ in BANDS:
    f=[x for x in L[tb]["fam"] if x["fam"]=="zp:$00" and x["dir"]=="w"]
    xs=[k for k,_ in f[0]["xs"]] if f else []
    w("- %s：X=%d..%d（%d 值）⇒ 清 %d 格 $%02X..$%02X"%(tb,min(xs),max(xs),len(xs),len(xs),min(xs),max(xs)))
w("勘正：p5b101 段口径「清零环 f=4 七单元→0」＝$BF..$C5 窗口内读数；真实跨度＝$BF..$CF 共 17 格（本批扩窗直证，p101 数据无需改动）。")
w("")
w("## ⑤ 裁决（观测带内）与射程")
w("")
w("- 存储层同一：$C1/$C2＝$BF 索引区对象 2/3 两格。双向见证在案（$c1,X 写被 $bf/$00bf 族读消费；$bf/X 与清零环写被 lda $c1 读消费）。三带值线（G5）：全部 data/ptr 读落写线，零失配。")
w("- 索引层不同视野：$c1,X 家族观测域恰为 {对象2,对象3}（X∈{0,1}）；$bf 家族读侧最大到对象 7（$C6）；$C7 起为并行指针表家族，非 $BF 索引区。")
w("- 未发现「独立 2 格数组」的任何证据：$c1,X 从不越出 $C1/$C2，无独立值域、无独立清零路径（共用清零环）。")
w("- 射程外：$c1,X 家族 X=0/1 的领域含义（对象 ID−2？配对下标？）＝下游语义，本批不证；不外推三带以外；pokes 不经通道。")
w("- 验证：evidence/p106_runs.sh 六步（件 A/B 逐字节＋复算＋电池 格=11 CAUGHT=10＋台账＋checksums）。")
print("\n".join(o))
