#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b70 钉值回填：从跑批读数（runDir 的 b*.json）机械生成 witness 的 PIN_ABS／PIN_SITE，
回填 evidence/p5b70_witness.py 的 BEGIN/END 块。**不要手抄**。
用法: python3 evidence/p5b70_fillpin.py [runDir=/tmp/p70_run]"""
import json, os, re, sys
from collections import Counter
WS=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN=sys.argv[1] if len(sys.argv)>1 else "/tmp/p70_run"
EV=os.path.join(WS,"evidence")
BANDS=[0,1,2,3]
abs_rows=[]; site_rows=[]
for bi in BANDS:
    P=json.load(open(os.path.join(RUN,"b%d.json"%bi)))
    w=P["meta"]["windows"]; wf=P["writes"]
    abs_rows.append((bi,w["total"],w["win"],P["wstat"]["close6"],P["wstat"]["jsr12"],w["winC12"],
      P["kernel"]["entries"],P["kernel"]["win"],P["kernel"]["winD0"],
      wf["all"],wf["valid"],wf["win"],
      sum(v for k,v in wf["byFamCls"].items() if k.endswith("HIT_DEF")),
      sum(v for k,v in wf["byFamCls"].items() if k.endswith("HIT_ENTRY")),
      sum(v for k,v in wf["byFamCls"].items() if k.endswith("RMW_HIT")),
      sum(v for k,v in wf["byFamCls"].items() if "MISS" in k or k.endswith(("NO_DEF_AT_ALL","UNRESOLVED","DEF_UNPREDICTABLE")))))
    site_rows.append([bi,sorted([[r["site"],r["fam"],r["n"],r["winLd"],r["cls"],r["consumed"]]
      for r in P["siteRows"]])])
    # R／O／X 笔数从事件流现算（流的规模本身也进钉表，口径与 witness 一致）
    nT=Counter(json.loads(x)["t"] for x in open(os.path.join(RUN,"b%d.jsonl"%bi),encoding="utf-8").read().strip().split("\n") if x.strip())
    abs_rows[-1]=abs_rows[-1]+(nT["R"],nT["O"],nT["X"])
wp=os.path.join(EV,"p5b70_witness.py")
src=open(wp,encoding="utf-8").read()
def block(tag,body):
    return "BEGIN %s"%tag, "END %s"%tag
def repl(src,tag,text):
    a=src.index("# BEGIN %s"%tag); b=src.index("# END %s"%tag)
    head=src[:a]; tail=src[b:]
    mid="# BEGIN %s\n%s\n# END %s"%(tag,text,src[b][6:].split("\n",1)[0])
    return head+mid+tail[b:]
abs_txt="PIN_ABS = [\n" + "\n".join("  %r,"%(r,) for r in abs_rows) + "\n]"
site_txt="PIN_SITE = [\n" + "\n".join("  (%d, %s),"%(b,json.dumps(rows,ensure_ascii=False)) for b,rows in site_rows) + "\n]"
# 简单可靠：按行重建
lines=src.split("\n"); out=[]; i=0
while i<len(lines):
    ln=lines[i]
    if ln.startswith("# BEGIN PIN_ABS"):
        out.append(ln)
        while not lines[i].startswith("# END PIN_ABS"): 
            i+=1
        out.extend(abs_txt.split("\n")); out.append(lines[i])
    elif ln.startswith("# BEGIN PIN_SITE"):
        out.append(ln)
        while not lines[i].startswith("# END PIN_SITE"):
            i+=1
        out.extend(site_txt.split("\n")); out.append(lines[i])
    else:
        out.append(ln)
    i+=1
open(wp,"w",encoding="utf-8").write("\n".join(out))
print("filled PIN_ABS %d 带 / PIN_SITE %d 带"%(len(abs_rows),len(site_rows)))
