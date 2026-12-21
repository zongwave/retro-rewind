"use strict";
/* P5b157 · $b072-$b085 旁路闸门与 $12 参数取证（承 p156：ph$b085 双入边之 BCS 旁路）。
 * 通道（全部 onEnd/bus 侧观测，零改写）：
 *  G  闸门：到达 ph$0b076＝CMP #$02 末（A 已自 LDA $12）→ 记 A、ram[$12]；
 *     下一条到达 prev==ph$0b076：$b085＝taken（旁路）／$b078＝notTaken（走进 JSR 通道）／其它具名。
 *  E  入边：到达 ph$0b072 的 prevHist（该片段的进入边枚举）。
 *  W12 bus.write addr==0x0012 写手 ph＋值直方；pokes 直写 m[] 的 $12 单列 pokeHits（不经 bus.write）。
 * 静态门 S1-S5：闸门片段/JSR 站/返回址/族尾 RTS 字节逐钉。
 * 带门 T1（工具内 throw）：taken 的 A 全 ≥2、notTaken 全 <2（CMP/BCS 机器语义动态复核）。
 * 用法：node p157_gate12.js [--tape t --band b --frames N --json out.jsonl] */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"="))) throw new Error("arg 严格化：参数必须空格形");
  return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const ST=require("./paramlife_static.js"); const prg=ST.prg;
const hex2=b=>b.toString(16).padStart(2,"0"),hex4=b=>"$"+b.toString(16).padStart(4,"0");
const bytes=(a,n)=>[...prg.subarray(a,a+n)].map(hex2).join(" ");
/* 静态钉：闸门片段逐字节（改动 ROM 面即红） */
const SITES={"$b072 LDA $12":[0x0b072,"a5 12"],"$b074 CMP #$02":[0x0b074,"c9 02"],
 "$b076 BCS $b085":[0x0b076,"b0 0d"],"$b078 通道体":[0x0b078,"0a 18 65 12 0a aa a0 01"],
 "$b080 LDA ($29),Y":[0x0b080,"b1 29"],"$b082 JSR $BDFB":[0x0b082,"20 fb bd"],
 "$b085 汇合点":[0x0b085,"a9 02 4c 39 b1"],"$be5d RTS":[0x0be5d,"60"]};
for(const [k,[a,exp]] of Object.entries(SITES)){ const got=bytes(a,exp.split(" ").length);
  if(got!==exp) throw new Error("S 静态钉失配 "+k+" got="+got+" exp="+exp); }
const STATIC_OUT={schema:"dd2-gate12-static/v1",sites:Object.fromEntries(Object.entries(SITES).map(([k,[a,exp]])=>[k,{ph:"ph$0"+a.toString(16),bytes:exp}]))};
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
  const gate={n:0,aHist:{},r12Hist:{},mismatch:0,mismatchFirst:[]};
  const taken={n:0,aHist:{}}, notTaken={n:0,aHist:{}}, otherOutcome={};
  const entry={n:0,prevHist:{}}; const w12={n:0,perPh:{},vals:{},pokeHits:0,pokeFirst:[]};
  let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastPh=null;
  function boot(){
    machine=new Machine(require("./rom_image.js").readRom([]));
    machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
      codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
      ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
      idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
    m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++; lastPh=null;
    const oe=cpu.onEnd;
    cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc);
      if(ph===0x0b076){ gate.n++; const A=cpu.a;
        gate.aHist[hex2(A)]=(gate.aHist[hex2(A)]||0)+1;
        const r=m[0x12]; gate.r12Hist[hex2(r)]=(gate.r12Hist[hex2(r)]||0)+1;
        if(A!==r){ gate.mismatch++; if(gate.mismatchFirst.length<8) gate.mismatchFirst.push({f:frame,a:hex2(A),r12:hex2(r)}); } }
      else if(lastPh===0x0b076){
        if(ph===0x0b085){ taken.n++; taken.aHist[hex2(cpu.a)]=(taken.aHist[hex2(cpu.a)]||0)+1; }
        else if(ph===0x0b078){ notTaken.n++; notTaken.aHist[hex2(cpu.a)]=(notTaken.aHist[hex2(cpu.a)]||0)+1; }
        else { const k="ph$"+ph.toString(16); otherOutcome[k]=(otherOutcome[k]||0)+1; } }
      if(ph===0x0b072){ entry.n++; const pk=lastPh===null?"none":"ph$"+lastPh.toString(16);
        entry.prevHist[pk]=(entry.prevHist[pk]||0)+1; }
      lastPh=ph;
      if(oe)oe(); };
    const ow=bus.write.bind(bus);
    bus.write=function(addr,value){ if(addr===0x0012){ w12.n++; const k="ph$"+cpu.physOf(cpu.pc).toString(16);
        const e=w12.perPh[k]=(w12.perPh[k]||{n:0,vals:{}}); e.n++; e.vals[hex2(value)]=(e.vals[hex2(value)]||0)+1;
        w12.vals[hex2(value)]=(w12.vals[hex2(value)]||0)+1;
        if(w12.first===undefined)w12.first=[]; if(w12.first.length<8)w12.first.push({f:frame,wph:k,v:hex2(value)}); }
      return ow(addr,value); };
  }
  const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
  boot();
  for(let f=0;f<N;f++){ frame=f;
    if(RESETS.includes(f)){ out({t:"boot",f,b:boots+1}); boot(); }
    if(f<tape.length) bus.setButtons(1,tape[f]|0);
    const pk=pokes.get(f); if(pk) for(const [a,v] of pk){ m[a]=v;
      if(a===0x12){ w12.pokeHits++; if(w12.pokeFirst.length<8)w12.pokeFirst.push({f,v:hex2(v)}); } }
    machine.frame(); }
  /* T1：机器语义动态复核——taken 全 A≥2、notTaken 全 A<2（A 取闸门时刻，两条到达相邻即 CMP 后未再改 A） */
  for(const k of Object.keys(taken.aHist)){ if(parseInt(k,16)<2) throw new Error("T1 taken A<2 band="+BAND+" a="+k); }
  for(const k of Object.keys(notTaken.aHist)){ if(parseInt(k,16)>=2) throw new Error("T1 notTaken A≥2 band="+BAND+" a="+k); }
  const tail={t:"tail",band:BAND,frames:N,boots,static:STATIC_OUT,gate,taken,notTaken,otherOutcome,entry,w12};
  out(tail); if(WBUF)fs.writeSync(FD,WBUF); fs.closeSync(FD);
  console.log("PASS static S1-S5; band="+BAND+" 闸门="+gate.n+" taken="+taken.n+" notTaken="+notTaken.n
    +" other="+JSON.stringify(otherOutcome)+" A≠ram12="+gate.mismatch
    +" 入边$072="+JSON.stringify(entry.prevHist)+" W12="+w12.n+"(poke"+w12.pokeHits+") 站="+JSON.stringify(Object.keys(w12.perPh)));
}else{ console.log("STATIC ONLY PASS"); console.log(JSON.stringify(STATIC_OUT,null,1)); }
