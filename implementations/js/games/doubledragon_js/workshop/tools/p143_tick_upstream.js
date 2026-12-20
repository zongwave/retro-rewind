"use strict";
/* P5b143 —— p141_bootclean_writer.js 的 bank7 调度家族上游探针（p141/p140/…/p13 旧件一字不动）。
 * 问题（p5b142 §4/§12＋p5b138 §5）：$c1==#$11 装载窗内 ring/chain/$04A5 同窗消失 223/256 帧——
 *   饥饿窗里调度主循环去了哪？tickinc 由谁执行？NMI 是否还在跳？title 段的 ring 由谁驱动？
 * 静态底（本批 tools/p143_static_bank7.js 产出的反汇编档案）：
 *   主循环  $ED76 服务段($F2E9/$F3DF/$FAAA)→$ED88 head(STA $F1=#0)→$ED92 LDA $35→$ED94 BMI $EDD6
 *           →($35 bit7=0 才走)$ED96 LDA $34 AND #$08→$ED9C JSR $FC92→一堆 bank0 服务
 *           →$EDBD JSR $FC74→$EDC0 JSR $FC43(=ring 驱动 far-wrap #2+JSR $8000)→…
 *           →$EDD6 JSR $E247→$EDD9 spin(LDA $F1/CMP #2/BCC 原地)→$EDE9 tickinc($04A6=$04A5;INC $04A5)
 *           →$EDF2 modesel($34 bit1→$EE07；$35 bit0→$EE17 JSR $F1A8+JMP $FF85；bit2→$EE1D JSR $F29C)
 *           →$EE04 JMP $ED88。
 *   NMI     $EB50/$EB6E/$EB9B 三入口；出口 $EB5E/$EB92/$EBF7 INC $F1，$EC14 支路不 ++（$f0 bit7 重入护栏）。
 *   title   $EF1F init→$EFC3 loop(JSR $FC43→JSR $E7A2→JSR $D6D0→LDA $45 CMP #$7F 退；否则 $EFD2 spin $F1>=1
 *           →STA $F1=0→回 $EFC3)——每视频帧一圈、不经 $ED88 ⇒ p5b138 title「有 ring 无 chain」的静态候选。
 *   far-wrap $FC20/#1 $8000、$FC34/#5 $8003、$FC43/#2 $8000(ring)、$FC52/#4 $8003、$FC61/#4 $8006、
 *           $FC74/#2 $8003、$FC83/#4 $8000、$FC92/#2 $8000、$FCA1/#2 $8009、$FCB0/#6 $abb0；尾 $FC2F 回页。
 * 差量（其余逐字同 p141）：
 *   ① 调度层钩全部改走 cpu.onEnd pc 匹配（p137 STAG 同法，实例级、天然免跨 boot 中毒）：
 *     站点表见 SITES，每站带期望操作码自检（读 ST.prg[0x10000+log]，不符即抛）。事件 {t:tag,f,lap}，
 *     brmid 另采 b7=(A>>7)（BMI 入场时刻 A＝$35 值）。限流同 p140c³：300/帧/站。
 *   ② ring/K 两个运动层入口仍走 compiled 表幂等挂法（p141 原机制保留），只发 {t,f,lap}（cross-check 用）。
 *   ③ bus.write 新盯 0x04a5→W4a5、0x00f1→Wf1：行形={f,lap,pre,post,ph,x,y,a,boot}（Wc1 同构）。
 *     pokes 不经 bus.write 的口径同 p140；本批五带 pokes 无 $4a5/$f1 写（runs 前预检，见 evidence md）。
 *   ④ --hists A-B[,C-D…]：给定的每个帧窗内，onEnd 每指令把 physOf(pc) 折成 1KB 桶计数，
 *     帧末发 {t:"pch",f,h:{桶hex:笔数}}；窗=24 帧内量级 70 万指令/帧×24，桶数≤数百，行可入库。
 *     射程：onEnd＝编译块逐指令末钩（与 lap 同尺），非总周期数；未编译段等尺走 onEnd 与否不在本批证明。
 *   ⑤ frame 行加列 f0/f1/f2/f4/s34/s35/e8/e0/c1/a4（调度状态逐帧值）。
 * 用法同 p141：node tools/p143_tick_upstream.js --tape 带 --frames N --win A-B [--resetok 1] [--hists A-B,..] --json 出 */

const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"=")))
    throw new Error("arg 严格化：参数必须空格形 \""+n+" 值\"，不接受 \""+n+"=\" 形（argv 里出现了 "+argv.find(a=>a.startsWith(n+"="))+"）");
  return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
const HISTS=arg("--hists","").split(",").filter(Boolean).map(s=>s.split("-").map(v=>parseInt(v,10)));
const inHist=f=>HISTS.some(([a,b])=>f>=a&&f<b);
const TAPE=arg("--tape","tapes/tape_play1.json");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
if(RESETS.length&&arg("--resetok","0")!=="1")
  throw new Error("带内含复位（f<N 全域）："+RESETS.join(",")+"——多 boot 带须显式 --resetok=1");
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
{ const bad=[]; for(const [f,ws] of pokes) for(const [a] of ws) if(a===0x04a5||a===0x00f1) bad.push(f+":$"+a.toString(16));
  if(bad.length) throw new Error("带内 pokes 动了本批承重格（$4a5/$f1）："+bad.join(",")+"——W4a5/Wf1 口径失效，须先在 evidence md 登记"); }
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ST=require("./paramlife_static.js");
const prg=ST.prg;
/* ── 站点表（log 地址，bank7；ph=0x10000+log）；期望操作码逐站自检 ───────────── */
const SITES=[
 [0xEB50,0x48,"nmiA"],[0xEB6E,0x48,"nmiB"],[0xEB9B,0x48,"nmiC"],
 [0xEB5E,0xe6,"inc1a"],[0xEB92,0xe6,"inc1b"],[0xEBF7,0xe6,"inc1c"],[0xEC14,0x68,"noinc"],
 [0xED76,0x20,"svc"],[0xED88,0xa9,"head"],[0xED94,0x30,"brmid"],[0xED9C,0x20,"fwC92c"],
 [0xEDBD,0x20,"fwC74c"],[0xEDC0,0x20,"chain"],[0xEDD6,0x20,"skip"],[0xEDD9,0xa5,"spin"],
 [0xEDE9,0xad,"tickinc"],[0xEDF2,0xa5,"modesel"],[0xEE04,0x4c,"loop"],[0xEE07,0xad,"br34b1"],
 [0xEE11,0x20,"h093"],[0xEE17,0x20,"h1a8"],[0xEE1D,0x20,"h29c"],
 [0xEF1F,0x20,"tinit"],[0xEFC3,0x20,"tloop"],[0xEFD2,0xa5,"tspin"],[0xEFDE,0x20,"twait"],
 [0xFC20,0x8d,"fwC20"],[0xFC34,0xad,"fwC34"],[0xFC43,0xad,"fwC43"],[0xFC52,0xad,"fwC52"],
 [0xFC61,0xad,"fwC61"],[0xFC74,0xad,"fwC74"],[0xFC83,0xad,"fwC83"],[0xFC92,0xad,"fwC92"],
 [0xFCA1,0xad,"fwCA1"],[0xFCB0,0xad,"fwCB0"]];
const SITE=new Map();
for(const [log,op,tag] of SITES){ const ph=0x10000+log;
  if(prg[ph]!==op) throw new Error("bank7 挂点自检失败 log$"+log.toString(16)+" 期望操作码 "+op.toString(16)+" 实得 "+prg[ph].toString(16));
  SITE.set(log,tag); }
/* 站点每(帧,站)限流表（p140c³ 同法） */
const SCAP={};
const JOUT=arg("--json","/tmp/p143.jsonl");
const FDFLG=fs.openSync(JOUT,"w"); let WBUF="";
const cs={};
const logs={push:(l)=>{ cs[l.t]=(cs[l.t]||0)+1; WBUF+=JSON.stringify(l)+"\n";
  if(WBUF.length>=1048576){ fs.writeSync(FDFLG,WBUF); WBUF=""; }}};
const NEGP=JOUT+".neg.jsonl"; const FDN=fs.openSync(NEGP,"w"); let NBUF="";
const neg={push:(o)=>{ NBUF+=JSON.stringify(o)+"\n"; cs["_neg_"+o.neg]=(cs["_neg_"+o.neg]||0)+1;
  if(NBUF.length>=1048576){ fs.writeSync(FDN,NBUF); NBUF=""; }}};
const cnt={};
const bump=(k)=>{cnt[k]=(cnt[k]||0)+1;};
let machine=null,m=null,cpu=null,bus=null,cc=null;
let frame=0, lap=-1, boots=0, REHOOK=0, REHOOK_IN=0;
const DEP={}; const REX={};
/* PC 桶：本帧直方图（onEnd 逐指令，1KB 桶） */
let PC_H=null;
/* ── ② ring/K：compiled 表幂等挂法（p141 原样，缩表） ─────────────────────── */
const MYW=new WeakSet(),CLEANF=new Map();
const hook=(ph,tag,fn)=>{ let orig=cpu.compiled[ph];
  if(!orig){ neg.push({neg:"no_compiled_shell",ph:ph.toString(16),tag}); return; }
  if(MYW.has(orig)){ if(!CLEANF.has(ph)) throw new Error("hook: wrapper without clean memo @ph$"+ph.toString(16));
    orig=CLEANF.get(ph); REHOOK++; if(inWin(frame)){ REHOOK_IN++; logs.push({t:"rehook",f:frame,ph,tag}); } }
  else CLEANF.set(ph,orig);
  const w=(c)=>{ if(DEP[ph]){
    const rk=ph+":"+frame; if(REX.last!==rk){ REX.last=rk; neg.push({neg:"hook_reentry",f:frame,ph:ph.toString(16),tag}); }
    REX.n=(REX.n||0)+1;
    REX.per=REX.per||{}; REX.per[ph]=(REX.per[ph]||0)+1;
    if(REX.per[ph]>1000&&CLEANF.has(ph)&&cpu.compiled[ph]!==CLEANF.get(ph)){
      cpu.compiled[ph]=CLEANF.get(ph);
      neg.push({neg:"runaway_disarm",f:frame,ph:ph.toString(16),tag,n:REX.per[ph]}); }
    orig(c); return; }
    DEP[ph]=1;
    if(inWin(frame)){
      if(w._f!==frame){ w._f=frame; w._n=0; }
      w._n++;
      if(w._n<=300){ const L={t:tag,f:frame,lap}; fn(L,c); logs.push(L); }
      else { if(w._n===301) logs.push({t:"flood_suppress",f:frame,tag,ph:ph.toString(16)}); bump("flood_"+tag); } }
    bump(tag); orig(c); DEP[ph]=0; };
  MYW.add(w); cpu.compiled[ph]=w; };
function boot(){
  { const M0=require(path.join(W,"game/gen/dd2.prg.gen.js"));
    let n=0; for(const [ph,orig] of CLEANF) if(MYW.has(M0[ph])){ M0[ph]=orig; n++; }
    if(n) logs.push({t:"bootclean",n,f:frame}); }
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(WD,"idiom/index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; cc=bus.codeConst; boots++;
  /* ① 调度层：onEnd pc 匹配（p137 STAG 同法）＋lap＋PC 桶 */
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const pc=cpu.pc;
    if(PC_H){ const ph=cpu.physOf(pc); if(ph>=0) PC_H[(ph>>>10).toString(16)]=(PC_H[(ph>>>10).toString(16)]||0)+1; }
    const tag=SITE.get(pc);
    if(tag&&cpu.physOf(pc)===0x10000+pc){
      if(pc===0xed88) lap++;
      if(inWin(frame)){ const k=pc+":"+frame; const n=(SCAP[k]=(SCAP[k]||0)+1);
        if(n<=300){ const L={t:tag,f:frame,lap}; if(tag==="brmid") L.b7=(cpu.a>>7)&1;
          if(tag==="fwC43"||tag==="fwC34"){ const sp=cpu.sp&0xff;   /* 入场时刻 JSR 已压栈：栈顶两字节+1＝返回址＝caller 归属 */
            L.ret=(((m[0x100+((sp+2)&0xff)]<<8)|m[0x100+((sp+1)&0xff)])+1)&0xffff; }
          logs.push(L); }
        else if(n===301) logs.push({t:"flood_suppress",f:frame,tag,ph:"1"+pc.toString(16)}); }
      bump("s_"+tag); }
    if(oe) oe(); };
  /* ② 运动层缩表：只留 ring/K 做 cross-check */
  for(const [ph,tag] of [[0x8058,"ring"],[0x9e38,"K"]]) hook(ph,tag,(L)=>{});
  /* ③ 参数格写：$04a5/$00f1 */
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(inWin(frame)&&(addr===0x04a5||addr===0x00f1)){
      const t=addr===0x04a5?"W4a5":"Wf1";
      logs.push({t,f:frame,lap,pre:m[addr],post:value,ph:cpu.physOf(cpu.pc),x:cpu.x,y:cpu.y,a:cpu.a,boot:boots});
      bump(t); }
    return ow(addr,value); };
}
boot();
for(let f=0;f<N;f++){ frame=f;
  if(RESETS.includes(f)){ if(inWin(f)) logs.push({t:"boot",f,lap,b:boots+1}); boot(); }
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  PC_H=inHist(f)?{}:null;
  machine.frame();
  if(inWin(f)){ logs.push({t:"frame",f,lap,a4:m[0x4a5],f0:m[0xf0],f1:m[0xf1],f2:m[0xf2],f4:m[0xf4],
    s34:m[0x34],s35:m[0x35],e8:m[0xe8],e0:m[0xe0],c1:m[0xc1]});
    if(PC_H){ const h={}; for(const k of Object.keys(PC_H).sort()) h[k]=PC_H[k];
      logs.push({t:"pch",f,h}); } } }
logs.push({t:"band",tape:TAPE,win:[S0,S1],frames:N,hists:HISTS,resetFrames:RESETS,
  pokesIn:[...pokes.keys()].filter(f=>f>=S0&&f<S1).length});
logs.push({t:"tail",boots,REHOOK,REHOOK_IN,reentry:REX.n||0});
if(WBUF){fs.writeSync(FDFLG,WBUF);WBUF="";} fs.closeSync(FDFLG); if(NBUF){fs.writeSync(FDN,NBUF);NBUF="";} fs.closeSync(FDN);
const evTotal=Object.values(cs).reduce((a,b)=>a+b,0);
console.log("帧窗 "+S0+".."+(S1-1)+" 事件="+evTotal+" lap="+lap+" boots="+boots+" REHOOK="+REHOOK+"(窗内 "+REHOOK_IN+") 站点计数="+JSON.stringify(cnt)
  +"\n  事件行计数="+JSON.stringify(cs)
  +"\n  NEG 条数="+(Object.keys(cs).filter(k=>k.startsWith("_neg_")).reduce((a,k)=>a+cs[k],0))+"（明细见 "+NEGP+"）");
