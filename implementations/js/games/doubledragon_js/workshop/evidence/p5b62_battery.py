#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b62 变异电池：定点干预比对判据 V1..V6 有没有牙。
期望集合跑前写死（每条附"为什么应当只红这几条"）；实跑 FAIL 代号集合与期望**精确相等**才算过，
不等记 BAD＝本批不成立。分档 BASE/CAUGHT/VACUOUS/THROW/BAD。
前置：先跑过 bash evidence/p5b62_runs.sh（四带基线＋七个干预 case 的 jsonl/pin 落在
$P62_LIFE_DIR，缺省 /tmp；缺任一件启动即抛，电池绝不另找旧产物当基线输入）。
文件名不在第二处手写：case↔文件名由 armcond_sub_ivdiff.js --dumpcases 现取。
用法: python3 evidence/p5b62_battery.py
"""
import json, os, re, shutil, subprocess, sys, tempfile
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NODE = "/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOLS = os.path.join(WS, "tools")
DIFF = os.path.join(TOOLS, "armcond_sub_ivdiff.js")
IVJS = os.path.join(TOOLS, "armcond_sub_iv.js")
LIFE = os.environ.get("P62_LIFE_DIR", "/tmp")
_raw = subprocess.run([NODE, DIFF, "--dumpcases"], capture_output=True, text=True).stdout
_tag = "DUMPCASES "
if _tag not in _raw: raise SystemExit("比对层的 --dumpcases 没有打印 DUMPCASES 行＝文件名没有单一来源")
SPEC = json.loads(_raw.split(_tag, 1)[1].strip().split("\n")[0])
TAB = {e["case"]: e for e in SPEC["cases"]}
GUARD_IDX = SPEC["guardIdx"]
if not isinstance(GUARD_IDX, int) or GUARD_IDX < 0:
    raise SystemExit("比对层没登记守卫字节在快照里的下标＝V3 变异没有靶子")
def src(name):
    p = os.path.join(LIFE, name)
    if not os.path.isfile(p):
        raise SystemExit("电池基线输入缺失：%s 不在场 ⇒ 先跑 bash evidence/p5b62_runs.sh"
                         "（或 P62_LIFE_DIR=<目录>）；不许拿别的旧 jsonl 顶包" % p)
    return p
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writel(rows, p):
    with open(p, "w", encoding="utf-8") as f:
        for r in rows: f.write(json.dumps(r, ensure_ascii=False) + "\n")
def clone(case):
    """整套输入拷进私有目录：电池只改副本，--root 指过去（原产物一个字节都不动）"""
    d = tempfile.mkdtemp(prefix="p62bat_"); e = TAB[case]
    for k in ("base", "ivFile", "ivpin"): shutil.copy(src(e[k]), os.path.join(d, e[k]))
    return d
def rows_in(d, key, case): return readl(os.path.join(d, TAB[case][key]))
def put(d, key, case, rows):
    if isinstance(rows, str): shutil.copy(rows, os.path.join(d, TAB[case][key]))
    else: writel(rows, os.path.join(d, TAB[case][key]))
def diff(case, d):
    r = subprocess.run([NODE, DIFF, "--case", case, "--root", d], capture_output=True, text=True)
    m = re.search(r"FAIL=(\[.*\])\n", r.stdout)
    return (json.loads(m.group(1)) if m else ["<比对层没打印 FAIL 行>"]), r.returncode, r.stdout + r.stderr
PATS = [(r"^IV 记录数", "V2.ivCount"), (r"^带 iv 字段的调用记录", "V2.pair"),
        (r"^IV (root|slot|ea)", "V2.ivField"), (r"期望位不变", "V2.flip"), (r"期望 bit", "V2.flip"),
        (r"缺 _ivAtSettle", "V2.settle"), (r"出口结算现场", "V2.settle"), (r"写回后回读", "V2.restore"),
        (r"^V3 泄漏", "V3"), (r"^V1 前缀", "V1"), (r"^期望全流等价", "V1.whole"),
        (r"基线读", "V4.tablePin"), (r"基线 taken=", "V4.tablePin"), (r"干预读", "V4.iv"), (r"干预 taken=", "V4.iv"), (r"在干预带上仍在", "V4.styGone"),
        (r"命中 \d+ 条", "V4.unique"), (r"^调用方可见性", "V4.caller"),
        (r"^带尾兜底还原", "V2.tail"), (r"^pin\.iv\.", "V2.pin")]
def ids(fails):
    out = []
    for x in fails:
        hit = [tag for pat, tag in PATS if re.search(pat, x)]
        out.append(hit[0] if hit else "未登记:" + x[:28])
    return sorted(set(out))
RES = []
def base(name, case):
    f, rc, _ = diff(case, clone(case))
    RES.append(("BASE", name, rc == 0 and f == [], f, []))
def caught(name, case, want, mutate, why):
    d = clone(case); mutate(d, case)
    f, rc, _ = diff(case, d)
    RES.append(("CAUGHT", name + "｜" + why, ids(f) == sorted(want), ids(f), sorted(want)))
def vacuous(name, case, mutate, why):
    d = clone(case); mutate(d, case)
    f, rc, _ = diff(case, d)
    RES.append(("VACUOUS", name + "｜" + why, f == [], f, []))
def throws(name, argv, want_sub):
    r = subprocess.run([NODE] + argv, capture_output=True, text=True)
    txt = r.stdout + r.stderr
    RES.append(("THROW", name, r.returncode != 0 and want_sub in txt,
                (r.returncode, want_sub in txt), (True, True)))
def firstp(rows, pred, tag):
    """取第一条命中（用于"任意一条前缀记录"这类靶子：唯一性本来就不要求恰 1 条）"""
    idx = [i for i, r in enumerate(rows) if pred(r)]
    if not idx: raise SystemExit("变异靶子 %s 零命中＝靶子不存在，不许凑数" % tag)
    return idx[0]
def find(rows, pred, tag):
    idx = [i for i, r in enumerate(rows) if pred(r)]
    if len(idx) != 1: raise SystemExit("变异靶子 %s 命中 %d 条（要求恰 1 条）＝靶子选错，不许凑数" % (tag, len(idx)))
    return idx[0]
# ── BASE ──────────────────────────────────────────────────────────────────
base("绿基线 mid 腿取消（cancel_mid_b1）", "cancel_mid_b1")
base("绿基线 干预通道无副作用（ctrl_same_b1）", "ctrl_same_b1")
base("绿基线 lo 腿守护（guard_lo_b1）", "guard_lo_b1")
# ── CAUGHT ────────────────────────────────────────────────────────────────
def m_drop_iv(d, case):
    r = rows_in(d, "ivFile", case); put(d, "ivFile", case, [x for x in r if x.get("t") != "IV"])
caught("删掉 IV 记录", "cancel_mid_b1", ["V2.ivCount", "V2.pair"], m_drop_iv,
       "干预事件本身没了：计数与「哪次调用被干预」的配对同时失守")
def m_restore(d, case):
    r = rows_in(d, "ivFile", case)
    i = find(r, lambda x: x.get("iv"), "被干预调用"); r[i]["_ivRestored"] = r[i]["iv"]["new"]
    put(d, "ivFile", case, r)
caught("还原回读改成注入值", "cancel_mid_b1", ["V2.restore"], m_restore, "还原没落地也报绿灯")
def m_settle(d, case):
    r = rows_in(d, "ivFile", case)
    i = find(r, lambda x: x.get("iv"), "被干预调用"); r[i]["_ivAtSettle"] = r[i]["iv"]["old"]
    put(d, "ivFile", case, r)
caught("出口结算现场改成原值", "cancel_mid_b1", ["V2.settle"], m_settle,
       "注入活着走到出口这条证人没了＝可能中途被改写而无人知")
def m_leak(d, case):
    r = rows_in(d, "ivFile", case)
    i = find(r, lambda x: x.get("iv"), "被干预调用")
    for j in range(i + 1, len(r)):
        x = r[j]
        if x.get("t") == "C" and isinstance(x.get("snap"), str):
            b = bytearray.fromhex(x["snap"]); b[GUARD_IDX] = (b[GUARD_IDX] | 0x80) & 0xff
            x["snap"] = b.hex(); put(d, "ivFile", case, r); return
    raise SystemExit("找不到干预之后的第一条 C 记录＝V3 靶子不存在")
caught("下一入口快照仍带着 bit7", "cancel_mid_b1", ["V3"], m_leak, "干预漏进了带里")
def m_br(d, case):
    r = rows_in(d, "ivFile", case)
    i = find(r, lambda x: x.get("t") == "BR" and x.get("f") == 4270 and x.get("site") == "log$848b",
             "臂分支"); r[i]["taken"] = 1; put(d, "ivFile", case, r)
caught("臂走向改回 taken", "cancel_mid_b1", ["V4.iv"], m_br, "取消没生效也被判通过")
def m_sty(d, case):
    r = rows_in(d, "ivFile", case)
    i = find(r, lambda x: x.get("t") == "BR" and x.get("f") == 4270 and x.get("site") == "log$848b",
             "臂分支")
    r.insert(i + 1, {"t": "STY", "s": -9, "f": 4270, "site": "log$84af", "slot": 0, "v": 0x2f})
    put(d, "ivFile", case, r)
caught("被取消的索引装载仍在", "cancel_mid_b1", ["V4.styGone"], m_sty, "取消装载＝这条规则的心脏")
def m_prefix(d, case):
    r = rows_in(d, "ivFile", case)
    i = firstp(r, lambda x: x.get("t") == "C" and not x.get("iv") and x["f"] < 4270, "前缀调用")
    r[i]["postA"] = (r[i]["postA"] + 1) & 0xff; put(d, "ivFile", case, r)
caught("改第一条 IV 之前的一条记录", "cancel_mid_b1", ["V1"], m_prefix, "前缀必须逐条相同")
def m_ctrl_world(d, case):
    r = rows_in(d, "ivFile", case)
    tail = max(range(len(r)), key=lambda i: r[i]["s"] if isinstance(r[i].get("s"), int) else -1)
    r.pop(tail); put(d, "ivFile", case, r)
caught("对照 case 的世界被改动", "ctrl_same_b1", ["V1.whole"], m_ctrl_world,
       "mode=same 的承诺是整带等价，动一条就要报")
def m_table(d, case):
    r = rows_in(d, "base", case)
    i = find(r, lambda x: x.get("t") == "C" and x.get("f") == 4270 and x.get("root") == "log$853c",
             "基线被干预那次")
    r[i]["postC"] = 0; put(d, "base", case, r)
caught("基线侧读数被改（期望表钉两头）", "cancel_mid_b1", ["V4.tablePin"], m_table,
       "期望表的 from 不是装饰：基线读数与表不合必须报")
def m_caller(d, case):
    r = rows_in(d, "ivFile", case)
    idx = [i for i, x in enumerate(r) if x.get("t") == "BR" and x.get("site") == "log$8484" and x.get("f") != 1790]
    if not idx: raise SystemExit("没有可删的 log$8484 旁支记录＝靶子不存在")
    r.pop(idx[0]); put(d, "ivFile", case, r)
caught("调用方分支记录条数变了", "guard_lo_b1", ["V4.caller"], m_caller,
       "lo 腿守护承诺「调用方不可见」＝条数必须守恒")
def m_tail(d, case):
    p = os.path.join(d, TAB[case]["ivpin"]); j = json.load(open(p, encoding="utf-8"))
    j["iv"]["tailRestore"] = 1; json.dump(j, open(p, "w", encoding="utf-8"))
caught("带尾兜底还原次数非零", "cancel_mid_b1", ["V2.tail"], m_tail, "还原点没接住＝只动一次的承诺破")
def m_pinhit(d, case):
    p = os.path.join(d, TAB[case]["ivpin"]); j = json.load(open(p, encoding="utf-8"))
    j["iv"]["hit"] = 0; json.dump(j, open(p, "w", encoding="utf-8"))
caught("pin 的命中数与事件流不合", "cancel_mid_b1", ["V2.pin"], m_pinhit, "两份记账必须一致")
# ── VACUOUS（设计阶段就判定没人读＝如实登记，不假装抓到）──────────────────
def m_depth(d, case):
    r = rows_in(d, "ivFile", case)
    i = max((j for j, x in enumerate(r) if x.get("t") == "C" and not x.get("iv")),
            key=lambda j: r[j].get("s", -1))          # 带尾最后一次调用：一定在分叉前沿之后
    r[i]["depth"] = 7; put(d, "ivFile", case, r)
vacuous("改分叉之后一条记录的 depth", "cancel_mid_b1", m_depth,
        "没有任何判据读 depth（构造性空变异，按设计应当无人认领）")
def m_late_snap(d, case):
    r = rows_in(d, "ivFile", case)
    i = find(r, lambda x: x.get("iv"), "被干预调用")
    later = [j for j in range(i + 1, len(r)) if r[j].get("t") == "C" and isinstance(r[j].get("snap"), str)]
    j = later[-1]; b = bytearray.fromhex(r[j]["snap"]); b[len(b) - 1] ^= 0x40; r[j]["snap"] = b.hex()
    put(d, "ivFile", case, r)
vacuous("改最后一条 C 记录的快照", "guard_lo_b1", m_late_snap,
        "V3 只看干预后第一条入口快照，末尾快照无人读（构造性空变异）")
# ── THROW ─────────────────────────────────────────────────────────────────
throws("比对层拒绝表外 case", [DIFF, "--case", "made_up_case"], "必须在期望表里")
throws("比对层没给 case", [DIFF], "--case 必须在期望表里")
throws("采集层拒绝坏带号", [IVJS, "--band", "9"], "--band 需 0..3")
throws("采集层拒绝坏干预模式", [IVJS, "--iv-mode", "bogus"], "--iv-mode 只认")
# ── 汇总 ──────────────────────────────────────────────────────────────────
KINDS = ["BASE", "CAUGHT", "VACUOUS", "THROW", "BAD"]; cnt = {k: 0 for k in KINDS}
print("P5b62 变异电池（定点干预比对判据有没有牙）")
for kind, name, ok, got, want in RES:
    k = kind if ok else "BAD"; cnt[k] += 1
    print("  [%-7s] %-64s got=%s want=%s" % (k, name[:64], json.dumps(got, ensure_ascii=False),
          json.dumps(want, ensure_ascii=False)))
print("合计 BASE=%d CAUGHT=%d VACUOUS=%d THROW=%d BAD=%d" %
      (cnt["BASE"], cnt["CAUGHT"], cnt["VACUOUS"], cnt["THROW"], cnt["BAD"]))
sys.exit(1 if cnt["BAD"] else 0)
