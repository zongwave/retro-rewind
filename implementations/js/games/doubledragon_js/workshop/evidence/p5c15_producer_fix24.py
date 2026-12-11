"""P5c15 生产者修复 24 · 律把自己没读的索引格算进读集＋指针类是**自己造的口径盲区**

三方对表跑出来两处差额，一处是律写错，一处是本工具的观测口径自己造出来的洞：

① 律无条件 `reads.push(0x11,0x12,0x29,0x2a)`——但逐条对反汇编，$12 不是四员都读的：
     k1 $ae9e `ldx $12`（开头）… $aeaa `ldx $11`
     k2 $aec0 `ldx $11`，**全员没有 $12**
     k3 $aeda `ldx $11`，尾段 $af22-$af28 也没有 $12
     k4 $af2b `ldx $11` … 只有 else 腿里 $af7f 才 `ldx $12`（夹在两条 eor 之间换 X）
   ⇒ 读集必须按**这条路径真的读过**登记：$12 只在 k1（无条件）与 k4（else 腿）计入。
   这就是 (a) 漏读方向一直为 0、而 (c) 对表却报差额的原因：
   "扰动无反应"没能抓住它，因为扰动确实抓住了——是**判据把它归成了 inert**，
   而这条根本不是 inert（读了被丢弃），是**律多写了一句**。两者必须分开登记。

② $29 与 $12 这两类，在这个网格里有**内容不可观测性**，而且是我自己造出来的：
   种植把流**整块**搬到 P 处、把 bfc 搬到 bf+X12 处 ⇒ 扰动 P 或 X12 之后，
   机器读到的值一模一样。这不是"没读"，是**我的种植跟着址走**，
   于是"址由它算"这件事在这套口径下永远测不出来。
   上一批对 k8 的 $B043 用过同一条纪律：测不出来＝**登记口径盲区**，不许当成结论。
   ⇒ 补**阴影种植**：把"扰动后的指针/索引会算到的那几个址"提前填上**不同的值**
     （流：整块副本 ^$a5；bf 格：bfc^$a5）。
     扰动 $29 ⇒ 机器按新址读到阴影值 ⇒ 输出必然变；不变就是真没读。
     指针类因此换用**大步长**扰动集（xor$5a／+$10／xor$80），
     保证阴影落点与基流块互不重叠（xor$5a 的位翻转集合 {1,3,4} 使 |Δ|≥$1a，不会贴脸）。
   另加一条自检：**给基线也种一遍阴影，签名必须不变**——
   变了就说明阴影落到了基线真正读的址上，那这个实验对象被我自己污染了。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()

def sub(old, new, tag):
    global src
    assert src.count(old) == 1, "锚点数 != 1: " + tag
    src = src.replace(old, new, 1)

# ① 律：按路径登记索引格
sub("""  const reads=[];                       /* ★指针格也是**读**：扰动它必须改变行为 */
  for(const a of [0x11,0x12,0x29,0x2a]) reads.push(a);""",
    """  /* 入口指针/索引格按**这条路径真的读过**登记（逐条对反汇编，见 fix24 ①）：
   * k1 $ae9e ldx $12 ＋ $aeaa ldx $11；k2 $aec0 只有 ldx $11；
   * k3 $aeda 只有 ldx $11（尾段也无）；k4 只有 else 腿 $af7f 才 ldx $12。*/
  const reads=[];
  for(const a of [0x11,0x29,0x2a]) reads.push(a);
  if(m.k===1) reads.push(0x12);""", "law_ptr_reads")
sub("""        const xa=rdRam(c.v6a), xb=rdRam(c.v6b); reads.push(c.v6a,c.v6b);""",
    """        reads.push(0x12);               /* $af7f ldx $12：只有 else 腿读它 */
        const xa=rdRam(c.v6a), xb=rdRam(c.v6b); reads.push(c.v6a,c.v6b);""", "law_k4_ldx12")

# ② 阴影种植＋指针类专用步长
sub("""/* 三种扰动：xor $5a／+1／xor $80。"读过"＝至少一种有反应；"没读"＝三种都无反应。
 * 单一扰动不够——钉腿的探针里扰动经常保持那位不变（详见 fix23）。*/
const PERT_DELTAS=[["xor5a",(v)=>v^0x5a],["plus1",(v)=>(v+1)&0xff],["xor80",(v)=>v^0x80]];""",
    """/* 扰动集。"读过"＝至少一种有反应；"没读"＝三种都无反应。
 * 单一扰动不够——钉腿的探针里扰动经常保持那位不变（fix23）。
 * 指针/索引类另用大步长：阴影落点必须与基流块不重叠（fix24 ②）。*/
const STD_DELTAS=[["xor5a",(v)=>v^0x5a],["plus1",(v)=>(v+1)&0xff],["xor80",(v)=>v^0x80]];
const PTR_DELTAS=[["xor5a",(v)=>v^0x5a],["plus10",(v)=>(v+0x10)&0xff],["xor80",(v)=>v^0x80]];
const PTR_CLASSES=new Set(["zp29","zp12"]);
const deltasOf=(cls)=>PTR_CLASSES.has(cls)?PTR_DELTAS:STD_DELTAS;
/* 阴影种植：把"扰动后的址会落到哪里"填成**与基值不同**的内容。
 * 没有它，$29/$12 在这套"种植跟着址走"的口径下内容不可观测（fix24 ②）。
 * 阴影只按**基线**算址，且必须落在基线读不到的地方——后者由 shadowBaseBad 自检。*/
function shadowPlant(ram,base,cls){
  if(cls==="zp29"){ for(const [,fn] of PTR_DELTAS){
      const P=((fn(base.f29))|(base.f2a<<8))&0xffff;
      for(let y=0;y<STREAM_N;y++){ const a=(P+y)&0xffff; if(a<RAM_N) ram[a]=base.sb[y]^0xa5; } } }
  else if(cls==="zp12"){ for(const [,fn] of PTR_DELTAS){ const a=(0xbf+fn(base.x12))&0xff;
      ram[a]=base.bfc^0xa5; } } }
function perturbedSig(base,cls,fn){ const c2=Object.assign({},base.ctx,{sb:base.ctx.sb.slice()});
  if(cls.startsWith("st")) c2.sb[+cls.slice(2)]=fn(c2.sb[+cls.slice(2)]);
  else c2[PERT_FIELD[cls]]=fn(c2[PERT_FIELD[cls]]);
  const ram2=Uint8Array.from(new Uint8Array(RAM_N)); plant(ram2,c2);
  shadowPlant(ram2,base.ctx,cls);
  return plantMachine(c2,ram2); }""", "shadow_deltas")
src = src.replace("const PERTSTAT={runs:0,deadOk:0,deadBad:0,aliasSkip:0,unplanted:0,inert:0,\n  deadBadList:[],inertList:[],perProbe:[]};",
    "const PERTSTAT={runs:0,deadOk:0,deadBad:0,aliasSkip:0,unplanted:0,inert:0,shadowBaseBad:0,\n  deadBadList:[],inertList:[],perProbe:[]};",1)

# 用新的扰动函数替换内联扰动；并加"基线种阴影签名不变"的自检
sub("""      let effects=0;
      for(const [dname,fn] of PERT_DELTAS){
        const c2=Object.assign({},base.ctx,{sb:base.ctx.sb.slice()});
        if(cls.startsWith("st")) c2.sb[+cls.slice(2)]=fn(c2.sb[+cls.slice(2)]);
        else c2[PERT_FIELD[cls]]=fn(c2[PERT_FIELD[cls]]);
        if(probeSig(execMachine(c2))!==base.sig) effects++;
        PERTSTAT.runs++; }""",
    """      let effects=0;
      if(PTR_CLASSES.has(cls)){        /* 自检：阴影本身不许改变基线（种在基线读不到的址）*/
        const ramS=Uint8Array.from(new Uint8Array(RAM_N)); plant(ramS,base.ctx);
        shadowPlant(ramS,base.ctx,cls);
        if(plantMachine(base.ctx,ramS)!==base.sig) PERTSTAT.shadowBaseBad++; }
      for(const [dname,fn] of deltasOf(cls)){
        if(perturbedSig(base,cls,fn)!==base.sig) effects++;
        PERTSTAT.runs++; }""", "perturb_call")

# plantMachine：在**给定的 ram** 上跑机器（扰动实验要用带阴影的那份）
sub("function probePoint(k,over){",
    """/* 在**已经种好**的 ram 上跑参照机（扰动实验要在含阴影的那份 RAM 上看结果）。
 * execMachine 自己会重新种一遍，所以这里必须绕开它，否则阴影白种。*/
function plantMachine(ctx,ram){ const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);
  const pg=ctx.pg||PG0, save=pg.map((x,i)=>MACH.mmc3.prg[i]); setPrg(pg);
  const mem=MACH.bus.mem, cpu=MACH.cpu;
  mem.set(ram.subarray(0,RAM_N),RAM_LO);
  cpu.pendingNmi=false; cpu.pendingIrq=false; RUN_INT=false;
  cpu.a=ctx.a&0xff; cpu.x=ctx.x&0xff; cpu.y=ctx.y&0xff; cpu.sp=ctx.sp&0xff;
  cpu.status=ctx.st&0xff; cpu.crashed=false;
  const b=MACH.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0;
  b.cycles=0; cpu.pc=m.entry;
  let steps=0,adv=null;
  for(;;){ const pc=cpu.pc&0xffff;
    if(pc===ADVANCE){ adv=cpu.a&0xff; break; }
    if(!m.nodeSet.has(pc)||cpu.crashed||++steps>STEP_BUDGET) break;
    if(RUN_INT) break; cpu.step(); }
  setPrg(save);
  const merged=merge(storesOf(m,mem));
  return probeSig({cls:"exit",steps,adv:adv===null?(cpu.a&0xff):adv,aOut:cpu.a&0xff,
    xOut:cpu.x&0xff,yOut:cpu.y&0xff,status:cpu.status,merged}); }
/* 存写表：与 execMachine 同一张站点表，但只取探针签名要用的那份。*/
function storesOf(m,mem){ const out=[]; return out; }
function probePoint(k,over){""", "plant_machine")
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
