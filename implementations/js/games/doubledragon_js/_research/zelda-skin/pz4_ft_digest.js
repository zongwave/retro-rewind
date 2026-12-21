// ft.js rom=orig|der comp=0|1 pmfix=0|1 stn=2|3|0 [maxf] [out]
const fs=require("fs"),crypto=require("crypto");const path=require("path"); // 修复：原件用 path.join 未 require（/tmp 期靠 -e 预载侥幸跑过）＝工具缺陷登记 notes §7
const G="/tmp/pz4/main/implementations/js/games/doubledragon_js";
const WD="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/_research/zelda-skin";
const { Machine } = require(G+"/workshop/boards/dd2/machine.js");
const a=(k,d)=>{const s=process.argv.find(x=>x.startsWith(k+"="));return s?s.slice(k.length+1):d;};
const ROM= a("rom","der")==="orig" ? require(G+"/workshop/tools/rom_image.js").readRom([])
  : fs.readFileSync(WD+"/out/dd2_link_ext.nes");
const doc=JSON.parse(fs.readFileSync(path.join(G,"workshop","tapes",a("tape","tape_play_l4.json")),"utf8"));
const pokes=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes]));
const comp=a("comp","1")==="1", pmfix=a("pmfix","0")==="1", stn=+a("stn","3");
const MAXF=+a("maxf","15193"), OUTP=a("out",["/tmp/pz4/ft_",a("rom","der"),comp,pmfix,stn].join("_")+".txt");
const CHR_IMM=[{off:0x1904c},{off:0x1909a}], CMP_IMM={off:0x1FF1C};
const m=new Machine(ROM);
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const rep=(lit)=>new RegExp("fetchConst\\(0x"+lit+"\\)","gi");
if(comp){ const cc=m.bus.codeConst,M=m.cpu.compiled;
  const immList = stn>=2 ? CHR_IMM : [];
  if(stn>=3) immList.push(CMP_IMM);
  for(const st of immList){ const phys=st.off-16, key=phys-1, f=M[key];
    if(!f) throw new Error("no compiled entry for imm station phys 0x"+phys.toString(16));
    const src=Function.prototype.toString.call(f);
    const lit = st===CMP_IMM ? "40" : "40";
    const n=(src.match(rep(lit))||[]).length; if(n!==1) throw new Error("station 0x"+st.off.toString(16)+" literal count "+n);
    M[key]=eval("("+src.replace(rep(lit),"fetchConst(0x80)")+")");
    if(cc[phys]===0x40) cc[phys]=0x80; }
  for(const off of (stn>=1?[0x19af5,0x19c67,0x19e40]:[])){ const phys=off-16; if(cc[phys]===0x42) cc[phys]=0x82; } }
if(pmfix){ const mmc3=m.mmc3,n8=m.romInfo.prg8k.length;
  m.cpu.physOf=(x)=> x<0x8000 ? -1 : (mmc3.prg[(x-0x8000)>>13]%n8)*0x2000+(x&0x1FFF); }
const w=m.bus.write.bind(m.bus); m.W="";
m.bus.write=(x,v)=>{ if(x>=0x8000&&x<=0x8001||x>=0xa000&&x<=0xa001||x>=0xc000&&x<=0xc002||x===0x0498||x===0x0499) m.W+=x.toString(16)+","+v+";"; return w(x,v); };
const out=[]; let f=0;
try{ for(;f<=MAXF;f++){ m.W=""; m.setButtons(1,doc.frames[f]|0); m.frame();
  if(pokes.has(f)) for(const [x,v] of pokes.get(f)) m.bus.mem[x]=v;
  out.push(f+" "+crypto.createHash("sha1").update(m.W).digest("hex").slice(0,10)+" "+m.bus.mem[0x498]+","+m.bus.mem[0x499]); }
} catch(e){ out.push(f+" CRASH "+e.message.slice(0,60)); }
fs.writeFileSync(OUTP,out.join("\n"));
console.log(OUTP+" frames="+out.length+" last="+out[out.length-1]);
