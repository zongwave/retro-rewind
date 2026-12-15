#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b106 变异电池：tools/p106_c1_identity.js 的闸门 G3/G4a/G4b/G5/P 有没有牙。
  输入＝play1 宽窗流（现产或 --dir 内已有）；每格＝对输入施一处最小突变（工具 --mut 开关／
  工具副本改钉），期望以指定闸红。判据：CAUGHT＝退出码≠0 且首条 FAIL 是期望闸；
  VACUOUS＝退出码 0；BAD＝红在别的闸。stdout 遮罩跑批目录。
用法: python3 evidence/p106_battery.py [--dir=/tmp/p106_batt] [--stream <A.play1 流>]
"""
import argparse, os, re, shutil, subprocess
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p106_batt")
ap.add_argument("--stream",default="")
DR=os.path.abspath(ap.parse_args().dir); os.makedirs(DR,exist_ok=True)
TOOL=os.path.join(WS,"tools","p106_c1_identity.js")
STREAM=ap.parse_args().stream or os.path.join(DR,"A.tape_play1.jsonl")
if not os.path.exists(STREAM):
    p=subprocess.run(["node",TOOL.replace("p106_c1_identity","p106_c1_wide_stream"),
        "--tape","tape_play1","--frames","6000","--out",STREAM],capture_output=True,text=True,cwd=WS)
    if p.returncode!=0: raise SystemExit("FAIL 流现产不出："+(p.stdout+p.stderr)[-200:])
def run(mut=None,out="out.jsonl",tool=None):
    cmd=["node",tool or TOOL,"--from",STREAM,"--out",os.path.join(DR,out)]
    if mut: cmd+=["--mut",mut]
    p=subprocess.run(cmd,capture_output=True,text=True,cwd=WS)
    return p.returncode,(p.stdout+p.stderr).replace(DR,"DIR")
rc,txt=run(out="base.jsonl")
base_ok=(rc==0 and "wrote" in txt)
print(("PASS" if base_ok else "FAIL")+" BASE 基准格（未突变输入必须过）  "+txt.strip().splitlines()[-1][:110])
# 工具副本改钉（P 格）：只改 witTot 一字
TOOL2=os.path.join(DR,"tool_pinsed.js")
s=open(TOOL,encoding="utf-8").read().replace('const W=path.join(__dirname,"..")','const W="%s"'%WS)
s=s.replace('require("./selector_static.js")','require("%s/tools/selector_static.js")'%WS)
m=re.search(r'("tape_play1":\{[^}]*"witTot":)(\d+)',s)
if not m: raise SystemExit("FAIL 找不到 PINS play1 witTot")
open(TOOL2,"w",encoding="utf-8").write(s[:m.start(2)]+str(int(m.group(2))+1)+s[m.end(2):])
CELLS=[("M1 首笔旧窗 data 行 val+0x37（值线在 G4a 先红）","G4a",lambda:run("rdata","m1.jsonl")),
       ("M2 删一笔旧窗写行（⇄p101 写件）","G4b",lambda:run("dropw","m2.jsonl")),
       ("M3 删一笔旧窗 data 读行（⇄p104 名册）","G4a",lambda:run("dropr","m3.jsonl")),
       ("M4 $c1,X 读行 X→3（读序列址复算）","G3",lambda:run("x3","m4.jsonl")),
       ("M5 $00c1 data 行 cell→$00c2（复算址失配）","G3",lambda:run("cellmod","m5.jsonl")),
       ("M6 首笔 data 行 txt lda→ldy（解码⇄行）","G3",lambda:run("txt","m6.jsonl")),
       ("M7 首笔旧窗写行 pre+1（⇄p101 写件）","G4b",lambda:run("pre","m7.jsonl")),
       ("M8 首笔旧窗写行 ip→ph$0ffff（指令边界）","G3",lambda:run("ipfar","m8.jsonl")),
       ("M9 首笔扩窗 data 行 val+0x37（值线）","G5",lambda:run("extval","m9.jsonl")),
       ("M10 工具副本 PINS.witTot+1（答案钉）","P",lambda:run(out="m10.jsonl",tool=TOOL2))]
caught=vacuous=bad=0
for name,want,fn in CELLS:
    rc2,txt2=fn(); first=None
    for ln in txt2.splitlines():
        if ln.startswith("FAIL "): first=ln.split("：")[0][5:]; break
    if rc2==0: v="VACUOUS"
    elif first==want: v="CAUGHT"
    else: v="BAD"
    if v=="CAUGHT": caught+=1
    elif v=="VACUOUS": vacuous+=1
    else: bad+=1
    print("%-8s %-46s 期望 %s | %s"%(v,name,want,(txt2.strip().splitlines()[-1] if first is None else "FAIL "+first)[:92]))
print("电池格=%d BASE=%d CAUGHT=%d VACUOUS=%d BAD=%d"%(len(CELLS)+1,1,caught,vacuous,bad))
ok=base_ok and caught==len(CELLS) and vacuous==0 and bad==0
print(("PASS 电池：基准过／%d 道突变全落在指定闸"%len(CELLS)) if ok else "FAIL 电池不过")
raise SystemExit(0 if ok else 1)
