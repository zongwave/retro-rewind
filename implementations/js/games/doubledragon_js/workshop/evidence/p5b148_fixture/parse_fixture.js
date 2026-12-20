"use strict";
/* P5b148 扫描器自证夹具：五类各一个已知正样本（不是缺陷演示，是"扫描器还看得见这一类"的正对照）。
 * 电池格 scanner_fixture_selftest 要求五类在这件上各≥1 命中；缺任一类＝扫描器对该类失明，
 * 而它给出的"零命中"就不再是证据。本夹具的存在理由：p147 C3 那个真缺陷第一版两类正则都漏。 */
function A_inline(a, b) { return JSON.stringify(a.obj) === JSON.stringify(b.obj); }          // A_stringifyCompare
function A2_pair(run, exp) {                                                                  // A2_stringifyViaVar ＋ A_pairCompare
  const pk = JSON.stringify(run.pinfail || {}), pe = JSON.stringify(exp.pinfail || {});
  return pk === pe;
}
function B_default(rows, expect) { return (rows.flood || 0) === (expect.flood || 0); }        // B_defaultOnParse
function C_lookup(map, key) { return map.get(key).n; }                                        // C_lookupDeref
function E_filter(rows, pins) {                                                               // E_filterThenCount（for..of 接 filter 的写法）
  let sum = 0; for (const c of rows.filter(c => /^[0-9a-f]+$/.test(c.ph))) sum += c.n;
  return sum === pins.total;
}
module.exports = { A_inline, A2_pair, B_default, C_lookup, E_filter };
