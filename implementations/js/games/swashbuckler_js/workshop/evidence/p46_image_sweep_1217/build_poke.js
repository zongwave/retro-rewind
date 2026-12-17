'use strict';// P46 构建判据：母盘 ROM 窗在任意 dsk 内搜索（用法: node build_poke.js <rom.bin> <dsk...>）
const f=require('fs');const rom=f.readFileSync(process.argv[2]);
const w1=rom.slice(0x1e00,0x1e10),w2=rom.slice(0x1700,0x1730);
for(const fn of process.argv.slice(3)){const b=f.readFileSync(fn);
 const i1=b.indexOf(w1),i2=b.indexOf(w2);
 let t='-',p='-';
 if(i1>=0)t=rom.slice(0x1e00,0x1e80).equals(b.slice(i1,i1+0x80))?'80B全等':'有差';
 if(i2>=0)p=rom.slice(0x1700,0x1770).equals(b.slice(i2,i2+0x70))?'112B全等(36项+哨兵)':'有差';
 console.log(fn,'姿表='+(i1>=0?'@0x'+i1.toString(16):'密文不可见'),t,'1700表='+(i2>=0?'@0x'+i2.toString(16):'密文不可见'),p);}
