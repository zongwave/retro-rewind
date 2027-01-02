# P5e32＝叠加档 `full` 的**第一发实测是红的**＝`land_stack.sh` 起电池时没 `cd` 进 workshop ⇒ 两枚 full-only 长跑差分腿 `MODULE_NOT_FOUND`（实测 54 门／缺 7 名）＋一行的修法与隔离复现

全部本地读数，非 CI（`.github/**` 一字未动）。★**本件不写"叠加 full 已通过"**——第一发的结论是**失败**，通过与否要等修好之后那一发（读数留下一段入账）。

## 1. 这发怎么跑的（工装＝仓内字节，零 cp／零 plant）

| 项 | 值 |
|---|---|
| 根 | `git clone --local` 出的一次性检出 `/tmp/p5e280/ws_stack_B`（HEAD＝tip `fd0b4c4f`＝P5e31，工作树 0 行） |
| 工装 | 仓内 `tools/proposals/p5e29_stack/land_stack.sh <root> B full`（起跑字节 `7e75bd49fd5068d1`） |
| 驱动器／日志 | `/tmp/p5e279/driver_stack.sh B`／`/tmp/p5e280/{driver_stack.log,land_stack_B/**}` |
| 落地链 | 基线三件先核（电池 `f2989a0394feb82f`／仪器 `82a4c659c2ddcbd4`／README 398 行）＋补丁字节 `07=d72014b8d348e084`／`08=94a55477ded69211` ⇒ 第一案台阶乙 `a0c9056ec0182d7d` ⇒ **叠加后电池 `a24beb4af27723ba`**（＝提案头注释实测值）／仪器 `0e6a65e894a1c6e0`／`EXP_FIELD_AUDIT_N=12` |
| 落地期收尾 | 字段审计重导 rc=0（入库件新字节 `13fca7c3adc064df`）＋侧车重钉 4 条 strict rc=0＋`CONVERGED_BOTH at iter=1`（该树 tally `168/1890/1441/1350`＝名册 12 枚的口径）＋九子门 `gates=9 rc=0` |
| 电池 | `08:05:35Z`→`09:17:02Z`（wall **4287 s**）⇒ **`rc=1`**；`gates.tsv` **54 行＝54 ok＋0 na**，`sha16=2f9fa20a7c511387` |

## 2. 唯一一枚红＝`game_xcheck_long_translated`（另一枚 `compiled` 同因，收账时先撞上前一枚就 `exit`）

```
RED  game_xcheck_long_translated rc=1（…/battery_stack_full/game_xcheck_long_translated.log）
Error: Cannot find module '/tmp/p5e280/ws_stack_B/tools/machine_xcheck.js'   code: 'MODULE_NOT_FOUND'
```

两枚长跑腿在**起跑那一刻**就已在后台失败（`long xcheck legs launched in background: translated:1539714 compiled:1539715`），但按冻结电池的写法它们**在末尾收账**（`tools/ci_js_battery.sh:467-476`）⇒ 红在 54 枚门全绿之后才浮出来。

**名册缺的 7 名**（`54 + 7 = 61`，与 `../tools/proposals/README.md` §2 的推演 `full 61/60`（git/非 git）**逐名对得上**）＝
`game_xcheck_long_translated`、`game_xcheck_long_compiled`（＝这发的直接受害者）、
`p5e26_field_audit`／`_selftest`／`_evidence`（这三道门在字节里排在长跑腿收账**之后** ⇒ 根本没轮到）、
`na_roster`、`repo_clean`（两道收尾记账门，同样没轮到）。
⇒ **本发对"八枚腿 16 道门"与"p5d2/p5d3 十三道门"给出了叠加档实测**（都在那 54 枚里），
只有上述 7 名没有读数。

## 3. 根因＝调用方 cwd，不是电池字节

`tools/ci_js_battery.sh` 在 full 档**开头**（`:154-159`）就用**相对路径**起两枚长跑腿：
`"$NODE" tools/machine_xcheck.js …`，而它自己的 `cd "$W"` 在 **`:193`** 才发生 ⇒ **调用方必须在 workshop 根起它**
八枚腿 kit 的 `land.sh:109` **显式** `( cd "$W" && … )`；三道门 kit 的 `land_gate.sh:17` 在脚本开头就 `cd "$W"`（它的 `:57` 同样没带 cd）⇒ 两案单档 full 各自**恰好**满足了这个前提（段 268 ②④ 都绿），只有叠加工具两样都没有。
叠加工具 `land_stack.sh:142` 写的是 `bash "$W/tools/ci_js_battery.sh" "$TIER"` **没带 cd** ⇒ 继承驱动器 cwd（git 档＝**仓根**）⇒ 拼出 `<仓根>/tools/machine_xcheck.js`。

★**为什么此前 4 发叠加 smoke 全绿却看不见它**＝长跑腿是 **full-only**（`:154` 的条件 `[ "$TIER" = full ]`）⇒ `none`/`smoke` 档压根不起这两枚；而单档那两发 full（段 268 ②④）用的是另外两枚 kit 的 launcher，它们带 `cd`。⇒ **"叠加 smoke 绿"从来不能外推到"叠加 full 绿"**，这条本发拿到实物。

## 4. 修法（一行主修＋两行加固；只动 `tools/proposals/p5e29_stack/land_stack.sh`，**冻结电池字节一字未动**）

```diff
-  OUT="${OUT:-$LOGDIR/battery_stack_${TIER}}" bash "$W/tools/ci_js_battery.sh" "$TIER" > "$LOGDIR/land_stack.$TIER.log" 2>&1
+  ( cd "$W" && OUT="${OUT:-$LOGDIR/battery_stack_${TIER}}" bash tools/ci_js_battery.sh "$TIER" ) \
+      > "$LOGDIR/land_stack.$TIER.log" 2>&1
```
另加固两处＝①`LOGDIR` 在读完就 `realpath` 化（STEP8 之后 `cd` 过 ⇒ 相对 `LOGDIR` 会指错地方）；
②STEP8 的读数行加 `cwd_of_launch=$W`（下次一眼可见起批目录）。
⇒ `bash -n` 过；工装新字节 `16236084be22ff3d…`，`tools/proposals/pins.sha256` 同批重钉**只那一行**（仍 42 行，`--strict --quiet -c` rc=0）。

## 5. 隔离复现＝同一枚已落地的叠加字节，只差起批目录（各 1 条命令，1.5 s）

| 起批目录 | 命令 | rc | 首行 |
|---|---|---|---|
| 仓根（旧写法） | `cd /tmp/p5e280/ws_stack_B && node tools/machine_xcheck.js 120 --translated --buf-every 1 --tape tapes/tape_play_l8.json` | **1** | `Error: Cannot find module '/tmp/p5e280/ws_stack_B/tools/machine_xcheck.js'` |
| workshop（新写法） | `cd …/implementations/js/games/doubledragon_js/workshop && node tools/machine_xcheck.js 120 …` | **0** | `MACHINE XCHECK PASS (level: state + framebuffer 逐像素 every 1f, buf checks=120)` |

（原始件 `/tmp/p5e292/probe_{old,new}.log`。）⇒ 修的是**起批目录**这一件事，电池与差分仪字节两发同值。

## 6. 名册对账（把 54 放回两案满配的地图上）

- 与**八枚腿甲 git 档 full**（段 268 ②：`/tmp/p5e274/land_legs8_A/battery_A_full/gates.tsv`，58 行 `3fd34e85e84aa74e`）
  做 `diff <(sort 旧) <(sort 新)`＝**仅旧有 4 名／仅新有 0**（那 4 名正是上表前两名＋`na_roster`＋`repo_clean`）
  ⇒ **本发 54 枚是那份 58 枚的真子集**，差的正是被 `MODULE_NOT_FOUND` 连坐的 4 名。
- 与**三道门 git 档 full**（段 268 ④：`/tmp/p5e274/land_gate3/battery_full/gates.tsv`，45 行 `b32528dcba3f302a`）
  ＝**仅旧有 7 名／仅新有 16 名**（16 名逐枚＝八枚腿 8×2）⇒ 叠加档名册＝两案名册之并这一口径拿到逐行证据。
- ⇒ 修好之后那一发的**期望名册＝61 枚 ok／61 行**（git 档、oracle 在盘 ⇒ 无 NA），且这 61 名**每名都已在两案单档 full 里绿过**⇒ 若那一发还缺名，就是新缺陷，不能拿"没跑到"解释。
