"use strict";
// 19adb 记录窗 [19adb,19aee) 六路门：成员/覆盖态/取指 hist/硬入口/分支幻影站/镜像
const fs=require("fs");
const L=require("/tmp/v60/b164work/lib_b159.js");
const {prg,hist,histSum,histMax,bmp,bmpWho,blockStarts,blockEnd,B}=L;
const LO=0x19adb,HI=0x19aee;
// 1) 覆盖态：窗内已有账/已证 span？
let cov=[];for(let a=LO;a<HI;a++)if(bmpWho[a])cov.push(a.toString(16)+":"+String(bmpWho[a]).slice(0,25));
console.log("1) 窗内已覆盖字节:",cov.length===0?"0(零撞 PASS)":cov.slice(0,10));
// 2) 成员：窗内块起点
const mem=blockStarts.filter(a=>a>=LO&&a<HI);
console.log("2) 窗内块起点:",mem.map(a=>a.toString(16)).join(","),"count=",mem.length);
// 3) 取指 hist（lib 口径 67-bin；95-bin 终版另跑 ledger_hist_scan）
console.log("3) 窗体 fetch-hist 和=",Math.round(histSum(LO,HI)),"max=",Math.round(histMax(LO,HI)));
// 4) 硬入口：同 bank(b12 phys 0x18000-0x19fff) JSR/JMP abs 目标∈窗
let hard=[];for(let a=0x18000;a<0x1a000;a++){ if(bmp[a])continue;
  // 跳过已证区指令流扫描不可靠——用译码表 B
  const ops=B[a];if(!ops)continue;
  const s=prg[a];
  if(s===0x20||s===0x4c||s===0x6c){const t=prg[a+1]|(prg[a+2]<<8);if(t>=0x9adb&&t<0x9aee)hard.push(a.toString(16)+":"+(s===0x20?"JSR":s===0x4c?"JMP":"JMPI"));}
}
console.log("4) 同 bank 硬入口:",hard.length===0?0:hard);
// 5) 全 PRG 硬入口（跨 bank 槽别名 $9ADB）
let hard2=[];for(let a=0;a<prg.length-2;a++){const s=prg[a];if((s===0x20||s===0x4c||s===0x6c)&&(prg[a+1]|(prg[a+2]<<8))>=0x9adb&&(prg[a+1]|(prg[a+2]<<8))<0x9aee)hard2.push((a>>13).toString(16)+"bank@"+(a&0x1fff).toString(16)+":"+(s===0x20?"JSR":s===0x4c?"JMP":"JMPI"));}
console.log("5) 全PRG JSR/JMP/JMPI abs→$9ADB..$9AED:",hard2);
