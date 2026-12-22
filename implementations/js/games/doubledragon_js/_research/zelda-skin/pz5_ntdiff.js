// capture nt0 at several frames in one run, diff pairwise
// usage: node pz5_ntdiff.js <tape> <fA1,fA2,fB1,fB2> [zerop1 ranges]
const fs=require("fs"),path=require("path");
const G=(()=>{const s=process.argv.find(x=>x.startsWith("root="));return s?s.slice(5):require("path").join(__dirname,"../..");})();
const TAPE=process.argv[2]; const FR=process.argv[3].split(",").map(Number);
const ZR=(process.argv.find(x=>x.startsWith("zerop1="))||"zerop1=").slice(7).split(",").filter(x=>x).map(x=>x.split("-").map(Number));
const m=new (require(G+"/workshop/boards/dd2/machine.js").Machine)(require(G+"/workshop/tools/rom_image.js").readRom([]));
m.enableCompiled(G+"/gen/dd2.prg.gen.js",{codeConst:G+"/gen/dd2.codeconst.gen.js",ranges:G+"/gen/dd2.code.ranges.json",erase:true,idiom:require(G+"/idiom/index.js")});
const doc=JSON.parse(fs.readFileSync(path.join(G,"workshop/tapes",TAPE),"utf8"));
const snaps={};
for(let f=0;f<=Math.max(...FR);f++){
  for(const z of ZR){if(f>=z[0]&&f<=(z[1]||z[0])){doc.frames[f]=0;break;}}
  m.setButtons(1,doc.frames[f]|0); if(doc.frames2) m.setButtons(2,doc.frames2[f]|0); m.frame();
  if(FR.includes(f)){ const v=m.ppu.vramMem; snaps[f]={nt:Buffer.from(v.subarray(0x2000,0x2400)),attr:Buffer.from(v.subarray(0x23C0,0x2400)),pal:Buffer.from(v.subarray(0x3f00,0x3f20))}; }
}
const keys=Object.keys(snaps).map(Number);
for(let i=0;i<keys.length;i++){ console.log("snap",keys[i],"nt0hash",require("crypto").createHash("sha1").update(snaps[keys[i]].nt).digest("hex").slice(0,10)); }
for(let i=0;i<keys.length;i++)for(let j=i+1;j<keys.length;j++){
  const a=snaps[keys[i]],b=snaps[keys[j]],d=[];
  for(let k=0;k<0x3C0;k++) if(a.nt[k]!==b.nt[k]) d.push(`r${(k/32)|0}c${k%32}:${a.nt[k].toString(16)}→${b.nt[k].toString(16)}`);
  console.log(`diff ${keys[i]} vs ${keys[j]} (${d.length}):`, d.slice(0,24).join(" "));
}
