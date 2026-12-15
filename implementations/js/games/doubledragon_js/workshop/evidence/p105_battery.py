#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b105 变异电池：tools/p105_bf_downstream.js 的闸门 G0/G1/G2/P 有没有牙。
  输入＝play1 p104 名册件＋ROM；每格＝对**输入**施一处最小突变（名册行/sum 行/ROM 字节），
  期望工具以指定那道闸红。判据：CAUGHT＝退出码≠0 且出现 "^FAIL <期望闸>"；
  VACUOUS＝退出码 0（白改）；BAD＝红在别的闸（错位承重）。
  突变全走工具 --mut/--rom 开关（与 p104 电池同构）；stdout 不含跑批目录（工具只打 out 路径，
  本电池统一遮罩成 DIR）。
用法: python3 evidence/p105_battery.py [--dir=/tmp/p105_batt]
"""
import argparse, json, os, subprocess, shutil
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
ap=argparse.ArgumentParser(); ap.add_argument("--dir",default="/tmp/p105_batt")
DR=os.path.abspath(ap.parse_args().dir); os.makedirs(DR,exist_ok=True)
TOOL=os.path.join(WS,"tools","p105_bf_downstream.js")
ROS=os.path.join(WS,"evidence","p104_bf_read_channel_tape_play1.jsonl")
ROM=os.path.join(DR,"rom_good.nes")
r=subprocess.run(["node",os.path.join(WS,"tools","rom_image.js"),"--restore",ROM],capture_output=True,text=True,cwd=WS)
if r.returncode!=0: raise SystemExit("FAIL ROM 产不出")
ROMFLIP=os.path.join(DR,"rom_flip.nes")
buf=bytearray(open(ROM,"rb").read()); buf[16+0x8011]^=0xff  # 首站 ph$08011 的操作码
open(ROMFLIP,"wb").write(bytes(buf))
def run(mut=None,rom=None,budget=None,out="out.jsonl"):
    cmd=["node",TOOL,"--from",ROS,"--out",os.path.join(DR,out)]
    if mut: cmd+=["--mut",mut]
    if rom: cmd+=["--rom",rom]
    if budget is not None: cmd+=["--budget",str(budget)]
    p=subprocess.run(cmd,capture_output=True,text=True,cwd=WS)
    txt=(p.stdout+p.stderr).replace(DR,"DIR")
    return p.returncode, txt
rc,txt=run()
base_ok=(rc==0 and "PASS 答案钉 tape_play1" in txt)
print(("PASS" if base_ok else "FAIL")+" BASE 基准格（未突变输入必须过）  "+txt.strip().splitlines()[-1][:110])
CELLS=[("M1 sum.nRole.data +1（名册自洽）","G1",lambda:run("sumn")),
       ("M2 首站 n +1（名册自洽）","G1",lambda:run("nplus")),
       ("M3 删一条站行（名册自洽）","G1",lambda:run("droprow")),
       ("M4 首站 ip→ph$0ffff（解码⇄名册）","G2",lambda:run("ipfar")),
       ("M5 首站 mn→cmp（解码⇄名册）","G2",lambda:run("mn")),
       ("M6 首站 md→I（解码⇄名册）","G2",lambda:run("md")),
       ("M7 首站 vals 篡改（答案钉 sha 含 vals）","P",lambda:run("vals")),
       ("M8 budget=0（答案钉分类漂移）","P",lambda:run(budget=0)),
       ("M9 ROM 首站操作码翻转（md5 钉）","G0",lambda:run(rom=ROMFLIP))]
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
    print("%-8s %-44s 期望 %s | %s"%(v,name,want,(txt2.strip().splitlines()[-1] if first is None else "FAIL "+first)[:96]))
print("电池格=%d BASE=%d CAUGHT=%d VACUOUS=%d BAD=%d"%(len(CELLS)+1,1,caught,vacuous,bad))
ok=base_ok and caught==len(CELLS) and vacuous==0 and bad==0
print(("PASS 电池：基准过／%d 道突变全落在指定闸"%len(CELLS)) if ok else "FAIL 电池不过")
raise SystemExit(0 if ok else 1)
