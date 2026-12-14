#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b81 变异电池：两条通道**分别**验牙（量具判据 C1..C12 ／ 独立复算证人 W0..W6）。
  · T 族＝给量具加 --mv-*／--interv 缺陷档（真跑机器，band0 短窗 f<3400，窗口从 f3227 起）；
    跑完再让证人对**变异后的事件流**独立复算，两通道各自的牙分开登记。
  · S 族＝只改事件流 jsonl（不重跑机器，秒级）：证人自己的牙。逐行文本级改写，
    未改的行保持字节不变（W6a 是逐行逐字节比较，任何重排都会假红＝P5b79 口径教训）。
  · W 族＝改证人自身的副本（原件一字不动）：证人独立模型是否有牙。
分类口径（与 P5b78／P5b79 一致）：
  CAUGHT   实测红集合==期望红集合（工具侧与证人侧两条集合都要相等）
  THROW    启动即抛；REGISTER＝设计上只坏一条通道（另一条故意绿，登记为单通道牙）
  VACUOUS  构造性空变异：该支路在本批读数里 0 样本／不参与判据（必须写明为什么）
  MISSED   期望有红却全绿＝漏牙；BAD＝红在别处
用法: python3 evidence/p81_battery.py [--probe] [--only A,B] [--src RUN目录]"""
import json,os,sys,shutil,subprocess,collections,hashlib
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
SRC=os.path.abspath(sys.argv[sys.argv.index("--src")+1] if "--src" in sys.argv else "/tmp/p81_runs")
PROBE="--probe" in sys.argv
ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(",")) if "--only" in sys.argv else None
BATT="/tmp/p81_batt"
TOOL=os.path.join(W,"tools","p81_hislot_intervene.js"); WIT=os.path.join(HERE,"p81_witness.py")
FILES=["b%d.jsonl"%b for b in range(4)]+["ivb%d.jsonl"%b for b in range(4)]+["tvb0.jsonl"]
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
def wit(dirpath,witpath=None,bands="0"):
    rc,out,err=run([sys.executable,witpath or WIT,dirpath,"--bands",bands])
    t=tags(out); assert t is not None,"证人没输出 FAILtags（rc=%s）：%s"%(rc,(out+err)[-400:])
    return norm(t),out+err
def lines(p): return [l.rstrip("\n") for l in open(p,encoding="utf-8") if l.strip()]
def dumps(o): return json.dumps(o,ensure_ascii=False,separators=(",",":"))
def writelines(p,ls): open(p,"w",encoding="utf-8").write("\n".join(ls)+"\n")
def real(p):
    if os.path.lexists(p): os.remove(p)
    return p
def clone(case,need=("b0.jsonl","ivb0.jsonl","tvb0.jsonl")):
    d=os.path.join(BATT,case); os.makedirs(d,exist_ok=True)
    for f in FILES:
        t=os.path.join(d,f)
        if os.path.lexists(t): os.remove(t)
        if f in need: os.symlink(os.path.join(SRC,f),t)
    return d
CASES=[]
def T(name,flags,wt,ww,note,cls="CAUGHT"):
    CASES.append(dict(kind="tool",name=name,flags=flags,wt=wt,ww=ww,note=note,cls=cls))
def S(name,mut,wt,ww,note,cls="CAUGHT"):
    CASES.append(dict(kind="stream",name=name,mut=mut,wt=wt,ww=ww,note=note,cls=cls))
def Wn(name,old,new,wt,ww,note,cls="CAUGHT"):
    CASES.append(dict(kind="wit",name=name,old=old,new=new,wt=wt,ww=ww,note=note,cls=cls))
# ── T 族（band0 短窗：窗口 3227..3400 ⇒ 约 61 笔强制趟）─────────────────────
# ★下面每一条的 wt／ww 都是**实测回填**（`--probe`，SRC＝/tmp/p81_probe，冻结件＝工具 sha e285cd08
#   ／证人 sha deb97c02），不是凭推断写的。改工具或证人后必须重跑 --probe 复核（本行 sha 随之更新）。
FR=3400
T("T01_forge",["--interv","all","--mv-forge"],["C12","C5","C8","C9"],["W1","W2","W3","W4"],
  "登记成强制却不翻位：机器其实走了低段 ⇒ 工具 C5／C8／C9／C12 全红，证人 W1／W2／W3／W4 全红（实测比预测更宽：W3 也红，因为 forged 字段说谎）")
T("T02_model_hilow",["--interv","all","--mv-model-hilow"],["C12","C5","C8","C9"],[],
  "强制趟仍用低段模型＝工具模型选路坏（C5／C8／C9／C12 一起红）；事件流是真实高段 ⇒ 独立证人必须保持绿（两通道分家的正证）",cls="REGISTER")
T("T03_inert",["--interv","all","--mv-inert"],[],[],
  "惰性档：装钩不翻位不发事件 ⇒ 两通道全绿，牙在 runs.sh 第③步的逐字节对照（不是这里）",cls="REGISTER")
T("T04_norestore",["--interv","all","--mv-norestore"],[],["W3"],
  "翻位后不还原：本带高段体内没有任何读 C 的指令 ⇒ 工具侧不可见；证人 W3 是唯一牙")
T("T05_dropbr_b155",["--interv","all","--mv-dropbr","0x0b155"],["C12","C5"],["W1","W2"],
  "B155 对模型与事件流同时失明 ⇒ 观测首笔不再是 B1550：工具 C5／C12 红＋证人 W1／W2 红（W1b 不红＝首笔不是 B1550 的括号本来就不受反向牙约束）")
T("T06_dropexit_e149",["--interv","all","--mv-dropexit","0x0b14a"],["C4","C6"],["W1","W2","W5"],
  "高段唯一在用的出口 RTS 钩不上报 ⇒ 括号永不闭合：工具侧红的是 C4／C6（C12 因强制趟样本 0 降 OBS＝样本 0 不占红），证人 W1／W2／W5 红")
T("T07_inverttaken",["--interv","all","--mv-inverttaken"],["C12","C5"],["W1","W2"],
  "走向按标志取反登记 ⇒ 序列与模型不符：工具 C5／C12＋证人 W1／W2")
T("T08_bad_iv_spec",["--interv","nonsense"],[],[],"坏 --interv 规格必须启动即抛",cls="THROW")
# ── S 族（逐行文本级改写）────────────────────────────────────────────────
def s_drop_first_iv(d):
    f=os.path.join(d,"ivb0.jsonl"); ls=lines(f)
    k=next(i for i,l in enumerate(ls) if '"t":"iv"' in l)
    writelines(f,ls[:k]+ls[k+1:]); return "删掉首个 iv 事件行（第 %d 行）"%k
def s_postc0(d):
    f=os.path.join(d,"ivb0.jsonl"); ls=lines(f)
    k=next(i for i,l in enumerate(ls) if '"t":"iv"' in l)
    o=json.loads(ls[k]); o["postC"]=0; ls[k]=dumps(o); writelines(f,ls); return "首个 iv 的 postC 改 0"
def s_ent_i43(d):
    f=os.path.join(d,"ivb0.jsonl"); ls=lines(f)
    k=next(i for i,l in enumerate(ls) if '"t":"iv"' in l); sv=json.loads(ls[k])["s"]
    for i,l in enumerate(ls):
        o=json.loads(l)
        if o.get("t")=="ent" and o.get("s")==sv:
            o["i43"]=0x6f; ls[i]=dumps(o); break
    writelines(f,ls); return "某强制括号的 ent.i43 改成 $6f（模型会预测 B15F 命中）"
def s_clrpost(d):
    f=os.path.join(d,"ivb0.jsonl"); ls=lines(f)
    k=next(i for i,l in enumerate(ls) if '"t":"iv"' in l); sv=json.loads(ls[k])["s"]
    for i,l in enumerate(ls):
        o=json.loads(l)
        if o.get("t")=="clr" and o.get("s")==sv:
            o["post"]=(o["post"]|1); ls[i]=dumps(o); break
    writelines(f,ls); return "某强制括号的入口清位 post 低位置 1（清位恒等必须红）"
def s_tv_prefix(d):
    f=os.path.join(d,"tvb0.jsonl"); ls=lines(f)
    o=json.loads(ls[3]); o["f"]=o["f"]+1; ls[3]=dumps(o); writelines(f,ls)
    return "靶臂第 4 行（首个 iv 之前）改一个字段 ⇒ 前缀对拍必须红"
def s_drop_br(d):
    f=os.path.join(d,"ivb0.jsonl"); ls=lines(f)
    k=next(i for i,l in enumerate(ls) if '"t":"iv"' in l); sv=json.loads(ls[k])["s"]
    for i,l in enumerate(ls):
        o=json.loads(l)
        if o.get("t")=="br" and o.get("s")==sv and o.get("id")=="B155":
            writelines(f,ls[:i]+ls[i+1:]); return "删掉某强制括号的 B155 走向行"
    raise SystemExit("S07 找不到 B155 行")
def s_nest(d):
    f=os.path.join(d,"ivb0.jsonl"); ls=lines(f)
    k=next(i for i,l in enumerate(ls) if '"t":"iv"' in l)
    ent=next(l for l in ls[:k] if json.loads(l).get("t")=="ent")
    writelines(f,ls[:k]+[ent]+ls[k:]); return "在 iv 之前插一条重复 ent（括号嵌套／未闭合）"
def s_natural_hi(d):
    f=os.path.join(d,"b0.jsonl"); ls=lines(f)
    iv=next(json.loads(l) for l in lines(os.path.join(d,"ivb0.jsonl")) if '"t":"iv"' in l)
    e={"t":"ent","s":999999,"f":iv["f"],"cf":iv["f"],"v4":iv["v4"],"s19":iv["s19"],"s1a":5,
       "i43":iv["i43"],"t044a":0,"tabX":0,"tabY":0,"v34":0,"e3e0_19":0,"e3e0_1a":0,
       "e3ee_19":0,"e3ee_1a":0,"c3c1_19":0,"c3c1_1a":0,"ret":44397}
    writelines(f,ls+[dumps(e)]); return "往基线塞一条 s1a=5 的天然高段 ent（W0 必须红）"
S("S01_drop_iv",s_drop_first_iv,[],["W1b"],"删 iv 事件：带 iv 括号少一个 ⇒ 反向牙 W1b（首笔 B1550 却没标记）必须红")
S("S02_postc0",s_postc0,[],["W3"],"iv 的 postC 改 0 ⇒ W3 翻位现场恒等红")
S("S03_ent_i43",s_ent_i43,[],["W2"],"ent.i43 改成 $6f ⇒ 独立高段模型改判 B15F1 ⇒ W2 红（现场被改＝复算失效）")
S("S04_clr_post",s_clrpost,[],["W2"],"入口清位 post 低位置 1 ⇒ W2 的清位恒等红")
S("S05_tv_prefix",s_tv_prefix,[],["W6a"],"靶臂前缀里改一个字段 ⇒ W6a「前缀唯一差异＝被干预那笔 B155」必须红")
S("S07_drop_br155",s_drop_br,[],["W1","W2"],"删一笔 B155 走向 ⇒ 路径序列缺一条＋首笔不是 B1550 ⇒ W1／W2 红")
S("S08_dup_ent",s_nest,[],["W2","W5"],"重复 ent ⇒ W5 括号平衡红（连带 W2：被塞的括号复放失败）")
S("S09_natural_hi",s_natural_hi,[],["W0"],"基线出现天然高段 ⇒ W0 红（本批的负面证据本身有牙）")
# ── W 族（证人副本）─────────────────────────────────────────────────────
Wn("W01_leg1_invert","    if t==st[\"s19\"]:","    if t!=st[\"s19\"]:",[],["W2","W6d"],
   "把独立高段模型的早退腿一判反 ⇒ W2 与靶臂 W6d 必须红（证人自己的模型有牙，不是照抄工具）")
Wn("W02_bit0_leg_invert","    if (v4&0xa0)!=0xa0: p.append(\"B1A51\")","    if (v4&0xa0)==0xa0: p.append(\"B1A51\")",[],[],
   "把置位尾段的 bit0 判据反转：本批强制趟 100% 走早退腿一，没有任何一趟进入置位段 ⇒ 该支路 0 样本＝构造性空变异（实测两通道全绿）",cls="VACUOUS")
def tool_run(d,flags):
    # 先断开 clone() 留下的符号链接：否则 node writeFileSync 会顺着链接把 SRC 原件改写
    for f in ("ivb0.json","ivb0.jsonl"): real(os.path.join(d,f))
    return run(["node",TOOL,"--band","0","--frames",str(FR),"--json",os.path.join(d,"ivb0.json"),
                "--jsonl",os.path.join(d,"ivb0.jsonl")]+flags)
def snap():
    h={}
    for f in FILES:
        p=os.path.join(SRC,f)
        if os.path.exists(p): h[f]=hashlib.sha256(open(p,"rb").read()).hexdigest()
    h["tool"]=hashlib.sha256(open(TOOL,"rb").read()).hexdigest()
    h["wit"]=hashlib.sha256(open(WIT,"rb").read()).hexdigest()
    return h
before=snap(); res=collections.Counter(); rows=[]
for c in CASES:
    if ONLY and c["name"] not in ONLY: continue
    d=clone(c["name"]); note=""
    if c["kind"]=="tool":
        rc,out,err=tool_run(d,c["flags"])
        note="rc=%d"%rc
        if rc!=0:
            tw=[]
            if "throw" in c["cls"].lower() or "启动即抛" in c["note"] or "Error" in (out+err):
                tw=None
            else: tw=[]
            if tw is None:
                res["THROW" if c["cls"]=="THROW" else "BAD"]+=1
                rows.append((c["name"],c["cls"],"THROW","-","thrown" if c["cls"]=="THROW" else "意外抛出 "+(out+err)[-160:]))
                continue
        t=tags(out)
        if t is None: res["BAD"]+=1; rows.append((c["name"],c["cls"],"-","-","工具没输出 FAILtags")); continue
        tw=norm(t); ww,werr=wit(d)
    elif c["kind"]=="stream":
        for f in FILES:
            src=os.path.join(SRC,f)
            if os.path.lexists(os.path.join(d,f)): os.remove(os.path.join(d,f))
            shutil.copyfile(src,os.path.join(d,f)) if os.path.exists(src) else None
        note=c["mut"](d); tw=[]; ww,_=wit(d)
    else:
        tmp=os.path.join(d,"wit_copy.py"); s=open(WIT,encoding="utf-8").read()
        assert s.count(c["old"])==1,(c["name"],s.count(c["old"]))
        open(tmp,"w",encoding="utf-8").write(s.replace(c["old"],c["new"],1))
        tw=[]; ww,werr=wit(d,tmp)
    exp_t,exp_w=c["wt"],c["ww"]
    if PROBE:
        res["PROBE"]+=1; rows.append((c["name"],c["cls"],"|".join(tw),"|".join(ww),note))
        continue
    if c["cls"]=="REGISTER":
        ok=(tw==exp_t and ww==exp_w)
    elif c["cls"]=="VACUOUS":
        ok=(tw==[] and ww==[])
    else:
        ok=(tw==exp_t and ww==exp_w)
    if not ok:
        res["MISSED" if (not tw and not ww and (exp_t or exp_w)) else "BAD"]+=1
    else: res[c["cls"]]+=1
    rows.append((c["name"],c["cls"],"|".join(tw) or "-","|".join(ww) or "-",note))
after=snap(); drift=[k for k in before if before[k]!=after.get(k)]
for r in rows: print("%-18s want=%-8s got_tool=%-14s got_wit=%-16s %s"%r)
print("TOTAL "+json.dumps(dict(res),ensure_ascii=False))
print("SRC 原件完整性："+("未漂移" if not drift else "漂移 "+str(drift)))
sys.exit(1 if (res.get("MISSED") or res.get("BAD") or drift) else 0)
