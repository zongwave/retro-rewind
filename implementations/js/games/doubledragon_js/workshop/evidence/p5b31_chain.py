# -*- coding: utf-8 -*-
# P5b31 附录量具：从 streamptr.js 的 jsonl 里读「idx111 值来源链」与干预对照。
# 用法:
#   python3 p5b31_chain.py --stats <a.jsonl>                       # 全带链闭合统计
#   python3 p5b31_chain.py --chain --slot 4 --from 10988 --to 11000 <a.jsonl>   # 逐事件链路
#   python3 p5b31_chain.py --diff <base.jsonl> <iv.jsonl>          # 剥 s/ic/lap/iv 逐位＋多重集
#   python3 p5b31_chain.py --forks <base.jsonl> <iv.jsonl>         # 帧末快照首个分叉帧与分叉字段
# 口径要点（与正文一致，改动前先读 §口径）：
#  ① 顺序一律按**执行流序**字段 s，不按帧桶：装载→派发→写回这条链会跨 VBlank（P5b10/P5b12）。
#  ② 同一逻辑 tick 看 lap，不看帧号（2 帧逻辑 tick 与视频帧非 1:1）。
#  ③ 装载值有两个口径：**reclog＝本工具按机器口径（codeConst／擦除）读表两字节的预测**，
#     **recact＝CPU 真装进 $29:$2A 的字节（在 sta $29／sta $2a 处取 A）**。判据以 recact 为准，
#     reclog 只是预测；两者不等 ⇒ 表址或 bank 口径错，本层不作数。
#  ④ 写手键记**写指令起始 PC**（ip），**写入事件 PC** 是 pc；两个口径同时留（P5b30 勘误）。
#  ⑤ 路由的实际 idx 一律取 l7($43,x)；$43 的 bit7 是 park，不是"另一个值"。
import json,sys,collections
args=sys.argv[1:]
def popflag(name,cast=str):
    if name in args:
        i=args.index(name); v=args[i+1]; del args[i:i+2]; return cast(v)
    return None
SLOT=popflag('--slot',int); FR=popflag('--from',int); TO=popflag('--to',int)
MODE='stats'
for k in ('stats','chain','diff','forks'):
    if '--'+k in args: args.remove('--'+k); MODE=k
files=[a for a in args if not a.startswith('--')]
def load(p): return [json.loads(l) for l in open(p) if l.strip()]
def H(x): return None if x is None else (x if isinstance(x,str) else 'ph$'+format(x,'05x'))
def P_(e): return "%s/%s"%(e.get('ptrlog'),e.get('ptrph') or e.get('recph') or '-')

def chain(ev):
    for e in ev:
        t=e['t']
        if SLOT is not None:
            sl=e.get('slot',e.get('owner',e.get('s12')))
            if t in ('E2','L0','L','D','T','R'): sl=None if t in ('E2','L0','L') else e.get('s12')
            elif t=='AR': sl=e.get('owner')
            elif t in ('P','S','K','W','OG','O','IV'): sl=e.get('slot',e.get('s12'))
            if t in ('E2','L0','L'): pass
            elif sl!=SLOT: continue
            if FR is not None and not (FR<=e['f']<=(TO if TO is not None else 10**9)): continue
        if t=='E2': yield "E2 f%s lap%s 槽对=$19:%s/$1a:%s $05=0x%x(臂%s) $0E=%s $11=%s $12=%s q43=%s"%(
            e['f'],e['lap'],e['s19'],e['s1a'],e['v5'],'1' if e['bit1'] else '-',e['e0'],e['s11'],e['s12'],e['q43'])
        elif t=='AR': yield "AR f%s lap%s 臂%s $0E:%s→%s 快照%s 当下$43[owner=%s]=%s 快照=当下%s A=%s(snap=%s) $11=%s $12=%s"%(
            e['f'],e['lap'],e['arm'],e['e0pre'],e['e0post'],e['snap'],e['owner'],e['v43now'],
            'Y' if e['snapEqNow'] else 'N',e['a'],'Y' if e['aEqSnap'] else 'N',e['s11'],e['s12'])
        elif t=='L0': yield "L0 f%s lap%s 装载站入口 $0E=0x%x idx=%s $11=%s $12=%s caller=%s"%(
            e['f'],e['lap'],e['e0'],e['idx'],e['s11'],e['s12'],(e.get('c0') or {}).get('ph'))
        elif t=='L': yield "L  f%s lap%s idx=%s Y=%s 表%s/%s→字节 %s,%s 记录址(预测)=%s 记录址(实际$29:$2A)=%s/%s 预测=实际%s 取字节通道=%s"%(
            e['f'],e['lap'],e['idx'],e['Y'],e['tablog'],e['tabph'],e['tbl_lo'],e['tbl_hi'],e['reclog'],
            e['recact'],e['recph'],'Y' if e['predEqAct'] else 'N',e.get('lo_src'))
        elif t=='D': yield "D  f%s lap%s 第%s次派发 指针=%s/%s bank%s opcode=0x%02x $0E=0x%x $11=%s $12=%s caller=%s"%(
            e['f'],e['lap'],e['kth'],e['log'],e['ph'],e['bank'],e['op'],e['e0'],e['s11'],e['s12'],(e.get('c0') or {}).get('ph'))
        elif t=='R': yield "R  f%s 家族读 ($29),Y@%s(%s) Y=%s 指针=%s→%s 值=%s 第%s次"%(
            e['f'],e['ph'],e['own'],e['Y'],e['ptrlog'],e['ptrph'],e['val'],e['kth'])
        elif t=='T': yield "T  f%s 公共尾 adv=%s 当时指针=%s 第%s次"%(e['f'],e['adv'],e['ptrlog'],e['kth'])
        elif t=='O': yield "O  f%s lap%s op0F 入口 槽=%s $43=%s(bit7=%s) 指针=%s/%s $bf=0x%x iv=%s"%(
            e['f'],e['lap'],e['slot'],e['v43'],e['b7'],e['lg'],e['ph'],e['vbf'],e.get('iv',0))
        elif t=='OG': yield "OG f%s 门 A=0x%02x N=%s ⇒ %s（指针=%s/%s）"%(
            e['f'],e['aven'],e['n'],'走写入路径' if e['writePath'] else '跳过',e['ptrlog'],e['ptrph'])
        elif t=='W': yield "W  f%s lap%s **写回** 槽%s $43:%s→%s（写的是记录第 2 字节=%s@%s ROM=%s）指针=%s/%s N=%s 自洽=%s"%(
            e['f'],e['lap'],e['slot'],e['v43pre'],e['willWrite'],e['recp1'],e['recp1ph'],e['recp1rom'],
            e['ptrlog'],e['ptrph'],e['n'],'Y' if e['consistent'] else 'N')
        elif t=='P': yield "P  f%s $43[%s] 总线写 %s→%s 写手指令=%s(%s %s) 事件PC=%s 家族=%s 栈=%s"%(
            e['f'],e['slot'],e['vpre'],e['v'],e['ip'],e['ownR'],e['txt'],e['pc'],'Y' if e['inFam'] else '-',
            (e.get('c0') or {}).get('ph'))
        elif t=='PTR': yield "PTR f%s $%s 写 %s→%s 写手指令=%s(%s) 家族=%s 事件PC=%s"%(
            e['f'],e.get('byte'),e['vpre'],e['v'],e['ip'],e['ownR'],'Y' if e['inFam'] else '-',e['pc'])
        elif t=='S': yield "S  f%s lap%s 路由 槽%s l7=%s bit7=%s $bf=0x%x $3c=0x%02x 指针=%s"%(
            e['f'],e['lap'],e['slot'],e['l7'],e['b7'],e['vbf'],e['v3c'],e['ptrlog'])
        elif t=='K': yield "K  f%s lap%s 内核 槽%s d=%s θ=%s l7=%s caller=%s"%(
            e['f'],e['lap'],e['slot'],e['d'],e['th'],e['l7'],(e.get('c0') or {}).get('ph'))
        elif t=='IV': yield "IV f%s lap%s %s"%(e['f'],e['lap'],json.dumps(e,ensure_ascii=False))
        elif t=='F': yield "F  f%s lap%s ptr=$%x $0E=0x%x $11=%s $12=%s q43=%s"%(
            e['f'],e['lap'],e['ptr'],e['e0'],e['s11'],e['s12'],e['q43'])

def stats(ev):
    by=collections.Counter(e['t'] for e in ev)
    print("  事件计数="+json.dumps(sorted(by.items()),ensure_ascii=False))
    L=[e for e in ev if e['t']=='L']; D=[e for e in ev if e['t']=='D']
    W=[e for e in ev if e['t']=='W']; O=[e for e in ev if e['t']=='O']; OG=[e for e in ev if e['t']=='OG']
    AR=[e for e in ev if e['t']=='AR']
    print("  [L]装载=%d 预测≠实际=%d  [AR]臂写 $0E=%d 其中 A≠快照=%d 快照≠当下 $43[owner]=%d"%(
        len(L),sum(0 if e['predEqAct'] else 1 for e in L),len(AR),
        sum(0 if e['aEqSnap'] else 1 for e in AR),sum(0 if e['snapEqNow'] else 1 for e in AR)))
    # 装载→首次派发：kth=1 的 [D] 指针必须等于该次装载的 recact
    loads=[e for e in ev if e['t']=='L']; first={e['s']:e for e in D if e['kth']==1}
    bad=0; paired=0
    for i,e in enumerate(loads):
        nxt=[d for d in D if d['s']>e['s'] and d['kth']==1]
        if not nxt: continue
        paired+=1
        if nxt[0]['log']!=e['recact']: bad+=1
    print("  [L]装载→下一次 kth=1 派发配对=%d 指针不符=%d（装载之后指针被别人改走＝复用指针，逐条看明细）"%(paired,bad))
    if bad:
        for e in loads:
            nxt=[d for d in D if d['s']>e['s'] and d['kth']==1]
            if nxt and nxt[0]['log']!=e['recact']:
                print("      装载 f%s recact=%s → f%s 派发指针=%s"%(e['f'],e['recact'],nxt[0]['f'],nxt[0]['log']))
    print("  [O]op0F 入口=%d [OG]门=%d 门走写入路径=%d [W]写回=%d"%(
        len(O),len(OG),sum(1 for e in OG if e['writePath']),len(W)))
    print("  [W]写回明细：")
    for e in W:
        print("      f%s lap%s 槽%s %s→%s 指针=%s/%s 记录第2字节=%s ROM=%s N=%s 自洽=%s iv=%s"%(
            e['f'],e['lap'],e['slot'],e['v43pre'],e['willWrite'],e['ptrlog'],e['ptrph'],
            e['recp1'],e['recp1rom'],e['n'],e['consistent'],e.get('iv',0)))
    # op0F 的记录址与操作数分布
    # 勘误：首版这里是 json.dumps({...})（集合字面量）⇒ TypeError，--stats 跑到这行就断，
    # 后面的 kth=1 opcode 分布／opcode 不符计数全都没打出来。改成排序后的列表。
    rec=collections.Counter(); opr=collections.Counter()
    for e in W: rec[(e['ptrlog'],e['ptrph'])]+=1; opr[e['willWrite']]+=1
    print("  [W]写回来源记录址分布="+json.dumps(["%s/%s×%s"%(k[0],k[1],v) for k,v in sorted(rec.items())],ensure_ascii=False)+
          "  写入值分布="+json.dumps(sorted(opr.items()),ensure_ascii=False))
    # 每次装载后 kth=1 的 opcode 分布，以及"记录里第 2 字节"的观测集合
    o1=collections.Counter(e['op'] for e in D if e['kth']==1)
    print("  [D]kth=1 opcode 分布="+json.dumps(sorted(o1.items()),ensure_ascii=False))
    print("  [D]全部 opcode 分布="+json.dumps(sorted(collections.Counter(e['op'] for e in D).items()),ensure_ascii=False))
    romEqBad=sum(0 if e.get('romEq',1) else 1 for e in D)
    print("  [D]CPU 读到的 opcode ≠ ROM 镜像 =%d"%romEqBad)
    # $0E 的 idx 值域（装载站入口口径）
    idx=collections.Counter(e['idx'] for e in loads)
    print("  [L]表下标观测值域="+json.dumps(sorted(idx.keys()))+"  分布="+json.dumps(sorted(idx.items())))
    print("  [L]是否出现过表下标≥121（静态判「首字节不可派发」的那一段）="+str(sum(v for k,v in idx.items() if k>=121)))
    # 写回之后的下游：同槽下一次路由 l7 与内核
    for e in W:
        nxtS=[x for x in ev if x['t']=='S' and x['slot']==e['slot'] and x['s']>e['s']]
        nxtK=[x for x in ev if x['t']=='K' and x['slot']==e['slot'] and x['s']>e['s']]
        print("      写回 f%s 槽%s → 下次路由 f%s l7=%s（Δ帧 %s/Δtick %s）；下次内核 f%s d=%s θ=%s caller=%s"%(
            e['f'],e['slot'],nxtS[0]['f'] if nxtS else '-',nxtS[0]['l7'] if nxtS else '-',
            (nxtS[0]['f']-e['f']) if nxtS else '-',(nxtS[0]['lap']-e['lap']) if nxtS else '-',
            nxtK[0]['f'] if nxtK else '-',nxtK[0]['d'] if nxtK else '-',nxtK[0]['th'] if nxtK else '-',
            (nxtK[0].get('c0') or {}).get('ph') if nxtK else '-'))
    ptr=[e for e in ev if e['t']=='PTR']
    cnt=collections.Counter("%s %s"%(e['ip'],e.get('ownR')) for e in ptr)
    print("  [PTR]入流事件=%d（模式 fam＝只放家族内写手）明细分布=%s"%(len(ptr),json.dumps(dict(cnt),ensure_ascii=False)))

def strip(x):
    return {k:v for k,v in x.items() if k not in ('s','ic','lap','iv')}
def compare(a,b,mode):
    ivs=[x for x in b if x['t']=='IV']; B=[x for x in b if x['t']!='IV']; A=[x for x in a if x['t']!='IV']
    print("  IV 明细="+" ; ".join(json.dumps(x,ensure_ascii=False) for x in ivs[:6]))
    A=[strip(x) for x in A]; B=[strip(x) for x in B]
    first=-1
    for i in range(max(len(A),len(B))):
        xa=A[i] if i<len(A) else None; xb=B[i] if i<len(B) else None
        if json.dumps(xa,sort_keys=True)!=json.dumps(xb,sort_keys=True): first=i; break
    print("  逐位比较：base=%d 行 iv=%d 行 首个差异位次=%s"%(len(A),len(B),
        "无差异" if first<0 else first))
    if first>=0:
        print("    base="+json.dumps(A[first],ensure_ascii=False) if first<len(A) else "    base=(无)")
        print("    iv  ="+json.dumps(B[first],ensure_ascii=False) if first<len(B) else "    iv  =(无)")
    keyf=lambda x: x['t']+"|"+str(x.get('f'))+"|"+json.dumps(x,sort_keys=True,ensure_ascii=False)
    ma=collections.Counter(keyf(x) for x in A); mb=collections.Counter(keyf(x) for x in B)
    oa=sum(max(0,v-mb[k]) for k,v in ma.items()); ob=sum(max(0,v-ma[k]) for k,v in mb.items())
    print("  多重集差额：仅 base=%d 条  仅 iv=%d 条"%(oa,ob))
    fA={x['f']:x for x in A if x['t']=='F'}; fB={x['f']:x for x in B if x['t']=='F'}
    dif=sorted(set(fA)^set(fB))+[f for f in sorted(set(fA)&set(fB))
        if json.dumps(fA[f],sort_keys=True)!=json.dumps(fB[f],sort_keys=True)]
    print("  帧末快照分叉帧=%d / 共有帧=%d"%(len(dif),len(set(fA)&set(fB))))
    if dif:
        f=dif[0]; a=fA.get(f); b=fB.get(f)
        keys=sorted(set((a or {}).keys())|set((b or {}).keys()))
        det=[]
        for k in keys:
            va=(a or {}).get(k); vb=(b or {}).get(k)
            if va!=vb:
                if isinstance(va,list): det+=[k+"["+str(i)+"]:"+str(x)+"→"+str(y)
                    for i,(x,y) in enumerate(zip(va,vb)) if x!=y]
                else: det.append(str(k)+":"+str(va)+"→"+str(vb))
        print("    首分叉帧 f%s：%s"%(f," ".join(det)))
        if mode=='forks':
            per=collections.Counter()
            for f in dif:
                a=fA.get(f); b=fB.get(f)
                if not a or not b: per['(帧集合本身不同)']+=1; continue
                for k in a:
                    if a[k]!=b.get(k):
                        if isinstance(a[k],list):
                            for i,(x,y) in enumerate(zip(a[k],b[k])):
                                if x!=y: per[k+"["+str(i)+"]"]+=1
                        else: per[k]+=1
            print("    分叉字段×次数="+json.dumps(dict(per),ensure_ascii=False))
if MODE=='diff' or MODE=='forks':
    print("# P5b31 干预对照["+MODE+"] base="+files[0]+" iv="+files[1])
    compare(load(files[0]),load(files[1]),MODE)
    sys.exit(0)
if MODE=='chain':
    for e in chain(load(files[0])): print(e)
    sys.exit(0)
for f in files:
    print("## 统计 "+f)
    stats(load(f))
