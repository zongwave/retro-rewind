# games/ — 游戏本体：领域资料与原始证据

每个游戏一个垂直孤岛：`<title>/{evidence,assets,docs,README.md}`。
证据链（反汇编、带、台账、审计）归属游戏本身，与实现语言无关。

**现状（P2 后）**：证据链目前随实现一起位于
`implementations/js/games/<title>_js/`（内含 workshop/ 验证车间、evidence/、docs/），
不为目录整齐重组内部结构。本目录是**语言无关的领域资料归属位**：当某个游戏的
证据/领域资料需要脱离 JS 实现单独长期保存（例如 P5 领域模型阶段、或换语言实现后），
再按 `<title>/{evidence,assets,docs}` 渐进归位，旧路径引用留作历史文献不改写。
