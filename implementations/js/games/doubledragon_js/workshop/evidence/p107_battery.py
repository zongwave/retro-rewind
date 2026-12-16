#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b107 变异电池：tools/p107_cmpbr_channel.js 的闸 G1/G2/G3/G4/G7 有没有牙＋三条新腿的正对照。
  标准格＝对 play1 流施一处最小突变（工具 --mut 开关／工具副本改钉），期望以指定闸红：
    CAUGHT＝退出码≠0 且首条 FAIL 是期望闸；VACUOUS＝退出码 0；BAD＝红在别的闸。
  正对照格（Bacon 规矩：「两边都对得上」的证人须配成正对照）＝改**流件副本**的判据再跑 900 帧，
  看新腿是不是真的在咬那条性质（不是只看它绿）：
    CTL-mark 复原本批勘正前的旧判据（无 readMark、越窗不先分类）⇒ ph$0b3cd 必须重现 contN>rd（545>536 那一型）；
    CTL-win 把观察窗与越窗判据同时放宽到 $00FF ⇒ 该站越窗笔必须全变成窗内读（oow=0 且 rd=cN）；
    CTL-aeq 值⇄m[ea] 改成查 ea+1 ⇒ 该行 aeqBad 必须非零。
  stdout 遮罩跑批目录。
用法: python3 evidence/p107_battery.py [--dir=/tmp/p107_batt] [--stream <A.play1 流>]
"""
import argparse, json, os, re, shutil, subprocess
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p107_batt")
ap.add_argument("--stream",default="")
DR=os.path.abspath(ap.parse_args().dir); os.makedirs(DR,exist_ok=True)
CH=os.path.join(WS,"tools","p107_cmpbr_channel.js")
ST=os.path.join(WS,"tools","p107_cmp_branch_stream.js")
STREAM=ap.parse_args().stream or os.path.join(DR,"A.tape_play1.jsonl")
if not os.path.exists(STREAM):
    p=subprocess.run(["node",ST,"--tape","tape_play1","--frames","6000","--out",STREAM],
                     capture_output=True,text=True,cwd=WS)
    if p.returncode!=0: raise SystemExit("FAIL 流现产不出："+(p.stdout+p.stderr)[-200:])
def run(mut=None,out="out.jsonl",tool=None):
    cmd=["node",tool or CH,"--from",STREAM,"--out",os.path.join(DR,out)]
    if mut: cmd+=["--mut",mut]
    p=subprocess.run(cmd,capture_output=True,text=True,cwd=WS)
    return p.returncode,(p.stdout+p.stderr).replace(DR,"DIR")
def first_fail(txt):
    for ln in txt.splitlines():
        if ln.startswith("FAIL "): return ln.split("：")[0][5:]
    return None
def copytool(src,dst,pairs):
    s=open(src,encoding="utf-8").read()
    s=s.replace('const W=path.join(__dirname,"..")','const W="%s"'%WS)
    s=re.sub(r'require\("\./([a-z0-9_]+\.js)"\)','require("'+WS+r'/tools/\1")',s)
    for old,new,n in pairs:
        if s.count(old)!=n: raise SystemExit("FAIL 副本改锚失败 %r（命中 %d 处）"%(old[:40],s.count(old)))
        s=s.replace(old,new)
    open(dst,"w",encoding="utf-8").write(s); return dst
def streamrow(path,ip):
    for l in open(path,encoding="utf-8"):
        r=json.loads(l)
        if r.get("t")=="st" and r.get("ip")==ip: return r
    raise SystemExit("FAIL 副本流里找不到站行 "+ip)
def ctl(name,pairs,check,frames="900"):
    tool=copytool(ST,os.path.join(DR,"st_%s.js"%name),pairs)
    out=os.path.join(DR,"ctl_%s.jsonl"%name)
    p=subprocess.run(["node",tool,"--tape","tape_fuzz_long","--frames",frames,"--out",out],
                     capture_output=True,text=True,cwd=WS)
    if p.returncode!=0: return 1,(p.stdout+p.stderr).replace(DR,"DIR")
    ok,detail=check(out)
    return (0 if ok else 1),detail
rc,txt=run(out="base.jsonl")
base_ok=(rc==0 and "wrote" in txt)
print(("PASS" if base_ok else "FAIL")+" BASE 基准格（未突变输入必须过）  "+txt.strip().splitlines()[-1][:104])
# 工具副本改钉（P 格）：play1 答案钉 cont+1
CH2=os.path.join(DR,"chan_pinsed.js")
s=open(CH,encoding="utf-8").read().replace('const W=path.join(__dirname,"..")','const W="%s"'%WS)
s=re.sub(r'require\("\./([a-z0-9_]+\.js)"\)','require("'+WS+r'/tools/\1")',s)
m=re.search(r'("tape_play1":\{[^}]*"cont":)(\d+)',s)
if not m: raise SystemExit("FAIL 找不到 PINS play1 cont")
open(CH2,"w",encoding="utf-8").write(s[:m.start(2)]+str(int(m.group(2))+1)+s[m.end(2):])
CELLS=[
 ("M1  全部 B 事件 pred 取反（值×常量→腿 复算）","G4",lambda:run("flipc","m1.jsonl")),
 ("M2  删一笔 B 事件（分支腿计数）","G3",lambda:run("dropbr","m2.jsonl")),
 ("M3  删一笔窗口读（读腿计数⇄行）","G3",lambda:run("dropr","m3.jsonl")),
 ("M4  删一笔 C 事件（装载腿计数⇄行）","G3",lambda:run("orphanc","m4.jsonl")),
 ("M5  首笔 C 事件装载值+1（值⇄所消费读值 rv）","G3",lambda:run("shiftc","m5.jsonl")),
 ("M6  首笔 B 事件 Z 旗标翻转（pred⇄旗标同式）","G4",lambda:run("zcflip","m6.jsonl")),
 ("M7  某站常量+1（ROM 现解⇄行）","G2",lambda:run("immmod","m7.jsonl")),
 ("M8  删一行站行（站集⇄p105 名册）","G1",lambda:run("dropst","m8.jsonl")),
 ("M9  流 meta 的 p105 来源 sha 改零（来源钉）","G1",lambda:run("badmeta","m9.jsonl")),
 ("M10 抹掉一笔越窗标记（ea⇄窗关系）","G3",lambda:run("oowhide","m10.jsonl")),
 ("M11 挪动一笔越窗 ea（基址＋变址现算）","G3",lambda:run("eaoff","m11.jsonl")),
 ("M12 翻掉一笔值⇄m[ea] 直证位（行⇄事件）","G3",lambda:run("flipaeq","m12.jsonl")),
 ("M13 工具副本 PINS.play1.cont+1（答案钉）","G7",lambda:run(out="m13.jsonl",tool=CH2)),
 ("CTL-mark 复原旧判据（无 readMark 且 oow 不先分）⇒contN>rd 必复现","CTL",
  lambda:ctl("mark",[('!oow&&lr&&lr.ip===s.ipTxt&&lr.role==="data"&&lr.i>st.readMark',
                      'lr&&lr.ip===s.ipTxt&&lr.role==="data"',1)],
     lambda o:(lambda r:(r["contN"]>r["rd"],"contN=%d rd=%d cN=%d → %s"%(r["contN"],r["rd"],r["cN"],
       "旧判据偏松复现" if r["contN"]>r["rd"] else "未复现（证人没牙）")))(streamrow(o,"ph$0b3cd")))),
 ("CTL-win 窗宽到 $FF（越窗笔须变成窗内读）","CTL",
  lambda:ctl("win",[("addr>=0x00bf&&addr<=0x00c5","addr>=0x00bf&&addr<=0x00ff",1),
                    ("ea<0x00bf||ea>0x00c5","ea<0x00bf||ea>0x00ff",1)],
     lambda o:(lambda r:(r["oowN"]==0 and r["rd"]==r["cN"] and r["contN"]+r["gapN"]==r["cN"],
       "rd=%d cN=%d cont=%d oow=%d gap=%d → %s"%(r["rd"],r["cN"],r["contN"],r["oowN"],r["gapN"],
       "越窗笔全变成窗内读（窗宽即越窗数，两本账互相咬合）" if (r["oowN"]==0 and r["rd"]==r["cN"]) else "不咬合（越窗解释不成立）")))(streamrow(o,"ph$0b3cd")))),
 ("CTL-aeq 值改查 ea+1（直证腿必须变红）","CTL",
  lambda:ctl("aeq",[("((m[ea]&0xff)===v)","((m[(ea+1)&0xffff]&0xff)===v)",1)],
     lambda o:(lambda r:(r["aeqBad"]>0,"aeqBad=%d（rd=%d cN=%d）→ %s"%(r["aeqBad"],r["rd"],r["cN"],
       "直证腿在咬值与地址" if r["aeqBad"]>0 else "值改错地址仍全中＝没牙")))(streamrow(o,"ph$0b3cd")))),
]
caught=vacuous=bad=0
for name,want,fn in CELLS:
    rc2,txt2=fn(); got=first_fail(txt2)
    if want=="CTL":
        v="CAUGHT" if rc2==0 else "BAD"
        got="CTL" if rc2==0 else "CTL红"
    else:
        v="VACUOUS" if rc2==0 else ("CAUGHT" if got==want else "BAD")
    if v=="CAUGHT": caught+=1
    elif v=="VACUOUS": vacuous+=1
    else: bad+=1
    det=txt2.strip().splitlines()[-1] if txt2.strip() else ""
    show=("FAIL "+got) if (want!="CTL" and got) else det
    print("%-8s %-52s 期望 %-5s | %s"%(v,name,want,show[:104]))
print("电池格=%d BASE=%d CAUGHT=%d VACUOUS=%d BAD=%d"%(len(CELLS)+1,1,caught,vacuous,bad))
ok=base_ok and caught==len(CELLS) and vacuous==0 and bad==0
print(("PASS 电池：基准过／%d 格全落在指定闸（含 3 格正对照）"%len(CELLS)) if ok else "FAIL 电池不过")
raise SystemExit(0 if ok else 1)
