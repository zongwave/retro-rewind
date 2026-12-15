#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b98 变异电池：第 0 层返回址（rp）取证里，判据 L0/L1/L2/L3/L4/X97/C 与裁剪器 V1/V8..V14 各有没有牙。

格型  BASE＝未变异必须全绿；CAUGHT＝注入后必须报出**指定的那一条**（别的腿一起红不算抓错，
     但指定那条不红就是 BAD）；REGISTER＝本件按分工看不见这条，写明谁负责；
     VACUOUS＝注入只动判据不读的字段，整份判据报告必须与 BASE 逐字节相同；
     THROW＝工具崩了（退出码 <0）；BAD＝该抓没抓或抓错地方。
BAD／THROW 非 0 即整电池非 0 退出。

两侧注入：
  判据侧＝v2 通道件（meta 行与事件行都可注入）→ 跑 evidence/p98_dist7_rp_check.py
  裁剪器侧＝v2 现产流（meta 行与事件行都可注入）→ 跑 tools/p98_dist7_rp_channel.js，看 V 闸门是否非零退出
★两处已知的「构造即成立」不当证人，登记在此由本电池自己认领（详见证据文 §5）：
  · 裁剪器 V9 的键形状（`key` 由 `ra`/`phRa` 现拼，改任一侧两边同步变）＝构造恒等，不是独立证人；
    真正有牙的是判据新增的 L0.keyFormula（件内 `key`⇄`ra`@`jsrPh` 同形），本电池 J1/J2/J3 打的是它。
  · 档位换档（`phRa` 指到非 JSR 字节）只进 `missTab` 登记，裁剪器不硬闸＝REGISTER，
    由判据 L0.kindW／L0.kindK／L0.missTab 三条常量腿接手。
用法: python3 evidence/p98_battery.py --dir /tmp/p98_acc
     目录里要有 A_dist7_rp_channel_<带>.jsonl 与 A_<带>_f<预算>.jsonl
"""
import argparse,json,os,re,shutil,subprocess,sys,tempfile

WS=os.path.abspath(os.path.join(os.path.dirname(__file__),".."))
JUDGE=os.path.join(WS,"evidence","p98_dist7_rp_check.py")
TOOL=os.path.join(WS,"tools","p98_dist7_rp_channel.js")
BUD={"tape_fuzz_long":2600,"tape_advL4":4200,"tape_play1":6000}
BANDS=list(BUD.keys())
XP_PH=0x09f30   # 内核四臂之一的坐标写回（ph$09f30）：给 V11 那格换一个「别的例程」的目标

def load(p):
    with open(p,encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]
def save(p,obj):
    with open(p,"w",encoding="utf-8") as f:
        for o in obj: f.write(json.dumps(o,ensure_ascii=False,separators=(",",":"))+"\n")
def first(R,pred,n=0,what="目标行"):
    """返回**行对象本身**（不是筛后下标）：件里 w／k 行混排，按下标动原列表会改错行（P5b97 踩过）。"""
    got=0
    for r in R:
        if pred(r):
            if got==n: return r
            got+=1
    raise SystemExit("电池变异找不到"+what+"（案例没牙了，先修电池）")
def W_rows(R): return [r for r in R if r.get("t")=="w"]
def K_rows(R): return [r for r in R if r.get("t")=="k"]

# ── 判据侧（每条只动一个语义点，并指定期望报出的那条腿）────────────────────────
def j_key_swap(M,R):        # 一条内核行的 ret 站换成另一条**合法** caller 站（meta 账不动）
    keys=sorted(M["kcallers"])
    r=first(K_rows(R),lambda x:x["key"]==keys[0],0,"caller "+keys[0]+" 的内核行")
    r["key"]=keys[1]; return R
def j_ra(M,R):          # 件内 ra 是 "ret$xxxx" 字符串（裁剪器 RA4 格式化过）
    r=first(K_rows(R),lambda x:x["kind"]=="jsr",0,"jsr 档内核行")
    r["ra"]="ret$%04x"%((int(r["ra"][4:],16)+1)&0xffff); return R
def j_jsrph(M,R):
    r=first(K_rows(R),lambda x:x["kind"]=="jsr",0,"jsr 档内核行"); r["jsrPh"]="ph$09f30"; return R
def j_caller_rout(M,R):
    k=sorted(M["kcallers"])[0]; M["kcallers"][k]["callerRout"]="made_up_routine_0000"; return R
def j_rout_head(M,R):
    ip=first(W_rows(R),lambda x:x["ip"]!="ph$1fd7b",0,"玩法写行")["ip"]
    M["sites"][ip]["routHead"]="ph$08000"; return R
def j_ret_split(M,R):       # 把一条玩法站的 ret 站拆成两条（各占一半）——「带内唯一」这条必须红
    ip=first(W_rows(R),lambda x:x["ip"]!="ph$1fd7b",0,"玩法写行")["ip"]
    st=M["sites"][ip]; k=list(st["rets"])[0]; n=st["rets"][k]
    st["rets"]={k:n-1,"ret$1234@ph$08065":1}; return R
def j_caller_d0(M,R):
    k=sorted(M["kcallers"])[0]; M["kcallers"][k]["d0"]+=1; return R
def j_win_row(M,R):         # 把窗前那 3 笔内核里的一笔抬进已发表窗（f>=3227）
    r=first(K_rows(R),lambda x:x["f"]<3227,0,"窗前内核行"); r["f"]=3227; r["kf"]=3227; return R
def j_chan_miss(M,R):
    M["rp"]["chan"]["miss"]+=1; return R
def j_route_ne(M,R):
    M["rp"]["route"]["ok"]-=1; M["rp"]["route"]["ne"]+=1; return R
def j_kroute_ne(M,R):
    M["rp"]["kRoute"]["ne"]+=1; return R
def j_pairs_key(M,R):       # 对子键改名：自对→非自对（Σ 笔数不变，ne 解释不了）
    rp=M["rp"]["kRoutePairs"]
    self_pair=first([{"k":k} for k in rp],lambda x:x["k"].split("\u2192")[0]==x["k"].split("\u2192")[-1],0,"一条自对")["k"]
    n=rp.pop(self_pair); rp[self_pair.replace("\u2192","\u2192made_up_")]=n; return R
def j_shadow_meta(M,R):
    M["rp"]["shadow"]["q"]-=1; M["rp"]["shadow"]["e"]+=1; return R
def j_shadow_row(M,R):
    first(K_rows(R),lambda x:x["sh"]=="q",0,"影子 q 档内核行")["sh"]="e"; return R
def j_xne(M,R):             # 抹平一笔 X 差异（JSR 当场 X 改成与写当场 X 相同）
    r=first(W_rows(R),lambda x:x["cX"]>=0 and x["cX"]!=x["x"],0,"X 差异写行"); r["cX"]=r["x"]; return R
def j_ros(M,R):
    first(K_rows(R),lambda x:x["ros"]==3,0,"ros=3 内核行")["ros"]=2; return R
def j_wi(M,R):              # 末尾补一笔**没人回指**的写：件内多一笔写、unfed 必须 +1
    ev=[r for r in R if r.get("t") in ("w","k")]
    src=dict(first(ev,lambda x:x["t"]=="w" and x["ip"]!="ph$1fd7b",0,"玩法写行"))
    src["i"]=max(r["i"] for r in ev)+1
    R.append(src); return R
def j_verdict(M,R):
    first(K_rows(R),lambda x:x["verdict"]=="ok",0,"ok 内核行")["verdict"]="bad"; return R
def j_ks(M,R):
    first(K_rows(R),lambda x:x["ks"]>2,0,"ks>2 内核行")["ks"]+=1; return R
def j_i(M,R):
    ev=[r for r in R if r.get("t") in ("w","k")]
    a=first(ev,lambda x:x["t"]=="w",0,"写行"); nxt=ev[ev.index(a)+1]; a["i"]=nxt["i"]; return R
def j_tgtlab(M,R):
    first(K_rows(R),lambda x:x["tgtPh"]=="ph$09e38",0,"内核行")["tgtLab"]="made_up_kernel_rout"; return R
def j_l1(M,R):
    first(K_rows(R),lambda x:x["l1"] is None,0,"内核行")["l1"]={"key":"ret$1234@ph$08065"}; return R
def j_slot(M,R):            # 把一笔**确实喂过内核**的写挪到别的槽：那条内核的配对必须分家
    refs={r["wI"] for r in K_rows(R)}
    r=first([x for x in R if x.get("t")=="w"],lambda x:x["slot"]==2 and x["i"] in refs,0,"喂过内核的槽 2 写行")
    r["slot"]=3; r["cell"]="$0319"; return R
def j_mmisstab(M,R):
    M["rp"]["missTab"]={"noFrame:some_rout":1}; return R
def j_vac_site_ip(M,R):     # 站表条目自带的 ip 字段（判据按字典键读站表，不读这个字段）
    ip=sorted(M["sites"])[0]; M["sites"][ip]["ip"]="ph$0ffff"; return R
def j_vac_roster(M,R):      # 源流侧名册／影子账：判据不读（采集器自检＋runs ① 负责）
    M["rp"]["srcRoster"]["jsrHookOk"]+=1; M["rp"]["srcShadow"]["pop"]+=1; return R
def j_theta(M,R):           # θ 是 v1 公共字段：跨批证人 X97 必须当场拦住（数值语义本身＝P5b94 全域 grid 判据射程）
    r=first(K_rows(R),lambda x:x["d"]>0,0,"非零内核行"); r["theta"]=(r["theta"]+1)&0xff; return R

JCASES=[
 ("内核行的 ret 站换成另一条合法站","tape_play1",j_key_swap,"L2.kcallFromRows","CAUGHT"),
 ("内核行 ra 挪一格（键与帧分家）","tape_advL4",j_ra,"L0.keyFormula","CAUGHT"),
 ("内核行 jsrPh 换到 ph$09f30","tape_play1",j_jsrph,"L0.keyFormula","CAUGHT"),
 ("caller 表的调用方例程改名","tape_fuzz_long",j_caller_rout,"L2.kcallTab","CAUGHT"),
 ("写手站的例程头改成 ph$08000","tape_play1",j_rout_head,"L1.siteTab","CAUGHT"),
 ("一条玩法站的 ret 站拆成两条","tape_advL4",j_ret_split,"L1.retsOne","CAUGHT"),
 ("caller 的 d=0 笔数 +1","tape_play1",j_caller_d0,"L2.kcallTab","CAUGHT"),
 ("窗前内核抬进已发表窗","tape_play1",j_win_row,"L2.win.rows","CAUGHT"),
 ("通道③ miss 记一笔","tape_fuzz_long",j_chan_miss,"L3.chan","CAUGHT"),
 ("写行互证 ok→ne","tape_play1",j_route_ne,"L3.route","CAUGHT"),
 ("内核互证 ne +1（合计不再等于 K）","tape_advL4",j_kroute_ne,"L3.kRouteSum","CAUGHT"),
 ("派发对子键改名（自对→非自对）","tape_play1",j_pairs_key,"L3.kRoutePairs","CAUGHT"),
 ("影子三档 meta q−1 e+1","tape_fuzz_long",j_shadow_meta,"L3.shadow","CAUGHT"),
 ("影子行 q→e（meta 不动）","tape_play1",j_shadow_row,"L3.shadowRows","CAUGHT"),
 ("抹平一笔 X 差异","tape_advL4",j_xne,"L3.xNe","CAUGHT"),
 ("名册档 ros 3→2","tape_play1",j_ros,"L3.ros","CAUGHT"),
 ("末尾补一笔无人回指的写（写入≠生效 +1）","tape_play1",j_wi,"L4.unfed","CAUGHT"),
 ("内核配对结论 ok→bad","tape_advL4",j_verdict,"L4.pairVerdict","CAUGHT"),
 ("内核序号跳一格","tape_play1",j_ks,"L0.ksOrdinal","CAUGHT"),
 ("事件序号打平（配对前提破）","tape_fuzz_long",j_i,"L0.iMonotone","CAUGHT"),
 ("内核行目标例程名改写","tape_play1",j_tgtlab,"L0.kTgtLab","CAUGHT"),
 ("第 1 层帧凭空填一条","tape_advL4",j_l1,"L0.l1Null","CAUGHT"),
 ("喂过内核的写挪槽 2→3","tape_play1",j_slot,"L4.pairRecompute","CAUGHT"),
 ("rp 反解失败表凭空填一项","tape_fuzz_long",j_mmisstab,"L0.missTab","CAUGHT"),
 ("站表自带的 ip 字段改写（判据按字典键读）","tape_play1",j_vac_site_ip,"","VACUOUS"),
 ("源流名册／影子账改写（采集器自检＋runs ① 负责）","tape_advL4",j_vac_roster,"","VACUOUS"),
 ("内核 θ +1（跨批证人 X97 拦住 v1 公共字段被动）","tape_play1",j_theta,"X97.kSeq","CAUGHT"),
]

# ── 裁剪器侧（动 v2 现产流，期望 V 闸门让裁剪器非零退出）───────────────────────
def t_schema(E):
    E[0]["schema"]="dd2-dist7-stream/v1"; return E
def t_caliber(E):
    E[0]["rpCaliber"]=E[0]["rpCaliber"].replace("ra\u22122","ra-2"); return E
def t_wrange(E):
    E[0]["wRange"]=["$0316","$0319"]; return E
def t_sumw(E):
    E[-1]["wWrites"]+=1; return E
def t_sumk(E):
    E[-1]["kernels"]+=1; return E
def t_sumrp(E):
    E[-1]["rpTaken"]+=1; return E
def t_sumrpw(E):
    E[-1]["rpW"]+=1; return E
def t_imon(E):
    ev=[e for e in E if e.get("t") in ("w","k")]
    a=first(ev,lambda e:e["t"]=="w",0,"写事件"); nxt=ev[ev.index(a)+1]; a["i"]=nxt["i"]; return E
def t_nosp(E):
    first(E,lambda e:e.get("t")=="k",0,"内核事件")["sp"]=None; return E
def t_v8post(E):
    first(E,lambda e:e.get("t")=="w" and e["ip"]!="ph$1fd7b",0,"玩法写事件")["post"]=(
        first(E,lambda e:e.get("t")=="w" and e["ip"]!="ph$1fd7b",0,"玩法写事件")["post"]+1)&0xff; return E
def t_v8kd(E):
    r=first(E,lambda e:e.get("t")=="k",0,"内核事件"); r["d"]=(r["d"]+1)&0xff; return E
def t_v8dv(E):
    first(E,lambda e:e.get("t")=="k" and e["dv"][0]==0,0,"格 0 为零的内核事件")["dv"][0]=1; return E
def t_v8f(E):
    first(E,lambda e:e.get("t")=="w" and e["ip"]!="ph$1fd7b",0,"玩法写事件")["f"]+=1; return E
def t_chanmiss(E):
    r=first(E,lambda e:e.get("t")=="k" and e["ros"]==3 and e["cN"]>0,0,"ros=3 且有记账的内核事件"); r["cN"]=0; return E
def t_ros1rec(E):
    r=first(E,lambda e:e.get("t")=="w" and e["ros"]==3 and e["cN"]>0,0,"ros=3 写事件"); r["ros"]=1; return E
def t_v11tgt(E):
    r=first(E,lambda e:e.get("t")=="k",0,"内核事件"); r["tgtPh"]=XP_PH; return E
def t_reg_kind(E):          # phRa 指到一条非 JSR 字节：只换档进 missTab（判据 L0.kindK 接手）
    first(E,lambda e:e.get("t")=="k",0,"内核事件")["phRa"]=0x08067; return E

TCASES=[
 ("源流 schema 换回 v1","tape_play1",t_schema,"V1"),
 ("rp 口径行丢掉 ra−2 记法","tape_play1",t_caliber,"V1"),
 ("观测窗口收窄到 $0316..$0319","tape_play1",t_wrange,"V1"),
 ("sum.wWrites 与行对不上","tape_advL4",t_sumw,"V1"),
 ("sum.kernels 与行对不上","tape_fuzz_long",t_sumk,"V1"),
 ("sum.rpTaken≠w+k","tape_play1",t_sumrp,"V1"),
 ("sum.rpW 与行数分家","tape_advL4",t_sumrpw,"V1"),
 ("事件序号打平","tape_play1",t_imon,"V1"),
 ("内核事件缺 sp（rp 字段不齐）","tape_fuzz_long",t_nosp,"V1"),
 ("玩法写值与 v1 入库读数差 1","tape_play1",t_v8post,"V8"),
 ("内核 d 与 v1 入库读数差 1","tape_play1",t_v8kd,"V8"),
 ("内核七格读数与 v1 不等","tape_advL4",t_v8dv,"V8"),
 ("写事件帧号与 v1 不等","tape_fuzz_long",t_v8f,"V8"),
 ("ros=3 却无 JSR 执行记录","tape_play1",t_chanmiss,"V12"),
 ("ros=1 却有 JSR 执行记录","tape_advL4",t_ros1rec,"V12"),
 ("内核行的 JSR 目标换成别的例程","tape_play1",t_v11tgt,"V11"),
 ("phRa 指到非 JSR 字节（只换档，裁剪器不硬闸）","tape_play1",t_reg_kind,"REGISTER"),
]

def run(cmd):
    p=subprocess.run(cmd,capture_output=True,text=True)
    return p.returncode,p.stdout,p.stderr
def reds(out):
    return set(l.split("[FAIL] ")[1].split(" ")[0] for l in out.split("\n") if "[FAIL] " in l)

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--dir",required=True); ap.add_argument("--keep",action="store_true")
    a=ap.parse_args()
    D=os.path.abspath(a.dir)
    for b in BANDS:
        for p in (os.path.join(D,"A_dist7_rp_channel_%s.jsonl"%b),
                  os.path.join(D,"A_%s_f%d.jsonl"%(b,BUD[b]))):
            if not os.path.isfile(p): raise SystemExit("电池缺输入："+p)
    tally=[]; results=[]
    rc,out,err=run([sys.executable,JUDGE,"--dir="+D,"--pass=A"])
    if rc!=0 or "FAIL=0" not in out:
        print("[BAD] BASE 判据跑原始三带 rc=%d"%rc); print((out or err)[-1500:]); return 1
    base_out=out
    print("[BASE] 判据跑原始三带 rc=0（FAIL=0，%d 行报告）"%len(out.split("\n")))
    tally.append("BASE")
    for name,band,fn,tag,cls in JCASES:
        tmp=tempfile.mkdtemp(prefix="p98bat_")
        try:
            for b in BANDS:
                src=os.path.join(D,"A_dist7_rp_channel_%s.jsonl"%b)
                dst=os.path.join(tmp,"A_dist7_rp_channel_%s.jsonl"%b)
                if b==band:
                    obj=load(src); meta=obj[0]; rows=fn(meta,obj[1:]); save(dst,[meta]+rows)
                else: shutil.copy(src,dst)
            rc,out,err=run([sys.executable,JUDGE,"--dir="+tmp,"--pass=A"])
            if rc<0: got="THROW"
            elif cls=="VACUOUS": got="VACUOUS" if out==base_out else "BAD"
            elif cls=="REGISTER": got="REGISTER" if rc==0 else "BAD"
            else: got="CAUGHT" if (rc!=0 and tag in reds(out)) else "BAD"
            results.append(got); tally.append(got)
            print("[%s] %s（带 %s，期望 %s%s，rc=%d）"%(got,name,band,cls,("/"+tag if tag else ""),rc))
            if got=="BAD":
                rr=sorted(reds(out))
                print("    红集=%s"%(",".join(rr) if rr else "空"))
                print("    尾行=%s"%(out.strip().split("\n")[-1:] or [""])[0])
        finally:
            if not a.keep: shutil.rmtree(tmp,ignore_errors=True)
    for name,band,fn,want in TCASES:
        tmp=tempfile.mkdtemp(prefix="p98batt_")
        try:
            obj=load(os.path.join(D,"A_%s_f%d.jsonl"%(band,BUD[band])))
            save(os.path.join(tmp,"stream.jsonl"),fn(obj))
            rc,out,err=run(["node",TOOL,"--from",os.path.join(tmp,"stream.jsonl"),
                            "--p97",os.path.join(WS,"evidence","p97_dist7_channel_%s.jsonl"%band),
                            "--out",os.path.join(tmp,"ch.jsonl")])
            hit=bool(re.search(r"\b"+re.escape(want)+r"\b",out+err))
            if rc<0: got="THROW"
            elif want=="REGISTER": got="REGISTER" if rc==0 else "BAD"
            else: got="CAUGHT" if rc!=0 and hit else "BAD"
            results.append(got); tally.append(got)
            print("[%s] %s（带 %s，期望 %s，rc=%d）"%(got,name,band,want,rc))
            if got=="BAD": print("    尾行=%s"%((out+err).strip().split("\n")[-1:] or [""])[0])
        finally:
            if not a.keep: shutil.rmtree(tmp,ignore_errors=True)
    c={}
    for t in tally: c[t]=c.get(t,0)+1
    print("总计 格=%d %s"%(len(tally)," ".join("%s %d"%(k,c.get(k,0)) for k in
          ["BASE","CAUGHT","REGISTER","VACUOUS","THROW","BAD"])))
    return 1 if ("BAD" in c or "THROW" in c) else 0
sys.exit(main())
