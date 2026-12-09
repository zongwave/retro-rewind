"use strict";
/* P5b17 参数流执行窗口的「可判据采集器＋干预口」（取证，零规则落地）。
 * 为什么要它：P5b16 把 $A370→$9F98/$9FB1/$9FB6 这条「状态→参数流」的三分支讲清楚了，
 * 但那是**事后**从写入面反推的（零干预）。要把「$55,X 决定要不要消费流字节、$5C,X 决定消费哪一个」
 * 从相关推到因果，需要一个能**记录决策现场**并且能**改单个字段**的量具：
 *   ① 入口快照：$55,X(倒计时) $5C,X(游标) $43,X(选择子) $C7,X $63,X 与 TBL-$A390[st] 指来的两个指针；
 *   ② 决策现场：`LDA ($29),Y`（ph$9f9f，$9F98 体 +7）**执行前**的 ptr/Y/effective/ROM 字节
 *      ＋ 当时的 MMC3 槽位表（离线要按任意游标复算字节，必须能复现当时的 log→phys）；
 *   ③ 写入面：窗口内 <$0800 的全部总线写（口径与 P5b16 逐字一致，含「atPh＝上一次 onEnd 看到的 pc」）；
 *   ④ 出口快照：$55/$5C/$43/$C7 的前后值。
 * 干预（P5b10 纪律）：**一个进程一台 Machine**；只改目标槽的一个字段；--set55/--set5c 不给值＝基线；
 *   写回原值＝假手术对照（sham），用来证明量具本身不扰动。
 * 用法: node tools/state_stream.js --tape tape_play1 --frames 6000 --win 3227-6000 --json /tmp/ss_base.jsonl
 *       node tools/state_stream.js ... --target 0 --at 3450 --set55 0 --json /tmp/ss_iv.jsonl  */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const TAPE=arg("--tape","tape_play1"), N=parseInt(arg("--frames","6000"),10);
const [S0,S1]=arg("--win","3227-6000").split("-").map(v=>parseInt(v,10));
const inWin=f=>f>=S0&&f<S1;
const TARGET=arg("--target",null), AT=arg("--at",null);
const SET55=arg("--set55",null), SET5C=arg("--set5c",null);
const IV=TARGET!==null&&(SET55!==null||SET5C!==null);
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.bus.cpu||ours.cpu, bus=ours.bus;
const h4s=(n)=>"$"+n.toString(16).padStart(4,"0");
/* 「正在执行的指令址」口径＝上一次 onEnd 看到的 pc（P5b16 §2.1 两次踩坑后的正解） */
let frame=0, atPh=-1, prevSp=-1, rtiSeen=0, nmiEntries=0, inNmi=0;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ atPh=cpu.physOf(cpu.pc);
  if(prevSp>=0){ const d=(cpu.sp-prevSp)&0xff; if(d===3){ rtiSeen++; if(inNmi>0) inNmi--; } }
  prevSp=cpu.sp; oe(); };
const oh=cpu.hijackNmi; cpu.hijackNmi=()=>{ const r=oh(); if(r){ nmiEntries++; inNmi++; } return r; };
/* ── 三个挂点全部按**指纹字节**找 phys 副本（本带 mmc3 逐帧换 bank，log→phys 多对一）──────── */
const find=(sig,lim=0x40000)=>{ const out=[];
  for(let ph=0;ph+sig.length<Math.min(lim,SS.P.length);ph++){ let ok=true;
    for(let k=0;k<sig.length;k++) if(SS.P[ph+k]!==sig[k]){ ok=false; break; }
    if(ok) out.push(ph); } return out; };
const E=[0x0a,0x0a,0xa8,0xb9,0x90,0xa3];                 /* $A370 头：ASL A/ASL A/TAY/LDA $A390,Y */
const H=[0xd6,0x55,0x10,0x22];                           /* $9F98 头：DEC $55,X/BPL */
const ents=find(E), heads=find(H);
const miss=[];
if(!ents.length) throw new Error("找不到 $A370 指纹");
const CLOSEOFF=0x1d, LDA29=7;   /* +0x1d＝LDX $19(A6 19) 尾；+7＝LDA ($29),Y */
const logs=[]; let open=null;
const snap=(x)=>({v55:m[0x55+x],v5c:m[0x5c+x],v43:m[0x43+x],vC7:m[0xc7+x],v63:m[0x63+x]});
for(const ph of ents){
  if(!(SS.P[ph+CLOSEOFF]===0xa6&&SS.P[ph+CLOSEOFF+1]===0x19))
    { miss.push({neg:"close_not_ldx19zp",ph:"ph$"+(ph+CLOSEOFF).toString(16)}); continue; }
  /* $9F98 的头是不是本副本 JSR 的那个目标？按 $A370 体内 jsr $9f98 的操作数核对逻辑址 */
  const orig=cpu.compiled[ph];
  cpu.compiled[ph]=(c)=>{ if(inWin(frame)&&!open){ const x=c.x, st=c.a;
        const bank=Array.from(ours.mmc3.prg);
        const t=Object.assign({t:"T",f:frame,ph,entry:"ph$"+ph.toString(16),st,x,y:c.y,s19:m[0x19],s3b:m[0x3b],
          tbl:[...SS.P.subarray(0xa390+4*st,0xa390+4*st+4)],pre:snap(x),bank,nmiIn:inNmi,rd:[],w:[],iv:null},
          {post:null});
        /* 干预：只改目标槽的一个字段（$A370 体本身不碰 $55/$5C，钩在体前＝干净的入口现场） */
        if(IV&&x===Number(TARGET)&&(AT===null||frame===Number(AT))){ const rec={};
          if(SET55!==null){ rec.f55={from:m[0x55+x],to:Number(SET55)}; m[0x55+x]=Number(SET55); }
          if(SET5C!==null){ rec.f5c={from:m[0x5c+x],to:Number(SET5C)}; m[0x5c+x]=Number(SET5C); }
          t.iv=rec; t.iv.f=x; t.iv.at=AT===null?"any":Number(AT); }
        open=t; }
      orig(c); };
  const cl=ph+CLOSEOFF, o2=cpu.compiled[cl];
  if(!o2){ miss.push({neg:"no_compiled_close",ph:"ph$"+cl.toString(16)}); continue; }
  cpu.compiled[cl]=(c)=>{ if(open){ const x=open.x; open.post=snap(x); logs.push(open); open=null; } o2(c); }; }
/* 决策现场：`LDA ($29),Y` 执行**前**记 ptr/Y/effective/ROM 字节＋当时的槽位表。
 * 字节从 SS.P（完整 ROM 平面，未被 erase 抹掉）按 cpu.physOf 取——physOf 用的就是当前 MMC3 映射，
 * 与 CPU 接下来那次读完全同一个物理块，所以「预测值」和「实测值」同源，不会各算一套。 */
for(const hd of heads){ const ph=hd+LDA29;
  if(!(SS.P[ph]===0xb1&&SS.P[ph+1]===0x29)){ miss.push({neg:"lda29_not_at_plus7",ph:"ph$"+ph.toString(16)}); continue; }
  const o=cpu.compiled[ph]; if(!o){ miss.push({neg:"no_compiled_lda29",ph:"ph$"+ph.toString(16)}); continue; }
  cpu.compiled[ph]=(c)=>{ if(open){ const ptr=m[0x29]|(m[0x2a]<<8), y=c.y, eff=(ptr+y)&0xffff;
        const phys=cpu.physOf(eff);
        open.rd.push({ptr,y,eff,byte:phys>=0?SS.P[phys]:bus.read(eff),ph}); }
      o(c); }; }
/* 写入面：与 P5b16 采集器同口径（<$0800；$0100-$01FF 打 stk 剔除出字段面） */
const ow=bus.write.bind(bus);
bus.write=function(addr,value){ if(open&&addr<0x800&&inWin(frame)){ const ph=atPh;
    const r=ph>=0?SS.routineAt(ph):null; const d=ph>=0?SS.dec(ph):null;
    open.w.push({a:addr,pre:m[addr],post:value,ph,nmi:inNmi>0?1:0,
      stk:(addr>=0x100&&addr<0x200)?1:0,x:cpu.x,y:cpu.y,
      txt:d?d.text.trim():null,mn:d?d.mn:null,own:r?r.name:null}); }
  return ow(addr,value); };
const ivLog=[];
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
const out=arg("--json","/tmp/ss.jsonl"); fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
console.log("# P5b17 参数流窗口采集　带="+TAPE+"　帧数="+N+"　帧窗="+S0+".."+(S1-1)
  +"　$A370 副本="+ents.map(p=>"ph$"+p.toString(16)).join(",")+"　$9F98 副本="+heads.map(p=>"ph$"+p.toString(16)).join(",")
  +"　缺挂点="+JSON.stringify(miss));
console.log("  干预="+(IV?("槽 "+TARGET+" @f"+(AT===null?"任意":AT)+" set55="+SET55+" set5c="+SET5C):"无（基线或假手术未给值）")
  +"　窗口数="+logs.length+"　带读现场的窗口="+logs.filter(t=>t.rd.length).length
  +"　实际生效的干预="+logs.filter(t=>t.iv).length);
for(const t of logs) if(t.iv) ivLog.push(t);
for(const t of ivLog) console.log("  干预落在 f"+t.f+" 槽"+t.x+" st=$"+t.st.toString(16)
  +"  $55,X "+JSON.stringify(t.iv.f55||null)+"  $5C,X "+JSON.stringify(t.iv.f5c||null));
