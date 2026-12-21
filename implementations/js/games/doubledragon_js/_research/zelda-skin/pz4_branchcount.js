// branchcount.js comp=0|1  → count executions of the $FF08..$FF12 block entries
const fs=require("fs");
const G="/tmp/pz4/main/implementations/js/games/doubledragon_js";
const WD="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/_research/zelda-skin";
const { Machine } = require(G+"/workshop/boards/dd2/machine.js");
const a=(k,d)=>{const s=process.argv.find(x=>x.startsWith(k+"="));return s?s.slice(k.length+1):d;};
const ROM=fs.readFileSync(WD+"/out/dd2_link_ext.nes");
const doc=JSON.parse(fs.readFileSync(G+"/workshop/tapes/tape_play_l4.json","utf8"));
const pokes=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes]));
const m=new Machine(ROM);
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const M=m.cpu.compiled, N={};
const NAMES={0x1FF08:"LDA$0498",0x1FF0B:"CMP#40",0x1FF0D:"BEQ",0x1FF0F:"BDC",0x1FF10:"LDA#80",0x1FF12:"STA$00EB"};
for(const p of Object.keys(NAMES).map(Number)){ const f=M[p]; if(typeof f!=="function"){console.log("no entry at 0x"+p.toString(16));continue;}
  N[p]=0; M[p]=eval("("+Function.prototype.toString.call(f).replace(/^function (\w+)/,"function W_$1")+")");
  const wrap=(c)=>{ N[p]++; return M[p+"#orig"](c); };
  M[p+"#orig"]=f; M[p]=wrap; }
if(a("comp","1")==="1"){ const cc=m.bus.codeConst;
  const list=[0x1904c,0x1909a].map(off=>({off,imm:1}));
  if(a("stn","3")==="3") list.push({off:0x1FF1C,imm:1});
  for(const st of list){ const phys=st.off-16,key=phys-1,f=M[key+"#orig"]||M[key];
    const src=Function.prototype.toString.call(f);
    M[key]=eval("("+src.replace(/fetchConst\(0x40\)/gi,"fetchConst(0x80)")+")");
    if(M[key+"#orig"]) M[key+"#orig"]=M[key]; }
  for(const off of [0x19af5,0x19c67,0x19e40]){ const phys=off-16; if(cc[phys]===0x42) cc[phys]=0x82; } }
let f=0,CR=""; try{ for(;f<=2900;f++){ m.setButtons(1,doc.frames[f]|0); m.frame();
  if(pokes.has(f)) for(const [x,v] of pokes.get(f)) m.bus.mem[x]=v; } }catch(e){ CR="CRASH f"+f+" "+e.message.slice(0,40); }
console.log("comp="+a("comp","1")+" stn="+a("stn","3")+" "+CR);
for(const p of Object.keys(NAMES).map(Number).sort((x,y)=>x-y)) console.log("  0x"+p.toString(16)+" "+NAMES[p]+" calls="+(N[p]===undefined?"?":N[p]));
