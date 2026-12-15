"use strict";
/* P5b100 tx 站 Y 上游通道件（零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动、
 *  sabotage 区零改动零 stage）
 *
 * 一条问题：P5b99 已把 ph$0826e（slot_timer_preset_825c，写手指令＝tya＋sta $0316,X）的
 *   写入寄存器 A 定到 `tya`（srcReg=y），但 Y 本身由谁定义没有追。ROM 里 Y 有两条定义支：
 *   ph$08263 ldy #$5（默认）与 ph$0826b ldy #$8（仅当 $bf,X==$0f）。本件在 v3 指令环上裁出
 *   每笔 tx 写的完整段（入口 E 行→写行），判定走的哪条支、$a026 是否踩 Y、$bf,X 读数是多少。
 *
 * 输入：v3 现产流（tools/p99_dist7_val_stream.js 产出，不入库）
 *       ＋已入库 p99 通道件 evidence/p99_dist7_val_channel_<带>.jsonl（只读，对拍 tx 子集）
 * 输出：p100_tx_y_channel_<带>.jsonl，schema dd2-txy/v1：meta＋每笔 tx 写一行（t=y）
 * 闸门（任一不过＝非零退出＋stdout 报闸门号）：
 *   T1  源流是 v3：schema 相符、w 行带 tr、tr 尾行＝写指令 ph$0826e 自己
 *   T2  tx 子集⇄p99 件（t=v∧kind=tx）逐条 i/f/slot/cell/pre/post/src 全等（机器行为没变的跨工具证人）
 *   T3  段定义：环里往回找最近一条本例程 E 行；段＝E…写行，段内 ph$08263 与 ph$0826b 合计恰 1 条，
 *       ldy 下一条的 y＝该 ldy 的 ROM 立即数字节（A0 05／A0 08 从仓库 ROM 字节读）；写行 y＝w.post
 *   T4  ph$08265 段内恰 1 条，其读数 v⇄支路一致：v==15 ⟺ 段内含 ph$0826b
 *   T5  jsr $a026 不踩 Y：ph$08263 行的 y（＝$a026 返回后现场）＝E 行 y；A 被踩与否只登记不判
 *   T6  E 行在场、r＝本例程名、a1e（入口 lda $43,X 的结果）bit7＝0（bmi 未取＝本写得以发生的前提）
 *   T7  段通路签名＝固定表 [E,0825e,08260,08263,08265,08267,08269,(0826b),0826d,0826e]
 *       且段内 q 连续（嵌套／抢占会把 q 打跳 ⇒ 段不可信＝失败，不猜） */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const SS=require("./selector_static.js");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const FROM=arg("--from",""),P99F=arg("--p99",""),OUT=arg("--out","");
if(!FROM||!P99F||!OUT) throw new Error("必须给 --from <v3 流> --p99 <已入库 p99 通道件> --out <出件>");
const P=SS.P;
const H5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const ROUT="slot_timer_preset_825c",WPH=0x0826e;
const SEG=[0x0825e,0x08260,0x08263,0x08265,0x08267,0x08269,0x0826d];   // 必过（不含可选 0826b 与写行）
function fail(t,msg){ console.log("FAIL "+t+"："+(msg||[]).join("\n  ")); process.exit(2); }
/* ROM 静态事实（本件从仓库 ROM 字节逐条核，不抄文档）*/
const ROMF={"0825c":[0xb5,0x43],"0825e":[0x30,0x11],"08260":[0x20,0x26,0xa0],"08263":[0xa0,0x05],
  "08265":[0xb5,0xbf],"08267":[0xc9,0x0f],"08269":[0xd0,0x02],"0826b":[0xa0,0x08],
  "0826d":[0x98],"0826e":[0x9d,0x16,0x03]};
for(const k of Object.keys(ROMF)){ const addr=parseInt(k,16);
  const got=ROMF[k].map((b,q)=>P[addr+q]); 
  if(got.some((b,q)=>b!==ROMF[k][q])) fail("ROMF",["ph$"+k+" 字节与预期不等：期望 "+ROMF[k]+" 实 "+got]); }
/* ── 读入 ── */
const raw=fs.readFileSync(FROM,"utf8"); const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const srows=raw.split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const smeta=srows[0];
if(smeta.t!=="meta"||smeta.schema!=="dd2-dist7-stream/v3") fail("T1",["源流不是 dd2-dist7-stream/v3："+smeta.schema]);
const raw98=fs.readFileSync(P99F,"utf8"); const p99Sha=crypto.createHash("sha256").update(raw98).digest("hex");
const r98=raw98.split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const tx98=r98.slice(1).filter((r)=>r.t==="v"&&r.kind==="tx");
const W=srows.filter((r)=>r.t==="w"&&r.ip===H5(WPH));
/* T1 */
{ const bad=[]; for(const r of W){ if(!Array.isArray(r.tr)||!r.tr.length){bad.push("i="+r.i+" 无 tr");continue;}
  if(r.tr[r.tr.length-1].p!==H5(WPH)) bad.push("i="+r.i+" tr 尾行不是写指令自己"); }
  if(bad.length) fail("T1",bad.slice(0,6)); }
/* T2 */
{ const bad=[]; if(W.length!==tx98.length) bad.push("条数：流 "+W.length+" vs p99 件 "+tx98.length);
  for(let q=0;q<Math.min(W.length,tx98.length);q++){ const a=W[q],b=tx98[q];
    for(const k of ["i","f","slot","cell","pre","post"])
      if(a[k]!==b[k]) bad.push("第 "+q+" 笔 "+k+"：流="+a[k]+" p99="+b[k]);
    if(b.src!==b.post) bad.push("第 "+q+" 笔 p99 src≠post"); }
  if(bad.length) fail("T2",bad.slice(0,6)); }
/* 逐笔裁段：T3..T7 */
const out=[]; const st={ldy5:0,ldy8:0,bfX:{},entryY:{},entryA1e:{},a63:{},a63ne:0,pre:{},post:{},cell:{},slot:{}};
let qBad=0,pathBad=0; const sigs={};
for(const r of W){ const tr=r.tr;
  let idx=-1; for(let q=tr.length-1;q>=0;q--) if(tr[q].p===H5(WPH)){idx=q;break;}
  if(idx<0) fail("T3",["i="+r.i+" 环里找不到写行"]);
  let cut=-1; for(let q=idx-1;q>=0;q--) if(tr[q].E&&tr[q].r===ROUT){cut=q;break;}
  if(cut<0) fail("T6",["i="+r.i+" 环里没有本例程 E 行（段不可定）"]);
  if(tr[cut].noop) fail("T6",["i="+r.i+" 最近 E 行是 noop（真重入一条没跑，段归属不可信）"]);
  const seg=tr.slice(cut,idx+1),E=seg[0];
  const l5=seg.filter((x)=>x.p===H5(0x08263)),l8=seg.filter((x)=>x.p===H5(0x0826b));
  if(l5.length+l8.length!==1) fail("T3",["i="+r.i+" 段内 ldy 条数="+l5.length+"/"+l8.length+"（应合计恰 1）"]);
  const ldy=l5.length?l5[0]:l8[0]; const imm=P[parseInt(ldy.p.slice(3),16)+1];
  const li=seg.indexOf(ldy);
  if(li+1>=seg.length) fail("T3",["i="+r.i+" ldy 是段尾（没有下一条可对 y）"]);
  if(seg[li+1].y!==imm) fail("T3",["i="+r.i+" ldy 下一条 y="+seg[li+1].y+" ≠ ROM 立即数 "+imm]);
  if(seg[seg.length-1].y!==r.post) fail("T3",["i="+r.i+" 写行 y="+seg[seg.length-1].y+" ≠ post "+r.post]);
  const bf=seg.filter((x)=>x.p===H5(0x08265));
  if(bf.length!==1) fail("T4",["i="+r.i+" 段内 $8265 条数="+bf.length]);
  if((bf[0].v===15)!==(l8.length===1)) fail("T4",["i="+r.i+" $bf,X 读数="+bf[0].v+" 与支路（826b 在场="+(l8.length===1)+"）不一致"]);
  if(l5.length&&l5[0].y!==E.y) fail("T5",["i="+r.i+" $8263 处 y="+l5[0].y+" ≠ 入口 y="+E.y+"（$a026 踩了 Y）"]);
  if(E.r!==ROUT) fail("T6",["i="+r.i+" E 行例程名="+E.r]);
  if((E.a1e===undefined?E.a:E.a1e)&0x80) fail("T6",["i="+r.i+" 入口 $43,X bit7=1（bmi 应取走，不该有这笔写）"]);
  const qs=seg.map((x)=>x.q);
  if(qs.some((v,q)=>v!==qs[0]+q)) qBad++;
  const sig=seg.map((x)=>x.p).join("|"); sigs[sig]=(sigs[sig]||0)+1;
  const s2=seg.map((x)=>x.p);
  const expHead=[s2[0]].concat(SEG.map(H5));
  if(s2.length!==9&&s2.length!==10) pathBad++;
  else if(s2.slice(0,8).join(",")!==expHead.join(",")||
          !((s2.length===9&&s2[8]===H5(0x0826e))||(s2.length===10&&s2[8]===H5(0x0826b)&&s2[9]===H5(0x0826e)))) pathBad++;
  st.ldy5+=l5.length?1:0; st.ldy8+=l8.length?1:0;
  st.bfX[bf[0].v]=(st.bfX[bf[0].v]||0)+1;
  st.entryY[E.y]=(st.entryY[E.y]||0)+1;
  const a1e=E.a1e===undefined?E.a:E.a1e; st.entryA1e[a1e]=(st.entryA1e[a1e]||0)+1;
  if(l5.length){ st.a63[l5[0].a]=(st.a63[l5[0].a]||0)+1; if(l5[0].a!==a1e) st.a63ne++; }
  st.pre[r.pre]=(st.pre[r.pre]||0)+1; st.post[r.post]=(st.post[r.post]||0)+1;
  st.cell[r.cell]=(st.cell[r.cell]||0)+1; st.slot[r.slot]=(st.slot[r.slot]||0)+1;
  out.push({t:"y",i:r.i,f:r.f,slot:r.slot,cell:r.cell,pre:r.pre,post:r.post,
    E:{y:E.y,a1e:a1e},a63:l5.length?l5[0].a:null,yAfterA026:l5.length?l5[0].y:null,
    bf:bf[0].v,ldy:ldy.p,yAfterLdy:seg[li+1].y,ySta:seg[seg.length-1].y,
    seg:s2.map((x)=>x.slice(3))});
}
if(qBad) fail("T7",[("q 连续性破坏 "+qBad+" 段（嵌套／抢占⇒段不可信）")]);
if(pathBad) fail("T7",[("通路签名异常 "+pathBad+" 段："+JSON.stringify(sigs)).slice(0,400)]);
const M={t:"meta",schema:"dd2-txy/v1",tape:smeta.tape,srcSha,srcSchema:smeta.schema,
  p99File:path.basename(P99F),p99Sha,p99Schema:r98[0].schema,
  routine:ROUT,writeInsn:H5(WPH),
  caliber:"tx 写＝ph$0826e sta $0316,X（值源＝tya⇐Y）；段＝环内最近本例程 E 行→写行；ldy 支⇄$bf,X 读数互证；ROM 字节本件现读",
  romFacts:Object.keys(ROMF).length+" 址逐字节核过",
  counts:{txN:W.length,ldy5:st.ldy5,ldy8:st.ldy8},
  hist:{bfX:st.bfX,entryY:st.entryY,entryA1e:st.entryA1e,a63:st.a63,a63ne:st.a63ne,
    pre:st.pre,post:st.post,cell:st.cell,slot:st.slot},
  pathSigs:sigs,gates:"T1..T7 全过"};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify(M),...out.map((o)=>JSON.stringify(o))].join("\n")+"\n");
console.log("wrote "+OUT+"  tx="+W.length+" ldy5="+st.ldy5+" ldy8="+st.ldy8
  +" $bf,X="+JSON.stringify(st.bfX)+" 入口Y="+JSON.stringify(st.entryY)
  +" $43,X="+JSON.stringify(st.entryA1e)+" a026后A="+JSON.stringify(st.a63)+"(A≠入口 "+st.a63ne+")");
