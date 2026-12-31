"use strict";
/* P5b168 · p166 门族同族勘正扫描（p166 的全部 8 个编译表门 × 三带 × {fixed,legacy} 两档同字节 A/B）
 * 缘起：p5b167 只给两个门结了账（p166⑤ 的 g26d−g317=10106 ＝ 仪器侧二次计数），
 *   211⑧ 明文排队"p164/p165/p166 里其余非 idiom 入口门的跨 boot 计数尚未做同族勘正扫描"。
 *   本批＝把同一把尺子套到 p166 GATES 的全部 8 个门，逐门问：跨 boot 的计数有没有被自家钩件套第二层。
 * 门族（p166 GATES 逐字保留，含字节自检）：
 *   g245 ph$14245 / g263 ph$14263 / g26d ph$1426d / g317 ph$14317 /
 *   g503 ph$14503 / g110 ph$14110 / g116 ph$14116 / gnmi ph$1ec26
 * 两档（同一份仪器字节）：
 *   fixed            ＝每 boot 把表项解链到首轮原件再装钩（幂等恒单层；装完数自己层数≠1 启动即抛）
 *   legacy-doublewrap＝逐字复现 p166 的安装口径 base=cpu.compiled[ph]（boot≥2 时 base＝自家上一轮钩件）
 * 读数面：
 *   gates        全 boot 累计到站数（p166 口径：只建格不清零）
 *   gatesByBoot  逐 boot 增量（boot1 增量两档必须逐字等＝膨胀只发生在 boot≥2 的证人）
 *   nested       钩件自己还在栈上就再次到站（真 6502 控制流做不到，只有包装链做得到）
 *   rawDepth     到站瞬间"自家钩在栈上的层数"直方（跨 boot 全局计数，与 GC/nested 同器不同呈现）
 *                legacy 双包装 ⇒ boot≥2 到站出现 2 层；fixed ⇒ 恒 1 层
 *   origKind     到站时"下一层是谁"的直方：hooked＝下一层仍是自家钩（真双包装证人）／pristine＝真原件
 *                （depCnt/depMiss/events.ctx.dep 的 DEPTH 快照仍是**逐 boot** 口径＝p166 读数面逐字保真，不随 rawDepth 改）
 *   installDepth 装前表项上已有的自家钩层数（＝遗留钩件证人）；installChain 装完后我的钩层数
 *   p166 发布面（evs/perSite/events/depCnt/depMiss/d317）逐字段照抄保留 ⇒ L1 腿能逐字段复算 p5b166 件
 * 前提（在册）：钩只在编译块入口生效（外部派发口径，块内链不重触发）；pokes 不经通道；钩只计数不改状态。
 * 仪器卫生：boot≥2 时 applyIdioms 会把上一轮钩件当"原件"写进 mod.gen / shell.__idioOrig（p5b167 同族污染）
 *   ⇒ 修完自己后还原这两处（repairGenTaint），不把钩件毒留给被观测对象。
 * 用法：node p168_gate_family.js --tape t --band b --frames N --json out.jsonl [--doublewrap-legacy] */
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
/* idiom 成员资格＝运行时从名册现推（不抄字面）；summarize 的 S1 腿拿冻结名册对读这一行 */
const IDIOM_AT={}, IDIOM_NAME={};
for(const mod of IDIOM) for(const rt of (mod.routines||[])){ IDIOM_AT[rt.entryPhys]=true; IDIOM_NAME[rt.entryPhys]=rt.name||"?"; }
const GATES=[
  {n:"g245",ph:0x14245,bytes:[0xbd,0x30,0x07]},  // lda $0730,x（$8245 入口）
  {n:"g263",ph:0x14263,bytes:[0xb1,0x00,0xc9]},  // lda ($00),y（beq 目标体）
  {n:"g26d",ph:0x1426d,bytes:[0x4c,0x17,0x83]},  // jmp $8317（唯一跳 $8317 站）
  {n:"g317",ph:0x14317,bytes:[0x29,0x3f,0xaa]},  // and #$3f（dispatcher 入口）
  {n:"g503",ph:0x14503,bytes:[0xa9,0x80,0x9d]},  // lda #$80（clear 块头＝jsr $8503 落点＝表项19 落点）
  {n:"g110",ph:0x14110,bytes:[0xb1,0x00,0x10]},  // lda ($00),y（set 路经真入口）
  {n:"g116",ph:0x14116,bytes:[0xb1,0x00,0x30]},  // lda ($00),y（set 块头）
  {n:"gnmi",ph:0x1ec26,bytes:[0x40,0x00,0xb8]}]; // rti（NMI 出口，p5b126 在册）
for(const g of GATES) chk(g.ph,g.bytes);
function chk(ph,bytes){ for(let k=0;k<bytes.length;k++) if(prg[ph+k]!==bytes[k])
  throw new Error(hex5(ph)+" 字节自检失败 +"+k+"="+prg[ph+k].toString(16)+"≠"+bytes[k].toString(16)); }
out({t:"meta",producer:"tools/p168_gate_family.js",producerSha:sha(__filename),mode:MODE,
  staticSha:sha(path.join(__dirname,"paramlife_static.js")),tape:TAPE,tapeSha:sha(TAPEP),
  band:BAND,frames:N,resets:RESETS,pokes:pokes.size,
  p5b166Sha:sha(path.join(W,"evidence","p5b166_entry_paths.json")),
  p5b167Sha:sha(path.join(W,"evidence","p5b167_dispatch_ingress.json")),
  gateClass:Object.fromEntries(GATES.map(g=>[hex5(g.ph),IDIOM_AT[g.ph]?"idiom-entry":"native"])),
  gateRoutine:Object.fromEntries(GATES.map(g=>[hex5(g.ph),IDIOM_NAME[g.ph]===undefined?null:IDIOM_NAME[g.ph]]))});
const MAIN=[0x0734,0x0738];
const SITES={ "ph$14164":"set","ph$146d8":"lower","ph$1471d":"raise","ph$1450d":"clear","ph$14183":"initfill","ph$1fd7d":"bootfill" };
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0;
// GC/D317/EV/DEPCNT/DEPMISS 全 boot 累计（p166 自纠在册：只建格不清零，否则 boots=2 的带破 V 等式）
let GC={},EV={},evs=0,D317={},DEPCNT={},DEPMISS={};
const PRISTINE=new Map();      // ph -> 首轮解链后的真原件（fixed 档跨 boot 复用）
const PRISTINE_FN=new Map();   // idiom entryPhys -> 首轮 mod.gen 里的真原件（还原污染用）
const BOOTSNAP=[],INSTALLDEPTH=[],INSTALLEDCHAIN=[],NEST={},NESTACT={},RAWDEP={},ORIGKIND={};
function decAt(ph){ if(ph===null||ph<0||ph>=prg.length) return null;
  try{ const i=dec(ph); if(!i) return null;
    return {mn:i.mn,target:(i.mn==="jsr"||i.mn==="jmp")?((prg[ph+1]|(prg[ph+2]<<8))>>>0):null}; }catch(e){ return null; } }
function repairGenTaint(){
  // boot1：登记 mod.gen 里的真原件；boot>=2：applyIdioms 会把上一轮钩件当原件写进来，还原（p5b167 同款）。
  for(const mod of IDIOM){ if(!mod||!mod.routines) continue;
    for(const rt of mod.routines){ const ph=rt.entryPhys, shell=mod.functions&&mod.functions[ph];
      if(!shell) continue; const curGen=mod.gen?mod.gen[ph]:undefined;
      if(boots===1){ if(curGen) PRISTINE_FN.set(ph,curGen); continue; }
      const good=PRISTINE_FN.get(ph); if(!good) continue;
      if(curGen&&curGen.__p168Hook) mod.gen[ph]=good;
      if(shell.__idioOrig&&shell.__idioOrig.__p168Hook) shell.__idioOrig=good; } } }
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:IDIOM,erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  repairGenTaint();
  for(const g of GATES) if(GC[g.n]===undefined) GC[g.n]=0;  // 只建格不清零（p166 口径）
  const snap={}; for(const g of GATES) snap[g.n]=GC[g.n]; BOOTSNAP.push(snap);
  const DEPTH={}; for(const g of GATES) DEPTH[g.n]=0;
  const hooksAt={};
  for(const g of GATES){ hooksAt[g.ph]=hooksAt[g.ph]||[];
    hooksAt[g.ph].push((c,orig)=>{   // 出栈跨过 orig()：内层包装才看得见"自己还挂在栈上"
      NESTACT[g.n]=(NESTACT[g.n]||0)+1;
      GC[g.n]++; DEPTH[g.n]++;
      RAWDEP[g.n][NESTACT[g.n]]=(RAWDEP[g.n][NESTACT[g.n]]||0)+1;   // 跨 boot 全局层数（DEPTH 是逐 boot 的，看不见跨 boot 第二层）
      const NK=(orig&&orig.__p168Hook)?"hooked":"pristine";
      ORIGKIND[g.n][NK]=(ORIGKIND[g.n][NK]||0)+1;
      try{ if(NESTACT[g.n]>1) NEST[g.n]=(NEST[g.n]||0)+1;
        if(g.n==="g317"){ const idx=(c.a&0x3f)>>>0; D317[idx]=(D317[idx]||0)+1; }
        return orig(c); } finally{ DEPTH[g.n]--; NESTACT[g.n]--; } }); }
  const missing=[],depthRow={b:boots},chainRow={b:boots};
  for(const g of GATES){ if(!RAWDEP[g.n]) RAWDEP[g.n]={}; if(!ORIGKIND[g.n]) ORIGKIND[g.n]={};
    const raw=machine.cpu.compiled[g.ph]; let p=raw,depth=0;
    while(p&&p.__p168Hook){ depth++; p=p.__p168Base; }        // 解链：数出表项上已有的自家钩层
    depthRow[hex5(g.ph)]=depth;                               // 两档同读数＝遗留钩件的结构证人
    let cur;
    if(LEGACY){ cur=raw; }                                    // 逐字复现 p166：base 就是当前表项
    else { if(!PRISTINE.has(g.ph)) PRISTINE.set(g.ph,p);
      else if(p!==PRISTINE.get(g.ph)) throw new Error("fixed 档解链结果跨 boot 不一致："+hex5(g.ph));
      if(depth>1) throw new Error("fixed 档遗留钩件层数>1："+hex5(g.ph)+" depth="+depth);
      cur=PRISTINE.get(g.ph); }
    if(typeof cur!=="function"){ missing.push(hex5(g.ph)); continue; }
    for(const f of hooksAt[g.ph]){ const o=cur; const w=(c)=>f(c,o); w.__p168Hook=1; w.__p168Base=o; cur=w; }
    machine.cpu.compiled[g.ph]=cur;
    let q=cur,chain=0; const base=LEGACY?p:PRISTINE.get(g.ph);
    while(q&&q!==base){ chain++; q=q.__p168Base; }
    chainRow[hex5(g.ph)]=chain;
    if(!LEGACY&&chain!==1) throw new Error("fixed 档装完仍有第二层钩："+hex5(g.ph)+" chain="+chain); }
  INSTALLDEPTH.push(depthRow); INSTALLEDCHAIN.push(chainRow);
  if(missing.length) throw new Error("钩装不上："+missing.join(","));
  global.__DEPTH=DEPTH;
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=MAIN[0]&&addr<MAIN[1]){
      const ph=cpu.physOf(cpu.pc);
      const st=ph>=0?hex5(ph):("ram$"+hex4(cpu.pc&0xffff));
      if(SITES[st]){
        const sp=cpu.sp&0xff, par=sp&1;
        const frs=[]; let fr="none";
        for(const off of [1,3,5,7,9]){
          const lo=m[0x100+((sp+off)&0xff)], hi=m[0x100+((sp+off+1)&0xff)];
          const stored=(lo|(hi<<8))>>>0;
          const jph=cpu.physOf((stored-2)&0xffff); const jd=decAt(jph);
          let land=null;
          if(jd&&jd.mn==="jsr"&&jd.target!==null&&jph>=0&&jd.target>=0x8000&&jd.target<0xc000) land=((jph>>>14)<<14)+(jd.target-0x8000);
          else if(jd&&jd.mn==="jsr"&&jd.target!==null&&jd.target>=0xc000){ try{ const q=cpu.physOf(jd.target); if(q>=0) land=q; }catch(e){} }
          const f={off,jsr:jph>=0?hex5(jph):"ram$"+hex4((stored-2)&0xffff),mn:jd?jd.mn:"?",
            land:land!==null?hex5(land):null};
          frs.push(f);
          if(fr==="none"&&f.mn==="jsr"&&f.land) fr=f.jsr;
        }
        const prev=m[addr], val=value&0xff;
        const D=global.__DEPTH;
        const snapG={}; for(const g of GATES) snapG[g.n]=GC[g.n];
        const dep={g503:D.g503,g116:D.g116,g110:D.g110,g317:D.g317};
        if((st==="ph$14164"&&!dep.g116)||(st==="ph$1450d"&&!dep.g503)){
          DEPMISS[st]=(DEPMISS[st]||0)+1;
          out({t:"depmiss",f:frame,b:boots,site:st,pre:hex2(prev),val:hex2(val),x:hex2(cpu.x),
               sp:hex2(cpu.sp),pc:hex5(cpu.physOf(cpu.pc)),frs,g:{g503:GC.g503,g317:GC.g317,g110:GC.g110,g116:GC.g116}});
        }
        const dc=DEPCNT[st]||(DEPCNT[st]={});
        for(const gk of ["g503","g317","g116","g110"]) if(dep[gk]) dc[gk]=(dc[gk]||0)+1;
        const k=st+"|pv="+hex2(prev)+"→"+hex2(val)+"|X="+hex2(cpu.x)+"|par="+par+"|fr="+fr;
        const e=EV[k]||(EV[k]={n:0,ctx:[]}); e.n++; evs++;
        if(e.ctx.length<3) e.ctx.push({f:frame,b:boots,sp:hex2(sp),frs,g:snapG,dep});
      }
    }
    return ow(addr,value); };
}
boot();
let ri=0;
for(frame=0;frame<N;frame++){
  if(RESETS[ri]===frame){ ri++; out({t:"boot",f:frame,b:boots+1}); boot(); }
  if(frame<tape.length) bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
}
flush();
const perSite={}; for(const k in EV){ const st=k.split("|")[0];
  (perSite[st]=perSite[st]||{n:0,fr:{},par:{}}); perSite[st].n+=EV[k].n;
  const P=k.split("|"); const par=P[3].slice(4), fr=P[4].slice(3);  // st|pv|X|par|fr 共 5 段
  perSite[st].fr[fr]=(perSite[st].fr[fr]||0)+EV[k].n;
  perSite[st].par[par]=(perSite[st].par[par]||0)+EV[k].n; }
const gatesByBoot=[];
for(let i=0;i<BOOTSNAP.length;i++){ const s=BOOTSNAP[i], e=(i+1<BOOTSNAP.length)?BOOTSNAP[i+1]:GC;
  const row={b:i+1}; for(const g of GATES) row[g.n]=e[g.n]-s[g.n]; gatesByBoot.push(row); }
out({t:"tail",mode:MODE,band:BAND,frames:N,boots,evs,perSite,
  gates:GC,gatesByBoot,nested:NEST,installDepth:INSTALLDEPTH,installChain:INSTALLEDCHAIN,rawDepth:RAWDEP,origKind:ORIGKIND,
  depCnt:DEPCNT,depMiss:DEPMISS,d317:Object.fromEntries(Object.entries(D317).sort((a,b)=>a[0]-b[0])),
  events:Object.entries(EV).map(([k,v])=>({k,n:v.n,ctx:v.ctx})).sort((a,b)=>a.k<b.k?-1:1)});
flush();
const sz=fs.statSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT)).size;
if(sz<200) throw new Error("产物只有 "+sz+" 字节，不算跑完");
console.log("PASS mode="+MODE+" band="+BAND+" evs="+evs+" nested="+JSON.stringify(NEST)+" gates="+JSON.stringify(GC));
