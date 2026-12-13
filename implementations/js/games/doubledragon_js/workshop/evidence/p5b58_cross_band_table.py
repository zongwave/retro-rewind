#!/usr/bin/env python3
"""P5b58 四带索引选择账合并表：只读四个 p5b58 钉档与四个 p5b57 钉档，不跑机器也不读 ROM。
表一＝每带计数；表二＝含尾索引的写手侧证据与 P5b57 派发侧激活集合的对照；
表三＝逐站（写手→类集合→可预测性）在四带上的出现矩阵。"""
import json, io, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
def load(pat, t):
    return json.load(io.open(os.path.join(WS, "evidence", pat.replace("{t}", str(t))), encoding="utf-8"))
P58 = {t: load("p5b58_pin_band{t}.json", t) for t in range(4)}
P57 = {t: load("p5b57_pin_band{t}.json", t) for t in range(4)}
L = ["# P5b58 四带索引选择账合并表", "",
     "单元格读法见表题；`-`＝该带没有该项。本表不引入新读数，全部来自两份钉档。", "",
     "## 表一 每带计数", "",
     "| 带 | rw | rd | 写手站 | C34 失配 | C35 前缀样本 | C37 命中 | C37 不可预测 | 选择事件 | 选择占比 | 写而不派 | C39 idx37 |",
     "|---|---|---|---|---|---|---|---|---|---|---|---|"]
for t in range(4):
    p = P58[t]
    share = f"{round(p['chooseN'] * 100 / p['rwN'])}%" if p["rwN"] else "-"
    L.append(f"| {t} | {p['rwN']} | {p['rdN']} | {len(p['stations'])} | {p['c34']} | {p['preTot']} "
             f"| {p['predOk']} | {p['predNo']} | {p['chooseN']} | {share} | {p['dead']} | {sum(p['follow37'].values())} |")
L += ["", "C35 前缀样本四带全 0 ⇒ 该判据本批无证人（见工具 OBS 行），不是判绿。", "",
      "## 表二 含尾索引：写手侧（P5b58）↔ 派发侧（P5b57 激活集合）", "",
      "| idx | handler | 含尾种类 | 带0 写手×笔数 | 带1 | 带2 | 带3 | 带0 派发 | 带1 派发 | 带2 派发 | 带3 派发 |",
      "|---|---|---|---|---|---|---|---|---|---|---|"]
idxs = sorted({int(k) for p in P58.values() for k in p["tailIdx"]} |
              {int(k) for p in P57.values() for k, v in p["ledger"].items() if v["tail"] != "none"},
              key=int)
def cell_w(p, i):
    d = p["tailIdx"].get(str(i))
    return "-" if not d else " ".join(f"{w}×{n}" for w, n in sorted(d.items(), key=lambda x: -x[1]))
def cell_d(p, i):
    b = p["ledger"].get(str(i))
    return "-" if not b else str(b["n"])
name = {}
for p in P57.values():
    for k, v in p["ledger"].items():
        if v["tail"] != "none":
            name[k] = (v["name"], v["tail"])
for i in idxs:
    k = str(i)
    nm, kind = name.get(k, ("?", "?"))
    L.append(f"| {i} | {nm} | {kind} | " + " | ".join(cell_w(P58[t], k) for t in range(4)) + " | "
             + " | ".join(cell_d(P57[t], k) for t in range(4)) + " |")
L += ["", "集合对照（写手侧含尾索引集合 vs P5b57 派发侧激活的含尾索引集合）：", "",
      "| 带 | 写手侧 | 派发侧 | 只在写手侧 | 只在派发侧 |", "|---|---|---|---|---|"]
for t in range(4):
    a = {int(k) for k in P58[t]["tailIdx"]}
    b = {int(k) for k, v in P57[t]["ledger"].items() if v["tail"] != "none"}
    L.append(f"| {t} | {sorted(a)} | {sorted(b)} | {sorted(a - b)} | {sorted(b - a)} |")
L += ["", "## 表三 写手站矩阵（站 n / 类集合 / 值来源是否可预测）", "",
      "| 站 | 例程类集合(带0) | 带0 n | 带1 n | 带2 n | 带3 n |", "|---|---|---|---|---|---|"]
# 排序必须带决定性 tie-break：Python 的 set 迭代顺序受哈希随机化影响，
# 平峰站（四带总数相同）不加第二键 ⇒ 同一份钉档两次生成的表会互换行序（首版实测复现）。
sts = sorted({w for p in P58.values() for w in p["stations"]},
             key=lambda w: (-sum(P58[t]["stations"].get(w, 0) for t in range(4)), w))
for w in sts:
    cls = P58[0]["stCls"].get(w) or P58[1]["stCls"].get(w) or P58[2]["stCls"].get(w) or P58[3]["stCls"].get(w)
    L.append(f"| {w} | {cls} | " + " | ".join(str(P58[t]["stations"].get(w, 0) or "-") for t in range(4)) + " |")
print("\n".join(L))
