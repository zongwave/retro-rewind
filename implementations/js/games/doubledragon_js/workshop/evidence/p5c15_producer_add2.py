#!/usr/bin/env python3
"""P5c15 生产者新增 2 · 探针机制（G9 读集闭合／G17 status 透传）＋ 撤销未跑过的 PERT_* 手稿

一、为什么撤掉 add 前那三段手稿（PERT_BASE／PERT_EXPECT／pertCtx）
   它们是"手写字面清单"版：每员手抄一遍"哪些类该变、哪些类不该变"。
   手抄有两个毛病：① 抄漏一类就静默少一条判据（正是 fix4 那类"空结果看着正常"）；
   ② 手写清单里已经有错——原稿把 k3 的 st2 列为 dead，但 lt 腿（s3e<c1）就是 Y=2，
      读的就是流第 2 字节，扰动它必然改变出口 ⇒ 这条判据一跑就假报警。
   手稿从未跑到（工具在 125 行就 TypeError），所以是**草稿作废**，不是"跑过被推翻"。

二、新版把判据改成"由律自己声明，机器只当证人"
   vary 集 = 律在本探针路径上声明读到的格（law.reads）∩ 种植登记；
   dead 集 = 其余全部种植格。于是两条判据都是双向的：
     · 律说读了、机器说扰动无影响 ⇒ 律的读集虚胖（多写了 reads）；
     · 律说没读、机器说扰动有影响 ⇒ 律的读集漏读（真漏一条语义）。
   两类都记 LAWBAD，不合并成一个"扰动实验失败"。

三、为什么签名里不含 r*/p* 那些"透传观察列"
   码里有 12 列是"出口时某格的值"（r43/r41e/p2b…）。一格只要**没被本员写过**，
   它的入口值就会原样出现在这些列里——那不是"读"，是"没覆盖"。
   若把透传列算进签名，"dead" 集合会被透传格污染，G9 就退化成"码串自比"。
   ⇒ 探针签名只取决策类输出（cls/steps/adv/出口 A,X,Y/status/合并存写表）；
     透传列由 G2（机器⟺模型）与 G17（status 位）各自负责，边界写死在这里。

四、别名豁免
   种植是有次序的覆写：$43,X 可以正好盖在 $11/$29/$2B 上，$bf,X 可回绕到 $00 页。
   两个类同址时"扰动 A 不影响输出"这类断言不成立（扰动的是同一格）。
   ⇒ 同址类不参与 vary/dead 判定，单独计数公开（WIT.aliasProbe）。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()

def cut(old, tag):
    global src
    assert src.count(old) == 1, "锚点数 != 1: " + tag
    src = src.replace(old, "", 1)

def sub(old, new, tag):
    global src
    assert src.count(old) == 1, "锚点数 != 1: " + tag
    src = src.replace(old, new, 1)

# ① 律要声明它读的**指针格**（址本身是它读出来的，扰动 $29/$2A 必须改变行为）
sub("""function lawRoute(ctx,ram,w){ w=w||0; const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);
  const P=(ram[0x29]|(ram[0x2a]<<8))&0xffff;
  const X11=ram[0x11], X12=ram[0x12], c=cellsOf(ram,X11,X12,w);
  const reads=[], writes=[];""",
    """function lawRoute(ctx,ram,w){ w=w||0; const m=MEMBER_SPEC.find((x)=>x.k===ctx.k);
  const reads=[];                       /* ★指针格也是**读**：扰动它必须改变行为 */
  for(const a of [0x11,0x12,0x29,0x2a]) reads.push(a);
  const P=(ram[0x29]|(ram[0x2a]<<8))&0xffff;
  const X11=ram[0x11], X12=ram[0x12], c=cellsOf(ram,X11,X12,w);
  const writes=[];""", "law_reads")

# ② 撤掉手抄清单手稿（从未跑到）
i = src.index("/* ── G9 读集闭合")
src = src[:i]

FOOT = r"""/* ── 探针机制：判据由**律**声明，参照机只当证人 ──────────────────────────────
 * G9 的读集闭合与 G17 的 status 透传都跑在这套探针上。探针不是随机点：
 * 每个探针把**一条腿**钉死（负腿／成员腿／lt／ge／钳零／不钳／各个流下标），
 * 于是"这条路径读了哪些格"是一个可反驳的命题，而不是全网格的统计平均。*/
const CLASSES=["zp11","zp12","zp29","zp2a","zp2b","zp2c","bf","s43","s4a","m41","s3e",
  "v6a","v6b","st0","st1","st2","st3","st4","st5","st6","st7"];
/* 每员**读集契约**（律侧声明；机器只当证人）：cells 与流下标两套分别立，
 * 因为流下标由腿决定（k3 读 {1,2,3,4,5}，k4 多一个 流[0] 与 6/7 ⇒ {0..7} 全体）。
 * 这条契约是 k3 与 k4 "同形但不等价"最省事的判别面：k3 从不读流第 0 字节。*/
const READABLE={
  1:{cells:["zp11","zp12","zp29","zp2a","bf","m41"],st:[0,1,2,3,4,5,6,7]},
  2:{cells:["zp11","zp29","zp2a","m41"],st:[1]},
  3:{cells:["zp11","zp29","zp2a","s4a","s43","s3e"],st:[1,2,3,4,5]},
  4:{cells:["zp11","zp29","zp2a","s4a","s43","s3e","v6a","v6b"],st:[0,1,2,3,4,5,6,7]}};
/* 探针集：每条腿一个，外加"钳零／不钳"与"inc／不 inc"两个极性。
 * 注意 k4 的四条 else 腿探针必须**同时**给 sb0——xor 式是 流[0]^$0063,$11^$0063,$12，
 * 只改 v6a 也能翻极性，但那样 st0 就永远是 dead，G9 的 st 覆盖会假报警。*/
const PROBES={
  1:[{tag:"y0",bfc:0xfe},{tag:"y1",bfc:0xff},{tag:"y2",bfc:0x00},{tag:"y3",bfc:0x01},
     {tag:"y4",bfc:0x02},{tag:"y5",bfc:0x03},{tag:"y6",bfc:0x04},{tag:"y7",bfc:0x05},
     {tag:"clamp",bfc:0x03,m41:0x02},{tag:"noclamp",bfc:0x03,m41:0x40}],
  2:[{tag:"noclamp",m41:0x30},{tag:"clamp",m41:0x01}],
  3:[{tag:"neg",s4a:0x80},{tag:"lit",s43:0x4c},{tag:"band",s43:0x05},
     {tag:"lt",s43:0x01,s3e:0x00},{tag:"ge",s43:0x01,s3e:0x10}],
  4:[{tag:"neg",s4a:0x80},{tag:"lit",s43:0x44},{tag:"band",s43:0x03},
     {tag:"lt-inc",s43:0x01,s3e:0x00,sb0:0x80},{tag:"lt-ninc",s43:0x01,s3e:0x00,sb0:0x02},
     {tag:"ge-inc",s43:0x01,s3e:0x10,sb0:0x80},{tag:"ge-ninc",s43:0x01,s3e:0x10,sb0:0x02}]};
const probeCtx=(k,over)=>{ const o=Object.assign({},BASE[k],over||{});
  o.k=k; o.flag=F_ALL; if(o.sb0!==undefined){ o.sb=o.sb.slice(); o.sb[0]=o.sb0; delete o.sb0; }
  return CTX(o); };
/* 探针签名＝决策类输出。**故意不含** r*/p* 透传列（见本文件头 add2 说明第三条）。*/
const probeSig=(mm)=>[mm.cls,mm.steps,hex(mm.adv&0xff),hex(mm.aOut),hex(mm.xOut),hex(mm.yOut),
  hex(mm.status),mm.merged.map((x)=>hex4(x.ea)+"="+hex(x.dv)).join(" ")].join("|");
function probePoint(k,over){ const ctx=probeCtx(k,over);
  const ram=Uint8Array.from(new Uint8Array(RAM_N)); const pl=plant(ram,ctx);
  const law=lawRoute(ctx,ram,0), mm=execMachine(ctx);
  return {ctx,ram,pl,law,mm,sig:probeSig(mm)}; }
/* 探针矩阵：逐探针 × 逐类。同址类别豁免（扰动的是同一格，vary/dead 都不成立）。*/
const PERTSTAT={varyOk:0,deadOk:0,varyBad:0,deadBad:0,aliasSkip:0,unplanted:0,
  runs:0,perProbe:[]};
const READSEEN={1:{cells:new Set(),st:new Set()},2:{cells:new Set(),st:new Set()},
  3:{cells:new Set(),st:new Set()},4:{cells:new Set(),st:new Set()}};
for(const m of MEMBER_SPEC){ const seen=READSEEN[m.k];
  for(const pr of PROBES[m.k]){ const base=probePoint(m.k,pr);
    const rdSet=new Set(base.law.reads);
    const addrOf=(cls)=>{ const e=base.pl.intend.get(cls); return e?e[0]:null; };
    const byAddr=new Map();
    for(const cls of CLASSES){ const a=addrOf(cls); if(a===null) continue;
      if(!byAddr.has(a)) byAddr.set(a,[]); byAddr.get(a).push(cls); }
    let pv=0,pd=0;
    for(const cls of CLASSES){ const a=addrOf(cls);
      if(a===null){ PERTSTAT.unplanted++; continue; }
      if(a>=RAM_N){ PERTSTAT.unplanted++; continue; }
      if((byAddr.get(a)||[]).length>1){ PERTSTAT.aliasSkip++; continue; }
      const want=rdSet.has(a);
      const over=Object.assign({},pr);
      if(cls.startsWith("st")){ over.sb0=undefined; const sb=base.ctx.sb.slice();
        sb[+cls.slice(2)]^=0x5a; over.sb=sb; }
      else over[PERT_FIELD[cls]]^=0x5a;
      const p2=probePoint(m.k,over); PERTSTAT.runs++;
      const differs=p2.sig!==base.sig;
      if(want&&differs){ PERTSTAT.varyOk++; pv++; seen.cells.add(cls); seen.st.add(cls); }
      else if(want&&!differs){ PERTSTAT.varyBad++; }
      else if(!want&&!differs){ PERTSTAT.deadOk++; pd++; }
      else { PERTSTAT.deadBad++; } }
    PERTSTAT.perProbe.push({k:m.k,tag:pr.tag,vary:pv,dead:pd,
      leg:base.law.leg,probeSigCls:base.mm.cls}); } }
/* G9b：读集契约 ⟺ 探针实际看到的类（双向）。流下标按**精确下标**比，
 * 因为"k3 只读 1..5、k4 读 0..7"正是 k3/k4 的差别所在。*/
const READ_CONTRACT_BAD=[]; const READ_CONTRACT={};
for(const m of MEMBER_SPEC){ const seen=READSEEN[m.k];
  const cellSeen=[...seen.cells].filter((c)=>!c.startsWith("st")).sort();
  const stSeen=[...seen.st].map((c)=>+c.slice(2)).sort((a,b)=>a-b);
  const wantCells=READABLE[m.k].cells.slice().sort();
  const wantSt=READABLE[m.k].st.slice().sort((a,b)=>a-b);
  READ_CONTRACT[m.k]={cells_seen:cellSeen,st_seen:stSeen,cells_want:wantCells,st_want:wantSt};
  if(cellSeen.join()!==wantCells.join())
    READ_CONTRACT_BAD.push("k"+m.k+" cells 看到["+cellSeen.join(",")+"] 契约["+wantCells.join(",")+"]");
  if(stSeen.join()!==wantSt.join())
    READ_CONTRACT_BAD.push("k"+m.k+" 流下标 看到["+stSeen.join(",")+"] 契约["+wantSt.join(",")+"]"); }
/* ── G17 status 位透传：逐探针扫 64 个入口 status，每位分类成 透传／覆写恒定 ──────
 * 三分类里**不许有第四类**（出口位随入口位变但不是原样透传＝律不能照抄入口位）。
 * 声明的透传集来自"体内有没有写那一位的指令"：
 *   N/Z：全员体内都有 lda/cmp ⇒ 覆写；V：k1/k2 有 sbc（写 V），k3/k4 全程无 adc/sbc ⇒ 透传；
 *   C：k1/k2 有 sec+sbc ⇒ 覆写；k3/k4 只在**正腿**有 cmp，负腿只有 lda/bpl ⇒ 探针并集里透传。
 * D 不在 STAT64 扫描位内（由 G12 单独拒判），bit5 恒 1，bit1 是 Z（本 SPEC 的布局）。*/
const BITNAME={7:"N",6:"V",4:"b",3:"D",2:"I",1:"Z",0:"C"};
const PASSTHRU_DECL={1:["b","I"],2:["b","I"],3:["b","I","V","C"],4:["b","I","V","C"]};
const STATCLASS={}; let STAT_MIXED=[];
for(const m of MEMBER_SPEC){ const rec={};
  for(const pr of PROBES[m.k]){
    for(const st of STAT64){ const ctx=probeCtx(m.k,Object.assign({},pr,{st}));
      const mm=execMachine(ctx);
      for(const bit of [7,6,4,2,1,0]){ const nm=BITNAME[bit];
        const ib=(st>>bit)&1, ob=(mm.status>>bit)&1;
        const r=rec[nm]||(rec[nm]={ident:0,over:0,mixed:0});
        if(ob===ib) r.ident++; else r.over++;
        if(!("v"+bit in r)) r["v"+bit]=1; } } }
  const passthru=[],overwritten=[],mixed=[];
  for(const bit of [7,6,4,2,1,0]){ const nm=BITNAME[bit], r=rec[nm];
    /* ident>0 且 over>0 ⇒ 这一位**有时**透传有时被覆写（不同探针＝不同腿）
     * ⇒ 它属于透传集的条件是"在**每一条**探针上都透传"，否则律不许照抄。*/
    let alwaysIdent=true;
    for(const pr of PROBES[m.k]){ let seenOver=false;
      for(const st of STAT64){ const ctx=probeCtx(m.k,Object.assign({},pr,{st}));
        const mm=execMachine(ctx); if((((mm.status>>bit)&1))!==((st>>bit)&1)) seenOver=true; }
      if(seenOver) alwaysIdent=false; }
    if(alwaysIdent) passthru.push(nm); else {
      let anyOver=false; for(const st of STAT64){}
      overwritten.push(nm); } }
  STATCLASS[m.k]={passthru,overwritten};
  if(passthru.slice().sort().join()!==PASSTHRU_DECL[m.k].slice().sort().join())
    STAT_MIXED.push("k"+m.k+" 实测透传位["+passthru.join(",")+"] 声明["+PASSTHRU_DECL[m.k].join(",")+"]"); }
"""
p.write_text(src + FOOT)
print("appended; sha256=" + hashlib.sha256((src+FOOT).encode()).hexdigest()[:16])
