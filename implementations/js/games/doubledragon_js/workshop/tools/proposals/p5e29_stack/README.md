# `p5e29_stack/`＝两案**叠加**落地的一键工装（"批准甲＋三道门"＝一条命令）

## 0. 一句话
`land.sh <甲|乙>` 与 `land_gate.sh` 各自都能一条命令落地，但**两案叠不到一起**——
本目录补上叠那一档：`bash land_stack.sh <WORKSHOP_ROOT> <A|B> [none|smoke|full]`
＝先落八枚腿（甲或乙），再把三道字段语义级对账门接到**落出来的**电池字节上，
中间任何一步红都 `exit 1`（绝不"红着也打印 DONE"）。

## 1. 两处实测冲突（这就是为什么必须单独一枚补丁，而不是"先打 01 再打 06"）
| # | 冲突 | 实测（细节见 `../README.md` §5） |
|---|---|---|
| 1 | **补丁上下文**＝01 与 06 都按冻结字节 `f2989a0394feb82f` 生成 | 先落甲案再打官方 06：`patch -p0 --fuzz=0` ⇒ **2/4 hunks FAILED**＋留 `ci_js_battery.sh.rej`＋半落成 `f2260774e0908f64`，而 `bash -n` **仍通过** ⇒ 不查 rc 就是静默半落 |
| 2 | **判据常量**＝06 里 `EXP_FIELD_AUDIT_N=4`，可八枚腿一落 `evidence/` 的 `p5e*_neg_*.json` 变 **12** 枚 | 用 `--fuzz=9` 把 06 硬落到已落甲案的树上再跑 smoke ⇒ `RED (跨枚) X2_expect_n 名册 12 枚 ⇔ 钉值 --expect-n=4`（连带 `p5e26_field_audit_evidence` 红，因为入库件是按 4 枚导的） |

⇒ 本 kit 的补丁＝按"先落甲/先落乙之后的字节"重生成，**且钉值改为 12**；
`land_stack.sh` STEP4 同批重导 `evidence/p5e26_field_audit.json` 并重钉它的 sidecar（不重导则第三道门必红）。
★与单档 gate 的增量对比＝23 行新增里 **22 行逐字节同**，唯一差异就是 `EXP_FIELD_AUDIT_N` 4→12
（⇒ 三道门的语义在叠加档里一字未改，改的只是名册枚数这一枚钉值）。

## 2. 目录
| 件 | 作用 |
|---|---|
| `land_stack.sh` | 一键落地（牙十一口，逐条见文件头注释） |
| `patches/07_gate_on_A.patch` | 基线甲 `3bc6a779c603b3ab` ⇒ `287e11ce3edb906e`（63 行，`-p0 --fuzz=0` 实测整落） |
| `patches/08_gate_on_B.patch` | 基线乙 `a0c9056ec0182d7d` ⇒ `a24beb4af27723ba`（63 行，同上） |

复用而非复制：第一案＝直接调 `../p5e25_8legs/land.sh <root> <A|B> none`；
现值钉重钉＝`../p5e26_gate_proposal/repin_gate.py`；固定点＝`../p5e26_gate_proposal/fp_exp.sh`
（★本脚本**不信它的 rc**，以日志里 `CONVERGED_BOTH` 为准＝`for`+`break` 未收敛会静默落空那枚坑）。

## 3. 重生成配方（第三方拿到新批次基线时照抄；本 kit 两枚补丁就是这么来的）
```bash
# ① 导出副本上落第一案，取"先落甲/先落乙之后"的电池字节当基线
D=$(mktemp -d); git -C <repo> archive <tip> | tar -x -C "$D"
W="$D/implementations/js/games/doubledragon_js/workshop"
bash "$W/tools/proposals/p5e25_8legs/land.sh" "$W" A none     # 乙＝B
cp "$W/tools/ci_js_battery.sh" /tmp/base_battery.sh           # 甲档须 =3bc6a779c603b3ab

# ② 造目标字节：把官方 06 用 --fuzz=9 落到**同一棵树**（实测 hunk 位移 hunk1 fuzz2／hunk2 fuzz1／
#    hunk3·4 offset 80；落完 bash -n 必过），再把那枚钉值按冲突 2 改掉
( cd "$W/tools" && patch -p0 --fuzz=9 < "$W/tools/proposals/p5e26_gate_proposal/patches/06_battery_p5e26_field_audit_gate.patch" )
python3 - "$W/tools/ci_js_battery.sh" <<'PY'
import io,sys
p=sys.argv[1]; t=io.open(p,encoding="utf-8").read()
old="EXP_FIELD_AUDIT_N=4                     # 参与字段对账的负对照读数件枚数（改＝改判据＝记账）\n"
new=("# ★叠加档＝八枚腿已落 ⇒ evidence/ 里 p5e*_neg_*.json 是 **12** 枚（4 原有＋8 腿）而非单档 gate 的 4\n"
     "#   ⇒ 沿用 4 会被 X2_expect_n 咬红（实测：名册 12 ⇔ 钉值 4；见 ../README.md §5 的 S3 首跑）\n"
     "EXP_FIELD_AUDIT_N=12                    # 参与字段对账的负对照读数件枚数（改＝改判据＝记账）\n")
assert t.count(old)==1; io.open(p,"w",encoding="utf-8").write(t.replace(old,new))
PY
cp "$W/tools/ci_js_battery.sh" /tmp/stacked_battery.sh        # 甲档须 =287e11ce3edb906e
bash -n /tmp/stacked_battery.sh

# ③ 生成叠加补丁（★label 用裸文件名 ⇒ 与 06 同口径：在 tools/ 下 `patch -p0`）
diff -u --label ci_js_battery.sh --label ci_js_battery.sh /tmp/base_battery.sh /tmp/stacked_battery.sh \
  > 07_gate_on_A.patch

# ④ 自证＝另导一棵：land.sh A none ⇒ patch -p0 --fuzz=0 < 07 ⇒ 前 16 位须 287e11ce3edb906e（乙档须 a24beb4af27723ba）
#    ★补丁字节变了 ⇒ 同批改 land_stack.sh 的 EXP_PATCH_*／EXP_POST_BATTERY_* 常量，并记账
```

## 4. 门数账（叠加档＝单档 gate 再加八枚腿的 full-only 十六道）
| 档 | 非 git 导出树 | git 检出 |
|---|---|---|
| `smoke` | 29（28 ok ＋ `repo_clean` NA） | 30 |
| `full` | 60 | 61 |

★口径：八枚腿的 16 道门**只进 full**（补丁 01 整段在 `if tier=full` 内）⇒ `smoke` 与"只落三道门"同门数；
导出树没有 `.git` ⇒ `repo_clean` 记 NA 不计 PASS。

★**两档 `smoke` 均已实测**（甲＝段 266 的 S3，`gates=29 wall=63s`；乙＝P5e30，`gates=29 wall=66s`，
逐条账见 `../../evidence/p5e30_stack_ab.md` §1）⇒ 上表 `smoke 29/30` 这一行**两档都是实测**；
`full 60/61` **仍是推演**（叠加 full 至今未跑）。
★两档 smoke 的 `gates.tsv` **逐字节同值** `df41fad483a0c53a`（⇒ 两档差异只在落地字节与读数件，不在门名册），
但两档**审计入库件字节不同**（甲 `28fa56c5ddf9d851` — `BLIND=2`／乙 `13fca7c3adc064df` — `BLIND=1`）
＝STEP4 现算重导的派生物，本 kit 不入库。
