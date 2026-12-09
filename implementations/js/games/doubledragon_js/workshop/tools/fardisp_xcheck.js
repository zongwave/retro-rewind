"use strict";
/* P5b26 交叉对拍：本批 fardisp.js 的 jsonl 与 P5b25 paramleg.js 的 jsonl 在**同一帧窗**内逐事件对拍。
 * 只比三件已发表口径：路由（本批 [N] vs paramleg [S]）、运动内核入口（[K] vs [K]，含 θ/d 与槽号）、
 * $0316 写（本批总线级 vs paramleg [W]，本批侧先折叠 RMW 再比）。
 * 用法: node tools/fardisp_xcheck.js <fardisp.jsonl> <paramleg.jsonl> [帧下界 帧上界(含)] */
const fs=require("fs");
const a=process.argv.slice(2);
if(a.length<2){ console.error("用法: node tools/fardisp_xcheck.js <fardisp.jsonl> <paramleg.jsonl> [lo hi]"); process.exit(1); }
const rd=(f)=>fs.readFileSync(f,"utf8").trim().split("\n").map((x)=>JSON.parse(x));
const A=rd(a[0]),B=rd(a[1]);
const LO=a.length>3?+a[2]:-1, HI=a.length>3?+a[3]:Infinity;
const inw=(x)=>x.f>=LO&&x.f<=HI;
const pick=(L,t)=>L.filter((x)=>x.t===t&&inw(x));
const key=(x)=>JSON.stringify(x);
function ms(L){ const m=new Map(); for(const x of L) m.set(key(x),(m.get(key(x))||0)+1); return m; }
function cmp(na,nb,la,lb){ const ma=ms(la),mb=ms(lb);
  let onlyA=0,onlyB=0; for(const [k,v] of ma) onlyA+=v-(mb.get(k)||0); for(const [k,v] of mb) onlyB+=v-(ma.get(k)||0);
  console.log("  "+na+"="+la.length+"  "+nb+"="+lb.length+"  多重集只在本批="+onlyA+"  只在对照批="+onlyB+
    (onlyA===0&&onlyB===0?"  ⇒ 恒等":""));
  const bad=[...ma.entries()].filter(([k,v])=>(mb.get(k)||0)!==v).slice(0,3);
  if(bad.length) console.log("    样例："+bad.map(([k,v])=>v+"× "+k.slice(0,150)).join("\n      ")); }
console.log("# 交叉对拍  本批="+a[0]+"  对照="+a[1]+"  帧窗=["+LO+","+(HI===Infinity?"带尾":HI)+"]");
{ const na=pick(A,"N"),nb=pick(B,"S");
  console.log("  路由：本批 [N] 字段槽号＝ring 的 Y；paramleg [S] 同一次路由的槽号/选择子/距离三字段是否一致：");
  const ka=na.map((x)=>x.f+":"+x.slot+":"+x.v43+":"+x.v316), kb=nb.map((x)=>x.f+":"+x.slot+":"+x.v43+":"+x.v316);
  const ca=ka.reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{}), cb=kb.reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{});
  let d1=0,d2=0; for(const k in ca) d1+=ca[k]-(cb[k]||0); for(const k in cb) d2+=cb[k]-(ca[k]||0);
  console.log("    [N]="+ka.length+"  [S]="+kb.length+"  (帧,槽,$43,$0316) 四元组多重集 只在本批="+d1+" 只在对照="+d2); }
{ const ka=pick(A,"K"),kb=pick(B,"K");
  /* 键用 ic（cpu.onEnd 指令计数）而不是 θ：本批采集器的 [K] 没采 $030F（θ），
   * 量具换代后不能凭记忆补字段；ic 相同＝同一次执行，比 θ 相等更强。 */
  const f=(x)=>x.ic+":"+x.slot+":"+x.d;
  const ca=ka.map(f).reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{}), cb=kb.map(f).reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{});
  let d1=0,d2=0; for(const k in ca) d1+=ca[k]-(cb[k]||0); for(const k in cb) d2+=cb[k]-(ca[k]||0);
  console.log("  内核 [K]="+ka.length+" vs "+kb.length+"  (ic,槽,d) 多重集 只在本批="+d1+" 只在对照="+d2+
    "  本批 d>0="+ka.filter((x)=>!x.zero).length+"  对照 d>0="+kb.filter((x)=>x.d>0).length); }
{ const wa=pick(A,"W"), wb=pick(B,"W");
  /* 两边都用**总线级未折叠**口径：P5b25 的 [W] 就是总线级（RMW 一次执行＝两条总线写，
   * 它自己也是 434 总线写＝217 次执行）。折叠只用于归因计数，跨量具对拍必须还原成同一口径。 */
  console.log("  $0316（总线级未折叠）：本批="+wa.length+"  对照="+wb.length);
  const f=(x)=>x.f+":"+x.slot+":"+x.v;
  const ca=wa.map(f).reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{}), cb=wb.map(f).reduce((m,v)=>(m[v]=(m[v]||0)+1,m),{});
  let d1=0,d2=0; for(const k in ca) d1+=ca[k]-(cb[k]||0); for(const k in cb) d2+=cb[k]-(ca[k]||0);
  console.log("    (帧,槽,写后值) 多重集 只在本批="+d1+" 只在对照="+d2+
    "（帧窗必须两边一致：本批写面从 frame 0 起记，不带帧窗参数会把开机带算进来）"); }
console.log("\n（本工具只读 jsonl，不改任何状态；零规则落地）");
