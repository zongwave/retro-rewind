#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b64 变异电池：读站级捕获的判据有没有牙。
期望（含"为什么只该动这些数"）跑前写死；实跑与期望不合记 BAD＝本批不成立。
分档 BASE／THROW（按期望抛）／RED（证人判据按期望变红）／CAUGHT（统计按预测改变）
     ／VACUOUS（构造性空变异，登记不装牙）／BAD。
前置：先跑 bash evidence/p5b64_runs.sh（$1＝那个私有目录，缺省 /tmp/p64_run）；缺任一件启动即抛。
用法: python3 evidence/p5b64_battery.py [runDir]
"""
import json, os, subprocess, sys, tempfile
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = os.environ.get("NODE", "/home/ft/.nvm/versions/node/v22.23.2/bin/node")
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p64_run"
READS = os.path.join(WS, "tools", "r446_reads.js")
STAT = os.path.join(WS, "tools", "r446_static.js")
WIT = os.path.join(WS, "evidence", "p5b64_witness.py")
TMP = tempfile.mkdtemp(prefix="p64bat_")
def need(p):
    if not os.path.isfile(p): raise SystemExit("电池基线输入缺失：%s ⇒ 先跑 bash evidence/p5b64_runs.sh" % p)
    return p
def need_dir(d):
    if not os.path.isdir(d): raise SystemExit("电池基线目录缺失：%s ⇒ 先跑 bash evidence/p5b64_runs.sh" % d)
    return d
def pin_of(t): return json.load(open(need(os.path.join(RUN, t + ".json")), encoding="utf-8"))
def rows(t):
    return [json.loads(x) for x in open(need(os.path.join(RUN, t + ".jsonl")), encoding="utf-8").read().strip().split("\n") if x.strip()]
def rows_tmp(t):
    p = os.path.join(TMP, t + ".jsonl")
    if not os.path.isfile(p): raise SystemExit("电池变异跑产物缺失：%s" % p)
    return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def roster_copy(prof, mut=None, name=None):
    d = json.load(open(need(os.path.join(RUN, "r446_static_%s.json" % prof)), encoding="utf-8"))
    if mut: mut(d)
    p = os.path.join(TMP, name or ("roster_%s.json" % prof))
    json.dump(d, open(p, "w", encoding="utf-8"), ensure_ascii=False)
    return p
def wpin_copy(prof, b, mut=None, name=None):
    d = json.load(open(need(os.path.join(WS, "evidence", "p5b63_ledger_%s_b%d_pin.json" % (prof, b))), encoding="utf-8"))
    if mut: mut(d)
    p = os.path.join(TMP, name or ("wpin_%s_b%d.json" % (prof, b)))
    json.dump(d, open(p, "w", encoding="utf-8"), ensure_ascii=False)
    return p
def static_roster(lo, hi, name):
    p = os.path.join(TMP, name)
    subprocess.run([NODE, STAT, "--lo", hex(lo), "--hi", hex(hi), "--json", p, "--md", p + ".md"],
                   check=True, capture_output=True, text=True, cwd=WS)
    return p
def reads(extra, roster, wpin, tag):
    r = subprocess.run([NODE, READS, "--roster", roster, "--wpin", wpin] + extra
                       + ["--jsonl", os.path.join(TMP, tag + ".jsonl"), "--pin", os.path.join(TMP, tag + ".json")],
                       capture_output=True, text=True, cwd=WS)
    return r.returncode, (r.stdout + r.stderr)
def strip_s(rs): return [json.dumps({k: v for k, v in r.items() if k != "s"}, sort_keys=True, ensure_ascii=False) for r in rs]
res = []
def say(case, cls, why, got=""):
    res.append(cls); print("%-24s %-8s %s %s" % (case, cls, why, got))
# ── BASE：现算（不跑机器）——窗口全被读手撞上、位侧读数非零、守卫站一位未读 ───────
B2 = pin_of("rd_core2"); E2 = rows("rd_core2")
b7 = sum(r["bit7"] for r in E2)
if (B2["windowsTotal"], B2["windowsWithAnyReads"], B2["windowsWithBit7Reads"]) == (7, 7, 7) \
   and b7 == B2["hitsBit7"] and b7 > 0 and B2["guardReadsBit7"] == 0:
    say("BASE_core_b2", "BASE", "带 2 七个置位窗口全部有读手（anyReads=7/bit7Reads=7）＋位侧 %d 笔现算相符＋守卫站位侧 0 笔" % b7)
else:
    say("BASE_core_b2", "BAD", "基线读数就不是 (7,7,7)/位侧>0/守卫 0",
        str((B2["windowsTotal"], B2["windowsWithAnyReads"], B2["windowsWithBit7Reads"], b7, B2["guardReadsBit7"])))
def witness_dir(name, prof=None, mut=None, pinmut=None):
    """给证人搭私有目录：事件流/名册/钉档全部软链（只读复用），要变异的那个先 unlink 再落真文件。"""
    d = os.path.join(TMP, name); os.makedirs(d, exist_ok=True)
    if not os.path.isdir(need_dir(RUN)): raise SystemExit("电池基线目录缺失：%s" % RUN)
    for fn in sorted(os.listdir(RUN)):
        if fn.startswith(("rd_", "r446_static_")):
            os.symlink(os.path.abspath(os.path.join(RUN, fn)), os.path.join(d, fn))
    if prof:
        tgt = os.path.join(d, "r446_static_%s.json" % prof); os.unlink(tgt)
        doc = json.load(open(need(os.path.join(RUN, "r446_static_%s.json" % prof)), encoding="utf-8"))
        mut(doc); json.dump(doc, open(tgt, "w", encoding="utf-8"), ensure_ascii=False)
    if pinmut:
        tgt = os.path.join(d, pinmut[0]); os.unlink(tgt)
        doc = json.load(open(need(os.path.join(RUN, pinmut[0])), encoding="utf-8"))
        pinmut[1](doc); json.dump(doc, open(tgt, "w", encoding="utf-8"), ensure_ascii=False)
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True, cwd=WS)
    return r.returncode, r.stdout + r.stderr
rc, out = witness_dir("witness_control")
say("BASE_witness_control", "BASE" if rc == 0 else "BAD",
    "同目录软链＋原钉档：证人全绿 ⇒ 下面几条变红是变异造成的，不是环境或路径造成的")
# ── THROW：名册/区间/窗口钉档不合 ⇒ 启动即抛（全部跑前抛，不消耗跑带时间） ──────
def bad_text(d):
    d["stations"][0] = dict(d["stations"][0], text="lda $ffff")
rc, out = reads(["--band", "0"], roster_copy("core", bad_text, "m_text.json"),
                os.path.join(WS, "evidence", "p5b63_ledger_core_b0_pin.json"), "THROW_bad_text")
say("THROW_bad_text", "THROW" if rc != 0 and "名册与 ROM 解码不一致" in out else "BAD",
    "名册文本与 ROM 不合 ⇒ 启动即抛（名册与 ROM 版本脱节不能悄悄跑）")
def bad_slotmax(d): d["slotMax"] = 7
rc, out = reads(["--band", "0"], roster_copy("core", bad_slotmax, "m_slot.json"),
                os.path.join(WS, "evidence", "p5b63_ledger_core_b0_pin.json"), "THROW_slotmax")
say("THROW_slotmax", "THROW" if rc != 0 and "名册槽域" in out else "BAD",
    "名册槽域改成 7（守卫扫描域是 X∈[0,6]）⇒ 抛（槽域与名册必须同源）")
def bad_md(d):
    j = [s for s in d["stations"] if s["md"] == "J"][0]; j["md"] = "z"
rc, out = reads(["--band", "0"], roster_copy("core", bad_md, "m_md.json"),
                os.path.join(WS, "evidence", "p5b63_ledger_core_b0_pin.json"), "THROW_bad_md")
say("THROW_bad_md", "THROW" if rc != 0 and "名册与 ROM 解码不一致" in out else "BAD",
    "名册把一条 (zp),Y 站记成 zp 站 ⇒ 抛（ea 求值器按名册 md 分派，模式记错＝地址算错）")
rc, out = reads(["--band", "0"], need(os.path.join(RUN, "r446_static_core.json")),
                os.path.join(WS, "evidence", "p5b63_ledger_core_b1_pin.json"), "THROW_wpin")
say("THROW_wpin_band", "THROW" if rc != 0 and "窗口钉档与本跑口径不合" in out else "BAD",
    "带 0 的读侧配带 1 的写侧窗口钉档 ⇒ 抛（两条链的带/档名/窗必须同源）")
# ── RED：证人判据必须按期望变红 ─────────────────────────────────────
def drop_station(ph):
    def m(d):
        before = len(d["stations"])
        d["stations"] = [s for s in d["stations"] if s["ph"] != ph]
        if len(d["stations"]) == before: raise SystemExit("名册里没有站 %x＝变异没打到靶子" % ph)
    return m
rc, out = witness_dir("RED_drop_lo_guard", "core", drop_station(0x184c6))
hit = ("C7" in out) and ("ph$184c6" in out)
say("RED_drop_lo_guard", "RED" if rc != 0 and hit else "BAD",
    "名册删掉 lo 守卫读站 ph$184c6 ⇒ 证人 C7 现算归属必须漏（读事件归属由名册现算，不靠工具自证）",
    "" if hit else "★没红到位：rc=%d %s" % (rc, out.strip().splitlines()[-1:]))
def bump_reads(doc): doc["windowReads"][0]["reads"] += 1
rc, out = witness_dir("RED_pin_window_bump", pinmut=("rd_core2.json", bump_reads))
hit = ("E3" in out)
say("RED_pin_window_bump", "RED" if rc != 0 and hit else "BAD",
    "钉档里给第 1 个窗口凭空加一次读 ⇒ 证人 E3 现算必须抓（窗内读手数由事件流重算，不抄钉档）",
    "" if hit else "★没红到位：rc=%d %s" % (rc, out.strip().splitlines()[-1:]))
# ── CAUGHT：统计必须按预测改变，且改变量可由事件流现算解释 ─────────────
base0 = pin_of("rd_core0"); E0 = rows("rd_core0")
rc, out = reads(["--band", "0", "--from", "0"], need(os.path.join(RUN, "r446_static_core.json")),
                os.path.join(WS, "evidence", "p5b63_ledger_core_b0_pin.json"), "CAUGHT_from0")
p = json.load(open(os.path.join(TMP, "CAUGHT_from0.json"), encoding="utf-8")) if rc == 0 else None
wide = rows_tmp("CAUGHT_from0") if rc == 0 else []
sub = strip_s([e for e in wide if e["f"] >= 3227]) == strip_s(E0)
ok = rc == 0 and p["hits"] > base0["hits"] and len(wide) == p["hits"] and sub
say("CAUGHT_window_from0", "CAUGHT" if ok else "BAD",
    "观测窗从 f=3227 挪到 f=0：读 %d→%s（放宽窗去掉 f<3227 后与发布窗事件流逐条相同）⇒ 0 读数不是量具看不见"
    % (base0["hits"], p["hits"] if p else "抛了"))
narrow = static_roster(0x446, 0x44a, "roster_44a.json")
def cut(doc):
    doc["range"] = [0x446, 0x44a]
    doc["profile"] = "custom:0446..044a"
    doc["windowList"] = [w for w in doc["windowList"] if w["addr"] <= 0x44a]
wp = wpin_copy("core", 2, cut, "wpin_cut44a.json")
rc, out = reads(["--band", "2"], narrow, wp, "CAUGHT_cut44a")
p = json.load(open(os.path.join(TMP, "CAUGHT_cut44a.json"), encoding="utf-8")) if rc == 0 else None
exp_hits = len([e for e in E2 if e["ea"] <= 0x44a]); exp_win = len([w for w in B2["windowReads"] if w["addr"] <= 0x44a])
ok = rc == 0 and p["hits"] == exp_hits and p["windowsTotal"] == exp_win and p["hits"] < B2["hits"]
say("CAUGHT_cut_044a", "CAUGHT" if ok else "BAD",
    "区间上沿从 $044c 切到 $044a：带 2 读 %d→%s、窗 7→%s（现算子集 %d/%d）⇒ 捕获区间真的跟着名册 range 走"
    % (B2["hits"], p["hits"] if p else "抛了", p["windowsTotal"] if p else "-", exp_hits, exp_win))
# ── VACUOUS：删一条本带从未执行过的读站，读数必须一动不动（登记，不装牙） ──
B0E = pin_of("rd_core0")
core_doc = json.load(open(need(os.path.join(RUN, "r446_static_core.json")), encoding="utf-8"))
cand = next((s for s in core_doc["stations"]
             if s["cls"] == "ALIAS"
             and ("ph$%05x:%s@%s" % (s["ph"], s["text"], s["routine"])) not in B0E["execByStation"]), None)
if not cand:
    say("VACUOUS_drop_never_exec", "BAD", "找不到一条带 0 从未执行的 ALIAS 读站＝基线形状变了")
else:
    rc, out = reads(["--band", "0"], roster_copy("core", drop_station(cand["ph"]), "m_never.json"),
                    os.path.join(WS, "evidence", "p5b63_ledger_core_b0_pin.json"), "VACU_never")
    p = json.load(open(os.path.join(TMP, "VACU_never.json"), encoding="utf-8")) if rc == 0 else None
    ok = rc == 0 and p and (p["hits"], p["hitsBySlot"], p["hitsBit7"], p["execStations"], p["execTotal"]) == \
        (base0["hits"], base0["hitsBySlot"], base0["hitsBit7"], base0["execStations"], base0["execTotal"])
    say("VACUOUS_drop_never_exec", "VACUOUS" if ok else "BAD",
        "删掉带 0 从未执行的 ALIAS 站 ph$%05x：读/槽/位侧/执行站数全不变 ⇒ 登记为构造性空变异"
        "（本批读数不依赖这条站，不是它被抓到了）" % cand["ph"])
tot = {k: res.count(k) for k in ("BASE", "THROW", "RED", "CAUGHT", "VACUOUS", "BAD")}
print("电池合计 BASE=%d THROW=%d RED=%d CAUGHT=%d VACUOUS=%d BAD=%d"
      % (tot["BASE"], tot["THROW"], tot["RED"], tot["CAUGHT"], tot["VACUOUS"], tot["BAD"]))
sys.exit(1 if tot["BAD"] else 0)
