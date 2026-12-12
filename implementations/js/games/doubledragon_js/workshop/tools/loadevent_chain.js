"use strict";
/* P5b38 装载事件的**两级值链**（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、
 * 不改 Rust／golden／idiom／契约）。
 *
 * 只答一件事：每一次真的把值装进 `$0316,x` 的写入，**那个数是怎么来的**。拆成两级：
 *   第一级＝装载站自己的取数语义（`paramleg_static.SITES[].src.kind`：
 *          CONST／TABLE_X／TABLE_Y／FROM_X／FROM_Y／SELF_OP／OTHER）；
 *   第二级＝**索引寄存器的给出者**——TABLE_Y 的 `Y` 是哪条**已经执行过**的赋值指令给的？
 *          FROM_Y 的 `Y` 同理；数组下标 `X`（＝槽号）又是谁给的？
 * 第二级正是 P5b28 §10 与 P5b29 §10 连着两批点名没闭合的那一条：
 *   「本批只证『谁写、写什么形态』，没证『值为什么是这个数』」。
 *
 * 与 P5b28（`tools/callerparam.js`）的分工——不要当成同一件事做两遍：
 *   callerparam 的 W 事件已经带「按站点静态形态当场算出的预测值」，但它**把写入时刻的 Y 当已知量**，
 *   从不问 Y 从哪来；也没有表体只读见证、没有装载→内核的 d 咬合、没有与已发表逐站计数的对拍。
 *   本量具只补这四件事，事件层字段与它各自独立（谁也不给谁代证）。
 *
 * 机制复用（不重造轮子，口径与出处逐条注明）：
 *   · def 归属＝`tools/selector_life.js`（P5b12 定案、P5b14/P5b20 勘正）的连续观察对
 *     「上一次 onEnd 的 physOf(pc)===D 且本次 physOf(pc)===D+len」⇒「位于 ph D 的赋值指令执行过」；
 *     NMI 插在中间则配不成对 ⇒ **宁可漏记不误记**。
 *   · 预测＝同文件的 `defPred`：只用**该指令自己的操作数**＋上一次 onEnd 留下的现场 {a,x,y,sp,c}。
 *   · `readByte` 同那份第 53 行（log<$8000 读 mem，否则按 physOf 读 codeConst——
 *     机器是 `erase:true` 启的，ROM 窗口在 mem 里已被抹掉）。
 *   · 写手指令反解＝同 `callerparam.resolveAt`（按写指令**自身**的操作码长度定 ip，
 *     数组归属按**写指令自己的基址**判，不按地址区间猜）。
 *
 * ★本批踩到并修好的一条方法缺陷（比读数更值钱，先写在头注）：
 *   **def 归属必须与写入时刻的寄存器现场交叉见证**。连续观察对只证"那条赋值指令执行过"，
 *   不证"它是最后一次"：NMI 一旦插在赋值指令与它的下一条之间，那次赋值就配不成对、被漏记，
 *   于是"最近一次被见证的赋值"会退化成**更早**那次——本带有 19 例槽号 X 正是这样落到
 *   NMI 内部 OAM 排序的 `inx`/`dex`（ph$1d0d0/ph$1d128）与 bank10 的 `dex`（ph$140a8）头上，
 *   而写入时刻真正的 X 是槽扫描给的槽号。判据＝被引用的 def 在指令末尾观测到的寄存器值
 *   必须等于写入时刻同一个寄存器的值，不等 ⇒ 该条归属降级为 `stale`（不许当依据），
 *   并把否证样本钉进 C8（19 例＝站×归属指令的明细指纹），改了就红。
 *   值侧（决定写入值的那个索引寄存器）在本带 79/79 全过；被否证的只有槽号 X 侧，
 *   所以"值为什么是这个数"这条链仍然成立，"槽号是谁给的"登记为未闭合（见 C8 与 evidence）。
 *
 * ★另一条本批自己造出来又被变异抓出来的缺陷（同等入册）：**C3 在初版里是恒真判据**。
 *   反例记录写成 `logs.push({t:"NEG",...L})`——spread 在后面，把 `t` 又覆写回 "W"，
 *   于是 `negs` 永远是空数组，"复算值==写入值" 这条从写下那天起就不可能红。
 *   暴露方式＝变异 MC「表体读数 +1」：那跑 C3 依然绿，但装载事件凭空从 869 涨到 938
 *   （69 条反例记录被当成装载事件数了两遍），C7 的 ph$08204 也因此从 69 涨成 138。
 *   改成 `{...L,t:"NEG"}` 后基线读数一字未变（本带 0 反例，两跑 stdout 逐字节相同），
 *   而 MC 那跑 C3 立刻红。教训与 add23 的 poke 形状缺陷同一条：**判据恒假与判据不存在
 *   在绿串上长得一模一样，新判据必须配一条"故意改错"的变异才能确认它有牙齿**。
 *
 * ★P5b39：上面那条「槽号侧未闭合」在本批闭合，而且**根因不在 NMI，在 def 索引自己**——
 *   `selector_static.js` 的 `DEFR.A` 把 **`tax` 记成 A 的 def**（`tax` 写的是 X；写 A 的是 `txa`），
 *   `DEFR.X` 只有 ldx/inx/dex ⇒ 全 ROM 已证例程里 **85 条 `tax` 没有一条进 X 的 def 链**（现算：
 *   `tax→A` 85 条、`tax→X` 0 条）。而 NMI 的现场恢复恰恰靠 `tax`：
 *     prologue `pha / txa / pha / tya / pha` 4 站（ph$1eb50 alt_frame_handler、ph$1eb6e
 *     frame_handler_f0、ph$1eb9b far_state_handler、ph$1ec34 irq_brk_handler）
 *     epilogue `pla·tay / pla·tax / pla / rti` 1 站（ph$1ec21..$1ec26 @nmi_handler）。
 *   ⇒ P5b38 那 19 例「被否证的槽号」不是配对断裂造成的：**真正的 X 给出者在索引里压根不存在**，
 *   归属于是退化成 NMI 体内更早的 dex/inx。索引修对后 19 例全部归位，且分成两处现场恢复站：
 *   中断出口 `ph$1ec24 tax`（5 例）与长调用桥 `far_rts_bridge ph$1ff52 tax`（14 例，13 例落在
 *   `ph$08c94`——它本来就是经长调用桥进来的 bank8 例程）；逐站分布与旧指纹同形（C8 钉住）。
 *   上一批设想的修法「中断现场栈＋给 rti 造一条 def」**不必做**：RTI 只恢复 P/PC，不恢复 X；
 *   X 是原程序自己用一条普通 `tax` 恢复的，那条指令本来就在执行流里，索引修对机制就闭合，
 *   而且仍受 C1 的 pred==obs 约束（tax 的预测值取自上一条 pla 之后的 A＝栈里那个保存字节）。
 *   改法＝**本件内局部覆盖**（`TAXFIX`）：把索引里 `mn==="tax"` 的条目 reg 由 A 改成 X；
 *   **不动 `selector_static.js`**：那是已发表工具 `selector_life.js`（P5b12 定案）共用的静态模块，
 *   偷改会让已发表读数不可复现 ⇒ 共享模块的勘正另开一批（登记为开放项，见 evidence §4），
 *   本批只在本件内生效并把口径变化写清。覆盖生效自检＝命中条目数必须 >0，
 *   0 条＝覆盖空转（与「判据恒假」同一类事故），直接抛错；`--no-taxfix` 只给变异电池用。
 * ★同时补一张通用安全网，不再靠人猜「还缺哪条助记符」：每次 onEnd 若某个寄存器值变了、
 *   而刚执行的那条指令没被索引记成它的给出者 ⇒ 按成因分四类处置：
 *     · `合成补记`＝索引漏记但**配对有效**（`ph===prevPh+len`，与索引路径同一条判据）
 *       ⇒ 按 prevPh 的真实字节就地反解补记一条 def；预测仍受 C1/C10 的 pred==obs 约束，
 *       清单钉进 C11（与索引路径**共用同一个 `accountDef`**，两条路不许各自漂移）；
 *     · `索引缺位(未补记)`＝该补而没补 ⇒ **判据＝必须 0**（只该出现在 `--no-synth` 的变异跑里）；
 *     · `改值原因未知`＝配对有效、但那条指令按 6502 语义根本不该写这个寄存器 ⇒ **判据＝必须 0**；
 *     · `配对断裂`＝NMI/RTI 插在指令与它的下一条之间 ⇒ 机制固有，只登记；
 *       它真造成错误归属时会被写入时刻的交叉见证抓成 stale，由 C8 判定，不在这里放行。
 *   这张网本批立刻抓到两处**静态索引真实漏记**（都由合成补记兜住并钉进 C11）：
 *     · `tsx`（`far_rts_bridge` ph$1ff38）＝`DEFR.X` 里没有 tsx，而它正是长调用桥取返回地址那条；
 *     · span 起点对齐错位＝`mmc3_r6_latch2_gated_fefd` 的静态 walk 从 span 起点 ph$1ff00 起步，
 *       把代码当 `slo $ecad` 解、整体偏一字节 ⇒ 真实执行到的 ph$1ff10 `lda` 从没进过索引。
 *   勘正后的写寄存器名册只在本件内（`WREG`：`tax`→X 而不是 A、补 `tsx`→X），**不改
 *   `selector_static.js` 的 DEFR**——理由同 `tax`：那是已发表工具共用的静态模块（开放项见 evidence §4）。
 *
 * 三条判据的口径（400 帧冒烟跑把三条判据都写歪过，机理写在这里，免得下一个人再写歪）：
 *   · **C1 只判被本件真的用作依据的 def**（`giverOf` 给出 `how==="def"` 的那些）。
 *     全机 def 自检在 400 帧 boot 窗的 1,462,385 次赋值里有 **15,721 次**预测≠实际，而且缺口归类
 *     现算只有两类：`lda abs @PPU/APU 寄存器` 9,673 与 `lda abs @空/开放总线` 6,048（两类相加
 *     恰等于 15,721，前 6 条例证全是 `ph$1ff9c lda $2002`＝PPU 状态口）—机理是预测器按
 *     `mem[addr]` 那个字节算预测值，而设备口/开放总线的读回值由设备当场给出、根本不在 mem 里。
 *     所以这条自检的缺口**不是赋值建模错**，是"非 RAM 读"不该由 RAM 字节预测。
 *     selector_life 自己写明这条自检「只用于查预测器本身建模错在哪，不作为归属证据」
 *     ⇒ 本件把它降级成登记行＋缺口归类（区域分类照抄 selector_life）＋前 6 条例证；
 *     判据只落在真被引用的那些次上。
 *   · **C4 不数"ROM 窗口写了几笔"**：`$8000/$8001/$A000/$A001` 是 MMC3 命令/数据口，
 *     冒烟那跑带内对 $8000-$9FFF 的总线写 **4,916 笔**（`far_rts_bridge`、`mmc3_r6_latch4_fec4`
 *     等），这是**正常机器行为**，拿它当判据等于把换 bank 当成篡改证据。判据改成两件：
 *     表体操作数区间带内总线写 0 笔（区间故意放宽到整页 ⇒ 只会误报不会漏报）**且**
 *     逐例交叉见证 0 失配（PRG 镜像字节 == 机器当下 `physOf`/`readByte` 得到的那个字节）。
 *   · **C7 只对已发表那条带判定**（tape_play1 窗 3227..5999）：换带/换窗时逐站计数只登记，
 *     因为 boot 窗里七站全 0 恰恰是正常的，拿已发表数当通用判据会把每次冒烟跑变成长假警报。
 *
 * 用法: node tools/loadevent_chain.js [--tape tape_play1] --frames 6000 --win 3227-6000 [--json /tmp/lec.jsonl]
 *      （[--no-taxfix] 关掉 def 索引覆盖＝复现 P5b38 旧口径，只给变异电池用）
 *      （--win 上界是**开区间**，同 P5b20 §6.1）*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const PL=require("./paramleg_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const cc=bus.codeConst;
const readByte=(log)=>{ if(log<0x8000) return m[log];
  const ph=cpu.physOf(log); if(ph>=0&&cc&&cc[ph]>=0) return cc[ph]; return m[log]; };
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const NSLOT=7, D316=0x0316, KER=SS.MOTION_KERNEL;
const logs=[]; let seq=0, ic=0;
/* ── 站表与挂点自检：量具站址必须反解出登记的指令，否则整张值链表都是空的 ────────── */
const SITE=new Map(PL.SITES.map((s)=>[s.ph,s]));
{ const bad=[]; for(const s of PL.SITES){ const d=SS.dec(s.ph);
    if(!(d.len>0)||d.text.replace(/\s+/g," ")!==s.txt.replace(/\s+/g," ")) bad.push(hex5(s.ph)+"/"+d.text+"≠"+s.txt); }
  if(bad.length) throw new Error("站表自检失败 "+bad.length+" 条: "+bad.slice(0,4).join(" "));
  const dk=SS.dec(KER); if(!(dk.len>0&&dk.mn==="ldy")) throw new Error("内核入口挂点自检失败 $9E38="+dk.text); }
/* ── ① lap（tick 轴，口径同 P5b12/P5b28）───────────────────────────────────── */
let frame=0, lap=-1;
const oeBase=cpu.onEnd;
/* ── ② def 归属层（selector_life 的机制，逐条沿用）───────────────────────────── */
const DI=SS.buildDefIndex();
/* P5b39 局部覆盖（头注 ★）：`tax` 的 def 记到 X 名下（记在 A 名下既错、又让整条 X 链失明）。*/
const TAXFIX=!argv.includes("--no-taxfix");
let taxRecords=0,taxFixed=0;
for(let ph=0;ph<DI.byNext.length;ph++){ let d=DI.byNext[ph];
  while(d){ if(d.mn==="tax"){ taxRecords++;
      if(TAXFIX&&d.reg==="A"){ d.reg="X"; taxFixed++; } } d=d.nx; } }
if(TAXFIX&&taxFixed===0)
  throw new Error("def 索引覆盖空转：一条 mn==\"tax\" 的条目都没找到 ⇒ 索引形状变了，别把空覆盖当已修");
/* P5b39 合成补记（头注 ★）：索引漏记但**配对有效**（ph===prevPh+len）时，按 prevPh 的真实指令
 * 就地补一条 def。它一次兜住两类静态缺口——助记符没登记（tsx）、以及 span 起点对齐错位
 * （`mmc3_r6_latch2_gated_fefd` 的 walk 在 ph$1ff00 把代码当 `slo $ecad` 起步，整体偏一字节，
 * 真实执行到的 ph$1ff10 `lda` 因此从没进过索引）。
 * 写寄存器名册用**勘正后的 6502 语义**（`tax`→X 不是 A），不看 selector_static 的 DEFR。*/
const SYNTH=!argv.includes("--no-synth");
const WREG={A:new Set(["lda","pla","txa","tya","adc","sbc","and","ora","eor"]),
  X:new Set(["ldx","inx","dex","tax","tsx"]),Y:new Set(["ldy","tay","iny","dey"])};
const accW=(d,rg)=>rg==="A"&&d.md==="c"&&SS.ACC_OP.has(d.mn) ? true : WREG[rg].has(d.mn);
const synth={}; const synthBad=[]; let synthTot=0;
/* 写盲区容器（头注 ★）：索引没记账、又补不上的，按成因分类登记。*/
const blind={"索引缺位(未补记)":{},"配对断裂":{},"改值原因未知":{}};
const blindEx=[]; const blindTot={A:0,X:0,Y:0};
const readWord=(a)=>readByte(a&0xffff)|((readByte((a+1)&0xffff))<<8);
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
    /* P5b39：TSX 本核＝x←sp（`machines/cpu/mos6502/mos6502.js:298` 的 `this.x=this.sp`），
     * 本指令不碰 sp ⇒ 预测值就是上一次 onEnd 留下的 sp。`far_rts_bridge` 用它取返回地址。*/
    case "tsx": return A(pre.sp,"reg");
    case "inx": return A((pre.x+1)&0xff,"reg"); case "dex": return A((pre.x-1)&0xff,"reg");
    case "pla": return A(m[0x100|((pre.sp+1)&0xff)],"pla",1);
    case "asl": case "lsr": case "rol": case "ror": { const v=pre.a;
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
let defSeq=0, prevPh=-1, preA=0, preX=0, preY=0, preSp=0, preC=0;
const lastDef={A:null,X:null,Y:null};
const defHit={A:[0,0,0,0],X:[0,0,0,0],Y:[0,0,0,0]};   // [执行,预测=实际,预测≠实际,不可算]
/* 全机 def 自检的缺口归类＝**只登记不作判据**（区域分类逐字照 selector_life.js 第 176-178 行）。*/
const defGap=new Map(); const defGapEx=[];
/* 记账一次「phys=D 的赋值指令给出寄存器 d.reg」。P5b39 起有两条路进这里——静态 def 索引命中、
 * 以及索引漏记时的合成补记——**共用同一份**，免得两条路口径各自漂移（预测、缺口归类、
 * lastDef、ndReg 全部同源）。放在模块作用域：onEnd 每条指令都跑，热路径里不重建闭包。*/
function accountDef(d,pre,obs){ defSeq++;
  const h=defHit[d.reg]; h[0]++;
  const pr=defPred(d,pre);
  if(pr.pred===null) h[3]++; else if(pr.pred===obs) h[1]++; else { h[2]++;
    const tgt=d.md==="i"?null:((d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="I"||d.md==="J")?d.zp:d.abs);
    const rg=tgt===null?"imm":(tgt<0x2000?"RAM":(tgt<0x4000?"PPU/APU 寄存器":(tgt<0x6000?"空/开放总线"
      :(tgt<0x8000?"WRAM":"ROM 窗口(读的是被抹 0xFF 的代码字节)"))));
    const kk=d.mn+" "+(d.md==="i"?"#imm":d.md)+" @"+rg;
    defGap.set(kk,(defGap.get(kk)||0)+1);
    if(defGapEx.length<6) defGapEx.push(hex5(d.ph)+" "+d.txt+" 预测"+pr.pred+" 实际"+obs
      +" 现场{a:"+pre.a+",x:"+pre.x+",y:"+pre.y+",sp:"+pre.sp+",c:"+pre.c+"}"
      +" bytes="+[...SS.P.subarray(d.ph,d.ph+d.len)].map((b)=>b.toString(16).padStart(2,"0")).join(" ")); }
  lastDef[d.reg]={ph:d.ph,txt:d.txt,own:d.routine,reg:d.reg,seq:defSeq,
    pred:pr.pred,psrc:pr.psrc,weak:pr.weak,obs};
  if(entryPh!==null&&defSeq>entrySeq) ndReg[d.reg]++;
  return pr; }
/* 被本件真的用作依据的 def（giverOf 命中 def 那条才计）：[次数,预测=实际,预测≠实际,不可算] ⇒ C1 判据 */
const useDef=[0,0,0,0]; const useDefBad=[];
/* 被写入时刻现场否证的归属（头注 ★）：值侧与槽号侧同表登记 */
const xStale=[]; let witnessN=0;
/* 站主例程的入口现场（**单一全局快照**，口径同 selector_life：它只用"最近一次进入写手例程"，
 * 这样共用尾段（站主例程≠本圈真正进入的那个例程）不会被误判成"入口从没被钩到"）。
 * ndReg 记「自那次入口以来该寄存器被赋值过几次」＝入口带入这条断言的可证伪内容。 */
const OWNER_ENTRY=new Map();
for(const s of PL.SITES){ const r=SS.routineByName.get(s.routine); if(r&&!OWNER_ENTRY.has(s.routine))
  OWNER_ENTRY.set(s.routine,r.entry); }
let entryPh=null, entryOwn=null, entrySeq=-1, entryA=0, entryX=0, entryY=0;
const ndReg={A:0,X:0,Y:0};
cpu.onEnd=()=>{ ic++;
  if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++;
  const ph=cpu.physOf(cpu.pc);
  /* 记账＝模块作用域的 accountDef（索引路径与合成路径共用；提到外面是因为 onEnd 每条指令
   * 跑一次，不该在热路径里重建闭包函数）。*/  let matchedReg=null;
  if(ph>=0){ let d=DI.byNext[ph];
    while(d){ if(prevPh===d.ph){ matchedReg=d.reg;
        accountDef(d,{a:preA,x:preX,y:preY,sp:preSp,c:preC},
          d.reg==="A"?cpu.a:d.reg==="X"?cpu.x:cpu.y);
        break; }
      d=d.nx; } }
  if(prevPh>=0) for(const t of [["A",cpu.a,preA],["X",cpu.x,preX],["Y",cpu.y,preY]]){
    const rg=t[0],now=t[1],was=t[2];
    if(now===was||matchedReg===rg) continue;
    let d0=null; try{ d0=SS.dec(prevPh); }catch(e){}
    const ownP=(SS.routineAt(prevPh)||{}).name;
    const k=rg+"|"+(d0?d0.mn:"?")+"@"+(ownP||"?");
    const paired=!!(d0&&d0.len>0&&ph===prevPh+d0.len);
    if(paired&&d0&&accW(d0,rg)){
      if(SYNTH){ const rec={ph:prevPh,txt:d0.text,mn:d0.mn,md:d0.md,imm:d0.imm,abs:d0.abs,zp:d0.zp,
          reg:rg,len:d0.len,routine:ownP||"?"};
        const pr=accountDef(rec,{a:preA,x:preX,y:preY,sp:preSp,c:preC},now);
        synth[k]=(synth[k]||0)+1; synthTot++;
        if(pr.pred!==null&&pr.pred!==now){ synthBad.push(k+" ph$"+prevPh.toString(16)+" "+d0.text
            +" 预测"+pr.pred+"("+pr.psrc+") 实际"+now+" f"+frame); }
        continue; }
      blind["索引缺位(未补记)"][k]=(blind["索引缺位(未补记)"][k]||0)+1; blindTot[rg]++;
      if(blindEx.length<8) blindEx.push("索引缺位(未补记) "+k+" ph$"+prevPh.toString(16)
        +" 前"+was+"→"+now+" f"+frame); continue; }
    const cause=paired?"改值原因未知":"配对断裂";
    const b=blind[cause]; b[k]=(b[k]||0)+1; blindTot[rg]++;
    if(blindEx.length<8) blindEx.push(cause+" "+k+" ph$"+prevPh.toString(16)+"→ph$"+ph.toString(16)
      +" 前"+was+"→"+now+" f"+frame); }
  prevPh=ph; preA=cpu.a; preX=cpu.x; preY=cpu.y; preSp=cpu.sp; preC=cpu.c;
  if(oeBase) oeBase(); };
for(const [nm,logEntry] of OWNER_ENTRY){ const orig=cpu.compiled[logEntry]; if(!orig) continue;
  cpu.compiled[logEntry]=(c)=>{ if(inWin(frame)){ entryPh=logEntry; entryOwn=nm; entrySeq=defSeq;
      entryA=c.a; entryX=c.x; entryY=c.y; ndReg.A=ndReg.X=ndReg.Y=0; }
    orig(c); }; }
/* ── ③ [K] 内核入口（装载值的消费者；也是"装载→内核"咬合的观测点）───────────────── */
{ const orig=cpu.compiled[KER]; if(!orig) throw new Error("内核 $9E38 没有编译壳");
  cpu.compiled[KER]=(c)=>{ const sl=m[0x19]; const rec={s:seq++,t:"K",f:frame,lap,slot:sl,
      d:m[D316+sl],th:m[0x030f+sl]}; orig(c); if(inWin(frame)) logs.push(rec); }; }
/* ── ④ [W] $0316 写入 ＋ 两级值链 ──────────────────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const md=d.md; let ea=null;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) continue;
    return {ip,txt:d.text,mn:d.mn,md,base:(md==="a"||md==="A"||md==="B")?d.abs:d.zp,
      idx:(md==="X"||md==="Z")?"X":(md==="Y"?"Y":"")}; }
  return null; }
/* 表体读数：站自身所在窗把逻辑基址换成 phys（同 callerparam.predOf），
 * 再拿机器当下真的会读到的那个字节交叉见证（readByte 走 codeConst）。 */
function tableByte(site,reg,idx){ const b=site.src.base;
  if(!Number.isInteger(b)||b<0x8000||b>=0xa000) return {pred:null,why:"base-not-rom-window"};
  const w=((site.ph>>13)&1)?0xA000:0x8000, siteLog=w+(site.ph&0x1FFF);
  const phImg=((site.ph-siteLog)+b+idx)&0xffffff;
  const img=SS.P[phImg];
  const logT=b+idx, phNow=cpu.physOf(logT);
  const live=phNow>=0?readByte(logT):null;
  return {pred:img&0xff,live:(live===null?null:live&0xff),phImg,livePh:phNow,logT,
    why:(phNow>=0&&phNow!==phImg)?"window-mismatch":"same-window"}; }
function valPred(site,pre,x,y){ const k=site.src.kind;
  if(k==="CONST") return {pred:site.src.val,psrc:"#$"+site.src.val.toString(16),weak:0};
  if(k==="SELF_OP"){ if(site.src.pred==="pre>>1") return {pred:pre>>1,psrc:"mem(读改写前值)>>1",weak:0};
    if(site.src.pred==="pre-1") return {pred:(pre-1)&0xff,psrc:"mem-1",weak:0};
    if(site.src.pred==="pre+1") return {pred:(pre+1)&0xff,psrc:"mem+1",weak:0};
    return {pred:null,psrc:"rmw-unmodeled",weak:1}; }
  if(k==="FROM_Y") return {pred:y,psrc:"Y",weak:0};
  if(k==="FROM_X") return {pred:x,psrc:"X",weak:0};
  if(k==="TABLE_Y"||k==="TABLE_X"){ const t=tableByte(site,site.src.kind==="TABLE_Y"?"Y":"X",
      site.src.kind==="TABLE_Y"?y:x);
    return {pred:t.pred==null?null:t.pred,psrc:"rom["+site.src.expr+"+"+(site.src.kind==="TABLE_Y"?"Y":"X")+"]",
      weak:0,tbl:t}; }
  return {pred:null,psrc:"kind:"+k,weak:1}; }
/* 索引寄存器的给出者：体内 def（晚于本例程入口）／入口带入（入口→写入间该寄存器无赋值指令）／无归属 */
function giverOf(reg,ownName){ const D=lastDef[reg];
  if(D&&entryPh!==null&&D.seq>entrySeq){
    /* 这条 def 此刻真的被当作"值为什么是这个数"的依据 ⇒ 计入 C1；与全机自检分开记。*/
    useDef[0]++;
    if(D.pred===null){ useDef[3]++; if(useDefBad.length<6) useDefBad.push(reg+"@ "+hex5(D.ph)+" "+D.txt
        +" 预测不可算("+D.psrc+") 实际="+D.obs); }
    else if(D.pred===D.obs) useDef[1]++;
    else { useDef[2]++; if(useDefBad.length<6) useDefBad.push(reg+"@ "+hex5(D.ph)+" "+D.txt
        +" 预测"+D.pred+"("+D.psrc+") 实际="+D.obs); }
    return {how:"def",ph:D.ph,txt:D.txt,own:D.own,psrc:D.psrc,
      weak:D.weak,pred:D.pred,obs:D.obs,ok:(D.pred===null?null:(D.pred===D.obs?1:0))}; }
  if(entryPh===null) return {how:"UNATTRIBUTED",why:"带内从没进入过任何站主例程"};
  if(ndReg[reg]===0) return {how:(entryOwn===ownName?"entry":"entry-outer"),ph:entryPh,own:entryOwn,
    val:(reg==="A"?entryA:reg==="X"?entryX:entryY),
    psrc:"entry@"+hex5(entryPh)+"("+entryOwn+")→写入之间没有任何给 "+reg+" 赋值的指令执行过",weak:1};
  return {how:"UNATTRIBUTED",why:"入口后有 "+ndReg[reg]+" 次赋值但该寄存器没有 def 记录（建模缺口）"}; }
let wEv=0,ownWEv=0,foreignW=0,siteMissW=0; const missBy={};
/* 表体只读的**判据范围**＝TABLE_* 站操作数区间 [base,base+0x100)（放宽到整页：只会误报不会漏报）。
 * ROM 窗口写总数只作登记——$8000/$8001/$A000/$A001 本就是 MMC3 命令/数据口，见头注。*/
const TBLRANGES=PL.SITES.filter((s)=>/^TABLE/.test(s.src.kind)&&Number.isInteger(s.src.base)
    &&s.src.base>=0x8000&&s.src.base<0xa000)
  .map((s)=>({ph:s.ph,kind:s.src.kind,lo:s.src.base,hi:Math.min(s.src.base+0x100,0xa000)}));
let tableRangeWrites=0; const tableRangeWriters={};
let romWinWrites=0,romMmcPortWrites=0; const romWriters={};
const MMC_PORT=new Set([0x8000,0x8001,0xa000,0xa001]);
/* 全带（不限窗）写入口径：用来和 P5b8 已发表的「879 次写入 / 19 站」对账（那条是全 6000 帧，
 * 本件主口径是窗内 3227..5999，两者差多少必须量出来，不能靠算术推）。*/
let allW=0,allOwn=0,allForeign=0; const allSites=new Set();
const ow=bus.write.bind(bus);
const topN=(o,n)=>Object.entries(o).sort((a,b)=>(b[1]-a[1])||(a[0]<b[0]?-1:1)).slice(0,n)
  .map(([k,v])=>k+"×"+v).join("  ");
bus.write=function(addr,value){
  const inF=inWin(frame);
  if(addr>=D316&&addr<D316+NSLOT){ allW++;
    const pa=cpu.physOf(cpu.pc), pr=resolveAt(pa,addr,cpu.x,cpu.y);
    if(pr&&pr.base===D316){ allOwn++; allSites.add(hex5(pr.ip)); } else allForeign++; }
  if(inF&&addr>=0x8000&&addr<0xa000){ romWinWrites++;
    const ph=cpu.physOf(cpu.pc); const k=hex5(ph)+"@"+(((SS.routineAt(ph)||{}).name)||"?");
    romWriters[k]=(romWriters[k]||0)+1;
    if(MMC_PORT.has(addr)) romMmcPortWrites++;
    for(const r of TBLRANGES){ if(addr>=r.lo&&addr<r.hi){ tableRangeWrites++;
        const k2="$"+addr.toString(16)+"←"+k+"(表 "+r.ph+"/"+r.kind+")";
        tableRangeWriters[k2]=(tableRangeWriters[k2]||0)+1; } } }
  if(!(inF&&addr>=D316&&addr<D316+NSLOT)) return ow(addr,value);
  const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y), ip=r?r.ip:null;
  const own=(ip!==null&&SS.routineAt(ip))?SS.routineAt(ip).name:null;
  const site=ip!==null?SITE.get(ip):null;
  const L={s:seq++,t:"W",f:frame,lap,ic,slot:addr-D316,addr,vpre:m[addr],v:value,
    pc:hex5(ph),ip:ip===null?"?":hex5(ip),txt:r?r.txt:"(未反解)",idx:r?(r.idx||""):"",
    a:cpu.a,x:cpu.x,y:cpu.y,r19:m[0x19],ownR:own||null,
    site:site?hex5(site.ph):"?",kind:site?site.src.kind:"?",leg:site?(site.leg||""):"",
    own:(r&&r.base===D316)?1:0};
  if(L.own&&site){ const vp=valPred(site,L.vpre,cpu.x,cpu.y);
    L.pred=vp.pred; L.psrc=vp.psrc; L.pweak=vp.weak;
    if(vp.tbl){ L.tblExpr=site.src.expr; L.tblLog=vp.tbl.logT; L.tblImg=vp.tbl.pred; L.tblLive=vp.tbl.live;
      L.tblWay=vp.tbl.why; L.predok=(vp.tbl.pred===value)?1:0; }
    else L.predok=(vp.pred===null?null:((vp.pred&0xff)===(value&0xff)?1:0));
    /* 第二级：值侧寄存器（TABLE_*／FROM_* 的索引寄存器）＋槽号 X 的给出者 */
    const needIdx=(site.src.kind==="TABLE_Y"||site.src.kind==="FROM_Y")?"Y"
      :(site.src.kind==="TABLE_X"||site.src.kind==="FROM_X")?"X":null;
    /* 交叉见证（头注 ★）：被引用的那条 def 在它自己指令末尾观测到的寄存器值，必须等于
     * 写入时刻同一个寄存器的值。不等 ⇒ 中间漏记了一次赋值（NMI 打断配对），归属作废。*/
    /* 见证执行计数（P5b39）：修好索引后「否证」的正确读数就是 0，于是"把见证关掉"在绿串上
     * 和"见证在跑且确实干净"长得一模一样（与 C3 恒真判据同一条教训）。所以除了钉"否证=0"，
     * 还必须钉"这条见证在本带真的比对了 N 次"——关掉见证 ⇒ N=0 ⇒ 本条立刻红（变异 MA 的靶子）。*/
    const staleX=(g,now)=>{ witnessN++;
      return (g.how==="def"&&g.obs!==undefined)?(g.obs!==now)
        :((g.how==="entry"||g.how==="entry-outer")&&(g.val!==now)); };
    if(site.md==="A"||site.idx==="X"){ const gX=giverOf("X",own); L.xg=staleX(gX,cpu.x)?"stale":gX.how;
      if(L.xg==="stale") xStale.push({side:"X",f:frame,slot:L.slot,site:L.site,defPh:hex5(gX.ph),
        defTxt:gX.txt,defOwn:gX.own,gave:gX.obs,now:cpu.x});
      L.xgPh=gX.ph===undefined?null:hex5(gX.ph); L.xgTxt=gX.txt||null; L.xgOwn=gX.own||null;
      L.xgSrc=gX.psrc||gX.why||null; L.xgWeak=gX.weak===undefined?null:gX.weak;
      L.xgVal=(gX.how==="entry"?gX.val:(gX.obs===undefined?cpu.x:gX.obs)); }
    if(needIdx){ const g=giverOf(needIdx,own); L.vreg=needIdx; L.g=staleX(g,(needIdx==="Y"?cpu.y:cpu.x))?"stale":g.how;
      if(L.g==="stale") xStale.push({side:needIdx,f:frame,slot:L.slot,site:L.site,defPh:hex5(g.ph),
        defTxt:g.txt,defOwn:g.own,gave:g.obs,now:(needIdx==="Y"?cpu.y:cpu.x)});
      L.gPh=g.ph===undefined?null:hex5(g.ph); L.gTxt=g.txt||null; L.gOwn=g.own||null;
      L.gSrc=g.psrc||g.why||null; L.gWeak=g.weak===undefined?null:g.weak;
      L.gVal=(g.how==="entry"?g.val:(g.obs===undefined?(needIdx==="Y"?cpu.y:cpu.x):g.obs));
      L.gOk=(g.how==="def"?g.ok:null); }
    /* 顺序不能反：写成 `{t:"NEG",...L}` 会让 spread 把 t 覆写回 "W"，
     * 反例记录混进装载事件里 ⇒ negs 恒空、C3 变成恒真判据（本件初版就是这么错的，
     * 由变异 MC「表体读数 +1」暴露：那跑装载事件凭空从 869 涨到 938＝69 条反例被当成事件数了两遍）。*/
    if(L.predok===0) logs.push({...L,t:"NEG"}); }
  shadow[addr-D316]=value;   // 影子重放：本件看到的每一次 $0316 写入都推进影子
  wEv++;
  if(!L.own){ foreignW++; }
  else { ownWEv++; if(!site){ siteMissW++; const k=(L.ip)+" @"+(own||"?"); missBy[k]=(missBy[k]||0)+1; } }
  logs.push(L); return ow(addr,value); };
/* ── ⑤ 影子重放（C6：只由 W 事件重建七槽，与帧末实读逐帧互校）───────────────── */
const shadow=new Array(NSLOT).fill(null);
let shadowCmp=0, shadowBad=0; const shadowBadWhere=[];
for(let f=0;f<N;f++){ frame=f;
  if(f===S0) for(let i=0;i<NSLOT;i++) shadow[i]=m[D316+i];
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;   // poke 写是 [[addr,val],…] 位置对
  ours.frame();
  if(inWin(f)){ for(let i=0;i<NSLOT;i++){ const now=m[D316+i];
      if(shadow[i]===null){ shadow[i]=now; continue; }
      shadowCmp++;
      if(shadow[i]!==now){ shadowBad++; if(shadowBadWhere.length<6)
        shadowBadWhere.push("f"+f+" slot"+i+" 影子"+shadow[i]+" 实读"+now); } } } }
/* ── 报告（stdout 必须确定性：不印时间、不印绝对路径）─────────────────────────── */
const ev=logs.filter((l)=>l.t==="W"&&l.own&&l.site!=="?");
const negs=logs.filter((l)=>l.t==="NEG");
const kev=logs.filter((l)=>l.t==="K");
const byKind={},bySite={},byGiver={},byXGiver={};
for(const L of ev){ byKind[L.kind]=(byKind[L.kind]||0)+1;
  const k=L.site+" "+L.kind; bySite[k]=(bySite[k]||0)+1;
  if(L.vreg){ const gk=L.kind+" ← "+L.vreg+"给="+(L.g==="entry"||L.g==="entry-outer"?"入口带入"
      :L.g==="def"?(L.gPh+" "+L.gTxt)
      :("被否证(候选 "+L.gPh+" "+L.gTxt+" 观测"+L.gVal+"≠写入"+(L.vreg==="Y"?L.y:L.x)+")"))
      +"@"+(L.gOwn||"?"); byGiver[gk]=(byGiver[gk]||0)+1; }
  if(L.xg){ const xk=L.kind+" ← X给="+(L.xg==="entry"||L.xg==="entry-outer"?"入口带入"
      :L.xg==="def"?(L.xgPh+" "+L.xgTxt)
      :("被否证(候选 "+L.xgPh+" "+L.xgTxt+" 观测"+L.xgVal+"≠写入"+L.x+")"))
      +"@"+(L.xgOwn||"?"); byXGiver[xk]=(byXGiver[xk]||0)+1; } }
/* 装载→内核咬合：按执行流顺序，同槽最近一次装载的预测值必须就是下一条 K 读到的 d */
const lastLoad=new Array(NSLOT).fill(null);
let bite=0, biteBad=0; const biteBadWhere=[]; let kStaleSeed=0;
const evs=logs.slice().sort((a,b)=>a.s-b.s);
for(const L of evs){ if(L.t==="NEG") continue;
  if(L.t==="W"){ lastLoad[L.slot]={s:L.s,site:L.site,kind:L.kind,pred:L.pred,v:L.v}; continue; }
  if(L.t==="K"){ const P=lastLoad[L.slot]; if(!P){ kStaleSeed++; continue; }
    bite++; if(P.v!==L.d){ biteBad++; if(biteBadWhere.length<6)
      biteBadWhere.push("f"+L.f+" slot"+L.slot+" 最近装载"+P.site+"→"+P.v+" K 读到"+L.d); } } }
/* v3 golden K 多重集（按执行流序）双向对拍 */
const GP=path.join(W,"tapes/trace_play1_v3.jsonl");
let gm=0, gx=0, goldenPresent=0; const gmiss=[], xmiss=[];
if(fs.existsSync(GP)){ goldenPresent=1;
  const seen=new Map(), mine=new Map();
  for(const line of fs.readFileSync(GP,"utf8").split("\n")){ if(!line) continue; const r=JSON.parse(line);
    if(!r.mev) continue;
    for(const tok of r.mev.split(";")){ if(!tok||tok[0]!=="K") continue; const p=tok.split(":");
      const sl=parseInt(p[0].slice(1),10), th=parseInt(p[1].slice(0,2),16), d=parseInt(p[1].slice(2),16);
      if(r.f<S0||r.f>=S1) continue; const k="s"+sl+"/"+th.toString(16)+"/"+d;
      seen.set(k,(seen.get(k)||0)+1); } }
  for(const L of kev){ const k="s"+L.slot+"/"+L.th.toString(16)+"/"+L.d; mine.set(k,(mine.get(k)||0)+1); }
  for(const [k,n] of seen){ const mm=(mine.get(k)||0)-n; if(mm<0) gmiss.push(k+"×"+(-mm)); else gm+=mm; }
  for(const [k,n] of mine){ if(!seen.has(k)) xmiss.push(k+"×"+n); else gx+=n; } }
/* 已发表逐站计数（P5b28 §5 [D2]，play1 带 3227–6000 窗）*/
const P5B28={ "ph$081ce":721,"ph$08204":69,"ph$0826e":10,"ph$087ce":4,"ph$08812":3,"ph$08e5a":4,"ph$083db":1 };
const pubDiff=[]; for(const [ph,n] of Object.entries(P5B28)){ const got=bySite[ph+" "+SITE.get(parseInt(ph.slice(3),16)).src.kind]||0;
  if(got!==n) pubDiff.push(ph+" 已发表"+n+" 本件"+got); }
const defTot=[0,1,2,3].map((k)=>defHit.A[k]+defHit.X[k]+defHit.Y[k]);
const unattr=ev.filter((L)=>(L.vreg&&L.g==="UNATTRIBUTED")||(L.xg&&L.xg==="UNATTRIBUTED"));
const unattrV=ev.filter((L)=>L.vreg&&L.g==="UNATTRIBUTED");
const vStale=xStale.filter((e)=>e.side!=="X").length;
/* P5b38 钉的是「19 例被否证＋落点指纹」；P5b39 起被否证必须为 0，改钉「NMI 出口 tax 恢复」
 * 这条真实归属的例数与逐站指纹（同一笔提交里改，工具里红条消息已写这条纪律）。*/
const X_STALE_OLD_FP="ph$081ce×1 ph$08204×4 ph$083db×1 ph$08c94×13 || "
  +"ph$140a8 dex $0a8a@spawn_dispatch_8026×13 ph$1d0d0 dex $e410@mirror_sort_oam_y×1 "
  +"ph$1d128 inx $3898@mirror_sort_oam_y×5";
/* 「栈上现场恢复」这一类 X 给出者＝中断/长调用桥用 `pla`+`tax` 把 X 装回中断前的槽号。
 * P5b38 那 19 例被否证的槽号，修好索引后全部落在这两个站上（5＋14），逐站分布与旧指纹同形。*/
const RESTORE_OWN=new Set(["nmi_handler","far_rts_bridge"]);
const RESTORE_TAX_N=19;
const RESTORE_SITE_FP="ph$081ce×1 ph$08204×4 ph$083db×1 ph$08c94×13";
const RESTORE_GIVER_FP="ph$1ec24 tax $4068@nmi_handler×5 ph$1ff52 tax $cd68@far_rts_bridge×14";
/* 合成补记的缺口清单钉子（C11）＝主窗实测：静态 def 索引真实漏记的 6 类助记符@例程、共 40,554 条。*/
const SYNTH_N=40554;
const SYNTH_FP="A|and@obj_anim_table_scan_8aac×174 A|lda@mmc3_r6_latch2_gated_fefd×794"
  +" A|lda@obj_anim_table_scan_8aac×154 X|tsx@far_rts_bridge×36559"
  +" Y|dey@delay_calibrated×1418 Y|tay@ppu_stream_update×1455";
/* 槽号侧旁证钉子（C12）＝主窗 869 次 X 索引装载写入，X 全部等于机器当下 `$19`。*/
const X_EQ_R19_N=869;
/* 交叉见证实际比对次数＝主窗实测 948 ＝ 槽号侧 869 ＋ 值侧 79（两条侧各自一次）。*/
const WITNESS_N=948;
const NMI_TAX_FP="ph$081ce×1 ph$08204×4 ph$083db×1 ph$08c94×13";
const predNull=ev.filter((L)=>L.pred===null).length;
const A=[]; const OBS=[];
const chk=(id,ok,msg)=>{ A.push({id,ok:!!ok,msg}); };
const EMPTY="　★样本=0 ⇒ 本条是空判据（只说明本窗没这类事件，不构成「已证不可分辨」）";
chk("C1 被本件用作依据的 def 必须预测==实际且全部可算",useDef[2]===0&&useDef[3]===0,
  "用作依据="+useDef[0]+" 预测=实际="+useDef[1]+" 预测≠实际="+useDef[2]+" 不可算="+useDef[3]
  +(useDefBad.length?" 前 6 条="+useDefBad.join(" | "):"")+(useDef[0]?"":EMPTY)
  +"　※全机 def 自检只登记不判定（头注 C1）：执行="+defTot[0]+" 预测=实际="+defTot[1]
  +" 预测≠实际="+defTot[2]+" 不可算="+defTot[3]);
chk("C2 值侧索引寄存器全部有归属，且归属未被写入时刻现场否证",unattrV.length===0&&vStale===0,
  "装载事件="+ev.length+" 带值侧索引的="+ev.filter((L)=>L.vreg).length
  +" 值侧无归属="+unattrV.length+" 值侧被否证="+vStale
  +"（入口带入这条本身可证伪：它的断言是「入口→写入之间没有任何给该寄存器赋值的指令执行过」）");
{ const stX=xStale.filter((e)=>e.side==="X");
  const bySite={},byDef={}; for(const e of stX){ bySite[e.site]=(bySite[e.site]||0)+1;
    const k=e.defPh+" "+e.defTxt+"@"+e.defOwn; byDef[k]=(byDef[k]||0)+1; }
  const oldFp=Object.entries(bySite).sort().map(([k,v])=>k+"×"+v).join(" ")+
    " || "+Object.entries(byDef).sort().map(([k,v])=>k+"×"+v).join(" ");
  /* 栈上现场恢复归属＝X 的给出者是中断出口/长调用桥里那条 tax（P5b39 的新口径）*/
  const nmiTax=ev.filter((L)=>L.xg==="def"&&/^tax/.test(L.xgTxt||"")&&RESTORE_OWN.has(L.xgOwn));
  const nbySite={},nbyGiver={};
  for(const L of nmiTax){ nbySite[L.site]=(nbySite[L.site]||0)+1;
    const g=L.xgPh+" "+L.xgTxt+"@"+L.xgOwn; nbyGiver[g]=(nbyGiver[g]||0)+1; }
  const nmiFp=Object.entries(nbySite).sort().map(([k,v])=>k+"×"+v).join(" ");
  const giverFp=Object.entries(nbyGiver).sort().map(([k,v])=>k+"×"+v).join(" ");
  if(TAPE==="tape_play1"&&S0===3227&&S1===6000)
    chk("C8 槽号 X 归属不得被写入时刻现场否证（P5b39 口径＝0 例），且栈上现场恢复归属钉住（"
      +RESTORE_TAX_N+" 例，逐站与逐给出者两条指纹一致）",
      stX.length===0&&xStale.filter((e)=>e.side!=="X").length===0
      &&witnessN===WITNESS_N
      &&nmiTax.length===RESTORE_TAX_N&&nmiFp===RESTORE_SITE_FP&&giverFp===RESTORE_GIVER_FP,
      "槽号否证="+stX.length+" 值侧否证="+xStale.filter((e)=>e.side!=="X").length
      +"　交叉见证实际比对="+witnessN+"(钉 "+WITNESS_N+")"
      +"　现场恢复归属="+nmiTax.length+"(钉 "+RESTORE_TAX_N+") 逐站="+nmiFp+"(钉 "+RESTORE_SITE_FP+")"
      +" 逐给出者="+giverFp+"(钉 "+RESTORE_GIVER_FP+")"
      +(stX.length?" 旧口径落点="+oldFp+"（对照 P5b38 已发表指纹 "+X_STALE_OLD_FP+"）":"")
      +"　※机理已换：旧 19 例是**索引里根本没有 tax→X**（`tax` 被记成 A 的 def）导致归属退化成"
      +"NMI 体内更早的 dex/inx；现在 X 链看得到那条 `tax`，19 例全部归到中断出口 ph$1ec24（5 例）"
      +"与长调用桥 ph$1ff52（14 例）的现场恢复上，否证 0 例。"
      +"例数或任一指纹一变就红：def 索引口径变了、或换了带，都要在同一笔提交里改本条与 evidence"
      +"（覆盖被关掉时本条必红＝变异 MG 的靶子）");
  else OBS.push("C8 只登记不判定（钉数只对 tape_play1 窗 3227..5999 有效）：本跑槽号否证="
    +stX.length+" 值侧否证="+xStale.filter((e)=>e.side!=="X").length
    +" 交叉见证比对="+witnessN+" 现场恢复归属="+nmiTax.length+" 明细="+
    stX.slice(0,4).map((e)=>"f"+e.f+" "+e.site+"←"+e.defPh+" 给"+e.gave+"≠写"+e.now).join(" ")); }
/* C10（P5b39 新增，不变式不依赖钉数）：配对有效的寄存器写要么在索引里、要么能被合成补记，
 * 且补记的预测必须与实际一致——这三件事合起来就是「def 层对 A/X/Y 不再有静默盲区」。
 * 「配对断裂」只登记：它是 NMI/RTI 机制固有的，真造成错误归属时由 C8 的交叉见证判定。*/
{ const gap=blind["索引缺位(未补记)"], unk=blind["改值原因未知"], brk=blind["配对断裂"];
  const sum=(o)=>Object.values(o).reduce((a,b)=>a+b,0);
  chk("C10 def 层对 A/X/Y 无静默盲区（未补记=0、改值原因未知=0、合成补记预测==实际）",
    sum(gap)===0&&sum(unk)===0&&synthBad.length===0,
    "合成补记="+synthTot+" 其中预测≠实际="+synthBad.length+(synthBad.length?" 前 4 条="+synthBad.slice(0,4).join(" | "):"")
    +"　索引缺位(未补记)="+sum(gap)+JSON.stringify(gap)
    +"　改值原因未知="+sum(unk)+JSON.stringify(unk)
    +"　配对断裂(只登记)="+sum(brk)+" 前 8 类="
    +JSON.stringify(Object.entries(brk).sort((a,b)=>b[1]-a[1]).slice(0,8))
    +(synthTot+sum(gap)+sum(unk)+sum(brk)?"":"　★四类全为 0 ⇒ 本条是空判据（本带没抓到任何盲区）")); }
/* C11（P5b39 新增）：合成补记补的是**哪些**静态缺口，必须钉住——出现新的助记符/例程
 * ＝静态索引又漏了新东西（或本批的覆盖被关掉），都要红。只对主窗判定。*/
if(TAPE==="tape_play1"&&S0===3227&&S1===6000){
  const fp=Object.entries(synth).sort().map(([k,v])=>k+"×"+v).join(" ");
  const sum=(o)=>Object.values(o).reduce((a,b)=>a+b,0);
  chk("C11 合成补记的缺口清单钉住（助记符@例程×例数逐条一致）",
    fp===SYNTH_FP&&sum(synth)===SYNTH_N,
    "本跑="+sum(synth)+" 条（钉 "+SYNTH_N+"）明细="+fp+"（钉 "+SYNTH_FP+"）"
    +"　※这些是静态 def 索引真实漏记的指令：助记符没登记（tsx 不在 DEFR.X）、"
    +"或 span 起点对齐错位（walk 从 ph$1ff00 起步把 `lda #$8d` 那里偏掉一字节）；"
    +"清单一变就红，且必须与 evidence 同笔改");
} else OBS.push("C11 只登记不判定（缺口清单只对 tape_play1 窗 3227..5999 钉数）：本跑合成补记="
    +synthTot+" 明细="+JSON.stringify(synth));
chk("C3 复算值==写入值",negs.length===0,
  "可判定="+(ev.length-predNull)+" 不可判定="+predNull+" 反例="+negs.length
  +(negs.length?" 前 4 条="+negs.slice(0,4).map((L)=>L.site+"/"+L.kind+" f"+L.f+" pred="+L.pred+" 写入="+L.v).join(" "):""));
const tblReads=ev.filter((L)=>L.tblExpr), tblCrossBad=tblReads.filter((L)=>L.tblImg!==L.tblLive||L.tblWay!=="same-window");
chk("C4a 表体区间在带内不可被改写（总线写 0 笔）",tableRangeWrites===0,
  "表体区间 "+(TBLRANGES.map((r)=>"$"+r.lo.toString(16)+"..$"+(r.hi-1).toString(16)).join("/")||"(本站表无 TABLE_* 站)")
  +" 带内总线写="+tableRangeWrites+(tableRangeWrites?" 写手="+JSON.stringify(tableRangeWriters):"")
  +"（区间放宽到整页：只会误报不会漏报）");
chk("C4b 表读样本逐例交叉见证 0 失配（PRG 镜像字节 vs 机器当下 physOf/readByte）",
  tblCrossBad.length===0,
  "表读样本="+tblReads.length+" 不符="+tblCrossBad.length+(tblReads.length?"":EMPTY)
  +(tblCrossBad.length?" 前 4 条="+tblCrossBad.slice(0,4).map((L)=>"f"+L.f+" "+L.tblLog.toString(16)
    +" 镜像"+L.tblImg+" 机器"+L.tblLive+"/"+L.tblWay).join(" "):""));
chk("C5 装载→同槽下一条内核入口的 d 咬合",biteBad===0,
  "咬合="+bite+" 不符="+biteBad+(biteBadWhere.length?" 前 4 条="+biteBadWhere.join(" "):"")
  +"（K 之前该槽从无装载记录＝带内起点播种，单独计="+kStaleSeed+"）"+(bite+kStaleSeed?"":EMPTY));
chk("C5b 与 v3 golden 的 K 多重集双向缺失 0",goldenPresent===1&&gmiss.length===0&&xmiss.length===0,
  goldenPresent?("golden 侧命中="+gx+" 本件多出="+xmiss.length+" golden 未被应答="+gmiss.length
    +" 本件 K="+kev.length+"（按执行流序，不按帧桶）"+(kev.length?"":EMPTY)):("golden 不存在:"+GP));
chk("C6 影子重放逐帧零分叉",shadowBad===0,
  "比较槽帧="+shadowCmp+" 分叉="+shadowBad+(shadowBadWhere.length?" 前 4 处="+shadowBadWhere.join(" | "):""));
if(TAPE==="tape_play1"&&N===6000)
  chk("C9 全带（不限窗 0..5999）$0316 写入口径与 P5b8 已发表对账",
  allW===879&&allOwn===872&&allForeign===7&&allSites.size===18,
  "全带写入="+allW+"(已发表 879) 本数组="+allOwn+"(推得 872) 同址异变量="+allForeign
  +"(已发表 ph$1fd7b page4_fill_shift 7 笔) 本数组写站数="+allSites.size+"(已发表 19 站＝18+那条间接写)");
else OBS.push("C9 只登记不判定（全带对账要跑满 tape_play1 的 6000 帧才有意义）：本跑 tape="+TAPE
    +" frames="+N+" 全带写入="+allW+" 本数组="+allOwn+" 同址异变量="+allForeign+" 本数组写站="+allSites.size);
if(TAPE==="tape_play1"&&S0===3227&&S1===6000)
  chk("C7 逐站计数与 P5b28 §5 已发表数对拍",pubDiff.length===0,
    "对拍站数="+Object.keys(P5B28).length+" 不符="+pubDiff.length+(pubDiff.length?" 明细="+pubDiff.join(" "):""));
else OBS.push("C7 只登记不判定：P5b28 §5 那张逐站表只对 tape_play1 窗 3227..5999 有效，本跑 tape="
    +TAPE+" 窗 "+S0+".."+(S1-1)+"（boot 窗里七站全 0 是正常现象，不是异常，也不是「已证不可分辨」）；本件逐站="
    +(Object.entries(bySite).sort().map(([k,v])=>k+"×"+v).join("  ")||"(带内无装载事件)"));
console.log("== P5b38 装载事件两级值链（tape="+TAPE+" 帧窗 "+S0+".."+(S1-1)+"）==");
console.log("[总线] $0316 写入="+wEv+" 本数组="+ownWEv+" 同址异变量="+foreignW
  +" 站表未覆盖="+siteMissW+(siteMissW?" 明细="+JSON.stringify(missBy):""));
console.log("[登记] 全机 def 自检缺口归类（只登记，不作判据；区域分类照抄 selector_life）="
  +JSON.stringify([...defGap.entries()].sort((a,b)=>(b[1]-a[1])||(a[0]<b[0]?-1:1))));
for(const e of defGapEx) console.log("       例 "+e);
console.log("[登记] 带内对 $8000-$9FFF 的总线写="+romWinWrites
  +"（其中 MMC3 命令/数据口 $8000/$8001/$A000/$A001="+romMmcPortWrites
  +"）＝正常机器行为，不作判据；写手 top8="+topN(romWriters,8));
console.log("[登记] 全带（帧 0.."+(N-1)+"，不限窗）$0316 写入="+allW+" 本数组="+allOwn
  +" 同址异变量="+allForeign+" 本数组写站="+allSites.size+" 个站址");
console.log("[登记] def 索引覆盖（P5b39 头注 ★）="+(TAXFIX?"开":"关（--no-taxfix，只该出现在变异跑里）")
  +" 命中 mn==\"tax\" 条目="+taxRecords+" 实际改成 X 的="+taxFixed
  +"　⇒ 未动 selector_static.js（已发表工具 selector_life 共用，勘正另开一批）");
{ const sum=(o)=>Object.values(o).reduce((a,b)=>a+b,0);
  console.log("[登记] 寄存器写侧合计 A="+blindTot.A+" X="+blindTot.X+" Y="+blindTot.Y
    +"；合成补记（synth="+(SYNTH?"开":"关（--no-synth，只该出现在变异跑里）")+"）="+synthTot
    +" 明细="+JSON.stringify(Object.entries(synth).sort((a,b)=>b[1]-a[1]))
    +"；未补记="+sum(blind["索引缺位(未补记)"])+" 改值原因未知="+sum(blind["改值原因未知"])
    +" 配对断裂="+sum(blind["配对断裂"]));
  for(const e of blindEx) console.log("       例 "+e); }
{ const xi=ev.filter((L)=>L.xg); const ok=xi.filter((L)=>L.x===L.r19).length;
  const badBy={}; for(const L of xi) if(L.x!==L.r19) badBy[L.site+" x="+L.x+" $19="+L.r19]
    =(badBy[L.site+" x="+L.x+" $19="+L.r19]||0)+1;
  if(TAPE==="tape_play1"&&S0===3227&&S1===6000)
    chk("C12 槽号侧旁证：每一次 X 索引装载写入，X 都等于机器当下 `$19`（钉 "+X_EQ_R19_N+"/"+X_EQ_R19_N+"）",
      ok===X_EQ_R19_N&&xi.length===X_EQ_R19_N,
      "相等="+ok+"/"+xi.length+" 不等的站="+(Object.keys(badBy).length?JSON.stringify(badBy):"(无)")
      +"　※这条只证「写入用的槽号＝扫描派发器当下那个槽变量 `$19`」，**不证**槽号是谁给 X 的、"
      +"也不证 `$19` 自己从哪来（`$19` 的写手名册未取全，登记为开放项）；"
      +"把它当『槽号来源已证』就是越界（变异 MI＝把比较对象换成 Y，本条立刻红，证明它在真比）");
  else OBS.push("C12 只登记不判定（钉数只对 tape_play1 窗 3227..5999 有效）：本跑 X==$19 的="
    +ok+"/"+xi.length+" 不等的站="+(Object.keys(badBy).length?JSON.stringify(badBy):"(无)")); }
console.log("[登记] 被写入时刻现场否证的归属="+xStale.length
  +"（值侧="+xStale.filter((e)=>e.side!=="X").length+" 槽号侧="+xStale.filter((e)=>e.side==="X").length
  +" 两级 UNATTRIBUTED 合计="+unattr.length+"）前 4 例="+xStale.slice(0,4).map((e)=>"f"+e.f+" "+e.side+" "+e.site+"←"+e.defPh+" 给"+e.gave+"≠写"+e.now).join("  "));
console.log("[一级] 装载站取数形态分布="+JSON.stringify(byKind));
console.log("[一级] 逐站="+Object.entries(bySite).sort().map(([k,v])=>k+"×"+v).join("  "));
console.log("[二级] 值侧索引寄存器的给出者：");
for(const [k,v] of Object.entries(byGiver).sort()) console.log("    "+k+" ×"+v);
console.log("[二级] 槽号 X 的给出者：");
for(const [k,v] of Object.entries(byXGiver).sort()) console.log("    "+k+" ×"+v);
console.log("[二级] 值侧给出方式合计="+JSON.stringify(ev.reduce((o,L)=>{ if(L.vreg) o[L.g]=(o[L.g]||0)+1; return o; },{}))
  +" 槽号给出方式合计="+JSON.stringify(ev.reduce((o,L)=>{ if(L.xg) o[L.xg]=(o[L.xg]||0)+1; return o; },{})));
const constSamples=Object.entries(bySite).filter(([k])=>/CONST$/.test(k))
  .map(([k,v])=>{ const ph=k.split(" ")[0];
    return ph+"=#$"+SITE.get(parseInt(ph.slice(3),16)).src.val.toString(16)+"×"+v; }).join("  ");
console.log("[常量站带内样本] "+(constSamples||"(带内无常量站样本)"));
console.log("[其它] 逐站形态计数（去重前）="+Object.entries(bySite).filter(([k])=>/CONST$/.test(k))
      .map(([k,v])=>{ const ph=k.split(" ")[0]; return ph+"=#$"+SITE.get(parseInt(ph.slice(3),16)).src.val.toString(16)+"×"+v; })
      .join("  "));
console.log("[内核] K 入口="+kev.length+"（其中 d=0 "+kev.filter((L)=>L.d===0).length
  +"）；装载事件按形态消费侧咬合见 C5");
for(const o of OBS) console.log("OBS  "+o);
let bad=0; for(const a of A){ if(!a.ok) bad++; console.log((a.ok?"PASS ":"FAIL ")+a.id+" :: "+a.msg); }
console.log("断言 "+A.filter((a)=>a.ok).length+"/"+A.length+" PASS"+(bad?" ✗ 有 "+bad+" 条不成立":""));
if(arg("--json",null)) fs.writeFileSync(arg("--json"),logs.filter((l)=>l.t!=="NEG").map((l)=>JSON.stringify(l)).join("\n")+"\n");
if(bad) process.exitCode=1;
