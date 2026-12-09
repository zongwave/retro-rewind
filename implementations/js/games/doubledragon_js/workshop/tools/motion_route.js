"use strict";
/* P5b9 派发路由预测器（取证工具，非规则落地）。
 * 输入 = tools/motion_probe.js --mode route --json 的事件流，四路取样：
 *   gate  ph$08058  扫描环体入口（帧级门已放行）
 *   nohit ph$08057  帧级门的 RTS 分支
 *   route ph$080b0  slot_animator_jmpi_80ad 内、STA $19 之后——本帧该槽被派发到某 handler，
 *                   此刻 $43,x 是**决策时刻**的选择子（handler 体后续可能改写它，故必须在路由点采）
 *   K     ph$09e38  运动内核入口（含 d==0 早返者）
 * 断言口径（两级，按用户裁决）：
 *   L1 「路由到含运动尾的 handler」⇔「K 发生」——按 (帧,槽) **多重集**比较，不是简单集合；
 *      重复事件单列，因为同帧同槽两次路由是合法形态。
 *   L2 K 的 d>0 / d==0 拆分，验证「d 不参与调用资格，只决定内核是否真算」。
 * 另出「同选择子对照表」：同一 handler 索引下 派发/不派发 的比例——不恒等的索引=该 handler 体内
 * 仍有分叉，须单独下钻，不得混进路由规则。
 * 用法: node tools/motion_route.js --events /tmp/route.jsonl [--trace tapes/trace_play1_v3.jsonl] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const EV=arg("--events","/tmp/route.jsonl");
const W=path.join(__dirname,"..");
const prg=require("./rom_image.js").readRom([]).subarray(16);
const idiom=require("../../idiom/index.js"), all=idiom.flatMap(d=>d.routines||[]);
const routine=ph=>{const h=all.filter(r=>(r.spans||[]).some(([lo,hi])=>ph>=lo&&ph<hi));
  return h.length?h[0].name:"UNPROVEN";};
const vectorOf=idx=>{const lo=prg[0x080ca+idx*2],hi=prg[0x080ca+idx*2+1],v=lo|(hi<<8);
  return {v,phys:0x08000+(v&0x1fff)+(v>=0xa000?0x2000:0)};};
const E=fs.readFileSync(EV,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const R=E.filter(e=>e.t==="route"), K=E.filter(e=>e.t==="K");
const G=E.filter(e=>e.t==="gate"), NH=E.filter(e=>e.t==="nohit");
const key=e=>e.f+":"+e.slot;
const kmap=new Map(); for(const e of K){const k=key(e);if(!kmap.has(k))kmap.set(k,[]);kmap.get(k).push(e);}
const rmap=new Map(); let dupRoute=0;
for(const e of R){const k=key(e); if(rmap.has(k))dupRoute++; rmap.set(k,e);}
console.log("=== 输入 ===");
console.log("  route="+R.length+" 事件 / "+rmap.size+" 个唯一(帧,槽)（同帧同槽重复路由 "+(R.length-rmap.size)+" 次）");
console.log("  K="+K.length+" 内核入口，分布在 "+kmap.size+" 个(帧,槽)");
console.log("  帧级门：ph$08058 放行="+G.length+" 帧   ph$08057 挡住="+NH.length+" 帧");
let orphanK=[]; for(const e of K) if(!rmap.has(key(e))) orphanK.push(e);
console.log("  L1 前置·无路由配对的 K(必须 0) =",orphanK.length,
  orphanK.slice(0,3).map(e=>`f${e.f}s${e.slot}`).join(" "));
if(orphanK.length){ const st=new Map();
  for(const e of orphanK){ const k=(e.stk||[]).map(a=>"ret$"+a).join("<-"); st.set(k,(st.get(k)||0)+1); }
  console.log("  └ 孤儿 K 的栈回溯(找第二条进入通道；栈顶=最近调用者)：");
  for(const [k,n] of [...st.entries()].sort((a,b)=>b[1]-a[1]).slice(0,8)) console.log("      n="+n+"  "+k); }
/* 路由未派发(M 内)与孤儿 K 是否同一批(帧,槽)？以及是否只是 $19 槽号在 handler 内被改写 */
{ const orphanSet=new Set(orphanK.map(key));
  const mIdx=new Set([0,1,2,8,26,27,56]);
  const noDisp=[...rmap.values()].filter(e=>mIdx.has(e.hand&0x7F) && !(kmap.get(key(e))||[]).length);
  const same=noDisp.filter(e=>orphanSet.has(key(e))).length;
  const byFrame=new Map(); for(const e of orphanK) byFrame.set(e.f,(byFrame.get(e.f)||[]).concat(e.slot));
  const sameFrameOnly=noDisp.filter(e=>byFrame.has(e.f)).length;
  console.log("  └ 对照：M 内路由未派发="+noDisp.length+"，其中与孤儿 K 同(帧,槽)="+same
    +"，同帧但槽号不同="+(sameFrameOnly-same));
  if(sameFrameOnly>same){ const ex=noDisp.filter(e=>byFrame.has(e.f)&&!orphanSet.has(key(e))).slice(0,6);
    for(const e of ex) console.log("      f"+e.f+" 路由槽="+e.slot+" hand="+(e.hand&0x7f)
      +"  →  本帧孤儿 K 槽=["+(byFrame.get(e.f)||[]).join(",")+"]"); } }
const byIdx=new Map(); let predicted=0, actual=0, both=0, fp=[], fn=[];
for(const e of rmap.values()){
  const idx=e.hand&0x7F, {v,phys}=vectorOf(idx), nm=routine(phys);
  const kk=kmap.get(key(e))||[];
  const rec=byIdx.get(idx)||{idx,v,nm,r:0,k:0,dup:0,pos:0,zero:0,bit7:0};
  rec.r++; rec.k+=kk.length; if(e.hand&0x80)rec.bit7++;
  for(const x of kk){ if(x.d>0){rec.pos++;} else rec.zero++; }
  byIdx.set(idx,rec);
  actual+=kk.length;
  if(kk.length){both+=kk.length;} else fn.push(e);
}
for(const rec of byIdx.values()) if(rec.k) predicted+=rec.r;
console.log("\n=== L1 逐 handler 索引对照（决策时刻选择子 $43,x & $7F）===");
console.log("idx 向量    例程".padEnd(52)+"route  K   判定");
for(const rec of [...byIdx.values()].sort((a,b)=>b.k-a.k||b.r-a.r)){
  if(rec.r<3 && !rec.k) continue;
  const verdict=rec.k===0?"非运动 handler":(rec.r===rec.k?"★恒等(路由⇒必派发)":
    "分裂(体内还有分叉) 差="+(rec.r-rec.k));
  console.log((String(rec.idx)+"  $"+rec.v.toString(16)+"  "+rec.nm).padEnd(52)
    +String(rec.r).padStart(5)+" "+String(rec.k).padStart(4)+"  "+verdict
    +(rec.bit7?"  bit7="+rec.bit7:""));
}
const M=[...byIdx.values()].filter(r=>r.k>0);
console.log("\n  含运动尾的 handler 索引集合 M = ["+M.map(r=>r.idx).sort((a,b)=>a-b).join(",")+"]");
const Mset=new Set(M.map(r=>r.idx));
let fp2=0; for(const e of fn) if(Mset.has(e.hand&0x7F)) fp2++;
console.log("  M 内 handler 路由但本帧未派发（=分裂量，须下钻）=",fp2);
console.log("  已配对到路由(帧,槽)的 K="+actual+"/"+K.length+"（差 "+(K.length-actual)+" 条未配对=帧桶切分所致，正确口径见 motion_route2.js 执行流配对）  其中 d>0="+K.filter(e=>e.d>0).length+"  d==0 早返="+K.filter(e=>e.d===0).length);
/* L2：d 不参与调用资格——同一 handler 索引内 d==0 仍被调用即为证 */
const l2=[...byIdx.values()].filter(r=>r.zero>0);
console.log("  L2 存在「d==0 仍被调用」的 handler 数="+l2.length+"，其 d==0 调用合计="
  +l2.reduce((a,r)=>a+r.zero,0)+"（d 只决定内核内早返，不决定路由 ⇒ 若 >0 则成立）");
/* 与 golden v3 的 K 多重集对拍（同一事件语义，两条独立通道） */
const tp=arg("--trace",path.join(W,"tapes/trace_play1_v3.jsonl"));
if(fs.existsSync(tp)){
  const rows=fs.readFileSync(tp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
  const gk=new Map();
  for(let f=0;f<rows.length;f++) for(const t of (rows[f].mev||"").split(";").filter(Boolean)){
    const m=/^K(\d+):([0-9a-f]{2})(\d{2})$/.exec(t);
    if(m){const k=f+":" +m[1]; gk.set(k,(gk.get(k)||0)+1);} }
  const pk=new Map(); for(const e of K) {const k=key(e); pk.set(k,(pk.get(k)||0)+1);}
  const win=G.length?Math.min(...[...rmap.values()].map(e=>e.f)):0;
  let g=0,p=0,miss=[],extra=[];
  for(const [k,n] of gk) if(+k.split(":")[0]>=win){g+=n; if(!pk.has(k))miss.push(k);}
  for(const [k,n] of pk){p+=n; if(!gk.has(k))extra.push(k);}
  console.log("\n=== 与 golden v3 mev 的 K 多重集互校（probe 钩 vs 采集器钩，两条独立通道）===");
  console.log("  golden K="+g+"  probe K="+p+"  golden 有而 probe 无="+miss.length
    +"  probe 有而 golden 无="+extra.length);
  if(miss.length||extra.length) console.log("   样例:",miss.slice(0,5).join(" "),"/",extra.slice(0,5).join(" "));
}
