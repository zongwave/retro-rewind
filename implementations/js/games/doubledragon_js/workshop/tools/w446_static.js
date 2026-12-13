"use strict";
/* P5b63 静态层（一）：`$0446..$044F`（＝lo/mid 分类根守卫 `lda $0446,X` 的判定输入表）
 * 的**写形态名册**，按已证例程段做**对齐行走**，并给出 bank 归属。
 * 为什么要对齐行走而不是字节扫描（本层的立足点）：
 *   selector_static.js 的 sitesIn() 是**逐字节**扫描＋私有 CAND 表，两处问题会直接污染名册：
 *     ① CAND 把 0x8D/0x8E/0x8C 记成 `{md:"zp",len:2}`——6502 里这三条是**绝对寻址 3 字节**
 *        （`sta $0446` = `8D 46 04`）。len 记错 ⇒ 任何用 CAND 长度回找指令起始的反解
 *        （resolveWrite）对 abs 存储站**必然返回空**（本批实测：P5b63 recon 11 个站全部解析失败）；
 *        base 取 P[ip+1] ⇒ 对 `8D 46 04` 拿到 base=0x46，而它比较的是 8 位零页址 ⇒ 永不命中 $0446。
 *     ② 逐字节扫描会把数据字节当成指令（超集本身可用，但不能当"指令起始"用）。
 *   ⇒ 本层不重用那张 CAND 表：只用项目规范解码器 SS.dec() 从**段首对齐行走**，
 *     目标地址由解码器的 mn/md 判定；每条站再逐条**复解码自检**（dec 的 text 与记录一致）。
 * 目标判定口径（写死在码里，供复核）：
 *   md="a"  绝对：目标＝abs，精确；
 *   md="A"  绝对,X：槽域 X∈[0,7]（P5b10 的七槽扫描）⇒ 目标集 abs..abs+7；X∈[8,255] 另列 WIDE 类，
 *           不静默丢弃（"名册宽窄"必须是显式口径，不能是漏项）；
 *   md="z"/"X"/"Y" 零页直接寻址：目标 ≤ $FF，**结构上不可能**命中 $0446.. ⇒ 不入册（本文件末注明）；
 *   md="J" 等间接（`sta ($zp),Y`）：目标由运行期指针决定 ⇒ 入 ALIAS 类，登记指针零页对；
 *           动态层用**有效地址**钩子捕获这类写入，再回指到本类。
 * ★本层不改 selector_static／idiom／golden／已发表判据工具；不做玩法解释。
 * 纪律：不命名 R-MOVE-2／R-MOVE-3、不连 Game::tick()、不碰 implementations/rust/**。
 * 用法: node tools/w446_static.js [--lo 0x446] [--hi 0x44f] [--slotmax 7]
 *        [--json evidence/p5b63_w446_static_core.json] [--md evidence/p5b63_w446_static_core.md] */
const path=require("path"),fs=require("fs");
const WD=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const LO=NUM(arg("--lo","0x446")), HI=NUM(arg("--hi","0x44c")), SLOTM=NUM(arg("--slotmax","6"));
/* 档名由区间推导（不给手写标签留出错余地；区间表与 ledger 的注释同式）：
 *   core＝$0446..$044C 守卫在七槽扫描域内可读的全部字节
 *   adj  ＝$0446..$044F 邻域加宽（查 core 的 0 读数是不是被区间切出来的）
 *   edge ＝$0446..$0458 再外一档（实测写入量暴增，用来给"名册不声称覆盖整张表"留档） */
const PROF_BY_RANGE={"0446..044c":"core","0446..044f":"adj","0446..0458":"edge"};
const H4=(n)=>n.toString(16).padStart(4,"0");
const PROFILE=PROF_BY_RANGE[H4(LO)+".."+H4(HI)]||("custom:"+H4(LO)+".."+H4(HI));
const SS=require("./selector_static.js");
const P=SS.P;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const L4=(n)=>"log$"+Number(n).toString(16).padStart(4,"0");
const L=(ph)=>((ph>>13)&1)?0xA000+(ph&0x1FFF):0x8000+(ph&0x1FFF);   /* 与 selector_static.p2log 同式 */
const BANK=(ph)=>(ph>>13);                                           /* 8K 物理槽号＝bank 归属 */
/* 存储／RMW 助记符集合（写 RAM 的那一类；解码器给小写 mn） */
const STORE=new Set(["sta","stx","sty"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
/* 间接形态：解码器 md 里带 (zp) 语义的字母；由 SPEC 的字母表判定，命中即登记 ALIAS */
const INDIRECT_MD=new Set(["J","j","K","k","I"]);
const rows=[]; let walkBad=0, instrs=0, spans=0;
for(const r of SS.routines){ for(const [lo,hi] of r.spans){ spans++; let ph=lo;
  while(ph<hi&&ph<P.length){ let d; try{ d=SS.dec(ph); }catch(e){ walkBad++; break; }
    if(!(d.len>0)){ walkBad++; break; }
    instrs++;
    const mn=(d.mn||"").toLowerCase();
    if(STORE.has(mn)||RMW.has(mn)){
      /* 目标候选集：EXACT / INDEX(slot 域) / WIDE(需要运行期 X) / ALIAS(指针) / OUT */
      let cls=null,tgts=[],note="";
      if(d.md==="a"||d.md==="aa"){ const t=d.abs;
        if(t!==undefined&&t>=LO&&t<=HI){ cls="EXACT"; tgts=[t]; } }
      else if(d.md==="A"||d.md==="aax"||d.md==="aay"){ const b=d.abs;
        if(b!==undefined){ const inSlot=[],inWide=[];
          for(let x=0;x<256;x++){ const t=(b+x)&0xffff; if(t>=LO&&t<=HI){ (x<=SLOTM?inSlot:inWide).push(t); } }
          if(inSlot.length){ cls="INDEX_SLOT"; tgts=[...new Set(inSlot)]; }
          else if(inWide.length){ cls="WIDE_X"; tgts=[...new Set(inWide)];
            note="需 X>"+SLOTM+" 才命中（槽域外）"; } } }
      else if(INDIRECT_MD.has(d.md)){ cls="ALIAS";
        const pz=P[ph+1]; tgts=[]; note="指针 $"+pz.toString(16).padStart(2,"0")+":$"+((pz+1)&0xff).toString(16).padStart(2,"0")+"（目标运行期定）"; }
      else if(d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="i"||d.md==="imp"||d.md==="r"){ /* 结构上到不了 $0446.. */ }
      if(cls){ const rec={ph,log:L4(ph),bank:BANK(ph),mn,len:d.len,text:d.text,cls,
        tgt:tgts.map((t)=>"$"+t.toString(16).padStart(4,"0")),note,
        routine:r.name,domain:r.domain};
        /* 复解码自检：同一 ph 再解一次，text 必须一致（防止行走途中被数据带偏） */
        const d2=SS.dec(ph); if(d2.text!==d.text) rec.selfBad="复解码不一致:"+d2.text;
        rows.push(rec); }
    }
    ph+=d.len; } } }
rows.sort((a,b)=>a.ph-b.ph);
/* 逐字节非对齐扫描：只作"名册宽窄"的反证用，不作指令起始 */
const OP_STORE={0x8d:3,0x9d:3,0x8e:3,0x8c:3,0x9e:3,0x9c:3,0x91:2,0x85:2,0x95:2,0xee:3,0xce:3,0xfe:3};
let unaligned=0; const unalignedOnly=[];
const alignedSet=new Set(rows.map((r)=>r.ph));
for(let ip=0;ip<P.length-3;ip++){ const op=P[ip]; const len=OP_STORE[op]; if(!len) continue;
  const b=op===0x8d||op===0x9d||op===0x8e||op===0x8c||op===0x9e||op===0x9c||op===0xee||op===0xce||op===0xfe
    ?P[ip+1]|(P[ip+2]<<8):null;
  let hit=false;
  if(b!==null){ for(let x=0;x<256;x++) if(((b+x)&0xffff)>=LO&&((b+x)&0xffff)<=HI) hit=true; }
  if(!hit) continue; unaligned++;
  if(!alignedSet.has(ip)&&!SS.routineAt(ip)) unalignedOnly.push({ph:ip,txt:"op"+op.toString(16)}); }
/* 旧 CAND 层的失败证人（把"P5b14 名册为何不能直接拿来用"变成可跑的数字，不写成一句话）*/
const candFail=[];
for(const r of rows.filter((x)=>x.cls==="EXACT"||x.cls==="INDEX_SLOT")){
  const post=r.ph+r.len;
  const t=r.tgt.length?parseInt(r.tgt[0].slice(1),16):0;
  const res=SS.resolveWrite(post,t&0xff,0,0,0);
  if(!res.length) candFail.push({site:H5(r.ph),text:r.text,post:H5(post),zpForm:t&0xff}); }
const byCls={}; for(const r of rows) byCls[r.cls]=(byCls[r.cls]||0)+1;
const byRoutine={}; for(const r of rows){ const k=r.routine; (byRoutine[k]=byRoutine[k]||[]).push(H5(r.ph)+"/"+r.text); }
const out={profile:PROFILE,range:["$"+LO.toString(16),"$"+HI.toString(16)],slotMax:SLOTM,
  counts:{spans,instrs,stations:rows.length,byCls,walkBad,
    unalignedByteHits:unaligned,unalignedOutsideRoutines:unalignedOnly.length,
    resolveWriteFailOnAbsForms:candFail.length},
  stations:rows.map((r)=>({...r})),resolveWriteFailures:candFail,
  unalignedOutside:unalignedOnly.slice(0,60),
  note:{zpDirectExcluded:"零页直接寻址目标 ≤ $00FF，结构上不可能命中 $0446.. ⇒ 不入册",
    aliasNeedsRuntime:"ALIAS 类目标由运行期指针决定，归属须由动态层用有效地址捕获"}};
const jp=arg("--json",path.join(WD,"evidence/p5b63_w446_static_core.json"));
fs.writeFileSync(jp,JSON.stringify(out,null,1));
const md=[]; md.push("# P5b63 静态层：$"+LO.toString(16)+"..$"+HI.toString(16)+" 写形态名册（对齐行走＋bank 归属）\n");
md.push("\n口径：区间 "+out.range.join("..")+"，槽域 X∈[0,"+SLOTM+"]；已证例程 "+SS.routines.length+" 个 / "+spans+" 段 / 对齐指令 "+instrs+" 条。\n");
md.push("\n| 站 | log | bank(8K 槽) | 指令 | 类 | 目标 | 例程 |\n|---|---|---|---|---|---|---|\n");
for(const r of rows) md.push("| "+H5(r.ph)+" | "+r.log+" | "+r.bank+" | `"+r.text+"` | "+r.cls+" | "
  +(r.tgt.length?r.tgt.join(" "):"运行期")+" | "+r.routine+" |\n");
md.push("\n分类计数 "+JSON.stringify(byCls)+"；走段异常中断 "+walkBad+" 次。\n");
md.push("\n非对齐字节扫描命中 "+unaligned+" 处，其中不在任何已证例程内 "+unalignedOnly.length+" 处（只作宽窄反证，不作指令起始）。\n");
md.push("\n旧 CAND 反解（selector_static.resolveWrite）对 abs/absX 存储站解析失败 "+candFail.length+" 站（本层不复用它）。\n");
fs.writeFileSync(arg("--md",path.join(WD,"evidence/p5b63_w446_static_core.md")),md.join(""));
console.log(JSON.stringify(out.counts));
console.log("stations="+rows.length+" json="+jp);
