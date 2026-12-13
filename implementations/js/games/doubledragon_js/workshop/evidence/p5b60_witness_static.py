#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b60 静态层证人：本批的 CFG 是从已发表的 tools/armcond_static.js 按行搬来的，
"搬的过程中没改构建法"这句话不能只写在注释里，用三条可比对的证人回答：
  W1 cfgNodes 相等（构建法改了节点集合就会变）
  W2 已发表件 writers43 里 `sty $43,X` 四站的 (ph,routine) ≡ 本批静态名册四站
  W3 已发表件 sites4a 的 99 条 (ph,routine,text) 三元组与 P5b51 归档逐条同序相同
     （这条同时是"本批没动 idiom 归属/spans 输入"的旁证）
★头注勘正留痕：本批最初打算拿 armcond_static 的 --json 产物与 evidence/p5b51_sites.json
  做逐字节 cmp——不成立，那份归档只有 sites4a 一个键且没有 base/idx/off_cfg 字段，
  所以这里改成"投影成三元组后比"，口径写在纸面上而不是藏在一个做不到的 cmp 里。
用法: python3 evidence/p5b60_witness_static.py [armcond_static.json]
"""
import json, os, sys

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NEW = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p60_armstatic.json"
P51 = os.path.join(WS, "evidence", "p5b51_sites.json")
SNAP = os.path.join(WS, "evidence", "p5b60_static.json")

bad = []
new = json.load(open(NEW, encoding="utf-8"))
old = json.load(open(P51, encoding="utf-8"))
snap = json.load(open(SNAP, encoding="utf-8"))

if new["cfgNodes"] != snap["cfgNodes"]:
    bad.append("W1 cfgNodes 不等 armcond_static=%s sty_static=%s" % (new["cfgNodes"], snap["cfgNodes"]))
print("W1 cfgNodes armcond_static=%s sty_static=%s %s" % (
    new["cfgNodes"], snap["cfgNodes"], "OK" if not bad else "FAIL"))

sty_new = [(x["ph"], x["routine"]) for x in new["writers43"] if x["text"].lower().replace(" ", "") == "sty$43,x"]
sty_snap = [(s["ph"], s["routine"]) for s in snap["sites"]]
if sty_new != sty_snap:
    bad.append("W2 sty 四站不等 new=%s snap=%s" % ([(hex(a), b) for a, b in sty_new], [(hex(a), b) for a, b in sty_snap]))
print("W2 sty $43,X 四站 %s %s  %s" % (len(sty_new), [hex(a) for a, _ in sty_new], "OK" if len(sty_new) == len(sty_snap) and sty_new == sty_snap else "FAIL"))

t_new = [(x["ph"], x["routine"], x["text"]) for x in new["sites4a"]]
t_old = [(x["ph"], x["routine"], x["text"]) for x in old["sites4a"]]
ok3 = (t_new == t_old)
if not ok3:
    bad.append("W3 sites4a 不等 new=%d old=%d 差集 new-old=%d old-new=%d" % (
        len(t_new), len(t_old), len(set(t_new) - set(t_old)), len(set(t_old) - set(t_new))))
print("W3 sites4a 三元组 new=%d p5b51=%d 同序相同=%s %s" % (len(t_new), len(t_old), ok3, "OK" if ok3 else "FAIL"))

for b in bad:
    print("FAIL " + b)
print("证人结论 " + ("三条全过" if not bad else "有失配"))
sys.exit(1 if bad else 0)
