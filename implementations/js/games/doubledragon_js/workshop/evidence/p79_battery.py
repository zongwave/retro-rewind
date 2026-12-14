#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b79 变异电池：三条通道**分别**验牙（工具判据 C1..C11 ／ 独立复算证人 W1..W11 ／ 证人自身）。
  · T 族＝给量具 tools/hitgate_carry.js 加 --mv-* 缺陷开关（真跑机器，band0 短窗）：
    看工具判据是否恰好红，并同时跑证人对**变异后的事件流**复算，两通道各自的牙分开登记。
  · S 族＝只改事件流 jsonl（不重跑机器，秒级）：验证人自己的牙。
  · W 族＝改证人自身的副本（原件一字不动、只读 SRC）：证人自己的守卫是否有牙。
分类口径（与 P5b78 一致）：
  CAUGHT   实测红集合 == 期望红集合（工具侧与证人侧两条集合都要相等）
  THROW    启动即抛（链1 名册逐字节自检类）
  REGISTER 设计上只坏一条通道：另一条通道**故意**保持绿 ⇒ 登记为冗余证人／单通道牙，不是漏牙
  VACUOUS  构造性空变异：该字段/该支路不参与任何判据（必须写明为什么）
  MISSED   期望有红却全绿＝漏牙；BAD＝红在了别处
构造纪律：每条变异只改一处；用例目录独立（S/W 族其余文件 symlink，被改那件先 real() 断链）；
不改 SRC 原件（跑完做 sha 完整性对账）；用例目录不删（沙箱禁 rm），跑完打印路径。
期望集合的来路：先 --probe 取实测红集合再回填，不凭想象写。
用法: python3 evidence/p79_battery.py [--probe] [--only A,B] [--src RUN目录]"""
import json,os,sys,shutil,subprocess,collections,hashlib
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
SRC=os.path.abspath(sys.argv[sys.argv.index("--src")+1] if "--src" in sys.argv else "/tmp/p79_wrun")
PROBE="--probe" in sys.argv
ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(",")) if "--only" in sys.argv else None
BATT="/tmp/p79_batt"
TOOL=os.path.join(W,"tools","hitgate_carry.js"); WIT=os.path.join(HERE,"p79_witness.py")
def run(cmd):
    p=subprocess.run(cmd,cwd=W,capture_output=True,text=True); return p.returncode,p.stdout,p.stderr
def tags(txt):
    for ln in txt.split("\n"):
        if ln.startswith("FAILtags= "): return json.loads(ln[len("FAILtags= "):])
    return None
def norm(ts):
    """判据 tag 归一：工具侧取判据号（C1/C3a/C5b…）；证人侧剥「bandN 」取 W 号；「合并 …」整条保留"""
    out=set()
    for t in ts:
        if t.startswith("合并"): out.add(t); continue
        tk=t.split(" ")
        if tk[0].startswith("band"): tk=tk[1:]
        out.add(tk[0])
    return sorted(out)
def tool_run(d,band,frames,flags):
    return run(["node",TOOL,"--band",str(band),"--frames",str(frames),
                "--json",os.path.join(d,"b%d.json"%band),"--jsonl",os.path.join(d,"b%d.jsonl"%band)]+flags)
def wit_run(d,bands="0,1,2,3"):
    rc,out,err=run([sys.executable,WIT,d,"--bands",bands]); t=tags(out)
    assert t is not None,"证人没输出 FAILtags（rc=%s）：%s"%(rc,(out+err)[-500:])
    return norm(t)
def jl(d,f): return [json.loads(x) for x in open(os.path.join(d,f),encoding="utf-8") if x.strip()]
def real(p):
    """用例目录里的文件是 symlink：写之前一律先断链，否则变异会顺着链接写穿 SRC 基线。"""
    if os.path.lexists(p): os.remove(p)
    return p
def wr(d,f,A):
    open(real(os.path.join(d,f)),"w",encoding="utf-8").write("\n".join(json.dumps(o,ensure_ascii=False,sort_keys=True) for o in A)+"\n")
def clone(case):
    d=os.path.join(BATT,case); os.makedirs(d,exist_ok=True)
    for b in (0,1,2,3):
        for ext in (".jsonl",):
            f="b%d%s"%(b,ext); t=os.path.join(d,f)
            if os.path.lexists(t): os.remove(t)
            os.symlink(os.path.join(SRC,f),t)
    return d
CASES=[]
def T(name,band,frames,flags,wt,ww,note,cls="CAUGHT"):
    CASES.append(dict(kind="tool",name=name,band=band,frames=frames,flags=flags,wt=wt,ww=ww,note=note,cls=cls))
def S(name,mut,want,note,cls="CAUGHT"):
    CASES.append(dict(kind="stream",name=name,mut=mut,want=want,note=note,cls=cls))

# ── T 族（量具缺陷开关；band0 窗口从 f3227 起 ⇒ 帧数必须 >3227 才有样本）────────────
T("T01_dropexit",0,4200,["--mv-dropexit","0x0b20f"],["C4","C6","C9"],["W1"],
  "主出口 RTS 的钩不上报 ⇒ 括号永不闭合：入口≠收口、C 消费侧、总线归属一连串红（不是只红一条）")
T("T02_dropcall",0,4200,["--mv-dropcall"],["C6"],["W9","W10","W11","合并 逐趟复算四带全绿"],
  "调用点 bcs 不上报 ⇒ 只有 C 消费侧恒等红（其余判据看不见消费侧＝单一牙，证人侧同红才算双保险）")
T("T03_dropbr_gate",0,4200,["--mv-dropbr","0x0b1eb"],["C5"],["W2","合并 逐趟复算四带全绿"],
  "低槽段 bit1 闸门（带内真执行）钩不上报 ⇒ 逐笔走向序列缺一笔：路径模型红（总数不变，逐笔才抓得住）")
T("T03z_dropbr_zerostation",0,4200,["--mv-dropbr","0x0b1a5"],[],[],
  "把钩摘在 ph$0b1a5（名册内但四带**零执行**——只有高槽支路能走到它）上。★VACUOUS 理由＝该站四带 0 次执行，"+
  "摘掉它的钩对机器与事件流都没有任何差别；本条是「站点在名册里 ≠ 站点在证据里」的证人，"+
  "与 [S12] 的零样本清单互为正反面")
T("T04_dropbr_155",0,4200,["--mv-dropbr","0x0b155"],["C5"],["W2","合并 逐趟复算四带全绿"],
  "入口分派第一条分支（四带只走一跳腿）钩不上报 ⇒ 走向序列缺该腿；★同时是「单走向腿」的负面证据证人")
T("T05_inverttaken",0,4200,["--mv-inverttaken"],["C5"],["W2","合并 逐趟复算四带全绿"],
  "走向按标志取反登记 ⇒ 路径模型红。★实测要点：置位集合与出口 C 是从机器现场取的，不跟着翻转 ⇒ "+
  "走向与结果两条通道互相纠错，只改一条必红")
T("T06_model_stale",1,6000,["--mv-model-stale"],["C5"],[],
  "模型改用**清位前**的 $0004 算判零 ⇒ 工具的逐笔走向模型红（＝入口清位这条动作在模型里有牙）。"+
  "★首版跑带 0 的 4200 帧短窗时**全绿**（那截窗口入口低 3 位全是 0）⇒ 换带 0 全带仍旧全绿："+
  "带 0 全带仍看不见：那里低 3 位非零的入口（v212/v112/v240）全都会顺带置一位 ⇒ 机器也算出「非零」，"+
  "stale 与真值恰好相等；换到带 1（v22/v23 共 3 趟：低位非零但一位都不置）才红。"+
  "教训＝空转的变异未必是没牙，也可能是**取值刚好抵消**；要找的是「低位非零且本趟不置位」的反例样本。"+
  "REGISTER 理由＝坏的是**工具自己的模型**，证人手里是另一份独立抄写的控制流，不吃这个开关 ⇒ 证人按构造不红；反过来若哪天证人也被这条开关染红，说明两边其实共用了一份模型＝假双保险", "REGISTER")
T("T07_model_mask",0,4200,["--mv-model-mask","0x20"],["C5","C8","C9"],["W6","合并 逐趟复算四带全绿"],
  "模型先把 $0004 高位 and #~mask 再算 ⇒ 高位参与判定的两条分支预测翻转 ⇒ 走向模型红（＝高位不是无关位）")
T("T08_model_nomatch",0,4200,["--mv-model-nomatch"],[],[],
  "模型把两条匹配腿一律当不匹配。★VACUOUS 理由＝匹配腿在四带内 0 样本（比较读 760 笔里 A＝被比较值 0 笔），"+
  "该支路从未被执行，任何只改这条支路的模型变异都必然看不见；这不是漏牙，而是本批负面证据的另一面",
  "VACUOUS")
T("T09_nobus",0,4200,["--mv-nobus"],["C9"],["W5","合并 逐趟复算四带全绿"],
  "关总线观察者 ⇒ 工具 C9 显式判红（不许静默 PASS）。★实测要点：证人 W5 也红——总线笔数是**随出口事件**"+
  "落进 jsonl 的（exit.nR/nW），关观察者会让这些字段变 0 ⇒ 两条通道各有一份牙，不是冗余证人")
T("T10_badlist",0,60,["--mv-badlist"],[],[],"声明名册挪一字节 ⇒ 链1 逐字节自检启动即抛（自检有牙的反向兜底）","THROW")
T("T11_label",0,4200,["--mv-label"],[],[],
  "只改输出措辞（--mv-label）不改任何计数。VACUOUS 理由＝判据一律吃事件与计数，措辞不进判据；"+
  "本条证明「输出变了」不等于「证据变了」，也防止电池把打印差异误读成红","VACUOUS")

# ── S 族（只改事件流；证人独立复算的牙）──────────────────────────────────────
def m_drop_exit(d):
    A=jl(d,"b2.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="exit"]
    wr(d,"b2.jsonl",[e for i,e in enumerate(A) if i!=k[0]])
def m_flip_br(d):
    A=jl(d,"b3.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="br"]
    A[k[0]]["taken"]=1-A[k[0]]["taken"]; wr(d,"b3.jsonl",A)
def m_set_post(d):
    A=jl(d,"b1.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="set"]
    A[k[0]]["post"]=(A[k[0]]["post"]+1)&0xff; wr(d,"b1.jsonl",A)
def m_bcs_taken(d):
    A=jl(d,"b0.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="bcs" and e["s"]>=0]
    A[k[0]]["taken"]=1-A[k[0]]["taken"]; wr(d,"b0.jsonl",A)
def m_drop_arr(d):
    A=jl(d,"b2.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="arr" and e["ph"]=="ph$0ad70"]
    wr(d,"b2.jsonl",[e for i,e in enumerate(A) if i!=k[0]])
def m_drop_clr(d):
    A=jl(d,"b1.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="clr"]
    wr(d,"b1.jsonl",[e for i,e in enumerate(A) if i!=k[0]])
def m_exit_ph(d):
    A=jl(d,"b0.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="exit" and e["id"]=="E20E"]
    A[k[0]]["ph"]="ph$0b20d"; wr(d,"b0.jsonl",A)
def m_high_s1a(d):
    A=jl(d,"b2.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="ent"]
    A[k[0]]["s1a"]=5; wr(d,"b2.jsonl",A)
def m_diag(d):
    A=jl(d,"b3.jsonl")
    n=0
    for i,e in enumerate(A):
        if e["t"]=="ent" and e["s1a"]<4 and n<20:
            A[i]["i43"]=(e["i43"]+1)&0xff; A[i]["t044a"]=(e["t044a"]+1)&0xff; n+=1
    wr(d,"b3.jsonl",A)
def m_v4post(d):
    A=jl(d,"b0.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="exit"]
    A[k[0]]["v4post"]=(A[k[0]]["v4post"]+8)&0xff; wr(d,"b0.jsonl",A)
def m_lo(d):
    A=jl(d,"b1.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="exit" and e["lo"]>0]
    A[k[0]]["lo"]=A[k[0]]["lo"]+1; wr(d,"b1.jsonl",A)
S("S01_drop_exit",m_drop_exit,["W1"],"删一笔出口 RTS 事件 ⇒ 括号配对红（有 ent 没 exit）")
S("S02_flip_br",m_flip_br,["W2","合并 逐趟复算四带全绿"],"翻一笔分支走向 ⇒ 逐笔走向复算红（证人自己的模型，不靠工具）")
S("S03_set_post",m_set_post,["W6","合并 逐趟复算四带全绿"],"改一笔 STA $0004 的 post ⇒ 观测侧数值律红（pre|掩码≠post／末笔位集合断裂）")
S("S04_bcs_taken",m_bcs_taken,["W9","W10","W11","合并 逐趟复算四带全绿"],"翻一笔调用点 bcs 的 taken ⇒ 出口 C≡消费侧走向红")
S("S05_drop_arr",m_drop_arr,["W11"],"删一笔 C=0 链到达事件 ⇒ 链逐站对齐红")
S("S06_drop_clr",m_drop_clr,["W7"],"删一笔清位后现场取样 ⇒ W7 红。★本条＝W7 补牙的证人（首版 W7 只打印不判红＝没牙）")
S("S07_exit_ph",m_exit_ph,["W4","合并 逐趟复算四带全绿"],"把 E20E 的出口 RTS 站改成 E20C 的站（腿与站不一致）⇒ 出口腿复算红")
S("S08_high_s1a",m_high_s1a,["W2","W4","W5","合并 逐趟复算四带全绿"],"把一趟入口现场的 $1a 改成 5（伪装高槽支路）⇒ 复算走高槽路径与观测不符")
S("S09_diag",m_diag,[],"只改低槽趟的 i43/t044a 两个诊断字段。★VACUOUS 理由＝这两个字段只被**高槽支路**消费，"+
  "而高槽支路四带 0 样本 ⇒ 它们在本批不参与任何判据；这条空变异同时是本批负面证据的另一面（高槽段无动态证人）",
  "VACUOUS")
S("S10_v4post",m_v4post,["W7"],"改出口记的 v4post ⇒ 与清位后现场对不上 ⇒ W7 红（两条独立取样通道互校）")
S("S11_lo",m_lo,["W6","合并 逐趟复算四带全绿"],"改出口记的 lo（本趟位集合）⇒ 观测侧 C 自洽红（lo≠0 ⟺ C=1 与 lo≡set 掩码并集两条都吃它）")

# ── W 族＝改证人自身的副本（原件一字不动、只读 SRC）────────────────────────
def wit_copy(case,old,new):
    d=os.path.join(BATT,case); os.makedirs(d,exist_ok=True)
    src=open(WIT,encoding="utf-8").read()
    assert src.count(old)==1,"W 族变异串没命中:"+case
    q=os.path.join(d,"wit_mut.py"); open(q,"w",encoding="utf-8").write(src.replace(old,new))
    return q
def WC(name,old,new,want,note,cls="CAUGHT"):
    CASES.append(dict(kind="wit",name=name,old=old,new=new,want=sorted(want),note=note,cls=cls))
WC("W01_intkey_lohist","lo_from_obs[str(lo)]+=1","lo_from_obs[lo]+=1",["钉档形状自洽（往返稳定）"],
   "把本趟位集合直方的键改回 int ⇒ json 往返把 int 键变 str 键 ⇒ 形状自洽守卫必须红"+
   "（P5b78 量具自纠第 10 条的同类：int 键会让钉档档内与档外永不相等＝无条件假红）")
WC("W02_chain_tail","if bb==BPL80:","if bb==BPL80 and False:",["W11"],
   "摘掉证人对 $0ad80 的分支站特判（分支站只发 drv 不发 arr）⇒ W11 必须红。"+
   "★本条证明「链尾用 bpl 执行数复算」这条修正是承重墙，不是装饰")

def sha(p):
    h=hashlib.sha256()
    with open(p,"rb") as f:
        for b in iter(lambda:f.read(1<<20),b""): h.update(b)
    return h.hexdigest()[:16]
SRC_SHA={("b%d.jsonl"%b):sha(os.path.join(SRC,"b%d.jsonl"%b)) for b in (0,1,2,3)}
tot=collections.Counter(); rows=[]
for c in CASES:
    if ONLY and c["name"] not in ONLY: continue
    if c["kind"]=="tool":
        d=os.path.join(BATT,c["name"]); shutil.rmtree(d,ignore_errors=True); os.makedirs(d,exist_ok=True)
        rc,out,err=tool_run(d,c["band"],c["frames"],c["flags"]); tl=tags(out)
        if tl is None: st,gt,gw="THROW",[],[]
        else: st,gt,gw="OK",norm(tl),wit_run(d,bands=str(c["band"]))
        wt=c["wt"]; ww=c["ww"]
        if c["cls"]=="THROW": ok=(st=="THROW")
        elif c["cls"]=="VACUOUS": ok=(st=="OK" and not gt and not gw)
        elif c["cls"]=="REGISTER": ok=(st=="OK" and gt==sorted(wt) and not gw)
        else: ok=(st=="OK" and gt==sorted(wt) and gw==sorted(ww))
        if not ok: status=("MISSED" if st=="OK" and not gt and not gw else "BAD")
        else: status=c["cls"] if c["cls"]!="CAUGHT" else "CAUGHT"
    elif c["kind"]=="wit":
        q=wit_copy(c["name"],c["old"],c["new"])
        rc,out,err=run([sys.executable,q,SRC])
        tl=tags(out); assert tl is not None,"W 族证人没输出 FAILtags（rc=%s）：%s"%(rc,(out+err)[-400:])
        gw=norm(tl); gt=[]
        ok=(gw==c["want"]); status="CAUGHT" if ok else ("MISSED" if not gw else "BAD")
    else:
        d=clone(c["name"]); c["mut"](d); gw=wit_run(d); gt=[]
        want=sorted(c["want"])
        if c["cls"]=="VACUOUS": ok=(not gw); status="VACUOUS" if ok else "BAD"
        else:
            ok=(gw==want); status="CAUGHT" if ok else ("MISSED" if not gw else "BAD")
    tot[status]+=1
    if PROBE: print("%-16s %-8s tool=%s wit=%s"%(c["name"],status,gt,gw),flush=True)
    elif status!="CAUGHT": print("  %-16s %-8s tool=%s wit=%s"%(c["name"],status,gt if c["kind"]=="tool" else "-",gw),flush=True)
    rows.append((c["name"],status,c["note"]))
print("== 用例清单（状态＋构造理由）==")
for n,s,note in rows: print("%-16s %-8s %s"%(n,s,note))
drift=[f for f,h in SRC_SHA.items() if sha(os.path.join(SRC,f))!=h]
print("SRC 原件完整性（变异不得写穿 symlink 改基线）＝","未漂移" if not drift else "★漂移 "+",".join(drift))
print("TOTAL",dict(tot))
print("电池红集合≠期望集合的条目数=",sum(1 for _,s,_ in rows if s in ("MISSED","BAD")))
