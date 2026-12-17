"use strict";
/* P5b131 静态件：$A1F9 家族逐字节断言＋modegate 头闸门＋e8 a0 十五站词面分类＋$0435 名册。纯文件序现算，零机器。
 * 射程：①闸门 ph$0a0d7（LDA $0435/CMP #0/BNE 尾/JMP $A1F9）与家族体 0a1f9..0a22a 逐字节（分支目标：90 0e@0a1fe→$A20F、
 *   90 09@0a203→$A20E、90 10@0a218→$A22A、90 05@0a223→$A22A）；$A20F 尾＝共享段（相机 x<$A0 跳过复位；x>$170 复位游标 $065d=0）。
 * ②词面 e8 a0 十五站分类：A 类＝`9d b1 04|e8 a0`（STA $04B1,X 操作数尾跨＋INX），B 类＝`d0 01|e8 a0`（BNE+1 跳 INX）；
 *   全部＝INX;LDY #imm 词面巧合 ⇒ p5b129 §8.3「间接派发向量表」假设证否（无一指向 $A0E8）。
 * ③$0435 名册：写站 literal `8d 35 04` 三站／`9d 35 04` 零站；读站 literal `ad 35 04` 十二站；均带例程归属。
 * ④$p0a0e1（modegate 尾）静态入边：JMP/JSR 字面 0 站。
 * 用法: node tools/p131_static.js [--out=] [--mutate=fam_off1|e8a0_ctx_off1]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const SS=require("./selector_static.js");
const P=SS.P;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数："+POS.join(" "));
const MUT=arg("mutate","");
const MUTS=["none","fam_off1","e8a0_ctx_off1"];
if(MUT&&!MUTS.includes(MUT)) throw new Error("未知 --mutate="+MUT);
const hex5=n=>"ph$"+n.toString(16).padStart(5,"0");
const FAIL=[];
function bytes(ph,n){const o=[];for(let i=0;i<n;i++)o.push(P[ph+i]);return o;}
function assertBytes(label,ph,spec){const sp=spec.trim().split(/\s+/).map(x=>parseInt(x,16));
  const got=bytes(ph,sp.length);
  const ok=sp.length===got.length&&sp.every((v,i)=>got[i]===v);
  if(!ok)FAIL.push({label,ph:hex5(ph),want:spec.trim(),got:got.map(x=>x.toString(16).padStart(2,"0")).join(" ")});
  return {ph,label,ok,bytes:got.map(x=>x.toString(16).padStart(2,"0")).join(" ")};}
const off1=MUT==="fam_off1"?1:0;
const A=[
 assertBytes("modegate_gate_a0d7",0x0a0d7,"ad 35 04 c9 00 d0 03 4c f9 a1"),
 assertBytes("a1f9_family",0x0a1f9+off1,"ad 5d 06 c9 0a 90 0e 20 a3 a1 90 09 ad 5d 06 8d 54 06 ee 5d 06 60 "+
   "a5 d0 38 e9 a0 a5 d1 e9 00 90 10 a9 70 38 e5 d0 a9 01 e9 00 90 05 a9 00 8d 5d 06 60".replace("e9 00 90 05","e5 d1 90 05"))];
/* 家族解码注（与断言同步改必红）：
 * $A1F9: LDA $065d / CMP #$0a / BCC $A20F / JSR $A1A3 / BCC $A20E(RTS) / LDA $065d / STA $0654 / INC $065d / RTS
 * $A20F: LDA $d0 SEC SBC #$a0 / LDA $d1 SBC #$00 / BCC $A22A / LDA #$70 SEC SBC $d0 / LDA #$01 SBC $d1 / BCC $A22A / LDA #0 / STA $065d / RTS */
function lit(spec){const sp=spec.trim().split(/\s+/).map(x=>parseInt(x,16));const out=[];
  for(let i=0;i<P.length-sp.length+1;i++){if(sp.every((v,j)=>P[i+j]===v))out.push(i);}return out;}
const ROUT=ph=>{const r=SS.routineAt(ph);return r?r.name:"(未在册)";};
/* ② e8 a0 十五站分类 */
const hits=lit("e8 a0");
const cls=[];
for(const ph of hits){
  const p1=P[ph-1],p2=P[ph-2],p3=P[ph-3];
  const ctxShift=MUT==="e8a0_ctx_off1"?1:0;
  const isA=P[ph-3+ctxShift]===0x9d&&P[ph-2]===0xb1&&P[ph-1]===0x04;
  const isB=P[ph-2]===0xd0&&P[ph-1]===0x01;
  const clsK=isA?"A_sta04b1x_tail":(isB?"B_bne_plus1":"UNCLASSIFIED");
  if(clsK==="UNCLASSIFIED")FAIL.push({label:"e8a0_class",ph:hex5(ph)});
  const isINXLDY=P[ph]===0xe8&&P[ph+1]===0xa0;
  if(!isINXLDY)FAIL.push({label:"e8a0_pair",ph:hex5(ph)});
  cls.push({ph:hex5(ph),cls:clsK,rout:ROUT(ph)});}
if(hits.length!==15)FAIL.push({label:"e8a0_count",got:hits.length,want:15});
/* ③ $0435 名册 */
const W=[...lit("8d 35 04")].map(ph=>({ph:hex5(ph),rout:ROUT(ph)}));
const WX=[...lit("9d 35 04")].map(ph=>({ph:hex5(ph),rout:ROUT(ph)}));
const R=[...lit("ad 35 04")].map(ph=>({ph:hex5(ph),rout:ROUT(ph)}));
if(W.length!==3)FAIL.push({label:"w0435_count",got:W.length,want:3});
if(WX.length!==0)FAIL.push({label:"w0435x_count",got:WX.length,want:0});
if(R.length!==12)FAIL.push({label:"r0435_count",got:R.length,want:12});
/* ④ 尾 $0a0e1 静态入边 */
const JT=[...lit("4c e1 0a"),...lit("20 e1 0a")].map(ph=>hex5(ph));
if(JT.length!==0)FAIL.push({label:"tail_static_edges",got:JT});
const prgSha=crypto.createHash("sha256").update(Buffer.from(P)).digest("hex");
const OUT={schema:"dd2-p131-static/v1",prgSha,mutate:MUT||null,assertions:A,
  family:{gate:hex5(0x0a0d7),jmpF9:hex5(0x0a0de),body:hex5(0x0a1f9),jsrA1A3:hex5(0x0a200),sharedTail:hex5(0x0a20f),
    branchTargets:{"bcc_a1fe":"ph$0a20f","bcc_a203":"ph$0a20e","bcc_a218":"ph$0a22a","bcc_a223":"ph$0a22a"},
    tailSemantics:"相机 x=($d1:$d0)：x<$A0 跳过；x>$170 ⇒ $065d=0（流游标复位）"},
  e8a0:{n:hits.length,sites:cls},w0435:W,w0435x:WX,r0435:R,tail_edges:JT,identities_fail:FAIL};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({prgSha,asserts:A.length,fails:FAIL.length,e8a0:cls.length,
  w0435:W.map(w=>w.ph+":"+w.rout),r0435n:R.length,identities_fail:FAIL.map(f=>f.label)},null,1));
if(FAIL.length)process.exitCode=1;
