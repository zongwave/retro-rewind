#!/usr/bin/env python3
# P5b44 变异电池：全部走开关（不改文件 ⇒ 无 patch 锚点/sha 还原问题）；各条互不写文件 ⇒ 可并发
# 四类判读：
#   CAUGHT   —— 期望某条判据变红；实跑必须覆盖期望集（多抓只登记，不算失败：一条变异常常同时被多条腿抓到）
#   EMPTY    —— 按设计的构造性空变异：实跑必须与基线逐字节相同，否则"空"这个前提就不成立 ★不计入证据
#   REGISTER —— 摘判据类：★不计入证据，只登记摘掉之后系统变成什么样
#   THROW    —— 加载自检必须抛错（自检有牙）
# ★期望值先由第一轮实跑校准，再逐条回到反汇编／判据定义核对语义，任一条对不上就停下来查，不改期望凑数。
import subprocess,os,re
from concurrent.futures import ThreadPoolExecutor
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
W="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop"
TOOL="tools/loadtrigger_chain.js"
BASE="/tmp/p44/mv_BASE.txt"   # ★电池自己现跑一份未变异基线（不带 --dump-pin）
ARGS=["--tape","tape_long","--frames","6000"]
EXPECT={
 "MB01":("CAUGHT",["--mv-entryret"],{"C2","C2b","C3"},
   "入口返回址低字节 +1 ⇒ jsr 站还原整体挪一字节：普通站点侧未归属、派发口计数、9039 归属三条同时红"),
 "MB02":("CAUGHT",["--mv-ptrplus"],{"C5"},
   "指针复算把表项低字节 +1 ⇒ \"复算≠观测\"必须被体内两条 lda ($29),Y 的实际地址抓到"),
 "MB03":("CAUGHT",["--mv-actclose"],{"C7"},
   "派发激活在 op 读取处就闭合 ⇒ 之后的 jmpi/伪返回落在激活外：未闭合与无激活伪返回必须红"),
 "MB04":("CAUGHT",["--mv-nosite"],{"C2"},
   "装载站点计数不推进 ⇒ 站点合计与入口计数的恒等必须红"),
 "MB05":("CAUGHT",["--mv-badbody"],{"C1"},
   "把 ph$192eb 的期望字节写成 b929 ⇒ 体逐字节自检必须红"),
 "MB06":("CAUGHT",["--mv-badvec"],{"C1"},
   "两张向量表都只数首项 ⇒ 扫描项数≠声明项数必须红"),
 "MB07":("CAUGHT",["--mv-skipbody"],{"C1"},
   "抽掉一条体自检 ⇒ 实跑条数≠声明条数必须红（★这条腿是本批补的：首版没有它，这一档与基线逐字节相同）"),
 "MB08":("CAUGHT",["--mv-siteoff"],{"C1"},
   "声明名册整体挪一字节 ⇒ 扫描名册与声明名册逐项比对必须红"),
 "MB09":("VACUOUS",["--mv-vec30"],set(),
   "开关把低表扫描项数强制成 30；本批把向量表勘正为连续 30 槽后声明本身就是 30 ⇒ 强制值≡声明值"
   "★构造性空变异（不计入证据）：开关写于声明还是 26 的时候，声明勘正后它悄悄失去作用"
   "项数声明这条腿的证人是 MB06；30 槽这个事实的证人是 ROM 逐槽实读＋首出表槽 op=$1e 读到代码字节（文档 §2/§5⑤）"),
 "MB10":("CAUGHT",["--mv-nocoincide"],{"C2"},
   "给同址站 ph$18f18 另挂一个站点观察者 ⇒ 站点合计被重复计入，与\"非派发口入口\"的恒等必须红"),
 "MB11":("CAUGHT",["--mv-stackpeer"],{"C2b"},
   "把激活入口栈槽读数的低字节 +1 ⇒ 栈槽同伴证人必须把每条挂在激活上的装载报成反例"),
 "MB12":("EMPTY",["--mv-unalign"],set(),
   "对齐扫描改逐字节：本 ROM 扫描域内没有字节序列被反汇编成 jsr/jmp $92d5/$9039/$8f18 ⇒ 与基线逐字节相同"
   "★不计入证据（\"对齐扫描防假命中\"这条防线在本批没有证人）"),
 "MB13":("EMPTY",["--mv-textbyte"],set(),
   "站点字节自检改看 dec().text：本批 26 个站点的 text 首段与 bytes 同解 ⇒ 与基线逐字节相同"
   "★不计入证据（口径④\"text 带假操作数\"在这批站点上没被触发）"),
 "MB14":("REGISTER",["--mv-nobank"],set(),"摘入口 bank 证人 ★不计入证据：C4 只能证明\"没观测到第二个 bank\"，摘掉后连这条也没有"),
 "MB15":("REGISTER",["--mv-nosta"],set(),"摘 X 进出守恒 ★不计入证据：摘掉后 txa/pha…pla/tax 的保 X 断言无人验证"),
 "MB16":("REGISTER",["--mv-nowrite"],set(),"摘 $0422/$0423 写入史 ★不计入证据：摘掉后游标最近写手一列全部失去来源"),
 "MB17":("REGISTER",["--mv-nohandler"],set(),"摘 jmpi 落点比对 ★不计入证据：摘掉后 C8 变成\"可核激活=0\"的空判据"),
 "MB18":("REGISTER",["--mv-noclosure"],set(),"摘\"无激活的伪返回\"证人 ★不计入证据：摘掉后配对错乱只留下未闭合一条腿"),
 "MB19":("REGISTER",["--mv-wronly"],set(),"写手反解只认 sta ⇒ 本批应有 inc $0423 一类反解不出 ★若 C9 不红则说明这条腿没牙"),
}
def run_base():   # 未变异基线：同参数、不带 --dump-pin
    p=subprocess.run([NODE,TOOL]+ARGS,cwd=W,capture_output=True,text=True)
    open(BASE,"w").write(p.stdout+("\n---STDERR---\n"+p.stderr if p.stderr else ""))
    assert p.returncode==0 and "[总计]" in p.stdout and "[FAIL]" not in p.stdout, "基线不干净 rc=%d"%p.returncode
def strip_pin(path):   # 交付档首行 PIN[...] 只在 --dump-pin 时打印；比较前两侧同口径剥掉
    raw=open(path,"rb").read().decode("utf-8")
    return "\n".join(l for l in raw.split("\n") if not l.startswith("PIN[")).encode("utf-8")
def fails_of(text):
    return {l.split("]")[1].split()[0] for l in text.split("\n") if l.startswith("[FAIL] ")}
def run(item):
    mid,(kind,args,want,desc)=item
    out="/tmp/p44/mv_%s.txt"%mid
    p=subprocess.run([NODE,TOOL]+ARGS+args,cwd=W,capture_output=True,text=True)
    open(out,"w").write(p.stdout+("\n---STDERR---\n"+p.stderr if p.stderr else ""))
    fails=fails_of(p.stdout)
    pin=("C10" in fails)   # 钉值对拍会跟着一起红：单独登记，不混进判据集
    fails=fails-{"C10"}
    if kind=="THROW":
        return mid,desc,("被抓" if p.returncode!=0 else "★漏抓"),{"rc":p.returncode,"err":(p.stderr or "").strip().split("\n")[0][:160]}," ".join(args)
    if kind=="EMPTY":
        same=strip_pin(out)==strip_pin(BASE)
        v="按设计空变异" if (fails==set() and same) else "★空变异不成立（stdout 与基线不同）"
        return mid,desc,v,{"fails":sorted(fails),"钉红":pin,"stdout==基线":same}," ".join(args)
    if kind=="VACUOUS":
        same=strip_pin(out)==strip_pin(BASE)
        v="构造性空变异（不计入证据）" if (fails==set() and same) else "★声明不是空变异（stdout 与基线不同）"
        return mid,desc,v,{"fails":sorted(fails),"钉红":pin,"stdout==基线":same}," ".join(args)
    if kind=="REGISTER":
        return mid,desc,"只登记（不计入证据）",{"fails":sorted(fails),"钉红":pin}," ".join(args)
    missing=want-fails; extra=fails-want
    v="被抓" if not missing else "★漏抓"
    if extra: v+="（另抓到 "+",".join(sorted(extra))+"）"
    return mid,desc,v,{"missing":sorted(missing),"extra":sorted(extra),"fails":sorted(fails),"钉红":pin}," ".join(args)
run_base()
items=sorted(EXPECT.items())
with ThreadPoolExecutor(max_workers=8) as ex: res=list(ex.map(run,items))
nc=sum(1 for r in res if r[2].startswith("被抓"))
ne=sum(1 for r in res if r[2]=="按设计空变异")
nv=sum(1 for r in res if r[2]=="构造性空变异（不计入证据）")
nr=sum(1 for r in res if r[2]=="只登记（不计入证据）")
nb=sum(1 for r in res if r[2].startswith("★"))
for mid,desc,v,info,args in res:
    print("%s  %-32s args: %s"%(mid,v,args))
    print("      实跑: %s"%(__import__("json").dumps(info,ensure_ascii=False)))
    print("      说明: %s"%desc)
print("[汇总] 总 %d：被抓 %d／按设计空变异 %d／构造性空变异 %d／只登记 %d／★异常 %d"%(len(res),nc,ne,nv,nr,nb))
