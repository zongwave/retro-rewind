# P5b133 编译表叠层暴露账（历史量具 own/orig 复查）

## 0 判定式（沿用 p5b132 段①）
虚增 ⇔ 站点∈own ∧ 窗口内有 reset ∧ 该站复位后有执行。
本账逐件配三味药：站点类＝`p5b133_compiletable_class2.json`（工具 `p133_compiletable_class2.js`）；
窗内复位＝`p5b133_reset_window_audit.json`（工具 `p133_reset_window_audit.js`）；
复位后执行＝产物自带的自证腿（下表第 4 列注明由谁承重）。

## 1 裁决表

| 工具 | 挂钩形态（逐件读码） | 站点类 class2 | 窗内复位 audit | 裁决 |
|---|---|---|---|---|
| p114_meter_probe | boot() 内 hook() 现包，orig=cpu.compiled[ph]，无护栏 | 17 own／4 orig | 三条 run 窗全 0（bossinj 23850..27850·24450、play1 3300..3800，注入带 bot+poke 无复位字段） | 第二味药缺 ⇒ 数字不虚增，无需重录 |
| p120_remap_trigger | 同形，无护栏 | 9 own／3 orig | 10 份产物窗全 0（窗均 ≤6000 帧；L12 复位在 48584、bossinj 在 34214，均在窗外） | 同上 |
| p122d_probe | boot() 内 hook()，无护栏 | fine $0x10332=own；head $0x10318=orig | p5b122_runs 窗含复位（bossinj 34214∈[2500,60000)；L12 48584/82110∈[0,100000)） | 虚增已发生；其件头注记已录嵌套计数 l12:633=266+2×119+3×43，真值结算在 p5b122_eq5_window_ledger §1d。本批补上静态腿（fine=own、head=orig 与注记「head 在 idiom 壳格每 boot 重建」相互独立吻合） |
| p122e_retire_ring | boot() 内包，无护栏；嵌套即设计观测点 | fine=own；head=orig（同站点） | 窗含复位（同上） | 产物自证承重：EVENTS 逐 boot 记 head_dep/fine_dep 深度、CNT 按 boot\|key 分段、fine_retire 走 onEnd（不经钩）＝真值 |
| p126b_bypass_trace | **勘正：静态筛查误判真暴露。** wrap()（p126b:34-39）带 MYWRAP(WeakSet)＋CLEANF 双护栏，orig∈MYWRAP 时回退 CLEANF 原件 ⇒ 与 p123c 同形＝免疫 | fine=own；head=orig | b_play_l12 窗 [0,100000) 含 48584/82110；b_bossinj 含 34214 | 免疫；产物自证：b_play_l12 totals head_hook==head8==428、fine_hook==fine8==428、identities_fail=[]（boots=2） |
| domain_trace.js 九站（领域线自报） | wrap() 无重入护栏 | 9 站全 orig | ——（带侧问题在领域线） | 该类下复位后再包只包到共享原件 ⇒ 不虚增。失败模式反向：若挂一次后复位不重挂，复位后 K/T 丢计（少计非多计）。两问（每 boot 是否重挂／窗内是否有复位）归领域线自查 |

## 2 class2 口径
- 基线对账：与已入库 p5b132_compiletable_class.json 的 boot2_class 逐 tag（34/34）相等＋tableSharedAcrossBoots 断言，写进工具、不等即抛 ⇒ 扩站未动旧分类。
- 扩站 41 tag、去重 41 站（36 新站：p114 21＋p120 12＋p122d/e/p126b 共用 2＋domain 新增 8＋别名 3——kern9E38/10318/10332 系基线或同件重复）。
- sites[].class 对别名 tag 仍为 null（承 p132 语义），新增 classResolved 按 ph 解析。

## 3 audit 口径与射程
- 323 件 evidence json：235 件解析出带引用∪窗口；86 件无带无窗（静态件/表件）；41 件窗内有复位；59 件 windowUnknown（有带引用但无 from/frames/window 形态——含按带命名的 pin 件；保守判未知，不猜）。
- sha 形态带名（p115 一族 19 个引用）按 tape 文件内容 sha256 前缀解析，全部解析到唯一文件；解析表见 audit summary.unresolvedTape（空）与 records[].tapes[].resolved。
- 窗口一律前缀窗（from=0 起），与 tape.resets 帧号同口径；只按字段形态解析，键名不合形态即漏，漏者记 unknown。
- 审计件自身与 class2 件按 schema 排除（防自引用计数漂移）。

## 4 p131 探针登记（provenance 收口）
- p5b131_gate_ledger §B 引用 tools/p131_tmp_probe.js 的读数而工具未入库，本批登记（工具字节即产出字节，未改一字）。
- 复放 L06 [26100,26400)：tail 115／ok 115（前驱全 ph$0a0dc）／bad 0 ＝与 §B 读数逐项相等 ⇒ p5b133_probe_tailpred_L06short.json。

## 5 电池复放
- p130 电池在 P5b132 树上复放（2026-12-17T20:04:15Z）：BASE_RED=0／CAUGHT=6／MISSED=0，六条老突变全部仍咬合 ⇒ P5b132 无需勘正。件＝p5b133_battery_p130_replay.md（driver p130_battery.sh sha256(12)=d1dafe47c8f0、量具 p130_d1_writer.js sha256(12)=005872ab2414，两字节均＝入库字节）。

零规则：不命名 R-MOVE-2/3、Game::tick() 不接、不新增 Rust 事实；rust/specs/tapes/idiom/machines 零触碰。
