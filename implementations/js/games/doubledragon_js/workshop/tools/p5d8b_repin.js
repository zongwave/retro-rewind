#!/usr/bin/env node
// P5d8b · 给"跨台账冲突路径"补一份**现值钉**（issue #2 复审 2026-12-31T16:35:54Z「重要限制」第 2 条的收尾）
//
// 为什么需要它：P5d8a 的现钉清单 p5d8_current.sha256 只收"跨台账单值"者，9 条冲突路径被整条排除 ⇒
// 那 9 件（含 gate_installer.js／ci_js_battery.sh 两台承重仪器）当时**没有任何裸格式现值钉**。
// 本工具把它们补上，且刻意做成**派生件**而不是第二份手抄名册：
//   ① 名单来自 p5d8_tally.json 的 cross_ledger_conflicts（不是手挑）；
//   ② 每条 sha 现读盘（不是抄旧台账）；
//   ③ 只写裸格式 `hex␣␣仓内相对路径`，零注释零空行 ⇒ `sha256sum --strict -c` 一条条真吃；
//   ④ 取不到／越界的条目 ⇒ 整批拒绝（rc=3），不产出半份清单。
// 因此：**被钉的文件变了 ⇒ 本门红**（要么重新派生并记账，要么承认漂移），这正是我们要的摩擦。
//
// 用法：OUT=<产物目录> node tools/p5d8b_repin.js      （缺省 mktemp -d；TALLY=<tally.json> 可指重跑件）
// 退出码：0 ok；3 名单里有取不到/越界的路径；2 用法错。
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const W = path.resolve(__dirname, '..');
const OUT = process.env.OUT || fs.mkdtempSync('/tmp/p5d8b_out.XXXXXX');
const TALLY = process.env.TALLY || path.join(W, 'evidence', 'p5d8_tally.json');
fs.mkdirSync(OUT, { recursive: true });
const sha256 = p => crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex');

const j = JSON.parse(fs.readFileSync(TALLY, 'utf8'));
if (!Array.isArray(j.cross_ledger_conflicts)) { console.error('TALLY 缺 cross_ledger_conflicts 数组：' + TALLY); process.exit(2); }
const paths = [...new Set(j.cross_ledger_conflicts.map(c => c.path))].sort();

const rows = [], bad = [];
for (const rel of paths) {
  // 只钉"workshop 内的仓内相对路径"：绝对路径＝作者本机残留（P5d8a D1 的教训），越界路径＝本线无权写
  if (!rel || rel.startsWith('/') || rel.includes('..') || rel.startsWith('.github/')) { bad.push(rel + '（越界/绝对路径）'); continue; }
  const abs = path.join(W, rel);
  if (!fs.existsSync(abs) || !fs.statSync(abs).isFile()) { bad.push(rel + '（仓内无此件）'); continue; }
  rows.push(sha256(abs) + '  ' + rel);
}
if (bad.length) { bad.forEach(b => console.error('拒绝出件：' + b)); process.exit(3); }

const text = rows.join('\n') + '\n';
fs.writeFileSync(path.join(OUT, 'p5d8b_checksums.txt'), text);
console.log('repin paths=' + rows.length + ' out=' + path.join(OUT, 'p5d8b_checksums.txt') + ' tally=' + TALLY);
