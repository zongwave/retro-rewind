"use strict";
const fs=require('fs');
function clearCols(out){for(let r=0x20;r<0x40;r++){for(let c=0x28;c<0x50;c++)out[r*256+c]=0;for(let c=0xA8;c<0xD0;c++)out[r*256+c]=0;}}
function bgOf(f){const b=Uint8Array.from(f);clearCols(b);return b;}
const bgI=bgOf(fs.readFileSync('/tmp/hr.hires_f1.bin'));    // idle run
const bgD=bgOf(fs.readFileSync('/tmp/dv.hires_f0.bin'));    // D run (同法提取)
let n=0,ex=[];
for(let i=0;i<8192;i++){if(bgI[i]!==bgD[i]){n++;if(ex.length<12)ex.push([i.toString(16),bgI[i].toString(16),bgD[i].toString(16)]);}}
console.log("跨 run 背景差异: "+n+"/8192");
console.log(JSON.stringify(ex));
// 定位差异都在哪些 y（rendem 换算）
function yOf(off){for(let y=0;y<192;y++){const loop=0x2000+(y&7)*0x400+(((y>>3)&7)<<7)+((y>>6)*0x28)+(off&0xff); if(loop===off+0x2000){}}
}
const ys=new Set();
for(let i=0;i<8192;i++) if(bgI[i]!==bgD[i]) for(let y=0;y<192;y++){const a=0x2000+(y&7)*0x400+(((y>>3)&7)<<7)+((y>>6)*0x28); const col=i%0x100; // 近似：列=off&0x1F 区不便，按地址所在的 row-block 推断
}
