"use strict";
// G2 冷块静态证据通道·步骤①：运行时 MMC3 码窗映射普查。
// 跑若干带（--compiled --idiom 同交付形态），收集"每个 8K 物理 bank 是否曾
// 被装入 $8000/$A000/$C000/$E000 任一码窗"。从未装入码窗的物理 bank 上的
// 块不可能被取指执行（该窗口形态在本作证据覆盖内不存在）→ STATIC-DATA 判据。
// 用法: node tools/bankmap_probe.js <frames> <tape.json|-> <out.json>
const fs=require("fs"),path=require("path");
const WS=path.join(__dirname,"..");
const {Machine}=require(path.join(WS,"boards/dd2/machine.js"));
const romBuf=require(path.join(WS,"tools/rom_image.js")).readRom([]);
const MODS=require(path.join(WS,"../idiom/index.js"));
const FR=parseInt(process.argv[2],10);
const tapeP=process.argv[3]; const OUT=process.argv[4];
const tape=tapeP&&tapeP!=="-"?JSON.parse(fs.readFileSync(tapeP,"utf8")).frames:null;
const m=new Machine(romBuf);
m.enableCompiled(require(path.join(WS,"game/gen/dd2.prg.gen.js")),{
  codeConst:path.join(WS,"game/gen/dd2.codeconst.gen.js"),
  ranges:path.join(WS,"game/gen/dd2.code.ranges.json"), erase:true, idiom:MODS});
const seen=[new Set(),new Set(),new Set(),new Set()];
const combo=new Set();
const mmc=m.mmc3;
if(!mmc) throw new Error("找不到 mmc3 句柄");
const snap=()=>{ const p=mmc.prg; for(let i=0;i<4;i++) seen[i].add(p[i]); combo.add(p.join(",")); };
// 每次 PRG 窗口重载都记全量（短命换页不能靠采样抓）；复位初值也记一次。
const origReload=mmc.reloadPrg.bind(mmc);
mmc.reloadPrg=function(){ snap(); return origReload(); };
snap();
for(let f=0;f<FR;f++){ snap(); if(tape&&tape[f]!=null) m.bus.setButtons(1,tape[f]); m.frame(); }
const n8=m.romInfo.prg8k.length; // PRG 8K 数
const mapped=new Set(); for(const s of seen) for(const b of s) mapped.add(b);
const never=[]; for(let b=0;b<n8;b++) if(!mapped.has(b)) never.push(b);
fs.writeFileSync(OUT, JSON.stringify({
  frames:FR, tape:tapeP, perWindow:seen.map(s=>[...s].sort((a,b)=>a-b)),
  combos:combo.size, mapped8k:[...mapped].sort((a,b)=>a-b), neverMapped8k:never,
  instrTick:tick},null,1));
console.log("mapped8k",[...mapped].sort((a,b)=>a-b).join(","),"never",never.join(",")||"none","combos",combo.size);
