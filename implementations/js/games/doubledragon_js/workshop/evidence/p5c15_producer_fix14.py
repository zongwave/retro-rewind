"""P5c15 生产者修复 14 · 操作码白名单按**助记符**回查操作码（必然错）＋失配点没打印

① G0 那条"越出 28 操作码白名单 21 个"是判据自己算错，不是 ROM 变了：
   本文件 m.ops 存的是**助记符**，我用 `SPEC.findIndex(助记符相同)` 反查操作码——
   一个助记符对应多个操作码（lda 有 $A5/$B5/$A9/$BD/$B1…），findIndex 只会命中第一个，
   于是"lda"永远被当成 #$A9 去比白名单 ⇒ 21 个假越界。
   白名单本来就是**操作码**集合，正确做法是从节点集里直接收 op，不做助记符往返。
   这类错的特征与 fix8/fix12 同族：绕一道反查，就把"多对一"变成了"一对一"。

② fails 一条都没打印（只知道 3387 个），无法定位。补首 6 条详单，
   并把差异位翻成**列名**——只给下标数的失配报告，读的人还得自己数偏移，
   数错一次就会去查错的那一列。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
def sub(old, new, tag):
    global src
    assert src.count(old) == 1, "锚点数 != 1: " + tag
    src = src.replace(old, new, 1)

sub("""const OPS_OUTSIDE_OP=OPS_USED.map((mn)=>SPEC.findIndex((e)=>e.split(",")[0]===mn))
  .filter((op)=>op>=0&&!WHITELIST.has(hex(op)));""",
    """/* ★白名单是**操作码**集合：直接从节点集收 op，不经助记符反查（一个助记符多个 op）*/
const OPS_USED_OP=[...new Set(MEMBER_SPEC.flatMap((m)=>m.pcs.map((pc)=>PRG[pc])))].sort((a,b)=>a-b);
const OPS_OUTSIDE_OP=OPS_USED_OP.filter((op)=>!WHITELIST.has(hex(op)));""", "opcode_whitelist")

# 差异位 → 列名
sub("const CLS_CODE={exit:0,left:1,budget:2,crash:3,intr:4};",
    """const COL_AT=[]; for(const [n,o,wd] of CODE_FIELDS) for(let i=0;i<wd;i++) COL_AT.push(n);
const CLS_CODE={exit:0,left:1,budget:2,crash:3,intr:4};""", "col_at")

src += ('''if(fails.length){ const grp={}; for(const f of fails){ const cols=[...new Set(f.bad.map((i)=>COL_AT[i]))].join("+");
    grp[cols]=(grp[cols]||0)+1; }
  process.stdout.write("\\n失配按差异列归类："+Object.entries(grp).sort((a,b)=>b[1]-a[1])
    .map(([c,n])=>c+"×"+n).join("  ")+"\\n");
  for(const f of fails.slice(0,4))
    process.stdout.write("FAIL k="+f.k+" inp="+f.inp+"\\n  机器 "+f.cm+"\\n  模型 "+f.cd
      +"\\n  差异列 "+[...new Set(f.bad.map((i)=>COL_AT[i]))].join(",")+"\\n"); }
''')
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
