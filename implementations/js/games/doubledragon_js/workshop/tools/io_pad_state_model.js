"use strict";
/* P5c15 add22 · 手柄组（$4016/$4017）的状态清单——"实现②要长的那几个变量"够不够、哪几条在本带是白给的
 * ────────────────────────────────────────────────────────────────────────────────
 * add20 说：PAD 组两盘全部"给定读前现场复算中"（$4016 56624 笔／$4017 56624 笔），要长的状态是
 * "移位计数＋OUT0＋按键状态"。那句话只到"给定读前现场，读回值没有第二种可能"，不是"模型能自己推"。
 * 本件把它推到底：**模型自己演化状态、自己预测每一笔读回值**，机器只当证人。三条独立问题分开记：
 *   ① 状态够不够＝五个变量（joyXStrobeState×2、joypadOutputBit0、joypadLastWrite、joypadLastWriteCycle）
 *      ＋一条按键数组，全由模型自己按源码规则推进；与机器逐笔比读回值，另在三个点上比状态
 *      （读决策前／读之后／写之后）。状态分岔与读数分岔分开记，才知道错在推进规则还是错在合成规则。
 *   ② 通道必不必得＝模型跑不动的那几条外部输入：CPU 周期差（判 ">1 周期"）、APU put/get 相位
 *      （＝cycles 奇偶）、读时总线锁存的高 3 位、磁带按键流。每条做一个"退化成常数/换旧值"的反事实，
 *      量出本带因它错几笔——错 0 笔＝本带上白给，写进状态清单就是超发。
 *   ③ 规则有没有牙＝逐条规则做反事实（浮高那一支反过来、三条 OUT0 边沿路各删一条、计数过 8 停／走、
 *      OUT0=1 短路与否）。与机器同形但"改掉也不变"的规则本带不可证伪，一律进缺样本清单，不许算已证。
 * ★合成带（本批的第二条证人通道）：自然带里"移位计数走到 8 以后""OUT0 被按住不放"这两类分支根本没有
 *   样本（add20 已登记 >=8 恒 0）。所以另写一条 37 笔的事件脚本，**同一份脚本同时喂参照实现与本模型**
 *   （参照机＝直接调 bus._joyWrite/_joyRead/setButtons 并把 cycles 摆在脚本指定的值上，不开帧），
 *   逐笔比设备字节＋比末态五个变量。这样那两类分支也有了证人，而且证人来自参照实现不是我的手算。
 *   合成带还顺带量出一件自然带量不出的事：反事实"计数过 8 是否继续推进"在读回值上**结构等价**
 *   （>=8 的读数恒为浮高 1，而任何复位都把计数清零），所以实现②不需要区分它——这与"没有样本"是两码事。
 * ★口径：模型不读机器状态，只吃四样——(a) io 事件本身（$4016 写／$4016-$4017 读，址与写值）
 *   (b) 机器自己的 CPU 周期与 put/get 相位 (c) 读时锁存 dataBus（raw 与 post-sync 两份，用于量不对称）
 *   (d) 磁带按键流。模型初值＝带首从机器快照灌入（那是灌初值，不是推演），这句话印进读数。
 * ★边界（不许说过头）：量的是参照实现 boards/dd2/{memory,apu}.js 的手柄口，不是真机硬件；本件不判定、
 *   不进闸门表、不碰通道、不写 tapes/、不命名 R-*。
 * 用法：node tools/io_pad_state_model.js [--tape a,b] [--frames 12000]
 *       > evidence/p5c15_add22_padmodel.txt   （计时与 rss 走 stderr，stdout 逐字节可复现）*/
const fs=require("fs"),path=require("path");
const W=path.join(__dirname,"..");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const romBuf=require("./rom_image.js").readRom([]);
const TAPES=arg("--tape",path.join(W,"tapes/tape_bot10.json")+","+path.join(W,"tapes/tape_advL4.json"))
  .split(",").map((x)=>x.trim()).filter((x)=>x);
const N=parseInt(arg("--frames","12000"),10);
const hex=(v,n)=>((("0".repeat(n||2))+((v>>>0).toString(16))).slice(-(n||2)));
const $2=(v)=>"$"+hex(v,2), $8=(v)=>"$"+hex(v,8);
const ck0=(c,mm)=>{if(!c)throw new Error("自检不过："+mm);};
ck0(hex(0x0a,2)==="0a"&&hex(0x1234,4)==="1234","hex() 位宽自检");
const fnv=(h,v)=>{h^=(v>>>0);h=Math.imul(h,16777619)>>>0;return h;};
/* add20 的"现场"字段表：io_source_census.js 的 snap() 取这八格 PPU 字段＋dataBus＋手柄五格。
 * 本件只关心"哪一格进了手柄读回值的合成"，所以两份快照逐格比，逐格计数，不合成一个布尔。 */
const PPU_FIELDS=[["openBus","openBus"],["readBuffer","readBuffer"],["vblank","vblankFlag"],
  ["s0Hit","s0Hit"],["overflow","overflow"],["rendering","renderingOn"],["line","line"],["dot","dot"]];
const snapPpu=(ppu)=>PPU_FIELDS.map((f)=>((ppu[f[1]]|0)&0xffff));

/* ── 结构守卫：模型的每条规则都抄自源码，源码一改而守卫不红，本件印的就是旧实现的成绩单 ── */
const MEM=fs.readFileSync(path.join(W,"boards/dd2/memory.js"),"utf8");
const APU=fs.readFileSync(path.join(W,"boards/dd2/apu.js"),"utf8");
const STATE_ASSIGN=(MEM.match(/this\.state\[i\]=/g)||[]).length;
const STATE_NEW=(MEM.match(/this\.state=new Array/g)||[]).length;
const GUARDS=[
  ["memory.js：$4016 的合成＝设备低 5 位 | dataBus 高 3 位",MEM,
   /case 0x4016: return \(this\._joyRead\(1\)&0x1f\)\|\(this\.dataBus&0xe0\);/],
  ["memory.js：$4017 同形（端口 2）",MEM,
   /case 0x4017: return \(this\._joyRead\(2\)&0x1f\)\|\(this\.dataBus&0xe0\);/],
  ["memory.js：写 $4016 走 _joyWrite",MEM,/case 0x4016: this\._joyWrite\(value\); return;/],
  ["memory.js：_joyWrite 先记 cycle=this.cycles（模型采样的周期口径）",MEM,
   /_joyWrite\(value\)\{\s*\n\s*const cycle=this\.cycles;/],
  ["memory.js：_joyWrite 里第一条判据＝\">1 周期\"",MEM,/if\(cycle-this\.joypadLastWriteCycle>1\)\{/],
  ["memory.js：那条判据里的边沿＝1→0 清零两个移位计数",MEM,
   /if\(this\.joypadOutputBit0===1&&prevBit===0\)\{ this\.joy1StrobeState=0; this\.joy2StrobeState=0; \}/],
  ["memory.js：旧写那条路搬引脚前先看 prevBit!==OUT0",MEM,
   /const prevBit=this\.joypadLastWrite&1;\s*\n\s*if\(prevBit!==this\.joypadOutputBit0\)\{/],
  ["memory.js：写时更新只在非 put 周期",MEM,/if\(!this\.apu\._isPutCycle\(\)\)\{\s*\n\s*const newBit=value&1;/],
  ["memory.js：_joyWrite 记 lastWrite/lastWriteCycle 在写时更新之前",MEM,
   /this\.joypadLastWrite=value; this\.joypadLastWriteCycle=cycle;/],
  ["memory.js：_syncJoypadOutput 用最后一次写的 bit0 补边沿，然后搬到引脚",MEM,
   /if\(this\.joypadOutputBit0===1&&newBit===0\)\{ this\.joy1StrobeState=0; this\.joy2StrobeState=0; \}\s*\n\s*this\.joypadOutputBit0=newBit;/],
  ["memory.js：_syncJoypadOutput 读的就是 lastWrite 那一格（所以它必须进状态清单）",MEM,
   /_syncJoypadOutput\(\)\{\s*\n\s*const newBit=this\.joypadLastWrite&1;/],
  ["memory.js：_joyRead 先 sync",MEM,/_joyRead\(who\)\{\s*\n\s*this\._syncJoypadOutput\(\);/],
  ["memory.js：OUT0=1 时读回恒为第 0 位（A 键）",MEM,/if\(this\.joypadOutputBit0\) return c\.state\[0\];/],
  ["memory.js：移位计数<8 取 state[strobe]，>=8 线浮高读 1",MEM,/let ret=strobe<8\?c\.state\[strobe\]:1;/],
  ["memory.js：只有移位计数<8 才推进计数",MEM,
   /if\(strobe<8\)\{\s*\n\s*if\(who===1\) this\.joy1StrobeState\+\+; else this\.joy2StrobeState\+\+;/],
  ["memory.js：按键数组只有两个来源——构造置满 0x40 与 setBits 的 0x41/0x40",MEM,
   /this\.state=new Array\(8\)\.fill\(0x40\);[\s\S]{0,400}setBits\(bits\)\{ for\(let i=0;i<8;i\+\+\) this\.state\[i\]=\(bits>>i\)&1\?0x41:0x40; \}/],
  ["memory.js：setButtons 是按键数组唯一的对外入口",MEM,/setButtons\(who,bits\)\{ this\.controllers\[who\]\.setBits\(bits\); \}/],
  ["memory.js：read() 读 $4016 不追平 PPU、读 $4017 追平（同步不对称）",MEM,
   /if\(addr<0x8000&&\(addr<0x4000\|\|addr>=0x4020\|\|addr===0x4017\)\) this\._syncPpu\(addr\);/],
  ["memory.js：read() 先 cycles++ 再分发（raw 锁存的采样口径）",MEM,/read\(addr,constVal\)\{[\s\S]{0,160}this\.cycles\+\+;/],
  ["memory.js：$4015 的应答不写外部锁存（所以只有 4016/4017 参与高 3 位口径）",MEM,
   /else if\(addr===0x4015\)\{\s*\n\s*\/\/ Internal to the 2A03: doesn't update the external data bus\./],
  ["apu.js：put/get 相位＝cpu.cycles 的奇偶",APU,/_isPutCycle\(\)\{ return \(this\.cpu\.cycles&1\)===1; \}/]];
ck0(STATE_ASSIGN===1&&STATE_NEW===1,"按键数组的赋值点静态枚举不是 1+1 处（实得 "+STATE_ASSIGN+"+"
  +STATE_NEW+"）＝守卫那条\"只有两个来源\"没被静态口径钉住");
const GR=GUARDS.map((g)=>[g[0],g[2].test(g[1])]);
const GRFAIL=GR.filter((g)=>!g[1]).map((g)=>g[0]);

/* ── 变体表：每项一条通道退化或一条规则反事实；名称会被证据清单 QUOTE 引用，改字面＝改清单 ── */
const VARIANTS=[
  ["正解（模型自己演化五个状态）",{}],
  ["通道退化：把 \">1 周期\" 判据当恒真（不看 CPU 周期差）",{gapAlways:true}],
  ["通道退化：APU 相位当恒 get（写时更新永远执行）",{phaseAlwaysGet:true}],
  ["通道退化：高 3 位当常数 $40（不用读时锁存）",{fixedHigh:0x40}],
  ["通道退化：高 3 位用同步前（raw）那份锁存",{rawHigh:true}],
  ["通道退化：按键流当全松开（不吃磁带）",{noButtons:true}],
  ["规则反事实：第 8 位以后线浮高改成读 0",{floatLow:true}],
  ["规则反事实：删掉\"写时边沿\"那一路（只留 sync 补边沿）",{noWriteEdge:true}],
  ["规则反事实：删掉\"_joyWrite 里 >1 周期那次旧写\"这一路",{noOldWriteEdge:true}],
  ["规则反事实：移位计数到 8 就停（>=8 也照样推进）",{advancePast8:true}],
  ["规则反事实：OUT0=1 时不再短路回第 0 位（仍按移位计数取位）",{noHeld:true}],
  ["规则反事实：删掉读时 sync 补边沿那一路（只靠写时更新）",{noSync:true}],
  ["规则反事实：1→0 边沿不清零移位计数（只搬引脚）",{noStrobeReset:true}]];
const VCFG=Object.fromEntries(VARIANTS.map((v)=>[v[0],v[1]]));
/* 两条"高 3 位取哪一份"的变体属于合成口径类：它们改的是 case 0x4016 那一行的合成，
 * 而合成带/穷举带里根本没有 dataBus（那里只比设备低 5 位）＝对它们"同分/零分歧"是空判据，
 * 唯一的证人是自然带上的直测量（高 3 位取值分布＋窗内 dataBus 变动笔数）。标出来，不混进闭包判据。 */
const VCHAN={[VARIANTS[3][0]]:"compose",[VARIANTS[4][0]]:"compose"};
/* 状态清单真正的"格"（模型要维护的状态位）：每条变体挂到它主要探的那一格上。
 * 一条变体改不动读回值不等于它那一格不必维护——判据落在格上，不落在单条变体上。 */
const VCELL={};
VCELL[VARIANTS[1][0]]="joypadLastWriteCycle（\">1 周期\"判据与旧写重放）";
VCELL[VARIANTS[2][0]]="通道：CPU 周期奇偶（APU put/get 相位）";
VCELL[VARIANTS[3][0]]="通道：读时总线锁存 dataBus 高 3 位";
VCELL[VARIANTS[4][0]]="通道：高 3 位的采样点（raw／进应答站时）";
VCELL[VARIANTS[5][0]]="controllers[w].state[8]（按键数组）";
VCELL[VARIANTS[6][0]]="移位计数 joy1StrobeState/joy2StrobeState";
VCELL[VARIANTS[7][0]]="OUT0 引脚 joypadOutputBit0";
VCELL[VARIANTS[8][0]]=VCELL[VARIANTS[1][0]];  // 同一条判据的另一条腿（旧写重放那条路）
VCELL[VARIANTS[9][0]]="移位计数 joy1StrobeState/joy2StrobeState";
VCELL[VARIANTS[10][0]]="OUT0 引脚 joypadOutputBit0";
VCELL[VARIANTS[11][0]]="joypadLastWrite（读时要拿它的 bit0 补边沿）";
VCELL[VARIANTS[12][0]]="移位计数 joy1StrobeState/joy2StrobeState";
/* 每条变体对应状态清单里的哪一格（印表用；正解不对应任何一格） */
const VITEM={
  [VARIANTS[1][0]]:"joypadLastWriteCycle",
  [VARIANTS[2][0]]:"APU put/get 相位",
  [VARIANTS[3][0]]:"读时锁存高 3 位",
  [VARIANTS[4][0]]:"读时锁存高 3 位（raw／post-sync 之分）",
  [VARIANTS[5][0]]:"controllers[w].state[8]",
  [VARIANTS[6][0]]:"移位计数 >=8 那一支",
  [VARIANTS[7][0]]:"joypadOutputBit0（写时那条边沿路）",
  [VARIANTS[8][0]]:"joypadLastWriteCycle（旧写重放那条路）",
  [VARIANTS[9][0]]:"移位计数过 8 之后",
  [VARIANTS[10][0]]:"joypadOutputBit0（按住不放短路那一支）",
  [VARIANTS[11][0]]:"joypadLastWrite（读时补边沿）",
  [VARIANTS[12][0]]:"移位计数（1→0 复位）"};

/* ── 模型 ─────────────────────────────────────────────────────────────────────────
 * 状态只有五格＋两个按键数组：lastWrite / lastWriteCycle / outBit0 / strobe[1..2] / state[1..2][8] */
class PadModel{
  constructor(init,cfg){ this.c=cfg||{};
    this.lastWrite=init.lastWrite; this.lastWriteCycle=init.lastWriteCycle;
    this.outBit0=init.outBit0; this.strobe={1:init.s1,2:init.s2};
    this.state={1:init.st1.slice(),2:init.st2.slice()};
    this.evWrite=0; this.evRead=0; this.nGap=0; this.nGapHit=0; this.nPut=0; this.nGet=0;
    this.nEdgeW=0; this.nEdgeS=0; this.nEdgeO=0; this.nReset=0; this.predDev=0; }
  setBits(who,bits){ if(this.c.noButtons) return;
    for(let i=0;i<8;i++) this.state[who][i]=((bits>>i)&1)?0x41:0x40; }
  /* 边沿＝源码那三处同形的两行：1→0 清零两个移位计数，然后把引脚搬到 newBit */
  edge(newBit,which){ if(this.outBit0===1&&newBit===0&&!this.c.noStrobeReset){
      this.strobe[1]=0; this.strobe[2]=0; this.nReset++; }
    if(this.outBit0!==newBit){ if(which==="w")this.nEdgeW++; else if(which==="s")this.nEdgeS++; else this.nEdgeO++; }
    this.outBit0=newBit; }
  onWrite(value,cycle,put){ this.evWrite++;
    if(this.c.gapAlways||cycle-this.lastWriteCycle>1){ this.nGapHit++;
      if(!this.c.noOldWriteEdge){ const prev=this.lastWrite&1;
        if(prev!==this.outBit0&&!this.c.noWriteEdge) this.edge(prev,"o"); } }
    else this.nGap++;
    this.lastWrite=value; this.lastWriteCycle=cycle;
    if(this.c.phaseAlwaysGet||!put){ if(!this.c.noWriteEdge) this.edge(value&1,"w"); }
    else this.nPut++; }
  sync(){ if(this.c.noSync) return; const nb=this.lastWrite&1;
    if(nb!==this.outBit0) this.edge(nb,"s"); }
  onRead(who){ this.evRead++; this.sync();
    /* 源码 OUT0=1 那一支在推进移位计数之前就 return 了＝按住不放期间计数冻住。
     * 合成带第一版就在这一支绊倒：读数逐笔对，计数却每笔多走一格。 */
    if(this.outBit0&&!this.c.noHeld){ this.predDev=this.state[who][0]&0x1f; return this.predDev; }
    const st=this.strobe[who];
    const ret=(st<8)?this.state[who][st]:(this.c.floatLow?0:1);
    if(st<8||this.c.advancePast8) this.strobe[who]++;
    this.predDev=ret&0x1f; return this.predDev; }
  /* 合成＝源码 case 0x4016 那一行；高 3 位取哪一份锁存由 cfg 决定（②的通道口径） */
  compose(postDb,rawDb){ const high=(this.c.fixedHigh!==undefined)?this.c.fixedHigh
      :(this.c.rawHigh?rawDb:postDb);
    return ((this.predDev&0x1f)|(high&0xe0))&0xff; }
  snap(){ return [this.strobe[1],this.strobe[2],this.outBit0,this.lastWrite,this.lastWriteCycle]; }
}
const newPad=(cfg,init)=>new PadModel(Object.assign({lastWrite:0,lastWriteCycle:-2,outBit0:0,s1:0,s2:0,
  st1:new Array(8).fill(0x40),st2:new Array(8).fill(0x40)},init||{}),cfg||{});
const newInit=(b)=>({lastWrite:b.joypadLastWrite,lastWriteCycle:b.joypadLastWriteCycle,
  outBit0:b.joypadOutputBit0,s1:b.joy1StrobeState,s2:b.joy2StrobeState,
  st1:Array.from(b.controllers[1].state),st2:Array.from(b.controllers[2].state)});
const MACH_SNAP=(b)=>[b.joy1StrobeState,b.joy2StrobeState,b.joypadOutputBit0,
  b.joypadLastWrite,b.joypadLastWriteCycle];
ck0(/^\s+this\.joy1StrobeState=0; this\.joy2StrobeState=0;$/m.test(MEM)&&
  /^\s+this\.joypadLastWrite=0; this\.joypadLastWriteCycle=-2; this\.joypadOutputBit0=0;$/m.test(MEM),
  "合成带复位到构造初值这件事没有源码行支撑（构造那两行改了要同步改 SYNTH 的复位）");

/* ── 合成带：37 笔事件，同一份脚本喂参照机与本模型 ─────────────────────────────────
 * 自然带没走到的两类分支在这里必须有样本：移位计数走到 8 以后（浮高）、OUT0 被按住不放。
 * 周期值都由脚本指定（偶＝get，奇＝put），所以 put/get 两条腿与 \">1 周期\" 三条腿都能各开一次。*/
const SYN=[
  ["b",1,0x0b],
  ["r",1],["r",1],["r",1],["r",1],["r",1],["r",1],["r",1],["r",1],["r",1],["r",1],
  ["w",1,100],
  ["r",1],["r",1],["r",1],
  ["w",0,101],
  ["r",1],["r",1],
  ["b",2,0x91],
  ["r",2],["r",2],
  ["w",1,130],
  ["w",0,131],
  ["w",1,150],
  ["r",1],["r",1],
  ["w",0,151],
  ["r",2],["r",2],
  ["w",0,200],
  ["r",1],["r",1],["r",1],["r",1],
  ["r",2],["r",2],["r",2],["r",2],["r",2],["r",2],["r",2],["r",2],["r",2],["r",2],
  ["w",1,201],
  ["r",1],["r",1]];
const SYN_READS=SYN.filter((o)=>o[0]==="r").length;
const SYNTH_INIT=(b)=>{ b.joy1StrobeState=0; b.joy2StrobeState=0; b.joypadLastWrite=0;
  b.joypadLastWriteCycle=-2; b.joypadOutputBit0=0; b.cycles=0;
  b.controllers[1].state.fill(0x40); b.controllers[2].state.fill(0x40); };
function runSynth(api){ const dev=[],tr=[];
  for(const op of SYN){
    if(op[0]==="b") api.setBits(op[1],op[2]);
    else if(op[0]==="w") api.write(op[1],op[2]);
    else { const who=op[1], pre=api.snap();
      dev.push(api.read(who));
      tr.push({who:who,preOut:pre[2],preSt:(who===1?pre[0]:pre[1])}); } }
  return {dev:dev,tr:tr,snap:api.snap()}; }
function synthMachine(){ const m=new Machine(Buffer.from(romBuf)); const b=m.bus; SYNTH_INIT(b);
  return {api:{setBits:(w,bi)=>b.setButtons(w,bi),
    write:(v,c)=>{ b.cycles=c; b._joyWrite(v); },
    read:(who)=>b._joyRead(who)&0x1f, snap:()=>MACH_SNAP(b)}, bus:b}; }
function synthModel(cfg){ const p=newPad(cfg);
  return {api:{setBits:(w,bi)=>p.setBits(w,bi),
    write:(v,c)=>p.onWrite(v,c,(c&1)===1), read:(who)=>p.onRead(who), snap:()=>p.snap()}, m:p}; }
const SYN_M=synthMachine(); const SYNBASE=synthModel();
const SM=runSynth(SYN_M.api), SB=runSynth(SYNBASE.api);
const SYN_EQ=(a,b)=>a.length===b.length&&a.every((x,i)=>x===b[i]);
/* 合成带覆盖：从正解模型那趟的读数与计数器取（模型与机器末态必须相同，见断言，否则这些数不给机器说话） */
const SYN_COV={held:SB.tr.filter((t)=>t.preOut).length, floatHigh:SB.tr.filter((t)=>t.preSt>=8).length,
  port2:SB.tr.filter((t)=>t.who===2).length, reset:SYNBASE.m.nReset, putDefer:SYNBASE.m.nPut,
  gapHit:SYNBASE.m.nGapHit, edgeW:SYNBASE.m.nEdgeW, edgeS:SYNBASE.m.nEdgeS, edgeO:SYNBASE.m.nEdgeO,
  reads:SB.tr.length};
const SYN_VAR=VARIANTS.map((v)=>{ const r=runSynth(synthModel(v[1]).api);
  return {name:v[0],devEq:SYN_EQ(SM.dev,r.dev),snapEq:SYN_EQ(SM.snap,r.snap),
    dev:r.dev,snap:r.snap}; });
/* 设备流（观测量）与末态（仪器量）分开判：只在末态上分得出＝那条规则不改任何可观测行为 */

/* ── 自然带 ─────────────────────────────────────────────────────────────────────── */
function newAg(){ const z=()=>({n:0,h:0});
  return {perPort:{1:z(),2:z()},varHit:{},varDiffPort:{},
    preDiv:0,postDiv:0,wrDiv:0,divFirstFrame:-1,divFirstField:"",divFirstGot:"",
    sHist:{1:new Map(),2:new Map()},s8:{1:0,2:0},outHigh:0,outLow:0,
    posOne:new Map(),posZero:new Map(),pressRead:0,relRead:0,
    dbDrift:{1:0,2:0},ppuDrift:{1:0,2:0},fDiff:new Map(),highHist:new Map(),
    gapHit:0,gapNo:0,putCnt:0,getCnt:0,edgeW:0,edgeS:0,edgeO:0,resetN:0,
    wr16:0,wr16bus:0,samples:[],miss:[]}; }
function probe(tapePath){
  const doc=JSON.parse(fs.readFileSync(tapePath,"utf8"));
  const tape=doc.frames||[];
  const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
  if(N>tape.length) throw new Error("--frames "+N+" 超过带长 "+tape.length+"（别拿空帧充数）");
  const m=new Machine(Buffer.from(romBuf));
  const bus=m.bus, mem=bus.mem;
  const AG=newAg(); const S={read:0,io:0,rd16:0,rd17:0,padN:0,frames:0,btn:0,btnNz:0,btnXfail:0,btnBits:new Array(8).fill(0),
    sig:{1:0,2:0}};
  for(const v of VARIANTS){ AG.varHit[v[0]]={n:0,h:0}; AG.varDiffPort[v[0]]={1:0,2:0}; }
  const init=newInit(bus); AG.init=init;
  const MODELS=VARIANTS.map((v)=>new PadModel(init,v[1]));
  const RAW={addr:-1,db:0,ppu:null}; let FRAME=-1;
  const cmpState=(tag)=>{ const a=MODELS[0].snap(), b=MACH_SNAP(bus);
    for(let i=0;i<a.length;i++) if(a[i]!==b[i]){ AG[tag+"Div"]++;
      if(AG.divFirstFrame<0){ AG.divFirstFrame=FRAME; AG.divFirstField=tag+"|"+["s1","s2","outBit0","lastWrite","lastWriteCycle"][i];
        AG.divFirstGot="模型 "+a[i]+" vs 机器 "+b[i]; } return; } };
  /* 按键流：模型自己按 setBits 规则重建 8 格状态（与机器同一份输入，不是抄机器状态） */
  const oSB=bus.setButtons;
  bus.setButtons=function(who,bits){ for(const mo of MODELS) mo.setBits(who,bits);
    return oSB.call(this,who,bits); };
  /* 写事件：模型吃 (值,机器周期,put 相位) */
  const oJW=bus._joyWrite;
  bus._joyWrite=function(value){ const cyc=this.cycles, put=(cyc&1)===1; AG.wr16++;
    for(const mo of MODELS) mo.onWrite(value,cyc,put);
    const r=oJW.call(this,value); cmpState("wr"); return r; };
  /* 读事件：模型自己算设备字节（合成放在 _regLoad，那里才看得见 dataBus） */
  const oJR=bus._joyRead;
  bus._joyRead=function(who){ const dev=oJR.call(this,who)&0x1f;
    for(const mo of MODELS) mo.onRead(who); return dev; };
  const oRL=bus._regLoad;
  bus._regLoad=function(addr){
    if(addr!==0x4016&&addr!==0x4017) return oRL.call(this,addr);
    const who=(addr===0x4016)?1:2;
    const postDb=this.dataBus, rawDb=(RAW.addr===addr)?RAW.db:this.dataBus;
    const postPpu=snapPpu(this.ppu), rawPpu=(RAW.addr===addr)?RAW.ppu:snapPpu(this.ppu);
    cmpState("pre");
    const preSt=MODELS[0].strobe[who], preOut=MODELS[0].outBit0;
    const actual=oRL.call(this,addr);
    cmpState("post");
    S.padN++; AG.perPort[who].n++;
    AG.sHist[who].set(preSt,(AG.sHist[who].get(preSt)||0)+1);
    if(preSt>=8) AG.s8[who]++;
    if(preOut) AG.outHigh++; else AG.outLow++;
    AG.highHist.set(postDb&0xe0,(AG.highHist.get(postDb&0xe0)||0)+1);
    if(postDb!==rawDb) AG.dbDrift[who]++;
    for(let fi=0;fi<PPU_FIELDS.length;fi++) if(postPpu[fi]!==rawPpu[fi]){
      AG.ppuDrift[who]++; const fn=PPU_FIELDS[fi][0]; AG.fDiff.set(fn,(AG.fDiff.get(fn)||0)+1); }
    const dev=actual&0x1f;
    if(dev) AG.pressRead++; else AG.relRead++;
    const pk=who+":"+(preSt<8?preSt:"8+");
    if(dev) AG.posOne.set(pk,(AG.posOne.get(pk)||0)+1); else AG.posZero.set(pk,(AG.posZero.get(pk)||0)+1);
    S.sig[who]=fnv(fnv(S.sig[who],who*257+preSt),actual);
    for(let vi=0;vi<VARIANTS.length;vi++){ const v=VARIANTS[vi], mo=MODELS[vi];
      const pred=mo.compose(postDb,rawDb); const H=AG.varHit[v[0]];
      H.n++; if(pred===actual) H.h++;
      else { AG.varDiffPort[v[0]][who]++;
        if(mo===MODELS[0]&&AG.miss.length<4) AG.miss.push("      f="+FRAME+" 端口"+who+" 模型预测 "+$2(pred)
          +" 机器实读 "+$2(actual)+"（模型移位计数 "+preSt+" OUT0 "+preOut+" lastWrite "+$2(mo.lastWrite)
          +" 锁存 post "+$2(postDb)+" raw "+$2(rawDb)+"）"); } }
    const b0=MODELS[0];
    if(AG.samples.length<8) AG.samples.push("      f="+FRAME+" 端口"+who+" 计数 "+preSt+" OUT0 "+preOut
      +" → 设备 "+$2(dev)+"｜实读 "+$2(actual)+"｜锁存 post "+$2(postDb)+" raw "+$2(rawDb)
      +(postDb!==rawDb?"（同步把锁存挪了）":""));
    return actual; };
  const oR=bus.read, oW=bus.write;
  bus.read=function(a,cv){ S.read++; if(a>=0x2000&&a<=0x4017)S.io++;
    if(a===0x4016)S.rd16++; else if(a===0x4017)S.rd17++;
    if(a===0x4016||a===0x4017){ RAW.addr=a; RAW.db=this.dataBus; RAW.ppu=snapPpu(this.ppu); }
    else RAW.addr=-1;
    return oR.call(this,a,cv); };
  bus.write=function(a,v){ if(a===0x4016) AG.wr16bus++; return oW.call(this,a,v); };
  const t0=Date.now();
  for(let f=0;f<N;f++){ FRAME=f;
    if(f<tape.length){ const bt=tape[f]|0; S.btn=fnv(S.btn,bt);
      let pop=0; for(let b=0;b<8;b++) if(bt&(1<<b)){ pop++; S.btnBits[b]++; }
      if(pop) S.btnNz++;
      bus.setButtons(1,bt);
      let nz=0; const stt=bus.controllers[1].state;
      for(let b=0;b<8;b++) if(stt[b]!==0x40) nz++;
      if(nz!==pop) S.btnXfail++; }
    const pk=pokes.get(f);
    if(pk) for(const w of pk){ if(w.addr>=0&&w.addr<mem.length) mem[w.addr]=w.value; }
    m.frame(); S.frames++; }
  const b0=MODELS[0];
  AG.gapHit=b0.nGapHit; AG.gapNo=b0.nGap; AG.putCnt=b0.nPut; AG.getCnt=b0.evWrite-b0.nPut;
  AG.edgeW=b0.nEdgeW; AG.edgeS=b0.nEdgeS; AG.edgeO=b0.nEdgeO; AG.resetN=b0.nReset;
  return {tag:path.basename(tapePath),secs:((Date.now()-t0)/1000).toFixed(1),S:S,AG:AG,doc:doc};
}
/* ── 结构等价扫描：把"这条反事实改了不起任何事"从猜测变成穷举 ───────────────────────
 * 自然带与合成带都可能没踩到某条分支。这里用一个定种子 LCG 造脚本狂轰，凡"改了不起任何事"
 * 的规则就是结构性冗余（模型不需要区分它），与"本带没有样本"是两种不同的结论。 */
function lcgrun(seed){ let s=seed>>>0; return ()=>{ s=(Math.imul(s,1664525)+1013904223)>>>0; return s/4294967296; }; }
/* 400 本×48 事件，定种子＝所有变体共用同一批脚本（可分辨性差异只能来自规则本身）。
 * 脚本自己也要交覆盖率：没踩到那条分支的"穷举同分"是假的等价，所以正解那一路的
 * >=8 读／按住读／put 写／旧写命中全部记下来，断言里用。 */
function sweepVar(name,cfg){ const rnd=lcgrun(0x5eed22); let scripts=0,ops=0,devDiff=0,snapDiff=0;
  const cov={rd:0,wr:0,s8:0,held:0,put:0,gap:0};
  let gapHit=0;
  for(let k=0;k<400;k++){ const base=newPad(); const alt=newPad(cfg);
    const devB=[],devA=[]; let cyc=1;
    for(let o=0;o<48;o++){ const r=rnd();
      if(r<0.18){ const who=rnd()<0.5?1:2; const bits=Math.floor(rnd()*256);
        base.setBits(who,bits); alt.setBits(who,bits); ops++; }
      else if(r<0.45){ cyc+=1+Math.floor(rnd()*6); const v=Math.floor(rnd()*2);
        base.onWrite(v,cyc,(cyc&1)===1); alt.onWrite(v,cyc,(cyc&1)===1); ops++;
        cov.wr++; if((cyc&1)===1)cov.put++; }
      else { const who=rnd()<0.6?1:2; const st=base.strobe[who];
        cov.rd++; if(st>=8)cov.s8++; if(base.outBit0)cov.held++;
        devB.push(base.onRead(who)); devA.push(alt.onRead(who)); ops++; } }
    scripts++;
    if(devB.join(",")!==devA.join(",")) devDiff++;
    if(base.snap().join(",")!==alt.snap().join(",")) snapDiff++;
    gapHit+=base.nGapHit; }
  cov.gap=gapHit;
  return {name:name,scripts:scripts,ops:ops,devDiff:devDiff,snapDiff:snapDiff,cov:cov}; }
/* 只对"两条带都分不出来"的变体做穷举；正解自己不参与 */
const UNDET_NAMES=[];
const SWEEP=(()=>{ const RUNS0=TAPES.map((t)=>probe(t)); return RUNS0; })();
const RUNS=SWEEP;
function natDiff(name){ let d=0; for(const R of RUNS) d+=(R.AG.varHit[name].n-R.AG.varHit[name].h); return d; }
function synDev(name){ const x=SYN_VAR.find((y)=>y.name===name); return !x.devEq; }
function synState(name){ const x=SYN_VAR.find((y)=>y.name===name); return !x.snapEq; }
const VSTAT=VARIANTS.slice(1).map((v)=>({name:v[0],cfg:v[1],nat:natDiff(v[0]),syn:synDev(v[0]),
  synState:synState(v[0]),
  kind:(v[0].indexOf("通道退化")===0?"通道":"规则"),item:VITEM[v[0]]||"—",
  chan:VCHAN[v[0]]||"state",cell:VCELL[v[0]]||"未归类"}));
VSTAT.forEach((x)=>{ if(!x.nat&&!x.syn&&x.chan==="state") UNDET_NAMES.push(x.name); });
const SWEEPS=UNDET_NAMES.map((n)=>sweepVar(n,VCFG[n]));
const SWEEP_BY=new Map(SWEEPS.map((x)=>[x.name,x]));
const SWEEP_HIT=SWEEPS.filter((x)=>x.devDiff>0);
const SWEEP_EQUIV=SWEEPS.filter((x)=>!x.devDiff);
const distinguishable=(x)=>x.nat>0||x.syn||!!(SWEEP_BY.get(x.name)&&SWEEP_BY.get(x.name).devDiff>0);

/* ── 断言 ─────────────────────────────────────────────────────────────────────── */
const A=[]; const bad=[]; const missing=[]; let ITEMS=new Map(); const ck=(c,mm)=>{A.push({ok:!!c,msg:mm}); if(!c)bad.push(mm);};
/* 构造初值那两行也当守卫用（合成带的复位必须等于构造初值） */
const GUARDS2=[["memory.js：构造里移位计数置 0",MEM,/^\s+this\.joy1StrobeState=0; this\.joy2StrobeState=0;$/m],
  ["memory.js：构造里 lastWrite=0／lastWriteCycle=-2／OUT0=0（合成带复位照这三格）",MEM,
   /^\s+this\.joypadLastWrite=0; this\.joypadLastWriteCycle=-2; this\.joypadOutputBit0=0;$/m]];
const GRALL=GR.concat(GUARDS2.map((g)=>[g[0],g[2].test(g[1])]));
const GRFAILX=GRALL.filter((g)=>!g[1]).map((g)=>g[0]);
ck(!GRFAILX.length,"[全局] 结构守卫 "+(GRALL.length-GRFAILX.length)+"/"+GRALL.length+" 命中源码"
  +(GRFAILX.length?"（实红："+GRFAILX.join("；")+"）":"")+"＝源码改了而守卫不红，下面印的全是旧实现的成绩单");
ck(TAPES.length>=2&&RUNS.length===TAPES.length,"[全局] 必须至少两盘（实测 "+TAPES.length
  +" 条带／"+RUNS.length+" 趟）＝单带不能谈两盘独立性");
ck(SM.dev.length===SYN_READS&&SB.dev.length===SYN_READS,"[合成带] 脚本要产生 "+SYN_READS
  +" 笔读（机器 "+SM.dev.length+"／模型 "+SB.dev.length+"）＝对不上说明有一方把事件吃掉了");
{ let k=-1; for(let i=0;i<Math.max(SM.dev.length,SB.dev.length);i++) if(SM.dev[i]!==SB.dev[i]){k=i;break;}
  ck(k<0,"[合成带] 同一份 "+SYN_READS+" 笔脚本喂参照机与本模型：设备字节必须逐笔相同（实测首岔第 "
    +(k<0?"—":k+1)+" 笔 机器 "+(k<0?"—":$2(SM.dev[k]))+" 模型 "+(k<0?"—":$2(SB.dev[k]))
    +"；全同 "+SYN_READS+"/"+SYN_READS+"）＝模型推进规则与参照实现不符"); }
ck(SYN_EQ(SM.snap,SB.snap),"[合成带] 末态五个变量必须逐格相同（机器 "+SM.snap.join(":")
  +" vs 模型 "+SB.snap.join(":")+"）＝读数一样而状态不一样＝有两套状态机凑巧同分，清单不能算闭合");
ck(SYN_COV.floatHigh>0&&SYN_COV.held>0,"[合成带] 必须覆盖自然带没有的两类分支：移位计数 >=8 的读 "
  +SYN_COV.floatHigh+" 笔／OUT0 按住不放的读 "+SYN_COV.held+" 笔＝两类都没有，合成带白造");
ck(SYN_COV.port2>0&&SYN_COV.putDefer>0&&SYN_COV.gapHit>0,"[合成带] put 推迟 "+SYN_COV.putDefer
  +" 次／旧写路命中 "+SYN_COV.gapHit+" 次／端口 2 读 "+SYN_COV.port2+" 笔，三条腿都要有样本");
ck(SWEEPS.length===UNDET_NAMES.length,"[结构等价] 每条\"两条带都分不出来\"的反事实都要有穷举裁决"
  +"（待裁决 "+UNDET_NAMES.length+" 条／已裁决 "+SWEEPS.length+" 条）＝分类有缺口");
ck(SWEEP_HIT.length+SWEEP_EQUIV.length===SWEEPS.length,"[结构等价] 裁决必须二选一（找得到反例 "
  +SWEEP_HIT.length+" 条／零分歧 "+SWEEP_EQUIV.length+" 条＝合计 "+SWEEPS.length
  +" 条）＝有第三条状态说明扫描本身出错了");
RUNS.forEach((R)=>{ const T="["+R.tag+"] ",AG=R.AG,S=R.S,AGn=AG.perPort[1].n+AG.perPort[2].n;
  const pos=AG.varHit[VARIANTS[0][0]];
  ck(S.rd16+S.rd17===AGn&&S.padN===AGn,T+"两条独立计数通道必须相等：总线读钩子 "+(S.rd16+S.rd17)
    +"（$4016 "+S.rd16+"＋$4017 "+S.rd17+"）＝_regLoad 钩子 "+S.padN+"＝应答站钩子 "+AGn
    +"＝有第三条读写路径绕过钩子（例如编译产物走别的口），下面逐笔对拍的覆盖面就不是全部");
  ck(AG.wr16===AG.wr16bus,T+"$4016 写也要两条通道相等：bus.write 钩子 "+AG.wr16bus
    +" vs _joyWrite 钩子 "+AG.wr16+"＝写事件有漏采，OUT0 那条引脚链就有人没吃到");
  ck(pos.n>0&&AG.perPort[1].n>0&&AG.perPort[2].n>0,T+"两个端口都要真有读样本（$4016 "
    +AG.perPort[1].n+"／$4017 "+AG.perPort[2].n+"）＝分母 0 的组不配进下面的判定");
  ck(pos.h===pos.n,T+"正解模型自己演化状态预测的读回值必须逐笔＝机器实读（实测 "+pos.h+"/"+pos.n
    +"，差异 "+(pos.n-pos.h)+" 笔）＝状态清单还缺一格或推进规则还差一条");
  ck(AG.preDiv===0&&AG.postDiv===0&&AG.wrDiv===0,T+"模型状态与机器状态在三个点上都不能分岔：读决策前 "
    +AG.preDiv+"／读之后 "+AG.postDiv+"／写之后 "+AG.wrDiv+"（首岔 第 "+(AG.divFirstFrame>=0
    ?AG.divFirstFrame:"—")+" 帧 "+(AG.divFirstField||"—")+" "+(AG.divFirstGot||"")
    +"）＝读数对而状态分岔＝凑巧同分，不能算推演闭合");
  ck(!S.btnXfail,T+"按下帧数这笔账必须与机器自己的按键格逐帧相等（实测本带按下帧 "+S.btnNz+"/"+S.frames
    +"，与机器按键格不符 "+S.btnXfail+" 帧）＝这个分母本身没记账（本件第一版就把它写成恒 0 的死计数，"
    +"害得下面那条按下位断言永远绿、还印出一句自相矛盾的话）");
  ck(AG.pressRead>0||!S.btnNz,T+"按下位要被读到才有证人：本带按键流有 "+S.btnNz+"/"+S.frames
    +" 帧处于按下（逐位按下帧数 "+S.btnBits.join(" ")+"），而设备低 5 位非零的读只有 "+AG.pressRead
    +" 笔（全零 "+AG.relRead+"）＝按下从没落在被读到的那一格上（已进缺样本清单）");
  ck(AG.pressRead===0||AG.varHit[VARIANTS[5][0]].h<pos.n,T+"按下位既然被读到过 "+AG.pressRead
    +" 笔，反事实\"按键流当全松开\"就必须不中（实测仍中 "+AG.varHit[VARIANTS[5][0]].h+"/"+pos.n
    +"）＝它都不错，上面那条逐笔命中就有假");
  ck(AG.dbDrift[1]+AG.dbDrift[2]===0,T+"从 bus.read 入口到应答站入口这段窗里，总线锁存 dataBus 必须一动"
    +"不动（实测有差 $4016 "+AG.dbDrift[1]+"／$4017 "+AG.dbDrift[2]+" 笔）＝有 DMA 在窗里 fetch 改写锁存，"
    +"\"高 3 位用哪一份锁存\"还得再判一次");
  ck(AG.ppuDrift[1]===0,T+"读 $4016 不追平 PPU：窗内那八格 PPU 现场必须零变动（实测 "+AG.ppuDrift[1]+"/"
    +AG.perPort[1].n+" 笔有差）＝read() 把 $4017 单列进同步条件这件事在数据上没有后果");
  ck(AG.ppuDrift[2]>0,T+"读 $4017 会追平 PPU：窗内 PPU 现场必须真有变动（实测 "+AG.ppuDrift[2]+"/"
    +AG.perPort[2].n+" 笔）＝add20 那句\"$4016 现场有差 0 而 $4017 有差 56320\"不复现，那两个数得重新解释");
});
/* 状态清单闭合判据：每一格都要有一条反事实能在自然带／合成带／穷举扫描里改出**读回值**差异。
 * 只在移位计数那一格留痕（读回值改不动）不算证据——那格根本不是观测量。 */
const ITEMS_ALL=new Map();
{ const items=new Map();
  VSTAT.forEach((x)=>{ if(!ITEMS_ALL.has(x.item)) ITEMS_ALL.set(x.item,[]); ITEMS_ALL.get(x.item).push(x); });
  VSTAT.filter((x)=>x.chan==="state").forEach((x)=>{ if(!items.has(x.cell)) items.set(x.cell,[]);
    items.get(x.cell).push(x); });
  const dead=Array.from(items.entries()).filter((e)=>!e[1].some(distinguishable)).map((e)=>e[0]);
  ck(!dead.length,"[状态清单] 每一格都要至少有一条反事实改得出读回值（自然带／合成带／400 本穷举三个渠道任一）"
    +"（实测一格都改不出的格："+(dead.length?dead.join("、"):"无")+"）＝那一格根本不参与读回值的合成，"
    +"不该写进状态清单（合成口径类不在这条判据里，它们由直测量说话）");
  ck(RUNS.every((R)=>R.AG.highHist.size>=1&&R.AG.highHist.size<=8),
    "[状态清单] 合成口径类的直测量要有落点：高 3 位取值种数 "+Array.from(new Set(RUNS.map((R)=>R.AG.highHist.size)))
    .join("/")+" 种（实测分布见各盘\"读时锁存口径\"）＝种数为 0 说明没记到东西");
  ck(SWEEPS.every((x)=>x.cov.rd>0&&(x.cov.s8>0||x.cov.held>0)&&x.cov.gap>0&&x.cov.put>0),
    "[结构等价] 穷举扫描的脚本必须真踩到那条分支（400 本共 "+(SWEEPS.length?SWEEPS[0].cov.rd:0)
    +" 笔读，其中计数 >=8 "+(SWEEPS.length?SWEEPS[0].cov.s8:0)+" 笔、OUT0 按住 "
    +(SWEEPS.length?SWEEPS[0].cov.held:0)+" 笔、put 周期写 "+(SWEEPS.length?SWEEPS[0].cov.put:0)
    +" 次、旧写路 "+(SWEEPS.length?SWEEPS[0].cov.gap:0)+" 次）＝脚本没踩到就宣布\"穷举同分\"是假的等价");
  ITEMS=ITEMS_ALL; }
/* 两盘独立性：先看输入流是否真的分岔，再要求 io 读回流分岔（add20：两盘 io 差异全部经过手柄） */
const BTNSAME=RUNS.every((R)=>R.S.btn===RUNS[0].S.btn);
RUNS.forEach((R)=>{ if(!BTNSAME){ const o=RUNS.find((X)=>X!==R);
  ck(R.S.sig[1]!==o.S.sig[1]||R.S.sig[2]!==o.S.sig[2],"[两盘] "+R.tag+" 与 "+o.tag
    +" 的手柄读回字节流必须不同（输入流已分岔 "+$8(R.S.btn)+" vs "+$8(o.S.btn)
    +"，而读回流签名相同）＝本盘的手柄读没有吃到输入分岔，下面所有\"本带\"结论只是单盘结论"); } });
/* ── 缺样本登记 ───────────────────────────────────────────────────────────────── */
RUNS.forEach((R)=>{ const AG=R.AG,T=R.tag;
  VSTAT.forEach((x)=>{ if(x.nat) return;
    const sw=SWEEP_BY.get(x.name);
    const why=x.chan==="compose"?(x.name.indexOf("常数")>=0
        ?"直测量：本带每次读手柄时锁存高 3 位都是同一取值（分布见各盘\"读时锁存口径\"）＝\"高 3 位来自总线锁存\""
          +"与\"恒这一取值\"在本带不可分辨（合成带与穷举里没有 dataBus，对这条是空判据，不参与裁决）"
        :"直测量：从 bus.read 入口到应答站入口窗内 dataBus 变动 0 笔（见各盘）＝\"用读前那一份\"与\"用进应答站时那一份\""
          +"在本带不可分辨（同上，合成带/穷举对这条是空判据）")
      :(x.syn?"合成带分得出、自然带分不出＝本带白给，换一条带就要带上它"
      :(sw?(sw.devDiff?"合成带也同分，但 400 本×48 事件穷举找得到反例（读回值分歧 "+sw.devDiff
          +"/"+sw.scripts+" 本）＝规则确有牙，是这两条带都没踩到"
        :"合成带同分、穷举 400 本×48 事件读回值也零分歧＝结构性冗余，实现②不必区分这条")
        :"没做穷举（分类缺口）"));
    missing.push(T+" ▸ "+x.kind+"「"+x.name.replace(/^[^：]+：/,"")+"」（状态清单格："
      +x.item+"）本带 "+AG.varHit[x.name].n+" 笔读全部照中＝本带不可证伪；"+why+"；不许算已证"); });
  const s8=AG.s8[1]+AG.s8[2];
  if(!s8) missing.push(T+" ▸ 移位计数 >=8 那一支（浮高读 1）本带 0 笔：计数分布 "
    +Array.from(AG.sHist[1].keys()).sort((a,b)=>a-b).join(" ")+"（端口1）／"
    +Array.from(AG.sHist[2].keys()).sort((a,b)=>a-b).join(" ")
    +"（端口2），最远只走到第 7 位＝\"浮高\"与\"计数过 8 停\"在本带没有样本（与 add20 的 >=8 恒 0 同读数）");
  if(!AG.outHigh) missing.push(T+" ▸ OUT0=1 的读 "+AG.outHigh+"/"+(AG.outHigh+AG.outLow)
    +"＝本带从没在按住不放期间读过，短路那一支（恒读第 0 位）没有样本");
  if(!AG.pressRead&&R.S.btnNz) missing.push(T+" ▸ 按下位读回 0 笔（按键流有 "+R.S.btnNz+"/"+R.S.frames
    +" 帧处于按下）：本带读回时刻移位计数从没停在被按下的那一格＝\"按键数组进读回值\"在本带没有证人");
  if(!AG.posOne.get("2:0")&&!Array.from(AG.posOne.keys()).some((k)=>k.indexOf("2:")===0))
    missing.push(T+" ▸ 端口 2 的按键位：本带按下位读回 0 笔（磁带只喂端口 1，端口 2 八格恒 0x40）"
      +"＝controllers[2].state 这一格在本带没有证人，端口 2 只验到了移位计数与引脚");
  { const nev=[]; for(let b=0;b<8;b++) if(!R.S.btnBits[b]) nev.push(b);
    if(nev.length) missing.push(T+" ▸ 按键流逐位覆盖：第 "+nev.join("、")+" 位在本带 "+R.S.frames
      +" 帧里从没按下（逐位按下帧数 "+R.S.btnBits.join(" ")
      +"）＝controllers[1].state 在这几位上只有松开值 0x40 的证人，按下值 0x41 从没被读到过"
      +"（这条在第一版里根本印不出来：那时按下帧数是个恒 0 的死计数）"); }
  if(!AG.putCnt) missing.push(T+" ▸ put 周期（cycles 奇）的 $4016 写 0 笔：APU 相位那条\"写时不搬引脚\""
    +"在本带没有样本");
  if(!AG.getCnt) missing.push(T+" ▸ get 周期（cycles 偶）的 $4016 写 0 笔：写时更新那条路在本带没有样本");
  if(!AG.gapHit) missing.push(T+" ▸ \">1 周期\"判据为真的写 0 笔／为假 "+AG.gapNo
    +" 笔：旧写重放那条路在本带从没执行");
  if(!AG.gapNo) missing.push(T+" ▸ \">1 周期\"判据为假的写 0 笔／为真 "+AG.gapHit
    +"：本带每次都像隔了很远，周期差这条通道没有反例");
  [["写时边沿",AG.edgeW],["读时 sync 补边沿",AG.edgeS],["旧写重放补边沿",AG.edgeO]].forEach((e)=>{
    if(!e[1]) missing.push(T+" ▸ 三条 OUT0 边沿路里的「"+e[0]+"」本带执行 0 次＝那一路没有动态证人（源码事实仍在守卫里）"); });
  if(!AG.ppuDrift[2]) missing.push(T+" ▸ 窗内 PPU 现场变动在端口 2 也是 0 笔：add20 那个 0 与 56320 的"
    +"同步不对称在本件口径下不复现（带太短或那段 PPU 没跑）＝不许引用它当本带结论");
  if(AG.highHist.size<2) missing.push(T+" ▸ 读手柄时锁存高 3 位只取过 "+Array.from(AG.highHist.keys())
    .sort((a,b)=>a-b).map((k)=>$2(k)).join("/")+" 一种值＝\"高 3 位来自总线锁存\"在本带无法与\"恒 $40\"区分"); });
/* ── 读数 ─────────────────────────────────────────────────────────────────────── */
const out=[];
out.push("# P5c15 add22 · 手柄组（$4016/$4017）的状态清单：实现②要长的那几个变量够不够、哪几条在本带是白给的");
out.push("# 重跑：node tools/io_pad_state_model.js --tape "+TAPES.map((t)=>path.relative(W,t)).join(",")
  +" --frames "+N+"）");
out.push("# 参照机＝真 ROM 解释执行。量的是 boards/dd2/{memory,apu}.js 的手柄口回路，不是真机硬件。");
out.push("# 模型只吃四样：io 事件（写值/读址）＋机器的 CPU 周期与 put-get 相位＋读时锁存 dataBus＋磁带按键流；");
out.push("# 模型初值＝带首从机器快照灌入（下面印出那五个初值）＝那是灌初值，不是推演，带首之前的历史不在本件范围内。");
out.push("# 不判定、不进闸门表、不碰通道、不写 tapes/、不命名 R-*。");
out.push("");
out.push("[结构守卫] "+(GRALL.length-GRFAILX.length)+"/"+GRALL.length+" 命中源码");
for(const g of GRALL) out.push("  "+(g[1]?"OK  ":"××× ")+g[0]);
out.push("  按键数组的赋值点静态枚举＝构造 "+STATE_NEW+" 处＋setBits "+STATE_ASSIGN+" 处（别处没人写它）");
out.push("");
out.push("[合成带自检]（"+SYN_READS+" 笔事件脚本，同一份喂参照机与本模型：参照机直接调 bus._joyWrite/_joyRead/"
  +"setButtons，cycles 摆在脚本指定值上，不开帧——自然带踩不到的两类分支在这里必须有证人）");
out.push("  设备字节流 参照机 "+SM.dev.map((x)=>x&1).join(""));
out.push("  设备字节流 正解模型 "+SB.dev.map((x)=>x&1).join("")
    +"　＝逐笔 "+(SYN_EQ(SM.dev,SB.dev)?("相同 "+SB.dev.length+"/"+SB.dev.length):"有差"));
out.push("  末态五个变量 [s1,s2,OUT0,lastWrite,lastWriteCycle]：参照机 "+SM.snap.join(":")
  +"　正解模型 "+SB.snap.join(":")+(SYN_EQ(SM.snap,SB.snap)?"　相同":"　不同"));
out.push("  合成带覆盖：计数 >=8 的读 "+SYN_COV.floatHigh+" 笔／OUT0 按住的读 "+SYN_COV.held
  +" 笔／端口 2 读 "+SYN_COV.port2+" 笔／put 周期写推迟 "+SYN_COV.putDefer
  +" 次／旧写路命中 "+SYN_COV.gapHit+" 次／边沿执行 写时 "+SYN_COV.edgeW+"＋sync "+SYN_COV.edgeS
  +"＋旧写 "+SYN_COV.edgeO+"＝清零 "+SYN_COV.reset+" 次");
out.push("  各反事实在这条合成带上的可分辨性（同一份脚本，看它与参照机分不分得出）：");
for(const v of VARIANTS.slice(1)){ const x=SYN_VAR.find((y)=>y.name===v[0]);
  out.push("    "+(x.devEq&&x.snapEq?"同分  ":"分得出")+"  "+v[0]
    +(x.devEq?"":"（设备流第 "+(x.dev.findIndex((d,i)=>d!==SM.dev[i])+1)+" 笔起分岔）")
    +(x.devEq&&!x.snapEq?"（读数同、末态 "+x.snap.join(":")+" vs "+SM.snap.join(":")+"）":""));}
out.push("");
if(UNDET_NAMES.length){ out.push("[结构等价扫描]（自然带＋合成带都分不出的反事实，再用定种子 LCG 造 400 本×48 事件穷举）");
  for(const x of SWEEPS) out.push("  "+(x.devDiff?"××× ":"等价 ")+x.name+"　"+x.scripts
    +" 本／"+x.ops+" 事件：读回值分歧 "+x.devDiff+" 本"
    +(x.snapDiff?"（末态分歧 "+x.snapDiff+" 本＝只在不被观测的移位计数上留痕，不改任何读回值）"
      :"（末态也逐格相同）"));
  out.push("");}
/* 判定必须看穷举扫描的实际裁决：本件第一版在这里印死了穷举同分，
 * 可穷举明明对两条通道退化找到了读回值反例（见上面结构等价扫描那两行）＝同一份文档自相矛盾。
 * 合成口径类更不能说穷举同分，那两条对合成带/穷举根本是空判据。 */
function verdictOf(x){ const sw=SWEEP_BY.get(x.name);
  if(x.nat) return "本带必须带（改它错 "+x.nat+" 笔）";
  if(x.syn) return "本带白给（换一条带就要带）";
  if(x.chan==="compose") return "本带读回改不动，但合成带与穷举里没有总线锁存＝三条渠道都是空判据，改由本盘直测量判";
  if(!sw) return "本带读回改不动且没做穷举（分类缺口）";
  if(sw.devDiff) return "本带读回改不动，但 400 本×48 事件穷举找得到反例（读回值分歧 "+sw.devDiff
    +"/"+sw.scripts+" 本）＝规则确有牙，是这两条带都没踩到";
  return "读回值不可分辨（穷举 "+sw.scripts+" 本×48 事件读回值零分歧＝实现②不必区分"
    +(x.synState?"，只在不被观测的计数器上留痕":"")+"）"; }
for(const R of RUNS){ const AG=R.AG,S=R.S,pos=AG.varHit[VARIANTS[0][0]];
  const I=AG.init;
  out.push("════ 带 "+R.tag+"　$4016 读 "+AG.perPort[1].n+"／$4017 读 "+AG.perPort[2].n
    +"／$4016 写 "+AG.wr16+"　总线读 "+S.read+" 次　io 带 [$2000,$4017] 读 "+S.io+" 次");
  out.push("  带首灌进模型的初值（不是推演）：移位计数 "+I.s1+"/"+I.s2+"、OUT0 "+I.outBit0
    +"、lastWrite "+$2(I.lastWrite)+"、lastWriteCycle "+I.lastWriteCycle
    +"、按键格 端口1 "+I.st1.map((x)=>$2(x)).join(" ")+"／端口2 "+I.st2.map((x)=>$2(x)).join(" "));
  out.push("[① 状态够不够] 正解逐笔对拍 "+pos.h+"/"+pos.n+"（差异 "+(pos.n-pos.h)+" 笔）"
    +"；状态三点分岔：读决策前 "+AG.preDiv+"／读之后 "+AG.postDiv+"／写之后 "+AG.wrDiv);
  if(AG.miss.length){ out.push("  首批差异现场："); for(const s of AG.miss) out.push(s); }
  out.push("  状态逐格证人：移位计数 端口1 取值 "+Array.from(AG.sHist[1].keys()).sort((a,b)=>a-b).join(" ")
    +"（>=8 读 "+AG.s8[1]+" 笔）／端口2 取值 "+Array.from(AG.sHist[2].keys()).sort((a,b)=>a-b).join(" ")
    +"（>=8 读 "+AG.s8[2]+" 笔）；1→0 清零 "+AG.resetN+" 次");
  out.push("    OUT0 在决策点为 1 的读 "+AG.outHigh+" 笔／为 0 的读 "+AG.outLow
    +" 笔；三条边沿路执行 写时 "+AG.edgeW+"／sync "+AG.edgeS+"／旧写 "+AG.edgeO);
  out.push("    lastWrite 被写 "+AG.wr16+" 次；\">1 周期\"判据 真 "+AG.gapHit+" 次／假 "+AG.gapNo
    +" 次；put 周期写 "+AG.putCnt+"／get 周期写 "+AG.getCnt);
  out.push("    按键格读回：按下位 "+AG.pressRead+" 笔／松开位 "+AG.relRead
    +" 笔；按下位落在的格 "+Array.from(AG.posOne.keys()).sort().join(" ")
    +"（端口 2 的按下位 "+Array.from(AG.posOne.keys()).filter((k)=>k.indexOf("2:")===0).length+" 种）");
  out.push("[② 通道必不必得] 与 [③ 规则有没有牙]（差异＝该变体在本带上错的笔数；合成带＝上面那条 37 笔脚本）");
  for(const x of VSTAT){ const H=AG.varHit[x.name],D=AG.varDiffPort[x.name];
    out.push("  ["+x.kind+"] "+x.name);
    out.push("        本带差异 "+(H.n-H.h)+"/"+H.n+"（端口1 "+D[1]+"／端口2 "+D[2]
      +"）　合成带 "+(x.syn?"读回值分得出":(x.synState?"读回值同分（只在计数那格留痕）":"读回值同分"))
      +"　判定 "+verdictOf(x)
      +"　清单格 "+x.item); }
  out.push("[读时锁存口径] 从 bus.read 入口到应答站入口这段窗里：总线锁存 dataBus 变动 端口1 "
    +AG.dbDrift[1]+"/"+AG.perPort[1].n+"、端口2 "+AG.dbDrift[2]+"/"+AG.perPort[2].n
    +"＝参与合成的那一格在进应答站前已经定死（有 DMA 在窗里 fetch 才不会是 0）；同一段窗里 PPU 侧 "
    +"八格 PPU 现场（add20 的 snap 字段表）有差 端口1 "+AG.ppuDrift[1]+"/"+AG.perPort[1].n+"、端口2 "
    +AG.ppuDrift[2]+"/"+AG.perPort[2].n+"，逐格 "
    +Array.from(AG.fDiff.entries()).sort((a,b)=>b[1]-a[1]).map((e)=>e[0]+" "+e[1]).join("／")
    +"＝add20 那句\"$4016 现场有差 0/56624 而 $4017 有差 56320/56624\"的机理落在 openBus 这一格"
    +"（read() 把 $4017 单列进同步条件），而 openBus 不参与手柄读回值的合成＝两件事分开记，"
    +"不许合并成一句\"同步不对称\"");
  out.push("  高 3 位取值分布 "
    +Array.from(AG.highHist.entries()).sort((a,b)=>a[0]-b[0]).map((e)=>$2(e[0])+" "+e[1]+" 笔").join("　"));
  out.push("  样本（读前现场→读回）："); for(const s of AG.samples) out.push(s);
  out.push("");}
{ const key=[1,2].map((w)=>RUNS.map((R)=>$8(R.S.sig[w])).join("/"));
  const BTN_TXT=BTNSAME?("　＝两盘输入流在这 "+N+" 帧里完全相同，读回流相同不能当两盘同形的证据")
    :"　＝输入流已分岔";
  out.push("[两盘独立性] 输入流签名 "+RUNS.map((R)=>R.tag+" "+$8(R.S.btn)).join("　")+BTN_TXT);
  out.push("  读回流签名 $4016/"+key[0]+"　$4017/"+key[1]
    +(BTNSAME?"":"；"+(RUNS[0].S.sig[1]!==RUNS[1].S.sig[1]?"$4016 读回流不同＝手柄读是本带两盘差异的通路"
      :"$4016 读回流同形（本带输入分岔没走到端口 1 的读回值上）")
    +"、"+(RUNS[0].S.sig[2]!==RUNS[1].S.sig[2]?"$4017 读回流不同":"$4017 读回流同形（端口 2 没吃到按键流）")));
  out.push("");}
const PADN=RUNS.reduce((a,R)=>a+R.AG.varHit[VARIANTS[0][0]].n,0);
out.push("[状态清单·格级汇总] 模型真正要维护的格（一条变体改不动读回值不等于它那一格不必维护，判据落在格上）：");
{ const cells=new Map();
  VSTAT.forEach((x)=>{ if(!cells.has(x.cell)) cells.set(x.cell,[]); cells.get(x.cell).push(x); });
  for(const ent of Array.from(cells.entries())){ const cell=ent[0],list=ent[1];
    const natMax=Math.max.apply(null,list.map((x)=>x.nat));
    out.push("  ▸ "+cell+"　＝ "+(list.some((x)=>x.chan==="state")&&list.some(distinguishable)
      ?(natMax?"本带要带（最大 "+natMax+"/"+PADN+" 笔）":"本带白给（本带改不动读回值，换个现场就要带）")
      :"本带由直测量判（见各盘\"读时锁存口径\"），合成带与穷举对它为空判据")
      +"　探针 "+list.length+" 条"); } }
out.push("");
out.push("[状态清单] 实现②要长的那几格，逐格的\"要不要带\"（三个取证渠道：两条自然带共 "+PADN
  +" 笔手柄读／"+SYN_READS+" 笔合成脚本／"+(SWEEPS.length?SWEEPS[0].scripts:0)+" 本×"
  +(SWEEPS.length?48:0)+" 事件穷举；只有能改出**读回值**的才算证据）");
for(const ent of Array.from(ITEMS.entries())){ const item=ent[0],list=ent[1];
  const anyNat=list.some((x)=>x.nat>0), anySyn=list.some((x)=>x.syn),
    anySweep=list.some((x)=>SWEEP_BY.get(x.name)&&SWEEP_BY.get(x.name).devDiff>0);
  out.push("  ▸ "+item+"　＝ "+(anyNat?"本带要带（改它就读回错）"
    :(anySyn||anySweep?"本带白给（本带改它读回不动，换个现场就要带）"
      :(list.every((x)=>x.chan==="compose")
        ?"合成口径类：本带只见过一个取值、合成带与穷举里没有总线锁存＝三个渠道都是空判据，由直测量说话"
        :"本带与穷举（"+(SWEEPS.length?SWEEPS[0].scripts:0)+" 本）都改不动读回值＝实现②不必区分"))));
  for(const x of list){ const sw=SWEEP_BY.get(x.name);
    out.push("      "+x.name+"　本带差 "+x.nat+"/"+PADN
      +(x.chan==="compose"
        ?"　合成带 不适用　穷举 不适用（这两条改的是合成那一步，脚本里没有总线锁存）"
          +"　直测量 "+(x.name.indexOf("常数")>=0?"高 3 位取值 "+Array.from(new Set(RUNS.map((R)=>Array.from(R.AG.highHist.keys()).map((k)=>$2(k)).join("/")))).join(" | ")
            :"窗内 dataBus 变动 "+RUNS.map((R)=>R.AG.dbDrift[1]+R.AG.dbDrift[2]).join("+")+" 笔")
        :"　合成带 "+(x.syn?"分得出":(x.synState?"同分（只在计数留痕）":"同分"))
          +"　穷举 "+(sw?(sw.devDiff?sw.devDiff+"/"+sw.scripts+" 本分得出":"零分歧"):"未做（前两条带已分得出）"))); } }
out.push("");
out.push("[缺样本清单]（共 "+missing.length+" 条：这些通道/分支/取值本带没走到，关于它们的任何\"已证\"都不成立）");
if(!missing.length) out.push("  （无）");
for(const s of missing) out.push("  · "+s);
out.push("");
out.push("[断言]");
for(const a of A) out.push("  "+(a.ok?"PASS":"FAIL")+"  "+a.msg);
out.push("");
out.push(bad.length?("本件 FAIL："+bad.length+" 条断言红")
  :"本件 PASS：模型自己演化五个状态＋两个按键数组，在两盘带上把 "+RUNS.reduce((a,R)=>a+R.AG.perPort[1].n+R.AG.perPort[2].n,0)
    +" 笔手柄读回值逐笔预测命中，且状态在决策前/读后/写后三个点与机器零分岔；同一条事件脚本喂参照机与模型逐笔同分；"
    +"本带白给与不可证伪的条目已逐条落到缺样本清单，不写进状态清单。");
process.stderr.write("[耗时] 自然带 "+RUNS.map((r)=>r.tag+" "+r.secs+"s").join(" / ")
  +"　合成带＝一次脚本×"+(1+VARIANTS.length)+" 个模型＋400 本穷举×"+UNDET_NAMES.length+" 条（只走模型，不开机）\n");
const TXT=out.join("\n")+"\n";
const BADFMT=TXT.match(/\$\$|undefined|NaN|\[object/g);
if(BADFMT){ process.stdout.write(TXT+"格式自检 FAIL：读数里出现 "+BADFMT.slice(0,6).join(",")+"\n"); process.exit(2); }
process.stdout.write(TXT);
process.exit(bad.length?1:0);
