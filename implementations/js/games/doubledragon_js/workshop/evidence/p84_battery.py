#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b84 变异电池：证明 evidence/p84_attribute.py 的六层证人＋跨工具腿各自有牙。

两类格子（口径与 P5b81/82/83 一致：BASE/CAUGHT/REGISTER/VACUOUS/NOGRIP/MISSED/BAD）
  judge 侧  直接对已归档的三带事件流注入复算侧缺陷（env P84_MUT），不重跑机器；
  tool 侧   重新跑一遍采集器（带 --mv-* 开关）＋重新生成本流名册＋重跑判据。

★名册同源性（本批电池最重要的一条口径）
  名册 tools/p84_roster.js 是从事件流派生的。tool 侧变异若重新生成名册，错误会被新名册
  吸收（calleroff 实测：发起方变成 ph$18037 后新名册照收，L5 照绿）。
  因此 calleroff 有两格：
    calleroff            ＝重新生成名册 ⇒ 绿但读数变（NOGRIP，写进「本批不证明」）
    calleroff-pinned     ＝用**入库名册**跑判据 ⇒ 必须红（L5 的真牙在这里，
                           与验收跑第④步「名册现产与入库件逐字节」是同一道闸）

★注入方式（judge 侧）
  删行只有一种＝droprow（专门验 L0「流序号连续」）；其余一律「行在、桶不在」，
  否则 L0 的序号洞会抢走本该属于该腿的红因（首版实测：dropN 的红因是 L0 的洞）。

短带：tool 侧统一 tape_advL4 前 6000 帧（含本批两例跨帧配对 f=4002／f=5452），
      且 P84_P83SRC 置空——跨工具证人按整带计数，截带比较只会得到假红。
      tool 侧的 VACUOUS/NOGRIP 一律与「同一短带的干净档 BASE_SHORT」比。

分类口径
  BASE      缺省档绿，且两跑 stdout 逐字节相同
  CAUGHT    注入缺陷后必须红，且红因含指定关键词（判据崩溃单列，不算红）
  REGISTER  承重腿对拍：变异＋摘腿 ⇒ 绿（expect 给定则要求「摘腿仍红且红因含 expect」＝两条腿冗余）
            tblpoison 两格就是冗余对：L2 值源律有两条独立腿（判据用归档表字节复算／
            JS 与判据两套模型互校），摘任一条另一条都会红。
  VACUOUS   构造性空变异：绿，且读数与对应干净档逐字节相同（必须写明为什么看不见）
  NOGRIP    绿但读数会变：口径边界，写进证据文「本批不证明」，不是缺陷
  MISSED    期望红却绿 ／ BAD 红因不含关键词、判据崩了、绿档意外红
用法: python3 evidence/p84_battery.py [--only id,id] [--jobs 4]
  环境: P84_SRC=<三带事件流目录> P84_ROSTER=<入库名册> P84_P83SRC=<P5b83 事件流目录>"""
import json,os,sys,subprocess,tempfile,collections
from concurrent.futures import ThreadPoolExecutor
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
NL=chr(10)
JUDGE=os.path.join(HERE,"p84_attribute.py")
TOOL=os.path.join(W,"tools","p84_ylet_writes.js")
ROSTERJS=os.path.join(W,"tools","p84_roster.js")
SRC=os.environ.get("P84_SRC") or "/tmp/p84"
ROSTERF=os.environ.get("P84_ROSTER") or os.path.join(SRC,"roster.json")
P83SRC=os.environ.get("P84_P83SRC") or "/tmp/p83_acc5"
BANDC=os.environ.get("P84_BATTERY_BAND","tape_advL4")
FRAMES=int(os.environ.get("P84_BATTERY_FRAMES","6000"))
ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(",")) if "--only" in sys.argv else None
JOBS=int(sys.argv[sys.argv.index("--jobs")+1]) if "--jobs" in sys.argv else 4
BATT=tempfile.mkdtemp(prefix="p84_batt_")

def tags(out): return [l[len("FAIL "):] for l in out.split(NL) if l.startswith("FAIL ")]
def judge(env=None):
    e=dict(os.environ); e["P84_SRC"]=SRC; e["P84_ROSTER"]=ROSTERF; e["P84_P83SRC"]=P83SRC
    for k,v in (env or {}).items(): e[k]=v
    p=subprocess.run([sys.executable,JUDGE],cwd=W,capture_output=True,text=True,env=e)
    return p.returncode,p.stdout,p.stderr
def gen(tag,mv):
    d=os.path.join(BATT,tag); os.makedirs(d,exist_ok=True)
    stream=os.path.join(d,"ylet_%s.jsonl"%BANDC)
    tp=subprocess.run(["node",TOOL,"--tape",BANDC,"--frames",str(FRAMES),"--json",stream]+list(mv),
                      cwd=W,capture_output=True,text=True)
    txt=(tp.stdout or "")+(tp.stderr or "")
    if tp.returncode!=0: return d,txt,"",tp.returncode,None
    rp=subprocess.run(["node",ROSTERJS,"--in",stream,"--out",os.path.join(d,"roster.json")],
                      cwd=W,capture_output=True,text=True)
    return d,txt,(rp.stdout or "")+(rp.stderr or ""),tp.returncode,rp.returncode
def tool_judge(tag,mv,pinned=False):
    """pinned=True ⇒ 用**入库名册**跑判据（否则用同流派生的新名册）"""
    d,tout,rout,trc,rrc=gen(tag,mv)
    if trc!=0: return None,None,"tool 抛："+(tout.split(NL)[-2] if tout.strip() else "rc%s"%trc)
    if rrc!=0: return None,None,"名册生成 rc%s（有未归属站）"%rrc
    return judge(dict(P84_SRC=d,P84_ROSTER=(ROSTERF if pinned else os.path.join(d,"roster.json")),
                      P84_BANDS="%s:%d"%(BANDC,FRAMES),P84_P83SRC=""))
# ── 干净基线：三带缺省档 ＋ 短带干净档 ─────────────────────────────────────
rcB,outB,errB=judge(); assert rcB==0,"三带缺省档不绿，电池无从谈起:"+outB[-500:]
rcB2,outB2,_=judge(); assert outB==outB2,"三带缺省档两跑不逐字节相同"
rcS,outS,errS=tool_judge("baseshort",[]); assert rcS==0,"短带干净档不绿:"+(outS or errS or "")[-500:]

J="judge"; T="tool"
# (id, 侧, 类, 注入, 期望关键词, 摘腿开关)
CASES=[
 ("base",            J,"BASE",     {},                                        None,   None),
 ("droprow",         J,"CAUGHT",   {"P84_MUT":"droprow"},                     "序号连续", None),
 ("dropw",           J,"CAUGHT",   {"P84_MUT":"dropw"},                       "own 写笔数", None),
 ("dropD",           J,"CAUGHT",   {"P84_MUT":"dropD"},                       "计数恒等", None),
 ("dropG",           J,"CAUGHT",   {"P84_MUT":"dropG"},                       "L3",   None),
 ("dropN",           J,"CAUGHT",   {"P84_MUT":"dropN"},                       "唯一门后路径", None),
 ("dropB",           J,"CAUGHT",   {"P84_MUT":"dropB"},                       "帧边界切段证人", None),
 ("tblpoison",       J,"CAUGHT",   {"P84_MUT":"tblpoison"},                   "L2 值源独立复算", None),
 ("tbl81ecpoison",   J,"CAUGHT",   {"P84_MUT":"tbl81ecpoison"},               "L4",   None),
 ("chanfix",         J,"CAUGHT",   {"P84_MUT":"chanfix"},                     "形态重算", None),
 ("p83drop",         J,"CAUGHT",   {"P84_MUT":"p83drop"},                     "跨工具", None),
 ("cyzero",          J,"CAUGHT",   {"P84_MUT":"cyzero"},                      "门控站", None),
 ("dropS",           J,"NOGRIP",   {"P84_MUT":"dropS"},                       None,   None),
 ("tblpoison-nol2",  J,"REGISTER", {"P84_MUT":"tblpoison,nol2"},              "两套来源模型", "nol2"),
 ("tblpoison-nopred",J,"REGISTER", {"P84_MUT":"tblpoison,nopredcmp"},         "L2 值源独立复算", "nopredcmp"),
 ("chanfix-nochan",  J,"REGISTER", {"P84_MUT":"chanfix,nochan"},              None,   "nochan"),
 ("p83drop-nox",     J,"REGISTER", {"P84_MUT":"p83drop,nox"},                 None,   "nox"),
 ("dropB-nob",       J,"REGISTER", {"P84_MUT":"dropB,nob"},                   None,   "nob"),
 ("cyzero-nogate",   J,"REGISTER", {"P84_MUT":"cyzero,nogate"},               "读时刻", "nogate"),
 ("roster-corrupt",  J,"THROW",    {"P84_ROSTER":os.path.join(BATT,"bad.json")}, None, None),
 ("src-missing",     J,"THROW",    {"P84_SRC":os.path.join(BATT,"nope")},     None,   None),
 ("scan1",           T,"CAUGHT",   ["--mv-scan1"],                            "反解未决", None),
 ("readgap",         T,"CAUGHT",   ["--mv-readgap"],                          "gap==0", None),
 ("yoff",            T,"CAUGHT",   ["--mv-yoff"],                             "两套来源模型", None),
 ("swapoff",         T,"CAUGHT",   ["--mv-swapoff"],                          "两套来源模型", None),
 ("rmwoff",          T,"CAUGHT",   ["--mv-rmwoff"],                           "两套来源模型", None),
 ("rseqoff",         T,"CAUGHT",   ["--mv-rseqoff"],                          "配对身份", None),
 ("dropb",           T,"CAUGHT",   ["--mv-dropb"],                            "帧边界切段证人", None),
 ("calleroff-pinned",T,"CAUGHT",   ["--mv-calleroff"],                        "越名册", None),
 ("yoff-nopredcmp",  T,"REGISTER", ["--mv-yoff"],                             None,   "nopredcmp"),
 ("dropb-nob",       T,"REGISTER", ["--mv-dropb"],                            None,   "nob"),
 ("nounk",           T,"VACUOUS",  ["--mv-nounk"],                            None,   None),
 ("gateflip",        T,"VACUOUS",  ["--mv-gateflip"],                         None,   None),
 ("pathflip",        T,"VACUOUS",  ["--mv-pathflip"],                         None,   None),
 ("dropstation",     T,"VACUOUS",  ["--mv-dropstation"],                      None,   None),
 ("calleroff",       T,"NOGRIP",   ["--mv-calleroff"],                        None,   None),
 ("src-selftest",    T,"THROW",    ["--mv-src-selftest"],                     None,   None),
]
open(os.path.join(BATT,"bad.json"),"w",encoding="utf-8").write("{not json")

def eval_cell(cid,side,kind,inj,expect,reg):
    if ONLY and cid not in ONLY: return None
    if side==J:
        if kind=="THROW":
            e=dict(os.environ); e["P84_SRC"]=SRC; e["P84_ROSTER"]=ROSTERF; e["P84_P83SRC"]=P83SRC
            for k,v in inj.items(): e[k]=v
            p=subprocess.run([sys.executable,JUDGE],cwd=W,capture_output=True,text=True,env=e)
            ok=(p.returncode!=0 and "Traceback" in p.stderr)
            return ok,kind,("启动即抛" if ok else "rc%s 无 traceback"%p.returncode)
        if kind=="BASE":
            rc,out,err=judge(inj); rc2,out2,_=judge(inj)
            return (rc==0 and out==out2),kind,"绿/两跑逐字节%s"%("同" if out==out2 else "异")
        if kind=="REGISTER":
            base=dict(inj); base["P84_MUT"]=inj["P84_MUT"].replace(","+reg,"")
            rc0,out0,_=judge(base); rc,out,err=judge(inj)
            tg=tags(out)
            if expect is None:
                return (rc0!=0 and rc==0),kind,"腿摘后%s（对照腿在时红 %d 条）"%("绿" if rc==0 else "仍红",len(tg))
            return (rc!=0 and any(expect in t for t in tg)),kind, \
                   "腿摘后仍红 %d 条，红因含「%s」＝两条腿冗余（对照腿在时红 %d 条）"%(len(tg),expect,len(tags(out0)))
        rc,out,err=judge(inj); tg=tags(out)
        if rc!=0 and not tg: return False,kind,"判据崩了（不算红）："+(err.split(NL)[-2] if err.strip() else "无 stderr")
        if kind=="CAUGHT":
            if rc==0: return False,kind,"绿（期望红）"
            if not any(expect in t for t in tg):
                return False,kind,"BAD 红因不含「%s」：%s"%(expect,tg[0][:70] if tg else "无")
            return True,kind,"红 %d 条，首条含「%s」"%(len(tg),expect)
        if kind=="NOGRIP":
            return (rc==0 and out!=outB),kind,"绿但读数会变（%s）"%("是" if out!=outB else "否")
    # ── tool 侧 ──
    if kind=="THROW":
        d,tout,rout,trc,rrc=gen(cid,inj)
        ok=(trc!=0 and "mv-src-selftest" in tout)
        return ok,kind,"采集器启动即抛" if ok else "tool rc%s（非自检抛）：%s"%(trc,tout.split(NL)[-2][:60])
    pinned=(kind=="CAUGHT" and cid.endswith("-pinned"))
    rc,out,err=tool_judge(cid,inj,pinned=pinned)
    if kind=="REGISTER":
        if out is None: return False,kind,err
        dd=os.path.join(BATT,cid)
        rc0,out0,_=judge(dict(P84_SRC=dd,P84_ROSTER=os.path.join(dd,"roster.json"),
                              P84_BANDS="%s:%d"%(BANDC,FRAMES),P84_P83SRC="",P84_MUT=reg))
        return (rc!=0 and rc0==0),kind,"腿摘后%s（对照腿在时红 %d 条）"%("绿" if rc0==0 else "仍红",len(tags(out)))
    if out is None: return False,kind,err
    if rc!=0 and not tags(out):
        return False,kind,"判据崩了（不算红）："+(err.split(NL)[-2] if err.strip() else "无 stderr")
    tg=tags(out)
    if kind=="CAUGHT":
        if rc==0: return False,kind,"绿（期望红）"
        if not any(expect in t for t in tg):
            return False,kind,"BAD 红因不含「%s」：%s"%(expect,tg[0][:70] if tg else "无")
        return True,kind,"红 %d 条，首条含「%s」"%(len(tg),expect)
    if kind=="VACUOUS":
        return (rc==0 and out==outS),kind,"绿且与短带干净档逐字节%s"%("同" if out==outS else "异")
    if kind=="NOGRIP":
        return (rc==0 and out!=outS),kind,"绿但读数会变（%s）"%("是" if out!=outS else "否")
    return False,kind,"未分类"

order=[c for c in CASES if not ONLY or c[0] in ONLY]
par=[c for c in order if c[1]==T and c[2] in ("CAUGHT","REGISTER","VACUOUS","NOGRIP")]
results={}
with ThreadPoolExecutor(max_workers=JOBS) as ex:
    fut={ex.submit(eval_cell,*c):c[0] for c in par}
    for f,cid in fut.items(): results[cid]=f.result()
for c in order:
    if c[0] not in results: results[c[0]]=eval_cell(*c)
print("== P5b84 变异电池  格数=%d（tool 侧短带 %s 前 %d 帧）"%(len(order),BANDC,FRAMES))
cnt=collections.Counter(); bad=0
for cid,side,kind,inj,expect,reg in order:
    r=results.get(cid)
    if r is None: continue
    ok,k2,got=r
    cnt[kind]+=1; cnt["PASS" if ok else "FAIL"]+=1
    if not ok: bad+=1
    print("  [%s] %-18s %-9s %-5s %s"%("PASS" if ok else "FAIL",cid,kind,side,got))
print("分类计数="+json.dumps({k:v for k,v in sorted(cnt.items())},ensure_ascii=False))
print("BAD/MISSED 总数=%d"%(bad,))
sys.exit(1 if bad else 0)
