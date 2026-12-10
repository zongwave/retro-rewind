#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b37 `($19,$1A)` 槽对枚举与扫描漏斗 的独立复算层。

纪律：本文件**只吃 jsonl ＋ 静态层导出的原始字节**，不 import 任何 JS、不复用采集器的任何判断。
      object_scan_driver 的双环推进、object_state_predicate($B394)、abs_delta_vs_four($B35A)
      都由本文件**自带的 6502 子集解释器／环推进模型**复算，与 JS 侧互查。
      零规则落地：本层不命名 R-MOVE-2、不接 Game::tick()、不改 Rust／golden／idiom。

硬校验（任何一条出现反例都不算裁完；出现反例先怀疑量具）：
  K1 遍历与写手闭合：按事件序号走事件流，模型逐条预测下一个事件及其 ($19,$1A,$1B,$1C) 现场。
     环的推进规则＝静态 [Q1] 的反汇编（外环 $19=0..3、内环 $1A=$1A+1..7、十一道闸门的分支落点），
     $1B/$1C 的预测值＝静态 [Q5] 的**链上写手表**（$1C 只有 ph$0ad32→0 与 ph$0ad64→6 两站；
     $1B 在 ph$0ad26/ph$0ad36/ph$0ad56 三站之后，只有 jsr $b210 执行过才可能被改写）。
     ⇒ 只要存在链外第三方写手或中断改写环变量，预测必然失配。失配分「紧邻中断」与「否则」两类。
  K2 闸门判定式独立复算：B1/B6 用 6502 子集跑 $B394 原始字节比四个标志；B7 用 $B35A 原始字节
     比 $29:$2A 与四个标志；B4 比 z==($1A==1)；B5 比 z==($AD93[$19]==$AD93[$1A]) 且类别字节
     逐项等于静态表；B11 比 n==bit7($0043[$19])；B2/B8 比 C==1⇒记录指针 $2B:$2C==0
     （$B3D8 的判定式已由 P5b35/P5b36 取证，此处只引用其结论，不复跑其字节）。
     B9($B14B)／B10($B210) 已由 P5b35／P5b34 裁完，本层**不复算**，只核到达与放行计数。
  K3 计数守恒：R==D、T==D、O==4×D、O2==O、X==O、B1==O2，以及逐级「到达＝上级放行」。
  K4 跨批互校：[A]↔P5b36 IT、[B10]↔P5b36 G／P5b34 GT／P5b33 GT、[P]↔P5b33 CL、
     [B2]/[B8]↔P5b35 PC1/PC2。多重集一律以 **lap** 为硬键（P5b36 [K7] 教训），帧戳只作信息项。
  K5 静态死对预测：V==0 时 (2,3) 到达 B6 必为 0、(0,1) 到达 B5 必为 0；观测域 ⊆ 22 对上三角。
  K6 定义域／漏斗表：每级到达／放行／拦截 ＋ 每个槽对「最远走到哪一级」（供 evidence md 引用）。
  K7 旁路与截断：V==1 计数（三盘全 0 ⇒ 负面证据「旁路本带无样本」）、B11 n==0 截断数、
     每次双环入口到达内环的对数分布（静态上界 22）。
  K8 出口不变式：R 处 $19 恒==4；D 的首块返回处 $1A 恒==1；O2 处 $1A==$19+1；外环 $19 严格 0→1→2→3。
"""
import argparse, bisect, collections, json, re, sys

OUT = []


def L(s=""):
    print(s)


STAGES = ["A", "B4", "B5", "B6", "B7", "B8", "B9", "B10", "P", "B11"]
SIX = ("B1", "B2", "B4", "B5", "B6", "B7", "B8", "B9", "B10", "B11")
BR = {0x10, 0x30, 0x50, 0x70, 0x90, 0xb0, 0xd0, 0xf0}
REAL = {"T", "D", "O", "O2", "B1", "B2", "A", "B4", "B5", "B6", "B7", "B8", "B9", "B10", "P",
        "B11", "X", "R"}          # 真实事件名；T_or_O 一类「伪态」只用于排序，不参与计数
B9 = "std"                        # 操作码口径：由 --b9 设置（std＝本机核＝标准 NMOS，$B9=abs,Y）
DUAL = False                      # --b9-divergence 时打开：同一例程两种口径各跑一遍，只数分歧
DATA_MAX = 0x400          # 三条例程的数据足迹上界（最大 $03f5+$7）
ENTRY_LO, ENTRY_HI = 0x0ad20, 0x0ad2b   # 双环入口块 lda#$00…jsr $b394；NMI 落这里会挪动 [D]/[O]/[O2] 的盖章顺序


class Cpu6502:
    """6502 子集：只实现三条闸门例程用到的操作码；遇到未实现操作码或未知读**立刻报错**。"""

    def __init__(self, base, code, seed, name, b9=None):
        self.name = name; self.base = base; self.code = code; self.M = {}
        self.b9 = B9 if b9 is None else b9      # 操作码口径开关：std＝$B9=abs,Y（本机核/标准）；alt＝$B9=abs,X
        self._seed(seed, name)

    def _b9idx(self):
        return self.y if self.b9 == "std" else self.x

    def _seed(self, seed, name):
        self.seeded = set()
        for a, v in seed.items():
            if a in self.M and self.M[a] != v:
                raise SystemExit("✗ 种子地址冲突 %s ph$%04x" % (name, a))
            self.M[a] = v & 0xff; self.seeded.add(a)
        self.a = self.x = self.y = 0
        self.c = self.z = self.n = self.v = 0
        self.pc = 0; self.unknown = set(); self.written = set(); self.steps = 0

    def _zn(self, val):
        val &= 0xff
        self.n = 1 if val & 0x80 else 0
        self.z = 1 if val == 0 else 0
        return val

    def _rd(self, addr):
        if addr < 0 or addr >= DATA_MAX:
            self.unknown.add(addr); return 0
        if addr in self.M:
            if addr not in self.seeded and addr not in self.written:
                self.unknown.add(addr)
            return self.M[addr]
        self.unknown.add(addr); return 0

    def _wr(self, addr, val):
        if addr < 0 or addr >= DATA_MAX:
            raise SystemExit("✗ %s 写落点越界 $%04x" % (self.name, addr))
        self.M[addr] = val & 0xff; self.written.add(addr)

    def _imm(self):
        v = self.code[self.pc]; self.pc += 1; return v

    def _zp(self):
        return self._imm()

    def _absx(self, idx):
        lo = self.code[self.pc]; hi = self.code[self.pc + 1]
        self.pc += 2
        return ((lo | (hi << 8)) + idx) & 0xffff

    def _cmp(self, l, r):
        res = (l - r) & 0xff
        self.c = 1 if l >= r else 0
        self.n = 1 if res & 0x80 else 0
        self.z = 1 if res == 0 else 0

    def _adc(self, m):
        t = self.a + m + self.c
        self.v = 1 if ((self.a ^ t) & (m ^ t)) & 0x80 else 0
        self.c = 1 if t > 0xff else 0
        self.a = self._zn(t)

    def _sbc(self, m):
        self._adc((~m) & 0xff)

    def _cond(self, op):
        return {0x10: self.n == 0, 0x30: self.n == 1, 0x50: self.v == 0, 0x70: self.v == 1,
                0x90: self.c == 0, 0xb0: self.c == 1, 0xd0: self.z == 0, 0xf0: self.z == 1}[op]

    def run(self, limit=4000):
        cd = self.code
        while True:
            self.steps += 1
            if self.steps > limit:
                raise SystemExit("✗ %s 复算步数超限（疑成环）" % self.name)
            op = cd[self.pc]; self.pc += 1
            if op == 0x60:                                   # rts
                return
            elif op == 0xa9: self.a = self._zn(self._imm())
            elif op == 0xa5: self.a = self._zn(self._rd(self._zp()))
            elif op == 0xb9: self.a = self._zn(self._rd(self._absx(self._b9idx())))
            elif op == 0xbd: self.a = self._zn(self._rd(self._absx(self.x)))
            elif op == 0xdd: self._cmp(self.a, self._rd(self._absx(self.x)))
            elif op == 0xa6: self.x = self._zn(self._rd(self._zp()))
            elif op == 0xa4: self.y = self._zn(self._rd(self._zp()))
            elif op == 0x85: self._wr(self._zp(), self.a)
            elif op == 0x86: self._wr(self._zp(), self.x)
            elif op == 0x29: self.a = self._zn(self.a & self._imm())
            elif op == 0x05: self.a = self._zn(self.a | self._rd(self._zp()))
            elif op == 0x45: self.a = self._zn(self.a ^ self._rd(self._zp()))
            elif op == 0x0a:
                self.c = (self.a >> 7) & 1; self.a = self._zn((self.a << 1) & 0xff)
            elif op == 0xc9: self._cmp(self.a, self._imm())
            elif op == 0xc5: self._cmp(self.a, self._rd(self._zp()))
            elif op == 0xe0: self._cmp(self.x, self._imm())
            elif op == 0x69: self._adc(self._imm())
            elif op == 0x3a: self.a = self._zn((self.a - 1) & 0xff)
            elif op == 0xca: self.x = self._zn((self.x - 1) & 0xff)
            elif op == 0x88: self.y = self._zn((self.y - 1) & 0xff)
            elif op == 0xfd: self._sbc(self._rd(self._absx(self.x)))
            elif op == 0x18: self.c = 0
            elif op == 0x38: self.c = 1
            elif op in BR:
                off = self._imm()
                if off > 127: off -= 256
                if self._cond(op): self.pc = (self.pc + off) & 0xffff
            else:
                raise SystemExit("✗ %s 未实现操作码 $%02x @ph$%05x" % (self.name, op, self.base + self.pc - 1))

    def flags(self):
        return (self.c, self.z, self.n, self.v)


def run_gate(base, code, seed, name, b9=None):
    cpu = Cpu6502(base, code, seed, name, b9)
    cpu.run()
    return cpu.flags(), sorted(cpu.unknown), cpu.M


def run_gate_dual(base, code, seed, name, k2, tag):
    """修 bug⑤ 的取证口径：默认按本机核（std）判定，同时把**另一种 $B9 口径**跑一遍，
    只统计两种口径的分歧数（不改判定），使「ROM 字节按哪套表编」这条结论可量化。"""
    fl, unk, M = run_gate(base, code, seed, name, B9)
    if DUAL:
        fl2, _, M2 = run_gate(base, code, seed, name, "alt" if B9 == "std" else "std")
        if fl2 != fl or M2 != M: k2["b9 双口径分歧"] += 1
        k2["b9 双口径运行"] += 1
    return fl, unk, M


def dual_diff(base, code, seed, name):
    """两种 $B9 口径各自跑一遍，返回（标志差、差值差）供总报告。"""
    f1, _, m1 = run_gate(base, code, seed, name, "std")
    f2, _, m2 = run_gate(base, code, seed, name, "alt")
    return f1 != f2 or m1 != m2


def load_static(path):
    """从静态层导出里取三段子程的 RAWHEX ＋ 类别表 $AD93（都在同一个 PRG 窗内）。"""
    raws = {}; cat = None
    for line in open(path, encoding="utf-8"):
        s = line.strip()
        m = re.match(r"^(\w+)\s+@ph\$([0-9a-f]{5})\s*=\s*([0-9a-f]+)$", s)
        if m:
            hx = m.group(3)
            if len(hx) % 2:
                raise SystemExit("✗ RAWHEX 长度为奇数＝%d（%s）" % (len(hx), m.group(1)))
            raws[m.group(1)] = (int(m.group(2), 16), [int(hx[i:i + 2], 16) for i in range(0, len(hx), 2)])
        m2 = re.search(r"\$AD93\[0\.\.7\][=＝]([0-9 ]+)", s)
        if m2 and cat is None:
            cat = [int(x) for x in m2.group(1).split()]
    if len(raws) < 2 or cat is None or len(cat) != 8:
        raise SystemExit("✗ 静态层解析失败：raws=%s cat=%s" % (list(raws), cat))
    return raws, cat


def tapekey(path):
    n = path.split("/")[-1].lower()
    for k in ("advl4", "adv", "p12", "2p"):
        if k in n: return "advl4" if k.startswith("adv") else k
    return n


def pick(cands, jf):
    want = tapekey(jf)
    for c in cands:
        if tapekey(c) == want: return c
    raise SystemExit("✗ 互校文件缺少盘 %s（候选=%s）" % (want, cands))


# ────────────────── 闸门判定式独立复算（K2） ──────────────────
def side_flags(fl, e):
    """量具口径：闸门钩只带**被该分支使用的那个标志**（B6/B7/B8/B10 只有 C，B11 只有 N，
    B4/B5 只有 Z），B1/B2 才有全套。所以旁标志只对存在的位比对。"""
    obs = (e.get("c"), e.get("z"), e.get("n"), e.get("v"))
    return ["ZNVI"[i] for i in range(1, 4) if obs[i] is not None and fl[i] != obs[i]]
def check2(t, e, o, a, k2, bad, owner_p=None):
    """用 6502 子集跑原始字节复算判定式；bad() 负责把反例按「紧邻中断」分类。"""
    if t in ("B1", "B6"):
        p = owner_p if t == "B1" else e["p"]
        slot = o if t == "B1" else e["b"]
        if p is None or slot is None:
            k2["缺输入"] += 1; return
        base, code = k2["raws"]["object_state_predicate"]
        seed = {0x1b: slot, 0x3c + slot: p[0], 0x3f5 + slot: p[1], 0x43 + slot: p[2],
                0x4a + slot: p[3], 0xc7 + slot: p[4], 0xbf + slot: p[5]}
        fl, unk, _ = run_gate_dual(base, code, seed, "b394", k2, "b394")
        k2["b394 运行"] += 1
        if unk: k2["b394 未知读"] += 1; bad("K2 $B394 出现未登记的输入读", e, "slot=%d %s" % (slot, unk))
        side = side_flags(fl, e)
        if fl[0] != e["c"]:
            k2["b394 C 失配"] += 1; bad("K2 $B394 C 复算失配（复算 %d 观测 %d）" % (fl[0], e["c"]), e,
                                     "slot=%d p=%s" % (slot, p))
        elif side:
            k2["b394 旁标志失配"] += 1; bad("K2 $B394 非判定标志失配", e, "复算=%s 失配位=%s" % (str(fl), side))
        return
    if t == "B7":
        if o is None or a is None: k2["缺输入"] += 1; return
        base, code = k2["raws"]["abs_delta_vs_four"]
        seed = {0x19: o, 0x1a: a, 0x92 + o: e["y1"][0], 0x9b + o: e["y1"][1],
                0x92 + a: e["y2"][0], 0x9b + a: e["y2"][1]}
        fl, unk, M = run_gate_dual(base, code, seed, "b35a", k2, "b35a")
        k2["b35a 运行"] += 1
        if unk: k2["b35a 未知读"] += 1; bad("K2 $B35A 出现未登记的输入读", e, str(unk))
        if (M.get(0x29), M.get(0x2a)) != (e["d29"], e["d2a"]):
            k2["b35a 差值失配"] += 1; bad("K2 $B35A $29:$2A 复算失配", e,
                                     "复算=%02x:%02x 观测=%02x:%02x" % (M.get(0x29, -1), M.get(0x2a, -1), e["d29"], e["d2a"]))
        side = side_flags(fl, e)
        if fl[0] != e["c"]:
            k2["b35a C 失配"] += 1; bad("K2 $B35A C 复算失配（复算 %d 观测 %d）" % (fl[0], e["c"]), e)
        elif side:
            k2["b35a 旁标志失配"] += 1; bad("K2 $B35A 非判定标志失配", e, "复算=%s 失配位=%s" % (str(fl), side))
        return
    if t == "B4":
        if e["z"] != (1 if e["a"] == 1 else 0):
            k2["b4 失配"] += 1; bad("K2 B4 z!=($1A==1)", e, "a=%d z=%d" % (e["a"], e["z"]))
        return
    if t == "B5":
        if e["z"] != (1 if e["k1"] == e["k2"] else 0):
            k2["b5 失配"] += 1; bad("K2 B5 z!=($AD93[$19]==$AD93[$1A])", e, "k=%s z=%d" % ([e["k1"], e["k2"]], e["z"]))
        if o is not None and (e["k1"], e["k2"]) != (k2["cat"][o], k2["cat"][a]):
            k2["b5 类别字节失配"] += 1
            bad("K2 B5 类别字节不等于静态表", e, "观测=%s 静态=%s" % ([e["k1"], e["k2"]], [k2["cat"][o], k2["cat"][a]]))
        return
    if t in ("B2", "B8"):
        zero = (e["p2b"] == 0 and e["p2c"] == 0)
        k2["ptr 计数"] += 0
        k2["ptr %s %s指针零/C=%d" % (t, "非" if not zero else "", e["c"])] += 1
        if e["c"] == 1 and not zero:
            k2["b2b8 失配"] += 1; bad("K2 %s C=1 但记录指针 $2B:$2C≠0" % t, e, "ptr=%02x:%02x" % (e["p2b"], e["p2c"]))
        if t == "B8" and e["b"] != a:
            k2["b8_b失配"] += 1; bad("K2 B8 $1B!=$1A", e, "b=%d a=%d" % (e["b"], a))
        return
    if t == "B11":
        if e["n"] != ((e["h43"] >> 7) & 1):
            k2["b11 失配"] += 1; bad("K2 B11 n!=bit7($0043[$19])", e, "h43=%02x n=%d" % (e["h43"], e["n"]))
        return


# ───────────────────────── 环推进模型（K1/K3/K6/K7/K8） ─────────────────────────
def walk(chain, ints, k2, viol, tot, spanints=()):
    """按事件序号走事件流，逐条预测下一事件及其环变量现场（$19/$1A/$1B/$1C）。"""
    def int_between(s0, s1):
        i = bisect.bisect_right(ints, s0)
        return i < len(ints) and ints[i] < s1

    def bad(kind, e, extra=""):
        key = kind + ("｜紧邻中断" if int_between(e.get("_prev", -1), e["s"]) else "｜无中断")
        viol[key] += 1; tot[key] += 1
        samp = viol.setdefault("@sample", [])
        if sum(1 for k in samp if k.startswith(kind)) < 3:
            samp.append("%s s=%d f=%s %s %s" % (kind, e["s"], e.get("f"), extra,
                        {k: v for k, v in e.items() if k in ("o", "a", "b", "c1", "c", "z", "n", "v")}))

    def span_int_between(s0, s1):
        i = bisect.bisect_right(spanints, s0)
        return i < len(spanints) and spanints[i] <= s1

    st = dict(need=None, pf={}, o=None, a=None, b_pred=None, c1=None, d_seen=False, pairs=0,
              triple=None, tripseq="", trip_handling=False, trip_edge=False, t_s=None,
              sawB5=False, sawB10=False, open_pair=None, stage=-1, cold=0, p_owner=None, o2=None)
    funnel = collections.defaultdict(lambda: [0, 0])
    pred_arr = collections.Counter()
    pair_stage = collections.Counter(); pair_reach = collections.Counter()
    pair_block = collections.Counter(); seqs = collections.defaultdict(list)
    info = collections.Counter(); runs = []

    def close_pair():
        if st["open_pair"] is not None:
            pair_stage[(st["open_pair"][0], st["open_pair"][1], STAGES[st["stage"]])] += 1
            st["open_pair"] = None

    def open_triple(edge=False):
        # 修 bug⑧：轮首三戳 [D]/[O]/[O2] 的**流水位置不是机器事实**——[D] 由 ph$0ad20 的入口钩在
        # orig() 返回后才 logs.push，而 [O]/[O2] 在 orig() 执行途中就 push；入口块内落中断时
        # orig() 提前返回，[D] 就抢在 [O]/[O2] 前（或夹在两者之间）。故本层把三戳当成
        # 「一次入口发出的三条到达」的**集合**：缺一条＝反例、重一条＝反例，但先后次序不设防。
        st["triple"] = {"D": 0, "O": 0, "O2": 0}; st["tripseq"] = ""; st["trip_edge"] = edge
        st["need"] = "TRIPLE"; st["pf"] = {}
        for k in ("D", "O", "O2"): pred_arr[k] += 1     # 期待三到达各一次，保持 K3 计数口径

    def setneed(t, **pf):
        st["need"] = t; st["pf"] = pf
        if t in REAL: pred_arr[t] += 1   # 修 bug④：伪态（T_or_O）不是「到达某闸」，不进预测计数

    def gate(t, e, passed, nxt):
        if passed:
            funnel[t][1] += 1; nxt()
        else:
            pair_block[(st["o"], st["a"], t)] += 1
            na = st["a"] + 1
            nb = st["a"] if st["sawB5"] else st["b_pred"]
            if st["sawB10"]: nb = None
            st["b_pred"] = nb
            if nb is None: info["$1B 不可预测的对"] += 1
            if na <= 7: setneed("A", o=st["o"], a=na, b=nb, c1=st["c1"])
            else: setneed("X", o=st["o"], a=8, b=nb, c1=st["c1"])

    def handle(e):
        t = e["t"]
        if t == "T":
            st.update(o=None, a=None, b_pred=None, c1=None, d_seen=False, pairs=0, p_owner=None)
            close_pair(); runs.append({"pairs": 0}); funnel["T"][0] += 1
            st["t_s"] = e["s"]; open_triple(); return
        if t == "D":
            st["d_seen"] = True; st["c1"] = e["v1c"]
            funnel["D"][0] += 1
            # [D] 由 idiom 入口址钩子盖章；NMI 落在入口块内时这一戳会被挪到 [O]/[O2] 之前，
            # 其 b1a 快照也随之早于 ph$0ad29（stx $1a），此时 $1A 还不是 $19+1。
            # b19/b1a 是「orig() 返回时」的环值，只有**未被中断打断**时才是 ph$0ad29 之后的状态；
            # 挪位（入口块内落中断）时它落在环体中段，快照值不是环常数 ⇒ 只记录分布，不断言。
            if not e.get("_canon"):
                info["[D] 非规范落位（b1a 分布）b1a=%d/$19=%d" % (e["b1a"], e["b19"])] += 1
            else:
                if e["b1a"] != 1: bad("K8 D 规范落位处 $1A!=1", e, "b1a=%d" % e["b1a"])
                if e["b19"] != 0: bad("K8 D 规范落位处 $19!=0", e, "b19=%d" % e["b19"])
                info["[D] 规范落位（O2 之后）"] += 1
            if not st["trip_handling"]: setneed("B1")
            return
        if t == "O":
            st["o"] = e["o"]; st["b_pred"] = e["o"]
            funnel["O"][0] += 1
            if not st["trip_handling"]: setneed("O2", o=e["o"], a=e["o"] + 1, b=e["o"])
            return
        if t == "O2":
            st["p_owner"] = e["p"]
            seqs["O2"].append((e["lap"], e["o"], e["a"], e["b"], e["f"]))
            st["o2"] = e["o"]
            funnel["O2"][0] += 1
            # 修 bug③：[D] 由 idiom 入口钩子在**首个块边界**返回时盖章，故每轮只有 o==0 才有 D；
            # o!=0 的轮次下一个事件本就是 B1。以前一律期待「D 或 B1」，把正常的 B1 也算成缺证人。
            if not st["trip_handling"]: setneed("B1")
            return
        if t == "B1":
            funnel["B1"][0] += 1
            check2("B1", e, st["o"], None, k2, bad, owner_p=st["p_owner"])
            if e["c"] == 0:
                funnel["B1"][1] += 1
                # 修 bug⑥：B1 放行后落 ph$0ad30（$1C←0、$1B←$19）再 jsr $b3d8，
                # 即下一站是外环记录指针门 B2，通过后才进内环首对（静态 ph$0ad2e→0ad3b→0ad3d）。
                st.update(c1=0, b_pred=st["o"])
                setneed("B2", o=st["o"], a=st["o"] + 1, b=st["o"], c1=0)
            else:
                pair_block[(st["o"], st["o"] + 1, "B1")] += 1
                setneed("X", o=st["o"], a=st["o"] + 1, b=st["o"], c1=st["c1"])
            return
        if t == "B2":
            funnel["B2"][0] += 1
            check2("B2", e, st["o"], st["o"] + 1, k2, bad)
            if e["c"] == 0:
                funnel["B2"][1] += 1; st.update(c1=0, b_pred=st["o"])
                setneed("A", o=st["o"], a=st["o"] + 1, b=st["o"], c1=0)
            else:
                pair_block[(st["o"], st["o"] + 1, "B2")] += 1
                setneed("X", o=st["o"], a=st["o"] + 1, b=st["o"], c1=st["c1"])
            return
        if t == "A":
            funnel["A"][0] += 1
            close_pair()      # 修 bug②：上一对可能是在内环中途被拦（不是走到 X/T/R），先按最远到达层收尾
            st["a"] = e["a"]; st["open_pair"] = (st["o"], e["a"]); st["stage"] = 0
            st["pairs"] += 1; st["sawB5"] = False; st["sawB10"] = False
            pair_reach[(st["o"], e["a"], "A")] += 1
            seqs["A"].append((e["lap"], st["o"], e["a"], e["c1"], e["f"]))
            if e["v"] == 1: info["V=1（旁路 B4/B5）"] += 1; setneed("B5")
            else: setneed("B4")
            return
        if t == "B4":
            funnel["B4"][0] += 1; st["stage"] = 1
            pair_reach[(st["o"], st["a"], "B4")] += 1
            check2("B4", e, st["o"], st["a"], k2, bad)
            gate("B4", e, e["z"] == 0, lambda: setneed("B5")); return
        if t == "B5":
            funnel["B5"][0] += 1; st["stage"] = 2
            pair_reach[(st["o"], st["a"], "B5")] += 1
            check2("B5", e, st["o"], st["a"], k2, bad)
            if e["z"] == 0: st["sawB5"] = True
            gate("B5", e, e["z"] == 0, lambda: setneed("B6", b=st["a"])); return
        if t == "B6":
            funnel["B6"][0] += 1; st["stage"] = 3
            pair_reach[(st["o"], st["a"], "B6")] += 1
            check2("B6", e, st["o"], st["a"], k2, bad)
            gate("B6", e, e["c"] == 0, lambda: setneed("B7")); return
        if t == "B7":
            funnel["B7"][0] += 1; st["stage"] = 4
            pair_reach[(st["o"], st["a"], "B7")] += 1
            check2("B7", e, st["o"], st["a"], k2, bad)
            if e["c"] == 0: st["c1"] = 6
            gate("B7", e, e["c"] == 0, lambda: setneed("B8", b=st["a"], c1=6)); return
        if t == "B8":
            funnel["B8"][0] += 1; st["stage"] = 5
            pair_reach[(st["o"], st["a"], "B8")] += 1
            check2("B8", e, st["o"], st["a"], k2, bad)
            seqs["B8"].append((e["lap"], st["o"], st["a"], e["b"], e["c1"], e["f"]))
            gate("B8", e, e["c"] == 0, lambda: setneed("B9")); return
        if t == "B9":
            funnel["B9"][0] += 1; st["stage"] = 6
            pair_reach[(st["o"], st["a"], "B9")] += 1
            gate("B9", e, e["c"] == 0, lambda: setneed("B10")); return
        if t == "B10":
            funnel["B10"][0] += 1; st["stage"] = 7
            pair_reach[(st["o"], st["a"], "B10")] += 1
            st["sawB10"] = True
            seqs["B10"].append((e["lap"], st["o"], st["a"], e["f"]))
            gate("B10", e, e["c"] == 0, lambda: setneed("P")); return
        if t == "P":
            funnel["P"][0] += 1; st["stage"] = 8
            pair_reach[(st["o"], st["a"], "P")] += 1
            seqs["P"].append((e["lap"], e["o"], e["a"], e["f"], e["v04"], e["v05"], e["h43"]))
            setneed("B11"); return
        if t == "B11":
            funnel["B11"][0] += 1; st["stage"] = 9
            pair_reach[(st["o"], st["a"], "B11")] += 1
            check2("B11", e, st["o"], st["a"], k2, bad)
            # 修 bug⑦：能走到 B11 必然已经过 ph$0ad73 jsr $b210（唯一入口，其内含 12 站写 $1B），
            # 所以 B11 之后无论续环还是出环，$1B 都不再由本层预测；下一对过 B5 时 ph$0ad56 会重装。
            nb = None
            info["$1B 不可预测的对"] += 1
            if e["n"] == 1:
                funnel["B11"][1] += 1
                # 修 bug①：原来此处又调了一次 gate("B11",True)，把放行数加了两遍；
                # 且 n==1（续内环）这一支从不进 pair_block，使「每对恰好收尾一次」恒少计。
                pair_block[(st["o"], st["a"], "B11keep")] += 1
                na = st["a"] + 1
                st["b_pred"] = nb
                if na <= 7: setneed("A", o=st["o"], a=na, b=nb, c1=st["c1"])
                else: setneed("X", o=st["o"], a=8, b=nb, c1=st["c1"])
            else:
                pair_block[(st["o"], st["a"], "B11")] += 1
                st["b_pred"] = nb
                setneed("X", o=st["o"], a=st["a"], b=nb, c1=st["c1"])
            return
        if t == "X":
            funnel["X"][0] += 1; close_pair()
            if runs: runs[-1]["pairs"] = st["pairs"]
            if e["o"] + 1 <= 3: setneed("O", o=e["o"] + 1)
            else: setneed("R", o=4)
            return
        if t == "R":
            funnel["R"][0] += 1; close_pair()
            if runs and runs[-1]["pairs"] != st["pairs"]: runs[-1]["pairs"] = st["pairs"]
            setneed("T_or_O"); return

    FIELD = ("o", "a", "b", "c1")
    for i, e in enumerate(chain):
        e["_prev"] = chain[i - 1]["s"] if i else -1
        e["_next"] = chain[i + 1]["s"] if i + 1 < len(chain) else 1 << 60
        t = e["t"]; need = st["need"]
        if need is None:
            st["cold"] += 1
            if t == "T": handle(e)
            elif t in ("D", "O", "O2"):     # 窗口边缘：三元组可能已被截断，缺人不算反例
                st["cold"] += 0; open_triple(edge=True)
                st["triple"][t] = 1; st["tripseq"] = t
                st["trip_handling"] = True; handle(e); st["trip_handling"] = False
                if all(st["triple"].values()): setneed("B1", o=st["o"], a=(st["o"] or 0) + 1)
                else: st["need"] = "TRIPLE"; st["pf"] = {}
            else: bad("K1 起点无法定位（首事件不是 T/D/O/O2）", e, "t=%s" % t)
            continue
        if need == "TRIPLE":
            if t in ("D", "O", "O2"):
                if st["triple"][t]:
                    bad("K1 轮首三元组重复证人 %s" % t, e); handle(e); continue
                if t == "D" and st["triple"]["O"] and st["triple"]["O2"]: e["_canon"] = True
                st["triple"][t] = 1
                st["tripseq"] = (st["tripseq"] + " " + t) if st["tripseq"] else t
                st["trip_handling"] = True; handle(e); st["trip_handling"] = False
                if all(st["triple"].values()):
                    seq = st["tripseq"]; info["轮首三元组次序＝" + seq] += 1
                    if seq != "O O2 D":
                        if span_int_between(st["t_s"] if st["t_s"] is not None else -1, e["s"]):
                            info["轮首三元组挪位（有入口块内 NMI 为证）"] += 1
                        else:
                            info["轮首三元组挪位（无入口块内 NMI 为证，量具待查）"] += 1
                    setneed("B1", o=st["o"], a=(st["o"] or 0) + 1)
                else:
                    st["need"] = "TRIPLE"; st["pf"] = {}
                continue
            miss = [k for k in ("D", "O", "O2") if not st["triple"][k]]
            if miss and not st["trip_edge"]:
                bad("K1 轮首三元组缺证人（缺 %s）" % ",".join(miss), e)
            elif miss:
                info["窗口边缘：轮首三元组不完整（缺 %s）" % ",".join(miss)] += 1
            handle(e); continue
        if need == "T_or_O":
            if t in ("T", "O"):
                if t == "O": info["R 后直接进 O（无 T 证人）"] += 1
                pred_arr[t] += 1     # 伪态落地后补记真实到达，保持「预测到达↔观测到达」同口径
                handle(e); continue
            bad("K1 顺序失配 T_or_O→%s" % t, e); handle(e); continue
        if t != need:
            bad("K1 顺序失配 %s→%s" % (need, t), e); handle(e); continue
        pf = st["pf"]
        for k in FIELD:
            if pf.get(k) is not None and e.get(k) is not None and e[k] != pf[k]:
                bad("K1 现场失配 %s.%s（预测 %s 实 %s）" % (t, k, pf[k], e[k]), e)
        handle(e)
    close_pair()
    return dict(funnel=funnel, pred_arr=pred_arr, pair_stage=pair_stage, pair_reach=pair_reach,
                pair_block=pair_block, seqs=seqs, info=info, runs=runs, cold=st["cold"],
                need_final=st["need"])


def lapwin(mine, theirs):
    """两侧观测窗不同（P5b33 只截了中段）时，取**双方都完整覆盖**的 lap 区间再比。
    两端各让一个 lap：窗口边界那一轮可能被截断，不能参与集合恒等。"""
    a = [e["lap"] for e in mine if e.get("lap", -1) >= 0]
    b = [e["lap"] for e in theirs if e.get("lap", -1) >= 0]
    if not a or not b: return 0, -1, mine, theirs
    lo = max(min(a), min(b)) + 1; hi = min(max(a), max(b)) - 1
    cut = lambda xs: [e for e in xs if lo <= e.get("lap", -9) <= hi]
    return lo, hi, cut(mine), cut(theirs)


def xcheck(tag, mine, theirs, kmine, ktheirs, TOT, extra=""):
    """通用互校：条数 → 按调用序号对齐的序列 → 逐 lap 多重集（硬）→ 逐帧多重集（信息项）。"""
    L("  %s 本批 %d ↔ 对方 %d %s" % (tag, len(mine), len(theirs), extra))
    TOT["K4count"] += 0 if len(mine) == len(theirs) else 1
    km = [kmine(e) for e in mine]; kt = [ktheirs(e) for e in theirs]
    dif = [i for i, (a, b) in enumerate(zip(km, kt)) if a != b]
    if len(km) != len(kt):
        L("    ✗ 条数不等，序号对齐只比前 %d 条（差异 %d 处）" % (min(len(km), len(kt)), len(dif)))
    else:
        L("    按事件序号对齐的 (lap,$19,$1A) 序列＝%s" % ("逐条相同" if not dif else
          "有 %d 处不同，首个＝序 %d：%s vs %s" % (len(dif), dif[0], dif[0] and km[dif[0]], kt[dif[0]])))
    TOT["K4seq"] += len(dif)
    mm = collections.Counter(tuple(kmine(e)[:3]) for e in mine)
    tt = collections.Counter(tuple(ktheirs(e)[:3]) for e in theirs)
    miss = sum((mm - tt).values()) + sum((tt - mm).values())
    L("    逐 lap(lap,$19,$1A) 多重集双向缺失＝%d / %d（硬）" % (sum((mm - tt).values()), sum((tt - mm).values())))
    TOT["K4lap"] += miss
    return mm, tt


def analyse(jf, args, raws, CAT, TOT):
    evs = [json.loads(x) for x in open(jf, encoding="utf-8") if x.strip()]
    evs.sort(key=lambda e: e["s"])
    ints = sorted(e["s"] for e in evs if e["t"] == "INT")
    # 落在双环入口块内的中断（pc 由钩子直接给物理址）：这是 [D] 戳相对 [O]/[O2] 挪位的唯一机器级解释
    spanints = sorted(e["s"] for e in evs if e["t"] == "INT" and "ph$" in str(e.get("pc", ""))
                      and ENTRY_LO <= int(str(e["pc"]).split("$")[1], 16) <= ENTRY_HI)
    chain = [e for e in evs if e["t"] != "INT"]
    byT = collections.defaultdict(list)
    for e in chain: byT[e["t"]].append(e)
    viol = collections.Counter()
    k2 = collections.Counter(); k2["raws"] = raws; k2["cat"] = CAT
    W = walk(chain, ints, k2, viol, TOT, spanints)
    F = W["funnel"]; PA = W["pred_arr"]
    n = {t: len(byT[t]) for t in ("T", "D", "O", "O2", "B1", "B2", "A", "B4", "B5", "B6", "B7",
                                  "B8", "B9", "B10", "P", "B11", "X", "R")}
    L("# ════ 盘 %s（事件 %d，中断 %d）" % (jf.split("/")[-1], len(evs), len(ints)))
    L("")
    # ── K1 遍历与写手闭合 ──
    hard = {k: v for k, v in viol.items() if not k.startswith("@sample") and k.endswith("｜无中断")}
    wit = {k: v for k, v in viol.items() if not k.startswith("@sample") and k.endswith("｜紧邻中断")}
    L("## [K1] 遍历与写手闭合（模型逐条预测下一事件及 $19/$1A/$1B/$1C 现场）")
    L("  预测失配＝%d（无中断见证）／%d（紧邻中断）｜起点无法定位＝%d｜末尾悬挂期待＝%s"
      % (sum(hard.values()), sum(wit.values()), W["cold"], W["need_final"]))
    if hard or wit:
        L("    分类＝%s" % json.dumps({k: v for k, v in list(hard.items()) + list(wit.items())}, ensure_ascii=False))
        for s in viol.get("@sample", [])[:8]: L("    样例 " + s)
    trip = {k[len("轮首三元组次序＝"):]: v for k, v in W["info"].items() if k.startswith("轮首三元组次序＝")}
    L("  轮首三戳次序分布（[D] 在 orig() 返回后才入日志 ⇒ 次序是量具属性，集合才是机器事实）＝%s"
      % json.dumps(trip, ensure_ascii=False))
    L("  其中非规范次序＝%d（有入口块内 NMI 为证 %d／无 NMI 为证待查 %d）｜规范落位 %d 次断言 b19==0∧b1a==1"
      % (sum(v for k, v in trip.items() if k != "O O2 D"),
         W["info"]["轮首三元组挪位（有入口块内 NMI 为证）"],
         W["info"]["轮首三元组挪位（无入口块内 NMI 为证，量具待查）"],
         W["info"]["[D] 规范落位（O2 之后）"]))
    b1a = {k.split("b1a=")[1]: v for k, v in W["info"].items() if k.startswith("[D] 非规范落位")}
    if b1a: L("  非规范 [D] 戳的 (b1a,$19) 分布＝%s" % json.dumps(b1a, ensure_ascii=False))
    TOT["K1"] += sum(hard.values()); TOT["K1int"] += sum(wit.values())
    # ── K2 判定式复算 ──
    L("## [K2] 闸门判定式独立复算（6502 子集跑 $B394/$B35A 原始字节 ＋ 环上比较指令）")
    L("  $B394 运行＝%d 反例＝C失配 %d／旁标志 %d／未知读 %d" %
      (k2["b394 运行"], k2["b394 C 失配"], k2["b394 旁标志失配"], k2["b394 未知读"]))
    L("  $B35A 运行＝%d 反例＝C失配 %d／差值失配 %d／旁标志 %d／未知读 %d" %
      (k2["b35a 运行"], k2["b35a C 失配"], k2["b35a 差值失配"], k2["b35a 旁标志失配"], k2["b35a 未知读"]))
    L("  环上比较＝B4 反例 %d／B5 反例 %d（类别字节失配 %d）／B11 反例 %d／B8 $1B 反例 %d" %
      (k2["b4 失配"], k2["b5 失配"], k2["b5 类别字节失配"], k2["b11 失配"], k2["b8_b失配"]))
    ptr = {k: v for k, v in k2.items() if k.startswith("ptr ")}
    L("  记录指针门（$B3D8 的 C 语义引用 P5b35/P5b36，本层只核 C=1⇒指针为零）＝%s ｜ 反例＝%d"
      % (json.dumps(ptr, ensure_ascii=False), k2["b2b8 失配"]))
    L("  操作码口径＝$B9＝abs,%s（--b9 %s；本机核 SPEC 表与标准 NMOS 图同一口径）｜双口径对跑＝%d，"
      "其中结果不同＝%d（%s）" %
      ("Y" if B9 == "std" else "X", B9, k2["b9 双口径运行"], k2["b9 双口径分歧"],
       "两种口径对本盘闸门结果无可观测差异，须由静态字节判定" if k2["b9 双口径分歧"] == 0 and k2["b9 双口径运行"]
       else ("存在可观测差异 ⇒ 机器行为可区分两种口径" if k2["b9 双口径分歧"] else "未开双口径对跑")))
    L("  B9($B14B)／B10($B210) 判定式已由 P5b35／P5b34 裁完，本层不复算，只核计数（见 [K3]/[K4]）")
    TOT["K2"] += (k2["b394 C 失配"] + k2["b394 旁标志失配"] + k2["b394 未知读"] + k2["b35a C 失配"] +
                  k2["b35a 差值失配"] + k2["b35a 旁标志失配"] + k2["b35a 未知读"] + k2["b4 失配"] +
                  k2["b5 失配"] + k2["b5 类别字节失配"] + k2["b11 失配"] + k2["b8_b失配"] + k2["b2b8 失配"])
    TOT["K2run"] += k2["b394 运行"] + k2["b35a 运行"]
    # ── K3 计数守恒 ──
    L("## [K3] 计数守恒（模型预测到达数 ↔ 观测到达数；放行数 ↔ 下级到达数）")
    ids = [("R==D", n["R"], n["D"]), ("T==D", n["T"], n["D"]), ("O==4×D", n["O"], 4 * n["D"]),
           ("O2==O", n["O2"], n["O"]), ("X==O", n["X"], n["O"]), ("B1==O2", n["B1"], n["O2"]),
           ("B11==P", n["B11"], n["P"])]
    bad = 0
    for name, a, b in ids:
        ok = a == b; bad += 0 if ok else 1
        L("  %s：%-8s %s" % ("✓" if ok else "✗", name, "%d == %d" % (a, b) if ok else "%d ≠ %d" % (a, b)))
    chainids = [("B2到达", n["B2"], F["B1"][1]), ("B4到达", n["B4"], n["A"] - W["info"]["V=1（旁路 B4/B5）"]),
                ("B5到达", n["B5"], F["B4"][1] + W["info"]["V=1（旁路 B4/B5）"]),
                ("B6到达", n["B6"], F["B5"][1]), ("B7到达", n["B7"], F["B6"][1]),
                ("B8到达", n["B8"], F["B7"][1]), ("B9到达", n["B9"], F["B8"][1]),
                ("B10到达", n["B10"], F["B9"][1]), ("P到达", n["P"], F["B10"][1])]
    for name, a, b in chainids:
        ok = a == b; bad += 0 if ok else 1
        L("  %s：%-8s %s" % ("✓" if ok else "✗", name, "%d == %d" % (a, b) if ok else "%d ≠ %d" % (a, b)))
    pend = collections.Counter()
    for t in list(F) + list(PA):
        if t == "T": continue   # 修 bug④之二：T 是轮次起点证人（冷启动首条也可能就是 T），不进差值表
        d = PA[t] - F[t][0]   # 轮首 [D]/[O]/[O2] 三条期待由 open_triple 一次发出，次序不影响计数口径
        if d and not (t == W["need_final"] and d == 1): pend[t] = d
    pairs_end = sum(v for (o, a, g), v in W["pair_block"].items() if g not in ("B1", "B2"))
    L("  每一对恰好收尾一次：Σ(内环各闸拦下＋档尾两种收尾)＝%d ↔ [A] 对数＝%d %s"
      % (pairs_end, n["A"], "✓" if pairs_end == n["A"] else "✗"))
    bad += 0 if pairs_end == n["A"] else 1
    L("  预测到达与观测到达之差（末尾悬挂一条已扣除；轮首三戳各发一条期待）＝%s"
      % (json.dumps(dict(pend), ensure_ascii=False) or "{}"))
    bad += len(pend)
    TOT["K3"] += bad
    # ── K5 静态死对预测 ──
    L("## [K5] 静态死对预测（类别表 $AD93＝%s）" % " ".join(str(x) for x in CAT))
    dom = sorted({(e["o"], e["a"]) for e in byT["A"]})
    out = [p for p in dom if not (0 <= p[0] <= 3 and p[0] < p[1] <= 7)]
    L("  观测域大小＝%d（静态上界 22 对上三角）｜越界槽对＝%s" % (len(dom), out or "无"))
    TOT["K5"] += len(out)
    d23 = sum(v for (o, a, g), v in W["pair_reach"].items() if (o, a) == (2, 3) and g in ("B6", "B7", "B8", "B9", "B10", "P", "B11"))
    d01 = sum(v for (o, a, g), v in W["pair_reach"].items() if (o, a) == (0, 1) and g in ("B5", "B6", "B7", "B8", "B9", "B10", "P", "B11"))
    L("  V==0 时静态预测：(2,3) 越过类别闸＝%d（应为 0）；(0,1) 越过 $1A==1 闸＝%d（应为 0）" % (d23, d01))
    TOT["K5"] += d23 + d01
    b4blk = collections.Counter((e["o"], e["a"]) for e in byT["B4"] if e["z"] == 1)
    L("  B4 拦下的槽对＝%s（静态预测只有 (0,1)）" % json.dumps({("%d,%d" % k): v for k, v in b4blk.items()}))
    TOT["K5"] += 0 if set(b4blk) <= {(0, 1)} else 1
    b5blk = collections.Counter((e["o"], e["a"]) for e in byT["B5"] if e["z"] == 1)
    L("  B5 拦下的槽对＝%s（静态预测只有同类对 (2,3)）" % json.dumps({("%d,%d" % k): v for k, v in b5blk.items()}))
    TOT["K5"] += 0 if set(b5blk) <= {(2, 3)} else 1
    # ── K6 漏斗与定义域 ──
    L("## [K6] 漏斗（到达／放行／拦截）与每个槽对最远走到的层")
    L("  %-6s %8s %8s %8s" % ("层", "到达", "放行", "拦截"))
    for t in ("B1", "B2", "B4", "B5", "B6", "B7", "B8", "B9", "B10", "B11"):
        L("  %-6s %8d %8d %8d" % (t, F[t][0], F[t][1], F[t][0] - F[t][1]))
    L("  走到装载臂 [P] ＝ %d" % n["P"])
    L("  %-8s %s" % ("槽对", " ".join("%6s" % s for s in STAGES)))
    for (o, a) in dom:
        L("  %d→%-6d %s" % (o, a, " ".join("%6d" % W["pair_reach"].get((o, a, s), 0) for s in STAGES)))
    L("  最远止步分布＝%s" % json.dumps({("%d→%d@%s" % k): v for k, v in sorted(W["pair_stage"].items())}, ensure_ascii=False))
    # ── K7 旁路与截断 ──
    L("## [K7] 旁路、截断与每轮对数")
    L("  V=1 旁路次数＝%d／[A]＝%d ｜ [A] 处 $0034 值分布＝%s" %
      (W["info"]["V=1（旁路 B4/B5）"], n["A"],
       json.dumps(dict(collections.Counter("0x%02x" % e["s34"] for e in byT["A"])), ensure_ascii=False)))
    L("  B11 n=0 出内环（档尾截断）＝%d ／ n=1 续内环＝%d" % (F["B11"][0] - F["B11"][1], F["B11"][1]))
    hist = collections.Counter(r["pairs"] for r in W["runs"])
    L("  每次双环入口到达内环的对数分布（静态上界 22）＝%s ｜ 轮数＝%d（末尾一轮可能被窗口截断）"
      % (json.dumps(dict(sorted(hist.items()))), len(W["runs"])))
    L("  装载臂是否改写 $0043[$19] bit7：[P] bit7→[B11] bit7 迁移＝%s" %
      json.dumps(collections.Counter("%d→%d" % ((e["h43"] >> 7) & 1,
           next((b["n"] for b in byT["B11"] if b["s"] > e["s"]), -1)) for e in byT["P"])))
    L("  $1B 不可预测的对（该对执行过 jsr $b210，其内有四站写 $1B）＝%d" % W["info"]["$1B 不可预测的对"])
    TOT["K7pairs"] += 0 if max(hist) <= 22 else 1
    # ── K8 出口不变式 ──
    L("## [K8] 出口不变式")
    L("  [R] 处 $19 分布＝%s（静态预测恒 4）｜ [O2] 的 $1A==$19+1＝%d/%d ｜ 起点缺失＝%d" %
      (json.dumps(collections.Counter(e["o"] for e in byT["R"])),
       sum(1 for e in byT["O2"] if e["a"] == e["o"] + 1), n["O2"], W["cold"]))
    TOT["K8"] += sum(1 for e in byT["R"] if e["o"] != 4) + sum(1 for e in byT["O2"] if e["a"] != e["o"] + 1)
    # ── K4 跨批互校 ──
    L("## [K4] 与既有批次互校（硬键＝(lap,$19,$1A)）")
    A = sorted(byT["A"], key=lambda e: e["s"]); B10 = sorted(byT["B10"], key=lambda e: e["s"])
    P = sorted(byT["P"], key=lambda e: e["s"]); B2 = sorted(byT["B2"], key=lambda e: e["s"])
    B8 = sorted(byT["B8"], key=lambda e: e["s"])
    if args.p5b36:
        pe = [json.loads(x) for x in open(pick(args.p5b36, jf), encoding="utf-8") if x.strip()]
        it = sorted([e for e in pe if e["t"] == "IT"], key=lambda e: e["s"])
        xcheck("[A]↔P5b36 [IT]（内环每对现场）", A, it,
               lambda e: (e["lap"], e["o"], e["a"], e["c1"]), lambda e: (e["lap"], e["s19"], e["s1a"], e["v1c"]), TOT)
        g = sorted([e for e in pe if e["t"] == "G"], key=lambda e: e["s"])
        xcheck("[B10]↔P5b36 [G]（距离闸门到达站）", B10, g,
               lambda e: (e["lap"], e["o"], e["a"]), lambda e: (e["lap"], e["s19"], e["s1a"]), TOT)
    if args.p5b34:
        pe = [json.loads(x) for x in open(pick(args.p5b34, jf), encoding="utf-8") if x.strip()]
        gt = sorted([e for e in pe if e["t"] == "GT"], key=lambda e: e["s"])
        xcheck("[B10]↔P5b34 [GT]（同一站第二套挂钩）", B10, gt,
               lambda e: (e["lap"], e["o"], e["a"]), lambda e: (e["lap"], e["s19"], e["s1a"]), TOT)
    if args.p5b33:
        pe = [json.loads(x) for x in open(pick(args.p5b33, jf), encoding="utf-8") if x.strip()]
        gt = sorted([e for e in pe if e["t"] == "GT"], key=lambda e: e["s"])
        cl = sorted([e for e in pe if e["t"] == "CL"], key=lambda e: e["s"])
        # P5b33 只截了中段（本盘 f=3..11199 对对方 f≈2742..10992），先把两侧裁到共同完整窗
        lo1, hi1, b10c, gtc = lapwin(B10, gt)
        lo2, hi2, pc, clc = lapwin(P, cl)
        w1 = "（共同窗 lap %d..%d，对方窗窄已裁）" % (lo1, hi1)
        w2 = "（共同窗 lap %d..%d，对方窗窄已裁）" % (lo2, hi2)
        xcheck("[B10]↔P5b33 [GT]（第三套挂钩）", b10c, gtc,
               lambda e: (e["lap"], e["o"], e["a"]), lambda e: (e["lap"], e["s19"], e["s1a"]), TOT, w1)
        xcheck("[P]↔P5b33 [CL]（走完全部门＝装载臂入口）", pc, clc,
               lambda e: (e["lap"], e["o"], e["a"]), lambda e: (e["lap"], e["s19"], e["s1a"]), TOT, w2)
    if args.p5b35:
        pe = [json.loads(x) for x in open(pick(args.p5b35, jf), encoding="utf-8") if x.strip()]
        pc1 = sorted([e for e in pe if e["t"] == "PC1"], key=lambda e: e["s"])
        pc2 = sorted([e for e in pe if e["t"] == "PC2"], key=lambda e: e["s"])
        pc3 = [e for e in pe if e["t"] == "PC3"]
        xcheck("[B2]↔P5b35 [PC1]（外环记录指针门）", B2, pc1,
               lambda e: (e["lap"], e["o"], e["a"]), lambda e: (e["lap"], e["s19"], e["s1a"]), TOT)
        xcheck("[B8]↔P5b35 [PC2]（内环记录指针门）", B8, pc2,
               lambda e: (e["lap"], e["o"], e["a"]), lambda e: (e["lap"], e["s19"], e["s1a"]), TOT)
        L("  （信息项）P5b35 [PC3]＝%d 例：jsr $b3d8 的第三站 ph$0bf1c 在本链之外，不计入 [B2]/[B8]" % len(pc3))
    L("")
    return dict(n=n, W=W, k2=k2, viol=viol)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("jsonl", nargs="+")
    ap.add_argument("--static", default="evidence/p5b37_static.txt")
    ap.add_argument("--p5b33", nargs="*", default=[])
    ap.add_argument("--p5b34", nargs="*", default=[])
    ap.add_argument("--p5b35", nargs="*", default=[])
    ap.add_argument("--p5b36", nargs="*", default=[])
    ap.add_argument("--b9", choices=["std", "alt"], default="std",
                    help="$B9 操作码口径：std＝abs,Y（本机核 SPEC 表＝标准 NMOS）；alt＝abs,X（已被证伪的假设）")
    ap.add_argument("--b9-divergence", action="store_true",
                    help="同一例程两种口径各跑一遍，只统计分歧数（取证用，不改变判定）")
    args = ap.parse_args()
    global B9, DUAL
    B9 = args.b9; DUAL = args.b9_divergence
    raws, CAT = load_static(args.static)
    L("# P5b37 `($19,$1A)` 槽对枚举与扫描漏斗 独立复算（python 自带 6502 子集＋环模型，不 import JS）")
    L("# 静态层＝%s ｜ 子程原始字节＝%s ｜ 类别表 $AD93＝%s" %
      (args.static, ", ".join("%s@ph$%05x/%dB" % (k, v[0], len(v[1])) for k, v in raws.items()),
       " ".join(str(x) for x in CAT)))
    L("# 纪律：零规则落地。本层只回答『槽对由谁枚举、配对定义域、遍历顺序、每道闸门各拦多少』。")
    L("# $B9 口径＝abs,%s%s" % ("Y（std＝本机核 SPEC 表 lda,B＝标准 NMOS）" if B9 == "std" else "X（alt＝已被证伪的假设）",
                          "｜双口径对跑开" if DUAL else ""))
    L("")
    TOT = collections.Counter()
    for jf in args.jsonl:
        analyse(jf, args, raws, CAT, TOT)
    L("## ══ 总计（三盘合计）硬校验汇总")
    L("  K1 环推进预测失配＝%d（另有紧邻中断见证 %d，须单独看是否为真改写）" % (TOT["K1"], TOT["K1int"]))
    L("  K2 判定式复算反例＝%d（复算运行 %d 次）" % (TOT["K2"], TOT["K2run"]))
    L("  K3 计数守恒不成立项＝%d ｜ K5 定义域/死对预测反例＝%d ｜ K7 每轮对数越界＝%d ｜ K8 出口不变式反例＝%d"
      % (TOT["K3"], TOT["K5"], TOT["K7pairs"], TOT["K8"]))
    L("  K4 跨批：条数不等＝%d 序列不同＝%d 逐 lap 多重集缺失＝%d" % (TOT["K4count"], TOT["K4seq"], TOT["K4lap"]))
    zero = not (TOT["K1"] or TOT["K1int"] or TOT["K2"] or TOT["K3"] or TOT["K5"] or TOT["K7pairs"]
                or TOT["K8"] or TOT["K4count"] or TOT["K4seq"] or TOT["K4lap"])
    L("  结论＝%s" % ("全部反例为零 ⇒ 本层可裁" if zero else "**存在反例，先查量具**"))


if __name__ == "__main__":
    main()
