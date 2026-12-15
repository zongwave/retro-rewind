"use strict";
/* P5b93 扫描门 `$003C,x` bit5 定点干预 × 坐标写回（位移输出）观测（纯取证·零规则落地：
 * 不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、implementations/rust/** 零改动、
 * golden／idiom／契约／已发表 tools／evidence 一字未动、sabotage 区零改动零 stage）。
 *
 * 这批只问一个问题：**当拍翻这一位，被翻掉／放行的是不是一次真的位移输出**。
 * P5b92 证到「翻一位 ⇒ 当拍路由与内核入口跟着翻」，但它那四个案例干预拍上 d=$0316,slot 全是 0
 * ⇒ 内核按 R-MOVE-1 已证规则在入口早退，位移有没有变没有任何观测。本批把观测面从
 * 「内核入口 K」推到「内核尾部的四个坐标变换件写回（T）」：入口钩记前值，RTS 钩记后值。
 *
 * 四个变换件（本文件现算现验：整条体逐指令核对＋8 字节签名全 PRG 唯一，见 T_SPEC/bodyCheck）：
 *   ph$09F30 X 加 ($2F:$30 → $A4/$77/$80 三字节进位链) RTS ph$09F49
 *   ph$09F64 X 减 (同三字节，sec/sbc)                  RTS ph$09F7D
 *   ph$09F4A Y 加 ($2B:$2C → $89/$92/$9B)              RTS ph$09F63
 *   ph$09F7E Y 减 (同上，sec/sbc)                      RTS ph$09F97
 * 坐标是 24 位（X＝$80:$77:$A4 高:中:低，Y＝$9B:$92:$89），故 T 记前后各记三个字节，
 * 体的算术＝把内核算出的 16 位乘积（X 用 $30:$2F、Y 用 $2C:$2B）整段加／减到坐标的低两字节，
 * 低字节进位经中段进到最高字节（adc/sbc #$00）⇒ Δ 应恰为 ± 那个 16 位乘积；本批逐事件核这条。
 * 只比 16 位整数投影会把亚像素进位看成没动（domain_trace 头注 v1/v2 的教训）。
 *
 * ★口径（都是已发表批次踩过的坑）：
 *  ① 一进程一台 Machine 一条带一种模式（P5b10：多 Machine 编译链互相挂钩）。
 *  ② 站点挂精确 phys＋签名全 PRG 唯一（P5b12⑤ 同号异体虚高）；路由口径＝compiled 被派发。
 *  ③ 干预写在 ph$0805A LDA $003C,Y 执行前，写完才读回 v 记账。
 *  ④ T 的配对：入口钩压 pending，RTS 钩取 pending（体是叶子、无分支无嵌套 JSR）；
 *     覆盖 pending 记 reentry、收尾未收口记 unclosed，两者判据都要求 0。
 *  ⑤ T 只算「由四臂 JSR 进来」的（栈顶 8 词内含四臂返回址 ARMRET，口径同 domain_trace v3）；
 *     非四臂调用者另记 arm=0 计数，不混入本批证人。
 *  ⑥ base 与 int 必须同 --frames；ctrl 走同一条钩与写路径只写回原值＝机制中性对照。
 *  ⑦ 每拍（槽 0 门读时）另采一次七槽 24 位坐标快照 co，用于报「base 与 int 的坐标从哪一拍起分岔」；
 *     它是投影快照，不是全机状态。
 * 用法: node tools/p93_bit5_motion.js --tape tape_fuzz_long --frames 2600 \
 *         --mode base|ctrl|int [--op setb5|clrb5] [--slot N] [--at N] --out /tmp/p93/x.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
/* ── 参数 ─────────────────────────────────────────────────────────────────── */
const SELF=HAS("--selfcheck");   // 只做静态自检（验收第①步用），不跑机器
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥：自检不该跑机器");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape：本工具一进程一条带、一种模式");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N：base 与 int 不同预算时前缀比对没有意义");
const TAPE=arg("--tape");
const MODE=arg("--mode","base");
const OP=arg("--op","-");
const SLOT=HAS("--slot")?parseInt(arg("--slot"),10):-1;
const AT=HAS("--at")?parseInt(arg("--at"),10):-1;
const FRAMES=SELF?1:parseInt(arg("--frames"),10);
const OUT=arg("--out","");
if(!["base","ctrl","int"].includes(MODE)) throw new Error("--mode 只能是 base|ctrl|int，实为 "+MODE);
if(MODE==="int"&&!["setb5","clrb5"].includes(OP))
  throw new Error("--mode int 必须配 --op setb5|clrb5，实为 "+OP);
if(MODE!=="int"&&OP!=="-") throw new Error("只有 --mode int 才给 --op（ctrl 是写回原值的机制对照）");
if(MODE!=="base"){
  if(!(SLOT>=0&&SLOT<=6)) throw new Error("--slot 必须在 0..6（门读站 Y 的取值范围），实为 "+arg("--slot","缺"));
  if(!(AT>=1)) throw new Error("--at 必须是该槽门读序号且 ≥1，实为 "+arg("--at","缺"));
}
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数，实为 "+arg("--frames","缺"));
/* ── 扫描环／路由侧挂点（P5b91/P5b92 同一套）───────────────────────────────── */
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
/* ── 四个坐标变换件：整条体逐指令核对（操作数一起核）────────────────────────── */
/* 操作数按 md 取字段：B=abs,Y→abs；z=零页→zp；i=立即→imm；m=隐含。 */
const T_SPEC=[
  {key:"xp",ax:"X+",ph:0x09f30,rts:0x09f49,sign:+1,prod:[0x2f,0x30],coord:[0xa4,0x77,0x80],
   body:[["lda","B",0x00a4],["clc","m"],["adc","z",0x2f],["sta","B",0x00a4],
         ["lda","B",0x0077],["adc","z",0x30],["sta","B",0x0077],
         ["lda","B",0x0080],["adc","i",0x00],["sta","B",0x0080],["rts","m"]]},
  {key:"xm",ax:"X-",ph:0x09f64,rts:0x09f7d,sign:-1,prod:[0x2f,0x30],coord:[0xa4,0x77,0x80],
   body:[["lda","B",0x00a4],["sec","m"],["sbc","z",0x2f],["sta","B",0x00a4],
         ["lda","B",0x0077],["sbc","z",0x30],["sta","B",0x0077],
         ["lda","B",0x0080],["sbc","i",0x00],["sta","B",0x0080],["rts","m"]]},
  {key:"yp",ax:"Y+",ph:0x09f4a,rts:0x09f63,sign:+1,prod:[0x2b,0x2c],coord:[0x89,0x92,0x9b],
   body:[["lda","B",0x0089],["clc","m"],["adc","z",0x2b],["sta","B",0x0089],
         ["lda","B",0x0092],["adc","z",0x2c],["sta","B",0x0092],
         ["lda","B",0x009b],["adc","i",0x00],["sta","B",0x009b],["rts","m"]]},
  {key:"ym",ax:"Y-",ph:0x09f7e,rts:0x09f97,sign:-1,prod:[0x2b,0x2c],coord:[0x89,0x92,0x9b],
   body:[["lda","B",0x0089],["sec","m"],["sbc","z",0x2b],["sta","B",0x0089],
         ["lda","B",0x0092],["sbc","z",0x2c],["sta","B",0x0092],
         ["lda","B",0x009b],["sbc","i",0x00],["sta","B",0x009b],["rts","m"]]}];
const operandOf=(d,md)=>md==="B"?d.abs:md==="z"?d.zp:md==="i"?d.imm:null;
const TBODY=[];
for(const t of T_SPEC){ let ip=t.ph; let bad=null; let lastStart=ip;
  t.body.forEach((want,i)=>{ if(bad)return; const d=SS.dec(ip); lastStart=ip;
    if(!d||!d.mn){ bad="第"+(i+1)+"条 "+hex5(ip)+" 反汇编不出"; return; }
    if(d.mn!==want[0]||d.md!==want[1]){ bad="第"+(i+1)+"条 "+hex5(ip)+" 实为 "+d.text; return; }
    const wv=want[2]; if(wv!==undefined){ const dv=operandOf(d,want[1]);
      if(dv!==wv) bad="第"+(i+1)+"条 "+hex5(ip)+" 操作数 $"+(dv||0).toString(16)+" 不等于 $"+wv.toString(16); }
    ip+=d.len; });
  if(bad) throw new Error("变换件 "+t.ax+" "+hex5(t.ph)+" 体形状核对失败："+bad
    +"＝ROM 或反汇编表变了，本批读数作废（禁止在形状不明的地址上挂钩）");
  if(lastStart!==t.rts) throw new Error("变换件 "+t.ax+" 体尾的 RTS 应在 "+hex5(t.rts)+"，实为 "+hex5(lastStart));
  TBODY.push(t.key+"="+hex5(t.ph)+"/rts"+hex5(t.rts)); }
for(const t of T_SPEC){ SITE[t.key]=t.ph; SITE[t.key+"r"]=t.rts;
  WANT[t.key]=(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===t.coord[0];
  WANT[t.key+"r"]=(d)=>d.mn==="rts"; }
/* ── 签名唯一性（全 PRG 线性序扫描）＋ JSR $80AD 唯一 caller ────────────────── */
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
if(SELF){ console.log("PASS 静态自检：扫描环／路由 7 挂点逐点核对＋变换件 4 条体逐指令核对"
  +"（含体尾 RTS 位置）＋签名 "+Object.keys(SITE).length+"/"+Object.keys(SITE).length
  +" 全库唯一＋JSR $80AD caller 唯一\n  sites="+SITES+"\n  tbodies="+TBODY.join(","));
  process.exit(0); }
/* ── 快照字段 ─────────────────────────────────────────────────────────────── */
const SIGR=[[0x3c,0x4a],[0x6c,0x73],[0x19,0x19],[0xe0,0xe0],[0x30f,0x31c]];
const SIGLABEL=SIGR.map(([a,b])=>"$"+a.toString(16)+"..$"+b.toString(16)).join(",");
const sigBytes=(m)=>{ let s="";
  for(const [a,b] of SIGR) for(let q=a;q<=b;q++) s+=m[q].toString(16).padStart(2,"0");
  return s; };
const COORD_X=[0xa4,0x77,0x80], COORD_Y=[0x89,0x92,0x9b];   // 低:中:高
const coBytes=(m)=>{ let s="";
  for(let k=0;k<7;k++){ for(const a of COORD_X) s+=m[a+k].toString(16).padStart(2,"0");
                        for(const a of COORD_Y) s+=m[a+k].toString(16).padStart(2,"0"); }
  return s; };                                        // 7 槽 × 6 字节 = 84 hex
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
const KS={n:0,bySlot:{},byRet:{},dNonzero:0};
const TS={n:0,arm:0,nonArm:0,bySlot:{},byAxis:{},bySite:{},bySlotAxis:{},
          reentry:0,unclosed:0,dZero:0,dNonzero:0,
          prodOk:0,prodBad:0,slotMismatch:0};
let tk=-1,frame=0,applied=false,degen=false,iv=null;
const hook=(ip,fn)=>{ if(!Object.prototype.hasOwnProperty.call(cpu.compiled,ip))
    throw new Error("挂点 "+hex5(ip)+" 在这条带里没编进 compiled（拿必然为空的挂点当证人）");
  const orig=cpu.compiled[ip]; cpu.compiled[ip]=(c)=>{ fn(); return orig(c); }; };
const x24=(k)=>m[0x80+k]*65536+m[0x77+k]*256+m[0xA4+k];
const y24=(k)=>m[0x9B+k]*65536+m[0x92+k]*256+m[0x89+k];
hook(SITE.gate,()=>{
  const s=cpu.y&0xff;
  if(s>6){ G.yOut++; return; }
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
  if(s===0) out.push({t:"c",tk:tk,f:frame,st:sigBytes(m),co:coBytes(m)});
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
  if(d) KS.dNonzero++;
  const sp=cpu.sp&0xff;
  const ra=(m[0x0100|((sp+2)&0xff)]<<8)|m[0x0100|((sp+1)&0xff)];
  const rp=cpu.physOf(ra); const r=rp>=0?SS.routineAt(rp):null;
  const key=(rp>=0?hex5(rp):"??")+"/"+(r?r.name:"UNPROVEN");
  KS.byRet[key]=(KS.byRet[key]||0)+1;
  out.push({t:"k",tk:tk,s:s&7,d:d,f:frame,rp:rp>=0?hex5(rp):"??"}); });
/* ── 四个变换件的 T 采集 ───────────────────────────────────────────────────── */
const wordAt=(k)=>(m[0x0100|((cpu.sp+2+k)&0xFF)]<<8)|m[0x0100|((cpu.sp+1+k)&0xFF)];
const ARMRET=new Set([0x9ecd,0x9ed0,0x9ed4,0x9ed7,0x9edb,0x9ede,0x9ee2,0x9ee5]);
const fromArm=()=>{ for(let k=0;k<8;k++) if(ARMRET.has(wordAt(k))) return true; return false; };
const pend=new Map();
for(const t of T_SPEC){
  hook(t.ph,()=>{ const s=m[0x0019],y=cpu.y&0xff;
    const arm=fromArm()?1:0;
    TS.n++; TS[arm?"arm":"nonArm"]++; TS.bySite[t.key]=(TS.bySite[t.key]||0)+1;
    const rec={tk:tk,f:frame,site:t.key,ax:t.ax,sign:t.sign,crd:t.coord,s:s,y:y,arm:arm,
               th:m[0x030F+s],d:m[0x0316+s],
               p2b:m[0x2b],p2c:m[0x2c],p2f:m[0x2f],p30:m[0x30],
               b0:m[t.coord[0]+s],b1:m[t.coord[1]+s],b2:m[t.coord[2]+s],
               x0:x24(s),y0:y24(s)};
    if(pend.has(t.key)) TS.reentry++;             // 覆盖 pending＝丢事件，计数不静默
    pend.set(t.key,rec); });
  hook(t.rts,()=>{ const p=pend.get(t.key); if(!p)return; pend.delete(t.key);
    const x1=x24(p.s),y1=y24(p.s);
    const dx=(x1-p.x0)&0xffffff, dy=(y1-p.y0)&0xffffff;
    const d=p.ax[0]==="X"?dx:dy;
    const dd=d>=0x800000?d-0x1000000:d;          // 24 位回绕读成带符号量
    const p16=p.ax[0]==="X"?((p.p30<<8)|p.p2f):((p.p2c<<8)|p.p2b);
    const exp=(p.sign*p16)&0xffffff;              // 体自己的算术：16 位乘积整体落在坐标低两字节
    const prodOk=(exp===d)?1:0;
    if(prodOk) TS.prodOk++; else TS.prodBad++;
    if(p.s!==p.y) TS.slotMismatch++;              // 体用 Y 变址、槽号取 $19，两者必须同源
    if(p.arm){ TS.bySlot[p.s]=(TS.bySlot[p.s]||0)+1; TS.byAxis[p.ax]=(TS.byAxis[p.ax]||0)+1;
      const kk=p.s+"/"+p.ax; TS.bySlotAxis[kk]=(TS.bySlotAxis[kk]||0)+1;
      if(dd===0) TS.dZero++; else TS.dNonzero++; }
    out.push({t:"T",tk:p.tk,f:frame,site:p.key,ax:p.ax,s:p.s,y:p.y,arm:p.arm,
      th:p.th,d:p.d,p2b:p.p2b,p2c:p.p2c,p2f:p.p2f,p30:p.p30,
      x0:p.x0,x1:x1,y0:p.y0,y1:y1,dx:dx,dy:dy,delta:dd,prod:p16,prodOk:prodOk,
      b0:p.b0,b1:p.b1,b2:p.b2,
      a0:m[p.crd[0]+p.s],a1:m[p.crd[1]+p.s],a2:m[p.crd[2]+p.s]}); });
}
/* 收尾：未收口 pending 计数（体是叶子，跑完还在 pending＝配对通道漏收口）*/
for(const [k,v] of pend) TS.unclosed++;
const t0=Date.now();
for(;frame<budget;frame++){
  if(frame<doc.frames.length) ours.bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
process.stderr.write(TAPE+" "+MODE+(OP==="-"?"":"["+OP+"]")+" slot"+SLOT+" at"+AT+" "
  +budget+" 帧 "+((Date.now()-t0)/1000).toFixed(1)+"s 干预落地="+(MODE==="base"?"n/a":(applied?"是":"否"))+"\n");
fs.writeFileSync(OUT,[{t:"meta",schema:"dd2-bit5-motion/v1",tape:TAPE,
  srcSha256:sha,framesFull:full,budget:budget,mode:MODE,op:OP,slot:SLOT,at:AT,
  sites:SITES,tbodies:TBODY.join(","),callers80ad:CALLERS,sigFields:SIGLABEL,
  coordFields:"X=$a4:$77:$80(低:中:高),Y=$89:$92:$9b,快照=7槽×6字节"},
  ...out,
  {t:"sum",tape:TAPE,mode:MODE,op:OP,slot:SLOT,at:AT,framesRun:frame,
    ticks:tk+1,applied:applied,degen:degen,iv:iv,gate:G,markers:MK,
    routes:RS,kernel:KS,transform:TS}].map((o)=>JSON.stringify(o)).join("\n")+"\n");
