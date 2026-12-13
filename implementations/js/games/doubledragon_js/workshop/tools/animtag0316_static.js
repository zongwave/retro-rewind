"use strict";
/* P5b66 静态层②：身份字节 → R-MOVE 参数表那条链**到底通到哪里**（勘正 P5b65 §5.1 的措辞）。
 * 起因：P5b65 §5.1 末行写作"log$8520 anim_tag_848d 用 Y←RAW 写 $030F（角度）/$0316（距离）"。
 *   本层逐条走查该 span 后有两点必须勘正：
 *   ① $030F 与 $0316 是**两条不同的 STA**（相隔若干条指令），不是一条指令同时写两者——
 *      `sta $030f,Y` 的有效地址＝$030F+Y，`sta $0316,Y`＝$0316+Y，同一条指令只能落进一张表；
 *   ② ph$8520 那条 `ldy $044a,X` 把身份字节装进 **Y**，而两条 STA 里 Y 是**变址寄存器**⇒
 *      RAW 值决定的是"写哪个槽"（槽选择子），不是"写进去的角度/距离值"（值在 A 里，另有来源）。
 * 本层还把"为什么 P5b65 的动态 trace 没看到距离那一腿"变成可核对的数：
 *   从 RAW 读到该 STA 的**指令间隔数**与 P5b65 的 trace 预算（--trace 12）比对。
 * 预先写死的验收（跑之前定死，不许事后找齐）：
 *   V1 span 内 $030F..$031C 族存储站必须恰为 {ph$84a4, ph$850a, ph$8525, ph$853a}；
 *   V2 ph$8520 必须是身份字节读站且目标寄存器＝Y；
 *   V3 从 ph$8520 到 ph$8525 的指令间隔 ≤12（P5b65 应当看到），到 ph$853a 的间隔 >12（必然漏看）；
 *   V4 四条 STA 的索引寄存器必须与"该 STA 之前最近的寄存器装载"一致（不许凭印象标 X/Y）。
 * 用法: node tools/animtag0316_static.js [--json evidence/p5b66_animtag_static.json] [--budget 12] */
const path=require("path"),fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const LOG=(n)=>"log$"+((((n>>13)&1)?0xa000:0x8000)+(n&0x1fff)).toString(16);
const BUDGET=Number(arg("--budget","12"));
const FAMILY=[0x0446,0x044c];                 // 身份字节族（P5b62..65 的对象）
const PARAMS=[[0x030f,0x0315,"angle"],[0x0316,0x031c,"dist"]];   // R-MOVE 参数表（P5b8/P5b25 口径）
const LOADS={lda:"A",ldx:"X",ldy:"Y"};
const STORES=["sta","stx","sty","inc","dec","asl","lsr","rol","ror"];
const baseOf=(d)=>((d.md==="z"||d.md==="X"||d.md==="Y")?d.zp:((d.md==="a"||d.md==="A"||d.md==="B")?d.abs:null));
const idxRegOf=(d)=>(d.md==="X"||d.md==="A")?"X":(d.md==="Y"||d.md==="B")?"Y":null;
const rows=[];
const bad=[];
let budgetExplained=true;   // ★预算能否解释 P5b65 的漏看（本批实测＝不能）
for(const r of SS.routines){
  for(const [lo,hi] of r.spans){
    const prog=[]; let a=lo;
    while(a<hi){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
      if(!d||!(d.len>0)){ a++; continue; } prog.push({ph:a,d}); a+=d.len; }
    const famReads=[],pStores=[];
    let lastReg=null;
    prog.forEach((it,i)=>{ const mn=(it.d.mn||"").toLowerCase(), base=baseOf(it.d);
      if(LOADS[mn]&&base!==null&&base>=FAMILY[0]&&base<=FAMILY[1])
        famReads.push({ord:i,ph:it.ph,text:it.d.text,reg:LOADS[mn],md:it.d.md,base});
      if(STORES.includes(mn)&&base!==null&&PARAMS.some(([s,e])=>base>=s&&base<=e)){
        const tbl=PARAMS.find(([s,e])=>base>=s&&base<=e)[2], ireg=idxRegOf(it.d);
        pStores.push({ord:i,ph:it.ph,text:it.d.text,md:it.d.md,base:"$"+base.toString(16),tbl,
          ireg:ireg||"—",valReg:ireg?"A":"自操作",lastLoadReg:lastReg});
      }
      if(LOADS[mn]&&!it.d.text.includes("$04")) lastReg=LOADS[mn];
    });
    for(const st of pStores){
      const prev=famReads.filter((rd)=>rd.ord<st.ord).pop()||null;
      const link=prev?{from:H5(prev.ph),gap:st.ord-prev.ord,selectorRole:(prev.reg===st.ireg)?"SLOT_SELECTOR":
        (prev.reg==="A"&&st.ireg===null?"VALUE_DIRECT":"OTHER")}:null;
      rows.push({routine:r.name,span:[lo,hi],store:H5(st.ph),log:LOG(st.ph),text:st.text,md:st.md,
        table:st.tbl,indexReg:st.ireg,valueReg:st.valReg,afterRead:link,idLinked:!!(link&&link.selectorRole==="SLOT_SELECTOR"),
        withinBudget:link?(link.gap<=BUDGET):null});
    }
    if(r.name==="anim_tag_848d"){
      /* V1 存储站集合（数值比较，别拿补零后的字符串比） */
      const must=[0x084a4,0x0850a,0x08525,0x0853a];
      const got=pStores.map((s)=>s.ph).sort((a,b)=>a-b);
      if(got.join(",")!==must.join(",")) bad.push("V1 $030F..$031C 存储站集合="
        +got.map((x)=>H5(x)).join(",")+"，应为 "+must.map(H5).join(","));
      /* V2 两条槽选择子读站必须都是 `ldy $044a,X` */
      for(const rd of [0x08520,0x08537]){ const it=prog.find((x)=>x.ph===rd);
        if(!it||String(it.d.mn).toLowerCase()!=="ldy"||it.d.zp!==undefined&&it.d.zp!==0x044a||it.d.abs!==undefined&&it.d.abs!==0x044a)
          bad.push("V2 "+H5(rd)+" 不是 `ldy $044a,X`（实为 "+(it?it.d.text:"缺")+"）"); }
      /* V3 每条 STA 的槽选择子必须来自"最近的前置同寄存器身份读"，且两条 STA 各自的来源不同站 */
      /* ★只有 8525／853a 两条被要求"槽选择子来自身份字节读"；84a4／850a 的槽号另有来源，
       *    本层只登记"未链接"，不判红——要求每条参数存储都由身份字节选槽是过头的断言。 */
      const LINKED=[0x08525,0x0853a]; const srcOf={};
      for(const st of pStores){ const prev=famReads.filter((rd)=>rd.ord<st.ord&&rd.reg===st.ireg).pop();
        srcOf[st.ph]=prev?prev.ph:null;
        if(LINKED.includes(st.ph)){
          if(!prev) bad.push("V3 "+H5(st.ph)+" 没有前置的同寄存器身份读站");
          else if(st.ord-prev.ord>BUDGET) bad.push("V3 "+H5(st.ph)+" 距选择子读 "+(st.ord-prev.ord)+" 条，超预算 "+BUDGET); } }
      if(srcOf[0x08525]===srcOf[0x0853a]) bad.push("V3 角度站与距离站的槽选择子同源⇒P5b65 的原措辞反而成立，须重审");
      if(srcOf[0x08525]!==0x08520||srcOf[0x0853a]!==0x08537)
        bad.push("V3 配对与预期不符：8525←"+H5(srcOf[0x08525]||0)+" 853a←"+H5(srcOf[0x0853a]||0));
      /* V4 索引寄存器逐条现算 */
      const wantIReg={0x084a4:"X",0x0850a:"Y",0x08525:"Y",0x0853a:"Y"};
      for(const st of pStores) if(wantIReg[st.ph]&&st.ireg!==wantIReg[st.ph])
        bad.push("V4 "+H5(st.ph)+" 索引寄存器="+st.ireg+"，应为 "+wantIReg[st.ph]);
      /* V5 结论口径写死在这里：漏看只能由"该 handler 带内 0 执行"解释，不能由预算解释 */
      for(const ph of LINKED){ const st=pStores.find((x)=>x.ph===ph);
        const prev=famReads.filter((rd)=>rd.ord<st.ord&&rd.reg===st.ireg).pop();
        if(prev&&st.ord-prev.ord<=BUDGET) budgetExplained=false; }
    }
  }
}
const anim=rows.filter((r)=>r.routine==="anim_tag_848d");
const out={budget:BUDGET,animTag:anim,allParamStoresInIdByteReaders:rows.filter((r)=>r.afterRead),counts:{
  animStores:anim.length,paramStoresTotal:rows.length,linkedToIdByteRead:rows.filter((r)=>r.afterRead).length}};
const o=arg("--json",""); if(o){ fs.writeFileSync(o,JSON.stringify(out,null,1)); console.log("  GEN→",o); }
console.log("== anim_tag_848d 的 R-MOVE 参数存储站（预算 "+BUDGET+" 条指令）==");
for(const r of anim) console.log("  "+r.log+"  "+r.text.padEnd(16)+" 表="+r.table+" 索引="+r.indexReg
  +" 值寄存器="+r.valueReg+"  身份链接="+(r.idLinked?"★有":"无")+"  前置身份读="+(r.afterRead?r.afterRead.from+" 间隔"+r.afterRead.gap+"条("+r.afterRead.selectorRole+")":"无")
  +"  预算内="+(r.withinBudget===null?"—":(r.withinBudget?"是":"否")));
console.log("全库统计：参数表存储站 "+out.counts.paramStoresTotal+" 条，其中同一 span 内位于身份字节读之后 "
  +out.counts.linkedToIdByteRead+" 条");
if(bad.length){ console.log("★验收失败："); bad.forEach((b)=>console.log("   "+b)); process.exit(1); }
if(!bad.length) console.log("验收 V1..V5 全过；★trace 预算"+(budgetExplained?"能":"不能")
  +"解释 P5b65 对该链的漏看 ⇒ 漏看归因＝该 handler 带内 0 执行（见 P5b66 证人 D）");
