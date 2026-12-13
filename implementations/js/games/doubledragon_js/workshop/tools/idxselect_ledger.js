"use strict";
/* P5b58 索引选择账：路由索引字节 $43,x「谁写、写成哪一类、值从哪里来、写完有没有被读到」。
 * 只读 dd2-trace/v6 golden 的 rd＋rw 两条通道与 ROM 静态候选，不跑机器、不改任何已发表文件。
 * 分工：P5b57 对账「索引 → handler → 内核」；本批对账「写手 → 索引」。
 * 口径要点
 *   · $43..$49 的每一次字节变化都由 rw 通道（bus.write 钩子）记录 ⇒ 「同槽相邻两笔 rw 之间字节恒定」
 *     是可核对的：这段区间里任何派发读数必须逐字节等于前一笔 rw 的 post（C34）。
 *   · 每槽首笔 rw 之前的派发读数只能来自初始状态 ⇒ 它们必须逐字节相同（C35）。
 *     C34/C35 是 rw 通道完整性的两条腿：漏记写手要么让区间内 rd 失配，要么让前缀出现两种值。
 *     注意：交付带上 C35 的样本数＝0（每槽首笔事件都是 rw）⇒ C35 本批无证人，按 OBS 登记不判绿。
 *   · 位侧四分类 set/clr/swap/same 按 pre/post 的 bit7 判，逐站入账（C36 与钉档比）。
 *   · 值来源用 selector_static.feederOf 的静态候选，但**候选不算证据**：只有 CONST 单臂与
 *     SELF_OP(ORA/AND/EOR) 两类能逐笔预测，预测必须命中（C37）；其余登记为不可预测。
 *   · 含尾索引的写手集合（C38）、idx37 派发后的第一笔同槽 rw 归属（C39）、总量钉值（C40）与钉档比。
 * 输入保真证人 [W]（跑在任何变异之前，不符直接抛）：交付带 0 的三个已发表读数
 *   rw 500 笔（P5b54）、rd 2479 笔（P5b56/P5b57）、窗口 f>=3227 的四分类 233/231/6/6（P5b54）。
 * 用法: node tools/idxselect_ledger.js <v6 golden> [--label 名] [--from 帧]
 *       [--observe --pinout 档.json] [--pin 档.json] [--verbose] [--no-witness]
 *       [--mv-rdchg n] [--mv-prefixchg n] [--mv-bitflip n] [--mv-selfop n] [--mv-tailchg n]
 *       [--mv-idx37 n] [--mv-dropRw n]
 *       [--mv-bitflip-station ph$xxxx]  变异电池预期见文末「预期共红」表。*/
const fs=require("fs");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2), arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const hex2=(n)=>n.toString(16).padStart(2,"0");
const VALOPT=new Set(["--label","--from","--pin","--pinout","--mv-bitflip-station","--mv-rdchg","--mv-prefixchg","--mv-bitflip","--mv-selfop","--mv-tailchg","--mv-idx37","--mv-dropRw"]);
let file=null; for(let i=0;i<argv.length;i++){ if(argv[i].startsWith("--")){ if(VALOPT.has(argv[i]))i++; continue; } file=argv[i]; break; }
if(!file||!fs.existsSync(file)) throw new Error("用法: idxselect_ledger.js <v6 golden jsonl> [--label 名]");
const LABEL=arg("--label",file);
const FROM=NUM(arg("--from","3227"));
const FIRST=argv.includes("--observe");
const PININ=arg("--pin",null), PINOUT=arg("--pinout",null);
const PIN=PININ?JSON.parse(fs.readFileSync(PININ,"utf8")):null;
if(PININ&&!FIRST&&PIN.from!==FROM) throw new Error(`钉档口径不符：--pin 记的 from=${PIN.from}，本次 --from=${FROM}`);
const out=(s)=>console.log(s); const FAIL=[], OBS=[];
const KEYF=["mev","rd","we","rw"];
const RErw=/^I([0-6]):(ph\$[0-9a-f]{5}|na):([0-9a-f]{2})>([0-9a-f]{2})@([0-9]+)$/;
const RErd=/^R([0-6]):([0-9a-f]{2})@([0-9]+)$/;
let rows=fs.readFileSync(file,"utf8").trim().split("\n").map(l=>JSON.parse(l));
for(const r of rows) for(const k of KEYF) if(r[k]===undefined) throw new Error("不是 dd2-trace/v6 golden：f"+r.f+" 缺键 "+k);
if(!rows.some(r=>String(r.mev||"").split(";").some(t=>/@[0-9]+$/.test(t))))
  throw new Error("不是 v6：整份没有 @n 序号线（v5 及更早没有全局单调序号）");
const rw=[],rd=[];
for(const r of rows){
  for(const t of String(r.rw||"").split(";").filter(x=>x)){ const m=RErw.exec(t); if(!m) throw new Error("rw 解析失败: "+t);
    rw.push({f:r.f,slot:+m[1],w:m[2],pre:parseInt(m[3],16),post:parseInt(m[4],16),ord:+m[5]}); }
  for(const t of String(r.rd||"").split(";").filter(x=>x)){ const m=RErd.exec(t); if(!m) throw new Error("rd 解析失败: "+t);
    rd.push({f:r.f,slot:+m[1],v:parseInt(m[2],16),ord:+m[3]}); } }
if(!rw.length) throw new Error("rw 通道为空：无法做索引选择账");
/* ── [W] 输入保真证人（对已发表读数；在变异之前算，变异不能翻这个证词）── */
/* ★含尾判据必须看 kind：SS.motionTailOf(i) 对任何索引都返回对象（无尾时 kind==="none"），
   直接把它当布尔用会永真——首版因此把 C38／tailChoose 算成了「全部索引的写手映射」，
   并让 selfop／dropRw 的取样域被误判为空。含尾＝kind 为 kernel 或 tail9。
   ★判据的报错路径也要证人：C37 的未命中样本首版记在 o.pred.badEx，而站表建的是 o.badEx，
   四带 C37 全命中 ⇒ 这条路径从没跑过，直到 selfop 变异才暴露成
   TypeError: Cannot read properties of undefined（reading 'length'）。已统一并补打印。*/
const isTail=(i)=>{ const k=SS.motionTailOf(i).kind; return k==="kernel"||k==="tail9"; };
const clsOf=(pre,post)=>{ const b=(x)=>(x&0x80)?1:0;
  if(!b(pre)&&b(post)) return "set"; if(b(pre)&&!b(post)) return "clr"; return pre===post?"same":"swap"; };
if(!argv.includes("--no-witness")){
  const isPlay1=/trace_play1_v6\.jsonl$/.test(file);
  if(isPlay1){ if(rw.length!==500) throw new Error(`[W] rw 总数 ${rw.length} ≠ 已发表 500（P5b54）`);
    if(rd.length!==2479) throw new Error(`[W] rd 总数 ${rd.length} ≠ 已发表 2479（P5b56/P5b57）`);
    if(FROM===3227){ const w={}; let n=0;
      for(const r of rows) for(const t of String(r.rw||"").split(";").filter(x=>x)){ const m=RErw.exec(t); if(!m||r.f<3227)continue;
        w[clsOf(parseInt(m[3],16),parseInt(m[4],16))]=(w[clsOf(parseInt(m[3],16),parseInt(m[4],16))]||0)+1; n++; }
      const PUB={set:233,clr:231,same:6,swap:6};
      if(n!==476||Object.keys(PUB).some(k=>(w[k]||0)!==PUB[k]))
        throw new Error(`[W] 窗口 f>=3227 四分类 ${JSON.stringify(w)} n=${n} ≠ 已发表 {set:233,clr:231,same:6,swap:6} n=476（P5b54）`);
      out(`[W] 输入保真证人通过：rw 500（P5b54）／rd 2479（P5b56/P5b57）／窗口 f>=3227 四分类 ${JSON.stringify(w)} n=476 与 P5b54 逐数相同`); }
    else OBS.push("[W] 带 0 但 from≠3227：窗口四分类无已发表对照"); }
  else OBS.push("[W] 非交付带：四分类无已发表对照数，本次读数为新增"); }
/* ── 结构预计算（供变异取样用；变异不改 ord，也不改事件集合，dropRw 除外）── */
let evBySlot=[]; const rebuild=()=>{ evBySlot=[]; for(let s=0;s<7;s++) evBySlot.push([]);
  for(const e of rw) evBySlot[e.slot].push({kind:"w",e});
  for(const e of rd) evBySlot[e.slot].push({kind:"r",e});
  for(const a of evBySlot) a.sort((x,y)=>x.e.ord-y.e.ord); };
rebuild();
const isDead=(s,i)=>{ const a=evBySlot[s]; const nxtR=a.slice(i+1).find(x=>x.kind==="r"), nxtW=a.slice(i+1).find(x=>x.kind==="w");
  return !!(nxtW&&(!nxtR||nxtW.e.ord<nxtR.e.ord)); };
const deadIdxOf=(s)=>{ const a=evBySlot[s], r=[]; for(let i=0;i<a.length;i++) if(a[i].kind==="w"&&isDead(s,i)) r.push(i); return r; };
function predict(w,e){ const f=feederOf(w); if(!f) return null;
  if(f.kind==="SELF_OP"){ const op=f.self;
    if(op==="ORA") return {v:(e.pre|(f.imm===undefined?0x80:f.imm))&0xff,why:"SELF_OP ORA"+(f.imm===undefined?"":"#"+hex2(f.imm))};
    if(op==="AND") return {v:(e.pre&(f.imm===undefined?0x7f:f.imm))&0xff,why:"SELF_OP AND"+(f.imm===undefined?"":"#"+hex2(f.imm))};
    if(op==="EOR"&&f.imm!==undefined) return {v:(e.pre^f.imm)&0xff,why:"SELF_OP EOR#"+hex2(f.imm)};
    return null; }
  if(f.kind==="CONST"&&f.alts&&f.alts.length===1) return {v:f.alts[0]&0xff,why:"CONST 单臂 #"+hex2(f.alts[0])};
  return null; }
const hasRdAfter=(s,i)=>{ const a=evBySlot[s]; const nxtR=a.slice(i+1).find(x=>x.kind==="r"), nxtW=a.slice(i+1).find(x=>x.kind==="w");
  return !!(nxtR&&(!nxtW||nxtR.e.ord<nxtW.e.ord)); };
/* ── 静态：站 → 例程名／值来源候选／逐笔预测
 *    ★必须定义在变异注入之前：feederOf 是 const，predict 在变异取样时就要调用它。
 *      上一版把它放在变异之后 ⇒ bitflip／selfop 取样时
 *      ReferenceError: Cannot access 'feederOf' before initialization。── */
const phOf=(w)=>w==="na"?-1:parseInt(w.slice(3),16);
const nameOf=(w)=>{ const ph=phOf(w); if(ph<0)return w; const r=SS.routineAt(ph); return r?r.name:"未归属"; };
const fc=new Map(); const feederOf=(w)=>{ if(!fc.has(w)){ const ph=phOf(w); fc.set(w, ph<0?null:SS.feederOf(ph,"A")); } return fc.get(w); };
/* ── 变异注入
 *    ★写入纪律：变异必须落在 rw／rd 数组里的事件对象本体上。上一版写
 *      a[i].e={...e,post:...} 只换了 evBySlot wrapper 的引用，紧随的 rebuild() 又从
 *      rw／rd 重新生成 wrapper ⇒ 变异被整体丢弃，rdchg 表现为 FAIL=[]（假牙）。
 *      这是「注入域必须等于判据读取域」的第五种同错形态：两侧字面同名，中间隔了一次重建。
 *    ★取样纪律（每条牙只红自己那条判据）：
 *      rdchg   → C34 读 rd.v 与前一笔 rw.post；取首笔 rw 之后的 rd，翻 bit6，且新旧低 7 位
 *                都不等于 37（⇒ 不造 C39 的 idx37 派发）。C35 只读前缀 rd ⇒ 不受影响。
 *      bitflip → C36 读逐站类集合；只翻 pre 的 bit7（C34 不读 pre；低 7 位不动 ⇒ 不串
 *                C38／C40 的 choose／tailChoose），且取值来源不可预测的站（⇒ 不串 C37）。
 *      selfop  → C37 读逐笔预测；对 SELF_OP 站（预测值＝pre 的函数）翻 pre 的低 7 位某一位。
 *                翻 pre 不碰 post ⇒ C34 只比 rd.v 与 rw.post、C38 只按 post 低 7 位建表，都不读
 *                pre；再用类保持通式 clsOf(pre′,post)===clsOf(pre,post) 挡掉 C36。
 *                交付带上可预测站写的低 7 位全部是含尾索引，且没有「可预测＋写而不派」的样本，
 *                所以这条牙必然连带动 choose／chooseN（C40）＝共红是数据形状决定的，不隐瞒。
 *      tailchg → C38 读含尾索引→写手计数表；取写而不派＋原本不含尾＋类为 swap 的写，把 post
 *                低 7 位归零（idx0 含尾），同样先过类保持通式 ⇒ C36 静默、C34 静默。
 *                同样连带 C40 的 choose。
 *      dropRw  → C40 读 rwN／stations／dead／deadBy／predNo；取写而不派（⇒ 不串 C34）＋低 7 位
 *                不含运动尾（⇒ 不串 C38）＋该站该类还有别的样本（⇒ 类集合不变，不串 C36）。
 *      idx37   → C39 读低 7 位为 37 的派发读数及其后第一笔同槽 rw 的归属；把一笔非 37 的 rd
 *                改成 37（带 0 天然没有 idx37 样本 ⇒ 本牙只能在带 2 上跑，带 0 会因取样域不够抛）。
 *      prefixchg→C35 读首笔 rw 之前的 rd；交付带该样本数＝0 ⇒ 构造性空变异，守卫直接抛。
 *    ★预期共红（跑之前写死在电池里，不事后追认）：rdchg→{C34}；bitflip→{C36}；
 *      selfop→{C37,C40}；tailchg→{C38,C40}；dropRw→{C40}；idx37→{C34,C39}；prefixchg→抛。
 *      C40 是总量钉值档，任何改变 rw／rd 结构的变异都会动它，不声称对其他牙独立。── */
const BITFLIP_ST=arg("--mv-bitflip-station","ph$09fb3");
const mv={rdchg:NUM(arg("--mv-rdchg","0")),prefixchg:NUM(arg("--mv-prefixchg","0")),
  bitflip:NUM(arg("--mv-bitflip","0")),selfop:NUM(arg("--mv-selfop","0")),
  tailchg:NUM(arg("--mv-tailchg","0")),idx37:NUM(arg("--mv-idx37","0")),dropRw:NUM(arg("--mv-dropRw","0"))};
const used={rdchg:0,prefixchg:0,bitflip:0,selfop:0,tailchg:0,idx37:0,dropRw:0};
const clsCnt=new Map(); for(const e of rw){ const k=e.w+"|"+clsOf(e.pre,e.post); clsCnt.set(k,(clsCnt.get(k)||0)+1); }
const nopredCnt=new Map(); for(const e of rw) if(!predict(e.w,e)) nopredCnt.set(e.w,(nopredCnt.get(e.w)||0)+1);
if(mv.rdchg){ let n=0;
  outer0: for(let s=0;s<7;s++){ const a=evBySlot[s]; const iW=a.findIndex(x=>x.kind==="w"); if(iW<0)continue;
    for(let i=0;i<a.length;i++){ const e=a[i].e; if(a[i].kind!=="r"||i<iW)continue;
      if((e.v&0x7f)===37||(((e.v^0x40)&0xff)&0x7f)===37)continue;
      e.v=(e.v^0x40)&0xff; if(++n>=mv.rdchg)break outer0; } } used.rdchg=n; }
if(mv.prefixchg){ let n=0;
  outer1: for(let s=0;s<7;s++){ const a=evBySlot[s]; const iW=a.findIndex(x=>x.kind==="w");
    const pre=(iW<0?a:a.slice(0,iW)).filter(x=>x.kind==="r");
    if(pre.length<2)continue; pre[1].e.v=(pre[1].e.v^0x08)&0xff; if(++n>=mv.prefixchg)break outer1; } used.prefixchg=n; }
if(mv.bitflip){ let n=0;
  outer2: for(const e of rw){ if(e.w!==BITFLIP_ST)continue; if(predict(e.w,e))continue;
    e.pre=(e.pre^0x80)&0xff; if(++n>=mv.bitflip)break outer2; } used.bitflip=n; }
if(mv.selfop){ let n=0;                      // 翻 pre 的低 7 位（SELF_OP 的预测值是 pre 的函数）
  outer3: for(const e of rw){ const p=predict(e.w,e); if(!p)continue;
    const f=feederOf(e.w); if(!f||f.kind!=="SELF_OP")continue;
    if(clsOf((e.pre^1)&0xff,e.post)!==clsOf(e.pre,e.post))continue;   // 类保持 ⇒ C36 静默
    e.pre=(e.pre^1)&0xff; if(++n>=mv.selfop)break outer3; } used.selfop=n; }
if(mv.tailchg){ let n=0;                      // 造一笔新的含尾索引写入
  outer5: for(let s=0;s<7;s++) for(const i of deadIdxOf(s)){ const e=evBySlot[s][i].e;
    if(isTail(e.post&0x7f))continue;
    if(clsOf(e.pre,e.post&0x80)!==clsOf(e.pre,e.post))continue;       // 类保持 ⇒ C36 静默
    e.post=e.post&0x80; if(++n>=mv.tailchg)break outer5; } used.tailchg=n; }
if(mv.idx37){ let n=0;
  outer6: for(let s=0;s<7;s++){ const a=evBySlot[s]; const iW=a.findIndex(x=>x.kind==="w"); if(iW<0)continue;
    for(let i=0;i<a.length;i++){ const e=a[i].e; if(a[i].kind!=="r"||i<iW)continue;
      if((e.v&0x7f)===37)continue;
      const nx=a.slice(i+1).find(x=>x.kind==="w"); if(!nx)continue;   // 要有后续 rw 才能进 C39 的归属键
      e.v=0x25; if(++n>=mv.idx37)break outer6; } } used.idx37=n; }
if(mv.dropRw){ let n=0;
  outer4: for(let s=0;s<7;s++) for(const i of deadIdxOf(s)){ const e=evBySlot[s][i].e;
    if(isTail(e.post&0x7f))continue;
    if((clsCnt.get(e.w+"|"+clsOf(e.pre,e.post))||0)<2)continue;
    if((nopredCnt.get(e.w)||0)<2)continue;
    const k=rw.indexOf(e); if(k<0)continue; rw.splice(k,1); if(++n>=mv.dropRw)break outer4; } used.dropRw=n; }
for(const k of Object.keys(mv)) if(mv[k]&&used[k]!==mv[k]) throw new Error(`变异 ${k} 要求 ${mv[k]} 次，实际只注入 ${used[k]} 次＝取样域不够`);
rebuild();
/* ── C34 区间恒等 ── */
let c34=0,inRd=0; const c34ex=[];
for(let s=0;s<7;s++){ let last=null;
  for(const x of evBySlot[s]){ if(x.kind==="w"){ last=x.e; continue; } if(!last)continue; inRd++;
    if(x.e.v!==last.post){ c34++; if(c34ex.length<8) c34ex.push(`f${x.e.f}s${s} rd=${hex2(x.e.v)} 前一笔 rw ${last.w}:${hex2(last.pre)}>${hex2(last.post)}`); } } }
if(c34) FAIL.push(`C34(${c34})`);
/* ── C35 前缀唯一性（样本数＝0 时不判绿，按 OBS 登记无证人）── */
let c35=0,preTot=0; const preEx=[],prefixInfo=[];
for(let s=0;s<7;s++){ const a=evBySlot[s]; const iW=a.findIndex(x=>x.kind==="w");
  const pre=(iW<0?a:a.slice(0,iW)).filter(x=>x.kind==="r");
  const vals=new Set(pre.map(x=>hex2(x.e.v))); preTot+=pre.length;
  prefixInfo.push({slot:s,n:pre.length,vals:[...vals].sort().join(",")});
  if(vals.size>1){ c35++; if(preEx.length<6) preEx.push(`s${s} 前缀 ${pre.length} 笔出现 ${vals.size} 种值`); } }
if(c35) FAIL.push(`C35(${c35})`); else if(!preTot) OBS.push("C35 样本 0（每槽首笔事件都是 rw）⇒ 本批无前缀证人");
/* ── 逐站账 ── */
const st=new Map();
for(const e of rw){ const k=e.w; if(!st.has(k)) st.set(k,{n:0,cls:{set:0,clr:0,swap:0,same:0},posts:new Map(),
  idx:new Map(),pred:{ok:0,bad:0,nopred:0,badEx:[]}});
  const o=st.get(k); o.n++; o.cls[clsOf(e.pre,e.post)]++;
  o.posts.set(hex2(e.post),(o.posts.get(hex2(e.post))||0)+1);
  o.idx.set(e.post&0x7f,(o.idx.get(e.post&0x7f)||0)+1); }
const stCls={}; for(const [w,o] of st) stCls[w]=Object.entries(o.cls).filter(([,v])=>v).map(([k])=>k).sort().join("+");
/* ── C36 站类纯度（钉档登记每站允许出现的类）── */
let c36=0; const c36ex=[];
if(PIN&&PIN.stCls){ const all=new Set([...Object.keys(PIN.stCls),...Object.keys(stCls)]);
  for(const w of all){ const a=PIN.stCls[w]||"", b=stCls[w]||"";
    if(a===b)continue; c36++; if(c36ex.length<6) c36ex.push(`${w} 钉档[${a||"无"}] 本次[${b||"无"}]`); } }
if(c36) FAIL.push(`C36(${c36})`);
/* ── C37 值来源预测命中 ── */
let c37=0,predOk=0,predNo=0; const c37ex=[];
for(const e of rw){ const p=predict(e.w,e); const o=st.get(e.w);
  if(!p){ predNo++; o.pred.nopred++; continue; }
  if(((p.v^e.post)&0xff)===0){ predOk++; o.pred.ok++; }
  else { c37++; o.pred.bad++; if(o.pred.badEx.length<3) o.pred.badEx.push(`f${e.f}s${e.slot} ${hex2(e.pre)}>${hex2(e.post)} 预测 ${hex2(p.v)}`);
    if(c37ex.length<8) c37ex.push(`${e.w}(${nameOf(e.w)}) f${e.f}s${e.slot} ${hex2(e.pre)}>${hex2(e.post)} 预测 ${hex2(p.v)}（${p.why}）`); } }
if(c37) FAIL.push(`C37(${c37})`);
/* ── 写而不派 ── */
let dead=0; const deadBy=new Map();
for(let s=0;s<7;s++) for(const i of deadIdxOf(s)){ dead++; const w=evBySlot[s][i].e.w; deadBy.set(w,(deadBy.get(w)||0)+1); }
/* ── C39 idx37 后续归属 ── */
const r37=rd.filter(e=>(e.v&0x7f)===37); const follow37={};
for(const e of r37){ const a=evBySlot[e.slot]; const i=a.findIndex(x=>x.kind==="r"&&x.e===e);
  const nx=a.slice(i+1).find(x=>x.kind==="w");
  const k=(nx?nx.e.w:"无后续rw")+"→"+(nx?hex2(nx.e.post):"-")+"["+nameOf(nx?nx.e.w:"")+"]";
  follow37[k]=(follow37[k]||0)+1; }
let c39=0; const c39ex=[];
if(PIN&&PIN.follow37){ const keys=new Set([...Object.keys(PIN.follow37),...Object.keys(follow37)]);
  for(const k of keys) if((PIN.follow37[k]||0)!==(follow37[k]||0)){ c39++; if(c39ex.length<5) c39ex.push(`${k} 钉 ${PIN.follow37[k]||0} 本次 ${follow37[k]||0}`); } }
if(c39) FAIL.push(`C39(${c39})`); else if(!r37.length) OBS.push("C39 idx37 本带 0 笔 ⇒ 只作 OBS");
/* ── 选择事件 vs 位侧事件：低 7 位改变＝索引换人；否则索引本体不变（bit7 侧或等值回写）── */
let chooseN=0; const choose=new Map(), tailChoose={};
for(const e of rw){ const ch=((e.pre^e.post)&0x7f)!==0; if(!ch)continue; chooseN++;
  choose.set(e.w,(choose.get(e.w)||0)+1);
  if(isTail(e.post&0x7f)) ((tailChoose[e.post&0x7f]=tailChoose[e.post&0x7f]||{})[e.w]=(tailChoose[e.post&0x7f][e.w]||0)+1); }
/* ── C38 含尾索引写手集合（字节口径）＋ 含尾索引的选择事件集合（低 7 位口径）── */
const tailIdx={};
for(const [w,o] of st) for(const [i,n] of o.idx) if(isTail(i)){ (tailIdx[i]=tailIdx[i]||{})[w]=n; }
let c38=0; const c38ex=[];
if(PIN&&PIN.tailIdx){ const keys=new Set([...Object.keys(PIN.tailIdx),...Object.keys(tailIdx)]);
  for(const k of keys) if(JSON.stringify(PIN.tailIdx[k]||null)!==JSON.stringify(tailIdx[k]||null)){ c38++; if(c38ex.length<5) c38ex.push("idx"+k); } }
if(c38) FAIL.push(`C38(${c38})`);
/* ── 输出 ── */
out(`[${LABEL}] 帧=${rows.length} rw=${rw.length} rd=${rd.length} 写手站=${st.size} na=${st.has("na")?st.get("na").n:0}`);
out(`[C34 区间恒等] 有先行 rw 的 rd ${inRd} 笔，失配 ${c34}`+(c34ex.length?"\n    "+c34ex.join("\n    "):""));
out(`[C35 前缀唯一性] 前缀 rd ${preTot} 笔，值集合>1 的槽 ${c35}  明细 ${prefixInfo.map(p=>`s${p.slot}:${p.n}笔[${p.vals}]`).join(" ")}`+(preEx.length?"\n    "+preEx.join("\n    "):""));
out(`[C36 站类纯度] 站点 ${Object.keys(stCls).length} 个，与钉档不符 ${c36}`+(c36ex.length?"\n    "+c36ex.join("\n    "):""));
out(`[C37 值来源预测] 命中 ${predOk}，未命中 ${c37}，不可预测 ${predNo}`+(c37ex.length?"\n    "+c37ex.join("\n    "):""));
out(`[写而不派] ${dead} 笔`+(dead?"  "+[...deadBy.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"×"+v).join(" "):""));
out(`[C39 idx37] 派发 ${r37.length} 笔；后续第一笔同槽 rw：`+(Object.keys(follow37).length?Object.entries(follow37).sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"×"+v).join(" "):"（无）")+(c39ex.length?"\n    "+c39ex.join("\n    "):""));
out(`[C38 含尾索引写手集合] 索引 ${Object.keys(tailIdx).map(k=>+k).sort((a,b)=>a-b).join(",")}；与钉档不符 ${c38}`+(c38ex.length?"（"+c38ex.join(" ")+")":""));
out(`[选择事件] 低 7 位改变 ${chooseN} 笔（占 rw ${rw.length?Math.round(chooseN*100/rw.length):0}%），其余 ${rw.length-chooseN} 笔只动 bit7 或等值回写`);
out(`[含尾索引的选择事件] `+Object.keys(tailChoose).map(k=>+k).sort((a,b)=>a-b).map(i=>"idx"+i+"←"+Object.entries(tailChoose[i]).sort((a,b)=>b[1]-a[1]).map(([w,n])=>w+"×"+n).join(" ")).join(" ; "));
const wl=[...st.entries()].sort((a,b)=>b[1].n-a[1].n);
out(`[逐站账] 站 次数 类分布 值来源候选 预测 ok/bad/nopred 例程`);
for(const [w,o] of wl){ const f=feederOf(w)||{kind:"na"};
  out(`  ${w} n=${String(o.n).padStart(4)} ${Object.entries(o.cls).filter(([,v])=>v).map(([k,v])=>k+v).join("/")}  ${f.kind}${f.alts&&f.alts.length>1?"(多臂"+f.alts.length+"值)":""}  ${o.pred.ok}/${o.pred.bad}/${o.pred.nopred}  ${nameOf(w)}`);
  if(o.pred.bad) out("      ✗预测未命中样本 "+o.pred.badEx.join(" ; "));
  if(argv.includes("--verbose")) out(`      post ${[...o.posts.entries()].sort((a,b)=>b[1]-a[1]).map(([k,v])=>k+"×"+v).join(" ")}  def ${f.defText||""}`); }
/* ── 钉档 ── */
const clsTot={}; for(const [,o] of st) for(const [k,v] of Object.entries(o.cls)) if(v) clsTot[k]=(clsTot[k]||0)+v;
const pinout={label:LABEL,file:file,from:FROM,rwN:rw.length,rdN:rd.length,c34:c34,c35:c35,preTot:preTot,
  predOk:predOk,predNo:predNo,dead:dead,deadBy:Object.fromEntries(deadBy),prefix:prefixInfo,
  stCls:stCls,clsTot:clsTot,follow37:follow37,tailIdx:tailIdx,
  chooseN:chooseN,choose:Object.fromEntries(choose),tailChoose:tailChoose,
  stations:Object.fromEntries(wl.map(([w,o])=>[w,o.n]))};
if(PINOUT) fs.writeFileSync(PINOUT,JSON.stringify(pinout,null,1));
if(PIN){ let d=0; const dex=[],chk=(k,a,b)=>{ if(JSON.stringify(a)!==JSON.stringify(b)){ d++; dex.push(`${k}: 钉 ${JSON.stringify(b)} 本次 ${JSON.stringify(a)}`); } };
  chk("rwN",pinout.rwN,PIN.rwN); chk("rdN",pinout.rdN,PIN.rdN); chk("dead",pinout.dead,PIN.dead);
  chk("deadBy",pinout.deadBy,PIN.deadBy);
  chk("stations",pinout.stations,PIN.stations); chk("prefix",pinout.prefix,PIN.prefix);
  chk("predNo",pinout.predNo,PIN.predNo);   // 只钉覆盖率：predOk 由 C37 独占，避免 selfop 串红
  chk("chooseN",pinout.chooseN,PIN.chooseN); chk("choose",pinout.choose,PIN.choose);
  chk("tailChoose",pinout.tailChoose,PIN.tailChoose);
  if(d){ FAIL.push(`C40钉值(${d})`); out(dex.slice(0,10).join("\n")); } }
if(OBS.length) out("[OBS] "+OBS.join(" | "));
out(`FAIL=${JSON.stringify(FAIL)}`);
process.exit(FAIL.length?1:0);
