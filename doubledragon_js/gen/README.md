# gen/ — 最终 JS 代码落盘（与 dd2-bundle.js 内容同源）
- dd2.prg.gen.js   游戏逻辑本体：39,210 条 6502 指令逐条编译成的 JS 函数（每指令一函数）
- dd2.romdata.gen.js 数据资产表：CHR/关卡/调色板等（base64；代码字节已抹 0xFF，程序不在此）
- dd2.codeconst.gen.js 代码字节助读常量表（运行时不需要，仅调试对照）
- dd2.code.ranges.json 代码区间清单（抹零依据）
生成器与验收体系在同级 workshop/（tools/compile_prg.js + _tests + tapes；game/gen 为其符号链接）。
