#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b85 变异电池：证明 evidence/p85_attribute.py 的六层证人各自有牙。

两类格子（口径与 P5b81..84 一致：BASE/CAUGHT/REGISTER/VACUOUS/NOGRIP/MISSED/BAD）
  judge 侧  对已归档的三带事件流注入复算侧缺陷（env P85_MUT），不重跑机器；
  tool 侧   重跑采集器（带 --mv-* 开关）产短带流，再用**干净短带名册**跑判据。

★名册同源性（与 P5b84 同一道闸）
  名册（--roster）由采集器自己产。tool 侧若同时换名册，站点级错误会被新名册吸收。
  因此 tool 侧一律配**干净短带名册**：变异把站点身份改歪 ⇒ 判据必须红。

★注入方式
  删行只有 droprow（专门验 L0 序号连续）；其余一律「行在、桶不在」或改字段，
  否则 L0 的序号洞会抢走本该属于该腿的红因。

短带：tape_advL4 前 6000 帧（覆盖 f2528 起的摄像机标量腿与整段消抖循环），
      tool 侧一律把 P85_P84SRC 置空——跨工具证人按整带重放，截带比较只会得到假红。

分类口径
  BASE      缺省档绿，且两跑 stdout 逐字节相同
  CAUGHT    注入后必须红，且红因含指定关键词（判据崩了单列 BAD）
  REGISTER  承重腿对拍：变异＋摘腿 ⇒ 绿；或「摘一条腿另一条仍红」＝两条腿冗余
  VACUOUS   构造性空变异：绿，且读数与干净短带档逐字节相同（必须写明为什么看不见）
  NOGRIP    绿但读数会变：口径边界，写进证据文「本批不证明」
  MISSED    期望红却绿 ／ BAD 红因不含关键词／判据崩／绿档意外红
用法: python3 evidence/p85_battery.py [--only id,id] [--jobs 8]
  环境: P85_SRC=<三带事件流＋名册目录> P85_P84SRC=<P5b84 事件流目录，可空>"""
import json,os,sys,subprocess,tempfile,filecmp
from concurrent.futures import ThreadPoolExecutor
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
NL=chr(10)
JUDGE=os.path.join(HERE,"p85_attribute.py")
TOOL=os.path.join(W,"tools","p85_e2_writes.js")
SRC=os.environ.get("P85_SRC") or "/tmp/p85"
P84SRC=os.environ.get("P85_P84SRC") or ""
BANDC=os.environ.get("P85_BATTERY_BAND","tape_advL4")
FRAMES=int(os.environ.get("P85_BATTERY_FRAMES","6000"))
ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(",")) if "--only" in sys.argv else None
JOBS=int(sys.argv[sys.argv.index("--jobs")+1]) if "--jobs" in sys.argv else 8
BATT=tempfile.mkdtemp(prefix="p85_batt_")
BANDS_FULL=os.environ.get("P85_BANDS","tape_advL4:11200,tape_play_l12:13200,tape_2p:11000")

def tags(out): return [l[len("FAIL "):] for l in out.split(NL) if l.startswith("FAIL ")]
def judge(env=None,p84=True):
    e=dict(os.environ); e["P85_SRC"]=SRC; e["P85_BANDS"]=BANDS_FULL
    e["P85_P84SRC"]=(P84SRC if p84 else "")
    for k,v in (env or {}).items(): e[k]=v
    p=subprocess.run([sys.executable,JUDGE],cwd=W,capture_output=True,text=True,env=e)
    return p.returncode,p.stdout,p.stderr
def gen(tag,mv):
    d=os.path.join(BATT,tag); os.makedirs(d,exist_ok=True)
    stream=os.path.join(d,"x_%s.jsonl"%BANDC)
    tp=subprocess.run(["node",TOOL,"--tape",BANDC,"--frames",str(FRAMES),
                       "--roster",os.path.join(d,"roster_%s.json"%BANDC),
                       "--json",stream]+list(mv),cwd=W,capture_output=True,text=True)
    return d,(tp.stdout or "")+(tp.stderr or ""),tp.returncode
def tool_judge(tag,mv,use_own_roster=False):
    """默认配干净短带名册（同源性闸）；use_own_roster=True ⇒ 用同流自产名册"""
    d,tout,trc=gen(tag,mv)
    if trc!=0: return None,None,"tool 抛："+(tout.split(NL)[-2] if tout.strip() else "rc%s"%trc)
    if not use_own_roster:
        import shutil
        shutil.copy(os.path.join(BATT,"baseshort","roster_%s.json"%BANDC),
                    os.path.join(d,"roster_%s.json"%BANDC))
    return judge(dict(P85_SRC=d,P85_BANDS="%s:%d"%(BANDC,FRAMES),P85_P84SRC=""))
# ── 干净基线：三带缺省档 ＋ 短带干净档 ─────────────────────────────────────
rcB,outB,errB=judge(); assert rcB==0,"三带缺省档不绿，电池无从谈起:"+(outB+errB)[-600:]
rcB2,outB2,_=judge(); assert outB==outB2,"三带缺省档两跑不逐字节相同"
rcS,outS,errS=tool_judge("baseshort",[],use_own_roster=True); assert rcS==0,"短带干净档不绿:"+(outS or errS or "")[-600:]

J="judge"; T="tool"
# (id, 侧, 类, 注入, 期望关键词, 摘腿开关)
CASES=[
 ("base",            J,"BASE",     {},                          None,          None),
 ("droprow",         J,"CAUGHT",   {"P85_MUT":"droprow"},       "序号连续",     None),
 ("dropL",           J,"CAUGHT",   {"P85_MUT":"dropL"},         "装填时刻证人", None),
 ("dropR",           J,"CAUGHT",   {"P85_MUT":"dropR"},         "恒等 [R]",     None),
 ("dropw",           J,"CAUGHT",   {"P85_MUT":"dropw"},         "恒等 [L]",     None),
 ("lvalpoison",      J,"CAUGHT",   {"P85_MUT":"lvalpoison"},    "值源独立复算", None),
 ("chanfix",         J,"CAUGHT",   {"P85_MUT":"chanfix"},       "形态独立重算", None),
 ("ipswap",          J,"CAUGHT",   {"P85_MUT":"ipswap"},        "名册未覆盖写手",None),
 ("vpoison",         J,"CAUGHT",   {"P85_MUT":"vpoison"},       "值源独立复算", None),
 ("curpoison",       J,"CAUGHT",   {"P85_MUT":"curpoison"},     "cur == 重放现场值",None),
 ("tailpoison",      J,"CAUGHT",   {"P85_MUT":"tailpoison"},    "名册入边的变换集合", None),
 ("sd0poison",       J,"CAUGHT",   {"P85_MUT":"sd0poison"},     "写时刻快照==装填证人",None),
 ("vpoison-nol2",    J,"REGISTER", {"P85_MUT":"vpoison,nol2"},  "L4 [R]",       "nol2"),
 ("vpoison-nol4",    J,"REGISTER", {"P85_MUT":"vpoison,nol4"},  "值源独立复算",  "nol4"),
 ("dropL-nol2",      J,"REGISTER", {"P85_MUT":"dropL,nol2"},    "恒等 [L]",     "nol2"),
 ("chanfix-nochan",  J,"REGISTER", {"P85_MUT":"chanfix,nochan"},None,           "nochan"),
 ("tool-scan1",      T,"CAUGHT",   ["--mv-scan1"],              "反解未决",     None),
 ("tool-dropread",   T,"CAUGHT",   ["--mv-dropread"],           "恒等 [R]",     None),
 ("tool-noreads",    T,"CAUGHT",   ["--no-reads"],              "恒等 [R]",     None),
 ("tool-nocap",      T,"CAUGHT",   ["--mv-nocap"],              "装填时刻证人", None),
 ("tool-nounk",      T,"VACUOUS",  ["--mv-nounk"],              None,           None),
 ("tool-nopoke",     T,"VACUOUS",  ["--mv-nopoke"],             None,           None),
]
if P84SRC and os.path.isdir(P84SRC):
    CASES+=[("e2poison",         J,"CAUGHT",  {"P85_MUT":"e2poison"},      "X 跨工具证人", None),
            ("e2poison-nocross", J,"REGISTER",{"P85_MUT":"e2poison,nocross"},None,        "nocross")]
else:
    print("NOTE 未给 P85_P84SRC＝X 跨工具两格跳过（验收跑第③步会生成）")

def run(case):
    cid,side,kind,inj,expect,off=case
    if ONLY and cid not in ONLY: return None
    if side==J: rc,out,err=judge(dict(inj))
    else:       rc,out,err=tool_judge(cid,inj)
    if out is None: return (cid,side,kind,"BAD","量具崩："+(err or "")[-200:])
    if "Traceback" in (err or ""): return (cid,side,kind,"BAD","判据崩："+err.strip().split(NL)[-1])
    tl=tags(out)
    if kind=="BASE":
        return (cid,side,kind,("BASE" if rc==0 else "BAD"),("绿" if rc==0 else tl[:2]))
    if kind=="REGISTER":
        if expect is None:
            return (cid,side,kind,("REGISTER" if rc==0 else "BAD"),
                    ("摘腿后确实转绿（这条腿不是摆设）" if rc==0 else tl[:2]))
        return (cid,side,kind,("REGISTER" if rc!=0 and any(expect in t for t in tl) else "BAD"),
                ("摘一条腿另一条仍红："+str([t for t in tl if expect in t][:1]) if rc!=0 else "期望仍红却绿"))
    if kind=="VACUOUS":
        same=filecmp.cmp(os.path.join(BATT,cid,"x_%s.jsonl"%BANDC),
                         os.path.join(BATT,"baseshort","x_%s.jsonl"%BANDC),shallow=False)
        return (cid,side,kind,("VACUOUS" if rc==0 and same else "BAD"),
                ("流与干净档逐字节相同＝按构造看不见" if same else "流竟变了，不是空变异"))
    if kind=="CAUGHT":
        if rc==0: return (cid,side,kind,"MISSED","期望红却绿")
        return (cid,side,kind,("CAUGHT" if any(expect in t for t in tl) else "BAD"),
                ([t for t in tl if expect in t][:1] or tl[:2]))
    return (cid,side,kind,"BAD","未知类别")

if __name__=="__main__":
    with ThreadPoolExecutor(max_workers=JOBS) as ex:
        res=[r for r in ex.map(run,CASES) if r]
    cnt={}
    for cid,side,kind,cls,why in res:
        cnt[cls]=cnt.get(cls,0)+1
        print("%-8s %-6s %-9s %s"%(cls,side,cid,why))
    print("[电池] "+" ".join("%s=%d"%(k,v) for k,v in sorted(cnt.items())))
    bad=cnt.get("BAD",0)+cnt.get("MISSED",0)
    print("[结论] BAD/MISSED=%d"%bad)
    sys.exit(1 if bad else 0)
