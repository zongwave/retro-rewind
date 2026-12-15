/* P5b88 距离参数写事件入库件的裁剪器（零规则落地）
 * 输入：P5b83 的现产事件流 `aw_<band>.jsonl`（wRange 030f..0316；不入库，sha 钉在
 *       evidence/p5b87_checksums.txt／evidence/p5b83_checksums.txt 的 input: 行）
 * 输出：`p88_dist_channel_<band>.jsonl`，schema dd2-dist-write-channel/v1
 *       只保留落点恒等于 `$0316`（槽 0 的距离单元）的 `[W]` 行。
 * 本件要回答的是「`$0316` 的值从哪条指令来」，手段＝**已发表的装载站索引**
 *   `selector_static.buildDefIndex()`：静态只列出「A 的下一次被定义点」的候选赋值指令，
 *   再用**该指令自己的操作数**算预测值。⇒ 每笔写都能被问一句"预测值等于观察值吗"，
 *   静态线性反汇编跨分支取常数那一类错误（P5b14 的 ph$184af）在这里会变成动态反例而不是隐性错账。
 * ★分类只用解码器的 `mn/md/abs/zp/imm` 字段，不用它的 `text`：本核把隐含寻址的 ALU
 *   （`4A`＝LSR A）的 text 渲染成 `lsr #$9d`（把下一指令的操作数当立即数打了出去），
 *   mn/len 是对的、text 不可信（P5b88 量具自纠第 1 条）。
 * 闸门（任一非零即非零退出）：
 *   V1 写手站必须在在盘名册 `evidence/p83_roster.json` 里
 *   V2 `ea` 复算不出（`ip` 为空/na）的 `[W]` 行计数必须为 0
 *   V3 落点必须恒等于 `$0316`（别的落点属 P5b87 的窗口，不进本件）；`pre/post` 必须是 0..255；`s` 严格递增
 *   V4 写手站 ROM 现取解码必须是 `sta` 且基址＝`$0316`；装载腿必须能在装载站索引里找到（找不到＝unknown 计数）
 *   V5 可预测档（`imm`／`self:<alu>`）逐笔预测必须与观察 `post` 相等 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const FROM=arg("--from",""),OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("必须给 --from <源流> 与 --out <通道件>");
const ROSTER=path.join(W,"evidence","p83_roster.json");
if(!fs.existsSync(ROSTER)) throw new Error("缺在盘名册 "+ROSTER+"＝归属没有出处");
const rosterRaw=fs.readFileSync(ROSTER);
const rosterSha=crypto.createHash("sha256").update(rosterRaw).digest("hex");
const ROST=JSON.parse(rosterRaw.toString("utf8"));
const DIST=0x0316, LO=0x030f, HI=0x0315;
const ALUA=new Set(["asl","lsr","rol","ror","inc","dec","ora","and","eor","adc","sbc"]);
const XFER=new Set(["tax","txa","tay","tya"]);
/* ── 静态：站号 → 装载腿与可预测档位（ROM 现取，不读任何动态件）──────────────── */
const DI=SS.buildDefIndex();
const Dcache=new Map();
const decAt=(ph)=>{ if(!Dcache.has(ph)){ let d=null; try{ d=SS.dec(ph); }catch(e){ d=null; } Dcache.set(ph,d); } return Dcache.get(ph); };
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
/* A 定义链：装载站索引按「下一条指令址」建键，所以沿 byNext[ph] 往回走。
 * 走到 lda/xfer 就收（那是值的来源），走到 ALU 就再往前一跳（那是自读改写）。 */
function aChain(ipPh){ const ch=[]; let cur=ipPh;
  for(let hop=0;hop<4;hop++){ const d=DI.byNext[cur]; if(!d) break; ch.push(d);
    if(d.mn==="lda"||XFER.has(d.mn)) break;
    if(!ALUA.has(d.mn)) break; cur=d.ph; }
  return ch; }
const baseOf=(d)=>(d.abs!==undefined&&d.abs!==null)?d.abs:((d.zp!==undefined&&d.zp!==null)?d.zp:null);
const idxOf=(d)=>{ const m=d.md||""; if(m.indexOf("X")>=0) return "X"; if(m.indexOf("Y")>=0) return "Y"; return null; };
function classify(ipPh){
  const st=decAt(ipPh);
  if(!st||st.mn!=="sta") return {cls:"nosta",src:null,note:"写手站解码不出或不是 sta"};
  const sb=baseOf(st), si=idxOf(st);
  /* 整页填充站（`sta ($4),Y`）：基址来自零页间址，落点由运行期 ($4)+Y 决定，
     boot 期恰好扫到 $0316。它与"某数组的第 X 个元素"无关，单列一档，别混进装载腿账。 */
  if(st.md==="J") return {cls:"fill",src:null,note:"sta ($4),Y 整页填充，落点由运行期间址决定"};
  if(sb!==DIST) return {cls:"wrongbase",src:null,note:"sta 基址 $"+(sb===null?"?":sb.toString(16))+" 不是 $0316"};
  const ch=aChain(ipPh);
  if(!ch.length) return {cls:"unknown",src:null,note:"装载站索引里没有 A 的候选定义"};
  const ld=ch.filter((x)=>x.mn==="lda").pop();
  const alu=ch.filter((x)=>ALUA.has(x.mn)&&x.ph<ipPh).pop();
  const tr=ch.filter((x)=>XFER.has(x.mn)).pop();
  if(ld&&ld.md==="i") return {cls:"imm",imm:ld.imm,src:hex5(ld.ph),note:ld.mn+" #"+ld.imm};
  if(ld&&alu&&ld.ph<alu.ph&&baseOf(ld)===sb&&idxOf(ld)===si)
    return {cls:"self:"+alu.mn.toUpperCase(),src:hex5(ld.ph),alu:alu.mn,note:ld.mn+" 自读 "+alu.mn};
  if(tr&&(!ld||tr.ph>ld.ph)) return {cls:"xfer:"+tr.mn,src:hex5(tr.ph),note:tr.mn};
  if(ld) return {cls:"load",src:hex5(ld.ph),srcBase:baseOf(ld),srcIdx:idxOf(ld),note:ld.mn+" 取 $"+(baseOf(ld)===null?"?":baseOf(ld).toString(16))+(idxOf(ld)?","+idxOf(ld):"")};
  return {cls:"unknown",src:hex5(ch[ch.length-1].ph),note:"链上没有装载指令"};
}
const PRED={"self:LSR":(pre)=>pre>>1,"self:ASL":(pre)=>(pre<<1)&0xff,"self:ROL":(pre)=>((pre<<1)&0xff)|(pre>>7),
  "self:INC":(pre)=>(pre+1)&0xff,"self:DEC":(pre)=>(pre+255)&0xff};
/* ── 读源流 ─────────────────────────────────────────────────────────────────── */
const raw=fs.readFileSync(FROM);
const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.toString("utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const meta=rows[0];
if(meta.t!=="meta"||meta.schema!=="dd2-anglewrites-live-src/v1")
  throw new Error("源流 schema 不是 dd2-anglewrites-live-src/v1："+meta.schema);
if(!(Array.isArray(meta.wRange)&&meta.wRange[0]==="030f"&&meta.wRange[1]==="0316"))
  throw new Error("源流 wRange 不是 030f..0316＝不是 P5b83 那套采集口径："+JSON.stringify(meta.wRange));
let wTot=0,distN=0,winOther=0,naBad=0,unknown=0,addrBad=0,byteBad=0,seqBad=0,decBad=0,predBad=0,predN=0;
let lastS=-1;
const siteCnt={},clsCnt={},clsPred={},valCnt={},sessCnt={},siteCls={},sitePredBad={},changedCnt={};
const out=[];
for(const r of rows){
  if(r.t!=="W") continue;
  wTot++;
  const a=typeof r.addr==="string"?parseInt(r.addr,16):r.addr;
  if(a>=LO&&a<=HI){ winOther++; continue; }
  if(a!==DIST){ addrBad++; continue; }
  distN++;
  const ip=r.ip;
  if(!ip||ip==="na"){ naBad++; if(arg("--failfast")) throw new Error("V2 不符：[W] s="+r.s+" 的 ea 复算不出（na）"); continue; }
  if(!(Number.isInteger(r.pre)&&r.pre>=0&&r.pre<=255)||!(Number.isInteger(r.post)&&r.post>=0&&r.post<=255)) byteBad++;
  if(!(r.s>lastS)) seqBad++; lastS=r.s;
  const ent=ROST[ip];
  if(!ent){ unknown++; if(arg("--failfast")) throw new Error("V1 不符：站 "+ip+" 不在名册（名册 sha "+rosterSha.slice(0,12)+"…）"); }
  const ph=parseInt(ip.slice(3),16);
  const info=classify(ph);
  const d=decAt(ph);
  if(!d||d.mn!=="sta"){ decBad++; if(arg("--failfast")) throw new Error("V4 不符：站 "+ip+" ROM 解码不出 sta"); continue; }
  let pred=null;
  if(info.cls==="imm") pred=info.imm;
  else if(PRED[info.cls]) pred=PRED[info.cls](r.pre);
  if(pred!==null){ predN++; if(pred!==r.post){ predBad++;
      (sitePredBad[ip]=sitePredBad[ip]||[]).push({s:r.s,f:r.f,pre:r.pre,post:r.post,pred});
      if(arg("--failfast")) throw new Error("V5 不符：站 "+ip+" 第 "+r.s+" 笔预测 "+pred+" ≠ 观察 "+r.post);} }
  const sk=r.sess?("k"+(r.sess.k!==undefined?r.sess.k:JSON.stringify(r.sess))):"out";
  siteCnt[ip]=(siteCnt[ip]||0)+1; clsCnt[info.cls]=(clsCnt[info.cls]||0)+1;
  if(pred!==null) clsPred[info.cls]=(clsPred[info.cls]||0)+1;
  valCnt[r.post]=(valCnt[r.post]||0)+1; sessCnt[sk]=(sessCnt[sk]||0)+1;
  siteCls[ip]=info.cls; if(r.pre!==r.post) changedCnt[ip]=(changedCnt[ip]||0)+1;
  out.push({s:r.s,f:r.f,cell:a,pre:r.pre,post:r.post,ip,txt:d.text||"",rout:ent?ent.name:"?",
    sess:sk,cls:info.cls,src:info.src||null,pred});
}
const hdr={t:"meta",schema:"dd2-dist-write-channel/v1",tape:meta.tape,frames:meta.frames,
  cell:"0316",cellIsSlot0Distance:true,slotWidthNote:"本流 wRange 上界＝$0316⇒只有槽 0 的距离单元可采，槽 1..6 不在观测能力内",
  srcSchema:meta.schema,srcSha256:srcSha,
  rosterFile:"evidence/p83_roster.json",rosterSha256:rosterSha,rosterEntries:Object.keys(ROST).length,
  defIndex:"selector_static.buildDefIndex()",
  counts:{Wsrc:wTot,rows:out.length,otherWindow:winOther,predictable:predN},
  sites:siteCls};
fs.writeFileSync(OUT,[JSON.stringify(hdr)].concat(out.map((x)=>JSON.stringify(x))).join("\n")+"\n");
const bad=naBad+unknown+addrBad+byteBad+seqBad+decBad+predBad;
console.log("[通道] "+meta.tape+" 帧 "+meta.frames+"：$0316 写 "+out.length+" 笔（源流 [W] "+wTot+"／θ 窗口 "+winOther+" 笔归 P5b87）");
console.log("[闸门] V1 名册外="+unknown+" V2 na="+naBad+" V3 落点/值域/序="+addrBad+"/"+byteBad+"/"+seqBad+" V4 sta="+decBad+" V5 预测失配="+predBad+"（可预测 "+predN+" 笔）");
console.log("[档位] "+JSON.stringify(clsCnt)+"　其中可逐笔预测 "+JSON.stringify(clsPred));
console.log("[写手站] "+Object.keys(siteCnt).length+" 站（改过值的 "+Object.keys(changedCnt).length+" 站）");
console.log("[站直方 前20] "+JSON.stringify(Object.entries(siteCnt).sort((a,b)=>b[1]-a[1]).slice(0,20)));
console.log("[站点位] "+JSON.stringify(siteCls));
console.log("[post 取值全集] "+JSON.stringify(valCnt));
console.log("[站内/站外] "+JSON.stringify(sessCnt));
if(Object.keys(sitePredBad).length) console.log("[预测失配样例] "+JSON.stringify(Object.entries(sitePredBad).slice(0,3)));
console.log("[源流 sha256] "+srcSha);
console.log("[名册 sha256] "+rosterSha);
console.log("[结论] 闸门违例="+bad+"（0 才算本带通过）");
process.exit(bad?1:0);
