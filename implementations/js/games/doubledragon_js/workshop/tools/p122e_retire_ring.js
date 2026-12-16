"use strict";
/* P5b122e：细判派发前后的逐条退休环——both 类 vs orph 类的现场对照。零规则：只读数。 */
/* 口径注记（收口时补，不改测量逻辑）：嵌套计数（head×boot 序号）正是本探针的设计观测点，
 *   逐 boot 分段计数 CNT 里的 fine_dispatch 是叠层后的派发数、fine_retire 才是真值。
 *   机理与结案：evidence/p5b122_eq5_window_ledger.md §1d。 */
const path=require("path"),fs=require("fs");
const WS="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const h4=v=>"0000".slice(String(v).length)+v.toString(16),h5=v=>"00000".slice(v.toString(16).length)+v.toString(16);
const tape=process.argv[2],F0=+process.argv[3],N=+process.argv[4],NDUMP=+(process.argv[5]||6);
const doc=JSON.parse(fs.readFileSync(path.join(WS,tape)));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
let m=null,cpu=null,boots=0,PCPOST=null,PCPOSTPH=-1,RING=[],CALLS=0,EVENTS=[];let CNT={};const B=(k)=>{const kk=boots+"|"+k;CNT[kk]=(CNT[kk]||0)+1};
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  cpu=m.cpu; boots++; PCPOST=null; PCPOSTPH=-1; RING=[]; hookAll(); }
function hookAll(){
  const prevOnEnd=cpu.onEnd;
  cpu.onEnd=function(){ const p=cpu.pc,retired=PCPOST,rph=PCPOSTPH;
    if(retired===0x8318&&rph===0x10318)B("head_retire"); else if(retired===0x8332&&rph===0x10332)B("fine_retire");
    RING.push(h5(rph)+">"+h4(retired===null?-1:retired)+"->"+h4(p)); if(RING.length>600)RING.shift();
    PCPOST=p; PCPOSTPH=cpu.physOf(p); if(prevOnEnd)prevOnEnd(); };
  const oh=cpu.compiled[0x10318];EVENTS.push({inspect:boots,head_pre:oh?oh.toString().slice(0,70):"none",head_dep:oh?(oh.toString().match(/head_dispatch/g)||[]).length:0,fine_dep:"see_next"});const wh=(cc)=>{B("head_dispatch");return oh(cc)};cpu.compiled[0x10318]=wh;
  const orig=cpu.compiled[0x10332];EVENTS.push({inspect_fine:boots,fine_pre:orig?orig.toString().slice(0,70):"none",fine_dep:orig?(orig.toString().match(/fine_dispatch/g)||[]).length:0});
  cpu.compiled[0x10332]=(c)=>{ CALLS++;B("fine_dispatch"); const pre=c.cmpEdges; const ringAtCall=RING.slice(-14);
    orig(c); const ed=c.cmpEdges-pre;
    if(CURF>=F0&&EVENTS.length<NDUMP) EVENTS.push({boot:boots,f:CURF,x:("0"+(c.x&0xff).toString(16)).slice(-2),edges:ed,ring_at_call:ringAtCall,ring_post:RING.slice(-18)}); }; }
let CURF=0; boot();
for(let f=0;f<F0+N;f++){ if(RESETS.has(f)) boot();
  CURF=f; m.setButtons(1,FR[f]|0); m.frame();
  const pk=POKES.has(f)?POKES.get(f):null; if(pk) for(const [a,v] of pk) m.bus.mem[a]=v; }
console.log(JSON.stringify({tape,from:F0,frames:N,boots,calls:CALLS,cnt:CNT,events:EVENTS},null,1));
