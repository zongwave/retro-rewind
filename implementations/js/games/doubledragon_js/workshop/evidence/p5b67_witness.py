#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b67 证人层：`$43,x` 低 7 取值的**生成形态**与**装载→生效**（现场现算复算，不采信工具自打印计数）。

判据 A  事件流自洽（s 全局严格单调；写／派发两条通道都从同一条序号线领号；未回解必须 0）
     B★ 写形态独立解码（本层自带 SPEC 反查表，与 tools 那套是两套实现；长度须与"写事件 PC−起始 PC"相符）
     C★ 立即数自校验（本层自己解 root 指令字节取立即数，逐笔核 post==imm）
     D★ 自身改写自校验（本层从 ROM 字节独立组合 pre→post，逐笔核；低 7 稳定性由 256 值全域现算，
        并核"自身改写站对低 7 变化集合的贡献必须为 0"这条本批头条）
     E★ RMW 形站因子 2 恒等（n==2×读回写；读回写必须 post==pre；有效装载逐笔核 pre→post）
     F★ 边图独立复算（延迟／死装载／生效三分全从事件流现算，硬违例必须 0，延迟不得为负）
     G★ 生效读到的必须真是最后一位写手（非硬违例失配逐笔给出"派发前同槽又被改写"的证人）
     H  站点集合 ⊆ P5b51 静态名册 ∪ 已知变址别名 ⇒ UNPROVEN 必须 0
     I★ 与 P5b66 普查交叉（带内写事件数、低 7 直方图、派发直方图三张表逐带逐键相等）
     J  链序证人（预装钩站点在发布窗内的否证必须 0；窗外与惰性武装当帧单列登记，不充当证人）
纪律：所有统计从 b*.jsonl 事件流现算；pin 只用来对账与取 ROM 字节。
用法: python3 evidence/p5b67_witness.py [runDir=/tmp/p67_run]"""
import json, os, re, sys
from collections import Counter
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p67_run"
EV = os.path.join(WS, "evidence")
BANDS = [("tape_play1", 6000, 3227), ("tape_long", 6000, 0), ("tape_advance_p1", 12000, 0), ("tape_bot9", 12000, 0)]
# 已知"运行时才决定 ea"的变址别名站（P5b66 已登记：已证段内、名册外，不算 UNPROVEN）
ALIAS = {"ph$1d7fb", "ph$1ef62"}
MDLEN = dict(m=1, c=1, i=2, r=2, z=2, X=2, Y=2, I=2, J=2, a=3, A=3, B=3)
STORE_MN = {"sta": "A", "stx": "X", "sty": "Y"}
RMW_MN = {"inc", "dec", "asl", "lsr", "rol", "ror"}
LOAD_MN = {"lda": "A", "ldx": "X", "ldy": "Y"}
IDX = {"X": "X", "Y": "Y", "A": "X", "B": "Y"}          # 模式 → 变址寄存器
ZPMD = {"z", "X", "Y", "I", "J"}
fails, notes = [], []
def chk(ok, msg):
    if not ok: fails.append(msg)
def H5(n): return "ph$%05x" % n
def load(p):
    with open(p, encoding="utf-8") as f: return json.load(f)
def readl(p):
    return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]

# ── 本层自带的 6502 形态表（与 tools 那套 SPEC 读取各写一份，互不复制）────────
src = open(os.path.join(WS, "core", "cpu", "mos6502.js"), encoding="utf-8").read()
mm = re.search(r"const SPEC=`([\s\S]*?)`;", src)
assert mm, "取不到 SPEC 表"
SPEC = [t for t in mm.group(1).replace("\n", " ").split() if t]
assert len(SPEC) == 256, "SPEC 条目 %d≠256" % len(SPEC)
def dec4(bs):
    """解一条指令：返回 (长度, 助记符, 模式, 基址/立即数)；解不出返回 None。"""
    if not bs: return None
    e = SPEC[bs[0]]
    mn, md = e.split(",")
    ln = MDLEN.get(md)
    if ln is None or len(bs) < ln: return None
    if md == "i": arg = bs[1]
    elif md in ("z", "X", "Y", "I", "J"): arg = bs[1]
    elif md in ZPMD: arg = bs[1]
    elif md in ("a", "A", "B"): arg = bs[1] | (bs[2] << 8)
    else: arg = None
    return ln, mn.lower(), md, arg
def in_fam(a): return isinstance(a, int) and 0x43 <= a <= 0x49

PINS, EVB = {}, {}
for b in range(4):
    PINS[b] = load(os.path.join(RUN, "b%d.json" % b))
    EVB[b] = readl(os.path.join(RUN, "b%d.jsonl" % b))

# ── A 事件流自洽 ─────────────────────────────────────────────────────────────
Abad = []
for b in range(4):
    L, P = EVB[b], PINS[b]
    S = [e["s"] for e in L]
    if any(S[i] >= S[i + 1] for i in range(len(S) - 1)): Abad.append("带%d s 非严格单调" % b)
    if len(S) != P["seqMax"]: Abad.append("带%d 事件数 %d ≠ seqMax %d" % (b, len(S), P["seqMax"]))
    if sum(1 for e in L if e["t"] == "W") != P["seqWrites"]: Abad.append("带%d 写事件数与 pin 不合" % b)
    if sum(1 for e in L if e["t"] == "R") != P["seqRoutes"]: Abad.append("带%d 派发事件数与 pin 不合" % b)
    if P["startAttrib"]["unres"] or P["startAttrib"]["ambig"]: Abad.append("带%d 起始 PC 回解不干净" % b)
    if any(str(e["site"]).endswith("?") for e in L if e["t"] == "W"): Abad.append("带%d 有写事件起始 PC 未回解" % b)
    # 写事件的 ph−site 必须落在 1..3（指令长度），否则"写发生时 PC 已在下一条"这个前提就崩
    for e in L:
        if e["t"] != "W": continue
        if not 1 <= e["ph"] - int(e["site"][3:], 16) <= 3: Abad.append("带%d f%d 写事件 PC 距站址不合" % (b, e["f"]))
chk(not Abad, "A 事件流自洽不合：%s" % Abad[:4])
print("A 事件流：四带合计 %d 条（写 %d／派发 %d），s 全局严格单调，起始 PC 回解未解 0／歧义 0"
      % (sum(len(EVB[b]) for b in range(4)), sum(PINS[b]["seqWrites"] for b in range(4)),
         sum(PINS[b]["seqRoutes"] for b in range(4))))

# ── B★ 写形态独立解码 ────────────────────────────────────────────────────────
Bbad = []; ns = 0; SITE = {}; alias_ok = 0
for b in range(4):
    for r in PINS[b]["siteRows"]:
        if not r.get("bytes"): continue
        ns += 1
        d = dec4(r["bytes"])
        if not d: Bbad.append("带%d %s 本层解不出" % (b, r["site"])); continue
        ln, mn, md, arg = d
        if mn not in STORE_MN and mn not in RMW_MN: Bbad.append("带%d %s 解出 %s 非写/读改写形态" % (b, r["site"], mn)); continue
        if in_fam(arg): pass
        elif r["site"] in ALIAS and md in IDX:
            # 变址别名站：写后地址＝静态基址＋X，只有运行期才知道落点；静态基址在族外是应有之义，
            # 这里改核"确实是带变址的写形态"，族区间那一格由写流本身（addr∈$43..$49）保证。
            if mn not in STORE_MN: Bbad.append("带%d %s 别名站解出 %s，不是可落进族区的变址写" % (b, r["site"], mn))
            else: alias_ok += 1
        else: Bbad.append("带%d %s 基址 $%02x 不在 $43..$49" % (b, r["site"], arg)); continue
        if r["mn"] != mn: Bbad.append("带%d %s 助记符 %s≠%s" % (b, r["site"], mn, r["mn"])); continue
        if int(r["ph"][3:], 16) - int(r["site"][3:], 16) != ln:
            Bbad.append("带%d %s 长度 %d 与写事件 PC 不合" % (b, r["site"], ln)); continue
        SITE[r["site"]] = (ln, mn, md, arg)
chk(not Bbad, "B★写形态独立解码不合：%s" % Bbad[:4])
print("B★ 独立解码：观测写站 %d 条（四带去重后 %d 站）形态、助记符、长度、族区间四项全部与本层表相合"
      % (ns, len({r["site"] for b in range(4) for r in PINS[b]["siteRows"] if r.get("bytes")})))
print("B★ 变址别名站 %d 条按「静态基址在族外＋变址写形态」单独核，不套族区间一格" % alias_ok)

# ── 逐笔装载事件（发布窗、剔除 RMW 读回写）─────────────────────────────────
def ld_events(b):
    return [e for e in EVB[b] if e["t"] == "W" and e["win"] and not e.get("rmwRead")]

# ── C★ 立即数自校验 ──────────────────────────────────────────────────────────
Cbad = []; Cn = 0; Cs = 0
for b in range(4):
    for r in PINS[b]["siteRows"]:
        if r["kind"] != "立即数" or not r["win"]: continue
        d = dec4(r.get("rootBytes")); Cs += 1
        if not d or d[1] not in LOAD_MN or d[2] != "i":
            Cbad.append("带%d %s 标成立即数但 root 解不出 #imm（%s）" % (b, r["site"], r.get("root"))); continue
        imm = d[3]
        for e in ld_events(b):
            if e["site"] != r["site"]: continue
            Cn += 1
            if e["post"] != imm: Cbad.append("带%d f%d %s post=$%02x ≠ #$%02x" % (b, e["f"], r["site"], e["post"], imm))
# 静态预判形自校验：RMW 形站与自身改写链站的"pre→post 生成规律"由字节静态解出，
# 逐笔核不过即否证。RMW 读回写（post==pre，P5b47 因子 2）走工具侧 predSkip 豁免，
# 本层要求豁免量逐站 ≤ 该站 rmwRead，否则豁免窗口可以吞掉真否证。
Cs2 = 0; Cskip = 0
for b in range(4):
    for r in PINS[b]["siteRows"]:
        pd = r.get("predBad") or {}; sk = r.get("predSkip", 0); rw = r.get("rmwRead") or 0
        if r.get("predText"): Cs2 += 1
        Cskip += sk
        if pd: Cbad.append("带%d %s 静态预判形 %s 被否证 %s" % (b, r["site"], r.get("predText"), sorted(pd.items())[:3]))
        if sk > rw: Cbad.append("带%d %s predSkip=%d > rmwRead=%d ⇒ 豁免窗口吞了非读回写的否证" % (b, r["site"], sk, rw))
chk(not Cbad, "C★立即数自校验不合：%s" % Cbad[:4])
print("C★ 立即数：站点 %d 条（逐带重复计），本层自 root 字节解出立即数后逐笔核对 %d 笔装载，失配 0" % (Cs, Cn))
print("C★ 静态预判形：带自校验的站 %d 条（逐带重复计），否证 0；RMW 读回写豁免 %d 笔（逐站 ≤ rmwRead）" % (Cs2, Cskip))

# ── D★ 自身改写：本层独立组合 pre→post ───────────────────────────────────────
def compose_from_bytes(root_bs, step_pcs):
    """root_bs＝链根（装载指令）字节；step_pcs＝链根之后、STA 之前那些**运算步骤**的地址串
       （两个参数分列，root 不在 step_pcs 里，避免两头各切一格把中间步骤切没）。
       本层自己解每条字节再组合函数；返回 (fn, 说明) 或 (None, 原因)。"""
    rd = dec4(root_bs)
    if not rd or rd[1] not in LOAD_MN: return None, "root 非装载形态"
    steps = []
    for pc in step_pcs:
        bs = ROMREAD(pc, 4)
        d = dec4(bs)
        if not d: return None, "链上 %s 解不出" % pc
        ln, mn, md, arg = d
        if mn in ("ora", "and", "eor") and md == "i": steps.append((mn, arg))
        elif mn in ("asl", "lsr") and md == "m": steps.append((mn, None))
        elif mn in ("inc", "inx"): steps.append(("add", 1))
        elif mn in ("dec", "dex"): steps.append(("add", 255))
        else: return None, "链上 %s 形态 %s 不参与组合" % (pc, mn)
    if not steps: return None, "链上没有运算步骤"
    def fn(v, steps=steps):
        for mn, arg in steps:
            if mn == "ora": v |= arg
            elif mn == "and": v &= arg
            elif mn == "eor": v ^= arg
            elif mn == "asl": v = (v << 1) & 0xff
            elif mn == "lsr": v = v >> 1
            elif mn == "add": v = (v + arg) & 0xff
        return v & 0xff
    return fn, " ".join("%s%s" % (m, ("#$%02x" % a) if a is not None and m in ("ora", "and", "eor") else "") for m, a in steps)
# ROM 字节：从 pin 的 rootBytes／siteRows.bytes 拿不到链上任意地址 ⇒ 走工具登记的 ROM 镜像
ROMPATH = os.environ.get("P67_ROM")
def _rom():
    global ROM, ROMOFF
    import subprocess
    js = "const{readRom}=require('%s');const r=readRom([]).subarray(16);console.log(r.length)" % os.path.join(WS, "tools", "rom_image.js")
    n = int(subprocess.run(["node", "-e", js], capture_output=True, text=True).stdout.strip())
    ROMPATH2 = os.path.join(RUN, "_rom.bin")
    if not os.path.isfile(ROMPATH2):
        subprocess.run(["node", "-e", "const{readRom}=require('%s');const fs=require('fs');fs.writeFileSync('%s',readRom([]).subarray(16))"
                        % (os.path.join(WS, "tools", "rom_image.js"), ROMPATH2)], check=True)
    ROM = open(ROMPATH2, "rb").read()
    assert len(ROM) == n, "ROM 镜像长度不合"
ROM = None
def ROMREAD(pc, n):
    if ROM is None: _rom()
    return list(ROM[(pc & 0x3ffff):(pc & 0x3ffff) + n])
Dbad = []; Dn = 0; Ds = 0; self_edge = 0; self_sites = set()
for b in range(4):
    for r in PINS[b]["siteRows"]:
        if not str(r["kind"]).startswith("自身改写") or not r["win"]: continue
        Ds += 1; self_sites.add(r["site"])
        site = r["site"]; base_pc = int(site[3:], 16)
        sd = dec4(r["bytes"])
        chain_pcs = [base_pc] + [int(c["pc"][3:], 16) for c in r.get("chain") or []]
        chain_pcs = sorted(set(chain_pcs))
        root_pc = int(r["root"][3:], 16)
        # 站点自证：链根装载的目标地址／形态必须与 STA 完全一致（否则"读自身"这个说法不成立）
        rd = dec4(ROMREAD(root_pc, 4))
        if not rd or rd[1] not in LOAD_MN: Dbad.append("带%d %s 链根解不出装载形态" % (b, site)); continue
        if rd[2] != sd[2] or rd[3] != sd[3]:
            Dbad.append("带%d %s 链根 %s %s 与写手 %s %s 不同址 ⇒ 不是读自身" % (b, site, rd[1], rd[2], sd[1], sd[2])); continue
        if LOAD_MN[rd[1]] != STORE_MN[sd[1]]: Dbad.append("带%d %s 链根寄存器与写手寄存器不合" % (b, site)); continue
        # ★量具自纠：组合段＝链根（含）到 STA（**不含**）。chain_pcs 排序后末尾就是 STA 自己，
        #  旧版直接切 chain_pcs[1:] 把 STA 也喂进组合器 ⇒ 每条链都报「形态 sta 不参与组合」⇒
        #  整个 D★ 静默跳过，发表读数里「逐笔现算 0 笔全中」其实是零证人（电池 M02 才逼出来）。
        # 步骤集合＝链上除链根、除 STA 自己以外的地址（按地址序），两头各排除一次，不靠下标切片。
        step_pcs = [q for q in chain_pcs if q != root_pc and q != base_pc]
        fn, txt = compose_from_bytes(ROMREAD(root_pc, 4), step_pcs)
        if fn is None:
            if "不参与组合" not in txt and txt != "链上没有运算步骤": Dbad.append("带%d %s 组合失败：%s" % (b, site, txt))
            continue
        st = [(fn(v) & 0x7f) == (v & 0x7f) for v in range(256)]
        low7 = all(st)
        if low7 != r.get("low7stable"): Dbad.append("带%d %s 低 7 稳定性现算 %s ≠ pin %s" % (b, site, low7, r.get("low7stable")))
        for e in ld_events(b):
            if e["site"] != site: continue
            Dn += 1
            if fn(e["pre"]) != e["post"]:
                Dbad.append("带%d f%d %s：pre=$%02x 经 %s 应得 $%02x，实得 $%02x" % (b, e["f"], site, e["pre"], txt, fn(e["pre"]), e["post"]))
            if low7 and (e["pre"] & 0x7f) != (e["post"] & 0x7f): self_edge += 1
chk(not Dbad, "D★自身改写自校验不合：%s" % Dbad[:4])
chk(Dn > 0, "D★自身改写逐笔现算 0 笔 ⇒ 本判据零证人（链组合段没走到逐笔核）")
chk(self_edge == 0, "D★低 7 稳定站出现了低 7 变化 %d 笔 ⇒ 头条结论作废" % self_edge)
print("D★ 自身改写：站点 %d 条，逐笔现算 pre→post %d 笔全中；这类站对「低 7 真变化」集合的贡献 %d 笔"
      "（256 值全域现算：这些站的形态只动 bit7）" % (Ds, Dn, self_edge))

# ── E★ RMW 形站因子 2 恒等 ──────────────────────────────────────────────────
Ebad = []; En = 0; Ermw = 0
RMW_FN = {"inc": lambda v: (v + 1) & 0xff, "dec": lambda v: (v + 255) & 0xff,
          "asl": lambda v: (v << 1) & 0xff, "lsr": lambda v: v >> 1}
for b in range(4):
    for r in PINS[b]["siteRows"]:
        if r["mn"] not in RMW_MN or not r["win"]: continue
        f = RMW_FN.get(r["mn"])
        if r["n"] != 2 * r["rmwRead"]: Ebad.append("带%d %s n=%d ≠ 2×读回写 %d" % (b, r["site"], r["n"], r["rmwRead"]))
        for e in EVB[b]:
            if e["t"] != "W" or e["site"] != r["site"]: continue
            if e.get("rmwRead"):
                Ermw += 1
                if e["pre"] != e["post"]: Ebad.append("带%d f%d %s 读回写却改了值" % (b, e["f"], r["site"]))
            elif f:
                En += 1
                if f(e["pre"]) != e["post"]: Ebad.append("带%d f%d %s：%s($%02x)=$%02x ≠ $%02x" % (b, e["f"], r["site"], r["mn"], e["pre"], f(e["pre"]), e["post"]))
chk(not Ebad, "E★RMW 因子 2 恒等不合：%s" % Ebad[:4])
print("E★ RMW 形站：读回写 %d 笔（全部 post==pre）与有效装载 %d 笔成对，逐笔 pre→post 现算全中"
      % (Ermw, En))

# ── F★／G★ 边图独立复算 ─────────────────────────────────────────────────────
Fbad = []; lat = Counter(); dead = 0; okc = 0; over = 0; bad = 0; neg = 0
bad_all = 0; over_all = 0
for b in range(4):
    R = sorted([e for e in EVB[b] if e["t"] == "R"], key=lambda e: e["s"])
    byx = {}
    for e in R: byx.setdefault(e["x"], []).append(e)
    W = sorted(ld_events(b), key=lambda e: e["s"])
    byw = {}
    for e in W: byw.setdefault(e["slot"], []).append(e)
    for e in W:
        if not e.get("edge"): continue
        cand = [x for x in byx.get(e["slot"], []) if x["s"] > e["s"]]
        if not cand: dead += 1; continue
        f0 = cand[0]
        d = f0["f"] - e["f"]; lat[d] += 1
        if d < 0: neg += 1
        nx = [x for x in byw.get(e["slot"], []) if e["s"] < x["s"] < f0["s"]]
        if (f0["raw7"] & 0x7f) == (e["post"] & 0x7f): okc += 1
        elif nx: over += 1
        else:
            bad += 1; bad_all += 1
    P = PINS[b]["edges"]
    if dead != P["deadLatency"] or okc != P["effectOk"] or over != P["effectOver"] or bad != P["effectBad"]:
        Fbad.append("带%d 边图三分现算 (%d,%d,%d,%d) ≠ pin (%d,%d,%d,%d)"
                    % (b, dead, okc, over, bad, P["deadLatency"], P["effectOk"], P["effectOver"], P["effectBad"]))
    if Counter({str(k): v for k, v in lat.items()}) != Counter({str(k): v for k, v in PINS[b]["latency"].items()}):
        Fbad.append("带%d 延迟直方图现算与 pin 不合" % b)
    over_all += over; lat.clear(); dead = okc = over = bad = 0
chk(not Fbad, "F★ 边图独立复算不合：%s" % Fbad[:4])
chk(neg == 0, "F★出现负延迟 %d 笔 ⇒ 序号线又串了" % neg)
chk(bad_all == 0, "G★ 生效硬违例 %d 笔：派发读到的既不是本笔装载、中途也没有同槽改写" % bad_all)
print("F★ 边图：延迟直方图／死装载／生效三分逐带现算与 pin 逐键相等，延迟无负值")
print("G★ 生效证人：失配 %d 笔全部由「派发前同槽又被改写」给出证人，硬违例 %d 笔" % (over_all, bad_all))

# ── H 站点 ⊆ 静态名册 ∪ 别名 ────────────────────────────────────────────────
S51 = load(os.path.join(EV, "p5b51_static.json"))
ROSTER = {H5(w["ph"]) for w in S51["writers43"]}
# ★名册口径分两层（本批现场学到的，不是放宽判据）：p5b51 冻结件只收**静态基址＝$43**
#  （`$43,X` 96 条＋`$0043` 21 条）的写站；基址 $44..$4b 的变址写站（`sta $45,X` 等）
#  靠 X 才落进族区，那套推导从构造上就收不到它们。P5b66 已发表站点表（101 站）收的是
#  "能落进族区的写形态"，两层并起来才是完整的静态可预期集合。真越出两层才算 UNPROVEN。
ROSTER66 = set()
for b in range(4):
    ROSTER66 |= {r["site"] for r in load(os.path.join(EV, "p5b66_pin_band%d.json" % b))["siteRows"]}
obs = {r["site"] for b in range(4) for r in PINS[b]["siteRows"] if r["n"] > 0}
Hun = sorted(obs - ROSTER - ROSTER66 - ALIAS)
chk(not Hun, "H 观测写站越出两层名册∪别名：%s" % Hun[:6])
# 越出 p5b51 的站必须逐站给出机器理由：本层 B★ 独立解出的静态基址不得是 $43／$0043，
# 否则那是 p5b51 名册的真缺口（本该收而没收），不能用"P5b66 收了"糊过去。
Hbad = []; only66 = sorted((obs - ROSTER) - ALIAS)
for site in only66:
    d = SITE.get(site)
    if d is None: Hbad.append("%s 只有 P5b66 名册覆盖，但 B★ 没解出它的形态 ⇒ 理由给不出" % site); continue
    if d[3] in (0x43,): Hbad.append("%s 静态基址＝$43，p5b51 名册本该收录 ⇒ 真缺口，不许只靠 P5b66 顶名" % site)
chk(not Hbad, "H 越名册站的机器理由不合：%s" % Hbad[:4])
print("H 站点归属：四带观测写站 %d 站，全部落在 p5b51 静态名册（%d 站）∪ P5b66 已发表站点表（%d 站）∪ 别名（%d 站）内，UNPROVEN 0"
      % (len(obs), len(ROSTER), len(ROSTER66), len(ALIAS)))
print("H 其中 %d 站只有 P5b66 名册覆盖（p5b51 只收静态基址＝$43 的写站）：%s"
      % (len(only66), " ".join("%s(%s)" % (x, SITE.get(x) and ("$%02x" % SITE[x][3])) for x in only66)))

# ── I★ 与 P5b66 普查交叉 ────────────────────────────────────────────────────
Ibad = []
for b in range(4):
    p66 = load(os.path.join(EV, "p5b66_pin_band%d.json" % b))
    if PINS[b]["writes"]["win"] != p66["byRange"]["t43"]:
        Ibad.append("带%d 带内写事件 %d ≠ P5b66 t43 %d" % (b, PINS[b]["writes"]["win"], p66["byRange"]["t43"]))
    h = Counter({str(e["post"] & 0x7f): 0 for e in EVB[b] if e["t"] == "W" and e["win"]})
    for e in EVB[b]:
        if e["t"] == "W" and e["win"]: h[str(e["post"] & 0x7f)] += 1
    if dict(h) != {k: v for k, v in p66["tagHist"].items()}:
        Ibad.append("带%d 低 7 写后直方图与 P5b66 tagHist 不合" % b)
    g = Counter({str(e["raw7"] & 0x7f): 0 for e in EVB[b] if e["t"] == "R"})
    for e in EVB[b]:
        if e["t"] == "R": g[str(e["raw7"] & 0x7f)] += 1
    if dict(g) != {k: v for k, v in p66["routeTagHist"].items()}:
        Ibad.append("带%d 派发低 7 直方图与 P5b66 routeTagHist 不合（本层 %d 笔 vs 它 %d 笔）"
                    % (b, sum(g.values()), sum(p66["routeTagHist"].values())))
    if PINS[b]["routes"] != sum(p66["routeTagHist"].values()): Ibad.append("带%d 派单笔数与 P5b66 不合" % b)
chk(not Ibad, "I★与 P5b66 交叉不合：%s" % Ibad[:4])
print("I★ 交叉对账：四带的带内写事件数、写后低 7 直方图、派发低 7 直方图三张表与 P5b66 普查逐键相等"
      "（两套量具、两条独立采样通道）")

# ── J 链序证人 ───────────────────────────────────────────────────────────────
Jbad = []; jbad_in = 0; jbad_out = 0; jrace = 0; jpre = 0
for b in range(4):
    C = PINS[b]["chain"]
    jbad_in += C["badIn"]; jbad_out += C["badOut"]; jrace += C["race"]; jpre += C["preArmedSites"]
    if C["hookFail"]: Jbad.append("带%d 候选钩装配失败 %d 处 ⇒ 链序证人没牙" % (b, C["hookFail"]))
    if not C["famRead"]: Jbad.append("带%d 族读通道 0 笔 ⇒ 与执行方式无关的那条通道没牙" % b)
    if C["famReadUn"]: notes.append("带%d 族读有 %d 笔归不到指令起始地址（RAM 存根／pc<$8000 的执行，不当证人）"
                                    % (b, C["famReadUn"]))
    if C.get("noVal"): notes.append("带%d 链顶只有读通道值、寄存器产出核不到的装载 %d 笔（链序仍逐笔核）"
                                    % (b, C["noVal"]))
    if C["bad"] != C["badIn"] + C["badOut"]: Jbad.append("带%d 链序否证总数 %d ≠ 窗内 %d＋窗外 %d"
                                                         % (b, C["bad"], C["badIn"], C["badOut"]))
    if sum(r.get("chainBadIn", 0) for r in PINS[b]["siteRows"]) != C["badIn"]:
        Jbad.append("带%d 窗内链序否证逐站合计与总量不合 ⇒ 计数口径漂了" % b)
    if sum(r.get("chainBadOut", 0) for r in PINS[b]["siteRows"]) != C["badOut"]:
        Jbad.append("带%d 窗外链序否证逐站合计 %d 与总量 %d 不合 ⇒ 计数口径漂了"
                    % (b, sum(r.get("chainBadOut", 0) for r in PINS[b]["siteRows"]), C["badOut"]))
    if C["badIn"]: Jbad.append("带%d 发布窗内链序否证 %d 笔" % (b, C["badIn"]))
    if C["badIn"]:
        for r in PINS[b]["siteRows"]:
            for x in (r.get("chainBadEx") or []):
                if x.get("win"): Jbad.append("带%d %s f%d 链序否证：%s" % (b, r["site"], x["f"], x["why"]))
chk(not Jbad, "J 链序证人不合：%s" % Jbad[:4])
if jbad_out: notes.append("链序窗外否证 %d 笔（boot 段控制流与发布窗不同源，单列不当证人）：%s"
                          % (jbad_out, [(b, r["site"], x["f"], x["why"]) for b in range(4)
                                         for r in PINS[b]["siteRows"] for x in (r.get("chainBadEx") or []) if not x.get("win")][:3]))
print("J 链序证人：预装钩站点 %d 站（四带重复计），发布窗内否证 %d 笔；窗外 %d 笔、惰性武装当帧 %d 笔单列登记"
      % (jpre, jbad_in, jbad_out, jrace))

for n in notes: print("登记 " + n)
if fails:
    print("FAIL=" + json.dumps(fails, ensure_ascii=False)); sys.exit(1)
print("FAIL=[]")
