"use strict";
/* P5b24 清除侧「窗口何时关、何时允许再开」采集器（纯取证，零规则落地；不命名 R-MOVE-2、不连 Game::tick()）。
 * 只答 P5b23 留下的那条账：**什么条件清掉一个活的 bit7**（＝装载窗口关闭），
 * 以及关闭之后**什么条件允许再开**（＝选择子被换回低 7 位）。
 * 五层各记各的（缺哪层就承认哪层没证据）：
 *   [S] 路由现场：槽扫描环 ph$08065 = jsr $80ad 执行**之前**的该槽现场
 *       （slot_animator_jmpi_80ad 把 Y 变成 X 并按 $43,X 查向量表 ⇒ 这里是决策前的最后一站）
 *   [E] 掩码清除站的例程入口现场（c26/canim6/cs6065）：决策前 $43 bit7、$4a、sp、硬件栈第 0 层
 *   [B] 这三条例程 spans 内全部相对分支的 taken（phys 口径，同 P5b20）
 *   [W] $4a..$50 每一次写入（bus.write 全采集＝写手普查的完备性来源，口径同 P5b22）
 *   [R] $43..$49 每一次写入（重开侧：谁把选择子换回低 7 位）
 *   [F] 帧末七槽 $4a/$43 快照（独立于指令钩的观测通道，用于「净关闭」事件与首分叉帧）
 * 三条自检：① [W]/[R] 每次写入必须能反解出写指令起点且落在已证 spans 内（否则＝普查有盲区）；
 * ② 影子重放：从首条快照起按 seq 施加 [W]/[R]/[PK]，与每个 [S] 现场和每个 [F] 快照逐槽比较
 *    （漏一个写手必然在下一个观察点暴露，同 P5b22 主证）；
 * ③ 入口址的壳一路跑到下一个有壳址才停 ⇒ 入口现场一律在 orig 之前取（P5b23 勘误①）。
 * 干预（L3）两条通道：
 *   入口字段通道 --tag <c26|canim6|cs6065> --at F --slot S --field 43|4a --and|--or|--mov
 *     （粒度三档：默认 (站,帧,槽) 单次／--each 该帧内每次／--band 整带每次，此时 --at 忽略）
 *   写手值通道   --wfilter <写手指令phys> --wclear <掩码> --wset <掩码>（给无入口位门的盲写站用）
 *   假手术＝--or 0 或 --wset 0 --wclear 0（写入值等于原值）。
 * 用法: node tools/bit4a_clear.js [--tape tape_play1] --frames 6000 --win 3227-6000 --json /tmp/c.jsonl*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{ const t=String(v).trim(); return t.toLowerCase().startsWith("0x")
  ?parseInt(t,16):parseInt(t,10); };
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const CL=require("./bit4a_clear_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[],miss=[],negs=[]; let seq=0, ic=0;
const NSLOT=7, A4=0x4a, A3=0x43;
/* ── 站表（清除侧）：掩码三站有入口位门；盲写两站无位门，靠 [W] 归属 ─────────────── */
const MASKED=CL.CLEAR_STATIONS.filter((s)=>s.shape==="mask").map((s)=>({...s,
  nm:s.nm, entry:s.entry, gate:s.gate, writer:s.writer}));
const BLIND=CL.CLEAR_STATIONS.filter((s)=>s.shape==="blind");
const SCAN_JS=0x08065;
/* ── 启动自检：站址在对齐指令边界＋助记符符合＋归属正确＋入口有编译壳 ─────────────── */
const ENTRY=new Set(SS.routines.map((r)=>r.entry));
const chk=[];
for(const s of MASKED){ for(const [k,want] of [["entry","lda"],["gate","bmi"],["writer","sta"]]){
    const d=SS.dec(s[k]);
    if(!(d.len>0)||d.mn!==want) chk.push({neg:"字段 "+k+" 反汇编不符",tag:s.tag,ph:s[k]});
    if(k!=="entry"&&ENTRY.has(s[k])) chk.push({neg:"字段 "+k+" 落在别条例程入口上",tag:s.tag,ph:s[k]});
    if((SS.routineAt(s[k])||{}).name!==s.nm) chk.push({neg:"字段 "+k+" 不属于本站例程",tag:s.tag,ph:s[k]}); } }
if(chk.length) throw new Error("站字段自检失败:\n"+JSON.stringify(chk,null,1));
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_shell",ph:"ph$"+ph.toString(16)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
let frame=0, lap=-1; const oe=cpu.onEnd;
cpu.onEnd=()=>{ ic++; const pc=cpu.pc;
  if(pc===0xed88&&cpu.physOf(pc)===0x10000+pc) lap++;
  if(oe) oe(); };
const callInfo=(lv)=>{ const sp=cpu.sp&0xff;
  const r=(m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; if(!r) return null;
  const jsrPh=cpu.physOf((r-2)&0xffff);
  const own=jsrPh>=0?(SS.routineAt(jsrPh)||{}).name:null;
  return {r:r.toString(16),ph:jsrPh>=0?"ph$"+jsrPh.toString(16):null,own:own||null}; };
const field=(X)=>({v43:m[0x43+X],v4a:m[A4+X],v3c:m[0x3c+X],v55:m[0x55+X],vc7:m[0xc7+X],
  v6c:m[0x6c+X],vbf:m[0x00bf+X],v316:m[0x0316+X],v041e:m[0x041e+X],v369:m[0x0369+X]});
/* ── [S] 路由现场（扫描环 jsr $80ad 之前）─────────────────────────────────────── */
let sEv=0;
{ const ok=hook(SCAN_JS,(c,orig)=>{ const Y=c.y, es=seq++, sn=inWin(frame)?field(Y):null;
    orig(c); if(!sn) return; sEv++;
    logs.push({s:es,t:"S",f:frame,lap,ic,slot:Y,X:c.x,...sn,b7:((sn.v43>>7)&1),
      l7:sn.v43&0x7f,b7a:((sn.v4a>>7)&1)}); });
  if(!ok) miss.push({neg:"scan_hook_fail"}); }
/* ── [E] 掩码站入口现场 ＋ 入口字段干预通道 ──────────────────────────────────── */
const FIELDS={"43":0x43,"4a":0x4a};
const IV=(arg("--tag",null)===null)?null:{tag:arg("--tag",""),at:NUM(arg("--at","0")),
  slot:NUM(arg("--slot","0")),fld:arg("--field","43"),
  and:arg("--and",null)===null?null:NUM(arg("--and","0xff")),
  or:arg("--or",null)===null?null:NUM(arg("--or","0")),
  mov:arg("--mov",null)===null?null:NUM(arg("--mov","0")),
  each:argv.includes("--each"),band:argv.includes("--band")};
const ST=new Map(MASKED.map((s)=>[s.tag,s]));
if(IV){ if(!ST.has(IV.tag)) throw new Error("--tag 只认 "+MASKED.map((s)=>s.tag).join("/"));
  if(!FIELDS[IV.fld]) throw new Error("--field 只认 "+Object.keys(FIELDS).join("/"));
  if([IV.and,IV.or,IV.mov].filter((v)=>v!==null).length!==1) throw new Error("--and|--or|--mov 必须恰好给一个"); }
let ivFired=0;
function applyIv(s,X){ if(!IV) return null;
  if(s.tag!==IV.tag||X!==IV.slot) return null;
  if(!IV.band&&frame!==IV.at) return null;
  if(!IV.each&&!IV.band&&ivFired) return null;
  const addr=FIELDS[IV.fld]+X, pre=m[addr]; let post=pre;
  if(IV.and!==null) post=pre&IV.and; else if(IV.or!==null) post=pre|IV.or; else post=IV.mov;
  post&=0xff; m[addr]=post; ivFired++;
  logs.push({s:seq++,t:"IV",st:s.tag,f:frame,lap,ic,X,slot:X,addr,pre,post,
    op:IV.and!==null?"and":(IV.or!==null?"or":"mov"),
    val:IV.and!==null?IV.and:(IV.or!==null?IV.or:IV.mov),fld:IV.fld,chan:"entry"});
  return {pre,post}; }
let eEv=0;
for(const s of MASKED){ const ok=hook(s.entry,(c,orig)=>{ const X=c.x, es=seq++;
    const sn=inWin(frame)?field(X):null; const sp0=c.sp, ci0=inWin(frame)?callInfo(0):null;
    const iv=applyIv(s,X);
    orig(c);
    if(!sn) return; eEv++;
    /* 量具勘误（本批踩到，P5b23 勘误①的同族第四次踩）：决策前 bit7 必须从 **orig 之前**的快照 sn 取。
     * 首版写成 orig 之后再读 m[$43+X]，而正腿第一件事就是 ph$a026 的 ora #$80 ⇒ 读回来的几乎恒为 1，
     * 字段层预测因此整片失真（c26 给出 14 次「预测到达」而分支层只有 7 次 bmi 落空）。
     * 决策前值记 b7/l7（来自 sn），orig 之后的值另存 b7Post，只用于「入口壳停点 × 决策前 bit7」交叉表。*/
    const L={s:es,t:"E",st:s.tag,nm:s.nm,f:frame,lap,ic,X,slot:X,sp:sp0,...sn,
      b7:(sn.v43>>7)&1,l7:sn.v43&0x7f,v19:m[0x19],
      b7Post:(m[0x43+X]>>7)&1,l7Post:m[0x43+X]&0x7f,
      pcPost:"ph$"+cpu.physOf(cpu.pc).toString(16)};
    L.c0=ci0; if(iv) L.iv=1;
    logs.push(L); });
  if(!ok) miss.push({neg:"entry_hook_fail",tag:s.tag}); }
/* ── [B] 分支层（三例程 spans 内全部相对分支）───────────────────────────────── */
let brHooked=0, brUnres=0;
for(const s of MASKED){ const r=SS.routineByName.get(s.nm);
  for(const [lo,hi] of r.spans){ let p=lo;
    while(p<hi){ const d=SS.dec(p); if(!(d.len>0)){p++;break;}
      if(/^(bcc|bcs|beq|bne|bmi|bpl|bvs|bvc)$/.test(d.mn)&&!ENTRY.has(p)){
        const pph=p, blen=d.len, tgt=d.target, stag=s.tag;
        const ok=hook(p,(c,orig)=>{ orig(c); if(!inWin(frame)) return;
          const np=cpu.physOf(c.pc), taken=(np===tgt)?1:0;
          if(np!==tgt&&np!==pph+blen) brUnres++;
          logs.push({s:seq++,t:"B",st:stag,f:frame,lap,ic,ph:"ph$"+pph.toString(16),mn:d.mn,
            tgt:"ph$"+tgt.toString(16),tkn:taken,sp:c.sp,x:c.x,a:c.a,v43:m[0x43+c.x],v4a:m[A4+c.x]});
          brHooked++; });
        if(!ok) miss.push({neg:"br_hook_fail",tag:s.tag,ph:"ph$"+p.toString(16)}); }
      p+=d.len; } } }
/* ── [W]/[R] 写入面（bus.write 全采集）＋写手值干预通道 ─────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const md=d.md; let ea=null;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) continue;
    const base=(md==="a"||md==="A"||md==="B")?d.abs:d.zp;
    const idx=(md==="X"||md==="Z")?"X":(md==="Y"?"Y":"");
    return {ip,txt:d.text,mn:d.mn,md,base,idx,off:Number.isInteger(base)?base-0x4a:null}; }
  return null; }
/* 写手值干预可以**叠加多条**（拦掉一个写手后同帧往往还有下一个补做——要测「关闭是不是非它不可」
 * 必须同时拦住补做者）。解析＝按 --wfilter 出现的次序配对 --wclear/--wset。*/
const WFLT=[]; { const idxs=[]; for(let i=0;i<argv.length;i++) if(argv[i]==="--wfilter") idxs.push(i);
  for(let j=0;j<idxs.length;j++){ const i=idxs[j]; const nxt=idxs[j+1]!==undefined?idxs[j+1]:argv.length;
    const seg=argv.slice(i,nxt); const g=(o,d)=>{const k=seg.indexOf(o);return k>=0?NUM(seg[k+1]):NUM(d);};
    WFLT.push({ph:g("--wfilter","0"),clear:g("--wclear","0"),set:g("--wset","0")}); } }
let wEv=0,rEv=0,unresW=0,unresR=0,outSpanW=0,outSpanR=0,wfltHit=0;
const unresBy={};
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  const isW=inWin(frame)&&addr>=A4&&addr<A4+NSLOT, isR=inWin(frame)&&addr>=A3&&addr<A3+NSLOT;
  if(!isW&&!isR) return ow(addr,value);
  const pc=cpu.pc, ph=cpu.physOf(pc), r=resolveAt(ph,addr,cpu.x,cpu.y), ip=r?r.ip:null;
  const own=ip!==null?(SS.routineAt(ip)||{}).name:null;
  let v=value;
  const wf=(WFLT.length&&isW)?WFLT.find((x)=>x.ph===ip):null;
  if(wf){ let nv=(value&~wf.clear)&0xff; nv=(nv|wf.set)&0xff;
    if(nv!==value||wf.clear===0){ wfltHit++;
      logs.push({s:seq++,t:"IV",f:frame,lap,ic,ip:"ph$"+ip.toString(16),addr,slot:addr-A4,pre:m[addr],
        from:value,to:nv,clear:wf.clear,set:wf.set,chan:"wfilter"}); }
    v=nv; }
  const L={s:seq++,t:isW?"W":"R",f:frame,lap,ic,slot:isW?addr-A4:addr-A3,addr,
    vpre:m[addr],v,pc:"ph$"+ph.toString(16),a:cpu.a,x:cpu.x,y:cpu.y,own:own||null};
  if(r){ L.ip="ph$"+r.ip.toString(16); L.txt=r.txt; L.md=r.md; L.off=r.off; }
  else { L.txt="(未反解)"; if(isW) unresW++; else unresR++;
    const k="pc ph$"+ph.toString(16)+" addr$"+addr.toString(16); unresBy[k]=(unresBy[k]||0)+1; }
  if(ip!==null&&!SS.routineAt(ip)){ if(isW) outSpanW++; else outSpanR++; }
  L.c0=callInfo(0); L.c1=callInfo(1);
  if(isW){ L.v43=m[0x43+L.slot]; wEv++; } else { L.v4a=m[A4+L.slot]; rEv++; }
  logs.push(L);
  return ow(addr,v); };
/* ── [F] 帧末快照 ＋ 主循环 ───────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(inWin(f)&&((a>=A4&&a<A4+NSLOT)||(a>=A3&&a<A3+NSLOT)))
      logs.push({s:seq++,t:"PK",f,lap,ic,addr:a,vpre:m[a],v,slot:(a>=A4?a-A4:a-A3),
        arr:(a>=A4?"4a":"43")});
    m[a]=v; }
  ours.frame();
  if(inWin(f)){ const qa=[],q3=[]; for(let i=0;i<NSLOT;i++){ qa.push(m[A4+i]); q3.push(m[A3+i]); }
    logs.push({s:seq++,t:"F",f,lap,ic,q4a:qa,q43:q3}); } }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/bit4a_clear.jsonl");
fs.writeFileSync(out,logs.map((l)=>JSON.stringify(l)).join("\n")+"\n");
fs.writeFileSync(out+".neg.json",JSON.stringify(negs,null,1));
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
const perSt={}; for(const s of MASKED){ perSt[s.tag]={};
  for(const t of ["E","B"]) perSt[s.tag][t]=logs.filter((l)=>l.st===s.tag&&l.t===t).length; }
for(const s of BLIND){ perSt[s.tag]={}; const hx="ph$"+s.writer.toString(16);
  perSt[s.tag].W=logs.filter((l)=>l.t==="W"&&l.ip===hx).length; }
console.log("tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"（上界开区间）"+
  (IV?"  干预[entry]="+IV.tag+" f"+IV.at+" s"+IV.slot+" $"+IV.fld+" "+
    (IV.and!==null?"and":(IV.or!==null?"or":"mov"))+" 0x"+
    ((IV.and!==null?IV.and:(IV.or!==null?IV.or:IV.mov))).toString(16)+
    (IV.band?" 整带每次(持续)":(IV.each?" 该帧内每次":" 单次")):"")+
  (WFLT.length?"  干预[wfilter]="+WFLT.length+" 条："+WFLT.map((x)=>"ph$"+x.ph.toString(16)+
    "(clear=0x"+x.clear.toString(16)+",set=0x"+x.set.toString(16)+")").join(" "):""));
console.log("  挂钩缺失="+miss.length+(miss.length?" "+JSON.stringify(miss.slice(0,8)):""));
console.log("  [S]路由现场="+sEv+"（应与 P5b18-P5b20 已发表的路由数同量级）  [E]掩码站入口="+eEv+
  "  分支挂钩="+brHooked+"  taken 未归类="+brUnres+"（必须 0）");
console.log("  [W]$4a 写入="+wEv+" 未反解="+unresW+" 已证 spans 外="+outSpanW+
  "   [R]$43 写入="+rEv+" 未反解="+unresR+" 已证 spans 外="+outSpanR);
if(unresW+unresR) console.log("  未反解明细(top10)="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,10)));
console.log("  干预命中：入口通道="+ivFired+(IV&&ivFired===0?"  ⚠ 一次没命中＝假阴性":"")+
  "  写手通道="+wfltHit+(WFLT.length&&wfltHit===0?"  ⚠ 一次没命中＝假阴性":""));
console.log("  事件计数="+JSON.stringify(cs));
console.log("  分站计数="+JSON.stringify(perSt));
console.log("  自检反例="+negs.length+(negs.length?" "+JSON.stringify(negs.slice(0,6)):""));
console.log("  jsonl="+out+"  行数="+logs.length);
