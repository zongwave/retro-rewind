#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b88 变异电池：证明距离单元 `$0316` 写事件这条链上，判据与裁剪工具各自都有牙。

三类格子（口径同 P5b81..87）
  judge 侧  对**已入库的通道件**做内存内注入（env P88_MUT），不重跑任何东西；
  tool 侧   对**源流**做注入（改一个 JSON 字段），重跑 tools/p88_dist_channel.js：
            exit 型＝要求非零退出且红因含指定关键词；
            down 型＝工具按口径必须绿（它看不见这一型），但下游判据必须红——
                      用来把"工具的能力边界"也钉住，而不是只钉工具会报错的那几型；
            vacuous 型＝构造性空变异：产出件与干净档逐字节同（必须写明为什么看不见）。
分类口径
  BASE      缺省档绿，且两跑 stdout 逐字节相同
  CAUGHT    注入后必须红（judge 侧＝FAIL 行含关键词；tool 侧＝非零退出且输出含关键词／下游判据含关键词）
  REGISTER  承重腿对拍：变异＋摘腿 ⇒ 绿（＝这条腿不是摆设）或另一条独立腿仍红（＝冗余有证人）
  VACUOUS   构造性空变异：绿，且产出的通道件与干净档逐字节相同
  MISSED    期望红却绿 ／ BAD＝红因不含关键词／工具或判据崩
★tool 侧的下游格会把同带 P5b87 件一起拷进临时目录，否则 L5 会以"找不到跨件套"红，
  量到的是缺文件而不是本批的注入（P5b87 电池同类教训的第 3 条）。
用法: P88_SRC=<通道件目录> P88_SRCDIR=<源流目录> python3 evidence/p88_battery.py [--jobs 8] [--only a,b]"""
import json,os,sys,subprocess,tempfile,shutil
from concurrent.futures import ThreadPoolExecutor
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
NL=chr(10)
JUDGE=os.path.join(HERE,"p88_dist_check.py")
TOOL=os.path.join(W,"tools","p88_dist_channel.js")
SRC=os.environ.get("P88_SRC") or os.path.join(HERE)
SRCDIR=os.environ.get("P88_SRCDIR") or "/tmp/p87"
BANDC=os.environ.get("P88_BATTERY_BAND","tape_advL4")
BANDS_FULL=os.environ.get("P88_BANDS","tape_advL4,tape_play_l12,tape_2p")
ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(",")) if "--only" in sys.argv else None
JOBS=int(sys.argv[sys.argv.index("--jobs")+1]) if "--jobs" in sys.argv else 8
BAT=tempfile.mkdtemp(prefix="p88_batt_")
def tags(out): return [l[len("FAIL "):] for l in out.split(NL) if l.startswith("FAIL ")]
def judge(env=None,src=None,bands=None):
    e=dict(os.environ); e["P88_SRC"]=src or SRC; e["P88_BANDS"]=bands or BANDS_FULL
    for k,v in (env or {}).items(): e[k]=v
    p=subprocess.run([sys.executable,JUDGE],cwd=W,capture_output=True,text=True,env=e)
    return p.returncode,p.stdout,p.stderr
def src_rows():
    return [json.loads(l) for l in open(os.path.join(SRCDIR,"aw_%s.jsonl"%BANDC),encoding="utf-8") if l.strip()]
DIST=lambda r: r.get("addr")=="0316"
ISDECAY=lambda r: r.get("addr")=="0316" and r.get("ip")=="ph$081ce"
ISIMM=lambda r: r.get("addr")=="0316" and r.get("ip")=="ph$08d9d"
ISLOAD=lambda r: r.get("addr")=="0316" and r.get("ip")=="ph$08204"
ISTHETA=lambda r: r.get("addr") in ("030f","0310","0311","0312","0313","0314","0315")
def runtool(tag,mut):
    d=os.path.join(BAT,tag); os.makedirs(d,exist_ok=True)
    rows=src_rows(); mut(rows)
    srcf=os.path.join(d,"aw_%s.jsonl"%BANDC)
    open(srcf,"w",encoding="utf-8").write(NL.join(json.dumps(r) for r in rows)+NL)
    # ★档名必须是判据认得的那个，且跨件套要一起放进来，否则"下游"格量到的是缺文件
    out=os.path.join(d,"p88_dist_channel_%s.jsonl"%BANDC)
    p87=os.path.join(SRC,"p87_theta_channel_%s.jsonl"%BANDC)
    if os.path.exists(p87): shutil.copy(p87,os.path.join(d,os.path.basename(p87)))
    p=subprocess.run(["node",TOOL,"--from",srcf,"--out",out],cwd=W,capture_output=True,text=True)
    return p.returncode,(p.stdout or "")+(p.stderr or ""),out
def _w(rows,pred,fn):
    for r in rows:
        if r.get("t")=="W" and pred(r): fn(r); return
    raise SystemExit("电池注入失败：源流里没有满足条件的 [W] 行")
T_J="judge"; T_T="tool"
CASES=[
 ("base",              T_J,"BASE",     {},                                 None,          None),
 ("droprow",           T_J,"CAUGHT",   {"P88_MUT":"droprow"},              "数据行数",     None),
 ("countspoison",      T_J,"CAUGHT",   {"P88_MUT":"countspoison"},         "数据行数",     None),
 ("seqback",           T_J,"CAUGHT",   {"P88_MUT":"seqback"},              "s 严格递增",   None),
 ("ipoff",             T_J,"CAUGHT",   {"P88_MUT":"ipoff"},                "名册",         None),
 ("routpoison",        T_J,"CAUGHT",   {"P88_MUT":"routpoison"},           "rout==名册名", None),
 ("srcpoison",         T_J,"CAUGHT",   {"P88_MUT":"srcpoison"},            "站表给的",     None),
 ("clspoison",         T_J,"CAUGHT",   {"P88_MUT":"clspoison"},            "站表给的",     None),
 ("postpoison",        T_J,"CAUGHT",   {"P88_MUT":"postpoison"},           "self:LSR",     None),
 ("predpoison",        T_J,"CAUGHT",   {"P88_MUT":"predpoison"},           "imm 档 post",  None),
 ("cellout",           T_J,"CAUGHT",   {"P88_MUT":"cellout"},              "cell 恒等于",  None),
 ("metapoison",        T_J,"CAUGHT",   {"P88_MUT":"metapoison"},           "meta 声明",    None),
 ("srcshaoff",         T_J,"CAUGHT",   {"P88_MUT":"srcshaoff"},            "源流 sha",     None),
 ("rostershaoff",      T_J,"CAUGHT",   {"P88_MUT":"rostershaoff"},         "名册 sha",     None),
 # 承重腿对拍
 ("postpoison-nopin",   T_J,"REGISTER",{"P88_MUT":"postpoison,nopin"},     "self:LSR",    None),
 ("predpoison-nopin",   T_J,"REGISTER",{"P88_MUT":"predpoison,nopin"},     "imm 档 post", None),
 ("postpoison-nocross", T_J,"REGISTER",{"P88_MUT":"postpoison,nocross"},   "self:LSR",    None),
 ("cellout-nopin",      T_J,"REGISTER",{"P88_MUT":"cellout,nopin"},        "cell 恒等于", None),
 ("srcshaoff-nosrc",    T_J,"REGISTER",{"P88_MUT":"srcshaoff,nosrc"},      None,          None),
]
# mode: exit＝工具必须非零退出且红因含词；down＝工具必须绿但下游判据必须红；vac＝件逐字节同
TOOLCASES=[
 ("tool-ipoff",     "exit","V1 名册外=1",            lambda rs:_w(rs,DIST,lambda r:r.update(ip="ph$7ffff"))),
 ("tool-na",        "exit","V2 na=1",                lambda rs:_w(rs,DIST,lambda r:r.update(ip=None))),
 ("tool-cellout",   "exit","V3 落点/值域/序=1",       lambda rs:_w(rs,DIST,lambda r:r.update(addr="0399"))),
 ("tool-byteoff",   "exit","V3 落点/值域/序=0/1/0",   lambda rs:_w(rs,DIST,lambda r:r.update(pre=300))),
 ("tool-seqback",   "exit","V3 落点/值域/序=0/0/1",   lambda rs:_w(rs,DIST,lambda r:r.update(s=-5))),
 ("tool-postoff",   "exit","V5 预测失配=1",           lambda rs:_w(rs,ISDECAY,lambda r:r.update(post=(r.get("post",0)+1)&0xff))),
 ("tool-wrangel",   "exit","源流 wRange 不是 030f..0316", lambda rs:rs[0].update(wRange=["030f","0315"])),
 ("tool-thetadown", "down","笔数",                    lambda rs:_w(rs,ISTHETA,lambda r:r.update(addr="0316"))),
 ("tool-immoff",    "exit","V5 预测失配=1",           lambda rs:_w(rs,ISIMM,lambda r:r.update(post=(r.get("post",0)+3)&0xff))),
 ("tool-loaddown",  "down","load 档取值直方",         lambda rs:_w(rs,ISLOAD,lambda r:r.update(post=(r.get("post",0)+1)&0xff))),
 ("tool-unrel-E",   "vac", None,                     lambda rs:[r.update(ang=[0]*14) for r in rs if r.get("t")=="E"][:1]),
 ("tool-unrel-PCLOG","vac",None,                     lambda rs:_w(rs,DIST,lambda r:r.update(pclog="ffff"))),
]
WHYVAC={"tool-unrel-E":"通道件只采 [W] 型行，[E] 入口快照按构造看不见",
        "tool-unrel-PCLOG":"通道件不落 pclog/depth 两栏，写事件发生在哪条指令之后由 ip 单独承载，改这两个字段进不了本件"}
def run(case):
    cid,side,kind,inj,expect,_=case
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
OUTF_CLEAN=None
def runtoolcase(case):
    cid,mode,kw,mut=case[:4]
    if ONLY and cid not in ONLY: return None
    rc,out,outf=runtool(cid,mut)
    if mode=="exit":
        if rc==0: return (cid,T_T,"CAUGHT","MISSED","期望非零退出却绿")
        return (cid,T_T,"CAUGHT",("CAUGHT" if kw in out else "BAD"),
                ([l for l in out.split(NL) if kw in l][:1] or out.strip().split(NL)[-2:]))
    if mode=="down":
        if rc!=0: return (cid,T_T,"CAUGHT","BAD","工具按口径不该红，红因："+out.strip().split(NL)[-1])
        jr,jout,jerr=judge(src=os.path.dirname(outf),bands=BANDC)
        tl=tags(jout)
        if "Traceback" in (jerr or ""): return (cid,T_T,"CAUGHT","BAD","下游判据崩："+jerr.strip().split(NL)[-1])
        if jr==0: return (cid,T_T,"CAUGHT","MISSED","下游判据期望红却绿")
        return (cid,T_T,"CAUGHT",("CAUGHT" if any(kw in t for t in tl) else "BAD"),
                ([t for t in tl if kw in t][:1] or tl[:2]))
    a=[l for l in open(outf,encoding="utf-8") if not l.startswith('{"t":"meta"')]
    b=[l for l in open(OUTF_CLEAN,encoding="utf-8") if not l.startswith('{"t":"meta"')]
    ma=json.loads(open(outf,encoding="utf-8").readline()); mb=json.loads(open(OUTF_CLEAN,encoding="utf-8").readline())
    ma.pop("srcSha256",None); mb.pop("srcSha256",None)
    same=(a==b) and (ma==mb)
    why=("产出件数据行逐字节同＋meta 除源流 sha 外同" if same else "产出件竟变了，不是空变异")
    return (cid,T_T,"VACUOUS",("VACUOUS" if same else "BAD"),why+"＝"+WHYVAC[cid])
def tool_clean():
    d=os.path.join(BAT,"baseclean"); os.makedirs(d,exist_ok=True)
    srcf=os.path.join(SRCDIR,"aw_%s.jsonl"%BANDC)
    out=os.path.join(d,"p88_dist_channel_%s.jsonl"%BANDC)
    p87=os.path.join(SRC,"p87_theta_channel_%s.jsonl"%BANDC)
    if os.path.exists(p87): shutil.copy(p87,os.path.join(d,os.path.basename(p87)))
    p=subprocess.run(["node",TOOL,"--from",srcf,"--out",out],cwd=W,capture_output=True,text=True)
    assert p.returncode==0,"干净源流裁剪不绿:"+((p.stdout or "")+(p.stderr or ""))[-400:]
    return out
if __name__=="__main__":
    rcB,outB,errB=judge(); assert rcB==0,"三带缺省档不绿，电池无从谈起:"+(outB+errB)[-600:]
    rcB2,outB2,_=judge(); assert outB==outB2,"三带缺省档两跑不逐字节相同"
    OUTF_CLEAN=tool_clean()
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
