#!/usr/bin/env python3
# P5b50 变异电池：验 tickframe_forensics.js 的十一条判据各自有没有牙。
# 全部走开关不改文件 ⇒ 无 sha 还原问题。分类＝CAUGHT｜THROW｜REGISTER（摘判据／降级，只登记）
# ｜VACUOUS（构造性空变异＝判据 verdict 向量与基线相同，不计证据）｜BAD（与预期不符＝电池自身要修）。
# 判脏只认行首 [FAIL]；rc≠0 但没有 [FAIL] 行＝抛异常，单列（崩溃不是证据）。
# VACUOUS 的机械判据＝比较「判据 verdict 向量」（tag+id），不比原始字节（P5b47 教训）。
#
# ★预期集合写在跑之前。逐条理由（判据 id 见工具）：
#   BA01 badbyte   站点首字节自检在采样开始前 ⇒ 启动即抛 ⇒ THROW
#   BA02 badlog    tb 的 logical 址换镜像址 $bc43 ⇒ tb 站零事件：
#                    C0「链上六站各自全带>0」红；tb 不⇒窗口永不打开⇒entry 全部成杂散⇒C2 红；
#                    直方 tb=0 与 P5b49 已发表不等⇒C5a 红；窗内 raw tb=0 vs schedWin 787⇒C5b 红。
#                    C4a 因 TICK=0 判空降 OBS（两条恒等在空 tick 集上是 0=0，不作证）；
#                    C4b 因同栈深=0 本就 OBS；C1 两窗都取同一份 tb 集合⇒0==0 仍绿＝这条腿弱，登记。
#   BA03 tbfall    entry/jmp 直方改按 tb 算⇒只伤 C5a（原始计数腿 C5b 不看直方）
#   BA04 rtonly    jmpNet 直方含 rti 复入⇒C5a 红；C1 比的是同一变量的窗内 n 与已发表帧范围 n，
#                     mutated n=790 vs 787 ⇒ C1 也红〔首跑 BAD：原预期漏 C1，属预期过窄〕
#   BA05 nocross   摘跨批读数⇒C1/C3b/C5a/C5b 一并降 OBS、无一红 ⇒ REGISTER
#   BA06 boundoff  帧结束落点不记⇒C6 覆盖红；C4a/C4b 无判可下降 OBS ⇒ REGISTER
#   BA07 dropscan  scan 站归零⇒C0 存活判据红＋C5b 原始计数红＋C7 红
#                    〔首跑 BAD：红集里多出 C5a＝schedWin 那条腿当时还重复挂在 C5a 布尔式里，
#                    两条判据共证一件事⇒归因糊；把该腿从 C5a 摘掉（消息行照打，基线字节不变）〕
#   BA08 dropentry 每 64 条 entry 丢一条⇒窗口不关⇒下个 tb 撞开着的窗＝嵌套⇒C2 红；
#                    窗内 entry 直方 n 少 12⇒C5a 红；C5b 只对照 tb/jmp/scan（schedWin 没有 entry
#                    字段）⇒不红；两条恒等在剩下的闭合 tick 上仍成立⇒C4a 不红
#                    〔首跑 BAD：变异自身没牙——首版按全局 seq%64 跳，903 条 entry 只丢到 2 条且
#                      两条都在 f<3227 的窗外，计数侧一动不动；改成按 entry 自己的序号跳〕
#   BA09 noends2   丢相位 jmp 的帧结束笔⇒Σdj=2 vs 0 且 Σd=12 vs 10⇒只伤 C4a
#   BA10 stopshift 带 0：开窗落点 12 笔全异栈深⇒C4b 本就 OBS⇒预期 VACUOUS（该腿在带 0 无正样本）
#   BA11 pcfree    带 0：同上，摘掉的腿本就没判⇒预期 VACUOUS
#   BA12 stopshift 带 3：同栈深正样本=2（$8000 边界、$fc49 边界各一笔）⇒落点前移一帧应出闭集⇒C4b 红
#   BA13 pcfree    带 3：摘检验但世界没坏⇒全绿＝登记「C4b 可被单独摘牙」
#   BA14 摘牙对     带 3 stopshift+pcfree：C4b 摘掉后应回到基线全绿⇒登记 C4b 是 stopshift 的唯一证人
#   BA15 带 1 基线  C1/C5a 按设计 OBS（窗口≠已发表窗口）⇒FAIL=0
#   BA16 带 1 badlog C5a 本就 OBS 不会红⇒红={C0,C2,C5b}；C4a/C4b 降 OBS⇒登记
#   BA17 带 1 dropscan 与 BA07 同型⇒红={C0,C5b,C7}（证明这三条腿不吃跨批读数）
import subprocess,sys,os
from concurrent.futures import ThreadPoolExecutor
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL="tools/tickframe_forensics.js"
BAND={"X":["--band","0"],"M":["--band","1"],"B":["--band","3"]}
X={"C4b"}; M={"C1","C5a"}; B={"C1","C5a"}
# (id, band, flags, kind, 预期红集, 预期 OBS 集〔None=与基线同〕)
CASES=[("BA01","X","--mv-badbyte","THROW",set(),None),
       ("BA02","X","--mv-badlog","CAUGHT",{"C0","C2","C5a","C5b"},{"C4a","C4b"}),
       ("BA03","X","--mv-tbfall","CAUGHT",{"C5a"},X),
       ("BA04","X","--mv-rtonly","CAUGHT",{"C1","C5a"},X),
       ("BA05","X","--mv-nocross","REGISTER",set(),{"C1","C3b","C5a","C5b","C4b"}),
       ("BA06","X","--mv-boundoff","REGISTER",{"C6"},{"C4a","C4b"}),
       ("BA07","X","--mv-dropscan","CAUGHT",{"C0","C5b","C7"},X),
       ("BA08","X","--mv-dropentry","CAUGHT",{"C2","C5a"},X),
       ("BA09","X","--mv-noends2","CAUGHT",{"C4a"},X),
       ("BA10","X","--mv-stopshift","VACUOUS",set(),X),
       ("BA11","X","--mv-pcfree","VACUOUS",set(),X),
       ("BA12","B","--mv-stopshift","CAUGHT",{"C4b"},B),
       ("BA13","B","--mv-pcfree","REGISTER",set(),B),
       ("BA14","B","--mv-stopshift --mv-pcfree","REGISTER",set(),B),
       ("BA15","M","","BASE",set(),M),
       ("BA16","M","--mv-badlog","CAUGHT",{"C0","C2","C5b"},{"C1","C4a","C4b","C5a"}),
       ("BA17","M","--mv-dropscan","CAUGHT",{"C0","C5b","C7"},M)]
BASEOBS={"X":X,"M":M,"B":B}
def run(args):
    p=subprocess.run([NODE,TOOL]+args,capture_output=True,text=True,timeout=3000,cwd=os.getcwd())
    return p.returncode,p.stdout,p.stderr
def line_id(l):
    body=l.split("]",1)[1]
    return body.split()[0].strip()
def sets_of(out):
    red,set_={},set()
    for l in out.splitlines():
        t=l.strip()
        if t.startswith("[FAIL]"): red[line_id(t)]=t
        elif t.startswith("[OBS]"): set_.add(line_id(t))
        elif t.startswith("[PASS]"): pass
    return set(red),set_
def vec(out):   # 判据 verdict 向量＝tag+id（不比消息字节，措辞改动能被看见但不算变异效应）
    return [t.split("]")[0]+"] "+line_id(t) for t in
            [l.strip() for l in out.splitlines() if l.strip().startswith(("[PASS]","[FAIL]","[OBS]"))
             and "钉值对拍" not in l]]
base={}
with ThreadPoolExecutor(max_workers=3) as ex:
    fut={k:ex.submit(run,BAND[k]) for k in BAND}
    for k,(rc,out,err) in ((k,f.result()) for k,f in fut.items()):
        r,o=sets_of(out)
        assert rc==0 and not r, "基线 %s 不干净 rc=%d 红=%s\n%s%s"%(k,rc,sorted(r),out,err)
        assert o==BASEOBS[k], "基线 %s 的 OBS 集=%s 与电池写死的 %s 不符"%(k,sorted(o),sorted(BASEOBS[k]))
        base[k]=(out,o)
out_lines=[]
res={}
def one(case):
    cid,b,flag,kind,ered,eobs=case
    rc,out,err=run(BAND[b]+flag.split())
    r,o=sets_of(out)
    eo=BASEOBS[b] if eobs is None else eobs
    if kind=="THROW":
        v="THROW" if (rc!=0 and "Error" in err and not out.strip()) else "BAD:rc=%d"%rc
    elif kind in ("CAUGHT","BASE"):
        v="CAUGHT" if (rc==(1 if kind=="CAUGHT" else 0) and r==ered and o==eo) \
          else "BAD:rc=%d 红=%s(预%s) OBS=%s(预%s)"%(rc,sorted(r),sorted(ered),sorted(o),sorted(eo))
    elif kind=="REGISTER":
        v="REGISTER" if (r==ered and o==eo) else "BAD:rc=%d 红=%s(预%s) OBS=%s(预%s)"%(
          rc,sorted(r),sorted(ered),sorted(o),sorted(eo))
    elif kind=="VACUOUS":
        v="VACUOUS" if (vec(out)==vec(base[b][0]) and rc==0) else "BAD:非空变异 rc=%d 红=%s"%(rc,sorted(r))
    return cid,(v if v.startswith("BAD") else kind),rc,out,err,v
with ThreadPoolExecutor(max_workers=6) as ex:
    got=list(ex.map(one,CASES))
n={"CAUGHT":0,"THROW":0,"REGISTER":0,"VACUOUS":0,"BASE":0,"BAD":0}
for cid,v,rc,out,err,_ in sorted(got):
    n["BAD" if v.startswith("BAD") else v]+=1
    out_lines.append("%s %-8s rc=%d %s"%(cid,v,rc,_ if v.startswith("BAD") else ""))
    if v.startswith("BAD"): out_lines.append(out)
print("\n".join(out_lines))
print("电池总计 "+"/".join("%s=%d"%(k,n[k]) for k in ["CAUGHT","THROW","REGISTER","VACUOUS","BASE","BAD"]))
sys.exit(1 if n["BAD"] else 0)
