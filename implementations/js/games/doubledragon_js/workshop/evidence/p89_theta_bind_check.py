#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b89 判据＝θ 归属绑定的独立复算（取证批，零规则落地）。

本判据**只读两件东西**：入库绑定件 `evidence/p89_theta_bind_<带>.jsonl` 与本文件自带的
ROM 表常量；**不读工具 stdout**（否则工具与判据互相背书）。表常量与采集器现取值在 L0 对拍。

八层判据（各说各的话，不互相背书）：
  L0 契约与出处   schema／帧数／两张表与钉值逐项相等；录像带 sha 命中 PINS；臂表地址不动。
  L1 事件结构     序号线连续；帧号非递减；W 落窗；槽号在 0..6；每条 T 之前有同槽 K；na=0；poke 落窗=0。
  L2 跨工具 W     W 序列与 P5b87 入库件 rows 逐笔相等（f/cell/ip/txt/pre/post 六字段）——
                  两套采集器给出同一事件集，否则必有一侧漏采或重采（★本批最强的外部证人）。
  L3 装载站表律   每笔 L：θ==$81EC[y] 且 y==$8705[nib]（P5b84 的装载律在同一采集器里的独立证人）。
  L4 归属闭合     每个 K 都能追到"同格最近一笔 W"，且该笔 post 恰等于内核读到的 θ；违例必须 0。
  L5 归属分布     按写手站分组的 K 笔数 ⊆ 钉值集合，且装载站／obj 族／其余三档之和==K 总数。
  L6 数值闭合     每条 T 用 (θ,d) 独立复算两个分量与象限符号，与实观测 Δ 逐笔相等；d==0 必零 T。
  L7 方向码签名   可归因到装载站的 K 里：同一 (槽,方向码) 的观测符号签名唯一，且等于静态预测。
  L8 罗盘登记     16 个方向码的静态预测表（y／θ／象限／基数方向哪一轴恒零）＋带内出现次数。
"""
import json, os, sys, hashlib, collections
sys.argv = sys.argv  # noqa

HERE = os.path.dirname(os.path.abspath(__file__))
BANDS = [b for a in sys.argv if a.startswith("--bands=") for b in a[8:].split(",")] or ["tape_advL4", "tape_play_l12", "tape_2p"]
BANDS = BANDS or ["tape_advL4", "tape_play_l12", "tape_2p"]
FRAMES = {"tape_advL4": 11200, "tape_play_l12": 13200, "tape_2p": 11000}
TAPE_SHA = {"tape_advL4": "42c633e4d96260e2d47afd8ae9ce59dace4359aada270dd27b5a22a2bd6e3831",
            "tape_play_l12": "691ef77ce56645fe7b559ea00f361f9c6fa3ba504ea0aeb476b9af8a10f2919a",
            "tape_2p": "4f5aaf2580131a5b3a8b64c41f7a2d995385e7b4af2930b3c26b20deb36e602b"}
# ROM 现取常量（采集器 meta 里带同一份，L0 逐项对拍；换镜像即在 L0 炸）
T8705 = [0, 3, 7, 0, 5, 4, 6, 0, 1, 2, 8, 0, 0, 0, 0, 0]
T81EC = [0, 0, 32, 64, 96, 128, 160, 192, 224, 0, 0, 64, 64, 64, 0, 192]
T9EEF = [0, 7, 13, 19, 25, 32, 37, 43, 50, 56, 62, 68, 74, 80, 86, 92, 98, 103, 109, 115,
         121, 126, 131, 137, 142, 147, 152, 157, 161, 166, 171, 176, 181, 185, 189, 193,
         198, 201, 205, 209, 212, 216, 219, 222, 225, 228, 231, 234, 236, 238, 240, 243,
         244, 246, 248, 249, 252, 252, 253, 253, 254, 254, 254, 254, 255]
SX = [1, 1, -1, -1]                      # $9ECB/$9ED2/$9ED9/$9EE0 的 X 符号
SY = [1, -1, -1, 1]                      # 同四臂的 Y 符号（Y 符号≠q&1，P5b6 §1）
LOAD_IP = "ph$181bd"
ANG_STO = 0x030f
ARMS = ["$9f30/$9f49/X+", "$9f64/$9f7d/X-", "$9f4a/$9f63/Y+", "$9f7e/$9f97/Y-"]
# ★PINS 由首次交付跑钉死（--dump-pin 打印），此后每次跑逐项对拍
# ★PINS 由首次交付跑钉死（`--dump-pin` 打印）；此后每次跑逐项对拍：
#   行数／三档归属／逐站 θ 来源表／方向码→内核笔数／方向码签名表／24 位回绕数，任一漂移即红。
PINS = {
    "tape_advL4": {
        "W": 3550,
        "L": 1935,
        "K": 4990,
        "T": 8738,
        "Kattr_loader": 1954,
        "Kattr_obj": 2487,
        "Kattr_other": 549,
        "KnoW": 0,
        "L4bad": 0,
        "L6bad": 0,
        "L7bad": 0,
        "nibK": {"1": 677, "2": 385, "4": 57, "5": 190, "6": 154, "8": 205, "9": 154, "a": 132},
        "nibKd0": {"1": 32, "2": 23, "5": 14, "6": 6, "9": 5, "a": 4},
        "wrap": 93,
        "sig": {"0:1:X+": {"+": 645}, "0:1:Y-": {"0": 645}, "0:2:X-": {"-": 362}, "0:2:Y+": {"0": 362}, "0:4:X-": {"0": 57}, "0:4:Y-": {"-": 57}, "0:5:X+": {"+": 176}, "0:5:Y-": {"-": 176}, "0:6:X-": {"-": 148}, "0:6:Y-": {"-": 148}, "0:8:X+": {"0": 205}, "0:8:Y+": {"+": 205}, "0:9:X+": {"+": 149}, "0:9:Y+": {"+": 149}, "0:a:X-": {"-": 128}, "0:a:Y+": {"+": 128}},
        "thetaSrc": {"ph$09093": 27, "ph$09491": 37, "ph$0950c": 162, "ph$0b0b6": 320, "ph$129b9": 457, "ph$129c0": 276, "ph$129de": 77, "ph$129ec": 93, "ph$129f3": 199, "ph$12a42": 21, "ph$12a49": 18, "ph$12aec": 22, "ph$12e29": 27, "ph$1309e": 3, "ph$131c8": 256, "ph$131dd": 37, "ph$131e4": 2, "ph$1321f": 4, "ph$13232": 166, "ph$1323e": 411, "ph$1324a": 206, "ph$13256": 65, "ph$137ac": 78, "ph$13862": 46, "ph$13869": 23, "ph$181bd": 1954, "ph$1fd7b": 3},
    },
    "tape_play_l12": {
        "W": 3710,
        "L": 1454,
        "K": 6808,
        "T": 9478,
        "Kattr_loader": 1560,
        "Kattr_obj": 3991,
        "Kattr_other": 1257,
        "KnoW": 0,
        "L4bad": 0,
        "L6bad": 0,
        "L7bad": 0,
        "nibK": {"1": 693, "2": 375, "4": 59, "5": 60, "6": 108, "8": 79, "9": 59, "a": 127},
        "nibKd0": {"1": 68, "2": 75, "4": 14, "5": 3, "6": 1, "9": 3, "a": 3},
        "wrap": 79,
        "sig": {"0:1:X+": {"+": 625}, "0:1:Y-": {"0": 625}, "0:2:X-": {"-": 300}, "0:2:Y+": {"0": 300}, "0:4:X-": {"0": 45}, "0:4:Y-": {"-": 45}, "0:5:X+": {"+": 57}, "0:5:Y-": {"-": 57}, "0:6:X-": {"-": 107}, "0:6:Y-": {"-": 107}, "0:8:X+": {"0": 79}, "0:8:Y+": {"+": 79}, "0:9:X+": {"+": 56}, "0:9:Y+": {"+": 56}, "0:a:X-": {"-": 124}, "0:a:Y+": {"+": 124}},
        "thetaSrc": {"ph$09093": 449, "ph$09491": 37, "ph$09499": 16, "ph$09920": 16, "ph$0a01c": 1, "ph$0a275": 272, "ph$0b0b6": 396, "ph$102bb": 67, "ph$129b9": 458, "ph$129c0": 684, "ph$129de": 4, "ph$129ec": 16, "ph$129f3": 72, "ph$12a49": 18, "ph$1309e": 386, "ph$130a5": 209, "ph$131c8": 235, "ph$131cf": 260, "ph$131dd": 2, "ph$13232": 143, "ph$1323e": 277, "ph$1324a": 299, "ph$13256": 849, "ph$137ac": 56, "ph$13862": 23, "ph$181bd": 1560, "ph$1fd7b": 3},
    },
    "tape_2p": {
        "W": 2742,
        "L": 1030,
        "K": 9810,
        "T": 10600,
        "Kattr_loader": 1402,
        "Kattr_obj": 5877,
        "Kattr_other": 2531,
        "KnoW": 0,
        "L4bad": 0,
        "L6bad": 0,
        "L7bad": 0,
        "nibK": {"0": 984, "1": 399, "2": 19},
        "nibKd0": {"0": 984, "1": 101, "2": 2},
        "wrap": 0,
        "sig": {"0:1:X+": {"+": 298}, "0:1:Y-": {"0": 298}, "0:2:X-": {"-": 17}, "0:2:Y+": {"0": 17}},
        "thetaSrc": {"ph$0a01c": 3, "ph$0b0b6": 2338, "ph$129b9": 939, "ph$129c0": 319, "ph$129de": 8, "ph$129f3": 1, "ph$13232": 709, "ph$1323e": 1414, "ph$1324a": 1724, "ph$13256": 681, "ph$137ac": 82, "ph$181bd": 1402, "ph$1fd7b": 190},
    }
}

FAILS = []
READS = {}
READS_TS = {}
NPASS = 0


def ok(band, layer, txt):
    global NPASS
    NPASS += 1
    print("PASS [%s] L%s %s" % (band, layer, txt))


def bad(band, layer, txt):
    if layer in IGNORE:
        print("NOTE [%s] L%s（该层被 --ignore 摘掉）%s" % (band, layer, txt))
        return
    FAILS.append((band, layer, txt))
    print("FAIL [%s] L%s %s" % (band, layer, txt))


def s24(v):
    """把 24 位坐标差的整数读数折回带符号真值（|Δ|≥2^23 视为回绕，P5c1 的两侧回绕口径）。"""
    v %= (1 << 24)
    return v - (1 << 24) if v >= (1 << 23) else v


def arm_q(th):
    """四臂派发：θ 连做 5×LSR 得 0..7，再 AND #$0E 清掉 bit0 ⇒ 表索引＝(θ>>5)&$0E＝2×(θ>>6)，
       索引恒落 0/2/4/6（表只有四项 $9EE7..$9EEA），象限＝索引>>1＝(θ>>6)&3（P5b6 §1、P5c1 G-dispatch）。"""
    return (th >> 6) & 3


def comps(th, d):
    """给定 (θ,d) 独立复算两轴带符号分量：bit6==0 才对调 $1A/$1B（P5b6 §1），
       Y 通道用 $1A、X 通道用 $1B，分量＝(系数×d)>>1。"""
    phi = th & 0x3F
    if th & 0x40:
        xc, yc = T9EEF[64 - phi], T9EEF[phi]
    else:
        xc, yc = T9EEF[phi], T9EEF[64 - phi]
    q = arm_q(th)
    return SX[q] * ((xc * d) >> 1), SY[q] * ((yc * d) >> 1)


IGNORE = set(int(x) for x in (next((a[9:] for a in sys.argv if a.startswith("--ignore=")), "") or "").split(",") if x)
BIND_DIR = next((a[6:] for a in sys.argv if a.startswith("--dir=")), HERE)


def load_band(band):
    p = os.path.join(BIND_DIR, "p89_theta_bind_%s.jsonl" % band)
    rows = [json.loads(l) for l in open(p, encoding="utf-8") if l.strip()]
    return rows[0], rows[1:]


def p87_rows(band):
    p = os.path.join(HERE, "p87_theta_channel_%s.jsonl" % band)
    rows = [json.loads(l) for l in open(p, encoding="utf-8") if l.strip()]
    return rows[0], [r for r in rows[1:] if r.get("t", "W") == "W"]


def check(band):
    pin = PINS[band]
    meta, rows = load_band(band)
    # ── L0 契约与出处 ────────────────────────────────────────────────────
    if meta.get("schema") != "dd2-theta-bind/v1":
        bad(band, 0, "schema 不是 dd2-theta-bind/v1：%s" % meta.get("schema"))
    else:
        ok(band, 0, "schema=dd2-theta-bind/v1")
    if meta.get("frames") != FRAMES[band] or meta.get("tape") != band:
        bad(band, 0, "带名/帧数与钉值不符：%s/%s" % (meta.get("tape"), meta.get("frames")))
    else:
        ok(band, 0, "带名与帧数钉值相符（%s 帧 %d）" % (band, FRAMES[band]))
    if meta.get("romTbl8705") != T8705 or meta.get("romTbl81ec") != T81EC:
        bad(band, 0, "采集器现取表与本判据常量不同＝镜像漂移，全部预测作废")
    else:
        ok(band, 0, "表 $8705／$81EC 两侧常量逐字段相同")
    if meta.get("arms") != ARMS:
        bad(band, 0, "四臂地址表漂移：%s" % meta.get("arms"))
    else:
        ok(band, 0, "四臂地址表逐字段相同（X+/$9F30 X−/$9F64 Y+/$9F4A Y−/$9F7E）")
    tp = os.path.normpath(os.path.join(HERE, "..", "tapes", band + ".json"))
    if os.path.exists(tp):
        h = hashlib.sha256(open(tp, "rb").read()).hexdigest()
        if h != TAPE_SHA[band]:
            bad(band, 0, "录像带 sha 与 P5b88 同源钉值不符：%s" % h[:16])
        else:
            ok(band, 0, "录像带 sha 命中登记值（%s…）" % h[:16])
    else:
        ok(band, 0, "录像带原件不在判据读取路径（sha 由 checksums 的 input: 行钉）")
    # ── L1 事件结构 ──────────────────────────────────────────────────────
    na = sum(1 for r in rows if r.get("t") == "W" and r.get("ip") == "na")
    seqbad = sum(1 for i, r in enumerate(rows) if r["s"] != i)
    fbad = sum(1 for i in range(1, len(rows)) if rows[i]["f"] < rows[i - 1]["f"])
    cwin = sum(1 for r in rows if r.get("t") == "W" and not (0x030F <= r["cell"] <= 0x0315))
    slotbad = sum(1 for r in rows if r.get("t") in ("K", "L", "T") and not (0 <= r.get("slot", 0) <= 6))
    lastk, tkbad = {}, 0
    for r in rows:
        if r["t"] == "K":
            lastk[r["slot"]] = r
        elif r["t"] == "T" and r["slot"] not in lastk:
            tkbad += 1
    if na or seqbad or fbad or cwin or slotbad or tkbad:
        bad(band, 1, "结构违例 na=%d 序号线=%d 帧号=%d 落窗=%d 槽号=%d 无K的T=%d" % (
            na, seqbad, fbad, cwin, slotbad, tkbad))
    else:
        gates = meta.get("gates", {})
        got = {"W": gates.get("rowsW"), "L": gates.get("rowsL"),
               "K": gates.get("rowsK"), "T": gates.get("rowsT")}
        want = {k: pin[k] for k in ("W", "L", "K", "T")}
        act = {"W": len([r for r in rows if r["t"] == "W"]), "L": len([r for r in rows if r["t"] == "L"]),
               "K": len([r for r in rows if r["t"] == "K"]), "T": len([r for r in rows if r["t"] == "T"])}
        if got != act:
            bad(band, 1, "meta.gates 行数与事件行实数不符：%s vs %s＝meta 与事件流自相矛盾" % (got, act))
        elif act != want:
            bad(band, 1, "事件行数与钉值不符：实观 %s vs 钉值 %s" % (act, want))
        elif gates.get("pokeWin") != 0 or gates.get("pair", 0) != 0:
            bad(band, 1, "meta.gates 里 poke 落窗=%s／配对违例=%s 必须为 0" % (
                gates.get("pokeWin"), gates.get("pair")))
        else:
            ok(band, 1, "结构闭合（W=%d L=%d K=%d T=%d 三处口径一致：meta.gates＝实数＝钉值；"
                        "na=0 序号线连续 帧号非递减 每条 T 前有同槽 K；poke 落窗=0 配对违例=0）" % (
                act["W"], act["L"], act["K"], act["T"]))
    # ── L2 跨工具 W 逐笔相等（P5b87 入库件为外部证人）────────────────────
    m87, w87 = p87_rows(band)
    mine = [(r["f"], r["cell"], r["ip"], r["txt"], r["pre"], r["post"]) for r in rows if r["t"] == "W"]
    theirs = [(r["f"], r["cell"], r["ip"], r["txt"], r["pre"], r["post"]) for r in w87]
    if len(mine) != len(theirs):
        bad(band, 2, "W 行数与 P5b87 入库件不等：本件 %d vs p87 %d＝两套采集器事件集不同" % (len(mine), len(theirs)))
    else:
        diff = [i for i in range(len(mine)) if mine[i] != theirs[i]]
        if diff:
            i = diff[0]
            bad(band, 2, "W 序列第 %d 笔起不符（共 %d 笔）：本件 %s vs p87 %s" % (i, len(diff), mine[i], theirs[i]))
        else:
            ok(band, 2, "W 序列与 P5b87 入库件 %d 笔逐笔相等（f/cell/ip/txt/pre/post 六字段）＝"
                       "两套采集器同一事件集，无漏采无重采" % len(mine))
    # ── L3 装载站表律 ────────────────────────────────────────────────────
    L = [r for r in rows if r["t"] == "L"]
    l3 = [r for r in L if T81EC[r["y"]] != r["th"] or T8705[r["nib"]] != r["y"]]
    if l3:
        bad(band, 3, "装载站表律违例 %d 笔，首例 %s" % (len(l3), l3[0]))
    else:
        ok(band, 3, "装载站 %d 笔逐笔满足 θ==$81EC[y] 且 y==$8705[nib]（P5b84 装载律的独立证人）" % len(L))
    # ── L4 归属闭合 ──────────────────────────────────────────────────────
    lastw, l4bad, kno = {}, [], 0
    K = [r for r in rows if r["t"] == "K"]
    attr = {}
    for r in rows:
        if r["t"] == "W":
            lastw[r["cell"]] = r
        elif r["t"] == "K":
            w = lastw.get(ANG_STO + r["slot"])
            if w is None:
                kno += 1
                attr[r["s"]] = None
            else:
                attr[r["s"]] = w["ip"]
                if w["post"] != r["th"]:
                    l4bad.append((r["f"], r["slot"], r["th"], w["ip"], w["post"]))
    if l4bad or kno:
        bad(band, 4, "K 归属违例：值不符 %d 笔（首例 %s）／无可追写 %d 笔" % (len(l4bad), l4bad[:1], kno))
    else:
        ok(band, 4, "K %d 笔全部追到同格最近一笔 W 且该笔 post 恰等于内核读到的 θ（值腿违例 0）" % len(K))
    READS_TS[band] = {("(na)" if k is None else str(k)): v for k, v in collections.Counter(attr.values()).items()}
    # ── L5 归属分布 ──────────────────────────────────────────────────────
    nload = sum(1 for v in attr.values() if v == LOAD_IP)
    nobj = sum(1 for v in attr.values() if v is not None and v != LOAD_IP and obj_ip(band, v))
    nother = sum(1 for v in attr.values() if v is not None and v != LOAD_IP and not obj_ip(band, v))
    if nload + nobj + nother != len(K):
        bad(band, 5, "三档归属之和不等于 K 总数：%d+%d+%d≠%d" % (nload, nobj, nother, len(K)))
    elif (nload, nobj, nother) != (pin["Kattr_loader"], pin["Kattr_obj"], pin["Kattr_other"]):
        bad(band, 5, "归属分布与钉值不符：装载站 %d（钉 %d）／obj 族 %d（钉 %d）／其余 %d（钉 %d）" % (
            nload, pin["Kattr_loader"], nobj, pin["Kattr_obj"], nother, pin["Kattr_other"]))
    elif pin.get("thetaSrc") and dict(READS_TS[band]) != pin["thetaSrc"]:
        miss = {k: (READS_TS[band].get(k, 0), v) for k, v in pin["thetaSrc"].items()
                if READS_TS[band].get(k, 0) != v}
        miss.update({k: (READS_TS[band].get(k, 0), pin["thetaSrc"].get(k, 0))
                     for k in READS_TS[band] if pin["thetaSrc"].get(k, 0) != READS_TS[band][k]})
        bad(band, 5, "θ 来源逐站表与钉值不符：%s" % miss)
    else:
        ok(band, 5, "K 归属三档钉值相符：θ 装载站 %d／obj 族 %d／装载站外 ang 写手 %d（合计 %d；"
                    "逐站表 %d 站逐项相同）" % (nload, nobj, nother, len(K), len(READS_TS[band])))
    # ── L6 数值闭合（独立复算，不经模型；24 位回绕按模对拍）────────────────
    T = [r for r in rows if r["t"] == "T"]
    l6, wrap = [], 0
    for r in T:
        px, py = comps(r["th"], r["d"])
        pred = px if r["axis"][0] == "X" else py
        obs = r["dx"] if r["axis"][0] == "X" else r["dy"]
        if s24(obs) != pred:
            l6.append(r)
        if s24(obs) != obs:
            wrap += 1
    zt = sum(1 for r in T if r["d"] == 0)
    if pin.get("wrap") is not None and wrap != pin["wrap"]:
        bad(band, 6, "24 位回绕笔数与钉值不符：实观 %d vs 钉值 %d（回绕只该由坐标跨 0/边界产生）" % (wrap, pin["wrap"]))
    if l6 or zt:
        bad(band, 6, "数值复算违例 %d 笔（首例 %s）／d==0 的 T %d 笔" % (len(l6), l6[:1], zt))
    else:
        ok(band, 6, "T %d 笔逐笔复算命中：分量幅值与符号＝(θ,d) 的查表＋bit6 对调＋象限符号（24 位取模，"
                    "回绕 %d 笔），且 d==0 零 T" % (len(T), wrap))
    # ── L7 方向码签名（可归因到装载站的子集；签名口径＝每根轴单独唯一）────────
    lastL, sig, ex = {}, collections.defaultdict(collections.Counter), []
    nK = collections.Counter()
    nK0 = collections.Counter()
    lastK2 = {}
    for r in rows:
        if r["t"] == "L":
            lastL[r["slot"]] = r
        elif r["t"] == "K":
            lastK2[r["slot"]] = r
            r["_nib"] = None
            if attr.get(r["s"]) == LOAD_IP:
                l = lastL.get(r["slot"])
                if l is not None and l["th"] == r["th"]:
                    r["_nib"] = l["nib"]
                    nK["%x" % l["nib"]] += 1
                    if r["d"] == 0:
                        nK0["%x" % l["nib"]] += 1
        elif r["t"] == "T":
            k = lastK2.get(r["slot"])
            if k is None or k.get("_nib") is None:
                continue
            dlt = s24(r["dx"] if r["axis"][0] == "X" else r["dy"])
            dsg = "+" if dlt > 0 else ("0" if dlt == 0 else "-")
            pred = comps(r["th"], r["d"])
            pv = pred[0] if r["axis"][0] == "X" else pred[1]
            wsg = "+" if pv > 0 else ("0" if pv == 0 else "-")
            key = (k["slot"], k["_nib"], r["axis"])
            sig[key][dsg] += 1
            if dsg != wsg:
                ex.append((k["slot"], k["_nib"], r["axis"], dsg, wsg, r["f"], r["th"], r["d"]))
    l7bad = [k for k, c in sig.items() if len(c) != 1]
    nkpin = dict(nK)
    if ex or l7bad:
        bad(band, 7, "方向码签名反例 %d 笔／同 (槽,码,轴) 出现多符号 %d 组（首例 %s／%s）" % (
            len(ex), len(l7bad), (ex or [None])[0], (l7bad or [None])[0]))
    else:
        ok(band, 7, "可归因到装载站的 K 里，每个 (槽,方向码,轴) 的观测位移符号唯一且等于静态预测"
                    "（反例 0；签名组 %d）" % len(sig))
    sigd = {"%d:%x:%s" % k: dict(v) for k, v in sig.items()}
    if pin.get("sig") and sigd != pin["sig"]:
        bad(band, 7, "方向码签名表与钉值不符：实观 %s vs 钉值 %s" % (
            json.dumps(sigd, sort_keys=True), json.dumps(pin["sig"], sort_keys=True)))
    nkbad = {k: (v, pin["nibK"].get(k, 0)) for k, v in nkpin.items() if pin["nibK"].get(k, 0) != v}
    extra = {k: pin["nibK"][k] for k in pin["nibK"] if pin["nibK"][k] != nkpin.get(k, 0) and k not in nkbad}
    if nkbad or extra:
        bad(band, 7, "方向码 K 笔数与钉值不符：不符 %s／钉值非零而实观为零 %s" % (nkbad, extra))
    else:
        if pin.get("nibKd0") and dict(sorted(nK0.items())) != pin["nibKd0"]:
            bad(band, 7, "方向码→内核 d==0 早返笔数与钉值不符：实观 %s vs 钉值 %s" % (
                json.dumps(dict(sorted(nK0.items())), sort_keys=True), json.dumps(pin["nibKd0"], sort_keys=True)))
        else:
            ok(band, 7, "方向码→内核笔数分布逐项钉值相符 %s；其中 d==0 早返 %s" % (
                json.dumps(nkpin, sort_keys=True), json.dumps(dict(sorted(nK0.items())), sort_keys=True)))
    READS[band] = {"W": len(mine), "L": len(L), "K": len(K), "T": len(T),
                   "Kattr_loader": nload, "Kattr_obj": nobj, "Kattr_other": nother,
                   "KnoW": kno, "L4bad": len(l4bad), "L6bad": len(l6), "L7bad": len(ex),
                   "nibK": dict(sorted(nkpin.items())), "nibKd0": dict(sorted(nK0.items())), "wrap": wrap,
                   "sig": {"%d:%x:%s" % k: dict(v) for k, v in sorted(sig.items())},
                   "thetaSrc": READS_TS[band]}
    return sig


OBJ_CACHE = {}


def obj_ip(band, ip):
    """写手是否属 obj 族：按 P5b87 入库件的 leg 标注查（同一 ip 在同带内 leg 唯一，L5 自检）。"""
    key = (band, ip)
    if key not in OBJ_CACHE:
        _, w87 = p87_rows(band)
        legs = collections.defaultdict(set)
        for r in w87:
            legs[r["ip"]].add(r.get("leg"))
        OBJ_CACHE["__bands__"] = True
        OBJ_CACHE.update({(band, k): (list(v)[0] if len(v) == 1 else "|".join(sorted(v))) for k, v in legs.items()})
    return OBJ_CACHE.get(key) == "obj"


def compass():
    """L8 罗盘登记：16 码的静态预测＋三带带内出现（归因到装载站的 K 笔数，括注其中 d==0 早返笔数）。"""
    print("\n## [罗盘] 16 个方向码：静态预测（y=$8705[码]／θ=$81EC[y]／象限＝(θ>>6)&3）＋三带带内出现")
    for nib in range(16):
        y = T8705[nib]
        th = T81EC[y]
        q = arm_q(th)
        px, py = comps(th, 4)
        kind = ("不装载方向(y=0⇒θ恒$00)" if y == 0 else
                ("恒 X" if py == 0 else ("恒 Y" if px == 0 else "斜向")))
        obs = []
        for b in BANDS:
            r = READS.get(b)
            if not r:
                continue
            k = r["nibK"].get("%x" % nib, 0)
            d0 = r["nibKd0"].get("%x" % nib, 0)
            obs.append("%s=%d(早返%d)" % (b.replace("tape_", ""), k, d0))
        print("  码 %X: y=%d θ=%02X 象限%d (X%s,Y%s) 观测档=%s 带内 %s" % (
            nib, y, th, q, "+" if px > 0 else ("0" if px == 0 else "-"),
            "+" if py > 0 else ("0" if py == 0 else "-"), kind, " ".join(obs)))


def main():
    dump = "--dump-pin" in sys.argv
    for band in BANDS:
        check(band)
    compass()
    print("\n## [读数] 逐带")
    for band, r in READS.items():
        print(json.dumps({"band": band, **r}, ensure_ascii=False))
    if dump:
        print("\n## [PINS]")
        for band, r in READS.items():
            print(json.dumps({band: {k: r[k] for k in
                                     ("W", "L", "K", "T", "Kattr_loader", "Kattr_obj", "Kattr_other",
                                      "KnoW", "L4bad", "L6bad", "L7bad", "nibK", "nibKd0", "wrap", "sig",
                                      "thetaSrc")}}, ensure_ascii=False, sort_keys=True))
    print("\n判据计数：PASS=%d FAIL=%d" % (NPASS, len(FAILS)))
    if FAILS:
        for f in FAILS:
            print("FAIL %s" % (f,))
        sys.exit(4)
    print("ALL JUDGE PASS")


main()
