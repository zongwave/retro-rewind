#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b108 变异电池：tools/p108_cmpup_channel.js 的闸 G1/G2/G3/G5/G6/G7 有没有牙＋三条正对照。
  CAUGHT＝退出码≠0 且首条 FAIL 是期望闸；VACUOUS＝退出码 0（没牙）；BAD＝红在别的闸。
  突变两条通道：① 改流件副本（输入侧，按**事件序号**精确命中一笔，不用文件行号）
               ② 改工具副本（判据位／答案钉）。
  正对照（"两边都对得上"的证人须配成正对照）：
    CTL-off  第 0 层解码位从 r1p-2 退回 r1p-3 ⇒ jsr 类必须塌光（本批勘正的偏移在承重）；
    CTL-bank 往 tgtPhys 注入 P5b108 旧块回绕式 ⇒ 必须逐字复现旧表读数（P5b109 勘正在承重）；
    CTL-wrap wrap 归属位从 r1p-2 挪到 r1p+40 ⇒ wrap 类必须掉进 wrap-unowned（段表位在承重）。
  stdout 遮罩跑批目录。
用法: python3 evidence/p108_battery.py [--dir=/tmp/p108_batt] [--stream <A.play1 流>]
"""
import argparse, json, os, re, subprocess, sys
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p108_batt")
ap.add_argument("--stream",default="")
DR=os.path.abspath(ap.parse_args().dir); os.makedirs(DR,exist_ok=True)
CH=os.path.join(WS,"tools","p108_cmpup_channel.js")
ST=os.path.join(WS,"tools","p108_cmp_upstream_stream.js")
STREAM=ap.parse_args().stream or os.path.join(DR,"A.tape_play1.jsonl")
if not os.path.exists(STREAM):
    p=subprocess.run(["node",ST,"--tape","tape_play1","--frames","6000","--out",STREAM],capture_output=True,text=True,cwd=WS)
    if p.returncode!=0: raise SystemExit("FAIL 流现产不出："+(p.stdout+p.stderr)[-200:])
def run(tool=None,stream=None,out="out.jsonl"):
    p=subprocess.run(["node",tool or CH,"--from",stream or STREAM,"--out",os.path.join(DR,out)],capture_output=True,text=True,cwd=WS)
    return p.returncode,(p.stdout+p.stderr).replace(DR,"DIR"),os.path.join(DR,out)
def first_fail(t):
    for ln in t.splitlines():
        if ln.startswith("FAIL "): return ln.split("：")[0][5:]
    return None
def stream_mut(name,f):
    """f(row, ev_i)：ev_i 只对 t=="c" 的事件计数，其余为 None（精确命中一笔，不用文件行号）"""
    dst=os.path.join(DR,"m_%s.jsonl"%name); k=0
    with open(dst,"w",encoding="utf-8") as w:
        for l in open(STREAM,encoding="utf-8"):
            r=json.loads(l)
            if r.get("t")=="c":
                k+=1; f(r,k)
            else: f(r,None)
            w.write(json.dumps(r,ensure_ascii=False)+"\n")
    return dst
def copytool(name,pairs):
    s=open(CH,encoding="utf-8").read()
    s=s.replace('const W=path.join(__dirname,"..")','const W="%s"'%WS)
    s=re.sub(r'require\("\./([a-z0-9_]+\.js)"\)','require("'+WS+r'/tools/\1")',s)
    for old,new,n in pairs:
        if s.count(old)!=n: raise SystemExit("FAIL 副本改锚失败 %r（命中 %d 处，应 %d）"%(old[:44],s.count(old),n))
        s=s.replace(old,new)
    d=os.path.join(DR,"chan_%s.js"%name); open(d,"w",encoding="utf-8").write(s); return d
def rows(p): return [json.loads(x) for x in open(p,encoding="utf-8") if x.strip()]
def _wrapset(p):
    return set(str(k) for k,v in sumrow(p)["clsTot"] if str(k).startswith("wrap:") and v)
def sumrow(p): return [r for r in rows(p) if r.get("t")=="sum"][0]
def clsrow(p,name=None):
    d=dict((k,v) for k,v in sumrow(p)["clsTot"])
    return d.get(name,0)
EVN=sum(1 for l in open(STREAM,encoding="utf-8") if json.loads(l).get("t")=="c")
CELLS=[]
def cell(tag,desc,exp,rc,txt,out=None):
    ff=first_fail(txt)
    st="BASE" if tag=="BASE" else ("VACUOUS" if rc==0 else ("CAUGHT" if ff==exp else "BAD"))
    CELLS.append(st)
    print("%-8s %-54s 期望 %-6s | %s"%(tag,desc[:54],exp,ff or ("退出码 0（没牙）" if rc==0 else "过")))
def mut_cell(tag,desc,exp,f):
    rc,txt,out=run(stream=stream_mut(tag,f)); cell(tag,desc,exp,rc,txt)
rc,txt,out0=run(out="base.jsonl")
cell("BASE","未突变输入必须过（play1 带）","",rc,txt)
if rc!=0: raise SystemExit("FAIL 基准格没过，电池无意义")
mut_cell("M1","一笔 r1p 归零（窗结构⇄快照 bank 腿）","G3",lambda r,k:(r.__setitem__("r1p",0) if k==7 else None))
mut_cell("M2","一笔 r1 窗位翻转 +$2000（第 0 层值变⇄已发表值正对照）","G5",lambda r,k:(r.__setitem__("r1",r["r1"]^0x2000) if k==9 else None))
mut_cell("M3","最后一笔 r1 改成栈页值（分类改写⇄事件流钉）","G6",lambda r,k:(r.__setitem__("r1",0x140) if k==EVN else None))
mut_cell("M4","meta.p105srcSha 改零（名册来源钉）","G1",lambda r,k:(r.__setitem__("p105srcSha","0"*64) if r.get("t")=="meta" else None))
mut_cell("M5","删一行站行（站集⇄p105 cmp 站集）","G1",lambda r,k:(r.__setitem__("t","st_x") if r.get("t")=="st" else None))
mut_cell("M6","meta.nRout 改数（段表行数互校）","G1",lambda r,k:(r.__setitem__("nRout",r.get("nRout",0)+1) if r.get("t")=="meta" else None))
mut_cell("M8","meta.idiomSrcSha 改零（段表出处钉）","G1",lambda r,k:(r.__setitem__("idiomSrcSha","0"*64) if r.get("t")=="meta" else None))
mut_cell("M9","一笔事件换站（逐站事件数⇄站行 cN）","G3",lambda r,k:(r.__setitem__("ip","ph$08265") if k==13 else None))
mut_cell("M10","站行 cN+1（计数恒等）","G3",lambda r,k:(r.__setitem__("cN",r["cN"]+1) if r.get("t")=="st" else None))
mut_cell("M11","ph$08011 一笔 r1/r1p 一起改成另一跳板返回址","G5",
         lambda r,k:((r.__setitem__("r1",0xfcbb),r.__setitem__("r1p",0x1fcbb)) if k==1 and r.get("ip")=="ph$08011" else None))
mut_cell("M12","sum.ev 改数（汇总自洽）","G6",lambda r,k:(r.__setitem__("ev",r.get("ev",0)+1) if r.get("t")=="sum" else None))
mut_cell("M13","meta.srcSha 改零（带子 sha）","G1",lambda r,k:(r.__setitem__("srcSha","0"*64) if r.get("t")=="meta" else None))
mut_cell("M14","站行的例程归属字段改成假名（⇄段表现算）","G2",
         lambda r,k:(r.__setitem__("rout","bogus_routine") if r.get("t")=="st" and r.get("ip")=="ph$08011" else None))
rc,txt,_=run(tool=copytool("pins",[('308fcf4f9e82d621','308fcf4f9e82d622',1)]),out="p1.jsonl")
cell("M7","工具副本答案钉改一字（play1 evSha 尾字段）","G7",rc,txt)
def ctl(tag,desc,pairs,probe):
    rc,txt,out=run(tool=copytool(tag,pairs),out="ctl_%s.jsonl"%tag)
    if rc!=0:
        CELLS.append("BAD"); print("%-8s %-54s 期望 CTL    | 副本跑红：%s"%(tag,desc[:54],first_fail(txt))); return
    ok,det=probe(out)
    CELLS.append("CAUGHT" if ok else "VACUOUS")
    print("%-8s %-54s 期望 CTL    | %s"%(tag,desc[:54],det))
DEPIN=[('"tape_play1":', '"tape_play1_off":', 1)]   # 摘掉答案钉，让正对照读分类而不是红在 G7
ctl("CTL-off","第 0 层解码位退回 r1p-3 ⇒ jsr 类必须塌光",[("decAt(e.r1p-2)","decAt(e.r1p-3)",1)]+DEPIN,
    lambda o:(clsrow(o,"jsr")==0 and any(str(k).startswith("notjsr") for k,_ in sumrow(o)["clsTot"]),
              "jsr=%d，notjsr 出现=%s"%(clsrow(o,"jsr"),any(str(k).startswith("notjsr") for k,_ in sumrow(o)["clsTot"]))))
ctl("CTL-bank","注入旧块回绕式 ⇒ 逐字复现旧表读数（2961/0/16/10001）",[("const tgtPhys=(r1p,tgt)=>(((r1p>>>14)<<14)+(tgt-0x8000));","const tgtPhys=(r1p,tgt)=>{const bank=(r1p>>14)&3, par=(tgt&0x2000)?1:0; return ((bank*2+par)<<13)|(tgt&0x1fff);};",1)]+DEPIN,
    lambda o:(sumrow(o)["tg"]=={"narrow":2961,"enc":0,"other":16,"norout":10001},"目标四类="+json.dumps(sumrow(o)["tg"])))
ctl("CTL-wrap","wrap 归属位挪到 r1p+40 ⇒ wrap 类必须掉",[("ownerOf(e.r1p-2)","ownerOf(e.r1p+40)",1)]+DEPIN,
    lambda o:(_wrapset(o)!={"wrap:far_wrap_bank2_8000","wrap:far_wrap_bank6_abb0"} and sum(
                v for k,v in sumrow(o)["clsTot"] if str(k).startswith("wrap"))>0,
              "wrap 类身份集="+",".join(sorted(_wrapset(o)))))
n=len(CELLS)
print("电池格=%d BASE=%d CAUGHT=%d VACUOUS=%d BAD=%d"%(n,CELLS.count("BASE"),CELLS.count("CAUGHT"),CELLS.count("VACUOUS"),CELLS.count("BAD")))
if CELLS.count("VACUOUS") or CELLS.count("BAD") or CELLS.count("BASE")!=1:
    raise SystemExit("FAIL 电池：有格没牙或红错闸")
print("PASS 电池：基准过／全部落在指定闸（含 3 格正对照）")
