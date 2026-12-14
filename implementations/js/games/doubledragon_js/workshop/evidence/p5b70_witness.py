#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b70 证人：从 b*.jsonl 事件流＋ROM 实字节独立复算本批读数（不信工具的标签）。

判据（每条报错串以判据标签开头，供电池机械归因）
  A  事件流自洽：s 全局唯一且时间线可排序（同 s 时 X 先于 O 先于 V/K/R）；各类型笔数与 pin 合；
     发布窗（f≥from）旗标现算复算。
  B★ 括号闭合性栈式重放：只用 O／X 事件重放两条链——每条 X 必须弹回同链同 idx 同槽的开括号；
     深度恒 0；span＝X.f−O.f；nmi 栏＝窗口内中断笔数；跨发布窗开口＝0。
  C★ 跨批括号恒等：meta.windows 十二栏与**已入库** p5b69_pin_band{N}.json 逐字段相等，
     且工具自带的 metaDiff 必须为空对象（工具与证人各算一遍，双通道）。
  D★ 值来源独立复算：对每条有 dd 且 cls∈{HIT_DEF,MISS_DEF} 的 V 事件——
     (1) 指令字节：ROM[dph] 的 mn/md 与 dd.mn/dd.md 一致（模式字母→操作码反查在本证内自带一份）；
     (2) 预测值 pv′ 用 **Python 版 defPred** 复算（现场＝dd.a/x/y/sp/c/d，操作数按模式取），
         与登记 pv 逐笔相等，且 dd.mn/dd.md 必须与 ROM[dph] 的操作码表逐字母相等；
         ROM 窗口(≥0x8000)操作数字节直接读 ROM[dataPh]，
         RAM 操作数与 pla 栈字节只能采信事件内嵌 ov（边界写进证据文，不算 ROM 级证人）；
     (3) 分类复算：pv′==post ⇔ cls==HIT_DEF；dd.d==1（十进制模式）的 ALU 必须落 DEF_UNPREDICTABLE；
     (4) 入口类（HIT_ENTRY/MISS_ENTRY）＝弱证据档：只核分类一致性（pv==post ⇔ HIT），
         其现场来自 JS 入口快照，Python 无法独立复算，不冒充 ROM 级证据。
  E★ RMW 恒等：rmwRead 事件必满足 post==pre；非首写 RMW 的 cls 只能是 RMW_HIT／RMW_MISS，
     且 RMW_HIT ⇔ post==op(pre)（Python 独立算 op）。
  F  def 自检硬零：def.bad==0；defHit 各寄存器 [执行]=[ok]+[bad]+[unpred]；站位全 ok。
  G  内核计数恒等：K 事件多重集重算＝kernel 汇总（entries/d0/dpos/win/noWin/winD0/noWinD0）；
     消费重放（pending 机制独立重放）＝consumedTot 与站级 consumed。
  I  钉住的绝对读数（逐带）：发表的数字全部进常量表，任何漂移即红（P70_PINOUT=1 导出不判）。
  J  站级表对账：siteRows 与事件流现算的站多重集逐站相等（n/win/winLd/cls 分布/consumed 分布）。

纪律：统计全部从事件流现算；pin 只对账；p5b69 钉档只读 evidence/ 入库件；
ROM 走 gen 重建（与 P5b68/P5b69 同一入口，不读二进制 ROM 文件）。
用法: python3 evidence/p5b70_witness.py [runDir=/tmp/p70_run]"""
import json, os, re, subprocess, sys
from collections import Counter

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p70_run"
EV = os.path.join(WS, "evidence")
BANDS_ALL = [("tape_play1", 6000, 3227), ("tape_long", 6000, 0), ("tape_advance_p1", 12000, 0), ("tape_bot9", 12000, 0)]
ACT = [int(x) for x in os.environ.get("P70_BANDS", "0,1,2,3").split(",") if x.strip() != ""]
assert ACT and all(0 <= b < 4 for b in ACT), "P70_BANDS 只能是 0..3 的组合"
PINOUT = os.environ.get("P70_PINOUT") == "1"
CMPK = ["total","win","c6","c12","winC6","winC12","unclosedAtEnd",
        "distinctIdx6","distinctIdx12","spanMax6","spanMax12","nmiInside"]
MACHINE_ZERO = ["spBad6","slotBad6","bridgeBad12","closeNoMatch6","closeNoMatch12",
                "earlyUnexplained","rtsNoCtx","unclosedAtEnd","straddle"]
# ── 本批发表的绝对读数（BEGIN/END 块由 evidence/p5b70_fillpin.py 机械生成，不要手抄）
# 列序＝band, windows.total, windows.win, close6, jsr12, winC12, kEntries, kWin, kWinD0,
#       vAll, vValid, vWin, hitDef, hitEntry, rmwHit, missTot, rTot, oTot, xTot
# 末三列（rTot/oTot/xTot）由事件流现算（R／O／X 笔数），把「流的规模」本身也钉住。
# BEGIN PIN_ABS（同列序，由 fillpin 机械回填）
PIN_ABS = [
  (0, 3222, 3103, 2479, 788, 742, 3204, 1623, 712, 2064, 2058, 2014, 2051, 1, 6, 0, 3267, 3222, 3222),
  (1, 6117, 6117, 4099, 2156, 2018, 4214, 2042, 1080, 3064, 3052, 3052, 3040, 0, 12, 0, 6255, 6117, 6117),
  (2, 7851, 7851, 6296, 1610, 1555, 7025, 3800, 2166, 4615, 3875, 3875, 3866, 1, 8, 0, 7906, 7851, 7851),
  (3, 16129, 16129, 11641, 4735, 4488, 17216, 7698, 1752, 10259, 10212, 10212, 10165, 0, 47, 0, 16376, 16129, 16129),
]
# END PIN_ABS
# BEGIN PIN_SITE（band, [(site, fam, n, winLd, {cls:n}, {consumed:n}), ...]）
PIN_SITE = [
  (0, [["ph$081ce", "dist", 724, 721, {"HIT_DEF": 724}, {"K": 724}], ["ph$081d7", "i43", 78, 75, {"HIT_DEF": 78}, {"R": 69, "O": 9}], ["ph$08204", "dist", 69, 69, {"HIT_DEF": 69}, {"K": 69}], ["ph$0826e", "dist", 10, 10, {"HIT_DEF": 10}, {"K": 10}], ["ph$083b9", "dist", 1, 1, {"HIT_DEF": 1}, {"O": 1}], ["ph$083db", "dist", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$08589", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$08674", "dist", 12, 12, {"HIT_DEF": 12}, {"K": 8, "O": 3, "PENDING": 1}], ["ph$0868d", "i43", 11, 11, {"HIT_DEF": 11}, {"R": 10, "PENDING": 1}], ["ph$086bb", "dist", 3, 3, {"HIT_DEF": 3}, {"O": 1, "K": 2}], ["ph$086d1", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$086e0", "dist", 3, 3, {"HIT_DEF": 3}, {"O": 1, "K": 2}], ["ph$086f4", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$08703", "dist", 3, 3, {"HIT_DEF": 3}, {"O": 1, "K": 2}], ["ph$08717", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$08726", "dist", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$0873a", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$08749", "dist", 6, 6, {"HIT_DEF": 6}, {"K": 5, "O": 1}], ["ph$08765", "i43", 6, 6, {"HIT_DEF": 6}, {"R": 6}], ["ph$08774", "dist", 7, 7, {"HIT_DEF": 7}, {"K": 7}], ["ph$087b3", "i43", 7, 7, {"HIT_DEF": 7}, {"R": 7}], ["ph$087ce", "dist", 4, 4, {"HIT_DEF": 4}, {"K": 4}], ["ph$08812", "dist", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$08c94", "dist", 13, 13, {"HIT_DEF": 13}, {"K": 6, "O": 7}], ["ph$08d99", "i43", 5, 5, {"HIT_DEF": 5}, {"R": 5}], ["ph$08d9d", "dist", 5, 5, {"HIT_DEF": 5}, {"K": 5}], ["ph$08e5a", "dist", 4, 4, {"HIT_DEF": 4}, {"K": 4}], ["ph$09250", "dist", 1, 1, {"HIT_DEF": 1}, {"O": 1}], ["ph$09fb3", "i43", 22, 21, {"HIT_DEF": 22}, {"O": 1, "R": 21}], ["ph$0a01c", "ang", 46, 46, {"HIT_DEF": 46}, {"O": 42, "K": 4}], ["ph$0a02a", "i43", 154, 153, {"HIT_DEF": 154}, {"R": 141, "O": 13}], ["ph$0ae63", "i43", 6, 6, {"RMW_HIT": 6}, {"R": 6}], ["ph$0af24", "i43", 7, 7, {"HIT_DEF": 7}, {"O": 1, "R": 6}], ["ph$0af90", "i43", 9, 9, {"HIT_DEF": 9}, {"O": 5, "R": 4}], ["ph$0afbb", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$0b0b6", "ang", 19, 19, {"HIT_DEF": 19}, {"O": 12, "K": 7}], ["ph$10364", "i43", 5, 5, {"HIT_DEF": 5}, {"R": 5}], ["ph$1038a", "i43", 7, 7, {"HIT_DEF": 7}, {"R": 7}], ["ph$129b9", "ang", 99, 98, {"HIT_DEF": 99}, {"K": 99}], ["ph$129c0", "ang", 19, 19, {"HIT_DEF": 19}, {"K": 19}], ["ph$129de", "ang", 3, 2, {"HIT_DEF": 3}, {"K": 3}], ["ph$129f3", "ang", 22, 22, {"HIT_DEF": 22}, {"K": 22}], ["ph$12a00", "i43", 16, 14, {"HIT_DEF": 16}, {"R": 16}], ["ph$12a42", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$12a49", "ang", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$12a4e", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$12f4e", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1300e", "i43", 12, 12, {"HIT_DEF": 12}, {"R": 12}], ["ph$1309e", "ang", 85, 85, {"HIT_DEF": 85}, {"K": 85}], ["ph$130b2", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$13139", "i43", 18, 18, {"HIT_DEF": 18}, {"R": 18}], ["ph$1315e", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$131cf", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$131dd", "ang", 6, 6, {"HIT_DEF": 6}, {"K": 6}], ["ph$131e4", "ang", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$13217", "i43", 17, 17, {"HIT_DEF": 17}, {"R": 17}], ["ph$1322d", "i43", 28, 28, {"HIT_DEF": 28}, {"R": 28}], ["ph$13232", "ang", 12, 12, {"HIT_DEF": 12}, {"K": 5, "O": 7}], ["ph$1323e", "ang", 13, 13, {"HIT_DEF": 13}, {"O": 12, "K": 1}], ["ph$1324a", "ang", 66, 66, {"HIT_DEF": 66}, {"K": 65, "O": 1}], ["ph$13256", "ang", 80, 80, {"HIT_DEF": 80}, {"K": 80}], ["ph$13780", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1378e", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$13795", "i43", 7, 7, {"HIT_DEF": 7}, {"R": 7}], ["ph$137ac", "ang", 7, 7, {"HIT_DEF": 7}, {"K": 7}], ["ph$13859", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$13862", "ang", 3, 3, {"HIT_DEF": 3}, {"O": 3}], ["ph$13869", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$138a3", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1816d", "i43", 13, 12, {"HIT_DEF": 13}, {"R": 13}], ["ph$181bd", "ang", 189, 188, {"HIT_DEF": 189}, {"K": 134, "O": 54, "PENDING": 1}], ["ph$181ca", "i43", 1, 1, {"HIT_ENTRY": 1}, {"R": 1}], ["ph$181d2", "ang", 1, 1, {"HIT_DEF": 1}, {"O": 1}], ["ph$184af", "i43", 11, 11, {"HIT_DEF": 11}, {"R": 11}]]),
  (1, [["ph$081ce", "dist", 1107, 1107, {"HIT_DEF": 1107}, {"K": 1107}], ["ph$081d7", "i43", 175, 175, {"HIT_DEF": 175}, {"R": 161, "O": 14}], ["ph$08204", "dist", 86, 86, {"HIT_DEF": 86}, {"K": 86}], ["ph$0826e", "dist", 4, 4, {"HIT_DEF": 4}, {"K": 4}], ["ph$08589", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$08674", "dist", 19, 19, {"HIT_DEF": 19}, {"O": 15, "K": 4}], ["ph$0868d", "i43", 17, 17, {"HIT_DEF": 17}, {"R": 17}], ["ph$086bb", "dist", 10, 10, {"HIT_DEF": 10}, {"O": 9, "K": 1}], ["ph$086d1", "i43", 10, 10, {"HIT_DEF": 10}, {"R": 10}], ["ph$086e0", "dist", 8, 8, {"HIT_DEF": 8}, {"O": 5, "K": 3}], ["ph$086f4", "i43", 8, 8, {"HIT_DEF": 8}, {"R": 8}], ["ph$08703", "dist", 3, 3, {"HIT_DEF": 3}, {"K": 1, "O": 2}], ["ph$08717", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$08726", "dist", 4, 4, {"HIT_DEF": 4}, {"O": 3, "K": 1}], ["ph$0873a", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$08749", "dist", 7, 7, {"HIT_DEF": 7}, {"K": 2, "O": 5}], ["ph$08765", "i43", 5, 5, {"HIT_DEF": 5}, {"R": 5}], ["ph$08774", "dist", 18, 18, {"HIT_DEF": 18}, {"O": 12, "K": 4, "PENDING": 2}], ["ph$087a7", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$087b3", "i43", 14, 14, {"HIT_DEF": 14}, {"R": 14}], ["ph$087ce", "dist", 10, 10, {"HIT_DEF": 10}, {"K": 10}], ["ph$08812", "dist", 5, 5, {"HIT_DEF": 5}, {"K": 5}], ["ph$0890e", "dist", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$0897b", "dist", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$08c94", "dist", 55, 55, {"HIT_DEF": 55}, {"K": 43, "O": 12}], ["ph$08d99", "i43", 43, 43, {"HIT_DEF": 43}, {"R": 43}], ["ph$08d9d", "dist", 43, 43, {"HIT_DEF": 43}, {"K": 43}], ["ph$08e5a", "dist", 6, 6, {"HIT_DEF": 6}, {"K": 6}], ["ph$09fb3", "i43", 102, 102, {"HIT_DEF": 102}, {"O": 1, "R": 101}], ["ph$0a01c", "ang", 56, 56, {"HIT_DEF": 56}, {"O": 55, "K": 1}], ["ph$0a02a", "i43", 262, 262, {"HIT_DEF": 262}, {"R": 248, "O": 14}], ["ph$0ae63", "i43", 12, 12, {"RMW_HIT": 12}, {"R": 12}], ["ph$0af24", "i43", 13, 13, {"HIT_DEF": 13}, {"R": 10, "O": 3}], ["ph$0af35", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$0af90", "i43", 21, 21, {"HIT_DEF": 21}, {"O": 9, "R": 12}], ["ph$0afae", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$0afbb", "i43", 6, 6, {"HIT_DEF": 6}, {"R": 6}], ["ph$0b0b6", "ang", 43, 43, {"HIT_DEF": 43}, {"O": 25, "K": 18}], ["ph$10364", "i43", 5, 5, {"HIT_DEF": 5}, {"R": 5}], ["ph$1038a", "i43", 18, 18, {"HIT_DEF": 18}, {"R": 18}], ["ph$129b9", "ang", 136, 136, {"HIT_DEF": 136}, {"K": 135, "O": 1}], ["ph$129de", "ang", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$129ec", "ang", 41, 41, {"HIT_DEF": 41}, {"K": 41}], ["ph$129f3", "ang", 23, 23, {"HIT_DEF": 23}, {"K": 23}], ["ph$12a00", "i43", 26, 26, {"HIT_DEF": 26}, {"R": 26}], ["ph$1300e", "i43", 11, 11, {"HIT_DEF": 11}, {"R": 11}], ["ph$13139", "i43", 31, 31, {"HIT_DEF": 31}, {"R": 31}], ["ph$1315e", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$13217", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$1322d", "i43", 26, 26, {"HIT_DEF": 26}, {"R": 26}], ["ph$1323e", "ang", 35, 35, {"HIT_DEF": 35}, {"K": 8, "O": 27}], ["ph$1324a", "ang", 60, 60, {"HIT_DEF": 60}, {"K": 60}], ["ph$13780", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$1378e", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$13795", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$137ac", "ang", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$1816d", "i43", 88, 88, {"HIT_DEF": 88}, {"R": 44, "O": 44}], ["ph$181bd", "ang", 221, 221, {"HIT_DEF": 221}, {"K": 88, "O": 131, "PENDING": 2}], ["ph$182aa", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$184af", "i43", 88, 88, {"HIT_DEF": 88}, {"R": 88}], ["ph$192fd", "i43", 4, 4, {"HIT_DEF": 4}, {"O": 4}], ["ph$19371", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$195c2", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$195c4", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1d7fb", "i43", 7, 7, {"HIT_DEF": 7}, {"O": 4, "PENDING": 3}], ["ph$1ef62", "i43", 2, 2, {"HIT_DEF": 2}, {"O": 2}], ["ph$1ef6d", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1fd7b", "dist", 14, 14, {"HIT_DEF": 14}, {"PENDING": 6, "O": 7, "K": 1}]]),
  (2, [["ph$081ce", "dist", 1818, 1818, {"HIT_DEF": 1818}, {"K": 1818}], ["ph$081d7", "i43", 114, 114, {"HIT_DEF": 114}, {"R": 91, "O": 23}], ["ph$08204", "dist", 98, 98, {"HIT_DEF": 98}, {"K": 98}], ["ph$0826e", "dist", 20, 20, {"HIT_DEF": 20}, {"K": 20}], ["ph$083b9", "dist", 1, 1, {"HIT_DEF": 1}, {"O": 1}], ["ph$083db", "dist", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$08589", "i43", 7, 7, {"HIT_DEF": 7}, {"R": 7}], ["ph$08674", "dist", 13, 13, {"HIT_DEF": 13}, {"K": 9, "O": 4}], ["ph$0868d", "i43", 12, 12, {"HIT_DEF": 12}, {"R": 12}], ["ph$086bb", "dist", 2, 2, {"HIT_DEF": 2}, {"O": 1, "K": 1}], ["ph$086d1", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$086e0", "dist", 2, 2, {"HIT_DEF": 2}, {"O": 1, "K": 1}], ["ph$086f4", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$08703", "dist", 3, 3, {"HIT_DEF": 3}, {"O": 1, "K": 2}], ["ph$08717", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$08726", "dist", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$0873a", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$08749", "dist", 6, 6, {"HIT_DEF": 6}, {"K": 5, "O": 1}], ["ph$08765", "i43", 6, 6, {"HIT_DEF": 6}, {"R": 6}], ["ph$08774", "dist", 10, 10, {"HIT_DEF": 10}, {"K": 10}], ["ph$087b3", "i43", 8, 8, {"HIT_DEF": 8}, {"R": 8}], ["ph$087ce", "dist", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$08812", "dist", 8, 8, {"HIT_DEF": 8}, {"K": 8}], ["ph$08847", "dist", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$08a5a", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$08c94", "dist", 9, 9, {"HIT_DEF": 9}, {"K": 6, "O": 3}], ["ph$08d99", "i43", 7, 7, {"HIT_DEF": 7}, {"R": 7}], ["ph$08d9d", "dist", 7, 7, {"HIT_DEF": 7}, {"K": 5, "O": 2}], ["ph$08e5a", "dist", 4, 4, {"HIT_DEF": 4}, {"K": 4}], ["ph$09250", "dist", 1, 1, {"HIT_DEF": 1}, {"O": 1}], ["ph$09872", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$09959", "dist", 3, 3, {"RMW_HIT": 3}, {"K": 3}], ["ph$09ac6", "dist", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$09fb3", "i43", 25, 25, {"HIT_DEF": 25}, {"O": 1, "R": 24}], ["ph$0a01c", "ang", 91, 91, {"HIT_DEF": 91}, {"O": 84, "K": 7}], ["ph$0a02a", "i43", 230, 230, {"HIT_DEF": 230}, {"R": 203, "O": 27}], ["ph$0a275", "ang", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$0a27a", "i43", 3, 3, {"HIT_DEF": 3}, {"O": 3}], ["ph$0a286", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$0ae63", "i43", 5, 5, {"RMW_HIT": 5}, {"R": 5}], ["ph$0af24", "i43", 6, 6, {"HIT_DEF": 6}, {"O": 3, "R": 3}], ["ph$0af90", "i43", 5, 5, {"HIT_DEF": 5}, {"O": 2, "R": 3}], ["ph$0afbb", "i43", 9, 9, {"HIT_DEF": 9}, {"R": 9}], ["ph$0b0b6", "ang", 20, 20, {"HIT_DEF": 20}, {"O": 10, "K": 10}], ["ph$102b1", "dist", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$10364", "i43", 5, 5, {"HIT_DEF": 5}, {"R": 5}], ["ph$1037e", "i43", 9, 9, {"HIT_DEF": 9}, {"R": 9}], ["ph$1038a", "i43", 10, 10, {"HIT_DEF": 10}, {"R": 10}], ["ph$104c7", "i43", 5, 5, {"HIT_DEF": 5}, {"R": 5}], ["ph$104f8", "i43", 9, 9, {"HIT_DEF": 9}, {"R": 9}], ["ph$129b9", "ang", 96, 96, {"HIT_DEF": 96}, {"K": 96}], ["ph$129c0", "ang", 184, 184, {"HIT_DEF": 184}, {"K": 184}], ["ph$129de", "ang", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$129ec", "ang", 41, 41, {"HIT_DEF": 41}, {"K": 41}], ["ph$129f3", "ang", 41, 41, {"HIT_DEF": 41}, {"K": 41}], ["ph$12a00", "i43", 34, 34, {"HIT_DEF": 34}, {"R": 34}], ["ph$12a42", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$12a49", "ang", 5, 5, {"HIT_DEF": 5}, {"K": 5}], ["ph$12a4e", "i43", 6, 6, {"HIT_DEF": 6}, {"R": 6}], ["ph$12b28", "i43", 2, 2, {"HIT_DEF": 2}, {"O": 2}], ["ph$12f4e", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1300e", "i43", 20, 20, {"HIT_DEF": 20}, {"R": 20}], ["ph$1309e", "ang", 71, 71, {"HIT_DEF": 71}, {"K": 71}], ["ph$130a5", "ang", 18, 18, {"HIT_DEF": 18}, {"K": 18}], ["ph$130b2", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$13139", "i43", 24, 24, {"HIT_DEF": 24}, {"R": 23, "PENDING": 1}], ["ph$1315e", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$131cf", "ang", 126, 126, {"HIT_DEF": 126}, {"K": 126}], ["ph$131dd", "ang", 8, 8, {"HIT_DEF": 8}, {"K": 8}], ["ph$131e4", "ang", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$13217", "i43", 19, 19, {"HIT_DEF": 19}, {"R": 19}], ["ph$1322d", "i43", 42, 42, {"HIT_DEF": 42}, {"R": 42}], ["ph$13232", "ang", 25, 25, {"HIT_DEF": 25}, {"K": 8, "O": 16, "PENDING": 1}], ["ph$1323e", "ang", 15, 15, {"HIT_DEF": 15}, {"O": 11, "K": 4}], ["ph$1324a", "ang", 61, 61, {"HIT_DEF": 61}, {"K": 60, "O": 1}], ["ph$13256", "ang", 87, 87, {"HIT_DEF": 87}, {"K": 87}], ["ph$13780", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$1378e", "i43", 8, 8, {"HIT_DEF": 8}, {"R": 8}], ["ph$13795", "i43", 11, 11, {"HIT_DEF": 11}, {"R": 11}], ["ph$137ac", "ang", 11, 11, {"HIT_DEF": 11}, {"K": 11}], ["ph$13859", "i43", 6, 6, {"HIT_DEF": 6}, {"R": 6}], ["ph$13862", "ang", 4, 4, {"HIT_DEF": 4}, {"O": 4}], ["ph$13869", "ang", 2, 2, {"HIT_DEF": 2}, {"K": 1, "O": 1}], ["ph$138a3", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1816d", "i43", 13, 13, {"HIT_DEF": 13}, {"R": 13}], ["ph$181bd", "ang", 191, 191, {"HIT_DEF": 191}, {"K": 134, "O": 56, "PENDING": 1}], ["ph$181ca", "i43", 1, 1, {"HIT_ENTRY": 1}, {"R": 1}], ["ph$181d2", "ang", 1, 1, {"HIT_DEF": 1}, {"O": 1}], ["ph$184af", "i43", 11, 11, {"HIT_DEF": 11}, {"R": 11}], ["ph$192fd", "i43", 11, 11, {"HIT_DEF": 11}, {"O": 4, "R": 7}], ["ph$1935f", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$19371", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$195c2", "i43", 4, 4, {"HIT_DEF": 4}, {"R": 4}], ["ph$195c4", "i43", 4, 4, {"HIT_DEF": 4}, {"O": 3, "PENDING": 1}], ["ph$1d1a1", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$1d7fb", "i43", 7, 7, {"HIT_DEF": 7}, {"O": 6, "PENDING": 1}], ["ph$1ef62", "i43", 2, 2, {"HIT_DEF": 2}, {"O": 2}], ["ph$1ef6d", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1fd7b", "dist", 14, 14, {"HIT_DEF": 14}, {"PENDING": 4, "O": 9, "K": 1}]]),
  (3, [["ph$081ce", "dist", 1868, 1868, {"HIT_DEF": 1868}, {"K": 1868}], ["ph$081d7", "i43", 405, 405, {"HIT_DEF": 405}, {"R": 364, "O": 41}], ["ph$08204", "dist", 366, 366, {"HIT_DEF": 366}, {"K": 366}], ["ph$0826e", "dist", 16, 16, {"HIT_DEF": 16}, {"K": 16}], ["ph$08589", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$08674", "dist", 37, 37, {"HIT_DEF": 37}, {"O": 16, "K": 21}], ["ph$0868d", "i43", 36, 36, {"HIT_DEF": 36}, {"R": 36}], ["ph$086bb", "dist", 18, 18, {"HIT_DEF": 18}, {"K": 7, "O": 11}], ["ph$086d1", "i43", 18, 18, {"HIT_DEF": 18}, {"R": 18}], ["ph$086e0", "dist", 26, 26, {"HIT_DEF": 26}, {"O": 13, "K": 13}], ["ph$086f4", "i43", 26, 26, {"HIT_DEF": 26}, {"R": 26}], ["ph$08703", "dist", 23, 23, {"HIT_DEF": 23}, {"K": 15, "O": 8}], ["ph$08717", "i43", 23, 23, {"HIT_DEF": 23}, {"R": 23}], ["ph$08726", "dist", 21, 21, {"HIT_DEF": 21}, {"O": 9, "K": 12}], ["ph$0873a", "i43", 21, 21, {"HIT_DEF": 21}, {"R": 21}], ["ph$08749", "dist", 44, 44, {"HIT_DEF": 44}, {"O": 17, "K": 27}], ["ph$08765", "i43", 38, 38, {"HIT_DEF": 38}, {"R": 38}], ["ph$08774", "dist", 29, 29, {"HIT_DEF": 29}, {"O": 6, "K": 21, "PENDING": 2}], ["ph$087a7", "i43", 6, 6, {"HIT_DEF": 6}, {"R": 6}], ["ph$087b3", "i43", 23, 23, {"HIT_DEF": 23}, {"R": 23}], ["ph$087ce", "dist", 11, 11, {"HIT_DEF": 11}, {"K": 11}], ["ph$08812", "dist", 12, 12, {"HIT_DEF": 12}, {"K": 12}], ["ph$088ac", "dist", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$0890e", "dist", 4, 4, {"HIT_DEF": 4}, {"K": 4}], ["ph$0897b", "dist", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$08c94", "dist", 110, 110, {"HIT_DEF": 110}, {"O": 52, "K": 58}], ["ph$08d99", "i43", 62, 62, {"HIT_DEF": 62}, {"R": 62}], ["ph$08d9d", "dist", 62, 62, {"HIT_DEF": 62}, {"K": 62}], ["ph$08e5a", "dist", 15, 15, {"HIT_DEF": 15}, {"K": 15}], ["ph$09336", "dist", 3, 3, {"HIT_DEF": 3}, {"K": 3}], ["ph$0934c", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$09379", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$09480", "i43", 2, 2, {"HIT_DEF": 2}, {"R": 2}], ["ph$09499", "ang", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$094e3", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$0950c", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$09fb3", "i43", 166, 166, {"HIT_DEF": 166}, {"O": 1, "R": 165}], ["ph$0a01c", "ang", 5, 5, {"HIT_DEF": 5}, {"O": 5}], ["ph$0a02a", "i43", 770, 770, {"HIT_DEF": 770}, {"R": 710, "O": 60}], ["ph$0ae63", "i43", 47, 47, {"RMW_HIT": 47}, {"R": 47}], ["ph$0af24", "i43", 24, 24, {"HIT_DEF": 24}, {"O": 6, "R": 18}], ["ph$0af35", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$0af90", "i43", 73, 73, {"HIT_DEF": 73}, {"R": 32, "O": 41}], ["ph$0afae", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$0afbb", "i43", 13, 13, {"HIT_DEF": 13}, {"R": 13}], ["ph$0b0b6", "ang", 114, 114, {"HIT_DEF": 114}, {"O": 88, "K": 26}], ["ph$1029a", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$102bb", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$10364", "i43", 14, 14, {"HIT_DEF": 14}, {"R": 14}], ["ph$1038a", "i43", 29, 29, {"HIT_DEF": 29}, {"R": 29}], ["ph$1048d", "dist", 4, 4, {"HIT_DEF": 4}, {"K": 3, "O": 1}], ["ph$129b9", "ang", 108, 108, {"HIT_DEF": 108}, {"K": 108}], ["ph$129c0", "ang", 638, 638, {"HIT_DEF": 638}, {"K": 633, "O": 5}], ["ph$129de", "ang", 9, 9, {"HIT_DEF": 9}, {"K": 9}], ["ph$129ec", "ang", 119, 119, {"HIT_DEF": 119}, {"K": 119}], ["ph$129f3", "ang", 233, 233, {"HIT_DEF": 233}, {"K": 233}], ["ph$12a00", "i43", 59, 59, {"HIT_DEF": 59}, {"R": 59}], ["ph$12a42", "ang", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$12a49", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$12a4e", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$12aec", "ang", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$1300e", "i43", 31, 31, {"HIT_DEF": 31}, {"R": 31}], ["ph$1309e", "ang", 66, 66, {"HIT_DEF": 66}, {"K": 66}], ["ph$130a5", "ang", 182, 182, {"HIT_DEF": 182}, {"O": 2, "K": 180}], ["ph$130b2", "i43", 30, 30, {"HIT_DEF": 30}, {"R": 30}], ["ph$13139", "i43", 81, 81, {"HIT_DEF": 81}, {"R": 81}], ["ph$1315e", "i43", 47, 47, {"HIT_DEF": 47}, {"R": 47}], ["ph$131c8", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$131cf", "ang", 127, 127, {"HIT_DEF": 127}, {"K": 127}], ["ph$131dd", "ang", 2, 2, {"HIT_DEF": 2}, {"K": 2}], ["ph$131e4", "ang", 7, 7, {"HIT_DEF": 7}, {"K": 7}], ["ph$13217", "i43", 34, 34, {"HIT_DEF": 34}, {"R": 34}], ["ph$1321f", "ang", 23, 23, {"HIT_DEF": 23}, {"K": 23}], ["ph$1322d", "i43", 108, 108, {"HIT_DEF": 108}, {"R": 108}], ["ph$13232", "ang", 56, 56, {"HIT_DEF": 56}, {"O": 41, "K": 15}], ["ph$1323e", "ang", 36, 36, {"HIT_DEF": 36}, {"K": 13, "O": 23}], ["ph$1324a", "ang", 346, 346, {"HIT_DEF": 346}, {"K": 342, "O": 4}], ["ph$13256", "ang", 466, 466, {"HIT_DEF": 466}, {"K": 466}], ["ph$13780", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1378e", "i43", 7, 7, {"HIT_DEF": 7}, {"R": 7}], ["ph$13795", "i43", 8, 8, {"HIT_DEF": 8}, {"R": 8}], ["ph$137ac", "ang", 8, 8, {"HIT_DEF": 8}, {"K": 8}], ["ph$13859", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$13862", "ang", 1, 1, {"HIT_DEF": 1}, {"K": 1}], ["ph$138a3", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1816d", "i43", 182, 182, {"HIT_DEF": 182}, {"R": 161, "O": 21}], ["ph$1817d", "i43", 6, 6, {"HIT_DEF": 6}, {"R": 6}], ["ph$181bd", "ang", 2411, 2411, {"HIT_DEF": 2411}, {"K": 2247, "O": 163, "PENDING": 1}], ["ph$182aa", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$182f1", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$184af", "i43", 123, 123, {"HIT_DEF": 123}, {"R": 123}], ["ph$185e6", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$192fd", "i43", 6, 6, {"HIT_DEF": 6}, {"O": 3, "R": 3}], ["ph$19371", "i43", 3, 3, {"HIT_DEF": 3}, {"R": 3}], ["ph$195c2", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$195c4", "i43", 1, 1, {"HIT_DEF": 1}, {"PENDING": 1}], ["ph$1d7fb", "i43", 7, 7, {"HIT_DEF": 7}, {"O": 4, "PENDING": 3}], ["ph$1ef62", "i43", 2, 2, {"HIT_DEF": 2}, {"O": 2}], ["ph$1ef6d", "i43", 1, 1, {"HIT_DEF": 1}, {"R": 1}], ["ph$1fd7b", "dist", 14, 14, {"HIT_DEF": 14}, {"PENDING": 8, "O": 5, "K": 1}]]),
]
# END PIN_SITE
fails, notes = [], []
def chk(ok, msg):
    if not ok: fails.append(msg)
def load(p):
    with open(p, encoding="utf-8") as f: return json.load(f)
def readl(p):
    return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def H4(n): return "$%04x" % n
def H5(n): return "ph$%05x" % n
RANK = {"X":0,"O":1,"V":2,"K":3,"R":4,"T":5}
def timeline(rows): return sorted(rows, key=lambda e: (e["s"], RANK[e["t"]]))
# ── ROM 镜像＋SPEC（与工具同源的两份独立件：ROM 走 gen；SPEC 直接解析 mos6502.js）──
ROMPATH = os.path.join(RUN, "_rom.bin")
def _rom():
    if not os.path.isfile(ROMPATH):
        subprocess.run(["node","-e","const{readRom}=require('%s');const fs=require('fs');"
                        "fs.writeFileSync('%s',readRom([]).subarray(16))"
                        % (os.path.join(WS,"tools","rom_image.js"), ROMPATH)], check=True)
    return open(ROMPATH,"rb").read()
ROM = _rom()
def _spec():
    src = open(os.path.join(WS,"core","cpu","mos6502.js"),encoding="utf-8").read()
    m = re.search(r"const SPEC=`([\s\S]*?)`;", src)
    tok = m.group(1).split()
    assert len(tok)==256, "SPEC 条目 %d≠256" % len(tok)
    mn={}; md={}
    for op,t in enumerate(tok):
        i=t.index(","); mn[op]=t[:i].lower(); md[op]=t[i+1:]
    return mn,md
SMN,SMD=_spec()
MDLEN={"m":1,"c":1,"i":2,"r":2,"z":2,"X":2,"Y":2,"I":2,"J":2,"a":3,"A":3,"B":3}
# ── Python 版 defPred（独立实现；现场全取事件内嵌 dd）──────────────────────────
def py_opd(dd, rom_read_abs):
    md=dd["md"]
    if md=="i": return dd["imm"]
    if md=="z": return dd["ov"]
    if md in ("X","Y","a","A","B","I","J"):
        if dd["eaData"] is not None and dd["eaData"]>=0x8000:
            if dd["dataPh"] is None: return None
            assert (dd["dataPh"]&0x1fff)==(dd["eaData"]&0x1fff), "dataPh 页内偏移与 ea 不符"
            return ROM[dd["dataPh"]]
        return dd["ov"]
    return None
def py_pred(dd):
    mn=dd["mn"]; a,x,y=dd["a"],dd["x"],dd["y"]; c=dd["c"]; dec=dd.get("d",0)
    if mn in ("adc","sbc","and","ora","eor") and dec: return ("UNPRED",None)
    if mn in ("lda","ldx","ldy"):
        v=py_opd(dd,None)
        return ("UNPRED",None) if v is None else (v&0xff,None)
    if mn=="tya": return y&0xff,None
    if mn=="tay": return a&0xff,None
    if mn=="txa": return x&0xff,None
    if mn=="tax": return a&0xff,None
    if mn=="iny": return (y+1)&0xff,None
    if mn=="dey": return (y-1)&0xff,None
    if mn=="inx": return (x+1)&0xff,None
    if mn=="dex": return (x-1)&0xff,None
    if mn=="pla":
        if dd["ov"] is None: return ("UNPRED",None)
        return dd["ov"]&0xff,None   # 栈字节：现场在 JS 内存，只嵌 ov（RAM 级边界）
    if mn=="asl": return (a<<1)&0xff,None
    if mn=="lsr": return a>>1,None
    if mn=="rol": return ((a<<1)|c)&0xff,None
    if mn=="ror": return ((c<<7)|(a>>1))&0xff,None
    k=py_opd(dd,None)
    if k is None: return ("UNPRED",None)
    if mn=="and": return a&k,None
    if mn=="ora": return a|k,None
    if mn=="eor": return a^k,None
    if mn=="adc": return (a+k+c)&0xff,None
    if mn=="sbc": return (a-k-1+c)&0xff,None
    return ("UNPRED",None)
# ── 主循环 ────────────────────────────────────────────────────────────────────
pin_rows, site_rows = [], []
cross_sites=set()   # 跨族写站（变址写覆盖 ang＋dist 两个区间）
for bi in ACT:
    tape, N0, S0 = BANDS_ALL[bi]
    P = load(os.path.join(RUN, "b%d.json" % bi))
    E = readl(os.path.join(RUN, "b%d.jsonl" % bi))
    chk(P["band"]==bi and P["tape"]==tape, "A[%d] band/tape 不符" % bi)
    # A 流自洽
    # s 口径（承 p5b69 量具自纠第 12 条）：闭合事件 X 的 s 是「闭合点」的 seq，允许与其它类型同值，
    # 同 s 时排序键 X<O<V<K<R<T ⇒ X 排最前。因此唯一性只判非 X；X 的 s 必须落在非 X 的 s 集合内，
    # 或者正好等于流尾 seqMax（流尾闭合，其后没有任何事件）。
    badsort=0; prevkey=None
    for e in E:
        key=(e["s"],RANK[e["t"]])
        if prevkey is not None and key<prevkey: badsort+=1
        prevkey=key
    chk(badsort==0, "A[%d] 流内顺序不合 (s,rank) 键序 %d 处" % (bi,badsort))
    seen_s=set()
    for e in E:
        if e["t"]!="X":
            if e["s"] in seen_s: chk(False, "A[%d] s 重复 %d" % (bi, e["s"]))
            seen_s.add(e["s"])
        wflag = 1 if (e["f"]>=P["from"] and e["f"]<P["frames"]) else 0
        chk(e["win"]==wflag, "A[%d] win 旗标不符 t=%s s=%d" % (bi, e["t"], e["s"]))
    for e in E:
        if e["t"]=="X" and e["s"] not in seen_s and e["s"]!=P["seqMax"]:
            chk(False, "A[%d] 闭合 s=%d 既不与任何事件同值也不等于流尾 seqMax %d" % (bi,e["s"],P["seqMax"]))
    nT=Counter(e["t"] for e in E)
    chk(nT["V"]==P["writes"]["all"], "A[%d] V 笔数 %d≠%d" % (bi, nT["V"], P["writes"]["all"]))
    chk(nT["K"]==P["kernel"]["entries"], "A[%d] K 笔数 %d≠内核入口 %d" % (bi, nT["K"], P["kernel"]["entries"]))
    chk(nT["T"]==P["kernel"]["tail9"], "A[%d] T 笔数 %d≠tail9 %d" % (bi, nT["T"], P["kernel"]["tail9"]))
    chk(nT["O"]==nT["X"]+P["wstat"]["unclosedAtEnd"], "A[%d] 开闭括号笔数不闭合 O %d X %d 未闭合 %d" %
        (bi,nT["O"],nT["X"],P["wstat"]["unclosedAtEnd"]))
    chk(nT["O"]==P["meta"]["windows"]["total"], "A[%d] O 笔数 %d≠windows.total %d" % (bi,nT["O"],P["meta"]["windows"]["total"]))
    # B★ 括号重放
    stack=[]; span_max={"C6":0,"C12":0}; idxs={"C6":set(),"C12":set()}; nmi_in=0; straddle=0
    for e in E:
        if e["t"]=="O":
            chk(not stack, "B[%d] 嵌套开括号 s=%d" % (bi, e["s"]))
            stack.append(e); nmi_in+= e.get("nmi",0) if e.get("nmi") else 0
        elif e["t"]=="X":
            chk(bool(stack), "B[%d] 空栈闭合 s=%d" % (bi, e["s"]))
            if not stack: continue
            o=stack.pop()
            chk(o["chain"]==e["chain"] and o["idx"]==e["idx"] and o["slot"]==e["slot"],
                "B[%d] 闭合不匹配 s=%d open=%s/%s/%s close=%s/%s/%s" % (bi,e["s"],o["chain"],o["idx"],o["slot"],e["chain"],e["idx"],e["slot"]))
            chk(e["span"]==e["f"]-o["f"], "B[%d] span 不符 s=%d" % (bi,e["s"]))
            span_max[e["chain"]]=max(span_max[e["chain"]], e["span"])
            idxs[e["chain"]].add(e["idx"])
            if o["win"]!=e["win"]: straddle+=1
    chk(not stack, "B[%d] 流尾未配对 %d" % (bi, len(stack)))
    closed=[e for e in E if e["t"]=="X"]
    wins={"total":len(closed),"win":sum(1 for e in closed if e["win"]),
      "c6":sum(1 for e in closed if e["chain"]=="C6"),"c12":sum(1 for e in closed if e["chain"]=="C12"),
      "winC6":sum(1 for e in closed if e["chain"]=="C6" and e["win"]),
      "winC12":sum(1 for e in closed if e["chain"]=="C12" and e["win"]),
      "unclosedAtEnd":P["wstat"]["unclosedAtEnd"],
      "distinctIdx6":len(idxs["C6"]),"distinctIdx12":len(idxs["C12"]),
      "spanMax6":span_max["C6"],"spanMax12":span_max["C12"],
      "nmiInside":sum(1 for e in closed if e.get("nmi"))}
    chk(straddle==0, "B[%d] 跨发布窗开口 %d≠0" % (bi, straddle))
    # C★ 跨批恒等（双通道：证人现算 vs p5b69 钉档；工具 metaDiff 空）
    p69=load(os.path.join(EV,"p5b69_pin_band%d.json" % bi))
    for k in CMPK:
        chk(wins[k]==p69["meta"]["windows"][k],
            "C[%d] 跨批失配 %s 现算 %s p5b69 %s" % (bi,k,wins[k],p69["meta"]["windows"][k]))
    chk(P["metaDiff"]=={}, "C[%d] 工具 metaDiff 非空 %s" % (bi, json.dumps(P["metaDiff"])))
    # 同批双通道：工具发表的 windows 汇总也必须等于证人从事件流现算的汇总
    #（少这一条，手改 meta.windows 的变异只会溜过去——首版电池 M12 就是这样漏掉的）
    for k in CMPK:
        chk(wins[k]==P["meta"]["windows"].get(k),
            "C[%d] 工具 windows 与现算失配 %s 现算 %s 工具 %s" % (bi,k,wins[k],P["meta"]["windows"].get(k)))
    # D★ 值来源独立复算
    nrom=nram=nentry=ncls=0
    for e in E:
        if e["t"]!="V" or e.get("rmwRead"): continue
        cls=e["cls"]
        if cls in ("HIT_DEF","MISS_DEF"):
            dd=e.get("dd")
            chk(dd is not None, "D[%d] %s 无 dd s=%d" % (bi, cls, e["s"]))
            if dd is None: continue
            op=ROM[dd["ph"]]
            chk(SMN[op]==dd["mn"], "D[%d] ROM 字节 mn 不符 s=%d ph=%s rom=%s dd=%s" % (bi,e["s"],H5(dd["ph"]),SMN[op],dd["mn"]))
            chk(SMD[op]==dd["md"], "D[%d] ROM 字节模式不符 s=%d ph=%s rom=%s dd=%s" % (bi,e["s"],H5(dd["ph"]),SMD[op],dd["md"]))
            pv, _ = py_pred(dd)
            if pv=="UNPRED":
                chk(False, "D[%d] 登记可预测但 Python 不可算 s=%d %s" % (bi,e["s"],dd["mn"]))
            else:
                nram+=1
                if dd.get("eaData") is not None and dd["eaData"]>=0x8000: nrom+=1
                chk(pv==e["pv"], "D[%d] pv 复算不符 s=%d py=%s js=%s" % (bi,e["s"],pv,e["pv"]))
                want="HIT_DEF" if pv==e["post"] else "MISS_DEF"
                chk(want==cls, "D[%d] 分类复算不符 s=%d want=%s got=%s" % (bi,e["s"],want,cls))
                ncls+=1
        elif cls in ("HIT_ENTRY","MISS_ENTRY"):
            nentry+=1
            want="HIT_ENTRY" if e.get("pv")==e["post"] else "MISS_ENTRY"
            chk(want==cls, "D[%d] ENTRY 分类不符 s=%d" % (bi,e["s"]))
        elif cls=="DEF_UNPREDICTABLE":
            dd=e.get("dd")
            chk(dd is not None and (dd.get("mn") in ("adc","sbc","and","ora","eor") or
                dd.get("md") in ("m",) or dd.get("ov") is None or
                (dd.get("eaData") is not None and 0x2000<=dd["eaData"]<=0x401f)),
                "D[%d] UNPREDICTABLE 理由无法独立核对 s=%d" % (bi,e["s"]))
    # E★ RMW 恒等
    for e in E:
        if e["t"]!="V" or not e.get("rmw"): continue
        if e.get("rmwRead"):
            chk(e["post"]==e["pre"], "E[%d] rmwRead 回写值≠pre s=%d" % (bi,e["s"]))
            continue
        mn=e["mn"]; pre=e["pre"]
        # 进位现场：dd 对 RMW 不记（RMW 不用 def 链）⇒ rol/ror 只核非进位族，进位族登记为边界
        if mn in ("inc","dec","asl","lsr"):
            exp={"inc":(pre+1)&0xff,"dec":(pre-1)&0xff,"asl":(pre<<1)&0xff,"lsr":pre>>1}[mn]
            want="RMW_HIT" if exp==e["post"] else "RMW_MISS"
            chk(want==e["cls"], "E[%d] RMW 复算不符 s=%d want=%s got=%s" % (bi,e["s"],want,e["cls"]))
        else:
            chk(e["cls"] in ("RMW_HIT","RMW_MISS"), "E[%d] RMW(rol/ror) 分类越界 s=%d" % (bi,e["s"]))
    # F def 自检
    chk(P["def"]["bad"]==0, "F[%d] defBad=%d≠0" % (bi, P["def"]["bad"]))
    for rg in ("A","X","Y"):
        h=P["def"]["hit"][rg]
        chk(h[0]==h[1]+h[2]+h[3], "F[%d] defHit[%s] 恒等失配" % (bi, rg))
    for k,v in P["hooks"].items():
        chk(v["tag"]=="ok", "F[%d] 站位 %s 不可挂钩 %s" % (bi, k, v["tag"]))
    for k in MACHINE_ZERO:
        chk(P["wstat"].get(k,0)==0, "F[%d] 机器判据 %s=%s≠0" % (bi, k, P["wstat"].get(k)))
    chk(P["ANOM"]==[] and P["anomTot"]=={}, "F[%d] ANOM 非空" % bi)
    # G 内核计数恒等＋消费重放
    ks=[e for e in E if e["t"]=="K" and e["kind"]=="kernel"]
    chk(len(ks)==P["kernel"]["entries"], "G[%d] K 笔数 %d≠%d" % (bi,len(ks),P["kernel"]["entries"]))
    chk(sum(1 for e in ks if e["d"]==0)==P["kernel"]["d0"], "G[%d] d0 不符" % bi)
    chk(sum(1 for e in ks if e["chain"])==P["kernel"]["win"], "G[%d] 窗内不符" % bi)
    chk(sum(1 for e in ks if e["chain"] and e["d"]==0)==P["kernel"]["winD0"], "G[%d] winD0 不符" % bi)
    # 消费重放：独立重跑 pending 机制，逐笔核 V 事件的 consumed 字段
    pend={f:{ } for f in ("i43","ang","dist")}   # fam -> slot -> key
    res={}
    for e in timeline(E):
        if e["t"]=="V" and not e.get("rmwRead"):
            key=(e["site"],e["s"]); p=pend[e["fam"]].get(e["slot"])
            if p is not None and p not in res: res[p]="O"
            pend[e["fam"]][e["slot"]]=key
        elif e["t"]=="K" and e["kind"]=="kernel":
            p=pend["dist"].get(e["slot"])
            if p is not None and p not in res: res[p]="K"
            if e["d"]>0:
                p=pend["ang"].get(e["slot"])
                if p is not None and p not in res: res[p]="K"
        elif e["t"]=="R":
            p=pend["i43"].get(e["slot"])
            if p is not None and p not in res: res[p]="R"
    for fam in pend:
        for p in pend[fam].values():
            if p not in res: res[p]="PENDING"
    bad=0
    for e in E:
        if e["t"]!="V" or e.get("rmwRead"): continue
        want=res.get((e["site"],e["s"]))
        if want!=(e["consumed"] or "PENDING"):
            bad+=1
            if bad<=3: chk(False, "G[%d] consumed 失配 s=%d 重放 %s 工具 %s" % (bi,e["s"],want,e["consumed"]))
    chk(bad==0, "G[%d] consumed 失配共 %d 笔" % (bi,bad))
    pin_rows.append((bi, wins["total"], wins["win"], P["wstat"]["close6"], P["wstat"]["jsr12"],
                     wins["winC12"], P["kernel"]["entries"], P["kernel"]["win"], P["kernel"]["winD0"],
                     P["writes"]["all"], P["writes"]["valid"], P["writes"]["win"],
                     sum(v for k,v in P["writes"]["byFamCls"].items() if k.endswith("HIT_DEF")),
                     sum(v for k,v in P["writes"]["byFamCls"].items() if k.endswith("HIT_ENTRY")),
                     sum(v for k,v in P["writes"]["byFamCls"].items() if k.endswith("RMW_HIT")),
                     sum(v for k,v in P["writes"]["byFamCls"].items() if "MISS" in k or k.endswith(("NO_DEF_AT_ALL","UNRESOLVED","DEF_UNPREDICTABLE"))),
                     nT["R"], nT["O"], nT["X"]))
    # J 站级对账（口径与工具一致：只发表 winLd>0 的站，即发布窗内至少有一次非回写装载）
    agg={}
    for e in E:
        if e["t"]!="V" or e.get("rmwRead"): continue
        S=agg.setdefault(e["site"], {"fam":e["fam"],"fams":set(),"n":0,"winLd":0,"cls":Counter(),"consumed":Counter()})
        S["fams"].add(e["fam"])
        S["n"]+=1; S["winLd"]+= 1 if e["win"] else 0
        S["cls"][e["cls"]]+=1; S["consumed"][e["consumed"] or "PENDING"]+=1
    pub={k:v for k,v in agg.items() if v["winLd"]>0}
    got={r["site"]:(r["fam"],r["n"],sum(r["cls"].values()),{k:v for k,v in r["cls"].items()},dict(r["consumed"])) for r in P["siteRows"]}
    chk(set(got)==set(pub), "J[%d] 站点集合不等 工具 %d 现算(winLd>0) %d 仅现算 %s" % (bi,len(got),len(pub),sorted(set(agg)-set(got))[:6]))
    for site,S in pub.items():
        g=got.get(site)
        if not g: continue
        chk(g[0]==S["fam"] and g[1]==S["n"] and dict(S["cls"])==g[3], "J[%d] 站 %s 多重集不符 工具 %s 现算 %s" % (bi,site,g,(S["fam"],S["n"],dict(S["cls"]))))
        chk(g[4]==dict(S["consumed"]), "J[%d] 站 %s 消费分布不符 工具 %s 现算 %s" % (bi,site,g[4],dict(S["consumed"])))
        # 站表 fam 列口径＝该站「首见事件」的家族（工具 siteAgg 在建站时定族）。
        # 变址写站（同一条 sta $030x,x 在 $030F..$031C 上滑动）会天然跨族 ⇒ 只判
        # 「工具登记的族必须真在该站出现过」，跨族站另记 notes 交证据文说明（band0/1/2/3 同现 ph$1fd7b）。
        chk(g[0] in S["fams"], "J[%d] 站 %s 工具族 %s 未在现算族 %s 内" % (bi,site,g[0],sorted(S["fams"])))
        if len(S["fams"])>1: cross_sites.add((bi,site,tuple(sorted(S["fams"]))))
    site_rows.append([bi, sorted([[site,S["fam"],S["n"],S["winLd"],dict(S["cls"]),dict(S["consumed"])]
                                  for site,S in pub.items()])])
    notes.append("band %d D 腿: 可预测 %d（其中操作数在 ROM 窗口逐笔读 ROM %d）/ "
                 "ENTRY 弱证据 %d / 分类复算 %d | "
                 "K %d T %d R %d V %d O %d X %d | 发表站 %d(winLd>0)／现算站全量 %d | 闭括号 %d"
                 % (bi,nram,nrom,nentry,ncls,nT["K"],nT["T"],nT["R"],nT["V"],nT["O"],nT["X"],
                    len(got),len(agg),wins["total"]))
    # I／J 钉档对账（P70_PINOUT=1 时只导出不判）
    if not PINOUT:
        exp=[r for r in PIN_ABS if r[0]==bi]
        chk(len(exp)==1, "I[%d] 钉表缺本带行（现有 %d 行）" % (bi,len(exp)))
        if exp and list(exp[0])!=list(pin_rows[-1]):
            lbl=["band","winTotal","winWin","close6","jsr12","winC12","kEntries","kWin","kWinD0",
                 "vAll","vValid","vWin","hitDef","hitEntry","rmwHit","missTot","rTot","oTot","xTot"]
            chk(False, "I[%d] 绝对读数漂移 %s" % (bi, {lbl[i]:(exp[0][i],pin_rows[-1][i])
                     for i in range(len(lbl)) if list(exp[0])[i]!=list(pin_rows[-1])[i]}))
        exps=[r for r in PIN_SITE if r[0]==bi]
        chk(len(exps)==1, "J[%d] 站级钉表缺本带行" % bi)
        if exps:
            a,b=exps[0][1], site_rows[-1][1]
            chk([x[0] for x in a]==[x[0] for x in b],
                "J[%d] 站集合漂移 只钉表 %s 只现算 %s" % (bi,
                  sorted({x[0] for x in a}-{x[0] for x in b})[:6], sorted({x[0] for x in b}-{x[0] for x in a})[:6]))
            da={x[0]:x for x in a}
            diffs=[x[0] for x in b if x[0] in da and da[x[0]]!=x]
            chk(not diffs, "J[%d] 站级读数漂移 %s" % (bi, [(x[0], da.get(x[0]), x) for x in [y for y in b if y[0] in diffs]][:3]))
print("D 腿计数（ROM 级操作数逐笔核／含 RAM 或栈操作数／ENTRY 弱证据／分类复算）；fails=%d" % len(fails))
for n in notes: print("  "+n)
if cross_sites: print("跨族写站（站表 fam 列＝首见家族）=", sorted(cross_sites))
if PINOUT:
    with open(os.path.join(RUN,"pin_abs.txt"),"w") as f:
        f.write(repr(pin_rows)+"\n"); 
    with open(os.path.join(RUN,"pin_site.txt"),"w") as f:
        json.dump(site_rows,f,ensure_ascii=False)
tagc=Counter(m.split("[",1)[0].split(" ",1)[0] for m in fails)
print("FAILtags=",dict(tagc))
if fails:
    with open(os.path.join(RUN,"witness_fails.txt"),"w",encoding="utf-8") as f:
        f.write("\n".join(fails)+"\n")
print("FAIL=",fails[:20] if fails else "[]")
sys.exit(1 if fails else 0)
