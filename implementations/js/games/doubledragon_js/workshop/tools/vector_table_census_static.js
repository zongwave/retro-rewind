"use strict";
/* P5b69 辅助（纯静态）：把两条分派链的 handler 向量表整表逐槽读出来，按 ROM 实字节分类。
 * ★不跑带、不碰机器状态，只读 prg 字节＋idiom 名册的 spans ⇒ 与动态取证互不相干，
 *   用来解释「动态里为什么会出现 tgt≠例程首址」这类形状，不作任何行为断言。
 * 分类：head（表项＝名册区间首址）／inner_rts（表项落在名册区间内部且该址实字节是 $60 RTS）／
 *       inner_other（区间内部但不是 RTS）／unlabelled（不在任何名册区间内）／
 *       outside（表项不在 $8000..$9FFF 程序窗口内，即这一槽不是可派发目标）。
 * 用法: node tools/vector_table_census_static.js [--json out.json] */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."),DD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const prg=require("./rom_image.js").readRom([]).subarray(16);
const rows=require(path.join(DD,"idiom/index.js")).flatMap(d=>d.routines||[]);
const lab=(ph)=>{ for(const r of rows) for(const [lo,hi] of (r.spans||[])) if(ph>=lo&&ph<hi) return {name:r.name,head:lo}; return null; };
const H4=(n)=>"$"+n.toString(16).padStart(4,"0"),H5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const out={};
for(const [chain,base,physBase] of [["C6",0x080ca,0x08000],["C12",0x180a4,0x18000]]){
  const ent=[]; const kind={}; const tgtCount={}; const labelCount={};
  for(let idx=0;idx<128;idx++){
    const p=base+2*idx, raw=prg[p]|(prg[p+1]<<8);
    const inWin=(raw>=0x8000&&raw<=0x9fff);
    const tgt=inWin?0x8000+(raw&0x1fff):raw;
    const tph=physBase|(tgt&0x1fff), L=inWin?lab(tph):null;
    let k="outside";
    if(inWin&&!L) k="unlabelled";
    else if(inWin&&tgt===(0x8000|(L.head&0x1fff))) k="head";
    else if(inWin&&prg[tph&0x3ffff]===0x60) k="inner_rts";
    else if(inWin) k="inner_other";
    kind[k]=(kind[k]||0)+1;
    if(inWin){ tgtCount[H4(tgt)]=(tgtCount[H4(tgt)]||0)+1;
      if(L) labelCount[L.name]=(labelCount[L.name]||0)+1; }
    ent.push({idx,raw:H4(raw),tgt:inWin?H4(tgt):null,phys:inWin?H5(tph):null,kind:k,
      label:L?L.name:null,suffix:L?/_[0-9a-f]{4}$/.test(L.name):null,head:L?H4(0x8000|(L.head&0x1fff)):null,
      byteAtTgt:inWin?"$"+prg[tph&0x3ffff].toString(16).padStart(2,"0"):null});
  }
  out[chain]={tableBase:"ph$"+base.toString(16),slots:128,kind,
    distinctTargets:Object.keys(tgtCount).length,tgtCount,
    repeated:Object.entries(tgtCount).filter(([,n])=>n>1).sort((a,b)=>b[1]-a[1]).slice(0,8),
    labelsDistinct:Object.keys(labelCount).length,labelCount,
    inner:Object.entries(kind).filter(([k])=>k.startsWith("inner")).map(([k,v])=>k+"="+v),
    entries:ent};
}
const j=JSON.stringify(out);
if(arg("--json")) fs.writeFileSync(arg("--json"),j);
for(const c of ["C6","C12"]){ const R=out[c];
  console.log(c+" 表 "+R.tableBase+" 128 槽：分类 "+JSON.stringify(R.kind)
    +"｜去重目标 "+R.distinctTargets+" 个｜去重标签 "+R.labelsDistinct+" 个");
  console.log("   重复目标 top "+JSON.stringify(R.repeated));
  const io=R.entries.filter((e)=>e.kind.startsWith("inner")).slice(0,4);
  for(const e of io) console.log("   inner 例 idx="+e.idx+" 表项 "+e.raw+"→tgt "+e.tgt+"（"+e.phys+" 实字节 "+e.byteAtTgt+"）标签 "+e.label+" 首址 "+e.head);
}
