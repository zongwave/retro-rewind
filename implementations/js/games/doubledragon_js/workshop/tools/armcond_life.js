"use strict";
/* P5b51 动态层：装载位 $4A,x bit7 的**置位/清除站进入条件**取证（纯取证，零规则落地）。
 * 答 P5b22 §11-1/§11-2：「什么条件走到那句 sta $4a,x」。三层独立记账：
 *   [D] 派发站 ph$080c7（slot_animator_jmpi_80ad 的 jmpi ($29)）＝handler 被叫起来的那一刻的 per-slot 现场
 *   [B] 目标例程体内**全部相对分支**的走向（跑完指令后在逻辑空间比 pc；other 必须为 0）
 *   [S] 目标 STA 的实际执行（挂在写指令自己的地址上＝单指令函数，一条指令一次）
 *   [W] $4a..$50 全部总线写（写指令反解，独立于 S 的第二条观测路径）
 * 配对口径（不用栈深猜）：写手指令第 0 层返回址必须＝jsr $80ad 的返回址 ph$08068，
 * 且 $19==X==槽 ⇒ 该 STA 确实属于 ph$080ad 派发起来的那次调用（P5b22 §7 的 caller 证据在这里变成自检）。
 * 干预（--iv）：在派发站对**指定槽**把 $43,x 的 bit7 改掉（1＝强迫绕过初始化块，0＝强迫跑初始化块），
 *   在该站的绕过腿入口还原 ⇒ 还原点之后 handler 再读 $43,x 拿到的是原值。
 *   假手术＝--iv-orig（把 bit7 改成它本来的值）。
 * 纪律：不命名 R-MOVE-2、不连 Game::tick()、golden／idiom／契约／通道／trace 采集器一字未动。
 * 用法: node tools/armcond_life.js --band 0 --json /tmp/p5b51.jsonl
 *       node tools/armcond_life.js --band 0 --iv 1 --iv-slot 0 --json /tmp/p5b51_ivB1.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const H=(n,w=5)=>"ph$"+n.toString(16).padStart(w,"0");
const H4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const BANDN=["xcheck/play1","long","advance_p1","bot9"];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N,S0]=BANDS[bi];
const inWin=f=>f>=S0;
const SS=require("./selector_static.js");
/* ── 静态快照（armcond_static.js 产出）：站名册＋字节自检 ─────────────────────── */
const SNAP=JSON.parse(fs.readFileSync(arg("--snap",path.join(W,"evidence/p5b51_sites.json")),"utf8"));
/* 本批要看的目标站：ph → {tag,routine,head(守护分支),bypass(绕过腿入口),kind} */
/* 目标站：[STA 址, 方向, 所属例程, 头守护分支, 绕过腿入口]（址与助记符启动自检）*/
const TARGET=[
  [0x097e3,"set","state58_arm_97cb",0x097cd,0x097ed],
  [0x087de,"set","pose7scale_a_87bf",0x087c1,0x087f1],
  [0x08822,"set","pose7scale_b_8803",0x08805,0x08835],
  [0x08e61,"set","knockback_state19_8e4c",0x08e4e,0x08e63],
  [0x083c9,"set","slot_init_tail_b_83ad",0x083af,0x083de],
  [0x09ad0,"set","state72_table_9a9e",0x09aa0,0x09ad2],
  [0x09a55,"hold","state70_snd_9a31",0x09a33,0x09a57],
  [0x09a8d,"hold","state71_snd_9a7d",0x09a7f,0x09a57],
  [0x08782,"clear","state26_gate_876b",0x0876d,0x08795],
  [0x087b9,"clear","state26_gate_876b",0x087af,0x087bb],
  [0x08681,"clear","anim6_timer_866b",0x0866d,0x08683]];
const badBytes=[];
for(const [ph,tag,rn,hd,bp] of TARGET){ const r=SS.routineAt(ph);
  if(!r||r.name!==rn) badBytes.push({ph,got:r?r.name:"未归属",want:rn});
  if(!/^sta \$4a,?x$/i.test(SS.dec(ph).text)) badBytes.push({ph,got:SS.dec(ph).text,want:"sta $4a,X"});
  if(!/^(bmi|bpl|bne|beq|bcs|bcc)\s/.test(SS.dec(hd).text)) badBytes.push({ph:hd,got:SS.dec(hd).text,want:"分支"});
  if(SS.routineAt(bp)===null) badBytes.push({ph:bp,got:"未归属",want:"绕过腿在已证代码内"}); }
if(badBytes.length) throw new Error("站点自检失败："+JSON.stringify(badBytes.slice(0,6)));
/* 站名册与静态快照互校（快照不是常量来源，只是第二证人） */
const snapBy=new Map(SNAP.sites4a.map(s=>[s.ph,s]));
const snapDiff=[];
for(const [ph] of TARGET){ const s=snapBy.get(ph); if(!s){snapDiff.push(ph+":静态快照里没有");continue;}
  if(s.routine!==SS.routineAt(ph).name) snapDiff.push(H(ph)+":例程名不一致"); }
/* ── 机器 ─────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[]; let seq=0, frame=0;
const missHook=[];
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ missHook.push(H(ph)); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
/* ── [D] 派发站 ───────────────────────────────────────────────────────── */
/* jsr $80ad 压栈的是 **JSR 尾字节地址 ph$08067**（返回址=ph$08068）。实测（/tmp/probe52.js）：
 * handler 内任意位置的硬件栈 L0=0x8067、L1=槽号（扫描环 ph$08064 的 pha 压的是 tya 的 Y）——
 * 本批首版误按 L1 配 0x8068，结果 B/P 两层一次都没记上（0 事件不是证据，靠"零事件自检"抓到）。*/
const JSR_RET=0x8067;
const retAt=(lv)=>{ const sp=cpu.sp&0xff;
  return (m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; };
let dispN=0; /* 首版只认 --iv，假手术只给 --iv-orig 时整个干预块被跳过（E0 实测 命中=0，等于没做实验）。*/
const ivI7=(arg("--iv-i7","")||"").split(",").filter(x=>x!=="").map(NUM);
const iv={on:arg("--iv",null)!==null||arg("--iv-orig",null)!==null,force:NUM(arg("--iv","0")),slot:NUM(arg("--iv-slot","0")),
  orig:arg("--iv-orig",null)!==null,ph:NUM(arg("--iv-site","0")),max:NUM(arg("--iv-max","0")),
  i7:ivI7.length?new Set(ivI7):null};
let ivHit=0, ivCur=null;
hook(0x080c7,(c,orig)=>{
  /* 兜底还原：若上一次干预没走到预定的还原点（路由去了别的 handler／从守卫之后跳进中段），
   * 在下一次派发同槽之前强行写回原值，并计入 ivBackstop（>0 必须在证据文里解释）。*/
  if(ivCur&&ivCur.slot===m[0x19]){ m[0x43+ivCur.slot]=ivCur.pre; ivBackstop++;
    logs.push({s:seq++,t:"IR",f:frame,slot:ivCur.slot,pre:ivCur.want,to:ivCur.pre,how:"backstop"}); ivCur=null; }
  const slot=m[0x19]; const idx=m[0x43+slot];
  if(inWin(frame)){ dispN++;
    logs.push({s:seq++,t:"D",f:frame,slot,idx,bit7:(idx>>7)&1,i7:idx&0x7f,
      v3c:m[0x3c+slot],v4a:m[0x4a+slot],v55:m[0x55+slot],vc7:m[0xc7+slot],v6c:m[0x6c+slot],
      v316:m[0x0316+slot],v30f:m[0x030f+slot],vbf:m[0xbf+slot],vc1:m[0x03c1+slot],
      v369:m[0x0369+slot],v728:m[0x0728+slot],v730:m[0x0730+slot],v7c8:m[0x07c8+slot],
      h0:m[0x0043],h1:m[0x0044],ret0:retAt(0),ret1:retAt(1)}); }
  /* 干预：改**本槽**的 $43,x bit7。还原＝守卫两条腿（[R] 段）＋同槽下一次派发兜底。
   * 只在分析窗口内动手，且最多打 iv.max 次：这样基线与干预带在窗口之前逐行相同，
   * 差异只能从被干预的那一次调用开始长出来，归因才不会被早期分叉冲掉。*/
  if(iv.on&&inWin(frame)&&slot===iv.slot&&(iv.max<=0||ivHit<iv.max)&&
     (!iv.i7||iv.i7.has(idx&0x7f))){
    const pre=m[0x43+slot]; let want;
    if(iv.orig) want=pre; else want=iv.force?((pre|0x80)&0xff):(pre&0x7f);
    if(want!==pre||iv.orig){ ivHit++; ivCur={slot,pre,want,site:iv.ph}; m[0x43+slot]=want;
      logs.push({s:seq++,t:"IV",f:frame,slot,pre,to:want,force:iv.force?1:0,orig:iv.orig?1:0,
        site:iv.ph?H(iv.ph):null,idx}); } }
  orig(c); });
/* ── [B] 目标例程体内全部相对分支 ─────────────────────────────────────── */
const BR=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const ROUTINES=[...new Set(TARGET.map(t=>t[2]))];
const BRSET=new Map();
for(const rn of ROUTINES){ const r=SS.routineByName.get(rn);
  for(const [lo,hi] of r.spans){ let ph=lo;
    while(ph<hi){ let d; try{ d=SS.dec(ph); }catch(e){ break; } if(!(d.len>0)) break;
      if(BR.has(d.mn)) BRSET.set(ph,{rn,target:d.target,text:d.text,len:d.len,ph2:ph});
      ph+=d.len; } } }
/* 走向量具勘正（本批踩坑，首版 taken 恒 0、"落点未归类"恒等于全部）：
 *  · 本核 dec() 给分支填的 target 是**逻辑 16 位址**（ph$087c1 bmi → target=0x87f1），
 *    physOf() 把逻辑址换成**物理址**（0x87f1 → ph$087f1）⇒ 物理与逻辑直接比永远不等；
 *  · 首版在**跑原指令之前**量 pc，那时 pc 还指着分支自己 ⇒ 更不可能等于 target。
 *  ⇒ 正确口径（与 tools/station_guard.js §走向注释同）：跑完 orig 之后取 c.pc，
 *    在**逻辑空间**比：taken ⟺ pc===(target&0xffff)；fall ⟺ pc===((lpc+len)&0xffff)；
 *    两者都不是＝第三种落点 other，必须为 0（第三落点＝本批反汇编/跨度有洞的正面证人）。
 *  · 挂点物理址自检：physOf(lpc) 必须等于挂点 ph，否则该 compiled 槽位被多个逻辑址共用。*/
let brUnclass=0, brRec=0, brBankBad=0, brSideWin={taken:0,fall:0,other:0};
for(const [ph,info] of BRSET){ hook(ph,(c,orig)=>{
    const slot=m[0x19]; const lpc=c.pc;
    if(cpu.physOf(lpc)!==ph) brBankBad++;
    orig(c);
    const npc=c.pc;
    const taken=(npc===(info.target&0xffff))?1:0;
    const fall=(npc===((lpc+info.len)&0xffff));
    const side=taken?"taken":(fall?"fall":"other");
    if(side==="other") brUnclass++;
    if(inWin(frame)&&retAt(0)===JSR_RET&&slot>=0&&slot<7){ brRec++; brSideWin[side]++;
      logs.push({s:seq++,t:"B",f:frame,slot,br:"ph$"+ph.toString(16),rn:info.rn,taken,side,
        lpc:H4(lpc),npc:H4(npc),tgt:"ph$"+info.target.toString(16),txt:info.text,
        a:c.a,idx:m[0x43+slot],ret0:retAt(0)}); } }); }

/* ── [E] 逐调用锚点：目标例程**入口的下一条指令**（入口址本身是地道层壳，一次执行＝整条例程；
 *      挂在入口+1 的单指令函数上＝逐调用一次，且与 handler 是不是经 ph$080ad 派发无关 ⇒
 *      pose7scale_b 尾部的 `jmp $87f1` 跨 handler 跳进 pose7scale_a 中段也算一次调用，
 *      分析层用 entered 字段把「从入口进」与「跳进中段」分开记账）。*/
const EVT=new Map();
/* entered 的量法勘正（首版 `c.pc===e` 恒为 0，因为钩子本身挂在 e+len 上）：
 * 入口址另挂一个钩，只置「本条入口刚跑过」的旗，E 钩读后清零。
 * 这个旗要精确，必须保证入口指令一定直落到 e+len ⇒ 启动自检：入口助记符不得是分支/跳转/返回。*/
const pendEntry=new Map(); const entryBad=[];
for(const rn of ROUTINES){ const r=SS.routineByName.get(rn); const e=r.entry; const de=SS.dec(e);
  if(["jmp","rts","rti","brk"].includes(de.mn)||BR.has(de.mn)) entryBad.push({rn,e:H(e),mn:de.mn});
  hook(e+0,(c,orig)=>{ pendEntry.set(rn,1); orig(c); });
  const nx=e+de.len;
  hook(nx,(c,orig)=>{ const slot=m[0x19];
    if(inWin(frame)&&slot>=0&&slot<7){ const entered=pendEntry.get(rn)?1:0; pendEntry.set(rn,0);
      const rec={s:seq++,t:"E",f:frame,rn,slot,entered,
        idx:m[0x43+slot],v4a:m[0x4a+slot],vc1:m[0x03c1+slot],
        ret0:retAt(0),ret1:retAt(1)};
      EVT.set(rn,rec); logs.push(rec); }
    orig(c); }); }
if(entryBad.length) throw new Error("入口指令不是直落，entered 旗不可信："+JSON.stringify(entryBad));

/* ── [S] 目标 STA 实际执行 ────────────────────────────────────────────── */
const SITES=new Map(TARGET.map(t=>[t[0],t]));
for(const [ph] of TARGET){ hook(ph,(c,orig)=>{
    /* 配对口径勘正（首版按 retAt(1) 判，38/38 全 FAIL）：这些 STA 直接坐在 handler 体内，
     * 中间没有 jsr 帧 ⇒ 硬件栈顶（retAt(0)）本身就是 jsr $80ad 的返回址 ph$08067，
     * retAt(1) 是派发帧下面那一层（实测 ph$4e00/ph$4e02，是上一帧留下的残值，不是证人）。*/
    const slot=c.x; const pre=m[0x4a+slot];
    orig(c);
    if(inWin(frame)){ const t=SITES.get(ph); const e=EVT.get(t[2]); const r0=retAt(0);
      logs.push({s:seq++,t:"S",f:frame,site:H(ph),tag:t[1],rn:t[2],slot,pre,post:m[0x4a+slot],
        paired:(r0===JSR_RET&&slot===m[0x19]&&c.x===slot)?1:0,ret0:r0,ret1:retAt(1),v316pre:m[0x0316+slot],
        idx:m[0x43+slot],v55:m[0x55+slot],vc7:m[0xc7+slot],v6c:m[0x6c+slot],
        v316:m[0x0316+slot],
        eSeq:e?e.s:null,eF:e?e.f:null,eEntered:e?e.entered:null,
        eAge:e?(seq-e.s):-1});
      } }); }
/* ── [W] $4a..$50 总线写（独立第二路径）──────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn)) continue;
    let ea=null,base=null,idx="";
    if(d.md==="z"){ea=d.zp;base=d.zp;} else if(d.md==="X"){ea=(d.zp+x)&0xff;base=d.zp;idx="X";}
    else if(d.md==="Y"){ea=(d.zp+y)&0xff;base=d.zp;idx="Y";}
    else if(d.md==="a"){ea=d.abs;base=d.abs;} else if(d.md==="A"){ea=(d.abs+x)&0xffff;base=d.abs;idx="X";}
    else if(d.md==="B"){ea=(d.abs+y)&0xffff;base=d.abs;idx="Y";}
    if(ea===null||ea===undefined) continue; if(ea!==addr) continue;
    return {ip,txt:d.text,mn:d.mn,md:d.md,base,idx}; }
  return null; }
let unresW=0; const unresBy={}; const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(inWin(frame)&&addr>=0x4a&&addr<0x4a+7){
    const pc=cpu.pc, ph=cpu.physOf(pc); const r=resolveAt(ph,addr,cpu.x,cpu.y);
    if(!r){ unresW++; const k="ph$"+ph.toString(16)+"@$"+addr.toString(16); unresBy[k]=(unresBy[k]||0)+1; }
    logs.push({s:seq++,t:"W",f:frame,slot:addr-0x4a,addr,vpre:m[addr],v:value,
      ip:r?("ph$"+r.ip.toString(16)):null,txt:r?r.txt:"(未反解)",
      own:r?((SS.routineAt(r.ip)||{}).name||null):null,ret0:retAt(0),ret1:retAt(1)}); }
  return ow(addr,value); };
/* ── [R] 干预还原点 ────────────────────────────────────────────────────
 * 还原必须发生在**守卫刚刚做完决定之后**，两个还原点＝守卫的两条腿：
 *   直落址 guard+len（守卫没跳＝走进初始化块）与绕过腿入口 guard 的跳转目标。
 * 一次调用只会走其中一条 ⇒ 还原至多一次；两条都没走到 ⇒ 由 D 钩兜底（并计数）。
 * 首版根本没有实现还原（注释写了代码没写），强迫实验会把改动漏给后续所有帧。*/
const RES=new Set();
for(const [ph,tag,rn,gp,bp] of TARGET){ RES.add(gp+SS.dec(gp).len); RES.add(bp); }
let ivBackstop=0;
for(const ph of RES){ hook(ph,(c,orig)=>{
    if(ivCur&&ivCur.slot===m[0x19]){ const t=ivCur; m[0x43+t.slot]=t.pre;
      logs.push({s:seq++,t:"IR",f:frame,slot:t.slot,pre:t.want,to:t.pre,how:"guard-leg",at:H(ph)}); ivCur=null; }
    orig(c); }); }
/* 绕过腿入口：[S] 之外的独立证人（走到绕过腿入口＝这条 STA 被跳过）*/
const BPS=new Map();
for(const [ph,tag,rn,hd,bp] of TARGET){ if(!BPS.has(bp)) BPS.set(bp,[]); BPS.get(bp).push(H(ph)); }
for(const [bp,sites] of BPS){ hook(bp,(c,orig)=>{
    const slot=m[0x19]; const r1=retAt(0);
    /* 一条绕过腿可能对应多个站（pose7scale_a 的共享尾 ph$87f1 同时是 b 的绕过落点）⇒
     * 这里只如实记这条腿被走到＋它服务的站集合，归属由分析层用 [D] 的 i7 裁定。*/
    if(inWin(frame)&&r1===JSR_RET&&slot>=0&&slot<7)
      logs.push({s:seq++,t:"P",f:frame,slot,bp:H(bp),sites,ret0:r1,idx:m[0x43+slot],
        v4a:m[0x4a+slot],vc1:m[0x03c1+slot]});
    orig(c); }); }
/* ── 跑带 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)) logs.push({s:seq++,t:"F",f}); }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/p5b51.jsonl"); fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
/* ── PIN 表：把本批的全部关键读数导出成可钉的定值（键排序，逐字节可比）───────── */
if(arg("--pin",null)){ const pin={band:bi,tape:TAPE,frames:N,S0,counts:{},brSide:{taken:0,fall:0,other:0},
    brSite:{},siteS:{},siteChg:{},eEntered:{fromEntry:0,intoMid:0},brBankBad,brUnclass,unresW,ivHit,
    snapDiff:snapDiff.length,missHook:missHook.length};
  for(const l of logs) pin.counts[l.t]=(pin.counts[l.t]||0)+1;
  for(const l of logs) if(l.t==="B"){ pin.brSite[l.br+" "+l.txt]=(pin.brSite[l.br+" "+l.txt]||{"taken":0,"fall":0});
    pin.brSite[l.br+" "+l.txt][l.side]++; }
  for(const l of logs) if(l.t==="S"){ pin.siteS[l.site]=(pin.siteS[l.site]||0)+1;
    if(l.pre!==l.post) pin.siteChg[l.site]=(pin.siteChg[l.site]||0)+1; }
  for(const l of logs) if(l.t==="E"){ if(l.entered)pin.eEntered.fromEntry++; else pin.eEntered.intoMid++; }
  pin.iv={on:iv.on,force:iv.force,slot:iv.slot,orig:iv.orig?1:0,max:iv.max,hit:ivHit,backstop:ivBackstop,
    i7:iv.i7?[...iv.i7].sort((a,b)=>a-b):null};
  const sortk=(o)=>{const r={};for(const k of Object.keys(o).sort())r[k]=o[k]&&typeof o[k]==="object"?sortk(o[k]):o[k];return r;};
  fs.writeFileSync(arg("--pin"),JSON.stringify(sortk(pin),null,1)+"\n"); }
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const byEsum=()=>{ let a=0,b=0; for(const l of logs) if(l.t==="E"){ if(l.entered)a++; else b++; } return a+"/"+b; };
console.log("band="+bi+"("+BANDN[bi]+") tape="+TAPE+" frames="+N+" 窗口 f>="+S0);
console.log("  [B] 层记账在环里（不单独成行）：命中配对的分支执行="+brRec);
console.log("  目标站="+TARGET.length+" 分支钩="+BRSET.size+" 缺壳钩="+missHook.length+(missHook.length?" "+JSON.stringify(missHook.slice(0,8)):""));
console.log("  静态快照互校差异="+snapDiff.length+(snapDiff.length?" "+JSON.stringify(snapDiff):""));
console.log("  事件计数="+JSON.stringify(cs));
/* 零事件自检：0 事件的层不是证据（本批踩坑：配对口径写错时 B/P 两层静默全零）*/
const zero=[]; for(const t of ["D","B?","S","P","W","F"]) if(t!=="B?"&&(cs[t]||0)===0) zero.push(t);
console.log("  E 层 entered(从入口直落)/跳进中段 = "+byEsum());
console.log("  零事件层="+JSON.stringify(zero)+(zero.length?"  ⇒ 该层本带没有证人，判据须降 OBS":"  （各层都有样本）"));
console.log("  派发站 D="+dispN+"  分支走向(窗口内 taken/fall/other)="+JSON.stringify(brSideWin)+
  "  全带落点未归类="+brUnclass+"  挂点物理址失配="+brBankBad+"  W 未反解="+unresW+
  (unresW?" top="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,6)):""));
console.log("  干预="+JSON.stringify(iv.on?{force:iv.force,slot:iv.slot,orig:iv.orig,site:iv.ph,max:iv.max,i7:iv.i7?[...iv.i7]:null}:{})+" 命中="+ivHit+
  " 兜底还原="+ivBackstop+
  (iv.on&&ivHit===0?"  ⚠ 一次没命中＝假手术都做不到":""));
