# golden 契约（待升格）

现状：golden JSON 解析/digest(fnv)/env 辅助已收敛于 `implementations/rust/crates/testing/rr-testkit/`；
JS 侧对拍器在各 workshop/tools。P2/P3 后把双方共同消费的 JSON 字段与
digest 算法逐字节口径写入本目录 schema。
