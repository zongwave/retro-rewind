#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b99 第⑥步：不经判据、不经通道件的独立复算。

只借仓库 ROM 镜像的**字节**（`tools/rom_image.js --restore` 落一份临时 .nes，
本件自己剥 iNES 头、自己按操作码表算值），其余全在本件里现算：
  ① 通道件＝现产流的投影（条数与事件序号逐条一致，不许丢事件／重排）
  ② 每笔写的值算式按 kind 独立复算 ⇄ 通道件 post ⇄ 现产流 post
       imm      值＝ROM[def+1]（立即数字节）
       mem:rom  值＝ROM[pe]；ea＝ROM 里的绝对基址＋Y，必须等于采集器报的 ea
       shift    值＝def 行 A>>1，且喂给 lsr 的 A 必须＝本槽这一格的 pre
       tx       值按 ROM 里那条操作码自己挑寄存器（8a→X／98→Y／a8→A）
       carryIn  值＝现产流入口快照 en 的对应寄存器，且 def 址＝en.p
  ③ 折半腿逐笔复算（foldN／foldAok）
  ④ 站表 n／kinds／vals 与 ROM 表址直方 ⇄ 通道件 meta 逐项
  ⑤ 配对腿独立复算（verdict 三计数＋unfed）
用法: python3 evidence/p99_recount.py --dir=/tmp/p99_acc
"""
import argparse, hashlib, json, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.abspath(os.path.join(HERE, ".."))
BANDS = [("tape_fuzz_long", 2600), ("tape_advL4", 4200), ("tape_play1", 6000)]
STORE_A = {0x8d, 0x9d, 0x99, 0x95, 0x85, 0x91, 0x81}
IS_IMM = {0xa9, 0x29, 0x09, 0x69, 0xe9, 0x21, 0x31, 0x11, 0x01, 0x25, 0x35, 0x3d}
LDA_ABSY = 0xb9
LSR_A = 0x4a

ap = argparse.ArgumentParser()
ap.add_argument("--dir", required=True)
A = ap.parse_args()
D = os.path.abspath(A.dir)


def rd(p):
    with open(p, encoding="utf-8") as f:
        return [json.loads(x) for x in f if x.strip()]


def ph(h):
    return int(str(h)[3:], 16)


def h5(n):
    return "ph$" + format(n, "05x")


def load_rom():
    with tempfile.TemporaryDirectory() as t:
        o = os.path.join(t, "dd2.nes")
        p = subprocess.run(["node", os.path.join(WS, "tools", "rom_image.js"), "--restore", o],
                           capture_output=True, text=True, cwd=WS)
        if p.returncode != 0 or not os.path.exists(o):
            raise SystemExit("FAIL ⑥ ROM 镜像重建不出来：" + (p.stdout + p.stderr)[-200:])
        b = open(o, "rb").read()
    digest = hashlib.md5(b).hexdigest()
    prg = b[16:]
    if len(prg) < 0x40000 or (len(prg) & (len(prg) - 1)):
        raise SystemExit("FAIL ⑥ PRG 长度不象话：%d" % len(prg))
    return prg, digest


P, ROMMD5 = load_rom()
MASK = len(P) - 1
NOTE = []
tot = {"v": 0, "k": 0, "fold": 0, "unfed": 0}

for tb, fr in BANDS:
    sp = os.path.join(D, "A_%s_f%d.jsonl" % (tb, fr))
    if not os.path.exists(sp):
        sp = os.path.join(D, "A_dist7_val_%s.jsonl" % tb)
    if not os.path.exists(sp):
        raise SystemExit("FAIL ⑥ 缺 $RUN 里的 A 档现产流（%s 或 A_dist7_val_tape_%s.jsonl）"
                         % tb)
    cp = os.path.join(WS, "evidence", "p99_dist7_val_channel_%s.jsonl" % tb)
    if not os.path.exists(cp):
        raise SystemExit("FAIL ⑥ 缺入库通道件 evidence/p99_dist7_val_channel_%s.jsonl" % tb)
    S = rd(sp)
    C = rd(cp)
    M = C[0]
    sw = [r for r in S if r.get("t") == "w"]
    sk = [r for r in S if r.get("t") == "k"]
    cv = [r for r in C if r.get("t") == "v"]
    ck = [r for r in C if r.get("t") == "k"]
    # ① 投影
    if [r["i"] for r in sw] != [r["i"] for r in cv]:
        raise SystemExit("FAIL ⑥ %s 写事件序号序列 现产流≠通道件" % tb)
    if [r["i"] for r in sk] != [r["i"] for r in ck]:
        raise SystemExit("FAIL ⑥ %s 内核事件序号序列 现产流≠通道件" % tb)
    byI = {r["i"]: r for r in sw}
    # ② 每笔值的独立算式
    nSite, nKind, nVals, nRom = {}, {}, {}, {}
    foldN = foldAok = 0
    for r in cv:
        w = byI[r["i"]]
        sop = P[ph(w["ip"]) & MASK]
        if sop not in STORE_A:
            raise SystemExit("FAIL ⑥ %s i=%s 站 %s 现解码操作码 $%02x 不是累加器写" % (tb, r["i"], w["ip"], sop))
        if r["post"] != w["post"]:
            raise SystemExit("FAIL ⑥ %s i=%s 通道件 post %s ≠ 现产流 post %s" % (tb, r["i"], r["post"], w["post"]))
        k = r["kind"]
        d = r.get("def") or {}
        trq = {x.get("q"): x for x in (w.get("tr") or [])}
        if k == "imm":
            dph = ph(d["p"])
            if P[dph & MASK] not in IS_IMM:
                raise SystemExit("FAIL ⑥ %s i=%s def %s 现解码不是立即数（$%02x）" % (tb, r["i"], d["p"], P[dph & MASK]))
            val = P[(dph + 1) & MASK]
        elif k == "mem:rom":
            dph = ph(d["p"])
            if P[dph & MASK] != LDA_ABSY:
                raise SystemExit("FAIL ⑥ %s i=%s def %s 现解码不是 lda 绝对,Y（$%02x）" % (tb, r["i"], d["p"], P[dph & MASK]))
            base = P[(dph + 1) & MASK] | (P[(dph + 2) & MASK] << 8)
            row = trq.get(d["q"])
            if row is None:
                raise SystemExit("FAIL ⑥ %s i=%s def.q %s 不在现产流 tr 窗口" % (tb, r["i"], d["q"]))
            ea = (base + (row.get("y", 0) & 0xff)) & 0xffff
            if ea != row.get("e") or ea != d.get("ea"):
                raise SystemExit("FAIL ⑥ %s i=%s 本件复算 ea=$%04x 采集 e=%s 件 ea=%s" % (tb, r["i"], ea, row.get("e"), d.get("ea")))
            pe = d["pe"]
            if pe is None or pe < 0:
                raise SystemExit("FAIL ⑥ %s i=%s ROM 源却给不出 pe" % (tb, r["i"]))
            val = P[pe & MASK]
            if row.get("v") != val:
                raise SystemExit("FAIL ⑥ %s i=%s ROM[%s]=%s ≠ 采集读数 v=%s" % (tb, r["i"], h5(pe), val, row.get("v")))
            rt = nRom.setdefault(h5(pe), {"n": 0, "vals": {}, "ea": {}})
            rt["n"] += 1
            rt["vals"]["val:%d" % val] = rt["vals"].get("val:%d" % val, 0) + 1
            rt["ea"]["ea:$%04x" % ea] = rt["ea"].get("ea:$%04x" % ea, 0) + 1
        elif k == "shift":
            dph = ph(d["p"])
            if P[dph & MASK] != LSR_A:
                raise SystemExit("FAIL ⑥ %s i=%s def %s 现解码不是 lsr A（$%02x）" % (tb, r["i"], d["p"], P[dph & MASK]))
            row = trq.get(d["q"])
            if row is None:
                raise SystemExit("FAIL ⑥ %s i=%s 折半 def.q %s 不在 tr 窗口" % (tb, r["i"], d["q"]))
            foldN += 1
            if row.get("a") == w["pre"]:
                foldAok += 1
            else:
                raise SystemExit("FAIL ⑥ %s i=%s 喂给 lsr 的 A=%s ≠ 本格 pre=%s" % (tb, r["i"], row.get("a"), w["pre"]))
            val = (row["a"] >> 1) & 0xff
        elif k == "tx":
            dph = ph(d["p"])
            op = P[dph & MASK]
            row = trq.get(d["q"])
            if row is None:
                raise SystemExit("FAIL ⑥ %s i=%s tx def.q 不在 tr 窗口" % (tb, r["i"]))
            if op == 0x8a:
                val, srcReg = row["x"], "x"
            elif op == 0x98:
                val, srcReg = row["y"], "y"
            elif op == 0xa8:
                val, srcReg = row["a"], "a"
            else:
                raise SystemExit("FAIL ⑥ %s i=%s tx 桶里现解码是 $%02x" % (tb, r["i"], op))
            if d.get("srcReg") != srcReg:
                raise SystemExit("FAIL ⑥ %s i=%s 件 srcReg %s ≠ 本件按操作码挑的 %s" % (tb, r["i"], d.get("srcReg"), srcReg))
        elif k == "carryIn":
            en = w.get("en")
            if not en:
                raise SystemExit("FAIL ⑥ %s i=%s carryIn 但现产流没有入口快照" % (tb, r["i"]))
            if ph(en["p"]) != ph(d["p"]):
                raise SystemExit("FAIL ⑥ %s i=%s def 址 %s ≠ 入口快照址 %s" % (tb, r["i"], d["p"], en["p"]))
            val = en["a"]
        else:
            raise SystemExit("FAIL ⑥ %s i=%s 本件不认的桶 %s（新增桶要连着给独立算式）" % (tb, r["i"], k))
        if val != r["post"]:
            raise SystemExit("FAIL ⑥ %s i=%s 独立复算 %s ≠ 件 post %s（桶 %s）" % (tb, r["i"], val, r["post"], k))
        nSite[r["ip"]] = nSite.get(r["ip"], 0) + 1
        nKind.setdefault(r["ip"], {}).setdefault(k, 0)
        nKind[r["ip"]][k] += 1
        nVals.setdefault(r["ip"], {}).setdefault("val:%d" % r["post"], 0)
        nVals[r["ip"]]["val:%d" % r["post"]] += 1
    # ③④ 与 meta 逐项
    if foldN != M.get("foldN") or foldAok != M.get("foldAok"):
        raise SystemExit("FAIL ⑥ %s 折半腿 本件 %s/%s ≠ 件 %s/%s" % (tb, foldAok, foldN, M.get("foldAok"), M.get("foldN")))
    ST = M["sites"]
    for nm, mine, pin in (("sitesN", nSite, {k: v["n"] for k, v in ST.items()}),
                          ("sitesKinds", nKind, {k: v["kinds"] for k, v in ST.items()}),
                          ("sitesVals", nVals, {k: v["vals"] for k, v in ST.items()}), ("romTables",
                          {k: {"n": v["n"], "vals": v["vals"], "ea": v["ea"]} for k, v in nRom.items()}, M["romTables"])):
        if mine != pin:
            raise SystemExit("FAIL ⑥ %s %s 独立复算与件内 meta 不等\n  本件 %s\n  件内 %s"
                             % (tb, nm, json.dumps(mine, ensure_ascii=False)[:300], json.dumps(pin, ensure_ascii=False)[:300]))
    # ⑤ 配对腿独立复算：事件号全局同序，按槽取"该内核之前最后一条写"
    from bisect import bisect_left
    bySlot={}
    for r in cv: bySlot.setdefault(r["slot"],[]).append(r)
    keys={k:[x["i"] for x in v] for k,v in bySlot.items()}
    okn=badn=non=0; fed=set()
    for r in ck:
        lst=bySlot.get(r["s"],[])
        q=bisect_left(keys.get(r["s"],[]),r["i"])-1
        if q<0: non+=1; continue
        lo=lst[q]
        if lo["post"]==r["d"]: okn+=1; fed.add(lo["i"])
        else: badn+=1
    if [okn, badn, non] != [M["pairOk"], M["pairBad"], M["pairNone"]]:
        raise SystemExit("FAIL ⑥ %s 配对三计数 本件 %s ≠ 件 %s" % (tb, [okn, badn, non], [M["pairOk"], M["pairBad"], M["pairNone"]]))
    unfed = len([r for r in cv if r["i"] not in fed])
    if unfed != M.get("unfed"):
        raise SystemExit("FAIL ⑥ %s unfed 本件 %s ≠ 件 %s" % (tb, unfed, M.get("unfed")))
    tot["v"] += len(cv); tot["k"] += len(ck); tot["fold"] += foldN; tot["unfed"] += unfed
    NOTE.append("  %s：写 %d 内核 %d 折半 %d/%d unfed %d 站 %d ROM 表址 %d"
                % (tb, len(cv), len(ck), foldAok, foldN, unfed, len(nSite), len(nRom)))

print("PASS ⑥ 独立复算全中（ROM md5=%s PRG=%d 字节）" % (ROMMD5, len(P)))
for n in NOTE:
    print(n)
print("  三带合计：写 %d 内核 %d 折半 %d unfed %d" % (tot["v"], tot["k"], tot["fold"], tot["unfed"]))
