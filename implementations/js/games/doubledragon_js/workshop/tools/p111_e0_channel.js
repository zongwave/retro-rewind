"use strict";
/* P5b111 通道件：从 p111 流件**独立复算** $E0 写面与 bit4 生命周期（纯取证·零规则落地：
 *   不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()，implementations/rust/** 零改动，
 *   golden／idiom／契约／已发表 tools／evidence 一字未动，sabotage 区零改动零 stage）。
 * 输入只有三样：流件事件字段＋磁带帧＋ROM 现场推导——不消费产流进程的任何内部计数（sum 行只作互校）。
 * 六道闸：
 *   G6 站点全部由 ROM 现推导（环体十二步／锁存双写 stx／合并三拍／消抖五拍／死支环／清块环）⇄流件 meta 全等；
 *   G1 写手归属：每笔 W 的 ip ∈ 名册 5 站，chan 与基址相符，别名站须 X=4 且写入清块常量；
 *   G2 值等式：final 笔逐笔复算 rolPad／oraMerge／debRing($E2 组与 $DC 组)／清块常量；dummy 笔必须 v==pre；
 *   G3 协议影子复放：由 S 电平（bit0 下降沿复位指针）＋当帧磁带位复算每次口 1 读位与指针 k，
 *      再做窗口位算：一窗 8 圈喂位 b0..b7 ⇒ E0==Σ b_k<<(7−k)，故 bit4 必等于 b3（窗内第 4 次读）；
 *   G4 bit4 生命周期：逐站翻转数＋$E0 值域（pre ∪ final 写值），逐笔翻转行入库；
 *   G5 计数封闭：ΣC×8＝ΣR(口1)＝ΣR(口2)＝ΣROL(final)、ΣW(ROL)＝2×final、ΣS＝2×窗数、流件 sum 互校、s 连续、帧单调。
 * 用法: node tools/p111_e0_channel.js --from /tmp/p111w/A.tape_play1.jsonl --tape tape_play1 --out /tmp/p111w/chan.tape_play1.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const FROM=arg("--from",""),TAPE=arg("--tape",""),OUT=arg("--out","");
if(!FROM||!TAPE||!OUT) throw new Error("必须给 --from --tape --out");
const hex5=(n)=>"ph$"+Number(n).toString(16).padStart(5,"0");
const SS=require("./selector_static.js");
const fail=(m)=>{ throw new Error("GATE FAIL["+(m.indexOf("G6")===0?"G6":"G0")+"] "+m); };
const decAt=(ph)=>{ try{const d=SS.dec(ph); return (d&&d.len>0)?d:null;}catch(e){return null;} };
/* ── G6 站点现推导 ─────────────────────────────────────────────────────── */
const LOOP=0x1fdfc;
{ const d=decAt(LOOP); if(!d||d.mn!=="lda"||d.md!=="a"||d.abs!==0x4016) fail("G6 环体入口 "+hex5(LOOP)); }
let a=LOOP+decAt(LOOP).len; let ROL=0;
for(const want of [["lsr"],["rol","z",0x00e0],["lsr"],["rol","z",0x0004],
                   ["lda","a",0x4017],["lsr"],["rol","z",0x00e1],["lsr"],["rol","z",0x0005]]){
  const d=decAt(a); if(!d||d.mn!==want[0]) fail("G6 环体 "+hex5(a)+" 期望 "+want[0]+" 实为 "+(d&&d.text));
  if(want.length>1){ if(d.md!==want[1]) fail("G6 环体 "+hex5(a)+" 寻址");
    const ea=(d.md==="a")?d.abs:d.zp; if(ea!==want[2]) fail("G6 环体 "+hex5(a)+" 操作数"); }
  if(want[0]==="rol"&&want[2]===0x00e0) ROL=a; a+=d.len; }
{ const d=decAt(a); if(!d||d.mn!=="dex") fail("G6 缺 dex"); a+=d.len;
  const b=decAt(a); if(!b||b.mn!=="bne"||b.target!==LOOP) fail("G6 回边不是 bne→"+hex5(LOOP)); }
const STROBE=[];
{ let q=0x1fdf0; while(q<LOOP){ const d=decAt(q); if(!d) fail("G6 锁存段走不动 "+hex5(q));
    if(d.md==="a"&&d.abs===0x4016&&(d.mn==="sta"||d.mn==="stx")) STROBE.push(q); q+=d.len; }
  if(STROBE.length!==2) fail("G6 锁存写指令数="+STROBE.length); }
const SINIT=(()=>{ for(let q=0x1ff90;q<0x1ffb0;q++){ const d=decAt(q);
    if(d&&d.mn==="stx"&&d.md==="a"&&d.abs===0x4016){ const pv=decAt(q-2);
      if(pv&&pv.mn==="stx"&&pv.md==="z"&&pv.zp===0x00e5) return q; } }
  fail("G6 找不到复位期的 $4016 清零站"); })();
const SINITs=hex5(SINIT);
const MERGE=0x1fe16,RING=0x1fd9a,DEAD=0x1fde8,CLEAR=0x1f679;
for(const t of [[0x1fe12,"lda","z",0x0004],[0x1fe14,"ora","z",0x00e0],[MERGE,"sta","z",0x00e0],
                [0x1fd93,"lda","X",0x00e0],[0x1fd96,"eor","X",0x00e2],[0x1fd98,"and","X",0x00e0],[RING,"sta","X",0x00e0],
                [0x1fde1,"lda","X",0x00e0],[0x1fde4,"eor","X",0x00dc],[0x1fde6,"and","X",0x00e0],[DEAD,"sta","X",0x00e0]]){
  const d=decAt(t[0]); if(!d||d.mn!==t[1]||d.md!==t[2]||d.zp!==t[3]) fail("G6 站 "+hex5(t[0])+" 实为 "+(d&&d.text)); }
let CLR_X0=null,CLR_VAL=null;
const CLR_HIT_X=0x00e0-0x00dc;   /* 清块环里正好落进 $E0 的那一圈：X＝$E0−$DC */
{ const h1=decAt(0x1f675),h2=decAt(0x1f677),w=decAt(CLEAR),d1=decAt(0x1f67c),d2=decAt(0x1f67d);
  if(!h1||h1.mn!=="ldx"||h1.md!=="i"||!h2||h2.mn!=="lda"||h2.md!=="i") fail("G6 清块环头");
  if(!w||w.mn!=="sta"||w.md!=="A"||w.abs!==0x00dc) fail("G6 清块环写手");
  if(!d1||d1.mn!=="dex"||!d2||d2.mn!=="bpl"||d2.target!==CLEAR) fail("G6 清块环尾");
  CLR_X0=h1.imm; CLR_VAL=h2.imm; }
const ROLs=hex5(ROL),RINGs=hex5(RING),DEADs=hex5(DEAD),MERGEs=hex5(MERGE),CLEARs=hex5(CLEAR);
const MODEL={}; MODEL[ROLs]="rolPad"; MODEL[MERGEs]="oraMerge"; MODEL[RINGs]="debRing_e2"; MODEL[DEADs]="debRing_dc";
/* ── 读入 ─────────────────────────────────────────────────────────────── */
const rows=fs.readFileSync(FROM,"utf8").trim().split("\n").map((l)=>JSON.parse(l));
const meta=rows[0],sum=rows[rows.length-1],evs=rows.slice(1,-1);
const romMd5=crypto.createHash("md5").update(require("./rom_image.js").readRom([])).digest("hex");
if(meta.t!=="meta"||meta.romMd5!==romMd5) fail("G6 romMd5 不符");
for(const [n,got] of [[ROL,meta.sites.rol],[MERGE,meta.sites.merge],[RING,meta.sites.ring],
                      [DEAD,meta.sites.dead],[LOOP,meta.sites.loop],[CLEAR,meta.clear.alias]])
  if(got!==hex5(n)) fail("G6 站点现推导="+hex5(n)+" 流件记为 "+got);
if(meta.sites.strobe!==STROBE.map(hex5).join("+")) fail("G6 锁存站点 "+meta.sites.strobe);
if(meta.clear.x0!==CLR_X0||meta.clear.val!==CLR_VAL) fail("G6 清块常量");
if(meta.tape!==TAPE) fail("meta.tape="+meta.tape+" 与 --tape "+TAPE+" 不符");
if(sum.t!=="sum") fail("流件缺 sum 行");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const bit=(f,k)=>(((tape[f]|0)>>k)&1);
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const g={G1unknown:0,G1aliasBad:0,G1chanBad:0,G2bad:0,G2dummyBad:0,
G1sUnres:0,G1sUnknown:0,G1sBad:0,G4dirBad:0,
  G3rBad:0,G3r2Bad:0,G3rNoAnchor:0,G3winBad:0,G3bit4Bad:0,G3winShort:0,G5sBad:0,G5frameBad:0};
const cnt={W:0,Wfinal:0,Wdummy:0,pokeW:0,R1:0,R2:0,S:0,sHigh:0,sLow:0,sInit:0,C:0,windows:0,winFull:0,
  rolF:0,mergeF:0,ringF:0,deadF:0,clearF:0,flip4:0};
/* ── 遍 0：协议影子复放——指针 k 由 S 电平复算，逐次核对口 1 读位 ─────────────
 * 机器判据（boards/dd2/memory.js）：$4016 写 bit0 下降沿⇒两端口指针归零；
 * 线保持 1 期间恒读 state[0]；指针过第 8 位后线浮高。 */
{ let held=null,kk=0,curK=null;
  for(const e of evs){
    if(e.t==="S"){ const v=e.v&1; if(held===1&&v===0) kk=0; held=v; continue; }
    if(e.t==="R"&&e.port===1){
      if(held===null){ e.k=null; g.G3rNoAnchor++; }
      else if(held===1){ e.k=null; }
      else { e.k=kk; if(kk<8) kk++; }
      const exp=(held===null)?null:(held===1?bit(e.f,0):((e.k===null||e.k>=8)?1:bit(e.f,e.k)));
      if(exp!==null&&e.bit!==exp) g.G3rBad++;
      continue; }
  } }
/* 遍 0b：把喂位所属的移位指针 k 带给每笔 rol final（只认紧邻其前的那次口 1 读） */
{ let curK=null;
  for(const e of evs){ if(e.t==="R"&&e.port===1){ curK=e.k; continue; }
    if(e.t==="W"&&e.ip===ROLs&&e.phase==="final") e.kFe=curK; } }
/* ── 遍 1：写面归属＋值等式＋翻转＋值域 ─────────────────────────────────── */
const st={},flips=[],dom=new Set(),winRows=[],sSite={};
let expSeq=-1,prevF=-1;
for(const e of evs){
  if(e.s!==++expSeq) g.G5sBad++;
  if(e.f<prevF) g.G5frameBad++; prevF=e.f;
  if(e.t==="S"){ cnt.S++;
    bump(sSite,(e.ip||"(未反解)")+" "+(e.txt||"")+" → bit0="+e.v);
    const known=(e.ip===hex5(STROBE[0])||e.ip===hex5(STROBE[1])||e.ip===SINITs);
    if(!known){ g.G1sUnknown++; continue; }
    if(e.ip===SINITs){ cnt.sInit++; if(e.v!==0) g.G1sBad++; continue; }
    if(e.ip===hex5(STROBE[0])){ cnt.sHigh++; if(e.v!==1) g.G1sBad++; continue; }
    cnt.sLow++; if(e.v!==0) g.G1sBad++; continue; }
  if(e.t==="C"){ cnt.C++; continue; }
  if(e.t==="R"){ if(e.port===1) cnt.R1++; else cnt.R2++; continue; }
  if(e.t!=="W") continue;
  cnt.W++;
  if(e.chan==="poke"){ cnt.pokeW++; continue; }
  const known=(e.ip===CLEARs)||MODEL[e.ip]!==undefined;
  if(!known){ g.G1unknown++; continue; }
  if(MODEL[e.ip]!==undefined&&e.chan!=="own") g.G1chanBad++;
  if(e.ip===CLEARs&&e.chan!=="alias") g.G1chanBad++;
  if(e.phase==="dummy"){ cnt.Wdummy++; if(e.v!==e.pre) g.G2dummyBad++; continue; }
  cnt.Wfinal++; dom.add(e.pre); dom.add(e.v);
  const key=e.ip+" "+e.txt+" ["+e.chan+"]";
  if(!st[key]) st[key]={fin:0,flip4:0,up:0,down:0,chan:e.chan,vals:{}};
  bump(st[key],"fin"); bump(st[key].vals,"0x"+e.v.toString(16).padStart(2,"0"));
  if(e.ip===ROLs) cnt.rolF++; else if(e.ip===MERGEs) cnt.mergeF++;
  else if(e.ip===RINGs) cnt.ringF++; else if(e.ip===DEADs) cnt.deadF++;
  else if(e.ip===CLEARs){ cnt.clearF++; if(e.v!==CLR_VAL||e.x!==CLR_HIT_X) g.G1aliasBad++; }
  const nm=MODEL[e.ip];
  if(nm==="rolPad"&&e.pad!==null){ if(((((e.pre<<1)|e.pad)&0xff))!==e.v) g.G2bad++; }
  else if(nm==="oraMerge"){ if((e.pre|e.s4)!==e.v) g.G2bad++; }
  else if(nm==="debRing_e2"){ if((e.pre&(e.pre^e.srx))!==e.v) g.G2bad++; }
  else if(nm==="debRing_dc"){ if((e.pre&(e.pre^e.sdc))!==e.v) g.G2bad++; }
  else if(e.ip===CLEARs&&e.v!==CLR_VAL) g.G2bad++;
  if(((e.pre^e.v)&0x10)!==0){ cnt.flip4++; bump(st[key],"flip4");
    /* G4 方向律：四站对 bit4 的作用方向互不相同——装载靠移位、消抖只能清、合并只能置、清块只能清 */
    const b4p=(e.pre>>4)&1,b4v=(e.v>>4)&1;
    if(nm==="rolPad"){ if(b4v!==((e.pre>>3)&1)) g.G4dirBad++; }
    else if(nm==="oraMerge"){ if(!(b4p===0&&b4v===1)) g.G4dirBad++; }
    else if(nm==="debRing_e2"||nm==="debRing_dc"){ if(!(b4p===1&&b4v===0)) g.G4dirBad++; }
    else if(e.ip===CLEARs){ if(!(b4p===1&&b4v===0)) g.G4dirBad++; }
    if(b4p===0&&b4v===1) bump(st[key],"up"); else bump(st[key],"down");
    flips.push({t:"flip",f:e.f,ic:e.ic,ip:e.ip,txt:e.txt,chan:e.chan,pre:e.pre,v:e.v,
      model:nm||"clearAlias",x:e.x,pad:e.pad,kFe:e.kFe===undefined?null:e.kFe}); } }
/* ── 遍 2：窗口位算（一窗＝下降沿到下降沿；8 圈喂位 b0..b7）──────────────── */
{ let w=null,held=null;
  const close=()=>{ if(!w){ return; }
    if(w.b.length<8) g.G3winShort++;
    else { cnt.winFull++; let exp=0; for(let i=0;i<8;i++) exp|=((w.b[i]&1)<<(7-i))&0xff;
      if(w.e0!==exp) g.G3winBad++;
      if(((w.e0>>4)&1)!==w.b[3]) g.G3bit4Bad++;
      winRows.push({t:"win",f:w.f,n:w.b.length,pre:w.pre,e0:w.e0,rebuilt:exp,b:w.b.join(""),
        bit4:(w.e0>>4)&1,b3:w.b[3],k4:w.k4,tape3:bit(w.f,3),tapeByte:tape[w.f]|0}); }
    w=null; };
  for(const e of evs){
    if(e.t==="S"){ const v=e.v&1;
      if(held===1&&v===0){ close(); w={f:e.f,b:[],pre:null,e0:null,k4:null}; cnt.windows++; }
      held=v; continue; }
    if(e.t==="W"&&e.ip===ROLs&&e.phase==="final"&&w){
      if(w.pre===null) w.pre=e.pre;
      if(w.b.length<16) w.b.push(e.pad);
      if(e.kFe===3&&w.k4===null) w.k4=e.pad;
      w.e0=e.v; } }
  close(); }
const winLenHist={},kFeHist={},vHist={},tape3At={ok:0,bad:0},tape3End={ok:0,bad:0};
for(const w of winRows){ bump(winLenHist,String(w.n));
  if(w.n>=8){ if(w.bit4===w.b3) tape3At.ok++; else tape3At.bad++;
    if(w.bit4===w.tape3) tape3End.ok++; else tape3End.bad++; } }
for(const e of evs) if(e.t==="W"&&e.ip===ROLs&&e.phase==="final"){ bump(kFeHist,String(e.kFe)); bump(vHist,String((e.v>>4)&1)); }
/* ── G5 计数恒等（含与流件 sum 行互校）───────────────────────────────────── */
let rolEv=0; for(const e of evs) if(e.t==="W"&&e.ip===ROLs) rolEv++;
const idents={C8_minus_R1:cnt.C*8-cnt.R1,R1_minus_R2:cnt.R1-cnt.R2,R1_minus_rolF:cnt.R1-cnt.rolF,
  rolEvents_minus_2xF:rolEv-2*cnt.rolF,S_minus_2win:cnt.S-2*cnt.windows,
  sHigh_minus_win:cnt.sHigh-cnt.windows,sLow_minus_win:cnt.sLow-cnt.windows,
  sHigh_minus_C:cnt.sHigh-cnt.C,sLow_minus_C:cnt.sLow-cnt.C,
  S_minus_parts:cnt.S-(cnt.sHigh+cnt.sLow+cnt.sInit),
  W_minus_parts:cnt.W-(cnt.Wfinal+cnt.Wdummy+cnt.pokeW),
  sumW:sum.W-cnt.W,sumR:sum.R-(cnt.R1+cnt.R2),sumS:sum.S-cnt.S,sumC:sum.C-cnt.C,
  sumUnknown:sum.unknownN-g.G1unknown,mergeF_minus_C:cnt.mergeF-cnt.C,ringF_minus_C:cnt.ringF-cnt.C};
const gh=[["G1",g.G1unknown===0&&g.G1aliasBad===0&&g.G1chanBad===0],
  ["G2",g.G2bad===0&&g.G2dummyBad===0],
  ["G4",g.G4dirBad===0],
  ["G3",g.G3rBad===0&&g.G3winBad===0&&g.G3bit4Bad===0&&g.G3rNoAnchor===0&&g.G3r2Bad===0],
  ["G5",idents.C8_minus_R1===0&&idents.R1_minus_R2===0&&idents.R1_minus_rolF===0
    &&idents.rolEvents_minus_2xF===0&&idents.W_minus_parts===0
    &&idents.sHigh_minus_win===0&&idents.sLow_minus_win===0&&idents.sHigh_minus_C===0
    &&idents.sLow_minus_C===0&&idents.S_minus_parts===0&&g.G1sUnres===0&&g.G1sUnknown===0&&g.G1sBad===0
    &&idents.sumW===0&&idents.sumR===0&&idents.sumS===0&&idents.sumC===0
    &&g.G5sBad===0&&g.G5frameBad===0]];
const badG=gh.filter((x)=>!x[1]).map((x)=>x[0]);
/* ── 落盘（行序固定⇒rowSha 确定）────────────────────────────────────────── */
const outRows=[{t:"meta",schema:"dd2-e0-channel/v1",tape:TAPE,frames:meta.frames,from:FROM.split("/").pop(),
  sites:{rol:ROLs,merge:MERGEs,ring:RINGs,dead:DEADs,loop:hex5(LOOP),strobe:STROBE.map(hex5).join("+"),
    clearAlias:CLEARs,clearX0:CLR_X0,clearVal:CLR_VAL},romMd5}];
for(const w of winRows) outRows.push(w);

for(const f of flips) outRows.push(f);
for(const k of Object.keys(st).sort()) outRows.push({t:"station",key:k,fin:st[k].fin,flip4:st[k].flip4,up:st[k].up,down:st[k].down,chan:st[k].chan,vals:st[k].vals});
const h=crypto.createHash("sha256");
for(const r of outRows) h.update(JSON.stringify(r)+"\n");
const sumRow={t:"sum",gates:gh.map((x)=>x[0]+"="+(x[1]?"PASS":"FAIL")),bad:badG,counters:cnt,g,idents,
  winLenHist,kFeHist,e0bit4Hist:vHist,sSite,tape3AtBit4:tape3At,tape3EndOfWindow:tape3End,
  e0domain:[...dom].sort((x,y)=>x-y).map((v)=>"0x"+v.toString(16).padStart(2,"0"))};
h.update(JSON.stringify(sumRow)+"\n"); sumRow.rowSha=h.digest("hex").slice(0,16);
outRows.push(sumRow);
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,outRows.map((r)=>JSON.stringify(r)).join("\n")+"\n");
console.log((badG.length?badG.map((x)=>"FAIL["+x+"]").join(" "):"PASS")+TAPE+" W="+cnt.W+"(final "+cnt.Wfinal+"/dummy "+cnt.Wdummy+"/poke "+cnt.pokeW+")"
  +" R1="+cnt.R1+" R2="+cnt.R2+" S="+cnt.S+" C="+cnt.C+" 窗="+cnt.windows+"(满8 "+cnt.winFull+")"
  +" flip4="+cnt.flip4+" rowSha="+sumRow.rowSha);
console.log("  恒等 "+JSON.stringify(idents));
console.log("  窗长分布 "+JSON.stringify(winLenHist)+"  喂位 k 直方 "+JSON.stringify(kFeHist));
console.log("  bit4==窗内第4喂位 "+JSON.stringify(tape3At)+"  bit4==当帧磁带位3 "+JSON.stringify(tape3End));
console.log("  $E0 值域 "+sumRow.e0domain.join(","));
console.log("  闸门 "+gh.map((x)=>x[0]+"="+(x[1]?"PASS":"FAIL")).join(" ")+"  g="+JSON.stringify(g));
if(badG.length) process.exit(1);
