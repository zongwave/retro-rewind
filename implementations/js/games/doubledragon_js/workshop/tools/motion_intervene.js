"use strict";
/* P5b10 定点干预实验（因果层第三格；**只用于定机制，不作为 golden 的一部分**）。
 * 为什么必须做：P5b10 离带对照证明本带内不存在『同 $43,x 同 d、仅 $003C,x 不同』的自然正反样本
 * ——带内 $003C,x 的 bit7 对同一(槽,选择子,d)从不翻转（s0/s2/s3 恒置位、s1/s4/s5/s6 恒清零），
 * 观测证据到「扫描门与槽号完全共线」就断了 ⇒ 扫描门的因果作用只能靠干预确立。
 *
 * 三个单变量实验（全部只在目标 (帧,槽) 的**决策窗口内**改一次，并在同帧下一个决策点还原，
 * 使改写只影响那一帧那一个槽，不留永久的机器状态改动）：
 *   A 阻挡：在 ph$0805a(扫描环 LDA $003C,Y 之前)把 $003C,S 清 bit7 ⇒ 预测该帧该槽不再
 *      route_call(ph$08063)、该帧该槽无 $9E38 内核入口，同帧其他槽读数不变。
 *   B 改路由：同点位把 $43,S 换成**非 M** 索引 25($876b state26_gate_876b，bit7 保持) ⇒ 预测
 *      route_call 仍发生(扫描门没动)，但该帧该槽内核入口消失 ⇒ 「路由到哪个 handler」单独决定调用。
 *   C 放行：把恒被阻挡的 s1 的 $003C 置 bit7 ⇒ 预测出现一次本带从未观测过的 route_call，
 *      并伴随一次 **d==0 的内核入口(早返，帧末该槽 x16/y16 与基线逐位相同)**。
 *
 * 进程纪律（本轮踩坑后写死）：**一次运行只起一个 Machine，跑完把事件流 dump 成 JSON**。
 * 早期版本在同一进程里连跑基线+三个 case，结果 enableCompiled 的编译链在多 Machine 下互相
 * 挂钩，基线事件数组被后续 run 追加(2361→5084)，对比结果不可信 ⇒ 现改为 dump/compare 两步，
 * 顺带得到「基线可复现性」这一额外自证。
 * 用法:
 *   node tools/motion_intervene.js --run baseline --frames 6000 --win 3227-6000 --json /tmp/iv_base.json
 *   node tools/motion_intervene.js --run A|B|C    ... --json /tmp/iv_A.json
 *   node tools/motion_intervene.js --compare /tmp/iv_base.json /tmp/iv_A.json
 */
const path=require("path"),fs=require("fs");
const W=path.join(__dirname,"..");
const argv=process.argv.slice(2),arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const M=new Set([0,1,2,8,26,27,56]);
/* 目标样本取自 P5b10 gate 事件流的实际读数（不凭空挑帧）：
 *   A: f3229 s2 sc=$81 hand=1 d=2（route_call 且 M 且 d>0）
 *   B: f3231 s3 sc=$81 hand=2 d=2（同上）
 *   C: f3229 s1 sc=$00 hand=0(∈M,=$81CA 衰减尾) d=0（恒被阻挡的槽） */
const SPEC={A:{f:3229,s:2,addr:s=>0x003c+s,mut:v=>v&0x7f,note:"清 $003C bit7 ⇒ 阻挡该槽本帧"},
            B:{f:3231,s:3,addr:s=>0x0043+s,mut:v=>(v&0x80)|25,restoreHook:{ph:0x0876b,op:0xb5},
               note:"$43,x→25(非 M handler $876b state26_gate)，改在 handler 入口处还原"},
            C:{f:3229,s:1,addr:s=>0x003c+s,mut:v=>v|0x80,note:"置 $003C bit7 ⇒ 放行恒阻挡槽"}};
if(arg("--compare","")!==""){ compare(arg("--compare"),argv[argv.indexOf("--compare")+2]); process.exit(0); }
const RUN=arg("--run",null); if(!RUN) throw new Error("需要 --run baseline|A|B|C 或 --compare a.json b.json");
const spec=RUN==="baseline"?null:SPEC[RUN]; if(!spec&&RUN!=="baseline") throw new Error("未知 case "+RUN);
const N=parseInt(arg("--frames","6000"),10);
const WIN=arg("--win","3227-6000").split(",").map(s=>s.split("-").map(v=>parseInt(v,10)));
const inWin=f=>WIN.some(([a,b])=>f>=a&&f<b);
const tapeDoc=JSON.parse(fs.readFileSync(path.join(W,"tapes/tape_play1.json"),"utf8"));
const tape=tapeDoc.frames, pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const {Machine}=require(path.join(W,"boards/dd2/machine.js"));
const ours=new Machine(require("./rom_image.js").readRom([]));
ours.enableCompiled(path.join(W,"game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(W,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(W,"game/gen/dd2.code.ranges.json"),
  idiom:require("../../idiom/index.js"),erase:true});
const m=ours.bus.mem, cpu=ours.cpu; let frame=0;
const prg=require("./rom_image.js").readRom([]).subarray(16);   // 挂点 opcode 自检用
const ev={run:RUN,frames:N,win:arg("--win","3227-6000"),poke:null,route:[],skip7:[],K:[],snap:[],divNote:null};
const wrap=(ph,on)=>{ const orig=ours.cpu.compiled[ph];
  if(!orig) throw new Error("无编译钩可挂 ph$"+ph.toString(16));
  ours.cpu.compiled[ph]=(c)=>{ on(); return orig(c); }; };
// 干预：决策窗口内改一次
const origRead=ours.cpu.compiled[0x0805a];
ours.cpu.compiled[0x0805a]=(c)=>{
  if(spec && frame===spec.f && cpu.y===spec.s && !ev.poke){
    const a=spec.addr(spec.s), pre=m[a], post=spec.mut(pre)&0xFF;
    m[a]=post; ev.poke={f:frame,slot:spec.s,addr:"$"+a.toString(16),pre:pre.toString(16),post:post.toString(16)}; }
  return origRead(c);};
/* 还原点二选一：默认 ph$0806a(本槽判定结束后的 INY)；若 SPEC 指定 restoreHook，则在
 * **被选中 handler 的入口处**还原——handler 拿到的是原样的状态向量，唯一差异只剩
 * 「路由选中了哪个 handler」，单变量性最强。还原前先读一次当前值：cur 不等于**干预写入的
 * post** 时记 clobber=1(不能与 pre 比，否则干预自己的改写会被误判为 clobber)。clobber=1
 * 不推翻干预帧的即时读数，但分叉之后的次生事件掺了一次人为覆盖，不得用作论据。 */
const restore=(where,ok)=>{
  if(!spec||frame!==spec.f||!ev.poke||ev.poke.restored||!ok) return;
  const a=spec.addr(spec.s), cur=m[a]&0xFF;
  ev.poke.atRestore={where:where,cur:cur.toString(16),
    clobber:(cur!==(parseInt(ev.poke.post,16)&0xFF))?1:0};
  m[a]=parseInt(ev.poke.pre,16); ev.poke.restored=true; };
if(spec&&spec.restoreHook){
  const ph=spec.restoreHook.ph;
  if(prg[ph]!==spec.restoreHook.op) throw new Error("restoreHook 挂点 opcode 自检失败 ph$"
    +ph.toString(16)+" 期望 "+spec.restoreHook.op.toString(16)
    +" 实为 "+prg[ph].toString(16)+"（挂点表与 ROM 漂移，先核 disph 再跑）");
  const o=ours.cpu.compiled[ph];
  if(!o) throw new Error("无编译钩可挂 restoreHook ph$"+ph.toString(16));
  ours.cpu.compiled[ph]=(c)=>{ restore("handler$"+ph.toString(16),m[0x19]===spec.s); return o(c); };
}else{
  const origNext=ours.cpu.compiled[0x0806a];   // INY(本槽判定已结束) ⇒ 同帧还原
  ours.cpu.compiled[0x0806a]=(c)=>{ restore("ph$806a",cpu.y===spec.s); return origNext(c); };
}
/* 口径勘正(自查)：BPL 测的是 **N 不是 Z**。早期版本这里写 cpu.z===0，实际统计的是
   「$003C,Y 非零」而非「bit7=0 被跳过」——本带内两者恰好都等于被路由次数(s0/s2/s3 恒 $81)，
   于是标签与实际含义不符。改为直接读刚被 LDA 载入的那个字节的 bit7，与 gate 模式
   (TAKEN[0x10]===cpu.n===0) 同口径。 */
wrap(0x0805d,()=>{ if(inWin(frame)&&(m[0x003c+cpu.y]&0x80)===0) ev.skip7.push([frame,cpu.y]); });
wrap(0x08063,()=>{ if(inWin(frame)) ev.route.push([frame,cpu.y,m[0x0043+cpu.y]&0x7f]); });
wrap(0x09e38,()=>{ if(inWin(frame)){ const Y=m[0x19];
  ev.K.push([frame,Y,m[0x0316+Y],m[0x030f+Y],m[0x0043+Y]&0x7f]); } });
for(let f=0;f<N;f++){ frame=f;
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  if(inWin(f)){ const row=[]; for(let s=0;s<7;s++) row.push(m[0x77+s]|(m[0x80+s]<<8), m[0x89+s]|(m[0x92+s]<<8));
    ev.snap.push(row); } }
const jOut=arg("--json",null);
if(jOut) fs.writeFileSync(jOut,JSON.stringify({meta:{run:RUN,poke:ev.poke,frames:N,win:ev.win},
  route:ev.route,skip7:ev.skip7,K:ev.K,snap:ev.snap}));
console.log(RUN+": route_call="+ev.route.length+" 跳过(bit7)="+ev.skip7.length+" 内核入口="+ev.K.length
  +"(d>0 "+ev.K.filter(k=>k[2]>0).length+") 采样帧="+ev.snap.length
  +(ev.poke?("  改写="+JSON.stringify(ev.poke)):"")+"  -> "+(jOut||"(未存)"));
function compare(pa,pb){
  const A=JSON.parse(fs.readFileSync(pa,"utf8")), B=JSON.parse(fs.readFileSync(pb,"utf8"));
  /* 有 poke 的一侧视为干预侧；若两侧都有 poke 则只报差异不做因果归类 */
  const base=A.meta.poke?B:A, iv=A.meta.poke?A:B;
  const at=(arr,f,s)=>arr.filter(x=>x[0]===f&&x[1]===s).length;
  const multi=(arr)=>{const t=new Map();for(const x of arr) t.set(x[0]+":"+x[1],(t.get(x[0]+":"+x[1])||0)+1);return t;};
  const dpos=(a)=>a.filter(k=>k[2]>0).length;
  const sum=(a)=>a.reduce((t,x)=>t+ +x.split("\u00d7")[1],0);
  console.log("基线 "+base.meta.run+"  窗口="+base.meta.win+" 帧数="+base.meta.frames
    +"  route="+base.route.length+" 跳过(bit7)="+base.skip7.length+"  K="+base.K.length+"(d>0 "+dpos(base.K)+")");
  console.log("对照 "+iv.meta.run+(SPEC[iv.meta.run]?"("+SPEC[iv.meta.run].note+")":"")
    +"  route="+iv.route.length+" 跳过(bit7)="+iv.skip7.length+"  K="+iv.K.length+"(d>0 "+dpos(iv.K)+")");
  if(base.meta.frames!==iv.meta.frames||base.meta.win!==iv.meta.win)
    { console.log("  warn 两次运行的帧数/窗口不一致，事件数不可直接比较"); return; }
  const win0=+base.meta.win.split("-")[0];
  if(!base.meta.poke&&!iv.meta.poke){
    const same=JSON.stringify(base.route)===JSON.stringify(iv.route)
      &&JSON.stringify(base.K)===JSON.stringify(iv.K)
      &&JSON.stringify(base.skip7)===JSON.stringify(iv.skip7)
      &&JSON.stringify(base.snap)===JSON.stringify(iv.snap);
    console.log("  同配置可复现性自证：route/skip7/K/snap 全部逐字节相等 = "+same);
  }
  const dK=(x,y)=>{const mx=multi(x),my=multi(y),lost=[],gain=[];
    for(const [k,n] of mx) if(n>(my.get(k)||0)) lost.push(k+"\u00d7"+(n-(my.get(k)||0)));
    for(const [k,n] of my) if(n>(mx.get(k)||0)) gain.push(k+"\u00d7"+(n-(mx.get(k)||0)));
    return [lost,gain];};
  let div=-1;
  outer: for(let i=0;i<Math.min(base.snap.length,iv.snap.length);i++)
    for(let c=0;c<14;c++) if(base.snap[i][c]!==iv.snap[i][c]){ div=win0+i; break outer; }
  /* 差异按帧相对**分叉帧**分类：干预帧自身(target)／分叉之前(before，应为 0，否则单变量性根本
   * 不成立)／分叉之后(after，状态已经不同带来的必然次生效应，不能算作牵连)。 */
  const MULT="×";
  /* 注意：多重集差异数组的元素是字符串 "frame:slot×count"，不是数组——取帧号要先拆 MULT。
   * 早期版写 cls(x[0]) 取到的是字符串的第一个字符，帧号永远取成 3，导致全部误判 BEFORE。 */
  const cls=(entry)=>{ const f=+entry.split(MULT)[0].split(":")[0];
    if(iv.meta.poke&&f===iv.meta.poke.f) return "target";
    if(iv.meta.poke&&f<iv.meta.poke.f) return "BEFORE";
    if(div>=0&&f>div) return "after";
    return "around"; };
  for(const [name,ka,kb] of [["route",base.route,iv.route],["K",base.K,iv.K]]){
    const [lost,gain]=dK(ka,kb); const bk={};
    const add=(x,side)=>{ const k=cls(x),n=+x.split(MULT)[1];
      bk[k]=bk[k]||{lost:0,gain:0}; bk[k][side]+=n; };
    for(const x of lost) add(x,"lost");
    for(const x of gain) add(x,"gain");
    const fmt=Object.keys(bk).sort().map(k=>k+"(-"+bk[k].lost+"/+"+bk[k].gain+")").join(" ");
    console.log("  "+name+" 多重集差异：消失 "+sum(lost)+" 个 ["+lost.slice(0,8).join(" ")+"]"
      +"  新增 "+sum(gain)+" 个 ["+gain.slice(0,8).join(" ")+"]");
    console.log("    按帧归类 "+fmt+"   (target=干预帧 after=分叉后次生 BEFORE=分叉前=反证)");
    if(bk.BEFORE) console.log("    warn 存在干预帧之前的差异 ⇒ 干预破坏了单变量性，本次读数不可归因"); }
  if(!iv.meta.poke){
    console.log(div>=0?"  首个 7 槽 x16/y16 帧末读数分叉帧="+div:"  全程 7 槽 x16/y16 帧末读数无差异");
    return; }
  const f=iv.meta.poke.f, s=iv.meta.poke.slot;
  console.log("  干预点 "+JSON.stringify(iv.meta.poke));
  if(iv.meta.poke.atRestore&&iv.meta.poke.atRestore.clobber)
    console.log("    warn 还原时刻该地址已被机器自己改成 $"+iv.meta.poke.atRestore.cur
      +"，还原动作覆盖了一次真实写入(clobber=1) ⇒ 只有**干预帧的即时读数**可归因，之后的次生差异不可解释");
  console.log("  目标 (f"+f+",s"+s+")：route 基线="+at(base.route,f,s)+" 干预后="+at(iv.route,f,s)
    +"   K 基线="+at(base.K,f,s)+" 干预后="+at(iv.K,f,s)
    +"   跳过(bit7) 基线="+at(base.skip7,f,s)+" 干预后="+at(iv.skip7,f,s));
  const argsOf=(arr)=>arr.filter(x=>x[0]===f&&x[1]===s).map(x=>x.length>2?("(d="+x[2]+" th=0x"+x[3].toString(16)+" $43="+x[4]+")"):"").join(" ")||"(无)";
  console.log("  目标帧该槽内核入参：基线="+argsOf(base.K)+"  干预后="+argsOf(iv.K));
  /* 单变量性检查：干预帧本身其他槽的 route/K 计数必须与基线逐槽相等 */
  let collateral=0;
  for(let t=0;t<7;t++){ if(t===s) continue;
    const d=at(base.route,f,t)-at(iv.route,f,t) + at(base.K,f,t)-at(iv.K,f,t);
    if(d!==0){ collateral++; console.log("    warn 同帧其他槽被牵连 s"+t
      +" route "+at(base.route,f,t)+"->"+at(iv.route,f,t)+"  K "+at(base.K,f,t)+"->"+at(iv.K,f,t)); } }
  console.log(collateral===0?"  同帧其余 6 槽 route/K 计数与基线逐槽相等 ⇒ 单变量性成立"
    :"  同帧有 "+collateral+" 个其他槽计数变化 ⇒ 单变量性被破坏，该次干预不可归因");
  console.log(div>=0?"  首个 7 槽 x16/y16 帧末读数分叉帧="+div+"（干预后状态必然分叉；因果判据看上面的即时事件）"
    :"  全程 7 槽 x16/y16 帧末读数无差异");
}
