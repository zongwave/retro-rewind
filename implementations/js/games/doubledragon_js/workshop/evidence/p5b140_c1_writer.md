# P5b140 — $00C1 动态写探针（写手闭合到 4 站；$11 在 l12 有真实动态样本，来源＝脚本记录字节 $0B；p137 家族跨 boot 缺陷＋--nohook 通道）

## 0 批次定位
- P5b139 留下两问：①「全合」支路带内零样本，且它把"$c1 从未见 $11"当观测；②$c1 写手只有字节形粗扫候选（sta $c1,x×5＋stx $c1×1），值未证。
- 本件：`tools/p140_c1_writer.js`＝p139 逐字 fork＋`bus.write` 盯 `addr===$00c1` 记 Wc1 事件 `{f,lap,pre,post,ph(post-PC),x,y,a,boot}`＋frame 行加 `c1` 列；新增 `--nohook` 档（§1）与 arg() 严格化（§7①）。旧件零改动。
- 零规则：不命名 R-MOVE-2/3、`Game::tick()` 不接；rust/specs/tapes/idiom/machines 零触碰；旧 evidence/量具零改动。

## 1 p137 家族跨 boot 缺陷（本批新通道 --nohook 的由来）
- 症状：带 compiled 钩的 p137 家族跑多 boot 带，advL2/boss/l12 全部在 boot2 后卡死（advL2 f29385 起 CPU 每帧满周期转 ph$8370 环、NEG 失控在案）。
- 干净对照：`/tmp/c140_clean.js` 无钩重放 advL2 30000f（含同一 reset@23504）畅通 ⇒ 缺陷在量具侧，不在带面。
- 机理（`boards/dd2/machine.js:133-140` 注释＝12-05 同型事故）：compiled 表 `M=require(genPath)` 被 Node module-cache 跨 Machine 共享；boot2 的 `applyIdioms` 见 `M[entry]` 仍是 boot1 时代的壳，取其 `__idioOrig` 当原件——自家 wrapper 无 `__idioShell` 标记 ⇒ boot2 把我方 wrapper 当"原件"收进 `mod.gen`，idiom 重入回退落到 boot1 机器闭包 ⇒ busy 秒回→pc 冻结。
- 通道：`--nohook 1`＝只留实例级钩（`bus.write` Wc1＋`cpu.onEnd` lap＋frame/boot 事件），跳过全部 compiled 表钩（MOT＋128 handler 入口），并隐式含 LEAN 语义 ⇒ 不污染共享表。三多 boot 带全窗通过：advL2 50000f/2 boots、boss 60000f/2 boots、l12 100000f/3 boots，NEG 全 0。
- 影响面声明：已发布 p137/p5b139 读数窗口均在 boot2 前 ⇒ 数字存活；跨 boot2 窗口的下游件需按 §6 复核。

## 2 静态三分类＋2 字节勘正
- 全 PRG exact 直址写 $c1 只有 1 条：`stx $c1`＝ph$1b56a（`scene_mode3_service_b37f` 家族，X 直写）。
- zp,X 字节形候选 5 站：ph$ede2 / ph$f0d9 / ph$18a41 / ph$18b19 / ph$19049；zp,X 跨 $c1 超集 934 站（不可逐站指名）。
- ★勘正：`sta $c1,x`＝`95 c1` 是 **2 字节**（post＝start+2）。P5b139 按 3 字节估期望 post 错误；本批按 2 字节形闭合出 ph$19049→post ph$1904b、ph$18b19→post ph$18b1b。

## 3 写手动态闭合集（五带 bus.write 全量口径；Wc1 总数 play1 4 / fuzz 4 / advL2 13 / boss 17 / l12 33＝71）
| 站（写指令@post） | 指令 | 角色 | play1/fuzz/advL2/boss/l12 |
|---|---|---|---|
| ph$1d7fb@ph$1d7fd | `sta $0,x` | 零页 memset 循环扫过 $c1（非 $c1 专属），每 boot 一次 ff→0 | 1/1/2/2/3 |
| ph$9804@ph$9806 | `sta $bf,x`（x=2→$c1） | h89（ph$97fb）体内，每 boot 一次 0→$1e | 1/1/2/2/3 |
| ph$19049@ph$1904b | `LDY #$0B; LDA ($2B),Y; STA $c1,X` | idiom `cmd_init_9039` span＝脚本记录字节 $0B→$C1,X | 2/2/8/10/19 |
| ph$18b19@ph$18b1b | 同上形 | idiom `slot_rec_load_8b12` span＝同记录字节 $0B 复读（同值写常见） | 0/0/1/3/8 |
- 四候选带内零动态样本：ph$ede2 / ph$f0d9 / ph$18a41 / ph$1b56a（五带 bus.write 全量口径之下；pokes 不写 $00c1 已预检：advL2 3／l12 11／boss 6 个 poke 帧均不碰）。
- 值来源＝记录流字节：两"装载站"读的都是 `($2B),$0B`（与 `cmd_record9_load_904e` 记录族同家）⇒ $c1 取值＝脚本记录字节集合，非机器运算值。

## 4 帧值域与 $11（对 P5b139 口径的勘正）
- $c1 帧值域（frame 列全窗）：play1 {ff 00 02 1e}；fuzz {ff 00 02 03 1e}；advL2 {ff 00 02 03 1e}；boss {ff 00 02 03 04 06 1e}；l12 {ff 00 02 03 04 06 0a 11 1e}（逐带钉不并集）。
- ★$11 真实动态样本（"从未出现"作废——那是 boot2 前单带窗口的观测外推）：l12 boot1 f9096 ph$1904b 写 `$04→$11`，持到 f9328（frame 列 $11 共 233 帧），f9329 ph$1904b 写回 `$04`；同窗另见 `$0a`（f9363..f9379）。
- 门侧复测（钩档 l12 窗 9000-9450，boot1 内无跨 boot 污染）：ring 46 圈，$11 窗内 3 圈判据 `$c1=17,$3e=00,$4c=00,$0420=0B` ⇒ **第一判定 `$c1==#$11` 首次成立**，但 `$3e` BPL→$8058 直落扫描；g8048/g802f/g803c 代表格仍全 0。
- ⇒ 勘正 P5b139：「第一判定从未成立」限 play1/advL2/title（它实测的三带）成立；l12 有 3 圈过第一格。「全合」支路＝五带全窗仍零样本（合取需 $c1==11 ∧ $3e bit7 ∧ $4c&$c0==$c0 ∧ $0420==0）。

## 5 读者（引用 idiom 在册，非本批新增证据）
- `stage_gate_e8bit_800e` 比较 `#$11`（本批实测＝过了第一格也在第二格落）。
- `cmd_input_wait_8fdf` 读 `$C1==#$0C`（idiom doc 在册）。
- $c1 的领域语义仍未归属：本批只闭合"谁写、值从哪来、$11 能否出现"。

## 6 对下游的影响（通报领域线）
- Bacon `TICK_AXIS_RING_WITHOUT_CHAIN` 三行窗口 L06 [26099,27000)／l12 [48584,50000)／advL2 [23504,26000) 全在 boot2 后，数据源＝p137 多 boot 量具 ⇒ 可能坐在中毒机器上；是否复验/如何收口径由领域线裁决，复跑建议 `--nohook`（或后续给 p137 家族补 __idioShell 标注——另批）。
- 领域线 $00C1 写侧值域证人（play1/advL4/fuzz_long 不含 0x11）与 l12 不矛盾：逐带钉不并集是其自家口径；「$00C1 永不为 $11」一句不可引（本批 l12 233 帧直证）。

## 7 量具课五条
1. arg() 只认空格形，`--x=y` 被静默忽略回落默认 ⇒ 首轮四带其实全是 play1（band 行戳穿）；本件起 arg 见 `--名=值` 直接抛。
2. `--win A-B` 必须连字符形；`--win 0 60000` 拆坏 S1。
3. 全带事件堆内存 OOM（l12 两跑）⇒ 流式落盘；`createWriteStream` 在含 boot 重建的带上 open 永不完成（/proc fd 表无文件＝实锤）⇒ `openSync/writeSync` 1MB 批块。
4. 失控带面（复位后 ph$8370 自环，单帧上万派发、54M 行实证）⇒ 每站每帧 300 事件限流＋flood_suppress 标记＋同 ph 重入>1000 拆钩（runaway_disarm，防 JS 栈递归爆）。
5. `pgrep -f` 自匹配：pattern 出现在同一命令行会自杀；杀进程用 `ps -eo pid,cmd | awk '/p140/ && !/awk/{print $1}'`。

## 8 复算命令（输出在 /tmp，非入库件；本证只汇总数字）
```bash
node tools/p140_c1_writer.js --tape tapes/tape_play1.json --frames 60000 --win 0-60000 --json c140_play1.jsonl
node tools/p140_c1_writer.js --tape tapes/tape_fuzz_long.json --frames 20000 --win 0-20000 --json c140_fuzz.jsonl
node tools/p140_c1_writer.js --nohook 1 --resetok 1 --tape tapes/tape_advL2.json --frames 50000 --win 0-50000 --json c140_c1o_advL2.jsonl
node tools/p140_c1_writer.js --nohook 1 --resetok 1 --tape evidence/p5b113_tape_bossinj_s3.json --frames 60000 --win 0-60000 --json c140_c1o_boss.jsonl
node tools/p140_c1_writer.js --nohook 1 --resetok 1 --tape tapes/tape_play_l12.json --frames 100000 --win 0-100000 --json c140_c1o_l12.jsonl
node tools/p140_c1_writer.js --tape tapes/tape_play_l12.json --frames 9450 --win 9000-9450 --json c140_l12gate.jsonl   # §4 门侧复测
```
