#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b85 独立判据：状态字节 `$E2,x`（窗口 $00E2..$00E8）的写手归属＋值来源＋读时刻咬合。

输入
  <src>/x_<band>.jsonl     tools/p85_e2_writes.js 产的事件流（v2）
                           [meta] 首行／[W] 窗口总线写／[L] 装填时刻证人／[R] 读时刻
  <src>/roster_<band>.json 同工具产的名册档（写手站表＋值源模型表＋尾入边推导表＋读站名册）
  <p84src>/ylet_<band>.jsonl（可选）P5b84 装载腿事件流＝跨工具独立证人（另一套挂点）

带隔离：三带各自从 s=0 起编号；名册**逐带一份**（P5b84 §7 ⑩ 教训：合并名册会遮单带缺口），
        所有计数、名册覆盖、别名腿一律逐带重算，不看别的带。

六层证人（每层都是能证伪的命题）
  L0 通道   meta 必在首行且 schema/tape/frames/win 与带配置对；全流 s 连续无洞；
            事件只允许 W/L/R 三类；帧号不越过 frames。
  L1 归属   每笔 [W]（poke 除外）都反解出 ip，且 ip 必在**本带**名册内（未覆盖=0）；
            事件里的 txt/例程名/chan 必须与名册同一行的三段逐字相同；
            chan 由 (base,idx,addr) **在判据里独立重算**再与事件对；
            slot==addr−$E2；addr 必在窗口内。
  L2 值源   逐笔独立复算写入值，**不采信 JS 侧 pred 字段**：
            内存源腿（own／copyAbs／sbcZp）用 [L] **装填时刻**证人复算——
            ★不能用写时刻快照算 own：advL4 带实测 3/2676 笔 own 写的写时刻 $e0 已变
              （消抖回写 `sta $e0,X` 在 X=0/1 落在窗外，本流看不见），快照口径会假失配；
            标量腿里 rmw 型用 pre＋名册立即数复算，imm/fillX 用事件自带现场复算，
            共享尾（四站）用名册入边的变换集合做集合归属（值必须落在那几条 #imm 变换里）；
            每笔非 poke 写都必须有模型（缺口=0）；JS 与本判据两套模型的预测必须逐笔相符。
  L3 槽侧   own 笔必须 slot∈{0,1} 且 kx==slot（`sty $e2,X` 只覆盖 $E2/$E3 两格）；
            计数恒等 [L]@ph$1fd93 == own [W]（装填一站一笔，不多不少）；
            别名腿（基址非 $E2 却落进窗口）站集合与笔数必须等于名册 aliasSites。
  L4 读时刻 判据自己按流重放每个格子的"最近一笔写"，与 [R] 自带的 lastW/lastV/gap 逐项对；
            cur 必须等于重放出的现场值，gap 必须为 0（读到的就是最近一笔，中间没被改）；
            rdNowrite（自开机没写过就被读）单列不判红；
            计数恒等 [R]@ph$1fd96 == own [W]（消抖循环里读一格必写一格）。
  X  跨工具 只用 P5b84 流的 [K] 行（slot==cpu.x、e2==m[$e2+slot]；它的 [W] 行 slot 是
            $042C,x 数组下标，不能当 $E2,x 的 x 用——量具自纠⑧）。两条腿：
            X1 按 (帧,ic) 全局序重放 p85 的 [W]，[K] 快照那一刻的格子现值必须等于 e2；
            X2 p84 [K]@ph$186df 与 p85 [R]@ph$186e1 是相邻两条指令读同一格 ⇒ (帧,槽) 集合
               双向恒等、配对唯一、取值相等（ic 间隔只作 OBS，中断会把它撑大）。

变异钩子（env P85_MUT，逗号分隔；只为证明判据有牙，缺省档一律不启用）
  ★除 droprow 外一律"行在、桶不在"或改字段：删行会让 L0 的序号洞抢走红因。
  droprow 真删一笔 own [W]（验 L0）／dropw own [W] 出桶（验 L3 恒等）／
  dropL 一笔装填证人出桶（验 L2 装填腿）／lvalpoison 改一笔 [L].val／
  chanfix own 的 chan 改成 scalar（验 L1 形态重算）／ipswap 把一笔 own 的 ip 改成名册外站／
  vpoison 改一笔 own 的 v（验 L2 值源＋L4 咬合）／curpoison 改一笔 [R].cur（验 L4）／
  e2poison 改一笔 P5b84 流 [K] 行的 e2（验 X 跨工具腿）／
  dropR 一笔 [R] 出桶（验 L4 恒等）／tailpoison 把一笔共享尾写的 v 改成名册入边变换集合外的值／
  sd0poison 改一笔标量腿的写时刻快照（验"快照 vs 装填"相符腿）
  承重腿开关（登记"摘掉确实会变绿"，缺省档不启用）：nol2／nochan／nol4／nocross
"""
import json,os,sys,re,collections

SRC=os.environ.get("P85_SRC","/tmp/p85")
WS=os.environ.get("P85_WS",os.path.join(os.path.dirname(os.path.abspath(__file__)),".."))
P84SRC=os.environ.get("P85_P84SRC","")
MUT=set((os.environ.get("P85_MUT") or "").split(","))-{""}
_bd=os.environ.get("P85_BANDS")
BANDS=([(n.split(":")[0],int(n.split(":")[1])) for n in _bd.split(",") if n] if _bd
       else [("tape_advL4",11200),("tape_play_l12",13200),("tape_2p",11000)])
WLO,WHI=0xe2,0xe8
SCHEMA="dd2-e2-writes/v2"
CAP="ph$1fd93"          # own 腿的装填站 `lda $e0,X`
RD_SELF="ph$1fd96"      # 消抖循环里同一格的读站 `lda $e2,X`
RD_THETA="ph$186e1"    # θ 装载腿读站 `lda $e2,x`（p84 的 [K] 挂在紧邻的前一条 ph$186df）
fails=[];obs=[]
def chk(cond,msg):
    (obs if cond else fails).append(("PASS " if cond else "FAIL ")+msg)
    return bool(cond)

# ── 判据自己的值源模型（与采集器 SRC 表各写一遍，不许互相 import）──────────────
# ("L",loader)  值＝该装填站最近一次 [L] 带进的值（own 腿取用后作废，逼出"两次写一次装填"）
# ("Lsub",loader,imm)  值＝imm − 装填站带来的值（`lda #imm; sec; sbc $zp`，进位被 sec 钉成 1）
# ("pad",)       值＝$e0,X & ($e0,X ^ $dc,X)
# ("imm",V)/("fillX",)  立即数／写指令执行那一刻的 X
# ("rmwOra",M)   值＝写前值 | M
# ("tail",)      值必须落在名册给出的该尾入边变换集合内
MODEL={0x1fd9c:("L",CAP),0x1dedd:("L","ph$1deda"),0x1df25:("Lsub","ph$1df23",0xef),
       0x1fde8:("pad",),0x1f679:("imm",0),0x1ff95:("imm",6),0x1ffaf:("imm",0xff),
       0x1ffa4:("fillX",),0x1ffa6:("fillX",),0x1ffa8:("fillX",),
       0x1c118:("rmwOra",0x18),0x1cdbe:("rmwOra",0x18),
       0x1fce7:("tail",),0x1f02b:("tail",),0x1d86f:("tail",),0x1effc:("tail",)}
def TR(op,pre,val):
    return {"ora":pre|val,"and":pre&val,"eor":pre^val}[op]
KEYRE=re.compile(r"^(ph\$[0-9a-f]{5}) (.+) @(\S+) \[(\w+)\]$")

def parse_roster(band):
    fp=os.path.join(SRC,"roster_%s.json"%band)
    r=json.load(open(fp,encoding="utf-8"))
    st={}
    for k,v in r["writeRoster"].items():
        m=KEYRE.match(k)
        if not m: raise SystemExit("名册键形态非法："+k)
        st[m.group(1)]={"txt":m.group(2),"own":m.group(3),"chan":m.group(4),"n":v}
    return r,st

def is_poke(e): return e.get("pc")=="poke"
def chan_of(e):
    """独立重算形态：只认写指令自己的「基址＋变址寄存器」，不认地址区间。
       ★分桶一律用这个重算值，不用事件自带的 chan——否则"改 chan"这种注入会连动
         改变 own/alias 的笔数，把 L1 形态腿的红因混进 L3 计数恒等里。"""
    if is_poke(e): return "poke"
    if not e.get("ip"): return "unres"
    base=int(e["base"],16) if e.get("base") else None
    idx=e.get("idx") or ""
    if idx=="IND": return "indirect"
    if base is None: return "unres"
    if idx=="X" and base==WLO: return "own"
    if idx=="" and WLO<=base<=WHI: return "scalar"
    return "alias"

def load(band):
    rows=[json.loads(l) for l in open(os.path.join(SRC,"x_%s.jsonl"%band),encoding="utf-8") if l.strip()]
    meta=rows[0]
    tailsets={}   # ip → 该尾允许的 (pre→v) 变换集合（从名册入边表来）
    return meta,rows,tailsets

TOT=collections.Counter(); per={}
for band,nf in BANDS:
    tag=band
    meta,rows,_=load(band)
    rost,st=parse_roster(band)
    tailset={}
    for ip,info in rost["srcTable"].items():
        if info["kind"]=="aluPath":
            tailset[ip]=set()
            for q in (info["path"] or []):
                if q["op"] in ("ora","and","eor") and q["val"] is not None:
                    tailset[ip].add((q["op"],q["val"]))
    # 桶级缺席注入（行在、桶不在）
    drops=set()
    for key,t in [("dropL","L"),("dropR","R"),("dropw","W")]:
        if key not in MUT: continue
        idx=[i for i,e in enumerate(rows) if e.get("t")==t and not (t=="W" and e.get("chan")!="own")]
        if idx:
            pick=[i for i in idx if rows[i].get("t")=="W"] if t=="W" else idx
            if t=="L": pick=[i for i in idx if rows[i].get("ip")==CAP]
            if t=="R": pick=[i for i in idx if rows[i].get("site")==RD_SELF] or idx
            drops.add(rows[pick[len(pick)//2]]["s"])
    # 字段级注入
    def poison(cond,mut,fn):
        if mut not in MUT: return
        for e in rows:
            if cond(e): fn(e); return
    poison(lambda e:e.get("t")=="W" and e.get("chan")=="own","chanfix",lambda e:e.__setitem__("chan","scalar"))
    poison(lambda e:e.get("t")=="W" and e.get("chan")=="own","ipswap",lambda e:e.__setitem__("ip","ph$fffff"))
    poison(lambda e:e.get("t")=="W" and e.get("chan")=="own","vpoison",lambda e:e.__setitem__("v",(e["v"]^0x01)&0xff))
    poison(lambda e:e.get("t")=="L" and e.get("ip")==CAP,"lvalpoison",lambda e:e.__setitem__("val",(e["val"]^0x01)&0xff))
    poison(lambda e:e.get("t")=="R" and e.get("site")==RD_SELF,"curpoison",lambda e:e.__setitem__("cur",(e["cur"]^0x01)&0xff))
    poison(lambda e:e.get("t")=="W" and e.get("ip")=="ph$1dedd","sd0poison",lambda e:e.__setitem__("sd0",(e["sd0"]^0x01)&0xff))
    def tailfix(e):
        ops=tailset.get(e["ip"],set())
        allow=set(TR(op,e["pre"],v2) for op,v2 in ops)
        bad_v=next((x for x in range(256) if x not in allow),0)
        e["v"]=bad_v
    poison(lambda e:e.get("t")=="W" and e.get("ip") in tailset,"tailpoison",tailfix)
    body=rows[1:]
    if "droprow" in MUT:
        idx=[i for i,e in enumerate(body) if e.get("t")=="W" and e.get("chan")=="own"]
        if idx: del body[idx[len(idx)//2]]
    # ── L0 ──────────────────────────────────────────────────────────────────
    chk(meta.get("t")=="meta" and meta.get("schema")==SCHEMA,"[%s] L0 meta 首行＋schema"%tag)
    chk(meta.get("tape")==band and meta.get("frames")==nf,
        "[%s] L0 meta tape/frames 与带配置对（%s/%s）"%(tag,meta.get("tape"),meta.get("frames")))
    chk(meta.get("win")==[WLO,WHI],"[%s] L0 窗口 $E2..$E8"%tag)
    chk(len(meta.get("readSites") or [])==13,"[%s] L0 读站表 13 站入档"%tag)
    seqs=[e.get("s") for e in body]
    holes=sum(1 for a,b in zip(seqs,seqs[1:]) if b!=a+1)
    chk(holes==0,"[%s] L0 流序号连续（事件 %d 条，洞 %d）"%(tag,len(seqs),holes))
    btypes=set(e.get("t") for e in body)-{"W","L","R"}
    chk(not btypes,"[%s] L0 事件类型只有 W/L/R（杂类 %s）"%(tag,sorted(btypes)))
    fmax=max([e.get("f",0) for e in body] or [0])
    chk(fmax<nf,"[%s] L0 帧号不越界（max f=%d < %d）"%(tag,fmax,nf))
    # ── L1 归属 ─────────────────────────────────────────────────────────────
    W=[e for e in body if e.get("t")=="W" and e.get("s") not in drops]
    Ls=[e for e in body if e.get("t")=="L" and e.get("s") not in drops]
    Rs=[e for e in body if e.get("t")=="R" and e.get("s") not in drops]
    nopoke=[e for e in W if not is_poke(e)]
    unres=[e for e in nopoke if not e.get("ip")]
    unowned=[e for e in nopoke if e.get("ip") and e["ip"] not in st]
    badrow=[e for e in nopoke if e.get("ip") in st and
            (e.get("txt")!=st[e["ip"]]["txt"] or (e.get("ownR") or None)!=(st[e["ip"]]["own"] or None))]
    badchan=[e for e in nopoke if e.get("ip") in st and e.get("chan")!=st[e["ip"]]["chan"]]
    mism=[e for e in W if ("nochan" not in MUT) and chan_of(e)!=e.get("chan")]
    slotbad=[e for e in W if not is_poke(e) and (e["addr"]-WLO)!=e.get("slot")]
    outwin=[e for e in W if not (WLO<=e["addr"]<=WHI)]
    chk(len(unres)==0,"[%s] L1 反解未决=0（[W] %d 笔）"%(tag,len(W)))
    chk(len(unowned)==0,"[%s] L1 名册未覆盖写手=0（本站写手 %d 站）"%(tag,len(set(e["ip"] for e in nopoke if e.get("ip")))))
    chk(len(badrow)==0,"[%s] L1 事件 txt/例程名 == 名册同行（不符 %d）"%(tag,len(badrow)))
    if "nochan" not in MUT:
        chk(len(badchan)==0,"[%s] L1 事件 chan == 名册同行（不符 %d）"%(tag,len(badchan)))
    else: obs.append("[OBS] [%s] L1 chan 归属腿已摘（nochan）：名册不符 %d／重算不符 %d 不判"%(tag,len(badchan),len(mism)))
    if "nochan" not in MUT:
        chk(len(mism)==0,"[%s] L1 形态独立重算==事件 chan（不符 %d）"%(tag,len(mism)))
    else: obs.append("[OBS] [%s] L1 形态重算腿已摘（nochan）：不符 %d 笔不判"%(tag,len(mism)))
    chk(len(slotbad)==0,"[%s] L1 slot==addr−$E2（不符 %d）"%(tag,len(slotbad)))
    chk(len(outwin)==0,"[%s] L1 写地址全在窗口内（越界 %d）"%(tag,len(outwin)))
    # ── L2 值源独立复算 ─────────────────────────────────────────────────────
    pendL={}; pendOwn={}
    npred=0; bad=[]; gaps=[]; pmis=[]; snapbad=[]; tailhit=collections.Counter()
    for e in body:
        if e.get("s") in drops: continue
        t=e.get("t")
        if t=="L":
            if e["ip"]==CAP: pendOwn[e["kx"]]=e["val"]
            else: pendL[e["ip"]]=e["val"]
            continue
        if t!="W" or is_poke(e) or not e.get("ip"): continue
        key=int(e["ip"].replace("ph$",""),16) if e["ip"].startswith("ph$") else None
        md=MODEL.get(key)
        if md is None: gaps.append(e); continue
        npred+=1; p=None
        if md[0]=="L":
            if e["ip"]=="ph$1fd9c":
                p=pendOwn.get(e.get("kx"))
                pendOwn.pop(e.get("kx"),None)      # 一次装填只够一次写：两次写一次装填必须露红
            else: p=pendL.get(md[1])
        elif md[0]=="Lsub":
            q=pendL.get(md[1]); p=None if q is None else (md[2]-q)&0xff
            if q is not None and e.get("s2a")!=q: snapbad.append(e)
        elif md[0]=="pad": p=e["se0x"]&(e["se0x"]^e["sdcx"])
        elif md[0]=="imm": p=md[1]
        elif md[0]=="fillX": p=e["x"]
        elif md[0]=="rmwOra": p=(e["pre"]|md[1])&0xff
        elif md[0]=="tail":
            ops=tailset.get(e["ip"],set())
            ok=any(TR(op,e["pre"],v2)==e["v"] for op,v2 in ops)
            tailhit[(e["ip"],ok)]+=1
            if not ok: bad.append(("尾外变换",e))
            continue        # 共享尾没有单值预测，不进 pred 互校腿
        if p is None: bad.append(("无证人",e)); continue
        if p!=e["v"]: bad.append(("值不符",e))
        ep=e.get("pred")
        if ep is not None and md[0]!="tail" and (ep&0xff)!=p: pmis.append(e)
        if md[0]=="L" and e["ip"]=="ph$1dedd" and e.get("sd0")!=p: snapbad.append(e)
    if "nol2" not in MUT:
        chk(len(gaps)==0,"[%s] L2 每笔非 poke 写都有值源模型（缺口 %d／可算 %d）"%(tag,len(gaps),npred))
        chk(sum(1 for k,_ in bad if k=="无证人")==0,
            "[%s] L2 内存源腿每笔都有装填时刻证人（缺席 %d）"%(tag,sum(1 for k,_ in bad if k=="无证人")))
        chk(sum(1 for k,_ in bad if k=="值不符")==0,
            "[%s] L2 值源独立复算 值不符=0（复算 %d 笔，无证人 %d 笔）"%(tag,npred,sum(1 for k,_ in bad if k=="无证人")))
        chk(sum(1 for k,_ in bad if k=="尾外变换")==0,
            "[%s] L2 共享尾写值必落在名册入边的变换集合内（越界 %d）"%(tag,sum(1 for k,_ in bad if k=="尾外变换")))
    else: obs.append("[OBS] [%s] L2 值源腿已摘（nol2）：值不符 %d／无证人 %d 不判"%(tag,
            sum(1 for k,_ in bad if k=="值不符"),sum(1 for k,_ in bad if k=="无证人")))
    chk(len(pmis)==0,"[%s] L2 两套模型（采集器 SRC／判据复算）预测逐笔相符（不符 %d）"%(tag,len(pmis)))
    if "nol2" not in MUT:
        chk(len(snapbad)==0,"[%s] L2 标量腿写时刻快照==装填证人（不符 %d）"%(tag,len(snapbad)))
    # ── L3 槽侧 ─────────────────────────────────────────────────────────────
    own=[e for e in W if chan_of(e)=="own"]
    ownbad=[e for e in own if e.get("slot") not in (0,1) or e.get("kx")!=e.get("slot")]
    ncap=sum(1 for e in Ls if e["ip"]==CAP)
    chk(len(ownbad)==0,"[%s] L3 own 笔 slot∈{0,1} 且 kx==slot（不符 %d／own %d）"%(tag,len(ownbad),len(own)))
    chk(ncap==len(own),"[%s] L3 恒等 [L]@%s(%d) == own [W](%d)"%(tag,CAP,ncap,len(own)))
    alSite=collections.Counter((e["ip"],e.get("ownR")) for e in W if chan_of(e)=="alias")
    want={k.split(" ")[0]:v for k,v in rost["aliasSites"].items()}
    got=collections.Counter()
    for (ip,nm),v in alSite.items(): got[ip]+=v
    chk(dict(got)=={k:v for k,v in want.items()},"[%s] L3 别名腿站＋笔数==名册（流 %s／名册 %s）"%(tag,dict(got),want))
    aliasbad=[e for e in W if chan_of(e)=="alias" and e.get("idx")==""]
    chk(not aliasbad,"[%s] L3 别名腿都是变址写（不符 %d）"%(tag,len(aliasbad)))
    # ── L4 读时刻咬合 ───────────────────────────────────────────────────────
    last={}; cnt={}; nowrite=0; fieldbad=[]; valbad=[]; gapbad=[]
    for e in body:
        if e.get("s") in drops: continue
        if e.get("t")=="W":
            c=e["addr"]; cnt[c]=cnt.get(c,0)+1; last[c]=e
        elif e.get("t")=="R":
            c=e["cell"]; lw=last.get(c)
            if lw is None:
                nowrite+=1
                if e.get("lastW"): fieldbad.append(e)   # 事件说有写手，判据重放说没有
                continue
            if e.get("lastW")!=lw["ip"] or e.get("lastV")!=lw["v"]: fieldbad.append(e)
            if e.get("gap")!=cnt[c]-lw["wseq"]: gapbad.append(e)   # wseq 是 1 基序号 ⇒ 差值＝lw 之后又写了几笔
            if e.get("cur")!=lw["v"]: valbad.append(e)
    nself=sum(1 for e in Rs if e.get("site")==RD_SELF)
    if "nol4" not in MUT:
        chk(not fieldbad,"[%s] L4 [R].lastW/lastV == 判据重放的最近一笔（不符 %d／[R] %d）"%(tag,len(fieldbad),len(Rs)))
        chk(not valbad,"[%s] L4 [R].cur == 重放现场值（不符 %d）"%(tag,len(valbad)))

        chk(not gapbad,"[%s] L4 gap== 重算的读前已改写笔数（不符 %d）"%(tag,len(gapbad)))
        chk(not [e for e in Rs if last.get(e["cell"]) is not None and e.get("gap")!=0],
            "[%s] L4 有写手的读全部 gap==0（读到的就是最近一笔）"%(tag))
    else: obs.append("[OBS] [%s] L4 读时刻腿已摘（nol4）：不符 %d/%d 不判"%(tag,len(valbad),len(Rs)))
    chk(nself==len(own),"[%s] L4 恒等 [R]@%s(%d) == own [W](%d)"%(tag,RD_SELF,nself,len(own)))
    obs.append("[OBS] [%s] L4 无写手可读 %d 笔（单列，不判红）；读站实际执行 %d/%d 站"%(
        tag,nowrite,len(set(e["site"] for e in Rs)),len(meta["readSites"])))
    TOT["W"]+=len(W); TOT["own"]+=len(own); TOT["R"]+=len(Rs); TOT["L"]+=len(Ls)
    per[band]={"W":len(W),"own":len(own),"R":len(Rs),"L":len(Ls),"nowrite":nowrite,
               "rdSites":len(set(e["site"] for e in Rs)),"rosterSt":len(st),
               "tail":{"+".join(str(x) for x in k):v for k,v in sorted(tailhit.items(),key=lambda z:str(z[0]))}}
    # ── X 跨工具 ────────────────────────────────────────────────────────────
    # ★只取 p84 的 [K] 行：那行 slot==cpu.x、e2==m[$e2+slot]，同一个格子同一个 x。
    #   p84 的 [W] 行 slot 是 $042C,x 的数组下标（addr−YLO），e2 是 m[$e2+cpu.x]，
    #   在 ph$1fd7b（sta ($4),Y）／ph$1ee59（sta $0432）一类的站上两者根本不相等 ⇒
    #   拿 [W].slot 当 $E2,x 的 x 用会造出一批假失配（量具自纠⑧）。
    #   p84 流里带 e2 的只有 K／W 两类，W 整类不进本腿。
    if P84SRC:
        fp=os.path.join(P84SRC,"ylet_%s.jsonl"%band)
        if not os.path.exists(fp):
            obs.append("[OBS] [%s] X 跨工具档缺席：%s"%(tag,fp)); continue
        r84=[json.loads(l) for l in open(fp,encoding="utf-8") if l.strip()]
        k84=[r for r in r84 if r.get("t")=="K" and "slot" in r and "e2" in r]
        dropW=sum(1 for r in r84 if "e2" in r)-len(k84)
        if "e2poison" in MUT:
            for r in k84:
                r["e2"]=(r["e2"]^0x01)&0xff; break
        rows5=[json.loads(l) for l in open(os.path.join(SRC,"x_%s.jsonl"%band),encoding="utf-8") if l.strip()][1:]
        # X1 重放：两套工具都用 cpu.onEnd 计 ic ⇒ 按 (帧,ic) 全局序推进 p85 的 [W]，
        #         取 p84 [K] 快照那一刻该格的现值。
        cur={}; it=iter(rows5); nx=next(it,None)
        mism=[]; used=0; unseen=0
        for r in k84:
            key=(r["f"],r["ic"])
            while nx is not None and (nx.get("f",0),nx.get("ic",0))<key:
                if nx.get("t")=="W": cur[nx["addr"]]=nx["v"]
                nx=next(it,None)
            c=WLO+(r["slot"]&0xff)
            if c in cur:
                used+=1
                if cur[c]!=r["e2"]: mism.append(("X1",r["f"],r["slot"],hex(cur[c]),hex(r["e2"])))
            else: unseen+=1
        # X2 邻指令对拍：p84 的 [K] 挂在 ph$186df（ldx $3b），p85 的 [R] 挂在紧邻的下一条
        #         ph$186e1（lda $e2,x）——同一次装载、同一个格子，两套挂点必须说同一句话。
        byk=collections.defaultdict(list); byr=collections.defaultdict(list)
        for r in k84: byk[(r["f"],r["slot"])].append(r)
        for r in Rs:
            if r["site"]==RD_THETA: byr[(r["f"],r["slot"])].append(r)
        setbad=len(set(byk)^set(byr))
        dup=sum(1 for v in list(byk.values())+list(byr.values()) if len(v)>1)
        eq=[]; gaps=collections.Counter()
        for k in sorted(set(byk)&set(byr)):
            if len(byk[k])!=1 or len(byr[k])!=1: continue
            eq.append(byr[k][0]["cur"]==byk[k][0]["e2"])
            gaps[byr[k][0]["ic"]-byk[k][0]["ic"]]+=1
        if "nocross" not in MUT:
            chk(not mism,"[%s] X 跨工具证人 X1：p84 的 e2 == p85 重放现值（比对 %d 笔，不符 %d）"%(tag,used,len(mism)))
            chk(used>0,"[%s] X 跨工具证人 X1 比对笔数>0（%d）"%(tag,used))
            chk(not setbad,"[%s] X 跨工具证人 X2：p84 [K] 与 p85 [R]@%s 的 (帧,槽) 集合双向恒等（不对称 %d）"%(tag,RD_THETA,setbad))
            chk(not dup,"[%s] X 跨工具证人 X2 配对唯一（同 (帧,槽) 出现多笔 %d）"%(tag,dup))
            chk(bool(eq) and all(eq),"[%s] X 跨工具证人 X2：邻指令同格取值相等（比对 %d 笔，不符 %d）"%(tag,len(eq),eq.count(False)))
        else:
            obs.append("[OBS] [%s] X 跨工具腿已摘（nocross）：X1 不符 %d/%d、X2 不对称 %d／取值不符 %d 不判"%(
                tag,len(mism),used,setbad,eq.count(False)))
        obs.append("[OBS] [%s] X 比对 X1 %d 笔（该格未被 p85 写过 %d）／X2 %d 对；p84 带 e2 被剔除的行 %d（全是 W）"%(
            tag,used,unseen,len(eq),dropW))
        obs.append("[OBS] [%s] X2 两挂点 ic 间隔分布 %s（间隔>1＝两条指令之间被 NMI/IRQ 隔开）"%(
            tag,sorted(gaps.items(),key=lambda z:-z[1])[:4]))
        if mism: obs.append("[OBS] [%s] X1 前 5 例：%s"%(tag,mism[:5]))
print("── 汇总 ──")
print("三带合计 "+json.dumps(TOT,sort_keys=True))
for b,d in per.items(): print("  %s %s"%(b,json.dumps(d,sort_keys=True)))
for line in obs: print(line)
for line in fails: print(line)
print("[结论] FAIL=%d"%len(fails))
sys.exit(1 if fails else 0)
