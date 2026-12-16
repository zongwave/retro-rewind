"use strict";
/* P5b117c 离线复核件（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools 零改动）
 * 吃 p117_tag_domain.js 的现产流，复算四件事（值一律 hex；ROM 走文件序，不经运行期窗口）：
 *   ① 静态正对照 base == read16( read16($8B21+2*$0422) + 5*状态号 )，状态号取该笔随记的 $0359,x；
 *   ② 派发环步长：同一 resolve（以 $03AB 写入分界）内相邻 STA $1E 的 y 增量直方＋首笔 y；
 *   ③ 派发环 tag 域（只看 ph$1078d，bit7 依静态 bmi 出口不该出现在此站）；
 *   ④ 逐模式描述子表 P(mode) 读数。
 * 用法: node tools/p117c_static_control.js --events /tmp/p117/e_play1.jsonl
 */
const fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
if(!argv.includes("--events")) throw new Error("必须给 --events 文件");
const R=require("./rom_image.js").readRom([]).subarray(16);
const rb=(a)=>{a&=0xffff; if(a>=0x8000&&a<0xa000)return R[0x10000+(a-0x8000)];
  if(a>=0xa000&&a<0xc000)return R[0x12000+(a-0xa000)]; return null;};
const rd16=(a)=>{const lo=rb(a),hi=rb(a+1); return (lo==null||hi==null)?null:((lo|(hi<<8))&0xffff);};
const h4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const L=fs.readFileSync(arg("--events"),"utf8").trim().split("\n").map(JSON.parse);
const TAB=0x8b21, PMODE={};
for(let m=0;m<0x10;m++) PMODE["m"+m.toString(16).padStart(2,"0")]=rd16(TAB+2*m);
let ep=-1,prevY=null,eps=0,dY={},firstY={},tag={},rows=0,ok=0,bad=[],pend=null,pairs={};
for(const e of L){
  if(e.rg==="REC_LO"&&e.ip==="ph$10764"){ep++;eps++;prevY=null;continue;}
  if(e.rg==="TAG"&&e.ip==="ph$1078d"){
    const k=e.post.toString(16).padStart(2,"0"); tag[k]=(tag[k]||0)+1;
    if(prevY===null) firstY[e.y]=(firstY[e.y]||0)+1; else dY[e.y-prevY]=(dY[e.y-prevY]||0)+1;
    prevY=e.y; }
  if(e.rg==="BASE_LO"&&e.ip==="ph$1073a"){pend=e;continue;}
  if(e.rg==="BASE_HI"&&e.ip==="ph$10740"&&pend&&pend.i===e.i-1){
    const base=(pend.post|(e.post<<8))&0xffff;
    const p=PMODE["m"+pend.mode.toString(16).padStart(2,"0")];
    const pred=p==null?null:rd16(p+5*pend.st);
    const key="mode$"+pend.mode.toString(16)+"_st$"+pend.st.toString(16);
    if(!pairs[key]){pairs[key]={P:p==null?null:h4(p),st:pend.st.toString(16),base:h4(base),pred:pred==null?null:h4(pred),n:0,ok:pred===base};rows++;if(pred===base)ok++;else bad.push(key+" base="+h4(base)+" pred="+(pred==null?"-":h4(pred)));}
    pairs[key].n++; pend=null; }
}
console.log(JSON.stringify({events:L.length,episodes:eps,tagDomain:Object.keys(tag).sort(),tagHist:tag,
  strideDeltaY:dY,firstY:firstY,staticRows:rows,staticOk:ok,staticBad:bad,
  pmode:Object.keys(PMODE).map(k=>k+"="+(PMODE[k]==null?"-":h4(PMODE[k]))).join(" "),pairs},null,1));
