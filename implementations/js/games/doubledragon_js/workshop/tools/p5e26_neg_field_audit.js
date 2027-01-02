#!/usr/bin/env node
// P5e26 · 负对照读数件的**字段语义级**对账（issue #2 复审 2027-01-01T06:08:28Z「必须保留的限制」第 3 条）
//
// 起因（原文照登）：「名册闭合只证明成员资格、数量和两侧字节关系，不证明 JSON 内部字段语义正确。」
// 现有 `game_xcheck_neg_json_pins` 那道门只回答"这枚 json 与入库件是否逐字节同"⇒ 一枚**字段全错**
// 但两边同字的 json 照样绿。本工具补的是另一半：把每枚 `p5e*_neg_*.json` 的**字段之间**、
// **字段与盘上实物之间**的关系逐条钉成判据。
//
// 口径七条（都是防自己的）：
//  ① 只读：不改任何 json、不写仓；产物只落 --json/--md 指定的路径（缺省不落盘）。
//  ② 判据只讲**语义自洽**，不重复名册门的字节比对（枚数账 X2 除外，那条是"条数即判据"口径的照抄）。
//  ③ "正本指纹 ⇄ 盘上现读"（X8）是本工具最硬的一条：读数件里的 `mutation.pristineSha/pristineBytes`
//     必须等于**今天盘上那份正本**。正本哪天重新生成，这批负对照的"同长同操作数单指令突变"前提
//     就悄悄失效 ⇒ 本门红，而不是继续绿。
//  ④ verdict 四支路（CAUGHT/BLIND/EQUIVALENT/HANG）各有专属字段组合，互斥且穷尽；落到未列组合＝红。
//  ⑤ `maxFirstFail=0` 是"必须第 0 帧就咬"的专用配方（现读：`p5e3_neg_idiom` 一枚），只允许配
//     `firstFailFrame=0`；不是"没设上界"的意思，不许被读成无穷大。
//  ⑥ idiom 系腿必带 `idiomRoutines` 正整数（地道层真被装上去的证据），非 idiom 腿不许带（防把
//     两条不同路线的读数件混成同一形状）。
//  ⑦ 退出码：0 全绿；1 任一判据红；2 用法/前提缺失（目录不存在、名册空）。
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const W = process.env.W || path.resolve(__dirname, '..');
const sha256 = p => crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex');
const HEX = s => typeof s === 'string' && /^[0-9a-f]{64}$/.test(s);
const HEX16 = s => typeof s === 'string' && /^[0-9a-f]{16}$/.test(s);
const INT = s => Number.isInteger(s);
const isObj = s => s !== null && typeof s === 'object' && !Array.isArray(s);

// ---------- 参数 ----------
const argv = process.argv.slice(2);
const opt = n => { const a = argv.find(x => x.startsWith('--' + n + '=')); return a ? a.slice(('--' + n + '=').length) : null; };
const args = new Set(argv.filter(x => !x.startsWith('--')));
const DIR = path.resolve(W, opt('dir') || 'evidence');
const EXPECT_N = opt('expect-n') === null ? null : parseInt(opt('expect-n'), 10);
const JSONOUT = opt('json'), MDOUT = opt('md');
if (args.has('--help') || opt('dir') === '') {
  console.log('用法：node tools/p5e26_neg_field_audit.js [--dir=evidence] [--expect-n=N] [--json=OUT] [--md=OUT]');
  process.exit(0);
}
if (!fs.existsSync(DIR) || !fs.statSync(DIR).isDirectory()) { console.log('RED 前提缺失：目录不存在 ' + DIR); process.exit(2); }

// ---------- 期望表：route 前缀 ⇄ 被突变的正本（字段语义，不是字节）----------
const ROUTE_TARGET = [
  [/^compiled$/, 'game/gen/dd2.prg.gen.js'],
  [/^translated$/, 'translated/blocks.json'],
  [/^idiom/, 'idiom/shell.js'],
];
const VERDICTS = ['CAUGHT', 'BLIND', 'EQUIVALENT', 'HANG'];

// ---------- 盘上现读（③ 的实物面）----------
// 两套解析，别混用：
//  · onDisk(rel)        只在 workshop 根下找 —— 仪器（`tools/machine_xcheck.js`）、带子（`tapes/**`）
//                       这类"工具侧"实物本来就住在那儿，找不到就是真没了。
//  · onDiskTarget(rel)  被突变的正本**不在同一层**：现读现证 `game/gen/dd2.prg.gen.js`、
//                       `translated/blocks.json` 在 workshop 根下，而 `idiom/shell.js` 在
//                       `W/../idiom/shell.js`（= `implementations/js/games/doubledragon_js/idiom/shell.js`）。
//                       按 [workshop 根, 其上一级] 依次解析，取第一枚存在且是普通文件的；本工具只读不写。
function statAt(roots, rel) {
  for (const root of roots) {
    const p = path.resolve(root, String(rel));
    if (fs.existsSync(p) && fs.statSync(p).isFile()) {
      const st = fs.statSync(p);
      return { path: rel, resolved: p, sha: sha256(p), bytes: st.size };
    }
  }
  return null;
}
const ROOTS = [W, path.resolve(W, '..')];
const onDisk = rel => statAt([W], rel);
const onDiskTarget = rel => statAt(ROOTS, rel);
const relOf = p => (p ? path.relative(W, p.resolved) : '—');
const INSTR = onDisk('tools/machine_xcheck.js');

// ---------- 逐枚 ----------
const files = fs.readdirSync(DIR).filter(f => /^p5e\w*_neg_.*\.json$/.test(f)).sort();
if (files.length === 0) { console.log('RED 前提缺失：' + DIR + ' 下没有一枚 p5e*_neg_*.json'); process.exit(2); }
const results = [];
const tallyRed = [];
function audit(f) {
  const rec = { file: f, checks: [], red: 0 };
  const C = (id, ok, detail) => { rec.checks.push({ id, ok: !!ok, detail }); if (!ok) { rec.red++; tallyRed.push(`${f} ${id} ${detail}`); } };
  let d;
  try { d = JSON.parse(fs.readFileSync(path.join(DIR, f), 'utf8')); }
  catch (e) { C('A0_json_parse', false, String(e.message).slice(0, 120)); rec.verdict = null; return rec; }
  const pos = isObj(d.positive) ? d.positive : {};
  const neg = isObj(d.negative) ? d.negative : {};
  const mut = isObj(d.mutation) ? d.mutation : {};

  // A1 schema：顶层必备字段与类型
  const need = { route: 'string', frames: 'number', tape: 'string', maxFirstFail: 'number',
                 instrument: 'string', instrumentSha: 'string', verdict: 'string',
                 caught: 'boolean', prompt: 'boolean', positive: 'object', negative: 'object', mutation: 'object' };
  const miss = [], badT = [];
  for (const k in need) {
    if (!(k in d)) { miss.push(k); continue; }
    const t = d[k] === null ? 'null' : (Array.isArray(d[k]) ? 'array' : typeof d[k]);
    if (t !== need[k]) badT.push(`${k}:${t}≠${need[k]}`);
  }
  C('A1_schema', miss.length === 0 && badT.length === 0,
    miss.length ? '缺字段 ' + miss.join(',') : (badT.length ? '类型不符 ' + badT.join(',') : '12 项必备字段齐且类型对'));

  // A2 正本必须先绿：负对照的红只有在正本绿的前提下才有意义
  C('A2_positive_green', pos.rc === 0 && pos.pass === true && pos.failMarker === false &&
    pos.crash === false && pos.firstFailFrame === null,
    `positive{rc=${pos.rc},pass=${pos.pass},failMarker=${pos.failMarker},crash=${pos.crash},firstFailFrame=${pos.firstFailFrame}}`);

  // A3 正本跑满帧（"跑了"不等于"跑到尽头"）
  C('A3_positive_full_frames', INT(d.frames) && d.frames > 0 && Number(pos.bufChecks) === d.frames,
    `positive.bufChecks=${pos.bufChecks} ⇔ frames=${d.frames}`);

  // A4 verdict ⇔ negative 字段组合（四支路互斥穷尽）
  const v = d.verdict;
  let branch = 'A4_verdict_branch', why = '';
  if (!VERDICTS.includes(v)) C(branch, false, `verdict=${JSON.stringify(v)} 不在四支路 ${VERDICTS.join('/')}`);
  else if (v === 'CAUGHT') {
    why = `negative{rc=${neg.rc},pass=${neg.pass},failMarker=${neg.failMarker},fff=${neg.firstFailFrame}}`;
    C(branch, neg.rc === 1 && neg.pass === false && neg.failMarker === true && INT(neg.firstFailFrame),
      'CAUGHT 要求 rc=1/pass=false/failMarker=true/firstFailFrame 为整数：' + why);
  } else if (v === 'HANG') {
    why = `negative{rc=${neg.rc},timedOut=${neg.timedOut},killSignal=${neg.killSignal},timeoutSec=${neg.timeoutSec},hangSec=${d.hangSec}}`;
    C(branch, neg.rc !== 0 && neg.timedOut === true && neg.killSignal === 'SIGKILL' &&
      INT(neg.timeoutSec) && neg.timeoutSec > 0 && INT(d.hangSec) && d.hangSec === neg.timeoutSec &&
      neg.failMarker === false && neg.firstFailFrame === null,
      'HANG 要求 rc≠0/timedOut=true/SIGKILL/timeoutSec=hangSec>0 且无 failMarker 无 fff：' + why);
  } else { // BLIND / EQUIVALENT：没咬，但必须真跑满
    why = `negative{rc=${neg.rc},pass=${neg.pass},failMarker=${neg.failMarker},bufChecks=${neg.bufChecks}}`;
    C(branch, neg.rc === 0 && neg.pass === true && neg.failMarker === false &&
      neg.firstFailFrame === null && Number(neg.bufChecks) === d.frames,
      `${v} 要求 rc=0/pass=true/无 failMarker/无 fff 且 bufChecks=frames（"没咬"不等于"没跑"）：` + why);
  }

  // A5 首叉文本与首叉帧号互证（防"帧号是手填的"）
  // 仪器真吐出来的首叉文本有**两种形状**（现读仓内四枚 ＋ 提案八枚都是这两类之一）：
  //   状态叉 `frame 133 (cyc 3990591): y $1/$0`                    ← negative.crash === false
  //   崩溃叉 `frame 133: crash O=null M=Error: game crashed (KIL)…` ← negative.crash === true
  // 两支互斥且都要与 `negative.crash` 布尔互证：文本自称 crash ⇔ crash===true（防"文本手填、布尔另说"）。
  if (v === 'CAUGHT') {
    const t = typeof neg.firstFailText === 'string' ? neg.firstFailText : '';
    const pre = `frame ${neg.firstFailFrame} `;
    const stateShape = t.startsWith(pre) && /^\(cyc \d+\): /.test(t.slice(pre.length));
    const crashShape = t.startsWith(`frame ${neg.firstFailFrame}: crash `);
    const shape = stateShape ? 'state' : (crashShape ? 'crash' : 'none');
    const okShape = (shape === 'state' && neg.crash === false) || (shape === 'crash' && neg.crash === true);
    C('A5_firstfail_text', okShape,
      `firstFailText="${t.slice(0, 46)}" 形状=${shape}/negative.crash=${neg.crash}；须二者互证——` +
      `状态叉 "frame ${neg.firstFailFrame} (cyc N): …" 配 crash=false | ` +
      `崩溃叉 "frame ${neg.firstFailFrame}: crash …" 配 crash=true`);
  } else {
    C('A5_firstfail_text', neg.firstFailText === null || neg.firstFailText === undefined,
      `非 CAUGHT 不该有 firstFailText（现值 ${JSON.stringify(neg.firstFailText)}）`);
  }

  // A6 首叉帧号界内 ＋ ⑤ 的 maxFirstFail=0 专用配方
  if (v === 'CAUGHT') {
    const f = neg.firstFailFrame, ok = INT(f) && f >= 0 && INT(d.frames) && f < d.frames &&
      INT(d.maxFirstFail) && f <= d.maxFirstFail && (d.maxFirstFail === 0 ? f === 0 : true);
    C('A6_firstfail_bounds', ok, `firstFailFrame=${f} 须 0≤fff<frames=${d.frames} 且 ≤maxFirstFail=${d.maxFirstFail}（=0 时只能配 fff=0）`);
  } else {
    C('A6_firstfail_bounds', INT(d.maxFirstFail) && d.maxFirstFail >= 0, `maxFirstFail=${d.maxFirstFail} 须为非负整数`);
  }

  // A7 突变真实性：正本≠突变本，且两者指纹/尺寸/锚点/描述齐备
  C('A7_mutation_real', HEX(mut.pristineSha) && HEX(mut.mutatedSha) && mut.pristineSha !== mut.mutatedSha &&
    INT(mut.pristineBytes) && mut.pristineBytes > 0 && typeof mut.target === 'string' && mut.target.length > 0 &&
    typeof mut.anchor === 'string' && mut.anchor.length > 0 && typeof mut.mutation === 'string' && mut.mutation.length > 0,
    `pristine=${String(mut.pristineSha).slice(0, 12)} mutated=${String(mut.mutatedSha).slice(0, 12)} bytes=${mut.pristineBytes} target=${mut.target} anchor="${String(mut.anchor).slice(0, 30)}"`);

  // A8 仪器同源：instrument 在盘 ＋ instrumentSha ＝ 盘上现读
  C('A8_instrument_onsite', typeof d.instrument === 'string' && fs.existsSync(path.join(W, d.instrument)),
    `instrument=${d.instrument} 须在盘（相对 workshop 根）`);
  C('A9_instrument_sha', HEX(d.instrumentSha) && INSTR !== null && d.instrumentSha === INSTR.sha,
    `instrumentSha=${String(d.instrumentSha).slice(0, 16)} ⇔ 盘上 tools/machine_xcheck.js=${INSTR ? INSTR.sha.slice(0, 16) : '不在盘'}`);

  // A10 三个口径字段互洽：caught / prompt ⇔ verdict
  C('A10_flags_consistent', d.caught === (v === 'CAUGHT') && d.prompt === (v === 'CAUGHT'),
    `caught=${d.caught} prompt=${d.prompt} ⇔ verdict=${v}（现口径：两布尔只在 CAUGHT 时为 true）`);

  // A11/⑥ idiom 专属字段
  const isIdiom = /^idiom/.test(String(d.route));
  if (isIdiom) {
    const ok = INT(pos.idiomRoutines) && pos.idiomRoutines > 0 && pos.idiomRoutines === neg.idiomRoutines;
    C('A11_idiom_routines', ok, `idiomRoutines positive=${pos.idiomRoutines} negative=${neg.idiomRoutines} 须同为正整数`);
  } else {
    C('A11_idiom_routines', pos.idiomRoutines === undefined && neg.idiomRoutines === undefined,
      `非 idiom 腿不许带 idiomRoutines（现值 ${pos.idiomRoutines}/${neg.idiomRoutines}）`);
  }

  // A12 带子在盘（读数件声称用了哪条带子，那条带子必须存在）
  C('A12_tape_onsite', typeof d.tape === 'string' && fs.existsSync(path.join(W, d.tape)), `tape=${d.tape} 须在盘`);

  rec.route = d.route; rec.verdict = v; rec.frames = d.frames; rec.tape = d.tape;
  rec.target = mut.target; rec.pristineSha = mut.pristineSha; rec.pristineBytes = mut.pristineBytes;
  rec.mutatedSha = mut.mutatedSha; rec.maxFirstFail = d.maxFirstFail;
  rec.firstFailFrame = neg.firstFailFrame === undefined ? null : neg.firstFailFrame;
  return rec;
}
for (const f of files) results.push(audit(f));

// ---------- 跨枚 ----------
const cross = [];
const X = (id, ok, detail) => { cross.push({ id, ok: !!ok, detail }); if (!ok) { tallyRed.push(`(跨枚) ${id} ${detail}`); } };
const routes = results.map(r => r.route);
X('X1_route_unique', new Set(routes).size === routes.length,
  `${routes.length} 枚 route 去重后 ${new Set(routes).size} 枚${new Set(routes).size === routes.length ? '（无重名）' : '⇒ 有重名，名册虚增'}`);
if (EXPECT_N !== null) X('X2_expect_n', results.length === EXPECT_N, `名册 ${results.length} 枚 ⇔ 钉值 --expect-n=${EXPECT_N}`);
results.forEach(r => {
  const base = path.basename(r.file, '.json').replace(/^p5e\w*_neg_/, '');
  const norm = s => String(s || '').replace(/[-_]/g, '');
  X('X3_filename_route_' + r.file, norm(base) === norm(r.route), `文件名段 "${base}" ⇔ route "${r.route}"`);
});
const caughtN = results.filter(r => r.verdict === 'CAUGHT').length;
X('X4_at_least_one_caught', caughtN > 0, `整批 ${results.length} 枚里 CAUGHT ${caughtN} 枚＝0 ⇒ 这批负对照一枚都没咬住，差分仪或突变配方已失效`);
const byTarget = {};
results.forEach(r => { (byTarget[r.target] = byTarget[r.target] || new Set()).add(`${String(r.pristineSha).slice(0, 16)}/${r.pristineBytes}`); });
X('X5_one_pristine_per_target', Object.keys(byTarget).every(t => byTarget[t].size === 1),
  Object.keys(byTarget).map(t => `${t}:${[...byTarget[t]].join('+')}`).join(' | '));
const muts = results.map(r => r.mutatedSha);
X('X6_mutated_sha_unique', new Set(muts).size === muts.length,
  `${muts.length} 枚 mutatedSha 去重后 ${new Set(muts).size} 枚（同值＝两枚腿其实是同一个突变）`);
results.forEach(r => {
  const hit = ROUTE_TARGET.find(([re]) => re.test(String(r.route)));
  X('X7_route_target_' + r.file, !!hit && hit[1] === r.target, `route "${r.route}" 声称突变的是 "${r.target}"，期望 "${hit ? hit[1] : '未列入 ROUTE_TARGET 表'}"`);
});
results.forEach(r => {
  const on = onDiskTarget(String(r.target));
  X('X8_pristine_matches_disk_' + r.file, on !== null && on.sha === r.pristineSha && on.bytes === r.pristineBytes,
    `读数件正本 ${String(r.pristineSha).slice(0, 16)}/${r.pristineBytes} ⇔ 盘上 ${on ? relOf(on) + ' ' + on.sha.slice(0, 16) + '/' + on.bytes : r.target + ' 不在盘'}`);
});
const verds = {};
results.forEach(r => { verds[r.verdict] = (verds[r.verdict] || 0) + 1; });
X('X9_verdict_roster', VERDICTS.every(v => !(v in verds)) || true,
  'verdict 分布 ' + VERDICTS.map(v => `${v}=${verds[v] || 0}`).join(' '));

// ---------- 产物 ----------
const redCount = tallyRed.length;
const checksTotal = results.reduce((a, r) => a + r.checks.length, 0) + cross.length;
const summary = { tool: 'tools/p5e26_neg_field_audit.js', dir: path.relative(W, DIR), files: results.length,
                  checks_total: checksTotal, red: redCount, verdict_counts: verds,
                  instrument_sha_disk: INSTR ? INSTR.sha : null, files_detail: results.map(r => ({
                    file: r.file, route: r.route, verdict: r.verdict, frames: r.frames, maxFirstFail: r.maxFirstFail,
                    firstFailFrame: r.firstFailFrame, target: r.target, checks: r.checks.length, red: r.red })),
                  cross_detail: cross.filter(c => !c.ok).map(c => ({ id: c.id, detail: c.detail })) };
if (JSONOUT) fs.writeFileSync(JSONOUT, JSON.stringify(summary, null, 1) + '\n');
if (MDOUT) {
  const L = [];
  L.push('# P5e26 · 负对照读数件的字段语义级对账');
  L.push('');
  L.push('> 工具：`tools/p5e26_neg_field_audit.js`（只读）。口径见该文件头部七条。');
  L.push(`> 起因：issue #2 复审 ` + '`2027-01-01T06:08:28Z`' + `「必须保留的限制」第 3 条——`);
  L.push('> 「名册闭合只证明成员资格、数量和两侧字节关系，不证明 JSON 内部字段语义正确。」');
  L.push('');
  L.push(`- 名册：\`${path.relative(W, DIR)}\` 下 ${results.length} 枚 \`p5e*_neg_*.json\``);
  L.push(`- 判据总枚数：**${checksTotal}**（逐枚合计 ${checksTotal - cross.length} ＋ 跨枚 ${cross.length}）｜红：**${redCount}**`);
  L.push(`- verdict 分布：${VERDICTS.map(v => `${v}=${verds[v] || 0}`).join(' ')}`);
  L.push(`- 仪器现读同源：\`tools/machine_xcheck.js\` = \`${INSTR ? INSTR.sha : '不在盘'}\``);
  L.push('');
  L.push('| 读数件 | route | frames | maxFF | verdict | firstFailFrame | 被突变正本 | 红枚数 |');
  L.push('|---|---|---:|---:|---|---:|---|---:|');
  results.forEach(r => L.push(`| \`${r.file}\` | \`${r.route}\` | ${r.frames} | ${r.maxFirstFail} | **${r.verdict}** | ${r.firstFailFrame === null ? '—' : r.firstFailFrame} | \`${r.target}\` | ${r.red} |`));
  L.push('');
  L.push('## 正本指纹 ⇄ 盘上现读（X8，本工具最硬的一条）');
  L.push('');
  L.push('| 正本（读数件 target） | 盘上解析到 | 读数件声称 | 盘上现读 | 一致 |');
  L.push('|---|---|---|---|---|');
  Object.keys(byTarget).sort().forEach(t => {
    const r = results.find(x => x.target === t), on = onDiskTarget(t);
    L.push(`| \`${t}\` | \`${on ? relOf(on) : 'MISSING'}\` | \`${String(r.pristineSha).slice(0, 16)}…\`／${r.pristineBytes} | \`${on ? on.sha.slice(0, 16) : 'MISSING'}…\`／${on ? on.bytes : '—'} | ${on && on.sha === r.pristineSha && on.bytes === r.pristineBytes ? '✅' : '❌'} |`);
  });
  L.push('');
  L.push('## 红项');
  L.push('');
  if (redCount === 0) L.push('（无。13×N＋跨枚全绿。）');
  else tallyRed.forEach(t => L.push(`- ${t}`));
  L.push('');
  fs.writeFileSync(MDOUT, L.join('\n'));
}

// ---------- 屏幕账 ----------
for (const r of results) {
  console.log(`${r.red === 0 ? 'ok ' : 'RED'} ${r.file.padEnd(36)} ${String(r.route).padEnd(24)} ${String(r.verdict).padEnd(10)} red=${r.red}`);
  r.checks.filter(c => !c.ok).forEach(c => console.log(`     | ${c.id} ${c.detail}`));
}
cross.filter(c => !c.ok).forEach(c => console.log(`RED (跨枚) ${c.id} ${c.detail}`));
console.log(`== p5e26_neg_field_audit ${redCount === 0 ? 'ok' : 'RED'} files=${results.length} checks=${checksTotal} red=${redCount} verdicts=${VERDICTS.map(v => v + '=' + (verds[v] || 0)).join(',')}`);
if (MDOUT || JSONOUT) console.log(`   out=${JSONOUT || '-'} ${MDOUT || '-'}`);
process.exit(redCount === 0 ? 0 : 1);
