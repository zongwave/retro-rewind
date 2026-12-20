# P5b153：census inRoster/inAlias 旗标勘正（零规则批次）

现象（P5b152 表内登记的旗标疑点）：`p5b147_run_*.jsonl` tail.census 里 `192c5`（真写 ph$192c2＝名册站）挂 `inRoster:false`。

定性（三条独立核查）：
- 根因：`p147_w4a5_sites.js` 的 census 键＝`cpu.physOf(cpu.pc)` 于 bus.write 时刻＝onEnd PC，而 `SITE_PH`/`ALIAS_PH` 以指令起始 ph 为键 ⇒ 对全部 3 字节写手恒 false（不是 192c5 特有）。
- 承重面无恙：`p147_summarize.js` C0 用自带 `ROSTER`/`ALIAS` 集合（键＝ph+3，两侧同尺）与 BOOT={1fd7d}，不读旗标；「名册外 writer 0」闭合与该旗标无关（P5b147 的 C0 注释「站点+3∪别名+3∪bootfill」与此一致）。C0b（P5b151）两侧同用起始 ph，内部一致，亦不读旗标。
- 另一同名旗标：`p97_dist7_channel.js` 的 inRoster 是 p83 名册（语义名册）成员旗标，与 p147 写手名册同名不同物，勿混引。

处置：旗标改由 `back.c`（真写指令起始）推导＝与指令长度无关；语法自检过。九个金样 run 件不重生（sha 已钉入 p5b147_checksums），其旗标保持冻结旧值，本 md 即旧值的勘正凭据；下次复跑产件旗标为新口径。

不买到什么：不说旗标曾承重（它从没进过判据）；不说金样件会变（钉 sha 不动）；不给旗标装电池（无消费者⇒无判据可红，牙留在 C0）。
