"use strict";
/* P5b119 逐状态下一状态号域（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *   implementations/rust/** 与 specs/gamediff 零改动零 stage、golden／idiom／契约／已发表 tools 零改动）
 * 与 p118 同一静态腿 rb()。区别：p118 按"闭包"聚合（只看从种子可达的状态），
 * 本件按"逐状态"展开：对每个 (mode,state) 独立取描述子→检索流→可选记录→记录块，
 * 输出该状态的 rec+4（下一状态号）域，以及 rec+4==目标值 的逐笔出证（块址/记录序/六字节/检索键）。
 * 附带：描述子余量＝(下一 mode 表址 − 本 mode 表址)/5，越余量即读到邻 mode 的描述子＝alias。
 * 用法: node tools/p119_state_next_domain.js [--mode-lo 00] [--mode-hi 0e] [--st-lo 00] [--st-hi 1f]
 *        [--want 1d] [--seed-state 0] [--out 文件]
 */
const fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const CAP=64;
const R=require("./rom_image.js").readRom([]).subarray(16);
const rb=(a)=>{a&=0xffff; if(a>=0x8000&&a<0xa000)return R[0x10000+(a-0x8000)];
  if(a>=0xa000&&a<0xc000)return R[0x12000+(a-0xa000)]; return null;};
const rd16=(a)=>{const lo=rb(a),hi=rb(a+1); return (lo==null||hi==null)?null:((lo|(hi<<8))&0xffff);};
const h2=(n)=>(n&0xff).toString(16).padStart(2,"0"), h4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const TAB=0x8b21;
const P={}; for(let m=0;m<0x20;m++){const v=rd16(TAB+2*m); if(v) P[m]=v;}
const LO=parseInt(arg("--mode-lo","0"),16), HI=parseInt(arg("--mode-hi","e"),16);
const SLO=parseInt(arg("--st-lo","0"),16), SHI=parseInt(arg("--st-hi","1f"),16);
const WANT=parseInt(arg("--want","1d"),16); const SEED=parseInt(arg("--seed-state"),10)||0;
function walkStream(a){ const out={stream:a,sel:[],unresolved:false};
  if(rb(a)===null){out.unresolved=true;return out;}
  let mx=-1;
  for(let i=0;i<CAP;i++){ const key=rd16(a+4*i), ptr=rd16(a+4*i+2);
    if(key===null||ptr===null){out.unresolved=true;break;}
    if(key>mx){mx=key; out.sel.push({i,key,ptr});} }
  return out; }
function walkBlock(p){ const out={block:p,recs:[],sentinel:null,unresolved:false};
  if(rb(p)===null){out.unresolved=true;return out;}
  for(let j=0;j<CAP;j++){ const tag=rb(p+6*j); if(tag==null){out.unresolved=true;break;}
    if(tag&0x80){out.sentinel=j;break;}
    const f=[]; let bad=false; for(let k=1;k<=5;k++){const v=rb(p+6*j+k); if(v==null){bad=true;break;} f.push(v);}
    if(bad){out.unresolved=true;break;}
    out.recs.push({j,tag,p1:f[0],p2:f[1],p3:f[2],next:f[3],p5:f[4],
      bytes:[tag,...f].map(h2).join(" ")}); }
  return out; }
/* 描述子余量：本 mode 表址与"下一个不同的 mode 表址"之差 /5 */
const sortedModes=Object.keys(P).map(Number).sort((a,b)=>a-b);
function room(m){ const me=P[m]; const nxt=sortedModes.filter(x=>x>m&&P[x]!==me).map(x=>P[x])[0];
  if(nxt==null) return null; return Math.floor((nxt-me)/5); }
const perState={}, hits=[];
for(let m=LO;m<=HI;m++){ if(P[m]==null) continue;
  for(let s=SLO;s<=SHI;s++){ const desc=P[m]+5*s, sv=rd16(desc);
    const rec={P:h4(P[m]),desc:h4(desc),room:room(m),alias:(room(m)!=null&&s>=room(m)),
      stream:sv==null?null:h4(sv),unresolvedStream:sv==null,sel:[],nextDomain:[],nextHist:{}};
    perState["m"+h2(m)+"|st"+h2(s)]=rec;
    if(sv==null){rec.unresolvedStream=true;continue;}
    const ws=walkStream(sv); rec.unresolvedStream=ws.unresolved;
    for(const r of ws.sel){ const wb=walkBlock(r.ptr);
      const e={key:h2(r.key>>8)+h2(r.key&0xff),ptr:h4(r.ptr),unresolved:wb.unresolved,sentinel:wb.sentinel,recs:[]};
      for(const rc of wb.recs){ rec.nextHist[h2(rc.next)]=(rec.nextHist[h2(rc.next)]||0)+1;
        e.recs.push({j:rc.j,tag:h2(rc.tag),next:h2(rc.next),bytes:rc.bytes});
        if(rc.next===WANT) hits.push({mode:"m"+h2(m),state:h2(s),desc:rec.desc,alias:rec.alias,
          stream:rec.stream,key:e.key,block:h4(r.ptr),j:rc.j,bytes:rc.bytes,sentinelAt:wb.sentinel}); }
      rec.sel.push(e); }
    rec.nextDomain=Object.keys(rec.nextHist).sort(); } }
/* 种子闭包（同一静态腿）：从 state SEED 沿 rec+4 可达的状态集合 */
function closure(m){ const seen=new Set([SEED]),q=[SEED];
  while(q.length){ const s=q.shift(); const k="m"+h2(m)+"|st"+h2(s); let r=perState[k];
    if(!r){ r=null; const desc=P[m]+5*s, sv=rd16(desc);
      r={nextDomain:[],unresolvedStream:sv==null}; if(sv!=null){const ws=walkStream(sv);
        for(const rr of ws.sel){const wb=walkBlock(rr.ptr); for(const rc of wb.recs) r.nextDomain.push(h2(rc.next));}}}
    for(const nx of r.nextDomain){ const v=parseInt(nx,16); if(!seen.has(v)){seen.add(v);q.push(v);} } }
  return [...seen].sort((a,b)=>a-b); }
const CLOSE={}; for(let m=LO;m<=HI;m++) if(P[m]!=null) CLOSE["m"+h2(m)]=closure(m);
const RESULT={cap:CAP,want:h2(WANT),seedState:SEED,modes:[LO,HI],states:[SLO,SHI],
  pmode:Object.keys(P).map(m=>"m"+h2(m)+"="+h4(P[m])).join(" "),
  perState,hits,hitStatesInSeedClosure:hits.map(x=>({mode:x.mode,state:x.state,inClosure:CLOSE[x.mode].includes(parseInt(x.state,16))})),
  seedClosure:CLOSE};
if(arg("--out")){ fs.writeFileSync(arg("--out"),JSON.stringify(RESULT)); }
console.log(JSON.stringify({want:RESULT.want,modes:[LO,HI],states:[SLO,SHI],
  statesScanned:Object.keys(perState).length,hits:hits.length,
  hitKeys:hits.map(x=>x.mode+"/"+x.state+"@"+x.block+"#"+x.j),
  inSeedClosure:RESULT.hitStatesInSeedClosure.filter(x=>x.inClosure).length,
  aliasStates:Object.keys(perState).filter(k=>perState[k].alias).length,
  unresolvedStreamStates:Object.keys(perState).filter(k=>perState[k].unresolvedStream).length},null,1));
