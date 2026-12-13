#!/usr/bin/env python3
"""P5b68 证人：从 b*.jsonl 事件流＋ROM 实字节现算，逐条独立复算本批读数（不信工具的标签）。

判据
  A  事件流自洽：s 全局严格单调；写／派发笔数与 pin 合；起始 PC 回解 unres／ambig＝0；
     发布窗（f≥from）口径现算 win 与 pin 合。
  B★ 帧归属独立解码：每条带内**有效装载**的栈顶帧，本层从 ROM 字节现算它由什么造出来——
     jsr 档要 ROM[phys]==0x20 且 ra==p2log(phys)+2 且操作数拼出的目标==事件目标；
     bridge 档要 ROM[phys]∈{4C,6C}、下一条正好是 rts、并核「全 16 页在该逻辑址都不是 0x20」
     （证明确实不是 JSR，只是长得像）。独立判定必须与工具标签逐笔一致；归不了档的必须为 0。
  C★ 跨批口径恒等：写流与 P5b66 普查（带内写事件数、写后低 7 直方图）＋与 P5b67（派单笔数、
     派发低 7 直方图、逐站 win／winLd／rmwRead／低 7 变化边数）逐带逐键相等
     ⇒ 本批从 P5b67 分叉出来的写流没有动口径。
  D★ JSR 通道对账：说是 JSR 帧的事件，若该返回址在名册里有**可挂钩**的 JSR 拷贝，
     就必须有那条通道的执行记录（noneHookable 必须 0）；没有记录的每一笔都要给出机器理由。
  E★ 桥帧证人：人造帧必须给出第 1 层，且第 1 层同样过 B★ 的机器级解码。
  F  影子栈对账：eq／ne／nil 三档与帧种类的交叉表逐键相等。
  G  调用者表可复算：站点×调用者的 n／win／low7／值／槽多重集 == 事件流现算，Σ 恒等。
  H  站点归属 ⊆ p5b51 静态名册 ∪ P5b66 已发表站点表 ∪ 已知变址别名 ⇒ UNPROVEN 必须 0。
  I  ambient route 对账：每条装载登记的「同槽最近一次派发」必须等于本层从事件流独立重算的
     最近一条派发（帧归属沿用 v3 的 X 键口径）。
纪律：所有统计从事件流现算；pin 只用来对账与取名册；ROM 走 tools/rom_image.js 重建的镜像。
用法: python3 evidence/p5b68_witness.py [runDir=/tmp/p68_run]"""
import json, os, re, subprocess, sys
from collections import Counter
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p68_run"
EV = os.path.join(WS, "evidence")
BANDS = [("tape_play1", 6000, 3227), ("tape_long", 6000, 0), ("tape_advance_p1", 12000, 0), ("tape_bot9", 12000, 0)]
ALIAS = {"ph$1d7fb", "ph$1ef62"}          # 已知变址别名站（P5b66 登记，名册外不算 UNPROVEN）
MDLEN = dict(m=1, c=1, i=2, r=2, z=2, X=2, Y=2, I=2, J=2, a=3, A=3, B=3)
# ★本批登记的「栈顶解释不了」帧（P5b68 读数）：四带全部有效装载里只有这 4 笔，全在同一个站，
#  栈顶是 $48xx／$BA0E 这类残留值（详见证据文 §5.4）。以后换带／改量具若让这里变化，
#  必须显式改这两个常量并在证据文写清楚，不允许让判据静默变松。
UNRES_SITES = {"ph$1935f"}
UNRES_N = 4
ZPMD = {"z", "X", "Y", "I", "J"}
PAGES = 16
fails, notes = [], []
def chk(ok, msg):
    if not ok: fails.append(msg)
def H5(n): return "ph$%05x" % n
def load(p):
    with open(p, encoding="utf-8") as f: return json.load(f)
def readl(p):
    return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def p2log(ph): return (0xA000 if (ph >> 13) & 1 else 0x8000) + (ph & 0x1FFF)
# ★MMC3 实际有四个 8K 槽（$8000/$A000/$C000/$E000），phys 只带「页＋页内偏移」，
#  映射关系是运行时状态 ⇒ 本层能独立核的是「页内偏移必须逐位相同」＋「ra−2 落在程序窗口」，
#  不能拿奇偶快捷式（已发表的缺省两槽口径）去反解固定槽 $C000/$E000 的页。
def slot_logs(ph): return [0x8000 + sl * 0x2000 + (ph & 0x1FFF) for sl in range(4)]
def log_cands(log):
    if log is None or log < 0x8000 or log >= 0xC000: return []
    off = log & 0x1FFF
    return [b * 0x2000 + off for b in range(PAGES)]
# ── 本层自带的 6502 形态表（与 tools 那套 SPEC 读取各写一份，互不复制）────────
src = open(os.path.join(WS, "core", "cpu", "mos6502.js"), encoding="utf-8").read()
mm = re.search(r"const SPEC=`([\s\S]*?)`;", src)
assert mm, "取不到 SPEC 表"
SPEC = [t for t in mm.group(1).replace("\n", " ").split() if t]
assert len(SPEC) == 256, "SPEC 条目 %d≠256" % len(SPEC)
MN = [e.split(",")[0].lower() for e in SPEC]
MD = [e.split(",")[1] for e in SPEC]
def ln_of(op): return MDLEN.get(MD[op])
# ── ROM 镜像（走 gen 重建，不读二进制 ROM 文件）──────────────────────────────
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
def rb(ph): return ROM[(ph & 0x3ffff)]
def dec(ph):
    """独立解一条指令：返回 (长度, 助记符)。"""
    op = rb(ph); ln = ln_of(op)
    if ln is None: return None, MN[op]
    return ln, MN[op]

PINS, EVB, W, R, LD, LDA = {}, {}, {}, {}, {}, {}
for b in range(4):
    PINS[b] = load(os.path.join(RUN, "b%d.json" % b))
    EVB[b] = readl(os.path.join(RUN, "b%d.jsonl" % b))
    W[b] = [e for e in EVB[b] if e["t"] == "W"]
    R[b] = [e for e in EVB[b] if e["t"] == "R"]
    LD[b] = [e for e in W[b] if e["win"] and not e["rmwRead"]]      # 发布窗内有效装载
    LDA[b] = [e for e in W[b] if not e["rmwRead"]]                   # 全带有效装载（调用者表 n／vals／slots 用它）

# ── A 事件流自洽 ─────────────────────────────────────────────────────────────
Abad = []
for b in range(4):
    L, P = EVB[b], PINS[b]
    S = [e["s"] for e in L]
    if any(S[i] >= S[i + 1] for i in range(len(S) - 1)): Abad.append("带%d s 非严格单调" % b)
    if len(S) != P["seqMax"]: Abad.append("带%d 事件数 %d ≠ seqMax %d" % (b, len(S), P["seqMax"]))
    if len(W[b]) != P["seqWrites"]: Abad.append("带%d 写事件数 %d ≠ pin %d" % (b, len(W[b]), P["seqWrites"]))
    if len(R[b]) != P["routes"]["n"]: Abad.append("带%d 派发事件数 %d ≠ pin %d" % (b, len(R[b]), P["routes"]["n"]))
    sa = P["startAttrib"]
    if sa["unres"] or sa["ambig"]: Abad.append("带%d 起始 PC 回解不干净 unres=%d ambig=%d" % (b, sa["unres"], sa["ambig"]))
    # 发布窗标记只对写事件成立：派发行是「装载时刻的同槽最近派发」流水，本身不分窗
    for e in W[b]:
        if bool(e["win"]) != (e["f"] >= PINS[b]["from"]): Abad.append("带%d W 发布窗标记与帧号不合 f=%d win=%d" % (b, e["f"], e["win"])); break
    if sum(1 for e in W[b] if e["win"]) != P["writes"]["win"]: Abad.append("带%d 带内写事件现算与 pin 不合" % b)
    if len(LD[b]) != P["writes"]["winLd"]: Abad.append("带%d 有效装载现算 %d ≠ pin %d" % (b, len(LD[b]), P["writes"]["winLd"]))
    if sum(1 for e in LD[b] if e["low7"]) != P["writes"]["low7"]: Abad.append("带%d 低 7 变化现算与 pin 不合" % b)
chk(not Abad, "A 事件流不自洽：%s" % Abad[:5])
print("A 事件流：四带合计 %d 条（写 %d／派发 %d），s 全局严格单调，起始 PC 回解未解 %d／歧义 %d"
      % (sum(len(EVB[b]) for b in range(4)), sum(len(W[b]) for b in range(4)), sum(len(R[b]) for b in range(4)),
         sum(PINS[b]["startAttrib"]["unres"] for b in range(4)), sum(PINS[b]["startAttrib"]["ambig"] for b in range(4))))

# ── B★ 帧归属独立解码 ────────────────────────────────────────────────────────
Bbad = []; Bkind = Counter(); jsrN = 0; brN = 0; unresolved = Counter(); unresEx = []; slotHi = 0
unresEv = []
per_band_ld = 0
for b in range(4):
    for e in LD[b]:
        per_band_ld += 1
        ra = e["ra"]; kind = e["kind"]; cur = e["cur"]
        if ra < 0x8002:
            chk(kind == "noRa", "B★ 带%d f=%d 返回址 $%04x 不在窗口，工具却判成 %s" % (b, e["f"], ra, kind))
            unresolved["noRa"] += 1; unresEv.append((b, e["f"], e["site"], ra, e["sp"])); continue
        log = (ra - 2) & 0xFFFF
        cands = [p for p in log_cands(log) if rb(p) == 0x20]
        if cur is None or cur < 0:
            chk(kind in ("bankDrift", "noFrame", "noRa"),
                "B★ 带%d f=%d 当前映射解不出 phys，工具却判成 %s" % (b, e["f"], kind)); continue
        op = rb(cur)
        if log not in slot_logs(cur):
            Bbad.append("B★ 带%d f=%d %s 的页内偏移与 ra−2 不合：%s 槽候选 %s 都不含 ra−2=%04x"
                        % (b, e["f"], e["site"], H5(cur), " ".join("$%04x" % x for x in slot_logs(cur)), log)); continue
        if log >= 0xC000: slotHi += 1
        if op == 0x20:
            jsrN += 1; Bkind["jsr"] += 1
            chk(kind == "jsr", "B★ 带%d f=%d %s 实字节是 JSR，工具判成 %s" % (b, e["f"], H5(cur), kind))
            tgt = rb(cur + 1) | (rb(cur + 2) << 8)
            if tgt != e["tgt"]: Bbad.append("带%d f=%d %s 操作数拼出 %04x ≠ 工具目标 %s" % (b, e["f"], H5(cur), tgt, e["tgt"]))
            if e["sub"] not in ("sameRoutine", "siteInTarget", "targetInSite", "toTrampoline", "other"):
                Bbad.append("B★ 带%d %s 的 JSR 子类 %s 不在取值域" % (b, e["site"], e["sub"]))
        elif MN[op] in ("jmp", "jmpi"):
            ln = ln_of(op) or 3
            nop_, nmn = dec(cur + ln)
            if nmn == "rts":
                brN += 1; Bkind["bridge"] += 1
                chk(kind == "bridge", "B★ 带%d f=%d %s 是「%s+rts」人造帧，工具判成 %s" % (b, e["f"], H5(cur), MN[op], kind))
                if log < 0xC000:
                    chk(not cands, "B★ 带%d %s 判成人造帧，但全页扫描在逻辑 %04x 找到 JSR 拷贝 %s"
                        % (b, H5(cur), log, [H5(x) for x in cands]))
            else:
                unresolved["jmpNoRts"] += 1
                chk(kind == "jmpNoRts", "B★ 带%d %s 下一条是 %s 不是 rts，工具判成 %s" % (b, H5(cur), nmn, kind))
        elif cands:
            unresolved["bankDrift"] += 1
            chk(kind == "bankDrift", "B★ 带%d %s 当前页是 %s、别页有 JSR 拷贝，工具判成 %s" % (b, H5(cur), MN[op], kind))
        else:
            unresolved["noFrame"] += 1
            chk(kind == "noFrame", "B★ 带%d %s 当前页 %s 且全页无 JSR，工具判成 %s" % (b, H5(cur), MN[op], kind))
            unresEv.append((b, e["f"], e["site"], ra, e["sp"]))
chk(not Bbad, "B★ 帧归属独立解码不合：%s" % Bbad[:5])
chk(set(x[2] for x in unresEv) <= UNRES_SITES, "B★ 出现了未登记的『栈顶解释不了』站点：%s"
    % sorted({x[2] for x in unresEv} - UNRES_SITES)[:4])
chk(len(unresEv) == UNRES_N, "B★ 无法用 JSR／人造帧解释的帧 %d 笔 ≠ 本批登记值 %d 笔" % (len(unresEv), UNRES_N))
chk(jsrN > 0 and brN > 0, "B★ 零证人：jsr 帧 %d／人造帧 %d 必须都大于 0" % (jsrN, brN))

print("B★ 帧归属独立解码：带内有效装载 %d 笔全部归类；jsr 帧 %d（本层逐笔现算操作码＋页内偏移恒等，"
      "其中 ra−2 落在固定槽 $C000/$E000 的 %d 笔）、人造帧 %d（jmp/jmpi＋下一条 rts；枚举域 $8000-$BFFF 内"
      "另核「全 16 页该逻辑址无 JSR」）、栈顶解释不了 %d 笔（逐笔见 T5：全部落在 %s，机器理由见证据文 §5.4）"
      % (per_band_ld, jsrN, slotHi, brN, len(unresEv), " ".join(sorted(UNRES_SITES))))
print("B★·T5 栈顶解释不了的帧：%s" % " ".join("带%d f=%d %s ra=$%04x sp=%d" % x for x in unresEv))

# ── C★ 跨批口径恒等 ─────────────────────────────────────────────────────────
Cbad = []
for b in range(4):
    p66 = load(os.path.join(EV, "p5b66_pin_band%d.json" % b))
    p67 = load(os.path.join(EV, "p5b67_pin_band%d.json" % b))
    if len([e for e in W[b] if e["win"]]) != p66["byRange"]["t43"]:
        Cbad.append("带%d 带内写事件 %d ≠ P5b66 t43 %d" % (b, len([e for e in W[b] if e["win"]]), p66["byRange"]["t43"]))
    h = Counter(str(e["post"] & 0x7f) for e in W[b] if e["win"])
    if dict(h) != {k: v for k, v in p66["tagHist"].items()}: Cbad.append("带%d 写后低 7 直方图与 P5b66 tagHist 不合" % b)
    g = Counter(str(e["raw7"] & 0x7f) for e in R[b])
    if dict(g) != {k: v for k, v in p66["routeTagHist"].items()}: Cbad.append("带%d 派发低 7 直方图与 P5b66 routeTagHist 不合" % b)
    if len(R[b]) != sum(p66["routeTagHist"].values()): Cbad.append("带%d 派单笔数与 P5b66 不合" % b)
    if len(R[b]) != p67["routes"]: Cbad.append("带%d 派单笔数 %d ≠ P5b67 routes %d" % (b, len(R[b]), p67["routes"]))
    # 逐站口径：win（带内原始写）／winLd（有效装载）／rmwRead／低 7 变化边数
    mine = {}
    for e in W[b]:
        k = e["site"]; d = mine.setdefault(k, [0, 0, 0, 0])
        if e["win"]:
            d[0] += 1
            if e["rmwRead"]: d[2] += 1
            else: d[1] += 1
        if e["low7"] and not e["rmwRead"]: d[3] += 1   # ★第 4 栏与 P5b67 的 edges 同口径：不分发布窗
    their = {r["site"]: [r["win"], r["winLd"], r["rmwRead"], sum((r.get("edges") or {}).values())] for r in p67["siteRows"]}
    if set(mine) != set(their): Cbad.append("带%d 站点集合与 P5b67 不合（差 %s）" % (b, sorted(set(mine) ^ set(their))[:4]))
    for k in sorted(set(mine) & set(their)):
        if mine[k] != their[k]:
            Cbad.append("带%d %s 口径不合 本批 win/winLd/rmwRead/低7 = %s，P5b67 = %s" % (b, k, mine[k], their[k]))
chk(not Cbad, "C★ 跨批口径恒等不合：%s" % Cbad[:5])
print("C★ 跨批口径恒等：四带的带内写事件数、写后低 7 直方图、派发低 7 直方图与 P5b66 普查逐键相等；"
      "逐站 win/winLd/rmwRead/低 7 变化边数与 P5b67 逐站相等（%d 站次）"
      % sum(len({r["site"] for r in PINS[b]["siteRows"]}) for b in range(4)))

# ── D★ JSR 通道对账 ──────────────────────────────────────────────────────────
Dbad = []; Dnone = 0; Drec = 0
reason = ("noneShell", "noneRuns0", "noneNoRoster")
Dcls = [Counter() for _ in range(4)]; Dex = []
for b in range(4):
    for e in LD[b]:
        if e["kind"] != "jsr": continue
        if e["chanRec"]:
            Drec += 1
            if not e["rosN"]: Dbad.append("带%d f=%d %s 有 JSR 通道记录，名册里却没有 %s 这条已证 JSR 边界"
                                          % (b, e["f"], e["site"], H5(e["cur"])))
            continue
        Dnone += 1
        # ★三条互斥的机器理由（都由写事件当场判定：名册查找要问当时的 PRG 映射）
        if e["rosRun"]:
            Dbad.append("带%d f=%d %s 的 %s 可挂钩且当场已执行，JSR 通道却没有记录" % (b, e["f"], e["site"], H5(e["cur"])))
        elif e["rosN"] and not e["rosHook"]: Dcls[b]["noneShell"] += 1
        elif e["rosN"] and e["rosHook"]: Dcls[b]["noneRuns0"] += 1
        else: Dcls[b]["noneNoRoster"] += 1
        if len(Dex) < 8: Dex.append("带%d f=%d %s@%s" % (b, e["f"], e["site"], H5(e["cur"])))
    for k in reason:
        if Dcls[b][k] != PINS[b]["chan"][k]:
            Dbad.append("带%d 无记录理由 %s 现算 %d ≠ pin %d" % (b, k, Dcls[b][k], PINS[b]["chan"][k]))
    chk(PINS[b]["chan"]["noneHookable"] == 0, "D★ 带%d JSR 通道漏记且拷贝可挂钩：%d 笔" % (b, PINS[b]["chan"]["noneHookable"]))
chk(not Dbad, "D★ JSR 通道对账不合：%s" % Dbad[:5])
print("D★ JSR 通道对账（名册查找在写事件当场按当前映射做，不按逻辑址键）：jsr 帧中有独立执行记录 %d 笔；"
      "无记录 %d 笔全部给出机器理由并逐带与 pin 相等＝idiom 例程入口 shell %d 笔"
      "（shell 对入口 pc 走 gen(c) 不查 c.compiled，P5b67 §4.3 同一机理）＋当场那条 JSR 还没执行过 %d 笔"
      "＋该 phys 不是已证 JSR 边界（字节恰为 $20 的残留值）%d 笔；样本 %s"
      % (Drec, Dnone, sum(c["noneShell"] for c in Dcls), sum(c["noneRuns0"] for c in Dcls),
         sum(c["noneNoRoster"] for c in Dcls), " ".join(Dex[:6])))

# ── E★ 桥帧证人 ─────────────────────────────────────────────────────────────
Ebad = []; Ebr = 0; brSites = set(); brSitesBand = {}
for b in range(4):
    sset = set()
    for e in LD[b]:
        if e["kind"] != "bridge": continue
        Ebr += 1; brSites.add(e["site"]); sset.add(e["site"])
        f1 = e.get("f1")
        if not f1: Ebad.append("E★ 带%d f=%d %s 人造帧没有第 1 层" % (b, e["f"], e["site"])); continue
        if f1["kind"] != "jsr": Ebad.append("带%d f=%d %s 人造帧的第 1 层是 %s，不是 JSR" % (b, e["f"], e["site"], f1["kind"])); continue
        cur1 = f1["cur"]
        if cur1 is None or cur1 < 0 or rb(cur1) != 0x20:
            Ebad.append("E★ 带%d %s 人造帧的第 1 层 %s 实字节不是 JSR" % (b, e["site"], H5(cur1) if cur1 and cur1 >= 0 else "—")); continue
        if ((f1["ra"] - 2) & 0xFFFF) not in slot_logs(cur1):
            Ebad.append("E★ 带%d %s 人造帧第 1 层 %s 反解逻辑址与返回址不吻合" % (b, e["site"], H5(cur1)))
        if f1["key"] != e["key"].split("+bridge@")[0]:
            Ebad.append("带%d %s 人造帧键与第 1 层键不一致：%s" % (b, e["site"], e["key"]))
    brSitesBand[b] = sorted(sset)
    chk(sorted(PINS[b]["bridge"]["sites"]) == sorted(sset), "E★ 带%d 人造帧站点集合与 pin 不合" % b)
chk(not Ebad, "E★ 人造帧证人不合：%s" % Ebad[:5])
chk(Ebr > 0, "E★ 零证人：本批没抓到任何人造帧")
print("E★ 人造帧证人：%d 笔全部给出第 1 层 JSR 并逐笔过实字节解码；站集合 %s（逐带 %s）"
      % (Ebr, " ".join(sorted(brSites)), {b: brSitesBand[b] for b in range(4) if brSitesBand[b]}))

# ── F 影子栈对账 ────────────────────────────────────────────────────────────
Fbad = []
for b in range(4):
    cross = Counter()
    for e in LD[b]: cross["%s|%s" % (e["sh"], e["kind"])] += 1
    mine = {"eq": sum(v for k, v in cross.items() if k.startswith("eq|")),
            "ne": sum(v for k, v in cross.items() if k.startswith("ne|")),
            "nil": sum(v for k, v in cross.items() if k.startswith("nil|"))}
    for k in ("eq", "ne", "nil"):
        if mine[k] != PINS[b]["shadow"][k]: Fbad.append("F 带%d 影子栈 %s 现算 %d ≠ pin %d" % (b, k, mine[k], PINS[b]["shadow"][k]))
    chk(mine["ne"] == sum(1 for e in LD[b] if e["sh"] == "ne"), "F 带%d 影子栈 ne 计数不合" % b)
chk(not Fbad, "F 影子栈对账不合：%s" % Fbad[:5])
print("F 影子栈对账：eq %d／ne %d／nil %d（ne 主要落在人造帧与 idiom 入口 JSR 上，nil＝RTI 之后影子栈主动清空）；"
      "RTS 弹栈 %d 次遇到空栈 ⇒ 影子栈只作登记，不当证人"
      % (sum(PINS[b]["shadow"]["eq"] for b in range(4)), sum(PINS[b]["shadow"]["ne"] for b in range(4)),
         sum(PINS[b]["shadow"]["nil"] for b in range(4)), sum(PINS[b]["shadow"]["popEmpty"] for b in range(4))))

# ── G 调用者表可复算 ────────────────────────────────────────────────────────
Gbad = []; GsiteN = 0; GcallerN = 0
for b in range(4):
    mine = {}
    # ★口径照工具：n／vals／slots＝全带有效装载；win／low7＝发布窗内的有效装载
    for e in LDA[b]:
        d = mine.setdefault(e["site"], {}).setdefault(e["key"], {"n": 0, "win": 0, "low7": 0, "vals": {}, "slots": {}})
        d["n"] += 1; d["win"] += 1 if e["win"] else 0; d["low7"] += 1 if (e["win"] and e["low7"]) else 0
        d["vals"][str(e["post"])] = d["vals"].get(str(e["post"]), 0) + 1
        d["slots"][str(e["slot"])] = d["slots"].get(str(e["slot"]), 0) + 1
    for r in PINS[b]["siteRows"]:
        if r["site"] not in mine: continue
        tot = 0        # ★逐站归零：这栏是「本站调用者 Σ＝本站装载」，跨站累加会假红
        GsiteN += 1
        keys = {c["key"]: c for c in r["callers"]}
        if set(keys) != set(mine[r["site"]]):
            Gbad.append("带%d %s 调用者键集合不合（差 %s）" % (b, r["site"], sorted(set(keys) ^ set(mine[r["site"]]))[:3])); continue
        for k, c in keys.items():
            m0 = mine[r["site"]][k]; tot += c["win"]
            if (c["n"], c["win"], c["low7"]) != (m0["n"], m0["win"], m0["low7"]):
                Gbad.append("带%d %s×%s n/win/low7 不合 %s ≠ %s"
                            % (b, r["site"], k, (c["n"], c["win"], c["low7"]), (m0["n"], m0["win"], m0["low7"])))
            if {str(a): v for a, v in c["vals"].items()} != m0["vals"]:
                Gbad.append("带%d %s×%s 值直方图不合" % (b, r["site"], k))
            if {str(a): v for a, v in c["slots"].items()} != m0["slots"]:
                Gbad.append("带%d %s×%s 槽直方图不合" % (b, r["site"], k))
        if tot != sum(d["win"] for d in mine[r["site"]].values()):
            Gbad.append("带%d %s 调用者 Σ(win) ≠ 该站带内有效装载" % (b, r["site"]))
        if sum(c["n"] for c in keys.values()) != sum(d["n"] for d in mine[r["site"]].values()):
            Gbad.append("带%d %s 调用者 Σ(n) ≠ 该站全带有效装载" % (b, r["site"]))
    if sum(len(r["callers"]) for r in PINS[b]["siteRows"]) != sum(len(v) for v in mine.values()):
        Gbad.append("带%d 站点×调用者条目数不合" % b)
    GcallerN += sum(len(r["callers"]) for r in PINS[b]["siteRows"])
    if sum(g["win"] for g in PINS[b]["callerRows"]) != len(LD[b]):
        Gbad.append("带%d callerRows Σwin %d ≠ 带内有效装载 %d" % (b, sum(g["win"] for g in PINS[b]["callerRows"]), len(LD[b])))
    if sum(g["n"] for g in PINS[b]["callerRows"]) != len(LDA[b]):
        Gbad.append("带%d callerRows Σn %d ≠ 全带有效装载 %d" % (b, sum(g["n"] for g in PINS[b]["callerRows"]), len(LDA[b])))
chk(not Gbad, "G 调用者表不可复算：%s" % Gbad[:5])
chk(GsiteN > 0 and GcallerN > 0, "G★ 零证人：站次 %d／站×调用者条目 %d 必须都大于 0" % (GsiteN, GcallerN))
print("G 调用者表可复算：%d 站次、%d 条「站×调用者」的 n／low7／值／槽直方图与事件流逐笔现算相等，"
      "每站 Σ(调用者)＝该站有效装载" % (GsiteN, GcallerN))

# ── H 站点 ⊆ 两层名册 ∪ 别名 ────────────────────────────────────────────────
S51 = load(os.path.join(EV, "p5b51_static.json"))
ROSTER = {H5(w["ph"]) for w in S51["writers43"]}
ROSTER66 = set()
for b in range(4):
    ROSTER66 |= {r["site"] for r in load(os.path.join(EV, "p5b66_pin_band%d.json" % b))["siteRows"]}
obs = {r["site"] for b in range(4) for r in PINS[b]["siteRows"] if r["n"] > 0}
Hun = sorted(obs - ROSTER - ROSTER66 - ALIAS)
chk(not Hun, "H 观测写站越出两层名册∪别名：%s" % Hun[:6])
# 越出 p5b51 的站必须逐站给出机器理由：本层独立解出的静态基址不得是 $43，否则那是 p5b51 的真缺口
Hbad = []; only66 = sorted((obs - ROSTER) - ALIAS)
for site in only66:
    base = int(site[3:], 16); ln, mn = dec(base)
    if ln is None or mn not in ("sta", "stx", "sty", "inc", "dec", "asl", "lsr", "rol", "ror"):
        Hbad.append("%s 只有 P5b66 名册覆盖，但本层解出 %s，不是可落进族区的写形态" % (site, mn)); continue
    if ln == 2 and ROM[base + 1] == 0x43: Hbad.append("%s 静态基址＝$43，p5b51 名册本该收录 ⇒ 真缺口" % site)
    if ln == 3 and (ROM[base + 1] | (ROM[base + 2] << 8)) == 0x0043: Hbad.append("%s 静态基址＝$0043，p5b51 真缺口" % site)
chk(not Hbad, "H 越名册站的机器理由不合：%s" % Hbad[:4])
print("H 站点归属：四带观测写站 %d 站，全部落在 p5b51 静态名册（%d 站）∪ P5b66 已发表站点表（%d 站）∪ 别名（%d 站）内，UNPROVEN 0；"
      "其中 %d 站只有 P5b66 名册覆盖（本层逐站解出静态基址≠$43）"
      % (len(obs), len(ROSTER), len(ROSTER66), len(ALIAS), len(only66)))

# ── I ambient route 对账 ────────────────────────────────────────────────────
Ibad = []; Inull = 0; Iok = 0; IslotNe = 0
for b in range(4):
    lastByX = {}
    seen = sorted(EVB[b], key=lambda e: e["s"])
    for e in seen:
        if e["t"] == "R": lastByX[e["x"]] = e; continue
        if e["t"] != "W" or not e["win"] or e["rmwRead"]: continue
        ref = lastByX.get(e["slot"])
        rt = e.get("rt")
        if ref is None:
            if rt is not None: Ibad.append("带%d f=%d %s 登记了 ambient route，但事件流此前没有该槽派发" % (b, e["f"], e["site"]))
            else: Inull += 1
            continue
        if rt is None: Ibad.append("带%d f=%d %s 的 ambient route 丢了（此前有 s=%d 的派发）" % (b, e["f"], e["site"], ref["s"])); continue
        for fld in ("s", "f", "raw7", "tgt", "handler"):
            if rt.get(fld) != ref.get(fld):
                Ibad.append("带%d f=%d %s 的 ambient route 字段 %s 不合（登记 %s vs 现算 %s）"
                            % (b, e["f"], e["site"], fld, rt.get(fld), ref.get(fld))); break
        else:
            Iok += 1
            if ref["slot"] != ref["x"]: IslotNe += 1
chk(not Ibad, "I ambient route 对账不合：%s" % Ibad[:5])
chk(Iok > 0, "I★ 零证人：ambient route 一笔都没核")
print("I ambient route 对账：%d 笔装载登记的「同槽最近一次派发」与事件流独立重算逐字段相等；"
      "此前无派发的装载 %d 笔（rt=null，单列）；派发记录里 slot≠X 的 %d 笔"
      % (Iok, Inull, IslotNe))

print("FAIL=%s" % ([str(x) for x in fails] if fails else "[]"))
sys.exit(1 if fails else 0)
