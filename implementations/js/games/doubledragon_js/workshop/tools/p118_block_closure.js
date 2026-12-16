"use strict";
/* P5b118 静态闭包件（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools 零改动）
 * 三条静态结论＋一条闭包（ROM 一律走文件序 rb()，不经运行期窗口；P5c54 口径）：
 *  ① 检索环尾（$874F..$8760）：Y 每轮 +4、INY 是 8 位⇒最多 64 条；全空则 Y 回绕成 0、落到 $8762 取 rec0 的 ptr。
 *  ② 记录 i 可被选中 ⟺ key_i > max(key_0..key_{i-1})（命中条件＝首个 key ≥ $29:$2A 者；$29:$2A 全域 0..$ffff）。
 *  ③ 记录块（6 字节）自 ptr 起逐条走，tag=rec+0，bit7 即哨兵（$877D BMI $87EB）停止；未收哨＝块异常。
 *  ④ 闭包：种子＝(mode,state)（默认三带实测格＋mode 0..f × state 0），对每个 mode 独立做 state 闭包
 *     （state → 检索流 → 可达记录块 → rec+4＝下一状态号）。mode 本身的变更由外部写 $0422，闭包不外推＝逐 mode 独立。
 * 附带正对照：p117b 就地在运行期抓的窗口字节（evidence/p117_record_windows.json）应与 rb() 逐字节等。
 * 用法: node tools/p118_block_closure.js [--seeds runs.json路径] [--cap 64] [--closure-out 文件]
 *   动态对账另见 tools/p118b_static_vs_dynamic.js（吃 --closure-out 产物＋p117 事件流）
 */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const CAP=parseInt(arg("--cap"),10)||64;
const R=require("./rom_image.js").readRom([]).subarray(16);
const rb=(a)=>{a&=0xffff; if(a>=0x8000&&a<0xa000)return R[0x10000+(a-0x8000)];
  if(a>=0xa000&&a<0xc000)return R[0x12000+(a-0xa000)]; return null;};
const rd16=(a)=>{const lo=rb(a),hi=rb(a+1); return (lo==null||hi==null)?null:((lo|(hi<<8))&0xffff);};
const h4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h2=(n)=>(n&0xff).toString(16).padStart(2,"0");
const TAB=0x8b21;
const P={}; for(let m=0;m<0x20;m++){const v=rd16(TAB+2*m); if(v) P[m]=v;}
/* 正对照：静态 rb() vs p117b 运行期窗口 */
const winPath=path.join(__dirname,"..","evidence","p117_record_windows.json");
let ctrl={addrs:0,bytes:0,mismatch:[]};
if(fs.existsSync(winPath)){ const w=JSON.parse(fs.readFileSync(winPath,"utf8"));
  for(const band of Object.keys(w)) for(const grp of ["search","block"]) for(const k of Object.keys(w[band][grp])){
    const v=w[band][grp][k]; const ptr=v.ptr; const raw=[]; for(let i=0;i<v.bytes.split(" ").length;i++) raw.push(rb(ptr+i));
    ctrl.addrs++; if(raw.some(x=>x==null)) { ctrl.mismatch.push(band+"/"+k+":静态不可解"); continue; }
    const got=raw.map(x=>h2(x)).join(" "); ctrl.bytes+=raw.length;
    if(got!==v.bytes) ctrl.mismatch.push(band+"/"+k+" 静态["+got+"] 运行期["+v.bytes+"]"); } }
/* 检索流→记录块 */
function walkStream(a){ const out={stream:a,records:[],unresolved:false,capHit:false};
  if(rb(a)===null){out.unresolved=true;return out;}
  let mx=-1;
  for(let i=0;i<CAP;i++){ const key=rd16(a+4*i), ptr=rd16(a+4*i+2);
    if(key===null||ptr===null){out.unresolved=true;break;}
    const sel=key>mx; if(sel) mx=key;
    out.records.push({i,key,ptr,sel}); }
  out.capHit=true; /* 64 条上限＝静态环尾，不是异常 */
  out.maxReachable=mx; return out; }
function walkBlock(p){ const out={block:p,recs:[],sentinel:null,abnormal:false,unresolved:false};
  if(rb(p)===null){out.unresolved=true;return out;}
  for(let j=0;j<CAP;j++){ const tag=rb(p+6*j); if(tag==null){out.unresolved=true;break;}
    if(tag&0x80){out.sentinel={j,tag};break;}
    const f=[]; let bad=false; for(let k=1;k<=5;k++){const v=rb(p+6*j+k); if(v==null){bad=true;break;} f.push(v);}
    if(bad){out.unresolved=true;break;}
    out.recs.push({j,tag,p1:f[0],p2:f[1],p3:f[2],next:f[3],p5:f[4]}); }
  if(out.sentinel===null) out.abnormal=true; return out; }
/* 种子 */
const seeds=new Map();
const rp=arg("--seeds",path.join(__dirname,"..","evidence","p5b117_tag_runs.json"));
if(fs.existsSync(rp)){ const j=JSON.parse(fs.readFileSync(rp,"utf8"));
  for(const r of j.runs||[]) for(const k of Object.keys(r.staticControl&&r.staticControl.pairs||{})){
    const m=k.match(/mode\$([0-9a-f]+)_st\$([0-9a-f]+)/); if(m) seeds.set(parseInt(m[1],16)+"|"+parseInt(m[2],16), (r.label||"")+"实测"); } }
for(const m of Object.keys(P)) if(!seeds.has(m+"|0")) seeds.set(m+"|0","mode×state0");
/* 逐 mode 闭包 */
const perMode={};
for(const mStr of Object.keys(P)){ const m=+mStr; const seen=new Set(), Q=[[seeds.get(m+"|0")?0:0,"seed"]];
  const st=[0]; for(const k of seeds.keys()){const a=k.split("|").map(Number); if(a[0]===m&&!st.includes(a[1])) st.push(a[1]);}
  const q=st.slice(); const seenS=new Set(q);
  const agg={streams:new Set(),blocks:new Set(),streamsRaw:[],tags:{},nexts:{},unresolvedStreams:0,unresolvedBlocks:0,abnormalBlocks:0};
  while(q.length){ const s=q.shift(); const desc=P[m]+5*s; const sv=rd16(desc);
    if(sv==null){agg.unresolvedStreams++;continue;}
    agg.streams.add(h4(sv)); const ws=walkStream(sv); agg.streamsRaw=agg.streamsRaw||[];
    agg.streamsRaw.push({state:s,stream:h4(sv),unresolved:ws.unresolved,
      recs:ws.records.map(r=>({i:r.i,key:h2(r.key>>8)+h2(r.key&0xff)/*hex16*/,ptr:h4(r.ptr),sel:r.sel}))});
    if(ws.unresolved){agg.unresolvedStreams++;continue;}
    for(const r of ws.records){ if(!r.sel) continue; agg.blocks.add(h4(r.ptr));
      const wb=walkBlock(r.ptr); if(wb.unresolved){agg.unresolvedBlocks++;continue;}
      if(wb.abnormal) agg.abnormalBlocks++;
      for(const rc of wb.recs){ agg.tags[h2(rc.tag)]=(agg.tags[h2(rc.tag)]||0)+1;
        const nx=rc.next; agg.nexts[h2(nx)]=(agg.nexts[h2(nx)]||0)+1;
        if(!seenS.has(nx)){seenS.add(nx);q.push(nx);} } } }
  perMode["m"+h2(m)]={P:h4(P[m]),states:[...seenS].sort((a,b)=>a-b).map(h2),
    streams:[...agg.streams].sort(),blocks:agg.blocks.size,tags:Object.keys(agg.tags).sort(),
    nextDomain:Object.keys(agg.nexts).sort(),nextHist:agg.nexts,
    unresolvedStreams:agg.unresolvedStreams,unresolvedBlocks:agg.unresolvedBlocks,abnormalBlocks:agg.abnormalBlocks,
    has1d:Object.keys(agg.nexts).includes("1d")};
  perMode["m"+h2(m)].streamDetail=agg.streamsRaw;
  perMode["m"+h2(m)].selByState={}; for(const d of agg.streamsRaw)
    perMode["m"+h2(m)].selByState[h2(d.state)]=d.recs.filter(r=>r.sel).map(r=>r.ptr);
 }
const any1d=Object.keys(perMode).filter(k=>perMode[k].has1d);
const RESULT={cap:CAP,tableAddrs:Object.keys(P).length,
  pmode:Object.keys(P).map(m=>"m"+h2(m)+"="+h4(P[m])).join(" "),
  seedsSeen:[...seeds.keys()].sort((a,b)=>a-b),
  staticVsLiveWindowCtrl:{addrs:ctrl.addrs,bytes:ctrl.bytes,mismatch:ctrl.mismatch.length,detail:ctrl.mismatch.slice(0,6)},
  modesWith1dInNextDomain:any1d,perMode};
const OUT=arg("--closure-out",null);
if(OUT){ const COMPACT={cap:RESULT.cap,tableAddrs:RESULT.tableAddrs,pmode:RESULT.pmode,seedsSeen:RESULT.seedsSeen,
    staticVsLiveWindowCtrl:RESULT.staticVsLiveWindowCtrl,modesWith1dInNextDomain:RESULT.modesWith1dInNextDomain,
    perMode:{}};
  for(const k of Object.keys(RESULT.perMode)){ const o={}; for(const f of Object.keys(RESULT.perMode[k])) if(f!=="streamDetail") o[f]=RESULT.perMode[k][f]; COMPACT.perMode[k]=o; }
  fs.writeFileSync(OUT,JSON.stringify(COMPACT)); console.log(JSON.stringify({written:OUT,bytes:fs.statSync(OUT).size,modes:Object.keys(perMode).length})); }
else console.log(JSON.stringify(RESULT,null,1));
