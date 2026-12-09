"use strict";
/* P5b15 第二扫描环（族 B）索引空间静态层（取证，零规则落地）。
 * 要回答三件事，全部只到"归属/口径"，不到"领域规则"：
 *  [N1] 环2 环体里每一条索引访问落在哪几个字节上，以及与环1 已知 per-slot 数组基址的
 *       **±2 关系**（同一个 X，不同基址 = 不同的槽）。
 *  [N2] 族 B 那 14 个 STA $45,X 写站：从**动态实测入口**(ownEntry) 线性反汇编到写站，
 *       中间有没有给 X 赋值的指令 ⇒ 写站的 X 是"环2 圈计数器"还是"槽号(=LDX $3B/$19)"。
 *       这决定同一例程体内 $6C,x / $0316,x 到底指环1 的槽 X 还是槽 X+2。
 *  [N3/N4] $3E/$4A/$4C/$4D 的读者与写手清单（按 phys 归属到例程），以及
 *       "同一个例程同时用 $43,X 与 $6C,X" 的惯例见证站 ⇒ 槽↔子号映射按数组判，不按 X 判。
 * 纪律：phys 不按 log（本带 mmc3.prg 多对一）。候选≠证据，动态命中才算。
 * 用法: node tools/ring2_static.js [事件流.jsonl] */
const fs=require("fs");
const SS=require("./selector_static.js");
const P=SS.P, dec=SS.dec, p2log=SS.p2log, hex4=SS.hex4;
const SRC=process.argv[2]||"/tmp/sl.jsonl";
const L=fs.existsSync(SRC)?fs.readFileSync(SRC,"utf8").trim().split("\n").map(JSON.parse):[];
const pad=(s,n)=>String(s).padEnd(n," ");
const hx=(n,w=2)=>"$"+n.toString(16).padStart(w,"0");
const pad2=(s,n)=>String(s).padStart(n," ");

/* 环1 已证 per-slot 数组基址（X=槽号）。只登记**已有独立证据**的，别的都留 "?" */
const RING1={0x3c:"扫描门(P5b10 干预证 bit7 门控)",0x43:"handler 选择子(P5b9/P5b14+P5b15 M1 行为学)",
  0x6c:"状态字节(idiom entities 多处；本批复核其索引惯例)",0x316:"运动距离(R-MOVE 系列)",
  0x30f:"运动角度(R-MOVE-1 输入)",0xbf:"动画帧号(P5b13 装载索引)"};
const RING2_ENTRY=0x121d3, RING2_BODY=[0x121d3,0x12229];
const TARGNOTE={0x3e:"环2 圈头 BPL 门",0x45:"环2 选择子(=环1 $43,(X+2))",0x4c:"环2 圈头 AND #$43 门",0x6c:"状态字节",0x3c:"环1 门",0x43:"环1 选择子",0xbf:"动画帧号",0x316:"运动距离",0x30f:"运动角度"};

console.log("# P5b15 第二扫描环(族 B) 索引空间静态层　事件流="+(L.length?SRC:"(无)"));
console.log("## [N1] 环2 环体 phys$"+RING2_BODY[0].toString(16)+".."+RING2_BODY[1].toString(16)
  +"(log$"+p2log(RING2_BODY[0]).toString(16)+") 逐指令 + 索引访问落点");
{
  for(let ph=RING2_BODY[0];ph<RING2_BODY[1];){
    const d=dec(ph); if(!d||d.len>4) break;
    let note="";
    const zpIndexed=(d.mn.match(/^(lda|sta|ldx|stx|ldy|sty|inc|dec|cmp|and|ora|eor|adc|sbc|bit)$/));
    if(d.md==="X"||d.md==="Y"){ const b=d.zp, idx=d.md;
      const lo=b, hi=b+3;
      const rel=[]; for(const base of Object.keys(RING1).map(Number)){
        if(b===base) rel.push("＝环1 "+hx(base)+",(X) 槽X");
        else if(b===base+2) rel.push("＝环1 "+hx(base)+",(X+2) 槽X+2"); }
      note="  ⇒ X∈0..3 落 "+hx(lo)+".."+hx(hi)+(rel.length?"  【"+rel.join(" ; ")+"】":"");
    } else if((d.md==="A"||d.md==="B")&&d.abs<0x600){ const b=d.abs, idx=d.md==="A"?"X":"Y";
      note="  ⇒ "+idx+"∈0..3 落 "+hx(b)+".."+hx(b+3,4); }
    console.log("  "+pad("ph$"+ph.toString(16),11)+pad("log$"+p2log(ph).toString(16),11)+pad(d.text,26)+note);
    ph+=d.len; }
}
console.log("## [N2] 族 B 写站的 X 来源归属（从**动态实测入口** ownEntry 线性反汇编到写站）");
{
  const st=new Map();
  for(const e of L){ if(e.t!=="W") continue;
    if(!/^STA \$4[56]|^STA \$4[5-9],X|^STY \$4[3-9],X|^STA \$4[3-9],X/.test(e.txt)) continue;
    if(e.addr<0x43||e.addr>0x4d) continue;
    const k=e.txt+" @ph$"+e.ph.toString(16);
    let s=st.get(k); if(!s){ s={txt:e.txt,ph:e.ph,own:e.own,entry:e.ownEntry,n:0,xs:new Set(),
      addrs:new Set(),sel:new Set(),anc:new Set(),b7pre:new Set(),c:[]}; st.set(k,s); }
    s.n++; s.xs.add(e.x); s.addrs.add(e.addr); s.sel.add(e.addr-0x43); s.b7pre.add(e.b7pre);
    for(const c of [e.c0,e.c1]) if(c&&c.own) s.anc.add(c.own); }
  const XDEF=new Set(["ldx","tax","inx","dex","pla"]);
  const rows=[...st.values()].sort((a,b)=>b.n-a.n);
  for(const s of rows){
    const seq=[]; let xdef=null;
    if(s.entry!=null&&s.entry<s.ph) for(let ph=s.entry;ph<s.ph;){ const d=dec(ph); if(!d||d.len>4) break;
      if(XDEF.has(d.mn)) seq.push("ph$"+ph.toString(16)+" "+d.text);
      ph+=d.len; }
    else if(s.entry!=null) seq.push("(入口不在写站之前：多入口/中段入)");
    const kind=seq.length?"体内有 X 赋值":"调用方传入";
    console.log("  "+pad(s.txt,14)+pad("ph$"+s.ph.toString(16),11)+pad(s.own,30)+"n="+pad2(s.n,4)
      +" X={"+[...s.xs].join(",")+"} 落点={"+[...s.addrs].map(a=>hx(a)).join(",")+"} 槽={"
      +[...s.sel].join(",")+"} "+kind+(seq.length?"  ["+seq.join(" / ")+"]":"")
      +"  祖先="+[...s.anc].join("|"));
  }
  const mixed=rows.filter(s=>[...s.xs].every(v=>v<=1)&&[...s.sel].every(v=>v>=2));
  console.log("  ⇒ 带内 "+mixed.length+"/"+rows.length+" 站的 X 只取 0/1 且落点槽≥2"
    +"；这些站的 X 若为调用方传入，则它**就是环2 的圈计数器**（环体 X=0..3，$3B=X+2）。");
}
console.log("## [N3] 索引惯例见证：同一体内既写 $43/$45 系又写 $6C,x 的例程，各自 X 从哪来");
{
  const byR=new Map();
  for(const r of SS.routines) for(const [lo,hi] of r.spans){
    for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){ const d=dec(ph); if(d.len>4) break;
      if(d.md==="X"&&d.zp!==undefined){ const b=d.zp;
        let g=byR.get(r.name); if(!g){ g={r,sets:new Map()}; byR.set(r.name,g); }
        g.sets.set(d.mn+" "+hx(b)+",X",1); }
      ph+=d.len; } }
  const rows=[];
  for(const {r,sets} of byR.values()){ const k=[...sets.keys()];
    const has45=k.some(t=>/\$45,X|\$46,X/.test(t)), has43=k.some(t=>/\$43,X|\$47,X/.test(t));
    const has6c=k.some(t=>/\$6c,X/.test(t));
    if(!(has45||(has43&&has6c))) continue;
    let ldx3b=false, ldx19=false, anyLdx=[];
    for(const [lo,hi] of r.spans) for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){ const d=dec(ph); if(d.len>4) break;
      if(d.mn==="ldx"){ anyLdx.push(d.text); if(d.md==="z"&&d.zp===0x3b) ldx3b=true; if(d.md==="z"&&d.zp===0x19) ldx19=true; }
      if(d.mn==="ldy"&&d.md==="z"&&d.zp===0x3b) anyLdx.push(d.text);
      ph+=d.len; }
    rows.push({name:r.name,has45,has43,has6c,ldx3b,ldx19,ldx:[...new Set(anyLdx)].slice(0,4),k:k.slice(0,10)}); }
  rows.sort((a,b)=>(b.has45-a.has45)||(b.has6c-a.has6c)||a.name.localeCompare(b.name));
  for(const v of rows.slice(0,40))
    console.log("  "+pad(v.name,34)+" $45系="+(v.has45?"Y":".")+" $43系="+(v.has43?"Y":".")+" $6C,X="+(v.has6c?"Y":".")
      +" LDX$3B="+(v.ldx3b?"Y":".")+" LDX$19="+(v.ldx19?"Y":".")+"  LDX: "+v.ldx.join(" / ")+"   访问:"+v.k.join(" "));
  console.log("  （共 "+rows.length+" 个候选见证例程，打印前 40）");
}
console.log("## [N3b] 关键见证例程逐指令（X 赋值处与索引访问**按程序顺序**并列 ⇒ 哪一段在子号空间、哪一段在槽号空间）");
{
  const NAMES=["slot_service_a470","gate11_ladder_dispatch_a92f","engage_state_net_b716","timer_pair_gate_b83c","pair_state1_ac0a"];
  const XDEF=new Set(["ldx","tax","inx","dex","pla"]);
  for(const nm of NAMES){ const r=SS.routineByName.get(nm); if(!r){ console.log("  ("+nm+" 未注册)"); continue; }
    console.log("  ### "+nm+"  entry=ph$"+r.entry.toString(16)+" log$"+p2log(r.entry).toString(16)+" spans="+r.spans.map(x=>"ph$"+x[0].toString(16)+"..ph$"+x[1].toString(16)).join(","));
    let cap=90;
    for(const [lo,hi] of r.spans) for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4)&&cap>0;){
      const d=dec(ph); if(!d||d.len>4) break; cap--;
      let note="";
      if(d.md==="X"||d.md==="Y"){ const b=d.zp, iv=d.md; const rel=[];
        for(const base of Object.keys(RING1).map(Number)){
          if(b===base) rel.push("环1 "+hx(base)+",("+iv+")");
          else if(b===base+2) rel.push("环1 "+hx(base)+",("+iv+"+2)"); }
        note="  ["+iv+"∈0..3→"+hx(b)+".."+hx(b+3)+(iv==="X"?"]":"] ") + (rel.length?" 【"+rel.join(" ; ")+"】":""); }
      else if((d.md==="A"||d.md==="B")&&d.abs<0x600) note="  ["+ (d.md==="A"?"X":"Y") +"∈0..3→"+hx(d.abs,4)+".."+hx(d.abs+3,4)+"]";
      if(XDEF.has(d.mn)) note+="  ★X 改写";
      console.log("    "+pad("ph$"+ph.toString(16),11)+pad(d.text,26)+note);
      ph+=d.len; }
  }
}
console.log("## [N5] 族 B 用到的基址 b，其 **b−2 孪生基址**在 ROM 里是否也被 X/Y 索引访问（块平移假设的可证伪检验）");
{
  const bases=new Map();
  const FAM=/^(behave|pair_|flip_|engage_|class_gate|state80_pair|sub_geom_band|timer_pair_gate|timer_stage|main_slot_scan|slot_service|gate11_ladder|rts_lander|behav_|sub_ptype|behave)/;
  for(const r of SS.routines){ const fam=FAM.test(r.name);
    for(const [lo,hi] of r.spans) for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){ const d=dec(ph); if(d.len>4) break;
      if(d.md==="X"||d.md==="Y"){ const b=d.zp; let g=bases.get(b); if(!g){ g={famB:0,famA:0,rB:0,rA:0}; bases.set(b,g); }
        if(fam){ g.famB++; g.rB++; } else { g.famA++; g.rA++; } }
      ph+=d.len; } }
  const fb=[...bases.entries()].filter(([,g])=>g.famB>0).sort((a,b)=>b[1].famB-a[1].famB);
  for(const [b,g] of fb.slice(0,24)){ const t=bases.get(b-2);
    console.log("  base="+hx(b)+" 族B访问="+pad2(g.famB,3)+(t?"  −2 孪生 "+hx(b-2)+" 存在：族A "+pad2(t.famA,4)+" 站 / 族B "+pad2(t.famB,4)+" 站"
      :"  −2 孪生 "+hx(b-2)+" **无任何 X/Y 索引访问**")+(TARGNOTE[b]?"　※"+TARGNOTE[b]:"")); }
}
console.log("## [N6] 状态字节候选基址 $6A / $6C（含对照 $43/$45/$3C/$3E）逐访问站的 X 来源归属"
  +"\n * 目的：判「槽号索引的数组」到底是哪一组基址。X 来源按**所在例程体内**的 LDX 判："
  +"$3B＝环1 槽号(环1 扫描器与 ring2 换算后的桥)，$19＝运动槽号，#imm＝常数，无＝调用方传入。");
{
  const T=[0x6a,0x6c,0x43,0x45,0x3c,0x3e];
  const FAM=/^(behave|pair_|flip_|engage_|class_gate|state80_pair|sub_geom_band|timer_pair_gate|timer_stage|main_slot_scan|slot_service|gate11_ladder|rts_lander|behav_|sub_ptype|behave)/;
  for(const b of T){
    const rows=[];
    for(const r of SS.routines){ let ldx=[];
      for(const [lo,hi] of r.spans) for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){ const d=dec(ph); if(d.len>4) break;
        if(d.mn==="ldx") ldx.push(d.md==="z"?(d.zp===0x3b?"$3b":(d.zp===0x19?"$19":hx(d.zp))):d.text.replace(/^ldx +/,"#"));
        ph+=d.len; }
      ldx=[...new Set(ldx)];
      const tag=ldx.length?("LDX "+ldx.join("/")):"X=调用方";
      for(const [lo,hi] of r.spans) for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){ const d=dec(ph); if(d.len>4) break;
        if((d.md==="X"||d.md==="Y")&&d.zp===b) rows.push({r:r.name,fam:FAM.test(r.name)? "B":"A",mn:d.mn,ph,tag});
        ph+=d.len; } }
    const cnt={A:new Map(),B:new Map()};
    for(const x of rows){ const m=cnt[x.fam]; m.set(x.tag,(m.get(x.tag)||0)+1); }
    console.log("  base="+hx(b)+" 访问 "+rows.length+" 站  族A="+rows.filter(x=>x.fam==="A").length
      +" 族B="+rows.filter(x=>x.fam==="B").length);
    for(const f of ["A","B"]) if(cnt[f].size)
      console.log("      族"+f+" X 来源分布: "+[...cnt[f].entries()].sort((p,q)=>q[1]-p[1]).map(([t,c])=>t+"×"+c).join("  "));
  }
}
console.log("## [N7] **位置感知**的 X 空间归属：每个访问站回找本例程内**它之前**最后一条给 X 赋值的指令");
{
  const T={0x6a:"状态候选A",0x6c:"状态候选C",0x3e:"环2 门",0x45:"环2 选择子",0x3c:"环1 门",0x43:"环1 选择子",
    0xc1:"帧号候选C1",0xbf:"帧号候选BF",0x4c:"标志C",0x4a:"标志A",0x79:"坐标79",0x77:"坐标77"};
  const FAM=/^(behave|pair_|flip_|engage_|class_gate|state80_pair|sub_geom_band|timer_pair_gate|timer_stage|main_slot_scan|slot_service|gate11_ladder|rts_lander|behav_|sub_ptype|behave)/;
  const XDEF=new Set(["ldx","tax","inx","dex","pla"]);
  const cls=(chain)=>{ const last=chain[chain.length-1];
    if(!last) return "调用方传入(沿外层 X)";
    if(last.mn==="ldx"&&last.md==="z"&&last.zp===0x3b) return "★槽号 X←$3B";
    if(last.mn==="ldx"&&last.md==="z"&&last.zp===0x19) return "运动槽号 X←$19";
    if(last.mn==="tax") return "现场恢复 tax(回到 txa/pha 之前那份 X)";
    if(last.mn==="ldx"&&last.md==="i") return "常数 X←#"+last.imm.toString(16);
    if(last.mn==="ldx") return "其它装载 "+last.text.trim();
    return "其它 "+last.mn; };
  const agg=new Map();
  for(const r of SS.routines){
    for(const [lo,hi] of r.spans){ const chain=[];
      for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){ const d=dec(ph); if(d.len>4) break;
        if((d.md==="X"||d.md==="Y")&&T[d.zp]!==undefined&&d.md==="X"){
          const fam=FAM.test(r.name)?"B":"A"; const k=hx(d.zp)+"|族"+fam+"|"+cls(chain);
          const g=agg.get(k)||{n:0,r:new Map()}; g.n++; g.r.set(r.name,(g.r.get(r.name)||0)+1); agg.set(k,g); }
        if(XDEF.has(d.mn)) chain.push(d);
        ph+=d.len; } }
  }
  for(const b of Object.keys(T).map(Number)){
    const rows=[...agg.entries()].filter(([k])=>k.startsWith(hx(b)+"|")).sort((x,y)=>y[1].n-x[1].n);
    if(!rows.length) continue;
    console.log("  "+hx(b)+" ("+T[b]+")");
    for(const [k,g] of rows){ const [,f,c]=k.split("|");
      console.log("      "+f+"  "+pad(c,34)+" 站点="+pad2(g.n,3)+"  "+[...g.r.keys()].slice(0,4).join(" ")+(g.r.size>4?" …(+"+(g.r.size-4)+")":"")); }
  }
}
console.log("## [N8] 按**物理 bank** 客观复核『两条写手家族』：同一基址的访问站落在哪个 phys bank");
{
  const T=[0x3c,0x3e,0x43,0x45,0x4a,0x4c,0x6a,0x6c,0x77,0x79,0xbf,0xc1];
  const hit=new Map();
  for(const r of SS.routines) for(const [lo,hi] of r.spans)
    for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){ const d=dec(ph); if(d.len>4) break;
      if(d.md==="X"&&T.includes(d.zp)){ let g=hit.get(d.zp); if(!g){ g=new Map(); hit.set(d.zp,g); }
        const bk="ph$bank"+(ph>>13).toString(16); g.set(bk,(g.get(bk)||0)+1); }
      ph+=d.len; }
  for(const b of T){ const g=hit.get(b); if(!g) continue;
    console.log("  base="+hx(b)+"  "+[...g.entries()].sort((p,q)=>q[1]-p[1]).map(([k,v])=>k+"×"+v).join("  ")); }
}
console.log("## [N4] $3E/$4A/$4B/$4C/$4D 的全 ROM 访问清单（按 phys 归属例程）");
{
  const TARG={0x3e:"环2 圈头读它做 BPL 门",0x4a:"",0x4b:"",0x4c:"环2 读它 AND #$43 做门",0x4d:""};
  const acc=new Map();
  for(const r of SS.routines) for(const [lo,hi] of r.spans)
    for(let ph=Math.max(lo,0);ph<Math.min(hi,P.length-4);){ const d=dec(ph); if(d.len>4) break;
      if((d.md==="X"||d.md==="Y")&&TARG[d.zp]!==undefined){
        const k=d.mn+" "+hx(d.zp)+","+d.md; let a=acc.get(k); if(!a){ a={n:0,rs:new Map()}; acc.set(k,a); }
        a.n++; a.rs.set(r.name,(a.rs.get(r.name)||0)+1); }
      ph+=d.len; }
  for(const [k,a] of [...acc.entries()].sort((x,y)=>y[1].n-x[1].n)){
    const base=parseInt(k.split(" ")[1].slice(1),16);
    console.log("  "+pad(k,14)+" 静态站点数="+pad2(a.n,4)+" 涉及例程="+a.rs.size
      +"  base−2="+hx(base-2)+"(环1 侧同名数组?)  top: "
      +[...a.rs.entries()].sort((p,q)=>q[1]-p[1]).slice(0,5).map(([n,c])=>n+"×"+c).join(" ")); }
}
