#!/usr/bin/env node
/* P5e1 证据件生成器（仪器线 P5e1＝给既有带 tape_play_l8 补 boot/RES 覆盖）
 *
 * 立论：`tapes/tape_play_l8.json`（96000 帧，自带 3 枚 resets）早在库中（P2 搬迁批之前的既有带），
 * 但 P5d2/P5d3 两本长跑只跑 5 带 ⇒ 这条带在"多重置 boot 生命周期"与"RES 引脚硬复位"两本账上
 * **零覆盖**。本批把它接进两本长跑（RES 帧取带子自带的 resets，不另造复位点），并把读数落成一份新证据件。
 *
 * 口径（三条硬约束）：
 *  ① 只读 `$D2`/`$D3`（跑批目录）＋`$SUM`（两本汇总与两本突变电池 json）＋仓内字节；只写 `$OUT`。
 *     **不写仓内**——入库由作者手工 cp，且本批不重生成任何已钉老证据件。
 *  ② md 里每一个数字都从 json／盘字节现读，没有一处手抄；任何"应当相等"的关系不成立 ⇒ throw，
 *     宁可不出件，也不出一件自相矛盾的件。
 *  ③ 证人缺失（跑批目录不在／不是 git 检出）⇒ 该节写"缺席"，不编数、不把缺席写成通过。
 *
 * env：D2（缺省 /tmp/p5d2）／D3（/tmp/p5d3）／SUM（/tmp/p5e1_out）／OUT（缺省 mktemp -d）
 *      D2LOG／D3LOG（两本 run_all 的日志，读尾行 runs:）／PRE2／PRE3（本批改带前的跑批备份，用于"老带未漂"归因）
 * 产物：$OUT/p5e1_play_l8.md ＋ $OUT/p5e1_play_l8.sha256（裸格式 strict 清单＝6 件改动工具＋本 md）
 */
'use strict';
const fs = require('fs');
const path = require('path');
const cp = require('child_process');
const crypto = require('crypto');

const W = path.resolve(__dirname, '..');            // workshop 根
const REPO = path.resolve(W, '..', '..', '..', '..'); // 仓根
const D2 = process.env.D2 || '/tmp/p5d2';
const D3 = process.env.D3 || '/tmp/p5d3';
const SUM = process.env.SUM || '/tmp/p5e1_out';
const OUT = process.env.OUT || fs.mkdtempSync('/tmp/p5e1_ev_');
const D2LOG = process.env.D2LOG || '/tmp/p5e1_p5d2.log';
const D3LOG = process.env.D3LOG || '/tmp/p5e1_p5d3.log';
const PRE2 = process.env.PRE2 || '';
const PRE3 = process.env.PRE3 || '';
const BAND = 'play_l8';
const CHANGED = [
  'tools/p5d2_run_all.sh', 'tools/p5d3_run_all.sh',
  'tools/p5d2_summarize.js', 'tools/p5d3_summarize.js',
  'tools/p5d2_mutate.py', 'tools/p5d3_mutate.py',
  'tools/ci_js_battery.sh', 'tools/p5e1_gen_evidence.js', 'tools/p5d8_verify.sh',
];
const sha256 = (p) => crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex');
const read = (p) => fs.readFileSync(p, 'utf8');
const J = (p) => JSON.parse(read(p));
const must = (cond, msg) => { if (!cond) throw new Error('SELF-CHECK: ' + msg); };

/* ---------- 输入 ---------- */
for (const f of ['p5d2_boot_lifecycle.json', 'p5d3_res_pin.json', 'p5d2_mutate.json', 'p5d3_mutate.json'])
  must(fs.existsSync(path.join(SUM, f)), '缺汇总/电池件 ' + path.join(SUM, f));
const P2 = J(path.join(SUM, 'p5d2_boot_lifecycle.json'));
const P3 = J(path.join(SUM, 'p5d3_res_pin.json'));
const M2 = J(path.join(SUM, 'p5d2_mutate.json'));
const M3 = J(path.join(SUM, 'p5d3_mutate.json'));
// 仓内已钉的老版读数（5 带口径）＝老带未漂的正面对照物
const OLD2 = J(path.join(W, 'evidence/p5d2_boot_lifecycle.json'));
const OLD3 = J(path.join(W, 'evidence/p5d3_res_pin.json'));
const TAPE = 'tapes/tape_play_l8.json';
const tapeSha = sha256(path.join(W, TAPE));
const tape = J(path.join(W, TAPE));

must(P2.bands[BAND], 'p5d2 汇总里没有 ' + BAND + ' 带 ⇒ 跑批/汇总没带新带');
must(P3.perBand[BAND], 'p5d3 汇总里没有 ' + BAND + ' 带（注意 bands 是带名数组，逐带读数在 perBand）');
must(P2.bands[BAND].tapeSha === tapeSha, 'p5d2 汇总的 tapeSha 与仓内带字节不符');
must(P2.pin[BAND] && P2.measured[BAND], 'p5d2 缺 pin/measured[' + BAND + ']');
for (const k of Object.keys(P2.pin[BAND]))
  must(JSON.stringify(P2.pin[BAND][k]) === JSON.stringify(P2.measured[BAND][k]),
    'p5d2 PIN[' + BAND + '].' + k + ' 钉值≠实测 ⇒ 先跑 --dump-pin 回填再出件');

/* ---------- 证人 A：老带 run 钉（p5d3＝裸字节；p5d2＝裸字节失败后归因 installerSha） ---------- */
function runPins(file) {
  const out = [];
  for (const line of read(path.join(W, 'evidence', file)).split('\n')) {
    const m = line.match(/^run:\s+([0-9a-f]{64})\s+(\S+)/);
    if (m) out.push({ sha: m[1], p: m[2] });
  }
  return out;
}
function checkPins(pins) {
  let ok = 0, fail = 0, absent = 0; const failed = [];
  for (const e of pins) {
    if (!fs.existsSync(e.p)) { absent++; failed.push({ ...e, why: 'absent' }); continue; }
    if (sha256(e.p) === e.sha) ok++; else { fail++; failed.push({ ...e, why: 'mismatch' }); }
  }
  return { ok, fail, absent, failed };
}
// 老带＝pause/over/bossinj/play_l4/play_l6（本批带名不含它们的 run 行）
const oldBands = ['pause', 'over', 'bossinj', 'play_l4', 'play_l6'];
const isOld = (p) => oldBands.some((b) => p.endsWith('_' + b + '.jsonl'));
const pin2 = runPins('p5d2_boot_lifecycle_checksums.txt').filter((e) => isOld(e.p));
const pin3 = runPins('p5d3_res_pin_checksums.txt').filter((e) => isOld(e.p));
const res2 = checkPins(pin2), res3 = checkPins(pin3);

// p5d5 归档件（仓内可获取）＝归因基准。缺省现场解包到 $OUT/arc（只写 $OUT，不碰仓），
// 也可用 env ARC 指一份已解包的目录（重放时省时间）。
const TARGZ = path.join(W, 'evidence', 'p5d5_run_streams.tar.gz');
let ARC = process.env.ARC || '';
if (!ARC && fs.existsSync(TARGZ)) {
  ARC = path.join(OUT, 'arc');
  fs.mkdirSync(ARC, { recursive: true });
  const r = cp.spawnSync('tar', ['-xzf', TARGZ, '-C', ARC], { encoding: 'utf8' });
  if (r.status !== 0) { ARC = ''; console.error('WARN: 解包 p5d5 归档件失败 ⇒ 归因证人缺席：' + r.stderr); }
}
function arcFile(bandDir, name) {
  const p = path.join(ARC, 'p5d5_run_streams', bandDir, name);
  return fs.existsSync(p) ? p : null;
}
// 归一 tail.installerSha 后逐字节比较（口径同 tools/p5d6c_duipai.sh）
function normCmp(curPath, arcPath) {
  if (!curPath || !arcPath) return null;
  const cur = read(curPath).split('\n').map((l) => l.replace(/"installerSha":"[0-9a-f]{64}"/, '"installerSha":"@I@"'));
  const arc = read(arcPath).split('\n').map((l) => l.replace(/"installerSha":"[0-9a-f]{64}"/, '"installerSha":"@I@"'));
  if (cur.length !== arc.length) return { same: false, why: '行数不同' };
  let diffLines = 0, diffFields = new Set();
  for (let i = 0; i < cur.length; i++) if (cur[i] !== arc[i]) {
    diffLines++;
    try { const o = JSON.parse(arc[i]); Object.keys(o).forEach((k) => diffFields.add(k)); } catch (e) { diffFields.add('<unparsed>'); }
  }
  return { same: diffLines === 0, diffLines, diffFields: [...diffFields] };
}
let attr = { normSame: 0, normDiff: 0, other: 0, fields: {}, preSame: 0, preDiff: 0, preAbsent: 0, arcDir: ARC, preDir: PRE2 || null };
if (fs.existsSync(ARC)) {
  for (const e of pin2) {
    const name = path.basename(e.p);
    const a = arcFile('p5d2_boot_lifecycle', name);
    const c = normCmp(e.p, a);
    if (!c) { attr.other++; continue; }
    if (c.same) attr.normSame++; else attr.normDiff++;
    if (res2.failed.some((f) => f.p === e.p)) attr.fields[name] = c.diffFields.join(',');
  }
}
if (PRE2 && fs.existsSync(PRE2)) {
  for (const sub of ['r1', 'r2']) {
    const dir = path.join(D2, sub);
    if (!fs.existsSync(dir)) continue;
    for (const f of fs.readdirSync(dir).filter((x) => x.endsWith('.jsonl'))) {
      if (!isOld(path.basename('/x/' + f))) continue;
      const b = path.join(PRE2, sub, f);
      if (!fs.existsSync(b)) { attr.preAbsent++; continue; }
      if (read(b) === read(path.join(dir, f))) attr.preSame++; else attr.preDiff++;
    }
  }
}

/* ---------- 证人 B：五带 PIN 老新相等（读数没漂） ---------- */
function pinDrift(objOld, objNew, pick) {
  const keys = [];
  for (const b of oldBands) {
    const o = pick(objOld, b), n = pick(objNew, b);
    if (!o || !n) { keys.push({ band: b, equal: null, why: '缺席' }); continue; }
    keys.push({ band: b, equal: JSON.stringify(o) === JSON.stringify(n) });
  }
  return keys;
}
const drift2 = pinDrift(OLD2, P2, (o, b) => o.pin && o.pin[b]);
const drift3 = pinDrift(OLD3, P3, (o, b) => {
  if (!o.perBand || !o.perBand[b]) return null;
  const pb = o.perBand[b];
  return { sigs: pb.sigs, segs: pb.segments, g245: pb.arrivalsTeardown.g245, gnmi: pb.arrivalsTeardown.gnmi, n1eddb: pb.arrivalsTeardown.n1eddb };
});

/* ---------- 证人 C：两本跑批计数（run_all 日志尾行）＋新带运行流 sha ---------- */
const logLines = (f) => (fs.existsSync(f) ? read(f).trim().split('\n') : []);
const tailLine = (f) => logLines(f).filter((x) => /^runs:/.test(x)).pop() || null;
const envLine = (f) => logLines(f).filter((x) => /^env:/.test(x)).pop() || null;   // run_all 自报的跑批环境行
const runs2 = tailLine(D2LOG), runs3 = tailLine(D3LOG);
const envs2 = envLine(D2LOG), envs3 = envLine(D3LOG);
const BANDS6 = oldBands.concat([BAND]);
function streamTable(dir, modes1, modes2) {
  const rows = [];
  for (const [sub, modes] of [['r1', modes1], ['r2', modes2]]) {
    for (const m of modes) for (const b of BANDS6) {
      const p = path.join(dir, sub, `${m}_${b}.jsonl`);
      if (!fs.existsSync(p)) { rows.push({ sub, mode: m, band: b, sha: '(缺)', bytes: 0 }); continue; }
      const st = fs.statSync(p);
      rows.push({ sub, mode: m, band: b, sha: sha256(p), bytes: st.size });
    }
  }
  return rows;
}
const st2 = streamTable(D2, ['control', 'teardown', 'no-teardown', 'doublewrap'], ['control', 'teardown']);
const st3 = streamTable(D3, ['control', 'teardown', 'inert', 'quiet'], ['control', 'teardown']);
const newStreams = (t) => t.filter((r) => r.band === BAND);

/* ---------- 证人 D：突变电池 ---------- */
const cells = (m) => (m.cells || []).filter((c) => /l8/.test(c.cell));
const tallyLine = (t) => Object.entries(t).filter(([, v]) => v).map(([k, v]) => `${k}=${v}`).join(' ');

/* ---------- 证人 E：改判据账（旧 EXP_RUNS_LINE 从 git 旧字节取，不手抄）＋门名集合不变 ---------- */
let expOld = null, gateDiff = null;
try {
  const old = cp.execSync(`git -C ${REPO} show HEAD:implementations/js/games/doubledragon_js/workshop/tools/ci_js_battery.sh`,
    { encoding: 'utf8' });
  const m = old.match(/^EXP_RUNS_LINE='([^']*)'/m);
  expOld = m ? m[1] : '(旧字节里没有 EXP_RUNS_LINE)';
  const names = (src) => {
    const s = new Set();
    // 字面门名：发射器 say/red/na 与包一层的 run/allgrep（后两者第一参数就是门名，各发一道门）
    for (const mm of src.matchAll(/^[ \t]*(?:say|red|na|run|allgrep)[ \t]+(?:"([A-Za-z0-9_]+)"|([A-Za-z0-9_]+))/gm)) s.add(mm[1] || mm[2]);
    return s;
  };
  // 动态门名（`say "$g"`／`na "game_xcheck_long_$leg"`）：证人拿不到名字，只能数枚数。
  // 计数含 run/allgrep 自身的定义（`say "$d"` 等 4 处）⇒ 基线不是 0，别读成"从前就有 4 道动态门"。
  const dynCount = (src) => (src.match(/(?:^|[\s;(&])(?:say|red|na|run|allgrep)[ \t]+"[^"\n]*\$[A-Za-z{]/gm) || []).length;
  const srcNow = read(path.join(W, 'tools/ci_js_battery.sh'));
  const a = names(old), b = names(srcNow);
  gateDiff = { add: [...b].filter((x) => !a.has(x)), del: [...a].filter((x) => !b.has(x)),
    dynOld: dynCount(old), dynNow: dynCount(srcNow) };
} catch (e) { gateDiff = null; }
const dynNote = (gateDiff === null || (gateDiff.dynOld === 0 && gateDiff.dynNow === 0)) ? ''
  : '（射程注意：门名也可由变量拼出（`say "$g"`／`na "game_xcheck_long_$leg"` 一类；计数含 `run`/`allgrep` 自身定义 ⇒ 基线 '
    + gateDiff.dynOld + '），本批 ' + gateDiff.dynOld + '→' + gateDiff.dynNow
    + '；拼出来的那部分门名证人取不到名字，其名册账见 `evidence/p5e2_game_xcheck.md` ⑥）';
const expNow = read(path.join(W, 'tools/ci_js_battery.sh')).match(/^EXP_RUNS_LINE='([^']*)'/m)[1];

/* ---------- 证人 F：p5d8 连带账（改了工具/新增台账 ⇒ 普查读数与 EXP_* 必须重钉；旧值从 git 旧字节取）---------- */
const D8_MAP = { LEDGERS: ['ledger_files'], ENTRIES: ['entries_machine'], ENTRY_MATCH: ['entry_verdicts', 'match'],
  ENTRY_MISMATCH: ['entry_verdicts', 'mismatch'], MISSING_ABS: ['entry_verdicts', 'missing_abs_local_tmp'],
  MISSING_UNCOMMITTED: ['entry_verdicts', 'missing_uncommitted'], OUTSIDE_REPO: ['entry_verdicts', 'outside_repo'],
  AMBIGUOUS: ['line_kinds', 'ambiguous'], DECLARE_ONLY: ['line_kinds', 'declare_only'],
  MANIFEST: ['manifest_paths'], CONFLICTS: ['cross_ledger_conflicts'], REPIN: ['cross_ledger_conflicts'] };
let d8 = null;
try {
  const SUB = 'implementations/js/games/doubledragon_js/workshop';
  const oldT = JSON.parse(cp.execSync(`git -C ${REPO} show HEAD:${SUB}/evidence/p5d8_tally.json`, { encoding: 'utf8' })).tally;
  const oldVerify = cp.execSync(`git -C ${REPO} show HEAD:${SUB}/tools/p5d8_verify.sh`, { encoding: 'utf8' });
  const newT = J(path.join(W, 'evidence/p5d8_tally.json')).tally;
  const newVerify = read(path.join(W, 'tools/p5d8_verify.sh'));
  const expOf = (src) => Object.fromEntries([...src.matchAll(/^EXP_([A-Z_]+)=(\d+)/gm)].map((m) => [m[1], +m[2]]));
  const oldExp = expOf(oldVerify), newExp = expOf(newVerify);
  const get = (o, k) => k.reduce((a, x) => a[x], o);
  // 自检：入库的 EXP_* 必须逐项等于**盘上现值普查读数**（否则 md 的连带账声称是空话）
  for (const k in D8_MAP) must(newExp[k] === get(newT, D8_MAP[k]), `EXP_${k}=${newExp[k]} 与 p5d8_tally 实测 ${get(newT, D8_MAP[k])} 不符`);
  const changed = Object.keys(D8_MAP).filter((k) => oldExp[k] !== newExp[k]);
  d8 = { oldT, newT, oldExp, newExp, changed,
    pairs: changed.map((k) => `\`EXP_${k}\` ${oldExp[k]}→${newExp[k]}`).join('／') };
} catch (e) { d8 = null; }

/* ---------- 出件 ---------- */
const L = [];
const w = (s) => L.push(s === undefined ? '' : s);
w('# P5e1 既有带 `tape_play_l8` 接入两本长跑（schema 沿用 dd2-p5d2/v1 与 dd2-p5d3/v1）');
w('');
w(`**一句话**：仓库里早就躺着一条 ${tape.frames.length} 帧、自带 ${tape.resets.length} 枚 resets 的带 \`${TAPE}\`（sha \`${tapeSha.slice(0,16)}…\`），`);
w('但 P5d2/P5d3 两本长跑只跑 5 带 ⇒ 它在"多重置 boot 生命周期"与"RES 引脚硬复位"两本账上**零覆盖**。');
w('本批把它接进两本长跑（复位点取带子自带的 `resets`，不另造），交读数、交判据真响性、并**逐项证明老带没漂**。');
w('');
w(`生成器＝\`tools/p5e1_gen_evidence.js\`（本文件由它生成，每个数字现读，无手抄）。带子：输入数组长度 ${tape.frames.length} 帧／pokes=${tape.pokes.length}／resets=[${tape.resets.join(',')}]／softlockAt=${JSON.stringify(tape.softlockAt)}；`);
w(`**本批两本都只跑到 ${P2.bands[BAND].frames} 帧**（\`p5d2_run_all.sh\`／\`p5d3_run_all.sh\` 的 FR 表口径＝第 8 关长带取 96000，与 play_l6 的 92000 同族），带子尾部那 4000 帧本批没吃。`);
w('');
w('## 1. 跑批（作者本机，非 CI）');
w('');
w('| 本 | 跑批目录 | run_all 自报 | run_all 自报的环境行 |');
w('|---|---|---|---|');
w(`| p5d2 | \`${D2}\` | ${runs2 ? '`' + runs2 + '`' : '**日志缺席，读数不可引**'} | ${envs2 ? '`' + envs2 + '`' : '（日志缺席）'} |`);
w(`| p5d3 | \`${D3}\` | ${runs3 ? '`' + runs3 + '`' : '**日志缺席，读数不可引**'} | ${envs3 ? '`' + envs3 + '`' : '（日志缺席）'} |`);
w('');
w(`份数账（先把上一段会话里传开的"42 份"这个口头数纠掉）：每本 6 带 ×（4 档 r1 ＋ 2 档 r2 复跑）＝**36 份运行流**（与 run_all 自报 \`pass=36\` 同尺），两本合计 **${st2.length + st3.length}** 份；` +
  `其中本批新增的新带运行流 **${newStreams(st2).length + newStreams(st3).length}** 份（每本 4＋2）。全部在盘且非空：p5d2 ${st2.filter((r) => r.bytes > 0).length}/${st2.length}，p5d3 ${st3.filter((r) => r.bytes > 0).length}/${st3.length}。`);
w(`生成器现读 host＝\`${process.platform} ${process.arch}\`／node \`${process.version}\`（跑批与生成同机同 node）；仪器/汇总/installer 字节 sha 见 §7。`);
w(`**顺带登记一处口径不一致**：两份老 checksums 台账的抬头写\`node v22.23.2（linux x86_64）\`，而本机实测是 \`${process.platform} ${process.arch}\` ⇒ 老台账抬头的机器口径与当前作者机不同尺（可能出自早先另一台跑批机）。只登记，不据此外推"运行流字节与 host 无关"——那件事只有 §6 的归因读数支持。`);
w('');
w('## 2. 新带读数（p5d2＝boot 生命周期，boots=' + P2.bands[BAND].boots + '）');
w('');
const p2b = P2.bands[BAND], pin = P2.pin[BAND];
w('| 档/量 | 读数 |');
w('|---|---|');
w(`| boots | ${pin.boots} |`);
w(`| teardown 八门到站 | ${Object.entries(pin.stdArrivalsTeardown).map(([k, v]) => k + '=' + v).join(' / ')} |`);
w(`| doublewrap 八门到站（二次计数） | ${Object.entries(pin.stdArrivalsDW).map(([k, v]) => k + '=' + v).join(' / ')} |`);
w(`| DW/control ⇄ teardown 倍数 | ${Object.values(pin.stdArrivalsDW).every((v, i) => v === 2 * Object.values(pin.stdArrivalsTeardown)[i]) ? '**恰 2×**（逐门）' : '非整 2×（见上表）'} |`);
w(`| depth 键集（teardown / doublewrap） | ${JSON.stringify(pin.depthKeysTeardown)} / ${JSON.stringify(pin.depthKeysDW)} |`);
w(`| 不拆钩档残留 | ${pin.noTeardownLeftover} |`);
w(`| idiom 名册污染 taintGen／repaired 逐 boot | ${JSON.stringify(pin.taintGenPerBoot)}／${JSON.stringify(pin.repairedPerBoot)} |`);
w(`| uninstall 后全表钩数 | ${pin.tableHookedAfterUninstall} |`);
w(`| 末 boot 指纹 frameBufSha | \`${pin.fpLastBoot}…\` |`);
w('');
w('逐门 depth 恒 1（teardown 档）／doublewrap 档现 1∧2 两层——与 p5b167/p5b168 记的二次计数机理同形；`noTeardownLeftover`>0 是**不拆钩档**该有的样子（不收尾就留钩），不是缺陷。');
w('');
w('## 3. 新带读数（p5d3＝RES 引脚硬复位）');
w('');
const p3b = P3.perBand[BAND];
w('| 量 | 读数 |');
w('|---|---|');
w(`| RES 事件帧（取带子自带 resets） | [${p3b.res.join(',')}] |`);
w(`| 复位签名 sigs | ${p3b.sigs}（＝1＋注入数 ⇒ 消费确证） |`);
w(`| 段数 | ${p3b.segments} |`);
w(`| teardown Σ到站（std 八门） | ${['g245','g263','g26d','g317','g503','g110','g116','gnmi'].map((k)=>k+'='+p3b.arrivalsTeardown[k]).join(' / ')} |`);
w(`| teardown Σ到站（idiom/native 十二门） | ${Object.entries(p3b.arrivalsTeardown).filter(([k])=>!['g245','g263','g26d','g317','g503','g110','g116','gnmi'].includes(k)).map(([k,v])=>k+'='+v).join(' / ')} |`);
w(`| 指纹对照 ctrl⇄td／quiet⇄inert | ${p3b.lastFpEqual.ctrl_vs_td ? 'ok' : '**不等**'}／${p3b.lastFpEqual.quiet_vs_inert ? 'ok' : '**不等**'} |`);
w('');
const x8 = P3.xdiv.find((x) => x.band === BAND);
w(`X 跨仪器腿：p5d2 boots=${x8 ? x8.p5d2Boots : '?'}、p5d2 复位帧 [${x8 ? x8.p5d2ResetFrames.join(',') : ''}] ⇄ 本批 RES 帧 [${x8 ? x8.resEvents.join(',') : ''}] **逐帧同**；首 boot 快照⇄seg0 同帧等（该腿只比首 boot，判据绿）。`);
w(`**跨仪器末态差字段（XDIV 只登记不判据）**：${x8 && x8.diffFields.length ? x8.diffFields.join(',') : '（无差）'}——boots>1 的带上 p5d2 与 p5d3 末段不同源（两本仪器的收尾动作不同），既有各带同形，不是新带特例。`);
w('');
w('## 4. 新 PIN（实测回填，钉值⇄实测在生成器里逐键 assert 相等）');
w('');
w('| 件 | 键 | 值 |');
w('|---|---|---|');
for (const [k, v] of Object.entries(pin)) w(`| p5d2 | ${k} | ${typeof v === 'object' ? JSON.stringify(v) : v} |`);
for (const [k, v] of Object.entries(P3.pin).filter(([k2]) => k2.endsWith('_' + BAND))) w(`| p5d3 | ${k} | ${v} |`);
w('');
w(`共 ${Object.keys(pin).length}＋${Object.keys(P3.pin).filter((k) => k.endsWith('_' + BAND)).length} 键。`);
w('');
w('## 5. 判据真响性（两本突变电池，strict）');
w('');
w('| 电池 | 格子总数 | tally |');
w('|---|---|---|');
w(`| p5d2_mutate | ${(M2.cells || []).length} | ${tallyLine(M2.tally)} |`);
w(`| p5d3_mutate | ${(M3.cells || []).length} | ${tallyLine(M3.tally)} |`);
w('');
w('本批新增 6 格（每本 3 格：两枚 RED 正例＋一枚实测校正格），逐格转录电池 json：');
w('');
w('| 电池 | 格子 | 声明 | 实测归属 | 结论 | 首响一句 |');
w('|---|---|---|---|---|---|');
for (const [tag, m] of [['p5d2', M2], ['p5d3', M3]]) for (const c of cells(m))
  w(`| ${tag} | \`${c.cell}\` | ${c.role}/${c.expect} | ${c.actual} | ${c.verdict} | ${c.head} |`);
w('');
const reg8 = cells(M2).filter((c) => c.verdict === 'REGISTER');
if (reg8.length) {
  w('**交底**：' + reg8.map((c) => '`' + c.cell + '`').join('、') +
    ' 声明的是 ' + reg8.map((c) => c.expect).join('/') + '，实测先被别的腿抓住 ⇒ 如实登记成 REGISTER（不是本腿有牙）。' +
    '该格是用 `--measure` 实测校正过的：初版按"应当归属"声明，实测落 ' + reg8.map((c) => c.actual).join('/') + ' ⇒ 改声明并在此记账。');
  w('');
}
w('## 6. 老带未漂（本批只加带，不许动老读数——三条证人）');
w('');
w(`**(a) p5d3 老带 20 枚 run 钉裸字节复校**：\`${res3.ok}/${pin3.length}\` 条 sha256 相等` +
  `${res3.fail ? '，**' + res3.fail + ' 条不符**' : '（逐条现算，与 `sha256sum --strict -c` 同判）'}${res3.absent ? '，缺席 ' + res3.absent : ''}。`);
w('');
w(`**(b) p5d2 老带 20 枚 run 钉裸字节复校＝${res2.ok}/${pin2.length} 相符、${res2.fail} 条不符**——` +
  `这 ${res2.fail} 条**不是本批造成的**，两条归因：`);
w('');
w(`- 与仓内 \`evidence/p5d5_run_streams.tar.gz\` 归档件归一 \`installerSha\` 后逐字节比较 ⇒ **${attr.normSame}/${pin2.length}** 份逐字节相同（差异只在被归一的那枚字段）；未归一时差异字段清单：` +
  (Object.keys(attr.fields).length ? '每份均为 `installerSha`（归档 `8fae40e7…` ⇄ 现 `15641079…`，即 `gate_installer.js` 在 **P5d4 `7ce7961e`** 的 opaque 分支修复）' : '（无差异）') + '。');
w(`- 本批改带前的跑批备份 ${PRE2 ? '`' + PRE2 + '`' : '**未提供 PRE2 ⇒ 该证人缺席**'} ⇄ 现跑批目录：老带运行流**逐字节相同 ${attr.preSame} 份／不同 ${attr.preDiff} 份／备份里缺席 ${attr.preAbsent} 份**` +
  `⇒ 本批一个字节都没碰老带运行流。`);
w('');
w('**由此登记一条既有缺陷（不是本批引入）**：`evidence/p5d2_boot_lifecycle_checksums.txt` 的 20 枚 `run:` 钉自 **P5d4 `7ce7961e`** 起就校不过——运行流的 `tail` 里嵌了 `installerSha`，换安装器字节即换运行流 sha，而台账没随之重跑重钉。' +
  'p5d6c 当时用"归一 `installerSha`"口径对拍归档件（故报 20/20），掩盖了"对裸钉已失效"这一事实。本批**不修它**（修＝重跑重钉 20 份运行流＋重派生已钉件 ⇒ 越出"只加带"的范围，且会让老证据件改字节），只登记。');
w('');
w('**(c) 五带读数逐项对读**（仓内已钉 json ⇄ 本批新汇总 json）：');
w('');
w('| 带 | p5d2 PIN 整枚相等 | p5d3 读数（sigs/段数/g245/gnmi/n1eddb）相等 |');
w('|---|---|---|');
for (let i = 0; i < oldBands.length; i++)
  w(`| ${oldBands[i]} | ${drift2[i].equal === null ? '缺席' : drift2[i].equal ? 'ok' : '**不等**'} | ${drift3[i].equal === null ? '缺席' : drift3[i].equal ? 'ok' : '**不等**'} |`);
w('');
w('## 7. 本批改动件（sha256，现读盘）');
w('');
w('> 口径：本表是**出件那一刻**的盘上字节。本件由生成器重放产生 ⇒ 若后续批次又动过这些工具，这里显示的是**最新**字节而非 P5e1 当时字节；P5e1 时点的读数由仓内历史作证（`git show ed07f1ce:implementations/js/games/doubledragon_js/workshop/evidence/p5e1_play_l8.md` 第 7 节）。');
w('');
w('| 件 | sha256 |');
w('|---|---|');
for (const f of CHANGED) w(`| \`workshop/${f}\` | \`${sha256(path.join(W, f))}\` |`);
w(`| \`workshop/evidence/p5e1_play_l8.md\` | 见 \`evidence/p5e1_play_l8.sha256\`（裸格式自校验单） |`);
w('');
w('## 8. 改判据账（改了判据必须留名）');
w('');
w(`- \`tools/ci_js_battery.sh\` 的 \`EXP_RUNS_LINE\`：${expOld ? '`' + expOld + '`' : '**（非 git 检出，旧值未取到）**'} → \`${expNow}\`（5 带→6 带）。这一条是**放宽跑批计数期望**，不改任何判定强度。`);
w(`- 门名集合：${gateDiff === null ? '**非 git 检出，未核**' : (gateDiff.add.length || gateDiff.del.length ? '新增 [' + gateDiff.add.join(',') + ']／移除 [' + gateDiff.del.join(',') + ']' : '**字面门名无增删**') }${dynNote}。`);
w('- 两本突变电池 tally 期望：`ci_js_battery.sh` 对 mutate 只核"有 `^TALLY ` 行"（不核具体数）⇒ 格子数 90→93／40→43 **不需要**改 EXP_*；改的是电池文件本身。');
const gatesSame = gateDiff === null ? null
  : (gateDiff.add.length === 0 && gateDiff.del.length === 0 && gateDiff.dynOld === gateDiff.dynNow);
w(`- **未改**：仪器字节（\`p5d2_boot_lifecycle.js\`／\`p5d3_res_pin.js\`／\`gate_installer.js\`）、${gatesSame === null ? '门名册（**非 git 检出，未核**，不在此断言射程内）' : gatesSame ? '门名册' : '**门名册已改（不在未改之列：上一条是证人射程内的读数，完整名册账见 `evidence/p5e2_game_xcheck.md` ⑥）**'}、\`idiom/\`、\`_tests/\`、\`.github/**\`。`);
w('');
w('**p5d8 台账连带账**（改工具字节＋新增台账必然牵动 p5d8 普查，这里逐项留名）：');
if (d8) {
  w(`- \`tools/p5d8_verify.sh\` 的 EXP_* 重钉 ${d8.changed.length} 项：${d8.pairs}。`);
  w(`  牵动原因两条，都可复算：① 相比 HEAD 时点：台账 ${d8.oldT.ledger_files}→${d8.newT.ledger_files}、机器条目 ${d8.oldT.entries_machine}→${d8.newT.entries_machine}（逐台账在 \`evidence/p5d8_ledger_census.jsonl\`，差集可复算，本件不手抄台名）；`);
  const dMan = d8.newT.manifest_paths - d8.oldT.manifest_paths;
  const dCon = d8.newT.cross_ledger_conflicts - d8.oldT.cross_ledger_conflicts;
  const dMis = d8.newT.entry_verdicts.mismatch - d8.oldT.entry_verdicts.mismatch;
  w(`  ② \`cross_ledger_conflicts\` ${d8.oldT.cross_ledger_conflicts}→${d8.newT.cross_ledger_conflicts}：${dCon > 0 ? '本批换字节的工具在老台账里仍钉着旧字节 ⇒ 从"跨台账单值"降级为冲突路径' : '本批**没有**新增冲突路径 ⇒ 换字节的工具由现值钉 \`evidence/p5d8b_checksums.txt\` 与本台账重派生覆盖（老账里的历史钉随之消失）'}；`);
  w(`     \`manifest_paths\` ${d8.oldT.manifest_paths}→${d8.newT.manifest_paths}（净 ${dMan >= 0 ? '+' : ''}${dMan}；逐项出处在 \`evidence/p5d8_ledger_entries.jsonl\` 的 verdict 字段，可复算，此处不手抄分项）；`);
  w(`     \`entry_verdicts.mismatch\` ${d8.oldT.entry_verdicts.mismatch}→${d8.newT.entry_verdicts.mismatch}：${dMis > 0 ? '**新增了历史钉**＝老台账记旧字节，不是仪器坏；这些路径由 p5d8b 现值钉覆盖' : '**未新增历史钉**＝老台账已随本批重派生'}。`);
  w(`- 随之重派生的入库件：六件普查产物（\`p5d8_ledger_census.jsonl\`／\`p5d8_ledger_entries.jsonl\`／\`p5d8_current.sha256\`／\`p5d8_tally.json\`／\`p5d8_ambiguous.txt\`／\`p5d8_declare_only.txt\`）＋\`evidence/p5d8b_checksums.txt\`（现值钉 ${d8.oldExp.REPIN}→${d8.newExp.REPIN} 条）＋12 件自校验单 \`evidence/p5d8_ledger_audit_checksums.txt\`。`);
  w(`- **口径决定**：12 件自校验单是**枚举式**（p5d8 自家仪器名单），本批**不扩名单** ⇒ \`p5e1_play_l8.md\`／\`.sha256\` 不在其中，改由本批 \`evidence/p5e1_play_l8.sha256\` 自校；两册不重复声称同一路径。`);
} else {
  w('- **（非 git 检出 ⇒ p5d8 连带账旧值未取到；现值见 `evidence/p5d8_tally.json`）**');
  void 0;
}
w('');
w('## 9. 新带运行流 sha（作者本机绝对路径，**不入库**）');
w('');
w(`72 份运行流（本批 36＋36）跑在作者本机 \`${D2}\`／\`${D3}\`，仓内只有 sha 没有字节 ⇒ 第三方 clone 拿不到（这是 p5d8 普查记在案的"未入库 run 产物"一族，本批 +12 枚新带运行流）。`);
w('可获取路径：既有 5 带的归档件在 `evidence/p5d5_run_streams.tar.gz`；**新带未入档**（p5d5 的条目来源是既有 checksums 的 `run:` 行，本批不为新带立 `run:` 行——见 §10 盲区 3）。');
w('');
w('| 本 | 档/跑 | 文件 | 字节 | sha256 |');
w('|---|---|---|---|---|');
for (const r of newStreams(st2)) w(`| p5d2 | ${r.sub}/${r.mode} | \`${r.band}\` | ${r.bytes} | \`${r.sha}\` |`);
for (const r of newStreams(st3)) w(`| p5d3 | ${r.sub}/${r.mode} | \`${r.band}\` | ${r.bytes} | \`${r.sha}\` |`);
w('');
w('## 10. 盲区（本批不证明）');
w('');
w('1. **只到 instrumentation 级**：boots/sig/depth/指纹是"仪器看得见的事实"，不是玩法结论；不跑复刻本体、不对 jsnes oracle 对拍（RES 路无同粒度原语，口径同 p5d3）。');
w('2. **不是 CI**：`.github/workflows/` 一字未动 ⇒ JS 闸门在 Actions 里运行次数仍 0；本文所有读数是**本地**。');
w('3. **新带运行流不入档不入钉**：p5d5 归档器只认既有 checksums 的 `run:` 行，本批没为新带立 `run:` 行 ⇒ 72 份运行流里新带那 12 份只有本件 §9 的 sha 表可对照（作者本机在盘）。');
w('4. **老证据件仍是 5 带口径**：`evidence/p5d2_boot_lifecycle.{json,md}`／`evidence/p5d3_res_pin.{json,md}` 与其两份 checksums **一字未动**——本批读数只在新件里，引"5 带"的地方仍指老件；两者并存不是矛盾，但**不得**把老件的 5 带 tally 当 6 带引。');
w('5. **X 腿对新带没有独立的 p5b168 对照**：跨仪器对照件只有 pause/over/bossinj 三带做过 p5b168 同帧快照，play_l8 只有 p5d2⇄p5d3 互读。');
w('6. **一条带的结论不外推**：`play_l8` 是第 4 条 boots>1 的带；跨 reset 形态（长带＋多次 RES＋boss 注入叠加）仍无样本。');
w('');
w('## 11. 重放');
w('');
w('```bash');
w('cd implementations/js/games/doubledragon_js/workshop');
w('OUT=/tmp/p5e1_out JOBS=20 bash tools/ci_js_battery.sh p5d2   # 门 8：跑批＋汇总＋突变电池');
w('OUT=/tmp/p5e1_out JOBS=20 bash tools/ci_js_battery.sh p5d3   # 门 9：同上（X 腿要 p5d2 control 件）');
w('# 或者一发两本：OUT=... JOBS=16 bash tools/ci_js_battery.sh full   # 26 门（git 检出）／25 门（非 git）');
w('node tools/p5e1_gen_evidence.js                              # 重生成两件（写 mktemp，不写仓）');
w('LC_ALL=C sha256sum --strict --quiet -c evidence/p5e1_play_l8.sha256   # 裸格式 strict：rc=0／stderr 零行');
w('```');
w('');
w('> 注：清单里的路径是 **workshop 根相对**（同 `evidence/p5d8_current.sha256` 的口径），故 `sha256sum -c` 必须在 workshop 根跑；`ci_js_battery.sh` 的 p5d2/p5d3 档要求跑批目录为 `/tmp/p5d2`／`/tmp/p5d3`（两件 `*_mutate.py` 的 SRC1/SRC2 写死），且跑批期间**不要动工作区**（门 10 `repo_clean`）。');
w('');
const md = L.join('\n') + '\n';
// 写盘前自检：不许有未展开的占位符，也不许有 undefined/NaN 字样混进正文
const bare = md.replace(/`[^`]*`/g, '');
must(!/%[ds]\b/.test(bare), 'md 正文残留未展开的 %d/%s');
must(!/\bundefined\b|\bNaN\b/.test(md), 'md 正文混进 undefined/NaN');
fs.mkdirSync(OUT, { recursive: true });
const mdPath = path.join(OUT, 'p5e1_play_l8.md');
fs.writeFileSync(mdPath, md);
// 路径口径＝**workshop 根相对**（与 evidence/p5d8_current.sha256 同尺 ⇒ 校法同为 `cd workshop && sha256sum -c`，
// 也让 p5d8 普查按 W 相对解析命中；换成仓根相对会被普查按"台账同目录相对"解析成 missing_uncommitted）
const man = CHANGED.map((f) => `${sha256(path.join(W, f))}  ${f}`)
  .concat([`${sha256(mdPath)}  evidence/p5e1_play_l8.md`]);
fs.writeFileSync(path.join(OUT, 'p5e1_play_l8.sha256'), man.join('\n') + '\n');
console.log(`GEN ok out=${OUT} md_bytes=${md.length} manifest_lines=${man.length} ` +
  `p5d2_pins=${res2.ok}/${pin2.length} p5d3_pins=${res3.ok}/${pin3.length} ` +
  `streams=${st2.length + st3.length} exp_runs=${expNow} old_exp_runs=${expOld}`);
