"use strict";
/* P5b86 θ 装载通道入库件：把 P5b84 的现产流里 `[R]`＋`[D]` 事件对裁成一份**可入库**的
 * 「槽脚本索引 y=$042C,x → 极角 θ=$030F,x」通道，供领域线直接挂 model_vs_trace 差分。
 * 起因：`ylet_tape_*.jsonl` 是现产流、不入库（每带 5–9 MB）。领域侧的 golden 不能建在
 *   取证工具的输出上（Bacon 在 P5b84 之后明确提出，本批接受这条请求）。
 * 本工具**不跑机器**：只做「已钉 sha 的源流 → 通道件」的纯裁剪，加一条 ROM 侧独立表读。
 * 验收（跑之前定死，不许事后找齐）：
 *   V1 每条 `[D]` 必须按 `rseq` 找到唯一的 `[R]`；找不到 ⇒ 启动即抛（不许静默丢事件）。
 *   V2 θ 必须等于 **ROM 现取**表 `$81EC` 的第 y 项（表由 selector_static 直接读物理镜像，
 *      不取源流 meta 里的 tbl 字段）；不符 ⇒ 计数并在结尾非零退出。
 *   V3 源流 meta 的 `tbl81ec`/`tbl8705` 必须与 ROM 现取的 16 字节逐字节相同（跨侧证人：
 *      运行期查的表与 ROM 里躺着的表是同一份字节）。
 *   V4 每条 `cell == $030F+slot` 且 `slot∈0..6`；`ic` 必须随 s 单调不减。
 *   V5 配对的 `[R]` 必须 `gap==0` 且 `cur==y==lwV`（读到的就是最近一笔写，中间没被改）。
 *   V6 逐带打印槽覆盖与 θ=0 的两档计数（`y==0` 一档、`y!=0 且表项为 0` 一档）；
 *      这是领域侧唯一可用的射程口径，槽覆盖由带子内容决定，不许外推。
 * 用法: node tools/p86_load_channel.js --from <ylet_*.jsonl> --out <通道件.jsonl> [--failfast] */
const fs=require("fs"),crypto=require("crypto");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const P=SS.P;
const FROM=arg("--from",""), OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("必须给 --from <源流> 与 --out <通道件>");
const ANG_TBL_PHYS=0x181ec, IDX_TBL_PHYS=0x18705, ANG_STO=0x030f, NSLOT=7;
/* 表在物理镜像里的落点：log$81EC/log$8705 都落在 bank12 的 $E000 窗口 ⇒ phys=$18000+off。
   这个映射由上面的五站自检＋V3 跨侧证人共同钉住，不靠"逻辑址相同就是同一份字节"。 */
/* 镜像自检：装载例程五站＋两张表的落点（镜像换了必须在这里就抛，而不是裁出错件）*/
{ const want=[[0x181b7,"ldy",0x042c],[0x181ba,"lda",0x81ec],
    [0x181bd,"sta",ANG_STO],[0x181c0,"lda",0x81fe],[0x181c7,"sta",0x0063]];
  for(const [ph,mn,eff] of want){ const d=SS.dec(ph);
    if(!(d&&d.mn===mn)) throw new Error("装载例程自检失败 ph$"+ph.toString(16)+" 应为 "+mn+"，实为 "+((d&&d.text)||"?"));
    if(eff!==null){ const got=(d.abs!==undefined&&d.abs!==null)?d.abs:d.zp;
      if(got!==eff) throw new Error("装载例程操作数自检失败 ph$"+ph.toString(16)+" 期望 "+eff.toString(16)+"，实为 "+((d&&d.text)||"?")); } }
  for(const ip of [0x1816f,0x18180,0x18283]){ const d=SS.dec(ip);
    if(!(d&&d.mn==="jsr"&&d.abs===0x81b7)) throw new Error("调用站自检失败 ph$"+ip.toString(16)+" 实为 "+((d&&d.text)||"?")); } }
const tbl=(ph)=>Array.from({length:16},(_,i)=>P[ph+i]&0xff);
const T81EC=tbl(ANG_TBL_PHYS), T8705=tbl(IDX_TBL_PHYS);
/* ── 读源流 ─────────────────────────────────────────────────────────────── */
const raw=fs.readFileSync(FROM);
const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.toString("utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
const meta=rows[0];
if(meta.t!=="meta"||meta.schema!=="dd2-ylet-writes/v3") throw new Error("源流 schema 不是 dd2-ylet-writes/v3："+meta.schema);
const eq16=(a,b)=>a.length===b.length&&a.every((v,i)=>v===b[i]);
if(!eq16(meta.tbl81ec,T81EC)) throw new Error("V3 不符：源流 tbl81ec 与 ROM 现取不同");
if(!eq16(meta.tbl8705,T8705)) throw new Error("V3 不符：源流 tbl8705 与 ROM 现取不同");
const Rmap=new Map();
for(const r of rows) if(r.t==="R"){ if(Rmap.has(r.s)) throw new Error("源流 [R] 序号重复 s="+r.s); Rmap.set(r.s,r); }
const D=rows.filter(r=>r.t==="D");
const out=[]; let thetaBad=0,noPart=0,cellBad=0,icBad=0,freshBad=0,oseqBad=0;
let lastIc=-1;
const slotCnt={},thetaCnt={},zEdge={y0:0,yNonzeroTbl0:0};
for(const d of D){
  const r=Rmap.get(d.rseq);
  if(!r){ noPart++; if(arg("--failfast")) throw new Error("V1 不符：[D] s="+d.s+" 找不到 rseq 对应的 [R]"); continue; }
  if((T81EC[d.y]&0xff)!==d.v){ thetaBad++; if(arg("--failfast")) throw new Error("V2 不符：θ="+d.v+" 而 ROM 表第 "+d.y+" 项="+(T81EC[d.y]&0xff)); }
  if(d.cell!==ANG_STO+d.slot||d.slot<0||d.slot>=NSLOT) cellBad++;
  if(d.ic<lastIc) icBad++; lastIc=d.ic;
  if(!(r.gap===0&&r.cur===r.y&&r.lwV===r.y)) freshBad++;
  if(d.oseq!==d.rseq) oseqBad++;
  slotCnt[d.slot]=(slotCnt[d.slot]||0)+1;
  thetaCnt[d.v]=(thetaCnt[d.v]||0)+1;
  if(d.v===0){ if(d.y===0) zEdge.y0++; else zEdge.yNonzeroTbl0++; }
  /* 不装「谁调用了装载例程」这一栏：[C] 与 [D] 只能按 (帧,槽) 近似配对（实测 advL4 有 4 笔配不上），
     而三处 JSR 站各自有没有门是 P5b84 的事，领域侧不需要它。宁可少给一栏，不给近似值。 */
  out.push({s:d.s,f:d.f,ic:d.ic,slot:d.slot,cell:d.cell,y:d.y,theta:d.v,romTheta:T81EC[d.y]&0xff,
    rseq:d.rseq,oseq:d.oseq,lwIp:r.lwIp,lwV:r.lwV,lwF:r.lwF});
}
const hdr={t:"meta",schema:"dd2-load-channel/v1",tape:meta.tape,frames:meta.frames,
  angTblPhys:"ph$181ec",angTblPhysLog:"$81ec",bank:0x181ec>>13,
  srcSchema:meta.schema,srcSha256:srcSha,romTbl81ec:T81EC,romTbl8705:T8705,
  counts:{D:D.length,rows:out.length,R:Rmap.size}};
fs.writeFileSync(OUT,[JSON.stringify(hdr)].concat(out.map(x=>JSON.stringify(x))).join("\n")+"\n");
const bad=noPart+thetaBad+cellBad+icBad+freshBad+oseqBad;
console.log("[通道] "+meta.tape+" 帧 "+meta.frames+"：θ 装载 "+out.length+" 笔（源流 [D] "+D.length+"／[R] "+Rmap.size+"）");
console.log("[闸门] V1 无配对="+noPart+" V2 表不符="+thetaBad+" V4 格/序="+cellBad+"/"+icBad+" V5 读不新鲜="+freshBad+" oseq!=rseq="+oseqBad);
console.log("[表] ROM $81EC="+JSON.stringify(T81EC)+"（与源流 meta 逐字节同）");
console.log("[槽覆盖] "+JSON.stringify(slotCnt)+"　★射程只到这些槽，由带子内容决定");
console.log("[θ 取值] "+JSON.stringify(thetaCnt));
console.log("[θ=0 两档] y==0 直写="+zEdge.y0+"　y!=0 且表项为 0="+zEdge.yNonzeroTbl0);
console.log("[源流 sha256] "+srcSha);
console.log("[结论] 闸门违例="+bad+"（0 才算本带通过）");
process.exit(bad?1:0);
