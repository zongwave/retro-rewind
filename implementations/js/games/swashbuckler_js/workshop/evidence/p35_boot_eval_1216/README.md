# P35 路由 (c) boot 评估：原始/clean-rip 盘可引导并逐字节复现 golden（2026-12-16）

**一句话**：`docs/ANALYSIS.md §3` 路由 (c) 此前标注"本环境未做 boot 评估"——本 P 完成评估并**达成**：
本环境 apple2js 动态取证栈（`implementations/js/machines/apple2-golden`，P8/P11 已用）可在**本会话离线**运行；
`(clean rip).dsk`（`do` 格式）与**原始 `Swashbuckler.nib`（`nib` 原始 nibble 格式）都能引导进实战**，
且按 `$0A8F` 帧界抓帧，**逐字节等于已入库的破解盘 golden（0/8192 全 12 帧）**，
clean-rip 与 nib 同帧也逐字节互等 ⇒ **路由 (c) 的 golden oracle 可从原始派生态盘独立复现，不依赖破解盘**。

## 判定清单（本会话实测）
1. **栈可离线**：`apple2-golden/setup_golden.sh` 已装（vendor=apple2js+cpu6502、esbuild、shim），`build-run.js` 直接可用；本 P 全程只读 apple2-golden（不写其文件）。
2. **clean-rip 引导 ✓**：`fmt=do` 挂载，快相 `run(5M)` 后 PC 落等待循环 `$1B49/$1B4C`（压到 `$1B4C`，见下），`waitGameplay` 进入实战；D-move 带抓 14 帧全出。
3. **原始 nib 引导 ✓**：apple2js DiskII `setBinary(..., fmt='nib', ...)` 原生接受原始 nibble（232,960B，`createDisk('nib')` 直解，不做再 nibblization）——**这是"原始盘盲 boot"能力首次实证**（P8 记录里 `/tmp` 时期 nibblization 曾疑非标准；本 P 用精确 `.nib` 转储 + `nib` 格式直接跑通）。
4. **逐字节复现 ✓**：D-move 带（`["D","",…]`，第 0 帧 D，P30 口径）→ 12 帧与已入库 `p25_renderhires_1215/golden/dv_hires_f00..11.bin`（破解盘 golden）**全 0/8192**；clean-rip==nib 全 12 帧也 0/8192；帧哈希与 P30 文档序列一致：
   `f00=70a14c2e…`(首帧空带) → `f01/f02=e6f65360…`(idle) → `f03/f04=b42f7ba1…`(D 移动首显+stale) → `f05+=a85f6d67…`(stable)。
5. **idle 带复核 ✓**：全空带抓 `f0=70a14c2e…`、`f1/f2=e6f65360…` 与破解盘 golden（dv_hires_f00..02）及 `p25_bgcross hr.hires_f0/f1` 逐字节全等。

## 相位伪影说明（为何改造等待循环停驻）
`swash_record.ts` 用 `parkTo(0x1b49)`（粗步进 `run(5M)` 后 `getPC()` 采样）等"PRESS ANY KEY"死等。
`clean-rip` 与 `nib` 在 `$1B49/$1B4C` 是**同一段** `BIT $C000 / BPL $1B49` 等待循环（游戏数据轨与破解盘逐字节同，P34），
只是本盘系引导相位比破解盘偏移 4 cycles——粗步进采样 100% 落在 `$1B4C` ⇒ `parkTo(0x1b49)` 必判超时。
本 P 的 `p35_boot_capture.ts` 把停驻改为**接受 `$1B49` 与 `$1B4C` 双相位**（fast-park + `waitGameplay` 的 onI 双址判断）即跑通；
`recordFrames`/`waitGameplay` 原本就是逐指令回调，双址判断天然兼容。**这是纯 harness 口径，非盘差异。**

## 复现命令（此目录；盘文件不入库，走参数）
```bash
# 前置：apple2-golden 已 setup（vendor+esbuild）
D='/tmp/a2fetch/Swashbuckler (clean rip).dsk'   # 或原始 nib
# 1) D-move 带（12 帧对破解盘 golden 全 0/8192 + clean==nib）
bash -c 'printf "[\"D\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\",\"\"]\n" > /tmp/swash_d_tape.json'
node ../../../../../machines/apple2-golden/build-run.js p35_boot_capture.ts \
    --dsk "/tmp/a2fetch/Swashbuckler (clean rip).dsk"  --fmt do  --frames 14 --out /tmp/p35_clean --tape /tmp/swash_d_tape.json --verify 1
node ../../../../../machines/apple2-golden/build-run.js p35_boot_capture.ts \
    --dsk "/tmp/a2fetch/Swashbuckler.nib"              --fmt nib --frames 14 --out /tmp/p35_nib   --tape /tmp/swash_d_tape.json --verify 1
# 2) idle 带（全空）：f0=70a14c2e, f1/f2=e6f65360（对 dv_hires_f00..02 / hr.hires_f0..1 全等）
node ../../../../../machines/apple2-golden/build-run.js p35_boot_capture.ts \
    --dsk "/tmp/a2fetch/Swashbuckler.nib" --fmt nib --frames 12 --out /tmp/p35_nib_idle --verify 1
```
`--verify 1` 自动对拍 `…/p25_renderhires_1215/golden/dv_hires_fNN.bin`（已入库 crack 盘 golden），PASS 即 0/8192。

## 与本 P 之前结论的关系
- P34 已钉：master↔clean 仅 472B（全在引导/目录/加载轨），**游戏数据轨 T04-16/T19-35 逐字节同** ⇒ 本 P 的
  "clean-rip/nib 与破解盘同帧逐字节同"是**同一次物理转储后代 + 同游戏数据**的必然结果，二者互为佐证。
- 本 P 把 `ANALYSIS.md §3` 路由 (c) 从"材料可及 + 未评估"推进到 **"可引导 + golden oracle 独立复现"**；
  未来字节级对拍工作流可用 `p35_boot_capture.ts`(clean-rip/nib) 或既有 `swash_record.ts`(crack) 任一生钉 golden。

## 文件
| 文件 | 说明 |
|---|---|
| `p35_boot_capture.ts` | 路由 (c) 复现器：do/nib 双格式引导 + 双相位停驻 + 逐 `$0A8F` hires 抓帧 + 自动对拍（apple2-golden 只读） |
| `README.md` | 本文件（判定 + 复现 + 相位伪影说明） |
| `SHA256SUMS.txt` | 本目录入库件哈希销账 |
