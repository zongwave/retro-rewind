import io
# P5c14 patch 26: EXECUTED version, replaces the never-successfully-run fix25 draft
#   (fix25 kept on disk untouched as a draft, like fix18).
#   Two deltas vs fix25: (1) fix fix25's own broken rep (the model return line -- the
#   draft wrote 4 leading spaces that do not exist, so it matched 0 places and the file
#   was never written); (2) drop the SECOND minSp shorthand on that same line.
#   Intent and content are identical to fix25.  (First run of this patch then also
#   failed on the SAME family of bug -- the laws/return_condition line was written
#   with 4 leading spaces but HEAD has 2; corrected in place before the first
#   successful run, so the file on disk IS the executed version.)
# 内容意图与 fix25 相同（原 25 号说明照抄如下）：
#SUBROW 层炸出来的第二条真事实＋两处判据自身错误。
#  ★ 新事实：子链**可以多跳**。row≠0 时派发头按 row&$7F 走进别的表项，那些表项各自 `jmp $B139`
#    把记录流指针推进后再回派发头……直到某跳读到 (row&$7F)==0 命中 k0 才弹回来。
#    实测 k7／s=$0680／row=$02：hops=1，回到返回站时 $29:$2A 已是 $0682（＝子指针＋子链的 adv），
#    不是子指针本身。⇒ ① 返回条件要写成「子链整体走到 k0」，一跳版本只是 hops==0 的特例；
#    ② 「返回站处 $29:$2A 仍是子流指针」只对 hops==0 成立，多跳回来时它是被子链推进过的指针。
#  ③ minSp 的两种采样口径都不是律：参照机每指令采一次、模型每压一字节采一次，入口 sp 小时要
#    跨 $00 回绕，数值最小值≠最深点。改成两边各自数**净压栈深度**，minSp＝入口-最大深度。
#  ④ 头段/尾段/stub/k0 不在任何单个表项的 walk 节点表里 ⇒ ret 点的路径被 G10 当成越表。
#    这三段是三员共用的路径，单独走一遍并入节点表。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)

# ④ 共用段的节点表
rep('''const NODEIDX={}; for(const m of MEMBERS) NODEIDX[m.k]=new Map(m.pcs.map((p,i)=>[p,i]));''',
'''/* 派发头段／推进尾段／两个 flag stub／k0 ——这四段不在任何单个表项的 walk 里，但三员的
 * ret 点一定会经过。单独走一遍并入节点表，否则 G10 会把共用段的路径全算成「越表」。*/
const SPAN_NODES=new Set([K0]);
function walkSpan(start,pred){ let pc=start;
  for(let guard=0;guard<64;guard++){ const o=decode(pc); SPAN_NODES.add(pc);
    if(pred(o)) return; pc=(pc+o.len)&0xffff; }
  throw new Error("walkSpan 没收口：$"+hex4(start)); }
walkSpan(0xae66,(o)=>o.mn==="jmpi");
walkSpan(0xb139,(o)=>o.mn==="jmp"&&o.addr===0xae66);
walkSpan(0xb147,(o)=>o.mn==="rts");
walkSpan(0xb149,(o)=>o.mn==="rts");
const NODEIDX={}; for(const m of MEMBERS)
  NODEIDX[m.k]=new Map(m.pcs.concat([...SPAN_NODES]).map((p,i)=>[p,i]));''')

# ③ 净压栈深度：参照机侧钩子
rep('''let RUN_INT=false;
{ const proto=Object.getPrototypeOf(MACH.cpu),orig=proto.interruptSequence;
  proto.interruptSequence=function(vector,isBrk){ RUN_INT=true; return orig.call(this,vector,isBrk); }; }''',
'''let RUN_INT=false;
/* 净压栈深度：参照机每**指令**采一次 sp、模型每**字节**采一次，入口 sp 小的时候要跨 $00
 * 回绕，两种数值最小值都不是「最深点」。改成两边各自数净压栈深度（push+1/pull-1），
 * minSp＝入口-最大深度，回绕下仍然成立。*/
let RUN_TRACK=false,RUN_DEPTH=0,RUN_MAXDEPTH=0;
{ const proto=Object.getPrototypeOf(MACH.cpu);
  const op=proto.push,ol=proto.pull,orig=proto.interruptSequence;
  proto.push=function(v){ const r=op.call(this,v);
    if(RUN_TRACK){ RUN_DEPTH++; if(RUN_DEPTH>RUN_MAXDEPTH) RUN_MAXDEPTH=RUN_DEPTH; } return r; };
  proto.pull=function(){ const r=ol.call(this); if(RUN_TRACK) RUN_DEPTH--; return r; };
  proto.interruptSequence=function(vector,isBrk){ RUN_INT=true; return orig.call(this,vector,isBrk); }; }''')
rep('''  cpu.pendingNmi=false; cpu.pendingIrq=false; RUN_INT=false;   /* 不把上一点的挂起带进来 */''',
'''  cpu.pendingNmi=false; cpu.pendingIrq=false; RUN_INT=false;   /* 不把上一点的挂起带进来 */
  RUN_TRACK=true; RUN_DEPTH=0; RUN_MAXDEPTH=0;''')
rep('''  setPrg(pgSave);
  const wface=faceOf0(snap,mem.subarray(RAM_LO,RAM_LO+RAM_N));''',
'''  setPrg(pgSave); RUN_TRACK=false;
  const wface=faceOf0(snap,mem.subarray(RAM_LO,RAM_LO+RAM_N));''')
rep('''  return {cls,steps,adv:adv===null?(cpu.a&0xff):adv,xtgt,hops,minSp,returned,''',
'''  return {cls,steps,adv:adv===null?(cpu.a&0xff):adv,xtgt,hops,returned,
    minSp:(ctx.sp-RUN_MAXDEPTH)&0xff,maxDepth:RUN_MAXDEPTH,''')
# 模型侧
rep('''  let retSp=null,retP=null,minSp=sp;''','''  let retSp=null,retP=null,depth=0,maxDepth=0;''')
rep('''  const push=(v)=>{ ram[0x100|sp]=v&0xff; sp=(sp-1)&0xff; if(sp<minSp) minSp=sp; };''',
'''  const push=(v)=>{ ram[0x100|sp]=v&0xff; sp=(sp-1)&0xff;
    depth++; if(depth>maxDepth) maxDepth=depth; };''')
rep('''  const pull=()=>{ sp=(sp+1)&0xff; return ram[0x100|sp]; };''',
'''  const pull=()=>{ sp=(sp+1)&0xff; depth--; return ram[0x100|sp]; };''')
rep('''retSp,retP,wface,stores,tpath,minSp,''','''retSp,retP,wface,stores,tpath,minSp:(ctx.sp-maxDepth)&0xff,maxDepth,''')

# ② 一跳特例与多跳返回
rep('''let domainPts=0,domainRetPts=0,whyBad=0;''',
'''let domainPts=0,domainRetPts=0,whyBad=0;
/* 多跳返回的账：子链走了 hops 次推进尾才弹回来时，返回站处的 $29:$2A 是被子链推进过的指针。
 * 这里只登记 hops 分布与 (retP-sObs) 的差值分布，不做判据——推进量属于子链那一批表项。*/
const MULTIHOP={},MULTIHOP_DELTA={};''')
rep('''      if(mm.retP!==mm.sObs||mm.xtgt!==0xb139||mm.hops!==0) LAWBAD.n11++;
      if(ioFree&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }''',
'''      /* 一跳返回（hops==0）才谈得上「返回站处 $29:$2A 仍是子流指针」：多跳回来时它是
       * 被子链的推进尾推过的指针（见 MULTIHOP 登记）。*/
      if(mm.hops!==0) LAWBAD.n11++;
      else if(mm.retP!==mm.sObs||mm.xtgt!==0xb139) LAWBAD.n11++;
      if(ioFree&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }''')
rep('''    if(judgeable&&mm.cls==="ret"&&(mm.retP!==mm.sObs||mm.xtgt!==0xb139)) LAWBAD.n11++;''',
'''    if(judgeable&&mm.cls==="ret"&&mm.hops===0
      &&(mm.retP!==mm.sObs||mm.xtgt!==0xb139)) LAWBAD.n11++;
    if(mm.cls==="ret"&&mm.hops>0){ MULTIHOP[mm.hops]=(MULTIHOP[mm.hops]||0)+1;
      const dl=hex4(((mm.retP===null?0:mm.retP)-(mm.sObs===null?0:mm.sObs))&0xffff);
      MULTIHOP_DELTA[dl]=(MULTIHOP_DELTA[dl]||0)+1; }''')
rep('''  if(judgeable&&mm.cls==="ret"&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(judgeable&&mm.cls!=="ret"&&((rowM&0x7f)===0)&&mm.sObs!==null) LAWBAD.n13++;''',
'''  /* 返回条件的**一跳版本**（本模型的预测域）：行首 (row&$7F)==0 ⇔ 一跳命中 k0 弹回。
   * 行首非零不意味着不回来——那只是子链要多跳，回来与否取决于整条子流何时走到 k0，
   * 那是子链各员自己的事（SUBROW 层 27 点就是这么被机器纠正的）。*/
  if(judgeable&&mm.cls==="ret"&&mm.hops===0&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(judgeable&&((rowM&0x7f)===0)&&!(mm.cls==="ret"&&mm.hops===0)&&mm.sObs!==null) LAWBAD.n13++;''')
rep('''gate("G8-return-condition",LAWBAD.n13===0,"「回来 ⇔ 子流行首 (row&$7F)==0」双向违例 "+LAWBAD.n13);''',
'''gate("G8-return-condition",LAWBAD.n13===0,
  "一跳版「子流行首 (row&$7F)==0 ⇔ 一跳命中 k0 弹回(hops==0)」双向违例 "+LAWBAD.n13
  +"；多跳弹回另计（见 G15）");''')

# ① STAT 层的律按体内指令解释重写
rep('''    ...MEMBERS.map((m)=>need("STAT@"+m.k,64,"六个未定义/未读位逐位透传")),''',
'''    /* 入口 status 的六位（N V b I Z C；D 不在扫描位里，由 G12 单独拒判）在出口上剩几位，
     * 由体内有没有写那位的那条指令决定，不是「未读位一律透传」：
     *   N/Z/C 三员体内都被 lda/tay/cmp 重算 ⇒ 不透传；
     *   V 只有 k7 体内没有 adc/asl ⇒ k7 透传 V，k8 有一条 adc #$00、k17 有一条 adc #$02 ⇒ 不透传；
     *   b/I 三员体内都没有 php/plp/brk/rti ⇒ 全透传。
     * ⇒ 码种数 k7=2^3=8（V b I）、k8=k17=2^2=4（b I）。*/
    need("STAT@7",8,"透传 V b I（体内无 adc/asl 写 V，无 php/plp）"),
    need("STAT@8",4,"只透传 b I（体内 $B03C adc #$00 改写 V）"),
    need("STAT@17",4,"只透传 b I（体内 $B11B adc #$02 改写 V）"),''')
rep('''  laws:{return_condition:"回来 ⇔ 子流行首字节 (row&$7F)==0（asl 丢掉位 7 ⇒ 表项 0 是唯一 rts）",''',
'''  multihop:{returns:MULTIHOP,ret_minus_sub_pointer:MULTIHOP_DELTA,
    note:"hops>0 的弹回＝子链走了 hops 次推进尾才到 k0；返回站处 $29:$2A＝子指针＋子链推进量"},
  laws:{return_condition:"一跳版：子流行首 (row&$7F)==0 ⇔ 一跳命中 k0 弹回（hops==0）；"
      +"行首非零只意味着子链要多跳，回来与否看整条子流何时走到 k0（表项 0 是唯一含 rts 的）",''')

# (5) extra: the model return line has TWO minSp shorthands; the leading one must go too,
#     otherwise renaming minSp -> depth/maxDepth leaves an undefined identifier.
#     (the fix25 draft only patched the trailing one.)
rep('''xtgt:0xb139,hops:0,minSp,''','''xtgt:0xb139,hops:0,''')
io.open(p,"w",encoding="utf-8").write(s)
print("fix26（fix25 执行版）：净压栈深度／共用段节点表／一跳特例与多跳登记／STAT 律 ok")
