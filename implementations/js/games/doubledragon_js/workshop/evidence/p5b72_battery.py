#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b72 变异电池：给「流自洽／窗位一致／切段复算／d 恒等／域边界／分组恒等／折半链／
结束方式与直方图／钉档对账／两通道逐字段」装牙齿。
口径照 P5b71 电池：变异只改临时目录里的事件流副本，绝不改共享工作区已发表件与入库钉档；
CAUGHT＝红的判据集合与指定集合**完全相等**；want 先写，首跑偏差逐条归因写进用例名。
★本批比 P5b71 多一条腿：两通道比对 `X`（分析器 vs 证人）纳入电池射程，
  并用 M-CH（只篡改分析器导出件）证明 X 这条腿真的有牙。
★射程：只在带 0（唯一 from>0 的带，能同时试到发布旗标腿）；带 1/2/3 由 runs.sh 两跑 SAME＋逐带钉档覆盖。
用法: python3 evidence/p5b72_battery.py [基线runDir=/tmp/p70_run]"""
import ast, json, os, shutil, subprocess, sys, tempfile
BASE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p70_run"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TRAJ = os.path.join(WS, "evidence", "p5b72_d_traj.py")
WIT = os.path.join(WS, "evidence", "p5b72_witness.py")
CHAN = os.path.join(WS, "evidence", "p5b72_channel.py")
BAND = 0
os.environ["P72_BANDS"] = str(BAND)
def load(p): return json.load(open(p, encoding="utf-8"))
def save(p, o): json.dump(o, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writl(p, r): open(p, "w", encoding="utf-8").write("\n".join(json.dumps(x, ensure_ascii=False) for x in r) + "\n")
def tags_of(out, marker):
    if marker not in out: return None
    tail = out.split(marker, 1)[1].split("\n", 1)[0].strip()
    try: return ast.literal_eval(tail.replace("FAILtags= ", "[").replace("}", "]") if False else tail)
    except Exception: return None
def verdict(d):
    """跑一遍三件，返回红的判据集合（含两通道 X）。"""
    aj = os.path.join(d, "agg.json")
    r1 = subprocess.run([sys.executable, TRAJ, d, "--json", aj], capture_output=True, text=True)
    r2 = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    out2 = r2.stdout + r2.stderr
    if "FAILtags=" not in out2: return ["?证人没打 FAILtags"], "witness-crash"
    try:
        tg = sorted({m.split("[")[0] for m in ast.literal_eval(out2.split("FAILtags=", 1)[1].split("\n", 1)[0].strip())})
    except Exception:
        return ["?FAILtags行解析失败"], out2
    pdir = os.path.join(d, "pin"); os.makedirs(pdir, exist_ok=True)
    os.environ["P72_PINOUT"] = "1"; os.environ["P72_PINDIR"] = pdir
    subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    os.environ.pop("P72_PINOUT", None); os.environ.pop("P72_PINDIR", None)
    if r1.returncode != 0:
        tg.append("分析器崩")
    else:
        r3 = subprocess.run([sys.executable, CHAN, aj, pdir], capture_output=True, text=True)
        n = r3.stdout.split("CHANviol=", 1)[1].strip() if "CHANviol=" in r3.stdout else None
        if n is None: tg.append("?通道件没打 CHANviol")
        elif int(n) > 0: tg.append("X")
    tg = sorted(set(tg))
    # 两通道件在带外读数上会因 P72_BANDS=0 只判带 0，符合射程
    return tg, out2
class NoTeeth(Exception): pass
CASES = []
def case(name, want, fn): CASES.append((name, want, 0, fn))
def pick(L, **kw):
    out = []
    for e in L:
        ok = True
        for k, v in kw.items():
            if k == "fam_dist":
                if not (e["t"] == "V" and e["fam"] == "dist" and not e.get("rmwRead")): ok = False
            elif k == "kind":
                if e.get("kind") != v: ok = False
            elif e.get(k) != v: ok = False
        if ok: out.append(e)
    return out
# ── 用例 ────────────────────────────────────────────────────────────────────
def m01(o, L, b):
    K = pick(L, t="K", kind="kernel")
    L.remove(K[0])
case("M01 删一条内核入口（计数账）", ["A", "I"], m01)
def m02(o, L, b):
    K = pick(L, t="K", kind="kernel"); V = pick(L, t="V")
    K[0]["s"] = V[0]["s"]
case("M02 把一条内核的 s 改成与某笔写重合（首跑归因：该写的 s 更晚，内核被推到别的段 ⇒ 唯一性 A 之外还红 E/I）", ["A", "E", "I"], m02)
def m03(o, L, b):
    K = pick(L, t="K", kind="kernel"); K[0]["kind"] = "tailX"
case("M03 把一条 K 的 kind 改成非法值（首跑归因：两侧都不再把它算作内核入口 ⇒ 绝对读数同步变小，钉档 I 同红）", ["A", "I"], m03)
def m04(o, L, b):
    K = pick(L, t="K", kind="kernel", ws=297)
    if not K: raise NoTeeth("ws=297 的窗里没有内核入口")
    O = pick(L, t="O", s=297)
    if not O: raise NoTeeth("找不到 ws=297 的开括号")
    L.remove(O[0])
case("M04 删掉一个含内核入口的开括号（首跑归因：窗内计数按 ws 非空、与被删的 O 无关 ⇒ 钉档 abs 不动，只红 B 的窗数与 ws 指向两腿）", ["B"], m04)
def m05(o, L, b):
    K = [e for e in pick(L, t="K", kind="kernel") if e.get("ws") is not None]
    O = pick(L, t="O")
    tgt = [x for x in O if x["slot"] != K[0]["slot"]][0]
    K[0]["ws"] = tgt["s"]
case("M05 把一条窗内内核的 ws 改指到别的槽的窗（首跑归因同上：ws 仍非空 ⇒ 只红 B）", ["B"], m05)
def m06(o, L, b):
    K = [e for e in pick(L, t="K", kind="kernel") if e["slot"] == 0]
    K[0]["slot"] = 60
case("M06 把一条内核索引改成族外大数（域边界＋无段计数）", ["I"], m06)
def m07(o, L, b):
    K = [e for e in pick(L, t="K", kind="kernel") if e["slot"] == 0 and e["d"] > 0]
    if not K: raise NoTeeth("没有 d>0 的槽 0 内核入口")
    K[0]["slot"] = 60
case("M07 把一条 d>0 的内核索引改成族外（首跑归因：改槽后 ws 指向的窗与该槽不一致 ⇒ 顺带红 B）", ["B", "I"], m07)
def m08(o, L, b):
    W = pick(L, fam_dist=True)
    w = [e for e in W if e["post"] > 0][0]
    w["post"] = w["post"] + 1
case("M08 改一笔距离写的值（d 恒等）", ["D", "I"], m08)
def m09(o, L, b):
    W = pick(L, fam_dist=True)
    L.remove(W[0])
case("M09 删一笔距离写（段被并掉；首跑归因见 §电池注记）", ["I"], m09)
def m10(o, L, b):
    W = [e for e in L if e["t"] == "V" and e["fam"] == "dist" and e["slot"] == 2]
    W.sort(key=lambda x: x["s"])
    K2 = [e for e in L if e["t"] == "K" and e.get("kind") == "kernel" and e["slot"] == 2]
    if not W or not K2: raise NoTeeth("槽 2 没有写或没有内核入口")
    top = max(e["s"] for e in L)
    for i, e in enumerate(W): e["s"] = top + 1 + i   # 整槽的写全搬到流尾：该槽内核全部落到首笔写之前
case("M10 把槽 2 的全部距离写搬到流尾（该槽仍是族内写手槽，但它的内核全在无段区 ⇒ 无段索引集多出族内槽）", ["E", "I"], m10)
def m11(o, L, b):
    W = pick(L, fam_dist=True); W[0]["fam"] = "ang"
case("M11 把一笔距离写改名成 ang（从写手名册摘走）", ["I"], m11)
def m12(o, L, b):
    W = [e for e in pick(L, fam_dist=True) if e["site"] == "ph$081ce" and e["pre"] == 0]
    W[0]["pre"] = 3
case("M12 改一笔折半写的 pre（pre→post 形态矩阵）", ["I"], m12)
def m13(o, L, b):
    W = pick(L, fam_dist=True); W[0]["site"] = "ph$0ffff"
case("M13 把一笔距离写的站名改成从未出现的站（结束方式分布）", ["I"], m13)
def m14(o, L, b):
    W = [e for e in pick(L, fam_dist=True) if e["slot"] == 1]
    if not W: raise NoTeeth("带 0 槽 1 没有距离写")
    for e in W: L.remove(e)
case("M14 删空一个槽的全部距离写（首跑归因：该槽唯一一笔本身就是带尾段，删后「带尾段数==有写手槽数」两边同时减一 ⇒ H 是恒等腿抓不到一致性删除，只红 I；H 的牙齿在实现自洽，见量具自纠 43）", ["I"], m14)
def m15(o, L, b):
    o["kernel"]["entries"] += 1
case("M15 篡改发表汇总 kernel.entries（流与汇总的账）", ["A"], m15)
def m16(o, L, b):
    o["meta"]["windows"]["total"] += 1
case("M16 篡改发表汇总 meta.windows.total", ["B"], m16)
def m17(o, L, b):
    W = pick(L, fam_dist=True); W[0]["post"] = W[0]["post"]      # 恒等改写：真值没动
case("M17 恒等变异（把某笔写的 post 改成它自己）＝设计上应为全绿的空变异探针", [], m17)
def m18(o, L, b):
    pass
CASES.append(("M18 两通道自检：不改事件流，只篡改分析器导出件的 nK ⇒ 只应红 X", ["X"], 1, None))
# ── 跑 ──────────────────────────────────────────────────────────────────────
def fresh():
    d = tempfile.mkdtemp(prefix="p72mut.")
    shutil.copy(os.path.join(BASE, "b%d.json" % BAND), os.path.join(d, "b%d.json" % BAND))
    shutil.copy(os.path.join(BASE, "b%d.jsonl" % BAND), os.path.join(d, "b%d.jsonl" % BAND))
    return d
tb = 0; cnt = {"BASE": 0, "CAUGHT": 0, "MISSED": 0, "BAD": 0}
d = fresh()
tg, _ = verdict(d)
shutil.rmtree(d, ignore_errors=True)
print("%-8s %-4s 基线（应全绿）  got=%s" % ("BASE", "ok" if not tg else "BAD", tg))
cnt["BASE"] = 1 if not tg else 0
if tg: cnt["BAD"] += 1; tb += 1
for name, want, mode, fn in CASES:
    d = fresh()
    try:
        if mode == 1:                                    # 只篡改分析器导出件
            aj = os.path.join(d, "agg.json")
            subprocess.run([sys.executable, TRAJ, d, "--json", aj], capture_output=True, text=True)
            a = load(aj); a[str(BAND)]["nK"] += 1; save(aj, a)
            pdir = os.path.join(d, "pin"); os.makedirs(pdir, exist_ok=True)
            os.environ["P72_PINOUT"] = "1"; os.environ["P72_PINDIR"] = pdir
            subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
            os.environ.pop("P72_PINOUT", None); os.environ.pop("P72_PINDIR", None)
            r3 = subprocess.run([sys.executable, CHAN, aj, pdir], capture_output=True, text=True)
            tg = ["X"] if int(r3.stdout.split("CHANviol=", 1)[1].strip()) > 0 else []
        else:
            p = os.path.join(d, "b%d.json" % BAND); e = os.path.join(d, "b%d.jsonl" % BAND)
            o = load(p); L = readl(e); fn(o, L, BAND); save(p, o); writl(e, L)
            tg, _ = verdict(d)
    except NoTeeth as ex:
        tg = ["没样"]
    except Exception as ex:
        tg = ["崩:%s" % type(ex).__name__]
    shutil.rmtree(d, ignore_errors=True)
    got = sorted(set(tg)); ok = (got == sorted(want))
    lab = "CAUGHT" if ok else ("VACUOUS" if got == [] and want else ("MISSED" if not got else "BAD"))
    cnt["CAUGHT" if ok else ("MISSED" if not got else "BAD")] += 1
    if not ok: tb += 1
    print("%-8s %-66s want=%s got=%s" % (lab, name, sorted(want), got))
print("TOTAL %s" % cnt)
print("电池红在判据集合≠指定集合的条目数= %d" % tb)
sys.exit(1 if tb else 0)
