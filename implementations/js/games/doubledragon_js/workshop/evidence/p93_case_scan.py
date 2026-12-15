#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b93 案例选取器：干预落点不是手挑的，是从同带 base 流按写死的规则筛出来的。
规则（先写死再跑，避免拿干预结果回头挑案例）：

  通用隔离条 R0  该拍**只有被干预这一个槽被路由**（同拍没有别的路由＝当拍其余槽的对照不含混淆变量）
  setb5 向 R1    该槽当拍门读放行（bit7=1,bit5=0）＋当拍恰一条内核入口且 d>0＋当拍该槽有 Δ≠0 的 arm 写回
                 ⇒ 挡掉的东西必须有位移内容，否则「挡住一次位移」这句话没内容
  clrb5 向 R2    该槽当拍门读被 bit5 挡住（bit7=1,bit5=1）＋其 $43,slot 句柄 ∈ base 的 100% 内核句柄表
                 ⇒ 放行后该不该有位移由 base 自己的句柄表与 d 分布给预测；本脚本同时给出该句柄的
                   内核入口 d>0 率作为先验（率只作预言，不作判据）
  名册推导 R3    每条带**只按规则**给出三条干预：①R1 里最早一条；②R1 里签名 (句柄低 7 位, 非零写回
                 的轴向集合) 与 ① 不同者中最早一条（第二条要换一个不同形状的样本，不再手挑）；
                 ③R2 里最早一条。名册里的 int 落点必须与 R3 推导结果**逐条相等**，多一条少一条都红。

用法: python3 evidence/p93_case_scan.py --dir=/tmp/p93_acc [--pass=A]
退出码：0＝名册里每条 int 的落点都在候选集内；1＝有落点不在候选集（＝手挑）；2＝读不动输入
"""
import argparse, glob, json, os, sys

ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p93_acc")
ap.add_argument("--pass", dest="passname", default="A")
A = ap.parse_args()
files = sorted(glob.glob(os.path.join(A.dir, A.passname + "_*.jsonl")))
if not files:
    sys.stderr.write("目录里没有 " + A.passname + "_*.jsonl\n")
    sys.exit(2)
streams = {}
for fp in files:
    arr = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]
    mt = next((o for o in arr if o.get("t") == "meta"), None)
    if mt is None:
        sys.stderr.write(os.path.basename(fp) + " 缺 meta\n")
        sys.exit(2)
    streams[os.path.basename(fp)] = {"meta": mt, "ev": [o for o in arr if o.get("t") in ("g", "r", "k", "T", "c")]}

bases = {k: v for k, v in streams.items() if v["meta"]["mode"] == "base"}
ints = [v for v in streams.values() if v["meta"]["mode"] == "int"]
if not bases:
    sys.stderr.write("没有 base 流，选不出候选集\n")
    sys.exit(2)

bad = []
for name, v in sorted(bases.items()):
    ev = v["ev"]
    g = [o for o in ev if o["t"] == "g"]
    r = [o for o in ev if o["t"] == "r"]
    k = [o for o in ev if o["t"] == "k"]
    T = [o for o in ev if o["t"] == "T" and o["arm"]]
    rt, kt, tt = {}, {}, {}
    for o in r:
        rt.setdefault((o["tk"], o["s"]), []).append(o)
    for o in k:
        kt.setdefault((o["tk"], o["s"]), []).append(o)
    for o in T:
        tt.setdefault((o["tk"], o["s"]), []).append(o)
    routek = {}
    for o in r:
        routek[o["tk"]] = routek.get(o["tk"], 0) + 1
    bk = set(kt)
    htab = {}
    for o in r:
        c = htab.setdefault(o["h"], [0, 0])
        c[0] += 1
        if (o["tk"], o["s"]) in bk:
            c[1] += 1
    tab100 = set(h for h, (n, kk) in htab.items() if kk == n)
    # 句柄 → [路由数, 配到路由的内核入口 d>0 数]（一次算好，别在门读循环里现扫）
    hrate = {}
    for key, rs in rt.items():
        ks = kt.get(key)
        if not ks:
            continue
        c = hrate.setdefault(rs[0]["h"], [0, 0])
        c[0] += 1
        if ks[0]["d"] > 0:
            c[1] += 1
    c1, c2 = [], []
    for o in g:
        key = (o["tk"], o["s"])
        if routek.get(o["tk"], 0) != 1:
            continue                                  # R0 隔离
        if o["p"] == 1 and len(rt.get(key, [])) == 1 and len(kt.get(key, [])) == 1 \
           and kt[key][0]["d"] > 0 and any(x["delta"] != 0 for x in tt.get(key, [])):
            nz = [x for x in tt[key] if x["delta"] != 0]
            c1.append((o["tk"], o["s"], o["i"], o["f"], kt[key][0]["d"],
                       ",".join(x["ax"] for x in nz), ",".join(str(x["delta"]) for x in nz),
                       (rt[key][0]["h"] & 0x7f, tuple(sorted(set(x["ax"] for x in nz))))))
        if ((o["v"] >> 7) & 1) and ((o["v"] >> 5) & 1) and (o["h"] & 0x7f) in tab100:
            h = o["h"] & 0x7f
            n_route, n_d = hrate.get(h, [0, 0])
            c2.append((o["tk"], o["s"], o["i"], o["f"], h, str(n_d) + "/" + str(n_route)))
    c1.sort()
    c2.sort(key=lambda z: (z[0],))
    print("== " + v["meta"]["tape"] + " f" + str(v["meta"]["budget"])
          + " 拍数 " + str(sum(1 for o in ev if o["t"] == "c")))
    print("   R1 setb5 候选（隔离＋内核 d>0＋当拍有 Δ≠0 写回）" + str(len(c1)) + " 条；槽分布 "
          + json.dumps({str(s): sum(1 for z in c1 if z[1] == s) for s in sorted(set(z[1] for z in c1))}))
    for z in c1[:3]:
        print("     拍" + str(z[0]) + " 槽" + str(z[1]) + " 门读第" + str(z[2]) + "次 f" + str(z[3])
              + " d=" + str(z[4]) + " 轴向 " + z[5] + " Δ=" + z[6])
    print("   R2 clrb5 候选（隔离＋被 bit5 挡住＋句柄∈100% 内核表）" + str(len(c2)) + " 条；槽分布 "
          + json.dumps({str(s): sum(1 for z in c2 if z[1] == s) for s in sorted(set(z[1] for z in c2))}))
    for z in c2[:3]:
        print("     拍" + str(z[0]) + " 槽" + str(z[1]) + " 门读第" + str(z[2]) + "次 f" + str(z[3])
              + " 句柄 h" + str(z[4]) + "（该句柄内核入口 d>0 率 " + z[5] + "）")
    # R3 名册推导
    decl = []
    seen_sig = set()
    for z in c1:
        if not seen_sig:
            decl.append(("setb5", z[1], z[2], "R1 最早", z))
            seen_sig.add(z[7])
            continue
        if z[7] not in seen_sig:
            decl.append(("setb5", z[1], z[2], "R1 次形状", z))
            break
    if c2:
        decl.append(("clrb5", c2[0][1], c2[0][2], "R2 最早", c2[0]))
    print("   R3 名册推导：" + ("；".join(op + " 槽" + str(sl) + " 门读第" + str(ai) + "次（" + why
          + "，拍" + str(z[0]) + " f" + str(z[3]) + "）" for op, sl, ai, why, z in decl) or "空"))
    if not c1 and not c2:
        bad.append(v["meta"]["tape"] + " 两类候选都为空")
    v["decl"] = set((op, sl, ai) for op, sl, ai, _w, _z in decl)
    v["tape"] = v["meta"]["tape"]
    v["budget"] = v["meta"]["budget"]

got = {}
for it in ints:
    mt = it["meta"]
    got.setdefault((mt["tape"], mt["budget"]), set()).add((mt["op"], mt["slot"], mt["at"]))
# ★按 (带, 帧预算) 对账：bases 的键是文件名，got 的键是 (tape, budget)——
#   首版直接拿文件名去 got 里取，恒得空集＝"名册 []"，这条腿等于没跑（§8 第 10 条）。
by_tb = {}
for name, v in sorted(bases.items()):
    k2 = (v["tape"], v["budget"])
    if k2 in by_tb:
        sys.stderr.write("同一 (带,预算) 有两条 base 流：" + name + " 与已收的那条，无法定名册归属\n")
        sys.exit(2)
    by_tb[k2] = v
for key in sorted(by_tb):
    bv = by_tb[key]
    have = got.get(key, set())
    want = bv["decl"]
    if have != want:
        bad.append(bv["tape"] + " f" + str(bv["budget"]) + " 的 int 落点与 R3 推导不等：名册 "
                   + json.dumps(sorted(have)) + "｜R3 " + json.dumps(sorted(want))
                   + "（差集＝" + json.dumps(sorted(have ^ want)) + "）")
    else:
        print("   名册对上 R3：" + bv["tape"] + " f" + str(bv["budget"]) + " "
              + json.dumps(sorted(have)))
if bad:
    for b in bad:
        print("[FAIL] " + b)
    sys.exit(1)
print("[总计] 候选集复核 FAIL=0")
