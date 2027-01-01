# P5e10 · BLIND 补齐＝两路口径＋8 枚"第二证人对"（issue #2 审核 §4 第④条）

取证时间：2027-01-01（本机 node v22.23.2／workshop=`/tmp/p5b168dev`；读数全部来自 `--measure`/正式跑批的 json 落盘件，非手记）。
被审的那一句＝审核 §4 第④条"BLIND 5+5 仍属声明性盲区……请为关键 BLIND 补第二判据或写明为何不能"。
本批交账：**10 枚 BLIND → 8 枚补上第二证人（各一对格子）＋2 枚写明"为何不能"**；顺带把 BLIND 这个分类本身改成两路口径。

## ① 先自揪：旧口径的 BLIND 是**单边**的，可以没牙也记成 BLIND

旧 runner：`want_green = role in ("BASE","GREEN","BLIND")` ⇒ BLIND 只跑"摘掉声明腿"这一遍，绿就算 BLIND。
⇒ 一枚格子只要**摘掉声明腿后绿**就登记成盲区，**从没验过"什么都不摘时它确实红在那枚声明腿上"**。
两条腿都没牙的格子（突变根本不产生任何可观察后果）在这套口径下与真盲区**逐字同形**。
新口径（两本电池同步）：BLIND ＝ 半边 A「什么都不摘 ⇒ 必须红在声明腿」**∧** 半边 B「摘掉声明腿 ⇒ 必须转绿」，
两半都成立才判 `BLIND`；半边 A 绿 ⇒ `BAD`（这枚"盲区"其实无人抓＝假交底）；半边 A 红在别处 ⇒ `WRONGGATE`（声明的腿写错）；
半边 B 仍红 ⇒ `WRONGGATE`（本格已经有第二证人，不许再赖在 BLIND 里＝逼下一批改分类）。
配套加参数（同批）：`--only <格子名,逗号>`／`--no-skip`（忽略 skip），就是为了能把任意一格按两路口径复测。

## ② 动手之前先测的十格基线（旧判据字节，`--only … [--no-skip]`）

| 格子 | 半边 A（不摘）实测 | 半边 B（摘声明腿）实测 |
|---|---|---|
| `blind_dw_depth_pin` | 红 `PIN`（depthKeysDW 直方键名不符） | 摘 PIN ⇒ 绿 |
| `blind_a_only` | 红 `A`（boot≥2 不是同一张 cpu.compiled） | 摘 A ⇒ 绿 |
| `blind_s1_only` | 红 `S1`（名册审计条数少于门数） | 摘 S1 ⇒ 绿 |
| `blind_k_owner_only` | 红 `K`（遗留钩归属判定不符） | 摘 K ⇒ 绿 |
| `blind_e_r2_only` | 红 `E`（r1⇄r2 运行流不逐字等） | 摘 E ⇒ 绿 |
| `blind_a2_only` | 红 `A2`（复位后实例件换了） | 摘 A2 ⇒ 绿 |
| `blind_j4_sha_only` | 红 `J4`（producerSha≠盘上仪器） | 摘 J4 ⇒ 绿 |
| `blind_t_quiet_only` | 红 `T`（quiet/pause g245 合计≠0） | 摘 T ⇒ 绿 |
| `blind_x_only` | 红 `X`（末态差在 cyc） | 摘 X ⇒ 绿 |
| `blind_pin_only` | 红 `PIN`（arr_teardown_g245_pause 钉=2684 实测=2685） | 摘 PIN ⇒ 绿 |

⇒ 十格**确实**都只剩一条腿（不是空口声明），本批的补法有靶子。旧字节＝`p5d2_summarize.js 138c9e346f8f0cf7…`／`p5d3_summarize.js 1628b4830adc29b4…`。

## ③ 新腿清单（第二证人只认"两个此前无关系的字段之间的关系"）

纪律（沿用段 234⑥d）：把同一条判据换个 tag 报出来＝**改名**，不算牙。以下每条都写明"比的是哪两枚独立读数"。

`tools/p5d2_summarize.js`（字节 `138c9e346f8f0cf7…` → `711233cc22ead297…`）
1. **T**：`doublewrap` 层号直方的**逐层枚数** ⇄ 同带同 boot 同门在 `teardown` 档的**到站枚数**（跨两次跑的直方对读；行为等价由 P 腿 fp 逐字段等式兜住）。抓"塞一枚永不到站的层号"与"某层枚数被改"。
2. **R**：仪器自报的表实例旗标 ⇄ 整张编译表扫描读数——`sameTable===false ⇒ startAudit.table.hooked===0`（换了新表不可能还带着上一 boot 装的钩）。
3. **R**：逐门"遗留钩是不是自家留的"的判定枚数 ⇄ 全表扫描里自家钩的枚数（`count(preIsLeftoverMine===true) === st.hooked`）。
4. **J4**：`startAudit.idiom.checked` ⇄ `ROSTER_PAIRS`（**本件从盘上 idiom 模块现算**＝919）；与 S1 的分野＝S1 只做运行时三方核（在册性⇄冻结字面⇄运行时名册），来源不同。
5. **J4**：r2 复跑件的**结构面**（此前整份 r2 只有 E 一枚读者，且 E 只做整文本比等）：`boots⇄1+resetFrames.length`／带·帧·档标签／`boot`·`bootend` 行数⇉boots／`resetsSeen⇉b`／**每枚 boot 起始帧⇉`tail.resetFrames[b-2]`（b=1⇒0）**／末 boot 结束帧⇉带帧数。缺件仍归 E 报（不把两腿红因搅在一处）。
6. **T**（覆盖面扩大，不作任何一格的第二证人）：`ΣrawDepth===arrivals` 由"只查 teardown／no-teardown"扩到**四档全查**。

`tools/p5d3_summarize.js`（字节 `1628b4830adc29b4…` → `3c445536aa4ebd7c…`）
7. **K**：四件 segend 上 `sameTable===false ⇒ table.hooked===0`（旗标⇄扫描互咬；正对照下旗标恒 true ⇒ 恒不触发）。
8. **SRC（新腿，同源）**：六份运行流（4 件×本带 ＋ control/teardown 的 r2）**之间** `producerSha/installerSha/staticSha` 跨带互等、`tapeSha` 按**带**互等。与 J4 的「运行流⇄**盘上**件」是两条不同关系 ⇒ 摘掉 J4 后"某一份流的来路被单点改掉"仍有证人；只重录盘上件而六份流没重跑 ⇒ 只有 J4 红、SRC 不红。口径＝互等而非等于字面 ⇒ 仪器换版不必改本腿。
9. **PIN 第 8 键** `fpLastCtrlCyc_<band>`＝不挂钩档末段 `fp.cyc`（六带字面值全部 `--dump-pin` 实测回填：pause 107209822／over 604544172／bossinj 1786830037／play_l4 1965513046／play_l6 2739806056／play_l8 2858928067）。此前没有任何 PIN 键钉过末态**时钟**，四件同步改时钟的漂移（摘掉 X 即无人问）现由本键兜住。

## ④ 补上的 8 对＝16 格（同一枚突变跑两遍；实测取自 `evidence/p5d2_mutate.json`／`p5d3_mutate.json`）

| 格子 | 突变 | skip | expect | 实测 actual |
|---|---|---|---|---|
| `cross_dw_depth_t` | doublewrap/pause b1 g245 直方塞 `"3":0` | PIN | T | **T** |
| `cross_dw_depth_pin` | 同上 | T | PIN | **PIN** |
| `cross_a_sametable_r` | no-teardown/bossinj b2 `sameTable=false` | A | R | **R** |
| `cross_a_sametable_a` | 同上 | R | A | **A** |
| `cross_s1_checked_j4` | no-teardown/pause b1 `checked=15` | S1 | J4 | **J4** |
| `cross_s1_checked_s1` | 同上 | J4 | S1 | **S1** |
| `cross_k_owner_r` | `preIsLeftoverMine=false` | K | R | **R** |
| `cross_k_owner_k` | 同上 | R | K | **K** |
| `cross_e_r2_j4` | r2 boot1 `f+1` | E | J4 | **J4** |
| `cross_e_r2_e` | 同上 | J4 | E | **E** |
| `cross_a2_sametable_k` | teardown/bossinj seg0 `sameTable=false` | A2 | K | **K** |
| `cross_a2_sametable_a2` | 同上 | K | A2 | **A2** |
| `cross_j4_sha_src` | teardown/pause tail `producerSha=0×64` | J4 | SRC | **SRC** |
| `cross_j4_sha_j4` | 同上 | SRC | J4 | **J4** |
| `cross_x_lastfp_pin` | 四件末态 `fp.cyc+1000` | X | PIN | **PIN** |
| `cross_x_lastfp_x` | 同上 | PIN | X | **X** |

⇒ 每格都是**两半各自实测**过：摘旧腿红在新腿 ∧ 摘新腿红在旧腿。旧腿的牙没被"补新腿"抵掉。

## ⑤ 补不上的 2 枚，照登"为何不能"（不留空话）

- `blind_t_quiet_only`（quiet 件 `tail.totalArrivals.g245 +1`）：quiet 档不挂钩，到站合计**只有一个观测面**；与它有关系的只有 T 腿自己的 `Σ段⇄tail 合计`——把同一条判据换个 tag 再报一次＝改名。⇒ 保持 BLIND，`expect=T`（半边 A 实测红 T，半边 B 摘 T 转绿）。
- `blind_pin_only`（teardown/pause seg0 `g245.arrivals +1`）：某带某门到站的**绝对数**只被 PIN 一枚钉住；第二证人需要**第二台仪器**给出同一路读数，而 p5b168 发布件没有 RES 路读数（X 腿比的是 std 八门与末态 fp，不含逐门到站）。⇒ 保持 BLIND，`expect=PIN`。**这格恰恰是 PIN 存在的理由**，不是可以就地补上的洞；要补得先发布第二台仪器的读数（记在段末待办）。

## ⑥ 分类连带动账（改判据 ⇒ 记账）

- `pin_dw_depthkey`（doublewrap/pause b1 **gnmi** 塞 `"9":0`）：新腿 T 在文件里排在 PIN 之前 ⇒ 实测红点自此落 `T`，`expect` 随实测 PIN→**T**；PIN 的 `depthKeysDW` 降为**第二**证人，其牙由 `cross_dw_depth_pin`（摘 T 仍红 PIN）证明。**不读成"两支都有牙"**——一格只报第一红。
- `s1_checked_shrink`／`s1_checked_variance`：同理 `expect` S1→**J4**；S1 自己的牙由 `cross_s1_checked_s1`（摘 J4 仍红 S1）证明。
- `_x_std` 突变子随之修正：doublewrap 那 +2 从"全记在层 1"改成"**两层各 +1**"。首轮实测里 `x_std_g245`／`x_std_gnmi` 先撞了新加的"逐层枚数⇄teardown 到站"⇒ 那是突变自身不自洽（跨仪器对读的意图被无关守恒面截走），不是 X 腿的牙；修正后两格实测仍红在 `X`。
- 电池 TALLY（＝判据变了，不是跑出来的抖动）：p5d2 `90→98` 格，`{BASE 1, CAUGHT 84, REGISTER 8, GREEN 5}`（BLIND 0）；p5d3 `40→46` 格，`{BASE 1, CAUGHT 38, REGISTER 1, BLIND 2, GREEN 4}`。两本正式跑批 rc=0。
- `p5d3_mutate.py` 的 `TAGRE` 加 `SRC`：没登记时 SRC 的红被读成 `OTHER` ⇒ `cross_j4_sha_src` 会假报 `WRONGGATE`（本批真实踩到，先补 TAGRE 才拿到 `SRC` 这个红点名）。

## ⑦ 本批自揪（仪器坑，照登）

1. **第一版给 `blind_dw_depth_pin` 挑的第二证人不咬**：先做的是"ΣrawDepth⇄到站 扩到四档"，实测摘 PIN 仍**绿**（`/tmp/p5e11_d2_skip.log`）——该突变只是**加一枚值为 0 的键**，任何求和式都看不见它。真正咬得住的是"逐层枚数⇄teardown 到站"（层 3 的 0 ≠ 该门 teardown 到站 2663）。⇒ 教训：**候选证人必须先实测再登记**，"这条守恒律覆盖面更大"不等于对这一格有牙。
2. **`SRC` 首轮假红在自家脚下**：第一版把 `tapeSha` 也全局互等，而每带用的是自己的带子 ⇒ 基线当场红。改成 `tapeSha@<带>` 按带互等、仪器 sha 三枚跨带互等，基线才绿。**互等口径写错＝自己造红**。
3. **改判据会挪动既有格子的红点归属**：新腿插在文件里的位置＝判据优先级（`bad()` 首红即抛）。本批三枚格子（`pin_dw_depthkey`／`s1_checked_*` 两枚）的红点因此换腿，全部按实测重钉并在 ⑥ 记账，不偷偷改 expect。
4. **入库证据件是陈的**（本轮普查才发现）：`evidence/p5d2_boot_lifecycle.{json,md}` 与两本 `*_mutate.json` 自 P5e1（5 带→6 带）起**没重导**——md 里没有 `play_l8` 行、格子数停在 90／40，而工具里已是 6 带 93／43。⇒ 本批按 checksums 里的 `rerun:` 命令重导六件（md 现有 play_l8 行、PIN 文案 10 键×**6** 实测钉）。旧入库件与旧字节自洽（校验单也自洽），所以九子门一直是绿的——**"台账自洽"从来不等于"台账新鲜"**，这条记进盲区。

## ⑧ 台账连带账（全走派生，不手抄）

- 改了 4 枚**被钉的工具字节**：`p5d2_summarize.js 711233cc22ead297…`／`p5d2_mutate.py 18a21ffdfc1e1942…`／`p5d3_summarize.js 3c445536aa4ebd7c…`／`p5d3_mutate.py 0690683823ea2a34…` ⇒ 随之随动 `evidence/p5d2_boot_lifecycle_checksums.txt`（3 件产物 sha＋2 枚 tool 行）／`evidence/p5d3_res_pin_checksums.txt`（同）／`evidence/p5e1_play_l8.sha256`（4 枚 tool 行）／本件 `evidence/p5e10_blind_fill.sha256`；`evidence/p5d8b_checksums.txt` 由 `tools/p5d8b_repin.js` 重派生。
- 六枚运行流校验单里的 `run:` 行**一字未动**＝本批没重跑长跑，只换了"读同一批运行流的判据字节"。
- 普查固定点与九子门读数见 HANDOFF 段 235（迭代到 `CONVERGED` 后 `bash tools/p5d8_verify.sh` rc=0）。

## ⑨ 盲区照登（不得读成已覆盖）

- 本批全部是本机读数：`.github/**` 一字未动 ⇒ **JS 电池在 Actions 里运行次数仍 0**；本批改了 `workshop/**` ⇒ 会触发 Rust core（它不读本线字节），其自身 Actions 读数由下一段补记。
- "两枚仪器互相印证"不等于"对真机正确"：新腿都是**运行流内部读数之间**的关系（除 X 跨 p5b168 那一条），oracle（jsnes）对 RES 路仍未对拍。
- 半边 A 只证明"这枚突变在摘腿前红在声明腿"，不证明声明腿**只会**抓这枚突变（红点归属＝文件里的第一红＝优先级，是仪器的排布而不是物理事实）。
- 未动的审核 §4 余项：②Actions 接入仍等 A/B/C 三问的裁决（未经用户同意不在 issue 上发言）；idiom 其余形状的突变覆盖仍空；`--rendered` 前提（需从 tag `dd2-workshop-final-20261202` 恢复 `translated/js/banks.gen.js`）仍缺。
- `blind_pin_only` 要补需要第二台仪器发布逐门到站读数；`blind_t_quiet_only` 要补需要给 quiet 档造一枚独立读数——两者都不是"再写一条判据"能变出来的。
