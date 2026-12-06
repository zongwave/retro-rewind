# Sabotage（Apple II, 1981）· 纯 JS 复刻

[On-Line Systems 1981](https://6502disassembly.com/a2-sabotage/) 的俯视导弹防御射击游戏。
本项目按本仓库 [双截龙 II](../doubledragon_js/README.md) 的同一标准做**纯 JS 复刻**：
原镜像的 3,163 条 6502 指令在构建期逐条编译成 JS，运行时**不加载、不执行任何 ROM 代码**；
正确性由 apple2js 跑原镜像的逐帧差分决定，而不是靠肉眼"像不像"。

| 标题页 | 游戏画面 |
|---|---|
| ![title](docs/title.png) | ![gameplay](docs/gameplay.png) |

## 怎么玩

**在线试玩：** https://zongwave.github.io/retro-rewind/sabotage_js/

本地运行：打开 `index.html`（需任意静态服务器；仓库根目录 `./serve.sh start` 后访问
`/sabotage_js/index.html`）。

| 操作 | 功能 |
|---|---|
| 鼠标移动 / `D` `F` / `←` `→` | 调整炮口角度 |
| 空格 / 鼠标左键 / 触屏 | 开火 |
| `R` | 重新开始 |
| `M` | 静音 / 取消静音（音效在首次按键或点击后启动） |

标题页按任意键（或点一下画面）开始；提示 `DO YOU WANT STEERABLE SHELLS (Y/N)?` 时按 `Y`
进入可转向炮弹模式。游戏内鼠标横向位置映射到原机 paddle 的 `0.2..0.9` 区间。

网页运行时按 Apple II 6502 时钟（1.023 MHz）推进主循环，而不是每个浏览器刷新帧跑一帧。
原机主循环平均约 47.7k 周期/帧（≈21.4 帧/秒，随场上实体数量在 41k–51k 周期间波动），
因此网页上的游戏速度与原机设计速度一致。URL 加 `?debug` 可在控制台用
`window.__sabotage.stats()` 查看已运行帧数与 CPU 周期。

网页层会把最高分写入浏览器 `localStorage`（键 `retro-rewind.sabotage.high-score`），
刷新页面或按 `R` 重开仍保留。恢复点只在原版 `cold_init` 之后、`warm_init` 之前，
向 `$42E6/$42E7` 两个 BCD 字节注入已保存值；计分、加分和最高分比较仍由原版逻辑执行。

## 目录结构

```
index.html              游戏页（只加载 workshop/web/bundle.js，零外部依赖）
workshop/
  boards/sabotage/      Apple II+ 薄总线（键盘、paddle、SPKR、显示软开关）
  gen/
    sabotage.prg.gen.js     3,163 条指令 → 每指令一个 JS 函数（代码字节已抹 0xFF）
    sabotage.data.gen.js    构建期抽取的 5,633 个非代码 RAM 字节 + 冷启动 CPU 状态
    sabotage.code.ranges.json  48 段程序区，供编译模式擦除与哈希掩码
  tools/
    a2_golden.ts            apple2js golden 基线
    a2_xcheck.js            逐帧差分（支持 --compiled / --idiom / --data / --tape）
    compile_sabotage.js     镜像 → 逐指令 JS
    extract_data.js         冷启动非代码 RAM 抽取
    build_web.js            极简 CommonJS 打包器
  web/
    main.js                 浏览器运行时 + hi-res page1 渲染器
    highscore.js            最高分 BCD 读写与 localStorage 持久化（浏览器层）
    demo_tape.js            survival 输入带前 1,500 帧（demo 用）
idiom/                  语义模式层（49 个例程 / 13 个域，26 个手写语义实现）
docs/                   可行性报告、内存布局、例程目录、全量反汇编与截图
```

## 复刻方法与正确性口径

- **运行时零 ROM**：编译版 CPU 在 PC 落到未编译地址会直接抛错，绝不回退解释执行原镜像；
  数据/美术是构建期抽出的 JS 表 inflated 到 RAM。
- **编译模式擦除**：48 段程序区共 6,796 字节 / 3,163 条指令在首次进入 `$4000` 后抹成
  `0xFF`；RAM 哈希对代码区做掩码，确保对拍比较的是"数据 + 行为"而不是残留字节。
- **逐帧差分**：apple2js 跑原镜像得到 CPU/内存/IO 状态，JS 复刻跑同一输入带逐帧比较。
  20,000 帧 fuzz 带（normalized paddle 0..1）**0 mismatch**；1,000 帧带同样 0 mismatch。
- **覆盖**：单带 fuzz20k 覆盖 6,048 / 6,796 字节（88.99%）；叠加定向注入带后
  **并集 6,796 / 6,796 字节（100%）**，全部 48 段程序区均有执行证据。
- **语义模式层**：49 个已对拍验证的例程 / 13 个域以命名 JS routine 表达；
  其中 22 个（`cold_init`、`delay_41k`、`delay_168`、`set_text_ptr`、`output_char`、
  `explode_para`、`add_bomb_shrapnel`、`draw_gun_base`、`read_paddle`、`drop_para`、
  `draw_shrap_frag`、`redraw_gun`、`make_sounds`、`do_draw_score`、`draw_walking_para`、
  `check_button`、`try_drop_bomb`、`test_bomb_shot`、`check_fall_hit`、`test_para_shot`、
  `bomb_shot_fx`、`explode_gun`）
  已从 span 壳推进到手写语义实现，
  逐条复现原指令的总线访问与周期；安装 idiom 层后 20k 差分仍为 0 mismatch。
- **数据层**：冷启动 `$42BC` 截取 5,633 个非代码字节；`--compiled --data` 跑 20,000 帧
  仍 0 mismatch，证明不依赖 ROM 镜像也能从冷启动状态完整运行。

## 全量注释反汇编

[docs/DISASSEMBLY.md](docs/DISASSEMBLY.md) 覆盖镜像中的全部字节：启动桩 `$1D00-$1FFF`、
游戏程序 `$4000-$73FF`（3,163 条编译指令 + 55 条未引用的重复文本例程 + 数据表/字符串）。
每条指令给出地址、机器码、助记符和本项目自行整理的中文语义注释；数据区以 `.byte` 列出，
已知表/变量标注用途。生成器为 `workshop/tools/gen_disassembly.js`，不转载第三方 listing 文本。

## 完成度与验收口径

- 并集覆盖已达 100%：`fuzz20k` + `immortal60k` + `hardland` + `bombhit` +
  `sabotage` + `sabotage_jumpdown` + `selfdestruct` + `paddles` + `flier` 九条带；
  每条带都用同一注入脚本对 golden 与编译版逐帧差分（0 mismatch）。
  注入只写 RAM（测试输入），不改变运行时语义。
- 语义模式层 49 个例程 / 13 个域，覆盖全部 96 个 JSR/JMP 可调用目标
  （仅启动桩与复制保护自毁例程按文档保留、运行期不执行）；
  `workshop/tools/check_idiom_coverage.js` 是这条完整性的回归闸门；
  例程目录见 [docs/ROUTINES.md](docs/ROUTINES.md)。
- 音频按原机 1-bit 扬声器语义还原：`$C030` 翻转时刻以 CPU 周期记录，网页端生成 48 kHz PCM
  并按同一 1.023 MHz 时钟调度（首次按键/点击后启动，`M` 静音）。
- 网页层最高分持久化不参与游戏差分：`workshop/tools/test_web_highscore.js` 覆盖 BCD 往返、
  低分不覆盖、启动恢复与 `R` 复位保留；20k 帧 compiled+idiom 差分仍为 0 mismatch。

## 版权卫生

游戏 ©1981 法人作品：**镜像/二进制不入库**，美术/数据仅构建期抽取为 JS 表；
McFadden 的注释清单无开源许可，本项目只采纳其事实结论，不转载原文。
本目录内容为个人技术研究与学习用途。
