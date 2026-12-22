// P-Z5 Q1 recon: scene segmentation + button-bit mapping probe
// usage: node pz5_scene.js mode=scene tape=tape_play1.json maxf=2800 out=/tmp/pz5/scene_play1.txt
//        node pz5_scene.js mode=bits
const fs=require("fs"),crypto=require("crypto"),path=require("path");
const G=(()=>{const s=process.argv.find(x=>x.startsWith("root="));return s?s.slice(5):require("path").join(__dirname,"../..");})();
const a=(k,d)=>{const s=process.argv.find(x=>x.startsWith(k+"="));return s?s.slice(k.length+1):d;};
const sha=(b)=>crypto.createHash("sha1").update(b).digest("hex").slice(0,10);
const ROM=require(G+"/workshop/tools/rom_image.js").readRom([]);
const m=new (require(G+"/workshop/boards/dd2/machine.js").Machine)(ROM);
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const MODE=a("mode","scene");
if(MODE==="bits"){
  let f=0; const log=[];
  for(;f<120;f++){ m.setButtons(1,0); m.frame(); }
  for(let i=0;i<8;i++){ m.setButtons(1,1<<i); m.frame();
    log.push(`bit${i}=0x${(1<<i).toString(16)} f${f} E0=${m.bus.mem[0xE0].toString(16)} E1=${m.bus.mem[0xE1].toString(16)} E2=${m.bus.mem[0xE2].toString(16)} r4=${m.bus.mem[0x04].toString(16)}`); }
  m.setButtons(1,0); m.frame(); log.push("clear f"+f);
  console.log(log.join("\n")); process.exit(0);
}
const doc=JSON.parse(fs.readFileSync(path.join(G,"workshop/tapes",a("tape","tape_play1.json")),"utf8"));
const pokes=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes]));
const STN=+a("stn","0");
const ZR=(a("zerop1","")).split(",").filter(x=>x).map(x=>x.split("-").map(Number));
const MAXF=+a("maxf","2800"), OUT=a("out","/tmp/pz5/scene.txt");
const out=[`# tape=${a("tape")} maxf=${MAXF} romsha16=${crypto.createHash("sha256").update(Buffer.from(ROM)).digest("hex").slice(0,16)}`];
let last="", f=0;
try{
 for(;f<STN;f++){ m.setButtons(1,doc.frames[f]|0); if(doc.frames2) m.setButtons(2,doc.frames2[f]|0); m.frame(); if(pokes.has(f)) for(const [x,v] of pokes.get(f)) m.bus.mem[x]=v; }
 f=STN;
 for(;f<=MAXF;f++){
  for(const z of ZR){if(f>=z[0]&&f<=(z[1]||z[0])){doc.frames[f]=0;break;}}
  m.setButtons(1,doc.frames[f]|0); if(doc.frames2) m.setButtons(2,doc.frames2[f]|0);
  m.frame();
  if(pokes.has(f)) for(const [x,v] of pokes.get(f)) m.bus.mem[x]=v;
  const v=m.ppu.vramMem, mem=m.bus.mem;
  const sig=[
    "chr="+m.mmc3.chr.join("."),
    "prg="+Array.from(m.mmc3.prg||[]).join("."),
    "oam="+sha(mem.subarray(0x200,0x300)),
    "nt0="+sha(v.subarray(0x2000,0x2800)),
    "nt1="+sha(v.subarray(0x2800,0x3000)),
    "pal="+Buffer.from(v.subarray(0x3f00,0x3f20)).toString("hex"),
    "p43="+mem[0x43]+" p34="+mem[0x34]
  ].join(" ");
  if(sig!==last){ out.push(f+" "+sig); last=sig; }
 }
}catch(e){ out.push(f+" CRASH "+e.message.slice(0,80)); }
fs.writeFileSync(OUT,out.join("\n")+"\n");
console.log(OUT+" transitions="+out.length+" frames_run="+(f+1));
