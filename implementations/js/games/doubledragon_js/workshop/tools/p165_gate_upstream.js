"use strict";
/* P5b165 · 主窗写事件的来路：谁调用了含角色站的例程。
 * 读侧与写侧已闭合（p163/p164）。本批只答"写发生在谁的调用里"：
 * 每次主窗（$0734..$0737）bus.write 当场取栈上三帧（off=1/3/5，p162 实测栈口径），
 * 把 stored-2 处按 ROM 字节解码验 JSR（mn==jsr ∧ target 落 $8000..$BFFF ⇒ landing＝同窗物理址），
 * 并记 prev（写前一瞬总线值）与写入值——prev→val 逐站过角色律（U2）。
 * 站点＝写后 PC；landing 只按"调用方所在 16KB 窗"回推（p162 坐标系教训：跨窗数值相等≠同一目标）。
 * 用法：node p165_gate_upstream.js --tape t --band b --frames N --json out.jsonl */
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
const MAIN=[0x0734,0x0738];
/* 角色站（写后 PC）与其块物理区（本批静态解码定界） */
const ROLES={ "ph$14164":{block:[0x14116,0x14166],law:"set"},
  "ph$146d8":{block:[0x146d0,0x146d8],law:"lower"},
  "ph$1471d":{block:[0x14712,0x1471e],law:"raise"},
  "ph$1450d":{block:[0x14503,0x14529],law:"clear"},
  "ph$14183":{block:[0x14179,0x14186],law:"initfill"},
  "ph$1fd7d":{block:[0x1fd6e,0x1fd85],law:"bootfill"} };
out({t:"meta",band:BAND,producer:"tools/p165_gate_upstream.js",producerSha:sha(__filename),
  staticSha:sha(path.join(W,"tools","paramlife_static.js")),tape:TAPE,tapeSha:sha(path.join(W,TAPE)),
  frames:N,resets:RESETS,pokeFrames:pokes.size,
  main:"$0734..$0737",roles:Object.fromEntries(Object.entries(ROLES).map(([k,v])=>[k,{block:["ph$"+v.block[0].toString(16),"ph$"+v.block[1].toString(16)],law:v.law}]))});
function decAt(ph){ if(ph===null||ph<0||ph>=prg.length) return null;
  try{ const i=dec(ph); if(!i) return null;
    return {mn:i.mn,bytes:[...prg.subarray(ph,ph+(i.len||1))].map(hex2).join(" "),len:i.len||1,
      target:(i.mn==="jsr"||i.mn==="jmp")?((prg[ph+1]|(prg[ph+2]<<8))>>>0):null}; }catch(e){ return null; } }
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
let machine=null,m=null,cpu=null,bus=null,frame=0,boots=0;
let evs=0; const EV={},LAW_BAD=[];
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=MAIN[0]&&addr<MAIN[1]){
      const prev=m[addr], val=value&0xff;
      const ph=cpu.physOf(cpu.pc);
      const st=ph>=0?("ph$"+ph.toString(16)):("ram$"+hex4(cpu.pc&0xffff));
      const X=cpu.x; evs++;
      /* 栈三帧（p162 口径：JSR 压 caller+2 ⇒ JSR 址＝stored-2） */
      const fr=[];
      for(const off of [1,3,5]){
        const lo=m[0x100+((cpu.sp+off)&0xff)], hi=m[0x100+((cpu.sp+off+1)&0xff)];
        const stored=(lo|(hi<<8))>>>0;
        const jph=cpu.physOf((stored-2)&0xffff); const jd=decAt(jph);
        let land=null;
        if(jd&&jd.mn==="jsr"&&jd.target!==null&&jph>=0&&jd.target>=0x8000&&jd.target<0xc000)
          // PRG 槽＝16KB 槽位布局（bank n 基址＝n×$4000；bank5→ph$14000＝p162 LOGBASE 同一坐标）
          land=((jph>>>14)<<14)+(jd.target-0x8000);
        else if(jd&&jd.mn==="jsr"&&jd.target!==null&&jd.target>=0xc000)
          { try{ const q=cpu.physOf(jd.target); if(q>=0) land=q; }catch(e){} }  // $C000.. 固定 bank：走机器自己的映射
        fr.push({off,stored:hex4(stored),jsr:jph>=0?("ph$"+jph.toString(16)):"ram$"+hex4((stored-2)&0xffff),
          mn:jd?jd.mn:"?",bytes:jd?jd.bytes:"",target:jd&&jd.target!==null?hex4(jd.target):null,
          land:land!==null?("ph$"+land.toString(16)):null});
      }
      /* 归属：depth＝首个 mn==jsr 且 landing 落该站块内的帧 */
      const R=ROLES[st]; let depth=null;
      if(R) for(const f of fr){ if(f.mn==="jsr"&&f.land){
        /* 解析自证：前缀必须是 "ph$" 且余下全为十六进制，否则整条红——
         * 本行曾两次把前缀切错（slice(3) 留 $、slice(4) 吞掉首位数字），恒 NaN 时归属会静默全空。 */
        if(!/^ph\$[0-9a-f]+$/.test(f.land)) throw new Error("归属解析自证失败 land="+f.land);
        const lp=parseInt(f.land.slice(3),16);
        if(lp>=R.block[0]&&lp<R.block[1]){ depth=f.off; break; } } }
      /* U2 角色律 */
      let lawOk=null, law=R?R.law:"?";
      if(R){ lawOk =
        (law==="set"&&val===0x01) ||
        (law==="raise"&&(prev&0x80)===0&&val===(prev|0x80)) ||
        (law==="lower"&&val===(prev&0x7f)) ||
        ((law==="clear"||law==="initfill"||law==="bootfill")&&val===0);
        if(!lawOk&&LAW_BAD.length<40) LAW_BAD.push({f:frame,b:boots,st,cell:hex4(addr),prev:hex2(prev),val:hex2(val)}); }
      const f1=fr[0], f2=fr[1], f3=fr[2];
      const k=st+"|pv="+hex2(prev)+"→"+hex2(val)+"|X="+hex2(X)+"|d="+(depth===null?"-":depth)
        +"|f1="+f1.mn+","+f1.jsr+","+f1.bytes+"→"+(f1.target||"-")
        +"|f2="+f2.jsr+"|f3="+f3.jsr;
      const e=EV[k]||(EV[k]={n:0,ctx:[]}); e.n++;
      if(e.ctx.length<3) e.ctx.push({f:frame,b:boots,land1:f1.land,land2:f2.land,land3:f3.land});
    }
    return ow(addr,value); };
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
out({t:"tail",band:BAND,frames:N,boots,evs,
  events:Object.entries(EV).map(([k,v])=>({k,n:v.n,ctx:v.ctx})).sort((a,b)=>a.k<b.k?-1:1),
  lawBad:LAW_BAD,lawBadN:LAW_BAD.length});
flush();
const sz=fs.statSync(path.isAbsolute(JOUT)?JOUT:path.join(W,JOUT)).size;
if(sz<200) throw new Error("产物只有 "+sz+" 字节，不算跑完");
console.log("PASS band="+BAND+" evs="+evs+" keys="+Object.keys(EV).length+" lawBad="+LAW_BAD.length+" bytes="+sz);
