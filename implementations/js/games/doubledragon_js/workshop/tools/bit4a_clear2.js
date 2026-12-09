"use strict";
/* P5b24 清除侧分析器（纯取证）。输入＝bit4a_clear.js 的 jsonl。
 * 章节：[H0] 量具自检（含影子重放闭合）／[H1] 掩码站到达集合恒等／[H2] 逐站「执行≠关掉活位」
 * 值判定／[H3] 关闭事件的三层对拍（路由预测 ↔ 写手实写 ↔ 帧末净变化）／[H4] 正反格子
 * 　[H5] SET→CLR 窗口表＋与 P5b22 已发表数对拍／[H6] 重开侧（谁把选择子换回低 7 位）
 * 　[H7] 其余字段区分力／[L3][L3b] 干预对照。
 * 纪律：FP/FN 分开报（FP＝预测关掉却没关＝还有第二道分支；FN＝没预测却关了＝普查有漏网写手）；
 * 负面证据照抄不删；干预对照必须剥掉元数据（s/iv）后比较，且先做偏移越界／逆序／标记数三项自检。*/
const fs=require("fs");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const CL=require("./bit4a_clear_static.js"), SS=require("./selector_static.js");
const MASKED=CL.CLEAR_STATIONS.filter((s)=>s.shape==="mask");
const BLIND=CL.CLEAR_STATIONS.filter((s)=>s.shape==="blind");
const WMAP=new Map(); for(const s of CL.CLEAR_STATIONS) WMAP.set("ph$"+s.writer.toString(16),s);
const MASK_INIT=new Set([...CL.MASK_INIT.keys()]);
const BIT7=0x80, NSLOT=7;
const load=(p)=>fs.readFileSync(p,"utf8").trim().split("\n").map((l)=>JSON.parse(l));
const rows=(f)=>arg(f,null);
function base(an,tag){
  const L=load(an);
  const by=(t)=>L.filter((l)=>l.t===t);
  const S=by("S"),E=by("E"),B=by("B"),W=by("W"),R=by("R"),F=by("F"),PK=by("PK"),IV=by("IV");
  console.log("== [H0] 量具自检");
  console.log("  行数="+L.length+"  事件计数="+JSON.stringify(L.reduce((a,l)=>(a[l.t]=(a[l.t]||0)+1,a),{})));
  const noIp=W.filter((l)=>!l.ip||l.txt==="(未反解)").length+R.filter((l)=>!l.ip||l.txt==="(未反解)").length;
  const noOwn=[...W,...R].filter((l)=>!l.own).length;
  console.log("  [W]/[R] 写指令反解失败="+noIp+"（必须 0）  所属例程未归属="+noOwn+"（必须 0）");
  console.log("  [S] 路由现场="+S.length+"  [E] 掩码站入口="+E.length+"  [B] 分支事件="+B.length+
    "  [W]="+W.length+"  [R]="+R.length+"  [F]="+F.length+"  [PK]="+PK.length+"  [IV]="+IV.length);
  /* 影子重放：从首条观察起按 seq 施加 W/R/PK，与每个 S/E 现场和每个帧末快照逐槽比较 */
  const entryIv=IV.filter((l)=>l.chan==="entry");
  if(!entryIv.length){
    let sh4a=new Array(NSLOT).fill(null), sh43=new Array(NSLOT).fill(null), mism=[], applied=0;
    const chk=(f,slot,v4a,v43,src)=>{ if(sh4a[slot]===null||sh43[slot]===null) return;
      if(sh4a[slot]!==v4a||sh43[slot]!==v43) mism.push({src,f,slot,exp:[sh43[slot],sh4a[slot]],got:[v43,v4a]}); };
    for(const l of L){
      if(l.t==="W"||l.t==="R"){ const arr=(l.t==="W")?sh4a:sh43; if(arr[l.slot]===null) arr[l.slot]=l.vpre;
        arr[l.slot]=l.v; applied++; }
      else if(l.t==="PK"){ const arr=(l.addr>=0x4a)?sh4a:sh43; if(arr[l.slot]===null) arr[l.slot]=l.vpre;
        arr[l.slot]=l.v; applied++; }
      else if(l.t==="S") chk(l.f,l.slot,l.v4a,l.v43,"S");
      else if(l.t==="E") chk(l.f,l.slot,l.v4a,l.v43,"E");
      else if(l.t==="F"){ for(let i=0;i<NSLOT;i++) chk(l.f,i,l.q4a[i],l.q43[i],"F"); } }
    console.log("  影子重放：施加写入="+applied+"  比较点(槽次)="+
      (S.length+E.length+F.length*NSLOT)+"  失配="+mism.length+
      (mism.length?"  样例="+JSON.stringify(mism.slice(0,3)):"   ⇒ 写手普查在这两带内无漏网"));
  } else console.log("  影子重放：本文件含入口通道干预（"+entryIv.length+
    " 条 IV 不经 bus.write）⇒ 干预带不做重放，只在基线上做重放");
  /* 入口壳停点 × 决策前 bit7 交叉表（P5b23 的机器见证沿用）*/
  const cross=new Map(); for(const e of E){ const k=e.pcPost+" \\ 决策前 b7="+e.b7+" → 停后 b7="+e.b7Post;
    cross.set(k,(cross.get(k)||0)+1); }
  console.log("  [E] 入口壳停点 ×（决策前→停点后）$43 bit7 交叉表="+JSON.stringify([...cross.entries()].sort()));
  return {L,S,E,B,W,R,F,PK,IV};
}
function arrival(d){
  console.log("\n== [H1] 掩码清除站的到达集合恒等（预测＝入口**决策前** $43 bit7=0 ⇒ 站头 bmi 落空 ⇒ 写手必执行）");
  let sumFP=0,sumFN=0,sumDis=0;
  for(const s of MASKED){ const tag=s.tag, wip="ph$"+s.writer.toString(16);
    const Es=d.E.filter((l)=>l.st===tag), Ws=d.W.filter((l)=>l.ip===wip);
    const Bs=d.B.filter((l)=>l.st===tag&&l.ph==="ph$"+s.gate.toString(16));
    /* 匹配口径（本批改写，P5b23 勘误⑤的后续）：**按执行流序（seq）FIFO 配对**，不再按 (帧,槽) 分桶。
     * 原因＝advL3 的 ivE 干预带暴露出 2 对 FP/FN，逐条核下来全是「入口在 f、写手在 f+1」的
     * 跨 VBlank 长链（与 P5b9 的 RTS 帧归属同源）：分桶法把同一次调用拆成一行 FP 一行 FN。
     * FIFO 安全性＝一次入口最多一个写手（同批已验「一次入口内写手>1 次=否」）＋两者都按 seq 递增；
     * 帧号不再参与配对，只留作下面 cross-check 的输出。*/
    const predE=Es.filter((x)=>x.b7===0).sort((a,b)=>a.s-b.s);
    const Ws2=[...Ws].sort((a,b)=>a.s-b.s);
    let hit=0,ei=0; const orphanW=[];
    const merged=[...predE.map((e)=>({k:"e",s:e.s})),...Ws2.map((w)=>({k:"w",s:w.s,o:w}))]
      .sort((a,b)=>a.s-b.s);
    for(const it of merged){ if(it.k==="e") ei++;
      else if(ei>0){ ei--; hit++; } else orphanW.push(it.o.f+"#"+it.o.slot); }
    const FPn=ei;
    const btk0=Bs.filter((l)=>l.tkn===0).length, btk1=Bs.filter((l)=>l.tkn===1).length;
    const dis1=btk0-Ws.length, dis2=(Es.length-btk0-btk1);
    sumFP+=FPn; sumFN+=orphanW.length; sumDis+=Math.abs(dis1)+Math.abs(dis2);
    console.log("  "+tag.padEnd(7)+" 入口="+Es.length+"（决策前 b7=0 ⇒ 预测到达 "+Es.filter((x)=>x.b7===0).length+
      "／b7=1 ⇒ 预测不到达 "+Es.filter((x)=>x.b7===1).length+"）  实际写手执行="+Ws.length+" 匹配="+hit);
    console.log("         FP(预测到达却没写手)="+FPn+
      "  FN(写手出现但没有对应预测入口)="+orphanW.length+(orphanW.length?" "+JSON.stringify(orphanW.slice(0,4)):""));
    const ivn=d.IV.filter((l)=>l.chan==="entry"&&l.st===tag).length;
    console.log("         分支层：闸门 bmi 落空="+btk0+"  taken="+btk1+"  未归类="+dis2+
      "  ⇒ 分支层与写手层差额="+dis1+
      (ivn?"   本带在 "+tag+" 注入 "+ivn+" 次＝字段层读数被人为改写（注入前的值才是 sn），恒等只在 分支层↔写手层 之间成立"
           :"（三个数必须两两相等：落空==写手==字段层预测）"));
    if(Es.length){ const slots=[...new Set(Es.map((e)=>e.slot))].sort();
      const wslots=[...new Set(Ws.map((w)=>w.slot))].sort();
      console.log("         入口槽="+JSON.stringify(slots)+"  写手槽="+JSON.stringify(wslots)+
        "  入口第 0 层 caller="+JSON.stringify([...new Set(Es.map((e)=>e.c0?e.c0.ph+"@"+(e.c0.own||"?"):"无"))])+
        "  写手第 0 层 caller="+JSON.stringify([...new Set(Ws.map((w)=>w.c0?w.c0.ph+"@"+(w.c0.own||"?"):"无"))])+
        "  一次入口内写手>1 次="+(hit>Es.filter((x)=>x.b7===0).length?"是":"否")); }
    if(Ws.length){ const live=Ws.filter((w)=>(w.vpre&BIT7)&&!(w.v&BIT7)).length;
      console.log("         写手真关闭(pre bit7=1→post 0)="+live+"  空掩码写(pre bit7=0)="+(Ws.length-live)); } }
  const ivE2=d.IV.filter((l)=>l.chan==="entry").length;
  console.log("  汇总：FP="+sumFP+"  FN="+sumFN+"  层间不一致="+sumDis+
    (ivE2?"   本文件含入口注入 "+ivE2+" 次 ⇒ FP/FN 读作**注入签名**（FN≈被人为翻转的注入数），全 0 判据只用于自然带"
          :(d.IV.length?"   本文件含写手值注入 "+d.IV.length+" 次 ⇒ 帧号会与入口/写手分家（跨 VBlank），"
            +"配对已改按执行流序，帧号不参与；全 0 判据在干预带上同样成立"
            :"（三项必须全 0）")));
}
function valueTable(d){
  console.log("\n== [H2] 逐站值判定执行表：语义写入次数 vs 真关掉活位 vs 空掩码写（静态判 can 的站才有资格关窗口）");
  const byIp=new Map();
  for(const w of d.W){ const k=w.ip+" "+w.txt+" ["+(w.own||"未归属")+"]";
    if(!byIp.has(k)) byIp.set(k,{n:0,live:0,noop:0,slots:new Set(),frames:[],off:w.off,
      can:WMAP.has(w.ip)?WMAP.get(w.ip).shape:"-"},{});
    const c=byIp.get(k); c.n++; if((w.vpre&BIT7)&&!(w.v&BIT7)) c.live++; else c.noop++;
    c.slots.add(w.slot); if(c.frames.length<12) c.frames.push(w.f); }
  const rows=[...byIp.entries()].sort((a,b)=>b[1].n-a[1].n);
  let liveTot=0; for(const [,c] of rows) liveTot+=c.live;
  console.log("  带内 $4A 数组写入="+d.W.length+" 次，其中真清掉一个活 bit7="+liveTot+" 次 ⇒ 其余是保持性或置位写");
  console.log("  站（写指令／所属例程）".padEnd(60)+" 语义写  真关闭  空写  槽      本批站表角色");
  for(const [k,c] of rows) console.log("  "+k.padEnd(58)+String(c.n).padStart(5)+String(c.live).padStart(7)+
    String(c.noop).padStart(6)+"  "+[...c.slots].join(",")+"\t"+
    (c.can!=="-"?("★"+c.can):(c.off?"偏移"+c.off:""))+
    (c.live?"  帧="+c.frames.join(","):""));
}
function threeWay(d,bandTag,pubRoute){
  console.log("\n== [H3] 关闭事件三层对拍：A 路由预测（只用 [S]）／B 写手实写（[W] 真关闭）／C 帧末净变化（[F]）");
  const pred=new Map();
  for(const s of d.S) if((s.v4a&BIT7)&&s.b7===0&&MASK_INIT.has(s.l7)){
    const k=s.f+"#"+s.slot; if(!pred.has(k)) pred.set(k,[]); pred.get(k).push(s); }
  const obsB=new Map();
  for(const w of d.W) if((w.vpre&BIT7)&&!(w.v&BIT7)){ const k=w.f+"#"+w.slot;
    if(!obsB.has(k)) obsB.set(k,[]); obsB.get(k).push(w); }
  const obsC=new Map(); let prev=null;
  for(const f of d.F){ if(prev){ for(let i=0;i<NSLOT;i++)
      if((prev.q4a[i]&BIT7)&&!(f.q4a[i]&BIT7)){ const k=f.f+"#"+i; obsC.set(k,(obsC.get(k)||0)+1); } }
    prev=f; }
  const K=(mp)=>new Set([...mp.keys()]);
  const A=K(pred),Bv=K(obsB),C=K(obsC);
  const inAnotB=[...A].filter((k)=>!Bv.has(k)), inBnotA=[...Bv].filter((k)=>!A.has(k));
  const inBnotC=[...Bv].filter((k)=>!C.has(k)), inCnotB=[...C].filter((k)=>!Bv.has(k));
  console.log("  |A 路由预测|="+A.size+"  |B 写手真关闭|="+Bv.size+"  |C 帧末净关闭|="+C.size);
  console.log("  A∖B（预测关掉但没有任何写手真清 bit7）="+inAnotB.length+
    (inAnotB.length?" 样例="+JSON.stringify(inAnotB.slice(0,6)):"   ⇒ 预测不漏报方向的反证"));
  console.log("  B∖A（真关闭但路由预测没给）="+inBnotA.length+
    (inBnotA.length?" 样例="+JSON.stringify(inBnotA.slice(0,6)):""));
  console.log("  B∖C（写手清过 bit7 但帧末看不出净关闭）="+inBnotC.length+
    (inBnotC.length?" ＝同帧内先关后开／先开后关相互抵消，逐条核 ↓":""));
  for(const k of inBnotC.slice(0,10)){ const [f,slot]=k.split("#").map(Number);
    const ws=(obsB.get(k)||[]).map((w)=>w.ip+"("+w.txt+")");
    const sets=d.W.filter((w)=>w.slot===slot&&w.f===f&&(w.vpre&BIT7)===0&&(w.v&BIT7)).map((w)=>w.ip);
    console.log("      f"+f+" s"+slot+"  清除写="+JSON.stringify(ws)+"  同帧同槽置位写="+JSON.stringify(sets)); }
  console.log("  C∖B（帧末净关闭但没有任何写手真清）="+inCnotB.length+
    (inCnotB.length?" 样例="+JSON.stringify(inCnotB.slice(0,6))+"   ⇒ 有写手没进普查":"   ⇒ 帧末通道与写手通道互相封顶"));
  /* B 的站归属拆分：扫描环 init 掩码站 vs 盲写站 */
  const split=new Map();
  for(const [,arr] of obsB) for(const w of arr){ const k=w.ip+" ["+(w.own||"?")+"]";
    split.set(k,(split.get(k)||0)+1); }
  console.log("  B 的站归属="+JSON.stringify([...split.entries()]));
  const byIdx=new Map();
  for(const [k,arr] of pred){ const i=arr[0].l7; byIdx.set(i,(byIdx.get(i)||0)+1); }
  console.log("  A 的路由索引分布="+JSON.stringify([...byIdx.entries()].sort((a,b)=>b[1]-a[1]))+
    "（|MASK_INIT|="+MASK_INIT.size+" 是 ROM 常量，带内被路由到的只是子集）");
  /* [H3b] B\u2216A 必须全部落在盲写站；把 B 限定回 mask 站后 [H4] 的混格必须重新变纯
   * （advL3 的混格全部来自 ph$1930d，不是 mask 站的模型失效）*/
  const maskW=new Set(MASKED.map((s2)=>"ph$"+s2.writer.toString(16)));
  const evBnotA=inBnotA.flatMap((k)=>obsB.get(k)||[]);
  const shape={}; for(const w of evBnotA){ const st=WMAP.get(w.ip);
    const kk=(st?st.shape:"未列站")+" "+w.ip; shape[kk]=(shape[kk]||0)+1; }
  console.log("  [H3b] B\u2216A 的写手归属="+JSON.stringify(shape)+
    "   其中扫描环 init 掩码站="+evBnotA.filter((w)=>maskW.has(w.ip)).length+"（应为 0，若非 0 逐条核）");
  const closedMask=new Set(); for(const [,arr] of obsB) for(const w of arr) if(maskW.has(w.ip)) closedMask.add(w.f+"#"+w.slot);
  const cell2=new Map();
  for(const s2 of d.S){ if(!MASK_INIT.has(s2.l7)) continue;
    const k="b7_43="+s2.b7+" b7_4a="+s2.b7a; const c=cell2.get(k)||{n:0,close:0}; cell2.set(k,c); c.n++;
    if(closedMask.has(s2.f+"#"+s2.slot)) c.close++; }
  let mixed=0; for(const [,c] of cell2) if(c.close>0&&c.close<c.n) mixed++;
  console.log("  [H3b] 把关闭限定为 mask 站后重算格子="+
    JSON.stringify([...cell2.entries()].sort().map(([k,c])=>k+" 路由"+c.n+"/关闭"+c.close))+
    "  混格数="+mixed+(d.IV.length?"   本文件含注入 ⇒ 关闭的**帧归属**可被人为推后，格子纯度只对自然带成立":"（必须 0）"));
  console.log("  [S] 路由数="+d.S.length+(pubRoute?"   已发表路由数(同带)="+pubRoute:""));
}
function cells(d){
  console.log("\n== [H4] 正反格子（路由现场的 (l7∈MASK_INIT, $43 bit7, $4A bit7) 粒度能否区分关/不关）"+
    (d.IV.length?"  ※本文件含注入，本节日后只作对照":""));
  const closed=new Set(); for(const w of d.W) if((w.vpre&BIT7)&&!(w.v&BIT7)) closed.add(w.f+"#"+w.slot);
  const cell=new Map();
  for(const s of d.S){ if(!MASK_INIT.has(s.l7)) continue;
    const k="idx∈MASK b7_43="+s.b7+" b7_4a="+s.b7a;
    if(!cell.has(k)) cell.set(k,{n:0,close:0});
    const c=cell.get(k); c.n++; if(closed.has(s.f+"#"+s.slot)) c.close++; }
  for(const [k,c] of [...cell.entries()].sort())
    console.log("  "+k.padEnd(30)+" 路由="+String(c.n).padStart(5)+"  该帧真关闭="+String(c.close).padStart(5)+
      "  "+(c.close===0?"纯负格":(c.close===c.n?"纯正格":"混格（该粒度不足以判定）")));
  const k1="idx∈MASK b7_43=0 b7_4a=1";
  if(cell.has(k1)) console.log("  关键正格 "+k1+"：路由="+cell.get(k1).n+" 关闭="+cell.get(k1).close+
    "  ⇒ 差额＝路由进来时 $43 bit7 虽为 0，但同一帧内该槽已被别的写手清过／或该站写手在别处执行");
}
function windows(d,p22){
  console.log("\n== [H5] SET→CLR 窗口表（bit7 电平）＋与 P5b22 已发表窗口表对拍");
  const ev=[...d.W].sort((a,b)=>a.s-b.s); const per=Array.from({length:NSLOT},()=>[]);
  for(const w of ev){ if((w.vpre&BIT7)===0&&(w.v&BIT7)) per[w.slot].push({kind:"SET",f:w.f,ip:w.ip,own:w.own,s:w.s});
    else if((w.vpre&BIT7)&&(w.v&BIT7)===0) per[w.slot].push({kind:"CLR",f:w.f,ip:w.ip,own:w.own,s:w.s}); }
  const rows=[];
  for(let i=0;i<NSLOT;i++){ const tl=per[i]; let win=0;
    for(let j=0;j<tl.length;j++){ if(tl[j].kind!=="SET") continue;
      const end=tl.slice(j+1).find((e)=>e.kind==="CLR");
      rows.push({slot:i,setF:tl[j].f,setIp:tl[j].ip,clrF:end?end.f:null,clrIp:end?end.ip:"带末",
        own:end?end.own:null}); win++; }
    if(win) console.log("  slot"+i+" 窗口数="+win+" 事件="+tl.map((e)=>e.kind[0]+e.f).join(",")); }
  const bad=rows.filter((r)=>r.clrIp!=="带末"&&!WMAP.has(r.clrIp));
  console.log("  窗口总数="+rows.length+"  关闭站不在本批清除站表内="+bad.length+
    (bad.length?" 样例="+JSON.stringify(bad.slice(0,4)):"   ⇒ 关闭动作全部落在表列站上"));
  if(p22){ const P=load(p22); const pe=Array.from({length:NSLOT},()=>[]);
    for(const w of P.filter((l)=>l.t==="W").sort((a,b)=>a.s-b.s)){
      if((w.vpre&BIT7)===0&&(w.v&BIT7)) pe[w.slot].push({kind:"SET",f:w.f,ip:w.ip});
      else if((w.vpre&BIT7)&&(w.v&BIT7)===0) pe[w.slot].push({kind:"CLR",f:w.f,ip:w.ip}); }
    const prow=[]; for(let i=0;i<NSLOT;i++){ const tl=pe[i];
      for(let j=0;j<tl.length;j++){ if(tl[j].kind!=="SET") continue;
        const end=tl.slice(j+1).find((e)=>e.kind==="CLR");
        prow.push({slot:i,setF:tl[j].f,setIp:tl[j].ip,clrF:end?end.f:null,clrIp:end?end.ip:"带末"}); } }
    const key=(r)=>r.slot+"|"+r.setIp+"|f"+r.setF+"|"+r.clrIp+"|f"+r.clrF;
    const A=rows.map(key), B=prow.map(key);
    const Aset=new Set(A), Bset=new Set(B);
    const missA=B.filter((k)=>!Aset.has(k)), missB=A.filter((k)=>!Bset.has(k));
    console.log("  与 P5b22（bit4a_life.js 通道）对拍：本批窗口="+A.length+"  P5b22 窗口="+B.length+
      "  本批缺="+missA.length+(missA.length?" "+JSON.stringify(missA.slice(0,5)):"")+
      "  P5b22 缺="+missB.length+(missB.length?" "+JSON.stringify(missB.slice(0,5)):""));
    console.log("  （两者同用 bus.write 通道，这一项验的是站归属与带的可复现性；独立通道见 [H3] 的帧末层）"); }
}
function reopen(d){
  console.log("\n== [H6] 重开侧：窗口关闭之后，谁把 $43,x 换回低 7 位（bit7=0）＝下一次置位的先决条件");
  const clr=[]; for(const w of [...d.W].sort((a,b)=>a.s-b.s)) if((w.vpre&BIT7)&&(w.v&BIT7)===0) clr.push(w);
  const set=[]; for(const w of [...d.W].sort((a,b)=>a.s-b.s)) if((w.vpre&BIT7)===0&&(w.v&BIT7)) set.push(w);
  const rearmSites=new Map(); for(const [ip,cnt] of new Map()) void cnt;
  let noRearm=0, table=[];
  for(const c of clr){ const nx=set.find((s)=>s.slot===c.slot&&s.s>c.s);
    const rw=d.R.filter((r)=>r.slot===c.slot&&r.s>c.s&&(!nx||r.s<nx.s)&&((r.v>>7)&1)===0);
    const sameBefore=d.R.filter((r)=>r.slot===c.slot&&r.s<=c.s&&((r.v>>7)&1)===0&&r.f===c.f);
    const first=rw[0]||null; const list=first?[first]:sameBefore;
    if(!first&&list.length===0) noRearm++;
    for(const x of list){ const k=x.ip+" "+x.txt+" ["+(x.own||"?")+"]";
      rearmSites.set(k,(rearmSites.get(k)||0)+1); }
    table.push({clr:"f"+c.f+" "+c.ip+(WMAP.has(c.ip)?"("+WMAP.get(c.ip).tag+")":""),slot:c.slot,
      rearm:list.map((x)=>"f"+x.f+" "+x.ip+"→$"+x.v.toString(16)).join(","),
      nextSet:nx?("f"+nx.f+" "+nx.ip):"带内无"}); }
  for(const t of table) console.log("  slot"+t.slot+"  关闭 "+t.clr.padEnd(26)+
    "  换发 "+(t.rearm||"（关闭帧内无 $43 低 7 位写入）").padEnd(34)+"  下次置位 "+t.nextSet);
  console.log("  汇总：关闭事件="+clr.length+"  之后到下次置位之间没有低 7 位换发="+noRearm);
  console.log("  换发站分布（值 bit7=0 的 $43,x 写入）="+JSON.stringify([...rearmSites.entries()].sort((a,b)=>b[1]-a[1])));
}
function fields(d){
  console.log("\n== [H7] 路由现场其余字段的区分力（只在 l7∈MASK_INIT ∧ b7_43=0 ∧ b7_4a=1 的正样本里比较关/不关）");
  const closed=new Set(); for(const w of d.W) if((w.vpre&BIT7)&&!(w.v&BIT7)) closed.add(w.f+"#"+w.slot);
  const pos=d.S.filter((s)=>MASK_INIT.has(s.l7)&&s.b7===0&&(s.v4a&BIT7));
  const yes=pos.filter((s)=>closed.has(s.f+"#"+s.slot)), no=pos.filter((s)=>!closed.has(s.f+"#"+s.slot));
  console.log("  正样本="+pos.length+"（关闭="+yes.length+"／未关闭="+no.length+"）"+
    (no.length?"":"   ⇒ 自然带内这一格没有负样本，本节整体退化为「无法区分条件与伴随状态」，只能靠 §L3 干预（同 P5b23 §[G2]）"));
  for(const k of ["v3c","v55","vc7","v6c","vbf","v316","v041e","v369","l7"]){
    const setOf=(a)=>[...new Set(a.map((x)=>x[k]))].sort((x,y)=>x-y);
    const A=setOf(yes),Bn=setOf(no);
    if(!A.length||!Bn.length){ console.log("   "+k.padEnd(7)+" 组样本数为 0（正格内无对照）⇒ 无法比较"); continue; }
    const same=JSON.stringify(A)===JSON.stringify(Bn);
    console.log("   "+k.padEnd(7)+" 关闭组取值="+JSON.stringify(A.slice(0,10))+
      (A.length>10?"…":"")+"  未关闭组取值="+JSON.stringify(Bn.slice(0,10))+(Bn.length>10?"…":"")+
      (same?"   取值集合恒等＝零区分力":"   <<< 有区分力"));
  }
}
function compare(baseF,ivF){
  const A=load(baseF), Bv=load(ivF);
  const ivs=Bv.filter((l)=>l.t==="IV");
  console.log("\n== [L3] 干预对照（剥掉整条 IV 行＋剥掉 s/iv 元数据后按行对齐）");
  console.log("  基线行数="+A.length+"  干预行数="+Bv.length+"  IV 事件：基线="+
    A.filter((l)=>l.t==="IV").length+"  干预="+ivs.length);
  if(!ivs.length){ console.log("  \u26a0 干预文件里 IV 事件=0＝一次没命中＝假阴性，本项结论作废"); return; }
  const sham=ivs.every((v)=>v.chan==="wfilter"?v.from===v.to:v.pre===v.post);
  console.log("  "+(sham?"**假手术**（写入值等于原值）：整带应逐行不变":"**真干预**：按预测该次关闭/不关闭应翻转"));
  /* 量具勘误（本批踩到，与 P5b21 \u00a72／P5b23 \u00a72\u2462 同族、第四次踩）：IV 事件占一行且占一个 seq。
   * 首版不剥 IV 行，只把该行内容判空后仍按同一下标对齐 ⇒ IV 之后整条流错位一行，
   * 假手术被报成 5041 行差异（5041 恰在 IV 之后）。正确口径＝整行剥掉再对齐，seq 另做三项自检。*/
  const bs=A.filter((l)=>l.t!=="IV"), is=Bv.filter((l)=>l.t!=="IV");
  const norm=(l)=>{ if(!l) return "<缺行>"; const o={}; for(const k of Object.keys(l))
    if(k!=="s"&&k!=="iv") o[k]=l[k]; return JSON.stringify(o); };
  const diffKeys=(x,y)=>{ const a=JSON.parse(x),b=JSON.parse(y); const k=new Set([...Object.keys(a),...Object.keys(b)]);
    const o=[]; for(const kk of k) if(JSON.stringify(a[kk])!==JSON.stringify(b[kk]))
      o.push(kk+":"+JSON.stringify(a[kk])+"\u2192"+JSON.stringify(b[kk])); return o.join(" "); };
  let firstDiff=-1, diffs=0;
  for(let i=0;i<Math.max(bs.length,is.length);i++){ const x=norm(bs[i]), y=norm(is[i]);
    if(x!==y){ diffs++; if(firstDiff<0) firstDiff=i;
      if(diffs<=8) console.log("   差异行 i="+i+" t="+(is[i]&&is[i].t)+" f="+(is[i]&&is[i].f)+"  字段差="+diffKeys(x,y)); } }
  const offSet=new Set(); let seqBack=0;
  for(let i=0;i<Math.min(bs.length,is.length);i++){ const dd=is[i].s-bs[i].s; offSet.add(dd); if(dd<0) seqBack++; }
  const offBad=[...offSet].filter((dd)=>dd<0||dd>ivs.length).length;
  const ivMarked=is.filter((l)=>l.iv).length, ivEntry=ivs.filter((l)=>l.chan==="entry").length;
  console.log("  非 IV 行差异="+diffs+"  首个差异行号="+(firstDiff<0?"无差异":firstDiff)+
    "  s 偏移集合="+JSON.stringify([...offSet].sort((x,y)=>x-y).slice(0,6))+
    (offSet.size>6?"\u2026（持续干预下偏移集合本就大，只看越界与逆序）":"")+
    "  越界偏移="+offBad+"  逆序="+seqBack+"  iv 标记行="+ivMarked+
    "（应＝入口通道 IV 数 "+ivEntry+"）"+
    (offBad||seqBack||ivMarked!==ivEntry?"   <<< seq/iv 三项自检不过＝比较口径作废":""));
  if(firstDiff<0){ console.log("  \u21d2 与基线逐行相同＝假手术（零扰动）成立"); return; }
  const fd=(is[firstDiff]&&is[firstDiff].f);
  const perSlot=new Map();
  for(const l of Bv) if(l.t==="F"){ const b=A.filter((z)=>z.t==="F"&&z.f===l.f)[0];
    if(!b) continue; for(let i=0;i<NSLOT;i++){ if(b.q4a[i]!==l.q4a[i]||b.q43[i]!==l.q43[i])
      perSlot.set(i,(perSlot.get(i)||0)+1); } }
  console.log("  首个分叉帧 f="+fd+"  该帧之后帧末快照有差异的槽(槽→累计差异帧数)="+JSON.stringify([...perSlot.entries()]));
  /* 单变量口径只到「首个分叉帧且该帧只有被干预槽」为止，其后计数含合法级联 */
  let fdSlots=[],fdCnt=0;
  { const fRowsIv=Bv.filter((l)=>l.t==="F"), fRowsB=A.filter((l)=>l.t==="F");
    const bmap=new Map(); for(const l of fRowsB) bmap.set(l.f,l);
    for(const l of fRowsIv){ const b=bmap.get(l.f); if(!b) continue; const bad=[];
      for(let i=0;i<NSLOT;i++) if(b.q4a[i]!==l.q4a[i]||b.q43[i]!==l.q43[i]) bad.push(i);
      if(bad.length){ fdCnt++; if(!fdSlots.length){ fdSlots=bad; console.log("  首个帧末分叉帧 f="+l.f+
        "  该帧差异槽="+JSON.stringify(bad)+"  差异值 $4A 基线="+JSON.stringify(bad.map((i)=>b.q4a[i]))+
        "->干预="+JSON.stringify(bad.map((i)=>l.q4a[i]))+"  $43 基线="+JSON.stringify(bad.map((i)=>b.q43[i]))+
        "->干预="+JSON.stringify(bad.map((i)=>l.q43[i]))); } } } }
  console.log("  帧末有差异的帧数="+fdCnt+"（其余为级联，不作单变量结论）");
  const cnt=(L,t,st)=>L.filter((l)=>l.t===t&&(!st||l.st===st)).length;
  const wst=(L)=>{ const mp={}; for(const l of L) if(l.t==="W") mp[l.ip+"/"+l.txt]=(mp[l.ip+"/"+l.txt]||0)+1; return mp; };
  for(const st of MASKED.map((s)=>s.tag)) console.log("   分站计数 "+st+": 基线 E="+cnt(A,"E",st)+" B="+cnt(A,"B",st)+
    "   干预 E="+cnt(Bv,"E",st)+" B="+cnt(Bv,"B",st));
  const wa=wst(A), wb=wst(Bv); const keys=new Set([...Object.keys(wa),...Object.keys(wb)]);
  for(const k of keys) if(wa[k]!==wb[k]) console.log("   写手 "+k+": 基线="+(wa[k]||0)+"  干预="+(wb[k]||0));
  console.log("   [S] 路由：基线="+cnt(A,"S")+" 干预="+cnt(Bv,"S")+
    "   [F] 帧末：基线="+cnt(A,"F")+" 干预="+cnt(Bv,"F"));
  const live=(L)=>L.filter((l)=>l.t==="W"&&(l.vpre&BIT7)&&!(l.v&BIT7)).length;
  console.log("   真关闭事件：基线="+live(A)+"  干预="+live(Bv)+"   真置位事件：基线="+
    A.filter((l)=>l.t==="W"&&(l.vpre&BIT7)===0&&(l.v&BIT7)).length+"  干预="+
    Bv.filter((l)=>l.t==="W"&&(l.vpre&BIT7)===0&&(l.v&BIT7)).length);
  /* [L3b] 入口通道持续干预：每次 IV 都必须翻转一次该 (站,帧,槽) 的决策 */
  const ivsE=ivs.filter((l)=>l.chan==="entry");
  if(ivsE.length){ const q=new Map(); let ok=0,bad=[];
    for(const e of Bv.filter((l)=>l.t==="E")){ const k=e.st+"#"+e.f+"#"+e.slot; q.set(k,(q.get(k)||0)+1); }
    for(const iv of ivsE){ const k=iv.st+"#"+iv.f+"#"+iv.X; if((q.get(k)||0)>0){ ok++; } else bad.push(k); }
    console.log("  [L3b] 入口通道干预 "+ivsE.length+" 次，其中该 (站,帧,槽) 确有入口="+ok+
      "  没到达="+bad.length+(bad.length?" 样例="+JSON.stringify(bad.slice(0,5)):"")); }
}
if(argv.includes("--base")||rows("--base")){
  compare(arg("--base",""),arg("--iv","")); process.exit(0); }
const an=argv[0]; if(!an){ console.log("用法: node tools/bit4a_clear2.js <jsonl> [--p22 p5b22.jsonl] | --base b.jsonl --iv iv.jsonl"); process.exit(1); }
const d=base(an,an);
console.log("  MASK_INIT(静态 ROM 常量)="+JSON.stringify([...MASK_INIT].sort((a,b)=>a-b)));
arrival(d); valueTable(d); threeWay(d,an,arg("--route-pub",null)); cells(d);
windows(d,rows("--p22")); reopen(d); fields(d);
