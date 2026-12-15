# P28 Verdict — renderHires/drawPose `sheet[pose & 0x1F] → sheet[pose]` 直查修复（2026-12-15）

## 结论（三档，exit 0）
对拍脚本 `p28_cmp_right3.js`（读本目录 trace + golden，代码 = 当前工作树 `js/game.js`），
以 golden `f0013_p20.p1.bin`（archive crack.dsk 实时真渲染抓帧，POSE=0x20）为基准：

| 档 | 基准 | 失配 | 判定 |
|---|---|---|---|
| [FIXED] 修复后 sheet[pose] 直查 + pos 钳位 $1E | golden f13 (53db84e7…) | **0/8192** | 修复正确 |
| [OLD-BUG] 反事实 sheet[pose & 0x1F]（0x20 误拆成 sheet[0]）| 同 golden | **104/8192** (firstIdx=839) | 原 bug 真实、修复必需 |
| [unclamped] 直查但 pos 原始 0x20 未钳位 | 同 golden | **89/8192** | 钳位（$0B43 上界 $1E）是独立必要组合项 |

三档相互印证：修复后与 golden 逐像素零差；反事实旧代码显著失配证明 P28 确有修复价值；
未钳位档居中失配证明 pos 钳位单独成立（P26 已建模，与 P28 直查互补，缺一不可）。

## golden 锻造来源（可复现）
- 源盘：`archive/Swashbuckler_crack/Swashbuckler_crack).dsk`（已 gitignore，不入库；§15x 确认即 golden 源盘）。
- 脚本：`p28_forge_r.ts`（`P28_FORGE_DRAW=12`、`P28_RPOSE=0x20`、pos poke 0x20；$0B43 物理钳位会在
  抓帧前把 pos 钳回 $1E，故对拍侧 FIXED 档也按 pos=$1E 复现）。forge 写入 /tmp，归档件由 /tmp 拷贝。
- trace `p28_forge_r_trace.json`（24 行）：f12 `RCE=0x80 R09=0x20 R08b=0x20`（右低位在场、pose/pos=0x20）；
  f11/f13 为锻造前/后帧。golden 帧内容两两相同（f11==f12=e6f65360…／f13==f14=53db84e7…）。

## 归档 sha256
| 文件 | sha256 |
|---|---|
| p28_cmp_right3.js（归档版，相对路径 ROOT 三层，可复跑）| 813f0cc72a42053028a3703657b7185b9bdf7cbd23b1d79d0a602ffbd7bea497 |
| p28_forge_r.ts（锻造抓帧脚本）| 9db244367b0672eba1a21cbd5ac6e3e264d0730fbcd8b7e948c5c34b036e7d5a |
| p28_forge_r_trace.json（RPOSE=0x20 运行 trace，24 行）| 6787c0acfd04e651df72921b57eb943e3ffff37acce52b290f640f2dcf3e10ef |
| p28_forge_r_hr/f0011_p1f.p1.bin | e6f653603cf3dd0c8d076322186bb17f3a2c53430fb6bf58a663f9e88e68e983（= p27 golden f1）|
| p28_forge_r_hr/f0012_p20.p1.bin | e6f653603cf3dd0c8d076322186bb17f3a2c53430fb6bf58a663f9e88e68e983（同 f11）|
| p28_forge_r_hr/f0013_p20.p1.bin | 53db84e78e747a87501cffdbd1f9982422e09edef019612bd91c948e3dfc96b8（主对拍 golden）|
| p28_forge_r_hr/f0014_p20.p1.bin | 53db84e78e747a87501cffdbd1f9982422e09edef019612bd91c948e3dfc96b8（同 f13）|

## 代码改动（js/game.js，2 行注释+替换）
- `drawPose`：`sheet[pose & 0x1F]` → `sheet[pose]`
- `renderHires`：`sheet[pose & 0x1F]` → `sheet[pose]`
- 语义：低姿态字节 0x20–0x22 原字节直查，避免被 &0x1F 误拆成 0x00–0x02（玩家 idle 姿误渲染）。

## 回归门（game.js 改动后已全部复跑 PASS）
`_smoke` hash=**a779d9c3**（未漂移）、`_flowsim`（含低位生物贴脸四条）、`_fx`、`_tone [5,2]`、
`_bot` 27 runs 0 掉命、`p27_compare.js` D-move renderHires **0/8192** + idle **28/28**。
