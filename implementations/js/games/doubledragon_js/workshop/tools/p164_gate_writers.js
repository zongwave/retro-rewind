"use strict";
/* P5b164 · 闸门字节 $0734,x 的写手：谁写 $01/$81（关门）、谁写 0（开门）。
 * p163 已闭合读侧：X<4 支在 $883b 读 $0734,x，零⇒输出、非零⇒早返；三带实测值域 {00,01,81}。
 * 本批只看写侧：bus.write 钩 $0730..$073F（主窗 $0734..$073B＝X 0..7 的闸门格；$0730..$0733/$073C..$073F 只作邻居上下文），
 * 逐笔记录：写指令落格、写入值、写后 PC（站点）、当场 X/Y/A、帧号；并给每笔 p163 同款"进入现场"记一次镜像核对：
 *   进入时读到的 gate 必须等于该格最后一次写入值（boot 前读初值则对照 boot 填充）。
 * 用法：node p164_gate_writers.js --tape t --band b --frames N --json out.jsonl */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const sha256=b=>require("crypto").createHash("sha256").update(b).digest("hex");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const hex2=b=>b.toString(16).padStart(2,"0"), hex4=b=>b.toString(16).padStart(4,"0");
const TAPE=arg("--tape",""), BAND=arg("--band",""), N=parseInt(arg("--frames","0"),10);
const JOUT=arg("--json","");
if(!(TAPE&&BAND&&N&&JOUT)) throw new Error("需要 --tape/--band/--frames/--json");
if(!fs.existsSync(path.join(W,TAPE))) throw new Error("tape 不存在 "+TAPE);
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
const sha=p=>sha256(fs.readFileSync(p));
const FD=fs.openSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT),"w");
let WBUF=""; const out=o=>{ const s=JSON.stringify(o)+"\n"; if(WBUF.length>65536){fs.writeSync(FD,WBUF);WBUF="";} WBUF+=s; };
const flush=()=>{ if(WBUF.length){fs.writeSync(FD,WBUF);WBUF="";} };
const LB=0x8000, PB=0x14000;
const LOG=ph=>LB+(ph-PB);
const I={lda:0x1483b,bne:0x1483e,cpx:0x14837};
const inA=(a,r)=>a!==null&&a>=r[0]&&a<r[1];
const GW=[0x0730,0x0740];           // census 窗（含邻居）
const MAIN=[0x0734,0x0738];         // 主窗＝块体 $883b 唯一可能读到的格（读只发生在 X<4 支⇒$0734..$0737）
out({t:"meta",band:BAND,producer:"tools/p164_gate_writers.js",producerSha:sha(__filename),
  staticSha:sha(path.join(W,"tools","paramlife_static.js")),tape:TAPE,tapeSha:sha(path.join(W,TAPE)),
  frames:N,resets:RESETS,pokeFrames:pokes.size,
  window:"census $0730..$073F main $0734..$0737（读侧只可能是这4格；$0738.. 是邻居变量，nMain 与 cells 分账）",
  reader:{lda:"ph$1483b($883b)",bne:"ph$1483e($883e)"}});
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0,lastPh=null;
let writesMain=0,writesNb=0,mirrorOk=0,mirrorBad=0,mirrorNoWrite=0,gateReads=0;
const lastVal={};                     // cell -> {v,f,station}
const PRODUCER={},VALS={},CELLV={},READV={};
const CTX={};
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  lastPh=null;
  for(const k of Object.keys(lastVal)) delete lastVal[k];
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=GW[0]&&addr<GW[1]){
      const ph=cpu.physOf(cpu.pc);
      const st=ph>=0?("ph$"+ph.toString(16)):("ram$"+hex4(cpu.pc&0xffff));
      const ck=hex4(addr), vk=ck+"="+hex2(value&0xff);
      const inMain=addr>=MAIN[0]&&addr<MAIN[1];
      if(inMain) writesMain++; else writesNb++;
      let e=PRODUCER[st]; if(!e){ e=PRODUCER[st]={n:0,nMain:0,cells:{},vals:{},xs:{},ctx:[]}; CTX[st]=[]; }
      if(inMain){ e.nMain++; e.xs[hex2(cpu.x)]=(e.xs[hex2(cpu.x)]||0)+1; }
      e.n++; e.cells[ck]=(e.cells[ck]||0)+1; e.vals[vk]=(e.vals[vk]||0)+1; VALS[vk]=(VALS[vk]||0)+1;
      CELLV[ck]=CELLV[ck]||{}; CELLV[ck][hex2(value&0xff)]=(CELLV[ck][hex2(value&0xff)]||0)+1;
      if(e.ctx.length<5) e.ctx.push({f:frame,boots,a:hex2(cpu.a),x:hex2(cpu.x),y:hex2(cpu.y),pc:hex4(cpu.pc&0xffff)});
      lastVal[ck]={v:value&0xff,f:frame,station:st};
    }
    return ow(addr,value); };
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const ph=cpu.physOf(cpu.pc), donePh=lastPh;
    if(donePh===I.lda){ gateReads++; const x=cpu.x, g=m[0x0734+x];
      READV["x="+hex2(x)+",v="+hex2(g)]=(READV["x="+hex2(x)+",v="+hex2(g)]||0)+1;
      const ck=hex4(0x0734+x), lv=lastVal[ck];
      if(!lv){ if(g===0) mirrorNoWrite++; else mirrorBad++; }   // 无写记录⇒只接受总线初值 0
      else if(lv.v===g) mirrorOk++; else mirrorBad++; }
    lastPh=ph; if(oe)oe(); };
}
boot();
let ri=0;
for(frame=0;frame<N;frame++){
  if(RESETS[ri]===frame){ ri++; out({t:"boot",f:frame,b:boots+1}); boot(); }
  if(frame<tape.length) bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame();
}
flush();
out({t:"tail",band:BAND,frames:N,boots,writesMain,writesNb,gateReads,
  mirrorOk,mirrorBad,mirrorNoWrite,
  producer:Object.entries(PRODUCER).map(([k,e])=>({station:k,n:e.n,nMain:e.nMain,cells:e.cells,vals:e.vals,xs:e.xs,ctx:e.ctx})),
  cellv:Object.entries(CELLV).map(([k,v])=>[k,Object.fromEntries(Object.entries(v).sort())]).sort(),
  vals:Object.entries(VALS).sort(),
  readv:Object.entries(READV).sort()});
flush();
const sz=fs.statSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT)).size;
if(sz<200) throw new Error("产物只有 "+sz+" 字节，不算跑完");
console.log("PASS band="+BAND+" main="+writesMain+" nb="+writesNb+" reads="+gateReads+
  " mirror="+mirrorOk+"/"+mirrorBad+"/"+mirrorNoWrite+" stations="+Object.keys(PRODUCER).length+" bytes="+sz);
