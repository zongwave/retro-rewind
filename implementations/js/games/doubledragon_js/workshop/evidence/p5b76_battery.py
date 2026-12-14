#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b76 证人变异电池：往干预读数里注入已知缺陷，看 p5b76_witness 的红是否**恰好**落在指定判据上。
用法: python3 evidence/p5b76_battery.py <RUN_DIR> [--probe]   # --probe＝只打印实测归因（want 先跑空期望）
构造纪律（沿用 P5b44/P5b73/P5b75）：
  · 每条变异只改一处；每个用例一个独立目录（基线/各腿文件全部 symlink，只把被改的那件落成实档），
    不改 /tmp/p76 原件；用例目录不删（沙箱禁 rm），跑完打印路径供人复核。
  · want 先用 --probe 取实测红集合再回填，不凭想象写期望。
  · 期望为空的用例＝该变异对本证人构造性不可见（VACUOUS），必须写明为什么，不许留成"没红也没事"。
  · M15/M16 打的是采集器自身的守卫（不是判据），期望＝进程非零退出且错误串命中，记 THROW。
"""
import json,os,sys,subprocess,collections,importlib.util
RUN=os.path.abspath(sys.argv[1]); PROBE="--probe" in sys.argv
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
spec=importlib.util.spec_from_file_location("wit76",os.path.join(HERE,"p5b76_witness.py"))
wit=importlib.util.module_from_spec(spec); spec.loader.exec_module(wit)
FILES=["baseline.jsonl","baseline.json"]+["%s.%s"%(l,e) for l in
       ("U_land","V_land","U_ang","V_ang","N_inert") for e in ("jsonl","json","mut.json")]
def jl(d,f): return [json.loads(x) for x in open(os.path.join(d,f),encoding="utf-8")]
def wr(d,f,obj,text=None):
    p=os.path.join(d,f)
    if os.path.islink(p) or os.path.exists(p): os.remove(p)
    with open(p,"w",encoding="utf-8") as fh: fh.write(text if text is not None else (
        "\n".join(json.dumps(o,ensure_ascii=False,sort_keys=True) for o in obj)+"\n"
        if isinstance(obj,list) else json.dumps(obj,ensure_ascii=False,indent=1)))
def wrj(d,f,o):
    p=os.path.join(d,f)
    if os.path.islink(p) or os.path.exists(p): os.remove(p)
    json.dump(o,open(p,"w",encoding="utf-8"),ensure_ascii=False,indent=1)
def touch(d,f,fn):            # 改 jsonl 里满足 fn 的第一笔事件
    A=jl(d,f); hit=0
    for e in A:
        if fn(e): hit+=1; break
    assert hit==1,"选事件条件命中 %d 次"%hit
    wr(d,f,A); return A
def clone(case):
    d="/tmp/p76_batt/%s"%case; os.makedirs(d,exist_ok=True)
    for f in FILES:
        t=os.path.join(d,f)
        # 每轮强制重挂：上一轮的改写会落成实档留在用例目录里，复用它＝拿被污染过的输入做变异
        # （M02 的计数断言在第二轮当场抓到这件事，见证据文自纠条）
        if os.path.lexists(t): os.remove(t)
        os.symlink(os.path.join(RUN,f),t)
    return d
def base_j(d):               # leg json 里 wstat 的某项
    return json.load(open(os.path.join(d,"U_land.json"),encoding="utf-8"))
CASES=[]
def case(name,kind,fn,want,note,vac=False): CASES.append((name,kind,fn,sorted(want),note,vac))

def m_addwin(d):     # 把基线那一笔 O 塞回干预腿（伪造"路由还在"）
    b=[e for e in jl(d,"baseline.jsonl") if e["t"]=="O" and e["chain"]=="C12" and e["f"]==3760 and e["slot"]==0]
    assert len(b)==1; A=jl(d,"U_land.jsonl"); A.append(dict(b[0],s=999991)); wr(d,"U_land.jsonl",A)
def m_delwin(d):
    A=[e for e in jl(d,"V_land.jsonl") if not (e["t"]=="O" and e["chain"]=="C12" and e["f"]==3758 and e["slot"]==0)]
    assert len(A)==len(jl(d,"V_land.jsonl"))-1; wr(d,"V_land.jsonl",A)
def m_handler(d):
    def fn(e):
        if e["t"]=="O" and e["chain"]=="C12" and e["f"]==3758 and e["slot"]==0: e["handler"]="bogus_handler_ffff"; return True
    return touch(d,"V_land.jsonl",fn)
def m_idx(d):
    def fn(e):
        if e["t"]=="O" and e["chain"]=="C12" and e["f"]==3758 and e["slot"]==0: e["idx"]=24; return True
    return touch(d,"V_land.jsonl",fn)
def m_prefix(d):
    def fn(e):
        if e["t"]=="R" and e["f"]==3300: e["raw"]=(e["raw"]+1)&0xff; return True
    return touch(d,"U_land.jsonl",fn)
def m_wstat(d):
    j=json.load(open(os.path.join(d,"U_land.json"),encoding="utf-8")); j["wstat"]["close12ok"]-=1; wrj(d,"U_land.json",j)
def m_meta(d):
    j=json.load(open(os.path.join(d,"V_land.json"),encoding="utf-8")); j["meta"]["windows"]["c6"]+=1; wrj(d,"V_land.json",j)
def m_clobber(d):
    j=json.load(open(os.path.join(d,"U_land.mut.json"),encoding="utf-8")); j["poke"]["restore"]["clobber"]=1; wrj(d,"U_land.mut.json",j)
def m_cur(d):              # 还原点现值被机器改过＝真 clobber
    j=json.load(open(os.path.join(d,"V_land.mut.json"),encoding="utf-8"))
    j["poke"]["restore"]["cur"]=(j["poke"]["restore"]["cur"]+1)&0xff; wrj(d,"V_land.mut.json",j)
def m_nmi(d):
    j=json.load(open(os.path.join(d,"U_land.mut.json"),encoding="utf-8")); j["poke"]["restore"]["intrInside"]=1; wrj(d,"U_land.mut.json",j)
def m_norest(d):
    j=json.load(open(os.path.join(d,"U_land.mut.json"),encoding="utf-8")); j["poke"].pop("restore"); wrj(d,"U_land.mut.json",j)
def m_delinner(d):
    A=jl(d,"V_ang.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="V" and e["site"]=="ph$181bd" and e["f"]==3797]
    assert len(k)==1; wr(d,"V_ang.jsonl",[e for i,e in enumerate(A) if i!=k[0]])
def m_siteswap(d):
    def fn(e):
        if e["t"]=="V" and e["site"]=="ph$181bd" and e["f"]==3797: e["site"]="ph$181c0"; return True
    return touch(d,"V_ang.jsonl",fn)
def m_slotk(d):
    def fn(e):
        if e["t"]=="K" and e["f"]==3799 and e["slot"]==0 and e["ang"]==0: e["slot"]=1; return True
    return touch(d,"V_ang.jsonl",fn)
def m_inertbyte(d):
    def fn(e):
        if e["t"]=="V" and e["f"]==3800 and e["fam"]=="ang": e["post"]=(e["post"]+1)&0xff; return True
    return touch(d,"N_inert.jsonl",fn)
def m_anchorrow(d):
    def fn(e):
        if e["t"]=="R" and e["s"]==4718: e["raw"]=0x5a; return True
    return touch(d,"U_land.jsonl",fn)
def m_vacuous(d):
    def fn(e):
        if e["t"]=="V" and e["f"]==3800 and e["fam"]=="ang": e["consumed"]="Z"; return True
    return touch(d,"V_ang.jsonl",fn)
def m_badspec(d):
    r=subprocess.run(["node",os.path.join(W,"tools","p5b76_bit7_intervene.js"),"--band","0",
                      "--mut","3760:0:to9","--json","/tmp/p76_batt/_x.json"],
                     capture_output=True,text=True,timeout=600)
    assert r.returncode!=0 and "--mut" in (r.stderr+r.stdout),"坏 spec 没抛错"
def m_nomiss(d):
    r=subprocess.run(["node",os.path.join(W,"tools","p5b76_bit7_intervene.js"),"--band","0","--frames","6000",
                      "--mut","9999:0:to1","--json","/tmp/p76_batt/_y.json"],
                     capture_output=True,text=True,timeout=1800)
    assert r.returncode!=0 and "没命中" in (r.stderr+r.stdout),"到站守卫没抛错"

case("M01_forge_win","stream",m_addwin,["D.route.U_land"],"把基线那笔 C12 窗口塞回 to0 腿 ⇒ 伪造路由仍在")
case("M02_drop_win","stream",m_delwin,["D.route.V_land"],"删掉 to1 腿新增的窗口 ⇒ 路由没翻转")
case("M03_handler","stream",m_handler,["D.key.V_land"],"新增窗口指向假 handler ⇒ 键表比对失配")
case("M04_idx7","stream",m_idx,["D.idx.V_land"],"新增窗口 idx7 与基线低 7 位不符")
case("M05_prefix","stream",m_prefix,["C.prefix.U_land", "G.before.U_land"],"poke 之前的流被改 ⇒ 单变量性根本不该成立")
case("M06_wstat","json",m_wstat,["E.wstat.U_land"],"分支层计数与路由层不再同向")
case("M07_meta","json",m_meta,["E.meta.V_land"],"窗口汇总 c6 与干预无关却动了")
case("M08_clobber","mut",m_clobber,["B.clobberflag.U_land"],"还原点现值≠干预写入（机器自己先改过）")
case("M08b_cur","mut",m_cur,["B.clobber.V_land", "B.clobberflag.V_land"],"还原点现值被机器改过＝真 clobber")
case("M09_nmi","mut",m_nmi,["B.nmi.U_land"],"poke 窗口内进了中断 ⇒ 单变量性存疑")
case("M10_norestore","mut",m_norest,["B.clobber.U_land", "B.clobberflag.U_land", "B.nmi.U_land", "B.restore.U_land", "B.restoreph.U_land"],"mutlog 没有还原现场")
case("M11_delinner","stream",m_delinner,["F.inner.V_ang"],"新增窗口体里那笔 ang 写被删")
case("M12_site","stream",m_siteswap,["F.inner.V_ang"],"新增窗口体写的站点被换")
case("M13_slot","stream",m_slotk,["G.ktshape.V_ang", "G.kttheta.V_ang"],"次生 K 差异从纯 θ 变成换槽")
case("M14_inert","stream",m_inertbyte,["I.inert.N_inert"],"写入同值的空腿却出现了差异")
case("M15_anchorraw","stream",m_anchorrow,["B.rseq.leg.U_land"],"锚点 R 记的不是翻位后的值（口径①被破）")
case("M16_vacuous","stream",m_vacuous,[],"只改 consumed＝本证人有意排除的口径",vac=True)
case("M17_badspec","throw",m_badspec,[],"--mut 规格非法")
case("M18_nomiss","throw",m_nomiss,[],"选站没到站 ⇒ 采集器必须拒绝出数")

tot=collections.Counter(); rows=[]
for name,kind,fn,want,note,vac in CASES:
    d=clone(name)
    if kind=="throw":
        try:
            fn(d); got=[]; status="THROW"          # 断言活着＝非法输入/没到站确实被拒
        except AssertionError as e:
            got=["未抛错:"+str(e)]; status="BAD"
    else:
        fn(d)
        fails,_,_=wit.evaluate(d,W=W)
        got=sorted({x.split("(")[0] for x in fails})
        if vac: status="VACUOUS" if not got else "BAD"
        elif not got and not want: status="BASE"
        elif got==want: status="CAUGHT"
        elif got and not want: status="MISSED"
        else: status="BAD"
    rows.append((name,status,got,note))
    tot[status]+=1
    if PROBE: print("%-16s %-8s got=%s" % (name,status,got))
if not PROBE:
    for name,status,got,note in rows:
        if status!="CAUGHT": print("  %-16s %-8s %s"%(name,status,got))
print("TOTAL",dict(tot))
print("电池红在判据集合≠指定集合的条目数=",sum(1 for n,s,g,_ in rows if s in ("MISSED","BAD")))
