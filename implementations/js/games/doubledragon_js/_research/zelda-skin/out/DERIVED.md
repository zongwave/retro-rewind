# DERIVED 产物（P-Z3 阶段② V2）

- 性质：**派生 ROM**，只替换 CHR 图块内容；PRG／tapes／idiom／game 逻辑一字未动。
- 素材：`../skin_tiles.js` 逐枚 8×8 字典（62 枚，全部我们自己画的，逐枚有部件注释）。
- 原 ROM sha256 = `0d2d2bd07613848163c7e985dba66c07ca445f955bd65174578347f7e628272b`（262160 字节，只读，未写回）
- 派生 ROM sha256 = `a3dcc7f61b40d7b0877034f7a48f2e830df292dec78871af7851cd59ebd22b7d`（262160 字节）
- 改动字节数 = 766（仅 CHR 段；PRG 段 sha 与原 ROM 逐字节相等＝`599e9b717192810f…`）
- CHR 段 sha：原 `5b956d1b3f718c43…` → 派生 `31e70f0d1dde009c…`（不同 ⇒ 原 golden 不受牵连）
- tile→文件偏移一律取运行期读数（MMC3 1K 页寄存器），不是 `CHR0+tile*16`。
- 副作用（照登）：R0 常驻半 1K 页 64/65 被改＝**凡使用这些 tile 序号的其它精灵也会跟着变样**（同一段 CHR 字节）。
