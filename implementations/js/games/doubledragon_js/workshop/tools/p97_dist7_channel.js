"use strict";
/* P5b97 距离单元全七槽写事件通道件裁剪器（零规则落地：不命名 R-MOVE-2／R-MOVE-3、
 *  不接 Game::tick()、implementations/rust/** 零改动、golden／idiom／契约／已发表
 *  tools／evidence 一字未动、sabotage 区零改动零 stage）
 *
 * 输入：`tools/p97_dist7_writes.js` 的现产流（schema dd2-dist7-stream/v1；不入库）
 * 输出：`p97_dist7_channel_<band>.jsonl`，schema dd2-dist7-channel/v1
 *   meta 行＋每笔距离单元写一行（t=w）＋每个内核入口一行（t=k，带同槽最后一笔写的配对结论）
 *
 * 要回答的问题＝「内核入口读到的 d 是从哪笔写来的」在**全七槽**上是否闭合：
 *   P5b88 的写手账 cell 恒等于 $0316（只有槽 0），槽 1..6 从来没被观测；
 *   而 P5b96 通道件里内核读到的 d 有 5 与 7，槽 0 的账解释不了 ⇒ 这批把窗口换成
 *   $0316..$031C 全槽，并把每笔写与每次内核放在**同一条事件序号**上配对
 *   （按帧号打平会造出假反例：ph$083b9 与内核同帧，见证据文 §5 第 1 条）。
 * 装载腿分类口径**派生自已发表 `tools/p88_dist_channel.js`**（A 定义链走法＋档位表＋预测表）：
 *   `selector_static.buildDefIndex()` 给候选赋值指令，再用该指令自己的操作数算预测值。
 *   本文件不另造一套反汇编；差别＝基址判定按**数组基址 $0316**（写手站 `sta $0316,X`
 *   的 X＝槽号，所以七槽共用一条站）。
 * 归属口径（与 trace7_index_ledger／motionTailOf 同一条）＝向量表项 `$80CA+2*(raw&$7F)`
 *   是 $8000-$9FFF 逻辑址，这个窗口 bank 直映射（p2log(ph)==ph），所以直接拿表项值查
 *   `SS.routineAt()` 得 handler 例程；站址也查 `SS.routineAt(站址)`，两者落在**同一条例程**
 *   ⇒ 该站归属这条 handler（记索引集 hidx 与例程名）。整页填充例程 `page4_fill_shift`
 *   （`sta ($4),Y`，逻辑 $BD7B）不是向量落点，单列 fill 档，不参与 handler 归属。
 * 名册 `evidence/p83_roster.json` **只读**联结：站址在册时，册内 name 必须与 routineAt
 *   给的例程名相等（不等即 V6 违例）；不在册的新站登记 inRoster=false。
 * 闸门（任一非零即非零退出，原因打印在 stdout）：
 *   V1 源流 schema／wRange 必须是本批采集口径
 *   V2 每笔写都必须复算出写指令起始址（na≠0 即违例）
 *   V3 写手站 ROM 现取解码必须是 sta 且基址＝$0316（整页填充 sta ($4),Y 单列 fill 档）
 *      ＋落点必须＝ $0316+slot ＋pre/post 必须是字节
 *   V4 可预测档逐笔预测必须等于观察 post：
 *      imm＝写手站自己的 lda #imm；self:<alu>＝自读折半/移位；
 *      load＝ROM 表读（lda $8240,Y 型），预测值＝执行代码所在窗口里那枚 ROM 字节，
 *            前提是装载腿到本站之间指令直线且索引寄存器没被动过（legClean）；
 *      xfer:tya＝没有 A 腿可复算，改判"观察值必须落在本例程体内该站之前的 ldy #imm 值域内"
 *   V5 每个内核入口都必须能在同一条事件序号上找到该槽此前的一笔写，且该笔 post＝内核读到的 d
 *   V6 每个写手站都必须归进向量表某项的 handler 例程（fill 档除名，但 fill 站址必须逐字等于
 *      已登记的整页填充站），且在册站的名册名必须与 routineAt 例程名相等
 *   V7 内核入口读到的七格读数 dv[0..6] 里，凡此前被写过至少一次的槽，必须等于该槽最后一笔
 *      写的 post（＝写通道没有漏记的独立反证） */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const SS=require("./selector_static.js");
const FROM=arg("--from",""),OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("必须给 --from <现产流> 与 --out <通道件>");
const ROSTER=path.join(W,"evidence","p83_roster.json");
if(!fs.existsSync(ROSTER)) throw new Error("缺在盘名册 "+ROSTER+"＝归属没有出处");
const rosterRaw=fs.readFileSync(ROSTER);
const rosterSha=crypto.createHash("sha256").update(rosterRaw).digest("hex");
const ROST=JSON.parse(rosterRaw.toString("utf8"));
const DBASE=0x0316, DSLOTS=7, WLO=0x0316, WHI=0x031c;
const VTB=0x80ca, VTN=128, P=SS.P;
const FILL_SITE="ph$1fd7b", FILL_ROUT="page4_fill_shift";
const ALUA=new Set(["asl","lsr","rol","ror","inc","dec","ora","and","eor","adc","sbc"]);
const XFER=new Set(["tax","txa","tay","tya"]);
const hex2=(v)=>(v&0xff).toString(16).padStart(2,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const DI=SS.buildDefIndex();
const Dcache=new Map();
const decAt=(ph)=>{ if(!Dcache.has(ph)){ let d=null; try{ d=SS.dec(ph); }catch(e){ d=null; } Dcache.set(ph,d); } return Dcache.get(ph); };
/* ── 向量表 → handler 例程（ROM 现算；口径见文件头）──────────────────────────── */
const VEC=[]; for(let i=0;i<VTN;i++) VEC.push(P[VTB+2*i]|(P[VTB+2*i+1]<<8));
if(VEC.some((t)=>t<0x8000||t>0x9fff)) throw new Error("向量表有项落在 $8000-$9FFF 之外＝本批归属口径作废");
for(const t of VEC) if(SS.p2log(t)!==t) throw new Error("向量表项 "+hex4(t)+" 的 p2log 不等于自身＝不是直映射窗口");
const IDX_BY_ROUT=new Map();
for(let i=0;i<VTN;i++){ const r=SS.routineAt(VEC[i]); if(!r) continue;
  if(!IDX_BY_ROUT.has(r.name)) IDX_BY_ROUT.set(r.name,[]);
  IDX_BY_ROUT.get(r.name).push(i); }
/* 一个例程名 ↔ 若干个向量索引；反过来一个索引也可能与别的索引同落点，两张表都留着 */
const ROUT_OF_ENTRY=new Map(); for(let i=0;i<VTN;i++){ const r=SS.routineAt(VEC[i]); ROUT_OF_ENTRY.set(i,r?r.name:null); }
/* 站址 → 例程 → 该例程是否是向量落点例程 */
function attrib(ph){ const r=SS.routineAt(ph);
  if(!r) return {rout:null,hidx:null,entry:null,isVec:false,spanless:true};
  const ix=IDX_BY_ROUT.get(r.name);
  return {rout:r.name,hidx:ix?ix.slice():null,entry:ix?hex4(VEC[ix[0]]):null,
    isVec:!!ix,spanless:false,domain:r.domain||""}; }
/* 例程体内、本站之前的 ldy #imm 立即数集合（tya 档的值域证人）*/
const LDYcache=new Map();
/* 值域证人＝**本站所在那一段 span 内、本站址之前**出现过的 ldy #imm 立即数集合。
 * 这是 Y 的**上界近似**（同段里可能有走不到的分支），不是「Y 只可能是这几个值」的完全刻画；
 * 两处踩坑（都记进证据文 §5 第 3 条）：首版扫了例程的全部 span，把别的段一条指令算进值域，
 * 证人变松；第二版改成逐字节滑窗解码，把 `lda $bf,X` 的操作数 0xA0 当成一条 `ldy #$A0`
 * 收进值域（值域多出 160）。现在按指令长度从段首线性走一遍，只在本站所在段、本站址之前收。*/
function ldyImmsBefore(routName,ph){ const key=routName+":"+ph; if(LDYcache.has(key)) return LDYcache.get(key);
  const r=(SS.routineByName||new Map()).get(routName); const set=new Set();
  if(r){ const sp=r.spans.filter(([lo,hi])=>ph>=lo&&ph<hi);
    for(const [lo,hi] of sp){ let q=lo;                        // ★按指令长度走，不逐字节滑
      for(let n=0;n<256&&q<Math.min(hi,ph);n++){ const d=decAt(q); if(!d||!(d.len>0)) break;
        if(d.len===2&&d.mn==="ldy"&&d.md==="i") set.add(d.imm&0xff);
        q+=d.len; } } }
  LDYcache.set(key,set); return set; }
/* ── 装载腿（派生自 p88_dist_channel.js）─────────────────────────────────────── */
function aChain(ipPh){ const ch=[]; let cur=ipPh;
  for(let hop=0;hop<4;hop++){ const d=DI.byNext[cur]; if(!d) break; ch.push(d);
    if(d.mn==="lda"||XFER.has(d.mn)) break;
    if(!ALUA.has(d.mn)) break; cur=d.ph; }
  return ch; }
const baseOf=(d)=>(d.abs!==undefined&&d.abs!==null)?d.abs:((d.zp!==undefined&&d.zp!==null)?d.zp:null);
/* 本核 SPEC 的寻址模式字母表（selector_static.eaOf 同一套）：
 *   z=零页 / X=零页,X / Y=零页,Y / a=绝对 / A=绝对,X / B=绝对,Y / J=($zp),Y
 * 首版写成 "模式串里有没有 X/Y 字母"⇒ `lda $8240,Y`（md=B）读不出索引、退化成 reg=0，
 * 于是 ph$08204 的 34 笔装载全按 $8240+0＝4 预测，被观察值 2 当场否证（见证据文 §5 第 2 条）。*/
const IDX_OF_MD={X:"X",Y:"Y",A:"X",B:"Y",J:"Y"};
const idxOf=(d)=>IDX_OF_MD[d.md]||null;
function classify(ipPh){
  const st=decAt(ipPh);
  if(!st||st.mn!=="sta") return {cls:"nosta",src:null,note:"写手站解码不出或不是 sta"};
  if(st.md==="J") return {cls:"fill",src:null,note:"sta ($4),Y 整页填充，落点由运行期间址决定"};
  const sb=baseOf(st), si=idxOf(st);
  if(sb!==DBASE) return {cls:"wrongbase",src:null,note:"sta 基址 $"+(sb===null?"?":sb.toString(16))+" 不是 $0316"};
  const ch=aChain(ipPh);
  if(!ch.length) return {cls:"unknown",src:null,note:"装载站索引里没有 A 的候选定义"};
  const ld=ch.filter((x)=>x.mn==="lda").pop();
  const alu=ch.filter((x)=>ALUA.has(x.mn)&&x.ph<ipPh).pop();
  const tr=ch.filter((x)=>XFER.has(x.mn)).pop();
  if(ld&&ld.md==="i") return {cls:"imm",imm:ld.imm,src:hex5(ld.ph),note:ld.mn+" #"+hex2(ld.imm)};
  if(ld&&alu&&ld.ph<alu.ph&&baseOf(ld)===sb&&idxOf(ld)===si)
    return {cls:"self:"+alu.mn.toUpperCase(),src:hex5(ld.ph),alu:alu.mn,note:ld.mn+" 自读 "+alu.mn};
  if(tr&&(!ld||tr.ph>ld.ph)) return {cls:"xfer:"+tr.mn,src:hex5(tr.ph),note:tr.mn};
  if(ld) return {cls:"load",src:hex5(ld.ph),srcPh:ld.ph,srcBase:baseOf(ld),srcIdx:idxOf(ld),
    note:ld.mn+" 取 $"+(baseOf(ld)===null?"?":baseOf(ld).toString(16))+(idxOf(ld)?","+idxOf(ld):"")};
  return {cls:"unknown",src:hex5(ch[ch.length-1].ph),note:"链上没有装载指令"}; }
const PRED={"self:LSR":(pre)=>pre>>1,"self:ASL":(pre)=>(pre<<1)&0xff,
  "self:ROL":(pre)=>((pre<<1)&0xff)|(pre>>7),"self:INC":(pre)=>(pre+1)&0xff,"self:DEC":(pre)=>(pre+255)&0xff};
/* ROM 读数：装载腿读的是逻辑 $8000-$BFFF 的 ROM 字节。执行代码所在的 8K 块决定窗口基址，
 * 逻辑址先换算回**同一物理窗口**的线性址再取字节；跨窗（代码在 $A000 窗、读数在 $8000 窗）
 * 静态给不出唯一答案 ⇒ 返回 null，该笔不做预测（禁止拿另一份副本冒充）。 */
function romByteAt(codePh,log){ if(log===null||log<0x8000||log>0xbfff) return null;
  const wb=0x8000+(((codePh>>13)&1)?0x2000:0), lo=wb, hi=wb+0x1fff;
  if(log<lo||log>hi) return null;
  return P[(codePh&~0x1fff)+(log-lo)]; }
/* 装载腿到写手站之间必须是指令直线：出现别的指令（尤其改索引寄存器的）即不做预测 */
const IDX_TOUCH={X:new Set(["ldx","dex","inx","tax","pla"]),Y:new Set(["ldy","dey","iny","tya","pla"])};
function legClean(ldPh,ipPh,idx){ if(ldPh===null||ldPh>=ipPh) return false;
  let q=ldPh;
  for(let hop=0;hop<6&&q<ipPh;hop++){ const d=decAt(q); if(!d||!(d.len>0)) return false;
    if(q!==ldPh){ if(d.md==="r"||["jmp","jsr","rti","rts","brk"].includes(d.mn)) return false;
      if(idx&&IDX_TOUCH[idx]&&IDX_TOUCH[idx].has(d.mn)) return false; }
    q+=d.len; }
  return q===ipPh; }
/* ── 读源流 ─────────────────────────────────────────────────────────────────── */
const raw=fs.readFileSync(FROM);
const srcSha=crypto.createHash("sha256").update(raw).digest("hex");
const rows=raw.toString("utf8").split("\n").filter((x)=>x.trim()).map((x)=>JSON.parse(x));
const bad=[];
function fail(v,msg){ console.log("FAIL "+v+"："+(msg||[]).join("\n  ")); process.exit(2); }
if(rows.length<2) fail("V1",["源流只有 meta 行"]);
const meta=rows[0];
if(meta.t!=="meta"||meta.schema!=="dd2-dist7-stream/v1") fail("V1",["源流 schema 不是 dd2-dist7-stream/v1："+meta.schema]);
if(!(Array.isArray(meta.wRange)&&meta.wRange[0]==="$0316"&&meta.wRange[1]==="$031c")) fail("V1",["源流 wRange 不是 $0316..$031c："+JSON.stringify(meta.wRange)]);
const WR=rows.filter((r)=>r.t==="w"), KK=rows.filter((r)=>r.t==="k"), sumRow=rows[rows.length-1];
if(sumRow&&sumRow.t==="sum"){ if(sumRow.wWrites!==WR.length) fail("V1",["源流 sum.wWrites="+sumRow.wWrites+" ≠ 实际 w 行 "+WR.length]);
  if(sumRow.kernels!==undefined&&sumRow.kernels!==KK.length) fail("V1",["源流 sum.kernels="+sumRow.kernels+" ≠ 实际 k 行 "+KK.length]); }
/* 逐事件序号必须严格递增且唯一（V5／V7 的配对前提）*/
{ const ev=rows.filter((r)=>r.t!=="meta"&&r.t!=="sum"); let prev=0;
  for(const r of ev){ if(!(Number.isInteger(r.i)&&r.i>prev)) fail("V1",["事件序号不递增：i="+r.i+"（上一条 "+prev+"）"]); prev=r.i; }
  if(WR.length+KK.length!==ev.filter((r)=>r.t==="w"||r.t==="k").length) fail("V1",["内部计数不等"]); }
const lastWrites=[[],[],[],[],[],[],[]];
const out=[]; const siteTab={}; const fillTab={};
const bySlotW=new Array(DSLOTS).fill(0), bySlotPost=Array.from({length:DSLOTS},()=>({}));
const kHistD={}; let nW=0,nK=0,ksSeq=0;
for(const r of rows){
  if(r.t==="w"){
    nW++;
    if(!r.ip){ fail("V2",["i="+r.i+" 落点 "+r.cell+" 的写指令起始址复算不出（na）"]); continue; }
    if(!(Number.isInteger(r.slot)&&r.slot>=0&&r.slot<DSLOTS))
      { bad.push("V3 i="+r.i+" slot 不是 0..6："+r.slot); continue; }
    if(parseInt(r.cell.slice(1),16)!==DBASE+r.slot)
      { bad.push("V3 i="+r.i+" 落点 "+r.cell+" 不等于 $0316+slot("+r.slot+")"); continue; }
    if(!(Number.isInteger(r.pre)&&r.pre>=0&&r.pre<=255)||!(Number.isInteger(r.post)&&r.post>=0&&r.post<=255))
      { bad.push("V3 i="+r.i+" pre/post 不是字节："+r.pre+"/"+r.post); continue; }
    const ph=parseInt(r.ip.slice(3),16);
    const d=decAt(ph);
    if(!d||d.mn!=="sta"){ bad.push("V3 i="+r.i+" 站 "+r.ip+" ROM 解码不出 sta（实为 "+(d?d.text:"解不动")+"）"); continue; }
    const at=attrib(ph);
    if(!at.rout){ bad.push("V6 i="+r.i+" 站 "+r.ip+" 归不进任何已证例程"); continue; }
    const info=classify(ph);
    if(info.cls==="nosta"||info.cls==="wrongbase"){ bad.push("V3 i="+r.i+" 站 "+r.ip+" 档位 "+info.cls+"（"+info.note+"）"); continue; }
    /* V6 归属：fill 档必须逐字等于已登记的整页填充站；其余必须落在向量落点例程体内 */
    if(info.cls==="fill"){ if(r.ip!==FILL_SITE||at.rout!==FILL_ROUT)
      { bad.push("V6 i="+r.i+" fill 档站 "+r.ip+"/"+at.rout+" 不是已登记的 "+FILL_SITE+"/"+FILL_ROUT); continue; } }
    else if(!at.isVec){ bad.push("V6 i="+r.i+" 站 "+r.ip+" 的例程 "+at.rout+" 不是向量表任何项的落点"); continue; }
    /* 在册站的名册名必须与例程名相等 */
    const ent=ROST[r.ip];
    if(ent&&ent.name&&ent.name!==at.rout)
      { bad.push("V6 i="+r.i+" 站 "+r.ip+" 名册名 "+ent.name+" ≠ routineAt 例程名 "+at.rout); continue; }
    let pred=null, domain=null;
    if(info.cls==="imm") pred=info.imm;
    else if(PRED[info.cls]) pred=PRED[info.cls](r.pre);
    else if(info.cls==="load"&&info.srcBase!==null&&info.srcBase>=0x8000){
      const reg=info.srcIdx==="X"?r.x:info.srcIdx==="Y"?r.y:(info.srcIdx===null?0:undefined);
      if(!Number.isInteger(reg)) bad.push("V4 i="+r.i+" 站 "+r.ip+" load 档缺索引寄存器读数（源流没带 x/y）＝无法复算");
      else if(!legClean(info.srcPh,ph,info.srcIdx)) bad.push("V4 i="+r.i+" 站 "+r.ip+" 装载腿 "+(info.src||"?")+" 到本站之间不是指令直线＝预测前提不成立");
      else { const rb=romByteAt(ph,(info.srcBase+(info.srcIdx?reg:0))&0xffff);
        if(rb===null) bad.push("V4 i="+r.i+" 站 "+r.ip+" 装载腿读 $"+info.srcBase.toString(16)+"+"+reg+" 跨出执行代码所在窗口＝取不到 ROM 字节");
        else pred=rb; } }
    else if(info.cls==="xfer:tya"){ domain=[...ldyImmsBefore(at.rout,ph)].sort((a,b)=>a-b);
      if(!domain.length) bad.push("V4 i="+r.i+" 站 "+r.ip+" tya 档在本例程体内该站之前找不到 ldy #imm＝值域没有证人");
      else if(domain.indexOf(r.post)<0) bad.push("V4 i="+r.i+" f="+r.f+" 站 "+r.ip+" tya 档观察 "+r.post+" 不在 ldy #imm 值域 ["+domain.join(",")+"]"); }
    if(pred!==null&&pred!==r.post)
      bad.push("V4 i="+r.i+" f="+r.f+" 站 "+r.ip+" 档 "+info.cls+" 预测 "+pred+" ≠ 观察 "+r.post);
    const tab=info.cls==="fill"?fillTab:siteTab, key=r.ip;
    if(!tab[key]) tab[key]={ip:key,rout:at.rout,hidx:at.hidx,handler:at.entry,cls:info.cls,
      leg:info.src||null,legRom:info.cls==="load"&&info.srcBase!==null?("$"+info.srcBase.toString(16)+(info.srcIdx?","+info.srcIdx:"")):null,
      inRoster:!!ent,n:0,vals:{},slots:{},predBad:0,note:info.note};
    const st=tab[key]; st.n++;
    st.vals[r.post]=(st.vals[r.post]||0)+1; st.slots[r.slot]=(st.slots[r.slot]||0)+1;
    if(pred!==null&&pred!==r.post) st.predBad++;
    bySlotW[r.slot]++; bySlotPost[r.slot][r.post]=(bySlotPost[r.slot][r.post]||0)+1;
    lastWrites[r.slot].push({i:r.i,post:r.post,ip:r.ip,cls:info.cls,f:r.f});
    out.push({t:"w",i:r.i,f:r.f,cell:r.cell,slot:r.slot,pre:r.pre,post:r.post,ip:r.ip,
      mn:r.mn,txt:d.text||r.txt||"",hidx:info.cls==="fill"?null:at.hidx,
      handler:info.cls==="fill"?null:at.entry,rout:at.rout,inRoster:!!ent,
      cls:info.cls,leg:info.src||null,pred,tyaDomain:domain});
  } else if(r.t==="k"){
    nK++; ksSeq++; kHistD[r.d]=(kHistD[r.d]||0)+1;
    const lo=lastWrites[r.s]||[]; const lw=lo.length?lo[lo.length-1]:null;
    let verdict;
    if(!lw) verdict="none";
    else verdict=(lw.post===r.d)?"ok":"bad";
    if(verdict!=="ok") bad.push("V5 k#"+ksSeq+" i="+r.i+" f="+r.f+" 槽 "+r.s+" 读到 d="+r.d+
      (lw?" 但同槽最后一笔写 i="+lw.i+" post="+lw.post+"（站 "+lw.ip+"）":"（该槽此前没有任何写）"));
    /* V7 内核入口的七格读数：写过至少一次的槽必须等于该槽最后一笔写的 post */
    const dvBad=[];
    if(Array.isArray(r.dv)){ for(let q=0;q<DSLOTS;q++){ const lq=lastWrites[q];
        if(!lq||!lq.length) continue;
        if(lq[lq.length-1].post!==(r.dv[q]&0xff)) dvBad.push("格 "+q+" 读数 "+r.dv[q]+" ≠ 最后写 "+lq[lq.length-1].post); } }
    else bad.push("V7 k#"+ksSeq+" 源流内核行没有 dv[7] 读数＝反证腿无从执行");
    if(dvBad.length) bad.push("V7 k#"+ksSeq+" i="+r.i+" f="+r.f+" "+dvBad.join("／"));
    out.push({t:"k",i:r.i,ks:ksSeq,f:r.f,kf:r.f,s:r.s,theta:r.theta,d:r.d,dv:r.dv||null,
      wI:lw?lw.i:null,wPost:lw?lw.post:null,wIp:lw?lw.ip:null,verdict});
  } }
if(bad.length) fail("V",bad.slice(0,20));
/* ── 出件 ─────────────────────────────────────────────────────────────────── */
const kRows=out.filter((r)=>r.t==="k");
const clsCnt={}; out.filter((r)=>r.t==="w").forEach((r)=>{clsCnt[r.cls]=(clsCnt[r.cls]||0)+1;});
const hdr={t:"meta",schema:"dd2-dist7-channel/v1",tape:meta.tape,budget:meta.budget,
  srcSchema:meta.schema,srcSha256:srcSha,
  window:{lo:"$0316",hi:"$031c",base:"$0316",slots:DSLOTS,slotNote:"$0316,x＝距离单元，x＝槽号"},
  defIndex:"selector_static.buildDefIndex()",classifier:"派生自 tools/p88_dist_channel.js（A 定义链＋档位表＋预测表）",
  attrib:"SS.routineAt(站址).name === SS.routineAt(向量表项).name 的同一条例程（口径同 trace7_index_ledger/motionTailOf）",
  rosterFile:"evidence/p83_roster.json",rosterSha256:rosterSha,rosterEntries:Object.keys(ROST).length,
  vecTable:hex4(VTB),vecN:VTN,vecDistinctRoutines:IDX_BY_ROUT.size,
  fillSite:FILL_SITE,fillRoutine:FILL_ROUT,
  counts:{w:nW,k:nK,kOk:kRows.filter((r)=>r.verdict==="ok").length,
          kBad:kRows.filter((r)=>r.verdict==="bad").length,kNone:kRows.filter((r)=>r.verdict==="none").length},
  bySlotWrites:bySlotW,bySlotPost,kernelDHist:kHistD,classes:clsCnt,
  sites:siteTab,fills:fillTab};
fs.writeFileSync(OUT,[JSON.stringify(hdr)].concat(out.map((x)=>JSON.stringify(x))).join("\n")+"\n");
console.log("wrote "+OUT+"  写="+nW+" 内核="+nK+"(ok="+hdr.counts.kOk+"/bad="+hdr.counts.kBad+"/none="+hdr.counts.kNone+")"
  +" 档位="+JSON.stringify(clsCnt)
  +" 站数="+Object.keys(siteTab).length+"(在册 "+Object.values(siteTab).filter((s)=>s.inRoster).length
  +"/新站 "+Object.values(siteTab).filter((s)=>!s.inRoster).length+") fill站="+Object.keys(fillTab).length
  +" 内核d="+JSON.stringify(kHistD));
