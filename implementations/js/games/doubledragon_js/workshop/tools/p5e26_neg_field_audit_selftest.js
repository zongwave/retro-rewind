#!/usr/bin/env node
// P5e26 · 给 P5e26 字段语义审计**自己**上负对照（`p5e26_neg_field_audit.js` 的自检）
//
// 为什么需要这一枚：审计工具本身如果判据写空（或写成恒真），它对任何 json 都返回绿 ⇒
// "字段语义级对账全绿"这句话一文不值。本工具把审计器当被试件：拿仓内 4 枚真读数件做底本，
// 逐例**注入一处字段缺陷**（复制到底本外的临时目录，不碰仓内字节），要求审计器
// ① 退出码非 0，② 红项里出现**该例指定的那条判据 id**。
// 外加一枚空白对照（不改任何字段 ⇒ 必须 rc=0），防"临时目录里本来就跑不出绿"。
//
// 口径四条：
//  ① 只读仓内 evidence/**；所有写入只发生在 mktemp 的临时目录，退出前不留在仓内。
//  ② 期望＝"这一条判据必须红"，不要求"只有这一条红"（一处缺陷常常连带多条，那是好事，不是漏判）。
//  ③ 空白对照与注入例走同一条命令、同一 --expect-n，唯一差别就是那处字段。
//  ④ 退出码：0＝全部注入例都被咬 ＋ 空白例为绿；1＝有注入例漏咬或空白例不绿；2＝前提缺失。
'use strict';
const fs = require('fs'), path = require('path'), os = require('os'), cp = require('child_process');
const W = process.env.W || path.resolve(__dirname, '..');
const TOOL = path.join(__dirname, 'p5e26_neg_field_audit.js');
const SRC = path.resolve(W, process.env.SRC_DIR || 'evidence');
if (!fs.existsSync(TOOL)) { console.log('RED 前提缺失：审计器不在盘 ' + TOOL); process.exit(2); }
if (!fs.existsSync(SRC)) { console.log('RED 前提缺失：底本目录不在盘 ' + SRC); process.exit(2); }
const BASE = fs.readdirSync(SRC).filter(f => /^p5e\w*_neg_.*\.json$/.test(f)).sort();
if (BASE.length === 0) { console.log('RED 前提缺失：底本目录里没有 p5e*_neg_*.json'); process.exit(2); }

// 注入表：每例＝(底本文件名, 改写函数, 该例必须咬住并点名的判据 id)
const CASES = [
  ['p5e2_neg_compiled.json', d => { d.negative.firstFailFrame = 9999; }, 'A6_firstfail_bounds',
    '首叉帧号手填成 9999（超出 frames）'],
  ['p5e2_neg_compiled.json', d => { d.negative.firstFailFrame = d.maxFirstFail + 1; }, 'A6_firstfail_bounds',
    '首叉帧号越过 maxFirstFail 上界'],
  ['p5e3_neg_idiom.json', d => { d.negative.firstFailFrame = 5; }, 'A6_firstfail_bounds',
    'maxFirstFail=0 专用配方被改成 fff=5（0 被当成"没设上界"）'],
  ['p5e2_neg_compiled.json', d => { d.mutation.pristineSha = '0'.repeat(64); }, 'X8_pristine_matches_disk',
    '正本指纹换成另一枚合法 sha（盘上实物不符）'],
  ['p5e2_neg_compiled.json', d => { d.mutation.pristineBytes += 1; }, 'X8_pristine_matches_disk',
    '正本字节数 +1（"同长单指令突变"前提被悄悄改掉）'],
  ['p5e2_neg_compiled.json', d => { d.mutation.mutatedSha = d.mutation.pristineSha; }, 'A7_mutation_real',
    '突变本指纹＝正本指纹（其实根本没突变）'],
  ['p5e3_neg_idiomspan.json', d => { d.positive.pass = false; }, 'A2_positive_green',
    '正本没绿（负对照的红失去前提）'],
  ['p5e2_neg_compiled.json', d => { d.positive.bufChecks = d.frames - 1; }, 'A3_positive_full_frames',
    '正本文称跑满 frames 实则少一帧'],
  ['p5e3_neg_idiomspan.json', d => { d.negative.bufChecks = null; }, 'A4_verdict_branch',
    'EQUIVALENT 腿没跑满（"没咬"被伪装成"没跑"）'],
  ['p5e2_neg_compiled.json', d => { d.caught = false; }, 'A10_flags_consistent',
    'verdict=CAUGHT 但 caught 布尔为 false'],
  ['p5e2_neg_compiled.json', d => { d.negative.crash = true; }, 'A5_firstfail_text',
    '状态叉文本配 crash=true（文本与布尔分家）'],
  ['p5e2_neg_translated.json', d => { d.negative.crash = false; }, 'A5_firstfail_text',
    '崩溃叉文本配 crash=false'],
  ['p5e2_neg_translated.json', d => { d.negative.firstFailText = d.negative.firstFailText.replace(/^frame \d+/, 'frame 4242'); }, 'A5_firstfail_text',
    '首叉文本的帧号被手改成另一枚（与 firstFailFrame 不再互证）'],
  ['p5e2_neg_compiled.json', d => { d.positive.idiomRoutines = 919; }, 'A11_idiom_routines',
    '非 idiom 腿混进 idiom 专属字段（两条路线的读数件混形）'],
  ['p5e2_neg_compiled.json', d => { d.instrumentSha = '0'.repeat(64); }, 'A9_instrument_sha',
    '仪器 sha 与盘上现读脱钩'],
  ['p5e2_neg_compiled.json', d => { d.tape = 'tapes/tape_does_not_exist.json'; }, 'A12_tape_onsite',
    '声称用的带子不在盘上'],
  ['p5e2_neg_compiled.json', d => { d.route = 'translated'; }, 'X1_route_unique',
    'route 与另一枚重名（名册虚增）'],
  ['p5e2_neg_compiled.json', d => { delete d.verdict; }, 'A1_schema',
    'schema：必备字段 verdict 被删'],
];

const TMP = fs.mkdtempSync(path.join(os.tmpdir(), 'p5e26_negctl.'));
function run(dir) {
  const r = cp.spawnSync(process.execPath, [TOOL, '--dir=' + dir, '--expect-n=' + BASE.length],
    { cwd: W, env: Object.assign({}, process.env, { W }), encoding: 'utf8' });
  return { rc: r.status, out: (r.stdout || '') + (r.stderr || '') };
}
let bad = 0;
// 空白对照：底本原样复制 ⇒ 必须绿
fs.mkdirSync(path.join(TMP, 'blank'));
BASE.forEach(f => fs.copyFileSync(path.join(SRC, f), path.join(TMP, 'blank', f)));
const blank = run(path.join(TMP, 'blank'));
const blankOk = blank.rc === 0;
console.log(`${blankOk ? 'ok ' : 'RED'} BLANK 底本原样 4 枚 rc=${blank.rc}（空白对照：审计器在临时目录里也得给绿）`);
if (!blankOk) { bad++; console.log(blank.out.split('\n').filter(l => /^RED/.test(l)).slice(0, 6).map(l => '     | ' + l).join('\n')); }

CASES.forEach((c, i) => {
  const [file, mutate, wantId, desc] = c;
  const dir = path.join(TMP, 'c' + i);
  fs.mkdirSync(dir);
  BASE.forEach(f => fs.copyFileSync(path.join(SRC, f), path.join(dir, f)));
  const p = path.join(dir, file);
  const d = JSON.parse(fs.readFileSync(p, 'utf8'));
  mutate(d);
  fs.writeFileSync(p, JSON.stringify(d, null, 2) + '\n');
  const r = run(dir);
  const named = new RegExp('RED ' + file.replace(/\./g, '\\.') + '\\b[\\s\\S]*?\\|\\s*' + wantId + '\\b').test(r.out)
    || new RegExp('RED \\(跨枚\\) ' + wantId).test(r.out);
  const ok = r.rc !== 0 && named;
  if (!ok) bad++;
  console.log(`${ok ? 'ok ' : 'RED'} ${String(i + 1).padStart(2, ' ')} ${file.padEnd(30)} 注入「${desc}」⇒ rc=${r.rc} 点名 ${wantId} ${named ? 'yes' : 'no'}`);
  if (!ok) console.log(r.out.split('\n').filter(l => /^RED|==/.test(l)).slice(0, 8).map(l => '     | ' + l).join('\n'));
});
fs.rmSync(TMP, { recursive: true, force: true });
console.log(`== p5e26_neg_field_audit_selftest ${bad === 0 ? 'ok' : 'RED'} cases=${CASES.length} blank=1 bad=${bad}（底本 ${BASE.length} 枚：${BASE.join(', ')}）`);
process.exit(bad === 0 ? 0 : 1);
