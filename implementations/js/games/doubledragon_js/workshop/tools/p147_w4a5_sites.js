"use strict";
/* P5b147 —— `$04A5` 九站动态归属量具（fork p146 骨架，钩位全换；静态前提＝p147_w4a5_static.json）。
 * 要回答：①九个绝对写手段（含 INC/DEC/STA）哪些在带上真执行、各写几次、pre/post 是什么；
 *   ②bus.write 口径的 $04A5 全量 census：writer 是否 ⊆ 九站名册∪别名名册（名册外＝0 是本批判据 C0）；
 *   ③RMW 笔数关系（INC/DEC 每站 2 笔总线写、STA 1 笔）＝C1；
 *   ④两正对照（ph$1edef 对局带／ph$1f434 装载带）必须非零＝C2；六个未观测站全带 0＝C3。
 * 口径：onEnd＝指令执行完后的 PC＝到达址；到达 m[0x4a5] 读数＝post，pre＝上一条 onEnd 时的快照；
 *   preVia 随行＝上一条 onEnd 的 pc/ph（暴露 NMI 介入污染——prev 不是站点前驱指令即存疑）。
 *   census 走 bus.write：每笔带 writer＝cpu.physOf(cpu.pc)＋pre/post；RMW 两笔都会出现。
 *   cpu.compiled[ph] 随行：编译器是否为该站发射（指令边界强证人）。
 * 用法：node p147_w4a5_sites.js --tape tapes/tape_play1.json --frames 60000 --json /tmp/p147_x.jsonl
 *       带内含复位须 --resetok 1；带内 pokes 若写 $04a5 默认 throw（会伪造 census），--pokeok 1 放行并标记。 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n);
  if(i<0&&argv.some(a=>a.startsWith(n+"="))) throw new Error("arg 严格化：参数必须空格形");
  return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","60000"),10);
const TAPE=arg("--tape","tapes/tape_play1.json");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,TAPE),"utf8"));
const tape=tapeDoc.frames;
const RESETS=(tapeDoc.resets||[]).filter(f=>f<N).sort((a,b)=>a-b);
if(RESETS.length&&arg("--resetok","0")!=="1")
  throw new Error("带内含复位："+RESETS.join(",")+"——须显式 --resetok 1");
const POKES_OK=arg("--pokeok","0")==="1";
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,(p.writes||[]).map(w=>Array.isArray(w)?[w[0]&0xffff,w[1]&0xff]:[w.addr&0xffff,w.value&0xff])]));
{ const bad=[]; for(const [f,ws] of pokes) for(const [a] of ws) if(a===0x04a5) bad.push(f);
  if(bad.length&&!POKES_OK) throw new Error("带内 pokes 直写 $04a5（census 口径失效）："+bad.slice(0,8).join(",")+"——须 --pokeok 1"); }
const ST=require("./paramlife_static.js"); const prg=ST.prg;
const STATIC=JSON.parse(fs.readFileSync(path.join(W,"evidence/p5b147_w4a5_static.json"),"utf8"));
/* 站名册＝静态普查 9 站；到达址＝ph 的 log；挂点字节自检 */
const SITE=new Map(); const SITE_PH=new Map();
for(const s of STATIC.sites){ const ph=s.ph, log=s.log;
  const pin=(bank)=>((bank<<14)|(log&0x3fff));
  if(pin(s.bank)!==ph) throw new Error("名册自洽失败 "+s.phHex);
  if(STATIC.sites.some(t=>t!==s&&t.log===log)) throw new Error("同 log 双身，须逐 bank 拆钩 "+s.logHex);
  /* ★钩"写完之后"的到达址＝ph+3（WP 名册全 3 字节）：onEnd 时 m[$04a5] 才是 post；
     pre＝上一条 onEnd 的快照。挂点字节自检仍打站点首字节。 */
  if(prg[ph]!==parseInt(s.op.replace("$",""),16)) throw new Error("挂点自检失败 "+s.phHex);
  const alog=(log+3)&0xffff;
  if(SITE.has(alog)) throw new Error("到达址相撞 "+s.phHex);
  SITE.set(alog,{tag:"w_"+s.mn.toLowerCase()+"@"+s.phHex,ph,ain:((ph+3)>>14)===s.bank?((s.bank<<14)|((alog)&0x3fff)):-1,op:s.mn});
  SITE_PH.set(ph,s); }
const backStore=(o)=>{ /* census 观测 PC＝写指令执行完后的 PC ⇒ 真写指令＝o−len；向前探 2/3 字节 */
  const out=[]; for(const L of [2,3]){ const c=o-L; if(c<0||c>=prg.length-3) continue;
    const op=prg[c]; const ST={0x80:1,0x81:1,0x82:1,0x84:1,0x85:1,0x86:1,0x8c:1,0x8d:1,0x8e:1,
      0x90:0,0x91:1,0x94:1,0x95:1,0x98:0,0x99:1,0x9a:0,0x9c:1,0x9d:1,0x9e:1,
      0x95:1,0xb9:1,0xbd:1,0xb5:1,0xa5:0,0xee:1,0xce:1,0xe6:1,0xc6:1};
    if(ST[op]===1){ const len=op===0x8d||op===0x8c||op===0x8e||op===0xee||op===0xce||op===0x0e||op===0x2e||op===0x4e||op===0x6e?3:(op>=0xb0?3:2);
      out.push({c:c.toString(16),op:op.toString(16),guessLen:len}); } }
  return out; };
const ALIAS_PH=new Set(STATIC.aliasCandidates.map(a=>a.ph));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const JOUT=arg("--json","/tmp/p147.jsonl");
const FDFLG=fs.openSync(JOUT,"w"); let WBUF="";
const cs={};
const logs={push:(l)=>{ cs[l.t]=(cs[l.t]||0)+1; WBUF+=JSON.stringify(l)+"\n";
  if(WBUF.length>=1048576){ fs.writeSync(FDFLG,WBUF); WBUF=""; }}};
const cnt={}; const bump=(k)=>{cnt[k]=(cnt[k]||0)+1;};
/* census 按 writer 聚合：计数＋首 5 笔样本＋delta 直方 */
const CEN=new Map(); const CAP_FIRST=5;
let machine=null,m=null,cpu=null,bus=null;
let frame=0, boots=0, LAST4A5=null, PREV=null;
function boot(){
  machine=new Machine(require("./rom_image.js").readRom([]));
  machine.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
    codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
    idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
  m=machine.bus.mem; cpu=machine.cpu; bus=machine.bus; boots++;
  const oe=cpu.onEnd;
  cpu.onEnd=()=>{ const pc=cpu.pc;
    const hit=SITE.get(pc);
    if(hit){
      if(hit.ain<0||cpu.physOf(pc)!==hit.ain){
        /* 同 log 异 bank 假到达：登记来源直方，不计到达 */
        bump("pinfail@"+hit.op+"@"+pc.toString(16));
        const oph=cpu.physOf(pc); const e=CEN.get("pinfail:"+pc.toString(16))||{n:0,first:[],deltas:{}};
        e.deltas[oph.toString(16)]=(e.deltas[oph.toString(16)]||0)+1; e.n++;
        if(e.first.length<5)e.first.push({f:frame,oph:oph.toString(16)});
        CEN.set("pinfail:"+pc.toString(16),e);
        if(oe) oe(); return; }
      bump(hit.tag);
      const n=(CEN.get("site:"+hit.ph)||{n:0});
      if(n.n<CAP_FIRST){ const L={t:hit.tag,f:frame,ph:hit.ph.toString(16),
        pre:LAST4A5,post:m[0x04a5],
        preVia:PREV?PREV.pc.toString(16)+"@ph$"+PREV.ph.toString(16):null,
        compiled:!!(cpu.compiled&&cpu.compiled[hit.ph]),
        f1:m[0xf1],ec:m[0xec],e9:m[0xe9],zp34:m[0x34],zp35:m[0x35],
        cmd:m[0x422],fc:m[0xfc],fd:m[0xfd],ff:m[0xff]};
        logs.push(L); }
      CEN.set("site:"+hit.ph,{n:(CEN.get("site:"+hit.ph)||{n:0}).n+1}); }
    LAST4A5=m[0x04a5];
    PREV={pc,ph:cpu.physOf(pc)};
    if(oe) oe(); };
  const ow=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr===0x04a5){ const wph=cpu.physOf(cpu.pc);
      let e=CEN.get(wph); if(!e){ e={n:0,first:[],deltas:{}}; CEN.set(wph,e); }
      const pre=m[0x04a5]; const d=(value-pre)&0xff;
      e.deltas[d]=(e.deltas[d]||0)+1;
      if(e.n<CAP_FIRST) e.first.push({f:frame,pre,v:value,
        compiled:!!(cpu.compiled&&cpu.compiled[wph])});
      e.n++; e.lastF=frame;
      e.back=backStore(wph); }
    return ow(addr,value); };
}
boot();
for(let f=0;f<N;f++){ frame=f;
  if(RESETS.includes(f)){ logs.push({t:"boot",f,b:boots+1}); boot(); LAST4A5=null; }
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  machine.frame(); }
/* 汇总落 jsonl 尾部（分析器按 tail 行读） */
const cenOut=[];
for(const [k,e] of CEN){ if(typeof k==="string") continue;
  cenOut.push({ph:k.toString(16),bank:k>>14,log:(k&0xffff).toString(16),n:e.n,deltas:e.deltas,first:e.first,lastF:e.lastF,
    /* P5b153 勘正：census 键 k＝onEnd PC，而 SITE_PH/ALIAS_PH 键＝指令起始 ph ⇒ 旧式对 3 字节写手恒 false
       （金样 run 件里的 inRoster/inAlias 全部保持冻结旧值，不重生；承重腿是 p147_summarize C0 的自带 +3 集合，
       旗标从来不在任何闭合判据里）。改由 back.c（真写指令起始）推导＝与指令长度无关。 */
    inRoster:!!(e.back&&e.back.some(b=>SITE_PH.has(parseInt(b.c,16)))),
    inAlias:!!(e.back&&e.back.some(b=>ALIAS_PH.has(parseInt(b.c,16)))),back:e.back}); }
logs.push({t:"tail",tape:TAPE,frames:N,boots,pokesMark:POKES_OK&&[...pokes.keys()].length>0,
  w4a5Total:[...CEN.keys()].filter(k=>typeof k==="number").reduce((s,k)=>s+CEN.get(k).n,0),
  census:cenOut,siteArrivals:Object.fromEntries([...CEN].filter(([k])=>typeof k==="string"&&!k.startsWith("pinfail:")).map(([k,e])=>[k,e.n])),
  pinfail:Object.fromEntries([...CEN].filter(([k])=>typeof k==="string"&&k.startsWith("pinfail:")).map(([k,e])=>[k,{n:e.n,bankHist:e.deltas,first:e.first}]))});
if(WBUF){fs.writeSync(FDFLG,WBUF);WBUF="";} fs.closeSync(FDFLG);
console.log("计数="+JSON.stringify(cnt));
console.log("census writer 数="+cenOut.length+" 总笔="+
  [...CEN.keys()].filter(k=>typeof k==="number").reduce((s,k)=>s+CEN.get(k).n,0)+" 行="+JSON.stringify(cs));
