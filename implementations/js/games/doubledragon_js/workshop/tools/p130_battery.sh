#!/bin/bash
# P5b130 电池：基线六带 w 件（须已绿）+ 逐突变单点命中判定（并行）。零规则。
# 用法: bash tools/p130_battery.sh <基线run目录> <输出目录>
cd "$(dirname "$0")/.." || exit 1
R="${1:-/tmp/p130run2}"; O="${2:-/tmp/p130bat}"; mkdir -p "$O"
T=tools/p130_d1_writer.js
L6=tapes/tape_L06.json; FZ=tapes/tape_fuzz_long.json
BASE=0
echo "# P5b130 电池（$(date -u +%FT%TZ)）" > "$O/p5b130_battery.md"
for b in play1 advL4 play_l12 L06 bossinj fuzz_long; do
  f=$(node -e "console.log(require('$R/p5b130_w_$b.json').identities_fail.length)")
  pm=$(node -e "const t=require('$R/p5b130_w_$b.json').totals;console.log(t.rt_pred_mismatch||0)")
  echo "- BASE $b fail=$f rt_pred_mismatch=$pm" >> "$O/p5b130_battery.md"
  [ "$f" = "0" ] && [ "$pm" = "0" ] || BASE=1
done
cat > "$O/.specs" <<SPECS
m_thr_off1|$L6|I16_pred_zero|--from=2600 --frames=57400 --mutate=thr_off1
m_pred_flip|$L6|I16_pred_zero|--from=2600 --frames=57400 --mutate=predict_flip
m_skip_e0|$L6|I7c_cont_eq_e0|--from=2600 --frames=57400 --mutate=skip_first_e0
m_reader_top|$L6|I6_r_site_sum|--from=2600 --frames=57400 --mutate=reader_skip_top
m_value_post|$FZ|I3_w_pre_chain|--from=0 --frames=20000 --mutate=value_from_post_only
m_ignore_hi_nogrip|$L6|NOGRIP|--from=2600 --frames=57400 --mutate=ignore_hi
SPECS
runone(){ local spec="$1" tag band want out got ok
  tag="${spec%%|*}"; spec="${spec#*|}"; band="${spec%%|*}"; spec="${spec#*|}"; want="${spec%%|*}"; local rest="${spec#*|}"
  out="$O/p5b130_$tag.json"
  node "$T" --tape="$band" $rest --out="$out" > "$O/p5b130_$tag.log" 2>&1
  got=$(node -e "console.log(require('$out').identities_fail.map(f=>f.id).sort().join(','))" 2>/dev/null)
  if [ "$want" = "NOGRIP" ]; then
    if [ -z "$got" ]; then echo "CAUGHT $tag got=[] want=[declared-nogrip：六带 out_above=0，hi 腿带内无样本可红——待证否声明]";
    else echo "MISSED $tag got=[$got] want=[nogrip 声明被意外打破]"; fi
    return; fi
  ok=1; for w in ${want//,/ }; do echo "$got," | grep -q "$w," || ok=0; done
  if [ "$ok" = "1" ]; then echo "CAUGHT $tag got=[$got] want=[$want]"; else echo "MISSED $tag got=[$got] want=[$want]"; fi; }
export -f runone; export T O
xargs -d '\n' -P 6 -I{} bash -c 'runone "$@"' _ {} < "$O/.specs" > "$O/.batraw" 2>&1
sort "$O/.batraw" >> "$O/p5b130_battery.md"
CAUGHT=$(grep -c '^CAUGHT' "$O/.batraw" || true); MISSED=$(grep -c '^MISSED' "$O/.batraw" || true)
echo "- SUMMARY BASE_RED=$BASE CAUGHT=$CAUGHT MISSED=$MISSED" >> "$O/p5b130_battery.md"
tail -14 "$O/p5b130_battery.md"
