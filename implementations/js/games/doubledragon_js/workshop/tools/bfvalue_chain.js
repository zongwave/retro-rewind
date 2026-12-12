"use strict";
/* P5b40 `$bf,x` 参数生命周期（纯取证，零规则落地：不命名 R-MOVE-2、候选派发模型措辞不动、
 * 不连 Game::tick()、Rust 领域 crate 零改动、golden／idiom／契约／通道四件一字未动）。
 *
 * 本批只答一个问题：P5b38 证到「主装载 ph$08204 写进 `$0316,x` 的距离 ＝ `$8240[$BF,x]`，
 * 索引是每槽一个的表下标 `$BF,x`」，那么**这个表下标自己从哪来**。
 * 拆成三条独立问题，各自要有证人，不许互相代证：
 *   Q1 `$BF..$BF+6` 这七个字节，带内被谁写过？（**按总线地址窗口钩，不按写指令基址筛**——
 *      P5b30 已登记过「写站形态普查按基址筛，天然看不见变基址别名与间接写」，本批就是要看
 *      这条通道在运动参数链上到底占多大比重）
 *   Q2 每一次装载读到的 `$BF,x` 值，是带内哪一次写入给的？（写入时刻现场交叉见证＋逐槽最近一次）
 *   Q3 三级链 `$0316,x ← $8240[$BF,x] ← 那次写入的值` 全程可复算吗？（逐例复算，反例必须 0）
 *
 * 三个通道分别计账（这是本批的主口径）：
 *   own   ＝写指令自身基址＝`$bf`（`sta $bf` / `sta $bf,X`）＝P5b30 那 13 站能看见的那部分
 *   alias ＝写指令基址不是 `$bf` 但落进这七个字节（`sta $c0` / `sta $c1,X` / `sta $c2,X` /
 *           ZP 清零环 `sta $0,X`…）＝**`$BF,x` 与 `$C0,x`/`$C1,x`/`$C2,x` 是同一批字节的两个视图**
 *   poke  ＝磁带注入（直接写 mem，不经 bus.write）＝单独一通道，不与原程序写手混计
 *   unres ＝反解不出写手指令＝必须 0（P5b30 全 33 带合计也是 0）
 *
 * def 归属层＝逐字沿用 P5b39 修好的那套（`TAXFIX` 索引覆盖＋`SYNTH` 合成补记＋四分类安全网，
 * 两条路共用同一个 `accountDef`）。**不动 `tools/loadevent_chain.js`**：那是已入库批次
 * （P5b38/P5b39）的读数本体，改了会让两批的 sha 与读数一起失效；本件是新量具，机制同源但独立成件。
 *
 * 判据（每条都配一条"故意改错"的变异，P5b38 §6.1 那条教训：判据恒假与判据不存在在绿串上长得一样）：
 *   D1 被本件用作依据的 def 必须预测==实际；全机 def 自检只登记（口径逐字照 loadevent_chain C1）
 *   D2 零静默：某槽帧末值变了、而该帧该槽没有任何写入事件 ⇒ 必须 0（合法例外只有 poke 通道，已单列）
 *   D3 每一次窗口写入都有写手指令（unres=0）＋值侧给出者（def-in-routine / def-outer）＋
 *      写入时刻交叉见证（def 在它自己指令末尾观测到的寄存器值 == 写入时刻同一寄存器的值）
 *   D4 值侧复算：给出者的预测（可算者）必须等于写入值；不可算者明计数、不冒充已证
 *   D5 消费归属：每一次装载读到的 `$BF,x` 必须等于该字节带内最近一次写入的值（逐例，含帧距与通道）
 *   D6 三级链复算：装载写进 `$0316,x` 的字节 == 机器当下读到的 `$8240[$BF,x]` == 装载三连里
 *      `ldy $bf,X` 之后 `lda $8240,Y` 拿到的那个字节（三者逐例相等；ROM 字节另与镜像交叉见证）
 *   D7 与已发表数对账：本批主窗钉本批实测；全带跑钉 P5b30 已发表的 tape_play1 普查行
 *      （写总 16／自有 3／别名 13／未反解 0），换带换窗一律只印 OBS
 *   D8 def 层对 A/X/Y 无静默盲区（未补记=0、改值原因未知=0、合成补记预测==实际）
 *
 * 用法: node tools/bfvalue_chain.js [--tape tape_play1] [--frames 6000] [--win 3227-6000]
 *      [--json /tmp/x.jsonl] [--no-taxfix] [--no-synth]   （后两个开关只给变异电池用；--win 上界开区间）*/
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_play1");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const cc=ours.bus.codeConst;
const readByte=(log)=>{ if(log<0x8000) return m[log];
  const ph=cpu.physOf(log); if(ph>=0&&cc&&cc[ph]>=0) return cc[ph]; return m[log]; };
const readWord=(a)=>readByte(a&0xffff)|((readByte((a+1)&0xffff))<<8);
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const NSLOT=7, ABF=0x00bf, D316=0x0316, TBL=0x8240;
/* 主装载三连（P5b38 §2 已证；挂点自检见下）：`ldy $bf,X` → `lda $8240,Y` → `sta $0316,X` */
const LDY_BF=0x081ff, LDA_TBL=0x08201, STA_316=0x08204;
const logs=[]; let seq=0, ic=0;
/* ── 挂点自检 ─────────────────────────────────────────────────────────────── */
{ const chk=(ph,mn,want)=>{ const d=SS.dec(ph);
    if(!(d.len>0&&d.mn===mn)) throw new Error("挂点自检失败 "+hex5(ph)+" 应为 "+want+"，实为 "+(d.text||"?")); };
  chk(LDY_BF,"ldy","ldy $bf,X"); chk(LDA_TBL,"lda","lda $8240,Y"); chk(STA_316,"sta","sta $0316,X");
  for(const ph of [LDY_BF,LDA_TBL,STA_316]){ const r=SS.routineAt(ph);
    if(!r||r.name!=="slot_restart_tail_81f2")
      throw new Error("挂点例程自检失败 "+hex5(ph)+" 属于 "+((r&&r.name)||"?")+"，应为 slot_restart_tail_81f2"); } }
/* ── ① lap（tick 轴，口径同 P5b12/P5b28）＋ ② def 归属层（逐字沿用 P5b39）─────── */
let frame=0, lap=-1;
const oeBase=cpu.onEnd;
const DI=SS.buildDefIndex();
const TAXFIX=!argv.includes("--no-taxfix");
let taxRecords=0,taxFixed=0;
for(let ph=0;ph<DI.byNext.length;ph++){ let d=DI.byNext[ph];
  while(d){ if(d.mn==="tax"){ taxRecords++; if(TAXFIX&&d.reg==="A"){ d.reg="X"; taxFixed++; } } d=d.nx; } }
if(TAXFIX&&taxFixed===0)
  throw new Error("def 索引覆盖空转：一条 mn==\"tax\" 的条目都没找到 ⇒ 索引形状变了，别把空覆盖当已修");
const SYNTH=!argv.includes("--no-synth");
const WREG={A:new Set(["lda","pla","txa","tya","adc","sbc","and","ora","eor"]),
  X:new Set(["ldx","inx","dex","tax","tsx"]),Y:new Set(["ldy","tay","iny","dey"])};
const accW=(d,rg)=>rg==="A"&&d.md==="c"&&SS.ACC_OP.has(d.mn) ? true : WREG[rg].has(d.mn);
const synth={}; const synthBad=[]; let synthTot=0;
const blind={"索引缺位(未补记)":{},"配对断裂":{},"改值原因未知":{}};
const blindEx=[]; const blindTot={A:0,X:0,Y:0};
function opd(d,pre){ switch(d.md){
    case "i": return d.imm; case "z": return readByte(d.zp);
    case "X": return readByte((d.zp+pre.x)&0xff); case "Y": return readByte((d.zp+pre.y)&0xff);
    case "a": return readByte(d.abs&0xffff); case "A": return readByte((d.abs+pre.x)&0xffff);
    case "B": return readByte((d.abs+pre.y)&0xffff); case "I": return readByte(readWord((d.zp+pre.x)&0xff)&0xffff);
    case "J": return readByte((readWord(d.zp)+pre.y)&0xffff);
    default: return null; } }
const SRCMD={i:"imm/常量",z:"mem/zp",X:"mem/zp,X",Y:"mem/zp,Y",a:"mem/abs",A:"mem/abs,X",
  B:"mem/abs,Y(表)",I:"ptr/(zp,X)",J:"ptr/(zp),Y"};
function defPred(d,pre){ const A=(v,p,w)=>({pred:v,psrc:p,weak:w?1:0});
  switch(d.mn){
    case "lda": case "ldx": case "ldy": { const v=opd(d,pre);
      return v===null?A(null,"mode-unmodeled:"+d.md,1):A(v&0xff,SRCMD[d.md]||("mem/"+d.md)); }
    case "tya": return A(pre.y,"reg"); case "tay": return A(pre.a,"reg");
    case "txa": return A(pre.x,"reg"); case "tax": return A(pre.a,"reg");
    case "iny": return A((pre.y+1)&0xff,"reg"); case "dey": return A((pre.y-1)&0xff,"reg");
    case "tsx": return A(pre.sp,"reg");   /* 本核 x←sp（mos6502.js:298），本指令不碰 sp */
    case "inx": return A((pre.x+1)&0xff,"reg"); case "dex": return A((pre.x-1)&0xff,"reg");
    case "pla": return A(m[0x100|((pre.sp+1)&0xff)],"pla",1);
    case "asl": case "lsr": case "rol": case "ror": { const v=pre.a;
      if(d.mn==="asl") return A((v<<1)&0xff,"alu",1);
      if(d.mn==="lsr") return A(v>>1,"alu",1);
      if(d.mn==="rol") return A(((v<<1)|preC)&0xff,"alu",1);
      return A((preC<<7)|(v>>1),"alu",1); }
    case "and": case "ora": case "eor": case "adc": case "sbc": {
      const v=pre.a, k=opd(d,pre);
      if(k===null) return A(null,"alu-mode-unmodeled:"+d.md,1);
      if(d.mn==="and") return A(v&k,"alu",1); if(d.mn==="ora") return A(v|k,"alu",1);
      if(d.mn==="eor") return A(v^k,"alu",1);
      if(d.mn==="adc") return A((v+k+preC)&0xff,"alu",1);
      return A((v-k-1+preC+0x100)&0xff,"alu",1); }
    default: return A(null,"mn-unmodeled:"+d.mn,1); } }
let defSeq=0, prevPh=-1, preA=0, preX=0, preY=0, preSp=0, preC=0;
const lastDef={A:null,X:null,Y:null};
const defHit={A:[0,0,0,0],X:[0,0,0,0],Y:[0,0,0,0]};
const defGap=new Map(); const defGapEx=[];
function accountDef(d,pre,obs){ defSeq++;
  const h=defHit[d.reg]; h[0]++;
  const pr=defPred(d,pre);
  if(pr.pred===null) h[3]++; else if(pr.pred===obs) h[1]++; else { h[2]++;
    const tgt=d.md==="i"?null:((d.md==="z"||d.md==="X"||d.md==="Y"||d.md==="I"||d.md==="J")?d.zp:d.abs);
    const rg=tgt===null?"imm":(tgt<0x2000?"RAM":(tgt<0x4000?"PPU/APU 寄存器":(tgt<0x6000?"空/开放总线"
      :(tgt<0x8000?"WRAM":"ROM 窗口(读的是被抹 0xFF 的代码字节)"))));
    const kk=d.mn+" "+(d.md==="i"?"#imm":d.md)+" @"+rg;
    defGap.set(kk,(defGap.get(kk)||0)+1);
    if(defGapEx.length<6) defGapEx.push(hex5(d.ph)+" "+d.txt+" 预测"+pr.pred+" 实际"+obs
      +" 现场{a:"+pre.a+",x:"+pre.x+",y:"+pre.y+",sp:"+pre.sp+",c:"+pre.c+"}"
      +" bytes="+[...SS.P.subarray(d.ph,d.ph+d.len)].map((b)=>b.toString(16).padStart(2,"0")).join(" ")); }
  lastDef[d.reg]={ph:d.ph,txt:d.txt,own:d.routine,reg:d.reg,seq:defSeq,
    pred:pr.pred,psrc:pr.psrc,weak:pr.weak,obs};
  return pr; }
const useDef=[0,0,0,0]; const useDefBad=[];
let witnessN=0; const vStale=[];
cpu.onEnd=()=>{ ic++;
  if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++;
  const ph=cpu.physOf(cpu.pc);
  let matchedReg=null;
  if(ph>=0){ let d=DI.byNext[ph];
    while(d){ if(prevPh===d.ph){ matchedReg=d.reg;
        accountDef(d,{a:preA,x:preX,y:preY,sp:preSp,c:preC},
          d.reg==="A"?cpu.a:d.reg==="X"?cpu.x:cpu.y);
        break; }
      d=d.nx; } }
  if(prevPh>=0) for(const t of [["A",cpu.a,preA],["X",cpu.x,preX],["Y",cpu.y,preY]]){
    const rg=t[0],now=t[1],was=t[2];
    if(now===was||matchedReg===rg) continue;
    let d0=null; try{ d0=SS.dec(prevPh); }catch(e){}
    const ownP=(SS.routineAt(prevPh)||{}).name;
    const k=rg+"|"+(d0?d0.mn:"?")+"@"+(ownP||"?");
    const paired=!!(d0&&d0.len>0&&ph===prevPh+d0.len);
    if(paired&&d0&&accW(d0,rg)){
      if(SYNTH){ const rec={ph:prevPh,txt:d0.text,mn:d0.mn,md:d0.md,imm:d0.imm,abs:d0.abs,zp:d0.zp,
          reg:rg,len:d0.len,routine:ownP||"?"};
        const pr=accountDef(rec,{a:preA,x:preX,y:preY,sp:preSp,c:preC},now);
        synth[k]=(synth[k]||0)+1; synthTot++;
        if(pr.pred!==null&&pr.pred!==now) synthBad.push(k+" ph$"+prevPh.toString(16)+" "+d0.text
            +" 预测"+pr.pred+"("+pr.psrc+") 实际"+now+" f"+frame);
        continue; }
      blind["索引缺位(未补记)"][k]=(blind["索引缺位(未补记)"][k]||0)+1; blindTot[rg]++;
      if(blindEx.length<8) blindEx.push("索引缺位(未补记) "+k+" ph$"+prevPh.toString(16)
        +" 前"+was+"→"+now+" f"+frame); continue; }
    const cause=paired?"改值原因未知":"配对断裂";
    const b=blind[cause]; b[k]=(b[k]||0)+1; blindTot[rg]++;
    if(blindEx.length<8) blindEx.push(cause+" "+k+" ph$"+prevPh.toString(16)+"→ph$"+ph.toString(16)
      +" 前"+was+"→"+now+" f"+frame); }
  prevPh=ph; preA=cpu.a; preX=cpu.x; preY=cpu.y; preSp=cpu.sp; preC=cpu.c;
  if(oeBase) oeBase(); };
/* ── ③ 写手指令反解（**按地址窗口筛，不按基址筛**——这是本批与 P5b30 静态普查的分界）── */
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!d.mn||!WR.has(d.mn)) continue;
    const md=d.md; let ea=null;
    if(md==="z") ea=d.zp; else if(md==="X"||md==="Z") ea=(d.zp+x)&0xff; else if(md==="Y") ea=(d.zp+y)&0xff;
    else if(md==="a") ea=d.abs; else if(md==="A") ea=(d.abs+x)&0xffff; else if(md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||((ea&0xffff)!==addr)) continue;
    return {ip,txt:d.text,mn:d.mn,md,base:(md==="a"||md==="A"||md==="B")?d.abs:d.zp,
      idx:(md==="X"||md==="Z")?"X":(md==="Y"?"Y":"")}; }
  return null; }
/* ── ④ [W] `$BF..$BF+6` 逐总线写 ＋ 值侧给出者 ＋ 逐槽最近一次写入 ────────────── */
const VREG={sta:"A",stx:"X",sty:"Y"};
const lastW=new Array(NSLOT).fill(null);
/* D2 的影子：只由「本件看见的写入事件」推进的七槽副本（口径同 loadevent_chain C6）。*/
const shadow=new Array(NSLOT).fill(null);
let chanOwn=0,chanAlias=0,chanUnres=0,chanPoke=0;
const byChan={own:{},alias:{},poke:{},unres:{}};
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
function valueGiver(vreg,ownName,nowVal){
  if(vreg===null) return {how:"rmw",why:"读改写（inc/dec/asl/lsr/rol/ror）：值来自被改前的那个字节"};
  const D=lastDef[vreg];
  if(!D) return {how:"UNATTRIBUTED",why:"带内还没有任何给 "+vreg+" 赋值的指令被记账"};
  witnessN++;
  const stale=(D.obs!==undefined&&D.obs!==nowVal);
  if(stale){ vStale.push({f:frame,slot:null,site:hex5(D.ph),defTxt:D.txt,gave:D.obs,now:nowVal});
    return {how:"stale",ph:D.ph,txt:D.txt,own:D.own,psrc:D.psrc,pred:D.pred,obs:D.obs,
      why:"def 末尾观测到的 "+vreg+"("+D.obs+") ≠ 写入时刻的 "+vreg+"("+nowVal+") ⇒ 中间漏记一次赋值"}; }
  useDef[0]++;
  if(D.pred===null){ useDef[3]++; if(useDefBad.length<6) useDefBad.push(vreg+"@ "+hex5(D.ph)+" "+D.txt
      +" 预测不可算("+D.psrc+") 实际="+D.obs); }
  else if(D.pred===D.obs) useDef[1]++;
  else { useDef[2]++; if(useDefBad.length<6) useDefBad.push(vreg+"@ "+hex5(D.ph)+" "+D.txt
      +" 预测"+D.pred+"("+D.psrc+") 实际="+D.obs); }
  return {how:(D.own===ownName?"def-in-routine":"def-outer"),ph:D.ph,txt:D.txt,own:D.own,
    psrc:D.psrc,pred:D.pred,obs:D.obs,weak:D.weak,
    dseq:(defSeq-D.seq)}; }
let tblRangeWrites=0; const tblRangeWriters={};
let romWinWrites=0, romMmcPortWrites=0; const MMC_PORT=new Set([0x8000,0x8001,0xa000,0xa001]);
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr>=0x8000&&addr<0xa000){ romWinWrites++; if(MMC_PORT.has(addr)) romMmcPortWrites++; }
  if(addr>=TBL&&addr<TBL+0x100){ const ph0=cpu.physOf(cpu.pc); tblRangeWrites++;
    bump(tblRangeWriters,hex5(ph0)+" "+((SS.routineAt(ph0)||{}).name||"?")); }
  if(addr<ABF||addr>=ABF+NSLOT) return ow(addr,value);
  const slot=addr-ABF, pre=m[addr], ph=cpu.physOf(cpu.pc);
  const r=resolveAt(ph,addr,cpu.x,cpu.y);
  const own=!!(r&&r.base===ABF);
  const ip=r?r.ip:null, ownR=ip!==null?((SS.routineAt(ip)||{}).name||null):null;
  const chan=!r?"unres":(!own?"alias":"own");
  const g=valueGiver(r?VREG[r.mn]||null:null,ownR,(r&&VREG[r.mn])?(VREG[r.mn]==="A"?cpu.a:
      VREG[r.mn]==="X"?cpu.x:cpu.y):null);
  const L={s:seq++,t:"W",f:frame,lap,ic,slot,addr,pre,v:value,
    pcHex:hex5(ph),ip:ip===null?null:hex5(ip),txt:r?r.txt:"(未反解)",mn:r?r.mn:null,md:r?r.md:null,
    base:r?hex2(r.base):null,idx:r?r.idx:"",sub:r?(addr-r.base):null,chan,ownR,
    a:cpu.a,x:cpu.x,y:cpu.y,
    g:g.how,gPh:g.ph?hex5(g.ph):null,gTxt:g.txt||null,gOwn:g.own||null,gSrc:g.psrc||null,
    gPred:(g.pred===undefined?null:g.pred),gObs:(g.obs===undefined?null:g.obs),
    gDseq:(g.dseq===undefined?null:g.dseq),gWhy:g.why||null,
    lastW:lastW[slot]?("f"+lastW[slot].f+" "+lastW[slot].ip+" "+lastW[slot].chan):null};
  if(chan==="own") chanOwn++; else if(chan==="alias") chanAlias++; else chanUnres++;
  bump(byChan[chan],(ip===null?("pc "+hex5(ph)):hex5(ip)+" "+r.txt));
  lastW[slot]={f:frame,ip:L.ip,txt:L.txt,chan,base:L.base,idx:L.idx,v:value,ownR};
  shadow[slot]=value;   // D2 的影子只由写入事件推进：帧末实读与它不符＝有一次没被看见的变化
  logs.push(L);
  return ow(addr,value); };
/* ── ⑤ [L] 主装载三连：`ldy $bf,X` → `lda $8240,Y` → `sta $0316,X` ────────────── */
const loads=[]; let curLoad=null;
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig) throw new Error("挂点没有编译壳 "+hex5(ph));
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; };
hook(LDY_BF,(c,orig)=>{ const X=c.x&0xff, pre=c.y; orig(c);
  if(!inWin(frame)) return;
  const addr=ABF+X, bf=m[addr];
  curLoad={s:seq++,t:"L",f:frame,lap,ic,slot:X,ldyPre:pre,bf,y:c.y,
    /* `ldy $bf,X` 自身的语义复算：Y 必须等于机器当下 `$bf+X` 那个字节 */
    yOk:(c.y===bf),
    lastW:lastW[X]?{f:lastW[X].f,ip:lastW[X].ip,txt:lastW[X].txt,chan:lastW[X].chan,
      v:lastW[X].v,age:frame-lastW[X].f}:null};
  logs.push(curLoad); });
hook(LDA_TBL,(c,orig)=>{ orig(c);
  if(!curLoad||curLoad.f!==frame||curLoad.slot!==(c.x&0xff)) return;
  const logT=TBL+curLoad.y, phNow=cpu.physOf(logT);
  const live=phNow>=0?readByte(logT):null;
  /* ROM 镜像字节：按装载指令自身所在窗把逻辑地址换成 phys（口径同 loadevent_chain.tableByte） */
  const w=((LDA_TBL>>13)&1)?0xA000:0x8000, siteLog=w+(LDA_TBL&0x1FFF);
  const phImg=((LDA_TBL-siteLog)+logT)&0xffffff;
  curLoad.tbl=c.a; curLoad.tblImg=SS.P[phImg]&0xff; curLoad.tblLive=(live===null?null:live&0xff);
  curLoad.tblPhImg=phImg; curLoad.tblPhNow=phNow; });
hook(STA_316,(c,orig)=>{ orig(c);
  if(!curLoad||curLoad.f!==frame||curLoad.slot!==(c.x&0xff)) return;
  const X=c.x&0xff; curLoad.d=m[D316+X]; curLoad.dOk=(curLoad.d===curLoad.tbl);
  loads.push(curLoad); curLoad=null; });
/* ── ⑥ 零静默（帧末值 vs 只由写入事件推进的影子）＋ poke 通道 ─────────────────── */
const silent=[]; let silentN=0, shadowCmp=0;
/* ── ⑦ 主循环 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f===S0) for(let i=0;i<NSLOT;i++) shadow[i]=m[ABF+i];
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f);
  if(pk) for(const [a,v] of pk){ if(a>=ABF&&a<ABF+NSLOT){ chanPoke++;
      const slot=a-ABF; bump(byChan.poke,"poke→s"+slot);
      const L={s:seq++,t:"W",f:f,lap:-1,ic,slot,addr:a,pre:m[a],v,ip:null,txt:"(磁带 poke)",
        chan:"poke",ownR:null,g:"poke",gWhy:"磁带注入：直接写 mem，不经 bus.write，不是原程序写手"};
      logs.push(L);
      lastW[slot]={f,ip:null,txt:"(磁带 poke)",chan:"poke",v,ownR:null};
      shadow[slot]=v; }
    m[a]=v; }
  ours.frame();
  if(inWin(f)) for(let i=0;i<NSLOT;i++){ const now=m[ABF+i];
    if(shadow[i]===null){ shadow[i]=now; continue; }
    shadowCmp++;
    if(shadow[i]!==now){ silentN++; if(silent.length<8) silent.push("f"+f+" slot"+i
        +" 影子"+hex2(shadow[i])+" 实读"+hex2(now)+"（该帧该槽没有任何写入事件）"); }
    shadow[i]=now; } }
/* ── 报告（stdout 必须确定性：不印时间、不印绝对路径）─────────────────────────── */
const wev=logs.filter((l)=>l.t==="W");
const Wown=wev.filter((l)=>l.chan==="own"), Wal=wev.filter((l)=>l.chan==="alias");
const Wun=wev.filter((l)=>l.chan==="unres"), Wpk=wev.filter((l)=>l.chan==="poke");
const inWinW=wev.filter((l)=>inWin(l.f));
const dom=(arr)=>JSON.stringify(arr.reduce((o,l)=>{o[hex2(l.v)]=(o[hex2(l.v)]||0)+1;return o;},{}));
const topN=(o,n)=>Object.entries(o).sort((a,b)=>(b[1]-a[1])||(a[0]<b[0]?-1:1)).slice(0,n)
  .map(([k,v])=>k+"×"+v).join("  ");
const defTot=[0,1,2,3].map((k)=>defHit.A[k]+defHit.X[k]+defHit.Y[k]);
const sum=(o)=>Object.values(o).reduce((a,b)=>a+b,0);
console.log("== P5b40 `$bf,x` 参数生命周期（tape="+TAPE+" 帧 0.."+(N-1)+"，装载侧窗 "+S0+".."+(S1-1)+"）==");
console.log("[挂点自检] `ldy $bf,X`@"+hex5(LDY_BF)+" `lda $8240,Y`@"+hex5(LDA_TBL)+" `sta $0316,X`@"+hex5(STA_316)+" 全部通过");
console.log("[窗口] 总线写 $bf..$bf+"+(NSLOT-1)+"＝"+wev.length+"（own "+chanOwn+"／alias "+chanAlias
  +"／unres "+chanUnres+"／poke "+chanPoke+"）  窗内="+inWinW.length);
console.log("[窗口] own 站（基址＝$bf）="+topN(byChan.own,8));
console.log("[窗口] alias 站（同址异变量／变基址）="+topN(byChan.alias,8));
console.log("[窗口] 值域 own="+dom(Wown)+" alias="+dom(Wal)+" unres="+dom(Wun)+" poke="+dom(Wpk));
console.log("[通道对账] P5b30 已发表（"+TAPE+" 全 60000 帧普查）＝写总 16／自有 3／别名 13／未反解 0"
  +"　本跑帧 0.."+(N-1)+"＝"+wev.length+"/"+chanOwn+"/"+chanAlias+"/"+chanUnres
  +(N>=60000?"（同口径，可判等）":"（口径不同：本跑截到 f"+(N-1)+"，只登记不判等）"));
console.log("── [W] 全部窗口写入逐笔（本批主表）──");
for(const L of wev){ const view=(L.base===null)?"":(" 基址"+L.base+(L.idx?(","+L.idx+"（自身数组下标"+L.sub+"）"):""));
  const gv=(L.gPh===null)?(" 值侧理由="+String(L.gWhy)):(" 值侧="+L.g+" @"+L.gPh+" "+L.gTxt+"["+L.gOwn+"] 预测"+L.gPred+"==观测"+L.gObs+" 距"+L.gDseq+"条def");
  console.log("  f"+L.f+" slot"+L.slot+" "+hex2(L.pre)+"→"+hex2(L.v)
    +"  ["+L.chan+"] 写手="+(L.ip||"?")+" "+String(L.txt)+view
    +"  例程="+(L.ownR||"?")+"  现场{a:"+hex2(L.a)+",x:"+hex2(L.x)+",y:"+hex2(L.y)+"}"+gv); }
console.log("── [L] 装载侧：`$BF,x` 是谁给的（窗内 "+loads.length+" 次装载）──");
{ const bySlot={};
  for(const L of loads){ const k="slot"+L.slot; const b=bySlot[k]||(bySlot[k]={n:0,bf:{},d:{},link:{}});
    b.n++; bump(b.bf,hex2(L.bf)); bump(b.d,hex2(L.d));
    if(L.lastW){ b.age=(b.age===undefined)?[L.lastW.age,L.lastW.age]:
        [Math.min(b.age[0],L.lastW.age),Math.max(b.age[1],L.lastW.age)]; }
    bump(b.link,L.lastW?("←f"+L.lastW.f+" "+L.lastW.ip+" ["+L.lastW.chan+"] 龄"+L.lastW.age+"帧"):"←带内无写入记录"); }
  for(const [k,v] of Object.entries(bySlot).sort())
    console.log("  "+k+" 装载="+v.n+"  $BF,x="+JSON.stringify(v.bf)+"  写入 d="+JSON.stringify(v.d)
      +(v.age?("  来源写入龄="+v.age[0]+".."+v.age[1]+"帧"):"  来源写入龄=无")
      +"  来源归属="+JSON.stringify(v.link)); }
console.log("[装载合计] 窗内="+loads.length+"  按槽="
  +JSON.stringify(loads.reduce((o,L)=>{o["slot"+L.slot]=(o["slot"+L.slot]||0)+1;return o;},{}))
  +"  $BF,x 值域="+JSON.stringify(loads.reduce((o,L)=>{o[hex2(L.bf)]=(o[hex2(L.bf)]||0)+1;return o;},{}))
  +"  写入 d 值域="+JSON.stringify(loads.reduce((o,L)=>{o[hex2(L.d)]=(o[hex2(L.d)]||0)+1;return o;},{})));
console.log("[登记] 带内对 $8000-$9FFF 的总线写="+romWinWrites+" 笔，其中 MMC3 命令/数据口 "
  +"$8000/$8001/$A000/$A001 占 "+romMmcPortWrites+" 笔＝正常机器行为不作判据；"
  +"表体区间 $8240..$833f 的写="+tblRangeWrites+" 笔（写手="+topN(tblRangeWriters,4)+"）");
console.log("[def 索引覆盖]="+(TAXFIX?"开":"关（--no-taxfix，只该出现在变异跑里）")
  +" 命中 mn==\"tax\"="+taxRecords+" 实改成 X 的="+taxFixed+"　⇒ 未动 selector_static.js／loadevent_chain.js");
{ console.log("[def 写侧] 合成补记（synth="+(SYNTH?"开":"关")+"）="+synthTot+" 明细="
    +JSON.stringify(Object.entries(synth).sort((a,b)=>b[1]-a[1]))
    +"；未补记="+sum(blind["索引缺位(未补记)"])+" 改值原因未知="+sum(blind["改值原因未知"])
    +" 配对断裂="+sum(blind["配对断裂"]));
  for(const e of blindEx) console.log("       例 "+e); }
/* D5 的逐槽来源指纹与钉子＝主窗实测（换带换窗一律走 OBS 分支，不判等）。*/
const fpOf=(ls)=>Object.entries(ls.reduce((o,L)=>{
    /* 指纹里不带"龄"：龄随装载帧增长，逐次不同，带进指纹就没法聚合（龄改在 [L] 段印 min..max）。*/
    const k="slot"+L.slot+"←"+(L.lastW?("f"+L.lastW.f+" "+(L.lastW.ip||"poke")+" ["+L.lastW.chan+"]"):"带内无写入记录");
    o[k]=(o[k]||0)+1; return o;},{})).sort().map(([k,v])=>k+"×"+v).join("  ");
const D5_N=69;
const SYNTH_FP="[[\"X|tsx@far_rts_bridge\",36559],[\"Y|tay@ppu_stream_update\",1455],[\"Y|dey@delay_calibrated\",1418],[\"A|lda@mmc3_r6_latch2_gated_fefd\",794],[\"A|and@obj_anim_table_scan_8aac\",174],[\"A|lda@obj_anim_table_scan_8aac\",154]]";   /* 主窗实测回填；变异跑不许拿它当装饰 */
const D5_FP="slot0←f3209 ph$195c0 [own]×13  slot2←f3209 ph$19049 [alias]×26  slot3←f3209 ph$1904b [alias]×30";
const A=[]; const OBS=[];
const chk=(id,ok,msg)=>{ A.push({id,ok:!!ok,msg}); };
chk("D1 被本件用作依据的 def 必须预测==实际且全部可算",
  useDef[2]===0&&useDef[3]===0,
  "用作依据="+useDef[0]+" 预测=实际="+useDef[1]+" 预测≠实际="+useDef[2]+" 不可算="+useDef[3]
  +(useDefBad.length?" 前 4 条="+useDefBad.slice(0,4).join(" | "):"")
  +"　※全机 def 自检只登记不判定：执行="+defTot[0]+" 预测=实际="+defTot[1]+" 预测≠实际="+defTot[2]+" 不可算="+defTot[3]);
console.log("[登记] 全机 def 自检缺口归类（只登记）="+JSON.stringify([...defGap.entries()].sort((a,b)=>b[1]-a[1])));
for(const e of defGapEx) console.log("       例 "+e);
chk("D2 零静默：帧末值变了而该帧该槽没有写入事件 ⇒ 必须 0",silentN===0,
  "静默="+silentN+(silent.length?" 前 8 条="+silent.join(" | "):"")
  +"　比较槽帧="+shadowCmp+"（窗内，逐帧逐槽）"
  +"　※窗内写入笔数="+wev.filter((L)=>inWin(L.f)).length
  +"（＝0 时本条只证「帧末实读与窗口起点种下的影子一致」，写入侧推进影子那条腿在本窗没有样本，"
  +"不许当成已验——推进腿的证人在窗内含写入的窗口里跑）");
chk("D3 每一次窗口写入都有写手指令＋值侧给出者，且未被写入时刻现场否证",
  Wun.length===0&&vStale.length===0&&wev.filter((L)=>L.g==="UNATTRIBUTED").length===0,
  "窗口写入="+wev.length+" 未反解="+Wun.length+" 值侧无归属="
  +wev.filter((L)=>L.g==="UNATTRIBUTED").length+" 值侧被否证="+vStale.length
  +"（交叉见证实际比对="+witnessN+"） 值侧给出方式="
  +JSON.stringify(wev.reduce((o,L)=>{o[L.g]=(o[L.g]||0)+1;return o;},{}))
  +(vStale.length?" 前 4 例="+vStale.slice(0,4).map((e)=>"f"+e.f+" "+e.site+" 给"+e.gave+"≠写"+e.now).join(" "):""));
/* 交叉见证不得空转：witnessN 必须逐笔等于"值侧真的查过 def 的写入笔数"。
   缺了这条，摘掉 witnessN++ 或把 stale 恒判 false 在绿串上与"见证在跑且确实干净"不可分辨
   ——正确读数 0 不是证人，笔数逐笔咬上才是（P5b39 MG 那条教训的镜像）。*/
{ const consult=wev.filter((L)=>L.g!=="rmw"&&L.g!=="UNATTRIBUTED").length;
  chk("D3b 交叉见证不得空转：witnessN 必须等于值侧查过 def 的写入笔数",witnessN===consult,
    "witnessN="+witnessN+" 应等="+consult+"（窗口写入="+wev.length
    +" rmw="+wev.filter((L)=>L.g==="rmw").length
    +" UNATTRIBUTED="+wev.filter((L)=>L.g==="UNATTRIBUTED").length
    +"）　※这条与窗口无关：rmw／UNATTRIBUTED 两类本来就不查 def，故不进入分母"); }
{ const canJudge=wev.filter((L)=>L.gPred!==null&&L.gObs!==null);
  const bad=canJudge.filter((L)=>L.gPred!==L.gObs);
  const rmw=wev.filter((L)=>L.g==="rmw"), poke=wev.filter((L)=>L.g==="poke");
  chk("D4 值侧复算：给出者的预测必须等于它在指令末尾观测到的那个值",bad.length===0,
    "可判定="+canJudge.length+" 反例="+bad.length+" 读改写(值来自被改前字节，另计)="+rmw.length
    +" poke 通道(非原程序写手，另计)="+poke.length
    +(bad.length?" 前 4 条="+bad.slice(0,4).map((L)=>L.ip+" f"+L.f+" 预测"+L.gPred+" 观测"+L.gObs).join(" | "):"")
    +"　※mem/ptr 取数的预测与那次读同源（同一次 readByte），这条判的是「建模写没写错」，不是独立第三方见证"); }
{ const noLink=loads.filter((L)=>!L.lastW);
  const mismatch=loads.filter((L)=>L.lastW&&L.lastW.v!==L.bf);
  /* 槽侧不做判据：lastW 按槽分影子取，天然同槽 ⇒ 结构上恒真，拿它当证人＝把"不存在"写成"已证"。
     消费侧真正有牙齿的是 mismatch（值不等）与逐槽来源指纹。*/
  if(TAPE==="tape_play1"&&N===6000&&S0===3227&&S1===6000)
    chk("D5 消费归属：每一次装载读到的 `$BF,x` 必须等于该字节带内最近一次写入的值（钉 69/69，逐槽来源指纹钉住）",
      noLink.length===0&&mismatch.length===0&&loads.length===D5_N
      &&fpOf(loads)===D5_FP,
      "装载="+loads.length+"(钉 "+D5_N+") 带内无写入记录="+noLink.length+" 与最近一次写入不符="+mismatch.length
      +(noLink.length?" 前 4 例 f="+noLink.slice(0,4).map((L)=>L.f+"/slot"+L.slot).join(" "):"")
      +(mismatch.length?" 前 4 例="+mismatch.slice(0,4).map((L)=>"f"+L.f+" slot"+L.slot+" 读到"+hex2(L.bf)
        +" 最近写入"+hex2(L.lastW.v)+"@"+L.lastW.ip+" f"+L.lastW.f).join(" | "):"")
      +" 逐槽来源指纹="+fpOf(loads)+"(钉 "+D5_FP+")"
      +"　※这条只证「装载读到的那个字节确实是带内某次写入留下的」，不证那次写入的值为什么是这个数（那是 D4＋§[W] 主表的事），"
      +"更不证 `$BF,x` 的语义是谁定义的（`$bf,x` 与 `$c0/$c1/$c2,x` 是同址两视图，见主表 alias 行）");
  else OBS.push("D5 只登记不判定（钉数只对 tape_play1 帧 0..5999 窗 3227..5999 有效）：本跑装载="
    +loads.length+" 无写入记录="+noLink.length+" 不符="+mismatch.length+" 逐槽来源指纹="+fpOf(loads));
}
{ const tblBad=loads.filter((L)=>L.tbl===undefined||L.tbl===null);
  const imgBad=loads.filter((L)=>L.tblLive===null||L.tbl!==L.tblLive||L.tbl!==L.tblImg);
  const dBad=loads.filter((L)=>L.dOk!==true);
  const yBad=loads.filter((L)=>L.yOk!==true);
  chk("D6 三级链复算：Y==`$bf,X`、写入 `$0316,x` 的字节==`$8240[Y]`==镜像字节==机器当下字节",
    yBad.length===0&&tblBad.length===0&&imgBad.length===0&&dBad.length===0,
    "装载三连齐备="+(loads.length-tblBad.length)+"/"+loads.length
    +" `ldy` 语义不符="+yBad.length+" 表读与镜像/当下不符="+imgBad.length+" 写入 d≠表字节="+dBad.length
    +"　表体区间 $8240..$833f 带内总线写＝"+tblRangeWrites+" 笔（放宽到整页：只会误报不会漏报）"
    +(loads.length?"":"　★装载样本=0 ⇒ 本条是空判据（本窗没有一次主装载）"));
  if(yBad.length) OBS.push("前 4 例 yBad="+yBad.slice(0,4).map((L)=>"f"+L.f+" slot"+L.slot+" Y="+L.y+" mem="+L.bf).join(" | "));
  if(imgBad.length) OBS.push("前 4 例 imgBad="+imgBad.slice(0,4).map((L)=>"f"+L.f+" img="+L.tblImg+" live="+L.tblLive+" A="+L.tbl).join(" | ")); }
{ const gap=blind["索引缺位(未补记)"], unk=blind["改值原因未知"], brk=blind["配对断裂"];
  chk("D8 def 层对 A/X/Y 无静默盲区（未补记=0、改值原因未知=0、合成补记预测==实际）",
    sum(gap)===0&&sum(unk)===0&&synthBad.length===0,
    "合成补记="+synthTot+" 其中预测≠实际="+synthBad.length
    +(synthBad.length?" 前 4 条="+synthBad.slice(0,4).join(" | "):"")
    +"　索引缺位(未补记)="+sum(gap)+JSON.stringify(gap)
    +"　改值原因未知="+sum(unk)+JSON.stringify(unk)
    +"　配对断裂(只登记)="+sum(brk)
    +" 前 8 类="+JSON.stringify(Object.entries(brk).sort((a,b)=>b[1]-a[1]).slice(0,8))
    +(synthTot+sum(gap)+sum(unk)+sum(brk)?"":"　★四类全为 0 ⇒ 本条是空判据（本带没抓到任何盲区）")); }
/* D8b／D8c＝tax 覆盖的独立证人。P5b39 MG 的教训在此工具上同样成立：合成补记会把"索引把 tax 记错"
   整个兜住，D8 照旧绿 ⇒ 光有"未补记=0"这类正确读数不算证人。
   D8b 是结构不变量（与窗口无关）：TAXFIX 生效时 tax 由索引记在 X 名下，合成层不该看见任何 X|tax@；
   一旦关掉覆盖或索引回退，合成补记立刻冒出 X|tax@ ⇒ 立刻红。
   D8c 把明细整张清单钉住：新助记符／新例程进合成层即红（口径同 P5b39 的 C11）。*/
const taxSynth=Object.entries(synth).filter(([k])=>k.startsWith("X|tax@"))
  .reduce((a,[,v])=>a+v,0);
chk("D8b tax 覆盖确在起作用：合成补记里 X|tax@ 必须为 0（关覆盖或索引回退即红）",taxSynth===0,
  "X|tax@="+taxSynth+"（合成补记合计="+synthTot+"）　※不依赖窗口：覆盖生效时 tax 走索引，合成层不该看见它");
const synthFp=JSON.stringify(Object.entries(synth).sort((a,b)=>b[1]-a[1]));
if(TAPE==="tape_play1"&&N===6000&&S0===3227&&S1===6000)
  chk("D8c 合成补记明细指纹必须等于已发表钉（新助记符／新例程出现即红）",synthFp===SYNTH_FP,
    "本跑="+synthFp+"　钉="+SYNTH_FP);
else OBS.push("D8c 只登记不判定（钉只对该带该窗有效）：本跑明细="+synthFp);
/* D7：已发表数对账 */
if(TAPE==="tape_play1"&&N>=60000)
  chk("D7 与 P5b30 已发表普查对账（全带 60000 帧：写总 16／自有 3／别名 13／未反解 0）",
    wev.length===16&&chanOwn===3&&chanAlias===13&&chanUnres===0,
    "本跑="+wev.length+"/"+chanOwn+"/"+chanAlias+"/"+chanUnres
    +"　※两条独立量具（bfscan 轻钩／本件重钩）同一条带同一段窗口，逐通道相等才算对账通过");
else OBS.push("D7 只登记不判定（P5b30 那条是全 60000 帧普查，本跑帧 0.."+(N-1)+"）：本跑="
  +wev.length+"/"+chanOwn+"/"+chanAlias+"/"+chanUnres+" poke="+chanPoke);
if(TAPE==="tape_play1"&&N===6000&&S0===3227&&S1===6000)
  chk("D9 装载侧与 P5b38 已发表数对账（窗内主装载 ph$08204＝69 次，按槽 0/2/3＝13/26/30）",
    loads.length===69&&loads.filter((L)=>L.slot===0).length===13
    &&loads.filter((L)=>L.slot===2).length===26&&loads.filter((L)=>L.slot===3).length===30,
    "本跑装载="+loads.length+" 按槽="+JSON.stringify(loads.reduce((o,L)=>{o[L.slot]=(o[L.slot]||0)+1;return o;},{}))
    +"（P5b38 已发表 ph$08204 站 69 次；按槽分布是本批新测）");
else OBS.push("D9 只登记不判定（P5b38 那条只对帧 0..5999 窗 3227..5999 有效）：本跑装载="+loads.length);
console.log("── 判据 ──");
for(const c of A) console.log((c.ok?"PASS ":"FAIL ")+c.id+" :: "+c.msg);
for(const o of OBS) console.log("OBS "+o);
const bad=A.filter((c)=>!c.ok);
console.log("断言 "+(A.length-bad.length)+"/"+A.length+(bad.length?" PASS ✗ 有 "+bad.length+" 条不成立":" PASS"));
if(arg("--json","")) { fs.writeFileSync(arg("--json",""),
  logs.map((l)=>JSON.stringify(l)).join("\n")+(logs.length?"\n":"")); }
process.exit(bad.length?1:0);
