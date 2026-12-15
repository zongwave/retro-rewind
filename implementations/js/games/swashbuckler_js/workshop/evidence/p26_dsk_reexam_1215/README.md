# P26c 阻塞项镜像复查：/tmp/swash 有 Swashbuckler 盘但三序均不可引导（2026-12-15）

## 背景
§15v 收尾后，§15u 遗留 #1/#3（$09C8/$09C9 右人形步进段残值对齐 + 低位生物贴脸钳位 e2e）
原判"本机全盘无 golden crack.dsk 镜像，已实证三遍"。本次新会话做一次浅层补扫发现：
`/tmp/swash/Swashbuckler (19xx)(-)[po].po`。

## 盘身份（确认是 Swashbuckler 游戏盘，Sledgehammer 破解）
- 路径：`/tmp/swash/Swashbuckler (19xx)(-)[po].po`（12-03 他机分析遗留，非本会话产物）
- 大小：143360 B（35 轨 × 16 扇 × 256B，DOS 3.3 尺寸）；`file` = "Apple DOS 3.3 Image"
- sha256：`d4757ec76086b09a1e06a994f4f05f638b1ff3cf973ddca5767d0b11f3977867`
- strings 实证（摘自 /tmp/swash/strings.txt）：
  - `SWASHBUCKLER INSTRUCTIONS - COMPLIMENTS OF THE SMASHING SLEDGEHAMMER!!!`（破解 banner）
  - `TO MOVE RIGHT YOU PUSH 'D'` / `TO MOVE LEFT YOU PUSH 'A'` / `STAB... PUSH 'L'/'M'`（键控说明）
  - `THE YEAR IS 1683...SHIP OF THE PIRATE CAPTAIN` / `SPANISH MAIN`（开场文案）
  - `BLOAD FIRSTFILE` / `BLOAD SWASHBUCKLER`（DOS 加载过程）
  - VTOC 有效（track17/sector0 = `04 11 0f 03`，catalog @T17/S0F）

## 引导测试（apple2-golden 管线，build-run.js + swash_record.ts，park 目标 $1B49）
userver.ts 对磁盘加载硬编码 `fmt="do"`；po/phys 解释经文件序转换后仍走同一 "do" 加载路径（等价验证）。

| 扇区序解释 | 文件来源 | park $1B49 | 最终 PC | 游戏文本入 RAM |
|---|---|---|---|---|
| DOS 序 | 源 .po（fmt=do 直读） | 否 | $FC75/$FC87 | 否 |
| ProDOS 序 | po→dsk 转换（fmt=do） | 否 | $FC87 | 否 |
| 物理序 | phys→dsk 转换（fmt=do） | 否 | $FC7A/$FC7F | 否 |

- 详细：boot0（track0/sector0）有效并正确载入 $0800（`01 a5 27 c9 09 d0 18...`）；
  磁盘固件 $C600 有执行；随后长时间 disk I/O 自旋，最终跳入 monitor 区（$FC7x）。
- 全程未在 RAM（$0400-$BFFF）找到 "PRESS ANY KEY" / "WELCOME ABOARD" / "YOUR SCORE" /
  "SWASHBUCKLER" / "SPANISH MAIN" 等游戏串 ⇒ 引导早期即失败，游戏程序从未载入。

## 结论
- /tmp/swash 此 .po 是 Swashbuckler（Sledgehammer crack）盘，但**不符合 apple2-golden 管线的可引导
  要求**（三序已实证），不是 golden crack.dsk 的可替代品。
- §15u 遗留 #1/#3 维持阻塞：仍需可引导的 `Swashbuckler_crack.dsk`（share 层 / 用户提供）。
- **下次会话勿再对 /tmp/swash/*.po 复测引导**（三序结论已固化，复测纯浪费）。
- 本会话零引擎改动；写域仅 HANDOFF-Swashbuckler.md 与本目录说明。
