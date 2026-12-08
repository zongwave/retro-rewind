# Sabotage · Rust 归档核心

Apple II（1981）Sabotage 的 Rust 实现。目标不是再写一份网页 demo，而是给这个游戏和
其它 Apple II 程序留一套**长期可归档、原生离线可跑、可编译到 WASM、可维护**的模拟器核心。

Rust 版与 `sabotage_js/` 的分工：

| | JS 复刻 | Rust 归档核心 |
|---|---|---|
| 运行对象 | 构建期编译后的 JS 指令/数据表 | 用户自备的原始 ROM 镜像 |
| 运行时 ROM | 不加载、不执行 | 解释执行原 6502 代码 |
| 角色 | 可执行规范、语义层、网页试玩 | 原生离线播放器、WASM 复用、长期归档 |
| 正确性 | apple2js 逐帧差分 | 对 JS 参考解释器逐帧 golden 差分 |

JS 版回答“这段程序重写成现代代码是什么样”；Rust 版回答“十年后没有浏览器/Node 生态时，
怎样仍然把原程序原样跑起来”。两者共用同一套帧边界与输入带，Rust 的每个快照都必须与
JS 参考实现逐字节一致。

## 目录结构

```text
rust/
  Cargo.toml                 # workspace
  crates/
    apple2-core/             # 可复用 Apple II 核，不含任何 Sabotage 知识
      src/cpu.rs             # NMOS 6502，全指令 + 总线周期时序
      src/bus.rs             # 48K RAM、软开关、键盘/paddle/按钮/扬声器
      src/video.rs           # HGR 280x192 + 文本 40x24 → RGBA
      src/audio.rs           # 1-bit 扬声器 → PCM 合成
      src/machine.rs         # CPU+Bus 组合、ROM 装载、快照/FNV
      src/rom.rs             # 通用 ROM 分段装载助手
      src/opcodes.rs         # 256 opcode 表
    apple2-native/           # 可复用 native 壳（minifb 窗口、键位映射）
    sabotage/                # Sabotage 适配层：ROM 布局、入口、BCD 分数、输入
    sabotage-native/         # 原生离线播放器
    sabotage-wasm/           # wasm-bindgen 绑定，供网页/其它宿主复用
  web/                       # Rust/WASM 浏览器 demo（用户本地选择 ROM）
  tools/emit_golden.js       # JS 参考解释器 → 逐帧 golden JSON
  ../.github/workflows/rust.yml  # fmt / clippy / test / wasm 构建 CI
```

`apple2-core` 和 `apple2-native` 不依赖 Sabotage；新增其它 Apple II 游戏时，只需再写一个
类似 `sabotage/` 的薄适配层（ROM 布局 + 入口地址 + 游戏特有状态），核心与窗口壳直接复用。

## 构建与运行

需要 Rust 1.75+。原生窗口在 Linux 上使用 X11（minifb）。

```bash
cd rust
cargo build --release
cargo run --release -p sabotage-native -- /path/to/Sabotage --scale 3
```

ROM 是用户自备的 14,080 字节合并镜像（`file[0x000..0x300] → $1D00`，
`file[0x300..] → $2000`）。仓库**不包含、不再分发**任何原始游戏镜像；`rust/.gitignore`
已屏蔽常见 Apple II 介质后缀。

操作：

| 按键 | 功能 |
|---|---|
| `D` / `←` | 炮口左转 |
| `F` / `→` | 炮口右转 |
| `Space` | 开火 |
| `R` | 重新开始 |
| `Esc` | 退出 |

标题页/游戏结束页按任意键开始。主循环按 Apple II 1.023 MHz 时钟推进，而不是锁 60 Hz：
原机 `$40B4` 主循环约 47.7k 周期/帧（≈21.4 fps），因此原生版的游戏速度与原设计一致。
最高分写入 `$XDG_DATA_HOME/retro-rewind/sabotage.high-score`（默认
`~/.local/share/retro-rewind/sabotage.high-score`），可用 `SABOTAGE_HIGH_SCORE` 覆盖。
恢复只向原版 `$42E6/$42E7` 注入 BCD 值，不改计分逻辑。

当前 native 端已实现视频、键盘/paddle 输入、原机时钟节拍和最高分持久化；
音频输出尚未接入（`apple2-core::audio` 的 PCM 合成已就绪，缺 native 音频设备层）。

## 正确性验证

Rust 核不靠“看起来像”验收。`sabotage/tests/golden.rs` 在 `$40B4` 帧边界抓取
PC/A/X/Y/SP/状态/周期计数/RAM 哈希/HGR 哈希/文本页哈希/视频软开关/扬声器计数，
与 JS 参考解释器逐帧比较。

```bash
cd rust

# 1) 用 JS 参考解释器生成 golden
SABOTAGE_BIN=/path/to/Sabotage node tools/emit_golden.js \
    --frames 200 --out /tmp/golden200.json

# 2) Rust 回放同一输入并逐帧对拍
SABOTAGE_ROM=/path/to/Sabotage \
SABOTAGE_GOLDEN=/tmp/golden200.json \
    cargo test -p sabotage --test golden -- --nocapture
```

fuzz 输入带与定向注入带用同样方式，额外传 `SABOTAGE_TAPE` / `SABOTAGE_INJECT`：

```bash
SABOTAGE_BIN=/path/to/Sabotage node tools/emit_golden.js \
    --frames 2000 --tape ../sabotage_js/evidence/tape.fuzz20000.json \
    --out /tmp/golden_tape2000.json
```

当前验证结果（2026-12）：

- 启动/标题 200 帧：**0 mismatch**
- `tape.fuzz20000` 前 2,000 帧：**0 mismatch**
- 九条 evidence 定向注入带（bombhit / flier / hardland / immortal20k / immortal60k /
  sabotage / sabotage_jumpdown / sabotage_set3 / selfdestruct）：**0 mismatch**
- `cargo test --workspace`：CPU 累加器/内存 RMW 回归、BCD 往返、标题页渲染冒烟均通过
- `cargo fmt --check`、`cargo clippy --workspace --all-targets`、wasm32 release 构建通过

## WASM

`sabotage-wasm` 暴露 ROM 装载、逐指令/逐帧推进、RAM 与 RGBA 帧缓冲指针、paddle/开火/
键盘、BCD 分数和扬声器 toggle 流。宿主不需要把 48K RAM 或帧缓冲序列化成 JSON。

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p sabotage-wasm

# 生成 JS 胶水（二选一）
wasm-bindgen target/wasm32-unknown-unknown/release/sabotage_wasm.wasm \
    --target web --out-dir pkg
# 或
wasm-pack build crates/sabotage-wasm --target web
```

最小用法：

```js
const game = new SabotageWasm(romBytesUpper);
game.boot_to_title(savedHighScore);
const ram = new Uint8Array(wasm.memory.buffer, game.ram_ptr(), game.ram_len());
const fb  = new Uint8Array(wasm.memory.buffer, game.framebuffer_ptr(), 280 * 192 * 4);
game.set_paddle(0, 0.5);
game.set_fire(true);
game.run_frame(400000);
```

指针在可能增长 WASM 内存的调用（`new` / `boot_to_title`）之后需要重新创建视图。

### 浏览器 demo

`rust/web/` 是一个可直接运行的宿主示例：选择用户自备 ROM → WASM 核心启动 → canvas
渲染 → 键盘输入 → 最高分 `localStorage`。它和 `sabotage_js/` 的零 ROM 页面是两条线：
这个 demo 明确标注“运行原始镜像”，ROM 只在本地浏览器内读取，不上传、不入库。

```bash
cd rust
cargo build --release --target wasm32-unknown-unknown -p sabotage-wasm
wasm-bindgen target/wasm32-unknown-unknown/release/sabotage_wasm.wasm \
    --target web --out-dir web/pkg
python3 -m http.server 8765 --directory web
# 打开 http://127.0.0.1:8765/，选择 14,080 字节 Sabotage 镜像
```

`web/pkg/` 是生成物，已在 `.gitignore` 中排除。

## 后续

- **零 ROM Rust 语义层**：把 `sabotage_js/idiom/` 与编译产物的语义移植到 Rust，
  运行时不再读取/执行原始 ROM；用同一套 golden 快照对齐原游戏逻辑与状态。
- native 音频输出（cpal/ALSA），复用 `apple2-core::audio` 的周期戳 toggle 流。
- 把 `sabotage_js` 网页壳的音频/最高分逻辑接到 WASM 后端，保留现有页面作为对照。
- 以 `apple2-core` + `apple2-native` 为基座接入其它 Apple II 游戏，只新增适配层。

## 版权卫生

原始游戏镜像、商标与美术权利归各自权利人。本目录只包含模拟器与适配层源码，
不包含、不再分发 ROM；测试所需的镜像由使用者自行提供。
