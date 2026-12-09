"use strict";
/* P5b10 帧级门 / 槽级扫描门离带分析器（取证工具，非规则落地）。
 * 输入 = tools/motion_probe.js --mode gate --json 的决策时刻事件流。回答四件事：
 *   G1 帧级：链在哪些帧进入、进入之间的间隔分布、入口栈回溯、五判定实际走的是哪条支路。
 *   G2 槽级：逐槽扫描门读数（bit7/bit5）与 route_call 计数，以及「同 $43,x 同 d 但扫描门不同」
 *      正反样本是否存在——**没有反例就不能宣称扫描门已被观测证据支持**，只能转向干预实验。
 *   G3 交叉：route_call 与 P5b9 route/K、v3 golden 的 K 多重集是否一致（三条独立通道）。
 *   G4 机器层线索：入口帧与 emulator 帧的比值、$04A5 递推形态（判断「游戏逻辑帧 ≠ 视频帧」）。
 * 用法: node tools/motion_gate.js --events /tmp/gate2.jsonl [--route /tmp/route5.jsonl] */
const fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const E=fs.readFileSync(arg("--events","/tmp/gate2.jsonl"),"utf8").trim().split("\n").map(l=>JSON.parse(l));
const M=new Set([0,1,2,8,26,27,56]);   // P5b9 含运动尾的 handler 索引
const hist=(a)=>a.reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{});
const ent=E.filter(e=>e.t==="entry").map(e=>e.f).sort((a,b)=>a-b);
console.log("=== G1 帧级门 ===");
console.log("  链进入="+ent.length+" 次，帧范围 "+ent[0]+".."+ent[ent.length-1]);
const gaps=hist(ent.slice(1).map((f,i)=>f-ent[i]));
console.log("  相邻进入的帧间隔分布="+JSON.stringify(Object.entries(gaps).sort((a,b)=>a[0]-b[0]).map(([k,v])=>k+":"+v).join(" ")));
const spans=[]; let s=ent[0],p=ent[0];
for(const f of ent.slice(1)){ if(f!==p+1){spans.push([s,p]);s=f;} p=f; } spans.push([s,p]);
const runs=hist(spans.map(([a,b])=>b-a+1));
console.log("  连续进入段="+spans.length+" 段，段长分布="+JSON.stringify(Object.entries(runs).sort((a,b)=>a[0]-b[0]).map(([k,v])=>k+":"+v).join(" ")));
console.log("  最长的几个连续段="+spans.map(([a,b])=>a+"-"+b+"("+(b-a+1)+")").sort((x,y)=>(+y.match(/\((\d+)\)/)[1]-+x.match(/\((\d+)\)/)[1])).slice(0,6).join(" "));
/* 栈口径(与 probe gate 模式同源)：跳板体在 JSR 前先 PHA，栈上多一个单字节，按「每层 2 字节」
 * 往上数会错位一格读出假返回址(实测假出 ret$c206，而 ph$1c204 真实指令是 INY)。⇒ 只统计第 0 层
 * caller，并把原始栈字节 raw 一起列出供人工核对，上层归属改由直接挂跳板入口(ph$1fc*)拿。 */
const stk={},raws={};
for(const e of E.filter(x=>x.t==="entry")) { stk[e.caller]=(stk[e.caller]||0)+1;
  raws[e.caller+" | 栈 "+e.raw]=(raws[e.caller+" | 栈 "+e.raw]||0)+1; }
console.log("  入口第 0 层 caller(栈顶返回址)：");
for(const [k,n] of Object.entries(stk).sort((a,b)=>b[1]-a[1])) console.log("    n="+n+"  "+k);
console.log("  入口原始栈字节样本(前 10 字节，供人工核对上层)：");
for(const [k,n] of Object.entries(raws).sort((a,b)=>b[1]-a[1]).slice(0,4)) console.log("    n="+n+"  "+k);
const tr={}; for(const e of E.filter(x=>x.t==="tramp")){ const k=e.pc+" bank#"+e.bank+"→"+e.tgt+"  caller="+e.caller;
  tr[k]=(tr[k]||0)+1; }
console.log("  bank-switch 跳板入口计数(每帧 vs 每 tick 由计数区分)：");
for(const [k,n] of Object.entries(tr).sort((a,b)=>b[1]-a[1])) console.log("    n="+n+"  "+k);
const pred={};
for(const e of E.filter(x=>/^br_/.test(x.t))) { const k=e.t+" taken="+e.taken; pred[k]=(pred[k]||0)+1; }
console.log("  五判定分支命中="+JSON.stringify(pred));
console.log("  走到 $8048(需要四判定全过)="+E.filter(e=>e.t==="ge15").length
  +"  intro 支="+E.filter(e=>e.t==="intro").length+"  $8057 门挡="+E.filter(e=>e.t==="rts_gate").length);
const a5=E.filter(e=>e.t==="entry").map(e=>e.e4a5);
const d5=hist(a5.slice(1).map((v,i)=>(v-a5[i]+256)%256));
console.log("  $04A5 在相邻进入之间的增量分布(模 256)="+JSON.stringify(d5)
  +"  读数范围=0x"+Math.min(...a5).toString(16)+"..0x"+Math.max(...a5).toString(16));
console.log("\n=== G2 槽级扫描门（正反对照可行性）===");
const per={};
for(const e of E.filter(x=>x.t==="slot_read")){ const k=e.slot;
  const p=per[k]||(per[k]={n:0,b7:{},b5:{},hand:new Map(),dpos:0,route:0});
  p.n++; p.b7[(e.sc>>7)&1]=(p.b7[(e.sc>>7)&1]||0)+1; p.b5[(e.sc>>5)&1]=(p.b5[(e.sc>>5)&1]||0)+1; }
for(const e of E.filter(x=>x.t==="route_call")){ per[e.slot].route++;
  per[e.slot].hand.set(e.hand&0x7F,(per[e.slot].hand.get(e.hand&0x7F)||0)+1); if(M.has(e.hand&0x7F)){ if(e.d>0)per[e.slot].dpos++; } }
console.log(" 槽  采样  bit7{0/1}        bit5{0/1}      route  其中$43∈M  d>0");
for(const [k,p] of Object.entries(per).sort((a,b)=>a[0]-b[0])){
  const msum=[...p.hand.entries()].filter(([i])=>M.has(i)).reduce((a,[,n])=>a+n,0);
  console.log("  s"+k+"  "+String(p.n).padStart(4)+"  bit7{0:"+(p.b7[0]||0)+",1:"+(p.b7[1]||0)+"}"
    +"  bit5{0:"+(p.b5[0]||0)+",1:"+(p.b5[1]||0)+"}  "+String(p.route).padStart(4)
    +"  "+String(msum).padStart(5)+"  "+p.dpos); }
const reads=new Map();
for(const e of E.filter(x=>x.t==="slot_read")){ const k=e.slot+":"+(e.hand&0x7f)+":d"+e.d;
  const r=reads.get(k)||{n:0,gateOpen:0,gateShutBit7:0,gateShutBit5:0}; r.n++;
  if(((e.sc>>7)&1)===0) r.gateShutBit7++;
  else if(((e.sc>>5)&1)===1) r.gateShutBit5++; else r.gateOpen++;
  reads.set(k,r); }
const cA=[...reads.entries()].filter(([k,r])=>M.has(+k.split(":")[1])&&r.gateOpen>0&&r.gateShutBit7>0);
const cB=[...reads.entries()].filter(([k,r])=>M.has(+k.split(":")[1])&&r.gateOpen>0);
const cC=[...reads.entries()].filter(([k,r])=>M.has(+k.split(":")[1])&&r.gateShutBit7>0);
console.log("  对照键($43∈M 且 d 相同)="+cB.length+" 个键存在放行样本，"+cC.length+" 个键存在阻挡样本，"
  +"其中同键同时有放行与阻挡(可直接做正反对照)="+cA.length+" 个");
if(!cA.length) console.log("  ⇒ 本带内不存在『同 $43,x 同 d、仅扫描门不同』的自然正反样本：$003C,x 的 bit7"
  +" 在带内对同一(槽,选择子,d)从不翻转 ⇒ 扫描门的因果作用只能靠**干预实验**确立，观测证据到此为止。");
else for(const [k,r] of cA.slice(0,8)) console.log("   正反样本键 "+k+" 放行="+r.gateOpen+" 阻挡(bit7)="+r.gateShutBit7);
console.log("\n=== G3 三通道交叉 ===");
const rc=E.filter(e=>e.t==="route_call").length, sc=E.filter(e=>e.t==="scan").length;
console.log("  slot_read="+E.filter(e=>e.t==="slot_read").length+" = 7×scan 到达("+sc+")? "
  +(E.filter(e=>e.t==="slot_read").length===7*sc));
console.log("  route_call="+rc+"  scan 到达="+sc+"  链进入="+ent.length);
const rp=arg("--route",null);
if(rp&&fs.existsSync(rp)){
  const R=fs.readFileSync(rp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
  const k1=new Map(); for(const e of R.filter(x=>x.t==="route_call"||x.t==="route")) {
    const k=e.f+":"+e.slot; k1.set(k,(k1.get(k)||0)+1); }
  const k2=new Map(); for(const e of E.filter(x=>x.t==="route_call")) { const k=e.f+":"+e.slot;
    k2.set(k,(k2.get(k)||0)+1); }
  let a=0,b=0; for(const [k,n] of k1){ a+=n; if(!k2.has(k)) b++; }
  let c=0,d=0; for(const [k,n] of k2){ c+=n; if(!k1.has(k)) d++; }
  const K=R.filter(x=>x.t==="K");
  let kMatch=0;
  const needSrc=E.filter(x=>x.t==="route_call"&&M.has(x.hand&0x7F));
  const need=new Map(); for(const x of needSrc){ const k=x.f+":"+x.slot; need.set(k,(need.get(k)||0)+1); }
  const have=new Map(); for(const x of K){ const k=x.f+":"+x.slot; have.set(k,(have.get(k)||0)+1); }
  for(const [k,n] of need){ const m=Math.min(n,have.get(k)||0); kMatch+=m; }
  console.log("  route 通道(route5 的 route vs gate 的 route_call)：A="+a+"(缺 "+b+") B="+c+"(缺 "+d+")"
    +"\n  帧桶口径下 gate 的 M 内 route_call 中同帧同槽有 K 的="+kMatch
    +"（仅口径参照；权威配对是 motion_route2.js 的执行流顺序，帧桶会切链）");
}
