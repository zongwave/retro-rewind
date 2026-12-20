"use strict";
/* P5b148 解析失败盲扫描器（离线只读，登记器不是裁决器）。
 * 问句来源＝领域线 P5c80 §⑤：比较型断言对"解析失败"是盲的——比较只在字符串/数值相等上成立，
 * 而解析失败常常表现为 undefined/NaN/空集，于是"零命中""零违例"这类读数可能是解析失败而不是观测到零。
 * 本件按类登记候选站点（文件:行:类:原文摘要）。★命中＝待复核，不等于缺陷；
 *   只有 p148_battery.sh 那一格（对分析器注入"只坏形状不坏值"的突变）才产生 CAUGHT/MISSED 裁决。
 * 用法：node tools/p148_parse_audit.js [目录=tools] > evidence/p5b148_parse_audit.json */
const fs = require("fs"), path = require("path");
const ARG = process.argv[2] || "tools";
const DIR = path.isAbsolute(ARG) ? ARG : path.join(__dirname, "..", ARG);
const CLASSES = {
  A_stringifyCompare: { re: /JSON\.stringify\([^)]*\)\s*[=!]==?\s*JSON\.stringify\(/,
    note: "两个对象的 JSON 串就地比较＝键插入顺序进断言（发射顺序变了会红，语义没变也红）" },
  A2_stringifyViaVar: { re: /(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*=\s*JSON\.stringify\(/,
    note: "先串化到变量再比较的第二步形态；本类单看是赋值行，成对判定在下面的第二遍里做（P5b148：C3 pinfail 那个真缺陷就是这个形状，第一版正则整条漏掉）" },
  B_defaultOnParse: { re: /(?:\|\||\?\?)\s*(?:\{\}|\[\]|0)\b/,
    note: "取不到就默认空集/0＝把解析失败折叠成「零」，与「观测到零」同形" },
  C_lookupDeref: { re: /(?:\.find\(|\.get\()[^;]*\)?\s*(?:\.|\[)[\w$]/,
    note: "查表结果未判 undefined 就取字段/直接参与比较" },
  D_parseIntNoRadix: { re: /parseInt\([^,()]*\)/,
    note: "parseInt 无进制参数＝十六进制串按十进制解出 NaN 或错值" },
  E_filterThenCount: { re: /\.filter\([^)]{0,80}(?:test|startsWith|===)[^)]*\)\s*(?:\.(?:length|reduce|map|forEach)|\)\s*\)|of\s)/,
    note: "先按形状筛掉行再计数/求和/逐行处理＝被筛掉的行不产生任何读数（P5b148：for..of 接 filter 的写法第一版漏掉，p147 C0/C5 正是这种）" }
};
const strVar = {};
const hits = [];
const pairHits = [];   // A2 第二遍：同行出现两个"已串化变量"之间的相等/不等比较
for (const f of fs.readdirSync(DIR).filter(f => /\.(js|py)$/.test(f)).sort()) {
  const lines = fs.readFileSync(path.join(DIR, f), "utf8").split("\n");
  lines.forEach((ln, i) => {
    const t = ln.trim();
    if (!t || t.startsWith("//") || t.startsWith("*") || t.startsWith("#")) return;
    for (const [cls, def] of Object.entries(CLASSES)) {
      def.re.lastIndex = 0;
      if (def.re.test(t)) {
        if (cls === "A2_stringifyViaVar") {
          const set = (strVar[f] = strVar[f] || new Set());
          // 一行里可能连着声明两个（const pk=JSON.stringify(..), pe=JSON.stringify(..)）⇒ 全局抓每个 name=JSON.stringify(
          for (const m of t.matchAll(/([A-Za-z_$][\w$]*)\s*=\s*JSON\.stringify\(/g)) set.add(m[1]);
        }
        hits.push({ file: f, line: i + 1, cls, snip: t.slice(0, 120) });
      }
    }
    // A2 成对：这一行里出现 <=>，且两边都在本文件已串化变量集内
    const cm = t.match(/([A-Za-z_$][\w$]*)\s*[=!]==?\s*([A-Za-z_$][\w$]*)/);
    if (cm && strVar[f] && strVar[f].has(cm[1]) && strVar[f].has(cm[2]) && cm[1] !== cm[2])
      pairHits.push({ file: f, line: i + 1, cls: "A_pairCompare", snip: t.slice(0, 120) });
  });
}
hits.push(...pairHits);
const byClass = {}; for (const h of hits) byClass[h.cls] = (byClass[h.cls] || 0) + 1;
const perFile = {}; for (const h of hits) perFile[h.file] = (perFile[h.file] || 0) + 1;
console.log(JSON.stringify({
  schema: "dd2-parse-audit/v1", dir: path.basename(DIR),
  filesScanned: fs.readdirSync(DIR).filter(f => /\.(js|py)$/.test(f)).length,
  classLegend: Object.fromEntries(Object.entries(CLASSES).map(([k, v]) => [k, v.note])),
  byClass, perFile, hits
}, null, 1));
