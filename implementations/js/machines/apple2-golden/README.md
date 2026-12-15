# apple2-golden — Apple II golden 对拍共享资源

本项目（DD2 / Sabotage / Swashbuckler 等子项目）共用的 **Apple II 金色 oracle 工具层**。
定位：把「拿真机（apple2js 仿真）跑一盘 → 逐帧快照语义状态 → 与重制实现 diff」这条链路的
轮子收在一处，任何 Apple II 游戏都能复用。与 `../systems/apple2/hgr.js`（渲染器）分工：
那边管"怎么把 hires 页画出来"，这边管"怎么拿真机当 golden 并逐帧对拍"。

## 目录

| 路径 | 职责 |
|---|---|
| `setup_golden.sh` | **唯一** vendor 引导：克隆/播种 apple2js + cpu6502（MIT）到 `vendor/`，建 node_modules shim 与 esbuild 依赖。幂等；github 不可达时 `--seed-from <已有vendor>` 复制。`vendor/`、`node_modules/`、`build/` 均 gitignore。 |
| `tape.js` | **唯一** 确定性输入带工具（`makeTape`/`loadTape`；键 = Apple II ASCII，高位置位由机侧加）。 |
| `build-run.js` | 统一构建+运行入口：用 **esbuild(target es2019)** 把 `src/*.ts` bundle 成 `build/out.cjs` 再 `node` 执行。**为什么必须 es2019**：apple2js 的类字段在 esnext 下按原生字段语义初始化，`memE0_FF=[this.rom,…]` 会比参数属性 `this.rom=rom` 先求值 ⇒ `_pages[0][$FF]=undefined` ⇒ 一 reset 就崩（`_readPages[page].read`）。低于 es2022 目标让字段回到构造体内赋值、顺序与 Babel 一致。 |
| `src/userver.ts` | 共享 Apple II 机工厂：`makeSystem(diskPath)` → 装配 CPU+IO+MMU+ROM+DiskII，含 **`mmu.reset()` 必须在 `cpu.reset()` 之前** 的装配顺序修复（cpu.reset 先读复位向量 `$FFFC` 才回调 mmu.reset，首次读时 `_readPages[$C0-$FF]` 未建）。返回 `{cpu,io,mmu,disk2,latch,run,park,hiresHash}`。 |
| `src/record.ts` | 共享 golden 录制框架：`recordFrames(sys, frames, tape, opts)` → 在帧界 PC（默认 `$0C16`）注入 tape 按键 + 逐帧快照（字段由 `readers` 闭包给）+ hires 哈希，输出 trace JSON。 |
| `src/swash_record.ts` | **示例**：Swashbuckler（磁盘 boot 游戏）的 golden 录制器 —— 字段集=语义状态（分/命/姿态/站位/在场旗），配合 crack 盘使用。 |
| `xcheck.js` | 通用 trace 差分：两份 trace 按字段表逐帧比对，报告 mismatch 帧与首个分歧点。 |

## 用法（后来者）

```bash
# 1) 一次性：装 vendor（github 不可达时从已有 vendor 播种）
#    bash setup_golden.sh --seed-from <.../sabotage_js/workshop/vendor>
bash setup_golden.sh

# 2) 录制 golden（以 Swashbuckler crack 盘为例；盘文件不入库，走环境变量/参数）
node build-run.js src/swash_record.ts --frames 400 --out /tmp/golden.trace.json \
      --dsk /path/to/Swashbuckler_crack.dsk --tape /tmp/tape.json

# 3) 与重制实现 diff
node xcheck.js /tmp/golden.trace.json /tmp/ours.trace.json "[E8,ED,E9,C0,C1,C2,DE,RDE,R08,L9,L08,RCE,R09,LCF,L09b,C5,D5]"
```

## 踩坑记录（都已在工具内消化，别重复造）

1. **tsx 默认 esnext 类字段顺序** ⇒ 用 `build-run.js` 的 es2019 bundle，不要直接 `npx tsx` 跑用 MMU 的 harness。
2. **裸说明符 `@whscullin/cpu6502` 的 ESM 解析**：app CJS 目录下 `npx tsx` 可跑；包带 `"type":"module"` 时 tsx 文件模式会断（内层 `export * from './cpu6502'` 无扩展名解析失败）——统一走 bundle。
3. **MMU 装配顺序**：`mmu.reset()` 先于 `cpu.reset()`（见上）。
4. **磁盘引导**：DOS 3.3 经 DiskII 由 apple2js 标准 nibblizer 引导；等待游戏停驻再计帧（Swashbuckler 停驻 PC=$1B49 PRESS ANY KEY）。
5. **帧界**：游戏主循环每帧轮询一次键（Swashbuckler `$0C16`），一帧只认最后一个键；按键注入要“跨帧”，别在帧内短按。
