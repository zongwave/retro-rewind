# Rust 实现区（P3 迁入点）

当前为仓库根 `rust/` cargo workspace（apple2-core/apple2-native/
sabotage{,-native,-semantic,-wasm}/rr-testkit）。P3 整迁并调 workspace 路径，
crate 名与内部结构不动，迁后 fmt/clippy/test/wasm 构建全绿。
