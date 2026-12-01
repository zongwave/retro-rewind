"use strict";
/* Generate input tapes for machine_xcheck --tape.
 * Bit layout: 0=A 1=B 2=Select 3=Start 4=Up 5=Down 6=Left 7=Right */
const fs=require("fs");
const N=3600;
const A=1,B=2,SEL=4,STA=8,UP=16,DN=32,LF=64,RT=128;
function dense(){return new Array(N).fill(0);}
// --- scripted: title -> menus -> walk right, punch, kick, jump
const t=dense();
function hold(f0,n,bits){for(let i=0;i<n&&f0+i<N;i++)t[f0+i]|=bits;}
hold(1300,4,STA); hold(1312,4,STA); hold(1324,4,STA);   // title -> scenario -> start
hold(1336,4,STA); hold(1348,4,STA);                      // any extra confirm screens
for(let f=1400;f<3500;f+=12){ hold(f,8,RT); }            // walk right
for(let f=1406;f<3500;f+=37){ hold(f,4,A); }             // punch
for(let f=1421;f<3500;f+=53){ hold(f,4,B); }             // kick
for(let f=1500;f<3500;f+=101){ hold(f,5,B); }            // jump
for(let f=1450;f<3500;f+=71){ hold(f,6,UP); }            // block/high
for(let f=1600;f<3500;f+=173){ hold(f,8,LF); }           // walk back
fs.writeFileSync("tapes/tape_script.json",JSON.stringify({frames:t}));
// --- fuzz: seeded PRNG, new button byte every ~8 frames
function mulberry32(a){return function(){a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
const rnd=mulberry32(0xC0FFEE);
const u=dense();let cur=0;
for(let f=0;f<N;f++){ if(f%8===0){const r=rnd();cur=r<0.35?0:1+Math.floor(rnd()*255);} u[f]=cur; }
fs.writeFileSync("tapes/tape_fuzz.json",JSON.stringify({frames:u}));
console.log("tapes written:",N,"frames each");

// --- long play tapes (20000 frames ≈ 5.5 min): advance through levels
const L=20000;
function denseL(){return new Array(L).fill(0);}
const p=denseL();
function holdP(f0,n,bits){for(let i=0;i<n&&f0+i<L;i++)p[f0+i]|=bits;}
// re-enter game after deaths/attract timeouts
for(let f=1300;f<L;f+=240){ holdP(f,4,STA); }
// mostly advance right; mash attack; periodic up/down for stairs & high/low hits
const r2=mulberry32(0xBEEF);
let dir=RT;
for(let f=1400;f<19800;f++){
  if(f%180===0) dir=(r2()<0.75)?RT:LF;         // prefer forward
  p[f]|=dir;
  if(f%4<2) p[f]|=((f/4|0)%2)?A:B;              // mash punch/kick
  if(f%97<5) p[f]|=UP;
  if(f%211<5) p[f]|=DN;
}
fs.writeFileSync("tapes/tape_long.json",JSON.stringify({frames:p}));
const q=denseL(); const r3=mulberry32(0xFEEDFACE); let cur3=0;
for(let f=0;f<L;f++){ if(f%8===0){const v=r3(); cur3=v<0.35?0:1+Math.floor(r3()*255);} q[f]=cur3; }
fs.writeFileSync("tapes/tape_fuzz_long.json",JSON.stringify({frames:q}));
console.log("long tapes written:",L);
