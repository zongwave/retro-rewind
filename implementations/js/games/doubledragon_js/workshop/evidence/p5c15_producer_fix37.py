#!/usr/bin/env python3
"""P5c15 生产者修复 37 · code 串根本不是定宽：add9 的 golden 结构自检抓出来的

发现方式不是读代码，是**解析自己刚写出的 golden**：add9 落盘后按 head.enc 逐行核字段宽度，
inp 全部 72 ✓，mcode 却是 {80, 78, 76} 三种——而 CODE_FIELDS/CODE_W 声明的是 82。

根因：存写槽的空槽填充写成了 `"ffff"`（4 字符），而一个**有**存写的槽是
hex(ea,4)+hex(dv)＝6 字符。于是 k 个存写点的码长＝82−2·(4−k)：
  4 槽满＝82／3 槽＝80／2 槽＝78／1 槽＝76
⇒ 三条后果，从轻到重：
  ① head 里那句"inp/code 都是定宽，读者按 CODE_FIELDS 偏移切片"是**假声明**（我差点把它写进 golden）；
  ② CODE_FIELDS 声明 face 在偏移 65——只有 4 槽满时才成立。少一个槽，face 就整体左移 2 位，
     读者按 65 去切会切到存写槽；
  ③ COL_AT 是给失配点标"差异列名"的表，它假设码长 82。短码上从第一个缺失槽往后**全部错位**，
     于是 G2 失败时打印的"差异列"会指着错误的列名——判据本身仍然对（比较用的是整串相等），
     但**诊断信息会说谎**，这类东西比没有诊断更糟。
旁证：P5c14 的 tools/nestgrid.js:431 同一段用的是 `"ffffff"`（6 字符），它的 golden 实测
码长恒 81＝声明值。所以这不是口径分歧，是我抄这段句式时把填充宽度抄短了。

★真正该补的不是"把填充改对"这一处，而是**这道自检从来不存在**：CODE_FIELDS 有一段
  偏移累加自检（错位会抛），却从没核过 codeOf **实际产出的串长**。所以这一件同时加
  `if(s.length!==CODE_W) throw`——让"声明的宽度"与"产出的宽度"必须撞上，
  而不是等下一批有人去解析 golden 才发现。
判据不变：码串两边同源生成，填充加长是双射，判定与各类种数读数都不该动
（改完逐闸门 diff 过，见本批证据段说明）。
"""
import pathlib, hashlib, subprocess
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))

# ① 填充改成定宽 6 字符（与 P5c14 nestgrid.js:431 同式）
rep('''  const stx=[0,1,2,3].map((i)=>i<st.length?hex(st[i].ea,4)+hex(st[i].dv):"ffff").join("");''',
'''  /* ★空槽填充必须与"有存写"的槽**等宽**（4hex 址＋2hex 值＝6）。此前写 "ffff"（4 字符）
   ⇒ 码长随存写槽数变化（76/78/80/82），CODE_FIELDS 的偏移表与 COL_AT 的列名从第一个
   缺失槽往后全部错位（fix37；P5c14 nestgrid.js:431 同段用的就是 6 字符）。*/
  const stx=[0,1,2,3].map((i)=>i<st.length?hex(st[i].ea,4)+hex(st[i].dv):"ffffff").join("");''')

# ② 产出宽度自检：声明的 CODE_W 必须与实际的串长撞上
rep('''  return hex(CLS_CODE[o.cls])+hex(o.steps,3)+hex(o.status)+hex(o.sp)+hex(o.adv&0xff)''',
'''  const s=hex(CLS_CODE[o.cls])+hex(o.steps,3)+hex(o.status)+hex(o.sp)+hex(o.adv&0xff)''')
rep('''    +stx+face; }''',
'''    +stx+face;
  /* 宽度自检：CODE_FIELDS 只核过**声明**的偏移累加，从没核过这里**实际产出**的串长
   * ⇒ 填充抄短那阵子 14,188 个点全都安静地给出了短码（fix37）。这道检查的存在意义
   * 就是让"声明宽度"与"产出宽度"必须撞上，而不是留给下一批人去解析 golden 发现。*/
  if(s.length!==CODE_W) throw new Error("码长 "+s.length+"≠CODE_W "+CODE_W
    +"（列分布会错位，COL_AT 给出的差异列名不可信）");
  return s; }''')

# ③ 顺带把 head 里那句"定宽"的措辞钉成**可核**的说法
rep('''  replay:"点行＝{t:\\"p\\",layer,k,inp,mcode,rcode,cls,why,leg,steps,wfn,wf,path}；inp 按 head.enc.inp"
    +" 定宽解码 ⇒ 重建 ctx ⇒ 按 head.plant 次序种内存 ⇒ 参照机跑到 head.exit_rule ⇒ 出口码与"
    +" head.enc.code 定宽逐字符相同；rcode 缺＝该点属观察域（why 给归属）。path 是给路径类闸门"
    +"（G1/G10）用的原始轨迹，读者不必信汇总数",''',
'''  replay:"点行＝{t:\\"p\\",layer,k,inp,mcode,rcode,cls,why,leg,steps,wfn,wf,path}；inp 长恒 "
    +INP_W+"（head.enc.inp 依次定宽），mcode/rcode 长恒 "+CODE_W+"（head.enc.code 依次定宽；"
    +"码长由 codeOf 末行的宽度自检钉住，不等于就抛，不会有短码混进本文件）"
    +"⇒ 重建 ctx ⇒ 按 head.plant 次序种内存 ⇒ 参照机跑到 head.exit_rule ⇒ 出口码与 mcode "
    +"逐字符相同；rcode 缺＝该点属观察域（why 给归属）。path 是给路径类闸门（G1/G10）用的"
    +"原始轨迹，读者不必信汇总数",''')

for old, new, n in EDITS:
    assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
for old, new, n in EDITS: src = src.replace(old, new, n)
# 只核 stx 那一行：face 的空槽填充本来就该是 4hex（那里只放址，没有值），两件事不许混。
_STX=[l for l in src.splitlines() if "const stx=" in l]
assert len(_STX)==1 and '"ffffff"' in _STX[0], "存写槽填充没改成定宽 6 字符："+str(_STX)
assert 'hex(o.wface[i],4):"ffff"' in src, "face 的空槽填充被误改（那里只放址，4hex 才对）"
assert "s.length!==CODE_W" in src

after = hashlib.sha256(src.encode()).hexdigest()
p.write_text(src)
subprocess.run(["node", "--check", "tools/arithgrid.js"], check=True)
print("arithgrid.js  before", before)
print("arithgrid.js  after ", after)
assert before != after, "空操作：sha256 未变"
