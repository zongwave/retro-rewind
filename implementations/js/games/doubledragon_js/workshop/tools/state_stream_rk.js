"use strict";
/* P5b18 ＝ P5b17 的采集器 + **P5b9/P5b10 的派发层观测口径**（取证，零规则落地）。
 * 为什么要它：P5b17 的八个干预只在「参数流窗口字段面（<$0800 写入）」这一层自证，
 *   §9 第一条未闭合写得很明白——**没挂 $8063 路由与 $9E38 内核入口，所以「干预是否 clobber 了
 *   同帧其他槽的 route/K」无法判断**；而 §6 的分叉落点显示一个槽的参数流变化本来就会扩散到别的槽，
 *   字段面上分不清「合法次生效应」与「干预污染别的槽」。
 * 本工具把两套观测挂到**同一台 Machine** 上：
 *   ① 参数流窗口（与 state_stream.js **逐字节同口径**——同一份基线必须产出与 P5b17 完全相同的
 *      jsonl，这既是本工具的自证，也顺带证明「多挂三个钩子不扰动运行」）；
 *   ② 派发层三件套（口径逐字照抄 P5b10 motion_intervene.js）：
 *        route  ph$08063  扫描环选中本槽、正要跳 handler（此刻 Y=槽号，$43,x 尚未被 handler 改写）
 *        skip7  ph$0805d  $003C,Y bit7 清零 ⇒ 本槽本圈被扫描门挡掉（BPL 测 N，不是测 Z）
 *        K      ph$09e38  运动内核入口（含 d==0 早返者；槽号取 $19，与 P5b12 「compiled[ph] 才是
 *                          合适派发观测口径」一致）
 *   ③ snap：每帧末 7 槽 x16/y16（用来定「首个分叉帧」，从而把差异分成 干预帧自身/分叉前(反证)/分叉后(次生)）。
 * 用法同 state_stream.js，多一个 --rk 输出派发层事件流：
 *   node tools/state_stream_rk.js --tape tape_play1 --frames 6000 --win 3227-6000 \
 *        [--target 0 --at 3253 --set55 0] --json /tmp/rk_base.jsonl --rk /tmp/rk_base.json  */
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
/* ── 派发层三件套（P5b10 口径逐字照抄；一进程一 Machine，事件流单独 dump）────────────── */
const P5B10_GAUGE={route:0x08063,skip7:0x0805d,K:0x09e38};
const rk_ev={route:[],route2:[],skip7:[],K:[]};
/* 事件一律带一个**全局递增序号**（第 0 列）：P5b9 的 L1 恒等是按「执行流顺序」配对的，
 * 按 (帧,槽) 分桶会把「路由在 f 帧、内核入口落在 f+1 帧」的跨 VBlank 长链读成缺失
 * （本批实测按帧分桶有 28 例缺失，按流顺序应当是 0——这条对照就是对本工具挂点口径的校验）。 */
let rkSeq=0;
const wrap=(ph,on)=>{ const o=cpu.compiled[ph];
  if(!o) throw new Error("无编译钩可挂 ph$"+ph.toString(16)+"（挂点表与 ROM 漂移，先核 disph）");
  cpu.compiled[ph]=(c)=>{ on(c); return o(c); }; };
/* 口径勘误（P5b10 踩过）：BPL 测的是 **N 不是 Z**；这里直接读刚被 LDA 载入那个字节的 bit7。 */
wrap(P5B10_GAUGE.skip7,()=>{ if(inWin(frame)&&(m[0x003c+cpu.y]&0x80)===0) rk_ev.skip7.push([rkSeq++,frame,cpu.y]); });
wrap(P5B10_GAUGE.route,()=>{ if(inWin(frame)) rk_ev.route.push([rkSeq++,frame,cpu.y,m[0x0043+cpu.y]&0x7f,m[0x003c+cpu.y]]); });
/* 第二个路由口径（P5b9 的那个）：ph$080b7 是两条分支的必经合流点，槽号取 **$19**，
 * 且此刻 $43,x 尚未被 handler 改写。为什么两套都要挂：P5b10 的 ph$08063 用 **Y** 当槽号，
 * 与 K 侧的 $19 不是同一个变量，两个口径分开记账才能看清差异到底出在**槽号来源**还是
 * **帧归属**（本批实测：两口径条数相同，按 (帧,槽) 分桶分别缺 34/28 例，按全局流顺序配对
 * 的缺失数见 state_stream_rk2.js 的 [L1]——P5b9 的恒等是按流顺序做的）。 */
wrap(0x080b7,()=>{ if(inWin(frame)){ const r=m[0x19];
  rk_ev.route2.push([rkSeq++,frame,r,m[0x0043+r]&0x7f,m[0x003c+r]]); } });
wrap(P5B10_GAUGE.K,()=>{ if(inWin(frame)){ const Y=m[0x19];
  rk_ev.K.push([rkSeq++,frame,Y,m[0x0316+Y],m[0x030f+Y],m[0x0043+Y]&0x7f]); } });
const snaps=[];
/* 写入面：与 P5b16 采集器同口径（<$0800；$0100-$01FF 打 stk 剔除出字段面） */
const ow=bus.write.bind(bus);
bus.write=function(addr,value){ if(open&&addr<0x800&&inWin(frame)){ const ph=atPh;
    const r=ph>=0?SS.routineAt(ph):null; const d=ph>=0?SS.dec(ph):null;
    open.w.push({a:addr,pre:m[addr],post:value,ph,nmi:inNmi>0?1:0,
      stk:(addr>=0x100&&addr<0x200)?1:0,x:cpu.x,y:cpu.y,
      txt:d?d.text.trim():null,mn:d?d.mn:null,own:r?r.name:null}); }
  return ow(addr,value); };
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)){ const row=[]; for(let t=0;t<7;t++) row.push(m[0x77+t]|(m[0x80+t]<<8), m[0x89+t]|(m[0x92+t]<<8));
    snaps.push(row); } }
/* ── dump 与汇总 ───────────────────────────────────────────────────────────────────────
 * 顺序勘误（本批连踩两次，写死在这里）：干预窗口必须在 dump 派发层**之前**收齐。
 *   ① 首版把填充留在 dump 之后 ⇒ meta.poke 恒为 null，分析器把所有文件都当成「无干预」，
 *      把「基线 vs 干预」的差别全报成「同配置不可复现」——一个静默假结论，比报错更危险；
 *   ② 修的时候用 str.replace(old,'',1) 删旧行，删掉的却是刚插入的那条（首次出现），顺序没变。
 * 自证：干预跑法的 meta.poke 非 null，且与窗口 jsonl 里那条 iv 同帧同槽同字段（分析器打印）。 */
const ivLog=logs.filter(t=>t.iv);
const out=arg("--json","/tmp/ss.jsonl");
fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
const iv0=ivLog[0];
const ivMeta=iv0?{f:iv0.f,slot:iv0.iv.f,at:iv0.iv.at,st:"$"+iv0.st.toString(16),
  f55:iv0.iv.f55||null,f5c:iv0.iv.f5c||null,
  byteRead:iv0.rd.length?("$"+iv0.rd[0].byte.toString(16)):null}:null;
const rkOut=arg("--rk",null);
if(rkOut) fs.writeFileSync(rkOut,JSON.stringify({meta:{tape:TAPE,frames:N,win:S0+"-"+S1,poke:ivMeta},
  route:rk_ev.route,route2:rk_ev.route2,skip7:rk_ev.skip7,K:rk_ev.K,snap:snaps}));
console.log("# P5b17 参数流窗口采集＋P5b18 派发层观测　带="+TAPE+"　帧数="+N+"　帧窗="+S0+".."+(S1-1)
  +"　$A370 副本="+ents.map(p=>"ph$"+p.toString(16)).join(",")+"　$9F98 副本="+heads.map(p=>"ph$"+p.toString(16)).join(",")
  +"　缺挂点="+JSON.stringify(miss));
console.log("  干预="+(IV?("槽 "+TARGET+" @f"+(AT===null?"任意":AT)+" set55="+SET55+" set5c="+SET5C):"无（基线或假手术未给值）")
  +"　窗口数="+logs.length+"　带读现场的窗口="+logs.filter(t=>t.rd.length).length
  +"　实际生效的干预="+ivLog.length);
/* 汇总行的列号勘误（本批踩过）：加了 seq 这一列之后，K 行是 [seq,f,slot,d,θ,$43]，
 * d 在 **第 3 列**。首版沿用加 seq 之前的 k[2] 打印「d>0」，打出来的其实是 **slot>0**
 * （play1 报 1220，真值 911）——数字看着合理，属静默假结论。分析器 state_stream_rk2.js
 * 一直用 x[3]，所以两侧口径必须以此行为准。 */
console.log("  派发层 route(ph$08063/Y)="+rk_ev.route.length+"  route(ph$080b7/$19)="+rk_ev.route2.length+" 跳过(bit7)="+rk_ev.skip7.length
  +" 内核入口="+rk_ev.K.length+"(d>0 "+rk_ev.K.filter(k=>k[3]>0).length+") 采样帧="+snaps.length
  +(rkOut?"  -> "+rkOut:""));
for(const t of ivLog) console.log("  干预落在 f"+t.f+" 槽"+t.x+" st=$"+t.st.toString(16)
  +"  $55,X "+JSON.stringify(t.iv.f55||null)+"  $5C,X "+JSON.stringify(t.iv.f5c||null));
