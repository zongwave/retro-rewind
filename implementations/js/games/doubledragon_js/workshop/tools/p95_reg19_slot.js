"use strict";
/* P5b95 运动内核的目标槽 `$0019`：谁写它、内核看到的目标是不是派发站存的那个、
 * 中途改它的人怎么还回去、改它会不会真的改变位移落点
 * （纯取证·零规则落地：不命名 R-MOVE-2／R-MOVE-3、不接 Game::tick()、implementations/rust/** 零改动、
 *  golden／idiom／契约／已发表 tools／evidence 一字未动、sabotage 区零改动零 stage）。
 *
 * 四个分开的问题：
 *   Q1 谁写 `$19`？全带逐笔归属到指令起始 PC，未反解必须 0（名册＝DR.census($19) 写形态现算）。
 *   Q2 内核 `$9E38 LDY $19` 读到的目标槽，等不等于派发站 `$80AD STA $19` 存进去的那个？
 *      派发括号＝「最近一次 route 存 A」到「下一次 route」之间；`JSR $80AD` 静态 caller 唯一
 *      （自检现算）⇒ 括号不嵌套，内核入口必须落在某个括号内且值相等。
 *   Q3 括号中间的写手怎么办？save/restore 家族 `oam_swap_update_d0a0→mirror_sort_oam_y`
 *      入口 `ph$1d0a7 LDA $19`＋`ph$1d0a9/$1d0ac PHA`、所有出口 `ph$1d132/$1d135 PLA`＋
 *      `ph$1d136 STA $19` 复位。本工具以 save 站压栈、rest 站弹栈记括号事件，
 *      要求 saved==restored、收尾无未闭合、无孤儿弹栈；夹写逐笔带括号深度。
 *   Q4 因果（L3）：在第 N 个内核入口把 `$19` 改成别的槽，位移落点是否跟着落到那个槽
 *      （四个坐标变换件 T 事件观测）；`ctrl` 同钩写回原值＝机制中性对照。
 *
 * 三条通道同 P5b94：A 总线观察者＋post-PC 回看 1..4 反解指令起始 PC；
 *   B `cpu.compiled[ph]` 执行钩 × 形态因子（RMW=2／纯存储=1）；
 *   C 判据按事件自带 ob+md+x/y 独立重算 ea。
 * ★口径：① 一进程一台 Machine 一条带一种模式（P5b10）；② 站点钩只装 cpu.compiled 真存在的站
 *   （未编译 census 项＝数据区假形，登记不计通道B）；③ 干预直写内存不经 bus.write、不进写手账，
 *   链校验对 iv 处单独放行一档；④ T 只算四臂 JSR 进来的（栈内 8 词含四臂返回址，口径同 p93⑤）；
 *   ⑤ base 与 int/ctrl 必须同 --frames；拍轴 tk 取槽 0 门读（口径同 p93⑦）。
 * 用法: node tools/p95_reg19_slot.js --selfcheck
 *       node tools/p95_reg19_slot.js --tape tape_fuzz_long --frames 2600 --mode base --out /tmp/p95/a.jsonl
 *       node tools/p95_reg19_slot.js --tape ... --mode int --op movzero|movlive --slot T --at N --out ...
 *       （--mode ctrl 钩照挂、写回原值＝机制中性对照）
 */
const path=require("path"),fs=require("fs"),crypto=require("crypto");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const HAS=(n)=>argv.includes(n);
const SS=require("./selector_static.js"), DR=require("./decayreach_static.js");
const P=SS.P;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex2=(v)=>"0x"+(v&0xff).toString(16).padStart(2,"0");
const WR=new Set(["sta","stx","sty","inc","dec","asl","lsr","rol","ror"]);
const RMW=new Set(["inc","dec","asl","lsr","rol","ror"]);
const REG=0x19;
/* ── 参数 ─────────────────────────────────────────────────────────────────── */
const SELF=HAS("--selfcheck");
if(SELF&&HAS("--tape")) throw new Error("--selfcheck 与 --tape 互斥：自检不该跑机器");
if(!SELF&&!HAS("--tape")) throw new Error("必须给 --tape");
if(!SELF&&!HAS("--frames")) throw new Error("必须给 --frames N（base 与 int 不同预算时前缀比对没意义）");
const TAPE=arg("--tape"), MODE=arg("--mode","base"), OP=arg("--op","-");
const SLOT=HAS("--slot")?parseInt(arg("--slot"),10):-1;
const AT=HAS("--at")?parseInt(arg("--at"),10):-1;
const FRAMES=SELF?1:parseInt(arg("--frames"),10);
const OUT=arg("--out","");
if(!["base","int","ctrl"].includes(MODE)) throw new Error("--mode 只能是 base|int|ctrl，实为 "+MODE);
if(MODE!=="base"&&!["movzero","movlive"].includes(OP))
  throw new Error("--mode "+MODE+" 必须配 --op movzero|movlive，实为 "+OP);
if(MODE==="base"&&OP!=="-") throw new Error("只有 --mode int／ctrl 才给 --op");
if(MODE!=="base"&&(!(SLOT>=0&&SLOT<=6)||!(AT>=1)))
  throw new Error("--mode "+MODE+" 需要 --slot 0..6（目标槽）与 --at ≥1（内核入口全局序号）");
if(!SELF&&!OUT) throw new Error("必须给 --out（现产流不入库，落 /tmp）");
if(!Number.isFinite(FRAMES)||FRAMES<1) throw new Error("--frames 必须是正整数");
/* ── 挂点与字节形态 ───────────────────────────────────────────────────────── */
const SITE={gate:0x0805a,route:0x080ad,ldx19:0x080c5,ker:0x09e38,
            save:0x1d0a7,push19:0x1d0a9,pop1a:0x1d132,rest19:0x1d136,
            xp:0x09f30,xpr:0x09f49,xm:0x09f64,xmr:0x09f7d,
            yp:0x09f4a,ypr:0x09f63,ym:0x09f7e,ymr:0x09f97};
const WANT={gate:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x003c,
  route:(d)=>d.mn==="sta"&&d.md==="z"&&d.zp===REG,
  ldx19:(d)=>d.mn==="ldx"&&d.md==="z"&&d.zp===REG,
  ker:(d)=>d.mn==="ldy"&&d.md==="z"&&d.zp===REG,
  save:(d)=>d.mn==="lda"&&d.md==="z"&&d.zp===REG,
  push19:(d)=>d.mn==="pha",pop1a:(d)=>d.mn==="pla",
  rest19:(d)=>d.mn==="sta"&&d.md==="z"&&d.zp===REG,
  xp:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x00a4,
  xpr:(d)=>d.mn==="rts",
  xm:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x00a4,
  xmr:(d)=>d.mn==="rts",
  yp:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x0089,
  ypr:(d)=>d.mn==="rts",
  ym:(d)=>d.mn==="lda"&&d.md==="B"&&d.abs===0x0089,
  ymr:(d)=>d.mn==="rts"};
for(const k of Object.keys(SITE)){ const d=SS.dec(SITE[k]);
  if(!d||!WANT[k](d)) throw new Error("挂点 "+k+" "+hex5(SITE[k])+" 字节形态变了，实为 "+
    (d?d.text:"解不动")+"＝ROM 或反汇编表变了，本批读数作废"); }
/* 体尾 RTS 位置（件入口＋10 条指令必到 RTS；算术全貌是 p93 已发表证人，这里只核形状）*/
for(const t of [["xp","xpr"],["xm","xmr"],["yp","ypr"],["ym","ymr"]]){
  let ip=SITE[t[0]],n=0; while(ip!==SITE[t[1]]&&n<12){ const d=SS.dec(ip); if(!d) break; ip+=d.len; n++; }
  if(ip!==SITE[t[1]]) throw new Error("变换件 "+t[0]+" 体尾 RTS 不在 "+hex5(SITE[t[1]])); }
/* 签名唯一（全 PRG 线性扫描）＋ JSR $80AD caller 唯一 */
const sigOf=(ip)=>{ const a=[]; for(let i=0;i<8;i++) a.push(P[ip+i]); return a.join(","); };
const DUP=[];
for(const k of Object.keys(SITE)){ const s=sigOf(SITE[k]),hits=[];
  for(let q=0;q<P.length-8;q++) if(sigOf(q)===s) hits.push(hex5(q));
  if(hits.length!==1) DUP.push(k+"@"+hex5(SITE[k])+" 副本="+hits.join(",")); }
if(DUP.length) throw new Error("挂点签名不唯一（禁止逻辑址挂钩）：\n  "+DUP.join("\n  "));
const CALLERS=[]; for(let ip=0;ip<P.length-3;ip++){ const d=SS.dec(ip);
  if(d&&d.mn==="jsr"&&d.abs===SITE.route) CALLERS.push(hex5(ip)); }
if(CALLERS.length!==1||CALLERS[0]!==hex5(0x08065))
  throw new Error("JSR $80AD 的静态 caller 不是唯一 ph$08065："+CALLERS.join(","));
/* ── 名册（现算）与 ea 复算 ───────────────────────────────────────────────── */
function eaOf(d,c,m){ switch(d.md){
  case "z": return d.zp;
  case "X": case "Z": return (d.zp+c.x)&0xff;
  case "Y": return (d.zp+c.y)&0xff;
  case "a": return d.abs&0xffff;
  case "A": return (d.abs+c.x)&0xffff;
  case "B": return (d.abs+c.y)&0xffff;
  case "J": { const p=(m[d.zp]|(m[(d.zp+1)&0xff]<<8))&0xffff; return (p+c.y)&0xffff; }
  case "I": { const p=(m[d.zp]|(m[(d.zp+1)&0xff]<<8))&0xffff; return (p+c.x)&0xffff; }
  default: return null; } }
const roster=new Map();
for(const s of DR.census(REG)){ if(!WR.has((s.mn||"").toLowerCase())) continue; roster.set(s.ph,s.ph); }
if(!roster.has(SITE.route)) throw new Error("派发站 "+hex5(SITE.route)+" 不在 DR.census($19) 名册（口径分家）");
if(!roster.has(SITE.rest19)) throw new Error("弹栈复位站 "+hex5(SITE.rest19)+" 不在名册");
if(SELF){ const byMd={}; for(const ph of roster.keys()){ const d=SS.dec(ph); byMd[d.md]=(byMd[d.md]||0)+1; }
  console.log("PASS 静态自检：挂点 "+Object.keys(SITE).length+" 个逐点核对＋四条件体尾 RTS 位置＋签名 "
    +Object.keys(SITE).length+"/"+Object.keys(SITE).length+" 全库唯一＋JSR $80AD caller 唯一"
    +"＋名册现算 "+roster.size+" 站（md 分布 "+JSON.stringify(byMd)+"）含派发站与弹栈复位站");
  console.log("  reg="+hex2(REG)+" rosterN="+roster.size+" sites="+
    Object.keys(SITE).map((k)=>k+"="+hex5(SITE[k])).join(","));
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
const hostOf=(ph)=>{ const r=SS.routineAt(ph); return r?r.name:"(未证spans)"; };
const x24=(k)=>m[0x80+k]*65536+m[0x77+k]*256+m[0xA4+k];
const y24=(k)=>m[0x9B+k]*65536+m[0x92+k]*256+m[0x89+k];
let frame=0,tk=-1,nK=0,wSeq=0;
let iv=null,lastW=null,lastRoute=null;
/* save/restore 括号栈（Q3）*/
const BSTK=[],MID=[]; const TSREC={n:0,arm:0,nonArm:0,reentry:0,unclosed:0,slotMismatch:0,
  nonzero:0,prodOk:0,prodBad:0};
const BREC={pushed:0,pops:0,ok:0,bad:0,orphan:0,unclosedAtEnd:0,maxDepth:0};
/* ── 通道A：总线观察者 ────────────────────────────────────────────────────── */
const SITES=new Map();
function site(ph){ let s=SITES.get(ph);
  if(!s){ const d=SS.dec(ph)||{};
    s={ph,txt:d.text||"?",mn:(d.mn||"?").toLowerCase(),md:d.md||"?",
       rmw:RMW.has((d.mn||"").toLowerCase()),host:hostOf(ph),inRoster:roster.has(ph)?1:0,
       compiled:false,n:0,exec:0,hit:0,bus:0,mid:0,f0:-1,f1:-1,trans:{}};
    SITES.set(ph,s); }
  return s; }
const bump=(o,k)=>{ o[k]=(o[k]||0)+1; };
const EVENTS=[]; let busTotal=0,unresolved=0; const UNRES=[];
function resolveWriter(postPh,c){ for(let l=1;l<=4;l++){ const ip=postPh-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||!d.len||!WR.has((d.mn||"").toLowerCase())) continue;
    if(eaOf(d,c,m)===REG) return {ph:ip,d}; } return null; }
const ow=bus.write.bind(bus);
bus.write=function(addr,value){
  if(addr===REG){ busTotal++;
    const postPh=cpu.physOf(cpu.pc), pc=postPh<0?cpu.pc:postPh;
    const r=resolveWriter(pc,cpu), pre=m[REG]&0xff, post=value&0xff;
    if(!r){ unresolved++; if(UNRES.length<10)
        UNRES.push({f:frame,post:hex5(pc),dec:(SS.dec(pc)||{}).text,pre:hex2(pre),post:hex2(post)});
      return ow(addr,value); }
    const s=site(r.ph); s.n++; s.bus++; if(s.f0<0)s.f0=frame; s.f1=frame;
    bump(s.trans,hex2(pre)+"->"+hex2(post));
    wSeq++; lastW={ph:r.ph,i:wSeq};
    const bd=BSTK.length;
    if(bd>0){ s.mid++; BSTK[bd-1].writes++; bump(BSTK[bd-1].wph,hex5(r.ph)); }
    EVENTS.push({t:"w",i:wSeq,f:frame,tk,ph:r.ph,wpc:hex5(pc),pre,post,x:cpu.x,y:cpu.y,
      mn:s.mn,md:r.d.md,ob:(r.d.md==="a"||r.d.md==="A"||r.d.md==="B")?r.d.abs:r.d.zp,
      rmw:s.rmw?1:0,host:s.host,inRoster:s.inRoster,bd});
  }
  return ow(addr,value); };
/* ── 通道B＋语义钩：先全部注册，最后统一 install（同站多钩按注册序复合）───── */
const hooksAt={},installed=new Set();
const hookAt=(ph,fn)=>{ (hooksAt[ph]=hooksAt[ph]||[]).push(fn); };
const install=(ph)=>{ if(installed.has(ph)) return; installed.add(ph);
  const base=cpu.compiled[ph]; if(typeof base!=="function") return;
  let cur=base; for(const f of (hooksAt[ph]||[])){ const orig=cur; cur=(c)=>f(c,orig); }
  cpu.compiled[ph]=cur; };
const HOOKED=[...new Set([...roster.keys(),...Object.values(SITE)])];
let notCompiled=0;
for(const ph of HOOKED){ if(typeof cpu.compiled[ph]!=="function"){ notCompiled++; continue; }
  const s=site(ph); s.compiled=true;
  if(roster.has(ph)) hookAt(ph,(c,orig)=>{ s.exec++;
    if(eaOf(SS.dec(ph),c,m)===REG) s.hit++; return orig(c); }); }
/* 拍轴＋每拍快照（口径同 p93⑤⑦）*/
const COORD_X=[0xa4,0x77,0x80], COORD_Y=[0x89,0x92,0x9b];
const coBytes=()=>{ let s="";
  for(let k=0;k<7;k++){ for(const a of COORD_X) s+=m[a+k].toString(16).padStart(2,"0");
                        for(const a of COORD_Y) s+=m[a+k].toString(16).padStart(2,"0"); }
  return s; };
hookAt(SITE.gate,(c,orig)=>{ if((c.y&0xff)===0){ tk++; EVENTS.push({t:"c",tk,f:frame,co:coBytes()}); }
  return orig(c); });
/* 派发括号（Q2）：STA $19 执行后 m[$19] 必须＝A */
let routeStoreBad=0;
hookAt(SITE.route,(c,orig)=>{ const a=c.a&0xff; const r=orig(c);
  const v=m[REG]&0xff; if(v!==a) routeStoreBad++;
  lastRoute={i:(lastRoute?lastRoute.i:0)+1,slot:a,f:frame,tk};
  EVENTS.push({t:"d",f:frame,tk,i:lastRoute.i,slot:a,r19:v}); return r; });
/* save 站压栈（Q3）；钩在 LDA 执行前，此刻 m[$19] 就是待保存值 */
hookAt(SITE.save,(c,orig)=>{ BSTK.push({f:frame,tk,v:m[REG]&0xff,writes:0,wph:{}});
  BREC.pushed++; if(BSTK.length>BREC.maxDepth)BREC.maxDepth=BSTK.length; return orig(c); });
/* rest 站弹栈：orig 之后 m[$19] 就是复位值 */
hookAt(SITE.rest19,(c,orig)=>{ const r=orig(c); const v=m[REG]&0xff; BREC.pops++;
  const b=BSTK.pop();
  if(!b){ BREC.orphan++; EVENTS.push({t:"i",f:frame,tk,saved:null,restored:v,orphan:1}); return r; }
  const ok=b.v===v?1:0; if(ok)BREC.ok++; else BREC.bad++;
  EVENTS.push({t:"i",f:frame,tk,saved:b.v,restored:v,writes:b.writes,wph:b.wph,
    bsaveF:b.f,ok,host:hostOf(SITE.save)}); return r; });
/* 内核入口（Q2 配对＋Q4 干预点）*/
hookAt(SITE.ker,(c,orig)=>{
  if(MODE!=="base"&&nK+1===AT&&!iv){ const before=m[REG]&0xff;
    if(MODE==="ctrl"){ m[REG]=before;
      iv={f:frame,tk,k:nK+1,before,after:before,slot:SLOT,op:OP,flipped:0,degen:1,
          dDisp:m[0x0316+before]&0xff,dTarget:m[0x0316+SLOT]&0xff}; }
    else { if(SLOT===before) throw new Error("干预退化：目标槽＝派发槽（--slot "+SLOT+"）");
      const dt=m[0x0316+SLOT]&0xff;
      if(OP==="movzero"&&dt!==0) throw new Error("op=movzero 要求目标槽 d==0，实为 "+hex2(dt)+"（换 --at/--slot）");
      if(OP==="movlive"&&dt===0) throw new Error("op=movlive 要求目标槽 d>0，实为 0（换 --at/--slot）");
      m[REG]=SLOT;
      iv={f:frame,tk,k:nK+1,before,after:SLOT,slot:SLOT,op:OP,flipped:1,degen:0,
          dDisp:m[0x0316+before]&0xff,dTarget:dt}; } }
  const s=m[REG]&0xff; nK++;
  EVENTS.push({t:"k",f:frame,tk,i:nK,s,theta:m[0x030f+s]&0xff,d:m[0x0316+s]&0xff,
    openI:lastRoute?lastRoute.i:0,openSlot:lastRoute?lastRoute.slot:null,bd:BSTK.length,
    dv:[0,1,2,3,4,5,6].map((q)=>m[0x0316+q]&0xff),
    lastW:lastW?hex5(lastW.ph):null,lastWi:lastW?lastW.i:null});
  return orig(c); });
/* 四个坐标变换件（T）：入口压 pending、RTS 收口；口径同 p93④⑤ */
const wordAt=(k)=>(m[0x0100|((cpu.sp+2+k)&0xFF)]<<8)|m[0x0100|((cpu.sp+1+k)&0xFF)];
const ARMRET=new Set([0x9ecd,0x9ed0,0x9ed4,0x9ed7,0x9edb,0x9ede,0x9ee2,0x9ee5]);
const fromArm=()=>{ for(let k=0;k<8;k++) if(ARMRET.has(wordAt(k))) return true; return false; };
const pend=new Map();
for(const [key,ax,pr,crd] of [["xp","X+","xpr",[0xa4,0x77,0x80]],["xm","X-","xmr",[0xa4,0x77,0x80]],
                              ["yp","Y+","ypr",[0x89,0x92,0x9b]],["ym","Y-","ymr",[0x89,0x92,0x9b]]]){
  hookAt(SITE[key],(c,orig)=>{ const s=m[REG]&0xff, y=c.y&0xff, arm=fromArm()?1:0;
    TSREC.n++; TSREC[arm?"arm":"nonArm"]++;
    if(s!==y) TSREC.slotMismatch++;
    const rec={f:frame,tk,site:key,ax,s,y,arm,crd,th:m[0x030f+s]&0xff,d:m[0x0316+s]&0xff,
      p2b:m[0x2b],p2c:m[0x2c],p2f:m[0x2f],p30:m[0x30],x0:x24(s&7),y0:y24(s&7)};
    if(pend.has(key)) TSREC.reentry++;
    pend.set(key,rec); return orig(c); });
  hookAt(SITE[pr],(c,orig)=>{ const p=pend.get(key); if(!p) return orig(c); pend.delete(key);
    const s=p.s&7, x1=x24(s), y1=y24(s);
    const dx=(x1-p.x0)&0xffffff, dy=(y1-p.y0)&0xffffff;
    const dRaw=p.ax[0]==="X"?dx:dy;
    const delta=dRaw>=0x800000?dRaw-0x1000000:dRaw;
    const p16=p.ax[0]==="X"?((p.p30<<8)|p.p2f):((p.p2c<<8)|p.p2b);
    const exp=(p.ax[1]==="+"?p16:-p16)&0xffffff;
    const prodOk=(exp===dRaw)?1:0; if(prodOk)TSREC.prodOk++; else TSREC.prodBad++;
    if(p.arm&&delta!==0) TSREC.nonzero++;
    EVENTS.push({t:"T",f:frame,tk,site:p.site,ax:p.ax,s:p.s,y:p.y,arm:p.arm,th:p.th,d:p.d,
      x0:p.x0,x1,y0:p.y0,y1,dx,dy,delta,prod:p16,prodOk});
    return orig(c); });
}
for(const ph of HOOKED) install(ph);
/* ── 主循环 ───────────────────────────────────────────────────────────────── */
for(;frame<budget;frame++){
  if(frame<doc.frames.length) bus.setButtons(1,doc.frames[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame(); }
BREC.unclosedAtEnd=BSTK.length;
for(const [k,p] of pend) TSREC.unclosed++;
/* ── 汇总（判据侧会独立重算，这里只是报告）────────────────────────────────── */
const rows=[...SITES.values()].filter((s)=>s.n>0||s.exec>0).sort((a,b)=>b.n-a.n||a.ph-b.ph);
let chainBad=0,chainAtIv=0; { let last=null;
  for(const e of EVENTS){ if(e.t!=="w") continue;
    if(last!==null&&last!==e.pre){
      if(iv&&iv.flipped&&chainAtIv===0&&last===iv.before&&e.pre===iv.after) chainAtIv=1;
      else chainBad++; }
    last=e.post; } }
const WS=EVENTS.filter((e)=>e.t==="w"),DS=EVENTS.filter((e)=>e.t==="d"),
      KS=EVENTS.filter((e)=>e.t==="k"),TS=EVENTS.filter((e)=>e.t==="T"),
      IS=EVENTS.filter((e)=>e.t==="i");
let pairOk=0,pairBad=0,pairNoOpen=0,kInBracket=0; const PAIREX=[];
{ const byI=new Map(); for(const d of DS) byI.set(d.i,d);
  for(const k of KS){ if(k.bd>0) kInBracket++;
    const d=byI.get(k.openI);
    if(!d){ pairNoOpen++; if(PAIREX.length<5) PAIREX.push({k:k.i,why:"内核入口前没有派发"}); continue; }
    if(d.slot===k.s) pairOk++; else { pairBad++; if(PAIREX.length<5)
        PAIREX.push({k:k.i,openI:k.openI,disp:d.slot,got:k.s,bd:k.bd,
          lastW:k.lastW,iv:iv&&iv.k===k.i?1:0}); } } }
const midStations=[...new Set(WS.filter((e)=>e.bd>0).map((e)=>hex5(e.ph)))];
const midHosts=[...new Set(WS.filter((e)=>e.bd>0).map((e)=>e.host))].sort();
const ivAfter={}; if(iv) for(const e of WS) if(e.f>iv.f) ivAfter[hex5(e.ph)]=(ivAfter[hex5(e.ph)]||0)+1;
const sum={t:"sum",mode:MODE,op:OP,budget,framesRun:frame,ticks:tk+1,
  rosterN:roster.size,hooked:HOOKED.length,notCompiled,sitesActive:rows.filter((s)=>s.n>0).length,
  busTotal,writes:WS.length,unresolved,chainBad,chainAtIv,
  dispatches:DS.length,kernels:KS.length,pairOk,pairBad,pairNoOpen,kInBracket,routeStoreBad,
  pairEx:PAIREX,
  Tevents:TS.length,Tarm:TSREC.arm,Tnonzero:TSREC.nonzero,Treentry:TSREC.reentry,
  Tunclosed:TSREC.unclosed,TslotMismatch:TSREC.slotMismatch,TprodBad:TSREC.prodBad,
  brackets:BREC.pushed,bracketsOk:BREC.ok,bracketsBad:BREC.bad,bracketsOrphan:BREC.orphan,
  bracketsUnclosed:BREC.unclosedAtEnd,bracketsMaxDepth:BREC.maxDepth,
  midWrites:WS.filter((e)=>e.bd>0).length,midStations,midHosts,
  writersActive:rows.filter((s)=>s.n>0).map((s)=>hex5(s.ph)+" "+s.txt+" host="+s.host+" n="+s.n),
  rosterOut:rows.filter((s)=>s.n>0&&!s.inRoster).map((s)=>hex5(s.ph)+" "+s.txt+" host="+s.host),
  unhosted:rows.filter((s)=>s.n>0&&s.host==="(未证spans)").map((s)=>hex5(s.ph)+" "+s.txt),
  perSite:rows.map((s)=>({ph:hex5(s.ph),txt:s.txt,host:s.host,md:s.md,rmw:s.rmw?1:0,
    inRoster:s.inRoster,n:s.n,exec:s.exec,hit:s.hit,bus:s.bus,mid:s.mid,f0:s.f0,f1:s.f1,trans:s.trans})),
  unresEx:UNRES,iv,ivAfter};
const FS=fs.createWriteStream(OUT);
const emit=(o)=>FS.write(JSON.stringify(o)+"\n");
emit({t:"meta",schema:"dd2-reg19-slot/v1",tape:TAPE,srcSha256:srcSha,budget,mode:MODE,op:OP,
  slot:MODE==="base"?null:SLOT,at:MODE==="base"?null:AT,rosterN:roster.size,reg:hex2(REG),
  sites:Object.keys(SITE).map((k)=>k+"="+hex5(SITE[k])).join(","),
  callers80ad:CALLERS,
  fields:"c{tk,f,co};w{i,f,tk,ph,wpc,pre,post,x,y,mn,md,ob,rmw,host,inRoster,bd};d{f,tk,i,slot,r19};k{f,tk,i,s,theta,d,openI,openSlot,bd,dv,lastW,lastWi};T{f,tk,site,ax,s,y,arm,th,d,x0,x1,y0,y1,dx,dy,delta,prod,prodOk};i{f,tk,saved,restored,writes,wph,bsaveF,ok,host}"});
for(const e of EVENTS) emit(e);
emit(sum);
FS.end(()=>console.log("wrote "+OUT+" K="+KS.length+" d="+DS.length+" w="+WS.length+
  " T="+TS.length+" 括号="+BREC.pushed+"/"+BREC.pops+" pair="+pairOk+"/"+(pairOk+pairBad)+
  " unresolved="+unresolved+" chainBad="+chainBad));
