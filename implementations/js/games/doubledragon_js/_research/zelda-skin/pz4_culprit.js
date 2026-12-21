const fs=require("fs");
const G="/tmp/pz4/main/implementations/js/games/doubledragon_js";
const WD="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/_research/zelda-skin";
const { Machine } = require(G+"/workshop/boards/dd2/machine.js");
const ROM=fs.readFileSync(WD+"/out/dd2_link_ext.nes");
const doc=JSON.parse(fs.readFileSync(G+"/workshop/tapes/tape_play_l4.json","utf8"));
const pokes=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes]));
const m=new Machine(ROM);
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const cc=m.bus.codeConst,M=m.cpu.compiled;
for(const st of [{off:0x1904c,imm:true},{off:0x1909a,imm:true}]){ const phys=st.off-16;
  if(cc[phys]===0x40) cc[phys]=0x80;
  const key=phys-1,f=M[key]; M[key]=eval("("+Function.prototype.toString.call(f).replace(/fetchConst\(0x40\)/gi,"fetchConst(0x80)")+")"); }
for(const off of [0x19af5,0x19c67,0x19e40]){ const phys=off-16; if(cc[phys]===0x42) cc[phys]=0x82; }
m.FR=0; m.HITS=[];
const ex=m.mmc3.exec.bind(m.mmc3);
m.mmc3.exec=(cmd,arg)=>{ const b=m.mmc3.prg.slice(); ex(cmd,arg);
  for(let i=0;i<4;i++) if(b[i]!==m.mmc3.prg[i] && m.mmc3.prg[i]>=16)
    m.HITS.push("f"+m.FR+" cmd"+cmd+" arg"+arg+" -> prg["+i+"]="+m.mmc3.prg[i]+" pc="+m.cpu.pc.toString(16)+" W8001pc="+m.lastW8001);
  };
const w=m.bus.write.bind(m.bus);
m.bus.write=(a,v)=>{ if(a===0x8001) m.lastW8001=m.cpu.pc.toString(16); return w(a,v); };
let f=0; try{ for(;f<=4792;f++){ m.FR=f; m.setButtons(1,doc.frames[f]|0); m.frame();
  if(pokes.has(f)) for(const [a,v] of pokes.get(f)) m.bus.mem[a]=v; } }
catch(e){ console.log("CRASH f"+f,e.message.slice(0,60)); }
console.log("prg-out-of-range hits:",m.HITS.length);
console.log([...new Set(m.HITS)].slice(0,25).join("\n"));
