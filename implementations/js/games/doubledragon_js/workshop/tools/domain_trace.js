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
const rows=[];
for(let f=0;f<N;f++){
  if(f<tape.length) ours.bus.setButtons(1,tape[f]|0);
  const pk=pokes.get(f); if(pk) for(const [a,v] of pk) m[a]=v;
  ours.frame();
  rows.push(JSON.stringify({
    f,
    mode:m[0x0422],
    occ:hex(0x3C,7),           // 占用标志 $3C,0..6
    xlo:hex(0x77,7), xhi:hex(0x80,7),
    ylo:hex(0x89,7), yhi:hex(0x92,7),
    st:hex(0x6C,7)             // 槽状态字节 $6C,0..6
  }));
}
fs.writeFileSync(outPath,rows.join("\n")+"\n");
console.log("trace frames:",rows.length,"->",outPath);
