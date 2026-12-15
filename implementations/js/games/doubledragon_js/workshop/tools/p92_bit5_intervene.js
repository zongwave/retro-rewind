"use strict";
/* P5b92 扫描门 `$003C,x` bit5 的定点干预（纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、
 * 不接 Game::tick()、implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／
 * evidence 一字未动、sabotage 区零改动零 stage）。
 *
 * 这批只问一个问题：**当拍把某个槽的 bit5 单独翻一下，扫描环当拍的路由会不会跟着翻**。
 * P5b91 给的是自然样本的正反对照（观察层，L1/L2）；P5b10 对 bit7 做过同样的干预（L3）；
 * 本批把同一把刀落到 bit5 这一位上。一次只动一位、只动一个槽、只动一次门读。
 *
 * 静态形状（本文件现算现验，见下面 SITE 自检；与 P5b91 同一套挂点）：
 *   ph$0805A  LDA $003C,Y     ← 门读站（Y＝槽号 0..6），干预就落在这条指令执行前
 *   ph$0805D  BPL $806A       ← bit7=0 ⇒ 跳过本槽
 *   ph$0805F  AND #$20        ← 只有 bit7=1 才走到这里（bit5 的判定支）
 *   ph$08061  BNE $806A       ← bit5=1 ⇒ 跳过本槽
 *   ph$08063  TYA / PHA / JSR $80AD → ph$080AD 路由入口
 *
 * ★口径（都是已发表批次踩过的坑）：
 *  ① 一进程一台 Machine 一种模式（P5b10：多 Machine 的编译链会互相挂钩，读数串味）。
 *  ② 站点钩挂**精确 phys**＋8 字节签名全 PRG 唯一（P5b12⑤ 同号异体虚高 +2133）；
 *     路由口径＝`cpu.compiled[ph$080ad]` 被派发（P5b12①：`onEnd` 只是声称）。
 *  ③ 干预在门读指令**执行前**写 `m[0x3c+slot]`，写完才读回 v 记账 ⇒ 账上的 v 是 CPU 当拍真读到的值。
 *  ④ 除这一位以外不碰任何东西；`--mode ctrl` 走完全相同的钩与写路径、只把原值写回原处
 *     （机制中性对照：ctrl 流必须与 base 流逐字节相同，否则「翻转是干预造成的」这句话没有证人）。
 *  ⑤ base 与 int 必须同 `--frames` 预算，否则「干预点之前逐条相同」这句没有可比性。
 *  ⑥ 状态指纹按**拍**采（每拍 slot0 门读时采一次），只覆盖零页这 39 字节：
 *     它是「这一拍的可见现场」而不是「全机状态」，判据侧只拿它定发散点，不拿它证明没发散。
 * 用法: node tools/p92_bit5_intervene.js --tape tape_fuzz_long --frames 2600 \
 *         --mode base|ctrl|int [--op setb5|clrb5] [--slot N] [--at N] --out /tmp/p92/x.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
/* ── 参数 ─────────────────────────────────────────────────────────────────── */
if(!HAS("--tape")) throw new Error("必须给 --tape：本工具一进程一条带、一种模式");
if(!HAS("--frames")) throw new Error("必须给 --frames N：base 与 int 不同预算时前缀比对没有意义");
const TAPE=arg("--tape");
const MODE=arg("--mode","base");
const OP=arg("--op","-");
const SLOT=HAS("--slot")?parseInt(arg("--slot"),10):-1;
const AT=HAS("--at")?parseInt(arg("--at"),10):-1;
const FRAMES=parseInt(arg("--frames"),10);
const OUT=arg("--out","");
if(!["base","ctrl","int"].includes(MODE)) throw new Error("--mode 只能是 base|ctrl|int，实为 "+MODE);
if(MODE==="int"&&!["setb5","clrb5"].includes(OP))
  throw new Error("--mode int 必须配 --op setb5|clrb5，实为 "+OP);
if(MODE!=="int"&&OP!=="-") throw new Error("只有 --mode int 才给 --op（ctrl 是写回原值的机制对照）");
if(MODE!=="base"){
  if(!(SLOT>=0&&SLOT<=6)) throw new Error("--slot 必须在 0..6（门读站 Y 的取值范围），实为 "+arg("--slot","缺"));
  if(!(AT>=1)) throw new Error("--at 必须是该槽门读序号且 ≥1，实为 "+arg("--at","缺"));
}
if(!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数，实为 "+arg("--frames","缺"));
/* ── 挂点名册＋字节形态＋签名唯一性自检（与 p91 同一套期望，本文件自带，不依赖 p91）── */
const SITE={gate:0x0805a,and20:0x0805f,tya:0x08063,jsr:0x08065,
            route:0x080ad,hsel:0x080b0,ker:SS.MOTION_KERNEL};
const WANT={gate:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x003c,
            and20:(d)=>d.mn==="and"&&d.md==="i"&&d.imm===0x20,
            tya:(d)=>d.mn==="tya",
            jsr:(d)=>d.mn==="jsr"&&d.abs===0x80ad,
            route:(d)=>d.mn==="sta"&&d.md==="z"&&d.zp===0x19,
            hsel:(d)=>d.mn==="lda"&&d.md==="X"&&d.zp===0x43,
            ker:(d)=>d.mn==="ldy"};
for(const k of Object.keys(SITE)){ const d=SS.dec(SITE[k]);
  if(!d||!d.mn||!WANT[k](d)) throw new Error("挂点 "+k+" "+hex5(SITE[k])
    +" 的字节形态不再是预期指令（实为 "+(d&&d.text)+"）＝ROM 或反汇编表变了，本批读数作废"); }
const sigOf=(ip)=>{ const a=[]; for(let i=0;i<8;i++) a.push(P[ip+i]); return a.join(","); };
const DUP=[];
for(const k of Object.keys(SITE)){ const s=sigOf(SITE[k]); const hits=[];
  for(let q=0;q<P.length-8;q++) if(sigOf(q)===s) hits.push(hex5(q));
  if(hits.length!==1) DUP.push(k+"@"+hex5(SITE[k])+" 副本="+hits.join(",")); }
if(DUP.length) throw new Error("挂点签名不唯一（禁止逻辑址挂钩）：\n  "+DUP.join("\n  "));
const CALLERS=[]; for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
  if(d&&d.mn==="jsr"&&d.abs===SITE.route) CALLERS.push(hex5(ip)); }
if(CALLERS.length!==1||CALLERS[0]!==hex5(SITE.jsr))
  throw new Error("JSR $80AD 的静态 caller 不是唯一 ph$08065："+CALLERS.join(","));
const SITES=Object.keys(SITE).sort().map((k)=>k+"="+hex5(SITE[k])).join(",");
/* 状态指纹覆盖的零页区间（拍粒度采一次） */
const SIGR=[[0x3c,0x4a],[0x6c,0x73],[0x19,0x19],[0xe0,0xe0],[0x30f,0x31c]];
const SIGLABEL=SIGR.map(([a,b])=>"$"+a.toString(16)+"..$"+b.toString(16)).join(",");
const sigBytes=(m)=>{ let s="";
  for(const [a,b] of SIGR) for(let q=a;q<=b;q++) s+=m[q].toString(16).padStart(2,"0");
  return s; };
/* ── 采集 ─────────────────────────────────────────────────────────────────── */
const tp=path.join(W,"tapes/"+TAPE+".json");
const sha=crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex");
const doc=JSON.parse(fs.readFileSync(tp,"utf8"));
const full=(doc.frames||[]).length;
const budget=Math.min(full,FRAMES);
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"..","idiom","index.js")),erase:true});
const m=ours.bus.mem,cpu=ours.cpu;
const out=[],seen=new Array(7).fill(0);
const G={n:0,yOut:0,bit7:{0:0,1:0},bit5:{0:0,1:0},bySlot:{},passPred:0,skipB7:0,skipB5:0};
const MK={and20:0,tya:0,jsr:0};
const RS={n:0,bySlot:{},byHand:{}};
const KS={n:0,bySlot:{},byRet:{}};
let tk=-1,frame=0,applied=false,degen=false,iv=null;
const hook=(ip,fn)=>{ if(!Object.prototype.hasOwnProperty.call(cpu.compiled,ip))
    throw new Error("挂点 "+hex5(ip)+" 在这条带里没编进 compiled（拿必然为空的挂点当证人）");
  const orig=cpu.compiled[ip]; cpu.compiled[ip]=(c)=>{ fn(); return orig(c); }; };
hook(SITE.gate,()=>{
  const s=cpu.y&0xff;
  if(s>6){ G.yOut++; return; }                    // 登记，越界的门读不进账
  seen[s]++;
  if(s===0) tk++;
  if(MODE!=="base"&&s===SLOT&&seen[s]===AT&&!applied){
    const before=m[0x003c+s];
    let after=before;
    if(OP==="clrb5") after=before&~0x20;
    else if(OP==="setb5") after=before|0x20;
    m[0x003c+s]=after;                            // ctrl：after===before，写回原值
    applied=true; degen=(after===before);
    iv={tk:tk,f:frame,s:s,i:seen[s],op:OP,before:before,after:after};
  }
  const v=m[0x003c+s],b7=(v>>7)&1,b5=(v>>5)&1;
  const h=m[0x0043+s],d=m[0x0316+s];
  G.n++; G.bit7[b7]++; if(b7) G.bit5[b5]++; G.bySlot[s]=(G.bySlot[s]||0)+1;
  const pass=(b7===1&&b5===0)?1:0;
  if(b7===0) G.skipB7++; else if(b5) G.skipB5++;
  if(pass) G.passPred++;
  if(s===0) out.push({t:"c",tk:tk,f:frame,st:sigBytes(m)});
  out.push({t:"g",i:seen[s],s:s,tk:tk,f:frame,v:v,h:h,d:d,p:pass}); });
hook(SITE.and20,()=>{ MK.and20++; });
hook(SITE.tya,()=>{ MK.tya++; });
hook(SITE.jsr,()=>{ MK.jsr++; });
hook(SITE.route,()=>{ const s=cpu.y&0xff,h=m[0x0043+s];
  RS.n++; RS.bySlot[s]=(RS.bySlot[s]||0)+1;
  RS.byHand[h&0x7f]=(RS.byHand[h&0x7f]||0)+1;
  out.push({t:"r",tk:tk,s:s,h:h&0x7f,hb:h,f:frame}); });
hook(SITE.ker,()=>{ const s=m[0x0019],d=m[0x0316+(s&7)];
  KS.n++; KS.bySlot[s&7]=(KS.bySlot[s&7]||0)+1;
  const sp=cpu.sp&0xff;
  const ra=(m[0x0100|((sp+2)&0xff)]<<8)|m[0x0100|((sp+1)&0xff)];
  const rp=cpu.physOf(ra); const r=rp>=0?SS.routineAt(rp):null;
  const key=(rp>=0?hex5(rp):"??")+"/"+(r?r.name:"UNPROVEN");
  KS.byRet[key]=(KS.byRet[key]||0)+1;
  out.push({t:"k",tk:tk,s:s&7,d:d,f:frame,rp:rp>=0?hex5(rp):"??"}); });
const t0=Date.now();
for(;frame<budget;frame++){
  if(frame<doc.frames.length) ours.bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
process.stderr.write(TAPE+" "+MODE+(OP==="-"?"":"["+OP+"]")+" slot"+SLOT+" at"+AT+" "
  +budget+" 帧 "+((Date.now()-t0)/1000).toFixed(1)+"s 干预落地="+(MODE==="base"?"n/a":(applied?"是":"否"))+"\n");
fs.writeFileSync(OUT,[{t:"meta",schema:"dd2-bit5-intervene/v1",tape:TAPE,
  srcSha256:sha,framesFull:full,budget:budget,mode:MODE,op:OP,slot:SLOT,at:AT,
  sites:SITES,callers80ad:CALLERS,sigFields:SIGLABEL},
  ...out,
  {t:"sum",tape:TAPE,mode:MODE,op:OP,slot:SLOT,at:AT,framesRun:frame,
    ticks:tk+1,applied:applied,degen:degen,iv:iv,gate:G,markers:MK,
    routes:RS,kernel:KS}].map((o)=>JSON.stringify(o)).join("\n")+"\n");
