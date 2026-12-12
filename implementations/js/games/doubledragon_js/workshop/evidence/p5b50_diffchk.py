#!/usr/bin/env python3
# P5b50：把「两套帧间隔只差一个事件」落到逐 tick 现场。
# 复现：node tools/tickframe_forensics.js --band 0 --json /tmp/p5b50_ev0.jsonl
#       python3 evidence/p5b50_diffchk.py /tmp/p5b50_ev0.jsonl
# 口径：只取带 0 的窗内（3227..6000）**净**事件（剔 rti 复入）；entry=ph$0800e（P5b10 的站），
#       jmp=ph$08000（P5b49 的站）。每个 tick 恰一个净 jmp、一个净 entry ⇒ 两列逐笔对齐。
import json,collections,sys
ev=[json.loads(l) for l in open(sys.argv[1] if len(sys.argv)>1 else "/tmp/p5b50_ev0.jsonl") if l.strip()]
S0,N=3227,6000
inw=lambda f: S0<=f<N
def net(t): return [e for e in ev if e['t']==t and not e['rti'] and inw(e['f'])]
ents=net('entry'); jmps=net('jmp')
print("net in-window entry/jmp:",len(ents),len(jmps))
dj=[ents[i]['f']-jmps[i]['f'] for i in range(len(ents))]
print("per-tick (entry.f - jmp.f) 直方:",dict(sorted(collections.Counter(dj).items())))
def gaps(a): return [a[i]['f']-a[i-1]['f'] for i in range(1,len(a))]
ge,gj=gaps(ents),gaps(jmps)
print("hist entry:",dict(sorted(collections.Counter(ge).items())),
      "hist jmp:",dict(sorted(collections.Counter(gj).items())))
idx=[i for i,d in enumerate(dj) if d]
print("dj!=0 的 tick 下标:",idx)
for i in idx:
    print("  tick#%d jmp.f=%s entry.f=%s | entry 侧邻间隔 %s | jmp 侧邻间隔 %s"%(
      i,jmps[i]['f'],ents[i]['f'],
      [ge[k] for k in range(max(0,i-1),min(len(ge),i+1))],
      [gj[k] for k in range(max(0,i-1),min(len(gj),i+1))]))
ce,cj=collections.Counter(ge),collections.Counter(gj)
print("直方差 entry-jmp:",{k:ce[k]-cj[k] for k in sorted(set(ce)|set(cj)) if ce[k]-cj[k]})
rti=sorted({e['f'] for e in ev if e['t']=="jmp" and e['rti']})
print("带 0 jmp 站的 rti 复入帧号:",rti,"∩ 切断帧号:",sorted(set(rti)&{ents[i]['f'] for i in idx}))
