# P48 k≥5 双开支 golden 覆盖（2026-12-18）—— 根因 E 归因结案 ✅

## 结果（p48_cmp_out.txt，可复跑）
- **字段域 1876/1876 全等；页面域 1876/1876 b1+b2 各 8192B 零字节差；tick 域 559/559 全等**。
- **判据达成**：全部 blit 字段中 255 出现=0（级联尾 `jsr $0B43` 的 BMI 回边把回绕值全部归 0）；
  两个 n=6 事件 blit#1096/#1276 现场 L08=$00（钳位前真值）→ 下一拍 $0A8F 的 $0B43 才升 1。
- 意外收获：**三条命耗尽→GAME OVER 全序列**首次进 golden 并在双页/字段/tick 三域全等（带尾无键送命段）。

## 根因 E（本 P 的引擎修复，js/game.js r0B43）
旧模型把 $08D1 的「bmi 归正环」和「下限 1」当顺路两段；$0BB9-$0BCA 反汇编+golden 实锤＝**互斥分支**：
`LDA $08D1 / BMI $0BC2`（负→直接 INC，跳过 CMP 下限）；`$0BC8 BMI` 回边也只回 INC。
⇒ 负值 INC 到 bit7 清零恒落 $00 即完，下限只处理"非负且 0"。p47e 无回绕现场所以测不出（其 k<5 现场 0→1 两读等价）。

## 素材链（全部可复跑）
- `gen_tape_k5.js`：自含探针版带生成器（从仓库 js/game.js 现做临时副本挂 `w.__k5ev`），
  输出 366 键带＝本次采集实际所用（复现校验 IDENTICAL）。预测三事件 K5=6/7/8（n=6,n=6,n=5）。
- 采集（**半成品勿引用**）：`capture_kill3.ts`（p47 目录）跑至游戏结束后停驻 $1B49（park），
  数据早已齐，本次手动叫停。**P48b 已修工具**：真凶是 `onI` 的 `return true` 根本不会中断 `stepCyclesDebug`
  （mini 复跑实证 ticks=915 不停）⇒ p47e 的 1041=240+801 之谜＝**当年实为墙钟收尾**。
  现已改 stopReq 标志+外层 break，并加 park 停止（带尽+pc∈{1b49,1b4c}）；mini 验证 done=true 干净退出。
- golden（/tmp，不入库）：`p48_k5.json`（1876 blit）+ `p48_k5.ticks.json`（560）+ `p48_k5.b1_f{0..1875}.bin/b2_*`。
  **注意**：/tmp 里 b1/b2 文件共 1892 个/页，index 1876..1891 系 12-17 中断残尾，不属本 golden（cmp 按 JSON 计数自然不碰）。
- 对拍：`node p48_cmp.js`（cmp6 参数化变体：GOLD=/tmp/p48_k5、TAPE=/tmp/p48_tape.json，含 P48 专项押注）。

## 输入指纹
```
d16bcb0a62bf9a8c86239b083779473b08cdca92ab1532b85d4b884a63b14922  /tmp/p48_k5.json
59ed66687bc643e21875f47e4e45be403f9272855ff505a38043b2d65b7f4af0  /tmp/p48_k5.ticks.json
f2878dd31abc694a60eca6d98784d27824ea09bd79bc05f82e058a4b02dbc3e7  /tmp/p48_tape.json
852198e466ab6e8afbcc75c3e0a54362e3b0bf26a00d152926fa14f303719c55  /tmp/swashld/Swashbuckler_crack.dsk
```

## 预演事实（JS 侧，种子无关——引擎无 RNG）
- bot 长跑 K5 可达 18（120k 帧）；**K5=13 是死值**（$19D5 里程碑入场即 ++）；n=2 档需 K5≥20，实机时长不可行，放弃。
- 实际收录档（golden 内 K5++ 至 8 封顶，玩家带尾无键阵亡）：**n=6（k=6,7 两事件＝wrap 判据事件）＋ n=5（k=8 单事件）**；
  n=4/3/2 档未覆盖（与 n=5/n=6 同段代码仅成对数不同，风险低，留待后续"能续命"的长跑带）。

## 回归门（引擎改动 r0B43 后全绿）
smoke hash=037d707d 零漂移（轨迹不经 wrap）｜flowsim｜fx｜tone[5,2]｜autoplay8｜bot27 零掉命｜browsim rc=0｜
p30 0/8192｜**p47e 复跑仍三域 0**（其 K5≤2 无 wrap，勘正对其恒等）。
