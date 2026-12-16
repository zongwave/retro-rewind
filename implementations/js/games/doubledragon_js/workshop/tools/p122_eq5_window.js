"use strict";
/* P5b122 细判值 05 的「装载窗口 vs 决策窗口」——宽窗自然取证（纯取证·零规则落地：
 *   不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、不新增 Rust 事实；
 *   implementations/rust/** 与 specs/gamediff／idiom／tapes／已发表 tools 零改动零 stage；sabotage／swashbuckler 未触碰）
 *
 * 题面（承接 P5b120／P5b121）：
 *   P5b120 把 `mode_state_remap_89b3` 的触发面收敛到细判 `$8332 LDA $0361,X / AND #$7F / CMP #$05`，
 *   六个窄窗里细判现场 `&$7F` 只取 `00/06/08`，`JSR $89B3` 0 次；
 *   P5b121 又证明 advL4 里 `0x05` 确实写进过 `$0361,s0`（f=10072），但 16 次细判现场无一落在该窗口
 *   ⇒「装载窗口」与「决策窗口」错开。那条结论是**人工逐笔**对的。
 *   本批做两件事：
 *     Q1 把窗口拉宽（六带尽量跑到带尾），问自然带内是否出现过 `&$7F==5` 的细判现场（不加探针）；
 *     Q2 把「每一次把 `&$7F` 变成 5 的写入」到「下一次同槽细判」的距离做成**工具自动逐笔读数**，
 *        不再依赖人工翻样本。
 *
 * 仪器＝两套独立观测量在同一次运行里对撞：
 *   A 控制流侧（承 P5b120 挂钩口径，只挂已实测能派发的块入口）：
 *     L5 ph$10318 体首 / L6 ph$10330 旁路 / N0 ph$10332 细判取数前 / L7 ph$10339 BEQ / L8 ph$10395 JSR / L9 ph$109b3 体入口 / A0 ph$10398 返回
 *   B 写侧（承 P5b121 通道口径）：`bus.write` 观察 `$0361..$0367` 七格，写事件 PC 是 **post**，
 *     回看 1..3 字节按写指令自己的寻址形态复算 ea（含间址族），复算不出记 na 单列。
 *   两套观测量共用一条**单调全局序号 GSEQ**（每次通道写、每个挂钩命中、每次探针摆值都占一号），
 *   于是「写入 → 值生效区间 → 细判读数」可以在同一条序上求交，不必按帧桶近似（跨 VBlank 长链不误配）。
 *
 * 值生效区间（离线重建）：同一格相邻两次发生事件 `[g_k, g_{k+1})` 构成一个区间，值＝第 k 次发生后的值；
 *   复位另发一条 kind=boot 的发生事件，区间不跨复位取旧值。每次 N0 细判读数落进唯一区间。
 *
 * 证人（谁证明什么；★基线里 0==0 的格子不冒充证据，见 `vacuous` 字段）：
 *   C1..C4 同 P5b120（旁路／细判／JSR／体入口四条计数互相咬合；C4 在探针带按写入**前**现场预测 ⇒ 预期红，见 expected_fail_when_forced）
 *   C5 [N0 中 and7f==5 的笔数] == [L7 BEQ 走向 8395 的笔数] == [L8]   （值读数 vs 控制流走向·两条独立腿）
 *   C6 [N0] == [L7]                                                   （两个挂钩口径互相咬合）
 *   W1 na==0；W2 帧末变化全部有同帧通道写；W3 在线归因无 STALE；
 *   W4 离线区间值 == 该区间内细判读到的值（逐笔）；
 *   W5 在线归因（LAST 映射）与离线区间重建逐笔同一（同一发生事件号）；
 *   W6 不存在"先于该格第一次发生事件"的读数；W7 落在 &7F==5 区间内的读数笔数 == 读到 &7F==5 的笔数；
 *   W8 带内 pokes 不触及观察格（否则本工具的区间口径不适用，必须报出来）；
 *   W9 三个主挂钩（L5／N0／L7）命中非零（挂钩装了没命中＝P5b121 的假绿陷阱）。
 *
 * 正对照（"两边都对得上"本身不算证据）：
 *   PC `--force361=05 --scope=window`：在 N0 之前把 `$0361,x` 摆成 05（探针写＝直写 ram，另记 kind=planted_write，
 *   紧随还原记 kind=planted_restore）⇒ C5／W7 必须从 0 变非零（＝这台仪器看得见 05 现场），
 *   L8／L9 必须非零（＝除这一格外链路本来通着）。
 * 突变反证（证人必须有牙，跑红＝正常口径有效）：
 *   `--mutate=blindchannel` 通道写不进发生事件表 ⇒ W2／W4 必须红；
 *   `--mutate=stalelast`    在线 LAST 不更新          ⇒ W3／W5 必须红；
 *   `--mutate=lagocc`       离线区间回退一格          ⇒ W4 必须红；
 *   `--mutate=blindhead`    体首挂钩命中但挂钩侧序号不推进（＝模拟挂钩被完全旁路）⇒ C14 必须红；
 *   `--mutate=fakepred`     入边一律记成假站 ph$00000  ⇒ C10 必须红（＝C10 认得"不合法的入边"）；
 *   `--mutate=blindheadedge` 边侧体首退休不计数且挂钩侧序号不推进 ⇒ C11／C13／C14 必须红；
 *   `--mutate=blindrti`     入边不跨 handler 复原（rti 出口照记）⇒ 有 rti 复原样本的带上 C10 必须红。
 *
 * 用法: node tools/p122_eq5_window.js --tape=tapes/tape_play1.json --from=0 --frames=6000 [--out=文件]
 *        [--mode=passthrough|idle] [--cap=300] [--force361=05 --scope=window] [--mutate=blindchannel|stalelast|lagocc|blindhead|fakepred|blindheadedge|blindrti]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const P=SS.P;
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
/* ★参数守卫：本工具只收 --k=v。位置参数（例如把 tape 路径漏写成不带 --tape=）会被 arg() 忽略、
 *   静默退回缺省 tape＝一次假绿（本批首跑真的踩到：六带全成了 play1）。见到就抛，不许静默。 */
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数（本工具只收 --k=v）："+POS.join(" "));
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const CAP=parseInt(arg("cap","300"),10);
const SCOPE=arg("scope","window");
if(["window","wide"].indexOf(SCOPE)<0) throw new Error("bad --scope");
const MUT=arg("mutate",null);
if(MUT!==null&&["blindchannel","stalelast","lagocc","blindhead","fakepred","blindheadedge","blindrti"].indexOf(MUT)<0) throw new Error("bad --mutate");
const FORCEV=arg("force361",null);
const FORCE=FORCEV===null?null:parseInt(FORCEV,16);
if(FORCE!==null&&!(FORCE>=0&&FORCE<=255)) throw new Error("bad --force361");
const OCC5CAP=parseInt(arg("occ5cap","4000"),10);
/* 探针摆值（kind=planted_write）在 05 探针带会每笔都进表：整条带几千笔会把产物撑到 MB 级，
 *   而它只是"仪器看得见 05"的存在性证人，留 PLANTCAP 笔样本＋总笔数就够。自然带（无探针）不受此项影响。 */
const PLANTCAP=parseInt(arg("plantcap","60"),10);
const BLO=0x0361,NCELL=7;
const CELLS=Array.from({length:NCELL},(_,i)=>BLO+i);
const WATCH=new Set(CELLS);
const NAME=(a)=>"s"+(a-BLO);
const STORE=new Set(["sta","stx","sty"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
let ram=null,cpu=null,CUR=0,GSEQ=0,boots=0;
const TOT={},HIST={},CNT={},HITS={},HOOKED=[],NOHIT=[];
const T=k=>TOT[k]=(TOT[k]||0)+1;
const INC=k=>CNT[k]=(CNT[k]||0)+1;
const bump=(g,k)=>{const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const sortedHist=g=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>parseInt(a,16)-parseInt(b,16)).reduce((m,k)=>(m[k]=o[k],m),{});};
/* 发生事件表（每格一条单调序列）＋细判读数表（每格一条）＋在线 LAST 映射 */
const OCC=CELLS.map(()=>[]),READS=CELLS.map(()=>[]),READS_OUT=[],LAST=new Map();
let ROWS=0,NA=0,pokeTouch=0,pending=null,FRAME_WRITES=new Set();
function eaOf(d,x,y){ switch(d.md){
  case "z": return d.zp;
  case "X": return (d.zp+x)&0xff;
  case "Y": return (d.zp+y)&0xff;
  case "a": return d.abs;
  case "A": return (d.abs+x)&0xffff;
  case "B": return (d.abs+y)&0xffff;
  case "J": { const b=ram[d.zp]|(ram[(d.zp+1)&0xff]<<8); return (b+y)&0xffff; }
  case "I": { const z=(d.zp+x)&0xff,b=ram[z]|(ram[(z+1)&0xff]<<8); return (b+y)&0xffff; }
  default: return null; } }
function resolveWrite(ph,addr,x,y){
  for(let l=1;l<=3;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l) continue;
    if(!STORE.has(d.mn)&&!RMW.has(d.mn)) continue;
    const ea=eaOf(d,x,y); if(ea===null||ea===undefined||ea!==addr) continue;
    return {ip,txt:d.text,mn:d.mn,md:d.md,rmw:RMW.has(d.mn),ind:(d.md==="I"||d.md==="J")}; }
  return null; }
/* 一次"值发生"落表（kind：boot 复位／channel 通道写／planted_write 探针摆值／planted_restore 探针还原） */
function occur(cell,post,kind,ip,txt,rout,extra){
  const o=Object.assign({g:GSEQ++,f:CUR,post:h2(post),kind,ip:ip===null?null:h5(ip),txt:txt||null,rout:rout||null},extra||{});
  OCC[cell-BLO].push(o);
  if(!(MUT==="stalelast"&&kind==="channel")) LAST.set(cell,{g:o.g,kind,f:CUR,post:o.post,ip:o.ip});
  return o; }
/* ── 挂钩（只挂实测能派发的块入口；装了没命中必须进 hooks_zero_hit／W9） ───────── */
let WRAPPED=[],LASTHOOK=null;
/* ★v5f 勘正（P5b122 的 205 真因）：cpu.compiled 是跨 Machine 共享的 require 缓存表——
 *   idiom 壳格每 boot 重建（挂钩天然单层），但 codeConst 普通格（如 L8332）不重建，
 *   旧 boot 的包装会留在表上，下一次 boot 再包一层＝嵌套计数（boot_k 计 k 次）。
 *   单 boot 带免疫；多 reset 带（play_l12） rdTot 633 vs 真退休 428，差 205 全是幻影。
 *   修法＝幂等挂钩：认得自家包装（WeakSet），包装永远重绑到首次抓的干净原件上。 */
const MYWRAP=new WeakSet(),CLEANF=new Map();
function hook(ph,key,cb){ let orig=cpu.compiled[ph];
  if(MYWRAP.has(orig)){ if(!CLEANF.has(ph)) throw new Error("hook: wrapper without clean memo @"+h5(ph)); orig=CLEANF.get(ph); }
  HOOKED.push({ph,key,installed:!!orig});
  if(!orig){ NOHIT.push(key+"@"+h5(ph)); return false; }
  const w=(c)=>{ INC(key); const prev=LASTHOOK; LASTHOOK=key; if(cb)cb(prev); return orig(c); };
  MYWRAP.add(w); if(!CLEANF.has(ph)) CLEANF.set(ph,orig);
  WRAPPED.push({ph,key,fn:w}); cpu.compiled[ph]=w; return true; }
/* ★新腿（P5b122 长带撞出来的）：挂钩＝替换 cpu.compiled[ph]。若引擎在挂钩之后又往同一格
 *   写回它自己编译出来的函数，我的包装就**静默失效**＝又一种假绿。每帧末逐格核对"还是不是我那个函数"。 */
function clobberCheck(){ for(const w of WRAPPED) if(cpu.compiled[w.ph]!==w.fn){ T("clobbered"); bump("clobbered_key",w.key); } }
function raOf(){ if(!cpu||cpu.sp===undefined||cpu.sp===null) return null;
  const sp=cpu.sp&0xff, lo=ram[0x100+((sp+1)&0xff)], hi=ram[0x100+((sp+2)&0xff)];
  return (hi<<8|lo)&0xffff; }
/* ── 边侧真值（P5b122 v4）：体首退休 vs 挂钩命中，两把尺；外加跨 handler 的入边复原 ──────
 *   编译模式逐条指令都走 cpu.edge()→onEnd，此时 cpu.pc 已是**下一条指令**的地址，
 *   于是"上一拍的 post pc"＝刚退休那条指令的地址（物理格在退休那一刻就记，避免 MMC3 换行误解码）。
 *   ★本批抓到的两台仪器各自的盲区：
 *    (a) **挂钩侧**：idiom 例程在入口格装的是 shell，shell 内部循环里 `if(ph===entry) gen(c)`
 *        直调**装 shell 之前抓的原件**（boards/dd2/machine.js:128-142），所以我挂在
 *        `cpu.compiled[ph$10318]` 上的包装在"控制流在 span 内部回到体首"那一拍**不触发**，
 *        也不报错。⇒ 挂在 idiom 入口格上的挂钩计数只数到"从外部进入"的那些。
 *    (b) **边侧**：NMI 落在体首→细判之间时，"上一拍退休"是 handler 尾部的 `rti`
 *        （bank7 `$EC26` nmi_handler），不是被抢占那条指令 ⇒ 入边要跨过 handler 复原。
 *   复原方法（自校验）：`interruptSequence` 被调时记下被抢占的 pc，handler 里退休的第一条
 *   操作码 $40 且其后 pc 恰等于被抢占 pc ⇒ 认定出栈；此时入边取"进入 handler 前最后退休那条"。
 *   于是每笔细判取数四分类：both／bypass(边侧见体首、挂钩没见)／hookonly／true_orph(两边都没见)。 */
let PCPOST=null,PCPOSTPH=-1,RD_PRED=null,RD_PRED_VIA=null,L5_PRED=null;
let INBODY=new Array(7).fill(0),HEAD_EDGES=new Array(7).fill(null);
let HANDDEPTH=0,INTR_PC=null,HANDNAME=null,PRETHAND=null;   /* 标量复原模型（v4）：只做入边复原；计数闸门不看深度（v5 教训见 §边侧真值） */
let SEQ_E=0,SEQ_H=0,SEQ_F=0;
/* ★v5 勘正：原写作 new Array(NCELL)＋cpu.x&(NCELL-1)——NCELL=7 时 6 不是掩码（3&6=2），
 *   奇槽全体错位＝自家仪器造出的假孤儿（p122c 用 x&0xff 无此病，两台仪器对撞才抓到）。
 *   改 256 格直键。 */
const EHEADSEQ=new Array(256).fill(0),EHEADLAST=new Array(256).fill(0);
const HHEADSEQ=new Array(256).fill(0),HHEADLAST=new Array(256).fill(0);
const EFINESEQ=new Array(256).fill(0),EFINELAST=new Array(256).fill(0);
const CLS={both:0,bypass:0,hookonly:0,true_orph:0};
const ORPH=[];
function pcSite(p){ if(p===null||p===undefined) return "(none)";
  if(p<0x8000) return "ram"+h4(p);
  const ph=cpu.physOf(p); return ph<0?"nomap"+h4(p):h5(ph); }
function installEdgeTrace(){ const prevOnEnd=cpu.onEnd;
  cpu.onEnd=function(){ const p=cpu.pc, retired=PCPOST, rph=PCPOSTPH;
    let via=null;
    if(HANDDEPTH>0){
      if(retired!==null&&rph>=0&&P[rph]===0x40&&p===INTR_PC){ HANDDEPTH=0; via="rti:"+HANDNAME; T("hand_exit_rti"); }
      else if(retired!==null&&p===INTR_PC){ HANDDEPTH=0; via="rti_nobyte:"+HANDNAME; T("hand_exit_nobyte"); } }
    /* 口径（v5·由 p122c 两台仪器对撞定盘）：体首/细判/改道的退休一律按 phys 严格计数，
     *   **不看中断深度**——本机的 interruptSequence 把 NMI/IRQ 并进同一 $FFFE 入口且有 hijackNmi，
     *   深度栈/pop 复原与真机行为不吻合（帧栈版实测 irq_nested≈irq_seq，栈不排空＝系统性失明）。
     *   handler 内外只作读数（head_retire_inhandler 等）与 pred 复原参考，不进计数闸门。 */
    if(retired!==null){
      if(retired===0x8318&&rph===0x10318){ if(MUT!=="blindheadedge"){ T("head_edge"); bump("head_edge_x",h2(cpu.x)); EHEADSEQ[cpu.x&0xff]=++SEQ_E; } }
      else if(retired===0x8332&&rph===0x10332){ T("fine_edge_exec");
        const xs=cpu.x&0xff; EFINESEQ[xs]=++SEQ_F;
        if(EHEADSEQ[xs]<=EFINELAST[xs]){ T("fine_no_head"); bump("fine_no_head_x",h2(xs)); }
        EFINELAST[xs]=EHEADSEQ[xs]; }
      else if(retired===0x8330&&rph===0x10330&&p===0x839f){ T("divert_edge"); } }
    if(p===0x8332){ RD_PRED=(MUT==="blindrti")?rph:(via?PRETHAND:rph); RD_PRED_VIA=via; }
    else if(p===0x8318){ L5_PRED=PCPOST; }
    if(HANDDEPTH===0&&retired!==null) PRETHAND=rph;
    PCPOST=p; PCPOSTPH=cpu.physOf(p);
    if(prevOnEnd) prevOnEnd(); };
  const oirq=cpu.interruptSequence.bind(cpu);
  cpu.interruptSequence=function(vec,rdy){ T("irq_seq");
    if(HANDDEPTH>0) T("irq_nested");
    INTR_PC=cpu.pc; HANDDEPTH++; HANDNAME=(vec===0xfffa?"nmi":vec===0xfffe?"irq_or_brk":h4(vec));
    for(let i=0;i<NCELL;i++){ if(INBODY[i]) { T("irq_inside_body"); bump("irq_inside_body_x",h2(i)); }
      if(EHEADSEQ[i]>EHEADLAST[i]){ T("irq_inside_body_edge"); bump("irq_inside_body_edge_x",h2(i)); } }
    return oirq(vec,rdy); }; }
const PRIMARY=["L5_8318_entry","N0_8332_lda_0361","L7_8339_beq_8395"];
let lastL9=null;
function HHOOK(){ if(MUT==="blindheadedge"||MUT==="blindhead") return; HHEADSEQ[cpu.x&0xff]=++SEQ_H; }
function hookAll(){
  const restore=()=>{ if(!pending) return;
    if(ram[BLO+pending.x]===FORCE) T("forced_restores"); else T("forced_body_touched");
    ram[BLO+pending.x]=pending.orig;
    occur(BLO+pending.x,pending.orig,"planted_restore",null,null,null,{x:pending.x});
    pending=null; };
  hook(0x10318,"L5_8318_entry",(prev)=>{ T("L5"); GSEQ++; HHOOK();
    const x=cpu.x,mode=ram[0x0422],st=ram[0x0359+x],c3c=ram[0x3c+x],d1=ram[0xd1],s361=ram[BLO+x];
    bump("L5_mode",h2(mode));bump("L5_st",h2(st));bump("L5_s361_and7f",h2(s361&0x7f));
    const three=(mode===5&&st===0x0a&&!!(c3c&1));
    const pred_divert=three&&d1<2,pred_fine=!pred_divert,pred_jsr=pred_fine&&((s361&0x7f)===5);
    if(three)T("L5_three"); if(pred_divert)T("L5_pred_divert"); if(pred_jsr)T("L5_pred_jsr");
    const ra5=raOf(); bump("L5_ret",ra5===null?"(none)":h4(ra5)); bump("L5_prev",String(prev));
    bump("L5_pred",pcSite(L5_PRED));
    if(MUT==="blindhead"){ INBODY[x&0xff]=0; HEAD_EDGES[x&0xff]=null; }
    else { INBODY[x&0xff]=1; HEAD_EDGES[x&0xff]=cpu.cmpEdges; }
    if(FORCE!==null&&SCOPE==="wide"&&s361!==FORCE){ ram[BLO+x]=FORCE; T("forced_writes");
      occur(BLO+x,FORCE,"planted_write",null,null,null,{x:x&0xff}); bump("forced_from",h2(s361)); } });
  hook(0x10330,"L6_8330_bcc_839f",()=>{ T("L6"); GSEQ++; const d1=ram[0xd1];
    // 改道 $839F 是"走过体首但没走到细判"的唯一出口：不清旗标就会把下一笔孤儿细判吞掉（偏保守＝漏报）
    INBODY[cpu.x&0xff]=0; HEAD_EDGES[cpu.x&0xff]=null;
    bump("L6_d1",h2(d1)); if(cpu.c===0)T("L6_divert"); });
  hook(0x10332,"N0_8332_lda_0361",(prev)=>{                    // 细判取数之前：现场全字段＋落表
    const x=cpu.x&0xff,cell=BLO+x;
    if(FORCE!==null&&SCOPE==="window"){ const orig=ram[cell];
      if(orig!==FORCE){ ram[cell]=FORCE; T("forced_writes"); bump("forced_from",h2(orig));
        occur(cell,FORCE,"planted_write",null,null,null,{x}); pending={x,orig}; } }
    if(x>=NCELL){ READS_OUT.push({f:CUR,x,v:h2(ram[cell]&0xff),g:GSEQ++}); T("read_slot_out_of_range"); return; }
    const v=ram[cell]&0xff,g=GSEQ++;
    const last=LAST.get(cell);
    const online=!last?"boot_init_unread":(last.post===h2(v)?"occurred":"STALE");
    T("rd_online_"+online);
    READS[cell-BLO].push({g,f:CUR,x,v:h2(v),and7f:h2(v&0x7f),og:last?last.g:null,online,
      mode:h2(ram[0x0422]),st:h2(ram[0x0359+x]),c3c:h2(ram[0x3c+x]),d1:h2(ram[0xd1]),
      cells:CELLS.map(a=>h2(ram[a]&0xff)).join("")});
    bump("rd_and7f",h2(v&0x7f)); bump("rd_x",h2(x));
    const ra=raOf(); bump("rd_pc",h4(cpu.pc)); bump("rd_pcsite",h5(cpu.physOf(cpu.pc)));
    bump("rd_ret",ra===null?"(none)":h4(ra)); bump("rd_retp",ra===null?"(none)":h5(cpu.physOf(ra)));
    bump("rd_prev",String(prev));
    const predS=(MUT==="fakepred")?"ph$00000":(RD_PRED===null||RD_PRED<0?"(none)":h5(RD_PRED));
    bump("rd_pred",predS);
    bump("rd_pred_via",RD_PRED_VIA||"direct");
    if(RD_PRED_VIA) T("rd_pred_via_rti");
    /* 四分类：边侧见过本槽体首（EHEADSEQ 前进）／挂钩侧见过（HHEADSEQ 前进） */
    const e=EHEADSEQ[x]>EHEADLAST[x],hk=HHEADSEQ[x]>HHEADLAST[x];
    EHEADLAST[x]=EHEADSEQ[x]; HHEADLAST[x]=HHEADSEQ[x];
    const cls=(!e&&!hk)?"true_orph":(e&&hk)?"both":(e&&!hk)?"bypass":"hookonly";
    CLS[cls]++; T("cls_"+cls); bump("cls_x_"+cls,h2(x));
    const orphan=(cls==="true_orph")?1:0;
    if(orphan){ T("rd_orphan");
      if(ORPH.length<CAP) ORPH.push({f:CUR,x:h2(x),v:h2(v),and7f:h2(v&0x7f),pred:predS,pred_via:RD_PRED_VIA,cls,
        ehead:EHEADSEQ[x],hhead:HHEADSEQ[x],handdepth:HANDDEPTH,
        ret:ra===null?null:h4(ra),mode:h2(ram[0x0422]),st:h2(ram[0x0359+x]),c3c:h2(ram[0x3c+x]),d1:h2(ram[0xd1])}); }
    INBODY[x]=0;
    const hed=HEAD_EDGES[x]===null||HEAD_EDGES[x]===undefined?null:cpu.cmpEdges-HEAD_EDGES[x];
    READS[cell-BLO][READS[cell-BLO].length-1].pred=predS;
    READS[cell-BLO][READS[cell-BLO].length-1].pred_via=RD_PRED_VIA||"direct";
    READS[cell-BLO][READS[cell-BLO].length-1].cls=cls;
    READS[cell-BLO][READS[cell-BLO].length-1].orphan=orphan;
    READS[cell-BLO][READS[cell-BLO].length-1].hed=hed;
    READS[cell-BLO][READS[cell-BLO].length-1].pc=h4(cpu.pc);
    READS[cell-BLO][READS[cell-BLO].length-1].ret=ra===null?null:h4(ra);
    READS[cell-BLO][READS[cell-BLO].length-1].retp=ra===null?null:h5(cpu.physOf(ra));
    READS[cell-BLO][READS[cell-BLO].length-1].prev=String(prev); });
  hook(0x1033b,"M0_8339_not_taken",()=>{ GSEQ++; restore(); });
  hook(0x10339,"L7_8339_beq_8395",()=>{ T("L7"); GSEQ++; const s361=ram[BLO+cpu.x];
    bump("L7_and7f",h2(s361&0x7f)); if(cpu.z===1)T("L7_taken"); });
  hook(0x10395,"L8_8395_jsr_89b3",()=>{ T("L8"); GSEQ++;
    bump("L8_mode",h2(ram[0x0422]));bump("L8_st",h2(ram[0x0359+cpu.x]));
    bump("L8_s361_and7f",h2(ram[BLO+cpu.x]&0x7f)); restore(); });
  hook(0x109b3,"L9_89b3_body_entry",()=>{ T("L9"); GSEQ++; const x=cpu.x,pre=ram[0x0359+x];
    bump("L9_mode",h2(ram[0x0422]));bump("L9_pre",h2(pre));
    lastL9={f:CUR,x,mode:h2(ram[0x0422]),pre:h2(pre)}; });
  hook(0x10398,"A0_8398_after_jsr",()=>{ T("A0"); GSEQ++; const post=ram[0x0359+cpu.x];
    if(!lastL9)return; bump("L9_post",h2(post));
    if(lastL9.pre!==h2(post))T("L9_changed"); lastL9=null; });
  HOOKED.forEach(h=>{ if(h.installed)HITS[h.key]=0; });
}
let m=null,prevFrameVal=new Map(),BOOT_INIT={};
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem; cpu=m.cpu; boots++; LAST.clear(); WRAPPED=[]; LASTHOOK=null; hookAll(); INBODY=new Array(NCELL).fill(0); HEAD_EDGES=new Array(NCELL).fill(null);
  PCPOST=null; PCPOSTPH=-1; RD_PRED=null; RD_PRED_VIA=null; L5_PRED=null; installEdgeTrace();
  HANDDEPTH=0; INTR_PC=null; HANDNAME=null; PRETHAND=null; SEQ_E=0; SEQ_H=0; SEQ_F=0; EHEADSEQ.fill(0);EHEADLAST.fill(0);HHEADSEQ.fill(0);HHEADLAST.fill(0);EFINESEQ.fill(0);EFINELAST.fill(0); /* v5e 勘正：复位后 SEQ 归零而 LAST 陈旧⇒e/h 恒假⇒boot2/3 细判整段误判 orph */
  for(let i=0;i<256;i++){ EHEADSEQ[i]=0; EHEADLAST[i]=0; HHEADSEQ[i]=0; HHEADLAST[i]=0; EFINESEQ[i]=0; EFINELAST[i]=0; }
  for(const a of CELLS){ BOOT_INIT[a]=ram[a]&0xff; prevFrameVal.set(a,ram[a]&0xff);
    occur(a,ram[a]&0xff,"boot",null,null,null,{}); }
  const owr=m.bus.write.bind(m.bus);
  m.bus.write=function(addr,value){
    if(WATCH.has(addr)){
      const ph=cpu.physOf(cpu.pc),r=resolveWrite(ph,addr,cpu.x,cpu.y);
      const pre=ram[addr]&0xff,post=value&0xff; ROWS++;
      if(!r){ NA++; T("na_unresolved"); }
      if(MUT!=="blindchannel"){
        FRAME_WRITES.add(addr);
        occur(addr,post,"channel",r?r.ip:null,r?r.txt:null,r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,
          {pre:h2(pre),same:pre===post,rmw:r?!!r.rmw:null,ind:r?!!r.ind:null,
           x:h2(cpu.x),y:h2(cpu.y),pc:h4(cpu.pc),ph:h5(ph)});
        bump("site_post_"+(r?h5(r.ip):"(na)")+"@"+h2(post),1);
        if(r) bump("site_n_"+h5(r.ip),1); }
      else { FRAME_WRITES=new Set(); }
      if(r) bump("cell_post_"+NAME(addr),h2(post));
    }
    return owr(addr,value); };
}
/* ── 跑带 ─────────────────────────────────────────────────────────────────── */
function resolveTape(t){ for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)])
    if(fs.existsSync(c)) return path.resolve(c);
  throw new Error("找不到 tape："+t); }
const TAPE=arg("tape","tapes/tape_play1.json"),TAPEP=resolveTape(TAPE);
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex");
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const F0=parseInt(arg("from","0"),10),N=parseInt(arg("frames","6000"),10),MODE=arg("mode","passthrough");
boot();
const changes=[],unexplained=[];
for(let f=0;f<F0+N;f++){
  if(RESETS.has(f)){ boot(); T("boots"); }
  CUR=f; FRAME_WRITES=new Set();
  m.setButtons(1,(f>=F0&&MODE==="idle")?0:(FR[f]|0));
  m.frame();
  const pokesHere=POKES.has(f)?POKES.get(f):null;
  if(pokesHere) for(const [a,v] of pokesHere){ ram[a]=v; if(WATCH.has(a)){ pokeTouch++; T("poke_touch_watch"); } }
  if(pending&&f>=F0){ /* 探针窗口兜底：本帧没走到还原点就在帧末还原 */
    if(ram[BLO+pending.x]===FORCE){ ram[BLO+pending.x]=pending.orig; occur(BLO+pending.x,pending.orig,"planted_restore",null,null,null,{x:pending.x}); T("force_restore_at_frame_end"); }
    else T("forced_body_touched"); pending=null; }
  clobberCheck();
  for(const a of CELLS){                          // 帧末基线滚动（含窗口前的帧，否则首帧假红）
    const cur=ram[a]&0xff,old=prevFrameVal.get(a); prevFrameVal.set(a,cur);
    bump("FE_val_"+NAME(a),h2(cur));
    if(f<F0||cur===old) continue;
    changes.push({f,cell:NAME(a),from:h2(old),to:h2(cur)});
    if(pokesHere&&pokesHere.some(w=>w[0]===a)){ T("change_via_poke"); continue; }
    if(!FRAME_WRITES.has(a)){ T("change_unexplained");
      if(unexplained.length<CAP) unexplained.push({f,cell:NAME(a),from:h2(old),to:h2(cur)}); } }
}
/* ── 离线区间重建＋逐笔对撞 ─────────────────────────────────────────────────── */
let W4v=0,W5v=0,W6v=0,rdTot=0,eq5rd=0,inEq5=0;
const eq5Occ=[];let plantStored=0,plantSkipped=0;
const eq5Reads=[],perCellInter=[];
for(let s=0;s<NCELL;s++){
  const occ=OCC[s],rd=READS[s]; let ptr=0;
  const inside=occ.map(()=>0);
  perCellInter.push({cell:NAME(CELLS[s]),occurrences:occ.length,reads:rd.length});
  for(const r of rd){ rdTot++; if((parseInt(r.and7f,16))===5){ eq5rd++; if(eq5Reads.length<CAP)eq5Reads.push(r); }
    while(ptr+1<occ.length&&occ[ptr+1].g<=r.g) ptr++;
    if(ptr>=occ.length||occ[ptr].g>r.g){ W6v++; continue; }
    let k=ptr; if(MUT==="lagocc") k=ptr-1;
    if(k<0){ W6v++; continue; }
    inside[k]++;
    if((parseInt(occ[k].post,16)&0x7f)===5) inEq5++;
    if(occ[k].post!==r.v) W4v++;
    if(r.og!==occ[k].g) W5v++; }
  for(let k=0;k<occ.length;k++){
    const o=occ[k];
    if((parseInt(o.post,16)&0x7f)!==5||o.kind==="planted_restore") continue;
    if(o.kind==="planted_write"){ if(plantStored>=PLANTCAP){ plantSkipped++; continue; } plantStored++; }
    const nx=(k+1<occ.length)?occ[k+1]:null;
    let after=null,before=null;
    for(const r of rd){ if(r.g>o.g){ after=r; break; } }
    for(let q=rd.length-1;q>=0;q--){ if(rd[q].g<o.g){ before=rd[q]; break; } }
    eq5Occ.push({cell:NAME(CELLS[s]),kind:o.kind,f:o.f,g:o.g,pre:o.pre||null,post:o.post,
      site:o.ip,txt:o.txt,rout:o.rout,pc:o.ph||null,x:o.x||null,y:o.y||null,same:o.same===undefined?null:o.same,
      reads_inside:inside[k],interval_end_seq:nx?nx.g:null,interval_end_f:nx?nx.f:null,
      next_read:after?{g:after.g,f:after.f,and7f:after.and7f,dseq:after.g-o.g,df:after.f-o.f}:null,
      prev_read:before?{g:before.g,f:before.f,and7f:before.and7f,dseq:o.g-before.g}:null}); } }
const eq5OccAll=eq5Occ.slice().sort((a,b)=>a.g-b.g);
const eq5OccNatural=eq5OccAll.filter(o=>o.kind!=="planted_write");
const hitsNatural=eq5OccNatural.filter(o=>o.reads_inside>0);
const gapsNatural=eq5OccNatural.filter(o=>o.next_read&&o.reads_inside===0).map(o=>o.next_read.df);
const t=k=>TOT[k]||0;
const VACUOUS=[];
const ID={
  C1_l6_eq_l5three:[t("L6"),t("L5_three")],
  /* C2 已降格：判据只留 DEMOTED 一份读数（v5e 勘正——旧条目留在 ID 会让全带宽假红） */
  C3_jsr_l7taken_body_ret:[t("L8"),t("L7_taken"),t("L9"),t("A0")],
  C4_jsr_eq_pred:[t("L8"),t("L5_pred_jsr")],
  C5_val_eq_controlflow:[t("rd_and7f_eq5"),t("L7_taken"),t("L8")],
  W1_unresolved_writes:[NA,0],
  W2_frame_change_unexplained:[t("change_unexplained"),0],
  W3_online_attribution_stale:[t("rd_online_STALE")+t("rd_online_boot_init_unread"),0],
  W4_offline_interval_value:[W4v,0],
  W5_online_offline_same_event:[W5v,0],
  W6_reads_before_first_event:[W6v,0],
  W7_reads_inside_eq5_intervals:[inEq5,eq5rd],
  W8_pokes_touch_watch:[pokeTouch,0],
};
/* C5 左腿：读到 &7F==5 的笔数（值侧）——从读数表数，不用挂钩计数器，保证是两条独立腿 */
ID.C5_val_eq_controlflow=[eq5rd,t("L7_taken"),t("L8")];
/* C6：N0 读数总数 == L7 挂钩命中数（两个块入口各自独立派发） */
ID.C6_two_hooks_agree=[rdTot,t("L7")];
/* W9：主挂钩装了必须命中（P5b121 假绿陷阱） */
const ZEROSITE=HOOKED.filter(h=>h.installed&&(CNT[h.key]||0)===0).map(h=>h.key+"@"+h5(h.ph));
ID.W9_primary_hooks_nonzero=[PRIMARY.filter(k=>(CNT[k]||0)>0).length,Math.min(PRIMARY.length,parseInt(arg("expect_hooks","3"),10))];
/* 空转登记：恒等式两侧都是 0 **且这一批它根本没有可判的样本** ⇒ 明写"这条这轮没证明任何东西"。
 *   违反计数型（W1..W8）的空转判据＝被检查的总体为 0（没有写／没有读数／没有帧末变化），不是"没抓到违例"；
 *   咬合型（C1/C2/C3/C5/C4）的空转判据＝漏斗样本为 0。真正的"有牙"由突变电池给出，见 ledger §4。*/
const POP={C8_hooks_not_replaced:rdTot,C9_fine_logical_pc_unique:rdTot,C13_head_edge_eq_fine_plus_divert:t("head_edge"),
  C14_hook_shortfall_eq_bypass:rdTot,C19_fine_edge_eq_hook:t("fine_edge_exec"),
  C10_fine_inedge_legit:rdTot,C11_fine_preceded_by_body_head:rdTot,
  C1_l6_eq_l5three:t("L5"),C3_jsr_l7taken_body_ret:t("L7"),
  C4_jsr_eq_pred:t("L7"),C5_val_eq_controlflow:t("L7"),C6_two_hooks_agree:rdTot,
  W1_unresolved_writes:ROWS,W2_frame_change_unexplained:changes.length,W3_online_attribution_stale:rdTot,
  W4_offline_interval_value:rdTot,W5_online_offline_same_event:rdTot,W6_reads_before_first_event:rdTot,
  W7_reads_inside_eq5_intervals:eq5OccNatural.length+eq5rd,W8_pokes_touch_watch:POKES.size};
const POPULATION={};
for(const [k,v] of Object.entries(ID)){
  const pop=POP[k]===undefined?null:POP[k]; POPULATION[k]=pop;
  if(v.every(x=>x===0)&&(pop===null||pop===0)) VACUOUS.push(k); }
/* C7：每次细判取数的"上一个挂钩命中"只可能是 L5（体内分支落细判）或 L6（旁路落穿）；
 * C8：挂钩函数没被引擎换回它自己的编译块（否则负读数全是瞎账）；
 * C9：细判取数的逻辑 pc 必须只有 $8332 一个值（同一段物理字节被第二个逻辑窗复用会在这里露出来）。 */
/* C10：细判取数的入边必须只有静态那四条（体内三条分支＋$8330 顺序落穿）。
 * C11：细判取数之前同一槽必须真的走过体首 ph$10318（INBODY 旗标）；孤儿笔数进 orphans。
 * C12：孤儿笔数不能多于"中断正好落在体首→细判之间"的次数（否则是第三条入边，不是中断）。 */
const LEGIT_IN=["ph$1031d","ph$10324","ph$1032a","ph$10330"];
const predBad2=Object.entries(HIST.rd_pred||{}).filter(([k])=>LEGIT_IN.indexOf(k)<0).reduce((a,[k,v])=>a+v,0);
const ORPHN=t("rd_orphan"),IRQIN=t("irq_inside_body");
/* ★v4 改判据（旁路机理见文件头 §边侧真值）：
 *   C11 现在读"每笔细判都能归到一次体首退休（边侧）或挂钩命中"，违例＝hookonly＋true_orph 两类笔数；
 *   C13 边侧漏斗闭合：体首退休数 ＝ 细判取数退休数 ＋ 旁路退休数（`$8330 BCC` 取跳走 `$839F`）；
 *   C14 挂钩短路可全额归到 bypass：体首退休数 − 体首挂钩数 ＝ bypass 笔数（前提 C13 成立）；
 *   C19 细判取数笔数两台仪器各自独立数一次：边侧退休数 ＝ N0 挂钩命中数。
 *   降格为**读数**（不再是恒等式，原因写在这里，不删数字）：
 *     C2 挂钩侧版本（L7 == L5 − 旁路）在 span 内部重入时必然红——左腿是每笔真退休、右腿只数外部进入；
 *     C7 挂钩侧"上一挂钩只可能是 L5／L6"同一机理必然红（重入时上一挂钩是别的槽的 L7/M0）；
 *     C12（孤儿 ≤ 中断落在体内）在边侧口径下孤儿本应为 0，保留 irq_inside_body／irq_inside_body_edge 两个读数。 */
const ID2_extra={C10_fine_inedge_legit:[predBad2,0],
  C11_fine_preceded_by_body_head:[CLS.hookonly+CLS.true_orph,0],
  C13_head_edge_eq_fine_plus_divert:[t("head_edge")+t("fine_no_head"),t("fine_edge_exec")+t("divert_edge")],
  C14_hook_shortfall_eq_bypass:[t("head_edge")-t("L5"),CLS.bypass],
  C19_fine_edge_eq_hook:[t("fine_edge_exec"),rdTot+t("fine_no_head")]};
const PREV_OK=["L5_8318_entry","L6_8330_bcc_839f"];
const prevBad=Object.entries(HIST.rd_prev||{}).filter(([k])=>PREV_OK.indexOf(k)<0).reduce((a,[k,v])=>a+v,0);
const ID2={C8_hooks_not_replaced:[t("clobbered"),0],
  C9_fine_logical_pc_unique:[Object.keys(HIST.rd_pc||{}).length,rdTot>0?1:0]};
const DEMOTED={C2_l7_eq_l5_minus_divert:[t("L7"),t("L5")-t("L6_divert")],
  C7_fine_prev_hook_outside_prevok:[prevBad,rdTot],
  C12_irq_inside_body:[IRQIN,t("irq_inside_body_edge")]};
for(const [k,v] of Object.entries(ID2)) ID[k]=v;
for(const [k,v] of Object.entries(ID2_extra)) ID[k]=v;
const EXPECT_FAIL=(FORCE!==null)?["C4_jsr_eq_pred"]:[];
const FAIL=Object.entries(ID).filter(([k,v])=>new Set(v.map(String)).size!==1).map(([k])=>k).filter(k=>EXPECT_FAIL.indexOf(k)<0);
const OUT={schema:"dd2-p5b122-eq5-window/v4",mutate:MUT,tape:TAPE,tape_abs:TAPEP,srcSha,from:F0,frames:N,mode:SCOPE==="wide"&&FORCE!==null?"wide-probe":MODE,
  tape_frames_total:FR.length,boots,forced_361:FORCE===null?null:h2(FORCE),forced_scope:FORCE===null?null:SCOPE,
  watch:{band:h4(BLO)+".."+h4(BLO+NCELL-1)},
  totals:TOT,counts:CNT,hooks_installed:HOOKED.length,hooks_no_hit:NOHIT,hooks_zero_hit:ZEROSITE,
  classify:CLS,demoted:DEMOTED,
  edge:{head_edge:t("head_edge"),fine_edge_exec:t("fine_edge_exec"),divert_edge:t("divert_edge"),
    head_hook:t("L5"),fine_hook:rdTot,seq_edge:SEQ_E,seq_hook:SEQ_H,
    irq_seq:t("irq_seq"),irq_nested:t("irq_nested"),irq_inside_body:IRQIN,irq_inside_body_edge:t("irq_inside_body_edge"),
    hand_exit_rti:t("hand_exit_rti"),hand_exit_nobyte:t("hand_exit_nobyte"),
    fine_no_head:t("fine_no_head")},
  pred_via:sortedHist("rd_pred_via"),cls_x:sortedHist("cls_x_bypass"),cls_x_orph:sortedHist("cls_x_true_orph"),
  write_rows:ROWS,na:NA,
  read_total:rdTot,read_slot_out_of_range:READS_OUT.length,read_out_of_range_sample:READS_OUT.slice(0,10),read_and7f_domain:sortedHist("rd_and7f"),read_x_domain:sortedHist("rd_x"),
  eq5_reads:eq5Reads,
  occ5_total:eq5OccAll.length,occ5_natural:eq5OccNatural.length,occ5_with_reads:hitsNatural.length,
  occ5_gap_frames_to_next_read:{n:gapsNatural.length,min:gapsNatural.length?Math.min(...gapsNatural):null,
    max:gapsNatural.length?Math.max(...gapsNatural):null},
  occ5:eq5OccAll.slice(0,OCC5CAP),occ5_truncated:eq5OccAll.length>OCC5CAP,occ5_plant_stored:plantStored,occ5_plant_skipped:plantSkipped,plantcap:PLANTCAP,
  per_cell:perCellInter,
  site_post_domain:Object.keys(HIST).filter(k=>k.startsWith("site_post_")).sort().reduce((o,k)=>(o[k.slice(10)]=HIST[k],o),{}),
  cell_post_domain:Object.keys(HIST).filter(k=>k.startsWith("cell_post_")).sort().reduce((o,k)=>(o[k.slice(10)]={...HIST[k]},o),{}),
  frameend_val_domain:Object.keys(HIST).filter(k=>k.startsWith("FE_val_")).sort().reduce((o,k)=>(o[k.slice(7)]=Object.keys(HIST[k]).sort((a,b)=>parseInt(a,16)-parseInt(b,16)).reduce((m,x)=>(m[x]=HIST[k][x],m),{}),o),{}),
  frame_changes:changes.length,unexplained,
  hists:{L5_mode:sortedHist("L5_mode"),L5_st:sortedHist("L5_st"),L5_s361_and7f:sortedHist("L5_s361_and7f"),
    L6_d1:sortedHist("L6_d1"),L7_and7f:sortedHist("L7_and7f"),L8_mode:sortedHist("L8_mode"),L8_st:sortedHist("L8_st"),
    L9_mode:sortedHist("L9_mode"),L9_pre:sortedHist("L9_pre"),L9_post:sortedHist("L9_post"),
    L5_ret:sortedHist("L5_ret"),L5_prev:sortedHist("L5_prev"),
    rd_pc:sortedHist("rd_pc"),rd_pcsite:sortedHist("rd_pcsite"),rd_ret:sortedHist("rd_ret"),
    rd_retp:sortedHist("rd_retp"),rd_prev:sortedHist("rd_prev"),
    rd_pred:sortedHist("rd_pred"),L5_pred:sortedHist("L5_pred"),irq_inside_body_x:sortedHist("irq_inside_body_x"),
    forced_from:sortedHist("forced_from"),clobbered_key:HIST.clobbered_key||{}},
  orphans:ORPHN,orphans_sample:ORPH,irq_seq:t("irq_seq"),irq_inside_body:IRQIN,
  forced_writes:t("forced_writes"),forced_restores:t("forced_restores"),
  forced_body_touched:t("forced_body_touched"),forced_frame_end_restores:t("force_restore_at_frame_end"),
  identities:ID,identity_population:POPULATION,identities_fail:FAIL,expected_fail_when_forced:EXPECT_FAIL,identities_vacuous:VACUOUS,
  cap:CAP,occ5cap:OCC5CAP};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT));
console.log(JSON.stringify({tag:arg("tag",path.basename(TAPE).replace(/\.json$/,"")),mutate:MUT,from:F0,frames:N,
  scope:OUT.mode,forced_361:OUT.forced_361,boots,reads:rdTot,and7f:OUT.read_and7f_domain,
  occ5_natural:OUT.occ5_natural,occ5_with_reads:OUT.occ5_with_reads,gaps:OUT.occ5_gap_frames_to_next_read,
  L:{L5:CNT.L5_8318_entry,N0:CNT.N0_8332_lda_0361,L7:CNT.L7_8339_beq_8395,L8:CNT.L8_8395_jsr_89b3,L9:CNT.L9_89b3_body_entry},
  inedge:{orphans:OUT.orphans,irq_seq:OUT.irq_seq,irq_inside_body:OUT.irq_inside_body,rd_pred:OUT.hists.rd_pred,L5_pred:OUT.hists.L5_pred},
  no_hit:NOHIT,zero_hit:ZEROSITE,identities:ID,fail:FAIL,expected_fail:EXPECT_FAIL,vacuous:VACUOUS},null,1));
