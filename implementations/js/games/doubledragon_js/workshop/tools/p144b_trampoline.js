"use strict";
/* P5b144b —— p144_script_pump.js 的 RAM 蹦床微探针（p144 件一字不动，本件只跑 l12/advL4）。
 * 要回答：①泵体中段（$FAC3）稳态再入由谁发起——p144 exit 行栈顶返回址 $12fb/$12fa 落 RAM 区，
 *   假说＝RAM $12xx 驻留蹦床（JSR $FAC3 三字节 20 C3 FA 写进 RAM）。
 *   取证：bus.write 盯 $1200-$13FF 全段（Wram 行：f,addr,pre,post,ph）＋首个 loop0 时 RAM $1200-$13FF 全量 dump。
 * ②预算圈 $FB3B 每轮的 $FF 链：budget0 站（log$FB3D op 85，STA $F1=#0 后 pc=$FB3F 之前一指令末）
 *   ——挂 $FB3B(op a9 LDA #0) 记 ffe=$FF 现值，打印 DEC 链是否 200→…连续。
 * ③$FB51 出圈站记 fev/a/e0/e1/fdd/cmd。★口径（P5b144 裁决）：onEnd＝指令执行完后的 PC（到达址），
 *   本站在 $FB45 bne taken（闩锁边，a=($E0|$E1)&$D0）或 $FB4F bne 落穿（$FF 预算耗尽边，a=$f1 值）时触发，
 *   即 STA $FE 执行【前】——fev 是上一笔写 $FE 的旧值（件内链 fev[i]==a[i-1] 可验），本笔将写入的值是 a。
 * ④v2：exitRts 站（log$FB7E op 60 RTS）＋land 行＝RTS 实际落点 pc（p144 三次 exit 栈顶恒 $12fc 落 RAM，
 *   但 ram12 dump 全 $ff 且窗内 Wram=0 ⇒ 假说互相矛盾，唯一裁决＝直接看 RTS 落在哪）。
 *   同时 ramrun 检测器：任何 pc∈$1000-$1FFF 的 onEnd 都记行（限流 400，带 prev）。
 * 用法同 p144。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"=")))
    throw new Error("arg 严格化：参数必须空格形");
  return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
const TAPE=arg("--tape","tapes/tape_play_l12.json");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
if(RESETS.length&&arg("--resetok","0")!=="1")
  throw new Error("带内含复位："+RESETS.join(",")+"——须显式 --resetok 1");
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
{ const bad=[]; for(const [f,ws] of pokes) for(const [a] of ws) if(a>=0x1200&&a<0x1400) bad.push(f+":$"+a.toString(16));
  if(bad.length) throw new Error("带内 pokes 动了 $1200-$13FF（蹦床区）："+bad.slice(0,8).join(",")+"——Wram 口径失效"); }
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ST=require("./paramlife_static.js");
const prg=ST.prg;
const SITES=[
 [0xFAAA,0xa5,"pump"],[0xFAC3,0x20,"loop0"],[0xFB16,0xa4,"ivec"],[0xFB1D,0x20,"ifrag"],
 [0xFB3B,0xa9,"budget0"],[0xFB51,0x85,"d0exit"],
 [0xFB72,0xa9,"exit"],[0xFB7E,0x60,"exitRts"],[0xFB7F,0x8d,"hand"],[0xFB85,0x20,"d6d0"],[0xFB91,0xa9,"wait1"]];
const SITE=new Map();
for(const [log,op,tag] of SITES){ const ph=0x10000+log;
  if(prg[ph]!==op) throw new Error("挂点自检失败 log$"+log.toString(16)+" 期望 "+op.toString(16)+" 实得 "+prg[ph].toString(16));
  SITE.set(log,tag); }
const SCAP={};
const JOUT=arg("--json","/tmp/p144b.jsonl");
const FDFLG=fs.openSync(JOUT,"w"); let WBUF="";
const cs={};
const logs={push:(l)=>{ cs[l.t]=(cs[l.t]||0)+1; WBUF+=JSON.stringify(l)+"\n";
  if(WBUF.length>=1048576){ fs.writeSync(FDFLG,WBUF); WBUF=""; }}};
const NEGP=JOUT+".neg.jsonl"; const FDN=fs.openSync(NEGP,"w"); let NBUF="";
const neg={push:(o)=>{ NBUF+=JSON.stringify(o)+"\n"; cs["_neg_"+o.neg]=(cs["_neg_"+o.neg]||0)+1; }};
const cnt={}; const bump=(k)=>{cnt[k]=(cnt[k]||0)+1;};
let machine=null,m=null,cpu=null,bus=null;
let frame=0, boots=0, RAMDUMPED=0, WRAMN=0;
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(WD,"idiom/index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  const oe=cpu.onEnd;
  let PREVPC=-1, LANDPEND=0, RUNN=0;
  cpu.onEnd=()=>{ const pc=cpu.pc;
    if(LANDPEND){ LANDPEND=0; logs.push({t:"land",f:frame,pc:pc.toString(16),ph:cpu.physOf(pc),from:"$FB7E",prev:PREVPC.toString(16)}); }
    if(pc>=0x1000&&pc<0x2000&&RUNN<400){ RUNN++; logs.push({t:"ramrun",f:frame,pc:pc.toString(16),prev:PREVPC.toString(16),sp:cpu.sp&0xff}); }
    PREVPC=pc;
    const tag=SITE.get(pc);
    if(tag&&cpu.physOf(pc)===0x10000+pc){
      if(inWin(frame)){ const k=pc+":"+frame; const n=(SCAP[k]=(SCAP[k]||0)+1);
        if(n<=300){ const L={t:tag,f:frame};
          const sp=cpu.sp&0xff;
          if(tag==="loop0"||tag==="exit"||tag==="hand"||tag==="wait1"){
            L.ret=(((m[0x100+((sp+1)&0xff)]<<8)|m[0x100+((sp+2)&0xff)])>>>0);
            L.ret=(L.ret+1)&0xffff; }
          if(tag==="loop0"||tag==="exit"){ let h="";
            for(let i=0;i<16;i++) h+=m[0x100+((sp+i)&0xff)].toString(16).padStart(2,"0"); L.stk=h;
            if(tag==="loop0"&&!RAMDUMPED){ RAMDUMPED=1; let d="";
              for(let a=0x1200;a<0x1400;a++) d+=m[a].toString(16).padStart(2,"0");
              logs.push({t:"ram12",f:frame,d}); } }
          if(tag==="hand") L.a=cpu.a;
          if(tag==="exitRts"){ LANDPEND=1; const sp2=cpu.sp&0xff;
            L.pulled=((m[0x100+((sp2+1)&0xff)]<<8)|m[0x100+sp2]);
            let h2=""; for(let i2=0;i2<12;i2++) h2+=m[0x100+((sp2+i2)&0xff)].toString(16).padStart(2,"0");
            L.stk=h2; L.spx=sp2; }
          if(tag==="d0exit"){ L.fev=m[0xfe]; L.a=cpu.a; L.e0=m[0xe0]; L.e1=m[0xe1]; L.fdd=m[0xfd]; L.cmd=m[0x0422]; }
          if(tag==="budget0"){ L.fdd=m[0xfd]; L.cmd=m[0x0422]; }
          if(tag==="exit"){ L.cmd=m[0x0422]; }
          if(tag==="pump"||tag==="ivec") L.cmd=m[0x0422];
          logs.push(L); }
        else if(n===301) logs.push({t:"flood_suppress",f:frame,tag,ph:"1"+pc.toString(16)}); }
      bump("s_"+tag); }
    if(oe) oe(); };
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(inWin(frame)&&addr>=0x1200&&addr<0x1400&&WRAMN<2000){ WRAMN++;
      logs.push({t:"Wram",f:frame,addr:addr.toString(16),pre:m[addr],post:value,ph:cpu.physOf(cpu.pc)}); }
    return ow(addr,value); };
}
boot();
for(let f=0;f<N;f++){ frame=f;
  if(RESETS.includes(f)){ if(inWin(f)) logs.push({t:"boot",f,b:boots+1}); boot(); }
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
  if(inWin(f)) logs.push({t:"frame",f,c3f:m[0x63f],c22:m[0x422],ff:m[0xff],e0:m[0xe0],e1:m[0xe1]}); }
logs.push({t:"band",tape:TAPE,win:[S0,S1],frames:N,resetFrames:RESETS});
logs.push({t:"tail",boots,WRAMN,RAMDUMPED});
if(WBUF){fs.writeSync(FDFLG,WBUF);WBUF="";} fs.closeSync(FDFLG); if(NBUF){fs.writeSync(FDN,NBUF);NBUF="";} fs.closeSync(FDN);
console.log("窗 "+S0+".."+(S1-1)+" 计数="+JSON.stringify(cnt)+"\n  行="+JSON.stringify(cs)+"\n  NEG="+JSON.stringify(Object.fromEntries(Object.entries(cs).filter(([k])=>k.startsWith("_neg_")))));
