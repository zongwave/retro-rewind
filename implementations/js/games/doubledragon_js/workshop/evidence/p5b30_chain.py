# -*- coding: utf-8 -*-
# P5b30 附录量具：从 decayreach.js 的 jsonl 里抽「改写腿 → 选择子 → 路由去向 → 内核」事件链。
# 用法: python3 p5b30_chain.py <a.jsonl> [b.jsonl …]
#       python3 p5b30_chain.py --slot 4 --from 10985 --to 11000 <a.jsonl>   （逐事件链路模式）
# 口径要点：
#  ① **路由的实际 idx 一律取 l7($43,x)**，不能用 [H].h——[H].h 是挂钩**去重登记**时的首个 idx
#     （idx96 与 idx101 共用入口 ph$9933，读 h 会把 101 的圈全读成 96）。
#  ② 一切顺序按**执行流序**（字段 s）读，不按帧桶读：跨 VBlank 的长链会把 K 与其臂事件分到相邻两帧。
#  ③ 同一逻辑 tick 的判据是 lap（链入口计数），不是帧号：视频帧间隔是 1/2/3 帧混合（P5b10/P5b12）。
import json,sys,collections
args=sys.argv[1:]
SLOT=None;FR=None;TO=None
if '--slot' in args:
    i=args.index('--slot'); SLOT=int(args[i+1]); del args[i:i+2]
if '--from' in args:
    i=args.index('--from'); FR=int(args[i+1]); del args[i:i+2]
if '--to' in args:
    i=args.index('--to'); TO=int(args[i+1]); del args[i:i+2]
def load(p): return [json.loads(l) for l in open(p) if l.strip()]
def chain(ev):
    out=[]
    for e in ev:
        if SLOT is not None:
            sl=e.get('slot',e.get('slotI'))
            if e['t']=='P': sl=e.get('slot')
            if sl!=SLOT: continue
            if FR is not None and not (FR<=e['f']<=(TO if TO is not None else 10**9)): continue
            if e['t']=='P':
                out.append(" P f%s lap%s ip=%s %s own=%s %s→%s l7v=%s c1=%s"%(e['f'],e['lap'],e['ip'],e['txt'],
                  e['own'],e['vpre'],e['v'],e.get('l7v'),(e.get('c1') or {}).get('ph')))
            elif e['t']=='S': out.append(" S f%s lap%s l7=%s vbf=0x%x v55=%s v316=%s"%(e['f'],e['lap'],e['l7'],e['vbf'],e['v55'],e['v316']))
            elif e['t']=='H': out.append(" H f%s lap%s h登记=%s l7实际=%s %s"%(e['f'],e['lap'],e['h'],e['l7'],e['hph']))
            elif e['t']=='K': out.append(" K f%s lap%s d=%s th=%s caller=%s"%(e['f'],e['lap'],e['d'],e['th'],(e.get('c0') or {}).get('ph')))
            elif e['t']=='K0': out.append(" K0 f%s d=%s"%(e['f'],e['d']))
            elif e['t']=='A': out.append(" A f%s %s d=%s x=%s/%s/%s"%(e['f'],e['arm'],e['d'],e['xlo'],e['xhi'],e['xh']))
            elif e['t']=='Y': out.append(" Y f%s %s vbf=0x%x tbl=%s l7pre=%s l7post=%s"%(e['f'],e['k'],e.get('vbf',0),e.get('tbl'),e.get('l7pre'),e.get('l7post')))
            elif e['t']=='IV': out.append(" IV f%s %s"%(e['f'],json.dumps(e,ensure_ascii=False)))
            continue
        if e['t']=='IV':
            out.append(" IV f%s lap%s %s"%(e['f'],e['lap'],json.dumps(e,ensure_ascii=False)))
        elif e['t']=='Y':
            if e.get('k')=='leg':
                out.append(" 腿 f%s lap%s s%s $bf=0x%02x Y=%s 表值=%s"%(e['f'],e['lap'],e['slot'],e['vbf'],e['y'],
                  ('0x%02x'%e['tbl']) if e.get('tbl') is not None else '?'))
            else:
                out.append(" sta f%s lap%s s%s pre=%s 表值=%s l7 %s→%s b7post=%s $bf=0x%02x"%(
                  e['f'],e['lap'],e['slot'],e['pre'],('0x%02x'%e['tblv']) if e.get('tblv') is not None else '?',
                  e['l7pre'],e['l7post'],e['b7post'],e['vbf']))
    if SLOT is not None: return out
    h=collections.Counter(); first={}
    for e in ev:
        if e['t']!='H': continue
        k=e['l7']
        if k in (111,102,108) or 96<=k<=101: h[k]+=1; first.setdefault(k,(e['f'],e['slot']))
    out.append(" H 按实际 l7 计数="+json.dumps(dict(sorted(h.items()))))
    out.append(" H 首次出现(帧,槽)="+json.dumps({str(k):v for k,v in sorted(first.items())}))
    # 去向入口的按槽计数与「到达写手」：l7∈{111,102} 的每个(槽,去向)到达段首，回溯最近一条 own=1 的 [P]
    #   写手键用 [P].ip（**写指令起始 PC**，由形态普查反解），并附 [P].pc（**写入事件发生时的 PC**）：
    #   两者可以不同——改写腿那条 sta 起始 ph$09957、事件 PC ph$09959；ph$b0f8 的 sta 事件 PC ph$b0fa
    #   （与 P5b3 记的「写入事件 PC ≠ 指令起始 PC」同一机理，两个口径在这里必须同时留下）。
    perslot=collections.Counter(); arrsite=collections.Counter(); lastP={}; prevL7={}
    for e in sorted(ev,key=lambda z:z.get('s',0)):
        if e['t']=='P' and e.get('own')==1 and e.get('slotI') is not None:
            lastP[e['slotI']]=(e.get('ownR'),e.get('ip'),e.get('pc'),e.get('vpre'),e.get('v'))
        elif e['t']=='H':
            k=e['l7']; sl=e['slot']
            if k in (111,102,108): perslot[(k,sl)]+=1
            if k in (111,102) and prevL7.get(sl)!=k:
                w=lastP.get(sl)
                arrsite[(k,'%s@%s(事件PC %s) %s→%s'%((w[0] or '?'),(w[1] or '?'),(w[2] or '?'),w[3],w[4]) if w else 'no-writer')]+=1
            prevL7[sl]=k
    ps=collections.defaultdict(dict)
    for (k,sl),c in sorted(perslot.items()): ps[str(k)]['s%d'%sl]=c
    out.append(" 去向入口按(实际 l7,槽)计数="+json.dumps(dict(sorted(ps.items())),ensure_ascii=False))
    out.append(" 到达段首的写手归属（l7,写手@起始PC(事件PC) pre→post）="
               +json.dumps({'%s | %s'%k:v for k,v in sorted(arrsite.items(),key=lambda z:(z[0][0],-z[1]))},ensure_ascii=False))
    for s in [e for e in ev if e['t']=='Y' and e.get('k')=='sta']:
        nxt=[e for e in ev if e['s']>s['s'] and e['t']=='H' and e['slot']==s['slot'] and e['l7']==s['l7post']]
        out.append(" sta f%s s%s 表值0x%02x l7 %s→%s ⇒ 同槽首个该 idx 路由 f%s（Δ帧=%s Δtick=%s）"%(
          s['f'],s['slot'],s['tblv'],s['l7pre'],s['l7post'],nxt[0]['f'] if nxt else None,
          (nxt[0]['f']-s['f']) if nxt else None,(nxt[0]['lap']-s['lap']) if nxt else None))
    return out
for p in args:
    print("### "+p)
    print("\n".join(chain(load(p))))
