"use strict";
/* P5b106 $C1 双身份·宽窗名册件（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 零改动零阶段）
 * 读 p106 宽窗双向流（tools/p106_c1_wide_stream.js 现产），过闸 G1..G5 后出**名册件**：
 *   V1 $C6..$CF 每一笔访问全量行；V2 家族台账（按解码操作数基址分组：X/Y 直方图×落格）；
 *   V3 见证回放（每格最近一笔写→其后首笔读值相等：写家×读家配对，重点 $C1/$C2 格）；
 *   V4 静态资料（span 内解码、操作数基址落 $BF..$CF 的指令站，只作资料不作判据）。
 * 闸门：
 *   G1 流 schema＝dd2-c1wide-stream/v1；窗口钉 $00BF..$00CF；i 连续；slot=cell−$BF；sum 自洽（17 格三口径重放）
 *   G2 na=0：每一笔 r/w 行都归到具体指令；ip ⊆ idiom span 指令边界（口径抄 p104 G3）；ip 处解码 ⇄ 行 mn/md/txt
 *   G3 逐笔独立复算（本件自带读序列实现，来源＝mos6502.js ea() 84-104 行＋compile_prg.js eaCode() 43-64 行，
 *      与采集器零共享）：r 行 (k,kl,role,cell) ⇄ 复算序列第 k 项；dummy 址反证（抄 p104 4d）；
 *      实例角色×址序列相等（抄 p104 4c）；w 行 ea(解码,x,y) ⇄ cell
 *   G4 旧窗对账：4a r 行限 $BF..$C5 聚合（ip|role × n/slots/vals/fmin/fmax）⇄ p104 入库名册双向逐字；
 *      4b w 行限 $BF..$C5 序列（f,cell,pre,post,ip,txt,a,x,y）⇄ p101 入库写件逐字；4c rNa=wNa=0
 *   G5 值线：全 17 格由**本流写行**构每格逐帧值线（起点复位 0xFF），每笔 data/ptr 读 val 必须落在
 *      「帧末值 ∪ 本帧写前值 ∪ 本帧写后值」内；pokes 不经两通道 ⇒ 校写帧失配单计，非校写帧失配必须＝0
 *   P  答案钉：逐带 ext 读写计数、$c1,X 家族 X 直方图、$C1/$C2 见证配对数、跨家族见证总数、读/写总数
 * 用法: node tools/p106_c1_identity.js --from /tmp/p106/A.<带>.jsonl --out /tmp/p106/id.<带>.jsonl
 *       node tools/p106_c1_identity.js --selfcheck */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const fail=(t,msg)=>{ console.log("FAIL "+t+"："+(msg||[]).join("\n  ")); process.exit(2); };
/* 答案钉（首跑以 --pinfill 打印后回填；此后严格相等）*/
const PINS={"tape_fuzz_long":{"extR":22638,"extW":3340,"witTot":37218,"witCross":19030,"witPairs":96,"c1xs":{"0":3304,"1":3092},"rReads":52391,"wWrites":3354},"tape_advL4":{"extR":28612,"extW":4989,"witTot":43947,"witCross":22892,"witPairs":106,"c1xs":{"0":4672,"1":5396},"rReads":65801,"wWrites":5005},"tape_play1":{"extR":36322,"extW":5402,"witTot":61727,"witCross":33761,"witPairs":66,"c1xs":{"0":6902,"1":7020},"rReads":89016,"wWrites":5414}};
const PINFILL=HAS("--pinfill");
if(PINFILL){ const FROM=arg("--from",""),OUT=arg("--out","");
  if(!FROM||!OUT) fail("用法",["--pinfill 也要 --from/--out"]); }
const SELF=HAS("--selfcheck");
if(SELF){ for(const tb of ["tape_fuzz_long","tape_advL4","tape_play1"])
    if(!PINS[tb]||PINS[tb].extR===undefined) fail("P",["答案钉未回填："+tb]);
  console.log("PASS 自检：答案钉三带齐"); process.exit(0); }
const FROM=arg("--from",""),OUT=arg("--out","");
if(!FROM||!OUT) fail("用法",["--from <流> --out <件>"]);
const raw=fs.readFileSync(FROM,"utf8");
const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const meta=rows[0], sum=rows[rows.length-1], R=rows.slice(1,-1);
if(meta.t!=="meta"||meta.schema!=="dd2-c1wide-stream/v1") fail("G1",["流 schema 不符："+meta.schema]);
if(sum.t!=="sum") fail("G1",["末行不是 sum"]);
const paddr=(s)=>parseInt(String(s).replace(/^\$/,""),16);
const LO=paddr(meta.wRange[0]), HI=paddr(meta.wRange[1]), N=HI-LO+1;
if(LO!==0x00bf||HI!==0x00cf) fail("G1",["窗口不是 $00BF..$00CF："+meta.wRange.join("..")]);
/* ── 电池突变开关（只动输入流，闸门逻辑零改动；判据在电池件）── */
const MUT=arg("--mut","");
if(MUT){ const renum=()=>{ R.forEach((e,q)=>e.i=q+1); sum.rReads=R.filter((e)=>e.t==="r").length;
    sum.wWrites=R.filter((e)=>e.t==="w").length;
    sum.byCell=Array.from({length:N},(_,q)=>R.filter((e)=>e.slot===q&&e.t==="r").length);
    sum.byCellW=Array.from({length:N},(_,q)=>R.filter((e)=>e.slot===q&&e.t==="w").length);
    sum.byRoleCell=Array.from({length:N},(_,q)=>({
      data:R.filter((e)=>e.slot===q&&e.t==="r"&&e.role==="data").length,
      dummy:R.filter((e)=>e.slot===q&&e.t==="r"&&e.role==="dummy").length,
      ptr:R.filter((e)=>e.slot===q&&e.t==="r"&&e.role==="ptr").length})); };
  const N=HI-LO+1;
  if(MUT==="rdata"){ const r0=R.find((e)=>e.t==="r"&&e.role==="data"&&e.slot<=6);
    if(!r0) throw new Error("mut rdata：无 in-window data 行"); r0.val=(r0.val+0x37)&0xff; }
  else if(MUT==="dropw"){ const q=R.findIndex((e)=>e.t==="w"&&e.slot<=6); if(q<0)throw new Error("mut dropw");
    R.splice(q,1); renum(); }
  else if(MUT==="dropr"){ const q=R.findIndex((e)=>e.t==="r"&&e.role==="data"&&e.slot<=6); if(q<0)throw new Error("mut dropr");
    R.splice(q,1); renum(); }
  else if(MUT==="x3"){ const r0=R.find((e)=>e.t==="r"&&e.role==="data"&&/[$,][cC][12],X/.test(e.txt||""));
    if(!r0) throw new Error("mut x3：无 $c1/$c2,X 数据行"); r0.x=3; }
  else if(MUT==="cellmod"){ const r0=R.find((e)=>e.t==="r"&&e.role==="data"&&e.cell==="$00c1");
    if(!r0) throw new Error("mut cellmod"); r0.cell="$00c2"; r0.slot=3; renum(); }
  else if(MUT==="txt"){ const r0=R.find((e)=>e.t==="r"&&e.role==="data"); if(!r0)throw new Error("mut txt");
    r0.txt=r0.txt.replace(/^lda/,"ldy"); }
  else if(MUT==="pre"){ const r0=R.find((e)=>e.t==="w"&&e.slot<=6); if(!r0)throw new Error("mut pre"); r0.pre=(r0.pre+1)&0xff; }
  else if(MUT==="ipfar"){ const r0=R.find((e)=>e.t==="w"&&e.slot<=6); if(!r0)throw new Error("mut ipfar"); r0.ip="ph$0ffff"; }
  else if(MUT==="extval"){ const r0=R.find((e)=>e.t==="r"&&e.role==="data"&&e.slot>6);
    if(!r0) throw new Error("mut extval：本带无扩窗 data 行"); r0.val=(r0.val+0x37)&0xff; }
  else throw new Error("未知 mut："+MUT); }
{ let k=0; for(const e of R) if(e.i!==++k) fail("G1",["行序断裂：行 "+k+" i="+e.i]); }
{ const bad=R.filter((r)=>{ const a=paddr(r.cell); return !(a>=LO&&a<=HI)||r.slot!==a-LO; })
    .map((r)=>"i="+r.i+" cell="+r.cell); if(bad.length) fail("G1",bad.slice(0,6));
  const byCell=Array.from({length:N},(_,q)=>R.filter((e)=>e.slot===q&&e.t==="r").length);
  const byCellW=Array.from({length:N},(_,q)=>R.filter((e)=>e.slot===q&&e.t==="w").length);
  if(JSON.stringify(byCell)!==JSON.stringify(sum.byCell)) fail("G1",["byCell 重放不符"]);
  if(JSON.stringify(byCellW)!==JSON.stringify(sum.byCellW)) fail("G1",["byCellW 重放不符"]);
  if(sum.rReads!==R.filter((e)=>e.t==="r").length) fail("G1",["rReads≠r 行数"]);
  if(sum.wWrites!==R.filter((e)=>e.t==="w").length) fail("G1",["wWrites≠w 行数"]); }
/* G2 */
if(R.some((r)=>!r.ip)) fail("G2",[R.filter((r)=>!r.ip).length+" 笔未归属"]);
const INSN=new Map();
for(const rt of SS.routines) for(const [lo,hi] of (rt.spans||[])){ let a=lo,g=0;
  while(a<hi&&g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; }
    if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
{ const off=new Set(); for(const r of R) if(!INSN.has(parseInt(r.ip.slice(3),16))) off.add(r.ip);
  if(off.size) fail("G3",["ip 不在已证指令边界："+[...off].slice(0,8).join(",")]); }
/* G3 复算（自带读序列；与采集器零共享——口径来源逐行同 p104 件注）*/
const MEM=(()=>{ return new Uint8Array(0x10000).fill(0xff); })();
const ST_WR=new Set(["sta","stx","sty","sax","sha","slo","sre","rla","rre","inc","dec",
  "asl","lsr","rol","ror","arr","alr"]);
const ST_ONLY=new Set(["sta","stx","sty","sax","sha"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror","slo","sre","rla","rre"]);
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const readSeq=(d,x,y)=>{ const store=ST_WR.has(d.mn);
  const zp=d.zp!==undefined?d.zp&0xff:0, abs=d.abs!==undefined?d.abs&0xffff:0;
  const ptrR=(p)=>[{a:p&0xffff,role:"ptr"},{a:(p&0xff00)|((p+1)&0xff),role:"ptr"}];
  const D=(a)=>store&&ST_ONLY.has(d.mn)?[]:[{a,role:"data"}];
  switch(d.md){
    case "z": return D(zp);
    case "X": return [{a:zp,role:"dummy"}].concat(D((zp+x)&0xff));
    case "Y": return [{a:zp,role:"dummy"}].concat(D((zp+y)&0xff));
    case "a": return d.mn==="jmpi"? ptrR(abs) : D(abs);
    case "A": case "B": { const base=abs, ea=(base+(d.md==="A"?x:y))&0xffff;
      const cross=(ea&0xff00)!==(base&0xff00); const L=[];
      if(cross||store)L.push({a:(base&0xff00)|(ea&0xff),role:"dummy"});
      L.push(...D(ea)); return L; }
    case "I": { const ep=(zp+x)&0xff, ea=MEM[ep]|(MEM[(ep+1)&0xff]<<8);
      return [{a:zp,role:"dummy"},{a:ep,role:"ptr"},{a:(ep+1)&0xff,role:"ptr"}].concat(D(ea)); }
    case "J": { const base=MEM[zp]|(MEM[(zp+1)&0xff]<<8), ea=(base+y)&0xffff;
      const cross=(ea&0xff00)!==(base&0xff00);
      const L=[{a:zp,role:"ptr"},{a:(zp+1)&0xff,role:"ptr"}];
      if(cross||store)L.push({a:(base&0xff00)|(ea&0xff),role:"dummy"});
      L.push(...D(ea)); return L; }
    default: return []; } };
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp&0xff; if(d.md==="X")return ((d.zp&0xff)+x)&0xff;
  if(d.md==="Y")return ((d.zp&0xff)+y)&0xff; if(d.md==="a")return d.abs&0xffff;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((MEM[d.zp&0xff]|(MEM[((d.zp&0xff)+1)&0xff]<<8))+y)&0xffff; return null; };
const winSeq=(d,x,y)=>{ if(!d) throw new Error("winSeq：ip 解不动");
  return readSeq(d,x,y).filter((e)=>e.a>=LO&&e.a<=HI).map((e)=>e.role+":"+hex4(e.a)); };
{ const bad=[];
  for(const r of R){ const d=SS.dec(parseInt(r.ip.slice(3),16));
    if(!d||d.mn!==r.mn||d.md!==r.md||d.text!==r.txt){
      bad.push("i="+r.i+" ip 处解码不符："+(d?d.mn+"/"+d.md+"/"+d.text:"解不动")+" vs 行 "+r.mn+"/"+r.md+"/"+r.txt); }
    else if(r.t==="w"){ if(!WR.has(d.mn)) bad.push("i="+r.i+" 写行助记符不在 WR："+d.mn);
      else{ const ea=eaOf(d,r.x,r.y); if(ea===null||ea!==paddr(r.cell))
        bad.push("i="+r.i+" w 行 ea 复算="+(ea===null?"n/a":hex4(ea))+" ≠ cell="+r.cell); } }
    else{ const L=readSeq(d,r.x,r.y), k=r.k;
      if(!(k>=0&&k<L.length&&L.length===r.kl)) bad.push("i="+r.i+" 序列 k/kl 不符：k="+k+"/"+r.kl+" 复算长="+L.length);
      else if(L[k].a!==paddr(r.cell)) bad.push("i="+r.i+" 序列第 "+k+" 项址≠cell");
      else if(L[k].role!==r.role) bad.push("i="+r.i+" 序列第 "+k+" 项角色≠role");
      else if(r.role==="dummy"){
        const DL=L.filter((e)=>e.role==="data"), eaD=DL.length?DL[DL.length-1].a:null;
        const store=ST_WR.has(d.mn);
        if(d.md==="X"||d.md==="Y"){
          if(paddr(r.cell)!==(d.zp&0xff)) bad.push("i="+r.i+" dummy 址≠未变址操作数");
          const idx=d.md==="X"?r.x:r.y;
          if(idx!==0&&eaD!==null&&paddr(r.cell)===eaD) bad.push("i="+r.i+" 变址≠0 却 dummy＝data 址");
        } else if(d.md==="I"){
          if(paddr(r.cell)!==(d.zp&0xff)) bad.push("i="+r.i+" (zp,X) 助读址≠操作数");
        } else if(d.md==="A"||d.md==="B"){
          const eaS=(d.abs+(d.md==="A"?r.x:r.y))&0xffff;
          const aD=eaD===null?eaS:eaD;   /* 纯存模式序列无 data 项：助读址按操作数 ea 算 */
          if(paddr(r.cell)!==((d.abs&0xff00)|(aD&0xff)))
            bad.push("i="+r.i+" abs 助读址不符：行="+r.cell+" 期望="+hex4((d.abs&0xff00)|(aD&0xff)));
          else if(!store&&((aD&0xff00)===(d.abs&0xff00)))
            bad.push("i="+r.i+" 非写未跨界却有助读行");
        } else bad.push("i="+r.i+" dummy 行形态无助读周期 md="+d.md); } }
    if(bad.length>8) break; }
  if(bad.length) fail("G3",bad);
  const badg=[]; let cur=null,nInst=0;
  const flush=()=>{ if(!cur)return; nInst++;
    const d=SS.dec(parseInt(cur.ip.slice(3),16)), exp=winSeq(d,cur.x,cur.y);
    if(exp.join(",")!==cur.got.join(","))
      badg.push("i="+cur.firstI+" f="+cur.f+" ip="+cur.ip+" 期望["+exp.join(",")+"] 实得["+cur.got.join(",")+"]"); };
  for(const r of R){ if(r.t!=="r")continue; const key=r.f+"|"+r.ip+"|"+r.pc+"|"+r.x+"|"+r.y;
    let keep=false;
    if(cur&&cur.key===key){ const d=SS.dec(parseInt(cur.ip.slice(3),16)), exp=winSeq(d,cur.x,cur.y);
      if(cur.got.length<exp.length) keep=true; }
    if(!keep){ flush(); cur={key,f:r.f,ip:r.ip,pc:r.pc,x:r.x,y:r.y,got:[],firstI:r.i}; }
    cur.got.push(r.role+":"+r.cell); }
  flush(); if(badg.length) fail("G3c",[badg.length+"/"+nInst+" 实例不符"].concat(badg.slice(0,6)));
  global.__NINST=nInst; }
/* G4 旧窗对账⇄入库件 */
const g4={rOld:0,wOld:0,p104Stations:0,p101Writes:0};
{ const p104f=path.join(W,"evidence","p104_bf_read_channel_"+meta.tape+".jsonl");
  const p101f=path.join(W,"evidence","p101_bf_channel_"+meta.tape+".jsonl");
  const p104=fs.readFileSync(p104f,"utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
  const p101=fs.readFileSync(p101f,"utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
  if(p104[0].tape!==meta.tape||p101[0].tape!==meta.tape) fail("G4",["入库件带标签不符"]);
  const A=new Map();
  for(const r of R){ if(r.slot>6||r.t!=="r")continue; g4.rOld++;
    const k=r.ip+"|"+r.role; let s=A.get(k);
    if(!s){ s={n:0,slots:{},vals:{},fmin:r.f,fmax:r.f,mn:r.mn,md:r.md,txt:r.txt}; A.set(k,s); }
    s.n++; s.slots[r.slot]=(s.slots[r.slot]||0)+1; s.vals[r.val]=(s.vals[r.val]||0)+1;
    if(r.f<s.fmin)s.fmin=r.f; if(r.f>s.fmax)s.fmax=r.f; }
  const B=new Map(); for(const s of p104) if(s.t==="st") B.set(s.ip+"|"+s.role,s);
  g4.p104Stations=B.size;
  const keyset=(m)=>[...m.keys()].sort();
  const ka=keyset(A), kb=keyset(B);
  if(ka.join(",")!==kb.join(",")) fail("G4a",["站集不符 仅本件="+ka.filter((k)=>!B.has(k)).slice(0,6)
    .join(",")+" 仅 p104="+kb.filter((k)=>!A.has(k)).slice(0,6).join(",")]);
  const norm=(o)=>Object.entries(o).map(([k,v])=>[+k,v]).sort((p,q)=>p[0]-q[0]);
  { const bad=[]; for(const k of ka){ const a=A.get(k), b=B.get(k);
    if(a.n!==b.n||a.fmin!==b.fmin||a.fmax!==b.fmax||a.mn!==b.mn||a.md!==b.md||a.txt!==b.txt
      ||JSON.stringify(norm(a.slots))!==JSON.stringify(b.slots)
      ||JSON.stringify(norm(a.vals))!==JSON.stringify(b.vals)) bad.push(k+" n/槽/值/跨度失配"); }
    if(bad.length) fail("G4a",bad.slice(0,8)); }
  const wl=R.filter((r)=>r.t==="w"&&r.slot<=6); g4.wOld=wl.length;
  const pw=p101.filter((r)=>r.t==="w"); g4.p101Writes=pw.length;
  if(wl.length!==pw.length) fail("G4b",["写行数不符："+wl.length+" vs p101 "+pw.length]);
  { const bad=[]; for(let q=0;q<wl.length;q++){ const a=wl[q], b=pw[q];
    if(a.f!==b.f||a.cell!==b.cell||a.pre!==b.pre||a.post!==b.post||a.ip!==b.ip||a.txt!==b.txt
      ||a.a!==b.a||a.x!==b.x||a.y!==b.y) bad.push("第 "+(q+1)+" 笔失配：本流 f="+a.f+" cell="+a.cell+" vs p101 f="+b.f+" cell="+b.cell); }
    if(bad.length) fail("G4b",bad.slice(0,6)); }
  if(sum.rNa!==0||sum.wNa!==0) fail("G4c",["rNa="+sum.rNa+" wNa="+sum.wNa]); }
/* G5 值线（17 格全窗，由本流写行构线）*/
const g5={checks:0,miss:0,missPokeFrames:0,winPokes:0};
{ const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+meta.tape+".json"),"utf8"));
  const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
  const pokeFrames=new Set(pokes.keys());
  for(const [,ws] of pokes) for(const [a] of ws) if(a>=LO&&a<=HI) g5.winPokes++;
  const WEV=R.filter((r)=>r.t==="w");
  const cur=new Array(N).fill(0xff), maxF=sum.framesRun;
  const allow=new Map(); const byFrameW=new Map();
  for(const w of WEV){ const s=w.slot;
    let mm=allow.get(w.cell); if(!mm){ mm=new Map(); allow.set(w.cell,mm); }
    let st=mm.get(w.f); if(!st){ st=new Set([cur[s]]); mm.set(w.f,st); }
    st.add(w.pre); st.add(w.post); cur[s]=w.post; byFrameW.set(w.f,cur.slice()); }
  let last=new Array(N).fill(0xff); const endAt=new Map();
  for(let fr=0;fr<=maxF;fr++){ if(byFrameW.has(fr)) last=byFrameW.get(fr); endAt.set(fr,last.slice()); }
  for(let fr=0;fr<=maxF;fr++) for(let q=0;q<N;q++){ const cell=hex4(LO+q);
    let mm=allow.get(cell); if(!mm){ mm=new Map(); allow.set(cell,mm); }
    let st=mm.get(fr); if(!st){ st=new Set(); mm.set(fr,st); } st.add(endAt.get(fr)[q]); }
  const bad=[];
  for(const r of R){ if(r.t!=="r"||(r.role!=="data"&&r.role!=="ptr"))continue; g5.checks++;
    const mm=allow.get(r.cell); const st=mm&&mm.get(r.f);
    if(!st||!st.has(r.val)){ if(pokeFrames.has(r.f)) g5.missPokeFrames++;
      else { g5.miss++; if(bad.length<6) bad.push("i="+r.i+" f="+r.f+" cell="+r.cell+" val="+r.val
        +" 不在线内（线内="+[...(st||[])].join(",")+"）"); } } }
  if(g5.miss) fail("G5",[g5.miss+" 笔读值不在值线内（非校写帧）"].concat(bad)); }
/* V1 扩窗格汇总（原始行不入件，同 p104 名册口径；全量流由 runs.sh 复现）*/
const EXT=[...Array(10)].map((_,q)=>{const s=7+q;
  return {t:"ext",cell:hex4(LO+s),slot:s,r:sum.byCell[s],w:sum.byCellW[s],...sum.byRoleCell[s]};});
/* V2 家族台账 */
const famOf=(d)=>{ if(d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="I") return "zp:$"+(d.zp&0xff).toString(16).padStart(2,"0");
  return "abs:$"+(d.abs&0xffff).toString(16).padStart(4,"0"); };
const fams=new Map();
for(const r of R){ const d=SS.dec(parseInt(r.ip.slice(3),16)); const fam=famOf(d);
  const k=fam+"|"+r.ip+"|"+r.t+"|"+(r.t==="r"?r.role:"-"); let s=fams.get(k);
  if(!s){ s={fam,ip:r.ip,mn:r.mn,md:r.md,txt:r.t==="r"?r.txt:r.txt,dir:r.t,role:r.t==="r"?r.role:null,
    n:0,xs:{},ys:{},cells:{},fmin:r.f,fmax:r.f,rout:(SS.routineAt(parseInt(r.ip.slice(3),16))||{}).name||null};
    fams.set(k,s); }
  s.n++; s.xs[r.x]=(s.xs[r.x]||0)+1; s.ys[r.y]=(s.ys[r.y]||0)+1; s.cells[r.slot]=(s.cells[r.slot]||0)+1;
  if(r.f<s.fmin)s.fmin=r.f; if(r.f>s.fmax)s.fmax=r.f; }
const FAMS=[...fams.values()].sort((a,b)=>b.n-a.n).map((s)=>({t:"fam",...s,
  xs:Object.entries(s.xs).map(([k2,v])=>[+k2,v]).sort((p,q)=>p[0]-q[0]),
  ys:Object.entries(s.ys).map(([k2,v])=>[+k2,v]).sort((p,q)=>p[0]-q[0]),
  cells:Object.entries(s.cells).map(([k2,v])=>[+k2,v]).sort((p,q)=>p[0]-q[0])}));
/* V3 见证回放：每格最近写→其后 data/ptr 读 val==post ⇒ 写家×读家配对 */
const wit=new Map(); let witTot=0, witCross=0;
{ const lastW=new Map();
  for(const r of R){ const d=SS.dec(parseInt(r.ip.slice(3),16)), fam=famOf(d);
    if(r.t==="w"){ lastW.set(r.cell,{fam,ip:r.ip,txt:r.txt,post:r.post}); continue; }
    if(r.role!=="data"&&r.role!=="ptr")continue;
    const lw=lastW.get(r.cell); if(!lw||lw.post!==r.val)continue;
    witTot++; if(lw.fam!==fam) witCross++;
    if(r.slot===2||r.slot===3){ const k=r.cell+"|"+lw.ip+"|"+lw.txt+"|"+r.ip+"|"+r.txt;
      let n=wit.get(k); if(!n){ n={cell:r.cell,wip:lw.ip,wtxt:lw.txt,wfam:lw.fam,rip:r.ip,rtxt:r.txt,rfam:fam,n:0}; wit.set(k,n); }
      n.n++; } } }
const WITS=[...wit.values()].sort((a,b)=>b.n-a.n).map((s)=>({t:"wit",...s}));
/* V4 静态资料 */
const stat=new Map();
for(const rt of SS.routines) for(const [lo,hi] of (rt.spans||[])){ let a=lo,g=0;
  while(a<hi&&g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; }
    const z=d.zp!==undefined?(d.zp&0xff):null, ab=d.abs!==undefined?(d.abs&0xffff):null;
    const inWin=(z!==null&&z>=0xbf&&z<=0xcf)||(ab!==null&&ab>=0x00bf&&ab<=0x00cf);
    if(inWin){ const k=(z!==null?"zp:$"+z.toString(16):"abs:$"+ab.toString(16))+"|"+d.md+"|"+d.mn;
      stat.set(k,(stat.get(k)||0)+1); }
    a+=ln; } }
const STAT4=[...stat.entries()].sort().map(([k,v])=>({t:"stat4",key:k,n:v}));
/* 家族 $c1,X 直方图（P 钉用）：fam zp:$c1/zp:$c2 的 X 值域 */
const c1xs={}; for(const s of FAMS){ if((s.fam==="zp:$c1"||s.fam==="zp:$c2")&&s.md==="X"){ for(const [x2,n] of s.xs)
    c1xs[x2]=(c1xs[x2]||0)+n; } }
const outSum={t:"sum",tape:meta.tape,rReads:sum.rReads,wWrites:sum.wWrites,
  instances:global.__NINST,extR:sum.byCell.slice(7).reduce((a,b)=>a+b,0),extW:sum.byCellW.slice(7).reduce((a,b)=>a+b,0),
  famSites:FAMS.length,witTot,witCross,witPairs:WITS.length,c1xs,
  g4,g5,finalCells:sum.finalCells};
const PIN={extR:outSum.extR,extW:outSum.extW,witTot,witCross,witPairs:WITS.length,
  c1xs:Object.fromEntries(Object.entries(c1xs).map(([k2,v])=>[k2,v])),
  rReads:sum.rReads,wWrites:sum.wWrites};
if(PINFILL){ console.log("PIN "+meta.tape+" = "+JSON.stringify(PIN)); }
else{ const p=PINS[meta.tape]; if(!p) fail("P",["无钉："+meta.tape]);
  if(JSON.stringify(p)!==JSON.stringify(PIN)) fail("P",["答案钉不符：钉="+JSON.stringify(p)+" 实="+JSON.stringify(PIN)]); }
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify({t:"meta",schema:"dd2-c1identity/v1",tape:meta.tape,srcSha,
  srcSchema:meta.schema,wRange:meta.wRange,rCaliber:meta.rCaliber,wCaliber:meta.wCaliber,
  gates:"G1 窗口/序/和；G2 na=0＋ip 边界＋解码⇄行；G3 读序列逐笔复算＋dummy 反证＋实例序＋w ea；"
    +"G4a r⇄p104 名册双向逐字＋G4b w⇄p101 写件逐字＋G4c na=0；G5 全窗值线（p106 写行构线）",
  famCaliber:"家族＝按 ip 处解码操作数基址分组（zp:$xx／abs:$xxxx）；xs/ys＝该站执行时 X/Y 寄存器直方图（全行含 dummy/w）",
  witCaliber:"见证＝该格最近一笔写之后、下一笔写之前，data/ptr 读 val==写 post；配对＝写家×读家；只圈 $C1/$C2 格出对，总数全窗",
  srcFrames:meta.budget,srcFullFrames:meta.fullFrames}),
  ...EXT.map((e)=>JSON.stringify(e)),...FAMS.map((e)=>JSON.stringify(e)),
  ...WITS.map((e)=>JSON.stringify(e)),...STAT4.map((e)=>JSON.stringify(e)),
  JSON.stringify(outSum)].join("\n")+"\n");
console.log("wrote "+OUT+"  读="+sum.rReads+" 写="+sum.wWrites+" 实例="+outSum.instances
  +" ext(读/写)="+outSum.extR+"/"+outSum.extW+" 家族站="+FAMS.length
  +" 见证="+witTot+"(跨家族="+witCross+" 配对="+WITS.length+") G5 校核="+g5.checks
  +" 失配="+g5.miss+"(校写帧单计="+g5.missPokeFrames+")");
