"use strict";
/* P5b121b $0361,x／$1C 装载链的静态层（纯静态·只读 ROM 文件序＋idiom 例程表，不跑机器，零改动）
 *
 * 问：P5b120 把 `mode_state_remap_89b3` 的唯一断点收敛到细判 `$0361,x&$7F==5`。
 *     那么"$0361,x 由谁写、写值的来源是什么"在静态上有多少候选站？
 * 口径（与 P5b115/P5b120b 一致）：
 *   · 全文线性扫裸字节 ⇒ **候选站点**，数据字节巧合无法排除；动态归属以 p121 写手通道为准。
 *   · phys＝blob[16:] 偏移；log＝raw 视口名（同名异体见 P5b5/P5b10，不作逻辑址引用）。
 *   · 数组归属只认**写指令自己的寻址形态**，不按地址区间猜（P5b14 血泪）。
 *   · 绝对变址（A/B）的可达区间＝base..base+255（$0361 在页内 ⇒ 不受跨页回绕影响）。
 *   · `lda #imm` 常数只从**正向**自例程入口反汇编的窗口里取，且窗口内若含分支则标 nonlinear
 *     （线性窗口≠真实路径 ⇒ 常数候选不可当臂值，见 P5b14 armRule 教训）。
 * 用法: node tools/p121b_st61_static.js [--band=0361,0367] [--zp=1c] [--dump=文件]
 */
const path=require("path"),fs=require("fs");
const SS=require("./selector_static.js");
const P=SS.P;
const argv=process.argv.slice(2),arg=(n,d)=>{const k="--"+n+"=",i=argv.indexOf(k);return i>=0?argv[i].slice(k.length):d;};
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const BLO=parseInt((arg("band","0361,0367")||"").split(",")[0],16);
const BHI=parseInt((arg("band","0361,0367")||"").split(",")[1],16);
const ZPC=parseInt(arg("zp","1c"),16);
const ST=new Set(["sta","stx","sty"]);
const RD=new Set(["lda","ldx","ldy","cmp","bit"]);
/* ── 站点枚举：只认寻址形态能落到 [BLO,BHI] 的存储指令 ─────────────────────── */
const SLOT_MAX=parseInt(arg("slotmax","7"),10);      // 扫描环槽号上界（P5b12 每 tick 扫 7 槽）
function reach(d){                                   // → {cls,fixed,delta,xlo,xhi} | null
  if(d.md==="a") return (d.abs>=BLO&&d.abs<=BHI)?{cls:"A_direct",fixed:d.abs,delta:"0",xlo:0,xhi:0}:null;
  if(d.md==="A"||d.md==="B"){
    if(d.abs>BHI||d.abs+255<BLO) return null;
    const xlo=Math.max(0,BLO-d.abs),xhi=Math.min(255,BHI-d.abs);
    return {cls:(xlo<=SLOT_MAX?"B_slotplausible":"C_farindex"),fixed:d.abs,
      delta:"X="+xlo+".."+xhi,xlo,xhi}; }
  return null; }
const sites=[],readers=[];
for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip); if(!d||d.len>3) continue;
  const r=reach(d); if(!r) continue;
  if(!ST.has(d.mn)&&!RD.has(d.mn)) continue;
  const row={ip,cls:r.cls,txt:d.text,mn:d.mn,md:d.md,fixed:h4(r.fixed),delta:r.delta,
    rout:(SS.routineAt(ip)||{}).name||"(未在册)",
    sig:(()=>{const s=[];for(let k=0;k<8;k++)s.push(P[ip+k]);
      let n=0;for(let q=0;q<P.length-8;q++){let ok=1;for(let k=0;k<8;k++)if(P[q+k]!==s[k]){ok=0;break;}if(ok)n++;}return n;})()};
  (ST.has(d.mn)?sites:readers).push(row); }
/* ── $1C 零页写手（喂 $0361,x 的那一格；P5b120 记 ph$102e6 的 lda $1c）────────── */
const zp=[];
for(let ip=0;ip<P.length-2;ip++){ const d=SS.dec(ip); if(!d||d.len>2) continue;
  if(!ST.has(d.mn)) continue;
  const hit=(d.md==="z"&&d.zp===ZPC)||(d.md==="X"&&d.zp===ZPC)||(d.md==="Y"&&d.zp===ZPC);
  if(!hit) continue;
  zp.push({ip,txt:d.text,mn:d.mn,md:d.md,idx:d.md==="X"?"X":d.md==="Y"?"Y":null,
    rout:(SS.routineAt(ip)||{}).name||"(未在册)"}); }
/* ── 正向窗口：自例程入口线性反汇编到站点，取末尾 N 条 ＋ 窗口内 lda #imm 候选 ── */
function window(ip,n){ const r=SS.routineAt(ip); if(!r) return {window:null,note:"无例程在册"};
  const lo=r.spans.reduce((a,b)=>Math.min(a,b[0]),0x7fffffff);
  const ins=[]; let pc=lo,over=false;
  while(pc<ip&&ins.length<400){ const d=SS.dec(pc); if(!d||d.len>4){over=true;break;}
    ins.push(d); pc+=d.len; }
  const win=ins.slice(-n);
  const consts=[...new Set(ins.filter(x=>x.ph<ip&&["lda","ldx","ldy"].includes(x.mn)&&x.md==="i").map(x=>x.mn+" #"+h2(x.imm)))];
  const lastLoad=[...ins].reverse().find(x=>x.ph<ip&&["lda","ldx","ldy"].includes(x.mn))||null;
  return {rout:r.name,entry:h5(r.entry),
    nonlinear:ins.some(x=>["bpl","bmi","bvc","bvs","bcc","bcs","bne","beq","jmp","jsr","rts","bra"].includes(x.mn)),
    truncated:over||pc<ip,
    consts, lastLoad:lastLoad?{ph:h5(lastLoad.ph),txt:lastLoad.text}:null,
    window:win.map(x=>h5(x.ph)+"  "+x.bytes+"  "+x.text)}; }
for(const row of sites) if(row.cls!=="C_farindex") Object.assign(row,window(row.ip,7));
for(const row of zp) Object.assign(row,window(row.ip,5));
const OUT={schema:"dd2-p5b121b-static-loader/v1",band:h4(BLO)+".."+h4(BHI),zp_cell:h4(ZPC),
  caveat:"裸字节线性扫＝候选站点（数据巧合不可排除）；raw 视口名≠运行期逻辑址；consts 只在窗口线性时才有意义。",
  write_sites:sites.filter(x=>x.cls!=="C_farindex"),write_count:sites.length,
  write_class_count:{A:sites.filter(x=>x.cls==="A_direct").length,
    B:sites.filter(x=>x.cls==="B_slotplausible").length,
    C:sites.filter(x=>x.cls==="C_farindex").length},
  C_farindex_sites:sites.filter(x=>x.cls==="C_farindex").map(x=>({ip:x.ip,txt:x.txt,delta:x.delta,rout:x.rout})),
  read_sites:readers.filter(x=>x.cls!=="C_farindex").map(x=>({ip:x.ip,cls:x.cls,txt:x.txt,mn:x.mn,md:x.md,fixed:x.fixed,delta:x.delta,rout:x.rout})),
  read_count:readers.length,
  read_class_count:{A:readers.filter(x=>x.cls==="A_direct").length,
    B:readers.filter(x=>x.cls==="B_slotplausible").length,
    C:readers.filter(x=>x.cls==="C_farindex").length},
  zp_sites:zp,zp_count:zp.length};
console.log(JSON.stringify({band:OUT.band,write_count:OUT.write_count,write_class_count:OUT.write_class_count,
  read_count:OUT.read_count,read_class_count:OUT.read_class_count,zp_count:OUT.zp_count,slot_max:SLOT_MAX,
  write_sites:sites.filter(x=>x.cls!=="C_farindex").map(x=>({ip:x.ip,txt:x.txt,rout:x.rout,sig:x.sig,nonlinear:x.nonlinear,
    cls:x.cls,delta:x.delta,lastLoad:x.lastLoad&&x.lastLoad.txt,consts:x.consts})),
  read_sites:OUT.read_sites.map(x=>x.cls+" "+h5(x.ip)+"  "+x.txt+"  ["+x.rout+"]")},null,1));
const DUMP=arg("dump","");
if(DUMP){ const L=[];
  L.push("P5b121b 静态装载链（node tools/p121b_st61_static.js --dump=…）　"+OUT.caveat);
  L.push("★写手候选（目标可达 "+OUT.band+"，槽号≤"+SLOT_MAX+"）n="+(sites.length-OUT.write_class_count.C)+"／另有 C 类（需 X≥16）"+OUT.write_class_count.C+" 站，只登记不展开");
  L.push("  分类：A_direct＝指令直接命名 "+OUT.band+" 内某格；B_slotplausible＝绝对变址且所需槽号 X≤"+SLOT_MAX+"（跨表可达）；C_farindex＝要 X≥16 才落到本段（本批视为噪声，动态按 ea 归格兜住）");
  for(const x of sites.filter(y=>y.cls!=="C_farindex")){ L.push("");
    L.push("W "+x.cls+" "+h5(x.ip)+"  "+x.txt+"  Δ "+x.delta+"  ["+x.rout+"]  sig×"+x.sig+"  nonlinear="+x.nonlinear+(x.truncated?" TRUNCATED":""));
    if(x.consts&&x.consts.length) L.push("      窗口内装载常数: "+x.consts.join(" "));
    if(x.lastLoad) L.push("      最后一次装载: "+x.lastLoad.ph+"  "+x.lastLoad.txt);
    for(const w of x.window||[]) L.push("      "+w); }
  L.push(""); L.push("★读侧候选 n="+readers.length);
  for(const x of readers) L.push("  R "+h5(x.ip)+"  "+x.txt+"  Δ="+x.delta+"  ["+x.rout+"]");
  L.push(""); L.push("★零页 "+OUT.zp_cell+" 写手候选 n="+zp.length+"（zp,X／zp,Y 形态在 X／Y≠0 时落别的格 ⇒ 动态按 ea 归格）");
  for(const x of zp){ L.push("");
    L.push("Z "+h5(x.ip)+"  "+x.txt+"  ["+x.rout+"]  idx="+x.idx+"  nonlinear="+x.nonlinear);
    if(x.consts&&x.consts.length) L.push("      窗口内装载常数: "+x.consts.join(" "));
    for(const w of x.window||[]) L.push("      "+w); }
  fs.writeFileSync(DUMP,L.join("\n")+"\n");
  console.log("dump -> "+DUMP); }
fs.writeFileSync("/tmp/p121/p121b_static.json",JSON.stringify(OUT));
