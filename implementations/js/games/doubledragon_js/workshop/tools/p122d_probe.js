"use strict";
/* P5b122d 探针：细判格 633 次挂钩 vs 428 次退休——挂钩调用后指令到底有没有退休？
/* 口径注记（收口时补，不改测量逻辑）：本探针按原样逐 boot 重挂 cpu.compiled 钩，
 *   而该表是跨 Machine 共享的 require 缓存、codeConst 普通格不随 boot 重建
 *   ⇒ 多 boot 带上 fine 侧计数按 boot 序号 k 嵌套计 k 次（l12：633＝266+2×119+3×43）；
 *   head 侧在 idiom 壳格上、每 boot 重建 ⇒ 单层无叠。机理结案见
 *   evidence/p5b122_eq5_window_ledger.md §1d。单 boot 带读数不受影响。
 * 判据：cpu.cmpEdges（edge() 调用计数）在 orig(c) 前后是否增长；orig 后 pc 是否 $8335。
 * 零规则：只读数。 */
const path=require("path");
const WS="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop";
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const tape=process.argv[2]||"tapes/tape_play_l12.json";
const F0=parseInt(process.argv[3]||"0",10),N=parseInt(process.argv[4]||"2500",10);
const fs=require("fs");
const TAPEP=fs.existsSync(tape)?tape:path.join(WS,tape);
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],RESETS=new Set(doc.resets||[]);const POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes]));
const T={};const bump=(k)=>T[k]=(T[k]||0)+1;
let m=null,cpu=null,boots=0;
const WR=[];
function clobber(){ let n=0; for(const w of WR) if(cpu.compiled[w.ph]!==w.fn){n++;} return n; }
function hook(ph,key){ const orig=cpu.compiled[ph];
  const w2=(c)=>{ bump(key+"_calls"); const pre=c.cmpEdges; orig(c);
    if(c.cmpEdges>pre) bump(key+"_executed"); else bump(key+"_noretire");
    if(key==="fine"&&c.cmpEdges<=pre&&T.fine_samples==null){} };
  cpu.compiled[ph]=w2; WR.push({ph,fn:w2}); }
let tickF=0, lastFineEdgesPre=0;
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  cpu=m.cpu; boots++; hook(0x10318,"head"); hook(0x10332,"fine"); bump("boots"); }
boot();
let CL=0;
for(let f=0;f<F0+N;f++){ if(RESETS.has(f)){ boot(); WR.length=0; }
  m.setButtons(1,FR[f]|0); m.frame();
  CL+=clobber();
  const pk=POKES.has(f)?POKES.get(f):null; if(pk) for(const [a,v] of pk) m.bus.mem[a]=v; }
console.log(JSON.stringify({tape:path.basename(TAPEP),from:F0,frames:N,clobber_frames_total:CL,totals:T},null,1));
