# P5e37＝★自查抓到的**口径漏洞**：CI 的锁步腿**不挂地道层**（`ci_js_battery.sh` 里 `--idiom` 出现 **0 次**）⇒ 补正现跑＝G1 九带在**真交付配置**（`--compiled --idiom`＝编译＋919 例程地道层）下全绿；★`tapes/tape_L00.json` 就是历史 `wall4` 活锁场景的**现役载体**（`resets=[26278]`，且可从仓内 bot＋seed **逐字节再生**）；★**变异测试**证明 b112 幂等卫兵**有牙**——撤掉那一行卫兵后，同一批带子在 `--idiom` 下**全部停住不再前进**，单侧复跑把活锁**归位到复刻侧**的同一帧窗口

> 口径声明：以下**全部是本地读数，不是 CI**（`.github/**` 一字未动 ⇒ Actions 里 JS battery 仍 0 次）。
> 本批仓内改动只有两处＝①本读数件②它的 `.sha256` 侧车；另＝根 `HANDOFF.md` 第二百七十四段（纯追加）。**生产件字节一字未动**，`tapes/**` 一字未动（本批改口只改"怎么读那枚既有带子"，不改带子本身）。
> 缘起＝goal 继续时**不引用历史散文读数**，而是拿上一批（段 273）自己交出去的账当靶子重跑；两条勘正（§4）都是这样跑出来的。

## 1. 现场

- 跑在 tip＝`85cd68753dcae0a2a3597e6fdec71c9c10e79ccf`（＝P5e36 推送后的远端 tip），起跑前 `git status --porcelain`＝**0 行**。
- 变异体＝**仓外**克隆 `/tmp/p5e37/mut_b112`（`git clone --local`＋`--detach`）⇒ 仓内字节全程不变，事后 `git status --porcelain` 仍 0 行。
- 原始件全在 `/tmp/p5e37/`：`A_px_*`／`A_st_*`（补正现跑 9 条腿）、`B_mut_*`（变异＋`--idiom`）、`B_pri_*`（同配置 pristine 对照）、`mut_*`（变异**不带** `--idiom`＝假阴性组）、`S_*_solo_L00.log`（单侧归位）、`probe_poison.js`／`probe_pristine.log`／`probe_mut.log`（正对照）、`bot_regen.log`／`L00_regen.json`（逐字节再生）、`cand/`（派生带）、`drive.sh`／`solo_drive.js`（驱动器）。

## 2. 发现①＝**"交付配置"此前不含地道层**（口径漏洞），补正＝九带现跑全绿

- **机理**（一行代码）＝`tools/machine_xcheck.js:46` `const idiomOn=process.argv.includes("--idiom");` ⇒ 地道层是**命令行开关**，不挂开关差分仪就在"纯编译 JS"上锁步。
- **CI 名册现读**＝`grep -c -- "--idiom" tools/ci_js_battery.sh` → **`0`**；差分仪的三条锁步腿都不带它：
  - `:256` `game_xcheck_tr`＝`--translated --buf-every 1`（600 帧）／`:258` `game_xcheck_cmp`＝`--compiled --buf-every 1`（600 帧）／`:138` 长跑腿＝`--$leg --buf-every 1`（`tape_play_l8` 100000 帧）。
  - CI 里 `919` 那枚钉值（`:85 EXP_XCHECK_IDIOM_ROUTINES`）**只钉在负对照沙箱**的打印上（`:278`／`:284` 挂在 `p5e2_game_xcheck_neg.js` 的 `positive(sandbox pristine)` 上）⇒ **地道层在 CI 里只有"负对照有牙"这一维，没有"正锁步"这一维**。
- **补正现跑**（workshop 根，`--compiled --idiom`，逐带首行都自报 `compiled mode: 131073 JS 函数, 抹除 PRG 代码字节 59892 idiom: 919 例程`＝地道层真挂上了）：

| 带子 | 帧数 | 腿 | `buf checks` | 末行 | `rc` |
|---|---|---|---|---|---|
| `tape_script` | 3600 | state＋逐像素 every 1f | **3600** | `MACHINE XCHECK PASS` | 0 |
| `tape_fuzz` | 3600 | state＋逐像素 every 1f | **3600** | `MACHINE XCHECK PASS` | 0 |
| `tape_long` | 20000 | state＋逐像素 every 1f | **20000** | `MACHINE XCHECK PASS` | 0 |
| `tape_fuzz_long` | 20000 | state＋逐像素 every 1f | **20000** | `MACHINE XCHECK PASS` | 0 |
| `tape_play1` | 60000 | state＋逐像素 every 1f | **60000** | `MACHINE XCHECK PASS` | 0 |
| `tape_advL2` | 50000 | state | 0 | `MACHINE XCHECK PASS` | 0 |
| `tape_advL3` | 60000 | state | 0 | `MACHINE XCHECK PASS` | 0 |
| `tape_advL4` | 60000 | state | 0 | `MACHINE XCHECK PASS` | 0 |
| `tape_L00` | 60000 | state（含 `RESET both sides` @26278） | 0 | `MACHINE XCHECK PASS` | 0 |

- ⇒ **G1 的现跑证据升级**＝逐帧 CPU 状态＋（5 条腿）逐像素锁步，**且对照机跑的是挂了 919 例程地道层的复刻侧**；段 273 第 7/8 行那句"交付配置"当时其实是 `--compiled`（无地道层），本批把这一维补上。
- ★同时照登**缺口**＝CI 名册里没有 `--idiom` 的锁步腿 ⇒ 把它接进门名册＝动冻结电池 ⇒ **新开项⑩**（口径同开项⑥），本批**只交读数不接**。

## 3. 发现②＝历史 `wall4` 带**从未入库**，但它的场景由 `tape_L00.json` 承载且**逐字节可再生**

- 段 273⑤ 写的是"台账 9/9 的第 9 带 `tape_wall4_prefix` 不在仓内 ⇒ 该读数不可复现"。本批把它查到底：
  - `git log --all --pretty=format: --name-only | sort -u | grep -ci wall4` → **`0`**（全历史任何路径都没出现过 `wall4` 字样 ⇒ 它一直是**仓外原件**，不是"后来被删"）。
  - `tapes/tape_L00.json` 现读＝`frames` **60000** 帧／`resets` **`[26278]`**／`pokes` `[]`／`softlockAt` `null` ⇒ **同一个 reset 帧**（b112 记的正是"墙带 `reset@26278` 后 `f29158` `frame()` 永不返回"）。
  - 入库出处＝`git log --follow --diff-filter=A` → **`73f7c642`**（`2026-12-05T13:50:02+00:00`，`G2 b112a 四带入库：tape_L00/04/06/08(seed7 L0/L4/L6/L8 bot 各 60000f …) b112 修复后全长 machine_xcheck --compiled --idiom --buf 全 PASS`）⇒ ★**当年那条账本身就是带 `--idiom` 跑的**，与 §2 的补正口径互证。
- ★**逐字节再生**（证明"缺件"只是缺文件名，不缺可复现性）＝`node tools/bot_play.js 60000 /tmp/p5e37/L00_regen.json "" 7 0`（seed 7／level 0）→ `tape written … 60000 entries 5 deaths 5 maxX 1006 instr 623163581 idiom_coverage 100.00%`、`rc=0`；`cmp L00_regen.json tapes/tape_L00.json` → **无输出（逐字节同）**，两枚都是 **185615 B**。
- ⇒ 段 273⑤ 那句"**该读数不可复现**"**改口**＝缺的只是那个文件名；场景（seed7 L0 bot＋`reset@26278` 二次 boot）在仓内**既存着原件又能重造**。开项②里"补录同型带"这条动因随之**取消**（不需要新增带子，现役带就是它）。

## 4. 发现③＝**变异测试**：b112 那行幂等卫兵**确实有牙**，且牙咬在与历史同址的帧窗口

- **变异定义**（只此一行，`boards/dd2/machine.js:137`；`git diff --stat`＝`1 file changed, 1 insertion(+), 1 deletion(-)`）：
  ```diff
  -        const orig=(cur&&cur.__idioShell)?cur.__idioOrig:cur;
  +        const orig=cur; // P5e37 MUTATION: 撤销 b112 幂等卫兵（还原二次 boot 污染）
  ```
- **正对照**＝`probe_poison.js`（数同进程第 1/2/3 次 boot 之后，`mod.gen[entryPhys]` 里有多少枚"原件"被污染成 shell）：
  - 仓内字节＝`boot1/2/3 poisoned_gen = 0 / 0 / 0`（919 例程）
  - 变异字节＝**`1 / 919 / 919`** ⇒ 变异**确实生效**，且污染就发生在**第二次 boot**（＝b112 的根因通道）。
- ★**假阴性组（不带 `--idiom`）**＝变异体在**同一条 `tape_L00` 全长**上 `MACHINE XCHECK PASS (level: state)`＋`rc=0`（`advL2` 同）⇒ **卫兵没被执行 ⇒ "卫兵无牙"是 §2 那个配置漏洞的代价**，不是卫兵的性质。这就是本批最实用的一条：门的效力取决于它挂没挂上被改造的那一维。
- **咬人组（带 `--idiom`，`timeout 900`；差分仪只在状态同帧相等时按 `(f&31)===31` 打印 ⇒ "最后一次打印"＝最后确认过的帧，停点落在其后 32 帧窗口内）**：

| 腿 | 带子（`resets`） | 最后打印帧 | 停点窗口 | reset 行 | `rc` |
|---|---|---|---|---|---|
| `B_mut_L00` | `tape_L00`（`[26278]`） | 29151 | **(29151, 29183]**（历史 `f29158` 在此窗内） | `frame 26278: RESET both sides (cold boot)` | 124 |
| `B_mut_advL2` | `tape_advL2`（`[23504]`） | 26207 | (26207, 26239] | 有 | 124 |
| `B_mut_play_l8` | `tape_play_l8`（`[38149,…]`） | 52863 | (52863, 52895] | 有 | 124 |
| `B_mut_candA` | `tape_script` 派生（`[300]`） | 639 | (639, 671] | 有 | 124 |
| `B_mut_candB` | `tape_script` 派生（`[1200]`） | 1311 | (1311, 1343] | 有 | 124 |
| `B_mut_candC` | `tape_play1[:12000]` 派生（`[600]`） | 1279 | (1279, 1311] | 有 | 124 |

  三枚派生带＝仓内带子的 `frames` **逐元素相同**（现证 `A.frames == tape_script.frames` → True；`C.frames == tape_play1.frames[:12000]` → True）**只加 `resets`**；带尾之后双侧输入恒 0（`tape[f]|0`）。★早 reset 也咬 ⇒ 触发条件是"**第二次 boot**"，与带子长度/reset 位置无关。
- **同配置 pristine 对照**＝三枚派生带在**仓内字节**上全部 `frame 11999: ok` → `MACHINE XCHECK PASS`／`rc=0` ⇒ **变异是唯一变量**。
- **"停住"不是"慢"**＝`timeout` 起跑 `≈15:38:27Z`（由 `ps` 的 `etime=13:27` 在 `15:51:54Z` 反推），而当时的 mtime 已冻结：`B_mut_advL2 15:42:26`／`B_mut_L00 15:43:00`／`B_mut_play_l8 15:46:36`／三枚 `cand` `15:38` ⇒ 进程仍在（`ps` 显示 `Rl`）**且** stdout 已冻结 ≈7–15 分钟，最后在 `≈15:53:27Z` 统一 `rc=124`。
- ★**单侧归位**（`solo_drive.js`＝只跑复刻侧，**不装 jsnes oracle**，同一枚 `tape_L00`、同一 `resets`、同样 `erase:true`＋`idiom`）：
  - 变异体＝`frame 26278: RESET cold boot 15:58:51.995Z` → 最后 `frame 29151: ok … 15:59:08.066Z` 之后**不再有一行**；此刻 CPU 采样三发＝`16:00:48 Rl 00:05:12`／`16:00:54 Rl 00:05:18`／`16:01:00 Rl 00:05:24`（**每 6 s 墙钟涨 6 s CPU**、状态 `R`）而 `log mtime` 钉在 `15:59:08.063`、行数钉在 **914** ⇒ **忙等活锁在复刻侧的 `frame()` 里**。
  - 同刻同带的 pristine＝`frame 39423: ok 16:00:17` 一路向前，最后 `SOLO DONE frames=60000 2027-01-02T16:02:30.259Z`／`rc=0`（同一枚带子、同一 `resets`、同一工装）。变异侧那发由 `timeout 600` 于 `16:06:03Z` 收刀＝`rc=124`（活锁自身永不返回）。
  ⇒ 差分仪停在 29151 不是 oracle 侧的问题，也**不是**分叉报告（分叉会打 `frame N (cyc …): …` 并在 `fails>=8` 退出，见 `machine_xcheck.js:106/:139`）。
- **结论**＝b112 类"二次 boot 污染地道层原件"的 bug，在**真交付配置**下被 `tape_L00` 的逐帧锁步**当场拦住**，停点窗口与 2026-12-05 的历史读数 `f29158` 同址 ⇒ 卫兵有牙，牙口由带子（`resets`）＋`--idiom` 两件事共同决定。

## 5. 影响面（两条勘正，都是本批自己上一批的账）

1. **段 273② 第 7/8 行**（"G1 逐帧像素锁步五带／长跑 state 三带"）＝当时的命令**不含 `--idiom`** ⇒ 那两行证明的是"纯编译 JS 复刻侧与 golden 逐帧同值"。本批的 §2 九带才是"含地道层复刻侧"的同口径证据；两批合起来＝**开关两侧都过**。引用时按各自口径，不要混。
2. **段 273⑤**（"`tape_wall4_prefix` 不在仓内 ⇒ 该读数不可复现；9/9 换 8 绿＋1 NA"）＝**改口**＝该场景由 `tapes/tape_L00.json` 承载（`resets=[26278]`），① 九带里已含它（§2 第 9 行 state 级 PASS）②它可从仓内 `bot_play.js`＋seed 7/level 0 **逐字节再生**（§3）③它还能咬住撤掉卫兵的变异体（§4）⇒ 台账那句"9/9"的**实物前提其实一直在仓内**，缺的只是一个文件名；同时段 273 提的"补录同型带（开项②动因）"**不再必要**。
3. 新开项＝**⑩ CI 名册里加一枚 `--idiom` 锁步腿**（§2 末行）；它与开项⑥同类（要动冻结电池 `tools/ci_js_battery.sh` ⇒ 动它要走批准＋重钉），本批未动。

## 6. 复现命令（workshop 根；变异体那步需先自建克隆）

```bash
# ① 补正现跑（单条示例；九带见 §2）
node tools/machine_xcheck.js 60000 --compiled --idiom --tape tapes/tape_L00.json
# ② 逐字节再生 tape_L00（跑完与仓内 cmp 无输出）
node tools/bot_play.js 60000 /tmp/p5e37/L00_regen.json "" 7 0
# ③ 变异体（仓外克隆，仓内字节不动）
git clone --local <repo> /tmp/p5e37/mut_b112 && git -C /tmp/p5e37/mut_b112 checkout --detach 85cd6875
#    改 boards/dd2/machine.js:137 → const orig=cur;   然后
node /tmp/p5e37/probe_poison.js <MUT_WORKSHOP>       # 期望 1/919/919
node tools/machine_xcheck.js 60000 --compiled --idiom --tape tapes/tape_L00.json   # 变异侧：停在 29151 窗
node /tmp/p5e37/solo_drive.js <WORKSHOP> 60000 tapes/tape_L00.json                 # 单侧归位
```

## 7. 边界（未证／未做，避免被读成已证）

- 停点**不是**逐位钉值：差分仪每 32 帧打印一次 ⇒ 本批只能给窗口 `(29151, 29183]`；历史 `f29158` 落在窗内＝**同址**，不等于"逐帧号逐位复现"。
- `advL2`／`play_l8`／三枚派生带的停点**是否同一处根因**未证（只证"第二次 boot 之后不再前进"）；要打穿到 PC 级需要栈采样或插桩，本批未做。
- 候选带另有 `D_pause_r1000`／`E_script_r1800` 两枚**未跑**（三条已够说明"与 reset 位置无关"）。
- **CI 名册未改**（§5-3 开项⑩等裁决）；`tools/ci_js_battery.sh`／`tools/machine_xcheck.js`／`tapes/**`／`boards/**` 全部**一字未动**；本批唯一的仓内新增＝本件＋侧车。
- 变异体只活在 `/tmp/p5e37/mut_b112`（一次性目录），**不是**交付物；跑完仓内 `git status --porcelain`＝0 行。
