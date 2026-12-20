"use strict";
/* P5b143 —— bank7 调度家族静态档案（纯静态：读 ST.prg，零机器启动，不动任何已发表工具）。
 * 产出（--out 指定，缺省 evidence/p5b143_bank7_static.json）：
 *   sites      本批动态挂点的 log/期望操作码/tag 名册；
 *   fw_entries  $FC20..$FCB0 每个 far-wrap 入口的 {bank 操作数, JSR 目标, 尾部}（从字节现算）；
 *   callers    在 bank7（0x1C000..0x1FFFF，log$C000-$FFFF）内 JSR/JMP 到 $FC20..$FCB3 的全部站点；
 *   disasm     四段线性反汇编文本：$EB50-$EC26（NMI 家族）／$ED70-$EE24（tick 主循环）／
 *              $EF1F-$F005（title 驱动）／$FC00-$FCEC（far-wrap 家族本体）。
 * 反汇编口径：SPEC 取 core/cpu/mos6502.js（与执行核同一张表）；线性扫描，无数据/代码判别——
 *   文本仅作阅读档案，任何结论须由指令边界正向核对（先例＝p120b PHANTOM 注）；
 *   SPEC 的 imm/(zp,X) 模式字母与常见约定互换（i＝立即、I＝(zp,X)），本档案按该字母表标注并在 note 钉住。*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const ST=require("./paramlife_static.js");
const B=ST.prg;
const argv=process.argv.slice(2);
const OUT=(argv.find(a=>a.startsWith("--out="))||"--out=evidence/p5b143_bank7_static.json").slice(6);
const SPEC=fs.readFileSync(path.join(W,"core/cpu/mos6502.js"),"utf8").match(/const SPEC=`([\s\S]*?)`/)[1];
const T=SPEC.split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
const MODE={m:[0],c:[0],i:[1,"#$%02X"],z:[1,"$%02X"],I:[1,"($%02X,X)"],J:[1,"($%02X),Y"],X:[1,"$%02X,X"],a:[2,"$%04X"],A:[2,"$%04X,X"],B:[2,"$%04X,Y"],r:[1,"rel"]};
function dis(ph){ const e=T[B[ph]]; const mn=e.slice(0,e.indexOf(",")),md=e.slice(e.indexOf(",")+1);
  const mo=MODE[md]; let arg="",len=1+mo[0];
  if(mo[0]===1){ const v=B[ph+1];
    arg=md==="r"?("$"+(((ph+2+(v<128?v:v-256))&0xffff)|0x10000).toString(16).slice(1)):mo[1].replace("%02X",v.toString(16).padStart(2,"0")); }
  else if(mo[0]===2){ const v=B[ph+1]|(B[ph+2]<<8); arg=mo[1].replace("%04X",v.toString(16).padStart(4,"0")); }
  return {len,text:(mn+" "+arg).trim()}; }
const disRange=(from,to)=>{ const out=[]; for(let ph=from;ph<to;){ const d=dis(ph);
  out.push(`ph$${(ph>>>0).toString(16)} log$${((ph-0x10000)>>>0).toString(16).padStart(4,"0")}: ${B.slice(ph,ph+d.len).toString("hex")} ${d.text}`); ph+=d.len; } return out; };
const SITES=[
 [0xEB50,0x48,"nmiA"],[0xEB6E,0x48,"nmiB"],[0xEB9B,0x48,"nmiC"],
 [0xEB5E,0xe6,"inc1a"],[0xEB92,0xe6,"inc1b"],[0xEBF7,0xe6,"inc1c"],[0xEC14,0x68,"noinc"],
 [0xED76,0x20,"svc"],[0xED88,0xa9,"head"],[0xED94,0x30,"brmid"],[0xED9C,0x20,"fwC92c"],
 [0xEDBD,0x20,"fwC74c"],[0xEDC0,0x20,"chain"],[0xEDD6,0x20,"skip"],[0xEDD9,0xa5,"spin"],
 [0xEDE9,0xad,"tickinc"],[0xEDF2,0xa5,"modesel"],[0xEE04,0x4c,"loop"],[0xEE07,0xad,"br34b1"],
 [0xEE11,0x20,"h093"],[0xEE17,0x20,"h1a8"],[0xEE1D,0x20,"h29c"],
 [0xEF1F,0x20,"tinit"],[0xEFC3,0x20,"tloop"],[0xEFD2,0xa5,"tspin"],[0xEFDE,0x20,"twait"],
 [0xFC20,0x8d,"fwC20"],[0xFC34,0xad,"fwC34"],[0xFC43,0xad,"fwC43"],[0xFC52,0xad,"fwC52"],
 [0xFC61,0xad,"fwC61"],[0xFC74,0xad,"fwC74"],[0xFC83,0xad,"fwC83"],[0xFC92,0xad,"fwC92"],
 [0xFCA1,0xad,"fwCA1"],[0xFCB0,0xad,"fwCB0"]];
const sites=SITES.map(([log,op,tag])=>{ const ph=0x10000+log;
  if(B[ph]!==op) throw new Error("static 自检失败 log$"+log.toString(16));
  return {log:"$"+log.toString(16),ph:"ph$"+(ph>>>0).toString(16),op:"$"+op.toString(16),tag}; });
const fwEntries=[];
for(const ent of [0xFC20,0xFC34,0xFC43,0xFC52,0xFC61,0xFC74,0xFC83,0xFC92,0xFCA1,0xFCB0]){
  let bank=null,jsr=null,tx=null;
  for(let ph=0x10000+ent;ph<0x10000+ent+0x12;ph++){
    if(B[ph]===0xa9&&bank===null) bank=B[ph+1];
    if(B[ph]===0x20&&jsr===null&&tx===null) jsr="$"+(B[ph+1]|(B[ph+2]<<8)).toString(16);
    if(B[ph]===0x4c){ tx="jmp $"+(B[ph+1]|(B[ph+2]<<8)).toString(16); break; } }
  fwEntries.push({entry:"$"+ent.toString(16),bankOperand:bank===null?null:"#"+bank,jsrTarget:jsr,tail:tx}); }
const callers=[];
for(let ph=0x1C000;ph<0x1FFFF-2;ph++){ const op=B[ph];
  if(op===0x20||op===0x4C){ const t=B[ph+1]|(B[ph+2]<<8);
    if(t>=0xFC20&&t<=0xFCB3) callers.push({at:"ph$"+(ph>>>0).toString(16),log:"$"+((ph-0x10000)>>>0).toString(16),
      kind:op===0x20?"jsr":"jmp",target:"$"+t.toString(16)}); } }
const doc={t:"dd2-bank7-static/v1",note:{spec:"SPEC 与执行核同表；i=立即、I=(zp,X)（与常见约定互换）",
    linear:"四段均为线性反汇编，数据段会产生乱码行；结论须正向核对指令边界（p120b PHANTOM 先例）",
    prgSha256:require("crypto").createHash("sha256").update(Buffer.from(B)).digest("hex")},
  sites,fwEntries,callers,
  disasm:{nmi_family:disRange(0x1EB50,0x1EC27),tick_loop:disRange(0x1ED70,0x1EE24),
    title_loop:disRange(0x1EF1F,0x1F006),far_wrap:disRange(0x1FC00,0x1FCED)}};
fs.writeFileSync(path.join(W,OUT),JSON.stringify(doc,null,1));
console.log("sites="+sites.length+" fwEntries="+fwEntries.length+" callers="+callers.length+" out="+OUT);
console.log("callers: "+callers.map(c=>c.log+"→"+c.target).join(" "));
