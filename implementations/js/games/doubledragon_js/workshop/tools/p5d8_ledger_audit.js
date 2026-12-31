#!/usr/bin/env node
// P5d8a · workshop 校验单台账普查（issue #2 复审 2026-12-31T16:35:54Z「重要限制」第 2 条的正面交账）
//
// 起因：复审指出"P5d6b 只为 p5d5 pack 生成严格清单；其余三十多份 checksums 文件没有同类严格清单，
// 且其中 run/probe 路径有作者本机依赖"。实测面比"三十多份"大得多（见 HANDOFF 第二百二十二段），
// 且旧台账**排版有六种**、注释/散文里还故意留着"修前 sha"⇒ 不能一把梭 sha256sum -c。
//
// 口径六条：
//  ① 只读：不写仓、不改任何旧台账；产物落 $OUT（缺省 mktemp -d），由作者决定是否入库。
//  ② 只认**非注释行**上的机器条目；`#` 开头的 sha 是"修前留档/第二跑对账"，按设计不等于现值
//     ⇒ 只计数（comment_lines / prose_sha_lines），一律不校验、不入清单。
//  ③ 机器条目 = 恰一枚 64hex + 恰一枚路径样 token；枚数不为 1 ⇒ ambiguous，不猜（单列计数）。
//  ④ 路径含非 ASCII（中文散文里的 sha）⇒ not_a_path，不冒充"文件缺失"。
//  ⑤ 现值 = 仓内文件当前字节的 sha256；解析顺序 = workshop 根 → 台账同目录 → 绝对路径原样。
//     绝对路径（作者本机 /tmp/...）与未入库的 run 产物都是**按设计取不到**，分两档登记，不洗成绿。
//  ⑥ "现钉清单" p5d8_current.sha256 只收【仓内相对路径 + 现值相符 + 跨台账同一路径只有一个取值】
//     的条目；冲突/缺失/不符一律排除并进缺口账——**历史台账是过去那一刻的指纹，不是现值钉**。
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const W = process.env.W || path.resolve(__dirname, '..');
const OUT = process.env.OUT || fs.mkdtempSync('/tmp/p5d8_out.XXXXXX');
const sha256 = p => crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex');
const HEX = s => /^[0-9a-f]{64}$/.test(s);
const SIZE = s => /^\d+B?$/.test(s);
const KEYCOL = s => /^[A-Za-z][A-Za-z0-9_-]*:$/.test(s);
const ASCII_PATH = s => /^[*]?[A-Za-z0-9._\/~+-][A-Za-z0-9._\/~*+-]*$/.test(s);
const PATHISH = s => { const t = s.replace(/^\*/, ''); return ASCII_PATH(t) && (t.includes('/') || t.includes('.')) && !SIZE(t); };

// ---------- ① 台账文件普查（workshop 内 basename 含 checksum|sha256 的全部文件）----------
const ledgers = [];
(function walk(d) {
  for (const e of fs.readdirSync(d, { withFileTypes: true }).sort((a, b) => a.name < b.name ? -1 : 1)) {
    if (e.name === '.git' || e.name === 'node_modules') continue;
    // 自指排除：本批产物 basename 含 "sha256"，若不排除，普查会把**自己的清单当台账**，
    // 台账数从 150 变 151 且条目账自增（实测踩过一次：门 1 首跑因此红）。
    if (/^p5d8_/.test(e.name)) continue;
    const p = path.join(d, e.name);
    if (e.isDirectory()) walk(p);
    else if (e.isFile() && /(checksum|sha256)/i.test(e.name)) ledgers.push(path.relative(W, p));
  }
})(W);
ledgers.sort();

// ---------- ② 逐行分类 ----------
const FMT = { F1: 'hex__path', F2: 'sha256_kw__hex__path', F3: 'hex__size__path', F4: 'hex__path__size', F5: 'label__hex__path', F6: 'key__hex__path' };
const entries = [], files = [], ambiguous = [], declareOnly = [];
for (const f of ledgers) {
  const rec = { file: f, lines: 0, comment_lines: 0, prose_sha_lines: 0, prose_other_lines: 0,
                declare_only: 0, ambiguous: 0, F1: 0, F2: 0, F3: 0, F4: 0, F5: 0, F6: 0,
                entry_match: 0, entry_mismatch: 0, not_a_path: 0, miss_abs: 0, miss_uncommitted: 0, outside_repo: 0 };
  const raw = fs.readFileSync(path.join(W, f), 'utf8').split('\n');
  rec.lines = raw.length;
  raw.forEach((line, i) => {
    const L = line.replace(/\r$/, '');
    if (!L.trim()) return;
    if (/^\s*#/.test(L)) { rec.comment_lines++; if (/[0-9a-f]{64}/.test(L)) rec.prose_sha_lines++; return; }
    const tk = L.split(/\s+/).filter(Boolean);
    const hx = tk.filter(HEX);
    if (hx.length === 0) {
      if (KEYCOL(tk[0]) && tk.length > 1) { rec.declare_only++; declareOnly.push(`${f}:${i + 1}  ${tk[0]} ${tk.slice(1).join(' ').slice(0, 140)}`); }
      else rec.prose_other_lines++;
      return;
    }
    if (hx.length > 1) { rec.ambiguous++; ambiguous.push(`${f}:${i + 1}  ${L.trim().slice(0, 160)}`); return; }
    const si = tk.indexOf(hx[0]);
    const cand = [...new Set(tk.filter((t, j) => j !== si && !HEX(t) && t.toLowerCase() !== 'sha256' && !KEYCOL(t) && PATHISH(t)))];
    if (cand.length !== 1) { rec.ambiguous++; ambiguous.push(`${f}:${i + 1}  ${L.trim().slice(0, 160)}`); return; }
    let fmt;
    if (tk[0].toLowerCase() === 'sha256') fmt = 'F2';
    else if (KEYCOL(tk[0])) fmt = 'F6';
    else if (si === 0 && /^\d+$/.test(tk[1] || '')) fmt = 'F3';
    else if (si === 0 && SIZE(tk[tk.length - 1] || '') && tk.length >= 3) fmt = 'F4';
    else if (si === 0) fmt = 'F1';
    else fmt = 'F5';   // 标签在 sha 之前（如 `advL3  <hex>  d_advl3_p1.jsonl`），同样是一条机器条目
    rec[fmt]++;
    entries.push({ ledger: f, line: i + 1, fmt: FMT[fmt], sha: hx[0], path: cand[0].replace(/^\*/, ''), base: path.dirname(f) });
  });
  files.push(rec);
}

// ---------- ③ 现值对账 ----------
// 解析两档：workshop 根相对 → **台账同目录**相对（旧台账里大量 `p5b125_b_2p.json` 这种裸名，真实件在 evidence/ 下）。
// **绝对路径一律不 stat**：那是作者本机 run 产物（/tmp/p163_out/... 之类）。首版这里"绝对路径原样试"，
// 在作者机上真能 stat 到残留 ⇒ resolved 变成 ../.. 逃出仓库、产物随本机状态漂移（沙箱反证 CTRL 因此红）；
// 换一台机器读数就不同 = 不可复现 ⇒ 现在绝对路径直接记 missing_abs_local_tmp，从不看盘。
const resolve = (p, base) => {
  if (path.isAbsolute(p)) return null;
  for (const c of [path.join(W, p), path.join(W, base, p)]) if (fs.existsSync(c) && fs.statSync(c).isFile()) return c;
  return null;
};
const shaSet = new Map();
for (const e of entries) {
  if (/[^ -~]/.test(e.path)) { e.verdict = 'not_a_path'; e.resolved = null; continue; }
  const hit = resolve(e.path, e.base);
  e.resolved = hit ? path.relative(W, hit) : null;
  if (!hit) { e.verdict = path.isAbsolute(e.path) ? 'missing_abs' : 'missing_uncommitted'; }
  else if (!e.resolved || e.resolved.startsWith('..')) { e.verdict = 'outside_repo'; e.resolved = null; }
  else { e.verdict = sha256(hit) === e.sha ? 'match' : 'mismatch'; }
  if (e.resolved && !e.resolved.startsWith('..')) { if (!shaSet.has(e.resolved)) shaSet.set(e.resolved, new Map()); shaSet.get(e.resolved).set(e.sha, (shaSet.get(e.resolved).get(e.sha) || 0) + 1); }
}
for (const r of files) for (const e of entries.filter(x => x.ledger === r.file)) {
  if (e.verdict === 'match') r.entry_match++; else if (e.verdict === 'mismatch') r.entry_mismatch++;
  else if (e.verdict === 'not_a_path') r.not_a_path++;
  else if (e.verdict === 'missing_abs') r.miss_abs++; else if (e.verdict === 'missing_uncommitted') r.miss_uncommitted++;
  else if (e.verdict === 'outside_repo') r.outside_repo++;
}
for (const r of files) {
  const tot = r.F1 + r.F2 + r.F3 + r.F4 + r.F5 + r.F6;
  r.entries_machine = tot;
  r.class = !tot ? (r.declare_only ? 'C_declare_only' : 'C_no_machine_entry')
    : r.entry_mismatch ? 'D_mismatch'
    : (r.miss_abs + r.miss_uncommitted + r.not_a_path + r.outside_repo) ? 'B_partial'
    : (r.F1 === tot ? 'A1_canon_verifiable' : 'A2_noncanon_verifiable');
}

// ---------- ④ 现钉清单（仓内 + 现值相符 + 跨台账单值）----------
const conflicts = [], manifest = new Map();
for (const [p, m] of shaSet) {
  if (m.size > 1) { conflicts.push({ path: p, shas: [...m.keys()].sort(), counts: [...m.keys()].sort().map(k => m.get(k)) }); continue; }
  const [sh] = [...m.keys()]; const abs = path.join(W, p);
  if (fs.existsSync(abs) && sha256(abs) === sh) manifest.set(p, sh);
}
conflicts.sort((a, b) => a.path < b.path ? -1 : 1);
const manifestText = [...manifest.keys()].sort().map(p => `${manifest.get(p)}  ${p}`).join('\n') + (manifest.size ? '\n' : '');

// ---------- ⑤ 落盘（全部确定性排序，无时间戳 ⇒ 重跑逐字节相同）----------
fs.mkdirSync(OUT, { recursive: true });
const verdictSum = S('entry_match') + S('entry_mismatch') + S('not_a_path') + S('miss_abs') + S('miss_uncommitted') + S('outside_repo');
if (verdictSum !== S('entries_machine')) {
  console.error(`自检失败：各档之和 ${verdictSum} ≠ 机器条目数 ${S('entries_machine')} ⇒ 有档漏记账，禁止出产物`);
  process.exit(3);
}
fs.writeFileSync(path.join(OUT, 'p5d8_ledger_census.jsonl'), files.map(r => JSON.stringify(r)).join('\n') + '\n');
fs.writeFileSync(path.join(OUT, 'p5d8_ledger_entries.jsonl'), entries.map(e => JSON.stringify(e)).join('\n') + '\n');
fs.writeFileSync(path.join(OUT, 'p5d8_current.sha256'), manifestText);
function S(k) { return files.reduce((a, r) => a + (r[k] || 0), 0); }
const tally = {
  ledger_files: files.length,
  line_kinds: { comment_lines: S('comment_lines'), prose_sha_lines: S('prose_sha_lines'), prose_other_lines: S('prose_other_lines'),
                declare_only: S('declare_only'), ambiguous: S('ambiguous') },
  machine_formats: Object.fromEntries(Object.values(FMT).map(v => [v, files.reduce((a, r) => a + Object.entries(r).filter(([k, x]) => FMT[k] === v).reduce((y, [, x]) => y + x, 0), 0)])),
  entries_machine: S('entries_machine'),
  entry_verdicts: { match: S('entry_match'), mismatch: S('entry_mismatch'), not_a_path: S('not_a_path'),
                    missing_abs_local_tmp: S('miss_abs'), missing_uncommitted: S('miss_uncommitted'),
                    outside_repo: S('outside_repo'), verdict_sum: verdictSum },
  manifest_paths: manifest.size, cross_ledger_conflicts: conflicts.length,
  ledgers_by_class: Object.fromEntries([...new Set(files.map(r => r.class))].sort().map(k => [k, files.filter(r => r.class === k).length])),
};
fs.writeFileSync(path.join(OUT, 'p5d8_ambiguous.txt'), ambiguous.sort().join('\n') + (ambiguous.length ? '\n' : ''));
fs.writeFileSync(path.join(OUT, 'p5d8_declare_only.txt'), declareOnly.sort().join('\n') + (declareOnly.length ? '\n' : ''));
fs.writeFileSync(path.join(OUT, 'p5d8_tally.json'), JSON.stringify({ tally, cross_ledger_conflicts: conflicts }, null, 1) + '\n');
console.log(JSON.stringify({ tally }, null, 1));
console.log('OUT=' + OUT);
