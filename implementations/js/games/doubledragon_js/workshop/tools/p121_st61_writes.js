"use strict";
/* P5b121 $0361,x／$1C 装载链的动态写手通道（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、
 *   不接 Game::tick()、implementations/rust/** 与 specs/gamediff／idiom／tapes／已发表 tools 零改动零 stage）
 *
 * 问（P5b120 把 `mode_state_remap_89b3` 的唯一断点收敛到细判 `$0361,x&$7F==5` 之后）：
 *   D1 `$0361..$0367` 七格带内被哪些站写、各站写值值域是什么；
 *   D2 带内是否出现过 `&$7F==5`（＝remap 触发值 05/85）；
 *   D3 装载源格 `$1A/$1C/$23` 的活跃写手站与值域，以及拷贝点装载的值能否归到一次通道内的写；
 *   D4 决策点读到的 `$0361,x` 能否归到通道内的一次写（读侧＝写侧的下游闭合）。
 *
 * 口径（承 P5b115 写手通道＋P5b120 挂钩，几条已定规矩照抄）：
 *   · 通道＝`bus.write` 观察口；pokes／探针走 `ram[a]=v` 不经通道 ⇒ 种植写入天然不在本账内（另计 planted/forced）。
 *   · 写事件 PC 是 **post**：回看 1..3 字节按写指令自己的寻址形态复算 ea；复算不出记 ip:null（na 单列，不把"没解出"当"没发生"）。
 *   · 间址族 `(zp),Y`／`(zp,X)` 本批**可复算**（写发生时指针未变，现读 ram 指针＋Y）⇒ na 期望降为 0，有反例就报出来。
 *   · RMW（inc/dec/asl…）一次执行发**两条**总线写（P5b14 勘正）⇒ 单列 rmw 计数。
 *   · 帧末读数不是写事件账；帧末"值变了"只用于**包含性**核对（变⇒同帧该格有通道写；poke 触及该格则豁免）。
 *   · 帧序口径同 `machine_xcheck`／p120：pokes 在 `frame()` 之后施加（本仓库另有 before-frame 口径的工具；
 *     本批六带 play1/2p/fuzz_long 无 pokes、advL4 12 笔/play_l12 9 笔，逐格豁免覆盖这个口径差）。
 *   · 内存：只保留计数/值域/LAST/当帧集合，不留全量事件（带内 `$23` 类高频格会爆内存）；`--events=N` 另存前 N 条原始行。
 *
 * ★挂钩口径的假绿陷阱（本批踩到，写进文件头以免复发）：
 *   编译模式下 `cpu.step()` 只在**块入口**取 `cpu.compiled[ph]` 派发（块在分支/JSR/RTS 处收尾，
 *   见 machines/cpu/mos6502/mos6502.js:154-166 与 cpu.cmpBlocks 计数）。把包装挂到**块内**指令地址
 *   （例如 `lda $0361,X` 只是顺序流中间的一条）不报错、也**永远不触发** ⇒ 静默零计数的假证人。
 *   本批首跑把 24 个读侧站点全挂上去，1200 帧后计数全零，才定位到这条口径。
 *   ⇒ 读侧只挂**已确认是块入口**的两点：`$8318` 体首、`$8332` 细判取数（P5b120 同两点，实测有计数）；
 *     其余读侧闭合走两条不依赖挂钩的路：帧末逐格值归因（每帧都取）＋写手通道的装载源归因。
 *   ⇒ 任何 hookCompiled 站点命中为零都进 `hooks_zero_hit`，不许静默。
 *
 * 正对照（"两边都对得上"本身不算证据）：
 *   PC1 `--plant=N`：末帧用 `bus.write` 向 s0 直写 N 笔 05 ⇒ 通道必须记到 N 笔（否则"值域里没有 05"是瞎账）。
 *   PC2 `--force1c=hh`：在 `lda $1c` 站点前把 `$1C` 摆成 hh、紧随的 `sta $0361,x` 之后还原 ⇒
 *       通道必须在**那一站**记到 post==hh（＝值域读数有牙）。窗口口径≠单变量因果（同 P5b120 §④）。
 *
 * 用法: node tools/p121_st61_writes.js --tape=tapes/tape_play1.json --from=0 --frames=6000 [--out=文件]
 *        [--mode=passthrough|idle] [--cap=200] [--plant=N] [--force1c=hh] [--force1csite=hexphys] [--events=N]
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
const BLO=0x0361,NCELL=7;
const ZP=[0x1a,0x1c,0x23];                    // $1A→$0359,x、$1C→$0361,x、$23＝多站装载源
const WATCH=new Set([...Array(NCELL).keys()].map(i=>BLO+i).concat(ZP));
const CELLADDRS=[...WATCH];
const NAME=(a)=>a>=BLO? "s"+(a-BLO) : "zp$"+h2(a);
const STORE=new Set(["sta","stx","sty"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
const LOADR=new Set(["lda","ldx","ldy","cmp","bit"]);
let ram=null,cpu=null;
const TOT={},HIST={},SITE={},LAST=new Map(),SAMPLES={};
let ROWS=0,ACC=0,NA=0,SEQ=0,frame=0,PLANTING=false,plantRec=0;
let R_ROWS=[],RREADS=0,R_UNATTR=0,R_EQ5=0;const RCAP=400;   // 决策点逐笔读数（块入口两点）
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
      const hit=(d.md==="a")?(t>=BLO&&t<BLO+NCELL||ZP.indexOf(t)>=0)
        :(d.md==="A"||d.md==="B")?(t<=BLO+NCELL-1&&t+255>=BLO||ZP.indexOf(t)>=0)
        :ZP.indexOf(t)>=0;
      if(hit) w.push({ip,txt:d.text,mn:d.mn,md:d.md,rout:(SS.routineAt(ip)||{}).name||"(未在册)"}); }
    else if(LOADR.has(d.mn)){
      const t=(d.md==="a"||d.md==="A"||d.md==="B")?d.abs:null;
      if(t===BLO||ZP.indexOf(t)>=0) rd.push({ip,txt:d.text,mn:d.mn,md:d.md,rout:(SS.routineAt(ip)||{}).name||"(未在册)"}); } }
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
/* P5b123 修注（潜在缺陷封堵·已发表账面不受影响）：cpu.compiled 跨 Machine 共享，
 *   多 boot 带旧包装滞留＝嵌套虚增（P5b122 §1d 机理）。p121 已发表读数全部来自 boots=1
 *   窄窗（含 play_l12 的 0..6000 窗）⇒ 无一受累；本修只为将来整带复用不再踩坑。
 *   幂等挂钩：认得自家包装（WeakSet）则重绑首次抓的干净原件。 */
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
const PLANT_N=parseInt(arg("plant","0"),10);
const FORCEV=arg("force1c",null),FORCE=FORCEV===null?null:parseInt(FORCEV,16);
const FORCE_SITE=parseInt(arg("ldasite","105bf"),16);
const TAPE=arg("tape","tapes/tape_play1.json");
const F0=parseInt(arg("from","0"),10),N=parseInt(arg("frames","6000"),10),MODE=arg("mode","passthrough");
if(!fs.existsSync(TAPE)&&fs.existsSync(path.join(WS,TAPE))) {}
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
      if(NEVENT>0&&EVENTS.length<NEVENT) EVENTS.push(row);
      if(PLANTING){ plantRec++; bump("plant_post",h2(post));
        if(NEVENT>0&&EVENTS.length<NEVENT) EVENTS.push(Object.assign({planted:true},row));
        return owr(addr,value); }
      ACC++;
      FRAME_WRITES.add(addr);
      if(MUT!=="stalelast") LAST.set(addr,{ip:r?h5(r.ip):null,f:frame,i:SEQ,post:h2(post),txt:r?r.txt:null});
      if(r&&addr>=BLO){                              // 装载源归因：写手之前最近的装载指令读哪一格
        const fd=feederOf2(r.ip);
        if(fd&&fd.md==="z"&&ZP.indexOf(fd.zp)>=0){
          const sc=fd.zp,v=ram[sc]&0xff;
          const cls=(pendingForce&&FORCE_ZP===sc)?"forced_plant":attrOf(sc,v);
          T("SRC_attr_"+cls); bump("src_attr_"+h4(sc),cls);
          bump("src_writer_"+h4(sc),cls==="channel_write"?String(LAST.get(sc).ip):cls);
          bump("src_pair_"+h4(sc)+"@"+h5(r.ip),cls+":"+h2(post)); } }
      bump("cell_post_"+row.cell,h2(post)); bump("cell_pre_"+row.cell,h2(pre));
      if(addr>=BLO){ push("bandwrite",row);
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
      const x=cpu.x,ea=BLO+x,st=0x0359+x;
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
  /* PC2 窗口式摆值：在指定 `lda $zp` 站点前把源格摆成 hh，紧随的第一次本段写入落账后立刻还原。
   · 装载站点必须是块入口（块内站点永不触发 ⇒ forced_sets 会是 0，等于空跑，本批把它当失败报）。
   · A 在 lda 时已取到值，还原发生在总线写之后 ⇒ 不影响这一次写入，也不外溢到后续读点。*/
  if(FORCE!==null){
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
if(FORCE!==null) ID.I9_force_sets_gt_zero=[forcedSets>0?1:0,1];
ID.I10_force_hits_eq_sets=[forcedHits,forcedSets];
ID.I11_force_restores_eq_sets=[forcedRestores+(TOT.force_restore_at_frame_end||0),forcedSets];
const FAIL=Object.entries(ID).filter(([,v])=>new Set(v.map(String)).size!==1).map(([k])=>k);
const OUT={schema:"dd2-p5b121-st61-writes/v3",mutate:MUT,tape:TAPE,tape_abs:TAPEP,srcSha,from:F0,frames:N,mode:MODE,
  tape_frames_total:FR.length,boots,
  watch:{band:h4(BLO)+".."+h4(BLO+NCELL-1),zp:ZP.map(x=>h4(x))},
  static_write_candidates:STATIC.w.length,static_read_candidates:STATIC.rd.length,
  read_sites:STATIC.rd.filter(x=>x.md!=="z").map(x=>h5(x.ip)+"  "+x.txt+"  ["+x.rout+"]"),
  loader_sites:STATIC.rd.filter(x=>x.md==="z").map(x=>h5(x.ip)+"  "+x.txt+"  ["+x.rout+"]"),
  hooks_no_hit:NOHIT,active_sites:sites.length,rows:ROWS,na:NA,totals:TOT,
  domain5,plant:{n:PLANT_N,recorded:plantRec,post_hist:HIST.plant_post||{}},
  force:{val:FORCE===null?null:h2(FORCE),lda_site:h5(FORCE_SITE),zp_cell:FORCE_ZP===null?null:h4(FORCE_ZP),
    sets:forcedSets,restores:forcedRestores,hits:forcedHits,body_touched:forceBodyTouched,
    frame_end_restores:TOT.force_restore_at_frame_end||0,same_value_noop:TOT.force_noop_same_value||0,
    hit_sites:HIST.force_hit_site||{}},
  sites,
  cell_post_domain:CELLADDRS.map(a=>h4(a)+" ("+NAME(a)+") "+Object.entries(histOf("cell_post_"+NAME(a))).map(([k,v])=>k+":"+v).join(" ")),
  cell_pre_domain:CELLADDRS.map(a=>h4(a)+" ("+NAME(a)+") "+Object.entries(histOf("cell_pre_"+NAME(a))).map(([k,v])=>k+":"+v).join(" ")),
  decision_sites:DECISION.map(d=>h5(d.ip)+" "+d.tag),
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
