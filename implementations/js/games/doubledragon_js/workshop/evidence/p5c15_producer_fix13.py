"""P5c15 生产者修复 13 · 三处"判据引用了不存在的累计器"＋带外证人从没累计

① `CLDIST` 从没定义（add3 的 G10 note 直接引用它）⇒ 一跑到 G10 就 ReferenceError。
   这是"闸门文本引用统计量、统计量却没人写"的通用形态：判据看着很完整，
   实际靠一个空变量撑着。补 CLDIST（出口类分布），它同时是 G10 与观察点归属的公开账。
② `WIT.outside`（成员判定的**带外**证人）在 add 前就登记在 WIT 里，但 one() 只累计
   lit/band 两类 ⇒ `WIT.outside>0` 这条判据永远为假。G4 要求带外证人，
   因为"从没被否定过"的判定集等于没验：只看到命中，看不到不命中，
   带边界 [3,6) 与字面量集都可能是我编的。
   修法＝正腿里既不是 lit 也不是 band 的那一类显式记 outside，不靠"剩下的就是 outside"
   的减法（减法会让 law.tested 为 null 的负腿混进来）。
③ 闸门结果此前不落任何输出（工具静默跑完）——按"每落地一件可独立验证的产物"的纪律，
   先把闸门打印接上，文件写出在 add4。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
def sub(old, new, tag):
    global src
    assert src.count(old) == 1, "锚点数 != 1: " + tag
    src = src.replace(old, new, 1)

sub('const OBS_WHY={}; const OBS_ALLOWED={io:1,intr:1};',
    'const OBS_WHY={}; const OBS_ALLOWED={io:1,intr:1};\n'
    'const CLDIST={};                       /* 出口类分布：G10 与观察归属都读它 */', "cldist")
sub('  const cm=codeOf(mm,!!md);',
    '  CLDIST[mm.cls]=(CLDIST[mm.cls]||0)+1;\n'
    '  const cm=codeOf(mm,!!md);', "cldist_count")
sub("""      if(law.tested!==null&&law.hitKind==="lit"){ const key=hex(law.tested&0x7f);
        WIT.lit[key]=(WIT.lit[key]||0)+1; }
      else if(law.tested!==null&&law.hitKind==="band"){ const key=hex(law.tested&0x7f);
        WIT.band[key]=(WIT.band[key]||0)+1; }""",
    """      if(law.tested!==null&&law.hitKind==="lit"){ const key=hex(law.tested&0x7f);
        WIT.lit[key]=(WIT.lit[key]||0)+1; }
      else if(law.tested!==null&&law.hitKind==="band"){ const key=hex(law.tested&0x7f);
        WIT.band[key]=(WIT.band[key]||0)+1; }
      /* 带外证人：正腿里既不是字面量也不在带内。**不许**用"剩下的都是 outside"的减法——
       * 负腿的 tested 是 null，减法会把负腿混成带外证人。*/
      else if(law.tested!==null) WIT.outside++;""", "outside_witness")
src += ('\nprocess.stdout.write(G.map((g)=>(g.ok?"PASS ":"FAIL ")+g.id+"  "+g.note).join("\\n")+"\\n"\n'
        '  +"points="+points+" 判定="+(points-obsOnly)+" 观察="+obsOnly+" fails="+fails.length+"\\n");\n')
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
