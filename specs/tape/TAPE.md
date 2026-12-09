# 输入带与对拍证据格式（仓级规范 v1）

本文件定义 retro-rewind 里 **JS 实现与 Rust 实现之间唯一共享的东西**：输入带、
注入脚本、逐帧 golden 的 JSON 格式与帧边界契约。

原则：**共享证据，不共享实现。** JS 参考机（apple2js / jsnes）是裁判，JS 复刻与
Rust 复刻是两名独立选手。选手之间可以共用同一盘带子、同一张记分牌（digest/差分器），
但模拟器核心绝不互相 import；否则相关性 bug 会让 golden 假绿。

所有格式都是 UTF-8 JSON，字段名 camelCase，地址/字节为十进制整数（文档里可写
`$XXXX` 便于对照反汇编）。新增字段必须向后兼容：旧读取器忽略未知字段。

---

## 1. Apple II 事件带（Sabotage 系）

文件命名：`tape.<用途>.json`，例如 `implementations/js/games/sabotage_js/evidence/tape.fuzz20000.json`。

```json
{
  "frames": 20000,
  "seed": 987654,
  "events": [
    { "frame": 0, "key": 68, "paddle0": 0.215, "paddle1": 0.684,
      "btn0": true, "btn1": true },
    { "frame": 1, "keyUp": true },
    { "frame": 7, "key": 68 },
    { "frame": 8, "keyUp": true }
  ]
}
```

| 字段 | 类型 | 含义 |
|---|---|---|
| `frames` | int，可选 | 声明带长；仅作元数据，实际长度由 golden 帧数决定 |
| `seed` | int，可选 | 生成该带的 LCG 种子，便于复现 |
| `events[].frame` | int | 事件生效的帧号（0 起） |
| `events[].key` | int | Apple II 键盘 ASCII 码；按下并保持 |
| `events[].keyUp` | bool | 释放当前按键 |
| `events[].paddle0/1` | float 0..1 | 对应 paddle 的归一化位置 |
| `events[].btn0/1` | bool | 对应按钮按下/释放 |

同一帧可以有多条事件，按数组顺序应用；未出现的字段保持上一帧状态。
事件在**帧边界、执行该帧之前**应用。`key` 与 `keyUp` 同帧出现时按顺序执行。

### 帧边界契约

Apple II 游戏循环入口 `MAIN`（Sabotage 为 `$40B4`）。第 N 帧的快照在
“已应用第 N 帧输入、尚未执行第 N 帧指令”时抓取。标题等待循环 `KEYLOOP`
（Sabotage 为 `$4044`）首次到达时自动按下启动键（默认 `Y`）；带存在时第二次到达
自动按 `Esc`（`$D9`）重开，直到回到 `MAIN`。

Rust 侧 `rr-testkit::run_golden` 与 JS 侧
`implementations/rust/tools/emit_golden.js` 实现同一契约。

---

## 2. Apple II 注入脚本（定向证据）

文件命名：`inject.<场景>.json`。用于把游戏推到正常输入难以到达的分支。

```json
{
  "frames": 400,
  "events": [
    { "frame": 100, "writes": [ { "addr": 17261, "value": 255 } ] },
    { "pc": 21842, "writes": [ { "addr": 17221, "value": 2 } ] }
  ]
}
```

- `frame` 事件：在该帧边界、应用输入之后、抓快照之前写入。
- `pc` 事件：在 CPU 执行完一条指令、PC 等于该地址时写入（对应 JS 的 `cpu.onEnd`）。
  为与 JS 参考严格同序，写入在每条指令前后各检查一次。
- 写入直接落到 RAM，不经过总线副作用；两侧必须使用同一份脚本。

---

## 3. NES 控制器带（Double Dragon 系）

文件命名：`tape_<场景>.json`，位于 `implementations/js/games/doubledragon_js/workshop/tapes/`。

```json
{
  "frames": [0, 0, 8, 8, 0],
  "pokes": [ { "frame": 120, "writes": [[17261, 255]] } ],
  "resets": [3000, 9000]
}
```

| 字段 | 类型 | 含义 |
|---|---|---|
| `frames[i]` | int 0..255 | 第 i 帧控制器位掩码 |
| `pokes[].frame` | int | 在该帧**步帧之前**写入 |
| `pokes[].writes` | `[[addr, byte], ...]` | RAM 写入列表 |
| `resets[]` | int[] | 在该帧步帧之前双侧同时冷重启（boot） |

控制器位序（标准 NES）：`A=bit0, B=bit1, Select=bit2, Start=bit3,
Up=bit4, Down=bit5, Left=bit6, Right=bit7`。

`pokes` / `resets` 是 lock-step 扩展：JS 参考机与复刻机必须在同一帧执行同样的
写入/重启，否则差分无效。带长 = `frames.length`。

---

## 4. 逐帧 golden

文件命名：`golden.<带名>.json` 或临时 `/tmp/*.json`，**不入库**（体积大、可由带重放）。
由 `implementations/rust/tools/emit_golden.js` 从 JS 参考解释器生成：

```json
{
  "steps": 30851124,
  "frames": [
    {
      "frame": 1,
      "pc": 16564, "a": 0, "x": 0, "y": 0, "sp": 253, "s": 48,
      "cycles": 123456,
      "hires": 305419896, "text": 0, "ram": 3735928559, "spkr": 42,
      "video": { "text": false, "mixed": false, "hires": true, "page": 0 }
    }
  ]
}
```

- 每帧一条快照，字段与 `apple2_core::machine::Snapshot` 一一对应。
- `hires` / `text` / `ram` 是 FNV-1a 哈希，`spkr` 是扬声器翻转计数。
- `--mask-code` 生成时，JS 侧仍执行原镜像，但 RAM 哈希跳过代码区，供“代码区已抹
  `$FF`”的零 ROM 语义后端对拍。
- `--compiled --idiom` 生成时，JS 侧走编译 CPU + 手写 idiom 层，用于
  Original ↔ JS ↔ Rust 三方差分。

差分器：`implementations/rust/tools/compare_goldens.js a.json b.json`（逐帧、非零退出即不一致）；
Rust 侧 `rr-testkit::assert_golden` 打印同样的 `frames compared / mismatched / steps`。

---

## 5. 命名与目录约定

```text
<game>_js/evidence/          # 该游戏的输入带、注入脚本、覆盖报告（可入库）
<game>_js/workshop/tapes/    # NES 控制器带与 poke/reset 扩展
<game>_js/workshop/translated/  # 反汇编/布局/例程台账（可入库）
```

- 带与注入脚本是证据，**入库**；golden 与帧缓冲 dump 是派生产物，**不入库**。
- 一个带只描述输入，不描述期望输出；期望输出永远由 oracle 现场生成。
- 改带必须同时跑 Original↔JS 与 Rust↔JS 两侧差分，任一非零即回滚。
- 跨游戏复用格式，不复用带内容：Apple II 与 NES 的事件编码不同，见上两节。
