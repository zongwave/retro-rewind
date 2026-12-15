#!/usr/bin/env node
// build-run.js — 统一构建+运行：用 esbuild(target es2019) 把 src/*.ts bundle 成单文件再 node 跑。
//
// ★为什么 es2019（踩坑统一在此消化，别重复）：
//   apple2js 的类字段在 esnext（tsx 默认）下按原生字段语义初始化，
//   `memE0_FF=[this.rom, …]` 会先于参数属性 `this.rom=rom` 求值 ⇒ `_pages[0][$FF]`=undefined ⇒
//   cpu.reset 读复位向量即崩。target<es2022 让字段回到"构造体内赋值"、顺序与 apple2js 的 Babel/Jest 一致。
//
// 用法: node build-run.js src/swash_record.ts [--frames N ... args]
const { build } = require('esbuild');
const { execFileSync } = require('child_process');
const path = require('path');
(async () => {
  const entry = path.resolve(process.argv[2]);
  const args = process.argv.slice(3);
  const out = path.join(__dirname, 'build', 'out.cjs');
  require('fs').mkdirSync(path.join(__dirname, 'build'), { recursive: true });
  await build({
    entryPoints: [entry], bundle: true, outfile: out, format: 'cjs', target: 'es2019',
    platform: 'node', logLevel: 'error',
  });
  console.error("[build-run] running", out, args.join(' '));
  const res = execFileSync(process.execPath, [out, ...args], { stdio: 'inherit' });
  process.exit(res);
})().catch(e => { console.error(e); process.exit(1); });
