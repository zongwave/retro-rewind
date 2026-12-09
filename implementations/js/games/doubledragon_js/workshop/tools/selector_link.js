"use strict";
/* P5b15 选择子写入→路由的**行为学**配对（纯离带，读 P5b14 的事件流，零规则落地）。
 * P5b14 用"影子字节链"证明 STA $45,X(X=0/1) 与 STA $43,X(X=2/3) 写的是同一批**字节**，
 * 但那只是地址算术。这里换行为判据：一次选择子写入之后，**下一个把这个字节当 handler 索引读出去的事件**
 * 读到的值，是否等于写入值？
 *   判据两个（各自独立，别混）：enter(ph$80ad，h=整字节 m[$43+slot]) 比整字节；
 *                              route(ph$80b7，h=低7位) 比低 7 位。
 *   预设成立 ⇒ 这条写被环1 的"槽＝落点地址−$43"消费，与写手的 X 无关。
 * 反事实对照：同一批 STA $45,X 写入若按"槽=写手指令 X"去预测，命中应塌掉。
 * 事件顺序一律用**流下标**（事件里没有 seq 字段；用不存在的字段比较会静默退化成"永远找不到"）。
 * 用法: node tools/selector_link.js /tmp/sl.jsonl */
const fs=require("fs");
const SRC=process.argv[2]||"/tmp/sl.jsonl";
const L=fs.readFileSync(SRC,"utf8").trim().split("\n").map(JSON.parse);
const pad=(s,n)=>String(s).padEnd(n," ");
const isSel=(e)=>e.addr>=0x43&&e.addr<=0x49;
/* 每个槽按流下标排序的两条读取流 */
const readers={enter:[],route:[]};
L.forEach((e,i)=>{ if(e.t==="enter"||e.t==="route"){ (readers[e.t][e.s]=readers[e.t][e.s]||[]).push([i,e]); } });
readers.enter.forEach(a=>a.sort((x,y)=>x[0]-y[0])); readers.route.forEach(a=>a.sort((x,y)=>x[0]-y[0]));
const nextRead=(kind,slot,after)=>{ const a=readers[kind][slot]||[]; for(const [i,e] of a) if(i>after) return e; return null; };
const W=L.map((e,i)=>[e,i]).filter(([e])=>e.t==="W"&&isSel(e));
/* 判据方向必须是**读驱动**：对每次"把该字节当 handler 索引读出去"的事件，取它之前**最近一次**对该字节的
 * 写入（若中途还有别的写入，那本条读就不属于更早那条写）。写成写驱动会把"被后一次写覆盖"误算成反例。 */
const lastW=new Map();
const R={};   // 分组统计
const bump=(k)=>{ if(!R[k]) R[k]={n:0,ok:0,bad:0,badEx:[],gaps:{}}; return R[k]; };
const alt={n:0,ok:0,bad:0,coincide:[]};
let superseded=0, writes=0, links=0, noWrite=0;
/* 覆盖位只在下一次"把该字节当索引读出"时清零：pending 期间又出现写入＝真正的"读前被后一次写覆盖"。
 * 首版拿"该字节是否已有写入记录"判定，那等于只数了窗口起点之后的写，473/476 是假数。 */
const pend=new Map();
L.forEach((e,i)=>{
  if(e.t==="W"){ if(isSel(e)){ if(pend.get(e.addr)) superseded++; pend.set(e.addr,1); lastW.set(e.addr,[i,e]); writes++; } return; }
  if(e.t!=="enter"&&e.t!=="route") return;
  pend.delete(0x43+e.s);
  const lw=lastW.get(0x43+e.s); if(!lw){ noWrite++; return; }
  links++;
  const [wi,w]=lw;
  const want=e.t==="enter"?w.post:(w.post&0x7f);
  const g=bump(w.txt+" × "+e.t+" × 槽"+e.s); g.n++; g.gaps[e.lap-w.lap]=(g.gaps[e.lap-w.lap]||0)+1;
  if(e.h===want) g.ok++; else { g.bad++; if(g.badEx.length<3) g.badEx.push("f"+w.f+" 写"+w.post.toString(16)+"→f"+e.f+" 读到"+e.h.toString(16)); }
  if(w.txt==="STA $45,X"){ alt.n++;
    // 反事实：若"写手的 X 就是槽号"，则这次写应被槽 X 的读消费；看槽 X 最近一次读到的值是否等于它
    const rdX=(readers[e.t][w.x]||[]).filter(([j])=>j>wi).map(([,x])=>x)[0];
    if(rdX&&rdX.h===want) alt.ok++; else if(rdX) alt.bad++;
    if(rdX&&rdX.h===want&&alt.coincide.length<5) alt.coincide.push("f"+e.f+" X="+w.x+" 值"+w.post.toString(16)); }
});
console.log("# P5b15 选择子写入→路由 行为学配对　源="+SRC+"　选择子写入(含 RMW 总线写)="+writes
  +"　其中读前被后一次写覆盖="+superseded+" 次　无前置写入的读="+noWrite+" 次（窗口起点前写入所致）");
console.log("## [M1] 读驱动：每次把选择子字节当 handler 索引读出时，读到的值 == 该字节最近一次写入的值？");
const agg={};
for(const [k,g] of Object.entries(R)){
  const kk=k.replace(/ × 槽\d+$/,""); agg[kk]=agg[kk]||{n:0,ok:0,bad:0,badEx:[]};
  agg[kk].n+=g.n; agg[kk].ok+=g.ok; agg[kk].bad+=g.bad;
  if(agg[kk].badEx.length<3) agg[kk].badEx.push(...g.badEx.slice(0,3-agg[kk].badEx.length));
}
for(const [k,g] of Object.entries(agg).sort((a,b)=>b[1].n-a[1].n))
  console.log("  "+pad(k,30)+" n="+pad(g.n,5)+"命中="+pad(g.ok,5)+"反例="+pad(g.bad,4)+(g.badEx.length?"  例:"+g.badEx.join(" ; "):""));
let T={n:0,ok:0,bad:0};
for(const g of Object.values(R)){ T.n+=g.n; T.ok+=g.ok; T.bad+=g.bad; }
console.log("  合计 n="+T.n+" 命中="+T.ok+" 反例="+T.bad+"　命中率="+(100*T.ok/T.n).toFixed(2)+"%"
    +"　　写→读链路(按字节×读事件去重前)="+links);
console.log("## [M1b] 按槽展开（看「哪些槽的选择子由哪条形态写入供给」）");
for(const [k,g] of Object.entries(R).sort()) console.log("  "+pad(k,30)+" n="+pad(g.n,5)+"命中="+pad(g.ok,5)+"反例="+pad(g.bad,4)
  +"  读与写的 tick 间隔分布="+Object.entries(g.gaps).sort((a,b)=>a[0]-b[0]).slice(0,4).map(([v,c])=>v+"tick×"+c).join(" "));
console.log("## [M1c] 写驱动复核：每次写入之后**下一次**读该字节是否读到写入值；若读之前又被后一次写覆盖则记「不可判」而非反例");
{
 const readsByAddr=new Map(), wsByAddr=new Map();
 const push=(m,k,v)=>{ let a=m.get(k); if(!a){ a=[]; m.set(k,a); } a.push(v); };
 L.forEach((e,i)=>{ if(e.t==="enter"||e.t==="route") push(readsByAddr,0x43+e.s,[i,e]);
                    else if(e.t==="W"&&isSel(e)) push(wsByAddr,e.addr,[i,e]); });
 for(const a of readsByAddr.values()) a.sort((x,y)=>x[0]-y[0]);
 const S={};
 const bump2=(k)=>{ if(!S[k]) S[k]={n:0,ok:0,bad:0,sup:0,nord:0,badEx:[]}; return S[k]; };
 for(const [a,rs] of readsByAddr){ rs.sort((x,y)=>x[0]-y[0]); }
 L.forEach((e,i)=>{
   if(e.t!=="W"||!isSel(e)) return;
   const rs=readsByAddr.get(e.addr)||[];
   const nx=rs.find(([j])=>j>i);
   const g=bump2(e.txt); g.n++;
   if(!nx){ g.nord++; return; }
   // 本次写与下一次读之间是否还有别的写入（同地址写入流已排序，二分取下一条）
   const ws=wsByAddr.get(e.addr)||[];
   let lo=0, hi=ws.length; while(lo<hi){ const m=(lo+hi)>>1; if(ws[m][0]<=i) lo=m+1; else hi=m; }
   const over=lo<ws.length && ws[lo][0]<nx[0];
   if(over){ g.sup++; return; }
   const want=nx[1].t==="enter"?e.post:(e.post&0x7f);
   if(nx[1].h===want) g.ok++; else { g.bad++; if(g.badEx.length<3) g.badEx.push("f"+e.f+" 写"+e.post.toString(16)+"→f"+nx[1].f+" 读到"+nx[1].h.toString(16)); }
 });
 let U={n:0,ok:0,bad:0,sup:0,nord:0};
 for(const [k,g] of Object.entries(S).sort((a,b)=>b[1].n-a[1].n)){
   for(const f of ["n","ok","bad","sup","nord"]) U[f]+=g[f];
   console.log("  "+pad(k,30)+" n="+pad(g.n,5)+"命中="+pad(g.ok,5)+"反例="+pad(g.bad,4)+"读前被覆盖(不可判)="+pad(g.sup,5)+"其后无读="+pad(g.nord,5)+(g.badEx.length?"  例:"+g.badEx.join(" ; "):""));
 }
 console.log("  合计 n="+U.n+" 命中="+U.ok+" 反例="+U.bad+" 不可判="+U.sup+" 无后续读="+U.nord
   +"　⇒ 写驱动在**剔除读前覆盖**后也应当反例为 0；若仍有反例，说明存在既非读前覆盖也非窗口起点的第三种口径问题");
}
console.log("## [M2] 反事实：STA $45,X 按「槽=写手指令 X」预测（正确假设＝槽 X+2＝落点地址−$43）");
console.log("  样本="+alt.n+" 槽 X 读到该值="+alt.ok+" 槽 X 读到别的值="+alt.bad
  +"　⇒ 若 [M1] 全命中而这里塌掉，则「写手的 X 不是槽号、落点地址才是」在**行为层**同样成立"
  +(alt.coincide.length?"  （巧合命中的例:"+alt.coincide.join(" ; ")+"）":""));
