// confirm probe: script P1(+P2), detect gameplay window, snapshot RAM/PPU there.
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const G=(()=>{const s=process.argv.find(x=>x.startsWith("root="));return s?s.slice(5):require("path").join(__dirname,"../..");})();
const a=(k,d)=>{const s=process.argv.find(x=>x.startsWith(k+"="));return s?s.slice(k.length+1):d;};
const TAG=a("tag","x"), MAXF=+a("maxf","3900");
const mk=(s)=>a(s,"").split(";").filter(x=>x).map(z=>{const[p,b,l]=z.split(":").map(Number);return{f:p,b,v:b,l};});
const S1=mk("script"),S2=mk("p2");
const m=new (require(G+"/workshop/boards/dd2/machine.js").Machine)(require(G+"/workshop/tools/rom_image.js").readRom([]));
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const doc=JSON.parse(fs.readFileSync(path.join(G,"workshop/tapes","tape_play_l4.json"),"utf8"));
doc.frames.forEach((v,f)=>{ if(v && f>210) doc.frames[f]=0; });
const f1=new Array(MAXF+1).fill(0),f2=new Array(MAXF+1).fill(0);
doc.frames.forEach((v,f)=>{f1[f]=v|0;});
for(const s of S1)for(let f=s.f;f<s.f+s.l;f++)f1[f]|=s.v;
for(const s of S2)for(let f=s.f;f<s.f+s.l;f++)f2[f]|=s.v;
const out=[];const log=(...x)=>out.push(x.join(" "));
log("SCRIPT1",a("script","-"),"|P2",a("p2","-"));
const CELS=["$34","$35","$422","$432","$433","$434","$435"];
const hex=n=>n.toString(16).padStart(2,"0");
const sh=b=>crypto.createHash("sha1").update(b).digest("hex").slice(0,12);
let prevChr=null,gp=-1;
for(let f=0;f<=MAXF;f++){
  m.setButtons(1,f1[f]); m.setButtons(2,f2[f]); m.frame();
  const chr=m.mmc3.chr.join(",");
  if(prevChr&&chr!==prevChr)log(`f${f} CHR ${prevChr} -> ${chr}`);
  prevChr=chr;
  if(gp<0&&f>2000&&chr==="0,1,2,3,64,65,78,79"){gp=f;log(`GAMEPLAY f${f}`);}
  if(gp>0&&[0,60,180].includes(f-gp)){
    const c=[0x34,0x35,0x422,0x432,0x433,0x434,0x435].map(x=>m.bus.mem[x]);
    log(`f${f} CELLS `+CELS.map((k,i)=>k+"="+hex(c[i])).join(" "),
      "oam="+sh(m.bus.mem.subarray(0x200,0x300)),
      "hi="+sh(m.bus.mem.subarray(0x500,0x800)),
      "pal="+sh(m.ppu.vramMem.subarray(0x3F00,0x3F20)),
      "nt0="+sh(m.ppu.vramMem.subarray(0x2000,0x23C0)));
  }
}
fs.writeFileSync("/tmp/pz5/c_"+TAG+".txt",out.join("\n")+"\n");
// full RAM dump at end for diffing
const ram=Buffer.alloc(0x800);for(let i=0;i<0x100;i++)ram[i]=m.bus.mem[i];for(let i=0x400;i<0x800;i++)ram[i]=m.bus.mem[i];
fs.writeFileSync("/tmp/pz5/c_"+TAG+"_ram.bin",ram);
console.log(TAG,"gameplay@"+gp);
