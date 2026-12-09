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
//   v3(=v2+运动内核入参与 24 位坐标第 3 字节：R-MOVE-1 观测前置，P5b6)。
const CONTRACT=arg("--contract","v1");
if(!["v1","v2","v3"].includes(CONTRACT)) throw new Error("--contract v1|v2|v3");
const V2=CONTRACT!=="v1", V3=CONTRACT==="v3";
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
    const a=evByFrame.get(f); if(a)a.push(str); else evByFrame.set(f,[str]); };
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
fs.writeFileSync(outPath,rows.join("\n")+"\n");
console.log("trace frames:",rows.length,"->",outPath);
