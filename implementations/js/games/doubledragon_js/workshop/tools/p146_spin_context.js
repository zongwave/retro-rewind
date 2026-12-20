"use strict";
/* P5b146 —— spin 上游语境量具：谁发起了这次 VBlank 等待（fork p145 骨架，钩位全换）。
 * 静态前提（本批用 tools/p145_dis.js 现算，全部单拷贝、无 bank 双身）：
 *   LD＝log$CD20..$CDC5 场景/CHR 装载器（体签名 8519ADFFBF4820D0FC20B8FEA5E9 全 ROM 唯一命中 ph$1cd20）
 *      ＝ sta $19; lda $bfff; pha; jsr $FCD0(→$CD29); jsr $FEB8; …两次 VBlank 等待… jsr $FCD0(→$CDBA); rts
 *      静态 JSR $CD20 共 4 站：log$C0AB／log$EF42／log$F1EB／log$FB1D（无 JMP $CD20）
 *   SY＝log$E214 起 VBlank 同步子程序（体签名 20D0FC20B8FE2098E7AD0220 全 ROM 唯一命中 ph$1e214）
 *      ＝ jsr $FCD0(→$E217); jsr $FEB8; jsr $E798; lda $2002; 归零 scroll…
 *      静态 JSR $E214 共 9 站：log$952B／EF3D／EFAF／F06E／F0AF／F1BA／F2B8／F30C／F3F3（无 JMP $E214）
 * 要回答：①饥饿窗内每次 $FCD0 spin 归属到哪个上游（LD 两次 spin／SY 一次 spin／其它）；
 *   ②发起者的命令语境：命令寄存器 $422 与命令游标 $FC/$FD/$FF 的现值分布；
 *   ③调用者名册是否闭合（ld20 的栈帧返回址 ⊆ 静态 4 站+1；sync 记录的是**外层**返回址，只登记不裁决）。
 * 口径：onEnd＝指令执行完后的 PC＝到达址；站点行＝"即将执行 log 处指令"（挂点字节自检＋cpu.physOf 双钉）；
 *   栈顶字节在 m[sp+1]（本核 push＝先写后减）⇒ JSR 帧解码 ret＝((m[sp+2]<<8)|m[sp+1])+1。
 *   ★同一字段 ret 在两处语义不同，故随行带 retKind：ld20＝jsrFrame（JSR $CD20 自己的返回址）；
 *     sync＝enclosingFrame（$E214 的 JSR 尚未 push，栈顶是外层调用者的返回址）。
 * 用法：node p146_spin_context.js --tape tapes/tape_play_l12.json --win 9118-9338 --frames 9338 --json /tmp/p146_l12.jsonl
 *       带内含复位须 --resetok 1。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"=")))
    throw new Error("arg 严格化：参数必须空格形");
  return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","9338"),10);
const [S0,S1]=arg("--win","9118-9338").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
const TAPE=arg("--tape","tapes/tape_play_l12.json");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
if(RESETS.length&&arg("--resetok","0")!=="1")
  throw new Error("带内含复位："+RESETS.join(",")+"——须显式 --resetok 1");
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
{ const bad=[]; for(const [f,ws] of pokes) for(const [a] of ws)
    if(a===0xec||a===0xe9||a===0xf1||a===0xf0||a===0x2000) bad.push(f+":$"+a.toString(16));
  if(bad.length) throw new Error("带内 pokes 动了 NMI/spin 机制单元（读数口径失效）："+bad.slice(0,8).join(",")); }
const HOTCTX=[0x422,0xfc,0xfd,0xff];
{ const bad=[]; for(const [f,ws] of pokes) for(const [a] of ws)
    if(HOTCTX.includes(a)) bad.push(f+":$"+a.toString(16));
  if(bad.length) throw new Error("带内 pokes 动了命令语境单元（cmd/fc/fd/ff 读数口径失效）："+bad.slice(0,8).join(",")); }
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ST=require("./paramlife_static.js");
const prg=ST.prg;
/* 站点＝到达址＋挂点字节自检 */
const SITES=[
 /* spin 上游＝全 ROM 静态 JSR $FCD0 名册 15 站（现算：node tools/p145_dis.js --scan 20D0FC） */
 [0xCD26,0x20,"s_cd26"],[0xCDB7,0x20,"s_cdb7"],[0xE214,0x20,"s_e214"],
 [0xED2B,0x20,"s_ed2b"],[0xEE96,0x20,"s_ee96"],[0xEF37,0x20,"s_ef37"],
 [0xEF90,0x20,"s_ef90"],[0xF076,0x20,"s_f076"],[0xF0B5,0x20,"s_f0b5"],
 [0xF2BE,0x20,"s_f2be"],[0xF32C,0x20,"s_f32c"],[0xF417,0x20,"s_f417"],
 [0xF48D,0x20,"s_f48d"],[0xF5B0,0x20,"s_f5b0"],[0xF5C5,0x20,"s_f5c5"],
 /* 等待尾 $FCE3 的直呼名册 4 站（现算：--scan 20E3FC；$FCE3 同时是 spin 落穿入口） */
 [0x9507,0x20,"t_9507"],[0xD875,0x20,"t_d875"],[0xEE84,0x20,"t_ee84"],[0xEF87,0x20,"t_ef87"],
 /* 例程入口 */
 [0xCD20,0x85,"ld20"],   // LD 入口 sta $19；ret＝JSR $CD20 自己的返回址（静态 4 站+1）
 [0xFCD1,0xA5,"fcdIn"],  // spin 入口（p145 同址同口径，配对用）
 [0xFCE3,0xA5,"fcdOut"], // 等待尾入口（落穿 prev=="fce1" 或直呼 prev=="9507|d875|ee84|ef87"）
 [0xFF60,0x24,"nmiIn"]   // 卫生判据：窗内 NMI 到达（预测 0 行——spin 期间的 NMI 走 $FFFA 另一路）
];
const SITE=new Map();
for(const [log,op,tag] of SITES){ const ph=0x10000+log;
  if(prg[ph]!==op) throw new Error("挂点自检失败 log$"+log.toString(16)+" 期望 "+op.toString(16)+" 实得 "+prg[ph].toString(16));
  SITE.set(log,tag); }
const SCAP={};
const JOUT=arg("--json","/tmp/p146.jsonl");
const FDFLG=fs.openSync(JOUT,"w"); let WBUF="";
const cs={};
const logs={push:(l)=>{ cs[l.t]=(cs[l.t]||0)+1; WBUF+=JSON.stringify(l)+"\n";
  if(WBUF.length>=1048576){ fs.writeSync(FDFLG,WBUF); WBUF=""; }}};
const cnt={}; const bump=(k)=>{cnt[k]=(cnt[k]||0)+1;};
let machine=null,m=null,cpu=null,bus=null;
let frame=0, boots=0;
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(WD,"idiom/index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  const oe=cpu.onEnd;
  let PREVPC=-1;
  let SPIN=null;
  cpu.onEnd=()=>{ const pc=cpu.pc;
    const tag=SITE.get(pc);
    if(tag&&cpu.physOf(pc)===0x10000+pc){
      if(inWin(frame)){ const k=pc+":"+frame; const n=(SCAP[k]=(SCAP[k]||0)+1);
        if(n<=300){ const L={t:tag,f:frame,prev:PREVPC.toString(16)};
          const sp=cpu.sp&0xff;
          const hex8=(p)=>{let h="";for(let i=0;i<8;i++)h+=m[0x100+((p+i)&0xff)].toString(16).padStart(2,"0");return h;};
          const cmd=m[0x422],fc=m[0xfc],fd=m[0xfd],ff=m[0xff];
          switch(tag){
            case "ld20": { // 刚执行完 JSR $CD20 ⇒ 栈顶＝本次 JSR 的返回址-1
              L.retKind="jsrFrame"; // 刚执行完 JSR $CD20 ⇒ 栈顶＝本次 JSR 的返回址-1
              L.ret=(((m[0x100+((sp+2)&0xff)]<<8)|m[0x100+((sp+1)&0xff)])+1)&0xffff;
              L.cmd=cmd; L.fc=fc; L.fd=fd; L.ff=ff; L.f1=m[0xf1]; L.ec=m[0xec]; L.sp=sp; L.stk=hex8(sp);
              break; }
            case "x_sync_unused": break;
            case "s_cd26": case "s_cdb7": case "s_e214": case "s_ed2b": case "s_ee96":
            case "s_ef37": case "s_ef90": case "s_f076": case "s_f0b5": case "s_f2be":
            case "s_f32c": case "s_f417": case "s_f48d": case "s_f5b0": case "s_f5c5":
              L.ret=(pc+3)&0xffff; L.cmd=cmd; L.fc=fc; L.fd=fd; L.ff=ff; L.ec=m[0xec]; break;
            case "t_9507": case "t_d875": case "t_ee84": case "t_ef87":
              L.ret=(pc+3)&0xffff; L.cmd=cmd; L.fc=fc; L.fd=fd; L.ff=ff; L.ec=m[0xec]; break;
            case "fcdIn":
              L.ret=(((m[0x100+((sp+3)&0xff)]<<8)|m[0x100+((sp+2)&0xff)])+1)&0xffff; // pha 之后：PCL-1@sp+2,PCH@sp+3
              L.ec=m[0xec]; L.e9=m[0xe9]; L.a=cpu.a; L.sp=sp; L.stk=hex8(sp);
              SPIN={f0:frame,ret:L.ret,ec0:m[0xec]};
              break;
            case "fcdOut":
              L.ec=m[0xec]; L.via=(PREVPC===0xFCE1)?"fall":"direct"; L.d1=frame-(SPIN?SPIN.f0:frame);
              if(SPIN){ L.spinRet=SPIN.ret; L.ec0=SPIN.ec0; }
              SPIN=null; break;
            case "nmiIn": L.ec=m[0xec]; L.e9=m[0xe9]; L.f1=m[0xf1]; L.f0=m[0xf0]; break;
          }
          logs.push(L); }
        else if(n===301) logs.push({t:"flood_suppress",f:frame,tag,ph:"1"+pc.toString(16)}); }
      bump("s_"+tag); }
    PREVPC=pc;
    if(oe) oe(); };
  /* 命令语境 census：$422 的写（谁在改命令寄存器）＋$FC/$FD/$FF 游标的写 */
  const CEN={cap:{cmd:2000,cur:6000},n:{cmd:0,cur:0}};
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(inWin(frame)){
      if(addr===0x422&&CEN.n.cmd<CEN.cap.cmd){ CEN.n.cmd++;
        logs.push({t:"wCmd",f:frame,v:value,pre:m[0x422],ph:cpu.physOf(cpu.pc)}); }
      else if((addr===0xfc||addr===0xfd||addr===0xff)&&CEN.n.cur<CEN.cap.cur){ CEN.n.cur++;
        logs.push({t:"wCur",f:frame,a:addr,v:value,pre:m[addr],ph:cpu.physOf(cpu.pc)}); } }
    return ow(addr,value); };
}
boot();
for(let f=0;f<N;f++){ frame=f;
  if(RESETS.includes(f)){ if(inWin(f)) logs.push({t:"boot",f,b:boots+1}); boot(); }
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
  if(inWin(f)) logs.push({t:"frame",f,f1:m[0xf1],ec:m[0xec],e9:m[0xe9],nmi:!!(m[0xe9]&0x80),
    cmd:m[0x422],fc:m[0xfc],fd:m[0xfd],ff:m[0xff]}); }
logs.push({t:"band",tape:TAPE,win:[S0,S1],frames:N,resetFrames:RESETS});
logs.push({t:"tail",boots});
if(WBUF){fs.writeSync(FDFLG,WBUF);WBUF="";} fs.closeSync(FDFLG);
console.log("窗 "+S0+".."+(S1-1)+" 计数="+JSON.stringify(cnt)+"\n  行="+JSON.stringify(cs));
