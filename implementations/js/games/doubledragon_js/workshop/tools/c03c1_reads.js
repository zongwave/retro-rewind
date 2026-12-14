"use strict";
/* P5b78 $03c1,x 的读侧取证（纯取证，零规则落地：不命名 R-MOVE-2/R-MOVE-3、不接 Game::tick()、
 * implementations/rust/** 零改动、golden／idiom／契约／已发表通道四件一字未动）。
 *
 * 本批只答一条问题：**谁读 $03c1,x，读到之后决定什么。**
 * （写侧名册与 Δ 恒等属 P5b52/P5b66/P5b75；本批只交叉引用，不重复宣称。）
 *
 * 三条独立证据链，各自立账：
 *   链1 静态名册（不跑机器）：全 PRG 按寻址模式扫基址=$03c1 的读/RMW 指令，四栏分账
 *        （已证 spans 且落在指令起点＝真站／spans 内但不在指令起点＝操作数巧合／spans 外＝图外未判定／
 *         间接 (zp),Y|(zp,X)＝静态无法判定落点的盲区）。每条真站再登记**决策闭包**：
 *        读指令 → 谓词（and #$02 或 cmp） → 分支 → 落腿上的可观测后果指令，并给出后果站的
 *        **静态入边名册**（分支入边＋落点前驱）——只有入边全部被钩住的后果站才允许立计数恒等。
 *        声明的每条指令逐字节自检（助记符＋形态＋操作数不符＝启动即抛）。
 *   链2 带内执行归属＋总线恒等：站点钩＝cpu.compiled[ph] 包裹（P5b12 口径），
 *        总线观察者只盯 $03c1..$03c7。恒等式（逐带）：
 *          总线读笔 = Σ读站执行×1 + inc 执行×2 + 间接写手 STA 执行×1（假读）
 *          总线写笔 = inc 执行×2 + 间接写手 STA 执行×1
 *          钩外读/写笔逐笔回看反解，未反解必须 0
 *   链3 决策闭包恒等：分支某腿的执行数 == 该腿后果站执行数（仅限入边闭合的后果站）；
 *        读数↔分支走向数值复算（bit 腿：taken ⇔ 读数&$02==0；cmp 腿：taken ⇔ A==读数）；
 *        每槽值账本（由写事件重建）复算读站现场与 cmp 的比较结果。
 *
 * ★口径六条
 *   ① 站点键一律物理址 ph（P5b42：逻辑址相同≠同一物理例程）。
 *   ② 执行计数用 cpu.compiled[ph] 包裹；解释器计数器不作判据（P5b12）。
 *   ③ 分支走向一律**读状态标志**判（beq⇔Z／bne⇔Z==0／bpl⇔N==0／bvs⇔V），不看 pc——
 *      NMI 抢占会把 pc 改成向量（P5b12 的 obsK/entK 教训），标志不受影响；分支指令不改标志。
 *   ④ 取现场值一律直接读 mem，不许调 bus.read（会推进周期与 APU＝改变机器）。
 *   ⑤ 执行 0 次＝本带没走到，是**归属结论**不是失败；样本 0 的判据降 OBS 不占退出码。
 *   ⑥ 读站索引寄存器**不预设是槽号**：逐站直方图给证据；越出 0..6 ⇒ 该站"槽号口径"判红，
 *      不许拿例程名（hit_target_gate 之类）当语义依据。
 *
 * 用法: node tools/c03c1_reads.js --band 0..3 [--frames N] [--json F] [--jsonl F] [--dump-pin F]
 *   变异开关（只给电池用；★标〔摘〕的不计入证据）：
 *   --mv-dropread <ph> 指定物理址的读站**不上报事件也不计数**，但机器照旧执行（总线照旧读）
 *                      ⇒ 总线恒等 C2a＋闭包恒等 C4＋证人 W2 应红
 *   --mv-dropinst <n>  不装第 n 条读站的钩（n=1..9，整条指令对站点钩失明；机器照旧执行）
 *                      ⇒ 钩外通道 C2c 与总线恒等、证人 W2 应红（与 dropread 的失效面不同）
 *   --mv-incskip       inc 站只数偶数次（值账本＋总线恒等应红）
 *   --mv-noms          间接写手事件不上报（总线恒等＋值账本应红）
 *   --mv-invertz       分支走向按标志取反登记（bit/cmp 谓词复算应红）
 *   --mv-wrongidx      abs,X 站的 ea 改按 Y 计算（索引直方＋值账本应红；总线通道不受影响，
 *                      正好用来区分「工具内部账本」与「独立复算证人」各自的牙）
 *   --mv-ledgeroff     工具内部值账本的种子 +1（只坏 S6 那条内部复算，种子之后即失配）
 *                      ⇒ 工具 C6 应红；证人 W6 独立重建账本，**故意不红**＝冗余证人登记
 *   --mv-nobus         关总线观察者（链2 失明：C2a/b/c/d 必须显式判红，不许静默 PASS）
 *   --mv-badlist       声明名册整体挪一字节（链1 字节自检启动即抛）
 *   --mv-label         只改输出措辞，不改任何计数（构造性空变异＝VACUOUS 证人）*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const MV=(n)=>argv.includes(n);
const mvOn=(n)=>MV(n)&&NUM(arg(n,"0"))>0;
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N0,S0]=BANDS[bi];
const TOTAL=NUM(arg("--frames",String(N0)));
const WINDOW=(TOTAL===N0&&S0===0)?"published":(TOTAL===N0?"published-from":"wide");
const inWin=(f)=>f>=S0&&f<TOTAL;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const H4=(n)=>"$"+Number(n).toString(16).padStart(4,"0");
const H2=(n)=>"$"+Number(n).toString(16).padStart(2,"0");
const SS=require("./selector_static.js"); const P=SS.P;
const SLOTLO=0x03c1, SLOTHI=0x03c7, NSLOT=7;
const decAt=(ph)=>{ try{ return SS.dec(ph); }catch(e){ return null; } };
/* ── 声明名册：读站 + 决策闭包（逐字节自检，不符启动即抛）───────────────────
   pred:"bit"=and #$02 后条件分支  "cmp"=A 与读数比较  "copy"=无条件写回
   legNT=分支**不跳**那条腿上的后果站（clean=静态入边只有"落点前驱"且该前驱就是本分支） */
const READS=[
  {id:"R1",ph:0x08c9f,idx:"X",mn:"lda",md:"A",pred:"bit",br:0x08ca4,brmn:"beq",legNT:0x08ca6,legNTclean:true,
   host:"slot_stream_arm_8c86",note:"bit1=1 腿把记录指针 $29:$2A 换成 $8CE7（否则 $8CE3）"},
  {id:"R2",ph:0x08f5a,idx:"X",mn:"lda",md:"A",pred:"bit",br:0x08f5f,brmn:"bne",legNT:0x08f61,legNTclean:true,
   host:"state1c1d_sel_8f51",note:"bit1=0 腿把换态实参 Y 从 #$1C 改成 #$1D（JSR $A370）"},
  {id:"R3",ph:0x0ae5c,idx:"Y",mn:"lda",md:"B",pred:"bit",br:0x0ae61,brmn:"beq",legNT:0x0ae63,legNTclean:true,
   host:"sprite_attr_dispatch_patch",note:"bit1=1 腿执行 INC $43,x（动画 handler 路由索引自增）"},
  {id:"R4",ph:0x0b19a,idx:"X",mn:"cmp",md:"A",pred:"cmp",br:0x0b19d,brmn:"beq",legNT:0x0b19f,legNTclean:false,
   host:"hit_target_gate_b14b",note:"A=$03EE,$19（记录值）与 $03c1,$1A 比较；不跳腿进入 $0004 标志整理（该站另有 5 条分支入边）"},
  {id:"R5",ph:0x0b1da,idx:"X",mn:"cmp",md:"A",pred:"cmp",br:0x0b1dd,brmn:"beq",legNT:0x0b1df,legNTclean:false,
   host:"hit_target_gate_b14b",note:"A=$03EE,$1A 与 $03c1,$19 比较；不跳腿 $0004|=#$04（该站另有 JSR ph$1b1ca 直入中段的入边）"},
  {id:"R6",ph:0x0b1fb,idx:"X",mn:"cmp",md:"A",pred:"cmp",br:0x0b1fe,brmn:"beq",legNT:0x0b200,legNTclean:false,
   host:"hit_target_gate_b14b",note:"A=$03EE,$19 与 $03c1,$1A 比较；不跳腿 $0004|=#$02"},
  {id:"R7",ph:0x0b2cc,idx:"Y",mn:"lda",md:"B",pred:"copy",br:null,legNT:0x0b2d1,legNTclean:true,
   host:"proximity_hit_detect",note:"无条件把读数写进 $03EE,$19、把 Y 写进 $03E0,$19（记录＝槽号+计数器快照）"},
  {id:"R8",ph:0x0b32e,idx:"Y",mn:"lda",md:"B",pred:"copy",br:null,legNT:0x0b333,legNTclean:true,
   host:"proximity_hit_detect",note:"同 R7，但目标槽取 $1A"},
  {id:"R9",ph:0x0b26a,idx:"Y",mn:"lda",md:"B",pred:"copy",br:null,legNT:0x0b26f,legNTclean:true,
   host:"obj_state_gate_b210",note:"第三个记录站：先过距离判据（$2A 非零且 $29 与 $1B 比较）才走到；同样写 $03EE,$19 与 $03E0,$19"},
];
const WRITES=[
  {id:"W1",ph:0x080b4,idx:"X",mn:"inc",md:"A",host:"slot_animator_jmpi_80ad",note:"P5b51/52/66/75 已证：bit7=0 才走到"},
  {id:"W2",ph:0x098d8,idx:"X",mn:"inc",md:"A",host:"state5e_relay_98c0",note:"P5b52 登记的第二个 inc 站（$c7,x&$7F==2 ∧ $55,x==0）"},
  {id:"W3",ph:0x1fd7b,idx:null,mn:"sta",md:"J",host:"page4_fill_shift",note:"sta ($04),Y＝整页填充（页号自 $05 递减）；静态盲区，本批由总线通道兑现：它把 $03 整页清零，七个槽一次归零"},
];
/* 后果站/入边钩：闭包恒等要用到的分支与后果指令（同一套逐字节自检）*/
const EXTRA=[
  {ph:0x08ca6,role:"legNT",of:"R1"},{ph:0x08f61,role:"legNT",of:"R2"},{ph:0x08f64,role:"jsr_a370",of:"R2"},
  {ph:0x0ae63,role:"legNT",of:"R3"},{ph:0x0b19f,role:"legNT",of:"R4"},{ph:0x0b1df,role:"legNT",of:"R5"},
  {ph:0x0b200,role:"legNT",of:"R6"},{ph:0x0b2d1,role:"legNT",of:"R7"},{ph:0x0b2d5,role:"legNT2",of:"R7"},
  {ph:0x0b333,role:"legNT",of:"R8"},{ph:0x0b337,role:"legNT2",of:"R8"},
  {ph:0x0b26f,role:"legNT",of:"R9"},{ph:0x0b273,role:"legNT2",of:"R9"},
  {ph:0x1b1ca,role:"jsr_into_gate",of:"R5"},           // 静态入边：JSR $B1DF 直入例程中段（注意是 phys$1b1ca，不是同名逻辑址 phys$0b1ca 的 bne）
  {ph:0x0b15f,role:"inb",of:"R4",brmn:"beq"},{ph:0x0b163,role:"inb",of:"R4",brmn:"beq"},
  {ph:0x0b180,role:"inb",of:"R4",brmn:"bpl"},{ph:0x0b182,role:"inb",of:"R4",brmn:"bvs"},
  {ph:0x0b193,role:"inb",of:"R4",brmn:"bne"},{ph:0x0b1d3,role:"inb",of:"R5",brmn:"bne"},
  {ph:0x0b1f4,role:"inb",of:"R6",brmn:"bne"},
];
/* 声明的字节自检：助记符＋形态＋操作数基址（读站/RMW 站）＋分支目标（分支站）*/
const SELF=[];
function chkInsn(ph,want){ const d=decAt(ph);
  if(!d){ SELF.push(H5(ph)+" 解码失败"); return null; }
  if(d.mn!==want.mn) SELF.push(H5(ph)+" 助记符 "+d.mn+"≠"+want.mn);
  if(want.md&&d.md!==want.md) SELF.push(H5(ph)+" 形态 "+d.md+"≠"+want.md);
  if(want.base!==undefined){ const b=(d.md.length<=2&&d.zp!==undefined)?d.zp:d.abs;
    if(b!==want.base) SELF.push(H5(ph)+" 基址 "+b+"≠"+want.base); }
  return d; }
const BRMAN={beq:["z",2],bne:["z",0],bpl:["p",0],bmi:["p",128],bcc:["c",0],bcs:["c",1],bvc:["v",0],bvs:["v",64]};
const brTarget=(ph)=>{ const rel=P[ph+1]; return (ph+2+(rel<128?rel:rel-256))&0xffff; };
const brTaken=(ph,st)=>{ const d=decAt(ph); const m=BRMAN[d.mn]; if(!m) throw new Error("非分支 "+H5(ph)+" "+d.mn);
  if(m[0]==="z") return ((st&0x02)!==0)===(m[1]===2);   // beq＝Z 置位／bne＝Z 清零（本批首版漏掉 m[1]，bne 全被判反）
  if(m[0]==="c") return ((st&0x01)!==0)===(m[1]===1);
  if(m[0]==="v") return ((st&0x40)!==0)===(m[1]===64);
  return ((st&0x80)!==0)===(m[1]===128); };
const DECL=[];
for(const r of READS){ DECL.push({ph:r.ph,mn:r.mn,md:r.md,base:SLOTLO,tag:r.id});
  if(r.br){ DECL.push({ph:r.br,mn:r.brmn,br:true,tag:r.id});
    if(r.pred==="bit") DECL.push({ph:r.br-2,mn:"and",md:"i",tag:r.id}); } }
for(const w of WRITES) if(w.mn==="inc") DECL.push({ph:w.ph,mn:"inc",md:"A",base:SLOTLO,tag:w.id});
  else DECL.push({ph:w.ph,mn:"sta",md:"J",tag:w.id});
for(const e of EXTRA) if(e.brmn) DECL.push({ph:e.ph,mn:e.brmn,br:true,tag:e.of});
if(MV("--mv-badlist")) DECL[0].ph+=1;                       // 名册整体挪一字节 ⇒ 自检必抛
for(const q of DECL){ const want={mn:q.mn};
  if(q.md&&q.md!=="i") want.md=q.md;   // "i"=立即数：本核解码器不填 zp/abs，只核立即数字节
  if(q.base!==undefined) want.base=q.base;
  const d=chkInsn(q.ph,want);
  if(d&&q.br){ const t=brTarget(q.ph); const txt=decAt(q.ph).text||"";
    if(txt.indexOf("$"+t.toString(16))<0) SELF.push(H5(q.ph)+" 分支目标反算 "+H4(t)+" 与文本不符 "+txt); }
  if(d&&q.md==="i"){ const imm=(q.ph===0x08ca2||q.ph===0x08f5d||q.ph===0x0ae5f)?0x02:0;
    if(imm&&P[q.ph+1]!==imm) SELF.push(H5(q.ph)+" 立即数 "+H2(P[q.ph+1])+"≠"+H2(imm)); } }
if(SELF.length) throw new Error("链1 名册字节自检失败 "+SELF.length+" 条：\n  "+SELF.join("\n  "));
/* ── 链1 静态名册四栏（不跑机器）────────────────────────────────────────── */
const RO={  // 读形态助记符（读数参与指令本身＝AT_READ，见 P5b65 口径）
  lda:1,ldx:1,ldy:1,cmp:1,adc:1,sbc:1,and:1,ora:1,eor:1,bit:1 };
const WO={ sta:1,stx:1,sty:1 };
const RM={ inc:1,dec:1,asl:1,lsr:1,rol:1,ror:1 };
const isInsnStart=new Uint8Array(P.length);
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; } isInsnStart[p]=1; p+=d.len; } }
const baseOf=(d)=>{ if(d.md==="z"||d.md==="X"||d.md==="Y") return d.zp;
  if(d.md==="a"||d.md==="A"||d.md==="B") return d.abs; return null; };
const bucket={real:[],coincide:[],outside:[],indirect:[]};
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; }
    const b=baseOf(d);
    if(b!==null&&b>=SLOTLO&&b<=SLOTHI&&(RO[d.mn]||WO[d.mn]||RM[d.mn])){
      const rec={ph:p,txt:d.text,mn:d.mn,md:d.md,own:r.name};
      if(isInsnStart[p]) bucket.real.push(rec); else bucket.coincide.push(rec); }
    if((d.md==="J"||d.md==="K")&&(RO[d.mn]||WO[d.mn]||RM[d.mn]))
      bucket.indirect.push({ph:p,txt:d.text,own:r.name});
    p+=d.len; } }
/* 全 PRG 逐字节扫（含图外/数据区巧合）——图外未判定栏 */
for(let i=0;i+3<P.length;i++){ const d=decAt(i); if(!d||!(d.len>0)) continue;
  const b=baseOf(d); if(b===null||b<SLOTLO||b>SLOTHI) continue;
  if(!(RO[d.mn]||WO[d.mn]||RM[d.mn])) continue;
  if(SS.routineAt(i)) continue;                       // 已证 spans 内的已在上面分账
  bucket.outside.push({ph:i,txt:d.text,mn:d.mn,md:d.md}); }
/* 后果站的静态入边名册（分支入边＋落点前驱），用于判断哪条闭包恒等真的有牙 */
const inEdges=new Map();
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; }
    let t=null;
    if(d.md==="r") t=brTarget(p);
    else if((d.mn==="jmp"||d.mn==="jsr")&&d.md==="a") t=d.abs;
    if(t!==null){ if(!inEdges.has(t)) inEdges.set(t,[]); inEdges.get(t).push({from:p,txt:d.text,own:r.name}); }
    p+=d.len; } }
const fallPred=(ph)=>{ const r=SS.routineAt(ph); if(!r) return null;
  const sp=r.spans.find((s)=>ph>=s[0]&&ph<s[1]); if(!sp) return null;
  let q=sp[0]; while(q<sp[1]){ const d=decAt(q); if(!d||!(d.len>0)) break;
    if(q+d.len===ph) return {from:q,txt:d.text}; q+=d.len; } return null; };
/* ── 机器 ───────────────────────────────────────────────────────────────── */
const doc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=doc.frames, pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom","index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const mem=(a)=>m[a&0x7ff];
const eaOf=(d,c)=>{ if(d.md==="A") return (d.abs+(MV("--mv-wrongidx")?c.y:c.x))&0xffff;
  if(d.md==="B") return (d.abs+c.y)&0xffff; return null; };
/* ── 钩子容器 ───────────────────────────────────────────────────────────── */
const events=[], EV=(o)=>{ if(events.length<400000) events.push(o); };
let seq=0, frame=0;
const hooksAt={}, installed=new Set();
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ if(installed.has(ph)) return; installed.add(ph);
  let cur=cpu.compiled[ph]; for(const f of (hooksAt[ph]||[])){ const o=cur; cur=(c)=>f(c,o); } cpu.compiled[ph]=cur; };
let hookDepth=0, hookPh=-1;
const dropSet=new Set(mvOn("--mv-dropread")?[NUM(arg("--mv-dropread","1"))]:[]);
const dropInst=(()=>{ const v=arg("--mv-dropinst",null); if(v===null) return new Set();
  const i=NUM(v); if(!(i>=1&&i<=READS.length)) throw new Error("--mv-dropinst 需 1.."+READS.length);
  return new Set([READS[i-1].ph]); })();
const RBYID=new Map(READS.map((r)=>[r.id,r]));
const exec={}, execWin={}, first={}, idxHist={}, valHist={};
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const touch=(ph)=>{ exec[ph]=(exec[ph]||0)+1; execWin[ph]=(execWin[ph]||0)+1;
  if(first[ph]===undefined) first[ph]=frame; };
/* 读站钩：现场（索引/ea/读数/A/$19/$1A/$12）＋执行计数 */
for(const r of READS){ const d=decAt(r.ph);
  hookAt(r.ph,(c,orig)=>{ const ea=eaOf(d,c), val=mem(ea);
    const idx=(d.md==="A")?c.x:c.y;
    hookDepth++; const sv=hookPh; hookPh=r.ph; orig(c); hookPh=sv; hookDepth--;
    if(!dropSet.has(r.ph)){ touch(r.ph);
      if(inWin(frame)) EV({t:"rd",id:r.id,s:++seq,f:frame,ph:H5(r.ph),idx:idx&0xff,ea:ea&0xff,val,
        a:c.a,x:c.x,y:c.y,s19:mem(0x19),s1a:mem(0x1a),s12:mem(0x12),
        v3ee:r.pred==="cmp"?mem((0x03ee+c.y)&0xffff):null,
        v3e0:r.pred==="cmp"?mem((0x03e0+c.y)&0xffff):null});
      idxHist[r.ph]=idxHist[r.ph]||{}; bump(idxHist[r.ph],String(idx&0xff));
      valHist[r.ph]=valHist[r.ph]||{}; bump(valHist[r.ph],String(val)); } }); }
/* 分支钩：走向一律读标志（口径③） */
const brOut={};
const allBr=[...READS.filter((r)=>r.br).map((r)=>({ph:r.br,of:r.id})),
             ...EXTRA.filter((e)=>e.brmn).map((e)=>({ph:e.ph,of:e.of}))];
for(const b of allBr){ const d=decAt(b.ph);
  hookAt(b.ph,(c,orig)=>{ hookDepth++; const sv=hookPh; hookPh=b.ph; orig(c); hookPh=sv; hookDepth--;
    let taken=brTaken(b.ph,c.status); if(MV("--mv-invertz")) taken=!taken;
    touch(b.ph); brOut[b.ph]=brOut[b.ph]||{taken:0,notTaken:0};
    if(taken) brOut[b.ph].taken++; else brOut[b.ph].notTaken++;
    if(inWin(frame)) EV({t:"br",id:b.of,s:++seq,f:frame,ph:H5(b.ph),mn:d.mn,taken:taken?1:0,
      z:(c.status&2)?1:0,n:(c.status&128)?1:0,v:(c.status&64)?1:0,c:c.status&1}); }); }
/* 后果站钩（含 JSR $B1DF 直入中段那条入边）*/
for(const e of EXTRA){ if(e.brmn) continue; const d=decAt(e.ph);
  hookAt(e.ph,(c,orig)=>{ hookDepth++; const sv=hookPh; hookPh=e.ph; orig(c); hookPh=sv; hookDepth--;
    touch(e.ph); if(inWin(frame)) EV({t:"cs",id:e.of,role:e.role,s:++seq,f:frame,ph:H5(e.ph),
      a:c.a,x:c.x,y:c.y}); }); }
/* inc 站钩：pre/post 现场 */
for(const w of WRITES){ const d=decAt(w.ph);
  if(w.md==="J"){ hookAt(w.ph,(c,orig)=>{ const ptr=mem(d.zp)|(mem((d.zp+1)&0xff)<<8), ea=(ptr+c.y)&0xffff;
      hookDepth++; const sv=hookPh; hookPh=w.ph; orig(c); hookPh=sv; hookDepth--;
      touch(w.ph);
      if(ea>=0x0300&&ea<=0x03ff&&!MV("--mv-noms")&&inWin(frame))
        EV({t:"ms",id:w.id,s:++seq,f:frame,ph:H5(w.ph),ea:ea,eaLo:H4(ea),val:c.a,
          inwin:(ea>=SLOTLO&&ea<=SLOTHI)?1:0,ptr:ptr,ptrLo:H4(ptr),y:c.y}); }); continue; }
  hookAt(w.ph,(c,orig)=>{ const ea=eaOf(d,c), pre=mem(ea);
    hookDepth++; const sv=hookPh; hookPh=w.ph; orig(c); hookPh=sv; hookDepth--;
    const post=mem(ea), n=(exec[w.ph]||0);
    touch(w.ph);
    if(!(MV("--mv-incskip")&&(n&1))) if(inWin(frame))
      EV({t:"wr",id:w.id,s:++seq,f:frame,ph:H5(w.ph),idx:c.x,ea:ea&0xff,pre,post}); }); }
for(const ph of Object.keys(hooksAt).map(Number)) if(!dropInst.has(ph)) install(ph);
/* ── 总线观察者：$03c1..$03c7（链2 的独立通道）─────────────────────────── */
const busR={n:0,byAddr:{}}, busW={n:0,byAddr:{}}, resid={rd:[],wr:[]};
let busRwin=0, busWwin=0;
const backResolve=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l, d=decAt(ip);
    if(!d||!(d.len>0)) continue; let ea=null;
    if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    else if(d.md==="z") ea=d.zp; else if(d.md==="X") ea=(d.zp+x)&0xff; else if(d.md==="Y") ea=(d.zp+y)&0xff;
    else if(d.md==="J"||d.md==="K"){ const lo=mem(d.zp), hi=mem((d.zp+1)&0xff);
      const p2=lo|(hi<<8); ea=d.md==="J"?((p2+y)&0xffff):((p2+x)&0xffff); }
    if(ea===null||(ea&0xff)!==addr) continue;
    if(!(RO[d.mn]||WO[d.mn]||RM[d.mn])) continue;
    return {ip,txt:d.text,own:(SS.routineAt(ip)||{}).name||null}; }
  return null; };
if(!MV("--mv-nobus")){
  const or=bus.read.bind(bus);
  bus.read=function(a,cv){ if(a>=SLOTLO&&a<=SLOTHI){ busR.n++; bump(busR.byAddr,H4(a));
      if(inWin(frame)) busRwin++;
      if(inWin(frame)&&hookDepth===0&&resid.rd.length<200){ const ph=cpu.physOf(cpu.pc);
        const r=backResolve(ph<0?cpu.pc:ph,a,cpu.x,cpu.y);
        resid.rd.push({f:frame,addr:H4(a),postPh:H5(ph<0?cpu.pc:ph),back:r?H5(r.ip)+" "+r.txt+"@"+r.own:"(未反解)"}); } }
    return or(a,cv); };
  const ow=bus.write.bind(bus);
  bus.write=function(a,v){ if(a>=SLOTLO&&a<=SLOTHI){ busW.n++; bump(busW.byAddr,H4(a));
      if(inWin(frame)) busWwin++;
      if(inWin(frame)&&hookDepth===0&&resid.wr.length<200){ const ph=cpu.physOf(cpu.pc);
        const r=backResolve(ph<0?cpu.pc:ph,a,cpu.x,cpu.y);
        resid.wr.push({f:frame,addr:H4(a),val:v,postPh:H5(ph<0?cpu.pc:ph),
          back:r?H5(r.ip)+" "+r.txt+"@"+r.own:"(未反解)"}); } }
    return ow(a,v); }; }
/* ── 主循环 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<TOTAL;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
/* ── 判据与输出 ─────────────────────────────────────────────────────────── */
const ANYMV=argv.some((a)=>a.startsWith("--mv-"));
const FAIL=[], OBS=[];
const ck=(id,ok,msg,empty)=>{ if(empty){ OBS.push(id+"（样本 0＝归属结论：本带没走到）"); return; }
  if(!ok) FAIL.push(id); console.log((ok?"PASS ":"FAIL ")+id+"  "+msg); };
const L=(s)=>console.log(s);
L(`band=${bi} tape=${TAPE} window=${WINDOW} frames=${TOTAL} from=${S0}`);
L(`[S1] 链1 静态名册（全 PRG，不跑机器）：真站=${bucket.real.length} 操作数巧合=${bucket.coincide.length} `
  +`图外未判定=${bucket.outside.length} 间接盲区=${bucket.indirect.length}`);
for(const r of bucket.real) L("     真站 "+H5(r.ph)+"  "+r.txt+"  @"+r.own);
for(const r of bucket.coincide) L("     巧合 "+H5(r.ph)+"  "+r.txt+"  @"+r.own+"（不在任何指令起点＝可排除）");
for(const r of bucket.outside.slice(0,12)) L("     图外 "+H5(r.ph)+"  "+r.txt+"（不在已证 spans＝未判定）");
if(bucket.outside.length>12) L("     图外 …另 "+(bucket.outside.length-12)+" 条");
const indConfirmed=new Set();
for(const e of events) if(e.t==="ms") indConfirmed.add(H5(parseInt(e.ph.slice(3),16)));
for(const r of bucket.indirect.slice(0,400))
  if(indConfirmed.has(H5(r.ph))) L("     盲区★兑现 "+H5(r.ph)+"  "+r.txt+"  @"+r.own+"（本带总线通道证实触及窗口）");
ck("C1 名册与字节自检",true,"声明条目 "+DECL.length+" 条逐字节过；真站名册 "+bucket.real.length+" 条与声明读站 "
  +READS.length+"+写站 2 一致",false);
{ const realSet=new Set(bucket.real.map((r)=>r.ph));
  const decl=new Set([...READS.map((r)=>r.ph),...WRITES.filter((w)=>w.md!=="J").map((w)=>w.ph)]);
  const miss=[...decl].filter((p)=>!realSet.has(p)).map(H5), extra=[...realSet].filter((p)=>!decl.has(p)).map(H5);
  ck("C1b 声明名册≡静态真站名册",miss.length===0&&extra.length===0,
    "声明缺="+miss.join(",")+" 静态多="+extra.join(","),false);
  ck("C1c 站点钩全部装上",dropInst.size===0,"装上 "+(Object.keys(hooksAt).length-dropInst.size)+"/"+Object.keys(hooksAt).length+" 个钩点",false); }
L("[S2] 决策闭包与后果站静态入边");
for(const r of READS){ const e=exec[r.ph]||0, le=exec[r.legNT]||0;
  const ie=inEdges.get(r.legNT)||[], fp=fallPred(r.legNT);
  L(`     ${r.id} ${H5(r.ph)} ${decAt(r.ph).text}  执行=${e} 首帧=${first[r.ph]===undefined?"-":first[r.ph]}`);
  L(`        谓词=${r.pred}${r.br?" 分支 "+H5(r.br)+" "+decAt(r.br).text:""} 后果站 ${H5(r.legNT)} ${decAt(r.legNT).text} 执行=${le}`);
  L(`        后果站入边（按**逻辑址**收＝跨 bank 同名逻辑址可能是别的物理体＝P5b42；闭包恒等一律用实测计数）：分支 ${ie.length} 条 [${ie.map((x)=>H5(x.from)+" "+x.txt).join(" | ")}] 落点前驱 ${fp?H5(fp.from)+" "+fp.txt:"-"}`);
  L(`        语义候选：${r.note}`); }
/* 带内事件复算（闭包恒等＋现场↔走向复算）*/
const winEv=events.filter((e)=>inWin(e.f));
const evWin={}, csWin={};
for(const e of winEv){ if(e.t==="rd"){ evWin[e.id]=(evWin[e.id]||0)+1; }
  if(e.t==="cs") csWin[e.id+":"+e.role]=(csWin[e.id+":"+e.role]||0)+1; }
const msWin=winEv.filter((e)=>e.t==="ms"), wrWin=winEv.filter((e)=>e.t==="wr");
const msIn=msWin.filter((e)=>e.inwin===1);   // 只有落进 $03c1..$03c7 的填充字节才进总线恒等
const rdWin=winEv.filter((e)=>e.t==="rd"), brWin=winEv.filter((e)=>e.t==="br");
const brWin2={}; for(const e of brWin){ brWin2[e.ph]=brWin2[e.ph]||{t:0,n:0}; brWin2[e.ph][e.taken?"t":"n"]++; }
const brWinBy=(ph)=>{ let t=0,n=0; for(const e of brWin) if(parseInt(e.ph.slice(3),16)===ph){ if(e.taken)t++; else n++; } return {t,n}; };
L(`[S3] 带内事件：读站 ${rdWin.length} 笔／分支 ${brWin.length} 笔／后果站 ${winEv.filter((e)=>e.t==="cs").length} 笔`
  +`／inc ${wrWin.length} 笔／间接写手 ${msWin.length} 笔（窗口 ${S0}..${TOTAL}）`);
L("[S4] 闭包恒等（后果站到达数≡其全部静态入边的实测到达数）");
function closure(id,label,brList,legPh){
  const le=(exec[legPh]||0)-(0); const inWinLeg=winEv.filter((e)=>e.t==="cs"&&e.ph===H5(legPh)).length;
  let sum=0; const parts=[];
  for(const b of brList){ const o=brWinBy(b.ph); const k=o[b.taken?"t":"n"];
    sum+=k; parts.push(H5(b.ph)+" "+(b.taken?"跳":"不跳")+"="+k); }
  const empty=(inWinLeg===0&&sum===0);
  ck("C4 "+id+" "+label,sum===inWinLeg,parts.join(" + ")+" = "+sum+"；后果站 "+H5(legPh)+" 带内到达 "+inWinLeg,empty); }
closure("R1","不跳腿⇒$29:\$2A←$8CE7",[{ph:0x08ca4,taken:false}],0x08ca6);
closure("R2","不跳腿⇒换态实参 Y=#$1D",[{ph:0x08f5f,taken:false}],0x08f61);
closure("R3","不跳腿⇒INC $43,x",[{ph:0x0ae61,taken:false}],0x0ae63);
closure("R6","不跳腿⇒$0004|=#$02",[{ph:0x0b1f4,taken:true},{ph:0x0b1fe,taken:false}],0x0b200);
closure("R5","不跳腿⇒$0004|=#$04（含 JSR 直入中段）",
  [{ph:0x0b1d3,taken:true},{ph:0x0b1dd,taken:false}],0x0b1df);
{ const jsrIn=winEv.filter((e)=>e.t==="cs"&&parseInt(e.ph.slice(3),16)===0x0b1ca).length;
  const le=winEv.filter((e)=>e.t==="cs"&&parseInt(e.ph.slice(3),16)===0x0b1df).length;
  const a=brWinBy(0x0b1d3).t+brWinBy(0x0b1dd).n+jsrIn;
  ck("C4b R5 第三条入边＝JSR ph$1b1ca 直入例程中段",a===le,
    "跳(b1d3)"+brWinBy(0x0b1d3).t+" + 不跳(b1dd)"+brWinBy(0x0b1dd).n+" + JSR "+jsrIn+" = "+a+"；到达 "+le,le===0&&a===0); }
{ const inb=[0x0b15f,0x0b163,0x0b180,0x0b182,0x0b193];
  let sum=0; for(const ph of inb) sum+=brWinBy(ph).t; sum+=brWinBy(0x0b19d).n;
  const le=winEv.filter((e)=>e.t==="cs"&&parseInt(e.ph.slice(3),16)===0x0b19f).length;
  ck("C4c R4 不跳腿⇒$0004 标志整理（五条分支入边＋落点前驱）",sum===le,
    "五条入边跳合计+落点不跳="+sum+"；到达 "+le,le===0&&sum===0); }
{ const n7=evWin.R7||0, c1=winEv.filter((e)=>e.t==="cs"&&parseInt(e.ph.slice(3),16)===0x0b2d1).length;
  const c2=winEv.filter((e)=>e.t==="cs"&&parseInt(e.ph.slice(3),16)===0x0b2d5).length;
  ck("C4d R7 读→写回链无分支",n7===c1&&n7===c2,"读 "+n7+"＝sta \$03ee,x "+c1+"＝sta \$03e0,x "+c2,n7===0); }
{ const n8=evWin.R8||0, c1=winEv.filter((e)=>e.t==="cs"&&parseInt(e.ph.slice(3),16)===0x0b333).length;
  const c2=winEv.filter((e)=>e.t==="cs"&&parseInt(e.ph.slice(3),16)===0x0b337).length;
  ck("C4e R8 读→写回链无分支",n8===c1&&n8===c2,"读 "+n8+"＝sta \$03ee,x "+c1+"＝sta \$03e0,x "+c2,n8===0); }
/* 读数↔走向：整体多重集恒等（不靠逐笔配对——NMI/帧界可以落在读指令与分支之间）*/
L("[S5] 读数↔分支走向多重集恒等（谓词从读数与比较对象重算，不看工具登记的标志）");
for(const r of READS.filter((x)=>x.br)){ const d=decAt(r.br).mn;
  const rdE=rdWin.filter((e)=>e.id===r.id), brE=brWin.filter((e)=>e.ph===H5(r.br));
  const want=(e)=>(r.pred==="bit")?(((e.val&2)!==0)===(d==="bne")):((e.a===e.val)===(d==="beq"));
  const nTrue=rdE.filter(want).length, nFalse=rdE.length-nTrue;
  const t=brE.filter((e)=>e.taken===1).length, n=brE.length-t;
  let crossFrame=0, sameInsert=0;
  for(let i2=0;i2<Math.min(rdE.length,brE.length);i2++){ const q1=rdE[i2], q2=brE[i2];
    if(q1.f!==q2.f) crossFrame++;
    for(const q3 of winEv) if(q3.id===r.id&&q3.s>q1.s&&q3.s<q2.s) sameInsert++; }
  ck("C5 "+r.id+" 走向多重集＝谓词多重集",nTrue===t&&nFalse===n&&rdE.length===brE.length,
    "谓词真 "+nTrue+"/假 "+nFalse+"  vs  跳 "+t+"/不跳 "+n
    +"（读 "+rdE.length+" 笔＝分支 "+brE.length+" 笔；诊断：跨帧对 "+crossFrame+"、同站插入 "+sameInsert+"）",rdE.length===0); }

L("[S5b] 比较站闸门（谁允许这笔比较读）＋记录站值流（读数是否原样写进记录）");
{ const gates=[["R4",0x0b193],["R5",0x0b1d3],["R6",0x0b1f4]];
  for(const [id,gph] of gates){ const n=rdWin.filter((e)=>e.id===id).length; const o=brWinBy(gph);
    ck("C7 "+id+" 比较读笔＝前置闸门 "+H5(gph)+" 的不跳笔",n===o.n,
      "读 "+n+" vs 闸门 "+H5(gph)+" 不跳 "+o.n+"/跳 "+o.t+"（跳＝绕开比较）",n===0&&o.n===0); } }
{ const ce=[...rdWin].filter((e)=>e.id==="R4"||e.id==="R5"||e.id==="R6");
  const bad=ce.filter((e)=>e.v3e0!==e.idx);
  ck("C8 比较现场自洽：记录槽号 $03E0,Y＝被比较槽号 idx",bad.length===0,
    "比较读 "+ce.length+" 笔，$03E0,Y≠idx "+bad.length
    +(bad.length?" ["+bad.slice(0,3).map((e)=>"f"+e.f+" "+e.id+" Y"+e.y+" $03E0,Y="+e.v3e0+" idx="+e.idx).join(" ")+"]":""),ce.length===0);
  const z=ce.filter((e)=>e.a===e.val).length; const dl={};
  for(const e of ce){ const k=(e.val-e.a)&0xff; dl[k]=(dl[k]||0)+1; }
  L("     谓词匹配（A＝读数 ⇒ beq 跳）"+z+" 笔／不匹配 "+(ce.length-z)+" 笔"
    +"（★匹配腿四带样本数＝本批最重要的负面证据）")
  L("     (读数−A) mod 256 直方 top8＝"+Object.entries(dl).sort((a,b)=>b[1]-a[1]).slice(0,8).map((kv)=>kv[0]+":"+kv[1]).join(" ")); }
{
  for(const [id,cph] of [["R7",0x0b2d1],["R8",0x0b333],["R9",0x0b26f]]){
    let last=null,pair=0,bad=0,cross=0,orph=0;
    for(const e of winEv){ if(e.t==="rd"&&e.id===id) last=e;
      else if(e.t==="cs"&&parseInt(e.ph.slice(3),16)===cph){ if(!last){orph++;continue;} pair++;
        if(last.val!==e.a||last.y!==e.y) bad++; if(last.f!==e.f) cross++; } }
    // ★量具自纠：只有「配对 0 且无孤儿」才降 OBS，否则「整站读被吞」会伪装成样本 0（T11 实测抓到）
    ck("C9 "+id+" 读数原样流进 sta $03ee,x（值＋源槽号同帧）",bad===0&&orph===0,
      "配对 "+pair+" 笔（跨帧对 "+cross+"／值或源槽不符 "+bad+"／无读可配 "+orph+"）",
      pair===0&&orph===0); } }
/* 每槽值账本 */
L("[S6] 每槽值账本（由写事件重建，回验读站现场；键＝地址低 8 位，ms 全址与 rd/wr 掩码址同键）");
{ const led=new Map(); const badPre=[],badPost=[],badRd=[],seen=[];
  const soff=MV("--mv-ledgeroff")?1:0;   // 变异：账本存的值整体 +1，但比较用**原始读数** ⇒ 必红
  const key=(e)=>e.ea&0xff;              // ★量具自纠：ms 事件的 ea 是全址（$03c1），rd/wr 的是掩码址（$c1）
  for(const e of winEv){                //   两类键混用＝填充种子从未进过账本（首版 W6/C6 的覆盖面被高估）
    if(e.t==="ms"){ if(e.inwin) led.set(key(e),(e.val+soff)&0xff); continue; }
    if(e.t==="wr"){ const p=led.get(key(e));
      if(p===undefined) seen.push("f"+e.f+" 无种子");
      else{ if(p!==e.pre&&badPre.length<4) badPre.push("f"+e.f+" "+H4(e.ea&0xff)+" 账本"+p+"≠pre"+e.pre);
        if(((e.pre+1)&0xff)!==e.post&&badPost.length<4) badPost.push("f"+e.f+" pre"+e.pre+"→post"+e.post); }
      led.set(key(e),(e.post+soff)&0xff); continue; }
    if(e.t==="rd"){ const p=led.get(key(e));
      if(p!==undefined&&p!==e.val&&badRd.length<4) badRd.push("f"+e.f+" "+H4(e.ea&0xff)+" 账本"+p+"≠读数"+e.val);
      if(p!==undefined) seen.push("ok"); continue; } }
  const nSeed=msIn.length+wrWin.length;
  ck("C6 值账本⇄读侧现场",badPre.length===0&&badPost.length===0&&badRd.length===0,
    "写事件 "+nSeed+" 笔；pre 不符 "+badPre.length+"／inc 数值不符 "+badPost.length+"／读数不符 "+badRd.length
    +(badRd.length?" ["+badRd.join(" ")+"]":""),nSeed===0); }
/* 索引口径 */
L("[S7] 读站索引直方（不预设是槽号）");
{ const out=[]; for(const r of READS){ const h=idxHist[r.ph]; if(!h){ out.push(r.id+":无样本站"); continue; }
    const ks=Object.keys(h).map(Number).sort((a,b)=>a-b);
    const badIdx=ks.filter((k)=>k>6); out.push(`${r.id}:${ks.length}种[${ks.slice(0,8).join(",")}${ks.length>8?"…":""}]`);
    if(badIdx.length) out.push(r.id+"!越界索引"+badIdx.join(",")); }
  const bad=out.filter((s)=>s.includes("!"));
  ck("C3 读站索引⊆0..6（槽号口径）",bad.length===0,out.join("  "),Object.keys(idxHist).length===0); }
/* 语义候选表 */
L("[S8] 语义候选表（覆盖率；正反样本两向都要有才算闭合）");
for(const r of READS){ const h=valHist[r.ph]||{}; const ks=Object.keys(h).map(Number).sort((a,b)=>a-b);
  const o=r.br?brWinBy(r.br):{t:0,n:0};
  L(`     ${r.id} 带内=${evWin[r.id]||0} 值域=[${ks[0]===undefined?"-":ks[0]},${ks[ks.length-1]===undefined?"-":ks[ks.length-1]}]`
    +` 走向 跳${o.t}/不跳${o.n}${r.br?((o.t&&o.n)?" 两向都有":" ★单向＝该腿无对照"):""}`
    +`  索引值 $19/${r.id}直方 见 S7`); }
L("[S9] 总线恒等（独立通道）");
{ const rdEv=rdWin.length, incEv=wrWin.length, msEv=msIn.length;
  const wantR=rdEv+incEv*2+msEv, wantW=incEv*2+msEv;
  const gotR=MV("--mv-nobus")?0:busRwin, gotW=MV("--mv-nobus")?0:busWwin;
  ck("C2a 总线读笔＝Σ读站×1+inc×2+间接写手×1",MV("--mv-nobus")?false:(gotR===wantR),
    "实测 "+gotR+" vs 预测 "+wantR+"（读站 "+rdEv+"＋inc "+incEv+"×2＋窗口内间接 "+msEv+"／页 $03 填充事件共 "+msWin.length+"）"
    +(MV("--mv-nobus")?"〔摘：总线观察者关闭〕":""),false);
  ck("C2b 总线写笔＝inc×2+间接写手×1",MV("--mv-nobus")?false:(gotW===wantW),
    "实测 "+gotW+" vs 预测 "+wantW+"（inc "+incEv+"×2＋间接 "+msEv+"）",false);
  const unres=[...resid.rd,...resid.wr].filter((x)=>/未反解/.test(x.back));
  ck("C2c 钩外读写笔必须为 0（否则读侧名册有漏）",MV("--mv-nobus")?false:(resid.rd.length+resid.wr.length===0),
    "钩外读 "+resid.rd.length+"／钩外写 "+resid.wr.length
    +(MV("--mv-nobus")?"〔摘：总线观察者关闭〕":"（钩外＝站点钩窗口之外；逐笔回看反解列在 json.resid 当线索）"),false);
  const un2=[...resid.rd,...resid.wr].filter((x)=>/未反解/.test(x.back));
  ck("C2d 钩外笔逐笔回看可指名",MV("--mv-nobus")?false:(un2.length===0),
    "钩外 "+(resid.rd.length+resid.wr.length)+" 笔中未反解 "+un2.length+" 笔",false); }
/* 钉值 */
const pin={band:bi,tape:TAPE,from:S0,frames:TOTAL,window:WINDOW,
  execWin:Object.keys(execWin||{}).sort().reduce((o,k)=>{o[k]=execWin[k];return o;},{}),
  evWin:Object.keys(evWin).sort().reduce((o,k)=>{o[k]=evWin[k];return o;},{}),
  csWin:Object.keys(csWin).sort().reduce((o,k)=>{o[k]=csWin[k];return o;},{}),
  brWin:Object.keys(brWin2).sort().reduce((o,k)=>{o[k]=brWin2[k];return o;},{}),
  bus:{rd:busRwin,wr:busWwin,rdByAddr:busR.byAddr,wrByAddr:busW.byAddr},
  incEv:wrWin.length,msEv:msWin.length,msInEv:msIn.length};
const PF=arg("--dump-pin",null); if(PF) fs.writeFileSync(PF,JSON.stringify(pin,null,1)+"\n");
const JF=arg("--json",null); if(JF) fs.writeFileSync(JF,JSON.stringify({
  band:bi,tape:TAPE,frames:TOTAL,from:S0,window:WINDOW,pin,
  static:{real:bucket.real,coincide:bucket.coincide,outsideN:bucket.outside.length,indirect:bucket.indirect.length,
    indConfirmed:[...indConfirmed]},resid},null,1)+"\n");
const LF=arg("--jsonl",null); if(LF) fs.writeFileSync(LF,winEv.map((e)=>JSON.stringify(e)).join("\n")+"\n");
L("OBS= "+JSON.stringify(OBS));
L("FAILtags= "+JSON.stringify(FAIL));
process.exit(FAIL.length?1:0);
