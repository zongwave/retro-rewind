"use strict";
/* P5b36 三段距离比较的 16 位操作数与阈值的「最后写者」 动态层采集器（纯取证，零规则落地；
 * 不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom；
 * 不改 tools/hitgate.js／proxsite.js，本文件独立）。
 *
 * 本量具只**记现场、不复算**：写者值的独立复算在 evidence/p5b36_recompute.py（自带 6502 解码，两份实现互查）。
 * 记账口径（与 P5b34/P5b35 不同处）：
 *   · 24 格（$08–$0D $0E–$13 $1D–$22 $23–$28）的写入**不逐条入库**，改为维护 lastW[24]，
 *     在每个比较事件里把「相关格的最后写者」整体快照出去（写者直方图单独汇总），
 *     否则 $20/$0c 这类全局 scratch 的写入量会把 jsonl 撑爆。
 *   · 入口类事件的 pre 里带 **carryPre**（进例程时的 C）：record8 的开头三条指令不动 C，
 *     外壳在 ph$0b40e/0b410/0b412/0b413 处块边界返回的调用，其 post 的 C 只能由 carryPre 复算，
 *     早期版本没采这个字段，导致 29 例「前缀 C 无法判定」（见 evidence md §5）。
 *   · 每次 record8 调用／指针门调用／装载臂调用发一个 eid，落在该调用时间区间内的写者带 eid，
 *     于是「本迭代 record8(X=6)」「上次装载臂」这类新鲜度归属可以直接比 eid 序号。
 * 挂点（全部来自本批静态层 tools/awrite_static.js [V1]/[V2] 与 P5b34 [G1]/P5b35 [H7]）：
 *   [IT] ph$0ad3d 内环每对迭代起点（object_scan_driver 中段）
 *   [P]  ph$0b3d8 pair_table_ptr_gate 入口（idiom 外壳入口址⇒一次调用跑完整段，pre/post 同口径）
 *   [R]  ph$0b40c record8_load_recenter 入口（同上；带 $1C/$1B/记录指针/8 字节记录/相机基/关卡基/镜像位/12 格 pre→post）
 *   [A]  ph$0adc6 dual_slot_emit_stage 入口（带两槽 $43/$0063/$030F/$05 与 12 格 pre→post）
 *   [C]  六条比较路各自的**首个操作数装载址**（记 24 格快照＋lastW 归属）
 *   [D]  六条比较路各自的**判定 cmp**（记差值 $29:$2A、当时阈值、C/Z）
 *   [G]  ph$0ad73 jsr $b210 前（闸门调用现场，与 P5b34 互校）；[E] ph$0ad78 jsr $adc6 前（装载站调用）
 *   [W]  仅记录**链外/非 record8/非装载臂**写手落到 24 格的事件（稀少的第三方写手才需要逐条）
 *   [INT] interruptSequence 唯一入口
 * 纪律：观测一律在 orig(c) 之前取（post 字段单列）；idiom **入口址**挂钩会一次跑完整条例程（loader_family.js
 *      已记录的量具事实），故入口类事件只作 pre/post 两端用，链内顺序看 [C]/[D]；手柄与 pokes 都必须喂；
 *      自检含「每层计数非零」，零事件先区分「采集失效」与「本带真无样本」。
 * 用法: node tools/awrite.js --tape tape_advL4 --frames 11200 --win 0-11200 --json /tmp/aw.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>typeof v==="number"?v:parseInt(v,10);
const N=NUM(arg("--frames","11200"));
const [S0,S1]=arg("--win","0-"+N).split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
/* 无副作用读（本批量具自我纠错）：bus.read() 会 cycles++、可能触发 apu.catchUp，
 * 并改写 dataBus／dmaNeedHalt——用它在钩子里读间址记录字节会给机器注入**幽灵总线周期**，
 * 使本采集与 proxsite／hitgate（只用 m[] 快照）不在同一条时间轴上
 * （实测同一 jsr 的帧归属差 1 帧，advL4 f4468／f8981 两例）。
 * 这里复刻 bus.read 的 ROM 分支（含 codeConst 抹零补偿与 MMC3 槽位 %n8 回绕）但不记周期。 */
const readPlain=(a)=>{ if(a>=0x8000){ const mmc3=bus.mmc3, n8=mmc3.mm.prg8k.length;
    const cc=bus.codeConst[(mmc3.prg[(a-0x8000)>>13]%n8)*0x2000+(a&0x1FFF)];
    return ((cc>=0?cc:m[a])&0xff); } return m[a]&0xff; };
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const zt=(z)=>"$"+z.toString(16).padStart(2,"0");
/* ── 24 格与角色（口径＝tools/awrite_static.js [V2]）─────────────────────────── */
const CELLS=[0x08,0x09,0x0a,0x0b,0x0c,0x0d,0x0e,0x0f,0x10,0x11,0x12,0x13,
  0x1d,0x1e,0x1f,0x20,0x21,0x22,0x23,0x24,0x25,0x26,0x27,0x28];
const CIDX=new Map(CELLS.map((z,i)=>[z,i]));
const CHAIN=new Set(["timer_clear_if_flag34_8","object_scan_driver","pair_table_ptr_gate",
  "record8_load_recenter","hit_target_gate_b14b","slot_presence_mask_apply","obj_state_gate_b210",
  "proximity_hit_detect","dual_slot_emit_stage","object_state_predicate","abs_delta_vs_four"]);
const R8=new Set(["record8_load_recenter","pair_table_ptr_gate"]);
const ARM=new Set(["dual_slot_emit_stage"]);
const PATHS=[
  {id:"s0c1",al:0x0e,ah:0x0f,bl:0x08,bh:0x09,tp:0x1c,tn:0x10,rd:0x0b21e,dec:0x0b23a,neg:0x0b22d},
  {id:"s0c2",al:0x11,ah:0x12,bl:0x0b,bh:0x0c,tp:0x0d,tn:0x13,rd:0x0b242,dec:0x0b25e,neg:0x0b24f},
  {id:"s1c1",al:0x0e,ah:0x0f,bl:0x1d,bh:0x1e,tp:0x1f,tn:0x10,rd:0x0b280,dec:0x0b29c,neg:0x0b28f},
  {id:"s1c2",al:0x11,ah:0x12,bl:0x20,bh:0x21,tp:0x22,tn:0x13,rd:0x0b2a4,dec:0x0b2c0,neg:0x0b2b3},
  {id:"s2ca",al:0x23,ah:0x24,bl:0x08,bh:0x09,tp:0x0a,tn:0x25,rd:0x0b2e2,dec:0x0b2fe,neg:0x0b2f1},
  {id:"s2cb",al:0x26,ah:0x27,bl:0x0b,bh:0x0c,tp:0x0d,tn:0x28,rd:0x0b306,dec:0x0b322,neg:0x0b315}];
const SIDE=(z)=>((z>=0x0e&&z<=0x13)||(z>=0x23&&z<=0x28))?6:(((z>=0x08&&z<=0x0d)||(z>=0x1d&&z<=0x22))?0:-1);
/* ── 挂钩自检 ───────────────────────────────────────────────────────────────── */
const WANT={0x0ad3d:"bit",0x0b3d8:"ldx",0x0b40c:"ldx",0x0adc6:"ldx",0x0ad73:"jsr",0x0ad78:"jsr",
  0x0b21e:"lda",0x0b23a:"cmp",0x0b242:"lda",0x0b25e:"cmp",0x0b280:"lda",0x0b29c:"cmp",
  0x0b2a4:"lda",0x0b2c0:"cmp",0x0b2e2:"lda",0x0b2fe:"cmp",0x0b306:"lda",0x0b322:"cmp"};
for(const k of Object.keys(WANT).map(Number)){ const d=SS.dec(k);
  if(!(d&&d.mn===WANT[k])) throw new Error("挂点自检失败 "+hex5(k)+" 应="+WANT[k]+" 实="+(d&&d.text)); }
const logs=[],miss=[]; let seq=0, frame=0, lap=-1, ic=0, eid=0, iter=0, curIter=0, icnt=0;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const iseqProto=Object.getPrototypeOf(cpu).interruptSequence;
Object.getPrototypeOf(cpu).interruptSequence=function(vector){
  icnt++;
  if(inWin(frame)) logs.push({s:seq++,t:"INT",f:frame,lap,iter:curIter,vector:vector.toString(16),
    pc:hex5(cpu.physOf(cpu.pc)),v1c:m[0x1c],v1b:m[0x1b]});
  return iseqProto.call(this,vector); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_fn",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
/* ── 写手反解（含间址；own 归属；lastW 归属）─────────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const md=d.md; let ea=null, base=null, idx="";
    if(md==="z"){ ea=d.zp; base=d.zp; }
    else if(md==="X"||md==="Z"){ ea=(d.zp+x)&0xff; base=d.zp; idx="X"; }
    else if(md==="Y"){ ea=(d.zp+y)&0xff; base=d.zp; idx="Y"; }
    else if(md==="a"){ ea=d.abs; base=d.abs; }
    else if(md==="A"){ ea=(d.abs+x)&0xffff; base=d.abs; idx="X"; }
    else if(md==="B"){ ea=(d.abs+y)&0xffff; base=d.abs; idx="Y"; }
    else if(md==="J"){ base=d.zp; const p=m[base]|(m[(base+1)&0xff]<<8); ea=(p+y)&0xffff; base=p; idx="(z),Y"; }
    if(ea===null||((ea&0xffff)!==addr)) continue;
    return {ip,txt:d.text,mn:d.mn,md,base,idx}; }
  return null; }
let inR8=null, inArm=null; const lastW=new Array(CELLS.length).fill(null);
const wHist={}, unres={}, wTotal=new Array(CELLS.length).fill(0);
const pushW=(z,v,pre,ctx)=>{ const i=CIDX.get(z); wTotal[i]++;
  const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,z,cpu.x,cpu.y);
  const ip=r?r.ip:null, own=ip!==null?((SS.routineAt(ip)||{}).name||null):null;
  const key=(ip!==null?hex5(ip):"ph$???@"+hex5(ph))+" "+(r?r.txt:"(未反解)")+" ["+(own||"(无主)")+"]";
  wHist[key]=(wHist[key]||0)+1;
  if(r) wHist.$RESOLVED=(wHist.$RESOLVED||0)+1; else { unres[key]=(unres[key]||0)+1; }
  const rec={ip:ip!==null?hex5(ip):null,txt:r?r.txt:"(未反解)",md:r?r.md:null,own,
    pc:hex5(ph),v,pre,x:cpu.x,y:cpu.y,a:cpu.a,s1b:m[0x1b],s1c:m[0x1c],s19:m[0x19],s1a:m[0x1a],
    f:frame,lap,iter:curIter,s:seq,eid:inR8?inR8.eid:(inArm?inArm.eid:null),
    src:inR8?("R8:e"+inR8.eid):(inArm?("ARM:e"+inArm.eid):((own&&CHAIN.has(own))?"CHAIN:"+own:"OFF"))};
  lastW[i]=rec; return rec; };
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(inWin(frame)&&addr<0x100&&CIDX.has(addr)){ pushW(addr,value,m[addr]); }
  return ow(addr,value); };
/* ── [IT] 内环迭代起点 ──────────────────────────────────────────────────────── */
hook(0x0ad3d,(c,orig)=>{ if(inWin(frame)){ iter++; curIter=iter;
    logs.push({s:seq++,t:"IT",f:frame,lap,iter,s19:m[0x19],s1a:m[0x1a],v04:m[0x04],v05:m[0x05],v1c:m[0x1c]}); }
  orig(c); });
/* ── [P] 指针门调用（入口址＝idiom 外壳：pre 在入口、post 在整段跑完）─────────── */
hook(0x0b3d8,(c,orig)=>{ const on=inWin(frame); const pre={v04:m[0x04],s1b:m[0x1b],s1c:m[0x1c],s19:m[0x19],s1a:m[0x1a]};
  const q={spPre:cpu.sp&0xff,irqPre:icnt,carryPre:c.c?1:0,pendPre:(cpu.pendingNmi?1:0)|(cpu.pendingIrq?2:0)};
  orig(c); if(!on) return;
  q.spPost=cpu.sp&0xff; q.irqPost=icnt; q.pcPost=hex5(cpu.physOf(cpu.pc));
  q.pendPost=(cpu.pendingNmi?1:0)|(cpu.pendingIrq?2:0); q.fePost=ours.ppu.frameEnded?1:0;
  logs.push({s:seq++,t:"P",f:frame,lap,iter:curIter,...pre,...q,post04:m[0x04],s2b:m[0x2b],s2c:m[0x2c],
    carry:c.c?1:0}); });
/* ── [R] record8 调用（本批核心事件）────────────────────────────────────────── */
const R12=(X)=>{ const o=[]; for(const z of [8,9,0x0a,0x0b,0x0c,0x0d,0x1d,0x1e,0x1f,0x20,0x21,0x22]) o.push(m[z+X]); return o; };
hook(0x0b40c,(c,orig)=>{ const on=inWin(frame); if(!on){ orig(c); return; }
  const X=m[0x1c], B=m[0x1b], ptr=m[0x2b]|(m[0x2c]<<8);
  const rec=[]; for(let i=0;i<8;i++) rec.push(readPlain((ptr+i)&0xffff));
  const pre={eid:++eid,X,B,ptr,rec,
    camLo:m[0x00ad+B],camHi:m[0x00b6+B],baseLo:m[0x0077+B],baseHi:m[0x0080+B],c7:m[0x00c7+B],
    v04:m[0x04],v05:m[0x05],s19:m[0x19],s1a:m[0x1a],pre12:R12(X),f:frame,lap,iter:curIter};
  pre.spPre=cpu.sp&0xff; pre.irqPre=icnt; pre.carryPre=c.c?1:0; pre.pendPre=(cpu.pendingNmi?1:0)|(cpu.pendingIrq?2:0);
  const savedR=inR8; inR8={eid:pre.eid}; orig(c); inR8=savedR;
  logs.push({s:seq++,t:"R",...pre,post12:R12(X),post04:m[0x04],carry:c.c?1:0,s2b:m[0x2b],s2c:m[0x2c],
    spPost:cpu.sp&0xff,irqPost:icnt,pcPost:hex5(cpu.physOf(cpu.pc)),
    pendPost:(cpu.pendingNmi?1:0)|(cpu.pendingIrq?2:0),fePost:ours.ppu.frameEnded?1:0}); });
/* ── [A] 装载臂调用 ─────────────────────────────────────────────────────────── */
const A12=()=>{ const o=[]; for(const z of [0x0e,0x0f,0x10,0x11,0x12,0x13,0x23,0x24,0x25,0x26,0x27,0x28]) o.push(m[z]); return o; };
hook(0x0adc6,(c,orig)=>{ const on=inWin(frame); if(!on){ orig(c); return; }
  const s19=m[0x19], s1a=m[0x1a];
  const pre={eid:++eid,s19,s1a,v05:m[0x05],v04:m[0x04],s1b:m[0x1b],s1c:m[0x1c],
    src19:[m[0x43+s19],m[0x0063+s19],m[0x030f+s19]],src1a:[m[0x43+s1a],m[0x0063+s1a],m[0x030f+s1a]],
    pre12:A12(),f:frame,lap,iter:curIter};
  pre.spPre=cpu.sp&0xff; pre.irqPre=icnt; pre.carryPre=c.c?1:0; pre.pendPre=(cpu.pendingNmi?1:0)|(cpu.pendingIrq?2:0);
  const savedA=inArm; inArm={eid:pre.eid}; orig(c); inArm=savedA;
  logs.push({s:seq++,t:"A",...pre,post12:A12(),post05:m[0x05],
    spPost:cpu.sp&0xff,irqPost:icnt,pcPost:hex5(cpu.physOf(cpu.pc)),
    pendPost:(cpu.pendingNmi?1:0)|(cpu.pendingIrq?2:0),fePost:ours.ppu.frameEnded?1:0}); });
/* ── [C] 六路比较：首个操作数装载址（24 格快照＋lastW 归属）─────────────────── */
const sidemap=(arr)=>{ const o={}; for(const z of arr) o[zt(z)]={v:m[z],w:lastW[CIDX.get(z)]}; return o; };
for(const p of PATHS) hook(p.rd,(c,orig)=>{ if(inWin(frame))
    logs.push({s:seq++,t:"C",path:p.id,f:frame,lap,iter:curIter,s19:m[0x19],s1a:m[0x1a],s1b:m[0x1b],
      s1c:m[0x1c],v04:m[0x04],v05:m[0x05],
      cells:sidemap([p.al,p.ah,p.bl,p.bh,p.tp,p.tn])});
  orig(c); });
/* ── [D] 六路判定 cmp（差值＋阈值＋标志）───────────────────────────────────── */
for(const p of PATHS) hook(p.dec,(c,orig)=>{ if(inWin(frame))
    logs.push({s:seq++,t:"D",path:p.id,f:frame,lap,iter:curIter,dlo:m[0x29],dhi:m[0x2a],
      thr:(p.id==="s0c1"?m[0x1c]:m[0x1b]),thrAddr:p.id==="s0c1"?"$1c":"$1b",
      s1b:m[0x1b],s1c:m[0x1c],cflag:c.c?1:0,zflag:c.z?1:0,v05:m[0x05]});
  orig(c); });
/* ── [G]/[E] 闸门调用与装载站调用（与 P5b34/P5b33 口径互校）─────────────────── */
for(const [ph,tag] of [[0x0ad73,"G"],[0x0ad78,"E"]])
  hook(ph,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:tag,f:frame,lap,iter:curIter,
      s19:m[0x19],s1a:m[0x1a],v04:m[0x04],v05:m[0x05],s1b:m[0x1b],s1c:m[0x1c],
      cells:CELLS.map((z)=>m[z]),
      snap:(tag==="G"?CELLS.reduce((o,z)=>{ o[zt(z)]={v:m[z],w:lastW[CIDX.get(z)]}; return o; },{}):undefined)});
    orig(c); });
/* ── 主循环（磁带口径同 P5b33–P5b35：手柄＋pokes 都必须喂）─────────────────── */
for(;frame<N;frame++){
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
fs.writeFileSync(arg("--json","/tmp/awrite.jsonl"),
  logs.sort((a,b)=>a.s-b.s).map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总 ───────────────────────────────────────────────────────────────────── */
const L=(s="")=>console.log(s);
const cnt=(t)=>logs.filter((l)=>l.t===t).length;
const by=(t)=>logs.filter((l)=>l.t===t);
L("# P5b36 距离比较操作数最后写者 动态层  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"  挂钩缺失="+miss.length);
L("");
L("## [Q0] 逐层计数自检（任何一层为 0 ⇒ 先区分「采集失效」与「本带真无样本」：看上游站计数）");
const G=[["IT 内环迭代",cnt("IT")],["P 指针门调用",cnt("P")],
  ["R record8 调用（X=0/X=6）",[by("R").filter((l)=>l.X===0).length,by("R").filter((l)=>l.X===6).length,by("R").filter((l)=>l.X!==0&&l.X!==6).length]],
  ["R 记录指针为零（carry=1）",by("R").filter((l)=>l.carry===1).length],
  ["A 装载臂调用",cnt("A")],["C 比较装载事件（逐路）",PATHS.map((p)=>cnt("C")&&by("C").filter((l)=>l.path===p.id).length)],
  ["D 判定事件（逐路）",PATHS.map((p)=>by("D").filter((l)=>l.path===p.id).length)],
  ["G 闸门调用",cnt("G")],["E 装载站调用",cnt("E")],["INT",cnt("INT")]];
for(const [n,v] of G) L("  ["+n+"] ＝ "+JSON.stringify(v));
L("");
L("## [Q1] 24 格写入总量与写手直方图（动态 census；反解失败单列）");
for(let i=0;i<CELLS.length;i++) L("  "+zt(CELLS[i])+" 写入 "+String(wTotal[i]).padStart(8)+
  "   最后写者归属（按 src 分类）＝"+JSON.stringify(by("C").filter((l)=>l.cells[zt(CELLS[i])]).reduce((o,l)=>{
    const w=l.cells[zt(CELLS[i])].w; const k=w?(w.src||"?"):"(窗口前无写手)"; o[k]=(o[k]||0)+1; return o;},{})));
const top=Object.entries(wHist).filter(([k])=>k!=="$RESOLVED").sort((a,b)=>b[1]-a[1]).slice(0,25);
L("  直方图 top25（写指令×归属×次数，含链外）＝");
for(const [k,v] of top) L("    "+String(v).padStart(8)+"  "+k);
L("  反解成功＝"+(wHist.$RESOLVED||0)+"  反解失败站数＝"+Object.keys(unres).length+" 失败总数＝"+
  Object.values(unres).reduce((a,b)=>a+b,0));
if(Object.keys(unres).length) for(const [k,v] of Object.entries(unres).sort((a,b)=>b[1]-a[1]).slice(0,10)) L("    ✗ 未反解 "+String(v).padStart(7)+"  "+k);
L("");
L("## [Q2] record8 调用形态（X×$1B×半段空记录）");
const R=by("R"); const form={};
for(const l of R){ const k="X="+l.X+" h1空="+((l.rec[0]===0x7f)?1:0)+" h2空="+((l.rec[4]===0x7f)?1:0)+" ptr0="+(l.carry===1?1:0);
  form[k]=(form[k]||0)+1; }
L("  形态分布＝"+JSON.stringify(form));
const bcnt={}; for(const l of R) bcnt["X="+l.X+" $1B="+l.B]=(bcnt["X="+l.X+" $1B="+l.B]||0)+1;
L("  X×$1B 分布＝"+JSON.stringify(bcnt));
L("  X=0 调用里 $1B==$19 的比例＝"+R.filter((l)=>l.X===0&&l.B===l.s19).length+"/"+R.filter((l)=>l.X===0).length+
  " ；X=6 调用里 $1B==$1A 的比例＝"+R.filter((l)=>l.X===6&&l.B===l.s1a).length+"/"+R.filter((l)=>l.X===6).length);
L("");
L("## [Q3] 比较时刻的最后写者归属（本批主问题）");
for(const p of PATHS){ const cs=by("C").filter((l)=>l.path===p.id); if(!cs.length) continue;
  for(const role of ["al","ah","bl","bh","tp","tn"]){ const z=p[role]; const o={};
    for(const l of cs){ const w=l.cells[zt(z)]&&l.cells[zt(z)].w; const k=w?(w.src+" "+(w.ip||"?")+" "+(w.txt||"")):"(窗口前无写手)";
      o[k]=(o[k]||0)+1; }
    L("  "+p.id+" "+role+" "+zt(z)+" ＝ "+JSON.stringify(Object.entries(o).sort((a,b)=>b[1]-a[1]).slice(0,4))); }
  const fr={}; for(const l of cs){ const w=l.cells[zt(p.al)].w; if(!w) continue;
    const k=(l.iter-w.iter===0)?"同迭代":(l.iter-w.iter===1?"上一迭代":"更早("+(l.iter-w.iter)+")"); fr[k]=(fr[k]||0)+1; }
  L("     ⟂ A 低格写者的迭代距离（相对本比较所属内环迭代）＝"+JSON.stringify(fr)); }
L("");
L("## [Q4] 装载臂与 record8 的先后（同迭代内）");
{ const A=by("A"); let sameIterR8after=0, noR8=0; const setR=new Set(R.filter((l)=>l.X===6).map((l)=>l.iter));
  for(const a of A){ if(setR.has(a.iter)) sameIterR8after++; else noR8++; }
  L("  装载臂调用 "+A.length+" 次；其中同一内环迭代内先跑过 record8(X=6) 的＝"+sameIterR8after+"，没有＝"+noR8);
  const armBoth={ }; for(const a of A){ const k="bit1="+((a.v05>>1)&1)+" bit2="+((a.v05>>2)&1); armBoth[k]=(armBoth[k]||0)+1; }
  L("  装载臂入口 $05 bit1/bit2 分布（决定两臂是否跑）＝"+JSON.stringify(armBoth)); }
L("");
if(miss.length) L("## ⚠ 挂钩缺失清单＝"+JSON.stringify(miss));
