#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b69 变异电池：给「事件流账本／括号闭合栈式重放／派发目标＝ROM 表字节／跨批口径恒等／
窗口与 ambient 归属独立复算／向量通道分档／计数恒等与机器判据／绝对读数钉档」八层判据装牙齿。
每条变异只改一份输入（pin 或 jsonl），跑证人，看指定判据是否变红。
分类：BASE 基线全绿／CAUGHT 红恰好落在指定判据／RED 有红但不是（只）指定判据（判读要写）／
      REGISTER 只登记不计数／VACUOUS 变异没改变任何输入（须机械证人）／BAD 预期外。
★归因口径：证人每条报错串都以判据标签开头，这里解析 FAIL= 行后按串首标签归因（不靠子串搜索）。
★连带口径：I／J 是「已发表读数钉档」层，任何改动了带 0 已发表读数（含事件流推导出的 ambient 帧差直方图
  与派发标签档）的变异都会**同时**红在业务判据与 I／J 上。这不是判据不干净，是钉档网故意做成兜底网，
  所以这些条目的 want 里显式带上 I／J，并在名字后面写清哪一格被连带。CAUGHT 的口径始终是
  「红的判据集合与指定集合完全相等」，不是「指定判据至少红了一条」——少一条也算 BAD。
★样本口径（P5b44 rolskip 教训的延续）：变异挑的样本必须落在判据的射程里。M06 首版挑第一条 depth=0
  的派发，那条窗口里没有发布窗内写事件 ⇒ E★ 无从比对，只剩 B★ 一条红（BAD）。改挑
  「被窗内写事件引用（ws 命中）的那条派发」后 B★／E★ 双双按预期红。
★带选择：jsonl 很大，电池只在带 0 上跑（P69_BANDS=0）；带 1/2/3 的读数由 runs.sh 的
  逐字节 SAME 与钉档 I／J 覆盖，牙齿只在带 0 试——这是射程边界，写进证据文 §8。
所有变异都在临时目录里做，绝不改共享工作区的已发表件。
用法: python3 evidence/p5b69_battery.py [基线runDir=/tmp/p69_run]"""
import ast, json, os, shutil, subprocess, sys, tempfile
BASE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p69_run"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WIT = os.path.join(WS, "evidence", "p5b69_witness.py")
BAND = 0
os.environ["P69_BANDS"] = str(BAND)
LABELS = ["A", "B★", "C★", "D★", "E★", "F", "G", "K", "I", "J"]
def load(p): return json.load(open(p, encoding="utf-8"))
def save(p, o): json.dump(o, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writl(p, r): open(p, "w", encoding="utf-8").write("\n".join(json.dumps(x, ensure_ascii=False) for x in r) + "\n")
def tag_of(msg):
    for lab in LABELS:
        if msg == lab or msg.startswith(lab + " ") or msg.startswith(lab + "★") or msg.startswith(lab + " 带"):
            return lab
    return "?" + msg[:12]
def run(d):
    r = subprocess.run([sys.executable, WIT, d], capture_output=True, text=True)
    out = r.stdout + r.stderr; tags = []
    if "FAIL=" in out:
        tail = out.split("FAIL=", 1)[1].split("\n", 1)[0].strip()
        try: msgs = ast.literal_eval(tail)
        except Exception: return r.returncode, ["?FAIL 行解析失败"], out
        tags = sorted({tag_of(m) for m in msgs})
    return r.returncode, tags, out
class NoTeeth(Exception): pass
def ev(d): return readl(os.path.join(d, "b%d.jsonl" % BAND))
def mut(d, fn):
    p = os.path.join(d, "b%d.json" % BAND); e = os.path.join(d, "b%d.jsonl" % BAND)
    o = load(p); L = readl(e); fn(o, L, BAND); save(p, o); writl(e, L)
CASES = []
# M01 删一条闭合事件（笔数账与重放双双应红）
def m_del_x(o, L, b):
    X = [e for e in L if e["t"] == "X"]
    if len(X) < 2: raise NoTeeth("带%d 闭合事件不足两条" % b)
    L.remove(X[0])
CASES.append(("M01 删一条 X（A 笔数账＋B★ 收尾未闭合；E★ 靠 O／X 重放窗口故连带，J 的 ambient 直方图与标签档跟着漂）", ["A", "B★", "E★", "J"], 0, m_del_x))
# M02 把一条 X 的槽号改成别的（只有闭合性该红）
def m_x_slot(o, L, b):
    X = [e for e in L if e["t"] == "X" and e["chain"] == "C6"]
    if not X: raise NoTeeth("带%d 没有 C6 闭合事件" % b)
    X[0]["slot"] = (X[0]["slot"] + 1) % 7
CASES.append(("M02 改一条 X 的槽号（B★ 同槽弹回应红，E★ 的登记字段没动不该连带）", ["B★"], 0, m_x_slot))
# M03 把一条 X 的 s 挪出闭合点集合（A 的 s 账本应红）
def m_x_s(o, L, b):
    X = [e for e in L if e["t"] == "X"]
    nonX = {e["s"] for e in L if e["t"] != "X"} | {o["seqMax"]}
    cand = [e for e in X if e["s"] in nonX]
    if not cand: raise NoTeeth("带%d 找不到 s 落在闭合点上的 X" % b)
    cand[0]["s"] = max(nonX) + 5
CASES.append(("M03 把一条 X 的 s 挪出闭合点集合（A 的 s 账本；重放跟着乱 ⇒ E★／J 连带）", ["A", "B★", "E★", "J"], 0, m_x_s))
# M04 改一条 O 的 idx（ROM 表算出的目标对不上）
def m_o_idx(o, L, b):
    O = [e for e in L if e["t"] == "O"]
    if not O: raise NoTeeth("带%d 没有派发事件" % b)
    O[0]["idx"] = (O[0]["idx"] + 1) & 0x7f
CASES.append(("M04 改一条 O 的 idx（C★ ROM 表字节算出的目标不合；B★ 弹栈比 idx；J 的标签档按 idx 键 ⇒ 三条同红）", ["B★", "C★", "J"], 0, m_o_idx))
# M05 改 handler 名后缀（标签与 tgt 的钉子该红）
def m_o_hdl(o, L, b):
    O = [e for e in L if e["t"] == "O"]
    if not O: raise NoTeeth("带%d 没有派发事件" % b)
    O[0]["handler"] = O[0]["handler"].rsplit("_", 1)[0] + "_81ff"
CASES.append(("M05 改 handler 名的十六进制后缀（C★ 名册现查标签≠事件字符串；J 的标签档钉的就是这个名字）", ["C★", "J"], 0, m_o_hdl))
# M06 把一条 O 的深度登记改成 1（重放深度与窗口身份双双该红）
# ★必须挑「窗口里有发布窗内写事件」的那条派发：E★ 比的是写事件登记的 wdepth，
#   首版挑第一条 depth=0 的派发，那条窗口里没有写事件 ⇒ E★ 无从比对，只剩 B★（BAD）。
def m_o_depth(o, L, b):
    ws = {e.get("ws") for e in L if e["t"] == "W" and e.get("win")}
    O = [e for e in L if e["t"] == "O" and e["depth"] == 0 and e["s"] in ws]
    if not O: raise NoTeeth("带%d 没有『窗口内含窗内写事件』的 depth=0 派发，E★ 射程不到" % b)
    O[0]["depth"] = 1
CASES.append(("M06 把一条 O 的 depth 登记改成 1（B★ 重放深度≠登记＋E★ 引用该窗口的写事件 wdepth≠登记）", ["B★", "E★"], 0, m_o_depth))
# M07 站级口径漂移一格（跨批恒等该红）
def m_site_winld(o, L, b):
    r = next((x for x in o["siteTot"] if x["winLd"] > 0), None)
    if not r: raise NoTeeth("带%d 没有 winLd>0 的站点行" % b)
    r["winLd"] += 1
CASES.append(("M07 站点 winLd 加一（D★ 与 P5b68 入库钉档的口径恒等应红）", ["D★"], 0, m_site_winld))
# M08 删一行站点（集合相等该红）
def m_site_del(o, L, b):
    if len(o["siteTot"]) < 2: raise NoTeeth("带%d 站点行不足两行" % b)
    o["siteTot"] = o["siteTot"][1:]
CASES.append(("M08 删一行站点（D★ 站点集合相等应红）", ["D★"], 0, m_site_del))
# M09 改一笔写事件的归属类（独立复算应红）
def m_cls(o, L, b):
    E = [e for e in L if e["t"] == "W" and e["win"] and e["clsChain"] == "C6_ambEq"]
    if not E: raise NoTeeth("带%d 没有 C6_ambEq 的写事件" % b)
    E[0]["clsChain"] = "C6_ambNe"
CASES.append(("M09 改一笔写事件的 clsChain（E★ 现算≠登记；归属分类也进 J 的 ambient 直方图口径 ⇒ 连带）", ["E★", "J"], 0, m_cls))
# M10 改一笔写事件挂靠的开括号 s（窗口身份应红）
def m_ws(o, L, b):
    E = [e for e in L if e["t"] == "W" and e["win"] and e["ws"] is not None]
    if not E: raise NoTeeth("带%d 没有挂靠窗口的写事件" % b)
    E[0]["ws"] = E[0]["ws"] + 1
CASES.append(("M10 改一笔写事件的 ws（E★ 窗口身份 ws 应红）", ["E★"], 0, m_ws))
# M11 改一笔 ambient 的 handler（ambient 对账应红）
def m_amb(o, L, b):
    E = [e for e in L if e["t"] == "W" and e["win"] and e.get("amb6")]
    if not E: raise NoTeeth("带%d 没有登记 amb6 的写事件" % b)
    E[0]["amb6"]["handler"] = "假_handler_81ff"
CASES.append(("M11 改一笔 ambient 的 handler（E★ ambient 对账；J 的 ambient 帧差直方图跟着漂）", ["E★", "J"], 0, m_amb))
# M12 ambient 帧差改成 2 帧（超过「一次 VBlank」的允许范围）
def m_ambf(o, L, b):
    E = [e for e in L if e["t"] == "W" and e["win"] and e.get("amb6")]
    if not E: raise NoTeeth("带%d 没有登记 amb6 的写事件" % b)
    E[0]["amb6"]["f"] = E[0]["amb6"]["f"] - 2
CASES.append(("M12 把一笔 ambient 的帧改成早两帧（E★ 帧差只许 0/1 帧；J 的 amb6 直方图出现键 2 ⇒ 连带）", ["E★", "J"], 0, m_ambf))
# M13 把一笔形状对改成形状错（分档账应红）
def m_vec_bad(o, L, b):
    V = o["vec"]
    if V["ok6"] < 2: raise NoTeeth("带%d ok6 不足两笔" % b)
    V["ok6"] -= 1; V["bad6"] += 1
CASES.append(("M13 把一笔形状对改成形状错（F 的 bad≠0 与 cap 分档账；ok6 是 J 钉的读数 ⇒ 连带）", ["F", "J"], 0, m_vec_bad))
# M14 形状签名换成白名单外的键
def m_vec_sig(o, L, b):
    V = o["vec"]
    if "2:" not in V["sig6"]: raise NoTeeth("带%d 没有 `2:` 签名" % b)
    V["sig6"]["3:"] = V["sig6"].pop("2:")
CASES.append(("M14 形状签名换成白名单外的 `3:`（F 白名单；sig6 直方图是 J 钉的读数 ⇒ 连带）", ["F", "J"], 0, m_vec_sig))
# M15 中断劈开的捕获出现「两笔真读没按序在场」
def m_vec_isig(o, L, b):
    V = o["vec"]
    if not V["isig6"]: raise NoTeeth("带%d 没有中断劈开的捕获" % b)
    k = sorted(V["isig6"])[0]; V["isig6"][k.replace(":R", ":r")] = V["isig6"].pop(k)
CASES.append(("M15 中断劈开档出现小写 r（真读没按序在场 ⇒ F 应红）", ["F"], 0, m_vec_isig))
# M16 捕获数凭空加一（分档账与「cap＝开括号」双双应红）
def m_vec_cap(o, L, b):
    o["vec"]["cap6"] += 1
CASES.append(("M16 捕获计数凭空加一（F 的 cap 两本账；cap6 也是 J 钉的读数 ⇒ 连带）", ["F", "J"], 0, m_vec_cap))
# M17 机器判据凭空记一笔不符
def m_machine(o, L, b):
    o["wstat"]["spBad6"] = 1
CASES.append(("M17 机器判据 spBad6 记 1（G 应红）", ["G"], 0, m_machine))
# M18 钩计数链断一环
def m_chain(o, L, b):
    o["wstat"]["jsr6"] -= 1
CASES.append(("M18 C6 的 jsr 钩计数减一（G 计数恒等；jsr6 是 PIN_ABS 第 4 栏的钉值 ⇒ I 同红）", ["G", "I"], 0, m_chain))
# M19 ANOM 冒出一条
def m_anom(o, L, b):
    o["anomTot"]["close_with_empty_stack"] = 1
CASES.append(("M19 ANOM 冒出一条（G 应红）", ["G"], 0, m_anom))
# M20 必需站位装不上钩
def m_hook(o, L, b):
    k = o["hooks"]["needed"][0]
    o["hooks"]["table"][k]["tag"] = "shell"
CASES.append(("M20 把必需站位的 hookable 改成 shell（G 应红）", ["G"], 0, m_hook))
# M21 发布窗跨边界开口凭空记一笔（B★ 的前提检查与 G 的机器判据同红）
def m_straddle(o, L, b):
    o["wstat"]["straddle"] = 1
CASES.append(("M21 跨发布窗开口记 1（B★ 前提检查＋G 机器判据同红）", ["B★", "G"], 0, m_straddle))
# M22 窗内写笔数漂移（E★ 现算与 I 钉档同红）
def m_inwin(o, L, b):
    o["writes"]["inWindow"] += 1
CASES.append(("M22 pin 的 inWindow 加一（E★ 现算笔数＋I 钉档同红）", ["E★", "I"], 0, m_inwin))
# M23 括号外凭空多一笔「非丢弃」读者（F 的硬零与 J 的逐格钉档应同红）
def m_outph(o, L, b):
    o["vec"]["outRows6"]["$ffff→$8119"] = {"n": 1, "pcPh": "ph$0ffff", "kind": "other"}
    o["vec"]["outPh6"] += 1
CASES.append(("M23 括号外凭空加一笔 other 真读（F 硬零＋J 钉档同红）", ["F", "J"], 0, m_outph))
# M23b 把一格丢弃读偷偷改判成 other（笔数在 outPh／outDum 之间搬运 ⇒ F 的硬零与 J 的逐格钉档同红）
def m_outkind(o, L, b):
    R = o["vec"]["outRows6"]
    k = sorted(R)[0]
    R[k]["kind"] = "other"; o["vec"]["outPh6"] += R[k]["n"]; o["vec"]["outDum6"] -= R[k]["n"]
CASES.append(("M23b 把一格 dummyBr 偷改成 other（笔数在 outPh／outDum 间搬运：F 硬零＋J 钉档同红）", ["F", "J"], 0, m_outkind))
# M23c 把一档 dummy 偷改成另一档 dummy：笔数一本账不动、outPh 仍是 0 ⇒ 只有 ROM 复算能抓
def m_outsw(o, L, b):
    R = o["vec"]["outRows6"]
    k = sorted(R)[0]
    if R[k]["kind"] != "dummyBr": raise NoTeeth("带%d 的 outRows6 首格不是 dummyBr，换不出 dummyBr→dummyY 变异" % b)
    R[k]["kind"] = "dummyY"
CASES.append(("M23c 把 dummyBr 偷标成 dummyY（outPh／outDum 与全部计数一字不动 ⇒ 只有 K 的 ROM 复算能抓）", ["J", "K"], 0, m_outsw))
# M24 扫描读数漂移（I 钉档应红）
def m_scan(o, L, b):
    o["wstat"]["scan6"] += 1
CASES.append(("M24 扫描读笔数加一（I 钉档应红；G 的 scan≥放行 不等式仍成立，不该连带）", ["I"], 0, m_scan))
# M25 空变异（机械证人：比较解析后的内容，不比字节）
def m_noop(o, L, b): pass
CASES.append(("M25 空变异（必须判成 VACUOUS）", [], 0, m_noop, "VACUOUS"))

def main():
    if not os.path.isfile(os.path.join(BASE, "witness.txt")):
        raise SystemExit("基线未就绪：%s ⇒ 先跑 bash evidence/p5b69_runs.sh %s" % (BASE, BASE))
    res = {"BASE": 0, "CAUGHT": 0, "RED": 0, "REGISTER": 0, "VACUOUS": 0, "BAD": 0}
    def newdir():
        d = tempfile.mkdtemp(prefix="p69mv.")
        for f in os.listdir(BASE):
            if os.path.isfile(os.path.join(BASE, f)): shutil.copy(os.path.join(BASE, f), d)
        return d
    rc, tags, out = run(BASE)
    res["BASE"] += (rc == 0 and not tags)
    print("M00 BASE 基线全绿 rc=%d %s" % (rc, "OK" if rc == 0 else out[-700:]))
    for c in CASES:
        name, want, band, fn = c[0], c[1], c[2], c[3]
        kind = c[4] if len(c) > 4 else "CAUGHT"
        d = newdir()
        try:
            src = {"b%d.json" % BAND: load(os.path.join(d, "b%d.json" % BAND)),
                   "b%d.jsonl" % BAND: readl(os.path.join(d, "b%d.jsonl" % BAND))}
            mut(d, fn)
            same = True
            for f, before in src.items():
                now = load(os.path.join(d, f)) if f.endswith(".json") else readl(os.path.join(d, f))
                if now != before: same = False; break
            if same:
                res["VACUOUS" if kind == "VACUOUS" else "BAD"] += 1
                print("%s [%s] 变异没有改变任何输入（构造性空变异）" % (name, "OK" if kind == "VACUOUS" else "BAD"))
                continue
            rc2, t2, out2 = run(d)
        except NoTeeth as ex:
            res["BAD"] += 1; print("%s [BAD] 样本不足：%s" % (name, ex)); continue
        except Exception as ex:
            res["BAD"] += 1; print("%s [BAD] 变异装配失败：%r" % (name, ex)); continue
        if kind == "REGISTER":
            res["REGISTER"] += 1
            print("%s [REGISTER] 变异后 rc=%d 判据=%s（登记边界，不计 CAUGHT）" % (name, rc2, t2))
        elif kind == "VACUOUS":
            res["BAD"] += 1; print("%s [BAD] 标成空变异却真的改动了输入 rc=%d 判据=%s" % (name, rc2, t2))
        elif set(want) and set(t2) == set(want):
            res["CAUGHT"] += 1; print("%s [CAUGHT] 红在指定判据 %s" % (name, t2))
        elif set(t2) - set(want):
            res["RED"] += 1
            print("%s [RED] 指定 %s，实际 %s ⇒ 判读：%s" % (name, want, t2,
                  out2.split("FAIL=", 1)[1][:200] if "FAIL=" in out2 else ""))
        else:
            res["BAD"] += 1; print("%s [BAD] rc=%d 判据=%s（既没全中也不是超集）" % (name, rc2, t2))
    print("统计：BASE=%d CAUGHT=%d RED=%d REGISTER=%d VACUOUS=%d BAD=%d"
          % (res["BASE"], res["CAUGHT"], res["RED"], res["REGISTER"], res["VACUOUS"], res["BAD"]))
    return 0 if res["BAD"] == 0 else 1
sys.exit(main())
