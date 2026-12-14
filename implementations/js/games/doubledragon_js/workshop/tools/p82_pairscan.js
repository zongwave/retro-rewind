"use strict";
/* P5b82 配对扫描环 `object_scan_driver`（log $0ad20）的游标生命周期与"实际访问了哪些槽对"
 * （纯取证，零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，
 *  implementations/rust/** 零改动，golden／idiom／契约／已发表判据工具一字未动，sabotage 区零改动零 stage）。
 *
 * 本批只答一条问题：**这个双层环每趟实际访问哪些 ($19,$1a) 槽对、每个槽对在哪个判定上被决定，
 * 以及它是被谁发起的。**（P5b79/P5b80/P5b81 停在 `$b14b` 内部：高槽支路四带 0 样本，
 *  P5b81 的定点干预只证明翻位绕开了最外层那一次 cpx，之后仍到不了匹配腿。本批不往环内再钻，
 *  改问"环本身走到过哪里"——$1a>=4 的槽对到底是**没被访问过**，还是**被访问过但在更早的判定上被决定**。）
 *
 * 三条链：
 *  链1 静态（不跑机器）
 *   S1 名册＝上游例程＋双层环代码段内全部指令逐条声明（助记符／形态／操作数／分支目标），
 *      逐字节自检，不符启动即抛；另有"代码段内零漏站"与"名册不越段"两条自检。
 *   S2 发起面（P5b80 常令口径＝解码操作数／物理址目标，禁字符串包含与逻辑名相等）：
 *      谁跳 $ad00／谁跳 $ad20／谁跳 ph$08003／谁跳 ph$1fc74，外加图外字节命中的未判定计数。
 *   S3 `$19`／`$1a` 的复用面（全 PRG 已证 spans 内基址=$19/$1a 的读写站按例程分组＋图外未判定）。
 *  链2 带内观察（四带，带号与窗口一律沿用 P5b79 ⇒ 读数可与已发表值直接对拍）
 *   far wrap 到达 → $0ad00 入口（含栈上返回址）→ $0034 bit3 门 → $0ad20 环入口 → 每外圈 $0ad24
 *   → 每槽对 $0ad3d（现场 $19/$1a/$0034/表两项）→ 13 条分支站逐条走向 → 游标四次写入的 pre/post。
 *  链3 结构模型（**只吃静态结构＋环现场，不吃任何未证语义**）
 *   每趟恰好 4 个外圈、$19 依次 0..3；每圈 $1a 起点＝$19+1、只 +1 递增、上界 7；
 *   内圈前三条腿（D40 看 $0034 bit6／D46 看 $1a==1／D52 看 表[$19]==表[$1a]）整条可复算；
 *   ★D40 跳的是"跳过 D46 那一条判"，不是结束该槽对；D52 之后进入**未建模区**
 *   （$b394/$b35a/$b3d8/$b14b/$b210 的返回值本批不预测），只登记"谁决定了对齐推进"。
 *
 * ★口径八条
 *  ① 站点键一律物理址 ph；发起点判定用解码后的 abs 目标或栈上返回址（P5b80 教训）。
 *  ② 执行计数用 cpu.compiled[ph] 包裹；解释器计数器不作判据（P5b12）。
 *  ③ 分支走向一律读状态标志判，不看 pc（NMI 抢占会改 pc 不改标志；分支指令不改标志）。
 *  ④ 取零页值一律直读 mem；取 ROM 表值用 safeRead（镜像 memory.js 的 codeConst 通道），不发真总线读。
 *  ⑤ 执行 0 次＝本带没走到，是归属结论不是失败；样本 0 的判据降 OBS 不占退出码。
 *  ⑥ ★未建模区不预测＝"哪个判定让 $1a>=4 的槽对没走到 $0ad6b"只登记观测分布，不写成因果结论。
 *  ⑦ 表 $ad93 在 driver spans 内＝内联数据：名册的"零漏站"只覆盖显式声明的两个代码段，
 *     数据段用"两条读指令＋8 字节静态值≡运行期读值"入库，不许把数据当指令解码。
 *  ⑧ 括号的帧归属＝$0ad00 入口所在帧（cf）；括号内事件的 f 是各自真实帧（延续 v3 的 RTS 帧归属教训）。
 *
 * 用法: node tools/p82_pairscan.js --band 0..3 [--frames N] [--json F] [--jsonl F] [--dump-pin F]
 *  变异开关（只给电池用；每条都必须让某条判据红，否则该开关没牙）：
 *   --mv-badlist          名册挪一字节 ⇒ 链1 字节自检启动即抛
 *   --mv-dropbr <ph>      指定分支站对模型与事件流同时失明（走向恒等／入边求和应红）
 *   --mv-dropwrap         far wrap 到达不上报（发起面计数应红）
 *   --mv-inverttaken      走向按标志取反登记（结构形状／入边求和应红）
 *   --mv-tabshift <n>     模型把表 $ad93 整体循环移位 n（D52 逐对预测应红）
 *   --mv-joffset <n>      模型把每圈 $1a 起点改成 $19+1+n（首对预测应红）
 *   --mv-ignoreroom <n>   模型认为每趟只跑 n 个外圈（外圈数恒等应红）
 *   --mv-nocursor <reg>   游标写钩不上报（游标计数恒等应红）
 *   --mv-nobus            关总线观察者（$19/$1a 写手归属判据必须显式判红）
 *   --mv-xcheck <n>       把 P5b79 已发表入口数改成 n（跨批对拍应红）
 *   --mv-label            只改输出措辞，不改任何计数（构造性空变异＝VACUOUS 证人）*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const MV=(n)=>argv.includes(n);
const mvOn=(n)=>MV(n)&&NUM(arg(n,"0"))>0;
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N0,S0]=BANDS[bi];
const FULL=!MV("--frames");
const TOTAL=FULL?N0:(S0+NUM(arg("--frames","200")));  // 冒烟档＝机器喂到 S0+N，窗口＝[S0,S0+N)；S0=0 时即喂 N 帧
const WINDOW=FULL?(S0===0?"published":"published-from"):"wide";
const inWin=(f)=>f>=S0&&f<TOTAL;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const H4=(n)=>"$"+Number(n).toString(16).padStart(4,"0");
const SS=require("./selector_static.js"); const P=SS.P;
const decAt=(ph)=>{ try{ return SS.dec(ph); }catch(e){ return null; } };
const brTargetPhys=(ph)=>{ const r=P[ph+1]; return ph+2+(r<128?r:r-256); };
const ZP19=0x19, ZP1A=0x1a;
const TAB=0x0ad93, TABN=8;                       // 内联类别表（driver spans 内）
const UPSTREAM=0x0ad00, UP_RTS=0x0ad09, DRV_ENTRY=0x0ad20, ROUND=0x0ad24, PAIR=0x0ad3d;
const INC1A=0x0ad82, INC19=0x0ad8a, DRV_RTS=0x0ad92, LDA84=0x0ad84;
const KCALL=0x0ad6b;                             // jsr $b14b ＝ P5b79 的分母
const GLO=0x0b14b, GLO_RET=0x0ad6d;              // P5b79 的读数点＝内核入口首指令前；jsr $b14b($0ad6b) 压指令末字节 $0ad6d
const WRAP_ENTRY=0x1fc74, RET_WANT=0xfc7f;       // 栈上返回址＝16 位逻辑值：jsr $8003 在 ph$1fc7d＝log $fc7d，压指令末字节 $fc7f；bank 归属另由 WRAP 到达钩独立佐证
const XENTRY=[532,604,1304,2527];                // P5b79 入库：入口=调用点=收口 四带
const XCOMBOS="0,2|0,3|1,2|1,3";                 // P5b79 入库 §8：四带并集（非单带集合＝P5b79 原文措辞"四带…组合直方只有"）；单带只判子集，并集归 runs.sh 聚合
const wantKern=MV("--mv-xcheck")?NUM(arg("--mv-xcheck","0")):XENTRY[bi];
/* ── 链1 名册 ─────────────────────────────────────────────────────────── */
const DECL=[
 {ph:0x0ad00,mn:"jsr",md:"a",op:0x0bf00,role:"jsr",seg:1,note:"环上游入口（唯一静态入边＝ph$08003 jmp）"},
 {ph:0x0ad03,mn:"lda",md:"z",op:0x34,role:"other",seg:1},
 {ph:0x0ad05,mn:"and",md:"i",op:0x08,role:"other",seg:1},
 {ph:0x0ad07,mn:"beq",md:"r",tgt:0x0ad0a,role:"br",id:"U07",seg:1,note:"$0034 bit3==0 ⇒ 放行；否则下一条就是 rts"},
 {ph:0x0ad09,mn:"rts",md:"m",role:"rts",seg:1,note:"★门挡住＝整趟不发生（本批唯一早退出口）"},
 {ph:0x0ad0a,mn:"ldx",md:"i",op:0x00,role:"other",seg:1,note:"以下 9 条＝X<4 计时器环（属上游例程，本批只计数不建模）"},
 {ph:0x0ad0c,mn:"lda",md:"A",op:0x03c8,role:"other",seg:1},
 {ph:0x0ad0f,mn:"beq",md:"r",tgt:0x0ad1b,role:"br",id:"U0F",seg:1},
 {ph:0x0ad11,mn:"dec",md:"A",op:0x03c8,role:"other",seg:1},
 {ph:0x0ad14,mn:"bne",md:"r",tgt:0x0ad1b,role:"br",id:"U14",seg:1},
 {ph:0x0ad16,mn:"lda",md:"i",op:0x00,role:"other",seg:1},
 {ph:0x0ad18,mn:"sta",md:"A",op:0x03e7,role:"other",seg:1},
 {ph:0x0ad1b,mn:"inx",md:"m",role:"other",seg:1},
 {ph:0x0ad1c,mn:"cpx",md:"i",op:0x04,role:"other",seg:1},
 {ph:0x0ad1e,mn:"bcc",md:"r",tgt:0x0ad0c,role:"br",id:"U1E",seg:1,note:"不跳 ⇒ 落穿 $0ad20＝环入口（$0ad20 唯一静态入边）"},
 {ph:0x0ad20,mn:"lda",md:"i",op:0x00,role:"head",seg:2,note:"★环入口＝$19 归零"},
 {ph:0x0ad22,mn:"sta",md:"z",op:ZP19,role:"cur",reg:"19",seg:2},
 {ph:0x0ad24,mn:"ldx",md:"z",op:ZP19,role:"head",seg:2,note:"★外圈环头"},
 {ph:0x0ad26,mn:"stx",md:"z",op:0x1b,role:"other",seg:2},
 {ph:0x0ad28,mn:"inx",md:"m",role:"other",seg:2},
 {ph:0x0ad29,mn:"stx",md:"z",op:ZP1A,role:"cur",reg:"1a",seg:2,note:"★$1a := $19+1（内圈起点）"},
 {ph:0x0ad2b,mn:"jsr",md:"a",op:0x0b394,role:"jsr",seg:2,note:"谓词（$1b==$19）＝未建模"},
 {ph:0x0ad2e,mn:"bcs",md:"r",tgt:INC19,role:"br",id:"D2E",seg:2,note:"不过 ⇒ 作废整个外圈"},
 {ph:0x0ad30,mn:"lda",md:"i",op:0x00,role:"other",seg:2},
 {ph:0x0ad32,mn:"sta",md:"z",op:0x1c,role:"other",seg:2},
 {ph:0x0ad34,mn:"lda",md:"z",op:ZP19,role:"other",seg:2},
 {ph:0x0ad36,mn:"sta",md:"z",op:0x1b,role:"other",seg:2},
 {ph:0x0ad38,mn:"jsr",md:"a",op:0x0b3d8,role:"jsr",seg:2,note:"距离/差阈谓词（$1b==$19）＝未建模"},
 {ph:0x0ad3b,mn:"bcs",md:"r",tgt:INC19,role:"br",id:"D3B",seg:2,note:"不过 ⇒ 作废整个外圈"},
 {ph:0x0ad3d,mn:"bit",md:"a",op:0x0034,role:"head",seg:2,note:"★内圈环头＝一次槽对访问；bit7→N／bit6→V"},
 {ph:0x0ad40,mn:"bvs",md:"r",tgt:0x0ad48,role:"br",id:"D40",seg:2,model:"v34bit6",note:"$0034 bit6=1 ⇒ ★只跳过 D46 那一条判，不结束该槽对"},
 {ph:0x0ad42,mn:"lda",md:"z",op:ZP1A,role:"other",seg:2},
 {ph:0x0ad44,mn:"cmp",md:"i",op:0x01,role:"other",seg:2},
 {ph:0x0ad46,mn:"beq",md:"r",tgt:INC1A,role:"br",id:"D46",seg:2,model:"j1",note:"$1a==1 ⇒ 换下一 j"},
 {ph:0x0ad48,mn:"ldy",md:"z",op:ZP19,role:"other",seg:2},
 {ph:0x0ad4a,mn:"ldx",md:"z",op:ZP1A,role:"other",seg:2},
 {ph:0x0ad4c,mn:"lda",md:"B",op:TAB,role:"tab",seg:2,note:"读表[$19]"},
 {ph:0x0ad4f,mn:"cmp",md:"A",op:TAB,role:"tab",seg:2,note:"cmp 表[$1a]"},
 {ph:0x0ad52,mn:"beq",md:"r",tgt:INC1A,role:"br",id:"D52",seg:2,model:"tabeq",note:"同类 ⇒ 换下一 j（★本批唯一可比表的类别判）"},
 {ph:0x0ad54,mn:"lda",md:"z",op:ZP1A,role:"other",seg:2},
 {ph:0x0ad56,mn:"sta",md:"z",op:0x1b,role:"other",seg:2},
 {ph:0x0ad58,mn:"jsr",md:"a",op:0x0b394,role:"jsr",seg:2,note:"未建模区开始（谓词 $1b==$1a）"},
 {ph:0x0ad5b,mn:"bcs",md:"r",tgt:INC1A,role:"br",id:"D5B",seg:2,note:"未建模"},
 {ph:0x0ad5d,mn:"jsr",md:"a",op:0x0b35a,role:"jsr",seg:2,note:"未建模"},
 {ph:0x0ad60,mn:"bcs",md:"r",tgt:INC1A,role:"br",id:"D60",seg:2,note:"未建模"},
 {ph:0x0ad62,mn:"lda",md:"i",op:0x06,role:"other",seg:2},
 {ph:0x0ad64,mn:"sta",md:"z",op:0x1c,role:"other",seg:2},
 {ph:0x0ad66,mn:"jsr",md:"a",op:0x0b3d8,role:"jsr",seg:2,note:"未建模（$1b==$1a）"},
 {ph:0x0ad69,mn:"bcs",md:"r",tgt:INC1A,role:"br",id:"D69",seg:2,note:"未建模"},
 {ph:0x0ad6b,mn:"jsr",md:"a",op:0x0b14b,role:"jsr",seg:2,note:"★命中目标门调用点＝P5b79 的分母"},
 {ph:0x0ad6e,mn:"bcs",md:"r",tgt:INC1A,role:"br",id:"D6E",seg:2,note:"消费侧（P5b79 已证 C=1⇒换 j）"},
 {ph:0x0ad70,mn:"jsr",md:"a",op:0x0ad9b,role:"jsr",seg:2,note:"C=0 链（slot_presence_mask_apply）"},
 {ph:0x0ad73,mn:"jsr",md:"a",op:0x0b210,role:"jsr",seg:2,note:"未建模"},
 {ph:0x0ad76,mn:"bcs",md:"r",tgt:INC1A,role:"br",id:"D76",seg:2,note:"未建模"},
 {ph:0x0ad78,mn:"jsr",md:"a",op:0x0adc6,role:"jsr",seg:2,note:"dual_slot_emit_stage"},
 {ph:0x0ad7b,mn:"ldy",md:"z",op:ZP19,role:"other",seg:2},
 {ph:0x0ad7d,mn:"lda",md:"B",op:0x0043,role:"other",seg:2},
 {ph:0x0ad80,mn:"bpl",md:"r",tgt:INC19,role:"br",id:"D80",seg:2,note:"$43,$19 bit7=0 ⇒ 出内圈（内圈唯一作废整个外圈的腿）"},
 {ph:0x0ad82,mn:"inc",md:"z",op:ZP1A,role:"cur",reg:"1a",seg:2,note:"游标推进＝换下一 j（8 条静态入边）"},
 {ph:0x0ad84,mn:"lda",md:"z",op:ZP1A,role:"other",seg:2},
 {ph:0x0ad86,mn:"cmp",md:"i",op:0x08,role:"other",seg:2},
 {ph:0x0ad88,mn:"bcc",md:"r",tgt:PAIR,role:"br",id:"D88",seg:2,note:"每个槽对之后必执行：跳 ⇒ 下一槽对；不跳 ⇒ 内圈自然结束（j 已到 8）"},
 {ph:0x0ad8a,mn:"inc",md:"z",op:ZP19,role:"cur",reg:"19",seg:2,note:"外圈推进（4 条静态入边）"},
 {ph:0x0ad8c,mn:"lda",md:"z",op:ZP19,role:"other",seg:2},
 {ph:0x0ad8e,mn:"cmp",md:"i",op:0x04,role:"other",seg:2},
 {ph:0x0ad90,mn:"bcc",md:"r",tgt:ROUND,role:"br",id:"D90",seg:2,note:"$19<4 ⇒ 下一外圈；不跳 ⇒ 落穿 rts"},
 {ph:0x0ad92,mn:"rts",md:"m",role:"rts",seg:2,note:"环的正常出口（与上游早退 rts 共同构成每趟恰好一次返回）"}];
const SEGS={1:[UPSTREAM,0x0ad20],2:[DRV_ENTRY,TAB]};
const MODELFIRST=["D40","D46","D52"];                       // 可复算区
const PAIRSEQ=["D40","D46","D52","D5B","D60","D69","D6E","D76","D80","D88"];
const DECIDERS=["D46","D52","D5B","D60","D69","D6E","D76"];  // taken ⇒ 换下一 j
const RNDLEGS=["D2E","D3B","D90"];
/* ── 链1 自检 ─────────────────────────────────────────────────────────── */
const BADSHIFT=MV("--mv-badlist")?1:0;
for(const q of DECL){ const d=decAt(q.ph+BADSHIFT); const why=[];
  if(!d||!(d.len>0)) why.push("解不出指令");
  else{ if(d.mn!==q.mn) why.push("助记符 "+d.mn+"≠"+q.mn);
    if(d.md!==q.md) why.push("形态 "+d.md+"≠"+q.md);
    if(q.op!==undefined){ const got=(q.md==="i")?d.imm:((q.md==="z"||q.md==="X"||q.md==="Y")?d.zp:d.abs);
      if(got!==q.op) why.push("操作数 "+H4(got)+"≠"+H4(q.op)); }
    if(q.tgt!==undefined){ const t=brTargetPhys(q.ph+BADSHIFT); if(t!==q.tgt) why.push("分支目标 "+H4(t)+"≠"+H4(q.tgt)); } }
  if(why.length) throw new Error("字节自检失败 "+H5(q.ph+BADSHIFT)+" 声明 "+q.mn+" "+q.md+"  "+why.join("／")); }
const DECLSET=new Set(DECL.map(q=>q.ph));
const BRSET=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const segMiss=[], segExtra=[];
for(const s of Object.keys(SEGS).map(Number)){ const [lo,hi]=SEGS[s]; let p=lo; const seen=[];
  while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ segMiss.push(H5(p)+" 解不出"); p++; continue; }
    seen.push(p);
    if(!DECLSET.has(p)) segMiss.push(H5(p)+" "+d.text+(BRSET.has(d.mn)?"（分支漏站）":"（漏站）"));
    p+=d.len; }
  for(const q of DECL) if(q.seg===s&&!seen.includes(q.ph)) segExtra.push(H5(q.ph)); }
if(segMiss.length) throw new Error("代码段漏站 "+segMiss.length+" 条："+segMiss.slice(0,8).join(" , "));
if(segExtra.length) throw new Error("名册有站不在声明代码段内："+segExtra.join(" "));
const TABVALS=Array.from(P.slice(TAB,TAB+TABN));
const BRQ=DECL.filter(q=>q.role==="br");
const ID_OF=new Map(BRQ.map((q)=>[q.ph,q.id]));
/* ── S2 发起面 ────────────────────────────────────────────────────────── */
const logTargetsTo=(targetLog)=>{ const list=[];
  for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let p=lo;
    while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; } let t=null;
      if((d.mn==="jmp"||d.mn==="jsr")&&d.md==="a") t=d.abs;
      else if(d.md==="r"&&BRSET.has(d.mn)&&brTargetPhys(p)===targetLog) t=targetLog;
      if(t===targetLog) list.push({from:p,mn:d.mn,own:r.name,bank:p>>14});
      p+=d.len; } }
  return list; };
const isInsnStart=new Uint8Array(P.length);
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; } isInsnStart[p]=1; p+=d.len; } }
const byteHits=(t)=>{ const out=[]; for(let i=0;i+2<P.length;i++)
  if(P[i]===0x20&&P[i+1]===(t&0xff)&&P[i+2]===(t>>8)&&!SS.routineAt(i)) out.push(i); return out; };
const IN_UP=logTargetsTo(UPSTREAM), IN_DRV=logTargetsTo(DRV_ENTRY), IN_ROUND=logTargetsTo(ROUND);
const IN_TRAMP=logTargetsTo(0x08003), IN_WRAP=logTargetsTo(WRAP_ENTRY);
const IN_82=logTargetsTo(INC1A), IN_8A=logTargetsTo(INC19);
const BYTE_UP=byteHits(UPSTREAM), BYTE_DRV=byteHits(DRV_ENTRY);
/* ── S3 $19/$1a 复用面 ───────────────────────────────────────────────── */
const MEMRO={lda:1,ldx:1,ldy:1,cmp:1,adc:1,sbc:1,and:1,ora:1,eor:1,bit:1,cpx:1,cpy:1};
const MEMWO={sta:1,stx:1,sty:1,inc:1,dec:1};
const baseOf=(d)=>{ if(d.md==="z"||d.md==="X"||d.md==="Y") return d.zp;
  if(d.md==="a"||d.md==="A"||d.md==="B") return d.abs; return null; };
const reuseOf=(zp)=>{ const inR=new Map(); let inCount=0,coincide=0,inInd=0; const out=[];
  for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; }
      if(baseOf(d)===zp&&(MEMRO[d.mn]||MEMWO[d.mn])){ if(isInsnStart[p]){ inCount++;
          inR.set(r.name,(inR.get(r.name)||0)+1); } else coincide++; }
      if((d.md==="J"||d.md==="K")&&(MEMRO[d.mn]||MEMWO[d.mn])) inInd++;
      p+=d.len; } }
  for(let i=0;i<P.length;i++){ if(SS.routineAt(i)) continue; const d=decAt(i);
    if(!d||!(d.len>0)||baseOf(d)!==zp) continue; if(!(MEMRO[d.mn]||MEMWO[d.mn])) continue; out.push(i); }
  return {inR,inCount,coincide,indirect:inInd,outside:out}; };
const REU19=reuseOf(ZP19), REU1A=reuseOf(ZP1A);
const CURSORS=DECL.filter(q=>q.role==="cur");
const CURMAP={}; for(const q of CURSORS) CURMAP[H5(q.ph)]=q;
// 总线观察者的 post-PC（＝写指令执行完的下一条起点）↔ 名册站；inc 系 RMW＝同一站两笔写（P5b47 口径）
const CURPOST={}; for(const q of CURSORS) CURPOST[H5(q.ph+decAt(q.ph).len)]=q;
/* ── 链3 结构模型 ──────────────────────────────────────────────────────
 * D40 taken ⇒ 只跳过 D46；D46 有效条件＝($1a==1) 且 D40 未跳；
 * D52 reached ⇒ 除非 D46 有效；D52 taken＝表[$19]==表[$1a]；
 * 进未建模区 ⇔ !D46eff && !D52taken。*/
const TABSHIFT=mvOn("--mv-tabshift")?NUM(arg("--mv-tabshift","1")):0;
const JOFF=mvOn("--mv-joffset")?NUM(arg("--mv-joffset","0")):0;
const NROUNDS=mvOn("--mv-ignoreroom")?NUM(arg("--mv-ignoreroom","4")):4;
const tabOf=(k)=>{ const sh=((TABSHIFT%TABN)+TABN)%TABN; return TABVALS[(((k-sh)%TABN)+TABN)%TABN]; };  // ★TABSHIFT 必须真的进模型（P5b44 vec30 教训：变异开关无牙＝电池假绿）
function predictLegs(st){ const o={};
  o.D40=((st.v34&0x40)!==0);
  o.D46=!o.D40&&(st.j===1);
  o.D52reached=!o.D46;
  o.D52=o.D52reached&&(tabOf(st.i)===tabOf(st.j));
  o.enter=!o.D46&&!o.D52;
  o.jStart=st.i+1+JOFF; return o; }
/* ── 机器 ─────────────────────────────────────────────────────────────── */
const doc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=doc.frames, pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom","index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus, cc=ours.bus.codeConst;
const mem=(a)=>m[a&0x7ff];
const n8=ours.mmc3.mm.prg8k.length;
const safeRead=(log)=>{ log&=0xffff; if(log<0x8000) return m[log];
  let v=m[log]; if(cc){ const c2=cc[(ours.mmc3.prg[(log-0x8000)>>13]%n8)*0x2000+(log&0x1FFF)]; if(c2>=0) v=c2; } return v; };
const events=[], EV=(o)=>{ if(events.length<1500000) events.push(o); };
let frame=0;
const hooksAt={}, installed=new Set(), missing=[];
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ const cur0=cpu.compiled[ph]; if(!cur0){ missing.push(H5(ph)); return; }
  if(installed.has(ph)) return; installed.add(ph); let cur=cur0;
  for(const f of (hooksAt[ph]||[])){ const o=cur; cur=(c)=>f(c,o); } cpu.compiled[ph]=cur; };
const exec={}, execWin={}, firstWin={};
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const touch=(ph)=>{ const k=H5(ph); bump(exec,k); if(inWin(frame)){ bump(execWin,k);
  if(firstWin[k]===undefined) firstWin[k]=frame; } };
const takenOf=(ph,status)=>{ const mn=decAt(ph).mn, Z=(status&2)!==0, N=(status&128)!==0, V=(status&64)!==0, C=(status&1)!==0;
  const t={"bpl":!N,"bmi":N,"bvc":!V,"bvs":V,"bcc":!C,"bcs":C,"bne":!Z,"beq":Z}[mn];
  if(t===undefined) throw new Error("非分支站点 "+H5(ph)+" "+mn); return t; };
const stack=[]; const top=()=>stack.length?stack[stack.length-1]:null;
let cSeq=0, rSeq=0, pSeq=0;
const calls=[], pairsAll=[], viol=[], kernAtCall=[];
const pushV=(id,msg,intr)=>{ if(viol.length<600) viol.push({id,msg,intr:intr?1:0}); };
const suspCnt={n:0,nest:0};
const own=(bk)=>inWin(bk.cf);
const brWin={}, curWin={};
const brAcc=(id,t)=>{ const w=(brWin[id]=brWin[id]||{t:0,n:0}); if(inWin(frame)){ if(t) w.t++; else w.n++; } return w; };
const wrapEv=[];
/* ① far wrap 到达＝发起点（与栈上返回址互为独立佐证）*/
hookAt(WRAP_ENTRY,(c,orig)=>{ orig(c); touch(WRAP_ENTRY);
  if(MV("--mv-dropwrap")) return;
  if(inWin(frame)){ wrapEv.push({t:"wrap",f:frame,ph:H5(WRAP_ENTRY)}); EV({t:"wrap",f:frame,ph:H5(WRAP_ENTRY)}); } });
/* ② 一趟的括号：$0ad00 入口 → 两条 rts 之一 */
function finishCall(bk){ const want=NROUNDS;
  if(bk.rounds!==want) pushV("P.rounds","c"+bk.c+" 外圈 "+bk.rounds+"≠"+want,bk.intr);
  const ws=[]; for(let i=0;i<want;i++) ws.push(i);
  if(bk.roundSeq.join(",")!==ws.join(",")) pushV("P.roundSeq","c"+bk.c+" $19 序列 ["+bk.roundSeq.join(",")+"]≠["+ws.join(",")+"]",bk.intr);
  if(bk.rts!==1) pushV("P.rts","c"+bk.c+" 返回 rts "+bk.rts+" 次≠1（出口 "+bk.rtsAt+"）",bk.intr);
  if(bk.entered&&bk.rtsAt==="no-rts") pushV("P.exit","c"+bk.c+" 进了环却没从已声明的 rts 返回",bk.intr);
  if(bk.cSt19!==1) pushV("P.sta19","c"+bk.c+" sta $19 "+bk.cSt19+"≠1",bk.intr);
  if(bk.cIx19!==bk.rounds) pushV("P.inc19","c"+bk.c+" inc $19 "+bk.cIx19+"≠外圈 "+bk.rounds,bk.intr);
  if(bk.cSx1a!==bk.rounds) pushV("P.stx1a","c"+bk.c+" stx $1a "+bk.cSx1a+"≠外圈 "+bk.rounds,bk.intr);
  if(bk.cIx1a!==bk.pairs-bk.d80t) pushV("P.inc1a","c"+bk.c+" inc $1a "+bk.cIx1a+"≠槽对 "+bk.pairs+"−D80作废 "+bk.d80t,bk.intr); }
function closeBk(bk,rtsAt){ if(!bk.open) return; bk.open=false; bk.rtsAt=bk.rtsAt||rtsAt; stack.pop();
  if(own(bk)){ finishCall(bk);
    EV({t:"callend",c:bk.c,f:frame,rounds:bk.rounds,pairs:bk.pairs,kern:bk.kern,rts:bk.rtsAt,intr:bk.intr}); }
  calls.push(bk); }
hookAt(UPSTREAM,(c,orig)=>{ const ret=((m[0x100+((c.sp+2)&0xff)]<<8)|m[0x100+((c.sp+1)&0xff)]);
  const bk={c:++cSeq,f:frame,cf:frame,ret,open:true,entered:false,rts:0,rtsAt:null,intr:0,
    rounds:0,roundSeq:[],pairs:0,kern:0,r:0,p:0,curRound:null,curPair:null,term:null,
    cSt19:0,cIx19:0,cSx1a:0,cIx1a:0,d80t:0};
  if(top()&&top().open) suspCnt.nest++;
  stack.push(bk); touch(UPSTREAM);
  if(own(bk)) EV({t:"call",c:bk.c,f:frame,ph:H5(UPSTREAM),ret,a:c.a,x:c.x,y:c.y,sp:c.sp});
  orig(c);
  if(bk.open&&(c.pendingNmi||c.pendingIrq||(c.blockStop&&c.blockStop()))){ bk.intr++; suspCnt.n++; } });
/* ③ 上游门与计时器环（只计数）*/
for(const q of DECL.filter((x)=>x.role==="br"&&x.seg===1)){ const ph=q.ph;
  hookAt(ph,(c,orig)=>{ orig(c); touch(ph); const t=takenOf(ph,c.status); brAcc(q.id,t);
    const bk=top(); if(bk&&own(bk)) EV({t:"br",c:bk.c,f:frame,id:q.id,taken:t?1:0,
      v34:(q.id==="U07")?mem(0x34):undefined}); }); }
hookAt(UP_RTS,(c,orig)=>{ orig(c); touch(UP_RTS); const bk=top();
  if(bk&&bk.open){ bk.rts++; bk.term="gate-rts"; closeBk(bk,"d09"); } });
/* ④ 环入口／外圈环头／内圈环头 */
hookAt(DRV_ENTRY,(c,orig)=>{ orig(c); touch(DRV_ENTRY); const bk=top();
  if(bk&&bk.open) bk.entered=true;
  if(bk&&own(bk)) EV({t:"dentry",c:bk.c,f:frame}); });
hookAt(ROUND,(c,orig)=>{ const i=mem(ZP19); orig(c); touch(ROUND); const bk=top();
  if(!bk||!bk.open) return;
  const rd={r:++rSeq,i,n:0,jFirst:null}; bk.r=rd.r; bk.rounds++; bk.roundSeq.push(i); bk.curRound=rd; bk.curPair=null;
  if(own(bk)) EV({t:"round",c:bk.c,r:rd.r,f:frame,i}); });
hookAt(PAIR,(c,orig)=>{ const i=mem(ZP19), j=mem(ZP1A), v34=mem(0x34);
  const tabI=safeRead(TAB+(i&(TABN-1))), tabJ=safeRead(TAB+(j&(TABN-1)));
  orig(c); touch(PAIR); const bk=top();
  if(!bk||!bk.open) return;
  bk.pairs++;
  const rd=bk.curRound;
  const pr={c:bk.c,r:rd?rd.r:0,p:++pSeq,f:frame,i,j,v34,tabI,tabJ,stI:TABVALS[i&(TABN-1)],stJ:TABVALS[j&(TABN-1)],
    first:rd?rd.n===0:false,own:own(bk),intr:bk.intr,seq:[],decided:null,d88:null,kern:0,mdl:null};
  if(rd){ rd.n++; if(rd.jFirst===null) rd.jFirst=(j===predictLegs({i,j,v34}).jStart); pr.round=rd; }
  bk.curPair=pr;
  if(pr.own) pairsAll.push(pr);
  if(pr.own) EV({t:"pair",c:pr.c,r:pr.r,p:pr.p,f:frame,i:pr.i,j:pr.j,v34:pr.v34,tabI:pr.tabI,tabJ:pr.tabJ,first:pr.first?1:0}); });
/* ⑤ 环体 13 条分支：走向＋归到当前槽对（D2E/D3B/D90 属外圈级）*/
const dropBr=new Set(mvOn("--mv-dropbr")?[H5(NUM(arg("--mv-dropbr","0")))]:[]);
// ★变异必须有靶（量具自纠：首版 --mv-dropbr 的靶址写成读表指令 ph$0ad4f，而分支站是 ph$0ad52
//   ⇒ 集合永不命中＝构造性空变异，两通道全绿却被当成"变异没被抓"）：靶不在段 2 分支站名册里启动即抛。
if(dropBr.size){ const known2=BRQ.filter((q)=>q.seg===2).map((q)=>H5(q.ph));
  for(const k of dropBr) if(!known2.includes(k))
    throw new Error("--mv-dropbr "+k+" 不是段 2 分支站＝变异没有靶（可选："+known2.join(" ")+")"); }
for(const q of BRQ){ if(q.seg!==2) continue; const k=H5(q.ph);
  hookAt(q.ph,(c,orig)=>{ orig(c); touch(q.ph);
    let t=takenOf(q.ph,c.status); if(MV("--mv-inverttaken")) t=!t;
    brAcc(q.id,t);
    if(dropBr.has(k)) return;                            // 变异：该站对模型与事件流同时失明
    const bk=top(); if(!bk||!bk.open) return;
    let pr=null;
    if(!RNDLEGS.includes(q.id)){ pr=bk.curPair;
      if(pr){ pr.seq.push(q.id+(t?1:0));
        if(DECIDERS.includes(q.id)&&t&&pr.decided===null) pr.decided=q.id;
        if(q.id==="D80"&&t&&pr.decided===null) pr.decided="D80";
        if(q.id==="D80"&&t) bk.d80t++;   // 作废外圈＝本轮最后一个槽对不经过 inc $1a
        if(q.id==="D88"){ pr.d88=t?1:0; if(pr.decided===null) pr.decided=t?"D88":"D88end"; }
        if(q.id==="D88"&&pr.decided!=="D80") bk.curPair=null;   // 该对已定，下一条 pair 才算新的
      } }
    if(own(bk)) EV({t:"br",c:bk.c,r:bk.r,p:pr?pr.p:null,f:frame,id:q.id,taken:t?1:0,
      z:(c.status&2)?1:0,n:(c.status&128)?1:0,v:(c.status&64)?1:0,cy:c.status&1}); }); }   // ★cy 不是 c：与括号号键冲突会让 c 被进位覆盖（JS 重复键静默取后者）*/
/* ⑥ 到达通道（未建模 jsr／游标后站点＝给证人复算入边求和用，与走向钩分开）*/
for(const ph of [0x0ad2b,0x0ad38,0x0ad58,0x0ad5d,0x0ad66,KCALL,0x0ad70,0x0ad73,0x0ad78,0x0ad7b,0x0ad7d,LDA84,INC1A,INC19]){
  hookAt(ph,(c,orig)=>{ orig(c); if(ph!==INC1A&&ph!==INC19) touch(ph);   // 游标站 touch 归⑦，双 touch＝计两遍
    const bk=top();
    if(!bk||!bk.open||!own(bk)) return;
    if(ph===KCALL){ bk.kern++; if(bk.curPair){ bk.curPair.kern=1; bk.curPair.kernI=mem(ZP19); bk.curPair.kernJ=mem(ZP1A); }
      kernAtCall.push(mem(ZP19)+","+mem(ZP1A)); }
    EV({t:"arr",c:bk.c,r:bk.r,p:bk.curPair?bk.curPair.p:null,f:frame,ph:H5(ph)}); }); }
const gloEv=[];
hookAt(GLO,(c,orig)=>{ const ret=((m[0x100+((c.sp+2)&0xff)]<<8)|m[0x100+((c.sp+1)&0xff)]);
  const snap={f:frame,ret,s19:mem(ZP19),s1a:mem(ZP1A)};
  if(inWin(frame)){ gloEv.push(snap); EV({t:"glo",f:frame,ret,a:c.a,x:c.x,y:c.y,sp:c.sp,s19:snap.s19,s1a:snap.s1a}); }
  orig(c); });
hookAt(DRV_RTS,(c,orig)=>{ orig(c); touch(DRV_RTS); const bk=top();
  if(bk&&bk.open){ bk.rts++; closeBk(bk,"d92"); } });
/* ⑦ 游标写 pre/post */
for(const q of CURSORS){ const k=H5(q.ph), zp=(q.reg==="19")?ZP19:ZP1A;
  hookAt(q.ph,(c,orig)=>{ const pre=mem(zp); orig(c); const post=mem(zp); touch(q.ph);
    if(MV("--mv-nocursor")&&arg("--mv-nocursor","")===q.reg) return;
    bump(curWin,k); const bk=top();
    if(bk&&bk.open) bk[(q.reg==="19")?(q.mn==="sta"?"cSt19":"cIx19"):(q.mn==="stx"?"cSx1a":"cIx1a")]++;
    if(bk&&bk.open&&own(bk)) EV({t:"cursor",c:bk.c,r:bk.r,f:frame,ph:k,reg:q.reg,pre,post}); }); }
/* ⑧ 总线观察者：$19/$1a 写手归属（与站点钩互不 import 的第二条通道）*/
const busW={"19":{n:0,inBk:0,outside:0,segIn:{},byPostIn:{},byPostOut:{}},"1a":{n:0,inBk:0,outside:0,segIn:{},byPostIn:{},byPostOut:{}}};
if(!MV("--mv-nobus")){ const ow=bus.write.bind(bus);
  bus.write=function(a,v){ const reg=(a===ZP19)?"19":(a===ZP1A?"1a":null);
    if(reg){ const ph=cpu.physOf(cpu.pc); const k=(ph>=0)?H5(ph):("pc$"+H4(cpu.pc)); const o=busW[reg];
      o.n++; const bk=top();
      const inSeg=(ph>=UPSTREAM&&ph<TAB);   // 驱动代码段内＝须归属名册；段外＝中断期复用面
      if(bk&&bk.open&&own(bk)){ o.inBk++; bump(o.byPostIn,k); if(inSeg) bump(o.segIn,k); } else { o.outside++; bump(o.byPostOut,k); } }
    return ow(a,v); }; }
for(const ph of Object.keys(hooksAt).map(Number)) install(ph);
if(missing.length) throw new Error("钩点没有编译档（站点不在生成表里＝先核对反汇编）："+missing.join(" "));
/* ── 主循环 ───────────────────────────────────────────────────────────── */
for(let f=0;f<TOTAL;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
const openEnd=stack.filter((b)=>b.open); for(const bk of openEnd){ bk.truncated=1; calls.push(bk); }
/* ── 判据 ─────────────────────────────────────────────────────────────── */
const FAIL=[], OBS=[];
const LBL=MV("--mv-label")?"〔措辞变异〕":"";
const ck=(id,ok,msg,empty)=>{ if(empty){ OBS.push(id+"（样本 0＝归属结论：本带没走到）"); return; }
  if(!ok) FAIL.push(id); console.log((ok?"PASS ":"FAIL ")+id+"  "+msg); };
const L=(s)=>console.log(s);
const histOf=(list,pfx)=>{ const h={}; for(const v of list){ const k=(pfx||"k")+String(v); h[k]=(h[k]||0)+1; } return h; };
const wp=pairsAll;                                   // 只收了 own 的括号
const winCalls=calls.filter(own);
L(`band=${bi} tape=${TAPE} window=${WINDOW} frames=${TOTAL} from=${S0}`+LBL);
/* C1 */
L("[S1] 链1 名册：逐条声明＋逐字节自检（不符＝启动即抛）");
L(`     声明 ${DECL.length} 条＝分支 ${BRQ.length}／游标写 ${CURSORS.length}／jsr ${DECL.filter((q)=>q.role==="jsr").length}／rts 2／环头 3；`
  +`代码段 ${Object.keys(SEGS).map((k)=>H5(SEGS[k][0])+"–"+H5(SEGS[k][1])).join(" ")} 漏站 0／名册越段 0`);
L(`     内联类别表 $ad93（在 driver spans 内）＝${TABVALS.join(" ")}；读它的两条指令 ph$0ad4c（表[$19]）／ph$0ad4f（cmp 表[$1a]）`);
ck("C1 名册逐字节自检＋代码段零漏站＋零越段",true,
  `声明 ${DECL.length} 条全部与解码一致；表 $ad93 按数据入库（不当指令解码）`);
/* C2 发起面 */
L("[S2] 发起面（P5b80 口径＝解码目标／物理址，不用逻辑名相等）");
L("     → $0ad00 静态入边："+(IN_UP.map((c)=>H5(c.from)+" "+c.mn+"@"+c.own).join("／")||"（无）"));
L("     → $0ad20 静态入边："+(IN_DRV.map((c)=>H5(c.from)+" "+c.mn+"@"+c.own).join("／")||"（无＝只有 ph$0ad1e 落穿）"));
L("     → ph$08003 静态入边："+IN_TRAMP.map((c)=>H5(c.from)+" "+c.mn+"@"+c.own).join("／"));
L("     → ph$1fc74 静态入边："+(IN_WRAP.map((c)=>H5(c.from)+"@"+c.own).join("／")||"（无＝只能由间接派发到达，属 P5b11/P5b12 射程）"));
L("     → $0ad24 静态入边："+IN_ROUND.map((c)=>H5(c.from)+" "+c.mn+"@"+c.own).join("／"));
L(`     图外未判定：jsr $ad00 字节命中 ${BYTE_UP.length} 处／jsr $ad20 ${BYTE_DRV.length} 处`);
ck("C2a 环入口 $0ad20 无静态目标（唯一来路＝上游落穿）⇒ 上游门挡住时整趟不发生",
  IN_DRV.length===0,`静态目标 ${IN_DRV.length} 条；上游早退 rts 站 ${H5(UP_RTS)}`);
ck("C2b $0ad00 静态入边唯一＝ph$08003 jmp（bank2 跳板 #2）",
  IN_UP.length===1&&IN_UP[0].from===0x08003&&IN_UP[0].mn==="jmp",
  `实得 ${IN_UP.length} 条：${IN_UP.map((c)=>H5(c.from)+" "+c.mn).join("／")||"（无）"}`);
const badRet=calls.filter((c)=>c.ret!==RET_WANT);
ck("C2c 动态发起唯一：每趟栈上返回址≡$fc7f（far wrap 的 jsr $8003＝log $fc7d 压指令末字节；bank2 归属由 WRAP 到达钩佐证）",badRet.length===0,
  `${calls.length} 趟中返回址不符 ${badRet.length} 趟（期望 ${H4(RET_WANT)}；不符样例 ${badRet.slice(0,3).map((c)=>"0x"+c.ret.toString(16)).join(" ")}）`,calls.length===0);
/* C3 门→入口→外圈 */
const G=(id)=>brWin[id]||{t:0,n:0};
const gate=G("U07");
const nUp=execWin[H5(UPSTREAM)]||0, nRtsUp=execWin[H5(UP_RTS)]||0, nDrv=execWin[H5(DRV_ENTRY)]||0;
ck("C2d 发起面两通道同值：far wrap 到达数≡上游入口数（窗口同相；不等＝发起面计数坏，--mv-dropwrap 的牙）",
  wrapEv.length===nUp,`wrap ${wrapEv.length} vs 上游入口 ${nUp}`,nUp===0);
const nRound=execWin[H5(ROUND)]||0, nPair=execWin[H5(PAIR)]||0;
const n82=execWin[H5(INC1A)]||0, n8a=execWin[H5(INC19)]||0, n84=execWin[H5(LDA84)]||0;
ck("C3a 门恒等：上游入口 ≡ bit3 放行 ＋ 挡住，且挡住的恰好各执行一次早退 rts",
  nUp===gate.t+gate.n&&nRtsUp===gate.n,
  `上游入口 ${nUp}＝放行 ${gate.t}＋挡住 ${gate.n}；早退 rts ${nRtsUp}`,nUp===0);
ck("C3b 环入口 ≡ 门放行（$0ad20 没有别的来路）",nDrv===gate.t,`环入口 ${nDrv} vs 放行 ${gate.t}`,nDrv===0);
ck("C3c 外圈数 ≡ 4 × 环入口（每趟恰好 4 圈，$19 只取 0..3）",nRound===NROUNDS*nDrv,
  `外圈 ${nRound} vs ${NROUNDS}×${nDrv}=${NROUNDS*nDrv}（逐趟违例 ${viol.filter((v)=>v.id==="P.rounds").length}＋序列违例 ${viol.filter((v)=>v.id==="P.roundSeq").length}）`,nRound===0);
/* C4 到达/入边求和恒等 */
const wantPair=(nRound-G("D2E").t-G("D3B").t)+G("D88").t;
ck("C4a 内圈环头 ≡（外圈−两条作废外圈腿）＋下一对腿 taken",nPair===wantPair,
  `槽对 ${nPair} vs ${nRound}−${G("D2E").t}−${G("D3B").t}＋${G("D88").t}=${wantPair}`,nPair===0);
const want82=["D46","D52","D5B","D60","D69","D6E","D76"].reduce((a,id)=>a+G(id).t,0)+G("D80").n;
ck("C4b inc $1a ≡ 8 条静态入边之和（7 条 taken ＋ $0ad80 落穿）",n82===want82,
  `inc $1a ${n82} vs 预测 ${want82}（${["D46","D52","D5B","D60","D69","D6E","D76"].map((id)=>id+" "+G(id).t).join("／")}／D80 落穿 ${G("D80").n}）`,n82===0);
ck("C4c 落穿链 lda $1a($0ad84) ≡ inc $1a",n84===n82,`$0ad84 ${n84} vs inc $1a ${n82}`,n84===0);
const want8a=G("D2E").t+G("D3B").t+G("D80").t+(n84-G("D88").t);
ck("C4d inc $19 ≡ 三条作废外圈腿 ＋ 内圈自然结束落穿",n8a===want8a,
  `inc $19 ${n8a} vs 预测 ${want8a}（D2E ${G("D2E").t}／D3B ${G("D3B").t}／D80 ${G("D80").t}／D88 不跳 ${n84-G("D88").t}）`,n8a===0);
ck("C4e 两条通道同值：inc $19 ≡ 外圈环头（每圈恰好推进一次）",n8a===nRound,`inc $19 ${n8a} vs 外圈 ${nRound}`,n8a===0);
ck("C4f 每个槽对之后 D88 必执行一次（除被 D80 作废外圈的少数）",
  wp.filter((p)=>p.d88===null&&p.decided!=="D80").length===0,
  `${wp.length} 对里缺 D88 且未被 D80 作废的 ${wp.filter((p)=>p.d88===null&&p.decided!=="D80").length}；缺 D88 总数 ${wp.filter((p)=>p.d88===null).length}，其中 D80 作废 ${wp.filter((p)=>p.d88===null&&p.decided==="D80").length}`,wp.length===0);
/* C5 游标 */
const c19s=execWin[H5(0x0ad22)]||0, c1as=execWin[H5(0x0ad29)]||0;
const sumOwn=(k)=>winCalls.reduce((a,b)=>a+b[k],0);
ck("C5a 括号级写手恒等：sta $19 每趟恰 1 ＋ inc $19 每外圈恰 1（窗口通道只作对照读数＝边界截断不制造假红）",
  winCalls.every((b)=>b.cSt19===1&&b.cIx19===b.rounds),
  `括号内 sta $19 ${sumOwn("cSt19")} vs 趟 ${winCalls.length}／inc $19 ${sumOwn("cIx19")} vs 外圈 ${sumOwn("rounds")}`
  +`；窗口通道 sta ${c19s}／inc $19 ${n8a} vs 环入口 ${nDrv}／外圈 ${nRound}（截断括号 ${openEnd.length}）`,winCalls.length===0);
ck("C5b 括号级写手恒等：stx $1a 每外圈恰 1 ＋ inc $1a ≡ 槽对−D80作废（D80 taken 直接出内圈，最后一个槽对不经过 inc $1a）",
  winCalls.every((b)=>b.cSx1a===b.rounds&&b.cIx1a===b.pairs-b.d80t),
  `括号内 stx $1a ${sumOwn("cSx1a")} vs 外圈 ${sumOwn("rounds")}／inc $1a ${sumOwn("cIx1a")} vs 槽对 ${sumOwn("pairs")}−D80作废 ${sumOwn("d80t")}`
  +`；窗口通道 stx ${c1as}／inc $1a ${n82} vs 槽对 ${nPair}`,winCalls.length===0);
ck("C5c 总线口径：括号内且 PC 在驱动段内的 $19/$1a 写全部归属名册四站（段外＝中断期复用面，只登记）",
  (!MV("--mv-nobus"))&&Object.keys(busW["19"].segIn).every((k)=>CURPOST[k])&&Object.keys(busW["1a"].segIn).every((k)=>CURPOST[k]),
  `总线写 $19 共 ${busW["19"].n}（括号内 ${busW["19"].inBk}／段内 ${Object.values(busW["19"].segIn).reduce((a,b)=>a+b,0)}／外 ${busW["19"].outside}）`
  +`／$1a 共 ${busW["1a"].n}（括号内 ${busW["1a"].inBk}／段内 ${Object.values(busW["1a"].segIn).reduce((a,b)=>a+b,0)}／外 ${busW["1a"].outside}）`
  +`；段内 post-PC ${JSON.stringify(busW["19"].segIn)}＋${JSON.stringify(busW["1a"].segIn)}`
  +`；括号内段外复用面 ${Object.keys(busW["19"].byPostIn).filter((k)=>!busW["19"].segIn[k]).length}＋${Object.keys(busW["1a"].byPostIn).filter((k)=>!busW["1a"].segIn[k]).length} 站（VBlank 期共用零页＝复用面直证，不判红）`
  +(MV("--mv-nobus")?"〔摘：总线观察者关闭＝判据必须红〕":""),nPair===0);
L("     ★$19 复用面：已证 spans 内 "+REU19.inCount+" 站／"+REU19.inR.size+" 条例程；top8＝"+[...REU19.inR.entries()].sort((a,b)=>b[1]-a[1]).slice(0,8).map(([k,v])=>k+":"+v).join(" "));
L("     ★$1a 复用面：已证 spans 内 "+REU1A.inCount+" 站／"+REU1A.inR.size+" 条例程；top8＝"+[...REU1A.inR.entries()].sort((a,b)=>b[1]-a[1]).slice(0,8).map(([k,v])=>k+":"+v).join(" "));
L("     图外未判定：$19 "+REU19.outside.length+" 站／$1a "+REU1A.outside.length+" 站；间接形态盲区 "+REU19.indirect+"/"+REU1A.indirect+"（＝非指令起点巧合 "+REU19.coincide+"/"+REU1A.coincide+"）");
/* C6 网格与首对 */
const badGrid=wp.filter((p)=>!(p.i>=0&&p.i<NROUNDS&&p.j>p.i&&p.j<=7));
ck("C6a 每个槽对都落在 22 格网格里（0<=i<4 ∧ i<j<=7）",badGrid.length===0,
  `${wp.length} 对里越界 ${badGrid.length}（样例 ${badGrid.slice(0,3).map((p)=>p.i+","+p.j).join(" ")}）`,wp.length===0);
const firstBad=wp.filter((p)=>p.first&&p.j!==predictLegs({i:p.i,j:p.j,v34:p.v34}).jStart);
ck("C6b 每圈首对 j ≡ i+1（$1a := $19+1 的动态证人）",firstBad.length===0,
  `首对 ${wp.filter((p)=>p.first).length} 个，j≠i+1 的 ${firstBad.length}（样例 ${firstBad.slice(0,3).map((p)=>"i"+p.i+" j"+p.j).join(" ")}）`,wp.length===0);
/* C7 逐圈 j 严格 +1 */
const byRound=new Map(); for(const p of wp){ const k="c"+p.c+"r"+p.r; if(!byRound.has(k)) byRound.set(k,[]); byRound.get(k).push(p); }
let seqBad=0; const seqBadEx=[];
for(const [k,list] of byRound){ for(let i2=1;i2<list.length;i2++) if(list[i2].j!==list[i2-1].j+1){ seqBad++;
  if(seqBadEx.length<3) seqBadEx.push(k+" j "+list[i2-1].j+"→"+list[i2].j); } }
ck("C7 逐圈 j 序列严格 +1（逐笔，不是只比总数）",seqBad===0,
  `${byRound.size} 圈里非 +1 步进 ${seqBad}（${seqBadEx.join(" ")||"无"}）`,byRound.size===0);
/* C8 前三条腿建模 */
const legBad=[], shapeBad=[];
for(const p of wp){ const mdl=predictLegs({i:p.i,j:p.j,v34:p.v34}); p.mdl=mdl;
  const got={}; for(const s of p.seq){ const id=s.slice(0,3); if(got[id]===undefined) got[id]=(s.slice(3)==="1"); }
  const bad=[];
  if(got.D40===undefined) bad.push("无 D40");
  for(const id of MODELFIRST) if(got[id]!==undefined&&got[id]!==mdl[id]) bad.push(id+" 观测 "+got[id]+"≠模型 "+mdl[id]);
  if(mdl.D40&&got.D46!==undefined) bad.push("D40 已跳却仍执行 D46");
  if(!mdl.D40&&got.D46===undefined) bad.push("D40 未跳却没执行 D46");
  if(mdl.D46&&got.D52!==undefined) bad.push("D46 已跳却仍执行 D52");
  if(mdl.D52reached&&got.D52===undefined) bad.push("模型判该走到 D52 却没执行");
  if(!mdl.D52reached&&got.D52!==undefined) bad.push("模型判不该走到 D52 却执行了");
  const entered=p.seq.some((s)=>["D5B","D60","D69","D6E","D76","D80"].includes(s.slice(0,3)));  // D88 是每对必过的尾部，不算进入未建模区
  p.entered=entered;
  if(mdl.enter!==entered) bad.push("未建模区进入与否不符（模型 "+mdl.enter+"／观测 "+entered+"）");
  if(bad.length&&legBad.length<8) legBad.push("c"+p.c+" p"+p.p+" i"+p.i+" j"+p.j+" seq["+p.seq.join(" ")+"] "+bad.join("／"));
  const order=p.seq.map((s)=>PAIRSEQ.indexOf(s.slice(0,3)));
  for(let i2=1;i2<order.length;i2++) if(order[i2]<=order[i2-1]){ if(shapeBad.length<8) shapeBad.push("c"+p.c+" p"+p.p+" seq["+p.seq.join(" ")+"]"); break; }
  if(p.seq.length&&p.seq[p.seq.length-1].slice(0,3)!=="D88"&&p.seq[p.seq.length-1].slice(0,3)!=="D80"
     &&!(DECIDERS.includes(p.seq[p.seq.length-1].slice(0,3))&&p.seq[p.seq.length-1].slice(3)==="1")){
    if(shapeBad.length<8) shapeBad.push("c"+p.c+" p"+p.p+" 尾腿 "+p.seq[p.seq.length-1]+" 不是决定腿"); } }
ck("C8 前三条腿逐对复算：D40 看 $0034 bit6／D46 看 $1a==1／D52 看 表[$19]==表[$1a]（★D40 只跳过 D46，不结束该对）",
  legBad.length===0,`${wp.length} 对里违例 ${legBad.length}（${legBad.slice(0,3).join("  ")||"无"}）`,wp.length===0);
ck("C8b 控制流形状：每对腿序必须是 D40→D46→D52→D5B→D60→D69→D6E→D76→(D80|D88) 的子序列且以决定腿收尾",
  shapeBad.length===0,`形状违例 ${shapeBad.length}（${shapeBad.slice(0,3).join("  ")||"无"}）`,wp.length===0);
/* C9 决定腿唯一 */
const noDec=wp.filter((p)=>!p.decided);
ck("C9 每个槽对恰好登记一条决定腿（谁让它换下一 j／谁作废外圈）",noDec.length===0,
  `${wp.length} 对里未登记 ${noDec.length}；分布 ${JSON.stringify(histOf(wp.map((p)=>p.decided||"none")))}`,wp.length===0);
/* C10 跨批对拍 */
const kernWin=execWin[H5(KCALL)]||0;
if(!FULL) OBS.push("C10a/C10b 跨批对拍只对 published 窗口执行（当前窗口＝"+WINDOW+"）");
const kernCombos=[...new Set(wp.filter((p)=>p.kern).map((p)=>p.i+","+p.j))].sort();
const callCombos=[...new Set(kernAtCall)].sort();
const headCombos=[...new Set(wp.filter((p)=>p.kern).map((p)=>p.i+","+p.j))].sort();
const diverge=wp.filter((p)=>p.kern&&(p.kernI!==p.i||p.kernJ!==p.j));
const gloDrv=gloEv.filter((e)=>e.ret===GLO_RET);
const gloCombos=[...new Set(gloDrv.map((e)=>e.s19+","+e.s1a))].sort();
const gloPairs=kernAtCall.map((kv,idx)=>({h:kv,g:gloDrv[idx]?gloDrv[idx].s19+","+gloDrv[idx].s1a:null}));
const gloDiff=gloPairs.filter((q)=>q.g!==q.h);
if(FULL){
ck("C10a 抵达 jsr $b14b 的次数 ≡ P5b79 入库读数（跨批同带同窗口对拍）",kernWin===wantKern,
  `本批 $0ad6b ${kernWin} vs P5b79 入库 ${wantKern}（四带入库值 ${XENTRY.join("/")}）`,kernWin===0);

const XS=new Set(XCOMBOS.split("|"));
ck("C10b 抵达 $b14b 的内核入口时刻 ($19,$1a) 组合 ⊆ P5b79 §8 四带并集（单带不判等集＝§8 是并集口径；带内集合入钉由 runs.sh 聚合判并集）",
  callCombos.every((c)=>XS.has(c)),
  `本带入口时刻 ${callCombos.join("|")||"（空）"} ⊆ P5b79 并集 ${XCOMBOS}`,kernWin===0);
ck("C10d 同刻两站互证：$b14b 入口快照（栈上返回址≡$0ad6d）笔数≡jsr 时刻笔数，且 (jsr $b14b→$b14b 入口] 区间 $19/$1a 零改写",
  gloDrv.length===kernWin&&gloDiff.length===0,
  `GLO 入口快照 ${gloDrv.length} vs jsr 时刻 ${kernWin}；快照集合 ${gloCombos.join("|")}；快照≠jsr时刻 ${gloDiff.length}`
  +`（非零＝NMI 恰落在两指令之间复用 $19/$1a，样例 ${gloDiff.slice(0,4).map((q)=>q.h+"→"+q.g).join(" ")||"无"}）`,kernWin===0);
ck("C10c ★抵达 $b14b 的槽对对头身份：j<4 ∧ 对头 ⊆ P5b79 并集（★带 1 勘正：i=1 外圈在该带实际进入内圈⇒1,x 是合法对头；对头≠入口时刻只登记读数＝NMI 复用不是不变量）",
  wp.filter((p)=>p.kern).every((p)=>p.j<4)&&headCombos.every((c)=>XS.has(c)),
  `对头集合 ${headCombos.join("|")} vs 入口时刻集合 ${callCombos.join("|")}；对头≠入口时刻 ${diverge.length}/${kernWin}（登记）`
  +`（样例 ${diverge.slice(0,4).map((p)=>"(" +p.i+","+p.j+")→("+p.kernI+","+p.kernJ+")").join(" ")||"无"}）`,kernWin===0);
}
/* C11 每趟结构（含窗口末尾截断括号的 OBS 口径） */
if(openEnd.length) OBS.push("C11 窗口末尾截断括号 "+openEnd.length+" 趟（入口在窗口内／出口在窗口外＝窗口边界产物，不记违例）");
ck("C11 每趟结构违例为 0（外圈数／$19 序列／恰好一次已声明出口；只判窗口内完整括号）",viol.length===0,
  `违例 ${viol.length} 条：${viol.slice(0,4).map((v)=>v.id+":"+v.msg).join("  ")||"无"}`,winCalls.length===0);
/* 上下文与负面证据 */
L("[S12] 上下文与负面证据（★样本 0 是归属结论，不是失败）"+LBL);
L(`     上游入口 ${nUp}／放行 ${gate.t}／挡住 ${gate.n}／环入口 ${nDrv}／外圈 ${nRound}／槽对 ${nPair}／抵达 $b14b ${kernWin}`);
const gridHist={}; for(const p of wp){ const k="g"+p.i+"_"+p.j; gridHist[k]=(gridHist[k]||0)+1; }
const decByGrid={};
for(const p of wp){ const k="g"+p.i+"_"+p.j; decByGrid[k]=decByGrid[k]||{}; decByGrid[k][p.decided||"none"]=(decByGrid[k][p.decided||"none"]||0)+1; }
L("     22 格访问直方："+JSON.stringify(gridHist));
L("     每格决定腿分布："+JSON.stringify(decByGrid));
L("     被前三腿拦下 "+wp.filter((p)=>!p.entered).length+"／进入未建模区 "+wp.filter((p)=>p.entered).length);
L("     ★j>=4 的槽对 "+wp.filter((p)=>p.j>=4).length+" 对，抵达 $b14b "+wp.filter((p)=>p.j>=4&&p.kern).length+" 对"
  +"；j>=4 决定腿分布 "+JSON.stringify(histOf(wp.filter((p)=>p.j>=4).map((p)=>p.decided||"none"))));
L("     ★j>=4 里被前三腿拦下 "+wp.filter((p)=>p.j>=4&&!p.entered).length+"（D46 "+wp.filter((p)=>p.j>=4&&p.mdl&&p.mdl.D46).length
  +"／D52 同类 "+wp.filter((p)=>p.j>=4&&p.mdl&&p.mdl.D52).length+"）");
L("     $0034 环头现场直方："+JSON.stringify(histOf(wp.map((p)=>p.v34),"v"))+"；bit6 置位 "+wp.filter((p)=>(p.v34&0x40)!==0).length+" 对");
L("     表 $ad93 静态值≡运行期读值违例："+wp.filter((p)=>p.tabI!==p.stI||p.tabJ!==p.stJ).length);
L("     同类槽对被拦下："+wp.filter((p)=>p.mdl&&p.mdl.D52).length+"；表值分布（本带实际用到的 i,j 组合）"
  +JSON.stringify(histOf(wp.map((p)=>p.stI+"vs"+p.stJ))));
for(const k of Object.keys(brWin).sort()){ const w=brWin[k];
  if(w.t===0||w.n===0) L("     ★分支 "+k+" 单走向（跳 "+w.t+"/不跳 "+w.n+"）＝该腿本带无对照"); }
L("     far wrap 到达 "+wrapEv.length+" vs 上游入口 "+nUp+"（差额只能来自窗口边界截断的括号）");
const ivl=[]; let lastF=-1; for(const e of wrapEv){ if(lastF>=0) ivl.push(e.f-lastF); lastF=e.f; }
L("     相邻发起间隔直方："+JSON.stringify(histOf(ivl,"iv"))+"（＝本批不做因果解释的调度侧读数，属 P5b11/P5b12 射程）");
L("     中断挂起括号 "+suspCnt.n+" 趟／嵌套入口 "+suspCnt.nest+" 次（挂起趟照常跑结构判据，其违例 "+viol.filter((v)=>v.intr).length+" 条）");
const pin={band:bi,tape:TAPE,from:S0,frames:TOTAL,window:WINDOW,
  counts:{up:nUp,gateT:gate.t,gateN:gate.n,upRts:nRtsUp,drv:nDrv,round:nRound,pair:nPair,kern:kernWin,
    inc1a:n82,inc19:n8a,lda84:n84,wrap:wrapEv.length,brackets:winCalls.length,sus:suspCnt.n,nest:suspCnt.nest,
    pairsWin:wp.length,entered:wp.filter((p)=>p.entered).length,firsts:wp.filter((p)=>p.first).length},
  want:{rounds:NROUNDS,tabShift:TABSHIFT,jOff:JOFF,kern:wantKern},
  execWin,brWin,curWin,firstWin,
  bus:{n19:busW["19"].n,n19in:busW["19"].inBk,n19out:busW["19"].outside,byIn19:busW["19"].byPostIn,byOut19:busW["19"].byPostOut,
    n1a:busW["1a"].n,n1ain:busW["1a"].inBk,n1aout:busW["1a"].outside,byIn1a:busW["1a"].byPostIn,byOut1a:busW["1a"].byPostOut},
  grid:gridHist,decByGrid,
  decHist:histOf(wp.map((p)=>p.decided||"none")),
  j4:{pairs:wp.filter((p)=>p.j>=4).length,kern:wp.filter((p)=>p.j>=4&&p.kern).length,
    dec:histOf(wp.filter((p)=>p.j>=4).map((p)=>p.decided||"none"))},
  model:{viol:viol.length,violIds:[...new Set(viol.map((v)=>v.id))].sort(),legBad:legBad.length,shapeBad:shapeBad.length,
    noDec:noDec.length,badGrid:badGrid.length,firstBad:firstBad.length,seqBad,badRet:badRet.length,
    tabMismatch:wp.filter((p)=>p.tabI!==p.stI||p.tabJ!==p.stJ).length},
  static:{decl:DECL.length,segs:Object.keys(SEGS).map((k)=>H5(SEGS[k][0])+"-"+H5(SEGS[k][1])),
    tab:TABVALS.join(" "),
    inUp:IN_UP.map((c)=>H5(c.from)+"/"+c.mn+"/"+c.own),inDrv:IN_DRV.map((c)=>H5(c.from)),
    inTramp:IN_TRAMP.map((c)=>H5(c.from)+"/"+c.mn+"/"+c.own),inWrap:IN_WRAP.map((c)=>H5(c.from)),
    in82:IN_82.map((c)=>H5(c.from)+"/"+c.mn),in8a:IN_8A.map((c)=>H5(c.from)+"/"+c.mn),
    byteUp:BYTE_UP.length,byteDrv:BYTE_DRV.length,
    reu19:[...REU19.inR.entries()].sort((a,b)=>b[1]-a[1]),reu1a:[...REU1A.inR.entries()].sort((a,b)=>b[1]-a[1]),
    reu19out:REU19.outside.length,reu1aout:REU1A.outside.length},
  v34Hist:histOf(wp.map((p)=>p.v34),"v"),
  kernCombos:kernCombos.join("|"),kernCallCombos:callCombos.join("|"),kernHeadCombos:headCombos.join("|"),
  kernDiverge:diverge.length,kernDivergeHist:histOf(diverge.map((p)=>p.i+","+p.j+"->"+p.kernI+","+p.kernJ),"dv"),
  glo:{drv:gloDrv.length,combos:gloCombos.join("|"),diff:gloDiff.length,diffHist:histOf(gloDiff.map((q)=>q.h+"->"+q.g),"gl")},
  published:{kern:XENTRY.join("/"),combos:XCOMBOS}};
const assertPinShape=(o,pth)=>{ if(Array.isArray(o)){ for(let i=0;i<o.length;i++) assertPinShape(o[i],pth+"["+i+"]"); return; }
  if(o&&typeof o==="object") for(const k of Object.keys(o)){
  if(/^\d+$/.test(k)) throw new Error("钉档键是全数字（JSON 往返会变类型＝P5b78 假红教训）："+pth+"."+k);
  assertPinShape(o[k],pth+"."+k); } };
assertPinShape(pin,"pin");
const PF=arg("--dump-pin",null); if(PF) fs.writeFileSync(PF,JSON.stringify(pin,null,1)+"\n");
const JF=arg("--json",null);
if(JF) fs.writeFileSync(JF,JSON.stringify({band:bi,tape:TAPE,frames:TOTAL,from:S0,window:WINDOW,pin,
  viol:viol.slice(0,200),legBad,shapeBad,
  j4:wp.filter((p)=>p.j>=4).slice(0,300).map((p)=>({c:p.c,r:p.r,p:p.p,i:p.i,j:p.j,seq:p.seq,dec:p.decided,kern:p.kern})),
  badCalls:calls.filter((c)=>c.ret!==RET_WANT||c.rts!==1).slice(0,50)
    .map((c)=>({c:c.c,ret:c.ret,rts:c.rts,at:c.rtsAt,rounds:c.rounds,seq:c.roundSeq}))},null,1)+"\n");
const LF=arg("--jsonl",null); if(LF) fs.writeFileSync(LF,events.map((e)=>JSON.stringify(e)).join("\n")+"\n");
L("OBS= "+JSON.stringify(OBS));
L("FAILtags= "+JSON.stringify(FAIL));
process.exit(FAIL.length?1:0);
