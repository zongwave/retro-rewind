<p align="center">
  <img src="docs/assets/retro-rewind-wordmark.png" width="400" alt="retro-rewind——首字母 R 与 Rewind 的 r 用镜像 Я 拼写的标题字标">
</p>
<p align="center">
  <img src="docs/assets/retro-rewind-icon.png" width="200" alt="retro-rewind logo：Retro 首字母 R 与 Rewind 镜像 Я 构成的走带手柄">
</p>

> **Reconstructing early video games from their original binaries.**
> 从原始二进制程序出发，重新理解和重建早期电子游戏。

把老游戏的源码从二进制重建出来：反汇编 NES / Apple II 程序，整理成 Basic Block 和带命名的
Routine，改写成可读的 JavaScript。每改写一批都要对拍——同一份输入，参考模拟器（jsnes 跑原
ROM）和重建 JS 各跑一遍，CPU/内存/Mapper/PPU/APU 状态和帧缓冲逐帧比对，差一帧或一个像素，
这批就不入库。

双截龙 II 目前重写出 715 个例程（19 个模块域），每批入库前的验收：524,280 个指令级桩的
状态对拍、2,835 个例程×状态黑盒对拍、五条回放带（启动 3,000 帧、脚本、fuzz、2×20,000 帧
长跑）帧缓冲全部 0px、2,500 帧周期计数哨兵零漂移。剩余工作记在 DEBT 台账：最初 10,026 个
未证块还剩 4,544，逐批划账；进度见根目录 [HANDOFF.md](HANDOFF.md)，闸门脚本在
[`doubledragon_js/workshop/`](doubledragon_js/workshop/README.md)。

运行时不加载、不执行任何 ROM 代码——程序逻辑全部是重写后的 JS；美术和数据是构建期从
ROM 抽出的表，随源码入库。方法论（机器级重建、语义模式层、无 Oracle 时的证据边界）见
[docs/METHOD.md](docs/METHOD.md)。

## 项目

| 项目 | 原始证据 | Golden Oracle | 目标 |
|---|---|---|---|
| 双截龙 II（NES） | 完整 ROM | jsnes，逐帧 0px | 机器级→语义级重构（主案例） |
| Sabotage（Apple II, 1981） | 完整软件+全量注释反汇编 | apple2js，逐帧 0 mismatch | Apple II → JS 重构 |
| Swashbuckler（Apple II） | 半破磁盘转储 | 无 | 证据驱动的玩法重建 |

三个项目构成一条证据梯度：从"有完整 Oracle 的字节级验证"到"无 Oracle 时只认残存证据的语义重建"，
证明等级不同但方法同源。

### 双截龙 II · JS 复刻

<div align="center">
  <a href="doubledragon_js/"><img src="docs/games/dd2.png" width="480" alt="双截龙 II JS 复刻实际运行截图"></a>
</div>

**[▶ 在线试玩](https://zongwave.github.io/retro-rewind/doubledragon_js/)** ｜ [项目 README](doubledragon_js/README.md)

- 运行时零 ROM：游戏逻辑全部为重写 JS；美术/数据构建期抽为 JS 表随仓库入库。
- 自研 6502/Bus/2C02/APU/MMC3 验证环境，与 jsnes 跑原 ROM 逐帧比较 CPU/内存/Mapper/PPU/APU 状态与帧缓冲，**0px** 差异。
- 逐指令编译产物之上叠加**语义模式层（Semantic Idiom Layer）**：对拍验证过的机器码模式表达为命名例程，709 例程 / 19 域持续扩充。
- 取证/编译/对拍/fuzz 闸门全部在 [`doubledragon_js/workshop/`](doubledragon_js/workshop/README.md)。

### Sabotage · Apple II

<div align="center">
  <a href="sabotage_js/"><img src="docs/games/sabotage.png" width="480" alt="Sabotage JS 复刻实际运行截图"></a>
</div>

**[▶ 在线试玩](https://zongwave.github.io/retro-rewind/sabotage_js/)** ｜ [项目 README](sabotage_js/README.md)

- 运行时零 ROM：3,163 条 6502 指令在构建期编译成 JS，数据表另抽；页面不加载、不执行任何 ROM 字节。
- 编译模式把 48 段程序区（6,796 字节）在 RAM 中抹成 `0xFF`，20,000 帧 fuzz 输入带仍与 apple2js 跑原镜像**逐帧 0 mismatch**。
- 九条定向带并集覆盖 **6,796/6,796 字节（100%）**；49 个命名例程覆盖全部 96 个可调用目标。
- hi-res page1 XOR 精灵渲染、paddle 瞄准、键盘/鼠标/触屏输入、1-bit 扬声器音效均按原机语义实现。
- 最高分写入浏览器 `localStorage`，刷新/复位保留；恢复只向原版 `$42E6/$42E7` 注入 BCD 值，计分逻辑不变。
- 取证/编译/对拍/数据抽取工具链在 [`sabotage_js/workshop/`](sabotage_js/workshop/)；例程目录见 [`sabotage_js/docs/ROUTINES.md`](sabotage_js/docs/ROUTINES.md)。

### Swashbuckler · Apple II（🚧 待开工）

唯一镜像为半破 PO 转储（无 boot/目录损毁），不存在可信 golden ⇒ 不做字节级复刻的宣称，
定位为基于残存明文证据（Applesoft 引导链 + 说明书 + ~368 个 HGR 图形扇）的
**gameplay reconstruction**（[取证报告](swashbuckler_js/docs/ANALYSIS.md)）。
[README](swashbuckler_js/README.md)

### Sabotage · Rust 归档核心

Rust 版不是网页复刻的替代品，而是长期归档与多端复用的另一条实现路径。它包含两条后端：

**[▶ 在线试玩（Rust/WASM 零 ROM 核心）](https://zongwave.github.io/retro-rewind/rust/web/)**

- **ROM 归档核心**：直接解释执行用户自备的原始 Apple II 镜像，保留原程序的完整行为，
  作为长期对照 oracle；可编译为原生离线播放器或 WASM 核心。
- **零 ROM 语义后端**：把 3,163 条指令在构建期生成为 Rust 指令流，运行时只执行生成代码
  和稀疏数据表，不读取、不执行任何 ROM 字节；代码区按 JS 编译模式抹成 `0xFF`。

`apple2-core`（6502/总线/视频/音频）与 `apple2-native`（窗口/输入壳）不含 Sabotage
知识，可被其它 Apple II 游戏复用；`sabotage/` 与 `sabotage-semantic/` 分别是 ROM 适配层
和零 ROM 语义层。

正确性仍由 JS 参考解释器裁决：ROM 后端与零 ROM 后端在启动 200 帧、完整 20,000 帧 fuzz
输入带和九条定向注入带上均**逐帧 0 mismatch**（零 ROM 侧用 masked golden）。原生播放器
默认走零 ROM 后端，`--rom` 可切回归档核心；`--headless --wav` 可在无声卡机器上回放并
导出扬声器 PCM。浏览器 demo 打开即玩，无需 ROM。构建、运行、WASM 与 ROM 版权卫生见
[`rust/README.md`](rust/README.md)。

## 原则

1. 先有证据再下结论；证据不足的地方在台账和注释里标 PENDING，不把推测写成事实。
2. 每批改写入不入库，由对拍脚本的输出决定（workshop/ 可复现），不靠肉眼看"像不像"。
3. 运行时零 ROM：加载或执行原 ROM 代码的"复刻"一律不算；构建期抽美术/数据进 JS 表是唯一允许通道。
4. AI 负责读反汇编、提出假设、写实现；判定交给可重复执行的差分测试。

## 运行

```bash
./tools/serve.sh start                # 本地静态服务器（start/stop/status）
GAMES_PORT=8081 ./tools/serve.sh start  # 换端口
```

## 目录

当前布局（迁移中，目标态见 docs/ARCHITECTURE.md / ADR-005）：

```text
games/ machines/                 # 领域证据边界 / 硬件规格边界（目标态，代码渐进归位）
implementations/js/games/        # 双截龙 II / Sabotage / Swashbuckler（各含 workshop=验证车间）
implementations/js/machines/     # 跨游戏共享机器层（单一真源 mos6502.js）
implementations/rust/            # （P3 迁入点）当前仓根 rust/ cargo workspace
rust/                            # Sabotage Rust 核心（P3 前暂在原地）
specs/                           # 跨语言数据契约（tape/golden/snapshot/evidence）
docs/                            # METHOD / ARCHITECTURE / ADR / 游戏研究笔记
tools/  logs/  archive/
```

每个游戏的证据链（带、注入、反汇编台账）留在各自目录里，互不牵连；
跨语言只共享 `specs/tape/TAPE.md` 等契约与夹具，不共享模拟器实现。
仓库按 语言实现 / 硬件平台 / 游戏本体 三维正交组织，五阶段渐进迁移，
每阶段独立提交与门禁验证（判据与纪律见 docs/ARCHITECTURE.md）。

## License

用于软件考古、程序重构与技术研究。原始游戏软件、商标、美术资源权利归各自权利人；
本仓库重点是重构方法、验证工具与现代源码实现，不重新分发原始商业软件。
