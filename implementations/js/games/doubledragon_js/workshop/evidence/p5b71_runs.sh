#!/usr/bin/env bash
# P5b71 验收跑：本批不重跑机器，输入＝P5b70 已钉事件流（先跑 evidence/p5b70_runs.sh 得到 /tmp/p70_run）。
# 五步：① 输入 sha256 对账 ② 分析器两跑逐字节 SAME＋逐带单跑与全带一致 ③ 证人缺省档 FAIL=[] 两跑 SAME
#       ④ 钉档可重现（P71_PINOUT=1 重导出 cmp 入库件）＋两通道（分析器 vs 证人）逐组比对违例 0 ⑤ 变异电池
# 用法: bash evidence/p5b71_runs.sh [输出目录=/tmp/p71_run] [输入目录=/tmp/p70_run]
set -u
WS="$(cd "$(dirname "$0")/.." && pwd)"; cd "$WS" || exit 1
RUN="${1:-/tmp/p71_run}"; SRC="${2:-/tmp/p70_run}"
mkdir -p "$RUN"; rc=0
echo "== ① 输入事件流 sha256 对账（钉在 p5b71_checksums.txt 的 input: 行）=="
grep '^input:' evidence/p5b71_checksums.txt | while read -r tag h f; do
  a=$(sha256sum "$SRC/$(basename "$f")" | cut -d' ' -f1)
  [ "$a" = "$h" ] && echo "SAME $f" || { echo "DIFF $f got=$a want=$h"; rc=1; }
done
[ $rc -ne 0 ] && { echo "输入流与钉档不一致 ⇒ 先跑 bash evidence/p5b70_runs.sh 重建"; exit 1; }
echo "== ② 分析器：全带两跑逐字节 SAME＋逐带单跑一致 =="
# stdout 末行的 [json] 汇总路径随 --json 参数变 ⇒ 逐字节比对前先剥掉这一行（p5b70 的 GEN→ 同例）
for r in a b; do python3 evidence/p5b71_handler_life.py "$SRC" --json "$RUN/p71_agg_$r.json" 2>&1 \
    | grep -v '^\[json\]' > "$RUN/p71_$r.md" || exit 1; done
cmp "$RUN/p71_a.md" "$RUN/p71_b.md" && echo "SAME 分析器全带两跑" || exit 1
for b in 0 1 2 3; do python3 evidence/p5b71_handler_life.py "$SRC" --bands "$b" > "$RUN/p71_band$b.md" || exit 1; done
python3 - "$SRC" "$RUN" <<'PY' || exit 1
import json,os,sys,re
src,run=sys.argv[1],sys.argv[2]
A=json.load(open(os.path.join(run,"p71_agg_a.json")))
bad=0
for b in "0123":
    ref=json.load(open(os.path.join(src,"b%s.json"%b)))
    a=A[b]
    # 量具自纠 42：上面两行是首版推导路径的残留（三元组解包成两个变量），一进循环即抛 ⇒ 删掉，实校对走 checks 表
    checks=[("windows",ref["meta"]["windows"]["total"]),("Kwin",ref["kernel"]["win"]),
            ("VwinPub",ref["writes"]["inWindow"]),("unclosed",ref["wstat"]["unclosedAtEnd"]),
            ("spanMaxC6",ref["meta"]["windows"]["spanMax6"]),("spanMaxC12",ref["meta"]["windows"]["spanMax12"])]
    for k,v in checks:
        got=a["spanMax"]["C6"] if k=="spanMaxC6" else a["spanMax"]["C12"] if k=="spanMaxC12" else a[k]
        if got!=v: print("DIFF band%s %s got=%s want=%s"%(b,k,got,v)); bad+=1
    txt=open(os.path.join(run,"p71_band%s.md"%b),encoding="utf-8").read()
    if "False" in txt: print("DIFF band%s 交叉核对行出现 False"%b); bad+=1
print("② 逐带单跑与 p5b70 发表数对账违例 =",bad)
sys.exit(1 if bad else 0)
PY
echo "== ③ 证人缺省档：两跑逐字节 SAME＋FAIL=[] =="
for r in a b; do python3 evidence/p5b71_witness.py "$SRC" > "$RUN/wit_$r.txt" 2>&1 || { echo "证人 FAIL≠[]（rc=$?）"; exit 1; }; done
cmp "$RUN/wit_a.txt" "$RUN/wit_b.txt" && echo "SAME 证人两跑" || exit 1
grep -q '^FAIL= \[\]$' "$RUN/wit_a.txt" && echo "PASS 证人 FAIL=[]" || exit 1
echo "== ④ 钉档可重现＋两通道逐组比对 =="
mkdir -p "$RUN/pinout"
P71_PINOUT=1 python3 evidence/p5b71_witness.py "$SRC" > "$RUN/pinout.txt" 2>&1 || exit 1
# 量具自纠 41：P71_PINOUT=1 把钉档写进「输入目录」（witness 的 RUN＝argv[1]＝$SRC），首版这里比 $RUN ⇒ 只能靠碰巧同目录才绿
for b in 0 1 2 3; do cmp "$SRC/p5b71_pin_band$b.json" "evidence/p5b71_pin_band$b.json" && echo "SAME pin band$b"; done
python3 - "$RUN" <<'PY' || exit 1
import json,sys,os
run=sys.argv[1]
A=json.load(open(os.path.join(run,"p71_agg_a.json"))); bad=0
for b in "0123":
    P=json.load(open("evidence/p5b71_pin_band%s.json"%b))
    W={tuple(r[:3]):r for r in P["handlers"]}
    for h in A[b]["handlers"]:
        k=(h["chain"],h["idx"],h["handler"])
        if k not in W: print("只分析器有",b,k); bad+=1; continue
        r=W[k]
        mine=[h["win"],h["winK"],h["winKpos"],h["ldDistWin"],h["ldAngWin"],
              [h["src"][x] for x in ("self","sameH","otherH","outside","none")]]
        if mine!=r[3:9]: print("字段不符",b,k,mine,r[3:9]); bad+=1
        for i,f in enumerate(("dist","ang","i43")):
            if sorted(x[0] for x in r[9+i])!=sorted(h["sites"][f]): print("站集合不符",b,k,f); bad+=1
            if sum(x[1] for x in r[9+i])!=h["nV"][f]: print("站笔数不符",b,k,f); bad+=1
        if r[12]!=h["cons"]: print("消费分布不符",b,k); bad+=1
    if set(W)-{(h["chain"],h["idx"],h["handler"]) for h in A[b]["handlers"]}:
        print("只证人有",b); bad+=1
print("④ 两通道（分析器 vs 证人）逐组比对违例 =",bad)
sys.exit(1 if bad else 0)
PY
echo "== ⑤ 变异电池 =="
python3 evidence/p5b71_battery.py "$SRC" | tee "$RUN/battery_out.txt" | tail -3
