"use strict";
/* P5b126 静态流入站扫描：谁能把 pc 送进逻辑 $8318 / $8332（含体内部 $8319..$8331）。零规则。
 * 口径承 P5b122 §C10，本件独立复算并入库。四类：
 *   ① branch     分支落点：在各例程 span 内逐条解码（★不用 selector_static.branchOf——
 *                 那张表只覆盖"含写手指令的例程"，会漏掉 $8315 的 bcc $8318 这类腿，本批复算实锤），
 *                 目标 phys 落在偶数 bank 的 $8318/$8332 或体内部 ⇒ 候选入边。奇数 bank＝$A000 窗，不计。
 *   ② jsr_abs/jmp_abs  操作数（d.abs，逻辑址）恰为 $8318/$8332。
 *   ③ indirect6c  JMP ($xxxx) 间接：操作数只给格址，表项内容不在这里裁决——单列，交动态流核。
 *   ④ fallthrough 顺序落穿：紧邻目标前那条指令解码长度正好落在目标上，且不是 rts/jmp 终结。
 *   ⑤ word16     全 ROM 裸扫小端 $8318/$8332（数据巧合不可排除；同时给前一字节是否 $20/$4c）。
 * 用法: node tools/p126_static_inflow.js [--out=evidence/p5b126_static_inflow.json]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const P=SS.P;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const h4=n=>typeof n==="number"?"$"+(n&0xffff).toString(16).padStart(4,"0"):String(n);
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const HEAD=0x8318,FINE=0x8332,BODY_LO=0x8319,BODY_HI=0x8331;
const BANKS=P.length/0x2000, evenBanks=[];
for(let b=0;b<BANKS;b++) if((b&1)===0) evenBanks.push(b);
const physOf=(log,bank)=>bank*0x2000+(log-0x8000);
const kindOf=new Map();   // phys -> {kind,log,bank}
for(const b of evenBanks){ kindOf.set(physOf(HEAD,b),{kind:"head",log:HEAD,bank:b});
  kindOf.set(physOf(FINE,b),{kind:"fine",log:FINE,bank:b});
  for(let l=BODY_LO;l<=BODY_HI;l++) kindOf.set(physOf(l,b),{kind:"body",log:l,bank:b}); }
const info=(ph)=>{ let d=null; try{ d=SS.dec(ph); }catch(e){}
  const r=SS.routineAt(ph)||{};
  return {ph:h5(ph),physBank:ph>>13,log:d&&d.log!=null?h4(d.log):(SS.p2log?h4(SS.p2log(ph)):null),
    txt:d?(d.mn+(d.abs!=null?" "+h4(d.abs):d.target!=null?" "+h5(d.target):""))+" |"+(d.text||""):"?",
    mn:d?d.mn:null,rout:r.name||"?",entry:r.entryPhys!=null?h5(r.entryPhys):null}; };
/* ① 分支（全例程 span 线性解码）*/
const TERM=new Set(["rts","jmp","rti","brk"]);
const branch=[],jsrAbs=[],jmpAbs=[],ind6c=[],fall=[];
const seen=new Set();
for(const r of SS.routines){ for(const [lo,hi] of r.spans){
  for(let pc=Math.max(lo,0);pc<Math.min(hi,P.length-3);pc++){ let d;
    try{ d=SS.dec(pc); }catch(e){ break; }
    if(!d||!d.mn||d.len>4||d.len<1) break;
    if(d.mn==="brk") d.len=1;
    if(d.target!=null){ const k=kindOf.get(d.target);
      if(k&&!seen.has("b"+pc)) { seen.add("b"+pc);
        branch.push(Object.assign(info(pc),{srcRout:r.name,target:h4(k.log),targetKind:k.kind,
          targetPhys:h5(d.target),takenNote:(d.mn==="jmp"||d.mn==="jsr")?"abs目标":"branch"})); } }
    if(d.abs!=null&&(d.abs===HEAD||d.abs===FINE)){
      const row=Object.assign(info(pc),{srcRout:r.name,operand:h4(d.abs)});
      if(d.mn==="jsr") jsrAbs.push(row); else if(d.mn==="jmp") jmpAbs.push(row);
      else if(d.mn==="jmp") jmpAbs.push(row); }
    if(d.mn==="jmp"&&d.md&&String(d.md).startsWith("i")&&d.abs!=null)
      ind6c.push(Object.assign(info(pc),{srcRout:r.name,cell:h4(d.abs),note:"表项内容不在本件裁决"}));
    /* ④ 顺序落穿：本条指令的下一条正好是目标 */
    const nx=pc+d.len,k=kindOf.get(nx);
    if(k&&(k.kind==="head"||k.kind==="fine")&&!TERM.has(d.mn)&&!seen.has("f"+nx)){ seen.add("f"+nx);
      fall.push(Object.assign(info(pc),{srcRout:r.name,target:h4(k.log),targetKind:k.kind,
        targetPhys:h5(nx),fallsInto:h5(nx)})); }
    pc+=d.len-1; } } }
/* ⑤ 16 位裸扫 */
const word16=[];
for(const want of [HEAD,FINE]) for(let i=0;i+1<P.length;i++){ const v=P[i]|(P[i+1]<<8);
  if(v!==want) continue;
  word16.push(Object.assign(info(i),{want:h4(want),prevByte:"$"+P[i-1].toString(16).padStart(2,"0"),
    prevIsJsrOrJmp:P[i-1]===0x20||P[i-1]===0x4c})); }
const OUT={schema:"dd2-p5b126-static-inflow/v2",
  prgSha:crypto.createHash("sha256").update(Buffer.from(P)).digest("hex"),prgBytes:P.length,
  evenBanks,targets:{head:h4(HEAD),fine:h4(FINE),body:h4(BODY_LO)+".."+h4(BODY_HI)},
  note:"branch 目标按 phys 匹配；JSR/JMP 操作数按逻辑址匹配；奇数 bank 属 $A000 窗不计入逻辑 $8318/$8332。",
  branch,jsrAbs,jmpAbs,ind6c,fall,word16,
  byBank:{},
  verdict:{branch_into_body_otherBank:branch.filter(x=>x.targetKind==="body").length,
    jsr_or_jmp_abs_into:jsrAbs.length+jmpAbs.length,
    word16_on_jsr_or_jmp_operand:word16.filter(x=>x.prevIsJsrOrJmp).length}};
const grp=(rows)=>{const o={};for(const r of rows){const k=(r.targetPhys||r.ph).slice(0,5);(o[k]=o[k]||[]).push(r);}return o;};
OUT.byBank={branch:grp(branch),fall:grp(fall),word16:grp(word16.map(x=>Object.assign({targetPhys:"ph$"+(x.physBank*0x2000).toString(16).padStart(5,"0")},x)))};
const txt=JSON.stringify(OUT,null,1);
if(arg("out")) fs.writeFileSync(arg("out"),txt);
const pick=a=>a.map(x=>x.ph+" ["+x.rout+"] "+x.txt+" → "+(x.target||x.operand||x.cell||""));
console.log(JSON.stringify({prg:OUT.prgBytes,sha:OUT.prgSha.slice(0,12),
  branch_head:pick(branch.filter(x=>x.targetKind==="head")),
  branch_fine:pick(branch.filter(x=>x.targetKind==="fine")),
  branch_into_body:pick(branch.filter(x=>x.targetKind==="body")),
  jsr_abs:pick(jsrAbs),jmp_abs:pick(jmpAbs),ind6c:OUT.ind6c.length,
  fall_onto_ph10318:pick(fall.filter(x=>x.targetPhys==="ph$10318")),
  fall_onto_ph10332:pick(fall.filter(x=>x.targetPhys==="ph$10332")),
  fall_otherBank_rows:fall.filter(x=>x.targetPhys!=="ph$10318"&&x.targetPhys!=="ph$10332").map(x=>x.ph+" ["+x.rout+"] → "+x.targetPhys),word16:word16.map(x=>x.ph+" ["+x.rout+"] prev="+x.prevByte+" jsrOrJmp="+x.prevIsJsrOrJmp+" want="+x.want),
  verdict:OUT.verdict},null,1));
