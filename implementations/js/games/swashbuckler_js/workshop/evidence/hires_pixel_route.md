# Swashbuckler “逐像素一致” golden 对拍 —— 现状与技术路线（2026-12-15）

## 基准：sabotage 怎么做逐像素
`sabotage_js/workshop/tools/a2_golden.ts + a2_xcheck.js`：
- golden（apple2js）在 MAIN 帧界快照 `hires: fnv1a(ram[\$2000, \$4000))`（整页 8192B）+
  text + 全 48K RAM + CPU 寄存器 + speaker + 视频模式。
- ours（`boards/sabotage/machine.js`，语义层复刻机）逐指令 `m.step()` 复现**全部内存写**，
  同样 `snapshot()` 出 `hires: fnv1a(ram[\$2000,\$4000))`。
- 两边逐帧 `hires`/`text`/`ram`/cpu 哈希 diff，0 mismatch ⇒ **逐像素一致**（本质：ours 逐字节
  复现原程序对 hires 区的 STA 写）。

## Swashbuckler 现状（诚实口径）
- **引擎语义**（分/命/姿态/站位/击杀数/时序）：P9-P15 已用 apple2js 实机证据 + 状态对拍锚定；
  P22 把 golden 帧模型修正为 `$0A8F`（页交换）口径 + `waitGameplay` 起锚（推翻 idle"冻结"伪影）。
- **渲染层（P10/P19/P21/P23）**：JS 画 **RGBA 磷光画布**（绿色观感 + 提取精灵），非 hires 字节缓冲
  ⇒ 与 golden 的 hires 页**无法直接逐字节比较**。P10 只做单侧子集验证（精灵位 ⊆ 真帧），
  P19/P21/P23 是"实机证据（§7.12 的帧序/姿态）+ 呈现层调校"——**尚未达到 sabotage 的逐像素标准**。
  这是必须向用户讲明、也是下一步要补的。

## 已抓到的实机证据（P24，走向逐像素的基础）
1. **真实 hires 帧**（crack 盘 apple2js，`$0A8F` 帧界 idle f0/f1/f2）：
   `f1==f2`（4023/8192 非零字节），背景 `$AA×487/$D5×465` 棋盘抖动（甲板），精灵字节 `$80/$A8/$8A/$95/$82/$40` 等。
2. **清页例程 $0E00/$0F00 反汇编**：解开的 `LDA #\$00 / LDX #\$27 / STA \$2028,X / \$2428,X … \$3C28,X / \$20A8,X …`——
   **只把实体活动区（8×2 页块 ×列）写 $00**，不填整页 ⇒ 甲板是**持久背景**（非每帧清）。
3. 内存镜像 `/tmp/sw_mem.bin`（$0000-$BFFF）已导出，可继续反汇编 $0ACC/$0A55/$0A15/$0A30（精灵 OR）。

## 技术路线（renderHires = 逐像素对拍）
1. 在 js/game.js 增加 **hires 缓冲渲染**（与 RGBA 显示解耦、确定性、零模拟影响）：
   ```
   renderHires(world) -> Uint8Array(8192)   // \$2000-\$3FFF 布局 = hiresBase(y)=0x2000+(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28
     = 静态背景资产（从实机抓一次，构建期抽帧转表，同 P4 资产先例）
     + 每帧按 \$0E00 语义清实体区
     + 按 \$0A30 语义 OR 每个在场 actor 的精灵（pose→\$1700 表，x=(pos-xoff)*7，bit0=left，不镜像）
   ```
2. golden 侧 hires 哈希改成与 sabotage 同口径：`fnv1a(hiresBUF.slice(0x2000,0x4000))`（现 swash 用的
   stride 哈希换成全页 FNV）。
3. 逐帧对拍 hires 哈希 + CPU 状态 → 先 idle 后攻击带（击杀/被刺帧）→ 0 mismatch 即"逐像素一致"。
4. 若命中一致：把 browser 显示也改从 renderHires 派生（单一真相源），RGBA 画布仅是 hires 的磷光着色视图。

## 边界
- hires 缓冲是**机器运行输出**（非盘二进制），入库的是"构建期抽取的资产表/验证工具"，原始抓帧留在
  gitignore（同 P4/帧证据先例）；原盘 .dsk 仍不入库。
- 本轮 P21/P23 的视觉修复是否"逐像素一致"：**不是**——它们保证语义/帧序与实机一致 + 呈现层可读；
  目标是把"呈现层"也收敛进 hires 对拍，需按上述路线实现 renderHires 后再下结论。
