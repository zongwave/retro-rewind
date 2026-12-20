"use strict";
/* P5b144 —— p143_tick_upstream.js 的脚本泵探针（p143 及旧件一字不动）。
 * 问题（p5b143 §4/§7）：饥饿窗（l12[9118,9338)／advL4[9784,10037)）调度全哑、CPU 在脚本泵里转——
 *   ①泵（$FAAA）与泵圈（$FAC3）在饥饿窗内是否真在跑、由谁发起（p143 现算 fwC20 窗内仅 4/220、4/253
 *     ⇒「每帧经 $FC20 调 $8000」不成立，CPU 应在圈/wait/spin 处转）；
 *   ②谁置 $063F bit7（$FB7F 握手只轮询不置位；静态 exact 候选 ph$08a71（bank6 窗 STA $063F）＋泵自身路径）；
 *   ③$0422（命令号）与 $E0/$E1（$FB3F 轮询对＝装载环出口含 bit4）的写手名册。
 * 静态底（本批反汇编 ph$1faa0-$1fbe0 逐条核过，log＝ph-0x10000）：
 *   泵 $FAAA：LDA $35|#$02→STA $35→JSR $FEB8→SEI→$FC=0→$FBC6[$0422] 片段数（0 则 RTS）→STA $FD 预算。
 *   圈 $FAC3(op 20)：JSR $FEB8；$35 bit1 清→$FAF4；$0422 变 0→JMP $FB72 退出。
 *     $FAF4：$34 bit2 置→清位退出；清→$FB03：($FBD6+2*$0422)→$29:$2A、$FF=#$C8、
 *     $FB16(op a4) ldy $fc→$FB18 lda ($29),Y→JSR $FC04（字符重映射）→
 *     $FB1D(op 20) JSR $CD20/$F638/$F02E→$EC=#$40、$F0=0→JSR $FEAC→JSR $FC20(palette0,bank5 $8000)→
 *     wait1 $FB91(op a9，$F1=0 自旋至≥1＝等一帧)→JSR $FB7F→预算圈 $FB3B：($E0|$E1)&$D0 非零或 $F1≥3 出；
 *     DEC $FF 到 0 出；$FE bit4→退；INC $FC（±DEC $FD）回 $FAC3。
 *   $FB7F(op 8d) STA $063F（入场时 A＝调用者给的定值：调用站 $FB38→A=$00／$FB55→A=$01）→
 *     圈{JSR $FB91(1帧)→JSR $D6D0(op 20)→BPL 直到 $063F bit7 置}→JSR $FB91→RTS。
 *   出口 $FB72：palette0 $FC20→JSR $FEB8→SEI→JSR $D875→RTS（栈顶＝泵的 caller＝泵发起者候选）。
 *   far-wrap：$FC20＝bank5→$8000；$FC34＝bank5→$8003(NMI wrap)；$FC43＝bank2→$8000(ring)。同窗不同码。
 * 差量（其余逐字同 p143）：
 *   ① 站点表换泵家族＋保留调度相关站（correlation）：pump/loop0/ivec/ifrag/hand/d6d0/wait1/exit＋
 *     head/spin/tickinc/chain/loop/tloop/fwC43/fwC34/fwC20。loop0/hand/exit 附 16 字节栈窗 hex
 *     （m[0x100+((sp+i)&0xff)]，i=0..15；每两字节(+1)＝一条 JSR 返回址候选）；hand 另记 ret 与 A 定值；
 *     ivec 记 cmd=$0422/vec=$29:$2A/fc=$FC/budget=$FF；ifrag 记 frag=A(重映射后)/Y=$FC/vec。
 *   ② ring/K compiled 钩保留（cross-check 同 p143）。
 *   ③ bus.write 盯 $04a5→W4a5、$00f1→Wf1、$063f→W063f、$0422→W0422、$00e0→WE0、$00e1→WE1
 *     （行形 {t,f,lap,pre,post,ph,x,y,a,boot}）；pokes 预检扩到这六格。
 *   ④ frame 行加列 c3f=$063F、c22=$0422、e1=$E1。
 * 用法同 p143：node tools/p144_script_pump.js --tape 带 --frames N --win A-B [--resetok 1] [--hists A-B,..] --json 出 */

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
{ const WATCH=new Set([0x04a5,0x00f1,0x063f,0x0422,0x00e0,0x00e1]);
  const bad=[]; for(const [f,ws] of pokes) for(const [a] of ws) if(WATCH.has(a)) bad.push(f+":$"+a.toString(16));
  if(bad.length) throw new Error("带内 pokes 动了本批承重格（$4a5/$f1/$63f/$422/$e0/$e1）："+bad.join(",")+"——写站名册口径失效，须先在 evidence md 登记"); }
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ST=require("./paramlife_static.js");
const prg=ST.prg;
/* ── 站点表（log 地址；泵族 bank7＋调度相关站；ph=0x10000+log）；期望操作码逐站自检 ── */
const SITES=[
 [0xFAAA,0xa5,"pump"],[0xFAC3,0x20,"loop0"],[0xFB16,0xa4,"ivec"],[0xFB1D,0x20,"ifrag"],
 [0xFB72,0xa9,"exit"],[0xFB7F,0x8d,"hand"],[0xFB85,0x20,"d6d0"],[0xFB91,0xa9,"wait1"],
 [0xED88,0xa9,"head"],[0xEDD9,0xa5,"spin"],[0xEDE9,0xad,"tickinc"],[0xEDC0,0x20,"chain"],
 [0xEE04,0x4c,"loop"],[0xEFC3,0x20,"tloop"],
 [0xFC20,0x8d,"fwC20"],[0xFC34,0xad,"fwC34"],[0xFC43,0xad,"fwC43"]];
const SITE=new Map();
for(const [log,op,tag] of SITES){ const ph=0x10000+log;
  if(prg[ph]!==op) throw new Error("bank7 挂点自检失败 log$"+log.toString(16)+" 期望操作码 "+op.toString(16)+" 实得 "+prg[ph].toString(16));
  SITE.set(log,tag); }
/* 站点每(帧,站)限流表（p140c³ 同法） */
const SCAP={};
const JOUT=arg("--json","/tmp/p144.jsonl");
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
/* ── ② ring/K：compiled 表幂等挂法（p141/p143 原机制保留） ─────────────────── */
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
  /* ① 泵层：onEnd pc 匹配（p137 STAG 同法）＋lap＋PC 桶＋栈窗 */
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const pc=cpu.pc;
    if(PC_H){ const ph=cpu.physOf(pc); if(ph>=0) PC_H[(ph>>>10).toString(16)]=(PC_H[(ph>>>10).toString(16)]||0)+1; }
    const tag=SITE.get(pc);
    if(tag&&cpu.physOf(pc)===0x10000+pc){
      if(pc===0xed88) lap++;
      if(inWin(frame)){ const k=pc+":"+frame; const n=(SCAP[k]=(SCAP[k]||0)+1);
        if(n<=300){ const L={t:tag,f:frame,lap};
          const sp=cpu.sp&0xff;
          if(tag==="loop0"||tag==="hand"||tag==="exit"){ let h="";
            for(let i=0;i<16;i++){ h+=m[0x100+((sp+i)&0xff)].toString(16).padStart(2,"0"); }
            L.stk=h; }
          if(tag==="hand"){ L.a=cpu.a;
            L.ret=(((m[0x100+((sp+2)&0xff)]<<8)|m[0x100+((sp+1)&0xff)])+1)&0xffff; }
          if(tag==="ivec"){ L.cmd=m[0x0422]; L.vec=((m[0x2a]<<8)|m[0x29]); L.fc=m[0xfc]; L.budget=m[0xff]; }
          if(tag==="ifrag"){ L.frag=cpu.a; L.y=cpu.y; L.vec=((m[0x2a]<<8)|m[0x29]); }
          if(tag==="pump"){ L.cmd=m[0x0422]; }
          if(tag==="exit"){ L.ret=(((m[0x100+((sp+1)&0xff)]<<8)|m[0x100+(sp&0xff)])+1)&0xffff; }
          if(tag==="fwC43"||tag==="fwC34"){
            L.ret=(((m[0x100+((sp+2)&0xff)]<<8)|m[0x100+((sp+1)&0xff)])+1)&0xffff; }
          logs.push(L); }
        else if(n===301) logs.push({t:"flood_suppress",f:frame,tag,ph:"1"+pc.toString(16)}); }
      bump("s_"+tag); }
    if(oe) oe(); };
  /* ② 运动层缩表：只留 ring/K 做 cross-check */
  for(const [ph,tag] of [[0x8058,"ring"],[0x9e38,"K"]]) hook(ph,tag,(L)=>{});
  /* ③ 参数格写：$04a5/$00f1/$063f/$0422/$e0/$e1 */
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(inWin(frame)&&(addr===0x04a5||addr===0x00f1||addr===0x063f||addr===0x0422||addr===0x00e0||addr===0x00e1)){
      const t=addr===0x04a5?"W4a5":addr===0x00f1?"Wf1":addr===0x063f?"W063f":addr===0x0422?"W0422":addr===0x00e0?"WE0":"WE1";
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
    s34:m[0x34],s35:m[0x35],e8:m[0xe8],e0:m[0xe0],e1:m[0xe1],c1:m[0xc1],c3f:m[0x63f],c22:m[0x422]});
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
