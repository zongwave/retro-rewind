#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b104 独立复算（python 独立实现，与 JS 通道件零共享代码）：
  ① 自己重建 ROM（node tools/rom_image.js --restore）＋ md5 钉 b83eaf48d6047101ad604c830ba44e3a
  ② 自己的操作码表（OPC，逐条按标准 6502；表外操作码＝红）＋自己的机器层读序列
     （来源：core/cpu/mos6502.js ea() 84-104 行＋sta 265 行支/rmw() 107 行；
       tools/compile_prg.js eaCode() 43-64 行＋opndCode()/store 支——纯存只发助读，不发数据读）
  ③ 从原始读事件自行切实例（键 f|ip|pc|x|y；序列走完再遇同键＝同指令第二次执行），
     逐笔按序列位置判址＋判角色，⇄通道件 st 行逐字段（计数/槽分布/值分布/帧跨度）
  ④ 逐格三角色＋nRole＋实例数 ⇄件 sum
  ⑤ 跨批复算⇄p101 已入库写件：每笔 data/ptr 读的 val 必须落该格该帧「帧末值∪本帧写前∪本帧写后」
  ⑥ 三带答案钉（读数/三角色/实例/站数/读者 ip 数/逐格值集/首末帧）——漂移即红
  零规则：不复算游戏语义，不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()。
用法: python3 evidence/p104_recount.py --dir=/tmp/p104_acc
"""
import argparse, hashlib, json, os, subprocess, tempfile
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__)); WS = os.path.abspath(os.path.join(HERE, ".."))
BANDS = ["tape_fuzz_long", "tape_advL4", "tape_play1"]
ROMMD5 = "b83eaf48d6047101ad604c830ba44e3a"
LO, HI = 0x00bf, 0x00c5
# ② 标准 6502 操作码（本批窗口读者只用得到这些；表外＝红，逼后来者显式补表）
OPC = {0xa5:("lda","z",2),0xb5:("lda","X",2),0xb4:("ldy","X",2),0xa4:("ldy","z",2),
       0xb9:("lda","B",3),0xbd:("lda","A",3),0xbc:("ldy","A",3),0xb6:("ldy","X",2),
       0xa6:("ldx","z",2),0xb2:("ldx","J",2),0xa2:("ldx","i",2),0xa9:("lda","i",2),
       0x95:("sta","X",2),0x85:("sta","z",2),0x9d:("sta","A",3),0x99:("sta","B",3),
       0x8d:("sta","a",3),0x94:("sty","X",2),0x9c:("sty","a",3),0x96:("stx","X",2),
       0xc0:("cpy","i",2),0xc4:("cpy","z",2),0xe0:("cpx","i",2),0xc9:("cmp","i",2),
       0xe6:("inc","z",2),0xc6:("dec","z",2),0xee:("inc","a",3),0xce:("dec","a",3),
       0x06:("asl","z",2),0x16:("asl","X",2),0x46:("lsr","z",2),0x56:("lsr","X",2),
       0x26:("rol","z",2),0x36:("rol","X",2),0x66:("ror","z",2),0x76:("ror","X",2)}
ST_WR = {"sta","stx","sty","sax","sha","slo","sre","rla","rre","inc","dec","asl","lsr","rol","ror"}
ST_ONLY = {"sta","stx","sty","sax","sha"}
# ⑥ 三带答案钉（本批首次独立复算落定；任何漂移＝红）
PINS = {
 'tape_fuzz_long': dict(reads=29753, na=0, data=20523, dummy=9230, ptr=0, instances=20527,
   st_data=40, st_dummy=34, st_ptr=0, ips=44, cellv={0: [0], 2: [0, 2, 30], 3: [2], 6: [30]}),
 'tape_advL4': dict(reads=37189, na=0, data=24404, dummy=12785, ptr=0, instances=24410,
   st_data=45, st_dummy=37, st_ptr=0, ips=49, cellv={0: [0], 2: [0, 2, 3, 30], 3: [2, 3], 6: [30]}),
 'tape_play1': dict(reads=52694, na=0, data=35478, dummy=17216, ptr=0, instances=35481,
   st_data=38, st_dummy=31, st_ptr=0, ips=41, cellv={0: [0], 2: [0, 2, 30], 3: [2]}),
}
def h4(n): return "$" + format(n & 0xffff, "04x")
def pv(s): return int(str(s).replace("$", ""), 16)
def h5(n): return "ph$" + format(n, "05x")
def dec(P, ip):
    op = P[ip]
    if op not in OPC:
        raise SystemExit("FAIL 复算表外操作码 ph$%05x = $%02x（请补 OPC 表并逐条核标准 6502）" % (ip, op))
    mn, md, ln = OPC[op]
    return {"mn": mn, "md": md, "len": ln, "zp": P[ip+1] if ln >= 2 else 0,
            "abs": (P[ip+2] << 8 | P[ip+1]) if ln == 3 else 0}
def read_seq(d, x, y, mem):
    store = d["mn"] in ST_WR; zp = d["zp"]; ab = d["abs"]; md = d["md"]
    def D(a): return [] if (store and d["mn"] in ST_ONLY) else [(a, "data")]
    if md == "z": return D(zp)
    if md == "X": return [(zp, "dummy")] + D((zp + x) & 0xff)
    if md == "Y": return [(zp, "dummy")] + D((zp + y) & 0xff)
    if md == "a": return D(ab)
    if md in ("A", "B"):
        ea = (ab + (x if md == "A" else y)) & 0xffff; L = []
        if (ea & 0xff00) != (ab & 0xff00) or store: L.append(((ab & 0xff00) | (ea & 0xff), "dummy"))
        return L + D(ea)
    if md == "I":
        ep = (zp + x) & 0xff; ea = mem[ep] | (mem[(ep+1) & 0xff] << 8)
        return [(zp, "dummy"), (ep, "ptr"), ((ep+1) & 0xff, "ptr")] + D(ea)
    if md == "J":
        base = mem[zp] | (mem[(zp+1) & 0xff] << 8); ea = (base + y) & 0xffff; L = []
        if (ea & 0xff00) != (base & 0xff00) or store: L.append(((base & 0xff00) | (ea & 0xff), "dummy"))
        return [(zp, "ptr"), ((zp+1) & 0xff, "ptr")] + L + D(ea)
    return []
ap = argparse.ArgumentParser(); ap.add_argument("--dir", required=True)
DR = os.path.abspath(ap.parse_args().dir)
def rd(p):
    with open(p, encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]
with tempfile.TemporaryDirectory() as t:
    o = os.path.join(t, "dd2.nes")
    r = subprocess.run(["node", os.path.join(WS, "tools", "rom_image.js"), "--restore", o],
                       capture_output=True, text=True, cwd=WS)
    if r.returncode != 0 or not os.path.exists(o):
        raise SystemExit("FAIL ROM 镜像重建不出来：" + (r.stdout + r.stderr)[-200:])
    blob = open(o, "rb").read()
if hashlib.md5(blob).hexdigest() != ROMMD5:
    raise SystemExit("FAIL ROM md5 不符本批钉值：" + hashlib.md5(blob).hexdigest())
P = blob[16:]; MEM = bytes(0x10000)
bad = []
for tb in BANDS:
    src = os.path.join(DR, "A_bfread_%s.jsonl" % tb)
    if not os.path.exists(src): src = "/tmp/p104/A_bfread_%s.jsonl" % tb
    art = os.path.join(DR, "p104_bfread_%s.jsonl" % tb)
    if not os.path.exists(art): art = os.path.join(WS, "evidence", "p104_bf_read_channel_%s.jsonl" % tb)
    rows = rd(src); sm = rows[-1]; EV = rows[1:-1]
    A = rd(art); asm_ = A[-1]; AST = [a for a in A[1:-1]]
    # p101 写件值线
    p1 = rd(os.path.join(WS, "evidence", "p101_bf_channel_%s.jsonl" % tb))
    W = sorted([x for x in p1 if x.get("t") == "w"], key=lambda x: x["i"])
    allow = defaultdict(set); cur = [0xff]*7; seen = set()
    byf = {}
    for w in W:
        s = pv(w["cell"]) - LO
        allow[(s, w["f"])].add(cur[s]); allow[(s, w["f"])].add(w["pre"] & 0xff); allow[(s, w["f"])].add(w["post"] & 0xff)
        cur[s] = w["post"] & 0xff; byf[w["f"]] = cur[:]
    last = [0xff]*7; ends = {}
    for fr in range(0, max([e["f"] for e in EV] + [w["f"] for w in W]) + 1):
        if fr in byf: last = byf[fr]
        ends[fr] = last[:]
    for fr in ends:
        for s in range(7): allow[(s, fr)].add(ends[fr][s])
    ros = defaultdict(lambda: {"n":0,"slots":defaultdict(int),"vals":defaultdict(int),
                               "fmin":10**9,"fmax":-1})
    nrole = defaultdict(int); nbox = [0]; cur_inst = None; tl = 0; tlmiss = []
    cellv_exact = defaultdict(set)
    def seqs(d, x, y): return [(a, r) for a, r in read_seq(d, x, y, MEM) if LO <= a <= HI]
    def flush(c):
        if not c: return
        nbox[0] += 1
        if len(c["got"]) != len(c["exp"]):
            bad.append("%s 实例少读 f=%d ip=%s 期望 %s 实得 %s" %
                       (tb, c["f"], h5(c["ip"]), c["exp"], c["got"]))
    for e in EV:
        ip = int(e["ip"][3:], 16); d = dec(P, ip)
        key = (e["f"], ip, e["pc"], e["x"], e["y"])
        if cur_inst and cur_inst["key"] == key and len(cur_inst["got"]) < len(cur_inst["exp"]):
            pass
        else:
            flush(cur_inst)
            cur_inst = {"key": key, "f": e["f"], "ip": ip, "x": e["x"], "y": e["y"],
                        "exp": seqs(d, e["x"], e["y"]), "got": []}
        k = len(cur_inst["got"])
        if k >= len(cur_inst["exp"]):
            bad.append("%s 溢出读 f=%d ip=%s cell=%s" % (tb, e["f"], h5(ip), e["cell"])); continue
        (a, role) = cur_inst["exp"][k]
        if a != pv(e["cell"]):
            bad.append("%s 址不符 f=%d ip=%s 第%d笔 期望 %s 实得 %s" %
                       (tb, e["f"], h5(ip), k, h4(a), e["cell"])); continue
        if role != e.get("role"):
            bad.append("%s 角色不符 f=%d ip=%s 第%d笔 复算 %s 件记 %s" %
                       (tb, e["f"], h5(ip), k, role, e.get("role")))
        nrole[role] += 1; s = ros[(h5(ip), role)]
        s["n"] += 1; s["slots"][a-LO] += 1; s["vals"][e["val"]] += 1
        s["fmin"] = min(s["fmin"], e["f"]); s["fmax"] = max(s["fmax"], e["f"])
        cur_inst["got"].append((a, role))
        if role == "data": cellv_exact[e["slot"]].add(e["val"])
        if role in ("data", "ptr"):
            tl += 1
            if e["val"] not in allow[(e["slot"], e["f"])]:
                tlmiss.append("i=%s f=%d cell=%s val=%d" % (e["i"], e["f"], e["cell"], e["val"]))
    flush(cur_inst)
    if len(bad) > 12: raise SystemExit("FAIL 复算不符（前 12 条）\n  " + "\n  ".join(bad[:12]))
    if tlmiss: raise SystemExit("FAIL ⑤ 跨批复算：读值不落 p101 写事件值线 %d 笔，例：" % len(tlmiss)
                                + "; ".join(tlmiss[:5]))
    # ③⇄件 st 行
    artk = {(s["ip"], s["role"]): s for s in AST}
    if set(artk) != set(ros):
        raise SystemExit("FAIL ③ 站集不符：件多 %s 件缺 %s" %
                         (sorted(set(artk)-set(ros))[:4], sorted(set(ros)-set(artk))[:4]))
    for k, s in ros.items():
        a = artk[k]
        if a["n"] != s["n"]: bad.append("③ %s 计数 %d≠%d" % (k, a["n"], s["n"]))
        if sorted([list(z) for z in a["slots"]]) != sorted([[q, c] for q, c in s["slots"].items()]):
            bad.append("③ %s 槽分布不符" % (k,))
        if sorted([list(z) for z in a["vals"]]) != sorted([[q, c] for q, c in s["vals"].items()]):
            bad.append("③ %s 值分布不符" % (k,))
        if a["fmin"] != s["fmin"] or a["fmax"] != s["fmax"]:
            bad.append("③ %s 帧跨度 %s-%s ≠ %s-%s" % (k, a["fmin"], a["fmax"], s["fmin"], s["fmax"]))
    # ④⇄件 sum
    if dict(nrole) != {k: v for k, v in asm_["nRole"].items() if v}:
        bad.append("④ nRole 不符 复算 %s 件 %s" % (dict(nrole), asm_["nRole"]))
    if asm_["instances"] != nbox[0]: bad.append("④ 实例数 %s≠%s" % (asm_["instances"], nbox[0]))
    brc = [{ro: sum(s["slots"].get(q, 0) for (ip, r2), s in ros.items() if r2 == ro)
            for ro in ("data", "dummy", "ptr")} for q in range(7)]
    if brc != asm_["byRoleCell"]: bad.append("④ byRoleCell 不符 复算 %s 件 %s" % (brc, asm_["byRoleCell"]))
    if asm_["g6"]["tlChecks"] != tl: bad.append("⑤ G6b 校核数 %s≠复算 %s" % (asm_["g6"]["tlChecks"], tl))
    cv_art = {int(q): sorted(v for v, _c in row) for q, row in enumerate(asm_["cellVals"])}
    cv_mine = {q: sorted(v) for q, v in cellv_exact.items()}
    if {k: v for k, v in cv_art.items() if v} != cv_mine:
        bad.append("④ 逐格值集不符 复算 %s 件 %s" % (cv_mine, {k: v for k, v in cv_art.items() if v}))
    # ⑥ 答案钉
    pin = PINS[tb]
    got = dict(reads=len(EV), na=sum(1 for e in EV if not e.get("ip")), data=nrole["data"],
               dummy=nrole["dummy"], ptr=nrole["ptr"], instances=nbox[0],
               st_data=sum(1 for (ip, ro) in ros if ro == "data"),
               st_dummy=sum(1 for (ip, ro) in ros if ro == "dummy"),
               st_ptr=sum(1 for (ip, ro) in ros if ro == "ptr"),
               ips=len({ip for (ip, ro) in ros}),
               cellv=cv_mine)
    if got != pin: bad.append("⑥ 答案钉不符：\n   复算 " + json.dumps(got, sort_keys=True, ensure_ascii=False)
                              + "\n   钉值 " + json.dumps(pin, sort_keys=True, ensure_ascii=False))
    print("PIN  " + tb + " " + json.dumps(got, sort_keys=True, ensure_ascii=False))
    if len(bad) > 12: break
    print("PASS %s 读=%d 实例=%d 站=%d(data %d/dummy %d/ptr %d) G6b 独立校核=%d 失配=0"
          % (tb, len(EV), nbox[0], len(ros), got["st_data"], got["st_dummy"], got["st_ptr"], tl))
if bad:
    raise SystemExit("FAIL 独立复算不符（前 12 条）\n  " + "\n  ".join(bad[:12]))
print("PASS 独立复算三带全过（ROM md5 "+ROMMD5+"／表外操作码 0／实例角色×址序列 0 失配／跨批值线 0 失配／答案钉 3 带全中）")
