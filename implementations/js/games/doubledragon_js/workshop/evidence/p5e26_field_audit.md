# P5e26 · 负对照读数件的**字段语义级**对账（＋审计器自己的负对照）

> 起因（issue #2 复审 `2027-01-01T06:08:28Z`「必须保留的限制」第 3 条原文）：
> 「名册闭合只证明成员资格、数量和两侧字节关系，**不证明 JSON 内部字段语义正确**。」
>
> 仓内原有那道 `game_xcheck_neg_json_pins` 只回答"跑批产物 ⇄ 入库件是否逐字节同"⇒ 一枚**字段全错**
> 但两侧同字的 json 照样绿。本批补另一半：把每枚 `p5e*_neg_*.json` 的**字段之间**、
> **字段与盘上实物之间**的关系逐条钉成判据，并给审计器自己上负对照证明它不恒绿。

## 0. 两件实物（都是只读工具，不写仓）

| 实物 | 作用 | sha256 |
|---|---|---|
| `tools/p5e26_neg_field_audit.js` | 字段语义审计器：逐枚 12 条判据（A1–A12）＋跨枚 9 族（X1–X9） | `52746a19fb499e07d50de2a21168ddf04a7ac88c4a688cc3bf48e0319abd3c72` |
| `tools/p5e26_neg_field_audit_selftest.js` | 审计器自己的负对照：18 例字段注入＋1 例空白对照 | `c6769b0b7bf0b6d3005ff4af1f6e199aabcb86a1b2945e229d7a87db0239cdde` |

## 1. 复现（两条命令，均在 workshop 根）

```
node tools/p5e26_neg_field_audit.js --expect-n=4            # 末行 == … ok files=4 checks=66 red=0
node tools/p5e26_neg_field_audit_selftest.js                # 末行 == … ok cases=18 blank=1 bad=0
```

判据总枚数是恒等式而非手抄：**`checks_total = 15N + 6`**（逐枚 12×N ＋ 跨枚 `6 + 3N`，
N＝名册枚数）。N=4 ⇒ 66（本批入库件）；N=12 ⇒ 186（§7 的沙箱预览）。

## 2. 仓内四枚的现读账（本批钉值面＝`evidence/p5e26_field_audit.json`）

| 读数件 | route | frames | maxFirstFail | verdict | firstFailFrame | 被突变正本 | 逐枚判据 | 红 |
|---|---|---:|---:|---|---:|---|---:|---:|
| `p5e2_neg_compiled.json` | `compiled` | 600 | 300 | **CAUGHT** | 133 | `game/gen/dd2.prg.gen.js` | 12 | 0 |
| `p5e2_neg_translated.json` | `translated` | 600 | 300 | **CAUGHT** | 133 | `translated/blocks.json` | 12 | 0 |
| `p5e3_neg_idiom.json` | `idiom` | 600 | **0** | **CAUGHT** | **0** | `idiom/shell.js` | 12 | 0 |
| `p5e3_neg_idiomspan.json` | `idiom-span` | 600 | 300 | **EQUIVALENT** | — | `idiom/shell.js` | 12 | 0 |

verdict 分布 `CAUGHT=3 BLIND=0 EQUIVALENT=1 HANG=0`；仪器同源现读
`tools/machine_xcheck.js` = `eacae86f0c7270795d613b6cb471110b0ac970b1aea34d4635d597444a3330ff`
＝四枚 json 的 `instrumentSha`。

## 3. 逐枚判据（12 条，每枚都跑）

| id | 钉的是什么语义 |
|---|---|
| `A1_schema` | 12 项顶层字段齐且类型对（缺字段/类型漂移先红，后面不猜） |
| `A2_positive_green` | 正本 `rc=0/pass=true/无 failMarker/无 crash/无 fff`——负对照的红只在正本绿的前提下有意义 |
| `A3_positive_full_frames` | `positive.bufChecks == frames`——"跑了"不等于"跑到尽头" |
| `A4_verdict_branch` | 四支路（CAUGHT/BLIND/EQUIVALENT/HANG）各自的专属字段组合，互斥且穷尽；BLIND/EQUIVALENT 还必须真跑满（`negative.bufChecks == frames`） |
| `A5_firstfail_text` | 首叉文本 ⇄ `firstFailFrame` ⇄ `negative.crash` 三者互证。仪器真吐的文本有**两种形状**：状态叉 `frame 133 (cyc 3990591): y $1/$0`（`crash=false`）／崩溃叉 `frame 133: crash O=null M=Error: game crashed (KIL) at pc=$fb96`（`crash=true`）；非 CAUGHT 不许有文本 |
| `A6_firstfail_bounds` | `0 ≤ fff < frames` 且 `fff ≤ maxFirstFail`；**`maxFirstFail=0` 是"必须第 0 帧就咬"的专用配方**（现读只有 `p5e3_neg_idiom`），只允许配 `fff=0`，不许被读成"没设上界" |
| `A7_mutation_real` | `pristineSha ≠ mutatedSha` 且两枚都是合法 sha；`target/anchor/mutation` 三段描述非空——防"根本没突变" |
| `A8_instrument_onsite` / `A9_instrument_sha` | 声称用的仪器在盘 ＋ `instrumentSha` ＝ 盘上现读 |
| `A10_flags_consistent` | `caught` / `prompt` 两布尔 ⇔ `verdict`（现口径：只在 CAUGHT 时为 true） |
| `A11_idiom_routines` | idiom 系腿必带正整数 `idiomRoutines`（现读 919）且正负两侧同值；非 idiom 腿**不许**带——防两条路线的读数件混成同一形状 |
| `A12_tape_onsite` | 声称用的带子在盘（四枚均 `tapes/tape_script.json`） |

## 4. 跨枚判据（9 族）

| id | 钉的是什么 |
|---|---|
| `X1_route_unique` | route 两两不同名（重名＝名册虚增） |
| `X2_expect_n` | 枚数 ⇄ `--expect-n` 钉值（"条数即判据"口径照抄） |
| `X3_filename_route_*` | 文件名段 ⇄ 内部 `route`（去 `-_` 归一后同名） |
| `X4_at_least_one_caught` | **整批至少一枚 CAUGHT**：一枚都没咬＝差分仪或突变配方已失效，比"全绿"更该红 |
| `X5_one_pristine_per_target` | 同一正本只能有一枚 pristine 指纹（否则"同一个正本的两种说法"） |
| `X6_mutated_sha_unique` | mutatedSha 两两不同（同值＝两枚腿其实是同一个突变） |
| `X7_route_target_*` | route ⇄ 被突变正本的对照表（`compiled→game/gen/dd2.prg.gen.js`／`translated→translated/blocks.json`／`idiom*→idiom/shell.js`） |
| `X8_pristine_matches_disk_*` | **本工具最硬的一条**：json 声称的 `pristineSha/pristineBytes` ＝ 今天盘上那份正本 |
| `X9_verdict_roster` | verdict 分布账（人读，配合 `--expect-n` 才成为判据） |

X8 的两条口径值得单列：① 正本解析按 `[workshop 根, 其上一级]` 依次试——`game/gen/**`、`translated/**`
在 workshop 根下，而 `idiom/shell.js` 实际住在 `../idiom/shell.js`（本工具只读它）；② 正本哪天重新生成，
这批负对照的"同长同操作数单指令突变"前提就**悄悄失效** ⇒ 本门红，而不是继续绿。

| target（json 里写的） | 盘上解析到 | 声称 ⇄ 现读 |
|---|---|---|
| `game/gen/dd2.prg.gen.js` | `game/gen/dd2.prg.gen.js` | `541c864b56c9d542…`／26195694 ＝ 现读 ✅ |
| `translated/blocks.json` | `translated/blocks.json` | `ee2a00a5c544ec21…`／210777 ＝ 现读 ✅ |
| `idiom/shell.js` | `../idiom/shell.js` | `e69b8dc14e2d8926…`／3326 ＝ 现读 ✅ |

## 5. 审计器自己的负对照（`…_selftest.js`：18 例注入＋1 例空白，全被咬）

机理：拿仓内 4 枚真读数件做底本，复制到临时目录后**每例只注入一处字段缺陷**，要求审计器
①退出码非 0 ②红项里点名该例指定的那条判据 id；另有一例**什么都不改**必须绿（防"临时目录里本来就跑不出绿"）。

| # | 注入的缺陷 | 点名判据 |
|---:|---|---|
| 1 | `firstFailFrame` 手填成 9999 | `A6_firstfail_bounds` |
| 2 | `firstFailFrame = maxFirstFail + 1` | `A6_firstfail_bounds` |
| 3 | `maxFirstFail=0` 的腿配 `fff=5`（0 被当成"没上界"） | `A6_firstfail_bounds` |
| 4 | `pristineSha` 换成另一枚合法 sha | `X8_pristine_matches_disk` |
| 5 | `pristineBytes + 1`（同长前提被改掉） | `X8_pristine_matches_disk` |
| 6 | `mutatedSha = pristineSha`（其实没突变） | `A7_mutation_real` |
| 7 | `positive.pass = false` | `A2_positive_green` |
| 8 | `positive.bufChecks = frames - 1` | `A3_positive_full_frames` |
| 9 | EQUIVALENT 腿 `negative.bufChecks = null`（"没咬"伪装成"没跑"） | `A4_verdict_branch` |
| 10 | `verdict=CAUGHT` 但 `caught=false` | `A10_flags_consistent` |
| 11 | 状态叉文本配 `crash=true` | `A5_firstfail_text` |
| 12 | 崩溃叉文本配 `crash=false` | `A5_firstfail_text` |
| 13 | 首叉文本里的帧号手改成另一枚 | `A5_firstfail_text` |
| 14 | 非 idiom 腿塞进 `idiomRoutines` | `A11_idiom_routines` |
| 15 | `instrumentSha` 换成全零 | `A9_instrument_sha` |
| 16 | `tape` 指向不存在的带子 | `A12_tape_onsite` |
| 17 | `route` 与另一枚重名 | `X1_route_unique` |
| 18 | 删掉 `verdict` 字段 | `A1_schema` |
| — | 空白对照（底本原样） | 必须 rc=0 ✅ |

## 6. 本工具**不能**证明什么（口径边界，照登）

- 它证明的是**字段之间／字段与盘上实物之间自洽**，不证明字段值本身来自一次真跑——那仍由
  `game_xcheck_neg*` 那几道跑批门（现场重跑＋产物对拍）负责；两道门缺一都缺一半。
- 它不重跑 emulator，因此**不能**发现"仪器换了但 json 里的 `instrumentSha` 也跟着改成新仪器"这类
  两侧一起漂移；那由 `p5d8` 台账普查与 `p5e4b_json_pins.sha256` 的现值钉负责。
- 判据表里 route⇄target（X7）与 verdict 组合（A4）是**人写的期望**；新增腿时必须同步扩表，
  否则新腿会在 X7 红——这是有意的摩擦，不是误报。

## 7. 尚未入库的八腿预览（**(乙) 沙箱** 12 枚，**不是本批仓内实物**）

在 `/tmp/p5e261/ws`（(乙) 档沙箱，含八枚待批腿的读数件）同一枚审计器现读：
`ok files=12 checks=186 red=0 verdicts=CAUGHT=5,BLIND=1,EQUIVALENT=4,HANG=2`，逐枚 12 条全绿。
新增 8 条 route＝`idiom-single-{nmi,left,guard}` ＋ `idiom-multispan-{nmi,left,right,first,busy}`；
两条 HANG 腿的专属组合（`rc=-1/timedOut=true/SIGKILL/timeoutSec=hangSec=60/无 fff`）与
`X4_at_least_one_caught`（CAUGHT 由 3 枚升到 5 枚）都在同一套判据下过。
**照登限制**：该读数依赖沙箱目录与未入库的八枚 json，批准上仓前不得当作仓内实物引用。
