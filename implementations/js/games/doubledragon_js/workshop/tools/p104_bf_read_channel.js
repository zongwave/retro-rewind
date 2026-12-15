"use strict";
/* P5b104 $bf 读者名册件（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 零改动零阶段）
 * 读 p104 v2 流（tools/p104_bf_read_stream.js 现产），过闸 G1..G6 后出**名册件**：
 *   逐站（ip×role）计数／槽分布／值分布／帧跨度＋逐格三角色合计＋跨批腿摘要＋sum。
 *   原始读事件（每带 3～5 万笔）不入件——件只装可复核的名册聚合，全量流由 runs.sh 复现。
 * 闸门：
 *   G1  源流 schema＝dd2-bfread-stream/v2；每行 cell∈$00BF..$00C5；slot＝cell−0xBF∈0..6；窗口钉死
 *   G2  na＝0：窗口内每一笔数据通道读都归到具体指令＋角色
 *   G3  ip ⊆ idiom span 线性反汇编指令边界（口径抄 p101/p102 G3，一字未动）
 *   G4  逐笔独立复算（本件自读 ROM 反汇编，不看采集器落的 txt）：
 *       4a ip 处解码 ⇄ 行 mn/md/txt；
 *       4b 按机器层读序列重算该指令的读序列，行的 (k,kl,role,cell) 逐字对上序列第 k 项；
 *       4c 按发生次序切实例（键 f|ip|pc|x|y；序列走完再来同键行＝同指令第二次执行），
 *          每个实例的角色×址序列必须等于该指令读序列落在窗口内的子序列（不漏不重不串）；
 *       4d dummy 行址＝该指令未变址操作数（X/Y/I）或页镜像址（A/B/J）；变址≠0 时 dummy 址≠data 址；
 *       4e 载入类 data 行**不**用 val==reg 判读：本机两路都先 read 后写回（mos6502.js opnd() 105 行
 *          ＋lda 支；compile_prg.js opndCode() 66-70 行在 c.read 之后才赋值），读时刻寄存器还是旧值。
 *          val 的资格由 G6b 值线判；另单计 loadPreReg（读时刻寄存器恰好已等值）作口径资料。
 *   G5  sum 自洽：rReads＝行数＝ΣbyCell＝Σ三角色；byRoleCell／nRole 逐格重放相等；rNa＝0
 *   G6  跨批腿⇄p5b101 写件（evidence/p101_bf_channel_tape_<带>.jsonl）：
 *       6a 站级对偶：本件 rmw 读站 ⊆ p101 写站 ip 集，且 p101 的 rmw 写站 ⊆ 本件读站 ip 集；
 *       6b 值时间线成员资格：由 p101 写事件构每格逐帧值线（起点＝复位初值 0xFF），
 *          每笔 data/ptr 读的 val 必须落在该格该帧的「帧末值 ∪ 本帧写前值 ∪ 本帧写后值」内；
 *          pokes 不经两通道 ⇒ 落在校写帧上的失配单计 tlMissPokeFrames，非校写帧失配必须＝0。
 * 用法: node tools/p104_bf_read_channel.js --from /tmp/p104/A.jsonl --out /tmp/p104/chan.jsonl [--p101 <件>] */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const FROM=arg("--from",""),OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("用法 --from <v2流> --out <件> [--p101 <p101 通道件>]");
const SS=require("./selector_static.js");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const fail=(t,msg)=>{ console.log("FAIL "+t+"："+(msg||[]).join("\n  ")); process.exit(2); };
const raw=fs.readFileSync(FROM,"utf8");
const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const meta=rows[0], sum=rows[rows.length-1], R=rows.slice(1,-1);
if(meta.t!=="meta"||meta.schema!=="dd2-bfread-stream/v2") fail("G1",["源流 schema 不符："+meta.schema]);
if(sum.t!=="sum") fail("G1",["末行不是 sum"]);
const paddr=(s)=>parseInt(String(s).replace(/^\$/,""),16);
const LO=paddr(meta.wRange[0]), HI=paddr(meta.wRange[1]);
if(LO!==0x00bf||HI!==0x00c5) fail("G1",["窗口不是 $00BF..$00C5："+meta.wRange.join("..")]);
{ let k=0; for(const e of R){ if(e.i!==++k) fail("G5",["事件序断裂：行 "+k+" i="+e.i]); } }
{ const bad=R.filter((r)=>{ const a=paddr(r.cell); return !(a>=LO&&a<=HI)||r.slot!==a-LO; })
    .map((r)=>"i="+r.i+" cell="+r.cell+" slot="+r.slot);
  if(bad.length) fail("G1",bad.slice(0,6)); }
{ const bad=R.filter((r)=>!r.ip).map((r)=>"i="+r.i); if(bad.length) fail("G2",[bad.length+" 笔未归属："+bad.slice(0,6).join(",")]); }
const INSN=new Map();
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo,g=0;
  while(a<hi&&g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; }
    if(!INSN.has(a)) INSN.set(a,ln); a+=ln; } }
{ const off=new Set(); for(const r of R) if(!INSN.has(parseInt(r.ip.slice(3),16))) off.add(r.ip);
  if(off.size) fail("G3",["ip 不在已证指令边界："+[...off].slice(0,8).join(",")]); }
/* ── 机器层读序列（本机自带一份；来源＝core/cpu/mos6502.js ea() 84-104 行＋各指令支、
 *    tools/compile_prg.js eaCode() 43-64 行＋opndCode()/store 支；与采集器实现无共享代码） ── */
const MEM=(()=>{ const M=new Uint8Array(0x10000).fill(0xff); return M; })();
const ST_WR=new Set(["sta","stx","sty","sax","sha","slo","sre","rla","rre","inc","dec",
  "asl","lsr","rol","ror","arr","alr"]);
const ST_ONLY=new Set(["sta","stx","sty","sax","sha"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror","slo","sre","rla","rre"]);
const readSeq=(d,x,y)=>{ const store=ST_WR.has(d.mn);
  const zp=d.zp!==undefined?d.zp&0xff:0, abs=d.abs!==undefined?d.abs&0xffff:0;
  const D=(a)=>store&&ST_ONLY.has(d.mn)?[]:[{a,role:"data"}];
  const ptrR=(p)=>[{a:p&0xffff,role:"ptr"},{a:(p&0xff00)|((p+1)&0xff),role:"ptr"}];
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
const winSeq=(d,x,y)=>{ if(!d) throw new Error("winSeq：ip 解不动（4c 不得静默算空序列）");
  return readSeq(d,x,y).filter((e)=>e.a>=LO&&e.a<=HI).map((e)=>e.role+":"+hex4(e.a)); };
/* ── p101 写件：站级对偶＋每格逐帧值线 ── */
const W1=arg("--p101",path.join(W,"evidence","p101_bf_channel_"+meta.tape+".jsonl"));
const p1=fs.readFileSync(W1,"utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const p1m=p1[0];
if(p1m.t!=="meta"||p1m.tape!==meta.tape) fail("G6",["p101 件带标签不符："+p1m.tape+" vs "+meta.tape]);
const WEV=p1.filter((r)=>r.t==="w").sort((a,b)=>a.i-b.i);
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+meta.tape+".json"),"utf8"));
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const pokeFrames=new Set(pokes.keys());
let winPokes=0; for(const [,ws] of pokes) for(const [a] of ws) if(a>=LO&&a<=HI) winPokes++;
const cellAllow=new Map();
{ const cur=Array(7).fill(0xff), endAt=new Map(), maxF=Math.max(sum.framesRun,...WEV.map((w)=>w.f),0);
  const byFrameW=new Map();
  for(const w of WEV){ const s=paddr(w.cell)-LO;
    let m=cellAllow.get(w.cell); if(!m){ m=new Map(); cellAllow.set(w.cell,m); }
    let st=m.get(w.f); if(!st){ st=new Set([cur[s]]); m.set(w.f,st); }
    st.add(w.pre&0xff); st.add(w.post&0xff); cur[s]=w.post&0xff; byFrameW.set(w.f,cur.slice()); }
  let last=Array(7).fill(0xff);
  for(let fr=0;fr<=maxF;fr++){ if(byFrameW.has(fr)) last=byFrameW.get(fr); endAt.set(fr,last.slice()); }
  for(let fr=0;fr<=maxF;fr++) for(let q=0;q<7;q++){ const cell=hex4(LO+q);
    let m=cellAllow.get(cell); if(!m){ m=new Map(); cellAllow.set(cell,m); }
    let st=m.get(fr); if(!st){ st=new Set(); m.set(fr,st); } st.add(endAt.get(fr)[q]); } }
/* ── G4 逐笔＋实例切分 ── */
let LOAD_PRE_EQ=0;
{ const bad=[];
  for(const r of R){ const ipN=parseInt(r.ip.slice(3),16), d=SS.dec(ipN);
    if(!d||d.mn!==r.mn||d.md!==r.md||d.text!==r.txt){
      bad.push("i="+r.i+" ip 处 ROM 解码与行不符："+(d?d.mn+"/"+d.md+"/"+d.text:"解不动")+" vs 行 "+r.mn+"/"+r.md+"/"+r.txt); }
    else{ const L=readSeq(d,r.x,r.y), k=r.k;
      if(!(k>=0&&k<L.length&&L.length===r.kl)) bad.push("i="+r.i+" 序列序号/长度不符：k="+k+"/"+r.kl+" 复算长="+L.length);
      else if(L[k].a!==paddr(r.cell)) bad.push("i="+r.i+" 序列第 "+k+" 项址="+hex4(L[k].a)+" ≠ cell="+r.cell);
      else if(L[k].role!==r.role) bad.push("i="+r.i+" 序列第 "+k+" 项角色="+L[k].role+" ≠ 行 role="+r.role);
      else if(r.role==="dummy"){
        /* 助读址反证（源＝ea() 84-104 行）：zp 系＝未变址操作数；abs 系＝(基址页|data 低字节)。
         * zp,X／zp,Y：变址≠0 时助读址必≠data 址；abs,X／abs,Y／(zp),Y：写模式无跨界时
         * 助读址＝data 址属机器层常态（同一址读后写），不作反证。*/
        const DL=L.filter((e)=>e.role==="data"), eaD=DL.length?DL[DL.length-1].a:null;
        const store=ST_WR.has(d.mn);
        if(d.md==="X"||d.md==="Y"){
          if(paddr(r.cell)!==(d.zp&0xff)) bad.push("i="+r.i+" dummy 址="+r.cell+" ≠ 未变址操作数 "+hex4(d.zp&0xff));
          const idx=d.md==="X"?r.x:r.y;
          if(idx!==0&&eaD!==null&&paddr(r.cell)===eaD) bad.push("i="+r.i+" 变址≠0 却 dummy 址＝data 址："+r.cell);
        } else if(d.md==="I"){
          if(paddr(r.cell)!==(d.zp&0xff)) bad.push("i="+r.i+" (zp,X) 助读址="+r.cell+" ≠ 未变址操作数 "+hex4(d.zp&0xff));
        } else if(d.md==="A"||d.md==="B"){
          if(eaD===null||paddr(r.cell)!==((d.abs&0xff00)|(eaD&0xff)))
            bad.push("i="+r.i+" abs 助读址="+r.cell+" ≠ (基址页|data 低字节) "+hex4((d.abs&0xff00)|((eaD===null?0:eaD)&0xff)));
          else if(!store&&((eaD&0xff00)===(d.abs&0xff00)))
            bad.push("i="+r.i+" 非写模式且未跨界却有助读行："+r.cell);
        } else if(d.md==="J"){
          const base=MEM[d.zp]|(MEM[(d.zp+1)&0xff]<<8);
          if(eaD===null||paddr(r.cell)!==((base&0xff00)|(eaD&0xff)))
            bad.push("i="+r.i+" (zp),Y 助读址="+r.cell+" ≠ (基址页|data 低字节)");
          else if(!store&&((eaD&0xff00)===(base&0xff00)))
            bad.push("i="+r.i+" 非写模式且未跨界却有 (zp),Y 助读行："+r.cell);
        } else bad.push("i="+r.i+" dummy 行落在无助读周期的寻址形态 md="+d.md); }
      if(r.role==="data"&&(d.mn==="lda"&&r.val===r.a||d.mn==="ldx"&&r.val===r.x||d.mn==="ldy"&&r.val===r.y)) LOAD_PRE_EQ++; }
    if(bad.length>8) break; }
  if(bad.length) fail("G4",bad);
  /* 4c 按发生次序切实例 */
  const badg=[]; let cur=null,nInst=0;
  const flush=()=>{ if(!cur)return; nInst++;
    const d=SS.dec(parseInt(cur.ip.slice(3),16)), exp=winSeq(d,cur.x,cur.y);
    if(exp.join(",")!==cur.got.join(","))
      badg.push("f="+cur.f+" ip="+cur.ip+" pc="+cur.pc+" x="+cur.x+" y="+cur.y
        +" 期望["+exp.join(",")+"] 实得["+cur.got.join(",")+"]"); };
  for(const r of R){ const key=r.f+"|"+r.ip+"|"+r.pc+"|"+r.x+"|"+r.y;
    let keep=false;
    if(cur&&cur.key===key){ const d=SS.dec(parseInt(cur.ip.slice(3),16)), exp=winSeq(d,cur.x,cur.y);
      if(cur.got.length<exp.length) keep=true; }
    if(!keep){ flush(); cur={key,f:r.f,ip:r.ip,pc:r.pc,x:r.x,y:r.y,got:[]}; }
    cur.got.push(r.role+":"+r.cell); }
  flush();
  if(badg.length) fail("G4c",[badg.length+"/"+nInst+" 个指令实例的角色×址序列不符"].concat(badg.slice(0,6)));
  global.__NINST=nInst; }
/* G5 */
{ const bad=[];
  if(sum.rReads!==R.length) bad.push("rReads="+sum.rReads+" ≠ 行数="+R.length);
  if(sum.rNa!==0) bad.push("rNa≠0："+sum.rNa);
  const byCell=Array.from({length:7},(_,q)=>R.filter((r)=>r.slot===q).length);
  if(JSON.stringify(byCell)!==JSON.stringify(sum.byCell)) bad.push("byCell 重放不符");
  const nRole={data:0,dummy:0,ptr:0}; for(const r of R) nRole[r.role]=(nRole[r.role]||0)+1;
  if(JSON.stringify(nRole)!==JSON.stringify(sum.nRole)) bad.push("nRole 重放不符："+JSON.stringify(nRole));
  const brc=Array.from({length:7},(_,q)=>({data:R.filter((r)=>r.slot===q&&r.role==="data").length,
    dummy:R.filter((r)=>r.slot===q&&r.role==="dummy").length,ptr:R.filter((r)=>r.slot===q&&r.role==="ptr").length}));
  if(JSON.stringify(brc)!==JSON.stringify(sum.byRoleCell)) bad.push("byRoleCell 重放不符");
  if(!R.every((r)=>["data","dummy","ptr"].includes(r.role))) fail("G5",["有行角色不在三名之内"]);
  if(bad.length) fail("G5",bad); }
/* G6 */
const g6={p101:W1,p101SrcSha:p1m.srcSha||null,wWrites:WEV.length,rmwReadIps:0,rmwWriteIps:0,
  dualMissRead:[],dualMissWrite:[],winPokes,framesChecked:0,
  tlChecks:0,tlMiss:0,tlMissPokeFrames:0};
{ const readIps=new Set(R.map((r)=>r.ip));
  const rmwRead=new Set(R.filter((r)=>RMW.has(r.mn)&&r.role==="data").map((r)=>r.ip));
  const writeIps=new Set(WEV.map((w)=>w.ip));
  const rmwWrite=new Set(WEV.filter((w)=>RMW.has(w.mn)).map((w)=>w.ip));
  g6.rmwReadIps=rmwRead.size; g6.rmwWriteIps=rmwWrite.size;
  g6.dualMissRead=[...rmwRead].filter((ip)=>!writeIps.has(ip));
  g6.dualMissWrite=[...rmwWrite].filter((ip)=>!readIps.has(ip));
  if(g6.dualMissRead.length) fail("G6a",["rmw 读站不在 p101 写站集："+g6.dualMissRead.join(",")]);
  if(g6.dualMissWrite.length) fail("G6a",["p101 rmw 写站不在本件读站集："+g6.dualMissWrite.join(",")]);
  const bad=[];
  for(const r of R){ if(r.role!=="data"&&r.role!=="ptr")continue; g6.tlChecks++;
    g6.framesChecked=Math.max(g6.framesChecked,r.f+1);
    const m=cellAllow.get(r.cell); const st=m&&m.get(r.f);
    if(!st||!st.has(r.val)){ if(pokeFrames.has(r.f)) g6.tlMissPokeFrames++;
      else { g6.tlMiss++; if(bad.length<6) bad.push("i="+r.i+" f="+r.f+" cell="+r.cell+" val="+r.val
        +" 不在线内（线内="+[...(st||[])].join(",")+"）"); } } }
  if(g6.tlMiss) fail("G6b",[g6.tlMiss+" 笔读值不在 p101 写事件值线内（非校写帧）"].concat(bad)); }
/* ── 名册出件 ── */
const stations=new Map();
for(const r of R){ const k=r.ip+"|"+r.role; let s=stations.get(k);
  if(!s){ s={ip:r.ip,role:r.role,mn:r.mn,md:r.md,txt:r.txt,n:0,slots:{},vals:{},fmin:r.f,fmax:r.f,
    nslot:new Set(),nval:new Set(),
    rout:(SS.routineAt(parseInt(r.ip.slice(3),16))||{}).name||null}; stations.set(k,s); }
  s.n++; s.slots[r.slot]=(s.slots[r.slot]||0)+1; s.vals[r.val]=(s.vals[r.val]||0)+1;
  s.nslot.add(r.slot); s.nval.add(r.val);
  if(r.f<s.fmin)s.fmin=r.f; if(r.f>s.fmax)s.fmax=r.f; }
const LIST=[...stations.values()].sort((a,b)=> a.role===b.role ? b.n-a.n : (a.role<b.role?-1:1))
  .map((s)=>({t:"st",ip:s.ip,role:s.role,mn:s.mn,md:s.md,txt:s.txt,rout:s.rout,n:s.n,
    fmin:s.fmin,fmax:s.fmax,slots:Object.entries(s.slots).map(([k,v])=>[+k,v]).sort((p,q)=>p[0]-q[0]),
    vals:Object.entries(s.vals).map(([k,v])=>[+k,v]).sort((p,q)=>p[0]-q[0])}));
const nData=LIST.filter((s)=>s.role==="data").length, nDummy=LIST.filter((s)=>s.role==="dummy").length,
  nPtr=LIST.filter((s)=>s.role==="ptr").length;
const cellVals=Array.from({length:7},(_,q)=>{ const o={};
  for(const r of R) if(r.slot===q&&r.role==="data") o[r.val]=(o[r.val]||0)+1;
  return Object.entries(o).map(([k,v])=>[+k,v]).sort((p2,q2)=>p2[0]-q2[0]); });
const outSum={t:"sum",rReads:R.length,rNa:0,nRole:sum.nRole,loadPreReg:LOAD_PRE_EQ,cellVals,
  instances:global.__NINST,stations:LIST.length,nData,nDummy,nPtr,g6,
  finalCells:sum.finalCells,byCell:sum.byCell,byRoleCell:sum.byRoleCell};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify({t:"meta",schema:"dd2-bfread-chan/v2",tape:meta.tape,srcSha,
  srcSchema:meta.schema,wRange:meta.wRange,roleCaliber:meta.roleCaliber,rCaliber:meta.rCaliber,
  gates:"G1 窗口/槽位⇄meta；G2 na=0；G3 ip⊆idiom span 指令边界；G4 ip 处 ROM 解码＋机器层读序列逐笔对号"
    +"＋实例角色×址序列相等＋dummy 址反证；G5 sum 自洽；G6a rmw 读写站级对偶⇄p101 件；"
    +"G6b 读值落 p101 写事件值线（校写帧失配单计）",
  p101:W1,p101SrcSha:p1m.srcSha||null,srcFrames:meta.budget,srcFullFrames:meta.fullFrames}),
  ...LIST.map((s)=>JSON.stringify(s)),JSON.stringify(outSum)].join("\n")+"\n");
console.log("wrote "+OUT+"  读="+R.length+" 实例="+outSum.instances+" 站="+LIST.length
  +"（data="+nData+" dummy="+nDummy+" ptr="+nPtr+"）G6a rmw读站="+g6.rmwReadIps+"/rmw写站="
  +g6.rmwWriteIps+" G6b 校核="+g6.tlChecks+" 失配(非校写帧)="+g6.tlMiss+" 校写帧单计="
  +g6.tlMissPokeFrames+" 窗内 pokes="+g6.winPokes);
