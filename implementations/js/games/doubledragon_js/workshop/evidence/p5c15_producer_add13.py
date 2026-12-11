#!/usr/bin/env python3
"""add13·汇总行把"点级失配"和"闸门红没红"混成一个读数——列名与列数一起改，并给登记表上自检

起因不是猜的，是 add12b 反向验证那一次现场看到的：往记账挂钩注入假读之后
`FAIL G13-io-domain` 明明印出来了，`process.exitCode` 也是 1，**可末行照样印 `fails=0`**。
`fails` 从来都只是 G2 的点级失配（`gate("G2-...",fails.length===0&&...)`），列名却长得像
"总共几个失败"——而 stdout 与人眼最后接触的就是这一行，日志 grep 也常常只看末行。
⇒ 这跟 fix39（`判定=points-obsOnly` 把观察减两遍）同一族：**一个名字挂着两个量，
   其中一个还是空的**；上一批靠"多印一列＋硬自检"收的口子，这一批照同一形状收。

三件事：① `fails=` 改名 `点失配=`（点级失配是 G2 的私有量，不许冒充总失败数）；
② 末行补 `闸门=P/T PASS`，一旦有红条目把 id 直接列在行里——**这一列由 G 本身算出来**，
   不是把"19"抄成第二个地方再抄一遍；③ 登记表自检：条数≠唯一 id 数或条数为零即抛
   （id 重复会让一条 FAIL 被同名的另一条盖掉，那时全绿也不再说明任何事）。
顺带把 `evidence/p5c15_gate.txt` 头两行注记里写死的"探针 12/3/10/12=37 根  闸门 19 条"换成
指向工具正文的指针：条数与 PASS 数现在末行自己印，探针根数在 G9/G12 注记里；注记只留静态形状。

零规则落地：不命名 R-*、Game::tick() 不接线、领域 crate 零改动；点行不许变（本件只动末行与注记）。
"""
import hashlib, os, pathlib, subprocess, sys
TOOL = pathlib.Path("tools/arithgrid.js")
GATEF = pathlib.Path("evidence/p5c15_gate.txt")
GATE = pathlib.Path("tools/.syntax_gate_tmp.js")
EXPECT_TOOL = "a91bf7ac3c1d5a7c173111b2494f528390571b2d1fb7bf8653b684e8c2082893"
EXPECT_GATEF = "61a9ad5c264b122a2abfe3cdbe7f62230a84a7e4211f1871345a489fe16d788a"
S1_OLD = r'''const GTEXT=G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\n")+"\n"
  +"points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly
  +" 点行="+LAYER_POINTS.length+" fails="+fails.length+"\n";'''
S1_NEW = r'''/* ★末行那两个量必须分开说。`fails` 只是 **G2 的点级失配**，不是"闸门红了几条"——这个形状是
 * add12b 做反向验证时看清楚的：注入假读之后 G13 已经 FAIL、退出码也是 1，可 stdout 的最后一行
 * 照样印 `fails=0`，而人（和日志）最后看的就是这一行。⇒ ① 列名改成 `点失配=`（说清它属于谁）；
 * ② 补一列 `闸门=P/T PASS`，红的条目把 id 直接列出来；③ 登记表自身上自检：id 一旦重复，一条
 * FAIL 会被同名的另一条盖掉——那是比漏判更糟的形状，因为它让"我看到全绿"这句话失去意义。*/
const GIDS=new Set(G.map((g)=>g.id));
if(G.length===0||GIDS.size!==G.length)
  throw new Error("闸门登记表有问题：条数 "+G.length+"，唯一 id "+GIDS.size
    +"（id 重复＝一条 FAIL 会被同名的另一条盖掉，汇总数与退出码都不再可信）");
const GPASS=G.filter((g)=>g.ok).length;
const GTEXT=G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\n")+"\n"
  +"points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly
  +" 点行="+LAYER_POINTS.length+" 点失配="+fails.length
  +" 闸门="+GPASS+"/"+G.length+" PASS"
  +(GPASS===G.length?"":"　红： "+G.filter((g)=>!g.ok).map((g)=>g.id).join(" ")
    +"（点失配＝G2 的点级失配，与闸门红不红是两个量；权威判据是本列与退出码）")+"\n";'''

S2_OLD = r'''# ROM md5=b83eaf48d6047101ad604c830ba44e3a  表 $ae79 18 项  k0=$ae9d 终止者  家族窗 $ae66-$b14b  步数预算 140  探针 12/3/10/12=37 根  闸门 19 条'''
S2_NEW = r'''# ROM md5=b83eaf48d6047101ad604c830ba44e3a  表 $ae79 18 项  k0=$ae9d 终止者  家族窗 $ae66-$b14b  步数预算 140  ★探针根数／闸门条数／PASS 数以工具正文为准：闸门条数与 PASS 数在末行（add13 起印“闸门=P/T PASS”），探针根数见 G9/G12 注记——本注记不写死这两个数，写死过一次，换带之后就会变成第二句假话'''

def sha(b): return hashlib.sha256(b).hexdigest()
raw = TOOL.read_bytes(); before = sha(raw)
rawG = GATEF.read_bytes(); beforeG = sha(rawG)
if before != EXPECT_TOOL:
    print("工具改前哈希不等于 EXPECT_TOOL＝本件没接在 add12b 入库态上跑（生产者不幂等）。"
          "\n  期望", EXPECT_TOOL[:8], "\n  实得", before[:8]); sys.exit(1)
if beforeG != EXPECT_GATEF:
    print("证据闸门文本改前哈希不等于 EXPECT_GATEF＝它不是 add12b 那一份（头三行注记被谁动过？）。"
          "\n  期望", EXPECT_GATEF[:8], "\n  实得", beforeG[:8]); sys.exit(1)
src = raw.decode("utf8"); srcG = rawG.decode("utf8")
bad = []
for tag, o, s2 in (("S1", S1_OLD, src), ("S2", S2_OLD, srcG)):
    if s2.count(o) != 1: bad.append("%s 锚点命中 %d 次：%s" % (tag, s2.count(o), o[:70]))
if bad:
    print("PASS1 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS1 ok：两处锚点各唯一命中")
src = src.replace(S1_OLD, S1_NEW); srcG = srcG.replace(S2_OLD, S2_NEW)
# ── PASS2：本件的缺陷形状＝"一个列名挂两个量"＋"注记写死读数" ─────────────────────────
if '" fails="+fails.length' in src: bad.append("末行仍写 fails=：列名没改，读的人还会当成总失败数")
if '" 点失配="+fails.length' not in src: bad.append("缺 点失配= 这一列")
if '" 闸门="+GPASS+"/"+G.length+" PASS"' not in src:
    bad.append("缺 闸门=P/T PASS 这一列（必须由 G 现算，不许把条数再抄一遍）")
for need in ("GIDS.size", "GPASS"):
    if need not in src: bad.append("缺 %s：登记表自检或 PASS 计数没落地" % need)
if "闸门 19 条" in srcG: bad.append("注记里还写着\"闸门 19 条\"＝写死条数，加一条闸门就变假话")
if "12/3/10/12=37 根" in srcG: bad.append("注记里还写着\"12/3/10/12=37 根\"＝同上，探针根数以正文为准")
if len(srcG.split("\n")[2]) < 10: bad.append("注记第三行被改动（本件只许动第二行）")
lines = src.split("\n")
for i in range(len(lines) - 1):
    a, b2 = lines[i].rstrip(), lines[i + 1].strip()
    if a.endswith('"') and not a.endswith('+"') and b2.startswith('"'):
        bad.append("疑似相邻字符串字面量（漏 +）：第 %d/%d 行" % (i + 1, i + 2))
if bad:
    print("PASS2 FAIL"); [print("  ", x) for x in bad]; sys.exit(1)
print("PASS2 ok：列名/列数都改到位，注记不再写死读数，无相邻字面量")
out = src.encode("utf8"); after = sha(out); assert after != before
GATE.write_bytes(out)                      # ★先过门再写盘
g = subprocess.run(["node", "--check", str(GATE)], capture_output=True, text=True)
if g.returncode:
    print("语法门 FAIL（正式文件未写）rc=", g.returncode); print(g.stderr[:2500])
    os.remove(GATE); sys.exit(2)
TOOL.write_bytes(out)
assert sha(TOOL.read_bytes()) == after == sha(GATE.read_bytes())
os.remove(GATE)
outG = srcG.encode("utf8"); afterG = sha(outG); assert afterG != beforeG
GATEF.write_bytes(outG)
assert sha(GATEF.read_bytes()) == afterG
print("node --check rc= 0  语法门 PASS（临时件已清理）")
print("工具 sha256 改前", before); print("工具 sha256 改后", after)
print("证据闸门文本 sha256 改前", beforeG[:8], "改后", afterG[:8], "（还要重跑工具后 tail -n +4 cmp）")
