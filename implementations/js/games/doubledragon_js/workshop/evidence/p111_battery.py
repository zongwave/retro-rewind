#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b111 变异电池：tools/p111_e0_channel.js 的闸 G1/G2/G3/G4/G5/G6 有没有牙。
  BASE      未突变输入必须过（play1 带）
  CAUGHT    退出码!=0 且首条 FAIL[Gx] 是期望闸
  VACUOUS   退出码 0（该突变没人抓，且未申报）
  BAD       红在别的闸（归因不符）
  REGISTER  卸掉目标闸后同一突变必须过：证明这颗牙专属于该闸
  NOGRIP    已申报的无牙面：该字段只作现场记录，不进任何等式（跑出来若被抓住，按 BAD 处理并升格）
  两条突变通道：① 改流件副本（按事件序号精确命中一笔）；② 改工具副本（判据位／闸位／站点常量）
  说明：G4 的方向律被 G2 的等式包含，故它的牙只在"卸 G2 留 G4"的格子里单独可见（T-G4 格）。
  stdout 遮罩跑批目录。
用法: python3 evidence/p111_battery.py [--dir=/tmp/p111_batt]
"""
import argparse, json, os, re, subprocess
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p111_batt")
DR=os.path.abspath(ap.parse_args().dir); os.makedirs(DR,exist_ok=True)
CH=os.path.join(WS,"tools","p111_e0_channel.js"); ST=os.path.join(WS,"tools","p111_e0_stream.js")
STREAM=os.path.join(DR,"A.tape_play1.jsonl")
if not os.path.exists(STREAM):
    p=subprocess.run(["node",ST,"--tape","tape_play1","--frames","6000","--out",STREAM],capture_output=True,text=True,cwd=WS)
    if p.returncode!=0: raise SystemExit("FAIL 流现产不出："+(p.stdout+p.stderr)[-200:])
def run(tool=None,stream=None,out="out.jsonl",tape="tape_play1"):
    p=subprocess.run(["node",tool or CH,"--from",stream or STREAM,"--tape",tape,
        "--out",os.path.join(DR,out)],capture_output=True,text=True,cwd=WS)
    return p.returncode,(p.stdout+p.stderr).replace(DR,"DIR")
def first_fail(t):
    m=re.search(r"(?:GATE )?FAIL\[(G\d)\]",t)
    return m.group(1) if m else None
def stream_mut(name,pred,edit=None,drop=False):
    """按判据函数 pred(rec) 命中第一笔：edit(rec) 就地改，或 drop=True 删该笔。"""
    dst=os.path.join(DR,"m_%s.jsonl"%name); hit=[0]
    with open(dst,"w",encoding="utf-8") as w:
        for l in open(STREAM,encoding="utf-8"):
            r=json.loads(l)
            if r.get("t")!="meta" and hit[0]==0 and pred(r):
                hit[0]=1
                if drop: continue
                edit(r)
            w.write(json.dumps(r,ensure_ascii=False)+"\n")
    if hit[0]==0: raise SystemExit("FAIL 突变没命中任何事件："+name)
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
        ("NOGRIP" if exp=="NONE" and rc==0 else
        ("VACUOUS" if rc==0 and exp!="NONE" else ("CAUGHT" if ff==exp else "BAD"))))
    CELLS.append(st)
    note=("（该字段确无等式消费）" if st=="NOGRIP" else ("（卸闸后过=牙归属此闸）" if st=="REGISTER" else ("（没牙）" if st=="VACUOUS" else "")))
    print("%-8s %-58s 期望 %-6s | %s%s"%(tag,desc[:58],exp,ff or "退出码 0",note))
    return st
def mcell(tag,desc,exp,pred,**kw):
    rc,txt=run(stream=stream_mut(tag,pred,**kw)); return cell(tag,desc,exp,rc,txt)
def tcell(tag,desc,exp,pairs,**kw):
    rc,txt=run(tool=copytool(tag,pairs),**kw); return cell(tag,desc,exp,rc,txt)
ROL="ph$1fe00"; MERGE="ph$1fe16"; RING="ph$1fd9a"; CLEAR="ph$1f679"
def isW(ip=None,phase="final"):
    return (lambda r: r.get("t")=="W" and (ip is None or r.get("ip")==ip) and (phase is None or r.get("phase")==phase))
rc,txt=run(out="base.jsonl")
if rc!=0: raise SystemExit("FAIL 基准格没过，电池无意义：\n"+txt[-400:])
cell("BASE","未突变输入必须过（play1 带）","",rc,txt)
print("--- 流件突变 ---")
mcell("M1","rol final 写值 +1（装载等式必须红）","G2",lambda r: isW(ROL)(r) and (r["pre"]<<1)&0xff==((r["pre"]<<1)&0xff),edit=lambda r: r.update(v=(r["v"]+1)&0xff))
mcell("M2","RMW 回写笔写成别的值（dummy 必须等于 pre）","G2",lambda r: isW(ROL,"dummy")(r),edit=lambda r: r.update(v=(r["pre"]^0x01)&0xff))
mcell("M3","合并站现场 $04 改成 0x10（等式必须红）","G2",lambda r: isW(MERGE)(r),edit=lambda r: r.update(s4=0x10))
mcell("M4","消抖环 final 且 v!=0：srx 改成 pre（预测清 0，等式必须红）","G2",lambda r: isW(RING)(r) and r.get("v",0)!=0,edit=lambda r: r.update(srx=r["pre"]))
mcell("M5","写手指令址改成名册外地址（归属必须红）","G1",lambda r: isW(MERGE)(r),edit=lambda r: r.update(ip="ph$1ffff"))
mcell("M6","own 站 chan 改成 alias（基址判据必须红）","G1",lambda r: isW(RING)(r),edit=lambda r: r.update(chan="alias"))
mcell("M7","清块别名站 X 由 4 改 3（落点判据必须红）","G1",lambda r: isW(CLEAR)(r),edit=lambda r: r.update(x=3))
mcell("M8","口 1 读位翻转（协议影子复放必须红）","G3",lambda r: r.get("t")=="R" and r.get("port")==1,edit=lambda r: r.update(bit=1-r["bit"]))
mcell("M9","锁存高电平笔写成 0（高电平数/窗数配对＋S 值等式必须红）","G5",lambda r: r.get("t")=="S" and r.get("v")==1,edit=lambda r: r.update(v=0))
mcell("M10","删一笔环体入口计数 C（C x8 = R1 必须红）","G5",lambda r: r.get("t")=="C",drop=True)
mcell("M11","删一笔 $E0 写（流件 sum 互校必须红）","G5",lambda r: isW(RING)(r),drop=True)
mcell("M12","事件序号 s 加一（序号封闭必须红）","G5",lambda r: r.get("t")=="R" and r.get("port")==2,edit=lambda r: r.update(s=r["s"]+1))
mcell("M13","帧号回拨（帧单调必须红）","G5",lambda r: r.get("t")=="W" and r.get("f",0)>3000,edit=lambda r: r.update(f=7))
print("--- 工具副本突变（判据位／闸位／站点常量）---")
tcell("T1","rolPad \u7b49\u5f0f\u53bb\u6389 &0xff \u56de\u5377\uff08\u5fc5\u987b\u7ea2\uff09","G2",[('(((e.pre<<1)|e.pad)&0xff)','(((e.pre<<1)|e.pad))',1)])
tcell("T2","站点常量 LOOP 改成锁存段首（G6 现推导必须红）","G6",[("const LOOP=0x1fdfc;","const LOOP=0x1fdf0;",1)])
tcell("T3","锁存双写只认第一条（S 面恒等必须红）","G5",[("if(e.ip===hex5(STROBE[0])){ cnt.sHigh++; if(e.v!==1) g.G1sBad++; continue; }","if(e.ip===hex5(STROBE[0])){ cnt.sHigh++; if(e.v!==1) g.G1sBad++; continue; }\n    if(e.ip===hex5(STROBE[1])){ cnt.sHigh++; continue; }",1)])
tcell("T4","窗口位算位序 (7-i) 改成 i（重建 E0 必须红）","G3",[('(w.b[i]&1)<<(7-i)','(w.b[i]&1)<<i',1)])
tcell("T5","bit4 对照位 b[3] 挪成 b[4]（位3 等式必须红）","G3",[('((w.e0>>4)&1)!==w.b[3]','((w.e0>>4)&1)!==w.b[4]',1)])
print("--- 卸闸归因（牙的归属）---")
G2OFF=[('["G2",g.G2bad===0&&g.G2dummyBad===0]','["G2",true]',1)]
G3OFF=[('g.G3rBad===0&&','true&&',1)]
G4OFF=[('["G4",g.G4dirBad===0]','["G4",true]',1)]
cell("R1","卸 G2 后 M1 同突变必须过（牙归 G2）","REG",*run(tool=copytool("r1",G2OFF),stream=stream_mut("r1m",isW(ROL),edit=lambda r: r.update(v=(r["v"]+1)&0xff))))
cell("R2","卸 G3 读位判据后 M8 同突变必须过（牙归 G3）","REG",*run(tool=copytool("r2",G3OFF),stream=stream_mut("r2m",lambda r: r.get("t")=="R" and r.get("port")==1,edit=lambda r: r.update(bit=1-r["bit"]))))
# G4 的牙：等式关掉后，方向律必须单独抓住"消抖环把 bit4 从 0 置成 1"这种违反
mG4=stream_mut("m_g4",lambda r: isW(RING)(r) and ((r["pre"]^r["v"])&0x10)!=0,edit=lambda r: (r.update(pre=r["pre"]&0xef), r.update(v=r["v"]|0x10)))
rc,txt=run(tool=copytool("r3",G2OFF),stream=mG4)
cell("R3","卸 G2 留 G4：消抖环反向置位必须被 G4 单独抓住","G4",rc,txt)
rc,txt=run(tool=copytool("r4",G2OFF+G4OFF),stream=mG4)
cell("R4","再卸 G4 后同一突变必须过（牙确归 G4）","REG",rc,txt)
print("--- 已申报的无牙面（跑出被抓住=BAD 并升格）---")
mcell("N1","口 1 读值 rv 高位改脏（bit 位不动；只作现场记录）","NONE",lambda r: r.get("t")=="R" and r.get("port")==1,edit=lambda r: r.update(rv=0xc0))
mcell("N2","写事件的 Y 寄存器快照改脏（不进等式）","NONE",lambda r: isW(ROL)(r),edit=lambda r: r.update(y=(r.get("y",0)^0x5a)))
mcell("N3","rol final 的 kFe 字段改脏（通道件自己重算，不消费此字段）","NONE",lambda r: isW(ROL)(r),edit=lambda r: r.update(kFe=77))
print("--- 汇总 BASE=%d CAUGHT=%d REGISTER=%d NOGRIP=%d VACUOUS=%d BAD=%d ---"%(
  CELLS.count("BASE"),CELLS.count("CAUGHT"),CELLS.count("REGISTER"),CELLS.count("NOGRIP"),CELLS.count("VACUOUS"),CELLS.count("BAD")))
if CELLS.count("VACUOUS")+CELLS.count("BAD")>0: raise SystemExit("FAIL 电池有 VACUOUS/BAD，见上")
print("PASS 电池收口")
