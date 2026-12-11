#!/usr/bin/env python3
"""P5c15 生产者新增 6 · G11「无关性码种数矩阵」

这一条回答的是**反向**问题：G9 问"律读了哪些格"，G11 问"改哪些格的值会改变决策"。
两边必须对得上，但它们的口径不同源，所以这个对表有信息量。

三个设计决定：
  ① 数**决策码**（probeSig）的种数，不是 82 列全码。全码把"只把入口值搬到出口"的死值
     判成活值：实测 M41@k3 全码 64 种／决策码 1 种（k3 体内从不读 $041E,x，但 r41e 列
     跟着种植值变）。这一档之差会造出 20 多个假"活值"，G11 直接把假判据数登记出来。
  ② 声明三档：1＝死值；"vary"＝参与决策；**数字＝精确种数**。数字只在机制写死的地方用
     （某格的值原样进入 $2B/$2C/adv/写回值 ⇒ 16 个采样值必给 16 种决策），
     不是把实测抄回声明——同族里 k3 的 SB1 是 16 种而 k4 的 SB1 只有 2 种，
     因为 k4 在 cmp 之后又 sty $2B 把那个值盖掉了：这正是数字档能抓住的差别。
  ③ 两条方向判据＋一条集合恒等：
     (a) 改值能改决策 ⇒ 律必须说这一格在基准腿上被读过（抓"律读集漏读"）；
     (b) 律说读了但决策码只 1 种 ⇒ 必须在"阴影盲区"声明里，否则红（抓"律读集虚胖"）；
     (c) 盲区集合按成员逐元素相等（两个方向都不许有差额）。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
EDITS = []
def rep(old, new, n=1): EDITS.append((old, new, n))
def apply_edits():
    global src
    for old, new, n in EDITS:
        assert src.count(old) == n, ("锚点命中 %d 次（应 %d）：%s" % (src.count(old), n, old[:70]))
    for old, new, n in EDITS: src = src.replace(old, new, n)

# ① 层记录决策码种数（别名污染点摘出去，另由 G15 公开）
rep("""function layer(id){ LAYERS.push({id,pts:0,obs:0,codes:new Set(),advs:new Set(),why:{}});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx); cur.pts++;
    if(r.md){ cur.codes.add(r.cm); cur.advs.add(hex(r.mm.adv)); }""",
    """function layer(id){ LAYERS.push({id,pts:0,obs:0,codes:new Set(),decodes:new Set(),
    clobPts:0,advs:new Set(),why:{}});
  const cur=LAYERS[LAYERS.length-1];
  return (ctx)=>{ const r=one(ctx); cur.pts++;
    if(r.md){ cur.codes.add(r.cm); cur.advs.add(hex(r.mm.adv));
      /* 种植互撞的点上"改这一格"必然连带别的格 ⇒ 不进决策码种数（G15 单独公开它）*/
      if(r.mm.clob.length) cur.clobPts++;
      else cur.decodes.add(probeSig(r.mm)); }""")

# ② G11 本体，插在 G18 之前
rep("""/* ── G18 判据可证伪性 ──────────────────────────────────────────────────────────""",
    r"""/* ── G11 无关性码种数矩阵（决策码口径）──────────────────────────────────────
 * ★"这一格只 1 种"≠"这一员从不读它"：层只从**基准腿**扫，腿相关字段（k4 的 SB3/SB5、
 *   k3 的 SB2/SB4/SB5）在别的腿上照读——完整读集看 G9。本闸门判的是
 *   "在基准腿上改这个格的值，决策变不变"，与 G9 的"这条腿读没读"是两条独立口径。*/
const LAYER_CLASS={X11:"zp11",X12:"zp12",BF:"bf",M41:"m41",S43:"s43",S4A:"s4a",S3E:"s3e",
  V6A:"v6a",V6B:"v6b",P29:"zp29",P2A:"zp2a",SB0:"st0",SB1:"st1",SB2:"st2",SB3:"st3",
  SB4:"st4",SB5:"st5",SB6:"st6",SB7:"st7"};
/* 声明表：1＝死值／"vary"＝参与决策／数字＝精确种数（机制写死才敢写死）／null＝只登记。
 * 数字档的机制：SB0@4＝$2C←流[0]；SB1@1＝adv←流[1]；SB1@2、SB1@3＝$2B←流[1]；
 * SB3@3、SB4@4＝写回值←流[Y]；SB5@1＝$2B←减数＝流[5]。SB1@4 只有 2 种＝cmp 之后
 * `sty $2B` 把那个值盖掉了，只剩比大小的结果活下来——k3/k4 同族而数字不同，就是这里。*/
const G11_DECL={
  ADV:{1:1,2:1,3:1,4:1}, XIN:{1:1,2:1,3:1,4:1}, YIN:{1:1,2:1,3:1,4:1},
  XY:{1:1,2:1,3:1,4:1}, SP:{1:1,2:1,3:1,4:1}, JUNK:{1:1,2:1,3:1,4:1},
  PG:{1:1,2:1,3:1,4:1}, STAT:{1:4,2:4,3:8,4:8},
  X11:{1:"vary",2:"vary",3:"vary",4:"vary"}, X12:{1:1,2:1,3:1,4:1},
  BF:{1:"vary",2:1,3:1,4:1}, M41:{1:"vary",2:"vary",3:1,4:1},
  S43:{1:1,2:1,3:"vary",4:"vary"}, S4A:{1:1,2:1,3:"vary",4:"vary"},
  S3E:{1:1,2:1,3:"vary",4:"vary"}, V6A:{1:1,2:1,3:1,4:"vary"},
  V6B:{1:1,2:1,3:1,4:"vary"}, POL:{4:4},
  SB0:{1:1,2:1,3:1,4:16}, SB1:{1:16,2:16,3:16,4:"vary"},
  SB2:{1:1,2:1,3:1,4:1}, SB3:{1:1,2:1,3:16,4:1},
  SB4:{1:1,2:1,3:1,4:16}, SB5:{1:16,2:1,3:1,4:1},
  SB6:{1:1,2:1,3:1,4:1}, SB7:{1:1,2:1,3:1,4:1},
  P29:{1:1,2:1,3:1,4:1}, P2A:{1:1,2:1,3:1,4:1},
  ALIAS:{1:"vary",2:"vary",3:"vary",4:"vary"}, ALIAS2:{1:1,2:1,3:1,4:1}};
/* 基准腿上"这员读了哪些格"由**律自己**说（G9 用的是机器证实的读集，两份口径不同源）。*/
const BASEREAD={};
for(const m of MEMBER_SPEC){ const ctx=BASEOF(m.k);
  const ram=Uint8Array.from(new Uint8Array(RAM_N)); const pl=plant(ram,ctx);
  const law=lawRoute(ctx,ram,0); const rs=new Set(law.reads); const rc=new Set();
  for(const [cls,e] of pl.intend) if(rs.has(e[0])) rc.add(cls);
  BASEREAD[m.k]={reads:[...rc].sort(),leg:law.leg,y:law.y}; }
/* 阴影盲区：读了，但决策码只 1 种——**种植跟着址走**，改指针等于把整块值一起搬走，
 * 主网格这种"改值"根本改不到它真正看的那格。要判这类格活不活只有 G9 的阴影种植。*/
const CARRIED={1:["zp12","zp29","zp2a"],2:["zp29","zp2a"],3:["zp29","zp2a"],
  4:["zp12","zp29","zp2a"]};
const G11_ROWS=[],G11_BAD=[]; let G11_FULLMIS=0;
{ const by={};
  for(const l of LAYERS){ const at=l.id.lastIndexOf("@");
    const base=l.id.slice(0,at), k=+l.id.slice(at+1); (by[base]=by[base]||{})[k]=l; }
  for(const lay of Object.keys(by).sort()){ const decl=G11_DECL[lay];
    if(!decl){ G11_BAD.push("层 "+lay+" 没进声明表（新增层必须同时登记预期，否则等于没判）");
      continue; }
    for(const k of Object.keys(by[lay]).map(Number).sort()){ const l=by[lay][k], d=decl[k];
      if(d===undefined){ G11_BAD.push(lay+"@k"+k+" 声明表里没有这个成员"); continue; }
      let okg=false;
      if(d===null) okg=true;
      else if(d===1) okg=(l.decodes.size===1);
      else if(d==="vary") okg=(l.decodes.size>1);
      else okg=(l.decodes.size===d);
      if(!okg) G11_BAD.push(lay+"@k"+k+" 声明 "+JSON.stringify(d)+" 实测决策码 "
        +l.decodes.size+" 种（全码 "+l.codes.size+"）");
      if(l.codes.size>1&&l.decodes.size===1) G11_FULLMIS++;
      G11_ROWS.push({layer:lay,k,dec:l.decodes.size,full:l.codes.size,clob:l.clobPts,
        pts:l.pts,obs:l.obs,decl:d,ok:okg});
      const cls=LAYER_CLASS[lay];
      if(cls){ const read=BASEREAD[k].reads.includes(cls);
        if(l.decodes.size>1&&!read) G11_BAD.push(lay+"@k"+k+" 决策码 "+l.decodes.size+
          " 种但律说基准腿不读 "+cls+"（律的读集漏读，或有第三条路径）");
        if(l.decodes.size===1&&read&&!CARRIED[k].includes(cls))
          G11_BAD.push(lay+"@k"+k+" 律说基准腿读了 "+cls+" 但决策码只 1 种，"+
            "又不在阴影盲区声明里（律的读集虚胖）"); } } }
  for(const m of MEMBER_SPEC){ const live=[];
    for(const lay of Object.keys(LAYER_CLASS)){ const l=(by[lay]||{})[m.k];
      if(!l) continue;
      if(BASEREAD[m.k].reads.includes(LAYER_CLASS[lay])&&l.decodes.size===1)
        live.push(LAYER_CLASS[lay]); }
    const want=CARRIED[m.k].slice().sort();
    if(want.join()!==live.sort().join()) G11_BAD.push("k"+m.k+" 阴影盲区集合实测["
      +live.sort().join()+"] ≠ 声明["+want.join()+"]"); } }
gate("G11-independence-matrix",G11_BAD.length===0,
  "无关性矩阵（口径＝决策码种数，不是 82 列全码）：层×成员 "+G11_ROWS.length+
  " 格，违例 "+G11_BAD.length+" "+JSON.stringify(G11_BAD.slice(0,8))+
  "；若按全码数种数会把 "+G11_FULLMIS+" 格死值判成活值（例 M41@k3 全码 64 种／决策码 1 种）"+
  "；读数 "+G11_ROWS.map((r)=>r.layer+"@k"+r.k+"="+(r.decl===null?"reg":JSON.stringify(r.decl))
    +"/"+r.dec+(r.clob?("+c"+r.clob):"")).join(" ")+
  "；基准腿读集（律侧）"+JSON.stringify(BASEREAD)+"；阴影盲区声明 "+JSON.stringify(CARRIED));
/* ── G18 判据可证伪性 ──────────────────────────────────────────────────────────""")
apply_edits()
after = hashlib.sha256(src.encode()).hexdigest()
assert before != after, "空操作：改前改后同一个 sha256（fix15 教训）"
p.write_text(src)
print("add6（G11 无关性码种数矩阵）")
print("  before sha256=" + before)
print("  after  sha256=" + after)
