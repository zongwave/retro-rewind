// menu probe: inject scripted buttons on menu, capture cursor cells + game-start identity
// usage: node pz5_menu.js tag=X script="f:btn:len;f:btn:len" [maxf=3300]
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const G=(()=>{const s=process.argv.find(x=>x.startsWith("root="));return s?s.slice(5):require("path").join(__dirname,"../..");})();
const a=(k,d)=>{const s=process.argv.find(x=>x.startsWith(k+"="));return s?s.slice(k.length+1):d;};
const TAG=a("tag","x"), MAXF=+a("maxf","3300");
const SCRIPT=a("script","").split(";").filter(x=>x).map(s=>{const[p,b,l]=s.split(":").map(Number);return{f:p,b,v:b,l};});
const m=new (require(G+"/workshop/boards/dd2/machine.js").Machine)(require(G+"/workshop/tools/rom_image.js").readRom([]));
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const doc=JSON.parse(fs.readFileSync(path.join(G,"workshop/tapes","tape_play_l4.json"),"utf8"));
// zero original pulses after the one that enters the menu (f205) — keep only 205 run
doc.frames.forEach((v,f)=>{ if(v && f>210) doc.frames[f]=0; });
for(const s of SCRIPT){ for(let f=s.f;f<s.f+s.l;f++) doc.frames[f]=s.b; }
const out=[]; const log=(...x)=>out.push(x.join(" "));
const CUR=[0x434]; // watchlist, will extend from diff
let prevMem=null, prevNt=null, startF=-1;
const memsnap=()=>{const b=Buffer.alloc(0x500);for(let i=0;i<0x100;i++)b[i]=m.bus.mem[i];for(let i=0;i<0x400;i++)b[0x100+i]=m.bus.mem[0x400+i];return b;};
for(let f=0;f<=MAXF;f++){
  m.setButtons(1,doc.frames[f]|0); m.frame();
  const v=m.ppu.vramMem;
  const nt=Buffer.from(v.subarray(0x2000,0x23C0));
  if(f>=330){ // menu active zone
    if(prevNt){ const d=[]; for(let k=0;k<nt.length;k++) if(nt[k]!==prevNt[k]) d.push(`r${(k/32)|0}c${k%32}:${prevNt[k].toString(16)}→${nt[k].toString(16)}`);
      if(d.length&&d.length<8) log(`f${f} NT ${d.join(" ")}`); }
  }
  prevNt=nt;
  const mem=memsnap();
  if(prevMem){ const d=[]; for(let k=0;k<0x500;k++) if(mem[k]!==prevMem[k]){const ad=k<0x100?k:0x400+k-0x100; if(ad===0x4a5||ad>=0x728)continue; d.push("$"+ad.toString(16)+"="+prevMem[k]+"→"+mem[k]);}
    if(f>=330&&d.length&&d.length<=10) log(`f${f} MEM btn=${m.bus.mem[0xE0]} ${d.join(" ")}`); }
  if(!startF && f>950 && m.mmc3.chr[0]===0 && m.mmc3.chr[4]===64){ startF=f;
    const oam=Buffer.from(m.bus.mem.subarray(0x200,0x300));
    log(`GAMESTART f${f} oam=${crypto.createHash("sha1").update(oam).digest("hex").slice(0,10)}`); }
  prevMem=mem;
}
fs.writeFileSync("/tmp/pz5/menu_"+TAG+".txt",out.join("\n")+"\n");
console.log(TAG,"lines",out.length,"gamestart@"+startF);
