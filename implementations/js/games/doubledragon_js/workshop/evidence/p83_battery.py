#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b83 变异电池：证明 evidence/p83_attribute.py 的十层证人与三条门槛各自有牙。
判据本身是纯复算（读三条事件流＋live golden＋roster），所以变异一律走 env P83_MUT 钩子
（钩子只在电池里被点亮，缺省档全绿）；THROW 族走输入文件／参数缺陷。
分类口径（与 P5b81/P5b82 一致）
  BASE      缺省档绿，且两跑 stdout 逐字节相同
  CAUGHT    注入缺陷后必须红，且红因含指定关键词
  REGISTER  摘腿对拍：同一变异「腿在时红／腿摘后绿」＝那条腿是承重腿；
            另一格＝「腿摘后仍红」＝两条腿冗余，摘一条不够
  VACUOUS   构造性空变异：不但要绿，还要 stdout 与缺省档**逐字节相同**（写明为什么看不见）
  NOGRIP    明知没牙的口径边界：绿但统计数会变（写进证据文「本批不证明」，不是缺陷）
            winopen 实测归此类而非 VACUOUS：把下界开成闭区间后，模型自己那一笔写也进窗口，
            「窗口干净」计数从 537 全体位移，但值链门槛看的是**最后一笔**，模型写在最前 ⇒ 判定不变。
  MISSED    期望红却绿   ／   BAD  红因不在指定关键词里，或绿档意外红
用法: python3 evidence/p83_battery.py [--only id,id] [--src 事件流目录]"""
import json,os,sys,subprocess,tempfile,filecmp
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
NL=chr(10)
JUDGE=os.path.join(HERE,"p83_attribute.py"); ROSTER=os.path.join(W,"tools","p83_roster.js")
SRC=(sys.argv[sys.argv.index("--src")+1] if "--src" in sys.argv
     else os.environ.get("P83_SRC") or "/tmp/p83")   # ★runs.sh 用 env 传本次运行目录：不读 env 会静默跑成缺省目录
ONLY=set(x.strip().split(",")) if "--only" in sys.argv else None
BATT=tempfile.mkdtemp(prefix="p83_batt_")
def run(env=None,args=None,cwd=W):
    e=dict(os.environ);e["P83_SRC"]=SRC
    for k,v in (env or {}).items(): e[k]=v
    p=subprocess.run([sys.executable,JUDGE] if args is None else args,cwd=cwd,
                     capture_output=True,text=True,env=e)
    return p.returncode,p.stdout,p.stderr
def core(out):
    # 比"读数本体"：去掉回显档名的一行头与 JSON 行（内含 mut 字段），否则变异档永远不可能逐字节同
    return "".join(l+NL for l in out.split(NL) if not (l.startswith("== ") or l.startswith("JSON ")))
def base_out():
    rc,out,err=run(); assert rc==0 and "FAILtags=[]" in out,"缺省档就不绿，电池无从谈起:"+out[-600:]
    return out
BASE=base_out()
assert "FAILtags=[]" in BASE
def tags(out):
    for ln in out.split(chr(10)):
        if ln.startswith("FAILtags="): return json.loads(ln[len("FAILtags="):])
    return None
# (id, 类, env, 期望)  期望：CAUGHT=红因须含的关键词串；其余见 classify
CASES=[
 ("base","BASE",{},None),
 ("dropw","CAUGHT",{"P83_MUT":"dropw"},"通道有洞"),
 ("droprow","CAUGHT",{"P83_MUT":"droprow"},"对齐前提破"),
 ("swapframe","CAUGHT",{"P83_MUT":"swapframe"},"（对齐不成立）"),
 ("angpoison","CAUGHT",{"P83_MUT":"angpoison"},"三计数"),
 ("cvpoison","CAUGHT",{"P83_MUT":"cvpoison"},"inp.cv7_vs_myCV7"),
 ("samevalapply","CAUGHT",{"P83_MUT":"samevalapply"},"总三计数"),
 ("nastric","CAUGHT",{"P83_MUT":"nastric"},"归属未闭合"),
 ("hix","CAUGHT",{"P83_MUT":"hix"},"值链未闭合"),
 ("cvpoison-nocvleg","REGISTER",{"P83_MUT":"cvpoison,nocvleg"},None),
 ("angpoison-nocvleg","REGISTER",{"P83_MUT":"angpoison,nocvleg"},"三计数"),
 ("farw","VACUOUS",{"P83_MUT":"farw"},None),
 ("anchorX","VACUOUS",{"P83_MUT":"anchorX"},None),
 ("winopen","NOGRIP",{"P83_MUT":"winopen"},None),
 ("dupsame","NOGRIP",{"P83_MUT":"dupsame"},None),
 ("live-missing","THROW",{"P83_LIVE":os.path.join(BATT,"nope.jsonl")},None),
 ("roster-corrupt","THROW",{"P83_ROSTER":os.path.join(BATT,"bad.json")},None),
 ("roster-noarg","THROW",{},"node"),
]
os.makedirs(BATT,exist_ok=True)
open(os.path.join(BATT,"bad.json"),"w",encoding="utf-8").write("{not json")
rows=[];cnt=collections=None
import collections
cnt=collections.Counter();bad=0
print("== P5b83 变异电池  格数=%d"%len(CASES,))   # 头部不印运行目录＝归档逐字节可比
for cid,kind,env,expect in CASES:
    if ONLY and cid not in ONLY: continue
    if env.get("__tool") or kind=="THROW" and cid=="roster-noarg":
        pass
    if cid=="roster-noarg":
        rc,out,err=run(args=["node",ROSTER],cwd=W); got="throw" if rc!=0 and "Error" in err+out else ("rc%s"%rc)
        ok=(got=="throw")
    else:
        rc,out,err=run(env)
        if kind=="BASE":
            rc2,out2,_=run(env); ok=(rc==0 and out==out2); got="绿/两跑逐字节%s"%("同" if out==out2 else "异")
        elif kind=="CAUGHT":
            tg=tags(out) or []
            ok=(rc!=0 and any(expect in t for t in tg))
            got="红 %d 条"%len(tg) if rc!=0 else "绿"
            if rc!=0 and not any(expect in t for t in tg): got="BAD 红因不含「%s」：%s"%(expect,tg[0][:60]);bad+=1
        elif kind=="REGISTER":
            other=dict(env);other["P83_MUT"]=env["P83_MUT"].replace(",nocvleg","")
            rc0,out0,_=run(other); tg0=tags(out0) or []
            ok=(rc0!=0 and rc==0) if expect is None else (rc!=0 and any(expect in t for t in (tags(out) or [])))
            got="腿摘后%s（对照腿在时红 %d 条）"%("绿" if rc==0 else "仍红",len(tg0))
        elif kind=="VACUOUS":
            ok=(rc==0 and core(out)==core(BASE))
            got="绿且读数本体与缺省档逐字节%s"%("同" if core(out)==core(BASE) else "异")
        elif kind=="NOGRIP":
            ok=(rc==0 and core(out)!=core(BASE)); got="绿但统计数会变（%s）"%("是" if core(out)!=core(BASE) else "否")
        elif kind=="THROW":
            ok=(rc!=0 and "Traceback" in err); got="启动即抛" if ok else "rc%s 无 traceback"%rc
    cnt[cid if kind in ("THROW",) else kind]+=1 if ok else 0
    cnt["TOTAL"]+=1
    if not ok: bad+=1
    print("  [%s] %-20s %-9s %s"%("PASS" if ok else "FAIL",cid,kind,got))
print("分类计数="+json.dumps({k:v for k,v in sorted(cnt.items()) if k!="TOTAL"},ensure_ascii=False))
print("BAD/MISSED 总数=%d"%(bad,))
if bad: print("（有 FAIL 格）电池目录=%s 可进去手跑复核"%BATT)
sys.exit(1 if bad else 0)
