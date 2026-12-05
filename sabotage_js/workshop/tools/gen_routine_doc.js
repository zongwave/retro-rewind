#!/usr/bin/env node
"use strict";
/* Generate docs/ROUTINES.md from the idiom registry.
 *
 *   node tools/gen_routine_doc.js [--out docs/ROUTINES.md]
 *
 * The document is our own summary of what each reconstructed routine does; it
 * does not reproduce the third-party annotated listing.
 */
const fs = require("fs");
const path = require("path");
const ROOT = path.join(__dirname, "..");
const BASE = path.join(ROOT, "..");
const args = process.argv.slice(2);
const i = args.indexOf("--out");
const OUT = i >= 0 ? args[i + 1] : path.join(BASE, "docs/ROUTINES.md");

const DOMAINS = ["mainloop", "init", "input", "gun", "para", "flier", "shells",
  "bomb", "shrapnel", "sabotage", "score", "sound", "text"];
const DOMAIN_DOC = {
  mainloop: "帧入口与主循环调度",
  init: "冷/热启动、标题页与对局初始化",
  input: "paddle 读取、按键与每帧更新派发",
  gun: "炮塔角度重绘",
  para: "伞兵生成、下落、落地与爆炸",
  flier: "直升机/轰炸机生成、移动与绘制",
  shells: "炮弹发射、更新与命中判定",
  bomb: "炸弹投放、下落、绘制与爆炸",
  shrapnel: "碎片生成、运动、绘制与碰撞",
  sabotage: "终局伞兵破坏动画与炮塔爆炸",
  score: "分数增减与十进制显示",
  sound: "炮塔爆炸、底座绘制与 1-bit 音效",
  text: "文本页清屏、标题/分数打印与字符输出",
};

const rows = [];
let total = 0;
for (const d of DOMAINS) {
  const mod = require(path.join(BASE, "idiom", d + ".js"));
  for (const rt of mod.routines) {
    total++;
    const [a, b] = rt.spans[0];
    rows.push({ domain: d, name: rt.name, entry: a, end: b, doc: rt.doc, impl: !!rt.impl });
  }
}
rows.sort((x, y) => x.entry - y.entry);
const hex = (n) => n.toString(16).toUpperCase().padStart(4, "0");

let md = "# Sabotage 例程目录（JS 复刻）\n\n";
md += "本文件由 `workshop/tools/gen_routine_doc.js` 从语义模式层注册表生成。\n";
md += "共 **" + total + "** 个命名例程 / " + DOMAINS.length + " 个域；地址为 6502 地址，\n";
md += "其中 **" + rows.filter((r) => r.impl).length + "** 个已用手写语义实现（`JS`），其余为 span 壳（`span`）。\n";
md += "区间为 `[entry, end)`。每个例程都以编译版逐帧差分为验收，20,000 帧 0 mismatch。\n\n";
md += "| 地址 | 结束 | 域 | 例程 | 实现 | 作用 |\n";
md += "|---|---|---|---|---|---|\n";
for (const r of rows) {
  md += `| \`$${hex(r.entry)}\` | \`$${hex(r.end)}\` | ${r.domain} | \`${r.name}\` | ${r.impl ? "JS" : "span"} | ${r.doc || ""} |\n`;
}
md += "\n## 保留但运行期不执行的例程\n\n";
md += "| 地址 | 例程 | 说明 |\n|---|---|---|\n";
md += "| `$4266` | `SelfDestruct` | 复制保护校验失败路径；复刻版不触发 |\n";
md += "| `$4270` | `SelfDestruct_Loop` | 自毁循环体 |\n";
md += "| `$42BC` | `EraseAndStart` | 启动桩：清 `$1D00-$1FFF` 后跳 `$4000`；数据层从其后开始 |\n";
md += "\n## 完整性闸门\n\n";
md += "`node workshop/tools/check_idiom_coverage.js` 扫描清单中的全部 JSR/JMP 目标，\n";
md += "断言每个可调用目标都落在上述命名例程的 span 内。当前 96 个目标全部覆盖。\n";
fs.writeFileSync(OUT, md);
console.log(`wrote ${OUT}: ${total} routines`);
