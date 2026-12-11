"use strict";
/* P5c11 记录行解释器三站（rowinterp $AE21／attrjmpi $AE66／postdispatch $AE38）实战带采集器
 * （纯取证采集，零规则落地；不命名 R-MOVE-2、不连 Game::tick()、不改 Rust、不动 golden 契约／idiom）。
 *
 * 只**记现场、不复算**：对拍与复算在 tools/rowinterp_grid.js（参照机）里做。
 * 挂点（全部经 tools/selector_static.js 的 dec() 自检助记符，与 disph.js 逐字节一致）：
 *   ph$0ae21 [E1] rowinterp 入口：标量＋栈顶两字节（caller 证人）＋三窗原样（$0000–$01FF／$0300–$03FF／
 *          $0400–$04FF；行指针可能落行窗或 ROM 记录域，ROM 由 gen 表自带，RAM 必须原样落盘）
 *   ph$0ae66 [E2] attrjmpi 入口：internal＝jsr $AE35 进来的（现场已被 [E1] 覆盖，不重落窗）；
 *          external＝四个外部站（ph$0afe7/0b040/0b129/0b144）跳来的 ⇒ 落三窗
 *   ph$0ae76 [T]/[DJ] jmpi 执行完：目的 handler 址＝离开后 cpu.pc；openR1 时记 [T]，否则记 [DJ]；
 *          出口 $0E..$12/$29:$2C 一并取
 *   ph$0ae38 [E3] postdispatch 入口：标量＋**当前栈顶两字节**（＝rts 将弹的返回址）＋三窗
 *   ph$0ae65 [X3] postdispatch 出口（rts 执行完）：四个目的单元末值（按 X 寄存器算址）＋弹回址 postPc
 *   中断  interruptSequence 唯一入口 ⇒ [INT]（窗口内落中断的点不计入判据）
 * 纪律：观测在 orig(c) 之前取（出口 pc 单列 post）；静态清单≠运行清单；零计数先区分采集失效与无样本。
 * 用法: node tools/rowinterp.js --tape tape_advL4 --frames 11200 --win 0-11200 --json /tmp/p5c11/ri_advl4.jsonl */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,".."), WD=path.join(W,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const N=parseInt(arg("--frames","11200"),10);
const [S0,S1]=arg("--win","0-"+N).split("-").map((v)=>parseInt(v,10));
const inWin=(f)=>f>=S0&&f<S1;
const TAPE=arg("--tape","tape_advL4");
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/"+TAPE+".json"),"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map((p)=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const SS=require("./selector_static.js");
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require(path.join(WD,"idiom/index.js")),erase:true});
const m=ours.bus.mem, cpu=ours.cpu;
const hex5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
const hex=(n,w)=>n.toString(16).padStart(w||2,"0");
const win=(lo,n)=>{const o=new Array(n); for(let i=0;i<n;i++) o[i]=m[lo+i]; return o;};
/* ── 挂点表 ─────────────────────────────────────────────────────────────────── */
const SITE={
  0x0ae21:["ldx","E1 rowinterp 入口（ldx $12）"],
  0x0ae66:["ldy","E2 attrjmpi 入口（ldy #$00）"],
  0x0ae76:["jmpi","T/DJ 派发出口（jmpi ($002B)；post 字段取离开后 cpu.pc）"],
  0x0ae38:["ldx","E3 postdispatch 入口（ldx $11；只能由 jsr $AE35 的 RTS 弹回进入）"],
  0x0ae65:["rts","X3 postdispatch 出口（rts；postPc＝弹回址）"]};
const shells={};
{ for(const k of Object.keys(SITE).map(Number)){ const [want,why]=SITE[k]; const d=SS.dec(k);
    if(!(d&&d.len>0&&d.mn===want)) throw new Error("挂点自检失败 "+hex5(k)+"（"+why+"）应为 "+want+
      "，实为 "+((d&&d.text)||"?")+"  字节="+[SS.P[k],SS.P[k+1],SS.P[k+2]].map((v)=>hex(v)).join(" "));
    shells[hex5(k)]={want,why,shell:cpu.compiled[k]&&cpu.compiled[k].__idioShell?1:0}; } }
const logs=[],miss=[]; let seq=0, frame=0, lap=-1;
const oe=cpu.onEnd;
cpu.onEnd=()=>{ if(cpu.pc===0xed88&&cpu.physOf(cpu.pc)===0x10000+cpu.pc) lap++; if(oe) oe(); };
const iseqProto=Object.getPrototypeOf(cpu).interruptSequence;
Object.getPrototypeOf(cpu).interruptSequence=function(vector){
  if(inWin(frame)) push({s:seq++,t:"INT",f:frame,lap,vector:vector.toString(16),
    pc:hex5(cpu.physOf(cpu.pc)),pclog:cpu.pc.toString(16),v0e:m[0x0e],x11:m[0x11],y12:m[0x12],
    irq:this.pendingIrq?1:0,nmi:this.pendingNmi?1:0},"INT");
  return iseqProto.call(this,vector); };
const hook=(ph,fn)=>{ const orig=cpu.compiled[ph];
  if(!orig){ miss.push({neg:"no_compiled_fn",ph:hex5(ph)}); return 0; }
  cpu.compiled[ph]=(c)=>{ fn(c,orig); }; return 1; };
const push=(rec,tag)=>{ if(rec.t!==tag||typeof rec.s!=="number"||typeof rec.f!=="number")
    throw new Error("事件字段冲突：期望 t="+tag+" 实得 t="+JSON.stringify(rec.t));
  logs.push(rec); return rec; };
const stkTop=()=>{ const sp=cpu.sp; return [m[0x0100+((sp+1)&0xff)],m[0x0100+((sp+2)&0xff)]]; };
const scal=()=>({v0e:m[0x0e],x11:m[0x11],y12:m[0x12],v04:m[0x04],v05:m[0x05],sp:cpu.sp});
let openR1=false, openR3=false;
/* ── rowinterp 入口 ─────────────────────────────────────────────────────────── */
hook(0x0ae21,(c,orig)=>{ if(inWin(frame)){ openR1=true;
    push(Object.assign({s:seq++,t:"E1",f:frame,lap,stk:stkTop(),
      lo:win(0x00,0x200),hi:win(0x300,0x100),row:win(0x400,0x100)},scal()),"E1"); }
  orig(c); });
/* ── attrjmpi 入口（internal 不重落窗）────────────────────────────────────── */
hook(0x0ae66,(c,orig)=>{ if(inWin(frame)){ const internal=openR1?1:0;
    const rec=Object.assign({s:seq++,t:"E2",f:frame,lap,internal,stk:stkTop()},scal());
    if(!internal){ rec.lo=win(0x00,0x200); rec.hi=win(0x300,0x100); rec.row=win(0x400,0x100); }
    push(rec,"E2"); }
  orig(c); });
/* ── 派发出口 jmpi $AE76 ───────────────────────────────────────────────────── */
hook(0x0ae76,(c,orig)=>{ const es=seq++, on=inWin(frame); const tag=openR1?"T":"DJ";
  if(on&&openR1) openR1=false;
  orig(c);
  if(!on) return;
  push(Object.assign({s:es,t:tag,f:frame,lap,disp:cpu.pc,
    o0e:m[0x0e],o0f:m[0x0f],o10:m[0x10],o11:m[0x11],o12:m[0x12],
    o29:m[0x29],o2a:m[0x2a],o2b:m[0x2b],o2c:m[0x2c]},{}),tag); });
/* ── postdispatch 入口／出口 ───────────────────────────────────────────────── */
hook(0x0ae38,(c,orig)=>{ if(inWin(frame)){ openR3=true;
    push(Object.assign({s:seq++,t:"E3",f:frame,lap,stk:stkTop(),
      lo:win(0x00,0x200),hi:win(0x300,0x100),row:win(0x400,0x100)},scal()),"E3"); }
  orig(c); });
hook(0x0ae65,(c,orig)=>{ const es=seq++, on=inWin(frame)&&openR3;
  let cells=null,X=0;
  if(on){ openR3=false; X=c.x;
    cells=[m[(0x43+X)&0xff],m[(0x4a+X)&0xff],m[(0x03c8+X)&0xffff],m[(0x03e7+X)&0xffff]]; }
  orig(c);
  if(!on) return;
  push({s:es,t:"X3",f:frame,lap,x:X,c43:cells[0],c4a:cells[1],cC8:cells[2],cE7:cells[3],
    postPc:cpu.pc},"X3"); });
/* ── 主循环 ─────────────────────────────────────────────────────────────────── */
for(;frame<N;frame++){
  if(frame<tape.length) ours.bus.setButtons(1,tape[frame]|0);
  const pk=pokes.get(frame); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
}
fs.writeFileSync(arg("--json","/tmp/rowinterp.jsonl"),
  logs.sort((a,b)=>a.s-b.s).map((l)=>JSON.stringify(l)).join("\n")+"\n");
/* ── 汇总 ───────────────────────────────────────────────────────────────────── */
const L=(s="")=>console.log(s);
const cnt=(t)=>logs.filter((l)=>l.t===t).length;
L("# P5c11 记录行解释器三站 实战带采集  tape="+TAPE+" frames="+N+" win="+S0+"-"+S1+"  挂钩缺失="+miss.length);
L("# 挂钩外壳标记＝"+JSON.stringify(shells));
L("");
L("## [Q0] 逐层计数自检（任何一层为 0 ⇒ 先区分「采集失效」与「本带真无样本」：看上游站计数）");
L("  [E1] rowinterp 入口＝"+cnt("E1")+"  [T] rowinterp 派发＝"+cnt("T"));
L("  [E2] attrjmpi 入口＝"+cnt("E2")+"（internal＝"+logs.filter((l)=>l.t==="E2"&&l.internal).length
  +"／external＝"+logs.filter((l)=>l.t==="E2"&&!l.internal).length+"）  [DJ] 独立派发＝"+cnt("DJ"));
L("  [E3] postdispatch 入口＝"+cnt("E3")+"  [X3] 出口＝"+cnt("X3")+"  [INT]＝"+cnt("INT"));
L("");
L("## [Q1] caller 证人（[E1] 栈顶返回址分布：jsr $AE00 ⇒ AE03／jsr $AE1D ⇒ AE20）");
{ const h={}; for(const l of logs.filter((l)=>l.t==="E1"))
    h[l.stk.map((v)=>hex(v)).reverse().join("")]=(h[l.stk.map((v)=>hex(v)).reverse().join("")]||0)+1;
  L("  E1 返回址分布＝"+JSON.stringify(h));
  const h3={}; for(const l of logs.filter((l)=>l.t==="E3"))
    h3[l.stk.map((v)=>hex(v)).reverse().join("")]=(h3[l.stk.map((v)=>hex(v)).reverse().join("")]||0)+1;
  L("  E3 栈顶分布（rts 弹掉 #$AE37 之后的栈顶＝装载臂 jsr 压的原始返回址 $AE02/$AE1F；"
    +"其＋1 必须逐点等于 [X3].postPc ⇒ 完整链栈纪律证人）＝"+JSON.stringify(h3)); }
L("");
L("## [Q2] 派发目的址与 X3 弹回址分布");
{ const hd={}; for(const l of logs.filter((l)=>l.t==="T")) hd[hex(l.disp,4)]=(hd[hex(l.disp,4)]||0)+1;
  L("  [T] 目的 handler 分布＝"+JSON.stringify(hd));
  const hp={}; for(const l of logs.filter((l)=>l.t==="X3")) hp[hex(l.postPc,4)]=(hp[hex(l.postPc,4)]||0)+1;
  L("  [X3] postPc 分布（＝E3 栈顶＋1：$ae03/$ae20＝装载臂返回站。$AE38 是**入口**——"
    +"handler 的 RTS 弹 jsr $AE35 压的 #$AE37 才到达；$AE65 的 RTS 弹的是装载臂的原始返回址）＝"
    +JSON.stringify(hp)); }
L("");
if(miss.length) L("## ⚠ 挂钩缺失清单＝"+JSON.stringify(miss));
