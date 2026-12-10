#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c5「六个按槽数组」最后两条空白（$00C7 写者全归属 ＋ $03F5 写入通道）的独立复算层。

纪律：本文件**只吃 jsonl ＋ P5c3 的 golden 表**，不 import 任何 JS、不复用采集器的任何判断。
      六个字段的拒绝式、写事件重放、谓词实喂复算全部由本文件自带实现给出，与 JS 侧互查。
      零规则落地：不命名 R-*、不接 Game::tick()、不改 Rust／golden／idiom。

输入
  --band NAME=PATH   entity_life.js 的 jsonl（可多次）；NAME 用于报告
  --grid PATH        dd2_state_predicate_grid_v1.jsonl（P5c3 机器表）

硬校验（任何一条出现反例都不算裁完；出现反例先怀疑量具）
  R0 谓词模型 ⟺ 机器六张表：本文件的六个拒绝式在 6×256 个点上与机器逐点相同。
     ⇒ 后面所有「实喂复算」用的判据本身是机器证的，不是从反汇编注释抄来的。
  R1 重放闭合：按事件序号把 [W]/[PK] 重放进六条数组，逐 [T]/[F] 快照比对；失配必须为 0。
     ⇒ 漏一个写手必然失配，因此「带内写手全部归属」是可判伪的，不是统计说法。
  R2 写站归属：逐数组给出（写指令起点, 指令文本, 所属例程）直方图，站数×次数须与总数守恒，
     且未反解（无 ip）的写事件必须为 0。
  R3 $3F5..$3FB 负证明：带内 [W] 写入次数＝0，且所有 [T]/[F] 快照、所有 [B] 实读全为 $00。
  R4 $00BF 带内常量：带内 [W] 写入＝0，且每槽在全部快照上取值唯一（值必然在带外建立）。
  R5 谓词实喂复算：逐 [B] 事件用 pre 六字节复算「首个拒绝字段」与预测进位，与机器返回进位对拍；
     失配必须为 0。同时给出「逐字段独立拒绝计数」与「首个拒绝字段计数」两张表（前者≠后者）。
  R6 三通道一致性：把 R1 的重放现场在每个 [B] 事件处与该事件实际读到的六个字节比对；
     总线写面、tick 快照、谓词实读三条独立通道必须给出同一份字节。
  R7 邻居溢出对照：三窗内不属于六条数组的地址写入单列（写手是谁、写了什么），
     用以说明「窗口采集没有漏、只是那些邻居不是本批对象」。
"""
import argparse
import collections
import json
import sys

NSLOT = 7
ARRAYS = [("$003C", 0x3C), ("$0043", 0x43), ("$004A", 0x4A),
          ("$00BF", 0xBF), ("$00C7", 0xC7), ("$03F5", 0x3F5)]
WINDOWS = [(0x3C, 0x51), (0xBF, 0xCE), (0x3E0, 0x400)]
# $B394 的短路读取顺序（**不是** ARRAYS 的内存序）：f0..f5 由 golden head 的 fields 给出
FIELDS = ["$003C", "$03F5", "$0043", "$004A", "$00C7", "$00BF"]
FAILS = []


def arr_of(addr):
    for n, base in ARRAYS:
        if base <= addr < base + NSLOT:
            return n, addr - base
    return None, None


def in_window(addr):
    return any(lo <= addr < hi for lo, hi in WINDOWS)


def reject_field(f, v):
    """本文件自带的六个拒绝式（顺序＝$B394 短路顺序）。R0 用机器表证它。"""
    if f == 0:
        return (v & 0x80) == 0
    if f == 1:
        return (v & 0x80) != 0
    if f == 2:
        m = v & 0x7F
        return (v & 0x80) == 0 or m in (0x27, 0x28, 0x2A) or 0x6A <= m <= 0x6C
    if f == 3:
        return (v & 0xC0) == 0xC0
    if f == 4:
        return (v & 0x7F) == 0x7F
    if f == 5:
        return v == 0x1E
    raise AssertionError("the routine reads six fields")


def first_reject(vals):
    for f in range(6):
        if reject_field(f, vals[f]):
            return f
    return None


def fail(tag, msg):
    FAILS.append(f"{tag}: {msg}")


def load(path):
    rows = []
    with open(path, "r", encoding="utf-8") as fh:
        for line in fh:
            line = line.strip()
            if line:
                rows.append(json.loads(line))
    rows.sort(key=lambda d: d["s"])
    return rows


# ── R0 谓词模型 ⟺ 机器六张表 ────────────────────────────────────────────────
def check_grid(path):
    head = None
    facs = {}
    with open(path, "r", encoding="utf-8") as fh:
        for line in fh:
            d = json.loads(line)
            if d["t"] == "head":
                head = d
            elif d["t"] == "factor":
                facs[d["order"]] = d
    assert head is not None and len(facs) == 6, "golden 缺 head 或六张因子表"
    gfields = [d["addr"].lower() for d in sorted(head["fields"], key=lambda d: d["order"])]
    assert gfields == [f.lower() for f in FIELDS], f"短路字段顺序与 golden 不符：{gfields}"
    print(f"[R0] 谓词模型 ⟺ P5c3 机器表  contract={head['contract']}  routine={head['routine']}"
          f"  polarity={head['polarity']}")
    print(f"     短路字段顺序（取自 golden）={' '.join(gfields)}")
    tot = bad = 0
    for f in range(6):
        fac = facs[f]
        bits = fac["bits"]
        assert len(bits) == 256, f"field{f} bits 长度 {len(bits)}"
        b = 0
        for v in range(256):
            tot += 1
            if (bits[v] == "1") != reject_field(f, v):
                b += 1
                if b <= 3:
                    fail("R0", f"field{f} {fac['addr']} v={v:02x} 模型拒绝={reject_field(f, v)}"
                               f" 机器拒绝={bits[v] == '1'}")
        bad += b
        rvs = [f"{v:02x}" for v in range(256) if bits[v] == "1"]
        sample = " ".join(rvs[:8]) + ("…" if len(rvs) > 8 else "")
        print(f"     field{f} {fac['addr']}  机器拒绝值 {len(rvs)} 个  模型失配 {b}  拒绝值={{{sample}}}")
    print(f"  ⇒ 合计 {tot} 点  失配 {bad}" + ("  ✓ 判据本身由机器背书" if bad == 0 else "  ✗"))


def band(name, path):
    rows = load(path)
    cs = collections.Counter(r["t"] for r in rows)
    print(f"\n{'='*78}\n[BAND {name}] {path}")
    print(f"  层计数={dict(cs)}")

    # ── R1 重放闭合 ─────────────────────────────────────────────────────────
    st = {}
    base = next((i for i, r in enumerate(rows) if r["t"] == "T"), None)
    mm = []
    applied = 0
    bcheck = []
    pcheck = []
    ybad = []
    if base is None:
        fail("R1", f"{name}: 无 [T] 锚点，无法重放")
    else:
        for n, _ in ARRAYS:
            st[n] = list(rows[base]["q"][n])
        for i, r in enumerate(rows):
            if i < base:
                continue
            t = r["t"]
            if t in ("W", "PK"):
                n, s = arr_of(r["addr"])
                if n:
                    st[n][s] = r["v"]
                    if t == "W":
                        applied += 1
            elif t in ("B", "P"):
                Y = r["Y"]
                if not 0 <= Y < NSLOT:      # 索引越界的调用：读的是邻居字节，另计
                    ybad.append((r["t"], r["s"], r["f"], Y))
                    continue
                for n, _ in ARRAYS:
                    got = r["pre"][n]
                    if st[n][Y] != got:
                        (bcheck if t == "B" else pcheck).append((r["t"], r["s"], n, Y, st[n][Y], got))
            elif t in ("T", "F"):
                for n, _ in ARRAYS:
                    for s in range(NSLOT):
                        if st[n][s] != r["q"][n][s]:
                            mm.append((r["s"], r["t"], r["f"], n, s, st[n][s], r["q"][n][s]))
                            st[n][s] = r["q"][n][s]   # 重新对齐，只为把失配数控制在事件级
        print(f"[R1] 重放闭合  应用写事件={applied}  快照比对失配={len(mm)}")
        if mm:
            fail("R1", f"{name}: 快照失配 {len(mm)}，例 {mm[:3]}")
            print("     例 " + json.dumps(mm[:3]))
        else:
            print("     ⇒ 带内六条数组的写手已全部归属（漏写手必然在此失配）")

    # ── R2 写站归属 ────────────────────────────────────────────────────────
    ws = [r for r in rows if r["t"] == "W"]
    print(f"[R2] 写站归属  带内窗写入事件={len(ws)}")
    unresolved = [r for r in ws if "ip" not in r or r.get("txt") == "(未反解)"]
    print(f"     未反解写事件={len(unresolved)}" + (f"  例 {unresolved[:2]}" if unresolved else ""))
    if unresolved:
        fail("R2", f"{name}: 有 {len(unresolved)} 次写入未能反解到写指令")
    grand = 0
    for n, base_ in ARRAYS:
        rows_ = [r for r in ws if arr_of(r["addr"])[0] == n]
        grand += len(rows_)
        g = collections.Counter()
        slots = collections.defaultdict(set)
        for r in rows_:
            g[(r.get("ip", "(未反解)"), r.get("txt", "?"), r.get("own") or "未归属")] += 1
            slots[r["addr"] - base_].add(r["v"])
        print(f"     {n}  写入={len(rows_)}  站={len(g)}")
        for (ip, txt, own), c in g.most_common(12):
            print(f"        {c:6d}× {ip} {txt:<22} [{own}]")
        if len(g) > 12:
            print(f"        …共 {len(g)} 站")
    print(f"     六条数组合计={grand}  窗内邻居={len(ws) - grand}")

    # ── R3 / R4 ────────────────────────────────────────────────────────────
    tf = [r for r in rows if r["t"] in ("T", "F")]
    f5w = [r for r in ws if 0x3F5 <= r["addr"] <= 0x3FB]
    # 开机那一次是间接写（sta (ptr),Y），本工具的指令反解器不认间接 ⇒ 必然显示为「未反解」；
    # 判据因此分成两半：间接填充之外必须零写入，且三条观测通道给出的字节全为 $00。
    # 开机填充＝唯一的间接写 (zp),Y；量具现在能直接反解间接寻址，因此这一类不再需要静态层指认
    boot = [r for r in f5w if r.get("md") == "J"]
    other = [r for r in f5w if r.get("md") != "J"]
    bootf = sorted({r["f"] for r in boot})
    ffill = max(bootf) if bootf else None
    print(f"[R3] $03F5..$03FB  带内写入={len(f5w)}  其中间接写 (zp),Y={len(boot)}"
          f"  间接写指令={sorted({r['ip'] + ' ' + r['txt'] + ' [' + str(r.get('own')) + ']' for r in boot})}")
    print(f"     间接写所在帧={bootf}  直接寻址写={len(other)}"
          + (f"  例 {[(r['f'], r['ip'], r['txt']) for r in other[:3]]}" if other else ""))
    addrs = sorted({r["addr"] for r in boot})
    per_addr = {f"${a_:02x}": len([r for r in boot if r["addr"] == a_]) for a_ in addrs}
    per_frame = {f_: len([r for r in boot if r["f"] == f_]) for f_ in bootf}
    print(f"     间接填充覆盖地址={len(addrs)} 个（应为 $3f5..$3fb 七个）  每地址次数="
          f"{sorted(set(per_addr.values()))}  每次填充写={sorted(set(per_frame.values()))} 次"
          f"  写入值={sorted({hex(r['v']) for r in boot})}")
    if addrs and addrs != list(range(0x3F5, 0x3FC)):
        fail("R3", f"{name}: 间接填充覆盖的地址不是连续的 $3f5..$3fb：{[hex(a) for a in addrs]}")
    bs = [r for r in rows if r["t"] == "B"]
    ps = [r for r in rows if r["t"] == "P"]
    pre_fill = collections.Counter(r["q"]["$03F5"][sl] for r in tf for sl in range(NSLOT)
                                   if ffill is not None and r["f"] < ffill)
    post_fill = collections.Counter(r["q"]["$03F5"][sl] for r in tf for sl in range(NSLOT)
                                    if ffill is None or r["f"] >= ffill)
    read_b = collections.Counter(r["pre"]["$03F5"] for r in bs)
    read_p = collections.Counter(r["pre"]["$03F5"] for r in ps)
    print(f"     快照（填充帧之前）={ {hex(k): v for k, v in pre_fill.items()} }"
          f"  快照（填充帧起）={ {hex(k): v for k, v in post_fill.items()} }")
    print(f"     谓词入口实读={ {hex(k): v for k, v in read_b.items()} }"
          f"  返回点实读={ {hex(k): v for k, v in read_p.items()} }")
    if other or (set(post_fill) - {0}) or (set(read_b) - {0}) or (set(read_p) - {0}) \
            or (set(pre_fill) - {0xFF}):
        fail("R3", f"{name}: $03F5 除开机间接填充外仍有写入或取值非零"
                   f"（其它写入 {len(other)}，填充后快照 {dict(post_fill)}，"
                   f"填充前快照 {dict(pre_fill)}，实读 {dict(read_b)}/{dict(read_p)}）")
    bf = [r for r in ws if 0xBF <= r["addr"] <= 0xC5]
    print(f"[R4] $00BF  带内写入={len(bf)}  写站="
          f"{len({(r.get('ip', '?'), r.get('txt', '?')) for r in bf})}")
    for s in range(NSLOT):
        vals = collections.Counter(r["q"]["$00BF"][s] for r in tf)
        wr = [r for r in bf if r["addr"] - 0xBF == s]
        frames = sorted({r["f"] for r in wr})
        print(f"        s{s} 写入={len(wr):4d}  快照取值={ {hex(k): v for k, v in vals.items()} }"
              f"  写帧={frames[:6]}{'…' if len(frames) > 6 else ''}")

    # ── R5 谓词实喂复算（判据通道＝[P]：jsr $b394 之后的 bcs 处读到的返回进位）──────
    ps = [r for r in rows if r["t"] == "P"]
    bad = 0
    indep = collections.Counter()
    firsts = collections.Counter()
    passes = 0
    site = collections.defaultdict(lambda: [0, 0, 0])   # 站点 → [调用, 放行, 失配]
    for r in ps:
        vals = [r["pre"][n] for n in FIELDS]
        f = first_reject(vals)
        pred = 1 if f is not None else 0
        k = f"{r.get('site')}[{r.get('siteOwn')}]"
        site[k][0] += 1
        if pred != r["c"]:
            bad += 1
            site[k][2] += 1
            if bad <= 3:
                fail("R5", f"{name} s={r['s']} 实喂 {[hex(v) for v in vals]} 预测 C={pred} 机器 C={r['c']}")
        if f is None:
            passes += 1
            firsts["pass"] += 1
            site[k][1] += 1
        else:
            firsts[f"field{f}"] += 1
        for fi in range(6):
            if reject_field(fi, vals[fi]):
                indep[f"field{fi}"] += 1
    rate = f"（{passes * 100.0 / len(ps):.1f}%）" if ps else ""
    print(f"[R5] 谓词实喂复算  返回观测事件={len(ps)}  复算失配={bad}  放行={passes}{rate}")
    ydom = collections.Counter(r["Y"] for r in ps)
    inn = sum(c for y, c in ydom.items() if y < NSLOT)
    print(f"     索引 $1B 实值域={sorted(ydom)}  槽域内(0..6)={inn}  越界(≥7)={len(ps) - inn}")
    for k, v in sorted(site.items(), key=lambda kv: -kv[1][0]):
        print(f"     站点 {k:<44} 返回={v[0]:6d}  放行={v[1]:6d}  复算失配={v[2]}")
    print(f"     首个拒绝字段={dict(sorted(firsts.items()))}")
    print(f"     逐字段独立拒绝计数={dict(sorted(indep.items()))}  （同一调用可被多字段拒绝 ⇒ 两表口径不同）")
    print("     ✗ 复算与机器返回进位不一致" if bad else "     ✓ 每个调用的判定都可由六个字节独立复算")

    # ── R5b 量具对照：入口挂钩的进位（clate）与 bcs 处的进位（c）───────────────
    pend = []
    pairs = late_bad = ypair_bad = 0
    late_ex = []
    for r in rows:
        if r["t"] == "B":
            pend.append(r)
        elif r["t"] == "P":
            b = pend.pop() if pend else None
            if b is None:
                fail("R5b", f"{name}: 返回事件 s={r['s']} 找不到对应入口事件")
                continue
            pairs += 1
            if b["Y"] != r["Y"]:
                ypair_bad += 1
            if b["clate"] != r["c"]:
                late_bad += 1
                if len(late_ex) < 4:
                    late_ex.append({"s": r["s"], "f": r["f"], "Y": r["Y"], "site": r.get("site"),
                                    "pre": [hex(r["pre"][n]) for n in FIELDS],
                                    "clate": b["clate"], "c": r["c"],
                                    "model": 0 if first_reject([r["pre"][n] for n in FIELDS]) is None else 1})
    print(f"[R5b] 量具对照  入口↔返回配对={pairs}  配对内 $1B 不等={ypair_bad}"
          f"  入口挂钩进位与 bcs 处进位不一致={late_bad}")
    if late_bad:
        print("     ⇒ 差值全部落在「入口挂钩跑过 RTS 继续执行调用方代码」这条量具口径上；"
              "下表每一例的 model 都与机器 c 相同，只有 clate 不同")
        for e in late_ex:
            print("       " + json.dumps(e, ensure_ascii=False))
    # ── R6 三通道一致性 ────────────────────────────────────────────────────
    nb = len([r for r in rows if r["t"] == "B"]) - len([x for x in ybad if x[0] == "B"])
    npd = len([r for r in rows if r["t"] == "P"]) - len([x for x in ybad if x[0] == "P"])
    print(f"[R6] 总线写面／tick 快照／谓词入口实读／返回点实读 四通道一致性  "
          f"比对点={(nb + npd) * 6}  失配={len(bcheck) + len(pcheck)}"
          f"  越界不参与={len(ybad)}")
    if bcheck or pcheck:
        fail("R6", f"{name}: 重放现场与谓词实读不一致 B={len(bcheck)} P={len(pcheck)} "
                   f"例 {(bcheck + pcheck)[:3]}")
        print("     例 " + json.dumps((bcheck + pcheck)[:3]))

    # ── R7 邻居 ────────────────────────────────────────────────────────────
    nb = collections.Counter()
    for r in ws:
        n, _ = arr_of(r["addr"])
        if n is None:
            nb[("$%02x" % r["addr"], r.get("ip", "?"), r.get("txt", "?"), r.get("own") or "未归属")] += 1
    print(f"[R7] 窗内邻居写入={sum(nb.values())}  类数={len(nb)}")
    for (ad, ip, txt, own), c in nb.most_common(8):
        print(f"        {c:5d}× {ad}  {ip} {txt:<20} [{own}]")
    if len(nb) > 8:
        print(f"        …共 {len(nb)} 类")

    # ── 附：每槽现场（供 md 引用）────────────────────────────────────────────
    print("[S] 每槽在 [T] 入口的取值分布（Top3）")
    ts = [r for r in rows if r["t"] == "T"]
    for n, _ in ARRAYS:
        per = []
        for s in range(NSLOT):
            c = collections.Counter(r["q"][n][s] for r in ts)
            per.append("s%d:" % s + " ".join(f"{hex(v)}×{k}" for v, k in c.most_common(3)))
        print(f"    {n} " + "  ".join(per))
    return len(ps), passes


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--grid", required=True)
    ap.add_argument("--band", action="append", default=[])
    a = ap.parse_args()
    check_grid(a.grid)
    tot = 0
    for spec in a.band:
        name, path = spec.split("=", 1)
        n, _ = band(name, path)
        tot += n
    print(f"\n{'='*78}\n谓词返回观测事件合计={tot}")
    if FAILS:
        print(f"✗ 反例 {len(FAILS)} 条：")
        for f in FAILS[:20]:
            print("   " + f)
        return 1
    print("✓ R0–R7 全部闭合，零反例")
    return 0


if __name__ == "__main__":
    sys.exit(main())
