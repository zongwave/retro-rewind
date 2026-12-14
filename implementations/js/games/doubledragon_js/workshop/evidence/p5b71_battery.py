#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b71 变异电池：给「流自洽／括号栈重放／归窗包含性／跨批计数恒等／消费重放／内核 d 恒等／
handler 分组恒等／装载站多重集／钉档对账」装牙齿。
口径照 P5b70 电池：变异只改 runDir 里的事件流副本（绝不改共享工作区已发表件与入库钉档）；
CAUGHT＝红的判据集合与指定集合**完全相等**；want 设计阶段先写，首跑偏差逐条归因写进用例注释。
★射程：只在带 0（P71_BANDS=0，带 0 是四带里唯一 from>0 的带，能同时试到发布窗旗标腿）；
带 1/2/3 由 runs.sh 的两跑逐字节 SAME＋逐带钉档覆盖。
用法: python3 evidence/p5b71_battery.py [基线runDir=/tmp/p70_run]"""
import ast, json, os, shutil, subprocess, sys, tempfile
BASE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p70_run"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WIT = os.path.join(WS, "evidence", "p5b71_witness.py")
BAND = 0
os.environ["P71_BANDS"] = str(BAND)
LABELS = ["A", "B", "C", "D", "E", "F", "G", "H", "I"]
def load(p): return json.load(open(p, encoding="utf-8"))
def save(p, o): json.dump(o, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writl(p, r): open(p, "w", encoding="utf-8").write("\n".join(json.dumps(x, ensure_ascii=False) for x in r) + "\n")
def run(d):
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    out = r.stdout + r.stderr
    if "FAILtags=" not in out: return r.returncode, ["?证人没打 FAILtags"], out
    tail = out.split("FAILtags=", 1)[1].split("\n", 1)[0].strip()
    try: cnt = ast.literal_eval(tail)
    except Exception: return r.returncode, ["?FAILtags行解析失败"], out
    return r.returncode, sorted({k for k in cnt}), out
class NoTeeth(Exception): pass
def mut(d, fn):
    p = os.path.join(d, "b%d.json" % BAND); e = os.path.join(d, "b%d.jsonl" % BAND)
    o = load(p); L = readl(e); fn(o, L, BAND); save(p, o); writl(e, L)
CASES = []
def case(name, want, fn): CASES.append((name, want, 0, fn))
def pick(L, **kw):
    out = []
    for e in L:
        ok = True
        for k, v in kw.items():
            if k == "kind":
                if e.get("kind") != v: ok = False
            elif k == "notrmw":
                if e.get("rmwRead"): ok = False
            elif e.get(k) != v: ok = False
        if ok: out.append(e)
    return out
# ── 用例 ────────────────────────────────────────────────────────────────────
def m01(o, L, b):
    X = pick(L, t="X")
    if len(X) < 2: raise NoTeeth("X 不足")
    L.remove(X[0])
case("M01 删一条 X（首跑归因：窗数按开括号计数 ⇒ 删闭括号不动窗数，D 不该红；开闭笔数账由 A 承担）", ["A","B","I"], m01)
def m02(o, L, b):
    X = pick(L, t="X", chain="C6")
    X[0]["slot"] = (X[0]["slot"] + 1) % 7
case("M02 改一条 X 的槽号（键位失配）", ["B"], m02)
def m03(o, L, b):
    K = [e for e in pick(L, t="K", kind="kernel") if e.get("ws") is not None and e["d"] == 2]
    if not K: raise NoTeeth("没有 d=2 的窗内内核入口")
    K[0]["d"] = 3
case("M03 窗内内核 d 2→3（只该数值恒等红）", ["F"], m03)
def m04(o, L, b):
    K = [e for e in pick(L, t="K", kind="kernel") if e.get("ws") is not None and e["d"] > 0]
    K[0]["d"] = 0
case("M04 窗内内核 d 非零→0", ["E","F","I"], m04)
def m05(o, L, b):
    V = [e for e in pick(L, t="V", fam="dist", notrmw=True) if e.get("ws") is not None]
    V[0]["post"] = (V[0]["post"] + 1) & 0xFF
case("M05 窗内 dist 写 post +1", ["F"], m05)
def m06(o, L, b):
    V = [e for e in pick(L, t="V", fam="dist", notrmw=True) if e.get("consumed") == "K"]
    V[0]["consumed"] = "R"
case("M06 改 consumed 标签 K→R", ["E"], m06)
def m07(o, L, b):
    V = [e for e in pick(L, t="V", fam="dist", notrmw=True) if e.get("ws") is not None]
    O = pick(L, t="O")
    tgt = [x for x in O if x["f"] != V[0]["f"] and x["s"] < V[0]["s"]]
    if not tgt: raise NoTeeth("找不到异帧早先开括号")
    V[0]["ws"] = tgt[-1]["s"]; V[0]["chain"] = tgt[-1]["chain"]
    V[0]["idx"] = tgt[-1]["idx"]; V[0]["handler"] = tgt[-1]["handler"]
case("M07 把一条窗内写作改挂到另一个窗", ["C","I"], m07)
def m08(o, L, b):
    V = [e for e in pick(L, t="V", fam="ang", notrmw=True) if e.get("ws") is not None and e.get("win")]
    if not V: raise NoTeeth("窗内且发布的 ang 写不足")
    V[0]["ws"] = None; V[0]["chain"] = None
case("M08 把一条窗内写作搬出窗外（ws 清空；首跑归因：缺省挑中的是带 0 预热段 f<from 的写，它本来就不计入 "
     "writes.inWindow ⇒ D 不红；改成只挑发布窗内的写）", ["D","I"], m08)
def m09(o, L, b):
    O = pick(L, t="O", chain="C6")
    O[0]["handler"] = "mutated_handler_name"
case("M09 改开括号的 handler 名", ["I"], m09)
def m10(o, L, b):
    R = pick(L, t="R")
    if not R: raise NoTeeth("没有 R 事件")
    R[0]["raw"] = (R[0]["raw"] + 1) & 0xFF
case("M10 改 R 事件 raw（首跑归因：首个 R 抢先的那笔 i43 写发生在 handler 窗外 ⇒ 组级表看不见 ⇒ I 不红，只剩 E；窗内版本另立 M19）", ["E"], m10)
def m11(o, L, b):
    V = [e for e in pick(L, t="V", fam="i43", notrmw=True) if e.get("ws") is not None and e.get("win")]
    if len(V) < 3: raise NoTeeth("窗内且发布的 i43 写不足")
    L.remove(V[1])
case("M11 删一条窗内 i43 写（picker 同 M08 只挑发布窗内的写）", ["D","E","I"], m11)
def m12(o, L, b):
    X = pick(L, t="X", chain="C6")
    X[0]["f"] = X[0]["f"] + 5
case("M12 改一条 X 的闭合帧 +5（首跑归因：闭合帧推后只会放宽帧包含性上界，不构成违例 ⇒ C 不该红；包含性那一腿由 M18 把内部事件帧推出去负责）", ["B"], m12)
def m13(o, L, b):
    V = [e for e in pick(L, t="V", notrmw=True) if e.get("ws") is not None and e.get("win")]
    V[0]["win"] = 0
case("M13 抹掉一条发布的窗内写作旗标（首跑归因：窗内写作（发布窗）是 D 的跨批恒等式右腿 ⇒ D 一起红）", ["A","D","I"], m13)
def m14(o, L, b):
    K = [e for e in pick(L, t="K", kind="kernel") if e.get("ws") is not None]
    K[0]["kind"] = "tail9"
case("M14 把一次内核入口改成尾入口（首跑归因：改 kind 不改 t ⇒ A 的 T 笔数腿只管 t==T 的事件，不红；这条降级由 D 内核账＋E 消费重放＋I 组级表三条腿共同抓）", ["D","E","I"], m14)
def m15(o, L, b):
    K = [e for e in pick(L, t="K", kind="kernel") if e.get("ws") is not None and e["d"] > 0]
    K[0]["slot"] = (K[0]["slot"] + 1) % 7
case("M15 改内核入口的槽号", ["E","F","I"], m15)
def m16(o, L, b):
    O = pick(L, t="O", chain="C6")
    O[0]["idx"] = (O[0]["idx"] + 1) & 0x7F
case("M16 改开括号的 $43,x 索引", ["B","I"], m16)
def m17(o, L, b):
    X = pick(L, t="X", chain="C6")
    X[0]["span"] = (X[0]["span"] + 1) % 4
case("M17 只改 X 的 span 字段", ["B"], m17)
def m18(o, L, b):
    K = [e for e in pick(L, t="K", kind="kernel") if e.get("ws") is not None and e.get("win")]
    K[0]["f"] = K[0]["f"] + 9
case("M18 把一次内核入口的帧号推到所属窗之后（首跑归因：证人首版把包含性检查写在事件循环里，那一刻闭括号还没到、cf 未知 ⇒ 等于没查，全绿＝没牙；已改成闭合后统一复查（量具自纠 35），本例现在红在 C；旗标 A 只在帧号跨过发布窗口边界时才附带红）", ["C"], m18)
# M19 让一次窗内 i43 写的路由消费落空：改那笔写的 post，使路由事件的 raw 对不上
#      （M10 只改 R 的 raw ⇒ 同一槽后面的路由照样按 raw==post 消费 ⇒ 事实没变 ⇒ 全绿；
#        首跑归因后就改成改「被消费的那笔写」本身，这才是有牙的构造）
def m19(o, L, b):
    tgt = [e for e in L if e["t"]=="V" and e["fam"]=="i43" and not e.get("rmwRead")
           and e.get("ws") is not None and e.get("consumed")=="R" and e.get("win")]
    if not tgt: raise NoTeeth("没有窗内且被路由消费的 i43 写")
    tgt[0]["post"] = (tgt[0]["post"] + 1) & 0xFF
case("M19 让一次窗内 i43 写的路由消费落空（E 消费重放＋I 组级消费表）", ["E","I"], m19)
# ── 主流程 ───────────────────────────────────────────────────────────────────
results = []; SEQ = [0]
def fresh(tmp):
    SEQ[0] += 1
    d = os.path.join(tmp, "run%d" % SEQ[0]); shutil.copytree(BASE, d)
    for f in os.listdir(d):
        if f.endswith((".time", ".clean", ".err")): os.remove(os.path.join(d, f))
    return d
with tempfile.TemporaryDirectory() as tmp:
    d = fresh(tmp); rc, tags, out = run(d)
    results.append(("BASE 基线（应全绿）", "-", 0, tags, rc))
    for name, want, _, fn in CASES:
        d = fresh(tmp)
        try: mut(d, fn)
        except NoTeeth as ex:
            results.append((name, want, "VACUOUS", ["(%s)" % ex], 0)); continue
        rc, tags, out = run(d)
        if tags == sorted(want): st = "CAUGHT"
        elif any(t.startswith("?") for t in tags): st = "BAD"
        elif tags: st = "RED"
        else: st = "BAD"
        results.append((name, want, st, tags, rc))
tot = {}
for name, want, st, tags, rc in results:
    key = "BASE" if want == "-" else st
    tot[key] = tot.get(key, 0) + 1
    print("%-8s %-40s want=%s got=%s" % (key, name, want, tags))
print("TOTAL", tot)
print("电池红在判据集合≠指定集合的条目数=", tot.get("RED", 0) + tot.get("BAD", 0))
sys.exit(1 if (tot.get("RED", 0) + tot.get("BAD", 0)) > 0 else 0)
