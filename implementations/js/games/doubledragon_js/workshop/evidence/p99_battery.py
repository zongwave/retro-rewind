#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b99 变异电池：写入值算式取证里，判据 L0/L1/L2/C 各腿与裁剪器 V1..V98 各闸门有没有牙。

格型  BASE＝未变异必须全绿；CAUGHT＝注入后必须报出**指定的那一条**（别的腿一起红不算抓错，
     但指定那条不红就是 BAD）；REGISTER＝本件按分工看不见这条，写明谁负责；
     VACUOUS＝注入只动判据不读的字段，整份判据报告必须与 BASE 逐字节相同；
     THROW＝工具崩了（退出码 <0）；BAD＝该抓没抓或抓错地方。
两侧注入：
  判据侧＝val 通道件（meta 行与事件行都可注入）→ 跑 evidence/p99_dist7_val_check.py
  裁剪器侧＝v3 现产流（meta 行与事件行都可注入）→ 跑 tools/p99_dist7_val_channel.js，看 V 闸门非零退出
★两处「构造即成立」／「数据注入打不到」的格子由本电池自己登记（详见证据文）：
  · 裁剪器 V3（操作码穷尽）与 V4b（本表 mn⇄SS.dec mn）只读 ROM＋名册，不读任何数据件
    ⇒ 数据注入打不到＝REGISTER，负责人＝采集器 --selfcheck 与 ROM 锚点（每次跑通道件也现算）。
用法: python3 evidence/p99_battery.py --dir <目录>
     目录里要有 {A,B}_dist7_val_channel_tape_<带>.jsonl
"""
import argparse,json,os,shutil,subprocess,sys,tempfile
WS=os.path.abspath(os.path.join(os.path.dirname(__file__),".."))
JUDGE=os.path.join(WS,"evidence","p99_dist7_val_check.py")
CHT=os.path.join(WS,"tools","p99_dist7_val_channel.js")
SEED=os.environ["P99_SEED"]            # runs.sh 备好：A 档现产流的一份副本（裁剪器侧注入的靶）
SEED_BAND=os.environ["P99_SEED_BAND"]  # 种子流属于哪条带（p98 件名用，不带 tape_ 前缀）
BUD={"tape_fuzz_long":2600,"tape_advL4":4200,"tape_play1":6000}
BANDS=list(BUD.keys())
TB0=BANDS[0]; TBP="tape_play1"
ap=argparse.ArgumentParser(); ap.add_argument("--dir",required=True); A=ap.parse_args()
D=os.path.abspath(A.dir)
def load(p):
    with open(p,encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]
def save(p,obj):
    with open(p,"w",encoding="utf-8") as f:
        for o in obj: f.write(json.dumps(o,ensure_ascii=False,separators=(",",":"))+"\n")
def first(R,pred,*a):
    what=a[-1] if a and isinstance(a[-1],str) else "目标行"
    for r in R:
        if pred(r): return r
    raise SystemExit("电池变异找不到"+what+"（案例没牙了，先修电池）")
def rows(R,t): return [r for r in R if r.get("t")==t]

def run_judge(src_dir):
    p=subprocess.run([sys.executable,JUDGE,"--dir="+src_dir,"--pass=A"],
                     capture_output=True,text=True)
    return p.returncode,p.stdout+p.stderr
def run_chan(stream_path,band,out):
    p98=os.path.join(WS,"evidence","p98_dist7_rp_channel_tape_%s.jsonl"%band)
    p=subprocess.run(["node",CHT,"--from",stream_path,"--p98",p98,"--out",out],
                     capture_output=True,text=True)
    return p.returncode,p.stdout+p.stderr

def band_dir(tmp,mut=None):
    """拷一份 A 档通道件到 tmp；mut(band,rows)->rows 只动指定带"""
    os.makedirs(tmp,exist_ok=True)
    for tb in BANDS:
        src=os.path.join(D,"A_dist7_val_channel_%s.jsonl"%tb)
        R=load(src)
        if mut and tb==(mut[0]): R=mut[1](R)
        save(os.path.join(tmp,"A_dist7_val_channel_%s.jsonl"%tb),R)
    return tmp

# ── 判据侧注入（每条只动一个语义点，指定期望红的那条腿）──────────────────────
def J(fn,tb=None):
    return (tb or TBP,fn)
j_cases=[
 ("J01_counts",   lambda R:(first(rows(R,"meta"),lambda x:True)["counts"].__setitem__("writes",
                    first(rows(R,"meta"),lambda x:True)["counts"]["writes"]+1),R)[1], TBP,"counts"),
 ("J02_ring",     lambda R:(first(rows(R,"meta"),lambda x:True)["ring"].__setitem__("insnHookOk",
                    first(rows(R,"meta"),lambda x:True)["ring"]["insnHookOk"]-1),R)[1], TBP,"ring"),
 ("J03_enAttach", lambda R:(first(rows(R,"meta"),lambda x:True).__setitem__("enAttached",
                    first(rows(R,"meta"),lambda x:True)["enAttached"]-1),R)[1], TBP,"enAttach"),
 ("J04_valStat",  lambda R:(first(rows(R,"meta"),lambda x:True)["valStat"].__setitem__("imm",
                    first(rows(R,"meta"),lambda x:True)["valStat"]["imm"]+1),R)[1], TBP,"valStat"),
 ("J05_okN",      lambda R:(first(rows(R,"meta"),lambda x:True).__setitem__("okN",
                    first(rows(R,"meta"),lambda x:True)["okN"]-1),R)[1], TBP,"ok"),
 ("J06_zero",     lambda R:(first(rows(R,"meta"),lambda x:True).__setitem__("eaMismatch",
                    first(rows(R,"meta"),lambda x:True)["eaMismatch"]+1),R)[1], TBP,"zero"),
 ("J07_romLeg",   lambda R:(first(rows(R,"meta"),lambda x:True).__setitem__("romLeg",
                    first(rows(R,"meta"),lambda x:True)["romLeg"]-1),R)[1], TBP,"romLeg"),
 ("J08_fold",     lambda R:(first(rows(R,"meta"),lambda x:True).__setitem__("foldN",
                    first(rows(R,"meta"),lambda x:True)["foldN"]-1),R)[1], TBP,"fold"),
 ("J09_foldRows", lambda R:(_drop_flag(R),R)[1], TBP,"foldRows"),
 ("J10_sitesN",   lambda R:(_site(R).__setitem__("n",_site(R)["n"]+1),R)[1], TBP,"sitesN"),
 ("J11_sitesRout",lambda R:(_site(R).__setitem__("rout","made_up_routine_0000"),R)[1], TBP,"sitesRout"),
 ("J12_sitesKinds",lambda R:(_kinds_rename(R),R)[1], TBP,"sitesKinds"),
 ("J13_sitesDefs",lambda R:(_defs_rename(R),R)[1], TBP,"sitesDefs"),
 ("J14_sitesVals",lambda R:(_vals_rename(R),R)[1], TBP,"sitesVals"),
 ("J15_romPhys",  lambda R:(_rom_rename_key(R),R)[1], TBP,"romTables"),
 ("J16_romEa",    lambda R:(_rom_ea_rename(R),R)[1], TBP,"romTables"),
 ("J17_ramCells", lambda R:(first(rows(R,"meta"),lambda x:True)["ramCells"].__setitem__("ram@$0316",
                    {"n":1,"kinds":{"mem:ram":1},"defs":{}}),R)[1], TBP,"ramCells"),
 ("J18_unfed",    lambda R:(first(rows(R,"meta"),lambda x:True).__setitem__("unfed",
                    first(rows(R,"meta"),lambda x:True)["unfed"]+1),R)[1], TBP,"unfed"),
 ("J19_pair",     lambda R:(_pair_split(R),R)[1], TBP,"pair"),
 ("J20_idle",     lambda R:(first(rows(R,"meta"),lambda x:True)["writersIdle"].append("made_up_routine_0000"),R)[1], TBP,"writersIdle"),
 ("J21_p98sha",   lambda R:(first(rows(R,"meta"),lambda x:True).__setitem__("p98Sha","0"*64),R)[1], TBP,"p98sha"),
 ("J22_carry",    lambda R:(_carry_tamper(R),R)[1], TBP,"carry"),
 ("J23_winKinds", lambda R:(_into_window(R),R)[1], TBP,"winKinds"),
 ("J24_dropRow",  lambda R:(_drop_row(R),R)[1], TBP,"counts"),
 ("J25_order",    lambda R:(_ks_break(R),R)[1], TBP,"order"),
 ("J26_foldEach", lambda R:(_fold_post(R),R)[1], TBP,"foldEach"),
 ("J27_noop",     lambda R:(first(rows(R,"meta"),lambda x:True)["ring"].__setitem__("noopShell",
                    first(rows(R,"meta"),lambda x:True)["ring"].get("noopShell",0)+1),R)[1], TBP,"noop"),
 ("J28_x98decay", lambda R:(_site_decay_n(R),R)[1], TBP,"x98decay"),
 ("J29_splitRing", lambda R:(_bump(_meta(R)["ring"],"splitEntry"),R)[1], TBP,"split"),
 ("J30_splitDef", lambda R:(_bump(_meta(R),"defEntrySplit"),R)[1], TBP,"split"),
 ("J31_splitFold", lambda R:(_bump(_meta(R),"foldEntrySplit"),R)[1], TBP,"split"),
]
def _meta(R): return rows(R,"meta")[0]
def _drop_flag(R):
    r=first(rows(R,"v"),lambda x:x.get("fold"),2,"一条带 fold 旗标的折半行"); r.pop("fold"); return R
def _site(R,tb=None):
    M=_meta(R); ip=first(rows(R,"v"),lambda x:x["ip"]!="ph$1fd7b",2,"一条玩法写行")["ip"]
    return M["sites"][ip]
def _kinds_rename(R):
    M=_meta(R); ip=first(rows(R,"v"),lambda x:x["kind"]=="imm",2,"一条立即数写行")["ip"]
    k=M["sites"][ip]["kinds"]; n=k.pop("imm"); k["immX"]=n; return R
def _defs_rename(R):
    M=_meta(R); ip=first(rows(R,"v"),lambda x:x["kind"]=="imm",2,"一条立即数写行")["ip"]
    d=M["sites"][ip]["defs"]; key=sorted(d)[0]
    n=d.pop(key); d["ph$09e38 lsr"]=n; return R
def _vals_rename(R):
    M=_meta(R); ip=first(rows(R,"v"),lambda x:x["kind"]=="shift",2,"一条折半写行")["ip"]
    v=M["sites"][ip]["vals"]; k=sorted(v)[0]; n=v.pop(k); v["val:250"]=n; return R
def _rom_rename_key(R):
    M=_meta(R); tabs=M["romTables"]; k=sorted(tabs)[0]; n=tabs.pop(k); tabs["ph$09e38"]=n; return R
def _rom_ea_rename(R):
    M=_meta(R); tabs=M["romTables"]; k=sorted(tabs)[0]; ea=tabs[k]["ea"]; kk=sorted(ea)[0]
    n=ea.pop(kk); ea["ea:$1234"]=n; return R
def _pair_split(R):
    M=_meta(R); M["pairOk"]=M["pairOk"]-1; M["pairBad"]=M["pairBad"]+1; return R
def _carry_tamper(R):
    r=first(rows(R,"v"),lambda x:x["kind"]=="carryIn",1,"一条 carryIn 写行")
    r["en"][r["reg"]]=(r["en"][r["reg"]]+1)&0xff; return R
def _into_window(R):
    r=first(rows(R,"v"),lambda x:x["f"]<3227,2,"窗外一条写行")
    r["f"]=3227; return R
def _ks_break(R):
    k=rows(R,"k"); k[3]["ks"]=9999; return R
def _fold_post(R):
    r=first(rows(R,"v"),lambda x:x["kind"]=="shift",4,"一条折半写行")
    r["post"]=(r["post"]+1)&0xff; return R
def _site_decay_n(R):
    M=_meta(R); M["sites"]["ph$081ce"]["n"]=M["sites"]["ph$081ce"]["n"]+1; return R

# ── 裁剪器侧注入（动 v3 现产流，看 V 闸门）───────────────────────────────────
def _m_meta(R,fn): fn(rows(R,"meta")[0]); return R
c_cases=[
 ("C01_schema",  lambda R:_m_meta(R,lambda M:M.__setitem__("schema","dd2-dist7-stream/v2")), "V1"),
 ("C02_noTr",    lambda R:(_w(R).__setitem__("tr",[]),R)[1], "V4"),
 ("C03_tailBad", lambda R:(_w(R)["tr"].__setitem__(len(_w(R)["tr"])-1,dict(_w(R)["tr"][-1],p="ph$09f30")),R)[1], "V1"),
 ("C04_post",    lambda R:(_w(R).__setitem__("post",(_w(R)["post"]+1)&0xff),R)[1], "V98"),
 ("C05_pre",     lambda R:(_w(R).__setitem__("pre",(_w(R)["pre"]+1)&0xff),R)[1], "V98"),
 ("C06_kd",      lambda R:(_k(R).__setitem__("d",(_k(R)["d"]+1)&0xff),R)[1], "V98"),
 ("C07_romv",    lambda R:(_rom_def_row(R),R)[1], "V4"),
 ("C08_eaY",     lambda R:(_def_row_y(R),R)[1], "V5"),
 ("C09_carry",   lambda R:(_carry_stream(R),R)[1], "V4"),
 ("C10_entryNo", lambda R:(_entry_a1e(R),R)[1], "V4"),
 ("C11_idleDrop",lambda R:_m_meta(R,lambda M:M.__setitem__("writers",[x for x in M["writers"] if not x.startswith("slot_decay")])), "V2"),
 ("C12_bogus",   lambda R:_m_meta(R,lambda M:M["writers"].append("made_up_routine_0000@ph$08000")), "V1"),
 ("C13_caliber", lambda R:_m_meta(R,lambda M:M.__setitem__("valCaliber","")), "V1"),
 ("C14_trAtt",   lambda R:_m_meta(R,lambda M:M.__setitem__("writers",M["writers"]+["x"])), "V1"),
 ("C15_install", lambda R:_m_sum(R,lambda S:S["valRing"].__setitem__("installNoFn",1)), "V1"),
 ("C16_wwrites", lambda R:_m_sum(R,lambda S:S.__setitem__("wWrites",S["wWrites"]+1)), "V1"),
 ("C17_noEn",    lambda R:(_carry_in_row(R).__setitem__("en",None),R)[1], "V7"),
 ("C18_pe",      lambda R:(_rom_pe_swap(R),R)[1], "V6"),
 ("C19_foldA",   lambda R:(_lsr_row_a(R),R)[1], "V4"),
 ("C20_trCut",   lambda R:(_cut_def(R),R)[1], "V4"),
 ("C21_kSlot",   lambda R:(_k(R).__setitem__("s",(_k(R)["s"]+1)%7),R)[1], "V98"),
 ("C22_sumKern", lambda R:_m_sum(R,lambda S:S.__setitem__("kernels",S["kernels"]+1)), "V1"),
 ("C23_splitA1e", lambda R:(_split_entry_a1e(R),R)[1], "V4"),
 ("C24_splitToNoop", lambda R:(_split_to_noop(R),R)[1], "V4"),
 ("C25_splitField", lambda R:_m_sum(R,lambda S:S["valRing"].pop("splitEntry")), "V1"),
 ("C26_noopField", lambda R:_m_sum(R,lambda S:S["valRing"].pop("noopShell")), "V1"),
]
def _m_sum(R,fn): R[-1]=fn(R[-1]) or R[-1]; return R
_stream_cache={}
def _load_stream():
    if "p" not in _stream_cache:
        _stream_cache["p"]=load(SEED)
    return [json.loads(json.dumps(x)) for x in _stream_cache["p"]]
def _w(R): return first(rows(R,"w"),lambda x:x["ip"]!="ph$1fd7b",2,"一条玩法写行")
def _k(R): return first(rows(R,"k"),lambda x:x["d"]>0,2,"一笔 d>0 内核")
def _rom_def_row(R):
    w=first(rows(R,"w"),lambda x:x["ip"]=="ph$08204",1,"一条重开尾（ROM 表读）写行")
    row=first(list(reversed(w["tr"])),lambda x:x["mn"]=="lda" and x["v"]>=0,1,"ROM 表读那行")
    row["v"]=(row["v"]+1)&0xff; return R
def _rom_def_row_pe(R):
    w=first(rows(R,"w"),lambda x:x["ip"]=="ph$08204",1,"一条重开尾写行")
    row=first(list(reversed(w["tr"])),lambda x:x["mn"]=="lda" and x["v"]>=0,1,"ROM 表读那行")
    row["pe"]=row["pe"]+1; return R
def _def_row_x(R):
    w=first(rows(R,"w"),lambda x:x["ip"]=="ph$08204",1,"一条重开尾写行")
    row=first(list(reversed(w["tr"])),lambda x:x["mn"]=="lda" and x["v"]>=0,1,"ROM 表读那行")
    row["x"]=(row["x"]+1)&0xff; return R
def _carry_stream(R):
    w=first(rows(R,"w"),lambda x:x["ip"]=="ph$1fd7b",1,"一条整页填充写行")
    if w.get("en"): w["en"]["a"]=(w["en"]["a"]+1)&0xff
    else: raise SystemExit("C09 需要 en 在位（填充写行）")
    return R
def _carry_row(R):
    return first(rows(R,"w"),lambda x:x["ip"]=="ph$1fd7b",3,"一条整页填充写行")
def _entry_a1e(R):
    w=first(rows(R,"w"),lambda x:x["ip"]=="ph$081ce",1,"一条折半写行")
    er=first(list(reversed(w["tr"])),lambda x:x.get("E"),1,"入口 E 行")
    er.pop("a1e",None); return R
def _lsr_row_a(R):
    w=first(rows(R,"w"),lambda x:x["ip"]=="ph$081ce",1,"一条折半写行")
    lr=first(list(reversed(w["tr"])),lambda x:x["mn"]=="lsr",1,"lsr 那行")
    lr["a"]=(lr["a"]+1)&0xff; return R
def _cut_def(R):
    w=first(rows(R,"w"),lambda x:x["ip"]=="ph$08204",1,"一条重开尾写行")
    idx=[q for q,x in enumerate(w["tr"]) if x["mn"]=="lda"]
    for q in reversed(idx): del w["tr"][q]
    return R

_chan_cache={}
def _chan_v():
    if "v" not in _chan_cache:
        q=os.path.join(D,"A_dist7_val_channel_%s.jsonl"%("tape_"+SEED_BAND))
        _chan_cache["v"]=[r for r in load(q) if r.get("t")=="v"]
    return _chan_cache["v"]
def _stream_w(R,i): return first(rows(R,"w"),lambda x:x["i"]==i,1,"通道件回指的写行 i="+str(i))
def _def_row(R,v):
    w=_stream_w(R,v["i"])
    for row in w["tr"]:
        if row.get("q")==v["def"]["q"]: return row
    raise SystemExit("通道件 def.q 不在种子流 tr 窗口里（案例没牙了，先修靶）")
def _def_row_y(R):
    v=first(_chan_v(),lambda x:x.get("def") and x["def"].get("md")=="B",1,"一笔 abs,Y 的 ROM 表读 def")
    r=_def_row(R,v); r["y"]=(r.get("y",0)+1)&0xff; return R
def _rom_pe_swap(R):
    rom=[x for x in _chan_v() if x.get("kind")=="mem:rom"]
    a=rom[0]; b=first(rom,lambda x:x["post"]!=a["post"],1,"另一笔读数不同的 ROM 表读")
    ra=_def_row(R,a); rb=_def_row(R,b)
    ra["pe"],rb["pe"]=rb["pe"],ra["pe"]; return R
def _carry_in_row(R):
    v=first(_chan_v(),lambda x:x.get("kind")=="carryIn",1,"一笔 carryIn 写")
    return _stream_w(R,v["i"])
def _drop_row(R): del R[2]; return R
def _bump(d,k):
    d[k]=d[k]+1; return d
def _split_fold_w(R):
    """折半写行里，入口 E 行＝壳只跑了入口指令一条就返回的那一笔（play1/advL4 各 1 笔）"""
    for w in rows(R,"w"):
        if w["ip"]!="ph$081ce": continue
        for row in reversed(w.get("tr") or []):
            if row.get("E") and row.get("split") and row.get("a1eSrc")=="shellReturn": return w,row
    raise SystemExit("种子带里没有边界拆分入口的折半样本（案例没牙了，先换种子带）")
def _split_entry_a1e(R):
    w,row=_split_fold_w(R); row.pop("a1e",None); return R
def _split_to_noop(R):
    w,row=_split_fold_w(R); row["noop"]=1; row.pop("split",None); return R

# ── 跑格 ──────────────────────────────────────────────────────────────────────
BASE_TXT=""
res={"BASE":0,"CAUGHT":0,"REGISTER":0,"VACUOUS":0,"THROW":0,"BAD":0}
notes=[]
with tempfile.TemporaryDirectory() as tmp:
    band_dir(os.path.join(tmp,"base"))
    rc,txt=run_judge(os.path.join(tmp,"base"))
    BASE_TXT=txt
    if rc!=0 or "总计 FAIL=0" not in txt:
        print("BASE 不绿，电池拒绝跑：\n"+txt[-2000:]); sys.exit(3)
    res["BASE"]=1; print("BASE 判据全绿（FAIL=0）")
for name,fn,tb,leg in j_cases:
    with tempfile.TemporaryDirectory() as tmp:
        band_dir(os.path.join(tmp,"x"),(tb,fn))
        rc,txt=run_judge(os.path.join(tmp,"x"))
        if rc<0: res["THROW"]+=1; notes.append("%s THROW"%name); continue
        want="[FAIL] %s.%s"%(tb,leg)
        if "Traceback" in txt: res["THROW"]+=1; notes.append("%s THROW"%name); continue
        if want in txt: res["CAUGHT"]+=1
        elif txt==BASE_TXT: res["VACUOUS"]+=1; notes.append("%s VACUOUS（指定腿 %s 没红）"%(name,leg))
        else:
            res["BAD"]+=1
            bad=[l.strip() for l in txt.split("\n") if "[FAIL]" in l][:3]
            notes.append("%s BAD 期望 %s，实际 %s"%(name,want," | ".join(bad)))
for name,fn,leg in c_cases:
    with tempfile.TemporaryDirectory() as tmp:
        S=fn(_load_stream())
        sp=os.path.join(tmp,"stream.jsonl"); save(sp,S)
        rc,txt=run_chan(sp,SEED_BAND,os.path.join(tmp,"chan_out.jsonl"))
        if rc<0 or "Traceback" in txt: res["THROW"]+=1; notes.append("%s THROW %s"%(name,txt[-160:])); continue
        if rc!=0 and ("FAIL "+leg) in txt: res["CAUGHT"]+=1
        elif rc!=0:
            got=[l.strip() for l in txt.split("\n") if l.startswith("FAIL")][:2]
            res["BAD"]+=1; notes.append("%s BAD 期望 %s，实际 %s"%(name,leg," | ".join(got)))
        else: res["BAD"]+=1; notes.append("%s BAD 裁剪器零退出（没抓到）"%name)
# REGISTER：静态腿数据注入打不到
for name,who in [("R01_opcodeTable","V3 操作码穷尽＝静态读 ROM：负责人＝采集器 --selfcheck＋每次跑通道件现算"),
                 ("R02_mnCross","V4b 本表 mn⇄SS.dec mn＝静态读 ROM：负责人同上"),
                 ("R03_streamDeterminism","A/B 两跑逐字节＝runs.sh 第②步负责，本电池不动机器"),
                 ("R04_pairV8","V8 的输入字段（verdict/wI/wPost/wIp）全被 V98 逐行钉住＝数据注入打不到：负责人＝判据 pairPy 的 python 独立复算＋runs.sh 第⑥步")]:
    res["REGISTER"]+=1; notes.append("%s REGISTER：%s"%(name,who))
print("格=%d BASE=%d CAUGHT=%d REGISTER=%d VACUOUS=%d THROW=%d BAD=%d"%(
    sum(res.values()),res["BASE"],res["CAUGHT"],res["REGISTER"],res["VACUOUS"],res["THROW"],res["BAD"]))
for n in notes: print("  "+n)
sys.exit(1 if (res["BAD"] or res["THROW"]) else 0)
