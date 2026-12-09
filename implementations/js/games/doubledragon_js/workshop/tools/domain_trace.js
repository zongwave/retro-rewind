"use strict";
/* P5 领域轨迹采集器（specs/gamediff dd2-trace/v1）。
 * 从**已验证的零 ROM 复刻运行时**（compiled+idiom，PRG 代码字节抹除——G1 口径）
 * 按输入带逐帧采样领域状态，输出 JSON Lines golden，供 Rust 领域模型对拍。
 * 槽表口径=out-of-band 实证（bot_play.js 头注+实战 6 万帧带验证）：
 *   槽 0=玩家，槽 1..6=敌人/实体，步进 1；
 *   x16 = u16LE($77,x:$80,x)（$80=高字节 ≤3 实证）；y16 = u16LE($89,x:$92,x)；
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
const V2=arg("--contract","v1")==="v2";
const rows=[];
for(let f=0;f<N;f++){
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
  rows.push(JSON.stringify(row));
}
fs.writeFileSync(outPath,rows.join("\n")+"\n");
console.log("trace frames:",rows.length,"->",outPath);
