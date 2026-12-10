"use strict";
/* P5c5 「六个按槽数组」最后两条的动态层：$00C7,x 的写者全归属 ＋ $03F5,Y 的写入通道裁决。
 * 纯取证，零规则落地：不命名 R-*、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom。
 *
 * 静态层（tools/entity_static.js）给出的两个待裁问题：
 *   Q1 $00C7 的 A 层写手有 81 条已证站（跨 anim_/pose7_/state_/cmd_ 几十个例程）＋4 条 B 层溢出候选，
 *      带内到底哪些站真的在写、写到哪个槽、索引域是不是 0..6 —— 全部要动态归属，且要求**零未归属**。
 *   Q2 $03F5 在整张 PRG 图像内**没有任何基址落在本窗内的写手**，唯一够得着的三条是
 *      ph$0b26f/ph$0b2d1/ph$0b333 的 sta $03ee,X（需要 X≥7，而 feeder 候选给的是 $19/$1A）。
 *      ⇒ 本批用 bus.write 全采集直接判「带内 $3F5..$3FB 有没有被写过」，并同时在谓词入口记
 *        f1 实际读到的值——两条独立观测量对同一个问题互相校验。
 * 观测层：
 *   [T] 逻辑 tick 入口（slot_state_tick_806e）：七槽 × 六条数组的全量快照（重放闭合的锚点）
 *   [B] 谓词入口（object_state_predicate $B394）：Y=$1B 与六个字段的实际读数＋返回进位
 *   [W] 写入面：三个窗口 $3C..$50 / $BF..$CD / $3E0..$3FF 的**每一次** bus.write，
 *       反解写指令起点＋所属例程＋前后值＋X/Y 实值＋两层调用者＋当时的 $19/$1A/$1B/$1C
 *   [F] 帧末快照（与 [T] 同形，用于帧内先后与帧边界归属核对）
 *   [PK] 磁带 pokes 不经 bus.write，单独记账（否则重放必失配）
 * 主证＝**按写事件重放**：把 [W] 按 seq 重放进六条数组，逐 [T]/[F] 快照比对；漏一个写手必然失配。
 * 纪律：入口址挂钩会一次跑完整条例程 ⇒ [T]/[B] 只作两端用；RMW 一次执行产两条 bus.write，
 *      重放天然正确；taken/归属一律用 cpu.physOf。
 * 用法: node tools/entity_life.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/x.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const N=NUM(arg("--frames","6000"));
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const NSLOT=7;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const ARRAYS=[{n:"$003C",b:0x3c},{n:"$0043",b:0x43},{n:"$004A",b:0x4a},
  {n:"$00BF",b:0xbf},{n:"$00C7",b:0xc7},{n:"$03F5",b:0x3f5}];
const WINDOWS=[{b:0x3c,len:0x51-0x3c},{b:0xbf,len:0xce-0xbf},{b:0x3e0,len:0x400-0x3e0}];
const inWinAddr=(a)=>WINDOWS.some(w=>a>=w.b&&a<w.b+w.len);
let seq=0, ic=0, frame=0, lap=-1, tickCall=0;
const L0=(x)=>process.stderr.write(x+"\n");
const logs=[], miss=[];
/* ── 指令反解（含内存形 RMW；口径同 P5b22 bit4a_life）──────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ if(ph<0) return null; for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue; const md=d.md; let ea=null;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    /* 间接写 (zp),Y（SS.dec 的 md==="J"）。不补这一条，开机那次页 3 顶端填充只能显示成「未反解」，
     * 还得靠静态层交叉指认；补了它就是直接命中的写指令证据（本批自我纠错①的修复）。*/
    else if(md==="J") ea=((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff;
    if(ea===null||ea!==addr) continue;
    const base=(md==="a"||md==="A"||md==="B")?d.abs:d.zp,
          idx=(md==="X"||md==="Z")?"X":(md==="Y"||md==="J"?"Y":"");
    return {ip,txt:d.text,mn:d.mn,md,base,idx,off:addr-base}; }
  return null; }
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const jsrPh=cpu.physOf((r-2)&0xffff); const own=jsrPh>=0?(SS.routineAt(jsrPh)||{}).name:null;
  return {r:r.toString(16),ph:jsrPh>=0?hex5(jsrPh):null,own:own||null}; };
/* ── 快照 ─────────────────────────────────────────────────────────────────── */
const snap=()=>{ const o={}; for(const a of ARRAYS){ const q=[]; for(let i=0;i<NSLOT;i++) q.push(m[a.b+i]); o[a.n]=q; } return o; };
const ctx=()=>({v19:m[0x19],v1a:m[0x1a],v1b:m[0x1b],v1c:m[0x1c],v3b:m[0x3b],v6c:m[0x6c+m[0x1b]]});
/* ── 挂钩 ─────────────────────────────────────────────────────────────────── */
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; const pc=cpu.pc;
  if(pc===0xed88&&cpu.physOf(pc)===0x10000+pc) lap++;
  if(oe) oe(); };
/* [T] 逻辑 tick 入口 */
const TICK=SS.routineByName.get("slot_state_tick_806e");
if(!hook(TICK.entry,(c,orig)=>{ tickCall++;
  if(inWin(frame)) logs.push({s:seq++,t:"T",f:frame,lap,tk:tickCall,ic,...ctx(),q:snap()});
  orig(c); })) miss.push({neg:"tick_hook_fail"});
/* [B] 谓词入口：字段实际读数。**返回进位的可靠通道另设 [P]**
 * 口径教训（本批自我纠错）：入口址挂钩一次跑完整条例程，**还可能一路跑过 RTS 继续执行调用方代码**
 * ⇒ 在 orig() 之后读到的 c 不保证是 $B394 的返回进位。故进位判据移到「jsr $b394 之后的那条 bcs」
 * （[P] 层，与 P5b37 的 B6 钩点同一口径）；[B] 只保留「入口现场＝六个字节的实读」，
 * 其进位改名 clate，只作量具对照，不作判据。*/
const PRED=SS.routineByName.get("object_state_predicate");
let predN=0;
if(!hook(PRED.entry,(c,orig)=>{ const Y=m[0x1b]; const pre={}; for(const a of ARRAYS) pre[a.n]=m[a.b+Y];
    const cs=callInfo(0);
    orig(c); predN++;
    if(inWin(frame)){ const post={}; for(const a of ARRAYS) post[a.n]=m[a.b+Y];
      logs.push({s:seq++,t:"B",f:frame,lap,tk:tickCall,ic,Y,pre,post,clate:c.c?1:0,
        site:cs?cs.ph:null,siteOwn:cs?cs.own:null}); } })){
  miss.push({neg:"pred_hook_fail"}); }
/* [P] 返回进位的可靠观测点：三处 jsr $b394 之后的第一条指令（静态扫描给出，全是 bcs）。*/
const predRetSites=[];
for(let ph=0;ph<0x40010;ph++){ const d=SS.dec(ph);
  if(d&&d.mn==="jsr"&&d.abs===0xb394) predRetSites.push({jsr:ph,after:ph+3,
    next:SS.dec(ph+3)?SS.dec(ph+3).text:"?",own:(SS.routineAt(ph)||{}).name||null}); }
let predRetN=0;
for(const st of predRetSites){ if(!hook(st.after,(c,orig)=>{ predRetN++;
    if(inWin(frame)){ const Y=m[0x1b]; const pre={}; for(const a of ARRAYS) pre[a.n]=m[a.b+Y];
      logs.push({s:seq++,t:"P",f:frame,lap,tk:tickCall,ic,Y,pre,c:c.c?1:0,
        site:hex5(st.jsr),siteOwn:st.own}); } orig(c); }))
    miss.push({neg:"pred_ret_hook_fail",site:hex5(st.after),own:st.own}); }
L0("jsr $b394 站点="+predRetSites.map(x=>hex5(x.jsr)+"→观测点 "+hex5(x.after)+
   " ["+x.own+"] "+x.next).join("  |  "));
/* [R] 记录域装载层：jsr $b3d8 的「组基→行指针→8 字节行」双层间接 ＋ 装载面现场。
 * 口径沿用 [P] 的教训：返回进位只在「jsr 之后的那条指令」上读；入口址挂钩**只用来取装载前的
 * 目标格现场**（那里读 pre 是安全的，读 orig() 之后的状态不安全）。
 * 站点由静态扫描全图给出（tools/record_domain_static.js [S5] 同一口径），不靠注释。*/
const recSites=[];
for(let ph=0;ph<0x40010;ph++){ const d=SS.dec(ph);
  if(d&&d.mn==="jsr"&&d.abs===0xb3d8) recSites.push({jsr:ph,after:ph+3,
    next:SS.dec(ph+3)?String(SS.dec(ph+3).text).trim():"?",own:(SS.routineAt(ph)||{}).name||null}); }
let recN=0,recPreBal=0;
const cellSnap=(X)=>{ const o={}; for(let k=0;k<6;k++){
    o["c"+(0x08+X+k).toString(16)]=m[0x08+X+k]; o["c"+(0x1d+X+k).toString(16)]=m[0x1d+X+k]; } return o; };
const recPre=[];
const GATE=SS.routineByName.get("pair_table_ptr_gate");
if(!hook(GATE.entry,(c,orig)=>{ recPreBal++;
  recPre.push({f:frame,inw:inWin(frame),X:m[0x1c],pre:cellSnap(m[0x1c]),
    grp0:m[0x29]|(m[0x2a]<<8),row0:m[0x2b]|(m[0x2c]<<8)});
  orig(c); })) miss.push({neg:"rec_gate_hook_fail"});
for(const st of recSites){ if(!hook(st.after,(c,orig)=>{ recN++;
    const p=recPre.pop();
    if(p) recPreBal--;
    if(inWin(frame)){ const Y=m[0x1b],X=m[0x1c];
      logs.push({s:seq++,t:"R",f:frame,lap,tk:tickCall,ic,site:hex5(st.jsr),siteOwn:st.own,
        c:c.c?1:0,Y,v19:m[0x19],v1a:m[0x1a],v1c:X,
        bf:m[0xbf+Y],c7:m[0xc7+Y],
        grp:m[0x29]|(m[0x2a]<<8),row:m[0x2b]|(m[0x2c]<<8),
        preGrp:p?p.grp0:null,preRow:p?p.row0:null,
        cam:[m[0xad+Y],m[0xb6+Y]],base:[m[0x77+Y],m[0x80+Y]],
        pre:(p&&p.inw)?p.pre:null,post:cellSnap(X),preF:p?p.f:null}); }
    orig(c); }))
    miss.push({neg:"rec_ret_hook_fail",site:hex5(st.after),own:st.own}); }
L0("jsr $b3d8 站点="+recSites.map(x=>hex5(x.jsr)+"→观测点 "+hex5(x.after)+" ["+x.own+"] "+x.next).join("  |  "));

/* [W] 写入面 */
/* [G] **全帧**（不受 --win 限制）的负证明计数器：$3E7..$3FF 与 $BF..$CD 每一次写入都记账，
 *     因为「$3F5.. 从未被写过」这种全称命题不能只在分析窗内成立。*/
const gT=new Map(); let totalWrites=0;
const gHit=(a)=>(a>=0x3e7&&a<0x400)||(a>=0xbf&&a<0xce);
const ow=bus.write.bind(bus);
bus.write=function(addr,value){ totalWrites++;
  if(gHit(addr)){ const ph0=cpu.physOf(cpu.pc); const r0=resolveAt(ph0,addr,cpu.x,cpu.y);
      const k=(r0?hex5(r0.ip)+" "+r0.txt+" ["+(SS.routineAt(r0.ip)||{}).name+"]":"(未反解) pc "+hex5(ph0))+
        " → $"+addr.toString(16)+"  "+(r0&&r0.idx?r0.idx+"="+(r0.idx==="X"?cpu.x:cpu.y):"直址");
      const e=gT.get(k)||{n:0,f0:frame,f1:frame,vals:new Set()}; e.n++; e.f1=frame; e.vals.add(value); gT.set(k,e); }
  if(inWin(frame)&&inWinAddr(addr)){ const ph=cpu.physOf(cpu.pc);
    const r=resolveAt(ph,addr,cpu.x,cpu.y); const ip=r?r.ip:null;
    const own=ip!==null?(SS.routineAt(ip)||{}).name:null;
    const L={s:seq++,t:"W",f:frame,lap,tk:tickCall,ic,addr,vpre:m[addr],v:value,
      pc:hex5(ph),a:cpu.a,x:cpu.x,y:cpu.y,own:own||null,...ctx()};
    L.c0=callInfo(0); L.c1=callInfo(1);
    if(r){ L.ip=hex5(r.ip); L.txt=r.txt; L.md=r.md; L.base=r.base; L.idx=r.idx; L.off=r.off; }
    else { L.txt="(未反解)"; miss.push({neg:"unresolved_write",pc:hex5(ph),addr:"$"+addr.toString(16)}); }
    logs.push(L); }
  return ow(addr,value); };
/* [PK] pokes（不经 bus.write）＋主循环 */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(inWin(f)&&inWinAddr(a))
      logs.push({s:seq++,t:"PK",f,lap,tk:tickCall,ic,addr:a,vpre:m[a],v}); m[a]=v; }
  ours.frame();
  if(inWin(f)) logs.push({s:seq++,t:"F",f,lap,tk:tickCall,ic,q:snap()}); }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/entity.jsonl");
fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const L=(s="")=>console.log(s);
L("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）  层计数="+JSON.stringify(cs)+
  "  tick="+tickCall+"  谓词调用="+predN);
L("挂点失效/未反解="+miss.length+(miss.length?"  "+JSON.stringify(miss.slice(0,6)):""));
/* ══ 分析 ═════════════════════════════════════════════════════════════════ */
const by=(t)=>logs.filter(l=>l.t===t);
const Ws=by("W");
/* [A1] 写入面：按窗与按数组 */
L("\n[A1] 写入面分窗计数");
for(const w of WINDOWS){ const n=Ws.filter(l=>l.addr>=w.b&&l.addr<w.b+w.len).length;
  L("  $"+w.b.toString(16)+"..$"+(w.b+w.len-1).toString(16)+"  写入="+n); }
const arrOf=(a)=>ARRAYS.find(x=>a>=x.b&&a<x.b+NSLOT);
for(const a of ARRAYS){ const n=Ws.filter(l=>arrOf(l.addr)===a).length;
  L("  数组 "+a.n+"  写入="+n); }
L("  窗内但不属于六条数组（邻居，作溢出对照）="+(Ws.length-ARRAYS.reduce((s,a)=>s+Ws.filter(l=>arrOf(l.addr)===a).length,0)));
/* [A2] 写站归属表 */
L("\n[A2] 写站归属（站→例程→槽→索引实值域）");
for(const an of ["$00C7","$03F5","$00BF","$03EE"]){
  const a=ARRAYS.find(x=>x.n===an)||{n:an,b:an==="$03EE"?0x3ee:-1};
  const rows=Ws.filter(l=>a.b>=0&&l.addr>=a.b&&l.addr<a.b+NSLOT);
  if(!rows.length){ L("  ### "+an+"  带内写入=0"); continue; }
  const g=new Map(); for(const l of rows){ const k=(l.ip||"(未反解)")+" ["+(l.own||"未归属")+"] "+(l.txt||"?");
    if(!g.has(k)) g.set(k,{n:0,slots:new Set(),xs:new Set(),ys:new Set(),vals:new Set(),rmw:0});
    const e=g.get(k); e.n++; e.slots.add(l.addr-a.b); e.xs.add(l.x); e.ys.add(l.y); e.vals.add(l.v);
    if(["inc","dec","asl","lsr","rol","ror"].includes(l.mn)) e.rmw++; }
  L("  ### "+an+"  写入="+rows.length+"  写站="+g.size);
  for(const [k,v] of [...g.entries()].sort((p,q)=>q[1].n-p[1].n).slice(0,26))
    L("    "+String(v.n).padStart(6)+"× "+k.padEnd(62)+" 槽{"+[...v.slots].sort((p,q)=>p-q).join(",")+
      "} X{"+[...v.xs].sort((p,q)=>p-q).slice(0,10).join(",")+"}"+(v.rmw?" RMW×"+v.rmw:""));
  if(g.size>26) L("    …共 "+g.size+" 站"); }
/* [A3] 索引实值域（给静态层的槽域假设背书）*/
L("\n[A3] 六条数组写入时的索引实值域（X/Y 原始值；溢出写的判据）");
for(const a of ARRAYS){ const rows=Ws.filter(l=>arrOf(l.addr)===a);
  if(!rows.length) continue;
  const xs=new Set(rows.map(l=>l.x)), ys=new Set(rows.map(l=>l.y));
  const off=[...new Set(rows.map(l=>l.addr-a.b))].sort((p,q)=>p-q);
  L("  "+a.n+"  偏移{"+off.join(",")+"}  X∈{"+[...xs].sort((p,q)=>p-q).slice(0,12).join(",")+"}"+
    (xs.size>12?"…":"")+"  Y∈{"+[...ys].sort((p,q)=>p-q).slice(0,12).join(",")+"}"+(ys.size>12?"…":"")); }
/* [A4] 重放闭合（主证）*/
L("\n[A4] 按写事件重放 vs [T]/[F] 快照（主证：漏写手必然失配）");
{ const first=logs.find(l=>l.t==="T");
  if(!first){ L("  ⚠ 无 [T] 锚点，无法重放"); }
  else { const st={}; for(const a of ARRAYS) st[a.n]=[...first.q[a.n]];
    let baseIdx=logs.indexOf(first), mm=0, mmEx=[], wApplied=0;
    for(let i=0;i<logs.length;i++){ const l=logs[i];
      if(i<baseIdx) continue;
      if(l.t==="W"){ const a=arrOf(l.addr); if(!a) continue; st[a.n][l.addr-a.b]=l.v; wApplied++; }
      else if(l.t==="PK"){ const a=arrOf(l.addr); if(a) st[a.n][l.addr-a.b]=l.v; }
      else if(l.t==="T"||l.t==="F"){ for(const a of ARRAYS){ for(let s=0;s<NSLOT;s++){
        if(st[a.n][s]!==l.q[a.n][s]){ mm++; if(mmEx.length<8) mmEx.push({t:l.t,f:l.f,n:a.n,s,pre:st[a.n][s],obs:l.q[a.n][s]});
          st[a.n][s]=l.q[a.n][s]; } } } } }
    L("  应用写事件="+wApplied+"  快照比对失配="+mm+(mmEx.length?"  例："+JSON.stringify(mmEx.slice(0,3)):""));
    L("  ⇒ 失配为 0 才能说「六条数组的写手在带内已全部归属」"); } }
/* [A5] $03F5 裁决 */
L("\n[A5] $03F5..$03FB 的写入通道裁决（静态层：图像内无本窗写手）");
L("  [G] 全帧总线写合计="+totalWrites+" 次；$3E7..$3FF ∪ $BF..$CD 的写手直方图（**不受 --win 约束**）：");
{ const rows=[...gT.entries()].sort((a,b)=>b[1].n-a[1].n);
  for(const [k,v] of rows.slice(0,18)) L("    "+String(v.n).padStart(7)+"×  "+k+"  帧 "+v.f0+"→"+v.f1+
    "  值{"+[...v.vals].slice(0,6).map(x=>"$"+x.toString(16)).join(",")+"}"+(v.vals.size>6?"…":""));
  if(rows.length>18) L("    …共 "+rows.length+" 类");
  const ad=(k)=>{ const mm=/→ \$([0-9a-f]+)/.exec(k); return mm?parseInt(mm[1],16):-1; };
  const f5=rows.filter(([k])=>{ const a=ad(k); return a>=0x3f5&&a<=0x3fb; });
  L("    其中目标落在 $3F5..$3FB 的类数="+f5.length+"  写次数="+f5.reduce((s2,x)=>s2+x[1].n,0));
  for(const [k,v] of f5) L("      "+String(v.n).padStart(5)+"×  "+k+"  帧 "+v.f0+"→"+v.f1+
    "  值{"+[...v.vals].slice(0,6).map(x=>"$"+x.toString(16)).join(",")+"}");
  if(!f5.length) L("      ⇒ 全帧从未写入 $3F5..$3FB"); }
/* [G2] $00BF..$00C5 的全帧写手（本带快照里它每槽取值不同，但带内零写入 ⇒ 值必然在更早的帧被建立）*/
L("\n[G2] 全帧 $00BF..$00C5 的写手直方图（回答「每槽的记录组是谁、什么时候写的」）");
{ const rows=[...gT.entries()].filter(([k])=>{ const mm=/→ \$([0-9a-f]+)/.exec(k); const a=mm?parseInt(mm[1],16):-1;
    return a>=0xbf&&a<=0xc5; }).sort((a,b)=>b[1].n-a[1].n);
  L("  类数="+rows.length+"  写次数="+rows.reduce((s2,x)=>s2+x[1].n,0));
  for(const [k,v] of rows.slice(0,20)) L("    "+String(v.n).padStart(6)+"×  "+k+"  帧 "+v.f0+"→"+v.f1+
    "  值{"+[...v.vals].slice(0,8).map(x=>"$"+x.toString(16)).join(",")+"}"+(v.vals.size>8?"…":"")); }
{ const rows=Ws.filter(l=>l.addr>=0x3f5&&l.addr<=0x3fb);
  L("  [W] 带内写入次数="+rows.length+(rows.length?"  例："+JSON.stringify(rows.slice(0,3).map(l=>({f:l.f,ip:l.ip,own:l.own,addr:"$"+l.addr.toString(16),x:l.x,v:l.v}))):""));
  const T=by("T"), F=by("F");
  for(let s=0;s<NSLOT;s++){ const seen=new Set(); for(const l of T.concat(F)) seen.add(l.q["$03F5"][s]);
    const f=T.length?T[0].q["$03F5"][s]:"-", g=F.length?F[F.length-1].q["$03F5"][s]:"-";
    L("  $03F5+"+s+"  快照取值集合="+JSON.stringify([...seen].map(v=>"$"+v.toString(16)))+
      "  bit7="+(((f&0x80)?"1":"0"))+"  （首="+((f||0).toString(16))+" 末="+((g||0).toString(16))+"）"); }
  const B=by("B"); const rd=new Map();
  for(const l of B){ const k="$"+l.pre["$03F5"].toString(16); rd.set(k,(rd.get(k)||0)+1); }
  const P=by("P");
  L("  [B] 谓词实际读到的 f1 值分布："+JSON.stringify([...rd.entries()].sort((a,b)=>b[1]-a[1]).slice(0,8))+
    "  谓词入口="+B.length+"  返回观测点="+P.length+"  放行(C=0)="+P.filter(l=>l.c===0).length); }
/* [A6] 每槽签名（身份探针，只作候选）*/
L("\n[A6] 每槽在 tick 入口的取值集合（身份候选证据，不作规则）");
{ const T=by("T");
  for(const a of ARRAYS){ const per=[];
    for(let s=0;s<NSLOT;s++){ const v=new Map(); for(const l of T){ const k=l.q[a.n][s]; v.set(k,(v.get(k)||0)+1); }
      per.push("s"+s+":["+[...v.entries()].sort((p,q)=>q[1]-p[1]).slice(0,5).map(e=>"$"+e[0].toString(16)+"×"+e[1]).join(" ")+"]"); }
    L("  "+a.n.padEnd(6)+" "+per.join("  ")); } }
/* [A7] 谓词调用站点 ＋ 进位双通道对照（[P]＝bcs 处，可靠；[B].clate＝入口挂钩之后，量具对照）*/
L("\n[A7] 谓词调用站点与进位双通道");
{ const B=by("B"), P=by("P");
  const sg=new Map(); for(const l of B){ const k=(l.site||"?")+" ["+(l.siteOwn||"未归属")+"]";
    sg.set(k,(sg.get(k)||0)+1); }
  L("  [B] 入口挂钩记到的调用站点："+JSON.stringify([...sg.entries()].sort((a,b)=>b[1]-a[1])));
  const pg=new Map(); for(const l of P){ const k=l.site+" ["+l.siteOwn+"]";
    const e=pg.get(k)||{n:0,pass:0,ys:new Set()}; e.n++; if(l.c===0) e.pass++; e.ys.add(l.Y); pg.set(k,e); }
  for(const [k,v] of [...pg.entries()].sort((a,b)=>b[1].n-a[1].n))
    L("    [P] "+k.padEnd(42)+" 返回="+String(v.n).padStart(6)+"  放行="+String(v.pass).padStart(6)+
      "  $1B 域{"+[...v.ys].sort((a,b)=>a-b).join(",")+"}");
  /* 配对：谓词无递归 ⇒ 每个 [B] 之后紧邻的第一个 [P] 就是它的返回 */
  let pair=0, pairBad=0, lateBad=0, preBad=0, yBad=0, exLate=[];
  const pend=[]; const KN=["$003C","$03F5","$0043","$004A","$00C7","$00BF"];
  for(const l of logs){ if(l.t==="B") pend.push(l);
    else if(l.t==="P"){ const b=pend.pop(); if(!b){ pairBad++; continue; }
      pair++; if(b.Y!==l.Y) yBad++;
      if(KN.some((n)=>b.pre[n]!==l.pre[n])) preBad++;
      if(b.clate!==l.c){ lateBad++; if(exLate.length<4) exLate.push({f:l.f,Y:l.Y,site:l.site,
        pre:KN.map((n)=>"$"+l.pre[n].toString(16)),clate:b.clate,c:l.c}); } } }
  L("  配对="+pair+"  无入口可配对的返回="+pairBad+"  入口/返回的 $1B 不等="+yBad+
    "  入口/返回六字节不等="+preBad);
  L("  入口挂钩进位(clate) 与返回观测点进位(c) 不一致="+lateBad+
    (exLate.length?"  例："+JSON.stringify(exLate):""));
  L("  ⇒ 判据一律用 [P].c；clate 的差值是**量具口径**问题，不是机器判定问题（详见 evidence §5）。"); }

/* [A8] 记录域装载层汇总（本批批次问题：带内到底装载了哪个组／哪一行）*/
L("\n[A8] 记录域装载（[R] 层）");
{ const R=by("R");
  L("  装载返回观测点="+R.length+"  入口挂钩="+recPreBal+" 挂钩未配对残余（应为 0）");
  const sg=new Map(); for(const l of R){ const k=l.site+" ["+l.siteOwn+"]";
    const e=sg.get(k)||{n:0,load:0,empty:0,ys:new Set()}; e.n++;
    if(l.c===0) e.load++; else e.empty++; e.ys.add(l.Y); sg.set(k,e); }
  for(const [k,v] of [...sg.entries()].sort((a,b)=>b[1].n-a[1].n))
    L("    "+k.padEnd(44)+" 返回="+String(v.n).padStart(6)+"  装载(C=0)="+String(v.load).padStart(6)+
      "  空记录(C=1)="+String(v.empty).padStart(6)+"  $1B 域{"+[...v.ys].sort((a,b)=>a-b).join(",")+"}");
  const bfs=new Map(), grps=new Map(), rows=new Map(), pairs=new Map();
  for(const l of R){ bfs.set(l.bf,(bfs.get(l.bf)||0)+1);
    if(l.c===0){ grps.set(l.grp,(grps.get(l.grp)||0)+1); rows.set(l.row,(rows.get(l.row)||0)+1);
      const k="$00BF=$"+l.bf.toString(16)+" $00C7=$"+l.c7.toString(16);
      pairs.set(k,(pairs.get(k)||0)+1); } }
  L("  装载事件里 $00BF 取值分布："+[...bfs.entries()].sort((a,b)=>b[1]-a[1])
    .map(e=>"$"+e[0].toString(16)+"×"+e[1]).join(" "));
  L("  装载事件里 $00BF≥30（越出表长）的次数="+
    [...bfs.entries()].filter(e=>e[0]>=30).reduce((a,b)=>a+b[1],0));
  L("  装载到的唯一组基数="+grps.size+"  唯一行数="+rows.size);
  L("  装载 (bf,c7) 组合数="+pairs.size+"；最常见："+
    [...pairs.entries()].sort((a,b)=>b[1]-a[1]).slice(0,12).map(e=>e[0]+"×"+e[1]).join("  "));
  let delta=0, same=0; for(const l of R){ if(!l.pre) continue;
    const ch=Object.keys(l.post).filter((k)=>l.pre[k]!==l.post[k]);
    if(ch.length) delta++; else same++; }
  L("  装载前后目标格有变化="+delta+"  完全未变="+same+"（空记录应当落在「完全未变」里）");
  let pairBad=0; for(const l of R){ if(!l.pre) continue;
    if(l.preF!==l.f) pairBad++; }
  L("  入口/返回跨帧的装载事件="+pairBad+"（VBlank 落在例程中间；[R] 事件按返回点归属）"); }

L("\n纪律：本工具只记现场不复算；六条数组的语义一律不在本批裁决（不命名 R-*、Game::tick() 不接线）。");
