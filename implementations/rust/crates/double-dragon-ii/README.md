# double-dragon-ii — 领域模型（ADR-005 P5，进行中）

回答的问题不是"原程序怎么执行"（那是已收口的 JS 语义模式层），而是
"**这个游戏的场景、实体、规则、流程是什么**"——用可读 Rust 表达：
`Game::tick()` = input → player → entities → scripts → collision → camera。

## 纪律
- **无 golden 不落地**：每条规则必须复现 `specs/gamediff/` 定义的 dd2-trace/v1
  golden（由零 ROM 的 JS 复刻运行时生产，可信度经 machine_xcheck 机器级差分传递）。
- **无证据不命名**：地址/语义只在 idiom 层 doc 或 bot 实战口径有出处时断言，
  其余留 `TODO(evidence)`。
- 运行时零 ROM；本 crate 不接触任何 ROM 字节。

## 现状（batch 1，2026-12-09）
- ✅ 领域词汇表：Pad/SceneMode/SlotState/WorldPos/Slot/EntityTable（出处见 domain.rs 注）
- ✅ golden 生产端：`workshop/tools/domain_trace.js` + `tapes/trace_play1.jsonl`（6000 帧实战带）
- ✅ golden 消费端：trace_golden.rs 3 测（解析/活性/状态字节证据域）
- ⬜ 规则：逐批落地，`tests/model_vs_trace.rs` 每批变绿一项
