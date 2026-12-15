#!/usr/bin/env bash
# 共享 Apple II golden 资源：把 apple2js + cpu6502（MIT）vendor 到本包 vendor/，
# 建 node_modules/@whscullin/cpu6502 shim（裸说明符 → vendor/cpu6502 源码）与 esbuild 依赖。
# 幂等；github 不可达时用 --seed-from <已有 vendor 根>（如 sabotage_js/workshop/vendor）复制。
# 用法: bash setup_golden.sh [--seed-from /path/to/existing/vendor]
set -eu
DIR="$(cd "$(dirname "$0")" && pwd)"
VENDOR="$DIR/vendor"
SEED=""
if [ "${1:-}" = "--seed-from" ]; then SEED="${2:-}"; fi
mkdir -p "$VENDOR"

if [ -n "$SEED" ]; then
  echo "seed vendor from $SEED"
  [ -d "$SEED/apple2js" ] && cp -r "$SEED/apple2js" "$VENDOR/apple2js" || echo "!! no $SEED/apple2js"
  [ -d "$SEED/cpu6502" ] && cp -r "$SEED/cpu6502" "$VENDOR/cpu6502" || echo "!! no $SEED/cpu6502"
else
  clone() { if [ -d "$2" ]; then echo "have $2"; else git clone --depth 1 "$1" "$2"; fi; }
  clone https://github.com/whscullin/apple2js "$VENDOR/apple2js"
  clone https://github.com/whscullin/cpu6502   "$VENDOR/cpu6502"
fi

# esbuild（build-run.js 需要）。必须“先装再建 shim”：npm --no-save 在无 package.json 时
# 会重建 node_modules，把后建的手工 shim 清掉。
mkdir -p "$DIR/node_modules"
if [ ! -d "$DIR/node_modules/esbuild" ]; then
  ( cd "$DIR" && npm i --no-save esbuild >/dev/null 2>&1 ) || echo "!! npm i esbuild 失败（可手动在 $DIR 跑 npm i -D esbuild）"
fi

# node_modules shim: vendor 内 TS 模块裸引 @whscullin/cpu6502（main=js/index.ts）
SHIM="$DIR/node_modules/@whscullin/cpu6502"
mkdir -p "$SHIM"
printf '{"name":"@whscullin/cpu6502","version":"0.0.1","type":"module","main":"js/index.ts"}\n' > "$SHIM/package.json"
ln -sfn ../../../vendor/cpu6502/js "$SHIM/js"

echo "golden ready."
