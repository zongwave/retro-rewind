"use strict";
/* P5b130 量具：($00d1:$00d0) 16 位相机 X 与 $0653..$065a 表的总线级写/读名册 + range test $A1A3 预测律 + scenestream 派发腿。零规则。
 * 四条腿：
 *  L1 写通道＝bus.write（任意寻址皆可见；RMW 两条总线写天然成对，首条须 pre==post）。写指令反解＝post-PC 回看 1..4：
 *     起点+l==pc 且解出长度==l；解不出＝NA，NA 必须 0。LASTVAL 值链：写前值==上一记录值（boot/poke 只同步不算写）。
 *  L2 读通道＝bus.read（cv!==undefined 取指通道跳过）；发起指令回看同上，abs,X/Y 页跨双读（第二条=幻读，同指令入账）。
 *  L3 range test：入口 ph$0a1a3 现算预测——Y=($19&$0F)<<2，lo/hi 取 ROM 现值（SS.P，erased 视图不可信），
 *     CLC($a1c3) ⇔ lo<=($d1:$d0)<hi；实际出口＝两出口钩先命中者。入口必源自两 JSR 站（ph$0a12b walk／ph$0a200 $A1F9 家族）——
 *     站点钩配对计数。★入口现读 (d1,d0) 与 L1 的 LASTVAL 逐笔相等＝写通道完备性的现场证人（漏记一次写立刻红）。
 *  L4 派发腿：modegate 尾 ph$0a0e1（现读 $0422）→ walk 入口 ph$0a0e8 → $A20F 唯一 JSR；walk 早退＝ph$0a0eb 处 C=1（BCS→RTS）；
 *     到达 E0 ph$0a101 ⇔ 未早退。恒等：entries==hits(0a0eb)==early+hits(0a101)；hits($A20F)==entries；tail 命中且 mode==6 数==entries。
 *     $FF 支 ph$0a156 期望零执行；walk 呼叫的 SEC 出口期望零（⇒$FF 支带内不可达的直接证人）。末次调用帧＝§8.2 读数。
 * 观测边界：tape pokes 直写 ram 不经总线 ⇒ 只同步 LASTVAL 并计数；窗口＝[from,from+frames)。
 * 用法: node tools/p130_d1_writer.js --tape=... [--from=] [--frames=] [--mode=idle] [--p129=<p5b129_s_*.json>] [--mutate=] [--out=]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数（本工具只收 --k=v）："+POS.join(" "));
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const MUT=arg("mutate","");
const MUTS=["none","thr_off1","ignore_hi","predict_flip","value_from_post_only","skip_first_e0","reader_skip_top",
  "rehook_nested"];
if(MUT&&!MUTS.includes(MUT)) throw new Error("未知 --mutate="+MUT);
const WATCH=new Map([[0x00d0,"$00d0"],[0x00d1,"$00d1"]]);
for(let a=0x0653;a<=0x065a;a++)WATCH.set(a,"$"+a.toString(16).padStart(4,"0"));
const H={TAIL:0x0a0e1,JMPF9:0x0a0de,WALK:0x0a0e8,C20F:0x0a20f,EARLY:0x0a0eb,E0:0x0a101,
  J1:0x0a12b,J2:0x0a200,RT:0x0a1a3,CLC:0x0a1c3,SEC:0x0a1c5,T1:0x0a156};
const RT_TBL=0x0a1c7, RT_RTA=0x0a1a3, RT_CLC=0x0a1c3, RT_SEC=0x0a1c5, RT_EXIT_MIN=0x0a1c3, RT_EXIT_MAX=0x0a1c6;
/* 写指令反解表 */
const WOP={0x8d:{mn:"sta",md:"a",len:3},0x8e:{mn:"stx",md:"a",len:3},0x8c:{mn:"sty",md:"a",len:3},
  0x9d:{mn:"sta",md:"aX",len:3,idx:"X"},0x99:{mn:"sta",md:"aY",len:3,idx:"Y"},
  0x9c:{mn:"sty",md:"aX_ud",len:3,idx:"X"},0x9e:{mn:"stx",md:"aX_ud",len:3,idx:"X"},0x9b:{mn:"sts",md:"aY_ud",len:3,idx:"Y"},
  0x85:{mn:"sta",md:"z",len:2},0x86:{mn:"stx",md:"z",len:2},0x84:{mn:"sty",md:"z",len:2},
  0x95:{mn:"sta",md:"zX",len:2,idx:"X"},0x96:{mn:"stx",md:"zX",len:2,idx:"X"},0x94:{mn:"sty",md:"zX",len:2,idx:"X"},
  0x11:{mn:"sta",md:"izY",len:2,idx:"Y"},0x91:{mn:"sta",md:"izY",len:2,idx:"Y"},0x92:{mn:"sta",md:"iz",len:2},
  0x0e:{mn:"asl",md:"a",len:3,rmw:1},0x2e:{mn:"rol",md:"a",len:3,rmw:1},0x4e:{mn:"lsr",md:"a",len:3,rmw:1},
  0x6e:{mn:"ror",md:"a",len:3,rmw:1},0xee:{mn:"inc",md:"a",len:3,rmw:1},0xce:{mn:"dec",md:"a",len:3,rmw:1},
  0x1e:{mn:"asl",md:"aX",len:3,idx:"X",rmw:1},0x3e:{mn:"rol",md:"aX",len:3,idx:"X",rmw:1},
  0x5e:{mn:"lsr",md:"aX",len:3,idx:"X",rmw:1},0x7e:{mn:"ror",md:"aX",len:3,idx:"X",rmw:1},
  0xfe:{mn:"inc",md:"aX",len:3,idx:"X",rmw:1},0xde:{mn:"dec",md:"aX",len:3,idx:"X",rmw:1},
  0x06:{mn:"asl",md:"z",len:2,rmw:1},0x26:{mn:"rol",md:"z",len:2,rmw:1},0x46:{mn:"lsr",md:"z",len:2,rmw:1},
  0x66:{mn:"ror",md:"z",len:2,rmw:1},0xe6:{mn:"inc",md:"z",len:2,rmw:1},0xc6:{mn:"dec",md:"z",len:2,rmw:1},
  0x16:{mn:"asl",md:"zX",len:2,idx:"X",rmw:1},0x36:{mn:"rol",md:"zX",len:2,idx:"X",rmw:1},
  0x56:{mn:"lsr",md:"zX",len:2,idx:"X",rmw:1},0x76:{mn:"ror",md:"zX",len:2,idx:"X",rmw:1},
  0xf6:{mn:"inc",md:"zX",len:2,idx:"X",rmw:1},0xd6:{mn:"dec",md:"zX",len:2,idx:"X",rmw:1}};
/* 读指令表（含读-改-写族的读周期）：addrs 返回 [ea] 或 [ea,phantom] */
const ROP={0xad:"a",0xae:"a",0xac:"a",0x2c:"a",0x2d:"a",0x0d:"a",0x4d:"a",0x6d:"a",0xed:"a",0xcd:"a",
  0xa5:"z",0xa6:"z",0xa4:"z",0x24:"z",0x25:"z",0x05:"z",0x45:"z",0x65:"z",0xe5:"z",0xc5:"z",
  0xbd:"aX",0xb9:"aY",0xbe:"aY",0xbc:"aX",0x3d:"aX",0x39:"aY",0x1d:"aX",0x19:"aY",0x5d:"aX",0x59:"aY",
  0x7d:"aX",0x79:"aY",0xdd:"aX",0xd9:"aY",
  0xb5:"zX",0x35:"zX",0x15:"zX",0x55:"zX",0x75:"zX",0xd5:"zX",0x25:"z",
  /* RMW 读周期 */
  0x0e:"a",0x2e:"a",0x4e:"a",0x6e:"a",0xee:"a",0xce:"a",
  0x1e:"aX",0x3e:"aX",0x5e:"aX",0x7e:"aX",0xfe:"aX",0xde:"aX",
  0x06:"z",0x26:"z",0x46:"z",0x66:"z",0xe6:"z",0xc6:"z",
  0x16:"zX",0x36:"zX",0x56:"zX",0x76:"zX",0xf6:"zX",0xd6:"zX"};
const RMN={0xad:"lda",0xae:"ldx",0xac:"ldy",0x2c:"bit",0x2d:"and",0x0d:"ora",0x4d:"eor",0x6d:"adc",0xed:"sbc",0xcd:"cmp",
  0xa5:"lda",0xa6:"ldx",0xa4:"ldy",0x24:"bit",0x25:"and",0x05:"ora",0x45:"eor",0x65:"adc",0xe5:"sbc",0xc5:"cmp",
  0xbd:"lda",0xb9:"lda",0xbe:"ldx",0xbc:"ldy",0x3d:"and",0x39:"and",0x1d:"ora",0x19:"ora",0x5d:"adc",0x59:"adc",
  0x7d:"adc",0x79:"adc",0xdd:"sbc",0xd9:"sbc",0xb5:"lda",0x35:"and",0x15:"ora",0x55:"adc",0x75:"adc",0xd5:"sbc",
  0x0e:"asl",0x2e:"rol",0x4e:"lsr",0x6e:"ror",0xee:"inc",0xce:"dec",
  0x1e:"asl",0x3e:"rol",0x5e:"lsr",0x7e:"ror",0xfe:"inc",0xde:"dec",
  0x06:"asl",0x26:"rol",0x46:"lsr",0x66:"ror",0xe6:"inc",0xc6:"dec",
  0x16:"asl",0x36:"rol",0x56:"lsr",0x76:"ror",0xf6:"inc",0xd6:"dec"};
function wresolve(ip){const op=SS.P[ip],c=WOP[op];if(!c)return null;
  if(c.md==="a")return{ip,txt:c.mn+" $"+h4(SS.P[ip+1]|(SS.P[ip+2]<<8)).slice(1),rmw:!!c.rmw,len:3,ea:SS.P[ip+1]|(SS.P[ip+2]<<8)};
  if(c.md==="z")return{ip,txt:c.mn+" $"+h2(SS.P[ip+1]),rmw:!!c.rmw,len:2,ea:SS.P[ip+1]};
  if(c.md==="aX"||c.md==="aX_ud"||c.md==="aY"||c.md==="aY_ud"){const b=SS.P[ip+1]|(SS.P[ip+2]<<8);
    const off=(c.idx==="X"?cpu.x:cpu.y)&0xff;
    return{ip,txt:c.mn+" $"+h4(b).slice(1)+","+c.idx,rmw:!!c.rmw,len:3,ea:(b+off)&0xffff};}
  if(c.md==="zX"){const b=SS.P[ip+1],off=cpu.x&0xff;
    return{ip,txt:c.mn+" $"+h2(b)+",X",rmw:!!c.rmw,len:2,ea:(b+off)&0xff};}
  if(c.md==="izY"||c.md==="iz"){const z=SS.P[ip+1];const b=ram[z]|(ram[(z+1)&0xff]<<8);
    const off=c.md==="izY"?(cpu.y&0xff):0;
    return{ip,txt:c.mn+" ($"+h2(z)+")"+(c.md==="izY"?",Y":""),rmw:false,len:2,ea:(b+off)&0xffff};}
  return null;}
function findOp(addr,table,resolver){const ph=cpu.physOf(cpu.pc);if(ph<0)return null;
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const r=resolver(ip);
    if(r&&r.len===l&&r.hit&&r.hit(addr))return Object.assign(r,{l});}
  return null;}
function findWriter(addr){const ph=cpu.physOf(cpu.pc);if(ph<0)return null;
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const r=wresolve(ip);
    if(r&&r.ea===addr&&r.len===l)return Object.assign(r,{l});}
  /* 二级（编译块寄存器可能滞后）：pc 后沿唯一确定的变址写站——不重算 ea，站点唯一才认 */
  const cands=[];
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const op=SS.P[ip],c=WOP[op];
    if(!c||c.len!==l)continue;if(!/aX|aY|zX|izY/.test(c.md))continue;
    cands.push(Object.assign({ip,l,txt:c.mn+" ?("+c.md+")",rmw:!!c.rmw,len:l},{}));}
  if(cands.length===1)return Object.assign(cands[0],{idx:true,ea:addr});
  if(cands.length>1){T("w_amb");dump("w_amb",{addr,hits:cands.map(c=>h5(c.ip)+" "+c.txt)});}
  return null;}
function rresolve(ip){const op=SS.P[ip];const md=ROP[op];const mn=RMN[op];if(!md||!mn)return null;
  const base=SS.P[ip+1]|(SS.P[ip+2]<<8);
  if(md==="a")return{ip,mn,md,len:3,addrs:[SS.P[ip+1]|(SS.P[ip+2]<<8)],txt:mn+" $"+h4(base).slice(1)};
  if(md==="z")return{ip,mn,md,len:2,addrs:[SS.P[ip+1]],txt:mn+" $"+h2(SS.P[ip+1])};
  if(md==="aX"||md==="aY"){const off=(md==="aX"?cpu.x:cpu.y)&0xff;const lo=(base&0xff)+off,ea=(base&0xff00)|lo;
    const a=[ea&0xffff];if(lo>0xff)a.push((ea&0xff00)|(lo&0xff));  // 页跨幻读
    return{ip,mn,md,len:3,addrs:a,txt:mn+" $"+h4(base).slice(1)+","+md[1]};}
  if(md==="a")return{ip,mn,md,len:3,addrs:[base],txt:mn+" $"+h4(base).slice(1)};
  if(md==="zX"){const b=SS.P[ip+1],off=cpu.x&0xff;return{ip,mn,md,len:2,addrs:[(b+off)&0xff],txt:mn+" $"+h2(b)+",X"};}
  return null;}
function wdummy(ip){/* 写指令的哑读（dummy read，真 6502 同有；p104 口径）：abs,X/Y 与 (zp),Y 形写前读目标一次 */
  const op=SS.P[ip],c=WOP[op];if(!c)return null;
  if(!/aX|aY|izY/.test(c.md))return null;
  const r=wresolve(ip);if(!r||r.md==="a")return null;
  return{ip,mn:c.mn,md:"dummy",len:c.len,addrs:[r.ea],txt:r.txt+"（哑读）"};}
function findReader(addr){const ph=cpu.physOf(cpu.pc);if(ph<0)return null;
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const r=rresolve(ip);
    if(r&&r.len===l&&r.addrs.includes(addr))return Object.assign(r,{phantom:r.addrs.length>1&&r.addrs[1]===addr});}
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const r=wdummy(ip);
    if(r&&r.len===l&&r.addrs.includes(addr))return Object.assign(r,{phantom:false,dummy:true});}
  const cands=[];
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const op=SS.P[ip];
    if(ROP[op]&&/aX|aY|zX/.test(ROP[op])&&rresolve(ip).len===l)cands.push({ip,txt:RMN[op]+" ?("+ROP[op]+")",len:l,read:true});
    else{const c=WOP[op];if(c&&/aX|aY|izY/.test(c.md)&&c.len===l)cands.push({ip,txt:c.mn+" ?(dummy)",len:l,dummy:true});}}
  if(cands.length===1){const c=cands[0];return{ip:c.ip,mn:c.txt.split(" ")[0],md:c.dummy?"dummy":"idx",len:c.len,
    addrs:[addr],txt:c.txt+(c.dummy?"（哑读）":""),phantom:false,dummy:!!c.dummy,idx:!c.dummy};}
  if(cands.length>1){T("r_amb");dump("r_amb",{addr,hits:cands.map(c=>h5(c.ip)+" "+c.txt)});}
  return null;}
let ram=null,cpu=null,m=null,CUR=0,boots=0,ACTIVE=false;
const TOT={};const T=k=>{if(ACTIVE)TOT[k]=(TOT[k]||0)+1;};
const HIST={};const bump=(g,k)=>{if(!ACTIVE)return;const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const histSorted=(g,n)=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>o[b]-o[a]||a.localeCompare(b)).slice(0,n||16).reduce((mm,k)=>(mm[k]=o[k],mm),{});};
const DQ={},DUMPS=[],dump=(why,o)=>{if(!ACTIVE)return;DQ[why]=(DQ[why]||0)+1;if(DQ[why]<=6)DUMPS.push(Object.assign({why,f:CUR,boot:boots,dq:DQ[why]},o));};
const LASTVAL=new Map(); const SITE={}; const WROWS=[]; const RCAP=400;
const RSITE={}; const RROWS=[]; let rseq=0,WRN=0,RNA=0,WNA=0,POKE_SYNC=0;
const RMWST=new Map();
function rmwPair(addr,r,pre,post){if(!r||!r.rmw){if(RMWST.has(addr))RMWST.delete(addr);return;}
  const st=RMWST.get(addr);if(!st){RMWST.set(addr,{wb_same:pre===post,ip:r.ip});return;}
  RMWST.delete(addr);
  if(!st.wb_same){T("rmw_wb_not_same");dump("rmw_wb_not_same",{site:r.ip,pre:h2(pre),post:h2(post)});}}
function noteWrite(addr,post,pre,r){
  if(!ACTIVE){LASTVAL.set(addr,post);return;}
  if(MUT==="value_from_post_only")pre=post;
  WRN++;
  const row={i:WRN,f:CUR,boot:boots,cell:WATCH.get(addr),pre:h2(pre),post:h2(post),same:pre===post,
    rmw:r?!!r.rmw:null,idx:r?!!r.idx:null,ip:r?h5(r.ip):null,txt:r?r.txt:null,rout:r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,
    pc:h4(cpu.pc),x:h2(cpu.x),y:h2(cpu.y),a:h2(cpu.a)};
  if(WROWS.length<RCAP)WROWS.push(row);
  bump("w_post_"+row.cell,h2(post));
  if(!r){WNA++;T("w_na");dump("w_na",row);}
  else{const k=h5(r.ip)+" "+r.txt;const s=SITE[k]||(SITE[k]={site:k,rout:row.rout,cell:row.cell,n:0,same:0,vals:{}});
    s.n++;if(pre===post)s.same++;s.vals[h2(post)]=(s.vals[h2(post)]||0)+1;}
  rmwPair(addr,r,pre,post);
  const prev=LASTVAL.has(addr)?LASTVAL.get(addr):null;
  if(prev!==null&&pre!==prev){T("w_pre_ne_lastval");dump("w_pre_ne_lastval",{cell:row.cell,pre:h2(pre),lastval:h2(prev),post:h2(post)});}
  LASTVAL.set(addr,post);}
/* 外通道：phys 表覆盖不到的 pc（//e monitor/reset 区 $fd7d 开机扫读 $065x 一族）——按 pc 白名单入账，
 * 白名单外解不出＝NA。游戏代码全在 phys 覆盖的 bank 里，所以这条不会掩护游戏侧漏配。 */
const EXT_PC=new Map([[0xfd7d,"//e reset 扫读（非游戏码）"]]);
function noteRead(addr,val){
  if(!ACTIVE)return; rseq++;
  /* 目标＝六带内真有数据的读者站 ph$1b5bb（scene_mode6_service 的 LDA $0653,X，L06 n=1452）；
     注意：ph$1b127（attract gate）六带零读者——拿它做突变必然空转，已换。 */
  if(MUT==="reader_skip_top"){const ph0=cpu.physOf(cpu.pc);for(let l=1;l<=4;l++){if(ph0-l===0x1b5bb){return;}}}
  const pc0=cpu.pc&0xffff;
  if(EXT_PC.has(pc0)){T("r_ext");bump("r_ext_pc",h4(pc0));bump("r_ext_cell",WATCH.get(addr));
    if(RROWS.length<RCAP)RROWS.push({i:rseq,f:CUR,cell:WATCH.get(addr),val:h2(val),ext:h4(pc0)+":"+EXT_PC.get(pc0)});
    return;}
  const r=findReader(addr);
  const row={i:rseq,f:CUR,cell:WATCH.get(addr),val:h2(val),ip:r?h5(r.ip):null,txt:r?r.txt:null,
    phantom:r?!!r.phantom:null,rout:r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,pc:h4(cpu.pc),x:h2(cpu.x),y:h2(cpu.y)};
  if(RROWS.length<RCAP)RROWS.push(row);
  if(!r){RNA++;T("r_na");
    const phn=cpu.physOf(cpu.pc);
    dump("r_na",Object.assign(row,{phn:phn<0?"ram":h5(phn),
      ctx:phn>=0?Array.from({length:8},(_,i)=>SS.P[phn-4+i]===undefined?"--":h2(SS.P[phn-4+i])):null}));}
  else{const role=r.dummy?"dummy":(r.phantom?"phantom":"data");
    const k=h5(r.ip)+" "+r.txt;const s=RSITE[k]||(RSITE[k]={site:k,rout:row.rout,n:0,dummy:0,phantom:0,vals:{}});
    s.n++;if(role==="dummy")s.dummy++;if(role==="phantom")s.phantom++;s.vals[h2(val)]=(s.vals[h2(val)]||0)+1;
    bump("r_role",role);if(r.idx)bump("r_role","idx");}
  bump("r_cell_"+row.cell,"1");}
/* range test / 派发腿状态 */
let lastJSR=null,pendingRT=null,rtSeq=0;const RTROWS=[];const RTCAP=600;
const RT_OUT={};let lastE0Skip=false,e0SkipDone=false;
let lastWalkEntryF=null,lastRTF=null,lastE0F=null;
function predictC(d16,y19){
  const Y=(y19&0x0f)<<2;
  let tb=RT_TBL+(MUT==="thr_off1"?1:0);
  const lo=SS.P[tb+Y]|(SS.P[tb+Y+1]<<8),hi=SS.P[tb+Y+2]|(SS.P[tb+Y+3]<<8);
  const below=d16<lo,above=d16>=hi;
  const out=MUT==="ignore_hi"?below:below||above;
  return{Y,lo,hi,below,above,sec:MUT==="predict_flip"?!out:out};}
/* P5b132 勘正（P5b131 §④B 同形缺陷）：cpu.compiled 是 require(DD2_PRG_GEN) 跨 Machine 共享表，
 * 原实现每次 boot() 把上一轮的钩当原件再包一层 ⇒ 编译表钩计数随带内复位次数虚增。
 * 修法＝原件只记一份（模块作用域）；重装＝在原件上重包；发现第三方叠层记 hook_nested。 */
const CO_ORIG=new Map(),CO_OWN=new Map(),DEPTH=new Map();
function inst(ph,k,fn){const cur=cpu.compiled[ph];
  if(typeof cur!=="function") throw new Error("编译表里没有 ph$"+ph.toString(16)+"（钩 "+k+" 装不上）");
  if(CO_ORIG.has(ph)){ if(cur!==CO_ORIG.get(ph)&&cur!==CO_OWN.get(ph)) TOT.hook_nested=(TOT.hook_nested||0)+1; }
  else CO_ORIG.set(ph,cur);
  // base 一律取"共享原件"，绝不取格上现在坐着的那个（那可能就是上一轮我自己装的钩＝P5b131 缺陷本体）。
  // 突变 rehook_nested＝故意退回旧写法（在格上现值上再包一层），用来给 I0b 验牙。
  const base=(MUT==="rehook_nested")?cur:CO_ORIG.get(ph);
  const w=(c)=>{fn();return base(c);};
  // 深度＝base 的深度+1。正确钩法下 base 恒为原件 ⇒ 深度恒 1；旧缺陷下第 n 次 boot 深度＝n。
  w.__dd2depth=(base.__dd2depth||0)+1;
  DEPTH.set(ph,Math.max(DEPTH.get(ph)||0,w.__dd2depth));
  CO_OWN.set(ph,w);cpu.compiled[ph]=w;}
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem;cpu=m.cpu;boots++;RMWST.clear();
  for(const a of WATCH.keys()){LASTVAL.set(a,ram[a]&0xff);}
  const owr=m.bus.write.bind(m.bus);
  m.bus.write=function(addr,value){const v=value&0xff;
    if(WATCH.has(addr)){const pre=ram[addr]&0xff;noteWrite(addr,v,pre,findWriter(addr));}
    return owr(addr,value);};
  const orr=m.bus.read.bind(m.bus);
  m.bus.read=function(addr,cv){const v=orr(addr,cv);
    if(WATCH.has(addr)&&cv===undefined)noteRead(addr,v&0xff);
    return v;};
  inst(H.TAIL,"TAIL",()=>{if(!ACTIVE)return;T("tail_hits");
    const mode=ram[0x422]&0xff;bump("tail_mode",h2(mode));
    if(mode===6)T("tail_pass_mode6");});
  inst(H.JMPF9,"JMPF9",()=>{if(!ACTIVE)return;T("jmp_a1f9");});
  inst(H.WALK,"WALK",()=>{if(!ACTIVE)return;T("walk_entries");lastWalkEntryF=CUR;
    const d1=ram[0xd1]&0xff;bump("walk_entry_d1","d1"+(d1?"!=0":"=0"));});
  inst(H.C20F,"C20F",()=>{if(!ACTIVE)return;T("jsr_a20f_hits");});
  inst(H.EARLY,"EARLY",()=>{if(!ACTIVE)return;T("early_seen");
    if(cpu.status&1){T("early_c1_rts");}else T("early_c0_cont");});
  inst(H.E0,"E0",()=>{if(!ACTIVE)return;
    if(MUT==="skip_first_e0"&&!e0SkipDone){e0SkipDone=true;lastE0Skip=true;return;}
    T("e0_hits");lastE0F=CUR;
    const hdr=ram[0x29]|(ram[0x2a]<<8),d1=ram[0xd1]&0xff,mode=ram[0x422]&0xff;
    bump("e0_hdr",h4(hdr));bump("e0_d1","d1"+(d1?"!=0":"=0"));bump("e0_mode",h2(mode));});
  inst(H.J1,"J1",()=>{if(!ACTIVE)return;T("jsr_rta_walk");lastJSR="ph$0a12b";});
  inst(H.J2,"J2",()=>{if(!ACTIVE)return;T("jsr_rta_a1f9");lastJSR="ph$0a200";});
  inst(H.RT,"RT",()=>{if(!ACTIVE)return;
    if(pendingRT){T("rt_reentry_open");dump("rt_reentry_open",{prev:pendingRT.seq});}
    const y19=ram[0x19]&0xff,d0=ram[0xd0]&0xff,d1=ram[0xd1]&0xff,d16=(d1<<8)|d0;
    const p=predictC(d16,y19);
    const lv0=LASTVAL.get(0x00d0),lv1=LASTVAL.get(0x00d1);
    if(d0!==lv0||d1!==lv1){T("rt_lastval_cross_mismatch");dump("rt_lastval_cross_mismatch",{ram:[h2(d1),h2(d0)],lastval:[h2(lv1),h2(lv0)]});}
    else T("rt_lastval_cross_ok");
    pendingRT={seq:++rtSeq,f:CUR,caller:lastJSR,y19,d16,lo:p.lo,hi:p.hi,predSec:p.sec,below:p.below,above:p.above};
    lastRTF=CUR;});
  const exitHook=(which)=>()=>{if(!ACTIVE)return;
    const p=pendingRT;
    if(!p){T("exit_without_entry_"+which);dump("exit_without_entry_"+which,{});return;}
    if(cpu.pc!==((which==="clc")?RT_CLC:RT_SEC)){T("exit_pc_unexpected");dump("exit_pc_unexpected",{which,pc:h4(cpu.pc)});}
    pendingRT=null;
    const actSec=(which==="sec");
    const okSec=(p.predSec===actSec);
    const key=p.caller+"|"+(actSec?(p.below?"out_below":"out_above_or_eq"):"in");
    RT_OUT[key]=(RT_OUT[key]||0)+1;
    bump("rt_outcome",key);
    if(!okSec){T("rt_pred_mismatch");dump("rt_pred_mismatch",Object.assign({actSec},p));}else T("rt_pred_ok");
    if(RTROWS.length<RTCAP)RTROWS.push({i:p.seq,f:p.f,caller:p.caller,y19:h2(p.y19),d16:"$"+p.d16.toString(16),
      lo:"$"+p.lo.toString(16),hi:"$"+p.hi.toString(16),predSec:p.predSec,actSec,outcome:key.split("|")[1]});
    if(p.caller==="ph$0a12b"&&actSec)T("walk_call_sec");};
  inst(H.CLC,"CLC",exitHook("clc"));
  inst(H.SEC,"SEC",exitHook("sec"));
  inst(H.T1,"T1",()=>{if(!ACTIVE)return;T("t1_ff_leg");dump("t1_ff_leg",{f:CUR});});
}
const resolveTape=t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)])if(fs.existsSync(c))return path.resolve(c);
  throw new Error("找不到 tape："+t);};
const TAPEP=resolveTape(arg("tape","tapes/tape_play1.json"));
const srcSha=crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex");
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const from=parseInt(arg("from","0"),10),frames=parseInt(arg("frames","6000"),10);
boot();
for(let f=0;f<from+frames;f++){CUR=f;
  if(RESETS.has(f)){if(ACTIVE)T("boots_in_window");boot();T("boots_all");}
  if(f===from)ACTIVE=true;
  m.setButtons(1,(f>=from&&arg("mode","passthrough")==="idle")?0:(FR[f]|0));
  m.frame();
  const pk=POKES.has(f)?POKES.get(f):null;
  if(pk)for(const w of pk){ram[w[0]]=w[1];
    if(WATCH.has(w[0])){LASTVAL.set(w[0],ram[w[0]]&0xff);POKE_SYNC++;T("poke_touch_watch");}}}
for(const[a,st]of RMWST){T("rmw_pair_unterminated");dump("rmw_pair_unterminated",{site:st.ip});}
/* join p129 */
let join=null;
if(arg("p129")){const j=JSON.parse(fs.readFileSync(arg("p129"),"utf8"));
  const bad=[];
  const t=(k)=>j.totals&&j.totals[k]||0;
  if(t("calls")!==(TOT.e0_hits||0))bad.push({k:"calls",p129:t("calls"),ours:TOT.e0_hits||0});
  for(const g of["call_hdr","call_d1","call_mode"]){
    const ours=HIST[g.replace("call_","e0_")]||{},theirs=j.hist&&j.hist[g]||{};
    const keys=new Set([...Object.keys(ours),...Object.keys(theirs)]);
    for(const k of keys)if((ours[k]||0)!==(theirs[k]||0))bad.push({k:g+":"+k,p129:theirs[k]||0,ours:ours[k]||0});}
  join={theirsCalls:t("calls"),oursE0:TOT.e0_hits||0,bad};}
/* 恒等式 */
const n=k=>TOT[k]||0;const FAIL=[];const chk=(id,ok,d)=>{if(!ok)FAIL.push({id,d:d||{}});};
const siteSum=Object.values(SITE).reduce((a,s)=>a+s.n,0);
chk("I0_hook_nested",(TOT.hook_nested||0)===0,{nested:TOT.hook_nested||0});
chk("I0b_hook_depth",[...DEPTH.values()].every(d=>d===1),{depth:[...DEPTH].map(([ph,d])=>["ph$"+ph.toString(16),d])});
chk("I1_w_site_sum",siteSum+WNA===WRN,{siteSum,na:WNA,rows:WRN});
chk("I2_w_no_na",WNA===0,{WNA});
chk("I3_w_pre_chain",n("w_pre_ne_lastval")===0,{bad:n("w_pre_ne_lastval")});
chk("I4_rmw_pair",n("rmw_wb_not_same")+n("rmw_pair_unterminated")===0,{ns:n("rmw_wb_not_same"),un:n("rmw_pair_unterminated")});
chk("I5_r_no_na",RNA===0,{RNA});
const rExt=n("r_ext");
const rSiteSum=Object.values(RSITE).reduce((a,s)=>a+s.n,0);
chk("I6_r_site_sum",rSiteSum+RNA+rExt===rseq,{rSiteSum,rExt,rseq});
chk("I7a_entries_eq_early",n("walk_entries")===n("early_seen"),{e:n("walk_entries"),early:n("early_seen")});
chk("I7b_early_split",n("early_seen")===n("early_c1_rts")+n("early_c0_cont"),{early:n("early_seen"),c1:n("early_c1_rts"),c0:n("early_c0_cont")});
chk("I7c_cont_eq_e0",n("early_c0_cont")===n("e0_hits"),{c0:n("early_c0_cont"),e0:n("e0_hits")});
chk("I7d_a20f_pair",n("walk_entries")===n("jsr_a20f_hits"),{entries:n("walk_entries"),a20f:n("jsr_a20f_hits")});
chk("I8_tail_modegate",n("tail_pass_mode6")===n("walk_entries"),{tail6:n("tail_pass_mode6"),entries:n("walk_entries")});
chk("I9_rt_entry_parity",rtSeq===n("rt_pred_ok")+n("rt_pred_mismatch")+n("exit_without_entry_clc")+n("exit_without_entry_sec")&&pendingRT===null,{rt:rtSeq,mismatch:n("rt_pred_mismatch")});
chk("I10_rt_jsr_pair",rtSeq===n("jsr_rta_walk")+n("jsr_rta_a1f9"),{rt:rtSeq,j1:n("jsr_rta_walk"),j2:n("jsr_rta_a1f9")});
chk("I11_rt_lastval_cross",n("rt_lastval_cross_mismatch")===0&&rtSeq===n("rt_lastval_cross_ok"),{bad:n("rt_lastval_cross_mismatch"),rt:rtSeq});
chk("I12_t1_zero",n("t1_ff_leg")===0,{t1:n("t1_ff_leg")});
chk("I13_walk_sec_zero",n("walk_call_sec")===0,{walkSec:n("walk_call_sec")});
chk("I16_pred_zero",n("rt_pred_mismatch")===0,{mismatch:n("rt_pred_mismatch")});
chk("I15_amb_zero",n("w_amb")+n("r_amb")===0,{w:n("w_amb"),r:n("r_amb")});
chk("I14_join",join===null||join.bad.length===0,{join:join&&join.bad});
const OUT={schema:"dd2-p130-d1-writer/v1",mutate:MUT||null,tape:path.basename(TAPEP),srcSha,
  from,frames,window:[from,from+frames],mode:arg("mode","passthrough"),boots,
  pokeSync:POKE_SYNC,watch:[...WATCH.values()],totals:TOT,
  sites:Object.values(SITE).sort((a,b)=>b.n-a.n),wrows:WROWS,
  rsites:Object.values(RSITE).sort((a,b)=>b.n-a.n),rrows:RROWS,
  rt:{entries:rtSeq,outcomes:RT_OUT,rows:RTROWS,lastWalkEntryF,lastRTF,lastE0F},
  join,hist:{w_post:Object.fromEntries([...WATCH.values()].map(c=>[c,histSorted("w_post_"+c)])),
    r_cell:Object.fromEntries([...WATCH.values()].map(c=>[c,histSorted("r_cell_"+c)])),
    tail_mode:histSorted("tail_mode"),e0_hdr:histSorted("e0_hdr"),e0_d1:histSorted("e0_d1"),
    e0_mode:histSorted("e0_mode"),walk_entry_d1:histSorted("walk_entry_d1"),rt_outcome:histSorted("rt_outcome")},
  identities_fail:FAIL,dumps:DUMPS};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tape:OUT.tape,window:OUT.window,writes:WRN,wNa:WNA,reads:rseq,rNa:RNA,
  walkE:n("walk_entries"),early:n("early_c1_rts"),e0:n("e0_hits"),rt:rtSeq,t1:n("t1_ff_leg"),
  rtOut:RT_OUT,lastWalk:lastWalkEntryF,lastRT:lastRTF,lastE0:lastE0F,
  join:join?join.bad.length:null,fail:FAIL.map(f=>f.id)},null,1));
