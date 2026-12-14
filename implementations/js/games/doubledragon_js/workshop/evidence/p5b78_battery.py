#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b78 变异电池：两条通道**分别**验牙，并把「谁该红、谁故意不红」写清楚。
  · T 族＝给量具 tools/c03c1_reads.js 加 --mv-* 缺陷开关（真跑机器）：看**工具判据**是否恰好红，
    同时跑独立复算证人 p5b78_witness.py 看**证人**是否也红（两通道各自的牙分开登记）。
  · S 族＝只改事件流 jsonl / 计数 json（不重跑机器，秒级）：验证人自己的牙。
  · W 族＝改**证人自身**的副本（原件一字不动、只读 SRC）：量具自纠第 10 条那类
    "钉档键类型对 JSON 不稳定"的形状，S 族吃不到，只能从证人这一侧验牙。
分类口径：
  CAUGHT   实测红集合 == 期望红集合（工具侧与证人侧两条集合都要相等）
  THROW    启动即抛（链1 名册逐字节自检类）
  REGISTER 设计上只坏一条通道：另一条通道**故意**保持绿 ⇒ 登记该判据是冗余证人，不是漏牙
  VACUOUS  构造性空变异：该字段不参与任何判据，按口径必然看不见（必须写明为什么）
  MISSED   期望有红却全绿＝漏牙；BAD＝红在了别处
构造纪律（沿用 P5b44/73/75/76/77）：每条变异只改一处；每个用例独立目录（其余文件 symlink，
被改那件落实档）；每轮强制重挂 symlink；不改 /tmp 原件；用例目录不删（沙箱禁 rm），跑完打印路径。
期望集合的来路：先 --probe 取实测红集合再回填，不凭想象写。
用法: python3 evidence/p5b78_battery.py [--probe] [--only A,B] [--src RUN目录]"""
import json,os,sys,shutil,subprocess,collections
HERE=os.path.dirname(os.path.abspath(__file__)); W=os.path.abspath(os.path.join(HERE,".."))
SRC=os.path.abspath(sys.argv[sys.argv.index("--src")+1] if "--src" in sys.argv else "/tmp/p78_run3")
PROBE="--probe" in sys.argv
ONLY=set(x.strip() for x in sys.argv[sys.argv.index("--only")+1].split(",")) if "--only" in sys.argv else None
BATT="/tmp/p78_batt"
TOOL=os.path.join(W,"tools","c03c1_reads.js"); WIT=os.path.join(HERE,"p5b78_witness.py")
def run(cmd):
    p=subprocess.run(cmd,cwd=W,capture_output=True,text=True); return p.returncode,p.stdout,p.stderr
def tags(txt):
    for ln in txt.split("\n"):
        if ln.startswith("FAILtags= "): return json.loads(ln[len("FAILtags= "):])
    return None
def norm(ts):
    """判据 tag 归一＝「带N 」去掉；取判据号（必要时带 R#）；「合并 …」整条保留"""
    out=set()
    for t in ts:
        if t.startswith("合并"): out.add(t); continue
        tk=t.split(" ")
        if tk[0].startswith("带"): tk=tk[1:]
        key=[tk[0]]
        if len(tk)>1 and tk[1].startswith("R") and tk[1][1:].isdigit(): key.append(tk[1])
        out.add(" ".join(key))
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
    """★量具自纠（本批电池首版踩过）：用例目录里的文件是 **symlink**，
    直接 open(...,"w") 会顺链接写穿到 SRC 原件＝变异污染了基线。写之前一律先断链。"""
    if os.path.lexists(p): os.remove(p)
    return p
def wr(d,f,A):
    open(real(os.path.join(d,f)),"w",encoding="utf-8").write("\n".join(json.dumps(o,ensure_ascii=False,sort_keys=True) for o in A)+"\n")
def clone(case):
    d=os.path.join(BATT,case); os.makedirs(d,exist_ok=True)
    for b in (0,1,2,3):
        for ext in (".jsonl",".json"):
            f="b%d%s"%(b,ext); t=os.path.join(d,f)
            if os.path.lexists(t): os.remove(t)
            os.symlink(os.path.join(SRC,f),t)
    return d
CASES=[]
def T(name,band,frames,flags,wt,ww,note,cls="CAUGHT"):
    CASES.append(dict(kind="tool",name=name,band=band,frames=frames,flags=flags,wt=wt,ww=ww,note=note,cls=cls))
def S(name,mut,want,note,cls="CAUGHT"):
    CASES.append(dict(kind="stream",name=name,mut=mut,want=want,note=note,cls=cls))
# ── T 族（量具缺陷开关；band0/4200 帧＝约 35 秒的短窗，band1 用于页填充样本）──
T("T01_dropread_R1",0,4200,["--mv-dropread","0x08c9f"],
  ["C2a"],["W2","合并 总线恒等四带合计"],
  "读站不上报但机器照旧读 ⇒ 只有总线恒等红。★实测要点：整站被吞会让该站的谓词/闭包判据因**样本 0** 降 OBS 而不是变红，"+
  "所以「站点被整体漏计」这件事唯一的牙是总线通道（W2/C2a）；把 OBS 当绿就会漏掉这类缺陷")
T("T02_dropinst_R1",0,4200,["--mv-dropinst","1"],
  ["C1c","C2a","C2c","C2d"],["W2","合并 总线恒等四带合计"],
  "整个钩不装：除总线恒等外还被**钩外通道**逐笔反解抓到（C2c/C2d），另加声明的钩数 C1c；与 T01 失效面不同＝两条独立的牙")
T("T03_incskip",0,4200,["--mv-incskip"],
  ["C2a","C2b","C6"],["W2","W6","合并 总线恒等四带合计"],"inc 事件只报一半：总线写笔少一半＋值账本出现 pre 断裂")
T("T04_noms",1,6000,["--mv-noms"],
  ["C2a","C2b"],["W2","W7b","合并 总线恒等四带合计"],
  "页填充事件不上报（band1 from=0 才有填充样本）：总线恒等红；证人的来源闭合也因**账本没有种子**红。"+
  "注：W7c 覆盖面此时是「样本 0」降 OBS，不是红——事件全没了自然无覆盖面可谈")
T("T05_invertz",0,4200,["--mv-invertz"],
  ["C4 R1","C4 R3","C4 R6","C5 R1","C5 R3","C5 R5","C5 R6","C7 R5","C7 R6"],
  ["W4 R1","W4 R3","W4 R6","W5 R1","W5 R3","W5 R5","W5 R6","W9 R5","W9 R6"],
  "分支走向取反 ⇒ 谓词多重集（C5/W5）红，且**闭包恒等（C4/W4）与闸门恒等（C7/W9）同红**：三条独立判据共享同一处标志读取")
T("T06_wrongidx",0,4200,["--mv-wrongidx"],
  ["C5 R1"],["W5 R1"],
  "abs,X 站的 ea 改按 Y 算 ⇒ R1 的谓词复算立刻失配。★实测要点：cmp 三站在本窗内**没红**——取错槽的读数"+
  "只要仍与 A 不相等，beq 的真假就不变，谓词判据对「换槽但保持不等」不敏感（值账本同理）。"+
  "读侧地址错位只能靠**站点名册逐字节自检＋闸门恒等**防，不能指望谓词判据兜住")
T("T07_ledgeroff",0,4200,["--mv-ledgeroff"],
  ["C6"],[],"工具内部值账本种子 +1：只坏内部复算；证人独立重建账本 ⇒ **故意不红**＝登记 C6 为冗余证人","REGISTER")
T("T08_nobus",0,4200,["--mv-nobus"],
  ["C2a","C2b","C2c","C2d"],["W2","合并 总线恒等四带合计"],"关掉总线观察者：链2 必须**显式判红**，不许静默 PASS（假绿口子）")
T("T09_badlist",0,4200,["--mv-badlist"],[],[],"名册整体挪一字节 ⇒ 链1 逐字节自检启动即抛","THROW")
T("T10_label",0,4200,["--mv-label"],[],[],"只改措辞不改计数 ⇒ 构造性空变异。VACUOUS 理由＝本电池比对口径是判据 tag 集合，"
  "刻意不比措辞；否则措辞改动会伪装成判据失效","VACUOUS")
T("T11_dropread_R7",0,4200,["--mv-dropread","0x0b2cc"],
  ["C2a","C9 R7"],["W10","W2","合并 总线恒等四带合计"],
  "记录站的读不上报 ⇒ 值流配对出现**无读可配**孤儿（C9/W10）＋总线恒等红。"+
  "★本条同时暴露并修掉一处新量具缺陷：C9 首版在「配对 0」时整条降 OBS，把孤儿一起吃掉＝摘牙；"+
  "现改为只有「配对 0 且无孤儿」才降 OBS（T11 正是这条修正的证人）")
# ── S 族（只改事件流／计数；验证人自己的牙）───────────────────────────────
def m_forge_rec(d):
    A=jl(d,"b3.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="cs" and e["ph"]=="ph$0b2d1"]
    assert k,"带 3 没有记录站事件"
    e=dict(A[k[-1]]); e["s"]=max(x["s"] for x in A)+1; e["a"]=(e["a"]+37)&0xff
    A.append(e); wr(d,"b3.jsonl",A)
def m_val(d):
    A=jl(d,"b3.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="rd" and e["id"]=="R5"]
    A[k[len(k)//2]]["val"]=(A[k[len(k)//2]]["val"]+1)&0xff; wr(d,"b3.jsonl",A)
def m_reca(d):
    A=jl(d,"b3.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="cs" and e["ph"]=="ph$0b2d1"]
    A[k[0]]["a"]=(A[k[0]]["a"]+5)&0xff; wr(d,"b3.jsonl",A)
def m_idx(d):
    A=jl(d,"b3.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="rd" and e["id"]=="R5"]
    A[k[0]]["idx"]=(A[k[0]]["idx"]+1)&0xff; wr(d,"b3.jsonl",A)
def m_dropbr(d):
    A=jl(d,"b3.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="br" and e["ph"]=="ph$0b1d3"]
    wr(d,"b3.jsonl",[e for i,e in enumerate(A) if i!=k[0]])
def m_droprd(d):
    A=jl(d,"b3.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="rd" and e["id"]=="R5"]
    wr(d,"b3.jsonl",[e for i,e in enumerate(A) if i!=k[0]])
def m_wpost(d):
    A=jl(d,"b2.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="wr"]
    A[k[0]]["post"]=(A[k[0]]["post"]+1)&0xff; wr(d,"b2.jsonl",A)
def m_msval(d):
    A=jl(d,"b1.jsonl")
    for i,e in enumerate(A):
        if e["t"]=="ms": A[i]["val"]=0x5a
    wr(d,"b1.jsonl",A)
def m_diagonly(d):
    A=jl(d,"b3.jsonl"); k=[i for i,e in enumerate(A) if e["t"]=="rd"]
    for i in k[:20]: A[i]["s19"]=(A[i]["s19"]+1)&0xff
    wr(d,"b3.jsonl",A)
def m_unknown_site(d):
    A=jl(d,"b3.jsonl"); e=dict(A[0]); e["t"]="cs"; e["ph"]="ph$7ffff"; e["s"]=max(x["s"] for x in A)+1
    A.append(e); wr(d,"b3.jsonl",A)
def m_buscount(d):
    p=os.path.join(d,"b3.json"); j=json.load(open(p,encoding="utf-8")); j["pin"]["bus"]["rd"]+=1
    json.dump(j,open(real(p),"w",encoding="utf-8"),ensure_ascii=False,indent=1)
S("S01_forge_rec",m_forge_rec,["W10"],
  "在流尾伪造一笔记录站写（假值）⇒ 值流配对红。★实测要点：来源闭合 W7b **不红**——伪造件挂在流尾，"+
  "它后面已经没有比较读消费这条记录；同一缺陷换个注入位置（S03）才会两条同红")
S("S02_val",m_val,["W6"],
  "改一笔读站读数（+1）⇒ 值账本红。★实测要点：谓词判据不红——cmp 只看 A==读数 的**真假**，"+
  "+1 保持不等就不翻转（与 T06 同一课）；数值被悄悄改动的牙在账本侧")
S("S03_reca",m_reca,["W10","W7b"],
  "把一条记录站写的值改错（流中间）⇒ 值流配对红，且此后消费该槽记录的比较读**来源不可归**（W7b 同红）")
S("S04_idx",m_idx,["W8"],"比较读的 idx 挪一位 ⇒ 记录槽号与被比较槽号不再相等")
S("S05_dropbr",m_dropbr,["W9 R5"],
  "删一笔闸门分支事件 ⇒ 只有闸门恒等红。★实测要点：W4 R5 的入边合计只取 ph$0b1d3 的**跳**腿（四带跳=0），"+
  "删掉一条不跳腿不改变该合计；W5 的谓词多重集按站点而非按分支事件计，也不红。三条判据射程不同，不能当一条用")
S("S06_droprd",m_droprd,["W2","W5 R5","W9 R5","合并 总线恒等四带合计"],"删一笔比较读 ⇒ 总线恒等立刻红（独立通道）")
S("S07_wpost",m_wpost,["W6"],"inc 的 post 被改 ⇒ 值账本数值律红")
S("S08_msval",m_msval,["W6","W7b","W7c"],
  "页填充值改非零 ⇒ 覆盖面（必须全 0）红、账本首个种子与首笔 inc 的 pre 断裂红、来源闭合红。"+
  "★本条是**键空间修正的证人**：首版把 ms 的全址（$03c1）与 rd/wr 的掩码址（$c1）当两种键，"+
  "填充种子从未进过账本 ⇒ W6 对页填充永远没牙；改成一律低 8 位入账后本条才红得起来")
S("S09_diag",m_diagonly,[],"只改 s19/s1a/s12 三个诊断字段。VACUOUS 理由＝这三个字段是给人看的现场抄录，"
  "不进任何判据（判据吃 idx/val/a/ea/s/f）；若把它们算进判据，就会把「记录更全」误当成「证据更强」","VACUOUS")
S("S10_site",m_unknown_site,["W1"],
  "伪造名册外站点事件 ⇒ 名册覆盖面红（工具换钩点而证人名册不跟＝立刻露）")
S("S11_bus",m_buscount,["W2","合并 总线恒等四带合计"],"只改 json 的总线计数 ⇒ 两通道对拍红（计数被手改也露）")

# ── W 族＝改**证人自身**（复制副本改，原件一字不动）：钉档形状守卫的牙 ──
def wit_copy(case,old,new):
    d=os.path.join(BATT,case); os.makedirs(d,exist_ok=True)
    src=open(WIT,encoding="utf-8").read()
    assert src.count(old)==1,"W 族变异串没命中:"+case
    q=os.path.join(d,"wit_mut.py"); open(q,"w",encoding="utf-8").write(src.replace(old,new))
    return q
def WC(name,old,new,want,note,cls="CAUGHT"):      # 不叫 W：W 已是 workshop 根目录变量
    CASES.append(dict(kind="wit",name=name,old=old,new=new,want=sorted(want),note=note,cls=cls))
WC("W01_intkey_pin",
  '"delta_top":{str(k):v for k,v in sorted(delta.items(),key=lambda kv:(-kv[1],kv[0]))[:6]},',
  '"delta_top":dict(sorted(delta.items(),key=lambda kv:(-kv[1],kv[0]))[:6]),',
  ["钉档形状自洽（往返稳定）"],
  "把证人的 delta_top 键改回 int（json 往返会把它变成 str 键）⇒ 形状自洽守卫必须红。"+
  "★本条＝量具自纠第 10 条的证人：本批首版 --pin 档因为 int 键与钉档文件永远不相等而**无条件假红**"+
  "（四带判据全绿却报「钉档零漂移」）。W 族只吃 SRC 不写任何文件，也不动证人原件。","CAUGHT")

import hashlib
def sha(p): return hashlib.sha256(open(p,"rb").read()).hexdigest()[:16]
SRC_SHA={f:sha(os.path.join(SRC,f)) for b in (0,1,2,3) for f in ("b%d.jsonl"%b,"b%d.json"%b)}
tot=collections.Counter(); rows=[]
for c in CASES:
    if ONLY and c["name"] not in ONLY: continue
    if c["kind"]=="tool":
        d=os.path.join(BATT,c["name"]); shutil.rmtree(d,ignore_errors=True); os.makedirs(d,exist_ok=True)
        rc,out,err=tool_run(d,c["band"],c["frames"],c["flags"]); tl=tags(out)
        if tl is None: st,gt,gw="THROW",[],[]
        else: st,gt,gw="OK",norm(tl),wit_run(d,bands=str(c["band"]))   # T 族目录里只有一条带的产物
        wt=c["wt"]; ww=c["ww"]
        if c["cls"]=="THROW": ok=(st=="THROW")
        elif c["cls"]=="VACUOUS": ok=(st=="OK" and not gt and not gw)
        elif c["cls"]=="REGISTER": ok=(st=="OK" and gt==sorted(wt) and not gw)
        else: ok=(st=="OK" and gt==sorted(wt) and gw==sorted(ww))
        if not ok: status=("MISSED" if st=="OK" and not gt and not gw else "BAD")
        elif c["cls"]=="THROW": status="THROW"
        elif c["cls"]=="VACUOUS": status="VACUOUS"
        elif c["cls"]=="REGISTER": status="REGISTER"
        else: status="CAUGHT"
    elif c["kind"]=="wit":
        q=wit_copy(c["name"],c["old"],c["new"])
        rc,out,err=run([sys.executable,q,SRC,"--pin",os.path.join(HERE,"p5b78_pin_witness.json")])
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
    if PROBE: print("%-16s %-8s tool=%s wit=%s"%(c["name"],status,gt,gw))
    elif status!="CAUGHT": print("  %-16s %-8s tool=%s wit=%s"%(c["name"],status,gt if c["kind"]=="tool" else "-",gw))
    rows.append((c["name"],status,c["note"]))
print("== 用例清单（状态＋构造理由）==")
for n,s,note in rows: print("%-16s %-8s %s"%(n,s,note))
drift=[f for f,h in SRC_SHA.items() if sha(os.path.join(SRC,f))!=h]
print("SRC 原件完整性（变异不得写穿 symlink 改基线）＝","未漂移" if not drift else "★漂移 "+",".join(drift))
print("TOTAL",dict(tot))
print("电池红集合≠期望集合的条目数=",sum(1 for _,s,_ in rows if s in ("MISSED","BAD")))
