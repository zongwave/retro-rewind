"use strict";
/* P5b66 静态层：`$43,x`／`$c7,x` 写手名册（已证 spans 全覆盖走查；纯取证，零规则落地：
 * 不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，Rust 领域 crate 零改动，sabotage 零改动零 stage）。
 * 口径三条（每条都是踩过坑之后写死的）：
 *  ① 写形态集合**不手写 opcode 清单**：从本仓库 core/cpu/mos6502.js 的 SPEC 逐 opcode 反查
 *     （助记符∈WRSPEC）。P5b45 手写 F 表缺 14 个 opcode 的教训在前，条数还要与 P5b46 已发表
 *     的 39 条核对，漂了就打印出来（不静默）。
 *  ② 基址可算的寻址模式必须穷举：z／zp,X／zp,Y／abs／abs,X／abs,Y 六种全取基址。
 *     首版只认 z／zp,X／abs／abs,X 四种 ⇒ 会漏掉 P5b65 刚登记的 sta $43,Y 那类"经 Y 变址写回"站。
 *     间址 (zp,X)／(zp),Y 目标由运行期决定 ⇒ 单独登记成 alias 候选，不静默丢弃
 *     （P5b45/47 已证 ph$1fd7b sta ($4),Y 这类别名能落到任何零页地址）。
 *  ③ 判据打印与判定同源（P5b45 教训）：decFail／alias／逐模式计数全部现算，不许印常数。
 * 用法: node tools/tag43_static.js [--json evidence/p5b66_tag43_static.json] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
/* ── ① 写形态：SPEC 反查 ─────────────────────────────────────────────────── */
const WRSPEC=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const SPEC_SRC=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const mSpec=SPEC_SRC.match(/const SPEC=`([\s\S]*?)`;/);
if(!mSpec) throw new Error("取不到 core/cpu/mos6502.js 的 SPEC 表");
const TOK=mSpec[1].split("\n").flatMap((r)=>r.trim().split(/\s+/)).filter(Boolean);
if(TOK.length!==256) throw new Error("SPEC 条目数="+TOK.length+"，应为 256");
const MD={z:"zp",X:"zp",Y:"zp",a:"abs",A:"abs",B:"abs"};   // 基址可算的内存写形态
const IND={I:"(zp,X)",J:"(zp),Y"};                         // 目标运行期决定＝别名来源
const writeOpcodes=[],indWriteOpcodes=[];
for(let op=0;op<256;op++){ const e=TOK[op],i=e.indexOf(",");
  const mn=e.slice(0,i).toLowerCase(),md=e.slice(i+1);
  if(!WRSPEC.has(mn)) continue;
  if(MD[md]) writeOpcodes.push(op);
  else if(IND[md]) indWriteOpcodes.push(op);
  else if(md!=="c") throw new Error("SPEC 出现未归类的写形态 md="+md+" op=0x"+op.toString(16)); }
const P5B46=39, opTotal=writeOpcodes.length+indWriteOpcodes.length, opDrift=opTotal-P5B46;
/* ── 名册走查 ─────────────────────────────────────────────────────────────── */
/* ★基址口径：路由标签是一张 7 槽数组（$43..$49 与镜像 $c7..$cd），写手可以指向**任一槽**，
 *   所以名册必须按"基址落在族区间内"收，只收 $43/$c7 会把内槽写手整批漏掉
 *   （首跑实测：观测写站 101 个里 22 个在名册外，正是这类）。 */
const FAMS=[["t43",0x43,0x49],["c7",0xc7,0xcd]];
const famOf=(b)=>{ for(const [k,lo,hi] of FAMS) if(b>=lo&&b<=hi) return {k,inner:b>lo}; return null; };
const rows=[],alias=[],unexpected=[]; const seen=new Set();
let instr=0,decFail=0; const byMd={},byMn={},nonMem={};
for(const r of SS.routines){ for(const [lo,hi] of r.spans){
  let a=lo; while(a<hi){ let d; try{ d=SS.dec(a); }catch(e){ decFail++; a++; continue; }
  if(!d||!(d.len>0)){ decFail++; a++; continue; }
  instr++;
  const mn=(d.mn||"").toLowerCase();
  if(WRSPEC.has(mn)){
    byMn[mn]=(byMn[mn]||0)+1; byMd[d.md]=(byMd[d.md]||0)+1;
    if(IND[d.md]){
      if(famOf(d.zp)) alias.push({ph:a,len:d.len,text:(d.text||mn).trim(),mn,md:d.md,
        zp:d.zp,ind:IND[d.md],fam:famOf(d.zp).k,routine:r.name,bank:a>>14});
    }else if(MD[d.md]!==undefined){
      const base=d[MD[d.md]];
      const fam=base===undefined||base===null?null:famOf(base);
      if(fam&&!seen.has(a)){
        seen.add(a);
        rows.push({ph:a,len:d.len,text:(d.text||mn).trim(),mn,md:d.md,base,fam:fam.k,innerSlot:fam.inner,
          mayLeaveRange:(d.md==="X"||d.md==="Y"||d.md==="A"||d.md==="B"),
          xidx:(d.md==="X"||d.md==="A"),yidx:(d.md==="Y"||d.md==="B"),
          routine:r.name,bank:a>>14,log:"log$"+(a&0x1fff).toString(16)});
      }
    }else if(d.md==="c"||d.md==="m"){ nonMem[d.md]=(nonMem[d.md]||0)+1;
    }else unexpected.push({ph:a,mn,md:d.md,text:d.text});
  }
  a+=d.len;
} } }
if(unexpected.length) throw new Error("出现未登记的写寻址模式（会静默漏站）："+JSON.stringify(unexpected.slice(0,4)));
rows.sort((x,y)=>x.ph-y.ph); alias.sort((x,y)=>x.ph-y.ph);
/* ── 预先写死的验收①：名册与读站名册是两个键空间，不许互相冒名 ───────────────
 * P5b65 §5.1 那张表（log$9339／log$a23c／log$18496）记的是**读站**——"读数之后 12 条指令里
 * 出现了由读数当索引的写回"，站号取的是读指令自己。所以它们**不该**出现在本名册里；
 * 反过来，如果它们哪天解出来是存储指令，就说明 P5b65 那张表的站号口径变了，必须在这里报警。
 * （本批首跑正是用这三条把口径差异逼出来的：首版把它们当存储站验收 ⇒ 三条全 ✗。） */
const LOADS=new Set(["lda","ldx","ldy"]);
const p5b65Keys=[{ph:0x09339,who:"state28_partnerlock"},{ph:0x0a23c,who:"partner_load_a22b"},{ph:0x18496,who:"slot_selector_a_845c"}];
const keyBad=[];
for(const k of p5b65Keys){ let d=null; try{ d=SS.dec(k.ph); }catch(e){}
  if(!d||!LOADS.has(String(d.mn).toLowerCase()))
    keyBad.push(H5(k.ph)+" 解出 "+(d?d.mn:"解码失败")+"，不是读指令"); }
if(keyBad.length) throw new Error("P5b65 §5.1 的站号口径与本名册不再一致（读站被当成写站或反之）："+keyBad.join(" / "));
/* ── 预先写死的验收②：与两条已发表读数对账（漂了就是不认识这份 ROM） ─────────── */
const drift=[];
if(instr!==20761) drift.push("已证段解码指令数="+instr+"，P5b64 发表值 20761");
if(opTotal!==P5B46) drift.push("写形态 opcode="+opTotal+"，P5b46 发表值 "+P5B46);
if(decFail) drift.push("decFail="+decFail);
if(drift.length) throw new Error("口径漂移："+drift.join(" / "));
const SPANS=[]; for(const r of SS.routines) for(const [lo,hi] of r.spans) SPANS.push([lo,hi]);
SPANS.sort((a,b)=>a[0]-b[0]||b[1]-a[1]);
const out={note:"P5b66 $43,x/$c7,x 写手名册（已证 span 全走查；写形态由 SPEC 反查）",
  counts:{},spans:SPANS,rows,alias,
  audit:{instr,decFail,writeOpcodes:writeOpcodes.length,indWriteOpcodes:indWriteOpcodes.length,
    opTotal,opDrift,p5b46:P5B46,byMn,byMd,nonMem,p5b65ReadKeys:p5b65Keys,alias:alias.length}};
for(const [k,lo,hi] of FAMS){ const rs=rows.filter((r)=>r.fam===k);
  out.counts[k]={range:"$"+lo.toString(16)+"..$"+hi.toString(16),stations:rs.length,
    head:rs.filter((r)=>!r.innerSlot).length,inner:rs.filter((r)=>r.innerSlot).length,
    xidx:rs.filter((r)=>r.xidx).length,yidx:rs.filter((r)=>r.yidx).length,
    plain:rs.filter((r)=>!r.xidx&&!r.yidx).length,
    byMd:rs.reduce((o,r)=>{o[r.md]=(o[r.md]||0)+1;return o;},{})}; }
const o=arg("--json",""); if(o){ fs.writeFileSync(o,JSON.stringify(out,null,1)); console.log("  GEN→",o); }
console.log("ROSTER t43="+out.counts.t43.stations+"(头槽 "+out.counts.t43.head+"/内槽 "+out.counts.t43.inner
  +") c7="+out.counts.c7.stations+"(头槽 "+out.counts.c7.head+"/内槽 "+out.counts.c7.inner
  +"  alias="+alias.length+"  instr="+instr+"  decFail="+decFail
  +"  writeOp="+writeOpcodes.length+"+ind"+indWriteOpcodes.length
  +(opDrift===0?"（=P5b46 "+P5B46+" 条）":"（★与 P5b46 差 "+opDrift+"）"));
console.log("  逐模式写指令计数="+JSON.stringify(byMd)
  +"  非内存写形态跳过(立即/累加器)="+JSON.stringify(nonMem));
console.log("  P5b65 §5.1 三键均为读站（写站由本批动态普查给）="
  +p5b65Keys.map((k)=>H5(k.ph)+"✓").join(" "));
