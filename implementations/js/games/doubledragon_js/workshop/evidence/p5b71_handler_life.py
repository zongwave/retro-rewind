#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b71 分析器：handler 级运动参数生命周期（纯取证，零规则落地）。

只答一条问题：**每个 handler（链＋`$43,x` 索引＋例程名）在它自己的执行窗内，
对运动参数做了什么——从哪条指令取得、是否修改、改完流向哪里。**

输入＝P5b70 量具跑出的事件流（`<runDir>/b{N}.jsonl` ＋ `b{N}.json`），不重跑机器：
  窗口＝一次开括号（事件 `O`，标识＝开括号 seq）。括号配对按 LIFO 栈复算并逐笔校验
  `chain/idx/slot` 三项一致（X 事件不带开括号 seq，只能靠结构配对；不一致即计数上报）。
  写作 `V`（剔除 RMW 回读）与内核入口 `K`（`kind=="kernel"`）按事件自带的 `ws` 归窗——
  `ws` 由量具在事件发生时刻取自栈顶窗，与闭合配对无关，因此归窗不受配对启发式影响。
  `T`（`$9FBF` 尾入口）不入账（p5b70 口径：消费与内核账都不认它）。
本文件**只现算**，不手抄任何数字；机器可读汇总用 `--json` 导出给证人复算。
用法: python3 evidence/p5b71_handler_life.py [runDir=/tmp/p70_run] [--json OUT] [--bands 0,1,2,3]
"""
import json, os, sys
from collections import Counter, defaultdict

RANK = {"X":0,"O":1,"V":2,"K":3,"R":4,"T":5}
FAMS = ("i43","ang","dist")
OKIND = ("同窗","跨窗","旧写无窗")
SRCK = ("self","sameH","otherH","outside","none")
ARGS = sys.argv[1:]

def argv_num(name, dflt):
    if name in ARGS:
        i = ARGS.index(name)
        return ARGS[i+1] if i+1 < len(ARGS) else dflt
    return dflt

RUN = sys.argv[1] if len(sys.argv) > 1 and not sys.argv[1].startswith("--") else "/tmp/p70_run"
BANDS = [int(x) for x in argv_num("--bands", os.environ.get("P71_BANDS","0,1,2,3")).split(",") if x.strip()!=""]
JSON_OUT = argv_num("--json", None)
assert BANDS and all(0 <= b < 4 for b in BANDS), "--bands 只能是 0..3"
def H5(n): return "ph$%05x" % n if isinstance(n,int) else str(n)

def newH():
    return {"chain":"","idx":None,"handler":None,"slots":set(),"win":0,"winK":0,"winKpos":0,
            "kD":Counter(),"kWin":0,"ldDistWin":0,"ldAngWin":0,"noTouchWin":0,
            "cls":{f:Counter() for f in FAMS},"cons":{f:Counter() for f in FAMS},
            "dOut":Counter(),"angOut":Counter(),"sites":{f:set() for f in FAMS},
            "ldDefs":{f:Counter() for f in FAMS},"span":Counter(),
            "src":Counter(),"srcSite":Counter(),"srcF":Counter(),"winV":{f:[] for f in FAMS}}

agg = {}; rows = []
for bi in BANDS:
    E = [json.loads(x) for x in open(os.path.join(RUN,"b%d.jsonl" % bi),encoding="utf-8").read().strip().split("\n") if x.strip()]
    E.sort(key=lambda e:(e["s"],RANK[e["t"]]))
    P = json.load(open(os.path.join(RUN,"b%d.json" % bi),encoding="utf-8"))
    wins = {}; stack = []; xKeyMismatch = []; xOrphan = []
    for e in E:
        t = e["t"]
        if t == "O":
            wins[e["s"]] = {"ws":e["s"],"f":e["f"],"chain":e["chain"],"idx":e["idx"],"slot":e["slot"],
                            "handler":e.get("handler"),"tgt":e.get("tgt"),"depth":e.get("depth"),
                            "V":[],"K":[],"closed":None,"src":None,"srcSite":None}
            stack.append(e["s"]); continue
        if t == "X":
            if not stack:
                if len(xOrphan) < 5: xOrphan.append(e)
                continue
            w = wins[stack.pop()]
            if (w["chain"],w["idx"],w["slot"]) != (e["chain"],e["idx"],e["slot"]):
                if len(xKeyMismatch) < 5:
                    xKeyMismatch.append({"ws":w["ws"],"xf":e["f"],"open":[w["chain"],w["idx"],w["slot"]],
                                         "close":[e["chain"],e["idx"],e["slot"]]})
            w["closed"] = {"cf":e["f"],"span":e["span"],"how":e.get("how"),"nmi":e.get("nmi",0)}
            continue
        if t == "V":
            if e.get("rmwRead") or e.get("ws") is None: continue
            w = wins.get(e["ws"])
            if w is not None: w["V"].append(e)
            continue
        if t == "K":
            if e["kind"] != "kernel" or e.get("ws") is None: continue
            w = wins.get(e["ws"])
            if w is not None: w["K"].append(e)
    unclosed = len(stack)
    # 换人（consumed=="O"）拆分：沿流维护每族每槽最近一笔写（量具只在非 RMW 回读上挂 pending，同口径）
    last = {}; osplit = Counter(); opair = Counter()
    for e in E:
        if e["t"]!="V" or e.get("rmwRead"): continue
        key = (e["fam"], e["slot"]); p = last.get(key)
        if p is not None and p.get("consumed")=="O":
            if p.get("ws") is None: kind = "旧写无窗"
            elif e.get("ws") is not None and p["ws"]==e["ws"]: kind = "同窗"
            else: kind = "跨窗"
            osplit[(e["fam"],kind)] += 1
            opair[(e["fam"],p["site"],e["site"],kind,p["f"],e["f"])] += 1
        last[key] = e
    # ── 内核窗的 d 来源归属（本批核心问题：内核吃到的这个 d 是谁写的）──────────────
    # 沿流维护每槽最近一笔 dist 有效写；窗内内核入口回溯该写的归属窗，分五类：
    # self＝本窗自装；sameH＝同 handler 组的早先窗装；otherH＝别的 handler 的窗装；
    # outside＝窗外装载（扫描环／主循环／NMI 等）；none＝流里查无来源（带起点之前）。
    lastD = {}; ksrc = Counter(); ksrcMismatch = []
    for e in E:
        if e["t"]=="V" and e["fam"]=="dist" and not e.get("rmwRead"):
            lastD[e["slot"]] = e; continue
        if e["t"]!="K" or e["kind"]!="kernel" or e.get("ws") is None: continue
        w = wins.get(e["ws"])
        if w is None: continue
        p = lastD.get(e["slot"])
        if p is None: src = "none"
        elif p.get("ws") == w["ws"]: src = "self"
        elif p.get("ws") is None: src = "outside"
        else:
            pw = wins.get(p["ws"])
            src = "sameH" if (pw is not None and (pw["chain"],pw["idx"],pw["handler"])
                              == (w["chain"],w["idx"],w["handler"])) else "otherH"
        ksrc[src] += 1
        w["src"] = src; w["srcSite"] = p["site"] if p is not None else None
        if p is not None and p["post"] != e["d"] and len(ksrcMismatch) < 24:
            ksrcMismatch.append({"band":bi,"f":e["f"],"slot":e["slot"],"kernelD":e["d"],
                                 "prevPost":p["post"],"prevSite":p["site"],"prevF":p["f"],
                                 "chain":w["chain"],"idx":w["idx"],"handler":w["handler"]})
    # 结构恒等
    kw = Counter(len(w["K"]) for w in wins.values())
    vw = Counter()
    for w in wins.values():
        for fam in FAMS: vw[(fam, sum(1 for e in w["V"] if e["fam"]==fam))] += 1
    orphanV = sum(1 for e in E if e["t"]=="V" and not e.get("rmwRead") and e.get("ws") is not None
                  and e["ws"] not in wins)
    orphanK = sum(1 for e in E if e["t"]=="K" and e["kind"]=="kernel" and e.get("ws") is not None
                  and e["ws"] not in wins)
    noHand = sum(1 for w in wins.values() if w["handler"] is None)
    dupWins = []; multiK = []
    for w in wins.values():
        if len(w["K"]) > 1 and len(multiK) < 24:
            multiK.append({"band":bi,"f":w["f"],"chain":w["chain"],"idx":w["idx"],
                           "handler":w["handler"],"slot":w["slot"],"n":len(w["K"])})
        for fam in FAMS:
            g = [e for e in w["V"] if e["fam"]==fam]
            if len(g) > 1 and len(dupWins) < 24:
                dupWins.append({"band":bi,"fam":fam,"f":w["f"],"chain":w["chain"],"idx":w["idx"],
                                "handler":w["handler"],"slot":w["slot"],"n":len(g),
                                "sites":["%s %s→%s@%s"%(e["site"],e["pre"],e["post"],H5(e.get("dph")))
                                         for e in g],
                                "kD":[k["d"] for k in w["K"]],"closed":w["closed"]})
    spanH = {c:Counter() for c in ("C6","C12")}
    for w in wins.values():
        if w["closed"] is not None: spanH[w["chain"]][w["closed"]["span"]] += 1
    # handler 聚合
    H = defaultdict(newH)
    for w in wins.values():
        S = H[(w["chain"], w["idx"], w["handler"])]
        S["chain"]=w["chain"]; S["idx"]=w["idx"]; S["handler"]=w["handler"]
        S["slots"].add(w["slot"]); S["win"] += 1
        if w["closed"] is not None: S["span"][w["closed"]["span"]] += 1
        for e in w["K"]:
            S["winK"] += 1; S["kD"][e["d"]] += 1; S["kWin"] += 1 if e["win"] else 0
            if e["d"] > 0: S["winKpos"] += 1
            S["src"][w["src"]] += 1
            if w["src"] != "self" and w["srcSite"]: S["srcSite"][w["srcSite"]] += 1
        for e in w["V"]:
            f = e["fam"]
            S["sites"][f].add(e["site"]); S["cls"][f][e["cls"]] += 1
            S["cons"][f][e["consumed"] or "PENDING"] += 1
            S["winV"][f].append({"site":e["site"],"pre":e["pre"],"post":e["post"],
                                 "dph":e.get("dph"),"dtxt":e.get("dtxt"),"f":e["f"],
                                 "consumed":e["consumed"],"cls":e["cls"]})
            if e.get("dph") is not None: S["ldDefs"][f][H5(e["dph"])+" "+(e.get("dtxt") or "")] += 1
            if f=="dist": S["dOut"][e["post"]] += 1
            if f=="ang": S["angOut"][e["post"]] += 1
        if any(e["fam"]=="dist" for e in w["V"]): S["ldDistWin"] += 1
        if any(e["fam"]=="ang" for e in w["V"]): S["ldAngWin"] += 1
        if not w["V"] and not w["K"]: S["noTouchWin"] += 1
    agg[bi] = {
        "band":bi,"tape":P["tape"],"from":P["from"],"frames":P["frames"],
        "opens":sum(1 for e in E if e["t"]=="O"),"closes":sum(1 for e in E if e["t"]=="X"),
        "windows":len(wins),"winClosed":len(wins)-unclosed,"unclosed":unclosed,
        "xKeyMismatch":len(xKeyMismatch),"xKeyMismatchEx":xKeyMismatch,
        "xOrphan":len(xOrphan),"xOrphanEx":xOrphan,
        "winWithV":sum(1 for w in wins.values() if w["V"]),"winWithK":sum(1 for w in wins.values() if w["K"]),
        "winQuiet":sum(1 for w in wins.values() if not w["V"] and not w["K"]),
        "kPerWin":dict(sorted(kw.items())),"vPerWin":{"%s:%d"%(f,n):c for (f,n),c in sorted(vw.items())},
        "orphanV":orphanV,"orphanK":orphanK,"noHandler":noHand,
        "dupWins":dupWins,"multiK":multiK,
        "spanHist":{c:dict(sorted(spanH[c].items())) for c in spanH},
        "spanMax":{c:(max(spanH[c]) if spanH[c] else 0) for c in spanH},
        "Vwin":sum(len(w["V"]) for w in wins.values()),
        "VwinPub":sum(1 for w in wins.values() for e in w["V"] if e["win"]),
        "Kwin":sum(len(w["K"]) for w in wins.values()),
        "KwinPub":sum(1 for w in wins.values() for e in w["K"] if e["win"]),
        "ksrc":{k:ksrc.get(k,0) for k in SRCK},"ksrcTotal":sum(ksrc.values()),
        "ksrcMismatch":ksrcMismatch,"ksrcMismatchN":len(ksrcMismatch),
        "osplit":{"%s|%s"%k:v for k,v in sorted(osplit.items())},
        "opairTotal":sum(osplit.values()),
        "pairs":[[a,b,c,d,e1,e2,n] for (a,b,c,d,e1,e2),n in sorted(opair.items(), key=lambda x:(-x[1],str(x[0])))],
        "handlers":[{"chain":v["chain"],"idx":v["idx"],"handler":v["handler"],"slots":sorted(v["slots"]),
                     "win":v["win"],"winK":v["winK"],"winKpos":v["winKpos"],"kWin":v["kWin"],
                     "ldDistWin":v["ldDistWin"],"ldAngWin":v["ldAngWin"],"noTouchWin":v["noTouchWin"],
                     "kD":dict(sorted(v["kD"].items())),
                     "cls":{f:dict(v["cls"][f]) for f in FAMS},
                     "cons":{f:dict(v["cons"][f]) for f in FAMS},
                     "dOut":dict(sorted(v["dOut"].items())),"angOut":dict(sorted(v["angOut"].items())),
                     "sites":{f:sorted(v["sites"][f]) for f in FAMS},
                     "ldDefs":{f:dict(sorted(v["ldDefs"][f].items(), key=lambda x:-x[1])) for f in FAMS},
                     "span":dict(sorted(v["span"].items())),
                     "src":{k:v["src"].get(k,0) for k in SRCK},
                     "srcSite":dict(sorted(v["srcSite"].items(), key=lambda x:-x[1])[:6]),
                     "nV":{f:len(v["winV"][f]) for f in FAMS}}
                    for v in H.values()],
        "p71_ref":{"windows_total":P["meta"]["windows"]["total"],"kernel_win":P["kernel"]["win"],
                   "writes_inWindow":P["writes"]["inWindow"],"writes_valid":P["writes"]["valid"],
                   "consumedTot":P["writes"]["consumedTot"],"kernel_tail9":P["kernel"]["tail9"],
                   "unclosedAtEnd":P["wstat"]["unclosedAtEnd"],
                   "spanMax6":P["meta"]["windows"]["spanMax6"],"spanMax12":P["meta"]["windows"]["spanMax12"],
                   "nmiInside":P["meta"]["windows"]["nmiInside"]},
    }
    for k,v in H.items(): rows.append((bi,)+k+(v,))

def top(d,n=4): return " ".join("%s:%s"%(a,b) for a,b in sorted(d.items(), key=lambda x:(-x[1],str(x[0])))[:n])
def sitestr(S,f):
    if not S["sites"][f]: return "—"
    c = Counter(e["site"] for e in S["winV"][f]); parts = []
    for site,n in c.most_common(3):
        d = Counter(H5(e["dph"])+" "+(e.get("dtxt") or "") for e in S["winV"][f] if e["site"]==site)
        parts.append("%s×%d(%s)"%(site.replace("ph$","$"),n,top(d,1)))
    return " ".join(parts) + ("" if len(c)<=3 else "…共%d站"%len(c))

print("## T0 结构恒等（逐带现算）\n")
def g(bi,path,dflt=0):
    o=agg[bi]
    for k in path.split("."):
        if not isinstance(o,dict) or k not in o: return dflt
        o=o[k]
    return o
print("| 项目 | %s |"%" | ".join("带 %d"%b for b in BANDS))
print("|---|%s|"%"|".join("---" for _ in BANDS))
for nm,path in [("开括号 O 事件数","opens"),("闭括号 X 事件数","closes"),("窗口数（栈配对的开括号）","windows"),
                ("其中闭合","winClosed"),("未闭合（流尾栈深）","unclosed"),
                ("X 配对键位失配","xKeyMismatch"),("X 落空（栈已空）","xOrphan"),
                ("含写作的窗","winWithV"),("含内核入口的窗","winWithK"),
                ("既无写作也无内核的窗","winQuiet"),
                ("窗内写作笔数","Vwin"),("窗内写作（发布窗）","VwinPub"),
                ("窗内内核入口","Kwin"),("窗内内核入口（发布窗）","KwinPub"),
                ("悬空写作 ws 找不到窗","orphanV"),("悬空内核 ws 找不到窗","orphanK"),
                ("无 handler 归属的窗","noHandler")]:
    print("| %-26s | %s |"%(nm," | ".join(str(g(bi,path)) for bi in BANDS)))
print("| 每窗内核入口数分布 | %s |"%" | ".join(str(agg[bi]["kPerWin"]) for bi in BANDS))
for f in FAMS:
    print("| 每窗 %s 写作次数分布 | %s |"%(f," | ".join(
        str({int(k.split(":")[1]):v for k,v in agg[bi]["vPerWin"].items() if k.startswith(f+":")}) for bi in BANDS)))
print("| span 直方图 C6 | %s |"%" | ".join(str(agg[bi]["spanHist"]["C6"]) for bi in BANDS))
print("| span 直方图 C12 | %s |"%" | ".join(str(agg[bi]["spanHist"]["C12"]) for bi in BANDS))
print("\n**恒等要求**：`窗内内核入口`＝p5b70 已钉 `kernel.win`；`窗内写作（发布窗）`＝p5b70 已钉 "
      "`writes.inWindow`（量具口径 `win&&chain`，本器口径「窗内且发布窗」，两者等价因为量具里 `ws` 与 "
      "`chain` 同生同灭）；`悬空`/`无 handler`/`未闭合`/`X 配对键位失配`/`X 落空` 必须全 0；"
      "`每窗内核入口数`只允许 0 或 1；`span` 逐链上界必须等于 p5b70 钉的 `spanMax6/spanMax12`。\n")
print("| 交叉核对（p5b70 发表数 vs 本器现算） | 带 | kernel.win | 窗内 K | 一致 | windows.total | 窗数 | 一致 | inWindow | 窗内写作（发布窗） | 一致 | wstat.unclosed | 本器未闭合 | spanMax6 钉/现算 | spanMax12 钉/现算 |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for bi in BANDS:
    a=agg[bi]; r=a["p71_ref"]
    print("| 带 %d | %d | %d | %s | %d | %d | %s | %d | %d | %s | %d | %d | %d/%d | %d/%d |"%(
        bi,r["kernel_win"],a["Kwin"],r["kernel_win"]==a["Kwin"],
        r["windows_total"],a["windows"],r["windows_total"]==a["windows"],
        r["writes_inWindow"],a["VwinPub"],r["writes_inWindow"]==a["VwinPub"],
        r["unclosedAtEnd"],a["unclosed"],r["spanMax6"],a["spanMax"]["C6"],r["spanMax12"],a["spanMax"]["C12"]))

print("\n## T1 handler 生命周期主表（多带合并；键＝链＋`$43,x`＋例程名）\n")
M = defaultdict(newH)
for (b,chain,idx,h,v) in rows:
    S=M[(chain,idx,h)]
    S["chain"]=chain; S["idx"]=idx; S["handler"]=h
    S["win"]+=v["win"]; S["winK"]+=v["winK"]; S["winKpos"]+=v["winKpos"]; S["kD"].update(v["kD"])
    S["kWin"]+=v["kWin"]; S["ldDistWin"]+=v["ldDistWin"]; S["ldAngWin"]+=v["ldAngWin"]
    S["noTouchWin"]+=v["noTouchWin"]; S["slots"]|=set(v["slots"])
    for f in FAMS:
        S["cons"][f].update(v["cons"][f]); S["cls"][f].update(v["cls"][f])
        S["sites"][f]|=set(v["sites"][f]); S["ldDefs"][f].update(v["ldDefs"][f])
        S["winV"][f].extend(v["winV"][f])
    S["dOut"].update(v["dOut"]); S["angOut"].update(v["angOut"])
    S["src"].update(v["src"]); S["srcSite"].update(v["srcSite"]); S["span"].update(v["span"])
print("| 链 | $43,x | 例程 | 窗数 | 装 dist 窗 | 含内核窗 | 内核窗 d>0 | 内核吃到 d | d 来源（self/sameH/otherH/outside/none）|")
print("|---|---|---|---|---|---|---|---|---|")
for (chain,idx,h),S in sorted(M.items(), key=lambda x:(-x[1]["winK"],-x[1]["win"],str(x[0]))):
    print("| %s | %s | %s | %d | %d | %d | %d | %s | %s |"%(
        chain,idx,h,S["win"],S["ldDistWin"],S["winK"],S["winKpos"],top(S["kD"],6),
        "/".join(str(S["src"].get(k,0)) for k in SRCK)))
print("\n### T1b 装载站与去向（同上键；装载站＝窗内该族写手，括号内是该站最近 def 读数）\n")
print("| 链 | $43,x | 例程 | 窗数 | dist 装载站 | dist 类别 | ang 装载站 | i43 装载站 | d 出口值 | ang 出口值 | 消费去向 | 来源站（非 self 的内核窗） |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|")
for (chain,idx,h),S in sorted(M.items(), key=lambda x:(-x[1]["winK"],-x[1]["win"],str(x[0]))):
    cons=" ".join("%s→%s"%(f,top(S["cons"][f],3)) for f in FAMS if any(S["cons"][f].values()))
    print("| %s | %s | %s | %d | %s | %s | %s | %s | %s | %s | %s | %s |"%(
        chain,idx,h,S["win"],sitestr(S,"dist"),top(S["cls"]["dist"],3),sitestr(S,"ang"),sitestr(S,"i43"),
        top(S["dOut"],5),top(S["angOut"],4),cons or "—",
        top(S["srcSite"],3) or "—"))

print("\n## T2 换人（consumed=O）拆分：同窗／跨窗／旧写无窗（逐带）\n")
print("| 家族 × 类型 | %s | 合计 |"%(" | ".join("带 %d"%b for b in BANDS)))
print("|---|%s|---|"%"|".join("---" for _ in BANDS))
tot=Counter()
for f in FAMS:
    for kind in OKIND:
        vals=[agg[b]["osplit"].get("%s|%s"%(f,kind),0) for b in BANDS]
        tot[f]+=sum(vals)
        print("| %s × %s | %s | %d |"%(f,kind," | ".join(str(v) for v in vals),sum(vals)))
refO=sum(v for b in BANDS for k,v in agg[b]["p71_ref"]["consumedTot"].items() if k.endswith("|O"))
print("\n恒等：三桶合计 %d 必须等于 p5b70 `consumedTot` 里 `|O` 合计 %d（本器只认非 RMW 回读，与量具 pending 同口径）；"
      "带 0 单独核对＝%d vs %d。"%(
    sum(tot.values()), refO,
    sum(agg[0]["osplit"].values()) if 0 in agg else 0,
    sum(v for k,v in agg[0]["p71_ref"]["consumedTot"].items() if k.endswith("|O")) if 0 in agg else 0))
print("\n明细（写手→抢先者，按笔数前 16；类型＝被抢先那一笔的归属）：\n")
pmx=Counter(); pfirst={}
for bi in BANDS:
    for f,a,b_,kind,pf,ef,n in agg[bi]["pairs"]:
        pmx[(f,a,b_,kind)]+=n
        pfirst.setdefault((f,a,b_,kind),(bi,pf,ef))
print("| 家族 | 被抢先的写站 | 抢先写站 | 类型 | 笔数 | 首例（带/被抢先帧→抢先帧） |")
print("|---|---|---|---|---|---|")
for (f,a,b_,kind),c in pmx.most_common(16):
    bi,pf,ef = pfirst[(f,a,b_,kind)]
    print("| %s | %s | %s | %s | %d | 带%d f%s→f%s |"%(f,a,b_,kind,c,bi,pf,ef))

print("\n## T3 例外普查（有则逐笔列全，无则写 0）\n")
print("| 例外 | 逐带 |")
print("|---|---|")
for nm in ("orphanV","orphanK","noHandler","unclosed","xKeyMismatch","xOrphan","ksrcMismatchN"):
    print("| %s | %s |"%(nm," / ".join(str(agg[b][nm]) for b in BANDS)))
for f in FAMS:
    print("| 每窗 %s 写作 >1 次 | %s |"%(f," / ".join(str(sum(v for k,v in agg[b]["vPerWin"].items()
          if k.startswith(f+":") and int(k.split(":")[1])>1)) for b in BANDS)))
print("| 每窗内核入口 >1 | %s |"%(" / ".join(str(sum(v for k,v in agg[b]["kPerWin"].items() if k>1)) for b in BANDS)))
print("| 内核入口的 d ≠ 同槽最近一笔 dist 写 post | %s |"%(" / ".join(str(agg[b]["ksrcMismatchN"]) for b in BANDS)))
dups=[(b,d) for b in BANDS for d in agg[b]["dupWins"]]
if dups:
    print("\n### T3a 每窗同族写作 >1 的逐笔明细（全量 %d 条）\n"%len(dups))
    print("| 带 | 家族 | f | 链 | $43,x | 例程 | 槽 | 笔数 | 逐笔（站 pre→post@def） | 窗内内核 d | 闭合 |")
    print("|---|---|---|---|---|---|---|---|---|---|---|")
    for b,d in dups:
        print("| %d | %s | %d | %s | %s | %s | %d | %d | %s | %s | %s |"%(
            d["band"],d["fam"],d["f"],d["chain"],d["idx"],d["handler"],d["slot"],d["n"],
            " ／ ".join(d["sites"]), d["kD"],
            "span%s/%s"%(d["closed"]["span"],d["closed"]["how"]) if d["closed"] else "未闭合"))
mism=[d for b in BANDS for d in agg[b]["ksrcMismatch"]]
if mism:
    print("\n### T3b 内核 d 与最近 dist 写 post 不符的逐笔明细（全量 %d 条）\n"%len(mism))
    print("| 带 | f | 槽 | 内核 d | 最近写 post | 最近写站 | 最近写帧 | 链 | $43,x | 例程 |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for d in mism:
        print("| %d | %d | %d | %d | %s | %s | %s | %s | %s | %s |"%(
            d["band"],d["f"],d["slot"],d["kernelD"],d["prevPost"],d["prevSite"],d["prevF"],
            d["chain"],d["idx"],d["handler"]))
mks=[d for b in BANDS for d in agg[b]["multiK"]]
if mks:
    print("\n### T3c 每窗内核入口 >1 的逐笔明细（全量 %d 条）\n"%len(mks))

nameBoth = {}
for (c,i,h) in M: nameBoth.setdefault(h,set()).add(c)
sharedNames = sorted([n for n,cs in nameBoth.items() if len(cs)>1])
print("\n按**例程名**同时出现在两条链的例程共 %d 个：%s"%(
    len(sharedNames), ", ".join("%s(%s)"%(n,"+".join(sorted(nameBoth[n]))) for n in sharedNames[:20])))
print("按键（链＋`$43,x`＋例程名）的 handler 组共 %d 组；含内核尾 %d 组；"
      "组窗数合计 %d 必须等于逐带窗数合计 %d；组含内核窗合计 %d 必须等于逐带窗内内核 %d。"%(
    len(M), sum(1 for S in M.values() if S["winK"]), sum(S["win"] for S in M.values()),
    sum(agg[b]["windows"] for b in BANDS), sum(S["winK"] for S in M.values()),
    sum(agg[b]["Kwin"] for b in BANDS)))
quiet = sorted([(S["win"],c,i,h) for (c,i,h),S in M.items() if S["winK"]==0 and not any(S["cls"][f] for f in FAMS)], reverse=True)
print("既不含内核尾、窗内也完全不碰三族参数的 handler 组共 %d 组（窗数降序前 12）：%s"%(
    len(quiet), ", ".join("%s/%s(窗%d)"%(c,i,w) for w,c,i,h in quiet[:12])))

print("\n## T4 槽位视角（每槽被多少窗处理、内核吃到 d 的分布；多带合并）\n")
SW=defaultdict(lambda: {"win":Counter(),"kD":Counter(),"src":Counter()})
for (b,chain,idx,h,v) in rows:
    for s in v["slots"]:
        SW[s]["win"][(chain,idx,h)]+=v["win"]
        SW[s]["kD"].update(v["kD"]); SW[s]["src"].update(v["src"])
print("| 槽 | 窗数 | 参与的 handler 组数 | 内核吃到 d | d 来源 self/sameH/otherH/outside/none |")
print("|---|---|---|---|---|")
for s in sorted(SW):
    print("| %d | %d | %d | %s | %s |"%(s,sum(SW[s]["win"].values()),len(SW[s]["win"]),
          top(SW[s]["kD"],8),"/".join(str(SW[s]["src"].get(k,0)) for k in SRCK)))

print("\n## T5 内核窗的 d 来源归属（多带合并；本批核心读数）\n")
KS=Counter()
for b in BANDS: KS.update(agg[b]["ksrc"])
tot=sum(KS.values())
print("| 来源 | 含义 | 窗内核入口数 | 占比 |")
print("|---|---|---|---|")
MEAN={"self":"本窗自己写 $0316 后立刻被自己的内核吃掉",
      "sameH":"同 handler 组的早先窗写下的值一直存活到本窗",
      "otherH":"别的 handler 的执行窗写下的值存活到本窗",
      "outside":"最近一笔 dist 写发生在任何 handler 窗之外（扫描环／主循环／中断）",
      "none":"流里查不到该槽此前任何 dist 写（带起点之前）"}
for k in SRCK:
    print("| %s | %s | %d | %.1f%% |"%(k,MEAN[k],KS[k],100.0*KS[k]/tot if tot else 0))
print("\n恒等：五类合计 %d 必须等于逐带窗内内核入口合计 %d；逐带五类之和亦须等于该带窗内内核入口数。\n"%(
    tot,sum(agg[b]["Kwin"] for b in BANDS)))
SRC=Counter()
for (c,i,h),S in M.items(): SRC.update(S["srcSite"])
print("非 self 的内核窗里，最近一笔 dist 写的站名分布（前 12）：%s"%top(SRC,12))

if JSON_OUT:
    json.dump(agg, open(JSON_OUT,"w",encoding="utf-8"), ensure_ascii=False)
    print("\n[json] 汇总已写 %s"%JSON_OUT)
