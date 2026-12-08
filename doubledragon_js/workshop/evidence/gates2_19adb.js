"use strict";
// b171 步骤1+2：分支入窗逐站幻影判(b156 口径) + 镜像 8KB-unit 全差
const L=require("/tmp/v60/b164work/lib_b159.js");
const {prg,hist,histSum,histMax,bmp,B}=L;
const LO=0x19adb,HI=0x19aee,N=HI-LO;
const UNIT=0x2000;
// ---- 1) 相对分支落窗 ----
const REL=new Set([0x10,0x30,0x50,0x70,0x90,0xb0,0xd0,0xf0]);
const st=[];
for(let p=0;p<prg.length-2;p++){
  if(!REL.has(prg[p]))continue;
  const u=p&~(UNIT-1), off=p&0x1fff;
  const cpu=0x8000+off;                    // 该 unit 映射 $8000..$9FFF 口径
  let tcpu=cpu+2;const d=prg[p+1]<<24>>6;tcpu=(tcpu+d)&0xffff;
  if(tcpu<0x8000||tcpu>0x9fff)continue;    // 跨 unit=非本窗通道
  const tp=u+(tcpu-0x8000);
  if(tp>=LO&&tp<HI)st.push({p,tp,op:prg[p],d});
}
console.log("分支落窗站数:",st.length);
for(const s of st){
  const aligned=B[s.p]?"decode-mid":"decode-edge"; // B[p] 存在=位于已证指令流内部?
  const hS=Math.round(histSum(s.p,Math.min(s.p+3,prg.length)));
  const hN=Math.round(histSum(Math.max(0,s.p-4),Math.min(s.p+8,prg.length)));
  const inBlk=bmp[s.p]?"in-covered":"uncovered";
  console.log("站",s.p.toString(16),"op$"+s.op.toString(16),"off",s.d,"→",s.tp.toString(16),
    "| 站体hist(3B)=",hS,"邻域hist(12B)=",hN,inBlk,aligned);
}
// ---- 2) 镜像：其余 8KB unit 同偏移窗口比对 ----
const win=LO&0x1fff;
let anySame=false;
for(let u=0;u<prg.length;u+=UNIT){
  if(u===(LO&~0x1fff))continue;
  let diff=0;for(let j=0;j<N;j++)if(prg[LO+j]!==prg[u+win+j])diff++;
  let ctx=0;for(let j=-16;j<N+16;j++)if(prg[LO+j]!==prg[u+win+j])ctx++;
  console.log("mirror unit@"+u.toString(16).padStart(5,"0"),"diff",diff+"/"+N,"ctx48 diff",ctx);
  if(diff===0)anySame=true;
}
console.log("镜像判定:",anySame?"存在同体副本(需处置)":"全差 PASS");
