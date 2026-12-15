#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b97 变异电池：距离单元写手账的判据 L0..L5/W/X96/C 与裁剪器 V1..V7 各自有没有牙。

格型  BASE＝未变异必须全绿；CAUGHT＝注入后必须报出**指定的那一条**（别的腿一起红不算抓错，
     但指定那条不红就是 BAD）；REGISTER＝本件按分工看不见这条，写明谁负责；
     VACUOUS＝注入只动判据不读的字段，整份判据报告必须与 BASE 逐字节相同；
     THROW＝工具崩了（退出码 <0）；BAD＝该抓没抓或抓错地方。
BAD／THROW 非 0 即整电池非 0 退出。

两侧注入：
  判据侧＝通道件（meta 行与事件行都可注入）→ 跑 evidence/p97_dist7_check.py
  裁剪器侧＝现产流（meta 行与事件行都可注入）→ 跑 tools/p97_dist7_channel.js，看 V 闸门是否非零退出
★注意 REGISTER 不是"随便改都不红"的通行证：每条都必须在注释里写清这条改动的语义由谁核。
用法: python3 evidence/p97_battery.py --dir /tmp/p97_acc
     目录里要有 A_dist7_channel_<带>.jsonl 与 A_<带>_f<预算>.jsonl
"""
import argparse,json,os,re,shutil,subprocess,sys,tempfile

WS=os.path.abspath(os.path.join(os.path.dirname(__file__),".."))
JUDGE=os.path.join(WS,"evidence","p97_dist7_check.py")
TOOL=os.path.join(WS,"tools","p97_dist7_channel.js")
BUD={"tape_fuzz_long":2600,"tape_advL4":4200,"tape_play1":6000}
BANDS=list(BUD.keys())
# 一条**静态存在、三带零样本**的 sta $0316,X 站（slot_timer_clear_8397，非向量表落点例程）——
# J7 用它把"站换成合法写手但不在本站账上"做出来；T14 用同一条站测裁剪器 V6 的归属腿。
NOTVEC_SITE="ph$0839d"
FRESH_SITE="ph$08290"   # anim_walk_fwd_8287：向量落点例程体内的写手站，三带零样本

def load(p):
    with open(p,encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]

def save(p,obj):
    with open(p,"w",encoding="utf-8") as f:
        for o in obj: f.write(json.dumps(o,ensure_ascii=False,separators=(",",":"))+"\n")

def first(R,pred,n=0,what="目标行"):
    """返回**行对象本身**（不是下标）：通道件里 w 行与 k 行混排，
    按筛后列表的下标去动原列表会改错行（首版就是这么错的）。"""
    got=0
    for r in R:
        if pred(r):
            if got==n: return r
            got+=1
    raise SystemExit("电池变异找不到"+what+"（案例没牙了，先修电池）")

def W_rows(R): return [r for r in R if r.get("t")=="w"]
def K_rows(R): return [r for r in R if r.get("t")=="k"]

# ── 判据侧（每条只动一个语义点，并指定期望报出的那条腿）─────────────────────
def j_post(name):
    def f(M,R):
        r=first(W_rows(R),lambda x:x["cls"]==name,0,"档位 "+name+" 的写行")
        r["post"]=(r["post"]+1)&0xff; return R
    return f
def j_tya_six(M,R):
    first(W_rows(R),lambda r:r["cls"]=="xfer:tya",0,"tya 写行")["post"]=6; return R
def j_fill_post(M,R):
    first(W_rows(R),lambda r:r["cls"]=="fill",0,"填充写行")["post"]=7; return R
def j_fill_site(M,R):
    first(W_rows(R),lambda r:r["cls"]=="fill",0,"填充写行")["ip"]="ph$081ce"; return R
def j_site_swap(M,R):        # 整站改名：挑一条**确实被内核回指过**的站（首版挑 ph$08d9d，
                             # 那条站在 play1 上没有内核回指，注入没牙＝电池自己报 BAD），
                             # w 行的 ip 与 k 行的 wIp 一起换成另一条合法写手站，meta 站账不动
                             # =>内核回指到一本没有账的站（L3.wIpKnown 的射程）
    src=first(K_rows(R),lambda r:r.get("wIp") in M["sites"],0,"一条回指到在册站的内核行")["wIp"]
    for r in R:
        if r.get("t")=="w" and r["ip"]==src: r["ip"]=FRESH_SITE
        if r.get("t")=="k" and r.get("wIp")==src: r["wIp"]=FRESH_SITE
    return R
def j_cell(M,R):
    first(W_rows(R),lambda r:r["slot"]==0,0,"槽 0 的写行")["cell"]="$0317"; return R
def j_slot(M,R):
    first(W_rows(R),lambda r:r["slot"]==0,0,"槽 0 的写行")["slot"]=7; return R
def j_pre(M,R):
    first(W_rows(R),lambda r:r["cls"]=="imm",0,"立即数写行")["pre"]=300; return R
def j_ipshape(M,R):
    first(W_rows(R),lambda r:r["cls"]=="imm",0,"立即数写行")["ip"]="ph$081c"; return R
def j_kslot(M,R):
    first(K_rows(R),lambda r:r["s"]==3,0,"槽 3 的内核行")["s"]=7; return R
def j_kd9(M,R):
    first(K_rows(R),lambda r:r["d"]>0,0,"非零内核行")["d"]=9; return R
def j_kf(M,R):
    r=first(K_rows(R),lambda x:x["d"]>0,0,"非零内核行"); r["kf"]=r["kf"]+1; return R
def j_ks(M,R):
    kk=K_rows(R); kk[1]["ks"]=kk[0]["ks"]; return R
def j_dropw(M,R):
    R.remove(first(W_rows(R),lambda r:r["cls"]=="imm",0,"立即数写行")); return R
def j_dupk(M,R):
    k=K_rows(R)[0]; R.insert(R.index(k)+1,dict(k)); return R
def j_imon(M,R):
    w=W_rows(R)[0]; nxt=R[R.index(w)+1]; w["i"]=nxt["i"]; return R
def j_mcount(M,R):
    M["counts"]["w"]+=1; return R
def j_mschema(M,R):
    M["srcSchema"]="dd2-dist7-stream/v0"; return R
def j_mwindow(M,R):
    M["window"]["slots"]=6; return R
def j_mroster(M,R):
    M["rosterSha256"]="0"*64; return R
def j_msite_n(M,R):
    M["sites"]["ph$081ce"]["n"]+=1; return R
def j_mcls(M,R):
    M["classes"]["imm"]+=1; M["classes"]["load"]-=1; return R
def j_msite_del(M,R):
    M["sites"].pop("ph$08d9d"); return R
def j_mroster_flag(M,R):
    s=M["sites"]["ph$081ce"]; s["inRoster"]=not s["inRoster"]; return R
def j_verdict(M,R):
    first(K_rows(R),lambda r:r["verdict"]=="ok",0,"配对 ok 的内核行")["verdict"]="none"; return R
def j_mslot(M,R):
    M["bySlotWrites"][0]+=1; M["bySlotWrites"][2]-=1; return R
def j_mkdhist(M,R):
    M["kernelDHist"]["0"]+=1; return R          # REGISTER：判据从行里现算 d 直方，不读 meta 这份
def j_txt(M,R):
    r=first(W_rows(R),lambda x:x["cls"]=="imm",0,"立即数写行")
    r["mn"]="stx"; r["txt"]="(改过的反汇编文本)"; return R   # VACUOUS
def j_attr(M,R):
    r=first(W_rows(R),lambda x:x["cls"]=="imm",0,"立即数写行")
    r["rout"]="slot_decay_tail_81ca"; r["hidx"]=[0]; r["handler"]="$81ca"; r["inRoster"]=True
    return R                                     # REGISTER：行级归属由裁剪器 V6＋名册 sha 核
def j_leg(M,R):
    first(W_rows(R),lambda r:r["cls"]=="load",0,"ROM 表读写行")["leg"]="ph$08200"; return R
def j_theta(M,R):
    r=first(K_rows(R),lambda x:x["d"]>0,0,"非零内核行")
    r["theta"]=(r["theta"]+1)&0xff   # 只动 theta，不动 d
    return R                                     # REGISTER：θ 数值＝R-MOVE-1 的射程（全域网格＋P5c44 逐笔对撞）

JCASES=[
 ("立即数档写值 +1","tape_play1",j_post("imm"),"L4.immPred","CAUGHT"),
 ("ROM 表读档写值 +1","tape_play1",j_post("load"),"L4.loadPred","CAUGHT"),
 ("折半档写值不是折半","tape_play1",j_post("self:LSR"),"L4.selfPred","CAUGHT"),
 ("tya 档写值出 ROM 证人值域","tape_play1",j_tya_six,"L4.tyaDomain","CAUGHT"),
 ("填充档写非零","tape_play1",j_fill_post,"L4.fillPred","CAUGHT"),
 ("填充站换成普通写手站","tape_play1",j_fill_site,"L4.fillSite","CAUGHT"),
 ("整站换成三带零样本的合法写手站","tape_play1",j_site_swap,"L3.wIpKnown","CAUGHT"),
 ("cell 与槽号分家","tape_play1",j_cell,"L0.cellSlot","CAUGHT"),
 ("槽号越界 7","tape_advL4",j_slot,"L0.slotRange","CAUGHT"),
 ("pre 越出字节","tape_fuzz_long",j_pre,"L0.bytes","CAUGHT"),
 ("写指令起始址形状不合","tape_fuzz_long",j_ipshape,"L0.ipShape","CAUGHT"),
 ("内核目标槽越界","tape_advL4",j_kslot,"L0.kSlotRange","CAUGHT"),
 ("内核读到本带没写过的 d=9","tape_play1",j_kd9,"L5.obsDSet","CAUGHT"),
 ("内核帧 +1（与采集帧分家）","tape_fuzz_long",j_kf,"L5.kfEqF","CAUGHT"),
 ("内核序号重复","tape_play1",j_ks,"L0.ksOrdinal","CAUGHT"),
 ("删一笔写","tape_play1",j_dropw,"L0.wRows","CAUGHT"),
 ("内核行多一笔","tape_advL4",j_dupk,"L0.kRows","CAUGHT"),
 ("事件序号打平","tape_play1",j_imon,"L0.iMonotone","CAUGHT"),
 ("meta 的写计数 +1","tape_play1",j_mcount,"L0.metaW","CAUGHT"),
 ("meta 的源流 schema 换名","tape_play1",j_mschema,"L0.srcSchema","CAUGHT"),
 ("meta 的观测窗口槽数改 6","tape_advL4",j_mwindow,"L0.window","CAUGHT"),
 ("meta 的名册 sha 改","tape_fuzz_long",j_mroster,"L0.roster","CAUGHT"),
 ("meta 某站笔数 +1","tape_play1",j_msite_n,"L1.siteTab","CAUGHT"),
 ("meta 档位直方挪一笔","tape_advL4",j_mcls,"L1.clsHist","CAUGHT"),
 ("meta 里删掉一条站","tape_play1",j_msite_del,"L1.siteSet","CAUGHT"),
 ("meta 某站的在册旗反转","tape_advL4",j_mroster_flag,"L1.rosterMix","CAUGHT"),
 ("内核配对结论 ok→none","tape_play1",j_verdict,"L3.pairVerdict","CAUGHT"),
 ("meta 逐槽写次数挪一位","tape_fuzz_long",j_mslot,"L2.bySlot","CAUGHT"),
 ("meta 的 d 直方 +1（判据从行现算）","tape_play1",j_mkdhist,"","REGISTER"),
 ("行内反汇编文本改写（判据不读）","tape_play1",j_txt,"","VACUOUS"),
 ("行内例程归属改写（V6 负责）","tape_play1",j_attr,"","REGISTER"),
 ("load 行的装载腿址改写（tya 档才逐行核）","tape_advL4",j_leg,"","REGISTER"),
 ("内核 θ +1（R-MOVE-1 射程）","tape_play1",j_theta,"","REGISTER"),
]

# ── 裁剪器侧（动现产流，期望 V 闸门让裁剪器非零退出）─────────────────────────
def t_schema(E):
    E[0]["schema"]="dd2-dist7-stream/v0"; return E
def t_wrange(E):
    E[0]["wRange"]=["$0316","$0319"]; return E
def t_imon(E):
    ev=[e for e in E if e.get("t") not in ("meta","sum")]
    w=first(ev,lambda e:e.get("t")=="w",0,"写事件"); nxt=ev[ev.index(w)+1]; w["i"]=nxt["i"]; return E
def t_sum(E):
    E[-1]["wWrites"]+=1; return E
def t_noip(E):
    first(E,lambda e:e.get("t")=="w",0,"写事件")["ip"]=None; return E
def t_cell(E):
    first(E,lambda e:e.get("t")=="w" and e["slot"]==0,0,"槽 0 写事件")["cell"]="$0317"; return E
def t_pre(E):
    first(E,lambda e:e.get("t")=="w",0,"写事件")["pre"]=256; return E
def t_nonsta(E):
    first(E,lambda e:e.get("t")=="w",0,"写事件")["ip"]="ph$080ad"; return E
def t_post(E):
    r=first(E,lambda e:e.get("t")=="w" and e["ip"]=="ph$08d9d",0,"imm 写事件"); r["post"]=(r["post"]+1)&0xff; return E
def t_loady(E):
    # $8240 装载表只有 2 与 4 两值（判据常量 LOAD_TABLE 钉着）：索引 0 处是 4、索引 5 处是 2。
    # 首版一律 +1，落在 2→2 的段上预测不变=>注入没牙（电池当场报 BAD，正是它该做的事）。
    r=first(E,lambda e:e.get("t")=="w" and e["ip"]=="ph$08204",0,"load 写事件")
    r["y"]=5 if r["post"]==4 else 0
    return E
def t_tyapost(E):
    first(E,lambda e:e.get("t")=="w" and e["ip"]=="ph$0826e",0,"tya 写事件")["post"]=6; return E
def t_kd(E):
    r=first(E,lambda e:e.get("t")=="k",0,"内核事件"); r["d"]=(r["d"]+1)&0xff; return E
def t_dv(E):
    first(E,lambda e:e.get("t")=="k" and e["dv"][0]==0,0,"格 0 为零的内核事件")["dv"][0]=1; return E
def t_notvec(E):
    first(E,lambda e:e.get("t")=="w",0,"写事件")["ip"]=NOTVEC_SITE; return E
def t_theta(E):
    r=first(E,lambda e:e.get("t")=="k" and e["d"]>0,0,"非零内核事件"); r["theta"]=(r["theta"]+1)&0xff; return E

TCASES=[
 ("源流 schema 换名","tape_play1",t_schema,"V1"),
 ("观测窗口收窄到 $0316..$0319","tape_play1",t_wrange,"V1"),
 ("事件序号打平（配对前提破）","tape_play1",t_imon,"V1"),
 ("sum.wWrites 与行对不上","tape_advL4",t_sum,"V1"),
 ("写指令起始址复算不出（na）","tape_play1",t_noip,"V2"),
 ("落点与槽号分家","tape_play1",t_cell,"V3"),
 ("pre 越出字节","tape_fuzz_long",t_pre,"V3"),
 ("站址解码不是 sta","tape_fuzz_long",t_nonsta,"V3"),
 ("imm 档写值与立即数不符","tape_play1",t_post,"V4"),
 ("load 档索引寄存器 +1（ROM 读数变）","tape_play1",t_loady,"V4"),
 ("tya 档写值出 ldy 值域","tape_advL4",t_tyapost,"V4"),
 ("内核 d 与同槽最后一笔写不符","tape_play1",t_kd,"V5"),
 ("内核七格读数与最后写不符","tape_play1",t_dv,"V7"),
 ("站址换成非向量落点例程体内的写手站","tape_play1",t_notvec,"V6"),
 ("内核 θ 翻一位（裁剪器不复算数值）","tape_advL4",t_theta,"REGISTER"),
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
        for p in (os.path.join(D,"A_dist7_channel_%s.jsonl"%b),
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
        tmp=tempfile.mkdtemp(prefix="p97bat_")
        try:
            identical=True
            for b in BANDS:
                src=os.path.join(D,"A_dist7_channel_%s.jsonl"%b)
                dst=os.path.join(tmp,"A_dist7_channel_%s.jsonl"%b)
                if b==band:
                    obj=load(src); meta=obj[0]; rows=obj[1:]
                    rows=fn(meta,rows); save(dst,[meta]+rows)
                    identical=open(dst,"rb").read()==open(src,"rb").read()
                else:
                    shutil.copy(src,dst)
            rc,out,err=run([sys.executable,JUDGE,"--dir="+tmp,"--pass=A"])
            if rc<0: got="THROW"
            elif cls=="VACUOUS": got="VACUOUS" if out==base_out else "BAD"
            elif cls=="REGISTER": got="REGISTER" if rc==0 else "BAD"
            else: got="CAUGHT" if (rc!=0 and tag in reds(out)) else "BAD"
            results.append(got)
            print("[%s] %s（带 %s，期望 %s%s，rc=%d）"%(got,name,band,cls,("/"+tag if tag else ""),rc))
            if got=="BAD":
                rr=sorted(reds(out))
                print("    红集=%s"%(",".join(rr) if rr else "空"))
                print("    尾行=%s"%(out.strip().split("\n")[-1:] or [""])[0])
            tally.append(got)
        finally:
            if not a.keep: shutil.rmtree(tmp,ignore_errors=True)
    for name,band,fn,want in TCASES:
        tmp=tempfile.mkdtemp(prefix="p97batt_")
        try:
            obj=load(os.path.join(D,"A_%s_f%d.jsonl"%(band,BUD[band])))
            save(os.path.join(tmp,"stream.jsonl"),fn(obj))
            rc,out,err=run(["node",os.path.join(WS,"tools","p97_dist7_channel.js"),
                            "--from",os.path.join(tmp,"stream.jsonl"),
                            "--out",os.path.join(tmp,"ch.jsonl")])
            hit=bool(re.search(r"\b"+want+r"\b",out+err))   # 裁剪器 V3..V7 走合批分支：打的是 FAIL V：+逐条 V3 …
            if rc<0: got="THROW"
            elif want=="REGISTER": got="REGISTER" if rc==0 else "BAD"
            else: got="CAUGHT" if rc!=0 and hit else "BAD"
            results.append(got)
            print("[%s] %s（带 %s，期望 %s，rc=%d）"%(got,name,band,want,rc))
            if got=="BAD": print("    尾行=%s"%((out+err).strip().split("\n")[-1:] or [""])[0])
            tally.append(got)
        finally:
            if not a.keep: shutil.rmtree(tmp,ignore_errors=True)
    c={}
    for t in tally: c[t]=c.get(t,0)+1
    print("总计 格=%d %s"%(len(tally)," ".join("%s %d"%(k,c.get(k,0)) for k in
          ["BASE","CAUGHT","REGISTER","VACUOUS","THROW","BAD"])))
    return 1 if ("BAD" in c or "THROW" in c) else 0
sys.exit(main())
