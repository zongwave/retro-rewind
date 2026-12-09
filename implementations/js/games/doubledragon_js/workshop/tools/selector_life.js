"use strict";
/* P5b14 选择子生命周期事件流（R-MOVE-2 取证第二半；纯取证，零规则落地）。
 * 目标：把每一次对 $43,x（handler 选择子＋bit7 一次性闸门）的写入还原成
 *   「哪条写指令 → 哪个已证例程 → 谁调用它 → 前面走过了哪些分支判定 → 写入时槽状态是什么」。
 * 与 P5b13 的 motion_paramlife.js 三处口径差别（都在证据文档里逐条记账）：
 *   ① 采集覆盖 $40..$4f；**写手指令形态**按实际操作码定（STA $43,X / STY $43,X /
 *      STA $45,X / INC $43,X / STA $4a,X … 各记各的，不看地址区间猜指令），
 *      而**是否属于选择子数组按目标地址定**（$43..$49＝槽 0..6 的选择子字节）。
 *      两件事不能混：本批自查发现 **STA $45,X 带内 X 只取 0/1 ⇒ 落点恰是 $45/$46
 *      ＝槽 2/3 的选择子字节**，与 STA $43,X(X=2/3) 写的是同一批字节（逐地址影子字节
 *      链式相接违例 0 为证，见 [A3]）⇒ 它们**是**选择子写手，不能按"另一张表"剔除。
 *      （首版按 base 分数组，把 115 条 $45,X 写划成"非 $43,x 写"，方向错了；
 *       P5b13 的 476 条总数本来就对，需要勘的是"按槽/按写手指令形态"这两个口径。）
 *   ② 记 y 与栈上返回址（P5b13 的 W43 没有 y ⇒ STY $43,X 这类写反解不出指令）。
 *   ③ 决策分支环：挂在 SS.branchOf 全集 = **145 个含 $43/$45/$3c/$6c 写的已证例程内的 962 条
 *      相对分支**上记 taken（其中"含选择子 $43/$45 写"的 123 个例程占 778 条），
 *      写事件携带最近 16 条分支（环形缓冲 RN=16），离带 [D] 再筛出属于本例程者——
 *      回答"什么判定"，而不是只看静态可达。（勘正：本注释首版写"123 个例程/778 条分支/最近 12 条"，
 *      那是只按 $43/$45 两个基址数的候选集与旧的环长，与实际挂点集合不符，按实测改正。）
 *   ④ **装载站观察**（本批把"值来源"从静态线性反汇编换成可裁决观测，纪律同 P5b13）：
 *      静态 feeder 会跨分支取常数（ph$184af 静态判 #$45，带内 11 次实写 0x2D/0x33），
 *      所以不猜臂——改为观察"写入前最后一次执行的赋值指令"，用**该指令自己的操作数**
 *      当场算预测值（常数/表+索引/间址指针/寄存器传递/入口寄存器）。执行与否用 P5b12
 *      定案的连续观察对：onEnd 的 pc 是下一条待执行址 ⇒ "def@D 执行过"= 上一次观察
 *      pc===log(D) 且本次 pc===log(D+len) 且两侧 physOf 都落回同一个 phys。
 *   ⑤ **P5b20 两处口径修复**（详见上面 ③ 与写手层的注释）：分支 taken 按 physOf 比较；feeder 按
 *      传输寄存器问值来源。二者只动「分支层」与「值来源层」，事件层（总线写、归属、装载站）
 *      的字段一字不改——本批的回归自证就是把两次采集的 jsonl 去掉 {br,fk,fe,arm,alts,sdp,pred,ok}
 *      之后与 P5b19 已提交那份比逐字节相同。
 * 用法: node tools/selector_life.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/sl.jsonl
 *      （--win 上界是**开区间**：3227-6000 才含 f5999；写成 3227-5999 会整帧丢掉末帧事件，P5b20 §6.1）*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
/* --tape：默认 tape_play1，与 P5b14 已提交那条带逐字节同口径（不带该参数的运行必须能复现
 * evidence/p5b14_selector_life.txt 的分析器输出，这是本批改动的自证）。P5b18 发现「含运动尾的
 * handler 索引集合 M 换带不闭合」之后，写手归属必须能在**别的带**上重跑，否则答不了
 * 「M 到底随什么变化」。除磁带之外没有任何口径改动。*/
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
const cc=bus.codeConst;
const readByte=(log)=>{ if(log<0x8000) return m[log];
  const ph=cpu.physOf(log); if(ph>=0&&cc&&cc[ph]>=0) return cc[ph]; return m[log]; };
const logs=[],miss=[],negs=[]; const cnt={}; const bump=(k)=>{cnt[k]=(cnt[k]||0)+1;};
/* ── ① 调度层 lap（口径同 P5b12/P5b13：cpu.onEnd，编译块内每指令末尾）─────────── */
const SCHED=[[0xed88,0xa9,"head"],[0xedc0,0x20,"chain"]];
for(const [log,op] of SCHED){ if(SS.P[0x10000+log]!==op) throw new Error("调度层挂点自检失败 log$"+log.toString(16)); }
let frame=0, lap=-1;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ const pc=cpu.pc;
  if((pc===0xed88||pc===0xedc0)&&cpu.physOf(pc)===0x10000+pc){
    if(pc===0xed88) lap++;
    else if(inWin(frame)) logs.push({t:"chain",f:frame,lap}); }
  if(oe) oe(); };
/* ── ② 运动层（compiled 派发口径，同 P5b12 定案）─────────────────────────────── */
const MOT=[[0x8058,"ring"],[0x805a,"scan"],[0x80ad,"enter"],[0x80b7,"route"],[0x9e38,"K"]];
const hook=(ph,tag,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:ph.toString(16),tag}); return; }
  cpu.compiled[ph]=(c)=>{ if(inWin(frame)){ const L={t:tag,f:frame,lap}; fn(L,c); logs.push(L); } orig(c); }; };
for(const [ph,tag] of MOT) for(let b=0;b<2;b++){ /* 只在 phys===log 的窗口注册（P5b12 同名异体教训）*/ }
for(const [ph,tag] of MOT) hook(ph,tag,(L,c)=>{ const sl=(tag==="enter")?c.a:m[0x19];
  if(tag==="scan"){ L.s=c.y; L.v=m[0x003c+c.y]; L.d=m[0x0316+c.y]; }
  else if(tag==="enter"){ L.s=c.a; L.d=m[0x0316+c.a]; L.h=m[0x0043+c.a]; }
  else if(tag==="route"){ L.s=m[0x19]; L.d=m[0x0316+sl]; L.h=m[0x0043+sl]&0x7f; L.b7=(m[0x0043+sl]&0x80)?1:0; }
  else if(tag==="K"){ L.s=sl; L.d=m[0x0316+sl]; } });
/* 写手例程入口的"入口 A/Y"：有些例程体内不给 A 赋值（A 是调用方留下的），只在本例程里
 * 做一次 AND/ORA ⇒ 预测必须以"入口时刻的 A"为输入，静态反汇编看不到这个源。 */
const entryReg=new Map();
for(const r of SS.writerRoutines){ const orig=cpu.compiled[r.entry]; if(!orig) continue;
  cpu.compiled[r.entry]=(c)=>{ if(inWin(frame)) entryReg.set(r.entry,[c.a,c.y]); orig(c); }; }
/* ── ③ 决策分支环：branchOf 全集（145 个写手例程 / 962 条相对分支）───────────── */
/* **taken 判定勘正（P5b20，P5b19 §2.5 登记）**：原判定式 `c.pc===info.target` 拿**逻辑** PC 去比
 * **物理**址。`info.target` 由静态反汇编在 P（物理 PRG 拼接数组）上算出，而 c.pc 是 CPU 的逻辑 PC；
 * 两者只在 bank0-7 数值相等（p2log 对 bank>=8 给 $8000/$A000 窗口址，如 ph$1037e → log $837E）。
 * 后果：物理 bank>=8 里的分支**永远记成 not taken**，于是所有多臂常数站全被判成「未定臂」
 * （play1 158 条／advL3 112 条 CONST 不可判）。改成比 physOf(c.pc)——与本文件装载站层同一条口径
 * （装载站按 phys 配对，P5b14 就写过「log 址多对一，按 log 配会把 bank4 记到 bank10 头上」）。
 * 自检：每次钩子触发都必须归入 taken／not-taken 两类之一；若 physOf(c.pc) 既不等于 target 也不等于
 * ph+len，计入 brUnres 并打印（不静默）。跨窗口的相对分支（目标跨过 $8000/$A000 边界）会落进这一类。*/
const RN=16, rPh=new Int32Array(RN), rTk=new Int8Array(RN); let rp=0;
let brHooked=0, brMiss=0;
const brStats={"bank0-7":[0,0],"bank>=8":[0,0]}; let brUnres=0;
for(const [ph,info] of SS.branchOf){ const orig=cpu.compiled[ph];
  if(!orig){ brMiss++; continue; }
  brHooked++;
  const blen=SS.dec(ph).len, bkey=ph>=0x10000?"bank>=8":"bank0-7";
  cpu.compiled[ph]=(c)=>{ orig(c);
    if(inWin(frame)){ const np=cpu.physOf(c.pc), taken=(np===info.target)?1:0;
      rPh[rp]=ph; rTk[rp]=taken; rp=(rp+1)%RN;
      const st=brStats[bkey]; st[0]++; st[1]+=taken;
      if(np!==info.target&&np!==ph+blen) brUnres++; } };
}
/* ── ④ 装载站观察（可裁决层；纪律同 P5b13"静态只算候选，逐例预测命中才算证据"）────
 * 观察口径：onEnd 每指令末尾触发一次，cpu.pc=下一条待执行址。所以"位于 ph D 的赋值指令
 * 刚执行完"= 本次 physOf(pc)===D+len 且上一次 physOf===D（**按 phys 配对**：本带 mmc3.prg
 * 逐帧变化，log 址是多对一，按 log 配会把 bank4 的执行记到 bank10 的同名异体头上）。
 * NMI 若插在 D 与 D+len 之间则配不成对 ⇒ 少记不误记（宁可漏记，也不把"分支正好跳进
 * D+len"当成装载站执行过）。
 * 预测口径：只用**该指令自己的操作数 + 进指令前的现场**。进指令前的现场＝上一次 onEnd
 * 看到的 a/x/y/sp/c——上一次 onEnd 正好发生在"前一条指令刚执行完"那一刻，所以它就是本
 * 指令的输入现场（onEnd 每指令都发，不会跳号）。
 *   常数=立即数；表=基址+进指令时的 X/Y 读字节；间址=读指针再读字节；传递(TYA/TAX/…)=
 *   源寄存器的进指令值；INY/DEY=进指令值 ±1；PLA=栈里那个字节(用进指令前的 SP 算)
 *   ⇒ 全部"由操作数算出"，不是把观察到的结果抄回来。
 *   ALU(AND/ORA/EOR/ADC/SBC)与 ASL/LSR/ROL/ROR 的输入本来就是"进来的 A"，静态看不见
 *   ⇒ 用进指令前的 A 作输入，整条标 **weak**（同 P5b13 的 CALLER_A 弱证据口径，
 *   不与"常数/表/指针"级证据混记）。
 * 自检：同一时刻寄存器已被该指令改过 ⇒ 当场比"预测 vs 实际"。这条**只用于查预测器本身
 * 建模错在哪**，不作为装载归属的证据（否则会退化成"把观察抄一遍"）。
 * 新鲜度：装载站必须晚于"最近一次写手例程入口"才算本例程的装载；否则该次写入的 A/Y 是
 * 上游留下的，改用入口寄存器预测——这条预测的可证伪内容是"入口到写入之间没有任何给该
 * 寄存器赋值的指令执行过"（装载站集合不全就会被否证）。*/
const DI=SS.buildDefIndex();
const readWord=(a)=>readByte(a&0xffff)|((readByte((a+1)&0xffff))<<8);
let defSeq=0; const lastDef={A:null,Y:null,X:null};
let entryPh=null, entryA=null, entryY=null, entrySeq=-1, nd=0;
let prevPh=-1, preA=0, preX=0, preY=0, preSp=0, preC=0;
const defHit={A:[0,0,0,0],Y:[0,0,0,0],X:[0,0,0,0]};   // [执行数, 预测=实际, 预测≠实际, 预测不可算]
const defMiss=new Map(); const defRegion={};
/* 取"参与运算的那个内存/立即操作数"（不是 A 本身）；认不出的模式返回 null ⇒ 不猜 */
function opd(d,pre){ switch(d.md){
    case "i": return d.imm; case "z": return readByte(d.zp);
    case "X": return readByte((d.zp+pre.x)&0xff); case "Y": return readByte((d.zp+pre.y)&0xff);
    case "a": return readByte(d.abs&0xffff); case "A": return readByte((d.abs+pre.x)&0xffff);
    case "B": return readByte((d.abs+pre.y)&0xffff); case "I": return readByte(readWord((d.zp+pre.x)&0xff)&0xffff);
    case "J": return readByte((readWord(d.zp)+pre.y)&0xffff);
    default: return null; } }
const SRCMD={i:"imm/常量",z:"mem/zp",X:"mem/zp,X",Y:"mem/zp,Y",a:"mem/abs",A:"mem/abs,X",
  B:"mem/abs,Y(表)",I:"ptr/(zp,X)",J:"ptr/(zp),Y"};
function defPred(d,pre){ const A=(v,p,w)=>({pred:v,psrc:p,weak:w?1:0});
  switch(d.mn){
    case "lda": case "ldx": case "ldy": { const v=opd(d,pre);
      return v===null?A(null,"mode-unmodeled:"+d.md,1):A(v&0xff,SRCMD[d.md]||("mem/"+d.md)); }
    case "tya": return A(pre.y,"reg"); case "tay": return A(pre.a,"reg");
    case "txa": return A(pre.x,"reg"); case "tax": return A(pre.a,"reg");
    case "iny": return A((pre.y+1)&0xff,"reg"); case "dey": return A((pre.y-1)&0xff,"reg");
    case "inx": return A((pre.x+1)&0xff,"reg"); case "dex": return A((pre.x-1)&0xff,"reg");
    case "pla": return A(m[0x100|((pre.sp+1)&0xff)],"pla",1);
    case "asl": case "lsr": case "rol": case "ror": {      // 累加器形态(md==="c")才动 A
      const v=pre.a;
      if(d.mn==="asl") return A((v<<1)&0xff,"alu",1);
      if(d.mn==="lsr") return A(v>>1,"alu",1);
      if(d.mn==="rol") return A(((v<<1)|preC)&0xff,"alu",1);
      return A((preC<<7)|(v>>1),"alu",1); }
    case "and": case "ora": case "eor": case "adc": case "sbc": {
      const v=pre.a, k=opd(d,pre);
      if(k===null) return A(null,"alu-mode-unmodeled:"+d.md,1);
      if(d.mn==="and") return A(v&k,"alu",1); if(d.mn==="ora") return A(v|k,"alu",1);
      if(d.mn==="eor") return A(v^k,"alu",1);
      if(d.mn==="adc") return A((v+k+preC)&0xff,"alu",1);
      return A((v-k-1+preC+0x100)&0xff,"alu",1); }
    default: return A(null,"mn-unmodeled:"+d.mn,1); } }
const oePrev=cpu.onEnd;
cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc);
  if(ph>=0){ let d=DI.byNext[ph];
    while(d){ if(prevPh===d.ph){
        const pre={a:preA,x:preX,y:preY,sp:preSp,c:preC};
        const obsNow=d.reg==="A"?cpu.a:d.reg==="Y"?cpu.y:cpu.x;
        const pr=defPred(d,pre); defSeq++;
        const h=defHit[d.reg]; h[0]++;
        if(pr.pred===null)h[3]++; else if(pr.pred===obsNow)h[1]++; else { h[2]++;
          const tgt=d.md==="i"?null:(d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="I"||d.md==="J")?d.zp:d.abs;
          const rg=tgt===null?"imm":(tgt<0x2000?"RAM":(tgt<0x4000?"PPU/APU 寄存器":(tgt<0x6000?"空/开放总线":(tgt<0x8000?"WRAM":"ROM 窗口(读的是被抹 0xFF 的代码字节)"))));
          const kk=d.mn+" "+(d.md==="i"?"#imm":d.md)+" @"+rg; defRegion[kk]=(defRegion[kk]||0)+1;
          const e0=defMiss.get(d.ph);
          if(!e0) defMiss.set(d.ph,{n:1,txt:d.txt,md:d.md,imm:pr.pred,obs:obsNow,pre,
            bytes:[...SS.P.subarray(d.ph,d.ph+d.len)].map(b=>b.toString(16).padStart(2,"0")).join(" ")});
          else e0.n++; }
        const pD=lastDef[d.reg];
        lastDef[d.reg]={ph:d.ph,txt:d.txt,own:d.routine,reg:d.reg,seq:defSeq,pred:pr.pred,
          psrc:pr.psrc,weak:pr.weak,obs:obsNow,f:frame,lap,
          pp:pD?pD.ph:null,ppTxt:pD?pD.txt:null,ppOwn:pD?pD.routine:null};   // 链上更早那次装载(ALU 的输入来源)
        if(entryPh!==null&&defSeq>entrySeq) nd++;
        break; }
      d=d.nx; } }
  prevPh=ph; preA=cpu.a; preX=cpu.x; preY=cpu.y; preSp=cpu.sp; preC=cpu.c;
  if(oePrev) oePrev(); };
/* 写手例程入口：记入口 A/Y 与入口时刻，作为"装载新鲜度"的分界 */
for(const r of SS.writerRoutines){ const prev=cpu.compiled[r.entry]; if(!prev) continue;
  cpu.compiled[r.entry]=(c)=>{ if(inWin(frame)){ entryPh=r.entry; entryA=c.a; entryY=c.y; entrySeq=defSeq; nd=0; } prev(c); }; }

/* ── ④ 选择子写入：$40..$4f，归属按写指令寻址模式 ───────────────────────────── */
const RMW=new Set(["INC","DEC"]);
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(inWin(frame)&&addr>=0x40&&addr<0x50){
    const x=cpu.x,y=cpu.y,ph=cpu.physOf(cpu.pc);
    const rs=SS.resolveWrite(ph,addr,cpu.a,x,y);
    const r=rs.length?rs[0]:null;
    const sp=cpu.sp&0xff;
    // 栈层级：JSR 先推高字节后推低字节 ⇒ 第 lv 层低在 sp+1+2lv、高在 sp+2+2lv。
    // 血泪教训（本批首跑）：写成 sp+1+k/sp+2+k 且 k 取 1/3，读回来的是**错半格**的
    // 相邻字节，拼出 $678c 这类根本不在代码窗口的假返回址。
    const rd=(lv)=>(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)];
    const callInfo=(lv)=>{ const r=rd(lv); if(!r) return null;
      // JSR 压栈的是"JSR 最后一字节的操作数地址"=JSR+2 ⇒ 指令起点在 r-2，r-1 落在操作数内。
      const inPh=cpu.physOf((r-1)&0xffff), jsrPh=cpu.physOf((r-2)&0xffff);
      const o=inPh>=0?(SS.routineAt(inPh)||{}).name:null;
      return {r,own:o||null,ph:inPh,jsr:jsrPh>=0&&SS.dec(jsrPh).mn==="jsr"?1:0}; };
    const L={t:"W",f:frame,lap,ph,addr,pre:m[addr],post:value,a:cpu.a,x,y,sp};
    if(r){ L.ip=r.ip; L.txt=r.txt; L.base=r.base; L.idx=r.idx; L.rmw=RMW.has(r.mn)?1:0;
      L.arr=(r.base===0x43)?"sel43":(r.base===0x45)?"sel45":(r.base===0x3c)?"scan3c":(r.base===0x6c)?"st6c":"zp"+r.base.toString(16);
      L.slot=(r.idx==="X")?((r.base+x)&0xff)-r.base:(r.idx==="Y")?((r.base+y)&0xff)-r.base:0;
      // 选择子数组归属看**落点地址**：扫描环带内只读槽 0..6 ⇒ 选择子字节＝$43..$49。
      L.selSlot=(addr>=0x43&&addr<=0x49)?addr-0x43:null;
      L.own=(SS.routineAt(r.ip)||{}).name||null;
      const own=SS.routineAt(r.ip); L.ownEntry=own?own.entry:null;
      // 上下文取**落点槽**（不是索引寄存器值）：STA $45,X 的 X=0/1 但落点是槽 2/3。
      { const ts=L.selSlot!==null?L.selSlot:L.slot;
        L.s6c=m[0x6c+ts]; L.sd=m[0x0316+ts]; L.s3c=m[0x003c+ts]; }
      // **两个索引空间的读数都记**（本批第二次自查）：上面取**落点槽**，下面取**写手指令的 X**。
      // 对 STA $43,X 两者恒等（base=$43 ⇒ 落点槽==X）；对 STA $45,X（bank12/13 那条第二扫描环家族）
      // 两者差 2。已证的只是「$45/$46＝环1 槽2/3 的选择子字节」（[A3] 影子字节链）——
      // 同一个 X 在 $6c/$0316/$003c 上指哪个槽**未证**：第二环入口 ph$121d3 是
      // LDX #$0 / LDA #$2 / STA $3B 后 INC $3B / INX / CMP #$4 循环（X=0..3，$3B=X+2），
      // 但其体 ph$12209 又用同一个 X 写 $6C,X。两套索引空间的映射属 P5b15，这里只留读数不下结论。
      { const tx=L.slot;
        L.x6c=m[0x6c+tx]; L.xd=m[0x0316+tx]; L.x3c=m[0x003c+tx]; }
      L.br=[]; for(let k=0;k<RN;k++){ const i=(rp-RN+k+RN*2)%RN; if(rPh[i]) L.br.push([rPh[i],rTk[i]]); }
      L.b7pre=(L.pre&0x80)?1:0; L.b7post=(L.post&0x80)?1:0;
      if(L.selSlot!==null){   // 选择子字节（含 STA $43,X 与 STA $45,X 两种写手形态）
        let f;
        /* **传输寄存器勘正（P5b20，P5b19 §2.6 登记）**：`STA $43,Y`（op $99）的**索引**寄存器是 Y，
         * 但写进内存的值来自**传输**寄存器 A。原式按 r.idx 问 feederOf「值从哪来」等于去问 Y 的来源
         * ⇒ advL3 那 12 条 `STA $43,Y` 全被问成 CALLER_A_BARE（假反例）。装载站层早就按存储指令本身
         * 定传输寄存器（P5b14 勘误过），这里与它统一：STA→A / STY→Y / STX→X。*/
        const treg=r.mn==="STY"?"Y":(r.mn==="STX"?"X":"A");
        if(L.rmw){ f={kind:"RMW_"+r.mn,expr:r.mn+" $43,X(读改写)"}; }
        else f=SS.feederOf(r.ip,treg);
        L.fk=f.kind; L.fe=f.expr||"";
        let pr=null;
        if(L.rmw){ L.fk="RMW"; L.ok=null; pr=null; }   // 配对结构在 [A2] 单独验（一次执行两条总线写）
        else if(f.kind==="CONST"&&f.armRule){
          // 用动态分支序列定臂：最后一次 taken 且目标=写站的分支 ⇒ 该臂的常数
          let last=null; for(const [b,t] of (L.br||[])) if(t&&b!==r.ip){ const d=SS.dec(b); if(d.target===r.ip) last=b; }
          const arm=SS.armLoad(r.ip,treg,last);
          L.arm=arm?("ph$"+arm.ph.toString(16)+"#$"+arm.imm.toString(16)):"(未定臂)";
          pr=arm?arm.imm:null;
          if(f.alts&&f.alts.length>1) L.alts=f.alts.map(v=>"#$"+v.toString(16)).join(",");
        }
        else if(f.kind==="CALLER_A_BARE"){ const er=entryReg.get(L.ownEntry); if(er) pr=er[0]; }
        else if(f.kind==="IND_Y"){ const zp=f.zp; const ptr=m[zp]|(m[(zp+1)&0xff]<<8); pr=readByte((ptr+y)&0xffff); }
        else if(f.kind==="IND_X"){ const zp=(f.zp+x)&0xff; const ptr=m[zp]|(m[(zp+1)&0xff]<<8); pr=readByte(ptr&0xffff); }
        else if(f.kind==="CONST") pr=f.val;
        else if(f.kind==="FROM_Y") pr=y; else if(f.kind==="FROM_X") pr=x;
        else if(f.kind==="TABLE_Y") pr=readByte((f.abs+y)&0xffff);
        else if(f.kind==="TABLE_X") pr=readByte((f.abs+x)&0xffff);
        else if(f.kind==="VAR") pr=(f.mode==="X")?m[(f.zp+x)&0xff]:(f.mode==="Y")?m[(f.zp+y)&0xff]:m[f.zp];
        else if(f.kind==="CALLER_A"){ const er=entryReg.get(L.ownEntry);
          if(er){ const a0=er[0];
            pr=f.self==="AND"?(a0&f.imm):f.self==="ORA"?(a0|f.imm):f.self==="EOR"?(a0^f.imm):null; } }
        else if(f.kind==="SELF_OP"){ const p0=L.pre;
          if(f.self==="ORA") pr=f.imm!==undefined?(p0|f.imm):null;
          else if(f.self==="AND") pr=f.imm!==undefined?(p0&f.imm):null;
          else if(f.self==="EOR") pr=f.imm!==undefined?(p0^f.imm):null;
          else if(f.self==="LSR") pr=p0>>1; else if(f.self==="ASL") pr=(p0<<1)&0xff;
          else if(f.self==="INC") pr=(p0+1)&0xff; else if(f.self==="DEC") pr=(p0-1)&0xff; }
        L.sdp=f.defPh!==undefined?f.defPh:null;              // 静态候选 feeder 的指令址
        /* 装载站口径：取本寄存器"最近一次执行过的赋值指令"，必须晚于写手例程入口 */
        /* 传输寄存器由**存储指令本身**定：STA→A / STY→Y / STX→X。
         * （本批首跑按 r.idx 判，把 STY $43,X 当成 A —— 索引寄存器是 X，传输寄存器是 Y，
         *  结果 ph$184af 的 11 例全部拿 A 链去比 Y 写入，凭空 3 条反例。）*/
        { const reg=r.mn==="STY"?"Y":(r.mn==="STX"?"X":"A");
          const D=lastDef[reg]; const fresh=D&&D.seq>entrySeq;
          L.dreg=reg; L.nd=nd; L.dseq=D?D.seq:-1; L.efresh=fresh?1:0;
          if(fresh){ L.dph=D.ph; L.dt=D.txt; L.down=D.own; L.dp=D.pred; L.dpsrc=D.psrc; L.dweak=D.weak; L.dobs=D.obs;
            L.dok=(D.pred===null)?null:(D.pred===D.obs?1:0); L.dpok=(D.pred===null)?null:(D.pred===value?1:0);
            L.dpp=D.pp===null||D.pp===undefined?null:D.pp; L.dppTxt=D.ppTxt; L.dppOwn=D.ppOwn; }
          else { L.dph=null; L.dp=(reg==="Y"?entryY:entryA); L.dpsrc="entry(入口→写入间无赋值指令)"; L.dweak=1;
            L.dpok=(L.dp===null||L.dp===undefined)?null:(L.dp===value?1:0);
            L.nd=0; } }
        L.pred=pr; L.ok=(pr===null)?null:(pr===value?1:0);
        if(L.ok===0) negs.push({f:frame,lap,ip:r.ip,txt:r.txt,kind:f.kind,expr:L.fe,pred:pr,post:value,pre:L.pre});
      }
    } else { L.arr="UNRESOLVED"; L.bytes=[...SS.P.subarray(ph-3,ph+1)].map(b=>b.toString(16).padStart(2,"0")).join(" "); }
    L.c0=callInfo(0); L.c1=callInfo(1); L.c2=callInfo(2);
    logs.push(L); bump(L.arr+(r?(e=>e)(L.rmw?"_rmw":(L.b7pre&&!L.b7post?"_clr":(!L.b7pre&&L.b7post?"_set":"_oth"))):"_?"));
  }
  return ow(addr,value); };
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)) logs.push({t:"frame",f,lap,h0:m[0x0043],h1:m[0x0044],h2:m[0x0045],h3:m[0x0046]}); }
const out=arg("--json","/tmp/sl.jsonl"); fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
fs.writeFileSync(out+".neg.json",JSON.stringify(negs,null,1));
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const defTot=[0,1,2,3].map((k)=>defHit.A[k]+defHit.Y[k]+defHit.X[k]);
console.log("装载站观察：静态候选站="+DI.n+" 执行="+defTot[0]+" 自检预测=实际="+defTot[1]
  +" 预测≠实际="+defTot[2]+" 预测不可算="+defTot[3]
  +" 分寄存器(A/Y/X 各[执行,ok,bad,nul])="+JSON.stringify(defHit)
  +"\n  自检反例按操作数落点归类="+JSON.stringify(defRegion)
  +"\n  自检反例站点数="+defMiss.size+"，前 6 站(只说明预测器建模缺口，不影响归属统计)="+
    [...defMiss.entries()].sort((a,b)=>b[1].n-a[1].n).slice(0,6).map(([k,v])=>"ph$"+k.toString(16)+"×"+v.n
      +" "+v.bytes+" "+v.txt+" pred="+v.imm+" obs="+v.obs).join("\n    "));
console.log("分支 taken 分布（P5b20 修复后新增自检）="+JSON.stringify(brStats)
  +" 未归类(既不等于 target 也不等于 ph+len)="+brUnres);
console.log("帧窗 "+S0+".."+(S1-1)+" 事件="+logs.length+" lap="+lap+" 分支钩子="+brHooked+"/缺编译函数"+brMiss
  +"\n  事件计数="+JSON.stringify(cs)+"\n  值来源预测反例="+negs.length+"\n  写入分类="+JSON.stringify(Object.fromEntries(Object.entries(cnt).filter(([k])=>k.startsWith("sel")||k.startsWith("zp")||k.startsWith("scan")||k.startsWith("st6")||k.startsWith("UN")))));
