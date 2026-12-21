"use strict";
/* P5b158 · $AE79 跳表派发器枚举（承 p157：片段唯一入边的上游一跳）。
 * 宿主：$ae6c LDA $AE79,Y / $ae6f STA $2B / $ae71 LDA $AE7A,Y / $ae74 STA $2C / $ae76 JMP ($002B)
 *      Y 来自 $ae6a ASL A / $ae6b TAY（偶数索引）；前奏 $ae66 LDY #$00 / $ae68 LDA ($29),Y。
 *      表基＝$AE79（表区 ph$0ae78 起随产物，但 $ae78 本身是宿主末条 JMP ($002B) 的操作数高字节，不是表项）。
 * 通道（onEnd/bus 观测，零改写）：
 *  D  派发：到达 ph$0ae76（STA $2C 末）→ 采样 Y、ram[$2B]（低）、ram[$2C]（高）、tgt、sig。
 *     tgt＝(ram[$2C]<<8)|ram[$2B]＝6502 零页间接的字节序；表项＝小端 16 位、表基 $AE79、步长＝Y。
 *  A  落点：下一条以 ph$ae76 为 prev 的到达 → ph==cpu.physOf(tgt) 计 ok，否则具名 other。
 * 静态门 S1：$ae6c-$ae7d 字节钉；表区 $ae78-$aea0 原样随产物（41 字节＝末项 $AEA0 高字节在内）。
 * 用法：node p158_dispatcher.js [--tape t --band b --frames N --json out.jsonl] */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"="))) throw new Error("arg 严格化：参数必须空格形");
  return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const ST=require("./paramlife_static.js"); const prg=ST.prg;
const hex2=b=>b.toString(16).padStart(2,"0");
const bytes=(a,n)=>[...prg.subarray(a,a+n)].map(hex2).join(" ");
const EXP_HOST="b9 79 ae 85 2b b9 7a ae 85 2c 6c 2b 00";
if(bytes(0x0ae6c,13)!==EXP_HOST) throw new Error("S1 宿主钉失配 got="+bytes(0x0ae6c,13));
/* 读窗多取一字节：表 20 项＝$AE79+2A，A=19 的高字节落在 $AEA0；只读到 $AE9F 会把末项截成半个。 */
const STATIC_OUT={schema:"dd2-dispatch-static/v2",host:{ph:"ph$0ae6c",bytes:EXP_HOST},
 tableRange:"ph$0ae78-ph$0aea0",tableBytes:bytes(0x0ae78,0x29)};
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10);
const JOUT=arg("--json","");
let FD=null,WBUF=""; const out=o=>{ const s=JSON.stringify(o)+"\n";
  if(FD!==null){ if(WBUF.length>65536){fs.writeSync(FD,WBUF);WBUF="";} WBUF+=s; } };
if(TAPE&&BAND&&N&&JOUT){
  if(!fs.existsSync(path.join(W,TAPE))) throw new Error("tape 不存在 "+TAPE);
  const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
  const tape=tapeDoc.frames;
  const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
  const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
  FD=fs.openSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT),"w");
  const disp={n:0,yHist:{},tgtHist:{},yTgt:{},sigHist:{},first:[]};
  const after={ok:0,nmi:0,other:{}};
  // NMI 入口邻域：向量 ($FFFA)=$ff60；实测抢占后第一条被采到的到达常落在入口后 1~2 条指令。
  const nmiVec=((prg[0x1fffb]<<8)|prg[0x1fffa])>>>0;
  let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastPh=null,pendTgt=null,pendNmi=false,NMI=[];
  const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
  function boot(){
    machine=new Machine(require("./rom_image.js").readRom([]));
    machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
      codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
      ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
      idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
    m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++; lastPh=null; pendTgt=null; pendNmi=false;
    NMI=[0,1,2].map(d=>cpu.physOf(nmiVec+d)).filter(a=>a>=0); // 每次 boot 重算（physOf 随 enableCompiled 装）
    const oe=cpu.onEnd;
    cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc);
      if(ph===0x0ae76){ disp.n++; const Y=cpu.y, lo=m[0x2b], hi=m[0x2c];
        const tgt=((hi<<8)|lo)>>>0;   // JMP ($002B)：$2B=低字节、$2C=高字节（6502 零页间接）
        disp.yHist[hex2(Y)]=(disp.yHist[hex2(Y)]||0)+1;
        const tk="$"+tgt.toString(16);
        disp.tgtHist[tk]=(disp.tgtHist[tk]||0)+1;
        const yk=hex2(Y); disp.yTgt[yk]=disp.yTgt[yk]||{}; disp.yTgt[yk][tk]=(disp.yTgt[yk][tk]||0)+1;
        const sig=machine.mmc3.prg.join(","); disp.sigHist[sig]=(disp.sigHist[sig]||0)+1;
        if(disp.first.length<8) disp.first.push({f:frame,y:hex2(Y),zp2b:hex2(lo),zp2c:hex2(hi),tgt:tk,sig});
        pendTgt=tgt; pendNmi=false; }
      else if(lastPh===0x0ae76 && pendTgt!==null){
        if(NMI.some(a=>ph===a)){ if(!pendNmi){ after.nmi++; pendNmi=true; } }        // NMI 抢占：派发跳转仍未落，pendTgt 不清
        else if(ph===cpu.physOf(pendTgt)) after.ok++;
        else { const k="ph$"+ph.toString(16); after.other[k]=(after.other[k]||0)+1; pendTgt=null; } }
      lastPh=ph;
      if(oe)oe(); };
  }
  boot();
  for(let f=0;f<N;f++){ frame=f;
    if(RESETS.includes(f)){ out({t:"boot",f,b:boots+1}); boot(); }
    if(f<tape.length) bus.setButtons(1,tape[f]|0);
    const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
    machine.frame(); }
  if(after.ok+after.nmi+Object.values(after.other).reduce((a,x)=>a+x,0)!==disp.n)
    throw new Error("L1 派发不守恒 band="+BAND);
  const nmiVecLog=nmiVec;
  const tail={t:"tail",band:BAND,frames:N,boots,nmiVec:"$"+nmiVecLog.toString(16),static:STATIC_OUT,disp,after};
  out(tail); if(WBUF)fs.writeSync(FD,WBUF); fs.closeSync(FD);
  console.log("PASS S1; band="+BAND+" 派发="+disp.n+" 落点ok="+after.ok+" nmi="+after.nmi+" other="+JSON.stringify(after.other)
    +" 目标="+JSON.stringify(disp.tgtHist)+" Y="+JSON.stringify(disp.yHist));
}else{ console.log("STATIC ONLY PASS"); console.log(JSON.stringify(STATIC_OUT,null,1)); }
