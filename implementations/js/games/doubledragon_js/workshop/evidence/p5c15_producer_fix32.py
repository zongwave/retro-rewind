#!/usr/bin/env python3
"""P5c15 生产者修复 32 · add8 自己犯了它正要修的那个错：G17 的闸门没接线

add8 把 G17 的重做（逐(探针×位) 三分类＋写作集双向预测）整套计算写进了文件，也把 G16 的
gate() 接上了，**唯独没给 G17 写 gate()**。跑出来的 PASS 列表里根本没有 G17 这一条——这正是
本批立论要修的那个旧缺陷（"算完没有任何闸门读它 ⇒ 判据没接线＝判据不存在"）在同一天、同一个
批次里复发。区别只在于这次是靠自己核对闸门条数发现的，而不是留给下一批。

修法＝把 G17 的闸门接上，并把三条"不许空转"的判据一并挂上去：
  ① 判决行数必须＝探针数 × 扫描位数（少一行＝某一格根本没算，闸门却可能照样通过）；
  ② 三分类里任何一类零证人 ⇒ 那一档是空转判据，必须补探针或显式登记为什么本带走不到；
  ③ 出口类不全是 exit 的机器运行必须为 0（否则扫的就不是一条完整路径）。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
ANCH = "/* ── G18 判据可证伪性 ─"
GATE = '''/* ★fix32：这条闸门是 add8 漏接的。add8 重做了 G17 的计算侧却没写 gate()，
 * 于是"status 位分类"又一次成了算完就丢的死数据——与它正要修的旧缺陷同族。
 * 三条反空转判据：判决行数＝探针数×位数（缺一格就红）／三分类每类都要有证人
 * （零证人的档必须显式登记）／机器出口类必须全是 exit（否则扫的不是完整路径）。*/
gate("G17-status-bit-classes",
  STAT_BAD.length===0&&STATEXITBAD===0&&STATRUN>0
  &&STATROWS_OUT.length===PROBES_N17*BITSCAN.length,
  "status 位分类（逐(探针×位)，不是逐成员——旧 PASSTHRU_DECL 按成员登记把 C 误列进 k3/k4）："+
  "机器跑 "+STATRUN+" 次，出口类不是 exit 的 "+STATEXITBAD+" 次（应 0）；判决行 "+STATROWS_OUT.length
  +"＝探针 "+PROBES_N17+" × 位 "+BITSCAN.length+"；三分类证人 pass="+CLS_WIT.pass+" const="
  +CLS_WIT.const+" dep="+CLS_WIT.dep+"（零证人的档必须登记，现登记 "+JSON.stringify(CLASS_ZERO_DECL)
  +"）；pathDrift "+STAT_DRIFT+" 声明 "+JSON.stringify(DRIFT_DECL)
  +"（默认空集＝每条探针的 64 个入口必须走同一条路）；不可观测位点名 "+JSON.stringify(BIT_BLIND)
  +"；透传读数（逐员逐位列探针 tag，整员透传才写全部N）"+MEMBER_SPEC.map((m)=>"k"+m.k+"{"
    +BITSCAN.map((b)=>BITNAME[b]).filter((nm)=>PASS_BY[m.k][nm].length)
    .map((nm)=>nm+"@"+(PASS_BY[m.k][nm].length===PROBES[m.k].length?"全部"+PROBES[m.k].length
      :PASS_BY[m.k][nm].join(","))).join(" ")+"}").join(" ")
  +"；dep 明细（依赖集只允许 {C}，体内只有 adc/sbc 把入口标志位吃进算术）"
  +JSON.stringify(STATROWS_OUT.filter((r)=>r.cls==="dep").map((r)=>"k"+r.k+"/"+r.tag+"/"+r.bit
    +"←"+r.D.join("+")+"@"+r.constVal))
  +"；const 定值分布 "+JSON.stringify(Object.fromEntries(BITSCAN.map((b)=>[BITNAME[b],
    [...new Set(STATROWS_OUT.filter((r)=>r.cls==="const"&&r.bit===BITNAME[b]).map((r)=>r.constVal))])))
  +"；写作声明里从未成为任何一位**最后写手**的条目（只登记，不当判据——与 G11_FULLMIS 同口径）"
  +JSON.stringify(WRIT_NOWIT)
  +"；违例 "+STAT_BAD.length+" "+JSON.stringify(STAT_BAD.slice(0,8)));
'''
assert src.count(ANCH) == 1, "锚点命中 %d 次（应 1）" % src.count(ANCH)
i = src.index(ANCH)
src = src[:i] + GATE + src[i:]
after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
