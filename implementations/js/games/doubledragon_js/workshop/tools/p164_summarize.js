"use strict";
/* P5b164 汇总（schema dd2-p5b164/v1）：闸门格 $0734..$0737 写手的判据与发布。
 *  J4 来路：producer/tape/static sha⇄盘上件；frames/boots⇄resets。
 *  W1 站点归属：每个 producer 站点按 ROM 宽度回推出存储类起始 ∧ cells 逐格能被该起始指令的目标模式覆盖
 *     （abs＝操作数全等；abs,X/Y＝base<=cell<=base+$FF；间接 (zp),Y＝放行但如实标注——放行是承认静态说不出，不是证明）。
 *  W2 镜像核对：mirrorBad==0 ∧ mirrorOk+mirrorNoWrite==gateReads（每次 $883b 读到的值＝该格最后一次写入值）。
 *  W3 账目：Σproducer.n==writesMain+writesNb ∧ 每站 Σcells==n ∧ 每站 nMain==Σ(cells∩主窗)。
 *  W4 值域：主窗格写入值 ⊆ {00,01,81}（逐带判，不并集）。
 *  W5 跨仪器⇄p163：Σreadv==p163 该带 x<4 入口数 ∧ 非零读数==p163 early ∧ 按 x 逐格读数分布⇄p163 gatev。
 * 只登记不判：邻居格（$0730..$0733/$0738..$073F）写手、xs 直方、ctx 样本、boot 站间接写。
 * 用法：node p164_summarize.js --in /tmp/p163_out --out evidence/p5b164_gate_writers [--bands ...] [--mutate f] */
const fs=require("fs"),path=require("path");
const argv=process.argv.slice(2);
const arg=(n,d)=>{ const i=argv.indexOf(n); if(i>=0&&i+1>=argv.length) throw new Error("参数缺值 "+n); return i>=0?argv[i+1]:d;};
const W=path.resolve(__dirname,"..");
const IN=arg("--in","/tmp/p163_out"), OUT=arg("--out","evidence/p5b164_gate_writers");
const MUT=arg("--mutate","");
const sha=p=>require("crypto").createHash("sha256").update(fs.readFileSync(p)).digest("hex");
const TOOL=path.join(W,"tools","p164_gate_writers.js"), STATIC=path.join(W,"tools","paramlife_static.js");
const P163=path.join(W,"evidence","p5b163_gate.json");
const ST=require("./paramlife_static.js"); const prg=ST.prg, dec=ST.dec;
const ALL=[["pause","tapes/tape_pause.json"],["over","tapes/tape_gameover.json"],["bossinj","evidence/p5b113_tape_bossinj_s3.json"]];
const ONLY=arg("--bands","").split(",").filter(Boolean);
const BANDS=ONLY.length?ALL.filter(b=>ONLY.includes(b[0])):ALL;
if(!BANDS.length) throw new Error("--bands 取值都不认识");
const read=fp=>fs.readFileSync(fp,"utf8").trim().split("\n").map(l=>JSON.parse(l));
const MAIN=[0x0734,0x0738];
const STORE_MN=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function storeStart(stationPh){
  for(let w=1;w<=6;w++){ const p=stationPh-w; if(p<0) continue; const d=dec(p); if(!d||d.len!==w) continue;
    if(STORE_MN.has(d.mn)) return {start:p,mn:d.mn,bytes:(d.bytes||"").trim()}; }
  return null;
}
/* cells 能否被起始指令的目标模式解释：abs 全等／abs,X|Y 覆盖窗／间接放行 */
function coverOk(ss,cells){
  const tk=ss.bytes.split(" "); const op=parseInt(tk[0],16);
  if(op===0x91) return {mode:"indirect",ok:true};   // STA (zp),y——放行并标注：静态说不出落点（boot 填充站）
  const zp=new Set([0x85,0x95,0x86,0x96,0x84,0x94,0x06,0x16,0x46,0x56,0x26,0x36,0x66,0x76,0xe6,0xf6,0xc6,0xd6]);
  if(zp.has(op)) return {mode:"zp",ok:false};       // 零页寻址只覆盖 $00..$FF，写不到 $07xx：出现即归属可疑
  const base=(tk[1]!==undefined&&tk[2]!==undefined)?(parseInt(tk[1],16)|(parseInt(tk[2],16)<<8)):null;
  if(base===null) return {mode:"unknown",ok:false};
  const abs=new Set([0x8d,0x8e,0x8c,0x0e,0x4e,0x2e,0x6e,0xee,0xce]);                 // sta/stx/sty/asl/lsr/rol/ror/inc/dec abs
  const idx=new Set([0x9d,0x99,0x1e,0x5e,0x3e,0x7e,0xfe,0xde]);                      // abs,X 与 sta abs,Y
  if(abs.has(op)) return {mode:"abs",ok:cells.every(c=>parseInt(c,16)===base)};
  if(idx.has(op)) return {mode:"abs-idx",ok:cells.every(c=>{const a=parseInt(c,16);return a>=base&&a<=base+0xff;})};
  return {mode:"other",ok:false};
}
const p163=JSON.parse(fs.readFileSync(P163,"utf8"));
const gates={}, B={}; const md=[];
for(const [band,tapeArg] of BANDS){
  const rows=read(path.join(IN,"p164_"+band+".jsonl"));
  const meta=rows[0], tail=rows.find(r=>r.t==="tail");
  if(meta.t!=="meta"||!tail) throw new Error("J4 "+band+" 缺 meta/tail");
  if(meta.producer!=="tools/p164_gate_writers.js") throw new Error("J4 producer="+meta.producer);
  if(meta.producerSha!==sha(TOOL)) throw new Error("J4 producerSha 失配 "+band);
  if(meta.staticSha!==sha(STATIC)) throw new Error("J4 staticSha 失配 "+band);
  if(meta.tapeSha!==sha(path.join(W,tapeArg))) throw new Error("J4 tapeSha 失配 "+band);
  if(tail.frames!==meta.frames||tail.boots!==meta.resets.length+1) throw new Error("J4 "+band+" 帧/boots 不符");
  /* W1 */
  const starts={};
  for(const e of tail.producer){ const ph=parseInt(e.station.replace("ph$",""),16);
    if(isNaN(ph)) throw new Error("W1 站点无法回推起始 "+band+" "+e.station);
    const ss=storeStart(ph); if(!ss) throw new Error("W1 站点回推不到存储类起始 "+band+" "+e.station);
    const cv=coverOk(ss,Object.keys(e.cells));
    if(!cv.ok) throw new Error("W1 cells 不能被起始覆盖 "+band+" "+e.station+" start=ph$"+ss.start.toString(16)+" "+ss.bytes+" mode="+cv.mode);
    starts[e.station]={start:"ph$"+ss.start.toString(16),mn:ss.mn,bytes:ss.bytes,mode:cv.mode}; }
  /* W2 */
  if(tail.mirrorBad!==0) throw new Error("W2 mirrorBad "+band+" "+tail.mirrorBad);
  if(tail.mirrorOk+tail.mirrorNoWrite!==tail.gateReads) throw new Error("W2 镜像和 "+band+" "+tail.mirrorOk+"+"+tail.mirrorNoWrite+"/"+tail.gateReads);
  /* W3 */
  const sumN=tail.producer.reduce((a,e)=>a+e.n,0);
  if(sumN!==tail.writesMain+tail.writesNb) throw new Error("W3 Σn "+band+" "+sumN+"/"+(tail.writesMain+tail.writesNb));
  for(const e of tail.producer){ const sc=Object.values(e.cells).reduce((a,v)=>a+v,0);
    if(sc!==e.n) throw new Error("W3 站 Σcells!=n "+band+" "+e.station+" "+sc+"/"+e.n);
    const sm=Object.entries(e.cells).filter(([k])=>{const a=parseInt(k,16);return a>=MAIN[0]&&a<MAIN[1];}).reduce((a,v)=>a+v[1],0);
    if(sm!==e.nMain) throw new Error("W3 站 nMain "+band+" "+e.station+" "+sm+"/"+e.nMain); }
  if(tail.producer.reduce((a,e)=>a+e.nMain,0)!==tail.writesMain) throw new Error("W3 ΣnMain "+band);
  /* W4 */
  const okv=new Set(["00","01","81"]);
  for(const [cell,vs] of tail.cellv){ const a=parseInt(cell,16); if(a<MAIN[0]||a>=MAIN[1]) continue;
    for(const v of Object.keys(vs)) if(!okv.has(v)) throw new Error("W4 主窗值越域 "+band+" "+cell+"="+v); }
  /* W5 ⇄ p163 */
  const r3=p163.bands[band]; if(!r3) throw new Error("W5 p5b163 无该带 "+band);
  const xlt4=Object.entries(r3.gatev).filter(([k])=>{const m=k.match(/x=([0-9a-f]{2})/); return m&&parseInt(m[1],16)<4;}).reduce((a,e)=>a+e[1],0);
  const sumReadv=tail.readv.reduce((a,e)=>a+e[1],0);
  if(sumReadv!==xlt4) throw new Error("W5 Σreadv⇄p163 x<4 入口 "+band+" "+sumReadv+"/"+xlt4);
  const nonzero=tail.readv.filter(([k])=>!/v=00$/.test(k)).reduce((a,e)=>a+e[1],0);
  if(nonzero!==r3.early) throw new Error("W5 非零读数⇄p163 early "+band+" "+nonzero+"/"+r3.early);
  for(const [k,v] of tail.readv){ const kk=k.replace(",v=",",gate=");
    const gk="output/"+kk, ek="early/"+kk;
    const r=(r3.gatev[gk]||0)+(r3.gatev[ek]||0);
    if(r!==v) throw new Error("W5 逐格分布⇄p163 "+band+" "+kk+" "+v+"/"+r); }
  gates[band]=[["J4",tail.frames,tail.boots],["W1",tail.producer.length,Object.values(starts).filter(s=>s.mode==="indirect").length],
    ["W2",tail.mirrorOk,tail.mirrorNoWrite],["W3",sumN,tail.writesMain,tail.writesNb],
    ["W4","subset {00,01,81}"],["W5",sumReadv,nonzero,r3.early]];
  B[band]={frames:tail.frames,boots:tail.boots,tape:tapeArg,tapeSha:meta.tapeSha,
    writesMain:tail.writesMain,writesNb:tail.writesNb,gateReads:tail.gateReads,
    mirrorOk:tail.mirrorOk,mirrorNoWrite:tail.mirrorNoWrite,mirrorBad:tail.mirrorBad,
    producers:tail.producer.map(e=>({station:e.station,n:e.n,nMain:e.nMain,start:starts[e.station],
      cells:e.cells,vals:e.vals,xs:e.xs,ctx:e.ctx})),
    cellv:Object.fromEntries(tail.cellv),readv:Object.fromEntries(tail.readv)};
  console.log("GATES "+band+": W1 "+tail.producer.length+"站(间接"+Object.values(starts).filter(s=>s.mode==="indirect").length+")  W2 "+tail.mirrorOk+"/"+tail.mirrorNoWrite+"  W3 "+tail.writesMain+"+"+tail.writesNb+"  W5 "+sumReadv+"(非零"+nonzero+"=early)");
}
const doc={schema:"dd2-p5b164/v1",generatedBy:"tools/p164_summarize.js",toolSha:sha(TOOL),
  staticSha:sha(STATIC),p5b163Sha:sha(P163),
  gate:{readAt:"ph$1483b lda $0734,x（X<4 支独有）⇒ 主窗 $0734..$0737",
    arrayNote:"$883b 读的 $0734,x 与多处 sta $0730,x 同窗：$0734 是 $0730 八槽数组的高四槽（读数支持，归属留 idiom 线）",
    valueDomain:"逐带主窗写入值 ⊆ {00,01,81}；00＝放行，01/81＝关门（读侧 p163 已证）"},
  gates,bands:B};
if(MUT){ const MJ=JSON.parse(fs.readFileSync(MUT,"utf8"));
  doc.mutationBattery={file:path.basename(MUT),sha:sha(MUT),schema:MJ.schema,tally:MJ.tally,
    cells:MJ.cells.map(c=>({cell:c.cell,expect:c.expect,want:c.want||null,verdict:c.verdict,gate:c.gate||null,note:c.note}))}; }
const OUTF=pp=>path.isAbsolute(OUT)?OUT+pp:path.join(W,OUT+pp);
fs.writeFileSync(OUTF(".json"),JSON.stringify(doc,null,1));
const hex2=b=>b.toString(16).padStart(2,"0");
md.push("# P5b164 闸门格 $0734..$0737 的写手：谁关门（$01/$81）、谁开门（0）\n");
md.push("带＝pause(3600f,b1)／over(20300f,b1)／bossinj(60000f,b2,reset@34214)。仪器＝tools/p164_gate_writers.js（bus.write 钩 $0730..$073F＋$883b 读现场镜像核对），汇总＝dd2-p5b164/v1。\n");
md.push("## ① 主窗写手（W1 归属：站点＝写后 PC，起始按 ROM 宽度回推、存储类、cells 逐格被起始的目标模式覆盖）");
for(const [b] of BANDS){ const t=B[b];
  const mains=t.producers.filter(e=>e.nMain>0);
  md.push("- "+b+"：主窗写 "+t.writesMain+" 笔，写手 "+mains.length+" 站："+mains.map(e=>e.station+"←"+e.start.start+"("+e.start.mn+" "+e.start.bytes+")×"+e.nMain+"[X "+Object.entries(e.xs).map(([x,n])=>x+"×"+n).join(" ")+"]").join("、")+"。"); }
md.push("- 角色（按起始指令字节，逐带一致）：boot 填充＝`sta ($04),y` 间接写零（W1 对它只承认\"间接放行\"，不声称证明）；`lda #$01/sta $0730,x`＝置 $01 关门；`ora #$80/sta $0730,x`＝升位 01→81；`and #$7f/sta $0730,x`＝降位 81→01；`lda #$00/sta $0730,x`＝清零开门。");
md.push("- ★数组归属读数：$883b 读的是 $0734,x，而置位/清零指令写的都是 $0730,x——同一窗口从 $0730 连续排到 $0737 以上 ⇒ \"$0734 是 $0730 八槽数组的高四槽\"有读数支持；语义归属提请 idiom 线，本批不命名。");
md.push("\n## ② 镜像核对（W2）：读到的就是最后一次写的");
for(const [b] of BANDS){ const t=B[b];
  md.push("- "+b+"：$883b 读 "+t.gateReads+" 次，镜像一致 "+t.mirrorOk+"＋无写记录且读到总线初值 0 共 "+t.mirrorNoWrite+"，违例 "+t.mirrorBad+"。⇒ 关门值不是读侧算出来的，是写手留下的；p163 的闸门字节与 p164 的写入历史两台仪器互洽。"); }
md.push("\n## ③ 与 p163 互证（W5）");
for(const [b] of BANDS){ const t=B[b];
  const sumReadv=Object.values(t.readv).reduce((a,v)=>a+v,0);
  const nz=Object.entries(t.readv).filter(([k])=>!/v=00$/.test(k)).reduce((a,v)=>a+v,0);
  md.push("- "+b+"：Σreadv="+sumReadv+"＝p163 x<4 入口数；非零读数 "+nz+"＝p163 early；逐 (x,值) 分布⇄p163 gatev 逐格相等（W5 已判）。"); }
md.push("\n## ④ 值域（W4）与账目（W3）");
for(const [b] of BANDS){ const t=B[b];
  md.push("- "+b+"：主窗写入值 ⊆ {00,01,81}；Σproducer.n="+t.producers.reduce((a,e)=>a+e.n,0)+"＝主窗 "+t.writesMain+"＋邻居 "+t.writesNb+"；每站 Σcells==n、nMain==主窗 cells 和。"); }
md.push("\n## ⑤ 只登记不判");
md.push("- 邻居格 $0730..$0733/$0738..$073F 的写手照发布（json producers 全量含 nMain 分账），本批不裁决它们各自语义；boot 间接站 ph$1fd7d 的覆盖范围由填充循环决定，值域判据只覆盖主窗。");
md.push("- 不裁决 $01 与 $81 的领域含义（bit7 是什么）；不说写手集合是 ROM 全集（未跑的带没有读数）；不发规则、`Game::tick()` 一字不接。");
md.push("\n## ⑥ 判据电池");
if(doc.mutationBattery){ const t=doc.mutationBattery.tally||{};
  md.push("- 电池件＝evidence/"+doc.mutationBattery.file+"（sha "+doc.mutationBattery.sha.slice(0,12)+"…）：BASE 绿 + CAUGHT "+(t.CAUGHT||0)+" + GREEN "+(t.GREEN||0)+" + MISS "+(t.MISS||0)+" + WRONGGATE "+(t.WRONGGATE||0)+" + BAD "+(t.BAD||0)+"。");
  for(const c of doc.mutationBattery.cells) if(c.cell!=="BASE") md.push("  - "+c.cell+" "+c.expect+"→"+c.verdict+"（want "+(c.want||"-")+"／got "+(c.gate||"-")+"）："+c.note);
}else md.push("- 本批未跑电池 ⇒ 有牙程度未验。");
fs.writeFileSync(OUTF(".md"),md.join("\n")+"\n");
const sum=[]; for(const f of [OUTF(".json"),OUTF(".md")]) sum.push(sha(f)+"  "+path.basename(f));
fs.writeFileSync(OUTF("_checksums.txt"),sum.join("\n")+"\n");
console.log("WROTE "+OUT+".json / .md");
