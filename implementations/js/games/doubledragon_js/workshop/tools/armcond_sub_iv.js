"use strict";
/* P5b62 定点干预采集：在**决策前**改一个字节，看臂与索引是否按预测改变（纯取证，零规则落地）。
 * 与 P5b61 动态层（armcond_sub_probe.js）的差别只有两件事，其余口径逐字对齐：
 *   ① 干预通道：`--iv-mode` 在根例程入口（＝守卫那条 `lda $0446,X` 执行之前）改 $446,X 的 bit7，
 *      出口 rts 结算完立刻还原；带尾没结算的在本带尾兜底还原。
 *      ★注入点在入口快照之前 ⇒（首版实际做反了，见 §8 自纠） 入口快照里带着被改后的值 ⇒ 分析层的解释器会**跟着新世界一起算**，
 *        所以"摘掉干预后与 P5b61 读数相同"和"干预带上解释器仍然逐字段跟得住"两条都能查。
 *   ② 后果钩：调用方五条 `bcs` 的走向（taken/fall，用 orig(c) 之后的 pc 判）＋ 公共尾巴
 *      `log$84af sty $43,X`（写手站，槽号取执行当下的 X＝`ldx $3b` 之后的值）记成 BR/STY 事件。
 *      这样"干预 → 根出口进位 → 哪条 bcs 被走到 → 写了哪个索引"是一条可以直接读出来的链。
 * 挂点全部由 armcond_sub_spec.js 推导＋逐条字节自检（地址不第二处手写）：五条 bcs 站点从
 * SPEC.arms.brLog 取，尾巴站由"五条臂共同的 bcsTakenTo"取，两者都验字节。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、golden／采集器／已发表工具一字未动。
 * 用法: node tools/armcond_sub_iv.js --band 1 --json /tmp/p62_iv.jsonl [--pin /tmp/p62_iv.json]
 *        [--iv-mode set|clear|same] [--iv-root log$84c6|log$853c|any] [--iv-frame 4270|any]
 *        [--iv-slot 0|any] [--iv-max 1]     （不给 --iv-mode ＝ 同套钩子的基线跑） */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const L5=(n)=>"log$"+Number(n).toString(16).padStart(4,"0");
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const BANDN=["play1","long","advance_p1","bot9"];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N,S0]=BANDS[bi]; const inWin=(f)=>f>=S0;
const IV_MODE=arg("--iv-mode",null);
if(IV_MODE!==null&&!["set","clear","same"].includes(IV_MODE)) throw new Error("--iv-mode 只认 set|clear|same");
const IV_ROOT=arg("--iv-root","any");
const IV_FRAME=arg("--iv-frame","any");
const IV_SLOT=arg("--iv-slot","any");
const IV_MAX=NUM(arg("--iv-max","1"));
const GUARD_BIT=NUM(arg("--iv-bit","7"));
const GUARD_BASE=0x0446;
const SS=require("./selector_static.js");
const {SPEC,log2ph}=require("./armcond_sub_spec.js");
/* ── 名册（静态规格）＋逐条字节自检 ───────────────────────────────────────── */
const RECH=SPEC.reachable.filter((r)=>r.mn).map((r)=>({lg:parseInt(r.log.slice(4),16),
  ph:parseInt(r.ph.slice(3),16),mn:r.mn,len:r.len,op:r.op}));
const selfBad=[];
for(const r of RECH){ const ph=r.ph; if(ph<0||ph>=SS.P.length){ selfBad.push({at:H5(ph),why:"物理址越界"}); continue; }
  const d=SS.dec(ph); if(d.mn.toLowerCase()!==r.mn) selfBad.push({at:H5(ph),want:r.mn,got:d.mn}); }
if(selfBad.length) throw new Error("可达指令表与解码器不一致："+JSON.stringify(selfBad.slice(0,6)));
const ROOTS=SPEC.roots.map((r)=>parseInt(r.log.slice(4),16));
const ROOTPH=new Map(ROOTS.map((lg)=>[lg,log2ph(lg)]));
const RTSLG=new Set(RECH.filter((r)=>r.mn==="rts").map((r)=>r.lg));
const rootRts=new Map();
for(const lg of ROOTS){ const rn=SPEC.roots.find((r)=>parseInt(r.log.slice(4),16)===lg).name;
  const r=SS.routineByName.get(rn); const set=new Set();
  for(const q of RTSLG){ const ph=log2ph(q); if(r.spans.some(([lo,hi])=>ph>=lo&&ph<hi)) set.add(q); }
  if(!set.size) throw new Error("根例程没有自己的 rts 收口："+rn); rootRts.set(lg,set); }
/* 干预靶：根入口那条 lda $0446,X（静态层里只有 lo/mid 两条）——逐条验字节 */
const GUARD_SITE=new Map();
for(const r of RECH){
  const d=SS.dec(r.ph);
  /* ★用 text 验站点：SS.dec 的 md 词表与静态名册的 md 词表不同形（dec 给 "A"，名册给 "aax"），
   *   拿形态字段当身份键会两边都看不清＝P5b43 那套"WRC/WR 两套词表"同错。text 是最终读数。*/
  if(ROOTS.includes(r.lg)&&d.text==="lda $0446,X")
    GUARD_SITE.set(r.lg,{ph:r.ph,text:d.text}); }
for(const lg of [0x84c6,0x853c]) if(!GUARD_SITE.has(lg))
  throw new Error("守卫读取点没在静态名册里找到（不许凭记忆挂干预钩）："+L5(lg));
for(const lg of ROOTS) if(![0x84c6,0x853c].includes(lg)&&GUARD_SITE.has(lg))
  throw new Error("静态说这两根不读 $446,X，名册却有："+L5(lg));
/* 调用方五条 bcs ＋ 公共尾巴 sty $43,X（都验字节） */
const BR_SITES=SPEC.arms.map((a)=>({lg:parseInt(a.brLog.slice(4),16),ph:0x10000+parseInt(a.brLog.slice(4),16),
  root:a.routine,idx:a.idx,takenTo:a.bcsTakenTo}));
for(const b of BR_SITES){ const d=SS.dec(b.ph);
  if(d.mn.toLowerCase()!=="bcs") throw new Error("bcs 站点字节不合："+b.brLog+" 实为 "+d.text); b.len=d.len; }
const TAIL_LG=parseInt(SPEC.arms[0].bcsTakenTo.slice(4),16);
const TAIL_PH=0x10000+TAIL_LG;
{ const d=SS.dec(TAIL_PH);
  if(d.text!=="sty $43,X") throw new Error("公共尾巴站不是 sty $43,X："+d.text); }
const ARMBYRET=new Map();
for(const a of SPEC.arms){ const jsr=parseInt(a.jsrLog.slice(4),16);
  ARMBYRET.set(((jsr-0x8000)+0x8000+3)&0xffff,a); }
const WATCH=SPEC.watch.list.map((s)=>parseInt(s.slice(1),16));
const WSET=new Set(WATCH);
const SIDE=[["$19",0x19],["$1a",0x1a],["$1b",0x1b],["$1c",0x1c],["$1d",0x1d],["$29",0x29],["$2a",0x2a]];
/* ── 机器 ─────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[]; let seq=0, frame=0; const missHook=[];
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ missHook.push(H5(ph)); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const retAt=(lv)=>{ const sp=cpu.sp&0xff;
  return (m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; };
const snapHex=()=>{ let s=""; for(const a of WATCH) s+=(m[a]&0xff).toString(16).padStart(2,"0"); return s; };
const STACK=[]; let peakDepth=0, orphanRts=0, nestedRoot=0;
const ivLog=[]; let ivHit=0;
const stat={calls:0,byRoot:{},byArm:{},c1:0,c0:0,xOut:0,foreignW:0,mmcW:0,noRet:0,depth:0,
  br:{},sty:{}};
/* ── 干预：注入 / 还原 ─────────────────────────────────────────────────── */
const wantIv=(lg,c)=>{ if(!IV_MODE) return false;
  if(!GUARD_SITE.has(lg)) return false;
  if(IV_ROOT!=="any"&&("log$"+lg.toString(16))!==IV_ROOT) return false;
  if(IV_FRAME!=="any"&&frame!==NUM(IV_FRAME)) return false;
  if(IV_SLOT!=="any"&&c.x!==NUM(IV_SLOT)) return false;
  return ivHit<IV_MAX; };
const doInject=(box,lg,c)=>{ const ea=(GUARD_BASE+c.x)&0xffff, old=m[ea]&0xff;
  const nv=IV_MODE==="set"?(old|(1<<GUARD_BIT))&0xff
        :IV_MODE==="clear"?(old&~(1<<GUARD_BIT))&0xff:old;
  m[ea]=nv; box.iv={gate:"guard",ip:L5(lg),ipPh:H5(GUARD_SITE.get(lg).ph),ea:"$"+ea.toString(16),
    slot:c.x,old:old,new:nv,mode:IV_MODE,bit:GUARD_BIT};
  box._rst={ea:ea,old:old}; ivHit++;
  ivLog.push({f:frame,slot:c.x,root:L5(lg),ea:box.iv.ea,old:old,new:nv,ip:box.iv.ip});
  logs.push({t:"IV",s:seq++,f:frame,slot:c.x,root:L5(lg),ea:box.iv.ea,old:old,new:nv,ip:box.iv.ip}); };
const settle=(rec)=>{ if(rec._rst){ const {ea,old}=rec._rst; rec._ivAtSettle=(m[ea]&0xff);
    m[ea]=old; rec._ivRestored=(m[ea]&0xff); } };
/* 两条还原证人分层（首版只有一条叫 _ivRestored 的读数，取的实际是**还原之前**的现场值，
 *   于是比对层报出「还原读数 128 != 原值 0」——不是干预没还原，是字段名说了假话）：
 *   _ivAtSettle  出口结算瞬间的内存值＝注入值 => 注入活着走到出口（中途没被改写）
 *   _ivRestored  写回 old 之后的回读＝old     => 写回落在同一个 ea（弱证人：自己写自己读）
 *   V3（比对层） 干预后第一条 C 记录的 $0446,X 入口快照＝old => 带里没漏（独立证人）
 * 另勘正头注：delta 在还原**之前**算 => delta 本来就含干预自己那一笔（实测 [["446",0,128]），
 *   顺序修正后注入属于世界初值 => delta 不再出现那一笔（首轮实测 delta=[[446,0,128]]）；
 *   「不污染带」的承诺由 V3＋tailRestore=0 承担。 */
/* ── 入口钩（含注入） ─────────────────────────────────────────────────── */
const ANYROOTRTS=new Set(); for(const set of rootRts.values()) for(const q of set) ANYROOTRTS.add(q);
for(const lg of ROOTS){ const ph=ROOTPH.get(lg);
  hook(ph,(c,orig)=>{ if(!inWin(frame)){ orig(c); return; }
    /* ★先改世界再取入口快照（首轮顺序做反＝快照是被改之前的值，分析层的解释器拿着旧世界
     *   复算，于是被干预那一次必然 C1/C2/C3/C4/C5 各失配 1 项——不是反事实错了，是解释器
     *   看到的初值和机器不一致）。顺序修正后解释器跟着新世界一起算＝pred FAIL 可查。 */
    const box={};
    if(wantIv(lg,c)) doInject(box,lg,c);
    const rec={s:seq++,t:"C",f:frame,root:L5(lg),slot:c.x,a:c.a,x:c.x,y:c.y,c:c.c,z:c.z,n:c.n,v:c.v,
      ret0:L5(retAt(0)),snap:snapHex(),leaf:[],preSide:{},depth:STACK.length+1};
    if(box.iv){ rec.iv=box.iv; rec._rst=box._rst; }
    for(const [nm,a] of SIDE) rec.preSide[nm]=m[a];
    STACK.push(rec); if(STACK.length>peakDepth) peakDepth=STACK.length;
    if(c.x>7) rec.xOut=1;
    orig(c); }); }
/* ── rts 钩（出口结算＝还原点） ───────────────────────────────────────── */
for(const lg of RTSLG){ const ph=log2ph(lg);
  hook(ph,(c,orig)=>{ const top=STACK[STACK.length-1]; const inW=inWin(frame);
    if(inW&&top) top.leaf.push(L5(lg));
    else if(inW&&!top&&ANYROOTRTS.has(lg)) orphanRts++;
    orig(c);
    if(!inW||!top||top.done) return;
    if(!rootRts.get(parseInt(top.root.slice(4),16)).has(lg)) return;
    top.done=1; top.rts=L5(lg);
    top.postC=c.c; top.postA=c.a; top.postZ=c.z; top.postN=c.n; top.postV=c.v; top.postY=c.y;
    const d=[]; for(let i=0;i<WATCH.length;i++){ const a=WATCH[i]; const v=m[a]&0xff;
      const pre=parseInt(top.snap.substr(i*2,2),16); if(v!==pre) d.push([a.toString(16),pre,v]); }
    top.delta=d; top.postSide={}; for(const [nm,a] of SIDE) top.postSide[nm]=m[a];
    settle(top);                          /* ★结算完才还原；delta 含干预自己那一笔，见 settle 上方勘正 */
    STACK.pop();
    if(STACK.length){ STACK[STACK.length-1].nested=(STACK[STACK.length-1].nested||0)+1; nestedRoot++; }
    stat.calls++; stat.byRoot[top.root]=(stat.byRoot[top.root]||0)+1;
    stat.byArm[top.ret0]=(stat.byArm[top.ret0]||0)+1;
    if(top.postC) stat.c1++; else stat.c0++;
    if(top.xOut) stat.xOut++; if(top.nested) stat.nested=(top.nested||0)+1;
    stat.foreignW+=(top.foreign&&top.foreign.length)||0; stat.mmcW+=top.mmc||0;
    logs.push(top); }); }
/* ── 后果钩：五条 bcs 走向 ＋ 公共尾巴 sty $43,X ──────────────────────── */
for(const b of BR_SITES){ hook(b.ph,(c,orig)=>{ if(!inWin(frame)){ orig(c); return; }
    const cBefore=c.c; orig(c);
    const after=cpu.physOf(cpu.pc);
    const taken=(after!==b.ph+b.len)?1:0;
    const k=L5(b.lg)+(taken?"T":"F"); stat.br[k]=(stat.br[k]||0)+1;
    logs.push({t:"BR",s:seq++,f:frame,site:L5(b.lg),slot:c.x,c:cBefore,taken:taken,root:b.root,idx:b.idx}); }); }
hook(TAIL_PH,(c,orig)=>{ if(!inWin(frame)){ orig(c); return; }
    const v=c.y; orig(c);
    stat.sty["v$"+v.toString(16)]=(stat.sty["v$"+v.toString(16)]||0)+1;
    logs.push({t:"STY",s:seq++,f:frame,site:L5(TAIL_LG),slot:c.x,v:v}); });
/* ── 外来写旁证（与 P5b61 同口径；干预自己的写走 m[] 不经这里） ────────── */
const RECPH=new Set(RECH.map((r)=>r.ph));
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(STACK.length&&inWin(frame)){ const top=STACK[STACK.length-1];
    if(addr>=0x8000){ top.mmc=(top.mmc||0)+1; top.mmcAt||(top.mmcAt={});
      const ka="$"+(addr&0xffff).toString(16).toUpperCase(); top.mmcAt[ka]=(top.mmcAt[ka]||0)+1; }
    else if(addr<0x2000&&WSET.has(addr&0x7ff)){ const ph=cpu.physOf(cpu.pc);
      if(RECPH.has(ph)) (top.wtrace||(top.wtrace=[])).push([(addr&0x7ff).toString(16),value&0xff,H5(ph)]);
      else (top.foreign||(top.foreign=[])).push({a:(addr&0x7ff).toString(16),ip:H5(ph),v:value}); } }
  return ow(addr,value); };
/* ── 跑带 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
/* 带尾兜底还原：没结算的干预记录（异常路径）也必须还原，否则"只动一次"的承诺不成立 */
let tailRestore=0;
for(const rec of STACK){ if(rec._rst){ settle(rec); tailRestore++; } }
for(const rec of STACK) if(!rec.done){ rec.t="C-truncated"; logs.push(rec); }
logs.sort((a,b)=>a.s-b.s);
fs.writeFileSync(arg("--json","/tmp/p62_iv.jsonl"),logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
if(missHook.length) throw new Error("挂点缺编译函数（这一层一次都不会执行＝没有证人）："+JSON.stringify(missHook));
const sortk=(o)=>{ if(Array.isArray(o)) return o.map((x)=>sortk(x));
  if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort())
    r[k]=(o[k]&&typeof o[k]==="object")?sortk(o[k]):o[k]; return r; } return o; };
const envFacts={foreignIp:{},foreignAt:{},mmcAt:{}};
for(const l of logs){ if(l.t!=="C") continue;
  for(const w of (l.foreign||[])){ envFacts.foreignIp[w.ip]=(envFacts.foreignIp[w.ip]||0)+1;
    envFacts.foreignAt["$"+w.a]=(envFacts.foreignAt["$"+w.a]||0)+1; }
  for(const k of Object.keys(l.mmcAt||{})) envFacts.mmcAt[k]=(envFacts.mmcAt[k]||0)+l.mmcAt[k]; }
const ivSummary={mode:IV_MODE,root:IV_ROOT,frame:IV_FRAME,slot:IV_SLOT,max:IV_MAX,bit:GUARD_BIT,
  hit:ivHit,tailRestore:tailRestore,list:ivLog};
const pin={band:bi,tape:TAPE,frames:N,S0,stat:{...stat,peakDepth,nestedRoot,orphanRts,
    hooks:{roots:ROOTS.length,rtss:RTSLG.size,watch:WATCH.length,br:BR_SITES.length,sty:1}},
  byRoot:stat.byRoot,byArm:stat.byArm,armLabel:SPEC.arms.map((a)=>({jsr:a.jsrLog,target:a.jsrTarget,idx:a.idx})),
  envFacts:envFacts,iv:ivSummary};
if(arg("--pin",null)) fs.writeFileSync(arg("--pin"),JSON.stringify(sortk({band:pin.band,tape:pin.tape,
  frames:pin.frames,S0:pin.S0,stat:pin.stat,byRoot:pin.byRoot,byArm:pin.byArm,armLabel:pin.armLabel,
  envFacts:pin.envFacts,iv:pin.iv}),null,1)+"\n");
console.log("band="+bi+"("+BANDN[bi]+") tape="+TAPE+" frames="+N+" 窗口 f>="+S0);
console.log("  干预="+JSON.stringify(ivSummary));
console.log("  调用="+stat.calls+"  C=1(采纳)="+stat.c1+"  C=0="+stat.c0+
  "  尾巴 STY 写次数="+Object.values(stat.sty).reduce((a,b)=>a+b,0)+"  峰值栈深="+peakDepth);
console.log("  按根="+JSON.stringify(sortk(stat.byRoot)));
console.log("  bcs 走向="+JSON.stringify(sortk(stat.br)));
console.log("  尾巴写入值="+JSON.stringify(sortk(stat.sty)));
console.log("  外来写="+stat.foreignW+"  窗口内 $8000+ 写="+stat.mmcW);
if(stat.calls===0) throw new Error("本带零调用＝采集失效（不是证据）");
if(IV_MODE&&ivHit!==IV_MAX) console.log("  ★注意：干预请求 "+IV_MAX+" 次，实际命中 "+ivHit+" 次（靶子不足＝实验没做成）");
