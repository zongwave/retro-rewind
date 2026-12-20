"use strict";
/* P5b147 —— `$04A5` 写手段静态档案（纯静态：读 ROM 重建图＋编译档，零机器启动，不动任何已发表工具）。
 * 问句来源（领域线 P5c79 段④）：ROM 字节上 `INC $04A5` 有 3 处而取证线观测名册只有 2 站（多出 ph$1f349）；
 *   `STA $04A5` 有 5 处、六带无一观测。⇒ 本批把这些"静态可能值"逐条归属到例程/调用者/写入值。
 * 口径：
 *   ph＝文件序物理址（dd2.romdata+codeconst 重建图 subarray(16) 的下标，262144B）；log＝ph&0xffff；
 *   bank＝ph>>14（同 log 可在多 bank 有拷贝＝P5b146 的"同名不同身"陷阱，逐条并报）。
 *   三件代码性判据分开给，不合并成"是代码"一个布尔：
 *     inRange  字节落在 game/gen/dd2.code.ranges.json（编译器发射的代码区间）；
 *     blockAt  落在 translated/blocks.json 某基本块跨度内（块起点＝指令边界，由 ROM→JS 翻译登记）；
 *     align    ★从"某块起点"线性反汇编能正好落在本手段（指令边界正证，种子与步数随行给出）。
 *   别名候选另立一类：基址在窄窗 [$0485,$04A5]（ALIAS_LO＝TARGET-$20）的变址存储/改类（P5b151 勘正后 10 码）
 *     能在 X/Y 取某值时落到 $04A5 ⇒ 与"操作数就是 $04A5"不同类，只登记不并名。
 *     aliasWideCount＝同 10 码全窗 base∈[$03A6,$04A5] 的扫描计数（261），防裸引：261 是扫描计数不是候选上限。
 * 用法：node tools/p147_w4a5_static.js [--out=evidence/p5b147_w4a5_static.json] [--json] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const ST=require("./paramlife_static.js"); const B=ST.prg;
const RANGES=require(path.join(W,"game/gen/dd2.code.ranges.json"));
const BLOCKS=require(path.join(W,"translated/blocks.json"));
const SPEC=fs.readFileSync(path.join(W,"core/cpu/mos6502.js"),"utf8").match(/const SPEC=`([\s\S]*?)`/)[1];
const T=SPEC.split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
/* 模式字母表与执行核同源；★注意本核把 imm 与 (zp,X) 的字母登记为 i/I（与常见约定互换），
 *   本档案只用长度与绝对操作数，分支目标按 rel 现算。*/
const MODE={m:[0],c:[0],I:[1],i:[1],z:[1],X:[1],Y:[1],J:[1],a:[2],A:[2],B:[2],r:[1]};
const MN=T.map(e=>e.slice(0,e.indexOf(",")));
const MD=T.map(e=>e.slice(e.indexOf(",")+1));
function dec(ph){ const md=MD[B[ph]]; const mo=MODE[md];
  if(!mo) throw new Error("mode? "+md+" @ph$"+(ph>>>0).toString(16));
  const len=1+mo[0]; let arg="";
  if(mo[0]===1){ const v=B[ph+1];
    arg=md==="r"?("$"+(((ph+2+(v<128?v:v-256))&0xffff)|0x10000).toString(16).slice(1))
        :("abs"===md?"":(md==="i"?"#$":"$")+v.toString(16)); }
  else if(mo[0]===2){ const v=B[ph+1]|(B[ph+2]<<8); arg="$"+v.toString(16).padStart(4,"0"); }
  const ABS={a:"abs",A:"abs,X",B:"abs,Y",z:"zp",X:"zp,X",Y:"zp,Y",I:"(zp,X)",J:"(zp),Y",r:"rel",m:"imp",c:"imp",i:"imm",i2:"imm"};
  return {len,mn:MN[B[ph]],md,len2:len,abs:(mo[0]===2?(B[ph+1]|(B[ph+2]<<8)):null),
    form:ABS[md]||md,imm:(mo[0]===1&&md==="i"?B[ph+1]:null),
    text:MN[B[ph]]+" "+arg}; }
const phHex=(p)=>"ph$"+(p>>>0).toString(16).padStart(5,"0");
const logHex=(l)=>"$"+(l&0xffff).toString(16).padStart(4,"0");
const logOf=(p)=>(p&0xffff);
/* 块起点索引（ph→块）＋线性边界判据 */
const BKEYS=Object.keys(BLOCKS).map(Number).sort((a,b)=>a-b);
function blockAt(ph){ let lo=null; for(const k of BKEYS){ if(k<=ph) lo=k; else break; }
  return lo===null?null:{start:lo,len:BLOCKS[lo].length,end:lo+BLOCKS[lo].length,inBlock:ph<lo+BLOCKS[lo].length}; }
function alignProof(ph,back=0x100,span=0x120,pick="near"){
  const seeds=[]; for(const k of BKEYS){ if(k<=ph&&k>ph-back) seeds.push(k); }
  seeds.sort((a,b)=>pick==="far"?a-b:b-a);
  for(const s of seeds){ let cur=s,steps=0;
    while(cur<ph&&cur<s+span){ const d=dec(cur); cur+=d.len; steps++; }
    if(cur===ph) return {seedPh:s,seedLog:logHex(s),steps,pick}; }
  return null; }
const rangeOf=(ph)=>{ const r=RANGES.find(([a,b])=>ph>=a&&ph<b); return r?{from:r[0],to:r[1]}:null; };
/* 调用者扫描：全 ROM JSR/JMP 到指定 log 目标；代码性由"该站点自身能对齐到某块起点"判 */
function callersOf(target){ const out=[];
  for(let i=0;i<B.length-2;i++){ const op=B[i]; if(op!==0x20&&op!==0x4c) continue;
    if((B[i+1]|(B[i+2]<<8))!==target) continue;
    out.push({kind:op===0x20?"JSR":"JMP",ph:i,bank:i>>14,log:logOf(i),
      align:!!alignProof(i,0x40,0x60)}); }
  return out; }
/* 同 log 的 bank 拷贝（同名不同身自查） */
function bankCopies(log){ const out=[];
  for(let bank=0;bank<B.length>>14;bank++){ const ph=(bank<<14)|(log&0x3fff); if(ph>=B.length) continue;
    out.push({ph,bank,bytes:B.slice(ph,ph+3).toString("hex")}); }
  return out; }
/* 反汇编窗口：从能对齐的最远块起点线性解到 site＋尾巴 */
function disasmTo(ph,back=0x60,tail=3){ const ap=alignProof(ph,back,0x160,"far"); if(!ap) return null;
  const rows=[]; let cur=ap.seedPh;
  while(cur<=ph+0&&cur<ap.seedPh+0x140){ const d=dec(cur);
    rows.push({ph:cur,log:logOf(cur),text:d.text,form:d.form,abs:d.abs,imm:d.imm,bytes:B.slice(cur,cur+d.len).toString("hex")});
    if(cur===ph) break; cur+=d.len; }
  for(let i=0;i<tail&&cur<B.length-3;i++){ const d=dec(cur);
    rows.push({ph:cur,log:logOf(cur),text:d.text,form:d.form,abs:d.abs,imm:d.imm,bytes:B.slice(cur,cur+d.len).toString("hex"),tail:true});
    cur+=d.len; }
  return {seedPh:ap.seedPh,rows}; }
/* 反汇编一段（从某边界正证的点向前后展开） */
function disasmRange(fromPh,count){ const rows=[]; let cur=fromPh;
  for(let i=0;i<count&&cur<B.length-3;i++){ const d=dec(cur);
    rows.push({ph:cur,log:logOf(cur),text:d.text,form:d.form,abs:d.abs,imm:d.imm,bytes:B.slice(cur,cur+d.len).toString("hex")});
    cur+=d.len; }
  return rows; }
/* 归属：最近的"入口候选"＝距站点 ≤ span 且真有调用者的 log 目标 */
function attribution(siteLog,span=0x80){ const tg=new Map();
  for(let i=0;i<B.length-2;i++){ const op=B[i]; if(op!==0x20&&op!==0x4c) continue;
    const t=B[i+1]|(B[i+2]<<8); if(t<=siteLog&&t>siteLog-span){ const e=tg.get(t)||new Set(); e.add(op===0x20?"JSR":"JMP"); tg.set(t,e); } }
  const cands=[...tg.keys()].sort((a,b)=>b-a).slice(0,5).map(t=>{ const cs=callersOf(t);
    return {entry:logHex(t),entryLog:t,callers:cs.map(c=>({...c,phHex:phHex(c.ph),log:logHex(c.log)})),
      codeCallers:cs.filter(c=>c.align).length,allCallers:cs.length}; });
  return cands; }
/* 写入值静态判定：受限符号行走。种子优先取"包住站点的基本块起点"（值域=同块内路径），
 * 失败再退到最近对齐种子。只认三种事实：LDA #imm 给 A 赋常量；LDA/LDX/LDY #imm 给 Z/N 赋常量；
 * 据此可判定分支的固定走向。改 A 类清空常量；JSR/标志比较类/不可判定分支 ⇒ 放弃定值。 */
function traceFrom(seed,ph){ const KEEP_FLAGS_UNTOUCHED=true;
  const CLOBBER_A=new Set(["adc","and","asl","eor","lsr","ora","rol","ror","sbc","pla","tax","txa","tya","tsx","brk"]);
  const KILL_FLAGS=new Set(["cmp","cpx","cpy","bit","inc","dec","adc","sbc","and","ora","eor","asl","lsr","rol","ror"]);
  const rows=[]; let cur=seed,A=null,Asrc=null,fZ=null,fN=null,takenJumps=0,risk=[];
  for(let guard=0;guard<160&&cur<ph;guard++){ const d=dec(cur);
    rows.push({ph:cur,log:logOf(cur),text:d.text,form:d.form,imm:d.imm});
    const mn=d.mn;
    if(mn==="lda"){ if(d.imm!==null){A=d.imm;Asrc=cur;fZ=d.imm===0;fN=d.imm>0x7f;} else {A=null;fZ=null;fN=null;} }
    else if(mn==="ldx"||mn==="ldy"){ if(d.imm!==null){fZ=d.imm===0;fN=d.imm>0x7f;} else {fZ=null;fN=null;} }
    else { if(CLOBBER_A.has(mn)) {A=null;} if(mn==="txa") A=null;
      if(KILL_FLAGS.has(mn)||CLOBBER_A.has(mn)){fZ=null;fN=null;} }
    if(mn==="jsr") risk.push({ph:cur,text:phHex(cur)+" jsr：子程序可改 A"});
    if(mn==="jmp"||mn==="rti"||mn==="rts"||mn==="brk") return {ok:false,why:"线性路在此断（"+d.text+"@"+phHex(cur)+"）",rows,risk};
    if(d.md==="r"){ const rel=B[cur+1]; const tgt=((cur+2+(rel<128?rel:rel-256))&0x3fff)|(cur&~0x3fff);
      let taken=null; const m={bpl:()=>!fN,bmi:()=>fN,beq:()=>fZ,bne:()=>!fZ};
      if(m[mn]&&fZ!==null&&fN!==null) taken=m[mn]();
      if(taken===null) return {ok:false,why:"分支不可静态判定@"+phHex(cur)+" "+d.text,rows,risk};
      if(taken){ takenJumps++; cur=tgt; if(cur===ph) break; continue; } }
    cur+=d.len; }
  if(cur!==ph) return {ok:false,why:"行走未落到站点",rows,risk};
  if(A===null) return {ok:false,why:"抵达时 A 非常量（最近 LDA 非立即数）",rows,risk};
  const postRisk=risk.filter(r=>r.ph>Asrc).map(r=>r.text);
  const via=rows.filter(r=>r.ph>=Asrc);
  return {ok:true,v:A,loader:phHex(Asrc)+" lda #$"+A.toString(16),throughBranch:takenJumps,
    risk:postRisk,gapClean:postRisk.length===0,viaRows:via}; }
function traceValue(ph){ const tries=[]; const b=blockAt(ph);
  if(b&&b.inBlock) tries.push(b.start);
  const seeds=[]; for(const k of BKEYS){ if(k<=ph&&k>ph-0x80) seeds.push(k); } seeds.sort((a,b)=>b-a);
  for(const s of seeds) if(tries[tries.length-1]!==s) tries.push(s);
  const fails=[];
  for(const seed of tries){ const r=traceFrom(seed,ph);
    if(r.ok) return {seedPh:seed,...r,rows:undefined};
    fails.push({seedPh:seed,why:r.why}); if(fails.length>4) break; }
  return {v:null,why:"所有种子均未定值",attempts:fails}; }
const WP={0x8d:["STA","abs",3],0x8c:["STY","abs",3],0x8e:["STX","abs",3],
  0xee:["INC","abs RMW",3],0xce:["DEC","abs RMW",3],0x0e:["ASL","abs RMW",3],
  0x2e:["ROL","abs RMW",3],0x4e:["LSR","abs RMW",3],0x6e:["ROR","abs RMW",3]};
/* P5b151 勘正：0xb9＝LDA abs,Y 是读，原表误记成 STA abs,Y⇒别名 20 行里 19 行是装载（Bacon P5c81③ 发现，
   我独立复算：直方 19×b9＋1×9e；STA abs,Y＝0x99 原表反而缺席）。修正类＝存储/改类：
   STA abs,X/Y、STX abs,Y、STY abs,X＋RMW abs,X（ASL/ROL/LSR/ROR/DEC/INC，abs 版在 WP 已普查）。 */
const IP={0x99:["STA","abs,Y"],0x9d:["STA","abs,X"],0x9e:["STX","abs,Y"],0x9c:["STY","abs,X"],
  0x1e:["ASL","abs,X RMW"],0x3e:["ROL","abs,X RMW"],0x5e:["LSR","abs,X RMW"],0x7e:["ROR","abs,X RMW"],
  0xde:["DEC","abs,X RMW"],0xfe:["INC","abs,X RMW"]};
const TARGET=0x04a5, ALIAS_LO=0x04a5-0x20;

const sites=[],alias=[];let aliasWide=0;
for(let i=0;i<B.length-2;i++){ const op=B[i];
  if(WP[op]&&(B[i+1]|(B[i+2]<<8))===TARGET){
    const mn=WP[op][0];
    sites.push({ph:i,phHex:phHex(i),bank:i>>14,log:logOf(i),logHex:logHex(i),op:"$"+op.toString(16),
      mn,kind:WP[op][1],bytes:B.slice(i,i+3).toString("hex"),
      inRange:!!rangeOf(i),range:rangeOf(i),block:blockAt(i),align:alignProof(i),
      copies:bankCopies(logOf(i)),
      staticValue:mn==="STA"?traceValue(i):null,
      beyondLastBlock:(()=>{const b=blockAt(i);return b?(b.inBlock?0:i-b.end):null;})(),
      disasmTail:mn==="STA"?disasmTo(i,0x20,2):null,
      attrib:attribution(logOf(i))});
  }
  if(IP[op]){ const base=B[i+1]|(B[i+2]<<8);
    if(base<=TARGET&&base>=TARGET-0xff) aliasWide++;
    if(base>=ALIAS_LO&&base<=TARGET) alias.push({ph:i,phHex:phHex(i),bank:i>>14,log:logOf(i),
      logHex:logHex(i),mn:IP[op][0],form:IP[op][1],base:"$"+base.toString(16).padStart(4,"0"),
      reach:(TARGET-base).toString(16),inRange:!!rangeOf(i),align:alignProof(i)}); } }
/* 已知两站（正对照）必须仍在名册内 */
const MUST=[0x1edef,0x1f434];
for(const m of MUST) if(!sites.find(s=>s.ph===m)) throw new Error("正对照缺席：站点名册不含 "+phHex(m));
const out={schema:"dd2-w4a5-static/v1",target:logHex(TARGET),
  note:"log＝ph&0xffff；bank＝ph>>14；三件代码性判据（inRange/block/align）分开给，不并布尔",
  censusTotal:sites.length,sites,aliasCandidates:alias,aliasWideCount:aliasWide,
  knownPositiveControls:MUST.map(phHex),
  opcodeSet:Object.entries(WP).map(([k,v])=>v[0]+" "+v[1]).sort()};
const argv=process.argv.slice(2);
const OUT=(argv.find(a=>a.startsWith("--out="))||"--out=evidence/p5b147_w4a5_static.json").slice(6);
fs.writeFileSync(path.isAbsolute(OUT)?OUT:path.join(W,OUT),JSON.stringify(out,null,1));
console.log("普查＝"+sites.length+" 手段（操作数＝$04A5 的绝对写）；别名候选＝"+alias.length+"（全窗扫描计数 "+aliasWide+"）");
for(const s of sites) console.log(`  ${s.phHex} bank${s.bank} log${s.logHex} ${s.mn.padEnd(3)} inRange=${s.inRange?1:0} align=${s.align?("ph$"+s.align.seedPh.toString(16)+"×"+s.align.steps+"步"):"未正证"} 写入值=${s.staticValue?(s.staticValue.v===null?"?":("$"+s.staticValue.v.toString(16)+(s.staticValue.gapClean?"(直证)":"(有前驱风险)"))):"—"} 入口候选=${s.attrib.map(a=>a.entry+"("+a.codeCallers+"/"+a.allCallers+")").join(" ")}`);
for(const a of alias) console.log(`  别名 ${a.phHex} bank${a.bank} log${a.logHex} ${a.mn} ${a.form} base${a.base} 需 X/Y=$${a.reach} inRange=${a.inRange?1:0}`);
console.log("写出 "+OUT);
