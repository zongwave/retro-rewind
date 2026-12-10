#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b32 动态层：op 0x0F 十个记录节点的**自然样本**普查（只读 jsonl，不改行为）。

吃 tools/op0fcensus_static.js --nodes-json 生成的节点表，避免把节点地址抄第二遍。
判据各条独立，任何一条为空都要作为负面证据入正文（不是"没打印"）：
  [G1] 采集与确定性：事件计数、双跑是否逐字节相同（sha 由外部记录）
  [G2] 装载侧：[L] 的 idx 观测值域；17 个"链内含 op0F"的下标里真被装出过几个
  [G3] 节点侧：每个节点的 [D]（派发到此记录字节）／[O]（进 op0F 例程）／[OG]（门）／[W]（写回）计数＋证人
  [G4] park 值侧：[S] 里 b7=1 的选择子值域 vs 静态给的 park 候选（下标|0x80）
  [G5] 链连续性：相邻 [D] 的指针是否等于上一条 [T] 的 adv 结果（裁 op 0x0a 那条跨窗 jsr 有没有把 $29 改走）
       口径（P5b32 修正）：不看出入 caller，看**两圈之间 $29:$2A 的真实总线写手**——只有公共尾
       ph$0b13e/0b144 参与的对子才判 adv 连续性；装载站 ph$0ae2e/0ae33 单列（本就该换记录）；
       子流站 ph$0b126/0b129/0b12f/0b132 与 ph$0afe4/0afe7/0afed/0aff0 单列（它们把 $29 改到子记录，
       adv 连续性不适用）。首版按 caller 字段只排了装载站，把 13 对子流边界误记成 adv 不符。
  [G6] 派发器入口 caller 普查：kth=1 的调用者站分布（装载站是不是唯一入口）
  [G7] 与 P5b31 的对照：idx110 那条通道在全带下的计数
用法: p5b32_census.py --nodes nodes.json [--pair a.jsonl b.jsonl | jsonl ...] [--label NAME]
"""
import argparse, collections, hashlib, json, os, sys

def load(path):
    ev=[]
    with open(path, encoding="utf-8") as fh:
        for ln in fh:
            ln=ln.strip()
            if not ln: continue
            try: ev.append(json.loads(ln))
            except Exception: pass
    return ev

def sha(path):
    h=hashlib.sha256()
    with open(path,"rb") as fh:
        for b in iter(lambda: fh.read(1<<20), b""): h.update(b)
    return h.hexdigest()

def p5(n): return "ph$%05x"%n if isinstance(n,int) else (n or "-")

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--nodes", required=True)
    ap.add_argument("jsonl", nargs="*")
    ap.add_argument("--pair", nargs=2, default=None)
    ap.add_argument("--label", default="")
    a=ap.parse_args()
    nd=json.load(open(a.nodes, encoding="utf-8"))
    nodes=nd["nodes"]
    naddr={n["node"] for n in nodes}
    heads={}
    for n in nodes:
        if n["isHead"]: heads[n["node"]]=n["headIdx"]
        elif n["head"] is not None: heads.setdefault(n["head"],[]); heads[n["head"]]+=n["headRecIdx"]
    head_idx=sorted({i for v in heads.values() for i in v})
    files=a.jsonl+ (a.pair or [])
    if a.pair: files=[f for f in files if f not in a.pair]+a.pair
    print("# P5b32 动态层：op 0x0F 十节点自然样本普查　"+(a.label or ""))
    print("# 节点表来自静态层（%d 个节点／%d 个链内含 op0F 的表下标）"%(len(nodes),len(head_idx)))
    if a.pair:
        s1,s2=sha(a.pair[0]),sha(a.pair[1])
        print("## [G1] 双跑确定性：%s %s"%("PASS 两份 jsonl 逐字节相同" if s1==s2 else "FAIL 两份不同", ""))
        for f,s in zip(a.pair,(s1,s2)): print("     %s  sha256=%s…  %d 字节"%(os.path.basename(f),s[:16],os.path.getsize(f)))
    for path in files:
        ev=load(path)
        cnt=collections.Counter(e.get("t") for e in ev)
        print("")
        print("## ── 文件 %s"%os.path.basename(path))
        print("   [G1] 事件计数="+json.dumps(dict(sorted(cnt.items())),ensure_ascii=False))
        fr=[e for e in ev if e.get("t")=="F"]
        if fr: print("   帧覆盖 f%d–f%d（%d 帧）  lap %d–%d"%(min(e["f"] for e in fr),max(e["f"] for e in fr),len(fr),
              min(e.get("lap",-1) for e in fr),max(e.get("lap",-1) for e in fr)))
        # [G2] 装载侧
        Ls=[e for e in ev if e.get("t")=="L"]
        idxc=collections.Counter(e.get("idx") for e in Ls)
        hit={i:c for i,c in idxc.items() if i in head_idx}
        print("   [G2] [L] 表读=%d 次，idx 观测值域=%s"%(len(Ls),sorted(idxc)))
        print("        17 个含 op0F 的下标里真被装出＝%d 个：%s"%(len(hit),
              {("idx%d"%k):v for k,v in sorted(hit.items())} if hit else "无（一条都没装出）"))
        # [G3] 节点侧
        Ds=[e for e in ev if e.get("t")=="D"]; Os=[e for e in ev if e.get("t")=="O"]
        OGs=[e for e in ev if e.get("t")=="OG"]; Ws=[e for e in ev if e.get("t")=="W"]
        def phint(v):
            if not v: return None
            return int(v.replace("ph$",""),16) if isinstance(v,str) else v
        dcnt=collections.Counter(phint(e.get("ph")) for e in Ds)
        ocnt=collections.Counter(phint(e.get("ph")) for e in Os)
        ogc=collections.Counter(phint(e.get("ptrph")) for e in OGs)
        wcnt=collections.Counter(phint(e.get("ptrph")) for e in Ws)
        print("   [G3] 节点侧计数（D＝派发进该记录字节 / O＝进 op0F 例程 / OG＝门 / W＝写回 $43）：")
        print("        节点          操作数 头下标            D    O   OG    W   证人")
        for n in sorted(nodes,key=lambda x:x["node"]):
            na=n["node"]; wit=[]
            for e in Ws:
                if phint(e.get("ptrph"))==na:
                    wit.append("f%d/lap%d 槽%s %d→%d(操作数%s)"%(e["f"],e.get("lap",-1),e.get("slot"),
                        e.get("v43pre"),e.get("willWrite"),e.get("recp1")))
            mark="★" if n["isHead"] else " "
            print("      %s %-11s 0x%02x  %-14s %4d %4d %4d %4d   %s"%(mark,p5(na),n["operand"],
                  ",".join("idx%d"%i for i in (n["headIdx"] or n["headRecIdx"])),
                  dcnt.get(na,0),ocnt.get(na,0),ogc.get(na,0),wcnt.get(na,0),
                  (" ; ".join(wit[:4])+(" …共%d"%len(wit) if len(wit)>4 else "")) if wit else "无写回样本"))
        tot_d=sum(dcnt.get(n,0) for n in naddr); tot_w=sum(wcnt.get(n,0) for n in naddr)
        print("        十节点合计：D=%d  W=%d（其余 %d 个节点若全为 0，则是负面证据，不是漏打印）"%(
              tot_d,tot_w,sum(1 for n in naddr if dcnt.get(n,0)==0)))
        # 头记录本身有没有被派发过（kth=1）
        hd=collections.Counter(phint(e.get("ph")) for e in Ds if e.get("kth")==1)
        print("        含 op0F 的记录头被装载派发(kth=1)：%s"%{p5(h):c for h,c in sorted(hd.items()) if h in heads})
        # [G4] park 值侧＋逐候选对照表
        Ss=[e for e in ev if e.get("t")=="S"]
        parked=collections.Counter(e.get("v43") for e in Ss if e.get("b7")==1)
        cand={i|0x80 for v in heads.values() for i in v}
        print("   [G4] [S] 路由现场里 b7=1（park 态）的选择子值域＝%s（%d 条 b7=1 路由）"%(sorted(parked),sum(parked.values())))
        print("        落在 17 个 park 候选（下标|0x80）内的＝%s；不在候选内的＝%s"%(
              sorted(parked.keys() & cand), sorted(set(parked)-cand)))
        print("        [G4b] 逐候选对照（同一个数在两张表里的两种身份要分开数）：")
        print("              idx  记录头        park 值  [L]装载次数  [S]该 park 值路由次数  [D]kth=1 到达头")
        hd1=collections.Counter(phint(e.get("ph")) for e in Ds if e.get("kth")==1)
        for n in sorted(nodes,key=lambda x:x["node"]):
            ii=n["headIdx"] or n["headRecIdx"]
            for i in ii:
                print("              %-3d %-12s 0x%02x      %5d          %7d               %d"%(
                      i,p5(n["head"] if not n["isHead"] else n["node"]),i|0x80,
                      idxc.get(i,0),parked.get(i|0x80,0),hd1.get(n["head"] if not n["isHead"] else n["node"],0)))
        # [G3b] 游走集外的 op0F 执行（完整性检查：静态十条有没有漏）
        outside=[e for e in Ds if e.get("op")==0x0f and phint(e.get("ph")) not in naddr]
        outsideO=[e for e in Os if phint(e.get("ph")) not in naddr]
        print("   [G3b] 游走集**外**的 op0F 执行：[D] op=0xf 且 ph 不在十节点内＝%d；[O] ph 不在十节点内＝%d（>0 ⇒ 静态游走集漏了节点）"%(len(outside),len(outsideO)))
        print("        全局 op0F 例程执行总数 [O]=%d，已归属到十节点的＝%d"%(len(Os),sum(1 for e in Os if phint(e.get("ph")) in naddr)))
        # [G5] 链连续性（**只裁同一次装载内** kth 相邻的两条 [D]；跨装载本就该换记录址）
        #      分类依据＝两圈之间 $29:$2A 的真实写手，不是 [D] 的 caller 字段。
        dd=sorted([e for e in Ds],key=lambda e:e["s"]); Ts=sorted([e for e in ev if e.get("t")=="T"],key=lambda e:e["s"])
        Ptrs=sorted([e for e in ev if e.get("t")=="PTR"],key=lambda e:e["s"])
        def logint(v): return int(v.replace("$",""),16) if isinstance(v,str) else None
        TAIL={"ph$0b13e","ph$0b144"}
        LOAD={"ph$0ae2e","ph$0ae33"}
        SUBW={"ph$0b126","ph$0b129","ph$0b12f","ph$0b132","ph$0afe4","ph$0afe7","ph$0afed","ph$0aff0"}
        pairs=0; ok=0; bad=[]; unknown=0; nload=0; nsub=0; nother=0; opbucket={}
        subpat=collections.Counter(); subjump=collections.Counter(); mixpat=collections.Counter()
        for i in range(len(dd)-1):
            cur,nxt=dd[i],dd[i+1]
            if nxt.get("kth")!=cur.get("kth",0)+1 or nxt.get("lap")!=cur.get("lap") or nxt.get("f")!=cur.get("f"):
                continue          # 不是同一次装载内的下一圈
            who=collections.Counter(e.get("pc") for e in Ptrs if cur["s"]<e["s"]<nxt["s"])
            kinds=set()
            for pc,n in who.items():
                kinds.add("tail" if pc in TAIL else "load" if pc in LOAD else "sub" if pc in SUBW else "other?"+str(pc))
            if "load" in kinds: nload+=1; continue
            if any(k.startswith("other?") for k in kinds): nother+=1; mixpat[tuple(sorted(kinds))]+=1; continue
            if "sub" in kinds:
                nsub+=1; subpat[tuple(sorted(kinds))]+=1
                subjump[(p5(phint(cur.get("ph"))),p5(phint(nxt.get("ph"))))]+=1
                continue
            pairs+=1
            tails=[t for t in Ts if cur["s"]<t["s"]<nxt["s"]]
            if len(tails)!=1: unknown+=1; continue     # 公共尾条数与总线写手不一致也要单列
            a=tails[0]["adv"]; p1=logint(cur.get("log")); p2=logint(nxt.get("log"))
            if p1 is None or p2 is None: unknown+=1; continue
            if (p1+a)&0xffff==p2: ok+=1; opbucket[(cur.get("op"),True)]=opbucket.get((cur.get("op"),True),0)+1
            else:
                bad.append((cur["f"],cur.get("kth"),p5(phint(cur.get("ph"))),p5(phint(nxt.get("ph"))),a))
                opbucket[(cur.get("op"),False)]=opbucket.get((cur.get("op"),False),0)+1
        print("   [G5] 只由公共尾改址的相邻两圈：可判 %d 对＝相符 %d ＋ 不符 %d；无法判定 %d（恰一条公共尾之外还有别的写手／指针字段缺失）"%(
              pairs-unknown,ok,len(bad),unknown))
        print("        单列：装载站重新装载 %d 对／子流站改址 %d 对／出现未登记写手 %d 对"%(nload,nsub,nother))
        for k,v in subpat.most_common(3): print("          子流形状 %d× %s"%(v,"+".join(k)))
        for k,v in subjump.most_common(3): print("          子流跳转 %d× %s -> %s"%(v,k[0],k[1]))
        for k,v in mixpat.most_common(3): print("          !! 未登记写手 %d× %s"%(v,"+".join(k)))
        if bad: print("        不符样本（帧/kth/前址/后址/adv）："+str(bad[:6]))
        # [G5b] 同一批对子按"前一圈的 opcode"分桶：裁静态 [C4b] 那条跨窗调用口子
        #       （op 0x0a nested_dispatch_b08a 体内 jsr $c006@ph$0b08e 的 callee 是否改走 $29:$2A）。
        #       口径注意：ptr=fam 只把家族内写手放进流里，家族外写手不会显形；所以"相符"的含义是
        #       "callee 在这些样本里没把 $29 改成别的值"，要把写手归因还需 ptr=all（本带未跑）。
        print("   [G5b] 按前一圈 opcode 分桶（op 0x0a＝带跨窗 jsr $c006 的那条 op；OK＝后一圈指针＝前一圈＋adv）：")
        print("        "+("  ".join("op%02x:%d/%d"%(o,opbucket.get((o,True),0),opbucket.get((o,True),0)+opbucket.get((o,False),0)) for o in sorted({kk[0] for kk in opbucket})) if opbucket else "（无可判对子）"))
        n0a=opbucket.get((0x0a,True),0)+opbucket.get((0x0a,False),0)
        print("        ⇒ op 0x0a 可判 %d 对，其中 adv 相符 %d 对／不符 %d 对（不符>0 ⇒ 跨窗 callee 确实改走了 $29）"%(
              n0a,opbucket.get((0x0a,True),0),opbucket.get((0x0a,False),0)))
        ep=collections.Counter(1 for e in dd if e.get("kth")==1)
        print("        装载内圈数分布（kth→次数）＝%s"%{k:v for k,v in sorted(collections.Counter(e.get("kth") for e in dd).items())})
        # [G8] 每条写回的**装载圈内事件序列**（静态链预测 vs 动态事件，逐步可核）＋写回之后该槽的 $43 走向
        if Ws:
            ddS=sorted(Ds,key=lambda e:e["s"]); LS=sorted([e for e in ev if e.get("t")=="L"],key=lambda e:e["s"])
            Ps=sorted([e for e in ev if e.get("t")=="P"],key=lambda e:e["s"])
            print("   [G8] 写回事件的装载圈内序列（前找 kth=1、后找下一次装载或 kth=1）＋该槽后续 $43 写：")
            for w in sorted(Ws,key=lambda e:e["s"]):
                i0=max([d["s"] for d in ddS if d["s"]<=w["s"] and d.get("kth")==1]+[0])
                after=[d["s"] for d in ddS if d["s"]>w["s"] and d.get("kth")==1]
                i1=min(after+[w["s"]+10**9])
                seq=[d for d in ddS if i0<=d["s"]<=i1]
                arm=[l for l in LS if l["s"]<=w["s"]]
                la=arm[-1] if arm else None
                print("      f%s/lap%s 槽%s %s→%s｜装载 idx=%s s12=%s s11=%s（f%s）"%(
                      w["f"],w.get("lap",-1),w.get("slot"),w.get("v43pre"),w.get("willWrite"),
                      la.get("idx") if la else "?",la.get("s12") if la else "?",la.get("s11") if la else "?",la["f"] if la else "?"))
                print("        链＝"+" → ".join("%s(k%s,op%02x,f%s)"%(d.get("log"),d.get("kth"),d.get("op",0),d["f"]) for d in seq[:14]))
                nxt=[p for p in Ps if p["s"]>w["s"] and p.get("slot")==w.get("slot")][:3]
                print("        该槽后续 $43 写＝"+" | ".join("f%s %s→%s @c0=%s @pc=%s ⟨%s⟩"%(p["f"],p.get("vpre"),p.get("v"),
                      (p.get("c0") or {}).get("ph"),p.get("pc"),p.get("ownR") or "-") for p in nxt))
                print("        （每条形如 f帧 前值→后值 @c0=调用者站 @pc=写指令起始 ⟨归属例程⟩；c0 与 pc 是两个不同的量，不要混读）")
        # [G6] 入口 caller
        callers=collections.Counter((e.get("c0") or {}).get("ph") for e in dd if e.get("kth")==1)
        allo=collections.Counter((e.get("c0") or {}).get("ph") for e in dd)
        print("   [G6] [D] caller：kth=1 的调用站＝%s ｜ 全部 [D] 的调用站＝%s"%(
              {k:v for k,v in callers.items()}, {k:v for k,v in allo.items()}))
        # [G7] idx110 通道自洽
        tgt=[n for n in nodes if n["isHead"]]
        if tgt:
            na=tgt[0]["node"]
            print("   [G7] 对照 P5b31：头节点 %s（操作数 0x%02x，idx%s）本文件 D=%d O=%d W=%d"%(
                  p5(na),tgt[0]["operand"],",".join("0x%02x"%i for i in tgt[0]["headIdx"]),
                  dcnt.get(na,0),ocnt.get(na,0),wcnt.get(na,0)))
    return 0

if __name__=="__main__": sys.exit(main())
