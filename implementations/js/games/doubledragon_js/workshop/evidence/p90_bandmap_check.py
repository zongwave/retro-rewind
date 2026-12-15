#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b90 判据＝观测带地图的独立复算（取证批，零规则落地）。

只读三样：原始地图 jsonl（工具 stdout 逐带一行）、仓库里的录像带本身、本文件自带的常量。
**不吃工具的 `cond` 字段**——13 条条件全部从原始计数用这份独立的 Python 重算一遍，
两边不等即红（工具的措辞错、筛选条件写漏一格，都在这里炸，而不是跟着一起错）。

判据分层（各说各的话）：
  C1 出处与预算   srcSha256 == 仓库带文件实算 sha256；budget 落在声明的规则上；witness 标记与
                  三条发表带一一对应；带数==33。
  C2 条件复算     13 条条件逐条独立重算，与工具 cond 字符串逐字相等；违例必须 0。
  C3 读侧互校     每个 n>0 的名册站：按**签名归属组**（本站＋它登记的 copies）合并总线读数。
                  折算是本核读模型的算术，逐类不同（越界执行 oob 的 ea 不落窗口，总线侧根本看不见）：
                    zp,X／zp,Y（两笔读）  rdSite == n−oob+idx0 且 baseSite == n−oob−idx0
                    abs,X／abs,Y（一笔读） rdSite == n−oob        且 baseSite == 0
                    标量读                rdSite == n            且 baseSite == 0（oob 恒 0）
                  **语义例程入口例外**：站点腿数的是 shell 入口次数，例程体内每次重读都在总线上留笔
                  （实测 ph$1d0b7 mirror_sort_oam_y：入口 2944 次 X 恒 6，总线 23552 笔 X=0..6 全有）。
                  这类站只验"总线腿 ≥ 站点腿折算值"，多出的笔数登记成 OBS，绝不折进等式；
                  入口集合由判据自己从 idiom/index.js 的 routines[].entryPhys 现取，不吃工具字段。
                  总线腿每个站键都要被派发过的站或它的签名副本认领（实测全库 0 笔无主读）；
                  槽分布＋越界==n；总线侧 unres==0（反解不出一笔都不许有）。
  C4 内核双通道   JSR 返回址通道笔数 == 内核入口笔数；不等即红并打印逐站分解。
  C5 发表数对账   三条发表带（帧数按 P5b89 发布值跑）的 K／L 笔数与发表数逐数相等。
  C6 名册记账     名册规模（68/14/27）稳定；每站 own＋Σcopies 计次==n；nocand／folded 只登记不判红。
  C7 措辞词汇表   cond 取值必须落在声明过的词汇里；TAIL 单独一档，不许混进 present。
  C8 覆盖表      缺省档生成 evidence/p5b90_bandmap.txt；--dump-pin 打印逐带钉值。

用法: p90_bandmap_check.py [--dir=/tmp/p90] [--raw=raw_run1.jsonl] [--dump-pin] [--out=文件]
"""
import json, os, sys, hashlib, math, collections

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.dirname(HERE)
arg = lambda k, d=None: next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--" + k + "=")), d)
DUMP_PIN = "--dump-pin" in sys.argv
NOPIN = "--nopin" in sys.argv      # 只关 C9 的比较，其余各层照跑（变异电池用）
RAWDIR = arg("dir", "/tmp/p90")
RAW = arg("raw", "raw_run1.jsonl")
OUT = arg("out", os.path.join(HERE, "p5b90_bandmap.txt"))

NBANDS = 33
FRAMES = {"tape_advL4": 11200, "tape_play_l12": 13200, "tape_2p": 11000}     # P5b89 发布帧数
WITNESS_K = {"tape_advL4": [4990, 1935], "tape_play_l12": [6808, 1454], "tape_2p": [9810, 1030]}
ROSTER = {"gate3c": 68, "e2": 14, "jsr": 27}
# ★C9 逐带钉值（K／L／JSR 笔数、读侧两条腿合计、反解不出笔数、有读数的站数、nocand／folded 条数、
#   13 条条件的 sha256 前 16 位）。首跑用 --dump-pin 打印后回填；此后任一格漂移即红。
PINS = {
 "tape_2p": {
  "JSR": 9810,
  "JSRph": 5,
  "K": 9810,
  "Kph": 1,
  "L": 1030,
  "Lph": 1,
  "cond": "68a991cdcf8e43cf",
  "folded": 6,
  "nocand": 0,
  "rdE": 36388,
  "rdG": 309167,
  "sites": 33,
  "unhook": 0,
  "unres": 0
 },
 "tape_L00": {
  "JSR": 5674,
  "JSRph": 5,
  "K": 5674,
  "Kph": 1,
  "L": 1692,
  "Lph": 1,
  "cond": "26dc0e5c949e171c",
  "folded": 6,
  "nocand": 0,
  "rdE": 33638,
  "rdG": 289224,
  "sites": 36,
  "unhook": 0,
  "unres": 0
 },
 "tape_L04": {
  "JSR": 6012,
  "JSRph": 6,
  "K": 6012,
  "Kph": 1,
  "L": 1251,
  "Lph": 1,
  "cond": "a29d51f97f175bc1",
  "folded": 6,
  "nocand": 0,
  "rdE": 30911,
  "rdG": 218967,
  "sites": 38,
  "unhook": 0,
  "unres": 0
 },
 "tape_L06": {
  "JSR": 2138,
  "JSRph": 8,
  "K": 2138,
  "Kph": 1,
  "L": 284,
  "Lph": 1,
  "cond": "631ace9c3b5e2606",
  "folded": 6,
  "nocand": 0,
  "rdE": 26334,
  "rdG": 132071,
  "sites": 39,
  "unhook": 0,
  "unres": 0
 },
 "tape_L08": {
  "JSR": 3864,
  "JSRph": 7,
  "K": 3864,
  "Kph": 1,
  "L": 779,
  "Lph": 1,
  "cond": "30f538d3bce675d1",
  "folded": 6,
  "nocand": 0,
  "rdE": 33002,
  "rdG": 229468,
  "sites": 38,
  "unhook": 0,
  "unres": 0
 },
 "tape_advL2": {
  "JSR": 3853,
  "JSRph": 5,
  "K": 3853,
  "Kph": 1,
  "L": 1109,
  "Lph": 1,
  "cond": "d11d19df487da7ba",
  "folded": 6,
  "nocand": 0,
  "rdE": 36295,
  "rdG": 271970,
  "sites": 35,
  "unhook": 0,
  "unres": 0
 },
 "tape_advL3": {
  "JSR": 5512,
  "JSRph": 5,
  "K": 5512,
  "Kph": 1,
  "L": 1226,
  "Lph": 1,
  "cond": "a5968e70108c0edd",
  "folded": 6,
  "nocand": 0,
  "rdE": 36183,
  "rdG": 286452,
  "sites": 34,
  "unhook": 0,
  "unres": 0
 },
 "tape_advL4": {
  "JSR": 4990,
  "JSRph": 6,
  "K": 4990,
  "Kph": 1,
  "L": 1935,
  "Lph": 1,
  "cond": "44b69acf3e09264d",
  "folded": 6,
  "nocand": 0,
  "rdE": 32431,
  "rdG": 204155,
  "sites": 46,
  "unhook": 0,
  "unres": 0
 },
 "tape_advance_p1": {
  "JSR": 3800,
  "JSRph": 7,
  "K": 3800,
  "Kph": 1,
  "L": 192,
  "Lph": 2,
  "cond": "d72c709d60028413",
  "folded": 6,
  "nocand": 0,
  "rdE": 29362,
  "rdG": 156823,
  "sites": 39,
  "unhook": 0,
  "unres": 0
 },
 "tape_bot10": {
  "JSR": 8024,
  "JSRph": 5,
  "K": 8024,
  "Kph": 1,
  "L": 2137,
  "Lph": 1,
  "cond": "dd267766e4a73d1e",
  "folded": 6,
  "nocand": 0,
  "rdE": 35595,
  "rdG": 335229,
  "sites": 35,
  "unhook": 0,
  "unres": 0
 },
 "tape_bot6": {
  "JSR": 7800,
  "JSRph": 5,
  "K": 7800,
  "Kph": 1,
  "L": 2210,
  "Lph": 1,
  "cond": "2023b469efd757b9",
  "folded": 6,
  "nocand": 0,
  "rdE": 36205,
  "rdG": 334234,
  "sites": 39,
  "unhook": 0,
  "unres": 0
 },
 "tape_bot8_smoke": {
  "JSR": 6780,
  "JSRph": 6,
  "K": 6780,
  "Kph": 1,
  "L": 1804,
  "Lph": 2,
  "cond": "15f9209ae7856750",
  "folded": 6,
  "nocand": 0,
  "rdE": 36733,
  "rdG": 328496,
  "sites": 34,
  "unhook": 0,
  "unres": 0
 },
 "tape_bot9": {
  "JSR": 7692,
  "JSRph": 6,
  "K": 7692,
  "Kph": 1,
  "L": 2411,
  "Lph": 1,
  "cond": "5d055bf36ae9453b",
  "folded": 6,
  "nocand": 0,
  "rdE": 35563,
  "rdG": 333226,
  "sites": 36,
  "unhook": 0,
  "unres": 0
 },
 "tape_bot_l5": {
  "JSR": 12339,
  "JSRph": 4,
  "K": 12339,
  "Kph": 1,
  "L": 2774,
  "Lph": 1,
  "cond": "f15ea852a84d77fe",
  "folded": 6,
  "nocand": 0,
  "rdE": 35761,
  "rdG": 341545,
  "sites": 31,
  "unhook": 0,
  "unres": 0
 },
 "tape_bot_l5c": {
  "JSR": 12302,
  "JSRph": 4,
  "K": 12302,
  "Kph": 1,
  "L": 2661,
  "Lph": 1,
  "cond": "c7541272a0522aaa",
  "folded": 6,
  "nocand": 0,
  "rdE": 35761,
  "rdG": 340866,
  "sites": 31,
  "unhook": 0,
  "unres": 0
 },
 "tape_bot_l5c_short": {
  "JSR": 12302,
  "JSRph": 4,
  "K": 12302,
  "Kph": 1,
  "L": 2661,
  "Lph": 1,
  "cond": "c7541272a0522aaa",
  "folded": 6,
  "nocand": 0,
  "rdE": 35761,
  "rdG": 340866,
  "sites": 31,
  "unhook": 0,
  "unres": 0
 },
 "tape_bot_l5g": {
  "JSR": 12742,
  "JSRph": 4,
  "K": 12742,
  "Kph": 1,
  "L": 3201,
  "Lph": 1,
  "cond": "e82863f43a1eb752",
  "folded": 6,
  "nocand": 0,
  "rdE": 35613,
  "rdG": 343706,
  "sites": 31,
  "unhook": 0,
  "unres": 0
 },
 "tape_fuzz": {
  "JSR": 2038,
  "JSRph": 8,
  "K": 2038,
  "Kph": 1,
  "L": 179,
  "Lph": 2,
  "cond": "aa330704f3d86e1a",
  "folded": 6,
  "nocand": 0,
  "rdE": 8927,
  "rdG": 79950,
  "sites": 30,
  "unhook": 0,
  "unres": 0
 },
 "tape_fuzz_long": {
  "JSR": 1971,
  "JSRph": 9,
  "K": 1971,
  "Kph": 1,
  "L": 490,
  "Lph": 2,
  "cond": "280fc4ffc2d51e70",
  "folded": 6,
  "nocand": 0,
  "rdE": 26761,
  "rdG": 222186,
  "sites": 35,
  "unhook": 0,
  "unres": 0
 },
 "tape_gameover": {
  "JSR": 7011,
  "JSRph": 6,
  "K": 7011,
  "Kph": 1,
  "L": 1110,
  "Lph": 1,
  "cond": "0c4fd8c320b4d887",
  "folded": 6,
  "nocand": 0,
  "rdE": 35473,
  "rdG": 312761,
  "sites": 36,
  "unhook": 0,
  "unres": 0
 },
 "tape_long": {
  "JSR": 3786,
  "JSRph": 6,
  "K": 3786,
  "Kph": 1,
  "L": 455,
  "Lph": 1,
  "cond": "db2206354fb0b246",
  "folded": 6,
  "nocand": 0,
  "rdE": 30855,
  "rdG": 226849,
  "sites": 30,
  "unhook": 0,
  "unres": 0
 },
 "tape_menu": {
  "JSR": 6013,
  "JSRph": 5,
  "K": 6013,
  "Kph": 1,
  "L": 621,
  "Lph": 1,
  "cond": "82f46443fce32cb8",
  "folded": 6,
  "nocand": 0,
  "rdE": 35444,
  "rdG": 200969,
  "sites": 31,
  "unhook": 0,
  "unres": 0
 },
 "tape_pause": {
  "JSR": 954,
  "JSRph": 6,
  "K": 954,
  "Kph": 1,
  "L": 119,
  "Lph": 2,
  "cond": "b115490a1feaaf3c",
  "folded": 6,
  "nocand": 0,
  "rdE": 8415,
  "rdG": 49171,
  "sites": 35,
  "unhook": 0,
  "unres": 0
 },
 "tape_play1": {
  "JSR": 5445,
  "JSRph": 6,
  "K": 5445,
  "Kph": 1,
  "L": 330,
  "Lph": 2,
  "cond": "7b16917c7965a2bf",
  "folded": 6,
  "nocand": 0,
  "rdE": 29794,
  "rdG": 211512,
  "sites": 32,
  "unhook": 0,
  "unres": 0
 },
 "tape_play1_12k": {
  "JSR": 5445,
  "JSRph": 6,
  "K": 5445,
  "Kph": 1,
  "L": 330,
  "Lph": 2,
  "cond": "7b16917c7965a2bf",
  "folded": 6,
  "nocand": 0,
  "rdE": 29794,
  "rdG": 211512,
  "sites": 32,
  "unhook": 0,
  "unres": 0
 },
 "tape_play2": {
  "JSR": 8858,
  "JSRph": 5,
  "K": 8858,
  "Kph": 1,
  "L": 1850,
  "Lph": 1,
  "cond": "c08a0b934910cbe7",
  "folded": 6,
  "nocand": 0,
  "rdE": 35471,
  "rdG": 320879,
  "sites": 35,
  "unhook": 0,
  "unres": 0
 },
 "tape_play_l10": {
  "JSR": 5274,
  "JSRph": 5,
  "K": 5274,
  "Kph": 1,
  "L": 1516,
  "Lph": 1,
  "cond": "22b4df0380983f69",
  "folded": 6,
  "nocand": 0,
  "rdE": 34804,
  "rdG": 259109,
  "sites": 42,
  "unhook": 0,
  "unres": 0
 },
 "tape_play_l12": {
  "JSR": 6808,
  "JSRph": 7,
  "K": 6808,
  "Kph": 1,
  "L": 1454,
  "Lph": 1,
  "cond": "2d393b34fa991e22",
  "folded": 6,
  "nocand": 0,
  "rdE": 38598,
  "rdG": 262496,
  "sites": 44,
  "unhook": 0,
  "unres": 0
 },
 "tape_play_l4": {
  "JSR": 6892,
  "JSRph": 6,
  "K": 6892,
  "Kph": 1,
  "L": 1894,
  "Lph": 1,
  "cond": "181f688f1f74db02",
  "folded": 6,
  "nocand": 0,
  "rdE": 35596,
  "rdG": 306285,
  "sites": 38,
  "unhook": 0,
  "unres": 0
 },
 "tape_play_l6": {
  "JSR": 4679,
  "JSRph": 7,
  "K": 4679,
  "Kph": 1,
  "L": 1259,
  "Lph": 1,
  "cond": "144416154ae645f4",
  "folded": 6,
  "nocand": 0,
  "rdE": 33859,
  "rdG": 202041,
  "sites": 43,
  "unhook": 0,
  "unres": 0
 },
 "tape_play_l8": {
  "JSR": 2929,
  "JSRph": 6,
  "K": 2929,
  "Kph": 1,
  "L": 1013,
  "Lph": 1,
  "cond": "b8f1ee7fea9f7615",
  "folded": 6,
  "nocand": 0,
  "rdE": 33559,
  "rdG": 171343,
  "sites": 44,
  "unhook": 0,
  "unres": 0
 },
 "tape_poke_lvl2": {
  "JSR": 4628,
  "JSRph": 7,
  "K": 4628,
  "Kph": 1,
  "L": 232,
  "Lph": 2,
  "cond": "dbb381019305f713",
  "folded": 6,
  "nocand": 0,
  "rdE": 29263,
  "rdG": 196144,
  "sites": 40,
  "unhook": 0,
  "unres": 0
 },
 "tape_script": {
  "JSR": 0,
  "JSRph": 0,
  "K": 0,
  "Kph": 0,
  "L": 0,
  "Lph": 0,
  "cond": "36f3ad940a138cad",
  "folded": 6,
  "nocand": 0,
  "rdE": 10356,
  "rdG": 2300,
  "sites": 5,
  "unhook": 0,
  "unres": 0
 }
}
BUDGET = 12000
# 逐带标签＝规则名（带长逐带不同，标签里写数字反而假）；数字权威在 meta 行，见 C1。
RULE_LABEL = "min(带长,budget)"
RING = "ph$0805a"
CONDS = ["B5_ring_bit5", "B5_ring_bit7_clear", "L2S_loader_slot2plus", "K2S_kernel_dpos_slot2plus",
         "E2H_high_nibble", "E2H_readers_executed", "A84_anim_tag", "DSLOT_dist_write_slot1plus",
         "THL_theta_legs", "THL_slot2plus_writers", "K_slot_domain", "K_dpos_domain",
         "K_theta_domain", "JSR_vs_kernel"]
MARK = {"B5_ring_bit5": "B5", "B5_ring_bit7_clear": "B7", "L2S_loader_slot2plus": "L2S",
        "K2S_kernel_dpos_slot2plus": "K2S", "E2H_high_nibble": "E2H",
        "E2H_readers_executed": "E2R", "A84_anim_tag": "A84", "DSLOT_dist_write_slot1plus": "DSY",
        "THL_theta_legs": "THL", "THL_slot2plus_writers": "SW", "K_slot_domain": "KSD", "K_dpos_domain": "KDD",
        "K_theta_domain": "KTD", "JSR_vs_kernel": "JSR"}
fails, warns = [], []
def bad(tag, msg): fails.append("%s %s" % (tag, msg))
def obs(tag, msg): warns.append("%s %s" % (tag, msg))

srt = lambda o: ",".join("%sx%s" % (k, o[k]) for k in sorted(o))


def recompute(d):
    """从原始计数独立重算 13 条条件（不读 d["cond"]）。"""
    g = d["gate"].get(RING, {"n": 0, "bit5": {"0": 0, "1": 0}, "bit7": {"0": 0, "1": 0}})
    c = {}
    b5 = int(g["bit5"].get("1", 0))
    if b5 > 0:
        c["B5_ring_bit5"] = "present@%d" % b5
    else:
        oth = ["%s:%d" % (k, d["gate"][k]["bit5"]["1"]) for k in sorted(d["gate"])
               if int(d["gate"][k]["bit5"].get("1", 0)) > 0]
        c["B5_ring_bit5"] = ("absent_ring_other@" + ",".join(oth)) if oth else "absent"
    b7 = int(g["bit7"].get("0", 0))
    c["B5_ring_bit7_clear"] = ("present@%d" % b7) if b7 > 0 else "absent"
    sel = lambda mp, lo: sorted(k for k in mp if int(k[1:]) >= lo)
    ls = sel(d["L"]["slot"], 2)
    c["L2S_loader_slot2plus"] = ("present@" + ",".join("%sx%d" % (k, d["L"]["slot"][k]) for k in ls)) if ls else "absent"
    ks = sel(d["K"]["dpos"], 2)
    c["K2S_kernel_dpos_slot2plus"] = ("present@" + ",".join("%sx%d" % (k, d["K"]["dpos"][k]) for k in ks)) if ks else "absent"
    hi = ["%s[%s]" % (k, "".join(sorted(d["e2"][k]["hi"]))) for k in sorted(d["e2"])
          if d["e2"][k]["n"] > 0 and any(h != "h0" for h in d["e2"][k]["hi"])]
    c["E2H_high_nibble"] = ("present@" + ",".join(hi)) if hi else "absent"
    c["E2H_readers_executed"] = srt({k: d["e2"][k]["n"] for k in d["e2"] if d["e2"][k]["n"] > 0}) or "absent"
    a = d["A84"]
    tail = d["budget"] - math.floor(d["budget"] * 0.1)
    c["A84_anim_tag"] = "absent" if not a["n"] else "%s@%d(%d)" % (
        "TAIL" if d["first"].get("A84", 0) >= tail else "present", d["first"].get("A84", 0), a["n"])
    ds = sorted(k for k in d["dist"]["base"]
                if k.startswith("b$316") and k.rsplit("ix", 1)[1].isdigit()
                and 1 <= int(k.rsplit("ix", 1)[1]) <= 6)
    c["DSLOT_dist_write_slot1plus"] = ("present@" + ",".join("%sx%d" % (k, d["dist"]["base"][k]) for k in ds)) if ds else "absent"
    c["THL_theta_legs"] = srt(d["th"]["leg"]) or "absent"
    sw = d["th"].get("sw", {})
    swk = sorted(sw)
    c["THL_slot2plus_writers"] = ("present@" + ",".join(
        "%sx%d笔%d站" % (ck, sum(sw[ck].values()), len(sw[ck])) for ck in swk)) if swk else "absent"
    c["K_slot_domain"] = srt(d["K"]["slot"]) or "absent"
    c["K_dpos_domain"] = srt(d["K"]["dpos"]) or "absent"
    c["K_theta_domain"] = srt(d["K"]["th"]) or "absent"
    j, k = d["JSR"]["n"], d["K"]["n"]
    c["JSR_vs_kernel"] = "equal@%d" % k if j == k else "delta=%d(jsr %d vs K %d)" % (j - k, j, k)
    return c


def read_bands():
    rows = [json.loads(l) for l in open(os.path.join(RAWDIR, RAW), encoding="utf-8") if l.strip()]
    meta = [r for r in rows if r.get("t") == "meta"]
    errs = [r for r in rows if r.get("t") == "err"]
    bands = {r["tape"]: r for r in rows if r.get("t") == "band"}
    return meta, errs, bands


meta, errs, bands = read_bands()

# ── C1 出处与预算 ────────────────────────────────────────────────────────────
if not meta or meta[0].get("schema") != "dd2-band-map/v1":
    bad("C1", "缺 meta 行或 schema 不是 dd2-band-map/v1")
if errs:
    bad("C1", "工具自报失败带 %s" % errs[0]["errs"])
if len(bands) != NBANDS:
    bad("C1", "带数 %d != %d" % (len(bands), NBANDS))
if meta:                                     # 预算数字与带数只在 meta 行钉一次
    m0 = meta[0]
    wm = "min(带长,%d)；三条发表带按 P5b89 发布帧数" % BUDGET
    if m0.get("budgetRule") != wm:
        bad("C1", "meta budgetRule=%s 与声明规则（预算 %d）不符" % (m0.get("budgetRule"), BUDGET))
    if m0.get("bands") != NBANDS:
        bad("C1", "meta bands=%s != %d" % (m0.get("bands"), NBANDS))
    if m0.get("witness") != FRAMES:
        bad("C1", "meta witness 表 %s 与发表帧数表 %s 不符" % (m0.get("witness"), FRAMES))
for nm, d in sorted(bands.items()):
    tp = os.path.join(WS, "tapes", nm + ".json")
    if not os.path.exists(tp):
        bad("C1", "%s 带文件不在仓库" % nm); continue
    sha = hashlib.sha256(open(tp, "rb").read()).hexdigest()
    if sha != d["srcSha256"]:
        bad("C1", "%s srcSha256 与仓库带文件实算不等" % nm)
    want = FRAMES.get(nm, min(d["framesFull"], BUDGET))
    if d["budget"] != want:
        bad("C1", "%s budget %s != 规则值 %s" % (nm, d["budget"], want))
    rule = "witness" if nm in FRAMES else RULE_LABEL
    if d["budgetRule"] != rule:
        bad("C1", "%s budgetRule=%s 与帧数规则不符（应 %s）" % (nm, d["budgetRule"], rule))
    if bool(d["witness"]) != (nm in FRAMES):
        bad("C1", "%s witness 标记错" % nm)

# ── C2 条件独立复算 ──────────────────────────────────────────────────────────
nre = 0
for nm, d in sorted(bands.items()):
    rc = recompute(d)
    if sorted(rc) != sorted(CONDS):
        bad("C2", "%s 重算条件集合与名册不等：%s" % (nm, sorted(set(rc) ^ set(CONDS))))
    for k in CONDS:
        if rc.get(k) != d["cond"].get(k):
            bad("C2", "%s %s 重算=%r 工具=%r" % (nm, k, rc.get(k), d["cond"].get(k)))
        nre += 1

# ── C3 读侧互校（站点 ⇄ 总线，按签名归属组合并）──────────────────────────────
# 语义例程入口＝idiom 各域 routines[].entryPhys。本批独立现取（node 一次），不吃工具字段；
# 取不到就整批判红——没有这份名册，C3 的 shell 例外档就成了无据可凭的宽免。
N_SHELL_ENTRY = 918
def shell_entries():
    import subprocess
    src = ("const d=require('./idiom/index.js');const s=new Set();"
           "for(const x of d)for(const r of (x.routines||[]))"
           "if(r.entryPhys!==undefined)s.add(r.entryPhys);console.log(JSON.stringify([...s]));")
    try:
        r = subprocess.run(["node", "-e", src], cwd=os.path.dirname(WS),
                           capture_output=True, text=True, timeout=120)
        return set(json.loads(r.stdout)) if r.returncode == 0 else None
    except Exception:
        return None
SHELL = shell_entries()
if SHELL is None:
    bad("C3", "取不到 idiom 例程入口名册（node/idiom/index.js），shell 例外档无据可凭")
    SHELL = set()
elif len(SHELL) != N_SHELL_ENTRY:
    bad("C3", "idiom 例程入口 %d 个 != 钉定的 %d（例程表变了，C3 的例外档要重看）"
        % (len(SHELL), N_SHELL_ENTRY))
n3 = 0
for nm, d in sorted(bands.items()):
    for side, key in (("gate", "rdGate"), ("e2", "rdE2")):
        rd = d[key]
        if rd.get("unres", 0):
            bad("C3", "%s %s 总线反解不出 %d 笔 unresAt=%s" % (nm, side, rd["unres"], rd["unresAt"]))
        # 认领检查：总线腿的每一个站键，必须是这条带里**派发过的站本身或它登记的签名副本**。
        # 实测 33 条带全库 0 笔无主读；ph$12241／ph$12262 这两个"看着像零派发"的键，
        # 其实是已派发站的镜像拷贝（slot_sign_pack_a22d 同字节拷贝，靠 copies 认领）。
        # 挂不住的键＝总线读到了名册说不清来源的笔 ⇒ 红，不放进 OBS 糊过去。
        claimed = set()
        for k, o in d[side].items():
            if o["n"] > 0:
                claimed.add(k); claimed |= set(o.get("copies", []))
        for leg in ("site", "baseSite"):
            un = {k: v for k, v in rd[leg].items() if k not in claimed}
            if un:
                bad("C3", "%s %s %s 有 %d 笔读挂在无人认领的站名下（%s）"
                    % (nm, side, leg, sum(un.values()),
                       ",".join("%s×%d" % kv for kv in sorted(un.items())[:4])))
        for ip, o in sorted(d[side].items()):
            if o["n"] == 0:
                continue
            grp = [ip] + list(o.get("copies", []))
            hit = sum(rd["site"].get(x, 0) for x in grp)
            bhit = sum(rd["baseSite"].get(x, 0) for x in grp)
            oob = o.get("oob", 0)                     # ea 落数组外⇒总线窗口看不见这笔
            idx0 = o.get("idx0", 0)
            if "zp" in o:                             # zp 变址＝基址一笔＋有效址一笔
                er, nb = o["n"] - oob + idx0, o["n"] - oob - idx0
                what = "zp 变址"
            else:                                     # abs 变址／标量＝一笔读，无基址腿
                er, nb = o["n"] - oob, 0
                what = "abs 变址或标量"
            is_shell = int(ip[3:], 16) in SHELL
            if is_shell and (hit > er or bhit > nb):
                obs("C3", "%s %s %s 语义例程入口：站点腿=%d（入口次数）折算 %d+%d，"
                          "总线腿=%d+%d ⇒ 例程体内重复读 %d 笔，不折进等式"
                          % (nm, side, ip, o["n"], er, nb, hit, bhit, (hit - er) + (bhit - nb)))
                continue
            if hit != er:
                bad("C3", "%s %s %s(%s%s) rdSite 合并=%d != 折算值 %d=n−oob(%d)%s%s（组=%s；"
                           "名册外副本进 offRoster=%s）"
                    % (nm, side, ip, what, "/shell入口" if is_shell else "", hit, er, oob,
                       "+idx0" if "zp" in o else "", "/−idx0" if "zp" in o else "", ",".join(grp),
                       {x: rd["offRoster"][x] for x in grp if x in rd.get("offRoster", {})}))
            if bhit != nb:
                bad("C3", "%s %s %s(%s) baseSite 合并=%d != 折算值 %d" % (nm, side, ip, what, bhit, nb))
            if side == "gate":
                tot = sum(o["slot"].values()) + o.get("oob", 0)
            else:
                tot = sum(o["hi"].values()) + o.get("oob", 0)
            if tot != o["n"]:
                bad("C3", "%s %s %s 槽分布+越界=%d != n=%d" % (nm, side, ip, tot, o["n"]))
            if o.get("own", 0) > o["n"]:
                bad("C3", "%s %s %s own>n" % (nm, side, ip))
            n3 += 1

# ── C4 内核双通道 ────────────────────────────────────────────────────────────
for nm, d in sorted(bands.items()):
    if d["JSR"]["n"] != d["K"]["n"]:
        bad("C4", "%s jsr 返回址 %d != 内核入口 %d 逐站=%s" % (nm, d["JSR"]["n"], d["K"]["n"], d["JSR"]["site"]))
    if d["JSR"].get("unhooked"):
        obs("C6", "%s 有 %d 条 JSR 返回址没编进 compiled：%s（口径④：不许当执行 0 次）"
            % (nm, len(d["JSR"]["unhooked"]), ",".join(d["JSR"]["unhooked"][:4])))

# ── C5 发表数对账 ────────────────────────────────────────────────────────────
for nm, want in sorted(WITNESS_K.items()):
    d = bands.get(nm)
    if not d:
        bad("C5", "缺发表带 %s" % nm); continue
    got = [d["K"]["n"], d["L"]["n"]]
    if got != want:
        bad("C5", "%s K/L=%s != 发表 %s" % (nm, got, want))

# ── C6 名册记账 ──────────────────────────────────────────────────────────────
for nm, d in sorted(bands.items()):
    for k, v in ROSTER.items():
        if d["roster"][k] != v:
            bad("C6", "%s 名册 %s=%d != %d（ROM 或名册口径变了）" % (nm, k, d["roster"][k], v))
    # 站点总数＝两条读侧名册（$003C 站 + $E2 站）+ 三个专属站（ker/load/a84）。
    # JSR 通道 27 站另计（C4 用它对内核入口笔数），不在采样站点里。
    if d["roster"]["sites"] != ROSTER["gate3c"] + ROSTER["e2"] + 3:
        bad("C6", "%s 站点总数 %d != %d" % (nm, d["roster"]["sites"], ROSTER["gate3c"] + ROSTER["e2"] + 3))
    if d["roster"]["hooked"] == 0:
        bad("C6", "%s hooked=0（一个挂点都没装上，读数全部不可信）" % nm)
    if d["nocand"]:
        obs("C6", "%s 零候选址站 %d 条: %s" % (nm, len(d["nocand"]), ",".join(d["nocand"][:4])))
    if d["folded"]:
        obs("C6", "%s 签名折叠站 %d 条" % (nm, len(d["folded"])))

# ── C7 措辞词汇表 ────────────────────────────────────────────────────────────
VOCAB = {"present@", "absent", "absent_ring_other@", "TAIL@", "equal@", "delta="}
# 两类措辞各有形状，各自可证伪：
#  FLAG   事件型——取值必须落在上面六个前缀里（present/absent/TAIL/delta/…）。
#  DOMAIN 域型——absent，或「标签×笔数」串：标签非空且不含逗号、笔数为正整数、
#         标签按字符串升序且不重复（工具 strip() 排序的不变量，写反在这里炸）。
DOMAINCONDS = {"E2H_readers_executed", "THL_theta_legs", "K_slot_domain",
               "K_dpos_domain", "K_theta_domain"}
def domain_shape(v):
    if v == "absent":
        return None
    tags = []
    for it in v.split(","):
        tag, _, cnt = it.rpartition("x")
        if not tag or not cnt.isdigit() or int(cnt) <= 0:
            return "项 %r 不是 标签×正整数" % it
        tags.append(tag)
    if len(set(tags)) != len(tags):
        return "标签重复"
    if tags != sorted(tags):
        return "标签未按升序"
    return None
for nm, d in sorted(bands.items()):
    for k in CONDS:
        v = d["cond"].get(k, "")
        if k in DOMAINCONDS:
            e = domain_shape(v)
            if e:
                bad("C7", "%s %s 域型措辞不合形状：%s ⇒ %r" % (nm, k, e, v))
        elif not any(v.startswith(p) for p in VOCAB):
            bad("C7", "%s %s 取值越出词汇表: %r" % (nm, k, v))

# ── C9 逐带钉值 ──────────────────────────────────────────────────────────────
def pin_of(d):
    dig = hashlib.sha256(json.dumps(d["cond"], sort_keys=True, ensure_ascii=False).encode()).hexdigest()[:16]
    return {"K": d["K"]["n"], "L": d["L"]["n"], "JSR": d["JSR"]["n"],
            "rdG": sum(d["rdGate"]["site"].values()), "rdE": sum(d["rdE2"]["site"].values()),
            "unres": d["rdGate"]["unres"] + d["rdE2"]["unres"],
            "sites": sum(1 for o in d["gate"].values() if o["n"]) + sum(1 for o in d["e2"].values() if o["n"]),
            "Kph": len(d["K"]["ph"]), "Lph": len(d["L"]["ph"]), "JSRph": len(d["JSR"]["ph"]),
            "unhook": len(d["JSR"].get("unhooked", [])),
            "nocand": len(d["nocand"]), "folded": len(d["folded"]), "cond": dig}

if NOPIN:
    pass                                  # 电池要用：把语义层（C1..C8）与钉值层分开量
elif not PINS:
    obs("C9", "PINS 未填 ⇒ 本次只出读数，不给钉值证人（首跑用 --dump-pin 回填）")
else:
    for nm in sorted(set(list(PINS) + list(bands))):
        if nm not in bands:
            bad("C9", "钉值里有带 %s，本次读数里没有" % nm); continue
        if nm not in PINS:
            bad("C9", "带 %s 没有钉值" % nm); continue
        got, want = pin_of(bands[nm]), PINS[nm]
        for k in sorted(set(list(got) + list(want))):
            if got.get(k) != want.get(k):
                bad("C9", "%s %s 钉=%s 实=%s" % (nm, k, want.get(k), got.get(k)))

# ── C8 覆盖表 ────────────────────────────────────────────────────────────────
def mark(v):
    if v.startswith("present@"): return "P"
    if v.startswith("TAIL@"): return "T"
    if v.startswith("absent_ring_other@"): return "o"
    if v.startswith("equal@"): return "="
    if v.startswith("delta="): return "!"
    return "·"

lines = ["# P5b90 观测带地图（由 evidence/p90_bandmap_check.py 缺省档生成；工具＝tools/p90_band_map.js）",
         "# 每格：P=该带有该条证人  ·=无  o=本带条件站无样本但别的读者有  T=首现在窗口末 10%（不算已覆盖）",
         "# !=两通道不等  ==JSR 通道与内核入口相等；行末＝带属性（p=pokes f=frames2 r=resets s=softlock）",
         "",
         "band".ljust(24) + " ".join(m.rjust(3) for m in (MARK[c] for c in CONDS)) + "   K/L/JSR  src",
         "-" * 118]
for nm in sorted(bands):
    d = bands[nm]
    src = d["src"]
    tag = "".join(x for x, on in (("p", src["pokes"]), ("f", src["frames2"]),
                                  ("r", src["resets"]), ("s", src["softlockAt"] is not None)) if on) or "-"
    lines.append(nm.ljust(24) + " ".join(mark(d["cond"][c]).rjust(3) for c in CONDS)
                 + ("  %5d/%4d/%4d  %s(%d帧,预算%d)" % (d["K"]["n"], d["L"]["n"], d["JSR"]["n"],
                                                       tag, d["framesFull"], d["budget"])))
lines += ["", "# ── 槽 2..6 的 θ 单元由谁写（跨带汇总；装载站 ph$181bd 全库只服务槽 0/1）──"]
swag = collections.defaultdict(collections.Counter)
for nm in sorted(bands):
    for ck, m in (bands[nm]["th"].get("sw") or {}).items():
        for ip, n in m.items():
            swag[ck][ip] += n
for ck in sorted(swag):
    tops = ", ".join("%s×%d" % (ip, n) for ip, n in swag[ck].most_common(6))
    more = "" if len(swag[ck]) <= 6 else "（另 %d 站）" % (len(swag[ck]) - 6)
    lines.append("  %s：共 %d 笔 %d 站 ⇒ %s%s" % (ck, sum(swag[ck].values()), len(swag[ck]), tops, more))
lines += ["", "# ── 逐条件明细（只有 P／o／T／! 的带才列，值＝原始计数串）──"]
for c in CONDS:
    hits = [(nm, bands[nm]["cond"][c]) for nm in sorted(bands)
            if mark(bands[nm]["cond"][c]) not in ("·",)]
    lines += ["", "== %s  （%d/%d 条带有证人）" % (c, len(hits), len(bands))]
    if not hits:
        lines.append("   无：33 条带全部无样本 ⇒ 需要新的观测来源，不是新的带")
    for nm, v in hits:
        lines.append("   %s %s" % (nm.ljust(24), v))
open(OUT, "w", encoding="utf-8").write("\n".join(lines) + "\n")

# ── 钉值 ─────────────────────────────────────────────────────────────────────
pin = {nm: pin_of(bands[nm]) for nm in sorted(bands)}

print("[P5b90 判据] 带数=%d 条件复算=%d 站点互校=%d" % (len(bands), nre, n3))
for w in warns:
    print("  [OBS] " + w)
for f in fails:
    print("  [FAIL] " + f)
# stdout 不写覆盖表落在哪儿：那是调用方给的 --out，④ 步要拿两轮 stdout 逐字节对拍，
# 把输出路径混进可比文本就成了假红。路径由 evidence/p5b90_runs.sh 自己报。
print("[总计] FAIL=%d OBS=%d" % (len(fails), len(warns)))
if DUMP_PIN:
    print("PINS = " + json.dumps(pin, sort_keys=True, ensure_ascii=False, indent=1))
sys.exit(1 if fails else 0)
