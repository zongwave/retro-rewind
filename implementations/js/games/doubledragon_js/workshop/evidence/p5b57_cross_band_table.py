#!/usr/bin/env python3
"""P5b57 四带索引账合并表：只读四个钉档 json，不再跑机器也不读 ROM。
单元格＝派发次数/拥有内核次数；尾表给出每带的计数与激活的含尾索引。"""
import json, io, os
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
P = {t: json.load(io.open(os.path.join(WS, "evidence", f"p5b57_pin_band{t}.json"), encoding="utf-8")) for t in range(4)}
idx = set()
for t in P:
    idx |= set(int(k) for k in P[t]["ledger"])
L = ["# P5b57 四带索引账合并表（单元格＝派发次数/拥有内核次数；-＝该带未派发该索引）", "",
     "| idx | handler 入口 | 例程 | 含尾 | 带0 | 带1 | 带2 | 带3 |", "|---|---|---|---|---|---|---|---|"]
for i in sorted(idx):
    cells, tail, name, entry = [], None, None, None
    for t in range(4):
        b = P[t]["ledger"].get(str(i))
        if b:
            tail, name, entry = b["tail"], b["name"], b["entry"]
            cells.append(f"{b['n']}/{b['own']}")
        else:
            cells.append("-")
    L.append(f"| {i} | {entry} | {name} | {tail} | " + " | ".join(cells) + " |")
L += ["", "| 带 | rd | K | T | 含尾派发 tailN | tailN−K | bit7 置位 | 派发过的索引数 | 激活的含尾索引 |",
      "|---|---|---|---|---|---|---|---|---|"]
for t in range(4):
    c, led = P[t]["counts"], P[t]["ledger"]
    act = [k for k in sorted(led, key=int) if led[k]["tail"] != "none"]
    L.append(f"| {t} | {c['rd']} | {c['k']} | {c['t']} | {c['tailN']} | {c['tailN']-c['k']} | {c['bit7']} | {c['idxn']} | {','.join(act)} |")
print("\n".join(L))
