<!-- 本文件＝段 261 那枚 /tmp kit 自带 README 的**原文照登**（保留作对账底本，故没改它一个字）。
     入仓版用法与差异请看 ../README.md 与本目录 land.sh 的头注：
     ①kit 根不再写死 /tmp/p5e264/kit；②日志名按模式区分；③sidecar 台账改为落地时现算派生
     （下文"各 9 枚（八枚 json＋sidecar）"随此变成"8 枚 json＋派生 sidecar"）；④land_b.sh 不再单列。 -->
# 提案落地 kit（八枚 P5e14 形状腿进 full 档）——批准后才跑

## 用法
    bash /tmp/p5e264/kit/land.sh <workshop_root> <A|B> [smoke|full|none]
- `A`＝八枚腿全用现带子 `tape_script@600`（**不动冻结件**，`p5e2_game_xcheck_neg.js` 保持 `82a4c659c2dd…`）
- `B`＝其中 `idiom-multispan-nmi` 一枚换 `tapes/tape_2p.json@11000`＋`--timeout 300`＋`--max-first-fail 3100`
  ⇒ 该枚角色从 `BLIND` 翻成 `CAUGHT`（`firstFailFrame=3043`）**⇒ 必须另批批准动 `tools/p5e2_game_xcheck_neg.js:110` 的 expect**
- `none`（缺省）＝只落字节＋固定点＋九子门；`smoke`／`full`＝再跑电池（`full` 需整树，见下方坑）

## 落地动作（STEP 序）
1. 四枚补丁，一律 `-p0` 从被改文件所在目录起：`01`(电池·甲) → [`03`(乙带子/判据) → `04`(冻结件 expect)] 只在 B；`02`(README 提案文案) 两档都打
2. 读数件：`files/`(乙) 或 `files_A/`(甲) 各 9 枚（八枚 json＋sidecar），落 `evidence/` 后用同目录 `MANIFEST.sha256` 做 `--strict --quiet -c` 核验
3. `repin.py`＝手工重钉 **4 枚单册台账**（`p5e4b_json_pins.sha256`＝电池；`p5e14_idiom_shapes`／`p5e2_game_xcheck`／`p5e3_idiom_xcheck`＝冻结件）——这四处都**不在** `p5d8b_repin.js` 的自动重钉集内；另把 `p5d8_verify.sh` 的 4 项 `EXP_*` 按现读 tally 回灌
4. **迭代** `repin.py`＋`fp.sh` 到 `tools/p5d8_verify.sh` 字节不再变（实测 iter=2 到位、iter=3 确认）——一轮不够＝自指（`EXP_*` 改的正是被 selfsum 制品 `p5d8_ledger_audit_checksums.txt` 钉着的那枚件）
5. 九子门 `tools/p5d8_verify.sh`（期望 `gates=9 rc=0`，tally `163/1830/1381/1306`，`EXP_VERIFY_SHA 0cc7412d1a0bbb19…`）

## 三条实测口径（都是踩出来的）
- **补丁一律 `diff -u --label <裸文件名>`＋`-p0`**；绝对路径头＋`-p9` 靠 GNU patch 的文件名搜索兜底，换目录名就 `can't find file to patch`
- **补丁落地后必做两件事**：`bash -n "$W/tools/ci_js_battery.sh"` ＋扫命令位置的字面转义
  `grep -n '\\n[[:space:]]*\(run\|allgrep\|say\|na\|red\)'`（段 260 那枚补丁就是栽在字面 `\n`：判据串永不匹配＋下一条 `run` 被吞成参数）
- **`git archive` 只导出 dd2 前缀 ⇒ `workshop/core/cpu/mos6502.js`（symlink）悬空** ⇒ 这种树里跑电池必在 `game_xcheck_tr` 红 `MODULE_NOT_FOUND`；复现性只做字节比对，跑批要整树

## 已验证（2027-01-02，本地读数，**不是 CI**）
- `land.sh … B none` 从 tip `4d5008c8` 干净导出落出的树 ⇄ 受 full 检验的 (乙) 沙箱：`diff -rq` 零实差
- `land.sh … A none` 落出的树 ⇄ 段 258 受 `full rc=0／gates=57／wall=4232 s` 检验的 (甲) 沙箱：`diff -rq` 零实差
- 可选件 `patches/05_readme_notes_optional.patch`（README `f86de6dd674b→c13d8a4652a6262f`，404→406 行）＝墙钟账估算换实测＋加 (乙) 一节；**默认不打**，为让 kit 逐字节复现受检树
- 参考件 `README.final.md`（`c13d8a4652a6…`／406 行）＝tip `4d5008c8` 的仓内 README（398 行）依次打 `02`＋`05` 后的终态快照（实测 `cmp` 同值，`398→406` 行），仅供肉眼比对，`land.sh` 不引用它
- ★补记（`01:17–01:20Z`）＝**整树导出直跑已验**（此前的复现性比对只导出 dd2 前缀 ⇒ symlink 悬空不能跑批）＝`git archive 4d5008c8`（整树）分别落 `/tmp/p5e266`、`/tmp/p5e267` → `land.sh … B smoke` 与 `land.sh … A smoke` **都 `rc=0 tier=smoke gates=26 wall=63s`**、名册 sha 都是 `4a7d133b1b6ad9afd8d0…`；B 落 `battery=a0c9056ec018`／`instr=0e6a65e894a1`，A 落 `battery=3bc6a779c603`／**`instr=82a4c659c2dd`（冻结件一字未动）**，两档固定点都 `CONVERGED_BOTH at iter=3`、九子门 `rc=0`（`verify=0cc7412d1a0bbb19`、tally `163/1830/1381/1306`）⇒ kit 的「一条命令到绿」在**未加工过的整树导出**上成立，不再依赖手搓沙箱
