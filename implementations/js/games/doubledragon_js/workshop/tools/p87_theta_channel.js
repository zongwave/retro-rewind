"use strict";
/* P5b87 θ 数组写事件流入库件：把 P5b83 的现产流 `aw_tape_*.jsonl` 里落在地址窗口
 * `$030F..$0315` 的 `[W]` 写事件裁成一份**可入库**的通道件（谁、在第几帧、把哪个字节从
 * 什么改成什么、那笔写是哪条指令、属哪个已证例程），供领域线补 `R-FACE-1` 的 L3 归属腿。
 * 起因＝领域线 P5c34 §(b)：`$030F,x` 的写事件流不在任何在盘 tape（通道缺失，不是律不同），
 *   所以归属腿不落。本批补通道，**不新增任何规则，不接 Game::tick()，不改任何已发表工具**。
 * 本工具**不跑机器**：只做「已钉 sha 的源流 → 通道件」的纯裁剪＋在盘名册联结＋ROM 现取解码。
 * ★本批最要紧的一条口径：`cell` 是**字节地址**，不是槽号。窗口 `$030F..$0315` 被三种基址写：
 *     base `$030F`（极角本体）／base `$0311`（另一组实体的朝向字节，X=0/1 时正好落进本窗口）／
 *     `sta ($4),Y` 整页填充（boot 期）。所以件里逐笔带 `base`/`idx=cell-base`/`leg`，
 *     **不给 `slot=cell−$030F` 这种字段**——那会把两个索引空间混成一个（P5b85 §8 第⑧条同类坑）。
 * 验收（跑之前定死，不许事后找齐）：
 *   V1 `[W]` 行的 `ip`（写指令起始址）必须在在盘名册 `evidence/p83_roster.json` 里；
 *      不在 ⇒ 计数并非零退出。名册外＝归属没有出处。
 *   V2 `[W]` 行的 `ea` 复算不出（`na`）⇒ 计数并非零退出（P5b47：写事件 PC ≠ 指令起始 PC）。
 *   V3 `cell` 必须落在 `$030F..$0315`；落在 `$0316`（距离单元，另一条腿）⇒ **排除并计数**
 *      （排除是口径不是违例，但排除数必须进读数）；`pre`/`post` 必须是 0..255；`s` 严格递增。
 *   V4 `ip` 在 ROM 现取解码必须成功；直接寻址形态下解码出的基址必须 ≤ `cell` 且
 *      `idx=cell−base ∈ 0..255`；解码不出基址（`sta ($4),Y` 型间址）⇒ 记 leg=fill，不做基址比对。
 *   V5 装载站 `ph$181bd`（`typepos_table_81b7` 的 `sta $030f,X`）每笔 `post` 必须等于
 *      **ROM 现取**表 `$81EC` 的某个表项；出表值说明源流或镜像动了。
 *   V6 逐带打印 leg 三分／写手站直方／落点直方／取值集合／站内站外——这五件是交给领域侧的
 *      射程口径，槽覆盖与 leg 覆盖都由带子内容决定，不许外推。
 * 用法: node tools/p87_theta_channel.js --from <aw_*.jsonl> --out <通道件.jsonl> [--failfast] */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js"), P=SS.P;
const FROM=arg("--from",""), OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("必须给 --from <源流> 与 --out <通道件>");
const ROSTER=path.join(W,"evidence","p83_roster.json");
if(!fs.existsSync(ROSTER)) throw new Error("缺在盘名册 "+ROSTER+"＝归属没有出处");
const rosterRaw=fs.readFileSync(ROSTER);
const rosterSha=crypto.createHash("sha256").update(rosterRaw).digest("hex");
const ROST=JSON.parse(rosterRaw.toString("utf8"));
const ANG=0x030f, OBJ=0x0311, DIST=0x0316, HI=0x0315, LOAD_IP="ph$181bd";
if(DIST!==HI+1) throw new Error("窗口口径自检失败：排除格 $0316 应与窗口上界 $0315 相邻");
/* 镜像自检：装载站＋两个只写常数角的站＋朝向站＋页填充间址站（镜像换了在这里就抛）*/
{ const want=[[0x181bd,"sta",ANG],[0x0a01c,"sta",ANG],[0x0b0b6,"sta",ANG],[0x129c0,"sta",OBJ]];
  for(const [ph,mn,eff] of want){ const d=SS.dec(ph);
    if(!(d&&d.mn===mn)) throw new Error("写手站自检失败 ph$"+ph.toString(16)+" 应为 "+mn+"，实为 "+((d&&d.text)||"?"));
    const got=(d.abs!==undefined&&d.abs!==null)?d.abs:d.zp;
    if(got!==eff) throw new Error("写手站基址自检失败 ph$"+ph.toString(16)+" 期望 $"+eff.toString(16)+"，实为 "+((d&&d.text)||"?")); }
  const f=SS.dec(0x1fd7b); if(!(f&&f.mn==="sta")) throw new Error("页填充站自检失败 ph$1fd7b 实为 "+((f&&f.text)||"?")); }
const T81EC=Array.from({length:16},(_,i)=>P[0x181ec+i]&0xff);
const TBLSET=new Set(T81EC);
const Dcache=new Map();
const decAt=(ip)=>{ if(!Dcache.has(ip)){ const ph=parseInt(ip.slice(3),16);
    let d=null; try{ d=SS.dec(ph); }catch(e){ d=null; } Dcache.set(ip,d); } return Dcache.get(ip); };
/* ── 读源流 ─────────────────────────────────────────────────────────────── */
const raw=fs.readFileSync(FROM);
const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.toString("utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
const meta=rows[0];
if(meta.t!=="meta"||meta.schema!=="dd2-anglewrites-live-src/v1")
  throw new Error("源流 schema 不是 dd2-anglewrites-live-src/v1："+meta.schema);
if(!(Array.isArray(meta.wRange)&&meta.wRange[0]==="030f"&&meta.wRange[1]==="0316"))
  throw new Error("源流 wRange 不是 030f..0316＝不是 P5b83 那套采集口径："+JSON.stringify(meta.wRange));
const out=[]; let wTot=0,naBad=0,unknown=0,winBad=0,byteBad=0,seqBad=0,decBad=0,baseBad=0,distExcl=0,loadOffTbl=0;
let lastS=-1;
const legCnt={},siteCnt={},cellCnt={},valCnt={},sessCnt={},legVal={},changedCnt={};
for(const r of rows){
  if(r.t!=="W") continue;
  wTot++;
  const ip=r.ip;
  if(!ip||ip==="na"){ naBad++; if(arg("--failfast")) throw new Error("V2 不符：[W] s="+r.s+" 的 ea 复算不出（na）"); continue; }
  const a=typeof r.addr==="string"?parseInt(r.addr,16):r.addr;
  if(a===DIST){ distExcl++; continue; }
  if(!(Number.isInteger(a)&&a>=ANG&&a<=HI)){ winBad++;
    if(arg("--failfast")) throw new Error("V3 不符：[W] s="+r.s+" 落点 "+r.addr+" 既不在窗口也不是 $0316"); continue; }
  if(!(Number.isInteger(r.pre)&&r.pre>=0&&r.pre<=255)||!(Number.isInteger(r.post)&&r.post>=0&&r.post<=255)) byteBad++;
  if(!(r.s>lastS)) seqBad++; lastS=r.s;
  const ent=ROST[ip];
  if(!ent){ unknown++; if(arg("--failfast")) throw new Error("V1 不符：站 "+ip+" 不在名册（名册 sha "+rosterSha.slice(0,12)+"…）"); }
  const d=decAt(ip);
  if(!d){ decBad++; if(arg("--failfast")) throw new Error("V4 不符：站 "+ip+" 在 ROM 现取解码不出"); continue; }
  let base=null;
  if(d.abs!==undefined&&d.abs!==null) base=d.abs; else if(d.zp!==undefined&&d.zp!==null) base=d.zp;
  let leg,idx=null;
  if(base===null||base===0x0004){ leg="fill"; }
  else if(!(base<=a&&a-base<=255)){ baseBad++; leg=a===ANG||a===ANG+1?"ang":"other";
    if(arg("--failfast")) throw new Error("V4 不符：站 "+ip+" 基址 $"+(base===null?"?":base.toString(16))+" 与落点 "+r.addr+" 差越界"); }
  else{ idx=a-base;
    leg=(base===ANG)?"ang":(base===OBJ)?"obj":"other"; }
  if(ip===LOAD_IP&&!TBLSET.has(r.post)) loadOffTbl++;
  const sk=r.sess?("k"+(r.sess.k!==undefined?r.sess.k:JSON.stringify(r.sess))):"out";
  legCnt[leg]=(legCnt[leg]||0)+1;
  siteCnt[ip]=(siteCnt[ip]||0)+1;
  cellCnt[r.addr]=(cellCnt[r.addr]||0)+1;
  valCnt[r.post]=(valCnt[r.post]||0)+1;
  sessCnt[sk]=(sessCnt[sk]||0)+1;
  (legVal[leg]=legVal[leg]||new Set()).add(r.post);
  if(r.pre!==r.post) changedCnt[ip]=(changedCnt[ip]||0)+1;
  out.push({s:r.s,f:r.f,cell:a,base,ix:idx,pre:r.pre,post:r.post,ip,
    txt:d.text||"",leg,rout:ent?ent.name:"?",sess:sk});
}
const legValOut={}; for(const k of Object.keys(legVal)) legValOut[k]=[...legVal[k]].sort((x,y)=>x-y);
const hdr={t:"meta",schema:"dd2-theta-write-channel/v1",tape:meta.tape,frames:meta.frames,
  wRangeLo:"030f",wRangeHi:"0315",excluded:"0316",angBase:"$030f",objBase:"$0311",
  cellIsAddressNotSlot:true,
  srcSchema:meta.schema,srcSha256:srcSha,
  rosterFile:"evidence/p83_roster.json",rosterSha256:rosterSha,rosterEntries:Object.keys(ROST).length,
  romTbl81ec:T81EC,loadIp:LOAD_IP,
  counts:{Wsrc:wTot,rows:out.length,distExcl,legs:legCnt}};
fs.writeFileSync(OUT,[JSON.stringify(hdr)].concat(out.map(x=>JSON.stringify(x))).join("\n")+"\n");
const bad=naBad+unknown+winBad+byteBad+seqBad+decBad+baseBad+loadOffTbl;
console.log("[通道] "+meta.tape+" 帧 "+meta.frames+"：窗口写 "+out.length+" 笔（源流 [W] "+wTot+"／排除 $0316 "+distExcl+" 笔）");
console.log("[闸门] V1 名册外="+unknown+" V2 na="+naBad+" V3 窗口/值域/序="+winBad+"/"+byteBad+"/"+seqBad+" V4 解码/基址="+decBad+"/"+baseBad+" V5 装载站出表值="+loadOffTbl);
console.log("[leg 三分] "+JSON.stringify(legCnt)+"　★ang=base$030f　obj=base$0311（另一组实体的朝向字节，落进同一地址窗口）　fill=sta ($4),Y");
console.log("[各 leg 取值] "+JSON.stringify(legValOut));
console.log("[写手站] "+Object.keys(siteCnt).length+" 站，其中改过值的 "+Object.keys(changedCnt).length+" 站");
console.log("[写手站直方 前10] "+JSON.stringify(Object.entries(siteCnt).sort((a,b)=>b[1]-a[1]).slice(0,10)));
console.log("[落点直方] "+JSON.stringify(cellCnt));
console.log("[θ 取值全集] "+JSON.stringify(valCnt));
console.log("[站内/站外] "+JSON.stringify(sessCnt));
console.log("[装载站 "+LOAD_IP+"] "+(siteCnt[LOAD_IP]||0)+" 笔，post 全在 ROM 表 $81EC 值域="+(loadOffTbl===0));
console.log("[源流 sha256] "+srcSha);
console.log("[名册 sha256] "+rosterSha);
console.log("[结论] 闸门违例="+bad+"（0 才算本带通过）");
process.exit(bad?1:0);
