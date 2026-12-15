#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b95 判据：运动内核目标槽 `$0019` 的写手账／派发配对／save-restore 括号／定点干预——
独立复算，不参与采集，不跑机器。输入＝tools/p95_reg19_slot.js 的原始事件流；
一个 (带,帧预算) 一组，组内恰一条 base，其余是 ctrl（写回原值）与 int（真改 `$19`）。

判据逐条可红；★失败分支自带读数。账目类（C2/C3/C5/C6）都由判据从事件流独立重算再对比登记。

  C1  名册与声明   schema／16 挂点串／JSR$80AD caller 唯一／fields 串／mode／跑满预算／
                   rosterOut 与 unhosted 必须空／route 站活跃且 n==dispatches
  C2  账目闭合     Σ站.n==Σ站.bus==w事件数==sum.writes==sum.busTotal(sum.unresolved=0)；
                   w.i 连续；pre/post 全局链（iv 处单独放行一档）重算==登记的 chainBad/chainAtIv
  C3  双通道       每活跃站 n==hit×factor==bus 且 hit≤exec；Σhit×factor==w事件数
  C4  独立 ea 复算 每条 w 按 ob+md 与 x/y 重算 ea，必须恰等于 $19；J/I 形态计数上报（不静默）
  C5  配对恒等     逐内核入口流序独立重算「最近一次派发」＝openI 登记、槽值逐次相等、
                   pairOk/pairBad/pairNoOpen/kInBracket/routeStoreBad 对账；
                   K 的前一笔 $19 写手（lastW/lastWi）独立重算；lastW 站集 ⊆ {派发站,弹栈复位站}
  C6  括号家族     i 事件 saved==restored、orphan/unclosed==0；bd>0 的 w 笔数==sum.midWrites==Σi.writes；
                   逐站 wph 多重集与 bd>0 的 w 事件按站对账；夹写站集＝登记 midStations；
                   夹写宿主 ⊆ {oam_swap_update_d0a0, mirror_sort_oam_y}（声明家族）
  C7  跨批证人     同组 (带,预算) 的 P5b93 base 流：拍数相等、路由数＝d 事件数、
                   内核 K 多重集 (f,s,d) 双向缺失 0、arm T 多重集 (f,s,site,delta) 双向缺失 0
  C8  干预自洽     base：iv 必空。ctrl：事件序列与同组 base 逐条相同。int：iv 与文件名一致、
                   before≠slot、dTarget 按 op 定向、内核入口事件 s==after 且 openSlot==before；
                   T 落点＝movzero 当拍 before 槽的 Δ≠0 写回消失（base 有）、movlive 当拍目标槽
                   Δ≠0 写回出现（base 无，隔离条件）；ivAfter 由事件重算；
                   ★R 规则从 base 现推的 (at,slot) 必须与实跑名册逐条相等（落点不是手挑）
  C9  跨带一致     两带的 lastW 站集、夹写站集、夹写宿主集、rosterOut、unhosted、
                   配对全中、kInBracket==0 必须两带同形（换带不换机制）
  C10 带身份       现算 tapes/<带>.json sha256==meta.srcSha256；meta 与文件名一致；组内 srcSha 一致
  C12 Δ＝乘积恒等  每条 arm T：由 x0/x1/y0/y1 独立重组 Δ（24 位回绕带符号），必等于 ±乘积
                   （X 用 $30:$2F、Y 用 $2C:$2B，符号按轴名），且 prodOk 对账
用法: python3 evidence/p95_reg19_check.py --dir=/tmp/p95_acc --pass=A [--tapes=tapes]
       [--p93dir=/tmp/p95_acc/p93] [--p93pass=A] [--out=报告]
"""
import argparse, collections, glob, hashlib, json, os, re, sys

SCHEMA = "dd2-reg19-slot/v1"
TOOL = "tools/p95_reg19_slot.js"
REG = 0x19
SITES = ("gate=ph$0805a,route=ph$080ad,ldx19=ph$080c5,ker=ph$09e38,"
         "save=ph$1d0a7,push19=ph$1d0a9,pop1a=ph$1d132,rest19=ph$1d136,"
         "xp=ph$09f30,xpr=ph$09f49,xm=ph$09f64,xmr=ph$09f7d,"
         "yp=ph$09f4a,ypr=ph$09f63,ym=ph$09f7e,ymr=ph$09f97")
CALLERS = ["ph$08065"]
ROUTE, REST = "ph$080ad", "ph$1d136"
FAMILY = {"oam_swap_update_d0a0", "mirror_sort_oam_y"}
FIELDS = ("c{tk,f,co};w{i,f,tk,ph,wpc,pre,post,x,y,mn,md,ob,rmw,host,inRoster,bd};"
          "d{f,tk,i,slot,r19};k{f,tk,i,s,theta,d,openI,openSlot,bd,dv,lastW,lastWi};"
          "T{f,tk,site,ax,s,y,arm,th,d,x0,x1,y0,y1,dx,dy,delta,prod,prodOk};"
          "i{f,tk,saved,restored,writes,wph,bsaveF,ok,host}")

ap = argparse.ArgumentParser()
ap.add_argument("--dir", default="/tmp/p95_acc")
ap.add_argument("--pass", dest="passname", default="A")
ap.add_argument("--tapes", default="tapes")
ap.add_argument("--p93dir", default="")
ap.add_argument("--p93pass", default="")
ap.add_argument("--out", default="")
A = ap.parse_args()
P93PASS = A.p93pass or A.passname
NAME = re.compile(r"^[A-Za-z]_(base|ctrl|int)_(?:(movzero|movlive)_)?(.+)_f(\d+)"
                  r"(?:_s(\d+)a(\d+))?\.jsonl$")
fails, obs, rep = [], [], []


def fail(cid, msg):
    fails.append((cid, msg))


def note(cid, msg):
    obs.append((cid, msg))


def case_of(name):
    return re.sub(r"^[A-Za-z]+_", "", name, count=1)


def short(o, n=170):
    return json.dumps(o, ensure_ascii=False, sort_keys=True)[:n]


def ea_recalc(e):
    md, ob, x, y = e["md"], e["ob"], e["x"], e["y"]
    if md == "z":
        return ob & 0xff
    if md == "X":
        return (ob + x) & 0xff
    if md == "Y":
        return (ob + y) & 0xff
    if md == "a":
        return ob & 0xffff
    if md == "A":
        return (ob + x) & 0xffff
    if md == "B":
        return (ob + y) & 0xffff
    return None


def t_delta(e):
    """判据侧独立重组：Δ＝本轴 24 位带符号差；恒等式 Δ＝±乘积。"""
    dx = (e["x1"] - e["x0"]) & 0xffffff
    dy = (e["y1"] - e["y0"]) & 0xffffff
    raw = dx if e["ax"][0] == "X" else dy
    sgn = 1 if e["ax"][1] == "+" else -1
    exp = (sgn * e["prod"]) & 0xffffff
    delta = raw - 0x1000000 if raw >= 0x800000 else raw
    ok = (exp == raw)
    return delta, ok


files = sorted(glob.glob(os.path.join(A.dir, A.passname + "_*.jsonl")))
if not files:
    sys.stderr.write("目录 " + A.dir + " 里没有 " + A.passname + "_*.jsonl（一条流都没读到）\n")
    sys.exit(2)
runs = []
for fp in files:
    try:
        lines = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]
    except Exception as e:
        sys.stderr.write("读不动 " + fp + "：" + repr(e) + "\n")
        sys.exit(2)
    mt = next((o for o in lines if o.get("t") == "meta"), None)
    sm = next((o for o in lines if o.get("t") == "sum"), None)
    if mt is None or sm is None:
        fail("C1", os.path.basename(fp) + " 缺 t=meta 或 t=sum 行（采集器版本不对）")
        continue
    ev = [o for o in lines if o.get("t") in ("c", "w", "d", "k", "T", "i")]
    runs.append({"file": os.path.basename(fp), "meta": mt, "sum": sm, "ev": ev,
                 "lines": [json.dumps(o, ensure_ascii=False, sort_keys=True) for o in lines
                           if o.get("t") not in ("meta", "sum")]})
groups = collections.OrderedDict()
for r in runs:
    m = NAME.match(r["file"])
    if m:
        r["name"] = {"mode": m.group(1), "op": m.group(2), "tape": m.group(3),
                     "budget": int(m.group(4)),
                     "slot": int(m.group(5)) if m.group(5) else None,
                     "at": int(m.group(6)) if m.group(6) else None}
    else:
        r["name"] = None
        fail("C10", r["file"] + " 文件名不合 <档>_<模式>_<op?>_<带>_f<预算>[_s<槽>a<序号>].jsonl")
    key = str(r["meta"].get("tape")) + "|" + str(r["meta"].get("budget"))
    groups.setdefault(key, []).append(r)
for key, g in groups.items():
    bymode = collections.Counter(x["meta"].get("mode") for x in g)
    if bymode.get("base") != 1:
        fail("C1", key + " 组内 base 条数=" + str(bymode.get("base", 0)) + "（必须恰有一条）")
    for kind in ("int", "ctrl"):
        if not bymode.get(kind):
            note("C1", key + " 组内没有 " + kind + " 跑（这组的 " + kind + " 腿没用上）")

# ── C1 名册与声明 ────────────────────────────────────────────────────────────
for r in runs:
    mt, sm, tag = r["meta"], r["sum"], r["file"]
    if mt.get("schema") != SCHEMA:
        fail("C1", tag + " schema=" + str(mt.get("schema")) + " 不是 " + SCHEMA)
    if mt.get("sites") != SITES:
        fail("C1", tag + " 挂点名册漂移：期望 " + SITES + " 实为 " + str(mt.get("sites")))
    if mt.get("callers80ad") != CALLERS:
        fail("C1", tag + " JSR $80AD caller=" + short(mt.get("callers80ad")) + " 应为 " + short(CALLERS))
    if mt.get("fields") != FIELDS:
        fail("C1", tag + " 事件字段串漂移")
    if mt.get("mode") not in ("base", "ctrl", "int"):
        fail("C1", tag + " mode=" + str(mt.get("mode")) + " 不认识")
    if sm.get("framesRun") != mt.get("budget"):
        fail("C1", tag + " 实跑帧 " + str(sm.get("framesRun")) + " ≠ 预算 " + str(mt.get("budget")))
    if sm.get("rosterOut") or sm.get("unhosted"):
        fail("C1", tag + " 名册外写手或无宿主站非空：" + short(sm.get("rosterOut")) + short(sm.get("unhosted")))
    per = {p["ph"]: p for p in sm.get("perSite", [])}
    r["per"] = per
    rt = per.get(ROUTE)
    if not rt or not rt.get("n"):
        fail("C1", tag + " 派发站 " + ROUTE + " 不活跃（perSite 读数=" + short(rt) + "）")
    elif rt["n"] != sm.get("dispatches"):
        fail("C1", tag + " 派发站总线写 " + str(rt["n"]) + " ≠ d 事件数 " + str(sm.get("dispatches")))
# ── C2 账目闭合 ──────────────────────────────────────────────────────────────
for r in runs:
    sm, tag = r["sum"], r["file"]
    W = [e for e in r["ev"] if e["t"] == "w"]
    if sm.get("unresolved"):
        fail("C2", tag + " 未反解=" + str(sm["unresolved"]) + "（必须 0）例=" + short(sm.get("unresEx")))
    if sm["busTotal"] != len(W) + sm["unresolved"]:
        fail("C2", tag + " busTotal=" + str(sm["busTotal"]) + " ≠ w事件 " + str(len(W))
             + " +unresolved " + str(sm["unresolved"]))
    sn = sum(p["n"] for p in sm["perSite"])
    sb = sum(p["bus"] for p in sm["perSite"])
    if not (sn == sb == len(W) == sm["writes"]):
        fail("C2", tag + " Σ站.n=" + str(sn) + " Σ站.bus=" + str(sb) + " 事件=" + str(len(W))
             + " sum.writes=" + str(sm["writes"]) + " 不闭合")
    if [e["i"] for e in W] != list(range(1, len(W) + 1)):
        fail("C2", tag + " w.i 不连续（写手序号通道断）")
    last, bad, at_iv = None, 0, 0
    iv = sm.get("iv")
    for e in W:
        if last is not None and last != e["pre"]:
            if iv and iv.get("flipped") and at_iv == 0 and last == iv["before"] and e["pre"] == iv["after"]:
                at_iv = 1
            else:
                bad += 1
        last = e["post"]
    if bad != sm.get("chainBad") or at_iv != sm.get("chainAtIv"):
        fail("C2", tag + " 链重算 bad=" + str(bad) + "/iv=" + str(at_iv) + " ≠ 登记 "
             + str(sm.get("chainBad")) + "/" + str(sm.get("chainAtIv")))
    if sm.get("mode") == "base" and (bad or at_iv):
        fail("C2", tag + " base 链有断点 bad=" + str(bad) + " atIv=" + str(at_iv))
    if sm.get("mode") == "ctrl" and (bad or at_iv):
        fail("C2", tag + " ctrl（写回原值）链有断点 bad=" + str(bad))
    if sm.get("mode") == "int" and iv and iv.get("flipped") and at_iv != 1:
        fail("C2", tag + " int 干预处的链放行档没用上（atIv=" + str(at_iv) + "）＝iv 现场与写手链对不上")
# ── C3 双通道 ────────────────────────────────────────────────────────────────
# 声明例外：宿主已被地道层实现为手写例程的站＝一次钩子执行包住整段语义 routine，
# 内部总线写次数不由"指令形态因子"决定（rot24_left_by_y 的 24 位循环移位每执行 8 笔 $19 写）。
# 这些站改核 n%hit==0 且比率两带一致（C9），并把 n（不是 hit×fac）计入 Σ。
IDIOM_STATIONS = {"ph$0ab12": "rot24_left_by_y"}
for r in runs:
    sm, tag = r["sum"], r["file"]
    tot = 0
    r["idiom_ratio"] = {}
    for p in sm["perSite"]:
        if p["n"] <= 0:
            continue
        fac = 2 if p["rmw"] else 1
        if p["ph"] in IDIOM_STATIONS:
            want = IDIOM_STATIONS[p["ph"]]
            if p["host"] != want:
                fail("C3", tag + " 地道层例外站 " + p["ph"] + " 宿主=" + str(p["host"]) + " 应为 " + want)
            if not p["hit"] or p["n"] % p["hit"] or p["hit"] > p["exec"] or p["n"] != p["bus"]:
                fail("C3", tag + " 地道层例外站 " + p["ph"] + " n=" + str(p["n"]) + " hit="
                     + str(p["hit"]) + " exec=" + str(p["exec"]) + "（n 应整除 hit 且 bus==n）")
                continue
            r["idiom_ratio"][p["ph"]] = p["n"] // max(p["hit"], 1)
            tot += p["n"]
            continue
        if p["n"] != p["hit"] * fac or p["n"] != p["bus"] or p["hit"] > p["exec"]:
            fail("C3", tag + " " + p["ph"] + " n=" + str(p["n"]) + " hit×fac=" + str(p["hit"] * fac)
                 + " bus=" + str(p["bus"]) + " exec=" + str(p["exec"]))
        tot += p["hit"] * fac
    if tot != sm["writes"]:
        fail("C3", tag + " Σ(形态站 hit×factor＋地道层站 n)=" + str(tot) + " ≠ w事件数 " + str(sm["writes"]))
    if r["idiom_ratio"]:
        rep.append("      C3 " + case_of(r["file"]) + " 地道层例外站比率="
                   + short(r["idiom_ratio"]) + "（一次钩子执行＝整段手写例程的内部写）")
# ── C4 独立 ea 复算 ──────────────────────────────────────────────────────────
ji = 0
for r in runs:
    tag = r["file"]
    for e in [x for x in r["ev"] if x["t"] == "w"]:
        if e["md"] in ("J", "I"):
            ji += 1
            continue
        if ea_recalc(e) != REG:
            fail("C4", tag + " " + e["ph"] + " ea 重算=" + str(ea_recalc(e)) + " ≠ $19（" + short(e) + "）")
if ji:
    note("C4", "J/I 间接形态写手 " + str(ji) + " 笔未独立复算（名册 md 分布无 J/I，出现即异常）")
else:
    rep.append("      C4 J/I 形态 0 笔；ea 全部独立复算命中 $19")
# ── C5 配对恒等 ──────────────────────────────────────────────────────────────
for r in runs:
    sm, tag = r["sum"], r["file"]
    last_d, last_w, nw = None, None, 0
    ok = bad = noopen = inb = iv_bad = 0
    lwset = set()
    ivk = sm.get("iv") or {}
    ivn = 1 if (ivk.get("flipped") and ivk.get("k")) else 0
    for e in r["ev"]:
        if e["t"] == "d":
            last_d = e
        elif e["t"] == "w":
            nw += 1
            last_w = e
        elif e["t"] == "k":
            if e["bd"] > 0:
                inb += 1
            if last_d is None:
                noopen += 1
            elif last_d["i"] != e["openI"] or last_d["slot"] != e["openSlot"]:
                fail("C5", tag + " K#" + str(e["i"]) + " 登记的 openI/openSlot=" + str(e["openI"])
                     + "/" + str(e["openSlot"]) + " ≠ 流序重算 " + str(last_d["i"]) + "/" + str(last_d["slot"]))
            elif e["s"] == e["openSlot"]:
                ok += 1
            elif ivn and e["i"] == ivk["k"]:
                iv_bad += 1        # 干预档的那一发：内核入口 s＝改写值，配对失配是干预生效的形状
            else:
                bad += 1
            lwset.add(e["lastW"])
            lwp = last_w["ph"] if isinstance(last_w["ph"], str) else "ph$%05x" % last_w["ph"] \
                if last_w else None
            if last_w is None or last_w["i"] != e["lastWi"] or lwp != e["lastW"]:
                fail("C5", tag + " K#" + str(e["i"]) + " lastW 登记=" + str(e["lastW"]) + "/"
                     + str(e["lastWi"]) + " ≠ 流序重算 " + str(lwp) + "/"
                     + str(last_w and last_w["i"]))
    if (ok, bad + iv_bad, noopen, inb) != (sm["pairOk"], sm["pairBad"], sm["pairNoOpen"], sm["kInBracket"]):
        fail("C5", tag + " 配对重算 " + str((ok, bad + iv_bad, noopen, inb)) + " ≠ 登记 "
             + str((sm["pairOk"], sm["pairBad"], sm["pairNoOpen"], sm["kInBracket"])))
    if sm["mode"] == "int" and ivn and iv_bad != 1:
        fail("C5", tag + " 干预发的配对失配数=" + str(iv_bad) + "（必须恰 1：内核看到的＝改写值）")
    if bad or noopen or inb:
        fail("C5", tag + " 配对有违例 " + str((bad, noopen, inb)) + " 例=" + short(sm.get("pairEx")))
    if sm["routeStoreBad"]:
        fail("C5", tag + " 派发站存值≠A 共 " + str(sm["routeStoreBad"]) + " 次")
    if not lwset <= {ROUTE, REST}:
        fail("C5", tag + " 内核入口前最后一笔 $19 写手站集=" + short(sorted(lwset))
             + " 超出 {派发站,弹栈复位站}")
    r["lwset"] = frozenset(lwset)
    rep.append("      C5 " + case_of(r["file"]) + " 配对 " + str(ok) + "/" + str(ok + bad)
               + " 全中；入口前最后写手站集=" + ",".join(sorted(lwset)))
# ── C6 括号家族 ──────────────────────────────────────────────────────────────
for r in runs:
    sm, tag = r["sum"], r["file"]
    IS = [e for e in r["ev"] if e["t"] == "i"]
    for e in IS:
        if e.get("orphan"):
            fail("C6", tag + " 孤儿弹栈（括号没压过就弹）" + short(e))
        elif not e.get("ok") or e["saved"] != e["restored"]:
            fail("C6", tag + " 括号 saved=" + str(e["saved"]) + " ≠ restored=" + str(e["restored"]))
    if len(IS) != sm["brackets"] or sm["bracketsOrphan"] or sm["bracketsUnclosed"] or sm["bracketsBad"]:
        fail("C6", tag + " 括号计数 i事件=" + str(len(IS)) + " pushed=" + str(sm["brackets"])
             + " bad/orphan/unclosed=" + str((sm["bracketsBad"], sm["bracketsOrphan"], sm["bracketsUnclosed"])))
    W = [e for e in r["ev"] if e["t"] == "w"]
    mid = [e for e in W if e["bd"] > 0]
    if len(mid) != sm["midWrites"] or sum(e.get("writes", 0) for e in IS) != len(mid):
        fail("C6", tag + " 夹写笔数 bd>0=" + str(len(mid)) + " sum.midWrites=" + str(sm["midWrites"])
             + " Σi.writes=" + str(sum(e.get("writes", 0) for e in IS)))
    perwph = collections.Counter()
    for e in IS:
        perwph.update({k: v for k, v in (e.get("wph") or {}).items()})
    perw = collections.Counter(("ph$%05x" % e["ph"]) if isinstance(e["ph"], int) else e["ph"] for e in mid)
    if dict(perwph) != dict(perw):
        fail("C6", tag + " 逐站夹写对不上：wph=" + short(dict(perwph), 220) + " 事件=" + short(dict(perw), 220))
    stations = sorted(set(perw))
    if stations != sorted(sm["midStations"]):
        fail("C6", tag + " 夹写站集重算=" + short(stations) + " ≠ 登记 " + short(sorted(sm["midStations"])))
    hosts = set(e["host"] for e in mid)
    if not hosts <= FAMILY:
        fail("C6", tag + " 夹写宿主越出声明家族：" + short(sorted(hosts)))
    if sm["midHosts"] and not set(sm["midHosts"]) <= FAMILY:
        fail("C6", tag + " 登记 midHosts 越出家族：" + short(sm["midHosts"]))
    r["midset"] = tuple(stations)
    r["midhosts"] = frozenset(hosts)
# ── C12 Δ＝乘积恒等 ──────────────────────────────────────────────────────────
for r in runs:
    tag = r["file"]
    nb = 0
    for e in [x for x in r["ev"] if x["t"] == "T" and x["arm"]]:
        delta, ok = t_delta(e)
        if delta != e["delta"] or ok != bool(e["prodOk"]):
            nb += 1
            if nb <= 3:
                fail("C12", tag + " T@" + str(e["f"]) + " 重算 delta=" + str(delta) + "/ok=" + str(ok)
                     + " ≠ 登记 " + str(e["delta"]) + "/" + str(e["prodOk"]))
    if nb > 3:
        fail("C12", tag + " 另有 " + str(nb - 3) + " 条同类")
    if nb:
        fail("C12", tag + " Δ≠乘积共 " + str(nb) + " 条")
# ── C7 跨批证人 ──────────────────────────────────────────────────────────────
if A.p93dir:
    wfiles = sorted(glob.glob(os.path.join(A.p93dir, P93PASS + "_*.jsonl")))
    wit = {}
    for fp in wfiles:
        lines = [json.loads(l) for l in open(fp, encoding="utf-8") if l.strip()]
        mt = next((o for o in lines if o.get("t") == "meta"), None)
        smy = next((o for o in lines if o.get("t") == "sum"), None)
        if not mt or not smy:
            fail("C7", os.path.basename(fp) + " 缺 meta/sum")
            continue
        wit[str(mt.get("tape")) + "|" + str(mt.get("budget"))] = {"lines": lines, "sum": smy,
                                                                  "file": os.path.basename(fp)}
    for key, g in groups.items():
        b = [x for x in g if x["meta"]["mode"] == "base"]
        if not b:
            continue
        r = b[0]
        w = wit.get(key)
        if not w:
            fail("C7", key + " 没有同 (带,预算) 的 P5b93 base 证人流（目录 " + A.p93dir + "）")
            continue
        k93 = collections.Counter((o["f"], o["s"], o["d"]) for o in w["lines"] if o.get("t") == "k")
        k95 = collections.Counter((o["f"], o["s"], o["d"]) for o in r["ev"] if o["t"] == "k")
        miss1 = sum((k93 - k95).values())
        miss2 = sum((k95 - k93).values())
        t93 = collections.Counter((o["f"], o["s"], o["ax"], o["delta"]) for o in w["lines"]
                                  if o.get("t") == "T" and o.get("arm"))
        t95 = collections.Counter((o["f"], o["s"], o["ax"], o["delta"]) for o in r["ev"]
                                  if o["t"] == "T" and o["arm"])
        tm1 = sum((t93 - t95).values())
        tm2 = sum((t95 - t93).values())
        if miss1 or miss2:
            fail("C7", key + " K 多重集双向缺失 " + str(miss1) + "/" + str(miss2))
        if tm1 or tm2:
            fail("C7", key + " arm T 多重集双向缺失 " + str(tm1) + "/" + str(tm2))
        if w["sum"]["ticks"] != r["sum"]["ticks"]:
            fail("C7", key + " 拍数 p93=" + str(w["sum"]["ticks"]) + " p95=" + str(r["sum"]["ticks"]))
        rt93 = w["sum"].get("routes", {}).get("n")
        if rt93 != r["sum"]["dispatches"]:
            fail("C7", key + " 路由数 p93=" + str(rt93) + " p95=" + str(r["sum"]["dispatches"]))
        rep.append("      C7 " + key + " K " + str(len(k93)) + " 双向缺失 " + str(miss1) + "/"
                   + str(miss2) + "；T " + str(len(t93)) + " 缺失 " + str(tm1) + "/" + str(tm2)
                   + "；拍 " + str(r["sum"]["ticks"]) + " 路由 " + str(r["sum"]["dispatches"]))
else:
    fail("C7", "没给 --p93dir＝跨批证人整条缺席")


# ── C8 干预自洽＋R 推导 ──────────────────────────────────────────────────────
def derive(rules_lines, op, after=0):
    """从 base 事件流现推干预落点（与跑名册注释同规则）。返回 (k_i, target)。"""
    tnz = collections.Counter()
    for o in rules_lines:
        if o["t"] == "T" and o["arm"] and o["delta"] != 0:
            tnz[(o["tk"], o["s"])] += 1
    for o in rules_lines:
        if o["t"] != "k" or o["i"] <= after:
            continue
        if o["d"] <= 0 or o["bd"] > 0 or tnz.get((o["tk"], o["s"]), 0) == 0:
            continue
        cand = [t for t in range(7) if t != o["s"]
                and ((o["dv"][t] == 0) if op == "movzero" else (o["dv"][t] > 0))
                and tnz.get((o["tk"], t), 0) == 0]
        if cand:
            return o["i"], cand[0]
    return None, None


for key, g in groups.items():
    b = [x for x in g if x["meta"]["mode"] == "base"][0]
    bl = b["ev"]
    d1 = derive(bl, "movzero")
    d2 = derive(bl, "movlive", after=d1[0] or 0)
    want = {"movzero": d1, "movlive": d2}
    ints = [x for x in g if x["meta"]["mode"] == "int"]
    ctrls = [x for x in g if x["meta"]["mode"] == "ctrl"]
    blines = b["lines"]
    for r in [x for x in g if x["meta"]["mode"] in ("int", "ctrl")]:
        mt, sm, tag = r["meta"], r["sum"], r["file"]
        op = mt.get("op")
        if op not in want:
            fail("C8", tag + " op=" + str(op) + " 不在推导表 " + short({k: v for k, v in want.items()}))
            continue
        wa, ws = want[op]
        if (mt.get("at"), mt.get("slot")) != (wa, ws):
            fail("C8", tag + " 实跑落点 at/slot=" + str((mt.get("at"), mt.get("slot")))
                 + " ≠ base 现推 " + str((wa, ws)) + "（落点必须由 R 规则推导，不是手挑）")
        iv = sm.get("iv")
        if mt["mode"] == "ctrl":
            if iv and iv.get("flipped"):
                fail("C8", tag + " ctrl 真改了值 flipped=" + str(iv.get("flipped")))
            if r["lines"] != blines:
                k0 = next((i for i in range(min(len(r["lines"]), len(blines)))
                           if r["lines"][i] != blines[i]), None)
                fail("C8", tag + " ctrl 事件序列与 base 不一致（首差行 " + str(k0) + "）")
            continue
        if not iv or not iv.get("flipped"):
            fail("C8", tag + " 干预没落地：" + short(iv))
            continue
        if (iv.get("k"), iv.get("slot"), iv.get("op")) != (mt.get("at"), mt.get("slot"), op):
            fail("C8", tag + " iv 现场与文件名不一致 " + short(iv))
        if iv.get("before") == iv.get("slot"):
            fail("C8", tag + " 退化：目标槽＝派发槽 " + short(iv))
        kk = [o for o in r["ev"] if o["t"] == "k" and o["i"] == iv["k"]]
        if not kk:
            fail("C8", tag + " 找不到第 " + str(iv["k"]) + " 个内核入口事件")
            continue
        k = kk[0]
        if k["s"] != iv["after"] or k["openSlot"] != iv["before"] or k["bd"] != 0:
            fail("C8", tag + " 内核入口读数≠干预现场 k.s=" + str(k["s"]) + " openSlot="
                 + str(k["openSlot"]) + " bd=" + str(k["bd"]) + " iv=" + short(iv))
        if k["dv"][iv["slot"]] != iv["dTarget"] or k["dv"][iv["before"]] != iv["dDisp"]:
            fail("C8", tag + " iv 的 dTarget/dDisp 与入口现场 dv 不符 " + short(k["dv"]))
        if op == "movzero" and iv["dTarget"] != 0:
            fail("C8", tag + " movzero 目标槽 d=" + str(iv["dTarget"]) + " ≠0")
        if op == "movlive" and iv["dTarget"] == 0:
            fail("C8", tag + " movlive 目标槽 d=0")
        tnz_i = collections.Counter((o["tk"], o["s"]) for o in r["ev"]
                                    if o["t"] == "T" and o["arm"] and o["delta"] != 0)
        tnz_b = collections.Counter((o["tk"], o["s"]) for o in bl
                                    if o["t"] == "T" and o["arm"] and o["delta"] != 0)
        tk, tf, tb4, tft = iv["tk"], iv["f"], iv["before"], iv["slot"]
        if op == "movzero":
            if tnz_b.get((tk, tb4), 0) == 0:
                fail("C8", tag + " base 当拍派发槽 " + str(tb4) + " 本就没有 Δ≠0 写回（案例没牙）")
            if tnz_i.get((tk, tb4), 0):
                fail("C8", tag + " movzero 之后派发槽 " + str(tb4) + " 当拍仍有 Δ≠0 写回（位移没消失）")
            if tnz_i.get((tk, tft), 0):
                fail("C8", tag + " movzero 目标槽 " + str(tft) + " 当拍出现 Δ≠0 写回（d=0 应早退）")
        else:
            if tnz_b.get((tk, tft), 0):
                fail("C8", tag + " base 当拍目标槽 " + str(tft) + " 本就有 Δ≠0 写回（隔离条件破了）")
            if tnz_i.get((tk, tft), 0) == 0:
                fail("C8", tag + " movlive 之后目标槽 " + str(tft) + " 当拍没有 Δ≠0 写回（位移没落过去）")
        cnt = collections.Counter(e["ph"] if isinstance(e["ph"], str) else "ph$%05x" % e["ph"]
                                  for e in r["ev"] if e["t"] == "w" and e["f"] > iv["f"])
        if dict(cnt) != sm.get("ivAfter"):
            fail("C8", tag + " iv 之后写手分布重算≠登记 " + short(dict(cnt), 200))
        rep.append("      C8 " + case_of(r["file"]) + " iv f" + str(iv["f"]) + " tk" + str(tk)
                   + " 槽 " + str(tb4) + "→" + str(tft) + "（dDisp=" + str(iv["dDisp"])
                   + " dTarget=" + str(iv["dTarget"]) + "）干预后 $19 写数=" + str(sum(cnt.values())))
for r in runs:
    if r["meta"]["mode"] == "base" and r["sum"].get("iv"):
        fail("C8", r["file"] + " base 流带 iv=" + short(r["sum"]["iv"]))
# ── C9 跨带一致 ──────────────────────────────────────────────────────────────
if len(groups) < 2:
    note("C9", "只有一组＝跨带一致性没对照")
else:
    keys = list(groups)
    base = [ [x for x in g if x["meta"]["mode"] == "base"][0] for g in groups.values() ]
    for attr, get in [("地道层站比率", lambda r: sorted(r["idiom_ratio"].items())),
                      ("lastW站集", lambda r: sorted(r["lwset"])),
                      ("夹写站集", lambda r: list(r["midset"])),
                      ("夹写宿主集", lambda r: sorted(r["midhosts"])),
                      ("rosterOut", lambda r: r["sum"]["rosterOut"]),
                      ("unhosted", lambda r: r["sum"]["unhosted"]),
                      ("配对违例", lambda r: (r["sum"]["pairBad"], r["sum"]["pairNoOpen"], r["sum"]["kInBracket"]))]:
        vals = [tuple(get(r)) for r in base]
        if len(set(vals)) != 1:
            fail("C9", attr + " 跨带不一致：" + key + "→" + short(dict(zip(keys, vals))))
        else:
            rep.append("      C9 " + attr + " 两带同形 " + short(vals[0]))
# ── C10 带身份 ───────────────────────────────────────────────────────────────
for r in runs:
    mt, tag = r["meta"], r["file"]
    tp = os.path.join(A.tapes, str(mt.get("tape")) + ".json")
    if not os.path.isfile(tp):
        fail("C10", tag + " 带原件读不到：" + tp)
        continue
    sha = hashlib.sha256(open(tp, "rb").read()).hexdigest()
    if sha != mt.get("srcSha256"):
        fail("C10", tag + " srcSha256=" + str(mt.get("srcSha256")) + " ≠ 现算 " + sha)
    doc = json.load(open(tp, encoding="utf-8"))
    if mt.get("budget") > len(doc.get("frames") or []):
        fail("C10", tag + " 预算 " + str(mt.get("budget")) + " 大于带长 " + str(len(doc.get("frames") or [])))
    n = r["name"]
    if n:
        if (n["tape"], n["budget"], n["mode"]) != (mt.get("tape"), mt.get("budget"), mt.get("mode")):
            fail("C10", tag + " 文件名与 meta 的带/预算/模式不符")
        if n["mode"] != "base" and (n["slot"] != mt.get("slot") or n["at"] != mt.get("at")
                                    or n["op"] != mt.get("op")):
            fail("C10", tag + " 文件名 op/槽/序号与 meta 不符")
    for o in groups[str(mt.get("tape")) + "|" + str(mt.get("budget"))]:
        if o["meta"].get("srcSha256") != mt.get("srcSha256"):
            fail("C10", "组 " + str(mt.get("tape")) + " 内 srcSha 不一致")
txt = ["[P5b95 判据] 流数=" + str(len(runs)) + " 组数=" + str(len(groups))] + rep + \
      ["  [FAIL] " + c + " " + m for c, m in fails] + \
      ["  [OBS] " + c + " " + m for c, m in obs] + \
      ["[总计] FAIL=" + str(len(fails)) + " OBS=" + str(len(obs)) + " 流数=" + str(len(runs))
       + " 组数=" + str(len(groups))]
out = "\n".join(txt) + "\n"
sys.stdout.write(out)
if A.out:
    open(A.out, "w", encoding="utf-8").write(out)
sys.exit(1 if fails else 0)
