#!/usr/bin/env bash
# Fetch the MIT-licensed golden oracle (apple2js + its cpu6502 submodule) into
# workshop/vendor/. Nothing here is committed: vendor/ and node_modules/ are
# gitignored. Re-run is idempotent.
set -eu
DIR="$(cd "$(dirname "$0")/.." && pwd)"
VENDOR="$DIR/vendor"
mkdir -p "$VENDOR"

clone() { # url dir
  if [ -d "$2" ]; then echo "have $2"; else
    git clone --depth 1 "$1" "$2"
  fi
}

clone https://github.com/whscullin/apple2js "$VENDOR/apple2js"
clone https://github.com/whscullin/cpu6502   "$VENDOR/cpu6502"

# apple2js imports the bare specifier '@whscullin/cpu6502'; point it at the
# TypeScript sources so `npx tsx` can run the harness without a build step.
SHIM="$DIR/node_modules/@whscullin/cpu6502"
mkdir -p "$SHIM"
printf '{"name":"@whscullin/cpu6502","version":"0.0.1","type":"module","main":"js/index.ts"}\n' > "$SHIM/package.json"
ln -sfn ../../../vendor/cpu6502/js "$SHIM/js"

echo "golden ready. Set SABOTAGE_BIN=/path/to/Sabotage (14080 bytes) and run:"
echo "  cd $DIR && npx --yes tsx@4.23.15 tools/a2_golden.ts --frames 120 --out evidence/golden.trace.json"
