#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b110 变异电池：tools/p109_noncall_channel.js 的闸 G1/G2/G3/G4/G5/G6 有没有牙。
  CAUGHT＝退出码≠0 且首条 FAIL 是期望闸；VACUOUS＝退出码 0（没牙）；BAD＝红在别的闸；
  REGISTER＝卸掉目标闸后同一突变必须过（证明该牙齿专属于此闸，别处不兜底）。
  突变两条通道：① 改流件副本（按事件序号精确命中一笔）；② 改工具副本（判据位／推导位）。
  正对照：M1（chimera 窗字节对调）＝G2 的牙——若栈窗真如 p108 对齐，此改动不会动 r1V；
          今天它必须红 G2 ⇒ 复算与 p108 的"逐字相等"是错窗读数的镜像，等式本身有牙。
  stdout 遮罩跑批目录。
用法: python3 evidence/p109_battery.py [--dir=/tmp/p109_batt]
"""
import argparse, json, os, re, subprocess
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p109_batt")
DR=os.path.abspath(ap.parse_args().dir); os.makedirs(DR,exist_ok=True)
CH=os.path.join(WS,"tools","p109_noncall_channel.js")
STREAM=os.path.join(DR,"A.tape_play1.jsonl")
if not os.path.exists(STREAM):
    p=subprocess.run(["node",os.path.join(WS,"tools","p109_noncall_stream.js"),
        "--tape","tape_play1","--frames","6000","--out",STREAM],capture_output=True,text=True,cwd=WS)
    if p.returncode!=0: raise SystemExit("FAIL 流现产不出："+(p.stdout+p.stderr)[-200:])
def run(tool=None,stream=None,out="out.jsonl"):
    p=subprocess.run(["node",tool or CH,"--from",stream or STREAM,"--tape","tape_play1",
        "--out",os.path.join(DR,out)],capture_output=True,text=True,cwd=WS)
    return p.returncode,(p.stdout+p.stderr).replace(DR,"DIR")
def first_fail(t):
    m=re.search(r"FAIL\[(G\d)\]",t)
    return m.group(1) if m else None
def stream_mut(name,f):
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
CELLS=[]
def cell(tag,desc,exp,rc,txt):
    ff=first_fail(txt)
    st="BASE" if tag=="BASE" else ("REGISTER" if exp=="REG" and rc==0 else
        ("VACUOUS" if rc==0 else ("CAUGHT" if ff==exp else "BAD")))
    CELLS.append(st)
    print("%-8s %-56s 期望 %-6s | %s"%(tag,desc[:56],exp,ff or ("退出码 0"+("（没牙）" if st=="VACUOUS" else "（卸闸后过＝牙归属此闸）" if st=="REGISTER" else ""))))
def mut_cell(tag,desc,exp,f):
    rc,txt=run(stream=stream_mut(tag,f)); cell(tag,desc,exp,rc,txt)
rc,txt=run(out="base.jsonl")
cell("BASE","未突变输入必须过（play1 带）","",rc,txt)
if rc!=0: raise SystemExit("FAIL 基准格没过，电池无意义")
def pick_ip(k,ip,cache={}):
    tgt=cache.get(ip)
    if tgt is None:
        n=0
        for l in open(STREAM,encoding="utf-8"):
            r=json.loads(l)
            if r.get("t")=="c":
                n+=1
                if r["ip"]==ip: tgt=n; cache[ip]=n; break
    return tgt
LASTCMD=[0]
_n=0
for l in open(STREAM,encoding="utf-8"):
    r=json.loads(l)
    if r.get("t")=="c":
        _n+=1
        if r["ip"]=="ph$1e923": LASTCMD[0]=_n
GATE1=[0]
_n=0
for l in open(STREAM,encoding="utf-8"):
    r=json.loads(l)
    if r.get("t")=="c":
        _n+=1
        if r["ip"]=="ph$121e5" and r["g"]["gate"]==1 and r["x"]==0: GATE1[0]=_n; break
mut_cell("M1","121e5 一笔 chimera 窗两字节对调（st[1]⇄st[2]，r1 变）","G2",
         lambda r,k:(r["stk"].__setitem__(slice(1,3),r["stk"][2::-1][:2]) if k==pick_ip(0,"ph$121e5") else None))
mut_cell("M2","121e5 一笔栈窗整体 +1 错位（插顶字节）","G3",
         lambda r,k:(r.__setitem__("stk",[0]+r["stk"][:15]) if k==pick_ip(0,"ph$121e5") else None))
mut_cell("M3","1e923 一笔保存字节与 r1 低字节对调（st[1]⇄st[2]）","G3",
         lambda r,k:(r["stk"].__setitem__(slice(1,3),r["stk"][2::-1][:2]) if k==pick_ip(0,"ph$1e923") else None))
mut_cell("M4","121e5 一笔 ret1 低字节 +1（naive 返回址 off-by-one）","G3",
         lambda r,k:(r["stk"].__setitem__(3,(r["stk"][3]+1)&0xff) if k==pick_ip(0,"ph$121e5") else None))
mut_cell("M5","删最后一笔 1e923 事件（cN ⇄ p108 站行）","G1",
         lambda r,k:(r.__setitem__("t","c_x") if k==LASTCMD[0] else None))
mut_cell("M6a","121e5 一笔 gate 计数 −1（Σ+tail＝gateTot 恒等）","G4",
         lambda r,k:(r["g"].__setitem__("gate",r["g"]["gate"]-1) if k==GATE1[0] else None))
mut_cell("M6b","121e5 一笔 x 翻转 0→1（gate=1 新环落 x=1，交错律）","G4",
         lambda r,k:(r.__setitem__("x",1) if k==GATE1[0] else None))
mut_cell("M7","meta.budget+1（budget ⇄ p108）","G1",
         lambda r,k:(r.__setitem__("budget",r["budget"]+1) if r.get("t")=="meta" else None))
mut_cell("M8","一笔事件 i 改重号（事件序号封闭）","G5",
         lambda r,k:(r.__setitem__("i",r["i"]-1) if k==5 else None))
rc,txt=run(tool=copytool("md5",[("ROMMD5PIN=\"b83eaf48d6047101ad604c830ba44e3a\"","ROMMD5PIN=\"0\"*32",1)]),out="t1.jsonl")
cell("M9","工具副本 ROM md5 钉改零","G6",rc,txt)
rc,txt=run(tool=copytool("save",[("const saveByte=0x02","const saveByte=0x03",1)]),out="t2.jsonl")
cell("M10","工具副本 cmd 保存字节推导位改一（现场推导在承重）","G6",rc,txt)
rc,txt=run(tool=copytool("ret",[("st[3]===((jsrRet(0x1fc5b))&0xff)","st[3]===((jsrRet(0x1fc5b)+1)&0xff)",1)]),out="t3.jsonl")
cell("M11","工具副本 ret1 期望改 +1（ROM 现算返回址在承重）","G3",rc,txt)
# REGISTER：卸闸归因
def droptool(name,needle,n):
    s2=open(CH,encoding="utf-8").read()
    s2=s2.replace('const W=path.join(__dirname,"..")','const W="%s"'%WS)
    s2=re.sub(r'require\("\./([a-z0-9_]+\.js)"\)','require("'+WS+r'/tools/\1")',s2)
    L=s2.splitlines(True); K=[l for l in L if needle not in l]
    if len(L)-len(K)!=n: raise SystemExit("FAIL 卸闸行数 %d≠%d（%r）"%(len(L)-len(K),n,needle))
    d=os.path.join(DR,"chan_%s.js"%name); open(d,"w",encoding="utf-8").write("".join(K)); return d
neut_g2=droptool("neut_g2",'fail("G2",',2)
rc,txt=run(tool=neut_g2,stream=stream_mut("reg1",lambda r,k:(r["stk"].__setitem__(slice(1,3),r["stk"][2::-1][:2]) if k==pick_ip(0,"ph$121e5") else None)),out="r1.jsonl")
cell("REG1","卸 G2 后 M1 突变必须过（r1V 牙专属 G2）","REG",rc,txt)
neut_g4=droptool("neut_g4",'@f"+e.f',4)
rc,txt=run(tool=neut_g4,stream=stream_mut("reg2",lambda r,k:(r.__setitem__("x",1) if k==GATE1[0] else None)),out="r2.jsonl")
cell("REG2","卸 G4 交错律后 M6b 突变必须过（此牙专属 G4）","REG",rc,txt)
from collections import Counter
c=Counter(CELLS)
print("\n合计: BASE%d CAUGHT%d REGISTER%d VACUOUS%d BAD%d"%(c.get("BASE",0),sum(v for k,v in c.items() if k=="CAUGHT"),c.get("REGISTER",0),c.get("VACUOUS",0),c.get("BAD",0)))
if c.get("VACUOUS",0) or c.get("BAD",0): raise SystemExit("FAIL 电池有没牙/错归属格")
