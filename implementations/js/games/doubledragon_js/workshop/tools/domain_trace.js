"use strict";
/* P5 领域轨迹采集器（specs/gamediff dd2-trace/v1）。
 * 从**已验证的零 ROM 复刻运行时**（compiled+idiom，PRG 代码字节抹除——G1 口径）
 * 按输入带逐帧采样领域状态，输出 JSON Lines golden，供 Rust 领域模型对拍。
 * 槽表口径=out-of-band 实证（bot_play.js 头注+实战 6 万帧带验证）：
 *   槽 0=玩家，槽 1..6=敌人/实体，步进 1；
 *   x16 = u16LE($77,x:$80,x)（$80=高字节 ≤3 实证）；y16 = u16LE($89,x:$92,x)；
 * 坐标实为 24 位定点（P5b3 反汇编实锤，$9F30/$9F64 与 $9F4A/$9F7E 三字节进位链）：
 *   X = $80,x : $77,x : $A4,x（hi:mid:frac）  Y = $9B,x : $92,x : $89,x
 *   ⇒ v1/v2 的 xlo/xhi、ylo/yhi 只是**整数投影**，缺低/高第 3 字节；仅比 16 位时亚像素
 *   进位可在若干帧内不可见。v3 起补齐（见下 --contract）。
 *   占用 = $3C,x bit7；$6C,x = 槽状态字节（00-0A 类，slot_classifier 证据）；
 *   $0422 = 场景模式派发门（idiom/scenemode 全族门禁）。
 * 用法: node tools/domain_trace.js --tape tapes/tape_play1.json --frames 4000 --out tapes/trace_play1.jsonl
 */
const fs=require("fs"),path=require("path");
const {Machine}=require("../boards/dd2/machine.js");
const argv=process.argv.slice(2);
const arg=(n,d)=>{const i=argv.indexOf(n);return i>=0?argv[i+1]:d;};
const tapePath=arg("--tape",null); if(!tapePath)throw new Error("--tape required");
const N=parseInt(arg("--frames","4000"),10);
const outPath=arg("--out",null); if(!outPath)throw new Error("--out required");
const tapeDoc=JSON.parse(fs.readFileSync(tapePath,"utf8"));
const tape=tapeDoc.frames;
const pokes=new Map((tapeDoc.pokes||[]).map(p=>[p.frame,p.writes]));
const ours=new Machine(require("./rom_image.js").readRom(argv));
ours.enableCompiled(path.join(__dirname,"../game/gen/dd2.prg.gen.js"),{
  codeConst:path.join(__dirname,"../game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(__dirname,"../game/gen/dd2.code.ranges.json"),
  idiom:require("../../idiom/index.js"),erase:true});
const m=ours.bus.mem;
const hex=(a,n)=>{let s="";for(let i=0;i<n;i++)s+=m[a+i].toString(16).padStart(2,"0");return s;};
// v2 追加采样：运动三件套（idiom slot_motion_tick $8852 doc：门 $0730,x bit4 +
// 节拍 $07C8,x 到点后按 $07CB/$07BF/$07C2 步进，$07CB LSB=方向；$0728 bit5 由步进置位）
// 与手柄寄存器（idiom input 域：read_pad_bits 滚入 $E0/$E1 与 $04/$05，
// pad_merge_fe12 做 $E0|=$04，$FD93 环做 $E0&=~$E2 / $E2=旧 $E0）。
// --contract v1(默认，输出与历史 golden 逐字节同) | v2(=v1+运动三件套+手柄) |
//   v3(=v2+运动内核入参与 24 位坐标第 3 字节：R-MOVE-1 观测前置，P5b6) |
//   v4(=v3+路由索引字节 $43,x 的帧末值与决策时刻读数＋$0316,x 写事件流：装载生命周期的观测前置，P5b53) |
//   v5(=v4+路由索引字节 $43,x 自身的写事件流：给帧末 rt 配独立证人，P5b54) |
//   v6(=v5 的事件全部带全局单调序号线 @n：帧内先后从推断变直证，P5b55)。
const CONTRACT=arg("--contract","v1");
if(!["v1","v2","v3","v4","v5","v6"].includes(CONTRACT)) throw new Error("--contract v1|v2|v3|v4|v5|v6");
const V2=CONTRACT!=="v1", V3=CONTRACT!=="v1"&&CONTRACT!=="v2";
const V4=CONTRACT==="v4"||CONTRACT==="v5"||CONTRACT==="v6", V5=CONTRACT==="v5"||CONTRACT==="v6", V6=CONTRACT==="v6";
// v6：每条事件在**入桶那一刻**领一个全局单调序号（@n）。钩子按真实发生顺序触发，
// 所以入桶序＝时间序；mev/rd/we/rw 共用一条序号线，跨帧也单调。老契约不带此后缀。
let EVN=0; const ORD=()=>V6?("@"+(++EVN)):"";
// v3 追加：运动内核($9E38)的**调用粒度事件流**。动机（P5b6 状态级复算实测两类系统性噪声）：
//   ①vblank 恰落在四臂体两次 JSR 之间时，同一次积分的两轴位移被切进相邻两个帧末；
//   ②$77/$80/$89/$92 另有非内核写手（出生/击退类）。仅按帧末差分复算无法与规则本体分离。
// 观测口径（全部为已证入口，钩子纯观测不消耗周期）：
//   编译产物是「一条指令一个函数」，故入口钩=该例程第一条指令、RTS 钩=末条指令；
//   K 事件在 $9E38 入口指令处采 θ=$030F,槽/d=$0316,槽（槽号=$19）；
//   T 事件在四个变换件($9F30 X+/$9F64 X−/$9F4A Y+/$9F7E Y−)入口记「前值」，在其 RTS
//   ($9F49/$9F7D/$9F63/$9F97)处记「后值」并落 Δ；**仅当栈顶 8 词内含四臂体 JSR 返回址**
//   （$9ECD/9ED0/9ED4/9ED7/9EDB/9EDE/9EE2/9EE5，见下 ARMRET）才记 T——其它调用者不混入本流。
//   归桶口径（P5b6 勘正）：T 按 **RTS 所在帧**归桶，不是入口帧。理由：vblank 可正好落在变换件
//   入口与 RTS 之间，此时本帧末尾**看不到**该次写回（Δ 实际在下一帧末才可见），而帧末采样发生在
//   本帧最后一次 frame() 调用返回处——若按入口帧归桶，跨帧那次的 push 目标行已序列化，事件会被
//   静默丢弃（f3269 型「配对只配到 1 个 T」的真身）。改按 RTS 帧归桶后与帧末采样口径一致，且
//   push 落到已序列化行时直接炸（见 assertLive），观测通道不可能再静默漏事件。
// 规则口径因此与派发时机/其它写手解耦（派发归属=R-MOVE-2/3），且 Δ 是机器实观测，非模型自证。
// 编码：`K槽:θθdd` / `T槽:轴向:θθdd:Δ十进制`，轴向 X+/X-/Y+/Y-；帧内多事件以 ';' 连。
const evByFrame=new Map(); let frame=0; let serialized=-1;
let reentry=0;   // 同轴向未收口又进第二次（pend 覆盖）：必须为 0，否则配对口径不可信
if(V3){
  const cpu=ours.cpu;
  const x24=k=>m[0x80+k]*65536+m[0x77+k]*256+m[0xA4+k];
  const y24=k=>m[0x9B+k]*65536+m[0x92+k]*256+m[0x89+k];
  // 失败要响：往已序列化（行已生成）的帧补事件 = 静默丢失，绝不允许（P5b6 教训）。
  const push=(f,str)=>{ if(f<=serialized) throw new Error("v3 事件落到已序列化帧 f"+f+"(已出到 f"+serialized+")");
    const t=str+ORD(); const a=evByFrame.get(f); if(a)a.push(t); else evByFrame.set(f,[t]); };
  const wordAt=(k)=>(m[0x100|((cpu.sp+2+k)&0xFF)]<<8)|m[0x100|((cpu.sp+1+k)&0xFF)];
  // 四臂→变换件之间可能正好落一次 NMI（把 PCH/PCL/A/Y 压在返回址上面），故只查栈顶一词会漏；
  // 内核内 JSR 深度=1，扫栈顶 8 词足够判定「由四臂调用」且不与 NMI 竞争（f3269 型教训）。
  const fromArm=()=>{ for(let k=0;k<8;k++) if(ARMRET.has(wordAt(k))) return true; return false; };
  // 四臂体内 JSR 变换件的返回址（=JSR 末字节逻辑址，disph 09ecb-09ee6 字节确：
  //  $9ECB/9ED2→$9F30、$9ECE→$9F4A、$9ED5/9EDC→$9F7E、$9ED9/9EE0→$9F64、$9EE3→$9F4A）
  const ARMRET=new Set([0x9ecd,0x9ed0,0x9ed4,0x9ed7,0x9edb,0x9ede,0x9ee2,0x9ee5]);
  const wrap=(ph,fn)=>{ const o=cpu.compiled[ph];
    if(!o) throw new Error("v3 需要已证入口 ph$"+ph.toString(16)+"（idiom 未注册？）");
    cpu.compiled[ph]=(c)=>{ fn(c); return o(c); }; };
  wrap(0x09e38,(c)=>{ const Y=m[0x19];
    push(frame,`K${Y}:${m[0x030F+Y].toString(16).padStart(2,"0")}${m[0x0316+Y].toString(16).padStart(2,"0")}`); });
  const pend=new Map();                                     // 轴向 → 入口快照
  for(const [ph,rts,axis] of [[0x09f30,0x09f49,"X+"],[0x09f64,0x09f7d,"X-"],
                              [0x09f4a,0x09f63,"Y+"],[0x09f7e,0x09f97,"Y-"]]){
    wrap(ph,(c)=>{ const Y=m[0x19];
      if(!fromArm()) return;                                // 非四臂调用者：不混入
      if(pend.has(axis)) reentry++;                         // 覆盖即丢事件：计数，绝不静默
      pend.set(axis,{f:frame,Y,th:m[0x030F+Y],d:m[0x0316+Y],x:x24(Y),y:y24(Y)}); });
    wrap(rts,(c)=>{ const p=pend.get(axis); if(!p)return; pend.delete(axis);
      const dx=x24(p.Y)-p.x, dy=y24(p.Y)-p.y;
      push(frame,`T${p.Y}:${axis}:${p.th.toString(16).padStart(2,"0")}${p.d.toString(16).padStart(2,"0")}`
          +`:${axis[0]==="X"?dx:dy}`); });                 // 归桶=RTS 帧（与帧末采样同口径）
  }
}
/* ── v4 追加（P5b53）：路由索引字节的决策现场 ＋ $0316,x 写事件流 ─────────────
 * 动机（领域线对账表 A-5／A-6，见 evidence/p5b53_trace_v4_channels.md）：
 *   v1..v3 里没有 $43,x（＝已初始化位 bit7 <<7 | handler 路由索引），也没有 $0316,x 的
 *   **写事件**，只有帧末投影。P5b52 的读数证明帧末 dist 改变 ≠ 装载：带 0 窗内
 *   帧末 dist 改变 163 次，而装载块 STA 次数与其不相等（`ph$08681` STA 12 次／值只改 5 次），
 *   所以「装载至多一次」这类转换规则在 v3 上原理上不可对拍。
 * 通道（全部纯观测，不消耗周期；v1/v2/v3 的字段与逐字节输出不动）：
 *   [rt] 帧末 $43..$49 整字节（七槽）——与 [rd] 的决策时刻读数分开口径，不可互换。
 *   [rd] 派发站 ph$080c7 的决策现场：`R<槽>:<ii>`，ii＝该槽 $43,x 整字节（bit7 与低 7 位同源一字节）。
 *        站点选择理由（P5b9/P5b12/P5b52 已证）：$80AD 是扫描环跳板，$080C7 是 `jmp ($29)` 的
 *        handler 分派入口，槽号＝$19；此处读数就是守卫要读的现场。
 *   [we] $0316..$031C 的总线写事件：`W<槽>:<ph$写手>:<pre>><post>`。写手由**有效地址**反解
 *        （同 P5b52 的 B 层口径：从 cpu.pc 往前 1..4 字节找写指令，形态 md 决定 ea 算法）。
 *        反解不出的记 `W<槽>:na:<pre>><post>` 并计数，交付判据要求 0。
 * 归桶：与 v3 同口径——事件按**发生时所在帧**归桶，落进已序列化行直接抛（不允许静默漏事件）。*/
const rdByFrame=new Map(), weByFrame=new Map();
const rwByFrame=new Map();
let v4unres=0, v4rdN=0, v4weN=0, v5unres=0, v5rwN=0;
if(V4){
  const SS=require("./selector_static.js");
  const cpu4=ours.cpu, bus4=ours.bus, mm=ours.bus.mem;
  const H5=(n)=>"ph$"+n.toString(16).padStart(5,"0");
  const push4=(mp,f,str)=>{ if(f<=serialized) throw new Error("v4 事件落到已序列化帧 f"+f+"(已出到 f"+serialized+")");
    const t=str+ORD(); const a=mp.get(f); if(a)a.push(t); else mp.set(f,[t]); };
  const hook4=(ph,fn)=>{ const o=cpu4.compiled[ph];
    if(!o) throw new Error("v4 需要已证站点 ph$"+ph.toString(16)+"（idiom 未注册？）");
    const w=(c)=>{ fn(c,o); }; w.__p5b53=1; cpu4.compiled[ph]=w; };
  hook4(0x080c7,(c,orig)=>{ const slot=mm[0x19];
    if(slot>=0&&slot<7){ v4rdN++; push4(rdByFrame,frame,`R${slot}:${mm[0x43+slot].toString(16).padStart(2,"0")}`); }
    orig(c); });
  const WR=new Set(["sta","stx","sty","inc","dec"]);
  /* 有效地址按写指令自己的寻址形态算（口径同 P5b52 的 B 层）。
   * md==="J"＝($4),Y 间址间接：ea 要读零页指针＋Y；本通道唯一用到它的是 f4 开机填充
   * （ph$1fd7b 对 7 槽写 ff→00，P5b8 名册在册），那段循环里指针不动，读当时内存即可。*/
  const eaOf=(d,x,y)=>{ if(d.md==="z")return d.zp; if(d.md==="X")return (d.zp+x)&0xff;
    if(d.md==="Y")return (d.zp+y)&0xff; if(d.md==="a")return d.abs;
    if(d.md==="A")return (d.abs+x)&0xffff; if(d.md==="B")return (d.abs+y)&0xffff;
    if(d.md==="J")return ((mm[d.zp]|(mm[(d.zp+1)&0xff]<<8))+y)&0xffff; return null; };
  const resolveAt=(ph,addr,x,y)=>{ for(let l=1;l<=4;l++){ const ip=ph-l; if(ip<0)continue;
      const d=SS.dec(ip); if(!d||d.len!==l||!WR.has(d.mn))continue;
      const ea=eaOf(d,x,y); if(ea===null||ea===undefined)continue;
      if(ea!==addr)continue;                       // 有效地址必须正好等于被写的地址才算这一条写指令
      return {ip,txt:d.text}; } return null; };
  const ow4=bus4.write.bind(bus4);
  bus4.write=function(addr,value){
    if(V5&&addr>=0x0043&&addr<=0x0049){        // 路由索引字节自身的写：rt 的独立证人
      const ph=cpu4.physOf(cpu4.pc); const r=resolveAt(ph,addr,cpu4.x,cpu4.y);
      const pre=mm[addr].toString(16).padStart(2,"0"), post=value.toString(16).padStart(2,"0");
      if(!r){ v5unres++; push4(rwByFrame,frame,`I${addr-0x0043}:na:${pre}>${post}`); }
      else { v5rwN++; push4(rwByFrame,frame,`I${addr-0x0043}:${H5(r.ip)}:${pre}>${post}`); } }
    if(addr>=0x0316&&addr<=0x031C){
      const ph=cpu4.physOf(cpu4.pc); const r=resolveAt(ph,addr,cpu4.x,cpu4.y);
      if(!r){ v4unres++; push4(weByFrame,frame,`W${addr-0x0316}:na:${mm[addr].toString(16).padStart(2,"0")}>${value.toString(16).padStart(2,"0")}`); }
      else { v4weN++; push4(weByFrame,frame,`W${addr-0x0316}:${H5(r.ip)}:${mm[addr].toString(16).padStart(2,"0")}>${value.toString(16).padStart(2,"0")}`); } }
    return ow4(addr,value); };
}
const rows=[];
for(let f=0;f<N;f++){
  frame=f;                                    // v3 事件归桶用
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  const row={
    f,
    mode:m[0x0422],
    occ:hex(0x3C,7),           // 占用标志 $3C,0..6
    xlo:hex(0x77,7), xhi:hex(0x80,7),
    ylo:hex(0x89,7), yhi:hex(0x92,7),
    st:hex(0x6C,7)             // 槽状态字节 $6C,0..6
  };
  if(V2){
    row.$420=m[0x0420];
    row.mflg=hex(0x0730,7);    // 运动门（bit4=步进允许）
    row.sflg=hex(0x0728,7);    // 槽标志（bit5=本帧步进了）
    row.beat=hex(0x07C8,7);    // 节拍计数
    row.step=hex(0x07CB,7);    // 步长（LSB=方向）
    row.sacc=hex(0x07BF,7);    // 三件套 1
    row.smag=hex(0x07C2,7);    // 三件套 2（幅值，可负）
    row.pad=hex(0xE0,4);       // $E0..$E3 当前/边沿/历史
    row.pad2=hex(0x04,2);      // $04/$05 锁存副本
    row.inp=tape[f]|0;         // 本帧喂入的带位（A=bit0…Right=bit7）
  }
  if(V3){
    // 运动内核($9E38)入参 + 24 位坐标第 3 字节：帧末采样（P5b4 教训——壳外瞬态采样不可信）。
    row.xfrac=hex(0xA4,7);     // X 亚像素低位（$A4,x += $2F,x 通道）
    row.y3=hex(0x9B,7);        // Y 高字节第 3 段（$9B,x += 进位）
    row.ang=hex(0x030F,7);     // 极坐标角 θ：φ=θ&$3F 查 $9EEF 表，bit6 决定两系数对调，(θ>>4)&$0E 选四臂
    row.dist=hex(0x0316,7);    // 极坐标距离 d：==0 ⇒ $9E38 立即 RTS（P5b5 动态 59/59 零派发）
    row.mev=(evByFrame.get(f)||[]).join(";");   // 本帧内核事件流（无事件=空串）
    if(V4){
      row.rt=hex(0x43,7);      // 帧末路由索引字节（七槽整字节；决策时刻读数在 rd，两者口径不同）
      row.rd=(rdByFrame.get(f)||[]).join(";");
      row.we=(weByFrame.get(f)||[]).join(";");
      if(V5) row.rw=(rwByFrame.get(f)||[]).join(";");   // I<槽>:<ph$写手>:<pre>><post>
    }
    serialized=f;
  }
  rows.push(JSON.stringify(row));
}
if(V3){ // 失败要响：有 d>0 的内核调用却零 T 事件 ⇒ 观测口径失效，绝不产出"看着正常"的空 golden
  // 注：不能用 /K\d+:..(?!00)\b/ —— \b 在 "K2:b005" 的 b0|05 之间不成立，会恒匹配 0 条（自检本身失效）。
  const nK=rows.reduce((n,r)=>n+(JSON.parse(r).mev.split(";").filter(x=>/^K\d+:[0-9a-f]{2}(?!00)/.test(x)).length),0);
  const nT=rows.reduce((n,r)=>n+(JSON.parse(r).mev.split(";").filter(x=>x.startsWith("T")).length),0);
  if(nK>0&&nT===0) throw new Error("v3 观测失效：d>0 的 K 事件 "+nK+" 条但零 T 事件");
  if(reentry) console.error("warn: 同轴向重入 "+reentry+" 次（pend 被覆盖，配对数不可信）");
  console.log("v3 事件：K(d>0)="+nK+" T="+nT+" 重入="+reentry);
}
if(V6){ // 失败要响：事件缺序号线＝本批的观测目的落空，绝不产出"看着正常"的无序号 golden
  // 口径：行内事件按**键分组**串接（mev|rd|we|rw），所以文件序只在同一键内等于时间序；
  // 跨键的时间先后必须比序号，不能比位置。因此自检＝全局唯一＋无空洞＋每个键内严格递增。
  let tok=0, noOrd=0, dup=0, notInc=0, hi=0; const seen=new Set(), lastOf={};
  for(const rj of rows){ const r=JSON.parse(rj); for(const k of ["mev","rd","we","rw"])
    for(const t of String(r[k]||"").split(";").filter(x=>x)){
      const m=/@([0-9]+)$/.exec(t); if(!m){ noOrd++; continue; } const n=+m[1]; tok++;
      if(seen.has(n)) dup++; seen.add(n);
      if(lastOf[k]!==undefined && n<=lastOf[k]) notInc++;
      lastOf[k]=n; if(n>hi) hi=n; } }
  const hole = hi - tok;
  if(noOrd||dup||notInc||hole||tok===0)
    throw new Error("v6 观测失效：缺序号="+noOrd+" 重复="+dup+" 键内非递增="+notInc+" 空洞="+hole+" 事件="+tok);
  console.log("v6 序号线：事件="+tok+" 最大序号="+hi+" 全局唯一=是 键内递增=是 空洞=0");
}
if(V5){ // 失败要响：$43,x 写事件流一条都没采到＝钩子没挂上，rt 依旧无证人，绝不产出"看着正常"的空 golden
  const nI=rows.reduce((n,r)=>n+(JSON.parse(r).rw.split(";").filter(x=>x.startsWith("I")).length),0);
  if(nI===0) throw new Error("v5 观测失效：$43,x 写事件为 0（总线写钩未生效？）");
  console.log("v5 通道：rw(I反解)="+nI+" rw(na反解失败)="+v5unres);
  if(v5unres) console.error("warn: $43,x 写手反解失败 "+v5unres+" 笔（判据要求 0）");
}
if(V4){ // 失败要响：v4 的两条新通道若一条都没采到样本，就是钩子没挂上，绝不产出"看着正常"的空 golden
  const nR=rows.reduce((n,r)=>n+(JSON.parse(r).rd.split(";").filter(x=>x.startsWith("R")).length),0);
  const nW=rows.reduce((n,r)=>n+(JSON.parse(r).we.split(";").filter(x=>x.startsWith("W")).length),0);
  if(nR===0) throw new Error("v4 观测失效：rd 派发事件为 0（派发站钩未生效？）");
  if(nW===0) throw new Error("v4 观测失效：we 写事件为 0（总线写钩未生效？）");
  console.log("v4 通道：rd="+nR+" we(W反解)="+nW+" we(na反解失败)="+v4unres+" 站点计数 rd/we="+v4rdN+"/"+v4weN);
  if(v4unres) console.error("warn: $0316 写手反解失败 "+v4unres+" 笔（判据要求 0）");
}
fs.writeFileSync(outPath,rows.join("\n")+"\n");
console.log("trace frames:",rows.length,"->",outPath);
