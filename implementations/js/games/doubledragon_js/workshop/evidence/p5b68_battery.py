#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b68 变异电池：给「帧归属独立解码／跨批口径恒等／JSR 通道对账／人造帧证人／影子栈／
调用者表可复算／站点名册／ambient route 对账」八层判据装牙齿。
每条变异只改一份输入（pin 或 jsonl），跑证人，看指定判据是否变红。
分类：BASE 基线全绿／CAUGHT 红恰好落在指定判据／RED 有红但不是（只）指定判据（判读要写）／
      REGISTER 只登记不计数（用来固化「本批证人不复算 X」这类边界）／
      VACUOUS 变异没改变任何输入（须机械证人）／BAD 预期外。
★归因口径：证人每条报错串都以判据标签开头（本批把 B★／D★／E★／F 的直报串补齐了前缀），
  这里用 ast 解析 FAIL= 行后按串首标签归因，不再靠子串搜索（P5b56「标签要能机械归因」）。
所有变异都在临时目录里做，绝不改共享工作区的已发表件。
用法: python3 evidence/p5b68_battery.py [基线runDir=/tmp/p68_run2]"""
import ast, json, os, shutil, subprocess, sys, tempfile
BASE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/p68_run2"
WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WIT = os.path.join(WS, "evidence", "p5b68_witness.py")
LABELS = ["B★", "C★", "D★", "E★", "G★", "I★", "A", "F", "G", "H", "I"]   # 长的在前，先配 ★ 档
NORM = {"G★": "G", "I★": "I"}
def load(p): return json.load(open(p, encoding="utf-8"))
def save(p, o): json.dump(o, open(p, "w", encoding="utf-8"), ensure_ascii=False)
def readl(p): return [json.loads(x) for x in open(p, encoding="utf-8").read().strip().split("\n") if x.strip()]
def writl(p, r): open(p, "w", encoding="utf-8").write("\n".join(json.dumps(x, ensure_ascii=False) for x in r) + "\n")
def tag_of(msg):
    for lab in LABELS:
        if msg == lab or msg.startswith(lab + " ") or msg.startswith(lab + "★") or msg.startswith(lab + " 带"):
            return NORM.get(lab, lab)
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
def ev(d, b): return readl(os.path.join(d, "b%d.jsonl" % b))
def ld_of(L): return [e for e in L if e["t"] == "W" and e["win"] and not e["rmwRead"]]
def mut(d, band, fn):
    """band=-1 ⇒ 四带同改。本批八层判据的读数都是「逐带现算＋全局汇总失败表」，改一带就够；
       只有站点名册（H 的 obs 是四带并集）这类跨带聚合，改一带同样能打到。"""
    bands = range(4) if band < 0 else [band]
    for bb in bands:
        p = os.path.join(d, "b%d.json" % bb); e = os.path.join(d, "b%d.jsonl" % bb)
        o = load(p); L = readl(e); fn(o, L, bb); save(p, o); writl(e, L)
CASES = []
# M01 追加一条发布窗外的写事件（笔数账应红，别的一律不该动）
def m_appended(o, L, b):
    C = [e for e in L if e["t"] == "W" and not e["win"]]
    if not C: raise NoTeeth("带%d 没有发布窗外的写事件可复制" % b)
    x = dict(C[0]); x["s"] = max(e["s"] for e in L) + 1
    L.append(x)
# 判读：C★／G 同红是**预期**——C★ 的低 7 变化边数与 G 的 n／vals／slots 三栏都是全带口径
#      （不分发布窗），多一笔窗外写事件，它们本来就该跟着动；只有发布窗口径的栏不该动。
CASES.append(("M01 追加一条发布窗外的写事件（A 笔数账＋全带口径的 C★ 边数／G 计数同红）",
              ["A", "C★", "G"], 0, m_appended))
# M02 改一笔带内 JSR 装载的栈上返回址（帧归属解码＋JSR 通道双双应红）
def m_ra(o, L, b):
    ras = {int(r["ra"][1:], 16) for r in o["jsrRoster"]}
    E = [e for e in ld_of(L) if e["kind"] == "jsr" and e["chanRec"] and (e["ra"] + 1) not in ras]
    if not E: raise NoTeeth("带%d 没有「ra+1 不在 JSR 名册里」的可挂钩 jsr 装载" % b)
    E[0]["ra"] = (E[0]["ra"] + 1) & 0xffff
CASES.append(("M02 改一笔 jsr 装载的栈上 ra+1（页内偏移恒等解不开 ⇒ 只有 B★ 该红）", ["B★"], 0, m_ra))
# M02b 有通道记录却查无已证 JSR 边界（通道账本应红）
def m_roszero(o, L, b):
    E = [e for e in ld_of(L) if e["kind"] == "jsr" and e["chanRec"] and e["rosN"]]
    if not E: raise NoTeeth("带%d 没有带通道记录的 jsr 装载" % b)
    E[0]["rosN"] = 0
CASES.append(("M02b 把一笔有通道记录的 jsr 装载的 rosN 抹成 0（D★ 账本应红）", ["D★"], 0, m_roszero))
# M03 把真 JSR 帧判成人造帧（实字节解码应红，人造帧缺第 1 层也应红）
def m_fakebridge(o, L, b):
    E = [e for e in ld_of(L) if e["kind"] == "jsr" and e.get("f1") is None]
    if not E: raise NoTeeth("带%d 没有无第 1 层的 jsr 装载" % b)
    E[0]["kind"] = "bridge"; E[0]["rel"] = "bridge:jsr"; E[0]["sub"] = "rtsNext"
CASES.append(("M03 把一笔真 jsr 帧改判成 bridge（实字节是 JSR 应红＋人造帧没有第 1 层应红）",
              ["B★", "E★"], 0, m_fakebridge))
# M04 把真 JSR 帧改判成 noFrame（解码应红；通道/表都不该跟着红）
def m_noframe(o, L, b):
    E = [e for e in ld_of(L) if e["kind"] == "jsr"]
    if not E: raise NoTeeth("带%d 没有 jsr 装载" % b)
    E[0]["kind"] = "noFrame"; E[0]["rel"] = "noFrame:none"; E[0]["sub"] = "none"
CASES.append(("M04 把一笔真 jsr 帧改判成 noFrame（B★ 单点应红，D★／F／G 不该连带）", ["B★"], 0, m_noframe))
# M05 删一笔带内有效装载（四本账一起塌）
def m_del(o, L, b):
    E = [e for e in ld_of(L) if e["sh"] == "eq"]
    if len(E) < 2: raise NoTeeth("带%d 影子栈 eq 档装载不足两笔" % b)
    L.remove(E[0])
CASES.append(("M05 删一笔带内有效装载（A 笔数／C★ 口径与直方图／F 影子栈／G 调用者 Σ 同红）",
              ["A", "C★", "F", "G"], 0, m_del))
# M06 写入值只翻 bit7（低 7 不变 ⇒ 只有值直方图该红）
def m_post_hi(o, L, b):
    E = ld_of(L)
    if not E: raise NoTeeth("带%d 没有带内有效装载" % b)
    E[0]["post"] ^= 0x80
CASES.append(("M06 某笔装载 post 翻掉 bit7（低 7 直方图不动 ⇒ 只有 G 值直方图该红）", ["G"], 0, m_post_hi))
# M07 写入值翻掉低 7 一位（跨批直方图与值直方图都该红）
def m_post_lo(o, L, b):
    E = ld_of(L)
    if not E: raise NoTeeth("带%d 没有带内有效装载" % b)
    E[0]["post"] ^= 0x40
CASES.append(("M07 某笔装载 post 翻掉低 7 一位（C★ 写后低 7 直方图与 G 值直方图同红）", ["C★", "G"], 0, m_post_lo))
# M08 callerRows 的 win 加一（全局 Σ＝有效装载 的恒等应红）
def m_callerwin(o, L, b):
    if not o["callerRows"]: raise NoTeeth("带%d callerRows 为空" % b)
    o["callerRows"][0]["win"] += 1
CASES.append(("M08 callerRows 某条 win+1（Σ(callerRows.win)＝有效装载 的恒等应红）", ["G"], 0, m_callerwin))
# M09 站级列 win+1 ⇒ 本批证人**不**复算本站 siteRows 的三列（只经 P5b67 传递性约束），登记为边界
def m_sitewin(o, L, b):
    r = next((x for x in o["siteRows"] if x["win"] > 0), None)
    if not r: raise NoTeeth("带%d 没有带内写站" % b)
    r["win"] += 1
CASES.append(("M09 siteRows 某站 win+1（登记边界：站级三列由 C★ 拿 P5b67 已发表值传递约束，本层不独立复算）",
              [], 0, m_sitewin, "REGISTER"))
# M10 JSR 通道「可挂钩却无记录」被抹成 0（独立通道对账应红）
def m_nonehook(o, L, b):
    if o["chan"]["noneHookable"] != 0: raise NoTeeth("带%d noneHookable 基线不是 0" % b)
    o["chan"]["noneHookable"] = 1
CASES.append(("M10 chan.noneHookable 0→1（D★ 独立通道漏记应红）", ["D★"], 0, m_nonehook))
# M10b 无记录理由三档被改数（现算与 pin 的理由账应红）
def m_rosclass(o, L, b):
    E = [e for e in ld_of(L) if e["kind"] == "jsr" and not e["chanRec"] and e["rosN"] and not e["rosHook"]]
    if not E: raise NoTeeth("带%d 没有 shell 档无记录样本" % b)
    E[0]["rosHook"] = 1        # shell 档被改成「可挂钩却当场没记录」⇒ 现算落进 runs0，与 pin 不合
CASES.append(("M10b 把一笔 shell 档无记录改成 rosHook=1（D★ 三条理由的逐带账应红）", ["D★"], 0, m_rosclass))
# M11 抹掉人造帧的第 1 层（人造帧失去真实调用者证人）
def m_delf1(o, L, b):
    E = [e for e in ld_of(L) if e["kind"] == "bridge" and e.get("f1")]
    if not E: raise NoTeeth("带%d 没有带第 1 层的人造帧" % b)
    E[0]["f1"] = None
CASES.append(("M11 抹掉一笔人造帧的第 1 层（E★ 应红）", ["E★"], 0, m_delf1))
# M12 改人造帧第 1 层的键（键一致性应红）
def m_f1key(o, L, b):
    E = [e for e in ld_of(L) if e["kind"] == "bridge" and e.get("f1")]
    if not E: raise NoTeeth("带%d 没有带第 1 层的人造帧" % b)
    E[0]["f1"]["key"] = "ret$1234@ph$01234"
CASES.append(("M12 改人造帧第 1 层的键（与事件键前缀不一致应红）", ["E★"], 0, m_f1key))
# M13 人造帧第 1 层指向一条非 JSR 指令（第 1 层实字节解码应红）
def m_f1cur(o, L, b):
    E = [e for e in ld_of(L) if e["kind"] == "bridge" and e.get("f1")]
    if not E: raise NoTeeth("带%d 没有带第 1 层的人造帧" % b)
    E[0]["f1"]["cur"] = E[0]["cur"]      # 桥指令自己是 jmp/jmpi，不是 JSR
CASES.append(("M13 人造帧第 1 层 cur 指向桥指令自身（第 1 层实字节不是 JSR 应红）", ["E★"], 0, m_f1cur))
# M14 影子栈档位改一笔（登记账应红）
def m_shadow(o, L, b):
    E = [e for e in ld_of(L) if e["sh"] == "eq"]
    if not E: raise NoTeeth("带%d 没有影子栈 eq 档装载" % b)
    E[0]["sh"] = "ne"
CASES.append(("M14 某笔装载影子栈档位 eq→ne（F 三档计数应红；影子栈本身只登记不当证人）", ["F"], 0, m_shadow))
# M15 pin 派发包数改一（事件账应红）
def m_routesn(o, L, b):
    o["routes"]["n"] += 1
CASES.append(("M15 pin routes.n+1（A 派发事件数账应红；C★ 用的是笔数与直方图，不跟着红）", ["A"], 0, m_routesn))
# M16 改一条派发的低 7（跨批直方图＋ambient route 字段双双应红）
def m_raw7(o, L, b):
    # 专挑「确实被某笔装载登记为最近派发」的那一条，否则 I 的逐字段对账打不到（首版挑 R[3] 就空转了）
    cand = [e for e in ld_of(L) if e.get("rt")]
    if not cand: raise NoTeeth("带%d 没有登记 ambient route 的装载" % b)
    tgt = max(cand, key=lambda e: e["s"])["rt"]["s"]
    R = [e for e in L if e["t"] == "R" and e["s"] == tgt]
    if not R: raise NoTeeth("带%d 找不到 s=%d 的派发事件" % (b, tgt))
    R[0]["raw7"] ^= 0x40
CASES.append(("M16 改一条派发事件的 raw7 低 7（C★ 派发直方图与 I ambient route 字段同红）", ["C★", "I"], 0, m_raw7))
# M17 删掉「被某笔装载登记的最近派发」那一条（装载失去派发证人）
def m_delroute(o, L, b):
    cand = [e for e in ld_of(L) if e.get("rt")]
    if not cand: raise NoTeeth("带%d 没有登记 ambient route 的装载" % b)
    tgt = max(cand, key=lambda e: e["s"])["rt"]["s"]
    R = [e for e in L if e["t"] == "R" and e["s"] == tgt]
    if not R: raise NoTeeth("带%d 找不到 s=%d 的派发事件" % (b, tgt))
    L.remove(R[0])
CASES.append(("M17 删掉某笔装载登记的最近派发（A 笔数／C★ 派发账／I ambient route 同红）",
              ["A", "C★", "I"], 0, m_delroute))
# M18 改一笔装载登记的 ambient handler（route 对账应红，且只有它红）
def m_rt_handler(o, L, b):
    E = [e for e in ld_of(L) if e.get("rt")]
    if not E: raise NoTeeth("带%d 没有登记 ambient route 的装载" % b)
    E[0]["rt"]["handler"] = "假_handler_9999"
CASES.append(("M18 改某笔装载登记的 ambient handler 名（I 逐字段对账应红）", ["I"], 0, m_rt_handler))
# M19 站点键改成名册外地址（H 名册核与 G 键集合双双应红）
def m_bogussite(o, L, b):
    r = next((x for x in o["siteRows"] if x["n"] > 0 and x["callers"]), None)
    if not r: raise NoTeeth("带%d 没有带调用者的站点行" % b)
    old = r["site"]; r["site"] = "ph$3ffff"
    if not any(x["site"] == old for x in o["siteRows"]): o["siteRows"].append(dict(r, site=old))
CASES.append(("M19 pin 站点键改成名册外地址（H 越名册应红＋G 站点×调用者键集合应红）", ["G", "H"], 0, m_bogussite))
# M20 空变异（机械证人：解析后的内容必须与基线相等）
def m_noop(o, L, b): pass
CASES.append(("M20 空变异（必须判成 VACUOUS：比较解析后的内容，不比字节）", [], 0, m_noop, "VACUOUS"))

def main():
    if not os.path.isfile(os.path.join(BASE, "witness.txt")):
        raise SystemExit("基线未就绪：%s ⇒ 先跑 bash evidence/p5b68_runs.sh %s" % (BASE, BASE))
    res = {"BASE": 0, "CAUGHT": 0, "RED": 0, "REGISTER": 0, "VACUOUS": 0, "BAD": 0}
    def newdir():
        d = tempfile.mkdtemp(prefix="p68mv.")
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
            bands = range(4) if band < 0 else [band]
            src = {}
            for bb in bands:
                src["b%d.json" % bb] = load(os.path.join(d, "b%d.json" % bb))
                src["b%d.jsonl" % bb] = readl(os.path.join(d, "b%d.jsonl" % bb))
            mut(d, band, fn)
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
