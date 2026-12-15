#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b99 写入值算式判据：每一笔 $0316..$031C 写的值，从哪条指令、哪个源算出来（取证批）。

零规则落地：不命名 R-MOVE-2／R-MOVE-3、候选派发模型措辞不动、不接 Game::tick()、
implementations/rust/** 零改动、p5b／p83-p98 的 tools／evidence 一字未动、
sabotage 零改动零 stage、machines/apple2-golden 零接触。

一条问题：P5b97 把写归到例程，P5b98 把 caller 取到手，剩「写进去的值从哪条指令算出来」。
本判据钉住三件事（都是**读数**，不是规则）：
  · 每一笔写都定到一条 def，且按 ROM 操作数字节＋该行寄存器复算的值＝post（裁剪器 V4 已硬闸，
    本件把**桶的分布**与**每站的 def**钉成常量，改一个字节就红）；
  · ROM 源读数逐笔＝仓库 ROM 字节（V6），表址与表值钉成常量（这条是完全独立的腿）；
  · 折半桶两问齐：lsr 吃掉的 A＝本格 pre，且喂它的入口指令读的就是这一格。
★每带常量＝**这条带上观察到的值集合**，不是 ROM 可能值域（P5b97 勘正过的错法不再犯）；
  换带或换帧预算＝换读数，全部常量要重算（见 evidence/p99_bandset.txt）。
用法: python3 evidence/p99_dist7_val_check.py --dir=<目录> [--pass=A]
"""
import argparse,json,os,re,sys
ap_=argparse.ArgumentParser()
ap_.add_argument("--dir",default="/tmp/p99_acc")
ap_.add_argument("--pass",dest="pass_",default="A")
A=ap_.parse_args()
args_dir=os.path.abspath(A.dir); PASS=A.pass_
print("# 档 %s 目录 %s"%(PASS,args_dir),file=sys.stderr)   # stdout 与档位无关 ⇒ A/B 两份 stdout 必须逐字节

WS=os.path.abspath(os.path.join(os.path.dirname(__file__),".."))
BANDS=[("tape_fuzz_long",2600),("tape_advL4",4200),("tape_play1",6000)]
BAND=json.loads(r"""{"tape_advL4": {"carryN": 7, "decay": 166, "defEntrySplit": 0, "enAttached": 311, "foldEntrySplit": 1, "foldN": 166, "insnHookOk": 521, "ioSkip": 33, "kernels": 1461, "noopShell": 0, "okN": 311, "pair": [1461, 0, 0], "ramCells": {}, "romLeg": 61, "romTables": {"ph$08240": {"ea": {"ea:$8240": 28}, "n": 28, "vals": {"val:4": 28}}, "ph$08242": {"ea": {"ea:$8242": 27}, "n": 27, "vals": {"val:2": 27}}, "ph$08243": {"ea": {"ea:$8243": 6}, "n": 6, "vals": {"val:2": 6}}}, "shellHookOk": 24, "sitesDefs": {"ph$081ce": ["ph$081cd lsr"], "ph$08204": ["ph$08201 lda"], "ph$0826e": ["ph$0826d tya"], "ph$08674": ["ph$08672 lda"], "ph$086bb": ["ph$086b9 lda"], "ph$086e0": ["ph$086de lda"], "ph$08703": ["ph$08701 lda"], "ph$08726": ["ph$08724 lda"], "ph$08749": ["ph$08747 lda"], "ph$08774": ["ph$08772 lda"], "ph$087ce": ["ph$087cc lda"], "ph$08812": ["ph$08810 lda"], "ph$088ac": ["ph$088aa lda"], "ph$0890e": ["ph$0890c lda"], "ph$08c94": ["ph$08c92 lda"], "ph$08d52": ["ph$08d50 lda"], "ph$08d9d": ["ph$08d9b lda"], "ph$08e5a": ["ph$08e58 lda"], "ph$09336": ["ph$09334 lda"], "ph$1fd7b": ["ph$1fd6e pha"]}, "sitesKinds": {"ph$081ce": {"shift": 166}, "ph$08204": {"mem:rom": 61}, "ph$0826e": {"tx": 18}, "ph$08674": {"imm": 2}, "ph$086bb": {"imm": 3}, "ph$086e0": {"imm": 5}, "ph$08703": {"imm": 1}, "ph$08726": {"imm": 3}, "ph$08749": {"imm": 4}, "ph$08774": {"imm": 5}, "ph$087ce": {"imm": 1}, "ph$08812": {"imm": 2}, "ph$088ac": {"imm": 1}, "ph$0890e": {"imm": 1}, "ph$08c94": {"imm": 15}, "ph$08d52": {"imm": 1}, "ph$08d9d": {"imm": 13}, "ph$08e5a": {"imm": 1}, "ph$09336": {"imm": 1}, "ph$1fd7b": {"carryIn": 7}}, "sitesN": {"ph$081ce": 166, "ph$08204": 61, "ph$0826e": 18, "ph$08674": 2, "ph$086bb": 3, "ph$086e0": 5, "ph$08703": 1, "ph$08726": 3, "ph$08749": 4, "ph$08774": 5, "ph$087ce": 1, "ph$08812": 2, "ph$088ac": 1, "ph$0890e": 1, "ph$08c94": 15, "ph$08d52": 1, "ph$08d9d": 13, "ph$08e5a": 1, "ph$09336": 1, "ph$1fd7b": 7}, "sitesRout": {"ph$081ce": "slot_decay_tail_81ca", "ph$08204": "slot_restart_tail_81f2", "ph$0826e": "slot_timer_preset_825c", "ph$08674": "anim6_timer_866b", "ph$086bb": "anim7_timer_86b2", "ph$086e0": "anim8_timer_86d7", "ph$08703": "anim7_relay18_86fa", "ph$08726": "anim8_relay18_871d", "ph$08749": "anim9_hold_8740", "ph$08774": "state26_gate_876b", "ph$087ce": "pose7scale_a_87bf", "ph$08812": "pose7scale_b_8803", "ph$088ac": "pose7_bfstate_889d", "ph$0890e": "pose7_refresh2_88ff", "ph$08c94": "slot_stream_arm_8c86", "ph$08d52": "state13_flip_8d49", "ph$08d9d": "state15_init_8d91", "ph$08e5a": "knockback_state19_8e4c", "ph$09336": "state28_partnerlock_9321", "ph$1fd7b": "page4_fill_shift"}, "sitesVals": {"ph$081ce": {"val:0": 151, "val:1": 10, "val:2": 5}, "ph$08204": {"val:2": 33, "val:4": 28}, "ph$0826e": {"val:5": 18}, "ph$08674": {"val:0": 2}, "ph$086bb": {"val:0": 3}, "ph$086e0": {"val:0": 5}, "ph$08703": {"val:0": 1}, "ph$08726": {"val:0": 3}, "ph$08749": {"val:0": 4}, "ph$08774": {"val:0": 5}, "ph$087ce": {"val:2": 1}, "ph$08812": {"val:3": 2}, "ph$088ac": {"val:7": 1}, "ph$0890e": {"val:2": 1}, "ph$08c94": {"val:0": 15}, "ph$08d52": {"val:0": 1}, "ph$08d9d": {"val:0": 13}, "ph$08e5a": {"val:3": 1}, "ph$09336": {"val:0": 1}, "ph$1fd7b": {"val:0": 7}}, "splitEntry": 3, "unfed": 60, "valStat": {"carryIn": 7, "imm": 59, "mem:rom": 61, "shift": 166, "tx": 18}, "winF": null, "winKinds": null, "writersAll": ["anim6_timer_866b", "anim7_relay18_86fa", "anim7_timer_86b2", "anim8_relay18_871d", "anim8_timer_86d7", "anim9_hold_8740", "knockback_state19_8e4c", "page4_fill_shift", "pose7_bfstate_889d", "pose7_refresh2_88ff", "pose7_timer_c_89a6", "pose7scale_a_87bf", "pose7scale_b_8803", "slot_decay_tail_81ca", "slot_init_tail_a_8343", "slot_init_tail_b_83ad", "slot_restart_tail_81f2", "slot_stream_arm_8c86", "slot_timer_preset_825c", "state06_watch_9247", "state13_flip_8d49", "state15_init_8d91", "state26_gate_876b", "state28_partnerlock_9321"], "writersIdle": ["pose7_timer_c_89a6", "slot_init_tail_a_8343", "slot_init_tail_b_83ad", "state06_watch_9247"], "writes": 311, "zero": [0, 0, 0, 0, 0, 0, 0, 0, 0, 33]}, "tape_fuzz_long": {"carryN": 7, "decay": 230, "defEntrySplit": 0, "enAttached": 322, "foldEntrySplit": 0, "foldN": 230, "insnHookOk": 521, "ioSkip": 31, "kernels": 715, "noopShell": 0, "okN": 322, "pair": [715, 0, 0], "ramCells": {}, "romLeg": 34, "romTables": {"ph$08240": {"ea": {"ea:$8240": 11}, "n": 11, "vals": {"val:4": 11}}, "ph$08242": {"ea": {"ea:$8242": 23}, "n": 23, "vals": {"val:2": 23}}}, "shellHookOk": 24, "sitesDefs": {"ph$081ce": ["ph$081cd lsr"], "ph$08204": ["ph$08201 lda"], "ph$0826e": ["ph$0826d tya"], "ph$0834f": ["ph$0834d lda"], "ph$083b9": ["ph$083b7 lda"], "ph$08674": ["ph$08672 lda"], "ph$086bb": ["ph$086b9 lda"], "ph$086e0": ["ph$086de lda"], "ph$08774": ["ph$08772 lda"], "ph$08812": ["ph$08810 lda"], "ph$089b5": ["ph$089b3 lda"], "ph$08c94": ["ph$08c92 lda"], "ph$08d9d": ["ph$08d9b lda"], "ph$09250": ["ph$0924e lda"], "ph$1fd7b": ["ph$1fd6e pha"]}, "sitesKinds": {"ph$081ce": {"shift": 230}, "ph$08204": {"mem:rom": 34}, "ph$0826e": {"tx": 4}, "ph$0834f": {"imm": 3}, "ph$083b9": {"imm": 3}, "ph$08674": {"imm": 5}, "ph$086bb": {"imm": 2}, "ph$086e0": {"imm": 4}, "ph$08774": {"imm": 3}, "ph$08812": {"imm": 1}, "ph$089b5": {"imm": 2}, "ph$08c94": {"imm": 12}, "ph$08d9d": {"imm": 10}, "ph$09250": {"imm": 2}, "ph$1fd7b": {"carryIn": 7}}, "sitesN": {"ph$081ce": 230, "ph$08204": 34, "ph$0826e": 4, "ph$0834f": 3, "ph$083b9": 3, "ph$08674": 5, "ph$086bb": 2, "ph$086e0": 4, "ph$08774": 3, "ph$08812": 1, "ph$089b5": 2, "ph$08c94": 12, "ph$08d9d": 10, "ph$09250": 2, "ph$1fd7b": 7}, "sitesRout": {"ph$081ce": "slot_decay_tail_81ca", "ph$08204": "slot_restart_tail_81f2", "ph$0826e": "slot_timer_preset_825c", "ph$0834f": "slot_init_tail_a_8343", "ph$083b9": "slot_init_tail_b_83ad", "ph$08674": "anim6_timer_866b", "ph$086bb": "anim7_timer_86b2", "ph$086e0": "anim8_timer_86d7", "ph$08774": "state26_gate_876b", "ph$08812": "pose7scale_b_8803", "ph$089b5": "pose7_timer_c_89a6", "ph$08c94": "slot_stream_arm_8c86", "ph$08d9d": "state15_init_8d91", "ph$09250": "state06_watch_9247", "ph$1fd7b": "page4_fill_shift"}, "sitesVals": {"ph$081ce": {"val:0": 213, "val:1": 11, "val:2": 6}, "ph$08204": {"val:2": 23, "val:4": 11}, "ph$0826e": {"val:5": 4}, "ph$0834f": {"val:0": 3}, "ph$083b9": {"val:4": 3}, "ph$08674": {"val:0": 5}, "ph$086bb": {"val:0": 2}, "ph$086e0": {"val:0": 4}, "ph$08774": {"val:0": 3}, "ph$08812": {"val:3": 1}, "ph$089b5": {"val:5": 2}, "ph$08c94": {"val:0": 12}, "ph$08d9d": {"val:0": 10}, "ph$09250": {"val:0": 2}, "ph$1fd7b": {"val:0": 7}}, "splitEntry": 0, "unfed": 46, "valStat": {"carryIn": 7, "imm": 47, "mem:rom": 34, "shift": 230, "tx": 4}, "winF": null, "winKinds": null, "writersAll": ["anim6_timer_866b", "anim7_relay18_86fa", "anim7_timer_86b2", "anim8_relay18_871d", "anim8_timer_86d7", "anim9_hold_8740", "knockback_state19_8e4c", "page4_fill_shift", "pose7_bfstate_889d", "pose7_refresh2_88ff", "pose7_timer_c_89a6", "pose7scale_a_87bf", "pose7scale_b_8803", "slot_decay_tail_81ca", "slot_init_tail_a_8343", "slot_init_tail_b_83ad", "slot_restart_tail_81f2", "slot_stream_arm_8c86", "slot_timer_preset_825c", "state06_watch_9247", "state13_flip_8d49", "state15_init_8d91", "state26_gate_876b", "state28_partnerlock_9321"], "writersIdle": ["anim7_relay18_86fa", "anim8_relay18_871d", "anim9_hold_8740", "knockback_state19_8e4c", "pose7_bfstate_889d", "pose7_refresh2_88ff", "pose7scale_a_87bf", "state13_flip_8d49", "state28_partnerlock_9321"], "writes": 322, "zero": [0, 0, 0, 0, 0, 0, 0, 0, 0, 31]}, "tape_play1": {"carryN": 7, "decay": 724, "defEntrySplit": 0, "enAttached": 878, "foldEntrySplit": 1, "foldN": 724, "insnHookOk": 521, "ioSkip": 26, "kernels": 1623, "noopShell": 0, "okN": 879, "pair": [1623, 0, 0], "ramCells": {}, "romLeg": 69, "romTables": {"ph$08240": {"ea": {"ea:$8240": 13}, "n": 13, "vals": {"val:4": 13}}, "ph$08242": {"ea": {"ea:$8242": 56}, "n": 56, "vals": {"val:2": 56}}}, "shellHookOk": 24, "sitesDefs": {"ph$081ce": ["ph$081cd lsr"], "ph$08204": ["ph$08201 lda"], "ph$0826e": ["ph$0826d tya"], "ph$083b9": ["ph$083b7 lda"], "ph$083db": ["ph$083d9 lda"], "ph$08674": ["ph$08672 lda"], "ph$086bb": ["ph$086b9 lda"], "ph$086e0": ["ph$086de lda"], "ph$08703": ["ph$08701 lda"], "ph$08726": ["ph$08724 lda"], "ph$08749": ["ph$08747 lda"], "ph$08774": ["ph$08772 lda"], "ph$087ce": ["ph$087cc lda"], "ph$08812": ["ph$08810 lda"], "ph$08c94": ["ph$08c92 lda"], "ph$08d9d": ["ph$08d9b lda"], "ph$08e5a": ["ph$08e58 lda"], "ph$09250": ["ph$0924e lda"], "ph$1fd7b": ["ph$1fd6e pha"]}, "sitesKinds": {"ph$081ce": {"shift": 724}, "ph$08204": {"mem:rom": 69}, "ph$0826e": {"tx": 10}, "ph$083b9": {"imm": 1}, "ph$083db": {"imm": 1}, "ph$08674": {"imm": 12}, "ph$086bb": {"imm": 3}, "ph$086e0": {"imm": 3}, "ph$08703": {"imm": 3}, "ph$08726": {"imm": 3}, "ph$08749": {"imm": 6}, "ph$08774": {"imm": 7}, "ph$087ce": {"imm": 4}, "ph$08812": {"imm": 3}, "ph$08c94": {"imm": 13}, "ph$08d9d": {"imm": 5}, "ph$08e5a": {"imm": 4}, "ph$09250": {"imm": 1}, "ph$1fd7b": {"carryIn": 7}}, "sitesN": {"ph$081ce": 724, "ph$08204": 69, "ph$0826e": 10, "ph$083b9": 1, "ph$083db": 1, "ph$08674": 12, "ph$086bb": 3, "ph$086e0": 3, "ph$08703": 3, "ph$08726": 3, "ph$08749": 6, "ph$08774": 7, "ph$087ce": 4, "ph$08812": 3, "ph$08c94": 13, "ph$08d9d": 5, "ph$08e5a": 4, "ph$09250": 1, "ph$1fd7b": 7}, "sitesRout": {"ph$081ce": "slot_decay_tail_81ca", "ph$08204": "slot_restart_tail_81f2", "ph$0826e": "slot_timer_preset_825c", "ph$083b9": "slot_init_tail_b_83ad", "ph$083db": "slot_init_tail_b_83ad", "ph$08674": "anim6_timer_866b", "ph$086bb": "anim7_timer_86b2", "ph$086e0": "anim8_timer_86d7", "ph$08703": "anim7_relay18_86fa", "ph$08726": "anim8_relay18_871d", "ph$08749": "anim9_hold_8740", "ph$08774": "state26_gate_876b", "ph$087ce": "pose7scale_a_87bf", "ph$08812": "pose7scale_b_8803", "ph$08c94": "slot_stream_arm_8c86", "ph$08d9d": "state15_init_8d91", "ph$08e5a": "knockback_state19_8e4c", "ph$09250": "state06_watch_9247", "ph$1fd7b": "page4_fill_shift"}, "sitesVals": {"ph$081ce": {"val:0": 692, "val:1": 32}, "ph$08204": {"val:2": 56, "val:4": 13}, "ph$0826e": {"val:5": 10}, "ph$083b9": {"val:4": 1}, "ph$083db": {"val:0": 1}, "ph$08674": {"val:0": 12}, "ph$086bb": {"val:0": 3}, "ph$086e0": {"val:0": 3}, "ph$08703": {"val:0": 3}, "ph$08726": {"val:0": 3}, "ph$08749": {"val:0": 6}, "ph$08774": {"val:0": 7}, "ph$087ce": {"val:2": 4}, "ph$08812": {"val:3": 3}, "ph$08c94": {"val:0": 13}, "ph$08d9d": {"val:0": 5}, "ph$08e5a": {"val:3": 4}, "ph$09250": {"val:0": 1}, "ph$1fd7b": {"val:0": 7}}, "splitEntry": 1, "unfed": 64, "valStat": {"carryIn": 7, "imm": 69, "mem:rom": 69, "shift": 724, "tx": 10}, "winF": 3227, "winKinds": {"imm": 69, "mem:rom": 69, "shift": 721, "tx": 10}, "writersAll": ["anim6_timer_866b", "anim7_relay18_86fa", "anim7_timer_86b2", "anim8_relay18_871d", "anim8_timer_86d7", "anim9_hold_8740", "knockback_state19_8e4c", "page4_fill_shift", "pose7_bfstate_889d", "pose7_refresh2_88ff", "pose7_timer_c_89a6", "pose7scale_a_87bf", "pose7scale_b_8803", "slot_decay_tail_81ca", "slot_init_tail_a_8343", "slot_init_tail_b_83ad", "slot_restart_tail_81f2", "slot_stream_arm_8c86", "slot_timer_preset_825c", "state06_watch_9247", "state13_flip_8d49", "state15_init_8d91", "state26_gate_876b", "state28_partnerlock_9321"], "writersIdle": ["pose7_bfstate_889d", "pose7_refresh2_88ff", "pose7_timer_c_89a6", "slot_init_tail_a_8343", "state13_flip_8d49", "state28_partnerlock_9321"], "writes": 879, "zero": [0, 0, 0, 0, 0, 0, 0, 0, 0, 26]}}""")
CROSS=json.loads(r"""{"foldTotal": [1120, 164], "kinds": [["carryIn", "imm", "mem:rom", "shift", "tx"]], "romTabs": [["ph$08240", "ph$08242", "ph$08243"]], "split": [4, 2, 0, 0], "unfed": [46, 60, 64], "valTotal": [1512], "writers": ["anim6_timer_866b", "anim7_relay18_86fa", "anim7_timer_86b2", "anim8_relay18_871d", "anim8_timer_86d7", "anim9_hold_8740", "knockback_state19_8e4c", "page4_fill_shift", "pose7_bfstate_889d", "pose7_refresh2_88ff", "pose7_timer_c_89a6", "pose7scale_a_87bf", "pose7scale_b_8803", "slot_decay_tail_81ca", "slot_init_tail_a_8343", "slot_init_tail_b_83ad", "slot_restart_tail_81f2", "slot_stream_arm_8c86", "slot_timer_preset_825c", "state06_watch_9247", "state13_flip_8d49", "state15_init_8d91", "state26_gate_876b", "state28_partnerlock_9321"], "writersN": 24}""")
FILL="ph$1fd7b"
ok_n=0
out=[]
def leg(name,cond,note=""):
    global ok_n
    if cond: ok_n+=1; out.append("  [OK]   %s %s"%(name,note))
    else: out.append("  [FAIL] %s %s"%(name,note)); return False
    return True
def eq(name,a,b,note=""):
    return leg(name,a==b,"%s=%s"%(note+" " if note else "",json.dumps(a,ensure_ascii=False)[:150])
               +("" if a==b else "  期望="+json.dumps(b,ensure_ascii=False)[:150]))

def load(p):
    with open(p,encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]

fails=0
for tb,_bud in BANDS:
    bd=BAND[tb]
    ap=os.path.join(args_dir,"%s_dist7_val_channel_%s.jsonl"%(PASS,tb))
    R=load(ap); M=R[0]; rows=R[1:]
    V=[r for r in rows if r.get("t")=="v"]; K=[r for r in rows if r.get("t")=="k"]
    out.append("== 带 %s ==" % tb)
    eq("%s.schema"%tb,[M.get("schema"),M.get("tape"),M.get("srcSchema")],
       ["dd2-dist7-val/v1",tb,"dd2-dist7-stream/v3"],"口径三件套")
    eq("%s.counts"%tb,[M["counts"]["writes"],M["counts"]["kernels"],len(V),len(K)],
       [bd["writes"],bd["kernels"],bd["writes"],bd["kernels"]],"写／内核笔数⇄行数")
    rg=M["ring"]
    eq("%s.ring"%tb,[rg["insnHookOk"],rg["shellHookOk"],rg["installNoFn"],rg["insnNoFn"],rg["ioSkip"],rg["trTail"]],
       [bd["insnHookOk"],bd["shellHookOk"],0,0,bd["ioSkip"],48],"指令环装钩面")
    eq("%s.enAttach"%tb,[M["trAttached"],M["enAttached"],rg["trAttached"]],
       [bd["writes"],bd["enAttached"],bd["writes"]],"tr／en 落字段")
    eq("%s.valStat"%tb,M["valStat"],bd["valStat"],"值算式桶直方")
    eq("%s.ok"%tb,[M["badN"],M["okN"],M["counts"]["writes"]],[0,bd["okN"],bd["writes"]],"复算全中")
    eq("%s.zero"%tb,[M["eaMismatch"],M["romMismatch"],M["tailBad"],M["unhandledCls"],M["unhandledArith"],
                     M["noBackfill"],M["enMissing"],M["ioSrc"],M["jMode"],rg.get("physOfCaliberBad",0)],
       bd["zero"],"十个「必须为零／登记值」")
    eq("%s.noop"%tb,[rg["noopShell"],M["noopShell"]],[bd["noopShell"],bd["noopShell"]],"空入口（重入即 return 的入口壳）")
    eq("%s.split"%tb,[rg["noopShell"],M["noopShell"],rg["splitEntry"],M["splitEntry"],
                     M["defEntrySplit"],M["foldEntrySplit"]],
       [bd["noopShell"],bd["noopShell"],bd["splitEntry"],bd["splitEntry"],
        bd["defEntrySplit"],bd["foldEntrySplit"]],"入口边界返回分类（空入口／拆分入口／def 侧／折半入口侧）")
    leg("%s.noopZero"%tb,M["noopShell"]==0,"本带没有 busy 让位的真重入空入口（登记值 %d）"%M["noopShell"])
    leg("%s.splitSplitLeg"%tb,M["foldEntrySplit"]<=M["foldN"],"折半入口侧拆分（%d）不超过折半总数（%d）"%(M["foldEntrySplit"],M["foldN"]))
    eq("%s.romLeg"%tb,M["romLeg"],bd["romLeg"],"ROM 源读数腿笔数（逐笔与仓库 ROM 字节对拍）")
    eq("%s.fold"%tb,[M["foldN"],M["foldAok"],M["foldEntryok"]],
       [bd["foldN"],bd["foldN"],bd["foldN"]],"折半两问（A＝pre／入口读的就是这一格）")
    eq("%s.foldRows"%tb,sum(1 for r in V if r.get("fold")),bd["foldN"],"行上 fold 旗标条数⇄桶数")
    eq("%s.sitesN"%tb,{ip:M["sites"][ip]["n"] for ip in M["sites"]},bd["sitesN"],"每站笔数")
    eq("%s.sitesRout"%tb,{ip:M["sites"][ip]["rout"] for ip in M["sites"]},bd["sitesRout"],"每站例程")
    eq("%s.sitesKinds"%tb,{ip:M["sites"][ip]["kinds"] for ip in M["sites"]},bd["sitesKinds"],"每站桶")
    eq("%s.sitesDefs"%tb,{ip:sorted(M["sites"][ip]["defs"]) for ip in M["sites"]},
       {k:sorted(v) for k,v in bd["sitesDefs"].items()},"每站 def 指令址")
    eq("%s.sitesVals"%tb,{ip:M["sites"][ip]["vals"] for ip in M["sites"]},bd["sitesVals"],"每站写入值直方")
    eq("%s.romTables"%tb,M["romTables"],bd["romTables"],"ROM 表址⇄笔数⇄值⇄ea")
    eq("%s.ramCells"%tb,M["ramCells"],bd["ramCells"],"RAM 源（三带应为空＝距离参数不从别的 RAM 单元取）")
    # 现算腿（不读 meta 的登记值）
    cy=[r for r in V if r["kind"]=="carryIn"]
    leg("%s.carry"%tb,all(r["ok"] and r["en"] and r["en"].get(r["reg"])==r["post"] for r in cy),
        "carryIn %d 笔：入口寄存器值＝post"%len(cy))
    eq("%s.carryN"%tb,[len(cy),M["carryOk"]],[bd["carryN"],bd["carryN"]],"carryIn 条数")
    sh=[r for r in V if r["kind"]=="shift"]
    leg("%s.foldEach"%tb,all(r["pre"]>>1==r["post"] for r in sh),"折半桶逐行 pre>>1＝post（%d 笔）"%len(sh))
    immn=[r for r in V if r["kind"]=="imm"]
    leg("%s.immRom"%tb,all(int(r["def"]["op"].replace("$",""),16)==0xa9 for r in immn),"立即数桶 def 全是 ROM 的 lda #（%d 笔）"%len(immn))
    # 配对与 unfed：python 独立复算（不经裁剪器）
    per={s2:[] for s2 in range(7)}; fed=set()
    for r in V: per[r["slot"]].append(r)
    pn=pb=pv=0
    for k in K:
        lo=[q for q in per[k["s"]] if q["i"]<k["i"]]
        if not lo: pn+=1
        elif lo[-1]["post"]==k["d"]: pv+=1; fed.add(lo[-1]["i"])
        else: pb+=1
    eq("%s.pair"%tb,[M["pairOk"],M["pairBad"],M["pairNone"]],[bd["pair"][0],bd["pair"][1],bd["pair"][2]],
       "内核 d⇄同槽最后一笔写")
    eq("%s.pairPy"%tb,[pv,pb,pn],[bd["pair"][0],bd["pair"][1],bd["pair"][2]],"同一条腿 python 复算")
    eq("%s.unfed"%tb,[M["unfed"],len([r for r in V if r["i"] not in fed])],[bd["unfed"],bd["unfed"]],
       "写入≠生效（件登记⇄python 复算）")
    if bd.get("winKinds") is not None:
        wk={}
        for r in V:
            if r["f"]>=bd["winF"]: wk[r["kind"]]=wk.get(r["kind"],0)+1
        eq("%s.winKinds"%tb,wk,bd["winKinds"],"已发表窗 f>=%d 内的桶直方"%bd["winF"])
    eq("%s.writersIdle"%tb,sorted(M["writersIdle"]),sorted(bd["writersIdle"]),"本带没跑到的写手例程")
    leg("%s.order"%tb,all(V[i]["i"]<V[i+1]["i"] for i in range(len(V)-1)) and
        [r["ks"] for r in K]==list(range(1,len(K)+1)),"v 行序号递增＋k 行 ks 连续")
    BANDNM=tb[5:] if tb.startswith("tape_") else tb
    cs=open(os.path.join(WS,"evidence","p98_checksums.txt"),encoding="utf-8").read().split("\n")
    want=[l.split()[0] for l in cs if l.strip().endswith("p98_dist7_rp_channel_tape_%s.jsonl"%BANDNM)]
    eq("%s.p98sha"%tb,M["p98Sha"][:16],(want[0][:16] if want else "?"),"对照件 sha⇄已发表 checksums")
    P98=load(os.path.join(WS,"evidence","p98_dist7_rp_channel_tape_%s.jsonl"%BANDNM))
    p98w=len([r for r in P98 if r.get("t")=="w"]); p98k=len([r for r in P98 if r.get("t")=="k"])
    eq("%s.x98counts"%tb,[p98w,p98k],[bd["writes"],bd["kernels"]],"上一批入库通道件行数字")
    fed98=set(r["wI"] for r in P98 if r.get("t")=="k" and r.get("wI"))
    eq("%s.x98unfed"%tb,len([r for r in P98 if r.get("t")=="w" and r["i"] not in fed98]),bd["unfed"],
       "unfed 在 p98 件里独立复算同数")
    eq("%s.x98decay"%tb,[M["sites"].get("ph$081ce",{}).get("n"),M["valStat"].get("shift")],
       [bd["decay"],bd["foldN"]],"折半站笔数⇄shift 桶（P5b97 发表口径）")
    eq("%s.x98restart"%tb,sum(M["romTables"][k]["n"] for k in M["romTables"]),
       M["sites"].get("ph$08204",{}).get("n"),"ROM 表读全部出自重开尾一站")
    out.append("")
# ── 跨带腿 ──
out.append("== 跨带腿 ==")
obs={}
for tb,_ in BANDS: obs[tb]=set(BAND[tb]["writersAll"])-set(BAND[tb]["writersIdle"])
u=set().union(*obs.values())
leg("C.writersUnion",len(u)==CROSS["writersN"] and u==set(CROSS["writers"]),"三条带观察到的写手例程并集=%d（清单=%d）"%(len(u),CROSS["writersN"]))
r98=set()
for tb,_ in BANDS:
    bn=tb[5:] if tb.startswith("tape_") else tb
    for r in load(os.path.join(WS,"evidence","p98_dist7_rp_channel_tape_%s.jsonl"%bn))[:1]:
        r98|=set(v["rout"] for v in r["sites"].values())
leg("C.writersUnionEqSites98",u==r98,"并集⇄三条带 p98 件例程并集（V2 交给本件的那条腿）")
eq("C.unfed",[BAND[tb]["unfed"] for tb,_ in BANDS],CROSS["unfed"],"三带写入≠生效笔数")
eq("C.valTotal",[sum(sum(BAND[tb]["valStat"].values()) for tb,_ in BANDS)],CROSS["valTotal"],"三带写笔数合计")
eq("C.fold",[sum(BAND[tb]["foldN"] for tb,_ in BANDS),sum(BAND[tb]["romLeg"] for tb,_ in BANDS)],
   CROSS["foldTotal"],"三带折半笔数／ROM 源笔数")
eq("C.romTabs",[sorted(set(k for tb,_ in BANDS for k in BAND[tb]["romTables"]))],CROSS["romTabs"],"三带 ROM 表址并集")
eq("C.kinds",[sorted(set(k for tb,_ in BANDS for k in BAND[tb]["valStat"]))],CROSS["kinds"],"三带值算式桶并集")
eq("C.split",[sum(BAND[tb]["splitEntry"] for tb,_ in BANDS),sum(BAND[tb]["foldEntrySplit"] for tb,_ in BANDS),
              sum(BAND[tb]["defEntrySplit"] for tb,_ in BANDS),sum(BAND[tb]["noopShell"] for tb,_ in BANDS)],
   CROSS["split"],"三带入口边界分类合计（拆分入口／折半入口侧／def 侧／空入口）")

txt="\n".join(out)
print(txt)
bad=txt.count("[FAIL]")
print("总计 FAIL=%d（OK 腿 %d 条）"%(bad,ok_n))
sys.exit(1 if bad else 0)
