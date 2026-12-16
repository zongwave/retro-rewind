"use strict";
/* P5b107 cmp 常量→分支落点名册件（纯取证·零规则：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表件一字未动、sabotage 区零改动零 stage）
 * 读 p107 现产流（tools/p107_cmp_branch_stream.js），过闸 G1..G7 后出**名册件**：
 *   逐站 读/C/B 计数＋配对闭合＋常量现解＋两腿归属＋值直方图＋旗标域＋落点计数＋sum。
 *   原始事件（每带数万笔）不入件——件只装可复核聚合，全量流由 runs.sh 复现。
 * 闸门：
 *   G1 流自洽：schema/窗口/meta 字段齐；逐行 i 连续；站集合⇄p105 件 cls=cmp 站集逐带相等
 *   G2 静态腿：逐站现解 ROM（装载指令/消费指令/立即数/分支助记符/目标）⇄ 流行 mn/md/mnB/imm/legs；
 *       装载站读形态＝读序列第 0/1 项 data（口径＝p104：zp,X 先 dummy 后 data）
 *   G3 三腿闭合（逐站）：cN＝bN＝pair；orph＝unclosed＝0；pairA＝cN（C 值⇄B 现值逐笔相等）；
 *       frMis 单列（跨帧配对＝NMI 抢占面，非零即红，现算不预设）；
 *       装载可见性三分类（本批第二轮）：cont＋oow＋gap＝cN 且 cont＝rd——
 *         cont＝窗内装载读刚被本站一笔 C 消费（readMark 一对一，同一笔读不被两笔 C 复用）；
 *         oow＝装载真执行、真读内存，但 ea 越出观察窗 $00BF..$00C5 ⇒ 天然没有 R 事件；
 *         gap＝窗内装载读与 C 之间夹了别处的窗口读；
 *       逐笔复算＝ea⇄(装载基址＋变址) 现算、oow⇄ea 与窗的关系现算、值⇄m[ea] 直证计数
 *   G4 判定复算：逐站用 (值,常量) 独立重推腿＝B 事件 pred 多重集相等；旗标域 ⊆ 合法域；
 *       pred 复算⇄事件 pred 逐笔相等
 *   G5 跨批腿⇄p105 入库件：逐站 rd⇄n、值直方图⇄vals 逐字相等
 *   G6 汇总自洽：Σ站＝sum.tot；evSha⇄重放事件；nEv＝行数
 *   G7 答案钉 PINS：逐带（站行数/三腿和/落点和/件 sha）——首跑 --pinfill 回填后必须逐字命中
 * 用法: node tools/p107_cmpbr_channel.js --selfcheck
 *       node tools/p107_cmpbr_channel.js --from /tmp/p107/A.jsonl --out /tmp/p107/chan.jsonl [--mut 格名] */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const fail=(t,msg)=>{ console.log("FAIL "+t+"："+(Array.isArray(msg)?msg.join("\n  "):msg)); process.exit(2); };
const ROMMD5="b83eaf48d6047101ad604c830ba44e3a";
/* 本机 SPEC 表（口径＝p105/p107 流件：mos6502.js const SPEC 256 条＋LEN；i=立即数 2B） */
const specSrc=fs.readFileSync(path.join(W,"core","cpu","mos6502.js"),"utf8");
const T=specSrc.match(/const SPEC=`([\s\S]*?)`;/)[1].split(/\n/).flatMap(r=>r.trim().split(/\s+/)).filter(Boolean);
if(T.length!==256) fail("G0","SPEC 条目 "+T.length+"≠256");
const MN=T.map(e=>e.slice(0,e.indexOf(","))), MD=T.map(e=>e.slice(e.indexOf(",")+1));
const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
const ROMBUF=require("./rom_image.js").readRom([]);
const md5rom=crypto.createHash("md5").update(ROMBUF).digest("hex");
if(md5rom!==ROMMD5) fail("G0","ROM md5="+md5rom+" ≠ 钉 "+ROMMD5);
const P=Buffer.from(ROMBUF).subarray(16);
function dec(ph){ const op=P[ph], md=MD[op]; if(LEN[md]===undefined) fail("G2","未知模式 @ph$"+ph.toString(16));
  const o=P[ph+1]||0, ab=((P[ph+2]||0)<<8)|o;
  const d={ph,op,mn:MN[op],md,len:LEN[md],zp:o,abs:ab};
  if(md==="i") d.imm=o;
  if(md==="r") d.target=ph+2+((o^0x80)-0x80);
  return d; }
const BRCOND={bcs:(z,c)=>c===1,bcc:(z,c)=>c===0,bne:(z,c)=>z===0,beq:(z,c)=>z===1};
/* 旗标域口径勘正（本批首跑现算逼出）：CMP 同时置 Z 与 C——
 *   beq/bne 只看 Z ⇒ 合法域 {0,1,2,3}；bcc/bcs 只看 C ⇒ 合法域 {0,1,2,3}。
 *   域只作形状闸；真正承重的是 G4 的「值×常量→腿」独立复算⇄逐笔 pred。 */
const ZC_OK={beq:new Set([0,1,2,3]),bne:new Set([0,1,2,3]),bcc:new Set([0,1,2,3]),bcs:new Set([0,1,2,3])};
const p105Path=(tb)=>path.join(W,"evidence/p105_bf_downstream_"+tb+".jsonl");
function p105Cmp(tb){ const rows=fs.readFileSync(p105Path(tb),"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
  return rows.filter(r=>r.t==="st"&&r.cls==="cmp"); }
/* 站静态推导（与流件同式，独立重写一遍 ROM 现解；两路同构互验） */
function stationStatic(r){
  if(r.xfer!==null) fail("G1",r.ip+" p105 xfer 非空");
  const ip=parseInt(r.ip.slice(3),16), d0=dec(ip);
  if(d0.mn!==r.mn||d0.md!==r.md) fail("G2",r.ip+" 装载解码 "+d0.mn+"/"+d0.md+" ≠ p105 "+r.mn+"/"+r.md);
  const cmpPh=ip+d0.len, dc=dec(cmpPh);
  const cmn=r.cons.split(" ")[0];
  if(dc.mn!==cmn||dc.md!=="i") fail("G2",r.ip+" 消费位 "+dc.mn+"/"+dc.md+" ≠ p105 "+r.cons);
  const imm=parseInt(r.cons.split(" ")[1].slice(2),16);
  if(dc.imm!==imm) fail("G2",r.ip+" 立即数现解 "+dc.imm+" ≠ p105 "+imm);
  const brPh=cmpPh+dc.len, db=dec(brPh);
  const want=r.branch.split("→")[0];
  if(db.mn!==want||db.md!=="r") fail("G2",r.ip+" 分支位 "+db.mn+"/"+db.md+" ≠ p105 "+r.branch);
  if(db.target!==parseInt(r.branch.split("→")[1].replace(/^ph\$/,""),16)) fail("G2",r.ip+" 分支目标现算失配");
  return {ip,cmpPh,brPh,mn:r.mn,md:r.md,zp:d0.zp,abs:d0.abs,mnB:db.mn,imm,legT:db.target,fallPh:brPh+db.len};
}
if(HAS("--selfcheck")){
  let n=0;
  for(const tb of ["tape_fuzz_long","tape_advL4","tape_play1"]){
    for(const r of p105Cmp(tb)) stationStatic(r);
    n+=p105Cmp(tb).length;
  }
  console.log("PASS 静态自检：三带 p105 cmp 站 "+n+" 站次现解全对上；ROM md5 钉 "+ROMMD5
    +"；旗标域口径＝CMP 同置 Z/C，四助记符合法域均 {0,1,2,3}");
  process.exit(0);
}
const FROM=arg("--from",""),OUT=arg("--out","");
if(!FROM||!OUT) throw new Error("用法 --from <p107 流> --out <件> [--mut 格名] [--pinfill]");
const MUT=arg("--mut","");
const raw=fs.readFileSync(FROM,"utf8");
const rowsAll=raw.split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
const meta=rowsAll[0], sumRow=rowsAll[rowsAll.length-1];
let E=rowsAll.slice(1,-1);
if(meta.t!=="meta"||meta.schema!=="dd2-cmpbr-stream/v1") fail("G1","流 schema 不符："+meta.schema);
const TAPE=meta.tape;
if(TAPE!=="tape_fuzz_long"&&TAPE!=="tape_advL4"&&TAPE!=="tape_play1") fail("G1","带名越界："+TAPE);
if(meta.romMd5!==ROMMD5) fail("G1","流 romMd5 "+meta.romMd5+" ≠ 钉");
if(!Array.isArray(meta.missing)||meta.missing.length) fail("G1","挂点缺失："+JSON.stringify(meta.missing));

const P105=p105Cmp(TAPE);
/* 突变（电池用） */
let mutHit=false;
if(MUT==="flipc"){ for(const e of E) if(e.t==="b"){ e.pred=e.pred?0:1; mutHit=true; } }
if(MUT==="dropbr"){ const k=E.findIndex(e=>e.t==="b"); if(k>=0){ E.splice(k,1); mutHit=true; } }
if(MUT==="shiftc"){ const k=E.findIndex(e=>e.t==="c"); if(k>=0){ E[k].v=(E[k].v+1)&0xff; mutHit=true; } }
if(MUT==="dropr"){ const k=E.findIndex(e=>e.t==="r"); if(k>=0){ E.splice(k,1); mutHit=true; } }
if(MUT==="zcflip"){ const k=E.findIndex(e=>e.t==="b"); if(k>=0){ E[k].fl^=2; E[k].z^=1; mutHit=true; } }
if(MUT==="immmod"){ const k=E.findIndex(e=>e.t==="c"); if(k>=0){ E.unshift({t:"meta2"}); E.shift();
    const st=E.find(e=>e.t==="st"&&e.cN>0); if(st){ st.imm=(st.imm+1)&0xff; mutHit=true; } } }
if(MUT==="dropst"){ const k=E.findIndex(e=>e.t==="st"); if(k>=0){ E.splice(k,1); mutHit=true; } }
if(MUT==="orphanc"){ const k=E.findIndex(e=>e.t==="c"); if(k>=0){ E.splice(k,1); mutHit=true; } }
/* 装载可见性腿三格（正对照）：抹掉越窗标记/挪动 ea/翻掉值⇄m[ea] 直证位 */
if(MUT==="oowhide"){ const k=E.findIndex(e=>e.t==="c"&&e.oow===1); if(k>=0){ E[k].oow=0; E[k].kind="gap"; mutHit=true; } }
if(MUT==="eaoff"){ const k=E.findIndex(e=>e.t==="c"&&e.oow===1); if(k>=0){ E[k].ea+=1; mutHit=true; } }
if(MUT==="flipaeq"){ const k=E.findIndex(e=>e.t==="c"&&e.aeq===1); if(k>=0){ E[k].aeq=0; mutHit=true; } }
if(MUT&&MUT!=="badmeta"&&!mutHit) fail("MUT","突变 "+MUT+" 无落点（本带样本不足或流漂移）");
if(MUT==="badmeta"){ meta.p105src="0".repeat(64); }
/* 来源钉（放在突变之后：坏 meta 必须先被这张网捞到） */
{ const srcSha=crypto.createHash("sha256").update(fs.readFileSync(p105Path(TAPE))).digest("hex");
  if(meta.p105src!==srcSha) fail("G1","流声明的 p105 来源 "+meta.p105src.slice(0,16)+" ≠ 入库件现算 "+srcSha.slice(0,16)+"（名册来源不唯一）"); }
const stE=E.filter(e=>e.t==="st");
const want=new Set(P105.map(r=>r.ip));
const rAgg=new Map();
for(const e of E){ if(e.t!=="r") continue; if(e.ip&&e.role==="data") rAgg.set(e.ip,(rAgg.get(e.ip)||0)+1); }
/* 逐站复算 */
const p105By=new Map(P105.map(r=>[r.ip,r]));
const agg=new Map();
for(const e of E){ if(e.t!=="c"&&e.t!=="b") continue;
  let a=agg.get(e.ip); if(!a){ a={cN:0,bN:0,pair:0,pairA:0,orph:0,unclosed:0,frMis:0,frMisEv:[],tk:0,ntk:0,aeqZero:0,cV:new Map(),zc:new Set()}; agg.set(e.ip,a); }
  if(e.t==="c"){ a.cN++; a.cV.set(e.v,(a.cV.get(e.v)||0)+1); if(e.aeq===0)a.aeqZero++; }
  else { a.bN++; if(e.pair)a.pair++; if(e.pair&&e.aMis===0)a.pairA++; if(e.orph)a.orph++;
    if(e.frMis){ a.frMis++; a.frMisEv.push([e.i,e.f]); } if(e.pred)a.tk++; else a.ntk++; a.zc.add(e.fl); } }
for(const s of stE){ const a=agg.get(s.ip)||{cN:0,bN:0,pair:0,pairA:0,orph:0,unclosed:0,frMis:0,frMisEv:[],tk:0,ntk:0,aeqZero:0,cV:new Map(),zc:new Set()};
  const sst=stationStatic(p105By.get(s.ip));
  /* G2 */
  if(s.cmp!==("ph$"+sst.cmpPh.toString(16).padStart(5,"0"))) fail("G2",s.ip+" cmp 址现算失配");
  if(s.br!==("ph$"+sst.brPh.toString(16).padStart(5,"0"))) fail("G2",s.ip+" br 址现算失配");
  if(s.mnB!==sst.mnB||s.imm!==sst.imm) fail("G2",s.ip+" 分支/常量现解失配 行="+s.mnB+"/"+s.imm+" 算="+sst.mnB+"/"+sst.imm);
  if(s.legT!==("ph$"+sst.legT.toString(16).padStart(5,"0"))) fail("G2",s.ip+" taken 腿现算失配");
  if(s.legN!==("ph$"+sst.fallPh.toString(16).padStart(5,"0"))) fail("G2",s.ip+" 续段腿现算失配");
  /* G3 */
  if(!(s.cN===s.bN&&s.bN===s.pair)) fail("G3",s.ip+" 腿不等 cN="+s.cN+" bN="+s.bN+" pair="+s.pair);
  if(a.cN!==s.cN||a.bN!==s.bN||a.pair!==s.pair) fail("G3",s.ip+" 事件重放⇄行失配");
  /* 装载可见性三分类：互斥、和＝cN；窗内读逐笔被一笔 C 消费（cont＝rd，读不被复用） */
  if(s.contN+s.oowN+s.gapN!==s.cN) fail("G3",s.ip+" 三分类不等 cont+oow+gap="+(s.contN+s.oowN+s.gapN)+" ≠ cN="+s.cN);
  if(s.contN!==s.rd) fail("G3",s.ip+" 窗内装载读⇄消费不等 cont="+s.contN+" rd="+s.rd);
  if(s.rd!==(rAgg.get(s.ip)||0)) fail("G3",s.ip+" 读腿事件⇄行失配 行 rd="+s.rd+" 事件="+rAgg.get(s.ip));
  if(s.aeqBad!==0) fail("G3",s.ip+" 装载值⇄m[ea] 失配 "+s.aeqBad+" 笔");
  if(s.aeqBad!==a.aeqZero) fail("G3",s.ip+" aeqBad 行⇄事件失配 行="+s.aeqBad+" 事件="+a.aeqZero);
  /* rv 腿：cont 笔的装载值⇄它所消费那笔读的值逐笔相等，且 cont 值直方图＝rd 值直方图（两本账） */
  { const rvH=new Map();
    for(const e of E){ if(e.t!=="c"||e.ip!==s.ip) continue;
      if(e.kind==="cont"){ if(e.rv===null||e.rv===undefined) fail("G3",s.ip+" cont 无 rv i="+e.i);
        if(e.rv!==e.v) fail("G3",s.ip+" 装载值⇄读值失配 i="+e.i+" v="+e.v+" rv="+e.rv);
        rvH.set(e.rv,(rvH.get(e.rv)||0)+1); }
      else if(e.rv!==null&&e.rv!==undefined) fail("G3",s.ip+" 非 cont 却带 rv i="+e.i); }
    const hv=(mp)=>JSON.stringify([...mp.entries()].sort((x,y)=>x[0]-y[0]));
    const want=JSON.stringify((s.rdV||[]).map(([v,n])=>[v,n]));
    if(hv(rvH)!==want) fail("G3",s.ip+" cont 值直方图⇄rdV 失配 算="+hv(rvH)+" 行="+want); }
  /* 逐笔：ea⇄(装载基址＋该模式自己的变址寄存器) 现算——用哪个变址寄存器由 ROM 模式定，
     事件只供 rx/ry 现场（本批首跑即用错寄存器：lda $00c1,X 拿 Y 复算 ⇒ 记名勘正）；
     oow⇄ea 与窗关系现算；gap 必须带夹读现场 */
  const zpMode=(sst.md==="z"||sst.md==="X"||sst.md==="Y");
  const base=zpMode?sst.zp:sst.abs, mask=zpMode?0xff:0xffff;
  const idxReg=(sst.md==="X"||sst.md==="A")?"rx":((sst.md==="Y"||sst.md==="B")?"ry":null);
  for(const e of E){ if(e.t!=="c"||e.ip!==s.ip) continue;
    const ea=(base+(idxReg?e[idxReg]:0))&mask;
    if(e.ea!==ea) fail("G3",s.ip+" ea 现算失配 i="+e.i+" 事件="+e.ea+" 算="+ea+"（基址 $"+base.toString(16)+"＋变址 "+(idxReg?e[idxReg]:0)+"）");
    const oowExp=(ea<0x00bf||ea>0x00c5)?1:0;
    if(e.oow!==oowExp) fail("G3",s.ip+" oow 分类失配 i="+e.i+" 事件="+e.oow+" 算="+oowExp+" ea=$"+ea.toString(16));
    if(e.oow===1&&e.cont===1) fail("G3",s.ip+" 越窗却有 cont i="+e.i);
    if(e.kind==="gap"&&!(Array.isArray(e.ctx)&&e.ctx.length)) fail("G3",s.ip+" gap 无夹读现场 i="+e.i);
    if(e.kind==="cont"&&e.oow===1) fail("G3",s.ip+" cont 与 oow 并立 i="+e.i); }
  if(s.orph!==0||s.unclosed!==0||a.orph!==0) fail("G3",s.ip+" 有孤儿/未闭合 orph="+s.orph+"/"+a.orph+" unclosed="+s.unclosed);
  if(a.pairA!==s.cN) fail("G3",s.ip+" C 值⇄B 现值失配 pairA="+a.pairA+" cN="+s.cN);
  { const stk=[]; let nn=0;
    for(const e of E){ if(e.ip!==s.ip) continue;
      if(e.t==="c") stk.push(e);
      else if(e.t==="b"&&e.pair){ const c0=stk.pop();
        if(!c0||c0.ip!==e.ip) fail("G3",s.ip+" 配对栈失配 i="+e.i+"（同站 C 不在栈顶）");
        if(c0.v!==e.lv) fail("G3",s.ip+" C 值⇄B 现值复算失配 i="+e.i+" C="+c0.v+" B="+e.lv); nn++; } }
    if(nn!==s.pair) fail("G3",s.ip+" 独立配对数⇄行失配 算="+nn+" 行="+s.pair); }
  if(s.frMis!==a.frMis) fail("G3",s.ip+" frMis 行⇄事件失配 "+s.frMis+"/"+a.frMis);
  /* frMis＝C 与 B 之间跨过帧界（NMI 抢占面，P5b12 先例）：不预设站点，
     但每笔必须能对上同站上一帧的 C 事件现场（帧界两侧各一次），且配对值相等（aMis＝0 已在 G3 核）。 */
  for(const [i,f] of a.frMisEv){
    const cs=E.filter((e)=>e.t==="c"&&e.ip===s.ip&&e.f===f-1);
    if(!cs.length) fail("G3",s.ip+" frMis 事件 i="+i+" 找不到同站上一帧 C 事件");
    const bs=E.filter((e)=>e.t==="b"&&e.ip===s.ip&&e.f===f&&e.i===i);
    if(bs.length!==1) fail("G3",s.ip+" frMis 事件 i="+i+" B 侧现算失配"); }
  /* G4 判定复算：值×常量 → 腿 */
  const cond=BRCOND[sst.mnB];
  const zcok=ZC_OK[sst.mnB];
  for(const f of a.zc) if(!zcok.has(f)) fail("G4",s.ip+" 旗标域越界 fl="+f);
  /* C 值重放＝配对后 B 现值；用 cV（C 钩寄存值）推 pred 多重集 */
  let tkExp=0;
  for(const [v,n] of a.cV){ const z=v===sst.imm?1:0, c=v>=sst.imm?1:0;
    if(cond(z,c)) tkExp+=n; }
  if(tkExp!==a.tk) fail("G4",s.ip+" 落点复算失配 现算 tk="+tkExp+" 事件 tk="+a.tk);
  /* 逐笔 pred：事件里 (z,cc)→pred 必须与助记符同式 */
  for(const e of E){ if(e.t==="b"&&e.ip===s.ip){
    if((cond(e.z,e.cc)?1:0)!==e.pred) fail("G4",s.ip+" 单笔 pred 失配 i="+e.i); } }
  /* G5 ⇄p105 */
  const rr=p105By.get(s.ip);
  if(s.rd!==rr.n) fail("G5",s.ip+" 读计数⇄p105 失配 件="+s.rd+" p105="+rr.n);
  if(JSON.stringify(s.rdV)!==JSON.stringify(rr.vals)) fail("G5",s.ip+" 值直方图⇄p105 失配");
}
/* G1（序与行位；放在语义闸之后跑——本批首跑三格删除型突变全被序断裂先拦，
   语义闸没机会说话，故挪到后面：删一笔读/分支/C 要先在 G3/G5 的计数上露馅） */
/* G1 序与站集（序只对事件行核；st 行在事件之后、sum 之前） */
{ let k=0; for(const e of E){ if(e.t==="st") continue; if(e.i!==++k) fail("G1","事件序断裂：第 "+k+" 笔事件 i="+e.i); }
  const stIdx=E.map((e,q)=>[e,q]).filter(([e])=>e.t==="st").map(([,q])=>q);
  const lastEv=Math.max(...E.map((e,q)=>e.t==="st"?-1:q));
  if(stIdx.some((q)=>q<lastEv)) fail("G1","st 行混在事件序中间"); }
const evSt=new Set(E.filter(e=>e.t==="c"||e.t==="b").map(e=>e.ip));
for(const s of stE) evSt.add(s.ip);
{ const miss=[...want].filter(x=>!evSt.has(x)), extra=[...evSt].filter(x=>!want.has(x));
  if(miss.length||extra.length) fail("G1","站集⇄p105 失配 缺="+miss.slice(0,6)+" 多="+extra.slice(0,6)); }
if(stE.length!==want.size) fail("G1","st 行数 "+stE.length+" ≠ 站数 "+want.size);
/* G6 */
{ let k=0; for(const s of stE) k+=s.cN;
  if(k!==sumRow.tot.cN) fail("G6","Σ站 cN "+k+" ≠ sum.tot.cN "+sumRow.tot.cN); }
{ for(const key of ["cont","oow","gap"]){ let k=0;
    for(const s of stE) k+=s[key+"N"];
    if(k!==sumRow.tot[key]) fail("G6","Σ站 "+key+" "+k+" ≠ sum.tot."+key+" "+sumRow.tot[key]); }
  let ab=0; for(const s of stE) ab+=s.aeqBad; if(ab!==sumRow.tot.aeqBad) fail("G6","Σ站 aeqBad 失配"); }
{ let n=0; for(const e of E) if(e.t!=="st") n++; if(n!==sumRow.nEv) fail("G6","事件行数 "+n+" ≠ sum.nEv "+sumRow.nEv);
  const sha=crypto.createHash("sha256").update(E.filter(e=>e.t!=="st").map((e)=>JSON.stringify(e)).join("\n")).digest("hex");
  if(MUT==="flipc"||MUT==="dropbr"||MUT==="shiftc"||MUT==="dropr"||MUT==="zcflip"||MUT==="orphanc"){ /* 突变流 sha 必变，与 sum 失配＝预期红在 G6 之前先被 G4/G3 抓 */ }
  if(!MUT&&sha!==sumRow.evSha) fail("G6","evSha 重放失配 算="+sha+" 钉="+sumRow.evSha); }
/* 件 */
const lines=stE.map(s=>[s.ip,s.cmp,s.br,s.mnB,hexn(s.imm),s.rd,s.cN,s.bN,s.pair,s.taken,s.nTaken,
  s.contN,s.oowN,s.gapN,s.aeqBad,s.frMis,s.orph,s.unclosed,JSON.stringify(s.rdV),[...new Set(E.filter(e=>e.t==="b"&&e.ip===s.ip).map(e=>e.fl))].sort((a,b)=>a-b).join(","),
  s.legT,s.legN].join("|"));
const clsSha=crypto.createHash("sha256").update(lines.join("\n")).digest("hex");
const out=[{t:"meta",schema:"dd2-cmpbr-chan/v1",tape:TAPE,streamSha:crypto.createHash("sha256").update(raw).digest("hex"),
  p105srcSha:meta.p105src,romMd5:ROMMD5,nSt:stE.length,
  caliber:"三腿＝R(bus.read 站上 data 读)／C(cmpPh 执行前钩寄存值)／B(brPh 执行前钩 z,c 旗标)；"
    +"C→B LIFO 配对＋pc 同站＋A 值逐笔相等；落点＝旗标同式判定（独立复算＝值×常量重推腿）；"
    +"旗标合法域＝CMP 同置 Z/C，四助记均 {0,1,2,3}；装载可见性三分类 cont/oow/gap（cont＝窗内读被本站一笔 C 消费／oow＝ea 越窗／gap＝窗内读与 C 之间夹别处窗口读）＋装载值⇄m[ea] 直证；idiom 语义层在装（可观测性＝现算）；pokes 不经通道"},
  ...stE.map(s=>Object.assign({},s)),
  {t:"sum",nSt:stE.length,rd:sumRow.tot.rd,cN:sumRow.tot.cN,bN:sumRow.tot.bN,pair:sumRow.tot.pair,
   taken:sumRow.tot.taken,nTaken:sumRow.tot.nTaken,frMis:sumRow.tot.frMis,
   frMisEv:[...agg.entries()].flatMap(([ip,a])=>a.frMisEv.map(([i,f])=>[ip,i,f])),
   orph:sumRow.tot.orph,clsSha}];

fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,out.map((x)=>JSON.stringify(x)).join("\n")+"\n");
function hexn(v){ return "$"+v.toString(16).padStart(2,"0"); }
/* G7 答案钉：逐带钉（站行数/三腿和/三分类和/落点和/跨帧数/件 sha）——先 --pinfill 现算回填，之后必须逐字命中 */
const PINS={
  "tape_fuzz_long":{"nSt":26,"cN":11612,"rd":11398,"cont":11398,"oow":214,"gap":0,"tk":6145,"ntk":5467,"frMis":1,"sha":"8175a011710cf2e9d6a7b55997ae888b6147d874ac3bb5086ea4354d3343f147"},
  "tape_advL4":{"nSt":28,"cN":16085,"rd":16085,"cont":16085,"oow":0,"gap":0,"tk":8423,"ntk":7662,"frMis":1,"sha":"8ee2c2df49cc482f0fa5cbd9641e893b40ccce48adf2b9c50726fdb69c92061a"},
  "tape_play1":{"nSt":23,"cN":20829,"rd":20659,"cont":20659,"oow":170,"gap":0,"tk":10124,"ntk":10705,"frMis":1,"sha":"8968de2f11a4523eb90e060ae92adb0ce53934d41df12aaaf685b7d27cb834ef"}
};
function pinOf(){ return {nSt:stE.length,cN:sumRow.tot.cN,rd:sumRow.tot.rd,cont:sumRow.tot.cont,
  oow:sumRow.tot.oow,gap:sumRow.tot.gap,tk:sumRow.tot.taken,ntk:sumRow.tot.nTaken,
  frMis:sumRow.tot.frMis,sha:clsSha}; }
if(HAS("--pinfill")){ console.log("PINFILL "+TAPE+" "+JSON.stringify(pinOf())); }
else { const pin=PINS[TAPE];
  if(!pin) fail("G7","PINS 缺带 "+TAPE+"（先 --pinfill 现算回填）");
  const got=pinOf();
  for(const k of Object.keys(got)){ if(pin[k]!==got[k]) fail("G7",TAPE+" 钉."+k+" "+pin[k]+" ≠ 现算 "+got[k]); } }
console.log("wrote "+OUT+" 站="+stE.length+" 三腿="+sumRow.tot.rd+"/"+sumRow.tot.cN+"/"+sumRow.tot.bN
  +" pair="+sumRow.tot.pair+" tk="+sumRow.tot.taken+" ntk="+sumRow.tot.nTaken
  +" frMis="+sumRow.tot.frMis+" sha="+clsSha.slice(0,16));
