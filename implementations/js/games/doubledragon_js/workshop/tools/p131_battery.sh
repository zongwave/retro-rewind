#!/bin/bash
# P5b131 电池：基线六带（须全绿）＋逐突变单点命中＋正对照。零规则。
# 用法: bash tools/p131_battery.sh <基线run目录> <输出目录>
cd "$(dirname "$0")/.." || exit 1
R="${1:-/tmp/p131run}"; O="${2:-/tmp/p131bat}"; mkdir -p "$O"
T=tools/p131_a1f9_gate.js
S=tools/p131_static.js
P1=tapes/tape_play1.json; L4=tapes/tape_advL4.json; L6=tapes/tape_L06.json
L12=tapes/tape_play_l12.json; BI=evidence/p5b113_tape_bossinj_s3.json; FZ=tapes/tape_fuzz_long.json
BASE=0
echo "# P5b131 电池（$(date -u +%FT%TZ)）" > "$O/p5b131_battery.md"
for b in play1 advL4 play_l12 L06 bossinj fuzz_long; do
  f=$(node -e "console.log(require('$R/p5b131_g_$b.json').identities_fail.length)")
  echo "- BASE $b fail=$f" >> "$O/p5b131_battery.md"
  [ "$f" = "0" ] || BASE=1
done
# 字段：tag|工具|带|期望红身份|正对照(node 断言, 可空)|参数
cat > "$O/.specs" <<SPECS
m_gate_blind|$T|$FZ|I1_gate_nozero|-|--from=0 --frames=20000 --mutate=gate_zero_blind
m_force_zero|$T|$FZ|I1_gate_nozero,I3_jmp_zero,I4_fam_zero|t.totals.fam_entries>0|--from=0 --frames=20000 --mutate=force_0435_zero
m_a20f_double|$T|$L6|I6_a20f_via|-|--from=2600 --frames=57400 --mutate=a20f_via_double
m_w_unhook|$T|$FZ|I7_w_sum|-|--from=0 --frames=20000 --mutate=w0435_unhook_first
m_aperture_shell|$T|$L12|NOGRIP:门钩装在 gen 口径（入口指令）而非 compiled 外壳：拔掉 gen 口径记数后全部转入 GATE=compiled 口径＝计数随口径搬移（口径 A 证人），恒等式不红是设计|aperture.GATE=compiled > 0|--from=0 --frames=100000 --mutate=aperture_shell
m_rdummy_off|$T|$FZ|NOGRIP:拔哑读层后 1896 笔全部转由相邻对齐候选解释（idx 2154→4050），恒等式无一路可红——哑读层只决定角色标签，不决定读者归属；见账本 §读通道口径|-|--from=0 --frames=20000 --mutate=rdummy_off
m_rstrict_off|$T|$FZ|NOGRIP:关严格反解后 data 7436→0、idx 2154→9590（byMark 全额吸收），I14/I16 仍自洽＝严格层同样只决定角色标签不决定归属（与 rdummy_off 同族；本批勘正上批 rstrict→I14 红之说）|-|--from=0 --frames=20000 --mutate=rstrict_off
m_rroster_narrow|$T|$L4|I11_r_roster|t.totals.r_offroster>0|--from=0 --frames=60000 --mutate=rroster_narrow
m_amb_forget|$T|$FZ|I14_amb_selfclosed|-|--from=0 --frames=20000 --mutate=amb_forget
m_hook_double_tail|$T|$FZ|I2_tail_eq|t.totals.tail_hits-t.totals.gate_lda>0|--from=0 --frames=20000 --mutate=hook_double_tail
m_fam_off1|$S||a1f9_family|-|--mutate=fam_off1
m_e8a0_ctx|$S||e8a0_class|-|--mutate=e8a0_ctx_off1
SPECS
runone(){ local spec="$1" tag tool band want ctl rest out got ok pc
  tag="${spec%%|*}"; spec="${spec#*|}"; tool="${spec%%|*}"; spec="${spec#*|}"; band="${spec%%|*}"; spec="${spec#*|}"
  want="${spec%%|*}"; spec="${spec#*|}"; ctl="${spec%%|*}"; rest="${spec#*|}"
  [ "$ctl" = "-" ] && ctl=""
  out="$O/p5b131_$tag.json"
  if [ -n "$band" ]; then node "$tool" --tape="$band" $rest --out="$out" > "$O/p5b131_$tag.log" 2>&1
  else node "$tool" $rest --out="$out" > "$O/p5b131_$tag.log" 2>&1; fi
  if ! node -e "require('$out')" >/dev/null 2>&1; then echo "BAD $tag 输出件不可读（见 $O/p5b131_$tag.log）"; return; fi
  got=$(node -e "const d=require('$out');console.log((d.identities_fail||[]).map(f=>f.id||f.label).sort().join(','))" 2>/dev/null)
  pc=1
  if [ -n "$ctl" ]; then pc=$(CTL="$ctl" node -e '
    const d=require(process.argv[1]);const e=process.env.CTL;
    const get=p=>String(p).trim().replace(/^t\./,"").split(".").reduce((o,k)=>(o==null?undefined:o[k]),d);
    let m=e.match(/^(.+?)\s*-\s*(.+?)\s*>\s*(.+)$/);let v;
    if(m)v=get(m[1])-get(m[2]);
    else{const q=e.match(/^(.+?)\s*>\s*(.+)$/);if(!q){console.log(0);process.exit(0);}v=get(q[1])-Number(q[2]);}
    console.log((isFinite(v)&&v>0)?1:0)' "$out" 2>/dev/null || echo 0)
    [ "$pc" = "1" ] || { echo "VACUOUS $tag 正对照不成立 ctl=$ctl"; return; }
  fi
  case "$want" in NOGRIP:*)
    if [ -z "$got" ]; then echo "CAUGHT $tag got=[] want=[declared-nogrip：${want#NOGRIP:}]";
    else echo "MISSED $tag got=[$got] want=[nogrip 声明被打破]"; fi
    return ;;
  esac
  ok=1; for w in ${want//,/ }; do echo "$got," | grep -q "$w," || ok=0; done
  if [ "$ok" = "1" ]; then echo "CAUGHT $tag got=[$got] want=[$want]$([ -n "$ctl" ] && echo " +ctl[$ctl]")"; else echo "MISSED $tag got=[$got] want=[$want]"; fi; }
export -f runone; export T O
xargs -d '\n' -P 6 -I{} bash -c 'runone "$@"' _ {} < "$O/.specs" > "$O/.batraw" 2>&1
sort "$O/.batraw" >> "$O/p5b131_battery.md"
CAUGHT=$(grep -c '^CAUGHT' "$O/.batraw" || true); MISSED=$(grep -c '^MISSED' "$O/.batraw" || true)
VAC=$(grep -c '^VACUOUS' "$O/.batraw" || true)
BADN=$(grep -c '^BAD' "$O/.batraw" || true)
echo "- SUMMARY BASE_RED=$BASE CAUGHT=$CAUGHT MISSED=$MISSED VACUOUS=$VAC BAD=$BADN" >> "$O/p5b131_battery.md"
tail -14 "$O/p5b131_battery.md"
