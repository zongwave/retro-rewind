#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b102 独立复算：不经通道件代码。
  ① python 自己按 24 种写形态字节枚举（操作数＝$9B）⇄ 件 meta.candStatic（资料项 20 址逐址）
  ② 每笔写：python 在 ip 址读 ROM 操作码→助记符/形态/zp，独立复算 ea⇄cell、值算式⇄post
  ③ 全链重放：从 f=-1 采样行起按流序回放 w ⇒ 每条 s 行帧末⇄采样值；尾段回放⇄finalCells
  ④ perSlot 双口径重放⇄sum（指令级非零写计数＋帧末非零帧数/区间）
  ⑤ 本批答案钉：三带「指令级非零写＝0」＋「帧末非零读数只出现在 f=-1 复位行」
用法: python3 evidence/p102_recount.py --dir=/tmp/p102_acc
"""
import argparse, hashlib, json, os, subprocess, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.abspath(os.path.join(HERE, ".."))
BANDS = [("tape_fuzz_long", 2600), ("tape_advL4", 4200), ("tape_play1", 6000)]
WOPS = {0x85:("sta","z",2),0x95:("sta","X",2),0x8d:("sta","a",3),0x9d:("sta","A",3),
        0x84:("sty","z",2),0x94:("sty","X",2),0x8c:("sty","a",3),0x9c:("sty","a",3),
        0x86:("stx","z",2),0x96:("stx","X",2),0x8e:("stx","a",3),0x9e:("stx","a",3),
        0x99:("sta","B",3),
        0xe6:("inc","z",2),0xc6:("dec","z",2),0x06:("asl","z",2),0x46:("lsr","z",2),
        0x26:("rol","z",2),0x66:("ror","z",2),
        0xf6:("inc","X",2),0xd6:("dec","X",2),0x16:("asl","X",2),0x56:("lsr","X",2),
        0x36:("rol","X",2),0x76:("ror","X",2),0xee:("inc","a",3),0xce:("dec","a",3),
        0x0e:("asl","a",3),0x4e:("lsr","a",3),0x2e:("rol","a",3),0x6e:("ror","a",3)}
RMW = {"inc": lambda p:(p+1)&0xff, "dec": lambda p:(p+255)&0xff,
       "asl": lambda p:(p<<1)&0xff, "lsr": lambda p:p>>1}
LO, HI = 0x009b, 0x00a1

ap = argparse.ArgumentParser(); ap.add_argument("--dir", required=True)
D = os.path.abspath(ap.parse_args().dir)

def rd(p):
    with open(p, encoding="utf-8") as f:
        return [json.loads(x) for x in f if x.strip()]

with tempfile.TemporaryDirectory() as t:
    o = os.path.join(t, "dd2.nes")
    p = subprocess.run(["node", os.path.join(WS, "tools", "rom_image.js"), "--restore", o],
                       capture_output=True, text=True, cwd=WS)
    if p.returncode != 0 or not os.path.exists(o):
        raise SystemExit("FAIL 复算 ROM 镜像重建不出来：" + (p.stdout + p.stderr)[-200:])
    b = open(o, "rb").read()
P = b[16:]
ROMMD5 = hashlib.md5(b).hexdigest()
if ROMMD5 != "b83eaf48d6047101ad604c830ba44e3a":
    raise SystemExit("FAIL ROM md5=" + ROMMD5 + " ≠ 跨批钉 b83eaf48d6047101ad604c830ba44e3a")

def scan():
    hits = set()
    for op in WOPS:
        want3 = WOPS[op][2] == 3
        pat = [op, 0x9b] + ([0x00] if want3 else [])
        for q in range(len(P) - len(pat)):
            if all(P[q + k] == pat[k] for k in range(len(pat))):
                if want3 and not (P[q + 2] == 0x00):
                    continue
                hits.add("ph$" + format(q, "05x"))
    return hits
mine = scan()

tot_w = tot_nz = 0
for tb, fr in BANDS:
    rows = rd(os.path.join(D, "A_9b_%s.jsonl" % tb))
    meta, summ = rows[0], rows[-1]
    EV = rows[1:-1]; W = [e for e in EV if e["t"] == "w"]; S = [e for e in EV if e["t"] == "s"]
    if meta["schema"] != "dd2-9b-stream/v1" or meta["tape"] != tb or meta["budget"] != fr:
        raise SystemExit("FAIL %s meta 不符" % tb)
    # ① 资料项逐址
    if mine != set(meta["candStatic"]):
        only_mine = mine - set(meta["candStatic"]); only_meta = set(meta["candStatic"]) - mine
        raise SystemExit("FAIL %s 资料项枚举不等 我多=%s 件多=%s" % (tb, sorted(only_mine)[:4], sorted(only_meta)[:4]))
    # ② 每笔写独立复算
    for r in W:
        ip = int(r["ip"][3:], 16); op = P[ip]
        if op not in WOPS:
            raise SystemExit("FAIL %s i=%s ip=%s 操作码 %02x 不在写形态表" % (tb, r["i"], r["ip"], op))
        mn, md, ln = WOPS[op]
        if mn != r["mn"] or md != r["md"]:
            raise SystemExit("FAIL %s i=%s 解码 %s/%s ≠ 行 %s/%s" % (tb, r["i"], mn, md, r["mn"], r["md"]))
        addr = int(r["cell"].replace("$", ""), 16)
        if md == "z": ea = P[ip+1]
        elif md == "X": ea = (P[ip+1] + r["x"]) & 0xff
        elif md == "a": ea = P[ip+1] | (P[ip+2] << 8)
        elif md == "A": ea = ((P[ip+1] | (P[ip+2] << 8)) + r["x"]) & 0xffff
        elif md == "B": ea = ((P[ip+1] | (P[ip+2] << 8)) + r["y"]) & 0xffff
        else: raise SystemExit("FAIL %s i=%s 形态 %s 复算未覆盖" % (tb, r["i"], md))
        if ea != addr:
            raise SystemExit("FAIL %s i=%s ea=%04x ≠ cell=%s" % (tb, r["i"], ea, r["cell"]))
        if mn == "sta" and r["post"] != r["a"]: raise SystemExit("FAIL %s i=%s sta 值算式" % (tb, r["i"]))
        if mn == "sty" and r["post"] != r["y"]: raise SystemExit("FAIL %s i=%s sty 值算式" % (tb, r["i"]))
        if mn == "stx" and r["post"] != r["x"]: raise SystemExit("FAIL %s i=%s stx 值算式" % (tb, r["i"]))
        if mn in RMW and r["post"] != RMW[mn](r["pre"]): raise SystemExit("FAIL %s i=%s rmw 值算式" % (tb, r["i"]))
        if r["post"] != 0: tot_nz += 1
    tot_w += len(W)
    # ③ 全链重放
    vec = list(S[0]["vec"])
    wi = 0
    for tg in S[1:]:
        while wi < len(W) and W[wi]["f"] <= tg["f"]:
            vec[W[wi]["slot"]] = W[wi]["post"]; wi += 1
        if vec != tg["vec"]:
            raise SystemExit("FAIL %s 采样 f=%s 重放 %s ≠ 采样 %s" % (tb, tg["f"], vec, tg["vec"]))
    while wi < len(W):
        vec[W[wi]["slot"]] = W[wi]["post"]; wi += 1
    if vec != summ["finalCells"]:
        raise SystemExit("FAIL %s 尾段重放 %s ≠ finalCells %s" % (tb, vec, summ["finalCells"]))
    # ④ perSlot 重放
    for q in range(7):
        seen = set(); nz = 0; first = None; last = None
        for e in S:
            v = e["vec"][q]; seen.add(v)
            if v != 0:
                nz += 1
                if first is None: first = e["f"]
                last = e["f"]
        ref = summ["perSlot"][q]
        if sorted(seen) != sorted(ref["valuesSeen"]) or nz != ref["frameEndNonzero"] \
           or first != ref["firstNzFrame"] or last != ref["lastNzFrame"]:
            raise SystemExit("FAIL %s slot%d perSlot 重放≠sum" % (tb, q))
    # ⑤ 答案钉
    if summ["pokeHit"] != 0: raise SystemExit("FAIL %s pokeHit≠0" % tb)
    if summ["wNa"] != 0: raise SystemExit("FAIL %s na≠0" % tb)
    if any(s["post"] != 0 for s in W): raise SystemExit("FAIL %s 有指令级非零写（与答案钉冲突）" % tb)
    for q in range(7):
        if summ["perSlot"][q]["frameEndNonzero"] != 1 or summ["perSlot"][q]["firstNzFrame"] != -1:
            raise SystemExit("FAIL %s slot%d 帧末非零不只复位行" % (tb, q))
print("PASS 复算 $9B 写 %d 笔（指令级非零写 %d）＋全链重放＋perSlot 双口径＋三带答案钉" % (tot_w, tot_nz))
