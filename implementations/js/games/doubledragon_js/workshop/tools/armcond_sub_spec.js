"use strict";
/* P5b61 静态层：四条 bcs 臂子程序的**可执行规格**（唯一地址/常数来源）。
 * 为什么这一层必须存在（而不把地址与常数抄进分析层）：
 *   P5b60 把五条 bcs 臂的旗标来源判成 UNSUPPORTED，只证到"进位由那次 jsr 带回"，
 *   子程序内部算什么一个字没解释。本批要把"算什么"变成**可从 ROM 字节复算的规格**，
 *   所以规格里的每个地址、每条常数、每张表都从 ROM 字节推导，并由静态层做
 *   **失败即抛**（fail-closed）自检：本核指令集之外的任何 opcode、任何越出已证段的
 *   跳转目标、任何读不到快照的寻址，一律抛错或记 bad，**不许蒙一个走向**。
 * 与已发表件的关系：本层只读 ROM 字节与 idiom 归属名，不改 idiom／golden／采集器／
 *   已发表判据工具；也不做玩法解释。
 * 规格形态：一条从入口开始的**可达指令行走**（相对分支 + 已知 jsr 目标 + rts 收口），
 *   产物含可达地址表、opcode 普查、jsr 边、rts 收口集、以及"可能触碰的 RAM 地址集"
 *   （watch：给动态层照此取快照；解释器读到 watch 之外＝bad，不是猜）。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、不碰 implementations/rust/**。
 * 用法: node tools/armcond_sub_spec.js [--json evidence/p5b61_subspec.json] [--md evidence/p5b61_subspec.md] */
const path=require("path"),fs=require("fs");
const WD=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const P=SS.P;                       /* 全 ROM 物理字节 */
const SLOT=0x18000;                 /* 本族十条例程只存在于物理槽 6（静态层逐字节验过） */
const H=(n,w=5)=>"ph$"+Number(n).toString(16).padStart(w,"0");
/* 窗口奇偶取**8K 槽号**的奇偶（(ph>>13)&1），不是地址最低位——首版写 ph&1，
 * 于是物理偶槽里所有奇地址指令被算进 $A000 窗口，bcs 落点印成 log$a4af（差 0x2000）。 */
const L=(ph)=>((ph>>13)&1)?0xA000+(ph&0x1FFF):0x8000+(ph&0x1FFF);   /* 与 selector_static.p2log 同式 */
const s8=(v)=>((v|0)<<24)>>24;   /* 有符号字节：必须 <<24>>24；<<8>>8 是错的（0xE3 会当 +227 用，首版就栽在这） */
const log2ph=(lg)=>{ if(lg<0x8000||lg>=0xA000) return null; return SLOT+(lg-0x8000); };

/* ── 支持的解释子集（唯一一份语义在 armcond_sub_model.js，这里只登记形态）────────
 * 每项：opcode → {mn,len,md}；md：imp/z/i/za/zx/aa/aax/aay；wr=写 RAM 的装载/存储类 */
const OPS={
  0x0a:{mn:"asl",len:1,md:"imp",acc:1},
  0x18:{mn:"clc",len:1,md:"imp"},0x38:{mn:"sec",len:1,md:"imp"},
  0x60:{mn:"rts",len:1,md:"imp"},0x20:{mn:"jsr",len:3,md:"rel",abs:1},
  0x4c:{mn:"jmp",len:3,md:"rel",abs:1},
  0x90:{mn:"bcc",len:2,md:"rel"},0xb0:{mn:"bcs",len:2,md:"rel"},
  0xf0:{mn:"beq",len:2,md:"rel"},0xd0:{mn:"bne",len:2,md:"rel"},
  0x30:{mn:"bmi",len:2,md:"rel"},0x10:{mn:"bpl",len:2,md:"rel"},
  0x50:{mn:"bvc",len:2,md:"rel"},0x70:{mn:"bvs",len:2,md:"rel"},
  0xa9:{mn:"lda",len:2,md:"i"},0xa5:{mn:"lda",len:2,md:"z"},0xb5:{mn:"lda",len:2,md:"zx"},
  0xad:{mn:"lda",len:3,md:"aa"},0xbd:{mn:"lda",len:3,md:"aax"},0xb9:{mn:"lda",len:3,md:"aay"},
  0xa2:{mn:"ldx",len:2,md:"i"},0xa6:{mn:"ldx",len:2,md:"z"},0xb6:{mn:"ldx",len:2,md:"zy"},
  0xae:{mn:"ldx",len:3,md:"aa"},
  0xa0:{mn:"ldy",len:2,md:"i"},0xa4:{mn:"ldy",len:2,md:"z"},0xb4:{mn:"ldy",len:2,md:"zx"},
  0xac:{mn:"ldy",len:3,md:"aa"},
  0x85:{mn:"sta",len:2,md:"z",wr:1},0x95:{mn:"sta",len:2,md:"zx",wr:1},
  0x8d:{mn:"sta",len:3,md:"aa",wr:1},0x9d:{mn:"sta",len:3,md:"aax",wr:1},
  0x84:{mn:"sty",len:2,md:"z",wr:1},0x94:{mn:"sty",len:2,md:"zx",wr:1},
  0x29:{mn:"and",len:2,md:"i"},0x25:{mn:"and",len:2,md:"z"},0x35:{mn:"and",len:2,md:"zx"},
  0x2d:{mn:"and",len:3,md:"aa"},
  0x09:{mn:"ora",len:2,md:"i"},0x05:{mn:"ora",len:2,md:"z"},0x15:{mn:"ora",len:2,md:"zx"},
  0x49:{mn:"eor",len:2,md:"i"},0x45:{mn:"eor",len:2,md:"z"},0x55:{mn:"eor",len:2,md:"zx"},
  0x4d:{mn:"eor",len:3,md:"aa"},0x59:{mn:"eor",len:3,md:"aay"},0x5d:{mn:"eor",len:3,md:"aax"},
  0x69:{mn:"adc",len:2,md:"i"},0x65:{mn:"adc",len:2,md:"z"},0x75:{mn:"adc",len:2,md:"zx"},
  0x6d:{mn:"adc",len:3,md:"aa"},
  0xe9:{mn:"sbc",len:2,md:"i"},0xe5:{mn:"sbc",len:2,md:"z"},0xf5:{mn:"sbc",len:2,md:"zx"},
  0xed:{mn:"sbc",len:3,md:"aa"},0xfd:{mn:"sbc",len:3,md:"aax"},0xf9:{mn:"sbc",len:3,md:"aay"},
  0xe6:{mn:"inc",len:2,md:"z",wr:1,rmw:1},0xf6:{mn:"inc",len:2,md:"zx",wr:1,rmw:1},
  0xc6:{mn:"dec",len:2,md:"z",wr:1,rmw:1},0xd6:{mn:"dec",len:2,md:"zx",wr:1,rmw:1},
  0xc9:{mn:"cmp",len:2,md:"i"},0xc5:{mn:"cmp",len:2,md:"z"},0xd5:{mn:"cmp",len:2,md:"zx"},
  0xcd:{mn:"cmp",len:3,md:"aa"},0xdd:{mn:"cmp",len:3,md:"aax"},
  0xe0:{mn:"cpx",len:2,md:"i"},0xe4:{mn:"cpx",len:2,md:"z"},
  0xc0:{mn:"cpy",len:2,md:"i"},0xc4:{mn:"cpy",len:2,md:"z"},
  0xaa:{mn:"tax",len:1,md:"imp"},0x8a:{mn:"txa",len:1,md:"imp"},
  0xa8:{mn:"tay",len:1,md:"imp"},0x98:{mn:"tya",len:1,md:"imp"},
  0x8a:{mn:"txa",len:1,md:"imp"},0x1a:{mn:"nop",len:1,md:"imp"},0xea:{mn:"nop",len:1,md:"imp"},
  0x24:{mn:"bit",len:2,md:"z"},0x2c:{mn:"bit",len:3,md:"aa"},
};
/* 本族例程（逻辑入口 → 归属名）。物理槽唯一性由 slotUnique 逐字节验。 */
const FAM={0x84c6:"slot_classify_lo_84c6",0x853c:"slot_classify_mid_853c",
  0x8564:"slot_classify_any_8564",0x8587:"slot_classify_hi_8587",
  0x85f9:"record_owner_gate_85f9",0x862a:"record_id_16_18_862a",
  0x863b:"record_id_12_863b",0x8648:"quad_params_load_8648",
  0x867b:"pair_dist_gate_867b",0x8715:"flow_neg16_29_8715"};
/* 四条臂子程序＝本批的解释根；其余六条＝它们经 jsr 到达的共用叶子 */
const ROOTS=[0x84c6,0x853c,0x8564,0x8587];
/* 臂现场：slot_selector_a_845c 里那五条 jsr/bcs（静态读回，不做任何假设） */
const ARMS=[{jsr:0x845f,ldy:0x8462,br:0x8464,idx:"$11"},{jsr:0x8466,ldy:0x8469,br:0x846b,idx:"$31"},
  {jsr:0x847f,ldy:0x8482,br:0x8484,idx:"$11"},{jsr:0x8486,ldy:0x8489,br:0x848b,idx:"$2f"},
  {jsr:0x848d,ldy:0x8490,br:0x8492,idx:"$30"}];

/* ── 可达行走：入口 → 相对分支／已知 jsr／jmp 全部展开；失败即抛 ─────────────── */
function walk(rootLog){
  const seen=new Map(); const q=[rootLog]; const edges=[]; const unknown=[];
  while(q.length){ const lg=q.pop(); if(seen.has(lg)) continue;
    const ph=log2ph(lg); if(ph===null){ unknown.push({at:"log$"+lg.toString(16),why:"越出 $8000 窗口"}); continue; }
    const o=P[ph]; const d=OPS[o];
    if(!d){ unknown.push({at:H(ph),log:L(ph),op:o,mn:"opcode$"+o.toString(16)}); seen.set(lg,{bad:true,op:o}); continue; }
    const rec={ph,lg,op:o,mn:d.mn,len:d.len,md:d.md,wr:!!d.wr,rmw:!!d.rmw,acc:!!d.acc};
    if(d.md==="i") rec.imm=P[ph+1];
    else if(d.md==="z"||d.md==="zx"||d.md==="zy") rec.zp=P[ph+1];
    else if(d.md==="aa"||d.md==="aax"||d.md==="aay"||(d.md==="rel"&&d.abs)){
      rec.abs=P[ph+1]|(P[ph+2]<<8); }
    if(d.md==="rel"&&!d.abs) rec.relTarget=(lg+d.len+s8(P[ph+1]))&0xffff;
    seen.set(lg,rec);
    if(rec.mn!=="rts"&&rec.mn!=="jmp") q.push((lg+rec.len)&0xffff);   /* 直落后继（首版漏了这条＝CFG 碎成单条） */
    if(rec.relTarget!==undefined){ q.push(rec.relTarget&0xffff);
      edges.push({from:lg,to:rec.relTarget&0xffff,kind:"br",mn:rec.mn}); }
    if(rec.mn==="jsr"||rec.mn==="jmp"){ const t=rec.abs; edges.push({from:lg,to:t,kind:rec.mn});
      if(FAM[t]===undefined){ /* 目标不在本族：静态层不许把它的效果当成"知道" */
        unknown.push({at:H(ph),log:L(ph),mn:rec.mn,target:"log$"+t.toString(16),why:"目标不在本族十条例程内"}); }
      else q.push(t); } }
  return {seen,edges,unknown};
}
/* 每个根各自的可达闭包＋全族合并（叶子被多个根共用） */
const perRoot={}; const allSeen=new Map(); const allEdges=[]; const unknownOps=[];
for(const r of ROOTS){ const w=walk(r); perRoot["log$"+r.toString(16)]=w;
  for(const [lg,rec] of w.seen){ if(!allSeen.has(lg)) allSeen.set(lg,rec); }
  for(const e of w.edges) allEdges.push(e);
  for(const u of w.unknown) unknownOps.push({root:"log$"+r.toString(16),...u}); }
/* 六条叶子也各自走一遍（登记 rts 收口与 opcode 普查；它们的 jsr 边必须落在本族内） */
for(const lg of Object.keys(FAM).map(Number)){ if(perRoot["log$"+lg.toString(16)]) continue;
  const w=walk(lg); perRoot["log$"+lg.toString(16)]=w;
  for(const [a,rec] of w.seen) if(!allSeen.has(a)) allSeen.set(a,rec);
  for(const e of w.edges) allEdges.push(e);
  for(const u of w.unknown) unknownOps.push({root:"log$"+lg.toString(16),leaf:true,...u}); }

/* 边去重：多个根共用同一段叶子 ⇒ 同一条边会被多个根的行走各记一次（首版"边 134"虚高即此）。
 * 去重键＝from|to|kind|mn；只影响结构计数证人，不影响可达集。 */
function dedupeEdges(list){ const out=[]; const seen=new Set();
  for(const e of list){ const k=e.from+"|"+e.to+"|"+e.kind+"|"+(e.mn||"");
    if(seen.has(k)) continue; seen.add(k); out.push(e); } return out; }
/* ── 臂现场静态读回：逐条字节自检（jsr 目标／ldy 立即数／分支算子与落点）─────── */
const armRead=[]; const armBad=[];
for(const a of ARMS){ const j=log2ph(a.jsr), y=log2ph(a.ldy), b=log2ph(a.br);
  const jd=OPS[P[j]], yd=OPS[P[y]], bd=OPS[P[b]];
  const jt=P[j+1]|(P[j+2]<<8);
  if(!jd||jd.mn!=="jsr"||jt===0) armBad.push({site:H(j),why:"不是 jsr"});
  const yv=yd&&yd.mn==="ldy"&&yd.md==="i"?yd.imm===undefined?P[y+1]:yd.imm:null;
  if(!yd||yd.mn!=="ldy"||yd.md!=="i") armBad.push({site:H(y),why:"不是 ldy #imm，got "+(yd?yd.mn:"?")});
  if(!bd||!/^bc[cs]$/.test(bd.mn)) armBad.push({site:H(b),why:"不是 bcs/bcc，got "+(bd?bd.mn:"?")});
  const tgt=(L(b)+bd.len+s8(P[b+1]))&0xffff;
  armRead.push({jsrLog:"log$"+a.jsr.toString(16),jsrTarget:"log$"+jt.toString(16),
    routine:FAM[jt]||"未登记",ldyLog:"log$"+a.ldy.toString(16),ldyImm:yv,
    brLog:"log$"+a.br.toString(16),brMn:bd?bd.mn:null,bcsTakenTo:"log$"+tgt.toString(16),
    idx:a.idx,idxMatchesLdy:yv!==null&&yv===parseInt(a.idx.replace("$",""),16)}); }

/* ── RAM 触点（watch）：从可达指令的操作数推导，槽位宽按 0..7 枚举 ───────────── */
const SLOTS=8;
const watch=new Set(); const ramBases=new Map();
const addWatch=(a)=>{ if(a>=0x2000) return; watch.add(a&0x7ff); };
for(const rec of allSeen.values()){ if(rec.bad) continue; const o=OPS[rec.op];
  const touch=(base,idxReg)=>{ if(idxReg===null) addWatch(base);
    else for(let s=0;s<SLOTS;s++) addWatch(base+s);
      if(idxReg) ramBases.set("log$"+rec.lg.toString(16),{base,baseTxt:"$"+base.toString(16),idx:idxReg}); };
  if(o.md==="z"||o.md==="zx"||o.md==="zy") touch(rec.zp,o.md==="z"?null:(o.md==="zx"?"x":"y"));
  else if(o.md==="aa") touch(rec.abs,rec.abs<0x2000?null:"rom");
  else if(o.md==="aax"||o.md==="aay") touch(rec.abs,(o.md==="aax"?"x":"y")); }
const watchList=[...watch].sort((a,b)=>a-b);
/* ROM 只读触点：$8000 窗口内的读（表）不算 RAM，解释器直接取 ROM 字节 */

/* ── 表读数（ROM 常数字节；越出已证段要显式登记，不许静默）────────────────── */
const tables=[{name:"quad_params_row",logBase:0x8663,bytes:6*SLOTS?24:24,note:"A*4 索引的 4 字节行；本族只用 A=0/1/2/4/5"},
  {name:"lo_class_tail",logBase:0x851c,bytes:32,note:"classify_lo 采纳腿 lda $851c,Y 的表；越过 32 字节即读进代码字节"}];
const tableBytes=tables.map(t=>{ const ph=log2ph(t.logBase); const arr=[];
  for(let i=0;i<t.bytes;i++) arr.push(P[ph+i]); return {...t,ph:H(ph),bytesHex:arr.map(x=>x.toString(16).padStart(2,"0")).join(" ")}; });

/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const opCensus={}; for(const rec of allSeen.values()){ const k=rec.bad?("BAD$"+rec.op.toString(16)):rec.mn;
  opCensus[k]=(opCensus[k]||0)+1; }
const rtsByRoot={}; for(const k of Object.keys(perRoot)){ const s=[];
  for(const [lg,rec] of perRoot[k].seen) if(rec.mn==="rts") s.push("log$"+lg.toString(16)+"@"+H(log2ph(lg)));
  rtsByRoot[k]=s; }
const idiomOf=(ph)=>{ const r=SS.routineAt(ph); return r?r.name:"未归属"; };
const slotUnique={}; for(const lg of Object.keys(FAM).map(Number)){ const ph=log2ph(lg); const hits=[];
  for(let b=0;b<P.length/0x2000;b++){ const q=b*0x2000+(lg-0x8000); let same=true;
    for(let i=0;i<8;i++) if(P[q+i]!==P[ph+i]){ same=false; break; } if(same) hits.push(H(q)); }
  slotUnique["log$"+lg.toString(16)]={ph:H(ph),sameBytesSlots:hits,idiom:idiomOf(ph)}; }
/* 可达条目是否都落在 idiom 已证段里（越出＝归属名册与本族边界不一致，登记但不静默）*/
const spanEscapes=[];
for(const rec of allSeen.values()){ const r=SS.routineAt(rec.ph);
  const inside=r?r.spans.some(([lo,hi])=>rec.ph>=lo&&rec.ph<hi):false;
  if(!inside) spanEscapes.push({log:"log$"+rec.lg.toString(16),ph:H(rec.ph),mn:rec.mn,
    idiom:r?r.name:"未归属"}); }
/* 循环宽度（静态导出，给分析层当独立证人：每根每次调用应扫几个槽）
 * 规则：起点＝根自己段内"lda #imm 紧跟 sta $19"的立即数；
 *       上界＝根自己段内**最后**一条 cmp #imm 的立即数（续段在例程末尾，那条才是循环界）。
 * 规则不成立（找不到／有歧义）→ 记 loopRangeBad，分析层不拿它出结论。 */
function SPEC_ROOTS(){ return ROOTS; }
const loopRange={}; const loopRangeBad=[]; const loopRangeNote=[];
for(const rt of SPEC_ROOTS()){ const r0=SS.routineByName.get(FAM[rt]);
  const ent=log2ph(rt); const span=r0.spans.find(([lo,hi])=>ent>=lo&&ent<hi);
  const seen=perRoot["log$"+rt.toString(16)].seen;
  const rows=[...seen.values()].filter((q)=>!q.bad&&span&&q.ph>=span[0]&&q.ph<span[1])
    .sort((a,b)=>a.ph-b.ph);
  const startHits=[];
  for(const q of rows){ if(q.mn!=="lda"||q.md!=="i") continue;
    const nx=seen.get((q.lg+q.len)&0xffff);
    if(nx&&nx.mn==="sta"&&nx.md==="z"&&nx.zp===0x19) startHits.push({at:"log$"+q.lg.toString(16),imm:q.imm}); }
  const cmps=rows.filter((q)=>q.mn==="cmp"&&q.md==="i");
  if(startHits.length!==1) loopRangeBad.push({root:"log$"+rt.toString(16),why:"起点装载 lda #imm→sta $19 不唯一或没找到",hits:startHits.length});
  if(!cmps.length) loopRangeBad.push({root:"log$"+rt.toString(16),why:"没找到 cmp #imm 循环界"});
  if(startHits.length===1&&cmps.length){ const b=cmps[cmps.length-1];
    if(cmps.length>1) loopRangeNote.push({root:"log$"+rt.toString(16),cmps:cmps.length,
      pick:"段内有多条 cmp #imm，取最后一条（续段在例程末尾）"});
    loopRange["log$"+rt.toString(16)]={start:startHits[0].imm,startAt:startHits[0].at,
      boundLog:"log$"+b.lg.toString(16),bound:b.imm,width:b.imm-startHits[0].imm,
      note:"每次调用扫 "+(b.imm-startHits[0].imm)+" 个槽（$19 从 #"+startHits[0].imm.toString(16)+" 到 <#"+b.imm.toString(16)+"）"}; } }

/* ── rts 收口的进位语义（静态导出，供分析层当独立证人）────────────────────────
 * 规则：某条 rts 的唯一前驱是**直落**的前一条指令；若那条是 sec ⇒ 该收口置进位（判"过"），
 *       若是 clc ⇒ 清进位（判"拒"）。有分支直接跳进这条 rts ⇒ 分类不明，登记 ambiguous，
 *       分析层不许拿它出结论。*/
const rtsClass={}; const rtsClassBad=[];
for(const [lg,rec] of allSeen){ if(rec.mn!=="rts") continue;
  const preds=[]; for(const [pl,pr] of allSeen){ if(pr.bad) continue;
    if(pr.mn!=="rts"&&pr.mn!=="jmp"&&((pl+pr.len)&0xffff)===lg) preds.push({at:"log$"+pl.toString(16),mn:pr.mn,kind:"fall"}); }
  for(const [pl,pr] of allSeen){ if(pr.bad||pr.relTarget===undefined) continue;
    if(pr.relTarget===lg) preds.push({at:"log$"+pl.toString(16),mn:pr.mn,kind:"br"}); }
  const fall=preds.filter((q)=>q.kind==="fall"); const brs=preds.filter((q)=>q.kind==="br");
  const key="log$"+lg.toString(16);
  if(brs.length||fall.length!==1){ rtsClassBad.push({rts:key,preds:preds}); rtsClass[key]={cls:"ambiguous",preds:preds}; continue; }
  rtsClass[key]={cls:fall[0].mn==="sec"?"pass":(fall[0].mn==="clc"?"reject":"passthrough"),
    from:fall[0].at,fromMn:fall[0].mn}; }
/* 每条叶子／每个根的 pass/reject 收口集合（漏斗的 pass 计数从机器 leaf 序列里数这些地址）*/
const passRtsOf={},rejectRtsOf={};
for(const lg of Object.keys(FAM).map(Number)){ const k="log$"+lg.toString(16);
  const own=[...perRoot[k].seen].filter(([a,r])=>r.mn==="rts"&&SS.routineByName.get(FAM[lg])&&
    SS.routineByName.get(FAM[lg]).spans.some(([lo,hi])=>log2ph(a)>=lo&&log2ph(a)<hi)).map(([a])=>"log$"+a.toString(16));
  passRtsOf[k]=own.filter((q)=>(rtsClass[q]||{}).cls==="pass");
  rejectRtsOf[k]=own.filter((q)=>(rtsClass[q]||{}).cls==="reject"); }

/* ── 循环出口结构（静态导出）：每根的循环头／尾分支／自然收口 rts／采纳腿 rts ──────
 * 规则：根自己段内**唯一**一条向后相对分支＝尾分支；其目标＝循环头；
 *       尾分支的直落腿沿直落走到第一条 rts＝自然收口（判"没找到"）；
 *       根段内其余 rts＝采纳腿（在循环里判成立就地返回）。
 * 交叉证人：自然收口必须是 clc 收口、采纳腿必须是 sec 收口（上面的 rtsClass）；不合就记 bad。*/
const loopExit={}; const loopExitBad=[];
for(const rt of SPEC_ROOTS()){ const k="log$"+rt.toString(16); const seen=perRoot[k].seen;
  const r0=SS.routineByName.get(FAM[rt]); const ent=log2ph(rt);
  const span=r0.spans.find(([lo,hi])=>ent>=lo&&ent<hi);
  const inSpan=(lg)=>{ const ph=log2ph(lg); return span&&ph>=span[0]&&ph<span[1]; };
  const back=[...seen.keys()].filter((lg)=>{ const q=seen.get(lg);
      return !q.bad&&q.relTarget!==undefined&&inSpan(lg)&&inSpan(q.relTarget)&&q.relTarget<lg; });
  if(back.length!==1){ loopExitBad.push({root:k,why:"根段内向后相对分支不唯一或没找到",hits:back.length}); continue; }
  const tail=back[0], tq=seen.get(tail), head=tq.relTarget;
  let cur=(tail+tq.len)&0xffff, loopRts=null, steps=0;
  while(steps++<32){ const q=seen.get(cur); if(!q){ loopExitBad.push({root:k,why:"尾分支直落腿越出可达集",at:"log$"+cur.toString(16)}); break; }
    if(q.mn==="rts"){ loopRts="log$"+cur.toString(16); break; }
    if(q.mn==="jmp"||q.relTarget!==undefined){ loopExitBad.push({root:k,why:"尾分支直落腿上有分支/jmp，直落不唯一",at:"log$"+cur.toString(16)}); break; }
    cur=(cur+q.len)&0xffff; }
  if(!loopRts) continue;
  const ownRts=[...seen.keys()].filter((lg)=>seen.get(lg).mn==="rts"&&inSpan(lg)).map((lg)=>"log$"+lg.toString(16));
  const adopt=ownRts.filter((q)=>q!==loopRts);
  if((rtsClass[loopRts]||{}).cls!=="reject")
    loopExitBad.push({root:k,loopRts,why:"自然收口不是 clc 收口（分类="+((rtsClass[loopRts]||{}).cls||"?")+"）"});
  for(const a of adopt) if((rtsClass[a]||{}).cls!=="pass")
    loopExitBad.push({root:k,adoptRts:a,why:"采纳腿收口不是 sec 收口（分类="+((rtsClass[a]||{}).cls||"?")+"）"});
  loopExit[k]={headLog:"log$"+head.toString(16),tailLog:"log$"+tail.toString(16),tailMn:tq.mn,
    loopRts,loopRtsPh:H(log2ph(parseInt(loopRts.slice(4),16))),
    adoptRts:adopt,adoptRtsPh:adopt.map((q)=>H(log2ph(parseInt(q.slice(4),16)))),
    ownRts:ownRts.sort(),note:"自然收口＝循环走完（判拒）；采纳腿＝循环内就地返回（判过）"}; }

const SPEC={roots:ROOTS.map((r)=>({log:"log$"+r.toString(16),ph:H(log2ph(r)),name:FAM[r]})),
  fam:Object.keys(FAM).map((k)=>({log:"log$"+Number(k).toString(16),name:FAM[Number(k)],ph:H(log2ph(Number(k)))})),
  arms:armRead,armBad,
  reachable:[...allSeen.keys()].sort((a,b)=>a-b).map((lg)=>{ const r=allSeen.get(lg);
      return {log:"log$"+lg.toString(16),ph:H(r.ph),op:r.op,mn:r.mn,len:r.len,md:r.md,
        imm:r.imm===undefined?null:r.imm,zp:r.zp===undefined?null:r.zp,
        abs:r.abs===undefined?null:r.abs,rel:r.relTarget===undefined?null:r.relTarget,
        wr:!!r.wr,idiom:idiomOf(r.ph)}; }),
  edges:dedupeEdges(allEdges).map((e)=>({from:"log$"+e.from.toString(16),to:"log$"+e.to.toString(16),kind:e.kind,mn:e.mn})),
  unknownOps,opCensus,rtsByRoot,tables:tableBytes,spanEscapes,
  watch:{count:watchList.length,list:watchList.map((a)=>"$"+a.toString(16).padStart(3,"0")),
    ramBases:[...ramBases.entries()].map(([k,v])=>({at:k,...v})).sort((a,b)=>a.at<b.at?-1:1)},
  slotUnique,loopRange,loopRangeBad,loopRangeNote,
  rtsClass,rtsClassBad,passRtsOf,rejectRtsOf,loopExit,loopExitBad};
/* 汇总自检：任何一条违例都让分析层拒绝出结论（不是打印一行红字继续算） */
const bad=[];
if(armBad.length) bad.push({armBad});
if(unknownOps.length) bad.push({unsupported:"可达集里含解释子集之外的 opcode＝规格不完整，本批不许出结论"});
if(spanEscapes.length) bad.push({spanEscapes:"可达条目越出 idiom 已证段"});
if(SPEC.loopRangeBad.length) bad.push({loopRangeBad:SPEC.loopRangeBad});
if(SPEC.loopExitBad.length) bad.push({loopExitBad:SPEC.loopExitBad});
if(SPEC.rtsClassBad.length) bad.push({rtsClassBad:SPEC.rtsClassBad});
for(const lg of Object.keys(FAM).map(Number)){ const u=SPEC.slotUnique["log$"+lg.toString(16)];
  if(u.sameBytesSlots.length!==1) bad.push({dupSlot:"log$"+lg.toString(16),sameBytesSlots:u.sameBytesSlots}); }
SPEC.bad=bad;
/* sortk：递归按键排序，**数组保持数组**（首版把数组当字典排序，归档里全是 {"0":…} 假字典）*/
const sortk=(o)=>{ if(Array.isArray(o)) return o.map((x)=>sortk(x));
  if(o&&typeof o==="object"){ const r={}; for(const k of Object.keys(o).sort())
    r[k]=(o[k]&&typeof o[k]==="object")?sortk(o[k]):o[k]; return r; } return o; };
if(arg("--json",null)) fs.writeFileSync(arg("--json"),JSON.stringify(sortk(SPEC),null,1)+"\n");
if(arg("--md",null)){ const O=[];
  O.push("# P5b61 静态规格：四条 bcs 臂子程序的可执行规格（从 ROM 字节推导）");
  O.push("");
  O.push("| 逻辑入口 | 物理址 | idiom 归属 | 同字节槽位数 |");
  O.push("|---|---|---|---|");
  for(const lg of Object.keys(FAM).map(Number)){ const u=SPEC.slotUnique["log$"+lg.toString(16)];
    O.push("| log$"+lg.toString(16)+" | "+u.ph+" | "+u.idiom+" | "+u.sameBytesSlots.length+" |"); }
  O.push(""); O.push("## 臂现场（静态逐条读回 slot_selector_a_845c 的五条 jsr/ldy/bcs）");
  O.push("| jsr 站 | 目标 | 例程 | ldy 立即数 | 分支 | bcs taken 落点 |");
  O.push("|---|---|---|---|---|---|");
  for(const a of SPEC.arms) O.push("| "+a.jsrLog+" | "+a.jsrTarget+" | "+a.routine+" | #$"+
      (a.ldyImm===null?"?":a.ldyImm.toString(16))+" | "+a.brMn+"@"+a.brLog+" | "+a.bcsTakenTo+" |");
  O.push(""); O.push("## 可达指令与 opcode 普查");
  O.push("可达指令 "+SPEC.reachable.length+" 条；边 "+SPEC.edges.length+" 条；未支持 opcode "+unknownOps.length+" 条");
  O.push("普查="+JSON.stringify(SPEC.opCensus));
  O.push(""); O.push("## RAM 触点（watch）");
  O.push("watch "+SPEC.watch.count+" 个地址；数组基址（含变址）="+
      SPEC.watch.ramBases.map((b)=>b.at+"→"+b.baseTxt+","+b.idx).join(" "));
  O.push(""); O.push("## ROM 常数表");
  for(const t of SPEC.tables) O.push("- "+t.name+" @"+t.ph+" (log$"+t.logBase.toString(16)+", "+t.bytes+"B) `"+t.bytesHex+"` — "+t.note);
  O.push(""); O.push("## rts 收口（每根）");
  for(const k of Object.keys(SPEC.rtsByRoot)) O.push("- "+k+": "+SPEC.rtsByRoot[k].join(" "));
  O.push(""); O.push("## 自检");
  O.push("- 臂现场字节自检违例 = "+SPEC.armBad.length+
      "；臂 ldy 立即数与静态读回索引一致 = "+SPEC.arms.filter((a)=>a.idxMatchesLdy).length+"/"+SPEC.arms.length);
  O.push("- 本族十条例程同字节物理槽唯一性违例 = "+
      Object.keys(FAM).map(Number).filter((lg)=>SPEC.slotUnique["log$"+lg.toString(16)].sameBytesSlots.length!==1).length);
  O.push("- 汇总 bad = "+(bad.length?JSON.stringify(bad):"[]")+"（非空＝本批不许出结论）");
  fs.writeFileSync(arg("--md"),O.join("\n")+"\n"); }
console.log("根="+SPEC.roots.map((r)=>r.log+"/"+r.name).join(" "));
console.log("可达指令="+SPEC.reachable.length+" 边="+SPEC.edges.length+" opcode 普查="+JSON.stringify(SPEC.opCensus));
console.log("watch="+SPEC.watch.count+" 表="+SPEC.tables.map((t)=>t.name+":"+t.bytes+"B").join(" "));
console.log("臂自检 bad="+JSON.stringify(SPEC.armBad)+" unknownOps="+unknownOps.length+
  " bad 汇总="+(bad.length?JSON.stringify(bad.map((b)=>Object.keys(b))):"[]"));
module.exports={SPEC,OPS,FAM,ROOTS,ARMS,log2ph,L,P,SLOT};
