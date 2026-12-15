#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b101 独立复算：不经通道件代码。
  ① python 自己按 25 种写形态字节枚举 ⇄ 件 meta.candStatic（资料项 16 址逐址）
  ② 每笔写：python 自己在 ip 址读 ROM 操作码→助记符/形态/zp，独立复算 ea⇄cell、值算式⇄post
  ③ 流行⇄通道件行逐字段；直方（byIp/valHist/cellHist/slotHist）⇄ meta 逐项
  ④ 末态重放：从 0xFF 起按流序回放写 ⇒ ⇄ meta.finalCells
  ⑤ 跨批互证（p100⇄p101）：每笔 tx 写读到的 $bf,X 值 ⇄ 本批同带同槽「该帧之前（含同帧）最后一笔写」
  指令边界证明不在本件（依据＝idiom span，交通道件 G3；本件只核操作码这一层）。
用法: python3 evidence/p101_recount.py --dir=/tmp/p101_acc
"""
import argparse, hashlib, json, os, subprocess, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.abspath(os.path.join(HERE, ".."))
BANDS = [("tape_fuzz_long", 2600), ("tape_advL4", 4200), ("tape_play1", 6000)]
WOPS = {0x85:("sta","z",2),0x95:("sta","X",2),0x8d:("sta","a",3),0x9d:("sta","A",3),
        0x84:("sty","z",2),0x94:("sty","X",2),0x8c:("sty","a",3),0x9c:("sty","a",3),
        0x86:("stx","z",2),0x96:("stx","X",2),0x8e:("stx","a",3),0x9e:("stx","a",3),
        0xe6:("inc","z",2),0xc6:("dec","z",2),0x06:("asl","z",2),0x46:("lsr","z",2),
        0x26:("rol","z",2),0x66:("ror","z",2),0xee:("inc","a",3),0xce:("dec","a",3),
        0x0e:("asl","a",3),0x4e:("lsr","a",3),0x2e:("rol","a",3),0x6e:("ror","a",3)}
RMW = {"inc": lambda p:(p+1)&0xff, "dec": lambda p:(p+255)&0xff,
       "asl": lambda p:(p<<1)&0xff, "lsr": lambda p:p>>1}
RD_ONLY = ["ph$04a65","ph$081ff","ph$0afc4","ph$0b01b","ph$0d963","ph$1e923"]
LO, HI = 0x00bf, 0x00c5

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

# ① 自己的字节枚举
def scan():
    hits = set()
    for op in WOPS:
        want3 = WOPS[op][2] == 3
        pat = [op, 0xbf] + ([0x00] if want3 else [])
        want = [op, 0xbf]  # 两字节形态：zp 操作数＝bf；三字节形态：操作数＝$00bf（小端低字节 bf＋高字节 00）
        for q in range(len(P) - len(pat)):
            if all(P[q + k] == pat[k] for k in range(len(pat))):
                if want3 and not (P[q + 2] == 0x00):
                    continue
                hits.add("ph$" + format(q, "05x"))
    return hits
mine = scan()
# ⑤ 的件先读：candStatic 取第一件核一次即可（三带同 ROM 同清单）
tot = 0
for tb, fr in BANDS:
    sp = os.path.join(D, "A_bfstream_%s_f%d.jsonl" % (tb, fr))
    cp = os.path.join(D, "A_bf_%s.jsonl" % tb)
    c100 = os.path.join(D, "A_tx_y_%s.jsonl" % tb)
    for f in (sp, cp, c100):
        if not os.path.exists(f): raise SystemExit("FAIL 复算 缺输入 " + f)
    S = rd(sp); C = rd(cp); M = C[0]
    if S[0].get("schema") != "dd2-bf-stream/v1":
        raise SystemExit("FAIL 复算 %s %s 不是 dd2-bf-stream/v1（流文件名混用？）" % (tb, os.path.basename(sp)))
    Ws = S[1:-1]
    if sorted(mine - set(RD_ONLY)) != M["candStatic"]:
        raise SystemExit("FAIL 复算 %s 字节枚举资料项不等：复算 %s 件 %s" %
                         (tb, sorted(mine - set(RD_ONLY)), M["candStatic"]))
    cells = {a: 0xff for a in range(LO, HI + 1)}
    byIp, valHist, cellHist, slotHist = {}, {}, {}, {}
    for r, cY in zip(Ws, C[1:]):
        for k in ("i", "f", "cell", "slot", "pre", "post", "ip", "mn", "md", "a", "x", "y"):
            if r[k] != cY[k]: raise SystemExit("FAIL 复算 %s i=%s 字段 %s 流⇄件不等" % (tb, r["i"], k))
        ip = int(r["ip"][3:], 16)
        op = P[ip]
        if op not in WOPS: raise SystemExit("FAIL 复算 %s i=%s ip=%s 操作码 $%02x 不是写" % (tb, r["i"], r["ip"], op))
        mn, md, ln = WOPS[op]
        if mn != r["mn"] or md != r["md"]:
            raise SystemExit("FAIL 复算 %s i=%s 解码 %s/%s ≠ 行 %s/%s" % (tb, r["i"], mn, md, r["mn"], r["md"]))
        zp = P[ip + 1]
        ea = zp if md == "z" else (zp + r["x"]) & 0xff
        cell = int(r["cell"].lstrip("$"), 16)
        if ea != cell or not (LO <= cell <= HI):
            raise SystemExit("FAIL 复算 %s i=%s ea 复算=%02x ≠ cell=%02x" % (tb, r["i"], ea, cell))
        if mn == "sta" and r["post"] != r["a"]: raise SystemExit("FAIL 复算 %s i=%s sta 值≠A" % (tb, r["i"]))
        if mn == "sty" and r["post"] != r["y"]: raise SystemExit("FAIL 复算 %s i=%s sty 值≠Y" % (tb, r["i"]))
        if mn == "stx" and r["post"] != r["x"]: raise SystemExit("FAIL 复算 %s i=%s stx 值≠X" % (tb, r["i"]))
        if mn in RMW and r["post"] != RMW[mn](r["pre"]): raise SystemExit("FAIL 复算 %s i=%s rmw 值不符" % (tb, r["i"]))
        cells[cell] = r["post"]
        byIp[r["ip"]] = byIp.get(r["ip"], 0) + 1
        valHist.setdefault(r["ip"], {}); valHist[r["ip"]][r["post"]] = valHist[r["ip"]].get(r["post"], 0) + 1
        cellHist[r["cell"]] = cellHist.get(r["cell"], 0) + 1
        slotHist[r["slot"]] = slotHist.get(r["slot"], 0) + 1
    fin = [cells[a] for a in range(LO, HI + 1)]
    if fin != M["finalCells"]: raise SystemExit("FAIL 复算 %s 末态回放 %s ≠ 件 %s" % (tb, fin, M["finalCells"]))
    def norm(h, key=int):
        if isinstance(h, dict):
            return {str(k): norm(v, key) for k, v in sorted(h.items(), key=lambda kv: str(kv[0]))}
        return h
    for k, mine_ in (("byIp", byIp), ("cellHist", cellHist), ("slotHist", slotHist)):
        if norm(mine_) != norm(M[k]): raise SystemExit("FAIL 复算 %s meta.%s 不等" % (tb, k))
    if norm(valHist) != norm(M["valHist"]): raise SystemExit("FAIL 复算 %s meta.valHist 不等" % tb)
    # ⑤ 跨批：p100 tx 行的 bf 读数 ⇄ 本批「该帧之前（含同帧）」写
    C100 = rd(c100)
    txr = [r for r in C100[1:] if r.get("t") == "y"]
    if not txr: raise SystemExit("FAIL 复算 %s p100 件里没有 tx 行" % tb)
    for r in txr:
        cands = [w for w in Ws if w["slot"] == r["slot"] and w["f"] <= r["f"]]
        if not cands: raise SystemExit("FAIL 复算 %s tx i=%s 之前没有任何 $bf 写" % (tb, r["i"]))
        last = cands[-1]
        samef = [w["post"] for w in cands if w["f"] == r["f"]]
        if not (last["post"] == r["bf"] or r["bf"] in samef):
            raise SystemExit("FAIL 复算 %s tx i=%s 读到 bf=%d 但流内该帧之前写 post=%s 不含" %
                             (tb, r["i"], r["bf"], sorted(set([last["post"]] + samef))))
    tot += len(Ws)
print("PASS 复算 $bf 写 %d 笔＋末态回放＋tx 跨批互证 ROM md5 %s" % (tot, ROMMD5))
