"use strict";
/* P5b108 cmp 站第 0 层上游现产流（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 区零改动零 stage）
 *
 * 一条问题（＝p107 台账⑦第一条）：p107 量到每条比较笔「走哪条腿」，但没证**谁此刻把槽带到这条比较前**。
 *   本件只取第 0 层：装载钩时刻的 SP＋栈顶 3 个 16 位字原样入流，分类与归属全部留给通道与独立复算，
 *   流本身不判读。
 * 口径边界（p5b10 在册陷阱，本批照抄）：
 *   ① 只读第 0 层承重；r2/r3 原样入流**不判**——p5b10 曾因深栈拼出假返回址（ph$1c204 真实指令是 INY
 *      而非 JSR）差点误判存在第二条进入通道。
 *   ② $E000-$FFFF 区运行时字节读不出真码（本区实测 bus.read($FC43/$FC4B) 恒 0x1），
 *      故字节级 JSR 现解只对 $8000-$BFFF 承重；跳板区归属走静态例程表 selector_static.routineAt。
 *   ③ 钩只在编译块入口生效（P5b12 派发口径）；pokes 不经通道（同 p101/p104/p107）。
 *   ④ 六个跳板入口挂动态钩（站址取 p5b10 表），与 r1 的静态归属互校——两口径谁也不做谁的基准。
 * 用法: node tools/p108_cmp_upstream_stream.js --selfcheck
 *       node tools/p108_cmp_upstream_stream.js --tape tape_play1 --frames 6000 --out /tmp/p108/A.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const ROMMD5="b83eaf48d6047101ad604c830ba44e3a";
const SS=require("./selector_static.js");
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
if(T.length!==256) throw new Error("SPEC 条目 "+T.length+"≠256");
const MN=T.map(e=>e.slice(0,e.indexOf(","))),MD=T.map(e=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const ROMBUF=require("./rom_image.js").readRom([]);
const md5rom=crypto.createHash("md5").update(ROMBUF).digest("hex");
if(md5rom!==ROMMD5) throw new Error("ROM md5="+md5rom+" ≠ 钉 "+ROMMD5);
const P=Buffer.from(ROMBUF).subarray(16);
function dec(ph){ const op=P[ph]; if(op===undefined) return null; const md=MD[op]; if(LEN[md]===undefined) return null;
  const o=P[ph+1]||0, ab=((P[ph+2]||0)<<8)|o;
  const d={ph,op,mn:MN[op],md,len:LEN[md]}; if(md==="z"||md==="X"||md==="Y"||md==="I")d.zp=o;
  if(md==="a"||md==="A"||md==="B"||md==="J")d.abs=ab; if(md==="i")d.imm=o;
  if(md==="r")d.target=ph+2+((o^0x80)-0x80); return d; }
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const SELF=HAS("--selfcheck");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
if(!SELF&&!HAS("--out")) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
const TAPE=arg("--tape",""),FRAMES=SELF?1:parseInt(arg("--frames"),10),OUT=arg("--out","");
if(!SELF&&(!Number.isFinite(FRAMES)||FRAMES<1)) throw new Error("--frames 必须是正整数");
/* p5b10 已发表的六个跳板入口（逻辑址⇄物理址现算，站名取静态表） */
const SHIMS=[0xfc34,0xfc43,0xfc52,0xfc74,0xfc83,0xfc92].map((lg)=>({lg,txt:hex4(lg)}));
const p105Path=(tb)=>path.join(W,"evidence/p105_bf_downstream_"+tb+".jsonl");
function loadStations(tb){
  const f=p105Path(tb);
  if(!fs.existsSync(f)) throw new Error("p105 入库件读不到："+f);
  const rows=fs.readFileSync(f,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
  if(rows[0].t!=="meta"||rows[0].schema!=="dd2-bfdown/v1") throw new Error("p105 件 schema 不符："+rows[0].schema);
  if(rows[0].romMd5!==ROMMD5) throw new Error("p105 件 romMd5 "+rows[0].romMd5+" ≠ 钉 "+ROMMD5);
  const out=[];
  for(const r of rows){ if(r.t!=="st"||r.cls!=="cmp") continue;
    const ip=parseInt(r.ip.slice(3),16), d0=dec(ip);
    if(!d0||d0.mn!==r.mn||d0.md!==r.md) throw new Error(r.ip+" 解码 "+(d0?d0.mn+"/"+d0.md:"解不动")+" ≠ p105 "+r.mn+"/"+r.md);
    const cmpPh=ip+d0.len, dc=dec(cmpPh);
    if(!dc||dc.mn!==r.cons.split(" ")[0]||dc.md!=="i") throw new Error(r.ip+" 消费位现解不符 p105 "+r.cons);
    const brPh=cmpPh+dc.len, db=dec(brPh);
    if(!db||db.md!=="r") throw new Error(r.ip+" 分支位现解非相对分支");
    out.push({ip,ipTxt:hex5(ip),mn:r.mn,md:r.md,cmpPh,brPh,nP105:r.n,
      routC:(SS.routineAt&&SS.routineAt(cmpPh)||{}).name||null}); }
  out.sort((a,b)=>a.cmpPh-b.cmpPh);
  const seen={}; for(const s of out){ if(seen[s.cmpPh]) throw new Error("cmp 站址重复 "+hex5(s.cmpPh)); seen[s.cmpPh]=1; }
  return out;
}
if(SELF){ let n=0;
  for(const tb of ["tape_fuzz_long","tape_advL4","tape_play1"]){ const st=loadStations(tb);
    if(!st.length) throw new Error(tb+" p105 件里 cmp 站为 0");
    for(const s of st){ if(!s.routC) throw new Error(hex5(s.cmpPh)+" 静态例程归属缺失"); }
    n+=st.length; console.log("PASS "+tb+" cmp 站 "+st.length+" 个逐点复核＋静态例程归属齐"); }
  console.log("PASS 静态自检：三带共 "+n+" 站次；ROM md5 钉 "+ROMMD5+"；跳板六个 "+SHIMS.map(s=>s.txt).join(","));
  process.exit(0); }
/* 例程段表转储（＝python 独立复算用的共享输入；同时钉 idiom 源文件 sha 作出处） */
const IDDIR=path.join(W,"..","idiom");
const IDFILES=fs.readdirSync(IDDIR).filter((f)=>/\.js$/.test(f)).sort();
const ih=crypto.createHash("sha256");
for(const f of IDFILES){ ih.update(f+"\0"); ih.update(fs.readFileSync(path.join(IDDIR,f))); }
const idiomSrcSha=ih.digest("hex");
const ROUT=SS.routines.map((r)=>[r.name,r.entryPhys,r.spans.map((sp)=>[sp[0],sp[1]])])
  .sort((a,b)=>a[0]<b[0]?-1:1);
const ST=loadStations(TAPE);
const tp=path.join(W,"tapes/"+TAPE+".json");
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex");
const doc=JSON.parse(fs.readFileSync(tp,"utf8"));
const full=(doc.frames||[]).length, budget=Math.min(full,FRAMES);
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"../idiom/index.js")),erase:true});
const m=ours.bus.mem,cpu=ours.cpu,bus=ours.bus;
let frame=0,seq=0,shimSeq=0,shimLast=null,pokeN=0;
const STC=new Map(ST.map(s=>[s.ipTxt,{cN:0}]));
const shimCount=new Map(SHIMS.map(s=>[s.txt,0]));
const hooksAt={},installed=[],missing=[];
const hookAt=(ph,fn)=>{(hooksAt[ph]=hooksAt[ph]||[]).push(fn);};
const install=(ph)=>{ const base=cpu.compiled[ph]; if(typeof base!=="function"){ missing.push(hex5(ph)); return false; }
  let cur=base; for(const f of (hooksAt[ph]||[])){ const orig=cur; cur=(c)=>f(c,orig); }
  cpu.compiled[ph]=cur; installed.push(ph); return true; };
/* 第 0 层快照：SP＋栈顶三字（pull 语义＝栈顶在 0x100|(sp+1)，同 core/cpu/mos6502.js pull） */
for(const s of ST) hookAt(s.cmpPh,(c,orig)=>{ STC.get(s.ipTxt).cN++;
  const sp=c.sp&0xff, rd16=(o)=>m[0x0100+((sp+o)&0xff)]|(m[0x0100+((sp+1+o)&0xff)]<<8);
  const r1=rd16(1);
  const pw=(lg)=>(lg>=0x8000&&(lg<=0xbfff||lg>=0xe000))?(cpu.physOf(lg)&0x7ffff):null;
  EV.push({t:"c",i:++seq,f:frame,ip:s.ipTxt,v:(s.mn==="ldy"?(c.y&0xff):(c.a&0xff)),pc:c.pc&0xffff,
    rx:c.x&0xff,ry:c.y&0xff,sp,r1,r1p:pw(r1),r2:rd16(3),r3:rd16(5),
    s19:m[0x19],s43:m[(0x43+(c.x&0xff))&0xff],s6c:m[(0x6c+(c.x&0xff))&0xff],s3c:m[(0x3c+(c.x&0xff))&0xff],
    shimSeq,shimLast});
  return orig(c); });
for(const sh of SHIMS){ const ph=cpu.physOf(sh.lg); sh.ph=ph; sh.rout=(SS.routineAt&&SS.routineAt(ph)||{}).name||null;
  hookAt(ph,(c,orig)=>{ shimSeq++; shimLast=sh.txt; shimCount.set(sh.txt,shimCount.get(sh.txt)+1); return orig(c); }); }
for(const ph of Object.keys(hooksAt).map(Number)) install(ph);
const EV=[];
/* 跑机（口径逐字抄 p107：帧推进＋pokes＋NMI） */
for(;frame<budget;frame++){
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk){ pokeN++; for(const [a,v] of pk) m[a]=v; }
  ours.frame(); }
const evSha=crypto.createHash("sha256").update(EV.map((e)=>JSON.stringify(e)).join("\n")).digest("hex");
const L=[JSON.stringify({t:"meta",schema:"dd2-cmpup/v1",tape:TAPE,p105srcSha:crypto.createHash("sha256")
    .update(fs.readFileSync(p105Path(TAPE))).digest("hex"),srcSha,romMd5:ROMMD5,
    budget,framesFull:full,stations:ST.length,hooks:installed.length,missing,pokeN,
    shims:SHIMS.map(s=>({lg:s.txt,ph:hex5(s.ph),rout:s.rout})),
    shimCount:Object.fromEntries(shimCount),idiomSrcSha,nRout:ROUT.length})];
L.push(JSON.stringify({t:"rout",tbl:ROUT}));
for(const s of ST) L.push(JSON.stringify({t:"st",ip:s.ipTxt,cmpPh:hex5(s.cmpPh),brPh:hex5(s.brPh),
  mn:s.mn,md:s.md,rout:s.routC,cN:STC.get(s.ipTxt).cN,nP105:s.nP105}));
for(const e of EV) L.push(JSON.stringify(e));
L.push(JSON.stringify({t:"sum",ev:EV.length,cN:[...STC.values()].reduce((a,b)=>a+b.cN,0),
  shimSeq,evSha}));
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,L.join("\n")+"\n");
console.log("wrote "+OUT+" 帧="+budget+" 站="+ST.length+" 挂上="+installed.length+" 缺="+missing.length+
  " C="+EV.length+" shim入口="+shimSeq+" pokes="+pokeN+" evSha="+evSha.slice(0,16));
