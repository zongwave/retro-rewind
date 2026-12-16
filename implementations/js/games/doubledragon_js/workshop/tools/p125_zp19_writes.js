"use strict";
/* P5b125 零页窗：$19/$1A/$1B/$1C/$23 写手站、值域、帧末包含性＋$9E38 入口时刻五格读数。零规则：只读数。
 * 承 p121（zp 源归因机械）与 p123（步号格族 AD 之外的观察窗）：本件把 zp 源格升为一等观察格——
 *   问＂装载即零＂的源头：$1A 域何时非零（advL4 步号值 02/03/05/09 出自 lda $1a）、$19 槽索引由谁写、
 *   $1C/$23 装载源的生命周期、$1A/$1B 是否只在 $9E38 内核 scratch 里打转（领域线两表把 $19/$1A/$1B
 *   当独立输入读——其独立性归领域线裁决，本件只出写手与时刻表）。
 * 决策点沿用 $8318/$8332（读 $0359,x）；另挂 $9E38 入口探针（ph$09e38，壳格，幂等挂钩）采样五格。
 * 射程注：静态候选表只收 zp 直接命名站（p123 staticScan 规则）；间址/indexed 写由动态 resolveWrite
 *   兜底解析，na 有独立恒等式（I12）。
 * 用法: node tools/p125_zp19_writes.js --tape=... [--from=] [--frames=] [--cap=] [--mode=idle] [--mutate=..] [--out=]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const P=SS.P;
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
{ const pos=process.argv.slice(2).filter(a=>!a.startsWith("--"));
  if(pos.length) throw new Error("只收 --k=v 形参，收到位置参数："+pos.join(" ")); }   // P5b122 §6 参数守卫
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const CAP=parseInt(arg("cap","200"),10);
const NEVENT=parseInt(arg("events","0"),10);
/* 突变档（反证证人有没有牙·只用于本批电池；缺省 null＝正常口径）：
 *   blindchannel 抹掉"当帧写入集合"⇒ 帧末包含性证人必须报 change_unexplained>0；
 *   stalelast   不更新 LAST   ⇒ 帧末／决策点／装载源三条归因必须报 STALE 或 untracked；
 *   noindirect  间址族 ea 不复算 ⇒ na 必须涨（play1 实测 7 笔 `sta ($4),Y` 改落 na）。*/
const MUT=arg("mutate",null);
if(MUT!==null&&!["blindchannel","stalelast","noindirect"].includes(MUT)) throw new Error("bad --mutate");
const BLO=0x0359,NCELL=7;
const ADLO=0xffff,ADHI=0xfffe;                 // P5b125：AD 窗关闭（成组写之争已在 P5b123 结案）
const ZP=[0x19,0x1a,0x1b,0x1c,0x23];           // 一等观察格：$19 槽索引／$1A·$1B 内核系数／$1C·$23 装载源
const WATCH=new Set([...Array(NCELL).keys()].map(i=>BLO+i).concat(ZP));
const CELLADDRS=[...WATCH];
const NAME=(a)=>a>=BLO&&a<BLO+NCELL? "s"+(a-BLO) : ("zp$"+h2(a));
const STORE=new Set(["sta","stx","sty"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
const LOADR=new Set(["lda","ldx","ldy","cmp","bit"]);
let ram=null,cpu=null;
const TOT={},HIST={},SITE={},LAST=new Map(),SAMPLES={};
let ROWS=0,ACC=0,NA=0,SEQ=0,frame=0,PLANTING=false,plantRec=0;
let R_ROWS=[],RREADS=0,R_UNATTR=0,R_EQ5=0;const RCAP=400;   // 决策点逐笔读数（块入口两点）
let KENTRY=0;const KROWS=[];                                  // $9E38 入口探针（五格时刻表）
let forcedSets=0,forcedRestores=0,forcedHits=0,forceBodyTouched=0;
let pendingForce=null,FORCE_ZP=null;
const EVENTS=[];
const T=(k)=>{TOT[k]=(TOT[k]||0)+1;};
const bump=(g,k)=>{const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const push=(a,o)=>{const s=SAMPLES[a]=SAMPLES[a]||[];if(s.length<CAP)s.push(o);};
const histOf=(g)=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>parseInt(a,16)-parseInt(b,16))
  .reduce((m,k)=>(m[k]=o[k],m),{});};
const NOHIT=[];
/* ea 复算（含间址族：写发生时指针仍在 ram 里） */
function eaOf(d,x,y){ switch(d.md){
  case "z": return d.zp;
  case "X": return (d.zp+x)&0xff;
  case "Y": return (d.zp+y)&0xff;
  case "a": return d.abs;
  case "A": return (d.abs+x)&0xffff;
  case "B": return (d.abs+y)&0xffff;
  case "J": { if(MUT==="noindirect") return null;
             const b=ram[d.zp]|(ram[(d.zp+1)&0xff]<<8); return (b+y)&0xffff; }
  case "I": { if(MUT==="noindirect") return null;
             const z=(d.zp+x)&0xff,b=ram[z]|(ram[(z+1)&0xff]<<8); return (b+y)&0xffff; }
  default: return null; } }
function resolveWrite(ph,addr,x,y){
  for(let l=1;l<=3;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l) continue;
    if(!STORE.has(d.mn)&&!RMW.has(d.mn)) continue;
    const ea=eaOf(d,x,y); if(ea===null||ea===undefined||ea!==addr) continue;
    return {ip,txt:d.text,mn:d.mn,md:d.md,rmw:RMW.has(d.mn),ind:(d.md==="I"||d.md==="J")}; }
  return null; }
/* 站点枚举：写侧＝目标能落到观察格的存储/RMW（含间址）；读侧＝指令直接命名 $0361 或 zp 源格 */
function staticScan(){ const w=[],rd=[];
  for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip); if(!d||d.len>3) continue;
    if(STORE.has(d.mn)||RMW.has(d.mn)){
      const t=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:(d.md==="z"||d.md==="X"||d.md==="Y")?d.zp:null;
      if(t===null) continue;
      const inW=(u)=>(u>=BLO&&u<BLO+NCELL)||(u>=ADLO&&u<=ADHI)||ZP.indexOf(u)>=0;
      const hit=(d.md==="a")?inW(t)
        :(d.md==="A"||d.md==="B")?((t<=BLO+NCELL-1&&t+255>=BLO)||(t<=ADHI&&t+255>=ADLO)||ZP.indexOf(t)>=0)
        :ZP.indexOf(t)>=0;
      if(hit) w.push({ip,txt:d.text,mn:d.mn,md:d.md,rout:(SS.routineAt(ip)||{}).name||"(未在册)"}); }
    else if(LOADR.has(d.mn)){
      const t=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:null;
      if((t>=BLO&&t<BLO+NCELL)||(t>=ADLO&&t<=ADHI)||ZP.indexOf(t)>=0) rd.push({ip,txt:d.text,mn:d.mn,md:d.md,rout:(SS.routineAt(ip)||{}).name||"(未在册)"}); } }
  return {w,rd}; }
const STATIC=staticScan();
/* 拷贝点＝`lda $1c`／`lda $1a`／`lda $23` 直接寻址站点：装载值归因 */
const LOADERS=STATIC.rd.filter(r=>r.md==="z"&&ZP.indexOf(r.abs===undefined?0x1c:r.abs)>=0||(r.md==="z"&&["lda","ldx","ldy"].includes(r.mn)&&ZP.indexOf((P[r.ip+1]))>=0));
const DECISION=[{ip:0x10318,tag:"8318_entry"},{ip:0x10332,tag:"8332_fine"}];
const PRIMARY_TAGS=["8318_entry","8332_fine"];
if(process.argv.includes("--allreads"))            /* 口径体检：哪些读站点其实是块入口 */
  for(const rd of STATIC.rd.filter(x=>x.md!=="z"))
    if(!DECISION.some(d=>d.ip===rd.ip)) DECISION.push({ip:rd.ip,tag:"R"+h5(rd.ip).slice(3)});
const HOOKED=[],HITS={};
/* ★P5b123 勘正（P5b122 v5f 同款病，此件在 l12/bossinj 多 boot 带会复现）：
 *   cpu.compiled 是跨 Machine 共享的 require 缓存表——idiom 壳格每 boot 重建（挂壳格的钩免疫），
 *   codeConst 普通格（R_8332 所在）不重建 ⇒ 多 boot 带每轮再包一层＝嵌套虚增。
 *   修法＝幂等挂钩：认得自家包装（WeakSet），包装永远重绑到首次抓的干净原件上。 */
const MYWRAP=new WeakSet(),CLEANF=new Map();
function hookCompiled(m,ph,key,cb){ let orig=m.cpu.compiled[ph];
  if(MYWRAP.has(orig)){ if(!CLEANF.has(ph)) throw new Error("hook: wrapper without clean memo @"+h5(ph)); orig=CLEANF.get(ph); }
  HOOKED.push({ph,key,installed:!!orig});
  if(!orig){ NOHIT.push(h5(ph)); return false; }
  const w=(c)=>{ T(key); HITS[key]=(HITS[key]||0)+1; if(cb)cb(); return orig(c); };
  MYWRAP.add(w); if(!CLEANF.has(ph)) CLEANF.set(ph,orig);
  m.cpu.compiled[ph]=w; return true; }
function attrOf(addr,v){ const last=LAST.get(addr);
  if(!last) return v===BOOT_INIT[addr]?"boot_init":"untracked_raw";
  return last.post===h2(v)?"channel_write":"STALE"; }
/* 装载源：写手之前 ≤14 字节线性窗口里最后一条给 A 赋值的装载指令（窗口线性＝候选，动态值域为准） */
function feederOf2(wip){ let pc=Math.max(0,wip-14); const seq=[];
  while(pc<wip){ const d=SS.dec(pc); if(!d||d.len>4) return null; seq.push(d); pc+=d.len; }
  for(let i=seq.length-1;i>=0;i--){ const d=seq[i];
    if(["lda","tax","txa","tay","tya","ldx","ldy"].includes(d.mn)) return d; }
  return null; }
/* ── 主运行 ───────────────────────────────────────────────────────────────── */
const PLANT_N=0;
const FORCE=null,FORCE_SITE=null;   // 本件不摆值（装载源族未定，见文件头）
const TAPE=arg("tape","tapes/tape_play1.json");
const F0=parseInt(arg("from","0"),10),N=parseInt(arg("frames","6000"),10),MODE=arg("mode","passthrough");
function resolveTape(t){ for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)])
    if(fs.existsSync(c)) return path.resolve(c);
  throw new Error("找不到 tape："+t); }
const TAPEP=resolveTape(TAPE);
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex");
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const BOOT_INIT={};
for(const a of CELLADDRS) BOOT_INIT[a]=0;
let prevFrameVal=new Map(),FRAME_WRITES=new Set(),changes=[],unexplained=[];
let boots=0,m=null;
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; cpu=m.cpu; boots++; LAST.clear();
  for(const a of CELLADDRS){ BOOT_INIT[a]=ram[a]&0xff; prevFrameVal.set(a,ram[a]&0xff); }
  const owr=m.bus.write.bind(m.bus);
  m.bus.write=function(addr,value){
    if(WATCH.has(addr)){
      const ph=cpu.physOf(cpu.pc),r=resolveWrite(ph,addr,cpu.x,cpu.y);
      const pre=ram[addr]&0xff,post=value&0xff;
      ROWS++; SEQ++;
      const row={i:SEQ,f:frame,cell:NAME(addr),addr:h4(addr),pre:h2(pre),post:h2(post),
        same:pre===post,rmw:r?!!r.rmw:null,ind:r?!!r.ind:null,
        ip:r?h5(r.ip):null,txt:r?r.txt:null,rout:r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,
        pc:h4(cpu.pc),ph:h5(ph),x:h2(cpu.x),y:h2(cpu.y),a:h2(cpu.a)};
      if(NEVENT>0&&(EVENTS.length<NEVENT||addr>=BLO)) EVENTS.push(row);   // 步号格族免截断（稀疏；zp 高频行受 cap 限）
      if(PLANTING){ plantRec++; bump("plant_post",h2(post));
        if(NEVENT>0&&EVENTS.length<NEVENT) EVENTS.push(Object.assign({planted:true},row));
        return owr(addr,value); }
      ACC++;
      FRAME_WRITES.add(addr);
      if(MUT!=="stalelast") LAST.set(addr,{ip:r?h5(r.ip):null,f:frame,i:SEQ,post:h2(post),txt:r?r.txt:null});
      if(r&&ZP.length&&addr>=BLO){                              // 装载源归因：写手之前最近的装载指令读哪一格
        const fd=feederOf2(r.ip);
        if(fd&&fd.md==="z"&&ZP.indexOf(fd.zp)>=0){
          const sc=fd.zp,v=ram[sc]&0xff;
          const cls=(pendingForce&&FORCE_ZP===sc)?"forced_plant":attrOf(sc,v);
          T("SRC_attr_"+cls); bump("src_attr_"+h4(sc),cls);
          bump("src_writer_"+h4(sc),cls==="channel_write"?String(LAST.get(sc).ip):cls);
          bump("src_pair_"+h4(sc)+"@"+h5(r.ip),cls+":"+h2(post)); } }
      bump("cell_post_"+row.cell,h2(post)); bump("cell_pre_"+row.cell,h2(pre));
      if(addr>=BLO||(addr>=ADLO&&addr<=ADHI)){ push("bandwrite",row);
        if(pendingForce){                          // PC2：这一次写入已取走摆值 ⇒ 立刻还原源格
          if(ram[FORCE_ZP]===FORCE){ ram[FORCE_ZP]=pendingForce.orig; forcedRestores++; }
          else { forceBodyTouched++; T("force_body_touched"); }
          if(post===FORCE){ forcedHits++; bump("force_hit_site",r?h5(r.ip):"(na)"); }
          pendingForce=null; } }
      if(!r){ NA++; T("na_unresolved"); bump("na_cell",row.cell); push("na",row); }
      else { const s=SITE[r.ip]||(SITE[r.ip]={ip:r.ip,txt:r.txt,rout:row.rout,n:0,same:0,rmw:0,ind:0,cells:{},vals:{},pre:{}});
        s.n++; if(pre===post)s.same++; if(r.rmw)s.rmw++; if(r.ind)s.ind++;
        s.cells[row.cell]=(s.cells[row.cell]||0)+1;
        s.vals[post]=(s.vals[post]||0)+1; s.pre[pre]=(s.pre[pre]||0)+1;
        bump("site_post_"+h5(r.ip),h2(post)); }
    }
    return owr(addr,value); };
  /* 读侧：只挂已确认的块入口（见文件头★），且零命中必须报出来 */
  for(const ds of DECISION){
    hookCompiled(m,ds.ip,"R_"+ds.tag,()=>{
      const x=cpu.x,ea=BLO+x,st=BLO+x;
      const v=ram[ea]&0xff,sv=ram[st]&0xff;
      const cls=attrOf(ea,v);
      bump("R_val_"+ds.tag,h2(v)); bump("R_and7f_"+ds.tag,h2(v&0x7f));
      bump("R_attr_"+ds.tag,cls); T("attr_"+cls);
      RREADS++;
      if(cls!=="channel_write"&&cls!=="boot_init") R_UNATTR++;
      if((v&0x7f)===5) R_EQ5++;
      if(R_ROWS.length<RCAP) R_ROWS.push({f:frame,i:SEQ,site:ds.tag,x:h2(x),v:h2(v),and7f:h2(v&0x7f),st:h2(sv),cls,
        last:LAST.has(ea)?{ip:LAST.get(ea).ip,f:LAST.get(ea).f,i:LAST.get(ea).i,post:LAST.get(ea).post}:null,
        init:h2(BOOT_INIT[ea])});
      if(cls!=="channel_write") push("R_unattr",{f:frame,site:ds.tag,x:x&0xff,v:h2(v),st:h2(sv),cls,
        last:LAST.has(ea)?{ip:LAST.get(ea).ip,f:LAST.get(ea).f,post:LAST.get(ea).post}:null,init:h2(BOOT_INIT[ea])}); }); }
  /* $9E38 内核入口探针（idiom 声明 entryPhys＝ph$09e38 壳格；幂等挂钩）：
   每次外部派发时刻采五观察格——领域线两表读 $19/$1A/$1B 的"输入"在派发时刻到底是什么。 */
  hookCompiled(m,0x09e38,"K9e38_entry",()=>{ KENTRY++;
    for(const z of ZP) bump("K_zp_"+h4(z),h2(ram[z]&0xff));
    if(KROWS.length<RCAP&&frame>=F0) KROWS.push({f:frame,i:SEQ,x:h2(cpu.x),zp:ZP.map(z=>h2(ram[z]&0xff)).join(" ")}); });
  /* PC2 窗口式摆值：在指定 `lda $zp` 站点前把源格摆成 hh，紧随的第一次本段写入落账后立刻还原。
   · 装载站点必须是块入口（块内站点永不触发 ⇒ forced_sets 会是 0，等于空跑，本批把它当失败报）。
   · A 在 lda 时已取到值，还原发生在总线写之后 ⇒ 不影响这一次写入，也不外溢到后续读点。*/
  if(false){
    const d0=SS.dec(FORCE_SITE);
    if(!d0||d0.md!=="z"||!["lda","ldx","ldy"].includes(d0.mn))
      throw new Error("--ldasite 必须是 zp 直接寻址装载指令："+h5(FORCE_SITE)+" 解出 "+(d0?d0.text:"(解不动)"));
    FORCE_ZP=d0.zp;
    const origL=m.cpu.compiled[FORCE_SITE];
    if(!origL){ NOHIT.push("ldaSite:"+h5(FORCE_SITE)); }
    else m.cpu.compiled[FORCE_SITE]=(c)=>{ const orig=ram[FORCE_ZP];
      if(orig!==FORCE){ ram[FORCE_ZP]=FORCE; forcedSets++; pendingForce={orig}; } else T("force_noop_same_value");
      return origL(c); }; }
}
function rs_abs(rs){ const d=SS.dec(rs.ip); return d.abs; }
boot();
let planted=0;
for(let f=0;f<F0+N;f++){
  if(RESETS.has(f)){ boot(); T("boots"); FRAME_WRITES=new Set(); }
  frame=f; FRAME_WRITES=new Set();
  m.setButtons(1,(f>=F0&&MODE==="idle")?0:(FR[f]|0));
  m.frame();
  const pokesHere=POKES.has(f)?POKES.get(f):null;
  if(pokesHere) for(const [a,v] of pokesHere) ram[a]=v;
  /* 帧末基线与值域**逐帧滚动，含窗口前的帧**：否则窗口首帧会拿冷启值 $ff 当基线，
     把 f<F0 时发生的写入误报成"本帧变化没有写手"（本批首跑在 advL4 上因此假红 7 笔）。 */
  for(const a of CELLADDRS){
    const cur=ram[a]&0xff,old=prevFrameVal.get(a); prevFrameVal.set(a,cur);
    bump("FE_val_"+NAME(a),h2(cur));
    const cls=attrOf(a,cur); bump("FE_attr_"+NAME(a),cls); T("FE_attr_"+cls); bump("FE_attrval_"+NAME(a)+"@"+h2(cur),cls);
    if(cls!=="channel_write"&&cls!=="boot_init") push("FE_unattr",{f,cell:NAME(a),v:h2(cur),cls});
    if(f<F0||cur===old) continue;
    changes.push({f,cell:NAME(a),from:h2(old),to:h2(cur)});
    const touched=new Set((pokesHere||[]).map(w=>w[0]));
    if(touched.has(a)){ T("change_via_poke"); continue; }
    if(MUT==="blindchannel") FRAME_WRITES=new Set();      // 反证：抹掉观测，包含性证人必须变红
    if(!FRAME_WRITES.has(a)){ T("change_unexplained");
      unexplained.push({f,cell:NAME(a),from:h2(old),to:h2(cur)}); } }
  if(f>=F0){
    if(pendingForce){ ram[FORCE_ZP]=pendingForce.orig; pendingForce=null; T("force_restore_at_frame_end"); }
    if(PLANT_N>0&&!planted&&f===F0+N-1){ PLANTING=true;
      for(let q=0;q<PLANT_N;q++) m.bus.write(BLO,0x05);
      PLANTING=false; planted=PLANT_N; } } }
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const sites=Object.values(SITE).sort((a,b)=>b.n-a.n).map(s=>{
  const hit5=Object.keys(s.vals).filter(k=>((+k)&0x7f)===5).map(k=>h2(+k));
  return {site:h5(s.ip),txt:s.txt,rout:s.rout,n:s.n,same:s.same,rmw:s.rmw,ind:s.ind,
    cells:Object.keys(s.cells).sort().map(c=>c+":"+s.cells[c]),
    post:Object.keys(s.vals).map(k=>h2(+k)).sort((a,b)=>parseInt(a,16)-parseInt(b,16)),
    post_hist:Object.keys(s.vals).map(k=>h2(+k)+":"+s.vals[k]).sort((a,b)=>parseInt(a.slice(0,2),16)-parseInt(b.slice(0,2),16)).join(" "),
    pre_hist:Object.keys(s.pre).map(k=>h2(+k)+":"+s.pre[k]).sort((a,b)=>parseInt(a.slice(0,2),16)-parseInt(b.slice(0,2),16)).join(" "),
    and7f_eq5:hit5}; });
const domain5=sites.filter(s=>s.and7f_eq5.length).map(s=>s.site+" "+s.txt+" → "+s.and7f_eq5.join(","));
const sumSites=sites.reduce((a,s)=>a+s.n,0);
const ID={
  I1_rows_accounted_eq_site_sum_plus_na:[ACC,sumSites+NA],
  I2_frame_change_unexplained:[TOT.change_unexplained||0,0],
  I3_read_stale:[TOT.attr_STALE||0,0],
  I4_loader_stale:[TOT.LD_attr_STALE||0,0]};
ID.I5_source_attr_no_stale=[TOT.SRC_attr_STALE||0,0];
ID.I6_frameend_attr_no_stale=[TOT.FE_attr_STALE||0,0];
const ZEROSITE=HOOKED.filter(h=>h.installed&&(HITS[h.key]||0)===0).map(h=>h.key+"@"+h5(h.ph));
ID.I7_decision_hook_nonzero=[PRIMARY_TAGS.filter(t=>(HITS["R_"+t]||0)>0).length,PRIMARY_TAGS.length];
/* 三条由突变电池逼出来的证人（P5b121 首跑：stalelast 只改读数分布、noindirect 只改 na，
 * 都不惊动任何恒等式 ⇒ 归因丢失／站点未解析必须有独立恒等式，否则"全绿"是空转）*/
ID.I12_no_unresolved_writes=[NA,0];
ID.I13_decision_reads_attributed=[R_UNATTR,0];
ID.I14_source_attr_resolved=[(TOT.SRC_attr_STALE||0)+(TOT.SRC_attr_untracked_raw||0),0];
ID.I15_frameend_attr_resolved=[(TOT.FE_attr_STALE||0)+(TOT.FE_attr_untracked_raw||0),0];
if(PLANT_N>0) ID.I8_plant_recorded=[plantRec,PLANT_N];
/* I16 跨仪器恒等（P5b123）：决策点两块入口计数必须逐点相等（＝P5b120/122 同窗同数的读法前提） */
ID.I16_two_decision_points_agree=[(HITS["R_8318_entry"]||0),(HITS["R_8332_fine"]||0)];
/* I17 入口探针自洽：每格采样直方图求和必等挂钩命中数（少一格即漏采）*/
const KSUM=ZP.map(z=>Object.values(HIST["K_zp_"+h4(z)]||{}).reduce((a,b)=>a+b,0));
ID.I17_entry_probe_samples_eq_hits=[KENTRY+","+KSUM.join(","),[KENTRY,...KSUM.map(()=>KENTRY)].join(",")];
if(FORCE!==null) ID.I9_force_sets_gt_zero=[forcedSets>0?1:0,1];
ID.I10_force_hits_eq_sets=[forcedHits,forcedSets];
ID.I11_force_restores_eq_sets=[forcedRestores+(TOT.force_restore_at_frame_end||0),forcedSets];
const FAIL=Object.entries(ID).filter(([,v])=>new Set(v.map(String)).size!==1).map(([k])=>k);
const OUT={schema:"dd2-p5b125-zp19-writes/v1",mutate:MUT,tape:TAPE,tape_abs:TAPEP,srcSha,from:F0,frames:N,mode:MODE,
  tape_frames_total:FR.length,boots,
  watch:{band:h4(BLO)+".."+h4(BLO+NCELL-1),zp:ZP.map(x=>h4(x))},
  static_write_candidates:STATIC.w.length,static_read_candidates:STATIC.rd.length,
  read_sites:STATIC.rd.filter(x=>x.md!=="z").map(x=>h5(x.ip)+"  "+x.txt+"  ["+x.rout+"]"),
  loader_sites:STATIC.rd.filter(x=>x.md==="z").map(x=>h5(x.ip)+"  "+x.txt+"  ["+x.rout+"]"),
  hooks_no_hit:NOHIT,active_sites:sites.length,rows:ROWS,na:NA,totals:TOT,
  domain5,plant:{n:PLANT_N,recorded:plantRec,post_hist:HIST.plant_post||{}},
  force:{val:FORCE===null?null:h2(FORCE),lda_site:FORCE_SITE===null?null:h5(FORCE_SITE),zp_cell:FORCE_ZP===null?null:h4(FORCE_ZP),
    sets:forcedSets,restores:forcedRestores,hits:forcedHits,body_touched:forceBodyTouched,
    frame_end_restores:TOT.force_restore_at_frame_end||0,same_value_noop:TOT.force_noop_same_value||0,
    hit_sites:HIST.force_hit_site||{}},
  sites,
  cell_post_domain:CELLADDRS.map(a=>h4(a)+" ("+NAME(a)+") "+Object.entries(histOf("cell_post_"+NAME(a))).map(([k,v])=>k+":"+v).join(" ")),
  cell_pre_domain:CELLADDRS.map(a=>h4(a)+" ("+NAME(a)+") "+Object.entries(histOf("cell_pre_"+NAME(a))).map(([k,v])=>k+":"+v).join(" ")),
  decision_sites:DECISION.map(d=>h5(d.ip)+" "+d.tag),
  k_entry:{hits:KENTRY,domain:ZP.reduce((m2,z)=>(m2[h4(z)]=histOf("K_zp_"+h4(z)),m2),{}),rows:KROWS},
  hooks:HOOKED.map(h=>h.key+"@"+h5(h.ph)+" installed="+h.installed+" hits="+(HITS[h.key]||0)),
  hooks_zero_hit:ZEROSITE,primary_decision_tags:PRIMARY_TAGS,
  read_val_domain:DECISION.reduce((m2,d)=>(m2[d.tag]=histOf("R_val_"+d.tag),m2),{}),
  read_val_and7f:DECISION.reduce((m2,d)=>(m2[d.tag]=histOf("R_and7f_"+d.tag),m2),{}),
  read_attr:DECISION.reduce((m2,d)=>(m2[d.tag]=histOf("R_attr_"+d.tag),m2),{}),
  decision_reads:{total:RREADS,and7f_eq5:R_EQ5,unattributed:R_UNATTR,cap:RCAP},
  decision_rows:R_ROWS,
  frameend_attr:Object.keys(HIST).filter(k=>k.startsWith("FE_attr_")&&!k.includes("_val")&&!k.includes("_attrval")).reduce((m2,k)=>(m2[k.slice(8)]=HIST[k],m2),{}),
  frameend_val:Object.keys(HIST).filter(k=>k.startsWith("FE_val_")).reduce((m2,k)=>(m2[k.slice(7)]=HIST[k],m2),{}),
  bandwrite_samples:(SAMPLES.bandwrite||[]),
  src_attr:ZP.reduce((m2,z)=>(m2[h4(z)]=histOf("src_attr_"+h4(z)),m2),{}),
  src_writer:ZP.reduce((m2,z)=>{const o={};for(const k of Object.keys(HIST)) if(k.startsWith("src_writer_"+h4(z))) for(const kk of Object.keys(HIST[k])) o[kk]=(o[kk]||0)+HIST[k][kk]; return m2[h4(z)]=o,m2;},{}),
  src_pairs:Object.keys(HIST).filter(k=>k.startsWith("src_pair_")).reduce((m2,k)=>(m2[k.slice(9)]=HIST[k],m2),{}),
  loader_val:ZP.reduce((m2,z)=>(m2[h4(z)]=histOf("LD_val_"+h4(z)),m2),{}),
  loader_src:Object.keys(HIST).filter(k=>k.startsWith("LD_src_")).reduce((m2,k)=>(m2[k.slice(7)]=HIST[k],m2),{}),
  loader_attr:histOf("LD_attr"),
  frame_changes:changes.length,change_samples:changes.slice(0,60),
  unexplained_total:unexplained.length,unexplained:unexplained.slice(0,40),
  identities:ID,identities_fail:FAIL,cap:CAP,
  samples:{na:(SAMPLES.na||[]).slice(0,20),R_unattr:(SAMPLES.R_unattr||[]).slice(0,20),LD_unattr:(SAMPLES.LD_unattr||[]).slice(0,20)}};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT));
if(NEVENT>0) fs.writeFileSync((arg("out")||"/tmp/p121/events.json")+".events.jsonl",EVENTS.map(e=>JSON.stringify(e)).join("\n")+"\n");
console.log(JSON.stringify({tape:TAPE,mutate:MUT,srcSha:srcSha.slice(0,16),from:F0,frames:N,mode:MODE,
  rows:ROWS,rows_accounted:ACC,na:NA,active_sites:sites.length,no_hit:NOHIT,mutate:MUT,
  top:sites.slice(0,12).map(s=>s.site+" "+s.txt+" ["+s.rout+"] n="+s.n+" same="+s.same+" rmw="+s.rmw+" ind="+s.ind+" post["+s.post.join(" ")+"] cells["+s.cells.join(",")+"]"),
  domain5,plant:OUT.plant,force:OUT.force,
  read_attr:OUT.read_attr,read_val_and7f:OUT.read_val_and7f,hooks:OUT.hooks,hooks_zero_hit:OUT.hooks_zero_hit,
  frameend_attr:Object.keys(OUT.frameend_attr).map(k=>k+" "+Object.entries(OUT.frameend_attr[k]).map(([a,b])=>a+":"+b).join(" ")),
  frameend_val:Object.keys(OUT.frameend_val).map(k=>k+" "+Object.entries(OUT.frameend_val[k]).sort((a,b)=>parseInt(a[0],16)-parseInt(b[0],16)).map(([a,b])=>a+":"+b).join(" ")),
  bandwrites:(OUT.bandwrite_samples||[]).slice(0,14),
  src_attr:OUT.src_attr,src_writer:OUT.src_writer,
  frame_changes:changes.length,unexplained:unexplained.length,
  identities:ID,identities_fail:FAIL},null,1));
