#!/usr/bin/env python3
# P5b43 变异电池 v2：全部走开关（不改文件 ⇒ 无 patch 锚点/sha 还原问题）；各条互不写文件 ⇒ 可并发
# 三类判读：
#   CAUGHT   —— 期望某条判据变红；实跑必须覆盖期望集（多抓只登记，不算失败：一条变异常常同时被多条腿抓到）
#   EMPTY    —— 按设计的构造性空变异：实跑必须与基线逐字节相同，否则"空"这个前提就不成立
#   REGISTER —— 摘判据类：★不计入证据，只登记摘掉之后系统变成什么样（P5b42 教训：摘判据条必须与正向条配对着读）
# ★期望值先由第一轮实跑校准，再逐条回到反汇编／判据定义核对语义，任一条对不上就停下来查，不改期望凑数。
import subprocess,os,re,json,sys
from concurrent.futures import ThreadPoolExecutor
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
W="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop"
TOOL="tools/station_guard.js"
BASE="/tmp/p5b43C/main_a.txt"   # 基线 stdout（Round C 交付档）
EXPECT={
 "MA01" : ("CAUGHT",["--mv-dir"], {"C3b","C4"}, "走向恒记 taken：fall 侧全归零 ⇒ 走向钉与断点钉都必须红"),
 "MA02" : ("CAUGHT",["--mv-breakpoint"], {"C4"}, "断点取最后一条未满足 ⇒ 断点钉必须红"),
 "MA03" : ("CAUGHT",["--mv-nobit"], {"C5"}, "位『写后为 1』恒假 ⇒ 门控位读数钉必须红"),
 "MA04" : ("CAUGHT",["--mv-escape"], {"C2","C4"}, "escape 侧当到达：边按错的一侧走 ⇒ 路径线性检查（落点越界／边上另有分支）必红，断点定位取的方向也错 ⇒ C4 必红；★C3b 按设计保持绿——走向是按 (ph,side) 计数的，与 need/esc 取哪一侧无关，首轮实跑正是 C3b 绿、C2 红，期望据此校正（不是拿实跑凑期望：C3b 绿有明确的机制解释）"),
 "MA05" : ("CAUGHT",["--mv-census1"], {"C8"}, "静态名册只数已证对齐站 ⇒ 名册钉必须红"),
 "MA06" : ("CAUGHT",["--mv-drop-decl","1f3fd"], {"C2"}, "删掉 R3 的恒取分支声明 ⇒ 路径线性检查必须抓到（造出对象）"),
 "MA07" : ("CAUGHT",["--mv-drop-decl","194aa"], {"C2"}, "删掉 R1 的 bpl 声明 ⇒ 同上"),
 "MA08" : ("CAUGHT",["--mv-wronly"], {"C6"}, "写手反解只认 sta ⇒ 必须造出『反解不出写手』"),
 "MA09" : ("THROW", ["--mv-badsta"], set(), "站点 sta 期望地址写错 ⇒ 加载自检必须抛错（自检有牙）"),
 "MA10" : ("CAUGHT",["--poke-s1-station","--mv-nostation"], {"C9"}, "干预造出到站后摘掉站点计数 ⇒ 干预到站钉必须红（造出对象＋摘判据）"),
 "MA11" : ("CAUGHT",["--poke-s1-station","--mv-pokeafter"], {"C9"}, "注入点后移到分支之后：到站**次数不变**（仍 1 次），但首帧从 f3246 挪到 f3232 ⇒ 靠 C9 的**首帧钉**才抓得住（首轮实跑证明只钉多重集的 C9 对这类变异没有牙，据此给 C9 加 first）"),
 "MA12" : ("EMPTY", ["--mv-nostation"], set(), "基线摘站点计数＝构造性空变异（基线本就 0 次到站）★不计入证据"),
 "MA13" : ("EMPTY", ["--mv-pathwalk"], set(), "基线关路径线性检查＝空变异（边上本无分支）★不计入证据，与 MA06/07 配对读"),
 "MA14" : ("REGISTER",["--mv-nogate"], set(), "基线摘掉门控写入史采集 ★不计入证据，与 MA03/08 配对读"),
}
def fails_of(text):
    tail=[l for l in text.strip().split("\n") if l.startswith("[总计]")]
    if not tail: return None
    m=re.search(r"失败=(.+)$",tail[-1])
    if "失败=" not in tail[-1]: return set()
    return {tok.strip().split()[0] for tok in m.group(1).split("|")}
def run(item):
    mid,(kind,args,want,desc)=item
    out="/tmp/p5b43_mv_%s.txt"%mid
    p=subprocess.run([NODE,TOOL,"--frames","6000"]+args,cwd=W,capture_output=True,text=True)
    open(out,"w").write(p.stdout+("\n---STDERR---\n"+p.stderr if p.stderr else ""))
    fails=fails_of(p.stdout)
    if kind=="THROW":
        ok=(p.returncode!=0)
        return mid,desc,("被抓" if ok else "★漏抓"),{"rc":p.returncode,"stderr":(p.stderr or "").strip().split("\n")[0][:160]}," ".join(args)
    if kind=="EMPTY":
        same=os.path.exists(out) and os.path.exists(BASE) and open(out,"rb").read()==open(BASE,"rb").read()
        v="按设计空变异" if (fails==set() and same) else "★空变异不成立（stdout 与基线不同）"
        return mid,desc,v,{"fails":sorted(fails or []),"stdout==基线":same}," ".join(args)
    if kind=="REGISTER":
        return mid,desc,"只登记（不计入证据）",{"fails":sorted(fails or [])}," ".join(args)
    if fails is None: return mid,desc,"★崩/无判据行",{"rc":p.returncode,"head":p.stdout[:200]}," ".join(args)
    missing=want-fails; extra=fails-want
    v="被抓" if not missing else "★漏抓"
    if extra: v+="（另抓到 "+",".join(sorted(extra))+"）"
    return mid,desc,v,{"missing":sorted(missing),"extra":sorted(extra),"fails":sorted(fails)}," ".join(args)
items=sorted(EXPECT.items())
with ThreadPoolExecutor(max_workers=8) as ex: res=list(ex.map(run,items))
nc=sum(1 for r in res if r[2]=="被抓" or r[2].startswith("被抓（"))
ne=sum(1 for r in res if r[2]=="按设计空变异")
nr=sum(1 for r in res if r[2]=="只登记（不计入证据）")
nb=sum(1 for r in res if r[2].startswith("★"))
for mid,desc,verdict,got,args in res:
    print("%-5s %-28s args: %s\n      实跑: %s\n      说明: %s"%(mid,verdict,args,json.dumps(got,ensure_ascii=False),desc))
print("[电池总计] 被抓 %d ／ 按设计空变异 %d ／ 只登记 %d ／ 异常 %d"%(nc,ne,nr,nb))
sys.exit(1 if nb else 0)
