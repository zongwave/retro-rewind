# P5e7 · 给"三条无牙账"补牙：`game_xcheck_neg_json_pins` 名册闭合（旧字节三格＋新字节六格）

机器读数件：本批不产新读数件，改的是**一枚既有门的判据内部** ⇒ **门名零增删，门数账不变**（smoke **26／25**，full **41／40**）
台账：`evidence/p5e7_teeth.sha256`（1 条裸格式＝本件）
闸门字节：`tools/ci_js_battery.sh` `54f51051d44e…` → **`eb2e51d5d285e46a1ab34612edc6f51b8c316ba7771aaefe8d6e047b8c27d5b5`**
反证产物（**不入库**）：`/tmp/p5e7_out/<格名>` ＋ `/tmp/p5e7_logs/<格名>.log`（sha 见 §⑨）

## ① 这三条账从哪来（原文引用，不另立靶子）

`evidence/p5e4b_json_pins.md` §⑥ 逐字：
- 第 1 条「**`$OUT` 缺产物那一支没有牙**……登记为**未测**，不当作已覆盖」；
- 第 2 条「**NA 那一支没有牙**：本机 oracle 恒在盘……本轮没有真造一台无 oracle 的机器去跑」；
- 第 4 条「名单与常量两处仍要**同时**改……新增第五枚负对照 json 时若两处都忘改，**这道门会绿着漏掉它**」。

HANDOFF 段 232⑧ 同口径复述这三条。第 3 条（"只钉字节相等，不证明字段语义正确"）本批**不动**，仍开。

## ② 新判据：两侧名册从盘上派生（插在 oracle 分支内、cmp 循环之前）

```bash
NEG_JSONS=(p5e2_neg_translated p5e2_neg_compiled p5e3_neg_idiom p5e3_neg_idiomspan)
for side in "$OUT" evidence; do
  gn=0
  for f in "$side"/p5e*_neg_*.json; do
    [ -e "$f" ] || continue
    gn=$((gn+1)); b="$(basename "$f" .json)"; hit=0
    for j in "${NEG_JSONS[@]}"; do [ "$b" = "$j" ] && hit=1; done
    [ "$hit" = 1 ] || red game_xcheck_neg_json_pins \
        "$side 侧多出一枚 $b.json 不在名单 ⇒ 新增读数件必须同时进名单与 EXP_NEG_JSON_N 并在 HANDOFF 记账"
  done
  [ "$gn" = "$EXP_NEG_JSON_N" ] || red game_xcheck_neg_json_pins \
      "$side 侧 glob 派生名册 $gn 枚 ≠ 钉值 EXP_NEG_JSON_N=$EXP_NEG_JSON_N ⇒ 名单/常量与盘上名册分家（三处要一起改）"
done
# cmp 循环内另加一条：名单里有、仓内没有 ⇒ red "缺入库件 evidence/$j.json"
```

要点三条：①名册**不是**只有硬编码那一份——`$OUT` 与 `evidence` 两侧各按同一条 glob `p5e*_neg_*.json` **从盘上派生**，
派生出的每一枚必须出现在名单里；②派生枚数必须＝`EXP_NEG_JSON_N`；③两侧都查 ⇒ "产物侧多一枚"与"入库侧多一枚"同一支牙。
`EXP_NEG_JSON_N` 是**无条件赋值**（不是 `${VAR:-4}`）⇒ 常量不能靠 env 偷偷改（这是 §⑤ T-G 那格的副证）。

## ③ 副本口径（先写机理，否则读数会被误读成"牙"）

- 副本必须**整仓**（`cp -a /tmp/p5b168dev`）再删 linked-worktree 的 `.git` 指针件：workshop 之外取件有两处
  （`boards/dd2/machine.js:21` → `core/cpu/mos6502.js` 相对 symlink；`tools/machine_xcheck.js` 的 `require("../../idiom/index.js")`）
  ⇒ 只搬 workshop 会 `MODULE_NOT_FOUND`。删 `.git` ⇒ `repo_clean` NA ⇒ **副本口径 25 门**。
- 副本必须**自己站在固定点上**起跑：本批 worktree 已在固定点（`p5d8_verify` 九子门 rc=0）⇒ `cp -a` 即自洽，
  副本的 `ledger_battery` 天然绿。§⑤ T-G 那格反证了这条前提：裸改常量而不让台账随动 ⇒ 先红在 `ledger_battery`，根本走不到被测腿。
- 造"漏 --json"与"多一枚产物"两格走**仓外 `NODE` 包装器**（env `NODE` 注入，仓内字节一字不动）⇒
  台账链/普查零干扰，只有被测门可能咬。两枚包装器全文：

```bash
# /tmp/p5e7/nodewrap_dropjson.sh —— 只对 route=idiom-span 那条腿抹掉 --json（其余原样透传）
for a in "$@"; do [ "$a" = "idiom-span" ] && SPAN=1; done
ARGS=(); skip=0
for a in "$@"; do
  if [ "$skip" = 1 ]; then skip=0; continue; fi
  if [ -n "${SPAN:-}" ] && [ "$a" = "--json" ]; then skip=1; continue; fi
  ARGS+=("$a")
done
exec node "${ARGS[@]}"

# /tmp/p5e7/nodewrap_extra.sh —— route=idiom 那条腿跑完后，把 --json 产物复制成 p5e9_neg_extra.json
ROUTE=""; JSON=""
args=("$@")
for ((i=0;i<${#args[@]};i++)); do
  case "${args[i]}" in
    --route) ROUTE="${args[i+1]:-}";;
    --json)  JSON="${args[i+1]:-}";;
  esac
done
rc=0; node "${args[@]}" || rc=$?
if [ "$ROUTE" = idiom ] && [ -n "$JSON" ] && [ -f "$JSON" ]; then
  cp "$JSON" "$(dirname "$JSON")/p5e9_neg_extra.json"
fi
exit "$rc"
```

踩过的坑照登：第一版包装器匹配 `idiomspan` 无效——**route 名是 `idiom-span`**（`p5e3_neg_idiomspan.json` 才是文件名）；
`bash -e` 形状的透传测试会被 node 当参数，改用 `/tmp/p5e7/probe_args.js` 探针验透传。那发无效跑日志
`dropjson.log`（`6d0330dcef22…`）留着，它**不算**任何一格的读数。

## ④ 旧字节（`54f51051d44e`，脚本备份 `/tmp/p5e7/ci_js_battery.sh.bak`）：三条账的"补牙前"

| 格 | 构造 | 实测 |
| --- | --- | --- |
| `old_ctrl` | 未改副本 | `CI BATTERY ok tier=smoke **gates=25** wall=**64s**`，`^RED ` 0，本门 `ok (4/4 枚…)`，`ledger_battery ok (1281)`，`repo_clean NA` |
| `na_leg` | **只给 env** `ORACLE=/tmp/p5e7/definitely-absent-jsnes.js`（仓内字节零改动） | **rc=0／`gates=12`**（打印 26 枚 GATE 行＝13 ok＋**13 NA**）；13 枚 oracle 族门**逐枚**打印 `NA (oracle jsnes 不在盘上…)` 且**含本门** `game_xcheck_neg_json_pins NA` ⇒ NA 不静默缺席；`ledger_battery ok (1281)` |
| `dropjson2` | 仓外包装器抹掉 `route=idiom-span` 的 `--json` | **rc=1／RED 1 行**＝`缺产物 /tmp/p5e7_out/dropjson2/p5e3_neg_idiomspan.json（前面那道 run 门没产出 json？…log）`；其前 `…neg_idiomspan ok`／`…_verdict ok`／`ledger_battery ok (1281)` ⇒ 缺产物支**确有牙**，且只它咬 |
| （副证） | 往副本的闸门脚本尾部追加一行注释 | `p5d8_verify` **rc=1 `RED artifacts_stale`** ⇒ 台账链对"闸门字节漂移"有牙，不是空转 |

⇒ 账 1（缺产物）**补牙前就已有牙**，此前只是没测；账 2（NA）**同样已有牙**，此前只是没造过无 oracle 的局面。

## ⑤ 新字节（`eb2e51d5d285`）：名册闭合的牙在哪一侧

| 格 | 构造 | 实测 |
| --- | --- | --- |
| `new_ctrl` | 现役 worktree（git 检出），未改 | `CI BATTERY ok tier=smoke **gates=26** wall=**64s**`，`^RED ` 0，本门 `ok (4/4 枚…)`，`ledger_battery ok (1281)`，`repo_clean ok（与起跑同：6 行既有状态，跑批零新增）` |
| `new_dropextra` | 仓外包装器让产物侧**多出一枚** `p5e9_neg_extra.json`（仓内零改动） | **rc=1／gates=24／RED 1 行**＝`/tmp/p5e7_out/new_dropextra 侧多出一枚 p5e9_neg_extra.json 不在名单 ⇒ 新增读数件必须同时进名单与 EXP_NEG_JSON_N 并在 HANDOFF 记账`；`ledger_battery ok (1281)` |
| `new_evextra` | 副本 `evidence/` 里 `cp p5e3_neg_idiom.json p5e9_neg_extra.json`（**不被任何台账钉**） | **rc=1／gates=24／RED 1 行**＝`evidence 侧多出一枚 p5e9_neg_extra.json 不在名单…`；`ledger_battery ok (1281)` ⇒ 台账链对这枚多出来的读数件**完全无感**，唯一证人就是这道新门（＝正是 §① 第 4 条那一支） |
| `new_dropjson` | 同 `dropjson2` 的构造，跑在**新字节**上 | rc=1／gates=24／RED＝`OUT 侧 glob 派生名册 **3** 枚 ≠ 钉值 EXP_NEG_JSON_N=4` ⇒ 同一构造红因**换了支**：名册枚数在缺产物之前先咬（见 §⑥ 第 1 条） |
| `new_n5` | 只把副本 `EXP_NEG_JSON_N` 改 **5**，**不**让台账随动 | **rc=1／gates=11／RED `ledger_battery`** → 子门 `RED artifacts_stale p5d8_ledger_census.jsonl 与重跑结果不一致` ⇒ 常量住在**被钉的脚本**里，裸改常量走不到被测门（不是被测门的牙） |
| `new_n5fp` | 同改 **5**，但让台账随动：副本内固定点 pass1（`CONVERGED iter=2`，普查 `MATCH 1359→1358／MISMATCH 24→25`）→ `set_exp`（`EXP_ENTRY_MATCH 1359→1358`／`EXP_ENTRY_MISMATCH 24→25`，其余十项不动）→ pass2（`CONVERGED iter=1`）→ 副本 `p5d8_verify` **九子门 rc=0**（`条目数 1281`／`repin_strict 条数 15`） | **rc=1／gates=24／RED 1 行**＝`OUT 侧 glob 派生名册 **4** 枚 ≠ 钉值 EXP_NEG_JSON_N=5`；`ledger_battery ok (1281)` ⇒ 台账链能与改过的常量**完全自洽**（该脚本是跨台账冲突路径，现值钉由 `p5d8b_checksums.txt` 现场派生 ⇒ 随磁盘走），所以"名册 ⇄ 常量分家"只有这道门看得见 |

对照旧字节 T-B（`p5e4b_json_pins.md` §③：只改常量 ⇒ `实比 4 枚 ≠ 钉值 5`）与新字节 `new_n5fp`（`glob 派生名册 4 枚 ≠ 钉值 5`）
⇒ 枚数守卫从"只数名单"变成"数盘上名册"，两侧都咬。

## ⑥ 牙在哪一侧（本批真正要交的结论）

1. **缺产物支在新字节下变成不可达支**：`red "缺产物 …"` 排在名册闭合之后，而名册枚数判据（`$OUT` 侧 glob＝`EXP_NEG_JSON_N`
   ＋每枚都在四元名单里）已经蕴含"四枚都在 `$OUT`" ⇒ 这条 `red` 只在名册判据被摘掉时才可能命中。
   它的**牙由 §④ `dropjson2`（旧字节）作证**，其语义职责在新字节下由 `OUT 侧 glob 派生名册 N 枚` 承担（§⑤ `new_dropjson` 实测）。
   不读成"两支都有牙"。
2. **NA 支有牙**（§④ `na_leg`）：13 枚逐枚 NA 且含本门 ⇒ 不会把"这台机器没 oracle"记成"跑过没红"。
   但它仍不证明 runner 侧的 oracle 供给方式（issue #2 的 B 问未答）。
3. **名册闭合两侧都有牙**（§⑤ `new_dropextra`／`new_evextra`）：产物侧、入库侧各一枚，红因指名"多出一枚不在名单"并写明要同时改的三处。
4. **常量单改不可能不惊动台账**（§⑤ `new_n5`）：`EXP_*` 住在被钉的 `ci_js_battery.sh` 里 ⇒ 裸改必被 `artifacts_stale` 拦下；
   但台账随动之后（`new_n5fp`）台账对"常量含义变了"毫无意见 ⇒ 名册 ⇄ 常量的关系**只有**这道门看得见，这正是本批加的判据。
5. 副证：`EXP_NEG_JSON_N` 无条件赋值 ⇒ env 覆盖不到它（与 `ORACLE`/`NODE`/`OUT`/`JOBS` 可由 env 供相反）。

## ⑦ 不证明（照登，不得读成已覆盖）

1. 名册闭合只钉**名册成员资格／枚数／两侧字节相等**，**不证明** json 里字段语义正确（那是 P5e2/P5e3 各自的 verdict 腿）；
2. 不覆盖 full 档独有产物（两枚长跑 log、p5d2/p5d3 汇总件、突变电池 json）⇒ 那些产物与入库件的字节关系仍是**人工对拍**；
3. 两本突变电池的**十格 BLIND 一条未填**（`{1,74,8,5,5}`／`{1,32,1,5,4}`，段 232 读数）；
4. idiom 其余形状无牙（只有"语义突变必被咬＋等价突变不被咬"两条腿）；长跑腿**不带** `--idiom`；
5. `--rendered` 那条前提缺失：`translated/js/banks.gen.js` 已随瘦身不在盘上，需从 tag `dd2-workshop-final-20261202` 恢复才谈得上配牙；
6. glob 名册只认 `p5e*_neg_*.json` 这一条命名法：新读数件若换个名字（如 `p5f1_neg_x.json` 之外的形态）则**仍不在名册里**
   ⇒ 这是把"忘登记"变成"当场红"的前提，不是自动发现机制；改命名法＝改判据＝另批记账；
7. `LEDGER.md` 不升格为机器台账（口径照旧）；
8. **本批不是 CI**：JS 电池在 GitHub Actions 里运行次数仍是 **0**（`.github/**` 一字未动，A 问未答）；
   §④⑤ 全部是本机／副本读数。issue #2 本批只读未发言，A/B/C 三问仍未获答复，不预支维护者裁决。

## ⑧ 台账连带账（本批动了谁的字节）

- 新增台账 `evidence/p5e7_teeth.sha256`（1 条裸格式＝本件）⇒ 普查随固定点重派生：
  `LEDGERS 155→156`／`ENTRIES 1812→1813`／`MATCH 1359→1360`／`MANIFEST 1281→1282`；
  `MISMATCH 24`／`MISSING_ABS 202`／`MISSING_UNCOMMITTED 227`／`OUTSIDE 0`／`AMBIGUOUS 176`／`DECLARE_ONLY 108`／`CONFLICTS 15`／`REPIN 15` 一字未动。
  普查六件＋`evidence/p5d8b_checksums.txt`＋自校验单 12 件一并重派生；两遍固定点**各 `CONVERGED at iter=1`**（第一遍＝加台账后，第二遍＝`set_exp` 改了 `p5d8_verify.sh` 字节后），两遍九项读数逐字相同（现读：`LEDGERS 156 ENTRIES 1813 MATCH 1360 MISMATCH 24 MISS_ABS 202 MISS_UNC 227 OUTSIDE 0 AMBIG 176 DECL 108 MANIFEST 1282 CONFLICTS 15`）。
- `tools/p5d8_verify.sh` 的 `EXP_*` 由固定点按现读重钉（`EXP_LEDGERS 155→156`／`EXP_ENTRIES 1812→1813`／`EXP_ENTRY_MATCH 1359→1360`／`EXP_MANIFEST 1281→1282`），
  其字节随之改变：`57b0a48cd590…` → **`4ee1e5e75c3f…`**；重钉后 `bash tools/p5d8_verify.sh`＝**九子门 rc=0**（`current_manifest_strict 条目数 1282`／`manifest_no_invention 1282 条全部有 match 出处`／`repin_strict 条数 15`）。
- `tools/ci_js_battery.sh` 字节 `54f51051d44e…` → `eb2e51d5d285…` ⇒ `evidence/p5e4b_json_pins.sha256` 第 1 行随合法改动重钉；
  它同时是跨台账冲突路径的现值钉件（`p5d8b_checksums.txt`）⇒ 由固定点重派生。
- **一字未动**：`tools/machine_xcheck.js`／`tools/p5e2_game_xcheck_neg.js`／四枚 `evidence/p5e{2,3}_neg_*.json`／
  `../idiom/**`／`boards/**`／`core/**`／`tapes/**`／`_tests/**`／`LEDGER.md`／`.github/**`／`implementations/rust/**`。

## ⑨ 日志 sha（`/tmp/p5e7_logs/`，**不入库**，供事后追认）

| 格／件 | sha256（前 12） |
| --- | --- |
| `old_ctrl.log` | `2d4529ca4042` |
| `na_leg.log` | `0aace8f232bc` |
| `dropjson2.log`（旧字节·缺产物支有牙） | `a2342714dd42` |
| `d8_probe_tamper.log`（追加注释⇒`artifacts_stale`） | `beba885ba485` |
| `new_ctrl.log` | `00e9996b52b2` |
| `new_dropextra.log` | `0c8e74a13174` |
| `new_evextra.log` | `2d9319bc83a1` |
| `new_dropjson.log` | `558a7c5e00d6` |
| `new_n5.log`（台账链先拦） | `ddd65ae1f8bc` |
| `new_n5fp.log` | `f9d0def87206` |
| `dropjson.log`（包装器首版匹配错串＝无效跑，不算读数） | `6d0330dcef22` |
| 驱动器 `te_fg.log`／`tg.log`（含 T-G2 固定点与 `set_exp` 全过程） | `b5bdd027b90e`／`2b1692b96507` |
