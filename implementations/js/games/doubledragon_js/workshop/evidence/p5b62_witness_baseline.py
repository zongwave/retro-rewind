#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b62 基线等值证人：新量具 armcond_sub_iv.js 的**无干预跑**必须与已发表的 P5b61 动态层
（armcond_sub_probe.js）在同一张带上给出同一批读数。

三层证人：
  W1 钉档公共字段等值：pin 的 band/tape/frames/S0/stat/byRoot/byArm/armLabel/envFacts 逐字段
     相同。允许集写死在 ALLOW_TOP／ALLOW_STAT 两处：顶层只允许多出 iv 键；stat 只允许多出
     br 与 sty 两个后果钩统计，其余键或键值差一律算失配。
  W1b 两个新增统计不许自说自话：stat.br／stat.sty 必须能从同一条 iv 事件流里现算复算出来
     （br 按 site+(T|F) 聚合、sty 按 v$xx 聚合，键与计数都要相等）。
     首版只剥了 stat.hooks.br/sty（钩站点数）而漏掉这两个统计字典 ⇒ 四带全红＝证人自己假红，
     见证据文 §8 第 11 条。
  W2 C 记录逐条等值：把两边的 t=="C" 记录按出现顺序对齐，去掉 s（记录全局序号，iv 侧多了
     BR/STY/IV 三类记录必然把序号顶开）与 iv 侧独有字段，逐条比 JSON。
任何一条不合就抛（不是打印警告）。
用法: python3 evidence/p5b62_witness_baseline.py <iv基线目录> <probe目录>
"""
import json, os, sys
if len(sys.argv) != 3: raise SystemExit(__doc__)
IVD, PRD = sys.argv[1], sys.argv[2]
ALLOW_TOP = {"iv"}            # 顶层只允许多出干预记账键
ALLOW_STAT = {"br", "sty"}    # stat 只允许多出两个后果钩统计（W1b 现算复算它们）
IVONLY_C = ["iv", "_rst", "_ivRestored", "_ivAtSettle"]

def need(p):
    if not os.path.isfile(p): raise SystemExit("证人输入缺失：%s" % p)
    return p
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]

bad = 0
for b in range(4):
    a = json.load(open(need(os.path.join(PRD, "pin%d.json" % b)), encoding="utf-8"))
    c = json.load(open(need(os.path.join(IVD, "p62_base%d.json" % b)), encoding="utf-8"))
    # ---- W1 顶层与 stat 公共字段 ----
    if set(c) - set(a) != ALLOW_TOP:
        print("  ★带 %d W1 顶层键差=%s（只允许多出 %s）"
              % (b, sorted(set(c) - set(a)), sorted(ALLOW_TOP))); bad += 1
    hc = dict(c["stat"]["hooks"])
    extra = {k: hc.pop(k) for k in ("br", "sty") if k in hc}
    sa, sc = dict(a["stat"]), dict(c["stat"])
    sa.pop("hooks"); sc.pop("hooks")
    if set(sc) - set(sa) != ALLOW_STAT:
        print("  ★带 %d W1 stat 顶层键差=%s（只允许多出 %s）"
              % (b, sorted(set(sc) - set(sa)), sorted(ALLOW_STAT))); bad += 1
    derived = {k: sc.pop(k) for k in ALLOW_STAT if k in sc}
    if sa != sc:
        d = [k for k in set(sa) | set(sc) if sa.get(k) != sc.get(k)]
        print("  ★带 %d W1 stat 公共字段失配=%s" % (b, d)); bad += 1
    for k in ("byRoot", "byArm", "armLabel", "envFacts", "tape", "frames", "S0"):
        if a.get(k) != c.get(k): print("  ★带 %d W1 %s 不等" % (b, k)); bad += 1
    # ---- W1b 新增统计 ⇄ 事件流现算 ----
    allc = readl(need(os.path.join(IVD, "p62_base%d.jsonl" % b)))
    got_br, got_sty = {}, {}
    for r in allc:
        if r.get("t") == "BR":
            k = "%s%s" % (r["site"], "T" if r.get("taken") else "F")
            got_br[k] = got_br.get(k, 0) + 1
        elif r.get("t") == "STY":
            k = "v$%02x" % r["v"]
            got_sty[k] = got_sty.get(k, 0) + 1
    for nm, want, got in (("stat.br", derived.get("br"), got_br),
                          ("stat.sty", derived.get("sty"), got_sty)):
        if want != got:
            print("  ★带 %d W1b %s 与事件流现算不合：钉档=%s 现算=%s" % (b, nm, want, got)); bad += 1
    # ---- W2 C 记录逐条 ----
    ra = [r for r in readl(need(os.path.join(PRD, "probe%d.jsonl" % b))) if r.get("t") == "C"]
    rc = [r for r in allc if r.get("t") == "C"]
    def norm(r): return json.dumps({k: v for k, v in sorted(r.items()) if k != "s" and k not in IVONLY_C},
                                   ensure_ascii=False, sort_keys=True)
    n = max(len(ra), len(rc)); first = None
    for i in range(n):
        x = norm(ra[i]) if i < len(ra) else None
        y = norm(rc[i]) if i < len(rc) else None
        if x != y and first is None: first = i
    if first is not None:
        print("  ★带 %d W2 C 记录第 %d 条起不合（probe=%d iv=%d）" % (b, first, len(ra), len(rc))); bad += 1
    print("  带 %d(%s) C 条数 probe=%d iv=%d 新增钩站点=%s 新增统计=%s/%s 逐条%s" %
          (b, a["tape"], len(ra), len(rc), json.dumps(extra, ensure_ascii=False),
           "br✓" if derived.get("br") == got_br else "br✗",
           "sty✓" if derived.get("sty") == got_sty else "sty✗",
           "相同" if first is None else "不合"))
if bad: raise SystemExit("★基线等值证人失败：%d 项不合 ⇒ 新量具与已发表口径不是同一把尺子" % bad)
print("全部通过：四带基线与已发表 P5b61 动态层等值（W1 钉档公共字段＋W1b 新增统计现算＋W2 C 记录逐条）")
