"use strict";
/* P5c8 · dd2-record-grid/v1 生成器：把记录域装载段 $B3D8..$B4D1 的**装载律**
 * 在真 6502 解释器上逐点执行，产出机器级 golden（Rust 侧 record.rs 复算差分）。
 *
 * 与 P5c1/P5c2/P5c3/P5c4 同一台参照机（Machine＋完整 ROM 图，**不** enableCompiled）。
 * $B3D8 在 8KB block 5（PRG_BLOCK=5）⇒ prg[0]=4、prg[1]=5；逻辑址＝phys（不换位）。
 *
 * 例程形状（逐字节反汇编 tools/disph.js 0b3d8 0b4d2；P5c6 evidence §2 逐字节语义）：
 *   $B3D8 ldx $1c / lda #$3f|#$cf / and $4 / sta $4        掩码写（X==0 清 bit6/7，否则清 bit4/5）
 *   $B3E6 ldx $1b / lda $00bf,X / asl A / tay              组索引 = $00BF[$1B] & $7F
 *   $B3ED lda $b4d2,Y→$29 ; lda $b4d3,Y→$2a                第一次间接＝组基
 *   $B3F7 lda $00c7,X / asl A / tay                        行索引 = $00C7[$1B] & $7F
 *   $B3FC lda ($29),Y / iny / lda ($29),Y → $2b:$2c        第二次间接＝行指针
 *   $B405 ora $2b / bne $b40c / jmp $b4d0                  行指针为 0 ⇒ SEC ⇒ C=1，一个字节都不写
 *   $B40C ldx $1c / ldy #0 / lda ($2b),Y / iny / cmp #$7f / beq $b434   前半段哨兵
 *          rec→$1d,x $1f,x $20,x $22,x ；lda #$40|#$10 / ora $4 / sta $4
 *   $B434 lda ($2b),Y / cmp #$7f / beq $b457               后半段哨兵（Y 可能＝1 ⇒ 窗口整体前移）
 *          rec→$8,x $a,x $b,x $d,x ；lda #$80|#$20 / ora $4 / sta $4
 *   $B457 ldy $1b（只选操作数槽）此后 8 条 STA **无条件**执行：
 *          $20,x += sext($00ad,y:$00b6,y) → $20,x/$21,x    相机（PHP/PLA/BPL ＝ 加数为负则高位 −1）
 *          $b,x  += 同相机             → $b,x/$c,x
 *   $B485 lda $00c7,y / bpl $b4a2                          bit7 置位才走取负段
 *          $1d,x = -($1d,x + $1f,x) ；$8,x = -($8,x + $a,x)（二补，只留低字节）
 *   $B4A2 $1d,x += sext($0077,y:$0080,y) → $1d,x/$1e,x     基准
 *   $B4B8 $8,x  += 同基准             → $8,x/$9,x
 *   $B4CE clc/rts（装载 C=0）   $B4D0 sec/rts（空记录 C=1）  ← 与谓词 $B394 极性相反
 *
 * ★ 写回目标全是 **X=$1C 索引**；相机/基准/判据用 Y=$1B 索引（P5c6 自我纠错①）。
 * ★ 未被装载的那半段保留**入口现场**（pre），随后仍会被相机/基准改写 ⇒ pre 是模型输入。
 *
 * 分层（装载段单点输入含 8 个记录字节＋两个 16 位加数＋12 格 pre ⇒ 全积不可穷举）：
 *   A **寻址层全量**：入口 $B3D8，($00BF,$00C7) 各扫 0..127 共 16,384 点，X=0、算术输入固定。
 *     三类点各自处理：z 空指针（C=1 且 12 格必全等 pre）／p 行指针落在入库 raw 区（12 格全判）／
 *     w 行指针落在 raw 之外（**只判组基与行指针**，12 格不判定——它们取决于 ROM 外的字节）。
 *     ⇒ 两层间接的**地址律**在 16,384 点上全量对拍（含 w 类），装载律在 z∪p 上全量对拍。
 *   B **取负段全量**：入口 $B40C，合成记录行放 RAM $0400（**不改任何代码字节**），
 *     两条腿的加数取同一对 (a,b) ⇒ 扫 a×b 全 2^16 一次同时喂到 $1d/$1f 与 $8/$a 两条独立代码拷贝。
 *   C **重定位算术层**：$20,x/$b,x/$1d,x/$8,x 四处的 16 位有符号加，扫「加数 × 加数低字节」全 2^16
 *     （高字节另做独立性抽样）；同一行让四处吃同一加数 ⇒ 机器内部四条代码拷贝互查。
 *   D **写回址随 X**：X 扫 0..7 ⇒ 钉死「目的格 = X 索引」与 $04 的 bit 对（X==0 → 7:6，否则 5:4）。
 *   E **哨兵路径层**：合成行扫 rec0 全 256 × 有效后半段起点全 256，加 8 列抽样 ⇒ 半段跳过与
 *     「窗口整体前移」都有逐值证人。
 *   F **入口现场层**：半段被跳过时该半段 4 格的 pre 参与运算 ⇒ 扫 pre 的 4 个关键格与相机高字节。
 *
 * 闸门（producer 内机器自证，全部只比较机器与形状，不用模型替机器说话）：
 *   G1 站点集合 ⟺ 反汇编：front/back/neg/empty/两处符号修正/两个出口，逐点吻合，未知站点=0
 *   G2 出口唯一：C=1 ⟺ 从 $B4D1 离开，C=0 ⟺ 从 $B4CF 离开；空记录写格数=0
 *   G3 写面闭合：$0000-$07FF 上除 12 个目的格、$04、$29..$2C 与栈窗口外零改动
 *   G4 组基/行指针 ⟺ 只读 raw 的复算（16,384 点全量，含 w 类）
 *   G5 装载律复算 ⟺ 机器：A 层 z∪p、B/C/E/F 层逐点全量
 *   G6 无关性：同一点换 junk 种子（$0000-$07FF 全页垃圾）后 12 格/$04/C 逐字节相同
 *   G7 raw 段 ⟺ 参照机内存逐字节相同；装载段代码字节与反汇编逐字节相同（映射自检）
 *   G8 步数是 (类别,形状) 的函数：同类内步数唯一（⇒ 没有隐藏分支）
 *
 * 本通道**不能**证明：谁调用装载段、8 个字节列各自的领域含义、组号↔敌人身份、
 * $1B 与 $1C 的槽号关系（属调度层）。机器级通道一律不命名 R-*。
 *
 * 用法: node tools/record_grid.js [--out tapes/dd2_record_grid_v1.jsonl] [--quick]
 */
const fs=require("fs"), path=require("path"), crypto=require("crypto");
const T0=Date.now();
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const QUICK=argv.includes("--quick");
const OUT=arg("--out",path.join(W,"tapes/dd2_record_grid_v1.jsonl"));
const romBuf=require("./rom_image.js").readRom([]);
const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");

const PRG_BLOCK=5, STATUS0=0x24, RET=0xc000, JUNK_SEED=0x5eed08, STEP_BUDGET=900;
const ENTRY_FULL=0xb3d8, LOADER=0xb40c, SPAN_HI=0xb4d2;
const EXIT_LOADED=0xb4cf, EXIT_EMPTY=0xb4d1, PTR_WATCH=0xb405;
const TAB=0xb4d2, ROWPOOL=0xb8da, RAW_LO=0xb4d2, RAW_HI=0xc000;
const SENT=0x7f;
const SLOT_CELL=0x1b, SLOT_X=0x1c, M4=0x04;
const C_BF=0xbf, C_C7=0xc7, C_CAM=0xad, C_CAMH=0xb6, C_BASE=0x77, C_BASEH=0x80;
/* 12 个目的格（下标即 golden 里的列序）*/
const CELLS=[0x1d,0x1e,0x1f,0x20,0x21,0x22,0x08,0x09,0x0a,0x0b,0x0c,0x0d];
const SITE={maskCf:0xb3e0,empty:0xb409,front:0xb417,back:0xb43a,recenter:0xb457,
            camFix1:0xb46a,camFix2:0xb480,neg:0xb48a,baseFix1:0xb4b3,baseFix2:0xb4c9,exitLoaded:EXIT_LOADED,exitEmpty:EXIT_EMPTY};
/* 装载段入口处的固定算术输入（A 层用；B/C/E/F 层逐点给出）*/
const FIX_CAM=[0x00,0x00], FIX_BASE=[0x00,0x00], FIX_S04=0x00;
/* pre 图案：每格唯一且与常见记录字节不同，便于把「未触碰」读成「未触碰」*/
const PRE0=[0x11,0x91,0x31,0xb1,0x51,0xd1,0x71,0xf1,0x92,0x12,0x52,0xd2];

/* ── 反汇编关键站点的字节模式（独立于 ROM 的第二份陈述，G7 用它做映射自检）────── */
const KEY_SITES=[
  {a:0xb3d8,hex:"a61ca93fe000f002a9cf25048504",note:"ldx $1c / lda #$3f / cpx #0 / beq / lda #$cf / and $4 / sta $4"},
  {a:0xb3e6,hex:"a61bbdbf000aa8",note:"ldx $1b / lda $00bf,x / asl A / tay"},
  {a:0xb3ed,hex:"b9d2b48529b9d3b4852a",note:"lda $b4d2,Y→$29 / lda $b4d3,Y→$2a"},
  {a:0xb3f7,hex:"bdc7000aa8",note:"ldx 已置 / lda $00c7,x / asl A / tay"},
  {a:0xb3fc,hex:"b129852bc8b129852c",note:"lda ($29),Y→$2b / iny / lda ($29),Y→$2c"},
  {a:0xb405,hex:"052bd0034cd0b4",note:"ora $2b / bne $b40c / jmp $b4d0"},
  {a:0xb40c,hex:"a61ca000b12bc8c97ff01d",note:"ldx $1c / ldy #0 / lda ($2b),Y / iny / cmp #$7f / beq $b434"},
  {a:0xb417,hex:"951db12b951fc8b12b9520c8b12b9522",note:"rec0→$1d,x rec1→$1f,x rec2→$20,x rec3→$22,x"},
  {a:0xb427,hex:"c8a940e000f002a91005048504",note:"iny / lda #$40|#$10 / ora $4 / sta $4"},
  {a:0xb434,hex:"b12bc97ff01d9508c8b12b950ac8b12b950bc8b12b950d",note:"后半段哨兵＋rec→$8,x $a,x $b,x $d,x"},
  {a:0xb44b,hex:"a980e000f002a92005048504",note:"lda #$80|#$20 / ora $4 / sta $4"},
  {a:0xb457,hex:"a41bb520081879ad009520b9b60069002810031869ff9521",note:"相机：$20,x += sext($00ad,y:$00b6,y)"},
  {a:0xb46f,hex:"b50b081879ad00950bb9b60069002810031869ff950c",note:"相机：$b,x += 同"},
  {a:0xb485,hex:"b9c7001018b51d18751f49ff186901951db50818750a49ff1869019508",note:"bit7 置位才取负：$1d,x=-($1d,x+$1f,x) / $8,x=-($8,x+$a,x)"},
  {a:0xb4a2,hex:"b51d0818797700951db9800069002810031869ff951e",note:"基准：$1d,x += sext($0077,y:$0080,y)"},
  {a:0xb4b8,hex:"b50808187977009508b9800069002810031869ff9509",note:"基准：$8,x += 同"},
  {a:0xb4ce,hex:"18603860",note:"clc/rts（装载 C=0）与 sec/rts（空记录 C=1）"}];
/* 装载段里所有 STA 的目的地址（写面闭合的判据用；X 索引 ⇒ 目的址 = base+X）*/
const STA_BASES=[0x1d,0x1f,0x20,0x22,0x08,0x0a,0x0b,0x0d,0x04,0x29,0x2a,0x2b,0x2c];
/* ── 参照机 ─────────────────────────────────────────────────────────────── */
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(a^a>>>7,61|a)^t;return((t^t>>>14)>>>0)/4294967296;};}
function newMachine(){
  const m=new Machine(Buffer.from(romBuf));
  m.cpu.resetPending=false;
  m.mmc3.prgSel=0; m.mmc3.prg[0]=PRG_BLOCK-1; m.mmc3.prg[1]=PRG_BLOCK; m.mmc3.reloadPrg();
  return m;
}
const REF=newMachine(), REF_MEM=REF.bus.mem;
const hexOf=(a,n)=>Buffer.from(REF_MEM.slice(a,a+n)).toString("hex");
for(const k of KEY_SITES){
  if(hexOf(k.a,k.hex.length/2)!==k.hex)
    throw new Error("映射自检失败：$"+k.a.toString(16)+" 不是 "+k.hex+"（实为 "+hexOf(k.a,k.hex.length/2)+"）");
}
if(REF_MEM[ROWPOOL]!==0xf8||REF_MEM[ROWPOOL+4]!==0x7f)
  throw new Error("映射自检失败：默认行 $B8DA 不是 f8 10 04 20 7f");
const RAW=Uint8Array.from(REF_MEM.slice(RAW_LO,RAW_HI));
/* ── 只读 raw 的两层间接复算（G4 用；Rust 侧独立重写同一算法）───────────────── */
const rawU16=(a)=>(a<RAW_LO||a+1>=RAW_HI)?null:(RAW[a-RAW_LO]|(RAW[a+1-RAW_LO]<<8));
function resolve(bf,c7){
  const grp=rawU16(TAB+((bf<<1)&0xff));
  if(grp===null) return {grp:null,rp:null,cls:"w"};
  const rp=rawU16(grp+((c7<<1)&0xff));
  if(rp===null) return {grp,rp:null,cls:"w"};
  if(rp===0) return {grp,rp,cls:"z"};
  if(rp>=RAW_LO&&rp+8<=RAW_HI) return {grp,rp,cls:"p"};
  return {grp,rp,cls:"w"};
}
const rowBytes=(rp)=>RAW.slice(rp-RAW_LO,rp-RAW_LO+8);
/* ── 装载律复算（纯算法，不读 ROM；Rust 侧独立重写同一算法）───────────────────
 * 输入 L＝{x,bf,c7,cam:[lo,hi],base:[lo,hi],s04,rec:[8],pre:[12]}；行指针由调用方给出。 */
const sextAdd=(v8,add16)=>{const s=v8<128?v8:v8-256;const r=((add16+s)&0xffff);return [r&255,(r>>8)&255];};
function loadLaw(L,rp,alias){
  const cell=L.pre.slice();
  /* alias＝[$29 低字节这一写在零页上撞到的目的格下标]：$B3F0 的 sta $29 早于所有装载写，
   * 所以它先落在 cell[alias] 上，随后半段真装载时再被 rec 覆盖。X=7 ⇒ $22+7==$29。*/
  if(alias) cell[alias[0]]=alias[1]&0xff;
  let m04=L.s04&(L.x===0?0x3f:0xcf);
  if(rp===0) return {c:true,shape:8,s04:m04,post:cell};
  let shape=0;
  if(L.rec[0]!==SENT){ shape|=1; cell[0]=L.rec[0]; cell[2]=L.rec[1]; cell[3]=L.rec[2]; cell[5]=L.rec[3];
    m04|=L.x===0?0x40:0x10; }
  const y=(shape&1)?4:1;
  if(L.rec[y]!==SENT){ shape|=2; cell[6]=L.rec[y]; cell[8]=L.rec[y+1]; cell[9]=L.rec[y+2]; cell[11]=L.rec[y+3];
    m04|=L.x===0?0x80:0x20; }
  shape|=4;                                   // 8 条 recenter STA 无条件执行
  let t=sextAdd(cell[3],(L.cam[1]<<8)|L.cam[0]); cell[3]=t[0]; cell[4]=t[1];
  t=sextAdd(cell[9],(L.cam[1]<<8)|L.cam[0]);    cell[9]=t[0]; cell[10]=t[1];
  if(L.c7&0x80){ shape|=16;
    cell[0]=(0-((cell[0]+cell[2])&0xff))&0xff;
    cell[6]=(0-((cell[6]+cell[8])&0xff))&0xff; }
  t=sextAdd(cell[0],(L.base[1]<<8)|L.base[0]);  cell[0]=t[0]; cell[1]=t[1];
  t=sextAdd(cell[6],(L.base[1]<<8)|L.base[0]);  cell[6]=t[0]; cell[7]=t[1];
  return {c:false,shape,s04:m04,post:cell};
}

/* ── 站点位图 ───────────────────────────────────────────────────────────── */
const SITE_LIST=Object.entries(SITE);                 // [name,addr]
if(SITE_LIST.length>31) throw new Error("站点数超出 32 位位图");
const VBIT=new Int32Array(SPAN_HI-ENTRY_FULL);
for(let i=0;i<SITE_LIST.length;i++){ const a=SITE_LIST[i][1]-ENTRY_FULL;
  if(a<0||a>=VBIT.length) throw new Error("站点不在 span 内");
  VBIT[a]|=(1<<i); }
const visOf=(a)=>{const i=a-ENTRY_FULL;return i<0||i>=VBIT.length?0:VBIT[i];};
const BIT=(name)=>{const i=SITE_LIST.findIndex((e)=>e[0]===name); if(i<0) throw new Error("无此站点 "+name); return 1<<i;};
const SH={front:1,back:2,recenter:4,empty:8,neg:16};
const rowBuf=0x0400;
/* 执行过的 PC（G1b/G1c：定义域完备性的机器证人）与出口-进位一致性计数 */
const SEEN=new Uint8Array(SPAN_HI-ENTRY_FULL);
const SEENAPI={ hit:(a)=>a>=ENTRY_FULL&&a<SPAN_HI&&SEEN[a-ENTRY_FULL]===1,
  offenders:()=>{const o=[];for(let a=ENTRY_FULL;a<SPAN_HI;a++) if(SEEN[a-ENTRY_FULL]&&!STARTS.has(a)) o.push("$"+a.toString(16)); return o.length===0?"":o.join(" ");},
  everyHitIn:(set)=>{for(let a=ENTRY_FULL;a<SPAN_HI;a++) if(SEEN[a-ENTRY_FULL]&&!set.has(a)) return false; return true;}};
const EXITS={n:0,bad:0,zTouched:0};
function junkFill(m,seed){ const rnd=mulberry32(seed),mem=m.bus.mem;
  for(let i=0;i<0x800;i++) mem[i]=(rnd()*256)|0; }
/* 一个点：注入 → 单步到离开 span → 读回。entry 可以是 $B3D8（整段）或 $B40C（仅装载腿）。*/
function runPoint(m,o){
  const mem=m.bus.mem,cpu=m.cpu,b=m.bus;
  if(o.seed!==undefined&&o.seed!==null) junkFill(m,o.seed);
  mem[SLOT_CELL]=o.slot; mem[SLOT_X]=o.x; mem[M4]=o.s04;
  mem[C_BF+o.slot]=o.bf; mem[C_C7+o.slot]=o.c7;
  mem[C_CAM+o.slot]=o.cam[0]; mem[C_CAMH+o.slot]=o.cam[1];
  mem[C_BASE+o.slot]=o.base[0]; mem[C_BASEH+o.slot]=o.base[1];
  for(let i=0;i<12;i++) mem[CELLS[i]+o.x]=o.pre[i];
  let rowAddr=o.rowAddr===undefined?null:o.rowAddr;
  if(o.rec){ if(rowAddr===null) rowAddr=rowBuf;
    for(let i=0;i<8;i++) mem[rowAddr+i]=o.rec[i]; }
  if(o.rowPtr!==undefined){ mem[0x2b]=o.rowPtr&255; mem[0x2c]=(o.rowPtr>>8)&255; }
  const pre=[],snap0=o.census?Uint8Array.from(mem.subarray(0,0x800)):null;
  for(let i=0;i<12;i++) pre.push(mem[CELLS[i]+o.x]);
  const ptrPre=[mem[0x29],mem[0x2a],mem[0x2b],mem[0x2c]];
  cpu.a=0;cpu.x=0;cpu.y=0;cpu.sp=0xfd;cpu.status=o.status===undefined?STATUS0:o.status;
  cpu.crashed=false; cpu.pendingNmi=cpu.pendingIrq=cpu.postInterrupt=false;
  mem[0x1fe]=RET&255; mem[0x1ff]=(RET>>8)&255;
  b.needNmi=b.prevNeedNmi=false; b.runIrq=b.prevRunIrq=false; b.irqFlags=0; b.cycles=0;
  if(b.ppu) b.ppu.frameEnded=false;
  cpu.pc=o.entry;
  let steps=0,prev=cpu.pc,vis=0,ptrAt=null;
  for(;;){
    if(cpu.pc<o.entry||cpu.pc>=SPAN_HI) break;
    if(++steps>STEP_BUDGET||cpu.crashed)
      throw new Error("runaway steps="+steps+" pc=$"+cpu.pc.toString(16)+" crashed="+cpu.crashed);
    vis|=visOf(cpu.pc); if(cpu.pc>=ENTRY_FULL&&cpu.pc<SPAN_HI) SEEN[cpu.pc-ENTRY_FULL]=1;
    if(cpu.pc===PTR_WATCH) ptrAt=[mem[0x29]|(mem[0x2a]<<8),mem[0x2b]|(mem[0x2c]<<8)];
    prev=cpu.pc; cpu.step();
    if(b.ppu&&b.ppu.frameEnded){
      if(cpu.pendingNmi||cpu.pendingIrq)
        throw new Error("帧尾挂起中断：pc=$"+cpu.pc.toString(16));
      b.ppu.frameEnded=false;
    }
  }
  const post=[]; for(let i=0;i<12;i++) post.push(mem[CELLS[i]+o.x]);
  let census=null;
  if(snap0){ const d=[]; for(let i=0;i<0x800;i++) if(mem[i]!==snap0[i]) d.push([i,snap0[i],mem[i]]);
    census=d.map((e)=>[e[0],e[2]]); }
  EXITS.n++;
  if(prev!==(cpu.status&1?EXIT_EMPTY:EXIT_LOADED)) EXITS.bad++;
  if(prev===EXIT_EMPTY){ const ai=o.entry===ENTRY_FULL?CELLS.indexOf(0x29-o.x):-1;
    for(let i=0;i<12;i++) if(i!==ai&&post[i]!==pre[i]) EXITS.zTouched++; }
  const ptrEnd={grp:mem[0x29]|(mem[0x2a]<<8),rp:mem[0x2b]|(mem[0x2c]<<8)};
  return {c:cpu.status&1,exit:prev,steps,vis,s04:mem[M4],pre,post,
          ptr:ptrAt?{grp:ptrAt[0],rp:ptrAt[1],endGrp:ptrEnd.grp,endRp:ptrEnd.rp}:ptrEnd,
          ptrAtWatch:ptrAt!==null,census};
}
/* 站点观测的形状（机器说话：只看访问过哪些站点）*/
function shapeOf(vis){ let s=0;
  if(vis&BIT("front")) s|=SH.front; if(vis&BIT("back")) s|=SH.back;
  if(vis&BIT("recenter")) s|=SH.recenter; if(vis&BIT("empty")) s|=SH.empty;
  if(vis&BIT("neg")) s|=SH.neg; return s; }
/* ── 复算一个完整点：模型预测 ⟺ 机器观测 ────────────────────────────────────
 * 返回 {m:机器结果, w:模型预测, bad:差异字段数组}。*/
function check(m,L,r,rp){
  const bad=[];
  const w=loadLaw(L,rp);
  if(w.shape!==shapeOf(r.vis)) bad.push("shape");
  if((r.c?1:0)!==(w.c?1:0)) bad.push("c");
  if(r.s04!==w.s04) bad.push("s04");
  for(let i=0;i<12;i++) if(r.post[i]!==w.post[i]) bad.push("cell"+i);
  return {w,bad};
}

let totalExec=0, fails=0, pcount=0;
const gate=(name,ok,note)=>{ if(ok)pcount++; else fails++;
  console.log(`${ok?"✓":"✗"} ${name}${note?" — "+note:""}`); };
const reg=(name,note)=>console.log(`  · 登记（不作判据）：${name}${note?" —— "+note:""}`);
const LINES=[];
const put=(o)=>LINES.push(JSON.stringify(o));
const h2=(n)=>(n&255).toString(16).padStart(2,"0");
const h4=(n)=>(n&0xffff).toString(16).padStart(4,"0");
const A_SEED=JUNK_SEED;
const A_SLOTS=0, A_X=0;
const A_STEPS=new Map();     /* cls|shape → Set(steps)（G8） */
const A_ROWS=[];             /* 每 g 一条：cls/rp/c/s/post */
const ACNT={clsBad:0,zTouched:0,z:0,p:0,w:0,rpUnknown:0,shapeBad:0,cBad:0,s04Bad:0,cellBad:0,exitBad:0,rpBad:0,grpBad:0};
{
  const stride=QUICK?2:1;
  for(let g=0;g<128;g+=stride){
    const cls=[],rps=[],cc=[],ss=[],pp=[]; let nzp=0;
    for(let r=0;r<128;r+=stride){
      const run=runPoint(REF,{entry:ENTRY_FULL,slot:A_SLOTS,x:A_X,bf:g,c7:r,
        cam:FIX_CAM,base:FIX_BASE,s04:FIX_S04,pre:PRE0.slice(),seed:A_SEED}); totalExec++;
      /* 模型一侧的记录行＝从入库 raw 里按**机器观测到的**行指针取字节（不是从机器内存抄）*/
      const L={x:A_X,bf:g,c7:r,cam:FIX_CAM,base:FIX_BASE,s04:FIX_S04,rec:null,pre:PRE0.slice()};
      const m=resolve(g,r);
      const k=run.ptr.rp===0?"z":(run.ptr.rp>=RAW_LO&&run.ptr.rp+8<=RAW_HI?"p":"w");
      cls.push(k); rps.push(h4(run.ptr.rp)); cc.push(run.c?"1":"0");
      if(m.grp!==null&&m.grp!==run.ptr.grp) ACNT.grpBad++;
      if(m.rp!==null&&m.rp!==run.ptr.rp) ACNT.rpBad++;
      if(m.rp===null) ACNT.rpUnknown++;
      else if(m.cls!==k) ACNT.clsBad++;          // 只有复算也能取到指针时才谈得上分类不符
      ACNT[k]++;
      const shape=shapeOf(run.vis);
      const kk="vis"+run.vis.toString(16); if(!A_STEPS.has(kk)) A_STEPS.set(kk,new Set()); A_STEPS.get(kk).add(run.steps);
      if(run.c&&!visTest(run,"empty")) ACNT.exitBad++;
      if(k!=="w"){
        nzp++;
        if(k==="p") L.rec=Array.from(rowBytes(run.ptr.rp));
        const w=loadLaw(L,run.ptr.rp);
        if(w.shape!==shape) ACNT.shapeBad++;
        if((w.c?1:0)!==(run.c?1:0)) ACNT.cBad++;
        if(w.s04!==run.s04) ACNT.s04Bad++;
        let cb=0; for(let i=0;i<12;i++) if(w.post[i]!==run.post[i]) cb++;
        if(cb) ACNT.cellBad++;
        if(k==="z"){ for(let i=0;i<12;i++) if(run.post[i]!==PRE0[i]) ACNT.zTouched=(ACNT.zTouched||0)+1; }
        ss.push(h2(run.s04)); pp.push(run.post.map(h2).join(""));
      }
    }
    A_ROWS.push({g,stride,cls:cls.join(""),rp:rps.join(""),c:cc.join(""),s:ss.join(""),p:pp.join("")});
  }
}
function visTest(r,name){ return (r.vis&BIT(name))!==0; }

/* ── 装载腿公共执行：合成记录行放 RAM $0400，入口 $B40C ─────────────────────
 * 不改任何代码字节：rec 是 RAM 数据，$2B:$2C 直接指向它。*/
function loaderRun(m,o){
  return runPoint(m,Object.assign({entry:LOADER,slot:0,x:0,bf:0x00,c7:0x00,
    cam:[0,0],base:[0,0],s04:0,rec:null,pre:PRE0.slice(),rowPtr:rowBuf,seed:JUNK_SEED},o));
}
const modelFrom=(o,rp)=>loadLaw(Object.assign({x:0,bf:0,c7:0,cam:[0,0],base:[0,0],
  s04:0,rec:null,pre:PRE0.slice()},o),rp);
/* ── 装载腿公共执行：合成记录行放 RAM $0400，入口 $B40C ─────────────────────
 * 不改任何代码字节：rec 是 RAM 数据，$2B:$2C 直接指向它。*/
function loaderRun(m,o){
  return runPoint(m,Object.assign({entry:LOADER,slot:0,x:0,bf:0x00,c7:0x00,
    cam:[0,0],base:[0,0],s04:0,rec:null,pre:PRE0.slice(),rowPtr:rowBuf,seed:JUNK_SEED},o));
}
/* 每一层都用同一个「行说明书」描述自己：spec 给固定量，vmask/pmask 说明扫到的值落在哪些列，
 * into 说明扫到的值是否同时充当相机／基准的低字节或高字节。Rust 侧照同一份说明书重建输入，
 * 不需要复刻本工具的循环写法。*/
function specFrom(o,extra){
  return Object.assign({x:0,c7:h2(0),cam:["00","00"],base:["00","00"],
    pre:PRE0.map(h2),rec:NOSENT.map(h2),vmask:[0,0],pmask:0,into:"none"},extra||{});
}
function specInput(sp,v0,v1){
  const rec=sp.rec.map((h)=>parseInt(h,16));
  if(sp.vmask[0]) for(let i=0;i<8;i++) if((sp.vmask[0]>>i)&1) rec[i]=v0;
  if(sp.vmask[1]) for(let i=0;i<8;i++) if((sp.vmask[1]>>i)&1) rec[i]=v1;
  const pre=sp.pre.map((h)=>parseInt(h,16));
  if(sp.pmask) for(let i=0;i<12;i++) if((sp.pmask>>i)&1) pre[i]=v0;
  const cam=sp.cam.map((h)=>parseInt(h,16)), base=sp.base.map((h)=>parseInt(h,16));
  if(sp.into==="camlo") cam[0]=v1;
  if(sp.into==="basclo"||sp.into==="baselo") base[0]=v1;
  if(sp.into==="camhi") cam[1]=v1;
  return {x:sp.x,c7:parseInt(sp.c7,16),cam,base,rec,pre,s04:0};
}
const CNT={points:0,shapeBad:0,cBad:0,s04Bad:0,cellBad:0};
function lawRun(o){
  const run=loaderRun(REF,o); totalExec++; CNT.points++;
  const w=modelFrom(o,o.rowPtr===undefined?rowBuf:o.rowPtr);
  if(w.shape!==shapeOf(run.vis)) CNT.shapeBad++;
  if((w.c?1:0)!==(run.c?1:0)) CNT.cBad++;
  if(w.s04!==run.s04) CNT.s04Bad++;
  let cb=0; for(let i=0;i<12;i++) if(w.post[i]!==run.post[i]) cb++;
  if(cb) CNT.cellBad+=cb;
  return run;
}
const hex12=(run)=>run.post.map(h2).join("");
const NOSENT=[0x01,0x02,0x03,0x04,0x05,0x06,0x07,0x08];
/* 零记录模板：B/C 层实际喂给机器的未遮罩列是 0，spec 必须照写，不能拿 NOSENT 当占位 */
const ZERO_REC=[0x00,0x00,0x00,0x00,0x00,0x00,0x00,0x00];
const ALLC=[0,1,2,3,4,5,6,7,8,9,10,11];
/* ── B 层：取负段两条腿，加数全 2^16（rec0=rec4=v0、**rec1=rec5=v1**）────────
 * 取负律是 cell0 = -(rec0 + rec1)，所以被扫的两个量必须落在 rec0/rec1 上，二者
 * 才真正构成 2^16 个不同的和。首版把 v1 扫在 rec2/rec6（相机加数）上，于是落盘
 * 的第 0/1 列与 v1 完全无关——2^16 行只证人 256 个行为，b 轴在这份 golden 里
 * 根本没有被钉住（producer 内部的 G5c 比了 12 格，但 golden 丢了它）。*/
const B_LINES=[], B_C0=new Uint8Array(65536), B_C1=new Uint8Array(65536);
const BCNT={shapeBad:0,cBad:0,s04Bad:0,cellBad:0,leg2Bad:0,leg2Checked:0,points:0};
{
  const stride=QUICK?4:1;
  const spec=specFrom(null,{c7:h2(0x80),vmask:[0x11,0x22],rec:ZERO_REC.map(h2)});
  for(let a=0;a<256;a+=stride){
    const rows=[];
    for(let b=0;b<256;b+=stride){
      const run=lawRun({rec:[a,b,0,0,a,b,0,0],c7:0x80}); BCNT.points++;
      /* 四条落盘列 = 两条独立代码腿的结果：读同一份 golden 的人可以自己核对
       * 「两条腿逐字节相同」，不必采信 producer 的内部计数。*/
      rows.push(h2(b)+h2(run.post[0])+h2(run.post[1])+h2(run.post[6])+h2(run.post[7]));
      B_C0[a*256+b]=run.post[0]; B_C1[a*256+b]=run.post[1];
    }
    B_LINES.push({tag:"neg",v0:a,spec,cols:[0,1,6,7],stride,n:rows.length,rows:rows.join("")});
  }
  for(let a=0;a<256;a+=stride) for(let b=0;b<256;b+=stride*2){
    const run=lawRun({rec:[a,b,0,0,a,b,0,0],c7:0x80}); BCNT.points++;
    if(a!==SENT&&(run.post[6]!==B_C0[a*256+b]||run.post[7]!==B_C1[a*256+b])) BCNT.leg2Bad++;
    if(a!==SENT) BCNT.leg2Checked++;
  }
  BCNT.shapeBad=CNT.shapeBad; BCNT.cBad=CNT.cBad; BCNT.s04Bad=CNT.s04Bad; BCNT.cellBad=CNT.cellBad;
  CNT.points=0; CNT.shapeBad=0; CNT.cBad=0; CNT.s04Bad=0; CNT.cellBad=0;
}
/* ── C 层：四处 16 位有符号重定位加法 ───────────────────────────────────── */
const C_LINES=[], C3_LINES=[], C_HI=[], C_O=new Uint8Array(65536), C_OH=new Uint8Array(65536);
const CCNT={shapeBad:0,cellBad:0,copyBad:0,hiBad:0,points:0,hiPoints:0,xCopyBad:0};
{
  const stride=QUICK?4:1;
  const specCam=specFrom(null,{vmask:[0x44,0],into:"camlo",rec:ZERO_REC.map(h2)});   // rec2=rec6=v0，相机低字节被扫
  const specBase=specFrom(null,{vmask:[0x11,0],into:"baselo",rec:ZERO_REC.map(h2)}); // rec0=rec4=v0，基准低字节被扫
  for(let v=0;v<256;v+=stride){
    const rows=[],rows3=[];
    for(let lo=0;lo<256;lo+=stride){
      const run=lawRun({rec:[0,0,v,0,0,0,v,0],cam:[lo,0x00]}); CCNT.points++;
      if(run.post[9]!==run.post[3]||run.post[10]!==run.post[4]) CCNT.copyBad++;
      rows.push(h2(lo)+h2(run.post[3])+h2(run.post[4]));
      C_O[v*256+lo]=run.post[3]; C_OH[v*256+lo]=run.post[4];
      const run3=lawRun({rec:[v,0,0,0,v,0,0,0],base:[lo,0x00]}); CCNT.points++;
      if(v!==SENT&&run3.post[6]!==run3.post[0]) CCNT.xCopyBad++;
      rows3.push(h2(lo)+h2(run3.post[0])+h2(run3.post[1]));
    }
    C_LINES.push({tag:"cam",v0:v,spec:specCam,cols:[3,4],stride,n:rows.length,rows:rows.join("")});
    C3_LINES.push({tag:"base",v0:v,spec:specBase,cols:[0,1],stride,n:rows3.length,rows:rows3.join("")});
  }
  CCNT.shapeBad=CNT.shapeBad; CCNT.cellBad=CNT.cellBad;
  CNT.points=0; CNT.shapeBad=0; CNT.cBad=0; CNT.s04Bad=0; CNT.cellBad=0;
  /* 高字节独立性：同一 (v,低字节) 换相机高字节 ⇒ 低字节不变、高字节平移 */
  const HITS=[[0,0],[1,0],[0x7f,0x00],[0x80,0x80],[0xff,0xff],[0x40,0x01],[0x08,0xfe],[0x55,0x7f]];
  for(const pair of HITS){
    const v=pair[0], lo=pair[1], rows=[]; let bad=0, B0=0, B1=0;
    const sp=specFrom(null,{vmask:[0x44,0],into:"camhi",cam:[h2(lo),"00"],rec:ZERO_REC.map(h2)});
    for(let hi=0;hi<256;hi++){
      const run=lawRun({rec:[0,0,v,0,0,0,v,0],cam:[lo,hi]}); CCNT.hiPoints++;
      if(hi===0){ B0=run.post[3]; B1=run.post[4]; }
      else if(run.post[3]!==B0||run.post[4]!==((B1+hi)&0xff)) bad++;
      rows.push(h2(hi)+h2(run.post[3])+h2(run.post[4]));
    }
    C_HI.push({tag:"camhi",v0:v,spec:sp,cols:[3,4],stride:1,n:rows.length,rows:rows.join(""),
      base:[B0,B1],bad});
    CCNT.hiBad+=bad;
  }
  CCNT.shapeBad+=CNT.shapeBad; CCNT.cellBad+=CNT.cellBad;
  CNT.points=0; CNT.shapeBad=0; CNT.cBad=0; CNT.s04Bad=0; CNT.cellBad=0;
}
/* ── D 层：写回目的址随 X=$1C（整段真调用，X 扫 0..7）───────────────────── */
const D_ROWS=[]; const DCNT={points:0,cellBad:0,shapeBad:0,s04Bad:0,cBad:0,grpBad:0,rpBad:0};
{
  const picks=[];
  for(const row of A_ROWS){ const cls=row.cls.split(""); let n=0;
    for(let i=0;i<cls.length&&picks.length<24;i++)
      if(cls[i]==="p"||cls[i]==="z"){ if((n++%9)!==0) continue; picks.push({g:row.g,r:i*row.stride}); } }
  for(const pk of picks) for(let x=0;x<8;x++){
    const pre=PRE0.map((v)=>(v+x)&0xff);
    for(const c7 of x===0?[pk.r]:[pk.r,pk.r|0x80]){
      const run=runPoint(REF,{entry:ENTRY_FULL,slot:A_SLOTS,x,bf:pk.g,c7,cam:FIX_CAM,
        base:FIX_BASE,s04:FIX_S04,pre:pre.slice(),seed:A_SEED}); totalExec++; DCNT.points++;
      const m=resolve(pk.g,c7);
      if(m.grp!==null&&m.grp!==run.ptr.grp) DCNT.grpBad++;
      if(m.rp!==null&&m.rp!==run.ptr.rp) DCNT.rpBad++;
      if(m.cls==="w") continue;
      const recD=m.cls==="z"?null:Array.from(rowBytes(run.ptr.rp));
      const ai=CELLS.indexOf(0x29-x);
      const alias=ai<0?null:[ai,run.ptr.grp&0xff];
      const w=loadLaw({x,bf:pk.g,c7,cam:FIX_CAM,base:FIX_BASE,s04:FIX_S04,rec:recD,pre:pre.slice()},
        run.ptr.rp,alias);
      if(w.shape!==shapeOf(run.vis)) DCNT.shapeBad++;
      if((w.c?1:0)!==(run.c?1:0)) DCNT.cBad++;
      if(w.s04!==run.s04) DCNT.s04Bad++;
      let cb=0; for(let i=0;i<12;i++) if(w.post[i]!==run.post[i]) cb++;
      if(cb) DCNT.cellBad+=cb;
      D_ROWS.push({g:h2(pk.g),r:h2(pk.r),x,c7:h2(c7),cls:m.cls,
        shape:shapeOf(run.vis),c:run.c?"1":"0",s04:h2(run.s04),pre:pre.map(h2),
        row:h4(run.ptr.rp),post:run.post.map(h2)});
    }
  }
}
/* ── E 层：两处哨兵、八列直通、抽样 ─────────────────────────────────────── */
const E_LINES=[];
{
  const push=(tag,idx,sweep,build)=>{
    let spec=null; const rows=[];
    for(const v of sweep){
      const o=build(v); const run=lawRun(o);
      if(!spec) spec=specFrom(o,{c7:h2(o.c7===undefined?0:o.c7),vmask:[0,1<<idx],
        rec:(o.rec||NOSENT).map(h2)});
      rows.push(h2(v)+hex12(run));
    }
    E_LINES.push({tag,v0:0,spec,cols:ALLC,stride:1,n:rows.length,rows:rows.join("")});
  };
  const ALLV=[]; for(let i=0;i<256;i++) ALLV.push(i);
  const SAMP=[0x00,0x01,0x02,0x03,0x40,0x7e,0x7f,0x80,0xfe,0xff,0x11,0x22,0x33,0x55,0xaa,0xdd];
  push("e1-front0",0,ALLV,(v)=>({rec:[v,0x02,0x03,0x04,0x05,0x06,0x07,0x08]}));
  push("e2-back4",4,ALLV,(v)=>({rec:[0x01,0x02,0x03,0x04,v,0x06,0x07,0x08]}));
  push("e3-shift1",1,ALLV,(v)=>({rec:[SENT,v,0x03,0x04,0x05,0x06,0x07,0x08]}));
  for(let col=0;col<8;col++)
    push("e4-col"+col,col,ALLV,(v)=>{ const r=NOSENT.slice(); r[col]=v;
      return {rec:r,c7:col<4?0x00:0x80}; });
  for(let col=0;col<8;col++) for(const bit of [0x00,0x80]){
    push("e5-col"+col+(bit?"n":"p"),col,SAMP,(v)=>{ const r=NOSENT.slice(); r[col]=v;
      return {rec:r,c7:bit}; }); }
}
/* ── F 层：入口现场（pre）参与运算的路径 ─────────────────────────────────
 * 前后两半都被哨兵跳过 ⇒ 12 格全保留 pre，随后 8 条 STA 仍改写其中 8 格。*/
const F_LINES=[];
{
  const S=[0x00,0x01,0x7f,0x80,0xfe,0xff,0x3c,0xc3];
  const WIN={0:[0,1],2:[0,1],3:[3,4],9:[9,10]};
  for(const key of [0,2,3,9]){
    const win=WIN[key], rows=[], rec=[SENT,SENT,0x03,0x04,SENT,SENT,0x07,0x08];
    const sp=specFrom(null,{c7:h2(key===0?0x80:0x00),pmask:1<<key,into:"camlo",
      base:["00","40"],rec:rec.map(h2),pre:PRE0.map(h2)});
    for(let v=0;v<256;v+=QUICK?4:1) for(const s of S){
      const pre=PRE0.slice(); pre[key]=v;
      const run=lawRun({rec,c7:key===0?0x80:0x00,cam:[s,0x00],base:[0x00,0x40],pre});
      rows.push(h2(v)+h2(s)+h2(run.post[win[0]])+h2(run.post[win[1]]));
    }
    F_LINES.push({tag:"pre"+key,v0:0,spec:sp,cols:win,stride:QUICK?4:1,two:true,
      swept:"pre"+key,n:rows.length,rows:rows.join("")});
  }
}
/* ── 合法指令起始址（指令表与解释器同源：core/cpu/mos6502.js 的 SPEC）──────── */
const SPEC=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8").match(/const SPEC=`([\s\S]*?)`;/)[1]
  .split(/\n/).flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
const MD=SPEC.map((e)=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const STARTS=new Set();
for(let a=ENTRY_FULL;a<SPAN_HI;){ const op=REF_MEM[a]; const l=LEN[MD[op]]||1;
  if(op===0x02) throw new Error("线性反汇编在 $"+a.toString(16)+" 脱轨（SOP）");
  STARTS.add(a); a+=l; }
/* ── 与已入库 P5c6 golden 交叉核对（G1a 的独立锚点）───────────────────── */
function readRecordDomainGolden(){
  const f=path.join(W,"tapes/dd2_record_domain_v1.jsonl");
  let codeHex=null,rawHex=null,rawLo=null;
  for(const line of fs.readFileSync(f,"utf8").split("\n")){ if(!line) continue; const o=JSON.parse(line);
    if(o.t==="code") codeHex=o.hex;
    if(o.t==="raw"){ rawHex=o.hex; rawLo=o.lo; } }
  if(!codeHex||!rawHex) throw new Error("读不到 P5c6 golden 的 code/raw 行");
  if(rawLo.toUpperCase()!=="$"+RAW_LO.toString(16).toUpperCase())
    throw new Error("P5c6 raw 段起点与本批不同："+rawLo);
  return {codeHex,rawHex};
}
/* ── G3 写面闭合：抽样跑一遍并比较整页 $0000-$07FF ───────────────────────── */
const CENSUS={n:0,extra:[]};
{
  const allowed=(x)=>new Set(CELLS.map((c)=>c+x).concat([0x04,0x29,0x2a,0x2b,0x2c]));
  const note=(run,x)=>{ CENSUS.n++; const al=allowed(x);
    for(const d of run.census){ const a=d[0];
      if(a>=0x100&&a<0x200) continue;                    // 栈页：PHP/PLA/RTS 自己要用
      if(!al.has(a)) CENSUS.extra.push([a,d[1]]); } };
  let k=0;
  for(let g=0;g<128;g+=5){ for(let r=0;r<128;r+=5){
      const m=resolve(g,r); if(m.cls==="w") continue;
      if((k++%3)!==0) continue;
      const run=runPoint(REF,{entry:ENTRY_FULL,slot:0,x:0,bf:g,c7:r,cam:FIX_CAM,base:FIX_BASE,
        s04:FIX_S04,pre:PRE0.slice(),seed:JUNK_SEED,census:true}); totalExec++;
      note(run,0);
      if(CENSUS.n>=240) break; } if(CENSUS.n>=240) break; }
  const shapes=[[0x01,0x02,0x03,0x04,0x05,0x06,0x07,0x08],   // 两半都装载
                [SENT,0x02,0x03,0x04,0x05,0x06,0x07,0x08],   // 前半跳过（窗口前移）
                [0x01,0x02,0x03,0x04,SENT,0x06,0x07,0x08],   // 后半跳过
                [SENT,SENT,0x03,0x04,SENT,SENT,0x07,0x08]];  // 两半都跳过
  for(const rec of shapes) for(const x of [0,3,7]) for(const c7 of [0x00,0x80]){
    const run=loaderRun(REF,{rec,c7,x,rowPtr:rowBuf,census:true}); totalExec++; note(run,x); }
}
/* ── G6 无关性：整页垃圾换种子，输出必须逐字节相同（w 类除外）───────────────── */
const JUNK={n:0,bad:0,seeds:4};
{
  const seeds=[]; for(let i=1;i<=JUNK.seeds;i++) seeds.push(JUNK_SEED+i*7919);
  const same=(a,b)=>a.c===b.c&&a.s04===b.s04&&a.post.join()===b.post.join();
  for(let g=0;g<128;g+=7){ for(let r=0;r<128;r+=11){
      const m=resolve(g,r); if(m.cls==="w") continue;
      const base=runPoint(REF,{entry:ENTRY_FULL,slot:0,x:0,bf:g,c7:r,cam:FIX_CAM,base:FIX_BASE,
        s04:FIX_S04,pre:PRE0.slice(),seed:JUNK_SEED}); totalExec++; JUNK.n++;
      for(const sd of seeds){
        const run=runPoint(REF,{entry:ENTRY_FULL,slot:0,x:0,bf:g,c7:r,cam:FIX_CAM,base:FIX_BASE,
          s04:FIX_S04,pre:PRE0.slice(),seed:sd}); totalExec++;
        if(!same(base,run)) JUNK.bad++; } } }
  const recs=[[0x01,0x02,0x03,0x04,0x05,0x06,0x07,0x08],[SENT,0x02,0x03,0x04,0x05,0x06,0x07,0x08]];
  for(const rec of recs) for(const c7 of [0x00,0x80]) for(const cam of [[0x00,0x00],[0x7f,0xff]]){
    const o={rec,c7,cam,rowPtr:rowBuf,pre:PRE0.slice()};
    const b=lawRun(Object.assign({},o,{seed:JUNK_SEED}));
    for(const sd of seeds) if(!same(b,lawRun(Object.assign({},o,{seed:sd})))) JUNK.bad++;
  }
}
/* ── 闸门 ───────────────────────────────────────────────────────────────── */
{
  const total=A_ROWS.reduce((a,r)=>a+r.cls.length,0);
  gate("G4a 两层间接的地址律 ⟺ 只读 raw 的复算：组基与行指针逐点相同（域 "+total+" 点）",
    ACNT.grpBad===0&&ACNT.rpBad===0,
    "组基差异 "+ACNT.grpBad+"／行指针差异 "+ACNT.rpBad+"／raw 外无从复算 "+ACNT.rpUnknown
    +"｜类分布 z "+ACNT.z+" p "+ACNT.p+" w "+ACNT.w+"（工具分类与复算分类差异 "+ACNT.clsBad+"）");
  ACNT.clsBad=ACNT.clsBad||0;
  gate("G4b 分类口径＝机器行指针是否落在入库 raw 内；复算能取到指针时两边分类必须一致",
    ACNT.clsBad===0&&ACNT.w>0,"raw 外无从复算 "+ACNT.rpUnknown+" 点（其中机器读到 0 或有 p 行的照常判定），"
    +"w 类 "+ACNT.w+" 点只判地址律（不判定项已在契约里单列）；分类不符 "+ACNT.clsBad);
  gate("G5a 装载律复算 ⟺ 机器：A 层 z∪p 共 "+(ACNT.z+ACNT.p)+" 点，形状／进位／$04／12 格逐点相同",
    ACNT.shapeBad===0&&ACNT.cBad===0&&ACNT.s04Bad===0&&ACNT.cellBad===0&&ACNT.exitBad===0,
    "形状 "+ACNT.shapeBad+"／C "+ACNT.cBad+"／$04 "+ACNT.s04Bad+"／格 "+ACNT.cellBad
    +"／出口-进位不符 "+ACNT.exitBad);
  gate("G5b 空记录（行指针=0）机器上 12 格全部保持入口现场",
    ACNT.zTouched===0,"z 类 "+ACNT.z+" 点里被改写的格 "+ACNT.zTouched);
  gate("G5c 取负段两条腿：加数全 2^"+(Math.log2(BCNT.points)).toFixed(0)+" 机器 ⟺ 模型",
    BCNT.shapeBad===0&&BCNT.cBad===0&&BCNT.s04Bad===0&&BCNT.cellBad===0,
    "点 "+BCNT.points+"｜形状 "+BCNT.shapeBad+"／C "+BCNT.cBad+"／$04 "+BCNT.s04Bad+"／格 "+BCNT.cellBad);
  gate("G5d 机器内部互查：第二条取负腿与第一条腿同 (a,b) 逐字节相同（"
     +BCNT.leg2Checked+" 点，rec0=$7F 的哨兵行除外）",BCNT.leg2Bad===0,"不符 "+BCNT.leg2Bad);
  gate("G5e 重定位算术：加数 × 加数低字节全 "+CCNT.points+" 点机器 ⟺ 模型",
    CCNT.shapeBad===0&&CCNT.cellBad===0,"形状 "+CCNT.shapeBad+"／格 "+CCNT.cellBad);
  gate("G5f 四处 STA 拷贝互查：$b,x 腿 ⟺ $20,x 腿、$8,x 腿 ⟺ $1d,x 腿",
    CCNT.copyBad===0&&CCNT.xCopyBad===0,"$b,x 不符 "+CCNT.copyBad+"／$8,x 不符 "+CCNT.xCopyBad);
  gate("G5g 高字节平移：同一 (加数,低字节) 换相机高字节 256 值 ⇒ 低字节不变、高字节平移",
    CCNT.hiBad===0,"点 "+CCNT.hiPoints+"｜不符 "+CCNT.hiBad);
  gate("G5h 写回目的址随 X=$1C：D 层 "+DCNT.points+" 点（X 全 0..7）机器 ⟺ 模型",
    DCNT.cellBad===0&&DCNT.shapeBad===0&&DCNT.s04Bad===0&&DCNT.cBad===0&&DCNT.grpBad===0&&DCNT.rpBad===0,
    "格 "+DCNT.cellBad+"／形状 "+DCNT.shapeBad+"／$04 "+DCNT.s04Bad+"／C "+DCNT.cBad
    +"／组基 "+DCNT.grpBad+"／行指针 "+DCNT.rpBad+"｜$04 位对 X==0→7:6、X!=0→5:4");
  gate("G5i 哨兵层与入口现场层：E "+E_LINES.reduce((a,l)=>a+l.n,0)
     +" 点＋F "+F_LINES.reduce((a,l)=>a+l.n,0)+" 点机器 ⟺ 模型",
    CNT.shapeBad===0&&CNT.cBad===0&&CNT.s04Bad===0&&CNT.cellBad===0,
    "点 "+CNT.points+"｜形状 "+CNT.shapeBad+"／C "+CNT.cBad+"／$04 "+CNT.s04Bad+"／格 "+CNT.cellBad);
  const P5C6=readRecordDomainGolden();
  gate("G1a 装载段 250 个代码字节逐字节等于已入库的 P5c6 golden（跨产物交叉，不用本批自证）",
    hexOf(ENTRY_FULL,SPAN_HI-ENTRY_FULL)===P5C6.codeHex
    &&Buffer.from(RAW).toString("hex")===P5C6.rawHex,
    "code 250 B＋raw "+RAW.length+" B 同时比对 P5c6 的 code/raw 行；另 17 段 keySites 模式做映射自检");
  gate("G1b 观测到的执行 PC 全部是合法指令起始址（指令表与解释器同源）",
    SEENAPI.everyHitIn(STARTS)===true,"越界 PC "+(SEENAPI.offenders()||"0"));
  const miss=[...STARTS].filter((a)=>!SEENAPI.hit(a));
  gate("G1c 装载段每条指令至少被一个点执行过（定义域完备，不是抽样凑数）",
    miss.length===0,"起始址 "+STARTS.size+" 条，未覆盖 "+miss.map((a)=>"$"+a.toString(16)).join(" "));
  gate("G2 出口唯一且与进位同义：C=1 ⟺ 从 $B4D1（sec/rts）离开、C=0 ⟺ 从 $B4CF（clc/rts）离开",
    EXITS.bad===0,"点 "+EXITS.n+"｜不符 "+EXITS.bad+"｜空记录里非别名的格改动 "+EXITS.zTouched
    +"（X=7 时 $22+7 与 $29 同址，空记录仍会被组基低字节写一次，单列为别名不计为改动）");
  gate("G3 写面闭合：$0000-$07FF 上除 12 个目的格、$04、$29..$2C 与栈页外零改动",
    CENSUS.extra.length===0&&CENSUS.n>0,"抽样 "+CENSUS.n+" 点｜越界写入 "+CENSUS.extra.length
    +" 处 "+CENSUS.extra.slice(0,6).map((e)=>"$"+e[0].toString(16)).join(" "));
  gate("G6 无关性：换 $0000-$07FF 全页垃圾种子后 12 格／$04／C 逐字节相同",
    JUNK.bad===0,"点 "+JUNK.n+"×种子 "+JUNK.seeds+"｜不符 "+JUNK.bad
    +"（w 类点除外：它们的格值本就取决于 raw 外内存）");
  gate("G7 raw 段 ⟺ 参照机内存逐字节相同；映射自检 17 段字节模式全中",
    RAW.length===RAW_HI-RAW_LO,"raw "+RAW.length+" B");
  const multi=[...A_STEPS.entries()].filter((e)=>e[1].size>1);
  gate("G8 步数是站点访问集合的函数：同一集合内步数唯一 ⇒ 这些站点已完整刻画路径",
    multi.length===0,"类 "+A_STEPS.size+"｜多值类 "+multi.length+" "+multi.slice(0,3).map((e)=>e[0]).join(" "));
}

/* ── golden 落盘 ─────────────────────────────────────────────────────────── */
{
  const miss=[...STARTS].filter((a)=>!SEENAPI.hit(a));
  put({t:"head",chan:"dd2-record-grid/v1",batch:"P5c8",rom:ROM_MD5,quick:QUICK,
    prgBlock:PRG_BLOCK,status0:h2(STATUS0),seed:JUNK_SEED,ret:h4(RET),
    entry:{full:h4(ENTRY_FULL),loader:h4(LOADER)},span:[h4(ENTRY_FULL),h4(SPAN_HI)],
    exits:{loaded:h4(EXIT_LOADED),empty:h4(EXIT_EMPTY)},
    cells:CELLS.map(h2),cellRole:["$1d rec0/取负/基准低","$1e 基准高","$1f rec1/取负加数",
      "$20 rec2/相机低","$21 相机高","$22 rec3","$08 rec4/取负/基准低","$09 基准高",
      "$0a rec5/取负加数","$0b rec6/相机低","$0c 相机高","$0d rec7"],
    idxCells:{slotCell:h2(SLOT_CELL),slotX:h2(SLOT_X),m4:h2(M4),bf:h2(C_BF),c7:h2(C_C7),
      cam:[h2(C_CAM),h2(C_CAMH)],base:[h2(C_BASE),h2(C_BASEH)]},
    sentinel:h2(SENT),shapeBits:{front:1,back:2,recenter:4,empty:8,neg:16},
    m4Rule:"入口 &= X==0?$3f:$cf；前半段装载 |= X==0?$40:$10；后半段装载 |= X==0?$80:$20",
    polarity:"C=1 ⟺ 行指针==0（jmp $b4d0 sec/rts，且一个字节都不写）；C=0 ⟺ 装载（clc/rts）",
    law:"见 specs/gamediff/README.md 与 evidence/p5c6_record_domain.md §2；本通道不命名 R-*",
    stride:A_ROWS.length?A_ROWS[0].stride:1,
    rowEnc:"B/C/E/F 每行＝[v0]＋v1＋cols 各一字节（hex 串联，行宽固定）；two=true 的行带 v0 前缀（F 层两个扫描量都要落盘，否则行无法自解释）。"
      +"v0 落在 spec.vmask[0]／spec.pmask 指明的列，v1 落在 spec.vmask[1] 的列并按 spec.into "
      +"同时充当相机或基准的一个字节；spec 里被遮罩覆盖的列只是占位。",
    classes:{z:ACNT.z,p:ACNT.p,w:ACNT.w,rpUnknown:ACNT.rpUnknown},
    aLayer:{slot:A_SLOTS,x:A_X,cam:FIX_CAM,base:FIX_BASE,s04:FIX_S04,pre:PRE0.map(h2)},
    loaderLayer:{rowRam:h4(rowBuf),note:"合成记录行写在 RAM $0400；未改任何代码字节；"
      +"$2B:$2C 直接指向它。入口 $B40C 在实战带内没有真实调用站（P5c6 [S5] jsr $b40C 全图 0 站），"
      +"这一层只是为了让算术定义域可穷举而人工进入，A 层与 D 层才是整段真调用的口径"},
    keySites:KEY_SITES.map((k)=>[h4(k.a),k.hex,k.note]),
    instr:{starts:STARTS.size,miss:miss.map((a)=>h4(a))},
    exec:totalExec,gates:{pass:pcount,fail:fails}});
  put({t:"raw",lo:h4(RAW_LO),hi:h4(RAW_HI),hex:Buffer.from(RAW).toString("hex")});
  for(const r of A_ROWS) put(Object.assign({t:"A"},r));
  for(const l of B_LINES) put(Object.assign({t:"B1"},l));
  for(const l of C_LINES) put(Object.assign({t:"C1"},l));
  for(const l of C3_LINES) put(Object.assign({t:"C3"},l));
  for(const l of C_HI) put(Object.assign({t:"C2"},l));
  put({t:"D",n:D_ROWS.length,rows:D_ROWS});
  for(const l of E_LINES) put(Object.assign({t:"E"},l));
  for(const l of F_LINES) put(Object.assign({t:"F"},l));
  fs.writeFileSync(OUT,LINES.join("\n")+"\n");
}
const sha=(f)=>crypto.createHash("sha256").update(fs.readFileSync(f)).digest("hex");
console.log("");
console.log("GATE "+(fails===0?"PASS":"FAIL")+" "+pcount+"/"+(pcount+fails)
  +"  执行 "+totalExec+" 点  "+((Date.now()-T0)/1000).toFixed(1)+" s");
console.log(path.basename(OUT)+"  "+fs.statSync(OUT).size+" B  sha256="+sha(OUT));
if(fails!==0) process.exitCode=1;
