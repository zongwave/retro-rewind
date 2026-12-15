#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b90 变异电池＝往原始地图里注入已知错误，看判据哪一层变红（取证批，零规则落地）。

电池不碰工具（全库重跑一轮十几分钟，×N 条变异不划算），改的是**判据的输入**：
把 raw_run1.jsonl 复制一份、按变异改几个字段，再让判据去读那份。这样证的是判据的牙，
不是工具的牙；工具自己的读数另有两条腿——两跑逐字节相同（p5b90_runs.sh）＋三条发表带的
K／L 与 P5b89 发表数对账（判据 C5）。

五类结果：
  BASE      未变异，必须 FAIL=0
  CAUGHT    必须变红，且红的层与变异指向的层一致（红了别的层算 BAD，说明判据串味）
  REGISTER  只登记不判红（按设计 OBS 的层）；红了也算 BAD
  VACUOUS   按设计判据看不见（这条腿此刻没有牙）；变红也算 BAD
  PIN       语义层（C1..C8）都不消费、只有 C9 钉值抓得住的那一类
★除 PIN 档以外全部带 --nopin 跑：C9 钉的是逐带指纹，PINS 一填它就对**任何**改动变红，
  留着它做基准就分不出"哪一层抓的"，电池的诊断价值会被指纹淹掉。因此每层各自的牙
  在 --nopin 下量，C9 自己的牙用 PIN 档单独立一条。
每条变异都写"为什么是这一类"，VACUOUS 逐条写明看不见的原因。
用法: p90_battery.py [--dir=/tmp/p90] [--raw=raw_run1.jsonl]
"""
import json, os, subprocess, sys, tempfile, shutil, collections

HERE = os.path.dirname(os.path.abspath(__file__))
arg = lambda k, d=None: next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--" + k + "=")), d)
RAWDIR = arg("dir", "/tmp/p90")
RAW = arg("raw", "raw_run1.jsonl")
JUDGE = os.path.join(HERE, "p90_bandmap_check.py")
SRC = [json.loads(l) for l in open(os.path.join(RAWDIR, RAW), encoding="utf-8") if l.strip()]
BY = lambda rows, nm: next(r for r in rows if r.get("tape") == nm)
TMP = tempfile.mkdtemp(prefix="p90batt_")

def find(rows, pred):
    for r in rows:
        if r.get("t") == "band" and pred(r):
            return r
    raise AssertionError("找不到满足条件的带（变异前置失败）")

MUT = []
def mut(name, kind, why, fn, want):
    MUT.append((name, kind, why, fn, want))

# ── CAUGHT：每条指明该由哪一层抓 ──────────────────────────────────────────────
mut("shaBandit", "CAUGHT", "带文件被换 ⇒ C1 出处腿必须红",
    lambda r: BY(r, "tape_play1").__setitem__("srcSha256", "0" * 64), ["C1"])
mut("metaGone", "CAUGHT", "缺 meta 行 ⇒ C1 契约腿必须红",
    lambda r: r.remove(next(x for x in r if x.get("t") == "meta")), ["C1"])
mut("errInject", "CAUGHT", "工具自报某带失败 ⇒ C1 必须红",
    lambda r: r.append({"t": "err", "errs": ["tape_bot9:rc=1"]}), ["C1"])
mut("budgetDrift", "CAUGHT", "预算与声明规则不符 ⇒ C1 必须红",
    lambda r: BY(r, "tape_play1").__setitem__("budget", 11999), ["C1"])
mut("dropBand", "CAUGHT", "少一条带 ⇒ C1 带数腿必须红",
    lambda r: r.remove(BY(r, "tape_bot9")), ["C1"])
mut("condFlip", "CAUGHT", "工具 cond 与原始计数矛盾 ⇒ C2 独立复算必须红",
    lambda r: BY(r, "tape_play1")["cond"].__setitem__("B5_ring_bit7_clear", "absent"), ["C2"])
mut("dslotOffByOne", "CAUGHT", "把 ix0 的写算成槽 1..6 ⇒ C2 重算 DSLOT 时必须露（P5b88 只采槽 0 的教训）",
    lambda r: (BY(r, "tape_play1")["dist"]["base"].__setitem__("b$316|ix0", 7),
               BY(r, "tape_play1")["cond"].__setitem__("DSLOT_dist_write_slot1plus", "present@b$316|ix0x7")),
    ["C2"])
mut("a84TailMask", "CAUGHT", "首现落在窗口末 10% 却报 present ⇒ C2 必须红（TAIL 不许冒充覆盖）",
    lambda r: (BY(r, "tape_play1")["first"].__setitem__("A84", 11990),
               BY(r, "tape_play1")["A84"].__setitem__("n", 3),
               BY(r, "tape_play1")["cond"].__setitem__("A84_anim_tag", "present@11990(3)")), ["C2"])
mut("rdSiteMinus", "CAUGHT", "总线读侧少一笔 ⇒ C3 互校必须红",
    lambda r: BY(r, "tape_play1")["rdGate"]["site"].__setitem__("ph$0805a", 0), ["C3"])
mut("idx0Zero", "CAUGHT", "抹掉 zp 变址的 idx0 ⇒ C3 的折算腿必须红（不折算就会把基址多读当漏采）",
    lambda r: [o.__setitem__("idx0", 0) for side in ("gate", "e2")
               for o in BY(r, "tape_play1")[side].values() if "zp" in o], ["C3"])
def _copy_site(band):
    for side in ("gate", "e2"):
        for ip, o in sorted(band[side].items()):
            if o["n"] > 0 and o.get("copies"):
                return side, ip
    raise AssertionError("该带没有带副本的名册站可摘")
def _copy_drop(r):
    band = BY(r, "tape_play1")            # 上一版在这里拿整个 rows 列表去下标，前置就炸
    side, ip = _copy_site(band)
    band[side][ip]["copies"] = []
mut("copyDrop", "CAUGHT", "摘掉一个签名副本 ⇒ C3 归属组合并必须短一笔",
    _copy_drop, ["C3"])
mut("unresOne", "CAUGHT", "总线出现反解不出的读 ⇒ C3 必须红（口径五：不许静默当零样本）",
    lambda r: BY(r, "tape_play1")["rdE2"].__setitem__("unres", 1), ["C3"])
mut("slotLeak", "CAUGHT", "槽分布+越界与 n 不等 ⇒ C3 必须红",
    lambda r: BY(r, "tape_play1")["gate"]["ph$0805a"]["slot"].__setitem__("s0", 1), ["C3"])
mut("swWipe", "CAUGHT", "抹掉槽 2..6 的 θ 写手记账 ⇒ C2 重算 THL_slot2plus_writers 时必须露",
    lambda r: BY(r, "tape_play1")["th"].__setitem__("sw", {}), ["C2"])
mut("jsrDelta", "CAUGHT", "第二通道与内核入口不等 ⇒ C4 必须红（cond 里的 JSR_vs_kernel 串改是同一条事实的另一种写法，伴随红）",
    lambda r: BY(r, "tape_play1")["JSR"].__setitem__("n", 1), ["C2", "C4"])
mut("witnessK", "CAUGHT", "发表带 K 笔数漂移 ⇒ C5 对账必须红",
    lambda r: BY(r, "tape_advL4")["K"].__setitem__("n", 4989), ["C2", "C4", "C5"])
mut("rosterShrink", "CAUGHT", "名册规模漂移（ROM 或扫描口径变了）⇒ C6 必须红",
    lambda r: BY(r, "tape_play1")["roster"].__setitem__("gate3c", 67), ["C6"])
mut("hookedZero", "CAUGHT", "一个挂点都没装上还出读数 ⇒ C6 必须红",
    lambda r: BY(r, "tape_play1")["roster"].__setitem__("hooked", 0), ["C6"])
mut("vocabBreak", "CAUGHT", "cond 取值越出声明词汇 ⇒ C7 必须红",
    lambda r: BY(r, "tape_play1")["cond"].__setitem__("K_slot_domain", "yes"), ["C2", "C7"])
# ── PIN：语义层不吃、只有指纹吃 ──────────────────────────────────────────────
def _phantom_loader_phys(r):
    band = BY(r, "tape_play1")
    if "ph$0ffff" in band["L"]["ph"]:
        raise AssertionError("假想址 ph$0ffff 已在装载站的派发址表里")
    band["L"]["ph"]["ph$0ffff"] = 1
mut("unclaimedRead", "CAUGHT", "总线腿多出一个名册认领不了的站键 ⇒ C3 认领检查必须红",
    lambda r: BY(r, "tape_play1")["rdGate"]["site"].__setitem__("ph$0fffe", 3), ["C3"])
mut("pinOnly", "PIN", "装载站凭空多在一个址上派发过一次（只动 L.ph 的址表，槽分布／笔数都不动）："
                     "C1..C8 没有一层消费派发址表，只有 C9 的 Lph 钉值吃它"
                     "⇒ 语义层全静默，指纹红", _phantom_loader_phys, ["C9"])
# ── REGISTER：按设计只登记 ───────────────────────────────────────────────────
mut("nocandGrow", "REGISTER", "零候选址站按设计只登记（P5b12③：那是挂点没编到，不是执行 0 次的证据）",
    lambda r: BY(r, "tape_play1")["nocand"].append("ph$0ffff@ker"), [])
# ── VACUOUS：此刻判据看不见，逐条写原因 ──────────────────────────────────────
mut("b5sBlind", "VACUOUS", "b5s（bit5=1 的槽分布）没有任何判据消费——地图给人挑带用，判据只核 bit5 计数本身",
    lambda r: [o.__setitem__("b5s", {}) for o in BY(r, "tape_play1")["gate"].values()], [])
mut("offRosterBlind", "VACUOUS", "名册外读手（offRoster）只入档不判红：它不是本批的证人，也不该是",
    lambda r: BY(r, "tape_play1")["rdGate"]["offRoster"].__setitem__("ph$fffff#lda", 99), [])
mut("foldedTextBlind", "VACUOUS", "folded 只被数条数（C6 OBS），改内容不动条数 ⇒ 看不见",
    lambda r: BY(r, "tape_play1")["folded"].__setitem__(0, "ph$00001@gate→ph$00002"), [])
mut("srcFrames2Blind", "VACUOUS", "src.frames2／resets／softlockAt 只进覆盖表行尾标记，没有判据消费",
    lambda r: BY(r, "tape_play1")["src"].update({"frames2": 0, "resets": 0, "softlockAt": None}), [])
mut("thCellBlind", "VACUOUS", "th.cell／th.ip／dist.cell 只作明细，判据只用 leg/base 两层",
    lambda r: BY(r, "tape_play1")["th"].update({"cell": {}, "ip": {}}), [])
# ── THROW：输入本身残缺，判据必须拒绝而不是硬算 ─────────────────────────────
mut("missingRaw", "THROW", "输入文件不存在 ⇒ 判据必须启动即抛，不许出一张空地图",
    lambda r: r, [])

def run(rows, rawname, pins=False):
    d = os.path.join(TMP, rawname)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "raw.jsonl"), "w", encoding="utf-8") as f:
        for r in rows:
            f.write(json.dumps(r, sort_keys=False, ensure_ascii=False) + "\n")
    out = os.path.join(d, "table.txt")
    cmd = [sys.executable, JUDGE, "--dir=" + d, "--raw=raw.jsonl", "--out=" + out]
    if not pins:
        cmd.append("--nopin")
    p = subprocess.run(cmd, capture_output=True, text=True)
    layers = collections.Counter()
    for line in p.stdout.splitlines():
        if "[FAIL]" in line:
            layers[line.split("[FAIL]")[1].strip().split()[0]] += 1
    obs = sum(1 for line in p.stdout.splitlines() if "[OBS]" in line)
    return p, layers, obs

base_p, base_layers, base_obs = run(json.loads(json.dumps(SRC)), "base")
print("[BASE] rc=%s FAIL=%s OBS=%d" % (base_p.returncode, sum(base_layers.values()), base_obs))
if base_p.returncode != 0:
    print(base_p.stdout[-2000:]); print("判据基线不干净，电池不作答"); sys.exit(2)

stat = collections.Counter(); bad = []
for name, kind, why, fn, want in MUT:
    rows = json.loads(json.dumps(SRC))
    try:
        fn(rows)
    except Exception as e:
        bad.append((name, "变异前置失败：%s" % e)); stat["BAD"] += 1; continue
    if kind == "THROW":
        d = os.path.join(TMP, name); os.makedirs(d, exist_ok=True)
        p = subprocess.run([sys.executable, JUDGE, "--dir=" + d, "--raw=no_such.jsonl",
                            "--out=" + os.path.join(d, "t.txt")], capture_output=True, text=True)
        threw = p.returncode != 0 and "Traceback" in p.stderr
        print("  %-16s %-8s %s" % (name, kind, "抛了" if threw else "没抛"))
        if not threw:
            bad.append((name, "THROW 未抛"))
        stat[kind if threw else "BAD"] += 1
        continue
    if kind == "PIN":
        p0, l0, _ = run(json.loads(json.dumps(SRC)), name + "_nopin")
        _ = run(rows, name + "_m_nopin")
        p1, l1, _ = run(rows, name + "_pin", pins=True)
        g0 = {k for k in l0 if k.startswith("C")}
        g1 = {k for k in l1 if k.startswith("C")}
        _ = run(rows, name)
        ok = g0 == set() and g1 == set(want)
        print("  %-16s %-8s %s | 语义层=%s 带钉=%s" % (name, kind, "OK" if ok else "BAD",
              dict(l0) or "静默", dict(l1) or "静默"))
        if ok:
            stat[kind] += 1
        else:
            bad.append((name, "语义层应静默实得 %s；带钉应红 %s 实得 %s" % (dict(l0), want, dict(l1))))
            stat["BAD"] += 1
        continue
    p, layers, obs = run(rows, name)
    got = {k for k in layers if k.startswith("C")}
    if kind == "CAUGHT":
        ok = got == set(want)
        note = "红=%s" % (dict(layers) if layers else "无")
    elif kind == "REGISTER":
        ok = sum(layers.values()) == 0 and obs > base_obs
        note = "OBS %d→%d 红=%s" % (base_obs, obs, dict(layers) or "无")
    else:
        ok = sum(layers.values()) == 0 and obs == base_obs
        note = "判据无反应（按设计）" if ok else "意外红=%s" % dict(layers)
    print("  %-16s %-8s %s | %s" % (name, kind, "OK" if ok else "BAD", note))
    if not ok:
        bad.append((name, "期望 %s，实得 %s" % (kind + str(want or ""), dict(layers) or ("OBS%d" % obs))))
        stat["BAD"] += 1
    else:
        stat[kind] += 1

print("[总计] 变异 %d 条 ＝ " % len(MUT) + " / ".join("%s %d" % (k, stat[k]) for k in
      ("BASE", "CAUGHT", "PIN", "REGISTER", "VACUOUS", "THROW", "BAD") if stat[k]))
for n, m in bad:
    print("  [BAD] %s：%s" % (n, m))
shutil.rmtree(TMP, ignore_errors=True)
sys.exit(1 if bad else 0)
