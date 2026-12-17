# P5b138 — ring/scan 进入者探针（"第二驱动入口"证否＋进入路径闭合到 far-wrap＋第 4 带 title 签名复现）

## 0 批次定位
- p5b137 §4 留问：boot→title 的 115 圈 ring「不经 bank7 tick 链（chain=0）⇒存在第二驱动入口」。
  本批把该问从猜测推到读数：新 fork `tools/p138_paramlife_caller.js`（p137 逐字基础上给 ring/scan
  入口事件加 caller 字段＝K 钩同款栈读法 `ra=m[sp+1..2]`＋`raPh=physOf(ra+1)`；JMP 进入时 ra 为 caller
  帧旧值，靠落点自辨）。p137/p136/p13 旧件一字不动。
- 零规则：不命名 R-MOVE-2、`Game::tick()` 不接；rust/specs/tapes/idiom/machines 零触碰；旧 evidence 零改动。

## 1 命令与件
```bash
node tools/p138_paramlife_caller.js --tape tapes/tape_play1.json --frames 3827 --win 3227-3827 --json /tmp/p137/run/pl_p1gp.jsonl
node tools/p138_paramlife_caller.js --tape tapes/../evidence/p5b113_tape_bossinj_s3.json --frames 35200 --win 30000-35200 --resetok 1 --json /tmp/p137/run/pl_boss.jsonl
```

## 2 ★主读数：ring/scan 的进入者在两种制度下是同一条路
| 带／段 | ring caller | scan caller |
|---|---|---|
| play1 对局段 [3227,3827) | **300/300 = `ret$fc4e@ph$1fc4f`** | **2100/2100 = 同** |
| bossinj title 段 [34214,35200)（115 圈） | **115/115 = `ret$fc4e@ph$1fc4f`** | **805/805 = 同** |

- `ph$1fc4f`＝bank7 的 `far_wrap_bank2_8000` 尾部（`ph$1fc43: lda $bfff; pha; lda #$2; jsr $ff2d; jsr $8000; jmp $fc2f`，
  栈顶返回址即 `jsr $8000` 的 `$fc4e`）。bank2 窗口 log$8000＝`bank2_tramp_stage_8000`＝`jmp $800e`＝
  **`stage_gate_e8bit_800e`**（已在 idiom 在册）：`jsr $a073` 后按 `$c1==#$11`／`$3e` 符号／`$4c&$c0`／`$0420`／`$0643`
  逐门，任一不合 → `$8058`（扫描环）；全合 → 置 `$e8` bit0 支路（`$8033`）。
- ⇒ **p5b137 §4「第二驱动入口」的措辞作废（本件勘正）**：ring 的入口恒一条路（far-wrap→stage_gate→$8058），
  对局段亦然；chain/lap 量的是 bank7 `$ED88/$EDC0` tick 头，title 段是 **tick 头不跑而 far-wrap 仍逐圈被调**，
  不是 ring 换了门。未闭合问移题：title 期间是谁在不调 tick 头的情况下逐圈调 far-wrap、
  以及 tick 头为何缺席——上游＝bank7 `log$EC00–$ECFF` 家族（领域线 P5b11x 在查的同一族）。
- 相位读数（现算，只作观测）：play1 对局 ring 600 帧 300 圈（≈2 帧/圈）；bossinj title 段 115 圈占
  f34234..34347（间隔 113×1 帧＋1×同帧）。快慢道（`$E0` bit4，P5b12 E4/E6）与本相位差的关系未查。

## 3 ★boss/bonus 带：本带是对局外的探针带，boss 运动参数生命周期拿不到
- `evidence/p5b113_tape_bossinj_s3.json`＝p5b113 的 boss 注入探针带（该件 §5 已证：boss 登场链停在 op $14、
  生成环未派发、`$042A` 恒 0——现有任何带都没有真 boss 登场）。
- 本批实测其窗 boot 前段 [30000,34214) 运动层零事件（ring/scan/K=0，4214 帧）＝又一条 L06 型空带
  （p5b137 §7 教训第三次应验：跑带前先验窗内是否活局）。
- ⇒ boss 运动生命周期不是量具缺口而是**素材缺口**：需要先做出真 boss 登场带（p5b113 §6 四条堵路在案），
  或找到 bonus 关的真实带。挂账保留。

## 4 第 4 带 title 签名复现（并入 p5b137 §4 的稳定性账）
- bossinj（第 4 跑）boot 后：115 圈 ring／scan=805=7×115／route=115 全 h89(`$97fb`)／K=0／init 7 笔 W（`ph$1fd7d`）
  ＋12 笔 W43／REHOOK=3（同三站）／reentry=0。四跑（L06/play_l12/advL2/bossinj）逐数一致，
  剩余窗长 901/1416/1496/986 不等 ⇒ 定长 115 坐实为 boot→title 转场属性，非本批量具伪影。

## 5 还没验证什么
- title 段 far-wrap 的逐圈调用者（bank7 EC00 家族上游）；tick 头在 title 段为何不跑。
- stage_gate_e8bit_800e「全合」支路（`$e8` bit0）在带内是否发生过、与快慢道的关系。
- scan 事件在非对局 handler 重入路径上的 caller 分布（本批只钉了两段的 ring/scan 全同值）。
- boss/bonus 素材缺口（§3）；`$003C,x` bit5；p96 `ra/ra1/key`＋`meta.counts`（低优先）。
