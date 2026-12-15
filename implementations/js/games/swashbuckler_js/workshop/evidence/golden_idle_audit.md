# Swashbuckler golden ↔ js/game.js 首跑审计（idle 300 帧）

日期：2026-12-15；工具链：`machines/apple2-golden`（共享层）+ `workshop/tools/golden_swash.sh`。

## 方法
- **golden**：`archive/Swashbuckler_crack/Swashbuckler_crack).dsk`（4am crack，DOS 3.3，不入库）经
  apple2js 引导 → 停驻 $1B49 → 按 N 离开 title → 在 `$0C16` 帧界注入 tape（本跑=空闲带，全空键）
  → 逐帧采语义字段（分/命/姿态/站位/在场旗/击杀数/节拍，见 `src/swash_record.ts`）。
- **ours**：`node workshop/tools/ours_trace.js 300 tape_idle.json`（js/game.js 同带重放）。
- **diff**：`machines/apple2-golden/xcheck.js`（18 字段逐帧）。

## 读数
| 字段 | golden（实机 crack） | ours（js/game.js） | 差 |
|---|---|---|---|
| R08 右人形站位 | **$1E** 恒定（f0=$20 后一步→$1E） | $20 恒定 | −2 |
| RDE 右人形姿态 | $12 恒定 | $11→$12→$11→$21 漂移 | +1/+漂移 |
| L08 左人形站位 | $01 恒定 | $00 恒定 | +1 |
| L9 左人形姿态 | $19 恒定 | $18 恒定 | +1 |
| R08b($08D2) 右低位占位字节 | $1E | $20 | −2 |
| n4($4E) 脚本游标 | **$0B 恒定**（帧间不动） | 每帧 +1 | 冻结 vs 走 |
| DA($09DA) 节拍 | $83 恒定 | 0x86→… 递减 | — |
| C0/C1/C2/DE | 0/0/3/FF 恒定 | 同 | 0 |

## 观察
1. golden 侧空闲**完全冻结**：$4E=$0B、$09DA=$83、姿态 $12、站位 $1E 从头到尾不动。
2. ours 侧空闲**在动**：$4E 每帧推进，姿态在脚本表驱动下漂移（$11→$12→…），站位不动。
3. 两者差异是**恒定偏移**（非相位/漂移）——移相 ±1..3 帧均不收敛（见首跑分析）。

## ★口径告警（勿据此下"引擎有 bug"结论）
golden 的"帧"=`$0C16` 命中次数，而原机在主循环里跑长延时（`$0303` r0303）时会**停在
延时内部、不经过 $0C16**；此时"两帧 $0C16 之间"不等于"一帧"。所以 golden 的 f0..f299 很可能只是
实机在长驻留段反复"亮相 $0C16"的同一次快照 —— **采样点没按真实帧对齐**，冻结态可能是采样伪影。
JS 侧 w.wait 模型（wait>0 时不进 r0C16）语义一致，但 golden 的帧计数仍须换成"主循环迭代/页交换"
级口径才能与 JS tick 对齐。

## ★P22 勘正（2026-12-15）：$0C16 采样=伪影，idle 冻结结论推翻
- 决定性实验（`src/swash_record.ts --probe-cycles`，20M 周期 idle）：实机 `$0A8F(出帧)=518`、
  `$0C16(轮询)=518`、n4 逐帧 +1、节拍 $09DA 递减 —— **机器按主循环迭代逐帧推进，并未冻结**。
  之前"实机冻结 vs JS 动画"是 **$0C16 命中采样的伪影**（$0C16 命中点不代表逐帧进度；且早期记录
  可能录进了 title/中间屏，n4 停在 $0B/$1E 都是非实战屏态）。
- 修正后的帧模型：**golden 按 $0A8F（页交换=可见帧）计帧**；`swash_record` 新增
  `--boundary 0a8f`、`--probe-cycles N`（固定周期窗口统计出帧/轮询次数）、以及 `waitGameplay`
  （先推进到确认 DE=$FF ∧ C2=3 的实战态再从该帧记数）。JS 侧 `r0A8F` 加可选 `w.onFrame` 旁路钩子
  （同 onTone 先例，默认 no-op），可逐出帧快照。
- idle 实测对齐：机 518 出帧/40Mcycles ≈ 每 75K cycles 一帧；JS idle 520 tick=515 r0A8F（≈0.99/ tick），
  n4 同样在推进（前 3 帧 1,2,3）。两端口径一致，无"JS 更活跃"差异。

## 下一步
1. 用 $0A8F 口径 + waitGameplay 的 golden 对拍 idle/攻击带，验证 js/game.js 的击杀/倒地/被刺序列
   是否与实机一致（字段/时序/出帧次数）。
2. 用户反馈"刺剑/倒地/玩家被击杀回馈不对"已由 P21（struck 可见）与 P23（击杀确信画面）落地；
   待对拍确认序列级一致后，再逐项微调呈现层。

## 复现
```bash
SWASHBUCKLER_DSK=/path/to/Swashbuckler_crack.dsk workshop/tools/golden_swash.sh 300 <tape_idle.json> /tmp/swash_audit
```
（其中 `<tape_idle.json>` 为 `[]`；golden trace 记录在 golden_idle 输出，jsonl 不入库只记口径。）
