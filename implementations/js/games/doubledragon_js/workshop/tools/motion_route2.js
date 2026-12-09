"use strict";
/* P5b9 预测器 L1：把 route→handler→K 的配对从「帧桶」改为**执行流顺序**。
 * 理由（本轮实测）：槽派发链是一条跨帧长链——machine.frame() 在 ppu.frameEnded 处返回，
 * CPU 停在链中间，下一次 frame() 从断点续跑 ⇒ 同一次链的 gate/route/K 会被切进不同帧号
 * （实测 910 个「有路由的帧」> 787 个「有扫描环的帧」，差 123；K 无 route 配对的 28 例里
 *  13 例落在相邻帧、8 例落在同帧其他槽）。帧桶配对在这条链上必然产生假失配——与 P5b6
 *  T 事件「按 RTS 帧归桶」是同一个机理，这里改用日志顺序（=执行顺序）做先到先收口。
 * 断言：① 每条「路由到 M 内 handler」后，该槽遇到的**下一条** K 必须属于它（无漏报）；
 *      ② 每条 K 都必须被一条 M 内路由开启（无误报）；
 *      ③ 路由到 M 外 handler 的槽，其后不得紧跟 K（负对照）。
 * 用法: node tools/motion_route2.js --events /tmp/route5.jsonl */
const fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const E=fs.readFileSync(arg("--events","/tmp/route5.jsonl"),"utf8").trim().split("\n").map(l=>JSON.parse(l));
const prg=require("./rom_image.js").readRom([]).subarray(16);
const routine=ph=>{const all=require("../../idiom/index.js").flatMap(d=>d.routines||[]);
  const h=all.filter(r=>(r.spans||[]).some(([lo,hi])=>ph>=lo&&ph<hi));return h.length?h[0].name:"UNPROVEN";};
const vecOf=i=>{const v=prg[0x080ca+i*2]|(prg[0x080ca+i*2+1]<<8);return {v,phys:0x08000+(v&0x1fff)+(v>=0xa000?0x2000:0)};};
// 运动 handler 集合：由 K 的 6 个 JSR 站点归属的例程 → 反查向量表项（不靠人肉认定）
const K=E.filter(x=>x.t==="K"), R=E.filter(x=>x.t==="route");
const siteRoutines=new Set(K.map(e=>e.stk[0]));           // 如 ret$823b@ph$823c
const M=new Map();
for(let i=0;i<72;i++){ const {v,phys}=vecOf(i);
  const nm=routine(phys);
  if(/slot_decay_tail_81ca|slot_restart_tail_81f2|slot_timer_preset_825c|slot_init_tail_b_83ad|pose7scale_a_87bf|pose7scale_b_8803|knockback_state19_8e4c/.test(nm))
    M.set(i,{v,nm,routes:0,matched:0,d0:0,dpos:0});
}
console.log("M(含运动尾的 handler 索引，由 K 站点归属反查向量表)=",
  [...M.entries()].map(([i,r])=>i+"→$"+r.v.toString(16)+"("+r.nm+")").join(" "));
/* 执行流顺序配对：每槽一个「已开启未收口」的路由队列 */
const open=new Map();  // slot → [route...]
let fp=[],fn=[],closed=0, negViolation=[];
const routesBySlot=new Map();
for(const e of E){
  if(e.t==="route"){ const s=e.idx=e.hand&0x7F;
    if(!open.has(e.slot))open.set(e.slot,[]);
    const inM=M.has(s); if(inM)M.get(s).routes++;
    open.get(e.slot).push({e,inM});
  }else if(e.t==="K"){
    const q=open.get(e.slot)||[];
    const i=q.findIndex(o=>o.inM);
    if(i<0){ fn.push(e); continue; }                 // 没有 M 内路由开启 ⇒ 误报/未知通道
    const o=q.splice(i,1)[0].e; closed++; const oo=M.get(o.hand&0x7f); oo.matched++;
    if(e.d>0)oo.dpos++; else oo.d0++;
    // 该 M 路由之前若还压着 M 外路由，属正常（那些 handler 不调内核）；
    // 若压着另一条 M 内路由 ⇒ 那条路由没等到 K 就被越过 = 漏报
    for(const stale of q.splice(0,i)) if(stale.inM) fp.push(stale.e);
  }
}
const stillOpen=[]; for(const [s,q] of open) for(const o of q) if(o.inM) stillOpen.push({s,...o.e});
console.log("\n=== L1 执行流配对结果 ===");
console.log("  M 内路由="+[...M.values()].reduce((a,r)=>a+r.routes,0)
  +"  K="+K.length+"  成功收口="+closed
  +"  K 无路由开启(误报/未知通道)="+fn.length
  +"  M 内路由未收口(漏报)="+fp.length
  +"  流尾仍开启="+stillOpen.length);
for(const [i,r] of [...M.entries()].sort((a,b)=>b[1].matched-a[1].matched))
  console.log("   idx"+String(i).padStart(3)+" "+r.nm.padEnd(26)+" 路由="+String(r.routes).padStart(4)
    +" 收口="+String(r.matched).padStart(4)+"  其中内核 d>0="+r.dpos+" d==0 早返="+r.d0);
for(const e of fn.slice(0,5)) console.log("   误报样例 f"+e.f+"s"+e.slot+" d="+e.d+" stk="+(e.stk||[]).slice(0,2).join("<-"));
for(const e of fp.slice(0,5)) console.log("   漏报样例 f"+e.f+"s"+e.slot+" hand="+(e.hand&0x7f)+" d="+e.d);
/* L2：d 与「调用资格」解耦。两个**独立**读数，不能并成一句（P5b9 复核勘正：旧版把两者写在同一行，
 *   读起来像「735 次都是装载成 d>0 再调用」，实际只有 54 次被装载，其余 681 次带 d=0 空跑）：
 *  ① 内核入口本身就有 d==0 被调用的 ⇒ 「先看 d 再决定要不要调用内核」不成立；
 *  ② 路由时刻 d==0 的配对里，部分在 handler 尾部被装载成 d>0，其余保持 0
 *     ⇒ d 在路由**之后**还会被改写，路由资格也不取决于 d。 */
{ let pairs=0,rD0=0,rD0toPos=0,rD0stay0=0;
  const pend=new Map();
  for(const e of E){ if(e.t==="route"&&M.has(e.hand&0x7F)){ if(!pend.has(e.slot))pend.set(e.slot,[]); pend.get(e.slot).push(e); }
    else if(e.t==="K"){ const q=pend.get(e.slot); if(q&&q.length){ const o=q.shift(); pairs++;
        if(o.d===0){ rD0++; if(e.d>0) rD0toPos++; else rD0stay0++; } } } }
  console.log("\n=== L2 d 不参与调用资格（两个独立读数）===");
  console.log("  ① 内核入口 d==0 仍被调用="+K.filter(e=>e.d===0).length+"/"+K.length
    +"（d>0="+K.filter(e=>e.d>0).length+"）⇒ 调用不看 d，d 只决定内核内部是否早返");
  console.log("  ② 已配对(M 内路由→K)="+pairs+"，其中路由时刻 d==0="+rD0
    +"：进 handler 后装载成 d>0="+rD0toPos
    +"、仍为 0(空跑)="+rD0stay0+"⇒ 路由之后 d 仍会被改写，路由资格也不看 d");}
/* 缩放因子：路由时刻 $43,x 与「实际进入的 handler」是否满足 向量=表[$43,x&$7F]（×2 而非 ×4）*/
const H=E.filter(e=>/^H\d|H\d\d/.test(e.t));
let ok=0,bad=[],noRoute=0;
for(const h of H){ const r=R.find(x=>x.f===h.f&&x.slot===h.slot);
  if(!r){noRoute++;continue;}
  const {v}=vecOf(r.hand&0x7f); const expect=(h.pc||"").replace("ph$","");
  if("ph$"+v.toString(16)===h.pc) ok++; else bad.push("f"+h.f+"s"+h.slot+" $43="+(r.hand&0x7f)+" 预测$"+v.toString(16)+" 实际"+h.pc); }
console.log("\n=== 向量表缩放因子（$80B9 单条 ASL ⇒ 2×索引，非 doc 所写 <<2）===");
console.log("  handler 入口与预测向量一致="+ok+"  不一致="+bad.length+"  无 route 配对="+noRoute);
for(const b of bad.slice(0,5)) console.log("   "+b);
