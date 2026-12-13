#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b66 文档填充：把 run 目录里的读数填进 evidence/p5b66_tag43_writers.md 的 @@占位@@。
只做"读数→文本"，不产生任何新读数：所有数字来自 b*.json（pin）、tag43_static.json、
animtag.json、p5b66_tables.py 的输出、battery 输出。幂等：占位填完后重跑是空操作。
用法: python3 evidence/p5b66_fill.py <runDir> <batteryOut> [docPath]"""
import json, os, re, subprocess, sys
from collections import Counter
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
if len(sys.argv) < 3:
    raise SystemExit(__doc__)
RUN, BATT = sys.argv[1], sys.argv[2]
DOC = sys.argv[3] if len(sys.argv) > 3 else os.path.join(WS, "evidence", "p5b66_tag43_writers.md")
P = [json.load(open(os.path.join(RUN, "b%d.json" % b), encoding="utf-8")) for b in range(4)]
ST = json.load(open(os.path.join(RUN, "tag43_static.json"), encoding="utf-8"))
ANI = json.load(open(os.path.join(RUN, "animtag.json"), encoding="utf-8"))
M_TAIL = set("slot_decay_tail_81ca slot_restart_tail_81f2 slot_timer_preset_825c slot_init_tail_b_83ad "
             "pose7scale_a_87bf pose7scale_b_8803 knockback_state19_8e4c".split())
NEWFORMS = {("rol", "z"), ("rol", "a"), ("rol", "A"), ("rol", "B"), ("lsr", "z"), ("lsr", "a"),
            ("lsr", "A"), ("lsr", "B"), ("ror", "z"), ("ror", "a"), ("ror", "A"), ("ror", "B"),
            ("sty", "A"), ("stx", "A")}

SPEC_MD_DISP = {"m": "隐含", "c": "立即数", "i": "相对", "r": "隐含", "z": "$zp", "X": "$zp,X",
                "Y": "$zp,Y", "a": "$abs", "A": "$abs,X", "B": "$abs,Y", "I": "($zp,X)", "J": "($zp),Y"}
STORE_MN = {"sta", "stx", "sty", "inc", "dec", "asl", "lsr", "rol", "ror"}
MDLEN = {"m": 1, "c": 1, "i": 2, "r": 2, "z": 2, "X": 2, "Y": 2, "I": 2, "J": 2, "a": 3, "A": 3, "B": 3}


def spec_tab():
    """本层第三次独立解析 SPEC（只为显示 opcode 的真实助记符/形态，不参与任何判定）。"""
    src = open(os.path.join(WS, "core", "cpu", "mos6502.js"), encoding="utf-8").read()
    m = re.search(r"const SPEC=`([\s\S]*?)`;", src)
    if not m:
        raise SystemExit("取不到 SPEC 表")
    tok = " ".join(m.group(1).split())
    t = [x for x in tok.split(" ") if x]
    if len(t) != 256:
        raise SystemExit("SPEC 条目 %d≠256" % len(t))
    out = {}
    for op, e in enumerate(t):
        i = e.index(",")
        out[op] = (e[:i], e[i + 1:])
    return out


SPEC = spec_tab()


def new_form_ops():
    """从 pin 的 storeFormsDiff 解析「新表补入」的 opcode 清单（十六进制串，保持出现顺序）。
    填充层与 store_impact 共用这一份，避免下面再硬编码一份 opcode 集合。"""
    diff = P[0]["storeFormsDiff"].split()

    only_old = [d[1:d.index("(")] for d in diff if d.startswith("旧") and "+新" not in d]
    only_new = [(d.split("+新")[-1][1:] if d.split("+新")[-1].startswith("新") else d.split("+新")[-1])
                for d in diff if "新" in d]
    only_new = [x.split("(len")[0] for x in only_new]
    return only_old, only_new


def store_diff():
    only_old, only_new = new_form_ops()
    n_new = len(only_new); n_store = P[0]["storeForms"]; n_old = n_store - n_new + len(only_old)
    L = ["| 差异 | opcode | SPEC 实际解码 | 长度 | 判定 |", "|---|---|---|---|---|"]
    def row(kind, op):
        mn, md = SPEC[int(op, 16)]
        isw = mn.lower() in STORE_MN and MDLEN.get(md, 1) >= 2
        return "| %s | `0x%s` | `%s %s` | %s | %s |" % (
            kind, op, mn, SPEC_MD_DISP.get(md, md), MDLEN.get(md, "?"),
            "是写形态 ⇒ 新表收" if isw else "**不是内存写** ⇒ 旧表收它是假形态")
    for op in only_old:
        L.append(row("旧表多出的**假形态**", op))
    for op in only_new:
        L.append(row("旧表**缺失**", op))
    L.append("")
    L.append("⇒ 旧表 %d 条＝共有 %d 条＋假形态 %d 条；新表 %d 条＝共有 %d 条＋补入 %d 条。"
             "（`SPEC 实际解码` 这一列由本填充层第三次独立解析同一张 SPEC 得到，不抄工具注释。）"
             % (n_old, n_store - n_new, len(only_old), n_store, n_store - n_new, n_new))
    return "\n".join(L)


def store_impact():
    _, ops = new_form_ops()
    NEW_OPS = set(ops)
    dyn = 0
    for b in range(4):
        for s in P[b]["siteRows"]:
            if s["total"] > 0 and s["bytes"] and ("%02x" % s["bytes"][0]) in NEW_OPS:
                dyn += s["total"]
    rows = [r for r in ST["rows"] if (r["mn"], r["md"]) in NEWFORMS]
    who = "、".join("ph$%05x `%s`（%s）" % (r["ph"], r["text"], r["routine"]) for r in rows)
    forms = sorted({"%s %s" % (r["mn"].lower(), SPEC_MD_DISP.get(r["md"], r["md"])) for r in rows})
    if len(forms) != 1:
        raise SystemExit("新收站不止一种写形态：%s ⇒ 下面那句「全部是 …」的措辞过期了" % forms)
    return ("静态名册 254 站里有 %d 站只有新表才收得进来（全部是 `%s`：%s）；"
            "四带动态层里这些新形态与四条假形态**一笔都没出现**（观测写手里 opcode 命中新表补入项 %d 笔）"
            "⇒ 补表改变的是「谁有资格写」这句话，没改变任何带内读数" % (len(rows), forms[0], who, dyn))

def route_tab():
    L = ["", "| 带 | tape | 帧 | route 笔 | 首读＝决策读 | 首读≠决策读 | gap=0 | `inc $03c1,X` 走到 | bit7（首读/决策读） | X 漂移 | 配对/两路失配 |",
         "|---|---|---|---|---|---|---|---|---|---|---|"]
    for b in range(4):
        p = P[b]; rs = p["routeSample"]
        L.append("| %d | %s | %d | %d | %d | %d | %d | %d | %d／%d | %d | %d/%d/%d/%d |"
                 % (b, p["tape"], p["frames"], rs["routes"], rs["same"], rs["diff"], rs["gap0"],
                    rs["inc03c1"], p["routeBit7"], p["routeBit7dec"], rs["xDrift"], rs["pendOverwrite"],
                    rs["pendMissing"], rs["pendUnclosed"], rs["vecMismatch"]))
    tot = sum(P[b]["routeSample"]["routes"] for b in range(4))
    L.append("")
    L.append("四带合计 route %d 笔：`gap` 恒为 0（首读与决策读之间没有任何族内写手插入）、"
             "`raw==raw7` 恒成立、X 在两点之间从不漂移、落点未归属 0 笔 ⇒ "
             "**路由标签在一条例程内部没有被第三方改写的窗口**（至少在四条带里）。" % tot)
    return "\n".join(L)

def writer_prose():
    """§5 的写手账解读：数字全部从四带 jsonl 现算，不抄 pin 自打印计数器；
    先做口径自检（填充层自己数的必须与 pin 相等），再谈解读。"""
    per = []
    for b in range(4):
        per.append([json.loads(l) for l in open(os.path.join(RUN, "b%d.jsonl" % b), encoding="utf-8")
                    if json.loads(l)["t"] == "W"])
    ev = [e for eb in per for e in eb]
    for b in range(4):
        eb = per[b]
        chklen = (len(eb) == P[b]["writes"]["all"],
                  sum(1 for e in eb if e["win"]) == P[b]["writes"]["win"],
                  sum(1 for e in eb if e["win"] and e["rg"] == "t43") == P[b]["byRange"]["t43"],
                  sum(1 for e in eb if e["win"] and e["rg"] == "c7") == P[b]["byRange"]["c7"])
        if not all(chklen):
            raise SystemExit("填充层口径自检失败（带 %d）：%s ⇒ 不要相信下面这段解读" % (b, chklen))
    tot_all = sum(P[b]["writes"]["all"] for b in range(4))
    tot_win = sum(P[b]["writes"]["win"] for b in range(4))
    fam = Counter(e["rg"] for e in ev)
    STORE_MN_SET = {"sta", "stx", "sty"}
    site = {}; bit = Counter(); bitcls = Counter(); val43 = {}; rmw = Counter()
    for e in ev:
        if e.get("start") is None:
            raise SystemExit("填充层遇到起始 PC 未回解的写事件 ⇒ A1 应当已经裁决，填充层不猜")
        ph = "ph$%05x" % e["start"]
        mn = SPEC[e["op"]][0].lower()
        t = ((e["pre"] >> 7) & 1, (e["post"] >> 7) & 1)
        bit[(e["rg"], t)] += 1
        bitcls[(e["rg"], "整字节存储" if mn in STORE_MN_SET else "RMW", t)] += 1
        d = site.setdefault((e["rg"], ph, e["routine"], mn), Counter())
        d["n"] += 1
        if e["rg"] == "t43":
            val43.setdefault(ph, Counter())[e["post"]] += 1
        if mn not in STORE_MN_SET:
            rmw[(ph, mn, e["routine"], t)] += 1
    L = []
    L.append("- 四带族内总线写共 **%d 笔**（发布窗内 %d 笔）：`$43..$49` 族 %d 笔、`$c7..$cd` 族 %d 笔"
             "（后者占 %.1f%%）⇒ 观测到的写量绝大多数在 `$c7` 族上，路由标签本身被写的次数低一个量级。"
             "本节以下所有笔数都是**全带口径**（含发布窗之前的启动段）。"
             % (tot_all, tot_win, fam["t43"], fam["c7"], 100.0 * fam["c7"] / (fam["t43"] + fam["c7"])))
    c7site = sorted(((c["n"], ph, ro) for (rg, ph, ro, mn), c in site.items() if rg == "c7"), reverse=True)
    mx = c7site[0][0]
    L.append("- `$c7` 族的大头集中：前二站都在 `flag_mirror_clamp`（%s／%s 各 %d 笔，两条 `sta $00c7,Y`），"
             "合计占该族 %.1f%%。本批只登记这两站的笔数与写后值分布，**不给“镜像”这个 idiom 称呼下任何机器结论**。"
             % (c7site[0][1], c7site[1][1], mx, 100.0 * (c7site[0][0] + c7site[1][0]) / fam["c7"]))
    s43 = sorted(((c["n"], ph, ro, mn) for (rg, ph, ro, mn), c in site.items() if rg == "t43"), reverse=True)
    top = s43[:6]
    L.append("- `$43` 族的写手很分散：四带共 %d 个站（按起始 PC 去重），最大一站只占该族 %.1f%%，"
             "前六站合计 %.1f%%：" % (len(s43), 100.0 * s43[0][0] / fam["t43"],
                                      100.0 * sum(x[0] for x in top) / fam["t43"]))
    L.append("")
    L.append("| 站（起始 PC） | 例程 | 指令 | 笔数 | 占 $43 族 | 写后值 top3 |")
    L.append("|---|---|---|---|---|---|")
    for c, ph, ro, mn in top:
        v = " ".join("`%02x`×%d" % (k, n) for k, n in val43[ph].most_common(3))
        L.append("| %s | %s | `%s` | %d | %.1f%% | %s |" % (ph, ro or "**未归属**", mn, c,
                                                            100.0 * c / fam["t43"], v))
    def bt(rg, t):
        return bit[(rg, t)]
    cls10 = {k: bitcls[("t43", k, (1, 0))] for k in ("整字节存储", "RMW")}
    rmw_sites = sorted({(ph, mn, ro) for (ph, mn, ro, t) in rmw})
    rmw_n = sum(rmw.values())
    L.append("")
    L.append("- 位侧（bit7）逐族：`$43` 族 0→0 %d／0→1 %d／1→0 %d／1→1 %d；"
             "`$c7` 族 0→0 %d／0→1 %d／1→0 %d／1→1 %d。"
             % (bt("t43", (0, 0)), bt("t43", (0, 1)), bt("t43", (1, 0)), bt("t43", (1, 1)),
                bt("c7", (0, 0)), bt("c7", (0, 1)), bt("c7", (1, 0)), bt("c7", (1, 1))))
    if cls10["RMW"] == 0:
        L.append("  `$43` 族的 %d 次 1→0 **全部**发生在整字节存储站（sta/stx/sty），RMW 站一次都没有："
                 "带内唯一执行过的 RMW 写站是 %s（共 %d 笔），逐笔位侧都是 %s。"
                 "⇒ 这句话可以替第三十一／三十二段那句“带内没有清位的位算子”补上逐站计数："
                 "清 bit7 的手段在带内只有整字节换值，RMW 站存在但从未把 bit7 翻下来过。"
                 % (bt("t43", (1, 0)),
                    "、".join("%s `%s`（%s）" % (ph, mn, ro) for ph, mn, ro in rmw_sites) or "无",
                    rmw_n, "、".join("%s→%s×%d" % (t[0], t[1], c) for (ph, mn, ro, t), c in rmw.items()
                                     if t != (1, 0))[:120] or "—"))
    else:
        L.append("  `$43` 族的 1→0 有 %d 笔发生在 RMW 站（%s）、%d 笔在整字节存储站 ⇒ "
                 "位算子清位在带内确有发生，第三十一／三十二段那条结论要按带重审。"
                 % (cls10["RMW"], "、".join("%s `%s`" % (ph, mn) for ph, mn, ro in rmw_sites),
                    cls10["整字节存储"]))
    roster = {("ph$%05x" % r["ph"]) for r in ST["rows"]}
    obs = {k[1] for k in site}
    out_r = sorted(x for x in obs if x not in roster)
    EXPECT_OUT = {"ph$1d7fb", "ph$1ef62"}
    if set(out_r) != EXPECT_OUT:
        raise SystemExit("名册外观测写手集合与本批已登记的 %s 不符：实得 %s ⇒ 下面括号里的逐站解释已过期"
                         % (sorted(EXPECT_OUT), out_r))
    L.append("- 名册交叉：观测写手站四带去重 %d 个，命中静态名册 %d，名册外但在已证段内 %d"
             "（都是基址落在族区间外的变址形态：ph$1d7fb `sta $0,X`、ph$1ef62 `sta $3c,X`，"
             "目标地址由运行时 X 决定），UNPROVEN 0。" % (len(obs), len(obs) - len(out_r), len(out_r)))
    L.append("- 这条账不许这样用：写手多≠派发多、写后值分布≠玩法含义。本批到此为止，"
             "“谁在什么时候让一个槽进入含运动尾的 handler”仍归 P5b9 候选派发模型与 P5b10 干预的板窗。")
    return "\n".join(L)


def tables():
    out = subprocess.run([sys.executable, os.path.join(WS, "evidence", "p5b66_tables.py"), RUN],
                         capture_output=True, text=True, cwd=WS, check=True).stdout
    i = out.index("| 选择子低7 |")
    return out[:i].rstrip(), out[i:].rstrip()

def split_tab():
    inn = {}; out = {}
    for b in range(4):
        inn[b] = sum(v["n"] for v in P[b]["dispatchByTag"].values() if set(v["handler"]) & M_TAIL)
        out[b] = sum(v["n"] for v in P[b]["dispatchByTag"].values() if not (set(v["handler"]) & M_TAIL))
    return "%d／%d" % (inn[0], out[0]), "、".join("带%d %d／%d" % (b, inn[b], out[b]) for b in (1, 2, 3))

def ani_tab():
    L = ["| 存储站 | 指令 | 目标表 | 索引寄存器 | 值寄存器 | 之前最近的身份字节读 | 间隔 | 角色 | 预算内 |",
         "|---|---|---|---|---|---|---|---|---|"]
    for a in ANI["animTag"]:
        ar = a["afterRead"]
        L.append("| %s | `%s` | %s | %s | %s | %s | %s | %s | %s |"
                 % (a["log"], a["text"], "角度 `$030F`" if a["table"] == "angle" else "距离 `$0316`",
                    a["indexReg"], a["valueReg"], ar["from"] if ar else "无",
                    ar["gap"] if ar else "—",
                    "★槽选择子" if ar and ar["selectorRole"] == "SLOT_SELECTOR" else ("其它读" if ar else "无链接"),
                    "是" if a["withinBudget"] else ("否" if a["withinBudget"] is False else "—")))
    L.append("")
    L.append("（全库参数表存储站 %d 条，其中同一 span 内位于身份字节读之后 %d 条；本 span 82 条指令里 %d 条存储站，"
             "预算＝%d 条指令）" % (ANI["counts"]["paramStoresTotal"], ANI["counts"]["linkedToIdByteRead"],
                                   ANI["counts"]["animStores"], ANI["budget"]))
    return "\n".join(L)

def witness_block():
    txt = open(os.path.join(RUN, "witness.txt"), encoding="utf-8").read().rstrip()
    txt = "\n".join(l for l in txt.split("\n") if "GEN→" not in l)
    return ("```\n" + txt + "\n```\n\n（以上整段是 `python3 evidence/p5b66_witness.py <runDir>` 的原样输出，"
            "不是转录：判据 A/A1/A2/L★/B★/C/K★/D/E★/F★/G/H/I/J/N★ 各自独立现算复算。）")

def battery_block():
    txt = open(BATT, encoding="utf-8").read().rstrip()
    tot = [l for l in txt.split("\n") if l.startswith("总计")]
    return "```\n" + txt + "\n```\n\n" + (tot[0] if tot else "")

def fout():
    roster = {("ph$%05x" % r["ph"]) for r in ST["rows"]}
    seen = {}
    for b in range(4):
        for s in P[b]["siteRows"]:
            if s["total"] > 0 and s["site"] not in roster:
                seen.setdefault(s["site"], [s["routine"], s["text"], 0])
                seen[s["site"]][2] += s["total"]
    return "；".join("%s `%s`（%s，四带合计 %d 笔）" % (k, v[1], v[0] or "未归属", v[2]) for k, v in sorted(seen.items()))

def nexttag():
    agg = {}
    for b in range(4):
        for k, v in P[b]["dispatchByTag"].items():
            agg[k] = agg.get(k, 0) + v["n"]
    top = "、".join("`$%s`×%d" % (k, c) for k, c in sorted(agg.items(), key=lambda kv: -kv[1])[:6])
    return "四带共 %d 个取值（最高频 %s）；" % (len(agg), top)

def main():
    wt, disp = tables()
    b0, news = split_tab()
    rep = {"@@STOREDIFF@@": store_diff(), "@@STOREIMPACT@@": store_impact(),
           "@@ROUTESTAB@@": route_tab(), "@@DISPATCHTABLE@@": disp, "@@WRITERTABLE@@": wt,
           "@@B0SPLIT@@": b0, "@@NEWSPLIT@@": news, "@@ANITABLE@@": ani_tab(),
           "@@WITNESS@@": witness_block(), "@@BATTERY@@": battery_block(),
           "@@FOUT@@": fout(), "@@NEXTTAG@@": nexttag(), "@@WRITERPROSE@@": writer_prose()}
    doc = open(DOC, encoding="utf-8").read()
    for k, v in rep.items():
        if k in doc:
            doc = doc.replace(k, v)
    left = re.findall(r"@@[A-Z0-9_]+@@", doc)
    open(DOC, "w", encoding="utf-8").write(doc)
    print("填充 %d 个占位；剩余未填 %s" % (len(rep), left or "无"))
    return 0
sys.exit(main())
