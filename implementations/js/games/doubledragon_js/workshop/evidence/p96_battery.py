#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b96 变异电池：判据 L0..L6/W 与裁剪器 V1..V7 各自到底有没有牙。

格型  BASE＝未变异必须全绿；CAUGHT＝注入后必须报出**指定的那一条**（别的腿一起红不算抓错）；
     REGISTER＝本件抓不住，登记为射程之外（判据不许靠"反正会红"蒙过去）；
     VACUOUS＝变异后文件逐字节相同（空注入）；THROW＝工具崩了；BAD＝该抓没抓或抓错地方。
BAD 非 0 即整电池非 0 退出。
用法: python3 evidence/p96_battery.py --dir /tmp/p96_acc
     目录里要有 A_dispatch_channel_<带>.jsonl、A_<带>_f<预算>.jsonl（现产流）、p95/A_base_<带>_f<预算>.jsonl
变异注入的现场＝通道件（判据侧，meta 行也可注入）或现产流（裁剪器侧）。
"""
import argparse,json,os,shutil,subprocess,sys,tempfile

WS=os.path.abspath(os.path.join(os.path.dirname(__file__),".."))
JUDGE=os.path.join(WS,"evidence","p96_dispatch_check.py")
TOOL=os.path.join(WS,"tools","p96_dispatch_channel.js")
BUD={"tape_fuzz_long":2600,"tape_advL4":4200,"tape_play1":6000}
BANDS=list(BUD.keys())

def load(p):
    with open(p,encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]

def save(p,obj):
    with open(p,"w",encoding="utf-8") as f:
        for o in obj: f.write(json.dumps(o,ensure_ascii=False,separators=(",",":"))+"\n")

def rows_of(obj): return obj[0],[r for r in obj[1:] if r.get("t")=="s"]

def set_gate(r,val):
    r["g"]=val; r["b7"]=(val>>7)&1; r["b5"]=(val>>5)&1
    r["p"]=1 if (val&0x80 and not val&0x20) else 0

def first(R,pred,n=0):
    got=0
    for i,r in enumerate(R):
        if pred(r):
            if got==n: return i
            got+=1
    raise SystemExit("电池变异找不到目标行（案例没牙了，先修电池）")

PASS=lambda r:r["p"]==1
LIVE=lambda r:r["k"] is not None and r["kd"]
D0  =lambda r:r["k"] is not None and r["kd"]==0

# ── 判据侧（每条只动一个语义点，并指定期望报出的那条腿）────────────────────
def j_gate_pass(R,M):      # 没进扫描的决策改成进扫描
    R[first(R,lambda r:r["g"]==0)] and set_gate(R[first(R,lambda r:r["g"]==0)],128); return R
def j_gate_block(R,M):
    set_gate(R[first(R,lambda r:r["p"]==1)],0); return R
def j_gate_bit5(R,M):
    set_gate(R[first(R,lambda r:r["p"]==1)],R[first(R,lambda r:r["p"]==1)]["g"]|32); return R
def j_p_only(R,M):         # 只改 pass 位，门字节不动
    R[first(R,PASS)]["p"]=0; return R
def j_b7_only(R,M):
    R[first(R,PASS)]["b7"]=0; return R
def j_ix(R,M):
    i=first(R,PASS); R[i]["ix"]=(R[i]["ix"]+1)&0x7f; return R
def j_handler(R,M):
    i=first(R,lambda r:PASS(r) and r["ix"]!=1); R[i]["h"]="$81f2"; return R
def j_raw(R,M):
    i=first(R,lambda r:PASS(r) and r["rb7"]==1); R[i]["raw"]^=0x80; return R   # raw 翻位＝rb7 与 raw 分家
def j_kd0(R,M):
    R[first(R,LIVE)]["kd"]=0; return R
def j_kdup(R,M):
    R[first(R,D0)]["kd"]=4; return R
def j_arm(R,M):
    R[first(R,lambda r:r["ka"]=="arm2")]["ka"]="arm0"; return R
def j_ts(R,M):
    R[first(R,lambda r:r["ka"]=="arm2")]["ts"]="x+,y+"; return R
def j_kn(R,M):
    R[first(R,LIVE)]["kn"]=1; return R
def j_drop(R,M):
    R.pop(first(R,PASS)); return R
def j_dup(R,M):
    i=first(R,PASS); R.insert(i+1,dict(R[i])); return R
def j_swap_slots(R,M):
    R[0],R[1]=R[1],R[0]; return R
def j_slot(R,M):
    R[first(R,lambda r:r["sl"]==3)]["sl"]=4; return R
def j_cross_tick(R,M):     # 跨拍对调⇒tk 序列倒退
    i=first(R,lambda r:r["sl"]==6); R[i],R[i+1]=R[i+1],R[i]; return R
def j_kord(R,M):
    a=first(R,lambda r:r["k"] is not None,0); b=first(R,lambda r:r["k"] is not None,1)
    R[b]["k"]=R[a]["k"]; return R
def j_name(R,M):
    R[first(R,PASS)]["hn"]="(未证)"; return R
def j_noop(R,M):
    return R
def j_frame(R,M):          # 整条链的帧号一起挪后 5 帧：帧格差值/直方/窗都不动⇒登记射程
    i=first(R,lambda r:r["h"] is not None and r["k"] is None and 4200<r["f"]<5800)
    for k2 in ("f","df","rf","jf"): R[i][k2]+=5
    return R
def j_nameok(R,M):         # 换一个**同样合法**的例程名（判据只核名字形状）
    R[first(R,PASS)]["hn"]="slot_decay_tail_81ca"; return R

def j_kf_shift(R,M):      # 内核帧挪后一帧（帧口径直方该红；跨工具证人同时红）
    R[first(R,lambda r:r["k"] is not None)]["kf"]+=1; return R
def j_kf_neg(R,M):        # 内核帧挪到门读帧之前（帧格倒退＋某段差 <0，两条形状腿都该红）
    i=first(R,lambda r:r["k"] is not None and r["kf"]==r["f"]); R[i]["kf"]=R[i]["f"]-1; return R
def j_rf_shift(R,M):      # 路由标签读帧挪后一帧（该段直方该红）
    R[first(R,lambda r:r["h"] is not None)]["rf"]+=1; return R
def j_jf_back(R,M):       # 间接跳帧退到路由读帧之前（帧格顺序该红）
    i=first(R,lambda r:r["h"] is not None and r["rf"]==r["f"]); R[i]["jf"]=R[i]["rf"]-1; return R
def j_df_shift(R,M):      # 派发站帧挪后一帧
    R[first(R,lambda r:r["h"] is not None)]["df"]+=1; return R
def j_kf_stray(R,M):      # 没内核的行上挂一个内核帧
    i=first(R,lambda r:r["k"] is None); R[i]["kf"]=R[i]["f"]; return R
def j_kfs_meta(R,M):      # meta 的跨帧决策数与件内现算分家
    M["counts"]["frameStraddle"]+=1; return R
def j_f_only(R,M):        # 只挪单行门读帧一帧：直方与帧格都看得见（X95 不看 f，但 L6 看）
    i=first(R,lambda r:r["h"] is not None and 4200<r["f"]<5800); R[i]["f"]+=1; return R

JCASES=[
 ("门字节整位改：没进扫描→进扫描","tape_play1",j_gate_pass,"L2.passRoute","CAUGHT"),
 ("门字节整位改：进扫描→没进扫描","tape_play1",j_gate_block,"L2.passRoute","CAUGHT"),
 ("门字节置 bit5：进扫描→被 bit5 挡","tape_advL4",j_gate_bit5,"L2.passRoute","CAUGHT"),
 ("只抹 pass 位","tape_play1",j_p_only,"L1.gateDecode","CAUGHT"),
 ("只抹扫描门 bit7","tape_fuzz_long",j_b7_only,"L1.gateDecode","CAUGHT"),
 ("路由索引 +1","tape_play1",j_ix,"L3.idxDecode","CAUGHT"),
 ("handler 落点改成表里另一项","tape_play1",j_handler,"L3.romVector","CAUGHT"),
 ("raw 翻 bit7（rb7 与 raw 分家）","tape_advL4",j_raw,"L3.idxDecode","CAUGHT"),
 ("内核 d 抹零（臂与写回还挂着）","tape_play1",j_kd0,"L4.dZero","CAUGHT"),
 ("内核 d 由 0 抬起（臂与写回仍为空）","tape_fuzz_long",j_kdup,"L4.dLive","CAUGHT"),
 ("臂名换成不相符的一支","tape_play1",j_arm,"L4.dLive","CAUGHT"),
 ("写回符号对换掉","tape_advL4",j_ts,"L4.dLive","CAUGHT"),
 ("写回次数 2→1","tape_play1",j_kn,"L4.dLive","CAUGHT"),
 ("删一行","tape_play1",j_drop,"L0.rows","CAUGHT"),
 ("多一行","tape_advL4",j_dup,"L0.rows","CAUGHT"),
 ("同拍内两行对调","tape_play1",j_swap_slots,"L0.slotCycle","CAUGHT"),
 ("跨拍两行对调","tape_fuzz_long",j_cross_tick,"L0.tkMonotone","CAUGHT"),
 ("槽号改一位","tape_fuzz_long",j_slot,"L0.slotCycle","CAUGHT"),
 ("内核序号改重复","tape_advL4",j_kord,"L4.kOrdinal","CAUGHT"),
 ("例程名抹成未证","tape_play1",j_name,"L3.routineName","CAUGHT"),
 ("空注入（重序列化同一张表）","tape_play1",j_noop,"","VACUOUS"),
 ("整链五个帧号一起挪后 5 帧","tape_play1",j_frame,"","REGISTER"),
 ("只挪门读帧一帧","tape_play1",j_f_only,"L6.dfs","CAUGHT"),
 ("内核帧挪后一帧","tape_fuzz_long",j_kf_shift,"L6.kfs","CAUGHT"),
 ("内核帧挪到门读帧之前","tape_advL4",j_kf_neg,"L6.frameOrder","CAUGHT"),
 ("路由标签读帧挪后一帧","tape_play1",j_rf_shift,"L6.rfs","CAUGHT"),
 ("派发站帧挪后一帧","tape_fuzz_long",j_df_shift,"L6.dfs","CAUGHT"),
 ("间接跳帧退到路由读帧之前","tape_advL4",j_jf_back,"L6.frameOrder","CAUGHT"),
 ("无内核行挂内核帧","tape_play1",j_kf_stray,"L6.kfOnlyOnKernel","CAUGHT"),
 ("meta 跨帧决策数 +1","tape_play1",j_kfs_meta,"L6.metaStraddle","CAUGHT"),
 ("换一个同样合法的例程名","tape_play1",j_nameok,"","REGISTER"),
]

# ── 裁剪器侧（动现产流，期望 V 闸门让裁剪器非零退出）───────────────────────
def t_slot(R):
    R[first(R,lambda e:e.get("t")=="g",3)]["slot"]=4; return R
def t_pass(R):
    R[first(R,lambda e:e.get("t")=="g" and e.get("pass")==0)]["pass"]=1; return R
def t_dropj(R):
    R.pop(first(R,lambda e:e.get("t")=="j")); return R
def t_dupk(R):
    i=first(R,lambda e:e.get("t")=="k"); R.insert(i+1,dict(R[i])); return R
def t_tgt(R):
    i=first(R,lambda e:e.get("t")=="j"); R[i]["tgt"]=(R[i]["tgt"]+2)&0xffff; return R
def t_kd(R):
    R[first(R,lambda e:e.get("t")=="k" and e.get("d")==0)]["d"]=4; return R
def t_kframe(R):
    R[first(R,lambda e:e.get("t")=="k")]["f"]=0; return R
def t_rframe(R):
    R[first(R,lambda e:e.get("t")=="r")]["f"]+=5; return R
def t_theta(R):
    R[first(R,lambda e:e.get("t")=="k" and e.get("d",0)>0)]["theta"]^=0x3f; return R

TCASES=[
 ("门读槽号改一位（骨架断裂）","tape_play1",t_slot,"V1"),
 ("门读的 pass 抬一位（门通数≠派发数）","tape_play1",t_pass,"V2"),
 ("删一条间接跳","tape_play1",t_dropj,"V3"),
 ("内核事件复制一条（括号破了）","tape_advL4",t_dupk,"V4"),
 ("间接跳落点改 2（≠ROM 表项）","tape_play1",t_tgt,"V5"),
 ("d=0 的内核抬成 d=4（窗口里没有臂）","tape_fuzz_long",t_kd,"V6"),
 ("内核事件帧号抹成 0（早于自己的门读帧）","tape_advL4",t_kframe,"V7"),
 ("路由标签读帧挪后 5 帧（越出派发站帧 +1）","tape_play1",t_rframe,"V3"),
 ("内核 θ 翻一位（裁剪器不复算数值，判据也不看）","tape_advL4",t_theta,"REGISTER"),
]

def run(cmd):
    p=subprocess.run(cmd,capture_output=True,text=True)
    return p.returncode,p.stdout,p.stderr

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--dir",required=True); ap.add_argument("--keep",action="store_true")
    a=ap.parse_args()
    D=os.path.abspath(a.dir)
    for b in BANDS:
        for p in (os.path.join(D,"A_dispatch_channel_%s.jsonl"%b),
                  os.path.join(D,"A_%s_f%d.jsonl"%(b,BUD[b]))):
            if not os.path.isfile(p): raise SystemExit("电池缺输入："+p)
    p95=os.path.join(D,"p95")
    if not os.path.isdir(p95): raise SystemExit("电池缺跨工具证人目录："+p95)
    tally=[]; results=[]
    def classify(name,cls,tag,rc,out,identical):
        if cls=="BASE":
            return "BASE" if rc==0 else ("THROW" if rc<0 else "BAD")
        if identical: return "VACUOUS"
        hit=("[FAIL] "+tag) in out
        if cls=="REGISTER":
            if rc==0: return "REGISTER"
            return "BAD"
        if hit and rc!=0: return "CAUGHT"
        return "THROW" if rc<0 else "BAD"
    # ① BASE
    rc,out,err=run([sys.executable,JUDGE,"--dir="+D,"--pass=A","--p95dir="+p95,"--p95pass=A"])
    results.append(("BASE","判据跑原始三带","",rc))
    base_cls="BASE" if rc==0 and "FAIL=0" in out else "BAD"
    tally.append(base_cls)
    print("[%s] BASE 判据跑原始三带 rc=%d"%(base_cls,rc))
    if base_cls=="BAD":
        print(out[-1500:]); print(err[-600:]); return 1
    # ② 判据侧变异
    for name,band,fn,tag,cls in JCASES:
        tmp=tempfile.mkdtemp(prefix="p96bat_")
        try:
            identical=True
            for b in BANDS:
                src=os.path.join(D,"A_dispatch_channel_%s.jsonl"%b)
                dst=os.path.join(tmp,"A_dispatch_channel_%s.jsonl"%b)
                if b==band:
                    obj=load(src); meta,rows=rows_of(obj)
                    rows=fn(rows,meta)
                    save(dst,[meta]+rows)
                    identical=open(dst,"rb").read()==open(src,"rb").read()
                else:
                    shutil.copy(src,dst)
            rc,out,err=run([sys.executable,JUDGE,"--dir="+tmp,"--pass=A",
                            "--p95dir="+p95,"--p95pass=A"])
            got=classify(name,cls,tag,rc,out,identical)
            results.append((got,name,tag,rc))
            print("[%s] %s（带 %s，期望 %s%s，rc=%d）"%(got,name,band,cls,("/"+tag if tag else ""),rc))
            if got=="BAD": print("   ",(out or err).strip().split("\n")[-3:])
            tally.append(got)
        finally:
            if not a.keep: shutil.rmtree(tmp,ignore_errors=True)
    # ③ 裁剪器侧变异
    for name,band,fn,want in TCASES:
        tmp=tempfile.mkdtemp(prefix="p96batt_")
        try:
            src=os.path.join(D,"A_%s_f%d.jsonl"%(band,BUD[band]))
            obj=load(src); obj=fn(obj)
            stm=os.path.join(tmp,"stream.jsonl"); save(stm,obj)
            out_j=os.path.join(tmp,"ch.jsonl")
            rc,out,err=run(["node",TOOL,"--from",stm,"--out",out_j])
            hit=("["+want+"]" in (out+err)) or (want+" " in (out+err))
            if want=="REGISTER": got="REGISTER" if rc==0 else "BAD"
            else: got="CAUGHT" if rc!=0 and hit else ("THROW" if rc<0 else "BAD")
            results.append((got,name,want,rc))
            print("[%s] %s（带 %s，期望 %s，rc=%d）"%(got,name,band,want,rc))
            if got=="BAD": print("   ",(out+err).strip().split("\n")[-3:])
            tally.append(got)
        finally:
            if not a.keep: shutil.rmtree(tmp,ignore_errors=True)
    c={}
    for t in tally: c[t]=c.get(t,0)+1
    print("总计 格=%d %s"%(len(tally)," ".join("%s %d"%(k,c.get(k,0)) for k in
          ["BASE","CAUGHT","REGISTER","VACUOUS","THROW","BAD"])))
    return 1 if ("BAD" in c or "THROW" in c) else 0
sys.exit(main())
