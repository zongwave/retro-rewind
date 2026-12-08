"use strict";
const L=require("/tmp/v60/b164work/lib_b159.js");
const hits=[
 ["a82",0x13f92],["16ab",0x397],["f2b1",0x9270],["f98a",0x45],["f98a",0x84f3],
 ["f98a",0x8fa7],["f98a",0x9062],["184c0",0x184a1],["1878e",0x478a],["19adb",0x19951]];
for(const [blk,i] of hits){
  const who=(L.bmpWho[i]||"?").trim();
  let s="";for(let a=i-12;a<i+12;a++)s+=L.prg[a].toString(16).padStart(2,'0')+(a===i?"| ":a===i+1?"|":" ");
  // 邻 LE 字（±2/±4）是否也指 ROM（$8000-$FFFF）⇒ 表网格信号
  const romPtr=(a)=>{const w=L.prg[a]|(L.prg[a+1]<<8);return w>=0x8000;};
  let grid="";for(const d of [-4,-2,2,4]){const a=i+d;grid+=` ${d>=0?'+':''}${d}:${romPtr(a)?'R':'-'}${L.prg[a].toString(16)}${L.prg[a+1].toString(16)}`;}
  console.log(`${blk} hit@${i.toString(16)} who=[${who}]\n  ctx ${s}\n  nbr${grid}`);
}
