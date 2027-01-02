# workshop — 双截龙 II 复刻的工具链与仿真验证车间

本目录是 `doubledragon_js/`（交付物）配套的**工具与仿真验证子目录**：
ROM → 汇编 → JS 逐指令编译流水线 + 自研 NES 全机模拟器，以 jsnes v3 为 golden
oracle 做逐指令/逐帧/逐像素锁步对拍。`game/gen` 是指向交付目录 `../gen/` 的
符号链接——**gen 表只有一份，就在交付目录里**。原 ROM 母本已删除：`tools/rom_image.js`
从 gen 表重建逐位相同 ROM（md5 `b83eaf48d6047101ad604c830ba44e3a` 强校验），
oracle 拿到的仍是原 ROM 的每一比特。

## 结构
- `core/cpu/mos6502.js` — NMOS 6502（jsnes 并行总线时序模型，Klaus 功能测试 PASS）。
  含 translated-block 快速路径（见 LEDGER）。
- `boards/dd2/` — memory(总线+DMA+joypad+中断两代采样)/video(2C02 per-dot)/
  mmc3/apu/machine 组装。
- `tools/machine_xcheck.js` — 与 oracle 逐帧锁步对拍（状态 + 帧缓冲逐像素；`--buf` 终检、
  `--buf-every N` 每 N 帧比一次全帧 61,440 像素、`--tape` 输入带、`--translated` 启用翻译层；
  **FAIL 一律退 rc=1**，崩溃也记账）。
- `tools/run_gates.js` — README「验收判据」那串命令的机器可执行版：逐条跑、按 rc 汇总，
  并自证逐帧腿跑满（核 stdout 的 `buf checks=<帧数+1>`）；任一红 ⇒ 自己退 1。
- `tools/gate_selfcheck.js` — 闸门自检电池（18 格）：把分叉真注入一次，证明三条闸门会响；
  再把已修缺陷按原文回植，证明旧口径确实漏放（否则这电池就是空断言）。见文件头 D1..D6。
- `tools/gate_installer.js` — **跨 boot instrumentation 的唯一安装路径**（2026-12-31 issue #2 P0-b）：
  存原件 → 每 boot 前 unwrap → 只装一层 → 装后自证链长＝1 → boot 后审计**整张** `cpu.compiled`
  与 `mod.gen`/`shell.__idioOrig` 残留 → 收尾 `uninstall()` 把表项写回原件。
  `cpu.compiled` 由 Node require 缓存跨 boot 共享，钩件留着跨 boot 会被 `applyIdioms`
  当成"原件"写进 idiom 名册（p5b167/p5b168 的二次计数事故根因）⇒ **新探针一律走这件**，
  不要在自己仪器里重写解链／装钩；用法见 `tools/p5d2_boot_lifecycle.js` 文件头。
- `tools/p5d2_boot_lifecycle.js` + `tools/p5d2_run_all.sh` — 多重置 boot 生命周期取证（四档同一份字节：
  control／teardown／no-teardown／doublewrap；**6 带** 1/1/2/3/4/**4** 次连续 boot × 20 枚门逐门 depth；
  第 6 带＝P5e1 接进来的**既有带** `tapes/tape_play_l8.json`，仪器字节一字未动，只是跑批/汇总/电池加了带）。
  读数与判据：`evidence/p5d2_boot_lifecycle.{json,md}`（★P5e10 起＝**6 带口径重导件**，md 有 `play_l8` 行；5 带时期的历史账仍在 `evidence/p5e1_play_l8.md`）；
  6 带口径的新带读数、新 PIN、电池逐格与"老带未漂"三证：`evidence/p5e1_play_l8.md`。
  判据真响性：入库件 `evidence/p5d2_mutate.json`＝**98 格**（BASE 1／CAUGHT 84／REGISTER 8／GREEN 5／**BLIND 0**），
  与**当前电池字节**下的读数相同（P5e10 起入库件随判据字节同批重导 ⇒ 90 格／93 格那对旧数降为**历史读数**；
  逐格与补牙账见 `evidence/p5e10_blind_fill.md` §④／§⑥）⇒ 引数仍须指件事。重放：`evidence/p5d2_boot_lifecycle_checksums.txt`
  （★其 20 枚 `run:` 钉自 **P5d4 `7ce7961e`** 起对裸字节已校不过——运行流 `tail` 里嵌 `installerSha`，换安装器字节即换运行流 sha；
  归因（差异恰这一枚字段）与三条证人见 `evidence/p5e1_play_l8.md` §6。**登记在册，本批未修**，修它要重跑重钉 20 份运行流）。
- `tools/gate_installer_selftest.js` — gate_installer 的**真函数对象**单测＋突变电池（15 断言＋16 格：
  BASE 1／CAUGHT 12／BLIND 3）。缘起 issue #2 2026-12-31 复审：`chainOf` 的 opaque 分支读的是
  `m.mark`（此时 m 必为 undefined）⇒ 遇到"有 `…Hook` 标记、缺配对 `…Base`"的第三方/损坏 wrapper
  会 TypeError，"报告无法解链"的审计自己先崩。现修法：用 `ms[0].mark` 记 `opaque:<mark>`
  **并把这一层计入 `layers`**（否则 `scanTable` 的 `if(!c.layers) continue` 会把正该报警的表项放过）。
  `--battery` 的 M1 直接把原缺陷回植一遍，证明这套断言真能咬住它。
  读数：`evidence/gate_installer_selftest.json`；`node tools/gate_installer_selftest.js`（无参）＝只跑断言。
- `tools/p5d3_res_pin.js` + `tools/p5d3_run_all.sh` + `tools/p5d3_summarize.js` — **RES 引脚级硬复位**
  生命周期取证（issue #2 的 P1-b：`boot()`＝换实例的 POWER 语义已由 p5d2 覆盖，本档走真机 RESET 按钮
  那条**不换实例**的路）。四档同一份仪器字节：control（不挂钩，事件帧置 `cpu.resetPending`）／
  teardown（installer 一次装钩**贯穿跨 RES 不重装**，收尾 uninstall）／inert（负对照：事件帧写
  `bus.requestReset()`——该 API 在本 board 无消费者＝死 API，grep 全仓 0 调用方）／
  quiet（同带无事件的行为对照）。复位消费的确证＝`mos6502` 复位序现场签名 `sp=fd ∧ pc=$FFFC 向量 ∧ i=1`
  （开机复位同律 ⇒ `sigCount＝1＋注入数`）。★P5e16 更正＝签名里的 `sp=fd` 只是**复刻侧**语义（`mos6502` 复位分支每次先 `this.sp=0` 再三次压栈 ⇒ 恒 `$FD`），
  oracle 从**当前 SP** 减 3 ⇒ 同一时间线上拉 RES 线时两侧 SP 必然不同（开机那次因构造器 `sp=0` 巧合相等）；这条腿现已对拍，见下方盲区句更正。
  **6 带** × 4 件＋control/teardown 复跑＝**36 份**（第 6 带 P5e1 起；
  入库件 `evidence/p5d3_res_pin.{json,md}` P5e10 起＝**6 带口径重导件**；5 带时期的历史账在 `evidence/p5e1_play_l8.md`）。
  判据 12 腿（J4 来路／SRC 同源（P5e10：六份运行流**之间**的 producer/installer/static sha 跨带互等＋tapeSha 按带互等）／B 复位事实／D 逐段逐门 depth／A2 复位后 table·mem·ppu 同一枚／K 审计钩数／
  R 拆钩／T 守恒／P 指纹 ctrl⇄td ∧ quiet⇄inert／E r1⇄r2 复算／X 跨仪器同帧快照⇄p5d2／PIN 实测钉）；
  判据真响性：入库件 `evidence/p5d3_mutate.json`＝**46 格**（BASE 1／CAUGHT 38／REGISTER 1／BLIND 2／GREEN 4），与当前电池字节下相同（40 格／43 格＝历史读数；逐格见 `evidence/p5e10_blind_fill.md` §④）；
  读数与重放：`evidence/p5d3_res_pin.{json,md}`、
  `evidence/p5d3_res_pin_checksums.txt`。**盲区（P5e16 就地更正）**：原句「oracle（jsnes）无同粒度"只拉 RES 线"的原语 ⇒
  RES 路未与 oracle 对拍」**不成立**＝jsnes 有 `IRQ_RESET` 专用原语（`requestIrq`→`cpu.resetPending`→`_interruptSequence(VECTOR_RESET)`；`NES.reset()` 才是 POWER 语义），
  现已按此做出同帧锁步对拍＝`tools/p5e16_res_oracle_xcheck.js`＋`evidence/p5e16_res_oracle_xcheck.{json,md,sha256}`，**当场抓到真分叉**
  （复刻侧复位强制 `SP=0` 再减 3／oracle 从当前 SP 减 3）⇒ 该格从"盲区"改登为「**已对拍且已知分叉，修法待裁决**」（根因件越本线写权限白名单）；
  RAM 内容跨 RES 只证同一块对象，不裁哪些字节被游戏 init 改写；APU 通道状态
  未取证；mapper 的 prg 迁移只登记（S 腿）。
- `tools/p5e1_gen_evidence.js` — **P5e1 证据件生成器**（只读 `$D2`/`$D3` 跑批目录＋`$SUM` 汇总件＋仓内字节，只写 `$OUT`＝缺省 mktemp，**不写仓**）。
  产出 `evidence/p5e1_play_l8.md`（新带读数／新 PIN／电池逐格／老带未漂三证／改判据账／盲区／重放）与
  `evidence/p5e1_play_l8.sha256`（**裸格式 strict 清单** 9 条＝8 件改动工具＋本 md；workshop 根相对路径，校法
  `cd workshop && LC_ALL=C sha256sum --strict --quiet -c evidence/p5e1_play_l8.sha256` ⇒ 实测 **rc=0／stderr 零行**）。
- `tools/p5e2_game_xcheck_neg.js`（现值 `82a4c659c2dd…`，P5e3 起四腿 → **P5e14 起十二腿**）— **复刻本体差分仪的负对照**。在 `$OUT` 下搭沙箱（差分仪与 `rom_image.js`
  是真副本＋`boards/` 符号链接＋被突变那件是真副本；内容整体下沉一层到 `$SB/x/`，地道层副本在 `$SB/idiom`），
  **先跑沙箱正本必须绿**（不绿⇒退 2"本结果不作数"），再把复刻侧最热那枚
  指令（phys `$1FB95`＝`LDA $F1`，600 帧命中 1,526,417 次）的翻译改成 `LDY $F1` ⇒ 差分仪必须退 1、首叉帧 ≤ 上界。
  两条路线（`--route translated`＝`blocks.json` 直译层／`--route compiled`＝`dd2.prg.gen.js` 编译层）**同帧 133** 分叉，互为旁证。
  **P5e3 再加两条地道层腿**（`--route idiom`＝沙箱副本 `idiom/shell.js` 单区间外壳的编译表派发键 `pc`→`pc+1`，
  首叉帧钉 **0**；`--route idiom-span`＝同一外壳的 span 右界 `ph>=hi`→`ph>hi`，**判据相反**：按设计**不该**被咬，
  正本绿＋负腿绿才叫 `VERDICT EQUIVALENT`）——地道层的指令语义仍走编译派发，所以"span/边界"是等价形变，
  把它做成常驻门是为了钉住那句结论，而不是给仪器找牙。读数：`evidence/p5e3_idiom_xcheck.md`。
  配方漂移五种形状一律 rc=2 响亮报错；`--sb` 落在仓库内／根目录直接拒（这工具结尾 `rm -rf` 自己的沙箱）。
  读数与两件确定性 json：`evidence/p5e2_game_xcheck.md`＋`evidence/p5e2_game_xcheck.sha256`（4 条裸格式）。
  md 里每个数字现读、无手抄；钉值⇄实测不等／正文残留 `%d`／混进 `undefined` ⇒ **拒绝出件**（throw）。
  证人缺失（跑批目录不在／非 git 检出）⇒ 该节写"缺席"，不把缺席写成通过。
  **P5e14 把它做成"形状"覆盖**（对症 issue #2 审核 §4 余项"idiom 其余形状无牙"）：新增 8 枚地道层形状腿，锚点从一枚整文件 sha 改成
  **三区表**（`single`／`multi`／`spanHas`——那些锚行在两个 shell 里各出现一次，整文件不唯一）；expect 三种 → **四种**，新增
  `BLIND`（这条带子没有读数分得开它，**不宣称**等价）与 **`HANG`**（突变让复刻侧零进度返回⇒差分仪既不红也不绿、只会永远跑不完），
  随动加缺省 `--timeout 900`＋`POSITIVE_TIMEOUT`／`NEGATIVE_TIMEOUT`（rc=2）＝**绝不允许**把"卡死"记成 `MISSED`/`BLIND`/`EQUIVALENT`。
  十二腿＝4 `CAUGHT`／4 `EQUIVALENT`／2 `BLIND`／**2 `HANG`**（两枚放松左界的腿实测＝pc 冻结的活锁，不是"极慢"）。
  配套 `tools/p5e14_shell_shape_probe.js`（只许**整行插入**的仪器侧探针，两道自校验＝删行回正本＋插行前后差分仪日志逐字节相同）。
  读数与口径：`evidence/p5e14_idiom_shapes.md`＋`.json`＋`.sha256`（4 条裸格式）。**那 8 枚新腿未进闸门**（`tools/ci_js_battery.sh` 一字未动）。
- `tools/p5d5_pack.js` — **运行流的可获取归档**（issue #2 的 P2：把 long-run 运行流从"只钉 sha"变成"第三方 clone 就能验"）。
  条目清单唯一来源＝`evidence/*_checksums.txt` 的 `run:`／`probe:` 行（不另立名册），逐条现场 sha256 与钉值比对；
  在盘且相等 ⇒ 入档，缺失 ⇒ 记 `lost`（不写成"全部已归档"）。归档名＝`p5d5_run_streams/<批次>/<剥掉该批共有目录前缀的原路径>`
  （前缀由清单自己算出 ⇒ 可复算，且不带 `/tmp` 绝对路径）。**确定性**：tar 头写死 mode/uid/gid/mtime=0/uname=gname=""、
  条目按名排序，gzip level 9（node zlib 写 MTIME=0）⇒ 同输入两次打包逐字节相同（`--selfcheck` 自证）。
  包内附 `MANIFEST.sha256`（`sha256sum -c` 直接可用）＋`PROVENANCE.json`（含 lost 清单与逐条来路）＋`README.md`。
  复核两条口径：解包后 `sha256sum -c MANIFEST.sha256`；或在 workshop 里 `node tools/p5d5_pack.js --verify`
  （解包 + 逐条对钉值 + 查包内多余条目）。归档件：`evidence/p5d5_run_streams.tar.gz`，报告：`evidence/p5d5_pack.json`。
  `evidence/p5d5_pack_manifest.sha256`（P5d6b）＝那份人读交底件的**机器可读派生件**（4 条裸格式，无注释无空行）。
  唯一派生规则（清单不是第二名册，可现场复算）：
  `grep -E '^[0-9a-f]{64}  |^(tool|doc): ' evidence/p5d5_pack_checksums.txt | sed -E 's/^(tool|doc): //; s/[[:space:]]+#.*$//'`。
  `LC_ALL=C sha256sum --strict --quiet -c evidence/p5d5_pack_manifest.sha256` 一条命令真校全部条目（零输出 rc=0）。
  为什么要有它——`sha256sum -c evidence/p5d5_pack_checksums.txt` 对那个 36 行的人读件只真校 2 行，
  其余 34 行（含 `tool:`／`doc:` 两行）发一条 WARNING 后 **rc 仍为 0**；加 `--strict` 才把"没校到"当失败。
  源文件本身逐字节未动，`ci_js_battery.sh` 用三道门（`archive_manifest_stale`／`archive_manifest_sha`／`archive_src_strict_red`）
  钉住"清单＝源的现场派生"＋"每条真校"＋"缺陷仍在"（负对照）。见 `evidence/p5d6b_manifest.md`。
- `tools/ci_js_battery.sh` — **CI 就绪的 workshop 跑批闸门**（issue #2 复审 §7 第 4 条的"可执行内核"）。
  本线**没有**新增 `.github/workflows/**`——那越出本线写权限（本线只可写 workshop 三处＋`HANDOFF.md`）；
  该脚本把那条 workflow 需要的东西全收敛成"一条命令＋退出码＋一张期望值表"，将来 YAML 只剩 checkout／setup-node／跑这一句。
  四档：`smoke`（缺省＝node 版本口径＋workshop 全部 `tools/*.js` 的 `node --check`＋`gate_installer` 的 15 条真对象断言
  与 16 格突变电池＋p5d5 归档件的 `--verify`／`--selfcheck`＋P5d6b 那三道 sha 门，不跑 long-run）／
  `p5d2`／`p5d3`（X 腿缺对照件时自动补跑那 5 份 control）／`full`。
  期望值集中在脚本头部 `EXP_*` 一处：仪器改了读数就要改那里，**改那里＝改判据＝必须在 HANDOFF 记账**。
  三条硬口径：① **不写仓内文件**（汇总件与电池 json 全落 `$OUT`）⇒ 末了一道"仓仍干净"门
  （P5e1 及以前这一条还带半句"只跑仪器、不跑复刻本体"——**P5e2 起作废**：门 11～16 跑的就是复刻本体 ⇄ oracle
  的逐帧逐像素差分，只是仍然不往仓里写一个字）；
  ② 不提供摘腿后门：全程不给 `P5D2_SKIP`／`P5D3_SKIP`，也不取带子子集（`p5d3_summarize` 的 PIN 是逐带全表，摘带必红）；
  ③ 跑批目录必须是**干净**的 `/tmp/p5d2`／`/tmp/p5d3`——两件 `*_mutate.py` 的 `SRC1`／`SRC2` 写死这两个路径
  （那是已钉 sha 的仪器，本批不动）⇒ 目录非空直接红，绝不静默复用别次的运行流（CI runner 的干净 /tmp 天然满足；
  要挪位得先给 mutate 加 `--src`，那是另一批的活）；
  ④（P5d6b 加）"校验和绿"必须等于"每一条都被真校"：凡 `sha256sum -c` 做门一律带 `--strict`，
  且把清单条目数本身写成期望值（`EXP_MANIFEST_N`），stderr 必须零行——否则 rc=0 可以只是根本没校到。
  门数账（P5d6c 纠口径：`full` 此前写作 24 门，那是**非 git 副本**口径，漏了 `repo_clean`）：
  `smoke` **13** 门（git 检出）／**12** 门（非 git 检出）；`full` **26** 门（git 检出）／**25** 门（非 git 检出）——非 git 一律少一枚 `repo_clean`。
  **P5e2 起改为**：`smoke` **21**／**20**，`full` **36**／**35**（新增 10 道＝8 道差分与负对照＋full 档 2 道长跑腿；名册见
  `evidence/p5e2_game_xcheck.md` ⑥）。**P5e3 再改为**：`smoke` **25**／**24**，`full` **40**／**39**（再加 4 道＝地道层两条腿各
  一枚 run ＋一枚 verdict；名册见 `evidence/p5e3_idiom_xcheck.md` ⑥）。**P5e4b 再改为**：`smoke` **26**／**25**，`full` **41**／**40**（再加 1 道＝`game_xcheck_neg_json_pins`，见下）。oracle（jsnes）不在盘上时那 15 道一律 **NA 且不计入门数**——NA 是"前提缺失"，
  既不是绿也不是红：把"我这台机器没有 oracle"读成"复刻分叉"是另一种假账。
  （P5d8b 加第 **7b** 门 `ledger_battery`＝子调 `tools/p5d8_verify.sh` 的 9 道子门，产物只落 `$OUT/p5d8`，不写仓内文件。）
  实测（远端 main 的字节＝不含作者本机状态；P5d6 走免鉴权 tarball，P5d6c 起改走 `git fetch`＋`git archive`，同口径不同通路）
  逐门读数与用时见 `evidence/p5d6_ci_battery.md`；P5d6b 三道门的改前复现、三例反证与空行口径见 `evidence/p5d6b_manifest.md`；
  `full` 在当前脚本字节下的两发重跑账（含 `repo_clean` 真抓到作者一次）见 `evidence/p5d6c_full_rerun.md`。
  P5d8b 改了本脚本字节（现 `6ad6dff87fbd…`；旧 `a195434f2574…`）⇒ 钉在旧字节上的 `full rc=0 gates=25` **自此只是历史读数**，
  不得再引为当前字节的证据；当前字节下 `smoke`＝**13 门 rc=0／wall 14 s**（**本地**读数，非 CI）。
  当前字节下 `full`＝**26 门 rc=0／wall 2157 s**（同字节两发的第二发；逐门转录、中止账、门数口径与长跑产物对拍见
  `evidence/p5d8b_full_rerun.md`；该件也记了 P5d8b 入库后自揪的一处占位符缺陷 D6 与自校验单 11→**12 件**）。
  P5e1 又改了本脚本字节（现 `f408a94a7abd…`）⇒ 上面钉在 `6ad6dff87fbd…` 上的 `smoke 13 门`／`full 26 门／2157 s` **再降为历史读数**；
  本批只改一条期望 `EXP_RUNS_LINE`：`r1=20 r2=10 pass=30` → **`r1=24 r2=12 pass=36`**（5 带→6 带＝放宽跑批计数，判定强度不变；**门名零增删** ⇒ 门数仍 13/26）。
  P5e1 当前字节（`f408a94a7abd…`）下已真跑：**`smoke` 13 门 rc=0／wall 16 s**（含第 7b 门 `ledger_battery`＝p5d8 九子门全绿／现钉 1274 条 strict 真校；**本地**读数，非 CI）。
  P5e2 又改了本脚本字节（现 `d5b7b646ad74…`）⇒ 钉在 `f408a94a7abd…` 上的 `smoke 13 门／16 s` 与 `full 26 门／3999 s` **再降为历史读数**。
  P5e2 加的 10 道门（对症 issue #2 复审"重要限制"第 4 条：**本工具不运行游戏复刻本体**）：
  `game_xcheck_tr`／`_tr_buf`／`game_xcheck_cmp`／`_cmp_buf`（复刻本体 ⇄ oracle 逐帧 lock-step＋逐帧逐像素，600 帧 `tape_script`；
  判据除 `MACHINE XCHECK PASS` 外还要 `buf checks=600`——PASS 只说明"没抓到"，条数才证明像素腿真比过）＋
  `game_xcheck_neg_tr`／`_neg_tr_verdict`／`game_xcheck_neg_cmp`／`_neg_cmp_verdict`（负对照：沙箱里把复刻侧一枚指令的翻译改掉，
  差分仪必须退 1 且首叉帧钉在 133）＋ full 档 `game_xcheck_long_translated`／`_compiled`（`tape_play_l8` 全长 100000 帧 × 两路线）。
  差分仪 `tools/machine_xcheck.js` **一字未改**（它被两本台账钉住）⇒ 负对照走沙箱，见 `evidence/p5e2_game_xcheck.md` ②。
  P5e3 又改了本脚本字节（现 `f5f48eabe93b…`）⇒ 钉在 `d5b7b646ad74…` 上的 `smoke 21 门`／`full 35 门（非 git）` **降为历史读数**。
  P5e3 加的 4 道门：`game_xcheck_neg_idiom`／`_neg_idiom_verdict`（地道层语义突变必须被咬，首叉帧钉 0，还要读到
  `idiom 例程=919`＝证明外壳真挂上了）＋ `game_xcheck_neg_idiomspan`／`_neg_idiomspan_verdict`（等价突变必须**不**被咬）。
  这四道同样只在 oracle 在盘时跑，缺 oracle 报 NA 不计数。
  P5e4b 又改了本脚本字节（现 `54f51051d44e…`；旧 `f5f48eabe93b…`）⇒ 钉在旧字节上的 **`full 39 门 rc=0／wall 4007 s`**
  （段 230 那发远端导出件读数）**降为历史读数**。P5e4b 加的这 1 道＝`game_xcheck_neg_json_pins`：把四枚负对照 json 的
  **跑批产物 `$OUT/*.json` ⇄ 入库 `evidence/*.json`** 逐字节 `cmp`（缺产物红；任一枚不同红并打出字节偏移；全同才 ok），
  外加**枚数守卫**（实比枚数 ⇄ `EXP_NEG_JSON_N=4` 不等即红，否则改名单不改常量会少比一枚还照报 ok）。
  缘起＝段 230 那次分家（`p5e3_neg_idiom.json` 第 5 行 `maxFirstFail` 入库 300／产物 0）是**人工对拍**抓到的、闸门当时全绿
  ⇒ 机理是**判据常量会渗进产物**，而台账与产物各自自洽，只有两者之间的字节关系没人钉。三格反证（未改副本 25 门绿／
  把入库件改回历史值 300 **且台账行随动重钉**⇒ 九子门全绿、普查三数一个不动、只有这道门咬住／只把常量改 5 ⇒ 枚数守卫咬住）
  与门数账见 `evidence/p5e4b_json_pins.md`；oracle 不在盘时这道门与前 12 道一起报 NA（**不许静默缺席**）。
  P5e7 又改了本脚本字节（现 `eb2e51d5d285…`；旧 `54f51051d44e…`）⇒ 钉在旧字节上的 **`full 40 门 rc=0／wall 3982 s`**
  （段 232 补记那发远端导出件读数）**降为历史读数**；**门名零增删 ⇒ 门数账不变（smoke 26／25，full 41／40）**。
  P5e7 改的是那枚门的判据内部＝**名册闭合**：`$OUT` 与 `evidence` 两侧各按同一条 glob `p5e*_neg_*.json` **从盘上派生**名册，
  要求枚数＝`EXP_NEG_JSON_N` 且派生出的每一枚都在名单里 ⇒ "将来加第五枚负对照读数件却忘了登记"当场红（旧字节下它会**绿着漏掉**）。
  新字节六格：产物侧多一枚 ⇒ 红 `OUT 侧多出一枚 p5e9_neg_extra.json 不在名单`／入库侧多一枚（那枚不被任何台账钉，`ledger_battery ok (1281)`）
  ⇒ 红同一支／同一枚"抹 `--json`"构造在新字节下改咬 `OUT 侧 glob 派生名册 3 枚 ≠ 钉值 4`／只把常量改 5 而不让台账随动
  ⇒ 先红在 `ledger_battery`（常量住在**被钉的脚本**里，那不是被测门的牙）／让台账随动（副本内固定点两遍收敛＋`EXP_ENTRY_MATCH 1359→1358`／
  `EXP_ENTRY_MISMATCH 24→25`＋`p5d8_verify` 九子门绿）后同改常量 ⇒ 红 `OUT 侧 glob 派生名册 4 枚 ≠ 钉值 5`。
  另两格跑在**旧字节**上，专门补 `p5e4b_json_pins.md` §⑥ 那两条"无牙"登记的实测：只给 env `ORACLE` 指向不存在的 jsnes
  ⇒ rc=0／`gates=12`、13 枚 oracle 族门**逐枚** `NA`（含本门）⇒ **NA 支有牙**；包装器抹掉一条腿的 `--json`
  ⇒ rc=1 且只红 `缺产物 …/p5e3_neg_idiomspan.json` ⇒ **缺产物支有牙**（但那条 `red` 在新字节下已被名册判据挡在前面＝**不可达支**，
  其语义职责转移给枚数判据——不读成"两支都有牙"）。全套构造／红因／包装器全文／"不证明"清单见 `evidence/p5e7_teeth.md`
  （§⑥ 三条的关闭账同时追记在 `evidence/p5e4b_json_pins.md` §⑦；第 3、5 条仍开）。
  残余盲区照登：名册闭合只钉**成员资格／枚数／两侧字节相等**，**不证明** json 字段语义正确；full 档独有产物仍是人工对拍；
  glob 只认 `p5e*_neg_*.json` 这一条命名法（换命名法＝改判据＝另批记账）；十格 BLIND 未填；**本批不是 CI**（Actions 里 JS 电池仍 0 次）。
  P5e8 又改了本脚本字节（现 `f2989a0394fe…`；旧 `eb2e51d5d285…`）⇒ 钉在旧字节上的 **`full 40 门 rc=0／wall 3959 s`**
  （段 233 那发远端导出件读数）**降为历史读数**；**门名＋1 ⇒ 门数账各加一枚：`smoke` 27／26，`full` 42／41（git／非 git）**；
  oracle 不在盘上时 `smoke` 14（NA 13）／13（NA 14），`full` 27（NA 15）／26（NA 16）。
  【**提案待批＝八枚 P5e14 形状腿进 full 档**（补丁 v2 已备：`tools/ci_js_battery.sh` 七处锚点＋两份台账重钉
  ＋八枚读数件与 sidecar `evidence/p5e14_neg_legs.sha256`；批准前本行只是提案，门数账仍以现值 27/26、42/41 为准）】
  批准后**改为**：`full` **58**／**57**（git／非 git）；oracle 不在盘上时 `full` 仍是 27／26 门但 **NA 31／32**
  （`NA_ORACLE_FULL_GATES` 2→18 枚）；`smoke` **一字不动**＝八枚腿只挂 `TIER = full`（墙钟账：六枚快腿 8–13 s
  ＋两枚 HANG 腿 66–67 s ≈ +204 s，对 push 触发的 smoke 是净增，故不进 smoke）。八枚读数件仍走门 17 的
  `p5e*_neg_*.json` 命名法与逐字节对拍（枚数按**侧**拆开：仓内侧恒 12，产物侧 smoke 4／full 12）。
  （**墙钟账勘正＝估算换实测**：七枚腿不动带子、串行逐枚实测 12/12/12/7/12/67/66 s ＝ **188 s**，替掉早先 ≈204 s 的估算）
  （**(乙) 变体**＝只动那一枚 `idiom-multispan-nmi` 腿：带子 `tapes/tape_2p.json`@11000＋`--timeout 300`＋`--max-first-fail 3100` ⇒ mutation 在 frame 3043 被咬住＝`VERDICT CAUGHT`；随动面**多四行手工重钉**（冻结件 `tools/p5e2_game_xcheck_neg.js:110` 的 `expect:"BLIND"→"CAUGHT"` 需另批批准，外加 `evidence/p5e14_idiom_shapes.sha256`／`p5e2_game_xcheck.sha256`／`p5e3_idiom_xcheck.sha256` 各 `:1` 行）；代价＝墙钟净增实测 +134 s（现 full 的 +3.2%），普查四项与 (甲) 全同＝163/1830/1381/1306）
  新增的第 **17** 道门＝`na_roster`（对症 issue #2 第 4 条审核 §4 第 3 条"保持 oracle 缺失时 NA 显式可见，避免将 NA 计入 PASS"）：
  `say()`／`na()` 各往 `$OUT/gates.tsv` 落一行机器可读记录（`ok\t<门名>`／`na\t<门名>`，开跑先清空该件），五族名册
  （CORE 12／ORACLE-smoke 13／ORACLE-full 2／D2 6／D3 7，枚数各钉 `EXP_NA_*_N`）按 **tier × git × oracle** 三元组合成期望集，
  与盘上派生的名册比集合 ⇒ 五支红因（允许族 NA 静默缺席／NA 名册外多出一枚／ok 名册少一枚＝摘腿或退化成 NA／ok 名册多出一枚／
  一发之内同一枚被数两次）＋两支门数账（`NG ≠ ok 行枚数`＝NA 被计入门数、`NG ≠ 期望 ok 名册枚数`）全部有牙；
  **门 17 自身不在期望集里**（它在检查之后才 `say`）⇒ 它不能替自己作证。
  九格：git 检出 27 门 rc=0／NA 0，非 git 副本 26 门 rc=0／NA 1（`repo_clean`），只给 env `ORACLE` 指向不存在的 jsnes ⇒
  **rc=0／`gates=13`／14 枚 NA 逐枚可见**；六格突变（`na()` 计数／`na()` 写 `ok\t`／把一枚 ok 门改判成 NA／摘一条腿／
  追加一枚名册外 NA／改名册钉值）各咬在**各自那一支**上，红因互不重复。
  六格突变都改**被钉的脚本字节** ⇒ 每格先在副本内跑固定点＋`set_exp`（`MATCH 1360→1359`／`MISMATCH 24→25`）＋`p5d8_verify`
  九子门 rc=0，否则必先到 `ledger_battery` 红（那不是被测门的牙）。全套构造／红因／副本口径与四处仪器坑
  （`$OUT` 复用会让本门假红＝37 行⇄26 枚；判据**不 grep** 人类可读日志——旧"13 ok＋13 NA"实为 **12 ok＋14 NA**；
  取样脚本拿门名当锚字会撞上产物目录名；第四处＝**红因归属写错**——第一版把"ok 名册多出一枚"这一支的证人记成
  `na_extrafamily` 的镜像支（它造的其实是**族外 NA**），真证人＝`na_spoof`（`na()` 改写 `ok\t` 让 `repo_clean` 以 ok 身份混进名册）；
  另照登一条**从未造过**的格子＝"新加一枚 ok 门而提名册"（与 `na_spoof` 红因同形但没实测就不算牙）⇒ 由 `135f2df2` 就地更正，
  代价＝`evidence/p5e8_na_teeth.md` 字节再变⇒其自校验单重钉＋台账链重派生（"归属写错"在台账里看得见）；新增盲区＝**改名与
  "摘一枚＋加一枚"同形**⇒本门不防重命名）见 `evidence/p5e8_na_teeth.md`。
  残余盲区照登：本门只钉**名册成员资格／枚数／`NG` 与 ok 行的关系**，不证明 NA 的理由文本正确、也不证明某枚 NA 的前提真不在盘上；
  期望集里"某门该 ok"仍出自作者写的名册（改名册让它进期望集这件事本身没人审 ⇒ 仍须 HANDOFF 记账）；
  full 档独有产物仍是人工对拍；十格 BLIND 未填（P5e10 补上 8 枚的第二证人、2 枚写明为何不能 ⇒ 现余 2 格，见下条）；**本批仍不是 CI**（`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次）。
- **P5e10 · BLIND 两路口径＋8 枚第二证人对**（对症 issue #2 第 4 条审核 §4 第④条"BLIND 5+5 仍属声明性盲区……请为关键 BLIND 补第二判据或写明为何不能"）。
  先自揪旧口径的机理＝`want_green = role in ("BASE","GREEN","BLIND")` ⇒ BLIND 只跑"摘声明腿"那半遍，**两条腿都没牙的格子与真盲区逐字同形**。
  新口径（两本电池同步）＝半边 A「什么都不摘 ⇒ 必须红在声明腿」**∧** 半边 B「摘掉声明腿 ⇒ 必须转绿」；A 绿⇒`BAD`（假交底），A 红在别处或 B 仍红⇒`WRONGGATE`。
  配套 `--only <格子>`／`--no-skip`（否则无法把任意一格按两路口径复测）。**动手前先测十格基线**（旧判据字节）确认那十格确实各只剩一条腿。
  新腿 9 条（d2 六条／d3 三条：逐层枚数⇄teardown 到站、`sameTable=false ⇒ table.hooked===0` 两处、遗留钩枚数⇄全表扫描、
  `idiom.checked`⇄盘上 `ROSTER_PAIRS`(919)、r2 复跑件结构面、**SRC 同源腿**（六份流**之间**的 producer/installer/static 跨带互等＋tapeSha **按带**互等，与 J4 的"流⇄盘上件"是两条不同关系）、
  PIN 第 8 键 `fpLastCtrlCyc_<band>`）⇒ 10 枚 BLIND **8 枚补成 `cross_*` 8 对 16 格**（同一枚突变跑两遍：摘旧腿红在新腿／摘新腿红在旧腿，两半都实测），
  2 枚写明"为何不能"（`blind_t_quiet_only` 只有 T 一枚观测面＝换 tag 再报＝改名；`blind_pin_only` 需**第二台仪器**发布逐门到站读数）。
  电池账（判据变了，不是抖动）：p5d2 `90→98` 格 `{BASE 1, CAUGHT 84, REGISTER 8, GREEN 5}`／BLIND 0；p5d3 `40→46` 格 `{BASE 1, CAUGHT 38, REGISTER 1, BLIND 2, GREEN 4}`；两本 rc=0。
  改判据挪红点归属三枚按实测重钉（`pin_dw_depthkey` PIN→T／`s1_checked_shrink`·`s1_checked_variance` S1→J4）；
  自揪四处（候选证人**必须先实测再登记**——"Σ 覆盖面更大"对"值为 0 的多余键"无牙；SRC 首轮把 tapeSha 全局互等⇒自家假红；`TAGRE` 漏 SRC⇒假 `WRONGGATE`；
  **入库证据件自 P5e1 起从未重导**＝台账自洽 ≠ 台账新鲜）与逐格表见 `evidence/p5e10_blind_fill.md`（自校验单 `evidence/p5e10_blind_fill.sha256`）。
  **本批不是 CI**：`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次；A/B/C 三问仍未获答复。
- **P5e14 · 地道层外壳"其余形状"的突变覆盖＝十二腿四角色**（对症 issue #2 审核 §4 余项"idiom 其余形状的突变覆盖仍空"）。
  口径先立住＝**"负对照没红"必须分三类**：`EQUIVALENT`（按设计不该被咬，且探针在**这条带子上有正例**）／`BLIND`（这条带子没有读数分得开它，
  **不宣称**等价）／**`HANG`**（突变让复刻侧**零进度返回**⇒差分仪既不红也不绿，只会永远跑不完 ⇒ 只有**时限**读得到）。
  新腿 8 枚全打在 `idiom/shell.js` 的形状上，锚点由一枚整文件 sha 改成**三区表**（`single` 17 行／`multi` 16 行／`spanHas` 4 行——
  那些锚行在两个 shell 里各出现一次，整文件不唯一；`single` 区 sha `1977979b796565d5…` 与 P5e3 时期逐字未变⇒两份入库 json 不必重导）。
  ★最大收获＝两枚放松左界的腿**不是等价也不是没牙，是活锁**：`applyIdioms` 把外壳装进 `cpu.compiled[entry]`（`boards/dd2/machine.js:140`），
  派发层是 `fn(this); return;`（`core/cpu/mos6502.js:165`）⇒ 外壳零进度返回时 pc/cycles 冻结；`913/919` 枚例程 `spans[0][0]===entry`
  ⇒ 左界是**承重不变量**，松开是整机冻结而非边角。诊断件实测＝同一 pc 重复 5,835,541／5,931,007 次（distinct 只 1 种）。
  **自揪**＝上一段草稿把这两枚记成"仍在跑（极慢）"拟钉 `EQUIVALENT`⇒**没有时限的差分仪负对照对活锁类突变是零读数**，已写进工具文件头；
  随动加缺省 `--timeout 900`＋`POSITIVE_TIMEOUT`／`NEGATIVE_TIMEOUT`（rc=2，禁止把卡死记成 `MISSED`/`BLIND`/`EQUIVALENT`）。
  仪器侧探针 `tools/p5e14_shell_shape_probe.js`（10 计数 476 键）两道自校验＝**只许整行插入**＋插行前后差分仪日志逐字节相同；
  第一版把逃逸行"整行换成计数+return"＝把"区间外那格由谁派发"改掉了，两遍差分仪都 PASS 却把 `H|multi` 差 20 倍（1802⇄87）⇒ 立闸＋废弃沙箱照登。
  覆盖面缺口照登＝本条 600 帧带子上 12 枚多区间例程**只 4 枚到站**；`REENTER`＝0／`N|multi`＝0 是**读数 0** 不是"该支路不可能"。
  **八枚新腿未进闸门**（`tools/ci_js_battery.sh` sha `f2989a0394fe…` 一字未动⇒门数账不变 `smoke 27/26`／`full 42/41`）；
  读数与口径全在 `evidence/p5e14_idiom_shapes.md`（＋`.json` 派生件＋`.sha256` 四条裸格式；命名**故意不含 `_neg_`**，否则门 17 立刻红而门本身不许动）。
  **本批不是 CI**：`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次。
- **P5e16 · RES 路 ⇄ oracle（jsnes）同帧锁步对拍＝那条"jsnes 无原语"的盲区句不成立，且对拍抓到真分叉**。
  新工具 `tools/p5e16_res_oracle_xcheck.js`（sha `cef249203400…`，快照字段逐枚照搬未改的差分仪 `machine_xcheck.js`（`eacae86f0c72…` 一字未改）⇒ 读数可与既有门直接对照）；
  oracle 侧行号现读自盘上那份 jsnes（`e81220c24e33…`）＝`IRQ_RESET=2 :839`／`requestIrq :1110`（RESET 支 `:1117`）／消费 `resetPending :1422→:1424`／
  `_interruptSequence :2115`（reset 支＝三次"读作写"压栈，**不清 RAM／不重建 ppu·papu·mapper**）／`NES.reset() :10402` 才是 POWER；jsnes 自己的 mapper 就在用它＝**10** 处 ⇒ 不是死代码。
  主证＝双侧同帧拉 RES 线**当场分叉**：注入前 SP 双侧同值，帧末 oracle＝`当前SP−3`／我方＝`$fd`（`0−3`）；牙齿对照（只注单侧）9 字段全红 ⇒ 腿有牙；基线（不注入）PASS ⇒ 红不是仪器造的。
  长带上不止寄存器层＝SP 错一格把 `JSR`/`PHA`/`RTS` 落点整体挪一格 ⇒ **栈页真被写坏**（`ramhash` 分叉；全内存诊断件逐枚对上：14/15 枚地址、愈合 22 帧）。
  **仪器自揪**＝缺省 `--max-fails 8` 曾把长腿的 3 枚事件吞成 1 枚且结论行照印 `frames=100000` ⇒ 加 `--max-fails`＋`framesRun=实际/请求`＋`STOPPED_EARLY`，截断从此显式记账（旧落盘件留作证人）。
  **历史效应**＝同一枚事件帧 14000，19 枚事件历史＝差异 22 帧／单事件历史＝差异 747 帧 ⇒ **愈合距离是"此前复位次数"的函数，本件不宣称上界**；
  上一段那条"27 枚地址不愈合"疑点＝诊断件窗口只开到 14100 帧的**截断读数**（拉到 20000 帧后帧 14747 重新相等）⇒ 闭合；真不闭合另照登＝不比 `dmc/apuFc/apuFs/dot/banks`（jsnes 侧 `banks` 是常量桩）。
  **根因只有半个语句**＝`implementations/js/machines/cpu/mos6502/mos6502.js:142` 的 ` this.sp=0;`（构造器 `:54` 也写 `sp=0` ⇒ 只有冷启动那一次巧合相等，而既有 oracle 覆盖里的复位**全是 POWER 语义**）。
  修法已在沙箱验证（F0 未打补丁⇄F1 打补丁各 6 腿）＝F1 四条 RES 腿全 `divergentFrames=0`、牙齿腿仍红（**修语义不是修判据**）、POWER 路差分仪仍绿；
  **随动账**＝同一条 `pause` 带 RES@2000 的既有仪器签名 `sp=$fd`→`$eb` 而仪器自身照旧 `PASS gates=20` ⇒ 给错值盖章的是 `tools/p5d3_summarize.js:109` 的 B 判据（`sp!=="fd"` 才红），两件均在白名单外。
  **需裁决（本批未擅动）**＝① 删不删 `this.sp=0;`（改复刻本体语义＋该件与 `sabotage_js` 共用，本批未测那条线）② 若删则 B 判据必须**同批**改 ③ 新工具接进闸门要改 `ci_js_battery.sh`＋门数账。
  **未进闸门**（`tools/ci_js_battery.sh`（`f2989a0394fe…`）一字未动⇒门数账不变 `smoke 27/26`／`full 42/41`）；
  读数与口径全在 `evidence/p5e16_res_oracle_xcheck.md`（＋`.json` 派生件＋`.sha256` 三条裸格式；命名**故意不含 `_neg_`**，否则门 17 立刻红而门本身不许动）。
  **本批不是 CI**：`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次。
- **P5e17c · `tier=full` 复跑账＝两发 full 跑在 `babbcb1e` 那棵树上（git 检出计入 **42** 道全绿 ⇄ 免鉴权导出 **41** 道＋`repo_clean` NA）＋新字节上的 smoke 复验**。
  读数与口径全在 `evidence/p5e17_full_rerun.md`（＋`.json` 派生件＋`.sha256` 两条裸格式；命名**故意不含 `_neg_`**＝门 17 的 glob 不许动）；
  ★两枚门数都要看＝**名册行数**（`$OUT/gates.tsv`，每道门一行含 NA）两档同为 42 行，**计入门数**（电池末行 `gates=`，`na()` 不计数）42 ⇄ 41；
  唯一差别＝`repo_clean` 由 ok 转 NA，其余 41 道逐枚同名同状态（`difflib` 只报 `repo_clean` 与盯着它的 `na_roster` 两行）。
  ★两发读的都是 `babbcb1e` 字节 ⇒ **full 在最新字节上仍是欠账**（第三档首跑 `rc=127`＝`run_full_c.sh` 的 `origin` 指向本地 worktree 的旧 `main` 指针，检出错树＝仪器缺陷不是红门）。
  **本批不是 CI**：`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次。
- **P5e17d · 第三档 `tier=full`＝最新字节（`70c13091`，含 P5e16/17a/17b/17c 全部改动；起跑 `git status` 0 行）上的整档读数**＝`CI BATTERY ok tier=full gates=42 wall=4030s`／`rc=0`／名册 42 行＝ok **42**＋NA **0**＋RED **0**＝段 240⑥ 那笔「full 在最新字节上仍是欠账」的清账（跑批目录＝宿主产物不入库，逐门账在 md §7b）
  承重门＝`ledger_battery ok  (9 道子门全绿；现钉清单 1296 条 strict 真校)`＝闸门读到本批新钉值；名册门＝`na_roster ok  (tier=full／git=1／oracle=1 ⇒ ok 名册 41 枚逐枚＝期望集，NG=41；NA 名册 0 枚)`；`repo_clean ok`（0 行既有状态，跑批零新增）
  ★名册与逐门状态与 git 检出那档**逐行相同**（`diff <(cut -f1,2 A/gates.tsv|sort) <(cut -f1,2 C3/gates.tsv|sort)`＝0 行，两枚 `gates.tsv` 同为 `ee9ef741dbec…`）；与免鉴权导出那档的差仍是 `repo_clean` 与盯着它的 `na_roster` 两行 ⇒ 门数账一字未动（`smoke 27/26`、`full 42/41`）
  ★两处自纠照登＝**仪器第二缺陷**（GitHub 直连克隆 64.25 MiB 拖 13 分钟只落 16 MiB＝停滞 ⇒ 改本地对象 fetch，同一枚 sha 9 秒落盘；出处拆两条耐久证人落 `runs.log`＝`FULL_C2_REMOTE_MAIN`（`git ls-remote` 现读 GitHub `main` == TARGET）＋`FULL_C2_SRC_REF`）与**生成器半程取数**（首版只看 `.log` 在盘就取数 ⇒ 会把在跑未收工那档读成半截读数；修法＝加 `.rc` 存在性闸门，未收工一律视作未落盘）
  本批**只换字节不换计数**＝普查十项读数与 P5e17c 完全相同（161 份／1820 条机器条目／1371 match／1296 条现钉）⇒ 门 5 的 12 项 `EXP_*` **零重钉**、`tools/p5d8_verify.sh` 字节仍是 `4efb70441cdb…` ⇒ 九子门 rc=0（`条目数 1296`）
  **本批不是 CI**：`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次；本枚自身的 Actions 读数由下一段交账。
- **P5e21 · 第四档 `tier=full`＝整档跑在**当前 main 的 workshop 字节**（`c295f02d`）上**＝issue #2 第 4 条审核（P5e7）§4 第 1 条「改了普查／电池字节就在新字节上重跑 full 并重新归档」的当前清账＝`CI BATTERY ok tier=full gates=42 wall=3985s`／`rc=0`／名册 42 行＝ok **42**＋NA **0**＋RED **0**；同树另发 smoke＝`gates=27 wall=63s`／`rc=0`。
  读数与口径全在 `evidence/p5e21_full_rerun.md`（＋`.json` 派生件＋`.sha256` 两条裸格式；命名**故意不含 `_neg_`**＝门 17 的 glob 不许动）；生成器字节钉在 json `generator.sha256`，出处四证全读自 `/tmp/p5e244/runs.log` 落盘行（★复用检出的实时 HEAD 不当出处＝同类缺陷第三次踩，见 md §9）。
  ★覆盖主张＝`git diff --name-only c295f02d..HEAD -- implementations/js/games/doubledragon_js/workshop` **0 个文件** ⇒ 本档可直接当『当前入库字节』的整档读数（与上一档 `70c13091` 之间 workshop 只动了 P5e17d 自己的 7 枚普查／证据件）；
  ★三档 full 的 `gates.tsv` 逐字节同（P5e17c-A ⇄ P5e17d-C3 ⇄ P5e21-C4 ＝ `ee9ef741dbec…`，真 diff 0 行）＋两发 smoke 逐字节同（`0049ab5b7951…`）＝同一枚字节树上的确定性，★**不等于** runner 上的确定性（oracle 供给方式＝issue #2 的 B／C 仍未答）。
  普查随动＝新增一枚台账 ⇒ 门 5 的 `EXP_*` **4 项重钉**（161→162 份／1820→1822 条机器条目／1371→1373 match／1296→1298 条现钉；mismatch 20、冲突 11、`MISSING_*`／`AMBIGUOUS`／`DECLARE_ONLY` 全不变）；`tools/p5d8_verify.sh` 现值 `4efb70441cdb…`→`6a4f6e54028d…` ⇒ 九子门 rc=0（`current_manifest_strict 条目数 1298`），固定点 `CONVERGED at iter=1`（重钉前后各一遍同读数），**六份**清单 workshop 根下 strict 均 rc=0／0 行／0 行。
  ★门数账一字未动（`smoke 27/26`、`full 42/41`＝`tools/ci_js_battery.sh` 仍 `f2989a0394fe…`）；**本批不是 CI**＝`.github/**` 一字未动 ⇒ Actions 里 JS 电池仍 0 次。
- `tools/p5d6c_duipai.sh` — **重跑件 ⇄ p5d5 归档件的字节对拍**（一条命令＋退出码）。口径：p5d3 的 20 份期望**未归一即**逐字节相同；
  p5d2 的 20 份期望**归一 `installerSha` 后**逐字节相同，且未归一时**每份差异恰 2 行、两行都命中该字段**（多一行或命中别处＝红）。
  用法 `R2=<重跑p5d2目录> R3=<重跑p5d3目录> bash tools/p5d6c_duipai.sh`（缺省 `/tmp/p5d2`／`/tmp/p5d3`）；只读仓内归档件＋外部重跑目录，不写仓内。
- `evidence/p5d7_proposed_ci_workflow.yml` — **CI workflow 提案件（未生效）**：issue #2 复审 §7 第 4 条要的那条 YAML 全文已备好并通过
  `yaml.safe_load`＋run 步实测，但 `.github/**` 越本线写权限 ⇒ **暂放 `evidence/`**，待维护者点头再 `git mv` 到 `.github/workflows/dd2-js-battery.yml`。
- `tools/p5d8_ledger_audit.js` / `tools/p5d8_verify.sh` / `tools/p5d8b_repin.js` — **全部 162 份校验单台账的普查与严格化**（现值＝P5e21 起；P5e17c 时 161／P5e16 时 160／P5e14 时 159／P5e10 时 158／P5e2 时 153／P5e1 时 152／P5d8b 时 151）（issue #2 复审 2026-12-31 那条
  「其余三十多份 checksums 没有严格清单」的正面交账）。普查只认非注释行上"恰一枚 64hex＋恰一枚路径样 token"的机器条目
  （旧台账排版有六种，注释里还留着按设计不对现值的"修前 sha"），绝对路径一律不看盘（作者本机残留 ⇒ 不可复现）；
  产出 `evidence/p5d8_current.sha256`＝**1298 条裸格式现钉清单**（现值＝P5e21 起；P5e17c 时 1296／P5e16 时 1294／P5e14 时 1291／P5e10 时 1288／P5e2 时 1278／P5e1 时 1274／P5d8b 时 1277）（仓内相对＋现值相符＋跨台账单值三条件齐才收），
  `--strict --quiet -c` ⇒ rc=0／stdout 0 行／stderr 0 行。`tools/p5d8_verify.sh` 现 **9 道门**（P5d8a 六道＋P5d8b 三道）：
  `artifacts_stale` 入库件＝重跑件、`current_manifest_strict` 清单被真校、`manifest_no_invention` 每条有出处、
  `conflicts_excluded` 冲突路径不入册、`tally_expectations` 11 项读数钉值、`legacy_ledgers_not_strict` 六份旧台账 `--strict` 必须仍红（负对照）、
  `repin_derived` 冲突现值钉＝现场复算的派生件、`repin_strict` 那 11 条被真校、`repin_set_eq` 现值钉 ⇄ 冲突账集合相等且与 1298 条清单互斥。
  台账份数本身是活数（新增一份 checksums 它就 +1，P5d8b 落库把 150 抬成 151，P5e1 的 `evidence/p5e1_play_l8.sha256` 再抬成 152）⇒ 它钉在门 5 的期望值里，改必留痕。
  **P5e1 连带账**（改工具字节必牵动普查，逐项见 `evidence/p5e1_play_l8.md` §8）：门 5 的 12 项 `EXP_*` 里 **6 项重钉**（151→152 份／1786→1802 条机器条目／1341→1351 match／16→22 mismatch／1277→1274 条现钉／9→15 条冲突＝`EXP_REPIN` 同步）；六件普查产物＋`evidence/p5d8b_checksums.txt`（9→15 条）＋12 件自校验单**全部重派生**；`tools/p5d8_verify.sh` 现值 `93db1d9c2467…`。
  **P5e2 连带账**（同一本账，逐项见 `evidence/p5e2_game_xcheck.md` ⑧）：新增台账 `evidence/p5e2_game_xcheck.sha256`（4 条）
  ⇒ 门 5 的 12 项 `EXP_*` 里 **4 项重钉**（152→153 份／1802→1806 条机器条目／1351→1355 match／1274→1278 条现钉；
  mismatch 22、冲突 15＝`EXP_REPIN` 15、`MISSING_*`／`AMBIGUOUS`／`DECLARE_ONLY` 均不变）；普查六件＋`p5d8b_checksums.txt`
  ＋12 件自校验单再重派生一轮；`tools/p5d8_verify.sh` 现值 `4b9dcdd602a2…`。
  本批还把 `tools/p5e1_gen_evidence.js`（现值 `ea87d2ba41f6…`）的四处硬编码陈述改成随普查差额派生——**重放派生件时因果句也会过期**，
  这条口径记在 `evidence/p5e2_game_xcheck.md` ⑧，不是 P5e1 的读数被改。
  **P5e16 连带账**（同一本账，逐项见 `evidence/p5e16_res_oracle_xcheck.md` ⑪）：新增台账 `evidence/p5e16_res_oracle_xcheck.sha256`（3 条＝工具＋json＋md）
  ⇒ 门 5 的 12 项 `EXP_*` 里 **4 项重钉**（159→160 份／1815→1818 条机器条目／1366→1369 match／1291→1294 条现钉；
  mismatch 20、冲突 11＝`EXP_REPIN` 11、`MISSING_*`／`AMBIGUOUS`／`DECLARE_ONLY` 全不变）；普查六件＋`p5d8b_checksums.txt`＋自校验单重派生一轮，
  固定点 `CONVERGED at iter=1`；`tools/p5d8_verify.sh` 现值 `a5dca35f7cb4…` ⇒ 九子门 rc=0。
  **P5e17c 连带账**（同一本账，逐项见 `evidence/p5e17_full_rerun.md`）：新增台账 `evidence/p5e17_full_rerun.sha256`（2 条＝json＋md）
  ⇒ 门 5 的 12 项 `EXP_*` 里 **4 项重钉**（160→161 份／1818→1820 条机器条目／1369→1371 match／1294→1296 条现钉；
  mismatch 20、冲突 11＝`EXP_REPIN` 11、`MISSING_*`／`AMBIGUOUS`／`DECLARE_ONLY` 全不变）；普查六件＋`p5d8b_checksums.txt`＋自校验单重派生一轮，
  固定点 `CONVERGED at iter=1`；`tools/p5d8_verify.sh` 现值 `a5dca35f7cb4…`→`4efb70441cdb…` ⇒ 九子门 rc=0（`current_manifest_strict 条目数 1296`）。
  **P5e17d 连带账**（同一本账，逐项见 `evidence/p5e17_full_rerun.md` §7b 与 §9）：三枚 p5e17 证据件重派生＝json `bfc3450bc69a…`→`d34ec6a5675c…`／md `a5d087affe50…`→`c6bfab33a2a5…`／自校验单两条随动
  ⇒ 门 5 的 12 项 `EXP_*` **零重钉**（161 份／1820 条／1371 match／1296 条现钉全部不变＝本批不新增台账，只换字节）⇒ `tools/p5d8_verify.sh` 字节不变；随动派生件三枚＝`p5d8_current.sha256`＋`p5d8_ledger_entries.jsonl`＋`p5d8_ledger_audit_checksums.txt`，固定点 `CONVERGED at iter=1`；五份清单 workshop 根下 `--strict --quiet -c` 仍 rc=0／0 行／0 行。
  **P5e21 连带账**（同一本账，逐项见 `evidence/p5e21_full_rerun.md`）：新增台账 `evidence/p5e21_full_rerun.sha256`（2 条＝json＋md）
  ⇒ 门 5 的 12 项 `EXP_*` 里 **4 项重钉**（161→162 份／1820→1822 条机器条目／1371→1373 match／1296→1298 条现钉；mismatch 20、冲突 11＝`EXP_REPIN` 11、`MISSING_*`／`AMBIGUOUS`／`DECLARE_ONLY` 全不变）；
  普查六件重跑＝其中**四件字节随动**（`p5d8_ledger_census.jsonl`／`p5d8_ledger_entries.jsonl`／`p5d8_current.sha256`／`p5d8_tally.json`）、**两件不变**（`p5d8_ambiguous.txt` 176 行／`p5d8_declare_only.txt` 108 行＝本批不新增多义或只声明行），自校验单重派生一轮，`p5d8b_checksums.txt` 未动（冲突仍是 11 条）；固定点 `CONVERGED at iter=1`（重钉 `EXP_*` 前后各一遍同读数）；
  `tools/p5d8_verify.sh` 现值 `4efb70441cdb…`→`6a4f6e54028d…` ⇒ 九子门 rc=0；**清单枚数 5→6**＝新增 `evidence/p5e21_full_rerun.sha256`，六份均 strict rc=0／0 行／0 行；
  照登一条**不是新缺陷**的历史事实＝`tools/p5d8_verify.sh` 被历史台账 `evidence/p5e1_play_l8.sha256:9` 钉在 `4b9dcdd602a2…`（＝P5e2 时的它），本枚改它之后该条 verdict 仍 `mismatch`＝仍在既有 20 条 mismatch 账里，`MISMATCH` 现值一字未动（现读）。
  取不到的部分**登记不洗绿**：
  202 条绝对路径／227 条从未入库的 run 产物／176 行多义／108 行只声明路径不带 sha。逐条归因（**22** 条现值不符——P5e1 起；比 P5d8a 多 8 条，
  2 条来自 P5d6 改 `tools/ci_js_battery.sh`、6 条来自 P5e1 改 `p5d2/p5d3` 的 run_all/summarize/mutate 六件，都不是新缺陷＋ 15 条跨台账冲突（同因），
  结论＝历史台账是过去那一刻的指纹、不是现值钉）、反证七例（N-A..N-G）与 P5d8b 四例（N-H..N-K，含两例端到端被上游门遮蔽的照登）
  见 `evidence/p5d8_ledger_audit.md`。
- `tools/p5d8b_repin.js` / `evidence/p5d8b_checksums.txt` — **11 条跨台账冲突路径的现值钉**（P5d8b 立册时 9 条，P5e1 长出 6 条，P5e10 闭合 4 条）（P5d8b＝issue #2 第 2 条的收尾）。
  关键是它**不是人抄的清单**：派生器只从 `evidence/p5d8_tally.json` 的 `cross_ledger_conflicts` 取名单、sha 现读盘、只写裸格式；
  路径取不到文件或越出仓 ⇒ rc=3 拒绝产出。这 11 条一旦入册，**此后每次改它的字节都必须同步改钉**（门 `repin_strict` 会真校到）。
  用法（cwd 必须是 **workshop 根**，清单内是仓内相对路径）：`node tools/p5d8b_repin.js > /tmp/repin.txt` 再与入库件 `cmp`。
- `tools/tr_gen.js` — 从 da65 反汇编取"代码/数据边界+入口标签"，用真 ROM 字节自解码
  生成 `translated/blocks.json`（按物理 PRG 偏移键控的预解码指令块，当前 10151 块/21931 条）；
  运行时证明执行过、但被 da65 误判成 `.byte` 的入口也建块。顺带做上面的 da65 静态对照。
- `LEDGER.md` — 翻译/编译台账 + 运行时命中证据（历史上由 ledger.js 生成）。
- `evidence/` — oracle 侧分析工具（window_exec/int_split，已随瘦身移除）当年产出的
  证据快照（含重生成命令行）：bank 的映射/执行/读数据三分法、解释器指令归因。
- `translated/dyn_entries.json` — 运行时发现的块入口（`machine_xcheck --dump-entries`
  采集，回灌 `tr_gen.js` 再生成），把翻译执行覆盖从 ~85% 推到 99.9%。
- `tapes/` — 输入带（脚本带 + 种子 fuzz 带）；`tools/make_tapes.js` 可再生成。

## 编译层（M1/M2：游戏逻辑 = 生成的 JS，运行时零 ROM 代码）
- `tools/compile_prg.js` → `game/gen/`：
  - `dd2.prg.gen.js` — **每条 6502 指令一个 JS 函数**（29177 个），操作数/地址/分支偏移
    全是字面量，运行期不取指、不译码；中断/帧尾在每条指令边界经 `c.edge()` 采样，
    与逐指令执行的 oracle 同一语义。入口集做**静态流闭合**（块落穿/分支目标/JSR 返回，
    覆盖 reset $FF85 中段这类反汇编无标签、动态轨迹抓不到的入口）。
  - `dd2.codeconst.gen.js` — 被编译代码字节的编译期常量镜像：内存镜像抹掉这些字节后，
    RTS 尾随助读等仍从这里取真值（数据，不是程序）。
  - `dd2.code.ranges.json` — 被编译的代码字节区间（抹零实验的抹除清单，58869 字节）。
- `tools/gen_romdata.js` → `game/gen/dd2.romdata.gen.js` — **数据镜像**（NES 头+CHR+PRG 数据段，
  代码字节已抹成 0xFF）。页面据此做到零 .nes 请求（M2）。
- `boards/dd2/machine.js enableCompiled()` — 装编译产物 + 抹除内存镜像里的 PRG 代码段。
  **抹零即实验**：`machine_xcheck --compiled` 的对照机（本机）里 PRG 代码根本不存在，
  仍与跑真 ROM 的 jsnes 逐帧逐像素一致 ⇒ 执行的是 JS，不是 ROM。
- `tools/compile_diff.js` — 编译产物 vs 裸解释器**逐指令**差分（含数据总线电平），
  默认抹零；跑 600 帧/输入带定位语义偏差用。
- `tools/rom_image.js` — **工具链零 .nes 依赖**的枢纽：从 romdata(数据段+CHR)+codeconst(代码字节)
  重建逐位相同的完整 ROM 图并以抽取期登记 md5 强制校验；全部测试/编译/分析工具经它取 ROM
  （优先级 `--rom 文件` > gen 重建；首抽引导文件**默认禁用**，空仓播种需显式 `--allow-bootstrap`）。`--restore out.nes` 可再生归档。
  实证：把 `../doubledragon/doubledragon.nes` 移走后 `machine_xcheck --compiled` 照跑 PASS。
  `.nes` 只在**首次抽取**时用到（`gen_romdata`/`compile_prg` 的引导路径）；重跑抽取链产物零 diff（幂等）。
- 可玩页=**上一级交付目录** `../index.html`；`node tools/build_bundle.js` 重新打包
  只写唯一一份 `../dd2-bundle.js`。
- `translated/` 仅保留编译输入（blocks/meta/dyn_entries.json）；旧"翻译层"渲染工件
  （banks.gen.js）与 tr_render/window_exec/int_split/ledger 分析工具已瘦身移除，
  历史在 git tag `dd2-workshop-final-20261202`。

## 验收判据（全绿才算数）
```
node tools/run_gates.js                # 一键＝下面 13 条，逐条按 rc 判 + 自证逐帧像素腿跑满
# ↓ 同一张表的展开式（`--buf-every 1`＝逐帧逐像素；单独手敲时不要漏）
node _tests/_klaus6502.js                              # accesses=96241367
node tools/apu_xcheck.js 3000                          # APU 镜像对拍
node tools/machine_xcheck.js 3000 --buf --buf-every 1          # 空闲 boot→title
node tools/machine_xcheck.js 3600 --buf --buf-every 1 --tape tapes/tape_script.json
node tools/machine_xcheck.js 3600 --buf --buf-every 1 --tape tapes/tape_fuzz.json
node tools/machine_xcheck.js 20000 --buf --buf-every 1 --tape tapes/tape_long.json
node tools/machine_xcheck.js 20000 --buf --buf-every 1 --tape tapes/tape_fuzz_long.json
node tools/machine_xcheck.js 3000 --buf --buf-every 1 --compiled
node tools/machine_xcheck.js 3600 --buf --buf-every 1 --compiled --tape tapes/tape_script.json
node tools/machine_xcheck.js 3600 --buf --buf-every 1 --compiled --tape tapes/tape_fuzz.json
node tools/machine_xcheck.js 20000 --buf --buf-every 1 --compiled --tape tapes/tape_long.json
node tools/machine_xcheck.js 20000 --buf --buf-every 1 --compiled --tape tapes/tape_fuzz_long.json
node tools/compile_diff.js 600          # 逐指令（含 dataBus），默认抹零
node tools/gate_selfcheck.js            # 闸门自检：分叉真注入一次，三闸必响；回植旧缺陷必漏放
# 以上各加 --translated 再跑一遍：tr% 99.9 且仍 byte-exact
# --rendered 这条**当前检出跑不起来**（2027-01-01 实测，不是笔误就是上文 191 行说的那次瘦身）：
#   产物 translated/js/banks.gen.js 不在盘上 ⇒ `node tools/machine_xcheck.js 30 --translated --rendered`
#   ⇒ rc=1 `Error: Cannot find module '.../workshop/translated/js/banks.gen.js'`（require 点在 boards/dd2/machine.js），
#   MACHINE XCHECK 行数 0。要跑它得先从 tag `dd2-workshop-final-20261202` 恢复那份产物；
#   在恢复之前它不是"判据少一条"，而是**前提缺失**（NA），见 evidence/p5e3_idiom_xcheck.md ⑤。
# 改核后重新采入口：跑长带加 --dump-entries，再 node tools/tr_gen.js
# 口径核对（不改模拟器，只出证据）：
```

### 判据口径（2026-12-31 校正，此前的写法有 overclaim）
- **"逐帧逐像素"由 `--buf-every 1` 建立**：每帧比一次 256×240=61,440 枚 RGB 打包值（严格不等即红），
  外加终检一帧 ⇒ PASS 行自报 `buf checks=<帧数+1>`；`run_gates.js` 会核这个数，少一枚即红。
  只写 `--buf` 是**旧口径＝只比最后一帧**，2 万帧带也只比 1 帧——那时"逐帧逐像素"不成立。
  代价实测很低（2 万帧带多 ~5s），没有理由不用 `--buf-every 1`。
- **像素腿不是状态腿的冗余位**：状态侧 ram 哈希只采 `$0000..$07FF` 每 7 字节一枚，
  不覆盖 VRAM／调色板／OAM／属性表——`gate_selfcheck` 的 `P1` 格就是拿"状态逐字段等、
  只有一帧画面分叉"的注入把这层盲区钉住的（该注入对旧口径完全隐形）。
- **rc 语义**：`machine_xcheck` / `apu_xcheck` / `compile_diff` 三条自 12-31 起 FAIL 退非 0。
  在此之前它们的"绿"只是 stdout 里的一行字——**旧日志里的 rc=0 不代表当时判据绿**，
  引用旧批次"闸门全绿"时以 stdout 的 PASS 行为准（`gate_selfcheck` 的 A2/D3/X1 三格把这三种假绿各留了影像）。

## 已知限制（如实记录）
- oracle 与真机并非同源：jsnes 若干语义与 NMOS 真机不同（例：ISB 实为 SBC 语义、
  0x6C JMP (ind) 按 abs 处理——见 SPEC 表 jmpi 项、reset 走通用 7 周期序列）。
  本项目以"与 oracle 无差错"为验收线；与真机的差异在 README 层面承认而非掩盖。
- **ROM 取指的转写覆盖**：`tools/int_split.js` 显示 tape_long 20000 帧内 PRG(pc>=0x8000)
  解释器指令为 0，即这条长轨迹的每条 ROM 取指都由转写块执行；tape_script 3600 帧还剩
  22 条（同一 CPU 地址在另一种 bank 映射下落到未建块的物理地址，见 `evidence/int_split.txt`）。
  剩余的 tr% 缺口全在 `$07F0: STA $4000 / $07F3: RTS` 这个由游戏自己写进 RAM 的存根上——
  它没有 ROM 字节可转写，按设计留在解释器路径，因此 tr% 的天花板本来就是 99.9x%。
- **不是所有 PRG 都是代码**：16 个 8K bank 在验证轨迹内全部被映射过，其中 8 个执行 0 条
  指令（LEDGER 的 bank0/bank1/bank3 三个 16K 单元命中 0%），但 bank0/1/3 分别有
  830/489/2488 字节被读作数据（`evidence/window_exec_tape_long.txt`）。它们是数据窗口或
  本轨迹未走到的代码，静态转写照旧完成，只是没有执行证据。
- LEDGER 未命中块（深层关卡/未到达分支）只有静态转写证据，无执行证据。
  静态侧的交叉验证：`tr_gen` 把自解码结果与 da65 线性反汇编逐条对照，55135 条可比指令
  中 54952 条助记符同名，唯一差异分类是 `jmp/jmpi`×183（我们给 0x6C 起的名字不同，
  与 jsnes 的 abs 语义口径一致），label 游标 resync 0 次、无法解析行 0 次
  （`translated/meta.json` 的 `static` 段）。
- 帧缓冲对拍为 RGB 数值逐字节相等；音频不做采样级对拍（APU 走寄存器/状态镜像）。
