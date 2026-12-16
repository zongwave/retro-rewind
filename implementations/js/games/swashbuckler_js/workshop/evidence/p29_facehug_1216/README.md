# p29_facehug_1216 — 左低位生物贴脸钳位 golden e2e：死亡会话物证恢复 + 就绪配方（2026-12-16 本会话）

## 一句话状态
本文件 = P28 后唯一未闭环项"低位生物贴脸钳位 golden 帧 e2e"（HANDOFF §16o 遗留，用户门控"另开会话做"）的**前置物证恢复**：
前会话（512K 溢出）已在 `implementations/js/machines/apple2-golden/src/` 写下 3 个贴脸锻造/记录脚本（untracked、未入库），
并在 `/tmp/p28_forge_hr/` + `/tmp/p28_forge_trace.json` 实际跑过一次**锻造已生效**的诊断抓帧——全部未经归档即死亡。
本会话把它们**只读快照**进 swash 证据树（apple2-golden 原件未动），并完成运行物定性，使授权会话可**一键续做**。

## 物证清单（sha256 见 SHA256SUMS.txt）
| 文件 | 角色 | 来源 |
|---|---|---|
| forge_leftlow_facehug.ts | 左低位贴脸锻造抓帧（da=2，poke $09CF/$08D3/$09D3/~~$09DA~~【笔误已复核，见 §笔误复核】） | apple2-golden/src/p28_forge.ts 快照 |
| forge_leftlow_diag5.ts | 逐 tick golden 记录器（PC $0C13 注入 tape；$0A8F 抓语义+hires 窗口） | apple2-golden/src/p28_diag5.ts 快照 |
| forge_leftlow_pcprobe.ts | PC 计数探针（定位键盘轮询 vs 页交换） | apple2-golden/src/p28_pcprobe.ts 快照 |
| golden/f0011.p1.bin | **左低位贴脸 golden 候选帧**（sha ec924ef1…；比 idle 多 34 非零 px，全在玩家列 c14-19 / y112-123） | /tmp/p28_forge_hr/ 恢复 |
| golden/f0009|f0010.p1.bin（+全部 .p2） | 全程==idle golden e6f65360…（=p27 golden f1）→ **验证 dump 通道忠实** | 同上 |
| trace_p28_forge.json | 40 帧全 semantic 字段（f10 贴脸态落定；f11 $09DF 0→1） | /tmp/ 恢复 |

## 恢复运行的定性分析（勿重跑，直接采信）
- **f9 → f10**：poke 落定 —— `LCF=0x80（在场）`、`$08D3(L08b)=0x0E（=ED 0x10−2，贴脸）`、`da=2`、`$09D3(L09b)=0x21(LLOW_A)`、`ED=0x10`、`E8=0x08(IIDLE_R)`、`R08=0x1E`、`L08=0x01`、`n4=[script idx]`。
- **f11**：`$09DF(DF)=0→1`（$154A 贴脸打掉 L 键计数），随后 `LCF→0 / $08D3→0 / da→16`（贴脸后低位生物在场被移除）。
- **f0011.p1**：比 f0010.p1（=idle e6f65360…）**+34 新增 px、0 擦除、11 改写**，全在 c14-19 × y112-123 —— 即"低位生物被 blit 在玩家贴脸地面位"的那帧（页交换/帧号 lag 同 P25/P28 纪律：poke 帧 f10 → 可见帧 dump 于 fr=11）。
- **f9/f10==e6f65360…**（已知 idle golden f1）→ 锻造 dump 通道与既有 golden 源盘逐字节一致，可信。

## JS 对拍重放状态元组（= f10 trace，供 comparator 喂 renderHires，同 p28_cmp_right3.js 模式）
```
z = { $E8:0x08, $ED:0x10, $00E9:0x80, $08DE:0x12(RDE), $08D0:0x1E, $09CD:0x00, $09D1:0x??(L9), $08D1:0x01,
      $09CE:0x00, $09D2:0x??, $08D2:0x1E,   // 右低位不在场
      $09CF:0x80, $09D3:0x21, $08D3:0x0E,   // ★左低位贴脸态（f10）
      $08DA:0x02 }                           // ★左低位距离（$08DA；forge 的 poke(0x09da,…) 系笔误——已复核，见 §笔误复核）
assert(renderHires(w) vs golden/f0011.p1 == 0/8192)
```

## 坐标口径注记（2026-12-16，P32，闭合遗留③；§16u 的 c/y 均为屏幕坐标）
- **README/§16u 的 `c14-19 × y112-123` 是屏幕坐标**（Apple II HGR page-1：列 c=0..39 每字节 7px 一个字节列，行 y=0..191）。
- comparator `p29_cmp_facehug.js` 早期 [3] 输出曾打印 `差集列域=[32,33,34,35,38,39]  y 范围=[y4,y28]` —— 那是**对 8192B 线性文件偏移做的直接位分解**（`i&39`、`(i>>6)&7`…），因 `hiresOff(y,c)=(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+c`（js/game.js:1048）的 0x400/0x80/0x28 步长**不是** 2 的幂，该位分解**不构成** (c,y) 屏幕坐标，属历史欠标注，勿再引用那组数字当屏幕坐标。
- **已修正（本注记版本）**：comparator 改经 `hiresOff` 逆映射（0..191×0..39 全枚举反查表）逐字节换算，[3] 现直接打印并断言 `★屏幕坐标 == c14-19 × y112-123`（exit 0 证），与 §16u/README 完全一致；原"偏移低6位域"仅作文件偏移分解展示并显式标注"非坐标"。
- 校验：`node p29_cmp_facehug.js` 退出 0（screenSet 断言 + 原 4 档断言全绿）；SHA256SUMS 为本注记后 comparator 重算（见 §注）。

## 授权会话操作书（**用户明确启动后另开会话执行**；本会话不越门）
1. 【已复核，2026-12-16】forge 的 `poke(0x09da,…)` 是**确认笔误**：`$08DA`=左低位生物距离（game.js:214，r0B43 每帧 `$08DA=(z.$ED-z.$08D3)` 派生），`$09DA`=右人形停顿倒计时（$15DA，r1071 节拍计数器，game.js:312-319）——p12 表格注）；但因 $08DA 系 r0B43 渲染时从 $08D3 位置重算派生、且 poke $08D3 已确立贴脸位置，该 poke **零渲染影响**（纯冗余 NOP）。**无需再修**；若要加固可删该行。另：可把 `FORGE_DRAW` 微调使贴脸态跨 **2-3 帧**（便于 0/8192 多帧佐证；现有仅 f0011 单帧 blit）。重跑 `src/swash_record.ts --boundary 0a8f --hires-dump` 口径或 `npx tsx forge_leftlow_facehug.ts`。
2. 写 comparator（模板=p28_pose_direct_1215/p28_cmp_right3.js）：喂上表元组 → renderHires → 对 `golden/f0011.p1.bin` 逐字节，目标 **0/8192**；反证档 [OLD-BUG sheet&0x1F] / [未钳位 pos] 应显著 >0（同 P28 三档互证）。
3. 回归门：`_smoke`（hash 基 a779d9c3 不动）+ `_flowsim`（含低位贴脸四条）+ `_fx` + `_tone [5,2]`。
4. 证据归档 + sab_commit.sh 提交推送（写域=swashbuckler_js/** + HANDOFF-Swashbuckler.md）。

## 纪律
- 本会话仅**只读快照恢复**（apple2-golden 三原件为别人运行物，未改未动；/tmp 原物即归档后任 /tmp 清理）。
- 新跑 golden 抓帧 + 对拍验证 = 用户门控动作，需用户明确指令后另开会话；本会话未执行。

## §笔误复核（2026-12-16，纯只读一审定）——$09DA→$08DA 距离字段笔误：确认成立、零渲染影响
- **判据来源**：js/game.js makeZP 脚注 + r0B43 + r1071（同仓真源，非 forge 自述）。
- **语义错位**：`$08DA`=左低位生物距离（r0B43：`z.$08DA=(z.$ED-z.$08D3)&0xFF`）；`$09DA`=右人形停顿倒计时（$15DA，r1071：`if(z.$09DA&0x80){z.$09DA--;…}` 及 `z.$09DA=k>=0x0C?0x82:…`）。forge 注释自称"$08DA 距离快照一致"，实际 poke 落在 $09DA。
- **零影响论证**：真正的贴脸 Golden 帧 f0011 由 poke `$09CF=0x80`（在场旗）+`$08D3=ED-2`（位置）+`$09D3=0x21`（姿态）驱动；$0A8F → r0B43 渲染前用位置**重算** $08DA，forge 的 $09DA 写入既属错字段、又被派生覆盖 ⇒ 对 0/8192 对拍无任何作用；恢复物证定性（f0011 比 idle +34px 全在 c14-19×y112-123）不依赖此 poke，**结论不变**。trace 的 da 字段自始从 `$ED-$08D3` 实算（正确语义）。
- **处置**：README/操作书不要求返工；可选加固=删掉该行即可。facehug e2e 执行仍=用户门控动作。

