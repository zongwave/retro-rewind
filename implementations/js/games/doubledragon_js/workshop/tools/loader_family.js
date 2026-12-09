"use strict";
/* P5b21 装载站家族的「选择条件」取证采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()）。
 * 问的问题只有一个：**谁、在什么条件下，进入这三个装载站家族**——
 *   ① 脚本家族 slot_scroll_tick_8020 → slot_state_tick_806e → script_cmd_8236
 *      → {script_state_gate_8279 | script_swap_delta_82c2} / script_neg_delta_82ed
 *      → script_flagset_jsr_830a → script_state_switch_8318 → {…三值轮换机 | 臂 18/25/39/27}
 *   ② obj_gate_cond_a329 → partner_load_a22b（写 26 / 108）
 *   ③ script_state_gate_8279 的距离清零站 sta $0316,X←$0
 * 观测分五层（各层独立，缺哪层就承认哪层没证据）：
 *   [S] 调度入口现场：slot_state_tick_806e 每次调用的入口快照（X=$3B，不是 $19）
 *   [E] 家族成员入口：谁进来的（硬件栈 c0/c1/c2 的 JSR 站点）＋入口快照
 *   [B] 家族 spans 内全部 57 条相对分支的 taken（phys 口径，同 P5b20）
 *   [D] 装载站观察：家族 spans 内**每一条改 A 的指令**执行时当场算预测值（同 P5b14 装载站纪律，
 *       但这里改成「钩在该指令自己的编译壳上、进指令前取现场」，不再依赖 onEnd 的左右移一格）
 *   [W] 写入面：$40..$4f（选择子＋$4A 标志）、$030f..$031c（角度/距离）、$041e..$0425（脚本计数）、
 *       $0446/$044a..$0450（partner 的两个标志）
 * 与 selector_life.js 的分工（**不要把两层混起来读**）：selector_life 答「谁写了 $43,x」，
 * 本工具答「是什么条件让那条写指令所在的家族被执行」。两者的 W 层口径重叠，故 [L0] 用
 * 同一条带做逐站计数对拍（交叉校验，不是重复劳动）。
 * 勘误继承：① taken 用 cpu.physOf(c.pc) 比 info.target（P5b19 §2.5/P5b20）；
 *   ② 「本次调用内截断」在这里用**全局指令序号 ic**＋**执行流 seq**做，不靠分支环
 *      （P5b20 §5 那条「同帧上一次访问污染臂判定」在本层直接绕开：装载站按 ic 距离判新鲜度，
 *       直落型臂天然可表达，因为它本来就是一次 D 事件）。
 * 用法: node tools/loader_family.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/lf.jsonl
 *      （--win 上界是**开区间**：3227-6000 才含 f5999）*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{ const t=String(v).trim(); return t.toLowerCase().startsWith("0x")
  ?parseInt(t,16):parseInt(t,10); };
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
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
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus, cc=bus.codeConst;
const readByte=(log)=>{ if(log<0x8000) return m[log];
  const ph=cpu.physOf(log); if(ph>=0&&cc&&cc[ph]>=0) return cc[ph]; return m[log]; };
const logs=[],miss=[],negs=[]; let seq=0, ic=0;
/* ── 家族清单（全按 phys 登记；每个名字都验过「全字节副本=1」，见 evidence 附录 [X0]）──────
 * 入口方式（静态闭合）：tick/cmd/neg/objgate/partner 只被 JSR 进入（无分支入口、前一条是 rts）；
 * gate 只被 ph$10268 beq 与 ph$102df bcc 进入；swap/flag/switch/tail9b3/clrctr/clrgate 同理，
 * 逐条见 tools/loader_family_static.js 的输出。*/
const FAM=[["slot_scroll_tick_8020","scroll",0],["slot_state_tick_806e","tick",1],
  ["script_cmd_8236","cmd",1],["script_state_gate_8279","gate",1],
  ["script_swap_delta_82c2","swap",1],["script_neg_delta_82ed","neg",1],
  ["script_flagset_jsr_830a","flag",1],["script_state_switch_8318","switch",1],
  ["script_tail_jsr89b3_8395","tail9b3",1],["script_clear_ctr_8399","clrctr",1],
  ["script_clear_ctr_gated_839f","clrgate",1],["obj_gate_cond_a329","objgate",1],
  ["partner_load_a22b","partner",1]];
/* 装载站观察只挂在**装载家族**上（不含 scroll/tick：它们不是写手所在例程，
 * 每调用一次的 13 条 lda 会把 D 层刷成噪声）。*/
const LOADER=new Set(["cmd","gate","swap","neg","flag","switch","tail9b3","clrctr","clrgate","objgate","partner"]);
/* idiom 注册表里**所有**例程的入口物理址。为什么要这个集合（本批新学到的量具事实）：
 * applyIdioms 把每个已证例程的入口址换成 makeShell 造的「例程形状壳」，该壳在
 * while 循环里逐条派发编译函数，且 ph===entry 那一支直接调 gen(c)（装配期存下的**原始**
 * 编译函数），不再经 cpu.compiled[entry]。后果＝**装在入口址上的钩子一次调用会跑完整条例程**，
 * 「这一条指令执行后的 A」变成「整条例程执行完的 A」（首跑实测 ph$1030a lda $0371,X
 * 预测 0／obs 128，差的正是本例程后面那条 ora #$80）。中段址不受影响（壳每轮重新查
 * cpu.compiled[ph]）⇒ 装载站/分支钩子一律避开入口址，入口现场改由 [E] 层负责。*/
const ENTRY=new Set(SS.routines.map((r)=>r.entry));
const RTAB=new Map();   // phys → {fam, tag}
const spansOf=(nm)=>{ const r=SS.routineByName.get(nm); if(!r) throw new Error("idiom 未登记 "+nm); return r; };
for(const [nm,tag] of FAM){ const r=spansOf(nm); for(const [lo,hi] of r.spans){ RTAB.set(r.entry,{tag,nm,entry:lo}); } }
/* ── ① 调度层 lap＋全局指令序号（口径同 P5b12/P5b14：cpu.onEnd 每指令末尾一次）────────── */
const SCHED=[[0xed88,0xa9,"head"],[0xedc0,0x20,"chain"]];
for(const [log,op] of SCHED){ if(SS.P[0x10000+log]!==op) throw new Error("调度层挂点自检失败 log$"+log.toString(16)); }
let frame=0, lap=-1; const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; const pc=cpu.pc;
  if((pc===0xed88||pc===0xedc0)&&cpu.physOf(pc)===0x10000+pc){ if(pc===0xed88) lap++;
    else if(inWin(frame)) logs.push({s:seq++,t:"chain",f:frame,lap}); }
  if(oe) oe(); };
/* ── ② 通用编译壳挂钩（缺壳当场记负例，绝不静默）────────────────────────────────── */
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:"ph$"+ph.toString(16)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
/* ── ③ 入口快照 ─────────────────────────────────────────────────────────────── */
const snap=(c,X)=>({ x:X, v19:m[0x19], v43:m[0x43+X], v4a:m[0x4a+X], v3c:m[0x3c+X],
  v325:m[0x0325+X], v359:m[0x0359+X], v361:m[0x0361+X], v369:m[0x0369+X], v371:m[0x0371+X],
  vbf:m[0x00bf+X], vbd:m[0x00bd+X], v44a:m[0x044a+X], v41e:m[0x041e+X], v316:m[0x0316+X],
  v30f:m[0x030f+X], v63:m[0x0063+X], v422:m[0x0422], vd1:m[0x00d1], ve0:m[0x00e0] });
/* 硬件栈三层：JSR 先推高后推低 ⇒ 第 lv 层低在 sp+1+2lv、高在 sp+2+2lv；
 * 压栈值是 JSR 最后一字节地址 ⇒ 指令起点 r-2，r-1 落在操作数内（P5b14 血泪勘误沿用）。*/
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const inPh=cpu.physOf((r-1)&0xffff), jsrPh=cpu.physOf((r-2)&0xffff);
  const own=inPh>=0?(SS.routineAt(inPh)||{}).name:null;
  return {r:r.toString(16),ph:jsrPh>=0?"ph$"+jsrPh.toString(16):null,
    own:own||null,jsr:jsrPh>=0&&SS.dec(jsrPh).mn==="jsr"?1:0}; };
/* ── ③b 定点干预（L3；沿用 P5b10/P5b17 规范：单变量、挂在决策点之前、保留对照运行）────
 * 用法 --at <帧> --slot <X> [--member tick] [--field 4a|43|3c|0325|044a|0361|03c] --op or|and|set
 *      --val <数>。写内存走 m[addr]（与磁带 pokes 同一条通道），并单独记一条 IV 事件，
 *      分析层拿它做「干预前后现场」与「基线逐字段对照」。*/
const IV=arg("--at",null)===null?null:{f:parseInt(arg("--at","0"),10),slot:parseInt(arg("--slot","0"),10),
  member:arg("--member","tick"),field:arg("--field","4a"),op:arg("--op","or"),val:NUM(arg("--val","0"))};
/* 勘误（本批）：--val 原先固定按十进制解析，parseInt("0x7f",10)==0、parseInt("0x80",10)==0，
 * 于是「清 bit7」的 and 0x7f 变成 and 0（整个字节清零＝多变量干预），「置 bit7」的 or 0x80
 * 变成 or 0（假手术）。首跑实测：所谓 ivC 的 IV 事件记成 op=or val=0 pre=0 post=0，
 * 全带事件数与基线逐项相同（等于没干预）。现在 0x 前缀走十六进制。 */
const FIELDS={"43":0x43,"4a":0x4a,"3c":0x3c,"0325":0x0325,"044a":0x044a,"0361":0x0361,"0359":0x0359,"0369":0x0369};
if(IV&&!FIELDS[IV.field]) throw new Error("--field 只认 "+Object.keys(FIELDS).join("/"));
/* ── ④ [E] 家族成员入口 ──────────────────────────────────────────────────────── */
let tickCall=0, curTick=0;
for(const [nm,tag,isFam] of FAM){ const r=spansOf(nm);
  const ok=hook(r.entry,(c,orig)=>{
    const X=(tag==="tick")?m[0x3b]:c.x;    // tick 的首指令就是 ldx $3b ⇒ 入口现场取 $3B；其余取真实 X
    let iv=null;
    if(IV&&tag===IV.member&&frame===IV.f&&X===IV.slot&&m[0x3b]===IV.slot){
      const addr=FIELDS[IV.field]+X, pre=m[addr];
      const post=IV.op==="or"?(pre|IV.val)&0xff:IV.op==="and"?(pre&IV.val)&0xff:IV.val&0xff;
      m[addr]=post; iv={f:frame,member:tag,X,addr,pre,post,op:IV.op,val:IV.val};
      logs.push({s:seq++,t:"IV",f:frame,lap,ic,...iv}); }
    const sn=inWin(frame)?snap(c,X):null, xr=c.x, v3b=m[0x3b];
    const ci0=inWin(frame)?callInfo(0):null, ci1=inWin(frame)?callInfo(1):null, ci2=inWin(frame)?callInfo(2):null;
    if(tag==="tick"&&inWin(frame)){ tickCall++; curTick=tickCall; }
    /* seq 必须在 orig **之前**分配：入口壳会在一次调用里跑完整条例程，若等 orig 之后再取号，
     * [E] 会排到自己的子事件（体内的 B/D/W）后面，执行流序号就不再是祖先序。 */
    const es=seq++;
    orig(c);
    if(!sn) return;
    const L={s:es,t:"E",m:tag,nm,f:frame,lap,ic,tk:curTick,X,xr,v3b,...sn};
    if(iv) L.iv=1;
    L.c0=ci0; L.c1=ci1; L.c2=ci2;
    logs.push(L); });
  if(!ok) miss.push({neg:"entry_hook_fail",nm}); }
/* ── ⑤ [B] 家族 spans 内全部相对分支的 taken ──────────────────────────────────── */
let brHooked=0, brUnres=0, brCnt=0, brOnEntry=0, dOnEntry=0;
const BRGATE=new Set([0x10072,0x10078,0x1008c,0x1009a,0x1009e,0x100a4,0x100a9]); // tick 的门阶梯
for(const [nm,tag] of FAM){ const r=spansOf(nm);
  for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)){p++;continue;}
      if(/^(bcc|bcs|beq|bne|bmi|bpl|bvs|bvc)$/.test(d.mn)){
        if(ENTRY.has(p)){ brOnEntry++; p+=d.len; continue; }   // 入口址的壳跑整条例程，见 ENTRY 注
        const pph=p, blen=d.len, tgt=d.target, gate=BRGATE.has(p);
        const ok=hook(p,(c,orig)=>{ orig(c); if(!inWin(frame)) return;
          const np=cpu.physOf(c.pc), taken=(np===tgt)?1:0;
          if(np!==tgt&&np!==pph+blen) brUnres++;
          /* B 事件的判定现场：分支本身不改这些字节 ⇒ orig 之后读 == 判定时刻。
           * 取**寄存器 X**（tick 门阶梯处 X 已被入口 ldx $3b 定成 $3B，两者在该处相等）；
           * 两套索引都留（x=寄存器 X，x3b=$3B），谁用哪套由分析层按站点定，采集层不猜。 */
          const X=c.x;
          const L={s:seq++,t:"B",m:tag,f:frame,lap,ic,ph:"ph$"+pph.toString(16),mn:d.mn,
            tgt:"ph$"+tgt.toString(16),tk:taken,x:X,x3b:m[0x3b],y:c.y,
            v43:m[0x43+X],v4a:m[0x4a+X],v3c:m[0x3c+X],v361:m[0x0361+X],v359:m[0x0359+X],
            v325:m[0x0325+X],v044a:m[0x044a+X],vbf:m[0x00bf+X],v446:m[0x0446+X],
            z29:m[0x29],z2a:m[0x2a],z2b:m[0x2b],z2c:m[0x2c],z2f:m[0x2f],z30:m[0x30],
            v19:m[0x19],v1a:m[0x1a],
            v422:m[0x0422],vd1:m[0x00d1],ve0:m[0x00e0]};
          if(gate) L.g=m[0x0369+X];
          logs.push(L); brCnt++; });
        if(ok) brHooked++; }
      p+=d.len; } } }
/* ── ⑥ [D] 装载站观察：家族 spans 内每条改 A 的指令，进指令前取现场、当场算预测值 ─────
 * 强证据 cls：立即数 / 各种寻址的 lda（读内存，索引寄存器不被本指令改，故 post 读也安全）/
 *   and/ora/eor/asl/lsr 立即与累加器形 / txa/tya/pla。
 * 弱证据 cls=weak：adc/sbc（输入含进位与进来的 A）。
 * 自检：强 cls 必须 pred===obs，否则记进 negs（这一条查的是预测器本身，不是规则）。*/
const AW=/^(lda|and|ora|eor|adc|sbc|pla|txa|tya|asl|lsr|rol|ror)$/;
let dHooked=0, dExec=0;
const defCnt={strong:0,weak:0,bad:0};
for(const [nm,tag] of FAM){ if(!LOADER.has(tag)) continue; const r=spansOf(nm);
  for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)){p++;continue;}
      const accForm=/^(asl|lsr|rol|ror)$/.test(d.mn)?d.md==="m":true;
      if(AW.test(d.mn)&&accForm){
        if(ENTRY.has(p)){ dOnEntry++; p+=d.len; continue; }   // 同上：入口址交 [E] 层
        const pph=p, md=d.md,mn=d.mn,zp=d.zp,abs=d.abs,imm=d.imm;
        const ok=hook(p,(c,orig)=>{
          const pa=c.a,px=c.x,py=c.y,pc=c.c,pX=c.x,pY=c.y; let pred=null,cls="weak";
          if(mn==="lda"){ let ea=null;
            if(md==="i"){pred=imm;cls="strong";}
            else if(md==="z") ea=zp; else if(md==="Z"||md==="X") ea=(zp+px)&0xff;
            else if(md==="Y") ea=(zp+py)&0xff; else if(md==="a") ea=abs;
            else if(md==="A") ea=(abs+px)&0xffff; else if(md==="B") ea=(abs+py)&0xffff;
            else if(md==="X1") { const q=(zp+px)&0xff; ea=m[q]|(m[(q+1)&0xff]<<8); }
            else if(md==="Y1") { const q=zp&0xff; const ptr=m[q]|(m[(q+1)&0xff]<<8); ea=(ptr+py)&0xffff; }
            if(ea!==null&&md!=="i"){ pred=readByte(ea&0xffff); cls="strong"; } }
          else if(mn==="txa"){pred=px;cls="strong";} else if(mn==="tya"){pred=py;cls="strong";}
          else if(mn==="pla"){pred=m[0x100|((c.sp+1)&0xff)];cls="strong";}
          else if(md==="i"||md==="m"){ const o=imm;
            if(mn==="and") pred=o===undefined?null:(pa&o);
            else if(mn==="ora") pred=o===undefined?null:(pa|o);
            else if(mn==="eor") pred=o===undefined?null:(pa^o);
            else if(mn==="asl") pred=(pa<<1)&0xff; else if(mn==="lsr") pred=pa>>1;
            else if(mn==="rol"||mn==="ror") pred=null;
            else pred=null;   // adc/sbc 留弱证据（输入含进位）
            if(pred!==null) cls="strong"; }
          orig(c); if(!inWin(frame)) return;
          const obs=c.a, okp=(cls==="strong")?(pred===obs):true;
          dExec++; defCnt[cls==="strong"?"strong":"weak"]++;
          if(cls==="strong"&&!okp) defCnt.bad++;
          const L={s:seq++,t:"D",m:tag,f:frame,lap,ic,ph:"ph$"+pph.toString(16),
            txt:d.text,cls, pred, obs, ok:okp?1:0, x:pX, y:pY, a0:pa};
          logs.push(L);
          if(cls==="strong"&&!okp) negs.push({f:frame,lap,ic,ph:"ph$"+pph.toString(16),txt:d.text,cls,pred,obs,x:pX,y:pY,a0:pa}); });
        if(ok) dHooked++; }
      p+=d.len; } } }
/* ── ⑦ [W] 写入面 ────────────────────────────────────────────────────────────── */
/* [W] 归属：从「写指令执行后的 PC」反查指令起点（l=1..4 逐一试 dec，长度必须正好补齐到 ph）。
 * 支持 zp / zp,X / zp,Y / abs / abs,X / abs,Y 六种落点算式——resolveWrite 只认高字节为 0 的
 * 零页与 abs 形态，本批要收的 $0316,X 与 $044a,X 它一律反解不出，故自带一份。 */
/* 勘误（本批）：WR 原先只认 sta/stx/sty/inc/dec，于是**内存形移位/轮转 RMW**
 * （asl/lsr/rol/ror abs,x）反解不出来。advL3 带实测 434 条 W 全部落在这一型——
 * ph$09959 的 `lsr $0316,X`（state60_65_countdown_9933 的距离折半站）。
 * 本表按核内实际存在的写内存指令补齐（核里没有 stz/trb/tsb）。
 * RMW 机器事实：编译核把 RMW 展开成「读→写回原值→写回结果」两次 bus.write，
 * 故这类站每次执行产**两条** W（第一条恒 vpre==v），语义写入次数＝事件数/2。 */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||d.mn===undefined) continue; if(!WR.has(d.mn)) continue;
    let ea=null; const md=d.md;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) continue;
    const base=(md==="a"||md==="A"||md==="B")?d.abs:d.zp;
    const slot=md==="A"?((ea-base)):(md==="B"?((ea-base)):(md==="X"||md==="Z"?((base+x)&0xff)-base:(md==="Y"?((base+y)&0xff)-base:0)));
    return {ip,txt:d.text,mn:d.mn,md,base,idx:(md==="X"||md==="Z")?"X":(md==="Y"?"B":""),slot}; }
  return null; }
const RANGES=[[0x40,0x50],[0x030f,0x031d],[0x041e,0x0426],[0x0446,0x0447],[0x044a,0x0451]];
const inR=(a)=>RANGES.some(([lo,hi])=>a>=lo&&a<hi);
let unresW=0; const unresBy={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(inWin(frame)&&inR(addr)){
    const ph=cpu.physOf(cpu.pc);   // 注意：这是**写指令执行后**的 PC，实际写指令在 ph-len（P5b19 §2.7）
    const r=resolveAt(ph,addr,cpu.x,cpu.y); const ip=r?r.ip:null;
    const own=ip!==null?(SS.routineAt(ip)||{}).name:null;
    const L={s:seq++,t:"W",f:frame,lap,ic,addr,vpre:m[addr],v:value,a:cpu.a,x:cpu.x,y:cpu.y,
      ph:(ip===null?null:"ph$"+ip.toString(16)),after:"ph$"+ph.toString(16),own:own||null,tk:curTick};
    if(r){ L.ip="ph$"+r.ip.toString(16); L.txt=r.txt; L.base=r.base; L.idx=r.idx||"";
      L.slot=r.slot; }
    else{ L.txt="(未反解)";   // W 层盲区：反解不出写指令起点。advL3 带首跑在此崩过（见证据正文 §2）
      unresW++; const k="after ph$"+ph.toString(16)+" addr$"+addr.toString(16);
      unresBy[k]=(unresBy[k]||0)+1;
      L.pc="$"+cpu.pc.toString(16); }
    logs.push(L); }
  return ow(addr,value); };
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)) logs.push({s:seq++,t:"frame",f,lap,h0:m[0x0043],h1:m[0x0044],h2:m[0x0045],h3:m[0x0046],
    q0:m[0x004a],q1:m[0x004b],tk:curTick,ic}); }
/* 事件按分配到的 seq 落盘（文件序==seq 序）：[E] 的号在 orig 前取，但 push 在 orig 后，
 * 直接 map 写出会让 E 排到子孙之后 ⇒ 落盘前统一按 s 排序。 */
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/lf.jsonl"); fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
fs.writeFileSync(out+".neg.json",JSON.stringify(negs,null,1));
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）");
console.log("  挂钩：家族入口="+FAM.length+" 分支壳="+brHooked+"（家族 spans 内共 57 条相对分支）装载站壳="+dHooked
  +" 因落在例程入口址而避开：分支="+brOnEntry+" 装载站="+dOnEntry+" 缺壳="+miss.length
  +(miss.length?" 缺壳明细="+JSON.stringify(miss.slice(0,6)):""));
console.log("  分支 taken 未归类（physOf(pc) 既非 target 也非 ph+len）="+brUnres+"（必须 0）");
console.log("  W 未反解（写指令起点反解失败＝W 层盲区）="+unresW
  +(unresW?" 明细(top10)="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,10)):""));
console.log("  D 层执行="+dExec+" 强="+defCnt.strong+" 弱="+defCnt.weak+" 强证据自检失配="+defCnt.bad);
console.log("  事件计数="+JSON.stringify(cs)+" 自检反例="+negs.length);
