import io
# P5c14 补丁 27：把最后两条 FAIL 收口。两处的共同点是**判据把「一跳」和「多跳」混成一类**。
#  ① N13 的观察分支写着「模型说不预测、机器却回来了＝反例」。多跳弹回（hops>0）不是反例：
#     模型说的是「行首非零 ⇒ 一跳回不来」，机器在多跳之后回来与这句律不冲突。
#     27 个 SUBROW 点全部是 hops=1（实测 retP-sObs = +1/+2/+3，正是子链的推进量）。
#     ⇒ 观察分支只在 hops==0 时判；多跳改由 G15 登记。
#  ② G10 把 ret 点路径上「不在本员节点表里」的节点全算越表。多跳点的路径本来就要经过
#     **别的表项体内**（派发头按 row&$7F 走进了那一员）。⇒ 一跳点判越表（实测 0）；
#     多跳点另立一条**正向**律：它们经过的越表节点必须全部落在「18 个表项走查 ∪ 共用段」
#     之内——多跳是走在家族内部，不是跑到随机 ROM。这条不判推进量（推进量属子链各员）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)

# ① 观察分支：只在 hops==0 时把「机器回来了」当反例
rep('''    if(judgeable&&mm.cls==="ret") LAWBAD.n13++;          /* 说不预测，机器却回来了 */''',
'''    /* 模型说的是「行首非零 ⇒ 一跳回不来」：只有**一跳**就回来才是反例。hops>0 的弹回是
     * 子链推进若干次之后走到 k0（实测 SUBROW 27 点全为 hops=1，retP-sObs=+1/+2/+3），
     * 与本律不冲突，也不由本通道预测——改由 G15 登记。*/
    if(judgeable&&mm.cls==="ret"&&mm.hops===0) LAWBAD.n13++;''')

# ② 多跳越表节点的登记量
rep('''const MULTIHOP={},MULTIHOP_DELTA={};''',
'''const MULTIHOP={},MULTIHOP_DELTA={};
/* 多跳 ret 点的路径必然经过**别的表项体内**。这些节点不算「越出本员已证节点表」（那是
 * 一跳点的判据），但另立一条正向律：越表节点必须全部落在家族节点并集（18 个表项走查
 * ∪ 头/尾/stub/k0 共用段）之内——多跳是走在家族内部，不是跑到随机 ROM。*/
let SUBPATH=0,SUBPATH_BAD=0; const SUBPATH_NODES=new Set();''')

# 家族节点并集（放在 SPAN_NODES／NODEIDX 之后，那两者要先定义）
rep('''const NODEIDX={}; for(const m of MEMBERS)
  NODEIDX[m.k]=new Map(m.pcs.concat([...SPAN_NODES]).map((p,i)=>[p,i]));''',
'''const NODEIDX={}; for(const m of MEMBERS)
  NODEIDX[m.k]=new Map(m.pcs.concat([...SPAN_NODES]).map((p,i)=>[p,i]));
const FAMILY_NODES=new Set(SPAN_NODES);
for(let k=0;k<TBL_N;k++) for(const pc of WALK[k].pcs) FAMILY_NODES.add(pc);''')

# ③ 路径判据分两类
rep('''  for(const pc of mm.pcs){ const i=NODEIDX[m.k].get(pc);
    if(i===undefined){ if(mm.cls==="ret") PATHBAD[m.k]++; } else MCOV[m.k].add(pc); }''',
'''  for(const pc of mm.pcs){ const i=NODEIDX[m.k].get(pc);
    if(i===undefined){
      if(mm.cls==="ret"&&mm.hops===0) PATHBAD[m.k]++;
      else if(mm.cls==="ret"){ SUBPATH++; SUBPATH_NODES.add(hex4(pc));
        if(!FAMILY_NODES.has(pc)) SUBPATH_BAD++; } }
    else MCOV[m.k].add(pc); }''')

# ④ G10 口径写清「一跳」，并新增 G15 多跳闸门
rep('''gate("G10-path-in-table",Object.values(PATHBAD).reduce((a,b)=>a+b,0)===0,
  "机器节点路径越出已证节点表：三员分别 "+MEMBERS.map((m)=>PATHBAD[m.k]).join("/"));''',
'''gate("G10-path-in-table",Object.values(PATHBAD).reduce((a,b)=>a+b,0)===0,
  "一跳 ret 点的路径越出「本员节点 ∪ 共用段」：三员分别 "
  +MEMBERS.map((m)=>PATHBAD[m.k]).join("/")
  +"（多跳 ret 点的越表节点读数 "+SUBPATH+" 个，另由 G15 判正向律）");
/* G15 多跳弹回的账：hops 分布＋(返回站指针 − 子指针) 差值分布公开；判的正向律只有一条
 * ——多跳点经过的越表节点必须全部在家族节点并集内。差值本身**不设判据**：推进量是子链
 * 各员交给推进尾的 adv，本通道没有对那一批表项立过语义，写判据就是拿未证的東西背书。*/
gate("G15-multihop",SUBPATH_BAD===0,
  "多跳弹回 "+Object.values(MULTIHOP).reduce((a,b)=>a+b,0)+" 点，hops 分布 "
  +JSON.stringify(MULTIHOP)+"，（返回站 $29:$2A − 子指针）分布 "+JSON.stringify(MULTIHOP_DELTA)
  +"；越表节点读数 "+SUBPATH+"（去重 "+SUBPATH_NODES.size+" 址），其中不在家族并集内的 "
  +SUBPATH_BAD+"（并集 "+FAMILY_NODES.size+" 址）");''')

# ⑤ head 里公开多跳账（golden 里要能读到，不只在闸门文本里）
rep('''  multihop:{returns:MULTIHOP,ret_minus_sub_pointer:MULTIHOP_DELTA,''',
'''  multihop:{returns:MULTIHOP,ret_minus_sub_pointer:MULTIHOP_DELTA,
    offmember_node_reads:SUBPATH,offmember_nodes:[...SUBPATH_NODES].sort(),
    offfamily_node_reads:SUBPATH_BAD,family_node_union:FAMILY_NODES.size,''')
io.open(p,"w",encoding="utf-8").write(s)
print("fix27 ok")
