# rom-rewind

**从原始二进制软件，到可读、可验证的现代源码。**

一个证据驱动、差分验证的经典游戏软件重构实验：只从软件留下的二进制与运行轨迹出发，
重建出可读、可维护、且能**证明行为一致**的 JavaScript 源码——不是模拟器套壳，也不是玩法重写。

核心循环：

```text
证据 → 行为假设 → 现代源码实现 → 差分验证 → 接受/否决 → 继续
```

逐层保留证据：机器码 → Basic Block → Routine → 语义模式 → 可读 JS。
**可运行 ≠ 正确**——判据是确定性差分，不是"看起来对"。
完整方法论与验证哲学见 [docs/METHOD.md](docs/METHOD.md)。

## 项目

| 项目 | 原始证据 | Golden Oracle | 目标 |
|---|---|---|---|
| 双截龙 II（NES） | 完整 ROM | jsnes，逐帧 0px | 机器级→语义级重构（主案例，**可玩**） |
| Sabotage（Apple II, 1981） | 完整软件+全量注释反汇编 | 计划建立 | Apple II → JS 重构 |
| Swashbuckler（Apple II） | 半破磁盘转储 | 无 | 证据驱动的玩法重建 |

三个项目构成一条证据梯度：从"有完整 Oracle 的字节级验证"到"无 Oracle 时只认残存证据的语义重建"，
证明等级不同但方法同源。

### 双截龙 II · JS 复刻（可玩）

<div align="center">
  <a href="doubledragon_js/"><img src="docs/games/dd2.png" width="480" alt="双截龙 II JS 复刻实际运行截图"></a>
</div>

**[▶ 进入游戏](doubledragon_js/)** ｜ [项目 README](doubledragon_js/README.md)

- **零 ROM 铁令**：运行时不加载、不执行任何 ROM 代码；美术/数据仅构建期抽取为 JS 表。
- 自研 6502/Bus/2C02/APU/MMC3 验证环境，与 jsnes 跑原 ROM 逐帧比较 CPU/内存/Mapper/PPU/APU 状态与帧缓冲，**0px** 差异。
- 逐指令编译产物之上叠加**语义模式层（Semantic Idiom Layer）**：对拍验证过的机器码模式表达为命名例程，452 例程 / 16 域持续扩充。
- 取证/编译/对拍/fuzz 闸门全部在 [`doubledragon_js/workshop/`](doubledragon_js/workshop/README.md)。

### Sabotage · Apple II（🚧 待开工）

全量人工注释反汇编 ≈3.4K 指令、仅 11 个软开关、零磁盘 I/O——可行性评审已通过
（[报告](sabotage_js/docs/FEASIBILITY.md)），拟复用已验证的 6502 核 + apple2js golden 对拍。
[README](sabotage_js/README.md)

### Swashbuckler · Apple II（🚧 待开工）

唯一镜像为半破 PO 转储（无 boot/目录损毁），不存在可信 golden ⇒ 不做字节级复刻的宣称，
定位为基于残存明文证据（Applesoft 引导链 + 说明书 + ~368 个 HGR 图形扇）的
**gameplay reconstruction**（[取证报告](swashbuckler_js/docs/ANALYSIS.md)）。
[README](swashbuckler_js/README.md)

## 原则

1. **Evidence First** — 先证据后解释；证据不足不把推测写成事实。
2. **Differential Verification** — 新实现与原始行为尽可能自动差分（状态/帧缓冲/长跑 fuzz）。
3. **No ROM Runtime** — 任何套壳都不算复刻（构建期抽资产除外）。
4. **AI Is Not the Oracle** — AI 提出假设、生成代码；最终证明来自可重复执行的程序行为。

## 运行

```bash
./serve.sh start                     # 本地静态服务器（start/stop/status）
GAMES_PORT=8081 ./serve.sh start     # 换端口
```

## 目录

```text
doubledragon_js/    # 双截龙 II JS 复刻（workshop/ = 验证车间）
sabotage_js/        # Apple II Sabotage（占位+评审报告）
swashbuckler_js/    # Apple II Swashbuckler（占位+取证报告）
docs/               # 方法论与研究报告
archive/            # 早期游戏实验（只读归档，不在主线）
```

## License

用于软件考古、程序重构与技术研究。原始游戏软件、商标、美术资源权利归各自权利人；
本仓库重点是重构方法、验证工具与现代源码实现，不重新分发原始商业软件。
