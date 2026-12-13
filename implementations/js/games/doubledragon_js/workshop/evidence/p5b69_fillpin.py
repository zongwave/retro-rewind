#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b69 钉档回填：把证人用 `P69_PINOUT=<路径>` 导出的跑批读数**机械**写回 `p5b69_witness.py` 的四张钉档表。

为什么要这个脚本：P5b67 勘正第 14 条／P5b68 勘正第 9 条的教训是**手抄读数**会把旧口径的数字混进新表。
  本脚本只做「导出件 → 表体」的替换，不产生任何读数；表外的文字（判据、注释、其它代码）一字不动。

用法: python3 evidence/p69_fillpin.py <pinout.json> [witness=evidence/p5b69_witness.py]
前置: P69_PINOUT=<pinout.json> python3 evidence/p5b69_witness.py <runDir>   # 四带全跑
导出件里同一带出现多次（例如分两次单带跑）时取最后一次并打印提示。"""
import json, os, re, sys

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = sys.argv[1] if len(sys.argv) > 1 else None
assert SRC and os.path.exists(SRC), "用法: python3 evidence/p5b69_fillpin.py <pinout.json> [witness]"
DST = sys.argv[2] if len(sys.argv) > 2 else os.path.join(WS, "evidence", "p5b69_witness.py")
d = json.load(open(SRC, encoding="utf-8"))

def pairs(lst):  # [["k", n], ...] → (("k", n), ...)，键保持字符串
    return tuple((k, n) for k, n in lst)
def idict(lst):  # [[delta, n], ...] → {int(delta): n}，帧差是整数键
    return {int(k): n for k, n in lst}
def rows4(lst):  # [["读者→被读", n, "ph$xxxx", "kind"], ...] → 证人 orows() 的规范形
    return tuple(tuple(x) for x in lst)

def rows(tag):
    out = {}
    for r in d[tag]:
        b = int(r[0])
        if b in out: print("★提示：带 %d 在 %s 里出现多次，取最后一次" % (b, tag))
        out[b] = r
    return out

ABS, VEC, AMBF, LABEL = rows("abs"), rows("vec"), rows("ambf"), rows("label")
bands = sorted(ABS)
assert bands == sorted(VEC) == sorted(AMBF) == sorted(LABEL) and bands, \
    "四张表的带集合不一致或为空：%s/%s/%s/%s" % (sorted(ABS), sorted(VEC), sorted(AMBF), sorted(LABEL))
assert set(bands) <= {0, 1, 2, 3}, "带号越界：%s" % bands

gen = {
  "PIN_ABS": [", ".join(str(x) for x in r) for b in bands for r in [ABS[b]]],
  "PIN_VEC": ["%d, %d, %d, %d, %s, %d, %d, %d, %s, %s, %s"
              % (b, VEC[b][1], VEC[b][2], VEC[b][3], repr(pairs(VEC[b][4])),
                 VEC[b][5], VEC[b][6], VEC[b][7], repr(pairs(VEC[b][8])),
                 repr(rows4(VEC[b][9])), repr(rows4(VEC[b][10]))) for b in bands],
  "PIN_AMBF": ["%d, [(%s)]" % (b, "), (".join('"%s", %s' % (fld, repr(idict(hist))) for fld, hist in AMBF[b][1])) for b in bands],
  "PIN_LABEL": ["%d, %s" % (b, repr(tuple((tuple(r[:5]), r[5]) for r in sorted(LABEL[b][1], key=lambda r: (r[0], r[1], r[3], r[4]))))) for b in bands],
}

s = open(DST, encoding="utf-8").read()
for tag, body in gen.items():
    pat = re.compile(r"(# BEGIN %s（[^）]*）\n)(.*?)(# END %s\n)" % (tag, tag), re.S)
    m = pat.findall(s)
    assert len(m) == 1, "%s 的标记块应恰好一处，实际 %d 处" % (tag, len(m))
    new = (m[0][0] + "%s = [\n" % tag + "".join("  (%s),\n" % x for x in body)
           + "]\n" + m[0][2])
    s = pat.sub(lambda mo: new, s, count=1)
    print("%s ← %d 行" % (tag, len(body)))
import ast
ast.parse(s)                       # ★先验语法再落盘：坏表绝不覆盖在库文件上
open(DST, "w", encoding="utf-8").write(s)
print("回填完成：%s（带 %s，语法自检通过）" % (os.path.relpath(DST, WS), ",".join(map(str, bands))))
