import io
# P5c14 补丁 23：把补丁 22 的「别名格名单」升级成**派生律前置条件**。
# 第二个真失配（k17／ILHI 层 il=$C0）说明按格名排除是不够的：子流块种在 $00C0..$00C3，
# 正好盖掉偏移索引格 $C1 ⇒ 机器读到的 cellV 是 0 不是 3，整条派生链换轨，模型跟着机器走
# 而闭式律给不出那个址。这是「种植次序本身会覆写律的输入」的一般形态，别名只是其中一例。
# ⇒ 定义域改写成一句话：**律读到的每一格，此刻装的正是律假设的那个值**；不满足就整点转观察，
#   并且逐点归到具体是哪一句前置条件破了（这一条顺带就是能抓住 P5c13 CV_SLOTS 的那种闸门）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
def rep(old,new,n=1):
    global s
    c=s.count(old); assert c==n,("匹配 %d 处，应为 %d：%s"%(c,n,old[:70])); s=s.replace(old,new)

# ① 注释改写＋删掉按格名单
rep('''/* 闭式派生律的**输入格**：k7/k8 的偏移索引来自 $11、选腿来自 $12；k17 的索引来自 $12
 * （它根本不读 $11——X11@17 那条律就是这么来的）；三员的指针算术都用 $29:$2A。
 * 偏移索引格 `$bf,X` 是零页变址，X≥$41 页内回绕 ⇒ 种植 bf 有可能正好盖住这些输入格。
 * 盖住的那一刻机器做的是「以别名后的现场做指针算术」——实测 k8／X=$6A：`ldy $bf,X` 把 $29
 * 读成 $03，于是 `lda ($29),Y` 的基址成了 $0403，子指针落到 $040F 而不是律给出的 $0480。
 * ⇒ 派生律的定义域要写明排除这些格。排除的方式是整点转观察，**不是**把律改成读种植后的现场
 * 去追机器：那等于让 N8 两侧读同一份现场，独立对拍就没了（P5c13 的 CV_SLOTS 教训）。*/
const LAW_INPUT_CELLS={11:[0x11,0x12,0x29,0x2a],12:[0x12,0x29,0x2a]};''',
'''/* 派生律不是对任意现场都成立的，它有一句话的定义域：**律读到的每一格，此刻装的正是律
 * 假设的那个值**。种植本身是**有次序的覆写**（窗填充→标量格→$bf,X 索引格→内联格→子流块→
 * 栈），后写会盖掉先前为律准备好的格子，实测两例：
 *   ① k8／X=$6A：`ldy $bf,X` 回绕到 $29 并把它盖成 $03 ⇒ `lda ($29),Y` 的基址成了 $0403，
 *      子指针落到 $040F，而闭式律给 $0480；
 *   ② k17／il=$C0：子流块种在 $00C0..$00C3，正好盖掉索引格 $C1 ⇒ 机器读到的 cellV 是 0
 *      不是 3，偏移与内联址整条换轨。
 * 域外点整点转观察，且逐点记下是哪一句前置条件破的（G13）。**不**把律改成读种植后的现场
 * 去追机器：那等于让 N8 两侧读同一份现场，独立对拍就没了（P5c13 的 CV_SLOTS 教训）。*/''')

rep('''  const aliasBad=!!(ctx.flag&FLAG.cells)
    &&LAW_INPUT_CELLS[m.idxSrc].indexOf(cellAddr)>=0;
  return {m,X,cellAddr,cellV,y2,P,iAddr,iKind:kd,il,ih,ib,s,aliasBad,
    sKind:s===null?"io":rdKind(s)}; }
const idxOf=(m)=>m.idxSrc===11?"x11":"x12";''',
'''  return {m,X,cellAddr,cellV,y2,P,iAddr,iKind:kd,il,ih,ib,s,
    sKind:s===null?"io":rdKind(s)}; }
const idxOf=(m)=>m.idxSrc===11?"x11":"x12";
/* 派生律的前置条件（种植完成后的现场上逐句检查）。名字进 head.law_domain 与闸门文本。*/
const CLAUSE_NAMES={zp11:"偏移索引的 X 源格 $11",zp12:"选腿格／k17 的索引源 $12",
  zp29:"流指针低字节 $29",zp2a:"流指针高字节 $2A",cell:"偏移索引格 $bf,X",
  il:"内联流字节低格",ih:"内联流字节高格（pair 式）",sub:"子流块四格（行首字节在内）"};
function lawClauses(ctx,ram,d){ const bad=new Set();
  const chk=(cond,name)=>{ if(!cond) bad.add(name); };
  chk(ram[0x11]===(ctx.x11&0xff),"zp11");
  chk(ram[0x12]===(ctx.x12&0xff),"zp12");
  chk(ram[0x29]===(ctx.p29&0xff),"zp29");
  chk(ram[0x2a]===(ctx.p2a&0xff),"zp2a");
  chk(ram[d.cellAddr]===d.cellV,"cell");
  if(ctx.flag&FLAG.inline&&d.iKind==="ram"){ chk(ram[d.iAddr]===(ctx.il&0xff),"il");
    if(d.m.sub==="pair"&&d.iAddr+1<RAM_N) chk(ram[d.iAddr+1]===(ctx.ih&0xff),"ih"); }
  if(ctx.flag&FLAG.sub&&d.sKind==="ram")
    ctx.sb.forEach((v,i)=>{ if(d.s+i<RAM_N) chk(ram[d.s+i]===(v&0xff),"sub"); });
  return [...bad]; }''')

# ② 计数器
rep('''let aliasPts=0,aliasRetPts=0;''',
'''let domainPts=0,domainRetPts=0,whyBad=0;
const DOMAIN_CLAUSE={},OBS_WHY={};
const OBS_ALLOWED={domain:1,io:1,row:1,fence:1};   /* 观察点的四种有归属原因 */''')

# ③ one()：前置条件＋观察原因
rep('''  /* 派生律的定义域＝io-free ∧ 非别名域。别名点不预测也不判律：模型「要不要预测」这一步
   * 本身要看子流行首字节，而别名点上律给出的子流址并不是机器用的那个址——若改用机器在
   * $AE6A 的读数来决定预不预测，就是两侧读同一份现场。⇒ 整点转观察，只统计不打分。*/
  const lawDomain=ioFree&&!d.aliasBad;
  if(d.aliasBad){ aliasPts++; if(mm.cls==="ret") aliasRetPts++; }''',
'''  /* 定义域＝io-free ∧ 前置条件全过。域外点不预测也不判律：模型「要不要预测」这一步本身要
   * 看子流行首字节，而域外点上律给出的子流址并不是机器用的那个址——若改用机器在 $AE6A 的
   * 读数来决定预不预测，就是两侧读同一份现场。⇒ 整点转观察，只统计不打分。*/
  const clauses=lawClauses(ctx,ram,d), lawDomain=ioFree&&clauses.length===0;
  if(clauses.length){ domainPts++; if(mm.cls==="ret") domainRetPts++;
    for(const c of clauses) DOMAIN_CLAUSE[c]=(DOMAIN_CLAUSE[c]||0)+1; }''')
rep('''  let md=null,cm="",cd="",bad=[];
  if(d.aliasBad) md=null;
  else try{ md=execModel(ctx,ram); }
  catch(e){ if(/不预测/.test(e.message)) md=null;
    else if(/^IOFENCE/.test(e.message)){ md=null; ioFence++; ioFenceLast=e.message; }
    else throw e; }''',
'''  let md=null,cm="",cd="",bad=[],why="predict";
  if(clauses.length) why="domain";
  else if(!ioFree) why="io";
  else try{ md=execModel(ctx,ram); if(!md) why="row"; }
  catch(e){ if(/不预测/.test(e.message)){ md=null; why="row"; }
    else if(/^IOFENCE/.test(e.message)){ md=null; why="fence"; ioFence++; ioFenceLast=e.message; }
    else throw e; }
  if(!md){ OBS_WHY[why]=(OBS_WHY[why]||0)+1; if(!OBS_ALLOWED[why]) whyBad++; }''')
rep('  return {mm,md,cm,cd,bad}; }','  return {mm,md,cm,cd,bad,why,clauses}; }')

# ④ 层：输出码只统计预测点，观察原因逐类记
rep('''function layer(id,opt){ LAYERS.push({id,pts:0,obs:0,codes:new Set()});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx,{layer:id}); cur.pts++; cur.codes.add(r.cm);
    if(!r.md) cur.obs++;''',
'''/* 层的输出码集合**只统计预测点**：观察点走摘要字母，摘要会把两个不同现场折成同一个码，
 * 那种点上的「输出码只有 1 种」是摘要的算术不是律。观察点另按原因归类公开。*/
function layer(id,opt){ LAYERS.push({id,pts:0,obs:0,codes:new Set(),why:{}});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx,{layer:id}); cur.pts++;
    if(r.md) cur.codes.add(r.cm);
    else { cur.obs++; cur.why[r.why]=(cur.why[r.why]||0)+1; }''')

# ⑤ G11 判据
rep('''  let bad=[],lines=[];
  for(const c of chk){ const obs=byId[c.id].obs;
    /* 立律的层必须**全是预测点**：观察点走摘要字母，摘要会把两个不同现场折成同一个码，
     * 那种点上的「输出码只有 1 种」是摘要的算术，不是律。*/
    if(c.want!==null&&obs>0) bad.push(c.id+"(层内观察点 "+obs+"＞0 ⇒ 该层不可立律)");
    else if(c.want!==null&&c.codes!==c.want) bad.push(c.id+"("+c.codes+"≠"+c.want+")");
    lines.push(c.id+"="+c.codes+(c.want===null?"（只登记不判）":"（应 "+c.want+"）")
      +"[obs="+obs+"]["+c.why+"]"); }''',
'''  let bad=[],lines=[];
  for(const c of chk){ const l=byId[c.id];
    const whyTxt=Object.keys(l.why).map((w)=>w+":"+l.why[w]).join(",")||"-";
    const noWhy=Object.keys(l.why).filter((w)=>!OBS_ALLOWED[w]);
    /* 立律的层：码数只对**预测点**成立；观察点允许存在（域外／io／row≠0／IOFENCE），但必须
     * 每一类都叫得出名字——说不上为什么就不可判的点，就是判据自己的洞。*/
    if(c.want!==null&&noWhy.length) bad.push(c.id+"(观察原因无归属 "+noWhy.join(",")+")");
    if(c.want!==null&&c.codes!==c.want) bad.push(c.id+"("+c.codes+"≠"+c.want+")");
    lines.push(c.id+"="+c.codes+(c.want===null?"（只登记不判）":"（应 "+c.want+"）")
      +"[pred="+(l.pts-l.obs)+"/obs="+l.obs+" "+whyTxt+"]["+c.why+"]"); }''')

# ⑥ G2 文案＋新闸门 G13
rep('''  +"；别名域 "+aliasPts+" 点不判，其中机器仍返回 "+aliasRetPts+" 点）");''',
'''  +"；律定义域外 "+domainPts+" 点不判，其中机器仍返回 "+domainRetPts+" 点）");''')
rep('''gate("G12-d-flag-rejected",dref===1,"入口 D=1 被拒绝打分（否则十进制模式下参照机与模型都未定义）");''',
'''gate("G12-d-flag-rejected",dref===1,"入口 D=1 被拒绝打分（否则十进制模式下参照机与模型都未定义）");
/* G13 定义域闸门：域外点必须逐点归到某一句前置条件上，且只准出现声明过的那八句。
 * 「种植没把要种的种上」这类共同错误（P5c13 的 CV_SLOTS）在这里会表现为某一句的计数爆掉。*/
{ const unknown=Object.keys(DOMAIN_CLAUSE).filter((c)=>!(c in CLAUSE_NAMES));
  gate("G13-law-domain",unknown.length===0&&whyBad===0,
    "定义域外 "+domainPts+" 点，前置条件分布 "+JSON.stringify(DOMAIN_CLAUSE)
    +"（未声明的条件 "+unknown.join(",")+"）；观察原因无归属 "+whyBad
    +"；观察原因合计 "+JSON.stringify(OBS_WHY)); }''')

# ⑦ head
rep('''  alias_domain:{input_cells:{k7:"$11 $12 $29 $2A".split(" "),k17:"$12 $29 $2A".split(" ")},
    points:aliasPts,machine_returned:aliasRetPts,
    why:"偏移索引格 $bf,X 回绕盖上派生律的输入格 ⇒ 机器以别名后的现场做指针算术，闭式律不适用"},''',
'''  law_domain:{points:domainPts,machine_returned:domainRetPts,clauses:DOMAIN_CLAUSE,
    clause_names:CLAUSE_NAMES,obs_why:OBS_WHY,
    precondition:"律读到的每一格装的正是律假设的那个值；种植是有次序的覆写，后写可盖掉前写",
    note:"域外点＝机器在做「以现场为准的指针算术」，闭式律不描述它 ⇒ 整点转观察，不打分"},''')
rep('''    alias_domain:"派生律只在偏移索引格没盖上 $11/$12/$29/$2A（k17 不读 $11）时描述机器行为；"
      +"盖上时整点转观察（模型不预测、N8/N13 不判），结构律 N9/N10/N11/N12 照判",''',
'''    law_domain:"派生律只在八句前置条件全过（见 law_domain.clause_names）时描述机器行为；"
      +"域外点整点转观察（模型不预测、N8/N13 不判），结构律 N9/N10/N11/N12 照判",''')
rep('''  layer_summary:LAYERS.map((l)=>({id:l.id,pts:l.pts,obs:l.obs,codes:l.codes.size}))};''',
'''  layer_summary:LAYERS.map((l)=>({id:l.id,pts:l.pts,obs:l.obs,codes_pred:l.codes.size,
    obs_why:l.why}))};''')
io.open(p,"w",encoding="utf-8").write(s)
print("定义域前置条件化＋G13＋层输出码只数预测点 ok")
