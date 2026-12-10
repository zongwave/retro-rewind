#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b36 三段距离比较的 16 位操作数与阈值的「最后写者」 独立复算层。

纪律：本文件**只吃 jsonl ＋ 静态层导出的原始字节**，不 import 任何 JS、不复用采集器的任何判断。
      record8（ph$0b40c–ph$0b4cf）由本文件**自带的 6502 解码＋执行**复算，与 JS 侧实现互查。

硬校验（任何一条出现反例都不算裁完；出现反例先怀疑量具）：
  K1 写手指令反解失败 ＝ 0（比较现场引用的每个写者都必须反解到指令）
  K2 record8 复算：外壳跑完整条例程的调用，12 格 post／$04 post／carry 全等于观测，且 ΔSP=+2；
     外壳在块边界提前返回的调用（pcPost 落在例程内），观测 post 必须等于复算轨迹上
     **任一** pc==pcPost 那一拍的前缀状态（同一 pc 可由两条边到达，carry 不同），
     ΔSP∈{0,−1}（−1＝停在 php 与 plp 之间），且 pendPost/fePost 至少一个说明返回原因；未知读＝0；
     入口 C 取量具的 carryPre（record8 第一条置 C 指令是 ph$0b413 cmp，之前的停靠点只能靠它）
  K3 写了又读：比较现场每格的当前值 ＝ 该格最后写者当时写入的值
  K4 血缘四条：
     K4a 落格侧别＝写手寄存器 X（$08–$0D/$1D–$22 属 X=0 侧，$0E–$13/$23–$28 属 X=6 侧）
     K4b 写手持行指针 $1B ＝ 写手当时的槽号（X=6→$1A，X=0→$19）
     K4c $1C 阈值格的值 ＝ 事件快照里的 $1C（扫描环常数，不参与 record8 血缘）
     K4d 观察到的写手指令址 ∈ 本层复算出的「该格在该次调用里的最后写站」
  K5 装载臂复算：六条装载无条件（ph$0adca–ph$0ade4 写 $23–$28），arm1/arm2 由 $05 bit1/bit2
     在 ph$0ade6/ph$0ae03 开闸；两臂各以 jsr $ae21 收尾，外壳停在 jsr 目标 ph$0ae21（另一个
     idiom 块），故两臂同时开闸时只跑完 arm1；ΔSP 三态独立给出同一停靠判定，二者必须自洽：
     −2＝停在 jsr 目标（只压未弹）／+2＝走完 ph$0ae20 rts／0＝一条 jsr 都没执行。
     ΔSP=0 还要用 pcPost 再分两类：pcPost<ph$0ade6＝外壳在臂派发之前就停在块边界，臂态
     **不可观测**（此时只自检臂的输出格 $0e–$12 未被动过，不做 12 格复算）；
     pcPost≥ph$0ade6＝确实走到派发段且两臂都关闸，此时有闸开就是真反例
  K6 与 P5b34 互校：先按事件序号对齐 (lap,$19,$1A,$04,$05) 序列，再比逐帧多重集
  K9 短路判据：六路判定尾段同构＝lda $2a / bne OUT / lda $29 / cmp 阈值（址见 SHORT 表），故「装载跑了但判定没跑」
     的**唯一**可能＝归一后的高字节≠0；把每条 C 与其后同路第一条 D 配对，
     「归一后高字节==0」与「判定跑了」必须互为充要（这条把 [C]↔[D] 的差额指到具体指令）。
     归一＝d＝(A−B) mod $10000，d 的 bit7 置位则取二补（＝jsr $b344 与负阈值分支）——
     **不是** abs(A−B)：两条 SBC 算的是模 65536 的差，bit7 当符号位，所以 A=$FFFF/B=$0008 是相距 9
  K7 与 P5b35 互校（四件）：站点计数 P ＝ PC1+PC2+PC3；两套挂钩各自的事件序号对齐后第 k 次
     调用的现场 (lap,$19,$1A,$1B,$1C,$04) 逐条相同，逐 lap 多重集双向缺失＝0；帧戳只作软口径
     ——本工具的 P 在闸门**返回时**盖章、P5b35 的 PC* 在**调用站入口**盖章，跨帧长链必然差 1，
     故硬判据是 Δf∈{0,+1}（返回戳不早于入口戳、一条链最多跨一个帧边界），Δf=1 者另查跨度内
     确有中断/帧末事件作为直接见证；侧别用机理式不变式「落格 X＝本次调用 $1C」而非站点手写表
     （PC3 各盘 1 例、$1C=0，手写表会误判越界）；本工具事件流里 P→R 配对给出**直接观测**的
     逐站空退数，与逐站减法派生值逐站补 0 后逐项相同（Counter 不产生 0 值键），R ＝ P − 空退
"""
import argparse, bisect, collections, json, sys

CELLS = [0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x0e,0x0f,0x10,0x11,0x12,0x13,
         0x1d,0x1e,0x1f,0x20,0x21,0x22,0x23,0x24,0x25,0x26,0x27,0x28]
R12_BASE = [0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x1d,0x1e,0x1f,0x20,0x21,0x22]
A12_CELLS = [0x0e,0x0f,0x10,0x11,0x12,0x13,0x23,0x24,0x25,0x26,0x27,0x28]
PATHS = {
 "s0c1": dict(al=0x0e,ah=0x0f,bl=0x08,bh=0x09,tp=0x1c,tn=0x10),
 "s0c2": dict(al=0x11,ah=0x12,bl=0x0b,bh=0x0c,tp=0x0d,tn=0x13),
 "s1c1": dict(al=0x0e,ah=0x0f,bl=0x1d,bh=0x1e,tp=0x1f,tn=0x10),
 "s1c2": dict(al=0x11,ah=0x12,bl=0x20,bh=0x21,tp=0x22,tn=0x13),
 "s2ca": dict(al=0x23,ah=0x24,bl=0x08,bh=0x09,tp=0x0a,tn=0x25),
 "s2cb": dict(al=0x26,ah=0x27,bl=0x0b,bh=0x0c,tp=0x0d,tn=0x28)}
ROLE_SIDE = {"al":6,"ah":6,"bl":0,"bh":0,"tn":None}   # tn 的侧别＝该格自身所属侧
SPAN_R8 = (0x0b40c, 0x0b4d0)          # record8_load_recenter span（idiom 表 [46092,46288)）
SPAN_ARM = (0x0adc6, 0x0aee0)         # dual_slot_emit_stage span（idiom 表 [44486,44576)）
SPAN_PTR = (0x0b3d8, 0x0b40c)         # pair_table_ptr_gate span
# 六路的判定尾段（本批逐字节读 ROM 确认）：(短路 bne 址, bne 目标＝该段出口)
SHORT = {"s0c1": (0x0b236, 0x0b276), "s0c2": (0x0b25a, 0x0b276),
         "s1c1": (0x0b298, 0x0b2d8), "s1c2": (0x0b2bc, 0x0b2d8),
         "s2ca": (0x0b2fa, 0x0b33a), "s2cb": (0x0b31e, 0x0b33a)}
ARM_GATE1 = 0x0ade6                   # 臂派发第一条指令 lda $05（它之前是六条无条件装载 ph$0adca–ph$0ade4）
ARM_FIRST_STORE = 0x0adca             # 第一条写 RAM 的指令 sta $23（它之前只有 ldx $19 / lda $43,x）
ARM_EMIT = 0x0ae21                    # jsr $ae21 的目标（arm1 在 ph$0ae00、arm2 在 ph$0ae1d 各调一次）
def SIDE(z):
    if (0x0e<=z<=0x13) or (0x23<=z<=0x28): return 6
    if (0x08<=z<=0x0d) or (0x1d<=z<=0x22): return 0
    return -1
# record8 的 18 条变址写站＋两条在场位写站（口径＝tools/awrite_static.js [V1]）
R8SITE = {
 "ph$0b417":"半段1 rec0→位置低","ph$0b41b":"半段1 rec1→位移","ph$0b420":"半段1 rec2→相机锚低",
 "ph$0b425":"半段1 rec3→阈值","ph$0b43a":"半段2 rec4→位置低","ph$0b43f":"半段2 rec5→位移",
 "ph$0b444":"半段2 rec6→相机锚低","ph$0b449":"半段2 rec7→阈值","ph$0b432":"在场位 ORA(半段1)",
 "ph$0b455":"在场位 ORA(半段2)","ph$0b460":"半段1 相机锚低 += 相机基","ph$0b46d":"半段1 相机锚高",
 "ph$0b476":"半段2 相机锚低 += 相机基","ph$0b483":"半段2 相机锚高","ph$0b494":"半段1 位置(镜像取反)",
 "ph$0b4a0":"半段2 位置(镜像取反)","ph$0b4a9":"半段1 位置低 += 关卡基","ph$0b4b6":"半段1 位置高",
 "ph$0b4bf":"半段2 位置低 += 关卡基","ph$0b4cc":"半段2 位置高"}
ARMSITE = {"ph$0adca":"$23←$43[$19]","ph$0adcf":"$24←$0063[$19]","ph$0add4":"$25←$030F[$19]",
 "ph$0adda":"$26←$43[$1A]","ph$0addf":"$27←$0063[$1A]","ph$0ade4":"$28←$030F[$1A]",
 "ph$0adee":"arm1 $0E←$26","ph$0adf2":"arm1 $0F←$27","ph$0adf6":"arm1 $10←$28",
 "ph$0adfa":"arm1 $11←$19","ph$0adfe":"arm1 $12←$1A","ph$0ae0b":"arm2 $0E←$23",
 "ph$0ae0f":"arm2 $0F←$24","ph$0ae13":"arm2 $10←$25","ph$0ae17":"arm2 $11←$1A",
 "ph$0ae1b":"arm2 $12←$19"}
# X=0 侧 12 格在 record8 内的可能写站（X=6 侧整体 +6 同构）
STATIONS_X0 = {0x1d:["ph$0b417","ph$0b494","ph$0b4a9"],0x1e:["ph$0b4b6"],0x1f:["ph$0b41b"],
 0x20:["ph$0b420","ph$0b460"],0x21:["ph$0b46d"],0x22:["ph$0b425"],
 0x08:["ph$0b43a","ph$0b4a0","ph$0b4bf"],0x09:["ph$0b4cc"],0x0a:["ph$0b43f"],
 0x0b:["ph$0b444","ph$0b476"],0x0c:["ph$0b483"],0x0d:["ph$0b449"]}
def stations_for(z):
    for base, lst in STATIONS_X0.items():
        if base == z or base+6 == z: return lst
    return []
def L(s=""): print(s)
def hex5(n): return "ph$"+format(n,"05x")
def zt(z): return "$"+format(z,"02x")
def pcnum(s): return int(s.replace("ph$",""),16)

# ── 自带 6502 解码/执行（只覆盖 ph$0b40c–ph$0b4d1 用到的操作码）────────────────
OPS = {0xa2:("ldx",2,"imm"),0xa6:("ldx",2,"zp"),0xa9:("lda",2,"imm"),0xa5:("lda",2,"zp"),
 0xb5:("lda",2,"zpx"),0xb9:("lda",3,"aby"),0xb1:("lda",2,"izy"),0xbd:("lda",3,"abs"),
 0x85:("sta",2,"zp"),0x95:("sta",2,"zpx"),0xe0:("cpx",2,"imm"),
 0xf0:("beq",2,"rel"),0xd0:("bne",2,"rel"),0x10:("bpl",2,"rel"),
 0x29:("and",2,"imm"),0x25:("and",2,"zp"),0x05:("ora",2,"zp"),0x09:("ora",2,"imm"),
 0xc9:("cmp",2,"imm"),0xc5:("cmp",2,"zp"),0xc8:("iny",1,"imp"),
 0xa0:("ldy",2,"imm"),0xa4:("ldy",2,"zp"),0x69:("adc",2,"imm"),0x79:("adc",3,"aby"),
 0x75:("adc",2,"zpx"),0x18:("clc",1,"imp"),0x38:("sec",1,"imp"),0x08:("php",1,"imp"),
 0x28:("plp",1,"imp"),0x49:("eor",2,"imm"),0x60:("rts",0,"imp"),0x4c:("jmp",3,"abs"),
 0x0a:("asl_a",1,"acc"),0x8a:("txa",1,"imp"),0xaa:("tax",1,"imp"),0x98:("tya",1,"imp"),
 0x88:("dey",1,"imp"),0xca:("dex",1,"imp"),0xe8:("inx",1,"imp")}

class Unknown(Exception): pass

class Sim:
    """最小内存：只服务 record8 一次调用真正碰到的地址；碰到未知地址 ⇒ 抛 Unknown。"""
    def __init__(self, ev):
        X, B, ptr = ev["X"], ev["B"], ev["ptr"]
        self.zp, self.wlog = {}, []
        for i, z in enumerate(R12_BASE): self.zp[(z+X)&0xff] = ev["pre12"][i]
        self.zp[0x04]=ev["v04"]; self.zp[0x1b]=B; self.zp[0x1c]=X
        self.zp[0x2b]=ptr&0xff; self.zp[0x2c]=(ptr>>8)&0xff
        self.abs = {}
        for off,v in ((0x00ad,ev["camLo"]),(0x00b6,ev["camHi"]),(0x0077,ev["baseLo"]),
                      (0x0080,ev["baseHi"]),(0x00c7,ev["c7"])):
            self.abs[off+B] = v
        self.rec = { (ptr+i)&0xffff: v for i,v in enumerate(ev["rec"]) }
        # C 取进例程时的真实值（量具新字段 carryPre）：record8 开头 ldx $1c/ldy #$00/lda($2b),y/iny
        # 都不动 C，外壳在第一条置 C 指令 ph$0b413 之前就块边界返回的调用只能靠它（见 md §5）。
        self.a=0xff; self.x=0xff; self.y=0xff; self.n=0; self.z=1
        self.c=ev.get("carryPre", 0); self.stack=[]
    def read(self, a):
        a &= 0xffff
        if a in self.rec: return self.rec[a]
        if a in self.abs: return self.abs[a]
        if a < 0x100:
            if a in self.zp: return self.zp[a]
            raise Unknown("zp$%02x" % a)
        raise Unknown("ph$%04x" % a)
    def write(self, pc, a, v):
        a &= 0xffff; v &= 0xff
        if a < 0x100: self.zp[a] = v
        elif a in self.abs: self.abs[a] = v
        elif a in self.rec: self.rec[a] = v
        else: raise Unknown("wr ph$%04x" % a)
        self.wlog.append((pc, a, v))
    def nz(self, v): self.n = 1 if v & 0x80 else 0; self.z = 1 if (v & 0xff) == 0 else 0
    def state(self, X): return (tuple(self.zp.get((z+X)&0xff) for z in R12_BASE), self.zp.get(0x04), self.c)

def run_record8(raw, base, entry, ev, snaps=None):
    """从 entry 起执行 record8。snaps 若给列表，则逐拍记 (pc, 12 格, $04, carry)（执行该拍之前）。"""
    s = Sim(ev); pc = entry; steps = 0
    def rd1(p):
        if not (base <= p < base+len(raw)): raise Unknown("代码窗口外 ph$%04x" % p)
        return raw[p-base]
    def rd2(p): return rd1(p) | (rd1(p+1)<<8)
    while True:
        if snaps is not None: snaps.append((pc,)+s.state(ev["X"]))
        steps += 1
        if steps > 4000: raise Unknown("步骤上限")
        op = rd1(pc)
        if op not in OPS: raise Unknown("opcode $%02x @ph$%04x" % (op, pc))
        mn, ln, md = OPS[op]; pcn = pc + ln
        arg = rd1(pc+1) if ln>=2 else 0
        ea = None
        if md in ("zp","zpx","zpy"):
            ea = (arg+s.x)&0xff if md=="zpx" else ((arg+s.y)&0xff if md=="zpy" else arg)
        elif md=="izy":
            p0 = s.read(arg); p1 = s.read((arg+1)&0xff)
            ea = ((p0 | (p1<<8)) + s.y) & 0xffff
        elif md in ("abs","aby","abx"):
            base_a = rd2(pc+1)
            ea = (base_a + s.y) & 0xffff if md=="aby" else ((base_a + s.x) & 0xffff if md=="abx" else base_a)
        val = None if md in ("imp","acc","rel") else (arg if md=="imm" else s.read(ea))
        if   mn=="lda": s.a=val; s.nz(val)
        elif mn=="ldx": s.x=val; s.nz(val)
        elif mn=="ldy": s.y=val; s.nz(val)
        elif mn=="sta": s.write(pc, ea, s.a)
        elif mn=="cpx": s.c = 1 if s.x >= val else 0; s.nz((s.x - val) & 0xff)
        elif mn=="cmp": s.c = 1 if s.a >= val else 0; s.nz((s.a - val) & 0xff)
        elif mn=="and": s.a &= val; s.nz(s.a)
        elif mn=="ora": s.a |= val; s.nz(s.a)   # 6502：AND/ORA/EOR 不影响 C（曾误写 s.c=0，见 md §5）
        elif mn=="eor": s.a ^= val; s.nz(s.a)
        elif mn=="iny": s.y = (s.y+1) & 0xff; s.nz(s.y)
        elif mn=="dey": s.y = (s.y-1) & 0xff; s.nz(s.y)
        elif mn=="inx": s.x = (s.x+1) & 0xff; s.nz(s.x)
        elif mn=="dex": s.x = (s.x-1) & 0xff; s.nz(s.x)
        elif mn=="asl_a": s.c = s.a>>7; s.a = (s.a<<1)&0xff; s.nz(s.a)
        elif mn=="txa": s.a = s.x; s.nz(s.a)
        elif mn=="tax": s.x = s.a; s.nz(s.x)
        elif mn=="tya": s.a = s.y; s.nz(s.a)
        elif mn=="clc": s.c = 0
        elif mn=="sec": s.c = 1
        elif mn=="php": s.stack.append((s.n,s.z,s.c))
        elif mn=="plp": s.n,s.z,s.c = s.stack.pop()
        elif mn=="adc":
            tot = s.a + val + s.c; s.c = 1 if tot > 0xff else 0; s.a = tot & 0xff; s.nz(s.a)
        elif mn in ("beq","bne","bpl"):
            take = (s.z==1) if mn=="beq" else ((s.z==0) if mn=="bne" else (s.n==0))
            if take:
                rel = arg - 256 if arg > 127 else arg; pcn = (pc + ln + rel) & 0xffff
        elif mn=="jmp": pcn = rd2(pc+1)
        elif mn=="rts": return s, "rts"
        if pcn == SPAN_R8[1]: s.c = 1; return s, "emptyptr"
        pc = pcn

def tapekey(path):
    """按盘名归一化匹配：advl4 / p12 / 2p。避免下标配对错位。"""
    n = path.split("/")[-1].lower()
    for k in ("advl4", "adv", "p12", "2p"):
        if k in n: return "advl4" if k.startswith("adv") else k
    return n

def pick(cands, jf):
    want = tapekey(jf)
    for c in cands:
        if tapekey(c) == want: return c
    raise SystemExit("✗ 互校文件缺少盘 %s（候选=%s）" % (want, cands))

def writer_kind(w):
    if w is None: return "窗口前无写手"
    ip = w.get("ip")
    if ip in R8SITE: return "record8"
    if ip in ARMSITE: return "装载臂"
    src = w.get("src") or "?"
    if src.startswith("CHAIN:"): return "链上-其它(" + str(w.get("own")) + ")"
    if src.startswith("OFF"): return "链外"
    return "未知(" + src + ")"

def analyse(jf, args, RAW_BASE, raw, ENTRY, TOT):
    evs = [json.loads(x) for x in open(jf, encoding="utf-8") if x.strip()]
    evs.sort(key=lambda e: e["s"])
    byT = collections.defaultdict(list)
    for e in evs: byT[e["t"]].append(e)
    L("## ══ %s：事件 %d（IT=%d P=%d R=%d A=%d C=%d D=%d G=%d E=%d INT=%d）" % (
        jf.split("/")[-1], len(evs), len(byT["IT"]), len(byT["P"]), len(byT["R"]), len(byT["A"]),
        len(byT["C"]), len(byT["D"]), len(byT["G"]), len(byT["E"]), len(byT["INT"])))
    # ── K2 record8 复算 ────────────────────────────────────────────────────
    bad = collections.Counter(); unknowns = []; ncmp = 0; npart = 0; nprefix = 0; npendfull = 0
    spd = collections.Counter(); prefix_bad = []; multi = 0
    rBy = {}; simStation = {}; partialOf = {}
    for ev in byT["R"]:
        rBy[ev["eid"]] = ev; X = ev["X"]; snaps = []
        try: s, why = run_record8(raw, RAW_BASE, ENTRY, ev, snaps)
        except Unknown as u: unknowns.append((ev["eid"], str(u))); continue
        ncmp += 1
        # 外壳语义：完整 rts 的调用弹出 JSR 返回地址 ⇒ ΔSP=+2；在块边界提前返回的调用
        # 没有 rts，ΔSP 只能是 0（未在 php 与 plp 之间）或 −1（php 已执行、plp 未执行）。
        obs = (tuple(ev["post12"]), ev["post04"], ev["carry"])
        p = pcnum(ev["pcPost"]); partial = SPAN_R8[0] <= p < SPAN_R8[1]
        partialOf[ev["eid"]] = partial
        dsp = (ev["spPost"] - ev["spPre"]) & 0xff
        dsp = dsp - 256 if dsp > 127 else dsp
        spd[("完整" if not partial else "提前返回", dsp)] += 1
        if not partial:
            if dsp != 2: bad["K2.完整调用 ΔSP≠+2（record8 内没有 jsr，出现即说明嵌套或量具错）"] += 1
        elif dsp not in (0, -1):
            bad["K2.提前返回 ΔSP 不在 {0,-1}"] += 1
        if partial:
            npart += 1
            if not (ev["pendPost"] or ev["fePost"]): bad["K2.块边界返回但两种边界原因都没有"] += 1
            # 同一个 pc 会被访问两次（如 ph$0b434 的 beq 有两个来源：顺序落入 与 cmp#$7f 相等跳转），
            # 两拍的 carry 不同。判据＝复算轨迹上「任一」 pc==pcPost 的快照等于观测即通过。
            hit = [sn for sn in snaps if sn[0] == p]
            if len(hit) > 1: multi += 1
            if not hit: bad["K2.提前返回点 pc 不在复算轨迹上"] += 1
            elif any((sn[1], sn[2], sn[3]) == obs for sn in hit): nprefix += 1
            else:
                bad["K2.前缀状态与观测失配"] += 1
                prefix_bad.append((ev["eid"], hex5(p), len(hit), obs,
                                   [(sn[1], sn[2], sn[3]) for sn in hit]))
        else:
            if ev["pendPost"] or ev["fePost"]: npendfull += 1
            st = s.state(X)
            if st[0] != tuple(ev["post12"]): bad["K2.12格"] += 1
            if st[1] != ev["post04"]: bad["K2.$04"] += 1
            if st[2] != ev["carry"]: bad["K2.carry"] += 1
            last = {}
            for (wpc, a, v) in s.wlog:
                if a in CELLS: last[a] = "ph$%05x" % wpc
            simStation[ev["eid"]] = last
    L("")
    L("### [K2] record8 独立复算（每次调用 12 格＋$04＋carry；外壳语义用 pcPost 分类）")
    L("  可复算调用＝%d/%d  未知读＝%d  完整调用＝%d  块边界提前返回＝%d（其中前缀命中 %d）"
      % (ncmp, len(byT["R"]), len(unknowns), ncmp-npart, npart, nprefix))
    L("  完整调用但返回时确有挂起中断/帧末信号（信息项，非反例）＝%d" % npendfull)
    L("  ΔSP 分布（按外壳语义）＝%s ｜ 提前返回点 pc 在轨迹上出现多次的调用＝%d"
      % ({"%s ΔSP=%+d" % k: v for k, v in sorted(spd.items())}, multi))
    if prefix_bad[:3]:
        for eid, pc, n, obs, cands in prefix_bad[:3]:
            L("  前缀失配样本 eid=%s pcPost=%s 同址快照=%d 观测=%s 候选=%s" % (eid, pc, n, obs, cands))
    L("  反例＝%s" % (dict(bad) or "全零"))
    if unknowns[:4]: L("  未知读样本＝%s" % unknowns[:4])
    formc = collections.Counter()
    for ev in byT["R"]:
        formc["X=%d 半段1%s 半段2%s%s" % (ev["X"], "空" if ev["rec"][0]==0x7f else "实",
              "空" if ev["rec"][4]==0x7f else "实", " 提前返回" if partialOf.get(ev["eid"]) else "")] += 1
    L("  记录形态分布＝%s" % dict(formc))
    # ── K5 装载臂复算 ──────────────────────────────────────────────────────
    armBad = collections.Counter(); armN = 0; armPart = 0; armShape = collections.Counter()
    armInfo = collections.Counter()
    for ev in byT["A"]:
        skip_cells = False
        p = pcnum(ev["pcPost"]); stop = (p == ARM_EMIT)
        dsp = (ev["spPost"] - ev["spPre"]) & 0xff; dsp = dsp - 256 if dsp > 127 else dsp
        b1 = bool(ev["v05"] & 0x02); b2 = bool(ev["v05"] & 0x04)
        # 臂体控制流（本批静态层逐字节核对，见 md §1）：
        #   ph$0ade6 and #$02 → beq ph$0ae03；arm1 五条装载 → ph$0ae00 jsr $ae21
        #   ph$0ae03 and #$04 → beq ph$0ae20；arm2 五条装载 → ph$0ae1d jsr $ae21 → ph$0ae20 rts
        # 外壳是入口址挂钩：跑到 jsr 目标 ph$0ae21（另一个 idiom 块）就返回 ⇒ 两臂同时开闸时
        # 只跑完 arm1。ΔSP 是独立的第二证词：停在 jsr 目标＝−2（只压未弹）；
        # 走完 ph$0ae20 rts＝+2；一条 jsr 都没执行且停在 rts 之前＝0。
        if dsp == -2:
            if not (b1 or b2): armBad["K5.停在 jsr 目标却没有一条臂开闸"] += 1
            if not stop: armBad["K5.ΔSP=-2（只压未弹）但 pcPost 不在 jsr 目标"] += 1
            a1, a2 = b1, (b2 and not b1)
            armShape["停在 jsr 目标（%s）" % ("arm1" if b1 else "arm2")] += 1
        elif dsp == 2:
            if stop: armBad["K5.pcPost 在 jsr 目标却已弹出返回地址"] += 1
            a1, a2 = b1, b2
            armShape["臂体跑完 rts"] += 1
        elif dsp == 0:
            # 本分支有两种截然不同的语义，必须用 pcPost 区分（否则会把「例程体没跑」当成反例）：
            # (a) pcPost < ARM_GATE1（ph$0ade6）＝外壳在装载段/臂派发之前就停在编译块边界
            #     ⇒ 两臂的 jsr 根本没机会执行，臂态**不可观测**；正向自检＝只有臂会写的
            #     $0e–$12 五格必须一字节未动（pcPost 还在首条 sta 之前时连 $23–$28 也不能动）。
            # (b) pcPost ≥ ARM_GATE1＝例程体走到了派发段并停在 ph$0ae20 rts 之前
            #     ⇒ 两臂确实都没开闸；此时若 $05 bit1/bit2 有开闸就是真反例。
            if SPAN_ARM[0] <= p < ARM_GATE1:
                if p <= ARM_FIRST_STORE:
                    if ev["post12"] != ev["pre12"]:
                        armBad["K5.块边界提前返回却在首条 sta 之前改了 12 格"] += 1
                elif ev["post12"][:5] != ev["pre12"][:5]:
                    armBad["K5.块边界提前返回（未到臂派发）却改了 $0e–$12"] += 1
                armInfo["外壳停在臂派发之前（ph$0ade6 之前）＝臂态不可观测"
                        "（pend=%d fe=%d）" % (ev["pendPost"], ev["fePost"])] += 1
                armShape["停在装载段（例程体未到臂派发，臂不可观测）"] += 1
                skip_cells = True      # 装载段本身是否跑过无从判定 ⇒ 12 格复算不适用
            else:
                if b1 or b2: armBad["K5.有臂开闸却没执行它的 jsr（ΔSP=0）"] += 1
                if not (ev["pendPost"] or ev["fePost"]):
                    armInfo["两臂都没开闸、停在 rts 之前的纯编译块边界（无中断/帧末信号）"] += 1
                armShape["停在 rts 之前（一条 jsr 都没执行）"] += 1
            a1, a2 = False, False
        else:
            armBad["K5.ΔSP=%+d 既不是 jsr 停靠也不是 rts 归位" % dsp] += 1
            continue
        armN += 1
        s19, s1a = ev["s19"], ev["s1a"]
        c23,c24,c25 = ev["src19"]; c26,c27,c28 = ev["src1a"]
        cell = dict(zip(A12_CELLS, ev["pre12"]))
        cell.update({0x23:c23,0x24:c24,0x25:c25,0x26:c26,0x27:c27,0x28:c28})
        if a1: cell.update({0x0e:c26,0x0f:c27,0x10:c28,0x11:s19,0x12:s1a})
        if a2: cell.update({0x0e:c23,0x0f:c24,0x10:c25,0x11:s1a,0x12:s19})
        if skip_cells:
            pass
        elif [cell[z] for z in A12_CELLS] != ev["post12"]:
            armBad["K5.臂选择复算失配（b1=%d b2=%d a1=%d a2=%d pcPost=%s ΔSP=%+d）"
                   % (b1, b2, a1, a2, ev["pcPost"], dsp)] += 1
    L("### [K5] 装载臂复算（12 格 post；臂选择取入口 $05）")
    L("  可复算调用＝%d  臂形态＝%s  信息项＝%s  反例＝%s"
      % (armN, dict(armShape), dict(armInfo) or "无", dict(armBad) or "全零"))
    return dict(evs=evs, byT=byT, bad=bad, unknowns=unknowns, rBy=rBy, simStation=simStation,
                partialOf=partialOf, ncmp=ncmp, npart=npart, armBad=armBad, armN=armN, armPart=armPart)

def attribute(R, TOT):
    """K1/K3/K4 归属与血缘 ＋ 「三段能否命名谁与谁的距离」的资格统计。"""
    byT = R["byT"]; rBy = R["rBy"]; simStation = R["simStation"]
    k1 = 0; k3 = collections.Counter(); k4 = collections.Counter()
    fresh = collections.defaultdict(collections.Counter); relate = collections.defaultdict(collections.Counter)
    rolecls = collections.defaultdict(collections.Counter); never = []
    naming = collections.defaultdict(collections.Counter); k4d_n = 0; lineage_bad = []
    for ev in byT["C"]:
        p = PATHS[ev["path"]]; okrole = {}
        for role, z in p.items():
            cell = ev["cells"][zt(z)]; w = cell.get("w")
            if z == 0x1c:
                rolecls[role]["扫描环常数($1C)"] += 1
                if cell["v"] != ev["s1c"]: k4["K4c.$1C 格值≠事件快照 $1C"] += 1
                fresh[role]["不适用($1C)"] += 1; okrole[role] = None
                continue
            if w is None:
                k4["窗口前无写手:"+role] += 1; never.append((ev["f"], ev["path"], zt(z), role)); continue
            if w["txt"] == "(未反解)": k1 += 1
            if w["v"] != cell["v"]: k3["%s.%s" % (ev["path"], zt(z))] += 1
            kind = writer_kind(w); rolecls[role][kind] += 1
            need = SIDE(z)
            if w.get("iter") is not None:
                d = ev["iter"] - w["iter"]
                fresh[role]["同迭代" if d==0 else ("上迭代" if d==1 else ("更早%d" % d if d>0 else "未来"))] += 1
            if kind == "record8":
                want = w["s1a"] if w["x"]==6 else w["s19"]
                if w["x"] != need:
                    k4["K4a.落格侧别≠写手 X（格%s 属 X=%d 侧，X=%d）" % (zt(z), need, w["x"])] += 1
                    lineage_bad.append((ev["s"], ev["path"], zt(z), w["ip"], w["x"]))
                if w["s1b"] != want:
                    k4["K4b.写手行指针 $1B≠当时槽号（$1B=%d 槽=%d）" % (w["s1b"], want)] += 1
                    lineage_bad.append((ev["s"], ev["path"], zt(z), w["ip"], w["s1b"]))
                eid = (w.get("src") or "")
                if eid.startswith("R8:e"):
                    tab = simStation.get(int(eid.split(":e")[1]))
                    if tab is not None and z in tab:
                        k4d_n += 1
                        if w["ip"] != tab[z]:
                            k4["K4d.写站≠复算轨迹里该格的最后写站（观测%s 复算%s）" % (w["ip"], tab[z])] += 1
                if w["ip"] not in stations_for(z):
                    k4["K4d2.写站不在该格静态写站表（%s→%s）" % (zt(z), w["ip"])] += 1
                row_want = ev["s1a"] if need==6 else ev["s19"]
                same = (w["s1b"] == row_want)
                relate[role]["同行($1B=%d==$1%s)" % (w["s1b"], "A" if need==6 else "9") if same
                             else "他行($1B=%d≠$1%s=%d)" % (w["s1b"], "A" if need==6 else "9", row_want)] += 1
                okrole[role] = same and fresh_ok(ev, w)
            else:
                okrole[role] = False
        n = naming[ev["path"]]; n["比较次数"] += 1
        aA = [okrole.get("al"), okrole[ "ah"]]
        aB = [okrole.get("bl"), okrole.get("bh")]
        aT = [okrole.get("tp"), okrole.get("tn")]
        if all(x is not False for x in aA): n["A 侧同行"] += 1
        if all(x is True for x in aA): n["A 侧同行且同迭代"] += 1
        if all(x is not False for x in aB): n["B 侧同行"] += 1
        if all(x is not False for x in aT if x is not None): n["阈值格同行"] += 1
        if all(x is not False for x in aA+aB) and all(x is not False for x in aT if x is not None):
            n["A∧B∧阈值 全同行（可命名「槽$1A 的记录 vs 槽$19 的记录」）"] += 1
    L("### [K1] 比较现场写手反解失败＝%d（必须 0）" % k1)
    L("### [K3] 写后读值失配＝%s" % (dict(k3) or "全零"))
    L("### [K4] 血缘反例＝%s" % (dict(k4) or "全零") + "（K4d 比对次数＝%d）" % k4d_n)
    for role in ("al","ah","bl","bh","tp","tn"):
        L("  %s 最后写者类别＝%s" % (role, dict(rolecls[role])))
        L("     新鲜度（相对内环迭代）＝%s" % (dict(fresh[role]),))
        L("     写手行指针 vs 本次槽对＝%s" % (dict(relate[role]),))
    if lineage_bad[:5]: L("  血缘反例样本＝%s" % lineage_bad[:5])
    if never[:5]: L("  窗口内从未被写过的格事件（按帧看是否只在开局）＝%d 例，样本＝%s" % (len(never), never[:5]))
    L("### [K8] 三段能否命名「谁与谁的距离」（A 侧＝槽 $1A 的记录 / B 侧＝槽 $19 的记录）")
    for path in ("s0c1","s0c2","s1c1","s1c2","s2ca","s2cb"):
        L("  %s ＝%s" % (path, dict(naming[path]) or "{}"))
    TOT["K1"] += k1; TOT["K3"] += sum(k3.values()); TOT["K4"] += sum(k4.values())
    return naming

def fresh_ok(ev, w):
    return w.get("iter") is not None and ev["iter"] == w["iter"]

def gates(R, TOT):
    """[G] 快照写者类别、[D] 判定与阈值口径。"""
    byT = R["byT"]
    gsum = collections.Counter(); gside = collections.defaultdict(collections.Counter)
    gcell = collections.defaultdict(collections.Counter); gcell23 = collections.defaultdict(collections.Counter)
    for ev in byT["G"]:
        for k, v in (ev.get("snap") or {}).items():
            z = int(k.replace("$",""),16); kind = writer_kind(v.get("w"))
            gsum[kind] += 1; gside[SIDE(z)][kind] += 1; gcell[z][kind] += 1
            if 0x23 <= z <= 0x28: gcell23[k][kind] += 1
    L("  [G] 闸门调用时 24 格最后写者类别总计＝%s" % dict(gsum))
    L("       A 侧(X=6)＝%s ｜ B 侧(X=0)＝%s" % (dict(gside[6]), dict(gside[0])))
    L("  [G6 勘正] $23–$28 六格最后写者类别（P5b34 说这六格只有装载臂一个写者）＝")
    for k in ("$23","$24","$25","$26","$27","$28"):
        L("       %s ＝%s" % (k, dict(gcell23[k])))
    hit = collections.Counter(); nd = collections.Counter(); nc = collections.Counter(); thrchk = collections.Counter()
    for ev in byT["D"]:
        nd[ev["path"]] += 1
        hit["%s.%s" % (ev["path"], "命中" if (ev["dhi"]==0 and ev["cflag"]==0) else "未命中")] += 1
        exp = ev["s1c"] if ev["thrAddr"]=="$1c" else ev["s1b"]
        thrchk["%s.%s" % (ev["thrAddr"], "等" if ev["thr"]==exp else "不等")] += 1
    for ev in byT["C"]: nc[ev["path"]] += 1
    L("  [D] 判定事件逐路 命中/未命中（口径＝高字节==0 ∧ C=0）＝%s" % dict(hit))
    L("  [D] 阈值寄存器口径（阈值应等于事件快照里的 $1C／$1B）＝%s" % dict(thrchk))
    L("  [C]↔[D] 逐路计数（装载址跑了但判定没跑＝路径中途短路，差额须能指到具体短路指令）＝%s"
      % {p: (nc[p], nd[p], nc[p]-nd[p]) for p in ("s0c1","s0c2","s1c1","s1c2","s2ca","s2cb")})
    # ── K9 短路指令裁决 ─────────────────────────────────────────────────────
    # 六路判定尾段同构（本批用 SS.dec/SS.P 逐字节读 ROM，址见 SHORT 表）：
    #     lda $2a / bne OUT / lda $29 / cmp 阈值     ⇒ 判定没跑的唯一可能＝归一后高字节≠0
    # 差的机器口径（由 D 事件自带的 $29/$2A 反推校准）：
    #     ① 两条 SBC 得的是**模 65536 的差** d＝(A−B) mod $10000，不是带符号真差；
    #     ② `bpl` 用高字节 bit7 当符号位 ⇒ d ≥ $8000 时走 jsr $b344 取二补并改用负阈值格；
    #     ③ 于是「判定跑过」⇔ 归一后 d ≤ $FF。⇒ 硬判据：逐路把每条 C 与其后同路第一条 D
    #        配对，「归一后高字节==0」与「有 D」必须互为充要。
    # 首版这里写成 abs(A−B)，把 A=$FFFF/B=$0008 这类**回绕相邻**当成相距 65527，造出 19 例假反例。
    evs = R["evs"]; k9 = collections.Counter(); k9n = 0; k9neg = collections.Counter()
    def d16(e, sp):
        g = lambda z: e["cells"][zt(z)]["v"]
        d = ((g(sp["ah"])*256 + g(sp["al"])) - (g(sp["bh"])*256 + g(sp["bl"]))) & 0xffff
        if d & 0x8000: k9neg[sp["id"]] += 1          # 负阈值分支（jsr $b344 取二补）
        return (0x10000 - d) & 0xffff if d & 0x8000 else d
    def k9close(c, spec, got):   # got＝是否真的等到了判定事件
        hi = d16(c, spec) >> 8
        if got and hi == 0: k9["判定跑了 ∧ 归一后< $100（正常）"] += 1
        elif got: k9["判定跑了 ∧ 归一后≥$100（异常）"] += 1
        elif hi: k9["判定没跑 ∧ 归一后≥$100（＝bne 跳出，正常）"] += 1
        else: k9["判定没跑 ∧ 归一后<$100（异常）"] += 1
    for path, spec in PATHS.items():
        spec = dict(spec); spec["id"] = path
        pend = None
        for e in sorted([x for x in evs if x["t"] in ("C", "D") and x["path"] == path], key=lambda x: x["s"]):
            if e["t"] == "C":
                if pend is not None: k9close(pend, spec, False)
                pend = e
            elif pend is None: k9["判定没有对应的装载（异常）"] += 1
            else: k9close(pend, spec, True); pend = None
        if pend is not None: k9close(pend, spec, False)
    k9n = sum(v for k, v in k9.items() if "对应的装载" not in k)
    k9bad = {k: v for k, v in k9.items() if "异常" in k}
    L("  [K9] 短路判据（六路同构 lda $2a/bne OUT/lda $29/cmp；三段出口 OUT＝%s）"
      % "/".join(hex5(z) for z in (SHORT["s0c1"][1], SHORT["s1c1"][1], SHORT["s2ca"][1])))
    L("       C↔D 配对数＝%d 结果＝%s" % (k9n, dict(k9)))
    L("       反例＝%s（＝[C]↔[D] 的差额全部指到 %s 这一条 bne）"
      % (dict(k9bad) or "全零", "/".join(hex5(v[0]) for v in SHORT.values())))
    L("       （信息项）差值 bit7 置位＝走 jsr $b344 取二补＋改用负阈值格的装载数＝%s"
      "（差按模 65536 计 ⇒ A=$FFFF/B=$0008 算相距 9，是回绕相邻不是相距 65527）" % (dict(k9neg) or "全零"))
    TOT["K9"] += sum(k9bad.values())
    TOT["G"] += len(byT["G"])

def cross(R, args, jf, TOT):
    """K6 与 P5b34 互校；K7 与 P5b35 互校。"""
    evs = R["evs"]; byT = R["byT"]
    def ms(rows, key): return collections.Counter(tuple(key(e)) for e in rows)
    if args.p5b34:
        other = pick(args.p5b34, jf)
        pe = [json.loads(x) for x in open(other, encoding="utf-8") if x.strip()]
        gt_o = [e for e in pe if e["t"]=="GT"]; gt_m = byT["G"]
        seq_o = [(e["lap"],e["s19"],e["s1a"],e["v04"],e["v05"]) for e in gt_o]
        seq_m = [(e["lap"],e["s19"],e["s1a"],e["v04"],e["v05"]) for e in gt_m]
        fr_o = ms(gt_o, lambda e:(e["f"],e["s19"],e["s1a"])); fr_m = ms(gt_m, lambda e:(e["f"],e["s19"],e["s1a"]))
        L("### [K6] 与 P5b34 %s 互校" % other.split("/")[-1])
        L("  [G]↔[GT] 条数＝%d/%d ｜ 按事件序号对齐的 (lap,$19,$1A,$04,$05) 序列%s"
          % (len(gt_m), len(gt_o), "完全相同" if seq_m==seq_o else "不同（首个差异位置＝%d）" %
             next(i for i,(a,b) in enumerate(zip(seq_m,seq_o)) if a!=b)))
        L("  [G]↔[GT] 逐帧多重集 双向缺失＝%d / %d（差 1 帧＝同一调用跨 VBlank 的归属口径，不是漏采）"
          % (sum((fr_m-fr_o).values()), sum((fr_o-fr_m).values())))
        cl_o = [e for e in pe if e["t"]=="CL"]; e_m = byT["E"]
        s_o = [(e["lap"],e["s19"],e["s1a"],e["v05"]) for e in cl_o]; s_m = [(e["lap"],e["s19"],e["s1a"],e["v05"]) for e in e_m]
        fo = ms(cl_o, lambda e:(e["f"],e["s19"],e["s1a"])); fm = ms(e_m, lambda e:(e["f"],e["s19"],e["s1a"]))
        L("  [E]↔[CL] 条数＝%d/%d ｜ 序号对齐序列%s ｜ 逐帧多重集双向缺失＝%d / %d"
          % (len(e_m), len(cl_o), "完全相同" if s_m==s_o else "不同", sum((fm-fo).values()), sum((fo-fm).values())))
        TOT["K6"] += sum((fr_m-fr_o).values())+sum((fr_o-fr_m).values())+sum((fm-fo).values())+sum((fo-fm).values())
        TOT["K6seq"] += 0 if (seq_m==seq_o and s_m==s_o) else 1
    if args.p5b35:
        other = pick(args.p5b35, jf)
        pe = [json.loads(x) for x in open(other, encoding="utf-8") if x.strip()]
        P = sorted(byT["P"], key=lambda e: e["s"]); Rr = byT["R"]
        sites = {t: sorted([e for e in pe if e["t"] == t], key=lambda e: e["s"]) for t in ("PC1", "PC2", "PC3")}
        allp = sorted(sites["PC1"] + sites["PC2"] + sites["PC3"], key=lambda e: e["s"])
        def ms(rows, key): return collections.Counter(tuple(key(e)) for e in rows)
        L("### [K7] 与 P5b35 %s 互校（指针门三站）" % other.split("/")[-1])
        L("  指针门调用 P＝%d ↔ PC1+PC2+PC3＝%d+%d+%d＝%d 站点恒等%s"
          % (len(P), len(sites["PC1"]), len(sites["PC2"]), len(sites["PC3"]), len(allp),
             "成立" if len(P) == len(allp) else "不成立"))
        TOT["K7id"] += 0 if len(P) == len(allp) else 1
        if len(P) != len(allp): return
        # ① 两套挂钩各自的事件序号（s 是各自的顺序计数）⇒ 第 k 次调用必须现场相同。
        #    硬口径用 lap，不用帧：本工具的 P 在**闸门返回时**盖章（日志里带 spPost/pcPost），
        #    P5b35 的 PC* 在**调用站入口**盖章；一条链跨过帧边界时两个戳必然差 1 帧。
        #    lap 是在 ph$10000+$ed88 上递增的帧边界计数，两套工具口径完全一致 ⇒ 硬校验。
        KEY = lambda e: (e["lap"], e["s19"], e["s1a"], e["s1b"], e["s1c"], e["v04"])
        seqP = [KEY(e) for e in P]; seqS = [KEY(e) for e in allp]
        dif = [i for i, (a, b) in enumerate(zip(seqP, seqS)) if a != b]
        L("  按调用序号对齐的 (lap,$19,$1A,$1B,$1C,$04) 序列%s"
          % ("逐条相同" if not dif else "有 %d 处不同，首个＝序号 %d：%s vs %s" % (len(dif), dif[0], seqP[dif[0]], seqS[dif[0]])))
        TOT["K7seq"] += len(dif)
        # ①b 帧戳差：返回戳 ≥ 入口戳，且一条链最多跨一个帧边界 ⇒ 只允许 0 或 +1
        dfc = collections.Counter(a["f"] - b["f"] for a, b in zip(P, allp))
        badf = sum(v for k, v in dfc.items() if k not in (0, 1))
        L("  帧戳差 Δf(本工具−P5b35) 分布＝%s ｜ 非法（<0 或 >1）＝%d" % (dict(dfc), badf))
        TOT["K7f"] += badf
        # ①c Δf=1 的直接见证：该 P 的跨度（本 P 的 s 到下一条 P 的 s）里确有中断/帧末事件
        order = sorted(evs, key=lambda x: x["s"]); pos = {e["s"]: i for i, e in enumerate(order)}
        pseq = [e["s"] for e in P]
        wit = 0; nowit = 0
        for a, b in zip(P, allp):
            if a["f"] == b["f"]: continue
            i = bisect.bisect_right(pseq, a["s"])
            hi = order[pos[pseq[i]]]["s"] if i < len(pseq) else 10 ** 9
            nested = [order[k] for k in range(pos[a["s"]] + 1, pos[hi])]
            if any(x["t"] == "INT" for x in nested): wit += 1
            else: nowit += 1
        L("  Δf≠0 的调用中，跨度内确有中断/帧末事件（跨帧直接见证）＝%d，无＝%d（口径差异，非漏采）" % (wit, nowit))
        # ② 逐 lap 多重集（硬）＋ 逐帧多重集（信息项：帧戳口径见 ①/①b）
        lP = ms(P, lambda e: (e["lap"], e["s19"], e["s1a"], e["s1b"], e["s1c"]))
        lS = ms(allp, lambda e: (e["lap"], e["s19"], e["s1a"], e["s1b"], e["s1c"]))
        L("  逐 lap(lap,$19,$1A,$1B,$1C)多重集 双向缺失＝%d / %d" % (sum((lP-lS).values()), sum((lS-lP).values())))
        TOT["K7"] += sum((lP-lS).values()) + sum((lS-lP).values())
        fP = ms(P, lambda e: (e["f"], e["s19"], e["s1a"], e["s1b"], e["s1c"]))
        fS = ms(allp, lambda e: (e["f"], e["s19"], e["s1a"], e["s1b"], e["s1c"]))
        L("  （信息项）逐帧(帧,$19,$1A,$1B,$1C)多重集 双向缺失＝%d / %d（＝Δf≠0 的调用数，帧戳口径不同所致）"
          % (sum((fP-fS).values()), sum((fS-fP).values())))
        # ③ P→R 配对：本工具自己的事件流走一遍，看每条 P 之后、下一条 P 之前有没有等到 R
        #    ⇒ 逐站空记录早退数（直接观测，不是减法）＋站点↔侧别交叉表
        typename = {}
        for i, e in enumerate(P): typename[e["s"]] = allp[i]["t"]
        pend = None; siteEmpty = collections.Counter(); siteX = collections.defaultdict(collections.Counter)
        RbyP = {}; orphan = 0
        for e in sorted([x for x in evs if x["t"] in ("P", "R")], key=lambda x: x["s"]):
            if e["t"] == "P":
                if pend is not None: siteEmpty[typename[pend]] += 1
                pend = e["s"]
            else:
                if pend is None: orphan += 1
                else: siteX[typename[pend]][e["X"]] += 1; RbyP[pend] = e; pend = None
        if pend is not None: siteEmpty[typename[pend]] += 1
        L("  P→R 配对（按 s 走）：逐站空退（直接观测）＝%s ｜ 站点×落格侧别＝%s ｜ 没有 P 对应的 R＝%d"
          % (dict(siteEmpty), {k: dict(v) for k, v in siteX.items()}, orphan))
        TOT["K7o"] += orphan
        # 站点×侧别：不变式是**机理式**的「落格侧别＝本次调用的 $1C」（扫描环常数只取 0/6，
        # ph$0ad32 写 0、ph$0ad64 写 6），不是「某站固定某一侧」的手写对照表——
        # 第三站 PC3 各盘恰好 1 例、$1C=0，手写表会把它误判成越界。
        bad_side = sum(1 for e in P if RbyP.get(e["s"]) is not None and RbyP[e["s"]]["X"] != e["s1c"])
        TOT["K7x"] += bad_side
        L("  侧别不变式（落格侧别 X ＝ 本次调用 $1C）违反＝%d ｜ PC3 现场 $1C＝%s"
          % (bad_side, sorted(set(e["s1c"] for e in sites["PC3"]))))
        derived = {t: len(sites[t]) - sum(siteX[t].values()) for t in ("PC1", "PC2", "PC3")}
        # siteEmpty 只记发生过空退的站（Counter 不产生 0 值键）⇒ 必须按站补 0 再比
        obs_empty = {t: siteEmpty.get(t, 0) for t in ("PC1", "PC2", "PC3")}
        empty = sum(siteEmpty.values())
        same_empty = all(derived[t] == obs_empty[t] and derived[t] >= 0 for t in ("PC1", "PC2", "PC3"))
        L("  恒等：R＝%d ＝ P−空退 %d %s ｜ 逐站减法派生空退＝%s ｜ 逐站直接观测空退＝%s ｜ 逐项相同且非负%s"
          % (len(Rr), len(P)-empty, "成立" if len(Rr) == len(P)-empty else "不成立", derived,
             obs_empty, "成立" if same_empty else "不成立"))
        TOT["K7neg"] += sum(1 for v in derived.values() if v < 0)
        TOT["K7e"] += 0 if (len(Rr) == len(P)-empty and same_empty) else 1

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("jsonl", nargs="+")
    ap.add_argument("--static", default="evidence/p5b36_static.txt")
    ap.add_argument("--p5b34", nargs="*", default=[])
    ap.add_argument("--p5b35", nargs="*", default=[])
    args = ap.parse_args()
    raw_hex = None
    for line in open(args.static, encoding="utf-8"):
        if line.strip().startswith("RAWHEX"): raw_hex = line.strip().split()[1:]; break
    if not raw_hex: L("✗ 静态层缺 RAWHEX"); sys.exit(1)
    RAW_BASE = 0x0b3d8; ENTRY = 0x0b40c
    hexstr = "".join(raw_hex)
    if len(hexstr) % 2: L("✗ RAWHEX 长度为奇数＝%d" % len(hexstr)); sys.exit(1)
    raw = [int(hexstr[i:i+2], 16) for i in range(0, len(hexstr), 2)]
    L("# P5b36 距离比较操作数最后写者 独立复算（python 自带 6502 解码，不 import JS）")
    L("# record8 代码窗口 ph$%05x–ph$%05x 共 %d 字节；装载臂 span＝%s–%s；输入 jsonl＝%s"
      % (RAW_BASE, RAW_BASE+len(raw)-1, len(raw), hex5(SPAN_ARM[0]), hex5(SPAN_ARM[1]), ", ".join(args.jsonl)))
    L("")
    TOT = collections.Counter()
    for jf in args.jsonl:
        R = analyse(jf, args, RAW_BASE, raw, ENTRY, TOT)
        TOT["R"] += len(R["byT"]["R"]); TOT["A"] += len(R["byT"]["A"])
        TOT["K2"] += sum(R["bad"].values()); TOT["K2U"] += len(R["unknowns"])
        TOT["K5"] += sum(R["armBad"].values())
        attribute(R, TOT); gates(R, TOT); cross(R, args, jf, TOT)
    L("")
    L("## ══ 总计（各盘合计）硬校验汇总")
    L("  R=%d A=%d G=%d" % (TOT["R"], TOT["A"], TOT["G"]))
    L("  K1 反解失败=%d  K2 record8 复算反例=%d（未知读 %d）  K3 写后读失配=%d  K4 血缘反例=%d  K5 装载臂反例=%d"
      % (TOT["K1"], TOT["K2"], TOT["K2U"], TOT["K3"], TOT["K4"], TOT["K5"]))
    L("  K6 与 P5b34 多重集缺失=%d 序列不一致盘数=%d ｜ K7 与 P5b35 逐lap缺失=%d 调用现场序列不同=%d"
      " 站点计数恒等不成立=%d R=P−空退/逐站派生不成立=%d 侧别不变式(X=$1C)违反=%d 帧戳差非法=%d"
      " 逐站空退为负=%d 无 P 对应的 R=%d"
      % (TOT["K6"], TOT["K6seq"], TOT["K7"], TOT["K7seq"], TOT["K7id"], TOT["K7e"],
         TOT["K7x"], TOT["K7f"], TOT["K7neg"], TOT["K7o"]))
    L("  K9 短路判据反例=%d" % TOT["K9"])
    zero = not (TOT["K1"] or TOT["K2"] or TOT["K2U"] or TOT["K3"] or TOT["K4"] or TOT["K5"]
                or TOT["K6"] or TOT["K6seq"] or TOT["K7"] or TOT["K7seq"] or TOT["K7id"]
                or TOT["K7e"] or TOT["K7x"] or TOT["K7f"] or TOT["K7neg"] or TOT["K7o"]
                or TOT["K9"])
    L("  结论＝%s" % ("全部反例为零 ⇒ 本层可裁" if zero else "**存在反例，先查量具**"))

if __name__ == "__main__": main()
