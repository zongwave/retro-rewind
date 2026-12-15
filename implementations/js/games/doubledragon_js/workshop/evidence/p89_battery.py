#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b89 变异电池：证明 θ 归属绑定这条链上，判据八层与采集器六道闸门各自都有牙。

四族（口径同 P5b81..88）
  BASE      缺省档绿（judge 侧三带全绿且两跑逐字节同；tool 侧短窗绿且两跑逐字节同）
  CAUGHT    注入后必须红，且红因含指定关键词
  REGISTER  承重腿对拍：变异＋摘腿 ⇒ 转绿（这条腿不是摆设）或另一条独立腿仍红（冗余有证人）
  VACUOUS   构造性空变异：必须绿，且注入确实改了件（＝诚实登记"这一层看不见"，不是漏测）
  MISSED    期望红却绿 ／ BAD＝红因不含关键词／工具或判据崩
两侧
  judge 侧  对**已入库绑定件**做内存内注入，写进临时目录，用 `--dir=` 跑判据（不重跑模拟器）
  tool 侧   重跑 tools/p89_theta_bind.js：短窗 3400 帧（advL4 运动段从 f2530 起，短窗必须跨过它）
            field 型＝要求非零退出且 meta.gates 里指定闸门非零；
            down 型＝工具按口径必须绿（它看不见自己丢的行），下游判据必须红；
            vac 型＝产出与干净档逐字节同（写明为什么看不见）。
★tool 侧 down 型用**全带**产物，否则 L2 与 P5b87 件的对拍量到的是窗口长度差而不是丢行。
用法: python3 evidence/p89_battery.py [--jobs 6] [--only a,b] [--full 0]
  --full 0 ⇒ 跳过全带 down 型（只用于开发时省时间；验收档必须跑全）"""
import json, os, re, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
W = os.path.abspath(os.path.join(HERE, ".."))
NL = chr(10)
JUDGE = os.path.join(HERE, "p89_theta_bind_check.py")
TOOL = os.path.join(W, "tools", "p89_theta_bind.js")
BANDC = os.environ.get("P89_BATTERY_BAND", "tape_advL4")
BANDS_FULL = os.environ.get("P89_BANDS", "tape_advL4,tape_play_l12,tape_2p")
FRAMES_T = int(os.environ.get("P89_FRAMES_T", "3400"))
FULL = "--full" not in sys.argv or sys.argv[sys.argv.index("--full") + 1] != "0"
ONLY = set(x.strip() for x in sys.argv[sys.argv.index("--only") + 1].split(",")) if "--only" in sys.argv else None
JOBS = int(sys.argv[sys.argv.index("--jobs") + 1]) if "--jobs" in sys.argv else 6
BAT = tempfile.mkdtemp(prefix="p89_batt_")


def tags(out):
    return [l[len("FAIL "):] for l in out.split(NL) if l.startswith("FAIL ")]


def load_bind(band, src=HERE):
    p = os.path.join(src, "p89_theta_bind_%s.jsonl" % band)
    rows = [json.loads(l) for l in open(p, encoding="utf-8") if l.strip()]
    return rows[0], rows[1:]


def dump_bind(d, band, meta, rows):
    p = os.path.join(d, "p89_theta_bind_%s.jsonl" % band)
    open(p, "w", encoding="utf-8").write(
        NL.join([json.dumps(meta, ensure_ascii=False)] +
                [json.dumps(r, ensure_ascii=False) for r in rows]) + NL)
    return p


NORENUM = set()          # 自己动 s 的注入必须在重编号之后落手（否则被重编号抹平＝假绿）


def renumber(rows):
    for i, r in enumerate(rows):
        r["s"] = i
    return rows


def judge(band=BANDC, ignore=None, src=None, bands=None):
    d = tempfile.mkdtemp(prefix="p89_j_", dir=BAT)
    bs = (bands or band).split(",")
    for b in bs:
        m, rs = load_bind(b)
        dump_bind(d, b, m, rs)
    args = [sys.executable, JUDGE, "--dir=" + d, "--bands=" + ",".join(bs)]
    if ignore:
        args.append("--ignore=" + ignore)
    p = subprocess.run(args, cwd=W, capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


def jmut(cid, mut, ignore=None):
    """内存内注入绑定件（默认带 BANDC）。mut(meta,rows)->bool（False＝注入没落到东西上＝BAD）。"""
    if ONLY and cid not in ONLY:
        return None
    meta, rows = load_bind(BANDC)
    clean = (json.dumps(rows, ensure_ascii=False, sort_keys=True),
             json.dumps(meta, ensure_ascii=False, sort_keys=True))
    try:
        hit = mut(meta, rows)
    except Exception as e:
        return (cid, "judge", "BAD", "注入异常：" + repr(e))
    if hit is False:
        return (cid, "judge", "BAD", "注入失败：绑定件里没有满足条件的行")
    if hit != "norenum":
        renumber(rows)
    d = os.path.join(BAT, "j_" + cid)
    os.makedirs(d, exist_ok=True)
    dump_bind(d, BANDC, meta, rows)
    changed = (json.dumps(rows, ensure_ascii=False, sort_keys=True) != clean[0]) \
        or (json.dumps(meta, ensure_ascii=False, sort_keys=True) != clean[1])
    args = [sys.executable, JUDGE, "--dir=" + d, "--bands=" + BANDC]
    if ignore:
        args.append("--ignore=" + ignore)
    p = subprocess.run(args, cwd=W, capture_output=True, text=True)
    if "Traceback" in (p.stderr or ""):
        return (cid, "judge", "BAD", "判据崩：" + (p.stderr or "").strip().split(NL)[-1])
    return (cid, "judge", p.returncode, tags(p.stdout), changed)


# ── judge 侧注入函数（每个只改一件事；找不到目标就返回 False，由格判 BAD）──────
def pick(rows, pred):
    for r in rows:
        if pred(r):
            return r
    return None


def first(rows, t, pred=lambda r: True):
    return pick(rows, lambda r: r.get("t") == t and pred(r))


def m_wpost(mt, rs):
    r = first(rs, "W", lambda r: r["ip"] != "na" and r["cell"] == 0x030F)
    if not r: return False
    r["post"] = (r["post"] ^ 0x01) & 0xff
    return True


def m_wpre(mt, rs):
    r = first(rs, "W", lambda r: r["ip"] != "na")
    if not r: return False
    r["pre"] = (r["pre"] + 1) & 0xff
    return True


def m_wtxt(mt, rs):
    r = first(rs, "W", lambda r: r["ip"] != "na")
    if not r: return False
    r["txt"] = "sta $ff,x"
    return True


def m_wip(mt, rs):
    r = first(rs, "W", lambda r: r["ip"] != "na")
    if not r: return False
    r["ip"] = "ph$7ffff"
    return True


def m_wcell(mt, rs):
    r = first(rs, "W", lambda r: r["ip"] != "na" and r["cell"] == 0x030F)
    if not r: return False
    r["cell"] = 0x0310
    return True


def m_wdrop(mt, rs):
    r = first(rs, "W", lambda r: r["ip"] != "na")
    if not r: return False
    rs.remove(r)
    return True


def m_wadd(mt, rs):
    r = first(rs, "W", lambda r: r["ip"] != "na")
    if not r: return False
    rs.insert(rs.index(r), dict(r))
    return True


def m_wdropcell(mt, rs):
    """把 slot0 的角度单元 `$030f` 的全部 W 删掉 ⇒ 该槽 K 追不到任何写（L4 的"无可追写"腿）。"""
    n = [r for r in rs if r.get("t") == "W" and r["cell"] == 0x030F]
    if not n: return False
    for r in n: rs.remove(r)
    return True


def loader_k(rows):
    """挑一笔真正归到装载站的 K：同格最近一笔 W 是 ph$181bd 且 post==θ，且同槽最近一笔 L 的 θ 也等于它。"""
    lastw, lastL = {}, {}
    for r in rows:
        if r["t"] == "W":
            lastw[r["cell"]] = r
        elif r["t"] == "L":
            lastL[r["slot"]] = r
        elif r["t"] == "K":
            w = lastw.get(0x030F + r["slot"])
            l = lastL.get(r["slot"])
            if w and w["ip"] == "ph$181bd" and w["post"] == r["th"] and l and l["th"] == r["th"]:
                return r
    return None


def m_kth_loader(mt, rs):
    r = loader_k(rs)
    if not r: return False
    r["th"] = (r["th"] ^ 0x01) & 0xff
    return True


def m_kth(mt, rs):
    r = first(rs, "K", lambda r: r["th"] is not None)
    if not r: return False
    r["th"] = (r["th"] ^ 0x01) & 0xff
    return True


def m_kd0(mt, rs):
    r = first(rs, "K", lambda r: r["d"] and r["d"] > 0)
    if not r: return False
    r["d"] = 0
    return True


def m_kf(mt, rs):
    """把某笔 K 的帧号压到前一行之前（首版只 -1，落在前一帧同一帧里＝帧号仍非递减＝假绿）。"""
    idx = [i for i, r in enumerate(rs) if r.get("t") == "K" and i > 0 and rs[i - 1]["f"] < r["f"]]
    if not idx: return False
    i = idx[0]
    rs[i]["f"] = rs[i - 1]["f"] - 1
    return True


def m_seq(mt, rs):
    rs[-1]["s"] = rs[-1]["s"] + 7
    return "norenum"        # 返回值告诉 jmut 别再重编号（按格名登记会让同注入的 REGISTER 格漏网）


def m_lslot(mt, rs):
    r = first(rs, "L")
    if not r: return False
    r["slot"] = 9
    return True


def m_ly(mt, rs):
    r = first(rs, "L")
    if not r: return False
    r["y"] = (r["y"] + 1) & 0x0f
    return True


def m_tdx(mt, rs):
    r = first(rs, "T", lambda r: r["axis"][0] == "X" and r["d"] > 0)
    if not r: return False
    r["dx"] += 1
    return True


def m_tth(mt, rs):
    r = first(rs, "T", lambda r: r["d"] > 0)
    if not r: return False
    r["th"] = (r["th"] ^ 0x40) & 0xff      # 翻 bit6＝换一对系数（L6 的对调腿）
    return True


def m_td(mt, rs):
    r = first(rs, "T", lambda r: r["d"] > 1)
    if not r: return False
    r["d"] -= 1
    return True


def m_tzd(mt, rs):
    r = first(rs, "T", lambda r: r["d"] > 0)
    if not r: return False
    r["d"] = 0
    return True


def m_tdel(mt, rs):
    r = first(rs, "T")
    if not r: return False
    rs.remove(r)
    return True


def m_schema(mt, rs): mt["schema"] = "dd2-theta-bind/v0"; return True
def m_table(mt, rs): mt["romTbl81ec"] = list(mt["romTbl81ec"]); mt["romTbl81ec"][2] += 1; return True
def m_frames(mt, rs): mt["frames"] = mt["frames"] - 1; return True
def m_pair(mt, rs): mt["gates"] = dict(mt["gates"]); mt["gates"]["pair"] = 1; return True
def m_rowsK(mt, rs): mt["gates"] = dict(mt["gates"]); mt["gates"]["rowsK"] += 1; return True


def m_kd_free(mt, rs):
    r = first(rs, "K", lambda r: r["d"] and r["d"] > 1)
    if not r: return False
    r["d"] = r["d"] - 1
    return True


def m_e2high(mt, rs):
    r = first(rs, "L", lambda r: r["e2"] is not None)
    if not r: return False
    r["e2"] = (r["e2"] | 0x80) & 0xff      # 高四位；nib 不变
    return True


def m_metashafree(mt, rs):
    mt["tapeSha256"] = ("0" * 64) if mt["tapeSha256"] != "0" * 64 else "1" * 64
    return True


def m_metaaddr(mt, rs):
    for k in ("angStore", "loadIp", "kernelIp", "distExcluded"):
        mt[k] = str(mt[k]) + "x"
    return True


# id, 族, 注入, 关键词／None, ignore
JCASES = [
    ("wpost", "CAUGHT", m_wpost, "W 序列第", None),
    ("wpre", "CAUGHT", m_wpre, "W 序列第", None),
    ("wtxt", "CAUGHT", m_wtxt, "W 序列第", None),
    ("wip", "CAUGHT", m_wip, "W 序列第", None),
    ("wcell", "CAUGHT", m_wcell, "W 序列第", None),
    ("wdrop", "CAUGHT", m_wdrop, "W 行数与 P5b87", None),
    ("wadd", "CAUGHT", m_wadd, "W 行数与 P5b87", None),
    ("wdropcell", "CAUGHT", m_wdropcell, "无可追写", None),
    ("kth", "CAUGHT", m_kth, "K 归属违例", None),
    ("kd0", "CAUGHT", m_kd0, "d==0 早返", None),
    ("kf", "CAUGHT", m_kf, "帧号", None),
    ("seq", "CAUGHT", m_seq, "序号线", None),
    ("lslot", "CAUGHT", m_lslot, "槽号", None),
    ("ly", "CAUGHT", m_ly, "装载站表律", None),
    ("tdx", "CAUGHT", m_tdx, "数值复算", None),
    ("tth", "CAUGHT", m_tth, "数值复算", None),
    ("td", "CAUGHT", m_td, "数值复算", None),
    ("tzd", "CAUGHT", m_tzd, "d==0 的 T", None),
    ("tdel", "CAUGHT", m_tdel, "meta.gates 行数与事件行实数不符", None),
    ("metaschema", "CAUGHT", m_schema, "schema", None),
    ("metatable", "CAUGHT", m_table, "镜像漂移", None),
    ("metaframes", "CAUGHT", m_frames, "带名/帧数", None),
    ("metapair", "CAUGHT", m_pair, "配对违例", None),
    ("metarowsK", "CAUGHT", m_rowsK, "meta.gates 行数与事件行实数不符", None),
    # 承重腿对拍
    ("kthL-noL4", "REGISTER", m_kth_loader, "方向码 K 笔数", "4"),
    ("kthL-noL47", "REGISTER", m_kth_loader, None, "4,7"),
    ("tdx-noL6", "REGISTER", m_tdx, None, "6"),
    ("ly-noL3", "REGISTER", m_ly, None, "3"),
    ("seq-noL1", "REGISTER", m_seq, None, "1"),
    ("wpost-noL2", "REGISTER", m_wpost, "K 归属违例", "2"),
    ("wpost-noL24", "REGISTER", m_wpost, None, "2,4"),
    ("kd0-noL7", "REGISTER", m_kd0, None, "7"),
    # 诚实登记的盲区（注入确实改了件，但按口径没有任何一层读它）
    ("kd_free", "VACUOUS", m_kd_free, None, None),
    ("e2high", "VACUOUS", m_e2high, None, None),
    ("metasha_free", "VACUOUS", m_metashafree, None, None),
    ("metaaddr_free", "VACUOUS", m_metaaddr, None, None),
]
WHYVAC = {
    "kd_free": "判据只在 L7 读 K.d 是否为零（nibKd0 钉值），不读它的数值；T 行另带自己的 d 供 L6 复算 ⇒ 非零改非零无层可读",
    "e2high": "装载站现场只把 e2 的低四位 nib 送进表律（$8705[nib]）；高四位没有任何判据层读取，其语义归属属本批开放项",
    "metasha_free": "绑定件的录像带 sha 由 evidence/p5b89_checksums.txt 的 input: 行钉；L0 校验的是现场哈希，不读 meta.tapeSha256",
    "metaaddr_free": "meta 的地址栏（angStore/loadIp/kernelIp/distExcluded）由文档与站点自检承载；L0 只钉 schema／带名帧数／两张表／四臂地址",
}

# ── tool 侧 ────────────────────────────────────────────────────────────────
GV = re.compile(r"V1 na=(\d+)\s+V2 装载站表律违例=(\d+)\s+V3 T 重入=(\d+)\s+V4 丢弃 W=(\d+)"
                r"\s+V5 poke 落窗=(\d+)\s+V6 配对违例=(\d+)\((?:其中整对丢失 (\d+))?\)"
                r"\s+V7 丢弃 T=(\d+)")


def gates_of(out):
    m = GV.search(out or "")
    if not m:
        return None
    k = ["na", "load", "reentry", "wDrop", "pokeWin", "pair", "pairLostD0", "tDrop"]
    return dict(zip(k, [int(x or 0) for x in m.groups()]))


def runtool(tag, extra, frames=FRAMES_T):
    out = os.path.join(BAT, "t_%s.jsonl" % tag)
    p = subprocess.run(["node", TOOL, "--tape", BANDC, "--frames", str(frames), "--out", out] + list(extra),
                       cwd=W, capture_output=True, text=True)
    return p.returncode, (p.stdout or "") + (p.stderr or ""), out


CLEAN_T = None       # 短窗干净档（tool 侧 vac 对拍基准）
CLEAN_FULL = None    # 全带干净件路径（入库件本身即基准）


def runtoolcase(case):
    cid, mode, spec, extra = case
    if ONLY and cid not in ONLY:
        return None
    if mode == "down" and not FULL:
        return (cid, "tool", "SKIP", "跳过（--full 0）")
    frames = FRAMES_T if mode != "down" else 11200
    rc, out, outf = runtool(cid, extra, frames)
    g = gates_of(out)
    if mode == "field":
        if rc == 0:
            return (cid, "tool", "MISSED", "期望闸门红却零退出")
        if g is None:
            return (cid, "tool", "BAD", "读不到闸门行：" + (out or "").strip().split(NL)[-1])
        if not g.get(spec):
            return (cid, "tool", "BAD", "红因不是指定闸门（%s=%s）：%s" % (spec, g.get(spec), out.strip().split(NL)[-1]))
        return (cid, "tool", "CAUGHT", "%s=%d 且非零退出（闸门行：%s）" % (
            spec, g[spec], [l for l in out.split(NL) if l.startswith("[闸门] V1")][:1]))
    if mode == "vac":
        if rc != 0:
            return (cid, "tool", "BAD", "按口径该绿却红：" + (out or "").strip().split(NL)[-1])
        a = open(outf, "rb").read()
        b = open(CLEAN_T, "rb").read()
        same = a == b
        return (cid, "tool", "VACUOUS" if same else "BAD",
                ("产出与短窗干净档逐字节同＝" + WHYTOOLVAC[cid]) if same else "产出竟变了，不是空变异")
    # down：工具必须绿（wDrop>0 但闸门按口径不红），下游判据必须红
    if rc != 0:
        return (cid, "tool", "BAD", "工具按口径不该红，红因：" + (out or "").strip().split(NL)[-1])
    if not g or not g.get("wDrop"):
        return (cid, "tool", "BAD", "变异没生效：wDrop=%s" % (g and g.get("wDrop")))
    d = os.path.join(BAT, "down_" + cid)
    os.makedirs(d, exist_ok=True)
    shutil.copy(outf, os.path.join(d, "p89_theta_bind_%s.jsonl" % BANDC))
    args = [sys.executable, JUDGE, "--dir=" + d, "--bands=" + BANDC, "--ignore=1,4,5,7"]
    p = subprocess.run(args, cwd=W, capture_output=True, text=True)
    if "Traceback" in (p.stderr or ""):
        return (cid, "tool", "BAD", "下游判据崩：" + (p.stderr or "").strip().split(NL)[-1])
    tl = tags(p.stdout)
    if p.returncode == 0:
        return (cid, "tool", "MISSED", "下游判据期望红却绿")
    hit = [t for t in tl if "W 行数与 P5b87" in t]
    return (cid, "tool", "CAUGHT" if hit else "BAD",
            ("L2 单独摘出来仍然抓到（摘 1/4/5/7 后红因 %s）" % (hit[:1] or tl[:1])) if hit else ("摘腿后红因不含 L2：" + str(tl[:2])))


TCASES = [
    ("t_lwrong", "field", "load", ("--mv-lwrong",)),
    ("t_dropt", "field", "pair", ("--mv-dropt",)),
    ("t_tunpaired", "vac", None, ("--mv-tunpaired",)),
    ("t_knoslot", "vac", None, ("--mv-knoslot",)),
    ("t_nosite", "vac", None, ("--mv-nosite",)),
    ("t_dropw_full", "down", None, ("--mv-dropw",)),
]
WHYTOOLVAC = {
    "t_tunpaired": ("带内四个坐标变换件（$9F30/$9F4A/$9F64/$9F7E）没有四臂之外的调用者：关掉栈过滤后"
                    "短窗 T 仍是一笔不差（1708 笔，逐字节同）⇒ 栈过滤在本观测带内不可观测；"
                    "V6 配对腿的真证人另有 t_dropt（整对里抽掉一条 ⇒ pair 闸门非零）"),
    "t_knoslot": "带内 $19 恒落 0..6（L1 的槽号违例=0 是同一事实的下游读数），关掉守卫不会有任何一笔走出守卫范围",
    "t_nosite": "站点自检只在镜像／idiom 漂移时才有牙；同一镜像下它只读不写，关掉后事件流与 meta 全部相同",
}


def run_jcase(case):
    cid, kind, mut, expect, ignore = case
    r = jmut(cid, mut, ignore)
    if r is None:
        return None
    cid, side, rc, tl, changed = r
    if kind == "CAUGHT":
        if rc == 0:
            return (cid, side, "MISSED", "期望红却绿")
        hit = [t for t in tl if expect in t]
        return (cid, side, "CAUGHT" if hit else "BAD", (hit[:1] or tl[:2]))
    if kind == "REGISTER":
        if expect is None:
            if rc != 0:
                return (cid, side, "BAD", "期望摘腿后转绿却仍红：" + str(tl[:1]))
            if not changed:
                return (cid, side, "BAD", "注入没改动件，转绿不能证明腿有牙")
            return (cid, side, "REGISTER", "注入确实改了件，摘掉该层后转绿＝这条腿是唯一证人（不是摆设）")
        hit = [t for t in tl if expect in t]
        if rc != 0 and hit:
            return (cid, side, "REGISTER", "摘掉一层后另一条独立腿仍红：" + str(hit[:1]))
        return (cid, side, "BAD", "期望另一条腿兜住，实得 rc=%s %s" % (rc, tl[:2]))
    # VACUOUS
    if rc != 0:
        return (cid, side, "BAD", "登记为盲区却红了（说明还有一条腿在读它）：" + str(tl[:1]))
    if not changed:
        return (cid, side, "BAD", "注入没改动件，绿不能算盲区证据")
    return (cid, side, "VACUOUS", WHYVAC[cid])


def tool_clean():
    rc, out, outf = runtool("clean", ())
    assert rc == 0, "短窗干净档不绿：" + (out or "")[-400:]
    rc2, out2, outf2 = runtool("clean2", ())
    assert open(outf, "rb").read() == open(outf2, "rb").read(), "短窗两跑不逐字节相同"
    return outf


if __name__ == "__main__":
    rc, out, err = judge(bands=BANDS_FULL)
    assert rc == 0, "三带缺省档不绿，电池无从谈起：" + (out + err)[-600:]
    rc2, out2, _ = judge(bands=BANDS_FULL)
    assert out == out2, "三带缺省档两跑 stdout 不逐字节相同"
    njudge = out.count("PASS [")
    CLEAN_T = tool_clean()
    res = [r for r in ThreadPoolExecutor(max_workers=JOBS).map(run_jcase, JCASES) if r]
    res += [r for r in ThreadPoolExecutor(max_workers=3).map(runtoolcase, TCASES) if r]
    cnt = {}
    print("BASE     judge %-20s 三带缺省档绿（PASS=%d）且两跑 stdout 逐字节相同" % ("三带缺省档", njudge))
    print("BASE     tool  %-20s 短窗 %d 帧绿且两跑产出逐字节相同" % ("短窗缺省档", FRAMES_T))
    cnt["BASE"] = 2
    for cid, side, cls, why in res:
        cnt[cls] = cnt.get(cls, 0) + 1
        print("%-8s %-6s %-16s %s" % (cls, side, cid, why))
    print("[电池] " + " ".join("%s=%d" % (k, v) for k, v in sorted(cnt.items())))
    bad = cnt.get("BAD", 0) + cnt.get("MISSED", 0)
    print("[结论] BAD/MISSED=%d" % bad)
    sys.exit(1 if bad else 0)
