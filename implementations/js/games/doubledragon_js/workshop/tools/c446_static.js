"use strict";
/* P5b65 静态层（一）：读站**取值之后**那条字节在 A/变址寄存器里被怎么消费（消费形态名册）。
 * 为什么还要这一层：P5b63 钉住写值只有 $00 与 $82/$83/$84/$85（低 7 位＝2/3/4/5），
 *   P5b64 钉住"门开时确有非守卫读手读到过 1"。两条都没回答：**低 7 位被读走之后参与什么运算**。
 *   要判断这个字节是"对象号／精灵号／身份索引／还是别的"，只能看取走它的那几条指令干了什么。
 * 血统（lineage）口径（写死在码里；证人层按 ROM 字节独立复核每条形态）：
 *  · 血统＝"这个寄存器里的东西仍源自这次读数"。kind＝RAW（原值）／LOW7（and #$7f 之后）／
 *    MASK:$xx（其它掩码）／LOW7+1 之类（iny/iny 派生）／BIT7SET（ora #$80 之后）／
 *    COMBINE:mn（读数与 A 就地运算的积）。
 *  · 写 A ＝血统断：lda 任何形态、pla、txa、tya，以及**累加器形态**（md==="c"）的
 *    adc sbc and ora eor asl lsr rol ror。cmp/bit/cpx/cpy/分支/tay/tax/存储、以及
 *    **存储器形态**的同样助记符都不动 A（6502 语义，见 §注）。
 *  · tay/tax 把血统带进 Y/X；inx/dex/iny/dey 把该寄存器的血统改成派生（LOW7+1 等），
 *    不当"断"，因为 `tay;iny;…` 是常见的 +1 索引形态。
 *  · 掩码 `and #imm`：imm==$7f ⇒ LOW7（清 bit7 留低 7 位）；其它 ⇒ MASK:$imm。
 *  · `ora #$80` ⇒ BIT7SET（置 bit7 留低 7 位）。
 *  · 分支（md==="r"）两条腿都走：先续行腿 f，再跳转腿 t；每条腿带自己的 seen，
 *    全站指令预算 BUDGET，深度 ≤ DEPTH（缺省 3，理由见下方 DEPTH 注）。静态只能列出**可能**形态，谁真正执行由动态层裁。
 *  · 段边界：只在同一已证段内顺走；遇 jsr 停（callee 可能改 A＝不透明），rts/rti/jmp 停。
 * 纪律：不改已发表件；不命名 R-MOVE-2／R-MOVE-3；不连 Game::tick()；名册与 P5b64 钉档只读引用。
 * 用法: node tools/c446_static.js [--roster evidence/p5b64_r446_static_core.json]
 *        [--json evidence/p5b65_c446_forms_core.json] [--md evidence/p5b65_c446_forms_core.md]
 *        [--budget 48] [--depth 3] */
const path=require("path"),fs=require("fs");
const WD=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
/* 深度缺省 3：深度 2 时动态层在 ph$132f0（slot_classify_b2dd 第三条分支）等处抓到名册里没有的
 * 实现形态（84 条），原因是走查遇分支即分腿、深度用尽就停；提到 3 之后四带零越界。
 * 深度 4 只让名册再宽 33%（12067 条）而不改变任何结论，按"够用即止"取 3。 */
const BUDGET=NUM(arg("--budget","48")), DEPTH=NUM(arg("--depth","3"));
const SS=require("./selector_static.js");
const P=SS.P;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const HX=(n)=>"$"+Number(n).toString(16);
const ROSTER=require(arg("--roster",path.join(WD,"evidence/p5b64_r446_static_core.json")));
const LO=parseInt(ROSTER.range[0].slice(1),16), HI=parseInt(ROSTER.range[1].slice(1),16);
/* ── 段边界（顺走不许越段） ───────────────────────────────────────────────── */
const SPANS=[]; for(const r of SS.routines) for(const [lo,hi] of r.spans) SPANS.push([lo,hi]);
SPANS.sort((a,b)=>a[0]-b[0]||b[1]-a[1]);
function spanEnd(ph){ for(const [lo,hi] of SPANS) if(ph>=lo&&ph<hi) return hi; return null; }
/* ── 指令属性 ─────────────────────────────────────────────────────────────── */
const A_REG=new Set(["lda","pla","txa","tya"]);
/* 6502 语义口径：算术/逻辑族（adc sbc and ora eor）**任何寻址形态都写 A**；
 * 移位族（asl lsr rol ror）只有**累加器形态**（md==="c"）写 A，带操作数是存储器 RMW、不动 A。 */
const A_ALU=new Set(["adc","sbc","and","ora","eor"]);
const A_SHIFT=new Set(["asl","lsr","rol","ror"]);
const writesA=(d)=>A_REG.has(d.mn)||A_ALU.has(d.mn)||(A_SHIFT.has(d.mn)&&d.md==="c");
const BRANCH=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const LOADISH=new Set(["lda","ldx","ldy","cmp","cpx","cpy","bit","adc","sbc","and","ora","eor"]);
const regOfMode=(md)=>(md==="B"||md==="Y"||md==="J")?"Y":((md==="A"||md==="X"||md==="I")?"X":null);
const baseOf=(d)=>(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:d.zp;
const inTable=(b)=>b!==undefined&&b!==null&&b>=LO&&b<=HI;
const kindTxt=(k)=>k?(k.imm!==undefined?k.kind+":$"+k.imm.toString(16):k.kind):"∅";
/* ── 单腿顺走 ─────────────────────────────────────────────────────────────── */
function walk(start,st,forms){
  const seen=new Set();
  let {pc,aLin,regLin,flagLin,budget,depth}=start;
  const spanHi=spanEnd(st.ph)||st.ph;
  while(pc<spanHi&&budget>0&&pc<P.length){
    if(seen.has(pc+"@"+depth)) return 0; seen.add(pc+"@"+depth);
    let d; try{ d=SS.dec(pc); }catch(e){ forms.push({pc,tag:"DEC_FAIL"}); return 0; }
    if(!(d.len>0)){ forms.push({pc,tag:"DEC_FAIL"}); return 0; }
    budget--;
    const mn=d.mn,md=d.md,reg=regOfMode(md),b=baseOf(d);
    const bs=[]; for(let q=0;q<d.len;q++) bs.push(P[pc+q].toString(16).padStart(2,"0"));
    const push=(tag,det,leg)=>forms.push({pc,mn,text:d.text,bytes:bs.join(" "),tag,det,leg:leg||""});
    /* 1) 这条指令先用掉什么 */
    if((mn==="cmp"||mn==="cpx"||mn==="cpy")&&(aLin||regLin.X||regLin.Y)){
      const lk=mn==="cmp"?"A":mn==="cpx"?"X":"Y";
      const lin=lk==="A"?aLin:regLin[lk];
      if(lin){ const op=(md==="i"?("#$"+P[pc+1].toString(16)):(md==="z"?HX(b||0):(md==="a"?HX(b||0):d.text)));
        push("CMP",kindTxt(lin)+" 比对 "+op); } }
    if(mn==="bit"&&aLin) push("BIT","值与 #"+HX(P[pc+1]||0)+" 相与出标志（"+kindTxt(aLin)+"）");
    if(mn==="tay"||mn==="tax"){ if(aLin) push("CARRY",(mn==="tay"?"Y":"X")+"←"+kindTxt(aLin));
      regLin[mn==="tay"?"Y":"X"]=aLin?{...aLin}:null; }   // 转移把血统带进 Y/X（N/Z 同值，flagLin 不改）
    if(LOADISH.has(mn)&&reg&&regLin[reg]){
      const nm=(mn==="lda"||mn==="ldx"||mn==="ldy")?"TABLE_INDEX":(mn==="cmp"||mn==="cpx"||mn==="cpy"||mn==="bit")?"TABLE_CMP":"TABLE_ALU";
      push(nm,reg+"←"+kindTxt(regLin[reg])+" 索引 表@"+(b===undefined||b===null?"(zp 运行期)":HX(b))+"（`"+d.text+"`）"); }
    if(mn==="sta"||mn==="stx"||mn==="sty"){
      const lk=mn==="sta"?"A":mn==="stx"?"X":"Y";
      const lin=lk==="A"?aLin:regLin[lk];
      if(lin) push("STORE",kindTxt(lin)+" 写回 `"+d.text+"`"+(inTable(baseOf(d))?"（落回本表）":""));
      /* 被存值的血统断了不等于这条 store 与读数无关：变址寄存器若仍带着读数，
       * 则**目的地址**由读数选出（例 ph$0a25a sta $004a,Y，Y←低 7 位）。首版漏记这一类。 */
      const ireg=regOfMode(md);
      if(ireg&&regLin[ireg]&&regLin[ireg]!==lin) push("STORE_INDEX","地址←"+ireg+"←"+kindTxt(regLin[ireg])
        +" 写回 表@"+(b===undefined||b===null?"(zp 运行期)":HX(b))+"（`"+d.text+"`）"); }
    if(BRANCH.has(mn)&&md==="r"){
      push("BRANCH","标志←"+flagLin+" 分支 `"+d.text+"`");
      /* 注意：pc 是**线性 phys 地址**，可以超过 $ffff（bank≥8 的窗口在 phys≥$10000）。
         * 这里绝不能 &0xffff：那样 tgt 落到 phys$0xxxx，spanEnd(tgt) 与本段不合，
         * 于是 phys≥$10000 的站**跳转腿从来没走过**（P5b65 自查抓到的量具缺陷）。 */
      const tgt=pc+2+(P[pc+1]<128?P[pc+1]:P[pc+1]-256);
      const fCont=pc+d.len;
      const oF=[]; if(depth<DEPTH&&fCont<spanHi) walk({pc:fCont,aLin,regLin:{...regLin},flagLin,budget,depth:depth+1},
        {...st,ph:Math.min(st.ph,fCont)},oF),oF.forEach((x)=>x.leg=x.leg||"f");
      const oT=[]; if(depth<DEPTH&&spanEnd(tgt)===spanHi) walk({pc:tgt,aLin,regLin:{...regLin},flagLin,budget,depth:depth+1},
        {...st,ph:Math.min(st.ph,tgt)},oT),oT.forEach((x)=>x.leg=x.leg||"t");
      forms.push(...oF,...oT); return 0; }
    /* 2) 这条指令怎么改血统／标志来源 */
    if(mn==="and"&&md==="i"&&aLin){ const imm=P[pc+1];
      aLin=(imm===0x7f)?{kind:"LOW7"}:{kind:"MASK",imm}; flagLin="MASK"; push("MASK","and #$"+imm.toString(16)+(imm===0x7f?"（清 bit7 留低 7 位）":"")); }
    else if(mn==="ora"&&md==="i"&&aLin){ const imm=P[pc+1];
      if(imm===0x80){ aLin={kind:"BIT7SET"}; push("SETBIT7","ora #$80（置 bit7 留低 7 位）"); }
      else { push("ALU","ora #$"+imm.toString(16)+"（血统并入常量）"); aLin=null; } flagLin="ALU"; }
    else if(writesA(d)){ push("RELOAD","`"+d.text+"`"+(aLin?"（血统断）":"")); aLin=null;
      flagLin=(mn==="lda"?"LOAD":mn); }
    else if(mn==="iny"||mn==="dey"){ if(regLin.Y) regLin.Y={kind:regLin.Y.kind+(mn==="iny"?"+1":"-1")}; flagLin="DERIVE"; }
    else if(mn==="inx"||mn==="dex"){ if(regLin.X) regLin.X={kind:regLin.X.kind+(mn==="inx"?"+1":"-1")}; flagLin="DERIVE"; }
    else if(mn==="jsr"){ push("OPACITY_CALL","`"+d.text+"`"+(aLin||regLin.X||regLin.Y?"（血统带进 callee）":"")); return 0; }
    else if(mn==="rts"||mn==="rti"||mn==="jmp"){ push("END","`"+d.text+"`"); return 0; }
    else if(mn==="php"||mn==="plp"||mn==="bit"||mn==="cmp"||mn==="cpx"||mn==="cpy"){ flagLin=(mn==="cmp"||mn==="cpy"||mn==="cpx"||mn==="bit")?"CMP":"OTHER"; }
    pc+=d.len; }
  if(budget<=0) forms.push({pc,tag:"BUDGET_STOP",det:"预算 "+BUDGET+" 用尽",leg:""});
  return 1;
}
/* ── 逐站分析＋标签归纳 ───────────────────────────────────────────────────── */
const AT_READ_OK=new Set(["cmp","cpx","cpy","bit","adc","sbc","and","ora","eor"]);
const rows=[]; let decFail=0;
for(const st of ROSTER.stations){
  const d0=SS.dec(st.ph); const forms=[];
  const regLin={X:d0.mn==="ldx"?{kind:"RAW"}:null,Y:d0.mn==="ldy"?{kind:"RAW"}:null};
  let aLin=d0.mn==="lda"?{kind:"RAW"}:null;
  const hex0=[]; for(let q=0;q<d0.len;q++) hex0.push(P[st.ph+q].toString(16).padStart(2,"0"));
  if(st.rmw){ forms.push({pc:st.ph,mn:d0.mn,text:d0.text,bytes:hex0.join(" "),tag:"RMW_INPLACE",det:"就地读-改-写，值不进 A（`"+d0.text+"`）",leg:""}); }
  else if(AT_READ_OK.has(d0.mn)){ forms.push({pc:st.ph,mn:d0.mn,text:d0.text,bytes:hex0.join(" "),tag:"AT_READ",
    det:"读数在读取指令本身里就地参与运算（"+d0.mn+" `"+d0.text+"`）",leg:""});
    if(d0.mn!=="cmp"&&d0.mn!=="cpx"&&d0.mn!=="cpy"&&d0.mn!=="bit") aLin={kind:"COMBINE:"+d0.mn}; }
  if(!st.rmw) walk({pc:st.ph+d0.len,aLin,regLin,flagLin:"READ",budget:BUDGET,depth:0},st,forms);
  const noBytes=forms.filter((f)=>f.bytes===undefined&&f.tag!=="BUDGET_STOP").length;
  if(noBytes) throw new Error("形态记录缺 ROM 字节 "+noBytes+" 条 @"+H5(st.ph)+"（证人层要按字节独立复核）");
  if(forms.some((f)=>f.tag==="DEC_FAIL")) decFail++;
  /* 标签 */
  const of=(t)=>forms.filter((f)=>f.tag===t);
  const labels=[];
  const gb=forms.find((f)=>f.tag==="BRANCH"&&/标志←READ/.test(f.det)&&/^bpl|^bmi/.test(f.mn));
  if(st.rmw) labels.push("RMW_INPLACE");
  if(of("AT_READ").length) labels.push("AT_READ:"+(of("AT_READ")[0].mn));
  if(gb) labels.push("GATE_BIT7:"+gb.mn);
  if(of("MASK").some((f)=>/留低 7 位/.test(f.det))) labels.push("MASK_7F");
  else if(of("MASK").length) labels.push("MASK_OTHER");
  const cLow=forms.filter((f)=>f.tag==="CMP"&&/^LOW7/.test(f.det)), cRaw=forms.filter((f)=>f.tag==="CMP"&&/^RAW/.test(f.det));
  if(cLow.length) labels.push("LOW7_CMP:"+[...new Set(cLow.map((f)=>f.det.split("比对 ")[1]))].join(","));
  if(cRaw.length) labels.push("FULLBYTE_CMP:"+[...new Set(cRaw.map((f)=>f.det.split("比对 ")[1]))].join(","));
  const ti=forms.filter((f)=>f.tag==="TABLE_INDEX"&&/^Y←LOW7|^X←LOW7/.test(f.det));
  const tr=forms.filter((f)=>f.tag==="TABLE_INDEX"&&/^Y←RAW|^X←RAW/.test(f.det));
  if(ti.length) labels.push("LOW7_AS_INDEX:"+[...new Set(ti.map((f)=>f.det.split("表@")[1].split("（")[0]))].join(","));
  else if(tr.length) labels.push("RAW_AS_INDEX:"+[...new Set(tr.map((f)=>f.det.split("表@")[1].split("（")[0]))].join(","));
  const sb=forms.filter((f)=>f.tag==="STORE"&&/落回本表/.test(f.det));
  if(sb.some((f)=>/LOW7/.test(f.det))) labels.push("STORE_BACK_LOW7");
  if(sb.some((f)=>/BIT7SET/.test(f.det))) labels.push("STORE_BACK_BIT7SET");
  if(sb.some((f)=>/^RAW/.test(f.det))) labels.push("STORE_BACK_RAW");
  const so=forms.filter((f)=>f.tag==="STORE"&&!/落回本表/.test(f.det));
  if(so.length) labels.push("STORE_OUT");
  if(of("STORE_INDEX").length) labels.push("STORE_VIA_INDEX");
  if(!labels.length){ const first=forms.find((f)=>["RELOAD","OPACITY_CALL","CARRY","TABLE_INDEX","TABLE_CMP","TABLE_ALU","BIT","ALU","END","BRANCH"].includes(f.tag));
    labels.push(first?(first.tag==="RELOAD"?"DISCARD_BEFORE_USE":first.tag==="OPACITY_CALL"?"CALL_BEFORE_USE":"OTHER:"+first.tag)
      :"NO_FORM_WITHIN_BUDGET"); }
  rows.push({ph:st.ph,log:st.log,bank:st.bank,routine:st.routine,cls:st.cls,text:st.text,rmw:st.rmw,md:st.md,
    abs:st.abs,zp:st.zp,labels,forms});
}
/* ── P5b64 钉档命中列（只读引用；把"静态可能形态"与"四带真执行"并排） ──────── */
const exec={},hits={},b7={};
for(let b=0;b<4;b++){ const pin=JSON.parse(fs.readFileSync(path.join(WD,"evidence/p5b64_reads_core_b"+b+"_pin.json"),"utf8"));
  for(const [k,v] of Object.entries(pin.execByStation||{})){ const ip=k.split(":")[0]; exec[ip]=(exec[ip]||0)+v; }
  for(const [k,v] of Object.entries(pin.hitByStation||{})){ const ip=k.split(":")[0]; hits[ip]=(hits[ip]||0)+v; }
  for(const w of pin.windowReads||[]) if(w.readsBit7>0) for(const [k,v] of Object.entries(w.readerSites||{})){
    const ip=k.split(":")[0]; b7[ip]=(b7[ip]||0)+v; } }
for(const r of rows){ const k=H5(r.ph); r.p5b64={exec:exec[k]||0,hits:hits[k]||0,bit7Hits:b7[k]||0}; }
const hitRows=rows.filter((r)=>r.p5b64.hits>0), b7Rows=rows.filter((r)=>r.p5b64.bit7Hits>0);
const tally=(arr)=>{ const o={}; for(const r of arr) for(const l of r.labels){ const k=l.split(":")[0]; o[k]=(o[k]||0)+1; } return o; };
const labelTally=tally(rows), hitTally=tally(hitRows), b7Tally=tally(b7Rows);
const labelStations={};
for(const r of rows) for(const l of r.labels){ const k=l.split(":")[0]; (labelStations[k]=labelStations[k]||[]).push(H5(r.ph)+"@"+r.routine); }
const out={profile:ROSTER.profile,range:ROSTER.range,slotMax:ROSTER.slotMax,budget:BUDGET,depth:DEPTH,
  counts:{stations:rows.length,rmw:rows.filter((r)=>r.rmw).length,decFail,
    hitStations:hitRows.length,bit7HitStations:b7Rows.length},
  labelTally,labelTallyHitStations:hitTally,labelTallyBit7Stations:b7Tally,labelStations,stations:rows};
fs.writeFileSync(arg("--json",path.join(WD,"evidence/p5b65_c446_forms_core.json")),JSON.stringify(out,null,1));
const mdL=[]; mdL.push("# P5b65 静态层：$"+LO.toString(16)+"..$"+HI.toString(16)+" 读站的取值消费形态\n");
mdL.push("\n口径＝"+ROSTER.profile+" 档 "+ROSTER.range.join("..")+"；段内顺走＋分支两腿；预算 "+BUDGET+" 条／深度 "+DEPTH+"。\n");
mdL.push("\n## 形态标签计数（全部 "+rows.length+" 站／四带真读到本表 "+hitRows.length+" 站／真读到过 bit7=1 "+b7Rows.length+" 站）\n\n| 标签 | 全站 | 命中站 | 读到1站 |\n|---|---|---|---|\n");
for(const k of Object.keys(labelTally).sort())
  mdL.push("| "+k+" | "+labelTally[k]+" | "+(hitTally[k]||0)+" | "+(b7Tally[k]||0)+" |\n");
mdL.push("\n## 四带真读到过本表的站（静态形态 × 真读笔）\n\n| 站 | 例程 | 指令 | 读笔 | 读到1 | 标签 |\n|---|---|---|---|---|---|\n");
for(const r of hitRows) mdL.push("| "+H5(r.ph)+" | "+r.routine+" | `"+r.text+"` | "+r.p5b64.hits+" | "+r.p5b64.bit7Hits+" | "+r.labels.join("<br>")+" |\n");
mdL.push("\n## 逐站形态明细（全部 "+rows.length+" 站；腿标 f＝续行、t＝跳转目标）\n");
for(const r of rows){ mdL.push("\n### "+H5(r.ph)+" `"+r.text+"` @"+r.routine+"（"+r.cls+"；读笔 "+r.p5b64.hits+"／读到 1 "+r.p5b64.bit7Hits+"）\n");
  mdL.push("标签 "+r.labels.join(" + ")+"\n\n```\n");
  for(const f of r.forms) mdL.push("  "+H5(f.pc)+(f.leg?"["+f.leg+"]":"    ")+"  "+((f.mn||"")+"").padEnd(5)+" "+f.tag+(f.det?("  "+f.det):"")+"\n");
  mdL.push("```\n"); }
fs.writeFileSync(arg("--md",path.join(WD,"evidence/p5b65_c446_forms_core.md")),mdL.join(""));
console.log("FORMS stations="+rows.length+" rmw="+out.counts.rmw+" decFail="+decFail
  +" hitStations="+hitRows.length+" bit7HitStations="+b7Rows.length+" labels="+Object.keys(labelTally).length);
console.log("LABELS "+JSON.stringify(labelTally));
console.log("LABELS_HIT "+JSON.stringify(hitTally));
console.log("LABELS_B7 "+JSON.stringify(b7Tally));
