"use strict";
/* P5b17 状态号普查（取证，零规则落地）：在**任意带**上只挂 $A370 入口，统计「哪些状态号在什么时候出现」。
 * 为什么要它：P5b16 的全部结论都受「单带外部效度」限制——静态普查 61 站里 58 站带常数状态号，
 * 而 f3227-5999 这段只走到 4 个（$0/$3/$15/$19）。要判「状态载体形状」是否外部有效，
 * 先得知道**哪一段带子里状态号丰富**，再花 50 s 上全量写入面采集器。
 * 本工具刻意**只挂入口、不挂 bus.write、不挂 onEnd**：一次跑完整条带（几万帧）只要几十秒，
 * 分支出口（早退/装载/改选择子）留给 state_trans.js 在选定的窄带上做。
 * 用法: node tools/state_census.js --tape tape_play1 --frames 60000 --bucket 2000 [--json /tmp/cens.jsonl] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const TAPE=arg("--tape","tape_play1"), N=parseInt(arg("--frames","60000"),10);
const BK=parseInt(arg("--bucket","2000"),10);
const KNOWN=new Set([0x0,0x3,0x15,0x19]);   /* P5b16 带内见过的四个状态号 */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.bus.cpu||ours.cpu;
const h4s=(n)=>"$"+n.toString(16).padStart(4,"0");
/* 入口＝按指纹字节找 phys 副本（口径同 P5b16：本带 mmc3 逐帧换 bank，log→phys 多对一） */
const SIG=[0x0a,0x0a,0xa8,0xb9,0x90,0xa3];
const ents=[];
for(let ph=0;ph+6<SS.P.length;ph++){ let ok=true;
  for(let k=0;k<6;k++) if(SS.P[ph+k]!==SIG[k]){ ok=false; break; }
  if(ok) ents.push(ph); }
if(!ents.length) throw new Error("找不到 $A370 指纹副本");
let frame=0, nEntry=0, nMissCompiled=0;
const buckets=new Map(), byRa=new Map(), bySt=new Map(), firstNew=new Map(), rows=[];
for(const ph of ents){ const orig=cpu.compiled[ph];
  if(!orig){ nMissCompiled++; continue; }
  cpu.compiled[ph]=(c)=>{ const st=c.a, x=c.x, sp=c.sp;
    const ra=m[0x100+((sp+1)&0xff)]|(m[0x100+((sp+2)&0xff)]<<8);
    const r=SS.routineAt(cpu.physOf(ra)); const key=h4s(ra)+(r?":"+r.name:"");
    nEntry++;
    const b=Math.floor(frame/BK)*BK;
    let e=buckets.get(b); if(!e){ e={n:0,st:new Map(),x:new Map()}; buckets.set(b,e); }
    e.n++; const s="$"+st.toString(16);
    e.st.set(s,(e.st.get(s)||0)+1); e.x.set("$"+x.toString(16),(e.x.get("$"+x.toString(16))||0)+1);
    bySt.set(s,(bySt.get(s)||0)+1); byRa.set(s+"  "+key,(byRa.get(s+"  "+key)||0)+1);
    if(!KNOWN.has(st)&&!firstNew.has(s)) firstNew.set(s,{f:frame,ra:key,x,st,
      v55:m[0x55+x],v5c:m[0x5c+x],v43:m[0x43+x],s19:m[0x19]});
    rows.push({tape:TAPE,f:frame,st,x,s19:m[0x19],ra:key,v55:m[0x55+x],v5c:m[0x5c+x],
      v43:m[0x43+x],v3b:m[0x3b],v6a:m[0x6a+x],v6c:m[0x6c+x]});
    orig(c); }; }
const t0=Date.now();
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
const pad=(s,n)=>String(s).padEnd(n," "),p2=(s,n)=>String(s).padStart(n," ");
console.log("# P5b17 状态号普查　带="+TAPE+"　帧数="+N+"（带长 "+tape.length+"）　桶="+BK
  +"　$A370 指纹 phys 副本="+ents.map(p=>"ph$"+p.toString(16)).join(",")+"　缺编译壳="+nMissCompiled);
console.log("  入口总数="+nEntry+"　状态号种类="+bySt.size+"　耗时="+Math.round((Date.now()-t0)/1000)+"s");
console.log("## [Q1] 分桶：每桶的状态号集合（*＝P5b16 带内没见过的）");
for(const [b,e] of [...buckets.entries()].sort((a,b)=>a[0]-b[0])){
  const sts=[...e.st.entries()].sort((a,b)=>b[1]-a[1]);
  console.log("  f"+pad(b,6)+".."+pad(b+BK-1,6)+" 入口="+p2(e.n,5)
    +"  状态号="+sts.map(([k,v])=>k+(KNOWN.has(parseInt(k.slice(1),16))?"":"*")+"×"+v).join(" ")
    +"  X="+[...e.x.entries()].sort((a,b)=>a[0]<b[0]?-1:1).map(([k,v])=>k).join("")); }
console.log("## [Q2] 全局状态号分布与请求方（同一状态号可能有多个请求方）");
for(const [k,v] of [...byRa.entries()].sort((a,b)=>b[1]-a[1]))
  console.log("  "+pad(k,46)+p2(v,6));
console.log("## [Q3] 新状态号首次出现的现场（P5b16 带内只见 $0/$3/$15/$19）");
if(!firstNew.size) console.log("  （无新状态号）");
for(const [s,r] of [...firstNew.entries()].sort((a,b)=>a[1].f-b[1].f))
  console.log("  st="+pad(s,5)+" 首现 f"+p2(r.f,6)+" 请求方="+r.ra+" X="+r.x+" $19="+r.s19
    +"  $55,X="+h4s(r.v55).slice(0,4)+" $5c,X="+r.v5c.toString(16)+" $43,X="+r.v43.toString(16));
const out=arg("--json",""); if(out) fs.writeFileSync(out,rows.map(l=>JSON.stringify(l)).join("\n")+"\n");
