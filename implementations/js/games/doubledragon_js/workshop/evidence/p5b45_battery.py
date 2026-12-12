#!/usr/bin/env python3
# P5b45 变异电池：全部走开关（不改文件 ⇒ 无 patch 锚点/sha 还原问题）；各条互不写文件 ⇒ 可并发
# 四类判读：
#   CAUGHT   —— 期望某条判据变红；实跑必须覆盖期望集（多抓只登记，不算失败：一条变异常常同时被多条腿抓到）
#   EMPTY    —— 按设计的构造性空变异：实跑必须与基线逐字节相同，否则"空"这个前提就不成立 ★不计入证据
#   REGISTER —— 摘/放宽判据类：★不计入证据，只登记摘掉之后系统变成什么样
#   THROW    —— 加载自检必须抛错（自检有牙）
# ★期望值先由第一轮实跑校准，再逐条回到反汇编／判据定义核对语义，任一条对不上就停下来查，不改期望凑数。
# ★本批不设置 EMPTY 条目：首版那条 --mv-xlate（"决策之后再取一次 X"）经机械证人（ph$1f444 执行前后
#   X 变化次数＝0/106）确认指向的东西不存在，已连同开关一起删除，而不是留一条注定空转的条目占数。
import subprocess,os
from concurrent.futures import ThreadPoolExecutor
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
W="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop"
TOOL="tools/idx434_forensics.js"
OUT="/tmp/p45g"
BASE=OUT+"/mv_BASE.txt"   # ★电池自己现跑一份未变异基线（不带 --dump-pin）
ARGS=["--tape","tape_long","--frames","6000"]
EXPECT={
 "MB01":("CAUGHT",["--mv-censusonly"],{"C3"},
   "名册换成已发表 census 口径 ⇒ 带内真执行过的 ph$1f4e6 inc $0434（f1478）与 ph$1ee59 sty $0432（f1769）"
   "会被报成名册外写手：★这条腿证明「完整形态名册比 census 全」不只是静态好看"),
 "MB02":("CAUGHT",["--mv-lateidx"],{"C5"},
   "读表证人的索引取样时刻搬到运行末（main 带 $0434 在 f1478 由 0→1）⇒ 106 次样本全部与决策当下的 X 不符"
   "＋A 复算用错表项 ⇒ 读表时刻证人必须红"),
 "MB03":("CAUGHT",["--mv-vcorrupt"],{"C4"},
   "记录仪把写入值或上 0x80（机器分毫未动，只脏读数）⇒ 值域判据必须抓到全部越界笔；"
   "★这条腿补的是 C4 的牙：基线上越界笔数本来就是 0，没有这条变异，C4 的 PASS 谁也没验证过"),
 "MB04":("CAUGHT",["--mv-badopcode"],{"C1","C2"},
   "从差集 opcode 登记表删掉 INC abs ⇒ 自检「差集站必须有 opcode 名」与 C2 同时红"),
 "MB05":("CAUGHT",["--mv-badclamp"],{"C1"},
   "钳位比较的期望立即数写成 #$3（实盘是 #$2）⇒ S4 逐条核对必须红：★这条腿证明 S4 不是恒真自检"),
 "MB06":("CAUGHT",["--mv-tbl32"],{"C8"},
   "表定界换成「读满 32 字节」⇒ 越界读到的代码字节里含 bit4 ⇒ 定界×值域必须红"
   "（正是本批拒绝的那种臆测值域的做法）"),
 "MB07":("CAUGHT",["--mv-dironly"],{"C6"},
   "把 bcs 的 fall 也记成 taken ⇒ 放行次数归零而 inc 站点仍有 1 笔写入 ⇒ 包含关系必须红"),
 "MB13":("CAUGHT",["--mv-badvalue"],{"C9"},
   "把取值来源声明里的常量整体上移（声明 #\$0 对上实盘 #\$5）⇒ S6 逐条反汇编核对必须红；"
   "★这条腿证明「值域 [0,2] 与带无关」那半句话不是手读反汇编读出来的"),
 "MB08":("REGISTER",["--mv-noroster"],set(),
   "摘「写手必须在名册内」判据 ★不计入证据：摘掉后 C3 只剩反解不出与间址许可两条"),
 "MB09":("REGISTER",["--mv-nowatch"],set(),
   "摘逐笔写入史 ★不计入证据：摘掉后 C3/C4 都退化成空判据，名册与值域再无动态对照"),
 "MB10":("REGISTER",["--mv-novalue"],set(),
   "摘值域判据 ★不计入证据：摘掉后「$0434/$0435 恒在 0..2」只剩静态钳位声明一条腿"),
 "MB11":("REGISTER",["--mv-valoff"],set(),
   "值域上界 2→255 ★不计入证据：放宽判据在基线上不产生反例（基线越界 0 笔），"
   "所以这条开关本身不是证人——C4 的证人是 MB03，这里只登记放宽后的样子"),
 "MB12":("REGISTER",["--mv-clampoff"],set(),
   "钳位核对降级成只看 opcode ★不计入证据：本 ROM 上降级后 C1 仍绿，说明它只兜 opcode 漂移；"
   "立即数漂移的证人是 MB05"),
}
def run_base():
    p=subprocess.run([NODE,TOOL]+ARGS,cwd=W,capture_output=True,text=True)
    open(BASE,"w").write(p.stdout+("\n---STDERR---\n"+p.stderr if p.stderr else ""))
    assert p.returncode==0 and "[总计]" in p.stdout and "[FAIL]" not in p.stdout, "基线不干净 rc=%d"%p.returncode
def strip_pin(raw):   # 交付档的 PIN 行只在 --dump-pin 时打印；比较前两侧同口径剥掉
    return "\n".join(l for l in raw.split("\n") if not l.startswith('{"roster"')
                      and not l.startswith("── PIN"))
def fails_of(text):
    return {l.split("]")[1].split()[0] for l in text.split("\n") if l.startswith("[FAIL] ")}
def run(item):
    mid,(kind,args,want,desc)=item
    p=subprocess.run([NODE,TOOL]+ARGS+args,cwd=W,capture_output=True,text=True)
    open(OUT+"/mv_%s.txt"%mid,"w").write(p.stdout+("\n---STDERR---\n"+p.stderr if p.stderr else ""))
    fails=fails_of(p.stdout)
    pinred=("C7" in fails)   # 钉值对拍会跟着一起红：单独登记，不混进判据集
    fails=fails-{"C7"}
    if kind=="THROW":
        return mid,desc,("被抓" if p.returncode!=0 else "★漏抓"),{"rc":p.returncode}," ".join(args)
    if kind in ("EMPTY",):
        same=strip_pin(p.stdout)==strip_pin(open(BASE,encoding="utf-8").read())
        v="按设计空变异" if (fails==set() and same) else "★空变异不成立（stdout 与基线不同）"
        return mid,desc,v,{"fails":sorted(fails),"钉红":pinred,"stdout==基线":same}," ".join(args)
    if kind=="REGISTER":
        return mid,desc,"只登记（不计入证据）",{"fails":sorted(fails),"钉红":pinred}," ".join(args)
    missing=want-fails; extra=fails-want
    v="被抓" if not missing else "★漏抓"
    if extra: v+="（另抓到 "+",".join(sorted(extra))+"）"
    return mid,desc,v,{"missing":sorted(missing),"extra":sorted(extra),"fails":sorted(fails),"钉红":pinred}," ".join(args)
os.makedirs(OUT,exist_ok=True)
run_base()
items=sorted(EXPECT.items())
with ThreadPoolExecutor(max_workers=8) as ex: res=list(ex.map(run,items))
nc=sum(1 for r in res if r[2].startswith("被抓"))
ne=sum(1 for r in res if r[2].startswith("按设计空变异"))
nr=sum(1 for r in res if r[2].startswith("只登记"))
nbad=sum(1 for r in res if r[2].startswith("★"))
for mid,desc,v,info,args in res:
    print("%-6s %-26s %s"%(mid,v,args))
    print("       %s"%(desc,))
    print("       %s"%info)
print("[电池总计] 总 %d 条：被抓 %d／按设计空变异 %d／只登记 %d／异常 %d"%(len(res),nc,ne,nr,nbad))
