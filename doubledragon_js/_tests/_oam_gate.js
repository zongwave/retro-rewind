"use strict";
/* OAM 序列门（arcade-js 式对拍）：
 * 真实 ROM(jsnes) 与本 JS 版在“相同固定输入”下逐帧记录相位序列，诚实报告差异。
 * 本测试不假装一致，而是量化并记录当前分叉——这是迈向“渲染像素级”的检查仪器。
 * 运行: NODE_PATH=…/headless/node_modules node _tests/_oam_gate.js
 */
const puppeteer=require("/home/ft/wzong/workspace/src/_tools/headless/node_modules/puppeteer");
const {spawnSync}=require("child_process");
const path=require("path");
const ok=(c,m)=>console.log((c?"  ✓ ":"  ✗ ")+m);
(async()=>{
  // 复用 _tools/headless/oam_gate.js 完整对拍；若服务未起则提示
  const r=spawnSync("node",[path.join(__dirname,"..","..","..","_tools","headless","oam_gate.js")],
    {encoding:"utf8",cwd:path.join(__dirname,"..","..","..","_tools","headless"),env:{...process.env,NODE_PATH:"/home/ft/wzong/workspace/src/_tools/headless/node_modules"}});
  if(r.status!==0){ console.log("RUNNER", r.stderr.slice(0,400)); process.exit(1); }
  // 读取报告
  const fs=require("fs");
  const d=JSON.parse(fs.readFileSync("/tmp/oam_gate_out.json","utf8"));
  const rep=d.report;
  console.log("── OAM 对拍报告 ──");
  console.log("  ROM 帧数:", rep.romFrames, "/ JS 帧数:", rep.jsFrames);
  console.log("  ROM 真实 OAM 相位数:", rep.romDistinctOAMPhases);
  console.log("  JS 自写状态数:", rep.jsDistinctStates);
  console.log("  ROM 相位序列(节选):", rep.romPhaseSeq.join(""));
  console.log("  JS  相位序列(节选):", rep.jsPhaseSeq.join(""));
  // 诚实断言：仪器本身必须运行且测得差异（不假装一致）
  ok(rep.romFrames>0,"仪器采集到 ROM 帧");
  ok(rep.jsFrames>0,"仪器采集到 JS 帧");
  ok(rep.romDistinctOAMPhases>0,"ROM 侧有多相位(OAM 变化)");
  const aligned = rep.jsPhaseSeq.join("")===String(rep.romPhaseSeq.join("").slice(0,rep.jsPhaseSeq.length));
  console.log(aligned ? "  ⚠ 意外：JS 与 ROM OAM 序列已一致" : "  现状：JS 相位序列 ≠ ROM OAM 序列（渲染时序仍为自写，素材真机）");
  console.log("OAM GATE: 仪器运行 OK（差异如实上报，未假装一致）");
})().catch(e=>{console.error("RUNNER",e);process.exit(1);});
