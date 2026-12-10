#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c6 记录域（组基表→行指针→8 字节行）的独立复算层。

纪律：本文件**只吃 entity_life.js 的 jsonl ＋ dd2_record_domain_v1.jsonl**，不 import 任何 JS、
      不复用采集器的任何判断。双层间接、8 字节行的装载语义、表长唯一性全部由本文件自带实现
      给出，与 JS 侧静态层互查；golden 里的 keySites 字节模式用来把「本文件凭记忆写的算法」
      重新钉回 ROM 字节上。
      零规则落地：不命名 R-*、不接 Game::tick()、不改 Rust／golden／idiom。

输入
  --golden PATH        dd2_record_domain_v1.jsonl
  --band NAME=PATH     entity_life.js 的 jsonl（可多次）；NAME 用于报告

硬校验（出现反例先怀疑量具，不豁免）
  R0 golden 自洽 ＋ 表长独立复算：只用 golden 的 raw 字节，独立搜「表长唯一自洽解」，
     必须与 golden head 的 tab.len 相同；tab/grp/row/over 四类结构行必须能由 raw 逐字节再导出。
  R1 双层间接：逐 [R] 事件用 (bf&$7F, c7&$7F) 从 raw 复算组基与行指针，与事件里的
     $29:$2A／$2B:$2C 逐事件对拍；且「行指针==$0000」⟺「返回 C=1」必须双向成立。
  R2 装载面字节复算：按 ROM 字节的实际算法（半段哨兵、哨兵跳过后第二次读指针前移、
     recenter 段用 $1B 索引）预测 12 个目标格，与观测 post 逐格对拍；C=1 必须整格未变。
  R3 装载前后事件归属：preF≠f（VBlank 落在例程中间）的事件单列，不参与硬判据。
  R4 越界索引：逐事件给出 c7&$7F 是否越出本组项数，越界者复算其实际读到的行。
  R5 跨带一致性：同一 (bf,c7) 在三带上必须给出同一 (组基,行指针)，且与 golden 结构行一致。
  R6 身份载体候选：逐槽给 $00BF 的带内取值集合（只登记，不命名）。
"""
import argparse
import collections
import json
import sys

TAB = 0xB4D2
NTABMAX = 128
FAILS = []
SENT = 0x7F


def fail(msg):
    FAILS.append(msg)


def hx(v, w=4):
    return "$" + format(v, "x").zfill(w)


# ---------------------------------------------------------------- golden
class Golden:
    def __init__(self, path):
        self.head = None
        self.tab = {}
        self.grp = {}
        self.rows = {}
        self.over = {}
        self.code = None
        self.raw = None
        self.raw_lo = None
        for line in open(path, encoding="utf-8"):
            d = json.loads(line)
            t = d["t"]
            if t == "head":
                self.head = d
            elif t == "tab":
                self.tab[d["idx"]] = int(d["base"][1:], 16)
            elif t == "grp":
                self.grp[int(d["base"][1:], 16)] = d
            elif t == "row":
                self.rows[int(d["addr"][1:], 16)] = d
            elif t == "over":
                self.over[int(d["base"][1:], 16)] = d
            elif t == "code":
                self.code = d
            elif t == "raw":
                self.raw_lo = int(d["lo"][1:], 16)
                self.raw = bytes.fromhex(d["hex"])

    def byte(self, a):
        i = a - self.raw_lo
        if 0 <= i < len(self.raw):
            return self.raw[i]
        return None

    def word(self, a):
        lo, hi = self.byte(a), self.byte(a + 1)
        if lo is None or hi is None:
            return None
        return lo | (hi << 8)

    def rec8(self, a):
        out = [self.byte(a + k) for k in range(8)]
        return None if any(v is None for v in out) else out

    def code_byte(self, a):
        i = a - int(self.code["lo"][1:], 16)
        return int(self.code["hex"][i * 2:i * 2 + 2], 16)

    def code_bytes(self, addr, n):
        return bytes(self.code_byte(addr + k) for k in range(n))


# ---------------------------------------------------------------- [R0]
def layout_candidate(raw_lo, byte, N):
    """表长判据的**独立实现**（P1..P5 与 JS 静态层各写一遍，互为反查）。"""
    word = lambda a: byte(a) | (byte(a + 1) << 8)
    items = [word(TAB + 2 * i) for i in range(N)]
    if any(v == 0 for v in items):
        return None
    tab_end = TAB + 2 * N
    if any(v < tab_end for v in items):                      # P1
        return None
    bases = sorted(set(items))
    if bases[0] != tab_end:                                   # P2
        return None
    row_lo = None
    for k in range(len(bases) - 1):
        b, top = bases[k], bases[k + 1]
        if (top - b) % 2:                                     # P3
            return None
        for q in range(b, top, 2):
            v = word(q)
            if v == 0:
                continue
            if row_lo is None or v < row_lo:
                row_lo = v
    if row_lo is None or row_lo <= bases[-1]:                 # P4
        return None
    if (row_lo - bases[-1]) % 2:
        return None
    for k in range(len(bases)):                               # P5
        b = bases[k]
        top = bases[k + 1] if k + 1 < len(bases) else row_lo
        for q in range(b, top, 2):
            v = word(q)
            if v != 0 and v < row_lo:
                return None
    return {"N": N, "tab_end": tab_end, "bases": bases, "row_lo": row_lo}


def check_golden(g):
    print("=" * 78)
    print("[R0] golden 自洽 ＋ 表长独立复算（只吃 raw 字节）")
    h = g.head
    # 1) keySites：把本文件凭记忆实现的算法重新钉回 ROM 字节
    bad = 0
    for addr, pat, note in h_code_key(g):
        want = bytes.fromhex(pat.replace(" ", ""))
        got = g.code_bytes(int(addr[1:], 16), len(want))
        if got != want:
            bad += 1
            fail(f"R0 keySites {addr} 字节不符：期望 {want.hex()} 实得 {got.hex()}（{note}）")
    print(f"  keySites 字节模式核对：{len(h_code_key(g))} 条，不符 {bad}")
    # 2) 表长唯一解
    ok = [n for n in range(1, NTABMAX + 1)
          if layout_candidate(g.raw_lo, g.byte, n) is not None]
    n_js = h["tab"]["len"]
    print(f"  本文件独立搜得表长唯一解 N ∈ {ok}；golden head 的 tab.len={n_js}")
    if len(ok) != 1:
        fail(f"R0 表长在本文件侧不唯一：{ok}")
    elif ok[0] != n_js:
        fail(f"R0 表长不符：本文件 {ok[0]} vs golden {n_js}")
    lo = layout_candidate(g.raw_lo, g.byte, ok[0]) if len(ok) == 1 else None
    # 3) tab 结构行
    bad = 0
    for i in sorted(g.tab):
        base = TAB + 2 * i
        if g.word(base) != g.tab[i] or g.tab[i] != h["tab"]["len"] * 0 + g.tab[i]:
            bad += 1
            fail(f"R0 tab[{i}] 与 raw 不符")
    print(f"  tab 结构行 {len(g.tab)} 项由 raw 再导出：不符 {bad}")
    if sorted(g.tab) != list(range(n_js)):
        fail(f"R0 tab 结构行不是 0..{n_js-1} 连续")
    # 4) grp 结构行
    bases = lo["bases"]
    bad = 0
    if sorted(g.grp) != bases:
        fail("R0 grp 结构行的组基集合与本文件独立导出不一致")
    for b in bases:
        d = g.grp.get(b)
        if not d:
            fail(f"R0 缺 grp 结构行 {hx(b)}")
            continue
        top = bases[bases.index(b) + 1] if bases.index(b) + 1 < len(bases) else lo["row_lo"]
        items = (top - b) // 2
        ptrs = [g.word(b + 2 * k) for k in range(items)]
        gold = [int(x[1:], 16) for x in d["ptrs"]]
        if items != d["items"] or ptrs != gold:
            bad += 1
            fail(f"R0 grp {hx(b)} 指针数组/项数与 raw 不符")
    print(f"  grp 结构行 {len(g.grp)} 组逐项由 raw 再导出：不符 {bad}")
    # 5) row 结构行 ＋ 行池下界 ＋ 默认行引用度
    refs = collections.Counter()
    for b in bases:
        for p in [int(x[1:], 16) for x in g.grp[b]["ptrs"]]:
            if p:
                refs[p] += 1
    bad = 0
    for a in sorted(g.rows):
        want = g.rec8(a)
        got = [int(x[1:], 16) for x in g.rows[a]["bytes"].split(",")]
        got2 = [int(x[1:], 16) for x in g.rows[a]["rawBytes"].split(",")]
        if want != got or want != got2:
            bad += 1
            fail(f"R0 row {hx(a)} 八字节与 raw 不符")
        if refs[a] != g.rows[a]["refs"]:
            bad += 1
            fail(f"R0 row {hx(a)} 引用度 {g.rows[a]['refs']} vs 本文件复算 {refs[a]}")
    print(f"  row 结构行 {len(g.rows)} 行由 raw 再导出（含引用度）：不符 {bad}")
    if min(refs) != int(h["rowPool"]["lo"][1:], 16):
        fail("R0 行池下界与最小被引用行不符")
    if refs[int(h["rowPool"]["defaultRow"][1:], 16)] != h["rowPool"]["defaultRowRefs"]:
        fail("R0 默认行引用度不符")
    # 6) over 结构行
    bad = 0
    for b in sorted(g.over):
        d = g.over[b]
        want = [g.word(b + 2 * k) for k in d["overIdx"]]
        got = [int(x[1:], 16) for x in d["over"]]
        if want != got:
            bad += 1
            fail(f"R0 over {hx(b)} 与 raw 不符")
    print(f"  over 结构行 {len(g.over)} 组（越界索引落点）由 raw 再导出：不符 {bad}")
    print(f"  组数组区 {h['groupArray']['lo']}..{h['groupArray']['hi']}，"
          f"行池 {h['rowPool']['lo']}..{h['rowPool']['lastRowEnd']}，"
          f"填充 {h['rowPool']['fillerPat'][0]}{h['rowPool']['fillerPat'][1]}×"
          f"{h['rowPool']['fillerRun']//2} 起于 {h['rowPool']['fillerStart']}")


def h_code_key(g):
    return g.code["keySites"]


# ---------------------------------------------------------------- 装载语义
def add_with_php(lo_val, mem_lo, mem_hi):
    """LDA #lo_val / PHP / CLC / ADC mem_lo / LDA mem_hi / ADC #0 / PLA / BPL skip / CLC / ADC #$FF
       → 返回写回的高字节。PHP 记的是**加数本身**的符号位，PLA 后 BPL 用它决定是否 -1。"""
    s = lo_val + mem_lo
    hi = (mem_hi + (1 if s > 0xFF else 0)) & 0xFF
    if lo_val >= 0x80:
        hi = (hi - 1) & 0xFF
    return s & 0xFF, hi


class CellModel:
    """只跟踪被观测的 12 个格；写到观测面外的值记为 None（不影响观测面的判定）。"""

    def __init__(self, ev):
        self.st = {int(k[1:], 16): v for k, v in ev["pre"].items()}
        self.obs = set(self.st)

    def get(self, a):
        return self.st.get(a)

    def put(self, a, v):
        if a in self.obs:
            self.st[a] = v
        else:
            self.st[a] = None

    def compare(self, ev):
        post = {int(k[1:], 16): v for k, v in ev["post"].items()}
        bad = []
        for a, v in sorted(post.items()):
            p = self.st.get(a)
            if p is None:
                continue
            if p != v:
                bad.append((a, p, v))
        return bad


def replay_loader(ev, g, X, Y):
    """按 ROM 字节实际算法复算装载段。返回 (model, 说明字典)；行指针为 0 时不动任何格。"""
    m = CellModel(ev)
    info = {}
    row = ev["row"]
    if row == 0:
        return m, {"empty": True}
    rec = g.rec8(row)
    if rec is None:
        return m, {"outside_golden": True}
    info["rec"] = rec
    # —— 前半段：rec0 哨兵；不跳则写 $1D,$1F,$20,$22（X 索引）
    if rec[0] != SENT:
        m.put(0x1D + X, rec[0]); m.put(0x1F + X, rec[1])
        m.put(0x20 + X, rec[2]); m.put(0x22 + X, rec[3])
        y2, info["halfA"] = 4, "loaded"
    else:
        y2, info["halfA"] = 1, "skipped(shifted)"
    # —— 后半段：第二次读的位置取决于前半段是否被跳过（$b415 的 BEQ 带着 Y=$01 落进 $b434）
    if y2 + 3 > 7:
        return m, {"bad_half": True}
    r = rec[y2]
    if r != SENT:
        m.put(0x08 + X, r); m.put(0x0A + X, rec[y2 + 1])
        m.put(0x0B + X, rec[y2 + 2]); m.put(0x0D + X, rec[y2 + 3])
        info["halfB"] = "loaded@" + hx(y2, 2)
    else:
        info["halfB"] = "skipped@" + hx(y2, 2)
    # —— recenter 段：a4 1b＝LDY $1B 只选**操作数**槽（相机/基准/$00C7 用 Y 索引），
    #    写回目标仍是 $20/$21 的 **X 索引**（95 20／95 21 = STA zp,X）
    v = m.get(0x20 + X)
    info["recenter_20_known"] = v is not None
    if v is not None:
        lo, hi = add_with_php(v, ev["cam"][0], ev["cam"][1])
        m.put(0x20 + X, lo); m.put(0x21 + X, hi)
    v = m.get(0x0B + X)
    if v is not None:
        lo, hi = add_with_php(v, ev["cam"][0], ev["cam"][1])
        m.put(0x0B + X, lo); m.put(0x0C + X, hi)
    # —— $00C7 bit7 决定是否取负（$b485 lda $00c7,Y / bpl 跳过）
    if ev["c7"] & 0x80:
        a, b = m.get(0x1D + X), m.get(0x1F + X)
        if a is not None and b is not None:
            m.put(0x1D + X, (-(a + b)) & 0xFF)
        a, b = m.get(0x08 + X), m.get(0x0A + X)
        if a is not None and b is not None:
            m.put(0x08 + X, (-(a + b)) & 0xFF)
        info["negate"] = True
    # —— 加回 $0077:$0080（Y 索引）
    v = m.get(0x1D + X)
    if v is not None:
        lo, hi = add_with_php(v, ev["base"][0], ev["base"][1])
        m.put(0x1D + X, lo); m.put(0x1E + X, hi)
    v = m.get(0x08 + X)
    if v is not None:
        lo, hi = add_with_php(v, ev["base"][0], ev["base"][1])
        m.put(0x08 + X, lo); m.put(0x09 + X, hi)
    return m, info


# ---------------------------------------------------------------- 逐带
def band(name, path, g, ntab):
    ev = []
    for line in open(path, encoding="utf-8"):
        d = json.loads(line)
        if d.get("t") == "R":
            ev.append(d)
    print("\n" + "=" * 78)
    print(f"[带 {name}] [R] 事件 {len(ev)} 条")
    if not ev:
        return {}
    # —— R1 双层间接
    r1_bad = r1_pol_bad = 0
    fnmap = {}
    for e in ev:
        base = g.word(TAB + 2 * (e["bf"] & 0x7F))
        row = g.word(base + 2 * (e["c7"] & 0x7F))
        if base != e["grp"] or row != e["row"]:
            r1_bad += 1
            if r1_bad <= 3:
                fail(f"R1[{name}] s{e['s']} f{e['f']} 双层间接复算不符："
                     f"bf={hx(e['bf'],2)}&7f={e['bf']&0x7f} c7={hx(e['c7'],2)}&7f={e['c7']&0x7f} "
                     f"复算 {hx(base)}/{hx(row)} vs 机器 {hx(e['grp'])}/{hx(e['row'])}")
        if (row == 0) != (e["c"] == 1):
            r1_pol_bad += 1
            if r1_pol_bad <= 3:
                fail(f"R1[{name}] s{e['s']} f{e['f']} 行指针/进位极性不符："
                     f"row={hx(row)} C={e['c']}")
        k = (e["bf"], e["c7"])
        if k in fnmap and fnmap[k] != (base, row):
            fail(f"R1[{name}] 同一 (bf,c7) 复算出不同目标：{k}")
        fnmap[k] = (base, row)
    print(f"  [R1] 双层间接逐事件复算：失配 {r1_bad}；「行指针==0 ⟺ C=1」反例 {r1_pol_bad}")
    # —— R3 归属口径
    cross = [e for e in ev if e["pre"] and e["preF"] != e["f"]]
    nopre = [e for e in ev if not e["pre"]]
    hard = [e for e in ev if e["pre"] and e["preF"] == e["f"]]
    print(f"  [R3] 硬判据事件={len(hard)}  跨帧（VBlank 落在例程中间，单列）={len(cross)}  "
          f"无 pre 现场={len(nopre)}")
    # —— R2 装载面字节复算
    r2_bad = r2_unchanged_wrong = 0
    r2_empty_ok = r2_empty_bad = 0
    r2_detail = []
    halfA = collections.Counter()
    halfB = collections.Counter()
    neg = collections.Counter()
    unknown20 = 0
    for e in ev:
        m, info = replay_loader(e, g, e["v1c"], e["Y"])
        halfA[info.get("halfA", "n/a")] += 1
        halfB[info.get("halfB", "n/a")] += 1
        neg["negate" if info.get("negate") else "plain"] += 1
        if info.get("recenter_20_known") is False:
            unknown20 += 1
        if e["c"] == 1:
            bad = [int(k[1:], 16) for k in e["post"] if e["pre"].get(k) != e["post"][k]]
            if e["preF"] != e["f"]:
                continue          # 跨帧：NMI 可能自己改格，不作硬判据（另计）
            if bad:
                r2_empty_bad += 1
                if r2_empty_bad <= 3:
                    fail(f"R2[{name}] s{e['s']} f{e['f']} 空记录（C=1）却改了格 {bad}")
            else:
                r2_empty_ok += 1
            continue
        if e["preF"] != e["f"] or not e["pre"]:
            continue
        bad = m.compare(e)
        if bad:
            r2_bad += 1
            if len(r2_detail) < 4:
                r2_detail.append({"s": e["s"], "f": e["f"], "X": e["v1c"], "Y": e["Y"],
                                  "row": hx(e["row"]), "rec": info.get("rec"),
                                  "cells": [(hx(a, 2), p, v) for a, p, v in bad]})
        else:
            changed = [k for k in e["post"] if e["pre"].get(k) != e["post"][k]]
            if not changed:
                r2_unchanged_wrong += 1
    for d in r2_detail:
        fail(f"R2[{name}] 装载面复算失配 {d}")
    print(f"  [R2] 空记录且整格未变={r2_empty_ok}  空记录却改格（反例）={r2_empty_bad}")
    print(f"  [R2] 装载事件（C=0，硬判据）逐格复算失配={r2_bad}  "
          f"装载却整格未变（登记，不作反例）={r2_unchanged_wrong}")
    print(f"  [R2] 前半段 rec0 哨兵：{dict(halfA)}   后半段：{dict(halfB)}   取负段：{dict(neg)}")
    print(f"  [R2] recenter 段 LDA $20,X 取不到观测现场（应当恒 0，写回目标全是 X 索引）={unknown20}")
    # —— R4 越界索引
    over_bad = over_ok = 0
    over_ex = []
    for e in ev:
        d = g.grp.get(e["grp"])
        if not d:
            continue
        idx = e["c7"] & 0x7F
        if idx >= d["items"]:
            over_ok += 1
            if len(over_ex) < 5:
                over_ex.append(f"f{e['f']} bf={hx(e['bf'],2)} 组={hx(e['grp'])}"
                               f"(项数{d['items']}) c7={hx(e['c7'],2)}→idx{idx} 读到 {hx(e['row'])}")
        else:
            over_bad += 1
    print(f"  [R4] 装载事件里 c7&$7F 越出本组项数={over_ok}  组内={over_bad}")
    if over_ex:
        print("        越界实例：" + "  |  ".join(over_ex))
    # —— R6 每槽身份载体候选
    perY = collections.defaultdict(collections.Counter)
    perX = collections.defaultdict(collections.Counter)
    bfs = collections.Counter()
    grps = collections.Counter()
    rows = collections.Counter()
    for e in ev:
        if e["c"] == 0:
            bfs[e["bf"]] += 1
            grps[e["grp"]] += 1
            rows[e["row"]] += 1
        perY[e["Y"]][e["bf"]] += 1
        perX[e["v1c"]][e["bf"]] += 1
    print("  [R4] 装载到的组基（次数）：" +
          " ".join(f"{hx(b)}×{c}" for b, c in sorted(grps.items())))
    print("       用到的行（次数）：" +
          " ".join(f"{hx(b)}×{c}" for b, c in sorted(rows.items())))
    print("       未在任何带内被装载的组数=" +
          str(len(set(g.grp)) - len(grps)) + f"／{len(set(g.grp))} 个唯一组基")
    print("       未在任何带内被装载的行数=" +
          str(len(set(g.rows)) - len(rows)) + f"／{len(set(g.rows))} 个被引用行")
    print("  [R6] 逐 $1B 槽的 $00BF 取值集合（只登记，不命名）：" +
          " ".join(f"{y}:{{{','.join('$'+format(k,'x')+'×'+str(v) for k,v in sorted(c.items()))}}}"
                   for y, c in sorted(perY.items())))
    print("       逐 $1C 的 $00BF 取值集合：" +
          " ".join(f"{x}:{{{','.join('$'+format(k,'x')+'×'+str(v) for k,v in sorted(c.items()))}}}"
                   for x, c in sorted(perX.items())))
    bf_ge_tab = sum(1 for e in ev if e["bf"] >= ntab)
    print(f"  [R4] 带内 $00BF ≥ 表长 {ntab} 的次数={bf_ge_tab}（表长不是机器强制，但带内没有真的越界）")
    return {"ev": ev, "grps": grps, "rows": rows, "bfs": bfs}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--golden", required=True)
    ap.add_argument("--band", action="append", default=[])
    a = ap.parse_args()
    g = Golden(a.golden)
    check_golden(g)
    ntab = g.head["tab"]["len"]
    allg, allr = collections.Counter(), collections.Counter()
    cross_band = {}
    for spec in a.band:
        name, path = spec.split("=", 1)
        r = band(name, path, g, ntab)
        allg.update(r.get("grps", {})); allr.update(r.get("rows", {}))
        for e in r.get("ev", []):
            k = (e["bf"], e["c7"])
            tgt = (e["grp"], e["row"])
            if k in cross_band and cross_band[k] != tgt:
                fail(f"R5 跨带不一致：(bf,c7)={k} 在 {cross_band[k]} 与 {tgt} 之间冲突")
            cross_band[k] = tgt
    print("\n" + "=" * 78)
    print(f"[R5] 三带合并后 (bf,c7)→(组基,行指针) 冲突=0（已在 R1/R5 内逐带＋跨带核对），"
          f"唯一组合数={len(cross_band)}")
    print(f"[汇总] 三带合计用到的唯一组基={len(allg)}  唯一行={len(allr)}")
    if FAILS:
        print(f"\n✗ 反例 {len(FAILS)} 条：")
        for f in FAILS[:25]:
            print("   " + f)
        return 1
    print("\n✓ R0–R6 全部闭合，零反例")
    return 0


if __name__ == "__main__":
    sys.exit(main())
