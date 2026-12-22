// P-Z5 probe (c): 解释档（不 enableCompiled）下菜单字符串突变必须可见＝门有牙的证据。
// 读数（gen=origin/main 7a6a570，tape_play_l4 keys>210 清零，f<=900，nt0=$2000..$23C0 逐帧 sha1）：
//   mut copy0 ph$1f73b(attract 组) 'P'->'Q' : diffFrames=0        （本窗内无读者＝负面证据）
//   mut copy1 ph$1f798(menu 组)    'P'->'Q' : diffFrames=578 first=f323  （红＝有牙）
// 对照：编译档两拷贝突变均 0 差——字符串字节被 gen codeconst 冻结常数表吞并（cc[0x1f79a]=80dec），
//   编译读者被常数折叠 ⇒ 不可见是机理不是量具缺陷。详见 notes-pZ5.md 坑账。
// usage: node pz5_interp_probe.js [copy=1] [root=<dd2 dir>]
"use strict";
const fs=require("fs"),crypto=require("crypto");
const a=(k,d)=>{const s=process.argv.find(x=>x.startsWith(k+"="));return s?s.slice(k.length+1):d;};
const ROOT=a("root","/tmp/pz5/main/implementations/js/games/doubledragon_js");
const RI=require(ROOT+"/workshop/tools/rom_image.js");
const sha1=b=>crypto.createHash("sha1").update(b).digest("hex").slice(0,12);
function run(buf){
  const m=new (require(ROOT+"/workshop/boards/dd2/machine.js").Machine)(buf); // NO enableCompiled
  const doc=JSON.parse(fs.readFileSync(ROOT+"/workshop/tapes/tape_play_l4.json","utf8"));
  const keys=doc.frames.map((v,f)=>(v&&f<=210)?(v|0):0);
  const dig=[];
  for(let f=0;f<=900;f++){ m.setButtons(1,keys[f]|0); m.frame();
    dig.push(sha1(m.ppu.vramMem.subarray(0x2000,0x23C0))); }
  return dig;
}
const base=RI.buildRom();
const idxs=[];const pat=Buffer.from("1P PLAY");
for(let i=16+0x1f700;i<16+0x1f800;i++) if(base.subarray(i,i+7).equals(pat))idxs.push(i);
const mut=Buffer.from(base); mut[idxs[+a("copy","1")]+1]^=0x01; // 'P'^1='Q'
const A=run(base), B=run(mut);
let n=0,first=-1;
for(let i=0;i<A.length;i++) if(A[i]!==B[i]){n++; if(first<0)first=i;}
console.log("interp copy"+a("copy","1")+": copies="+idxs.length+" diffFrames(nt0)="+n+" first=f"+first);
