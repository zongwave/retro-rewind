#!/usr/bin/env python3
# 常驻再验证：STATIC-DATA 台账行 × 全量 hist 带集复扫（b121 教训固化）。
# 背景：b121 发现 16 条 7-bin 时代划的窗被 b115+ 长带(advL2/3/4 等)热化证伪——
# 窗内出现"指令首址计数"热字节(physOf 每指令恰执行一次，操作数不计数；
# checkerboard 图案=2 字节指令流在执行)。带集每次扩张后必跑本工具。
# 用法: ./ledger_hist_scan.py [hist目录 ...]   (默认 /tmp/v60 /tmp/v60/sweep)
# 输出: 窗内含热字节的行清单(tag/phys/NB/热点数)。判读:
#   - 热点在窗尾/窗缘 1-2B: 多为邻块越界蹭入 → 缩界;
#   - 窗内成片热点: 窗是活码 → 剔窗; 保冷段须≥3B 且非碎屑。
#   - TBL-908F $90aa 类"读窗内热点": 记终审张力项,勿直接剔。
import re,sys,struct,glob,os
N=1<<17
dirs=sys.argv[1:] or ["/tmp/v60","/tmp/v60/sweep"]
bins=[]
for d in dirs: bins+=sorted(glob.glob(os.path.join(d,"hm_*.bin")))
if not bins: sys.exit("no hm_*.bin in "+",".join(dirs))
hot=bytearray(N)
for f in bins:
    with open(f,"rb") as fh: raw=fh.read()
    for i in range(0,min(len(raw),N*8),8):
        if raw[i:i+8]!=b"\x00"*8: hot[i//8]=1
led=os.path.join(os.path.dirname(os.path.abspath(__file__)),"equivalence-debt.txt")
pat=re.compile(r"^#\s+STATIC-DATA\s+(\S+)\s+\S+\s+phys\$0?([0-9a-f]{3,6})\s+win\$\w+\s+(\d+)B")
bad=0; tot=0
print(f"# ledger_hist_scan  bins={len(bins)}")
for ln,line in enumerate(open(led),1):
    m=pat.match(line)
    if not m: continue
    tag,phys,nb=m.group(1),int(m.group(2),16),int(m.group(3))
    tot+=1
    pts=[a for a in range(phys,phys+nb) if hot[a]]
    if pts:
        mark=" 剔窗已入账" if ("剔窗" in line) else (" 缩界后应无热点?!" if "缩界" in line else "")
        if not mark: bad+=1
        print(f"HOT {tag} phys${phys:x} {nb}B  hot={len(pts)}:{mark} "+" ".join("$%x"%a for a in pts[:24])+(" …" if len(pts)>24 else ""))
print(f"# rows={tot} hot_rows={bad}")
sys.exit(1 if bad else 0)
