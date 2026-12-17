"use strict";
/* P5b129 量具：`scenestream_walk_a0e8` 的「流→表→$0379」链路逐笔取证。零规则。
 * 静态链（p129 手工解码；dis_span 对 1-byte 伪 op 会错位，勿依赖它）：
 *   入口 ph$0a0e8：JSR $A20F；BCS→rts；装流头 ($2a:$29)＝$d1!=0 ? $A15F : $A17A；
 *   byte=ram[hdr+$065d]：byte<0 → $065e++，若 (byte&7f)>=$065e 则 rts（等待）；否则 $065d++、$065e=0、rts；
 *   byte==#$7F → $065d=0、rts（游标复位）；否则 $19=byte → JSR $A1A3（range test，带内恒不 BCS）；
 *   $0653,($19>>4)=($19&0f)+1；($19&$10)≠0 → $0379 = RAMPTBL($A1EF+($19&0f))；$065d++。
 *   另一支 $A156：range test BCS → $065d++、$0379=#$FF（P5b128 已证六带零执行）。
 * 结局（每次调用）：adv＝W2($0379 支)或 AD(重复耗尽) 之后 cur+1；rst＝R0(7f) 之后 cur→0；hold＝其余（等待支）。
 *   下一次 E0 用上一笔结局预测 cur——预测失配即红（I4）。
 * 钩子（全 phys，pre-hook＝原函数执行前）：E0=0a101 拍 hdr/cur/rep/$d1/mode；E1=0a129（sta $19 之后，A=byte）；
 *   W1=0a14f（sta $0379 之前拍 $19/Y/A）；W2=0a152（inc $065d 之前：对 ram[$0379]==A==ROM 表值＋记行）；
 *   T1=0a156（FF 支，期望零）；R0=0a121；AD=0a112。
 * 恒等式：I1 值律；I2 现场字节==ram[hdr+cur]；I3 头选择==$d1 决定；I4 游标转移；
 *   I5 与 p5b128 件 join（(f,post) 多重集，窗须一致）；I6 T1 零执行；I7 调用时 mode 现读（期望恒 6；零调用不红）。
 * 用法: node tools/p129_scenestream_writer.js --tape=... [--from=] [--frames=] [--mode=idle]
 *        [--p128=<p5b128_w_*.json>] [--mutate=] [--out=]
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
const MUT=arg("mutate","");
const MUTS=["none","tbl_off1","byte_stale","hdr_ign_d1","outcome_swap","frame_from_boot0","rehook_nested"];
if(MUT&&!MUTS.includes(MUT)) throw new Error("未知 --mutate="+MUT);
const H={E0:0x0a101,E1:0x0a129,W1:0x0a14f,W2:0x0a152,T1:0x0a156,R0:0x0a121,AD:0x0a112};
const TBL=0x0a1ef;
let ram=null,cpu=null,m=null,CUR=0,boots=0,ACTIVE=false;
const TOT={};const T=k=>{if(ACTIVE)TOT[k]=(TOT[k]||0)+1;};
const HIST={};const bump=(g,k)=>{if(!ACTIVE)return;const o=HIST[g]=HIST[g]||{};o[k]=(o[k]||0)+1;};
const histSorted=(g,n)=>{const o=HIST[g]||{};return Object.keys(o).sort((a,b)=>o[b]-o[a]||a.localeCompare(b)).slice(0,n||14).reduce((mm,k)=>(mm[k]=o[k],mm),{});};
const DQ={},DUMPS=[],dump=(why,o)=>{if(!ACTIVE)return;DQ[why]=(DQ[why]||0)+1;if(DQ[why]<=6)DUMPS.push(Object.assign({why,f:CUR,boot:boots,dq:DQ[why]},o));};
let ctx=null,prevOutcome=null,prevCur=-1,lastW1=null,lastByteCache=null;
const WROWS=[]; let wseq=0;
const predict=(o)=>MUT==="outcome_swap"?(o==="adv"?"hold":o==="hold"?"adv":o):o;
/* P5b132 勘正（P5b131 §④B 同形缺陷）：cpu.compiled 是 require(DD2_PRG_GEN) 跨 Machine 共享表，
 * 原实现每次 boot() 把上一轮的钩当原件再包一层 ⇒ 编译表钩计数随带内复位次数虚增。
 * 修法＝原件只记一份（模块作用域）；重装＝在原件上重包；发现第三方叠层记 hook_nested。 */
const CO_ORIG=new Map(),CO_OWN=new Map(),DEPTH=new Map();
function inst(ph,k,fn){const cur=cpu.compiled[ph];
  if(typeof cur!=="function") throw new Error("编译表里没有 ph$"+ph.toString(16)+"（钩 "+k+" 装不上）");
  if(CO_ORIG.has(ph)){ if(cur!==CO_ORIG.get(ph)&&cur!==CO_OWN.get(ph)) TOT.hook_nested=(TOT.hook_nested||0)+1; }
  else CO_ORIG.set(ph,cur);
  // base 一律取共享原件（＝P5b131 缺陷本体所在的格上现值），见 p130 同段勘正注释。
  const base=(MUT==="rehook_nested")?cur:CO_ORIG.get(ph);
  const w=(c)=>{fn();return base(c);};
  w.__dd2depth=(base.__dd2depth||0)+1;
  DEPTH.set(ph,Math.max(DEPTH.get(ph)||0,w.__dd2depth));
  CO_OWN.set(ph,w);cpu.compiled[ph]=w;}
function boot(){
  m=new Machine(readRom([]));
  m.enableCompiled(require(GEN),{codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
    ranges:path.join(WS,"game/gen/dd2.code.ranges.json"),erase:true,idiom:MODS});
  ram=m.bus.mem;cpu=m.cpu;boots++;ctx=null;prevOutcome=null;prevCur=-1;lastW1=null;lastByteCache=null;
  inst(H.E0,"E0",()=>{ if(!ACTIVE)return;
    const p=predict(prevOutcome), pc=prevCur, cur=ram[0x65d]&0xff;
    if(p==="adv"&&cur!==pc+1){T("cur_gap");dump("cur_gap",{prev:pc,cur,f:CUR});}
    else if(p==="rst"&&cur!==0){T("rst_no_wrap");dump("rst_no_wrap",{prev:pc,cur,f:CUR});}
    else if(p==="hold"&&cur!==pc){T("hold_moved");dump("hold_moved",{prev:pc,cur,f:CUR});}
    const hdr=ram[0x29]|(ram[0x2a]<<8), rep=ram[0x65e]&0xff, d1=ram[0xd1]&0xff, mode=ram[0x422]&0xff;
    ctx={hdr,cur,rep,d1,mode};
    T("calls"); bump("call_mode",h2(mode)); bump("call_hdr",h4(hdr)); bump("call_d1","d1"+(d1?"!=0":"=0"));
    prevOutcome=null; prevCur=cur;
  });
  inst(H.E1,"E1",()=>{ if(!ACTIVE||!ctx)return; T("reached_byte");
    // CPU 眼中的窗口字节＝SS.P[physOf(log)]（ram[log] 是抹除视图，读出来是 $ff——首跑 14 例假红的真因）
    const la=ctx.hdr+(ram[0x65d]&0xff), lph=cpu.physOf(la), live=lph>=0?SS.P[lph]:-1;
    const b=cpu.a&0xff, expect=(MUT==="byte_stale"&&lastByteCache!==null)?lastByteCache:b;
    if(b!==live){T("byte_stale_live");dump("byte_stale_live",{a:h2(b),live:h2(live),hdr:h4(ctx.hdr),cur:ram[0x65d],livePh:lph>=0?("ph$"+lph.toString(16)):"ram"});}
    if(expect!==live){T("byte_mismatch");dump("byte_mismatch",{expect:h2(expect),live:h2(live),hdr:h4(ctx.hdr),cur:ram[0x65d]});}else T("byte_ok");
    bump("e1_live_ph",lph>=0?("ph$"+(lph&~0xfff).toString(16)):"ram");
    lastByteCache=b;
    const wantHdr=(MUT==="hdr_ign_d1")?0xa15f:(ctx.d1?0xa15f:0xa17a);
    if(ctx.hdr!==wantHdr){T("hdr_mismatch");dump("hdr_mismatch",{hdr:h4(ctx.hdr),d1:ctx.d1});}else T("hdr_ok");
  });
  inst(H.W1,"W1",()=>{ if(!ACTIVE||!ctx)return; T("w1");
    lastW1={f:CUR,b19:ram[0x19]&0xff,Y:cpu.y&0xff,A:cpu.a&0xff,hdr:h4(ctx.hdr),cur:ctx.cur,rep:ctx.rep,mode:ctx.mode,d1:ctx.d1};
  });
  inst(H.W2,"W2",()=>{ if(!ACTIVE||!lastW1)return;
    const y=lastW1.Y, tblBase=(MUT==="tbl_off1")?TBL-1:TBL, want=SS.P[tblBase+y], post=ram[0x379]&0xff;
    const ok=(lastW1.A===want)&&((lastW1.b19&0x10)!==0)&&(y===(lastW1.b19&0x0f))&&(post===lastW1.A);
    if(ok)T("i1_ok");else{T("i1_bad");dump("i1_bad",Object.assign({want:h2(want),post:h2(post)},lastW1));}
    WROWS.push({i:++wseq,f:(MUT==="frame_from_boot0")?0:lastW1.f,cell:"$0379",post:h2(post),
      b19:h2(lastW1.b19),Y:h2(y),tbl:h2(SS.P[TBL+y]),hdr:lastW1.hdr,cur:lastW1.cur,rep:lastW1.rep,
      mode:h2(lastW1.mode),d1:lastW1.d1});
    lastW1=null; prevOutcome="adv";
  });
  inst(H.T1,"T1",()=>{T("t1_ff_path");dump("t1_ff_path",{f:CUR});});
  inst(H.R0,"R0",()=>{T("r0_7f_reset");bump("r0_at_cur",String(ram[0x65d]&0xff));prevOutcome="rst";});
  inst(H.AD,"AD",()=>{T("ad_repeat_exhausted");prevOutcome="adv";});
}
const resolveTape=t=>{for(const c of [t,path.join(WS,t),path.join(process.cwd(),t)])if(fs.existsSync(c))return path.resolve(c);
  throw new Error("找不到 tape："+t);};
const TAPEP=resolveTape(arg("tape","tapes/tape_play1.json"));
const doc=JSON.parse(fs.readFileSync(TAPEP,"utf8"));
const FR=doc.frames||[],POKES=new Map((doc.pokes||[]).map(p=>[p.frame,p.writes])),RESETS=new Set(doc.resets||[]);
const from=parseInt(arg("from","0"),10),frames=parseInt(arg("frames","6000"),10);
boot();
for(let f=0;f<from+frames;f++){
  CUR=f;
  if(RESETS.has(f)){boot();T("boots_in_window");}
  if(f===from)ACTIVE=true;
  m.setButtons(1,(f>=from&&arg("mode","passthrough")==="idle")?0:(FR[f]|0));
  m.frame();
  const pk=POKES.has(f)?POKES.get(f):null;if(pk)for(const w of pk)ram[w[0]]=w[1];
}
let JOIN=null;
if(arg("p128")){ const o=JSON.parse(fs.readFileSync(arg("p128"),"utf8"));
  if(o.window[0]!==from||o.window[1]!==from+frames) throw new Error("join 窗不一致："+JSON.stringify(o.window)+" vs "+JSON.stringify([from,from+frames]));
  const cc=(a)=>a.reduce((mm,x)=>(mm[x]=(mm[x]||0)+1,mm),{});
  const co=cc(WROWS.map(r=>r.f+":"+r.post)), ct=cc(o.rows.filter(r=>r.ip==="ph$0a14f").map(r=>r.f+":"+r.post));
  const keys=[...new Set([...Object.keys(co),...Object.keys(ct)])];
  const bad=keys.filter(k=>(co[k]||0)!==(ct[k]||0));
  JOIN={ours:WROWS.length,theirs:Object.values(ct).reduce((a,v)=>a+v,0),bad};
}
const n=k=>TOT[k]||0;
const FAIL=[];const chk=(id,ok,d)=>{if(!ok)FAIL.push({id,d:d||{}});};
chk("I0_hook_nested",(TOT.hook_nested||0)===0,{nested:TOT.hook_nested||0});
chk("I0b_hook_depth",[...DEPTH.values()].every(d=>d===1),{depth:[...DEPTH].map(([ph,d])=>["ph$"+ph.toString(16),d])});
chk("I1_value_law",n("i1_bad")===0&&n("w1")===n("i1_ok"),{w1:n("w1"),ok:n("i1_ok"),bad:n("i1_bad")});
chk("I2_live_byte",n("byte_mismatch")===0&&n("byte_stale_live")===0&&n("reached_byte")===n("byte_ok"),
  {seen:n("reached_byte"),ok:n("byte_ok"),bad:n("byte_mismatch"),stale:n("byte_stale_live")});
chk("I3_hdr_choice",n("hdr_mismatch")===0&&n("reached_byte")===n("hdr_ok"),{ok:n("hdr_ok"),bad:n("hdr_mismatch")});
chk("I4_cursor_trans",n("cur_gap")+n("rst_no_wrap")+n("hold_moved")===0,
  {gap:n("cur_gap"),noWrap:n("rst_no_wrap"),moved:n("hold_moved")});
if(JOIN) chk("I5_join_p128",JOIN.bad.length===0&&JOIN.ours===JOIN.theirs,JOIN);
chk("I6_no_ff_path",n("t1_ff_path")===0,{t1:n("t1_ff_path")});
chk("I7_mode_always6",n("calls")===0||(HIST.call_mode||{})["06"]===n("calls"),{calls:n("calls"),modes:histSorted("call_mode")});
const OUT={schema:"dd2-p129-scenestream-writer/v1",mutate:MUT||null,tape:path.basename(TAPEP),
  srcSha:crypto.createHash("sha256").update(fs.readFileSync(TAPEP)).digest("hex"),
  from,frames,window:[from,from+frames],mode:arg("mode","passthrough"),boots,
  join:JOIN,totals:TOT,rows:WROWS,
  hist:{call_mode:histSorted("call_mode"),call_hdr:histSorted("call_hdr"),r0_at_cur:histSorted("r0_at_cur"),
    call_d1:histSorted("call_d1"),e1_live_ph:histSorted("e1_live_ph")},
  identities_fail:FAIL,dumps:DUMPS};
if(arg("out")) fs.writeFileSync(arg("out"),JSON.stringify(OUT,null,1));
console.log(JSON.stringify({tape:OUT.tape,window:OUT.window,calls:n("calls"),w1:n("w1"),r0:n("r0_7f_reset"),
  ad:n("ad_repeat_exhausted"),t1:n("t1_ff_path"),join:JOIN?JOIN.ours+"/"+JOIN.theirs+"/bad"+JOIN.bad.length:"(无)",
  fail:FAIL.map(x=>x.id)},null,1));
