"use strict";
/* P5b60 动态层：四个 `sty $43,X` 站的**臂决策现场**采集（纯取证，零规则落地）。
 * 与静态层 tools/armcond_sty_static.js 共用名册：本工具的挂点全部由静态产物
 * evidence/p5b60_static.json 推导＋逐条字节自检，两层不许各写一份地址表。
 * 五层独立记账：
 *   [E] 四例程入口（跑原指令**之前**取 A/X/Y/进位正负零溢出＝调用方交给例程的现场）
 *   [B] 四例程体内全部相对分支（跑之前取旗标＋算子现场快照，跑完在逻辑空间比 pc 定走向）
 *   [O] 静态配方涉及的每条算子指令（跑之前取它自己的 a/x/y 与它自己读到的那个字节）
 *   [L] 四例程的 ldy #imm 装载点；[S] 四个 sty 站；[W] $43..$49 全部总线写（独立第二路径）
 *   [R] 四例程内每条 jsr 的返回址（取子程序带回的旗标；静态层把 bcs 臂判成 UNSUPPORTED 就等这一层）
 * ★归属法（不靠栈深猜）：每条例程一份"本调用现场"CS[rn]，[E] 建立、[rts] 清空；
 *   [B]/[S] 事件直接携带 CS 里的算子观测快照与最后一条 ldy，配对在采集层完成，
 *   分析层只做纯复算。CS 为空时走到分支＝从例程中段进入（无入口事件），单独计数不复算。
 * ★读操作数不许调 bus.read（会推进周期与 APU＝改变机器）：零页取 mem，
 *   $8000+ 取 codeConst（与 bus.read 的 %n8 回绕一致），并记下物理址（bank 归属）。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、golden／idiom／契约／采集器一字未动。
 * 用法: node tools/armcond_sty_life.js --band 0 --json /tmp/p5b60_life.jsonl [--pin /tmp/p5b60_pin.json] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const H=(n,w=5)=>"ph$"+n.toString(16).padStart(w,"0");
const H4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const BANDN=["play1","long","advance_p1","bot9"];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N,S0]=BANDS[bi];
const inWin=(f)=>f>=S0;
const SS=require("./selector_static.js");
const {evalRecipe,takenOf}=require("./armcond_recipe.js");   /* 只用于启动自检：配方键与算子名册对得上 */
/* ── 静态名册（唯一地址来源）＋逐条字节自检 ────────────────────────────────── */
const SNAP=JSON.parse(fs.readFileSync(arg("--snap",path.join(W,"evidence/p5b60_static.json")),"utf8"));
const SITES=SNAP.sites;
const selfBad=[];
const wantMn={a_load:"lda",a_imm:"lda",ld_imm:null,ld_mem:null,a_and:"and",a_or:"ora",a_eor:"eor",
  a_asl:"asl",a_lsr:"lsr",cmp_imm:null,cmp_mem:null};
for(const st of SITES){ const d=SS.dec(st.ph); const r=SS.routineAt(st.ph);
  if(!r||r.name!==st.routine) selfBad.push({at:H(st.ph),want:st.routine,got:r?r.name:"未归属"});
  if(!/^sty \$43,?x$/i.test(d.text)) selfBad.push({at:H(st.ph),want:"sty $43,X",got:d.text});
  for(const e of st.entries) for(const row of e.guards.concat(e.arms)){
    const bd=SS.dec(row.ph);
    if(bd.mn!==row.mn) selfBad.push({at:H(row.ph),want:row.mn,got:bd.mn});
    if(!row.recipe.ok) continue;
    for(const o of row.recipe.ops){ if(o.entry||o.ph===null) continue;
      const od=SS.dec(o.ph); const wm=wantMn[o.op];
      if(wm&&od.mn!==wm) selfBad.push({at:H(o.ph),want:wm,got:od.mn});
      if(o.op==="cmp_imm"||o.op==="cmp_mem"){ const rg=o.reg;
        if(rg&&(rg==="x"||rg==="y")&&od.mn!=="cp"+rg) selfBad.push({at:H(o.ph),want:"cp"+rg,got:od.mn}); }
      if(o.op==="ld_imm"&&od.mn!=="ld"+(o.reg||"a")) selfBad.push({at:H(o.ph),want:"ld"+(o.reg||"a"),got:od.mn}); } }
  for(const l of e_ldys(st)) if(SS.dec(l.ph).mn!=="ldy") selfBad.push({at:H(l.ph),want:"ldy",got:SS.dec(l.ph).mn}); }
function e_ldys(st){ const out=[]; for(const e of st.entries) for(const l of e.ldys) out.push(l); return out; }
if(selfBad.length) throw new Error("静态名册自检失败："+JSON.stringify(selfBad.slice(0,8)));
const ROUTINES=[...new Set(SITES.map(s=>s.routine))];
const SITEPH=new Set(SITES.map(s=>s.ph));
const LDPH=new Map(); for(const st of SITES) for(const l of e_ldys(st)) LDPH.set(l.ph,{rn:st.routine,imm:l.imm});
/* 配方算子名册：ph → 该 ph 上出现过的算子形态（供取操作数与自检）*/
const OPPH=new Map();
for(const st of SITES) for(const e of st.entries) for(const row of e.guards.concat(e.arms)){
  for(const o of row.recipe.ops){ if(o.entry||o.ph===null) continue;
    if(!OPPH.has(o.ph)) OPPH.set(o.ph,{ph:o.ph,d:SS.dec(o.ph),ops:new Set()}); OPPH.get(o.ph).ops.add(o.op); } }
/* 分支名册：四例程体内全部相对分支（含静态层没登记的＝多一个证人不多）*/
const BR=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const BRPH=new Map();
for(const rn of ROUTINES){ const r=SS.routineByName.get(rn);
  for(const [lo,hi] of r.spans){ let ph=lo;
    while(ph<hi){ let d; try{ d=SS.dec(ph); }catch(e){ break; } if(!(d.len>0)) break;
      if(BR.has(d.mn)) BRPH.set(ph,{rn,d}); ph+=d.len; } } }
/* jsr 返回址（静态层判成 jsr 来源的那些臂）＋例程内全部 jsr 的返回址（多取不亏）*/
const RETPH=new Map();
for(const rn of ROUTINES){ const r=SS.routineByName.get(rn);
  for(const [lo,hi] of r.spans){ let ph=lo;
    while(ph<hi){ let d; try{ d=SS.dec(ph); }catch(e){ break; } if(!(d.len>0)) break;
      if(d.mn==="jsr") RETPH.set(ph+d.len,{rn,jsr:ph}); ph+=d.len; } } }
const RTSPH=new Map();
for(const rn of ROUTINES){ const r=SS.routineByName.get(rn);
  for(const [lo,hi] of r.spans){ let ph=lo;
    while(ph<hi){ let d; try{ d=SS.dec(ph); }catch(e){ break; } if(!(d.len>0)) break;
      if(d.mn==="rts") RTSPH.set(ph,rn); ph+=d.len; } } }
/* ── 机器 ─────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const n8=ours.romInfo.prg8k.length;
const logs=[]; let seq=0, frame=0; const missHook=[];
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ missHook.push(H(ph)); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const retAt=(lv)=>{ const sp=cpu.sp&0xff;
  return (m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; };
/* 无副作用读字节：零页＝mem；$8000+＝codeConst（%n8 回绕，与 bus.read 同）；MMIO 一律 null（本批用不到）*/
function obsByte(addr,box){ if(addr<0x2000){ box.b=m[addr&0x7ff]; box.p=null; return box.b; }
  if(addr>=0x8000){ const slot=ours.mmc3.prg[(addr-0x8000)>>13]%n8; const p=slot*0x2000+(addr&0x1FFF);
    const cc=bus.codeConst?bus.codeConst[p]:-1; box.p=p; box.b=cc>=0?cc:m[addr]; return box.b; }
  box.b=null; box.p=null; return null; }
function eaOf(d,x,y){ if(d.md==="z") return d.zp; if(d.md==="X") return (d.zp+x)&0xff;
  if(d.md==="Y") return (d.zp+y)&0xff; if(d.md==="a") return d.abs;
  if(d.md==="A") return (d.abs+x)&0xffff; if(d.md==="B") return (d.abs+y)&0xffff; return null; }
/* ── 本调用现场 CS[rn] ─────────────────────────────────────────────────── */
const CS=new Map();
for(const rn of ROUTINES) CS.set(rn,null);
/* [O] 层不单独成行（一次调用里同一条算子可能执行多次，逐行会把"观测密度"冒充成"事件"）：
 * 它的数据随 [B] 事件的 obs 快照出去，这里只留每地址的命中次数＝"这个算子本带有/no 样本"的证人。*/
const oRec={}; let oTotal=0, oDrop=0;
const obox={b:null,p:null};
/* ── [E] 入口 ─────────────────────────────────────────────────────────── */
/* ★挂点安装顺序＝执行顺序：后装的钩在外面。[E] 必须最后装（最外面），否则当例程入口
 * 那条指令自己也是配方算子时（slot_selector_a 的 `asl a`、window_state3b 的 `lda $0446,X`），
 * 里层的 [O] 会先跑，那一刻 CS 还没建立 ⇒ 观测被丢弃（实测丢弃 65/176/67/275 笔＝首版假象）。*/
const entryShell={}; const pendingE=[];
for(const st of SITES){ const rn=st.routine, e=SS.routineByName.get(rn).entry;
  if(SS.dec(e).mn==="jmp"||SS.dec(e).mn==="rts") throw new Error("入口不是直落，入口现场不可信："+rn);
  entryShell[rn]=(cpu.compiled[e]&&cpu.compiled[e].__idioOrig)?1:0;
  pendingE.push(()=>hook(e,(c,orig)=>{
    if(inWin(frame)){ const slot=m[0x19];
      const rec={s:seq++,t:"E",f:frame,rn,slot,a:c.a,x:c.x,y:c.y,c:c.c,z:c.z,n:c.n,v:c.v,
        pc:H4(c.pc),idx:m[0x43+c.x],v3b:m[0x3b],v19:slot,ret0:retAt(0),ret1:retAt(1)};
      CS.set(rn,{E:rec,obs:new Map(),nObs:new Map(),ldy:null,jsrC:new Map(),nJsr:0});
      logs.push(rec); }
    orig(c); })); }
/* ── [O] 配方算子现场（存进 CS，随分支事件一起出去）─────────────────────── */
for(const [ph,info] of OPPH){ const d=info.d;
  const rnOf=SS.routineAt(ph).name;
  hook(ph,(c,orig)=>{ if(inWin(frame)){ const cs=CS.get(rnOf);
      if(cs){ const ea=eaOf(d,c.x,c.y); let val=null,mp=null;
        if(ea!==null){ val=obsByte(ea,obox); mp=obox.p; }
        const k="ph$"+ph.toString(16);
        cs.nObs.set(k,(cs.nObs.get(k)||0)+1); oRec[k]=(oRec[k]||0)+1; oTotal++;
        cs.obs.set(k,{a:c.a,x:c.x,y:c.y,mem:val,ea:ea===null?null:ea,memPh:mp}); }
      else oDrop++; }
    orig(c); }); }
/* ── [R] jsr 返回址：子程序带回的旗标 ──────────────────────────────────── */
for(const [ph,info] of RETPH){ hook(ph,(c,orig)=>{ if(inWin(frame)){ const cs=CS.get(info.rn);
      if(cs){ cs.nJsr++; cs.jsrC.set(H(ph),{c:c.c,z:c.z,n:c.n,v:c.v,a:c.a,x:c.x,y:c.y}); } }
    orig(c); }); }
/* ── [B] 分支：跑前取旗标＋快照，跑后在逻辑空间比 pc ─────────────────────── */
let brOther=0, brBankBad=0, brRec=0, brNoCall=0, brSide={taken:0,fall:0,other:0};
for(const [ph,info] of BRPH){ const {rn,d}=info;
  hook(ph,(c,orig)=>{ const lpc=c.pc, slot=m[0x19];
    if(cpu.physOf(lpc)!==ph) brBankBad++;
    const cs=CS.get(rn);
    const pre={c:c.c,z:c.z,n:c.n,v:c.v,a:c.a,x:c.x,y:c.y};
    const snap=cs?Object.fromEntries(cs.obs):{};
    const nsnap=cs?Object.fromEntries(cs.nObs):{};
    const eSeq=cs?cs.E.s:null, ldy=cs?cs.ldy:null, jsrC=cs?Object.fromEntries(cs.jsrC):{};
    /* entry_a 只有一份＝例程入口现场的 A（静态层 atEntry 那条配方要它：bcc ph$1845d 的 C 来自入口那条 asl a）*/
    const entryA=cs?cs.E.a:null, eF=cs?cs.E.f:null;
    orig(c);
    const npc=c.pc;
    const taken=(npc===(d.target&0xffff))?1:0;
    const fall=(npc===((lpc+d.len)&0xffff));
    const side=taken?"taken":(fall?"fall":"other");
    if(side==="other") brOther++;
    if(inWin(frame)){ brRec++; brSide[side]++; if(!cs) brNoCall++;
      logs.push({s:seq++,t:"B",f:frame,rn,slot,br:H(ph),mn:d.mn,txt:d.text,tgt:H(d.target),
        taken,side,lpc:H4(lpc),npc:H4(npc),a:pre.a,x:pre.x,y:pre.y,
        c:pre.c,z:pre.z,n:pre.n,v:pre.v,idx:m[0x43+slot],ret0:retAt(0),
        eSeq,eF,entryA,ldy,jsrC,obs:snap,nObs:nsnap}); } }); }
/* ── [L] ldy #imm 装载点 ──────────────────────────────────────────────── */
for(const [ph,info] of LDPH){ const rn=info.rn;
  hook(ph,(c,orig)=>{ const preY=c.y; orig(c);
    if(inWin(frame)){ const cs=CS.get(rn);
      logs.push({s:seq++,t:"L",f:frame,rn,slot:m[0x19],br:null,site:H(ph),imm:info.imm,
        preY,postY:c.y,eSeq:cs?cs.E.s:null});
      if(cs&&c.y===info.imm) cs.ldy={ph,imm:info.imm,seq:seq-1}; } }); }
/* ── [S] 四个 sty 站 ─────────────────────────────────────────────────── */
for(const st of SITES){ hook(st.ph,(c,orig)=>{ const slot=c.x, preY=c.y, pre=m[0x43+slot];
    orig(c);
    if(inWin(frame)){ const cs=CS.get(st.routine);
      logs.push({s:seq++,t:"S",f:frame,rn:st.routine,site:H(st.ph),slot,x:c.x,preY,postY:c.y,
        pre,post:m[0x43+slot],v3b:m[0x3b],v19:m[0x19],ret0:retAt(0),
        ldy:cs?cs.ldy:null,eSeq:cs?cs.E.s:null}); } }); }
/* ── [X] rts：清空本调用现场 ──────────────────────────────────────────── */
for(const [ph,rn] of RTSPH){ hook(ph,(c,orig)=>{ orig(c); CS.set(rn,null); }); }
for(const f of pendingE) f();   /* [E] 最后安装＝包在最外面（见上） */
/* ── [W] $43..$49 总线写（独立第二路径）──────────────────────────────── */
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
  if(inWin(frame)&&addr>=0x43&&addr<0x43+7){
    const pc=cpu.pc, ph=cpu.physOf(pc); const r=resolveAt(ph,addr,cpu.x,cpu.y);
    if(!r){ unresW++; const k=H(ph)+"@$"+addr.toString(16); unresBy[k]=(unresBy[k]||0)+1; }
    logs.push({s:seq++,t:"W",f:frame,slot:addr-0x43,addr,vpre:m[addr],v:value,
      ip:r?H(r.ip):null,txt:r?r.txt:"(未反解)",own:r?((SS.routineAt(r.ip)||{}).name||null):null,
      ret0:retAt(0)}); }
  return ow(addr,value); };
/* ── 跑带 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)) logs.push({s:seq++,t:"F",f}); }
logs.sort((a,b)=>a.s-b.s);
fs.writeFileSync(arg("--json","/tmp/p5b60_life.jsonl"),logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 读数汇总（钉档用；键排序保证逐字节可比）────────────────────────────── */
const cs2={}; for(const l of logs) cs2[l.t]=(cs2[l.t]||0)+1;
const brBy={},sBy={},lBy={},wBy={},eBy={};
for(const l of logs){ if(l.t==="B"){ const k=l.br+" "+l.mn;
    if(!brBy[k]) brBy[k]={taken:0,fall:0,other:0,call:0,nocall:0};
    brBy[k][l.side]++; brBy[k][l.eSeq===null?"nocall":"call"]++; }
  else if(l.t==="S"){ sBy[l.site]=(sBy[l.site]||0)+1; }
  else if(l.t==="L"){ lBy[l.site+"#"+l.imm.toString(16)]=(lBy[l.site+"#"+l.imm.toString(16)]||0)+1; }
  else if(l.t==="W"){ wBy[l.ip||"(未反解)"]=(wBy[l.ip||"(未反解)"]||0)+1; }
  else if(l.t==="E"){ eBy[l.rn]=(eBy[l.rn]||0)+1; } }
if(missHook.length) throw new Error("挂点缺编译函数（这一层一次都不会执行＝没有证人）："+JSON.stringify(missHook));
const pin={band:bi,tape:TAPE,frames:N,S0,counts:cs2,brBy,sBy,lBy,wBy,eBy,oBy:oRec,oTotal,oDrop,
  brOther,brBankBad,brRec,brNoCall,brSide,unresW,
  entryShell,roster:{branches:BRPH.size,ops:OPPH.size,ldys:LDPH.size,sites:SITEPH.size,rets:RETPH.size,rtss:RTSPH.size}};
const sortk=(o)=>{const r={};for(const k of Object.keys(o).sort())r[k]=o[k]&&typeof o[k]==="object"?sortk(o[k]):o[k];return r;};
if(arg("--pin",null)) fs.writeFileSync(arg("--pin"),JSON.stringify(sortk(pin),null,1)+"\n");
console.log("band="+bi+"("+BANDN[bi]+") tape="+TAPE+" frames="+N+" 窗口 f>="+S0);
console.log("  名册：分支 "+BRPH.size+" 算子 "+OPPH.size+" ldy "+LDPH.size+" sty "+SITEPH.size+
  " jsr返回 "+RETPH.size+" rts "+RTSPH.size+"  缺壳钩 "+missHook.length);
console.log("  事件计数="+JSON.stringify(cs2));
console.log("  [B] 走向 taken/fall/other="+JSON.stringify(brSide)+"  无入口事件的分支="+brNoCall+
  "  落点未归类="+brOther+"  挂点物理址失配="+brBankBad+"  W 未反解="+unresW+
  (unresW?" top="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,5)):""));
console.log("  [O] 配方算子命中总次数="+oTotal+"  因无入口现场丢弃="+oDrop+
  "  有样本地址数="+Object.keys(oRec).length+"/"+OPPH.size+
  "  本带零样本算子="+JSON.stringify([...OPPH.keys()].map((x)=>"ph$"+x.toString(16)).filter((k)=>!oRec[k])));
console.log("  四站 sty 执行="+JSON.stringify(sBy));
console.log("  四例程入口="+JSON.stringify(eBy));
const zero=[]; for(const t of ["E","B","L","S","W"]) if((cs2[t]||0)===0) zero.push(t);
if(oTotal===0) zero.push("O");
console.log("  零事件层="+JSON.stringify(zero)+(zero.length?"  ⇒ 该层本带没有证人，判据须降 OBS":"  （各层都有样本）"));
if(zero.length) throw new Error("本带核心层零事件＝采集失效（不是证据）："+JSON.stringify(zero));
