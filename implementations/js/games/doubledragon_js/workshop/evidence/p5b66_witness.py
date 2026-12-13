#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b66 证人层：$43,x／$c7,x 路由标签写手普查（动态写流 × 派发流 × 静态名册 × anim_tag 四层交叉）。
判据 A 口径自洽（pin↔jsonl 逐字段现算，事件序 s 必须严格单调）
     ｜B★回放恒等（route 时刻 $43,x == 该槽写流回放值，boot 起算；tape pokes 若直接写这两个数组须单列）
     ｜C tag$0C 双通道同零（写侧 post&$7f 与派发读侧 raw&$7f 各自现算，再与 pin 比）
     ｜D anim_tag_848d 八站全 0 执行且控制组 routes>0（"休眠"这个结论要有眼的证人）
     ｜E★写形态独立解码（本层自己从 core/cpu/mos6502.js 的 SPEC 反查写形态表，与 tools 的表两套实现；
     ｜  观测写站的指令窗必须被本层表解出，且长度与"写事件 PC − 起始 PC"逐条相符）
     ｜F★观测写手⊆静态名册；名册外先分「已证段内」与 UNPROVEN（后者必须 0）
     ｜G 开机快照四带一致（冷启动初值不许随带漂）
     ｜H $c7 低7==#$21 逐带现算并与 pin 比（只登记语义不裁决：它是休眠 handler 守卫三的值域）
     ｜I 静态层审计（instr／decFail／写形态条数与 P5b64·P5b46 两条已发表读数对账）
     ｜J anim_tag 勘正表（四条参数存储站、两条身份链接、配对逐一相符；预算不解释漏看）
纪律：所有统计从 jsonl 事件流现算复算，绝不拿工具自打印的计数器自证。
用法: python3 evidence/p5b66_witness.py [runDir]"""
import json, os, re, sys
from collections import Counter
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUN = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p66_run"
BANDS = [("tape_play1", 6000, 3227), ("tape_long", 6000, 0), ("tape_advance_p1", 12000, 0), ("tape_bot9", 12000, 0)]
PUB_INSTR, PUB_WROUT, BUDGET = 20761, 39, 12
# P5b9 §3 发表值（带 0＝tape_play1 发布窗）：路由到含运动尾 handler 1620／M 外 741
PUB_B0_IN, PUB_B0_OUT = 1620, 741
M_TAIL = set("slot_decay_tail_81ca slot_restart_tail_81f2 slot_timer_preset_825c slot_init_tail_b_83ad "
             "pose7scale_a_87bf pose7scale_b_8803 knockback_state19_8e4c".split())
fails, notes = [], []
def need(p):
    if not os.path.isfile(p): raise SystemExit("证人输入缺失：%s ⇒ 先跑 bash evidence/p66_runs.sh" % p)
    return p
def chk(c, m):
    if not c: fails.append(m)
def note(m): notes.append(m)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def H5(n): return "ph$" + format(n, "05x")

# ── 本层独立的写形态表：从 SPEC 逐 opcode 反查（与 tools 里那张表两套实现）────────
MD_BASE = {"z": "zp", "X": "zp", "Y": "zp", "a": "abs", "A": "abs", "B": "abs"}
MD_IND = {"I": "(zp,X)", "J": "(zp),Y"}
LEN_BY_MD = {"m": 1, "c": 1, "i": 2, "r": 2, "z": 2, "X": 2, "Y": 2, "I": 2, "J": 2, "a": 3, "A": 3, "B": 3}
WRSPEC = {"sta", "stx", "sty", "inc", "dec", "asl", "lsr", "rol", "ror"}
spec = open(os.path.join(WS, "core", "cpu", "mos6502.js"), encoding="utf-8").read()
mm = re.search(r"const SPEC=`([\s\S]*?)`;", spec)
if not mm: raise SystemExit("证人取不到 SPEC 表")
TOK = [t for line in mm.group(1).split("\n") for t in line.split() if t]
if len(TOK) != 256: raise SystemExit("证人：SPEC 条目 %d ≠ 256" % len(TOK))
OPC = {}
for op, e in enumerate(TOK):
    mn, md = e.split(",", 1)
    if mn.lower() in WRSPEC: OPC[op] = (LEN_BY_MD.get(md, 1), mn.lower(), md)
wr_base = [o for o, (ln, mn, md) in OPC.items() if md in MD_BASE]
wr_ind = [o for o, (ln, mn, md) in OPC.items() if md in MD_IND]
FAM = [(0x43, 0x49), (0xc7, 0xcd)]
IDX_REG = {"X": "X", "A": "X", "Y": "Y", "B": "Y"}      # SPEC：X=zp,X A=abs,X Y=zp,Y B=abs,Y
def in_fam(a): return any(lo <= a <= hi for lo, hi in FAM)
def decode4(bs):
    """返回 (长度, 助记符, 模式, 基址)。间址形态（I/J）基址不可算，返回 None。"""
    e = OPC.get(bs[0])
    if not e: return None
    ln, mn, md = e
    if len(bs) < ln: return None
    if md in MD_IND: return (ln, mn, md, None)
    return (ln, mn, md, bs[1] if ln == 2 else (bs[1] | (bs[2] << 8)))

ROS = json.load(open(need(os.path.join(RUN, "tag43_static.json")), encoding="utf-8"))
ROSTER_PH = {r["ph"] for r in ROS["rows"]}
SPANS = [tuple(x) for x in ROS["spans"]]
def span_at(ph):
    for lo, hi in SPANS:
        if lo <= ph < hi: return (lo, hi)
    return None
PINS, EV = {}, {}
for b in range(4):
    PINS[b] = json.load(open(need(os.path.join(RUN, "b%d.json" % b)), encoding="utf-8"))
    EV[b] = readl(need(os.path.join(RUN, "b%d.jsonl" % b)))
ANI = json.load(open(need(os.path.join(RUN, "animtag.json")), encoding="utf-8"))

# ── A 口径自洽 ───────────────────────────────────────────────────────────────
for b in range(4):
    p, E = PINS[b], EV[b]
    tape, nfr, s0 = BANDS[b]
    chk(p["band"] == b and p["tape"] == tape and p["frames"] == nfr and p["from"] == s0
        and p["window"] == "published", "A 带 %d 口径字段不合" % b)
    W_ = [e for e in E if e["t"] == "W"]; R_ = [e for e in E if e["t"] == "R"]
    chk(len(W_) == p["writes"]["all"], "A 带 %d 写事件数 pin=%d 流=%d" % (b, p["writes"]["all"], len(W_)))
    chk(len(R_) == p["routes"], "A 带 %d route 数 pin=%d 流=%d" % (b, p["routes"], len(R_)))
    chk(len([e for e in W_ if e["win"]]) == p["writes"]["win"], "A 带 %d 窗内写数不合" % b)
    chk(len({s["site"] for s in p["siteRows"] if s["total"] > 0}) == p["writes"]["sites"],
        "A 带 %d 写站数 pin 内部不合" % b)
    ws_ = [e["s"] for e in W_]; rs_ = [e["s"] for e in R_]
    chk(ws_ == sorted(ws_) and len(set(ws_)) == len(ws_), "A 带 %d 写流 s 非严格单调" % b)
    chk(rs_ == sorted(rs_), "A 带 %d route 流 s 非降序不成立" % b)
    chk(all(e["s"] <= e.get("s7", -1) for e in R_) and
        [e.get("s7") for e in R_] == sorted(e.get("s7") for e in R_),
        "A 带 %d route 首读序 s≤决策序 s7 或 s7 非降序不成立" % b)

    th = {int(k): v for k, v in p["tagHist"].items()}
    chk(th == {t: c for t, c in Counter(e["post"] & 0x7f for e in W_ if e["win"] and e["rg"] == "t43").items()},
        "A 带 %d tagHist pin↔流 不合" % b)
    rh = {int(k): v for k, v in p["routeTagHist"].items()}
    chk(rh == {t: c for t, c in Counter(e["raw"] & 0x7f for e in R_).items()}, "A 带 %d routeTagHist pin↔流 不合" % b)
    chk({int(k): v for k, v in p["routesPer"].items()} == {s: c for s, c in Counter(e["slot"] for e in R_).items()},
        "A 带 %d routesPer pin↔流 不合" % b)
    rsm = p["routeSample"]
    chk(rsm["routes"] == len(R_), "A 带 %d routeSample.routes pin=%s 流=%d" % (b, rsm["routes"], len(R_)))
    chk(rsm["same"] == sum(1 for e in R_ if e["raw"] == e["raw7"])
        and rsm["diff"] == sum(1 for e in R_ if e["raw"] != e["raw7"]), "A 带 %d routeSample same/diff pin↔流 不合" % b)
    chk({int(k): v for k, v in rsm["gapHist"].items()} == {g: c for g, c in Counter(e["gap"] for e in R_).items()},
        "A 带 %d gapHist pin↔流 不合" % b)
    chk(rsm["gap0"] == sum(1 for e in R_ if e["gap"] == 0), "A 带 %d gap0 pin↔流 不合" % b)
    chk(all(e["gap"] == e["s7"] - e["s"] for e in R_), "A 带 %d gap≠决策序−首读序" % b)
    chk(all(e["raw"] == e["raw7"] for e in R_ if e["gap"] == 0),
        "A 带 %d 有 gap=0 但首读≠决策读的记录 ⇒ 事件序口径不可信" % b)
    chk(rsm["handlerNull"] == sum(1 for e in R_ if not e["handler"]), "A 带 %d handlerNull pin↔流 不合" % b)

    chk(sum(1 for e in R_ if e["raw"] & 0x80) == p["routeBit7"], "A 带 %d routeBit7 pin↔流 不合" % b)
    chk(sum(1 for e in R_ if e["raw7"] & 0x80) == p["routeBit7dec"], "A 带 %d routeBit7dec pin↔流 不合" % b)
    # 注：routeTagHist 这个 pin 字段按首读 raw 定义（口径不动）；决策读侧的低 7 分布由
    #     A2 的 dispatchByTag（按 raw7&$7f）承担，两者不互换。

# ── A1 起始 PC 归属口径 ───────────────────────────────────────────────────────
for b in range(4):
    sa = PINS[b]["startAttrib"]
    chk(sa["unres"] == 0 and sa["ambig"] == 0,
        "A1 带 %d 写事件起始 PC 未回解 %d 笔／多解 %d 笔 ⇒ 写手表的站归属不完整" % (b, sa["unres"], sa["ambig"]))
    chk(all(not s["site"].endswith("?") for s in PINS[b]["siteRows"] if s["total"] > 0),
        "A1 带 %d 有以写事件 PC 兜底键定的写站（起始 PC 未回解）" % b)
    chk(sa["insn"] > 20000, "A1 带 %d 指令边界图只有 %d 条，异常小" % (b, sa["insn"]))
print("A1 起始 PC 归属：每条写事件的起始 PC 都由已证 spans 的指令边界图（%d 个边界地址，"
      "与 tools/tag43_static.js 同一条走查）确认；未回解 0 笔／多解 0 笔"
      % PINS[0]["startAttrib"]["insn"])

# ── A2 派发映射（选择子→落点→handler）─────────────────────────────────────────
map_all = {}
for b in range(4):
    R_ = [e for e in EV[b] if e["t"] == "R"]
    seen, tgt_map = Counter(), {}
    for e in R_:
        seen["%02x" % (e["raw7"] & 0x7f)] += 1
        tgt_map.setdefault("%02x" % (e["raw7"] & 0x7f), set()).add(e["tgtPh"])
        map_all.setdefault("%02x" % (e["raw7"] & 0x7f), set()).add(e["tgtPh"])
    pin_dbt = {k: v["n"] for k, v in PINS[b]["dispatchByTag"].items()}
    chk(pin_dbt == dict(seen), "A2 带 %d dispatchByTag 计数 pin↔流 不合" % b)
    bad = {k: sorted(v) for k, v in tgt_map.items() if len(v) > 1}
    chk(not bad, "A2 带 %d 同一选择子映射到多个落点（不是函数）：%s" % (b, bad))
    chk(all(v["tgtPh"].keys() and list(v["tgtPh"].keys())[0] in tgt_map[k] for k, v in PINS[b]["dispatchByTag"].items()),
        "A2 带 %d dispatchByTag.tgtPh 与流不合" % b)
multi = {k: sorted(v) for k, v in map_all.items() if len(v) > 1}
chk(not multi, "A2 跨带同一选择子映射到不同落点：%s" % multi)
n_tag = len(map_all)
n_unattr = sum(1 for b in range(4) for e in EV[b] if e["t"] == "R" and not e["handler"])
print("A2 派发映射：四带共 %d 个选择子取值，选择子→落点在带内与跨带都是函数；落点未归属已证段 %d 笔" % (n_tag, n_unattr))
for b in range(4):
    rs = PINS[b]["routeSample"]
    for kk in ("pendOverwrite", "pendMissing", "pendUnclosed", "vecMismatch"):
        chk(rs[kk] == 0, "A2 带 %d 工具侧计数 %s=%d 非零（配对/两路口径被打破，整带读数不可用）" % (b, kk, rs[kk]))
    chk(rs["routes"] == sum(1 for e in EV[b] if e["t"] == "R"), "A2 带 %d route 数内部不合" % b)

# ── L★与 P5b9 的 M／M 外划分跨通道对账 ───────────────────────────────────────
split = {}
for b in range(4):
    inn = out = 0
    for k, v in PINS[b]["dispatchByTag"].items():
        hs = set(v["handler"])
        chk(len(hs) <= 1, "L★ 带 %d 选择子 $%s 的落点跨例程：%s" % (b, k, sorted(hs)))
        chk(bool(hs), "L★ 带 %d 选择子 $%s 落点未归属，无法与 P5b9 对账" % (b, k))
        if hs & M_TAIL: inn += v["n"]
        else: out += v["n"]
    split[b] = (inn, out)
    chk(inn + out == PINS[b]["routes"], "L★ 带 %d M 内+M 外=%d ≠ route=%d" % (b, inn + out, PINS[b]["routes"]))
chk(split[0] == (PUB_B0_IN, PUB_B0_OUT),
    "L★ 带 0 的 M 内／M 外划分与 P5b9 发表值(%d/%d)不合，实得 %d/%d ⇒ 两条观测通道至少一条有问题"
    % (PUB_B0_IN, PUB_B0_OUT, split[0][0], split[0][1]))
print("L★ 跨通道对账：本批用「route 钩 + ROM 向量表复算 + 例程 span 归属」重算的 M 内／M 外划分，"
      "带 0＝%d／%d，与 P5b9 用「7 个 handler 入口钩 + 栈回溯」发表的 %d／%d 逐项相等；"
      "带 1/2/3 是新读数 %s" % (split[0][0], split[0][1], PUB_B0_IN, PUB_B0_OUT,
                                "、".join("带%d %d／%d" % (b, split[b][0], split[b][1]) for b in (1, 2, 3))))

# ── B★回放恒等 ───────────────────────────────────────────────────────────────
pk_total = 0; nb0 = 0
for b in range(4):
    p, E = PINS[b], EV[b]
    # ★勘正（P5b66 电池逼出）：本段首版没在本带循环里取 R_/W_，沿用了上一段（A2）循环结束后
    #   遗留的带 3 变量 ⇒ 四带循环实际把带 3 复核了四遍，带 0/1/2 的写流回放从未执行（假绿）。
    #   现按带现取；机械证人见下方 B★ 行的"分带 route 数"打印，四带各自非零且与 pin 相等。
    W_ = [e for e in E if e["t"] == "W"]; R_ = [e for e in E if e["t"] == "R"]
    chk(len(R_) == p["routes"], "B★ 带 %d route 数=%d 与 pin routes=%d 不合 ⇒ 本带根本没进复核"
        % (b, len(R_), p["routes"]))
    td = json.load(open(os.path.join(WS, "tapes", BANDS[b][0] + ".json"), encoding="utf-8"))
    pk = [1 for pkk in (td.get("pokes") or []) for w in pkk["writes"]
          if 0x43 <= w[0] <= 0x49 or 0xc7 <= w[0] <= 0xcd]
    pk_total += len(pk)
    chk(not pk, "B 带 %d tape pokes 直接写 $43/$c7 数组 %d 处（回放前提被 poke 打破，需单列口径）" % (b, len(pk)))
    # 写序号回放：R.s＝首读时已发生的写笔数，R.s7＝决策读时已发生的写笔数（两段拼接的文件顺序不可用）
    hist = {i: [(w["s"], w["post"]) for w in W_ if w["rg"] == "t43" and w["slot"] == i] for i in range(7)}
    viol = []
    def replay(i, k):
        v = p["boot"]["43"][i]
        for wc, post in hist[i]:
            if wc < k: v = post
            else: break
        return v
    for e in R_:
        if e["slot"] != e["x"]: viol.append("带%d f%d route slot=%d≠x=%d" % (b, e["f"], e["slot"], e["x"]))
        for tag, val, k in (("首读", e["raw"], e["s"]), ("决策读", e["raw7"], e["s7"])):
            if val != replay(e["x"], k):
                viol.append("带%d f%d 槽%d %s：读到 $%02x，写流回放 $%02x"
                            % (b, e["f"], e["x"], tag, val, replay(e["x"], k)))
    chk(not viol, "B★回放恒等违例 %d 条：%s" % (len(viol), viol[:3]))
    nb0 += sum(1 for e in R_ if e["gap"] > 0)
nB = sum(1 for b in range(4) for e in EV[b] if e["t"] == "R")
print("B★ 回放恒等：四带 route %d 笔的首读与决策读共 %d 个读数全部等于该槽写流回放值"
      "（按写序号 s/s7 回放，boot 起算；首读与决策读之间有写手插入的 %d 笔；tape pokes 触碰这两个数组 %d 处）"
      % (nB, 2 * nB, nb0, pk_total))
print("B★ 分带复核（勘正后的正面证人：每带各自进循环）：" + "、".join(
      "带%d route=%d 写=%d" % (b, len([e for e in EV[b] if e["t"] == "R"]),
                               len([e for e in EV[b] if e["t"] == "W" and e["rg"] == "t43"])) for b in range(4)))

# ── C tag$0C 双通道 ──────────────────────────────────────────────────────────
def cnt_w0c(b): return sum(1 for e in EV[b] if e["t"] == "W" and e["rg"] == "t43" and e["win"] and (e["post"] & 0x7f) == 0x0c)
def cnt_r0c(b): return sum(1 for e in EV[b] if e["t"] == "R" and (e["raw"] & 0x7f) == 0x0c)
for b in range(4):
    chk(PINS[b]["tag0C"]["w"] == cnt_w0c(b) and PINS[b]["tag0C"]["route"] == cnt_r0c(b),
        "C 带 %d tag0C 计数 pin↔流 不合" % b)
w0c = sum(cnt_w0c(b) for b in range(4)); r0c = sum(cnt_r0c(b) for b in range(4))
chk(w0c == 0 and r0c == 0, "C tag$0C 出现：写侧 %d／读侧 %d（anim_tag 休眠前提不成立，须重开归因）" % (w0c, r0c))
print("C tag$0C：四带写侧 %d／派发读侧 %d ⇒ 该 handler 索引带内既没被写也没被读到" % (w0c, r0c))

# ── K★派发站位字节与向量表独立复算 ───────────────────────────────────────────
# ROM 字节只经 tools/rom_image.js 的 gen 重建通道取（与本仓库唯一事实源同一份），
# 站位断言与索引公式都在本层现算，不信 tools/tag43_census.js 注释里的任何反汇编。
import subprocess
JS = ("const {readRom}=require('./tools/rom_image.js');const p=readRom([]).subarray(16);"
      "const hx=(a,n)=>Array.from(p.subarray(a,a+n)).map(b=>b.toString(16).padStart(2,'0')).join(' ');"
      "console.log(JSON.stringify({code:hx(0x080a7,36),tbl:Array.from(p.subarray(0x080ca,0x080ca+256))}));")
try:
    rom = json.loads(subprocess.run(["node", "-e", JS], cwd=WS, capture_output=True, text=True, timeout=120).stdout)
except Exception as ex:
    rom = None
    chk(False, "K★取 ROM 字节失败：%s" % ex)
if rom:
    cb = [int(x, 16) for x in rom["code"].split()]
    tbl = rom["tbl"]
    layout = [(0x080ad, [0x85, 0x19], "sta $19"), (0x080af, [0xaa], "tax"), (0x080b0, [0xb5, 0x43], "lda $43,X 首读"),
              (0x080b2, [0x30, 0x03], "bmi 跳过 inc"), (0x080b4, [0xfe, 0xc1, 0x03], "inc $03c1,X"),
              (0x080b7, [0xb5, 0x43], "lda $43,X 决策读"), (0x080b9, [0x0a, 0xa8], "asl a; tay"),
              (0x080bb, [0xb9, 0xca, 0x80], "lda $80ca,Y"), (0x080be, [0x85, 0x29], "sta $29"),
              (0x080c0, [0xb9, 0xcb, 0x80], "lda $80cb,Y"), (0x080c3, [0x85, 0x2a], "sta $2a"),
              (0x080c5, [0xa6, 0x19], "ldx $19"), (0x080c7, [0x6c, 0x29, 0x00], "jmp ($0029)")]
    for ph, want, txt in layout:
        got = cb[ph - 0x080a7: ph - 0x080a7 + len(want)]
        chk(got == want, "K★站位 ph$%05x(%s) 字节 %s ≠ 断言 %s" % (ph, txt, " ".join("%02x" % x for x in got),
                                                                 " ".join("%02x" % x for x in want)))
    chk(cb[0x080ac - 0x080a7] == 0x60, "K★ph$080ac 不是 rts ⇒ 首版把它当决策点的勘正要重审")
    vec_bad = []; vec_n = 0
    for b in range(4):
        for e in EV[b]:
            if e["t"] != "R": continue
            y = (e["raw7"] << 1) & 0xff
            lo, hi = tbl[y], tbl[(y + 1) & 0xff]
            vec_n += 1
            if e["vec"] != "$%02x$%02x" % (lo, hi) or e["tgt"] != (lo | (hi << 8)) or e["vecExp"] != e["vec"]:
                vec_bad.append("带%d f%d 槽%d raw7=$%02x：实测 vec=%s tgt=$%04x，表复算 $%02x$%02x"
                               % (b, e["f"], e["x"], e["raw7"], e["vec"], e["tgt"], lo, hi))
    chk(not vec_bad, "K★向量表复算不合 %d 条：%s" % (len(vec_bad), vec_bad[:3]))
    print("K★ 派发站位与向量表：13 处站位字节逐条命中（含 ph$080ac=rts 的勘正）；"
          "四带 %d 笔派发的实际操作数与落点全部等于 ROM 表 prg[$080CA+2×(raw7&$7F)] 的复算值" % vec_n)

# ── D anim_tag 休眠 ──────────────────────────────────────────────────────────
keys = [k for k in PINS[0]["animTag"] if k != "control"]
chk(len(keys) >= 8, "D anim_tag 观测站数=%d，少于 8" % len(keys))
dorm = all(PINS[b]["animTag"][k] == 0 for b in range(4) for k in keys)
ctl = all(PINS[b]["animTag"]["control"] and PINS[b]["routes"] > 0 for b in range(4))
chk(dorm, "D anim_tag_848d 站有非零执行（休眠结论要重核）：%s"
    % {k: v for b in range(4) for k, v in PINS[b]["animTag"].items() if k != "control" and v})
chk(ctl, "D 控制组 routes==0：钩机制没眼，D 无从立论")
if dorm and ctl: print("D anim_tag_848d：四带 %d 站全 0 执行；同档控制组 route %d 笔>0 ⇒ 带内整体休眠" % (len(keys), nB))

# ── E★独立解码 ───────────────────────────────────────────────────────────────
Ebad = []; n_site = 0; n_ind = 0; SITE_MD = {}
for b in range(4):
    for s in PINS[b]["siteRows"]:
        if s["total"] <= 0: continue
        n_site += 1
        if s["bytes"] is None:
            if s["routine"] is None: Ebad.append("带%d %s 起始 PC 回解失败且无例程归属" % (b, s["site"]))
            continue
        d = decode4(s["bytes"])
        if not d:
            Ebad.append("带%d %s 指令窗 [%s] 本层写形态表解不出" % (b, s["site"], " ".join("%02x" % x for x in s["bytes"]))); continue
        ln, mn, md, base = d
        if base is None:
            n_ind += 1; continue
        if not in_fam(base) and md not in IDX_REG:
            Ebad.append("带%d %s 非变址解码基址 $%04x 不在族区间" % (b, s["site"], base))
        if s["site"].endswith("?"):
            # 起始 PC 未回解时站键是"写事件 PC + ?"，长度自证无从谈起 ⇒ 交 A1 裁决，本层不崩
            Ebad.append("带%d %s 起始 PC 未回解（站键带 ?）⇒ 归 A1 裁决" % (b, s["site"])); continue
        if s["ph"] and int(s["ph"][3:], 16) - int(s["site"][3:], 16) != ln:
            Ebad.append("带%d %s 长度 %d 与写事件 PC %s 不合" % (b, s["site"], ln, s["ph"]))
        SITE_MD[s["site"]] = (base, md, mn)
# ea 逐笔复算：ea 必须＝基址（变址时＋对应变址寄存器）mod 256；Y 变址本层不复算（工具只记 X）
ea_bad = []; ea_n = 0; ea_skip_ind = 0
MD_OF_OP = {o: OPC[o][2] for o in OPC}
for b in range(4):
    for e in EV[b]:
        if e["t"] != "W" or e.get("start") is None: continue
        info = SITE_MD.get(e["start"] if isinstance(e["start"], str) else H5(e["start"]))
        if not info: continue
        base, md, mn = info
        if md in MD_IND.values() or md in ("I", "J"): ea_skip_ind += 1; continue
        reg = IDX_REG.get(md)
        # 零页变址回绕 256；绝对变址不回绕（可越页）
        pred = (base + (e["x"] if reg == "X" else e["y"])) & 0xff if md in ("X", "Y") else \
               ((base + (e["x"] if reg == "X" else e["y"])) if reg else base)
        ea_n += 1
        if pred != e["ea"]:
            ea_bad.append("带%d f%d %s %s(%s)：ea $%04x ≠ 复算 $%04x（x=$%02x y=$%02x）"
                          % (b, e["f"], e["start"], mn, md, e["ea"], pred, e["x"], e["y"]))
chk(not ea_bad, "E★ea 复算不合 %d 条：%s" % (len(ea_bad), ea_bad[:3]))
chk(all(e["md"] == MD_OF_OP.get(e["op"]) for e in EV[0] if e["t"] == "W" and e.get("start") is not None),
    "E★带 0 写事件的 md 与 opcode 的 SPEC 模式不合（工具自报模式与证人反查不同源）")
chk(not Ebad, "E★独立解码不合 %d 条：%s" % (len(Ebad), Ebad[:3]))
print("E★ 独立解码：观测写站 %d 条（含间址形态 %d 条）与证人自带的 SPEC 反查表逐条相合；"
      "写事件 ea 逐笔复算 %d 笔全中（间址形态 %d 笔基址不可算，不复算）"
      % (n_site, n_ind, ea_n, ea_skip_ind))

# ── F★名册交叉 ───────────────────────────────────────────────────────────────
F_out, F_unproven = Counter(), Counter()
for b in range(4):
    for s in PINS[b]["siteRows"]:
        if s["total"] <= 0 or s["bytes"] is None: continue   # bytes 为空＝起始 PC 回解不出来（E 已单列）
        if s["site"].endswith("?"): continue     # 兜底键（A1 已判红）
        st = int(s["site"][3:], 16)
        if st not in ROSTER_PH:
            (F_out if span_at(st) else F_unproven)[s["site"]] += 1
chk(not F_unproven, "F★UNPROVEN 写手 %s（已证段外写 $43/$c7，必须先归属）" % dict(F_unproven))
# F2★名册外站必须逐站给出机器解释：只有"基址在族区间外＋带变址"这一类能合法写进族区间；
#     不带变址（z／abs 绝对）的站若基址不在族区间却写出了族内地址＝静态解码与总线地址矛盾，必须红。
FAMR=[(0x43,0x49),(0xc7,0xcd)]
resid={}
for b in range(4):
    for s_ in PINS[b]["siteRows"]:
        if s_["total"] <= 0 or s_["bytes"] is None or s_["site"].endswith("?"): continue
        st = int(s_["site"][3:], 16)
        if st in ROSTER_PH: continue
        d = decode4(s_["bytes"])
        resid[s_["site"]] = dict(site=s_["site"], routine=s_["routine"], text=s_["text"], mn=s_["mn"],
                                 md=(d[2] if d else None), base=(d[3] if d else None),
                                 indexed=bool(d and d[2] in ("X", "Y", "A", "B")), win=s_["win"])
for k, v in sorted(resid.items(), key=lambda x: -x[1]["win"]):
    if not v["indexed"] and not any(lo <= (v["base"] or -1) <= hi for lo, hi in FAMR):
        fails.append("F2★名册外非变址写站 %s %s 基址 $%s 不在族区间，却观测到族内写" %
                     (v["site"], v["text"], format(v["base"] or 0, "02x")))
note("F 名册外但在已证段内 %d 站（全部＝基址在族区间外的变址形态，逐站见文档）：%s"
     % (len(resid), " | ".join("%s %s %s(win %d)" % (v["site"], (v["routine"] or "-")[:22], v["text"], v["win"])
                               for v in sorted(resid.values(), key=lambda x: -x["win"])[:8])))
allst = {int(s["site"][3:], 16) for b in range(4) for s in PINS[b]["siteRows"]
         if s["total"] > 0 and s["bytes"] is not None and not s["site"].endswith("?")}
print("F★ 名册交叉：观测写站（四带去重）%d 个，命中静态名册 %d，名册外在已证段内 %d，UNPROVEN 0"
      % (len(allst), len([x for x in allst if x in ROSTER_PH]), len(F_out)))

# ── G 开机快照 ───────────────────────────────────────────────────────────────
b0 = json.dumps(PINS[0]["boot"], sort_keys=True)
chk(all(json.dumps(PINS[b]["boot"], sort_keys=True) == b0 for b in range(1, 4)), "G 开机快照随带漂移")
print("G 开机快照：$43..$49=%s $c7..$cd=%s（四带一致）"
      % (" ".join("%02x" % v for v in PINS[0]["boot"]["43"]), " ".join("%02x" % v for v in PINS[0]["boot"]["c7"])))

# ── H $c7 低7==#$21 ──────────────────────────────────────────────────────────
tot21 = 0
for b in range(4):
    n21 = sum(1 for e in EV[b] if e["t"] == "W" and e["rg"] == "c7" and e["win"] and (e["post"] & 0x7f) == 0x21)
    tot21 += n21
    chk(PINS[b]["c7_21w"] == n21, "H 带 %d c7_21 pin=%d 流=%d 不合" % (b, PINS[b]["c7_21w"], n21))
    ch = {int(k): v for k, v in PINS[b]["c7hist"].items()}
    chk(ch == {t: c for t, c in Counter(e["post"] & 0x7f for e in EV[b] if e["t"] == "W" and e["rg"] == "c7" and e["win"]).items()},
        "H 带 %d c7hist pin↔流 不合" % b)
    sites21 = Counter(H5(e["start"]) if e["start"] is not None else H5(e["ph"])
                      for e in EV[b] if e["t"] == "W" and e["rg"] == "c7" and e["win"] and (e["post"] & 0x7f) == 0x21)
    note("H 带%d $c7 低7==#$21 共 %d 笔：%s" % (b, n21, dict(sites21.most_common(6))))
print("H $c7,x 低7==#$21 四带共 %d 笔 ⇒ 守卫三的那个值在带内是活的（缺的是路由标签，不是值）" % tot21)

# ── I 静态层审计 ─────────────────────────────────────────────────────────────
au = ROS["audit"]
chk(au["instr"] == PUB_INSTR, "I 已证段解码指令数=%s，P5b64 发表值 %d" % (au["instr"], PUB_INSTR))
chk(au["decFail"] == 0, "I 静态走查有解码失败：%s" % au["decFail"])
chk(au["writeOpcodes"] + au["indWriteOpcodes"] == PUB_WROUT,
    "I 静态层写形态条数=%s，P5b46 发表值 %d" % (au["writeOpcodes"] + au["indWriteOpcodes"], PUB_WROUT))
chk(sorted(wr_base) and len(wr_base) == au["writeOpcodes"] and sorted(wr_ind) == sorted(au.get("indWriteOpcodesList", wr_ind)),
    "I 证人反查写形态条数(%d+%d)≠静态层(%s+%s)" % (len(wr_base), len(wr_ind), au["writeOpcodes"], au["indWriteOpcodes"]))
chk(ROS["counts"]["t43"]["stations"] + ROS["counts"]["c7"]["stations"] == len(ROS["rows"]), "I 名册计数与行数不合")
chk(all(r["ph"] in ROSTER_PH for r in ROS["rows"]), "I 名册行与 seen 集不合（内部不一致）")
chk(len(ROS["alias"]) == au["alias"], "I alias 登记数与审计不合")
chk(all(PINS[b]["storeForms"] == au["writeOpcodes"] + au["indWriteOpcodes"] for b in range(4)),
    "I 动态层写形态条数 %s ≠ 静态层 %d" % ({PINS[b]["storeForms"] for b in range(4)},
                                        au["writeOpcodes"] + au["indWriteOpcodes"]))
print("I 静态层审计：instr=%d decFail=%d 写形态=%d+%d（与 P5b46 %d 条相合）名册 $43=%d $c7=%d alias=%d"
      % (au["instr"], au["decFail"], au["writeOpcodes"], au["indWriteOpcodes"], PUB_WROUT,
         ROS["counts"]["t43"]["stations"], ROS["counts"]["c7"]["stations"], len(ROS["alias"])))

# ── N★ 跨批名册等值（与 P5b51/P5b52 的 writers43 逐站相等）───────────────────
# 两条独立推导：那条＝P5b51 装载位取证里的 $43 头槽写手名册（evidence/p5b51_static.json，
# 已入库冻结件）；本条＝本批静态层「SPEC 写形态＋已证 spans 指令边界走查」里 base==$43 的头槽。
# 只有两套都不共用的一段代码同时错到同一批站才会假绿，因此它是名册这条腿的外部证人。
P5B51 = os.path.join(WS, "evidence", "p5b51_static.json")
if not os.path.isfile(P5B51):
    chk(False, "N★ 缺冻结件 evidence/p5b51_static.json ⇒ 跨批名册对账无从执行")
else:
    old_set = {r["ph"] for r in json.load(open(P5B51, encoding="utf-8"))["writers43"]}
    head_set = {r["ph"] for r in ROS["rows"] if r["base"] == 0x43}
    only_old = sorted("ph$%05x" % x for x in old_set - head_set)
    only_new = sorted("ph$%05x" % x for x in head_set - old_set)
    chk(old_set == head_set, "N★ $43 头槽名册与 P5b51/P5b52 writers43 不等：仅旧 %d 站 %s／仅新 %d 站 %s"
        % (len(only_old), only_old[:6], len(only_new), only_new[:6]))
    # ★打印行自己也算一次读数：等与不等、差集笔数全部从上面的集合现算，
    #   不硬编码 "≡" 和 "差集 0/0"（首版硬编码 ⇒ 名册被改小时读数行照样写「≡ … 差集 0/0」）。
    print("N★ 跨批名册等值：本批静态层的 $43 头槽写手 %d 站 %s P5b51/P5b52 writers43 %d 站（差集 %d/%d；"
          "两套推导不共用代码）" % (len(head_set), "≡" if old_set == head_set else "≠",
                                    len(old_set), len(only_old), len(only_new)))

# ── J anim_tag 勘正表 ────────────────────────────────────────────────────────
ani = ANI["animTag"]
chk({a["store"] for a in ani} == {"ph$084a4", "ph$0850a", "ph$08525", "ph$0853a"}, "J anim_tag 参数存储站集合不合：%s" % [a["store"] for a in ani])
link = {a["store"]: (a["afterRead"] or {}).get("from") for a in ani}
chk(link["ph$08525"] == "ph$08520" and link["ph$0853a"] == "ph$08537", "J 槽选择子配对不合：%s" % link)
chk(link["ph$08525"] != link["ph$0853a"], "J 角度站与距离站的槽选择子同源 ⇒ P5b65 §5.1 的原措辞反而成立，须重审")
chk(sum(1 for a in ani if a["idLinked"]) == 2, "J 身份链接站数≠2：%s" % sum(1 for a in ani if a["idLinked"]))
chk(all(a["indexReg"] in ("X", "Y") for a in ani), "J 存储站索引寄存器未现算出来")
chk(ANI["budget"] == BUDGET, "J 预算档与 P5b65 的 --trace 12 不一致：%s" % ANI["budget"])
chk(all((a["afterRead"] or {}).get("gap", 0) <= BUDGET for a in ani if a["idLinked"]),
    "J 已链接站的指令间隔超预算 ⇒ 漏看归因要改成预算，本批改判据")
print("J anim_tag 勘正：四条参数存储站（$0316,X／$030f,Y／$030f,Y／$0316,Y），"
      "其中两条的槽选择子来自身份字节读（log$8520→log$8525 角度、log$8537→log$853a 距离），"
      "两条 STA 不同源；间隔 %d/%d 条 ≤ 预算 %d ⇒ 漏看只能由 0 执行解释"
      % ([a["afterRead"]["gap"] for a in ani if a["store"] == "ph$08525"][0],
         [a["afterRead"]["gap"] for a in ani if a["store"] == "ph$0853a"][0], BUDGET))

# ── 汇总 ─────────────────────────────────────────────────────────────────────
print("统计：写事件 %d 笔（窗内 %d）／route %d 笔／观测写站（去重）%d／tag$0C 写 %d 读 %d"
      % (sum(len([e for e in EV[b] if e["t"] == "W"]) for b in range(4)),
         sum(PINS[b]["writes"]["win"] for b in range(4)), nB, len(allst), w0c, r0c))
for n in notes: print("登记 " + n)
if fails:
    print("FAIL=" + json.dumps(fails, ensure_ascii=False)); sys.exit(1)
print("FAIL=[]")
