#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b51 变异电池：把采证 jsonl 逐条变异，喂给 tools/armcond_life2.js，比对预期。
预期集合在跑之前写死，每条给理由；跑完不许回填。
分类：BASE 基线全绿／CAUGHT 指定判据必须变红／REGISTER 只有摘掉某判据才抓不到（记谁有牙）／
      VACUOUS 构造性空变异（预期仍全绿，登记"该处判据无牙"）／THROW 启动即抛／BAD 预期与实测不符。
判脏只认 stdout 里"结论行：FAIL=[...]"；rc≠0 且没有结论行＝崩溃，不是证据。"""
import json,os,subprocess,sys,re,tempfile
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
WS=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TOOL=os.path.join(WS,"tools","armcond_life2.js")
BASEF=sys.argv[1] if len(sys.argv)>1 else "/tmp/p5b51_b0.jsonl"
EV=[json.loads(l) for l in open(BASEF,encoding="utf-8").read().split("\n") if l.strip()]
tmp=tempfile.mkdtemp(prefix="p5b51bat")
def run(lines):
    f=os.path.join(tmp,"m.jsonl"); open(f,"w",encoding="utf-8").write("\n".join(json.dumps(x,ensure_ascii=False) for x in lines)+"\n")
    p=subprocess.run([NODE,TOOL,f,"--label","battery"],capture_output=True,text=True,timeout=300)
    m=re.search(r"结论行：FAIL=(\[.*?\])  OBS=(\[.*?\])",p.stdout)
    fails=json.loads(m.group(1)) if m else None
    return {"rc":p.returncode,"fails":fails,"err":p.stderr.strip().split("\n")[0][:160] if p.stderr else ""}
def W(fn):
    """fn 收一份深拷贝事件流，返回 (True/None, 备注)；返回 (False,reason) 表示构造失败（BAD）。"""
    import copy; ev=copy.deepcopy(EV)
    ok,why=fn(ev)
    if not ok: return {"构造失败":why}
    return run(ev)
def pred(ev,slot):
    """按采集侧同一口径重算同槽派发的 seq 序，供变异挑样本用。"""
    return sorted([d["s"] for d in ev if d["t"]=="D" and d["slot"]==slot])
def window(seqds,seqq):
    lo=-1; hi=10**18
    for s in seqds:
        if s<seqq: lo=s
        elif s>seqq: hi=s; break
    return lo,hi
# ── 变异定义（先写预期，再跑）───────────────────────────────────────────
def m_dropfall(ev):
    for b in ev:
        if b["t"]=="B" and b["br"]=="ph$87c1" and b["side"]=="fall": ev.remove(b); return True,""
    return False,"没有 ph$87c1 的 fall 样本"
def m_flipfall(ev):
    for b in ev:
        if b["t"]=="B" and b["br"]=="ph$866d" and b["side"]=="fall": b["side"]="taken"; return True,""
    return False,"无样本"
def m_dropsta(ev):
    for s in ev:
        if s["t"]=="S" and s["site"]=="ph$08681": ev.remove(s); return True,""
    return False,"无样本"
def m_movesta(ev):
    ss=[s for s in ev if s["t"]=="S" and s["site"]=="ph$08681"]
    es=[e for e in ev if e["t"]=="E" and e["rn"]=="anim6_timer_866b"]
    ds=pred(ev,ss[0]["slot"]); seqds=sorted([d["s"] for d in ev if d["t"]=="D" and d["slot"]==ss[0]["slot"]])
    brs=[b for b in ev if b["t"]=="B" and b["br"]=="ph$866d"]
    for e in es:
        lo,hi=window(seqds,e["s"])
        if not any(lo<b["s"]<hi and b["side"]=="taken" for b in brs): continue
        tgt=ss[0]; tgt["s"]=e["s"]+1; return True,""
    return False,"找不到 taken 窗口"
def m_unpair(ev):
    for s in ev:
        if s["t"]=="S" and s["paired"]: s["paired"]=0; return True,""
    return False,"无样本"
def m_dropw(ev):
    for w in ev:
        if w["t"]=="W" and w["ip"]=="ph$8681": ev.remove(w); return True,""
    return False,"无样本"
def m_unresw(ev):
    for w in ev:
        if w["t"]=="W" and w["ip"]=="ph$8782": w["ip"]=None; w["txt"]="(未反解)"; return True,""
    return False,"无样本"
def m_c5(ev):
    for d in ev:
        if d["t"]=="D" and d["slot"]==0: d["vc1"]=(d["vc1"]+1)&0xff; return True,""
    return False,"无样本"
def m_route(ev):
    """首版挑「第一条 i7>0 的派发」，结果那次调用的窗口里根本没有 E（路由到不含目标例程的
     * handler）⇒ 改了什么没有证人，实测 FAIL=[]＝构造性空变异（BAD）。
     * 重做：只挑**窗口里有 E**的那次派发，并把选择子换成同一观测带里另一个真实出现过的值。"""
    seqds={sl:sorted([x["s"] for x in ev if x["t"]=="D" and x["slot"]==sl]) for sl in range(7)}
    seen={x["i7"] for x in ev if x["t"]=="D"}
    for d in ev:
        if d["t"]!="D": continue
        lo,hi=window(seqds[d["slot"]],d["s"])
        if not any(e["t"]=="E" and e["slot"]==d["slot"] and lo<e["s"]<hi for e in ev): continue
        for cand in (d["i7"]-1,d["i7"]+1,d["i7"]+2):
            if cand>=0 and cand in seen:
                d["i7"]=cand; return True,"窗口里有 E 的派发，选择子改成带内真实值"
    return False,"无样本"
def m_orphan(ev):
    for s in ev:
        if s["t"]=="S" and s["site"]=="ph$087de": s["slot"]=6; return True,""
    return False,"无样本"
def m_spost(ev):
    for s in ev:
        if s["t"]=="S" and s["site"]=="ph$08681" and s["pre"]!=s["post"]: s["post"]=s["pre"]; return True,""
    return False,"无样本"
def m_other(ev):
    for b in ev:
        if b["t"]=="B" and b["side"]=="fall": b["side"]="other"; return True,""
    return False,"无样本"
def m_noguardall(ev):
    n=0
    for b in list(ev):
        if b["t"]=="B" and b["rn"]=="anim6_timer_866b": ev.remove(b); n+=1
    return n>0,"anim6 分支事件 %d 条全删"%n
def m_flipbit7all(ev):
    for d in ev:
        if d["t"]=="D" and d["slot"]==0: d["bit7"]=1-d["bit7"]
    return True,""
def m_dropP(ev):
    n=0
    for p in list(ev):
        if p["t"]=="P": ev.remove(p); n+=1
    return n>0,""
def m_onlyF(ev):
    for x in list(ev):
        if x["t"]!="F": ev.remove(x)
    return True,""
CASES=[
 ("base",           "BASE",     None,     "基线：四格全对角、C2/C3/C3e/C5/C6 全绿"),
 ("dropguardfall",  ("CAUGHT","C3@ph$087de"), m_dropfall,   "删掉 pose7scale_a 头守护的一次 fall 执行 ⇒ 那次 STA 成了「没有守卫直落的执行」，C3 的 FP 必须变红"),
 ("flipguardside",  ("CAUGHT","C3@ph$08681"), m_flipfall,   "把 anim6 头守护一次 fall 写成 taken，STA 事件留着 ⇒ 出现 taken 却执行，FP 必须变红"),
 ("dropsta",        ("CAUGHT","C3@ph$08681"), m_dropsta,    "删掉 anim6 站点一次 STA，守卫那次仍是 fall ⇒ FN 必须变红（C6 计数也会露）"),
 ("movesta",        ("CAUGHT","C3@ph$08681"), m_movesta,    "把一次 STA 挪进头守护走 taken 的调用窗口 ⇒ 跳腿却执行，FP 必须变红"),
 ("unpairsta",      ("CAUGHT","C2"),          m_unpair,     "把一条 STA 的配对标记摘掉 ⇒ 归属判据必须变红"),
 ("dropw",          ("CAUGHT","C6"),          m_dropw,      "删掉名册内站的一条总线写 ⇒ W 与 S 的逐站计数恒等必须破"),
 ("unresw",         ("CAUGHT","C0-Wunres"),   m_unresw,     "让一条总线写反解不出写指令 ⇒ 采集自检必须变红（不能拿未知当无害）"),
 ("c5counter",      ("CAUGHT","C5"),          m_c5,         "把一次派发的 $03c1,x 现场改 1 ⇒ Δ$03c1 与「后一次 bit7==0」的恒等必须破"),
 ("routesel",       ("CAUGHT","C3e"),         m_route,      "把一次派发的 $43,x 低 7 位改成别的合法值 ⇒ 向量表入口与执行例程的吻合必须破"),
 ("orphanslot",     ("CAUGHT","C3d@ph$087de"),m_orphan,     "把一条 STA 记到没有任何派发的槽 6 ⇒ 它落不进任何调用窗口，C3d 必须变红"),
 ("sabpost",        ("CAUGHT","C6"),          m_spost,      "把一条 STA 的 post 写回 pre ⇒ 同槽同值配对必须失配"),
 ("sideother",      ("CAUGHT","C0-Bside"),    m_other,      "把一条分支落点写成第三种 ⇒ 采集自检必须变红"),
 ("noguardall",     ("CAUGHT","C1b@ph$08681"),m_noguardall, "删掉 anim6 全部头守护事件但留着 STA ⇒ 「站点有执行而守卫零样本」必须判红，不能只降 OBS"),
 ("flipbit7all",    ("CAUGHT","C5"),          m_flipbit7all,"把槽 0 全部派发的 bit7 取反 ⇒ C5 的 Δ$03c1,x 恒等必须破。首版预期写成 VACUOUS（以为 bit7 只有描述性证人），实测 FAIL=[\"C5\"]＝预期错了：ph$080b4 的 inc $03c1,x 坐在 bmi ph$80b7 之前，这条计数恒等本身就是 bit7 的第二个机器证人，不只是 C4 的表格。"),
 ("dropP",          ("VACUOUS",),             m_dropP,      "删掉全部绕过腿/汇合点事件：P 层已按静态可达性降格为观察量（落点是两腿汇合点，不构成跳过证据）⇒ 无牙，登记"),
 ("onlyF",          ("VACUOUS",),             m_onlyF,      "只留帧事件：各判据对空集都是真 ⇒ 空带全绿＝采集侧零事件自检的职责，不在分析层"),
]
out=[]; tally={}
def cls(exp,res):
    if isinstance(exp,str): exp=(exp,)
    if exp[0]=="BASE": return "BASE" if res["fails"]==[] else "BAD"
    if exp[0]=="CAUGHT": return "CAUGHT" if (res["fails"] and any(exp[1] in f for f in res["fails"])) else "BAD"
    if exp[0]=="VACUOUS": return "VACUOUS" if res["fails"]==[] else "BAD"
    return "BAD"
def emit(name,exp,tag,res,why):
    tally[tag]=tally.get(tag,0)+1
    out.append("%-16s %-9s 预期=%s  理由=%s" % (name,tag,"|".join(str(x) for x in exp),why))
    out.append("                 实测 FAIL="+json.dumps(res["fails"],ensure_ascii=False)+" rc="+str(res["rc"])+(" stderr="+res["err"] if res["err"] else ""))
for name,exp,fn,why in CASES:
    if fn is None: res=run(EV)
    else:
        r=fn and W(fn)
        if "构造失败" in r:
            tally["BAD"]=tally.get("BAD",0)+1
            out.append("%-16s %-9s 构造失败：%s"%(name,"BAD",r["构造失败"])); continue
        res=r
    emit(name,exp,cls(exp,res),res,why)
# THROW 两条（不经过 W）
for name in ["throw_missing","throw_corrupt"]:
    if name=="throw_missing": f=os.path.join(tmp,"nope.jsonl"); p=subprocess.run([NODE,TOOL,f],capture_output=True,text=True,timeout=60)
    else:
        f=os.path.join(tmp,"bad.jsonl"); open(f,"w").write('{"t":"F"\nnot json\n')
        p=subprocess.run([NODE,TOOL,f],capture_output=True,text=True,timeout=60)
    ok = p.returncode!=0 and "结论行" not in p.stdout
    tally["THROW" if ok else "BAD"]=tally.get("THROW" if ok else "BAD",0)+1
    out.append("%-16s %-9s rc=%d stderr=%s"%(name,"THROW" if ok else "BAD",p.returncode,p.stderr.strip().split("\n")[0][:120]))
print("\n".join(out))
print("电池合计："+json.dumps(tally,ensure_ascii=False))
print("分类口径：CAUGHT=指定判据变红／BASE=基线全绿／VACUOUS=构造性空变异（判据无牙，登记）／THROW=启动即抛／BAD=预期与实测不符")
sys.exit(1 if tally.get("BAD") else 0)
