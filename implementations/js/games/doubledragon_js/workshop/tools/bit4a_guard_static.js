"use strict";
/* P5b23 置位站「到达条件」的静态层（纯取证，零规则落地）。
 * 问：六个 $4A,X bit7 置位站里那句 sta $4a,X，在**静态上**能被谁到达、被哪几条分支支配。
 * 三条检查：
 *   [A] 站字段自检：登记的 entry/gate/leg/writer 必须在对齐指令边界上且助记符符合预期
 *   [B] 入边归属：谁跳进本例程（entry 或中部），目标按**调用者自身窗口**解析
 *   [C] 写手支配：从各条入边直走到写手是否可行（＝有无绕过闸门的旁路）
 * 勘误（本批踩到，写进正文）：静态调用图解析 JSR/JMP/分支目标时，目标是**调用者运行时窗口**
 *   的逻辑址。把逻辑址直接当 ph$0xxxx（＝当成 bank0-7 的 phys），会给这六个站造出一批
 *   「外部跳入例程中部」的**幻影入边**（本批实测 31 条，全部来自 bank8/10/12/15），
 *   并把别的 bank 同逻辑址的代码误认成站的中部入口。与 P5b8 的 $81CA 四站勘误、
 *   P5b19 §2.6 的 phys/log 注同族：**静态图必须按窗口解析**。
 * 解析规则（本批采用）：目标与本条指令**同窗口**（同 8K phys bank 自身）⇒ phys=本 bank 基址+偏移；
 *   目标落在**另一条窗口**（$8000<->$A000）⇒ 静态不可判（运行时才知道那条窗口挂的是哪个 bank），
 *   单独登记不猜。*/
const SS=require("./selector_static.js");
const MASK=~0x1FFF&0xffffff;
const winOf=(ph)=>(((ph>>13)&1)?0xA000:0x8000);
const baseOf=(ph)=>(ph&MASK);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const selfResolve=(fromPh,log)=>{ const w=winOf(fromPh); const off=log-w;
  if(off<0||off>0x1FFF) return {kind:"cross",ph:-1}; return {kind:"self",ph:baseOf(fromPh)|off}; };
const STATIONS=[
  {tag:"pose7a",nm:"pose7scale_a_87bf",entry:0x087bf,gate:0x087c1,leg:0x087ce,writer:0x087de,
   note:"正腿尾跳 ph$87f1 与 pose7scale_c/d/bfstate/refresh2 共架"},
  {tag:"pose7b",nm:"pose7scale_b_8803",entry:0x08803,gate:0x08805,leg:0x08812,writer:0x08822,note:""},
  {tag:"knock",nm:"knockback_state19_8e4c",entry:0x08e4c,gate:0x08e4e,leg:0x08e5a,writer:0x08e61,note:""},
  {tag:"initb",nm:"slot_init_tail_b_83ad",entry:0x083ad,gate:0x083af,leg:0x083b9,writer:0x083c9,note:"BMI 正腿"},
  {tag:"s58",nm:"state58_arm_97cb",entry:0x097cb,gate:0x097cd,leg:0x097d7,writer:0x097e3,note:""},
  {tag:"s72",nm:"state72_table_9a9e",entry:0x09a9e,gate:0x09aa0,leg:0x09ac6,writer:0x09ad0,note:"第二道门 beq@ph$09aab 读表 ph$09ae1,Y"}];
const TBL72=0x09ae1;
/* 对齐指令集＋对齐边（只在已证 spans 内走指令边界）*/
const aligned=new Set();
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break; aligned.add(p); p+=d.len; } }
const edges=[];
for(const r of SS.routines) for(const [lo,hi] of r.spans){ let p=lo;
  while(p<hi){ const d=SS.dec(p); if(!(d.len>0)) break;
    let t=null,kind=null;
    if(d.md==="r"){ t=d.target; kind="branch"; }
    else if(d.op===0x20){ t=SS.P[p+1]|(SS.P[p+2]<<8); kind="jsr"; }
    else if(d.op===0x4c){ t=SS.P[p+1]|(SS.P[p+2]<<8); kind="jmp"; }
    if(t!==null) edges.push({from:p,to:t,kind,txt:d.text,r:r});
    p+=d.len; } }
const LOGENTRY=(ph)=>winOf(ph)+(ph&0x1FFF);
const handlerIdxOf=(log)=>{ const a=[]; for(let i=0;i<128;i++) if(SS.handlerEntry(i)===log) a.push(i); return a; };
/* 从某个入口直走：能否走到写手？途中遇到分支/跳转/rts 就不再假定直达 */
function straightReaches(fromPh,to,r){ let p=fromPh;
  for(const [lo,hi] of r.spans){ if(!(fromPh>=lo&&fromPh<hi)) continue; let q=lo; const seq=[];
    while(q<hi){ const d=SS.dec(q); if(!(d.len>0)) return {ok:false,why:"反汇编断裂"};
      if(q===fromPh) break; q+=d.len; }
    while(q<hi){ const d=SS.dec(q); if(!(d.len>0)) return {ok:false,why:"反汇编断裂"};
      if(q===to) return {ok:true,via:q-fromPh};
      if(d.md==="r"||d.op===0x4c||d.op===0x60) return {ok:false,why:"先遇到 "+d.mn+"（直走不达写手）"};
      q+=d.len; }
    void seq; }
  return {ok:false,why:"入口不在本例程 spans 内"}; }
console.log("# P5b23 静态层：六个 bit7 置位站的写手到达条件（tools/bit4a_guard_static.js 生成）");
console.log("# 目标解析＝调用者自身窗口（同 8K bank）；跨窗目标静态不可判，单独计数");
let bad=0,sumRealMid=0,sumBypass=0,sumPhantom=0,sumCross=0;
for(const s of STATIONS){ const r=SS.routineByName.get(s.nm);
  console.log("\n== "+s.tag+"  "+s.nm+"  entry "+hex5(s.entry)+"  所在 phys bank="+(s.entry>>13)+
    "（窗口 $"+winOf(s.entry).toString(16)+"）  handler 表索引="+JSON.stringify(handlerIdxOf(LOGENTRY(s.entry)))+
    (s.note?"  注："+s.note:""));
  console.log("   spans="+JSON.stringify(r.spans.map(([a,b])=>[hex5(a).slice(3),hex5(b).slice(3)])));
  /* [A] */
  for(const [key,want] of [["entry",null],["gate","bmi"],["leg","sta"],["writer","sta"]]){
    const ph=s[key], d=SS.dec(ph), al=aligned.has(ph);
    const ok=al&&d.len>0&&(!want||d.mn===want); if(!ok) bad++;
    console.log("   [A] "+key.padEnd(6)+hex5(ph)+"  "+(d.text||"?").padEnd(16)+"len="+d.len+
      " 对齐="+al+" 归属="+((SS.routineAt(ph)||{}).name||"(未归属)")+(want?" 期望="+want:"")+
      (d.target?" 目标="+hex5(d.target):"")+(ok?"":"   <<< 自检失败")); }
  /* [B] */
  const realE=[],phanE=[],crossE=[];
  for(const e of edges){ for(const [a,b] of r.spans){
      const res=selfResolve(e.from,e.to);
      if(res.kind==="self"&&res.ph>=a&&res.ph<b) realE.push({e,ph:res.ph});
      else if(res.kind==="self"&&e.to>=a&&e.to<b) phanE.push(e.txt+" @"+hex5(e.from)+" ["+e.r.name+"] bank"+(e.from>>13));
      else if(res.kind==="cross"&&e.to>=LOGENTRY(a)&&e.to<LOGENTRY(b)+1) crossE.push(e.txt+" @"+hex5(e.from)+" ["+e.r.name+"] 跨窗");
      else if(res.kind==="cross"&&e.to>=a&&e.to<b) phanE.push(e.txt+" @"+hex5(e.from)+" ["+e.r.name+"] bank"+(e.from>>13)+" 跨窗"); } }
  const mid=realE.filter((x)=>x.ph!==s.entry);
  console.log("   [B] 真实入边="+realE.length+"（entry "+(realE.length-mid.length)+" 条／中部 "+mid.length+
    " 条）  幻影入边(旧口径误报)="+phanE.length+"  跨窗不可判="+crossE.length);
  for(const x of realE) console.log("        "+x.e.txt+" @"+hex5(x.e.from)+" ["+x.e.r.name+"] "+x.e.kind+
    " → "+(x.ph===s.entry?"entry":"中部 "+hex5(x.ph))+(x.e.r===r?" 内部":" 外部同窗"));
  if(crossE.length) console.log("        跨窗明细: "+crossE.slice(0,6).join(" | "));
  /* [C] */
  const between=[]; { let p=s.entry; while(p<s.writer){ const d=SS.dec(p); if(!(d.len>0)) break;
      if(d.md==="r") between.push(d.text+" @"+hex5(p)+" → "+hex5(d.target)+
        (d.target===s.writer?" **直达写手**":(d.target>s.gate&&d.target<s.writer?" **跳进中段**":"（跳离写手方向）")));
      p+=d.len; } }
  /* 「绕闸旁路」的判据：从中部入边直走能到写手，**且该入边不受闸门支配**——
   * 闸门自身与其下游分支（源指令址 >= gate）跳到的中部地址，本来就只在闸门落空后才可能执行，
   * 不算旁路；只有「外部例程跳入」或「源在闸门之前」才可能绕过闸门。 */
  const bypass=[]; for(const x of mid){ const st=straightReaches(x.ph,s.writer,r); if(!st.ok) continue;
    const dominated=(x.e.from>=s.gate)&&(x.e.r===r);
    if(!dominated) bypass.push(hex5(x.ph)+" 可直走到写手（距 "+st.via+" 字节，源 "+hex5(x.e.from)+
      (x.e.r===r?" 同例程且源在闸门之前":" 外部同窗")+"）"); }
  console.log("   [C] entry→writer 之间的相对分支 "+between.length+" 条："+(between.length?"\n        "+between.join("\n        "):"（无）"));
  const domMid=mid.filter((x)=>{ const st=straightReaches(x.ph,s.writer,r); return st.ok&&(x.e.from>=s.gate)&&(x.e.r===r); });
  console.log("   [C] 受闸门支配且可直走到写手的中部入边="+domMid.length+
    "（这些是闸门落空后才存在的内部路径，不计旁路）  绕闸旁路="+bypass.length+(bypass.length?"\n        "+bypass.join("\n        "):"")+
    "   ⇒ 写手到达通道="+(bypass.length===0?"**唯一**：本例程 entry ⇒ 必经 "+hex5(s.gate)+" "+SS.dec(s.gate).text+" 的落空支":"不唯一"));
  sumRealMid+=mid.length; sumBypass+=bypass.length; sumPhantom+=phanE.length; sumCross+=crossE.length; }
console.log("\n== 汇总：站字段自检失败="+bad+"（必须 0）  真实中部入边="+sumRealMid+
  "  其中可绕闸直达写手="+sumBypass+"（必须 0）  幻影入边="+sumPhantom+"  跨窗不可判="+sumCross);
console.log("== state72 第二道门读表 ph$09ae1,Y（Y=$bf,X-$12）归属="+((SS.routineAt(TBL72)||{}).name||"(未归属)"));
let tb=[]; for(let i=0;i<12;i++) tb.push(SS.P[TBL72+i].toString(16).padStart(2,"0"));
console.log("   表字节="+tb.join(" ")+"  零项 Y="+Array.from({length:12},(_,i)=>i).filter(i=>SS.P[TBL72+i]===0).join(",")+
  "  非零项 Y="+Array.from({length:12},(_,i)=>i).filter(i=>SS.P[TBL72+i]!==0).join(","));
console.log("   静态语义：TBL9AE1[Y]==0 ⇒ 零标志置位 ⇒ beq ph$9ab0 **命中**（跳到 ph$9ab0）⇒ 继续走到装载站与写手；"
  +"非零 ⇒ beq 落空 ⇒ sta $43,X 用表值替换选择子后 rts（该次不写 $4A）。"
  +"（本行措辞首版写成『beq 落空 ⇒ 继续走到写手』，方向写反了，已按 ph$09aab/ph$09aad 的实际目标勘正）");
