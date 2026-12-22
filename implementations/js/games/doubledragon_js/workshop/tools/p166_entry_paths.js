"use strict";
/* P5b166 · 主窗写的入口路径动态验证：clear 站两条入路（jsr ph$1409a 直入 ⇄ $8245→jmp $8317→jmp($02) 表项19）
 * 与 set 站真入口 ph$14110→bpl/双c8→块头 ph$14116 的钩计数闭合。
 * 口径（p109/p162 在册）：钩只在编译块入口生效（外部派发到达口径）；pokes 不经通道；钩只计数不改状态。
 * 用法：node p166_entry_paths.js --tape t --band b --frames N --json out.jsonl */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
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
// meta 行必须排在 out 定义之后（首版插在前面＝TDZ 崩，三带全 FAIL）
out({t:"meta",producer:"tools/p166_entry_paths.js",producerSha:sha(__filename),
  staticSha:sha(path.join(__dirname,"paramlife_static.js")),tape:TAPE,tapeSha:sha(TAPEP),
  band:BAND,frames:N,resets:RESETS,pokes:pokes.size});
function chk(ph,bytes){ for(let k=0;k<bytes.length;k++) if(prg[ph+k]!==bytes[k])
  throw new Error(hex5(ph)+" 字节自检失败 +"+k+"="+prg[ph+k].toString(16)+"≠"+bytes[k].toString(16)); }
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
const MAIN=[0x0734,0x0738];
const SITES={ "ph$14164":"set","ph$146d8":"lower","ph$1471d":"raise","ph$1450d":"clear","ph$14183":"initfill","ph$1fd7d":"bootfill" };
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0;
// GC/D317/EV 全 boot 累计（bossinj boots=2：计数口径必须与 p164 nMain 同尺，见 39 行注释）
let GC={},EV={},evs=0,D317={},DEPCNT={},DEPMISS={};  // DEPCNT[站][钩]＝写发生时该钩在最内层在途的笔数（全量，非 ctx 抽样）
function decAt(ph){ if(ph===null||ph<0||ph>=prg.length) return null;
  try{ const i=dec(ph); if(!i) return null;
    return {mn:i.mn,target:(i.mn==="jsr"||i.mn==="jmp")?((prg[ph+1]|(prg[ph+2]<<8))>>>0):null}; }catch(e){ return null; } }
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  // P5b166 自纠：首版此处 GC={} 会把第一次 boot 的钩计数抹掉（bossinj boots=2 破 V 等式），
  // 且 EV/D317 不重置＝同一次跑里两种口径。统一＝全 boot 累计。
  for(const g of GATES) if(GC[g.n]===undefined) GC[g.n]=0;  // 只建格不清零
  const DEPTH={}; for(const g of GATES) DEPTH[g.n]=0;
  const hooksAt={};
  for(const g of GATES){ hooksAt[g.ph]=hooksAt[g.ph]||[];
    hooksAt[g.ph].push((c,orig)=>{ GC[g.n]++; DEPTH[g.n]++;
      if(g.n==="g317"){ const idx=(c.a&0x3f)>>>0; D317[idx]=(D317[idx]||0)+1; }
      try{ return orig(c); } finally{ DEPTH[g.n]--; } }); }
  const missing=[];
  for(const g of GATES){ const base=machine.cpu.compiled[g.ph];
    if(typeof base!=="function"){ missing.push(hex5(g.ph)); continue; }
    let cur=base; for(const f of hooksAt[g.ph]){ const o=cur; cur=(c)=>f(c,o); }
    machine.cpu.compiled[g.ph]=cur; }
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
out({t:"tail",band:BAND,frames:N,boots,evs,perSite,
  gates:GC,depCnt:DEPCNT,depMiss:DEPMISS,d317:Object.fromEntries(Object.entries(D317).sort((a,b)=>a[0]-b[0])),
  events:Object.entries(EV).map(([k,v])=>({k,n:v.n,ctx:v.ctx})).sort((a,b)=>a.k<b.k?-1:1)});
flush();
const sz=fs.statSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT)).size;
if(sz<200) throw new Error("产物只有 "+sz+" 字节，不算跑完");
console.log("PASS band="+BAND+" evs="+evs+" gates="+JSON.stringify(GC)+" d317[19]="+(D317[19]||0));
