#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b70 变异电池：给「流自洽／括号栈式重放／跨批括号恒等／值来源独立复算（ROM 腿）／
RMW 恒等／def 自检硬零／内核计数与消费重放／绝对读数钉档／站级多重集」装牙齿。
口径照 P5b69 电池：变异只改 runDir 里的事件流/pin 副本（绝不改共享工作区已发表件）；
CAUGHT＝红的判据集合与指定集合**完全相等**；want 集合设计阶段先写，跑出偏差逐条归因。
★连带口径：I（PIN_ABS）与 J（PIN_SITE）是兜底网——凡改动带 0 已发表读数的变异都会同时红在
业务判据与 I／J；want 里显式带上。
★射程：只在带 0（P70_BANDS=0）；带 1/2/3 由 runs.sh 逐字节 SAME＋钉档覆盖。
用法: python3 evidence/p5b70_battery.py [基线runDir=/tmp/p70_run]"""
import ast, json, os, shutil, subprocess, sys, tempfile
BASE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p70_run"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WIT = os.path.join(WS, "evidence", "p5b70_witness.py")
BAND = 0
os.environ["P70_BANDS"] = str(BAND)
LABELS = ["A", "B★", "C★", "D★", "E★", "F", "G", "I", "J"]
# 证人报错串一律用不带★的裸标签打头（"B[0] …"），显示名带★只给本电池看
TAGS = [l.replace("★", "") for l in LABELS]
def load(p): return json.load(open(p, encoding="utf-8"))
def save(p, o): json.dump(o, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writl(p, r): open(p, "w", encoding="utf-8").write("\n".join(json.dumps(x, ensure_ascii=False) for x in r) + "\n")
def tag_of(tag):
    """输入＝证人 FAILtags 里的裸标签；映射回显示名（带★），映射不到即 BAD。"""
    for lab, t in zip(LABELS, TAGS):
        if tag == t: return lab
    return "?" + tag
def run(d):
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    out = r.stdout + r.stderr; tags = []
    # 只用 FAILtags（对全量 fails 计数）：FAIL= 只印前 20 条，B 腿一类会刷屏的判据
    # 会把后面的判据挤出窗口——首版因此把 M01 的 C★／I 误读成「没红」。
    if "FAILtags=" in out:
        tail = out.split("FAILtags=", 1)[1].split("\n", 1)[0].strip()
        try: d = ast.literal_eval(tail)
        except Exception: return r.returncode, ["?FAILtags行解析失败"], out
        tags = sorted({tag_of(k) for k in d})
    elif "FAIL=" in out and ast.literal_eval(out.split("FAIL=", 1)[1].split("\n", 1)[0].strip()) == []:
        tags = []
    else:
        tags = ["?证人没打 FAILtags"]
    return r.returncode, tags, out
class NoTeeth(Exception): pass
def ev(d): return readl(os.path.join(d, "b%d.jsonl" % BAND))
def mut(d, fn):
    p = os.path.join(d, "b%d.json" % BAND); e = os.path.join(d, "b%d.jsonl" % BAND)
    o = load(p); L = readl(e); fn(o, L, BAND); save(p, o); writl(e, L)
CASES = []
def case(name, want, fn): CASES.append((name, want, 0, fn))
# M01 删一条 X：笔数账、闭合、跨批总数三红
def m01(o, L, b):
    X=[e for e in L if e["t"]=="X"]
    if len(X)<2: raise NoTeeth("X 不足")
    L.remove(X[0])
case("M01 删一条 X（A 开闭笔数账＋B★ 嵌套开括号/流尾未配对＋C★ 现算总数漂＋I xTot 列；\n       首跑归因：K 事件没动 ⇒ G 不该红，原 want 里的 G 是凭直觉加的）", ["A","B★","C★","I"], m01)
# M02 改一条 X 槽号：只该 B★ 红
def m02(o, L, b):
    X=[e for e in L if e["t"]=="X" and e["chain"]=="C6"]
    X[0]["slot"]=(X[0]["slot"]+1)%7
case("M02 改一条 X 槽号（B★ 同槽弹回）", ["B★"], m02)
# M03 改一条 K 的 d（d>0→0）：内核计数＋ang 消费重放红；I 若钉了 d0/winD0 连带
def m03(o, L, b):
    Ks=[e for e in L if e["t"]=="K" and e["kind"]=="kernel" and e["d"]>0 and e["chain"]]
    if not Ks: raise NoTeeth("无窗内 d>0 K")
    Ks[0]["d"]=0
case("M03 窗内 K 的 d 改 0（G 内核 d0/winD0 现算＋消费重放 ang 漂；\n       首跑归因：I 的 kWinD0 取自 json 发表数，变异只改事件流 ⇒ I 不红，want 去掉 I）", ["G"], m03)
# M04 删一条 K：A 笔数＋G
def m04(o, L, b):
    Ks=[e for e in L if e["t"]=="K" and e["kind"]=="kernel"]
    L.remove(Ks[0])
case("M04 删一条 K（A K 笔数对不上发表 entries＋G 计数与消费；\n       首跑归因：同 M03，kEntries 取发表数 ⇒ I 不红）", ["A","G"], m04)
# M05 改一条 HIT_DEF 写事件的 post：D★ pv/分类复算＋J 多重集＋I hitDef
def m05(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and e.get("cls")=="HIT_DEF" and not e.get("rmwRead")]
    Vs[0]["post"]=(Vs[0]["post"]+1)&0xff
case("M05 HIT_DEF 的 post+1（D★ 分类复算；首跑归因两条：hitDef 钉值取 json 发表数 ⇒ I 不红；"
     "站表 J 腿只比「分类＋消费分布」，不含写入值本身 ⇒ 改 post 不动 J，值级变异归 D★ 逐笔复算管）", ["D★"], m05)
# M06 改 dd.ph 到另一 ROM 站：D★ ROM 字节腿红
def m06(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and e.get("cls")=="HIT_DEF" and e.get("dd") and e["dd"].get("md")=="i"]
    V0=[e for e in Vs if ROMHAS(e["dd"]["ph"])]
    V0[0]["dd"]["ph"]=(V0[0]["dd"]["ph"]+1)
def ROMHAS(ph): return 0<=ph<0x40000
case("M06 dd.ph 挪一字节（D★ ROM 字节 mn/模式对不上）", ["D★"], m06)
# M07 改登记 pv：D★ pv 复算红（dd 现场没动）
def m07(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and e.get("cls")=="HIT_DEF" and e.get("dd")]
    Vs[0]["pv"]=(Vs[0]["pv"]+3)&0xff
case("M07 登记 pv 漂移（D★ pv 复算＋分类复算）", ["D★"], m07)
# M08 RAM 操作数 ov 漂移：D★ pv 复算红
def m08(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and e.get("cls")=="HIT_DEF" and e.get("dd")
        and e["dd"].get("eaData") is not None and e["dd"]["eaData"]<0x8000]
    if not Vs: raise NoTeeth("无 RAM 操作数样本")
    Vs[0]["dd"]["ov"]=(Vs[0]["dd"]["ov"]+5)&0xff
case("M08 RAM 操作数 ov 漂移（D★ pv 复算）", ["D★"], m08)
# M09 RMW 事件 pre 漂移：E★ 恒等红
def m09(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and e.get("rmwRead")]
    if not Vs: raise NoTeeth("无 RMW 回写事件")
    Vs[0]["pre"]=(Vs[0]["pre"]+1)&0xff
case("M09 RMW 回写事件 pre 漂移（E★ post==pre）", ["E★"], m09)
# M10 改一条 consumed：G 重放红
def m10(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and not e.get("rmwRead") and e.get("consumed")=="K"]
    Vs[0]["consumed"]="R"
case("M10 consumed K→R（G 逐笔消费重放）", ["G"], m10)
# M11 删一条 R：消费重放漂移
def m11(o, L, b):
    Rs=[e for e in L if e["t"]=="R"]
    L.remove(Rs[0])
case("M11 删一条 R（G 消费重放 O/R 漂移＋I rTot 列——rTot 由事件流现算，是流规模本身的钉子）", ["G","I"], m11)
# M12 meta.windows.nmiInside 手改：C★ 跨批红
def m12(o, L, b):
    o["meta"]["windows"]["nmiInside"]+=1
case("M12 nmiInside 手改（C★ 跨批恒等）", ["C★"], m12)
# M13 def.bad 手改非零：F 红
def m13(o, L, b): o["def"]["bad"]=1
case("M13 defBad 手改（F 硬零）", ["F"], m13)
# M14 kernel.winD0 手改：G 红（K 现算对不上）
def m14(o, L, b): o["kernel"]["winD0"]+=1
case("M14 kernel.winD0 手改（G K 现算对不上发表数＋I 钉档：改发表数必然撞钉）", ["G","I"], m14)
# M15 siteRows 一格 cls 计数改：J 站级对账红
def m15(o, L, b):
    r=o["siteRows"][0]
    ks=list(r["cls"].keys()); r["cls"][ks[0]]=r["cls"][ks[0]]+1
case("M15 站级 cls 计数手改（J 工具 vs 现算）", ["J"], m15)
# M16 writes.all 手改：A 笔数账红
def m16(o, L, b): o["writes"]["all"]+=1
case("M16 writes.all 手改（A V 笔数对不上发表数＋I vAll 列撞钉）", ["A","I"], m16)
# M17 V 事件 win 旗标翻转：A win 现算＋J winLd
def m17(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and not e.get("rmwRead")]
    Vs[0]["win"]=1-Vs[0]["win"]
case("M17 V win 旗标翻转（A 现算＋J winLd＋G?不涉及）", ["A","J"], m17)
# M18 dd 置 null 但 cls 保持 HIT_DEF：D★ 该红
def m18(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and e.get("cls")=="HIT_DEF" and e.get("dd")]
    Vs[0]["dd"]=None
case("M18 HIT_DEF 去掉 dd（D★ 无 dd 报错）", ["D★"], m18)
# M19 复制一条 V 事件（同 s）：A s 重复红
def m19(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and not e.get("rmwRead")]
    L.append(dict(Vs[0]))
case("M19 复制一条 V（A s 重复＋账目）", ["A"], m19)
# M20 V 的 fam 字段改成 ang：G pending 错槽＋J 站 fam 键红
def m20(o, L, b):
    Vs=[e for e in L if e["t"]=="V" and not e.get("rmwRead") and e["fam"]=="dist"]
    Vs[0]["fam"]="ang"
case("M20 fam dist→ang（G 消费重放错槽；\n       首跑归因：站表 fam 列口径＝首见家族，且变址写站天然跨族（ph$1fd7b 同写 ang＋dist），\n       改一笔 fam 不改首见事件 ⇒ J 判不出，J 腿只保留「工具登记的族必须真出现过」这条弱口径）", ["G"], m20)
# ── 主流程 ───────────────────────────────────────────────────────────────────
results=[]
SEQ=[0]
def fresh(tmp):
    # 每条变异都要一份干净的 runDir；同一个 TemporaryDirectory 里逐条递增目录名，
    # 不复用同名目录（首版复用 tmp/run ⇒ 第二条起 copytree 撞已存在目录直接崩）
    SEQ[0]+=1
    d=os.path.join(tmp,"run%d"%SEQ[0]); shutil.copytree(BASE,d)
    for f in os.listdir(d):
        if f.endswith((".time",".clean")): os.remove(os.path.join(d,f))
    return d
# BASE
with tempfile.TemporaryDirectory() as tmp:
    d=fresh(tmp); rc,tags,out=run(d)
    results.append(("BASE 基线（应全绿）","-",0,tags,rc))
    for name,want,_,fn in CASES:
        d=fresh(tmp)
        try: mut(d,fn)
        except NoTeeth as ex:
            results.append((name,want,"VACUOUS",["(%s)"%ex],0)); continue
        rc,tags,out=run(d)
        if tags==sorted(want): st="CAUGHT"
        elif any(t.startswith("?") for t in tags): st="BAD"
        elif tags: st="RED"
        else: st="BAD"   # 应红全绿
        results.append((name,want,st,tags,rc))
tot={"BASE":0,"CAUGHT":0,"RED":0,"REGISTER":0,"VACUOUS":0,"BAD":0}
for name,want,st,tags,rc in results:
    key="BASE" if want=="-" else st
    tot[key]=tot.get(key,0)+1
    print("%-8s %-64s want=%s got=%s"%(key,name,want,tags))
print("TOTAL", tot)
print("电池红在判据集合≠指定集合的条目数=", tot["RED"]+tot["BAD"])
sys.exit(1 if (tot["RED"]+tot["BAD"])>0 else 0)
