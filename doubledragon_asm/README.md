# doubledragon_asm — 双截龙 II（NES）arcade-js 路线复刻

ROM → JS 逐指令转写 + 自研全机模拟器，以 jsnes v3 为 golden oracle 做逐指令/
逐帧/逐像素锁步对拍。目标：可玩、且每个已执行例程都有"与 oracle 无差错"的机器证据。

## 结构
- `core/cpu/mos6502.js` — NMOS 6502（jsnes 并行总线时序模型，Klaus 功能测试 PASS）。
  含 translated-block 快速路径（见 LEDGER）。
- `boards/dd2/` — memory(总线+DMA+joypad+中断两代采样)/video(2C02 per-dot)/
  mmc3/apu/machine 组装。
- `tools/machine_xcheck.js` — 与 oracle 逐帧锁步对拍（状态 + `--buf` 帧缓冲逐像素，
  `--tape` 输入带，`--translated` 启用翻译层）。
- `tools/tr_gen.js` — 从 da65 反汇编取"代码/数据边界+入口标签"，用真 ROM 字节自解码
  生成 `translated/blocks.json`（按物理 PRG 偏移键控的预解码指令块，当前 10151 块/21931 条）；
  运行时证明执行过、但被 da65 误判成 `.byte` 的入口也建块。顺带做上面的 da65 静态对照。
- `tools/ledger.js` → `LEDGER.md` — 翻译台账 + 运行时命中证据（`--tape`/帧数可选）。
- `tools/window_exec.js` — PRG 可观测性三分法：某个 8K bank 是否被**映射**过、是否**执行**过
  指令、被映射时有多少字节被**读作数据**（`--reads`）。回答"某个 bank 命中 0%"到底是
  没映射、只当数据、还是真没走到，不能只看 LEDGER 一张表。
- `tools/int_split.js` — 剩余解释器指令归因（RAM 存根 vs PRG 未建块地址），
  把"tr% 为什么不是 100%"变成可核对的数字。
- `evidence/` — 上述两个工具的证据快照（含重生成命令行）。
- `translated/dyn_entries.json` — 运行时发现的块入口（`machine_xcheck --dump-entries`
  采集，回灌 `tr_gen.js` 再生成），把翻译执行覆盖从 ~85% 推到 99.9%。
- `tools/tr_render.js` → `translated/js/banks.gen.js` — 把翻译块渲染成**可读 JS 函数**
  （每条指令一行，带反汇编注释；语义在 `cpu.tr(op)`）。xcheck `--rendered` 让游戏
  直接由这些生成的函数驱动，仍与 oracle byte-exact。
- `play.html` + `dd2-bundle.js` — 浏览器可玩壳（`node tools/build_bundle.js` 重打包；
  在游戏根目录起静态服务器后打开 `/doubledragon_asm/play.html`）。
- `tapes/` — 输入带（脚本带 + 种子 fuzz 带）；`tools/make_tapes.js` 可再生成。

## 编译层（M1/M2：游戏逻辑 = 生成的 JS，运行时零 ROM 代码）
- `tools/compile_prg.js` → `game/gen/`：
  - `dd2.prg.gen.js` — **每条 6502 指令一个 JS 函数**（29177 个），操作数/地址/分支偏移
    全是字面量，运行期不取指、不译码；中断/帧尾在每条指令边界经 `c.edge()` 采样，
    与逐指令执行的 oracle 同一语义。入口集做**静态流闭合**（块落穿/分支目标/JSR 返回，
    覆盖 reset $FF85 中段这类反汇编无标签、动态轨迹抓不到的入口）。
  - `dd2.codeconst.gen.js` — 被编译代码字节的编译期常量镜像：内存镜像抹掉这些字节后，
    RTS 尾随助读等仍从这里取真值（数据，不是程序）。
  - `dd2.code.ranges.json` — 被编译的代码字节区间（抹零实验的抹除清单，58869 字节）。
- `tools/gen_romdata.js` → `game/gen/dd2.romdata.gen.js` — **数据镜像**（NES 头+CHR+PRG 数据段，
  代码字节已抹成 0xFF）。页面据此做到零 .nes 请求（M2）。
- `boards/dd2/machine.js enableCompiled()` — 装编译产物 + 抹除内存镜像里的 PRG 代码段。
  **抹零即实验**：`machine_xcheck --compiled` 的对照机（本机）里 PRG 代码根本不存在，
  仍与跑真 ROM 的 jsnes 逐帧逐像素一致 ⇒ 执行的是 JS，不是 ROM。
- `tools/compile_diff.js` — 编译产物 vs 裸解释器**逐指令**差分（含数据总线电平），
  默认抹零；跑 600 帧/输入带定位语义偏差用。
- `tools/rom_image.js` — **工具链零 .nes 依赖**的枢纽：从 romdata(数据段+CHR)+codeconst(代码字节)
  重建逐位相同的完整 ROM 图并以抽取期登记 md5 强制校验；全部测试/编译/分析工具经它取 ROM
  （优先级 `--rom 文件` > gen 重建；首抽引导文件**默认禁用**，空仓播种需显式 `--allow-bootstrap`）。`--restore out.nes` 可再生归档。
  实证：把 `../doubledragon/doubledragon.nes` 移走后 `machine_xcheck --compiled` 照跑 PASS。
  `.nes` 只在**首次抽取**时用到（`gen_romdata`/`compile_prg` 的引导路径）；重跑抽取链产物零 diff（幂等）。
- `play.html` / `../doubledragon_js/index.html` — 编译版可玩页（`node tools/build_bundle.js`
  重打包并同步两处）。
- 旧"翻译层"(`translated/`+`tr_render`) 保留为 oracle 侧的分析/对照设施，不是交付物。

## 验收判据（全绿才算数）
```
node _tests/_klaus6502.js                              # accesses=96241367
node tools/apu_xcheck.js 3000                          # APU 镜像对拍
node tools/machine_xcheck.js 3000 --buf                # 空闲 boot→title
node tools/machine_xcheck.js 3600 --buf --tape tapes/tape_script.json
node tools/machine_xcheck.js 3600 --buf --tape tapes/tape_fuzz.json
node tools/machine_xcheck.js 20000 --buf --tape tapes/tape_long.json
node tools/machine_xcheck.js 20000 --buf --tape tapes/tape_fuzz_long.json
node tools/machine_xcheck.js 3000 --buf --compiled
node tools/machine_xcheck.js 3600 --buf --compiled --tape tapes/tape_script.json
node tools/machine_xcheck.js 3600 --buf --compiled --tape tapes/tape_fuzz.json
node tools/machine_xcheck.js 20000 --buf --compiled --tape tapes/tape_long.json
node tools/machine_xcheck.js 20000 --buf --compiled --tape tapes/tape_fuzz_long.json
node tools/compile_diff.js 600          # 逐指令（含 dataBus），默认抹零
# 以上各加 --translated 再跑一遍：tr% 99.9 且仍 byte-exact
# 再加 --rendered：由 generated JS 函数(translated/js/banks.gen.js)驱动，仍 byte-exact
# 改核后重新采入口：跑长带加 --dump-entries，再 node tools/tr_gen.js && node tools/tr_render.js
# 口径核对（不改模拟器，只出证据）：
node tools/window_exec.js 20000 --tape tapes/tape_long.json --reads   # 映射/执行/被读
node tools/int_split.js 20000 --tape tapes/tape_long.json             # 解释器指令归因
node tools/ledger.js                                                 # 重写 LEDGER.md
```

## 已知限制（如实记录）
- oracle 与真机并非同源：jsnes 若干语义与 NMOS 真机不同（例：ISB 实为 SBC 语义、
  0x6C JMP (ind) 按 abs 处理——见 SPEC 表 jmpi 项、reset 走通用 7 周期序列）。
  本项目以"与 oracle 无差错"为验收线；与真机的差异在 README 层面承认而非掩盖。
- **ROM 取指的转写覆盖**：`tools/int_split.js` 显示 tape_long 20000 帧内 PRG(pc>=0x8000)
  解释器指令为 0，即这条长轨迹的每条 ROM 取指都由转写块执行；tape_script 3600 帧还剩
  22 条（同一 CPU 地址在另一种 bank 映射下落到未建块的物理地址，见 `evidence/int_split.txt`）。
  剩余的 tr% 缺口全在 `$07F0: STA $4000 / $07F3: RTS` 这个由游戏自己写进 RAM 的存根上——
  它没有 ROM 字节可转写，按设计留在解释器路径，因此 tr% 的天花板本来就是 99.9x%。
- **不是所有 PRG 都是代码**：16 个 8K bank 在验证轨迹内全部被映射过，其中 8 个执行 0 条
  指令（LEDGER 的 bank0/bank1/bank3 三个 16K 单元命中 0%），但 bank0/1/3 分别有
  830/489/2488 字节被读作数据（`evidence/window_exec_tape_long.txt`）。它们是数据窗口或
  本轨迹未走到的代码，静态转写照旧完成，只是没有执行证据。
- LEDGER 未命中块（深层关卡/未到达分支）只有静态转写证据，无执行证据。
  静态侧的交叉验证：`tr_gen` 把自解码结果与 da65 线性反汇编逐条对照，55135 条可比指令
  中 54952 条助记符同名，唯一差异分类是 `jmp/jmpi`×183（我们给 0x6C 起的名字不同，
  与 jsnes 的 abs 语义口径一致），label 游标 resync 0 次、无法解析行 0 次
  （`translated/meta.json` 的 `static` 段）。
- 帧缓冲对拍为 RGB 数值逐字节相等；音频不做采样级对拍（APU 走寄存器/状态镜像）。
