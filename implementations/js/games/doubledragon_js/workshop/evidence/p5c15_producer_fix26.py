"""P5c15 生产者修复 26 · 阴影只补了 k1 那条 $12 路径，k4 的 $12 仍是盲区＋G9 判据还引用已删字段

① 三方对表后只剩 k4 的 zp12 有差额。原因是阴影函数按"k1 的 $12 用来算 $bf,X 的址"写的，
   而 k4 的 $12 走的是另一条路：$af7f `ldx $12` 之后 $af81 `eor $0063,X`
   ——**同一个索引格喂给两套完全不同的寻址**（k1 零页变址回绕／k4 绝对变址不回绕）。
   ⇒ 阴影必须按"这个类在本员里驱动哪些址"来种，不能按类名一种一贴。
   补 k4：在 (0x0063 + fn($12)) 三个落点种 v6b^$a5。
   （基线自检确认这三个落点 $bb/$75/$e5 基线读不到；万一哪天读到，shadowBaseBad 会报。）

② G9 的闸门体还写着 PERTSTAT.varyOk / varyBad——这两个字段在 fix23 已经删掉了，
   `undefined===0` 恒假 ⇒ 闸门恒红，而且 note 里打出两个 "undefined"。
   这跟 fix22 的 WIT["-pos"] 是同一族：**判据引用了不存在的字段时，JS 不报错**。
   本条把判据改成新设计的三条方向，并顺手把 inert（读了但这条腿丢弃）列表公开。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()

def sub(old, new, tag):
    global src
    assert src.count(old) == 1, "锚点数 != 1: " + tag
    src = src.replace(old, new, 1)

sub("""  else if(cls==="zp12"){ for(const [,fn] of PTR_DELTAS){ const a=(0xbf+fn(base.x12))&0xff;
      ram[a]=base.bfc^0xa5; } } }""",
    """  else if(cls==="zp12"){
      /* 同一个索引格在两家驱动**不同寻址**：k1 是 $bf,X 零页变址，
       * k4 是 $af7f ldx $12 之后的 $0063,X 绝对变址 ⇒ 阴影按成员分开种。*/
      for(const [,fn] of PTR_DELTAS){
        if(mk===1) ram[(0xbf+fn(base.x12))&0xff]=base.bfc^0xa5;
        if(mk===4) ram[(0x0063+fn(base.x12))&0xffff]=base.v6b^0xa5; } } }""", "shadow_k4")
sub("function shadowPlant(ram,base,cls){", "function shadowPlant(ram,base,cls,mk){", "shadow_sig")
sub("function perturbedSig(base,cls,fn){ const c2=Object.assign({},base.ctx,{sb:base.ctx.sb.slice()});",
    "function perturbedSig(base,cls,fn){ const c2=Object.assign({},base.ctx,{sb:base.ctx.sb.slice()});", "noop")
src = src.replace("shadowPlant(ram2,base.ctx,cls);", "shadowPlant(ram2,base.ctx,cls,base.ctx.k);", 1)
src = src.replace("shadowPlant(ramS,base.ctx,cls);", "shadowPlant(ramS,base.ctx,cls,base.ctx.k);", 1)

# ② G9 判据体重写
i = src.index('gate("G9-read-set-closure",')
j = src.index('gate("G10-path-closure"')
src = src[:i] + '''/* G9 三条方向（fix23 立的设计，fix24/fix26 补齐口径）：
 *   (a) 漏读方向：律在本探针没读的格 ⇒ 三种扰动必须全无反应；
 *   (b) 类级正向＋(c) 三方对表：READABLE 契约 ⟺ 律的读集 ⟺ 机器证实的读集；
 *   外加阴影自检（阴影不许改变基线签名）。
 * inert（读了但这条腿把它丢弃）只公开不判死——它是腿语义的正面证据。*/
gate("G9-read-set-closure",
  PERTSTAT.deadBad===0&&PERTSTAT.shadowBaseBad===0&&READ_CONTRACT_BAD.length===0,
  "读集闭合：扰动 "+PERTSTAT.runs+" 次（探针 "+PROBES[1].length+"/"+PROBES[2].length+"/"+
  PROBES[3].length+"/"+PROBES[4].length+" 根 × 每类 "+PERT_DELTAS.length+" 种扰动）；"
  +"(a) 漏读违例 "+PERTSTAT.deadBad+" ["+PERTSTAT.deadBadList.slice(0,8).join(" ")+"]；"
  +"负例（律说没读、三种扰动全无反应）"+PERTSTAT.deadOk+
  "；inert（律读了、这条腿丢弃）"+PERTSTAT.inert+" 例，样例 ["
  +PERTSTAT.inertList.slice(0,10).join(" ")+"]；同址别名豁免 "+PERTSTAT.aliasSkip+
  "；未种进 RAM 豁免 "+PERTSTAT.unplanted+"；阴影污染基线 "+PERTSTAT.shadowBaseBad+
  "；(b)(c) 三方对表违例 "+READ_CONTRACT_BAD.length+" "+JSON.stringify(READ_CONTRACT_BAD));
'''+src[j:]
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
