// menu probe v3: CELLS + CHR window transitions every frame; scripted keys logged.
const fs=require("fs"),path=require("path");
const G=(()=>{const s=process.argv.find(x=>x.startsWith("root="));return s?s.slice(5):require("path").join(__dirname,"../..");})();
const a=(k,d)=>{const s=process.argv.find(x=>x.startsWith(k+"="));return s?s.slice(k.length+1):d;};
const TAG=a("tag","x"), MAXF=+a("maxf","2600");
const SCRIPT=a("script","").split(";").filter(x=>x).map(s=>{const[p,b,l]=s.split(":").map(Number);return{f:p,b,v:b,l};});
const m=new (require(G+"/workshop/boards/dd2/machine.js").Machine)(require(G+"/workshop/tools/rom_image.js").readRom([]));
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const doc=JSON.parse(fs.readFileSync(path.join(G,"workshop/tapes","tape_play_l4.json"),"utf8"));
doc.frames.forEach((v,f)=>{ if(v && f>210) doc.frames[f]=0; });
for(const s of SCRIPT){ for(let f=s.f;f<s.f+s.l;f++) doc.frames[f]=s.b; }
const out=[]; const log=(...x)=>out.push(x.join(" "));
log("SCRIPT",a("script","-"));
const CELS=["$34","$35","$422","$432","$433","$434","$435"];
const get=()=>[m.bus.mem[0x34],m.bus.mem[0x35],m.bus.mem[0x422],m.bus.mem[0x432],m.bus.mem[0x433],m.bus.mem[0x434],m.bus.mem[0x435]];
let prev=null, prevChr=null, prevCur=null;
const ROWS=[8,10,12,18,20,22];
const hex=n=>n.toString(16).padStart(2,"0");
for(let f=0;f<=MAXF;f++){
  m.setButtons(1,doc.frames[f]|0); m.frame();
  const c=get();
  if(prev&&c.some((x,i)=>x!==prev[i])) log(`f${f} CELLS `+CELS.map((k,i)=>k+"="+hex(c[i])).join(" "));
  prev=c;
  const chr=m.mmc3.chr.join(",");
  if(prevChr&&chr!==prevChr) log(`f${f} CHR ${prevChr} -> ${chr}`);
  prevChr=chr;
  const v=m.ppu.vramMem;
  const cur=ROWS.filter(r=>v[0x2000+r*32+9]===0xff).join(",");
  if(cur!==prevCur){ if(prevCur!==null&&cur&&cur!==prevCur) log(`f${f} CURSOR [${prevCur}]->[${cur}]`); prevCur=cur; }
}
fs.writeFileSync("/tmp/pz5/m3_"+TAG+".txt",out.join("\n")+"\n");
console.log(TAG,"done");
