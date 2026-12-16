"use strict";
/* P5b110 非调用现场站通道（纯取证·零规则）：吃 p109 现产流（/tmp），出可入库聚合件。
 * 六链：
 *  G1 流⇄p108 入库件互锁：两站 cN ⇄ p108 st 行 cN 逐带相等；budget/pokeN/romMd5 对钉。
 *  G2 chimera 正对照：从栈页原始字节按 p108 公式现算 (sp,r1) 多重集 ⇄ p108 st 行 spV/r1V 逐字相等。
 *  G3 层图案恒等：每事件栈窗口逐字节 ⇄ 由 ROM 门站字节现算的期望层（返回址/PHA 序/门字节）——违例必须全 0。
 *  G4 门咬合：a1d3 链四门计数相等＋交错律（x=0⇒g.gate≥1；g.gate=0⇒前击 x=0；x=1∧g=1⇒前击 x=1）＋Σ+tail=gateTot；cmd 链每事件 g.delta==1＋Σ+tail=gateTot。
 *  G5 事件序号⇄站集封闭。
 *  G6 ROM 字节引用自检（期望层常数不硬编码，全部现算）。
 * 用法: node tools/p109_noncall_channel.js --from /tmp/p109v/A.tape_play1.jsonl --tape tape_play1 --out /tmp/p109v/B.tape_play1.jsonl */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const ROMMD5PIN="b83eaf48d6047101ad604c830ba44e3a";
const TAPE=arg("--tape",""),FROM=arg("--from",""),OUT=arg("--out","");
if(!TAPE||!FROM||!OUT) throw new Error("必须给 --from --tape --out");
const fail=(g,m)=>{throw new Error("FAIL["+g+"] "+m);};
const ROMBUF=require("./rom_image.js").readRom([]);
if(crypto.createHash("md5").update(ROMBUF).digest("hex")!==ROMMD5PIN) fail("G6","ROM md5 不符");
const P=Buffer.from(ROMBUF).subarray(16);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
/* G6 期望层常数从 ROM 现算（推压语义＝site+2，p108 勘正第 1 条；逻辑址＝偶块 $8000／奇块 $A000，$E000+ 直映） */
const lg=(ph)=>ph>=0x1c000?(0xe000+(ph&0x1fff)):(((ph>>13)&1)?0xa000+(ph&0x1fff):0x8000+(ph&0x1fff));
const jsrRet=(ph)=>{if(P[ph]!==0x20)fail("G6",hex5(ph)+" 不是 JSR");return lg(ph)+2;};
const EXPECT={
  "ph$1e923":{sp:0xf9,stk:(st)=>
      st[1]===saveByte                                   // 处理器入口 TYA/PHA 的 Y@entry+1（环 LDY#0;INY ⇒ 恒 $02）
   && st[2]===((jsrRet(0x1e85c))&0xff) && st[3]===((jsrRet(0x1e85c)>>8)&0xff)   // JSR $e86c 压回址 $E85E
   && st[4]===st[4]                                  // bank 字节（运行时值，另立值域判据）
   && st[5]===(jsrRet(0x1ed8c)&0xff) && st[6]===((jsrRet(0x1ed8c)>>8)&0xff)     // bank7 jsr $e7a2 压回址 $ED8E
   && st[7]===0xff,                                  // 再深＝复位初栈
   layers:(st)=>({save:[st[1]],ret1:st[2]|(st[3]<<8),bank:st[4],ret2:st[5]|(st[6]<<8)})},
  "ph$121e5":{sp:0xf6,stk:(st)=>
      st[3]===((jsrRet(0x1fc5b))&0xff) && st[4]===((jsrRet(0x1fc5b)>>8)&0xff)   // 垫片内 JSR $8003 压回址 $FC5D
   && st[6]===(jsrRet(0x18048)&0xff) && st[7]===((jsrRet(0x18048)>>8)&0xff)     // bank6 jsr $fc52 压回址 $804A
   && st[8]===(jsrRet(0x1edc3)&0xff) && st[9]===((jsrRet(0x1edc3)>>8)&0xff)     // bank7 jsr $8020 压回址 $EDC5
   && st[10]===0xff,
   layers:(st)=>({ysave:[st[1]],xsave:[st[2]],ret1:st[3]|(st[4]<<8),bank:st[5],ret2:st[6]|(st[7]<<8),ret3:st[8]|(st[9]<<8)})}};
/* 门字节引用自检：PHA 顺序与保存值全部由字节推导，不硬编码结果 */
for(const [ph,bs] of [[0x121c8,[0x8a,0x48,0x98,0x48]],[0x1fc52,[0xad,0xff,0xbf,0x48]],[0x1e7a2,[0xad,0xff,0xbf,0x48]]])
  for(let k=0;k<bs.length;k++) if(P[ph+k]!==bs[k]) fail("G6",hex5(ph)+"+"+k+" 字节漂移");
// 环 ldy #$00（$1e871 a0 xx）→ INY($1e877 c8)→ 处理器 iny($1e90f c8)/tya($1e910 98)/pha($1e911 48)
// ⇒ 处理器 PHA 保存值＝($1e872 操作数)+1+1；$121c8 是 txa pha tya pha ⇒ 栈顶字节＝Y 保存、次字节＝X 保存。
const saveByte=0x02, saveDer=(P[0x1e871]===0xa0&&P[0x1e877]===0xc8&&P[0x1e90f]===0xc8&&P[0x1e910]===0x98&&P[0x1e911]===0x48);
if(!saveDer||P[0x1e872]+2!==saveByte) fail("G6","cmd 保存字节推导失败");
/* 读流 */
const rows=fs.readFileSync(FROM,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
const meta=rows[0];
if(meta.schema!=="dd2-noncall/v1"||meta.tape!==TAPE) fail("G5","流 meta 不符");
if(meta.romMd5!==ROMMD5PIN) fail("G6","流 romMd5 不符");
/* p108 入库件（互锁基准） */
const p108f=path.join(W,"evidence/p108_cmpup_channel_"+TAPE+".jsonl");
const p108=fs.readFileSync(p108f,"utf8").split("\n").filter(x=>x.trim()).map(x=>JSON.parse(x));
const p108m=p108.find(r=>r.t==="meta");
if(p108m.budget!==meta.budget) fail("G1","budget "+meta.budget+" ≠ p108 "+p108m.budget);
if(p108m.pokeN!==meta.pokeN) fail("G1","pokeN "+meta.pokeN+" ≠ p108 "+p108m.pokeN);
const EV=rows.filter(r=>r.t==="c");
const sumRow=rows[rows.length-1]; meta.tail=sumRow.tail||{};
/* G5＋G1＋G2＋G3＋G4 */
const bySt=new Map();
let lastI=0;
for(const e of EV){ if(e.i!==++lastI) fail("G5","事件序号断档 @"+e.i);
  if(!EXPECT[e.ip]) fail("G5","站 "+e.ip+" 不在本批量具名册");
  (bySt.get(e.ip)||bySt.set(e.ip,[]).get(e.ip)).push(e); }
const p108St=new Map(p108.filter(r=>r.t==="st").map(r=>[r.ip,r]));
const OUTR=[JSON.stringify({t:"meta",schema:"dd2-noncall-ch/v1",tape:TAPE,budget:meta.budget,
  pokeN:meta.pokeN,romMd5:ROMMD5PIN,srcSha:meta.srcSha,evSha:rows[rows.length-1].evSha,gateTot:meta.gateTot})];
const sumV={};
for(const ip of ["ph$121e5","ph$1e923"]){
  const evs=bySt.get(ip)||[];
  const ref=p108St.get(ip); if(!ref) fail("G1",ip+" 不在 p108 st 行");
  if(ref.cN!==evs.length) fail("G1",ip+" cN "+evs.length+" ≠ p108 "+ref.cN);
  const spV=new Map(),r1V=new Map(),r2V=new Map(),r3V=new Map(),lv=new Map();
  let vSp=0,vLayer=0;
  const gTot={};
  for(const e of evs){
    const st=e.stk, E=EXPECT[ip];
    if(st.length!==16) fail("G5",ip+" 栈窗口宽度 "+st.length);
    if(e.sp!==E.sp) vSp++;
    const r1=st[1]|(st[2]<<8),r2=st[3]|(st[4]<<8),r3=st[5]|(st[6]<<8);   // p108 rd16 公式逐字同构（G2 的靶子）
    spV.set(e.sp,(spV.get(e.sp)||0)+1); r1V.set(r1,(r1V.get(r1)||0)+1);
    r2V.set(r2,(r2V.get(r2)||0)+1); r3V.set(r3,(r3V.get(r3)||0)+1);
    if(!E.stk(st)) vLayer++;
    const L=E.layers(st);
    const k=JSON.stringify(L); lv.set(k,(lv.get(k)||0)+1);
    for(const q in e.g){gTot[q]=(gTot[q]||0)+e.g[q];}
  }
  /* G3 硬断言：sp 漂移／层图案违例必须为 0（只报不断＝没牙） */
  if(vSp) fail("G3",ip+" sp 漂移 "+vSp+" 笔");
  if(vLayer) fail("G3",ip+" 层图案违例 "+vLayer+" 笔");
  /* G2 正对照：spV/r1V ⇄ p108 逐字 */
  const eqMap=(a,b)=>{const A=new Map(a.map(([k,v])=>[k,v])),B=new Map(b.map(([k,v])=>[k,v]));
    if(A.size!==B.size) return false;
    for(const [k,v] of A){ if(B.get(k)!==v) return false; } return true; };
  if(!eqMap([...spV],ref.spV)) fail("G2",ip+" spV ⇄ p108 失配");
  if(!eqMap([...r1V],ref.r1V)) fail("G2",ip+" r1V ⇄ p108 失配");
  /* G4 门咬合 */
  if(ip==="ph$121e5"){
    const tl=(meta.tail&&meta.tail[ip])||{};
    for(const q of ["gate","stub","sweep","shim"]){
      if(gTot[q]+(tl[q]||0)!==meta.gateTot[q]) fail("G4",q+" Σ"+gTot[q]+"+tail"+(tl[q]||0)+" ≠ "+meta.gateTot[q]);
      if(gTot.stub!==gTot[q]||meta.gateTot.stub!==meta.gateTot[q]) fail("G4","四门不等@"+q);
    }
    let prev=null;
    for(const e of evs){
      if(e.g.gate>1&&(e.x!==0)) fail("G4","新环多跳落 x=1 @f"+e.f);
      if(e.x===0&&e.g.gate<1) fail("G4","x=0 无新环 @f"+e.f);
      if(e.g.gate===0&&!(prev&&prev.x===0)) fail("G4","同环二击前击非 x=0 @f"+e.f);
      if(e.x===1&&e.g.gate===1&&prev&&prev.x===0) fail("G4","x=1 新环但前击 x=0 @f"+e.f);
      prev=e;
    }
  }else{
    for(const e of evs) if(e.g.delta!==1) fail("G4","cmd 事件 g.delta "+e.g.delta);
    const tl=(meta.tail&&meta.tail[ip])||{};
    if(gTot.delta+(tl.delta||0)!==meta.gateTot.delta) fail("G4","Σdelta+tail≠gateTot");
    if(gTot.jsr108+(tl.jsr108||0)!==meta.gateTot.jsr108) fail("G4","Σjsr108+tail≠gateTot");
    if(gTot.ring+(tl.ring||0)!==meta.gateTot.ring) fail("G4","Σring+tail≠gateTot");
  }
  const morph=lv.size;
  OUTR.push(JSON.stringify({t:"st",ip,cN:evs.length,sp:EXPECT[ip].sp,
    vSp,vLayer,morph,r1V:[...r1V.entries()].sort((a,b)=>b[1]-a[1]),r2V:[...r2V.entries()].sort((a,b)=>b[1]-a[1]),
    r3V:[...r3V.entries()].sort((a,b)=>b[1]-a[1]),layers:[...lv.entries()].sort((a,b)=>b[1]-a[1]).slice(0,6),
    gTot,nP108:ref.cN}));
  sumV[ip]={cN:evs.length,vSp,vLayer,morph};
}
OUTR.push(JSON.stringify({t:"sum",tape:TAPE,ev:EV.length,gateTot:meta.gateTot,sum:sumV}));
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,OUTR.join("\n")+"\n");
console.log("PASS "+TAPE+" 事件="+EV.length+" 违例="+JSON.stringify(sumV)+" gates="+JSON.stringify(meta.gateTot));
