"use strict";
/* P5b130 静态件：range test $A1A3 表律／$A0E8 入边归属／$d0-$d1-$0653.. 站点名册——纯文件序现算，零机器。
 * 射程：①range test 与 modegate 尾、$A20F 头逐字节断言（变了必红）；②阈值表 $A1C7 十项 (lo,hi)＋n>=10 与坡道表重叠的事实；
 *   ③词面 e8 a0 全库普查（pre 字节分布）＋零 JSR/JMP $A0E8 ⇒ 唯一入边＝modegate 尾落穿；
 *   ④JSR $A1A3 仅两站（walk ph$0a12b／$A1F9 家族 ph$0a200），JSR $A20F 仅一站（ph$0a0e8），$A1F9 家族入口＝JMP ph$0a0da；
 *   ⑤$00d0/$00d1/$0653..$065a 的写/读候选名册——确切形态（abs/zp）给确定 ea；变址/间址只能给候选（X/Y、指针动态）。
 *   ★名册完备性不在本件：闭口由 p130_d1_writer 的 bus.write/bus.read 观察承担。
 * 用法: node tools/p130_static.js [--out=evidence/p5b130_static.json]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const P=SS.P;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const FAIL=[];
const hex5=n=>"ph$"+n.toString(16).padStart(5,"0");
function bytes(ph,n){const o=[];for(let i=0;i<n;i++)o.push(P[ph+i]);return o;}
function assertBytes(label,ph,spec){const sp=spec.trim().split(/\s+/).map(x=>parseInt(x,16));
  const got=bytes(ph,sp.length);
  const ok=sp.length===got.length&&sp.every((v,i)=>got[i]===v);
  if(!ok)FAIL.push({label,ph:hex5(ph),want:spec.trim(),got:got.map(x=>x.toString(16).padStart(2,"0")).join(" ")});
  return {ph,label,ok,bytes:got.map(x=>x.toString(16).padStart(2,"0")).join(" ")};}
/* ① 断言：range test 全 36B + 两出口；modegate 尾→walk；$A20F 头。解码写死在注释。
 * range test（logical $A1A3）：
 *   A5 19 29 0F 0A 0A A8        Y=($19&$0F)<<2
 *   A5 D0 38 F9 C7 A1 A5 D1 F9 C8 A1 90 0E   ($d1:$d0) - lo → BCC $a1c5(SEC)  低界外
 *   A5 D0 F9 C9 A1 A5 D1 F9 CA A1 B0 02      ($d1:$d0) - hi → BCS $a1c5(SEC)  高界外（含等号）
 *   18 60 | 38 60               出口：CLC $a1c3（界内）／SEC $a1c5（界外）
 * modegate 尾（ph$0a0de 起）：AD 22 04 / C9 06 / D0 E6(BNE→$0a0ce) / 落穿 $0a0e8＝walk 唯一入边。
 * $A20F 头：LDA $D0 SEC SBC #$A0 / LDA $D1 SBC #0 / BCC→（(d1:d0)<$00A0 支路）。 */
const BIN=[
 assertBytes("range_test_a1a3",0x0a1a3,"a5 19 29 0f 0a 0a a8 a5 d0 38 f9 c7 a1 a5 d1 f9 c8 a1 90 0e a5 d0 f9 c9 a1 a5 d1 f9 ca a1 b0 02 18 60 38 60"),
 assertBytes("modegate_tail_to_walk",0x0a0e1,"ad 22 04 c9 06 d0 e6 20 0f a2 b0 e1 a9 5f 85 29 a9 a1 85 2a a5 d1 d0 08"),
 assertBytes("a20f_head",0x0a20f,"a5 d0 38 e9 a0 a5 d1 e9 00 90 10 a9 70 38 e5 d0 a9 01 e5 d1 90 05 a9 00 8d 5d 06 60"),
 assertBytes("a1f9_family",0x0a1f9,"ad 5d 06 c9 0a 90 0e 20 a3 a1 90 09 ad 5d 06 8d 54 06 ee 5d 06 60"),
 assertBytes("modegate_a1f9_jump",0x0a0d7,"ad 35 04 c9 00 d0 03 4c f9 a1")];
/* ② 阈值表 $A1C7（ph$0a1c7）：n=$19&$0F，项地址 $0a1c7+4n；lo=P[+0]|P[+1]<<8，hi=P[+2]|P[+3]<<8。 */
const TBL_PH=0x0a1c7;
const entries=[];for(let n=0;n<16;n++){const b=TBL_PH+4*n;
  entries.push({n,ph:hex5(b),lo:P[b]|(P[b+1]<<8),hi:P[b+2]|(P[b+3]<<8),
    overlap:n>=10?"n>=10 起落在坡道表 $A1EF／$A1F9 家族代码上":"-"});}
const ramp=bytes(0x0a1ef,10).map(x=>x.toString(16));
/* ③④ 词面普查 */
function lit(pat){const res=[];outer:for(let i=0;i<P.length-pat.length;i++){for(let j=0;j<pat.length;j++)if(P[i+j]!==pat[j])continue outer;res.push(i);}return res;}
const L=s=>s.trim().split(/\s+/).map(x=>parseInt(x,16));
const litSearch=(label,spec)=>{const hits=lit(L(spec));return {label,spec:spec.trim(),n:hits.length,hits:hits.map(hex5)};};
const censuses=[
 litSearch("jsr_a0e8","20 e8 a0"),litSearch("jmp_a0e8","4c e8 a0"),
 litSearch("jsr_a1a3","20 a3 a1"),litSearch("jsr_a20f","20 0f a2"),
 litSearch("jmp_a1f9","4c f9 a1"),litSearch("jsr_a1f9","20 f9 a1")];
const e8a0=lit(L("e8 a0"));
const e8a0pre={};e8a0.forEach(ph=>{const k=P[ph-1].toString(16);e8a0pre[k]=(e8a0pre[k]||0)+1;});
/* ⑤ 站点名册（确切形态；变址/间址列候选） */
const WATCH={};for(const a of [0x00d0,0x00d1])WATCH[a]="$"+a.toString(16).padStart(2,"0");
for(let a=0x0653;a<=0x065a;a++)WATCH[a]="$"+a.toString(16).padStart(4,"0");
const W_ABS={0x8d:"sta",0x8e:"stx",0x8c:"sty"};   // ea 静态可定
const W_ABS_IDX={0x9d:"sta,x",0x99:"sta,y",0x9c:"sty,x?",0x9e:"stx,x?",0x9b:"sts,y?"}; // ea=base+reg：候选
const W_ABS_RMW={0x0e:"asl",0x2e:"rol",0x4e:"lsr",0x6e:"ror",0xee:"inc",0xce:"dec"};
const W_ABS_RMW_IDX={0x1e:"aslx",0x3e:"rolx",0x5e:"lsrx",0x7e:"rorx",0xfe:"incx",0xde:"decx"};
const W_ZP={0x85:"sta",0x86:"stx",0x84:"sty"};
const W_ZP_IDX={0x95:"sta,x",0x96:"stx,x",0x94:"sty,x"};
const W_ZP_RMW={0x06:"asl",0x26:"rol",0x46:"lsr",0x66:"ror",0xe6:"inc",0xc6:"dec"};
const W_ZP_RMW_IDX={0x16:"aslx",0x36:"rolx",0x56:"lsrx",0x76:"rorx",0xf6:"incx",0xd6:"decx"};
const R_ABS={0xad:"lda",0xae:"ldx",0xac:"ldy",0x2c:"bit",0x2d:"and",0x0d:"ora(rmw?)",0x4d:"eor",0x6d:"adc",0xed:"sbc",0xcd:"cmp"};
const R_ZP={0xa5:"lda",0xa6:"ldx",0xa4:"ldy",0x24:"bit",0x25:"and",0x05:"ora",0x45:"eor",0x65:"adc",0xe5:"sbc",0xc5:"cmp"};
const R_ABS_IDX={0xbd:"lda,x",0xb9:"lda,y",0xbe:"ldx,y",0xbc:"ldy,x"};
function rout(ph){const r=SS.routineAt(ph);return r?r.name:"(未在册)";}
const writes=[],reads=[];
for(let ph=0;ph<P.length;ph++){const op=P[ph];
  const push=(arr,kind,txt,len,ea,exact)=>{if(!WATCH[ea])return;
    arr.push({ph:hex5(ph),op:op.toString(16),kind,txt:txt+" "+WATCH[ea],exact,
      cell:WATCH[ea],rout:rout(ph)});};
  if(W_ABS[op]){const a=P[ph+1]|(P[ph+2]<<8);push(writes,"abs_w",W_ABS[op],3,a,true);}
  else if(W_ABS_RMW[op]){const a=P[ph+1]|(P[ph+2]<<8);push(writes,"abs_rmw",W_ABS_RMW[op],3,a,true);}
  else if(W_ZP[op]){const a=P[ph+1];push(writes,"zp_w",W_ZP[op],2,a,true);}
  else if(W_ZP_RMW[op]){const a=P[ph+1];push(writes,"zp_rmw",W_ZP_RMW[op],2,a,true);}
  else if(W_ABS_IDX[op]){const b=P[ph+1]|(P[ph+2]<<8);push(writes,"absidx_cand",W_ABS_IDX[op],3,b,false);}
  else if(W_ABS_RMW_IDX[op]){const b=P[ph+1]|(P[ph+2]<<8);push(writes,"absidx_rmw_cand",W_ABS_RMW_IDX[op],3,b,false);}
  else if(W_ZP_IDX[op]){const b=P[ph+1];push(writes,"zpidx_cand",W_ZP_IDX[op],2,b,false);}
  else if(W_ZP_RMW_IDX[op]){const b=P[ph+1];push(writes,"zpidx_rmw_cand",W_ZP_RMW_IDX[op],2,b,false);}
  if(R_ABS[op]){const a=P[ph+1]|(P[ph+2]<<8);push(reads,"abs_r",R_ABS[op],3,a,true);}
  else if(R_ZP[op]){const a=P[ph+1];push(reads,"zp_r",R_ZP[op],2,a,true);}
  else if(R_ABS_IDX[op]){const b=P[ph+1]|(P[ph+2]<<8);push(reads,"absidx_cand",R_ABS_IDX[op],3,b,false);}
}
/* $d0/$d1 的 zp 变址/回绕候选：imm∈[$0c0,$0df]（X 未知，回绕可达）——push() 按 WATCH[ea] 精确匹配会漏掉回绕，单列 */
for(let ph=0;ph<P.length;ph++){const op=P[ph];
  if(W_ZP_IDX[op]||W_ZP_RMW_IDX[op]){const a=P[ph+1];
    if(a>=0x00c0&&a<=0x00df)writes.push({ph:hex5(ph),op:op.toString(16),
      kind:(W_ZP_IDX[op]?"zpidx_cand":"zpidx_rmw_cand"),
      txt:(W_ZP_IDX[op]||W_ZP_RMW_IDX[op])+" $"+a.toString(16)+",x→可绕入[$00d0/$00d1]",exact:false,cell:"$00d0/$00d1",rout:rout(ph)});}}
const OUT={schema:"dd2-p130-static/v1",prgSha:crypto.createHash("sha256").update(Buffer.from(P)).digest("hex"),
  assertions:BIN,table:{ph:hex5(TBL_PH),lo_hi:"项 4B：lo=P[+0]|P[+1]<<8, hi=P[+2]|P[+3]<<8；判定 CLC ⇔ lo<=($d1:$d0)<hi",entries},
  ramp_a1ef:ramp,caller_census:censuses,e8a0:{n:e8a0.length,pre_hist:e8a0pre,hits:e8a0.map(ph=>({ph:hex5(ph),pre:P[ph-1].toString(16)}))},
  writes,reads,identities_fail:FAIL};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({sha:OUT.prgSha.slice(0,12),asserts:BIN.filter(b=>b.ok).length+"/"+BIN.length,
  jsr_a1a3:censuses[2].hits,jsr_a20f:censuses[3].hits,jmp_a1f9:censuses[4],
  e8a0:[e8a0.length,e8a0pre],
  w_exact:writes.filter(w=>w.exact).map(w=>w.ph+" "+w.txt+" ["+w.rout+"]"),
  w_cand:writes.filter(w=>!w.exact).length,
  r_exact:reads.filter(r=>r.exact).map(r=>r.ph+" "+r.txt+" ["+r.rout+"]"),
  r_cand:reads.filter(r=>!r.exact).map(r=>r.ph+" "+r.txt+" ["+r.rout+"]"),
  fail:FAIL.length},null,1));
if(FAIL.length)process.exitCode=1;
