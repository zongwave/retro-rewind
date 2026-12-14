"use strict";
/* ── P5b81 副本说明 ────────────────────────────────────────────────────────
 * 本工具由 P5b79 的 tools/hitgate_carry.js 派生（基线逻辑一字未动），新增只有七处：
 *   ① IV 规格与开关　② predict(st,forceHi) 多一个形参　③ closeCall 按 bk.forceHi 选模型
 *   并给 rec 打 forceHi／low 反证字段　④ ph$0b155 最外层干预钩　⑤ C12　⑥ S13　⑦ pin.iv
 * 不带 --interv 时：stdout／json／jsonl／pin 四件与 P5b79 归档逐字节相同
 * （所有新打印与新字段只在 IV 打开时出现）＝本批工具自身的惰性自证。
 *
 * ★本批只答一条问题：高槽支路（$1a>=4）、高槽匹配腿 B19D、置 bit0 站 ph$0b1ab 在真实现场下
 *   走哪条腿、从哪个出口返回、置不置位——P5b79 四带 0 样本，整段只有静态阅读（开放项②③④）。
 * ★手段＝L3 定点干预：ph$0b155 `bcc $0b1c4` 执行前把 C 从 0 翻成 1 ⇒ 分支不跳 ⇒ 落穿高槽段。
 *   零 RAM 写、不动 $1a、分支指令不改标志 ⇒ orig 之后把 c.c 还原成翻位前的值
 *   ⇒ 唯一变量＝这一条分支的控制流方向（干预写入→决策前现场→分支执行→还原→后续只看真实现场）。
 * ★模型 predict(st,forceHi) 用**原始入口现场**走高段体：高段读的一切数据（$43,x／$044a,x／
 *   $ad93 表／$0034／$03e0/$03ee/$03c1）都是低槽趟的真实现场值，不额外造数据。
 * 新增开关（只给本批与电池用）：
 *   --interv all|frames=f1,f2,...   强制落穿高段（all＝窗口内每一趟低槽趟；frames＝靶臂，
 *                                   帧号必须整项是纯十进制或 0x 十六进制，"12x" 这种一律启动即抛）
 *   --mv-inert        装钩但不翻位、不发 iv 事件 ⇒ 输出必须≡基线（惰性自证）
 *   --mv-forge        登记成强制却不翻位 ⇒ C5／C12 必红（干预开关有牙证人）
 *   --mv-model-hilow  强制趟仍用低段模型 ⇒ C5／C12 必红（模型选路有牙证人）
 *   --mv-norestore    翻位后不还原 ⇒ 看高段体里有没有人读 C（预期不可见＝如实登记）
 * 其余口径、判据 C1..C11、站点名册、读数一律沿用 P5b79，见 evidence/p5b79_hitgate_carry.md。*/
/* P5b81 高槽支路定点干预（派生自 P5b79）：`hit_target_gate_b14b` 的返回值（进位）：由什么决定、被谁消费
 * （纯取证，零规则落地：不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，
 *  implementations/rust/** 零改动，golden／idiom／契约／已发表判据工具一字未动，sabotage 区零改动零 stage）。
 *
 * 本批只答一条问题：**该例程每趟返回的进位 C 由什么决定，C 又被调用点怎样消费。**
 * （P5b78 停在比较族的读侧，留下"匹配腿四带 0 样本＝比较族到底等什么"未答；
 *  本批不猜语义，先把这段代码的**控制流形状**做成一个可逐笔证伪的模型。）
 *
 * 三条链：
 *  链1 静态（不跑机器）
 *   S1 声明名册＝该例程 spans 内 83 条指令逐条声明（助记符＋形态＋操作数＋分支目标），
 *      逐字节自检，不符启动即抛（电池 --mv-badlist 是这条自检的反向兜底）。
 *   S2 `$0004` 的复用面：全 PRG 已证 spans 内所有基址=$0004 的读/写/RMW 站按例程分组计数
 *      ＋图外未判定＋间接盲区。★这条是本批的地基：只有先证明 `$0004` 是一字节多用途，
 *      才允许说"低 3 位是本例程的调用内累加器"，而不许说"标志位跨例程持久"。
 *   S3 出口三腿与例程边界：两个进位 stub（ph$0b20c/ph$0b20e）与早退 SEC（ph$0b149）
 *      都落在**别的** idiom 例程 spans 内＝出口站跨例程边界；调用点唯一性按
 *      「phys 副本经 p2log 映射==$b14b」判定（P5b42：逻辑址相同≠同一物理体），
 *      外加全 PRG 图外字节扫 `20 4b b1` 的未判定计数。
 *  链2 带内观察（四带）
 *   入口钩取现场 → 21 条分支全部按标志位记走向 → 三个出口 rts 钩记 C → 调用点 bcs 记消费侧走向。
 *   一趟＝入口到出口的一个括号；出口钩只在括号内计数（stub 被别的代码复用＝括号外计数另计）。
 *  链3 逐笔路径模型
 *   从**入口现场**（$0004 原值／$19／$1a／$43,x／$044a,x／$ad93 表／$0034／$03e0/$03ee/$03c1 数组）
 *   独立复算整趟路径（每条分支的走向＋置了哪几位＋从哪个出口返回＋C），
 *   与实测走向序列**逐笔**比对（不是只比总数），并要求出口 C≡调用点 bcs 走向。
 *
 * ★口径七条
 *  ① 站点键一律物理址 ph；调用点判定一律经 p2log 映射（S3）。
 *  ② 执行计数用 cpu.compiled[ph] 包裹；解释器计数器不作判据（P5b12）。
 *  ③ 分支走向一律读状态标志判，不看 pc（NMI 抢占会改 pc 不改标志；分支指令不改标志）。
 *  ④ 取零页值一律直读 mem（不许 bus.read＝推进会改变机器）；取 ROM 表值用 safeRead（镜像
 *     memory.js 的读语义含 codeConst 通道），同样不发真总线读。
 *  ⑤ 执行 0 次＝本带没走到，是归属结论不是失败；样本 0 的判据降 OBS 不占退出码。
 *  ⑥ 出口 stub 与早退 SEC 在别的例程 spans 内 ⇒ 只有括号内的执行才归属本例程。
 *  ⑦ 模型只吃入口现场；若某趟路径对不上，本批判红并打印现场，**不许**用"路径内值被改"话术解释。
 *
 * 用法: node tools/hitgate_carry.js --band 0..3 [--frames N] [--json F] [--jsonl F] [--dump-pin F]
 *  变异开关（只给电池用）：
 *   --mv-badlist          声明名册挪一字节 ⇒ 链1 自检启动即抛
 *   --mv-dropexit <ph>    指定出口钩不上报（出口计数≡入口、C 消费侧恒等应红）
 *   --mv-dropcall         调用点 bcs 不上报（C 消费侧恒等应红）
 *   --mv-dropbr <ph>      指定分支钩不上报（逐笔路径模型应红）
 *   --mv-inverttaken      走向按标志取反登记（逐笔路径模型应红）
 *   --mv-model-stale      模型用**入口前**的 $0004（未降低 3 位）算置位（C 预测应红）
 *   --mv-model-mask <m>   模型把 $0004 高位先 and #~m（C／置位预测应红）
 *   --mv-model-nomatch    模型把两条匹配腿一律当不匹配（置位集合／C 预测应红）
 *   --mv-nobus            关总线观察者（写归属判据必须显式判红，不许静默 PASS）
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
const TOTAL=NUM(arg("--frames",String(N0)));
const WINDOW=(TOTAL===N0&&S0===0)?"published":(TOTAL===N0?"published-from":"wide");
const inWin=(f)=>f>=S0&&f<TOTAL;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const H4=(n)=>"$"+Number(n).toString(16).padStart(4,"0");
const H2=(n)=>"$"+Number(n).toString(16).padStart(2,"0");
const SS=require("./selector_static.js"); const P=SS.P;
const decAt=(ph)=>{ try{ return SS.dec(ph); }catch(e){ return null; } };
/* P5b80 勘正：brTarget 保留旧算式（&0xffff）仅供 184 行的坏移位自检复现旧语义；
 * 实测 &0xffff 对 p2log 是恒等变换（p2log 只依赖 bit0..14），所以截断不是 P5b79 §2
 * 臆造条目的机理——机理是「非调用相对分支混进名册＋逻辑址跨 bank 不唯一」（见 p5b80_jsr_b14b.md）。
 * 调用点/入边名册一律改用下面的 brTargetPhys（物理址 p+2+rel，不截断、不换算）。 */
const brTarget=(ph)=>{ const rel=P[ph+1]; return (ph+2+(rel<128?rel:rel-256))&0xffff; };
const brTargetPhys=(ph)=>{ const r=P[ph+1]; return ph+2+(r<128?r:r-256); };
const FLAG=0x0004, GLO=0x0b14b, GHI=0x0b20c;
const EXITS=[{id:"E149",sec:0x0b149,rts:0x0b14a,c:1,own:"stream_advance_tail_b139",note:"早退 SEC（三条 beq $0b149 腿的共同落点）"},
             {id:"E20C",sec:0x0b20c,rts:0x0b20d,c:0,own:"carry_stub_pair_b20c",note:"C=0 出口（jmp $0b20c 或 ph$0b20a 落穿）"},
             {id:"E20E",sec:0x0b20e,rts:0x0b20f,c:1,own:"carry_stub_pair_b20c",note:"C=1 出口（and #$7 为零／匹配腿直落）"}];
const CALLSITE=0x0ad6b, CALLBCS=0x0ad6e;
/* ── 链1 声明名册（逐字节自检）────────────────────────────────────────────
   每条：ph／mn／md／op（zp|abs|imm 期望值）／tgt（分支目标）／role
   role: clr 入口清位  setN 置位站  gate 比较族闸门  cmp 比较读  br 分支  exit 出口  other  */
const DECL=[
 {ph:0x0b14b,mn:"lda",md:"z",op:0x04,role:"other",note:"入口：读 $0004"},
 {ph:0x0b14d,mn:"and",md:"i",op:0xf8,role:"clr"},
 {ph:0x0b14f,mn:"sta",md:"z",op:0x04,role:"clr",note:"★入口清低 3 位＝bit0..2 是调用内累加器"},
 {ph:0x0b151,mn:"ldx",md:"z",op:0x1a},
 {ph:0x0b153,mn:"cpx",md:"i",op:0x04},
 {ph:0x0b155,mn:"bcc",md:"r",tgt:0x0b1c4,role:"br",id:"B155",note:"$1a<4 ⇒ 走低槽支路"},
 {ph:0x0b157,mn:"ldx",md:"z",op:0x1a},
 {ph:0x0b159,mn:"lda",md:"X",op:0x43},
 {ph:0x0b15b,mn:"and",md:"i",op:0x7f},
 {ph:0x0b15d,mn:"cmp",md:"i",op:0x6f},
 {ph:0x0b15f,mn:"beq",md:"r",tgt:0x0b19f,role:"br",id:"B15F",note:"handler 索引低 7 位==$6f ⇒ 直接进置位段"},
 {ph:0x0b161,mn:"cmp",md:"i",op:0x66},
 {ph:0x0b163,mn:"beq",md:"r",tgt:0x0b19f,role:"br",id:"B163",note:"==$66 ⇒ 直接进置位段"},
 {ph:0x0b165,mn:"lda",md:"A",op:0x044a,note:"$044a,x1a（x1a=$1a；abs,X 不是零页变址）"},
 {ph:0x0b168,mn:"and",md:"i",op:0x7f},
 {ph:0x0b16a,mn:"cmp",md:"z",op:0x19},
 {ph:0x0b16c,mn:"beq",md:"r",tgt:0x0b149,role:"br",id:"B16C",note:"早退腿一：$044a,$1a==$19 ⇒ SEC"},
 {ph:0x0b16e,mn:"tay",md:"m"},
 {ph:0x0b16f,mn:"lda",md:"B",op:0x0ad93,note:"表 $ad93,y（y=$044a,$1a&$7f）"},
 {ph:0x0b172,mn:"ldx",md:"z",op:0x19},
 {ph:0x0b174,mn:"cmp",md:"A",op:0x0ad93},
 {ph:0x0b177,mn:"bne",md:"r",tgt:0x0b17d,role:"br",id:"B177",note:"两槽表值不等 ⇒ 跳过下一条早退判定"},
 {ph:0x0b179,mn:"cmp",md:"i",op:0x02},
 {ph:0x0b17b,mn:"beq",md:"r",tgt:0x0b149,role:"br",id:"B17B",note:"早退腿二：表值==$2 ⇒ SEC"},
 {ph:0x0b17d,mn:"bit",md:"a",op:0x0034,note:"bit7→N／bit6→V"},
 {ph:0x0b180,mn:"bpl",md:"r",tgt:0x0b19f,role:"br",id:"B180",note:"$0034 bit7=0 ⇒ 进置位段"},
 {ph:0x0b182,mn:"bvs",md:"r",tgt:0x0b19f,role:"br",id:"B182",note:"$0034 bit6=1 ⇒ 进置位段"},
 {ph:0x0b184,mn:"cpx",md:"i",op:0x02},
 {ph:0x0b186,mn:"bcs",md:"r",tgt:0x0b18c,role:"br",id:"B186",note:"$19>=2 ⇒ 进比较族"},
 {ph:0x0b188,mn:"cpy",md:"i",op:0x02},
 {ph:0x0b18a,mn:"bcc",md:"r",tgt:0x0b149,role:"br",id:"B18A",note:"早退腿三：$19<2 且表值<2 ⇒ SEC"},
 {ph:0x0b18c,mn:"ldy",md:"z",op:0x19},
 {ph:0x0b18e,mn:"lda",md:"B",op:0x03e0},
 {ph:0x0b191,mn:"cmp",md:"z",op:0x1a},
 {ph:0x0b193,mn:"bne",md:"r",tgt:0x0b19f,role:"br",id:"B193",role2:"gate",note:"闸门 R6：$03e0,$19!=$1a ⇒ 不比较"},
 {ph:0x0b195,mn:"lda",md:"B",op:0x03ee},
 {ph:0x0b198,mn:"ldx",md:"z",op:0x1a},
 {ph:0x0b19a,mn:"cmp",md:"A",op:0x03c1,role:"cmp",id:"C19A",note:"比较读 R6（P5b78 同名）"},
 {ph:0x0b19d,mn:"beq",md:"r",tgt:0x0b20e,role:"br",id:"B19D",note:"★匹配腿（高槽支路）：匹配 ⇒ **立即 SEC 返回**"},
 {ph:0x0b19f,mn:"lda",md:"z",op:0x04,role:"other",note:"置位段入口（六条入边）"},
 {ph:0x0b1a1,mn:"and",md:"i",op:0xa0},
 {ph:0x0b1a3,mn:"cmp",md:"i",op:0xa0},
 {ph:0x0b1a5,mn:"bne",md:"r",tgt:0x0b1ad,role:"br",id:"B1A5",note:"$0004 bit7&bit5 都置 ⇒ 置 bit0"},
 {ph:0x0b1a7,mn:"lda",md:"i",op:0x01},
 {ph:0x0b1a9,mn:"ora",md:"z",op:0x04,role:"setN"},
 {ph:0x0b1ab,mn:"sta",md:"z",op:0x04,role:"setN",bit:1,note:"置 bit0"},
 {ph:0x0b1ad,mn:"lda",md:"z",op:0x04},
 {ph:0x0b1af,mn:"and",md:"i",op:0x60},
 {ph:0x0b1b1,mn:"cmp",md:"i",op:0x60},
 {ph:0x0b1b3,mn:"bne",md:"r",tgt:0x0b1bb,role:"br",id:"B1B3",note:"$0004 bit6&bit5 都置 ⇒ 置 bit1"},
 {ph:0x0b1b5,mn:"lda",md:"z",op:0x04},
 {ph:0x0b1b7,mn:"ora",md:"i",op:0x02,role:"setN"},
 {ph:0x0b1b9,mn:"sta",md:"z",op:0x04,role:"setN",bit:2,note:"置 bit1（高槽支路）"},
 {ph:0x0b1bb,mn:"lda",md:"z",op:0x04},
 {ph:0x0b1bd,mn:"and",md:"i",op:0x07},
 {ph:0x0b1bf,mn:"beq",md:"r",tgt:0x0b20e,role:"br",id:"B1BF",note:"低 3 位全零 ⇒ C=1；否则落穿 jmp ⇒ C=0"},
 {ph:0x0b1c1,mn:"jmp",md:"a",op:0x0b20c,note:"跳 C=0 出口 stub"},
 {ph:0x0b1c4,mn:"lda",md:"z",op:0x04,note:"低槽支路起点"},
 {ph:0x0b1c6,mn:"and",md:"i",op:0x90},
 {ph:0x0b1c8,mn:"cmp",md:"i",op:0x90},
 {ph:0x0b1ca,mn:"bne",md:"r",tgt:0x0b1e5,role:"br",id:"B1CA",note:"$0004 bit7&bit4 都置 ⇒ 才走 bit2 那条比较"},
 {ph:0x0b1cc,mn:"ldy",md:"z",op:0x1a},
 {ph:0x0b1ce,mn:"lda",md:"B",op:0x03e0},
 {ph:0x0b1d1,mn:"cmp",md:"z",op:0x19},
 {ph:0x0b1d3,mn:"bne",md:"r",tgt:0x0b1df,role:"br",id:"B1D3",note:"闸门 R5：$03e0,$1a!=$19 ⇒ 不比较，直接置位"},
 {ph:0x0b1d5,mn:"lda",md:"B",op:0x03ee},
 {ph:0x0b1d8,mn:"ldx",md:"z",op:0x19},
 {ph:0x0b1da,mn:"cmp",md:"A",op:0x03c1,role:"cmp",id:"C1DA",note:"比较读 R5"},
 {ph:0x0b1dd,mn:"beq",md:"r",tgt:0x0b1e5,role:"br",id:"B1DD",note:"★匹配腿（低槽支路）：匹配 ⇒ **只跳过置位，不返回**"},
 {ph:0x0b1df,mn:"lda",md:"i",op:0x04},
 {ph:0x0b1e1,mn:"ora",md:"z",op:0x04,role:"setN"},
 {ph:0x0b1e3,mn:"sta",md:"z",op:0x04,role:"setN",bit:4,note:"置 bit2"},
 {ph:0x0b1e5,mn:"lda",md:"z",op:0x04,note:"低槽支路的 bit1 段入口（三条入边）"},
 {ph:0x0b1e7,mn:"and",md:"i",op:0x60},
 {ph:0x0b1e9,mn:"cmp",md:"i",op:0x60},
 {ph:0x0b1eb,mn:"bne",md:"r",tgt:0x0b206,role:"br",id:"B1EB",note:"$0004 bit6&bit5 都置 ⇒ 才走第二条比较"},
 {ph:0x0b1ed,mn:"ldy",md:"z",op:0x19},
 {ph:0x0b1ef,mn:"lda",md:"B",op:0x03e0},
 {ph:0x0b1f2,mn:"cmp",md:"z",op:0x1a},
 {ph:0x0b1f4,mn:"bne",md:"r",tgt:0x0b200,role:"br",id:"B1F4",note:"闸门 R6′"},
 {ph:0x0b1f6,mn:"lda",md:"B",op:0x03ee},
 {ph:0x0b1f9,mn:"ldx",md:"z",op:0x1a},
 {ph:0x0b1fb,mn:"cmp",md:"A",op:0x03c1,role:"cmp",id:"C1FB",note:"比较读 R6′"},
 {ph:0x0b1fe,mn:"beq",md:"r",tgt:0x0b206,role:"br",id:"B1FE",note:"★匹配腿：匹配 ⇒ 只跳过置位"},
 {ph:0x0b200,mn:"lda",md:"z",op:0x04},
 {ph:0x0b202,mn:"ora",md:"i",op:0x02,role:"setN"},
 {ph:0x0b204,mn:"sta",md:"z",op:0x04,role:"setN",bit:2,note:"置 bit1（低槽支路）"},
 {ph:0x0b206,mn:"lda",md:"z",op:0x04,note:"低 3 位判零（四条入边）"},
 {ph:0x0b208,mn:"and",md:"i",op:0x07},
 {ph:0x0b20a,mn:"beq",md:"r",tgt:0x0b20e,role:"br",id:"B20A",note:"全零 ⇒ C=1 出口；否则落穿 clc ⇒ C=0"},
 {ph:0x0b147,mn:"clc",md:"m",role:"other",note:"同段共用的 C=0 stub（不属本例程 spans）"},
 {ph:0x0b148,mn:"rts",md:"m",role:"other"},
 {ph:0x0b149,mn:"sec",md:"m",role:"exit"},
 {ph:0x0b14a,mn:"rts",md:"m",role:"exit"},
 {ph:0x0b20c,mn:"clc",md:"m",role:"exit"},
 {ph:0x0b20d,mn:"rts",md:"m",role:"exit"},
 {ph:0x0b20e,mn:"sec",md:"m",role:"exit"},
 {ph:0x0b20f,mn:"rts",md:"m",role:"exit"}];
/* ── 链1 自检（声明名册逐字节＋spans 覆盖＋出口站归属）───────────────── */
const BADSHIFT=MV("--mv-badlist")?1:0;
for(const q of DECL){ const d=decAt(q.ph+BADSHIFT); const why=[];
  if(!d||!(d.len>0)) why.push("解不出指令");
  else{ if(d.mn!==q.mn) why.push("助记符 "+d.mn+"≠"+q.mn);
    if(d.md!==q.md) why.push("形态 "+d.md+"≠"+q.md);
    if(q.op!==undefined){ const got=(q.md==="i")?d.imm:((q.md==="z"||q.md==="X"||q.md==="Y")?d.zp:d.abs);
      if(got!==q.op) why.push("操作数 "+H4(got)+"≠"+H4(q.op)); }
    if(q.tgt!==undefined){ const t=brTarget(q.ph+BADSHIFT); if(t!==q.tgt) why.push("分支目标 "+H4(t)+"≠"+H4(q.tgt)); } }
  if(why.length) throw new Error("字节自检失败 "+H5(q.ph+BADSHIFT)+" 声明 "+q.mn+" "+q.md+"  "+why.join("／")); }
const DECLSET=new Set(DECL.map(q=>q.ph));
const GRT=SS.routineByName.get("hit_target_gate_b14b");
if(!GRT) throw new Error("idiom 里没有 hit_target_gate_b14b");
const GSPAN=GRT.spans||[];
let uncovered=[];
for(const [lo,hi] of GSPAN){ let p=lo; while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; }
  if(!DECLSET.has(p)) uncovered.push(H5(p)+" "+d.text); p+=d.len; } }
if(uncovered.length) throw new Error("名册漏站 "+uncovered.length+" 条："+uncovered.slice(0,6).join(" , "));
/* 声明名册里的 $0004 站（读／写）＝模型与总线恒等的分母 */
const MEMRO={lda:1,ldx:1,ldy:1,cmp:1,adc:1,sbc:1,and:1,ora:1,eor:1,bit:1};
const MEMWO={sta:1,stx:1,sty:1};
const baseOf=(d)=>{ if(d.md==="z"||d.md==="X"||d.md==="Y") return d.zp;
  if(d.md==="a"||d.md==="A"||d.md==="B") return d.abs; return null; };
const declV4=[], declV4W=[];
for(const q of DECL){ const d=decAt(q.ph); if(baseOf(d)!==FLAG) continue;
  if(MEMWO[d.mn]){ declV4W.push(q.ph); declV4.push(q.ph); }
  else if(MEMRO[d.mn]) declV4.push(q.ph); }
const CLRPOST=0x0b151;                     // 入口清位 sta $0b14f 的下一条＝"清位后现场"取样点
const SETSTA=DECL.filter(q=>q.role==="setN"&&q.bit&&MEMWO[decAt(q.ph).mn]);
const POSTMAP={}; for(const q of SETSTA) POSTMAP[H5(q.ph+2)]=H5(q.ph);
POSTMAP[H5(CLRPOST)]=H5(0x0b14f);
/* ── S2 `$0004` 的复用面（全 PRG 已证 spans；不跑机器）────────────────── */
const isInsnStart=new Uint8Array(P.length);
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; } isInsnStart[p]=1; p+=d.len; } }
const s2={inR:new Map(),coincide:0,outside:[],indirect:0,inCount:0,inGate:0};
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; }
    if(baseOf(d)===FLAG&&(MEMRO[d.mn]||MEMWO[d.mn])){ if(isInsnStart[p]){ s2.inCount++;
        s2.inR.set(r.name,(s2.inR.get(r.name)||0)+1); if(r.name===GRT.name) s2.inGate++; } else s2.coincide++; }
    if((d.md==="J"||d.md==="K")&&(MEMRO[d.mn]||MEMWO[d.mn])) s2.indirect++;
    p+=d.len; } }
for(let i=0;i+3<P.length;i++){ if(SS.routineAt(i)) continue; const d=decAt(i);
  if(!d||!(d.len>0)) continue; if(baseOf(d)!==FLAG) continue;
  if(!(MEMRO[d.mn]||MEMWO[d.mn])) continue; s2.outside.push(i); }   // ★图外＝未判定（逐偏移解码＝上界口径）
/* ── S3 调用点（P5b42 口径：phys 副本经 p2log 映射，逻辑址相同≠同一物理体）─ */
const LOGT=0x0b14b, p2log=SS.p2log, GBANK=LOGT>>14;
const copies=[]; for(let ph=0;ph+16<P.length;ph++) if(p2log(ph)===LOGT){
  let same=true; for(let k=0;k<16;k++) if(P[ph+k]!==P[LOGT+k]){ same=false; break; }
  copies.push({ph,same,bank:ph>>14}); }
const BR=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const logTargetsTo=(targetLog)=>{ const list=[];
  for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let p=lo;
    while(p<hi&&p<P.length){ const d=decAt(p); if(!d||!(d.len>0)){ p++; continue; } let t=null;
      if(d.md==="r"&&BR.has(d.mn)) t=brTargetPhys(p)===targetLog?targetLog:null;   /* P5b80：相对分支按物理址判归属；本工具 targetLog 数值即 pair2 的 phys（p2log 歧义名不再当判据） */
      else if((d.mn==="jmp"||d.mn==="jsr")&&d.md==="a") t=d.abs;
      if(t===targetLog) list.push({from:p,mn:d.mn,own:r.name,bank:p>>14,same:(p>>14)===GBANK});
      p+=d.len; } }
  return list; };
const CALLERS=logTargetsTo(LOGT);
const CALLERS_SAMEBANK=CALLERS.filter(c=>c.same);
const BYTESCAN=(()=>{ const out=[]; for(let i=0;i+2<P.length;i++)
  if(P[i]===0x20&&P[i+1]===(LOGT&0xff)&&P[i+2]===(LOGT>>8)&&!isInsnStart[i]) out.push(i);
  return out; })();
const OUTSIDE_JSR_B14B=(()=>{ const out=[]; for(let i=0;i+2<P.length;i++)
  if(P[i]===0x20&&P[i+1]===(LOGT&0xff)&&P[i+2]===(LOGT>>8)&&!SS.routineAt(i)) out.push(i);
  return out; })();
/* 入口清位后现场取样点必须只有落穿一条入边 */
const IN_TO_CLRPOST=logTargetsTo(p2log(CLRPOST)).filter(c=>c.same);
/* 消费侧：$0ad82 的静态入边名册（同 bank）＋落穿前驱 */
const GB2=0x0ad82>>14;
const EDG82=logTargetsTo(0x0ad82).filter(c=>c.bank===GB2&&c.from!==0x0ad82);
const PRED82=decAt(0x0ad80);
/* ── 链3 模型：只吃入口现场，复算整趟路径＋$0004 读写笔数 ────────────────
 * 前提三条（入口 ph$0b14f 把 bit0..2 清零）：判零只看本趟置过的位／写笔＝1+置位数／
 * 高位（bit3..7）不参与判零。三个 --mv-model-* 开关各自故意破坏一条前提，用来证明判据有牙。*/
/* ── P5b81 干预规格与开关（缺省＝完全关闭；关闭时与 P5b79 完全同口径）────────
 * 三条控制写在下钩处：决策点有中断待处理＝放弃这一趟；天然 C==1（$1a>=4）＝不算干预样本；
 * 分支执行后 pc/sp 不落在预期落穿点＝判污染（ivDirty），C12 直接红。*/
const IV=(()=>{ const s=arg("--interv","");
  const o={on:false,all:false,frames:null,inert:MV("--mv-inert"),forge:MV("--mv-forge"),
    norestore:MV("--mv-norestore"),modelLow:MV("--mv-model-hilow"),spec:s};
  if(s===""||s==="off") return o;
  o.on=true;
  if(s==="all"){ o.all=true; }
  else{ const kv=s.split("=");
    if(kv.length!==2||kv[0]!=="frames")
      throw new Error("--interv 只接受 all 或 frames=f1,f2,...（收到「"+s+"」）");
    /* [P5b81 量具自纠] 首版用 NUM=parseInt，"12x" 会被静默截成 12 ⇒ 靶臂打的帧不是规格里写的帧。
     * 帧号必须整项匹配纯十进制或 0x 十六进制，否则启动即抛（runs.sh ① 的三种坏规格之一）。*/
    const list=kv[1].split(",").filter((x)=>x!=="").map((x)=>{ const t=String(x).trim();
      if(!/^(?:0x[0-9a-fA-F]+|[0-9]+)$/.test(t))
        throw new Error("--interv frames 项「"+x+"」不是纯十进制或 0x 十六进制帧号（不许 12x 这种被截断的写法）");
      return NUM(t); });
    if(!list.length) throw new Error("--interv frames= 为空（要么给帧号，要么用 all）");
    o.frames=new Set(list); }
  o.doForge=(!o.inert&&!o.forge)?1:0;
  return o; })();
const MODEL_STALE=MV("--mv-model-stale");
const MODEL_MASK=mvOn("--mv-model-mask")?NUM(arg("--mv-model-mask","0")):0;
const MODEL_NOMATCH=MV("--mv-model-nomatch");
function predict(st,forceHi){
  const p=[]; const push=(id,t)=>{ p.push(id+(t?1:0)); return t; };
  const sets=[]; let lo=0, nR=1;                        // nR＝本趟 $0004 数据读笔数（含 ph$0b14b lda）
  const view=MODEL_MASK?((st.v4&~MODEL_MASK)&0xff):st.v4;
  const mt=(x)=>MODEL_NOMATCH?false:!!x;
  const zeroTest=(l)=>MODEL_STALE?((((st.v4|l)&7)===0)):(((l&7)===0));
  const setSeg=()=>{ nR++;                              // ph$0b19f lda $0004
    if(push("B1A5",(view&0xa0)!==0xa0)===false){ lo|=1; sets.push(0x0b1ab); nR++; }   // ph$0b1a9 ora $0004
    nR++;                                              // ph$0b1ad lda $0004
    if(push("B1B3",(view&0x60)!==0x60)===false){ lo|=2; sets.push(0x0b1b9); nR++; }   // ph$0b1b5 lda $0004
    nR++;                                              // ph$0b1bb lda $0004
    const z=zeroTest(lo); push("B1BF",z);
    return {path:p,lo:lo&7,sets,nR,nW:1+sets.length,exit:z?"E20E":"E20C",c:z?1:0,seg:"置位段"}; };
  if(st.s1a<4&&!forceHi){ push("B155",true); nR++;                // ph$0b1c4 lda $0004
    if(push("B1CA",(view&0x90)!==0x90)===false){        // 落穿＝bit7&bit4 都置 ⇒ 才走 bit2 那条比较
      if(push("B1D3",st.e3e0_1a!==st.s19)){ lo|=4; sets.push(0x0b1e3); nR++; }         // 闸门不放行⇒置 bit2
      else if(push("B1DD",mt(st.e3ee_1a===st.c3c1_19))===false){ lo|=4; sets.push(0x0b1e3); nR++; } }
    nR++;                                              // ph$0b1e5 lda $0004
    if(push("B1EB",(view&0x60)!==0x60)===false){
      if(push("B1F4",st.e3e0_19!==st.s1a)){ lo|=2; sets.push(0x0b204); nR++; }
      else if(push("B1FE",mt(st.e3ee_19===st.c3c1_1a))===false){ lo|=2; sets.push(0x0b204); nR++; } }
    nR++;                                              // ph$0b206 lda $0004
    const z=zeroTest(lo); push("B20A",z);
    return {path:p,lo:lo&7,sets,nR,nW:1+sets.length,exit:z?"E20E":"E20C",c:z?1:0,seg:"低槽段"}; }
  push("B155",false);
  const i43=st.i43&0x7f;
  if(push("B15F",i43===0x6f)) return setSeg();
  if(push("B163",i43===0x66)) return setSeg();
  const t=st.t044a&0x7f;
  if(push("B16C",t===st.s19)) return {path:p,lo:0,sets:[],nR,nW:1,exit:"E149",c:1,early:"leg1"};
  if(push("B177",st.tabY!==st.tabX)===false)
    if(push("B17B",st.tabY===2)) return {path:p,lo:0,sets:[],nR,nW:1,exit:"E149",c:1,early:"leg2"};
  if(push("B180",(st.v34&0x80)===0)) return setSeg();
  if(push("B182",(st.v34&0x40)!==0)) return setSeg();
  if(push("B186",st.s19>=2)===false)
    if(push("B18A",t<2)) return {path:p,lo:0,sets:[],nR,nW:1,exit:"E149",c:1,early:"leg3"};
  if(push("B193",st.e3e0_19!==st.s1a)) return setSeg();
  if(push("B19D",mt(st.e3ee_19===st.c3c1_1a))) return {path:p,lo:0,sets:[],nR,nW:1,exit:"E20E",c:1,match:true,seg:"匹配腿"};
  return setSeg(); }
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
/* ── 钩子与括号 ───────────────────────────────────────────────────────────
 * ★帧归属口径：一趟括号按**调用点 jsr 所在帧**归属（cf），括号内事件的 f 是各自真实帧——
 *   跨过帧尾挂起的括号不会因两个半截落在相邻两帧而错配（延续 v3 的 RTS 帧归属教训）。*/
const events=[], EV=(o)=>{ if(events.length<800000) events.push(o); };
let seq=0, frame=0, lastCall=-1;
const hooksAt={}, installed=new Set(), missing=[];
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ const cur0=cpu.compiled[ph]; if(!cur0){ missing.push(H5(ph)); return; }
  if(installed.has(ph)) return; installed.add(ph); let cur=cur0;
  for(const f of (hooksAt[ph]||[])){ const o=cur; cur=(c)=>f(c,o); } cpu.compiled[ph]=cur; };
const exec={}, execWin={}, firstWin={}, evtEnt={};
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const touch=(ph)=>{ const k=H5(ph); bump(exec,k); if(inWin(frame)){ bump(execWin,k);
  if(firstWin[k]===undefined) firstWin[k]=frame; } };
const stack=[]; const top=()=>stack.length?stack[stack.length-1]:null;
const calls=[], badPath=[], badCmp=[];
const suspCnt={n:0,nest:0};
const sumAll={R:0,W:0}, sumByPost={};
const own=(bk)=>inWin(bk.cf);
const snapAtEntry=(c)=>{ const s19=mem(0x19), s1a=mem(0x1a), t=mem(0x44a+s1a);
  return {v4:mem(FLAG),s19,s1a,i43:mem(0x43+s1a),t044a:t,
    tabY:safeRead(0x0ad93+(t&0x7f)),tabX:safeRead(0x0ad93+s19),v34:mem(0x34),
    e3e0_19:mem(0x03e0+s19),e3e0_1a:mem(0x03e0+s1a),e3ee_19:mem(0x03ee+s19),e3ee_1a:mem(0x03ee+s1a),
    c3c1_19:mem(0x03c1+s19),c3c1_1a:mem(0x03c1+s1a),v4post:null,
    ret:((m[0x100+((c.sp+2)&0xff)]<<8)|m[0x100+((c.sp+1)&0xff)]),a:c.a,x:c.x,y:c.y,sp:c.sp}; };
function closeCall(bk,eid,rtsPh,C){ const mdl=predict(bk.st,IV.modelLow?0:(bk.forceHi?1:0));
  sumAll.R+=bk.nR; sumAll.W+=bk.nW; for(const k of Object.keys(bk.byPost)) bump(sumByPost,k);
  const obsOk=(bk.obs.join(",")===mdl.path.join(","));
  const exitOk=(eid===mdl.exit&&C===mdl.c);
  const setsOk=(bk.setsObs.join(",")===mdl.sets.join(","));
  const rec={f:bk.f,cf:bk.cf,s:bk.s,seg:mdl.seg||null,s19:bk.st.s19,s1a:bk.st.s1a,i43:bk.st.i43,
    v4:bk.st.v4,v4post:bk.v4post,clr:bk.clr,ret:bk.st.ret,obs:bk.obs,mdl:mdl.path,
    obsOk,exitOk,setsOk,exit:eid,exitC:C,mdlExit:mdl.exit,mdlC:mdl.c,
    setsObs:bk.setsObs.map(H5),setsMdl:mdl.sets.map(H5),loMdl:mdl.lo,early:mdl.early||null,match:!!mdl.match,
    nRMdl:mdl.nR,nWMdl:mdl.nW,nRBus:bk.nR,nWBus:bk.nW,sus:bk.sus};
  if(bk.forceHi){ rec.forceHi=1; rec.iv=bk.iv;
    const lw=predict(bk.st,0);
    rec.low={path:lw.path,seg:lw.seg||null,early:lw.early||null,exit:lw.exit,c:lw.c,lo:lw.lo,
      nR:lw.nR,nW:lw.nW,sets:lw.sets.map(H5),match:!!lw.match}; }
  bcsQ.push(own(bk)?rec:null);
  if(!own(bk)) return;
  calls.push(rec); bump(exitWin,eid);
  EV({t:"exit",s:bk.s,f:frame,cf:bk.cf,id:eid,ph:H5(rtsPh),c:C,nR:bk.nR,nW:bk.nW,byPost:bk.byPost,
    v4post:bk.v4post,clr:bk.clr,lo:mdl.lo});
  if(!obsOk&&badPath.length<6) badPath.push({f:bk.f,s:bk.s,s19:bk.st.s19,s1a:bk.st.s1a,
    obs:bk.obs.join(" "),mdl:mdl.path.join(" ")}); }
hookAt(GLO,(c,orig)=>{ const st=snapAtEntry(c);
  if(top()&&top().open) suspCnt.nest++;
  const bk={f:frame,cf:(lastCall>=0?lastCall:frame),s:++seq,st,obs:[],setsObs:[],nR:0,nW:0,clr:0,
    byPost:{},open:true,sus:0,exit:null,exitC:null,v4post:null};
  stack.push(bk); bump(evtEnt,"all"); if(own(bk)){ bump(evtEnt,"win");
    EV({t:"ent",s:bk.s,f:frame,cf:bk.cf,v4:st.v4,s19:st.s19,s1a:st.s1a,i43:st.i43,t044a:st.t044a,
      tabX:st.tabX,tabY:st.tabY,v34:st.v34,e3e0_19:st.e3e0_19,e3e0_1a:st.e3e0_1a,
      e3ee_19:st.e3ee_19,e3ee_1a:st.e3ee_1a,c3c1_19:st.c3c1_19,c3c1_1a:st.c3c1_1a,ret:st.ret}); }
  orig(c);
  if(bk.open&&(c.pendingNmi||c.pendingIrq||(c.blockStop&&c.blockStop()))){ bk.sus++; suspCnt.n++; } });
const takenOf=(ph,status)=>{ const mn=decAt(ph).mn, Z=(status&2)!==0, N=(status&128)!==0, V=(status&64)!==0, C=(status&1)!==0;
  const t={"bpl":!N,"bmi":N,"bvc":!V,"bvs":V,"bcc":!C,"bcs":C,"bne":!Z,"beq":Z}[mn];
  if(t===undefined) throw new Error("非分支站点 "+H5(ph)+" "+mn); return t; };
const BRQ=DECL.filter(q=>q.role==="br");
const dropBr=new Set(mvOn("--mv-dropbr")?[H5(NUM(arg("--mv-dropbr","0")))]:[]);
const dropExit=new Set(mvOn("--mv-dropexit")?[H5(NUM(arg("--mv-dropexit","0")))]:[]);
const brWin={}, exitWin={}, exitOutside={}, cmpWin={}, setWin={}, drvWin={};
const bcsQ=[], bcsPair=[];
for(const q of BRQ){ const k=H5(q.ph);
  hookAt(q.ph,(c,orig)=>{ orig(c); touch(q.ph);
    let t=takenOf(q.ph,c.status); if(MV("--mv-inverttaken")) t=!t;
    const w=(brWin[k]=brWin[k]||{t:0,n:0}); if(inWin(frame)){ if(t) w.t++; else w.n++; }
    const bk=top(); if(!bk||!bk.open||!own(bk)) return;
    if(dropBr.has(k)) return;                          // 变异：整条分支对模型与事件流同时失明
    bk.obs.push(q.id+(t?1:0));
    EV({t:"br",id:q.id,s:bk.s,f:frame,ph:k,mn:decAt(q.ph).mn,taken:t?1:0,
      z:(c.status&2)?1:0,n:(c.status&128)?1:0,v:(c.status&64)?1:0,c:c.status&1}); }); }
/* 比较现场（R5/R6/R6′）：既喂证人，也用来验「入口快照＝执行现场」 */
for(const q of DECL.filter(x=>x.role==="cmp")){ const d=decAt(q.ph); const k=H5(q.ph);
  hookAt(q.ph,(c,orig)=>{ const ea=(d.abs+c.x)&0xffff, val=mem(ea), yy=c.y;
    orig(c); touch(q.ph); const bk=top(); if(!bk||!bk.open||!own(bk)) return;
    bump(cmpWin,q.id);
    const want=(q.id==="C19A")?{e:bk.st.e3ee_19,c2:bk.st.c3c1_1a,e0:bk.st.e3e0_19}
      :(q.id==="C1DA")?{e:bk.st.e3ee_1a,c2:bk.st.c3c1_19,e0:bk.st.e3e0_1a}
      :{e:bk.st.e3ee_19,c2:bk.st.c3c1_1a,e0:bk.st.e3e0_19};
    const bad=[]; if(c.a!==want.e) bad.push("A "+c.a+"≠入口 $03ee "+want.e);
    if(val!==want.c2) bad.push("被比较值 "+val+"≠入口 $03c1 "+want.c2);
    if(mem((0x03e0+yy)&0x7ff)!==want.e0) bad.push("闸门值中途被改");
    if(bad.length&&badCmp.length<6) badCmp.push("f"+frame+" "+q.id+" "+bad.join("／"));
    EV({t:"cmp",id:q.id,s:bk.s,f:frame,ph:k,idx:c.x,val,a:c.a,y:yy,
      v3ee:mem((0x03ee+yy)&0x7ff),v3e0:mem((0x03e0+yy)&0x7ff),s19:mem(0x19),s1a:mem(0x1a)}); }); }
/* $0004 写站（STA 的 pre/post 现场）＋入口清位后现场 */
for(const q of SETSTA){ const k=H5(q.ph);
  hookAt(q.ph,(c,orig)=>{ const pre=mem(FLAG); orig(c); const post=mem(FLAG);
    touch(q.ph); const bk=top(); if(!bk||!bk.open||!own(bk)) return;
    bump(setWin,k); bk.setsObs.push(q.ph);
    EV({t:"set",s:bk.s,f:frame,ph:k,bit:q.bit,pre,post}); }); }
hookAt(CLRPOST,(c,orig)=>{ orig(c); touch(CLRPOST); const bk=top();
  if(bk&&bk.open){ bk.v4post=mem(FLAG); bk.clr++;
    if(own(bk)) EV({t:"clr",s:bk.s,f:frame,ph:H5(CLRPOST),post:bk.v4post}); } });
/* 出口三腿：只在括号内归属本例程（两个 stub 与早退 SEC 都在别的例程 spans 内） */
for(const e of EXITS){ const k=H5(e.rts);
  hookAt(e.rts,(c,orig)=>{ orig(c); touch(e.rts); const C=(c.status&1)?1:0;
    if(dropExit.has(k)) return;                       // 变异：出口站对钩失明＝括号永不闭合
    const bk=top();
    if(bk&&bk.open){ bk.open=false; bk.exit=e.id; bk.exitC=C; stack.pop(); closeCall(bk,e.id,e.rts,C); }
    else if(inWin(frame)) bump(exitOutside,e.id); }); }  // 括号外＝stub 被别的代码复用
/* 调用点与消费侧 */
hookAt(CALLSITE,(c,orig)=>{ orig(c); lastCall=frame; touch(CALLSITE); });
const DRVBR=[...new Set(EDG82.map((e)=>e.from).concat([0x0ad80,0x0ad76]))];
for(const ph of DRVBR){ if(ph===CALLBCS) continue; const k=H5(ph);
  hookAt(ph,(c,orig)=>{ orig(c); touch(ph); const t=takenOf(ph,c.status);
    const w=(drvWin[k]=drvWin[k]||{t:0,n:0}); if(inWin(frame)){ if(t) w.t++; else w.n++; }
    if(inWin(frame)) EV({t:"drv",s:++seq,f:frame,ph:k,mn:decAt(ph).mn,taken:t?1:0}); }); }
for(const ph of [0x0ad70,0x0ad73,0x0ad78,0x0ad7b,0x0ad7d,0x0ad82]) hookAt(ph,(c,orig)=>{ orig(c); touch(ph);
  if(inWin(frame)) EV({t:"arr",s:-1,f:frame,ph:H5(ph)}); });   // 到达事件＝给证人复算 C10/C11 用（不经站点钩的计数通道）
hookAt(CALLBCS,(c,orig)=>{ const C=(c.status&1)?1:0, tk=takenOf(CALLBCS,c.status); orig(c); touch(CALLBCS);
  const w=(drvWin[H5(CALLBCS)]=drvWin[H5(CALLBCS)]||{t:0,n:0}); if(inWin(frame)){ if(tk) w.t++; else w.n++; }
  if(MV("--mv-dropcall")) return;                     // 变异：消费侧对配对与事件流同时失明
  const q=(bcsQ.length===0)?undefined:bcsQ.shift();
  const tag=(q===undefined)?-2:(q===null?-1:q.s);
  bcsPair.push({s:tag,c:C,taken:tk?1:0,f:frame});
  if(tag>=0||inWin(frame)) EV({t:"bcs",s:tag,f:frame,ph:H5(CALLBCS),c:C,taken:tk?1:0}); });  // 有括号可配＝无条件发（括号的帧口径与 bcs 的帧口径可以差一帧）
/* ── [P5b81] 定点干预钩：ph$0b155 `bcc $0b1c4` 决策前翻 C ────────────────────
 * 注册在全部站点钩之后＝包装序最外层（hookAt 的注册序＝包装序），于是：
 *   本钩先翻位 → 内层 B155 观察者在 orig 之后读到的就是**机器实际方向**（P5b76 口径①）
 *   → 本钩把 c.c 还原 ⇒ 分支之后的指令看到的就是真实现场的标志位。
 * 干预只写一个字段 c.c（不是整字节 status）⇒ 其余六个标志位逐位不动。*/
const B155PH=0x0b155, FALL155=0x0b157;      // FALL155＝bcc 不跳时的落穿下一条
const ivList=[], ivSkipped={pend:0,natural:0,outwin:0,nobr:0,noframe:0};
let ivDirty=0;
if(IV.on){ hookAt(B155PH,(c,orig)=>{
  if(IV.inert) return orig(c);                             // 惰性档：装钩、不动机器、不发事件
  if(!(IV.all||IV.frames.has(frame))){ ivSkipped.noframe++; return orig(c); }
  const bk=top(); if(!bk||!bk.open){ ivSkipped.nobr++; return orig(c); }
  if(!own(bk)){ ivSkipped.outwin++; return orig(c); }
  if(c.c!==0){ ivSkipped.natural++; return orig(c); }       // 天然高段＝对照组，不是干预样本
  if(c.pendingNmi||c.pendingIrq||(c.blockStop&&c.blockStop())){ ivSkipped.pend++; return orig(c); }
  const preC=c.c, preSp=c.sp, preStatus=c.status;           // 决策前现场（此刻尚未写任何东西）
  if(IV.doForge) c.c=1;                                     // ★唯一的写入：C 0→1
  orig(c);                                                  // 分支真正执行（内层钩记机器实际方向）
  const forgedC=c.c, postStatus=c.status;
  const dirty=(c.pc!==FALL155||c.sp!==preSp)?1:0;           // 窗口内进了中断＝污染这一趟
  if(dirty) ivDirty++;
  if(!IV.norestore) c.c=preC;
  const restStatus=c.status;                                // [P5b81] 还原后现场（应与决策前逐位相同）；还原＝翻位只影响这一条分支
  const rec={t:"iv",s:bk.s,f:frame,cf:bk.cf,ph:H5(B155PH),mn:"bcc",
    s1a:bk.st.s1a,s19:bk.st.s19,i43:bk.st.i43,v4:bk.st.v4,
    preC,postC:forgedC,restC:c.c,preStatus,postStatus,restStatus,dirty,
    forged:IV.doForge,restored:IV.norestore?0:1};
  ivList.push(rec); bk.forceHi=1; bk.iv=rec; EV(rec); }); }
/* 总线观察者：$0004（与站点钩互不 import 的第二条通道） */
const busW={n:0,inCall:0,outside:0,byPostAll:{},byPostIn:{}}, busR={n:0,inCall:0,outside:0};
const busS={W:0,R:0};
if(!MV("--mv-nobus")){
  const ow=bus.write.bind(bus);
  bus.write=function(a,v){ if(a===FLAG){ busW.n++; const ph=cpu.physOf(cpu.pc);
      const key=(ph>=0)?H5(ph):("pc$"+H4(cpu.pc)); bump(busW.byPostAll,key);
      const bk=top(); if(bk&&bk.open&&own(bk)){ busW.inCall++; bk.nW++; bump(bk.byPost,key);
        bump(busW.byPostIn,key); if(bk.sus) busS.W++; } else busW.outside++; }
    return ow(a,v); };
  const or=bus.read.bind(bus);
  bus.read=function(a,cv){ if(a===FLAG){ busR.n++; const bk=top();
      if(bk&&bk.open&&own(bk)){ busR.inCall++; bk.nR++; if(bk.sus) busS.R++; } else busR.outside++; }
    return or(a,cv); }; }
for(const ph of Object.keys(hooksAt).map(Number)) install(ph);
if(missing.length) throw new Error("钩点没有编译档（站点不在生成表里＝先核对反汇编）："+missing.join(" "));
/* ── 主循环 ───────────────────────────────────────────────────────────── */
for(let f=0;f<TOTAL;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk){ for(const kv of pk) m[kv[0]]=kv[1]; }
  ours.frame(); }
const winEv=events;
/* ── 判据 ─────────────────────────────────────────────────────────────── */
const FAIL=[], OBS=[];
const LBL=MV("--mv-label")?"〔措辞变异〕":"";
const ck=(id,ok,msg,empty)=>{ if(empty){ OBS.push(id+"（样本 0＝归属结论：本带没走到）"); return; }
  if(!ok) FAIL.push(id); console.log((ok?"PASS ":"FAIL ")+id+"  "+msg); };
const L=(s)=>console.log(s);
const sum=(arr)=>arr.reduce((a,b)=>a+b,0);
const histOf=(list,pfx)=>{ const h={}; for(const v of list){ const k=(pfx||"k")+String(v); h[k]=(h[k]||0)+1; } return h; };
const orphanBcs=bcsPair.filter((b)=>b.s===-2).length;
L(`band=${bi} tape=${TAPE} window=${WINDOW} frames=${TOTAL} from=${S0}`);
/* C1 名册 */
const EXITOWN=EXITS.map((e)=>({id:e.id,ph:H5(e.rts),own:(SS.routineAt(e.rts)||{}).name||"?"}));
const CROSS=EXITOWN.filter((e)=>e.own===GRT.name);
L("[S1] 链1 静态名册：逐字节自检（不符＝启动即抛）＋spans 覆盖＋出口站归属");
L(`     声明 ${DECL.length} 条＝分支 ${BRQ.length}／比较读 3／$0004 写站 ${SETSTA.length}／清位 1／出口 6；spans ${JSON.stringify(GSPAN)} 漏站 0`);
for(const e of EXITOWN) L("     出口 "+e.id+" 的 RTS 在 "+e.ph+" 归属 "+e.own+(e.own===GRT.name?"（本例程 spans 内）":"（★跨例程＝只能靠括号归属）"));
ck("C1 名册逐字节自检＋spans 无漏站＋出口站全部跨例程（＝出口归属必须靠括号）",
  CROSS.length===0,`出口三腿宿主 ${EXITOWN.map((e)=>e.own).join("／")}；$0004 站 读 ${declV4.length-declV4W.length}＋写 ${declV4W.length}`);
/* C2 复用面 */
const inRList=[...s2.inR.entries()].sort((a,b)=>b[1]-a[1]);
L("[S2] `$0004` 的复用面（全 PRG 已证 spans）——这是「低 3 位＝调用内累加器」说法的地基");
L(`     已证 spans 内 $0004 站共 ${s2.inCount} 条，分布在 ${s2.inR.size} 条例程；本例程 spans 内 ${s2.inGate} 条；操作数巧合 ${s2.coincide}；图外未判定（上界）${s2.outside.length}；间接形态盲区 ${s2.indirect}`);
L("     例程分布 top12："+inRList.slice(0,12).map(([k,v])=>k+":"+v).join("  "));
ck("C2 本例程 spans 内 $0004 站全部在名册内（漏一条＝模型分母不完整）",
  s2.inGate===declV4.length,`spans 内 ${s2.inGate} vs 名册 ${declV4.length}；同名复用面跨 ${s2.inR.size} 条例程＝不许说「标志位跨例程持久」`);
/* C3 调用点 */
/* JSR 压栈压的是 PC-1＝ph$0ad6d（RTS 再 +1 回到 ph$0ad6e）⇒ 判据取 $0ad6d */
const badRet=calls.filter((c)=>c.ret!==((CALLSITE+2)&0xffff));
L("[S3] 调用点（P5b42 口径：phys 副本经 p2log 映射，逻辑址相同≠同一物理体）");
L(`     同 bank 指向 log$b14b 的 JSR/JMP：${CALLERS_SAMEBANK.map((c)=>H5(c.from)+" "+c.mn+"@"+c.own).join("／")||"（无）"}`);
L(`     异 bank 同逻辑址调用（运行期落到各自 bank 的副本＝不算本体调用点）：${CALLERS.filter((c)=>!c.same).map((c)=>H5(c.from)+"@"+c.own).join("／")||"（无）"}`);
L(`     p2log 同名物理候选 ${copies.length} 份（前 16 字节与本体一致 ${copies.filter((c)=>c.same).length}；全文一致 1 份＝只有本体 ⇒ 不是副本，见 p5b80_jsr_b14b.md）；已证 spans 外 jsr $b14b 字节命中 ${OUTSIDE_JSR_B14B.length} 处＝未判定；非指令起点巧合 ${BYTESCAN.length}`);
L(`     清位后现场取样点 ${H5(CLRPOST)} 的静态入边：${IN_TO_CLRPOST.map((c)=>H5(c.from)).join("／")||"（无＝只有 ph$0b14f 落穿）"}`);
ck("C3a 静态调用点唯一：同 bank 指向 log$b14b 只有 ph$0ad6b",
  CALLERS_SAMEBANK.length===1&&CALLERS_SAMEBANK[0].from===CALLSITE,
  `实得 ${CALLERS_SAMEBANK.length} 条：${CALLERS_SAMEBANK.map((c)=>H5(c.from)).join("／")||"（无）"}`);
ck("C3b 动态调用点唯一：每趟栈上返回址≡$0ad6d（jsr 压 PC-1）",badRet.length===0,
  `${calls.length} 趟中返回址不符 ${badRet.length} 趟`,calls.length===0);
/* C4 括号闭合 */
const entWin=evtEnt.win||0, leaked=entWin-calls.length;
ck("C4 括号闭合：入口≡调用点执行≡出口收口（未闭合必须 0）",
  leaked===0&&(execWin[H5(CALLSITE)]||0)===entWin,
  `入口 ${entWin}／调用点执行 ${execWin[H5(CALLSITE)]||0}／收口 ${calls.length}／未闭合 ${leaked}`
  +`；出口分布 ${JSON.stringify(exitWin)}；stub 在括号外执行 ${JSON.stringify(exitOutside)}；嵌套入口 ${suspCnt.nest}`,
  entWin===0&&(execWin[H5(CALLSITE)]||0)===0);
/* C5 逐笔路径模型 */
const badPathN=calls.filter((c)=>!c.obsOk), cmpTot=sum(Object.values(cmpWin));
ck("C5 逐笔路径模型：观测分支走向序列≡模型序列（不是只比总数）",badPathN.length===0,
  `${calls.length} 趟逐笔比对不符 ${badPathN.length}（最多贴 3 例：${badPath.slice(0,3).map((b)=>"f"+b.f+" 观测["+b.obs+"]≠模型["+b.mdl+"]").join(" ")||"无"}）`,
  calls.length===0);
ck("C5b 比较现场≡入口快照（一趟之内 $03c1/$03ee/$03e0 没被人改）",badCmp.length===0,
  `比较读 ${cmpTot} 笔，现场与入口快照不符 ${badCmp.length}（${badCmp.slice(0,3).join(" ／ ")||"无"}）`,cmpTot===0);
/* C6 出口 C ≡ 消费侧 */
let badC=0,noPair=0;
const byS=new Map(bcsPair.filter((b)=>b.s>=0).map((b)=>[b.s,b]));
for(const c of calls){ const b=byS.get(c.s); if(!b){ noPair++; continue; }
  if(b.c!==c.exitC||b.taken!==(c.exitC===1?1:0)) badC++; }
ck("C6 出口 C≡调用点 bcs 走向（按调用序逐笔配对，含跳与不跳）",badC===0&&noPair===0&&bcsQ.length===0&&orphanBcs===0,
  `配对 ${byS.size} 笔；C 不符 ${badC}／收口后等不到 bcs ${noPair}／bcs 队列残留 ${bcsQ.length}／无括号可配的 bcs ${orphanBcs} 笔`,
  calls.length===0&&bcsPair.length===0);
/* C7 入口清位 */
const badClr=calls.filter((c)=>c.clr!==1||c.v4post===null||((c.v4post&7)!==0));
ck("C7 入口清位恒等：每趟恰好一次且清位后低 3 位全零",badClr.length===0,
  `${calls.length} 趟中违例 ${badClr.length}（取样点 ${H5(CLRPOST)} 站内执行 ${execWin[H5(CLRPOST)]||0} 次）`,calls.length===0);
/* C8 置位集合 */
const badSets=calls.filter((c)=>!c.setsOk);
ck("C8 置位集合恒等：本趟实际 STA $0004 站序列≡模型置位序列",badSets.length===0,
  `${calls.length} 趟中不符 ${badSets.length}；站命中直方 ${JSON.stringify(setWin)}`,calls.length===0);
/* C9 总线⇄模型 */
const clean=calls.filter((c)=>c.sus===0);
const badRW=clean.filter((c)=>c.nRBus!==c.nRMdl||c.nWBus!==c.nWMdl);
const unattr=Object.keys(sumByPost).filter((k)=>!POSTMAP[k]);
const unattrN=sum(unattr.map((k)=>sumByPost[k]));
ck("C9 总线 $0004 逐笔≡模型读写笔数＋写手 post-PC 全部可归属",
  (!MV("--mv-nobus"))&&badRW.length===0&&unattr.length===0&&sumAll.W===busW.inCall&&sumAll.R===busR.inCall,
  `窗口内总线 读 ${busR.inCall}／写 ${busW.inCall}；Σ括号内 读 ${sumAll.R}／写 ${sumAll.W}；括号外 读 ${busR.outside}／写 ${busW.outside}`
  +`；干净括号 ${clean.length} 趟读写不符 ${badRW.length}；挂起括号 ${suspCnt.n} 趟（读 ${busS.R}／写 ${busS.W} 单列）`
  +`；写手 post-PC ${JSON.stringify(busW.byPostIn)}→未归属 ${unattrN}`
  +(MV("--mv-nobus")?"〔摘：总线观察者关闭＝判据必须红〕":""),calls.length===0);
/* C10/C11 消费侧闭包 */
let want82=0; const e82=[];
for(const e of EDG82){ const w=drvWin[H5(e.from)]; want82+=w?w.t:0;
  e82.push(H5(e.from)+" "+e.mn+"@"+e.own+" taken "+(w?w.t:"?")); }
const bpl80=drvWin[H5(0x0ad80)]||{t:0,n:0};
want82+=bpl80.n;
L("[S10] 消费侧（object_scan_driver）静态入边名册→计数恒等");
for(const s of e82) L("     入边 "+s);
L(`     落穿前驱 ${H5(0x0ad80)} ${PRED82.mn}：跳 ${bpl80.t}／不跳 ${bpl80.n}`);
ck("C10 $0ad82 到达≡Σ静态入边 taken＋$0ad80 落穿",execWin[H5(0x0ad82)]===want82,
  `到达 ${execWin[H5(0x0ad82)]||0} vs 预测 ${want82}（同 bank 入边 ${EDG82.length} 条＋落穿 1 条）`,
  (execWin[H5(0x0ad82)]||0)===0&&want82===0);
{ const n70=execWin[H5(0x0ad70)]||0,n73=execWin[H5(0x0ad73)]||0,n78=execWin[H5(0x0ad78)]||0,
    n7b=execWin[H5(0x0ad7b)]||0,n7d=execWin[H5(0x0ad7d)]||0,n80=execWin[H5(0x0ad80)]||0;
  const bcsC=drvWin[H5(CALLBCS)]||{t:0,n:0}, bcs76=drvWin[H5(0x0ad76)]||{t:0,n:0};
  const bad=[];
  if(n70!==bcsC.n) bad.push("$0ad70 "+n70+"≠bcs 不跳 "+bcsC.n);
  if(n70!==n73) bad.push("$0ad73 "+n73+"≠落穿 "+n70);
  if(n78!==n73-bcs76.t) bad.push("$0ad78 "+n78+"≠"+n73+"−bcs$0ad76 taken "+bcs76.t);
  if(n7b!==n78) bad.push("$0ad7b "+n7b+"≠jsr $adc6 返回 "+n78);
  if(n7d!==n7b) bad.push("$0ad7d "+n7d+"≠落穿 "+n7b);
  if(n80!==n7d) bad.push("$0ad80 "+n80+"≠落穿 "+n7d);
  ck("C11 C=0 链落穿恒等（bcs 不跳→$ad9b→$b210→$adc6→lda $43,Y→bpl 逐站对齐）",bad.length===0,
    `bcs 不跳 ${bcsC.n}／$0ad70 ${n70}／$0ad73 ${n73}／$0ad78 ${n78}／$0ad7b ${n7b}／$0ad7d ${n7d}／$0ad80 ${n80}`
    +(bad.length?"　违例 "+"／".join(bad):""),(n70===0&&bcsC.n===0)); }
/* [P5b81] 强制趟集合（IV 关闭时恒空＝四件产物与 P5b79 逐字节同） */
const forcedRecs=calls.filter((c)=>c.forceHi===1);
const concatSets=(rs)=>{ const out=[]; for(const r of rs){ for(const k of (r.setsObs||[])) out.push(k); } return out; };
const c12Bad=[];
if(IV.on&&!IV.inert){
  const byS2=new Map(forcedRecs.map((c)=>[c.s,c]));
  if(ivList.length!==forcedRecs.length)
    c12Bad.push("iv 事件 "+ivList.length+"≠强制趟 "+forcedRecs.length);
  for(const r of ivList){ const c=byS2.get(r.s);
    if(!c){ c12Bad.push("s"+r.s+" 有 iv 事件却没有收口括号"); continue; }
    const o0=(c.obs||[])[0];
    if(o0!=="B1550") c12Bad.push("s"+r.s+" 观测首笔 "+String(o0)+"≠B1550＝机器其实没落穿高段");
    if(!c.obsOk) c12Bad.push("s"+r.s+" 高段模型路径与观测不符");
    if(!c.exitOk) c12Bad.push("s"+r.s+" 出口／C 与高段模型不符");
    if(!c.setsOk) c12Bad.push("s"+r.s+" 置位站序列与高段模型不符");
    if(["E149","E20C","E20E"].indexOf(c.exit)<0) c12Bad.push("s"+r.s+" 出口 "+c.exit+" 不在高段三出口内");
    if(c.low&&String(c.low.path)===String(c.obs)&&c.low.exit===c.exit&&c.low.c===c.exitC
       &&String(c.low.sets)===String(c.setsObs))
      c12Bad.push("s"+r.s+" 高段读数与低段反证逐字段全同＝干预没有后果，读数不能归因"); }
  ck("C12 定点干预自证：iv 事件≡强制趟≡高段出口，且每趟观测首笔＝B1550＋路径／出口／置位逐笔≡高段模型",
    c12Bad.length===0&&ivDirty===0,
    `强制 ${forcedRecs.length} 趟／iv 事件 ${ivList.length}／窗口污染 ${ivDirty}／放弃（中断待处理 ${ivSkipped.pend}／窗口外 ${ivSkipped.outwin}／天然高段 ${ivSkipped.natural}／规格外帧 ${ivSkipped.noframe}）；违例 ${c12Bad.length}（${c12Bad.slice(0,3).join(" ／ ")||"无"}）`,
    forcedRecs.length===0);
  L("[S13] 定点干预读数（★强制＝翻 C 让 bcc 不跳；还原后其余代码只看真实现场）"+LBL);
  L("     规格 「"+IV.spec+"」 开关 inert="+IV.inert+" forge="+IV.forge+" norestore="+IV.norestore+" model-hilow="+IV.modelLow);
  L("     强制趟 "+forcedRecs.length+"／iv 事件 "+ivList.length+"／窗口污染 "+ivDirty+"（orig 之后 pc/sp 不在落穿点）");
  L("     强制趟出口分布："+JSON.stringify(histOf(forcedRecs.map((c)=>c.exit+"/"+c.exitC))));
  L("     强制趟段落分布："+JSON.stringify(histOf(forcedRecs.map((c)=>String(c.seg))))
    +"  早退腿："+JSON.stringify(histOf(forcedRecs.filter((c)=>c.early).map((c)=>c.early))));
  L("     强制趟置位站命中："+JSON.stringify(histOf(concatSets(forcedRecs),"s"))
    +"　★bit0 站 ph$0b1ab 命中 "+concatSets(forcedRecs).filter((k)=>k==="ph$0b1ab").length+" 趟");
  L("     ★高槽匹配腿 B19D：命中（obs 含 B19D1）"+forcedRecs.filter((c)=>c.match).length
    +" 趟／走到过 B19D 这一判（obs 含 B19D0 或 B19D1）"
    +forcedRecs.filter((c)=>(c.obs||[]).some((x)=>x==="B19D0"||x==="B19D1")).length+" 趟");
  L("     强制趟 $1a 分布："+JSON.stringify(histOf(forcedRecs.map((c)=>c.s1a),"a"))
    +"  $43,x 分布："+JSON.stringify(histOf(forcedRecs.map((c)=>c.i43),"i")));
  L("     反证（同一入口现场若不翻位、低段模型会怎么走）出口分布："+JSON.stringify(histOf(forcedRecs.map((c)=>c.low?c.low.exit+"/"+c.low.c:"?"))));
  L("     两模型出口或 C 不同的强制趟 "+forcedRecs.filter((c)=>c.low&&(c.low.exit!==c.exit||c.low.c!==c.exitC)).length
    +"／置位集合不同的 "+forcedRecs.filter((c)=>c.low&&String(c.low.sets)!==String(c.setsObs)).length
    +"／读写笔数不同的 "+forcedRecs.filter((c)=>c.low&&(c.low.nR!==c.nRMdl||c.low.nW!==c.nWMdl)).length+" 趟");
  L("     翻位现场 preC→postC→restC 直方："+JSON.stringify(histOf(ivList.map((r)=>r.preC+">"+r.postC+">"+r.restC),"c"))
    +"　preStatus≡restStatus（还原后逐位相同）的趟 "
       +ivList.filter((r)=>r.restStatus===r.preStatus).length+"/"+ivList.length
    +"；postStatus 只 bit0 不同的趟 "+ivList.filter((r)=>((r.postStatus^r.preStatus)===1)).length+"/"+ivList.length);
  L("     前 8 个强制帧："+forcedRecs.slice(0,8).map((c)=>"f"+c.f+"(s"+c.s+","+c.exit+")").join(" "));
}
/* [S12] 上下文与负面证据（只打印，不判红） */
L("[S12] 上下文与负面证据（★样本 0 是归属结论，不是失败）"+LBL);
L("     入口 $0004 全字节直方："+JSON.stringify(histOf(calls.map((c)=>c.v4),"v")));
L("     入口 $0004 高 5 位（bit3..7）直方："+JSON.stringify(histOf(calls.map((c)=>(c.v4>>3)&0x1f),"b")));
L("     $19/$1a 组合直方："+JSON.stringify(histOf(calls.map((c)=>c.s19+","+c.s1a))));
L("     段划分："+JSON.stringify(histOf(calls.map((c)=>c.seg||"高槽早退")))+"  早退腿："+JSON.stringify(histOf(calls.filter((c)=>c.early).map((c)=>c.early))));
L("     匹配腿命中："+calls.filter((c)=>c.match).length+" 趟；比较读事件里 A==被比较值 "+winEv.filter((e)=>e.t==="cmp"&&e.a===e.val).length+" 笔（比较读共 "+cmpTot+"）");
L("     $43,$1a（高槽趟）直方："+JSON.stringify(histOf(calls.filter((c)=>c.s1a>=4).map((c)=>c.i43),"i")));
for(const k of Object.keys(brWin).sort()){ const w=brWin[k];
  if(w.t===0||w.n===0) L("     ★分支 "+k+" 单走向（跳 "+w.t+"/不跳 "+w.n+"）＝该腿本带无对照"); }
L("     出口 stub 括号外执行 "+JSON.stringify(exitOutside)+"（＝stub 被别的代码复用，本批只按括号内归属）");
L("     中断挂起括号 "+suspCnt.n+" 趟／嵌套入口 "+suspCnt.nest+" 次（挂起期间的总线读写不进 C9 恒等，单列在 bus.sus）");
/* 钉档 */
const pin={band:bi,tape:TAPE,from:S0,frames:TOTAL,window:WINDOW,
  ent:{win:entWin,closed:calls.length,leaked:leaked},
  execWin,exitWin,exitOutside,brWin,drvWin,cmpWin,setWin,firstWin,
  bus:{rd:busR.n,rdIn:busR.inCall,rdOut:busR.outside,wr:busW.n,wrIn:busW.inCall,wrOut:busW.outside,
    byPostIn:busW.byPostIn,sumByPost,sumR:sumAll.R,sumW:sumAll.W,sus:{n:suspCnt.n,nest:suspCnt.nest,rd:busS.R,wr:busS.W}},
  model:{calls:calls.length,badPath:badPathN.length,badCmp:badCmp.length,badC,noPair,bcsOrphan:orphanBcs,
    bcsLeft:bcsQ.length,badClr:badClr.length,badSets:badSets.length,badRW:badRW.length,
    segHist:histOf(calls.map((c)=>c.seg||"高槽早退")),exitHist:histOf(calls.map((c)=>c.exit+"/"+c.exitC)),
    loHist:histOf(calls.map((c)=>c.loMdl),"lo"),retHist:histOf(calls.map((c)=>"0x"+c.ret.toString(16)))}};if(IV.on&&!IV.inert) pin.iv={spec:IV.spec,
  switches:{inert:IV.inert?1:0,forge:IV.forge?1:0,norestore:IV.norestore?1:0,modelLow:IV.modelLow?1:0},
  doForge:IV.doForge,forced:forcedRecs.length,ivEvents:ivList.length,dirty:ivDirty,
  skipped:{pend:ivSkipped.pend,natural:ivSkipped.natural,outwin:ivSkipped.outwin,
    nobr:ivSkipped.nobr,noframe:ivSkipped.noframe},
  exitHist:histOf(forcedRecs.map((c)=>c.exit+"/"+c.exitC)),
  segHist:histOf(forcedRecs.map((c)=>String(c.seg))),
  legHist:histOf(forcedRecs.filter((c)=>c.early).map((c)=>c.early)),
  setHist:histOf(concatSets(forcedRecs),"s"),
  bit0:concatSets(forcedRecs).filter((k)=>k==="ph$0b1ab").length,
  matchB19D:forcedRecs.filter((c)=>c.match).length,
  sawB19D:forcedRecs.filter((c)=>(c.obs||[]).some((x)=>x==="B19D0"||x==="B19D1")).length,
  aHist:histOf(forcedRecs.map((c)=>c.s1a),"a"),i43Hist:histOf(forcedRecs.map((c)=>c.i43),"i"),
  lowExitHist:histOf(forcedRecs.map((c)=>c.low?c.low.exit+"/"+c.low.c:"?")),
  exitDiffCalls:forcedRecs.filter((c)=>c.low&&(c.low.exit!==c.exit||c.low.c!==c.exitC)).length,
  setDiffCalls:forcedRecs.filter((c)=>c.low&&String(c.low.sets)!==String(c.setsObs)).length,
  rwDiffCalls:forcedRecs.filter((c)=>c.low&&(c.low.nR!==c.nRMdl||c.low.nW!==c.nWMdl)).length,
  statusStableCalls:ivList.filter((r)=>r.preStatus===r.postStatus).length,
  firstFrames:forcedRecs.slice(0,8).map((c)=>"f"+c.f+"(s"+c.s+","+c.exit+")").join(" "),
  statusRestEq:ivList.filter((r)=>r.restStatus===r.preStatus).length,
  statusPostBit0Only:ivList.filter((r)=>((r.postStatus^r.preStatus)===1)).length,
  c12Bad:c12Bad.length,c12Tags:c12Bad.slice(0,8).join(" ｜ ")};

const assertPinShape=(o,pth)=>{ if(o&&typeof o==="object") for(const k of Object.keys(o)){
  if(/^\d+$/.test(k)) throw new Error("钉档键是全数字（JSON 往返会变类型＝P5b78 假红教训）："+pth+"."+k);
  assertPinShape(o[k],pth+"."+k); } };
assertPinShape(pin,"pin");
const PF=arg("--dump-pin",null); if(PF) fs.writeFileSync(PF,JSON.stringify(pin,null,1)+"\n");
const JF=arg("--json",null);
if(JF) fs.writeFileSync(JF,JSON.stringify({band:bi,tape:TAPE,frames:TOTAL,from:S0,window:WINDOW,pin,
  static:{decl:DECL.length,gspan:GSPAN,v4InR:[...s2.inR.entries()],v4Coincide:s2.coincide,
    v4Outside:s2.outside.length,v4Indirect:s2.indirect,
    copies:copies.map((c)=>({ph:H5(c.ph),same:c.same})),
    callers:CALLERS.map((c)=>({from:H5(c.from),mn:c.mn,own:c.own,same:c.same})),
    outsideJsr:OUTSIDE_JSR_B14B.map(H5),byteCoincide:BYTESCAN.length,
    intoClrPost:IN_TO_CLRPOST.map((c)=>H5(c.from)),edg82:EDG82.map((c)=>({from:H5(c.from),mn:c.mn,own:c.own})),
    exitOwn:EXITOWN,postmap:POSTMAP},
  calls:calls.filter((c)=>!c.ok||c.sus>0).slice(0,200),badPath,badCmp},null,1)+"\n");
const LF=arg("--jsonl",null); if(LF) fs.writeFileSync(LF,winEv.map((e)=>JSON.stringify(e)).join("\n")+"\n");
L("OBS= "+JSON.stringify(OBS));
L("FAILtags= "+JSON.stringify(FAIL));
process.exit(FAIL.length?1:0);
