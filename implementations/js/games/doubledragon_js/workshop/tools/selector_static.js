"use strict";
/* P5b14 选择子写手静态层（R-MOVE-2 取证第二半：把"谁写 $43,x、写在哪个已证例程里、
 * 中间有哪些分支判定"摊成可核对的表；不跑机器）。
 * 为什么还要一层静态：P5b13 的 bus.write 采集按 $43..$4a 整段记账，把 **STA $45,X**
 * （另一张表）与 **INC $43**（标量）也算成了"$43,x 写"。数组归属只能靠**写指令本身的
 * 寻址模式**定，不能靠地址区间猜 ⇒ 本层按字节形态把写手指令钉死，并给出所在已证例程。
 * 归属口径：phys→例程 映射直接取交付层 idiom 各域模块的 routines[].spans（919 例程/932 段），
 * 段重叠时取更窄的段（更贴近的例程）。 */
const path=require("path"),fs=require("fs");
const ST=require("./paramlife_static.js");
const P=ST.prg;
const DD=path.join(__dirname,"../..");
const p2log=(ph)=>{const b=ph>>13,o=ph&0x1FFF;return (b&1)?0xA000+o:0x8000+o;};
const hex4=(n)=>n.toString(16).padStart(4,"0");
/* ── 已证例程注册表 ────────────────────────────────────────────────────────── */
const mods=require(path.join(DD,"idiom/index.js"));
const routines=[];
for(const d of mods) for(const r of d.routines)
  routines.push({name:r.name,entry:r.entryPhys,spans:r.spans,domain:d.domain,doc:r.doc||""});
// 覆盖表：先宽后窄逐段盖章 ⇒ 窄段（更贴近的例程）最终胜出。
// 血泪教训（本批首跑）：这里曾因"按下标存、按原数组取"把 ph$a02a 的归属
// 印成 ppu_mode_toggle_f5e0——**存进覆盖表的必须是例程对象本身的下标**，
// 排序后的下标不能拿去索引未排序的 routines。
/* dec() 勘正（本批）：本核 SPEC 里模式字母 **"a"=绝对地址(3 字节)**，而 paramlife_static 的
 * dec() 把 md==="a" 当成累加器（只印 "mn A"，**不填 abs**）⇒ 绝对寻址的装载站拿不到操作数，
 * 装载站预测一律退化成 0（本批靠"预测 vs 实际"自检在 25.77M 次观察里把这 45 万条抓出来的）。
 * 这里不改公共 dec()（P5b13 的三份表已按它出过数），只在本模块包一层将 abs 补全。 */
const dec=(ph)=>{ const d=ST.dec(ph);
  if(d.md==="a"&&d.abs===undefined){ d.abs=P[ph+1]|(P[ph+2]<<8);
    d.text=d.mn+" $"+d.abs.toString(16).padStart(4,"0"); }
  return d; };
const idxOf=new Map(routines.map((r,i)=>[r,i]));
const byWide=routines.map((r,i)=>i).sort((a,b)=>spanTotal(routines[b])-spanTotal(routines[a]));
const ownerOf=new Int32Array(P.length).fill(-1);
function spanTotal(r){ let t=0; for(const s of r.spans) t+=s[1]-s[0]; return t; }
for(const i of byWide){ const r=routines[i];
  for(const [lo,hi] of r.spans) for(let p=Math.max(lo,0);p<Math.min(hi,ownerOf.length);p++) ownerOf[p]=i; }
const routineAt=(ph)=>{ const i=(ph>=0&&ph<ownerOf.length)?ownerOf[ph]:-1; return i<0?null:routines[i]; };
const routineByName=new Map(routines.map(r=>[r.name,r]));
/* ── 写手指令扫描：只认"基址=$43 或 $45 的存储/RMW"，按寻址模式记数组归属 ───────── */
const CAND={0x95:{mn:"STA",md:"zpX",len:2,idx:"X"},0x96:{mn:"STA",md:"zpY",len:2,idx:"Y"},
  0x94:{mn:"STY",md:"zpX",len:2,idx:"X"},0x962:{},0x8d:{mn:"STA",md:"zp",len:2,idx:null},
  0x8e:{mn:"STX",md:"zp",len:2,idx:null},0x8c:{mn:"STY",md:"zp",len:2,idx:null},
  0x9d:{mn:"STA",md:"absX",len:3,idx:"X"},0x99:{mn:"STA",md:"absY",len:3,idx:"Y"},
  // 操作码勘正（本批踩坑）：6502 里 **E6=INC zp / F6=INC zp,X / C6=DEC zp / D6=DEC zp,X**，
  // 首版把 F6 当成标量 INC zp，于是 ph$ae63 的 `F6 43`（X=3 ⇒ 目标 $46）反解失败，
  // 还被误记成"标量 $43 的 RMW"。RMW 一次执行在总线上发**两条**写（先回写原值再写新值）。
  0xe6:{mn:"INC",md:"zp",len:2,idx:null},0xf6:{mn:"INC",md:"zpX",len:2,idx:"X"},
  0xc6:{mn:"DEC",md:"zp",len:2,idx:null},0xd6:{mn:"DEC",md:"zpX",len:2,idx:"X"}};
// 反解：给写后 PC 与目标地址＋寄存器，回找真正的写指令
function resolveWrite(ph,addr,a,x,y){
  const out=[];
  for(let l=2;l<=3;l++){ const ip=ph-l, op=P[ip]; const c=CAND[op];
    if(!c||!c.mn||c.len!==l) continue;
    const base=P[ip+1]; if(l===3&&P[ip+2]!==0x00) continue;
    const off=c.idx==="X"?x:c.idx==="Y"?y:0;
    if(((base+off)&0xff)===addr) out.push({ip,base,mn:c.mn,md:c.md,idx:c.idx,
      txt:c.mn+" $"+hex4(base).slice(2)+(c.idx?","+c.idx:"")});
  }
  return out;
}
/* ── 含 $43,x/$45,x 写指令的已证例程（静态超集；供动态层挂"决策分支"）───────────── */
function sitesIn(r){ const out=[];
  for(const [lo,hi] of r.spans) for(let ip=Math.max(lo,0);ip<Math.min(hi,hi,P.length-3);ip++){
    const c=CAND[P[ip]]; if(!c||!c.mn) continue;
    const base=P[ip+1]; if(c.len===3&&P[ip+2]!==0x00) continue;
    if(base===0x43||base===0x45||base===0x3c||base===0x6c)
      out.push({ip,base,txt:c.mn+" $"+hex4(base).slice(2)+(c.idx?","+c.idx:""),routine:r.name});
  }
  return out;
}
const writerRoutines=[]; const allSites=[];
for(const r of routines){ const s=sitesIn(r); if(!s.length) continue;
  writerRoutines.push(r); allSites.push(...s.map(x=>({...x,span:r.spans}))); }
/* 决策分支：这些例程段内的所有相对分支（md==="r"）*/
const BR=new Set(["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"]);
const branchOf=new Map();  // ph -> {routine, target}
const branchCount={};
for(const r of writerRoutines){ let n=0;
  for(const [lo,hi] of r.spans) for(let pc=Math.max(lo,0);pc<Math.min(hi,P.length-2);pc++){
    const d=ST.dec(pc); if(!BR.has(d.mn)) continue;
    if(d.target<0||d.target>=P.length) continue;
    branchOf.set(pc,{routine:r.name,target:d.target}); n++; pc+=d.len-1; }
  branchCount[r.name]=n; }

/* ── 写手"值来源"静态候选（纪律同 P5b13：候选不算证据，动态逐例预测命中才算）────
 * 从所在例程入口线性反汇编到写指令，回找最后一次给传输寄存器（A，或 STY 的 Y）赋值的
 * 指令；P5b13 的教训保留在码里——**传输指令(tya/tax/tay)晚于 lda/ldy 时以传输为准**。 */
const A_DEFS=new Set(["lda","ldx","ldy","tax","txa","tay","tya","pla","plp","adc","sbc","and","ora","eor","asl","lsr","rol","ror","dec","inc","iny","dey","inx","dex"]);
function feederOf(sitePh,reg){
  const r=routineAt(sitePh); if(!r) return null;
  const lo=r.spans.reduce((a,b)=>Math.min(a,b[0]),0x7fffffff);
  const ins=[]; for(let pc=lo;pc<=sitePh;){ const d=ST.dec(pc); ins.push(d); if(d.len>4) break; pc+=d.len; }
  const want=reg==="Y"?new Set(["ldy","tay"]):A_DEFS;
  const chain=ins.filter(i=>i.ph<sitePh&&want.has(i.mn));
  if(!chain.length) return {kind:"UNKNOWN",expr:"(体内无赋值指令)"};
  const back=chain.slice(-4); const d=back[back.length-1];
  const acc=back.filter(x=>["asl","lsr","rol","ror"].includes(x.mn)).pop();
  const ld=back.filter(x=>["lda","ldy"].includes(x.mn)).pop();
  const tr=(["tya","txa","tay"].includes(d.mn))?d:null;
  let src;
  if(tr&&(!ld||tr.ph>ld.ph)) src={kind:tr.mn==="tya"?"FROM_Y":(tr.mn==="tax"?"FROM_X":"FROM_Y"),expr:d.mn,pred:tr.mn==="tya"?"Y":"X"};
  // 自读改写：只要链上最后一次装载读的是 $43（abs,X / zp,X / zp 任一形态），后面紧跟的
  // ORA/AND/EOR/LSR 就按 pre 预测。首版只认 abs,X，把 $a026 的 LDA $43,X / ORA #$80
  // （zp,X 形态）误判成"从内存变量装载"，动态当场给反例。
  // （操作码模式字母勘正：本核 SPEC 里立即数模式是 "i" 不是 "c"——写错时 ORA #$80
  // 这条自读改写支永远不会命中，$a026 又被退回成"从内存变量装载"。）
  const reads43=(x)=>!!x&&x.ph<sitePh&&(
      (x.md==="A"&&x.abs===0x0043)||(x.md==="X"&&x.zp===0x0043)||(x.md==="z"&&x.zp===0x0043));
  if(ld&&acc&&ld.ph<acc.ph&&reads43(ld)) src={kind:"SELF_OP",self:acc.mn.toUpperCase(),expr:ld.text+"; "+acc.mn+" a",pred:"pre"};
  else if(ld&&["ora","and","eor","adc","sbc"].includes(d.mn)&&ld.ph<d.ph&&d.md==="i"&&reads43(ld))
    src={kind:"SELF_OP",self:d.mn.toUpperCase(),imm:d.imm,expr:ld.text+"; "+d.text,pred:"pre"};
  else if(ld&&(ld.md==="c"||ld.md==="i")) src={kind:"CONST",val:ld.imm,expr:"#$"+ld.imm.toString(16)};
  else if(ld&&ld.md==="B") src={kind:"TABLE_Y",abs:ld.abs,expr:"$"+ld.abs.toString(16)+",Y"};
  else if(ld&&ld.md==="A") src={kind:"TABLE_X",abs:ld.abs,expr:"$"+ld.abs.toString(16)+",X"};
  else if(ld&&ld.md==="J") src={kind:"IND_Y",zp:ld.zp,expr:ld.text};
  else if(ld&&ld.md==="I") src={kind:"IND_X",zp:ld.zp,expr:ld.text};
  else if(ld&&["z","X","Y"].includes(ld.md)) src={kind:"VAR",zp:ld.zp,mode:ld.md,expr:ld.text};
  else if(!ld&&["and","ora","eor","adc","sbc"].includes(d.mn)&&d.md==="i")
    // 例程体内没有给 A 赋值的指令，A 是调用方留下的：本例程只做一次位运算。
    // 这种源不能凭静态反汇编预测，必须挂例程入口取"入口 A"再算（动态层负责）。
    src={kind:"CALLER_A",self:d.mn.toUpperCase(),imm:d.imm,expr:"(A 来自调用方) "+d.text};
  else if(!ld) src={kind:"CALLER_A_BARE",expr:"(体内无装载指令，A/Y 由调用方留下)"};
  else src={kind:"OTHER",expr:(ld||d).text};
  if(src.kind==="CONST"){
    const regWant=reg==="Y"?"ldy":"lda";
    src.alts=[...new Set(ins.filter(i=>i.ph<sitePh&&i.mn===regWant&&i.md==="i").map(i=>i.imm))];
    src.armRule=true;   // 多臂分类链：单取最后一个常数当候选会跨分支出错（本批 ph$184af 即被动态否证）
  }
  src.defPh=(ld||d).ph; src.defText=back.map(x=>x.mn+" "+(x.text||"").replace(/^[a-z]+ +/,"")).join(" ; ");
  return src;
}

/* 臂装载值推断：若"最后一次 taken 且目标=写站"的分支之前紧跟着 <reg> #imm，
 * 则该臂的常数就是装载值。这条规则可由动态分支序列独立否证。 */
function armLoad(sitePh,reg,lastTakenPh){
  const r=routineAt(sitePh); if(!r||lastTakenPh==null) return null;
  const regWant=reg==="Y"?"ldy":"lda";
  let best=null;
  for(const [lo,hi] of r.spans) for(let pc=lo;pc<Math.min(lastTakenPh,hi);){
    const d=dec2(pc); if(d.ph<lo) {pc+=d.len;continue;}
    if(d.mn===regWant&&d.md==="i"&&(!best||d.ph>best.ph)) best={ph:d.ph,imm:d.imm};
    pc+=d.len; }
  return best;
}
const dec2=dec;

/* ── 装载站索引（P5b14 可裁决层）─────────────────────────────────────────────
 * 为什么要这一层：静态线性反汇编追"A 的最后一次定义者"会**跨分支取常数**——本批
 * ph$184af 就是这样被否证的（静态判 #$45，带内 11 次实测写的是 0x2D/0x33 两个臂）。
 * 换成可裁决形式：静态只**列出候选赋值指令**（装载站），动态层用 P5b12 定案的
 * "连续观察对"确认某个装载站真的执行过，再用**该指令自己的操作数**算预测值。
 * ⇒ "值从哪条指令来"与"该指令的取值语义"都变成逐例可证伪的命题，不用猜臂。
 * 键=下一条指令的 **phys** 址（onEnd 的 cpu.pc 是下一条待执行址，动态层拿
 * cpu.physOf(pc) 直接命中）。**这里绝不按 log 址建索引**：本带 mmc3.prg 逐帧在变
 * （实测 f3300=[4,5,14,15]，带内又出现 ph$10xxx/ph$18xxx 等不同 bank 的同名异体），
 * phys→log 是多对一，按 log 建索引会把 bank4 的执行记到 bank10 的候选站头上
 * （本批首跑就是这么造出一批假"预测≠观察"反例的）。 */
const DEFR={A:new Set(["lda","pla","tax","txa","tya","adc","sbc","and","ora","eor"]),
  Y:new Set(["ldy","tay","iny","dey"]),X:new Set(["ldx","inx","dex"])};
/* 本核 SPEC 的模式字母（本批逐个核过，别按 6502 手册习惯猜）：
 *   i=立即数 m=隐含(含 TXA/TAY/TYA/INX/DEY/PLA…) c=累加器(ASL/LSR/ROL/ROR A)
 *   z=zp X=zp,X Y=zp,Y a=abs A=abs,X B=abs,Y I=(zp,X) J=(zp),Y r=相对
 * ⇒ ASL/LSR/ROL/ROR 只有 md==="c" 才给 A 赋值；md==="a"/"A" 的是内存 RMW，不碰 A。
 * 本核没有累加器 INC A/DEC A（INC/DEC 只有内存形态）。 */
const ACC_OP=new Set(["asl","lsr","rol","ror"]);
const regOfDef=(d)=>{ if(d.md==="c"&&ACC_OP.has(d.mn)) return "A";
  const out=[]; if(DEFR.A.has(d.mn))out.push("A"); if(DEFR.Y.has(d.mn))out.push("Y");
  if(DEFR.X.has(d.mn))out.push("X"); return out.length===1?out[0]:null; };
function buildDefIndex(){
  const byNext=new Array(P.length).fill(null), seen=new Set(); let n=0;
  for(const r of routines) for(const [lo,hi] of r.spans)
    for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){
      if(seen.has(ph)) break; seen.add(ph);
      const d=dec(ph); if(d.len>4) break;
      const reg=regOfDef(d);
      if(reg){ const next=ph+d.len, slot=byNext[next];
        const rec={ph,next,reg,len:d.len,mn:d.mn,md:d.md,imm:d.imm,abs:d.abs,zp:d.zp,
          routine:r.name,txt:d.text,nx:null};
        if(!slot) byNext[next]=rec; else { let t=slot; while(t.nx) t=t.nx; t.nx=rec; }
        n++; }
      ph+=d.len; }
  return {byNext,n};
}

/* ── handler 选择子 → **静态运动尾通路**判定（P5b18 起用；P5b19 起两处共用同一份实现）───────
 * 为什么放这里：P5b18 发现「含运动尾的 handler 索引集合 M 换带不闭合」（advL3 多 4 个索引，
 * 占该带内核入口 319/1955）。要判断一个新索引是「真的另一条运动通道」还是「已登记例程的尾巴」，
 * 必须从向量表 `ph$80CA`（2×idx 索引，P5b9 勘正过缩放因子）走到例程，再在**指令边界**上找
 * `JSR/JMP $9E38`，或走到 `ph$9FBF`（该入口 jsr $a370 / jsr $9dfd / jsr $9e38 / rts，直线必到内核）。
 * 勘误（P5b18 踩过）：只扫本例程自己的 spans 会把**跨例程跳板**误判成「没有通路」——
 * idx 107/108 的尾巴是 `jmp ph$9a57`，而那两条指令落在 `state70_snd_9a31` 的 spans 里。
 * 所以跟跳板最多走 3 跳；只回答「能不能到」，不回答「每次路由是否都到」（那是 handler 自己的内部门）。*/
const MOTION_KERNEL=0x9e38, MOTION_TAIL9=0x9fbf, HANDLER_TABLE=0x80ca;
const handlerEntry=(idx)=>P[HANDLER_TABLE+2*idx]|(P[HANDLER_TABLE+2*idx+1]<<8);
function motionTailOf(idx){
  const entry=handlerEntry(idx), root=routineAt(entry);
  if(!root) return {idx,entry,name:"(向量未归属)",kind:"unattributed",hops:[],seen:[]};
  const seen=new Set(), chain=[], seenOrder=[];
  /* 返回值：null＝没找到；否则 {kind:"kernel"|"tail9"} */
  const walk=(r,depth)=>{
    if(seen.has(r.name)) return null;
    seen.add(r.name); seenOrder.push(r.name);
    for(const [a,b] of r.spans){ let ph=a;
      while(ph+3<=b){ const d=dec(ph);
        if(d.op===0x20||d.op===0x4c){ const t=P[ph+1]|(P[ph+2]<<8);
          if(t===MOTION_KERNEL){ chain.push(r.name+":ph$"+ph.toString(16)+"→$9E38"); return {kind:"kernel"}; }
          if(t===MOTION_TAIL9){ chain.push(r.name+":ph$"+ph.toString(16)+"→ph$9fbf(直线三连必到 $9E38)");
            return {kind:"tail9"}; }
          if(depth<3){ const sub=routineAt(t);
            if(sub&&sub.name!==r.name&&!seen.has(sub.name)){
              chain.push(r.name+":ph$"+ph.toString(16)+"→"+sub.name);
              const got=walk(sub,depth+1); if(got) return got;
              chain.pop(); } } }
        /* **相对分支的目标也是后继**（P5b19 补的第二类边）。不跟它会漏掉一整类尾巴：
         * idx 8 的 `slot_init_tail_b_83ad` 体内三条分支（bmi/bcs/bne ph$83de）都跳进下一条
         * 例程 `slot_init_tail_b_cold_83de`，而 JSR $9E38 在那条例程里（ph$83e4）——
         * 只跟 JSR/JMP 会把它判成「无尾」，与 P5b9 实测的「idx 8 路由 20 次、内核调用 20 次」矛盾。*/
        if(d.md==="r"){ const rel=P[ph+1], tgt=(ph+2+(rel<128?rel:rel-256))&0xffff;
          if(depth<3){ const sub=routineAt(tgt);
            if(sub&&sub.name!==r.name&&!seen.has(sub.name)){
              chain.push(r.name+":ph$"+ph.toString(16)+"分支→"+sub.name);
              const got=walk(sub,depth+1); if(got) return got;
              chain.pop(); } } }
        const last=ph; if(!(d.len>0)) break; ph+=d.len;
        if(ph===b && !["rts","jmp","brk","rti"].includes(d.mn)){
          /* span 末尾**直落**进下一条例程（这条边的存在本身由 span 边界给）*/
          const sub=routineAt(b);
          if(depth<3&&sub&&sub.name!==r.name&&!seen.has(sub.name)){
            chain.push(r.name+":ph$"+last.toString(16)+"直落→"+sub.name);
            const got=walk(sub,depth+1); if(got) return got; chain.pop(); } } } }
    return null; };
  const got=walk(root,0);
  return {idx,entry,name:root.name,kind:got?got.kind:"none",hops:chain,seen:seenOrder}; }

module.exports={P,p2log,hex4,routines,routineAt,routineByName,resolveWrite,sitesIn,armLoad,feederOf,
  writerRoutines,allSites,branchOf,branchCount,dec,ownerOf,CAND,DEFR,ACC_OP,regOfDef,buildDefIndex,
  motionTailOf,handlerEntry,MOTION_KERNEL,MOTION_TAIL9,HANDLER_TABLE};
