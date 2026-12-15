#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b100 独立复算：不经通道件代码，python 自己读 ROM 字节、自己从 v3 环裁段判支路。
  ① ROM 静态事实 10 址逐字节（两条 ldy 支的立即数尤其自读：A0 05／A0 08）
  ② 每笔 tx 写独立裁段：E→写行；ldy 支⇄$bf,X 读数互证；$a026 不踩 Y；写行 y＝post
  ③ 直方（ldy5/ldy8/bfX/entryY/entryA1e/a63/pre/post/cell/slot）⇄通道件 meta 逐项
  ④ 条数⇄p99 件 tx 子集（i/f/slot/cell/pre/post/src 逐条）
用法: python3 evidence/p100_recount.py --dir=/tmp/p100_acc
"""
import argparse, hashlib, json, os, subprocess, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.abspath(os.path.join(HERE, ".."))
BANDS = [("tape_fuzz_long", 2600), ("tape_advL4", 4200), ("tape_play1", 6000)]
ROUT = "slot_timer_preset_825c"
SEG = [0x0825e, 0x08260, 0x08263, 0x08265, 0x08267, 0x08269, 0x0826d]
WPH = 0x0826E
ROMF = {0x0825c: [0xb5, 0x43], 0x0825e: [0x30, 0x11], 0x08260: [0x20, 0x26, 0xa0],
        0x08263: [0xa0, 0x05], 0x08265: [0xb5, 0xbf], 0x08267: [0xc9, 0x0f],
        0x08269: [0xd0, 0x02], 0x0826b: [0xa0, 0x08], 0x0826d: [0x98], 0x0826e: [0x9d, 0x16, 0x03]}

ap = argparse.ArgumentParser(); ap.add_argument("--dir", required=True)
D = os.path.abspath(ap.parse_args().dir)

def rd(p):
    with open(p, encoding="utf-8") as f:
        return [json.loads(x) for x in f if x.strip()]

def h5(n): return "ph$" + format(n, "05x")

with tempfile.TemporaryDirectory() as t:
    o = os.path.join(t, "dd2.nes")
    p = subprocess.run(["node", os.path.join(WS, "tools", "rom_image.js"), "--restore", o],
                       capture_output=True, text=True, cwd=WS)
    if p.returncode != 0 or not os.path.exists(o):
        raise SystemExit("FAIL 复算 ROM 镜像重建不出来：" + (p.stdout + p.stderr)[-200:])
    b = open(o, "rb").read()
P = b[16:]
ROMMD5 = hashlib.md5(b).hexdigest()
for addr, want in ROMF.items():
    got = [P[addr + q] for q in range(len(want))]
    if got != want:
        raise SystemExit("FAIL 复算 ROM ph$%x 字节 %s ≠ 期望 %s" % (addr, got, want))

tot = 0; agg = {"ldy5": 0, "ldy8": 0, "bfX": {}, "entryY": {}, "entryA1e": {}, "a63": {}}
for tb, fr in BANDS:
    sp = os.path.join(D, "A_%s_f%d.jsonl" % (tb, fr))
    cp = os.path.join(D, "A_tx_y_%s.jsonl" % tb)
    c99 = os.path.join(WS, "evidence", "p99_dist7_val_channel_%s.jsonl" % tb)
    for f in (sp, cp, c99):
        if not os.path.exists(f): raise SystemExit("FAIL 复算 缺输入 " + f)
    S = rd(sp); C = rd(cp); C99 = rd(c99); M = C[0]
    W = [r for r in S if r.get("t") == "w" and r.get("ip") == h5(WPH)]
    tx99 = [r for r in C99[1:] if r.get("t") == "v" and r.get("kind") == "tx"]
    if len(W) != len(tx99) or len(W) != len(C) - 1:
        raise SystemExit("FAIL 复算 %s 条数不齐：流 %d p99 %d 本件 %d" % (tb, len(W), len(tx99), len(C) - 1))
    st = {"ldy5": 0, "ldy8": 0, "bfX": {}, "entryY": {}, "entryA1e": {}, "a63": {},
          "pre": {}, "post": {}, "cell": {}, "slot": {}}
    for r, y99, cY in zip(W, tx99, C[1:]):
        for k in ("i", "f", "slot", "cell", "pre", "post"):
            if r[k] != y99[k] or cY[k] != y99[k]:
                raise SystemExit("FAIL 复算 %s i=%s 字段 %s 三处不等" % (tb, r.get("i"), k))
        tr = r["tr"]
        idx = max(q for q in range(len(tr)) if tr[q]["p"] == h5(WPH))
        cut = max(q for q in range(idx) if tr[q].get("E") and tr[q].get("r") == ROUT)
        seg = tr[cut:idx + 1]; E = seg[0]
        l5 = [q for q in seg if q["p"] == h5(0x08263)]; l8 = [q for q in seg if q["p"] == h5(0x0826b)]
        if len(l5) + len(l8) != 1: raise SystemExit("FAIL 复算 %s i=%s ldy 条数异常" % (tb, r["i"]))
        ldy = (l5 or l8)[0]; li = seg.index(ldy)
        imm = P[0x08263 + 1] if l5 else P[0x0826b + 1]
        if seg[li + 1]["y"] != imm: raise SystemExit("FAIL 复算 %s i=%s ldy 后 y≠ROM 立即数" % (tb, r["i"]))
        bf = [q for q in seg if q["p"] == h5(0x08265)]
        if len(bf) != 1 or (bf[0]["v"] == 15) != bool(l8):
            raise SystemExit("FAIL 复算 %s i=%s $bf,X⇄支路不互证" % (tb, r["i"]))
        if l5 and l5[0]["y"] != E["y"]: raise SystemExit("FAIL 复算 %s i=%s $a026 踩 Y" % (tb, r["i"]))
        if (E.get("a1e", E["a"])) & 0x80: raise SystemExit("FAIL 复算 %s i=%s bmi 应取走" % (tb, r["i"]))
        if seg[-1]["y"] != r["post"]: raise SystemExit("FAIL 复算 %s i=%s 写行 y≠post" % (tb, r["i"]))
        exp = [seg[0]["p"]] + [h5(a) for a in SEG]
        ok = (len(seg) in (9, 10) and [x["p"] for x in seg[:8]] == exp and
              ((len(seg) == 9 and seg[8]["p"] == h5(WPH)) or
               (len(seg) == 10 and seg[8]["p"] == h5(0x0826b) and seg[9]["p"] == h5(WPH))))
        if not ok: raise SystemExit("FAIL 复算 %s i=%s 通路签名异常" % (tb, r["i"]))
        st["ldy5"] += len(l5); st["ldy8"] += len(l8)
        st["bfX"][bf[0]["v"]] = st["bfX"].get(bf[0]["v"], 0) + 1
        st["entryY"][E["y"]] = st["entryY"].get(E["y"], 0) + 1
        a1e = E.get("a1e", E["a"]); st["entryA1e"][a1e] = st["entryA1e"].get(a1e, 0) + 1
        if l5: st["a63"][l5[0]["a"]] = st["a63"].get(l5[0]["a"], 0) + 1
        for k, kk in (("pre", "pre"), ("post", "post"), ("cell", "cell"), ("slot", "slot")):
            st[kk][r[k]] = st[kk].get(r[k], 0) + 1
        if cY["bf"] != bf[0]["v"] or cY["ldy"] != ldy["p"] or cY["post"] != r["post"]:
            raise SystemExit("FAIL 复算 %s i=%s 通道件行与本复算不等" % (tb, r["i"]))
    hm = M["hist"]; cm = M["counts"]
    if cm["txN"] != len(W) or cm["ldy5"] != st["ldy5"] or cm["ldy8"] != st["ldy8"]:
        raise SystemExit("FAIL 复算 %s meta counts 不等" % tb)
    for k in ("bfX", "entryY", "entryA1e", "a63", "pre", "post", "cell", "slot"):
        if {str(a): b for a, b in st[k].items()} != {str(a): b for a, b in hm[k].items()}:
            raise SystemExit("FAIL 复算 %s meta hist.%s 不等：复算 %s 件 %s" % (tb, k, st[k], hm[k]))
    for k in ("bfX", "entryY", "entryA1e", "a63"):
        for a, b in st[k].items(): agg[k][str(a)] = agg[k].get(str(a), 0) + b
    agg["ldy5"] += st["ldy5"]; agg["ldy8"] += st["ldy8"]; tot += len(W)
print("PASS 复算 tx %d 笔（ldy5 %d／ldy8 %d）ROM md5 %s" % (tot, agg["ldy5"], agg["ldy8"], ROMMD5))
print("  bfX=%s entryY=%s $43X=%s a026后A=%s" % (agg["bfX"], agg["entryY"], agg["entryA1e"], agg["a63"]))
