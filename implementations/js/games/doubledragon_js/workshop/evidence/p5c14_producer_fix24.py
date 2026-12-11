import io
# P5c14 补丁 24：第一轮全量跑出来的四条判据自身错误（不是机器错，是判据与模型错）。
#  ① 栈律写错了。三员在 jsr 前**净**压两字节（体内 pha 三条、jsr 前 pla 回一条），所以
#     返回站 sp＝入口-2，minSp＝入口-4；旧 bal() 把两者都写成入口-4 ⇒ 6589 个 ret 点全红。
#     机器读数给的正是 -2（retSp=$FB，入口 $FD），这条以机器为准改。
#  ② 模型给 cmp 写了 V。参照机 core/cpu/mos6502.js:122 `cmp(r,v){c=..;nz(..);}` 不碰 V，
#     真 6502 也不碰 V——STAT 层 64 组入口状态只出 8 个码、以及 46 点 status 位差全在这。
#     （又一次「写错的语义比没转写更坏」：漏转写只是不判，错转写会造出假失配。）
#  ③ 结构律（还原／栈／返回站／adv）在 md 分支没按出口分类守卫 ⇒ 机器判 left/budget 的点
#     被当成违反 N9..N12。改成只在 cls=="ret" 的点上判。
#  ④ 长链跑动时 PPU 会把 NMI/IRQ 挂上来，服务程序的路径与写入都不是本通道口径。
#     挂 interruptSequence 钩子，落中断的点整点转观察（P5c13「站内落中断整站不判」同族）。
#  另：节点路径越表只对 ret 点成立（chain 点本来就会走进别的表项体内）；模型不再硬填 minSp。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)

# ① 栈律
# ① 栈律：整段注释＋bal() 一起换（按锚点切，避免注释正文逐字对不上）
a=s.index("/* 返回现场与出口 sp 的"); b=s.index("const bal=(spEntry)=>(spEntry-4)&0xff;")
b=s.index("\n",b)+1
s=s[:a]+"""/* 栈律的**唯一**算式（写成一处的理由是「两处各写一遍就会有一处写错」）。
 * 三员体内都是 pha 三条、jsr 前 pla 回一条 ⇒ 进 jsr 时净压两字节：
 *   返回站 sp＝入口-2 ；minSp＝入口-4（jsr 再压两字节，此刻最深）；出口 sp＝入口。
 * 工具第一版把两者都写成 入口-4 ⇒ 6,589 个 ret 点全红；机器读数（入口 $FD、返回站 $FB、
 * 最深 $F9）才是这条的证人。*/
const retSpWant=(spEntry)=>(spEntry-2)&0xff;
const minSpWant=(spEntry)=>(spEntry-4)&0xff;
"""+s[b:]
rep("const minSpOf=(ctx)=>(ctx.sp-4)&0xff;\n","")
rep('''retSp,retP,wface,stores,tpath,
    pEntry29:ram0[0x29],pEntry2a:ram0[0x2a],spEntry:ctx.sp&0xff}; }''',
'''retSp,retP,wface,stores,tpath,minSp,
    pEntry29:ram0[0x29],pEntry2a:ram0[0x2a],spEntry:ctx.sp&0xff}; }''')
rep('''  let retSp=null,retP=null;''','''  let retSp=null,retP=null,minSp=sp;''')
rep('''  const push=(v)=>{ ram[0x100|sp]=v&0xff; sp=(sp-1)&0xff; };''',
'''  const push=(v)=>{ ram[0x100|sp]=v&0xff; sp=(sp-1)&0xff; if(sp<minSp) minSp=sp; };''')
rep('''  return {cls:"ret",steps,status,sp,adv:a&0xff,xtgt:0xb139,hops:0,minSp:(ctx.sp-4)&0xff,''',
'''  return {cls:"ret",steps,status,sp,adv:a&0xff,xtgt:0xb139,hops:0,minSp,''')
# 模型侧 minSp 变量名与 ram0 冲突检查：上面 push 里已跟踪
rep('''      case 0x65: case 0x69:{ const m2=o.md==="z"?ram[o.zp]:o.imm,r=a+m2+st.c;
        st.v=((~(a^m2)&(a^r))>>7)&1; st.c=r>0xff?1:0; a=sz(r); break; }   /* adc     */''',
'''      case 0x65: case 0x69:{ const m2=o.md==="z"?ram[o.zp]:o.imm,r=a+m2+st.c;
        st.v=((~(a^m2)&(a^r))>>7)&1; st.c=r>0xff?1:0; a=sz(r); break; }   /* adc     */''')
rep('''      case 0xc9:{ const m2=o.imm,r=(a-m2)&0xff; st.c=a>=m2?1:0;
        st.v=((a^m2)&(a^r))>>7&1; sz(r); break; }              /* cmp #     */''',
'''      case 0xc9:{ const m2=o.imm; st.c=a>=m2?1:0; sz((a-m2)&0xff); break; }
        /* cmp # 不碰 V——参照机 core/cpu/mos6502.js:122 与真 6502 一致。
         * 模型第一版顺手算了 V，STAT 层因此只出 8 个码、46 点出现假失配。*/''')

# ④ 中断检测
rep('''const MACH=newMachine();''',
'''const MACH=newMachine();
/* 中断检测：跑一条长链时 PPU 会把 NMI/IRQ 挂到 cpu.pendingNmi/pendingIrq 上，服务程序的
 * 路径与 RAM 写入都不是本通道口径（P5c13「站内落中断的站整站不判」同族）。钩在
 * interruptSequence 上，落中断的点整点转观察、只统计。*/
let RUN_INT=false;
{ const proto=Object.getPrototypeOf(MACH.cpu),orig=proto.interruptSequence;
  proto.interruptSequence=function(vector,isBrk){ RUN_INT=true; return orig.call(this,vector,isBrk); }; }''')
rep('''  mem.set(ram.subarray(0,RAM_N),RAM_LO);''',
'''  mem.set(ram.subarray(0,RAM_N),RAM_LO);
  cpu.pendingNmi=false; cpu.pendingIrq=false; RUN_INT=false;   /* 不把上一点的挂起带进来 */''')
rep('''    p29:mem[0x29],p2a:mem[0x2a],p2b:mem[0x2b],p2c:mem[0x2c],
    pEntry29:en29,pEntry2a:en2a,spEntry:ctx.sp&0xff}; }''',
'''    p29:mem[0x29],p2a:mem[0x2a],p2b:mem[0x2b],p2c:mem[0x2c],
    pEntry29:en29,pEntry2a:en2a,spEntry:ctx.sp&0xff,intr:RUN_INT}; }''')

# ③ 守卫与口径
rep('''  const clauses=lawClauses(ctx,ram,d), lawDomain=ioFree&&clauses.length===0;''',
'''  const clauses=lawClauses(ctx,ram,d), lawDomain=ioFree&&clauses.length===0;
  const intFree=!mm.intr, judgeable=lawDomain&&intFree;''')
rep('''  let md=null,cm="",cd="",bad=[],why="predict";
  if(clauses.length) why="domain";
  else if(!ioFree) why="io";''',
'''  let md=null,cm="",cd="",bad=[],why="predict";
  if(clauses.length) why="domain";
  else if(!intFree) why="int";
  else if(!ioFree) why="io";''')
# （模型调用本来就挂在 why 链的 else 上：上一条 rep 加了 int 一级，非 judgeable 自然不预测）
rep('''    if(mm.cls!=="ret") LAWBAD.n13++;                     /* 预测会回来，机器却没回来 */
    if(mm.p29!==mm.pEntry29||mm.p2a!==mm.pEntry2a) LAWBAD.n9++;
    if(mm.retSp!==bal(mm.spEntry)||mm.minSp!==bal(mm.spEntry)||mm.sp!==mm.spEntry) LAWBAD.n10++;
    if(mm.retP!==mm.sObs||mm.xtgt!==0xb139||mm.hops!==0) LAWBAD.n11++;
    if(ioFree&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++;''',
'''    if(mm.cls!=="ret") LAWBAD.n13++;                     /* 预测会回来，机器却没回来 */
    /* 结构律只在「机器确实回到了自己的返回站」的点上成立：left/budget/crash 那三类现场
     * 根本没走到还原，拿它们判 N9..N12 是判据自己造反例。*/
    if(mm.cls==="ret"){
      if(mm.p29!==mm.pEntry29||mm.p2a!==mm.pEntry2a) LAWBAD.n9++;
      if(mm.retSp!==retSpWant(mm.spEntry)||mm.minSp!==minSpWant(mm.spEntry)
        ||mm.sp!==mm.spEntry) LAWBAD.n10++;
      if(mm.retP!==mm.sObs||mm.xtgt!==0xb139||mm.hops!==0) LAWBAD.n11++;
      if(ioFree&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }''')
rep('''    if(lawDomain&&mm.cls==="ret") LAWBAD.n13++;          /* 说不预测，机器却回来了 */
    if(mm.cls==="ret"&&(mm.p29!==mm.pEntry29||mm.p2a!==mm.pEntry2a)) LAWBAD.n9++;
    if(mm.cls==="ret"&&(mm.retSp!==bal(mm.spEntry)||mm.minSp!==bal(mm.spEntry)
      ||mm.sp!==mm.spEntry)) LAWBAD.n10++;
    if(mm.cls==="ret"&&(mm.retP!==mm.sObs||mm.xtgt!==0xb139)) LAWBAD.n11++;
    if(ioFree&&mm.cls==="ret"&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }''',
'''    if(judgeable&&mm.cls==="ret") LAWBAD.n13++;          /* 说不预测，机器却回来了 */
    if(judgeable&&mm.cls==="ret"
      &&(mm.p29!==mm.pEntry29||mm.p2a!==mm.pEntry2a)) LAWBAD.n9++;
    if(judgeable&&mm.cls==="ret"&&(mm.retSp!==retSpWant(mm.spEntry)
      ||mm.minSp!==minSpWant(mm.spEntry)||mm.sp!==mm.spEntry)) LAWBAD.n10++;
    if(judgeable&&mm.cls==="ret"&&(mm.retP!==mm.sObs||mm.xtgt!==0xb139)) LAWBAD.n11++;
    if(judgeable&&ioFree&&mm.cls==="ret"&&mm.adv!==advWant(ctx,ram,m)) LAWBAD.n12++; }''')
rep('''  if(lawDomain&&mm.cls==="ret"&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(lawDomain&&mm.cls!=="ret"&&((rowM&0x7f)===0)&&mm.sObs!==null) LAWBAD.n13++;''',
'''  if(judgeable&&mm.cls==="ret"&&((rowM&0x7f)!==0)) LAWBAD.n13++;
  if(judgeable&&mm.cls!=="ret"&&((rowM&0x7f)===0)&&mm.sObs!==null) LAWBAD.n13++;''')
rep('''  for(const pc of mm.pcs){ const i=NODEIDX[m.k].get(pc);
    if(i===undefined){ PATHBAD[m.k]++; } else MCOV[m.k].add(pc); }''',
'''  /* 节点覆盖对所有出口类都算（机器真跑过就算覆盖）；「路径越出已证节点表」只对 ret 点判：
   * chain 点本来就会走进别的表项体内，那不是在打本员的体。*/
  for(const pc of mm.pcs){ const i=NODEIDX[m.k].get(pc);
    if(i===undefined){ if(mm.cls==="ret") PATHBAD[m.k]++; } else MCOV[m.k].add(pc); }''')
rep('const OBS_ALLOWED={domain:1,io:1,row:1,fence:1};   /* 观察点的四种有归属原因 */',
    'const OBS_ALLOWED={domain:1,io:1,row:1,fence:1,int:1};   /* 观察点的五种有归属原因 */')
# 闸门文案里的栈律表述
rep('''gate("G5-stack-law",LAWBAD.n10===0,"栈平衡（返回站 sp＝出口 sp＝入口、minSp＝入口-4）违例 "+LAWBAD.n10);''',
'''gate("G5-stack-law",LAWBAD.n10===0,
  "栈平衡（返回站 sp＝入口-2／minSp＝入口-4／出口 sp＝入口）违例 "+LAWBAD.n10);''')
rep('''    balance:"返回站 sp＝入口 sp-4＝minSp；出口 sp＝入口 sp（体内两 pha＋jsr 两压）",''',
'''    balance:"返回站 sp＝入口-2（体内 pha 三条、jsr 前 pla 回一条 ⇒ 净压两字节）；"
      +"minSp＝入口-4（jsr 再压两字节）；出口 sp＝入口",''')
io.open(p,"w",encoding="utf-8").write(s)
print("栈律/cmp V/出口分类守卫/中断检测 ok")
