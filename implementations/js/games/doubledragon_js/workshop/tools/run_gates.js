"use strict";
/* DD2 一键闸门驱动＝README「验收判据」的机器可执行版（13 条，含两条像素自证）。
 * 与"手边有个 /tmp 串跑脚本"的区别（12-31 仪器自纠后新增）：
 *   1) rc 真判：三条闸门(machine/apu/compile_diff)现在 FAIL 都退非 0，本驱动按 rc 汇总，
 *      任一红 ⇒ 自己退 1；**同时**仍核 stdout 的 PASS 行——rc 绿但缺 PASS 行照样算红
 *      （只信 rc 或只信字，都各自漏放过东西）。
 *   2) 逐帧像素腿自证：带 --buf-every 的每条带都核 stdout 的 `buf checks=<帧数+1>`，
 *      少一枚就说明"逐帧逐像素"只是嘴上说的（N 帧逐帧 N 次 + 终检 1 次）。
 *   3) 口径进仓库：README 的命令与本表同源，长中带短帧数都能调。
 * 用法：node tools/run_gates.js [--frames-long N] [--skip-long] [--buf-every K] [--translated] */
const path=require("path"), {spawnSync}=require("child_process");
const ROOT=path.join(__dirname,"..");
const A=process.argv.slice(2);
const opt=(k,d)=>{ const i=A.indexOf(k); return i>=0?A[i+1]:d; };
const LONG=parseInt(opt("--frames-long","20000"),10);
const SKIP_LONG=A.includes("--skip-long");
const BE=parseInt(opt("--buf-every","1"),10);   // 逐帧像素锁步步长（1＝逐帧；0＝只终检＝旧口径）
const TR=A.includes("--translated");            // 追加翻译层口径
if(!Number.isInteger(LONG)||LONG<1||!Number.isInteger(BE)||BE<0) throw new Error("--frames-long/--buf-every 需要非负整数");

const PX=BE>0?["--buf","--buf-every",String(BE)]:["--buf"];
function mx(name,frames,extra){
  const args=["tools/machine_xcheck.js",String(frames)].concat(PX).concat(extra||[]);
  if(TR) args.push("--translated");
  return {name,frames,args,pass:"MACHINE XCHECK PASS",bufExpect:BE>0?frames+1:null};
}
const GATES=[
 {name:"klaus6502",        args:["_tests/_klaus6502.js"], pass:"PASS: 6502 functional test complete"},
 {name:"apu 3000",         args:["tools/apu_xcheck.js","3000"], pass:"XCHECK PASS"},
 mx("idle boot->title 3000",3000,null),
 mx("script 3600",        3600,["--tape","tapes/tape_script.json"]),
 mx("fuzz 3600",          3600,["--tape","tapes/tape_fuzz.json"]),
 {name:"compile_diff 600", args:["tools/compile_diff.js","600"], pass:"无分歧"},
 mx("compiled 3000",      3000,["--compiled"]),
 mx("compiled script 3600",3600,["--compiled","--tape","tapes/tape_script.json"]),
 mx("compiled fuzz 3600", 3600,["--compiled","--tape","tapes/tape_fuzz.json"]),
].concat(SKIP_LONG?[]:[
 mx("long 20000",         LONG,["--tape","tapes/tape_long.json"]),
 mx("fuzz_long 20000",    LONG,["--tape","tapes/tape_fuzz_long.json"]),
 mx("compiled long 20000",LONG,["--compiled","--tape","tapes/tape_long.json"]),
 mx("compiled fuzz_long 20000",LONG,["--compiled","--tape","tapes/tape_fuzz_long.json"]),
]);

let red=0;
for(const g of GATES){
  const t0=Date.now();
  const r=spawnSync(process.execPath,g.args,{cwd:ROOT,encoding:"utf8",timeout:3600000,maxBuffer:64<<20});
  const out=(r.stdout||"")+(r.stderr||""), rc=r.status===null?-1:r.status, s=Math.round((Date.now()-t0)/1000);
  const problems=[];
  if(rc!==0) problems.push(`rc=${rc}`);
  if(g.pass&&!out.includes(g.pass)) problems.push(`stdout 缺 "${g.pass}"`);
  if(typeof g.bufExpect==="number"){   // 注意：只有像素闸门才有这个键，klaus/apu 是 undefined
    const m=out.match(/buf checks=(\d+)/);
    if(!m) problems.push("stdout 缺 buf checks=");
    else if(parseInt(m[1],10)!==g.bufExpect) problems.push(`buf checks=${m[1]} != ${g.bufExpect}（逐帧像素腿没跑满）`);
    else if(!/frame buffer diff px: 0/.test(out)) problems.push("终检帧缓冲读数缺失或非 0");
  }
  const ok=problems.length===0;
  if(!ok) red++;
  const tail=out.split("\n").filter(Boolean).slice(-2).join(" | ");
  console.log(`[${ok?"OK ":"RED"}] ${g.name.padEnd(24)} ${s}s  ${problems.join(" ; ")||"rc=0 判据齐"}`);
  console.log(`       ${tail}`);
}
console.log(`GATES: ${GATES.length-red}/${GATES.length} OK  (口径: ${BE>0?`逐帧像素 every ${BE}f + 终检`:"只终检帧缓冲"}${TR?" + translated 层":""}${SKIP_LONG?" [skip-long]":""})`);
if(red) process.exitCode=1;
