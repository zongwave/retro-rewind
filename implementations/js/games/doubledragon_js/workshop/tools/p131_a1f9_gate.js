"use strict";
/* P5b131 量具：$0435 闸门（modegate 头→$A1F9 家族）总线级取证。零规则。
 * 腿：
 *  L1 闸门：钩 ph$0a0d7 现读 $0435 值普查＋gate_val_zero；钩 JMP ph$0a0de（期望 0）；钩尾 ph$0a0e1 计数。
 *     恒等 I2：tail_hits == gate_lda - jmp_a1f9（尾唯一入边＝闸门 BNE 落穿；静态字面 0 边由 p131_static 钉），
 *     边界容差见 I2 注释；口径两条勘正见 inst() 头注 A/B。
 *  L2 家族：钩入口 ph$0a1f9（期望 0）＋其 JSR $A1A3 ph$0a200（期望 0）＋BCC ph$0a1fe。
 *  L3 共享尾 $A20F：入口钩＋来路分桩（JSR ph$0a0e8 置 via=jsr；家族 BCC 置 via=fam）：
 *     恒等 I4：visits == via_jsr ＋ via_fam 且 via_other==0。
 *  L4 $0435 总线通道：bus.write 站点归属（写指令反解同 p130 口径）＋bus.read 读者名册 ⊆ 静态 12 站（I7）。
 *     恒等 I5/I6：写站求和==写笔数、NA=0。LASTVAL 值链同 p130。
 * 观测边界：tape pokes 直写 ram 不经总线 ⇒ 只同步 LASTVAL；EXT_PC 白名单＝//e monitor $fd7d。
 * 用法: node tools/p131_a1f9_gate.js --tape=... [--from=] [--frames=] [--mode=idle] [--mutate=] [--out=]
 */
const fs=require("fs"),path=require("path"),crypto=require("crypto");
const WS=path.join(__dirname,"..");
const SS=require("./selector_static.js");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const MODS=require(path.join(WS,"../idiom/index.js"));
const GEN=path.join(WS,"game/gen/dd2.prg.gen.js");
const readRom=require(path.join(WS,"tools/rom_image.js")).readRom;
const arg=(k,d)=>{const a=process.argv.find(s=>s.startsWith("--"+k+"="));return a?a.slice(k.length+3):d;};
const POS=process.argv.slice(2).filter(a=>!a.startsWith("--"));
if(POS.length) throw new Error("未识别的位置参数（本工具只收 --k=v）："+POS.join(" "));
const MUT=arg("mutate","");
const MUTS=["none","force_0435_zero","a20f_via_double","w0435_unhook_first","gate_zero_blind",
  "aperture_shell","rdummy_off","rroster_narrow","rstrict_off","hook_double_tail","amb_forget"];
if(MUT&&!MUTS.includes(MUT)) throw new Error("未知 --mutate="+MUT);
const h2=n=>(n&0xff).toString(16).padStart(2,"0");
const h4=n=>"$"+(n&0xffff).toString(16).padStart(4,"0");
const h5=n=>"ph$"+n.toString(16).padStart(5,"0");
const WATCH=new Map([[0x0435,"$0435"]]);
const H={GATE:0x0a0d7,JMPF9:0x0a0de,TAIL:0x0a0e1,JSRW:0x0a0e8,FAM:0x0a1f9,FAMJSR:0x0a200,FAMBCS:0x0a1fe,A20F:0x0a20f};
const STATIC_R=new Set([// rroster_narrow：拔掉一个 lda 站（$0a9aa bar_value_emit_scaled，advL4 带 11965 笔＝闸门外最大读者），I11 必须转红＝名册腿有牙
  ...(MUT==="rroster_narrow"?[]:[0x0a9aa]),0x0a0d7,0x13517,0x193b9,0x1abe8,0x1baac,0x1bb5b,0x1bbbf,0x1bc3f,0x1bda8,0x1f50d,0x1f56f,
  0x194d5,0x1958a,0x1ac22,0x1b1f2,0x1f456,  /* ldy abs */
  0x18267,0x1829e,0x182b5,0x1f2c4,0x1f4ae,0x1f4c7]);  /* ldx abs */
const WOP={0x8d:{mn:"sta",md:"a",len:3},0x8e:{mn:"stx",md:"a",len:3},0x8c:{mn:"sty",md:"a",len:3},
  0x9d:{mn:"sta",md:"aX",len:3,idx:"X"},0x99:{mn:"sta",md:"aY",len:3,idx:"Y"},
  0x85:{mn:"sta",md:"z",len:2},0x86:{mn:"stx",md:"z",len:2},0x84:{mn:"sty",md:"z",len:2},
  0x95:{mn:"sta",md:"zX",len:2,idx:"X"},0x96:{mn:"stx",md:"zX",len:2,idx:"X"},0x94:{mn:"sty",md:"zX",len:2,idx:"X"},
  0x91:{mn:"sta",md:"izY",len:2,idx:"Y"},0x92:{mn:"sta",md:"iz",len:2},
  0xee:{mn:"inc",md:"a",len:3,rmw:1},0xce:{mn:"dec",md:"a",len:3,rmw:1},
  0xe6:{mn:"inc",md:"z",len:2,rmw:1},0xc6:{mn:"dec",md:"z",len:2,rmw:1},
  0xf6:{mn:"inc",md:"zX",len:2,idx:"X",rmw:1},0xd6:{mn:"dec",md:"zX",len:2,idx:"X",rmw:1}};
const ROP={0xad:"a",0xae:"a",0xac:"a",0x2c:"a",0x2d:"a",0x0d:"a",0x4d:"a",0x6d:"a",0xed:"a",0xcd:"a",0xec:"a",0xcc:"a",
  0xa5:"z",0xa6:"z",0xa4:"z",0x24:"z",0x25:"z",0x05:"z",0x45:"z",0x65:"z",0xe5:"z",0xc5:"z",0xe4:"z",0xc4:"z",
  0xbd:"aX",0xbc:"aX",0xbe:"aX",0x3d:"aX",0x1d:"aX",0x5d:"aX",0x7d:"aX",0xdd:"aX",0xdc:"aX",0xfc:"aX",0x3c:"aX",
  0xb9:"aY",0x39:"aY",0x19:"aY",0x59:"aY",0x79:"aY",0xd9:"aY",0xf9:"aY",
  0xb5:"zX",0x35:"zX",0x15:"zX",0x55:"zX",0x75:"zX",0xd5:"zX",0xf5:"zX",0x25:"z",
  /* RMW 读周期 */
  0x0e:"a",0x2e:"a",0x4e:"a",0x6e:"a",0xee:"a",0xce:"a",0xec:"a",0xcc:"a",
  0x1e:"aX",0x3e:"aX",0x5e:"aX",0x7e:"aX",0xfe:"aX",0xde:"aX",
  0x06:"z",0x26:"z",0x46:"z",0x66:"z",0xe6:"z",0xc6:"z",
  0x16:"zX",0x36:"zX",0x56:"zX",0x76:"zX",0xf6:"zX",0xd6:"zX",
  /* 间接变址读（EA 由 RAM 指针＋Y/X 现算）＝dyn 类：静态字面名册枚举不到，单列 */
  0xb1:"izY",0x11:"izY",0x21:"izX",0x31:"izX",0x41:"izX",0x51:"izX",0x61:"izX",0x71:"izX",
  0xc1:"izX",0xd1:"izX",0xe1:"izX",0xf1:"izX",0xa1:"izX",0x01:"izX"};
const RMN={0xad:"lda",0xae:"ldx",0xac:"ldy",0x2c:"bit",0x2d:"and",0x0d:"ora",0x4d:"eor",0x6d:"adc",0xed:"sbc",0xcd:"cmp",0xec:"cpx",0xcc:"cpy",
  0xa5:"lda",0xa6:"ldx",0xa4:"ldy",0x24:"bit",0x25:"and",0x05:"ora",0x45:"eor",0x65:"adc",0xe5:"sbc",0xc5:"cmp",0xe4:"cpx",0xc4:"cpy",
  0xbd:"lda",0xbc:"ldy",0xbe:"ldx",0x3d:"and",0x1d:"ora",0x5d:"adc",0x7d:"eor",0xdd:"sbc",0xdc:"cmp",0xfc:"cpx",0x3c:"bit",
  0xb9:"lda",0x39:"and",0x19:"ora",0x59:"adc",0x79:"eor",0xd9:"cmp",0xf9:"sbc",
  0xb5:"lda",0x35:"and",0x15:"ora",0x55:"adc",0x75:"eor",0xd5:"sbc",0xf5:"sbc",
  0x0e:"asl",0x2e:"rol",0x4e:"lsr",0x6e:"ror",0xee:"inc",0xce:"dec",
  0x1e:"asl",0x3e:"rol",0x5e:"lsr",0x7e:"ror",0xfe:"inc",0xde:"dec",
  0x06:"asl",0x26:"rol",0x46:"lsr",0x66:"ror",0xe6:"inc",0xc6:"dec",
  0x16:"asl",0x36:"rol",0x56:"lsr",0x76:"ror",0xf6:"inc",0xd6:"dec",
  0xb1:"lda",0x11:"ora",0x21:"and",0x31:"and",0x41:"eor",0x51:"adc",0x61:"adc",0x71:"eor",
  0xc1:"cmp",0xd1:"cmp",0xe1:"sbc",0xf1:"sbc",0xa1:"lda",0x01:"ora"};
function wresolve(ip){const op=SS.P[ip],c=WOP[op];if(!c)return null;
  if(c.md==="a")return{ip,txt:c.mn+" $"+h4(SS.P[ip+1]|(SS.P[ip+2]<<8)).slice(1),rmw:!!c.rmw,len:3,ea:SS.P[ip+1]|(SS.P[ip+2]<<8)};
  if(c.md==="z")return{ip,txt:c.mn+" $"+h2(SS.P[ip+1]),rmw:!!c.rmw,len:2,ea:SS.P[ip+1]};
  if(c.md==="aX"||c.md==="aY"){const b=SS.P[ip+1]|(SS.P[ip+2]<<8);
    const off=(c.idx==="X"?cpu.x:cpu.y)&0xff;
    return{ip,txt:c.mn+" $"+h4(b).slice(1)+","+c.idx,rmw:!!c.rmw,len:3,ea:(b+off)&0xffff};}
  if(c.md==="zX"){const b=SS.P[ip+1],off=cpu.x&0xff;
    return{ip,txt:c.mn+" $"+h2(b)+",X",rmw:!!c.rmw,len:2,ea:(b+off)&0xff};}
  if(c.md==="izY"||c.md==="iz"){const z=SS.P[ip+1];const b=ram[z]|(ram[(z+1)&0xff]<<8);
    const off=c.md==="izY"?(cpu.y&0xff):0;
    return{ip,txt:c.mn+" ($"+h2(z)+")"+(c.md==="izY"?",Y":""),rmw:false,len:2,ea:(b+off)&0xffff};}
  return null;}
function findWriter(addr){const ph=cpu.physOf(cpu.pc);if(ph<0)return null;
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const r=wresolve(ip);
    if(r&&r.ea===addr&&r.len===l)return Object.assign(r,{l});}
  const cands=[];
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const op=SS.P[ip],c=WOP[op];
    if(!c||c.len!==l)continue;if(!/aX|aY|zX|izY/.test(c.md))continue;cands.push({ip,l,txt:c.mn+" ?("+c.md+")"});}
  if(cands.length===1)return{ip:cands[0].ip,l:cands[0].l,txt:cands[0].txt,idx:true,ea:addr};
  if(cands.length>1){T("w_amb");dump("w_amb",{addr,hits:cands.map(c=>h5(c.ip)+" "+c.txt)});}
  return null;}
function rresolve(ip){const op=SS.P[ip];const md=ROP[op];const mn=RMN[op];if(!md||!mn)return null;
  const base=SS.P[ip+1]|(SS.P[ip+2]<<8);
  if(md==="a")return{ip,len:3,addrs:[base],txt:mn+" $"+h4(base).slice(1)};
  if(md==="z")return{ip,len:2,addrs:[SS.P[ip+1]],txt:mn+" $"+h2(SS.P[ip+1])};
  if(md==="aX"||md==="aY"){const off=(md==="aX"?cpu.x:cpu.y)&0xff;const lo=(base&0xff)+off,ea=(base&0xff00)|lo;
    const a=[ea&0xffff];if(lo>0xff)a.push((ea&0xff00)|(lo&0xff));  // 页跨幻读（真 6502 先读未跨界地址）
    return{ip,len:3,addrs:a,txt:mn+" $"+h4(base).slice(1)+","+md[1],phantom:a.length>1};}
  if(md==="zX"){const b=SS.P[ip+1],off=cpu.x&0xff;return{ip,len:2,addrs:[(b+off)&0xff],txt:mn+" $"+h2(b)+",X"};}
  if(md==="izY"||md==="izX"){const z=(SS.P[ip+1]+(md==="izX"?(cpu.x&0xff):0))&0xff;
    const base=ram[z]|(ram[(z+1)&0xff]<<8);const off=cpu.y&0xff;const lo=(base&0xff)+off,ea=(base&0xff00)|lo;
    const a=[ea&0xffff];if(lo>0xff)a.push((base&0xff00)|(lo&0xff));  // 间接页跨也先读未跨界地址
    return{ip,len:2,addrs:a,dyn:true,txt:mn+" ($"+h2(SS.P[ip+1])+")"+(md==="izX"?",X":"")+",Y"};}
  return null;}
function wdummy(ip){/* 写指令的哑读（dummy read，真 6502 写前先读一次；p130/p104 口径）。
  * 页跨时先读的是**未跨界地址**（(base&ff00)|((base_lo+off)&ff)），真写落在下一页——
  * 所以哑读地址必须按页跨规则给两个候选，不能只报 r.ea（本批 v3 实跑：只报 r.ea 时
  * play1/fuzz 的 sta $04b1,X 哑读全部落到二级候选，两候选并存 ⇒ r_amb 4060 笔）。*/
  const op=SS.P[ip],c=WOP[op];if(!c)return null;
  if(!/aX|aY|izY/.test(c.md))return null;
  const r=wresolve(ip);if(!r)return null;
  let addrs=[r.ea];
  if(c.md==="aX"||c.md==="aY"){const base=SS.P[ip+1]|(SS.P[ip+2]<<8);
    const off=(c.idx==="X"?cpu.x:cpu.y)&0xff;const lo=(base&0xff)+off;
    if(lo>0xff)addrs=[(base&0xff00)|lo,(base&0xff00)|(lo&0xff)];}
  else if(c.md==="izY"){const z=SS.P[ip+1];const base=ram[z]|(ram[(z+1)&0xff]<<8);
    const lo=(base&0xff)+(cpu.y&0xff);if(lo>0xff)addrs=[(base&0xff00)|lo,(base&0xff00)|(lo&0xff)];}
  return{ip,len:c.len,addrs,dummy:true,txt:c.mn+" $"+h4(r.ea).slice(1)+(c.idx?","+c.idx:"")+"（哑读）"};}
function findReader(addr){const ph=cpu.physOf(cpu.pc);if(ph<0)return null;
  if(MUT!=="rstrict_off")
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const r=rresolve(ip);
    if(r&&r.len===l&&r.addrs.includes(addr))return Object.assign(r,{phantom:r.addrs.length>1&&r.addrs[1]===addr});}
  if(MUT!=="rdummy_off")for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const r=wdummy(ip);
    if(r&&r.len===l&&r.addrs.includes(addr))return r;}
  const cands=[];
  for(let l=1;l<=4;l++){const ip=ph-l;if(ip<0)break;const op=SS.P[ip];
    if(ROP[op]&&/aX|aY|zX|izY|izX/.test(ROP[op])&&rresolve(ip)&&rresolve(ip).len===l)cands.push({ip,txt:RMN[op]+" ?("+ROP[op]+")",len:l,read:true});
    else{const c=WOP[op];if(MUT!=="rdummy_off"&&c&&/aX|aY|izY/.test(c.md)&&c.len===l)cands.push({ip,txt:c.mn+" ?(dummy)",len:l,dummy:true});}}
  if(cands.length===1){const c=cands[0];
    return{ip:c.ip,len:c.len,addrs:[addr],txt:c.txt,phantom:false,dummy:!!c.dummy,idx:!c.dummy};}
  if(cands.length>1){
    const hit=cands.filter(c=>c.ip===LASTPH);
    if(hit.length===1){const c=hit[0];T("r_bymark");
      return{ip:c.ip,len:c.len,addrs:[addr],txt:c.txt,phantom:false,dummy:!!c.dummy,idx:!c.dummy,byMark:true};}
    const key=cands.map(c=>h5(c.ip)).sort().join(" ");
    const cl=CLU[key]||(CLU[key]={key,members:cands.map(c=>({ip:h5(c.ip),txt:c.txt,
      rout:(SS.routineAt(c.ip)||{}).name||"(未在册)",inRoster:STATIC_R.has(c.ip)})),first:0,marked:0});
    cl.first++;T("r_amb");if(MUT==="amb_forget")T("r_amb");
    for(const c of cands){if(MARKED.has(c.ip))continue;MARKED.add(c.ip);
      const o=cpu.compiled[c.ip];
      if(typeof o==="function"&&!o.__mark){const w=(cc)=>{LASTPH=c.ip;return o(cc);};w.__mark=1;
        cpu.compiled[c.ip]=w;cl.marked++;}}
    dump("r_amb",{addr,cluster:key,hits:cands.map(c=>h5(c.ip)+" "+c.txt)});
    return{amb:true};}
  return null;}
let ram=null,cpu=null,m=null,CUR=0,boots=0,ACTIVE=false;
const TOT={};const T=k=>{if(ACTIVE)TOT[k]=(TOT[k]||0)+1;};
const HIST={};const bump=(g,k)=>{if(!ACTIVE)return;const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const AP={};const bump2=(g,k)=>{const o=AP[g]=AP[g]||{};o[k]=(o[k]||0)+1;};
const histAll=(g)=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>o[b]-o[a]).reduce((mm,k)=>(mm[k]=o[k],mm),{});};
const histSorted=(g,n)=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>o[b]-o[a]||a.localeCompare(b)).slice(0,n||16).reduce((mm,k)=>(mm[k]=o[k],mm),{});};
const DQ={},DUMPS=[],dump=(why,o)=>{if(!ACTIVE)return;DQ[why]=(DQ[why]||0)+1;if(DQ[why]<=6)DUMPS.push(Object.assign({why,f:CUR,boot:boots,dq:DQ[why]},o));};
const LASTVAL=new Map();const SITE={};const DYN={};const WROWS=[];const RCAP=400;const RSITE={};let WRN=0,WNA=0,RNA=0,rseq=0,POKE_SYNC=0;
let lastVia=null,viaDoubleDone=false,wUnhookDone=false,gZeroBlindDone=false;
/* 相邻对齐歧义（本批实跑发现）：数据读发生时 cpu.pc 已越过操作数，只按 pc 回看
 * 分不开「起点相差 1 字节的两条都能算出 EA=$0435」——例：ph$1c78d lda $xxxx,X(3B)
 * 与 ph$1c78e lda ($xx),Y(2B) 同以 pc=ph$1c790 收尾。
 * 取指连续性法先试后撤：落在直落（fall-through）段里 curStart 会滞后在上一条指令
 * 起点（实跑残留 cs=ph$1c683 vs 候选 1c68b/1c68c），会指错，不作证人。
 * 现法＝派发点打点：读 $0435 的那条指令必是候选之一，而候选经 cpu.compiled[ph] 派发，
 * 首次见某歧义簇即给簇内每个候选装 LASTPH 打点装具，此后该类读全部精确归位；
 * 该簇自身只留「首次目击」一笔未归位 ⇒ 恒等式 I14：r_amb == 簇数。 */
let LASTPH=-1;const MARKED=new Set();const CLU={};
const EXT_PC=new Map([[0xfd7d,"//e reset 扫读（非游戏码）"]]);
function noteWrite(addr,post,pre,r){
  if(!ACTIVE){LASTVAL.set(addr,post);return;}
  WRN++;
  const row={i:WRN,f:CUR,boot:boots,cell:WATCH.get(addr),pre:h2(pre),post:h2(post),same:pre===post,
    ip:r?h5(r.ip):null,txt:r?r.txt:null,rout:r?(SS.routineAt(r.ip)||{}).name||"(未在册)":null,pc:h4(cpu.pc)};
  if(WROWS.length<RCAP)WROWS.push(row);
  bump("w_post",h2(post));
  if(!r){WNA++;T("w_na");dump("w_na",row);}
  else if(MUT==="w0435_unhook_first"&&!wUnhookDone){wUnhookDone=true;/* 真拔一笔：不进站表也不补偿 ⇒ I7 缺 1 必红 */}
  else{const k=h5(r.ip)+" "+r.txt;const s=SITE[k]||(SITE[k]={site:k,rout:row.rout,n:0,same:0,vals:{}});
    s.n++;if(pre===post)s.same++;s.vals[h2(post)]=(s.vals[h2(post)]||0)+1;}
  const prev=LASTVAL.has(addr)?LASTVAL.get(addr):null;
  if(prev!==null&&pre!==prev){T("w_pre_ne_lastval");dump("w_pre_ne_lastval",{pre:h2(pre),lastval:h2(prev),post:h2(post)});}
  LASTVAL.set(addr,post);}
function noteRead(addr,val){
  if(!ACTIVE)return;rseq++;
  const pc0=cpu.pc&0xffff;
  if(EXT_PC.has(pc0)){T("r_ext");return;}
  const r=findReader(addr);
  if(r&&r.amb)return;              // 簇内歧义≠未知读者：findReader 已计 r_amb
  if(!r){RNA++;T("r_na");dump("r_na",{f:CUR,val:h2(val),phn:(()=>{const p=cpu.physOf(cpu.pc);return p<0?"ram":h5(p);})()});return;}
  const role=r.dummy?"dummy":(r.phantom?"phantom":(r.dyn?"dyn":(r.idx?"idx":"data")));
  const k=h5(r.ip)+" "+r.txt;
  const s=RSITE[k]||(RSITE[k]={site:k,ip:r.ip,rout:(SS.routineAt(r.ip)||{}).name||"(未在册)",role,n:0,vals:{}});
  s.n++;s.vals[h2(val)]=(s.vals[h2(val)]||0)+1;
  bump("r_role",role);T("r_role_"+role);
  if(role==="data"&&SS.P[r.ip]===0xad&&!STATIC_R.has(r.ip)){T("r_offroster");dump("r_offroster",{site:k});}
  if(role==="dyn"){const kk=h5(r.ip)+" "+r.txt;const d=DYN[kk]||(DYN[kk]={site:kk,rout:(SS.routineAt(r.ip)||{}).name||"(未在册)",n:0});d.n++;}}
/* ★登记必须在 boot() 之外：cpu.compiled 是 require(GEN) 的共享表，跨 Machine 复用；
 * 登记若随 boot() 重建，第二次 boot 就会把上一轮的钩子当"原件"再包一层（本批探针实踩：
 * 同一目标站点每次派发计两笔，tail 恰好翻倍）。登记只活一份，重装＝换回同一闭包。 */
const PRIST=new Map();    // ph -> 首次捕获的编译表/外壳原件
const GENHOOK=new Map();  // ph -> 已装的 gen 钩闭包（入口指令口径）
const SHELLHOOK=new Map();// ph -> 已装的外壳钩闭包（外壳调用口径）
const COHOOK=new Map();   // ph -> 已装的编译表钩闭包（非入口站点：表里就是原件）
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem;cpu=m.cpu;boots++;
  LASTVAL.set(0x0435,ram[0x0435]&0xff);
  const owr=m.bus.write.bind(m.bus);
  m.bus.write=function(addr,value){const v=value&0xff;
    if(WATCH.has(addr)){const pre=ram[addr]&0xff;noteWrite(addr,v,pre,findWriter(addr));}
    return owr(addr,value);};
  LASTPH=-1;
  const orr=m.bus.read.bind(m.bus);
  m.bus.read=function(addr,cv){const v=orr(addr,cv);
    if(WATCH.has(addr)&&cv===undefined)noteRead(addr,v&0xff);
    return v;};
  /* 口径勘正（本批六带实跑，两腿）：
   * A 入口指令 vs 外壳：idiom makeShell 把「例程入口」换成外壳，外壳在自己的 span 内直接
   *   派发 c.compiled[ph]，入口那条指令走的是 mod.gen[entry]（外壳首跑惰性取该属性并记忆化）。
   *   所以钩 cpu.compiled[entry] 计到的是**外壳进入次数**，不是该指令的执行次数。
   *   改法：指令级计数一律挂 mod.gen[entry]；外壳调用另计 k.toLowerCase()+"_shellcall"。
   * B 叠层（六带跑完才暴露，本批主修）：cpu.compiled 是 require(GEN) 的**共享表**，boot()
   *   每次（含带内复位）在同一张表上再包一层——带内复位越多叠得越深，同一条指令一次执行
   *   被计 2/3 笔。实跑指纹：单 boot 带 tail==lda 精确（play1/advL4/fuzz_long），带内 1 次
   *   复位 tail−lda=+14243(L06)/+115(bossinj)，2 次复位 +26556(play_l12)，超出量与复位数同向。
   *   改法＝每站点只认首次捕获的原件（PRIST/GENHOOK/SHELLHOOK/COHOOK 四张登记），重装＝换回
   *   同一闭包，绝不叠层；另设 I17 嵌套证人（同一钩子的包装被重入＝叠层没修干净）。*/
  const GENT=new Map();
  for(const mod of (Array.isArray(MODS)?MODS:[])){
    if(!mod||!mod.routines||!mod.gen)continue;
    for(const rt of mod.routines)if(typeof mod.gen[rt.entryPhys]==="function")GENT.set(rt.entryPhys,mod);}
  const inst=(ph,k,fn)=>{
    const hs=h5(ph);
    if(GENT.has(ph)&&!(MUT==="aperture_shell"&&k==="GATE")){
      const mod=GENT.get(ph);
      if(!GENHOOK.has(ph)){const og=mod.gen[ph];
        if(typeof og!=="function")throw new Error(hs+" 的 mod.gen 不是函数（gen 钩 "+k+" 装不上）");
        GENHOOK.set(ph,(c)=>{fn();return og(c);});}
      if(mod.gen[ph]!==GENHOOK.get(ph))mod.gen[ph]=GENHOOK.get(ph);
      const cur=cpu.compiled[ph];
      if(!SHELLHOOK.has(ph)){
        if(typeof cur!=="function")throw new Error("编译表里没有 "+hs+"（外壳钩 "+k+" 装不上）");
        PRIST.set(ph,cur);
        const os=cur;
        SHELLHOOK.set(ph,{inner:os,fn:(c)=>{T(k.toLowerCase()+"_shellcall");return os(c);}});}
      else if(cur!==SHELLHOOK.get(ph).fn&&cur!==PRIST.get(ph))
        throw new Error(hs+" 的外壳原件在再次 boot 后换了对象（"+(cur&&cur.name)+
          "），叠层风险，拒绝继续");
      cpu.compiled[ph]=SHELLHOOK.get(ph).fn;   // 首装与重装都走这一句：只一层，永不叠
      bump2("aperture",k+"=gen");return;}
    if(!PRIST.has(ph)){const o=cpu.compiled[ph];
      if(typeof o!=="function")throw new Error("编译表里没有 "+hs+"（钩 "+k+" 装不上）");
      PRIST.set(ph,o);}
    const o=PRIST.get(ph);
    if(!COHOOK.has(ph)){let d=0;
      COHOOK.set(ph,(c)=>{if(d>0)T("hook_nested");d++;try{fn();return o(c);}finally{d--;}});}
    cpu.compiled[ph]=COHOOK.get(ph);
    if(MUT==="hook_double_tail"&&k==="TAIL"){   // 复现勘正 B：同站再包一层＝一条指令计两笔
      const inn=COHOOK.get(ph);
      cpu.compiled[ph]=(c)=>{T("hook_layer2");fn();return inn(c);};}
    bump2("aperture",k+"=compiled");};
  inst(H.GATE,"GATE",()=>{if(!ACTIVE)return;T("gate_lda");
    let v=ram[0x0435]&0xff;
    if(MUT==="force_0435_zero"){ram[0x0435]=0;LASTVAL.set(0x0435,0);v=0;}
    bump("gate_0435",h2(v));bump("gate_logpc",h4(cpu.pc&0xffff));
    if(v===0)T("gate_val_zero");
    if(MUT==="gate_zero_blind"&&!gZeroBlindDone){gZeroBlindDone=true;T("gate_val_zero");dump("gate_zero_blind",{f:CUR});}});
  inst(H.JMPF9,"JMPF9",()=>{if(!ACTIVE)return;T("jmp_a1f9");});
  inst(H.TAIL,"TAIL",()=>{if(!ACTIVE)return;T("tail_hits");bump("tail_logpc",h4(cpu.pc&0xffff));});
  inst(H.JSRW,"JSRW",()=>{if(!ACTIVE)return;lastVia="jsr";T("jsr_a20f_site");});
  inst(H.FAM,"FAM",()=>{if(!ACTIVE)return;T("fam_entries");bump("fam_065d",h2(ram[0x065d]));});
  inst(H.FAMBCS,"FAMBCS",()=>{if(!ACTIVE)return;T("fam_bcc_hits");if(!(cpu.status&1))lastVia="fam";});
  inst(H.FAMJSR,"FAMJSR",()=>{if(!ACTIVE)return;T("fam_jsr_a1a3");});
  inst(H.A20F,"A20F",()=>{if(!ACTIVE)return;T("a20f_visits");
    if(MUT==="a20f_via_double"&&!viaDoubleDone){viaDoubleDone=true;T("a20f_via_jsr");}
    if(lastVia==="jsr")T("a20f_via_jsr");
    else if(lastVia==="fam")T("a20f_via_fam");
    else T("a20f_via_other");
    lastVia=null;});}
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
const n=k=>TOT[k]||0;const FAIL=[];const chk=(id,ok,d)=>{if(!ok)FAIL.push({id,d:d||{}});};
chk("I1_gate_nozero",n("gate_val_zero")===0,{zero:n("gate_val_zero")});
const i2d=n("gate_lda")-n("tail_hits")-n("jmp_a1f9");
chk("I2_tail_eq",i2d>=0&&i2d<=n("boots_in_window"),{gateLda:n("gate_lda"),tail:n("tail_hits"),jmp:n("jmp_a1f9"),
  open:i2d,bootsInWin:n("boots_in_window"),shellcall:n("gate_shellcall")});
/* 口径差只报不裁：shellcall＝外壳被调次数，lda＝入口指令真执行次数；
 * 外壳可在 busy 位上直接返回、也可从 span 中段续跑，两者谁大没有先验保证，
 * 所以这里不立恒等式（立了就是拿猜测当证人），只在输出里并报供账本引用。*/
chk("I3_jmp_zero",n("jmp_a1f9")===0,{jmp:n("jmp_a1f9")});
chk("I4_fam_zero",n("fam_entries")===0,{fam:n("fam_entries")});
chk("I5_famjsr_zero",n("fam_jsr_a1a3")===0,{j:n("fam_jsr_a1a3")});
chk("I6_a20f_via",n("a20f_visits")===n("a20f_via_jsr")+n("a20f_via_fam")&&n("a20f_via_other")===0&&n("a20f_via_fam")===0,
  {v:n("a20f_visits"),jsr:n("a20f_via_jsr"),fam:n("a20f_via_fam"),oth:n("a20f_via_other")});
const siteSum=Object.values(SITE).reduce((a,s)=>a+s.n,0);
chk("I7_w_sum",siteSum+WNA+n("w_unhooked")===WRN,{sum:siteSum,na:WNA,un:n("w_unhooked"),rows:WRN});
chk("I8_w_no_na",WNA===0,{WNA});
chk("I9_w_pre_chain",n("w_pre_ne_lastval")===0,{bad:n("w_pre_ne_lastval")});
chk("I10_r_no_na",RNA===0,{RNA});
chk("I11_r_roster",n("r_offroster")===0,{off:n("r_offroster")});
chk("I12_amb_zero",n("w_amb")===0,{w:n("w_amb")});
const cluN=Object.keys(CLU).length;
const cluFirstSum=Object.values(CLU).reduce((a,c)=>a+c.first,0);
chk("I14_amb_selfclosed",n("r_amb")===cluFirstSum&&cluFirstSum===cluN&&n("r_bymark")>0,
  {amb:n("r_amb"),clusters:cluN,byMark:n("r_bymark"),firstSum:cluFirstSum});
chk("I16_read_closure",
  n("r_role_data")+n("r_role_phantom")+n("r_role_dummy")+n("r_role_dyn")+n("r_role_idx")+n("r_ext")+RNA+
  n("r_amb")===rseq,{sum:n("r_role_data")+n("r_role_phantom")+n("r_role_dummy")+n("r_role_dyn")+n("r_role_idx")
  +n("r_ext")+RNA+n("r_amb"),rseq:rseq});
chk("I17_hook_flat",n("hook_nested")===0,{nested:n("hook_nested")});
chk("I15_clusters_proven",Object.values(CLU).every(c=>c.members.every(m=>m.rout!=="(未在册)")),
  {bad:Object.values(CLU).filter(c=>c.members.some(m=>m.rout==="(未在册)")).map(c=>c.key)});
const OUT={schema:"dd2-p131-a1f9-gate/v1",mutate:MUT||null,tape:path.basename(TAPEP),srcSha,
  from,frames,window:[from,from+frames],mode:arg("mode","passthrough"),boots,pokeSync:POKE_SYNC,
  totals:TOT,sites:Object.values(SITE).sort((a,b)=>b.n-a.n),wrows:WROWS,
  rsites:Object.values(RSITE).sort((a,b)=>b.n-a.n).map(s=>({site:s.site,rout:s.rout,n:s.n,vals:s.vals})),
  dynSites:Object.values(DYN).sort((a,b)=>b.n-a.n),aperture:(AP&&AP.aperture)||AP,
  ambClusters:Object.values(CLU),markedSites:MARKED.size,
  hist2:{gate_logpc:histAll("gate_logpc"),tail_logpc:histAll("tail_logpc")},
  hist:{gate_0435:histSorted("gate_0435",24),w_post:histSorted("w_post",24),fam_065d:histSorted("fam_065d")},
  posCtl:{famEntries:n("fam_entries"),jmp:n("jmp_a1f9"),viaFam:n("a20f_via_fam")},
  identities_fail:FAIL,dumps:DUMPS};
if(arg("out"))fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tape:OUT.tape,window:OUT.window,gateLda:n("gate_lda"),shellcall:n("gate_shellcall"),zero:n("gate_val_zero"),
  jmp:n("jmp_a1f9"),fam:n("fam_entries"),tail:n("tail_hits"),a20f:n("a20f_visits"),viaJsr:n("a20f_via_jsr"),
  w:n("w_unhooked")?WRN+"(unhook1)":WRN,wNa:WNA,r:rseq,rNa:RNA,gateHist:OUT.hist.gate_0435,
  fail:FAIL.map(f=>f.id)},null,1));
