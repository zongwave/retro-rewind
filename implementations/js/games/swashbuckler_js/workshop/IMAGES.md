# 参考镜像布局（2026-12-14 定稿）

> 只认一份正主母盘 = **`workshop/Swashbuckler.dsk`**；其余全部是它的同源变体/归档，
> 统一移到 **`workshop/archive/`** 只作留档，**任何工具/取证件一律读正主**，不读 archive。
> 所有 `*.dsk/*.po/*.zip/*.gif` 与 `archive/`、`_unzip_probe/` 均在 `workshop/.gitignore` 拉黑
> （版权卫生：原始盘镜像与解码产物不入库）。

## 正主（唯一参考母盘）
| 文件 | SHA-256 |
|---|---|
| `workshop/Swashbuckler.dsk` | `8F75B435A9861B0F5234368F0BF387F2EEE2394236B40F2ED7480548A03C3795` |

- 前身 `workshop/_unzip_probe/Swashbuckler (19xx)(-).dsk`，2026-12-14 改名提升到 workshop 根。
- 全工具/spec 引用：`ml_disasm.js`、`bot_driver.spec.ts`、`post_thrust.spec.ts`、
  `colorfit*.js`、`render_*.js`、`gif_*.js`（路径已同步）。
- apple2js 动态取证（P8）即用这张盘跑进内存后的状态提取 ML `$0A00-$1FFF`、`$1D00/$1E80` 真表、
  HGR 标题页与 `$6000-$9AA8` 真精灵。

## workspace/archive/（留档变体，非参考）
| 文件 | SHA-256 | 关系 |
|---|---|---|
| `(1982)(Datamost).do`（`_unzip_en/nested_1` 等） | `8F75B435…` | **与正主逐字节相同** |
| `Swashbuckler.po` | `D4757EC7…` | 与 `[m instructions Sledge Hammer].do` 逐字节相同（PO 序/改盘版） |
| `[m instructions Sledge Hammer].do` | `D4757EC7…` | △ 含 HELLO 明文驱动，boot/instr 文本取证来源之一 |
| `[b].dsk` | `E5278265…` | bad-dump 变体，未被任何工具引用 |
| `Swashbuckler (19xx)(-).zip` | `4CCBD4DD…` | planetemu 原下载包 |
| `Swashbuckler_Apple-II_EN.zip` | `156100B0…` | EN 归档包（内容与上同源） |

> 完整 SHA-256 详见上表前 8 位即可区分；需要全量时用 `Get-FileHash -Algorithm SHA256` 复算。

## 备注
- `workshop/_unzip_probe/gallery_scan2/` 是 `hgr_scan2.js` 的默认输出（HGR 页探针中间件），
  与正主无关，留在 `_unzip_probe/` 内，不入库。
- 纪律：**新增取证一律 `node <tool> workshop/Swashbuckler.dsk`**；引用 archive 内的任何盘 = 立 flag。
