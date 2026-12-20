"use strict";
/* P5b145 —— 饥饿窗内 NMI 重开链量具（fork p144b 骨架，钩位全换）。
 * 要回答：①泵自旋把 NMI 关掉后，是谁、从哪条调用链重新打开 NMI（JSR $FEAC@log$FEAC 名册）；
 *   ②$FCD0 的 VBlank spin 如何逃逸——静态假说（P5b145 反汇编）＝$FF60 用 BIT $EC 派发四路：
 *     ec bit7=0,bit6=0→$EB50 全量道（RTI 回到 spin）；bit7=0,bit6=1→$FF71 快出道
 *     （pla×4+sta $ec+pla+rts：吃 NMI 帧3字节+$FCD0 序言 pha A/pha $ec 两字节，rts 回到 JSR $FCD0 caller）；
 *     bit7=1,bit6=0→$EB6E 带闸道；bit7=1,bit6=1→$EB9B 存页道。
 *   本件对每次 NMI 记 ec 现值（预测路）＋实际到达路（牙：预测≠实际即红），并记 spin 区间内
 *   ec 的最后一笔写（谁置 bit6），快出道 rts 落点（回 JSR $FCD0 caller 的直证）。
 * ③$E9/$EC/$2000 全写 census（带写后 ph）。口径：onEnd＝指令执行完后的 PC＝到达址；
 *   站点行＝"即将执行 log 处指令"（挂点字节自检钉死）；bus.write 的 ph＝写后 PC（P5b144 已钉）。
 * 用法：node p145_nmi_chain.js --tape tapes/tape_play_l12.json --win 9118-9338 --json /tmp/p145_l12.jsonl
 *       带内含复位须 --resetok 1。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"=")))
    throw new Error("arg 严格化：参数必须空格形");
  return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","6000"),10);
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
  if(bad.length) throw new Error("带内 pokes 动了 NMI 机制单元（census 口径失效）："+bad.slice(0,8).join(",")); }
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ST=require("./paramlife_static.js");
const prg=ST.prg;
/* 站点＝到达址＋挂点字节自检 */
const SITES=[
 [0xFF60,0x24,"nmiIn"],
 [0xFF64,0x50,"pN7"],
 [0xFF69,0x4c,"pGuarded"],
 [0xFF6C,0x50,"pB7c"],
 [0xFF6E,0x4c,"pFull"],
 [0xFF71,0xA5,"pQuick"],
 [0xFF84,0x60,"quickRts"],
 [0xEB51,0x8A,"hFull"],
 [0xEB6F,0x8A,"hGuarded"],
 [0xEB9C,0x8A,"hBanked"],
 [0xEC35,0x8A,"irqIn"],
 [0xEC21,0x68,"isExit"],
 [0xFEB9,0xA5,"nmiOff"],
 [0xFEAD,0xA5,"nmiOn"],
 [0xFCD1,0xA5,"fcdIn"],
 [0xFCE3,0xA5,"fcdOut"],
 [0xEED2,0x20,"armC0"],
 [0xEF9D,0xA9,"arm40b"],
 [0xF0DE,0xA9,"arm80"],
 [0xF1C7,0xA9,"arm40c"],
 [0xF33E,0xA9,"arm80b"],
 [0xFB2A,0xA9,"arm40"],
 [0xFB7F,0x8D,"hand"],
 [0xFB85,0x20,"d6d0"],
 [0xFAC3,0x20,"loop0"],
 [0xFAAA,0xA5,"pump"],
 [0x9513,0x20,"pumpLand"]
];
const SITE=new Map();
for(const [log,op,tag] of SITES){ const ph=0x10000+log;
  if(prg[ph]!==op) throw new Error("挂点自检失败 log$"+log.toString(16)+" 期望 "+op.toString(16)+" 实得 "+prg[ph].toString(16));
  SITE.set(log,tag); }
const SCAP={};
const JOUT=arg("--json","/tmp/p145.jsonl");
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
          const rd16=(o)=>(((m[0x100+((sp+o+3)&0xff)]<<8)|m[0x100+((sp+o+2)&0xff)])>>>0); // 栈顶字节在 m[sp+1]（核 push＝先写后减）：A@m[sp+1],PCL-1@m[sp+2],PCH@m[sp+3]
          switch(tag){
            case "nmiIn": L.ec=m[0xec]; L.e9=m[0xe9]; L.f1=m[0xf1]; L.f0=m[0xf0];
              if(SPIN) SPIN.nmiIn++; break;
            case "pN7": case "pB7c": L.ec=m[0xec]; break;
            case "pGuarded": case "pFull": L.ec=m[0xec]; break;
            case "pQuick": L.ec=m[0xec]; if(SPIN) SPIN.pQuick++; break;
            case "hFull": if(SPIN) SPIN.hFull++; L.ec=m[0xec]; break;
            case "hGuarded": if(SPIN) SPIN.hGuarded++; L.ec=m[0xec]; break;
            case "hBanked": if(SPIN) SPIN.hBanked++; L.ec=m[0xec]; break;
            case "isExit": L.ec=m[0xec]; L.e9=m[0xe9]; L.sp=sp; break;
            case "quickRts": { const p=sp&0xff;
              L.pulled=((m[0x100+((p+2)&0xff)]<<8)|m[0x100+((p+1)&0xff)]); L.ret=((L.pulled&0xffff)+1)&0xffff;
              { let h=""; for(let i=0;i<8;i++) h+=m[0x100+((p+i)&0xff)].toString(16).padStart(2,"0"); L.stk=h; }
              L.ec=m[0xec]; L.spx=p; break; }
            case "nmiOff": case "nmiOn": case "fcdIn":
              L.ret=(rd16(0)+1)&0xffff; L.ec=m[0xec]; L.e9=m[0xe9]; L.a=cpu.a; L.sp=sp;
              { let h=""; for(let i=0;i<8;i++) h+=m[0x100+((sp+i)&0xff)].toString(16).padStart(2,"0"); L.stk=h; }
              if(tag==="fcdIn") SPIN={f0:frame,nmiIn:0,hFull:0,hGuarded:0,hBanked:0,pQuick:0,lastEc:null,lastE9:null,ec0:m[0xec]};
              break;
            case "fcdOut": { L.ec=m[0xec]; L.d1=frame-(SPIN?SPIN.f0:frame);
              if(SPIN){ L.nmiIn=SPIN.nmiIn; L.hFull=SPIN.hFull; L.hGuarded=SPIN.hGuarded;
                L.hBanked=SPIN.hBanked; L.pQuick=SPIN.pQuick; L.ec0=SPIN.ec0;
                L.lastEc=SPIN.lastEc; L.lastE9=SPIN.lastE9; }
              SPIN=null; break; }
            case "armC0": case "arm40b": case "arm80": case "arm40c": case "arm80b": case "arm40":
              L.ec=m[0xec]; break;
            case "hand": L.a=cpu.a; break;
            case "loop0": case "pump": case "pumpLand": L.cmd=m[0x422]; break;
          }
          logs.push(L); }
        else if(n===301) logs.push({t:"flood_suppress",f:frame,tag,ph:"1"+pc.toString(16)}); }
      bump("s_"+tag); }
    PREVPC=pc;
    if(oe) oe(); };
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(inWin(frame)){
      if(addr===0xec){ if(CEN.n.ec<CEN.cap.ec){ CEN.n.ec++;
          logs.push({t:"wEc",f:frame,v:value,pre:m[0xec],ph:cpu.physOf(cpu.pc)}); }
        if(SPIN) SPIN.lastEc={f:frame,v:value,ph:cpu.physOf(cpu.pc)}; }
      else if(addr===0xe9){ if(CEN.n.e9<CEN.cap.e9){ CEN.n.e9++;
          logs.push({t:"wE9",f:frame,v:value,pre:m[0xe9],ph:cpu.physOf(cpu.pc)}); }
        if(SPIN) SPIN.lastE9={f:frame,v:value,ph:cpu.physOf(cpu.pc)}; }
      else if(addr===0x2000&&CEN.n.p2000<CEN.cap.p2000){ CEN.n.p2000++;
        logs.push({t:"w2000",f:frame,v:value,nmi:!!(value&0x80),ph:cpu.physOf(cpu.pc)}); } }
    return ow(addr,value); };
  const CEN={cap:{ec:4000,e9:6000,p2000:6000},n:{ec:0,e9:0,p2000:0}};
}
boot();
for(let f=0;f<N;f++){ frame=f;
  if(RESETS.includes(f)){ if(inWin(f)) logs.push({t:"boot",f,b:boots+1}); boot(); }
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
  if(inWin(f)) logs.push({t:"frame",f,f1:m[0xf1],ec:m[0xec],e9:m[0xe9],nmi:!!(m[0xe9]&0x80),
    c3f:m[0x63f],c22:m[0x422],e0:m[0xe0],e1:m[0xe1]}); }
logs.push({t:"band",tape:TAPE,win:[S0,S1],frames:N,resetFrames:RESETS});
logs.push({t:"tail",boots});
if(WBUF){fs.writeSync(FDFLG,WBUF);WBUF="";} fs.closeSync(FDFLG);
console.log("窗 "+S0+".."+(S1-1)+" 计数="+JSON.stringify(cnt)+"\n  行="+JSON.stringify(cs));
