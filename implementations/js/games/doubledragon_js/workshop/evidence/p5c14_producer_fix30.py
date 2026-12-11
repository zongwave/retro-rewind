import io
# P5c14 补丁 30：跨通道闸门 G16（只读**已入库**的 P5c13 live tape，不改它）。
#   P5c13 那条通道逐站记录了 k0 每次 rts 的**弹回去向**（xtgt），三带合计
#   $AE38=311／$B12C=284／$AFEA=51。本通道说「k0 是记录流唯一终止者，嵌套返回恰落在
#   本员 jsr+3」⇒ 若那 646 次弹回的去向**全部**落在
#     {$AE38＝k0 被直接派发时弹回扫描环} ∪ {三员返回站 $AFEA／$B043／$B12C}
#   之内，两条通道就在同一批实战事件上接上了；出现任何第四个去向就是本通道的反例。
#   只判「去向集合」，不判次数——次数属那条通道的观测带覆盖（k8 的 $B043 三带 0 次）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)
rep('''/* ── 输出 ───────────────────────────────────────────────────────────────────── */''',
'''/* G16 跨通道：读 P5c13 那条通道**已入库**的 live tape（只读，不改它、不从它取现场）。
 * 归属仍归那条通道（它是实战事件的采集者），本通道只用它验一件事：
 * k0 弹回去向的**集合**是否恰好＝{直接派发的出口站} ∪ {三员返回站}。*/
const CROSS_SRC=arg("--cross",path.join(W,"tapes","dd2_rowhandler_live_v1.jsonl"));
const K0_DIRECT="ae38";                     /* k0 被直接派发时 rts 弹回的地方（扫描环侧）*/
const RETURN_SITES={}; for(const m of MEMBERS) RETURN_SITES[hex4(m.ret)]=m.k;
let crossN=0,crossBad=[],crossCnt={};
if(fs.existsSync(CROSS_SRC)){
  for(const line of fs.readFileSync(CROSS_SRC,"utf8").split("\\n")){
    if(!line.trim()) continue; let o=null; try{ o=JSON.parse(line); }catch(e){ continue; }
    if(!o||o.t!=="site"||o.k!==0) continue;
    const v=o.obs&&o.obs.xtgt; if(v===undefined||v===null) continue;
    crossN++; crossCnt[v]=(crossCnt[v]||0)+1;
    if(v!==K0_DIRECT&&!(v in RETURN_SITES)) crossBad.push(hex5(v)); }
  gate("G16-cross-channel",crossN>0&&crossBad.length===0,
    "实战 k0 弹回 "+crossN+" 次，去向 "+JSON.stringify(crossCnt)
    +"（应只落在 "+K0_DIRECT+"＝直接派发 ∪ 三员返回站 "
    +Object.keys(RETURN_SITES).map((a)=>a+"(k"+RETURN_SITES[a]+")").join("/")
    +"）；集合外去向 "+crossBad.length+" 个 ["+crossBad.slice(0,6).join(" ")+"]"
    +"；来源 "+CROSS_SRC.replace(W+"/","")); }
else gate("G16-cross-channel",false,"跨通道输入缺失 "+CROSS_SRC.replace(W+"/","")
  +"（该文件是已入库的 P5c13 产物；缺它这条闸门无从判，不许默默跳过）");
/* ── 输出 ───────────────────────────────────────────────────────────────────── */''')
rep('''  gates:G,points,mismatch:fails.length,obs_only:obsOnly,io_fence:ioFence,store_merge:storeMerge,''',
'''  cross_channel:{src:CROSS_SRC.replace(W+"/",""),k0_return_reads:crossN,
    outside_return_sites:crossBad,direct_exit:K0_DIRECT,
    return_sites:Object.fromEntries(Object.entries(RETURN_SITES).map(([a,k])=>[a,"k"+k])),
    note:"去向**集合**是跨通道判据；次数属那条通道的观测带（$B043＝k8 三带 0 次，不判\"k8 不嵌套\"）"},
  gates:G,points,mismatch:fails.length,obs_only:obsOnly,io_fence:ioFence,store_merge:storeMerge,''')
io.open(p,"w",encoding="utf-8").write(s)
print("fix30 ok")
