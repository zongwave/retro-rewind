# workshop — 双截龙 II 复刻的工具链与仿真验证车间

本目录是 `doubledragon_js/`（交付物）配套的**工具与仿真验证子目录**：
ROM → 汇编 → JS 逐指令编译流水线 + 自研 NES 全机模拟器，以 jsnes v3 为 golden
oracle 做逐指令/逐帧/逐像素锁步对拍。`game/gen` 是指向交付目录 `../gen/` 的
符号链接——**gen 表只有一份，就在交付目录里**。原 ROM 母本已删除：`tools/rom_image.js`
从 gen 表重建逐位相同 ROM（md5 `b83eaf48d6047101ad604c830ba44e3a` 强校验），
oracle 拿到的仍是原 ROM 的每一比特。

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
- `LEDGER.md` — 翻译/编译台账 + 运行时命中证据（历史上由 ledger.js 生成）。
- `evidence/` — oracle 侧分析工具（window_exec/int_split，已随瘦身移除）当年产出的
  证据快照（含重生成命令行）：bank 的映射/执行/读数据三分法、解释器指令归因。
- `translated/dyn_entries.json` — 运行时发现的块入口（`machine_xcheck --dump-entries`
  采集，回灌 `tr_gen.js` 再生成），把翻译执行覆盖从 ~85% 推到 99.9%。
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
- 可玩页=**上一级交付目录** `../index.html`；`node tools/build_bundle.js` 重新打包
  只写唯一一份 `../dd2-bundle.js`。
- `translated/` 仅保留编译输入（blocks/meta/dyn_entries.json）；旧"翻译层"渲染工件
  （banks.gen.js）与 tr_render/window_exec/int_split/ledger 分析工具已瘦身移除，
  历史在 git tag `dd2-workshop-final-20261202`。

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
# 改核后重新采入口：跑长带加 --dump-entries，再 node tools/tr_gen.js
# 口径核对（不改模拟器，只出证据）：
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
