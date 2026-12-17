"use strict";
/* P5b135：$0422 站点钩口径（补 P5b134 盲区：idiom 壳直写 bus.mem 不经 bus.write）。
 * 静态：全 PRG 扫 abs 寻址且 abs===$0422 的写族指令（sta/stx/sty/inc/dec，含同值 RMW）——站表打印。
 * 动态：对每个已编译站包 cpu.compiled[ph]（钩＝入口读 pre→orig→读 post），CLEANF 护栏（p126b 同形）
 *   ⇒ 复位再 boot 重挂只包 CLEANF 原件，不叠。帧末采 $0422 值⇒轨迹。零规则：只读数。
 * 用法: node tools/p135_inc422_sithook.js --tape= [--from=0] [--frames=] [--mode=idle|passthrough] [--out=]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
{ const pos=process.argv.slice(2).filter(a=>!a.startsWith("--"));
  if(pos.length) throw new Error("只收 --k=v 形参："+pos.join(" ")); }
const CELL=0x0422,WRM=new Set(["sta","stx","sty","inc","dec"]);
/* 静态站表 */
const ST=[];
for(let ph=0;ph<SS.P.length;ph++){
  const d=SS.dec(ph); if(!d||!WRM.has(d.mn)||d.md!=="a"||d.abs!==CELL) continue;
  ST.push({ph,text:d.text,rout:(SS.routineAt(ph)||{}).name||"(未在册)"});
}
const TAPEP=(t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)]) if(fs.existsSync(c)) return path.resolve(c);
  throw new Error("找不到 tape："+t);})(arg("tape","tapes/tape_advL4.json"));
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex");
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],RESETS=new Set(doc.resets||[]);
/* pokes[].writes 兼容两形态：[addr,val] 数组对（本仓全部 tape 实测形）或 {addr,value}。
 * 上一版只读 w.addr/w.value ⇒ 数组对静默变 ram[undefined&0xffff]=NaN ⇒ 全部配方 poke 丢失。 */
const POKES=new Map((doc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)
  ?[w[0]&0xffff,w[1]&0xff]:[(w.addr&0xffff),(w.value&0xff)])]));
let pokeApplied=0,pokeBad=0;
const F0=parseInt(arg("from","0"),10),N=parseInt(arg("frames","600"),10),MODE=arg("mode","idle");
let m=null,cpu=null,ram=null,CUR=0,boots=0;
const EV=[],HITS={},CHG={},CLEANF=new Map(),MYW=new WeakSet();
const CHANGES=[];let prevCell=null;
function hook(ph){
  let orig=cpu.compiled[ph]; if(!orig) return false;
  if(MYW.has(orig)){ if(!CLEANF.has(ph)) throw new Error("hook: wrapper without clean memo @ph$"+ph.toString(16)); orig=CLEANF.get(ph); }
  else if(!CLEANF.has(ph)) CLEANF.set(ph,orig);
  const w=(c)=>{ if(CUR>=F0){ const pre=ram[CELL]&0xff; orig(c); const post=ram[CELL]&0xff;
      HITS[ph]=(HITS[ph]||0)+1;
      if(pre!==post){ CHG[ph]=(CHG[ph]||0)+1;
        if(EV.length<800) EV.push({f:CUR,ph:"ph$"+ph.toString(16),pre,post}); } }
    else orig(c); };
  MYW.add(w); cpu.compiled[ph]=w; return true;
}
const EXTRA=[{ph:0x194a7,text:"(shell entry) stage_advance_94a7",rout:"stage_advance_94a7",extra:true}];
const ALL=ST.concat(EXTRA);
const HOOKED=ALL.map(s=>({...s,compiled:false}));
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem;cpu=m.cpu;boots++;
  ALL.forEach((s,i)=>{ if(hook(s.ph)) HOOKED[i].compiled=true; });
}
boot();
const TRAJ=[];
for(let f=0;f<F0+N;f++){ CUR=f;
  if(RESETS.has(f)){ boot(); }
  if(POKES.has(f)) for(const [a,v] of POKES.get(f)){ ram[a]=v; if(ram[a]===v) pokeApplied++; else pokeBad++; }
  m.setButtons(1,(f>=F0&&MODE==="idle")?0:(FR[f]|0));
  m.frame();
  if(f>=F0){ const cv=ram[CELL]&0xff;
    if(prevCell!==null&&prevCell!==cv&&CHANGES.length<400) CHANGES.push({f,pre:prevCell,post:cv});
    prevCell=cv;
    if(f%50===0) TRAJ.push([f,cv]); } }
const pokesIn=[];for(const [f,ws] of POKES) if(f>=F0&&f<F0+N) pokesIn.push({f,writes:ws});
const OUT={schema:"dd2-p5b135-inc422-sithook/v2",tape:path.basename(TAPEP),srcSha,from:F0,frames:N,mode:MODE,
  bootedBoots:boots,pokeTotal:POKES.size,pokeInWindow:pokesIn.length,pokeApplied,pokeBad,
  stations:HOOKED.map(s=>({...s,ph:"ph$"+s.ph.toString(16),dispatches:HITS[s.ph]||0,changes:CHG[s.ph]||0})),
  pokesInWindow:pokesIn,changes:CHANGES,events:EV,traj50:TRAJ};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tape:OUT.tape,from:F0,frames:N,mode:MODE,boots,
  pokeInWindow:OUT.pokeInWindow,pokeApplied,pokeBad,
  stations:OUT.stations.map(s=>s.ph+" "+s.text+" ["+s.rout+"] compiled="+s.compiled+" disp="+s.dispatches+" chg="+s.changes),
  nChanges:CHANGES.length,changesHead:CHANGES.slice(0,14),changesTail:CHANGES.slice(-6),
  trajTail:TRAJ.slice(-8)},null,1));
