"use strict";
// 交叉引用扫描：在 PRG 平面镜像里找指向指定逻辑址的 JSR($20)/JMP($4C) 站点，
// 以及（可选 --pairs）跳表字节对。gen 注释里的 "JSR $xxxx" 文本会假阳性，
// 只有按字节扫才是权威调用者名单（先例：$A22D 假阳性勘正）。
// 用法: node tools/xrefs.js <logHexAddr> [more...] [--pairs]
const {buildRom}=require("./rom_image.js");
const args=process.argv.slice(2);
const pairs=args.includes("--pairs");
const targets=args.filter(a=>!a.startsWith("--")).map(a=>parseInt(a,16)).filter(v=>!isNaN(v));
if(!targets.length) throw new Error("用法: xrefs.js <logHexAddr> [...] [--pairs]");
const img=buildRom(); const off=16+((img[6]&4)?16:0); const prgLen=img[4]*16384;
const P=img.subarray(off,off+prgLen);
const logOf=ph=>ph>=0x1C000?ph-0x10000:0x8000+(ph%0x4000);
const bankOf=ph=>ph>>14;
for(const t of targets){
  const lo=t&0xFF,hi=t>>8; const hits=[];
  for(let p=0;p+2<prgLen;p++){
    if(P[p+1]===lo&&P[p+2]===hi){
      if(P[p]===0x20) hits.push("JSR  phys$"+p.toString(16)+" log$"+logOf(p).toString(16));
      else if(P[p]===0x4C) hits.push("JMP  phys$"+p.toString(16)+" log$"+logOf(p).toString(16));
      else if(pairs) hits.push("pair phys$"+p.toString(16)+" log$"+logOf(p).toString(16)+" byte="+P[p].toString(16));
    }
  }
  console.log("== target $"+t.toString(16).toUpperCase()+" (phys$"+(t>=0xC000?t-0x10000:0x8000+((t-0x8000)%0x4000)).toString(16)+")");
  if(!hits.length) console.log("   (无 JSR/JMP 静态调用点)");
  for(const h of hits) console.log("   "+h);
}
