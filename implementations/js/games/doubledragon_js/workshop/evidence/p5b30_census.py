# -*- coding: utf-8 -*-
# P5b30 附录量具：把 tools/bfscan.js 的全磁带输出聚合成一张 $bf,x 值域普查表。
# 用法: python3 p5b30_census.py <bfscan 输出目录>
# 口径要点（本批踩过的坑，改这个脚本前先读）：
#  ① 取 JSON 值域必须用**平衡括号**（json.JSONDecoder.raw_decode）。首版用非贪婪 `\[.*?\]`，
#     它停在 [["0x12",97956] 的第一个 ] 上 ⇒ 整列解析失败 ⇒ 「路由现场／帧末两口径都没有 0x16」
#     这条**假负面证据**差点入册（实际 advL4/play_l12 两带都有）。
#  ② 三条通道（自有／别名／未反解）分别记值域，不可合并：别名通道（如 sta $0,X 且 X=$bf）
#     是「写站形态普查按基址筛」看不见的通道。
#  ③ 帧末值域里的 0xff 是复位填充（memory.js ramPowerOn 直写 RAM，不经 bus.write），不是写手。
import os,re,json,sys
D=sys.argv[1] if len(sys.argv)>1 else '/tmp/p5b30/scan2'
DEC=json.JSONDecoder()
def num(pat,txt):
    m=re.search(pat,txt);  return m.groups() if m else None
def jl(pat,txt):
    m=re.search(pat,txt)
    if not m: return None
    i=min(x for x in (txt.find('[',m.end()-1),txt.find('{',m.end()-1)) if x>=0)
    try: obj,_=DEC.raw_decode(txt,i)
    except Exception: return None
    return obj
def dd(x): return {k:v for k,v in x} if isinstance(x,list) else {}
rows=[]
for fp in sorted(__import__('glob').glob(D+'/tape_*.txt')):
    t=os.path.basename(fp)[:-4]; txt=open(fp).read()
    h=num(r'### bfscan tape=\S+ frames=(\d+) from=(\d+)（tape 全长 (\d+)，pokes (\d+)）',txt)
    w=num(r'\$bf\.\.\$bf\+5 总线写=(\d+)（基址=\$bf 的自有写入 (\d+)／别名或同址异变量 (\d+)／未反解 (\d+)）',txt)
    rs=num(r'\[路由现场 \$bf\] 采样=(\d+)',txt)
    cd=num(r'\[倒计时类\] 有槽 l7\(\$43\)∈\[96,101\] 的帧=(\d+)/(\d+)',txt)
    leg=num(r'\[改写腿\] 入口 ph\$0994c=(\d+)  表改写 ph\$09957=(\d+).*?执行=(\d+) 其中减到 0=(\d+)',txt)
    silent=num(r'\[静默变化\] 帧末值变了但本帧该格无总线写事件=(\d+)',txt)
    rows.append(dict(tape=t,frames=int(h[0]),plen=int(h[2]),pokes=int(h[3]),
      w=int(w[0]),own=int(w[1]),alias=int(w[2]),unres=int(w[3]),
      ownsite=jl(r'\[BF 写\] 自有站明细',txt) or jl(r'分站计数（自有：写指令基址＝\$bf）',txt) or {},
      dom_own=dd(jl(r'值域按通道 自有=',txt)),dom_alias=dd(jl(r'\]  别名=',txt)),
      rsamp=int(rs[0]) if rs else 0,dom_route=dd(jl(r'\[路由现场 \$bf\] 采样=\d+ 值域=',txt)),
      dom_end=dd(jl(r'\[帧末 \$bf\] 值域=',txt)),cd=int(cd[0]) if cd else -1,flen=int(cd[1]) if cd else 0,
      leg=int(leg[0]) if leg else -1,sta=int(leg[1]) if leg else -1,
      dec=int(leg[2]) if leg else -1,dec0=int(leg[3]) if leg else -1,
      dest=jl(r'\[去向\] handler 入口次数=',txt) or {},silent=int(silent[0]) if silent else -1))
def cell(dom): return "%d/%d"%(dom.get('0x14',0),dom.get('0x16',0))
H="%-20s %6s %5s | %5s %5s %4s %4s | %-9s %-10s %-10s | %6s %4s %4s %5s %5s | %5s | %s"
print(H%("tape","帧数","poke","写总","自有","别名","未解","own14/16","route14/16","end14/16","cd帧","腿","sta","dec","dec0","静默","去向入口"))
for r in rows:
    print(H%(r['tape'],r['frames'],r['pokes'],r['w'],r['own'],r['alias'],r['unres'],
      cell(r['dom_own']),cell(r['dom_route']),cell(r['dom_end']),r['cd'],r['leg'],r['sta'],
      r['dec'],r['dec0'],r['silent'],json.dumps(r['dest'],ensure_ascii=False)))
print()
print("== 汇总（%d 带，合计 %d 帧）=="%(len(rows),sum(r['frames'] for r in rows)))
print("静默变化合计=%d  未反解合计=%d（⇒ 值域里每个值都有可反解的写手指令）"%
  (sum(r['silent'] for r in rows),sum(r['unres'] for r in rows)))
for key in ('dom_own','dom_route','dom_end'):
    hit=lambda v:[r['tape'] for r in rows if r[key].get(v)]
    print("%s：0x14=%s  0x16=%s"%(key,hit('0x14'),hit('0x16')))
print("倒计时类帧>0：%s"%{r['tape']:r['cd'] for r in rows if r['cd']>0})
print("改写腿入口>0：%s"%{r['tape']:(r['leg'],r['sta']) for r in rows if r['leg']>0})
print("表改写 sta>0（＝自然样本「离开 96–101」）：%s"%[r['tape'] for r in rows if r['sta']>0])
agg={}
for r in rows:
    for k,v in r['dom_own'].items(): agg[k]=agg.get(k,0)+v
print("自有写手值域合计（全磁带）="+json.dumps(dict(sorted(agg.items(),key=lambda x:-x[1]))))
dk={}
for r in rows:
    for k,v in r['dest'].items(): dk[k]=dk.get(k,0)+v
print("去向入口合计="+json.dumps(dict(sorted(dk.items())),ensure_ascii=False))
print()
print("== 自有写手站 × 值 × 落槽（全磁带合并，仅列值∈表域 [0x12,0x1e] 的站）==")
ST={}
for r in rows:
    for site,info in r['ownsite'].items():
        if not isinstance(info,dict) or 'vals' not in info: continue
        A=ST.setdefault(site,{"cnt":0,"vals":{},"tapes":{}})
        A["cnt"]+=info["cnt"]
        for v,n in info["vals"].items(): A["vals"][v]=A["vals"].get(v,0)+n
        A["tapes"][r['tape']]=info["cnt"]
for site,A in sorted(ST.items(),key=lambda x:-x[1]["cnt"]):
    tv={v:n for v,n in A["vals"].items() if 0x12<=int(v,16)<=0x1e}
    print("  %-46s 写=%3d  值域=%s  表域内值=%s"%(site,A["cnt"],
      json.dumps(dict(sorted(A["vals"].items(),key=lambda x:-x[1]))),json.dumps(dict(sorted(tv.items())))))
