#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b86 变异电池：证明 θ 装载通道这条链上，判据与裁剪工具各自都有牙。

两类格子（口径同 P5b81..85）
  judge 侧  对**已入库的通道件**做内存内注入（env P86_MUT），不重跑任何东西；
  tool 侧   对**源流**做注入（改一个 JSON 字段），重跑 tools/p86_load_channel.js，
            要求非零退出且红因含指定关键词——源流是本批唯一的外部输入，
            它一旦被改歪，裁剪必须当场拒绝，而不是安静地产出一份错件。

分类口径
  BASE      缺省档绿，且两跑 stdout 逐字节相同
  CAUGHT    注入后必须红（judge 侧＝FAIL 行含关键词；tool 侧＝非零退出且输出含关键词）
  REGISTER  承重腿对拍：变异＋摘腿 ⇒ 绿（＝这条腿不是摆设）
  VACUOUS   构造性空变异：绿，且产出的通道件与干净档逐字节相同（必须写明为什么看不见）
  MISSED    期望红却绿 ／ BAD＝红因不含关键词／工具或判据崩
用法: P86_SRC=<通道件目录> P86_SRCDIR=<源流目录> python3 evidence/p86_battery.py [--jobs 8] [--only a,b]"""
import json,os,sys,subprocess,tempfile,filecmp,copy
from concurrent.futures import ThreadPoolExecutor
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
NL=chr(10)
JUDGE=os.path.join(HERE,"p86_channel_check.py")
TOOL=os.path.join(W,"tools","p86_load_channel.js")
SRC=os.environ.get("P86_SRC") or "/tmp/p86"
SRCDIR=os.environ.get("P86_SRCDIR") or "/tmp/p85_reuse"
BANDC=os.environ.get("P86_BATTERY_BAND","tape_advL4")
BANDS_FULL=os.environ.get("P86_BANDS","tape_advL4,tape_play_l12,tape_2p")
ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(",")) if "--only" in sys.argv else None
JOBS=int(sys.argv[sys.argv.index("--jobs")+1]) if "--jobs" in sys.argv else 8
BAT=tempfile.mkdtemp(prefix="p86_batt_")
def tags(out): return [l[len("FAIL "):] for l in out.split(NL) if l.startswith("FAIL ")]
def judge(env=None):
    e=dict(os.environ); e["P86_SRC"]=SRC; e["P86_BANDS"]=BANDS_FULL
    for k,v in (env or {}).items(): e[k]=v
    p=subprocess.run([sys.executable,JUDGE],cwd=W,capture_output=True,text=True,env=e)
    return p.returncode,p.stdout,p.stderr
def src_rows():
    return [json.loads(l) for l in open(os.path.join(SRCDIR,"ylet_%s.jsonl"%BANDC),encoding="utf-8") if l.strip()]
def runtool(tag,mut):
    """改源流一个字段 ⇒ 重跑裁剪；返回 (rc, 输出, 产出件路径)"""
    d=os.path.join(BAT,tag); os.makedirs(d,exist_ok=True)
    rows=src_rows(); mut(rows)
    srcf=os.path.join(d,"ylet_%s.jsonl"%BANDC)
    open(srcf,"w",encoding="utf-8").write(NL.join(json.dumps(r) for r in rows)+NL)
    out=os.path.join(d,"ch.jsonl")
    p=subprocess.run(["node",TOOL,"--from",srcf,"--out",out],cwd=W,capture_output=True,text=True)
    return p.returncode,(p.stdout or "")+(p.stderr or ""),out
def tool_clean():
    rc,out,outf=runtool("baseclean",lambda rows:None)
    assert rc==0,"干净源流裁剪不绿:"+out[-400:]
    return out,outf
J="judge"; T="tool"
CASES=[
 ("base",            J,"BASE",     {},                          None,               None),
 ("droprow",         J,"CAUGHT",   {"P86_MUT":"droprow"},       "数据行数",          None),
 ("countspoison",    J,"CAUGHT",   {"P86_MUT":"countspoison"},  "数据行数",          None),
 ("icback",          J,"CAUGHT",   {"P86_MUT":"icback"},        "ic 非减",           None),
 ("thetapoison",     J,"CAUGHT",   {"P86_MUT":"thetapoison"},   "ROM 表",            None),
 ("ypoison",         J,"CAUGHT",   {"P86_MUT":"ypoison"},       "ROM 表",            None),
 ("tblpoison",       J,"CAUGHT",   {"P86_MUT":"tblpoison"},     "自带表==判据常量",   None),
 ("lwvpoison",       J,"CAUGHT",   {"P86_MUT":"lwvpoison"},     "lwV==y",            None),
 ("oseypoison",      J,"CAUGHT",   {"P86_MUT":"oseypoison"},    "oseq==rseq",        None),
 ("duprseq",         J,"CAUGHT",   {"P86_MUT":"duprseq"},       "rseq 全局唯一",      None),
 ("cellpoison",      J,"CAUGHT",   {"P86_MUT":"cellpoison"},    "cell==$030F+slot",  None),
 ("slotpoison",      J,"CAUGHT",   {"P86_MUT":"slotpoison"},    "slot∈0..6",         None),
 ("srcshaoff",       J,"CAUGHT",   {"P86_MUT":"srcshaoff"},     "源流 sha",          None),
 ("thetapoison-notheta", J,"REGISTER",{"P86_MUT":"thetapoison,notheta"},"θ 取值集合","notheta"),
 ("srcshaoff-nosrc",     J,"REGISTER",{"P86_MUT":"srcshaoff,nosrc"},     None,"nosrc"),
 ("thetapoison-nopin",   J,"REGISTER",{"P86_MUT":"thetapoison,nopin"},   "ROM 表","nopin"),
 ("oseypoison-nopin",    J,"REGISTER",{"P86_MUT":"oseypoison,nopin"},    "oseq==rseq","nopin"),
]
TOOLCASES=[
 ("tool-theta",   "V2 表不符=1",      lambda rs:_mutfirst(rs,"D","v",lambda v:(v^0x01)&0xff)),
 ("tool-rseq",    "V1 无配对=1",          lambda rs:_mutfirst(rs,"D","rseq",lambda v:999999)),
 ("tool-gap",     "V5 读不新鲜=1",     lambda rs:_mutfirst(rs,"R","gap",lambda v:v+1)),
 ("tool-cell",    "V4 格/序=1/0",     lambda rs:_mutfirst(rs,"D","cell",lambda v:v+1)),
 ("tool-metatbl", "V3 不符",          lambda rs:rs[0].__setitem__("tbl81ec",rs[0]["tbl81ec"][:8]+[0]+rs[0]["tbl81ec"][9:])),
 ("tool-unrel-I", None,               lambda rs:_mutfirst(rs,"I","irq",lambda v:1)),
 ("tool-unrel-W", None,               lambda rs:_mutfirst(rs,"W","pre",lambda v:0x5a)),
]
def _mutfirst(rows,t,f,fn):
    for r in rows:
        if r.get("t")==t: r[f]=fn(r[f]); return
    raise SystemExit("电池注入失败：源流里没有类型 "+t)
def run(case):
    cid,side,kind,inj,expect,off=case
    if ONLY and cid not in ONLY: return None
    rc,out,err=judge(dict(inj))
    if "Traceback" in (err or ""): return (cid,side,kind,"BAD","判据崩："+err.strip().split(NL)[-1])
    tl=tags(out)
    if kind=="BASE": return (cid,side,kind,("BASE" if rc==0 else "BAD"),("绿" if rc==0 else tl[:2]))
    if kind=="REGISTER":
        if expect is None:
            return (cid,side,kind,("REGISTER" if rc==0 else "BAD"),
                    ("摘腿后确实转绿（这条腿不是摆设）" if rc==0 else "期望转绿却仍红："+str(tl[:1])))
        hit=[t for t in tl if expect in t]
        return (cid,side,kind,("REGISTER" if rc!=0 and hit else "BAD"),
                ("摘一条腿后另一条独立腿仍红："+str(hit[:1]) if hit else "期望另一条腿兜住却绿："+str(tl[:1])))
    if rc==0: return (cid,side,kind,"MISSED","期望红却绿")
    return (cid,side,kind,("CAUGHT" if any(expect in t for t in tl) else "BAD"),
            ([t for t in tl if expect in t][:1] or tl[:2]))
def runtoolcase(case):
    cid,kw,mut=case
    if ONLY and cid not in ONLY: return None
    rc,out,outf=runtool(cid,mut)
    if kw is None:
        # 通道件 meta 里带源流 sha ⇒ 源流任何改动都会改到它。空变异口径＝数据行逐字节相同，
        # 且 meta 除 srcSha256 之外逐字段相同（sha 自己那一处不同是应有之义，不算污染）。
        a=[l for l in open(outf,encoding="utf-8") if not l.startswith('{"t":"meta"')]
        b=[l for l in open(OUTF_CLEAN,encoding="utf-8") if not l.startswith('{"t":"meta"')]
        ma=json.loads(open(outf,encoding="utf-8").readline()); mb=json.loads(open(OUTF_CLEAN,encoding="utf-8").readline())
        ma.pop("srcSha256",None); mb.pop("srcSha256",None)
        same=(a==b) and (ma==mb)
        return (cid,T,"VACUOUS",("VACUOUS" if same else "BAD"),
                ("数据行逐字节同＋meta 除源流 sha 外同＝通道件只看 [R]/[D] 两型行，这一型按构造看不见" if same else "产出件竟变了，不是空变异"))
    if rc==0: return (cid,T,"CAUGHT","MISSED","期望非零退出却绿")
    return (cid,T,"CAUGHT",("CAUGHT" if kw in out else "BAD"),
            ([l for l in out.split(NL) if kw in l][:1] or out.strip().split(NL)[-2:]))
OUT_CLEAN=None; OUTF_CLEAN=None
if __name__=="__main__":
    rcB,outB,errB=judge(); assert rcB==0,"三带缺省档不绿，电池无从谈起:"+(outB+errB)[-600:]
    rcB2,outB2,_=judge(); assert outB==outB2,"三带缺省档两跑不逐字节相同"
    OUT_CLEAN,OUTF_CLEAN=tool_clean()
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=JOBS) as ex:
        res=[r for r in ex.map(run,CASES) if r]+[r for r in ex.map(runtoolcase,TOOLCASES) if r]
    cnt={}
    for cid,side,kind,cls,why in res:
        cnt[cls]=cnt.get(cls,0)+1
        print("%-8s %-6s %-20s %s"%(cls,side,cid,why))
    print("[电池] "+" ".join("%s=%d"%(k,v) for k,v in sorted(cnt.items())))
    bad=cnt.get("BAD",0)+cnt.get("MISSED",0)
    print("[结论] BAD/MISSED=%d"%bad)
    sys.exit(1 if bad else 0)
