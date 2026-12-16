"use strict";
/* P5b108 cmp 站第 0 层上游名册件（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 区零改动零 stage）
 * 读 p108 现产流，过闸 G1..G7 出**名册件**：逐站分类计数＋第 0 层调用点归属＋跳板互校＋槽侧写＋sum。
 * 分类全部在本件现算（流只装 raw）：
 *   low        r1 < $8000
 *   iowin      $C000..$DFFF
 *   nomap      r1p 缺失（窗映射不出）
 *   jsr        $8000..$BFFF 且 ph(r1p-3) 现解＝jsr ⇒ 归属该调用站点
 *   notjsr:mn  同窗但现解不是 jsr（＝第 0 层不是返回址；p5b10 假返回址陷阱的正身）
 *   undec      操作码不在本机 SPEC 表
 *   wrap:<名>  $E000..$FFFF 且 ph(r1p-3) 落静态例程段（该区运行时字节读不出真码⇒只走段表）
 *   wrap-unowned 同窗但段表无归属
 * 闸门：
 *   G1 来源钉：p105 件 sha／带子 sha／ROM md5／idiom 源 sha／例程段表行数；逐行 i 连续；站集⇄p105 cls=cmp 站集
 *   G2 ROM 现解：站表装载/消费/立即数/分支复解；jsr 类调用点字节复解；调用点例程归属齐
 *   G3 计数恒等：每站 Σ分类＝cN＝事件行数＝Σ站；spV/rx/callsites/wrap 各 Σ＝cN＝分类和；r1p⇄r1 窗结构一致
 *   G4 JSR 目标在快照 bank 下的 phys 四类归属（本站窄段内/更宽的 enclosing 例程入口/异例程/段表无归属），
 *       四类合计＝jsr 类逐站与全局皆须相等；跳板互校＝wrap 类例程名⇄动态 shimLast 同异计数（读数，不作等式闸）
 *   G5 外部证人：逐站 cN⇄p107 入库件；ph$08011 第 0 层⇄p5b10 已发表 ret$fc4e（正对照）
 *   G6 汇总自洽：Σ站＝sum；evSha⇄重放
 *   G7 答案钉 PINS：逐带八字段——首跑 --pinfill 回填后必须逐字命中
 * 用法: node tools/p108_cmpup_channel.js --selfcheck
 *       node tools/p108_cmpup_channel.js --from /tmp/p108/A.jsonl --out /tmp/p108/chan.jsonl [--pinfill] */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const fail=(t,msg)=>{ console.log("FAIL "+t+"："+(Array.isArray(msg)?msg.join("\n  "):msg)); process.exit(2); };
const ROMMD5="b83eaf48d6047101ad604c830ba44e3a";
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
if(T.length!==256) fail("G0","SPEC 条目 "+T.length+"≠256");
const MN=T.map(e=>e.slice(0,e.indexOf(","))),MD=T.map(e=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const ROMBUF=require("./rom_image.js").readRom([]);
if(crypto.createHash("md5").update(ROMBUF).digest("hex")!==ROMMD5) fail("G0","ROM md5 ≠ 钉 "+ROMMD5);
const P=Buffer.from(ROMBUF).subarray(16);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const r1pblk7=(ph)=>((ph>>13)&7)===7;
/* 快照 bank 下的目标物理址：窗口奇偶由目标逻辑址定，bank 高位由 r1p 定（同 bank 前提＝mapOk 腿已核） */
/* P5b109 勘正：旧式 (r1p>>14)&3 在 phys≥$10000（块号≥8）时高位回绕，把目标块算低 8 块；
   16KB 窗口基址＝(r1p>>>14)<<14，目标 logical-$8000 即窗内偏移（与 p2log 奇偶配对一致）。 */
const tgtPhys=(r1p,tgt)=>(((r1p>>>14)<<14)+(tgt-0x8000));
const spanHas=(spans,ph)=>spans.some(([lo,hi])=>ph>=lo&&ph<hi);
const p2log=(ph)=>{const b=ph>>13,o=ph&0x1FFF;return (b&1)?0xA000+o:0x8000+o;};
function decAt(ph){ if(ph<0||ph>=P.length) return {mn:null,md:null}; const op=P[ph],md=MD[op];
  if(LEN[md]===undefined) return {mn:"undec",md:"undec",len:1};
  const o=P[ph+1]||0, ab=((P[ph+2]||0)<<8)|o; const d={mn:MN[op],md,len:LEN[md],imm:o,abs:ab};
  if(md==="r") d.target=ph+2+((o^0x80)-0x80); return d; }
const SS=require("./selector_static.js");
const p105Path=(tb)=>path.join(W,"evidence/p105_bf_downstream_"+tb+".jsonl");
function idiomSha(){ const d=path.join(W,"..","idiom");
  const h=crypto.createHash("sha256");
  for(const f of fs.readdirSync(d).filter((x)=>/\.js$/.test(x)).sort()){ h.update(f+"\0"); h.update(fs.readFileSync(path.join(d,f))); }
  return h.digest("hex"); }
const hv=(mp)=>[...mp.entries()].sort((a,b)=>(b[1]-a[1])||(a[0]<b[0]?-1:1)).slice(0,12);
const PINS={
  "tape_fuzz_long":'[26,11612,11612,{"narrow":6874,"enc":0,"other":156,"norout":0},651,1127,"a26a7fa8978412e7"]',
  "tape_advL4":'[28,16085,16085,{"narrow":10319,"enc":0,"other":189,"norout":0},936,1922,"3615a94a8f3025a9"]',
  "tape_play1":'[23,20829,20829,{"narrow":12957,"enc":0,"other":21,"norout":0},887,2145,"308fcf4f9e82d621"]',
};
if(HAS("--selfcheck")){
  for(const tb of ["tape_fuzz_long","tape_advL4","tape_play1"]){
    const f=path.join(W,"evidence/p108_cmpup_channel_"+tb+".jsonl");
    if(!fs.existsSync(f)) fail("selfcheck","入库件缺："+f);
    const rows=fs.readFileSync(f,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
    const s=rows.find((r)=>r.t==="sum"), st=rows.filter((r)=>r.t==="st");
    if(!s||!st.length) fail("selfcheck",tb+" 件无 sum/站行");
    if(s.nSt!==st.length) fail("selfcheck",tb+" nSt "+s.nSt+" ≠ 站行 "+st.length);
    console.log("PASS "+tb+" 件自洽：站 "+st.length+" 事件 "+s.ev+" 分类和 "+s.clsSum); }
  console.log("PASS 自检：三带入库件在＋自洽；ROM md5 钉 "+ROMMD5);
  process.exit(0); }
const FROM=arg("--from",""),OUT=arg("--out","");
if(!FROM||!OUT) fail("用法","必须给 --from 流 --out 件");
const rows=fs.readFileSync(FROM,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
const meta=rows[0];
if(meta.t!=="meta"||meta.schema!=="dd2-cmpup/v1") fail("G1","schema 不符："+meta.schema);
const TAPE=meta.tape;
for(const k of ["p105srcSha","srcSha","romMd5","budget","stations","shims","shimCount","idiomSrcSha","nRout"])
  if(meta[k]===undefined) fail("G1","meta 缺字段 "+k);
if(meta.romMd5!==ROMMD5) fail("G1","流 meta romMd5 ≠ 钉");
const tp=path.join(W,"tapes/"+TAPE+".json");
if(crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex")!==meta.srcSha) fail("G1","带子 sha ≠ meta.srcSha");
if(crypto.createHash("sha256").update(fs.readFileSync(p105Path(TAPE))).digest("hex")!==meta.p105srcSha) fail("G1","p105 件 sha ≠ meta.p105srcSha");
if(idiomSha()!==meta.idiomSrcSha) fail("G1","idiom 源 sha ≠ meta.idiomSrcSha（段表已漂移）");
/* 段表：流内转储＝本件与 python 复算的共享输入；nRout⇄SS.routines.length 互校 */
const RT=rows.find((r)=>r.t==="rout");
if(!RT||!Array.isArray(RT.tbl)) fail("G1","流缺 rout 段表行");
if(RT.tbl.length!==meta.nRout||RT.tbl.length!==SS.routines.length) fail("G1","段表行数 "+RT.tbl.length+" ≠ meta "+meta.nRout+"／静态表 "+SS.routines.length);
const ownerOf=(ph)=>{ let best=null;
  for(const [name,entry,spans] of RT.tbl) for(const [lo,hi] of spans)
    if(ph>=lo&&ph<hi&&(!best||(hi-lo)<best.w)) best={name,entry,spans,w:hi-lo};
  return best; };
/* G1：站集⇄p105；逐行 i 连续 */
const EV=rows.filter((r)=>r.t==="c"), SROWS=rows.filter((r)=>r.t==="st"), SUM=rows.find((r)=>r.t==="sum");
const p105=p105Path(TAPE), p105Cmp=fs.readFileSync(p105,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x))
  .filter((r)=>r.t==="st"&&r.cls==="cmp");
const P105BY=new Map(p105Cmp.map((r)=>[r.ip,r]));
if(SROWS.length!==p105Cmp.length) fail("G1","站行数 "+SROWS.length+" ≠ p105 cmp 站 "+p105Cmp.length);
{ const a=new Set(SROWS.map((r)=>r.ip)), b=new Set(p105Cmp.map((r)=>r.ip));
  const miss=[...b].filter((x)=>!a.has(x)), extra=[...a].filter((x)=>!b.has(x));
  if(miss.length||extra.length) fail("G1","站集失配 缺 "+miss.join(",")+" 多 "+extra.join(",")); }
let lastI=0; for(const e of EV){ if(e.i!==++lastI) fail("G1","事件序号断档 @"+e.i); }
/* G2 站静态腿＋逐站聚合 */
const STN=new Map();
for(const r of SROWS){
  const ip=parseInt(r.ip.slice(3),16), d0=decAt(ip);
  if(d0.mn!==r.mn||d0.md!==r.md) fail("G2",r.ip+" 装载现解 "+d0.mn+"/"+d0.md+" ≠ 流 "+r.mn+"/"+r.md);
  const cmpPh=ip+d0.len; if(hex5(cmpPh)!==r.cmpPh) fail("G2",r.ip+" cmpPh 现算 "+hex5(cmpPh)+" ≠ 流 "+r.cmpPh);
  const dc=decAt(cmpPh); if(dc.md!=="i") fail("G2",hex5(cmpPh)+" 消费位非立即数模式");
  const brPh=cmpPh+dc.len; if(hex5(brPh)!==r.brPh) fail("G2",r.ip+" 分支位现算 "+hex5(brPh)+" ≠ 流 "+r.brPh);
  const w105=P105BY.get(r.ip);
  if(!w105) fail("G2",r.ip+" 不在 p105 cmp 站名册");
  if(decAt(brPh).target!==parseInt(w105.branch.split("→")[1].replace(/^ph\$/,""),16)) fail("G2",r.ip+" 分支目标现算 "+hex5(decAt(brPh).target)+" ⇄p105 "+w105.branch+" 失配");
  if(w105.rout!==r.rout) fail("G2",r.ip+" 例程归属 ⇄p105 失配 "+r.rout+" ≠ "+w105.rout);
  if(w105.n!==r.nP105) fail("G2",r.ip+" nP105 "+r.nP105+" ≠ p105 n "+w105.n);
  const own=ownerOf(cmpPh); if(!own) fail("G2",r.ip+" 例程段归属缺失");
  if(own.name!==r.rout) fail("G2",r.ip+" 例程归属 "+own.name+" ≠ 流 "+r.rout);
  STN.set(r.ip,{r,own,cN:r.cN,cls:new Map(),cs:new Map(),wp:new Map(),spV:new Map(),rx:new Map(),
    s19:new Map(),s43:new Map(),s6c:new Map(),s3c:new Map(),r1V:new Map(),shim:new Map(),callers:new Map(),
    tgtNarrow:0,tgtEnc:0,tgtOther:0,tgtNoRout:0,badMap:0,slEq:0,slDiff:0,spSet:new Set()});
}
const bump=(mp,k)=>mp.set(k,(mp.get(k)||0)+1);
const h=(()=>{const x=crypto.createHash("sha256");x.update(EV.map((e)=>JSON.stringify(e)).join("\n"));return x;})();
for(const e of EV){
  const s=STN.get(e.ip); if(!s) fail("G3","事件站 "+e.ip+" 不在站表");
  s.nEv=(s.nEv||0)+1;
  bump(s.spV,e.sp); bump(s.rx,e.rx); bump(s.s19,e.s19); bump(s.s43,e.s43);
  bump(s.s6c,e.s6c); bump(s.s3c,e.s3c); bump(s.r1V,e.r1); bump(s.shim,String(e.shimLast));
  /* r1p⇄r1 窗结构一致：$8000/$A000 窗奇偶须同；$E000-$FFFF 须落 phys 块尾块 */
  let cls;
  if(e.r1>=0x100&&e.r1<0x200) cls="stkwin";                 // 第 0 层落在栈页＝不是代码返回址
  else if(e.r1<0x8000) cls="below8k";
  else if(e.r1>=0xc000&&e.r1<=0xdfff) cls="iowin";
  else if(e.r1p===null||e.r1p===undefined) cls="nomap";
  else{ const blk=(e.r1p>>13)&7, lgw=e.r1>=0xe000?7:((e.r1&0x2000)?1:0);
    const rt=(lgw===7)?(((r1pblk7(e.r1p))&&((e.r1p&0x1fff)===(e.r1&0x1fff)))):(p2log(e.r1p)===e.r1);
    const blkOk=(lgw===7)?(blk===7):((blk&1)===(lgw&1)&&blk<6);
    if(!rt){ s.badMap++; cls="mapmis"; }                     // 快照 bank 映不回 r1＝同 bank 前提不成立
    else if(!blkOk){ s.badMap++; cls="badmap"; }
    else if(e.r1>=0xe000){ const o=ownerOf(e.r1p-2);
      if(!o) cls="wrap-unowned";
      else { cls="wrap:"+o.name; bump(s.wp,cls+"@"+hex4(e.r1));
        const sm=(meta.shims.find((x)=>x.rout===o.name)||{}).lg||null;
        if(sm===e.shimLast) s.slEq++; else s.slDiff++; } }
    else { const d=decAt(e.r1p-2);
      if(d.mn==="undec"||d.mn===null) cls="undec";
      else if(d.mn!=="jsr") cls="notjsr:"+d.mn;
      else { const tgt=d.abs&0xffff, sitePh=e.r1p-2, cr=ownerOf(sitePh);
        bump(s.cs,hex5(sitePh)+"→"+hex4(tgt)+(cr?"@"+cr.name:"@-"));
        cls="jsr";
        const tph=tgtPhys(e.r1p,tgt), stPh=parseInt(s.r.ip.slice(3),16);
        const tr=ownerOf(tph);
        const enc=RT.tbl.some(([, , sp])=>sp.some(([lo,hi])=>lo===tph&&stPh>=lo&&stPh<hi));
        if(spanHas(s.own.spans,tph)) s.tgtNarrow++;
        else if(enc) s.tgtEnc++;
        else if(tr) s.tgtOther++;
        else s.tgtNoRout++;
        const key=hex5(sitePh)+"→"+hex4(tgt)+(tr?"@"+tr.name:"@-")+(cr?"<-"+cr.name:"<-");
        bump(s.callers,key); } } }
  bump(s.cls,cls); }
/* G3 恒等＋G4 现算 ⇄ 件行 */
const clsTot=new Map(); let evTot=0,clsSum=0,tg={narrow:0,enc:0,other:0,norout:0},badMap=0,slEq=0,slDiff=0;
const out=[meta,RT];
for(const {r,...s} of [...STN.values()].map((x)=>({r:x.r,...x}))){
  const cEv=s.nEv||0, cCls=[...s.cls.values()].reduce((a,b)=>a+b,0);
  if(cEv!==r.cN) fail("G3",r.ip+" 事件行 "+cEv+" ≠ 站行 cN "+r.cN);
  if(cCls!==cEv) fail("G3",r.ip+" 分类和 "+cCls+" ≠ 事件 "+cEv);
  for(const [mp,nm] of [[s.spV,"spV"],[s.rx,"rx"],[s.s19,"s19"],[s.s43,"s43"],[s.s6c,"s6c"],[s.s3c,"s3c"],[s.r1V,"r1"]])
    { const t=[...mp.values()].reduce((a,b)=>a+b,0); if(t!==cEv) fail("G3",r.ip+" "+nm+" 和 "+t+" ≠ cN "+cEv); }
  const jsrN=(s.cls.get("jsr")||0), csN=[...s.cs.values()].reduce((a,b)=>a+b,0);
  if(csN!==jsrN) fail("G3",r.ip+" 调用点和 "+csN+" ≠ jsr 类 "+jsrN);
  const wpN=[...s.wp.values()].reduce((a,b)=>a+b,0), wrCls=[...s.cls.entries()].filter(([k])=>k.startsWith("wrap")).reduce((a,b)=>a+b[1],0);
  if(wpN!==wrCls) fail("G3",r.ip+" wrap 归属和 "+wpN+" ≠ wrap 类 "+wrCls);
  if(s.badMap) fail("G3",r.ip+" r1p⇄r1 窗结构失配 "+s.badMap+" 笔");
  evTot+=cEv; clsSum+=cCls; tg.narrow+=s.tgtNarrow; tg.enc+=s.tgtEnc; tg.other+=s.tgtOther; tg.norout+=s.tgtNoRout; slEq+=s.slEq; slDiff+=s.slDiff;
  for(const [k,v] of s.cls) clsTot.set(k,(clsTot.get(k)||0)+v);   // 勘正：bump() 只加 1，按 v 累加才不是「站数」
  out.push({t:"st",ip:r.ip,cmp:r.cmp,mn:r.mn,md:r.md,rout:r.rout,cN:r.cN,cls:[...s.cls.entries()].sort((a,b)=>b[1]-a[1]),
    spV:hv(s.spV),r1V:hv(s.r1V),cs:hv(s.cs,8),shim:hv(s.shim,8),
    rx:hv(s.rx),s19:hv(s.s19),s43:hv(s.s43),s6c:hv(s.s6c),s3c:hv(s.s3c),
    tgtNarrow:s.tgtNarrow,tgtEnc:s.tgtEnc,tgtOther:s.tgtOther,tgtNoRout:s.tgtNoRout,slEq:s.slEq,slDiff:s.slDiff,
    callers:hv(s.callers,10)}); }
/* G5 外部证人 */
const pc=(W_)=>path.join(W,"evidence/"+W_);
let p107Txt="SKIP";
{ const f=pc("p107_cmpbr_channel_"+TAPE+".jsonl");
  if(fs.existsSync(f)){ const r7=fs.readFileSync(f,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x))
      .filter((r)=>r.t==="st");
    const m7=new Map(r7.map((r)=>[r.ip,r.cN])); const bad=[];
    for(const s of STN.values()) if(m7.get(s.r.ip)!==s.r.cN) bad.push(s.r.ip+" "+s.r.cN+"≠p107 "+m7.get(s.r.ip));
    if(bad.length) fail("G5","逐站 cN ⇄p107 失配："+bad.join(", "));
    p107Txt="PASS("+r7.length+" 站)"; } }
let pcCtrl="MISS";
{ const bad=[]; for(const s of STN.values()) if(s.r.ip==="ph$08011"){
    for(const [v,n] of s.r1V) if(v!==0xfc4e) bad.push("r1 "+hex4(v)+"×"+n);
    if(s.cN===0) bad.push("带内无命中"); }
  pcCtrl=bad.length?("FAIL:"+bad.join(",")):"PASS";
  if(bad.length) fail("G5","正对照 ph$08011（p5b10 已发表第 0 层唯一 ret$fc4e）不成立："+bad.join(", ")); }
{ let sum=0; for(const s of STN.values()){ const t=s.tgtNarrow+s.tgtEnc+s.tgtOther+s.tgtNoRout;
    if(t!==(s.cls.get("jsr")||0)) fail("G4",s.r.ip+" 目标四类合计 "+t+" ≠ jsr 类 "+(s.cls.get("jsr")||0)); sum+=t; }
  if(sum!==(clsTot.get("jsr")||0)) fail("G4","目标四类总和 "+sum+" ≠ jsr 总数 "+(clsTot.get("jsr")||0)); }
/* G6 汇总 */
if(!SUM) fail("G6","流缺 sum 行");
if(SUM.ev!==evTot) fail("G6","sum.ev "+SUM.ev+" ≠ 事件 "+evTot);
if(SUM.cN!==evTot) fail("G6","sum.cN "+SUM.cN+" ≠ 事件 "+evTot);
const evSha=h.digest("hex");
if(SUM.evSha&&SUM.evSha.slice(0,16)!==evSha.slice(0,16)) fail("G6","evSha 重放 "+evSha.slice(0,16)+" ≠ 流 "+SUM.evSha.slice(0,16));
const sum={t:"sum",tape:TAPE,budget:meta.budget,nSt:STN.size,ev:evTot,clsSum,
  clsTot:[...clsTot.entries()].sort((a,b)=>b[1]-a[1]),
  shimCount:meta.shimCount,shimSeq:SUM.shimSeq,tg,slEq,slDiff,
  p107Wit:p107Txt,pc08011:pcCtrl,evSha:evSha.slice(0,16)};
const PKEY=[STN.size,evTot,clsSum,tg,slEq,slDiff,evSha.slice(0,16)];
const PK=JSON.stringify(PKEY);
if(HAS("--pinfill")) console.log("PINLINE "+TAPE+" "+PK);
else if(PINS[TAPE]&&PINS[TAPE]!==PK) fail("G7","答案钉失配 "+TAPE+"：现算 "+PK+" ≠ 钉 "+PINS[TAPE]);
out.push(sum);
if(PINS[TAPE]===undefined) out.push({t:"pin",tape:TAPE,key:PK,filled:HAS("--pinfill")});
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,out.map((x)=>JSON.stringify(x)).join("\n")+"\n");
console.log("wrote "+OUT+" 站="+STN.size+" 事件="+evTot+" 分类="+JSON.stringify(sum.clsTot)+
  " 目标 窄/宽/异/无="+tg.narrow+"/"+tg.enc+"/"+tg.other+"/"+tg.norout+" 跳板同/异="+slEq+"/"+slDiff+
  " p107证人="+p107Txt+" 正对照08011="+pcCtrl+" pin="+PK);
