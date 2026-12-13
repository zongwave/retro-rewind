"use strict";
/* P5b69 辅助：把 idiom 名册里每条已证例程的 name／spans／首址导成 JSON，供证人把
 * 「派发目标的标签」钉回名册区间（C★ 用）。★只导出名册本身，不含任何动态读数；
 * 证人拿到后自己按 phys 查区间，不用工具的字符串标签。
 * 用法: node tools/idiom_spans.js <out.json> */
const path=require("path"),fs=require("fs");
const DD=path.join(__dirname,"..","..");
const rows=require(path.join(DD,"idiom/index.js")).flatMap(d=>d.routines||[]).map((r)=>({
  name:r.name, spans:(r.spans||[]).map(([lo,hi])=>[lo,hi]) }));
const out=process.argv[2]; if(!out) throw new Error("用法: node tools/idiom_spans.js <out.json>");
fs.writeFileSync(out, JSON.stringify({count:rows.length, rows}));
console.log("IDIOM→ "+out+"（"+rows.length+" 条例程）");
