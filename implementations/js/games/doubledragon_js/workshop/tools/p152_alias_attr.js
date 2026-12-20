/* p152_alias_attr.js — P5b152：窄窗别名 8 站逐站归属登记（零规则：不命名 R-MOVE-2/3、不接 tick()、js 只读 golden）
 * 输入：evidence/p5b147_w4a5_static.json aliasCandidates（8 站，sha 见 out.source）
 *       ＋p5b147_run_$BAND.jsonl 九带（tail.census ph＝指令执行后 PC；w_ 钩行 ph＝指令起始）
 *       ＋gen/dd2.code.ranges.json＋translated/blocks.json（翻译器声明面，与 p147 同尺）
 * 输出：evidence/p5b152_alias_attr.json
 * 判据（三条独立证据链，各记各的，不互相背书）：
 *   A 声明面：站点是否在翻译器代码区间内（inRange/range）
 *   B 对齐面：能否从基本块起点线性对齐到站点（blocks＋反汇编核，与 p147 alignProof 同尺）
 *   C 动态面：九带总线 census（onEnd ph）与钩位是否出现该站 ⇒ 零命中＝未观测，≠不可能
 *     （P5b154 勘正：pinfail 属到达通道且结构上接不到别名站，不给 C 链加第二条腿）
 * 索引寄存器射程：Y/X 需恰为 reach 才命中 $04A5；只登记站点前可见的装载行，不裁值域。 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const ST=require("./paramlife_static.js"); const B=ST.prg;
const RANGES=require(path.join(W,"game/gen/dd2.code.ranges.json"));
const BLOCKS=require(path.join(W,"translated/blocks.json"));
const BKEYS=Object.keys(BLOCKS).map(Number).sort((a,b)=>a-b);
const logOf=(ph)=>ph&0xffff;
const logHex=(v)=>"$"+(v&0xffff).toString(16).padStart(4,"0");
const phHex=(v)=>"ph$"+v.toString(16);
const dec=ST.dec;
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
function callersOf(target){ const out=[];
  for(let i=0;i<B.length-2;i++){ const op=B[i]; if(op!==0x20&&op!==0x4c) continue;
    if((B[i+1]|(B[i+2]<<8))!==target) continue;
    out.push({kind:op===0x20?"JSR":"JMP",ph:i,bank:i>>14,log:logOf(i),align:!!alignProof(i,0x40,0x60)}); }
  return out; }
function disasmTo(ph,back=0x60,tail=4){ const ap=alignProof(ph,back,0x160,"far"); if(!ap) return null;
  const rows=[]; let cur=ap.seedPh;
  while(cur<=ph&&cur<ap.seedPh+0x140){ const d=dec(cur);
    rows.push({ph:cur,log:logHex(cur),text:d.text.trim(),form:d.form,bytes:B.slice(cur,cur+d.len).toString("hex"),site:cur===ph});
    if(cur===ph) break; cur+=d.len; }
  for(let i=0;i<tail&&cur<B.length-3;i++){ const d=dec(cur);
    rows.push({ph:cur,log:logHex(cur),text:d.text.trim(),form:d.form,bytes:B.slice(cur,cur+d.len).toString("hex"),tail:true});
    cur+=d.len; }
  return {seedPh:ap.seedPh,rows}; }
const EV=p=>path.join(W,"evidence",p);
const BANDS=["play1","l12","advL4","boss","fuzzL","menu","pause","over","script"];
const srcFile=EV("p5b147_w4a5_static.json");
const src=JSON.parse(fs.readFileSync(srcFile));
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(srcFile)).digest("hex");
const dyn={};
for(const b of BANDS){ const f=EV(`p5b147_run_${b}.jsonl`);
  if(!fs.existsSync(f)){dyn[b]=null;continue;}
  const lines=fs.readFileSync(f,"utf8").trim().split("\n").map(JSON.parse);
  const tail=lines.find(l=>l.t==="tail");
  dyn[b]={census:(tail&&tail.census||[]).map(c=>({ph:String(c.ph),n:c.n,back:(c.back||[]).map(x=>String(x.c))})),
          hooks:[...new Set(lines.filter(l=>l.t&&l.t.startsWith("w_")).map(l=>String(l.ph)))],
          /* P5b154 勘正：pinfail 键＝名册站到达 log（起始 log+3 的 16 位 pc），bankHist 键＝cpu.physOf(pc) 的 24 位物理址。
             旧字段把它当「站点 PC 未定住的写桶」并按起始 log 比较＝字段与尺度两处都错；见 evidence/p5b154_pinfail_semantics.md */
          pinfailLogs:Object.keys(tail&&tail.pinfail||{}).map(k=>{const e=tail.pinfail[k];
            return {k,n:e.n,arrivalLog:parseInt(k.replace("pinfail:",""),16),physKeys:Object.keys(e.bankHist||{})};}),
          w4a5Total:tail?tail.w4a5Total:null};}
/* 正对照（防死 join）：非空 census 的带里，至少一条 back.c 落在 9 个已知直写站 ⇒ 连接格式有效 */
const ROSTER=JSON.parse(require("fs").readFileSync(EV("p5b147_w4a5_static.json"))).sites.map(x=>Number(x.ph).toString(16));
for(const b of BANDS){ if(!dyn[b]||!dyn[b].census.length) continue;
  const hit=dyn[b].census.some(c=>c.back.some(x=>ROSTER.includes(x)));
  if(!hit) throw new Error("dead-join 正对照失败："+b+" 带 census 无一条 back.c 命中已知直写站⇒连接口径失效，先修工具再引用零命中"); }
const PINFAIL_ARR=new Set(); for(const b of BANDS) if(dyn[b]) for(const p of dyn[b].pinfailLogs) PINFAIL_ARR.add(p.arrivalLog);
const IDX=/^(ldy|ldx|tay|tax|dey|dex|iny|inx|pla|lsr|asl|ror|rol)\b/;
const out={schema:"dd2-alias-attr/v1",generatedBy:"tools/p152_alias_attr.js",
  source:{file:"p5b147_w4a5_static.json",sha256:srcSha},
  calibers:{log:"ph&0xffff",bank:"ph>>14",censusPh:"指令执行后 PC（onEnd）",hookPh:"指令起始 ph.toString(16)",
    inRange:"gen/dd2.code.ranges.json 翻译器声明区间",alignProof:"translated/blocks.json 块起点线性对齐（p147 同尺）"},
  bands:BANDS,rosterPh:ROSTER,
  pinfailArrivalLogsAcrossBands:[...PINFAIL_ARR].sort((a,b)=>a-b).map(l=>"$"+l.toString(16)),
  pinfailCaliberFix:"P5b154：pinfail＝到达通道的假到达计数（键＝名册站到达 log），不是 $04A5 写桶；"
    +"别名站 onEnd log 与九个名册到达 log 交集＝空⇒钩通道结构上接不到别名写⇒零命中只由 census（bus.write）单通道承重"};
out.sites=src.aliasCandidates.map(r=>{
  const ph=Number(r.ph); const d=dec(ph); const len=d.len;
  const onEnd=(ph+len).toString(16);
  const reach=(typeof r.reach==="number"?r.reach:parseInt(String(r.reach),16));
  const perBand={};
  for(const b of BANDS){ if(!dyn[b]){perBand[b]=null;continue;}
    perBand[b]={censusHits:dyn[b].census.filter(x=>x.back.includes(ph.toString(16))||x.ph===onEnd).reduce((a,x)=>a+(x.n||0),0),
                hookFalseArrivalLogHit:dyn[b].pinfailLogs.some(x=>x.arrivalLog===parseInt(onEnd,16)),
                hookInstalled:dyn[b].hooks.includes(ph.toString(16))};}
  let ctx=disasmTo(ph); let ctxKind=ctx?"blockAligned":"none";
  if(!ctx){ const rows=[]; let cur=ph-0x12;
    for(let i=0;i<12&&cur<B.length-3;i++){ const d0=ST.dec(cur);
      rows.push({ph:cur,log:logHex(cur),text:d0.text.trim(),bytes:B.slice(cur,cur+d0.len).toString("hex"),site:cur===ph}); cur+=d0.len;}
    ctx={seedPh:ph-0x12,rows}; ctxKind="freeLinear（对齐未证，仅形状参考）"; }
  const before=ctx?ctx.rows.filter(x=>!x.site&&!x.tail):[];
  const idxSrc=before.filter(x=>IDX.test(x.text)).slice(-4);
  const cls=!r.inRange?"A外：翻译器声明区间外（数据性字节巧合候选）"
    :(alignProof(ph,0x60,0x160,"far")||alignProof(ph))?"B内：区间内＋块对齐成立（代码块内静态候选）"
    :"B半：区间内但无块对齐证明（翻译器未见此边界）";
  return {phHex:r.phHex,bank:r.bank,logHex:r.logHex,mn:r.mn,form:r.form,base:r.base,reachHex:"$"+reach.toString(16),
    insnLen:len,onEndPh:onEnd,inRange:!!r.inRange,range:rangeOf(ph),block:blockAt(ph),
    alignProof:alignProof(ph,0x60,0x160,"far"),callersOfSelf:callersOf(logOf(ph)).map(c=>({...c,phHex:phHex(c.ph),log:logHex(c.log)})).slice(0,8),
    context:ctx,indexRegLoads:before.length?idxSrc:[],contextKind:ctxKind,perBand,classification:cls};});
fs.writeFileSync(EV("p5b152_alias_attr.json"),JSON.stringify(out,null,1)+"\n");
for(const s of out.sites){
  const tot=Object.values(s.perBand).reduce((a,v)=>a+(v?v.censusHits:0),0);
  const hooks=Object.values(s.perBand).filter(v=>v&&v.hookInstalled).length;
  console.log(`${s.phHex} bank${s.bank} ${s.mn} ${s.form} base=${s.base} reach=${s.reachHex} inRange=${s.inRange} align=${s.alignProof?s.alignProof.seedLog+"("+s.alignProof.steps+")":"-"} 九带census=${tot} 钩=${hooks} ⇒ ${s.classification}`);
  for(const row of (s.context?s.context.rows:[])) console.log(`    ${row.log} ${row.bytes.padEnd(8)} ${row.text}${row.site?" <=SITE":""}${row.tail?" (tail)":""}`);
}
console.log("written:",EV("p5b152_alias_attr.json"));
