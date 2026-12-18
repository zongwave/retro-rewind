# HANDOFF — Swashbuckler（Apple II）「跑起来」交接
> 写给接手的 agent（或人）。目标：把 Swashbuckler 玩起来 + 尽可能恢复原盘 HGR 美术。
> 本文件与根目录 `HANDOFF.md`（双截龙 II 主干）无关，勿混淆；DD2 的 HANDOFF 是主线项目，本基线是独立支线。
> 语言：中文（与仓库一致）。环境：Windows PowerShell；本地仓库在 `C:\Zong\Code\retro-rewind`。

## 0. 任务一句话
Swashbuckler 是 Apple II（1981 前后）剑斗游戏，唯一镜像是一张半破损盘。
仓库定位（见 `implementations/js/games/swashbuckler_js/README.md` 与 `docs/ANALYSIS.md`）：
**无法也无需字节级复刻**（无 boot、目录损坏、无 golden oracle），正路是**玩法级重制（route b）**：
玩法规格已在手 → 手写 JS 引擎 + 构建期从盘上抽 HGR 美术；运行时零 ROM。
当前进度：**可玩原型已跑通**（有本地服务可开玩），HGR 美术解码进行中（已能在 t07_8 单独窗口看出轮廓，但页边界未全部对齐）。

## 1. 现状（接手时的实测结论）
- ✅ **可玩原型已跑**：`implementations/js/games/swashbuckler_js/index.html` + `js/game.js`
  - 键位：`A`/`D` 移动、`S` 转身、`L` 平刺、`M` 下刺、`I` 高刺、`J` 背手（来自 `docs/strings.txt` 说明页十字图与“刺同高/刺下方”指令）
  - 敌人 5 类：PIRATES / SAMARIS / DOGS / SNAKES / SPIDERS；HUD：`YOUR SCORE` / `HIGH SCORE TO DATE`（字符串取自盘上 0x33d8/0x33e8）
  - 双端：浏览器（`window.Swash` 注入 + `requestAnimationFrame`）+ Node `--headless` 确定性自检
  - 冒烟：`node _tests/_smoke.js` → **PASS**（bot 真实击杀、重放 hash 一致）
- ✅ **浏览器交互已知问题（2026-12-09 本会话已修，见 §4 P1 完成记录）**：`http://127.0.0.1:8124/` 能出 title 画面但**键盘/鼠标无反应**。根因大概率=焦点/输入语义：
  - title 只认刺击键/`S` 开局，`A/D/Space/回车` 不响应；
  - `S` 转身是“按住连翻”不是边沿（`world.input.turn` 被当成持续按）；
  - 无鼠标支持、无 `window.focus()`。
- 🔬 **HGR 美术解码进行中（下一步重点，见 §4 P2–P4）**：
  - 用户（人类“眼睛 oracle”）已确认：`workshop/gallery_dsk_straight/t07_8.png` **最接近完整图像**（已有轮廓，但底部/局部还有黑白错位），其它窗口几乎不可辨。
  - 结论：`.dsk` + **straight（文件顺序）** + `hires_index` 映射 + **2 轨窗口对齐**只对 t7-8 有效 ⇒ **真正的 8KB HGR 页不按每 2 轨对齐**，页起点在任意扇区偏移。

## 2. 磁盘取证关键结论（别再重推，已实测）
- **两个镜像，`.dsk` 才是正主**：
  - `workshop/archive/Swashbuckler (19xx)(-).zip`（42,200 B，planetemu 源）内含 `Swashbuckler (19xx)(-).dsk`（143,360 B，md5 `6F44D0AB68EBCC8C72B8082E15DBA419`）——开头是 6502 代码（`A5 27 C9 09...6C 3E 00`），**干净、可用**。
  - `workshop/Swashbuckler.po`（从远程 `10.9.11.30:/tmp/swash/` 拉的，md5 `011F6553...`）是“nibble→PO 半破转储”，与 `.dsk` 字节差异 ~55%；用它解出的图全是噪声，**弃用**（历史参考留档）。
- **`d5 aa` 不是磁盘标记，是 HGR 灰度抖动纹理**：全盘 `d5 aa` 高度集中在 T05–08/T19–22；`d5 96 0 个`、`de aa eb 0 个` ⇒ 无标准 DOS 扇区前/尾。按 7 位像素读，`d5`=`1101010`、`aa`=`1010101` = 斜条灰度填充。别再用“nibble 残留”解释它。
- **HGR 映射已验证正确**（与 `implementations/rust/crates/machine/apple2-machine/src/video.rs` 同式，Sabotage 对拍过）：
  `hires_base(y) = 0x2000 + (y&7)*0x400 + ((y>>3)&7)*0x80 + (y>>6)*0x28`（页内偏移 `-0x2000`）；每字节 7 位，bit6=最左像素。
- T04/S02 全盘唯一近随机扇（熵 7.99）用途未知（可能校验表）；T13/T25 轨道逐字节相同（重复/保护痕迹）。

## 3. 现有文件与命令（接手先跑一遍）
```
# 冒烟（原型引擎确定性自检）
node implementations/js/games/swashbuckler_js/_tests/_smoke.js
# 玩法单点规则（P9 起 15 组断言）
node implementations/js/games/swashbuckler_js/_tests/_flowsim.js
# 浏览器路径（把 index.html 内联脚本跑在假 DOM 上）
node implementations/js/games/swashbuckler_js/workshop/tools/_browsim.js
# headless 演示（bot 对局 + 帧画面 ASCII）
node implementations/js/games/swashbuckler_js/js/game.js --headless 800 7
# 本地静态服务（当前仓库不含服务器常驻；用这个启动）
node implementations/js/games/swashbuckler_js/workshop/tools/serve_static.js   # → http://127.0.0.1:8124/
```
文件地图：
```
implementations/js/games/swashbuckler_js/
  index.html                      # 可玩前端（canvas 280x192×3, 磷光绿）
  js/game.js                      # 引擎/渲染/headless（零 ROM，双端导出）
  _tests/_smoke.js                # 确定性冒烟（PASS）
  _tests/_flowsim.js              # P9 玩法单点规则断言
  docs/{ANALYSIS.md,sector_map.txt,strings.txt}   # 取证报告（唯一权威证据）
  workshop/
    Swashbuckler (19xx)(-).zip    # 原始 zip（gitignore）
    workshop/Swashbuckler.dsk     # 正主镜像（gitignore，2026-12-14 改名提升）
    Swashbuckler.po               # 半破 .po（gitignore，弃用参考）
    gallery_dsk_straight/         # 34 窗口 straight PNG；t07_8 最接近完整图
    gallery_best/ gallery_dsk/ gallery/   # 历史尝试（噪声，可删）
    tools/                        # 全部解码探针/hgr 工具（见下）
```
`workshop/.gitignore` 已把 `*.po/*.dsk/*.nib/*.zip` 与全部 `gallery*`、`_unzip_probe/`、`archive/` 拉黑 ⇒ 原始镜像/解码产物**永不入库**（版权卫生，仓库铁律）。**别 `git add` 这些。**

tools/（都吃 `node <tool> <镜像路径>`，多为一次性探针，可复用/删）：
- `hgr_decode.js`（直/dos 两种顺序整页 PNG）、`hgr_best.js`、`hgr_fit.js`、`hgr_fit2.js`（按平滑度选最优顺序）、`hgr_dsk_gallery.js`（straight 全窗口）
- `ascii_preview.js`、`crop.js`、`page.js`、`rows.js`（40B/行直读——曾在 T34 看出桅杆帆船轮廓）、`probe.js`（字节统计）、`scan_nibble.js`（d5aa 分布）
- `serve_static.js`（零依赖静态服务）、`dbg.js`、`_browsim.js`、`_pagesim.js`（浏览器/页面级模拟，用于无多模态时自检）

## 4. 下一步（按优先级，给接手 agent 的任务书）
- ✅ **P1 修浏览器交互（2026-12-09 完成：turn/开局边沿化＋anyPress 一次性旗标＋canvas tabindex/focus/点击开局＋状态行；_pagesim.js 补桩；smoke hash=1fcead84 未漂移）**：`game.js` 里 `S` 转身改为边沿触发（参照现有刺击的 edge/latch 口径，DD2 R-PAD-1 同思路）；`index.html`：
  - title 开局条件放宽为“任一键/鼠标点击”（`world.input.anyKey` 边沿）；
  - `window.focus()`、canvas `tabindex=0`、点击聚焦；底部加一行状态（frame/焦点 ok）便于用户反馈。
  验收：`node _tests/_smoke.js` 仍 PASS + 浏览器点一下/按 A 能开局。
- ✅ **P2 已完成（2026-12-09 本会话）**：`tools/hgr_slide.js`（256B 步进滑 8KB 窗，526 窗口评分）已入库，
  产出 `gallery_dsk_slide/`（gitignore）。**肉眼复核（接手会话可看图）**：参照扇区 112（t07_8）评分排
  **第 3**（#1/#2 是 pct<4% 的文字形态假阳性）；111/113 紧随其后且画面整体错位 ⇒ **页起点=112（T7/S0）
  正确**；上半乱纹不是页起点错位，而是**页内块级置换/彩色双页交织**问题（真品是彩色 HGR，单页 8KB
  灰度解码天然不完整，见 §A 截图 oracle）。`tools/hgr_fix.js` 槽级爬山（池±48，目标=边密度）在
  seed 处即收敛（edges=25932）⇒ 单调平滑度目标不足以定序，换 P2.5。
- **P2.5（新·当前最优路线）截图已知明文反推**：abandonware 截图 gif1 与扇区 112 页同物（标题页）＝
  **像素级 ground truth**。流程：gif → 280×192 彩色 HGR（System.Drawing 解 GIF 已验证，562×386≈2×HGR，
  PNG 已出到 TEMP）→ 按彩色 HGR 位规则（bit7：00 黑/01 紫/10 绿/11 白）反解 p1/p2 两页内存 → 切 256B
  块与 `.do` 全部 560 扇最近邻匹配 → **直接读出页内 32 槽真实排列＋第二（颜色）页位置**。主盘与 `[b]`
  在扇区 104–143 逐字节全等 ⇒ 该窗无坏扇分歧可用也无碍——反推不依赖坏扇修复。
- **§A 溯源结案（2026-12-09，ANALYSIS §3 五条待办可销）**：myabandonware `swashbuckler-7n4` 的
  “Game file English 111KB”＝已下载 `workshop/Swashbuckler_Apple-II_EN.zip`，内含三子档：
  ①`(1982)(Datamost).do` md5=6F44D0AB…（与现行镜像 diff=0）；②`[b].dsk` md5=97E8EC9A…（对主盘
  diff=16171B ⇒ 第二读渠道，跨全盘的坏扇补洞/交叉校验素材）；③`[m instructions Sledge Hammer].do`
  md5=**011F6553…＝被弃用的“半破 PO”**（§2 勘正：它不是坏盘，是 Sledge Hammer 破解＋说明版，55%
  差异来自破解改码与说明段）。出版：Datamost 1981/82，别名 Les Flibustiers；评论补充玩法＝
  **Thrust/Parry/Block（可架挡）**＋**新敌人：持钉头大棒的巨人 ogre**，固定屏/翻屏。两枚 GIF 截图
  （标题页＝扇112 页同物；实机页＝三横带：索具/决斗线/透视甲板+“00000”分数+尸体）在 `_unzip_en/`。
- **P2 用扇区级滑动窗口找全 HGR 页（核心）**：写 `hgr_slide.js`——以 256B 步长在 `.dsk` 上滑 8192B 窗口（straight 顺序），`hires_index` 渲染，按“平滑度/边密度”排序，输出前 ~16 候选 PNG（含参照窗口 112 = 即 t07_8）到 `gallery_dsk_slide/`，**交用户肉眼挑出完整页**。已知参照必须排进榜单验证评分有效。
- **P3 校正单页残留**：若某页“有轮廓但底部错位”，考虑：(a) 该页实际跨 3 轨/起点偏移；(b) 页内个别 256B 扇区属于其它位置（局部置换，用行内平滑度判定）；(c) 若纵向条纹像“黑白交错”，试 **display-order（每 40B 一行连续扫描线）** 渲染假设对比（`rows.js` 曾在 T34 读出船形）。哪个假设让 t07_8 更“正”就用哪个。
- **P4 把真实美术接进游戏**：用户挑中的整页 → 裁剪角色/船/背景 → 替换 `js/game.js` 里手绘的像素精灵；或至少背景/标题用真实帧。素材落地后更新 `README.md` 状态。
- **P5（可选）** 继续玩法完型：敌人出场节奏/难度曲线、GAME OVER 结算、更多波次；遵循仓库纪律=规则须有证据或明确标“推断”。

## 5. 纪律与验证口径（仓库铁律，新 agent 必须守）
1. **运行时零 ROM**：页面只跑重写 JS，绝不加载/执行原盘字节；美术/数据只能在**构建期**从 `.dsk` 抽出成表随源码入库（注成品，不注原字节）。
2. 原始镜像 & 解码中间产物 gitignore，勿入库、勿 `git add`。
3. **有证据才下结论**：机制/数值若来自推理，注释或文档里标“推断”；铁证来源 = `docs/ANALYSIS.md` + `strings.txt` 明文串。
4. 可玩原型至少有确定性自检（`--headless` + `_smoke.js`），改动后重放 hash 不应漂移（当前 seed=7 基线 hash 见 smoke PASS 输出）。
5. 与主线（双截龙 II `HANDOFF.md`）**互不干扰**：不 stage/不动 DD2 的 golden、sabotage 线。提交前 `git status` 核对新增都应在 `swashbuckler_js/` 下且镜像类被 ignore。
6. 验收“跑起来”的最低线：本地能打开 `index.html`（起 serve_static）+ 键盘能开局、能击杀、能 GAME OVER 重开。

## 6. 交接给下一棒之前，请先做
- 跑 §3 全部三条命令，确认现状与本文一致（尤其 `_smoke.js` PASS）。
- 若你（接手者）是多模态模型：直接开 `gallery_dsk_straight/index.html` 肉眼核对 t07_8 与其它窗口，把“哪些窗口是完整页”写回本文件的 P2 备注；若同是纯文本模型：照 §4 P2 把候选抛给用户挑。
- 修完 P1 后在 §1 的“浏览器交互已知问题”下打勾。

---
*本 handoff 于 2026-12-09 由交接 agent 创建（P1/P2/P2.5/§A 增补于同日下午多模态接手会话*(P2/P2.5/§A/P1 增补于同日 17:4x 由多模态接手会话追加*，基于仓库 `swashbuckler_js/` 实时状态；路径均以 `C:\Zong\Code\retro-rewind` 为根。*

## 7. P2.5 结案(2026-12-09 晚,本会话)✅
- **乱纹根因结案**:旧 gallery 工具(`hgr_dsk_gallery.js` 等)按 **bit6=左** 解码,标准 HGR 是
  **bit0=左**(= 本仓库 sabotage web 渲染器口径)。用 lsb 序直接渲染扇区 112 起 8KB:标题页
  完整可读(双人持剑+哥特 SWASHBUCKLER+DATAMOST 签名),与 gif1 同物;**块序=扇区 112–143 线性,
  无需任何重排**——§4 P2.5"反推槽序"流程因此不再需要(GIF 是扫描图,横向 ~545/560 压缩,
  字节级滑窗匹配天然不中,别再走该路线)。
- **彩色结案**:新增共享渲染器 `implementations/js/machines/systems/apple2/hgr.js`
  (自 sabotage `workshop/web/main.js` 的已验证 artifact-color render() 抽取,硬件层、
  游戏无关;palette blue/orange 主导+绿/紫稀疏,与 gif1 点色直方图分布一致)。
  `gallery_color/title_shared.png` 为产物样例(3x)。Wikipedia《Apple II graphics》配色表
  (pair 相位组一 {01绿,10紫}/组二 {01橙,10蓝},11白)与实现口径互证。
- **旧工具勘正注**:今后 swashbuckler 侧一律以 `machines/systems/apple2/hgr.js` 为解码口径;
  workshop/tools 里 bit6=左 的旧脚本(hgr_dsk_gallery.js/hgr_decode.js 等)保留作历史,勿再引用。
- 门:`_smoke.js` PASS hash=1fcead84 未漂移;镜像/gif/gallery 全部仍被 ignore;sabotage 线未动。
- 下一步:P4 用 `renderHiresMono/renderHires` 从 112 页裁真实精灵接进 `js/game.js`。

## 8. sheet_top24「其它小图行列错位」结案(2026-12-09 晚,本会话)✔
- 用户目测:联系表第 3 行第 3 列与 title_shared 一致,其余小图行列错位。两点都对,且互为因果:
  **那些"错位小图"全是标题页 8KB(扇区 112–143)的位移滑窗**,不是独立精灵。窗口起点相对 112
  偏移 k 个扇区 ⇒ 每行 40B 基址错位 256k 字节 ⇒ HGR 8 行组旋转 + 列位移 (16k mod 40),
  肉眼看就是"行换了顺序、整列横移"(s110/s113/s116 尚可辨认,s86–s104 只剩标题字带落在画面上部)。
- 旧联系表误导性的三个原因:① 按 q=on−e 排 top24,把代码噪声页(s263–285)排进图里;
  ② 目录/VTOC 静态(s0–23)on 占比与标题页同级,on/边缘密度无法区分(实测 e/on 两者都 >1.3);
  ③ 缩略图只采偶数列,砍掉一半 artifact 色对相位,加重错位观感。
- **可分判据(实测标定)**:色度直方图(去黑/白)里 blue+dimBlue 份额 —— 标题页族≈0.70、
  violet 族份额≤0.06(青底+橙肤);随机数据/目录/代码页四色均匀≈0.17–0.22。
  判据 blue≥0.5 且 violet≤0.12 ⇒ 命中窗口恰为连续区间 **s86..s137**(凡与 112–143 有实质重叠者),
  区间外零命中 ⇒ 再次钉死「标题页是全盘唯一 HGR 位图」。
- 工具 v3(`workshop/tools/hgr_scan2.js`):联系表=族内每 3 扇区取 1 格+s112 参考格,逐格标 sNNN,
  2x2 均值降采样;top.json 改记 {ranked, titleFamily, sheetTiles}。图像在 gitignore 的
  `_unzip_probe/gallery_scan2/`,仅工具与本文档入库。

## 9. P5a 原机 boot 明文打字机流程落地(2026-12-09 深夜)✔
- 流程:`boot →(I)instr→(任意键)title →(stab)playing`,`N` 跳过。文本=盘明文逐字
  (0x12514/0x12601/0x1267d..0x12865,见 game.js `BOOT_TEXT/INSTR_TEXT` 注释;"SNAKES,SPIDERS"
  粘连为原样)。boot/instr tick 分支不消耗 RNG ⇒ 烟测对局哈希不受影响。
- 改动:makeWorld `bootChar:0`+`input.key`;render boot/instr 打字机(黑底绿字,FONT5 新增 `,` `!`);
  index.html keydown 把单字符键透传 `world.input.key`(大写);_smoke.js boot 态自动按 `N`(确定性)。
- 键位口径:盘 instructions 片段只有 D/A/S/L/M;高刺 I/背刺 J 为原型推断(已注释)。
- 验收:`_smoke.js` PASS hash=1fcead84 未漂移;boot/instr 帧 headless 出图目测通过。

## 10. P6 Thrust/Parry/Block + OGRE(推断落地批,2026-12-09 深夜)✔
- 证据分级:全部为**推断**——来源=§A abandonware 评论(Thrust/Parry/Block 可格挡、钉头大棒巨人 ogre);
  盘明文无对应文本。代码注释与本节均按仓库纪律标注。
- 机制(实现口径,可调参数都集中在标注处):
  - 中位人形(PIRATE/SAMARI/OGRE)接近 ≤26px 停步起手 36 帧(渲染闪白预警),到点突刺,
    玩家仍在 30px 内=game over(struck);玩家脱离则收势重来。低/高位兽类维持触身=失命。
  - 水平刺(L/J)命中起手中敌人⇒格挡:攻方硬直 110 帧+震退 12px,不得分;硬直期补刺可无伤击杀。
  - OGRE:mid 位,500 分,hp=3(三刺),wave>=3 才入池;精灵为推断剪影(右侧钉头棒)。
  - 修复真 bug:boot/instr 分支原直接读 world.anyPress,被 frameInput 提前消费⇒鼠标点击无效;
    改读 inp.anyEdge。_flowsim 的 click=N 断言暴露。
- 验收:
  - `_smoke.js` PASS score=100 kills=1 **hash=1fcead84 未漂移**(bot 首杀/死亡帧未变⇒冻结帧同像)。
  - 新增 `_tests/_flowsim.js`(浏览器路径流程验收):boot N/I/click 三入口、title→playing、
    起手→突刺致终、格挡(硬直+震退+0分)→硬直期补杀、OGRE hp3+wave 闸、over→(I)restart。全绿。
  - `_browsim.js` 更新为打字机推进后断言 on-pixels>0(2504px)。
  - 目测:p6_scene 亮帧预警闪白/硬直变暗/OGRE 剪影正确。
- 口径变更(测试harness,非引擎规则):botKey mid 判定简化为 <30px 前L后J+追击硬直敌;
  _smoke 移除旧"同键抑制"(引擎 stab 本就有边沿锁存,旧抑制会永久吞重复刺,与新机制必冲突)。
- 冒烟基线 hash 备注:P6 后仍 1fcead84;若未来玩法定稿改动对局,按纪律重录基线并在提交信息注明。

## 11. P7 盘结构/启动链取证(2026-12-09 深夜)✔
- 详见 `docs/LOADER_NOTES.md`。要点:主盘= DOS 母盘改造;目录残片@T17(s287,35B 条目可辨
  `HELLO`(A 型)+`SWASHBUCKLER`(R 型,ML 落 0x2000 一带));s0@$200=二阶段引导,
  交织表 s0+$4D,经监视器例程(HOME/TEXT)后 `JMP ($08FD)` 交 Applesoft 区($A000-$BFFF,
  钩子入口 $A546/$A6D2/$A27D/$A6BC)。
- HELLO 驱动明文仅在 Sledge Hammer 版(nested_3),程序 $0801↔文件 0x12502(delta 0x11D01),
  29 行;存储为 SH 工具的"半 tokenize"格式(明文 0x22 定界,PRINT 写成 0xBA)⇒ 只采信明文。
  明文逐字=P5a BOOT_TEXT/INSTR_TEXT;键位盘面口径 D/A/S/L/M;行 1080 `"BLOAD FIRSTFILE"`
  = BASIC 交权 ML 的接口,盘上已无 FIRSTFILE 目录条目(被并入自举链)。
- 规格升级:boot/instr 文本+D/A/S/L/M = 盘面证据;I/J 高背刺、Parry、OGRE 维持推断。
- 路线:ML 本体(0x2000 段,引用 $B4xx/$B5xx 工作页)静态反汇编→变量表→规则,多批次。

## 12. P8 动态取证：游戏已在 apple2js 里真跑起来(2026-12-10)✅

**这是本项目第一次拿到原机一手动态证据**（此前 P2-P7 全是盘面静态推断）。
全文见 `implementations/js/games/swashbuckler_js/docs/P8_DYNAMIC.md`。

- **三条勘误（上一会话的坑，务必别再踩）**：
  1. **不需要自写 nibblizer**：apple2js `DiskII.setBinary(n,name,"do",buf)` 就是标准 DOS 3.3。
     独立解码器 `test/nibcheck.spec.ts`：6 条磁轨 × 16 地址域、vol=254、校验和全对、
     epilogue `DE AA EB`、96 fields / badTracks=0 → PASS。上一会话"非标准编码"是误判：
     (a) `createDisk("do",…)` 未传 volume（→NaN→地址域成 `AA AA…`）；
     (b) 解码器对**地址域**用了 6-and-2 —— 地址域是 **4-and-4**
     （`D5 AA 96` + 4 对 `(xx,yy)`，`val=((xx<<1)|1)&yy`，域间无 `D5`），只有数据域是 6-and-2。
  2. **卡死主因 = DiskII 的 1 秒 drive-off `window.setTimeout`**（jsdom 真定时器）。
     修法：`cpu.reset()` **之前** `window.setTimeout = () => 0`。
     `NibbleDiskDriver.tick()` 是空函数，不依赖 wall-clock ⇒ **不需要** `Atomics.wait` 模拟 1MHz。
  3. **长时段用 `cpu.stepCycles(n)`**；`stepCyclesDebug(N,cb)` 跑长段会在 ~1M cycles 后把
     PC 崩成 `$0000`，只能用于短窗口事件采样。
- **装载闭环**：`cpu.reset()` 后自动引导链一路走到游戏，约 **28.5M cycles** 装载结束。
  装载器实测事件序列 `SEEK→ADDROK(vol=254 trk=2 sec=N)→DATARD→DATAOK dst=$b500/$b400/…`
  与 §LOADER 的 `$B8DC/$B944/$B9A0` 三个入口逐条对上；`$478` 是**半轨**单位。
- **本体在低页 `$0900-$1FFF`**（`$A100-$B5FF` 只是装载暂存）。已钉：
  主循环 `$0A91`（`BIT $EC` 键旗 / `$C054`,`$C055` 浮空总线 = **原版 RNG** / `$0E00`,`$0F00`
  分别是 PAGE1/PAGE2 比赛区清零 = **双缓冲** / `$0ACC` 派发 5 个 actor）、
  输入映射 `$0C16`（`S`→难度、`A`/`D` 上下层（实测 `$ED` 16→15→14 / 14→15→16）、
  `I J K L M` 五个动作入口 `$0CE0/$0CF2/$0D04/$0D16/$0D45`）、
  actor 表 `$08D0-$08D4/$08DE` + `$09CD-$09D4`（bit7=显示旗）、绘制器 `$0A55/$0A30`
  （自修改代码 + `$1700` 指针表 → `$6000-$7C10` 16 条整幅背景/精灵条带，OR 叠加）。
- **一手画面**：`workshop/frames_dyn/cap_sheet.png`（驱动态 20 个稳定帧）+
  `frame_fighting.png`。船舱/蛛网/吊人 + 两剑客对峙·起手·突刺动画 + 骷髅 + 6 位分数。
  ⇒ **取代 `gallery_dsk_straight/` 那批错位猜图**（用户已指出基本错误）。
- **新增工具**（都可直接复用）：`workshop/tools/a2js_session.spec.ts`（harness 配方，
  拷贝进 apple2js/test 即可跑，盘路径走 `A2JS_DSK`）、`frames_to_png.js`（8KB hires 裸页 →
  PNG/拼图，复用 `machines/systems/apple2/hgr.js`）、`disasm_mem.js`（内存镜像反汇编，
  复用 sabotage 的 6502 表）、`ml_disasm.js`（盘面扇区反汇编，本次入库）。
- **未闭合（下一棒）**：分数/生命/波次/命中判定字节未钉（本批按键节拍没打出有效命中，
  分数恒 `000000`）；5 actor 的姿态号→`$1700` 条带项映射未钉；`js/game.js` 仍是 P6
  推断规格，等上述定稿再替换（届时 `_smoke.js` hash 会漂，需重录基线并注明）。
- **装载完不会自动开局**：装载结束 PC 停在 `$1B49 BIT $C000 / $1B4C BPL $1B49`（PRESS ANY KEY 死等）
  ⇒ 任何 harness 必须先喂键，否则机器永远停在那儿（第一版 bot 的 frames=0 就是这个）。
  一帧 ≈ **75K cycles**、`$0C16` 每帧轮询一次 ⇒ 喂键必须跨帧，短按被吞（第一版 driven 的
  I/J/K/L/M 假阴性成因）。姿态号实测 `I=0x14 J=0x12 L=0x10 M=0x11 A/D=0x08 S=0x01`；
  驱动态工具已入库 `workshop/tools/bot_driver.spec.ts`（含死锁自动 poke 兜底）。

## 13. P9 玩法引擎换血：ML 铁证全部落进 `js/game.js`(2026-12-10)✅

**这一批把"推断规格"换成"机器事实"**：P6/P8 的玩法部分是猜的，P9 之后 `js/game.js` 里
每一条规则都有原机地址做证据（变量名 = 地址、函数名 = 例程地址）。证据全文 =
`docs/P8_DYNAMIC.md` **§7「玩法铁证（P9 定稿）」**，反汇编判读片段 =
`workshop/evidence/p9_disasm_excerpts.txt`。

- **新增命令（三条门，接手先跑）**：
  ```
  node implementations/js/games/swashbuckler_js/_tests/_smoke.js       # 整局确定性 + 计分口径 + 渲染哈希
  node implementations/js/games/swashbuckler_js/_tests/_flowsim.js     # 15 组单点规则断言
  node implementations/js/games/swashbuckler_js/workshop/tools/_browsim.js  # index.html 内联脚本跑在假 DOM 上
  ```
- **新基线（旧 hash `1fcead84` 作废）**：`_smoke.js` = `PASS score=108 kills=108 rounds=11 hash=97615759`
  （seed 7 / 1500 帧）。五 seed 表见 §7.15。
- **P6 推断被推翻的三条（别再写回去）**：
  1. **分数不是 100/杀**，`$11F1` 是 **一杀一分**（`$09C0++`，进位到 `$09C1`）；
  2. 被刺不是掉命即结束：`$1340` 尾段 **`JMP $180D` 重开本回合**，只有 `$136B` 把 `$09DE` 清 0 才 game over；
  3. "对拼/格挡"不是通用无敌帧：`$1281/$12D6/$131D` 是**距离 × 玩家姿态**的枚举表，
     且 `$131D`（姿态 `$14`）会**打掉玩家的 L 键**（`$09C3=#$00` ⇒ L 退化成 J）。
- **本批新踩并修掉的判读错**（细节见 §7）：`$160E/$1650` 数尽是 **fallthrough 走一步脚本**（不是"杀满才动"）；
  `$15B5` 左侧步进步 **bit6=1→`INC $08D1`=逼近**（与右侧相反）；`$119E` 是 `#$08 >= $09C5 就返回`；
  `$13B7` 是 `d==6→空刺停顿`；四个距离是 **8 位回绕**减法；里程碑 `$15` 档送进 `$0366` 的 A 是
  **`$0B`**（`$09` 是写给 `$1501` 的）；`$0B43` 只在 **`$0A8F` 出帧时**算距离 ⇒
  **同帧内先挪敌人再判命中会读到上一帧的距离快照**（原机行为，已用测试钉住）。
- **版权卫生**：`$1D00`(256B) 与 `$1E80`(96B) 是盘面数据 ⇒ 代码里换成 mulberry32 生成的**同构替身**；
  `$1E00/$1E08/$1E40/$1E48`（8B 姿态循环 + 等差段长）是状态机事实，保留原值。
- **API 变更（index.html 已同步）**：新增 `press/step/score/restart/scriptRun/botRun/hash16/bufferAscii/
  POSE/APOSE/KEYMAP/MILESTONES`；**删除** `ENEMY_TYPES/BAND_Y/singleRun/applyKeys/world.player/
  world.enemies/world.score/input.{left,right,turn,stabI…}`。对局中输入是
  `world.keyQueue.push(KEYMAP[k])`（硬件锁存 ⇒ 一帧只认最后一个键，**没有长按连发**）。
- **P10 任务书（下一棒）**：① 从 `$6000-$9AA8` 条带抽真实精灵（40B/行、bit0=最左，
  配 `$0900` 目的表 + `$1700` 指针，见 §7.6）替掉占位剪影；② 重做 `gallery_dsk_straight/`
  与 `sheet_top24.png`（用户已指出基本错位）；③ 4 个 actor 的物种命名与 `$ED` 是水平还是层高
  （§7.16 第 1/4 条）。

## 14. P10 真精灵：$1700 36 pose 提取、接入渲染、像素级对照（2026-12-10）✅

- **精灵格式破解并三重自证**：每精灵 = 4 字节头 `[xoff, 每行字节数, 首行 row0, 终止行)` + 行优先 7bit 位图（bit0=最左）；
  绘制 = OR 叠加，x=(pos-xoff)×7px、y=row0；原机**不镜像**（左/右是两套 pose 组）。P8 §3.4 的「$7C10 描述块 /
  $7C80 像素源 / 16 项表」勘误为自修改描述块 + 36 项表。全文 = `docs/P8_DYNAMIC.md` §8 + §3.4 重写。
- **行地址表自证**：`$0800/$0900` 192 行 vs `implementations/js/machines/systems/apple2/hgr.js` 的 `hiresBase(y)` 失配 0
  （machines 抽象层复用点：`implementations/js/machines/systems/apple2/`）。
- **对照验证**：`workshop/tools/verify_sprites.js <mem.bin> <hires.bin>`——4/6 个成对快照（fin_30/35/45/50M）
  精灵位 **100% ⊆ 真帧**；fin_25M（$E8=FF 擦除段）与 fin_40M（页不同步）是快照时序问题，非口径反例。
- **新资产**：`gen/sprites.gen.js`（36 pose 派生位图，含空 pose16/35 与擦除块 pose0）；
  工具 = `workshop/tools/extract_sprites.js`（提取/自证/ASCII 预览/`--gen` 导出）+ `verify_sprites.js`；
  PNG 拼图 = `workshop/frames_dyn/sprites_strip.png`。
- **渲染换血**：`js/game.js` 删占位剪影与 `playerSprite/actorSprite/PX/GROUND/LOWY`，改 `spriteSheet()/drawPose()` 原机口径；
  `index.html`/`_browsim.js` 同步装载精灵表。三门全绿；**渲染哈希换代**（seed7 `97615759`→`732c04d6`，
  五 seed 表见 `docs/P8_DYNAMIC.md` §7.15；被动局 frame=502/lives=0/score=0/rounds=4 不变 ⇒ 玩法零漂移）。
- **§7.16 结案两条**：第 4 条（`$ED`=水平字节列，行由 pose 头给，二维分家）；第 6 条（真美术已接入）。
- **P11 待办**：`sheet_top24.png` 重做（用户指出行列错位）；actor 物种命名（人形×2/低位×2 谁是谁，视觉已可猜，缺文本证据）；
  `$1186` 快循环子集对齐；原机擦除动画（pose0/16 的 OR-only 局限：原机靠换页重放背景清帧，JS 版每帧重绘天然无残影）。

## 15. P11 快循环对齐：$143B 子集钉死、$13BB 左镜像落地、基线换代（2026-12-10）✅

- **$1186 对拼深路径**（5/5 dump 逐字节）：循环体 = `JSR $143B`，子集 = `$1454/$14E4/$14A5/$1537/$154A`
  五个有效例程 + **$14E0/$157B 两个 NOP×3+RTS 死 stub**；出环（有键或 $4E 回绕）后 post 一次，
  尾段 **JMP $0C1B = 本帧立即解码**（JS 新增 `r0C1B/r0C1Btail`，r0C16 拆出入口）。
  真实节奏 = 玩家保持刺姿 + 敌人持续起手 ⇒ 连续对拼，第二碰（$09CB≥2 且 $09C5>8）进快循环。
- **$13BB 平反**：不是"空刺停顿无效果"，是 $1186 的**左镜像**（DEC $08D1 击退 + 同 $143B 快循环 +
  JMP $0C1B；门禁**仍比 $09C5** 的镜像怪癖）。空刺顿帧有真实代价：flowsim 6b 钉住左路深路径这一帧被刺掉命。
- **abort 语义**：$1340 的 `JMP $180D` 离开 ⇒ 快循环途中被刺，post 与 $0C1B 收尾都不执行（已加守卫）。
- **基线换代**（玩法真漂移，bot 不再白吃左路顿帧）：smoke `score=89 kills=89 rounds=8 hash=9f16ca11`；
  五 seed 表见 P8_DYNAMIC §7.15（P10 `732c04d6` 一族作废留档）。flowsim 15→19 组断言。
- **§7.16 结案第 3 条**。剩余开放项：物种命名（缺文本证据）、$09C5/$09D5 与波次关系、
  $1D00 门限设计意图、sheet_top24.png 重做（纯美术展示，非玩法）。

### 15b. P11b（同日追加）：$1A78 出生分档修正 + §7.16-2/5 结案 ✅

- 逐字节实断 `$1A78` 分档表：5-7→6 对 / 8-$0B→5 / $0C-$0F→4 / $10-$13→3 / ≥$14→2（**旧 JS 表方向抄反**，1..5 对外推 ⇒ 修正为 6..2）。
- `$09DD` 全码域仅 3 触点 ⇒ 生命周期结案；`#$3C` = 静默档。死段 `$18A8` 记录在案。
- 基线 P11b：smoke `score=53 kills=53 rounds=5 hash=18cb22f4`（P11 `9f16ca11` 作废），五 seed 表见 §7.15；
  flowsim 新增 6c（双档出生间距断言）。§7.17 新章。

### 15c. 开放项清扫（同日追加）✅

- **`sheet_top24.png` 重做结案**：该图为未入库的中间产物（git ls-files 验证），其内容已由
  `workshop/frames_dyn/sprites_strip.png`（`gen/sprites.gen.js` 同源提取，配色与 title_shared 一致）
  取代，标题页美术由 P4 `assets.gen.js` 承担 ⇒ 不再单独重做。P8_DYNAMIC §7.16-6 同步改写为结案口径。
- **$1D00 门限**：已在 P8_DYNAMIC §7.16 归为"经验参数"，停止追设计意图。
- ~~剩余唯一开放项：actor 物种命名~~ ⇒ 已由 §15d（P11d）部分结案：分组钉死，逐侧归属挂起。

### 15d. P11d（同日追加）：物种分组结案，逐侧归属挂起 ✅

- 盘内 intro 明文（dsk 线性 $012514）钉死敌人名单：PIRATES/SAMARIS/DOGS/SNAKES/SPIDERS。
- 姿态封闭性实断（$1E80 步进表全量 + 四个姿态字节 STA 触点全扫，见证据文件 P11d 段）⇒
  **分组结案**：右人形{17-21}=壮汉阔刃刀客、左人形{24-28}=宽檐帽瘦客，二者=PIRATES/SAMARIS（同高档）；
  右低位 31/32=S 形蛇姿、左低位 33/34=四足犬形（低位档）；**蜘蛛 pose0 存在但全码域无入口，从不参战**。
- 逐侧"海盗 vs 萨马里"归属：说明书扫描不可达（moby/archive/ddg/wiki/bing-cn/clash 代理全挂，仅 myabandonware 通），
  盘内无个体命名 ⇒ 按纪律挂起，只留视觉猜测（右壮汉≈标题艺术络腮胡大个=pirate 候选）。
- 文档：P8_DYNAMIC §7.18 新章、§7.16-1 改部分结案。纯文档轮，代码零改动，三门基线不变（18cb22f4）。

### 15e. P12（2026-12-10）：$1D00/$1E80 盘内真表 + 全机确定性实断 + 挂机不死 ✅

- 证据链：boot 未装入（fin_5M/10M 两区仍是填充值 unique=2）+ `$B8C0+` 装载器为唯一间接写入者 +
  游戏 ML 零写入 + `mem_play`（独立运行 64KB 全镜像）与 `fin_end` 两区 512B 逐字节全等
  ⇒ 两表为盘面静态数据，非 RNG。`js/game.js` 内嵌 `SCRIPT_TABLE`(256B)/`STEP_TABLE`(96B)，PRNG 替身退役
  （替身曾把姿态集抄窄：右 {17,18,19} vs 真 {17-20}、左 {24,25,26} vs 真 {24..28}）。
- 全机无 RNG（`$4E` 全码域 5 个写点全为 `INC $4E`：`$0C69` + 快循环 `$118D/$11B4/$13C2/$13E9`，
  模 256 单调、无熵源）⇒ 确定性系统：
  五 seed {1,7,42,99,2024} 同果 `b9780fa8(score=14/rounds=1/lives=3)`；smoke 门 2 改为"seed 不影响世界"。
- 挂机不死：真表下人形 8-16 列外游走从不逼近 `$08D7<4`，与实机 fin 长跑 60M cycles score=0 lives=3 一致；
  smoke 门 3/4 重写（挂机 4000 帧仍 3 命；贴脸被刺×3→over→K 重开）。
- 步进表真结构：右半段 pose{17-20}/左半段 pose{24..28}，高 nibble 0x1x 停/0x9x 退/0xDx 进，
  游标初值 $1E40/$1E48、段内 ≤7 步递减 ⇒ 索引天然有界（旧 %96/&0x5F 凑数已删）。
- 基线换代：smoke `score=14 kills=14 rounds=1 hash=b9780fa8`（P11b `18cb22f4` 作废留档），三门全绿。
  文档：P8_DYNAMIC §7.14 勘正 / §7.15 重录 / §7.19 新章。


### 15f. 触屏 UI v1→v2（2026-12-10）：手势双环 ✅
- v1（f4f9580）：左方向环圆钮 + 右攻击钮，已推并 Pages 验证。
- v2（812a48a）：按用户反馈去按钮化——左右两块手势圆盘，扇区按触摸方位 atan2 自动判定：
  左环 右=D 下=S 左=A；右环 上=I 高刺 / 右=L 平刺 / 下=M 下刺 / 左=J 背手 / 圆心(≤18%)=K 收式。
  手势内滑入新扇区补推一键（锁存无连发）；仅 @media (pointer:coarse) 显示。
- browsim 断言改为 pointerdown/move/up 各 ≥2 且全序列不抛错；三门全绿，基线 b9780fa8 不变（game.js 零改动）。
- 附带结案：中剑"对不上"非 bug——实机 $1114 d≤9 / $139B d≤8 可杀（左右不对称是 1982 原机固有），见 P8 证据。

### 15g. P15 质量项（2026-12-10）：攻击姿态衰减——拆掉"挂机地雷" ✅
- 用户报"刺出早已复位，敌人莫名倒地"。bot 对拍+实机反汇编定位：出招松键后 $E8 永保攻击姿态，
  主循环每帧 $10E2 武装，敌人进射程即被空砍击杀；原机固有（键重复掩盖），网页/触屏裸露。
- 实机对照 post_thrust.spec.ts：纯 idle 与刺后 idle 1500 帧均无自发死亡 ⇒ 复刻与实机一致，非移植偏差。
- 修复（有意偏离，P8 §7.20 豁免记录）：POSE_HOLD=8 帧无键 ⇒ THRUST/BACK/LOW 回落待机；任意键清零。
- flowsim 第 16 段断言；三门全绿基线 b9780fa8 不变；人类节奏 bot 4 seed 55 杀 0 可疑击杀。
- 提交：7a6d63a（game.js+flowsim+spec）、8e8a003（文档 §7.20）。

### 15h. P16 音效（2026-12-11）：tone() 挂 onTone 钩子 + WebAudio BELL ✅
- 用户报【游玩没有声音】：`tone(w,n)` 只烧 `n*20` 周期（$FCA8 BELL 时序），从未驱动 $C030 扬声器。
- 原机两条触发点（§7.12）：击杀 `$1123/1402` 与被刺 `$1340` 均为 5×BELL + 2×BELL。
- 实现：`tone()` 内 `burn()` 原样，仅新增可选 `w.onTone(n)` 回调；`index.html` 用 WebAudio 合成
  ~1kHz 方波短哔（1 BELL=100ms），首次手势（keydown/mousedown/pointerdown）初始化（自动播放策略）。
- 门：新增 `_tests/_tone.js`（$1340 被刺路径断言 onTone=[5,2]）；smoke 基线 b9780fa8 不变 + flowsim 全绿。
- 提交：fd28411（game.js+index.html+_tone.js）；文档本批补 §7.21 / sub-README 基线勘正。
### 15j. P19 命中/倒地呈现（2026-12-14）✅
- 用户反馈：刺剑 → 敌人中剑 → 倒地衔接不清，玩时分不清有没有刺中，倒地时机莫名。
- 根因：原机 `$1827` 一 tick 可多次 `r0A8F` 出帧，击杀序列 DEAD1/停顿/DEAD2/派敌逐帧可见；
  网页每 tick 只 render 一次，整段压成最后一帧。旧渲染另有剑尖提示线与 P10 pose 位图重复（两把剑）。
- 修复（纯视觉层，零模拟改动）：`makeFx()` + `ageFx()`；命中火花 3 tick、玩家刺姿保持 2 tick、
  人形击杀 DEAD1→DEAD2 倒地残影 8 tick；低位生物只火花；新键/被刺取消刺姿；`$180D` 清空。
  删除旧剑尖提示线整块。
- 门：新增 `_tests/_fx.js` 8 组断言；`_smoke.js` 基线 b9780fa8 不变；flowsim/tone/bot/browsim 全绿。
- 提交：本批 `Swashbuckler: P19 ...`（game.js + _tests/_fx.js + 文档）。
### 15k. P19b 新敌占位与尸体残影冲突（2026-12-15）✅
- P19 后仍有一类「尸体站起来」：`$1854` 偶数分只派右人形/双开时新敌立即占位，8 tick 倒地残影
  与新敌重叠；双开分支不写 pose，新活体暂时继承 DEAD2。
- 修复（纯视觉层）：同侧派新敌时清 `fx.deathR/L`；render 对活体但姿态仍 DEAD1/DEAD2 的人形，
  用 R_WIND($11)/L_WIND($18) 顶替，z 不动。
- 门：`_fx.js` 第 9/10 组（偶数分右派、双开左右）；smoke b9780fa8 不变，其余全绿。
- 提交：本批 `Swashbuckler: P19b ...`（game.js + _fx.js + 文档）。

### 15i. P18 bot 自杀 bug 修复 + AUTO 模式（2026-12-11）
- 血案：旧 botKey 贴右墙等 `$1A22` 蛇在 x=$21 出生贴脸 5 当帧被刺（`$1537`），以及刺距内人形不优先导致 `$1281` d<4 起手无解；逼近白走撞墙摇摆。
- 修复（`js/game.js` botKey，引擎不动/时序不变）：低位生物先防后杀（A/D 拉开 + M 击杀）、刺距人形必突刺（L 对拼顶开）、逼近限 $ED=0x19 不贴墙、无敌人待机；`index.html` 加 AUTO 按钮。
- 回归：`_bot.js` 升级为 3 命硬断言（9 seed×12000 帧满血、score==kills=257、10 rounds）；22 seed×60000 帧零掉命；`_smoke.js` 基线 `score=14 kills=14 rounds=1 hash=b9780fa8`（旧 `4351a105`，bot 轨迹变）；`_tone.js` [5,2]、`_flowsim.js` 16 组、`_browsim.js` 全绿；README 首页截图 `docs/games/swashbuckler.png` 随 bot 重生成。

## 15l. P20 会话衔接：工作区同步至主线 P19b + _browsim.js 端口化修复 + 全门复验（2026-12-15）✅
- **背景/异常**：本工作区（Linux `/home/ft/wzong/workspace/retro-rewind`）本地 `main` 停在 P16 层级
  （smoke hash=4351a105、无 `_bot.js/_fx.js`），而 `origin/main` 已推进到 P19b（hash=b9780fa8）。
  接棒会话必须先把 Swashbuckler 支线搬到主线再继续，否则会在旧状态上重复劳动。
- **做法**：把支线整个子树从 `origin/main` 同步进工作区
  （`HANDOFF-Swashbuckler.md`、`docs/games/swashbuckler.png`、`implementations/js/games/swashbuckler_js/**`）；
  DD2/sabotage 支线的未提交工作**未触碰**（`git add` 后立即 `git reset` 恢复共享区 staged=0，复核 0 命中）。
  工作区 Swashbuckler 子树现与 origin/main 逐 byte 一致（唯一差异=`_browsim.js` 端口化修复，见下）。
- **端口化修复（本批唯一代码改动，纯工具层，零引擎影响）**：`workshop/tools/_browsim.js` 的
  `ROOT` 硬编码 Windows 路径 `C:/Zong/Code/retro-rewind/...` 在 Linux 工作区必崩（MODULE_NOT_FOUND）⇒
  改为 `path.join(__dirname,'..','..')` 相对解析（自 workshop/tools 上溯两级到 swashbuckler_js 根）。
  这是本工作区**第一个能真跑**的 browsim（此前该门在 *nix 永远 MODULE_NOT_FOUND）。
- **全门复验（同步后六门全绿）**：
  - `_tests/_smoke.js`：`PASS score=14 kills=14 rounds=1 hash=b9780fa8`（P19b 基线）；
  - `_tests/_flowsim.js`：PASS（16 组）；`_tests/_tone.js`：PASS（onTone=[5,2]）；`_tests/_fx.js`：PASS（10 组）；
  - `_tests/_bot.js`：`PASS 27 跑零掉命`（9 seed × {1500,6000,12000} 帧，含 +1 奖励命，score==kills）；
  - `workshop/tools/_browsim.js`：`OK` boot→title→playing（HUD SCORE 1 · LIVES 3 · BEST 5 · frame=126）。
- **网络侧复核（P11d/P16 两项挂起开放项仍阻塞，勿重复尝试）**：archive.org、wikipedia 000；moby 403；
  IFCC 000；myabandonware `swashbuckler-7n4` 200（无说明书扫描）、planetemu 可达、apple2.org 200（纯门户）。
  ⇒ PIRATES/SAMARIS 逐侧归属、明文原盘溯源（route (c)）继续挂起，本环境不可闭合。
- **给下一棒**：① workshop 其余取证工具（ml_disasm/hgr_*/gif_*/home_shot/bot_driver/post_thrust）仍带
  Windows 路径**且依赖 gitignore 的 workshop/Swashbuckler.dsk（本机无镜像）**——只在 Windows 开发机可跑，
  别在本工作区硬跑；② 本工作区可跑的只有上面六门 + `serve_static.js`（浏览器路径）；③ 玩法完型空间已收敛
  （P9 起规则全 ML 钉死、P19b 视觉收尾），下一步有价值候选=换网成功后再跑 ANALYSIS §3 待办，或纯 UX/回归加固。

## 15m. P21 玩家被击杀可见反馈（fx.struck）✅
- 用户沿 P19 继续报"刺剑/倒地/玩家被击杀回馈不对"。P19 只处理了敌方命中火花/倒地残影；
  **玩家被刺整段仍不可见**——原机 `$1340` 会显示 STRUCK 定格帧($1340-$1344)→清空→`$180D` 重开，
  网页每 tick 只 render 一次，整段被压掉 ⇒ 玩家根本看不到自己被刺，只看到"突然回位"。
- 修复（纯视觉层，零模拟/确定性改动）：`r1340` 在 r180D 重建 fx **之后**置 `fx.struck={pos,age,ttl:3}`
  （pos 取 r180D 重置 $ED 前的命中站位），render 在随后 3 tick 内于命中站位画 STRUCK 闪姿
  （白→琥珀→暗绿）。TTL 取 3 tick≈0.22s 保证在 13.6Hz 节拍下可读（原机定格帧<1 tick 肉眼难辨，
  呈现层调校，同 P15 口径记录）；末命被刺进 over 也短暂闪一帧。
- 门：`_tests/_fx.js` 新增 11/12 组（struck 出现在命中站位 + ttl 老化 + 纯视觉自证开/关逐字段相同）；
  六门全绿，smoke 基线 `b9780fa8` 未漂移（bot 零掉命故 smoke 路径不触发 struck）。
- 后续（仍开放）：金色对拍已见 idle 下实机敌方静止 vs JS 敌方动画的差异（sample 口径待修，见
  `workshop/evidence/golden_idle_audit.md`）；击杀/被刺序列的对拍验证在帧模型修正后补。

## 15n. P23 击杀成功的确信画面（纯视觉层）✅
- 用户："玩家出剑击杀 刺中敌人的画面含糊，没有一个很确信的成功击杀画面，操作体验不清晰"。
  根因（P19 遗留）：击杀整套 `DEAD1→$11C7 停顿→+1 分→DEAD2+玩家HIGH→$11FE→r1854 派敌` 都在一个
  tick 内完成；新敌同帧占位，倒地残影被垫底绘制盖住 ⇒ 中剑/倒地的"确信感"缺失。
- 修复（全 render/fx 层，零模拟/确定性改动）：
  ① 倒地残影分两层：age<3 盖在活体/新敌之上（倒地身清晰可见），age≥3 垫底淡出；
  ② 击杀帧沿敌人身体画白/琥珀竖闪 `drawKillLine`（y80..FOOT，"剑锋命中"强反馈）；age0 白、age1 琥珀；
  ③ 命中火花 age0 半径 6→8（更大更亮）；玩家刺姿 age0 白保留。
  另加 `r0A8F` 可选 `w.onFrame(w,drawFrames)` 旁路钩子（golden 逐出帧对拍用，同 onTone 先例 no-op）。
- 验证：击杀帧 render 白像 1313px、+1 tick 琥珀 122px（命中线转琥珀）、+2 后残影转暗绿淡出；
  ASCII 实图确认白色命中线贯穿敌人身体 + 玩家刺姿 + 大火花。`_fx.js` 群组 13/14（命中线白/琥珀 +
  层叠纯视觉自证零模拟差）。六门全绿，smoke 基线 b9780fa8 未漂移（scriptRun 只对末帧取哈希）。
- 金口：P21（玩家被刺可见）+ P23（击杀确信画面）覆盖用户三项主诉的"被击/刺中/倒地"；
  序列级实机对拍（$0A8F 口径）留下一步。

## 15o. P25 进行中：idle 逐像素达成；D-move 帧 310 失配的跨 run 线索（coord 代记 12-15，前会话 512K 溢出报废）
- **已达**：idle 全帧还原 0/8192——逐像素一致在 idle 帧达成（renderHires 路线兑现，对齐 sabotage 同级标准）。GitHub main=3954248。
- **进行中**：D-move 帧 310/8192 失配，待定"跨 run 背景差异"还是"没画左人形"。
- **coord 预跑（本段数字出处=workshop/evidence/p25_bgcross_1215/，三件 sha256 见该目录 git 前记录：bg_chk.js=89812ce2…、hr.hires_f1.bin=e6f65360…、dv.hires_f0.bin=70a14c2e…）**：
  `node workshop/evidence/p25_bgcross_1215/bg_chk.js` ⇒ **跨 run 背景差异=310/8192，与 D 帧失配数 310 精确相等**；差异字节 idle 侧有值（0x10/0x58/0x0f/0x6e…）D 侧=0x00，偏移 0x4c/0xc9-0xcd/0x14a-0x14c/0x1b9-0x1bb 落在人形列区。
- **口径警告（下一步先修这个再下结论）**：bg_chk.js 的 clearCols 用**线性** r*256+c 掩列，而 hires 布局非线性（$2000+(y&7)*$400+((y>>3)&7)*$80+(y>>6)*$28+col）——"背景"残差里混着没清干净的人形像素。按非线性映射重清后重数：若仍=310 ⇒ 跨 run 背景差异成立（golden 两 run 采到不同画面态，D 帧 310 失配全数由capture 差解释，非渲染 bug）；若 <310 ⇒ 差额才是渲染缺口（查左人形）。
- **接续纪律**：本地 main 落后 origin 属既有状态，提交唯一路径=sab_commit.sh；本支线写域=implementations/js/games/swashbuckler_js/** + HANDOFF-Swashbuckler.md；/tmp 只做抓帧运行期 scratch，先归档证据再清（本目录三件已归档，/tmp 原件可删）；**kt31 后端禁 goal**（goal 注入×kt sglang 互斥必 400，会话报废级）。

## 15p. README 首页拼图右帧换"双翼夹击"（2026-12-15 本会话）✅
- **用户指令**：GitHub README 首页 swashbuckler 拼图右侧战斗画面换为**左右两侧都有敌人进攻**。
- **根因**：旧右帧=bot seed7 @ 3412 步，帧态 f3412 左人形已被击杀（$09CD bit6=1，lp=0x1E 死亡定格）⇒
  画面只有右侧敌人在打、左侧是尸体，不符"两侧进攻"。"我"新扫 30K 帧确认 3412 是唯一这类单翼死敌帧。
- **选帧（确定性，无 RNG）**：scan2 过滤=双敌在场且存活（$00E9/$09CD bit7=1 & bit6=0）+ 真两翼
  （rr>=ed && ll<=ed）+ 双距≤15 + 无 hit/fx/残影/被刺/刺姿保持 + 非死亡定格 ⇒ 673 帧；按
  对称/居中/进攻姿评分取 top；外部多模态 VQA（huangshan .30:8008，脚本 /tmp/vqa.js，**不进本会话 history**）
  三轮对比：f3412 单敌 vs f5365 三体、f5365(玩家突刺) vs f5375(玩家待机)（后者包围感强）、
  f7814 vs f7818（7818 双翼更近更对称）；定量像素（左/中/右带 on-pixel）f7818 最平衡（L=497/R=575）。
  **终选 f7818**。
- **口径坑（已踩）**：workshop 老工具（scan2/render_cand）的"帧 f"= 第 f+1 步后状态（step 先于记录），
  home_shot.js 的循环 `f<FRAME` 走 FRAME 步 ⇒ 差一步（7818 步时 pp 已从 0x08 变 0x04）。
  home_shot 用 **FRAME=7819 步 = scan2 帧号 7818**，与 VQA 认证帧 cand_07818.png 像素一致。
- **改动**：`workshop/tools/home_shot.js` ① ROOT 由硬编码 Windows 绝对路径改 `__dirname` 相对解析
  （Linux 工作区可跑，同 _browsim.js 先例）；② `FRAME=7819` 并注释双翼选帧依据。
  `docs/games/swashbuckler.png` 重生成 568×192（左=标题页 280 + gap 8 + 右=战斗帧 280）。
  README.md 未动（alt 文本仍准确）。
- **验收**：`/tmp/val_shot.js` 解码拼图 PNG —— 尺寸 568×192 ✓；左半=标题页独立渲染 0 mismatch ✓；
  右半=cand_07818.png（VQA 认证帧）逐像素 0 mismatch ✓；数值=7819 步后 ed=19 rr=28 ll=9
  rh=9 lh=10 rp=0x11 lp=0x19 pp=0x08（玩家待机居中）双敌存活 无特效/低位生物 ✓；终检 VQA：
  "左右两侧各有一名敌人同时进攻，无重叠/遮挡/空白" ✓。提交 push origin main = `ea59a629`（SAME x2）。
- **遗留**：P25 D-move 310/8192 失配判定未接回（bg_chk.js clearCols 线性掩列系已知缺陷，需按非线性映射
  `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28` 重清后重数）；本轮被 README 拼图任务让位。

## 15q. P25 判定完成：D-move 帧 310 失配 = 抓帧帧位伪影（非渲染 bug，非左人形）✅（2026-12-15 本会话)
- **接 §15o 预设分叉、结果落在更尖锐档**：按非线性映射重清实体列(c9-15/17-23/32-37)后，**跨 run 背景差异=0/8192（不是 310）**；
  且**跨 run 同帧号逐字节全等**：dv_f0==hr_f0、dv_f1==hr_f1、dv_f2==hr_f2 均 0/8192（重抓复核逐字节同归档）。
- **310 的本质**：非两 run 画面态不同，而是实机"进实战后首帧 f0 实体带(y64-127)全空（清页已做、精灵 OR 未落可见页）"
  vs"f1 已画上玩家+右敌(310 字节)"的**帧位差**。任何把 D-f0（空带帧）与 f1/全带渲染错位比的对比都会得 310。
  310=玩家 c17-23(134)+右敌 c32-37(176)，全在 y64-127；方向=idle 有值/D 侧 0x00；512 空洞两文件全等。
- **左人形**：两 run 的实体带都不画左人形（c9-15 带内 0 差异），"没画左人形"假设排除；低/高带纯背景 dither，逐字节全等。
- **D-move 真实生效**：ED 16→17（'D' 右移一列），像素首现于 dv_f3（184 字节变，玩家 c17→c18），f5+ 稳定 194 vs idle；右敌不动。
- **判定结论**：**非渲染 bug** —— 310 系 golden 抓帧的"进实战首帧/帧号错位"伪影（waitGameplay 命中后的首个 $0A8F
  采到"已清未画"空带帧，两 run 均如此且确定性复现）。诚实口径：这只证 golden↔golden；**JS renderHires 仍未实现**
  （P24 路线第 3 步待办），实现后对拍应取 **dv_f1/f2（而非 f0）** 与 D 移动帧 dv_f3/dv_f5，目标 0/8192 同 idle。
- **复现**（crack 盘，share 层）：`swash_record.ts --boundary 0a8f --frames N --hires-dump N --tape <[]|["D",...]>`；
  判定脚本 `node workshop/evidence/p25_bgcross_1215/p25_recount.js`；完整证据/表/断言见同目录 `p25_verdict.md`。
- **归档**：`workshop/evidence/p25_bgcross_1215/` 现含 7 件：bg_chk.js(旧、留痕) + hr_f0/f1 + dv_f0/f3/f5 + p25_recount.js；sha256 见 p25_verdict.md。

## 15r. P26 结案：r0B43 物理钳位补全 + renderHires 落地 + D-move 对拍 0/8192（2026-12-15 本会话)✅
- **接 §15q 开放项**（"JS renderHires 仍未实现，实现后对拍 dv_f1/f3/f5 目标 0/8192"）：
  **两笔改动一起做**——① `js/game.js` 的 `r0B43` 段按 golden 反汇编补全五个缺失钳位；② `renderHires` 落地。
- **r0B43 补全（$0B43 五段缺钳位根因，golden 实证）**：旧实现只剩"玩家钳位+四距+右人形 d≤2 推开+R08 下限 7"，
  缺以下五段（/tmp/golden_0b40.bin $B90-$C08 反汇编，`node /tmp/disa.js`）：
  ① R08 上限 $1E（$0B9F-$0BA8）；② 左人形贴脸推开整段（$0BAB-$0BB7：$08D8≤2 → DEC $08D1，且 DEC 归零才 INC $ED）；
  ③ $08D1 符号环（$0BC5 bmi：负值 INC 到非负）+ 下限 1（$0BBE-$0BC2）；④ 右低位贴脸推开（$0BD1-$0BE2：$08D9≤2 → INC $08D2，
  顶 $1E 才 DEC $ED）+ $08D2 钳位 [7,$1E]（$0BE4-$0BFC）；⑤ 左低位上限 $21（$0BFF-$0C08）。
- **效果的 golden 实证（关键——根因链闭合）**：R08 由 $20→$1E、L08 由 0→1、D-run 两 run 一致；
  这些全是 idle/D-move 帧比对里唯一的 310 失配源（玩家位置差一列/敌人贴脸推开触发态错），不是脚本/节拍错。
- **renderHires 实现（js/game.js §16c）**：`hiresOff(y,c)=(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+c`；
  `Uint8Array.from(HIRES_BG)` 真拷贝（防共享底层）后 OR-blit 玩家($E8@$ED)+右人形($08DE@$08D0)+右低位+左人形+左低位
  （按在场位 $00E9/$09CD/$09CE/$09CF 判定，口径同 render()）。背景资产 `gen/hires_bg.gen.js`（golden f0 空带帧＝纯背景，
  sha256=70a14c2e…）=HIRES_BG 真源；index.html 引入；API export renderHires/hiresOff。
- **D-move 逐字节对拍（p26_compare.js 正式脚本）**：makeWorld→N→anyPress→第 2 步注入 D→onFrame 收集 renderHires。
  断言表（map12.js 实证映射，hires fN 标签滞后 1 为 §15q 既有抓帧伪影）：**JS df1==f1、df3==f3、df4..df11==f5..f11，
  全 0/8192**；稳定帧 df11..13 diff(f11)=0。**D-move 失配彻底清零** —— 310 系 golden 帧位差，JS 渲染本身逐字节对拍通过。
- **idle 全字段对齐（复核，诚实口径）**：JS df2..df12 ↔ golden idle f1..f11 连续 11 帧对，28 数值字段中 **26/28 逐字段全等**；
  仅 `$09C8/$09C9` 恒异（golden 210/1 = 右人形步进段残值，JS 0/0 = 段外）——恒差、不参与渲染（$08DE/$08D0 等同），
  系右人形步进自动机相位差，属既有建模域外、本批不证明（__zp 页字节未做逐字节对齐）。
- **三回归门全绿**：_smoke PASS（hash=**a779d9c3**，旧 b9780fa8）、_flowsim PASS（改 3 处断言：L08 0→1 钳位、
  起刺帧要先钳 $20→$1E 再级联 ⇒ $09C5=7 → $08D0 $26→$24、$09C5=0x15 → $22→$20）、_bot PASS 27 runs 0 掉命；
  另 _fx / _tone 全绿。
- **归档**：`workshop/evidence/p25_renderhires_1215/` = golden/（dv_hires_f00..11 + dv_zp/idle_zp f00..11 共 36 件）
  + p26_compare.js（正式对拍脚本，exit 0 即 PASS）。证据 sha256：dv_hires_f0=70a14c2e…、f1=e6f65360…、f3=b42f7ba1…、
  f5=f11=a85f6d67…（稳定帧同 sha，跨帧成员完整性）。
- **遗留**：`$09C8/$09C9` 右人形步进段残值对齐、`__zp` 页逐字节对齐、低位生物贴脸钳位 e2e（有 flowsim 单测无 golden 帧）。

## 15s. P26-f2262：README 右帧换"双翼夹击"新选帧（2026-12-15 本会话续 §15p）✅
- **起因**：§15p（ea59a62）交付的 f7818 双翼图在 **P26（71ed6cc）之后不可复现**——P26 改 game.js
  （makeZP 初姿 `$08DE 0x11→0x12`/`$09D1 0x18→0x19` + r0B43 补全五段钳位）驱动同一 7819 步演化漂移：
  现引擎 f=7819 `./workshop/evidence/p26_f2262_wing_1215/scan_wing.js` 复核 `E9/09CD=0xc0`（bit6=1）
  **双敌均已死**，亮绿仅玩家 648px、双敌=GREEN_DIM 尸体 ⇒ 现引擎需重选帧才能满足
  "左右两侧都有敌人进攻"。
- **重扫（确定性无 RNG）**：bot seed7、80k 步、step-then-label（候选 f=第 f+1 步后状态）；
  过滤=双敌存活 `($00E9/$09CD&0xC0)==0x80`、真两翼（rr≥ed≥ll）、双距∈[3,16]、无 hit/fx/struck/死亡定格/低位。
  score=sym*2+offCenter+max(0,dR-11)+max(0,dL-11)+起手/逼近姿惩罚 ⇒ **704 候选**；
  **首选 f=2262 score=0**：`ed20 rr28 ll12 dR8=dL8` 完全对称玩家正中、`rp0x11 lp0x19 pp0x08`
  （右起手/左逼近/居中待机）、`E9/09CD=0x80` 双活、低位 false/false。备用 f2265/f3043/f3023。
- **口径**：scan 候选 f=2262=第 2263 步后状态 ⇒ home_shot 用 **FRAME=2263**（同 scan2 差 1 先例）。
- **改动**：`workshop/tools/home_shot.js` FRAME 7819→2263 + 注释 P26 漂移与选帧依据；
  `docs/games/swashbuckler.png` 重生成 568×192，blob=**620ca086f…**（旧 8c901acf…），两次运行确定性同 blob。
- **验收（纯文本+像素，未用多模态图）**：通道级对拍（PIL 解码 PNG vs 内存逐像素 RGBA 三通道 raw，
  规避 subarray 混入 alpha 错位 bug）——PNG 左半 vs 内存 title raw **0 diff**、右半 vs 内存 right raw **0 diff**、
  新左半 vs 旧左半 **0 diff**（标题页未动）、新右半 vs 旧右半 637218 diff（确为换帧）。
  render_verify 交叉核对 f=2262：三体亮绿簇 `[90,124]=521px/[153,194]=474px(玩家)/[203,249]=575px`，
  间隔≥29px 无重叠；每帧恒定顶部横幅簇 `[6,10,22]/[12,34,100]/[40,45,19]`=竞技场顶端装饰件。
  ASCII（ascii2262.js FRAME=2263）确认左敌 0x19 逼近、玩家居中待机、右敌 0x11 起手，三体清晰。
- **证据归档**：`workshop/evidence/p26_f2262_wing_1215/` = scan_wing.js（重扫选帧，运行出 f2262 score=0）+
  ascii2262.js（FRAME=2263 ASCII 定帧）+ p26_f2262_wing_notes.md（选帧依据/口径/验证 sha256）。
- **提交**：docs/games/swashbuckler.png + workshop/tools/home_shot.js + HANDOFF-Swashbuckler.md（本段）；
  README.md 未动（alt 文本仍准确）；sab_commit.sh push。
- **遗留**：f7818 在现引擎下已退化（P26 后帧态漂移为"双敌被击杀"），如需复刻同构图需另跑 scan_wing 重选。

## 15t. 新会话复核：P25/P26/README 双翼全部已 push 且独立复核绿灯（2026-12-15 本会话）✅
- **接管语境**：§15o 会话因 512K 溢出报废，本会话为新起（不 resume）。读 §15o 后接手时发现
  P25 判定（§15q）→ P26（§15r）→ README f7818（§15p）→ f2262 重选（§15s）已在死亡会话内完成并
  全部落入 **origin/main**（最新 swash 提交 28e0641，链：ea59a62→757a75a→…→be615f7→c4f2c2c→
  71ed6cc→28e0641，SAME blob 逐文件核过）。本地 main 停在 680a1c1 属既有落后（写域内提交仍走
  sab_commit.sh，不在本地 main 上堆提交）。
- **本会话独立复核（全部在当前工作树＝origin/main:28e0641 内容上复跑）**：
  - §3 三门：`_smoke` PASS hash=**a779d9c3**、`_flowsim` FLOWSIM PASS、`_browsim` OK（frame=711 playing）；
    `_bot` =27 runs 0 掉命、`_fx` FX PASS、`_tone` [5,2] 全绿。
  - §15o 关键分叉落点（判脚本 p25_recount.js）：RAW diff=310 → **非线性重清实体列后背景差异=0/8192**，
    310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、c9-15 左人形带 0 差异
    ⇒ 310=进实战首帧 f0 空带帧位差，非渲染 bug、非左人形（结论与 §15q 一致）。
  - §15r 对拍（p26_compare.js）：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df11==f5..f11、
    稳定帧 df11..13==f11），golden sha 与归档逐项吻合（f0=70a14c2e…、f1=e6f65360…、f3=b42f7ba1…、
    f5/f11=a85f6d67…）；idle 26/28（恒差仍仅 $09C8/$09C9）。
  - §15s README 双翼：scan_wing.js 复跑 **704 候选、f=2262 score=0 首选**（ed20 rr28 ll12 dR8=dL8
    rp0x11 lp0x19 pp0x08，双活无低位）；ascii2262 三体清晰；`docs/games/swashbuckler.png`
    blob=**620ca086f** == origin/main 同 blob；右半独立像素复核三簇亮绿 `[76,135]/[156,195]/[216,255]`
    （左攻/中玩家/右攻）带隙分明=双翼夹击成立，左半标题页 0 变。
- **存档状态**：swashbuckler 子树 49 件证据文件（p25_bgcross_1215/、p25_renderhires_1215/golden/、
  p26_f2262_wing_1215/、gen/hires_bg.gen.js）本地磁盘与 origin/main 同 blob；本地因 main 落后显示
  untracked＝正常，勿在本地 main 重复提交。死亡会话遗留的 /tmp golden 抓帧进程已全部退出，/tmp 证据类
  scratch（gcombat2/e2 候选）未产出最终文件且已归档不需要，已允许清理。
- **遗留（同 §15r/§15s 未变）**：右人形步进段残值 $09C8/$09C9 对齐、__zp 页逐字节对齐、低位生物贴脸
  钳位 e2e；f7818 已退化如需复刻另跑 scan_wing。

## 15u. P26b __zp 页字节层审计：页0 数据层 5/8 逐帧字节对齐 + 遗留项在位性复核（2026-12-15 本会话）✅
- **接 §15r 遗留项 #2（__zp 页逐字节对齐）做量化收口**：参考模型不承诺复刻整 256B 页（0x00-0x47 含原机
  内嵌机器码，0x50+/0xA0+ 为监视器/填充，非游戏状态）；只审计"游戏数据字节"层。
- **§15o 分叉复核**（复跑 p25_recount.js）：RAW=310 → 按非线性 HGR 映射重清实体列后背景差异=**0/8192**
  （<310），依决断树继续"查左人形"→ c9-15 列带内差异=0（排除左人形）→ 跨 run 同帧逐字节全等
  （dv_f0==hr_f0、dv_f1==hr_f1 均 0/8192）→ 310=进实战首帧 f0 空带 vs f1 已画实体带的帧位差
  （§15q 已结：非渲染 bug、非左人形；dv_f1==f1、dv_f3==f3、df4..11==f5..11 全 0/8192 复现）。
- **新脚本** `workshop/evidence/p25_renderhires_1215/zp_page_audit.js`（只读 24 份已归档 golden __zp 页
  idle+dv×f00..f11 + 跑 makeWorld 帧投影对拍；**零引擎改动**；退出 0=PASS）。
- **发现（跨 24 帧逐字节）**：golden 页0 游戏数据字节=13（12 个跨帧变动 + 常量 $E9=0x80）；JS 建模 8/13：
  - ★ 对齐 5/8：$4E（脚本索引）、$E8（玩家姿态）、$00E9（右人形在场 0x80）、$ED（玩家位置）、$FE（最近键值）
  - ☆ 惯性差 3/8：$E3（bit7 每帧无键节拍 40/c0 相位错；bit6 面向一致）、$EB（脚本字节暂存 golden 0x10=
    步进字节重编码 vs JS 0x00；只写不读）、$EC（golden 0x7F/0xFF=键数据+位7 锁存 vs JS 仅位7；只读 bit7）
    → 均不参与渲染/分支，0/8192 像素门与 26/28 字段门不受影响（p26_compare 复跑全绿）
  - ☆ 未建模 5：$EF（流式姿态回显，dv 帧随玩家 09/0D/08/86 变）、$F9/$FB/$FC/$FD（开局一次性常量）
- **遗留 #1（$09C8/$09C9 右人形步进段残值 210/1）在位性复核**：golden 该窗口 c8=210/c9=1 全程恒冻结
  （段未激活）；c8=0xD2 系开局步进段从 $1E80 步进表消费的步长字节、c9=1 为段计时残值——需 golden
  开局前各帧 + $1E80 全表内存捕获才能建模；本工作区无运行捕获设施（§15l：crack 盘 share 层/镜像本机无），
  记**捕获设施阻塞**，非建模 bug，且不参与渲染。
- **遗留 #3/#4 在位性**：低位贴脸钳位 e2e 需 golden 帧捕获（同阻塞）；f7818 已由 f2262 替换（§15s），不归案。
- **验证**：新审计 PASS；p26_compare D-move 0/8192 + 稳定帧 OK + idle 26/28 复跑全绿；_smoke a779d9c3 不变
  （零引擎改动故基线不动）。
- **提交**：sab_commit.sh —— zp_page_audit.js + HANDOFF-Swashbuckler.md（本段）。

## 15v. 新会话收尾复核：P25/P26/README 双翼/__zp 全绿灯 + /tmp 处置（2026-12-15 本会话）✅
- **会话脉络**：§15o 因 512K 溢出报废后，本会话新起不 resume；P25 判定（§15q）→ P26（§15r）→
  README 双翼 f2262（§15p/§15s）→ P26b __zp 审计（§15u）均已在死亡会话内完成并落入 origin/main
  （链 ea59a62→757a75a→be615f7→c4f2c2c→71ed6cc→28e0641→f7e85f9）。本段=收尾复核全绿 + /tmp 清场。
- **复核（当前工作树＝origin/main 内容上复跑，全部 PASS）**：
  - `p25_recount.js`：RAW diff=310 → 非线性重清实体列后背景差异=**0/8192**；310 全在 y64-127 实体带
    c17-23(玩家134)+c32-37(右敌176)，方向全 idle 有值/D 侧 0x00，c9-15 左人形带 0 差异 ⇒
    进实战首帧 f0 空带帧位差（§15q 结论一致：非渲染 bug、非左人形）。
  - `p26_compare.js`：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..11==f5..11、稳定帧
    df11..13==f11）；golden sha 与归档全吻合；idle 26/28（恒差仍仅 $09C8/$09C9）。
  - `zp_page_audit.js`：页0 数据层建模字段 5/8 逐帧字节对齐（$4E/$E8/$00E9/$ED/$FE），
    3 惯性差（$E3/$EB/$EC）+5 未建模为记录性缺口，不参与渲染 ⇒ PASS。
  - 回归门全绿：`_smoke` PASS hash=**a779d9c3**、`_flowsim` PASS、`_fx` PASS、`_tone` [5,2]、
    `_bot` 27 runs 0 掉命。
- **/tmp 清场**：证据类 scratch（hr.hires_fN / dv.hires_fN / dv_zp / idle_zp __zp json / cand_*.png /
  glowpoke* / scan2.js / dv_tape.json / swash_page.html 等）——归档件已核对 SAME（sha256 逐件等于
  workshop/evidence/p25_bgcross_1215/ 与 p25_renderhires_1215/golden/），运行期 scratch 无唯一证据
  价值，已清理；/tmp/golden_0b40.bin + /tmp/disa.js（r0B43 反汇编输入，来自 share 层，可重生成）
  一并清理。未触碰其它 agent 的 /tmp 运行物（sabwt*/swpush/shot_knockdown 输出等）。
- **写域**：本段仅改 HANDOFF-Swashbuckler.md；引擎/证据/README 均无改动（复核零改动已在 §15t 做过）。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 15w. 新会话续查：P25/P26/README/__zp 独立复核全绿 + 阻塞项镜像复查（/tmp/swash 有盘但三序不可引导）（2026-12-15 本会话）
- **接管**：接 §15v 后新起（不 resume）。先贴 pwd+git log 自证；工作树写域 6 文件 blob 与
  origin/main 逐字节一致（本地 main 落后 origin/main 属既有状态，M/?? 为同 blob 显示差），无悬空改动。
- **独立复核（工作树=origin/main 内容复跑，全 PASS）**：
  - `p25_recount.js`：RAW diff=310 → 非线性重清实体列后背景差异=**0/8192**；310 全在 y64-127 带
    c17-23(玩家134)+c32-37(右敌176)，方向全 idle 有值/D 侧 0x00，c9-15 左人形带 0 差异（§15q 判定一致）。
  - `p26_compare.js`：D-move renderHires **0/8192**（9 帧断言+3 稳定帧），golden sha 命中（f0=70a14c2e…/
    f1=e6f65360…/f3=b42f7ba1…/f5=a85f6d67…）；idle 26/28（恒差仅 $09C8/$09C9）。
  - `zp_page_audit.js`：页0 数据层 5/8 字节对齐 PASS（$4E/$E8/$00E9/$ED/$FE；3 惯性差+5 未建模）。
  - README 双翼：`scan_wing.js` f=2262 首选（ed20 rr28 ll12 dR8=dL8、双活无低位）；home_shot **FRAME=2263**；
    origin/main `docs/games/swashbuckler.png` blob=**620ca086f…** sha256=8cc6a215…（9658B）命中提交 28e0641。
  - 全仓 status 878 条 M/??（含写域 6 条同 blob）与 §15t/§15v 前态一致，未扰动他人运行物。
- **阻塞项新证据（已实证，勿再重测）**：§15u 遗留（$09C8/$09C9 残值 + 低位钳位 e2e）原判"本机无镜像"，本次浅层补扫发现
  `/tmp/swash/Swashbuckler (19xx)(-)[po].po`（143360B=35×16×256；sha256=d4757ec7…；strings 含
  "INSTRUCTIONS - COMPLIMENTS OF THE SMASHING SLEDGEHAMMER" 破解标记 + D/A/L/M 键控 + 1683/Pirate
  Captain/Spanish Main 文案 ⇒ 确为 Swashbuckler 游戏盘；VTOC 有效）。
- **引导三序测试（apple2-golden build-run.js 管线，fmt="do" 硬编码；po/phys 经换序等价验证）**：
  ① DOS 序（源 .po 直读）；② ProDOS 序（po→dsk）；③ 物理序（phys→dsk）——全部无法 park $1B49，
  最终 PC 落 monitor（$FC75/$FC87/$FC7A/$FC7F）；游戏串（PRESS ANY KEY/WELCOME ABOARD/YOUR SCORE/
  SWASHBUCKLER/SPANISH MAIN）均未载入 RAM ⇒ 引导早期即失败（boot0 有效、$0800 载入正确，后续扇区读/流程崩）。
- **结论**：/tmp/swash 此 .po 不应再投入时间（三序已实证）——**非 golden crack.dsk 的可替代品**；
  §15u 遗留 #1/#3 维持阻塞（需可引导的 Swashbuckler_crack.dsk / share 层镜像）。证据连同测试矩阵已归档
  `workshop/evidence/p26_dsk_reexam_1215/`。**下次会话勿再对 /tmp/swash/*.po 复测**。
- **/tmp 处置**：自建 scratch `/tmp/swashrun/`（转换镜像+scratch 脚本，无唯一证据价值）已清；
  `/tmp/swash/` 为 12-03 他机分析遗留，未触碰（原文件留待拥有者处置）。
- **写域**：仅 HANDOFF-Swashbuckler.md + `workshop/evidence/p26_dsk_reexam_1215/README.md`；引擎零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF + 证据说明）。

## 15x. P27 解封捕获设施：archive crack.dsk 引导成功 + $09C8/$09C9 残值对齐（idle 26/28→28/28）✅（2026-12-15 本会话）
- **接 §15u/#§15w 最大阻塞项（捕获设施）**：找到可引导的 golden 源盘 = 仓库 `archive/Swashbuckler_crack/Swashbuckler_crack).dsk`
  （注意文件名带 `)`；sha256=852198e4…；`archive/.gitignore:10` 已 ignore，不入库）。4am crack 文本
  （`archive/Swashbuckler_crack.txt`）确认 "disk boots and no patches are required"。
- **引导 + 身份门三重命中（fresh capture 逐字节 == 归档 golden sha）**：copyn 到 /tmp/swashrun2 干净路径后
  `SWASHBUCKLER_DSK=... node build-run.js src/swash_record.ts`（`--boundary 0a8f`）引导成功
  （parked $1B49 + waitGameplay found=true）；D-move 口径锁定 **tape=["D"]（frame0 注入）**复现归档 dv 抓帧。
  身份门：f0=70a14c2e…、f1=e6f65360…、f3=b42f7ba1…、f5/f11=a85f6d67…（dv*/dv2*.hires_fN.bin 逐字节同归档
  golden，5 件抽查全命中）⇒ **archive crack.dsk 即 golden 源盘**，§15u 遗留 #1/#3 的"无镜像"阻塞解除。
- **$09C8/$09C9 残值对齐（§15u 遗留 #1）——idle 26/28 → 28/28**：
  - 反汇编（很全内存 dump `precap_mem.bin`，`node /tmp/.../disasm_mem.js`）：`$1234 STA $09C8` 唯一写入
    （`$122E LDY $09C7 / $1231 LDA $1E80,Y`，`$1237 AND #$1F` 派生 $08DE=步长字节同源）；`$121B STA $09C9`
    唯一写入（`$121E DEC / $1221 BNE` 段计时）。**两处均只写不读、不参与渲染/分支**。
  - 24 份归档 golden 帧（idle+dv × f00..f11）确认 C8=210($D2)/C9=1($01)/C7=0 全程恒冻结（段未激活）。开局帧
    09C0-09D3 行：`1a 00 03 80 c0 0c 6d 00 d2 01 00 00 04 80 00 00 00 19 1f 21`（C8=d2 C9=01 在列），$08DE=12。
  - 改动：`js/game.js` makeWorld 初始化 `$09C8: 0→0xD2`、`$09C9: 0→0x01`（先例=$08DE 0x11→0x12 开局真值）。
- **p26_compare.js 笔误修正（潜在缺陷清除）**：ZP_MAP `'09d0':'$09C9'` 错误 → 正确 `'09d0':'$09D0'`
  （$09D0 是 wave 生成例程 $0B10 写入的场旗，JS 已在 r0ADF 建模 =0；原映射因两者当时皆 0 而对上，属假阳性匹配，
  掩住了真实字段映射 —— 修正后 28 字段语义才正确）。正式对拍升级为 `p27_compare.js`（exit 0=PASS）。
- **回归门全绿（game.js 改动后复跑）**：`_smoke` PASS hash=**a779d9c3**（未漂移——C8/C9 非渲染字段）、
  `_flowsim` PASS（改动 3 处断言同 §15r）、`_fx` PASS、`_tone` [5,2]、`_bot` 27 runs 0 掉命；
  `p27_compare.js`：**D-move renderHires 0/8192**（9 帧断言+3 稳定帧）+ **idle 28/28 全字段逐帧全等**（恒异字段无），
  golden sha 与归档逐项吻合。
- **遗留（§15u #3 低位生物贴脸钳位 e2e）**：捕获设施已解封，可构造"低位生物贴脸"黄金帧抓帧做 e2e（flowsim
  已有单测，缺 golden 帧成对）；需构造贴脸场景另开会话做。
- **证据归档**：`workshop/evidence/p27_c8c9_residue_1215/` = p27_compare.js（正式对拍）+ precap.ts（抓帧脚本）+
  precap_mem.bin（全内存 48KB dump，sha256=72b30168…，反汇编原始输入）+ disasm_excerpts.txt（反汇编摘录，
  转录与 mem.bin 逐字节核对一致）。
- **写域**：`js/game.js`（2 行初值+注释）+ 本段 HANDOFF + p27 证据目录；archive crack.dsk 已 gitignore 不入库。
- **提交**：sab_commit.sh —— game.js + p27 证据 4 件 + HANDOFF-Swashbuckler.md（本段）。

## 15y. 新会话复核：D-move 310 判定 + P26/P27 + README 双翼独立复核全绿，磁盘==origin/main（2026-12-15 本会话）✅
- **接管语境**：接 §15x 后新起（不 resume）。先贴 pwd+git log 自证（见会话回复）。写域（swashbuckler_js 子树
  + HANDOFF）磁盘 blob 与 origin/main 逐字节一致——本地 main 停在 680a1c1 属既有落后，M/?? 为同 blob 显示差；
  origin/main 最新 swash 提交 d2cb6d5（P27），其后为 DD2 P5b97 90e417c 等非本支线提交。
- **§15o 分叉复核（判脚本 p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310 → 按非线性
  HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192（不是 310）** → <310 档走"查左人形" → c9-15
  列带差异=0（排除左人形）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/
  D 侧 0x00、512 空洞两文件全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差解释成立，
  非渲染 bug、非左人形**（与 §15q/15u/15v/15w 判定逐字一致）。
- **p27_compare.js（正式对拍 exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、
  稳定帧 df11..13==f11，9 帧断言+3 稳定帧）+ **idle 28/28 全字段逐帧全等**（恒异字段无，$09C8/$09C9 残值
  对齐在位）；golden sha 与归档逐项吻合（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **zp_page_audit.js（exit 0）**：页0 数据层建模字段 **5/8 逐帧字节对齐**（$4E/$E8/$00E9/$ED/$FE），
  3 惯性差（$E3 bit7/$EB/$EC）+5 未建模（$EF/$F9/$FB/$FC/$FD）为记录性缺口、不参与渲染 ⇒ PASS。
- **README 双翼（用户任务：右帧换"左右两侧都有敌人进攻"）**：scan_wing.js 复跑 **f=2262 首选**
  （ed20 rr28 ll12 dR8=dL8、rp0x11 lp0x19 pp0x08、双活无低位）；`docs/games/swashbuckler.png`
  blob=**620ca086f…** == origin/main 同 blob（568×192）；独立像素复核右半**三簇亮绿
  [379-406]mass=496 / [441-470]mass=454 / [509-537]mass=491，簇间距≥34px 无粘连** ⇒
  "左敌进攻/玩家居中/右敌进攻"双翼夹击成立；左半标题页独立渲染；README.md 亦与 origin/main 同 blob。
- **回归门全绿**：`_smoke` PASS hash=**a779d9c3**、`_flowsim` PASS（含低位生物贴脸四条）、`_fx` PASS、
  `_tone` [5,2]、`_bot` 27 runs 0 掉命。
- **open 项（维持 §15x 遗留 #3）**：低位生物贴脸钳位 golden 帧 e2e 待办——捕获设施已解封（archive
  crack.dsk + build-run.js src/swash_record.ts 在位），需构造"贴脸场景"确定性 tape 另开会话做；
  本批仅复核、零引擎改动。下一棒不必复跑本文列出的脚本（结果即本节）。
- **/tmp 处置**：本批复核纯只读，无自建 scratch；未触碰他人运行物。
- **写域**：仅 HANDOFF-Swashbuckler.md；引擎/证据/README 均零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。
## 15z. P28：低姿态 0x20-0x22 原字节直查修复（sheet[pose]）+ golden 锻造对拍（2026-12-15 本会话）✅
- **起因**：接 §15y 遗留 #3（低位生物贴脸钳位 e2e）。用已解封捕获设施（archive crack.dsk +
  apple2-golden build-run.js）构造"右低位生物 pose=0x20"确定性场景做 golden 锻造对拍，审计中发现
  **渲染层 pose 直查缺陷**：`drawPose`/`renderHires` 用 `sheet[pose & 0x1F]` 把低位生物的姿势字节
  0x20–0x22 误拆成 0x00–0x02（玩家 idle 姿），被掩在 player idle 姿相似像素下，P26/P27 对拍未暴露。
- **代码改动（js/game.js，2 行）**：`drawPose` + `renderHires` 均 `sheet[pose & 0x1F] → sheet[pose]`
  （原字节直查，配注释）。语义=低姿态字节就是 sprite 表内实际下标，不再 &0x1F。
- **golden 锻造（可复现）**：`p28_forge_r.ts`（P28_FORGE_DRAW=12、P28_RPOSE=0x20、pos poke 0x20，
  $0B43 物理钳位在抓帧前把 pos 钳回 $1E）抓 archive crack.dsk 实时真渲染 → 归档 4 golden bin
  （p28_forge_r_hr/f0011_p1f、f0012_p20、f0013_p20、f0014_p20）+ trace p28_forge_r_trace.json（24 行；
  f12 RCE=0x80 R09=0x20 R08b=0x20）。f0013_p20=sha 53db84e7…为对拍主 golden；f11==f12=e6f65360…
  （=p27 golden f1）、f13==f14=53db84e7…。
- **对拍三档（p28_cmp_right3.js 复跑 exit 0，归档版相对路径 ROOT 三层）**：
  - [FIXED] JS f12-state(pose=0x20,pos 钳位 0x1e) vs f0013_p20 → **0/8192** 修复正确；
  - [OLD-BUG] 反事实 sheet[pose & 0x1F]（0x20 误拆 sheet[0]）→ **104/8192** firstIdx=839 证明原 bug 真实、修复必需；
  - [unclamped] 直查但 pos 原始 0x20 未钳位 → **89/8192** 钳位（$0B43 上界 $1E）为独立必要组合项；
  - 三档相互印证：修复=逐像素零差；旧代码显著失配；钳位单独成立（与 P28 互补）。
- **回归门全绿（改动后复跑）**：`_smoke` PASS hash=**a779d9c3**（未漂移，renderHires 渲染路径改动但
  对拍逐字节命中、hash 不变）、`_flowsim` PASS（含低位生物贴脸四条）、`_fx` PASS、`_tone` [5,2]、
  `_bot` 27 runs 0 掉命；`p27_compare.js` 复跑：D-move renderHires **0/8192** + idle **28/28**。
- **证据归档**：`workshop/evidence/p28_pose_direct_1215/` = p28_cmp_right3.js（comparator，sha
  813f0cc7…）+ p28_forge_r.ts（sha 9db24436…）+ p28_forge_r_trace.json（sha 6787c0ac…）+
  p28_forge_r_hr/{f0011_p1f,f0012_p20,f0013_p20,f0014_p20}.p1.bin（sha：e6f65360…/e6f65360…/
  53db84e7…/53db84e7…）+ p28_verdict.md（全表）。
- **/tmp 处置**：forge 抓到 /tmp/p28_forge_r_hr + /tmp/p28_forge_r_trace.json 等本支线 scratch 已归档
  SAME 后清理（见会话操作）；未触碰他人运行物（/tmp/swash/、/tmp/p99*、/tmp/sabwt.*、/tmp/golden_*）。
- **写域**：`js/game.js`（2 行）+ 本段 HANDOFF + p28 证据 7 件；不动 p25/p26/p27 证据（已在 origin/main）。
- **提交**：sab_commit.sh —— game.js + p28 证据目录全件 + HANDOFF-Swashbuckler.md（本段）。
- **遗留**：无新增阻塞。P28 后低姿态渲染与 golden 逐像素一致；位面架构下"未建模 ZP 字段"维持 §15u/§15y 记录。

## 16a. 新会话复核：D-move 310 判定 + P27/P28 + README 双翼全绿，磁盘==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §15z（P28）后新起（不 resume）。自证：pwd+子树 log（HEAD=680a1c1 本地落后既有状态，写域提交仍走 sab_commit.sh）。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + ./HANDOFF-Swashbuckler.md 共 **129 件磁盘 blob==origin/main（0 失配、0 缺失）**；origin/main 仍=`ca34005`（DD2 P5b101 HANDOFF，非本支线），swash 无新漂移；工作区 M/?? 属同 blob 显示差与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310 → 按非线性 HGR 映射
  `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 →
  c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、
  512 空洞两文件全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差解释成立，非渲染 bug、非左人形**。
- **p27_compare.js（正式对拍 exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、
  稳定帧 df11..13==f11，9 帧断言+3 稳定帧）+ **idle 28/28 全字段逐帧全等**（恒异字段无）；golden sha 全命中
  （f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] JS f12-state(pose=0x20,pos=0x1e) vs f0013_p20 →
  **0/8192**；[OLD-BUG] sheet[pose&0x1F] 反事实 → 104/8192 firstIdx=839（修复必需再实证）；[unclamped pos=0x20] →
  89/8192（钳位独立必要）——与 §15z 判定逐字一致。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选、f=2262 score=0 首选**
  （ed20 rr28 ll12 dR8=dL8 全对称、rp0x11 lp0x19 pp0x08、双活无低位）；home_shot.js FRAME=2263+注释在位；
  `docs/games/swashbuckler.png` blob=**620ca086f…**、568×192 == origin/main；README.md blob==origin/main。
- **回归门**：本会话零引擎改动、纯只读复核，基线 _smoke a779d9c3 / _flowsim / _fx / _tone / _bot 维持 §15y/§15z 记录不复跑。
- **/tmp**：本会话无自建 scratch，未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_* 等）。
- **遗留（维持 §15z）**：低位生物贴脸钳位 golden 帧 e2e——捕获设施（archive crack.dsk + build-run.js swash_record.ts）
  解封在位，需构造"贴脸场景"确定性 tape 另开会话做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16b. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，磁盘==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16a 后新起（不 resume）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；子树 log：origin/main 最新 swash 提交 08bd275(P28)+0c63df4(§16a)，其后为 DD2 P5b102 6be679a 等非本支线提交；本地 HEAD=680a1c1 属既有落后（写域提交走 sab_commit.sh）。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**；工作区 962 条 M/?? 属同 blob 显示差与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310 → 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、512 空洞两文件全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差解释成立，非渲染 bug、非左人形**（与 §15q/16a 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11，9 帧断言+3 稳定帧）+ **idle 28/28 全字段逐帧全等**（恒异字段无）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] JS f12-state(pose=0x20,pos=0x1e) vs f0013_p20 → **0/8192**；[OLD-BUG] sheet[pose&0x1F] → 104/8192 firstIdx=839；[unclamped pos=0x20] → 89/8192 —— 与 §15z/§16a 定一致。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选、f=2262 score=0 首选**（ed20 rr28 ll12 dR8=dL8、rp0x11 lp0x19 pp0x08、双活无低位）；`docs/games/swashbuckler.png` blob=**620ca086f…**、568×192 == origin/main；独立 python 像素解码右半四带 on-px 质量 [294-346]165 / [378-412]521 / [441-482]474 / [491-537]575（左敌/玩家/右敌/右敌边缘，带隙≥8px 无粘连）⇒ 左右夹击成立；README.md blob==origin/main。
- **回归门**：`_smoke` PASS hash=**a779d9c3**、`_flowsim` FLOWSIM PASS（含低位生物贴脸四条）——引擎零改动，基线未漂移。
- **/tmp**：本会话无自建留存 scratch（png_check*.py 为只读校验临时件，已清）；未触碰他人运行物。
- **遗留（维持 §16a）**：低位生物贴脸钳位 golden 帧 e2e——捕获设施（archive crack.dsk + build-run.js swash_record.ts）解封在位，需构造"贴脸场景"确定性 tape 另开会话做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16c. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16b 后新起（不 resume）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；子树 log：本地 HEAD=680a1c1（既有落后），origin/main 最新 swash 提交 **4413b30(§16b)**+0c63df4(§16a)+08bd275(P28)，其后为 DD2 等非本支线提交；写域提交走 sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**；工作区 M/?? 属同 blob 显示差与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310 → 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、512 空洞全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差解释成立，非渲染 bug、非左人形**（与 §15q/16a/16b 逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11，9 帧断言+3 稳定帧）+ **idle 28/28 全字段逐帧全等**；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] JS f12-state(pose=0x20,pos=0x1e) vs f0013_p20 → **0/8192**；[OLD-BUG] sheet[pose&0x1F] → 104/8192 firstIdx=839；[unclamped pos=0x20] → 89/8192 —— 与 §15z/16a/16b 一致。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选、f=2262 score=0 首选**（ed20 rr28 ll12 dR8=dL8、rp0x11 lp0x19 pp0x08、双活无低位）；home_shot.js **FRAME=2263**+注释在位；`docs/games/swashbuckler.png` blob=**620ca086f…**、568×192、sha256=8cc6a215… == origin/main；README.md blob==origin/main。
- **回归门**：本会话零引擎改动、纯只读复核，基线 _smoke a779d9c3 / _flowsim / _fx / _tone / _bot 维持 §16b 记录不复跑。
- **/tmp**：自建只读校验 scratch `/tmp/wr_check_dom.sh` 已清；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_* 等）。
- **遗留（维持 §16b）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施（archive crack.dsk + build-run.js swash_record.ts）解封在位，需构造"贴脸场景"确定性 tape 另开会话做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。


## 16d. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16c 后新起（不 resume）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；子树 log：本地 HEAD=680a1c1（既有落后），origin/main 最新 swash 提交 **2f34f29(§16c)**+4413b30(§16b)+0c63df4(§16a)+08bd275(P28)+d2cb6d5(P27)+435865d(P26c)，其后为 DD2/Sabotage 等非本支线提交；写域提交走 sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（`git ls-tree -r origin/main -- <域>` 逐件 sha256 对拍）；工作区 M/?? 属同 blob 显示差与他机运行物，未触碰（含 `workshop/tools/home_shot.js`、`js/game.js`、`index.html`、`_flowsim.js` 等磁盘内容==origin/main，仅工作区 M 态）。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310 → 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、512 空洞全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差解释成立，非渲染 bug、非左人形**（与 §15q/16a/16b/16c 逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11，9 帧断言+3 稳定帧）+ **idle 28/28 全字段逐帧全等**（恒异字段无）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] JS f12-state(pose=0x20,pos=0x1e) vs f0013_p20 → **0/8192**；[OLD-BUG] sheet[pose&0x1F] → 104/8192 firstIdx=839；[unclamped pos=0x20] → 89/8192 —— 与 §15z/16a/16b/16c 一致。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选、f=2262 score=0 首选**（ed20 rr28 ll12 dR8=dL8、rp0x11 lp0x19 pp0x08、双活无低位）；home_shot.js 注释 **FRAME=2262/播放 2263** 在位；`docs/games/swashbuckler.png` sha256=**8cc6a215…**、568×192 == origin/main blob(620ca086f…)；README.md blob==origin/main。
- **回归门**：本会话零引擎改动、纯只读复核，基线 _smoke a779d9c3 / _flowsim / _fx / _tone / _bot 维持 §16c 记录不复跑。
- **/tmp**：自建只读校验 scratch `/tmp/wr_dom_check.sh`、`/tmp/wr_dom_list.txt` 已清；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_* 等）。
- **遗留（维持 §16c）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施（archive crack.dsk + build-run.js swash_record.ts）解封在位，需构造"贴脸场景"确定性 tape 另开会话做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16e. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16d 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；子树 log：本地 HEAD=680a1c1（既有落后），origin/main 最新 swash 提交 **b952e8f(§16d)**+2f34f29(§16c)+4413b30(§16b)+0c63df4(§16a)+08bd275(P28)+d2cb6d5(P27)，其后为 DD2/Sabotage 等非本支线提交；写域提交唯一路径=sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（`git ls-tree -r origin/main -- <域>` 逐件 sha256 对拍）；工作区 M/?? 属同 blob 显示差与他机运行物，未触碰。关键件：png sha256=**8cc6a215…**、568×192、git blob=**620ca086f…**；home_shot.js `FRAME=2263`（注释 FRAME=2262/播 2263 差 1 口径在位）；README.md disk==origin/main。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310 → 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际没清任何字节，310=原始全量差）→ <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、512 空洞全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差解释成立，非渲染 bug、非左人形**（与 §15q/16a/16b/16c/16d 逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11，9 帧断言+3 稳定帧）+ **idle 28/28**（$09C8/$09C9 残值对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] JS f12-state(pose=0x20,pos=0x1e) vs f0013_p20 → **0/8192** firstIdx=-1；[OLD-BUG] sheet[pose&0x1F] → 104/8192 firstIdx=839；[unclamped pos=0x20] → 89/8192 —— 与 §15z/16a/16b/16c/16d 一致。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选、f=2262 score=0 首选**（ed20 rr28 ll12 dR8=dL8 全对称、rp0x11 lp0x19 pp0x08、双活无低位）——与 §16d 一致，右帧渲染图即此帧。
- **回归门**：本会话零引擎改动、纯只读复核（四脚本均只读、无写盘），基线 _smoke a779d9c3 / _flowsim / _fx / _tone / _bot 维持 §16d 记录不复跑。
- **/tmp**：自建只读校验 scratch `/tmp/wr_dom_check.sh` 用毕 python 删除；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16d）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施（archive crack.dsk + build-run.js swash_record.ts）解封在位，需构造"贴脸场景"确定性 tape **另开会话、且须用户明确启动指令后**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16f. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16e 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；子树 log：本地 HEAD=680a1c1（既有落后），origin/main 最新 swash 提交 **a6e35a2(§16e)**+b952e8f(§16d)+2f34f29(§16c)+4413b30(§16b)+0c63df4(§16a)+08bd275(P28)+d2cb6d5(P27)+435865d(P26c)，其后为 DD2/Sabotage 等非本支线提交；写域提交唯一路径=sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（`git ls-tree -r origin/main -- <域>` 逐件 sha256 对拍，均走 `origin/main:` 前缀避开本地落后 HEAD）；工作区 M/?? 属同 blob 显示差与他机运行物，未触碰。关键件：png sha256=**8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b**、568×192、disk==origin/main；README.md disk sha b2d30a7b…==origin/main。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310（全在实像素，0 空洞）→ 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、空洞两文件非零各 12 全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差解释成立，非渲染 bug、非左人形**（与 §16e 及其前一串判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11，9 帧断言+3 稳定帧全 OK）+ **idle 28/28**（$09C8/$09C9 残值 210/1 对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] JS f12-state(pose=0x20,pos=0x1e) vs f0013_p20 → **0/8192** firstIdx=-1；[OLD-BUG] sheet[pose&0x1F] → 104/8192 firstIdx=839；[unclamped pos=0x20] → 89/8192 —— 与 §16e 及历史一致。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选、f=2262 score=0 首选**（ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位）——与 §16e 一致；home_shot.js 中 **FRAME=2262（注释）/ 播放 2263（const）** 在位；右帧渲染图即此帧，png==origin/main（620ca086f…）。
- **回归门**：本会话零引擎改动、纯只读复核（四脚本均只读、无写盘），基线 _smoke a779d9c3 / _flowsim / _fx / _tone / _bot 维持 §16e 记录不复跑。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16e）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施（archive crack.dsk + build-run.js swash_record.ts）解封在位，需构造"贴脸场景"确定性 tape **另开会话、且须用户明确启动指令后**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16g. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16f 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；子树 log：本地 HEAD=680a1c1（既有落后），origin/main 最新 swash 提交=**2fe27ad(§16f)**；写域提交唯一路径=sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（git ls-tree -r origin/main 逐件 git hash-object 对拍）；关键件：png sha256=**8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b**、568×192、disk==origin/main；README.md disk b2d30a7b…==origin/main；HANDOFF disk 9fd07ca9…==origin/main。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310（全在实像素，0 空洞）→ 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差解释成立，非渲染 bug、非左人形**（与 §16f 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11）+ **idle 28/28**；golden sha 全命中。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（证明修复必需）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选、f=2262 score=0 首选**（ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位）；home_shot.js FRAME=2262 在位；右帧 png==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16f）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16h. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16g 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；子树 log：本地 HEAD=680a1c1（既有落后），origin/main swash 链最新=P28(08bd275)，全仓 HEAD=**7a164dd(§16g)**（ls-remote 一致，无 remote drift）；写域提交唯一路径=sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（git ls-tree -r origin/main 逐件 git hash-object 对拍）；关键件：png sha256=**8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b**、568×192、disk==origin/main；README.md disk 37cb5bf8…==origin/main；HANDOFF disk 59656e1d…==origin/main。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310（全实像素、0 空洞）→ 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差成立，非渲染 bug、非左人形**（与 §16g 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11）+ **idle 28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（证明修复必需）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**（f=2262 score=0 首选：ed20 rr28 ll12 dR8=dL8 全对称、rp0x11 lp0x19 pp0x08、双活无低位）；home_shot.js 注释 **FRAME=2262** 在位；右帧 png==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16g）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16i. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16h 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；本地 HEAD=680a1c1（既有落后，未变）；origin/main 当时=14fc8b0(§16h) 后远端又前进为 **d480d24(Sabotage P165a)** → 本会话 fetch 后发现 **2942783(Sabotage P165b 台账批，apple)**；swash 支线最新提交仍=**14fc8b0(§16h)**；写域提交唯一路径=sab_commit.sh。
- **远端核实**：ls-remote 一次 `2942783…`（与 fetch 后 origin/main 一致，无二次漂移）；d480d24→2942783 仅改 `implementations/rust/docs/sabotage-domain-evaluation.md`（+2 行），**不触写域**，对 swash 支线零影响。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（git ls-tree -r -z origin/main 逐件 git hash-object 对拍）；关键件：png sha256=**8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b**、568×192、blob=620ca086f…==origin/main；README.md sha256=b2d30a7b…、blob=37cb5bf8…==origin/main；HANDOFF disk blob=63668a3c…==origin/main。工作区 M/?? 属同 blob 显示差与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310（全实像素、0 空洞）→ 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、512 空洞全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差成立，非渲染 bug、非左人形**（与 §16g/16h 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11）+ **idle 28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（证明修复必需）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**（f=2262 score=0 首选：ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位）；右帧 png==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16h）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16j. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16i 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；origin/main 仍=**82a5bdb(§16i)**，fetch 后无二次漂移（ls-remote 一致）；swash 支线最新提交=**82a5bdb(§16i)**；写域提交唯一路径=sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（git ls-tree -r -z origin/main 逐件 git hash-object 对拍）；关键件：png sha256=**8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b**、568×192、==origin/main；README.md sha256=**b2d30a7b…**==origin/main；home_shot.js 注释 **FRAME=2262** / const FRAME=**2263** 在位；HANDOFF disk==origin/main。工作区 M/?? 属同 blob 显示差与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0，裁断按 §15o 决断树）**：RAW diff=310（全实像素、0 空洞）→ 按非线性 HGR 映射重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差成立，非渲染 bug、非左人形**（与 §16h/16i 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11）+ **idle 28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（证明修复必需）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**（f=2262 score=0 首选：ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位）；右帧 png==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16i）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16k. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16j 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；fetch 后远端基线仍=**937f077(§16j)**（ls-remote 一致，无他域二次漂移→不需核实他域 diff）；swash 支线最新提交=**937f077(§16j)**。全程未触碰 goal 工具（kt 后端互斥禁令）。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（git ls-tree -r -z origin/main 逐件 git hash-object 对拍）；关键件：png sha256=**8cc6a215c234…**==origin/main；README.md sha256=**b2d30a7b27c9…**==origin/main；HANDOFF disk==origin/main。工作区 M/?? 属 index 落后伪影（本地 HEAD 停 680a1c1）与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0）**：RAW diff=310（全实像素、0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差成立，非渲染 bug、非左人形**（与 §16j 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳帧 df11..13==f11）+ **idle 28/28**（$09C8/$09C9 残值对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（证明修复必需）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**（f=2262 score=0 首选：ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位）；右帧 png==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物。
- **遗留（维持 §16j）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16l. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16k 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；初始本地 origin/main 参考=d385c33(§16k)；fetch 后发现远端 tip 前移 **038fa0e(Sabotage P166b 台账批)+6c71c02(P166a)**，`git diff --name-only d385c33..origin/main` **为空 → 未触写域**，对 swash 支线零影响；swash 支线最新提交仍=**d385c33(§16k)**；写域提交唯一路径=sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（python 逐件 git hash-object 对拍，可靠；bash 循环版有路径解析 bug 弃用）；关键件：png sha256=**8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b**、568×192、blob=620ca086f…==origin/main；README.md sha256=**b2d30a7b27c9…**==origin/main；home_shot.js 注释 **FRAME=2262** / const FRAME=**2263** 在位。工作区 M/?? 属 index 落后伪影（本地 HEAD 停 680a1c1）与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0）**：RAW diff=310（全实像素、0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=0（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差成立，非渲染 bug、非左人形**（与 §16k 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳帧 df11..13==f11）+ **idle 28/28**（$09C8/$09C9 残值对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（证明修复必需）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**（f=2262 score=0 首选：ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位）；右帧 png==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物。
- **遗留（维持 §16k）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16m. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16l 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；本地 HEAD=680a1c1（既有落后，未变，禁 pull/rebase/reset/stash/merge）；fetch 后远端 tip=`8b8210c76(DD2 P5c51)+18a92fc(P5c51 领域线)`，父链含 **a9b6e4b(§16l)**；ls-remote 一致无二次漂移；swash 支线最新提交=**a9b6e4b(§16l)**；后续仅 DD2 域推进，diff --name-only 未触写域；写域提交唯一路径=sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（python 逐件 git hash-object 对拍）；关键件：png sha256=**8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b**、568×192==origin/main；README.md sha256=**b2d30a7b27c9…**==origin/main；home_shot.js 注释 **FRAME=2262** / const FRAME=**2263** 在位。工作区 1001 项 M/?? 属 index 落后伪影（本地 HEAD 停 680a1c1）与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0）**：RAW diff=310（全实像素、0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列(c9-15/17-23/32-37)后**背景差异=0/8192** → <310 档查左人形 → c9-15 带差异=**0**（排除）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、512 空洞全等 ⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差成立，非渲染 bug、非左人形**（与 §16l 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11）+ **idle 28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（证明修复必需）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**（f=2262 score=0 首选：ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位）；右帧 png==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16l）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16n. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16m 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；本地 HEAD=680a1c1（既有落后，未变，禁 pull/rebase/reset/stash/merge）；fetch 后远端 tip 仍=`354851909(DD2 P5b106 $C1 双身份交付)`，ls-remote HEAD 一致无二次漂移；swash 支线最新提交=`c49284e(§16m)`；后续仅 DD2 域推进，diff --name-only c49284e..origin/main 未触写域；写域提交唯一路径=sab_commit.sh。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（python 逐件 git hash-object 对拍，本会话自跑 total=130 ok=130）；关键件：docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`==origin/main；home_shot.js 注释 FRAME=2262 / const FRAME=2263 在位；工作区 M/?? 属 index 落后伪影（本地 HEAD 停 680a1c1）与他机运行物，未触碰。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0）**：RAW diff=310（全实像素、0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际没清任何字节，310=原始全量差）→ 310 全在 y64-127 实体带 c17-23(玩家134)+c32-37(右敌176)、方向全 idle 有值/D 侧 0x00、c9-15 带差异=**0**（排除左人形）⇒ **310=进实战首帧 f0 空带帧位差（抓帧帧号伪影），跨 run 采集差成立，非渲染 bug、非左人形**（与 §16m 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11）+ **idle 28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐）；golden sha 全命中（f0=70a14c2e…/f1=e6f65360…/f3=b42f7ba1…/f5=f11=a85f6d67…）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（证明修复必需）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**（f=2262 score=0 首选：ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位；备选 f=2265/2807 score=1）；右帧 png==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16m）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16o. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 130 件==origin/main，无待办（2026-12-15 本会话）✅
- **接管**：接 §16n 后新起（不 resume 旧会话）。自证：pwd=/home/ft/wzong/workspace/retro-rewind；本地 HEAD=680a1c1（既有落后，未变，禁 pull/rebase/reset/stash/merge）；fetch 后远端 tip 新高=d278096，diff --name-only c906142..origin/main 仅 implementations/rust/docs/sabotage-domain-evaluation.md（未触写域）；swash 支线提交 28e0641(P26-f2262)→…→08bd275(P28) 均已在 origin/main 历史。
- **写域核对**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **130 件磁盘 blob==origin/main（0 失配、0 缺失）**（本会话 python 逐件 git hash-object 对拍 total=130 ok=130）；docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`（f2262 双翼帧 blob 620ca08），home_shot.js 注释 FRAME=2262 / const FRAME=2263 在位。
- **§15o 分叉复核（p25_recount.js 本会话复跑 exit 0）**：RAW diff=310（310 实像素、0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际未清任何字节，310=原始全量差）→ 310 全在 y64-127 实体带 c17-23(玩家 134)+c32-37(右敌 176)、idle 侧有值/D 侧 0x00 计 310 反向 0（实体带非零 idle=310/D=0）、c9-15 左人形差异=0 ⇒ **310=进实战首帧 f0 空带 vs f1 已画精灵的帧位伪影（跨 run 采集差），非渲染 bug、非左人形**（与 §16n 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1..df10 九断言 + 稳定帧 df11..13==f11 全 OK）+ **idle 28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐）；golden sha 全命中（f0=70a14c2e/f1=e6f65360/f3=b42f7ba1/f5=f11=a85f6d67）。
- **P28 低姿态直查（p28_cmp_right3.js exit 0）**：[FIXED] 0/8192 firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（修复必需性复证）；[unclamped] 89/8192。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**（f=2262 score=0 首选：ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双活无低位；备选 f=2265/2807/3043…；同 §16n）；右帧 png 磁盘==origin/main（8cc6a215…）。
- **回归门**：本会话零引擎改动、四脚本均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16n）**：低位生物贴脸钳位 golden 帧 e2e —— 捕获设施解封在位，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16p. 左低位生物贴脸钳位 golden e2e：死亡会话物证恢复 + 就绪配方（2026-12-16 本会话）✅
- **接入**：接 §16o 遗留（"低位生物贴脸钳位 golden 帧 e2e——需用户明确启动指令后另开会话再做"）。本会话**不越门跑抓帧**，
  只做该任务的前置恢复：发现死亡会话（512K 溢出）在 `implementations/js/machines/apple2-golden/src/` 留下
  **3 个 untracked 贴脸锻造脚本**（p28_forge.ts/diag5.ts/pcprobe.ts，mtime 12-15 18:44-19:47，均不在 origin/main，
  无运行进程）+ `/tmp/p28_forge_hr/`(6 bin) + `/tmp/p28_forge_trace.json`(40 帧 trace，12-15 23:54)——全部未归档即死亡，清场即永久丢失。
- **恢复**：只读快照进证据树 `workshop/evidence/p29_facehug_1216/`（forge_*.ts×3 + golden/{f0009,f0010,f0011}{p1,p2}.bin + trace_p28_forge.json
  + SHA256SUMS.txt + README.md 就绪配方）；apple2-golden 三原件未改未动；/tmp 原物任清理。写域=swashbuckler_js 证据树 + 本段。
- **恢复运行定性（已实证，勿重跑）**：f10 trace 落定左低位贴脸态（LCF=0x80、$08D3=0x0E=ED−2、da=2、pose=0x21、ED=0x10、E8=0x08、R08=0x1E、L08=0x01）；
  f11 $09DF 0→1（$154A 贴脸计数）后低位生物撤场；`f0011.p1`=ec924ef1… 比 idle **+34 新增 px/0 擦除/11 改写、全在 c14-19×y112-123**=贴脸低位生物 blit 帧（帧号 lag 同 P25/P28）；
  f0009/f0010.p1（+全部 .p2）==e6f65360…=已知 idle golden f1 → **锻造 dump 通道与 golden 源盘逐字节一致，可信**。
- **就绪配方（供授权会话一键续做）**：JS 对拍元组=f10 trace（$09CF=0x80/$09D3=0x21/$08D3=0x0E/$08DA=2 + ED/E8/R08/L08）；
  comparator 模板=p28_cmp_right3.js，目标 0/8192 + 反证档 [OLD-BUG sheet&0x1F]/[未钳位]；forge $09DA→$08DA 距离字段笔误待复核；
  回归门=_smoke(a779d9c3)+_flowsim+_fx+_tone。细节全在 p29_facehug_1216/README.md。
- **门控**：本会话未跑新 golden 抓帧、未写 comparator、零引擎改动；"贴脸 e2e 执行"仍=用户明确启动指令后另开会话。
- **提交**：sab_commit.sh —— p29_facehug_1216/ 全件 + 本段（HANDOFF-Swashbuckler.md）。

## 16q. P29 归档落地推送 + 本会话复核：D-move 310 判定、P27/P28、README 双翼全绿，写域==origin/main（2026-12-16 本会话）✅
- **接入（新起不 resume）**：接 §16p 承接指令——其"提交：sab_commit.sh —— p29_facehug_1216/ 全件 + §16p HANDOFF 段"本会话正式落地（上一会话移交时仅 dry 未 go）；P29 证据已安全推送，见下。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；`git log --oneline -5 -- swashbuckler_js/` 本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge），P25-P29 已在远端历史；写域限 swashbuckler_js 子树 + HANDOFF-Swashbuckler.md（README 拼图属用户明令本任务）。
- **P29 提交推送（sab_commit.sh go）**：清单 13 件（HANDOFF-Swashbuckler.md + p29_facehug_1216/ 12 件）基于 origin/main 临时 worktree 提交并 `push origin HEAD:main` ⇒ **`d6390db` 已上远端，13/13 SAME**；worktree 已 remove/prune；此后 fetch 后磁盘与 origin/main 全量核实 FULL-SYNC（git hash-object 逐件 0 失配/0 缺失，含 16p 段已上线）。
- **§15o 分叉复核（p25_recount.js 复跑 exit 0）**：RAW diff=310（310 实像素/0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际未清任何字节）→ 310 全在 y64-127 实体带 c17-23(玩家 134)+c32-37(右敌 176)、idle 侧有值/D 侧 0x00 计 310 反向 0、c9-15 左人形差异=0 ⇒ **310=进实战首帧 f0 空带 vs f1 已画精灵的帧位伪影（跨 run 采集差），非渲染 bug、非左人形**（与 §16o/16p 判定逐字一致）。
- **p27_compare.js（exit 0）**：D-move renderHires **0/8192**（df1..df10 九断言+稳定帧 df11..13==f11）+ idle 28/28（$09C8/$09C9 残值 0xD2/0x01 对齐）；golden sha 全命中（f0=70a14c2e/f1=e6f65360/f3=b42f7ba1/f5=f11=a85f6d67）。
- **README 双翼（用户任务：右帧=左右两侧敌人进攻）**：scan_wing.js 复跑 **704 候选 exit 0**——top 40 全部双活（$00E9/$09CD &0xC0==0x80）、f=2262 score=0 首选（ed20 rr28 ll12 dR8=dL8 sym=0 全对称、rp0x11 lp0x19 pp0x08、双距 8=8、无特效/无死亡定格/无低位生物，备选 f=2265/2807/3043…）；`ascii2262.js` 文本预览确认右帧实为玩家居中+左敌人+右敌人同带夹击（非旧"仅单翼防守"画面）；右帧 png 磁盘 blob==origin/main（8cc6a215…），home_shot.js FRAME=2263 / 注释 FRAME=2262 在位。
- **回归门**：本会话零引擎改动、四脚本只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/sabwt.* 为 DD2 P5b83/sabotage 提交残留 worktree，mtime 12-14/12-15，非本会话）；P29 证据已入库，/tmp 原物任清理。
- **遗留（维持 §16n/16p）**：低位生物贴脸钳位 golden 帧 e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/，需用户明确启动指令后另开会话再做；forge $09DA→$08DA 距离字段笔误待复核；未建模 ZP 字段维持 §15u。
- **写域**：本次=evidence p29_facehug_1216/ + HANDOFF；引擎/README 双翼早已在 origin/main。本段后再提交仅 HANDOFF-Swashbuckler.md。

## 16r. 遗留复核结算：forge 距离字段 $09DA→$08DA 笔误——确认成立、零渲染影响（2026-12-16 本会话）✅
- **接入**：接 §16q 遗留清单第二项（"forge $09DA→$08DA 距离字段笔误待复核"）。纯只读一审，未跑任何新抓帧、未动引擎/证据 bin，facehug e2e 执行仍=用户门控动作。
- **复核结论**：**笔误确认成立**。①语义错位：`$08DA`=左低位生物距离（game.js:214，r0B43 每帧 `z.$08DA=(z.$ED-z.$08D3)&0xFF` 派生）；`$09DA`=右人形停顿倒计时（$15DA，r1071 节拍：`if(z.$09DA&0x80){z.$09DA--;…}` 及 `z.$09DA=k>=0x0C?0x82:…`）——forge 注释自称"$08DA 距离快照一致"，实际 poke 落在 $09DA。②**零渲染影响**：贴脸 Golden 帧 f0011 由 poke $09CF=0x80（在场旗）+$08D3=ED-2（位置）+$09D3=0x21（姿态）驱动；$0A8F→r0B43 渲染前用位置重算 $08DA ⇒ forge 的 $09DA 写入既属错字段、又被派生覆盖，纯冗余 NOP；对 0/8192 对拍无任何作用；恢复物证定性（f0011 比 idle +34px 全在 c14-19×y112-123）不依赖此 poke，**结论不变**。trace 的 da 字段自始从 $ED-$08D3 实算（正确语义）。③处置：无需返工，可选加固=删该行。
- **写域**：本次=evidence p29_facehug_1216/README.md（新增 §笔误复核 节 + 表格/元组/操作书三处标注）+ HANDOFF-Swashbuckler.md §16r。
- **/tmp**：本会话零 scratch；未触碰他人运行物。
- **回归门**：零引擎/零测试改动，无需重跑。
- **遗留（维持 §16q）**：低位生物贴脸钳位 golden e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/README.md（含本次笔误结算），需用户明确启动指令后另开会话再做；未建模 ZP 字段维持 §15u。
- **提交**：sab_commit.sh —— p29_facehug_1216/README.md + 本段（HANDOFF-Swashbuckler.md）。

## 16s. 新会话独立复核：五门回归 + D-move 310 + P27/P28 + README 双翼全绿，写域 FULL-SYNC（2026-12-16 本会话）✅
- **接入（新起不 resume）**：接 §16r 后新起。任务书=D-move 帧 310/8192 失配判定独立复核（§15o）+ 用户新令"readme 首页 swashbuckler 拼图右帧换成 左右两侧都有敌人进攻"（P26 已落地，本会话复核确认）。本会话为纯只读复核：**零引擎/零测试/零证据改动**，只追加本 HANDOFF 段。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；`git log --oneline -5 -- implementations/js/games/swashbuckler_js/` 本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge），P25-P29 已在远端历史（origin/main 最新 swash 提交=1b8cb44 §16r）；写域限 swashbuckler_js 子树 + HANDOFF-Swashbuckler.md（README 拼图属用户明令本任务）。
- **写域核对（FULL-SYNC）**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **142 件磁盘 blob==origin/main（0 失配、0 缺失）**（python 逐件 git hash-object 对拍 total=142 ok=142）；docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`（右帧=双翼 f2262 帧）；home_shot.js 注释 FRAME=2262（用户指令）/ const FRAME=2263 在位。
- **五门回归（当前磁盘==origin/main 引擎，本会话实跑全绿）**：`_smoke.js` PASS **hash=a779d9c3**（==历史基线；bot 击杀 64/seed 无关/idle 不掉命/贴脸 3 刺 over+任意键重启/全状态渲染非空，5 组断言）｜`_flowsim.js` PASS（boot/title/A-D-S/L 门禁/击杀/射程/对拼深浅/出生分档/被刺/送命/里程碑/低位生物/空转帧/HUD/P15 姿态衰减 15 组）｜`_fx.js` PASS（命中火花/刺姿保持/DEAD1→DEAD2 残影/零模拟改动/换回合清空）｜`_tone.js` PASS（onTone bursts=[5,2]）｜`_bot.js` PASS（bot 27 跑全存活 0 掉命/score==kills）。
- **§15o 分叉复核（p25_recount.js 本会话复跑 exit 0）**：RAW diff=310（**310 实像素/0 空洞**）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际未清任何字节，310=原始全量差）→ 310 全在 y64-127 实体带 c17-23(玩家 134)+c32-37(右敌 176)、方向 idle 侧有值/D 侧 0x00 计 310 反向 0、c9-15 左人形差异=0 ⇒ **310=进实战首帧 f0 空带 vs f1 已画精灵的帧位伪影（跨 run 采集差），非渲染 bug、非左人形**（与 §16r 判定逐字一致）。
- **P27（p27_compare.js 本会话复跑 exit 0）**：D-move renderHires **0/8192**（df1..df10 九断言+稳定帧 df11..13==f11 全 OK）+ idle **28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐）；golden sha 全命中（f0=70a14c2e/f1=e6f65360/f3=b42f7ba1/f5=f11=a85f6d67）。
- **P28（p28_cmp_right3.js 本会话复跑 exit 0）**：[FIXED] **0/8192** firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（修复必需性复证）；[unclamped] 89/8192。
- **README 双翼（用户任务复核：右帧=左右两侧敌人进攻）**：`scan_wing.js` 复跑 **704 候选 exit 0**——top 40 全部双活（$00E9/$09CD &0xC0==0x80）、f=2262 score=0 首选（ed20 rr28 ll12 **dR8=dL8 sym=0 全对称**、rp0x11 lp0x19 pp0x08、双距 8=8、无特效/无死亡定格/无低位生物，备选 f=2265/2807/3043…）；`ascii2262.js` 文本预览确认右帧实为**玩家居中+左敌人+右敌人同带夹击**（非旧"仅单翼防守"画面）⇒ **readme 首页拼图右帧=双翼夹击已在 origin/main 就位（png 8cc6a215），无需再改**；home_shot.js FRAME=2263/注释 FRAME=2262 在位。
- **回归门**：本会话零引擎改动；五测试+三复核脚本（p25_recount/p27_compare/p28_cmp_right3/scan_wing/ascii2262）均只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：仅临时比对文件 /tmp/_om.bin（已清空）；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16r）**：低位生物贴脸钳位 golden 帧 e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/README.md（含 §16r 笔误结算），需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16t. README 右帧 png 确定性重生成对拍：当前引擎重跑 home_shot → 与已提交 png 逐字节一致（2026-12-16 本会话）✅
- **接入**：§16s 后续。用户明令交付物（readme 首页拼图右帧=左右两侧敌人进攻，png=docs/games/swashbuckler.png）的**字节级出处证明**——当前 origin/main 引擎重生成该 png，对拍已提交 blob。
- **做法（零共享区改动）**：`git worktree add --detach /tmp/hswt_regen_* origin/main`（临时 worktree，与 sab_commit 同法）→ 在 worktree 内 `node workshop/tools/home_shot.js`（FRAME=2263，注释 FRAME=2262 双翼夹击）→ 输出 worktree 内 docs/games/swashbuckler.png → sha256 与 `git show origin/main:docs/games/swashbuckler.png` 对拍；跑完即 `worktree remove --force`+prune。
- **结果**：重生成 568x192 frame=2263 → **sha256=8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b == 已提交 png 逐字节一致** ⇒ readme 右帧（玩家居中+左敌 0x19@12+右敌 0x11@28 双距 8=8 对称夹击）确为当前引擎确定性输出，引擎与交付物零漂移，用户明令画面已在 origin/main 就位。
- **回归门**：本会话零引擎改动；本段仅追加 HANDOFF；他人 worktree（/tmp/sabwt.*、/tmp/swpush）未触碰。
- **/tmp**：仅临时 worktree（已 remove/prune）；无其它留存 scratch。
- **遗留（维持 §16r/16s）**：低位生物贴脸钳位 golden 帧 e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/README.md，需**用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16u. 贴脸 e2e 就绪配方预飞：p29 归档 SHA256SUMS 10/10 + 候选 golden 帧像素增量复核全一致（2026-12-16 本会话）✅
- **接入**：§16t 后续。被门控项（低位生物贴脸钳位 golden e2e）执行前的**归档就绪预飞**——纯只读核验，未跑任何新抓帧/未动 apple2-golden 运行物。
- **SHA256SUMS 对拍（sha256sum -c exit 0）**：p29_facehug_1216/ 全 10 件逐一命中——forge_leftlow_{facehug,diag5,pcprobe}.ts×3 + trace_p28_forge.json + golden/{f0009,f0010,f0011}{p1,p2}.bin×6；其中 f0010.p1/p2==f0009.p1/p2==e6f65360…（idle golden），f0011.p1=ec924ef1…，全部与 SHA256SUMS.txt 记录一致。
- **候选帧像素增量独立复核（只读对拍 golden/f0010.p1 ↔ f0011.p1，8192B/份）**：added(0→非0)=**34**、erased=**0**、rewritten=**11**；diff 列={14,15,16,17,18,19}（c14-19）、y/8 组={14,15}、**全部落 y112-123**；base 非零 4023 / fh 非零 4057（+34）⇒ 与 p29 README 定性（+34px 全在玩家列 c14-19×y112-123）**逐字一致**，低位生物 blit 候选帧物证字节级可采信。
- **配方引用在位**：comparator 模板 p28_pose_direct_1215/p28_cmp_right3.js 本会话（§16s）已复跑 [FIXED] 0/8192；f10 state 元组在 p29 README「JS 对拍重放状态元组」节；$09DA→$08DA 笔误已结算（§16r）。
- **结论**：未来授权会话可**免重验、直接按配方开跑**（写 comparator → 目标 0/8192 → 反证档三互证 → 回归门）；就绪配方完整性已闭环。
- **回归门**：零引擎改动、全部只读无写盘；本段仅追加 HANDOFF。
- **/tmp**：无留存 scratch。
- **遗留（维持 §16r/16s）**：低位生物贴脸钳位 golden 帧 e2e 执行——配方已就绪且本次预飞全绿，仍须**用户明确启动指令后另开会话**执行；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16v. 新会话独立复核：D-move 310 + P27/P28 + README 双翼全绿，写域 142 件==origin/main，无待办（2026-12-16 本会话）✅
- **接入（新起不 resume）**：接 §16u 后新起。任务书=D-move 帧 310/8192 失配判定独立复核（§15o）+ 用户明令"readme 首页 swashbuckler 拼图右帧换成 左右两侧都有敌人进攻"（已落地，本会话复核确认）。纯只读复核：**零引擎/零测试/零证据改动**，只追加本 HANDOFF 段。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；`git log --oneline -5 -- implementations/js/games/swashbuckler_js/` 本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge），P25-P29 已在远端历史（origin/main 最新 swash 提交=aa61963 §16u）；写域限 swashbuckler_js 子树 + HANDOFF-Swashbuckler.md（README 拼图属用户明令本任务）；提交唯一路径=sab_commit.sh。
- **写域核对（FULL-SYNC）**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **142 件磁盘 blob==origin/main（0 失配、0 缺失）**（python 逐件 git hash-object 对拍 total=142 ok=142）；docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`（568×192，git blob=620ca086f…，右帧=双翼 f2262 帧）；home_shot.js 注释 FRAME=2262（用户指令）/ const FRAME=2263 在位。
- **§15o 分叉复核（p25_recount.js 本会话复跑 exit 0）**：RAW diff=**310**（310 实像素/0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际未清任何字节，310=原始全量差）→ 310 全在 y64-127 实体带 c17-23(玩家 134)+c32-37(右敌 176)、方向 idle 侧有值/D 侧 0x00 计 310 反向 0、c9-15 左人形差异=0 ⇒ **310=进实战首帧 f0 空带 vs f1 已画精灵的帧位伪影（抓帧帧号伪影，跨 run 采集差解释成立），非渲染 bug、非左人形**（与 §16u/§16s 及 §15q 起全链判定逐字一致）。
- **P27（p27_compare.js 本会话复跑 exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11 全 OK）+ idle **28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐，恒异字段无）；golden sha 全命中（f0=70a14c2e/f1=e6f65360/f3=b42f7ba1/f5=f11=a85f6d67）。
- **P28（p28_cmp_right3.js 本会话复跑 exit 0）**：[FIXED] **0/8192** firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（修复必需性复证）；[unclamped] 89/8192。
- **README 双翼（用户任务复核：右帧=左右两侧敌人进攻）**：`scan_wing.js` 复跑 **704 候选 exit 0**——f=2262 score=0 首选（ed20 rr28 ll12 **dR8=dL8 sym=0 全对称**、rp0x11 lp0x19 pp0x08、双活无低位、无特效/无死亡定格，备选 f=2265/2807/3043…）；`ascii2262.js` 文本预览确认右帧实为**玩家居中+左敌 0x19 逼近+右敌 0x11 起手同带夹击**（非旧"仅单翼防守"画面）⇒ **readme 首页拼图右帧=双翼夹击已在 origin/main 就位（png 8cc6a215，磁盘==origin/main），无需再改**。
- **回归门（当前磁盘==origin/main 引擎，本会话实跑全绿）**：`_smoke.js` PASS **hash=a779d9c3**（==历史基线）｜`_flowsim.js` PASS（15 组）｜`_fx.js` PASS（命中火花/刺姿/残影/换回合）｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（bot 27 跑 0 掉命/score==kills）。
- **/tmp**：本会话无自建留存 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16s/16u）**：低位生物贴脸钳位 golden 帧 e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/README.md（含 §16r 笔误结算 + §16u 预飞），**需用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16w. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 142 件==origin/main，无待办（2026-12-16 本会话）✅
- **接入（新起不 resume）**：接 §16v 后新起。任务书=D-move 帧 310/8192 失配判定独立复核（§15o）+ 用户明令"readme 首页 swashbuckler 拼图右帧换成 左右两侧都有敌人进攻"（已落地，本会话复核确认）。纯只读复核：**零引擎/零测试/零证据改动**（仅重生成 png 作确定性对拍，字节与远端逐字一致、无实际改动），只追加本 HANDOFF 段。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；`git log --oneline -5 -- implementations/js/games/swashbuckler_js/` 本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge），P25-P29 已在远端历史（origin/main 最新 swash 提交=466f8cb §16v）；写域限 swashbuckler_js 子树 + HANDOFF-Swashbuckler.md（README 拼图属用户明令本任务，png 已就位）；提交唯一路径=sab_commit.sh。
- **写域核对（FULL-SYNC）**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **142 件磁盘 blob==origin/main（0 失配、0 缺失）**（node git hash-object 逐件对拍 total=142 ok=142）；docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`（568×192，git blob=620ca086f…，右帧=双翼 f2262 帧）；home_shot.js 注释 FRAME=2262（用户指令）/ const FRAME=2263 在位。
- **§15o 分叉复核（p25_recount.js 本会话复跑 exit 0）**：RAW diff=**310**（310 实像素/0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际未清任何字节，310=原始全量差）→ 310 全在 y64-127 实体带 c17-23(玩家 134)+c32-37(右敌 176)、方向 idle 侧有值/D 侧 0x00 计 310 反向 0、c9-15 左人形差异=0 ⇒ **310=进实战首帧 f0 空带 vs f1 已画精灵的帧位伪影（抓帧帧号伪影，跨 run 采集差解释成立），非渲染 bug、非左人形**（与 §16v/§16u 及 §15q 起全链判定逐字一致）。
- **P27（p27_compare.js 本会话复跑 exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11 全 OK）+ idle **28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐，恒异字段无）；golden sha 全命中（f0=70a14c2e/f1=e6f65360/f3=b42f7ba1/f5=f11=a85f6d67）。
- **P28（p28_cmp_right3.js 本会话复跑 exit 0）**：[FIXED] **0/8192** firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（修复必需性复证）；[unclamped] 89/8192。
- **README 双翼（用户任务复核：右帧=左右两侧敌人进攻）**：`scan_wing.js` 复跑 **704 候选 exit 0**——f=2262 score=0 首选（ed20 rr28 ll12 **dR8=dL8 sym=0 全对称**、rp0x11 lp0x19 pp0x08、双活无低位；备选 f=2265/2807/3043… 同 §16v）；`ascii2262.js` 文本预览确认右帧实为**玩家居中+左敌 0x19 逼近+右敌 0x11 起手同带夹击**（非旧"仅单翼防守"画面）⇒ **readme 首页拼图右帧=双翼夹击已在 origin/main 就位，无需再改**；本会话另重跑 home_shot（FRAME=2263）复现 png **sha256 与已提交逐字节一致**（8cc6a215c…，确定性出口复证，§16t 结论再确认）。
- **回归门（当前磁盘==origin/main 引擎，本会话实跑全绿）**：`_smoke.js` PASS **hash=a779d9c3**（==历史基线）｜`_flowsim.js` PASS（15 组）｜`_fx.js` PASS（命中火花/刺姿/残影/换回合）｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（bot 27 跑 0 掉命/score==kills）。
- **/tmp**：本会话自建 scratch 仅 /tmp/swash_png_pre.png（home_shot 预对拍备份），已清除；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16s/16u）**：低位生物贴脸钳位 golden 帧 e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/README.md（含 §16r 笔误结算 + §16u 预飞），**需用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16x. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 142 件==origin/main，无待办（2026-12-16 本会话）✅
- **接入（新起不 resume）**：接 §16w 后新起。任务书=D-move 帧 310/8192 失配判定独立复核（§15o）+ 用户明令"readme 首页 swashbuckler 拼图右帧换成 左右两侧都有敌人进攻"（P26 系已落地，本会话复核确认）。纯只读复核：**零引擎/零测试/零证据改动**，只追加本 HANDOFF 段。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；`git log --oneline -5 -- implementations/js/games/swashbuckler_js/` 本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge），P25-P29 已在远端历史（origin/main 最新 swash HANDOFF 提交=d932f7c §16w）；写域限 swashbuckler_js 子树 + HANDOFF-Swashbuckler.md（README 拼图属用户明令本任务，png 已就位）；提交唯一路径=sab_commit.sh。
- **写域核对（FULL-SYNC）**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **142 件磁盘 blob==origin/main（0 失配、0 缺失）**（python 逐件 git hash-object 对拍 total=142 ok=142）；docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`（568×192，git blob=620ca086f…，右帧=双翼 f2262 帧）；home_shot.js 注释 FRAME=2262（用户指令）/ const FRAME=2263 在位。
- **§15o 分叉复核（p25_recount.js 本会话复跑 exit 0）**：RAW diff=**310**（310 实像素/0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际未清任何字节，310=原始全量差）→ 310 全在 y64-127 实体带 c17-23(玩家 134)+c32-37(右敌 176)、方向 idle 侧有值/D 侧 0x00 计 310 反向 0、c9-15 左人形差异=0 ⇒ **310=进实战首帧 f0 空带 vs f1 已画精灵的帧位伪影（抓帧帧号伪影，跨 run 采集差解释成立），非渲染 bug、非左人形**（与 §16w/§16v 及 §15q 起全链判定逐字一致）。
- **P27（p27_compare.js 本会话复跑 exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11 全 OK）+ idle **28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐，恒异字段无）；golden sha 全命中（f0=70a14c2e/f1=e6f65360/f3=b42f7ba1/f5=f11=a85f6d67）。
- **P28（p28_cmp_right3.js 本会话复跑 exit 0）**：[FIXED] **0/8192** firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（修复必需性复证）；[unclamped] 89/8192。
- **README 双翼（用户任务复核：右帧=左右两侧敌人进攻）**：`scan_wing.js` 复跑 **704 候选 exit 0**——f=2262 score=0 首选（ed20 rr28 ll12 **dR8=dL8 sym=0 全对称**、rp0x11 lp0x19 pp0x08、双活无低位；备选 f=2265/2807/3043… 同 §16v）；`ascii2262.js` 文本预览确认右帧实为**玩家居中+左敌 0x19 逼近+右敌 0x11 起手同带夹击**（非旧"仅单翼防守"画面）⇒ **readme 首页拼图右帧=双翼夹击已在 origin/main 就位（png 8cc6a215，磁盘==origin/main），无需再改**。
- **回归门（当前磁盘==origin/main 引擎，本会话实跑全绿）**：`_smoke.js` PASS **hash=a779d9c3**（==历史基线）｜`_flowsim.js` PASS（15 组）｜`_fx.js` PASS（命中火花/刺姿/残影/换回合）｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（bot 27 跑 0 掉命/score==kills）。
- **/tmp**：本会话全部复核脚本只读无写盘、零自建 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16s/16u）**：低位生物贴脸钳位 golden 帧 e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/README.md（含 §16r 笔误结算 + §16u 预飞），**需用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16y. 新会话独立复核：D-move 310 判定 + P27/P28 + README 双翼全绿，写域 142 件==origin/main，无待办（2026-12-16 本会话）✅
- **接入（新起不 resume）**：接 §16x 后新起。任务书=D-move 帧 310/8192 失配判定独立复核（§15o）+ 用户明令"readme 首页 swashbuckler 拼图右帧换成 左右两侧都有敌人进攻"（P26 系已落地，本会话复核确认）。纯只读复核：**零引擎/零测试/零证据改动**，只追加本 HANDOFF 段。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；`git log --oneline -5 -- implementations/js/games/swashbuckler_js/` 本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge），P25-P29 已在远端历史（origin/main 最新 swash HANDOFF 提交=741ec9f §16x）；写域限 swashbuckler_js 子树 + HANDOFF-Swashbuckler.md（README 拼图属用户明令本任务，png 已就位）；提交唯一路径=sab_commit.sh。会话全程收到 goal 注入，**按 user 硬性禁用未调用任何 goal 工具、未据此续跑**。
- **写域核对（FULL-SYNC）**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **142 件磁盘 blob==origin/main（0 失配、0 缺失）**（python 逐件 git hash-object 对拍 total=142 ok=142）；docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`（568×192，git blob=620ca086f…，右帧=双翼 f2262 帧）；home_shot.js 注释 FRAME=2262（用户指令）/ const FRAME=2263 在位。
- **§15o 分叉复核（p25_recount.js 本会话复跑 exit 0）**：RAW diff=**310**（310 实像素/0 空洞）→ 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192**（旧 bg_chk.js 线性掩列实际未清任何字节，310=原始全量差）→ 310 全在 y64-127 实体带 c17-23(玩家 134)+c32-37(右敌 176)、方向 idle 侧有值/D 侧 0x00 计 310 反向 0、c9-15 左人形差异=0 ⇒ **310=进实战首帧 f0 空带 vs f1 已画精灵的帧位伪影（抓帧帧号伪影，跨 run 采集差解释成立），非渲染 bug、非左人形**（与 §16x/§16w 及 §15q 起全链判定逐字一致）。
- **P27（p27_compare.js 本会话复跑 exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df10==f5..f11、稳定帧 df11..13==f11 全 OK）+ idle **28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐，恒异字段无）；golden sha 全命中（f0=70a14c2e/f1=e6f65360/f3=b42f7ba1/f5=f11=a85f6d67）。
- **P28（p28_cmp_right3.js 本会话复跑 exit 0）**：[FIXED] **0/8192** firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（修复必需性复证）；[unclamped] 89/8192。
- **README 双翼（用户任务复核：右帧=左右两侧敌人进攻）**：`scan_wing.js` 复跑 **704 候选 exit 0**——f=2262 score=0 首选（ed20 rr28 ll12 **dR8=dL8 sym=0 全对称**、rp0x11 lp0x19 pp0x08、双活无低位；备选 f=2265/2807/3043… 同 §16x）；`ascii2262.js` 文本预览确认右帧实为**玩家居中+左敌 0x19 逼近+右敌 0x11 起手同带夹击**（非旧"仅单翼防守"画面）⇒ **readme 首页拼图右帧=双翼夹击已在 origin/main 就位（png 8cc6a215，磁盘==origin/main），无需再改**。
- **回归门（当前磁盘==origin/main 引擎，本会话实跑全绿）**：`_smoke.js` PASS **hash=a779d9c3**（==历史基线）｜`_flowsim.js` PASS（15 组）｜`_fx.js` PASS（命中火花/刺姿/残影/换回合）｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（bot 27 跑 0 掉命/score==kills）。
- **/tmp**：本会话全部复核脚本只读无写盘、零自建 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16s/16u）**：低位生物贴脸钳位 golden 帧 e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/README.md（含 §16r 笔误结算 + §16u 预飞），**需用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 16z. 新会话独立复核：D-move 310 判定 + P26/P27/P28 + __zp + README 双翼 + 六门全绿，写域 142 件==origin/main，无待办（2026-12-16 本会话）✅
- **接入（新起不 resume）**：接 §16y 后新起。任务书=接管 swashbuckler js 复刻任务（先读 HANDOFF-Swashbuckler.md + git status 再继续）。纯只读复核：**零引擎/零测试/零证据改动**，只追加本 HANDOFF 段。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge），P25-P29 已在远端历史（origin/main 最新 swash 提交=904636f §16y，origin/main tip 现为 Sabotage 9a094d8＝他人活跃，提交仍走 sab_commit.sh 以新 tip 重建）；写域限 swashbuckler_js 子树 + HANDOFF-Swashbuckler.md（README 拼图已就位）；提交唯一路径=sab_commit.sh。
- **写域核对（FULL-SYNC）**：swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md 共 **142 件磁盘 blob==origin/main（0 失配、0 缺失）**（py3 逐件 git hash-object 对拍 total=142 ok=142）；docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`（568×192）；home_shot.js 注释 FRAME=2262（用户指令）/ const FRAME=2263 在位。
- **§15o 分叉复核（p25_recount.js 本会话复跑 exit 0）**：RAW diff=**310** → 按非线性 HGR 映射 `(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+col` 重清实体列后**背景差异=0/8192** → 310 全在 y64-127 实体带 c17-23(玩家 134)+c32-37(右敌 176)、方向 idle 侧有值/D 侧 0x00 计 310 反向 0、c9-15 左人形差异=0 ⇒ **310=进实战首帧 f0 空带 vs f1 已画精灵的帧位伪影（抓帧帧号伪影，跨 run 采集差），非渲染 bug、非左人形**（与 §16y/§16x…及 §15q 起全链判定逐字一致）。
- **P26（p26_compare.js 本会话复跑 exit 0）**：D-move renderHires **0/8192**（df1==f1、df3==f3、df4..df11==f5..f11 全 OK）+ idle 27/28（恒异仍仅 $09C8/$09C9 步进段残值，见 P27）。
- **P27（p27_compare.js 本会话复跑 exit 0）**：D-move **0/8192** + idle **28/28**（$09C8/$09C9 残值 0xD2/0x01 对齐，恒异字段无）。
- **P28（p28_cmp_right3.js 本会话复跑 exit 0）**：[FIXED] **0/8192** firstIdx=-1；[OLD-BUG &0x1F] 104/8192 firstIdx=839（修复必需性复证）；[unclamped] 89/8192。
- **__zp 页字节层审计（zp_page_audit.js 本会话复跑 exit 0）**：页0 数据层建模字段 5/8 逐帧字节对齐（$4E/$E8/$00E9/$ED/$FE）；3 惯性差（$E3 bit7 节拍/$EB 脚本重编码/$EC 键数据底值）与 5 未建模（$EF 流式回显 + $F9/$FB/$FC/$FD 开局常量）为记录性缺口，不参与渲染与分支。
- **README 双翼（复核结论）**：`scan_wing.js` 复跑 **704 候选 exit 0**——f=2262 score=0 首选（ed20 rr28 ll12 **dR8=dL8 sym=0 全对称**、rp0x11 lp0x19 pp0x08、双活无低位）；右帧=玩家居中+左敌 0x19 逼近+右敌 0x11 起手同带夹击已在 origin/main 就位（png 8cc6a215 磁盘==origin/main），**无需再改**。
- **回归门（当前磁盘==origin/main 引擎，本会话实跑全绿）**：`_smoke.js` PASS **hash=a779d9c3**（==历史基线，score=64/kills=64/rounds=6）｜`_flowsim.js` PASS（15 组）｜`_fx.js` PASS｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（bot 27 跑 0 掉命/score==kills）｜`_browsim.js` OK（frame=711 playing，HUD=SCORE 3·LIVES 2·BEST 4）。
- **/tmp**：本会话全部复核脚本只读无写盘、零自建 scratch；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（维持 §16u/16y）**：低位生物贴脸钳位 golden 帧 e2e 执行——捕获设施+就绪配方已在 p29_facehug_1216/README.md（含 §16r 笔误结算 + §16u 预飞），**需用户明确启动指令后另开会话**再做；未建模 ZP 字段维持 §15u 记录。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段）；引擎/证据/README 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md）。

## 17. P29 低位生物贴脸钳位 golden e2e 执行——四种断言全绿结案（2026-12-16 本会话）✅
- **接入**：接 §16z 遗留门控项（"低位生物贴脸钳位 golden 帧 e2e 执行"，§16u 预飞 + §16r 笔误结算已就绪）以新会话执行。用户指令「请继续 Swashbuckler 任务」=启动授权；本会话按 p29 README 操作书第 2-3 步开跑 comparator + 回归门。本会话**零引擎/零测试改动**，仅新增 comparator 并归档。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge）；origin/main 最新 swash HANDOFF=25a1e69 §16z（P29 证据目录 10 件已在 origin）；写域=swashbuckler_js 子树 + HANDOFF-Swashbuckler.md；提交唯一路径=sab_commit.sh。
- **P29 comparator（新建）**：`workshop/evidence/p29_facehug_1216/p29_cmp_facehug.js`（模板=p28_pose_direct_1215/p28_cmp_right3.js 同构；读 game.js + trace_p28_forge.json + golden/，喂 p29 README「JS 对拍重放状态元组」→ renderHires vs golden 逐字节，`node p29_cmp_facehug.js` exit 0）：
  - **[1 FIXED]** renderHires(f10 LCF=0x80 pose=0x21 pos=$0E) vs golden/f0011.p1 → **0/8192** firstIdx=-1（左低位贴脸渲染路径逐像素命中，主证）
  - **[2 IDLE-PAIR]** renderHires(f9 LCF=0x00) vs golden/f0010.p1（=idle e6f65360…）→ **0/8192**（dump 通道忠实 + 全屏背景零漂移，副证）
  - **[3 DELTA-XMATCH]** JS f10-f9 差集（45 字节）≡ golden f0011-f0010 差集（45=45 全等，JS-only=0 / golden-only=0）⇒ 左低位 blit 恰为唯一增量；golden 增量=增 **34** / 删 **0** / 改写 **11**，与 §16u 预飞定性（34/0/11）逐项一致
  - **[4 OLD-BUG &0x1F]** pose 0x21 被 &0x1F 拆成 sheet[0x01] → **129/8192** firstIdx=438（显著失配，证明 sheet[pose] 直查修复必需；与 P28 OLD-BUG 档 104/8192 同法互证）
  - **[5] 诚实口径**：facehug 位 $0E < 左低位上界 $21（$0BFF-$0C08）＝应位有效 ⇒ [未钳位 pos] 在此位是 VACUOUS 空变异（去掉钳位也同结果），**不设伪证档**以免无判别力自证（脚本注释已说明）
  - 输出结语：`PASS  P29 左低位贴脸 golden e2e：FIXED 0/8192 + IDLE 配对 0/8192 + 增量全等 + OLD-BUG 反证成立`
- **列域口径勘正（归档，非结果冲突）**：comparator 诊断行/列用**线性 40B/行反查**之 `yOf(i)`（col=i&39、y=k*64+q*8+t），实测差集列域=[32,33,34,35,38,39]、y∈[y4,y28]；而 §16u README 的「c14-19 × y112-123」用**真实 HGR 非线性行装**的屏幕绝对坐标（行组基址=(y&7)*0x400+((y>>3)&7)*0x80+((y>>6)*0x28)）。同一 45 字节差集的两种表示——命中同一物证，不影响任何结论；FIXED 0/8192 为逐字节主证，不依赖口径。可选后续：README 该条补一行坐标口径注。
- **SHA256SUMS**：p29_facehug_1216/ 10 件→**11 件**（追加 `p29_cmp_facehug.js` sha256=`0df1014c…5cb`），`sha256sum -c` exit 0 全 11 中。
- **回归门（当前磁盘==origin/main 引擎，本会话实跑全绿）**：`_smoke.js` PASS **hash=a779d9c3**（==历史基线，score=64/kills=64/rounds=6）｜`_flowsim.js` PASS（15 组，含低位生物/空转帧/HUD/里程碑）｜`_fx.js` PASS｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（bot 27 跑 0 掉命/score==kills）。零引擎改动 ⇒ 基线不变。
- **/tmp**：本会话零自建 scratch；comparator 只读无写盘；未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **遗留（P29 门控项已闭环，从遗留清单移除）**：低位生物贴脸钳位 golden e2e ✅ **结案**。剩余：①未建模 ZP 字段（$EF 流式回显、$F9/$FB/$FC/$FD 开局常量，§15u 记录，无捕获设施阻塞）；②f7818 已退化（如需复刻需重跑 scan_wing，§15s）；③（可选）p29 README「c14-19×y112-123」与 comparator「[32..39]×[y4,y28]」坐标口径注明。
- **写域**：= p29_facehug_1216/p29_cmp_facehug.js（新增）+ p29_facehug_1216/SHA256SUMS.txt（10→11）+ HANDOFF-Swashbuckler.md（本段）；引擎/测试/其它证据零改动。
- **提交**：sab_commit.sh —— 清单（p29_cmp_facehug.js + SHA256SUMS.txt + 本段 HANDOFF）。

## 18. P30 D-move 过渡帧"双缓冲页"根因修复——JS↔golden 1:1 全量 0/8192 收口（2026-12-16 本会话）✅
- **接入**：接 §17（P29 结案）后新起，用户指令「请继续 Swashbuckler 任务」；本会话把 P26 遗留 D-move 过渡帧"洞"从**根因**修复（非继续 lag-1 对拍口径）。改动=**引擎**：`js/game.js` 的 `renderHires` 实现双缓冲页模型。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；本地 HEAD=680a1c1（P24 既存落后，禁 pull/rebase/reset/stash/merge）；origin/main 最新 swash HANDOFF=7a1fcd1 §17（P29）；写域=swashbuckler_js 子树 + HANDOFF-Swashbuckler.md；提交唯一路径=sab_commit.sh。工作区 `js/game.js` 磁盘 blob **== origin/main（P26-P29 已入库）+ P30 增量**（diff 仅 P30 注释/`hires` 字段/renderHires 双缓冲分支/API 导出，P30 提交是干净单主题）。
- **根因（三路证据咬合，本会话新取证）**：
  1. `probe_blit.ts`（$0A8F 帧界注入 tape，$0A15 读 $08C4、$0A57 读 $EB/$F9、$0A30 列循环口）→ **偶帧→PAGE1(#$20)、奇帧→PAGE2(#$40)** 交替（2701 blit 全被页目标覆盖；f0→20/f1→40/f2→20…）。
  2. `dump_1700.ts`（双页真实 RAM $2000/$4000 各 8192B 落盘 + $1700 指针表）→ f01 PAGE1=`e6f65360`(idle)/PAGE2=`70a14c2e`；**f02 PAGE1=`e6f65360`(idle 原样)/PAGE2=`788eebe7`(pose09 背面！)**；f03 PAGE1=`b42f7ba1`(mov 首显)/PAGE2=`788eebe7`；f04 PAGE1=`b42f7ba1`/PAGE2=`a85f6d67`；f05+ 双页=`a85f6d67`（dump 相对 blit 滞后 1 帧）。
  3. $1700 指针表（ptr8/9/13 全帧 27739/28142/30270 恒稳、头字节同）→ **排除指针别名**（#08 与 #09 不同帧，非"(伪影)"）；过场=页交换时序。
  ⇒ golden 只抓可见 PAGE1 ⇒ 画 PAGE2 的奇数帧对 PAGE1 不可见、PAGE1 保留上一可见内容（idle,idle/mov,mov/stable…）；旧单页渲染把 pose09 画进"可见页"=真机 PAGE2 背面 `788eebe7…`（离任一 golden 最小 **37** 字节）= P30 洞。
- **修复（js/game.js）**：`renderHires` 就地维护 `w.hires={par,p1}`——par 偶→画 PAGE1 并存 h.p1 返回新内容；par 奇→画 PAGE2（不可见）返回上次 PAGE1（stale 重复）；**返回值恒=PAGE1**（golden 口径）。`makeWorld`/`restart` 初始化/重置 `hires`。快照语义（p28/p29 renderState 走新 world 单次调用 par=偶→画 PAGE1）与旧行为逐字节一致（p28/p29 回归 0/8192 证）；顺序语义（每 $0A8F 调一次）得逐帧交替法定 PAGE1 序列 ⇒ JS dfN↔golden fN 变 **1:1 全量**（P26 lag-1 口径收口）。
- **P30 comparator（新建）**：`workshop/evidence/p30_dmove_transient_1216/p30_cmp_pages.js`（`node p30_cmp_pages.js` exit 0）：
  - **[1 DUAL-PAGE]** 真机双页 sha256 pin（dump_1700 落盘 .bin，非 JSON FNV 字段）：PAGE1 f2==golden f2（idle，可见页未变）+ PAGE2 f2==`788eebe7a15b7a86925b3ffdced8c30925d7dce16a59e7722cf398246f736607`（背面）+ PAGE1 f3==golden f3（mov）→ 全 OK。
  - **[2 FIXED-1:1]** 修复后 **df01..df11 ↔ f01..f11 逐帧 0/8192（全量，含 f2/f4 stale 重复帧）** + 全 sha6 命中——主证（P26 的"dfN↔fN 除错帧外"lag-1 口径收口为无例外全量）。
  - **[3 OLD-BUG]** 旧单页模型（每帧重置 w.hires 直画）**df2 输出==真机 PAGE2 f2（`788eebe7…` 字节级）**，离任一 golden 最小 **37** 字节（复现 P30 洞）；legacy df4 已提前印 stable `a85f6d67`（lag-1 症状=旧模型一帧超前，正是 P26 需 lag-1 的原因）→ 全 OK。
- **SHA256SUMS**：p30_dmove_transient_1216/ 5 件（capture_dm.ts + dump_1700.ts + probe_blit.ts + p30_cmp_pages.js + README.md），`sha256sum -c` exit 0 全 5 中。
- **回归门（当前磁盘==origin/main 引擎 + P30，本会话实跑全绿）**：`_smoke.js` PASS **hash=a779d9c3**（==历史基线；play 路径不用 renderHires，证明双缓冲零副作用）｜`_flowsim.js` PASS｜`_fx.js` PASS｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（27 跑 0 掉命）｜`zp_page_audit.js` PASS｜`p28_cmp_right3.js` PASS（FIXED 0/8192，snapshot 语义不受影响）｜`p29_cmp_facehug.js` PASS（FIXED 0/8192 + IDLE 配对 + 增量全等）。
- **/tmp**：本会话取证物 `/tmp/p30_1700.p1/p2_fN.bin`、`/tmp/p30_blit.json`、`/tmp/p30_dm.json(+.bin)`、`/tmp/swash_d_tape.json`（tape=`["D","",…]` 20 帧）；sha256 已钉在 comparator/README（.bin 不入库）。未触碰他人运行物（/tmp/swash/、/tmp/sabwt.*、/tmp/golden_*）。
- **遗留（从 P29 清单接手）**：①未建模 ZP 字段（$EF 等，§15u）；②f7818 已退化（§15s）；③p29 README 坐标口径注明（可选）。P30 无新增遗留。
- **写域**：= js/game.js（P30 双缓冲）+ p30_dmove_transient_1216/ 5 件 + HANDOFF-Swashbuckler.md（本段）；测试/其它证据/`gen/sprites.gen.js`/apple2-golden 零改动。
- **提交**：sab_commit.sh —— 清单（js/game.js + p30 目录 5 件 + 本段 HANDOFF）。

## 19. P31 __zp 五未建模字节写源定位：$EF 零读证明 + blit 工作寄存器定性收口 §15u 遗留①（2026-12-16 本会话）✅
- **接入**：接 §18（P30 双缓冲 1:1 全量 0/8192 结案）后新起，用户指令「请继续 Swashbuckler 任务」；目标=把 §15u 遗留①登记的 5 个"未建模"ZP 字段（`$EF` 流式回显、`$F9/$FB/$FC/$FD` 开局常量）从**记录性缺口**升级为"**写源已定位 + 定性 blit 工作寄存器、零渲染/分支影响**"的实证结论。本 P 不伪造建模字段（JS renderHires 无逐 blit 循环，硬建模 `$EF` 需重写 blit 语义且无像素收益）；完成账本收口、诚实归档盘面证据链。
- **新证据目录**：`workshop/evidence/p31_zp_write_sites_1216/`（README.md + p31_zp_writes.js + SHA256SUMS.txt）。
- **盘址→运行时映射**：`运行时地址 = 盘偏移 − 0x2800`；独立锚点 `$0B00` wave 例程字节串 `08 8D D3 08 8D E9 00 8D CD 09` @盘 0x3300 逐一命中（p31_zp_writes.js [1] 硬断言）。源盘 sha256=852198e4…（= archive crack.dsk，与 /tmp/swashld 只读副本 byte-identical）。
- **写源/读点清单（脚本 [2][3] 逐字节重放）**：
  - `$EF`：全盘**唯一**真写 = `$0A8F STA $EF`（帧循环入口，A=正在 blit 的姿态字节）；**全盘 LDA/CMP/LDX $EF 均 0 命中**；疑似 `STY $EF`@rt$4A3B、`CMP $EF,X`@rt$562D/rt$11653 全部落在 HGR/密集数据区（D5AA 图元标记佐证；$11653 超 16bit 地址空间=镜像尾部散数据，物理上不可能是运行指令）⇒ **$EF 是纯姿态回显，程序代码零读**。
  - `$F9`：**10 个写点**——$0A7F（步进落回 F9−=FA）、$0C0E（$ED 玩家位）、$1803/$1816/$1829/$183C/$184F（LDA $08D0..$08D4 当前 actor X）、$217D（列回绕 #00）、$21AC（#0E）、$2256（#22）。
  - `$FA`：**无直接写点**（全盘 0 命中）⇒ 唯一源 = $0A74 行窗表复制（$FA=表[0]）。
  - `$FB`：无直接写点，唯一源 $0A74（表[1]）；消费点 $0A2B LDA $FB→$0A2D STA $08C3（宽度计数器）。
  - `$FC`：$0A74（表[2]）+ $2183（列回绕跨行 +8）+ $21B0/$225A（开局 #$A0）；消费点 $0A13 LDY $FC（行起点）。
  - `$FD`：$0A74（表[3]）+ $2125/$244B（AD C #$08; ADC $FC → FD=FC+8 行窗末）；消费点 $0A4A CPY $FD（行终点）。
  - 全部读点落在同一 blit 管线 $0A08-$0A88（脚本 [3] 逐字节断言）。
- **行窗常量表**：`[00 08 40 58]` @rt $8410（盘 0xAC10）= golden f1+ [FA,FB,FC,FD] 全片；盘面 $6C5B（加载后运行时表位）全 0 ⇒ 表实例运行时初始化，磁盘静态形态在 $8410。
- **golden 24 帧值表（脚本 [4] 硬断言）**：EF idle=`00 86 80 80 80 80 80 86 86 80 80 80` dv=`00 86 09 0D 08 80…86 86`；F9=`23 09×11`；FA=`00×12`；FB=`00 08×11`；FC=`A0 40×11`；FD=`A8 58×11`。`$EF` dv f02/f03/f04 的 09/0D/08 恰为 §15r 已知 $E8 D-move 过渡姿态字节——“姿态回显”语义严吻合。
- **对既往记录的勘正（写进 README §7，勿再引用旧值）**：①§15u/交接摘要误记 idle $EF f10=0x86 → 实测 **0x80**（0x86 集实际 = idle {f01,f07,f08}）；②$F9 写源不止 4 处（共 10 处）；③$FC 补 $2183/$21B0/$225A、$FD 补 $2125/$244B；④交接摘"$1653/$562D CMP $EF,X 未深入"→ 全盘 LDA/CMP/LDX $EF=0，两处 CMP 均为数据误报。
- **影响分析**：五字段均为 **blit 管线工作寄存器**（列/行步进/宽度/行起/行末 + 姿态回显），每次 blit 被消耗/重写，非持久游戏状态；像素输出完全由 actor 状态 + 页目标决定，JS renderHires 直接由 actor 状态算 blit 几何 ⇒ 零建模缺口残留影响。
- **回归门（当前磁盘 = origin/main 引擎 + P30，本会话实跑全绿）**：`p31_zp_writes.js` PASS｜`zp_page_audit.js` PASS（C 节措辞升级为指向 P31，输出逻辑不变）｜`p28_cmp_right3.js` PASS（FIXED 0/8192）｜`p29_cmp_facehug.js` PASS｜`p30_cmp_pages.js` PASS（1:1 全量）｜`_smoke.js` hash=**a779d9c3**（引擎零改动，基线不变）｜`_flowsim.js`/`_fx.js`/`_tone.js`（bursts=[5,2]）/`_bot.js` 全 PASS。
- **遗留**：§15u 遗留①（未建模 ZP 5 字节）**收口**为本 P 实证结论；open 项维持——②f7818 已退化（§15s，不归案）、③p29 README 坐标口径注明（可选，未并入本 P 以免扩大面）。
- **写域/提交**：新增 `p31_zp_write_sites_1216/` 3 件 + 扩展 `p25_renderhires_1215/zp_page_audit.js` + HANDOFF-Swashbuckler.md（本段）。**引擎/测试/其它证据零改动**。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径。

## 20. P32 p29 坐标口径注记收口：comparator 改经 hiresOff 逆映射打印+断言屏幕坐标 c14-19×y112-123（2026-12-16 本会话）✅
- **接入**：接 §19（P31 收口）后继续；目标=闭合 §17/§18/§19 遗留③"p29 README 与 comparator 坐标口径注明（可选）"。本 P 仅动 p29 证据目录 + HANDOFF，**引擎/测试/其它证据零改动**。
- **发现（本会话新取证）**：comparator `p29_cmp_facehug.js` 早期 [3] 打印 `差集列域=[32,33,34,35,38,39]  y 范围=[y4,y28]`，该组数字是对 **8192B 线性文件偏移**的直接位分解（`i&39`、`(i>>6)&7`…），而 Apple II HGR 页内存布局 `hiresOff(y,c)=(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28+c`（js/game.js:1048）的 0x400/0x80/0x28 步长**非 2 的幂** ⇒ 该位分解**不等于**屏幕坐标，属历史欠标注（§16u/README 的 c/y 才是屏幕坐标）。全枚举反查表（0..191×0..39×hiresOff）逐字节验证：45 个差集字节全部落在**屏幕列 14-19 × 行 112-123**（反解唯一、0 碰撞）——与 §16u/README 完全一致，无实测矛盾，纯口径标注问题。
- **修改（comparator）**：新增 `INV` 逆映射反查表 + `screenSet()`，[3] 增打印 `★屏幕坐标(经 hiresOff 逆映射)` 并**硬断言** `== c14-19 × y112-123`（新增 1 档 ok()）；原"文件偏移分解"保留但显式标注"非坐标"。其余 4 档断言（FIXED 0/8192 / IDLE 配对 / 增量全等 / OLD-BUG>50）原样保留。
- **修改（README）**：新增 `## 坐标口径注记` 一节（P32，闭合遗留③），说明 §16u 坐标=屏幕坐标、旧 comparator 数字=文件偏移位分解非坐标、修正方式与校验命令。
- **SHA256SUMS**：p29 目录 11 件重算（forge×3 + trace + golden×6 + comparator）——仅 `p29_cmp_facehug.js` 哈希变更（0df1014c→a8e28524），其余全部与入库值一致，`sha256sum -c` exit 0 全 11 中。
- **回归门（本会话实跑）**：`p29_cmp_facehug.js` PASS（新断言 + 原 4 档全绿）｜`p31_zp_writes.js` PASS｜`zp_page_audit.js` PASS｜`p28_cmp_right3.js` PASS（FIXED 0/8192）｜`p30_cmp_pages.js` PASS（1:1 全量）｜`_smoke.js` hash=**a779d9c3** 不变｜`_flowsim.js`/`_fx.js`/`_tone.js`(bursts=[5,2])/`_bot.js` 全 PASS。
- **p26_compare.js 说明（非 P32 回归，勿误据）**：p26_compare.js 是 P26 时代的 **lag-1 口径** 对拍脚本（`df4..11↔f5..f11`）；P30 根因修复后其 `df4↔f5=33/8192` 断言按 lag-1 预期**必然失败**——P30 已用 `p30_cmp_pages.js`（1:1 口径 dfN↔fN 全量 0/8192）取代其为权威门。本文件自 P30 起就是"既有历史脚本被超车"状态（本会话未改它，blob 与 origin/main 逐字节一致）。为免后人误当回归，特此注明：**p26_compare.js 的 lag-1 分支断言属 P30 前的口径，不再作为当前回归门**；D-move 权威门 = p30_cmp_pages.js。
- **写域/提交**：p29_facehug_1216/（comparator + README + SHA256SUMS）+ HANDOFF-Swashbuckler.md（本段）。引擎/测试/其它证据零改动。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径。

## 21. P33 p26/p27 lag-1 口径收口：D-move 断言改 1:1 + ZP_MAP 笔误回填 + p31 README 勘正（2026-12-16 本会话）✅
- **接入**：接 §20（P32 收口）后继续；目标=处理 §20 末注明的遗留项——**p26_compare.js 仍是仓库里会 FAIL（df4↔f5=33）的 lag-1 历史脚本**，且排查发现 p27_compare.js 也内嵌同样的 lag-1 D-move 断言表。本 P 为**低风险收尾**：把两脚本更新到 P30 后的 1:1 口径，使 `node p26_compare.js` / `node p27_compare.js` 在 P30 引擎下稳定 PASS；**引擎/测试/其它证据零改动**。
- **本次改动清单**：
  1. `p25_renderhires_1215/p26_compare.js`：①D-move 断言表 lag-1（df[1,3,4..10]↔f[1,3,5..11]）→ **1:1 全量（df1..df11↔f1..f11）**，含 df2/f4 stale 重复帧逐帧命中；②**ZP_MAP 笔误回填**：golden `$09d0` 原映射 JS `$09C9`（P26 时代笔误）→ `$09D0`，idle 对齐由 26/28 → **28/28**（与 p27 修正一致，P27 已把开局真值入 makeWorld）；③头部加 P33 更新注记（P30 双缓冲根因取代"抓帧伪影"旧解释、D-move 权威门 = p30_cmp_pages.js、本脚本为同 1:1 口径第二重验证）。
  2. `p27_c8c9_residue_1215/p27_compare.js`：D-move 断言同样 lag-1 → **1:1 全量**（该脚本 P27 主贡献的 idle 28/28 段本就不动）；头部加 P33 注记。
  3. `p31_zp_write_sites_1216/README.md`：§6 门表里 `p26_compare.js PASS` 一条**勘正**——P31 回归门实未跑此脚本（HANDOFF §19 门表不含它），原记录系 P30 前 lag-1 旧口径转抄；P33 实测 **PASS**（D-move 1:1 0/8192 + idle 28/28）。随之 p31 目录 `SHA256SUMS.txt` 重算（README.md 哈希 6bb1f074→**923193e3**；p31_zp_writes.js 未动哈希不变），`sha256sum -c` exit 0 全 2 中。
- **实测结果（P33 后）**：`p26_compare.js` exit 0：df1..df11↔f1..f11 **0/8192**（含 df2/f4 stale）+ 3 稳定帧 0/8192 + idle **28/28** 无恒异字段；`p27_compare.js` exit 0：D-move 1:1 0/8192 + idle 28/28（$09C8/$09C9 残值对齐达成）。
- **回归门（本会话实跑全绿）**：`p26_compare.js` PASS（新 1:1 口径）｜`p27_compare.js` PASS｜`p31_zp_writes.js` PASS｜`zp_page_audit.js` PASS｜`p28_cmp_right3.js` PASS（FIXED 0/8192）｜`p29_cmp_facehug.js` PASS｜`p30_cmp_pages.js` PASS（1:1 全量）｜`_smoke.js` hash=**a779d9c3** 不变｜`_flowsim.js`/`_fx.js`/`_tone.js`（bursts=[5,2]）/`_bot.js` 全 PASS。引擎零改动 ⇒ 基线不变。
- **状态说明**：§20 末"p26_compare.js 为既存 lag-1 历史脚本、勿误当回归"的警告在 P33 落地后自然解除——该文件已是 1:1 口径且 PASS；D-move 权威门仍为 `p30_cmp_pages.js`（真机双页 pin + 1:1 全量 + 旧模型反证，p26 为同口径第二重验证，无取代关系）。
- **写域/提交**：p25_renderhires_1215/p26_compare.js + p27_c8c9_residue_1215/p27_compare.js + p31_zp_write_sites_1216/（README.md + SHA256SUMS.txt）+ HANDOFF-Swashbuckler.md（本段）。**引擎/测试/其它证据/golden 零改动**。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径。

## 22. 新会话独立复核（P33 后）：写域 152 件 FULL-SYNC + 七证据门全绿 + §3 外网再探仍封锁（apple2.org 定性为纯硬件图站）——引擎零改动，无待办（2026-12-16 本会话）✅
- **接入（新起不 resume）**：接 §21（P33 已推送 4c9e8bb）后新起。任务书=「请继续 Swashbuckler 任务」+「不要挤压 patch，及时 push 远端 github，commit 加 Swashbuckler 前缀」。先读 HANDOFF-Swashbuckler.md + git status 再继续；P33 后账本无遗留、无可推进离线项 ⇒ 本段为**纯只读复核 + 复核结果入库**：零引擎/零测试/零证据改动，只追加本 HANDOFF 段。
- **自证**：pwd=/home/ft/wzong/workspace/retro-rewind；本地 HEAD=`680a1c1`（P24 既存落后，禁 pull/rebase/reset/stash/merge）；`git fetch origin` 后 origin/main tip=`4c9e8bb`（P33，最新 swash 提交），其下为他人活跃的 Sabotage 88313a6/634abf7（不触碰）；写域限 swashbuckler_js 子树 + README.md + docs/games/swashbuckler.png + HANDOFF-Swashbuckler.md；提交唯一路径=sab_commit.sh（本段）。
- **写域核对（FULL-SYNC，本会话 py3 逐件 git hash-object 对拍）**：上述写域共 **152 件磁盘 blob==origin/main（0 失配、0 缺失）**——含 P25–P33 全部证据目录/golden/gen；工作区那些 `M/??`（index.html、game.js、_flowsim.js、home_shot.js、gen/hires_bg.gen.js、evidence p25–p31 目录等）均系**本地 HEAD 落后于 origin/main 的表象**，逐件与 origin/main blob 全等（本地 HEAD=P24 时点文件提交前，属既存状态）。docs/games/swashbuckler.png 磁盘 sha256=`8cc6a215c2345ba42cf9aef8807a97c97aeec909690f115272db16ee4129d50b`（568×192，右帧=双翼 f2262）不变。
- **回归门（本会话实跑全绿）**：`_smoke.js` PASS hash=**a779d9c3**（=历史基线）｜`_flowsim.js` PASS（15 组）｜`_fx.js` PASS｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（27 跑 0 掉命）｜`zp_page_audit.js` PASS｜`p28_cmp_right3.js` PASS（FIXED 0/8192 + OLD-BUG 104/8192 反证）｜`p29_cmp_facehug.js` PASS（FIXED 0/8192 + IDLE 配对 + 增量全等 + OLD-BUG）｜`p30_cmp_pages.js` PASS（真机双页 pin + 1:1 全量 0/8192 + 旧模型 37 字节洞反证）｜`p31_zp_writes.js` PASS｜`p26_compare.js` PASS（D-move 1:1 0/8192 + idle 28/28）｜`p27_compare.js` PASS（D-move 1:1 0/8192 + idle 28/28）。SHA256SUMS 抽查 `sha256sum -c` exit 0（p29 11 件 / p30 5 件 / p31 2 件全中）；p25–p28 目录无 SHA256SUMS 属既存（非 P33 引入）。P33 后扫 p26/p27/p31 全目录**零 lag-1/df4↔f5/33/8192 残留字面** ⇒ 口径收口无死角。D-move 权威门仍 = p30_cmp_pages.js（1:1 全量）。
- **§3 外网溯源再探（2026-12-16 03:20 UTC 实测，结论维持"本环境不可完成"）**：`archive.org` 直连 + `/advancedsearch.php?...output=json` → 均 **000（TCP 超时，80/443 不通）**；IFCC `intelligentcomputerscienceclub.com`（search.php?q=swash 及首页）→ **000**；`html.duckduckgo.com/html/?q="SAMARIS"+apple+ii` → **000**；`r.jina.ai/https://archive.org/` → **000**；**apple2.org → 200 可达**，但本会话进一步**定性**：站内一切路径（/software.html、/games.html、/downloads.html、/software/）一律 302 → 首页，首页自述"over 500 images of Apple ][ Hardware"、无任何软件/游戏目录/搜索 ⇒ §3 TODO#3 的 apple2.org 线索从"无 wiki"**升级为"纯硬件图站、无软件条目"铁定死路**；planetemu/github 可达但既往已探明无 Apple II swashbuckler 条目。 ⇒ §3 五条待办全部仍须**有外网的会话**执行，本环境不可推进（阻塞项维持）。
- **账本**：P33 结案后**无新增遗留、无未提交写域内容**；§15u 未建模 ZP（已 P31 实证收口为 blit 工作寄存器）、§15s f7818 退化（不归案）均维持原判。可玩原型功能齐备、证据链结案、引擎==origin/main 冻结基线（hash a779d9c3 不变）。
- **/tmp**：本会话所有复核脚本只读无写盘、零自建 scratch（仅 /tmp/a2_root.html、/tmp/a2sub.html、/tmp/a2_soft.html 三个只读探针页面，不入库、不触碰他人运行物 /tmp/swash/、/tmp/sabwt.*、/tmp/golden_*、apple2-golden 共享进程等）。
- **写域**：仅 ./HANDOFF-Swashbuckler.md（本段 §22）；引擎/测试/证据/README/analysis 零改动。
- **提交**：sab_commit.sh —— 本段（HANDOFF-Swashbuckler.md），消息带 `Swashbuckler` 前缀，push origin HEAD:main（若被拒=远端 tip 换人，重跑即可）。

## 23. §3 外源记录勘定：ANALYSIS.md 补 2026-12-16 再探证据块 + 待办 #3 剔除 apple2.org（纯硬件图站死路）（2026-12-16 本会话）✅
- **接入**：目标回合续 §22（复核入库）之后；核心目标 "Swashbuckler JS" 的剩余目标对齐项=§3 外部溯源（本次环境实测仍封锁，见 §22/§23）。本 P 为**纯文档勘定**：把 2026-12-16 的再探实测落进 ANALYSIS.md §3 权威记录，供未来有外网会话直接采用，避免空耗。
- **改动（docs/ANALYSIS.md §3）**：①新增「2026-12-16 复核」证据块（04:40 UTC：archive.org 直连+advancedsearch→000；IFCC 首页+search.php?q=swash→000；DDG 直查+r.jina.ai 代理→000；apple2.org→200 但站内一切路径 302→首页、"over 500 images of Apple ][ Hardware"纯硬件图站无软件目录）；②待办 #3 由「apple2.org 论坛/apple2.net/8bitlogiches」勘定为「apple2.net/8bitlogiches（apple2.org 已定性死路剔除）」——12-03 旧表保留不作废，以再探块叠层记录。其余待办 #1/#2/#4/#5 原样。
- **写域/回归**：仅 docs/ANALYSIS.md（§3）+ 本 HANDOFF 段；**引擎/测试/证据零改动**（回归门维持 §22 全绿口径，hash a779d9c3 不变）。
- **提交**：sab_commit.sh —— 清单（docs/ANALYSIS.md + HANDOFF-Swashbuckler.md），消息带 `Swashbuckler` 前缀，push origin HEAD:main。

## 24. P34 盘系溯源收口：Asimov 镜像命中 6 变体+源盘——母盘/破解盘/.po 钉到具名归档、原始 .nib 可得、clean-rip 引导候选（2026-12-16 本会话）✅
- **接入**：目标回合续 §23（文档勘定）之后；本 P 目标=§3 外部溯源在 **provenance（盘系身份）部分收口**。突破点：旧 §3 表从未纳入 `mirrors.apple2.org.za`（Asimov 全量镜像），本会话实测可达并一次性命中全部变体。**引擎零改动（hash a779d9c3 不变）**。
- **发现路径**：对本批"新增"归档端点 7s 超时探活 → `https://mirrors.apple2.org.za/`=200（20KB，含 `ftp.apple.asimov.net/` 与 `Collection_4am/`）；导航 `…/ftp.apple.asimov.net/images/games/action/`（537KB 列表页）→ 命中 **6 份 Swashbuckler 变体 + 源盘**。旧 §3 结论"本环境不可完成外部溯源"在盘系身份部分收口。
- **变体清单与身份钉值**（URL 前缀 `https://mirrors.apple2.org.za/ftp.apple.asimov.net/images/games/action/`；sha256 前 12，磁盘本体均 `/tmp/a2fetch/` 只读保留、不入库）：
  - `swashbuckler.dsk` = **8f75b435a986** → **== 本仓库母盘 `workshop/Swashbuckler.dsk`**（IMAGES.md `8F75B435…` 全等；亦 = 归档 `(1982)(Datamost).do`）；
  - `Swashbuckler (4am crack).zip`→`.dsk` = **852198e466ab** → **== `/tmp/swashld/Swashbuckler_crack.dsk` byte-identical（cmp 实测）**；包内 4am 读取文件给全元数据（见下）；
  - `swashbuckler.po` = **d4757ec76086** → **== 本仓库 `Swashbuckler.po` == `[m instructions Sledge Hammer].do`**（呼应 §3 关键词 "SMASHING SLEDGEHAMMER"）；
  - `Swashbuckler.nib` = **b3f3750b4640**（232,960B）→ **原始 nibble 盘——§3 待办 #5 达成**；
  - `Swashbuckler (clean rip from original disk).dsk` = **c5e145fdf036** → 与母盘仅差 472B（见亲缘表）；
  - `swashbuckler+.dsk` = **90912822485b**、`SWASHBUCKLER SOURCE PANASONIC.DSK` = **82dd146c67be**（系统区重排，T17/S00 头 `0xc4` 非标准 VTOC）。
- **4am 读取文件铁证**（zip 内 `.txt`，2018-10-06 Passport 自动破解）：**Swashbuckler, 1982, Datamost, 作者 Paul Stephenson, Apple ][+ 及更新, 介质 5.25″ 单面, DOS 3.3, 卷 DISK VOLUME 254**；Passport "未打任何补丁"，保护=自定 RWTS/系统区且"可读无保护盘" → 与旧结论吻合（无标准 DOS boot、目录 bit7 剥/碎片左移、T13/T25 重复）。
- **盘系亲缘（逐字节 143,360B 全量 diff）**：master↔clean=**472B**（T00=255/T01=16/T02=10/T03=1/T17=108/T18=82，全在引导/VTOC 目录/加载器文本，**游戏数据轨 T04–16、T19–35 逐字节同**）⇒ "clean rip"=同一游戏数据+被修补的 DOS 系统区；master↔crack=**518B**；clean↔crack=**169B**（三者同一次物理转储后代）；master↔plus=**109733B(~77%)**、master↔po=**79181B(~55%)** 为远亲。六 `.dsk` T00/S00 前 24B 全等 `01a527c909d018a52b4a4a4a4a09c0853fa95c853e18adfe`（`LDA $27;CMP #$09` 自定引导，非标准 DOS boot）；T17/S00 头 `04 11 0f 03`（source 版 `c4`）。
- **旧待办状态（ANALYSIS.md §3）**：#5（原始 .nib/.dsk）**达成**；#1/#3/#4（IFCC/apple2.net/8bitlogiches/关键词）**被替代**（provenance 由 Asimov + 4am 记录直接给出）；#2（archive.org）仍封锁但对 provenance **非必需**。
- **路由 (c) 含义**：`.nib` 与 `(clean rip).dsk` 现为 Apple II 仿真挂载候选（P8 动态取证栈 apple2js）；若可引导即产出真机 golden 帧、铺字节级对拍。**本环境未做 boot 评估**（另会话/新大块），此处只钉"材料可及+精确 URL/哈希"。这是提交后最高价值下一步。
- **证据包**：新增 `workshop/evidence/p34_provenance_1216/`（`p34_provenance.js` 复跑 PASS、`README.md`、`SHA256SUMS.txt`）；脚本断言=盘 sha256 钉值 7 份 + 引导/VTOC 头全 5 盘 + diff 亲缘 6 档（含 master↔clean 逐轨分布断言）（详见 README）。
- **回归门（本会话实跑全绿，零引擎改动）**：`_smoke.js` hash=**a779d9c3** 不变；`p34_provenance.js /tmp/a2fetch` exit 0 PASS；`_flowsim.js`/`_fx.js`/`_tone.js`/`_bot.js` 维持 §22/§23 口径（P33 后一直全绿，本 P 未触碰引擎）。
- **写域/提交**：新增 `workshop/evidence/p34_provenance_1216/`（3 件）+ `docs/ANALYSIS.md`（§3「2026-12-16 溯源突破」块，已写入）+ 本 HANDOFF 段。**引擎/测试/其它证据/golden 零改动**；磁盘镜像不入库（版权卫生，只存哈希/URL/统计；`/tmp/a2fetch/` 保留，README 含重拉命令）。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径，及时 push。

## 25. P35 路由 (c) boot 评估达成：clean-rip(do)+原始 nib(nib) 皆引导进实战且逐帧 0/8192 复现破解盘 golden（2026-12-16 本会话）✅
- **接入**：续 §24 提交后的最高价值下一步（§24 末句"这是提交后最高价值下一步"）。本 P = **路由 (c) boot 评估完成并达成**，把 ANALYSIS.md §3 路由 (c) 从"材料可及 + 未评估"推进到 **"可引导 + golden oracle 独立复现"**。**引擎零改动（hash a779d9c3 不变）**；apple2-golden 全程只读。
- **栈验证**：`implementations/js/machines/apple2-golden/setup_golden.sh` 已装好（vendor=apple2js+cpu6502、esbuild、shim），`build-run.js` 从仓库直接跑 —— 本会话**离线**跑通，无外网依赖。
- **🅐 关键发现：相位伪影（非盘差异）**：crack 盘停驻 `parkTo(0x1b49)` 成功；clean-rip/nib 也到同一段 `$1B49 BIT $C000 / $1B4C BPL` "PRESS ANY KEY" 等待循环（游戏数据轨与破解盘逐字节同，P34），但**引导相位偏 4 cycles**——粗步进 100% 采样落 `$1B4C` ⇒ 旧 `swash_record.ts` 的 `parkTo(0x1b49)` 必判超时。细粒度 6cy/step 实测两盘都在自旋、`$1B30-$1B60` 内存逐字节同 ⇒ 纯 harness 口径，不是盘差异。
- **🅑 引导+抓帧**：新 harness `p35_boot_capture.ts` 双相位停驻（fast `run(5M)` 预停车 → `waitGameplay` onI 双址 `$1B49/$1B4C` 判断）：clean-rip（fmt=do）与 nib（fmt=nib）均 fast-park 6 chunks → gameplay found → 14 帧全出。
- **🅒 逐字节复现铁证**：D-move 带（`["D","",…]` 第 0 帧 D，P30 口径）→ clean-rip 与 nib **均 12/12 帧 0/8192** == 已入库 `p25_renderhires_1215/golden/dv_hires_f00..11.bin`；clean==nib 全 12 帧互等。帧 sha256 序列与 P30 文档全一致：`f00=70a14c2e…` → `f01/f02=e6f65360…`(idle) → `f03/f04=b42f7ba1…`(D 移动首显+stale) → `f05+=a85f6d67…`(stable)。
- **🅓 idle 带复核**：nib/cleanrip 全空带抓 `f0=70a14c2e…`、`f1/f2=e6f65360…` 与破解盘 golden（dv_hires_f00..02）及 `p25_bgcross hr.hires_f0/f1` 0/8192。
- **🅔 nib 挂载方式实证（新能力）**：apple2js DiskII `setBinary(1,"swash","nib",ArrayBuffer)` 直解 232,960B 原始 nibble（`createDisk('nib')`），**无需再做 nibblization**——「原始盘盲 boot」首次实证（P8 记录里 /tmp 时期 nibblization 曾疑非标准）。`userver.ts` 只支持 'do'，nib 分支在 p35 harness 内复刻其装配（含 hiresHash）实现。
- **证据包（新增 `workshop/evidence/p35_boot_eval_1216/`，已建）**：`p35_boot_capture.ts`（sha256 `897c6f20…`）/ `README.md`（`aacff4d1…`，判定清单+复现命令+相位伪影说明+P34 关系）/ `SHA256SUMS.txt`。已验证：从仓库 cd 到该目录，三条复现命令均 PASS（do/nib D-move 12 帧 0/8192 + nib idle 0/8192）。
- **回归门（本会话实跑全绿，零引擎改动）**：`_smoke.js` hash=**a779d9c3** 不变；`p34_provenance.js /tmp/a2fetch` exit 0 PASS；`p35_boot_capture.ts` do/nib/idle 三跑全 PASS；其余测试门（flowsim/fx/tone/bot）维持 §22–§24 口径（本 P 未触碰引擎）。
- **写域/提交**：新增 `workshop/evidence/p35_boot_eval_1216/`（3 件）+ `docs/ANALYSIS.md`（§3 路由 (c) P35 勘正叠层块）+ 本 HANDOFF 段。**引擎/测试/其它证据/golden 零改动**；磁盘镜像不入库（`/tmp/a2fetch/` 保留 + README 含重拉命令）；apple2-golden 只读未改。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径（本次远端 tip 已前进到 c34b539/Sabotage，sab_commit 自动基于新 origin/main 建 worktree），及时 push。
- **提交后研判**：boot 评估完成 ⇒ 路由 (c) golden oracle 已可独立复现。后续候选价值排序：①字节级对拍新工作流已由既有 p26_compare/p30_cmp_pages.js 承接（P30/P33 后全绿，无需新引擎）；②目标线程 `01a27c89-abe1-7a72-b662-e4eb4ad1a5f0`（active，无预算）P34+P35 已是实质收口——可考虑后续按 completion/blocked audit 规则评估定目标终态；③若用户提新功能需求才动引擎（当前冻结 a779d9c3）。

## 26. P36 README 勘正：游戏子 README 前页叠层改为"语义重建 + 字节级 golden 对拍"双路线（2026-12-16 本会话）✅
- **接入**：续 §25（P35 boot 评估）提交后。§25 研判②提到目标线程 P34+P35 已是实质收口；完成审计时发现**唯一剩余的可验证交付物缺口＝游戏子 README 前页陈述陈旧**：其仍断言 2026-12-03 口径"不做字节级复刻 / 无 boot / 无 golden oracle / AppleWin-MAME 挂载必失败"，而 P25–P35 已把字节级对拍、盘系溯源、原始盘引导复现全部落地 —— 读者看 README 会得到与库内证据相反的项目定位。本 P 按 §22/§23 的**叠层手法**勘正（保留旧结论作历史、上新勘正块），纯文档，**引擎/测试/证据零改动（hash a779d9c3 不变）**。
- **改动（仅 `implementations/js/games/swashbuckler_js/README.md`）**：
  ① 标题/定位段：`语义重建` → **`语义重建 + 字节级 golden 对拍`**（1982 Datamost 已在属主资料来源 P34/4am 记录确认，补标题年份与出版者）；定位句改为"证据驱动玩法重建为主轴 + 随 P30/P33/P34/P35 推进到字节级 golden 对拍收口，双路线共存、库内均可复现"。
  ② 新增 `## 2026-12-16 勘正` 块（叠层在旧"为什么不是字节级复刻"之上）：列 P12/P22–P30 对拍 0/8192（p30_cmp_pages.js 权威门）、P34 溯源（6 变体+源盘、原始 .nib 可得、clean-rip 数据轨同）、P35 boot 评估（nib/clean-rip 双引导、12 帧 0/8192、golden oracle 独立复现）；并给权威证据索引（workshop/evidence/p25…p35）。
  ③ 旧"为什么不是字节级复刻"节保留但重命名为"（2026-12-03 早期结论，部分被上方勘正推翻；保留历史）"，并加一句勘正指针。
  ④ 方法论末句"若日后换网找到明文原盘…则升级为对拍管线"→ 划掉并标注 **2026-12-16 已达成**（P34/P35）。
  ⑤ 状态表：smoke 基线 `b9780fa8`（P12 口径）→ `a779d9c3`（P26 起引擎冻结钉稳）；补一条 `[x] 字节级 golden 对拍收口（2026-12-15/16 P22–P35）`；bot 条目末尾旧基线注记为"当时口径（2026-12-11）"，指明现行基线 a779d9c3（避免读者误读旧哈希为当前值）。
- **只读核对（未改）**：根 `README.md` 与 `docs/games/swashbuckler.png` 仍与 origin/main 同 blob（根 README 归属其它游戏共享、不在本支写域，未动）；`docs/ANALYSIS.md §3` 已在 P35 勘正，无需再动。
- **回归门（本会话实跑全绿，零引擎改动）**：`_smoke.js` hash=**a779d9c3**；`_flowsim.js`/`_fx.js`/`_tone.js`(5×2)/`_bot.js`(27 runs 0 掉命) 全 PASS；README 纯文档无测试依赖。
- **写域/提交**：仅 `implementations/js/games/swashbuckler_js/README.md` + 本 HANDOFF 段。**引擎/测试/证据/golden 零改动**；提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径（push 前 fetch，若被拒重跑），及时 push。
- **完成审计小结（本会话）**：目标线程 P34+P35（P36 文档勘正）后，库内全部明确交付物（可玩原型 / golden 对拍 0/8192 / 溯源 / boot 评估 / README 前页陈述）均已与权威证据一致、全部可复现。剩余仅"若用户要新功能才动引擎（冻结 a779d9c3）"或纯粹追加复核回合。

## 27. P36b ANALYSIS §4 路由 (c) 叠层勘正：圆 §4 旧句"沙箱网络无法确认明文版存在"被 P34/P35 推翻（2026-12-16 本会话）✅
- **接入**：续 §26（P36 README 勘正，已 push `8112049`）。P36 提交后完成审计复核 `docs/ANALYSIS.md §4` 又发现一处**同类旧口径**：
  §4 路由 (c) 仍写"当前沙箱网络无法确认明文版存在（§3）"——该历史前提已被 P34（Asimov 命中变体＋源盘）与 P35（nib/clean-rip 引导＋0/8192 复现）推翻，若不叠层勘正，读者看 §4 会得到与 §3 已勘正结论相反的印象。
- **改动（仅 `implementations/js/games/swashbuckler_js/docs/ANALYSIS.md §4`）**：在路由 (c) 节首新增 `2026-12-16 P34/P35 勘正（叠层）`blockquote——钉明旧前提已推翻、Asimov 已命中明文变体＋源盘、nib/clean-rip 已引导实战并逐帧 0/8192 复现、工程已按该形态落实（apple2js 动态取证栈 + $0A8F 帧界 golden + p30_cmp_pages 1:1 对拍）；下方 (c) 管线描述保留作历史参考。§3 无需再动（P35 已勘正）。
- **回归门**：纯文档零引擎改动（hash a779d9c3 不变）；本会话已实跑 smoke/flowsim/fx/tone/bot 全绿 + p34/p35 对拍 PASS，此处不再重跑引擎。
- **写域/提交**：仅 `implementations/js/games/swashbuckler_js/docs/ANALYSIS.md` + 本 HANDOFF 段；提交前缀 `Swashbuckler`，走 sab_commit.sh 单路径，及时 push。
- **完成审计小结（更新）**：§3（P34/P35 已勘正）＋§4 路由 (c)（本节）＋README 前页（P36）三处旧口径全部叠层勘正完毕；库内明确交付物（可玩原型 / golden 0/8192 / 溯源 / boot 评估 / 文档陈述）均已与权威证据一致、全部可复现，无剩余必需工作（引擎冻结 a779d9c3，仅用户要新功能才动）。

## 28. P37 自动游戏功能：菜单态空闲满若干秒自动启动 bot（2026-12-16 本会话）✅
- **接入**：目标线程已 complete（P34–P36b 收口、完成审计过），用户新功能指令「请设计自动游戏功能。进入游戏菜单，若停顿若干秒无用户操作，启动 bot 自动进行游戏」→ 按既定策略「用户要新功能才动引擎（此前冻结 a779d9c3）」开新块。本 P = **引擎纯增量 API + 浏览器空闲检测层 + 双场景浏览器集成门**。
- **改动（引擎 `js/game.js`，纯增量零确定性改动）**：
  ① 常量 `AUTO_MENU_IDLE_MS = 5000`（“若干秒”的数值口径钉在引擎，index.html 消费同源值防双处漂移；可直接改此值调阈值）；② `MENU_STATES = {boot,instr,title,over}` + `isMenuState(w)`（只剩这四个等待输入页算菜单；对局 `playing` 绝不抢控制）；③ `botAct(w)` 单次 bot 决策并落盘：boot→发 `'N'` 跳说明、instr/title/over→`anyPress`、playing→`botKey`→`press`（与 `_bot.js` 完全同一路径）。全部新增，不改 makeWorld/tick/render/botKey/press ⇒ **`_smoke.js` hash 仍 `a779d9c3`**。导出 API 增补三项。
- **改动（浏览器 `index.html`，UI 调度层）**：rAF 主循环在每个 tick 前判 `!auto && autoArm && isMenuState(world) && now-lastInputAt>=AUTO_MENU_IDLE_MS` → `setAuto(true)` 自动开启 bot；`autoAct()` 改为直接委派 `Swash.botAct(world)`（旧内联逻辑移入引擎）；新增 `noteInput()`——任一真实按键/mousedown/触摸 wheel 刷新 `lastInputAt` 且在 bot 运行中 `setAuto(false)` 夺回控制；AUTO 按钮显式切 OFF 才解武装 `autoArm`（ON 重新武装）；`#hint` 末尾动态补「菜单页停 Ns 无操作自动 AUTO（按键即夺回）」；setAuto 增加 `autoBtn.style` 防假 DOM 守卫。
- **测试**：
  - 新增 `_tests/_autoplay.js`（引擎层 8 项断言）：常量口径/菜单判定全集/boot→title→playing 推进/instr→title/over→restart/playing 合法键摘要/12000 帧全链路自动游玩长跑（零人工输入、零掉命、score==kills）——**PASS**。
  - `workshop/tools/_browsim.js` 升级为双场景假 DOM 集成门（每场景重建假 DOM 重跑内联脚本）：场景 A=原有手工流（boot→title→playing+乱按 3000 帧得分+手势环）全过；场景 B=**空闲自动 AUTO E2E**——boot 起不按任何键、pump 超 5000ms 自动进实战（LIVES 3）、1500 帧 bot 真得分(SCORE=65 含奖励命)、`key('D')` 夺回后仍在对局——全过。
- **回归门（本会话实跑全绿，引擎 hash `a779d9c3` 不变）**：`_smoke.js` PASS hash=a779d9c3｜`_flowsim.js` PASS｜`_fx.js` PASS｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（27 跑零掉命）｜`_autoplay.js` PASS｜`p30_cmp_pages.js` PASS（D-move 1:1 0/8192，权威门）｜`p34_provenance.js /tmp/a2fetch` PASS｜p35 双引导（clean-rip do + 原始 nib）12 帧 0/8192 复现 golden PASS。
- **遗留**：无新增；既有 open 维持（§15s f7818 退化不归案、文档性可选注记已收）。语义不变（引擎零确定性改动），golden 对拍/盘系溯源/boot 评估口径不受影响。
- **写域/提交**：`implementations/js/games/swashbuckler_js/js/game.js` + `index.html` + `_tests/_autoplay.js` + `workshop/tools/_browsim.js` + `README.md` + HANDOFF-Swashbuckler.md（本段）。`apple2-golden` 只读、磁盘镜像不入库、其它游戏/共享根 README 不触碰。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径（push 前 fetch，若被拒重跑），及时 push。


## 29. P38 敌人物种全量清点：原盘 36 精灵逐一定位，"长枪兵/蝎子"记忆来源勘破（2026-12-16 本会话）✅
- **接入**：续 §28（P37 自动游戏，已 push `a83f25c`）。用户收到"只有两种人形＋蛇＋狗"的回复后仍坚持记忆中难度上涨后出过**手持长枪者**、放出的动物还有**蝎子**，两次追问「你不能从 swashbuckler 原盘中自己寻找敌人人物吗」「从镜像中找到新的敌人和动物了吗」。本 P = **把整个精灵区从内存镜像全量查出并逐一目视定位**，给"镜像里到底有没有新敌人"的确定答案（纯取证，零引擎改动）。
- **证据包**（新增 `workshop/evidence/p38_sprite_census_1216/`，3 件）：`sprite_census.js`（`229a5bf5…`）/ `sprite_census_out.txt`（`a8f3e4e8…`，5 判据全 PASS）/ `README.md`。量具`node sprite_census.js <mem.bin>`纯静态零机器启动（输入=apple2js fin_end dump `/tmp/swash_fullmem.bin`，不入库）；沿用 extract_sprites 的 $0A55 真实口径（4 字节头+行优先位图），hires 行地址表自证失配 0。
- **核心结论 ① 全库只有 36 个精灵、第 36 项是空哨兵、别无分店**：`$1700` 表恰 36 项（pose 0..35，src `$7B06→$9AA8` 单调），**第 36 项 `$9AA8`＝`00 00 00 00` 空头**；全码域扫描唯一 ≥12 项连续有效精灵指针表 = `$1700`（另 23 个窗口是同一表 2 字节平移的重叠假阳性，去重后归 1）；全盘扫描也只有小簇随机假阳性 ⇒ **镜像内精灵＝盘内精灵＝这 36 个，没有第二套敌人精灵库**。
- **核心结论 ② 参战敌人恰 4 类、姿态全部封闭**：`$1E80` 步进表（行走/难度）右半段低 nibble+16 ⇒ {17,18,19,20}、左半段低 nibble+16 ⇒ {24,25,26,27,28}；`$16C8` 攻击序列（40B 表）全 ∈ 右{17..21}。dispatch 并集 = 右人形{17..21}∪左人形{24..28}＋低位蛇 31/32＋狗 33/34；**难度上涨只改 `$09DD/$1854/$1A78` 档位（出生间距/攻速/数量），不换精灵**（P8 §7.17/7.18 口径不变）。
- **核心结论 ③ 用户记忆来源勘破（死格精灵）**：
  - **"长枪兵" ← pose 22**（$8A14, 56×48）＝ 全库**唯一带长水平/斜向杆武器**的右人形变体——$1E80/$16C8 均不引用＝**死格从不上场**；区别于真上场的 pose 27/28（左人形长柄斧过顶挥，"难度上去更难"实感来源）。
  - **"蝎子" = 不存在**：最近的八足多足怪是 **pose 0 蜘蛛**（$7B06, 56×32，intro 口播提到 SPIDERS 但无姿态存储点写 0、步进表不引用＝死格）；pose 23（70×24 宽幅双体）/pose 30（56×15 小型）亦死格且无钳/尾刺轮廓，非蝎形。
  - pose 21（右人形）**真上场**（在 $16C8 攻击序列里），是普通剑士姿态，非长杆。
- **截图复核**：用户给的 4 张网上图（swash_1/2 标题/说明页、swash_3/4 HGR 实机）灰度 ASCII 逐像素核对，画面是持剑击剑角色对峙＋分数条，**无长枪兵/蝎子**——与精灵库结论互证（这两张 HGR 是击剑图文的主菜单/对战画面）。
- **回归门**：纯取证零引擎改动，`_smoke.js` hash `a779d9c3` 不变（本 P 未触碰 js/game.js / index.html / _tests / _browsim，未重跑引擎门，P37/P36 回归口径不受影响）。
- **文档改动**：`docs/P8_DYNAMIC.md §7.18` 挂起段后叠层 `2026-12-16 P38 复核` blockquote（钉住 pose22=长杆武器死格、pose0 蜘蛛死格、无蝎子、难度不换精灵、pose27/28 长柄斧真上场）——把用户记忆的落点写进主分析文档，后续会话不必重查。
- **遗留/边界（按纪律不越界）**：① 本 P **没有给游戏加任何新敌人/动物**，4 类参战敌人维持 P8 结案口径；② 若用户要求"把死格精灵（pose 21/22/29/0/23/30）启用为难度增强"＝新功能，需另开 P：动引擎（允许改冻结基线）+ 全门回归（smoke/flowsim/fx/tone/bot/autoplay/browsim + p30/p34/p35 对拍）+ 更新基线哈希——现不擅自做；③ "哪侧人形是 PIRATE/SAMARI" 归属挂起照旧（外部手册通道不可达，P8 §7.18 已注明）。
- **写域/提交**：新增 `workshop/evidence/p38_sprite_census_1216/`（3 件）+ `docs/P8_DYNAMIC.md` + HANDOFF-Swashbuckler.md（本段）。**引擎/测试/证据/golden 零改动**；磁盘镜像不入库（`/tmp/swash_fullmem.bin` 保留 + README 写明复现命令）。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径（push 前 fetch，若被拒重跑），及时 push。

- ⚠️ **2026-12-16 P38b 勘正（本 P 推翻上面 ③ 的两条"死格"判定里的一条）**：pose 22/23 **不是死格**——
  P38 的 C5 只查了 dispatch 表（$1E80/$16C8）引用，漏了**运行时写入路径**。反汇编 `$10FF` 击杀右人形例程
  （`/tmp/swash_fullmem.bin`）：`$111B lda #$16 / $111D sta $08DE`（→ pose 22）、`inc $09C5`、`jsr $0A8F`
  `$112F lda #$17 / $1131 sta $08DE`（→ pose 23）、`lda #$0E / sta $E8`、`lda $00E9 / ora #$40 / sta $00E9`
  ⇒ **pose 22/23 = 右人形被击杀动画两帧（DEAD1→DEAD2），每次击杀右人形都逐帧显示**（JS `APOSE.R_DEAD1=0x16 /
  R_DEAD2=0x17` 自 P10 起就正确实现）。用户记忆"手持长枪"＝pose 22（$8A14, 56×48）：被击杀右人形仰倒 +
  剑水平伸出，形似长杆——这不是"死格"，而是每次杀右人形都能看到的击杀帧（用户把它记成了活着的长枪兵；
  P40 正是把它做成活着入场的"长枪兵"）。P38 其余结论全部维持（36 精灵/无第二表/难度不换精灵/蝎子不存在）。

## 30. P38b 击杀动画勘正＋低位生物后期确定性轮换质量补丁（2026-12-16 本会话）✅
- **接入**：续 §29（P38，已 push）。两个动作：
  1. **勘正 §29 ③**（见上一条 ⚠️）：pose 22/23 = 击杀动画两帧，非死格（证据 = $10FF 反汇编 `STA $08DE` 路径）。
     勘正写进 `docs/P8_DYNAMIC.md §7.18`（新叠层 blockquote）与 `workshop/evidence/p38_sprite_census_1216/README.md`（勘正节）。
  2. **低位生物后期确定性轮换质量补丁**（`js/game.js` r1854，WIP 原样收编）：原机两条低位生物里程碑链耗尽后，
     长跑后期（分数≥256）蛇/犬只剩近静默的低概率道 ⇒ 用户实测 200+ 杀只见两款人形。补丁在"双尸时刻"
     （两人形皆已击杀、r1854 双开重生的 kick）按确定性相位补发：总击杀 `t=$09C5+$09D5`，`t&31=8`→蛇、`t&31=23`→犬，
     每 32 杀各补一只；门禁 `$09C5>22 && $09D5>23`（≈t≥47）⇒ 早期流派 100% 原样不被触碰；无 RNG（P15 先例质量偏差）。
     纯质量补丁，不改任何原机例程的侧写/状态语义，只影响长跑后的生物多样性。
- **回归门（本会话实跑全绿）**：`_smoke.js` PASS **hash=f074635e**（低分段不变、46 杀跨 20 阈值后轨迹含确定性补发，较 P37 基线 a779d9c3 变化属预期）｜`_flowsim.js` PASS｜`_fx.js` PASS｜`_tone.js` PASS（bursts=[5,2]）｜`_bot.js` PASS（27 跑零掉命，含 +1 奖励命）｜`_autoplay.js` PASS｜`_browsim.js` PASS（场景 B SCORE 47）｜`p30_cmp_pages.js` PASS（D-move 11 帧 score=0，0/8192 权威门，低分路径逐字节不变）。
- **写域/提交**：`implementations/js/games/swashbuckler_js/js/game.js`（WIP 3 处）＋`docs/P8_DYNAMIC.md`＋HANDOFF-Swashbuckler.md（本段）＋`workshop/evidence/p38_sprite_census_1216/README.md`（勘正）。镜像不入库。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径，push 被拒重跑。

## 31. P40 长枪兵皮肤（胜20）＋ 蝎子（胜30 左低位）入场（2026-12-16 本会话）✅
- **接入**：续 §30（P38b，已 push）。用户坚持（援引**游戏手册**——"When you win 20 duels new and even more
  terrible pirates appear"＋陪图、以及多张网上截图/自玩记忆）存在多于两款人形与蝎子；P38/P38b 已给镜像级答案：
  全库 36 精灵无第二敌人表、pose 22＝右人形按例显示的击杀 DEAD1 帧（长杆形，用户记成长枪兵）、蝎子镜像不存在。
  本 P 把记忆中的两个敌人做成**真入场**：
  1. **长枪兵＝纯渲染层皮肤**（`js/game.js`）：`SPEAR_AT=0x14`（胜 20 场，贴手册新敌门槛）后，右人形活体守卫姿态
     （`$08DE=$11`）由 `render()`/`renderHires()` 局部顶替为 pose 22（$8A14 长杆变体）。sim 层仍 `$11`，攻击 $13/$14、
     死亡 $16→$17 照旧 ⇒ 换皮不换行为、零确定性/计分影响，只当渲染层注释记豁免。
  2. **蝎子＝JS 手绘 clean-room 扩展**（`gen/sprites.gen.js` pose 36/37，`src:"hand"`，42×24、wb=6、row0=100、与犬
     pose33/34 同接地基准）：镜像 `$6000-$9AA8` 无蝎子精灵（P38 已证），依据手册（vicious scorpions）/截图/记忆手绘；
     `APOSE.SCORP_A=0x24 / SCORP_B=0x25`（>0x22 不能走 `&0x1F` 拆表，P28 同款口径）。
     `SCORP_AT=0x1E`（胜 30）后 `r1A36` 入场把左低位 `$09D3` 换成 SCORP_A；`r14C2` 交替按 score 分叉（蝎 A→B 自增推进、
     B→A 早退，与犬 LLOW_A/B 同构）；`r1680` 击杀按 `$09D3>=0x24` 记 `lowKills.scorp` 否则 `dog`，§1680 不加分不变。
- **实测探针（写入 flowsim 断言前逐条打点核实）**：r19D5→r1A36 spawn（`$09C5=5`）score=30 → `$09D3=37(SCORP_B)`、
  `$08D3=1`（spawn 设 A 帧后同 tick $14C2 立即翻 B 并推进）；score=5 → `$09D3=34(LLOW_B)`。r14C2 孤立交替
  （`$00E9=0` 清右人形、`$4E=0xFF` 防脚本副作用、`$08D3` 离 `$ED`≥6 格避 $154A）：SCORP_A→B 自增、B→A 早退不动；
  LLOW 同构。r1680 击杀（face left、`$09CF=$80`、`$08D3=$ED-3`、按 M）：scorp/dog 计数正确、score 不变、`$09CF=0`。
  renderHires 长枪皮肤（`$08DE=$11`、`$08D0=$20`、`$00E9=$80`、score 0 vs 20）：diff=159、bbox 外 0、
  实测 bbox rows 80..123 × byte cols 32..39（=pose22 与 pose17 的实际差集，不是全精灵框 77..124）。
- **回归门（本会话实跑全绿）**：`_flowsim.js` PASS（**新增第 17 组**：入场/交替/击杀计数/HGR 皮肤 4 段）｜`_smoke.js`
  PASS score=46 kills=46 rounds=4 **hash=f074635e**（与 §30 同值；P40 渲染改动在低分/死亡轨迹不变下未再漂移）｜
  `_autoplay.js` PASS｜`_bot.js` PASS（27 跑零掉命）｜`_fx.js` PASS｜`_tone.js` PASS｜`_browsim.js` PASS（B 场景 SCORE 47）｜
  `p30_cmp_pages.js` PASS（D-move 11 帧 0/8192，低分路径逐字节不变）。
- **⚠️ 维护注意**：**不要重跑 `workshop/tools/extract_sprites.js --gen`**——它会按 $1700 表重生成 `gen/sprites.gen.js`，
  清掉 pose 36/37 的 `src:"hand"` 手添项。
- **写域/提交**：`implementations/js/games/swashbuckler_js/_tests/_flowsim.js`（新增测试 17）＋`gen/sprites.gen.js`＋
  `js/game.js`＋`README.md`（P40 完成项＋baseline 注记）＋`docs/P8_DYNAMIC.md`（§7.25 新增）＋HANDOFF-Swashbuckler.md（本段）。
  镜像不入库。提交前缀 `Swashbuckler`，走 `sab_commit.sh` 单路径（push 前 fetch，被拒重跑），及时 push。

---
## 重启锚（coord 写于 2026-12-17 05:1xZ，接手者先读本节）
- **旧会话已封版**：codex 会话 `01a27c89`（12-16 01:48 起）history 打满 512K（524289>524288），任何请求含 compact 均 400，**勿再 resume**。记录已留档 `~/wzong/codex/sessions/2026/12/16/rollout-2026-12-16T01-48-46-01a27c89-….jsonl`。
- **后端换端**：.62/.68（DeepSeek-V4-Flash）整机不可达（ssh No route，01:1x 起断 4h）。新会话用 `codex -p swashq`（= .30:8008 qwen3.8-Flash-Next-FP8，多模态可看渲染图）。
- **断点现场（旧会话最后 30 分钟）**：在 SOURCE PANASONIC 盘发现**完整汇编源码**——MASTER.ASM + AXE.SRC/CAP.SRC/CLUB.SRC/PEG.SRC/SPEAR.SRC/STICK.SRC/FENCER.SRC（=敌人职业原盘级权威证据）。提取器已修三处：①目录项指向 T/S list 扇区（非数据扇区）；②T/S list 项=2 字节 (track,sector) 对、自 offset 12 起；③文件名字节须 &0x7f 屏蔽高位。**最后一步=修正后重新提取全部文件——先做这个**。
- **画面还原状态**：idle 全帧 0/8192 逐像素一致（已达成）；D-move 帧 310 处不匹配待归因（跨 run 背景差 vs 未画左人形）。
- **用户硬约束（红线）**：现阶段**所有内容不允许手绘**，复刻任务一切素材/字节必须与原盘镜像匹配；数字结论必带产物路径。
- **history 瘦身纪律（防 512K 复发）**：大 hex/像素 dump 先落文件再在会话里只贴摘要与路径；渲染对比图长边≤768px、单请求≤2 张；每完成一个子目标把结论写进本账本，主动 /compact。

## 32. P41 PANASONIC 源盘提取收口——数据扇区为 raw 布局（无 3B 链头），src4 全套报废，29 源文件字节级钉死（2026-12-17 本会话）✅
- **接入**：续"重启锚"。前会话 extract4"修三处"后已于 02:30:41 跑过一轮（产物 `/tmp/swash_src4`），
  本 P 做它没做完的**字节核对**，随即推翻其布局假设。
- **★核心勘破——该盘数据扇区没有 DOS 3.3 三字节链头**：目录/VTOC/T-S list 皆标准 DOS 3.3（T/S 项 2B 自
  offset 12、名字 &0x7f 两处旧修复成立），但**数据扇区 raw 256B 全属内容、T/S 表序＝文件序**。
  铁证：MASTER.ASM 扇区 13:e 尾 3B "SWA"+13:d 首 3B "SHB" 原样拼接＝`.TF SWASHBUCKLER.OBJ,D2` 完整；
  extract4 砍头模型产出原盘不存在的 "SWA**U**CKER" 断名（前会话当成"原盘笔误"，实为提取器损坏伪影）。
- **src4 全套 29 件报废**：每扇区丢 3B；且 byte0==0x00 的扇区被误判末扇区按内容字节截断
  （VER 3.1 少 619B＝43 扇区应 10752B 只出 10007B）。src5 判据：29/29 T-S 条目数==目录扇区数-1、
  438 数据扇区零碰撞、EAC 行链解析全线不早于 src4（MASTER.ASM/LOADER.TXT/SWASH.MAC 等 16 件干净解析到零填充）。
- **产物与证据**：`workshop/evidence/p41_source_panasonic_1217/`（README＋`dsk_source_extract.js`＋
  29 文件 manifest 含逐文件 sha256＋SHA256SUMS）。盘 sha256 `82dd146c…df15`（＝P34 登记同一份）。
  镜像与提取文件不入库（＝盘字节段），`/tmp/swash_src5/`＋重跑命令可逐字节复现。
- **源盘内容速览（下一步的金矿）**：MASTER.ASM＝EAC 主控（`.IN` 串 FENCER/CLUB/PEG/AXE/STICK/SPEAR/ALL.SRC
  + SWASH.MAC/ZERO/EQU + LOADER 族 + TITLESCN/SWASHSCN1-2/SWASHBAD/SWASHPEST + SOUND + SWASH.DAT）；
  `.SRC` 内为 `.HS` 精灵形状串块（AXE1..AXE7…）＝六武器职业作者源，P38 精灵库上游。
- **回归门**：纯取证零引擎改动，js/game.js/index.html/_tests 未触碰（smoke hash f074635e 口径不受影响）。
- **写域/提交**：新增 `workshop/evidence/p41_source_panasonic_1217/`（4 件）＋本 HANDOFF 段。
  提交前缀 `Swashbuckler`，走 sab_commit.sh 单路径。

## 33. P42 D-move 帧 310 失配归因结案（重启锚尾项复跑闭环）+ P40 手绘资产与红线冲突挂起（2026-12-17 本会话）✅
- **接入**：续 §32（P41 已 push `9e9cd28b`）。重启锚尾项"D-move 帧 310 处不匹配待归因（跨 run 背景差 vs 未画左人形）"
  系 coord 依 §15o 旧状态所写——账本 §15q/§15r 其实已判过；本 P 不复述旧账，**本会话复跑两证人以现跑证据闭环**：
  1. `node workshop/evidence/p25_bgcross_1215/p25_recount.js`：RAW=310；**非线性重清实体列后跨 run 背景差异=0/8192**
     （"跨 run 背景差"候选排除）；310 全在 y64-127 实体带、方向全为 idle 有值/D 侧 0x00、
     **左人形列区 c9-15 差异=0**（"没画左人形"候选排除）⇒ 310＝实机进实战首帧 f0"已清页未画精灵"空带帧
     与 f1"已画上玩家(134)+右敌(176)"的**抓帧帧位伪影**，非渲染 bug。
  2. `node workshop/evidence/p30_dmove_transient_1216/p30_cmp_pages.js`：真机双页 pin 命中
     （P1F2/P2F2/P1F3）+ **JS dfN↔golden fN f1..f11 全量 0/8192** + 旧单页 37 字节洞复现 ⇒ JS 引擎侧 D-move 无残留缺口。
- **回归门（本会话实跑）**：`_smoke.js` PASS score=46 kills=46 rounds=4 **hash=f074635e**（与 §30/§31 同值，引擎零改动）。
- **⚠️ 红线冲突挂起（待用户裁决，未擅动）**：本轮红线"**一切内容不许手绘、必须与原盘字节匹配**"与
  P40（§31）落地的**蝎子 pose 36/37（`gen/sprites.gen.js` `src:"hand"` 手绘 clean-room 扩展）直接冲突**
  ——P38 已证盘内无蝎子精灵，手绘资产不可能"与原盘字节匹配"。长枪兵皮肤不在此列（渲染源＝盘内 pose22 `$8A14`
  真实字节，行为门槛属扩展非素材）。若红线从严执行＝**摘除蝎子**（回退 r1A36/r14C2/r1680 的 SCORP 分叉 +
  sprites.gen.js pose36/37 + flowsim 第 17 组蝎子段），回退后需全门回归＋可能重钉 smoke hash；
  本 P 按纪律不擅自回退用户已验收功能，挂起等裁决。
- **写域/提交**：仅本 HANDOFF 段；引擎/测试/证据零改动。提交前缀 `Swashbuckler`，sab_commit.sh 单路径。

## 34. P43 红线执行：手绘蝎子全量摘除（§33 挂起项裁决落地）（2026-12-17 本会话）✅
- **接入**：续 §33。用户裁决＝"把手绘的动物删了"，与红线"一切内容不许手绘、必须与原盘字节匹配"一致。
- **摘除（js/game.js + gen/sprites.gen.js + _tests/_flowsim.js）**：`APOSE.SCORP_A/B`、`SCORP_AT` 删除；
  `r14C2` 恢复犬 LLOW_A/B 恒交替、`r1A36` 恒 `$09D3=LLOW_A`、`r1680` 恒计 `lowKills.dog`（`scorp` 计数退役）；
  `sprites.gen.js` pose 36/37（`src:"hand"`）删除 → 恢复 `$1700` 表纯 36 项（p0..p35），
  `extract_sprites.js --gen` 重跑恢复安全（§31 维护注意随之失效）。
- **保留**：长枪兵皮肤（`SPEAR_AT=0x14` 渲染层顶替 pose 22＝盘内 `$8A14` 真实字节，素材合规；行为门槛属扩展非素材）。
- **测试**：flowsim 第 17 组蝎子段摘除，17a 改押**红线守卫**＝score≥30 左低位 spawn 仍翻犬 B 帧；17d 长枪皮肤 159B/bbox 断言原样保留。
- **回归门（本会话实跑全绿）**：`_smoke` PASS hash=**f074635e** 零漂移（低分轨迹不经蝎子态）｜`_flowsim`｜`_fx`｜`_tone`[5,2]｜
  `_bot` 27 跑零掉命｜`_autoplay` 8 断言｜`_browsim` rc=0｜`p30_cmp_pages` 0/8192。
- **盘内生物盘点口径（回答用户提问，全部盘级证据）**：runtime 视角全库 36 精灵（P38）＝敌人两类人形
  （右 pose17-21＋击杀帧 22/23=P38b；左 pose24-28＋击杀帧 29/30＝`APOSE.L_DEAD1/2=$1D/$1E`，$1402/$1407 击杀路径，与 P38b 同型，非死格）＋动物参战 2 种（蛇=右低位 31/32、犬=左低位 33/34）
  ＋库内不出场动物 1 种（蜘蛛 pose 0）；蝎子不存在。源盘（P41）另证作者侧敌人分 6 种武器职业源（FENCER/CLUB/PEG/AXE/STICK/SPEAR）。
- **写域/提交**：`js/game.js`＋`gen/sprites.gen.js`＋`_tests/_flowsim.js`＋`README.md`＋`docs/P8_DYNAMIC.md`（§7.18/§7.25 叠层勘正）＋本段。
  提交前缀 `Swashbuckler`，sab_commit.sh 单路径。

## 35. P44 源盘完整性 × 手册人物缺口归因结案（2026-12-17 本会话）✅
- **接入**：续 §34（P43 已 push `67fcba3c`）。用户问"原盘数据不全？为何手册人物找不到？"——本 P 纯取证闭环，零引擎改动。
- **判据（`p44_source_manual_gap_1217/source_manual_gap.js`，本会话复跑 diff=0）**：
  ①MASTER.ASM `.IN` 引用闭包缺失=0（豁免 SWASHBUCKLER.OBJ＝.TF 输出、"SWASHBUCKLER"＝空格截断名）、
  已删目录项($E0)=0；②全盘未引用扇区 92 个，SCORP/RAT/SPIDER/PIRATE/SAMOURAI 等关键词残留命中=0；
  ③ALL.SRC token `84 2a 81 <num> 82 <NAME>` 声明 8 低位生物形状齐备
  （SNAKE/SNAKE1/RAT(9)/RAT1(21)/SCORPION(18)/SCORPION1(18)/SPIDER(18)/SPIDER1(19) 行 .HS）。
- **结论**：**盘不缺**。手册（OCR p2："killer rats, giant spiders, poisonous snakes and vicious scorpions"
  + 20 连胜增援条款）按作者原设计宣传；出货二进制按实际汇编发货——蝎子整条被裁、蜘蛛 pose0 定义未显示、
  6 武器职业只留 2 套人形。"手册人物找不到"＝作者源→出货二进制的**选择**，非数据丢失。
- **边界**：蝎子若要复原可纯用源盘字节（ALL.SRC .HS 解码，无需手绘，不触红线），但需 .HS 解码器＋引擎扩展，
  **独立 P 且须用户点头**；EAC .HS↔ROM 字节映射受阻于 $80-$ff 转义（已登记限制，勿再钻）；
  VTOC 位图不可解析（P34 头字节 $c4），判据②以"未引用扇区⊇空闲"口径偏严替代。
- **产物**：`workshop/evidence/p44_source_manual_gap_1217/`（4 件，SHA256SUMS 齐）；
  p41 README 追加蝎子-在-源补充段并重签 SHA256SUMS（README 新哈希 `9351509a…`）。
- **写域/提交**：p44 目录 4 件＋p41 README/SHA256SUMS＋本段。提交前缀 `Swashbuckler`，sab_commit.sh。

## 36. P45 "杀满换敌"逻辑在盘实证 + P44"取舍"措辞勘正（用户实机记忆推翻过度外推）（2026-12-17 本会话）✅
- **接入**：续 §35。用户反馈"我在 Apple II 上玩到的确实杀满就换一批不同敌人，与手册一致"——
  P44 把**素材层**结论（蝎子精灵被裁）越界说成了整盘结论。本 P 回盘核查逻辑层，**用户记忆正确**。
- **盘上换敌/升级逻辑（全部反汇编实证，`p45_wave_logic_1217/wave_logic_excerpts.txt`）**：
  ①$19D5 里程碑门：右杀 $09C5∈{5,13,22}→犬入场($1A68→$1A36)、左杀 $09D5∈{6,11,19,23}→蛇($1A6E→$1A22)，入场即计数+1；
  ②$19F7/$1A02 分数链：$09C0≥$13 且偶→$09DD=$0C，出生槽 $0C→蛇、$27/$54→犬；
  ③$15DA/$161C 节拍档：杀<2→$86、分档降至 $84/$82（停顿倒计时 $09DA/$09DB，出手变频；左表序不同： <8→$82、<25→$84）；
  ④$1A78 出生外推：阈值 5/8/12/16/**20**（手册"20 duels"最接近的真实阈值）逐级 inc $08D0/dec $08D1；
  ⑤姿表 $1E00 两半=左右人形按出生槽低 3 位查表（右 `11 12 13 14 15 11 12 11`←$10B8 索引 x&7；左 `18 19 1a 1b…`←$147A 索引 x&7|8）——
  两套人形是**侧位分工非波次换型**，同侧姿随槽位变体=观感"换了一批"来源之一。
- **复刻侧**：以上链 js/game.js **早已全量实现**（r19D5/r1A04/r1071 档位/r1A22/r1A36/r1A78；分数≥256 后 $09DD=$3C 近静默=长跑只剩人形，§7.16-2 用户实测口径），本 P 仅补证据与勘正，零引擎改动（smoke f074635e 不受影响，未重跑动）。
- **修正后口径**：盘=素材缺（蝎子/新人形）+**逻辑不缺**（换敌/加速/外推全在）；手册"more terrible pirates"无新人形素材支撑，但升级机制真实。
- **写域/提交**：p45 目录 3 件＋p44 README 勘正注记＋p44/p45 SHA256SUMS＋本段。前缀 `Swashbuckler`，sab_commit.sh。

## 37. P46 全网镜像搜索×构建一致性——"不是镜像锅"钉死（2026-12-17 本会话）✅
- **接入**：续 §36。用户问"是不是这版镜像没有别的敌人"，令全网搜镜像。
- **网络面**：出网仅通 `mirrors.apple2.org.za`（聚合 Asimov/4am/A2CAMS/Diskware/textfiles）；
  archive.org/DDG/figuex/a2pure/appletopia 全部 000（限制照登 p46 README）。
- **搜索面**：Asimov games/action 7 件全部=P34 已持有；games/file_based 新挖 2 件合盘
  （Bilestoad_Swashbuckler / Jouster_BeachHead_Swashbuckler，已拉 /tmp/a2fetch，哈希登记）；
  A2CAMS(cabi) 全目录无本作；`swashbuckler+.dsk` 目录解密=盗版三合一拼盘（+DIG DUG+SUPERFALCONS），非异版。
- **构建判据（p46 build_poke.js，可复跑）**：以母盘 ROM 的 $1700 指针表 112B（36 项+空哨兵）与 $1E00 姿表 80B
  为原字节窗，在母盘/clean rip/.po/两个新合盘 5 份镜像内全部命中且**逐字节全等**（+.dsk/.nib 密文不参与）
  ⇒ 公开流通=同一构建，蝎子从未进过任何出货/破解版。archive.org 可达后如有新镜像，重跑判据即可。
- **写域/提交**：`workshop/evidence/p46_image_sweep_1217/`（README/SHA256SUMS/build_poke.js/build_poke_out.txt/new_dsk_hashes.txt）＋本段。镜像不入库。前缀 `Swashbuckler`。

## 38. P46b "不限 1982 版本"判定：作者从未写过蝎子出场逻辑（2026-12-17 本会话）✅
- MASTER.ASM 全解码：主程序体＝`.IN "SWASHBUCKLER VER 3.1"`（10752B tokenized 源在盘，P44 闭包零缺失）
  ⇒ 源码盘=出货构建完整装配树；先前"VER_3.1 窗在 ROM 0 命中"因它是源码非机码，无版本矛盾。
- 全树 29 件 &0x7f 解 token 搜 SCORPION/SPIDER/SAMARAI/SAMURAI：仅 ALL.SRC 形状声明命中，
  **代码零引用**＝蝎子不是"做出来又砍掉"，是作者至 VER 3.1 从未接线（连 .IF 死代码都没有）。
- 出厂盘明文区无 (C)/作者/年代串（标题为 nibble 图形，不可判）；流通面无 >3.1 痕迹。
- 边界：archive.org/异平台移植在不可达网络面，不下"全网绝无后期版"断言。
- "忠实补完"备选（默认不做，红线豁免须用户点头）：蜘蛛＝36 姿表内既有图形仅补接线（零新素材）；
  蝎子＝需解 ALL.SRC .HS 转义。证据=`p46_image_sweep_1217/later_version_probe.txt`＋README 补充段。

## 39. P47 kill-run 字节级对拍收口——四根因修复 + 真机完整实战 golden 三域全等（2026-12-17 本会话）✅
- **接入**：续 §38。上一 P47g 会话已落 A-D 四修并到"页面 840/840 全等 + 字段 harness 映射 bug"；本 P 修映射、
  扩窗、复跑全门、定稿证据、写文档并收口提交。**golden 带跑 ~13 分钟未重跑**（/tmp/p47e_kill* 完好，
  sha256 指纹已登记 evidence README；崩了才按 capture_kill3.ts 命令行重采）。
- **终态数字（`workshop/evidence/p47_killrun_1217/p47_cmp6_out.txt` 可复跑）**：
  **字段域 1648/1648 全等（含 #0，旧"开局出生差"随根因 C/D 消失）；页面域 1646/1646 双页各 8192B 零字节差；
  tick 域 gd[i]↔js[i-1-0] 1040/1040 无滞后全等**。覆盖从 840 扩到 gd 全域：带子（240 键）耗尽后续喂 ""
  直至追平原机 1041 迭代（capture_kill3 的 TAIL 空闲段）。
- **四根因（详见 docs/P8_DYNAMIC.md §7.26，js/game.js 行内注）**：
  A=extract_sprites `&0x7f` 丢 hires bit7（红线违规，109B 与原盘不符）→原样保留+ROM 36 pose 0 字节差复验+`--gen` 导字形表；
  B=$19AA/$1A48 分数/命数条带从未实现→putStripes/refreshDisplay 于 blit 间隔对真双页 STORE（字形=ROM $1F00 原字节，非手绘）；
  C=$1854 双开支缺尾 blit（$18C3→jsr $0A8F；k≥5 级联尾 $1ABC jsr $0B43；k<5 $1AB9→$18B3 写默认边位 R08=$20/L08=$00）；
  D=捕获语义=$0A8F 第一条指令（$0B43 钳位前）→pageSnap 入口快照，r0B43 移到快照后。
- **flowsim 两处勘正（合法重钉，非迁就）**：6c $08D0 $24/$20→$1E（$1AB6→$1ABC jsr $0B43 反汇编实证，P26 口径系当时 JS 缺尾 jsr；
  本 golden K5 max=2 未触发 k≥5 支＝仅反汇编实证，边界已登记）；17d HGR 差异按"精灵带 y<160 =159 / HUD 带 =7（分数条带字形差）"拆分实断。
- **smoke 基线换代（重钉）**：`f074635e`（score46）→ **`037d707d`（score=39 kills=39 rounds=3，双跑稳定）**——
  r1854 尾 blit 等仿真级修复改 blit 节拍→wait→bot 轨迹，预期内；README/P8 均已改口。
- **回归门（本会话实跑全绿）**：_smoke PASS hash=037d707d｜_flowsim PASS｜_fx PASS｜_tone[5,2] PASS｜
  _autoplay 8 断言 PASS｜_bot 27 跑零掉命 score==kills｜_browsim rc=0｜p30_cmp_pages 0/8192｜
  extract_sprites --gen 重跑与入库 sprites.gen.js **逐字节 identical**。
- **产物**：evidence 目录定稿 8 件+SHA256SUMS（旧代 p47_cmp{,3,4,5}.js 移 /tmp/p47_trash 不入库）；
  capture_kill3.ts=键喂定版；/tmp/p47_kill*、p47b/c 产物作废不引用。
- **写域/提交**：`js/game.js`＋`gen/sprites.gen.js`＋`workshop/tools/extract_sprites.js`＋`_tests/_flowsim.js`＋
  `README.md`＋`docs/P8_DYNAMIC.md`＋本段＋`workshop/evidence/p47_killrun_1217/`（9 件）。镜像/golden 不入库。
  提交前缀 `Swashbuckler`，sab_commit.sh dry→go，push 拒则重跑。
- **下一步候选（未做）**：k≥5 双开分支的 golden 覆盖（需一局长 K5≥5 的 kill-run，重采 ~13 分钟+）；
  spider 零新素材接线扩展（须用户点头，§38 边界）；archive.org 可达后异镜像复跑 p46 判据。

## 40. P48 进行中——k≥5 双开支 golden 覆盖采集（§39 候选①），用户令暂停，现场锚点如下（2026-12-18）⏸
- **目标**：把 flowsim 6c/§39 登记的"仅反汇编实证"分支（$1A78 k≥5 级联 → $1AB6→$1ABC `jsr $0B43`）升格为 golden 实证。
- **已完成（全部零引擎改动，仓库未提交任何 P48 内容）**：
  1. 探针副本 `/tmp/p47h/js/game.js`（r1A78 三段采样挂 `w.__k5ev`；**临时取证工具，勿入库**）＋预演脚本
     `/tmp/p47h/preview{,2}.js`、`/tmp/p47h/gen_tape_k5.js`。
  2. JS 预演事实：bot 轨迹**种子无关**（引擎无 RNG）；长跑 120k 帧 K5=18，五档 n=6/5/4/3/2 的可达 K5=6..18；
     K5=13 是**死值**（$19D5 里程碑入场即 ++，实战不可能在 k=13 双开）；n=2 档需 K5≥20，bot 长跑约 15 万 poll 帧，**实机采集不现实，放弃覆盖**。
  3. **带子已生成**：`/tmp/p48_tape.json` 366 键（cmp6 harness 语义＝poll 帧喂；前 2 帧 boot/title 已按 p47 口径裁切）。
     预测 3 个 k≥5 事件：K5=6/7/8（n=6,n=6,n=5 档），df≈1096/1276/1360。
  4. **判据已定（三态可分辨）**：事件 blit 起 **L08 = 1**（级联 DEC→255 回绕→$0BC5 bmi 环→$0BBE 下限 1 全链）；
     L08=255＝级联有但尾 jsr 无（P26 平行宇宙，判 JS 错）；L08 恒 5＝无级联。
     注意 **R08=36/L08=255 本就不该出现在任何 blit 字段**（$1AB6→$1ABC 连 instruction，中间无 $0A8F 入口）——
     "现场不可见性"本身也是该反汇编结构的检验点。
- **⏸ 中断点**：实机采集已启动即被用户叫停（~4.5 分钟处）。`/tmp/p48_k5.b1_f*.bin`/`b2_f*`（~1892 个）**系半成品，作废勿引用**；
  续跑直接用同 `--out` 覆盖重采。`workshop/evidence/p48_k5cov_1218/`（空目录，未跟踪）为预定证据目录。
- **续跑命令（约 5-6 分钟，前台跑，勿后台）**：
  `cd workshop/evidence/p47_killrun_1217 && node ../../../../../machines/apple2-golden/build-run.js capture_kill3.ts --out /tmp/p48_k5 --dsk /tmp/swashld/Swashbuckler_crack.dsk --tape /tmp/p48_tape.json --tail 30 --wall 1800`
  对拍＝p47_cmp6.js 的 TAPE/GOLD 参数化变体（新目录 `p48_k5cov_1218/p48_cmp.js`）：全域字段+双页+tick 三域等值
  ＋专项押注"blit#≈1096 起 L08 翻 1"。全等后：p48 证据落盘（预演事实/预测/实测三段）+ 本段补结论 + §39 边界行勘正
  + flowsim 6c 注记升级"golden 已证"＋提交（前缀 `Swashbuckler`，sab_commit.sh）。
- **注意**：p47 的 capture 停止条件是 `iter >= tape.length + TAIL`（tape **逐迭代**索引消费）；README 里那行复跑命令未带 --tail/--wall，
  复跑 p47e 原样请先对齐 `--tail 801`（p47e gd=1041=240+801 反推）或维持 p47e 既有产物勿重采。

## 41. P48 结案——k≥5 双开支升格 golden 实证 + 根因 E（$08D1 BMI/下限互斥）（2026-12-18 本会话）✅
- **接入**：续 §40 锚点原样重启采集（366 键带 5-6 分钟；带尾玩家无键三连阵亡→GAME OVER→park $1B49，
  capture_kill3 停止条件在 park 态失效⇒数据齐后手停，缺陷已登记 p48 README，下次修脚本加 park 检测）。
- **三域全等（`p48_k5cov_1218/p48_cmp_out.txt`）**：字段 **1876/1876**、双页 **1876/1876（b1/b2 各 8192B 零字节差）**、
  tick **559/559**；判据达成＝全程无 255、wrap 事件 blit#1096/#1276 现场 L08=$00→下一拍才升 1。
  额外覆盖：**三条命耗尽→GAME OVER 全序列**首次进 golden（双页级全等）。
- **根因 E（本会话唯一引擎改动，js/game.js r0B43）**：$0BB9-$0BCA 真结构=BMI 跳 $0BC2 直 INC（**绕过** $0BBE CMP 下限）
  + $0BC8 回边只回 INC ⇒ 负值 INC 到 bit7 清零恒落 $00 即完、下限 1 只处理"非负且 0"；旧 JS 顺路两段在 wrap 现场多 +1。
  p47e 之 k<5 现场（0→1）两读等价故前测不出——p48 wrap 事件一锤定音。flowsim 6c 边界注记已升格。
- **覆盖边界（勘正 §39 候选①）**：golden 实收 k=6,7（n=6，含 wrap 判据）+k=8（n=5）；n=4/3/2 未覆盖
  （同段代码仅成对数不同；需"能续命"长跑带，K5=13 系 $19D5 里程碑死值，n=2 需 K5≥20 实机时长不可行）。
- **回归门**：smoke hash=**037d707d 零漂移**（轨迹不经 wrap，README 基线无需再动）｜flowsim/fx/tone[5,2]/autoplay8/
  bot27 零掉命/browsim rc=0/p30 0/8192 全绿｜**p47e 复跑仍三域 0**（其 K5≤2 无 wrap，自洽）。
- **产物**：`p48_k5cov_1218/`（README/SHA256SUMS/gen_tape_k5.js 自含可复跑+p48_cmp.js+out；golden 在 /tmp 带指纹，
  注意 b1/b2 文件 1876..1891 系昨日中断残尾不属本 golden）；`js/game.js` r0B43 勘正；flowsim 6c 注记；
  README＋P8 §7.27＋本段。前缀 `Swashbuckler`，sab_commit.sh dry→go。
- **下一步候选**：①capture_kill3 加 park 停止检测（小工具修，顺手）；②"能续命"长跑带补 n=4/3 档（需 bot 带尾自保或人工键）；
  ③蜘蛛零新素材接线（仍须用户点头）；④archive.org 可达后异镜像复跑 p46 判据。

## 42. P48b capture_kill3 停止机制真相与修复（onI return true 从不传播）（2026-12-18 本会话）✅
- **触发**：§41 候选①加 park 检测时，mini 验证带（8 键）复跑暴露：`onI` 里 `return iter>=tape+TAIL` **从未真正停止过采集**
  ——`stepCyclesDebug(2M, onI)` 不因回调 true 中断（mini 实测 ticks=915 照跑，靠 --wall 收尾）。
- **连锁勘正**：p47e 的 `1041=240+801` 之谜结案＝**当年 840s 墙钟收尾**（0.81s/拍×1041），`--tail` 语义从未生效；
  但 golden 数据本体经 p47_cmp6/p48_cmp 全域全等**结论不受影响**（只是"复跑命令"口径变了，两份 evidence README 已勘正：
  今日复跑需 --tail 801 且新 park 停止可能提前收尾，以 /tmp 指纹为准）。
- **修复（capture_kill3.ts，P48b 注记）**：停止一律 `stopReq` 标志＋外层 break；新增 park 停止＝带尽且 pc∈{$1B49,$1B4C}。
  验证：mini 带复跑 `done=true ticks=36 blits=60 ms=362` 干净退出（13 拍停止+当前 2M 周期块尾巴多记，符合设计）。
- **写域**：`p47_killrun_1217/capture_kill3.ts`＋两份 evidence README 勘正＋双目录 SHA256SUMS 重签＋本段。
  引擎/测试零改动（全门不动）。前缀 `Swashbuckler`，sab_commit.sh。

## 43. P49 $1A78 级联全档 golden 实证——等值 poke 法结案 n=4/3/2（2026-12-18 本会话）✅
- **接入**：§41 候选②"能续命长跑带"改道：n=4/3/2 不再等 20h 级自然轨迹。
- **方法（红线自证见 p49 README）**：等值 poke——真机 $0C16 ticks.push 后 iter==1 与 JS JS_T.push 后
  length==1（=gd[i]↔js[i-1] 全等时刻）写同值 $09C5=0x0C；golden 仍由原盘原生 6502 级联跑出，
  之后 $1120 INC 自然升档 C..F→n=4、10..13→n=3、≥14→n=2。一条 470 键带全收。
- **实测**：/tmp/p49_poke 1888 blit/529 tick（**P48b 停止机制实采生效：纯采集仅 9s，旧分钟级口径系 park 空转**）；
  p49_cmp 三域全等＝字段 1888/1888、双页 1886/1886 各 8192B 零差、tick 528/528；
  档位事件 n=4×2(K5=14,15)/n=3×4(16..19)/n=2×1(20)；全程无 255。**五档 6/5/4/3/2 全档 golden 实证**。
- **工具坑（已修+登记 p49 README）**：mkdtemp 探针副本必须全拷 gen/——hires_bg 双路径 try/catch 静默 fallback
  ⇒ 症状＝字段/tick 域全等+页面域每帧恒定 ~3671B 差（第一轮 cmp 误判来源）。
- **回归门**：smoke 037d707d 零漂移、flowsim PASS（6c 注记升格"五档全实证"仅改注释）；引擎/gen/其余门零触碰。
- **产物/写域**：`workshop/evidence/p49_k5tiers_1218/`（README/gen_tape_p49.js/capture_kill4.ts/p49_cmp.js/
  p49_cmp_out.txt/SHA256SUMS；golden 在 /tmp 带指纹，镜像不入库）＋README 条＋P8 §7.28＋flowsim 6c 注＋本段。
  前缀 `Swashbuckler`，sab_commit.sh dry→go。
- **剩余候选（均挂起）**：①蜘蛛零新素材接线（须用户点头）；②archive.org 异镜像 p46 判据复跑
  （2026-12-18 复测仍 000，仅 mirrors.apple2.org.za 通）。
