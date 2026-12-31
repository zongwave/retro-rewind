#!/usr/bin/env node
/*
 * p5d5_pack.js — workshop 运行流的可获取归档（issue #2 的 P2「long-run JSONL 归档」交账件）
 *
 * 背景：本线各批的 long-run 运行流（jsonl／探针／闸门日志）历来不入库，只在
 *   evidence/*_checksums.txt 里以 `run:`／`probe:` 行钉 sha256 ⇒ 第三方 clone 之后
 *   拿到的是"sha 钉"而不是"数据"，复核成本落在作者本地的 /tmp 上。
 * 本件把**当时钉过、且此刻仍在盘上**的那些运行流，逐条验 sha 后打成一枚**确定性**
 *   tar.gz 落进 evidence/，并生成解包自验件 ⇒ 第三方 clone 后一条命令即可自证。
 *
 * 口径（四条硬规矩）：
 *   1) 条目清单**只来自** evidence/*_checksums.txt 里指向 /tmp 的钉值行（PIN_KINDS 四种前缀，
 *      不另立名册）；每条都现场 sha256 与钉值比对；不等＝lost(SHA-MISMATCH)，缺失＝lost(ABSENT)
 *      —— 两种都不入库，且都如实登记，不含糊成"全部已归档"。
 *   1b) 覆盖账要算全：能解析到**仓内文件**的钉值行（tool:/doc:／仓内 input: 钉的 tapes／evidence）本来就
 *      随仓库可获取 ⇒ 不进清单；指向作者本机的行（run:/probe:/input:/leg:，绝对路径或已解析不到的相对名）
 *      全进 ⇒ counts 就是"可获取 / 已不可获取"的总账，不留"看起来全归档了"的错觉。
 *   2) 确定性：条目按归档名排序；tar 头写死 mode/uid/gid/mtime=0/uname=gname=""/ustar；
 *      gzip level 9（node zlib 写 MTIME=0）⇒ 同一盘内容两次打包逐字节相同（自证：--selfcheck）。
 *   3) 归档名一律相对路径（p5d5_run_streams/<批次>/<原相对名>），不把 /tmp 绝对路径带进 tar。
 *
 * 用法：
 *   node tools/p5d5_pack.js                 # 打包 + 写 json 报告（evidence/）
 *   node tools/p5d5_pack.js --verify        # 只验：解包 tgz，逐条比 sha（对钉值 + 对包内 MANIFEST）
 *   node tools/p5d5_pack.js --selfcheck     # 打两遍比字节（确定性证人，不落盘第二枚）
 *   node tools/p5d5_pack.js --out <dir>     # 改输出目录（复算用；默认 evidence/）
 */
'use strict';
const fs = require('fs');
const path = require('path');
const os = require('os');
const zlib = require('zlib');
const crypto = require('crypto');

const WS = path.resolve(__dirname, '..');
const EV = path.join(WS, 'evidence');
// 进覆盖账的钉值前缀＝"钉在本机 /tmp 上、当年没入库"的那几种（tool:/doc: 钉的是仓内件，不算）
const PIN_KINDS = new Set(['run', 'probe', 'input', 'leg']);
const ROOTNAME = 'p5d5_run_streams';

const argv = process.argv.slice(2);
const arg = (k, d) => { const i = argv.indexOf(k); return i >= 0 ? argv[i + 1] : d; };
const MODE = argv.includes('--verify') ? 'verify' : (argv.includes('--selfcheck') ? 'selfcheck' : 'pack');
const OUTDIR = path.resolve(arg('--out', EV));

const REPRO_PATH = path.join(EV, 'p5d5_reproduced.txt');
const sha256File = (p) => crypto.createHash('sha256').update(fs.readFileSync(p)).digest('hex');
/* 交底侧件：evidence/p5d5_reproduced.txt 逐行列出"当年没入库、原件已被回收、本批按
   入库工具重放且 sha 与钉值相同"的条目 ⇒ 归档不许把它们说成"原件还在"。 */
function readReproduced() {
  if (!fs.existsSync(REPRO_PATH)) return { paths: new Set(), raw: Buffer.alloc(0) };
  const raw = fs.readFileSync(REPRO_PATH);
  const paths = new Set(raw.toString('utf8').split('\n')
    .map((l) => l.replace(/#.*$/, '').trim()).filter((l) => l.startsWith('/')));
  return { paths, raw };
}
const sha256Buf = (b) => crypto.createHash('sha256').update(b).digest('hex');

/* ---------- 1) 条目清单：只从入库的校验和文件里读 ---------- */
function readPins() {
  const files = fs.readdirSync(EV).filter((f) => f.endsWith('_checksums.txt')).sort();
  const pins = [];
  let repoObtainable = 0; // 随仓库本就可获取、因此不进覆盖账的钉值行（证人条数，免得被读成"漏了"）
  for (const f of files) {
    for (const raw of fs.readFileSync(path.join(EV, f), 'utf8').split('\n')) {
      const line = raw.replace(/#.*$/, '').trim();
      const pm = line.match(/^([a-zA-Z_][\w-]*):/);
      if (!pm || !PIN_KINDS.has(pm[1])) continue;
      const [kindTok, sha, rawPath] = line.split(/\s+/);
      const kind = (kindTok || '').replace(/:$/, '');
      // 钉档里有人把路径和注记连着写（`…/x.jsonl（说明）`）⇒ 路径在中文/半角括号处截断
      const srcPath = (rawPath || '').replace(/[（(].*$/, '');
      if (!sha || !srcPath) continue;
      // 覆盖账只收"当年没入库"的件：绝对路径（本机 /tmp）一律进；
      // 相对路径若能从 workshop 或 evidence/ 解析到 ⇒ 那是随仓库本就可获取的输入（tapes/、evidence/）⇒ 不进账
      if (!srcPath.startsWith('/') && (fs.existsSync(path.join(WS, srcPath)) || fs.existsSync(path.join(EV, srcPath)))) { repoObtainable++; continue; }
      const batch = f.replace(/_checksums\.txt$/, '');
      pins.push({ batch, kind, sha, srcPath, archPath: null, checksumsFile: `evidence/${f}` });
    }
  }
  // 归档内相对名：按批次剥掉该批钉档共有的目录前缀（不写死映射 ⇒ 前缀由清单自己算出来，可复算），
  // 批次名做首段，批内保留原目录层级 ⇒ 不带 /tmp 绝对路径，也不会同批撞名。
  const byBatch = new Map();
  for (const p of pins) (byBatch.get(p.batch) || byBatch.set(p.batch, []).get(p.batch)).push(p);
  for (const [batch, list] of byBatch) {
    let common = null;
    for (const p of list) {
      const segs = p.srcPath.split('/').slice(0, -1);
      if (common === null) { common = segs; continue; }
      let i = 0; while (i < common.length && i < segs.length && common[i] === segs[i]) i++;
      common = common.slice(0, i);
    }
    const prefix = (common || []).join('/') + '/';
    for (const p of list) {
      const rel = p.srcPath.startsWith(prefix) ? p.srcPath.slice(prefix.length) : p.srcPath.replace(/^\/+/, '');
      p.archPath = `${ROOTNAME}/${batch}/${rel}`;
    }
  }
  pins.sort((a, b) => (a.archPath < b.archPath ? -1 : a.archPath > b.archPath ? 1 : 0));
  // 归档名冲突必须当场炸（两条钉指到同一枚归档名＝口径出错了）
  const seen = new Map();
  for (const p of pins) {
    if (seen.has(p.archPath) && seen.get(p.archPath) !== p.srcPath) {
      throw new Error(`archPath collision: ${p.archPath} <= ${seen.get(p.archPath)} / ${p.srcPath}`);
    }
    seen.set(p.archPath, p.srcPath);
  }
  pins.repoObtainable = repoObtainable;
  return pins;
}

/* ---------- 2) 确定性 tar（ustar，无目录项随机量） ---------- */
function oct(n, len) { return n.toString(8).padStart(len - 1, '0') + '\0'; }
function tarHeader(name, size, typeflag, mode) {
  const h = Buffer.alloc(512);
  const nb = Buffer.from(name, 'utf8');
  if (nb.length > 100) throw new Error(`tar name too long: ${name}`);
  nb.copy(h, 0);
  Buffer.from(oct(mode, 8)).copy(h, 100);      // mode
  Buffer.from(oct(0, 8)).copy(h, 108);         // uid
  Buffer.from(oct(0, 8)).copy(h, 116);         // gid
  Buffer.from(oct(size, 12)).copy(h, 124);     // size
  Buffer.from(oct(0, 12)).copy(h, 136);        // mtime = 0（可复算：不带文件时间戳）
  Buffer.from('        ').copy(h, 148);        // chksum 占位（空格）
  h.write(typeflag, 156);
  Buffer.from('ustar\0').copy(h, 257);
  Buffer.from('00').copy(h, 263);
  let sum = 0; for (const b of h) sum += b;
  Buffer.from(sum.toString(8).padStart(6, '0') + '\0 ').copy(h, 148);
  return h;
}
function buildTar(entries) {
  // entries: [{name, buf}]；目录项自动补齐，按名字典序（目录名是其子项的前缀 ⇒ 必在前）
  const dirs = new Set();
  for (const e of entries) {
    const segs = e.name.split('/').slice(0, -1);
    for (let i = 1; i <= segs.length; i++) dirs.add(segs.slice(0, i).join('/'));
  }
  const all = [
    ...[...dirs].sort().map((d) => ({ name: d + '/', buf: Buffer.alloc(0), type: '5', mode: 0o755 })),
    ...entries.map((e) => ({ name: e.name, buf: e.buf, type: '0', mode: 0o644 })),
  ].sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  const chunks = [];
  for (const e of all) {
    chunks.push(tarHeader(e.name, e.buf.length, e.type, e.mode));
    chunks.push(e.buf);
    const pad = (512 - (e.buf.length % 512)) % 512;
    if (pad) chunks.push(Buffer.alloc(pad));
  }
  chunks.push(Buffer.alloc(1024)); // 结尾两个零块
  return Buffer.concat(chunks);
}
function parseTar(buf) {
  const out = [];
  let off = 0;
  while (off + 512 <= buf.length) {
    const h = buf.subarray(off, off + 512);
    if (h.every((b) => b === 0)) break;
    const name = h.subarray(0, 100).toString('utf8').replace(/\0.*$/, '');
    const prefix = h.subarray(345, 500).toString('utf8').replace(/\0.*$/, '');
    const full = prefix ? `${prefix}/${name}` : name;
    const size = parseInt(h.subarray(124, 136).toString('ascii').replace(/\0.*$/, '').trim() || '0', 8);
    const type = String.fromCharCode(h[156]);
    const data = buf.subarray(off + 512, off + 512 + size);
    if (type === '0') out.push({ name: full, buf: Buffer.from(data) });
    off += 512 + Math.ceil(size / 512) * 512;
  }
  return out;
}

/* ---------- 3) 组包内容 ---------- */
function build() {
  const pins = readPins();
  const repro = readReproduced();
  const present = [];
  const lost = [];
  for (const p of pins) {
    if (!fs.existsSync(p.srcPath)) { lost.push({ ...p, why: 'ABSENT' }); continue; }
    const buf = fs.readFileSync(p.srcPath);
    const got = sha256Buf(buf);
    if (got !== p.sha) { lost.push({ ...p, why: 'SHA-MISMATCH', got }); continue; }
    present.push({ ...p, size: buf.length, buf, reproduced: repro.paths.has(p.srcPath) });
  }
  // 交底件里点了名、但这次没进档的条目＝清单与实盘脱节，必须当场炸（不许留一条对不上号的交底）
  const archivedSrc = new Set(present.map((p) => p.srcPath));
  const reproStale = [...repro.paths].filter((p) => !archivedSrc.has(p));
  if (reproStale.length) throw new Error(`p5d5_reproduced.txt 点名但没进档: ${reproStale.join(' , ')}`);
  const manifestLines = present.map((p) => `${p.sha}  ${path.posix.relative(ROOTNAME, p.archPath)}`);
  const provenance = {
    name: ROOTNAME,
    purpose: 'issue #2 P2：把 long-run 运行流从"只钉 sha"变成"可获取归档"',
    pinnedFrom: 'evidence/*_checksums.txt 里指向作者本机的钉值行（run:/probe:/input:/leg:；能解析到仓内文件的行不算，那些随仓库本就可获取）',
    packer: 'tools/p5d5_pack.js',
    determinism: 'tar 头 mode 0644／0755、uid=gid=0、mtime=0、uname=gname=""、ustar00；gzip level 9（MTIME=0）',
    nodeVersion: process.version,
    counts: { pinned: pins.length, archived: present.length, lost: lost.length, reproduced: present.filter((p) => p.reproduced).length, repoObtainable: pins.repoObtainable },
    reproducedNote: 'counts.reproduced 条＝原件已被 /tmp 回收、本批按入库工具重放且 sha 与钉值逐条相同（来路见 REPRODUCED.txt）',
    archivedRawBytes: present.reduce((s, p) => s + p.size, 0),
    byBatch: {},
    lost: lost.map((p) => ({ batch: p.batch, kind: p.kind, sha: p.sha, srcPath: p.srcPath, why: p.why, checksumsFile: p.checksumsFile })),
    entries: present.map((p) => ({ batch: p.batch, kind: p.kind, sha: p.sha, srcPath: p.srcPath, archPath: p.archPath, size: p.size, checksumsFile: p.checksumsFile, reproduced: !!p.reproduced })),
  };
  for (const p of present) {
    const b = (provenance.byBatch[p.batch] ||= { archived: 0, rawBytes: 0, pinned: 0, lost: 0 });
    b.archived++; b.rawBytes += p.size;
  }
  for (const p of lost) {
    const b = (provenance.byBatch[p.batch] ||= { archived: 0, rawBytes: 0, pinned: 0, lost: 0 });
    b.lost++;
  }
  for (const p of pins) provenance.byBatch[p.batch].pinned++;
  const readme = [
    `# ${ROOTNAME} — workshop 运行流可获取归档（issue #2 的 P2 交账）`,
    '',
    '本包内容＝本仓 evidence/*_checksums.txt 里以 `run:`／`probe:` 钉过 sha 的运行流中，',
    '**打包时仍在作者盘上**的那一批。原本不入库，只为降低第三方复核成本而归档。',
    '',
    '## 复核（两条口径都通）',
    '1) 本包内自洽：解包后 `sha256sum -c MANIFEST.sha256`（在包根目录下跑）。',
    '2) 与本仓钉值对账：`node tools/p5d5_pack.js --verify`（在 workshop 目录下跑）。',
    '',
    '## 目录名规则',
    '`<批次>/<去掉 /tmp 前缀的原路径>`；批次名＝对应的 `<batch>_checksums.txt` 前缀。',
    '',
    '## 未归档（如实登记，不写成"全部已归档"）',
    `钉住 ${pins.length} 条／归档 ${present.length} 条／未归档 ${lost.length} 条`
    + `（另有 ${pins.repoObtainable} 条钉的是仓内文件，随 clone 本就可获取 ⇒ 不入本包）。`,
    '未归档条目见 PROVENANCE.json 的 lost 数组（sha 仍在各 _checksums.txt 里，数据不在盘上 ⇒ 无法归档）。',
    '',
    `## 重放件交底（不许读成"原件还在"）`,
    `其中 ${present.filter((p) => p.reproduced).length} 条的**原件已被 /tmp 回收**，本批用入库工具按记录在案的重放命令`,
    '重新生成，逐条 sha256 与 `_checksums.txt` 的钉值相同 ⇒ 本包内容与当年钉住的运行流逐字节同一，',
    '但它们是**重放件**不是当年那一份文件本体。命令与工具 sha 见本包 `REPRODUCED.txt`。',
    '',
    '## 可复算',
    'tar 头与 gzip 头不含时间戳与本机名 ⇒ 同一批输入两次打包逐字节相同（`node tools/p5d5_pack.js --selfcheck`）。',
    '',
  ].join('\n');
  const entries = [
    ...present.map((p) => ({ name: p.archPath, buf: p.buf })),
    { name: `${ROOTNAME}/MANIFEST.sha256`, buf: Buffer.from(manifestLines.join('\n') + '\n', 'utf8') },
    { name: `${ROOTNAME}/PROVENANCE.json`, buf: Buffer.from(JSON.stringify(provenance, null, 1) + '\n', 'utf8') },
    { name: `${ROOTNAME}/README.md`, buf: Buffer.from(readme, 'utf8') },
    ...(repro.raw.length ? [{ name: `${ROOTNAME}/REPRODUCED.txt`, buf: repro.raw }] : []),
  ];
  const tar = buildTar(entries);
  const gz = zlib.gzipSync(tar, { level: 9 });
  return { pins, present, lost, provenance, tar, gz };
}

/* ---------- 4) 三种模式 ---------- */
if (MODE === 'selfcheck') {
  const a = build().gz;
  const b = build().gz;
  const same = a.equals(b);
  console.log(`SELFCHK ${same ? 'ok' : 'FAIL'} bytes=${a.length} sha=${sha256Buf(a).slice(0, 16)}`);
  process.exitCode = same ? 0 : 1;
} else if (MODE === 'verify') {
  const tgzPath = path.join(EV, 'p5d5_run_streams.tar.gz');
  const gz = fs.readFileSync(tgzPath);
  const tar = zlib.gunzipSync(gz);
  const files = parseTar(tar);
  const pins = readPins();
  const byArch = new Map(files.map((f) => [f.name, f]));
  const manifest = byArch.get(`${ROOTNAME}/MANIFEST.sha256`);
  if (!manifest) throw new Error('MANIFEST.sha256 missing in archive');
  const manLines = manifest.buf.toString('utf8').trim().split('\n').map((l) => l.split(/\s+/));
  const manBySha = new Map(manLines.map((l) => [l[1], l[0]]));
  let ok = 0; const bad = [];
  for (const p of pins) {
    const f = byArch.get(p.archPath);
    if (!f) continue; // 未归档条目（lost）⇒ 不参与解包对账，见 PROVENANCE.lost
    const got = sha256Buf(f.buf);
    const man = manBySha.get(path.posix.relative(ROOTNAME, p.archPath));
    if (got === p.sha && man === p.sha) ok++;
    else bad.push({ archPath: p.archPath, pinned: p.sha.slice(0, 16), got: got.slice(0, 16), manifest: (man || 'none').slice(0, 16) });
  }
  const prov = JSON.parse(byArch.get(`${ROOTNAME}/PROVENANCE.json`).buf.toString('utf8'));
  // 包内多余条目（不在钉值清单里）＝口径漂移，也算红
  const pinnedArch = new Set(pins.map((p) => p.archPath));
  const extra = files.filter((f) => !pinnedArch.has(f.name)
    && !['MANIFEST.sha256', 'PROVENANCE.json', 'README.md', 'REPRODUCED.txt'].includes(path.posix.basename(f.name)));
  console.log(`UNPACK VERIFY ${bad.length === 0 && extra.length === 0 ? 'ok' : 'FAIL'}`
    + ` archived_ok=${ok}/${prov.counts.archived} lost_registered=${prov.counts.lost}`
    + ` extra=${extra.length} tgz_sha=${sha256Buf(gz).slice(0, 16)}`);
  for (const x of [...bad, ...extra.map((f) => ({ archPath: f.name, pinned: '-', got: 'not-pinned' }))]) console.log('  BAD ' + JSON.stringify(x));
  process.exitCode = (bad.length === 0 && extra.length === 0) ? 0 : 1;
} else {
  const { pins, present, lost, provenance, gz } = build();
  fs.mkdirSync(OUTDIR, { recursive: true });
  const tgzPath = path.join(OUTDIR, 'p5d5_run_streams.tar.gz');
  fs.writeFileSync(tgzPath, gz);
  const report = {
    tool: 'tools/p5d5_pack.js',
    archive: 'evidence/p5d5_run_streams.tar.gz',
    archiveSha: sha256File(tgzPath),
    archiveBytes: gz.length,
    nodeVersion: process.version,
    counts: provenance.counts,
    archivedRawBytes: provenance.archivedRawBytes,
    byBatch: provenance.byBatch,
    lost: provenance.lost,
    reproducedNote: provenance.reproducedNote,
    reproduced: provenance.entries.filter((e) => e.reproduced).map((e) => ({ batch: e.batch, sha: e.sha, archPath: e.archPath, srcPath: e.srcPath })),
    entries: provenance.entries.map((e) => ({ batch: e.batch, kind: e.kind, sha: e.sha, archPath: e.archPath, size: e.size, checksumsFile: e.checksumsFile, reproduced: e.reproduced })),
    tally: { pinned: pins.length, archived: present.length, lost: lost.length },
  };
  fs.writeFileSync(path.join(OUTDIR, 'p5d5_pack.json'), JSON.stringify(report, null, 1) + '\n');
  console.log(`PACK ok entries=${present.length}/${pins.length} lost=${lost.length}`
    + ` reproduced=${provenance.counts.reproduced} raw=${provenance.archivedRawBytes}`
    + ` tgz=${gz.length} sha=${report.archiveSha.slice(0, 16)}`);
  console.log(`out: ${tgzPath}`);
  console.log(`out: ${path.join(OUTDIR, 'p5d5_pack.json')}`);
}
