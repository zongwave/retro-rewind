<p align="center">
  <img src="docs/assets/retro-rewind-wordmark.png" width="400" alt="retro-rewind——首字母 R 与 Rewind 的 r 用镜像 Я 拼写的标题字标">
</p>
<p align="center">
  <img src="docs/assets/retro-rewind-icon.png" width="200" alt="retro-rewind logo：Retro 首字母 R 与 Rewind 镜像 Я 构成的走带手柄">
</p>

> **Reconstructing early video games from their original binaries.**
> 从原始二进制程序出发，重新理解和重建早期电子游戏。

把老游戏的源码从二进制重建出来：反汇编 NES / Apple II 程序，整理成带命名的例程，改写成可读的
JavaScript。每改写一批都要对拍——同一份输入，参考模拟器（jsnes / apple2js 跑原 ROM）与重建实现
各跑一遍，逐帧比对 CPU/内存/视频状态与帧缓冲；差一帧或一个像素，这批就不入库。
运行时不加载、不执行任何 ROM 代码；美术与数据是构建期从 ROM/磁盘抽出的派生资产，随源码入库。

## 项目

| 项目 | 原始证据 | Golden Oracle | 状态 |
|---|---|---|---|
| [双截龙 II（NES）](#双截龙-ii--nes) | 完整 ROM | jsnes，逐帧 0px | 主案例：机器级→语义级重构 |
| [Sabotage（Apple II，1981）](#sabotage--apple-ii) | 完整软件 | apple2js，逐帧 0 mismatch | JS 复刻 + Rust 双后端 |
| [Swashbuckler（Apple II）](#swashbuckler--apple-ii) | 半破磁盘转储 | 无（证据链 + 成对快照对拍） | 证据驱动的玩法重建 |

三个项目构成一条证据梯度：从"有完整 Oracle 的字节级验证"到"无 Oracle 时只认残存证据的语义重建"——等级不同，方法同源。
方法论见 [docs/METHOD.md](docs/METHOD.md)，目标架构与迁移纪律见 [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)，主干进度见 [HANDOFF.md](HANDOFF.md)。

## 双截龙 II · NES

<div align="center">
  <a href="implementations/js/games/doubledragon_js/"><img src="docs/games/dd2.png" width="480" alt="双截龙 II 复刻实际运行画面：敌人被玩家踢倒在街面上，另一名敌人迎面上来"></a>
</div>

**[▶ 在线试玩](https://zongwave.github.io/retro-rewind/implementations/js/games/doubledragon_js/)** ｜ [README](implementations/js/games/doubledragon_js/README.md) ｜ [闸门脚本](implementations/js/games/doubledragon_js/workshop/README.md)

- 与 jsnes 跑原 ROM 逐帧比对 CPU/内存/Mapper/PPU/APU 与帧缓冲，长跑回放 **0px** 差异；运行时零 ROM。
- 已重写 919 个例程（19 个模块域），逐例程附机器码出处与语义注释（语义模式层）；DEBT 台账已闭合。

## Sabotage · Apple II

<div align="center">
  <a href="implementations/js/games/sabotage_js/"><img src="docs/games/sabotage.png" width="480" alt="Sabotage JS 复刻实际运行截图"></a>
</div>

**[▶ 在线试玩（JS 零 ROM）](https://zongwave.github.io/retro-rewind/implementations/js/games/sabotage_js/)** ｜
**[▶ 在线试玩（Rust/WASM）](https://zongwave.github.io/retro-rewind/rust/web/)** ｜
[JS README](implementations/js/games/sabotage_js/README.md) ｜ [例程目录](implementations/js/games/sabotage_js/docs/ROUTINES.md) ｜ [Rust README](implementations/rust/README.md)

同一款游戏的两条实现路径，正确性互相裁决：

- **JS 复刻（零 ROM）**：3,163 条 6502 指令构建期编译成 JS，程序区在 RAM 中抹成 `0xFF`；
  20,000 帧 fuzz 输入带与 apple2js 跑原镜像**逐帧 0 mismatch**；九条定向带 100% 覆盖全部程序区字节。
- **Rust 归档核心**：双后端——ROM 归档核心直接执行原始镜像作长期对照 oracle；零 ROM 语义后端只跑
  构建期生成的指令流（WASM 打开即玩）。`mos6502-core` / `apple2-machine` / `apple2-native` 不含游戏
  知识，可被其它 Apple II 项目复用。

## Swashbuckler · Apple II

<div align="center">
  <a href="implementations/js/games/swashbuckler_js/"><img src="docs/games/swashbuckler.png" width="560" alt="Swashbuckler 运行画面，两帧均由本工程逆向引擎运行时渲染生成（workshop/tools/home_shot.js）：左=自研 HGR 解码器解码的标题页，右=实战剑斗帧"></a>
</div>

**[▶ 在线试玩](https://zongwave.github.io/retro-rewind/implementations/js/games/swashbuckler_js/)** ｜ [README](implementations/js/games/swashbuckler_js/README.md) ｜ [取证报告](implementations/js/games/swashbuckler_js/docs/ANALYSIS.md)

唯一镜像是半破 PO 转储（无 boot、目录损毁），没有可信 golden ⇒
不做字节级复刻宣称，定位**证据驱动的玩法重建**：

- 玩法引擎按原机 6502 ML 动态取证重写：变量名 = 原机地址、函数名 = 例程地址，每条规则附证据地址
  （[规则铁证档案](implementations/js/games/swashbuckler_js/docs/P8_DYNAMIC.md)）。
- 标题页与 36 pose 对局精灵是从原机提取的真实美术，OR 叠加绘制与真帧成对快照逐像素对照 100% 命中。
- 三门测试常绿：整局确定性哈希 / 16 组规则断言 / 浏览器路径假 DOM 集成；音效（击杀/被刺 BELL）由 WebAudio 合成，首次操作后即响。

## 原则

1. 先有证据再下结论；证据不足处标 PENDING，不把推测写成事实。
2. 每批改动由可复现的对拍脚本裁决（workshop/），不靠肉眼"像不像"。
3. 运行时零 ROM；构建期抽取派生资产入库是唯一通道。
4. AI 负责读反汇编、提出假设、写实现；判定交给可重复执行的差分测试。

## 运行与目录

```bash
./tools/serve.sh start                    # 本地静态服务器（start/stop/status，默认 8080）
```

```text
games/                    # 领域资料与证据（语言无关归属位）
machines/                 # 硬件规格与平台定义
implementations/js/       # games/ 三项目复刻 + machines/ JS 机器实现（cpu 单一真源）
implementations/rust/     # cargo workspace：machine / games / frontends / testing
specs/                    # 跨语言数据契约（tape/golden/snapshot/evidence/gamediff）
docs/                     # METHOD / ARCHITECTURE / adr / 游戏研究笔记
tools/  logs/  archive/
```

## License

用于软件考古、程序重构与技术研究。原始游戏软件、商标、美术资源权利归各自权利人；
本仓库重点是重构方法、验证工具与现代源码实现，不重新分发原始商业软件。
