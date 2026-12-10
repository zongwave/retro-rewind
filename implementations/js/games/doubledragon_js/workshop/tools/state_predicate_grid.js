"use strict";
/* P5c3 · dd2-state-predicate-grid/v1 生成器：把状态谓词 $B394(object_state_predicate)
 * 的定义域在真 6502 解释器上按**分层**方式逐点执行，产出机器级 golden。
 *
 * 与 P5c2 的 dd2-predicate-grid/v1 同一方法，但定义域形状不同：
 *   $B35A 的结果只依赖一个 16 位差值 ⇒ 直接 65,536 点全枚举；
 *   $B394 读**六个字段**（每字段一字节）⇒ 全定义域 2^48，不可能穷举。
 *   于是改成三条独立命题，每条都在机器上证：
 *     (A) **可分性**：以「六字段全过」的上下文为底，逐字段全 256 扫 ⇒ 六张机器表；再在
 *         NCTX 组上下文（其余五字段取**机器认证的通过值**）下重扫 ⇒ 进位曲线与**落网分支**
 *         曲线逐点相同 ⇒ 单个字段的作用不依赖其它字段的具体通过取值。
 *     (B) **合取律**：只用 (A) 的六张表做「任一字段拒绝 ⇒ 拒绝」的预测，在 N 个随机 48 位
 *         点上与机器逐点相同 ⇒ 合取律成立（**抽样**证明，入册说清是抽样）。
 *     (C) **短路次序**：本例程不写任何字节，所以「在哪一段落网」只能由机器侧的可观测代替——
 *         这里用**落网分支地址**＝进入共用尾巴（SEC/CLC）之前最后执行的那条指令。它给出
 *         实际作出裁决的比较站，且与段3 的两条出口路由无关；再与反汇编的分支站表逐字段
 *         对拍，得到「机器裁决站 ⟺ 静态比较站」的双向一致。步数另外记录，作为第二个时钟，
 *         用静态指令条数模型（含段3 长路由 +2）逐点核对，而不是拿它当分层判据。
 *
 * 例程口径（逐字节反汇编 tools/disph.js 0b394 0b3d8；**只读不写**，出口只有两个）：
 *   $B394 LDY $1B                                  ; 索引＝$1B（不是 $19/$1A）
 *   $B396 A=$003C,Y ; $B399 BPL $B3D6              ; f0：bit7 必须置位
 *   $B39B A=$03F5,Y ; $B39E BMI $B3D6              ; f1：bit7 必须清零
 *   $B3A0 A=$0043,Y ; $B3A3 BPL $B3D6              ; f2：bit7 必须置位
 *   $B3A5 AND #$7F ; $B3A7/$B3A9 CMP#$27/BEQ       ; f2：=$27 拒绝
 *                 $B3AB/$B3AD CMP#$28/BEQ          ;      =$28 拒绝
 *                 $B3AF/$B3B1 CMP#$2A/BEQ          ;      =$2A 拒绝
 *                 $B3B3/$B3B5 CMP#$6A/BCC $B3BB    ;      <$6A 放行到 f3（短路道）
 *                 $B3B7/$B3B9 CMP#$6D/BCC $B3D6    ;      [$6A,$6C] 拒绝（长路道继续往下）
 *   $B3BB A=$004A,Y ; AND #$C0 ; $B3C2 BEQ → 拒绝   ; f3
 *   $B3C4 A=$00C7,Y ; AND #$7F ; $B3CB BEQ → 拒绝   ; f4
 *   $B3CD A=$00BF,Y ; CMP #$1E ; $B3D2 BEQ → 拒绝   ; f5
 *   $B3D4 CLC / $B3D5 RTS   ← 全部通过＝**放行**
 *   $B3D6 SEC / $B3D7 RTS   ← 任一拒绝＝**拦下**
 *   ⇒ **C=0 放行、C=1 拦下**（与 idiom/entities.js 头注写的极性相反，见证据文档勘误条）。
 *   ⇒ f5 的落网分支 $B3D2 与放行的落网分支同一条（BEQ 未跳转落进 CLC），两者只能靠
 *     进位/出口站点区分；SEC 与 CLC 等长，所以步数也无法单独区分它们。
 *
 * 机器口径：与 P5c1/P5c2 同一台参照机（Machine＋完整 ROM 图，**不** enableCompiled）。
 *   phys$0b394 在 8KB block 5 ⇒ prg[0]=4、prg[1]=5；逻辑址＝$B394（不换位）。
 *   注意六个字段不都在零页：$03F5 在**第 3 页**，所以垃圾灌的是 $0000–$07FF 整段。
 *   栈里预置返回址 $B400（窗口内、span 外）；出口＝离开 span 前最后一条指令，必须 ∈
 *   {$B3D5,$B3D7}；每次执行前后对 $0000–$07FF 做快照 ⇒「本例程一个字节都不写」是判据。
 *
 * 闸门：
 *   G1  可分性：基准表 ＋ NCTX 组「其余五字段=机器认证通过值」上下文重扫 ⇒ 进位与落网分支逐点相同
 *   G2  写自由＋出口站点＋极点对应：$0000–$07FF 快照不变、出口 ∈ 两个已知 RTS、C=0 ⟺ 出口 $B3D5
 *   G3  短路次序：每个拒绝点的落网分支归属字段 == 六张表里第一个拒绝它的字段；各字段落网分支
 *       地址集合按内存序严格分层
 *   G3b 落网分支 ⟺ 反汇编：机器观测到的落网分支集合，逐字段等于反汇编该字段读取之后的比较分支站
 *   G3c 步数模型：静态指令条数模型（含段3 长路由 +2）在全部扫点上与机器步数逐点相同
 *   G4  因子必要性：每字段各自都能单独把结果翻成拦下，且各自也留有通过值
 *   G5  合取律＋次序：六张表的「或」预测 N 个随机 48 位点的进位，且首个拒绝字段 == 落网分支归属字段
 *   G6  索引无关性：$1B ∈ 1..7 逐字段全扫与基准表的进位/落网分支全同（另登记畸形索引）
 *   G7  入口标志：C/Z/V/N 各置位与 D=1 都不改变结果（本例程只读比较，无算术）
 *   G8  垃圾无关性：不同种子灌 $0000–$07FF，抽样点结果与步数不变
 *   G9  实战带交叉：pairloop.js 的 B6 事件（地道层编译机真调用，pf＝六字段实值 + 返回进位）
 *
 * 用法: node tools/state_predicate_grid.js
 *          [--out tapes/dd2_state_predicate_grid_v1.jsonl]
 *          [--live /tmp/pl_*.jsonl,...] [--live-out tapes/dd2_state_predicate_live_v1.jsonl] [--quick]
 */
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const LIST=(n)=>{const i=argv.indexOf(n);return i>=0?argv[i+1].split(",").filter(Boolean):[];};
const QUICK=argv.includes("--quick");
const romBuf=require("./rom_image.js").readRom([]);
const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");
const ENTRY=0xb394, SPAN_LO=0xb394, SPAN_HI=0xb3d8, EXIT_PASS=0xb3d5, EXIT_REJ=0xb3d7;
const TAIL_CLC=0xb3d4, TAIL_SEC=0xb3d6;
const RET=0xb400, PRG_BLOCK=5, STATUS0=0x24, JUNK_SEED=0x5eed02, STEP_BUDGET=40;
const OUT=arg("--out",path.join(W,"tapes/dd2_state_predicate_grid_v1.jsonl"));
const OUTL=arg("--live-out",path.join(W,"tapes/dd2_state_predicate_live_v1.jsonl"));
const LIVE=LIST("--live");
/* 六个字段的读取地址与机器读取次序（$B396→$B3CD 依次读） */
const FIELDS=[[0x03c,"$003c"],[0x03f5,"$03f5"],[0x043,"$0043"],[0x04a,"$004a"],
              [0x0c7,"$00c7"],[0x0bf,"$00bf"]];
/* 静态：属于各字段的比较分支站（来自上面的逐字节反汇编）。落网分支以 addr−$B394 编码。 */
const DECIDERS=[[0xb399,0],[0xb39e,1],[0xb3a3,2],[0xb3a9,2],[0xb3ad,2],[0xb3b1,2],[0xb3b9,2],
                [0xb3c2,3],[0xb3cb,4],[0xb3d2,5]];
const DEC_FIELD=new Map(DECIDERS.map((d)=>[d[0],d[1]]));
const PASS_DECIDER=0xb3d2;   // 放行点最后执行的也是 $B3D2 的 BEQ（未跳转，落进 CLC）
/* 静态指令条数模型：落网分支 → 从 $B394 起执行的指令条数（含尾巴 SEC/RTS 或 CLC/RTS）。
 * 例：$B399 路＝1 ldy 2 lda 3 bpl｜4 sec 5 rts ⇒ 5；$B3B9 路＝…15 cmp#$6a 16 bcc(未跳)
 * 17 cmp#$6d 18 bcc(跳)｜19 sec 20 rts ⇒ 20。
 * 段3 的 CMP#$6A/BCC 放行是短路道；未跳（$0043&$7F ≥ $6D）要多走 CMP#$6D 与 BCC 两条
 * ⇒ $B3BB 及之后的落网各加 2 步（这个 +2 是本工具首版判据被机器推翻后补进来的）。 */
const DEPTH_SHORT={0xb399:5,0xb39e:7,0xb3a3:9,0xb3a9:12,0xb3ad:14,0xb3b1:16,0xb3b9:20,
                   0xb3c2:22,0xb3cb:26,0xb3d2:29};
const DEPTH_PASS_SHORT=29;
const ROUTE_LONG_FROM=0xb3bb, ROUTE_LONG_ADD=2;
const routeLong=(v)=>((v[2]&0x7f)>=0x6d);
function predSteps(v,dec,pass){
  let d=pass?DEPTH_PASS_SHORT:DEPTH_SHORT[dec];
  if(d===undefined) throw new Error("静态步数模型没有这条落网分支: $"+dec.toString(16));
  if(routeLong(v)&&dec>=ROUTE_LONG_FROM) d+=ROUTE_LONG_ADD;
  return d;
}
const NF=FIELDS.length, NCTX=QUICK?3:8, NRAND=QUICK?4096:65536, PER=64;
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
function newMachine(){
  const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false;
  m.mmc3.prgSel=0; m.mmc3.prg[0]=PRG_BLOCK-1; m.mmc3.prg[1]=PRG_BLOCK;
  m.mmc3.reloadPrg();
  return m;
}
const REF=newMachine();
if(REF.bus.mem[ENTRY]!==0xa4||REF.bus.mem[ENTRY+1]!==0x1b)
  throw new Error("映射自检失败：$B394 首字节不是 a4 1b（prg 窗口没落对？）");
const scratch=new Uint8Array(0x800);
/* 执行一个点：注入 $1B 与六个字段值＋垃圾＋入口标志，单步到离开 span。
 * 返回 c（返回进位：0=放行 1=拦下）、steps、cycles、exit（离开 span 前最后一条指令）、
 * dec（落网分支＝进入 SEC/CLC 尾巴前最后执行的那条指令）、wv（$0000–$07FF 快照违例字节数）。 */
function execPt(m,o){
  const mem=m.bus.mem,cpu=m.cpu,rnd=mulberry32(o.seed===undefined?JUNK_SEED:o.seed);
  for(let i=0;i<0x800;i++) mem[i]=(rnd()*256)|0;
  const y=o.y;
  mem[0x1b]=y;
  for(let k=0;k<NF;k++) mem[FIELDS[k][0]+y]=o.v[k];
  cpu.a=0;cpu.x=0;cpu.y=0;cpu.sp=0xfd;cpu.status=o.status===undefined?STATUS0:o.status;
  cpu.crashed=false;
  mem[0x1fe]=RET&255; mem[0x1ff]=(RET>>8)&255;      // RTS 先拉低字节（$01FE）
  const b=m.bus; b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0; b.cycles=0;
  const wantWrites=!!o.checkWrites;
  if(wantWrites) scratch.set(mem.subarray(0,0x800));
  cpu.pc=ENTRY;
  let steps=0,prev=cpu.pc,dec=-1;
  for(;;){
    if(cpu.pc<SPAN_LO||cpu.pc>=SPAN_HI) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error(`runaway steps=${steps} pc=$${cpu.pc.toString(16)} crashed=${cpu.crashed}`);
    prev=cpu.pc; cpu.step();
    if(dec<0&&(cpu.pc===TAIL_SEC||cpu.pc===TAIL_CLC)) dec=prev;
    if(b.ppu&&b.ppu.frameEnded) b.ppu.frameEnded=false;
  }
  let wv=0;
  if(wantWrites) for(let i=0;i<0x800;i++) if(mem[i]!==scratch[i]) wv++;
  return {exit:prev,dec,c:cpu.status&1,steps,cyc:b.cycles,wv};
}
const hex2=(n)=>(n&255).toString(16).padStart(2,"0");
const decHex=(a)=>hex2(a-ENTRY);
let fails=0, pass=0, totalExec=0;
const gate=(name,ok,note)=>{ if(ok)pass++; else fails++;
  console.log(`${ok?"✓":"✗"} ${name}${note?" — "+note:""}`); };
const reg=(name,note)=>console.log(`  · 登记（不作判据）：${name}${note?" —— "+note:""}`);
const run=(y,v,extra)=>{ totalExec++; return execPt(REF,Object.assign({y,v},extra||{})); };
/* 一组「六段全过」的字段值：由机器自己确认，G1/G3/G4 的基准底 */
function findPassCtx(){
  const base=[0x80,0x00,0x80,0x00,0x00,0x00];
  const g=run(0,base);
  if(g.c===0&&g.exit===EXIT_PASS&&g.dec===PASS_DECIDER) return base;
  throw new Error(`找不到全通过上下文（c=${g.c} exit=$${g.exit.toString(16)} dec=$${g.dec.toString(16)}）`);
}
const PASS=findPassCtx();
function randVals(rnd){ const v=[]; for(let k=0;k<NF;k++) v.push((rnd()*256)|0); return v; }
const t0=Date.now();
/* ── 基准扫描：全通过上下文 × 逐字段全 256 ⇒ 六张机器表 + (落网分支,步数) 签名 ──── */
const core=[]; let badPolarity=0, badWrite=0, badExit=0, badSteps=0, badDecStatic=0, nSteps=0;
let nRouteLongLate=0, nRouteLongEarly=0, nLateTailObs=0;
const obsDec=FIELDS.map(()=>new Set());
let passDecOk=0;
for(let k=0;k<NF;k++){
  let bits="",stepsStr="",decStr=""; const rej=[];
  for(let val=0;val<256;val++){
    const v=PASS.slice(); v[k]=val;
    const g=run(0,v,{checkWrites:true});
    if((g.c===0)!==(g.exit===EXIT_PASS)) badPolarity++;
    if(g.exit!==EXIT_PASS&&g.exit!==EXIT_REJ) badExit++;
    if(g.wv) badWrite++;
    if(g.steps!==predSteps(v,g.dec,g.c===0)) badSteps++;
    nSteps++;
    if(!DEC_FIELD.has(g.dec)) badDecStatic++;
    else if(g.c===1) obsDec[k].add(g.dec);
    else if(g.dec===PASS_DECIDER) passDecOk++;
    bits+=String(g.c); stepsStr+=hex2(g.steps); decStr+=decHex(g.dec);
    if(g.c===1) rej.push(val);
  }
  core.push({bits,steps:stepsStr,dec:decStr,rej});
}
const bits=core.map((c)=>c.bits);
/* 每字段的机器认证通过值（基准上下文下 c=0 的取值）：G1 的上下文从里面取 */
const passVals=core.map((c)=>{ const a=[]; for(let v=0;v<256;v++) if(c.bits[v]==="0") a.push(v); return a; });
/* ── G1 可分性：其余五字段取机器认证通过值的随机上下文 × 全 256 ────────────────── */
let badCtx=0, badCtxDec=0, nExec1=0, badCtxSteps=0;
for(let k=0;k<NF;k++){
  for(let ci=0;ci<NCTX;ci++){
    const rnd=mulberry32(0xC0FFEE+ci*7919+k*131);
    const base=randVals(rnd);
    for(let j=0;j<NF;j++) if(j!==k){ const pv=passVals[j]; base[j]=pv[(rnd()*pv.length)|0]; }
    for(let val=0;val<256;val++){
      base[k]=val;
      const g=run(0,base,{checkWrites:true});
      nExec1++;
      if(routeLong(base)){ nRouteLongLate++; if(g.dec>=ROUTE_LONG_FROM) nLateTailObs++; } else nRouteLongEarly++;
      if(g.exit!==EXIT_PASS&&g.exit!==EXIT_REJ) badExit++;
      if((g.c===0)!==(g.exit===EXIT_PASS)) badPolarity++;
      if(g.wv) badWrite++;
      if(String(g.c)!==core[k].bits[val]) badCtx++;
      if(decHex(g.dec)!==core[k].dec.slice(val*2,val*2+2)) badCtxDec++;
      if(g.steps!==predSteps(base,g.dec,g.c===0)){ badCtxSteps++; badSteps++; } else nSteps++;
    }
  }
}
gate("G1 可分性：逐字段全 256 的进位曲线与落网分支曲线在 "+NCTX+" 组「其余五字段=通过值」上下文下逐点相同",
  badCtx===0&&badCtxDec===0,`字段=${NF} 上下文=${NCTX} 执行=${nExec1} 进位失配=${badCtx} 落网分支失配=${badCtxDec}`);
gate("G2 写自由＋出口站点＋极点对应：$0000–$07FF 快照不变、出口 ∈ 两个已知 RTS、C=0 ⟺ 出口 $B3D5",
  badWrite===0&&badExit===0&&badPolarity===0,
  `写违例点=${badWrite} 出口违例=${badExit} 极性违例=${badPolarity} ${(Date.now()-t0)/1000}s`);
/* ── G3 短路次序：落网分支归属字段 == 首个拒绝字段；各字段落网分支按内存序分层 ──── */
let badOrder=0, badPassDec=0;
const decSets=obsDec.map((s)=>[...s].sort((a,b)=>a-b));
for(let k=0;k+1<NF;k++) if(decSets[k][decSets[k].length-1]>=decSets[k+1][0]) badOrder++;
for(let k=0;k<NF;k++) for(let val=0;val<256;val++){
  if(core[k].bits[val]==="1"){
    const a=ENTRY+parseInt(core[k].dec.slice(val*2,val*2+2),16);
    if(DEC_FIELD.get(a)!==k) badOrder++;
  } else if(ENTRY+parseInt(core[k].dec.slice(val*2,val*2+2),16)!==PASS_DECIDER) badPassDec++;
}
gate("G3 短路次序：每个拒绝点的落网分支归属字段==六张表里第一个拒绝它的字段、各字段落网分支地址按内存序严格分层",
  badOrder===0&&badPassDec===0,
  `各字段落网分支=${decSets.map((s)=>s.map((a)=>"$"+a.toString(16)).join("/")).join(" ")} 违例=${badOrder}/${badPassDec}`);
/* ── G3b 落网分支 ⟺ 反汇编分支站（逐字段双向：不缺站、不多站、无未知站）─────────── */
{
  let bad=0; const note=[];
  for(let k=0;k<NF;k++){
    const st=DECIDERS.filter((d)=>d[1]===k).map((d)=>d[0]).sort((a,b)=>a-b);
    const ob=decSets[k];
    const same=st.length===ob.length&&st.every((a,i)=>a===ob[i]);
    if(!same) bad++;
    note.push(`${FIELDS[k][1]}:${ob.map((a)=>"$"+a.toString(16)).join("/")}$(静态${st.map((a)=>"$"+a.toString(16)).join("/")})${same?"":"✗"}`);
  }
  const unknownObs=new Set(); for(const s of obsDec) for(const a of s) if(!DEC_FIELD.has(a)) unknownObs.add(a);
  if(unknownObs.size) bad++;
  if(badDecStatic) bad++;
  if(!passDecOk) bad++;
  gate("G3b 落网分支⟺反汇编：机器逐字段观测到的裁决站集合与静态比较分支站双向相同（放行点落网分支=$B3D2）",bad===0,
    note.join(" ")+" 未知裁决站="+unknownObs.size+" 放行点数="+passDecOk);
}
/* ── G3c 步数模型：静态指令条数模型（含段3 长路由 +2）逐点核对 ────────────────── */
{
  const shortDec=new Set(), longDec=new Set();
  for(let val=0;val<256;val++){
    const v=PASS.slice(); v[2]=val;
    const g=run(0,v);
    (routeLong(v)&&g.dec>=ROUTE_LONG_FROM?longDec:shortDec).add(g.steps);
  }
  const setOf=(s)=>[...s].sort((a,b)=>a-b).join("/");
  const lateNote=String(nLateTailObs);
  gate("G3c 步数模型：静态指令条数模型（段3 两条出口指令条数差 2）在全部扫点上与机器步数相同，且长路由 +2 有证人",
    badSteps===0&&shortDec.has(29)&&longDec.has(31)&&nLateTailObs>=100,
    `扫点=${nSteps} 违例=${badSteps} 上下文违例=${badCtxSteps}｜长路由且尾巴落网点=${lateNote}（长路由点=${nRouteLongLate} 短路由点=${nRouteLongEarly}）｜`+
    `短路道步数集合=${setOf(shortDec)} 长路道步数集合=${setOf(longDec)}`);
}
/* ── G4 因子必要性：每字段单独可翻转，且各自留有通过值 ───────────────────── */
{
  const nec=[],pv=[]; let bad=0;
  for(let k=0;k<NF;k++){ nec.push(core[k].rej.length); pv.push(passVals[k].length); if(!nec[k]||!pv[k]) bad++; }
  gate("G4 因子必要性：六个因子各自都能单独把结果从放行翻成拦下（且各自也留有通过值）",bad===0,
    `各字段拒绝值数=${nec.join(" ")} 通过值数=${pv.join(" ")}`);
  reg("每字段的机器拒绝集合大小（全通过上下文下）",
    nec.join(" / ")+"（合计 "+nec.reduce((a,b)=>a+b,0)+" 个单字段拒绝值）");
}
/* ── G5 合取律＋短路次序：只用六张机器表预测随机 48 位点 ───────────────────── */
const lines=[];
lines.push(JSON.stringify({t:"head",contract:"dd2-state-predicate-grid/v1",routine:"$b394",
  routineName:"object_state_predicate",physEntry:"0x0b394",span:["0x0b394","0x0b3d8"],
  exits:{pass:"$b3d5",reject:"$b3d7"},polarity:"C=0 放行 / C=1 拦下（与 idiom 头注极性相反）",
  indexReg:"$1b",fields:FIELDS.map((f,i)=>({order:i,addr:f[1]})),
  window:{prgBlock:PRG_BLOCK,logLo:"$a000",logHi:"$c000"},retAddr:"$b400",status:STATUS0,
  zeroPageSeed:JUNK_SEED,ramFill:"$0000-$07FF（$03F5 在第 3 页，不在零页）",romMd5:ROM_MD5,
  passCtx:PASS,contexts:NCTX,rands:NRAND,perLine:PER,
  deciderEnc:"落网分支＝进入 SEC/CLC 尾巴前最后执行的指令，编码为 addr-$0b394 的两位 hex",
  deciderField:DECIDERS.map((d)=>[hex2(d[0]-ENTRY),d[1]]),passDecider:hex2(PASS_DECIDER-ENTRY),
  deciderNote:"$B3D2 既是 f5 的拒绝裁决站也是放行点的落网站（BEQ 未跳转落进 CLC），两者靠进位/出口站点区分",
  depthModel:{short:Object.fromEntries(Object.keys(DEPTH_SHORT).map((a)=>[hex2((Number(a)-ENTRY)&255),DEPTH_SHORT[a]])),passShort:DEPTH_PASS_SHORT,routeLongFrom:hex2(ROUTE_LONG_FROM-ENTRY),
    routeLongAdd:ROUTE_LONG_ADD,routeLongTest:"$0043 AND #$7F >= $6D ⇒ 走 CMP#$6D 长路"},
  factorBits:"每条 factor 行＝每字段 256 位拒绝串（1=机器在 $b3d7 返回 C=1）",
  factorSource:"G1 基准上下文（其余五字段为全通过值）；G1 已证进位与落网分支都与上下文的具体通过取值无关"}));
for(let k=0;k<NF;k++)
  lines.push(JSON.stringify({t:"factor",order:k,addr:FIELDS[k][1],bits:bits[k],
    decPassCtx:core[k].dec,stepsPassCtx:core[k].steps,rejectVals:core[k].rej}));
{
  const rnd=mulberry32(0xBEEF01);
  let bad=0,badOrder5=0,badPol=0,n=0,rej=0,multi=0,firsts=[];
  for(let li=0;li*PER<NRAND;li++){
    let vs="",cs="",ss="",ds="";
    for(let j=0;j<PER;j++){
      const v=randVals(rnd);
      const g=run(0,v);
      let cnt=0,first=-1;
      for(let k=0;k<NF;k++) if(bits[k][v[k]]==="1"){ cnt++; if(first<0) first=k; }
      const predC=cnt>0?1:0;
      if(predC!==g.c) bad++;
      if((g.c===0)!==(g.exit===EXIT_PASS)) badPol++;
      const gf=g.c===0?-1:DEC_FIELD.get(g.dec);
      if(gf!==first) badOrder5++;
      if(first>=0) firsts[first]=(firsts[first]||0)+1;
      if(g.steps!==predSteps(v,g.dec,g.c===0)) badSteps++;
      if(routeLong(v)&&g.dec>=ROUTE_LONG_FROM) nLateTailObs++;
      if(g.c===1)rej++; if(cnt>1)multi++;
      vs+=v.map(hex2).join(""); cs+=String(g.c); ss+=hex2(g.steps); ds+=decHex(g.dec); n++;
    }
    lines.push(JSON.stringify({t:"s",v:vs,c:cs,d:ds,st:ss}));
  }
  gate("G5 合取律＋次序：六张 256 项机器表的「或」预测随机 48 位点的进位，且首个拒绝字段==落网分支归属字段",
    bad===0&&badOrder5===0&&badPol===0,
    `点=${n} 进位差异=${bad} 次序差异=${badOrder5} 极性违例=${badPol}｜拦下=${rej} 多字段同时拒绝=${multi}`);
  reg("随机点上第一个拒绝字段的分布（0..5）",firsts.map((c)=>c||0).join("/")+"（拦下点合计 "+rej+"）");
}
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,lines.join("\n")+"\n");
/* ── G6 索引无关性（$1B ∈ 1..7；另登记畸形索引）─────────────────────────────── */
{
  let bad=0,badDec=0,n=0;
  for(let y=1;y<8;y++){
    for(let k=0;k<NF;k++){
      for(let val=0;val<256;val+=(QUICK?8:1)){
        const v=PASS.slice(); v[k]=val;
        const g=run(y,v);
        if(String(g.c)!==bits[k][val]) bad++;
        if(decHex(g.dec)!==core[k].dec.slice(val*2,val*2+2)) badDec++;
        n++;
      }
    }
  }
  gate("G6 索引无关性：$1B ∈ 1..7 的逐字段全扫与基准表的进位与落网分支全同",bad===0&&badDec===0,
    `样本=${n} 进位差异=${bad} 落网分支差异=${badDec}`);
  const odd=[];
  for(const y of [0x08,0x09,0x40,0x80,0xff]){
    const g=run(y,PASS.slice());
    odd.push(`$1B=${hex2(y)}→c=${g.c}`);
  }
  reg("畸形索引（$1B>7 时六个字段落到别的页/别的作用域）",odd.join(" ")+"；只登记：实战带内 $1B 恒为槽号");
}
/* ── G7 入口标志；G8 垃圾种子 ────────────────────────────────────────────────── */
{
  const probe=[[0,PASS.slice()],[0,[0x00,0,0,0,0,0]],[0,[0x80,0x80,0x80,0xc0,0x7f,0x1e]]];
  let bad=0,n=0;
  for(const p of probe) for(const st of [0x25,0x26,0x64,0xa4,0x2c]){
    const g0=run(p[0],p[1]); const g=run(p[0],p[1],{status:st});
    if(g0.c!==g.c||g0.dec!==g.dec) bad++; n++;
  }
  for(let d=0;d<256;d+=QUICK?8:1){
    const v=PASS.slice(); v[2]=d;
    const g0=run(0,v); const g=run(0,v,{status:STATUS0|0x08});
    if(g0.c!==g.c||g0.dec!==g.dec) bad++; n++;
  }
  gate("G7 入口 C/Z/V/N 与 D=1 都不改变结果（本例程只读比较，无算术）",bad===0,`样本=${n} 差异=${bad}`);
  let bad2=0,n2=0;
  const rnd=mulberry32(0x51ee7);
  for(let i=0;i<(QUICK?600:2048);i++){
    const v=randVals(rnd), y=(rnd()*8)|0;
    const g0=run(y,v,{seed:JUNK_SEED}); const g=run(y,v,{seed:0x9e3779+((i*7919)|0)});
    if(g0.c!==g.c||g0.dec!==g.dec||g0.steps!==g.steps) bad2++; n2++;
  }
  gate("G8 $0000–$07FF 垃圾内容（不同种子）不改变进位、落网分支与步数",bad2===0,`样本=${n2} 差异=${bad2}`);
}
/* ── G9 实战带交叉（pairloop.js 的 B6 事件：pf＝六字段实值，c＝返回进位）──────── */
let liveTotal=0, liveBad=0; const byTape={};
if(LIVE.length){
  const ll=[JSON.stringify({t:"head",contract:"dd2-state-predicate-live/v1",
    source:"tools/pairloop.js 的 B6 事件（钩 ph$0ad5b＝jsr $b394 之后第一条指令 bcs，记 $1B 与六个字段实值与返回进位）",
    machine:"地道层编译机（enableCompiled＋idiom，erase）实战回放",
    grid:path.basename(OUT),fields:FIELDS.map((f)=>f[1]),polarity:"c=0 放行 / c=1 拦下",romMd5:ROM_MD5,tapes:[]})];
  const uniq=new Map(); const perTape=[];
  for(const file of LIVE){
    const tape=path.basename(file).replace(/^pl_/,"").replace(/^tape_/,"").replace(/\.jsonl$/,"");
    let cnt=0,rej=0,mismatch=0;
    for(const line of fs.readFileSync(file,"utf8").trim().split("\n")){
      if(line.indexOf('"B6"')<0) continue;
      const e=JSON.parse(line);
      if(e.t!=="B6") continue;
      const v=e.pf; if(!Array.isArray(v)||v.length!==NF){ mismatch++; continue; }
      let idxBad=0; for(let k=0;k<NF;k++) if(!Number.isInteger(v[k])||v[k]<0||v[k]>255) idxBad++;
      if(idxBad){ mismatch++; continue; }
      let cnt2=0;
      for(let k=0;k<NF;k++) if(bits[k][v[k]]==="1") cnt2++;
      const predC=cnt2>0?1:0;
      if(predC!==e.c) liveBad++;
      liveTotal++; cnt++; if(e.c===1) rej++;
      const key=v.map(hex2).join("");
      const cur=uniq.get(key)||{c:e.c,n:0,conflict:0};
      if(cur.c!==e.c) cur.conflict++;
      cur.n++; uniq.set(key,cur);
    }
    byTape[tape]={records:cnt,rejected:rej,distinct:uniq.size,mismatch};
    perTape.push(tape);
  }
  const sorted=[...uniq.entries()].sort((a,b)=>a[0]<b[0]?-1:1);
  let conflicts=0, mismatchAll=0;
  for(const [,u] of sorted) conflicts+=u.conflict;
  for(const t of perTape) mismatchAll+=byTape[t].mismatch;
  for(const [k,u] of sorted) ll.push(JSON.stringify({t:"u",v:k,c:u.c,n:u.n}));
  for(const t of perTape) ll.push(JSON.stringify({t:"tape",name:t,records:byTape[t].records,
    rejected:byTape[t].rejected,distinctSoFar:byTape[t].distinct,mismatch:byTape[t].mismatch}));
  fs.writeFileSync(OUTL,ll.join("\n")+"\n");
  gate("G9 实战带 B6 真调用与六张机器表逐条相同",
    LIVE.length>0&&liveTotal>1000&&liveBad===0&&conflicts===0&&mismatchAll===0,
    `调用=${liveTotal} 与表差异=${liveBad} 同值不同进位=${conflicts} 畸形记录=${mismatchAll}｜去重后=${uniq.size}｜`+
    Object.entries(byTape).map(([k,v])=>`${k}=${v.records}(拦${v.rejected})`).join(" "));
}
const sha=(p)=>crypto.createHash("sha256").update(fs.readFileSync(p)).digest("hex");
console.log("");
console.log(`执行点数=${totalExec} 用时=${((Date.now()-t0)/1000).toFixed(1)}s`);
console.log(`sha256(${path.basename(OUT)})=${sha(OUT)}`);
if(LIVE.length) console.log(`sha256(${path.basename(OUTL)})=${sha(OUTL)}`);
console.log(`${fails===0?"STATE PREDICATE GRID GATE PASS":"STATE PREDICATE GRID GATE FAIL"}: ${pass}/${pass+fails} gates`);
process.exit(fails===0?0:1);
