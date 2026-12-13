#!/usr/bin/env python3
"""P5b59 四带臂归属账合并表：只读四份 p5b59 钉档，不跑机器、不读 ROM、不引入新读数。
表一＝每带计数；表二＝寄存器勘正站（regDiff 并集）；表三＝CONST 臂站的静态臂数与各带激活 post；
表四＝C45 多臂站的「同 st 不同 post」组数。
★所有排序一律带决定性 tie-break：Python 的 set／dict 迭代顺序受哈希随机化影响，
  只按计数排序会让同一份钉档两次生成的表互换行序（P5b58 第六勘正的教训）。"""
import json, io, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def load(t):
    return json.load(io.open(os.path.join(WS, "evidence", f"p5b59_pin_band{t}.json"), encoding="utf-8"))
P = {t: load(t) for t in range(4)}
def band_cnt(p, t):
    return p
L = ["# P5b59 四带臂归属账合并表", "",
     "全部数字来自 evidence/p5b59_pin_band{0..3}.json；`-`＝该带没有该项。", "",
     "## 表一 每带计数", "",
     "| 带 | from | rw | 写手站 | 未归属站 | C41 越臂 | CONST 候选为空 | C42 样本 | C42 命中 | C42 未命中 | CONST 站 | 静态臂合计 | 已激活臂 | C44 勘正站 | 多臂站 | 有歧义的站数 | (站,pre)组 | 同pre不同post组 |",
     "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
for t in range(4):
    p = P[t]
    amb = sum(1 for v in p["stAmbig"].values() if v["ambig"] > 0)
    L.append(f"| {t} | {p['from']} | {p['rwN']} | {len(p['stations'])} | {p['sitesNoAttrib']} | {p['c41']} | {p['noAlt']} "
             f"| {p['rTot']} | {p['rHit']} | {p['rTot']-p['rHit']} | {len(p['actArm'])} | {p['armTot']} | {p['armAct']} "
             f"| {len(p['regDiff'])} | {len(p['multiArm'])} | {amb} | {p['fnGrp']} | {p['fnBad']} |")
L += ["", "C42 只有带 2 有样本（9 笔）；带 0/1/3 的 C42 记 OBS 不记判绿（工具 OBS 行有登记）。", "",
      "## 表二 寄存器勘正站（按 A 分类与按正确寄存器分类不一致的站）", "",
      "| 站 | 助记符 | 正确寄存器 | A 侧类集合 | 正确侧类集合 | 带0 n | 带1 n | 带2 n | 带3 n |",
      "|---|---|---|---|---|---|---|---|---|"]
def sort_key(w, src):
    return (-sum(src[t]["stations"].get(w, 0) for t in range(4)), w)
regs = sorted({w for p in P.values() for w in p["regDiff"]}, key=lambda w: sort_key(w, P))
for w in regs:
    s = next(P[t]["regDiff"][w] for t in range(4) if w in P[t]["regDiff"])
    parts = s.split()
    mn = parts[0]
    a_side = " ".join(x for x in parts[1:] if x.startswith("A:"))
    r_side = " ".join(x for x in parts[1:] if not x.startswith("A:"))
    rreg = r_side.split(":")[0]
    L.append(f"| {w} | {mn} | {rreg} | {a_side} | {r_side} | "
             + " | ".join(str(P[t]["stations"].get(w, 0) or "-") for t in range(4)) + " |")
L += ["", "表里只有三站：第四个 `sty` 站 ph$1827a（臂候选 35/39）在四带里一笔写入都没有，进不了 regDiff（缺样本不等于它不是 sty）。这些站全是 `sty $43,X`：值来自 Y，P5b58 的「值来源候选」列对它们取了 A，因此那批的 kind／alts 读数对这四站不可用；"
      "它们在 P5b58 里全是 nopred，没有产生过任何预测，已发表读数不受影响。", "",
      "## 表三 CONST 臂站：静态臂候选数与各带激活的 post", "",
      "| 站 | 静态臂数(带0) | 带0 激活 | 带1 激活 | 带2 激活 | 带3 激活 |", "|---|---|---|---|---|---|"]
def arms_cell(p, w):
    a = p["actArm"].get(w)
    return "-" if not a else " ".join(a)
cws = sorted({w for p in P.values() for w in p["statArm"]}, key=lambda w: sort_key(w, P))
for w in cws:
    st0 = P[0]["statArm"].get(w) or next((P[t]["statArm"][w] for t in range(4) if w in P[t]["statArm"]), "-")
    L.append(f"| {w} | {st0} | " + " | ".join(arms_cell(P[t], w) for t in range(4)) + " |")
L += ["", "静态臂候选＝该站该寄存器上静态可达的立即数装载集合（并集，不分控制流）；激活＝该带真正写出去过的 post 值集合。"
      "任一激活值越出候选集会直接红 C41，四带全 0。", "",
      "## 表四 C45 多臂站：同一个槽状态能否写出不同臂（观察量，非判据）", "",
      "| 站 | 带0 臂数/st组/歧义组 | 带1 | 带2 | 带3 |", "|---|---|---|---|---|"]
aws = sorted({w for p in P.values() for w in p["stAmbig"]}, key=lambda w: sort_key(w, P))
def amb_cell(p, w):
    v = p["stAmbig"].get(w)
    return "-" if not v else f"{v['arms']}/{v['stGroups']}/{v['ambig']}"
for w in aws:
    L.append(f"| {w} | " + " | ".join(amb_cell(P[t], w) for t in range(4)) + " |")
L += ["", "`歧义组>0` 只说明「同一个 `st` 值下观测到过不同 post」，不说明臂由 `st` 决定，也不说明臂由别的字段决定；"
      "要落因果得做定点干预（本批没做）。"]
print("\n".join(L))
