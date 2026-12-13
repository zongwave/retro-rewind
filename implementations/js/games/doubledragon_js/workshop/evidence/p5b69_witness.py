#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b69 证人：从 b*.jsonl 事件流＋ROM 实字节独立复算本批读数（不信工具的标签）。

判据（每条报错串以判据标签开头，供电池机械归因）
  A  事件流自洽：s 全局唯一且严格单调；W／O／X 笔数与 pin 合；发布窗（f≥from）旗标现算复算。
  B★ 括号闭合性栈式重放：只用 O／X 事件重放两条链的括号——每条 X 必须弹回同链同 idx 同槽的
     开括号；深度恒 0（不嵌套、不混层）；span＝X.f−O.f；
     窗口内中断两条关系分开核：Σ 逐窗口中断**笔数**＝中断计数器的窗内中断，有中断的**窗口数**＝WSTAT.nmiInWin；
     跨发布窗开口＝0（这条不成立则 E★ 的「jsonl 里只有发布窗内窗口」前提失效，必须先看 B★）。
  C★ 派发目标＝ROM 表字节：逐条 O 事件用 ROM[表基址＋2×idx] 现算目标（C6 基址 ph$080ca，
     C12 基址 ph$180a4，两条链逻辑区间重叠 ⇒ 必须按 phys 分家），与事件 tgt 逐笔相等；
     标签逐条钉回 idiom 名册区间（名册由 `tools/idiom_spans.js` 导出后按 phys 现查，不采信事件里的字符串）；
     目标形态只有三种：名册首址／首址但名字不带地址后缀／指向例程内部那条 RTS（该址实字节必须是 `$60`）。
  D★ 跨批口径恒等：本批 fam i43 的站级多重集 n／win／winLd／low7／rmwRead／mn／rmwForm／labSS
     与**已入库**的 p5b68_pin_band{N}.json.siteRows 逐站相等、站点集合相等 ⇒ 本批没有动写流口径。
  E★ 窗口归属与 ambient 归属独立复算：只用 O／X 事件重建括号栈与「同槽最近一次派发」，
     对每条发布窗内写事件重算 cls／clsChain／wchain／widx／whdl／wslot／wdepth／ws／wf／amb6／amb12，
     与工具登记逐字段相等；`inWindow` 计数现算复算。
  F  向量表通道分档恒等：cap＝ok＋bad＋intr（逐链）；bad＝0／romBad＝0／pairBad＝0；
     形状签名白名单只有 `2:` 与 `4:01`（跨页 dummy 恰好两笔、且只跟真的跨页那笔）；
     中断劈开档只允许「两笔真读仍按序」的签名；cap 必须等于该链的开括号数；
     括号外读表区的 `other`（既不像 lda abs,Y 丢弃读也不像相对跳转丢弃读）硬零。
  G  计数器恒等＋机器判据全零＋ANOM 空：两条链各自的钩计数链式相等；所有机器级不符项为 0；
     必需站位全部 hookable＝ok。
  I  钉住的绝对读数（逐带）：本批发表的数字全部进常量表，任何漂移即红（换带／改量具都要显式改表）。
  J  逐带钉档：向量表通道的形状档／中断劈开档／括号外表区读逐格（「读者→被读」＋笔数＋读者 phys＋档位），
     加派发目标标签档（(链,idx,handler,tgt,形态) 的派发笔数）逐格相等。
  K  括号外表区读的三档归类独立复算：`dummyBr` 逐格用 ROM 实字节算出被读址并与登记值相等（三件事同时成立），
     `dummyY` 逐格要求 pc−3 处＝`b9`；每格笔数与 outPh／outDum 逐链相加相等；`other` 由 F 硬零。

纪律：统计全部从事件流现算；pin 只用来对账与取名册；p5b68 钉档只读 `evidence/` 里的入库件。
用法: python3 evidence/p5b69_witness.py [runDir=/tmp/p69_run]"""
import json, os, re, subprocess, sys
from collections import Counter

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p69_run"
EV = os.path.join(WS, "evidence")
BANDS_ALL = [("tape_play1", 6000, 3227), ("tape_long", 6000, 0), ("tape_advance_p1", 12000, 0), ("tape_bot9", 12000, 0)]
# 电池可用 P69_BANDS 只跑部分带（jsonl 很大，单带快得多）；默认四带全跑
ACT = [int(x) for x in os.environ.get("P69_BANDS", "0,1,2,3").split(",") if x.strip() != ""]
assert ACT and all(0 <= b < 4 for b in ACT), "P69_BANDS 只能是 0..3 的组合"
TABLE_BASE = {"C6": 0x080ca, "C12": 0x180a4}     # phys 基址（两条链逻辑区间重叠，只能按 phys 分家）
PHYS_BASE = {"C6": 0x08000, "C12": 0x18000}      # 同一条链的窗口落在同一个 8K 槽里（表基址与目标址同一个 phys 页基）
RTS = 0x60                                        # C★ 用来裁决「向量指向例程内部那条返回指令」的机器字节
HOW_OK = {"C6": "pla@08068", "C12": "rts@180a3"}
SHAPE_OK = {"2:", "4:01"}
MACHINE_ZERO = ["spBad6", "slotBad6", "bridgeBad12", "closeNoMatch6", "closeNoMatch12",
                "raNot67", "xSlotMismatch6", "m19SlotMismatch6", "xSlotMismatch12",
                "vecMis6", "vecMis12", "aliasOpen6", "aliasOpen12", "aliasClose6", "aliasRts12",
                "open6NoFallthrough", "open12NoFallthrough", "open6Nested", "rtsNoCtx", "ctxNoHead",
                "rts12WordOther", "earlyUnexplained", "unclosedAtEnd", "straddle", "nestMixed"]
# ── 本批发表的绝对读数（钉档）。任何一格变了都必须显式改这张表并在证据文里写清理由。
# ★三张表由 `evidence/p5b69_fillpin.py` 从跑批读数机械生成（先 `P69_PINOUT` 导出，再回填），**不要手抄**。
# BEGIN PIN_ABS（band, c6:scan6, c6:gate6b7, c6:gate6b5, c6:jsr6, c6:winC6, c12:jsr12, c12:bplTaken, c12:beqTaken, c12:winC12, windows.total, writes.all, writes.winLd, writes.inWindow）
PIN_ABS = [
  (0, 6321, 2479, 0, 2479, 2361, 788, 45, 0, 742, 3222, 2064, 2014, 1422),
  (1, 8351, 4159, 60, 4099, 4099, 2156, 138, 0, 2018, 6117, 3064, 3052, 2492),
  (2, 13356, 6317, 21, 6296, 6296, 1610, 55, 0, 1555, 7851, 4615, 3875, 2754),
  (3, 33950, 11717, 76, 11641, 11641, 4735, 247, 0, 4488, 16129, 10259, 10212, 7009),
]
# END PIN_ABS
# BEGIN PIN_VEC（band, cap6, ok6, intr6, sig6, cap12, ok12, intr12, sig12, outPh6Rg, outPh12Rg）
PIN_VEC = [
  (0, 2479, 2472, 7, (('2:', 2009), ('4:01', 463)), 743, 742, 1, (('2:', 706), ('4:01', 36)), (('$81f6→$8119', 543, 'ph$081f6', 'dummyBr'),), (('$81c3→$8101', 58, 'ph$181c3', 'dummyY'), ('$81c3→$8105', 80, 'ph$181c3', 'dummyY'), ('$81c3→$8106', 2, 'ph$181c3', 'dummyY'), ('$81e5→$8105', 18, 'ph$181e5', 'dummyY'), ('$81e5→$8106', 1, 'ph$181e5', 'dummyY'))),
  (1, 4099, 4094, 5, (('2:', 2616), ('4:01', 1478)), 2018, 2017, 1, (('2:', 1639), ('4:01', 378)), (('$81f6→$8119', 308, 'ph$081f6', 'dummyBr'),), (('$81c3→$8100', 7, 'ph$181c3', 'dummyY'), ('$81c3→$8101', 118, 'ph$181c3', 'dummyY'), ('$81c3→$8102', 2, 'ph$181c3', 'dummyY'), ('$81c3→$8105', 24, 'ph$181c3', 'dummyY'))),
  (2, 6296, 6280, 16, (('2:', 3809), ('4:01', 2471)), 1555, 1555, 0, (('2:', 1431), ('4:01', 124)), (('$81f6→$8119', 927, 'ph$081f6', 'dummyBr'),), (('$81c3→$8101', 58, 'ph$181c3', 'dummyY'), ('$81c3→$8105', 80, 'ph$181c3', 'dummyY'), ('$81c3→$8106', 2, 'ph$181c3', 'dummyY'), ('$81e5→$8105', 18, 'ph$181e5', 'dummyY'), ('$81e5→$8106', 1, 'ph$181e5', 'dummyY'))),
  (3, 11641, 11614, 27, (('2:', 8928), ('4:01', 2686)), 4488, 4469, 19, (('2:', 3894), ('4:01', 575)), (('$81f6→$8119', 4554, 'ph$081f6', 'dummyBr'),), (('$81c3→$8100', 116, 'ph$181c3', 'dummyY'), ('$81c3→$8101', 1106, 'ph$181c3', 'dummyY'), ('$81c3→$8102', 66, 'ph$181c3', 'dummyY'), ('$81c3→$8103', 122, 'ph$181c3', 'dummyY'), ('$81c3→$8104', 304, 'ph$181c3', 'dummyY'), ('$81c3→$8105', 109, 'ph$181c3', 'dummyY'), ('$81c3→$8106', 279, 'ph$181c3', 'dummyY'))),
]
# END PIN_VEC
# BEGIN PIN_LABEL（band, [((chain, idx, handler, tgt, 目标形态), 派发笔数), ...]）
PIN_LABEL = [
  (0, ((('C12', 0, 'slot_pre_state1_8164', 33124, 'head'), 169), (('C12', 1, 'slot_pre_state0_8176', 33142, 'head'), 122), (('C12', 8, 'window_state35_8253', 33363, 'head'), 19), (('C12', 18, 'typepos_jsr_stub_8283', 33411, 'head'), 54), (('C12', 20, 'rts_lander_82f4', 33524, 'head'), 10), (('C12', 21, 'rts_lander_82f4', 33524, 'head'), 10), (('C12', 22, 'rts_lander_82f4', 33524, 'head'), 10), (('C12', 23, 'rts_lander_82f4', 33524, 'head'), 15), (('C12', 24, 'rts_lander_82f4', 33524, 'head'), 45), (('C12', 25, 'rts_lander_82f4', 33524, 'head'), 133), (('C12', 26, 'rts_lander_82f4', 33524, 'head'), 38), (('C12', 27, 'rts_lander_82f4', 33524, 'head'), 45), (('C12', 45, 'timer80_state_gate_8207', 33287, 'head'), 37), (('C12', 51, 'timer40_state_gate_822d', 33325, 'head'), 36), (('C6', 0, 'slot_decay_tail_81ca', 33226, 'head'), 724), (('C6', 1, 'slot_restart_tail_81f2', 33266, 'head'), 612), (('C6', 2, 'slot_timer_preset_825c', 33372, 'head'), 113), (('C6', 8, 'slot_init_tail_b_83ad', 33709, 'head'), 20), (('C6', 13, 'slot_offset_level_8542', 34114, 'head'), 130), (('C6', 18, 'anim6_timer_866b', 34411, 'head'), 93), (('C6', 20, 'anim7_timer_86b2', 34482, 'head'), 18), (('C6', 21, 'anim8_timer_86d7', 34519, 'head'), 18), (('C6', 22, 'anim7_relay18_86fa', 34554, 'head'), 18), (('C6', 23, 'anim8_relay18_871d', 34589, 'head'), 18), (('C6', 24, 'anim9_hold_8740', 34624, 'head'), 68), (('C6', 25, 'state26_gate_876b', 34667, 'head'), 140), (('C6', 26, 'pose7scale_a_87bf', 34751, 'head'), 42), (('C6', 27, 'pose7scale_b_8803', 34819, 'head'), 48), (('C6', 45, 'slot_stream_arm_8c86', 35974, 'head'), 118), (('C6', 51, 'state15_init_8d91', 36241, 'head'), 40), (('C6', 56, 'knockback_state19_8e4c', 36428, 'head'), 64), (('C6', 61, 'stream_pair_select_8f05', 36613, 'head'), 68), (('C6', 75, 'state06_watch_9247', 37447, 'head'), 12), (('C6', 89, 'state59_relay_97fb', 38907, 'head'), 115))),
  (1, ((('C12', 0, 'slot_pre_state1_8164', 33124, 'head'), 692), (('C12', 1, 'slot_pre_state0_8176', 33142, 'head'), 45), (('C12', 18, 'typepos_jsr_stub_8283', 33411, 'head'), 88), (('C12', 20, 'rts_lander_82f4', 33524, 'head'), 20), (('C12', 21, 'rts_lander_82f4', 33524, 'head'), 35), (('C12', 22, 'rts_lander_82f4', 33524, 'head'), 10), (('C12', 23, 'rts_lander_82f4', 33524, 'head'), 10), (('C12', 24, 'rts_lander_82f4', 33524, 'head'), 36), (('C12', 25, 'rts_lander_82f4', 33524, 'head'), 266), (('C12', 26, 'rts_lander_82f4', 33524, 'head'), 83), (('C12', 27, 'rts_lander_82f4', 33524, 'head'), 75), (('C12', 45, 'timer80_state_gate_8207', 33287, 'head'), 280), (('C12', 47, 'target_gate_stub_8172', 33141, 'inner_rts'), 24), (('C12', 51, 'timer40_state_gate_822d', 33325, 'head'), 330), (('C12', 59, 'target_gate_stub_8172', 33141, 'inner_rts'), 24), (('C6', 0, 'slot_decay_tail_81ca', 33226, 'head'), 1107), (('C6', 1, 'slot_restart_tail_81f2', 33266, 'head'), 394), (('C6', 2, 'slot_timer_preset_825c', 33372, 'head'), 194), (('C6', 13, 'slot_offset_level_8542', 34114, 'head'), 166), (('C6', 18, 'anim6_timer_866b', 34411, 'head'), 140), (('C6', 20, 'anim7_timer_86b2', 34482, 'head'), 60), (('C6', 21, 'anim8_timer_86d7', 34519, 'head'), 48), (('C6', 22, 'anim7_relay18_86fa', 34554, 'head'), 18), (('C6', 23, 'anim8_relay18_871d', 34589, 'head'), 24), (('C6', 24, 'anim9_hold_8740', 34624, 'head'), 78), (('C6', 25, 'state26_gate_876b', 34667, 'head'), 284), (('C6', 26, 'pose7scale_a_87bf', 34751, 'head'), 107), (('C6', 27, 'pose7scale_b_8803', 34819, 'head'), 80), (('C6', 31, 'pose7_refresh2_88ff', 35071, 'head'), 50), (('C6', 33, 'pose7_timer_b_896c', 35180, 'head'), 24), (('C6', 38, 'slot_service_main_8a5d', 35421, 'head'), 164), (('C6', 45, 'slot_stream_arm_8c86', 35974, 'head'), 414), (('C6', 47, 'state12_relay_8d0e', 36110, 'head'), 26), (('C6', 51, 'state15_init_8d91', 36241, 'head'), 367), (('C6', 56, 'knockback_state19_8e4c', 36428, 'head'), 86), (('C6', 59, 'jmp_state12_8ed5', 36565, 'head'), 26), (('C6', 61, 'stream_pair_select_8f05', 36613, 'head'), 127), (('C6', 89, 'state59_relay_97fb', 38907, 'head'), 115))),
  (2, ((('C12', 0, 'slot_pre_state1_8164', 33124, 'head'), 789), (('C12', 1, 'slot_pre_state0_8176', 33142, 'head'), 122), (('C12', 8, 'window_state35_8253', 33363, 'head'), 19), (('C12', 18, 'typepos_jsr_stub_8283', 33411, 'head'), 56), (('C12', 20, 'rts_lander_82f4', 33524, 'head'), 5), (('C12', 21, 'rts_lander_82f4', 33524, 'head'), 5), (('C12', 22, 'rts_lander_82f4', 33524, 'head'), 10), (('C12', 23, 'rts_lander_82f4', 33524, 'head'), 15), (('C12', 24, 'rts_lander_82f4', 33524, 'head'), 45), (('C12', 25, 'rts_lander_82f4', 33524, 'head'), 181), (('C12', 26, 'rts_lander_82f4', 33524, 'head'), 9), (('C12', 27, 'rts_lander_82f4', 33524, 'head'), 120), (('C12', 28, 'rts_lander_82f4', 33524, 'head'), 18), (('C12', 45, 'timer80_state_gate_8207', 33287, 'head'), 37), (('C12', 51, 'timer40_state_gate_822d', 33325, 'head'), 36), (('C12', 88, 'target_gate_stub_8172', 33141, 'inner_rts'), 88), (('C6', 0, 'slot_decay_tail_81ca', 33226, 'head'), 1818), (('C6', 1, 'slot_restart_tail_81f2', 33266, 'head'), 1025), (('C6', 2, 'slot_timer_preset_825c', 33372, 'head'), 281), (('C6', 8, 'slot_init_tail_b_83ad', 33709, 'head'), 20), (('C6', 13, 'slot_offset_level_8542', 34114, 'head'), 251), (('C6', 18, 'anim6_timer_866b', 34411, 'head'), 97), (('C6', 20, 'anim7_timer_86b2', 34482, 'head'), 12), (('C6', 21, 'anim8_timer_86d7', 34519, 'head'), 12), (('C6', 22, 'anim7_relay18_86fa', 34554, 'head'), 18), (('C6', 23, 'anim8_relay18_871d', 34589, 'head'), 18), (('C6', 24, 'anim9_hold_8740', 34624, 'head'), 68), (('C6', 25, 'state26_gate_876b', 34667, 'head'), 190), (('C6', 26, 'pose7scale_a_87bf', 34751, 'head'), 10), (('C6', 27, 'pose7scale_b_8803', 34819, 'head'), 128), (('C6', 28, 'pose7scale_c_8838', 34872, 'head'), 19), (('C6', 37, 'slot_reset_motion_8a51', 35409, 'head'), 3), (('C6', 38, 'slot_service_main_8a5d', 35421, 'head'), 205), (('C6', 45, 'slot_stream_arm_8c86', 35974, 'head'), 70), (('C6', 51, 'state15_init_8d91', 36241, 'head'), 58), (('C6', 56, 'knockback_state19_8e4c', 36428, 'head'), 64), (('C6', 61, 'stream_pair_select_8f05', 36613, 'head'), 35), (('C6', 67, 'state1f_relay_90aa', 37034, 'head'), 113), (('C6', 75, 'state06_watch_9247', 37447, 'head'), 12), (('C6', 88, 'state58_arm_97cb', 38859, 'head'), 216), (('C6', 89, 'state59_relay_97fb', 38907, 'head'), 115), (('C6', 91, 'state5b_countdown_985d', 39005, 'head'), 5), (('C6', 101, 'state60_65_countdown_9933', 39219, 'head'), 369), (('C6', 106, 'state70_snd_9a31', 39473, 'head'), 21), (('C6', 107, 'state71_snd_9a7d', 39549, 'head'), 21), (('C6', 108, 'state72_table_9a9e', 39582, 'head'), 24), (('C6', 127, 'clear_visible_bits', 40379, 'head_nosuffix'), 998))),
  (3, ((('C12', 0, 'slot_pre_state1_8164', 33124, 'head'), 189), (('C12', 1, 'slot_pre_state0_8176', 33142, 'head'), 2092), (('C12', 18, 'typepos_jsr_stub_8283', 33411, 'head'), 143), (('C12', 20, 'rts_lander_82f4', 33524, 'head'), 35), (('C12', 21, 'rts_lander_82f4', 33524, 'head'), 65), (('C12', 22, 'rts_lander_82f4', 33524, 'head'), 75), (('C12', 23, 'rts_lander_82f4', 33524, 'head'), 60), (('C12', 24, 'rts_lander_82f4', 33524, 'head'), 243), (('C12', 25, 'rts_lander_82f4', 33524, 'head'), 399), (('C12', 26, 'rts_lander_82f4', 33524, 'head'), 82), (('C12', 27, 'rts_lander_82f4', 33524, 'head'), 179), (('C12', 45, 'timer80_state_gate_8207', 33287, 'head'), 346), (('C12', 47, 'target_gate_stub_8172', 33141, 'inner_rts'), 36), (('C12', 51, 'timer40_state_gate_822d', 33325, 'head'), 482), (('C12', 59, 'target_gate_stub_8172', 33141, 'inner_rts'), 12), (('C12', 78, 'target_gate_stub_8172', 33141, 'inner_rts'), 9), (('C12', 80, 'target_gate_stub_8172', 33141, 'inner_rts'), 22), (('C12', 81, 'target_gate_stub_8172', 33141, 'inner_rts'), 10), (('C12', 87, 'state4f5x_classifier_82cb', 33483, 'head'), 9), (('C6', 0, 'slot_decay_tail_81ca', 33226, 'head'), 1868), (('C6', 1, 'slot_restart_tail_81f2', 33266, 'head'), 4920), (('C6', 2, 'slot_timer_preset_825c', 33372, 'head'), 213), (('C6', 13, 'slot_offset_level_8542', 34114, 'head'), 10), (('C6', 18, 'anim6_timer_866b', 34411, 'head'), 291), (('C6', 20, 'anim7_timer_86b2', 34482, 'head'), 108), (('C6', 21, 'anim8_timer_86d7', 34519, 'head'), 156), (('C6', 22, 'anim7_relay18_86fa', 34554, 'head'), 138), (('C6', 23, 'anim8_relay18_871d', 34589, 'head'), 126), (('C6', 24, 'anim9_hold_8740', 34624, 'head'), 503), (('C6', 25, 'state26_gate_876b', 34667, 'head'), 490), (('C6', 26, 'pose7scale_a_87bf', 34751, 'head'), 123), (('C6', 27, 'pose7scale_b_8803', 34819, 'head'), 191), (('C6', 30, 'pose7_bfstate_889d', 34973, 'head'), 36), (('C6', 31, 'pose7_refresh2_88ff', 35071, 'head'), 84), (('C6', 33, 'pose7_timer_b_896c', 35180, 'head'), 24), (('C6', 38, 'slot_service_main_8a5d', 35421, 'head'), 246), (('C6', 45, 'slot_stream_arm_8c86', 35974, 'head'), 948), (('C6', 47, 'state12_relay_8d0e', 36110, 'head'), 39), (('C6', 51, 'state15_init_8d91', 36241, 'head'), 536), (('C6', 56, 'knockback_state19_8e4c', 36428, 'head'), 233), (('C6', 59, 'jmp_state12_8ed5', 36565, 'head'), 13), (('C6', 61, 'stream_pair_select_8f05', 36613, 'head'), 134), (('C6', 78, 'state28_partnerlock_9321', 37665, 'head'), 12), (('C6', 80, 'state50_handoff_9423', 37923, 'head'), 24), (('C6', 81, 'state51_handoff_94a7', 38055, 'head'), 11), (('C6', 87, 'partner_gate_table_978a', 38794, 'head'), 9), (('C6', 89, 'state59_relay_97fb', 38907, 'head'), 115), (('C6', 127, 'clear_visible_bits', 40379, 'head_nosuffix'), 40))),
]
# END PIN_LABEL
# BEGIN PIN_AMBF（band, [("amb6", {帧差: 笔数}), ("amb12", {...})]）
PIN_AMBF = [
  (0, [("amb6", {0: 2012, 1: 8}), ("amb12", {0: 616})]),
  (1, [("amb6", {0: 3029, 1: 7}), ("amb12", {0: 1795})]),
  (2, [("amb6", {0: 4561, 1: 21}), ("amb12", {0: 1279})]),
  (3, [("amb6", {0: 10205, 1: 26}), ("amb12", {0: 4383})]),
]
# END PIN_AMBF
fails, notes = [], []
def chk(ok, msg):
    if not ok: fails.append(msg)
def load(p):
    with open(p, encoding="utf-8") as f: return json.load(f)
def readl(p):
    return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def H4(n): return "$%04x" % n
def H5(n): return "ph$%05x" % n
# ★时间轴口径：X 事件记的 s 是**闭合点的 seq**（＝下一个事件将拿到的序号），不是自己独占的序号
#  ⇒ 同 s 时必须先处理 X，否则下游栈式重放少弹一次、归属整片假深（P5b69 量具自纠第 12 条）。
RANK = {"X": 0, "O": 1, "W": 2}
def timeline(rows): return sorted(rows, key=lambda e: (e["s"], RANK[e["t"]]))
def amb_eq(got, o, hist=None, hkey=None):
    """登记在写事件上的 ambient 与现算派发记录对账。
    s／handler 必须逐笔相等；f 只允许「r6a 首读到 jmpi 之间跨了一次 VBlank」的 0/1 帧差，
    直方图逐带钉进 PIN_AMBF（差 2 帧或 ambient 帧晚于开括号帧都是反证）。"""
    if got is None: return o is None
    if o is None: return False
    if got.get("s") != o.get("s") or got.get("handler") != o.get("handler"): return False
    d = o["f"] - got["f"]
    if hist is not None: hist[hkey] = hist.get(hkey, {}) ; hist[hkey][d] = hist[hkey].get(d, 0) + 1
    return d in (0, 1)
# ── ROM 镜像（走 gen 重建，与 P5b68 同一入口，不读二进制 ROM 文件）────────────
ROMPATH = os.path.join(RUN, "_rom.bin")
def _rom():
    js = ("const{readRom}=require('%s');const r=readRom([]).subarray(16);"
          "console.log(r.length)" % os.path.join(WS, "tools", "rom_image.js"))
    n = int(subprocess.run(["node", "-e", js], capture_output=True, text=True).stdout.strip())
    if not os.path.isfile(ROMPATH):
        subprocess.run(["node", "-e", "const{readRom}=require('%s');const fs=require('fs');"
                        "fs.writeFileSync('%s',readRom([]).subarray(16))"
                        % (os.path.join(WS, "tools", "rom_image.js"), ROMPATH)], check=True)
    b = open(ROMPATH, "rb").read()
    assert len(b) == n, "ROM 镜像长度不合 %d≠%d" % (len(b), n)
    return b
ROM = _rom()
def rb(ph): return ROM[ph & 0x3FFFF]
# 相对跳转操作码（2 字节，跨页时本核多发一笔丢弃读）；`lda abs,Y` 的操作码
BR_OPS = (0x10, 0x30, 0x50, 0x90, 0xb0, 0xd0, 0xf0)
LDA_ABS_Y = 0xB9
def orows(D):
    """括号外读表区行 → 可钉档规范形 ((「读者→被读」, 笔数, 读者 phys, 档位), ...) 按键排序。"""
    return tuple(sorted((k, r["n"], r["pcPh"], r["kind"]) for k, r in D.items()))
def orows_dump(D):
    """同一份行的 JSON 导出形（fillpin 直接 tuple(...) 即可，不改变顺序）。"""
    return [[k, r["n"], r["pcPh"], r["kind"]] for k, r in sorted(D.items())]

P = {}; L = {}
for b in ACT:
    P[b] = load(os.path.join(RUN, "b%d.json" % b))
    L[b] = readl(os.path.join(RUN, "b%d.jsonl" % b))

# ── A 事件流自洽 ────────────────────────────────────────────────────────────
Abad = []; nW = nO = nX = 0
for b in ACT:
    tape, n0, frm = BANDS_ALL[b]
    chk(P[b]["tape"] == tape and P[b]["from"] == frm and P[b]["frames"] == n0,
        "A 带%d 元数据不合 tape=%s from=%s frames=%s" % (b, P[b]["tape"], P[b]["from"], P[b]["frames"]))
    # ★s 账本口径：W／O 各独占一个序号（严格递增）；X 记的是**闭合点的 seq**，
    #  等于下一个 W／O 将拿到的序号，收尾那条等于 pin.seqMax。
    prev = -1; w = o = x = 0; wf = 0; xs = []
    nonX = [e for e in L[b] if e["t"] != "X"]
    for i, e in enumerate(nonX):
        if e["s"] <= prev: Abad.append("带%d 非 X 事件 s=%d 不严格大于前一条 %d" % (b, e["s"], prev))
        prev = e["s"]
        if e["t"] == "W":
            w += 1
            if e["win"] != (1 if e["f"] >= frm else 0): Abad.append("带%d f=%d 发布窗旗标不合 from=%d" % (b, e["f"], frm))
            wf += e["win"]
        elif e["t"] == "O": o += 1
        else: Abad.append("带%d 未知事件类型 %s" % (b, e["t"]))
    # 闭合点集合：每个 W／O 的 s 都是「上一个闭合点之后」的候选，最后一个闭合点＝seqMax
    closeset = {e["s"] for e in nonX} | {P[b]["seqMax"]}
    for e in L[b]:
        if e["t"] != "X": continue
        x += 1
        if e["s"] not in closeset:      # X.s 必须正好是某个闭合点
            Abad.append("带%d X s=%d 不是任何闭合点（不在 W／O 的序号集合∪{seqMax} 里）" % (b, e["s"]))
    nW += w; nO += o; nX += x
    if w != P[b]["writes"]["all"]: Abad.append("带%d W 笔数 %d≠pin %d" % (b, w, P[b]["writes"]["all"]))
    if wf != P[b]["writes"]["win"]: Abad.append("带%d W 发布窗笔数 %d≠pin %d" % (b, wf, P[b]["writes"]["win"]))
    if o != P[b]["windows"]["total"]: Abad.append("带%d O 笔数 %d≠pin.windows.total %d" % (b, o, P[b]["windows"]["total"]))
    if x != o: Abad.append("带%d X 笔数 %d≠O 笔数 %d" % (b, x, o))
    if any(e["t"] == "O" and "win" not in e for e in L[b]):
        Abad.append("带%d O 行没有 win 栏 ⇒ 事件流是旧版量具产的，发布窗口径无从对账" % b)
    ow = sum(1 for e in L[b] if e["t"] == "O" and e.get("win"))
    if ow != P[b]["windows"]["win"]: Abad.append("带%d O 行里 win=1 的 %d≠pin.windows.win %d" % (b, ow, P[b]["windows"]["win"]))
    tot = P[b]["wstat"]["winOpen6"] + P[b]["wstat"]["winOpen12"]
    if o + P[b]["wstat"]["unclosedAtEnd"] != tot:
        Abad.append("带%d 闭合窗口 %d＋收尾未闭合 %d≠开窗总数 %d" % (b, o, P[b]["wstat"]["unclosedAtEnd"], tot))
chk(not Abad, "A 事件流自洽不合：%s" % Abad[:6])
print("A 事件流自洽：带%s W=%d O=%d X=%d，s 全局严格单调、发布窗旗标与 O／X／W 笔数与 pin 逐项相等" % (",".join(map(str, ACT)), nW, nO, nX))

# ── B★ 括号闭合性栈式重放 ───────────────────────────────────────────────────
Bbad = []; Bspan = Counter(); Bnmi = 0; BnmiWin = 0; Bdepth = 0; Bnest = 0
for b in ACT:
    st = []
    for e in timeline(L[b]):
        if e["t"] == "O":
            if e["depth"] != len(st): Bbad.append("带%d s=%d 深度登记 %s≠重放 %d" % (b, e["s"], e["depth"], len(st)))
            if e.get("how") is not None: Bbad.append("带%d O 事件不该带 how" % b)
            if e["tgt"] != 0x8000 + ((rb(TABLE_BASE[e["chain"]] + 2 * e["idx"]) | (rb(TABLE_BASE[e["chain"]] + 2 * e["idx"] + 1) << 8)) & 0x1FFF):
                pass   # 归 C★ 报，避免一因两报
            st.append(e)
            if len(st) > 1:
                Bnest += 1
                if st[-2]["chain"] != e["chain"]: Bbad.append("带%d s=%d 混层嵌套 %s/%s" % (b, e["s"], st[-2]["chain"], e["chain"]))
        elif e["t"] == "X":
            if not st: Bbad.append("带%d s=%d X 弹到空栈（链 %s）" % (b, e["s"], e["chain"])); continue
            o = st.pop()
            for fld in ("chain", "idx", "slot"):
                if o[fld] != e[fld]: Bbad.append("带%d s=%d X 与栈顶 %s 字段 %s 不合（%s vs %s）" % (b, e["s"], o["s"], fld, o[fld], e[fld]))
            if e["how"] != HOW_OK[e["chain"]]: Bbad.append("带%d s=%d 闭合站位 %s 不是 %s" % (b, e["s"], e["how"], HOW_OK[e["chain"]]))
            if e["f"] < o["f"]: Bbad.append("带%d s=%d 闭合帧 %d 早于开括号帧 %d" % (b, e["s"], e["f"], o["f"]))
            if e["span"] != e["f"] - o["f"]: Bbad.append("带%d s=%d span 登记 %s≠现算 %d" % (b, e["s"], e["span"], e["f"] - o["f"]))
            Bspan[(e["chain"], e["span"])] += 1; Bnmi += e["nmi"]; BnmiWin += (1 if e["nmi"] else 0)
    if st: Bbad.append("带%d 重放收尾仍有 %d 个未闭合括号（工具登记未闭合 %d）" % (b, len(st), P[b]["wstat"]["unclosedAtEnd"]))
    if P[b]["wstat"]["straddle"]: Bbad.append("带%d 有 %d 个窗口跨发布窗边界开口，E★ 的「jsonl 只含窗内窗口」前提不成立" % (b, P[b]["wstat"]["straddle"]))
    if P[b]["wstat"]["depthMax6"] or P[b]["wstat"]["depthMax12"]: Bbad.append("带%d 出现嵌套（depthMax C6 %s C12 %s）" % (b, P[b]["wstat"]["depthMax6"], P[b]["wstat"]["depthMax12"]))
chk(Bnest == 0, "B★ 重放里出现嵌套开括号 %d 次" % Bnest)
chk(not Bbad, "B★ 括号闭合性不合：%s" % Bbad[:6])
# ★两条关系不能混成一条（本轮证人层勘正）：`nmi` 栏是**中断笔数**（一个窗口可以有两笔），
#   `WSTAT.nmiInWin`／`windows.nmiInside` 是**有中断的窗口数**；`intr.intrInsideWin` 才是中断笔数口径。
#   首版把笔数与窗口数当成同一件事，四带一跑就红 1（四带确有一个窗口里进了两笔中断）。
chk(Bnmi == sum(P[b]["intr"]["intrInsideWin"] for b in ACT),
    "B★ Σ 逐窗口中断笔数 %d≠中断计数器的窗内中断 %d" % (Bnmi, sum(P[b]["intr"]["intrInsideWin"] for b in ACT)))
chk(BnmiWin == sum(P[b]["wstat"]["nmiInWin"] for b in ACT),
    "B★ 有中断的窗口数 %d≠WSTAT.nmiInWin 合计 %d" % (BnmiWin, sum(P[b]["wstat"]["nmiInWin"] for b in ACT)))
chk(BnmiWin == sum(P[b]["windows"]["nmiInside"] for b in ACT),
    "B★ 有中断的窗口数 %d≠windows.nmiInside 合计 %d" % (BnmiWin, sum(P[b]["windows"]["nmiInside"] for b in ACT)))
print("B★ 括号闭合：四带 %d 对括号栈式重放全部同链同 idx 同槽弹回；深度恒 0、混层 0、跨发布窗开口 0；"
      "span 直方图 %s；窗口内中断 %d 笔／分布在 %d 个窗口里（一个窗口可以进两笔）"
      % (nO, dict(sorted(Bspan.items())), Bnmi, BnmiWin))

# ── C★ 派发目标＝ROM 表字节，标签钉回 idiom 名册区间 ─────────────────────────
# ★名册区间从 `tools/idiom_spans.js` 导出的 name／spans 现查，**不采信工具写在事件里的字符串**。
#   首版在这里写的是「handler 名的 4 位十六进制后缀必须等于 tgt」，四带一跑就红：
#   (a) 名册里 919 条例程有 151 条名字根本不带地址后缀（如 `clear_visible_bits`）；
#   (b) C12 向量表的多数表项指向 `$8175`，那是已证例程 `target_gate_stub_8172`（`$8172 JSR $842B` ＋
#       `$8175 RTS`）**内部那条 RTS**——表项故意越过 JSR，命中即立即返回。
#   ⇒ 后缀相等不是机器事实。现改成三条可证伪的腿：tgt 必须等于名册现查结果；
#     tgt≠例程首址时该址字节必须是 RTS；名字带后缀时后缀必须等于名册首址。
#     `tgt≠首址` 的全部样本进 PIN_LABEL 钉档，不再当作命名正确性。
IDPATH = os.path.join(RUN, "_idiom_spans.json")
if not os.path.isfile(IDPATH):
    subprocess.run(["node", os.path.join(WS, "tools", "idiom_spans.js"), IDPATH],
                   check=True, stdout=subprocess.DEVNULL)
SPANS = {}
for _r in json.load(open(IDPATH, encoding="utf-8"))["rows"]:
    for _lo, _hi in _r["spans"]:
        for _ph in range(_lo, _hi):
            if _ph not in SPANS: SPANS[_ph] = (_r["name"], _lo)   # 与工具 lab67 同：取名册里第一条命中
Cbad = []; Clabel = {}; Cok = 0; Ckind = Counter(); CKIND_M = {}
for b in ACT:
    CK = CKIND_M.setdefault(b, Counter())
    for e in L[b]:
        if e["t"] != "O": continue
        base = TABLE_BASE[e["chain"]]; ph = base + 2 * e["idx"]
        raw = rb(ph) | (rb(ph + 1) << 8)
        exp = 0x8000 + (raw & 0x1FFF)
        if exp != e["tgt"]:
            Cbad.append("带%d %s idx=%d ROM 表算得 %s 但事件 tgt=%s" % (b, e["chain"], e["idx"], hex(exp), hex(e["tgt"])))
            continue
        tph = PHYS_BASE[e["chain"]] | (e["tgt"] & 0x1FFF)
        lab = SPANS.get(tph)
        if lab is None:
            Cbad.append("带%d %s idx=%d 目标 %s（phys %s）不落在任何已证例程区间内" % (b, e["chain"], e["idx"], H4(e["tgt"]), H5(tph)))
            continue
        name, head = lab; head_log = 0x8000 | (head & 0x1FFF)
        if name != e["handler"]:
            Cbad.append("带%d %s idx=%d 事件 handler %s≠名册在 %s 现查 %s" % (b, e["chain"], e["idx"], e["handler"], H5(tph), name))
        m = re.search(r"_([0-9a-f]{4})$", name)
        if m and int(m.group(1), 16) != head_log:
            Cbad.append("带%d %s idx=%d 例程名后缀 $%s 与名册区间首址 %s 不合" % (b, e["chain"], e["idx"], m.group(1), H4(head_log)))
        if e["tgt"] == head_log: kind = "head" if m else "head_nosuffix"
        elif rb(tph) == RTS:     kind = "inner_rts"
        else:
            Cbad.append("带%d %s idx=%d 目标 %s 既不是名册首址 %s、该址字节也不是 RTS（实字节 %s）"
                        % (b, e["chain"], e["idx"], H4(e["tgt"]), H4(head_log), hex(rb(tph))))
            continue
        Cok += 1; Ckind[kind] += 1; CK[(e["chain"], e["idx"], e["handler"], e["tgt"], kind)] += 1
        key = (e["chain"], e["idx"])
        if Clabel.setdefault(key, e["handler"]) != e["handler"]:
            Cbad.append("带%d %s idx=%d 同一 (链,idx) 出现两个 handler：%s vs %s" % (b, e["chain"], e["idx"], Clabel[key], e["handler"]))
chk(Cok > 0, "C★ 零证人：一条派发目标都没核")
chk(not Cbad, "C★ 派发目标与 ROM 表字节／名册区间不合：%s" % Cbad[:6])
print("C★ 派发目标：%d 条派发逐条用 ROM[表基址＋2×idx] 现算目标并与事件 tgt 相等（C6 ph$080ca／C12 ph$180a4）；"
      "标签逐条钉回 idiom 名册区间（(链,idx)→handler 全带单值，共 %d 个键）；"
      "目标形态 %s（inner_rts＝向量指向已证例程内部那条 RTS，四带共 %d 条派发／%d 个 (链,idx) 键，见 PIN_LABEL）"
      % (Cok, len(Clabel), dict(sorted(Ckind.items())),
         Ckind["inner_rts"], len({k[:2] for b in CKIND_M for k in CKIND_M[b] if k[4] == "inner_rts"})))

# ── D★ 跨批口径恒等（vs 已入库 p5b68 钉档）─────────────────────────────────
Dbad = []; Dn = Dsite = 0
FIELDS = ["n", "win", "winLd", "low7", "rmwRead", "mn", "rmwForm", "labSS"]
for b in ACT:
    ref = load(os.path.join(EV, "p5b68_pin_band%d.json" % b))
    R = {r["site"]: r for r in ref["siteRows"]}
    M = {r["site"]: r for r in P[b]["siteTot"]}
    if set(R) != set(M):
        Dbad.append("带%d 站点集合与 P5b68 钉档不等：只在钉档 %s / 只在本批 %s" % (b, sorted(set(R) - set(M))[:4], sorted(set(M) - set(R))[:4])); continue
    for s, r in R.items():
        for f in FIELDS:
            if M[s].get(f) != r.get(f): Dbad.append("带%d %s 字段 %s 不合（P5b68 钉档 %s vs 本批 %s）" % (b, s, f, r.get(f), M[s].get(f)))
        Dn += r["n"]; Dsite += 1
chk(Dsite > 0, "D★ 零证人：没有一站与 P5b68 钉档对拍")
chk(not Dbad, "D★ 跨批口径恒等不合：%s" % Dbad[:6])
print("D★ 跨批口径恒等：四带 %d 站（Σ n=%d）与已入库 p5b68_pin_band{N}.json.siteRows 的 %s 八栏逐站相等，站点集合相等"
      % (Dsite, Dn, "/".join(FIELDS)))

# ── E★ 窗口归属与 ambient 归属独立复算 ─────────────────────────────────────
Ebad = []; Eok = 0; Einwin = 0; Ermw = 0; Efield = Counter()
AMBF_HIST = {}
for b in ACT:
    st = []; amb6 = {}; amb12 = {}; EinwinB = 0; ErmwB = 0
    for e in timeline(L[b]):
        if e["t"] == "O":
            st.append(e); (amb12 if e["chain"] == "C12" else amb6)[e["slot"]] = e
        elif e["t"] == "X":
            # 弹栈只为本层重放归属用；闭合正确性本身归 B★ 逐字段核，这里不重复报错
            if st and st[-1]["chain"] == e["chain"]: st.pop()
            continue
        if e["t"] != "W" or not e["win"]: continue
        w = st[-1] if st else None
        a6 = amb6.get(e["slot"]); a12 = amb12.get(e["slot"])
        if not w: cls = "D_noWindow"
        elif w["slot"] != e["slot"]: cls = "C_windowSlotNe"
        elif not a6: cls = "A_noAmb6"
        elif a6["handler"] == w["handler"]: cls = "A_ambEq"
        else: cls = "B_ambNe"
        clsChain = (w["chain"] + "_" + cls.split("_", 1)[1]) if w else ("none_" + cls)
        if clsChain != e["clsChain"]:
            Ebad.append("带%d f=%d %s 归属现算 %s≠登记 %s" % (b, e["f"], e["site"], clsChain, e["clsChain"])); continue
        Eok += 1
        # ★口径：pin 的 `inWindow`＝`win && !rmwRead && 有窗口`。RMW 空读（读回写同值）在工具里
        #   不进有效装载也不进窗内计数（`winEv` 的定义），现算必须同样剥掉，否则四带各多算一截。
        if w and not e["rmwRead"]: Einwin += 1; EinwinB += 1
        if w and e["rmwRead"]: Ermw += 1; ErmwB += 1
        for fld, got in (("wchain", w["chain"] if w else None), ("widx", w["idx"] if w else None),
                         ("whdl", w["handler"] if w else None), ("wslot", w["slot"] if w else None),
                         ("wdepth", w["depth"] if w else None), ("ws", w["s"] if w else None),
                         ("wf", w["f"] if w else None),
                         ("amb6", None if not a6 else a6["handler"]), ("amb12", None if not a12 else a12["handler"])):
            if fld in ("amb6", "amb12"):
                okf = amb_eq(e.get(fld), a6 if fld == "amb6" else a12, AMBF_HIST, (b, fld))
            else:
                okf = e.get(fld) == got
            if not okf:
                Ebad.append("带%d f=%d %s 字段 %s 现算 %s≠登记 %s" % (b, e["f"], e["site"], fld, got, e.get(fld)))
            else: Efield[fld] += 1
    # ★逐带比逐带：Einwin 是跨带累加的，直接拿它跟单带 pin 比必然从第二带起假红（本轮证人层勘正）
    if EinwinB != P[b]["writes"]["inWindow"]:
        Ebad.append("带%d 现算窗内写 %d≠pin inWindow %d（本带 RMW 空读 %d 笔按 pin 口径不计）"
                    % (b, EinwinB, P[b]["writes"]["inWindow"], ErmwB))
tot_inwin = sum(P[b]["writes"]["inWindow"] for b in ACT)
chk(Eok > 0, "E★ 零证人：一笔归属都没复算")
chk(not Ebad, "E★ 窗口／ambient 归属复算不合：%s" % Ebad[:6])
chk(Einwin == tot_inwin, "E★ 窗内写笔数现算 %d≠pin inWindow 合计 %d" % (Einwin, tot_inwin))
print("E★ ambient 帧差直方图（开括号帧−ambient 帧）：%s" % {k: dict(sorted(v.items())) for k, v in AMBF_HIST.items()})
print("E★ 归属独立复算：发布窗内写事件 %d 笔的 cls／clsChain 现算与登记全同，其中窗内 %d 笔＝pin inWindow"
      "（另有 %d 笔 RMW 空读落在窗内，按 pin 口径不计）；窗口身份七栏＋ambient 两栏逐字段核 %s"
      % (Eok, Einwin, Ermw, dict(Efield)))

# ── F 向量表通道分档 ────────────────────────────────────────────────────────
Fbad = []; Fsum = {}
for b in ACT:
    V = P[b]["vec"]; W6 = P[b]["wstat"]
    for chain, cap, ok, bad, intr, rom, pbad, opens, sig, isig in (
        ("C6", V["cap6"], V["ok6"], V["bad6"], V["intr6"], V["romBad6"], V["pairBad6"], W6["winOpen6"], V["sig6"], V["isig6"]),
        ("C12", V["cap12"], V["ok12"], V["bad12"], V["intr12"], V["romBad12"], V["pairBad12"], W6["winOpen12"], V["sig12"], V["isig12"])):
        if cap != ok + bad + intr: Fbad.append("带%d %s cap %d≠ok+bad+intr %d" % (b, chain, cap, ok + bad + intr))
        if cap != opens: Fbad.append("带%d %s 捕获 %d≠开括号 %d" % (b, chain, cap, opens))
        if bad: Fbad.append("带%d %s 形状错 %d 笔（应为 0）" % (b, chain, bad))
        if rom: Fbad.append("带%d %s 表值与 ROM 不符 %d 笔" % (b, chain, rom))
        if pbad: Fbad.append("带%d %s 开括号前配对 bad %d 笔" % (b, chain, pbad))
        for k in sig:
            if k not in SHAPE_OK: Fbad.append("带%d %s 出现白名单外的形状签名 %s" % (b, chain, k))
        for k, v in isig.items():
            if not k.endswith(":R"): Fbad.append("带%d %s 中断劈开的捕获里出现「两笔真读没按序在场」的签名 %s×%d" % (b, chain, k, v))
        suf = "6" if chain == "C6" else "12"
        # ★括号外读表区三档归类：`dummyY`／`dummyBr` 是跨页丢弃读（值被丢掉，不读表项），
        #   `other` 才是「分派器之外真有人读这段地址」⇒ **other 硬零**。此前该口径不作裁决，
        #   是因为把丢弃读和真读混成一个 outPh 计数（四带 C6 6332／C12 2571 笔），无法解释；
        #   逐笔回查＋ROM 字节算址（K）证明这些全是丢弃读，于是把硬零恢复回来。
        #   逻辑址旧口径仍只作对照，会把别的 bank 里同逻辑址的数据读算进来（带 2 实测 4382 笔）。
        if V["outPh" + suf]:
            Fbad.append("带%d %s 括号外有非丢弃的表区读 %d 笔：%s"
                        % (b, chain, V["outPh" + suf], json.dumps(V["outRows" + suf], ensure_ascii=False)[:200]))
        notes.append("b%d %s 括号外读表区：非丢弃（other）%d／跨页丢弃（dummyY+dummyBr）%d／逻辑址旧口径 %d"
                     % (b, chain, V["outPh" + suf], V["outDum" + suf], V["outLog" + suf]))
        acc = Fsum.setdefault(chain, [0, 0, 0, 0])
        acc[0] += ok; acc[1] += bad; acc[2] += intr; acc[3] += sig.get("4:01", 0)
chk(not Fbad, "F 向量表通道分档不合：%s" % Fbad[:6])
print("F 向量表通道：C6 形状对 %d（其中跨页带 dummy %d）／形状错 %d／中断劈开 %d；"
      "C12 形状对 %d（跨页 %d）／形状错 %d／中断劈开 %d；签名白名单 {2:, 4:01}，romBad 与 pairBad 全 0，括号外非丢弃读四带全 0（三档归类的独立复算见 K）"
      % (Fsum["C6"][0], Fsum["C6"][3], Fsum["C6"][1], Fsum["C6"][2],
         Fsum["C12"][0], Fsum["C12"][3], Fsum["C12"][1], Fsum["C12"][2]))

# ── K 括号外读表区的三档归类：逐格用 ROM 实字节独立复算 ─────────────────────
# 工具说「这些读全是跨页丢弃读」是工具自述。这里只拿**逻辑读者址**（键里的 $80xx）
# 与 ROM 实字节重算一遍：dummyBr 要能由「指令起址＝pc−2、操作码是相对跳转、偏移算出的目标
# 恰好跨页、丢弃读址＝(pc&$ff00)|(目标&$ff)」四件事同时成立；dummyY 要求 pc−3 处是 `b9`
# （`lda abs,Y` 三字节）。两者都不成立却仍被算进 other 的，F 已经硬零；本判据管的是
# 「被算进 dummy 的那些格有没有假 dummy」。
Kbad = []; Ksum = {}
for b in ACT:
    V = P[b]["vec"]
    for chain, suf in (("C6", "6"), ("C12", "12")):
        nOth = 0; nDum = 0
        for key, r in sorted(V["outRows" + suf].items()):
            pcs, ads = key.split("→")
            pc = int(pcs[1:], 16); ad = int(ads[1:], 16)
            kind = r["kind"]
            # ★ROM 一律按 **phys** 查：C12 的读者逻辑址 $81c3 在 ph$181c3，
            #   按逻辑址查会读到 phys page 2 的同名偏移（首轮 K 就是被这条绊倒的：
            #   ROM[$81c0]=9b，真字节 ph$181c0=b9）。目标址算式用逻辑 pc（bank 无关）。
            ph = int(r["pcPh"].replace("ph$", ""), 16)
            if (ph & 0x1FFF) != (pc & 0x1FFF):
                Kbad.append("带%d %s %s 的读者 phys %s 与逻辑址低 13 位不合" % (b, chain, key, r["pcPh"])); continue
            if kind == "dummyBr":
                st = (ph - 2) & 0x3ffff; op = rb(st)
                if op not in BR_OPS:
                    Kbad.append("带%d %s %s 记为 dummyBr 但 ROM[%s]=%02x 不是相对跳转" % (b, chain, key, r["pcPh"][:-2] + "%02x" % ((ph - 2) & 0x1fff), op)); continue
                off = rb((st + 1) & 0x3ffff); off = off - 256 if off >= 0x80 else off
                t = (pc + off) & 0xffff
                if (t & 0xff00) == (pc & 0xff00):
                    Kbad.append("带%d %s %s 记为 dummyBr 但 ROM 算出的跳转目标 $%04x 不跨页" % (b, chain, key, t))
                elif ad != ((pc & 0xff00) | (t & 0xff)):
                    Kbad.append("带%d %s %s 记为 dummyBr 但算出的丢弃读址是 $%04x，与登记被读址不符" % (b, chain, key, (pc & 0xff00) | (t & 0xff)))
            elif kind == "dummyY":
                if rb((ph - 3) & 0x3ffff) != LDA_ABS_Y:
                    Kbad.append("带%d %s %s 记为 dummyY 但 ROM[读者 phys−3]=%02x≠b9（lda abs,Y）"
                                % (b, chain, key, rb((ph - 3) & 0x3ffff)))
            elif kind != "other":
                Kbad.append("带%d %s %s 出现未知档位 %s" % (b, chain, key, kind))
            nOth += r["n"] if kind == "other" else 0
            nDum += 0 if kind == "other" else r["n"]
        if nOth != V["outPh" + suf]: Kbad.append("带%d %s other 合计 %d≠outPh %d" % (b, chain, nOth, V["outPh" + suf]))
        if nDum != V["outDum" + suf]: Kbad.append("带%d %s dummy 合计 %d≠outDum %d" % (b, chain, nDum, V["outDum" + suf]))
        acc = Ksum.setdefault(chain, [0, 0, set()])
        acc[0] += nOth; acc[1] += nDum; acc[2] |= {r["kind"] for r in V["outRows" + suf].values()}
chk(not Kbad, "K 括号外表区读的三档归类独立复算不合：%s" % Kbad[:6])
print("K 括号外读表区逐格 ROM 复算：C6 非丢弃 %d／丢弃 %d（档位 %s），C12 非丢弃 %d／丢弃 %d（档位 %s）；"
      "dummyBr 由「pc−2 处是相对跳转＋目标跨页＋丢弃读址＝(pc&$ff00)|(目标&$ff)」三件事同时成立，"
      "dummyY 由「pc−3 处＝b9」成立；每格笔数与 outPh／outDum 逐链相加相等"
      % (Ksum["C6"][0], Ksum["C6"][1], ",".join(sorted(Ksum["C6"][2])),
         Ksum["C12"][0], Ksum["C12"][1], ",".join(sorted(Ksum["C12"][2]))))

# ── G 计数器恒等＋机器判据＋ANOM ─────────────────────────────────────────────
Gbad = []
for b in ACT:
    S = P[b]["wstat"]
    for k in MACHINE_ZERO:
        if S.get(k): Gbad.append("带%d 机器判据 %s＝%s（应为 0）" % (b, k, S.get(k)))
    for k in P[b]["anomTot"]: Gbad.append("带%d ANOM 类型 %s＝%d" % (b, k, P[b]["anomTot"][k]))
    if P[b]["ANOM"]: Gbad.append("带%d ANOM 明细非空 %d 条" % (b, len(P[b]["ANOM"])))
    chain_id = [("C6 jsr6==bit7放行-bit5阻挡", S["jsr6"], S["gate6b7"] - S["gate6b5"]),
                ("C6 jsr6==jmpi 钩子", S["jsr6"], S["hookOpen6"]),
                ("C6 钩子==开窗", S["hookOpen6"], S["winOpen6"]),
                ("C6 开窗==pla 闭合", S["winOpen6"], S["close6"]),
                ("C12 jsr==例程头", S["jsr12"], S["head12"]),
                ("C12 例程头==bpl 执行", S["head12"], S["bpl12"]),
                ("C12 bpl 执行==bpl taken+beq 执行", S["bpl12"], S["bpl12Taken"] + S["beq12"]),
                ("C12 beq 执行==beq taken+派发钩子", S["beq12"], S["beq12Taken"] + S["hookOpen12"]),
                ("C12 钩子==开窗", S["hookOpen12"], S["winOpen12"]),
                ("C12 rts==handlerReturn+早退bpl+早退beq", S["rts12"], S["close12ok"] + S["earlyBpl"] + S["earlyBeq"]),
                ("C12 rts==续跑点", S["rts12"], S["post12"])]
    for name, a, c in chain_id:
        if a != c: Gbad.append("带%d 计数恒等 %s：%s≠%s" % (b, name, a, c))
    if S["gate6b7"] > S["scan6"]: Gbad.append("带%d bit7 放行 %d>扫描读 %d" % (b, S["gate6b7"], S["scan6"]))
    for k in P[b]["hooks"]["needed"]:
        if P[b]["hooks"]["table"][k]["tag"] != "ok": Gbad.append("带%d 必需站位 %s hookable=%s" % (b, k, P[b]["hooks"]["table"][k]["tag"]))
chk(not Gbad, "G 计数器恒等／机器判据不合：%s" % Gbad[:8])
print("G 计数恒等与机器判据：两条链的钩计数链式相等（C6 扫描→bit7→jsr→jmpi→pla；C12 jsr→例程头→bpl→beq→jmpi→rts→续跑）；"
      "%d 项机器判据全 0；ANOM 全带空；必需站位全 ok" % len(MACHINE_ZERO))

# ── I 钉住的绝对读数 ───────────────────────────────────────────────────────
Ibad = []
# ★钉档覆盖检查：参与带在三张表里都必须有行——少一行该带就没人管（J 的两个 for 会静默跳过＝假绿）
for name, tbl in (("PIN_ABS", PIN_ABS), ("PIN_VEC", PIN_VEC), ("PIN_AMBF", PIN_AMBF), ("PIN_LABEL", PIN_LABEL)):
    have = {r[0] for r in tbl}          # 钉档表始终带全四带；P69_BANDS 只跑子集时多出的是正常残留，只记 note 不判红
    if have - set(ACT): notes.append("钉档覆盖：表里有未参与本次复算的带 %s（P69_BANDS＝带 %s）" % (sorted(have - set(ACT)), ACT))
    for b in ACT:
        if b not in have: Ibad.append("%s 缺带 %d 的行 ⇒ 该带钉档静默为空" % (name, b))
for row in PIN_ABS:
    if row[0] not in ACT: continue
    b = row[0]; S = P[b]["wstat"]; Wx = P[b]["windows"]; Wr = P[b]["writes"]
    got = (S["scan6"], S["gate6b7"], S["gate6b5"], S["jsr6"], Wx["winC6"], S["jsr12"],
           S["bpl12Taken"], S["beq12Taken"], Wx["winC12"], Wx["total"], Wr["all"], Wr["winLd"], Wr["inWindow"])
    if got != tuple(row[1:]):
        Ibad.append("带%d 读数漂移：现算 %s≠钉档 %s" % (b, got, tuple(row[1:])))
chk(not Ibad, "I 钉住的绝对读数漂移：%s" % Ibad[:4])
print("I 钉档：带%s × 13 格绝对读数与发表值逐格相等（漂移即红，改带或改量具必须显式改 PIN_ABS）" % ",".join(map(str, ACT)))

# ── J 向量表通道逐带钉档 ───────────────────────────────────────────────────
Jbad = []
for row in PIN_AMBF:
    if row[0] not in ACT: continue
    b = row[0]
    for fld, want in row[1]:
        got = dict(sorted(AMBF_HIST.get((b, fld), {}).items()))
        if got != dict(sorted(want.items())):
            Jbad.append("J 带%d ambient %s 帧差直方图漂移：现算 %s≠钉档 %s" % (b, fld, got, dict(sorted(want.items()))))
for row in PIN_LABEL:
    if row[0] not in ACT: continue
    b = row[0]
    want = dict(sorted(((k[0], k[1], k[2], k[3], k[4]), v) for k, v in row[1]))
    got = dict(sorted(CKIND_M.get(b, {}).items()))
    if got != want:
        Jbad.append("J 带%d 派发目标标签档漂移：现算 %s≠钉档 %s"
                    % (b, list(got.items())[:4], list(want.items())[:4]))
    CKIND_M[b] = want        # ★导出与复算共用同一份：钉档本身进 PINOUT
for row in PIN_VEC:
    if row[0] not in ACT: continue
    b = row[0]; V = P[b]["vec"]
    got = (V["cap6"], V["ok6"], V["intr6"], tuple(sorted(V["sig6"].items())),
           V["cap12"], V["ok12"], V["intr12"], tuple(sorted(V["sig12"].items())),
           orows(V["outRows6"]), orows(V["outRows12"]))
    if got != tuple(row[1:]):
        Jbad.append("J 带%d 向量通道读数漂移：现算 %s≠钉档 %s" % (b, got, tuple(row[1:])))
chk(not Jbad, "J 向量表通道钉档漂移：%s" % Jbad[:2])
if PIN_VEC or PIN_AMBF or PIN_LABEL:
    print("J 钉档：带%s 向量通道（形状档／中断劈开档／括号外表区读逐格「读者→被读＋笔数＋读者 phys＋档位」）＋派发目标标签档与发表值逐格相等"
          % ",".join(map(str, ACT)))

# ★观察项（不参与判据）：括号外表区读的三档笔数、钉档覆盖等，全部打出来留档在 gate_full.txt
for n in sorted(set(notes)): print("NOTE %s" % n)

# ── 钉档导出：P69_PINOUT=<路径> 时把本次跑批的三张表原样吐成 JSON，供 fillpin 机械回填（免手抄）──────
_pout = os.environ.get("P69_PINOUT")
if _pout:
    dmp = {"abs": [], "vec": [], "ambf": [], "label": []}
    for b in ACT:
        S = P[b]["wstat"]; Wx = P[b]["windows"]; Wr = P[b]["writes"]; V = P[b]["vec"]
        dmp["abs"].append([b, S["scan6"], S["gate6b7"], S["gate6b5"], S["jsr6"], Wx["winC6"], S["jsr12"],
                           S["bpl12Taken"], S["beq12Taken"], Wx["winC12"], Wx["total"],
                           Wr["all"], Wr["winLd"], Wr["inWindow"]])
        dmp["vec"].append([b, V["cap6"], V["ok6"], V["intr6"], sorted(V["sig6"].items()),
                           V["cap12"], V["ok12"], V["intr12"], sorted(V["sig12"].items()),
                           orows_dump(V["outRows6"]), orows_dump(V["outRows12"])])
        dmp["ambf"].append([b, [[fld, sorted(AMBF_HIST.get((b, fld), {}).items())] for fld in ("amb6", "amb12")]])
        dmp["label"].append([b, sorted([[k[0], k[1], k[2], k[3], k[4], v] for k, v in CKIND_M.get(b, {}).items()])])
    with open(_pout, "w", encoding="utf-8") as f:
        json.dump(dmp, f, ensure_ascii=False, sort_keys=True)
    print("PINOUT→ %s（abs %d 行／vec %d 行／ambf %d 行／label %d 行）"
          % (_pout, len(dmp["abs"]), len(dmp["vec"]), len(dmp["ambf"]), len(dmp["label"])))

print("FAIL=%s" % ([str(x) for x in fails] if fails else "[]"))
sys.exit(1 if fails else 0)
