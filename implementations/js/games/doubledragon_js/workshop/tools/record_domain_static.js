"use strict";
/* P5c6 记录域静态展开：$B4D2 组基表 → 组内行指针数组 → 8 字节记录行池。
 * 纯取证，零规则落地：不命名 R-*、不连 Game::tick()、不改 Rust、不动 golden／v3 契约／idiom
 * （idiom 头注差异只登记不改文件）。
 *
 * 为什么是这条：P5b36 [V4] 给出装载公式的**形状**
 *   $29:$2A ＝ *($B4D2[$00BF[$1B]×2])        组基
 *   $2B:$2C ＝ *($29:$2A + 2×$00C7[$1B])     行指针（第二次间接）
 *   rec0..rec7 ＝ ($2B:$2C)[0..7]            八字节记录
 * 但三个对象（组基表指向什么／组是什么／行是什么）从未展开；P5c5 又证明了
 * $00BF 与 $00C7 低 7 位「只在装载期被写、实战期稳定」⇒ 本批可以正面问「展开后是什么」。
 *
 * 口径提醒（与 P5c5 [E1] 同源）：装载例程**没有任何边界检查**，$00C7 低 7 位可到 127
 * ⇒ 静态必须同时给出「越出本组会读到什么」，否则「组长度」会被当成机器强制的边界。
 *
 * [S1] 组基表本体：表长候选、项 0..29 与项 ≥30 的落点分类、组基唯一性
 * [S2] 逐组展开：跨度／项数／null 项／引用到的行集合／行落点是否全在行池
 * [S3] 行池：地址范围、非对齐分布、被引用度直方图、$7F 半段哨兵统计、尾部填充
 * [S4] 记录域与已证代码 spans 的重叠检查（记录域是否纯数据）
 * [S5] 调用站点与返回进位极性（静态字节直证：空记录 SEC／装载 CLC）
 * [S6] 越界索引风险表：每组「$00C7 超出本组项数后读到哪里」
 * 用法: node tools/record_domain_static.js
 */
const SS=require("./selector_static.js");
const P=SS.P;
const hex=(n,w)=>String(n.toString(16)).padStart(w,"0");
const hex5=(n)=>"ph$"+hex(n,5);
const L=(s)=>{ if(s===undefined) console.log(""); else console.log(s); };
/* 逻辑址 → phys：本例程族在 $A000..$BFFF 窗口（phys 与该段逻辑址数值相同，见 p2log） */
const log2phys=(Lg)=>{ if(Lg>=0xA000&&Lg<=0xBFFF) return Lg;
  if(Lg>=0x8000&&Lg<=0x9FFF) return 0x08000+(Lg-0x8000); return null; };
const rd=(ph)=>{ if(ph<0||ph>=P.length) return null; return P[ph]; };
const word=(Lg)=>{ const ph=log2phys(Lg); if(ph===null) return null;
  const a=rd(ph),b=rd(ph+1); if(a===null||b===null) return null; return a|(b<<8); };

const TAB=0xB4D2;                 /* $B4D2 组基表（$B4D0/$B4D1 是 SEC/RTS 尾巴，不是表项）*/
const NSLOT=7;

/* —— [S5] 先钉调用站点与返回极性，后面所有动态层都靠它 —— */
L("== [S5] 调用站点与返回进位极性 ==");
const jsrSites=[];
for(let ph=0;ph+2<P.length;ph++){
  const b=ph>>13,o=ph&0x1FFF;
  const log=((b&1)?0xA000:0x8000)+o;
  if(log+2>0xBFFF) continue;
  if(rd(ph)!==0x20) continue;
  const t=rd(ph+1)|(rd(ph+2)<<8);
  if(t===0xB3D8||t===0xB40C){
    const r=SS.routineAt(ph); let own="-"; if(r) own=r.name;
    jsrSites.push({t,ph,after:ph+3,own});
  }
}
for(const s of jsrSites){
  const d=SS.dec(s.after); let t="-"; if(d) t=String(d.text||d.mn).trim();
  L(`  jsr $${hex(s.t,4)} @ ${hex5(s.ph)} [${s.own}]  返回后首条指令 ${hex5(s.after)}: ${t}`);
}
const nB40C=jsrSites.filter(x=>x.t===0xB40C).length;
L(`  ⇒ jsr $B3D8 ${jsrSites.filter(x=>x.t===0xB3D8).length} 站；jsr $B40C ${nB40C} 站` +
  `（record8 装载段只能由 $B40B 落穿进入）`);
const tail=[rd(0x0b4cf),rd(0x0b4d0),rd(0x0b4d1)];
L(`  出口字节：ph$0b4cf=${hex(tail[0],2)} ph$0b4d0=${hex(tail[1],2)}(SEC) ph$0b4d1=${hex(tail[2],2)}(RTS)` +
  ` ⇒ 空记录走 JMP $B4D0 → C=1；正常装载走 CLC → C=0（与谓词 $B394 的极性相反）`);

/* —— [S1] 组基表：表长不是假设，是「唯一自洽布局」的搜索结果 —— */
L("\n== [S1] 组基表 $B4D2：表长由布局自洽性反推（不是假设）==");
const NTABMAX=128;                 /* $00BF 单字节且 ×2 索引 ⇒ 128 项是硬上界 */
const tab=[]; for(let i=0;i<NTABMAX;i++) tab.push(word(TAB+i*2));
/* 行池尾＝行区之后那段两字节重复填充的起点（与表长无关，先独立定出来当上界）*/
function fillerEnd(from){ let ph=log2phys(from); const a=rd(ph),b=rd(ph+1); let n=0;
  while(ph+1<P.length&&rd(ph)===a&&rd(ph+1)===b&&n<0x800){ n+=2; ph+=2; }
  return {end:from+n,pat:[a,b],run:n}; }
function layoutFor(N){
  const items=tab.slice(0,N);
  const bad=items.filter(v=>v===null||v===0).length; if(bad) return null;
  const tabEnd=TAB+2*N;
  if(items.some(v=>v<tabEnd)) return null;                 /* P1 表盖住自己的数据 */
  const bases=[...new Set(items)].sort((a,b)=>a-b);
  if(bases[0]!==tabEnd) return null;                       /* P2 表尾与首个组基之间有空隙 */
  const lastTop=bases[bases.length-1];
  let rowLo=null;
  for(let k=0;k<bases.length;k++){
    const b=bases[k], top=(k+1<bases.length)?bases[k+1]:null;
    if(top===null) continue;
    if((top-b)%2!==0) return null;                         /* P3 段长必须是 2 的倍数 */
    for(let q=b;q<top;q+=2){ const v=word(q); if(v===0) continue;
      if(v===null) return null;
      if(rowLo===null||v<rowLo) rowLo=v; } }
  if(rowLo===null) return null;
  if(rowLo<=lastTop) return null;                          /* P4 最后一个组数组必须存在于行区之前 */
  if((rowLo-lastTop)%2!==0) return null;
  for(let k=0;k<bases.length;k++){
    const b=bases[k], top=(k+1<bases.length)?bases[k+1]:rowLo;
    for(let q=b;q<top;q+=2){ const v=word(q); if(v!==0&&v!==null&&v<rowLo) return null; } }
  return {N,tabEnd,bases,rowLo}; }
const okN=[]; for(let N=1;N<=NTABMAX;N++){ const r=layoutFor(N); if(r) okN.push(r); }
L(`  候选表长 N=1..${NTABMAX} 中同时满足「表不压自身数据／表尾与首个组基无空隙／段长为偶数` +
  `／最后一个组数组排在行区之前／行指针不回头落进组数组区」的 N ＝ [${okN.map(r=>r.N).join(",")}]`);
if(okN.length!==1){ L("  ★ 表长不唯一 ⇒ 本批不得把表长当已证事实"); process.exit(1); }
const LO=okN[0];
const N=LO.N, TABEND=LO.tabEnd, POOL=LO.rowLo;
L(`  ⇒ 表长＝${N} 项（$00BF ∈ [0,${N-1}]），表区 [${hex(TAB,4)}..${hex(TABEND,4)})，` +
  `组数组区起于 ${hex(TABEND,4)}（＝表尾，无空隙）`);
const NVALID=N;
L(`  组数组区 [${hex(TABEND,4)}..${hex(POOL,4)}) 尾接行池 ${hex(POOL,4)}` +
  `（最后一个组基 ${hex(LO.bases[LO.bases.length-1],4)} 的数组恰好排到行池首）`);
const groupsByBase=new Map();
for(let i=0;i<NVALID;i++){ const b=tab[i]; if(!groupsByBase.has(b)) groupsByBase.set(b,[]); groupsByBase.get(b).push(i); }
L(`  有效项 ${NVALID} 个，唯一组基 ${groupsByBase.size} 个 ⇒ 组基被共享：`);
for(const [b,list] of [...groupsByBase.entries()].sort((x,y)=>x[0]-y[0]))
  L(`    ${hex(b,4)} ← $00BF=[${list.join(",")}]${list.length>1?"  ★共享 "+list.length+" 个":""}`);
L(`  表外项（$00BF ≥ ${NVALID}）的落点分类：零 ${tab.slice(NVALID).filter(x=>x===0).length} 项／` +
  `落进组数组区 ${tab.slice(NVALID).filter(x=>x>=TABEND&&x<POOL).length} 项／` +
  `落进行池及更高 ${tab.slice(NVALID).filter(x=>x>=POOL).length} 项` +
  ` ⇒ 越界读拿到的是「行指针数组里的字节」，不是组基`);
L(`  一致性观察（本批不裁因果）：$00BF=${hex(NVALID,2)} 已经越界，而谓词 f5 唯一的拒绝值正是 $${hex(NVALID,2)}`);

/* —— [S2] 逐组展开 —— */
L("\n== [S2] 逐组展开（组长度＝相邻组基地址差；组按地址排序）==");
const bases=LO.bases;
const groups=[];
for(let i=0;i<bases.length;i++){
  const b=bases[i];
  const next=(i+1<bases.length)?bases[i+1]:POOL;
  const span=next-b;
  const items=span>>1;
  const rows=[]; const nulls=[];
  for(let k=0;k<items;k++){ const v=word(b+k*2); if(v===null){ nulls.push(k); continue; }
    if(v===0) nulls.push(k); else rows.push({idx:k,v}); }
  groups.push({b,span,items,rows,nulls,owners:groupsByBase.get(b)});
}
L("  组基      跨度  项数  null项                引用行(去重)                        行落点检查");
let allRows=new Map();
for(const g of groups){
  const uniq=new Map();
  for(const r of g.rows){ if(!uniq.has(r.v)) uniq.set(r.v,[]); uniq.get(r.v).push(r.idx); }
  const outOfPool=g.rows.filter(r=>r.v<POOL||r.v+8>0xC000);
  for(const [v,lst] of uniq) allRows.set(v,(allRows.get(v)||0)+lst.length);
  L(`  ${hex(g.b,4)}  ${String(g.span).padStart(4)}  ${String(g.items).padStart(4)}  ` +
    `${(g.nulls.length?g.nulls.join("/"):"-").padEnd(20)}  ${String(uniq.size).padStart(3)} 唯一  ` +
    `越出行池 ${outOfPool.length}`);
}
const oddSpan=groups.filter(g=>g.span%2!==0);
L(`  跨度奇偶：全部 ${groups.length} 组中奇数跨度 ${oddSpan.length} 组` +
  ` ⇒ ${oddSpan.length===0?"跨度全为偶数，与 2 字节项网格自相一致（布局证据）":"存在奇数跨度，布局推断需修正"}`);

/* —— [S3] 行池 —— */
L("\n== [S3] 行池（被引用行窗的并集）==");
const rowAddrs=[...allRows.keys()].sort((a,b)=>a-b);
const poolLo=rowAddrs[0], poolHi=Math.max(...rowAddrs)+8;
L(`  被引用行 ${rowAddrs.length} 个；窗覆盖 [${hex(poolLo,4)}..${hex(poolHi,4)}) ＝ ${poolHi-poolLo} B`);
const mod8=new Map(); for(const r of rowAddrs){ const k=r%8; mod8.set(k,(mod8.get(k)||0)+1); }
L("  行地址 mod 8 分布："+[...mod8.keys()].sort((a,b)=>a-b).map(k=>k+":"+mod8.get(k)).join(" ") +
  " ⇒ 行窗不是固定网格，是同一字节流上的任意偏移窗口");
const deg=new Map(); for(const [,c] of allRows) deg.set(c,(deg.get(c)||0)+1);
L("  被引用度直方图（被多少组×索引引用 → 多少个这样的行）："+
  [...deg.keys()].sort((a,b)=>a-b).map(k=>k+"次:"+deg.get(k)+"行").join(" "));
let s0=0,s4=0,sBoth=0;
for(const r of rowAddrs){ const lo=rd(log2phys(r)), hi=rd(log2phys(r+4));
  if(lo===0x7F) s0++; if(hi===0x7F) s4++; if(lo===0x7F&&hi===0x7F) sBoth++; }
L(`  半段哨兵：rec0==$7F ${s0} 行；rec4==$7F ${s4} 行；两者同置 ${sBoth} 行` +
  `（其余 ${rowAddrs.length-s0-s4+sBoth} 行两半段都装载）`);
L(`  八列字节直方图（列:最常见的三个值）：`);
for(let c=0;c<8;c++){ const h=new Map();
  for(const r of rowAddrs){ const v=rd(log2phys(r+c)); if(v===null) continue; h.set(v,(h.get(v)||0)+1); }
  const keys=[...h.keys()];
  const top=[...h.entries()].sort((a,b)=>b[1]-a[1]).slice(0,3).map(e=>"$"+hex(e[0],2)+"×"+e[1]);
  const rng="min$"+hex(Math.min(...keys),2)+" max$"+hex(Math.max(...keys),2);
  L("    rec"+c+"  "+rng.padEnd(16)+" 值域 "+keys.length+" 种  最常见 "+top.join(" "));
}
/* 行池尾部填充（独立可判：连续两字节重复段）*/
const fil=fillerEnd(poolHi);
L(`  行池尾 ${hex(poolHi,4)} 起是 ${hex(fil.pat[0],2)} ${hex(fil.pat[1],2)} 的两字节重复填充，` +
  `连续 ${fil.run} B（检测上限 0x800）⇒ 行区有明确终点`);
L(`  行区按「最后一个被引用行窗」算 ${poolHi-poolLo} B；按填充起点算 ${fil.end-poolLo} B` +
  `（两者之差 ${fil.end-poolHi} B 是未被引用的尾部字节）`);

/* —— [S4] 与已证 spans 的重叠 —— */
L("\n== [S4] 记录域是否与已证代码 spans 重叠 ==");
/* 本窗内 phys 与 log 数值相同 ⇒ 直接与已证 spans（phys）比较 */
const dataRoutines=new Set(["pair_table_ptr_gate","record8_load_recenter"]);
function spanHits(lo,hi){ const out=[],code=[];
  for(const r of SS.routines) for(const sp of r.spans){
    if(lo<sp[1]&&hi>sp[0]){ const nm=r.name;
      out.push(nm+"["+hex(sp[0],5)+".."+hex(sp[1],5)+"]");
      if(!dataRoutines.has(nm)) code.push(nm); } }
  return {out,code}; }
const ovTab=spanHits(TAB,TABEND);
L(`  组基表区 [${hex(TAB,4)}..${hex(TABEND,4)})：命中已证 span ${ovTab.out.length} 段`);
if(ovTab.out.length) L("    "+ovTab.out.join(" "));
const ovArr=spanHits(TABEND,POOL);
L(`  组数组区 [${hex(TABEND,4)}..${hex(POOL,4)})：命中已证 span ${ovArr.out.length} 段，` +
  `其中非装载例程 ${ovArr.code.length} 段`);
if(ovArr.out.length) L("    "+ovArr.out.join(" "));
const ovPool=spanHits(poolLo,poolHi);
L(`  行池区   [${hex(poolLo,4)}..${hex(poolHi,4)})：命中已证 span ${ovPool.out.length} 段，` +
  `其中非装载例程 ${ovPool.code.length} 段`);
if(ovPool.out.length) L("    "+ovPool.out.join(" "));
const codeSet=[...new Set(ovPool.code)];
if(codeSet.length) L("    ★非装载例程命中的例程："+codeSet.join(" ")+"（登记，本批不裁它是否真的执行过）");

/* —— [S6] 越界索引风险 —— */
L("\n== [S6] $00C7 越界索引：每组「项数之外」会读到什么 ==");
for(const g of groups){
  const over=[];
  for(let k=g.items;k<g.items+4;k++){ const v=word(g.b+k*2); over.push(hex(v,4)); }
  L(`  组 ${hex(g.b,4)}（$00BF=${g.owners.join("/")}）项数 ${g.items}：` +
    `索引 ${g.items}..${g.items+3} 读到 ${over.join(" ")}${g.items<128?"  ← $00C7 低 7 位可覆盖到":""}`);
}
L(`\n结论口径：本工具只回答「数据长什么样」；「带内真的装载了哪个组／哪一行」由`);
L(`tools/entity_life.js 的 [R] 层与 evidence/p5c6_recompute.py 裁决。`);

/* —— [G] golden：把上面静态层的**原始字节与结构**写成可入库、可独立复算的契约文件 ——
 * 设计原则：golden 只放「机器事实的最小充分集」（一段原始字节＋由它可再生的结构行），
 * 复算层 python 可以只用 raw 自行重导出表长／组基／行指针／8 字节行，从而**不信任本工具的结论**，
 * 而是与本工具的结构行互相校验。无时间戳、无路径、无本地状态 ⇒ 换目录重跑逐字节一致。*/
const GA=process.argv.slice(2);
const gi=GA.indexOf("--emit-golden");
if(gi>=0){
  const fs=require("fs"), path=require("path"), crypto=require("crypto");
  const OUT=GA[gi+1]; if(!OUT){ L("--emit-golden 需要一个输出路径"); process.exit(2); }
  const romBuf=require("./rom_image.js").readRom([]);
  const ROM_MD5=crypto.createHash("md5").update(romBuf).digest("hex");
  const RAW_LO=TAB, RAW_HI=0xC000;
  const rawHex=(()=>{ let o=""; for(let a=RAW_LO;a<RAW_HI;a++){ const v=rd(a);
      o+=hex(v===null?0xff:v,2); } return o; })();
  const rawAt=(a)=>parseInt(rawHex.substr((a-RAW_LO)*2,2),16);
  const rawWord=(a)=>rawAt(a)|(rawAt(a+1)<<8);
  const gate=SS.routineAt(0x0b3d8), load=SS.routineByName.get("record8_load_recenter");
  const lines=[];
  lines.push(JSON.stringify({t:"head",contract:"dd2-record-domain/v1",
    gate:{physEntry:"0x0b3d8",name:gate?gate.name:null,span:gate?["0x"+hex(gate.spans[0][0],5),"0x"+hex(gate.spans[0][1],5)]:null},
    loader:{physEntry:"0x"+hex(load?load.entry:0xb40c,5),name:load?load.name:null,
      span:load?["0x"+hex(load.spans[0][0],5),"0x"+hex(load.spans[0][1],5)]:null,
      entryNote:"装载段无 jsr 调用站，只能由 $B40B 落穿进入（[S5] 实测 jsr $B40C 为 0 站）"},
    window:{prgBlock:5,logLo:"$a000",logHi:"$c000",physEqualsLog:true},romMd5:ROM_MD5,
    tab:{addr:"$"+hex(TAB,4),len:NVALID,region:["$"+hex(TAB,4),"$"+hex(TABEND,4)],indexReg:"$00BF[$1B]",
      indexScale:2,indexDomainUnenforced:"表长 30 不是机器强制：索引指令为 lda / asl A / tay ⇒ Y=(2v)&$FF，有效索引 v&$7F ∈ 0..127，127 项全都可达，且例程全程无边界检查",
      indexMask:"asl+tay 截断 ⇒ 有效索引 = 值 & $7F（$00BF 与 $00C7 同理 ⇒ bit7 在装载侧同样不参与，与 P5c5 谓词侧「f4 只看低 7 位」互相呼应）"},
    groupArray:{lo:"$"+hex(TABEND,4),hi:"$"+hex(POOL,4),note:"组数组区紧接表尾，无空隙（布局判据 P2）"},
    rowPool:{lo:"$"+hex(POOL,4),lastRowEnd:"$"+hex(poolHi,4),fillerStart:"$"+hex(fil.end,4),
      fillerPat:["$"+hex(fil.pat[0],2),"$"+hex(fil.pat[1],2)],fillerRun:fil.run,
      grid:false,mod8hist:[...mod8.keys()].sort((a,b)=>a-b).map(k=>k+":"+mod8.get(k)),
      defaultRow:"$"+hex(POOL,4),defaultRowRefs:allRows.get(POOL)||0},
    tabLenProof:{candidates:okN.map(r=>r.N),predicates:[
      "P1 表区不压自身数据（任何组基 ≥ 表尾）","P2 表尾与最小组基无空隙",
      "P3 相邻组基跨度为偶数（2 字节项网格）","P4 最后一个组数组整体排在行池首之前",
      "P5 行指针不回头落进组数组区"]},
    sentinel:{rec0_7f:s0,rec4_7f:s4,both:sBoth,neither:rowAddrs.length-s0-s4+sBoth,
      note:"$7F 只登记为哨兵候选，本批不裁语义"},
    polarity:{exitBytes:["$"+hex(tail[0],2),"$"+hex(tail[1],2),"$"+hex(tail[2],2)],
      empty:"C=1（JMP $B4D0 → SEC/RTS）",loaded:"C=0（CLC）",
      contrast:"与谓词 $B394（C=0 放行／C=1 拦下）极性相反"},
    raw:{lo:"$"+hex(RAW_LO,4),hi:"$"+hex(RAW_HI,4),bytes:RAW_HI-RAW_LO,enc:"hex，地址递增，每字节 2 字符"}}));
  for(let i=0;i<NVALID;i++){ const b=tab[i];
    lines.push(JSON.stringify({t:"tab",idx:i,base:"$"+hex(b,4),
      owners:groupsByBase.get(b).slice(),word:rawWord(TAB+i*2)})); }
  for(const g of groups) lines.push(JSON.stringify({t:"grp",base:"$"+hex(g.b,4),
    owners:g.owners.slice(),span:g.span,items:g.items,
    ptrs:Array.from({length:g.items},(_,k)=>"$"+hex(word(g.b+k*2),4)),
    nullIdx:g.nulls.slice(),
    rawCheck:Array.from({length:g.items},(_,k)=>"$"+hex(rawWord(g.b+k*2),4)).join(",")===(Array.from({length:g.items},(_,k)=>"$"+hex(word(g.b+k*2),4)).join(","))}));
  for(const r of rowAddrs){ const by=[]; for(let c=0;c<8;c++) by.push("$"+hex(rd(log2phys(r+c)),2));
    lines.push(JSON.stringify({t:"row",addr:"$"+hex(r,4),refs:allRows.get(r),
      mod8:r%8,bytes:by.join(","),rawBytes:Array.from({length:8},(_,c)=>"$"+hex(rawAt(r+c),2)).join(","),
      rec0_7f:rd(log2phys(r))===0x7f,rec4_7f:rd(log2phys(r+4))===0x7f})); }
  for(const g of groups){ const over=[];
    for(let k=g.items;k<g.items+4;k++) over.push("$"+hex(word(g.b+k*2),4));
    lines.push(JSON.stringify({t:"over",base:"$"+hex(g.b,4),owners:g.owners.slice(),
      items:g.items,overIdx:Array.from({length:4},(_,k)=>g.items+k),over})); }
  /* 装载例程本体字节：复算层据此**逐字节钉住**它自己实现的入口/索引/哨兵/写回指令，
   避免「文档说一套、复算层凭记忆写一套」。*/
  const CODE_LO=0xb3d8, CODE_HI=0xb4d2;
  let codeHex=""; for(let a=CODE_LO;a<CODE_HI;a++) codeHex+=hex(rd(a),2);
  lines.push(JSON.stringify({t:"code",lo:"$"+hex(CODE_LO,4),hi:"$"+hex(CODE_HI,4),
    bytes:CODE_HI-CODE_LO,hex:codeHex,
    keySites:[["$b3e8","bd bf 00 0a a8","lda $00bf,X / asl A / tay ⇒ 组基索引 = $00BF&$7F"],
              ["$b3ed","b9 d2 b4","lda $b4d2,Y（组基低字节）"],
              ["$b3f7","bd c7 00 0a a8","lda $00c7,X / asl A / tay ⇒ 行索引 = $00C7&$7F"],
              ["$b3fc","b1 29","lda ($29),Y（第一次间接：取行指针低字节）"],
              ["$b410","b1 2b c8 c9 7f f0","lda ($2b),Y / iny / cmp #$7f / beq（前半段哨兵）"],
              ["$b434","b1 2b c9 7f f0","lda ($2b),Y / cmp #$7f / beq（后半段哨兵；若前半段被跳过则此处 Y=$01 ⇒ 读的是 rec1 而非 rec4）"],
              ["$b457","a4 1b b5 20","ldy $1b / lda $20,X ⇒ $1B 只选**操作数**槽（相机/基准/$00C7 用 Y 索引），写回目标仍是 X 索引（95 20＝STA zp,X，不是 STA zp,Y）"],
              ["$b485","b9 c7 00 10","lda $00c7,Y / bpl ⇒ 取 $1B 槽的 $00C7，bit7 决定是否做取负段（判据槽与目的槽索引不同）"],
              ["$b4ce","18 60 38 60","clc/rts（装载 C=0）与 sec/rts（空记录 C=1）"]]}));
lines.push(JSON.stringify({t:"raw",lo:"$"+hex(RAW_LO,4),hi:"$"+hex(RAW_HI,4),hex:rawHex}));
  fs.writeFileSync(OUT,lines.join("\n")+"\n");
  const sha=crypto.createHash("sha256").update(fs.readFileSync(OUT)).digest("hex");
  L("\n== [G] golden 写出 ==");
  L("  "+OUT+"  行数="+lines.length+"  sha256="+sha);
}
