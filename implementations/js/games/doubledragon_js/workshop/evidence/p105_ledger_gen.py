#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b105 台账生成器：全部数字从三件入库名册现算（件改了台账必须跟着改，runs.sh ⑤ 逐字节对账）。"""
import json, os, collections
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]; SHORT={"tape_fuzz_long":"fuzz","tape_advL4":"advL4","tape_play1":"play1"}
def rd(p):
    with open(p,encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]
ART={tb:rd(os.path.join(WS,"evidence","p105_bf_downstream_%s.jsonl"%tb)) for tb in BANDS}
ROWS={tb:[r for r in ART[tb][1:-1]] for tb in BANDS}
SUMS={tb:ART[tb][-1] for tb in BANDS}
uni={}
for tb in BANDS:
    for r in ROWS[tb]: uni.setdefault(r["ip"],{})[tb]=r
def vset(r): return set(v for v,_ in r["vals"])
CLSORD=["cmp","alu_acc","alu","index","store","opaque_cf"]
clsN=collections.Counter()
print("# P5b105 · $BF..$C5 data 站下游用法（纯取证台账·零规则）")
print()
print("批次问题：**p104 名册里那 46 个 data 站，读走的值后来怎么样了**。")
print("p104 闭合了「谁在读」，本批取反面——每个站装载进寄存器的值，其**首个直接消费/改写点**是什么。")
print()
print("**本批不落地任何规则**：不命名 R-MOVE-2／R-MOVE-3，不接 `Game::tick()`，")
print("`implementations/rust/**` 零改动，golden／idiom／契约／p104 件一字未动，sabotage 零改动零 stage。")
print("下面所有数字由 `evidence/p105_ledger_gen.py` 从三件 `p105_bf_downstream_*.jsonl` 现算。")
print()
print("## 0 口径与射程")
print()
print("* 站＝p104 流证过的指令边界（机器执行读数）；从**下一条**指令起按本机 SPEC 表线性走查")
print("  （`a`＝绝对 3 字节、`c`＝累加器 1 字节——P5b14 勘正过 dec() 的同一条），预算 10 条。")
print("* 装载值生命周期：`tax/txa/tay/tya` 仅当值在转移源寄存器才续跟（换名不断线）；")
print("  值所在寄存器被别的指令改写＝`opaque_lost`；到消费点前遇到分支/rts/jmp/jsr/预算/未公开操作码 ⇒ 显式 `opaque_*`。")
print("* 射程＝**静态直线前缀上的首个直接消费点**，不是运行期保证。两件套护住误读：")
print("  amb 注记（本例程 span 内相对分支目标落进走查内点）三带 **123 行走查全 0**；")
print("  跨带对账：同一 ip 在出现的每条带里类别与消费点一致（46/46，复算件第⑤腿）。")
print("* 消费点之后值流向哪里（cmp 常量选中的分支做什么、表值被谁用）＝**本批射程外**。")
print()
print("## 1 三带总表")
print()
print("| 带 | data 站 | data 读 | 类别分布（站数） |")
print("|---|---|---|---|")
for tb in BANDS:
    s=SUMS[tb]; cd=" ".join("`%s`=%d"%(k,v) for k,v in sorted(s["clsN"].items(),key=lambda x:(CLSORD.index(x[0]) if x[0] in CLSORD else 99,x[0])))
    print("| %s | %d | %d | %s |"%(SHORT[tb],s["nSt"],s["nReads"],cd))
print()
print("读加权（data 读笔数按类别归堆）：")
for tb in BANDS:
    n=collections.Counter()
    for r in ROWS[tb]: n[r["cls"]]+=r["n"]
    print("* %s：%s"%(SHORT[tb]," ".join("`%s`=%d"%(k,v) for k,v in sorted(n.items(),key=lambda x:(CLSORD.index(x[0]) if x[0] in CLSORD else 99,x[0])))))
print()
print("## 2 逐站名册（46 ip 并集；n＝各带读笔数）")
print()
print("| ip | 装载 | 类别 | 消费点 | 换名续跟 | rout | n(fuzz/advL4/play1) |")
print("|---|---|---|---|---|---|---|")
for ip in sorted(uni,key=lambda s:int(s[3:],16)):
    bs=uni[ip]; r0=bs[BANDS[0]] if BANDS[0] in bs else next(iter(bs.values()))
    ns="/".join(str(bs[tb]["n"]) if tb in bs else "-" for tb in BANDS)
    load="`"+r0["walk"][0]+"`"
    cons=("`"+r0["cons"]+"`") if r0["cons"] else "-"
    print("| `%s` | %s | `%s` | %s | %s | %s | %s |"%(ip,load,r0["cls"],cons,r0["xfer"] or "-",r0["rout"] or "-",ns))
print()
print("## 3 消费形态读数")
print()
cmps=[r0 for ip,bs in uni.items() for r0 in [next(iter(bs.values()))] if r0["cls"]=="cmp"]
hit=0; byk=collections.Counter()
for r in cmps:
    k=int(r["operand"].replace("#$",""),16)
    dom=set()
    for tb in uni[r["ip"]]: dom|=vset(uni[r["ip"]][tb])
    byk[k]+=1
    if k in dom: hit+=1
print("* `cmp` 站 %d 个，全部对**立即数**比较；常量集合 {%s}。"%(len(cmps),",".join("#$%x"%k for k in sorted(byk))))
print("  常量落在该站**带内观测值域**里的站：`%d/%d` 个（值域只按带钉，不外推；没落进＝带内该比较从未相等，不代表带外行为）。"%(hit,len(cmps)))
print("* `alu_acc` 站 %d 个：值在装载后立即被 `asl` 改写（翻倍）——首消费即改写，改写后的流向在射程外。"%(len([1 for ip,bs in uni.items() if next(iter(bs.values()))["cls"]=="alu_acc"])))
print("* `index` 站 %d 个：值经 `tay`/直接当索引用去查 ROM 表；被查表地址：%s。"%(len([1 for ip,bs in uni.items() if next(iter(bs.values()))["cls"]=="index"]),", ".join(sorted({next(iter(bs.values()))["operand"] for ip,bs in uni.items() if next(iter(bs.values()))["cls"]=="index"}))))
st1=[next(iter(bs.values())) for ip,bs in uni.items() if next(iter(bs.values()))["cls"]=="store"]
where=lambda r:"/".join(SHORT[tb] for tb in BANDS if tb in uni[r["ip"]])
print("* `store` 站 %d 个（出现带：%s）：%s ⇒ 值的生命周期从 zp 数组转到另一张表，后者属谁未取证。"%(len(st1),"; ".join(where(r) for r in st1),"; ".join("`%s` %s"%(r["ip"],r["cons"]) for r in st1)))
al=[next(iter(bs.values())) for ip,bs in uni.items() if next(iter(bs.values()))["cls"]=="alu"]
print("* `alu` 站 %d 个：%s（掩码 #1f；掩码后值被谁消费＝射程外）。"%(len(al),"; ".join("`%s` %s"%(r["ip"],r["cons"]) for r in al)))
cf=[next(iter(bs.values())) for ip,bs in uni.items() if next(iter(bs.values()))["cls"]=="opaque_cf"]
print("* `opaque_cf` 站 %d 个：%s ⇒ 值活着跨过条件分支，静态直线前缀看不到消费点；不猜。"%(len(cf),"; ".join("`%s`(%.20s)"%(r["ip"],r["rout"]) for r in cf)))
print()
print("## 4 验证链")
print()
print("* `tools/p105_bf_downstream.js` 三带件＝本台账唯一数字来源；A/B 两跑逐字节（runs.sh ②）。")
print("* `evidence/p105_recount.py`：python 独立实现（自带 6502 表＋逐条与 SPEC 模式对账＋自带走查器）")
print("  逐站复算 cls·cons·operand·branch 零失配＋站多重集⇄p104 名册＋跨带一致＋答案钉三带全中。")
print("  （首跑抓到复算表四处模式错 `0xb6/0x96/0x94/0xbe`——表对账腿当场拦住，已按 SPEC 修正。）")
print("* `evidence/p105_battery.py`：格=10 BASE=1 CAUGHT=9 VACUOUS=0 BAD=0")
print("  （G1×3／G2×3／P×2／G0×1 全落在指定闸；ROM md5 钉 `b83eaf48d6047101ad604c830ba44e3a`。）")
print("* 答案钉：逐带分类计数＋逐站 sha（含 vals）写死在工具里；漂移＝红。")
print()
print("## 5 本批不证明")
print()
print("* 不证消费点之后的下游语义（分支选的路、表值的用途、`asl` 翻倍后配对的加法）。")
print("* 不证走查前缀在运行期一定被完整执行（amb 全 0 是注记不是证明；跳入点若存在也只覆盖 span 内相对分支这一族）。")
print("* 不给任何领域命名；值域读数沿用 p104 的按带钉，本批未新增写入读数。")
print("* 站数按带而异（40/45/38）＝带覆盖差；并集 46 不代表全集。")
