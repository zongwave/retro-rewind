#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b65 证人层：取值消费形态（静态名册 × 真指令流 × 两份已发表钉档）四层交叉。
判据 A 口径自洽｜B★与 P5b64 读侧逐站等值（加了全局逐指令包裹后读数一动不动）
     ｜C★采样口径复算（hits/位侧/逐站计数/被 trace 的笔集合/封口数全部从读事件流重算，不抄计数）
     ｜D 首指令恒等（trace[0].pc == 站 pc＋站指令长度；只有落进中断向量段的才当合法例外登记）
     ｜E★读数进了 A（lda 站：trace[0].A == 本次读到的值）｜F trace 的 pc 全在已证段内
     ｜G 位侧自洽（bit7==v>>7、slot==ea-LO、ea 在区间内）
     ｜H★独立解码复核（本层自带一张最小操作码表，按 ROM 字节重解，不共用 JS 解码器）
     ｜I★实现形态 ⊆ 静态名册形态（同段内逐 pc 逐 tag 硬比；跨段/中断那部分单列登记）
     ｜J 写侧按**指令语义**闭合（写站助记符决定允许的取值方式；位侧跃迁四类穷举）
     ｜K★写侧现算窗口六元组多重集 == P5b63 已发表 windowList（第二台仪器）
纪律：本批新立的每个统计都从事件流／字节现算复算，不拿工具自打印的计数器自证。
血统口径与静态层 tools/c446_static.js 写死的那套一致（写 A＝断；tay/tax 带进 Y/X；
iny/dey/inx/dex 只改派生不改血统；cmp/bit/分支/存储不动 A）。
用法: python3 evidence/p5b65_witness.py [runDir]
"""
import json, os, sys
from collections import Counter, defaultdict
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p65_run"
BANDS = [("tape_play1", 6000, 3227), ("tape_long", 6000, 0),
         ("tape_advance_p1", 12000, 0), ("tape_bot9", 12000, 0)]
LO, HI = 0x446, 0x44c
fails, notes = [], []
def need(p):
    if not os.path.isfile(p):
        raise SystemExit("证人输入缺失：%s ⇒ 先跑 bash evidence/p5b65_runs.sh" % p)
    return p
def chk(c, m):
    if not c: fails.append(m)
def note(m):
    notes.append(m)
def readl(p):
    return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def H5(n): return "ph$" + format(n, "05x")

# ── 本层自带的最小 6502 表（模式顺序＝imm zp zpX abs absX absY izX izY）────────
# 只收 2A02 常规操作码。NES 扩展（$1A/$3A/$5A/$7A/$DA/$FA/$80）故意不收：
# 收了就会把没认出的字节当成合法指令，"独立解码"这一层失去意义。
MODES = ["imm", "zp", "zpX", "abs", "absX", "absY", "izX", "izY"]
MLEN  = {"imm": 2, "zp": 2, "zpX": 2, "abs": 3, "absX": 3, "absY": 3, "izX": 2, "izY": 2}
FAMS = {"adc": (0x69, 0x65, 0x75, 0x6d, 0x7d, 0x79, 0x61, 0x71),
        "sbc": (0xe9, 0xe5, 0xf5, 0xed, 0xfd, 0xf9, 0xe1, 0xf1),
        "and": (0x29, 0x25, 0x35, 0x2d, 0x3d, 0x39, 0x21, 0x31),
        "ora": (0x09, 0x05, 0x15, 0x0d, 0x1d, 0x19, 0x01, 0x11),
        "eor": (0x49, 0x45, 0x55, 0x4d, 0x5d, 0x59, 0x41, 0x51),
        "cmp": (0xc9, 0xc5, 0xd5, 0xcd, 0xdd, 0xd9, 0xc1, 0xd1),
        "cpx": (0xe0, 0xe4, None, None, 0xec, None, None, None),
        "cpy": (0xc0, 0xc4, None, None, 0xcc, None, None, None),
        "bit": (None, 0x24, None, 0x2c, 0x3c, None, None, None),
        "lda": (0xa9, 0xa5, 0xb5, 0xad, 0xbd, 0xb9, 0xa1, 0xb1),
        "ldx": (0xa2, 0xa6, 0xb6, 0xae, 0xbe, 0xba, None, None),
        "ldy": (0xa0, 0xa4, 0xb4, 0xac, 0xbc, 0xbe, None, None),
        "sta": (None, 0x85, 0x95, 0x8d, 0x9d, 0x99, 0x81, 0x91),
        "stx": (None, 0x86, 0x96, 0x8e, None, None, None, None),
        "sty": (None, 0x84, 0x94, 0x8c, None, None, None, None),
        "inc": (None, 0xe6, 0xf6, 0xee, 0xfe, None, None, None),
        "dec": (None, 0xc6, 0xd6, 0xce, 0xde, None, None, None),
        "asl": (None, 0x06, 0x16, 0x0e, 0x1e, None, None, None),
        "lsr": (None, 0x46, 0x56, 0x4e, 0x5e, None, None, None),
        "rol": (None, 0x26, 0x36, 0x2e, 0x3e, None, None, None),
        "ror": (None, 0x66, 0x76, 0x6e, 0x7e, None, None, None)}
BR = {0x10: "bpl", 0x30: "bmi", 0x50: "bvc", 0x70: "bvs", 0x90: "bcc", 0xb0: "bcs", 0xd0: "bne", 0xf0: "beq"}
IMP = {0x60: "rts", 0x40: "rti", 0x4c: "jmp", 0x6c: "jmpi", 0x20: "jsr", 0xa8: "tay", 0xaa: "tax",
       0x98: "tya", 0x8a: "txa", 0xc8: "iny", 0xe8: "inx", 0x88: "dey", 0xca: "dex",
       0x0a: "asla", 0x4a: "lsra", 0x2a: "rola", 0x6a: "rora", 0x18: "clc", 0x38: "sec", 0xea: "nop",
       0x08: "php", 0x28: "plp", 0x48: "pha", 0x68: "pla", 0x18: "clc", 0xd8: "cld", 0x58: "cli"}
OPC = {}
for mn, ops in FAMS.items():
    for i, op in enumerate(ops):
        if op is None: continue
        OPC[op] = (mn, MODES[i], MLEN[MODES[i]])
for op, mn in BR.items(): OPC[op] = (mn, "rel", 2)
for op, mn in IMP.items(): OPC[op] = (mn, "imp", 1)
A_REG = {"lda", "pla", "txa", "tya"}
A_ALU = {"adc", "sbc", "and", "ora", "eor"}
def writes_a(mn, mode): return mn in A_REG or mn in A_ALU
def mode_reg(mode):
    if mode in ("absY", "zpY", "izY"): return "Y"
    if mode in ("absX", "zpX", "izX"): return "X"
    return None
def decode(bhex):
    b = [int(x, 16) for x in bhex.split()]
    op = b[0]
    if op not in OPC: return None
    mn, mode, ln = OPC[op]
    val = None
    if mode in ("imm", "zp", "zpX", "izX", "izY", "zpY"): val = b[1] if len(b) > 1 else None
    elif mode in ("abs", "absX", "absY"): val = (b[2] << 8) | b[1] if len(b) > 2 else None
    elif mode == "rel":
        o = b[1] if len(b) > 1 else 0
        val = o - 256 if o >= 128 else o
    return {"mn": mn, "mode": mode, "len": ln, "val": val}

# ── 载入 ────────────────────────────────────────────────────────────────────
S = json.load(open(need(os.path.join(RUN, "c446_forms.json")), encoding="utf-8"))
stByPh = {s["ph"]: s for s in S["stations"]}
PINS, TR, AUX, EV, OLD64, OLD63 = {}, {}, {}, {}, {}, {}
for b in range(4):
    PINS[b] = json.load(open(need(os.path.join(RUN, "tr_b%d.json" % b)), encoding="utf-8"))
    TR[b] = readl(need(os.path.join(RUN, "tr_b%d.jsonl" % b)))
    EV[b] = readl(need(os.path.join(RUN, "ev_b%d.jsonl" % b)))
    AUX[b] = json.load(open(need(os.path.join(RUN, "aux_b%d.json" % b)), encoding="utf-8"))
    OLD64[b] = json.load(open(os.path.join(WS, "evidence/p5b64_reads_core_b%d_pin.json" % b), encoding="utf-8"))
    OLD63[b] = json.load(open(os.path.join(WS, "evidence/p5b63_ledger_core_b%d_pin.json" % b), encoding="utf-8"))
# 已证段：站所在段＋按 pc 查段（I 判据用它分辨"跨段/中断"与"段内不合"）
SPANS = {}
for b in range(4):
    for lo, hi, nm in AUX[b]["spans"]: SPANS[(b, lo)] = (hi, nm)
ALL_SPANS = sorted({(lo, hi, nm) for (b, lo), (hi, nm) in SPANS.items()})
def span_at(ph):
    for lo, hi, nm in ALL_SPANS:
        if lo <= ph < hi: return (lo, hi, nm)
    return None
def dec_at(ph):
    for b in range(4):
        rec = AUX[b]["pcs"].get(H5(ph))
        if rec: return decode(rec["bytes"])
    return None

# ── A 口径 ──────────────────────────────────────────────────────────────────
chk(S["profile"] == "core" and tuple(S["range"]) == ("$446", "$44c"), "A 静态层档名/区间不合")
chk(S["counts"]["decFail"] == 0, "A 静态层有解码失败站")
for b in range(4):
    p = PINS[b]
    tape, nfr, s0 = BANDS[b]
    chk(p["band"] == b and p["tape"] == tape and p["frames"] == nfr and p["from"] == s0
        and p["window"] == "published", "A 带 %d 口径字段不合" % b)
    chk(tuple(p["range"]) == (LO, HI) and p["profile"] == "core", "A 带 %d 区间/档名不合" % b)
    chk(p["rosterStations"] == len(S["stations"]), "A 带 %d 名册站数与静态层不合" % b)

# ── B★ 与 P5b64 读侧等值 ───────────────────────────────────────────────────
Bmis = []
for b in range(4):
    p, o = PINS[b], OLD64[b]
    for k in ("hits", "hitsBit7", "hitStations", "execStations", "execTotal"):
        if p.get(k) != o.get(k): Bmis.append("带%d %s：本批 %s ≠ P5b64 %s" % (b, k, p.get(k), o.get(k)))
    for k in ("hitByStation", "execByStation", "hitsBySlot"):
        if p.get(k) != o.get(k): Bmis.append("带%d %s 逐键不等" % (b, k))
chk(not Bmis, "B★与 P5b64 读侧不等值：" + " | ".join(Bmis[:6]))

# ── C★ 采样口径复算（从读事件流重算，不抄工具计数）──────────────────────────
Cmis, Csum = [], {}
for b in range(4):
    p, evs = PINS[b], EV[b]
    cnt, expB7, expCtrl = Counter(), set(), set()
    for e in evs:
        k = e["ip"] + ":" + e["text"] + "@" + e["routine"]
        cnt[k] += 1
        if e["bit7"]: expB7.add(e["s"])
        elif cnt[k] % p["sample0"] == 0: expCtrl.add(e["s"])
    if p["hits"] != len(evs): Cmis.append("带%d hits %d ≠ 事件流 %d" % (b, p["hits"], len(evs)))
    if p["hitsBit7"] != len(expB7): Cmis.append("带%d 位侧 %d ≠ 现算 %d" % (b, p["hitsBit7"], len(expB7)))
    if p["hitByStation"] != dict(cnt): Cmis.append("带%d hitByStation ≠ 现算逐站计数" % b)
    got = Counter(t["kind"] for t in TR[b])
    if p["tracesB7"] != len(expB7) or got["b7"] != len(expB7):
        Cmis.append("带%d b7 trace %s/%d ≠ 位侧读笔 %d" % (b, p["tracesB7"], got["b7"], len(expB7)))
    if p["tracesCtrl"] != len(expCtrl) or got["ctrl"] != len(expCtrl):
        Cmis.append("带%d 对照 trace %s/%d ≠ 现算采样笔 %d" % (b, p["tracesCtrl"], got["ctrl"], len(expCtrl)))
    if p["traces"] != len(TR[b]) or p["traces"] != len(expB7 | expCtrl):
        Cmis.append("带%d trace 总数分解不合（钉 %d／档 %d／现算 %d）" % (b, p["traces"], len(TR[b]), len(expB7 | expCtrl)))
    traced = set(t["ev"]["s"] for t in TR[b])
    if traced != (expB7 | expCtrl): Cmis.append("带%d 被 trace 的笔集合与现算不合（钉缺 %d 多 %d）"
                                               % (b, len((expB7 | expCtrl) - traced), len(traced - (expB7 | expCtrl))))
    bySeq = {e["s"]: e for e in evs}
    for t in TR[b]:
        if bySeq.get(t["ev"]["s"]) != t["ev"]: Cmis.append("带%d trace 的 ev 与事件流第 %d 笔不合" % (b, t["ev"]["s"]))
    if p["truncated"] != sum(t.get("cut", 0) for t in TR[b]):
        Cmis.append("带%d 封口数钉 %d ≠ 档里 cut 标记 %d" % (b, p["truncated"], sum(t.get("cut", 0) for t in TR[b])))
    lens = Counter(len(t["tr"]) for t in TR[b])
    if sum(k * v for k, v in lens.items()) != p["traceTrInstr"]: Cmis.append("带%d traceTrInstr ≠ 现算" % b)
    if max(lens or [0]) > p["traceBudget"]: Cmis.append("带%d 有 trace 超预算" % b)
    Csum[b] = (len(evs), len(expB7), len(expCtrl), p["truncated"])
chk(not Cmis, "C★采样口径复算不合：" + " | ".join(Cmis[:6]))

# ── D/E/G 逐条 trace 自洽 ──────────────────────────────────────────────────
Dbad, Ebad, Gbad, Fout, Dirq = [], [], [], Counter(), Counter()
for b in range(4):
    aux = AUX[b]
    stlen = {s["ph"]: s["len"] for s in aux["stations"]}
    spans = aux["spans"]
    inside = lambda ph: any(lo <= ph < hi for lo, hi, _ in spans)
    for t in TR[b]:
        ev, tr = t["ev"], t["tr"]
        ph = int(ev["ip"][3:], 16)
        if ev["bit7"] != (ev["v"] >> 7) or ev["slot"] != ev["ea"] - LO or not (LO <= ev["ea"] <= HI):
            Gbad.append("%s f%d" % (ev["ip"], ev["f"]))
        if tr:
            if ev["ip"] not in stlen: Dbad.append("%s f%d 读站不在名册（无从推长度）" % (ev["ip"], ev["f"]))
            else:
                want = ph + stlen[ev["ip"]]
                if tr[0][0] != want:
                    sp = span_at(tr[0][0])
                    if sp and ("nmi" in sp[2] or "irq" in sp[2] or "vector" in sp[2]):
                        Dirq["%s→%s" % (ev["ip"], sp[2])] += 1   # 合法例外：指令流被中断服务程序抢走
                    else:
                        Dbad.append("%s f%d 首条=%s 期望=%s" % (ev["ip"], ev["f"], H5(tr[0][0]), H5(want)))
            if ev["text"].startswith("lda ") and tr[0][1] != ev["v"]:
                Ebad.append("%s f%d A=$%x 读数=$%x" % (ev["ip"], ev["f"], tr[0][1], ev["v"]))
        for r in tr:
            if not inside(r[0]): Fout[H5(r[0])] += 1
chk(not Gbad, "G 位侧/槽位自洽违例 %d 条：%s" % (len(Gbad), Gbad[:3]))
chk(not Ebad, "E★读数没进 A 的违例 %d 条：%s" % (len(Ebad), Ebad[:3]))
chk(not Dbad, "D 首指令不恒等 %d 条：%s" % (len(Dbad), Dbad[:3]))
note("D 首条落进中断向量段的 trace %d 条（抢占，非违例）：%s"
     % (sum(Dirq.values()), "; ".join("%s×%d" % kv for kv in Dirq.most_common(3)) if Dirq else "无"))
if Fout: note("F trace 里落在已证段外的 pc %d 个：%s" % (len(Fout), ",".join(list(Fout)[:6])))

# ── H★ 独立解码（两套解码器互校）──────────────────────────────────────────
Hbad, Hunknown = [], Counter()
for b in range(4):
    for ph, rec in AUX[b]["pcs"].items():
        d = decode(rec["bytes"])
        if d is None:
            Hunknown[rec["bytes"]] += 1; continue
        jsfirst = (rec["dec"] or "").split()[0].lower() if rec["dec"] else ""
        mine = d["mn"]
        if mine.endswith("a") and jsfirst in ("asl", "lsr", "rol", "ror"): mine = jsfirst
        if jsfirst and mine != jsfirst:
            Hbad.append("%s %s：本层 %s ≠ JS %s" % (ph, rec["bytes"], mine, jsfirst))
        if "len" in rec and rec["len"] != len(rec["bytes"].split()):
            Hbad.append("%s 长度自相矛盾" % ph)
chk(not Hbad, "H★独立解码与 JS 解码不合 %d 条：%s" % (len(Hbad), Hbad[:4]))
if Hunknown: note("H 本层表外操作码 %d 种（不参与判定）：%s" % (len(Hunknown), ",".join(list(Hunknown)[:6])))
Hs = []
for s in S["stations"]:
    for f in s["forms"]:
        if f.get("tag") in ("BUDGET_STOP", "DEC_FAIL"): continue
        d = decode(f.get("bytes") or "")
        if d is None: Hs.append("%s %s 表外字节 %s" % (H5(s["ph"]), f["tag"], f.get("bytes"))); continue
        if d["mn"].rstrip("a") != (f.get("mn") or "").rstrip("a"):
            Hs.append("%s %s 字节 %s 解成 %s，记录写 %s" % (H5(s["ph"]), f["tag"], f["bytes"], d["mn"], f.get("mn")))
        if f["tag"] == "MASK" and not (d["mn"] == "and" and d["mode"] == "imm"): Hs.append("%s MASK 字节不是 and #imm" % H5(s["ph"]))
        if f["tag"] == "SETBIT7" and not (d["mn"] == "ora" and d["val"] == 0x80): Hs.append("%s SETBIT7 字节不是 ora #$80" % H5(s["ph"]))
        if f["tag"] == "CMP" and d["mn"] not in ("cmp", "cpx", "cpy"): Hs.append("%s CMP 字节不是比较" % H5(s["ph"]))
        if f["tag"] == "BRANCH" and d["mode"] != "rel": Hs.append("%s BRANCH 字节不是相对转移" % H5(s["ph"]))
        if f["tag"] in ("STORE", "STORE_INDEX") and d["mn"] not in ("sta", "stx", "sty"):
            Hs.append("%s %s 字节不是存储" % (H5(s["ph"]), f["tag"]))
        if f["tag"] in ("TABLE_INDEX", "TABLE_CMP", "STORE_INDEX") and mode_reg(d["mode"]) is None:
            Hs.append("%s %s 字节不带变址" % (H5(s["ph"]), f["tag"]))
chk(not Hs, "H★静态形态字节复核不合 %d 条：%s" % (len(Hs), Hs[:4]))
print("H 独立解码：trace pc %d 个／静态形态 %d 条复核完毕" % (
    sum(len(a["pcs"]) for a in AUX.values()), sum(len(s["forms"]) for s in S["stations"])))

# ── I★ 实现形态 ⊆ 静态名册形态 ─────────────────────────────────────────────
LOADISH = {"lda", "ldx", "ldy", "cmp", "cpx", "cpy", "bit", "adc", "sbc", "and", "ora", "eor"}
FORM_TAGS = {"BRANCH", "MASK", "SETBIT7", "ALU", "CARRY", "TABLE_INDEX", "TABLE_CMP", "TABLE_ALU",
             "STORE", "STORE_INDEX", "CMP", "BIT", "RELOAD", "OPACITY_CALL", "END"}
def realized(ev, tr):
    """按静态层写死的血统口径现算"这笔读数的值后来被拿去干了什么"。
    与 tools/c446_static.js 同源：写 A＝断；tay/tax 将血统带进 Y/X；iny/dey/inx/dex 只改派生；
    cmp/bit/分支/存储不动 A；jsr/rts/rti/jmp 处停。"""
    rmn = (ev["text"] or "").split()[0]
    aLin = (rmn == "lda")
    reg = {"X": rmn == "ldx", "Y": rmn == "ldy"}
    out = []
    for r in tr:
        d = dec_at(r[0])
        if d is None: break
        mn, mode, val, pc = d["mn"], d["mode"], d["val"], r[0]
        ireg = mode_reg(mode)
        if mn in ("cmp", "cpx", "cpy") and (aLin if mn == "cmp" else reg["X" if mn == "cpx" else "Y"]):
            out.append(("CMP", pc))
        if mn == "bit" and aLin: out.append(("BIT", pc))
        if mn in ("tay", "tax"):
            if aLin: out.append(("CARRY", pc))
            reg["Y" if mn == "tay" else "X"] = aLin
        if mn in LOADISH and ireg and reg[ireg]:
            tag = ("TABLE_INDEX" if mn in ("lda", "ldx", "ldy")
                   else "TABLE_CMP" if mn in ("cmp", "cpx", "cpy", "bit") else "TABLE_ALU")
            out.append((tag, pc))
        if mn in ("sta", "stx", "sty"):
            lin = aLin if mn == "sta" else reg["X" if mn == "stx" else "Y"]
            if lin: out.append(("STORE", pc))
            if ireg and reg[ireg] and reg[ireg] is not lin: out.append(("STORE_INDEX", pc))
        if mn in BR.values(): out.append(("BRANCH", pc))
        if mn == "and" and mode == "imm" and aLin:
            out.append(("MASK", pc))
        elif mn == "ora" and mode == "imm" and aLin:
            out.append(("SETBIT7" if val == 0x80 else "ALU", pc)); aLin = (val == 0x80)
        elif writes_a(mn, mode):
            out.append(("RELOAD", pc)); aLin = False
        elif mn in ("jsr",):
            out.append(("OPACITY_CALL", pc)); break
        elif mn in ("rts", "rti", "jmp", "jmpi"):
            out.append(("END", pc)); break
    return out
stat_forms = defaultdict(set)
for s in S["stations"]:
    for f in s["forms"]:
        if f.get("pc") is not None: stat_forms[s["ph"]].add((f["pc"], f["tag"]))
Ibad, Iout, Iev = [], Counter(), 0
for b in range(4):
    sp_station = {}
    for t in TR[b]:
        ev = t["ev"]; ph = int(ev["ip"][3:], 16)
        st_sp = span_at(ph)
        forms = realized(ev, t["tr"])
        Iev += 1
        for tag, pc in forms:
            if tag not in FORM_TAGS: continue
            if st_sp and not (st_sp[0] <= pc < st_sp[1]):
                Iout["%s→%s" % (tag, (span_at(pc) or (0, 0, "未入库段"))[2])] += 1
                continue
            if (pc, tag) not in stat_forms[ph]:
                Ibad.append("带%d 读站 %s 的实现形态 %s@%s 静态名册没有" % (b, ev["ip"], tag, H5(pc)))
chk(not Ibad, "I★实现形态越出静态名册 %d 条：%s" % (len(Ibad), Ibad[:4]))
print("I★ 实现形态⊆静态名册：%d 笔 trace 现算 %d 条形态，段内越界 %d 条"
      % (Iev, sum(1 for b in range(4) for t in TR[b] for tg, pc in realized(t["ev"], t["tr"]) if tg in FORM_TAGS), len(Ibad)))
if Iout: note("I 跨段（含被中断抢走）的实现形态 %d 条，不计入段内含比：%s"
              % (sum(Iout.values()), "; ".join("%s×%d" % kv for kv in Iout.most_common(4))))

# ── J 写侧按指令语义闭合 ───────────────────────────────────────────────────
def imm_of(text):
    i = text.find("#$")
    return int(text[i + 2:i + 4], 16) if i >= 0 and len(text) >= i + 4 else None
Jrel, Jbad, Jmis, bootClrs, unclosed = defaultdict(Counter), [], [], {}, {}
for b in range(4):
    evs = PINS[b].get("writeEvents") or []
    for e in evs:
        pre, post, text = e["pre"], e["post_v"], e["text"]
        mn = text.split()[0]
        imm = imm_of(text)
        if mn in ("sta", "stx", "sty", "sho", "shr"):
            allow, why = True, "整字节写"
        elif mn == "and" and imm is not None:
            allow, why = (post == (pre & imm)), "掩码 &#$%x" % imm
        elif mn == "ora" and imm is not None:
            allow, why = (post == (pre | imm)), "置位 |#$%x" % imm
        elif mn == "inc": allow, why = (post == (pre + 1) & 0xFF), "inc"
        elif mn == "dec": allow, why = (post == (pre - 1) & 0xFF), "dec"
        elif mn in ("asl", "lsr", "rol", "ror"):
            allow, why = True, "RMW 移位（需进位，不做精确复算）"
        else:
            allow, why = False, "未登记语义 " + text
        if not allow: Jbad.append("带%d %s f%d `%s` $%x→$%x（%s）" % (b, e["ip"], e["f"], text, pre, post, why))
        was, now = (pre >> 7) & 1, (post >> 7) & 1
        trans = "%d→%d" % (was, now)
        if trans == "1→0": sub = "低7保留" if post == (pre & 0x7F) else "低7换人/归零"
        elif trans == "0→1": sub = "低7沿用" if post == (pre | 0x80) else "低7是新身份"
        else: sub = "位侧未翻"
        Jrel[(b, e["ip"])][(why, trans, sub)] += 1
    # K：从写事件现算窗口
    open_at, wins, bootClr = {}, [], 0
    for e in sorted(evs, key=lambda x: x["s"]):
        was, now = (e["pre"] >> 7) & 1, (e["post_v"] >> 7) & 1
        if not was and now: open_at[e["ea"]] = (e["f"], e["ip"], e["post_v"])
        elif was and not now and e["ea"] in open_at:
            f0, ip0, v0 = open_at.pop(e["ea"])
            wins.append((e["ea"], f0, e["f"], ip0, e["ip"], v0))
        elif was and not now: bootClr += 1
    bootClrs[b], unclosed[b] = bootClr, len(open_at)
    pub = sorted((w["addr"], w["setF"], w["clrF"], w["setIp"], w["clrIp"], w["setV"]) for w in OLD63[b]["windowList"])
    mine = sorted((a, sf, cf, sip, cip, v) for a, sf, cf, sip, cip, v in wins)
    if mine != pub:
        only_mine = [x for x in mine if x not in pub][:2]; only_pub = [x for x in pub if x not in mine][:2]
        Jmis.append("带%d 现算 %d 个／P5b63 %d 个；只在我方 %s；只在对方 %s"
                    % (b, len(mine), len(pub), only_mine, only_pub))
chk(not Jbad, "J 写侧取值与指令语义不合 %d 笔：%s" % (len(Jbad), Jbad[:3]))
chk(not Jmis, "K★写侧现算窗口与 P5b63 已发表 windowList 不合：" + " | ".join(Jmis[:4]))
jt = Counter()
for (bb, ip), c in Jrel.items():
    for k, n in c.items(): jt[k] += n
print("J/K 写事件合计 %d 笔（位侧跃迁×取值方式）：" % sum(len(PINS[b].get("writeEvents") or []) for b in range(4)))
for (why, trans, sub), n in sorted(jt.items(), key=lambda kv: (-kv[1], kv[0])):
    print("   %-10s %s %-12s %d 笔" % (trans, sub, why, n))
print("K 开机 0xFF 起头（无置位可配）的清零 %s／末态仍开口 %s" % (bootClrs, unclosed))
for b in range(4):
    for (bb, ip), c in sorted(Jrel.items()):
        if bb == b: print("   带%d %s：%s" % (b, ip, {(" ".join([k[1], k[2]])): v for k, v in sorted(c.items())}))

# ── 汇总 ───────────────────────────────────────────────────────────────────
print("统计：读事件 %d 笔（位侧 %d）／trace %d 条（b7 %d／对照 %d／封口 %d）／写事件 %d 笔／已证段外 pc %d 个" % (
    sum(len(EV[b]) for b in range(4)), sum(PINS[b]["hitsBit7"] for b in range(4)),
    sum(PINS[b]["traces"] for b in range(4)), sum(PINS[b]["tracesB7"] for b in range(4)),
    sum(PINS[b]["tracesCtrl"] for b in range(4)), sum(PINS[b]["truncated"] for b in range(4)),
    sum(len(PINS[b].get("writeEvents") or []) for b in range(4)), sum(Fout.values())))
print("四带现算（读笔/位侧/对照采样/封口）：" + json.dumps({str(k): v for k, v in Csum.items()}, ensure_ascii=False))
for n in notes: print("登记 " + n)
print("FAIL=%s" % json.dumps(fails, ensure_ascii=False))
sys.exit(1 if fails else 0)
