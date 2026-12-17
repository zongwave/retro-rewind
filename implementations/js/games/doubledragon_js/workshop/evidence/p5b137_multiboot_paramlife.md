# P5b137 — 参数生命周期多 boot 带（跨 boot 重挂机制＋boot 初始化写站＋boot→title 定长扫描段）

## 0 批次定位
- p5b136 §5 挂账「多 boot 带（play_l12/L06/advL2）未跑：p136 fork 对窗内复位 throw」→ 本批兑现：
  把 p135/p126b 的 CLEANF 幂等挂法移植进新 fork，跑三条窗内含一次复数的带。
- 量具（旧件 p13/p136/motion_paramlife2 一字不动）：
  - `tools/p137_paramlife_boot.js`＝p136 fork ＋ 跨 boot 重挂。三类钩分别处理：
    `cpu.onEnd`/`bus.write`＝实例级钩（每 boot 新实例上包，无叠层问题）；
    `cpu.compiled[ph]`＝跨 Machine 共享表，重挂用 MYW WeakSet＋CLEANF Map 幂等挂法
    （识别自家 wrapper⇒剥回 CLEANF 原件再包，绝不叠层），并记 `rehook` 事件；
    wrapper 内加同站重入自证（`hook_reentry`，出现即叠层或真重入）。
    boot 时刻发 `{t:"boot",f,lap,b}`；W/W43 行加 `boot` 标；lap 全局单调不清零；
    带内含复位须显式 `--resetok 1`。★本 fork 参数只认空格形参（`--tape=` 形会被静默忽略——p136 同病，冒烟实测踩中）。
  - `tools/motion_paramlife3.js`＝v2 差量三处：boot 事件闭合当前段（跨 boot 不串段）；
    "?" 站（boot 初始化写）单列不进执行站数；[G] 打相位差＋boot 前后子窗小计。
- 零规则：不命名 R-MOVE-2、`Game::tick()` 不接；rust/specs/tapes/idiom/machines 零触碰；旧 evidence 零改动。

## 1 命令与带
```bash
node tools/p137_paramlife_boot.js --tape tapes/tape_L06.json     --frames 27000 --win 24000-27000 --resetok 1 --json /tmp/p137/run/pl_L06.jsonl
node tools/p137_paramlife_boot.js --tape tapes/tape_play_l12.json --frames 50000 --win 46000-50000 --resetok 1 --json /tmp/p137/run/pl_l12.jsonl
node tools/p137_paramlife_boot.js --tape tapes/tape_advL2.json    --frames 26000 --win 22000-26000 --resetok 1 --json /tmp/p137/run/pl_advL2.jsonl
node tools/motion_paramlife3.js /tmp/p137/run/pl_<band>.jsonl
```
| 带 | 窗 | 窗内复位 | boot@f（lap） | boots | REHOOK(窗内) | reentry |
|---|---|---|---|---|---|---|
| L06 | [24000,27000) | 26099 | 26099（lap 11210） | 2 | 3 | 0 |
| play_l12 | [46000,50000) | 48584 | 48584（lap 19055） | 2 | 3 | 0 |
| advL2 | [22000,26000) | 23504 | 23504（lap 10486） | 2 | 3 | 0 |
（另跑一条合成带：play1 帧流＋人造复位 f1200，只验机制；结论行与真带同款。）
事件流 jsonl 不入库（同 p136 惯例，可由命令＋入库 tape 复算）。

## 2 主结果
| 带 | 段 | ring | scan | 7×ring | chain | route | ΣH | K | K0 | W | W_ok | W"?" | W43 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| L06 | boot 前 [24000,26099) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| L06 | boot 后 [26099,27000) | 115 | 805 | 805 ✓ | 0 | 115 | 115 | 0 | 0 | 7 | 0 | 7 | 12 |
| l12 | boot 前 [46000,48584) | 1292 | 9044 | 9044 ✓ | 1297 | 3876 | 3889 | 2685 | 1234 | 1411 | 1411 | 0 | 528 |
| l12 | boot 后 [48584,50000) | 115 | 805 | 805 ✓ | 0 | 115 | 115 | 0 | 0 | 7 | 0 | 7 | 12 |
| advL2 | boot 前 [22000,23504) | 752 | 5264 | 5264 ✓ | 752 | 1504 | 1504 | 840 | 196 | 313 | 313 | 0 | 345 |
| advL2 | boot 后 [23504,26000) | 115 | 805 | 805 ✓ | 0 | 115 | 115 | 0 | 0 | 7 | 0 | 7 | 12 |

- [A] boot 前段（两带 1724 笔）逐例命中、反例 0，来源类无新增；写站集合＝18 站子集
  （l12 缺 3 站、advL2 缺 5 站，无一站超出四带已证的 18 站）；跨槽写=0；闸门违例=0；`K0=K中d=0` 两带成立（1234/196）。
- [G] `scan=7×ring` 逐段成立（相位差全 0，跨 boot 亦然）。

## 3 ★新读数一：boot 初始化写站（类名＝boot 初始化区，不在 57 站表内，单列）
- 复位后 +4 帧，`ph$1fd7d` 把 `$0316..$031C` 七槽全写 0（pre=255＝新机上电填充 0xFF→0），三带各恰 7 笔；
  NEG 里 7 条 `write_from_unknown_site` 全部＝这七笔（`boot:2` 标可辨）。
- 同窗 `$43,x` 写 12 笔：`ph$1d7fb`(sta $43,X) 清零/改选择子 ×7、`ph$1ef62` ×2、`ph$1ef6d` ×1、
  `ph$a02a` 0→1 ×1、`ph$9fb3` 1→0 ×1——三带逐数相等，合成带亦相等（boot 初始化写表可复现）。
- 口径：这 7+12 笔与 handler 参数装载（18 站）分属两类，勿并入「装载值域」观测集合。

## 4 ★新读数二：boot→title 定长扫描段
- 三带（＋合成带）boot 后均出现**恰 115 圈** ring（scan=805=7×115），每圈七槽全部路由 **h89($97fb)**，
  零参数装载、零 K；boot 后剩余窗长 901/1416/1496 帧不等而 115 不变⇒115 是定长段不是时长段。
- 这 115 圈 **chain=0**（不经 bank7 tick 链，lap 不推进）⇒驱动者是 ring/scan 例程的另一入口，未归属（挂账）。
- boot 后 `$0316` 全生命周期＝init 清 0 后保持 0（title 无运动）。

## 5 ★[G] 恒等式精确化：route=Σhandler入口 的例外＝向量表唯一跳板
- l12 boot 前段 route=3876 vs ΣH=3889，差 13 全部为同段 (H59,H47) 成对；
  静态：h59=`ph$8ed5` 是**全 128 项向量表唯一**的 `jmp` 跳板（`jmp $8d0e`→h47 state12_relay），
  路由一次⇒两个入口事件。p136 四带从未路由到 59，等式是巧合成立。
- 精确形：`ΣH = route + #(路由到索引 59)`。凡引 [G] 该式请带此修正。

## 6 钩机制自证（本批工具学成果）
- REHOOK 恒＝3：被逮到的三站恒为 `ph$805a`(scan)/`ph$80b7`(route)/`ph$9e3f`(K0)（四跑一致）；
  其余钩站重挂时槽内已是新 shell（CLEANF 原件按首 boot 记，重包不叠）。
- reentry=0（无叠层）；boot 后钩确实 firing（boot 后 805 scan/H89×115 由 boot2 新 wrapper 记录）；
  boot 后计数与合成带相等⇒不虚增。
- 观察登记（不作结论）：三站恰是块内钩点（非块首），块首钩点重挂时均被 enableCompiled 换新——
  「哪些槽会跨 boot 存活」的机制原因未查。

## 7 ★L06 空带教训
- L06 窗 boot 前 [24000,26099) 运动层完全静默（零 ring/scan）——对局在 f24000 前已结束，
  本带只贡献 boot 初始化生命周期。多 boot 带选窗先确认 boot 前段仍在对局（l12/advL2 是，L06 不是）。

## 8 还没验证什么
- boot→title 那 115 圈的驱动入口是谁（不经 chain 谁在调 ring）；h89 的领域含义未归属。
- boss/bonus 带未跑；`$003C,x` bit5 仍无样本；game over 后运动层为何整段停摆（L06 boot 前）未查。
- 「跨 boot 存活槽＝块内钩点」只有四跑一致性，机制未证。
