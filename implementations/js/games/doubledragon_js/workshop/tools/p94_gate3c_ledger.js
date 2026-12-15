"use strict";
/* P5b94 扫描门字节 `$003C..$0042` 的全写手账（纯取证·零规则落地：
 * 不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、implementations/rust/** 零改动、
 * golden／idiom／契约／已发表 tools／evidence 一字未动、sabotage 零改动零 stage）。
 *
 * 这批答三个分开的问题（P5b91 起欠的写手取证＋P5b93 §5.1 那条读数的归属）：
 *   Q1 谁在写这七个门字节？逐笔归属到**指令起始 PC**，未反解必须 0。
 *   Q2 每一笔动了哪些位？按 bit7／bit5 的 pre→post 转移立账（bit5 的自然写手是谁）。
 *   Q3 一位写完之后就没人管了吗？按字节给首末写帧与最后写手，并在干预档里核
 *      "干预落地帧之后被干预字节还有没有人写"（这条决定 P5b93 §5.1 该怎么读）。
 *
 * 三条通道互相校验（任一抄错必失配）：
 *   通道A 总线观察者：包 bus.write，抓 addr∈[$3C,$42] 的**每一笔**总线写，
 *          记 pre（写前的 mem 值）／post（要写的值）／写时 X／post-PC；
 *          指令起始 PC 由 post-PC 回看 1..4 字节＋ea 复算反解（P5b47 口径：
 *          "写入事件 PC"与"指令起始 PC"是两回事，两栏都留）。
 *   通道B 站点执行钩：cpu.compiled[ph] 包裹（P5b12 口径），执行**前**复算 ea，
 *          预测该站命中[$3C,$42] 的次数；预测×形态因子（RMW=2／存储=1）
 *          ≡ 通道A 该站的总线事件数。
 *   通道C 判据侧独立复算：每条 w 事件带 ph/x/y/ea，判据自己按声明名册的寻址模式
 *          重算 ea 并与通道A 记的 ea 比（本工具的 ea 代码错了也会被抓住）。
 *
 * 名册（现算，不写死站号）：DR.census(a) 对 a=$3C..$42 取并集（P5b46 的写形态口径）；
 *   名册外只允许声明过的**数据相关别名族** EXTRA（boot 的 `sta $0,X` 清块：X=$3C..$42
 *   时落进本区间，静态名册原则上抓不到，P5b47 变址别名同类）。动态反解出别的站＝红。
 *
 * ★口径：① 一进程一台 Machine 一条带一种模式（P5b10）；② 站点钩只装在
 *   cpu.compiled 里真存在的站（未编译的 census 项是数据区假形，登记后不计通道B）；
 *   ③ RMW 一次执行＝两笔总线写＝因子 2（P5b45）；④ 干预走内存直写（不经过 bus.write），
 *   所以它**不进**写手账，另记 iv，判据不许把它当原程序写手；⑤ 门读序号 i 与落点
 *   读数口径同 P5b92（在 ph$0805A LDA $003C,Y 执行前翻位、写完才读回）。
 * 用法: node tools/p94_gate3c_ledger.js --selfcheck
 *       node tools/p94_gate3c_ledger.js --tape tape_fuzz_long --frames 2600 \
 *            --mode base|int [--op setb5|clrb5] [--slot N] [--at N] --out /tmp/p94/x.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js"), DR=require("./decayreach_static.js");
const LO=0x3c, HI=0x42, NBYTE=HI-LO+1;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
/* 名册外声明族：数据相关变址（静态名册抓不到），逐站字节形态自检 */
const EXTRA=[{ph:0x1d7fb,txt:"sta $0,X",host:"zp_clear_dd_dead_d7f7"}];
/* ── 参数 ─────────────────────────────────────────────────────────────────── */
const SELF=HAS("--selfcheck");
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥：自检不该跑机器");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
const TAPE=arg("--tape"), MODE=arg("--mode","base"), OP=arg("--op","-");
const SLOT=HAS("--slot")?parseInt(arg("--slot"),10):-1;
const AT=HAS("--at")?parseInt(arg("--at"),10):-1;
const FRAMES=SELF?1:parseInt(arg("--frames"),10);
const OUT=arg("--out","");
if(!["base","int","ctrl"].includes(MODE)) throw new Error("--mode 只能是 base|int|ctrl，实为 "+MODE);
if(MODE!=="base"&&!["setb5","clrb5"].includes(OP))
  throw new Error("--mode "+MODE+" 必须配 --op setb5|clrb5，实为 "+OP);
if(MODE==="base"&&OP!=="-") throw new Error("只有 --mode int／ctrl 才给 --op");
if(MODE!=="base"&&(!(SLOT>=0&&SLOT<=6)||!(AT>=1)))
  throw new Error("--mode "+MODE+" 需要 --slot 0..6 与 --at ≥1（门读序号）");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
/* ── ea 复算（寻址模式字母＝本核 SS.dec 的 md）─────────────────────────────── */
function eaOf(d,c,m){ switch(d.md){
  case "z": return d.zp;
  case "X": case "Z": return (d.zp+c.x)&0xff;
  case "Y": return (d.zp+c.y)&0xff;
  case "a": return d.abs&0xffff;
  case "A": return (d.abs+c.x)&0xffff;
  case "B": return (d.abs+c.y)&0xffff;
  case "J": { const p=(m[d.zp]|(m[(d.zp+1)&0xff]<<8))&0xffff; return (p+c.y)&0xffff; }
  case "I": { const p=(m[d.zp]|(m[(d.zp+1)&0xff]<<8))&0xffff; return (p+c.x)&0xffff; }
  default: return null; } }
const inR=(ea)=>ea!==null&&ea>=LO&&ea<=HI;
/* ── 静态名册（现算）＋自检 ───────────────────────────────────────────────── */
const roster=new Map();
for(let a=LO;a<=HI;a++) for(const s of DR.census(a)){
  if(!WR.has((s.mn||"").toLowerCase())) continue;
  if(!roster.has(s.ph)) roster.set(s.ph,{ph:s.ph,src:!s.aligned||!s.inProven});
}
const STATICERR=[];
for(const ph of roster.keys()){ const d=SS.dec(ph);
  if(!d||!d.mn||!WR.has(d.mn.toLowerCase())) STATICERR.push(hex5(ph)+" census 说是写形态但 dec 给出 "+(d?d.text:"解不动"));
  if(d.md==="I"||d.md==="J") continue;
  let cover=false;
  for(let xx=0;xx<NBYTE;xx++) for(let yy=0;yy<NBYTE;yy++)
    if(inR(eaOf(d,{x:xx,y:yy},null))) cover=true;
  if(!cover) STATICERR.push(hex5(ph)+" "+d.text+"（md="+d.md+"）的 ea 复算在寄存器 0..6 内覆盖不到本区间任何一字节（名册与复算口径分家）"); }
for(const e of EXTRA){ const d=SS.dec(e.ph); const r=SS.routineAt(e.ph);
  if(!d||d.text.replace(/\s+/g,"").toLowerCase()!==e.txt.replace(/\s+/g,"").toLowerCase())
    STATICERR.push("别名族 "+hex5(e.ph)+" 字节形态变了：声明 "+e.txt+" 实为 "+(d?d.text:"解不动"));
  if(!r||r.name!==e.host) STATICERR.push("别名族 "+hex5(e.ph)+" 宿主不符：声明 "+e.host+" 实为 "+(r&&r.name)); }
if(STATICERR.length) throw new Error("静态名册自检失败：\n  "+STATICERR.join("\n  "));
if(SELF){
  const byMd={}; for(const ph of roster.keys()){ const d=SS.dec(ph); byMd[d.md]=(byMd[d.md]||0)+1; }
  process.stdout.write("PASS 静态自检：census 并集写形态站 "+roster.size+" 站（现算，md 分布 "+
    JSON.stringify(byMd)+"）＋声明别名族 "+EXTRA.length+" 站逐字节核对＋ea 复算对七字节全覆盖\n"+
    "  range="+hex2(LO)+".."+hex2(HI)+" rosterN="+roster.size+" extra="+
    EXTRA.map((e)=>hex5(e.ph)).join(",")+"\n");
  process.exit(0);
}
/* ── 机器与带 ─────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"))).digest("hex");
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"../idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const hostOf=(ph)=>{ const r=SS.routineAt(ph); return r?r.name:"(未证spans)"; };
let frame=0;
/* ── 账本 ─────────────────────────────────────────────────────────────────── */
const SITES=new Map();
function site(ph){ let s=SITES.get(ph);
  if(!s){ const d=SS.dec(ph)||{};
    s={ph,txt:d.text||"?",mn:(d.mn||"?").toLowerCase(),md:d.md||"?",
       rmw:RMW.has((d.mn||"").toLowerCase()),host:hostOf(ph),
       inRoster:roster.has(ph),inExtra:EXTRA.some((e)=>e.ph===ph),compiled:false,
       n:0,exec:0,hit:0,bus:0,f0:-1,f1:-1,slots:{},bytes:{},b5:{},b7:{},trans:{},
       call:{},lastByByte:{},badEa:0};
    SITES.set(ph,s); }
  return s; }
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const EVENTS=[]; let busTotal=0, unresolved=0; const UNRES=[];
function resolveWriter(postPh,c){ for(let l=1;l<=4;l++){ const ip=postPh-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||!d.len||!WR.has((d.mn||"").toLowerCase())) continue;
    const ea=eaOf(d,c,m); if(inR(ea)) return {ph:ip,d,ea}; } return null; }
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr>=LO&&addr<=HI){ busTotal++;
    const postPh=cpu.physOf(cpu.pc), pc=postPh<0?cpu.pc:postPh;
    const r=resolveWriter(pc,cpu);
    const pre=m[addr]&0xff, post=value&0xff;
    if(!r){ unresolved++; if(UNRES.length<10)
        UNRES.push({f:frame,post:hex5(pc),dec:(SS.dec(pc)||{}).text,pre:hex2(pre),post:hex2(post)});
      return ow(addr,value); }
    const s=site(r.ph); s.n++; s.bus++;
    if(s.f0<0) s.f0=frame; s.f1=frame;
    bump(s.slots,r.ea-LO); bump(s.bytes,hex2(r.ea)); s.lastByByte[hex2(r.ea)]={f:frame,pre:hex2(pre),post:hex2(post)};
    bump(s.b5,""+((pre>>5)&1)+((post>>5)&1)); bump(s.b7,""+((pre>>7)&1)+((post>>7)&1));
    bump(s.trans,hex2(pre)+"->"+hex2(post));
    const ra=(m[0x100+((cpu.sp+1)&0xff)]|(m[0x101+((cpu.sp+1)&0xff)]<<8))&0xffff;
    const raPh=cpu.physOf(ra), lgs=SS.p2log(raPh<0?ra:raPh);
    bump(s.call,hostOf(raPh<0?ra:raPh)+"@"+SS.hex4(lgs>=0?lgs:ra));
    EVENTS.push({t:"w",f:frame,ph:r.ph,wpc:hex5(pc),ea:r.ea,slot:r.ea-LO,x:cpu.x,y:cpu.y,
      pre,post,mn:s.mn,md:r.d.md,ob:(r.d.md==="a"||r.d.md==="A"||r.d.md==="B")?r.d.abs:r.d.zp,
      rmw:s.rmw?1:0,host:s.host,inRoster:s.inRoster?1:0,inExtra:s.inExtra?1:0});
  }
  return ow(addr,value); };
/* ── 通道B：站点执行钩 ────────────────────────────────────────────────────── */
const hooksAt={},installed=new Set();
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ if(installed.has(ph)) return; installed.add(ph);
  const base=cpu.compiled[ph]; if(typeof base!=="function") return;
  const fns=hooksAt[ph]||[]; let cur=base;
  for(const f of fns){ const orig=cur; cur=(c)=>f(c,orig); }
  cpu.compiled[ph]=cur; };
const HOOKED=[...new Set([...roster.keys(),...EXTRA.map((e)=>e.ph)])];
let notCompiled=0;
for(const ph of HOOKED){ if(typeof cpu.compiled[ph]!=="function"){ notCompiled++; continue; }
  const s=site(ph); s.compiled=true;
  hookAt(ph,(c,orig)=>{ s.exec++; const ea=eaOf(SS.dec(ph),c,m);
    if(inR(ea)){ s.hit++; s.compiled=true; }
    return orig(c); }); }
for(const ph of HOOKED) install(ph);
/* ── 干预（口径同 P5b92/P5b93）＋门读序号 ─────────────────────────────────── */
const GATE=0x0805a; const readN={}; let iv=null;
if(MODE!=="base"){
  const base=cpu.compiled[GATE];
  if(typeof base!=="function") throw new Error("门读站 "+hex5(GATE)+" 没编译，干预没处挂");
  cpu.compiled[GATE]=(c)=>{ const y=c.y&0xff;
    if(!iv){ readN[y]=(readN[y]||0)+1;
      if(y===SLOT&&readN[y]===AT){ const a=LO+y, b=m[a]&0xff;
        const want=OP==="setb5"?(b|0x20)&0xff:(b&~0x20)&0xff;
        m[a]=MODE==="ctrl"?b:want;
        iv={f:frame,slot:y,i:AT,addr:a,before:b,after:m[a]&0xff,op:OP,
            flipped:MODE==="ctrl"?0:1,degen:MODE==="ctrl"||want===b?1:0}; } }
    return base(c); };
  install(GATE);
}
/* ── 主循环 ───────────────────────────────────────────────────────────────── */
for(let f=0;f<FRAMES;f++){ frame=f;
  if(f<tape.length) bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const kv of pk) m[kv[0]]=kv[1];
  ours.frame(); }
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const rows=[...SITES.values()].filter((s)=>s.n>0||s.exec>0).sort((a,b)=>b.n-a.n||a.ph-b.ph);
const firstByByte={},chainBad=[];
{ const last={};
  for(const e of EVENTS){ const k=hex2(e.ea);
    if(!(k in firstByByte)) firstByByte[k]={f:e.f,ph:hex5(e.ph),pre:hex2(e.pre)};
    if(k in last&&last[k]!==e.pre) chainBad.push({f:e.f,ea:k,want:hex2(last[k]),got:hex2(e.pre)});
    last[k]=e.post; } }
const postWin={};
if(iv) for(const e of EVENTS) if(e.f>iv.f&&e.ea===iv.addr)
  postWin[hex5(e.ph)]=(postWin[hex5(e.ph)]||0)+1;
const sum={t:"sum",mode:MODE,op:OP,busTotal,events:EVENTS.length,resolved:EVENTS.length,
  budget:FRAMES,framesRun:frame+1,
  unresolved,rosterN:roster.size,hooked:HOOKED.length,notCompiled,
  sitesActive:rows.filter((s)=>s.n>0).length,
  chainBad:chainBad.length,chainBadEx:chainBad.slice(0,3),
  firstByByte,lastByByte:rows.length?rows.reduce((o,s)=>{ for(const k in s.lastByByte)
    if(!o[k]||o[k].f<=s.lastByByte[k].f) o[k]=Object.assign({ph:hex5(s.ph)},s.lastByByte[k]); return o; },{}):{},
  bit5:{set:rows.filter((s)=>s.b5["01"]).map((s)=>hex5(s.ph)+" "+s.txt+" host="+s.host),
        clear:rows.filter((s)=>s.b5["10"]).map((s)=>hex5(s.ph)+" "+s.txt+" host="+s.host)},
  bit7:{set:rows.filter((s)=>s.b7["01"]).map((s)=>hex5(s.ph)+" "+s.txt),
        clear:rows.filter((s)=>s.b7["10"]).map((s)=>hex5(s.ph)+" "+s.txt)},
  rosterOut:rows.filter((s)=>s.n>0&&!s.inRoster&&!s.inExtra).map((s)=>hex5(s.ph)+" "+s.txt),
  unhosted:rows.filter((s)=>s.n>0&&s.host==="(未证spans)").map((s)=>hex5(s.ph)+" "+s.txt),
  iv,postWindowWritesToIVByte:postWin,
  perSite:rows.map((s)=>({ph:hex5(s.ph),txt:s.txt,mn:s.mn,md:s.md,rmw:s.rmw?1:0,host:s.host,
    inRoster:s.inRoster?1:0,inExtra:s.inExtra?1:0,compiled:s.compiled?1:0,
    n:s.n,bus:s.bus,exec:s.exec,hit:s.hit,factor:s.rmw?2:1,
    pred:s.hit*(s.rmw?2:1),f0:s.f0,f1:s.f1,slots:s.slots,bytes:s.bytes,
    b5:s.b5,b7:s.b7,transN:Object.keys(s.trans).length,trans:s.trans,callers:s.call}))};
const out=(o)=>fs.appendFileSync(OUT,JSON.stringify(o)+"\n");
fs.writeFileSync(OUT,"");
out({t:"meta",schema:"dd2-gate3c-ledger/v1",tool:"tools/p94_gate3c_ledger.js",
  tape:TAPE,budget:FRAMES,srcSha256:srcSha,mode:MODE,op:OP,slot:SLOT,at:AT,
  rangeLo:LO,rangeHi:HI,rosterN:roster.size,hooked:HOOKED.length,notCompiled,
  extra:EXTRA.map((e)=>hex5(e.ph)),
  fields:"w{f,ph,wpc,ea,slot,x,y,pre,post,mn,md,ob,rmw,host,inRoster,inExtra}"});
for(const e of EVENTS) out(e);
out(sum);
process.stdout.write("[P5b94] "+TAPE+" f"+FRAMES+" mode="+MODE+(OP==="-"?"":"/"+OP)+
  " 总线写="+busTotal+" 反解站="+sum.sitesActive+" 未反解="+unresolved+
  " 链失配="+chainBad.length+" 名册外新站="+sum.rosterOut.length+
  (iv?" 干预f"+iv.f+" 其后该字节写="+Object.values(postWin).reduce((a,b)=>a+b,0):"")+"\n");
