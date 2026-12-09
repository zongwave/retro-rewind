"use strict";
// 39-40 批方法论固化：给定 phys 区间，按"分支目标(相对+绝对) + 外部 JSR/JMP 调用点"
// 推导自然入口并平铺 tile，附双带热图热值。人工读流定名前的小区划分辅助。
// 用法: node tools/tilescan.js <physLoHex> <physHiHex> [--hist a.bin,b.bin] [--tiles]
const fs=require("fs"),path=require("path"),cp=require("child_process");
const WS=__dirname+"/..";
const {buildRom}=require("./rom_image.js");
const args=process.argv.slice(2);
const LO=parseInt(args[0],16), HI=parseInt(args[1],16);
const hi=args.indexOf("--hist"); const hists=hi>=0?args[hi+1].split(","):["/tmp/h36_fz.bin","/tmp/h36_lg.bin"];
const f64=(p)=>{const b=fs.readFileSync(p);return new Float64Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength));};
const h=f64(hists[0]); for(let k=1;k<hists.length;k++){const g=f64(hists[k]);for(let i=0;i<h.length;i++)h[i]+=g[i];}
// proven span 注册表
const MODS=require(path.join(WS,"../idiom/index.js"));
const prov=[]; for(const m of MODS) for(const rt of m.routines) for(const s of rt.spans) prov.push(s);
const isProv=(p)=>prov.some(([a,b])=>p>=a&&p<b);
const img=buildRom(); const off=16+((img[6]&4)?16:0); const prg=img.subarray(off,off+img[4]*16384);
// 反汇编线性解码（仅编译产物 L/E 址可能不够，这里按 da65 survey 复核前先解码）
const SIZE=new Array(256).fill(0);
[0x02,0x06,0x0a,0x10,0x20,0x22,0x30,0x40,0x50,0x60,0x62,0x80,0x82,0x8a,0x90,0xa0,0xc0,
 0xc2,0xe0,0xe2,0x1a,0x3a,0x18,0x38,0x58,0x78,0xb8,0xd8,0xf8,0x00,0x08,0x18,0x28,0x48,0x68,0xc8,0xe8,0x09,0x29,0x49,0x69,0x89,0xa9,0xc9,0xe9,0xea,0x9a,0x5a,0x7a,0xda,0xfa,0x4c,0x6c,0x04,0x14,0x24,0x34,0x44,0x54,0x64,0x74,0x84,0x94,0xa4,0xb4,0xc4,0xd4,0xe4,0xf4,0x05,0x25,0x45,0x65,0x85,0xa5,0xc5,0xe5,0x0c,0x2c,0x6c,0xac,0x0d,0x2d,0x4d,0x6d,0x8d,0xad,0xcd,0xed,0x0e,0x2e,0x4e,0x6e,0x8e,0xae,0xce,0xee,0x0f,0x1f,0x2f,0x3f,0x4f,0x5f,0x6f,0x7f,0x8f,0x9f,0xaf,0xbf,0xcf,0xdf,0xef,0xff,0x1d,0x3d,0x5d,0x7d,0x9d,0xbd,0xdd,0xfd,0x19,0x39,0x59,0x79,0x99,0xb9,0xd9,0xf9,0x1b,0x9b,0x1e,0x3e,0x5e,0x7e,0xde,0xfe,0x12,0x32,0x52,0x72,0x92,0xb2,0xd2,0xf2,0x01,0x11,0x21,0x31,0x41,0x51,0x61,0x71,0x81,0x91,0xa1,0xb1,0xc1,0xd1,0xe1,0xf1].forEach(op=>SIZE[op]=SIZE[op]||0);
// 简化：直接用 6502 指令长表
const L=[2,3,1,1,2,2,3,1,2,3,1,1,3,3,4,1,2,3,1,1,2,2,3,1,4,3,1,1,4,3,4,1,
3,3,1,1,3,3,3,1,2,3,1,1,3,3,4,1,3,3,1,1,2,2,3,1,4,3,1,1,4,3,4,1,
3,3,1,1,3,3,3,1,2,3,1,1,3,3,4,1,2,3,1,1,2,2,3,1,4,3,1,1,4,3,4,1,
1,3,1,1,3,3,3,1,2,3,1,1,3,3,4,1,2,3,1,1,2,2,3,1,4,3,1,1,4,3,4,1,
2,3,1,1,3,3,3,1,2,3,1,1,3,3,4,1,2,3,1,1,2,2,3,1,4,3,1,1,4,3,4,1,
2,3,1,1,3,3,3,1,2,3,1,1,3,3,4,1,2,3,1,1,2,2,3,1,4,3,1,1,4,3,4,1,
2,3,1,1,3,3,3,1,2,3,1,1,3,3,4,1,2,3,1,1,2,2,3,1,4,3,1,1,4,3,4,1,
2,3,1,1,3,3,3,1,2,3,1,1,3,3,4,1,2,3,1,1,2,2,3,1,4,3,1,1,4,3,4,1];
const targets=new Set([LO]);
for(let p=LO;p<HI;){ const op=prg[p]; const len=L[op]; if(!len) break;
  if((op&0x1f)===0x10 && op!==0x90 || (op&0x0f)===0x10 && !(op===0x00)){/*rel*/}
  const rel=(op&0x1f)===0x10; // BCC..BVC: op%32==16
  if(rel){ let d=prg[p+1]; if(d>127)d-=256; targets.add(p+2+d); }
  else if(op===0x4c||op===0x6c||op===0x20){ const t=prg[p+1]|(prg[p+2]<<8);
    // 逻辑→phys 多镜像：收集所有 phys 映射该逻辑址的候选
    for(let q=0;q<prg.length;q+=0x4000){ const base=q; if((base%0x4000)===0){} }
    const bk=(p>>14); const same=(t>=0x8000&&t<=0xbfff)?(p&~0x3fff)|(t-0x8000):-1;
    if(same>=LO&&same<HI) targets.add(same);
    for(let q=LO;q<HI;q++){/*abs later*/}
    targets.add(-1); // noop
    if(op===0x20){} // JSR 也走 rel=false 分支收集
    // 跨 bank：扫全 PRG 映射
  }
  p+=len;
}
targets.delete(-1);
// 外部调用点：全 PRG JSR/JMP 绝对址 → 每 bank 映射落区内者
for(let q=0;q+2<prg.length;q++){ if(prg[q]===0x20||prg[q]===0x4c){ const t=prg[q+1]|(prg[q+2]<<8);
  if(t>=0x8000&&t<=0xbfff){ const ph=(q&~0x3fff)|(t-0x8000); if(ph>=LO&&ph<HI&&ph!==q) targets.add(ph); } } }
// 绝对 JMP 跨页目标（目标逻辑址映射到本区所在 bank 的 phys 址）
for(let q=0;q+2<prg.length;q++){ if(prg[q]===0x4c||prg[q]===0x20){ const t=prg[q+1]|(prg[q+2]<<8);
  if(t>=0x8000&&t<=0xbfff){ for(const bankShift of [0x0,0x4000,0x8000,0xc000,0x10000,0x14000,0x18000]){
    const ph=bankShift|(t-0x8000); if(ph>=LO&&ph<HI) targets.add(ph); } } } }
const ts=[...targets].filter(p=>p>=LO&&p<HI).sort((a,b)=>a-b);
const tiles=[]; let prev=LO;
for(const t of ts){ if(t===prev) continue; if(t>prev) tiles.push([prev,t]); prev=t; }
if(prev<HI) tiles.push([prev,HI]);
let tot=0;
for(const [a,b] of tiles){ let s=0; for(let p=a;p<b;p++) s+=h[p]; tot+=s;
  const pv=isProv(a);
  console.log('phys$'+a.toString(16)+'-'+(b-1).toString(16)+' heat='+Math.round(s)+(pv?' [PROVEN@start]':'')+' ins~'+(b-a));
}
console.log('# tiles='+tiles.length+' heat='+Math.round(tot));
