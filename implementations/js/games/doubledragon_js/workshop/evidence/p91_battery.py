#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b91 变异电池：把「判据有没有牙」做成可复算的格子，而不是宣称。
做法＝读同一份原始计数流，在内存里造一格变异，喂给同一个判据，看它红在哪几条。
分类（★只有 BAD 不为零才是交付问题）：
  BASE      不变异，必须 FAIL=0
  CAUGHT    变异必须让判据红，且红的判据号与预期**完全相等**（多红少红都算 BAD）
  REGISTER  判据按分工看不见这条，写明谁负责（本批＝runs.sh ⑥ 的带目录核对／发表锚）
  VACUOUS   故意改判据**不该读**的字段，必须整份报告逐字节不变（证明没把无关字段当证人）
  THROW     判据自身启动即抛（读不到输入）
  BAD       以上都不是＝电池设计错了
用法: python3 evidence/p91_battery.py --dir=/tmp/p91_acc --raw=raw_A.jsonl
"""
import argparse, copy, json, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
WS = os.path.dirname(HERE)   # workshop 根：tapes/ 与 evidence/ 都在这里（首版多剥一层，
#   把 --tapes=tapes 解到 doubledragon_js/tapes，C9 对每格都假红，BASE 也红）
ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p91_acc")
ap.add_argument("--raw", default="raw_A.jsonl")
A = ap.parse_args()
src = [json.loads(l) for l in open(os.path.join(A.dir, A.raw), encoding="utf-8") if l.strip()]
BANDS = [o for o in src if o.get("t") == "band"]
if len(BANDS) < 2:
    sys.stderr.write("电池需要至少两条带的原始流，实为 " + str(len(BANDS)) + "\n")
    sys.exit(2)


def run(docs):
    with tempfile.TemporaryDirectory() as d:
        with open(os.path.join(d, "raw.jsonl"), "w", encoding="utf-8") as f:
            for o in docs:
                f.write(json.dumps(o, ensure_ascii=False, sort_keys=True) + "\n")
        p = subprocess.run([sys.executable, os.path.join(HERE, "p91_bit5_check.py"),
                            "--dir=" + d, "--raw=raw.jsonl", "--tapes=tapes"],
                           cwd=WS, capture_output=True, text=True)
        if p.returncode not in (0, 1):
            return "THROW", set(), p.stdout + p.stderr, p.stdout
        red = set()
        for line in p.stdout.split("\n"):
            if "[FAIL] " in line:
                red.add(line.split("[FAIL] ")[1].split(" ")[0])
        return "OK", red, "", p.stdout


def each(field, fn):
    """对所有 band 行做同一处改动。"""
    docs = copy.deepcopy(src)
    for o in docs:
        if o.get("t") == "band":
            fn(o)
    return docs


def first_group(pred):
    for o in BANDS:
        for k, v in o["groups"].items():
            if pred(k, v):
                return o["tape"], k
    return None, None


CASES = []


def case(name, docs, kind, expect=frozenset(), why=""):
    CASES.append((name, docs, kind, frozenset(expect), why))


def is_b7(key, want):
    p = key.split("|")
    return len(p) == 5 and p[1] == "b7=1" and p[2] == "b5=" + want and True


# ★组键必须取 b7=1 的：C5 只管两判都进到位的样本（bit7=0 的样本在 BPL 就走了，
#   它的路由数根本不参与判定）。首版取了第一条 b5=0 的组，结果是 b7=0 的组
#   ⇒ 变异对判据完全不可见，电池把这条标成错格：量具自己的错，不是判据漏牙。
b5_t, b5_k = first_group(lambda k, v: is_b7(k, "1") and v["n"] > 0)
b0_t, b0_k = first_group(lambda k, v: is_b7(k, "0") and v["n"] > 1)
case("BASE", src, "BASE", why="原始流必须全绿")
case("routePlus1", each("routes", lambda o: o["routes"].__setitem__("n", o["routes"]["n"] + 1)),
     "CAUGHT", {"C4"}, "路由数凭空 +1＝路由恒等必须红")
case("routeMinus1", each("routes", lambda o: o["routes"].__setitem__("n", max(0, o["routes"]["n"] - 1))),
     "CAUGHT", {"C4"}, "路由数 −1 同样必须红（恒等是双向的）")
case("markerTyasDrop", each("mk", lambda o: o["markers"].__setitem__("tya", o["markers"]["tya"] - 1)),
     "CAUGHT", {"C3"}, "分支腿 ph$08063 少一条＝BNE 落穿读数与位读数分家（路由恒等读的是放行数，\n     不读这条腿，所以只该红 C3——首版把预期写成 C3+C4，是电池自己设计错）")
case("markerAnd20Drop", each("mk", lambda o: o["markers"].__setitem__("and20", o["markers"]["and20"] - 1)),
     "CAUGHT", {"C3"}, "分支腿 ph$0805F 少一条＝BPL 落穿读数与位读数分家")
case("orphanAdd", each("orphan", lambda o: o["routes"].__setitem__("orphan", o["routes"]["orphan"] + 1)),
     "CAUGHT", {"C4"}, "凭空造一条没门读开启的路由＝必须红")
case("hMismatchAdd", each("hm", lambda o: o["routes"].__setitem__(
        "hMismatch", o["routes"]["hMismatch"] + 1)),
     "CAUGHT", {"C4"}, "门读↔路由选择子失配 1 例＝必须红")
case("tailAdd2", each("tail", lambda o: o.__setitem__("unclosedPass", o["unclosedPass"] + 2)),
     "CAUGHT", {"C4"}, "流尾未收口 +2 超过预算切断位＝必须红")
case("skipB7Drift", each("skip", lambda o: o["gate"].__setitem__("skipB7", o["gate"]["skipB7"] + 1)),
     "CAUGHT", {"C3"}, "skipB7 与 bit7=0 计数分家＝必须红")
case("passPredDrift", each("pp", lambda o: o["gate"].__setitem__("passPred", o["gate"]["passPred"] + 3)),
     "CAUGHT", {"C3", "C4"}, "预测放行 +3 同时打断分支腿互校与路由恒等")
case("slotSkew", each("skew", lambda o: o["gate"]["bySlot"].__setitem__(
        "0", list(o["gate"]["bySlot"].values())[0] + 3)),
     "CAUGHT", {"C2"}, "某槽门读凭空 +3＝扫描环节拍恒等必须红（内核归因比的是路由数，\n     与门读数无关 ⇒ 不该顺手红 C6）")
case("kernelSlotBump", each("kb", lambda o: o["kernel"]["bySlot"].__setitem__(
        "0", o["kernel"]["bySlot"].get("0", 0) + 900)),
     "CAUGHT", {"C6"}, "槽 0 内核入口远超该槽路由＝必须红")
case("shaSwap", each("sha", lambda o: o.__setitem__("srcSha256", "0" * 64)),
     "CAUGHT", {"C9"}, "换带（原件 sha 造假）＝必须红")
case("sitesDrift", each("sites", lambda o: o.__setitem__("sites", o["sites"].replace("ph$08063", "ph$08064"))),
     "CAUGHT", {"C1"}, "挂点串漂移（逻辑址改成相邻址）＝必须红")
def meta_add(fn):
    docs = copy.deepcopy(src)
    for o in docs:
        fn(o)
    return docs


case("callersAdd", meta_add(lambda o: o.__setitem__(
        "callers80ad", o.get("callers80ad", []) + ["ph$09999"])),
     "CAUGHT", {"C1"}, "JSR $80AD 冒出第二个 caller＝路由不再是唯一通道")
def bump_group(key, delta):
    def f(o):
        g = o["groups"].get(key)
        if g is not None:
            g["routed"] = max(0, g["routed"] + delta)
    return f


if b5_t:
    case("bit5GroupRouted", each("g5", bump_group(b5_k, 1)),
         "CAUGHT", {"C5"}, "bit5=1 的组被记成路由过＝bit5 单侧硬检查必须红")
if b0_t:
    case("bit0GroupUnrouted", each("g0", bump_group(b0_k, -2)),
         "CAUGHT", {"C5"}, "bit5=0 的组少了路由＝放行必路由恒等必须红（组内计数只被 C5 读，\n     聚合路由数没动 ⇒ 不该红 C4）")
case("framesFullTouched", each("ff", lambda o: o.__setitem__("framesFull", o["framesFull"] + 7)),
     "VACUOUS", why="带长元数据不参与任何判据：报告必须逐字节不变")
case("budgetRuleTouched", each("br", lambda o: o.__setitem__("budgetRule", "min(带长,budget)/手写")),
     "VACUOUS", why="预算措辞不参与判据（发表锚核的是 budget 数值，不是这句话）")
drop = [o for o in copy.deepcopy(src) if not (o.get("t") == "band" and o["tape"] == BANDS[0]["tape"])]
case("dropBand", drop, "REGISTER", why="判据不负责带目录完整性＝runs.sh ⑥ 按带名册逐条核对")
case("witnessAnchorSilent", each("wk", lambda o: o["kernel"].__setitem__("dpos", o["kernel"]["dpos"] + 1)),
     "VACUOUS", why="内核 d>0 计数属 P5b89/P5b90 口径，本批判据不读它（读了就会与发表锚混账）")

red_count = {"BASE": 0, "CAUGHT": 0, "REGISTER": 0, "VACUOUS": 0, "THROW": 0, "BAD": 0}
base_stdout = None
for name, docs, kind, expect, why in CASES:
    st, red, throwtxt, stdout = run(docs)
    if kind == "BASE":
        got = "BASE" if (st == "OK" and not red) else "BAD"
        detail = "FAIL=0" if got == "BASE" else "红了：" + ",".join(sorted(red))
    elif kind == "REGISTER":
        got = "REGISTER" if (st == "OK" and not red) else "BAD"
        detail = "判据静默（预期）" if got == "REGISTER" else "判据不该红的地方红了：" + ",".join(sorted(red))
    elif kind == "VACUOUS":
        same = (st == "OK" and not red and (base_stdout is None or stdout == base_stdout))
        got = "VACUOUS" if same else "BAD"
        detail = "报告逐字节不变（预期）" if got == "VACUOUS" else "无关字段被当成证人"
    else:
        if st == "THROW":
            got = "BAD"
            detail = "判据崩了：" + throwtxt.strip().split("\n")[-1][:120]
        elif red == expect:
            got = "CAUGHT"
            detail = "红在 " + ",".join(sorted(red))
        else:
            got = "BAD"
            detail = ("预期红 " + ",".join(sorted(expect)) + " 实为 "
                      + (",".join(sorted(red)) or "全绿"))
    if name == "BASE":
        base_stdout = stdout
    red_count[got] += 1
    print("[" + got + "] " + name.ljust(22) + " 设计意图＝" + why + "；结果＝" + detail)
print("[总计] 变异 " + str(len(CASES)) + " 条 ＝ BASE " + str(red_count["BASE"])
      + " / CAUGHT " + str(red_count["CAUGHT"]) + " / REGISTER " + str(red_count["REGISTER"])
      + " / VACUOUS " + str(red_count["VACUOUS"]) + " / THROW " + str(red_count["THROW"])
      + " / BAD " + str(red_count["BAD"]))
sys.exit(1 if red_count["BAD"] else 0)
