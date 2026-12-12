#!/usr/bin/env python3
# P5b46 变异电池（量具＝tools/censusdiff_static.js，纯静态 ⇒ 每条秒级；各条互不写文件 ⇒ 可并发）
# 四类判读：
#   CAUGHT   —— 期望某条判据变红；实跑必须覆盖期望集（多抓只登记，不算失败）
#   REGISTER —— 摘／降判据类：★不计入证据，只登记摘掉之后系统变成什么样
#   THROW    —— 加载期自检必须抛错（开关指向不存在的东西 ⇒ 不许静默退化成空操作）
# ★本批不设 EMPTY（构造性空变异）条目：理由同 P5b45——不拿注定与基线相同的断言占证据数。
# ★期望集先由实跑校准，再逐条回到判据定义核对语义；对不上就停下来查，不改期望凑数。
import subprocess,os
from concurrent.futures import ThreadPoolExecutor
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
W="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop"
TOOL="tools/censusdiff_static.js"
OUT="/tmp/p46/bat"
os.makedirs(OUT,exist_ok=True)
BASELINE_SRC="evidence/p5b46_decayreach_static_F_pre.js"   # ★冻结件，不依赖 git HEAD
COMMON=["--baseline-src",BASELINE_SRC]
EXPECT={
 "BA01":("CAUGHT",["--expect=fixed","--mv-add1c"],{"C1","C4","C7"},
   "把旧表那条假形态 0x1c（解码器＝nop $xxxx,X）塞回当前表 ⇒ [S1] 判出非写条目（C1）＋本地复刻比真实\n"
   "   census() 多出 8 条站点（C4）＋假形态站点判据红（C7）。★这条同时证明「回改删掉的那条错标签真的\n"
   "   在做事」：它不是死条目，回改前在审计地址集上实打实产出 $003c 5 条＋$000e 3 条站点"),
 "BA02":("CAUGHT",["--expect=fixed","--mv-mislabel","0x8e"],{"C1","C4"},
   "只改 0x8e 的 mn/md 声明、匹配地址不变 ⇒ C1 抓到「声明与解码器不符」；C4 同时抓到——站点身份键里含\n"
   "   mn，复刻侧记成 STA abs 而真实 census() 仍记 STX abs ⇒ 等式核对确实比到 mn 这一维"),
 "BA03":("CAUGHT",["--expect=fixed","--mv-dropop","0xee"],{"C3"},
   "建议表摘掉 INC abs ⇒ $0423(+16)/$00f1(+3)/$0434(+2)/$0435(+3)/$0422(+1) 的已证对齐计数与 P5b45 已交付\n"
   "   读数不再相等 ⇒ 交叉验证这条腿有牙"),
 "BA04":("CAUGHT",["--expect=fixed","--mv-dropop","0x8c"],{"C3"},
   "建议表摘掉 STY abs ⇒ 打的是另一批地址（$003d/$0432/$0433）⇒ 与 BA03 不共用站点，两条分开立"),
 "BA05":("CAUGHT",["--expect=unfixed"],{"C1"},
   "回改完成后仍声明 unfixed ⇒ 声明与实测矛盾必须红（状态由 --expect 显式声明、工具核对，不靠读输出猜）"),
 "BA06":("REGISTER",["--expect=fixed","--mv-nobaseline"],set(),
   "摘基线 ★不计入证据：C6 降 OBS，同时 [S5] 的 census 侧变成拿新表去比 P5b45 的旧表读数 ⇒ C3 也红。\n"
   "   登记意义＝「喂基线」不只是让 C6 有东西可判，C3 的 census 侧也全靠它"),
 "BA10":("REGISTER",["--expect=fixed","--mv-nop45"],set(),
   "摘掉与 P5b45 已交付读数的交叉验证 ★不计入证据：摘后 6/6 PASS＋1 OBS，量具仍然全绿——说明 C3 是唯一\n"
   "   把量具钉在历史读数上的腿，摘掉后没有别的判据能替代它"),
 "BA07":("THROW",["--expect=bogus"],set(),
   "--expect 取未知值 ⇒ 必须抛错（静默退化成默认值等于声明形同未声明：首版就栽在 --expect=xxx 没被读到）"),
 "BA08":("THROW",["--mv-dropop","0x00"],set(),
   "建议表里没有 0x00 ⇒ 必须抛错，不许静默空转（构造性空变异的源头）"),
 "BA09":("THROW",["--mv-mislabel","0x00"],set(),
   "当前表里没有 0x00 ⇒ 必须抛错"),
}
def redset(text):
    return {ln.split()[1] for ln in text.splitlines() if ln.startswith("[FAIL]")}
def run(job):
    bid,(kind,args,want,why)=job
    p=subprocess.run([NODE,TOOL]+COMMON+args,cwd=W,capture_output=True,text=True)
    with open(os.path.join(OUT,bid+".txt"),"w",encoding="utf-8") as f:
        f.write(p.stdout+(("\n--stderr--\n"+p.stderr) if p.stderr.strip() else ""))
    got=redset(p.stdout); threw=(p.returncode!=0 and "Error" in (p.stderr+p.stdout))
    tot=[l for l in p.stdout.splitlines() if l.startswith("[总计]")]
    tot=tot[0] if tot else "（无总计行）"
    if kind=="CAUGHT":
        ok=want.issubset(got); extra=sorted(got-want)
        note="期望红="+",".join(sorted(want))+"　实跑红="+(",".join(sorted(got)) or "（无）")+(("　多红(登记)="+",".join(extra)) if extra else "")
        verdict="被抓" if ok else "★漏抓"
    elif kind=="THROW":
        ok=threw; verdict="抛错" if ok else "★未抛错"
        _el=[l for l in p.stderr.splitlines() if "Error" in l]
        note="rc="+str(p.returncode)+"　"+((_el or ["（stderr 里没有 Error 行）"])[0][:140])
    else:
        ok=None; verdict="只登记"
        note="rc="+str(p.returncode)+"　红="+(",".join(sorted(got)) or "（无）")+"　"+tot
    return bid,kind,verdict,ok,note
rows=[]
with ThreadPoolExecutor(max_workers=6) as ex:
    for r in ex.map(run,sorted(EXPECT.items())): rows.append(r)
print("== P5b46 变异电池（量具＝censusdiff_static）==")
nc=sum(1 for k in EXPECT.values() if k[0]=="CAUGHT"); nt=sum(1 for k in EXPECT.values() if k[0]=="THROW")
n_caught=n_throw=n_reg=n_bad=0
for bid,kind,verdict,ok,note in rows:
    if kind=="CAUGHT": n_caught+=(1 if ok else 0)
    elif kind=="THROW": n_throw+=(1 if ok else 0)
    else: n_reg+=1
    if ok is False: n_bad+=1
    print("["+bid+"] "+kind+"　"+verdict+("" if ok or ok is None else "　★不符合预期"))
    for ln in note.splitlines(): print("      "+ln)
print("[总计] CAUGHT 被抓 "+str(n_caught)+"/"+str(nc)+"　THROW "+str(n_throw)+"/"+str(nt)
      +"　REGISTER 只登记 "+str(n_reg)+"　不符合预期 "+str(n_bad))
