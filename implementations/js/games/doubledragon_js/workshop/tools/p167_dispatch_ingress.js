"use strict";
/* P5b167 · 派发器入口缺口逐笔归因（v3）：g26d(ph$1426d jmp $8317，全图唯一静态入边) → g317(ph$14317 派发器入口)
 * p166⑤ 遗留：bossinj 带 g26d−g317=10106（当时措辞"入边不止一路"，来源未取证），pause/over 严格相等。
 * v2 读数：bossinj na=32252 np=22146 nu=10106 no=0，u 行全部 why=superseded/pc 恒 $826d/land 恒 ph$14317/gd=gi=0，
 *   且首笔 u 在 f34236＝reset@34214 之后 22 帧 ⇒ 只在第二个 boot 出现。
 * v3 变更（本批主题＝把"缺口"判到仪器面还是机器面）：
 *  (1) 安装口径勘正：machine.enableCompiled 里 this.cpu.compiled=M 是 require 缓存的**同一张表**；
 *      applyIdioms 每个 boot 会把 idiom 入口 M[entry] 重置回 shell，但**非 idiom 入口**（ph$1426d、ph$1ec26）
 *      上一轮的钩件仍留在表上 ⇒ v2 的 `base=cpu.compiled[ph]` 在 boot≥2 抓到的是自家包装件＝双层包装
 *      ⇒ 每次真到站记 2 笔。fixed 档：首轮抓 PRISTINE，后续 boot 一律解链到原件再装（幂等，单层的）；
 *      装完后再解链数自己的钩层，≠1 直接抛＝自检；两档都记 installDepth（安装前表项上已有的自家钩层数＝遗留证人）与 installChain（装完后我的钩层数）。
 *  (2) --doublewrap-legacy：同一份字节复现 v2 安装口径（base 不解链），用作差额证人——legacy 档必须逐字段
 *      复算出 v2/p166 已发布的 g26d/gnmi/d317，否则"缺口＝二次计数"这句没有来路。
 *  (3) 再入计数 nested[gate]：钩件自己还在栈上就再次到站＝同一条指令函数被重入，真 6502 控制流做不到，
 *      只有包装链做得到 ⇒ 这是"机器侧第二条入边"与"仪器侧自嵌套"的判别量。
 *  (4) 仪器卫生：boot≥2 时 applyIdioms 会把上一轮钩件当"原件"写进 mod.gen / shell.__idioOrig
 *      （machine.js 里 12-05 那条评论记的同族污染）；本仪器修完自己后把这两处还原成首轮原件，别把毒留给被观测对象。
 *  (5) 读数面新增：gatesByBoot（逐 boot 增量）、byBoot（逐 boot a/p/o/u）、installDepth（装前遗留钩层数）与 installChain（装后我的钩层数）。
 * 口径（p109/p162/p166 在册）：钩只在编译块入口生效（外部派发口径），块内链不重触发；pokes 不经通道；钩只计数不改状态。
 * 配对语义：PEND 单槽。g26d 到站→（若有积压先按 superseded 记 u）置 PEND；g317 到站→有 PEND 记 p，无 PEND 记 o；帧尾仍有 PEND 记 u(frameend)。
 * 用法：node p167_dispatch_ingress.js --tape t --band b --frames N --json out.jsonl [--doublewrap-legacy] */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const LEGACY=argv.includes("--doublewrap-legacy");
const MODE=LEGACY?"legacy-doublewrap":"fixed";
const W=path.resolve(__dirname,"..");
const sha256=b=>require("crypto").createHash("sha256").update(b).digest("hex");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10), JOUT=arg("--json","");
if(!(TAPE&&BAND&&N&&JOUT)) throw new Error("需要 --tape/--band/--frames/--json");
const hex2=b=>b.toString(16).padStart(2,"0"), hex4=b=>b.toString(16).padStart(4,"0"), hex5=b=>"ph$"+b.toString(16);
const tapeDoc=JSON.parse(fs.readFileSync(path.isAbsolute(TAPE)?TAPE:path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
const sha=p=>sha256(fs.readFileSync(p));
const TAPEP=path.isAbsolute(TAPE)?TAPE:path.join(W,TAPE);
const FD=fs.openSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT),"w");
let WBUF=""; const out=o=>{ const s=JSON.stringify(o)+"\n"; if(WBUF.length>65536){fs.writeSync(FD,WBUF);WBUF="";} WBUF+=s; };
const flush=()=>{ if(WBUF.length){fs.writeSync(FD,WBUF);WBUF="";} };
const IDIOM=require(path.join(W,"..","idiom","index.js"));
out({t:"meta",producer:"tools/p167_dispatch_ingress.js",producerSha:sha(__filename),mode:MODE,
  staticSha:sha(path.join(__dirname,"paramlife_static.js")),tape:TAPE,tapeSha:sha(TAPEP),
  band:BAND,frames:N,resets:RESETS,pokes:pokes.size,
  p5b166Sha:sha(path.join(W,"evidence","p5b166_entry_paths.json"))});
function chk(ph,bytes){ for(let k=0;k<bytes.length;k++) if(prg[ph+k]!==bytes[k])
  throw new Error(hex5(ph)+" 字节自检失败 +"+k+"="+prg[ph+k].toString(16)+"≠"+bytes[k].toString(16)); }
const GATES=[
  {n:"g263",ph:0x14263,bytes:[0xb1,0x00,0xc9],idiom:true},   // lda ($00),y（路由体：cmp #$40/#$c0 双 bcc）
  {n:"g26d",ph:0x1426d,bytes:[0x4c,0x17,0x83],idiom:false},  // jmp $8317（全图唯一跳 $8317 站；非 idiom 入口）
  {n:"g317",ph:0x14317,bytes:[0x29,0x3f,0xaa],idiom:true},   // and #$3f（派发器入口＝$8317）
  {n:"gnmi",ph:0x1ec26,bytes:[0x40,0x00,0xb8],idiom:false},  // rti（NMI 出口，p5b126 在册；非 idiom 入口）
  {n:"girq",ph:0x1ec34,bytes:[0x48,0x8a],idiom:true}];       // IRQ 入口（pha;txa，$FFFF=$EC34 向量在册）
for(const g of GATES) chk(g.ph,g.bytes);
// 静态可见入边扫描（字节形：jmp/jsr abs 与相对分支；jmpi 间接不在能力面内，登记局限）
function inEdgeScan(target){ const hits=[];
  for(let p=0;p<prg.length-2;p++){ const i=dec(p); if(!i) continue; let tp=null;
    if(i.mn==="jmp"||i.mn==="jsr"){ if(i.md==="a"){ const t=prg[p+1]|(prg[p+2]<<8);
        if(t>=0x8000&&t<0xc000) tp=((p>>>14)<<14)+(t-0x8000); else if(t>=0xc000) tp=0x1c000+(t-0xc000); } }
    else if(["beq","bne","bcc","bcs","bmi","bpl","bvc","bvs"].includes(i.mn)){ const r=prg[p+2]<128?prg[p+2]:prg[p+2]-256; tp=p+2+r; }
    if(tp===target) hits.push(hex5(p)+" "+i.text); }
  return hits; }
const INEDGE=inEdgeScan(0x14317);
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0;
let GC={},PEND=null,NA=0,NP=0,NO=0,NU=0;
const LAND={},ULAND={},UWHY={},UBOOT={},U_GD={},U_GI={},U_PC={},P_GD={},P_GI={},D317={},USAMP={};
let firstU=null,lastU=null;
const PRISTINE=new Map();      // ph -> 首轮解链后的真原件（fixed 档跨 boot 复用）
const PRISTINE_FN=new Map();   // idiom entryPhys -> 首轮 mod.gen 里的真原件（还原污染用）
const BOOTSNAP=[],INSTALLDEPTH=[],INSTALLEDCHAIN=[],NEST={},NESTACT={},BYBOOT={};
function landNow(){ try{ const q=cpu.physOf(0x8317); return q>=0?hex5(q):("neg"+q); }catch(e){ return "err"; } }
function slots(){ try{ const mm=(bus&&bus.mmc3)||null; return mm&&mm.prg?[mm.prg[0]&0xff,mm.prg[1]&0xff,mm.prg[2]&0xff,mm.prg[3]&0xff]:null; }catch(e){ return null; } }
function slot0(){ try{ const mm=(bus&&bus.mmc3)||null; return mm&&mm.prg?(mm.prg[0]&0xff):null; }catch(e){ return null; } }
function tally(field){ const k=String(boots); if(!BYBOOT[k]) BYBOOT[k]={na:0,np:0,no:0,nu:0}; BYBOOT[k][field]++; }
function flushU(why,bside){ if(!PEND) return; NU++; tally("nu");
  const gd=GC.gnmi-PEND.gn, gi=GC.girq-PEND.gi; UWHY[why]=(UWHY[why]||0)+1;
  ULAND[PEND.land]=(ULAND[PEND.land]||0)+1; UBOOT[PEND.b]=(UBOOT[PEND.b]||0)+1;
  const k=gd>0?"gdGt0":"gdEq0"; U_GD[k]=(U_GD[k]||0)+1;
  const ki=gi>0?"giGt0":"giEq0"; U_GI[ki]=(U_GI[ki]||0)+1;
  const pk=PEND.pc||"?"; U_PC[pk]=(U_PC[pk]||0)+1;
  if(firstU===null) firstU=PEND.f; lastU=PEND.f;
  const sk=PEND.land; (USAMP[sk]=USAMP[sk]||[]).length<6&&USAMP[sk].push({f:PEND.f,b:PEND.b,pc:PEND.pc,x:hex2(PEND.x),a:hex2(PEND.a),w:PEND.w,gd,gi,pcB:bside?bside.pcB:null,landB:bside?bside.landB:null});
  out({t:"u",f:PEND.f,b:PEND.b,why,pc:PEND.pc,land:PEND.land,w:PEND.w,sl:PEND.sl,x:hex2(PEND.x),a:hex2(PEND.a),gd,gi,pcB:bside?bside.pcB:null,landB:bside?bside.landB:null});
  PEND=null; }
function repairGenTaint(){
  // boot1：登记 mod.gen 里的真原件；boot>=2：applyIdioms 会把上一轮钩件当原件写进来，还原。
  for(const mod of IDIOM){ if(!mod||!mod.routines) continue;
    for(const rt of mod.routines){ const ph=rt.entryPhys, shell=mod.functions&&mod.functions[ph];
      if(!shell) continue; const curGen=mod.gen?mod.gen[ph]:undefined;
      if(boots===1){ if(curGen) PRISTINE_FN.set(ph,curGen); continue; }
      const good=PRISTINE_FN.get(ph); if(!good) continue;
      if(curGen&&curGen.__p167Hook) mod.gen[ph]=good;
      if(shell.__idioOrig&&shell.__idioOrig.__p167Hook) shell.__idioOrig=good; } } }
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:IDIOM,erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  repairGenTaint();
  for(const g of GATES) if(GC[g.n]===undefined) GC[g.n]=0;  // 全 boot 累计，只建格不清零（p166 口径）
  const snap={}; for(const g of GATES) snap[g.n]=GC[g.n]; BOOTSNAP.push(snap);
  const hooksAt={};
  for(const g of GATES){ hooksAt[g.ph]=hooksAt[g.ph]||[];
    if(g.n==="g26d") hooksAt[g.ph].push((c,orig)=>{   // 出栈跨过 orig()：内层包装才看得见"自己还挂在栈上"
      NESTACT.g26d=(NESTACT.g26d||0)+1; let nest=false;
      try{ if(NESTACT.g26d>1){ nest=true; NEST.g26d=(NEST.g26d||0)+1; }
        GC.g26d++; NA++; tally("na");
        const rec={f:frame,b:boots,x:c.x&0xff,a:c.a&0xff,pc:hex4(cpu.pc&0xffff),land:landNow(),w:slot0(),sl:slots(),gn:GC.gnmi,gi:GC.girq};
        if(PEND) flushU("superseded",{pcB:rec.pc,landB:rec.land});
        PEND=rec; LAND[rec.land]=(LAND[rec.land]||0)+1;
        out({t:"a",f:rec.f,b:rec.b,pc:rec.pc,x:hex2(rec.x),a:hex2(rec.a),land:rec.land,w:rec.w,sl:rec.sl,nest:nest?1:0});
        return orig(c);
      } finally{ NESTACT.g26d--; } });
    else if(g.n==="g317") hooksAt[g.ph].push((c,orig)=>{
      NESTACT.g317=(NESTACT.g317||0)+1;
      try{ if(NESTACT.g317>1) NEST.g317=(NEST.g317||0)+1;
        GC.g317++; const idx=(c.a&0x3f)>>>0; D317[idx]=(D317[idx]||0)+1;
        if(PEND){ NP++; tally("np"); const pd=frame-PEND.f, gd=GC.gnmi-PEND.gn, gi=GC.girq-PEND.gi;
          P_GD[gd>0?"gdGt0":"gdEq0"]=(P_GD[gd>0?"gdGt0":"gdEq0"]||0)+1;
          P_GI[gi>0?"giGt0":"giEq0"]=(P_GI[gi>0?"giGt0":"giEq0"]||0)+1;
          out({t:"p",f:frame,b:boots,i:idx,pd,gd,gi}); PEND=null; }
        else { NO++; tally("no"); out({t:"o",f:frame,b:boots,i:idx,w:slot0(),gn:GC.gnmi}); }
        return orig(c);
      } finally{ NESTACT.g317--; } });
    else hooksAt[g.ph].push((c,orig)=>{ GC[g.n]++; return orig(c); }); }
  const missing=[],depthRow={b:boots},chainRow={b:boots};
  for(const g of GATES){ const raw=machine.cpu.compiled[g.ph]; let p=raw,depth=0;
    while(p&&p.__p167Hook){ depth++; p=p.__p167Base; }        // 解链：数出表项上已有的自家钩层
    depthRow[hex5(g.ph)]=depth;                               // 两档同读数＝遗留钩件的结构证人
    let cur;
    if(LEGACY){ cur=raw; }                                    // 逐字复现 v2/p166：base 就是当前表项
    else { if(!PRISTINE.has(g.ph)) PRISTINE.set(g.ph,p);
      else if(p!==PRISTINE.get(g.ph)) throw new Error("fixed 档解链结果跨 boot 不一致："+hex5(g.ph));
      if(depth>1) throw new Error("fixed 档遗留钩件层数>1："+hex5(g.ph)+" depth="+depth);
      cur=PRISTINE.get(g.ph); }
    if(typeof cur!=="function"){ missing.push(hex5(g.ph)); continue; }
    for(const f of hooksAt[g.ph]){ const o=cur; const w=(c)=>f(c,o); w.__p167Hook=1; w.__p167Base=o; cur=w; }
    machine.cpu.compiled[g.ph]=cur;
    let q=cur,chain=0; const base=LEGACY?p:PRISTINE.get(g.ph);
    while(q&&q!==base){ chain++; q=q.__p167Base; }
    chainRow[hex5(g.ph)]=chain;
    if(!LEGACY&&chain!==1) throw new Error("fixed 档装完仍有第二层钩："+hex5(g.ph)+" chain="+chain); }
  INSTALLDEPTH.push(depthRow); INSTALLEDCHAIN.push(chainRow);
  if(missing.length) throw new Error("钩装不上："+missing.join(","));
}
boot();
let ri=0;
for(frame=0;frame<N;frame++){
  if(RESETS[ri]===frame){ ri++; out({t:"boot",f:frame,b:boots+1}); flushU("bootreset",null); boot(); }
  if(frame<tape.length) bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
  if(PEND) flushU("frameend",null);  // 帧尾仍未配对＝该次 jmp 未到达被钩派发器入口
}
flushU("runend",null);
flush();
const gatesByBoot=[];
for(let i=0;i<BOOTSNAP.length;i++){ const s=BOOTSNAP[i], e=(i+1<BOOTSNAP.length)?BOOTSNAP[i+1]:GC;
  const row={b:i+1}; for(const g of GATES) row[g.n]=e[g.n]-s[g.n]; gatesByBoot.push(row); }
out({t:"tail",mode:MODE,band:BAND,frames:N,boots,gates:GC,gatesByBoot,na:NA,np:NP,no:NO,nu:NU,
  byBoot:BYBOOT,nested:NEST,installDepth:INSTALLDEPTH,installChain:INSTALLEDCHAIN,
  landHist:LAND,unpairLandHist:ULAND,unpairWhy:UWHY,unpairByBoot:UBOOT,
  unpairGd:U_GD,unpairGi:U_GI,unpairPc:U_PC,pairGd:P_GD,pairGi:P_GI,firstU,lastU,d317:D317,samples:USAMP,inEdgeScan:INEDGE});
flush();
const sz=fs.statSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT)).size;
if(sz<200) throw new Error("产物只有 "+sz+" 字节，不算跑完");
console.log("PASS mode="+MODE+" band="+BAND+" na="+NA+" np="+NP+" no="+NO+" nu="+NU+
  " nested="+JSON.stringify(NEST)+" gates="+JSON.stringify(GC));
