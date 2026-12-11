"use strict";
/* P5c12 推进尾 $B139（＋$B147/$B149 双桩）实战带采集器——dd2-advtail 通道的第一半
 * （纯取证采集，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden／idiom）。
 *
 * 只**记现场、不复算**：对拍与复算在 tools/advtail_grid.js（参照机）里做。
 * 一跳（hop）＝ 一次推进尾执行 ＋ 紧随其后的再派发头：
 *   $B139 clc / adc $29 / sta $29 / lda $2a / adc #$00 / sta $2a / jmp $AE66
 *   $AE66 ldy #$00 / lda ($29),Y / asl / tay / lda $AE79,Y / sta $2B / lda $AE7A,Y / sta $2C / jmpi ($2B)
 * 挂点（全部经 tools/selector_static.js 的 dec() 自检助记符）：
 *   20 个 A 源站（每条 `jmp $B139` 的前一条指令）[J]：记站点址＋该条 lda 执行完的 A
 *          ＋静态口径（立即数 lda #adv / 从流里读 lda ($29),Y，后者另记 Y 与读到的址）
 *   ph$0b139 [T] 推进尾入口：A／$29:$2A（＝本跳的全部入口算术输入）／sp
 *   ph$0ae66 [D] 再派发头入口：机器此刻真正持有的 $29:$2A（＝观测到的推进结果）
 *          ＋此刻 ($29),0 的字节（＝即将被读的下一个行首字节）
 *   ph$0ae76 [X] jmpi 执行完：离开后的 cpu.pc（＝派发到哪个 handler）＋$2B:$2C＋status
 *   ph$0b147/ph$0b149 [S1]/[S2] CLC/SEC 双桩入口（全 PRG 字面站＝0；本带是否真被执行是负面证据）
 *   中断 interruptSequence 唯一入口 ⇒ [INT]（跳内落中断 ⇒ 该跳不计入判据）
 * 纪律：观测在 orig(c) 之前取（离开后 pc/status 单列 post）；静态清单≠运行清单；
 *       零计数先区分「采集失效」与「本带真无样本」（看上游站计数）。
 * 用法: node tools/advtail.js --tape tape_advL4 --frames 11200 --win 0-11200 \
 *         --json /tmp/p5c12/at_advl4.jsonl */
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
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu;
/* 读本机内存的**唯一**口径。enableCompiled(…,{erase:true}) 会把已证代码段在 bus.mem 里
 * 填成 0xFF（那是"编译器不读自己代码"的实验设置，不是卡带内容），所以 $8000+ 的字节
 * 必须从未擦除的 ROM 映像 P 里读，否则拿到的 0xFF 会被当成真行首字节。
 * headDiff 记两种读法不符的次数：它既是本批工具缺陷的证人，也说明 erase 覆盖了多少现场。*/
/* physOf(a)＝mmc3.prg[(a-$8000)>>13]*$2000+(a&$1FFF)，当 bank 号恰好让 flat 址＝逻辑址时
 * （本通道窗口 1 常为 bank5 ⇒ $Bxxx 的 flat 址＝逻辑址）"ph!==a"根本判不出 ROM，
 * 于是第一版修法形同没修。ROM/RAM 只能按**址区间**分：≥$8000 一律是卡带窗口。*/
let headDiff=0, romReads=0, ramReads=0;
const readByte=(a)=>{ if(a<0x8000){ ramReads++; return m[a]; }
  romReads++; const v=P[cpu.physOf(a)]; if(m[a]!==v) headDiff++; return v; };
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const TAIL=0x0b139, STUB1=0x0b147, STUB2=0x0b149, DISP=0x0ae66, JMPI=0x0ae76;
/* ── A 源站：全 PRG 字面 jmp $B139 ＋ 前一条指令（静态口径由本工具现算，不抄文档）── */
const SRC=new Map();                       // site-2 ⇒ {site,kind,imm}
for(let i=0;i<P.length-2;i++){ if(P[i]!==0x4c) continue;
  if((P[i+1]|(P[i+2]<<8))!==0xb139) continue;
  const d=SS.dec(i-2);
  if(!(d&&d.len===2&&d.mn==="lda"))
    throw new Error("静态自检失败："+hex5(i)+" 的前一条不是 2 字节 lda，实为 "+((d&&d.text)||"?"));
  const isImm=(P[i-2]===0xa9), isInd=(P[i-2]===0xb1&&P[i-1]===0x29);
  if(!isImm&&!isInd) throw new Error("静态自检失败："+hex5(i-2)+" 既非 lda #imm 也非 lda ($29),Y");
  SRC.set(i-2,{site:i,kind:isImm?"imm":"stream",imm:isImm?P[i-1]:null,
    owner:(SS.routineAt?SS.routineAt(i):null)}); }
/* ── 挂点自检 ─────────────────────────────────────────────────────────────── */
const SITE={};
SITE[TAIL]=["clc","推进尾入口（clc；A＝adv，$29:$2A＝流指针）"];
SITE[STUB1]=["clc","CLC 桩（全 PRG 字面站＝0）"];
SITE[STUB2]=["sec","SEC 桩（全 PRG 字面站＝0）"];
SITE[DISP]=["ldy","再派发头入口（ldy #$00）"];
SITE[JMPI]=["jmpi","再派发出口（jmpi ($002B)；post 取离开后 cpu.pc）"];
const shells={};
{ for(const k of Object.keys(SITE).map(Number)){ const [want,why]=SITE[k]; const d=SS.dec(k);
    if(!(d&&d.len>0&&d.mn===want)) throw new Error("挂点自检失败 "+hex5(k)+"（"+why+"）应为 "+want+
      "，实为 "+((d&&d.text)||"?")+"  字节="+[P[k],P[k+1],P[k+2]].map((v)=>hex(v)).join(" "));
    shells[hex5(k)]={want,why,shell:cpu.compiled[k]&&cpu.compiled[k].__idioShell?1:0}; } }
for(const a of SRC.keys()){ const d=SS.dec(a);
  if(!(d&&d.mn==="lda")) throw new Error("A 源站自检失败 "+hex5(a)); }
const logs=[],miss=[]; let seq=0, frame=0, lap=-1;
/* 每步结束时记录 cpu.pc（＝下一条指令的址）。于是挂钩时刻：
 *   hist[last]   ＝本条指令自己的址（可自检 onEnd 是否真的每步一次）
 *   hist[last-1] ＝把控制流送进本条指令的那条指令的址（转移来源，直证）
 * 这条通道让"推进尾由哪个站点跳进来"和"双桩由哪儿进来"都成为**读数**，
 * 不再依赖事件顺序推断。onEnd 若在某条路径上不是每步一次，hist[last] 自检会暴露它。 */
const hist=[];
const oe=cpu.onEnd;
cpu.onEnd=()=>{ hist.push(cpu.pc); if(hist.length>6) hist.shift();
  if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const selfCheck=new Set();
const transTo=(entry)=>{ const at=hist.length?hist[hist.length-1]:null;
  const from=hist.length>=2?hist[hist.length-2]:null;
  /* 认"上一条指令究竟是不是把控制流送进 entry 的那条"。四类都要分得开：
   *   jsr/jmp 绝对目标＝entry；6c 间接；相对分支**且确实落在 entry**（taken 才会在 hist 里相邻）；
   *   rti＝中断返回到 entry（中断正好插在转移与 entry 之间，此时 from 是 rti 而不是真正的转移）；
   *   落穿＝from+len(entry 窗内址)=entry，即上一条不是转移指令。
   * 本批就是靠这一列把"$B149 谁跳进来"从推断变成读数：三条 beq/bcc 站点，全部落在
   * 已证例程 hit_target_gate_b14b 里（见 [Q6] 的静态闭合）。*/
  const BR={0x10:"bpl",0x30:"bmi",0x50:"bvc",0x70:"bvs",0x90:"bcc",0xb0:"bcs",0xd0:"bne",0xf0:"beq"};
  const ok=(a)=>{ if(a===null||a<0x8000||a>=0x10000) return "out";
    const ph=cpu.physOf(a); const op=P[ph]; const d=SS.dec(ph);
    if((op===0x20||(entry!==null&&op===0x4c))&&(P[ph+1]|(P[ph+2]<<8))===(entry&0xffff)) return "jsr/jmp";
    if(op===0x6c) return "ind";
    if(op in BR){ const rel=(P[ph+1]<<24)>>24;       /* 只有 <<24>>24 才是符号扩展 */
      if(a+2+rel===entry) return BR[op]+"->entry";
      return "branch-other"; }
    if(op===0x40) return "rti";
    if(d&&cpu.physOf(a)+d.len===cpu.physOf(entry)) return "fallthrough";
    return "notrans"; };
  const d=from===null?null:SS.dec(cpu.physOf(from));
  return {atHist:at===null?null:hex5(cpu.physOf(at)), from:from===null?null:hex5(cpu.physOf(from)),
    fromLog:from===null?null:from.toString(16), fromOk:ok(from),
    fromText:from===null?null:(d?d.text:"?")}; };
const iseqProto=Object.getPrototypeOf(cpu).interruptSequence;
Object.getPrototypeOf(cpu).interruptSequence=function(vector){
  if(inWin(frame)) push({s:seq++,t:"INT",f:frame,lap,vector:vector.toString(16),
    pc:hex5(cpu.physOf(cpu.pc)),pclog:cpu.pc.toString(16),
    irq:this.pendingIrq?1:0,nmi:this.pendingNmi?1:0},"INT");
  return iseqProto.call(this,vector); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_fn",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const push=(rec,tag)=>{ if(rec.t!==tag||typeof rec.s!=="number"||typeof rec.f!=="number")
    throw new Error("事件字段冲突：期望 t="+tag+" 实得 t="+JSON.stringify(rec.t));
  logs.push(rec); return rec; };
const ptr=()=>[m[0x29],m[0x2a]];
/* ── 一跳的会话状态 ───────────────────────────────────────────────────────── */
let open=null;   // {rec, es, on}
const zp=()=>({p29:m[0x29],p2a:m[0x2a],sp:cpu.sp});
let lastJ=null;   /* 最近一次 [J]：站点址＋执行完的 A（推进尾只可能由这 20 站跳进来）*/
for(const [a,meta] of SRC) hook(a,(c,orig)=>{ const es=seq++, on=inWin(frame);
  const pre={y:c.y,p29:m[0x29],p2a:m[0x2a]};
  orig(c);
  if(!on) return;
  const ra=meta.kind==="stream"?((pre.p29|(pre.p2a<<8))+pre.y)&0xffff:null;
  lastJ={s:es,site:hex5(meta.site),kind:meta.kind,A:c.a,
    imm:meta.imm===undefined?null:meta.imm,
    y:meta.kind==="stream"?c.y:null,raddr:ra,
    rbyte:ra===null?null:readByte(ra)};
  const rec={s:es,t:"J",f:frame,lap,site:hex5(meta.site),kind:meta.kind,A:c.a};
  if(meta.kind==="imm"){ rec.imm=meta.imm; }
  else { rec.y=pre.y; rec.raddr=((pre.p29|(pre.p2a<<8))+pre.y)&0xffff; rec.rbyte=readByte(rec.raddr); }
  push(rec,"J"); });
hook(TAIL,(c,orig)=>{ if(inWin(frame)){
    /* stIn＝机器此刻真持有的入口 status：网格侧要用它重跑，而不是拿一个假入口。
     * 其中 D 位（bit3）为 1 的现场整带不判定（十进制模式在未定义 BCD 上无口径），
     * 由 grid 侧计入 skipDec，不在这里丢记录。 */
    const r=Object.assign({s:seq++,t:"H",f:frame,lap,A:c.a,stIn:c.status},zp());
    push(Object.assign({},r,{t:"T"}),"T");
    const tr=transTo(TAIL); r.from=tr.from; r.fromLog=tr.fromLog; r.fromOk=tr.fromOk; r.fromText=tr.fromText;
    if(tr.atHist!==hex5(TAIL)) selfCheck.add("tail_atHist!="+String(tr.atHist));
    r.js=lastJ?lastJ.s:null; r.jgap=lastJ?(r.s-lastJ.s):null;
    r.site=lastJ?lastJ.site:null; r.kind=lastJ?lastJ.kind:null;
    if(lastJ){ if(lastJ.imm!==null) r.imm=lastJ.imm;
      if(lastJ.raddr!==null){ r.raddr=lastJ.raddr; r.rbyte=lastJ.rbyte; } }
    open={rec:r,on:true}; }
  orig(c); });
hook(DISP,(c,orig)=>{ if(inWin(frame)&&open&&open.on){ const p=ptr();
    const ha=(p[0]|(p[1]<<8));
    open.rec.d29=p[0]; open.rec.d2a=p[1]; open.rec.haddr=ha; open.rec.head=readByte(ha);
    /* pg＝此刻四个 8K 窗口的 bank 号。grid 侧照它设参照机的 mmc3，于是"行首字节"
     * 在机器上是按映射真读一次卡带，而不是我替它挑一个字节。
     * bankOk＝本通道两个 span（$B139 与 $AE66，都在窗口 1）的代码页确实由 pg[1] 选中；
     * 不成立的跳在 grid 侧计入 skipBank，不硬凑成判据。*/
    open.rec.pg=[...ours.mmc3.prg];
    /* 窗口 1＝$A000–$BFFF ⇒ flat＝pg[1]*$2000+(a&$1FFF)：$B139 的窗内偏移是 $1139 不是 $139
     * （第一版把这两个偏移写错，于是 206/206 全被误判成 bankOk=0）。*/
    open.rec.bankOk=(ours.cpu.physOf(0xb139)===0x0b139
      &&ours.cpu.physOf(0xae66)===0x0ae66)?1:0; }
  orig(c); });
hook(JMPI,(c,orig)=>{ const es=seq++, on=inWin(frame); const hop=open&&open.on?open:null;
  if(hop) open=null;
  orig(c);
  if(!on||!hop) return;
  const r=hop.rec;
  r.xs=es; r.st=c.status; r.disp=cpu.pc; r.o2b=m[0x2b]; r.o2c=m[0x2c];
  push(Object.assign({},r,{t:"H"}),"H"); });
/* 双桩：静态字面 jmp/jsr 目标＝0，但实战带里 $B149 **有执行**（advl4 24 次／p12 528 次／
 * 2p 0 次），所以"字面站 0 ⇒ 没执行"这条推断被动态否证。入口只记现场＋栈上弹址，
 * 出口在配套的 rts 站（$B148／$B14A）取离开后的 pc——两条合起来才说得出"谁进来的"。
 * rts 站用栈配对（中断可以插在 sec 与 rts 之间，甚至嵌套进另一个桩）。 */
const stubOpen=[];
for(const [ph,tag,rts] of [[STUB1,"S1",0x0b148],[STUB2,"S2",0x0b14a]]){
  hook(ph,(c,orig)=>{ if(inWin(frame)){ const sp=c.sp&0xff;
      const tr=transTo(ph); if(tr.atHist!==hex5(ph)) selfCheck.add(tag+"_atHist!="+String(tr.atHist));
      const rec={s:seq++,t:tag,f:frame,lap,st:c.status,p29:m[0x29],p2a:m[0x2a],sp,a:c.a,
        from:tr.from,fromLog:tr.fromLog,fromOk:tr.fromOk,fromText:tr.fromText,
        ret:[m[0x0100+((sp+1)&0xff)],m[0x0100+((sp+2)&0xff)]]};
      push(rec,tag); stubOpen.push(rec); }
    orig(c); });
  hook(rts,(c,orig)=>{ const r=stubOpen.pop(); orig(c);
    if(r&&inWin(frame)) r.exit=cpu.pc; }); }
/* ── 主循环 ─────────────────────────────────────────────────────────────────── */
for(;frame<N;frame++){
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
/* 跳内落中断 ⇒ 标 int（该跳仍入库，但 grid 侧不计入判据） */
const intSeqs=logs.filter((l)=>l.t==="INT").map((l)=>l.s);
for(const l of logs) if(l.t==="H"){ const lo=l.s, hi=l.xs;
  l.int=intSeqs.some((s)=>s>lo&&s<hi)?1:0; }
fs.writeFileSync(arg("--json","/tmp/advtail.jsonl"),
  logs.sort((a,b)=>a.s-b.s).map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const L=(s="")=>console.log(s);
const cnt=(t)=>logs.filter((l)=>l.t===t).length;
L("# P5c12 推进尾 $B139 实战带采集  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"  挂钩缺失="+miss.length);
L("# 静态 A 源站＝"+SRC.size+" 个（立即数 "+[...SRC.values()].filter((v)=>v.kind==="imm").length+
  "／从流里读 "+[...SRC.values()].filter((v)=>v.kind==="stream").length+"）");
L("# 挂钩外壳标记＝"+JSON.stringify(shells));
L("");
L("## [Q0] 逐层计数自检（任何一层为 0 ⇒ 先区分「采集失效」与「本带真无样本」：看上游站计数）");
L("  [J] A 源站＝"+cnt("J")+"  [T] 推进尾入口＝"+cnt("T")+"  [H] 完整跳＝"+cnt("H")
  +"（跳内落中断 "+logs.filter((l)=>l.t==="H"&&l.int).length+"）");
L("  ⚠ [T]−[H]（进尾未到派发出口，只可能中断截断）＝"+(cnt("T")-cnt("H")));
{ const Ts=logs.filter((l)=>l.t==="T");
  L("  入口 status：D=1（不判定带）＝"+Ts.filter((l)=>l.stIn&8).length
    +"／"+Ts.length+"  入口 C 分布＝"+JSON.stringify(Ts.reduce((o,l)=>(o[l.stIn&1]=(o[l.stIn&1]||0)+1,o),{}))); }
L("  [S1] CLC 桩＝"+cnt("S1")+"  [S2] SEC 桩＝"+cnt("S2")+"  [INT]＝"+cnt("INT"));
L("");
L("## [Q1] 站点⇒adv 配对自检（静态口径 vs 运行现场）");
{ const hs=logs.filter((l)=>l.t==="H").sort((a,b)=>a.s-b.s);
  const perSite={}, adv={}, gaps={};
  let orphan=0, aBad=0, streamBad=0, immBad=0, gapBad=0, fromBad=0;
  for(const h of hs){
    gaps[h.jgap]=(gaps[h.jgap]||0)+1;
    if(h.site===null||h.jgap===null||h.jgap<1||h.jgap>3){ orphan++; continue; }
    if(h.fromOk!=="jsr/jmp"||h.from!==h.site) fromBad++;
    if(h.kind==="imm"&&h.imm!==h.A) immBad++;
    if(h.kind==="stream"&&h.rbyte!==undefined&&h.A!==h.rbyte) streamBad++;
    const k=h.site; perSite[k]=perSite[k]||{n:0,adv:{},kind:h.kind,imm:h.imm===undefined?null:h.imm};
    perSite[k].n++; perSite[k].adv[h.A]=(perSite[k].adv[h.A]||0)+1; adv[h.A]=(adv[h.A]||0)+1; }
  for(const [k,v] of Object.entries(perSite).sort())
    L("  "+k+" ["+v.kind+(v.imm===null||v.imm===undefined?"":"="+hex(v.imm))+"] n="
      +String(v.n).padStart(6)+" adv="+JSON.stringify(v.adv));
  L("  带内出现站点＝"+Object.keys(perSite).length+"/"+SRC.size
    +"（缺的是本带没有的现场，不是采集失效）");
  L("  全局 adv 分布＝"+JSON.stringify(adv));
  L("  配对自检：孤立 [H]（上游 [J] 缺失或 seq 间隔异常）＝"+orphan
    +"  转移来源不符（hist 里的 jmp 址 ≠ 配到的站点，或该址不是跳向 $B139 的 jmp/jsr）＝"+fromBad
    +"  立即数站 adv≠站内字面量＝"+immBad
    +"  流读站 A≠实际读到的字节＝"+streamBad
    +"  计数差 [J]−[T]＝"+(cnt("J")-cnt("T"))+"  seq 间隔分布＝"+JSON.stringify(gaps));
  L("  口径：站点归属有**两条独立读数**——事件顺序（最近一次 [J]＋seq 间隔）与转移来源"
    +"（每步 pc 历史里跳进 $B139 的那条 jmp）。两者不符计数＝"+fromBad+" ⇒ 归属证据在 JS 侧，"
    +"Rust 侧只复算给定 adv 的数值律。"); }
L("");
L("## [Q2] 推进结果与派发落点");
{ const hs=logs.filter((l)=>l.t==="H");
  const bad=hs.filter((l)=>((l.A+l.p29)&0xff)!==l.d29||
    (((l.p2a+(((l.A+l.p29)>>8)&1))&0xff)!==l.d2a));
  const dh={}; for(const l of hs) dh[hex(l.disp,4)]=(dh[hex(l.disp,4)]||0)+1;
  const hd={}; for(const l of hs) hd[hex(l.head)]=(hd[hex(l.head)]||0)+1;
  const cross=hs.filter((l)=>(l.A+l.p29)>0xff).length;
  const wrap=hs.filter((l)=>(l.A+l.p29+(l.p2a<<8))>0xffff).length;
  const outT=hs.filter((l)=>l.head>=18).length;
  L("  JS 侧就地自检「推进律 post＝pre＋A（8 位进位入高位）」失配＝"+bad.length);
  L("  跨页（A+$29>$FF）＝"+cross+"  16 位回绕（post>$FFFF）＝"+wrap);
  L("  行首字节 ≥18（落在 18 项表之外的代码字节）＝"+outT+"/"+hs.length
    +"　（读口径＝未擦除 ROM 映像；ROM 读＝"+romReads+" RAM 读＝"+ramReads
    +"，两种读法不符＝"+headDiff+" ⇒ 不符处即 bus.mem 被 erase 填成 0xFF 的现场，"
    +"上一轮把这些 0xFF 当成真行首字节是工具缺陷）");
  const nb=hs.filter((l)=>l.bankOk!==1).length, pgs={};
  for(const l of hs){ const k=(l.pg||[]).join(","); pgs[k]=(pgs[k]||0)+1; }
  L("  窗口映射：pg 分布＝"+JSON.stringify(pgs)+"  span 码页不由 pg[1] 选中的跳＝"+nb
    +"（这些跳在 grid 侧计入 skipBank：参照机换不了码页就不能复算它）");
  L("  派发落点分布（＝P5c11 的 jmpi「出去到哪」）＝"+JSON.stringify(dh));
  L("  行首字节分布＝"+JSON.stringify(hd)); }
L("");
L("## [Q3] 双桩：静态 0 站 vs 动态执行（本批否证了「字面站 0 ⇒ 没执行」）");
{ const ss=logs.filter((l)=>l.t==="S1"||l.t==="S2");
  const tgt={}; let noExit=0, jsrOk=0, jsrNo=0;
  for(const r of ss){ const t=((r.ret[0]|(r.ret[1]<<8))+1)&0xffff;
    const key=r.t+"→$"+hex(t,4); tgt[key]=(tgt[key]||0)+1;
    if(r.exit===undefined) noExit++;
    else if(r.exit!==t) jsrNo++; else jsrOk++;
    const fromKey=r.t+" 入口来源 "+String(r.from)+"["+String(r.fromOk)+"]";
    tgt[fromKey]=(tgt[fromKey]||0)+1; }
  L("  本带 [S1]＝"+cnt("S1")+"  [S2]＝"+cnt("S2")
    +"  rts 出口与栈上弹址+1 相符＝"+jsrOk+"  不符＝"+jsrNo+"  没等到出口＝"+noExit);
  L("  出口去向分布＝"+JSON.stringify(tgt));
  const byFrame={}; for(const r of ss) byFrame[r.f]=(byFrame[r.f]||0)+1;
  L("  桩命中的帧分布（前 6 帧）＝"+JSON.stringify(Object.entries(byFrame).slice(0,6))
    +"  入口 status 分布＝"+JSON.stringify(ss.reduce((o,r)=>(o[r.st]=(o[r.st]||0)+1,o),{})));
  L("  样例（前 3 条）＝"+JSON.stringify(ss.slice(0,3))); }
L("");
L("## [Q6] 三个目标的静态入口站闭合（本批现扫 P，不抄 idiom 文档）");
{ const TGT={0x0b139:"推进尾入口",0x0b147:"CLC 桩",0x0b149:"SEC 桩"};
  const BR={0x10:"bpl",0x30:"bmi",0x50:"bvc",0x70:"bvs",0x90:"bcc",0xb0:"bcs",0xd0:"bne",0xf0:"beq"};
  const abs={}, rel={}, pat={};
  for(const t of Object.keys(TGT)){ abs[t]={jmp:0,jsr:0,inRoutine:0}; rel[t]=[]; pat[t]=0; }
  for(let i=0;i<P.length-2;i++){ const op=P[i], t=P[i+1]|(P[i+2]<<8);
    if((op===0x4c||op===0x20)&&abs[t]!==undefined){ abs[t][op===0x4c?"jmp":"jsr"]++;
      if(SS.routineAt(i)) abs[t].inRoutine++; } }
  for(let i=0;i<P.length-1;i++){ const op=P[i]; if(!(op in BR)) continue;
    const r=(P[i+1]<<24)>>24, t=i+2+r;              /* 只有 <<24>>24 才是符号扩展 */
    if(rel[t]!==undefined) rel[t].push({ph:i,mn:BR[op],own:SS.routineAt(i)}); }
  /* 间接向量表里可能出现的双字节址（模式扫，不是派发证据：代码里也常有 $49 $B1 这样的操作数字节）*/
  for(let i=0;i<P.length-1;i++){ for(const t of Object.keys(TGT)){ const v=+t;
      if(P[i]===(v&0xff)&&P[i+1]===(v>>8)) pat[t]++; } }
  for(const t of Object.keys(TGT).map(Number).sort((a,b)=>a-b)){ const k="0x"+t.toString(16);
    const ss=logs.filter((l)=>(l.t==="S1"||l.t==="S2")&&l.from).map((l)=>l.from);
    const dyn={}; for(const f of ss) dyn[f]=(dyn[f]||0)+1;
    L("  ph$"+t.toString(16)+"（"+TGT[t]+"）：字面 jmp＝"+abs[t].jmp+"／jsr＝"+abs[t].jsr
      +"（已证例程内 "+abs[t].inRoutine+"）  相对分支站点＝"+rel[t].length
      +"  双字节模式（仅计数，非派发证据）＝"+pat[t]);
    for(const r of rel[t]) L("      ph$"+r.ph.toString(16).padStart(5,"0")+"  "+r.mn
      +"  owner="+(r.own?r.own.name:"(未归属)"));
    if(ss.length) L("      动态入口来源分布＝"+JSON.stringify(dyn)); }
  L("  口径：字面 jmp/jsr 目标＝0 **不等于**没执行——SEC 桩的入口是三条相对分支（上表），"
    +"本带动态 from 读数与之相符；CLC 桩三种静态入口站点全为 0 且三个观测带执行 0 次，"
    +"它才是死代码候选（「死」的口径＝已证静态入口种类＋本批观测带）。"); }
L("");
L("## [Q4] 链连续性（相邻两跳的指针是否直接续接）");
{ const hs=logs.filter((l)=>l.t==="H").sort((a,b)=>a.s-b.s);
  let cont=0,disc=0,sameF=0; const byFrame={};
  for(let i=1;i<hs.length;i++){ const a=hs[i-1],b=hs[i];
    byFrame[a.f]=(byFrame[a.f]||0)+1;
    if(a.f===b.f) sameF++;
    if(a.d29===b.p29&&a.d2a===b.p2a) cont++; else disc++; }
  const mx=Math.max(0,...Object.values(byFrame));
  L("  相邻跳指针直接续接＝"+cont+"  不续接（中间被别处改写）＝"+disc+"  同帧相邻＝"+sameF);
  L("  单帧最多跳数＝"+mx); }
L("");
L("");
L("## [Q5] onEnd 每步一次自检（hist[last] 必须等于挂钩自己的址）");
L("  失配种类＝"+(selfCheck.size?JSON.stringify([...selfCheck]):"0（全部相符）"));
if(miss.length) L("## ⚠ 挂钩缺失清单＝"+JSON.stringify(miss));
