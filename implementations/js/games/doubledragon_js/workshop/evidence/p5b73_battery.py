#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b73 变异电池：给「流自洽／窗位一致／切段复算／θ 恒等／域边界／分组恒等／θ×d 交叉／
直方图恒等／钉档对账／两通道逐字段」装牙齿。

口径照 P5b71/P5b72 电池：变异只改临时目录里的事件流副本，绝不改共享工作区已发表件与入库钉档；
CAUGHT＝红的判据集合与指定集合**完全相等**；want 先写，首跑偏差逐条归因写进用例名。
★本批的一条诚实限制：**θ×d 交叉（判据 G）的读数没有独立的构造性牙齿**——θ 读数同时是 D 腿
  （θ 恒等）的输入，任何改 θ 读数的必然同时红 D。所以 G 的牙齿挂在两通道件 `X` 上：
  M13 用「只篡改分析器导出件的 `hThetaPerDsegPos`、不动事件流」证明 X 真的在比这组读数。
★另一条恒等腿盲区（延续 P5b72 第 48 条）：F（分组段数多重集==写站多重集）与 D 一样，
  两边由同一批事件导出，抓不到「同时变」的一致性变异 ⇒ M14 专门量这个盲区。
★射程：只在带 0（唯一 `from>0` 的带，能同时试到发布旗标腿）；带 1/2/3 由 runs.sh 两跑 SAME＋逐带钉档覆盖。
用法: python3 evidence/p5b73_battery.py [基线runDir=/tmp/p70_run]"""
import json, os, shutil, subprocess, sys, tempfile, ast
BASE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p70_run"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TRAJ = os.path.join(WS, "evidence", "p5b73_theta_traj.py")
WIT = os.path.join(WS, "evidence", "p5b73_witness.py")
CHAN = os.path.join(WS, "evidence", "p5b73_channel.py")
BAND = 0
os.environ["P73_BANDS"] = str(BAND)

def load(p): return json.load(open(p, encoding="utf-8"))
def save(p, o): json.dump(o, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writl(p, r): open(p, "w", encoding="utf-8").write("\n".join(json.dumps(x, ensure_ascii=False) for x in r) + "\n")

def verdict(d):
    """跑一遍分析器＋证人（缺省档，对入库钉档）＋证人导钉档＋两通道，返回红的判据集合（含 X）。"""
    aj = os.path.join(d, "agg.json")
    r1 = subprocess.run([sys.executable, TRAJ, d, "--json", aj], capture_output=True, text=True)
    r2 = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    out2 = r2.stdout + r2.stderr
    if "FAILtags=" not in out2:
        return ["?证人没打 FAILtags"], "witness-crash"
    line = out2.split("FAILtags=", 1)[1].split("\n", 1)[0].strip()
    try:
        tg = sorted(set(m.split("[")[0] for m in ast.literal_eval(line)))
    except Exception:
        return ["?FAILtags行解析失败"], out2
    pdir = os.path.join(d, "pin"); os.makedirs(pdir, exist_ok=True)
    os.environ["P73_PINOUT"] = "1"; os.environ["P73_PINDIR"] = pdir
    subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    os.environ.pop("P73_PINOUT", None); os.environ.pop("P73_PINDIR", None)
    if r1.returncode != 0:
        tg.append("分析器崩")
    else:
        r3 = subprocess.run([sys.executable, CHAN, aj, pdir], capture_output=True, text=True)
        n = r3.stdout.split("CHANviol=", 1)[1].split("\n")[0].strip() if "CHANviol=" in r3.stdout else None
        if n is None:
            tg.append("?通道件没打 CHANviol")
        elif int(n) > 0:
            tg.append("X")
    return sorted(set(tg)), out2

class NoTeeth(Exception): pass
CASES = []
def case(name, want, fn): CASES.append((name, want, 0, fn))
def pick(L, **kw):
    out = []
    for e in L:
        ok = True
        for k, v in kw.items():
            if k == "fam_ang":
                if not (e["t"] == "V" and e["fam"] == "ang" and not e.get("rmwRead")): ok = False
            elif k == "fam_dist":
                if not (e["t"] == "V" and e["fam"] == "dist" and not e.get("rmwRead")): ok = False
            elif k == "kernel":
                if not (e["t"] == "K" and e.get("kind") == "kernel"): ok = False
            elif e.get(k) != v:
                ok = False
        if ok: out.append(e)
    return out
def ang_writes(L, slot=None):
    W = [e for e in L if e["t"] == "V" and e["fam"] == "ang" and not e.get("rmwRead")]
    if slot is not None:
        W = [e for e in W if e["slot"] == slot]
    return sorted(W, key=lambda x: x["s"])

# ── 用例 ────────────────────────────────────────────────────────────────────
def m01(o, L, b):
    L.remove(pick(L, kernel=True)[0])
case("M01 删一条内核入口（计数账；首跑归因：删掉的这条在窗内 ⇒ 窗内计数与发表 kernel.win 也不符，B 同红；两通道 X 不红＝两个实现一起跟着流变，X 只比实现差异不比流真伪）", ["A", "B", "I"], m01)

def m02(o, L, b):
    K = pick(L, kernel=True); V = pick(L, t="V")
    K[0]["s"] = V[0]["s"]
case("M02 把一条内核的 s 改成与某笔写重合（A 唯一性；首跑归因：该 s 落在另一条 θ 段里 ⇒ 归属跟着变，红 C/E 而不是 D）", ["A", "C", "E", "I"], m02)

def m03(o, L, b):
    pick(L, kernel=True)[0]["kind"] = "tailX"
case("M03 把一条 K 的 kind 改成非法值（两侧都不再算它作内核入口 ⇒ 绝对读数同步变小，窗内计数与发表值同红 B）", ["A", "B", "I"], m03)

def m04(o, L, b):
    K = [e for e in pick(L, kernel=True) if e.get("ws") is not None]
    O = pick(L, t="O", s=K[0]["ws"])
    if not O: raise NoTeeth("K.ws 指向的开括号不存在")
    L.remove(O[0])
case("M04 删掉一个含内核入口的开括号（★本批 B 腿查 ws 是否指向真实存在的同槽 O：窗内笔数没变、I 不红，红只来自存在性检查 ⇒ 这条牙比 P5b72 的窗位腿硬）", ["B"], m04)

def m05(o, L, b):
    K = [e for e in pick(L, kernel=True) if e.get("ws") is not None]
    O = pick(L, t="O")
    tgt = [x for x in O if x["slot"] != K[0]["slot"]]
    if not tgt: raise NoTeeth("没有别的槽的开括号可指")
    K[0]["ws"] = tgt[0]["s"]
case("M05 把一条窗内内核的 ws 改指到别的槽的窗（窗数不变 ⇒ 只红 ws 指向腿）", ["B"], m05)

def m06(o, L, b):
    K = [e for e in pick(L, kernel=True) if e["slot"] == 0]
    K[0]["slot"] = 60
case("M06 把一条内核索引改成族外大数（它同时变成 prehistory 与域外 ⇒ E 两边同变，只有钉档 I 抓到）", ["I"], m06)

def m07(o, L, b):
    K = [e for e in pick(L, kernel=True) if e["slot"] == 0 and e["d"] > 0]
    if not K: raise NoTeeth("没有 d>0 的槽 0 内核入口")
    K[0]["slot"] = 60
case("M07 把一条 d>0 的内核索引改成族外（改槽后 ws 指向的窗与该槽不一致 ⇒ 顺带红 B）", ["B", "I"], m07)

def m08(o, L, b):
    W = [e for e in pick(L, fam_ang=True) if e["slot"] in set(x["slot"] for x in pick(L, kernel=True))]
    W = sorted(W, key=lambda x: x["s"])
    W[0]["post"] = (W[0]["post"] + 16) % 256
case("M08 改一笔 θ 装载写的值（θ 恒等 D 抓住：装载值与段内读数不再相等）", ["D", "I"], m08)

def m09(o, L, b):
    W = ang_writes(L)
    L.remove(W[3])
case("M09 删一笔 θ 装载写（★首跑归因：删的是该槽首笔 ⇒ 它之前的内核全落进无段区，红的是 C/E 域边界而不是 D；与 M14 一起说明 D 只比「装载值 vs 读数」不比「段该存在几笔」）", ["C", "E", "I"], m09)

def m10(o, L, b):
    W = ang_writes(L, 2)
    if not W: raise NoTeeth("槽 2 没有 θ 写")
    top = max(e["s"] for e in L)
    for i, e in enumerate(W):
        e["s"] = top + 1 + i
case("M10 把槽 2 的全部 θ 写搬到流尾（该槽仍是族内写手槽，但它的内核全落在无段区 ⇒ C/E 的域边界红）", ["C", "E", "I"], m10)

def m11(o, L, b):
    pick(L, fam_ang=True)[0]["fam"] = "dist"
case("M11 把一笔 θ 写改名成 dist（从 ang 名册摘走：该槽变成只有 dist 写手 ⇒ θ 侧多出无段索引，红 E；发表数核对只在分析器打印、不进判据）", ["E", "I"], m11)

def m12(o, L, b):
    pick(L, fam_ang=True)[0]["site"] = "ph$0dead0"
case("M12 把一笔 θ 写的站名改成从未出现的站（分组恒等 F 两边同变 ⇒ 只有钉档 I 抓到）", ["I"], m12)

def m13x(aj, b):   # 名字以 x 结尾＝只篡改分析器导出件的「X 腿专用」用例
    # ★首跑偏差归因（量具自纠 56）：首版在这里只改内存副本，主循环随后又
    #   `save(aj, load(aj))` 把磁盘上的未改版本写回去 ⇒ 篡改被覆盖，X 腿从来没牙（M13 VACUOUS）。
    #   现在由本函数自己落盘，主循环不再回写。
    a = load(aj)
    h = a[str(BAND)]["hThetaPerDsegPos"]
    if not h or h[0][0] != 1: raise NoTeeth("带 0 的真行程 θ 值数直方图首项不是 1")
    a[str(BAND)]["hThetaPerDsegPos"] = [[1, h[0][1] + 1]] + h[1:]
    save(aj, a)
case("M13 ★只篡改分析器导出件的 θ×d 交叉直方图（不动事件流）⇒ 只应红 X：证明 G 那组读数真的在被两通道件比对。（首跑 VACUOUS 的根因见函数内注释＝量具自纠 56，第二次跑崩在 CHANviol 行解析＝量具自纠 57）", ["X"], m13x)

def m14(o, L, b):
    W = ang_writes(L)
    Kern = pick(L, kernel=True)
    ks = sorted(Kern, key=lambda x: x["s"])
    tgt = None
    for i, w in enumerate(W):
        hi = W[i + 1]["s"] if i + 1 < len(W) else 10 ** 18
        seg = [e for e in ks if e["slot"] == w["slot"] and w["s"] <= e["s"] < hi]
        if seg and seg[0]["ang"] == w["post"]:
            tgt = (w, seg); break
    if not tgt: raise NoTeeth("找不到段内有内核入口的 θ 装载写")
    w, seg = tgt
    new = (w["post"] + 16) % 256
    w["post"] = new
    for e in seg:
        e["ang"] = new
case("M14 ★一致性变异：同时改 θ 装载写的 post 与其段内全部内核的 θ 读数（D 腿两边同变 ⇒ D 不红，只有钉档 I 红）"
     "——恒等式腿的盲区，延续 P5b72 第 48 条；也再次说明 X 不比流真伪", ["I"], m14)

def m15(o, L, b):
    o["kernel"]["entries"] += 1
case("M15 篡改发表汇总 kernel.entries（流与汇总的账）", ["A"], m15)

def m16(o, L, b):
    o["kernel"]["win"] += 1
case("M16 篡改发表汇总 kernel.win", ["B"], m16)

def m17(o, L, b):
    W = pick(L, fam_ang=True); W[0]["post"] = W[0]["post"]
case("M17 恒等变异（把某笔 θ 写的 post 改成它自己）＝设计上应为全绿的空变异探针", [], m17)

def m18(o, L, b):
    W = [e for e in pick(L, kernel=True) if e.get("ws") is None]
    W[0]["ws"] = -1
case("M18 把一条窗外内核的 ws 改成 -1（首跑归因：ws 由 null 变 -1 ⇒ 该内核被当成窗内，窗内笔数与发表值不符，B 的两条腿同时红）", ["B", "I"], m18)

cnt = {"BASE": 0, "CAUGHT": 0, "MISSED": 0, "BAD": 0}
tb = 0
name0 = "BASE 基线（应全绿）"
tg0, _ = verdict(BASE)
ok0 = (tg0 == [])
cnt["BASE"] = 1 if ok0 else 0
if not ok0: tb += 1
print("%-8s %-66s want=[] got=%s" % ("BASE" if ok0 else "BAD", name0, tg0))
for name, want, _x, fn in CASES:
    tg = []
    try:
        d = tempfile.mkdtemp(prefix="p73mut.")
        for f in os.listdir(BASE):
            if f.startswith("b%d." % BAND):
                shutil.copy2(os.path.join(BASE, f), os.path.join(d, f))
        if fn.__name__.endswith("x"):
            aj = os.path.join(d, "agg.json")
            subprocess.run([sys.executable, TRAJ, d, "--json", aj], capture_output=True, text=True)
            fn(aj, BAND)      # 用例自己负责落盘；这里不再回写（见 M13 的归因）
            pdir = os.path.join(d, "pin"); os.makedirs(pdir, exist_ok=True)
            os.environ["P73_PINOUT"] = "1"; os.environ["P73_PINDIR"] = pdir
            subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
            os.environ.pop("P73_PINOUT", None); os.environ.pop("P73_PINDIR", None)
            r3 = subprocess.run([sys.executable, CHAN, aj, pdir], capture_output=True, text=True)
            tg = ["X"] if int(r3.stdout.split("CHANviol=", 1)[1].split("\n")[0].strip()) > 0 else []
        else:
            p = os.path.join(d, "b%d.json" % BAND); e = os.path.join(d, "b%d.jsonl" % BAND)
            o = load(p); L = readl(e); fn(o, L, BAND); save(p, o); writl(e, L)
            tg, _ = verdict(d)
    except NoTeeth as ex:
        tg = ["没样"]
    except Exception as ex:
        tg = ["崩:%s:%s" % (type(ex).__name__, str(ex)[:40])]
    shutil.rmtree(d, ignore_errors=True)
    got = sorted(set(tg)); ok = (got == sorted(want))
    lab = "CAUGHT" if ok else ("VACUOUS" if got == [] and want else ("MISSED" if not got else "BAD"))
    cnt["CAUGHT" if ok else ("MISSED" if not got else "BAD")] += 1
    if not ok: tb += 1
    print("%-8s %-66s want=%s got=%s" % (lab, name, sorted(want), got))
print("TOTAL %s" % cnt)
print("电池红在判据集合≠指定集合的条目数= %d" % tb)
sys.exit(1 if tb else 0)
