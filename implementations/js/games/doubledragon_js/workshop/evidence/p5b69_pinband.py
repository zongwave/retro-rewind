#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b69 逐带钉档落盘：把证人 `P69_PINOUT` 导出的四张表按带切成 `p5b69_pin_band{N}.json`。

为什么要这个文件：下一批要做 D★ 式的跨批口径恒等（P5b68 的证人就是拿 p5b66／p5b67 的入库钉档对账的），
而证人源文件里的表是 Python 字面量，跨语言读不方便 ⇒ 落一份 JSON，**只从 pinout 导出件切带**，
不产生任何新读数。元数据（tape／from／frames／几笔窗口与写）直接抄跑批的 `b{N}.json` 头部，同样不现算。

用法: python3 evidence/p5b69_pinband.py <pinout.json> <runDir> [outDir=evidence]"""
import json, os, sys

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC, RUN = sys.argv[1], sys.argv[2]
OUT = sys.argv[3] if len(sys.argv) > 3 else os.path.join(WS, "evidence")
d = json.load(open(SRC, encoding="utf-8"))
KEYS = {"abs": None, "vec": None, "ambf": None, "label": None}
for tag in KEYS:
    assert d.get(tag), "%s 表为空" % tag
    KEYS[tag] = {int(r[0]): r for r in d[tag]}
bands = sorted(KEYS["abs"])
assert all(sorted(KEYS[t]) == bands for t in KEYS), "四张表的带集合不一致：%s" % {t: sorted(KEYS[t]) for t in KEYS}

for b in bands:
    run = os.path.join(RUN, "b%d.json" % b)
    assert os.path.isfile(run), "缺跑批头部 %s" % run
    P = json.load(open(run, encoding="utf-8"))
    doc = {"band": b, "tape": P["tape"], "from": P["from"], "frames": P["frames"],
           "batch": "p5b69",
           "tool": "tools/handler_window.js",
           "meta": {"windows": P["windows"], "writes": P["writes"],
                    "intr": P["intr"], "anom": P.get("anomTot", {})},
           "pin": {"abs": KEYS["abs"][b], "vec": KEYS["vec"][b],
                   "ambf": KEYS["ambf"][b], "label": KEYS["label"][b]}}
    dst = os.path.join(OUT, "p5b69_pin_band%d.json" % b)
    with open(dst, "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1, sort_keys=True)
    print("→ %s（abs %d 栏／label %d 行／括号外 C6 %d 格 C12 %d 格）"
          % (os.path.relpath(dst, WS), len(KEYS["abs"][b]) - 1, len(KEYS["label"][b][1]),
             len(KEYS["vec"][b][9]), len(KEYS["vec"][b][10])))
print("共 %d 个带：%s" % (len(bands), bands))
