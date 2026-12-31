# 双截龙 II · 纯 JS 复刻（Double Dragon II, NES）

**不是模拟器套壳**：原卡带的 39,210 条 6502 指令被**逐条编译成 29,290 个 JS 函数**，
运行的是这些 JS；页面不加载、也不执行任何 ROM 程序字节（验证见下文）。
复刻路线与 [arcade-js](https://github.com/qarl/arcade-js) 相同：ROM → 反汇编 → 逐指令转 JS，
再用真 ROM 跑在 oracle（jsnes）上逐帧逐像素锁步对拍来证明"是同一款游戏"。

|  |  |
|---|---|
| ![title](docs/title.png) | ![menu](docs/menu.png) |

## 游戏画面（均为本 JS 复刻实际运行截图）

| 剧情开场 | 第一关 · 战斗 |
|---|---|
| ![intro](docs/intro.png) | ![fight1](docs/fight1.png) |

## 怎么玩

打开 `index.html`（需任意静态服务器，仓库根目录 `python3 -m http.server 8391` 后访问
`/doubledragon_js/index.html`；若开了 GitHub Pages 则是
`https://zongwave.github.io/retro-rewind/doubledragon_js/`）。

| 键 | 功能 | | 键 | 功能 |
|---|---|---|---|---|
| 方向键 | 十字键 | | Z | A（拳） |
| Enter | Start | | X | B（脚） |
| Shift | Select | | | |

选择菜单：方向键选 1P / 2P 模式，**Select 循环切换难度**（PRACTICE/WARRIOR/SUPREME MASTER）。
注：转身后拳脚动作会变（背拳/后蹬）——按键语义不变，这是原版行为，已对拍证实。

## 目录结构

```
index.html        游戏页（只加载 dd2-bundle.js，零外部依赖）
dd2-bundle.js     打包产物 = 自研 NES 全机 + 生成的游戏 JS + 数据资产
gen/              最终 JS 代码落盘（bundle 的可读来源）
  dd2.prg.gen.js      游戏逻辑本体：39,210 条指令 → 每指令一个 JS 函数
  dd2.romdata.gen.js  美术/关卡/调色板数据资产表（开发期抽取；代码字节已抹 0xFF）
  dd2.codeconst.gen.js代码字节助读常量表（调试用，运行时不需要）
workshop/         工具链与仿真验证车间（编译器 + 自研 6502/MMC3/2C02/APU + 对拍闸门 + 输入带）
legacy.html       早期手作原型（纯装饰性色块版，存档）
```

## 复刻方法与正确性口径

- **生成链**（`workshop/tools/`）：`tr_gen`（da65 反汇编定代码/数据边界 + 运行时入口采集）
  → `compile_prg`（逐指令编译成 JS 函数，操作数字面量，每指令边界采样中断）
  → `gen_romdata`（抽数据资产并**把代码字节抹成 0xFF**）→ `build_bundle`。
- **无兜底铁律**：编译版 CPU 在 PC≥$8000 走到无编译产物的地址会直接抛错，
  绝不回退"解释执行 ROM"——所以画面上的每一帧都只可能来自 JS。
- **Idiom Layer（语义模式层）**：将经过对拍验证的低级机器代码模式识别为具有稳定语义的
  程序惯用结构，并以可读的、按用途命名的 JavaScript routine 表达（`idiom/` 目录，16 个域模块）。
  translation layer 解决"程序还能不能运行"，idiom layer 解决"人终于能不能理解它"。
- **数据镜像抹零实验**：交付包里的 ROM 镜像中程序区全是 0xFF，
  即使想套壳也无 ROM 代码可套。
- **验收 = 与真 ROM 对拍**（oracle：jsnes 跑原 ROM，五条输入带 + 追加 fuzz/场景带）：
  - 逐帧 CPU/总线状态 + 帧缓冲**逐像素** 0 差异（最长带 20,000 帧 / 205,564,344 条指令；
    逐帧逐像素这条由 `--buf-every 1` 建立——每帧比一次全部 61,440 像素，PASS 行自报
    `buf checks=<帧数+1>`，`workshop/tools/run_gates.js` 会核这个数；判据口径见 `workshop/README.md`）；
  - `compile_diff` 逐指令差分（含数据总线电平）零分歧；
  - 自研 6502 过 Klaus 功能测试（accesses=96,241,367）；
  - 工具链零 .nes 依赖：从 JS 数据表可**逐位重建**原 ROM 并以登记 md5 强校验，
    证明 oracle 拿到的就是原版每一比特。

## 已知边界与待办

- 覆盖：深关卡/跳关/通关路径已用 95 条回放带（约 140 亿指令足迹）系统跑过；
  2P 目前仅菜单段覆盖。撞上未编译角落时页面会显示红色错误条（而不是无声冻结），
  欢迎反馈复现步骤。
- 语义模式层：931 个例程已完成 span 归属与语义化改写（玩家/实体/相机/PPU/脚本
  命令等 20 个域，902 个 idiom 入口），其余区段仍是忠实转写（每条指令带反汇编
  注释，正确性同样经对拍保证）。PRG 无归属块判据 `workshop/tools/final_debt.js`
  现值 **0**：最后 16 块数据窗经八类取证通道+两条微通道全打尽零语义证人，
  经 ADR-004 拍板（2026-12-08，选项 A）以 HOLD-WAIVER 证据边界撤账——拦因逐块
  在账 `workshop/tools/equivalence-debt.txt`，取指足迹复热即自动回冲复活；
  取证方法论与通道目录见 `docs/METHOD.md` §8。

*《Double Dragon II: The Revenge》角色与素材版权属 Technos Japan / Acclaim。
本目录内容为个人技术研究与学习用途。*
