"use strict";
/* P5b98 现产流（派生自 P5b97 距离单元写事件流）：在 v1 那条流上**只加第 0 层返回址**
 * （纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、候选派发模型措辞不动、不接 Game::tick()、
 *  implementations/rust/** 零改动、golden／idiom／契约／已发表 tools／evidence 一字未动、sabotage 区零改动零 stage）
 *
 * 一条问题：P5b97 把每笔距离写归到了**写手站所在的例程**，留下一句「站已归到例程，但谁调用该例程没有证人」。
 * 本批给每笔写事件与每次内核入口当场取**栈顶第 0 层返回址**，于是「谁把控制流传进这个站所在例程」
 * 变成可数的表（Bacon 侧 D-9.closes／N-3 缺的就是这个 rp）。
 * ★返回址口径全部抄已发表 `tools/tag43_loadcaller.js`（P5b68），本文件不另造一套：
 *   · JSR 压的是 **JSR 址+2** ⇒ JSR 逻辑址＝ra−2（core/cpu/mos6502.js 与编译产物同形）；
 *   · 只统计第 0 层（另落第 1 层字 ra1 供桥帧看，桥帧的第 1 层同样要过机器级判据）；
 *     更深帧只登记不当证人（P5b10 血泪：错位一格读出假 ret$c206，而 ph$1c204 真实指令是 INY）；
 *   · **映射相关的反解一律在事件当场做**（cpu.physOf 问当前 bank），不留到收尾——留到收尾
 *     会拿带末映射反解，造出假「查无此边界」（P5b68 自查同一件事）；
 *   · `@ph$` 指**造这一帧那条指令自己的 phys**。
 * 三条独立通道（同 P5b68）：② 栈顶字（本批主证）③ JSR 执行登记（全部已证边界 JSR 装
 *   cpu.compiled 钩，栈通道说是 JSR 帧的这条必须有执行记录）④ 影子栈（只登记不当硬闸：
 *   中断把被抢占的 pc 压在栈顶时影子跟不到，就承认跟不到）。
 * ★派生纪律：15 个执行钩、bus.write 观察口、帧号/事件序号/拍号口径、install 顺序**一字未动**；
 *   本文件相对 tools/p97_dist7_writes.js 的全部差异＝
 *     (a) 文件头与 schema 换名（dd2-dist7-stream/v2）；
 *     (b) w 行与 k 行各加一组 rp 字段（第 0 层 sp/ra/phRa/tgtPh＋第 1 层 ra1/phRa1/tgtPh1＋互证 ros/cN/cX/sh/x）；
 *     (c) 新增 JSR／RTS／RTI 装钩（通道③④）与当场反解 logNow（槽敏感，同 P5b68 勘正）；
 *     (d) meta 加 rp 口径行、sum 加 rp 计数。
 *   裁剪器 tools/p98_dist7_rp_channel.js 另与**已入库**的 p97 通道件逐行对拍（V8），
 *   于是「加了 rp 采集之后机器行为没变」由旧批读数背书，不靠本批自说自话。
 * 用法: node tools/p98_dist7_rp_stream.js --selfcheck
 *       node tools/p98_dist7_rp_stream.js --tape tape_play1 --frames 6000 --out /tmp/p98/A.jsonl
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex4=(n)=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const SELF=HAS("--selfcheck");
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥：自检不该跑机器");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N");
const TAPE=arg("--tape"), FRAMES=SELF?1:parseInt(arg("--frames"),10), OUT=arg("--out","");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
/* ── 挂点与字节形态（逐点核字节；漂移即作废）───────────────────────────────── */
const SITE={gate:0x0805a,disp:0x080ad,tagr:0x080b7,veclo:0x080bb,vechi:0x080c0,jmpi:0x080c7,
            ker:0x09e38,arm0:0x09ecb,arm1:0x09ed2,arm2:0x09ed9,arm3:0x09ee0,
            xp:0x09f30,yp:0x09f4a,xm:0x09f64,ym:0x09f7e};
const WANT={
  gate:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x003c,
  disp:(d)=>d.mn==="sta"&&d.md==="z"&&d.zp===0x19,
  tagr:(d)=>d.mn==="lda"&&d.md==="X"&&d.zp===0x43,
  veclo:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x80ca,
  vechi:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x80cb,
  jmpi:(d)=>d.mn==="jmpi"&&d.md==="a"&&d.abs===0x29,
  ker:(d)=>d.mn==="ldy"&&d.md==="z"&&d.zp===0x19,
  arm0:(d)=>d.mn==="jsr"&&d.abs===0x09f30,
  arm1:(d)=>d.mn==="jsr"&&d.abs===0x09f30,
  arm2:(d)=>d.mn==="jsr"&&d.abs===0x09f64,
  arm3:(d)=>d.mn==="jsr"&&d.abs===0x09f64,
  xp:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x00a4,
  yp:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x0089,
  xm:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x00a4,
  ym:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x0089};
for(const k of Object.keys(SITE)){ const d=SS.dec(SITE[k]);
  if(!d||!WANT[k](d)) throw new Error("挂点 "+k+" "+hex5(SITE[k])+" 字节形态变了，实为 "+
    (d?d.text:"解不动")+"＝ROM 或反汇编表变了，本批读数作废"); }
/* 扫描门三段（`$805A LDA` / `$805D BPL $806A` / `$805F AND #$20` / `$8061 BNE $806A`）
 * 与「门通 ⇒ JSR $80AD」的静态形状：这一段变了，pass 的算法就得重推 ⇒ 自检钉死 */
const gateShape=[(d)=>d.mn==="bpl",(d)=>d.mn==="and"&&d.md==="i"&&d.imm===0x20,(d)=>d.mn==="bne"];
{ let ip=SITE.gate; const dd=SS.dec(ip); if(!dd) throw new Error("扫描门入口解不动"); ip+=dd.len;
  for(const want of gateShape){ const d=SS.dec(ip);
    if(!d||!want(d)) throw new Error("扫描门形状变了：期望 "+hex5(ip)+" 为 "+
      (d?d.text:"解不动")); ip+=d.len; } }
const JSR_AD=(()=>{ const out=[]; for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
  if(d&&d.mn==="jsr"&&d.abs===SITE.disp) out.push(hex5(ip)); } return out; })();
if(JSR_AD.length!==1||JSR_AD[0]!==hex5(0x08065))
  throw new Error("JSR $80AD 的静态 caller 不是唯一 ph$08065："+JSR_AD.join(","));
/* 向量表基址与项数（128 项 × 2B，P5b9/P5b57 口径）：表体逐项目标必须落 ROM 的 $8000-$9FFF 窗口 */
const VTB=0x80ca, VTN=128;
const VEC=[]; for(let i=0;i<VTN;i++) VEC.push(P[VTB+2*i]|(P[VTB+2*i+1]<<8));
if(VEC.some((t)=>t<0x8000||t>0x9fff)) throw new Error("向量表有项落在 $8000-$9FFF 之外＝表基址或表长变了");
/* 签名唯一（全 PRG 线性扫描，禁止逻辑址挂钩）*/
const sigOf=(ip)=>{ const a=[]; for(let i=0;i<8;i++) a.push(P[ip+i]); return a.join(","); };
const DUP=[];
for(const k of Object.keys(SITE)){ const s=sigOf(SITE[k]),hits=[];
  for(let q=0;q<P.length-8;q++) if(sigOf(q)===s) hits.push(hex5(q));
  if(hits.length!==1) DUP.push(k+"@"+hex5(SITE[k])+" 副本="+hits.join(",")); }
if(DUP.length) throw new Error("挂点签名不唯一：\n  "+DUP.join("\n  "));
if(SELF){ console.log("PASS 静态自检：挂点 "+Object.keys(SITE).length+" 个逐点核字节＋扫描门三段形状"
  +"＋JSR $80AD caller 唯一 ph$08065＋向量表 "+VTN+" 项目标全在 $8000-$9FFF"
  +"＋签名 "+Object.keys(SITE).length+"/"+Object.keys(SITE).length+" 全库唯一");
  console.log("  rp 名册：本文件内已证边界 JSR 名册未装钩（自检不跑机器）；站点 15 个逐点核字节照旧");
  console.log("  sites="+Object.keys(SITE).map((k)=>k+"="+hex5(SITE[k])).join(",")
    +" vecTable="+hex4(VTB)+"+"+VTN+"*2");
  process.exit(0); }
/* ── 机器 ─────────────────────────────────────────────────────────────────── */
const tp=path.join(W,"tapes/"+TAPE+".json");
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(tp)).digest("hex");
const doc=JSON.parse(fs.readFileSync(tp,"utf8"));
const full=(doc.frames||[]).length, budget=Math.min(full,FRAMES);
const pokes=new Map((doc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(W,"../idiom/index.js")),erase:true});
const m=ours.bus.mem,cpu=ours.cpu,bus=ours.bus;
/* ── 钩子（全部先注册，最后统一 install）─────────────────────────────────── */
const hooksAt={},installed=new Set();
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ if(installed.has(ph)) return; installed.add(ph);
  const base=cpu.compiled[ph]; if(typeof base!=="function") return false;
  let cur=base; for(const f of (hooksAt[ph]||[])){ const orig=cur; cur=(c)=>f(c,orig); }
  cpu.compiled[ph]=cur; return true; };
const COUNT={}, bump=(k)=>{ COUNT[k]=(COUNT[k]||0)+1; };
let frame=0,tk=-1,seq=0,nDisp=0,nK=0;
const cur={gateSlot:-1,gateVal:undefined,dispSlot:-1,tagrSlot:-1,tagRaw:-1,tagIdx:-1,handler:-1,kI:-1};
const EV=[];
const push=(o)=>{ o.i=++seq; o.f=frame; o.tk=tk; EV.push(o); };
/* L 扫描门：钩在 `LDA $003C,Y` 执行前——Y＝槽，取"将被读到的那个字节" */
hookAt(SITE.gate,(c,orig)=>{ const y=c.y&0xff, gv=m[0x003c+y]&0xff;
  if(y===0) tk++;
  cur.gateSlot=y; cur.gateVal=gv;
  push({t:"g",slot:y,gate:gv,b7:(gv>>7)&1,b5:(gv>>5)&1,pass:((gv&0x80)&&!(gv&0x20))?1:0});
  bump("gate"); return orig(c); });
/* D 派发站：钩在 `STA $19` 执行前——A＝扫描环压进来的槽号 */
hookAt(SITE.disp,(c,orig)=>{ const a=c.a&0xff;
  nDisp++; cur.dispSlot=a;
  push({t:"d",slot:a,gateOfScan:(cur.gateSlot===a&&cur.gateVal!==undefined)?cur.gateVal:null,
        gateSlot:cur.gateSlot});
  bump("disp"); return orig(c); });
/* R 路由标签：钩在 `LDA $43,X` 执行前——X＝槽 */
hookAt(SITE.tagr,(c,orig)=>{ const x=c.x&0xff, raw=m[0x43+x]&0xff;
  cur.tagrSlot=x; cur.tagRaw=raw; cur.tagIdx=raw&0x7f;
  push({t:"r",slot:x,raw,idx:raw&0x7f,b7:(raw>>7)&1});
  bump("tagr"); return orig(c); });
/* 向量低字节 STA $29 之后、高字节钩子之前：$29 已是实际读到的低字节 */
hookAt(SITE.vechi,(c,orig)=>{ cur.vecLo=m[0x29]&0xff; bump("vechi"); return orig(c); });
/* J 间接跳：钩在 `JMP ($0029)` 执行前——$29:$2A＝实际落点 */
hookAt(SITE.jmpi,(c,orig)=>{ const lo=m[0x29]&0xff, hi=m[0x2a]&0xff, tgt=lo|(hi<<8);
  cur.handler=tgt;
  push({t:"j",slot:cur.tagrSlot,idx:cur.tagIdx,raw:cur.tagRaw,lo,hi,tgt,
        exp:VEC[cur.tagIdx],vecMatch:VEC[cur.tagIdx]===tgt?1:0,vecLoMatch:VEC[cur.tagIdx]===lo?1:0});
  bump("jmpi"); return orig(c); });
/* K 运动内核：钩在 `LDY $19` 执行前——$19 就是将被载入 Y 的目标槽 */
hookAt(SITE.ker,(c,orig)=>{ const s=m[0x19]&0xff; nK++; cur.kI=nK;
  push({t:"k",i:nK,s,theta:m[0x030f+s]&0xff,d:m[0x0316+s]&0xff,
        dv:[0,1,2,3,4,5,6].map((q)=>m[0x0316+q]&0xff),...rpNow("k")});
  bump("ker"); return orig(c); });
/* A 象限臂 */
for(const [key,ph,ax,sg] of [["arm0",SITE.arm0,"x","+"],["arm1",SITE.arm1,"x","+"],
                             ["arm2",SITE.arm2,"x","-"],["arm3",SITE.arm3,"x","-"]]){
  hookAt(ph,(c,orig)=>{ const y=c.y&0xff;
    push({t:"a",arm:key,k:cur.kI,slot:y,theta:m[0x030f+y]&0xff,d:m[0x0316+y]&0xff,first:ax+sg});
    bump(key); return orig(c); }); }
/* T 坐标写回件（件头）*/
for(const [key,ph,ax,sg] of [["xp",SITE.xp,"x","+"],["yp",SITE.yp,"y","+"],
                             ["xm",SITE.xm,"x","-"],["ym",SITE.ym,"y","-"]]){
  hookAt(ph,(c,orig)=>{ const y=c.y&0xff;
    push({t:"T",site:key,ax,sg,k:cur.kI,slot:y,theta:m[0x030f+y]&0xff,d:m[0x0316+y]&0xff});
    bump("T_"+key); return orig(c); }); }
/* ── [W] 距离单元 $0316..$031C 写事件（P5b97 新增；ea 复算与 na 口径抄 P5b83／domain_trace v4）──
 * 写事件 PC ≠ 写指令起始 PC：post-PC 回看 1..4 字节＋按写指令自己的寻址形态复算 ea，
 * 复算不出＝na 单列计数（禁止把「没解出」当成「没发生」）。pokes 走 m[a]=v 不经 bus.write，
 * 所以种植写入天然不进本通道（与 P5b83 同口径）。 */
const WLO=0x0316, WHI=0x031c;
const WR=new Set(["sta","stx","sty","inc","dec"]);
const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
  if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
  if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
  if(d.md==="J")return ((m[d.zp]|(m[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
const resolveAt=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
    const ea=eaOf(d,x,y); if(ea===null||ea===undefined)continue;
    if(ea!==addr)continue;
    return {ip,txt:d.text,mn:d.mn,md:d.md}; } return null; };
let wN=0,wNa=0,wBySlot=new Array(7).fill(0),wVal={};
{ const owr=bus.write.bind(bus);
  bus.write=function(addr,value){
    if(addr>=WLO&&addr<=WHI){
      const ph=cpu.physOf(cpu.pc), r=resolveAt(ph,addr,cpu.x,cpu.y);
      wN++; if(!r)wNa++; wBySlot[addr-WLO]++;
      wVal[hex4(addr)+":"+(value&0xff)]=(wVal[hex4(addr)+":"+(value&0xff)]||0)+1;
      /* x/y 一起落：装载腿若是 ROM 表读（lda $8240,Y 型），裁剪器要用索引寄存器复算取值 */
      push({t:"w",cell:hex4(addr),slot:addr-WLO,pre:m[addr]&0xff,post:value&0xff,
            ip:r?hex5(r.ip):null,mn:r?r.mn:null,md:r?r.md:null,txt:r?r.txt:null,
            pc:hex4(cpu.pc),ph:hex5(ph),x:cpu.x&0xff,y:cpu.y&0xff,...rpNow("w")}); }
    return owr(addr,value); }; }
/* ── [P] 第 0 层返回址（P5b98 新增；口径抄 tools/tag43_loadcaller.js＝P5b68）───────────
 * 这里只落**当场事实**（栈上两个字、当前映射下的 phys、名册/影子栈状态），
 * 静态可算的部分（档位 jsr／bridge／bankDrift／noFrame、例程标签）留给裁剪器，
 * 免得同一套静态判定在采集器与裁剪器各写一遍（P5b28 勘正：两套判定会漂）。 */
const PRG=SS.P, PRGM=PRG.length-1;
const p2log=(ph)=>{ const b=ph>>13,o=ph&0x1FFF; return (b&1)?0xA000+o:0x8000+o; };
/* 槽敏感反解（P5b68 勘正）：MMC3 有四个 8K 槽，奇偶快捷式会把 $E000 槽的页错键到 $A000 槽 */
const logNow=(ph)=>{ const pg=ph>>13, off=ph&0x1FFF, pr=ours.mmc3.prg;
  for(let sl=0;sl<4;sl++) if(pr[sl]===pg) return 0x8000+sl*0x2000+off; return -1; };
/* 已证指令边界（同 P5b68：span 内线性反汇编，段末为止）*/
const INSN=new Map(), JSRB=[], CTRLB=[];
for(const r of SS.routines) for(const [lo,hi] of (r.spans||[])){ let a=lo,g=0;
  while(a<hi&&g++<8000){ let d; try{ d=SS.dec(a); }catch(e){ a++; continue; }
    const ln=d.len||1; if(ln<1||ln>4){ a++; continue; }
    if(!INSN.has(a)){ INSN.set(a,ln);
      if(d.mn==="jsr")JSRB.push({ph:a,ln}); else if(d.mn==="rts"||d.mn==="rti")CTRLB.push({ph:a,mn:d.mn,ln}); }
    a+=ln; } }
const jsrRoster=new Map();
for(const e of JSRB) jsrRoster.set(e.ph,{ph:e.ph,ra:(p2log(e.ph)+2)&0xffff,hookable:true,runs:0});
const chanRec=new Map();      // 通道③：ra(logical) → {n,last:{i,f,x}}
const shadow=[];              // 通道④：影子栈（只装 JSR 造的帧）
let rpTaken=0,rpW=0,rpK=0,rpNil=0,chanRuns=0,chanRaSlotHi=0;
let jsrHookOk=0,jsrSkipShell=0,jsrSkipNoFn=0,ctrlHookOk=0,ctrlSkipShell=0,ctrlSkipNoFn=0;
let shPop=0,shPopEmpty=0,shRtiClear=0,rpInstalled=0,rpInstallNoFn=0;
/* 当场取 rp：必须在 orig() 之前（w 行是在 bus.write 里、写指令尚未改栈），返回紧凑字段 */
function rpNow(tag){ const sp=cpu.sp&0xff;
  const ra=(m[0x100+((sp+1)&0xff)]|(m[0x100+((sp+2)&0xff)]<<8))&0xffff;
  const ra1=(m[0x100+((sp+3)&0xff)]|(m[0x100+((sp+4)&0xff)]<<8))&0xffff;
  const phRa=(ra>=0x8002)?cpu.physOf((ra-2)&0xffff):-1;
  const opRa=(phRa>=0)?PRG[phRa&PRGM]&0xff:-1;
  const tgt=(opRa===0x20)?(PRG[(phRa+1)&PRGM]|(PRG[(phRa+2)&PRGM]<<8)):-1;
  const tgtPh=(tgt>=0x8000)?cpu.physOf(tgt):-1;
  const re=(phRa>=0)?jsrRoster.get(phRa):null;
  /* ros：0 名册无此站／1 在册但挂不上钩（shell 入口或非 JSR）／2 可钩带内未跑／3 可钩且已跑 */
  let ros=0;
  if(re) ros=re.hookable?((re.runs>0)?3:2):1;
  else if(phRa>=0&&INSN.has(phRa)) ros=1;
  /* 第 1 层也当场反解（桥帧的真实调用者在第 1 层：JSR 进跳板 ⇒ 人造帧，P5b68 同一口径）*/
  const phRa1=(ra1>=0x8002)?cpu.physOf((ra1-2)&0xffff):-1;
  const opRa1=(phRa1>=0)?PRG[phRa1&PRGM]&0xff:-1;
  const tgt1=(opRa1===0x20)?(PRG[(phRa1+1)&PRGM]|(PRG[(phRa1+2)&PRGM]<<8)):-1;
  const tgtPh1=(tgt1>=0x8000)?cpu.physOf(tgt1):-1;
  const rec=chanRec.get(ra)||null;
  const shT=shadow.length?shadow[shadow.length-1]:-1;
  rpTaken++; if(tag==="w")rpW++; else rpK++; if(shT<0)rpNil++;
  return {sp,ra,ra1,phRa,tgtPh,phRa1,tgtPh1,ros,cN:rec?rec.n:0,cX:rec?rec.last.x:-1,
    sh:shT<0?"n":(shT===ra?"q":"e"),x:cpu.x&0xff}; }
/* 通道③④装钩（走 p97 的 hookAt/install 组合口，与那 15 个钩共用同一条 install 顺序）*/
for(const e of jsrRoster.values()){ const fn=cpu.compiled[e.ph];
  if(typeof fn!=="function"){ e.hookable=false; jsrSkipNoFn++; continue; }
  if(fn.__idioShell){ e.hookable=false; jsrSkipShell++; continue; }   // shell 入口：装钩等于装整条例程
  hookAt(e.ph,(c,orig)=>{ orig(c); chanRuns++; e.runs++;
    const lg=logNow(e.ph), raN=lg>=0?(lg+2)&0xffff:e.ra;   // 记账键＝栈上真返回址，不是奇偶快捷式
    if(raN!==e.ra) chanRaSlotHi++;
    let r=chanRec.get(raN); if(!r){ r={n:0,last:null}; chanRec.set(raN,r); }
    r.n++; r.last={i:seq,f:frame,x:c.x&0xff};
    shadow.push(raN); if(shadow.length>64) shadow.shift(); });
  jsrHookOk++; }
for(const e of CTRLB){ const fn=cpu.compiled[e.ph];
  if(typeof fn!=="function"){ ctrlSkipNoFn++; continue; }
  if(fn.__idioShell){ ctrlSkipShell++; continue; }
  hookAt(e.ph,(c,orig)=>{ orig(c);
    if(e.mn==="rts"){ if(shadow.length){ shadow.pop(); shPop++; } else shPopEmpty++; }
    else { if(shadow.length) shRtiClear++; shadow.length=0; } });   // 中断现场跟不到就承认跟不到
  ctrlHookOk++; }
let notCompiled=[],compileMiss=[];
for(const k of Object.keys(SITE)){ const ok=install(SITE[k]); if(!ok){ compileMiss.push(k+"@"+hex5(SITE[k])); } }
if(compileMiss.length) throw new Error("挂点没进编译产物（口径失效，禁止静默降级）：\n  "+compileMiss.join("\n  "));
/* 通道③④的钩在这里统一 install（址序固定⇒组合顺序确定）：与那 15 个站点钩共用同一个 install()，
 * 同址两处钩子按注册顺序组合（站点钩先注册＝内层），不另开一条挂钩路径 */
{ let ok=0,noFn=0;
  for(const ph of [...jsrRoster.keys(),...CTRLB.map((e)=>e.ph)].sort((a,b)=>a-b)){
    if(installed.has(ph)){ ok++; continue; }        // 与站点钩同址：上面那次 install 已经把两处一起组合
    if(install(ph)) ok++; else noFn++; }
  rpInstalled=ok; rpInstallNoFn=noFn; }
/* ── 主循环 ───────────────────────────────────────────────────────────────── */
for(;frame<budget;frame++){
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
/* ── 汇总 ─────────────────────────────────────────────────────────────────── */
const cnt=(t)=>EV.filter((e)=>e.t===t).length;
const gEv=EV.filter((e)=>e.t==="g"), dEv=EV.filter((e)=>e.t==="d");
/* 门通笔数⇄派发笔数（静态唯一 caller ⇒ 必须恒等）*/
let gatePass=dEv.length===0?0:gEv.filter((e)=>e.pass).length;
/* 每拍每组：7 槽门读 ⇒ 槽号序列必须 0..6 */
let slotCycleBad=0; { let exp=0;
  for(const e of gEv){ if(e.slot!==exp){ slotCycleBad++; exp=e.slot; } exp=(exp+1)%7; } }
/* 内核窗口：T/臂 归属到窗口内的 K；d==0 的窗口必须 0 笔 T */
const kEv=EV.filter((e)=>e.t==="k");
const win={n0:0,n0bad:0,two:0,other:0,armMismatch:0,vecBad:0};
{ const nextI=kEv.map((k,i)=>(i+1<kEv.length?kEv[i+1].i-1:seq));
  kEv.forEach((k,i)=>{ const lo=k.i,hi=nextI[i];
    const Ts=EV.filter((e)=>e.t==="T"&&e.i>lo&&e.i<=hi);
    const As=EV.filter((e)=>e.t==="a"&&e.i>lo&&e.i<=hi);
    if(k.d===0){ win.n0++; if(Ts.length||As.length){ win.n0bad++; } }
    else { if(Ts.length===2) win.two++; else win.other++; }
    if(As.length===1){ const pat={arm0:["x+","y+"],arm1:["x+","y-"],arm2:["x-","y-"],arm3:["x-","y+"]}[As[0].arm];
      const got=Ts.map((e)=>e.ax+e.sg); if(pat&&got.join(",")!==pat.join(",")) win.armMismatch++; }
    else if(k.d>0) win.armMismatch++; }); }
const jEv=EV.filter((e)=>e.t==="j");
win.vecBad=jEv.filter((e)=>!e.vecMatch).length;
const sum={t:"sum",budget,framesRun:frame,ticks:tk+1,
  gateReads:cnt("g"),gatePass,dispatches:dEv.length,tagReads:cnt("r"),jmpi:jEv.length,
  kernels:kEv.length,kD0:kEv.filter((e)=>e.d===0).length,kDpos:kEv.filter((e)=>e.d>0).length,
  arms:{arm0:COUNT.arm0||0,arm1:COUNT.arm1||0,arm2:COUNT.arm2||0,arm3:COUNT.arm3||0},
  T:Object.keys(COUNT).filter((k)=>k.startsWith("T_")).reduce((o,k)=>(o[k.slice(2)]=COUNT[k],o),{}),
  Tev:cnt("T"),slotCycleBad,win,
  wWrites:wN,wNa,wBySlot,
  rpTaken,rpW,rpK,rpNil,chanRuns,chanRaSlotHi,chanRaKeys:chanRec.size,
  rpRoster:{jsrBound:JSRB.length,ctrlBound:CTRLB.length,jsrHookOk,jsrSkipShell,jsrSkipNoFn,
    ctrlHookOk,ctrlSkipShell,ctrlSkipNoFn,installed:rpInstalled,installNoFn:rpInstallNoFn,
    jsrWithRuns:[...jsrRoster.values()].filter((e)=>e.runs>0).length},
  rpShadow:{pop:shPop,popEmpty:shPopEmpty,rtiClear:shRtiClear},
  /* 内核读到的 d ⇄ 同槽最后一笔写（同一条事件序号上的严格先后；无写手＝nowrite 单列） */
  ...(()=>{ const byS=[[],[],[],[],[],[],[]]; let pair=0,bad=0,none=0;
      for(const e of EV){ if(e.t==="w"){ byS[e.slot].push(e); }
        else if(e.t==="k"){ const lo=byS[e.s].filter((q)=>q.i<e.i);
          if(!lo.length){ none++; } else if(lo[lo.length-1].post===e.d){ pair++; } else { bad++; } } }
      return {pairOk:pair,pairBad:bad,pairNone:none}; })(),
  handlersActive:[...new Set(jEv.map((e)=>hex4(e.tgt)))].length,
  handlers:jEv.reduce((o,e)=>{ const h=hex4(e.tgt); o[h]=(o[h]||0)+1; return o; },{}),
  counts:COUNT};
fs.mkdirSync(path.dirname(OUT),{recursive:true});
fs.writeFileSync(OUT,[JSON.stringify({t:"meta",schema:"dd2-dist7-stream/v2",tape:TAPE,srcSha,
  budget,fullFrames:full,sites:Object.keys(SITE).reduce((o,k)=>(o[k]=hex5(SITE[k]),o),{}),
  vecTable:hex4(VTB),vecN:VTN,wRange:[hex4(WLO),hex4(WHI)],
  rpCaliber:"tag43_loadcaller(P5b68)：JSR 址＝ra−2；只统计第 0 层；映射反解当场做；@ph$＝造帧指令自己的 phys",
  rpRosterN:{jsrBound:JSRB.length,ctrlBound:CTRLB.length}}),
  ...EV.map((e)=>JSON.stringify(e)),JSON.stringify(sum)].join("\n")+"\n");
console.log("wrote "+OUT+"  帧="+frame+" 拍="+(tk+1)+" 门读="+sum.gateReads+" 门通="+sum.gatePass
  +" 派发="+sum.dispatches+" 路由读="+sum.tagReads+" 间接跳="+sum.jmpi
  +" 内核="+sum.kernels+"(d0="+sum.kD0+") 臂="+(sum.arms.arm0+sum.arms.arm1+sum.arms.arm2+sum.arms.arm3)
  +" T="+sum.Tev+" 窗内异常="+JSON.stringify(sum.win)+" 槽序异常="+sum.slotCycleBad
  +" 距离写="+sum.wWrites+"(na="+sum.wNa+") 配对 ok/bad/none="+sum.pairOk+"/"+sum.pairBad+"/"+sum.pairNone
  +" rp 取样="+sum.rpTaken+"(w "+sum.rpW+"/k "+sum.rpK+"，影子 nil "+sum.rpNil+")"
  +" JSR 钩="+sum.rpRoster.jsrHookOk+"/"+sum.rpRoster.jsrBound+" 执行登记="+sum.chanRuns+" ra 键="+sum.chanRaKeys);
