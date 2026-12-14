#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b84 独立判据：装载腿 `$042C,x` 的写手归属＋值来源＋门语义＋装载闭合。

输入
  <src>/ylet_<band>.jsonl    tools/p84_ylet_writes.js 产的事件流
                             （[W] 窗口总线写／[R] ph$181ba 读时刻／[C] 三处 JSR $81b7／
                               [E] 例程入口／[D] STA $030F,x 落地／[G] 两处门读／
                               [N] 门后路径／[K] 装载站入口／[S] 第二张表腿／
                               [B] 帧边界切段证人／[I] 中断序列／[meta]）
  evidence/p84_roster.json   tools/p84_roster.js 产的 ph→交付层 idiom 例程名册（名字唯一出处）
  <p83src>/aw_<band>.jsonl   （可选）P5b83 的角度数组写事件流＝跨工具独立证人

带隔离：三带各自从 s=0 起编号；名册跨带共用（站集合是静态事实），计数一律逐带重建。

六层证人（每层都是"能证伪的命题"，不是统计描述）
  L0 通道   meta 行必在首、schema/frames 对；全流 s 连续无洞；三张表字节入档可复算。
  L1 归属   每笔 [W] 反解出 ip；ip 必在名册内（UNOWNED=0）；名只从名册取；
            own/alias/scalar/indirect 由 (base,idx) **重算**并与事件 chan 逐项对——
            ★本批首版把 `sta $042c,X`（绝对变址）误归 scalar，就是被这层抓的。
  L2 值源   逐笔用 meta 的表字节＋事件自带的源字节现场（e2/e0/a/pre）独立复算写入值，
            **不采信 JS 侧 pred 字段**；不符数必须为 0。
  L3 门语义 每个 [G]：y==最近写入值 且 gap==0（读时刻咬合）；taken 由 [N] 路径推得；
            C→R 咬合：门控站（ph$1816f／ph$18180）带进来的每笔读 y≠0，无门站 ph$18283 例外（只 OBS）
            （★编译态 cpu.pc 在分支后不更新，直接读 pc 会得到恒 false 的假证人）；
            违例＝taken 与 (y==0?beq:bne) 语义不符的笔数，必须为 0；
            跨通道恒等：G@18179 的 taken 数 == [C] 在 ph$18180 的调用数，
                        G@18169 的 fall 数 == [C] 在 ph$1816f 的调用数，
                        G@site 数 == 两个路径到站数之和。
  L4 闭合   每个 [R]：y==现场==最近写入 且 gap==0 且 romv==tbl81EC[y]；
            每个 [D]（STA $030F,x 之后读回）：与同帧同槽的 [R] 一一配对且落格值==tbl81EC[y]；
            计数恒等 R==E==D 且 ΣC==R。
  L5 发起   每个 [K] 的发起站必在名册内；[K] 笔数 == own [W] 笔数（入一站必写一次）。
  X  跨工具 ph$181bd 的 [W] 笔数（P5b83 流，另一套采集器）== 本批 [D] 笔数，逐带相等。

变异钩子（env P84_MUT，逗号分隔；只为证明判据有牙，缺省档一律不启用）
  ★注入方式分两种（P5b84 电池首版的教训：删行会让 L0 的序号洞抢走红因）：
     删行只有一种＝droprow（验 L0）；其余一律「行在、桶不在」。
  判据侧：droprow 真删一行（验序号连续）／dropw 让一笔 own [W] 缺席／dropD 一笔 [D] 缺席／
          dropG 一笔 [G] 缺席／dropN 一笔路径缺席／
          tblpoison 改 meta 的 $8705 表字节／tbl81ecpoison 改 $81EC 表字节／
          chanfix 把 own 的 chan 改回首版错标／p83drop 跨工具证人少一笔／
          dropB 一条帧边界切段证人缺席／dropS 一笔第二张表腿缺席（该腿只作 OBS，预期只动统计数）／
          cyzero 模拟门失效（把一笔门控站带进来的 R 改成 y=0）
  承重腿开关（只为登记「这条判据摘掉后确实会变绿」，缺省档一律不启用）：
          nol2／nochan／nox／noident（摘配对身份）／nob（摘边界证人）／nopredcmp（摘两套模型相符）／nogate（摘门控站腿）
  采集侧（由 evidence/p84_battery.py 翻译成 node 的 --mv-* 开关）：
          scan1／nounk／yoff／swapoff／rmwoff／dropstation／calleroff／readgap／
          gateflip／pathflip／rseqoff（[D].rseq 错指）／dropb（不发射边界证人）／selftest(THROW)
"""
import json,os,sys,collections

SRC=os.environ.get("P84_SRC","/tmp/p84")
WS=os.environ.get("P84_WS",os.path.join(os.path.dirname(os.path.abspath(__file__)),".."))
ROSTER=os.environ.get("P84_ROSTER",os.path.join(WS,"evidence","p84_roster.json"))
P83SRC=os.environ.get("P84_P83SRC","")
MUT=set((os.environ.get("P84_MUT") or "").split(","))-{""}
_bd=os.environ.get("P84_BANDS")
BANDS=([(n.split(":")[0],int(n.split(":")[1])) for n in _bd.split(",") if n] if _bd
       else [("tape_advL4",11200),("tape_play_l12",13200),("tape_2p",11000)])
WLO,WHI=0x042c,0x0432
ST_ANG={0x18169:"beq",0x18179:"bne"}
fails=[];obs=[]
def chk(cond,msg):
    (obs if cond else fails).append(("PASS " if cond else "FAIL ")+msg)
    return bool(cond)

def load(band):
    """读一带的事件流，返回 (meta, 全量行, 桶级缺席序号集)。

    两种注入方式，分别验两条不同的判据，不能混：
      droprow  真的从行里删一行 ⇒ 只用于验 L0「流序号连续」（洞必须被抓）
      dropw/dropD/dropG/dropN/dropS/dropB
               行还在（序号仍连续），只是不进 by 桶 ⇒ 用于验各自那条腿；
               若也用删行注入，L0 的洞会抢先把红因盖掉（P5b84 电池首版实测：
               dropN 的红因是「L0 流序号连续」而不是那条门后路径腿）。"""
    fp=os.path.join(SRC,"ylet_%s.jsonl"%band)
    rows=[json.loads(l) for l in open(fp,encoding="utf-8") if l.strip()]
    meta=rows[0]
    if "droprow" in MUT:
        idx=[i for i,e in enumerate(rows) if e.get("t")=="W" and e.get("chan")=="own"]
        if idx: del rows[idx[len(idx)//2]]
    if "tblpoison" in MUT: meta["tbl8705"][4]^=0xff
    if "tbl81ecpoison" in MUT: meta["tbl81ec"][3]^=0xff
    if "cyzero" in MUT:
        # 模拟「门失效」：把第一笔由门控站（ph$1816f／ph$18180）带进来的 R 改成 y=0。
        # 现实里门失效 ⇒ 例程会带着 $042C,x=0 进去 ⇒ 读表读到 tbl81EC[0]，故 romv 一并改。
        GATED={"ph$1816f","ph$18180"}; pend={}; done=False
        for e in rows:
            if e.get("t")=="C": pend[e["slot"]]=e.get("site")
            elif e.get("t")=="R" and not done and pend.get(e["slot"]) in GATED and e.get("y"):
                e["y"]=0; e["romv"]=meta["tbl81ec"][0]; done=True
    drops=set()
    for key,(t,chan) in [("dropw",("W","own")),("dropD",("D",None)),("dropG",("G",None)),
                         ("dropN",("N",None)),("dropS",("S",None)),("dropB",("B",None))]:
        if key not in MUT: continue
        idx=[i for i,e in enumerate(rows) if e.get("t")==t and (chan is None or e.get("chan")==chan)]
        if idx: drops.add(rows[idx[len(idx)//2]]["s"])
    return meta,rows,drops

roster=json.load(open(ROSTER,encoding="utf-8"))
NAME={s["ip"]:s["routine"] for s in roster["stations"]}
chk(roster["counts"]["unowned"]==0,"名册未归属=0（名册 %d 站）"%roster["counts"]["stations"])

TOT=collections.Counter(); per={}
for band,nf in BANDS:
    meta,rows,drops=load(band)
    tag=band
    by=collections.defaultdict(list)
    for e in rows[1:]:
        if e.get("s") in drops: continue     # 桶级缺席（见 load() 说明）
        by[e["t"]].append(e)
    W,R,C,G,D,K,S,N,E=(by["W"],by["R"],by["C"],by["G"],by["D"],by["K"],by["S"],by["N"],by["E"])
    I=by["I"]
    # ── L0 ──────────────────────────────────────────────────────────────────
    chk(meta.get("t")=="meta" and meta.get("schema")=="dd2-ylet-writes/v3","[%s] L0 meta 首行＋schema"%tag)
    chk(meta.get("tape")==band and meta.get("frames")==nf,"[%s] L0 tape/frames 对（%s/%s）"%(tag,meta.get("tape"),meta.get("frames")))
    chk(len(meta["tbl8705"])==16 and len(meta["tbl81ec"])==16,"[%s] L0 三张表字节入档"%tag)
    seqs=[e.get("s") for e in rows[1:]]
    holes=sum(1 for a,b in zip(seqs,seqs[1:]) if b!=a+1)
    chk(holes==0,"[%s] L0 流序号连续（事件 %d 条，洞 %d）"%(tag,len(seqs),holes))
    # ── L1 归属＋形态重算 ────────────────────────────────────────────────────
    unres=[e for e in W if not e.get("ip")]
    unowned=[e for e in W if e.get("ip") and e["ip"] not in NAME]
    rows_seq=rows[1:]
    badname=[e for e in W if e.get("ip") in NAME and NAME[e["ip"]] and e.get("ownR")!=NAME[e["ip"]]]
    def fam_of(e):
        base=int(e["base"],16) if e.get("base") else None
        if e.get("idx")=="IND" or base is None: return "indirect"
        if e["idx"]=="X" and base==WLO: return "own"
        if e["idx"]=="" and WLO<=base<=WHI: return "scalar"
        return "alias"
    chanfix=lambda e:("scalar" if (e.get("chan")=="own" and "chanfix" in MUT) else e.get("chan"))
    misfam=[e for e in W if chanfix(e)!=fam_of(e)]
    slotbad=[e for e in W if e.get("chan")=="own" and (e["addr"]-WLO)!=e["slot"]]
    chk(len(unres)==0,"[%s] L1 反解未决=0（[W] %d 笔）"%(tag,len(W)))
    chk(len(unowned)==0,"[%s] L1 名册未覆盖写手=0（站 %d 个）"%(tag,len(set(e["ip"] for e in W))))
    chk(len(badname)==0,"[%s] L1 事件名==名册名（不符 %d）"%(tag,len(badname)))
    if "nochan" not in MUT:
        chk(len(misfam)==0,"[%s] L1 形态重算==事件 chan（不符 %d）"%(tag,len(misfam)))
    else: obs.append("[OBS] [%s] L1 形态重算腿已摘（nochan）：不符 %d 笔不判"%(tag,len(misfam)))
    chk(len(slotbad)==0,"[%s] L1 own 笔 addr−$042C==slot（不符 %d）"%(tag,len(slotbad)))
    # ── L2 值源独立复算 ──────────────────────────────────────────────────────
    t8705=meta["tbl8705"]; t81ec=meta["tbl81ec"]
    MODEL={0x186e9:"romYmask",0x186f9:"swapC0",0x18701:"andC0",0x184b3:"imm",
           0x1ee59:"immY",0x1820c:"rmwDec",0x18232:"rmwDec",0x18427:"rmwDec",
           0x08a97:"rmwDec",0x1fd7b:"fillA"}
    def pred_of(e):
        ip=e.get("ip") or ""
        k=MODEL.get(int(ip.replace("ph$",""),16)) if ip else None
        if not k: return None
        if k=="romYmask": return t8705[e["e2"]&0x0f]
        if k=="swapC0": return (((e["e0"]&0x40) and 0x80) or 0)|(((e["e0"]&0x80) and 0x40) or 0)
        if k=="andC0": return e["e0"]&0xc0
        if k=="imm": return 5
        if k=="immY": return 4
        if k=="rmwDec": return e["pre"] if e["v"]==e["pre"] else (e["pre"]-1)&0xff
        if k=="fillA": return e["a"]
        return None
    npred=0; bad=[]; pmis=[]
    for e in W:
        if e.get("chan")=="poke": continue
        p=pred_of(e)
        if p is None: continue
        npred+=1
        if p!=e["v"]: bad.append(e)
        # 两套独立实现（JS 的 SRC 表模型 vs 本文件的 MODEL 复算）必须给同一个预测值；
        # 这条不是「采信 JS pred」，而是「同一模型的两次实现不许悄悄分叉」。
        ep=e.get("pred")
        if ep is not None and (ep&0xff)!=p: pmis.append(e)
    if "nol2" not in MUT:
        chk(len(bad)==0,"[%s] L2 值源独立复算 不符=0（可算 %d/%d 笔）"%(tag,npred,len(W)))
        chk(npred==len([e for e in W if e.get("chan")!="poke"]),"[%s] L2 每笔非 poke 写都有来源模型（缺口 %d）"%(tag,len(W)-len([e for e in W if e.get("chan")=="poke"])-npred))
    else: obs.append("[OBS] [%s] L2 值源腿已摘（nol2）：可算 %d 笔／不符 %d 笔不判"%(tag,npred,len(bad)))
    if "nopredcmp" not in MUT:
        chk(len(pmis)==0,"[%s] L2 两套来源模型（JS SRC 表／判据复算）预测相符（不符 %d/%d）"%(tag,len(pmis),npred))
    else: obs.append("[OBS] [%s] L2 两套模型相符腿已摘（nopredcmp）：不符 %d 笔不判"%(tag,len(pmis)))
    # ── L3 门语义 ────────────────────────────────────────────────────────────
    import bisect
    nbuck=collections.defaultdict(list)
    for x in sorted(N,key=lambda x:x["s"]): nbuck[(x["gate"],x["slot"],x["f"])].append(x)
    nkey={k:[x["s"] for x in v] for k,v in nbuck.items()}
    def taken_of(g):
        gate=g["site"][3:]
        want=["t"+gate[-3:],"f"+gate[-3:]]
        k=(gate,g["slot"],g["f"]); arr=nbuck.get(k,[]); ks=nkey.get(k,[])
        i=bisect.bisect_right(ks,g["s"])
        if i>=len(arr): return "none",0
        first=arr[i]
        if first["tag"] not in want: return "other",0
        if i+1<len(arr) and arr[i+1]["s"]<g["s"]+3 and arr[i+1]["tag"] in want: return "ambig",0
        return ("taken" if first["tag"]==want[0] else "fall"), (1 if first["flip"] else 0)
    l3_gap=[e for e in G if e["gap"]!=0]
    l3_val=[e for e in G if e["y"]!=e["lwV"]]
    viol=[]; tk=collections.Counter(); ambig=0; flipseen=0
    for g in G:
        t,flip=taken_of(g); tk[(g["site"],t)]+=1; flipseen+=flip
        if t=="ambig": ambig+=1
        exp="taken" if ((g["y"]==0) if ST_ANG[int(g["site"][3:],16)]=="beq" else (g["y"]!=0)) else "fall"
        if t!=exp: viol.append(g)
    chk(len(l3_gap)==0 and len(l3_val)==0,"[%s] L3 门读时刻咬合 gap==0 且 y==最近写入（违例 %d/%d）"%(tag,len(l3_gap),len(l3_val)))
    chk(ambig==0,"[%s] L3 门后路径无歧义（歧义 %d）"%(tag,ambig))
    chk(len(viol)==0,"[%s] L3 门语义违例=0（[G] %d 次；taken/fall %s）"%(tag,len(G),dict(((a+"="+b),c) for (a,b),c in tk.items())))
    c_by=collections.Counter(e["site"] for e in C)
    n_by=collections.Counter(e["tag"] for e in N)
    firstpath=collections.Counter()
    for g in G:
        t,_=taken_of(g); firstpath[(g["site"],t)]+=1
    idn=[("G@18179.taken==C@ph$18180",firstpath[("ph$18179","taken")],c_by.get("ph$18180",0)),
         ("G@18169.fall==C@ph$1816f",firstpath[("ph$18169","fall")],c_by.get("ph$1816f",0)),
         ("G@18179.fall==N@f179",firstpath[("ph$18179","fall")],n_by.get("f179",0))]
    for nm,a,b in idn: chk(a==b,"[%s] L3 恒等 %s（%d vs %d）"%(tag,nm,a,b))
    none_or_other=sum(v for (st,t),v in firstpath.items() if t in ("none","other","ambig"))
    chk(none_or_other==0,"[%s] L3 每个门读都有唯一门后路径（无路径/歧义/异路 %d）"%(tag,none_or_other))
    obs.append("[OBS] [%s] L3 门后到站总数 N=%s（t169 也是 ph$1816f 那条 JSR 的落点，到站数不是路径数，不作恒等）"%(tag,dict(n_by)))
    # C→R 咬合：每个 [C] 之后同槽第一笔 [R] 的 y 必须与该站的门语义一致。
    # 门（$042C,x 非零）只写在 ph$18169/ph$18179 两处分支上，只约束 ph$1816f／ph$18180 两个站；
    # 第三站 ph$18283（typepos_jsr_stub_8283）无门，带内确实出现 y==0 直写 $030F,x=0。
    GATED={"ph$1816f","ph$18180"}
    pend={}; cr_orphan=[]; cr_gated0=[]; cr_free0=collections.Counter(); cr_site=collections.Counter()
    for e in sorted(C+R,key=lambda x:x["s"]):
        if e["t"]=="C":
            pend[e["slot"]]=e["site"]; cr_site[e["site"]]+=1
        else:
            st=pend.pop(e["slot"],None)
            if st is None: cr_orphan.append(e)
            elif st in GATED and e["y"]==0: cr_gated0.append(e)
            elif st not in GATED and e["y"]==0: cr_free0[st]+=1
    chk(len(cr_orphan)==0,"[%s] L3 每笔 [R] 都有前置 [C]（孤儿读 %d）"%(tag,len(cr_orphan)))
    if "nogate" not in MUT:
        chk(len(cr_gated0)==0,"[%s] L3 门控站（ph$1816f／ph$18180）带内零笔 y==0（违例 %d/%d）"
            %(tag,len(cr_gated0),sum(cr_site[k] for k in GATED)))
    else: obs.append("[OBS] [%s] L3 门控站腿已摘（nogate）：违例 %d 笔不判"%(tag,len(cr_gated0)))
    obs.append("[OBS] [%s] L3 无门站 ph$18283 的 y==0 直写 %s 笔（该站不经 $042C,x 门；门只管两站，不管三站）"
               %(tag,dict(cr_free0)))
    # ── L4 装载闭合 ──────────────────────────────────────────────────────────
    r_bad=[e for e in R if not(e["y"]==e["cur"] and e["y"]==e["lwV"] and e["gap"]==0)]
    r_tbl=[e for e in R if e["romv"]!=t81ec[e["y"]]]
    import bisect
    iseq=sorted(x["s"] for x in by["I"]) if "I" in by else []
    openR={}; pairs=[]; d_orphan=[]
    for e in sorted(R+D,key=lambda x:x["s"]):
        if e["t"]=="R": openR[e["slot"]]=e
        elif e["t"]=="D":
            r=openR.pop(e["slot"],None)
            if r is None: d_orphan.append(e)
            else: pairs.append((r,e))
    bs=by["B"][:]
    bseq=sorted(b["s"] for b in bs)
    bopen={b["s"]:set(x["slot"] for x in b["open"]) for b in bs}
    ident=[(r,d) for r,d in pairs if r["s"]!=d.get("rseq")]
    d_bad=[]; d_cross=0; d_cross_noB=0; d_cross_preI=0
    for r,d in pairs:
        if r["romv"]!=d["v"] or d["v"]!=t81ec[r["y"]]: d_bad.append((d,"落格值≠查表值"))
        if r["f"]!=d["f"]:
            d_cross+=1
            has=any(r["s"]<bs_<d["s"] and r["slot"] in bopen[bs_]
                    for bs_ in bseq[bisect.bisect_left(bseq,r["s"]):bisect.bisect_right(bseq,d["s"])])
            if not has: d_cross_noB+=1
            if bisect.bisect_right(iseq,d["s"])-bisect.bisect_right(iseq,r["s"])>0: d_cross_preI+=1
    if d_orphan: d_bad.extend((d,"无未配对的 [R]") for d in d_orphan)
    chk(len(r_bad)==0,"[%s] L4 读时刻 y==现场==最近写入 且 gap==0（违例 %d/%d）"%(tag,len(r_bad),len(R)))
    chk(len(r_tbl)==0,"[%s] L4 独立复算 romv==tbl81EC[y]（不符 %d）"%(tag,len(r_tbl)))
    chk(len(d_bad)==0,"[%s] L4 落地腿配对且落格值==查表值（坏 %d/%d；跨帧配对 %d）"%(tag,len(d_bad),len(D),d_cross))
    if "noident" not in MUT:
        chk(len(ident)==0,"[%s] L4 配对身份 [D].rseq==[R].s（不符 %d/%d）"%(tag,len(ident),len(pairs)))
    else: obs.append("[OBS] [%s] L4 配对身份腿已摘（noident）：不符 %d 笔不判"%(tag,len(ident)))
    if "nob" not in MUT:
        chk(d_cross_noB==0,"[%s] L4 跨帧配对必有帧边界切段证人 [B]（缺证人 %d/%d）"%(tag,d_cross_noB,d_cross))
    else: obs.append("[OBS] [%s] L4 边界证人腿已摘（nob）：缺证人 %d 笔不判"%(tag,d_cross_noB))
    obs.append("[OBS] [%s] L4 跨帧配对 %d 例，其中中断入口早于落地的 %d 例（[B] %d 条／[I] %d 条）"
               %(tag,d_cross,d_cross_preI,len(bs),len(I)))
    chk(len(R)==len(E)==len(D),"[%s] L4 计数恒等 R==E==D（%d/%d/%d）"%(tag,len(R),len(E),len(D)))
    chk(sum(c_by.values())==len(R),"[%s] L4 ΣC==R（%d vs %d）"%(tag,sum(c_by.values()),len(R)))
    # ── L5 发起方 ────────────────────────────────────────────────────────────
    kun=[e for e in K if e.get("jsrSite") not in NAME]
    ownW=len([e for e in W if e.get("chan")=="own"])
    chk(len(kun)==0,"[%s] L5 装载站发起方在名册内（越名册 %d）"%(tag,len(kun)))
    chk(len(K)==ownW,"[%s] L5 [K] 笔数==own 写笔数（%d vs %d）"%(tag,len(K),ownW))
    js=collections.Counter(e.get("jsrSite") for e in K)
    # ── X 跨工具 ─────────────────────────────────────────────────────────────
    xnote="跳过（未给 P84_P83SRC）"
    if P83SRC:
        p83f=os.path.join(P83SRC,"aw_%s.jsonl"%band)
        if os.path.exists(p83f):
            n83=0
            for line in open(p83f,encoding="utf-8"):
                e=json.loads(line)
                if e.get("t")=="W" and e.get("ip")=="ph$181bd": n83+=1
            if "p83drop" in MUT: n83-=1
            xnote="p83 ph$181bd=%d ≡ 本批 [D]=%d"%(n83,len(D))
            if "nox" not in MUT: chk(n83==len(D),"[%s] X 跨工具证人 %s"%(tag,xnote))
            else: obs.append("[OBS] [%s] 跨工具腿已摘（nox）：%s 不判"%(tag,xnote))
        else: xnote="目录内无 aw_%s.jsonl"%band
    per[tag]=dict(W=len(W),own=ownW,R=len(R),C=sum(c_by.values()),D=len(D),G=len(G),N=len(N),
                  K=len(K),S=len(S),stations=len(set(e.get("ip") for e in W)),
                  sites=",".join(sorted(str(k) for k in js)),x=xnote)
    TOT.update(W=len(W),own=ownW,R=len(R),C=sum(c_by.values()),D=len(D),G=len(G),N=len(N),K=len(K),S=len(S))
    print("[带 %s] W=%d own=%d R=%d C=%d D=%d G=%d N=%d K=%d S=%d 站=%d 发起=%s 跨工具=%s"
          %(tag,len(W),ownW,len(R),sum(c_by.values()),len(D),len(G),len(N),len(K),len(S),
            per[tag]["stations"],per[tag]["sites"],xnote))
    for st in sorted(set(str(e.get("ip")) for e in W)):
        sub=[e for e in W if str(e.get("ip"))==st]
        print("   站 %-11s %-18s %-9s %5d 笔 → %s"%(st,sub[0].get("txt") or "?",
              sub[0].get("chan") or "?",len(sub),NAME.get(st) or "（名册外）"))
print("[合计] "+" ".join("%s=%d"%(k,v) for k,v in sorted(TOT.items())))
print("[θ 链路] $E2,x&$0F →tbl$8705→ $042C,x →tbl$81EC→ $030F,x（角度单元）；门＝$042C,x 是否非零")
for l in obs: print(l)
for l in fails: print(l)
print("[结论] FAIL=%d"%len(fails))
sys.exit(1 if fails else 0)
