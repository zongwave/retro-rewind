#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b32 广度普查聚合器：把多盘 jsonl 压成一行一盘的四项判据＋总计行。

只读 jsonl，不改行为；口径与 p5b32_census.py 完全一致（同一份 nodes.json、同一套事件类型），
差别只在「每盘一行」而不是「每盘一节」，便于 19+2 盘的聚合负面证据入正文。
四项判据（任一项为空/为零都要当负面证据读，不是「没打印」）：
  A 装载侧：[L] 次数、idx 观测值域、17 个含 op0F 下标里真被装出几个
  B 节点侧：头节点（ph$0bdaa）的 D/O/OG/W 与 9 个站内节点的 D/O/OG/W 合计
  C 完整性：游走集**外**的 op0F 执行（[D] op=0xf 与 [O] 两个口径）
  D 链侧：装载内最大圈数与两圈间未登记 $29 写手（应为 0）
用法: p5b32_sweep_agg.py --nodes nodes.json [--grep PAT] jsonl ...
"""
import argparse, collections, json, os, sys

TAIL={"ph$0b13e","ph$0b144"}
LOAD={"ph$0ae2e","ph$0ae33"}
SUBW={"ph$0b126","ph$0b129","ph$0b12f","ph$0b132","ph$0afe4","ph$0afe7","ph$0afed","ph$0aff0"}

def load(path):
    ev=[]
    with open(path,encoding="utf-8") as fh:
        for ln in fh:
            ln=ln.strip()
            if not ln: continue
            try: ev.append(json.loads(ln))
            except Exception: pass
    return ev

def phint(v):
    if not v: return None
    return int(v.replace("ph$",""),16) if isinstance(v,str) else v

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--nodes",required=True)
    ap.add_argument("jsonl",nargs="*")
    a=ap.parse_args()
    nd=json.load(open(a.nodes,encoding="utf-8")); nodes=nd["nodes"]
    naddr={n["node"] for n in nodes}
    heads={}
    for n in nodes:
        if n["isHead"]: heads[n["node"]]=n["headIdx"]
        elif n["head"] is not None: heads.setdefault(n["head"],[]); heads[n["head"]]+=n["headRecIdx"]
    head_idx=sorted({i for v in heads.values() for i in v})
    head_nodes={n["node"] for n in nodes if n["isHead"]}
    inner_nodes=naddr-head_nodes
    tot=collections.Counter(); totidx=collections.Counter(); rows=[]
    for path in a.jsonl:
        if not os.path.exists(path):
            rows.append((os.path.basename(path),"缺文件")); continue
        ev=load(path)
        F=[e for e in ev if e.get("t")=="F"]
        Ls=[e for e in ev if e.get("t")=="L"]
        Ds=[e for e in ev if e.get("t")=="D"]
        Os=[e for e in ev if e.get("t")=="O"]
        OGs=[e for e in ev if e.get("t")=="OG"]; Ws=[e for e in ev if e.get("t")=="W"]
        Ptrs=[e for e in ev if e.get("t")=="PTR"]
        Ts=[e for e in ev if e.get("t")=="T"]
        idxc=collections.Counter(e.get("idx") for e in Ls)
        hit={i:c for i,c in idxc.items() if i in head_idx}
        hd_d=sum(1 for e in Ds if phint(e.get("ph")) in head_nodes)
        hd_o=sum(1 for e in Os if phint(e.get("ph")) in head_nodes)
        hd_og=sum(1 for e in OGs if phint(e.get("ptrph")) in head_nodes)
        hd_w=sum(1 for e in Ws if phint(e.get("ptrph")) in head_nodes)
        in_d=sum(1 for e in Ds if phint(e.get("ph")) in inner_nodes)
        in_o=sum(1 for e in Os if phint(e.get("ph")) in inner_nodes)
        in_og=sum(1 for e in OGs if phint(e.get("ptrph")) in inner_nodes)
        in_w=sum(1 for e in Ws if phint(e.get("ptrph")) in inner_nodes)
        out_d=sum(1 for e in Ds if e.get("op")==0x0f and phint(e.get("ph")) not in naddr)
        out_o=sum(1 for e in Os if phint(e.get("ph")) not in naddr)
        dd=sorted(Ds,key=lambda e:e["s"])
        maxk=max([e.get("kth",0) for e in dd],default=0); other=0
        def li(v): return int(v.replace("$",""),16) if isinstance(v,str) else None
        a_ok=0; a_all=0
        for i in range(len(dd)-1):
            cur,nxt=dd[i],dd[i+1]
            if nxt.get("kth")!=cur.get("kth",0)+1 or nxt.get("lap")!=cur.get("lap") or nxt.get("f")!=cur.get("f"): continue
            who=set(e.get("pc") for e in Ptrs if cur["s"]<e["s"]<nxt["s"])
            for pc in who:
                if pc not in TAIL and pc not in LOAD and pc not in SUBW: other+=1; break
            if who-TAIL: continue
            ts=[t for t in Ts if cur["s"]<t["s"]<nxt["s"]]
            if len(ts)!=1 or cur.get("op")!=0x0a: continue
            p1=li(cur.get("log")); p2=li(nxt.get("log"))
            if p1 is None or p2 is None: continue
            a_all+=1
            if (p1+ts[0]["adv"])&0xffff==p2: a_ok+=1
        rows.append((os.path.basename(path),"%d"%(max(e["f"] for e in F)+1 if F else 0)))
        rows[-1]=rows[-1]+(len(Ls),sum(hit.values()),",".join(str(i) for i in sorted(hit)) or "-",
                           "%d/%d/%d/%d"%(hd_d,hd_o,hd_og,hd_w),"%d/%d/%d/%d"%(in_d,in_o,in_og,in_w),
                           out_d,out_o,maxk,other,"%d/%d"%(a_ok,a_all),
                           ",".join(str(i) for i in sorted(idxc)) or "-")
        tot["frames"]+=int(rows[-1][1]); tot["L"]+=len(Ls); tot["Lhit"]+=sum(hit.values()); tot["hitfiles"]+=(1 if hit else 0)
        tot["hdW"]+=hd_w; tot["hdO"]+=hd_o; tot["inD"]+=in_d; tot["inO"]+=in_o
        tot["outD"]+=out_d; tot["outO"]+=out_o; tot["other"]+=other; tot["files"]+=1
        tot["aok"]+=a_ok; tot["aall"]+=a_all
        for i,c in idxc.items(): totidx[i]+=c
    print("# P5b32 广度普查聚合（每盘一行；D/O/OG/W 顺序＝派发进记录字节／进 op0F 例程／门／写回 $43）")
    print("%-22s %8s %5s %4s %-16s %-12s %-12s %5s %5s %4s %5s %7s  %s"%("盘","帧数","[L]","命中装载","命中下标","头节点D/O/OG/W","9站内D/O/OG/W","外D","外O","最大圈","未登记写手","op0a连续","[L] idx 值域"))
    for r in rows:
        if len(r)<11: print("%-22s %s"%r); continue
        print("%-22s %8s %5d %4d %-16s %-12s %-12s %5d %5d %4d %5d %7s  %s"%r)
    print("-"*120)
    print("合计 %d 盘／%d 帧／[L] 装载 %d 次（其中装载到含 op0F 下标 %d 次／%d 盘）／头节点写回 %d／op0F 例程 %d／9 站内节点 D %d O %d／游走集外 op0F D %d O %d／未登记写手 %d／op 0x0a 跨窗 callee 之后 adv 连续 %d/%d 对"%(
          tot["files"],tot["frames"],tot["L"],tot["Lhit"],tot["hitfiles"],tot["hdW"],tot["hdO"],tot["inD"],tot["inO"],tot["outD"],tot["outO"],tot["other"],tot["aok"],tot["aall"]))
    print("全部盘合计的 [L] idx 观测值域＝%s"%sorted(totidx))
    print("17 个含 op0F 的下标＝%s"%head_idx)
    return 0

if __name__=="__main__": sys.exit(main())
