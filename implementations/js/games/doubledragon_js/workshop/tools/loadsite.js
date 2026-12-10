"use strict";
/* P5b33 装载站的**触发条件** 动态层采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、
 * 不改 Rust、不动 golden／v3 契约／idiom；不改 tools/streamptr.js，本文件独立）。
 *
 * P5b32 留下的最大未闭合项：5,018 次装载只有 6 次命中含 op 0x0F 的下标。P5b33 静态层
 * （tools/loadsite_static.js）把触发链缩到三件事，本量具逐件取动态证据：
 *   ① 槽对扫描：装载臂入口 ph$0adc6 在全 PRG 只有一个静态调用站 ph$0ad78 ∈ object_scan_driver
 *      ⇒ [CL] 记该站每次执行时的 $05/$19/$1a（＝扫描环真走到这里的次数与槽对）。
 *   ② 臂选择＝$05 bit1/bit2：写站普查给出 obj_state_gate_b210 入口清零（ph$0b212）＋
 *      proximity_hit_detect 置位两站（ph$0b2c8→bit1／ph$0b32a→bit2）＋ ph$0b266→bit0
 *      ⇒ [W5] 每次写记 pre/post/归属＋该次装载前最近的写站是谁。
 *   ③ 装载下标＝属主槽自己那一刻的 $43 低 7 位（静态已由两臂的 lda $26／lda $23 给出）
 *      ⇒ [AR]/[EM] 继续记臂与装载现场（口径同 P5b31/P5b32，便于与 23 盘 jsonl 互校）。
 * 另回答一条**量具自身**的问题（本批必须先答，否则前面所有 E2 数字都会被读错）：
 *   ph$0adc6 上装的是 idiom **整例程外壳**（makeShell，带 busy 重入位），不是单指令函数；
 *   外壳在控制流出 span（两臂的 jsr $ae21）时就返回。⇒ [E2] 同时记 pre/post/ΔSP/栈链，
 *   用 ΔSP 与 c0 判"这一条 E2 是外壳真跑了、跑到 jsr 就返回、还是被 busy 当场拒绝"。
 * 纪律：观测一律在 orig(c) **之前**取（外壳例外，post 字段一律带 * 号语义并在正文单列勘误）；
 *      静态清单≠运行清单；事件 PC≠写指令起始 PC。
 * 用法: node tools/loadsite.js [--tape tape_advL4] --frames 11200 --win 0-11200 --json /tmp/x.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","11200"),10);
const [S0,S1]=arg("--win","0-"+N).split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const SP=require("./streamptr_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu;
/* ── 址（全部来自本批静态层 tools/loadsite_static.js 的逐指令反汇编）─────────── */
const Z05=0x05, Z0E=0x0e, Z11=0x11, Z12=0x12, Z19=0x19, Z1A=0x1a, A3=0x43;
const ARM1=0x0adee, ARM2=0x0ae0b;              /* 两臂各一条 sta $0e */
const GATE_JS=0x0ad73;                          /* jsr $b210 obj_state_gate_b210 */
const GATE_BC=0x0ad76;                          /* bcs ⇒ 跳过 jsr $adc6 */
const CALL=0x0ad78;                             /* jsr $adc6 全 PRG 唯一静态入口站 */
const W5CLR=0x0b212, W5B0=0x0b266, W5B1=0x0b2c8, W5B2=0x0b32a;   /* $05 四个已证写站 */
const l7=(v)=>v&0x7f, b7=(v)=>(v&0x80)?1:0;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
/* ── 挂点自检：每个挂点必须落在预期的那条指令上，并把比对字节打出来 ──────────── */
const shells={};
{ const chk=(ph,want)=>{ const d=SS.dec(ph);
    if(!(d.len>0&&d.mn===want)) throw new Error("挂点自检失败 "+hex5(ph)+" 应为 "+want+
      "，实为 "+(d.text||"?")+"  字节="+[SS.P[ph],SS.P[ph+1],SS.P[ph+2]].map((v)=>v.toString(16).padStart(2,"0")).join(" "));
    return [SS.P[ph],SS.P[ph+1]].map((v)=>v.toString(16).padStart(2,"0")).join(" "); };
  for(const [ph,want] of [[SP.EMIT2,"ldx"],[ARM1,"sta"],[ARM2,"sta"],[SP.EMIT,"ldx"],
    [GATE_JS,"jsr"],[GATE_BC,"bcs"],[CALL,"jsr"],[W5CLR,"sta"],[W5B0,"sta"],[W5B1,"sta"],[W5B2,"sta"]]){
    const b=chk(ph,want); shells[hex5(ph)]={want:want,bytes:b,shell:cpu.compiled[ph]&&cpu.compiled[ph].__idioShell?1:0}; } }
/* ── 挂钩 ─────────────────────────────────────────────────────────────────── */
const logs=[],miss=[]; let seq=0, frame=0, lap=-1;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const chain=(c,n)=>{ const out=[]; for(let l=0;l<n;l++){ const sp=c.sp&0xff;
    const r=(m[0x100|((sp+2+2*l)&0xff)]<<8)|m[0x100|((sp+1+2*l)&0xff)];
    if(!r){ out.push(null); continue; }
    const ph=cpu.physOf((r-2)&0xffff);
    out.push("$"+r.toString(16)+"@"+(ph>=0?hex5(ph):"ram")+"/"+((ph>=0&&SS.routineAt(ph)||{}).name||"?")); }
  return out; };
const snap=(c)=>({v5:m[Z05],s19:m[Z19],s1a:m[Z1A],e0:m[Z0E],s11:m[Z11],s12:m[Z12],
  sp:c.sp,owner:m[Z1A],pair:m[Z19],v43o:m[A3+m[Z1A]],v43p:m[A3+m[Z19]]});
/* ① $05 写站（pre/post 都在指令前后各取一次，写指令本身是单指令函数）*/
const W5SITES={}; W5SITES[W5CLR]="清零 obj_state_gate_b210"; W5SITES[W5B0]="置 bit0";
W5SITES[W5B1]="置 bit1（＝arm1 资格）"; W5SITES[W5B2]="置 bit2（＝arm2 资格）";
let lastW5=null;
for(const ph of Object.keys(W5SITES).map(Number)) hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const pre=m[Z05]; orig(c); if(!on) return;
  const post=m[Z05];
  lastW5={s:es,f:frame,ph:hex5(ph),who:W5SITES[ph],pre,post};
  logs.push({s:es,t:"W5",f:frame,lap,ph:hex5(ph),who:W5SITES[ph],pre,post,
    b1:(post&2)?1:0,b2:(post&4)?1:0,s19:m[Z19],s1a:m[Z1A],c0:chain(c,1)[0]}); });
/* ② 扫描环：最后一道门 ＋ 门的分支结果 ＋ 唯一装载入口站 */
hook(GATE_JS,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"GT",f:frame,lap,ic:seq,
    ...snap(c),c0:chain(c,1)[0]}); orig(c); });
hook(GATE_BC,(c,orig)=>{ if(inWin(frame)) logs.push({s:seq++,t:"GB",f:frame,lap,
    carry:c.c?1:0,v5:m[Z05],s19:m[Z19],s1a:m[Z1A]}); orig(c); });
hook(CALL,(c,orig)=>{ if(inWin(frame)){ const w=lastW5&&(lastW5.f===frame?lastW5:null);
    logs.push({s:seq++,t:"CL",f:frame,lap,...snap(c),bit1:(m[Z05]&2)?1:0,bit2:(m[Z05]&4)?1:0,
      nearW5:w?w.ph+" "+w.who:null,c0:chain(c,1)[0]}); } orig(c); });
/* ③ 装载臂外壳：pre/post/ΔSP/栈链（量具语义裁决）*/
hook(SP.EMIT2,(c,orig)=>{ const es=seq++, on=inWin(frame); const pre=on?snap(c):null;
  const ch0=on?chain(c,3):null; const sp0=c.sp;
  orig(c); if(!on) return;
  const post=snap(c);
  logs.push({s:es,t:"E2",f:frame,lap,...pre,sp0,
    dsp:(c.sp-sp0)&0xff, v5p:post.v5, e0p:post.e0, s11p:post.s11, s12p:post.s12, spp:post.sp,
    bit1:(pre.v5&2)?1:0, bit2:(pre.v5&4)?1:0, ch0:ch0, chp:chain(c,3)}); });
/* ④ 两臂的 sta $0e ＋ 装载站 EMIT（与 23 盘 jsonl 同口径可互校）*/
for(const [ph,arm] of [[ARM1,1],[ARM2,2]]) hook(ph,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const o=m[arm===1?Z1A:Z19], p=m[arm===1?Z19:Z1A]; const A=c.a, pre0E=m[Z0E];
  orig(c); if(!on) return;
  logs.push({s:es,t:"AR",f:frame,lap,arm,owner:o,pair:p,a:A,l7:l7(A),e0pre:pre0E,e0post:m[Z0E],
    snap:m[arm===1?0x26:0x23],v43now:m[A3+o],sp:c.sp,c0:chain(c,2)}); });
hook(SP.EMIT,(c,orig)=>{ const es=seq++, on=inWin(frame);
  if(on) logs.push({s:es,t:"EM",f:frame,lap,e0:m[Z0E],idx:l7(m[Z0E]),s11:m[Z11],s12:m[Z12],
    X:c.x,sp:c.sp,c0:chain(c,1)[0]});
  orig(c); });
/* ── 主循环（磁带注入口径＝直接写 RAM，同 streamptr.js）─────────────────────── */
for(;frame<N;frame++){
  /* 手柄注入：口径同 tools/streamptr.js:310 —— 不喂手柄则一直停在标题画面，触发链整条零事件 */
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
fs.writeFileSync(arg("--json","/tmp/loadsite.jsonl"),
  logs.sort((a,b)=>a.s-b.s).map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const cnt=(t)=>logs.filter((l)=>l.t===t).length;
const L=(s="")=>console.log(s);
L("# P5b33 装载站触发条件 动态层  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"  挂钩缺失="+miss.length);
L("# 挂钩性质（shell＝idiom 整例程外壳，带 busy 重入位）："+JSON.stringify(shells));
L("");
L("## [Q1] 触发链各环节计数（装载稀少在哪一层）");
const gt=logs.filter((l)=>l.t==="GT"), gb=logs.filter((l)=>l.t==="GB"), cl=logs.filter((l)=>l.t==="CL");
const e2=logs.filter((l)=>l.t==="E2"), ar=logs.filter((l)=>l.t==="AR"), em=logs.filter((l)=>l.t==="EM");
const pass=gb.filter((l)=>l.carry===0);
L("  [GT] obj_state_gate_b210 被调（＝扫描环走到最后一道门）="+gt.length);
L("  [GB] 门后 bcs 判定：carry=0（继续走到装载入口）="+pass.length+" ｜ carry=1（跳过装载）="+(gb.length-pass.length));
L("  [CL] jsr $adc6 真执行（全 PRG 唯一静态入口站）="+cl.length);
L("  [E2] 装载臂外壳被进入="+e2.length+" ｜ [AR] 臂写 $0e="+ar.length+" ｜ [EM] 装载站入口="+em.length);
L("  ⇒ 比值 [E2]/[CL]＝"+(cl.length?(e2.length/cl.length).toFixed(2):"n/a")+"（远大于 1 ⇒ E2 不是装载臂调用次数，见 [Q4]）");
L("");
L("## [Q2] 装载入口那一刻的 $05（臂资格）");
const q2={}; for(const l of cl) q2["bit1="+l.bit1+" bit2="+l.bit2]=(q2["bit1="+l.bit1+" bit2="+l.bit2]||0)+1;
L("  [CL] 处 $05 位分布＝"+JSON.stringify(q2));
L("  ⇒ bit1=bit2=0 的 [CL] 次＝"+((q2["bit1=0 bit2=0"]||0))+"（走进装载臂但两臂都不跑＝一次装载也不发生）");
L("  [CL] 前最近一次 $05 写站（同帧）＝"+JSON.stringify(cl.reduce((o,l)=>{const k=l.nearW5||"(同帧无写站)";o[k]=(o[k]||0)+1;return o;},{})));
L("  [W5] 四个写站各自执行次数＝"+JSON.stringify(logs.filter((l)=>l.t==="W5").reduce((o,l)=>{o[l.ph+" "+l.who]="pre0x"+l.pre.toString(16)+"→0x"+l.post.toString(16);return (o[l.ph+" "+l.who+"|n"]=(o[l.ph+" "+l.who+"|n"]||0)+1,o);},{})));
const w5n={}; for(const l of logs.filter((l)=>l.t==="W5")) w5n[l.ph+" "+l.who]=(w5n[l.ph+" "+l.who]||0)+1;
L("  [W5] 计数＝"+JSON.stringify(w5n));
L("");
L("## [Q3] 槽对定义域（静态预测 $19∈[0,4)／$1a∈($19,8)）");
const s19={},s1a={}; for(const l of cl){ s19[l.s19]=(s19[l.s19]||0)+1; s1a[l.s1a]=(s1a[l.s1a]||0)+1; }
L("  [CL] 的 $19 分布＝"+JSON.stringify(s19)+" ｜ $1a 分布＝"+JSON.stringify(s1a));
const pairs={}; for(const l of cl){ const k=l.s19+"→"+l.s1a; pairs[k]=(pairs[k]||0)+1; }
L("  [CL] 槽对（$19→$1a）值域＝"+JSON.stringify(pairs));
L("");
L("## [Q4] 量具语义：[E2] 到底是哪一种进入（ΔSP＝外壳内 orig(c) 前后 SP 差）");
const q4={}; for(const l of e2){ const d=l.dsp>128?l.dsp-256:l.dsp;
  const c0=(l.ch0&&l.ch0[0])?l.ch0[0].split("@")[1].split("/")[0]:"?";
  const key="ΔSP="+d+" 入口栈顶 c0="+c0; q4[key]=(q4[key]||0)+1; }
L("  "+JSON.stringify(q4,null,0).replace(/","/g,"\n  \",\""));
const q5={}; for(const l of ar){ const c0=(l.c0&&l.c0[0])?l.c0[0].split("@")[1].split("/")[0]:"?";
  q5["arm"+l.arm+" c0="+c0]=(q5["arm"+l.arm+" c0="+c0]||0)+1; }
L("  [AR] 臂写 $0e 时的栈顶返回站（真调用应为 ph$0ad78＝扫描环）＝"+JSON.stringify(q5));
const q6={}; for(const l of e2){ if(l.e0!==l.e0p) q6["e0 被外壳改写"]=(q6["e0 被外壳改写"]||0)+1;
  else q6["e0 未变（外壳体没跑或被 busy 拒）"]=(q6["e0 未变（外壳体没跑或被 busy 拒）"]||0)+1; }
L("  [E2] 外壳执行前后 $0E 是否变化＝"+JSON.stringify(q6));
L("  样例（前 3 条 E2 的入口栈链）＝");
for(const l of e2.slice(0,3)) L("    f"+l.f+" ΔSP="+(l.dsp>128?l.dsp-256:l.dsp)+" ch0="+JSON.stringify(l.ch0));
