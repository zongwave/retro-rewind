"use strict";
/* P5b52 动态层：$43,x 的 bit7 侧向归属（谁置位／谁清除／谁只是路过）＋「一次性装载」的因果闭合。
 * 答 P5b51 §8 开放项 2「117 个 $43,x 写手里谁在什么条件下清 bit7」，并把 P5b51 §0.4 那条
 * 伴随读数（块跑过后同槽下次派发 bit7=1）反向接上：清 bit7 ⇒ 该槽的初始化块会再跑一次。
 * 层：[D] 派发站 ph$080c7 现场（含 $03c1,x，供 C5 复用 P5b51 的计数证人）
 *     [Y] 名册 117 个 $43,x 写站逐执行（pre/post 整字节＋位侧变化＋索引寄存器＋槽号）
 *     [S] P5b51 的 11 个装载站 STA $4a,x（初始化块跑过的直接证人）＋当时的 $0316,x
 *     [B] 总线写 $43..$49（写指令反解 ⇒ 名册内⇄名册外两桶，独立于 [Y] 的第二观测路径）
 * 干预（--iv）：在指定写站的**写入之后**只改 post 值的 bit7（其它位保持程序写的原值），
 *   即「抑制／强迫这一站的 bit7 副作用」。归因边界＝只有第一个命中点是单变量。
 * 纪律：不命名 R-MOVE-2、不连 Game::tick()、golden／idiom／契约／通道／trace 采集器一字未动。
 * 用法: node tools/bit43_life.js --band 0 --json /tmp/p5b52_b0.jsonl --pin /tmp/pin_b0.json */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), DD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const NUM=(v)=>{const t=String(v).trim();return t.toLowerCase().startsWith("0x")?parseInt(t,16):parseInt(t,10);};
const H=(n,w=5)=>"ph$"+n.toString(16).padStart(w,"0");
const BANDS=[["tape_play1",6000,3227],["tape_long",6000,0],["tape_advance_p1",12000,0],["tape_bot9",12000,0]];
const BANDN=["xcheck/play1","long","advance_p1","bot9"];
const bi=NUM(arg("--band","0")); if(!(bi>=0&&bi<BANDS.length)) throw new Error("--band 需 0..3");
const [TAPE,N,S0]=BANDS[bi];
const inWin=f=>f>=S0;
const SS=require("./selector_static.js");
/* ── 名册：$43,x 写手 117 站（P5b51 静态层产物，本批不重算名册，只做动态归属）── */
const SNAP=JSON.parse(fs.readFileSync(arg("--snap",path.join(W,"evidence/p5b51_static.json")),"utf8"));
const SELF=[]; const ROSTER=new Map();
for(const s of SNAP.writers43){ const d=SS.dec(s.ph);
  if(!d||d.len<=0){ SELF.push({ph:s.ph,why:"解不出指令"}); continue; }
  if(d.text.replace(/\s+/g,"").toLowerCase()!==s.text.replace(/\s+/g,"").toLowerCase())
    SELF.push({ph:s.ph,why:"字节与名册文本不符",got:d.text,want:s.text});
  if(!["sta","stx","sty","inc","dec"].includes(d.mn)) SELF.push({ph:s.ph,why:"不是写助记符",got:d.mn});
  ROSTER.set(s.ph,{routine:s.routine,text:s.text,idx:s.idx,mn:d.mn,md:d.md,zp:d.zp,abs:d.abs,len:d.len}); }
if(SELF.length) throw new Error("名册自检失败："+JSON.stringify(SELF.slice(0,6)));
/* 装载站＝P5b51 的 11 站（初始化块跑过的直接证人；址与助记符启动自检）*/
const TARGET=[[0x097e3,"set","state58_arm_97cb"],[0x087de,"set","pose7scale_a_87bf"],
  [0x08822,"set","pose7scale_b_8803"],[0x08e61,"set","knockback_state19_8e4c"],
  [0x083c9,"set","slot_init_tail_b_83ad"],[0x09ad0,"set","state72_table_9a9e"],
  [0x09a55,"hold","state70_snd_9a31"],[0x09a8d,"hold","state71_snd_9a7d"],
  [0x08782,"clear","state26_gate_876b"],[0x087b9,"clear","state26_gate_876b"],
  [0x08681,"clear","anim6_timer_866b"]];
const tbad=[]; for(const [ph,tag,rn] of TARGET){ const r=SS.routineAt(ph);
  if(!r||r.name!==rn) tbad.push({ph,got:r?r.name:"未归属",want:rn});
  if(!/^sta \$4a,?x$/i.test(SS.dec(ph).text)) tbad.push({ph,got:SS.dec(ph).text,want:"sta $4a,X"}); }
if(tbad.length) throw new Error("装载站自检失败："+JSON.stringify(tbad.slice(0,6)));
/* ── 机器 ─────────────────────────────────────────────────────────────── */
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(DD,"gen/dd2.prg.gen.js"),{
  codeConst:path.join(DD,"gen/dd2.codeconst.gen.js"),ranges:path.join(DD,"gen/dd2.code.ranges.json"),
  idiom:require(path.join(DD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu, bus=ours.bus;
const logs=[]; let seq=0, frame=0; const missHook=[]; const shadowHook=[];
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ missHook.push(H(ph)); return 0; }
  if(orig.__p5b52) shadowHook.push(H(ph));
  const w=(c)=>{ fn(c,orig); }; w.__p5b52=1; cpu.compiled[ph]=w; return 1; };
const JSR_RET=0x8067;
const retAt=(lv)=>{ const sp=cpu.sp&0xff;
  return (m[0x100|((sp+2+2*lv)&0xff)]<<8)|m[0x100|((sp+1+2*lv)&0xff)]; };
const b7=(v)=>(v>>7)&1;
/* ── [D] 派发站 ───────────────────────────────────────────────────────── */
let dispN=0;
hook(0x080c7,(c,orig)=>{ const slot=m[0x19];
  if(inWin(frame)&&slot>=0&&slot<7){ dispN++;
    logs.push({s:seq++,t:"D",f:frame,slot,idx:m[0x43+slot],bit7:b7(m[0x43+slot]),
      i7:m[0x43+slot]&0x7f,vc1:m[0x03c1+slot],v6c:m[0x6c+slot],v316:m[0x0316+slot],
      v4a:m[0x4a+slot],ret0:retAt(0)}); }
  orig(c); });
/* ── [Y] 名册 117 站逐执行 ───────────────────────────────────────────── */
const iv={on:arg("--iv",null)!==null||arg("--iv-orig",null)!==null,force:NUM(arg("--iv","0")),
  slot:NUM(arg("--iv-slot","-1")),orig:arg("--iv-orig",null)!==null,max:NUM(arg("--iv-max","0")),
  site:arg("--iv-site",null)!==null?NUM(arg("--iv-site","0")):null};
let ivHit=0;
const physBad=[]; let physBadN=0, oobIdx=0;
for(const [ph,info] of ROSTER){ hook(ph,(c,orig)=>{
  const lpc=c.pc;
  if(cpu.physOf(lpc)!==ph) physBadN++;
  /* 槽号必须由写指令的**有效地址**算，不能按寻址形态猜（本批首版踩坑：名册里 21 站是
   * `sta $0043,Y`＝绝对地址+Y（dec 的 md="B"，不是 "Y"），另有 3 站 `sta $43` 是直接页（md="z"），
   * 首版只认 md==="X"/"Y"/"a" ⇒ 这些执行全被判成「索引越界」（带 1/2/3 各 1/14/7 笔假越界）。*/
  let ea=null;
  if(info.md==="z") ea=info.zp; else if(info.md==="X") ea=(info.zp+c.x)&0xff;
  else if(info.md==="Y") ea=(info.zp+c.y)&0xff; else if(info.md==="a") ea=info.abs;
  else if(info.md==="A") ea=(info.abs+c.x)&0xffff; else if(info.md==="B") ea=(info.abs+c.y)&0xffff;
  const slot=(ea!==null&&ea>=0x43&&ea<=0x49)?ea-0x43:null;
  const pre=slot!==null?m[0x43+slot]:null;
  orig(c);
  if(!inWin(frame)) return;
  if(slot===null){ oobIdx++; }
  const post=slot!==null?m[0x43+slot]:null;
  const to=post;
  const chg=(pre===null||post===null)?"na":(b7(pre)===0&&b7(to)===1?"set":(b7(pre)===1&&b7(to)===0?"clr":"same"));
  logs.push({s:seq++,t:"Y",f:frame,site:H(ph),rn:info.routine,txt:info.text,idx:info.idx,slot,ea,
    pre,post:to,wrote:(post===null?null:post),chg,physOk:cpu.physOf(lpc)===ph?1:0,
    a:c.a,ret0:retAt(0),x:c.x,y:c.y}); });
}
/* ── [S] 装载站 STA $4a,x ───────────────────────────────────────────── */
const SMAP=new Map(TARGET.map(t=>[t[0],t]));
for(const [ph] of TARGET){ hook(ph,(c,orig)=>{ const slot=c.x; const pre=m[0x4a+slot]; const d0=m[0x0316+slot];
  orig(c);
  if(!inWin(frame)) return;
  const t=SMAP.get(ph);
  logs.push({s:seq++,t:"S",f:frame,site:H(ph),tag:t[1],rn:t[2],slot,pre,post:m[0x4a+slot],
    d0,d1:m[0x0316+slot],idx:m[0x43+slot],bit7:b7(m[0x43+slot]),ret0:retAt(0)}); }); }
/* ── [B] 总线写 $43..$49 反解 ───────────────────────────────────────── */
const WR=new Set(["sta","stx","sty","inc","dec"]);
function resolveAt(ph,addr,x,y){ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0) continue;
    const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn)) continue;
    let ea=null;
    if(d.md==="z") ea=d.zp; else if(d.md==="X") ea=(d.zp+x)&0xff; else if(d.md==="Y") ea=(d.zp+y)&0xff;
    else if(d.md==="a") ea=d.abs; else if(d.md==="A") ea=(d.abs+x)&0xffff; else if(d.md==="B") ea=(d.abs+y)&0xffff;
    if(ea===null||ea===undefined) continue; if(ea!==addr) continue;
    return {ip,txt:d.text,mn:d.mn,md:d.md}; }
  return null; }
let unresB=0; const unresBy={}; const ow=bus.write.bind(bus);
/* 干预放在**总线写**这一层：一个实现同时覆盖名册站与名册外别名站（`sta $45,X` 族）。
 * 语义＝「撤销／强迫这一站本次写入的 bit7 副作用」，其它位保持程序自己写的值。
 * 与 P5b51 的干预不同：这里改的是程序刚写下的值，不是守卫要读的现场 ⇒ 没有「还原点」，
 * 归因边界＝只有第一个命中点是单变量，其后同槽后续全部级联。*/
bus.write=function(addr,value){
  if(inWin(frame)&&addr>=0x43&&addr<=0x49){
    const pc=cpu.pc, ph=cpu.physOf(pc); const r=resolveAt(ph,addr,cpu.x,cpu.y);
    if(!r){ unresB++; const k=H(ph)+"@$"+addr.toString(16); unresBy[k]=(unresBy[k]||0)+1; }
    let v=value, ivd=null;
    if(iv.on&&r&&iv.site!==null&&r.ip===iv.site&&(iv.slot<0||addr-0x43===iv.slot)&&(iv.max<=0||ivHit<iv.max)){
      ivHit++; v=iv.orig?value:(iv.force?((value|0x80)&0xff):(value&0x7f));
      ivd={s:seq++,t:"IV",f:frame,slot:addr-0x43,site:H(r.ip),pre:m[addr],post:value,to:v,
        force:iv.force?1:0,orig:iv.orig?1:0,txt:r.txt}; }
    if(ivd) logs.push(ivd);
    logs.push({s:seq++,t:"B",f:frame,slot:addr-0x43,addr,vpre:m[addr],v,
      want:(ivd&&ivd.post!==v)?ivd.post:null,
      ip:r?H(r.ip):null,txt:r?r.txt:"(未反解)",
      roster:r?(ROSTER.has(r.ip)?1:0):0,
      own:r?((SS.routineAt(r.ip)||{}).name||null):null,ret0:retAt(0)});
    return ow(addr,v); }
  return ow(addr,value); };
/* ── 跑带 ─────────────────────────────────────────────────────────────── */
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)) logs.push({s:seq++,t:"F",f}); }
logs.sort((a,b)=>a.s-b.s);
const out=arg("--json","/tmp/p5b52.jsonl"); fs.writeFileSync(out,logs.map(l=>JSON.stringify(l)).join("\n")+"\n");
if(arg("--pin",null)){ const pin={band:bi,tape:TAPE,frames:N,S0,counts:{},yBySite:{},yChg:{},
    sBySite:{},bIn:0,bOut:0,bOutBy:{},physBadN,oobIdx,unresB,missHook:missHook.length,shadowHook:shadowHook.length,
    iv:{on:iv.on,force:iv.force,slot:iv.slot,orig:iv.orig?1:0,max:iv.max,site:iv.site,hit:ivHit}};
  for(const l of logs) pin.counts[l.t]=(pin.counts[l.t]||0)+1;
  for(const l of logs) if(l.t==="Y"){ pin.yBySite[l.site]=(pin.yBySite[l.site]||0)+1;
    const k=l.site+" "+l.chg; pin.yChg[k]=(pin.yChg[k]||0)+1; }
  for(const l of logs) if(l.t==="S") pin.sBySite[l.site]=(pin.sBySite[l.site]||0)+1;
  for(const l of logs) if(l.t==="B"){ if(l.roster) pin.bIn++; else { pin.bOut++;
      const k=(l.ip||"(未反解)")+" "+(l.txt||"")+" "+(l.own||""); pin.bOutBy[k]=(pin.bOutBy[k]||0)+1; } }
  const sortk=(o)=>{const r={};for(const k of Object.keys(o).sort())r[k]=o[k]&&typeof o[k]==="object"?sortk(o[k]):o[k];return r;};
  fs.writeFileSync(arg("--pin"),JSON.stringify(sortk(pin),null,1)+"\n"); }
const cs={}; for(const l of logs) cs[l.t]=(cs[l.t]||0)+1;
let bIn=0,bOut=0; const outBy={},chgBy={};
for(const l of logs) if(l.t==="B"){ if(l.roster) bIn++; else { bOut++; const k=(l.ip||"(未反解)")+" "+(l.txt||""); outBy[k]=(outBy[k]||0)+1; } }
for(const l of logs) if(l.t==="Y") chgBy[l.chg]=(chgBy[l.chg]||0)+1;
console.log("band="+bi+"("+BANDN[bi]+") tape="+TAPE+" frames="+N+" 窗口 f>="+S0);
console.log("  名册站="+ROSTER.size+" 装载站="+TARGET.length+" 缺壳钩="+missHook.length+(missHook.length?" "+JSON.stringify([...new Set(missHook)].slice(0,10)):"")+" 重复挂钩="+shadowHook.length);
console.log("  事件计数="+JSON.stringify(cs));
console.log("  [Y] 位侧变化分类="+JSON.stringify(chgBy));
console.log("  [B] 名册内总线写="+bIn+" 名册外="+bOut+" 未反解="+unresB+(unresB?" top="+JSON.stringify(Object.entries(unresBy).sort((a,b)=>b[1]-a[1]).slice(0,6)):""));
if(bOut) console.log("  名册外 top="+JSON.stringify(Object.entries(outBy).sort((a,b)=>b[1]-a[1]).slice(0,8)));
console.log("  挂点物理址失配="+physBadN+" 写目标在数组外($43..$49 之外)="+oobIdx+" 派发站 D="+dispN);
const zero=[]; for(const t of ["D","Y","S","B","F"]) if((cs[t]||0)===0) zero.push(t);
console.log("  零事件层="+JSON.stringify(zero)+(zero.length?"  ⇒ 该层本带没有证人，判据须降 OBS":"  （各层都有样本）"));
console.log("  干预="+JSON.stringify(iv.on?{force:iv.force,slot:iv.slot,orig:iv.orig,max:iv.max,site:iv.site}:{})+" 命中="+ivHit+(iv.on&&ivHit===0?"  ⚠ 一次没命中＝假手术都做不到":""));
