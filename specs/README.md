# specs/ — 跨语言共享的数据契约

JS↔Rust 之间唯一该共享的东西：格式与夹具，而非实现。

- `tape/`      —— 输入带格式与帧边界契约（`tape/TAPE.md`，原 docs/TAPE.md）
- `golden/`    —— golden 产物与 digest 口径（待从两侧工具文档提炼升格）
- `snapshot/`  —— 机器状态快照与序列化口径（fnv/Snapshot 形状）
- `evidence/`  —— 证据件命名与 MANIFEST 规范（待升格）

新增契约须版本化 schema；改动契约=双语言门禁全绿才准落库。
