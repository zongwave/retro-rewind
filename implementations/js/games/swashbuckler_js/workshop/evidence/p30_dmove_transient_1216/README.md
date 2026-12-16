# p30_dmove_transient_1216 — D-move 过渡帧"双缓冲页"根因修复：JS↔golden 1:1 全量收口（2026-12-16）

## 一句话状态
P30 = **把 P26 遗留的"过渡帧洞"从根因上修掉**：旧单页 renderHires 把 D-move 过渡姿态(pose09)直接画进"可见页"，
产出 = 真机 **PAGE2 背面**内容 `788eebe7…`（离任一 golden 最小 37 字节）。本会话在 `js/game.js` 实现**双缓冲页模型**
（`w.hires.par/p1`），使 JS dfN ↔ golden fN 变为 **1:1 全量 0/8192**（含 f2/f4 stale 重复帧，P26 的 lag-1 口径收口）。

## 根因（三路证据互相咬合）
1. **probe_blit.ts**：$0A8F 每帧把 5 个 actor 的 blit 交替画进 PAGE1(#$20)/PAGE2(#$40)——**偶帧→PAGE1、奇帧→PAGE2**
   （f0→20, f1→40, f2→20, f3→40, f4→20…；2701 次 blit 全被页目标覆盖）。
2. **dump_1700.ts 双页真实 RAM**（$2000/$4000 各 8192B，落盘 .bin 的 sha256，见下）：
   - f01: PAGE1=`e6f65360`(idle)、PAGE2=`70a14c2e`(纯背景)  → 帧 f0 的 blit 落在 PAGE1（dump 滞后 1 帧）
   - **f02: PAGE1=`e6f65360`(idle 原样)、PAGE2=`788eebe7`(pose09 背面！)** ← 过渡帧 E8=09 把 blit 画进**不可见** PAGE2
   - f03: PAGE1=`b42f7ba1`(mov 首显)、PAGE2=`788eebe7`
   - f04: PAGE1=`b42f7ba1`(mov stale)、PAGE2=`a85f6d67`
   - f05+: PAGE1=PAGE2=`a85f6d67`（稳定）
3. **$1700 指针表**（ptr8/9/13 全帧序列逐帧稳定 27739/28142/30270，头 4 字节同）→ **排除指针别名**（
   #08 与 #09 是不同精灵帧，非"两姿态共用一个指针"）。

⇒ **golden 只抓可见页 PAGE1** ⇒ 画 PAGE2 的奇数帧对 PAGE1 不可见，PAGE1 保留上一可见内容 → golden 出现
两个连续边界重复同一内容（idle,idle / mov,mov / stable…）。JS 旧单页模型把 pose09 画进"可见页"⇒ 输出 =
背面 788eebe7，即 P30 洞。

## 修复（js/game.js，P30 双缓冲页模型）
`renderHires` 在调用方 world 上就地维护双缓冲：
- `w.hires.par` 偶 → 本帧画 PAGE1（返回刚画内容）并存入 `h.p1`
- `w.hires.par` 奇 → 本帧画 PAGE2（不可见页），返回上一次 PAGE1（stale 重复）
- **返回值恒为 PAGE1**（golden 口径）
- 快照语义（新 world 单次调用，p28/p29 renderState 走 par=偶）自然画 PAGE1，与旧行为逐字节一致；
  顺序语义（每 $0A8F 调一次的同源 trace）得到逐帧交替的法定 PAGE1 序列。
- `makeWorld`/`restart` 初始化/重置 `w.hires`。

## 物证清单（sha256 全量见 SHA256SUMS.txt）
| 文件 | 角色 | 来源 |
|---|---|---|
| probe_blit.ts | 每帧 5 actor blit 的页目标/pose/f9 探针（$0A15 读 $08C4、$0A57 读 $EB/$F9、$0A30 列循环入口） | 本会话（apple2-golden 只读运行） |
| dump_1700.ts | $1700 指针表 + 双页 hires 落盘（$2000/$4000 各 8192B） | 本会话 |
| capture_dm.ts | D-move 逐 $0A8F 语义帧 + 全页 hires 同帧对齐捕获器 | 本会话 |
| p30_cmp_pages.js | comparator：真机双页 pin + JS↔golden 1:1 全量 + 旧单页反证 | 本会话 |
| README.md | 本文档 | 本会话 |
| （/tmp 证据，不入库，sha 钉在 comparator + 本 README） | p30_1700.p1/p2_fN.bin（真机双页）、p30_blit.json（blit 探针）、golden dv_hires_f*.bin（p25 归档） | 本会话运行物 |

### 关键 sha256 钉值（dump_1700 落盘 .bin，非 JSON 的 FNV 字段）
- real PAGE1 f2 = `e6f65360…`（== golden f2 == idle；可见页过渡帧未变）
- **real PAGE2 f2 = `788eebe7a15b7a86925b3ffdced8c30925d7dce16a59e7722cf398246f736607`（过渡 pose09 背面）**
- real PAGE1 f3 = `b42f7ba1…`（== golden f3 == mov 首显）
- ⚠️ dump_1700.ts JSON 的 `p1sha/p2sha` 是 FNV-1a 32bit 去重字段（不可信：f1 的 `dce29388` 实为
  `788eebe7…`）；一切以落盘 `.bin` 的 **sha256** 为准（comparator/README 均钉 sha256）。

## JS 对拍结果（p30_cmp_pages.js，全部 PASS）
```
[1 DUAL-PAGE]  PAGE1 f2 pin==golden f2（可见页保持 idle）；PAGE2 f2==788eebe7 开头（背面）  OK×3
[2 FIXED-1:1]  df01..df11 ↔ f01..f11 逐帧 0/8192（f2/f4 为 stale 重复帧）→ 全量 1:1      OK
[3 OLD-BUG]    legacy(每帧重画) df2 输出 == 真机 PAGE2 f2（788eebe7… 字节级命中），
               离任一 golden 最小 37 字节；legacy df4 已提前出现 stable(a85f6d67) = lag-1 症状 OK×3
```
主证逻辑链：修复后第 11/11 帧逐字节命中 golden（0/8192）；真机 PAGE2 f2 == 旧 JS 的 df2 输出（字节级），
证明"旧模型画的就是背页"；反证档把洞复现为 37 字节（与 P25/P28 量级一致）。

## 回归门（P30 改动后全绿）
- `_smoke.js` → PASS hash=`a779d9c3`（play 路径不用 renderHires，基线不变）
- `_flowsim.js` / `_fx.js` / `_tone.js`(bursts=[5,2]) / `_bot.js`(27 跑 0 掉命) → PASS
- `zp_page_audit.js` → PASS（__zp 遗留 #2 量化记录口径不变）
- `p28_cmp_right3.js` → PASS（FIXED 0/8192，snapshot 语义不受影响）
- `p29_cmp_facehug.js` → PASS（FIXED 0/8192 + IDLE 配对 + 增量全等）

## 运行方法（取证可重放）
```
# 真机取证（apple2-golden 只读运行；dsk 需自行提供绝对路径）
node ../../../../../machines/apple2-golden/build-run.js probe_blit.ts  --frames 14 --out /tmp/p30_blit --dsk "<dsk>" --tape /tmp/swash_d_tape.json
node ../../../../../machines/apple2-golden/build-run.js dump_1700.ts   --frames 14 --out /tmp/p30_1700 --dsk "<dsk>" --tape /tmp/swash_d_tape.json
# JS 对拍（本目录）
node p30_cmp_pages.js
```
tape=`["D","",…]`（20 帧，第 0 帧 D 键）见 /tmp/swash_d_tape.json；golden 基准 =
`workshop/evidence/p25_renderhires_1215/golden/dv_hires_f*.bin`（P25 归档）。

## 纪律
- 本会话仅改 `js/game.js`（P30 双缓冲 + 导出 renderHires/hiresOff）+ 新增本证据目录；`gen/sprites.gen.js`、
  apple2-golden 未动（只读运行）。
- 写域=`swashbuckler_js/**` + `HANDOFF-Swashbuckler.md`；sab_commit.sh 唯一提交路径。
