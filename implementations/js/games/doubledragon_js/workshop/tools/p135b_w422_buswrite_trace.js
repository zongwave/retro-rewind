"use strict";
/* P5b135b：p134 的 poke 勘正重跑件（p134 旧件与旧结论一字不动，修后件另名入库）。
 * 勘正：p134 用 w.addr/w.value 读 poke，而本仓全部 tape 的 writes 是 [addr,val] 数组对
 *   ⇒ 全部 poke 静默丢失（写进 ram[0]）。advL4 复位窗三带的结论不涉 poke，不受影响；
 *   advL4 全窗那跑的「盲区实证」当时带内其实零推进（v1 无正对照）。本件＝正对照重跑。
 * P5b134：$0422 写手动态取证（总线写口径，含同值写）。零规则：只读数。
 * 问：复位窗内 $0422 被谁写、写后持何值——验证「复位后 $0422=0 ＝ boot init 站重跑」这条推断，
 *   并给 INC $0422 链（advance_findings §1 ph$194e7）出正对照。
 * 口径：m.bus.write 包一层；写事件带 f/ph/pc/pre/post/same/boot 段号；rout 由 selector_static 归属。
 * 用法: node tools/p134_w422_reset_trace.js --tape= [--from=0] [--frames=] [--mode=idle|passthrough] [--out=]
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
  if(pos.length) throw new Error("只收 --k=v 形参，收到位置参数："+pos.join(" ")); }
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const CELL=0x0422;
const TAPEP=(t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)]) if(fs.existsSync(c)) return path.resolve(c);
  throw new Error("找不到 tape："+t);})(arg("tape","tapes/tape_L06.json"));
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex");
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],RESETS=new Set(doc.resets||[]);
const POKES=new Map((doc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)
  ?[w[0]&0xffff,w[1]&0xff]:[(w.addr&0xffff),(w.value&0xff)])]));
let pokeApplied=0,pokeBad=0;
const F0=parseInt(arg("from","0"),10),N=parseInt(arg("frames","600"),10);
const MODE=arg("mode","idle");
let m=null,cpu=null,ram=null,frame=0,boots=0;
const ROWS=[],SITE={},HIST=[],CHANGES=[];let prevCell=null;
function boot(){ m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem;cpu=m.cpu;boots++;
  const owr=m.bus.write.bind(m.bus);
  m.bus.write=function(addr,value){
    if(addr===CELL){
      const ph=cpu.physOf(cpu.pc),pre=ram[CELL]&0xff,post=value&0xff;
      const key=h5(ph);
      SITE[key]=SITE[key]||{ph:key,n:0,same:0,from:new Set(),to:new Set(),rout:SS.routineAt(ph)?SS.routineAt(ph).name:"(未在册)"};
      const s=SITE[key];s.n++;if(pre===post)s.same++;s.from.add(h2(pre));s.to.add(h2(post));
      ROWS.push({f:frame,boot:boots,ph:key,pc:h4(cpu.pc),pre:h2(pre),post:h2(post),same:pre===post,
        a:h2(cpu.a),x:h2(cpu.x),y:h2(cpu.y)});
    }
    return owr(addr,value);};
}
boot();
for(let f=0;f<F0+N;f++){ frame=f;
  if(RESETS.has(f)){ boot(); HIST.push({reset:f,boot:boots}); }
  if(POKES.has(f)) for(const [a,v] of POKES.get(f)){ ram[a]=v; if(ram[a]===v) pokeApplied++; else pokeBad++; }
  m.setButtons(1,(f>=F0&&MODE==="idle")?0:(FR[f]|0));
  m.frame();
  if(f>=F0){ const cv=ram[CELL]&0xff;
    if(prevCell!==null&&prevCell!==cv&&CHANGES.length<400) CHANGES.push({f,pre:prevCell,post:cv});
    prevCell=cv; } }
const pokesIn=[];for(const [f,ws] of POKES) if(f>=F0&&f<F0+N) pokesIn.push({f,writes:ws});
const OUT={schema:"dd2-p5b135b-w422-reset-trace/v2",pokeInWindow:pokesIn.length,pokeApplied,pokeBad,changes:CHANGES,tape:path.basename(TAPEP),tape_abs:path.relative(WS,TAPEP),
  srcSha,from:F0,frames:N,mode:MODE,boots,resets:[...RESETS].filter(r=>F0<=r&&r<F0+N),hist:HIST,
  siteCensus:Object.values(SITE).map(s=>({...s,from:[...s.from].sort(),to:[...s.to].sort()})),
  rows:ROWS.slice(0,400),rowsTotal:ROWS.length};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tape:OUT.tape,from:F0,frames:N,mode:MODE,boots,resetsIn:OUT.resets,
  pokeInWindow:OUT.pokeInWindow,pokeApplied,pokeBad,nChanges:CHANGES.length,
  changesHead:CHANGES.slice(0,6),changesTail:CHANGES.slice(-3),
  rowsTotal:ROWS.length,sites:Object.values(SITE).map(s=>s.ph+"×"+s.n+(s.same?"/同值"+s.same:"")+":"+s.rout
    +" from="+[...s.from].join(",")+"→to="+[...s.to].join(","))},null,1));
