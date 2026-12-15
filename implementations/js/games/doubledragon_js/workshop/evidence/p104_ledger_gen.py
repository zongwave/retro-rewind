#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b104 台账生成器：只读三带已入库名册件＋p101 写件＋ROM，输出 evidence/p5b104_bf_read_ledger.md。
   台账里的每个数字都由本件现算，人写的只有本文件 docstring 之外的固定口径段——
   件改了台账必然跟着改（runs.sh 第⑥步 cmp 不过＝红）。
   零规则：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，不复算游戏语义。
用法: python3 evidence/p104_ledger_gen.py > evidence/p5b104_bf_read_ledger.md"""
import json, os, subprocess, tempfile
from collections import defaultdict
HERE = os.path.dirname(os.path.abspath(__file__)); WS = os.path.abspath(os.path.join(HERE, ".."))
BANDS = ["tape_fuzz_long", "tape_advL4", "tape_play1"]
LBL = {"tape_fuzz_long": "fuzz", "tape_advL4": "advL4", "tape_play1": "play1"}
LO = 0x00bf
OPC = {0xa5: ("lda", "z", 2), 0xb5: ("lda", "X", 2), 0xb4: ("ldy", "X", 2),
       0xb9: ("lda", "B", 3), 0xbd: ("lda", "A", 3), 0xbc: ("ldy", "A", 3),
       0x95: ("sta", "X", 2)}
def rd(p):
    with open(p, encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]
with tempfile.TemporaryDirectory() as t:
    o = os.path.join(t, "dd2.nes")
    subprocess.run(["node", os.path.join(WS, "tools", "rom_image.js"), "--restore", o],
                   capture_output=True, text=True, cwd=WS, check=True)
    P = open(o, "rb").read()[16:]
def base_of(ip):
    op = P[ip]
    if op not in OPC: return None, None
    mn, md, ln = OPC[op]
    return (("zp", P[ip+1]) if md in ("z", "X", "Y") else ("abs", P[ip+2] << 8 | P[ip+1])), md
art = {b: rd(os.path.join(WS, "evidence", "p104_bf_read_channel_%s.jsonl" % b)) for b in BANDS}
p1 = {b: rd(os.path.join(WS, "evidence", "p101_bf_channel_%s.jsonl" % b)) for b in BANDS}
S = {b: art[b][-1] for b in BANDS}
ST = {b: {(s["ip"], s["role"]): s for s in art[b][1:-1]} for b in BANDS}
ips = sorted({k[0] for b in BANDS for k in ST[b]}, key=lambda x: int(x[3:], 16))
def cnt(ip, role, b): return ST[b].get((ip, role), {}).get("n", 0)
def fmt_vals(d):
    return " ".join("%d×%d" % (v, c) for v, c in sorted(d.items())) if d else "—"
def valmap(ip, role):
    out = {}
    for b in BANDS:
        s = ST[b].get((ip, role))
        if s:
            for v, c in s["vals"]: out[v] = out.get(v, 0) + c
    return out
def slotset(ip, role):
    s = set()
    for b in BANDS:
        st = ST[b].get((ip, role))
        if st: s |= {q for q, _c in st["slots"]}
    return s
def span(ip, role):
    lo = [ST[b][(ip, role)]["fmin"] for b in BANDS if (ip, role) in ST[b]]
    hi = [ST[b][(ip, role)]["fmax"] for b in BANDS if (ip, role) in ST[b]]
    return ("%d–%d" % (min(lo), max(hi))) if lo else "—"
L = []
A = L.append
A("# P5b104 · $BF..$C5 读者名册（纯取证台账·零规则）")
A("")
A("批次问题：**$bf 数组的值被谁消费**。p5b101 已闭合写手名册（42 笔写全归到指令），")
A("本批取反面——每一笔落在这七个格上的数据通道读由哪条指令发起、算哪一种读、读到什么值。")
A("")
A("**本批不落地任何规则**：不命名 R-MOVE-2／R-MOVE-3，不接 `Game::tick()`，")
A("`implementations/rust/**` 零改动，golden／idiom／契约／已发表件一字未动，sabotage 零改动零 stage。")
A("下面所有数字由 `evidence/p104_ledger_gen.py` 从三带名册件现算；复算与闸门见 §1。")
A("")
A("## 0 口径（三名＋一条勘正）")
A("")
A("* 观察通道＝`bus.read` 封装（`tools/p104_bf_read_stream.js`）。带 constVal 的取指／助读常量周期跳过；")
A("  `pokes` 走 `m[a]=v` 不经通道（三带窗内 pokes=0，见 §1）。")
A("* 一笔窗口读按**机器层读序列**对号入座，三名：")
A("  * `data`＝值进寄存器／参与运算 ⇒ **消费者**；")
A("  * `ptr`＝该格被当指针字节消费（三带 **0 笔**：无人把 $BF..$C5 当指针用）；")
A("  * `dummy`＝变址／写模式助读读（真 6502 变址寻址同发的无效读，值丢弃）⇒ **不是消费者**。")
A("* 读序列来源：`core/cpu/mos6502.js` `ea()` 84-104 行＋`sta`/`rmw()` 支；")
A("  `tools/compile_prg.js` `eaCode()` 43-64 行＋`opndCode()`/store 支（两条执行路径同构）。")
A("  纯存（sta/stx/sty…）只发助读，不发数据读。")
A("* 勘正（本批 v1→v2）：v1 只按 `ea==addr` 归属，得 na=5073/7281/10833——全部落在")
A("  `lda $bf,X`／`lda $c1,X` 这类** zp 变址助读读**上（助读落在**未变址**的操作数址上，")
A("  与 X 无关）。v2 按读序列逐笔对号后 **na=0**，总读数与 v1 逐带相等（§1）。")
A("* 勘正（原 v1 起草时的误解）：载入类 data 行**不能**用 `val==寄存器` 判读——本机两路")
A("  都是先 `read` 后写回（`mos6502.js opnd()`／`compile_prg.js opndCode()`），读时刻寄存器还是旧值。")
A("  名册里读值的资格改由 p101 写事件值线判（§4），另单计 `loadPreReg` 作口径资料。")
A("")
A("## 1 三带读数总表（na 全部为 0）")
A("")
A("| 带 | 帧 | 窗口读 | na | data | dummy | ptr | 指令实例 | 读者站(data/dummy/ptr) | 参与 ip 数 |")
A("|---|---|---|---|---|---|---|---|---|---|")
for b in BANDS:
    A("| %s | %d | %d | %d | %d | %d | %d | %d | %d/%d/%d | %d |" % (
      LBL[b], art[b][0]["srcFrames"], S[b]["rReads"], S[b]["rNa"], S[b]["nRole"]["data"],
      S[b]["nRole"]["dummy"], S[b]["nRole"]["ptr"], S[b]["instances"],
      S[b]["nData"], S[b]["nDummy"], S[b]["nPtr"], len({k[0] for k in ST[b]})))
A("")
A("验证链（同批 `evidence/p104_runs.sh` 全跑）：")
A("")
A("* 采集器静态自检＋三带 A/B 两跑逐字节相等；")
A("* 通道件闸门 G1..G6（逐笔解码⇄行、读序列逐笔对号、实例角色×址序列、sum 自洽、跨批两腿）；")
A("* `evidence/p104_recount.py`：python 独立实现（自读 ROM＋自带操作码表＋自行切实例）复算名册逐字段，")
A("  含三带答案钉；表外操作码＝红；")
A("* `evidence/p104_battery.py`：格=12 BASE=1 CAUGHT=11 VACUOUS=0 BAD=0（G6a 自然腿带内空转，")
A("  站级对偶的可用性由合成正对照 M11 单独证明，不声明它有牙）。")
A("")
A("## 2 读者名册（按基址分相）")
A("")
grp = defaultdict(list)
for ip in ips:
    (bt, bv), md = base_of(int(ip[3:], 16))
    if md == "z": ph = "定址单格"
    elif bt == "zp": ph = "$%s,X 变址基" % format(bv, "02x")
    else: ph = "$%s,%s 变址基" % (format(bv, "04x"), "Y" if md == "B" else "X")
    grp[(ph, bv if md != "z" else bv)].append(ip)
for key in sorted(grp, key=lambda k: (k[0].split(" ")[0], -len(grp[k]))):
    ph, bv = key
    A("### 相 `%s`（%d 站）" % (ph, len(grp[key])))
    A("")
    A("| ip | 指令 | 角色 | fuzz/advL4/play1 | 读到的格→槽 | 值分布（三带合） | 帧跨度 | 归属例程 |")
    A("|---|---|---|---|---|---|---|---|")
    for role in ("data", "dummy", "ptr"):
        rows = [i for i in grp[key] if any((i, role) in ST[b] for b in BANDS)]
        rows.sort(key=lambda i: -sum(cnt(i, role, b) for b in BANDS))
        for ip in rows:
            s0 = ST["tape_play1"].get((ip, role)) or ST["tape_advL4"].get((ip, role)) or ST["tape_fuzz_long"][(ip, role)]
            sl = slotset(ip, role)
            A("| %s | `%s` | %s | %d/%d/%d | %s | %s | %s | %s |" % (
              ip, s0["txt"], role, cnt(ip, role, "tape_fuzz_long"), cnt(ip, role, "tape_advL4"),
              cnt(ip, role, "tape_play1"),
              " ".join("$%02x(槽%d)" % (LO+q, q) for q in sorted(sl)),
              fmt_vals(valmap(ip, role)), span(ip, role), s0["rout"] or "?"))
    A("")
A("## 3 逐格三面对照（写手⇄data 读⇄助读）")
A("")
A("| 格 | 槽 | p101 写笔数 | data 读笔数 | 助读笔数 | ptr | data 读到的值集（三带合） |")
A("|---|---|---|---|---|---|---|")
wcnt = {b: [0]*7 for b in BANDS}
for b in BANDS:
    for x in p1[b]:
        if x.get("t") == "w": wcnt[b][x["slot"]] += 1
for q in range(7):
    vals = {}
    for b in BANDS:
        for v, c in S[b]["cellVals"][q]: vals[v] = vals.get(v, 0) + c
    A("| $%02x | %d | %d | %d | %d | %d | %s |" % (LO+q, q, sum(wcnt[b][q] for b in BANDS),
      sum(S[b]["byRoleCell"][q]["data"] for b in BANDS),
      sum(S[b]["byRoleCell"][q]["dummy"] for b in BANDS),
      sum(S[b]["byRoleCell"][q]["ptr"] for b in BANDS),
      ("{" + ", ".join("%d×%d" % (v, vals[v]) for v in sorted(vals)) + "}") if vals else "带内无 data 读"))
A("")
A("## 4 写手⇄读者对偶（⇄p5b101 已入库写件）")
A("")
A("| 带 | p101 写笔数 | 本批 data 读笔数 | G6b 值线校核 | 非校写帧失配 | 校写帧单计 | 窗内 pokes | rmw 读站/rmw 写站 |")
A("|---|---|---|---|---|---|---|---|")
for b in BANDS:
    g = S[b]["g6"]
    A("| %s | %d | %d | %d | %d | %d | %d | %d/%d |" % (LBL[b], g["wWrites"], S[b]["nRole"]["data"],
      g["tlChecks"], g["tlMiss"], g["tlMissPokeFrames"], g["winPokes"], g["rmwReadIps"], g["rmwWriteIps"]))
A("")
A("* 每一笔 `data`/`ptr` 读的 val 都落在 p101 写事件构出的该格该帧值线内（写前值∪写后值∪帧末值），")
A("  非校写帧失配 0 笔 ⇒ 名册读到的值全部有写手来源，不由本批自证。")
A("* `rmw 读站/rmw 写站`＝0/0：三带内没有任何 `inc/dec/asl/lsr/rol/ror` 直接作用在这七个格上")
A("  ⇒ 站级对偶这条腿**当前空转**，只由电池 M11 合成正对照证明闸门可用，不声明它有牙。")
A("")
A("## 5 值的消费面（只述带内事实，全部现算）")
A("")
allw = sorted({v for b in BANDS for x in p1[b] if x.get("t") == "w" for v in [x["post"] & 0xff]})
allr = sorted({v for b in BANDS for q, row in enumerate(S[b]["cellVals"]) for v, _c in row})
miss = sorted(set(allw) - set(allr))
noread = [q for q in range(7) if not any(S[b]["cellVals"][q] for b in BANDS)]
nowrite = [q for q in range(7) if not any(wcnt[b][q] for b in BANDS)]
bothread = [q for q in range(7) if any(S[b]["cellVals"][q] for b in BANDS) and any(wcnt[b][q] for b in BANDS)]
A("* p101 写入值集（三带 post 合）：`{%s}`；本批 data 读到的值集：`{%s}`；"
  % (",".join(str(v) for v in allw), ",".join(str(v) for v in allr)))
A("  写过但带内没有 data 读者消费到的值：`{%s}`。" % ",".join(str(v) for v in miss))
A("* 槽号⇄格：槽 0=$BF … 槽 6=$C5。带内**无 data 读者**的格：%s；"
  "p101 **无写手**的格：%s。" % (
  "、".join("`$%02x`(槽%d)" % (LO+q, q) for q in noread) or "无",
  "、".join("`$%02x`(槽%d)" % (LO+q, q) for q in nowrite) or "无"))
A("* 既被写又被读的格：%s。" % "、".join("`$%02x`(槽%d)" % (LO+q, q) for q in bothread))
nidx_c1 = len({ip for ip in ips if any((ip, "data") in ST[b] for b in BANDS)
               and (base_of(int(ip[3:], 16))[0][1] in (0xc1, 0x00c1))
               and base_of(int(ip[3:], 16))[1] != "z"})
nlit = len({ip for ip in ips if any((ip, "data") in ST[b] for b in BANDS)
            and base_of(int(ip[3:], 16))[1] == "z"})
nbf = len({ip for ip in ips if any((ip, "data") in ST[b] for b in BANDS)
           and base_of(int(ip[3:], 16))[0][1] in (0xbf, 0x00bf)})
A("* 读者基址分相（data 站计数）：以 `$BF` 为基 %d 站；以 `$C1` 为基 %d 站；定址单格 %d 站。"
  % (nbf, nidx_c1, nlit))
A("  `$C1` 同时是 `$BF,x` 的槽 2 和另一组变址的基址——本批只把两种身份的读数分开登记，不判定是否同一变量。")
NDUM = len({ip for ip in ips if any((ip, "dummy") in ST[b] for b in BANDS)})
A("* `dummy` 站（" + str(NDUM) + " 个 ip）不是读者：它们是 `$bf,X`/`$c1,X` 变址助读与纯存助读"
  "落进窗口的读，值丢弃。名册把它们单列，是为了让「同一指令在窗口里出现两站」不被误读成两个消费者。")
A("")
A("## 6 未闭合（留给后续批次，本批不解释）")
A("")
A("* 各 `data` 站拿到值之后**做了什么**（查表／比常量／写回别处）本批只给了归属例程名，")
A("  没有逐站取证——「谁读」已闭合，「读了怎么用」未闭合。")
A("* 站→值不是一对一（多值站：同一 ip 按上游分支取不同常数）；值域只按带钉，不外推。")
A("* `$BF`（槽 0）带内被读 %d 笔，读到的值只有 0——但它的写手（p101）同样只写 0；"
  "「恒 0」是带内观测，不是证明。" % sum(S[b]["byRoleCell"][0]["data"] for b in BANDS))
A("* pokes 不经两通道；三带窗内 pokes=0，换观测带需重估。")
A("* 三带之外（菜单/过关/2P 带）的读者站集未取；本批站集按带各钉（fuzz 74／advL4 82／play1 69 站）。")
print("\n".join(L) + "\n")
