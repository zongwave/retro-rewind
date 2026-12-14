#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b82 变异电池：量具判据（C1..C11）与独立证人（W1..W8）**分别**验牙。
  · T 族＝给量具加 --mv-* 缺陷档（真跑机器 band0 短窗 3227..3427），跑完再让证人对
    变异后的事件流独立复算；两通道各自的红集合都要与期望**相等**。
  · S 族＝只改事件流 jsonl（不重跑机器，秒级）：证人的牙。逐行文本级改写。
  · Wn 族＝改证人自身的副本（原件一字不动）：证人独立模型的牙。
分类口径（与 P5b81 一致）：CAUGHT 两通道红集合都==期望；THROW 启动即抛；
  REGISTER 设计上只坏一条通道（另一条必须实测绿）；VACUOUS 构造性空变异（写明为什么）；
  MISSED 期望红却绿；BAD 红在别处。
clone 纪律：一律实体拷贝（symlink 会让 open(w) 写穿 SRC 原件＝P5b81 教训）；
  每格跑前记录 SRC 全部文件 sha，跑完复核"未漂移"。
用法: python3 evidence/p82_battery.py [--only A,B] [--src RUN目录] [--probe]"""
import json,os,sys,shutil,subprocess,hashlib,collections
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
SRC=os.path.abspath(sys.argv[sys.argv.index("--src")+1] if "--src" in sys.argv else "/tmp/p82_runs")
BATT="/tmp/p82_batt"; TOOL=os.path.join(W,"tools","p82_pairscan.js"); WIT=os.path.join(HERE,"p82_witness.py")
ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(",")) if "--only" in sys.argv else None
PROBE="--probe" in sys.argv   # 探档＝只打印两通道实测红集合，供回填期望；不做判定
def run(cmd):
    p=subprocess.run(cmd,cwd=W,capture_output=True,text=True); return p.returncode,p.stdout,p.stderr
def tags(txt):
    for ln in txt.split("\n"):
        if ln.startswith("FAILtags= "): return json.loads(ln[len("FAILtags= "):])
    return None
def norm(ts):
    out=set()
    for t in ts:
        tk=t.split(" ")
        if tk[0].startswith("band"): tk=tk[1:]
        out.add(tk[0])
    return sorted(out)
def shortlist(ts):
    # 实测红集合是"短号"（norm 取判据标签的第一个词）；期望既可写短号也可写整句判据名，
    # 这里统一裁成短号再比——否则"整句期望"永远比不中，绿档会被误判成 BAD（本批实际踩到）。
    return sorted({t.split(" ")[0] for t in (ts or [])})
def wit(dirpath,witpath=None,bands="0"):
    rc,out,err=run([sys.executable,witpath or WIT,dirpath,"--bands",bands])
    t=tags(out); assert t is not None,"证人没输出 FAILtags（rc=%s）：%s"%(rc,(out+err)[-400:])
    return norm(t),out+err
def sha(p): return hashlib.sha256(open(p,"rb").read()).hexdigest()[:12]
# ★原件集合＝电池真正消费的两类文件（量具自纠：首版对 SRC 目录全量快照 ⇒ 与证人归档同目录时
#   把别人正在写的 wit_all.txt 也算成"原件漂移"，restore 自己给自己 copyfile 直接 SameFileError 崩）
import re as _re
SRCFILES=_re.compile(r"^(b\d+\.jsonl|dd2_dump\.nes)$")
def snap(d): return {f:sha(os.path.join(d,f)) for f in os.listdir(d)
                     if os.path.isfile(os.path.join(d,f)) and SRCFILES.match(f)}
def restore(d,before):
    for f,h in before.items():
        cur=os.path.join(d,f)
        src=os.path.join(SRC,f)
        if sha(cur)!=h:
            assert os.path.abspath(cur)!=os.path.abspath(src),f"restore 想自己拷自己：{cur}"
            shutil.copyfile(src,cur); os.utime(cur)
def case_dir(name,band="0"):
    d=os.path.join(BATT,name); os.makedirs(d,exist_ok=True)
    for f in ("b%s.jsonl"%band,"dd2_dump.nes"):
        t=os.path.join(d,f)
        if os.path.lexists(t): os.remove(t)      # ★先断任何旧链接再落实体拷贝
        shutil.copyfile(os.path.join(SRC,f),t); os.utime(t)
    return d
SRC0=snap(SRC)
def drift():
    return [f for f,h in snap(SRC).items() if h!=SRC0[f]]
CASES=[]
def T(name,flags,wt,ww,note,cls="CAUGHT",band0full=False):
    CASES.append(dict(kind="T",name=name,flags=flags,wt=wt,ww=ww,note=note,cls=cls,full=band0full))
def S(name,mut,ww,note,cls="CAUGHT"):
    CASES.append(dict(kind="S",name=name,mut=mut,ww=ww,note=note,cls=cls))
def Wn(name,old,new,ww,note,cls="CAUGHT",band="0"):
    CASES.append(dict(kind="W",name=name,old=old,new=new,ww=ww,note=note,cls=cls,band=band))
FR=["--band","0","--frames","200"]
# ── T 族 ───────────────────────────────────────────────────────────────────
T("T01_badlist",["--mv-badlist"],[],[],"名册挪一字节＝逐字节自检启动即抛",cls="THROW")
T("T02_tabshift",["--mv-tabshift","1"],["C8 前三条腿逐对复算：D40 看 $0034 bit6／D46 看 $1a==1／D52 看 表[$19]==表[$1a]（★D40 只跳过 D46，不结束该对）"],[],
  "模型把类别表整体移位：工具 C8 红；证人 T 从 ROM 独立取表必须保持绿（两通道分家正证）",cls="REGISTER")
T("T03_joffset",["--mv-joffset","1"],["C6b 每圈首对 j ≡ i+1（$1a := $19+1 的动态证人）"],[],
  "模型首对起点偏移：C6b 红；事件流真实 ⇒ 证人绿",cls="REGISTER")
T("T04_ignoreroom",["--mv-ignoreroom","2"],None,None,
  "模型只跑 2 外圈：探档实测红 {C3c,C6a,C11}（红集合宽＝连带面大，钉「非空」而不是钉具体集合，否则会退化成把观测抄一遍）；证人绿",cls="REGISTER")
T("T05_nocursor1a",["--mv-nocursor","1a"],["C11","C5b"],["W5"],
  "游标钩 $1a 不上报：探档实测＝工具 {C11,C5b} 且证人 W5 同红（不是「只坏一条通道」：括号恒等与游标递推各拿这条通道当唯一证人）")
T("T06_nocursor19",["--mv-nocursor","19"],["C11","C5a"],["W5"],
  "同上，$19 侧：工具 {C11,C5a}＋证人 W5")
T("T07_nobus",["--mv-nobus"],["C5c 总线口径：括号内且 PC 在驱动段内的 $19/$1a 写全部归属名册四站（段外＝中断期复用面，只登记）"],[],
  "总线观察者摘除：C5c 必须显式判红；证人不用总线通道＝绿",cls="REGISTER")
# ★★本条首版写的是 0x0ad4f——那是"cmp $ad93,X"这条读表指令，不是分支站；dropBr 集合永不命中
#   ＝构造性空变异，两通道全绿却被读成「判据没牙」。修法有两半：① 靶址改成分支站 ph$0ad52；
#   ② 工具从此拒绝非段 2 分支站的 --mv-dropbr 参数（变异必须有靶，否则不许开庭）。
T("T08_dropbr_d52",["--mv-dropbr","0x0ad52"],["C8"],["W3"],
  "D52 分支站对模型与事件流同时失明：工具 C8 与证人 W3 同红（双通道）；短窗内 D52 无 taken 样本⇒C4b 不红，如实登记")
T("T08b_dropbr_notal",["--mv-dropbr","0x0ad4f"],[],[],
  "靶址不是分支站＝变异无靶 ⇒ 启动即抛（这一档就是上面那条空变异的反证）",cls="THROW")
T("T09_dropwrap",["--mv-dropwrap"],["C2d 发起面两通道同值：far wrap 到达数≡上游入口数（窗口同相；不等＝发起面计数坏，--mv-dropwrap 的牙）"],["W1"],
  "发起面上报摘除：工具 C2d 红＋证人 W1 红（wrap≡call 破坏）")
T("T10_inverttaken",["--mv-inverttaken"],["C4a","C4b","C4d","C8"],["W3","W4"],
  "走向取反：探档实测工具 {C4a,C4b,C4d,C8}＋证人 {W3,W4}（期望按短窗实测钉＝本条是「两通道同红」的形状证人，红集合宽窄随窗口变，跨窗口复现由 runs.sh 的全量电池档负责）")
T("T11_xcheck",["--mv-xcheck","0"],["C10a 抵达 jsr $b14b 的次数 ≡ P5b79 入库读数（跨批同带同窗口对拍）"],[],
  "跨批对拍目标篡改：published 窗口才有牙（本条跑带 0 全窗）",cls="REGISTER",band0full=True)
T("T12_label",["--mv-label"],[],[],"只改措辞不动计数＝构造性空变异（两通道全绿是正确行为）",cls="VACUOUS")
# ── S 族（逐行文本级改写 b0.jsonl，行序不动）───────────────────────────────
def s_drop_line(key):
    def f(ls):
        for k,l in enumerate(ls):
            if key in l: del ls[k]; return
    return f
def s_flip(pat,old,new):
    def f(ls):
        for k,l in enumerate(ls):
            if pat in l and old in l: ls[k]=l.replace(old,new,1); return
    return f
S("S01_drop_pair",s_drop_line('"t":"pair"'),["W5"],"删一笔 pair 事件：游标恒等 inc $1a≡槽对−D80 破＝W5 红")
S("S02_flip_d40",s_flip('"id":"D40"','"taken":0','"taken":1'),["W3"],"D40 走向翻转：bit6 与 taken 矛盾＝W3 红")
S("S03_drop_cursor",s_drop_line('"reg":"1a","pre"'),["W5"],"删一笔 $1a 游标事件＝W5 红")
S("S04_drop_glo",s_drop_line('"t":"glo"'),["W6"],"删一笔内核入口快照＝W6 三通道恒等破")
S("S05_drop_callend",s_drop_line('"t":"callend"'),["W2"],"删一笔收口＝W2 括号恒等破")
S("S06_drop_wrap",s_drop_line('"t":"wrap"'),["W1"],"删一笔发起＝W1 红")
S("S07_pair_i_shift",s_flip('"t":"pair"','"i":0,','"i":1,'),["W3"],"槽对 i 篡改：类别表比对＋模型不符＝W3 红")
# ── Wn 族（证人副本改模型；原件 sha 不动）──────────────────────────────────
# ★W01 必须跑带 2：带 0 的 $0034 恒 0（bit5 从不出现）⇒"bit6 抄成 bit5"在带 0 是**空变异**，
#   探档实测证人全绿；带 2 是唯一有 bit5 样本（v32 201 对）的带，换带之后才有牙。
Wn("W01_d40_bit","d40=bool(p[\"v34\"]&0x40)","d40=bool(p[\"v34\"]&0x20)",["W3"],
   "证人把 D40 的判定腿抄成看 bit5＝W3 必须红（★跑带 2：带 0 里 bit5 零样本＝空变异，探档实测已否证带 0 档）",band="2")
Wn("W02_d46_cond",'d46=(not d40) and j==1','d46=(not d40) and j==2',["W3"],"证人把 D46 条件抄成 j==2＝W3 必须红")
Wn("W03_wrap_ret","all(c[\"ret\"]==WRAP_RET for c in calls)","True",[],
   "摘判据型变异（撤掉返回址校验）⇒设计性无红：证人不会自己指控自己被摘掉的那条腿。登记为不可抓，"
   "与 P5b81 MA12/MA14/MA15 同档；返回址那条腿的真证人＝S06（删 wrap 事件让 W1 红）与 C2c 的动态快照",cls="NOGRIP")
# ── 驱动 ──────────────────────────────────────────────────────────────────
def tooltags(out,err,rc):
    t=tags(out)
    if t is None:
        if rc!=0: return "THROW"
        raise SystemExit("工具没输出 FAILtags：%s"%(out+err)[-500:])
    return norm(t)
RESULT=collections.Counter(); PROBLEMS=[]
for c in CASES:
    if ONLY and c["name"] not in ONLY: continue
    d=case_dir(c["name"],c.get("band","0")); wt_g=[]; ww_g=[]   # ★S/W 族不开工具通道：先定义，否则末尾分类引用未定义名
    if c["kind"]=="T":
        base=["node",TOOL]+(["--band","0"] if c["full"] else FR)
        rc,out,err=run(base+c["flags"]+["--jsonl",os.path.join(d,"b0.jsonl")])
        got=tooltags(out,err,rc)
        if got=="THROW":
            wt_g="THROW"; ww_g=[]      # 启动即抛＝事件流根本没产出，证人无从开庭（跑了只会 FileNotFoundError，不是证据）
        else:
            wt_g=got; ww_g,_=wit(d)
        exp_cls=c["cls"]
        if exp_cls=="THROW":
            ok=wt_g=="THROW"; detail="启动即抛（实测 wt=%s，证人未开庭）"%(wt_g,)
        elif exp_cls=="REGISTER" and c["wt"] is None:
            ok=bool(wt_g) and ww_g==[]; detail="工具侧红（集合宽，登记 %s）／证人必须全绿（实测 %s）"%(wt_g,ww_g)
        elif exp_cls=="VACUOUS":
            ok=wt_g==[] and ww_g==[]; detail="两通道全绿"
        else:
            ok=wt_g==shortlist(c["wt"]) and ww_g==shortlist(c["ww"]); detail="工具 %s vs 期望 %s；证人 %s vs 期望 %s"%(wt_g,shortlist(c["wt"]),ww_g,shortlist(c["ww"]))
    elif c["kind"]=="S":
        ls=[l.rstrip("\n") for l in open(os.path.join(d,"b0.jsonl"),encoding="utf-8") if l.strip()]
        c["mut"](ls); open(os.path.join(d,"b0.jsonl"),"w",encoding="utf-8").write("\n".join(ls)+"\n")
        ww_g,_=wit(d); ok=ww_g==shortlist(c["ww"]); detail="证人 %s vs 期望 %s"%(ww_g,c["ww"])
    else:
        src=open(WIT,encoding="utf-8").read()
        assert c["old"] in src,"W 族替换目标找不到："+c["old"][:50]
        wp=os.path.join(d,"witmut.py"); open(wp,"w",encoding="utf-8").write(src.replace(c["old"],c["new"],1))
        ww_g,_=wit(d,witpath=wp,bands=c["band"]); ok=ww_g==shortlist(c["ww"])
        detail="证人副本（带 %s）红集合 %s vs 期望 %s"%(c["band"],ww_g,c["ww"])
    if PROBE:
        print("PROBE %-22s tool=%s witness=%s"%(c["name"],wt_g,ww_g))
        dr=drift()
        if dr: PROBLEMS.append(c["name"]+":SRC漂移"); print("     ★SRC 漂移：",dr); restore(SRC,SRC0)
        continue
    cls=c["cls"] if ok else ("MISSED" if (isinstance(wt_g,list) and wt_g==[]) else "BAD")
    if ok: RESULT[c["cls"]]+=1
    else: RESULT["BAD"]+=1; PROBLEMS.append(c["name"])
    print("%-4s %-22s %s"%(c["cls"] if ok else cls,c["name"],c["note"]+" 〔"+detail+"〕"))
    dr=drift()
    if dr: RESULT["BAD"]+=1; PROBLEMS.append(c["name"]+":SRC漂移"); print("     ★SRC 漂移：",dr); restore(SRC,SRC0)
print("TOTAL",dict(RESULT),"未漂移" if not drift() else "★SRC 漂移!")
if PROBLEMS: print("PROBLEMS=",PROBLEMS); sys.exit(1)
