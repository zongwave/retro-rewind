#!/usr/bin/env python3
"""P5c15 生产者新增 3 · 闸门 G0..G10（静态自证＋三份实现互对＋闭式律六条）

本批三份实现，互不复用，闸门按"哪两份在比"分层：
  G0        静态自证（判别式在本工具内**重新算一遍**，与已入库的 arithshape 同结论才算立论成立）
  G1/G10    参照机自己的账（节点覆盖双向、分支两条出边、路径不出体、出口类）
  G2        参照机 ⟺ 受限指令级模型（82 列逐字符）
  G3..G8    参照机 ⟺ 闭式律（数值／腿／写面／adv／流下标／xor 极性）
  G9        参照机 ⟺ 律声明的读集（扰动矩阵，判据来自律，机器只当证人）
G11..G18 在 add4：无关性／拒判／定义域／变址口径／别名／跨通道／status 位／可证伪性。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
FOOT = r"""/* ── 闸门 ───────────────────────────────────────────────────────────────────── */
const G=[]; const gate=(id,ok,note)=>{ G.push({id,ok,note}); return ok; };
/* G0 静态自证。判别式**在本工具里重新算一遍**（不是抄 arithshape 的结论）：
 * 本工具的 walk 遇到 jsr 就停（jsr 那条指令本身进节点集），
 * arithshape 的 walk 越过 jsr 续走——两版对"体内有没有 jsr"必须给同一个答案，
 * 否则四员的立论就只有一份证据。 */
const DISC=[]; for(let k=0;k<TBL_N;k++){ const w=walk(TBL_ENTRY[k]);
  let hasJsr=false; const refs=new Set();
  for(const pc of w.pcs){ const o=decode(pc); if(o.mn==="jsr") hasJsr=true;
    if((o.md==="A"||o.md==="B")&&(o.addr===0x03e7||o.addr===0x041e)) refs.add(hex4(o.addr)); }
  DISC.push({k,nodes:w.pcs.length,hasJsr,rts:w.pcs.some((pc)=>decode(pc).mn==="rts"),
    refs:[...refs].sort(),hit:!hasJsr&&refs.size>0}); }
const DISC_SEL=DISC.filter((d)=>d.hit).map((d)=>d.k);
const WHITELIST=new Set("10 18 29 30 38 45 4c 5d 75 84 85 90 95 9d a0 a4 a6 a8 a9 b0 b1 b5 bd"+
  " c5 c8 c9 e5 e6 f0".split(" "));
const OPS_OUTSIDE=OPS_USED.filter((mn)=>!OFF_OK({mn}));
const OPS_OUTSIDE_OP=OPS_USED.map((mn)=>SPEC.findIndex((e)=>e.split(",")[0]===mn))
  .filter((op)=>op>=0&&!WHITELIST.has(hex(op)));
gate("G0-static-census",
  TBL_DOUBLE_BAD===0&&DISC_SEL.join()===MEMBER_IDS.join()&&SCAN0363===0&&SCAN0063===4
  &&SCANZP63===0&&OPS_OUTSIDE.length===0&&OPS_OUTSIDE_OP.length===0
  &&MEMBERS_LIT.join()==="76,68,24,13",
  "表双读数失配 "+TBL_DOUBLE_BAD+"；判别式（体内无 jsr ∧ 绝对变址引用命中 $03E7|$041E）"+
  "本工具重算选出 ["+DISC_SEL.join()+"]（应 ["+MEMBER_IDS.join()+"]，与已入库 arithshape 同读数）"+
  "；全家族窗 $0363 作数据操作数 "+SCAN0363+" 处（应 0＝P5c13 那条引用面写法在此否证）"+
  "／$0063 "+SCAN0063+" 处（应 4）／零页 $63 "+SCANZP63+" 处（应 0）；"+
  "四员用到的助记符越出本通道 OFF_OK 白名单 "+OPS_OUTSIDE.length+" 个 ["+OPS_OUTSIDE.join(" ")+"]"+
  "，越出 28 操作码白名单 "+OPS_OUTSIDE_OP.length+" 个；成员判定字面量 "+MEMBERS_LIT.join(","));
/* G1 节点覆盖双向＋分支两条出边：静态说有的节点，机器必须真走过；
 * 机器走过的节点，静态必须登记过（否则节点集不是轨迹的包络）。*/
{ let unvisited=[],offPath=[],edgeMiss=[];
  for(const m of MEMBER_SPEC){ for(const pc of m.pcs) if(!MCOV[m.k].has(pc)) unvisited.push("k"+m.k+" "+hex4(pc));
    for(const pc of MCOV[m.k]) if(!m.nodeSet.has(pc)) offPath.push("k"+m.k+" "+hex4(pc));
    for(const b of m.br){ const e=BREDGE[m.k].get(hex(b.pc,4))||[0,0];
      if(!e[0]||!e[1]) edgeMiss.push("k"+m.k+" "+hex4(b.pc)+":"+b.mn+"["+e.join("/")+"]"); } }
  gate("G1-machine-coverage",unvisited.length===0&&offPath.length===0&&edgeMiss.length===0,
    "静态节点未被机器走过 "+unvisited.length+" ["+unvisited.slice(0,8).join(" ")+"]；"+
    "机器走过但静态未登记 "+offPath.length+" ["+offPath.slice(0,6).join(" ")+"]；"+
    "缺一条出边的分支站 "+edgeMiss.length+" ["+edgeMiss.slice(0,8).join(" ")+"]"+
    "（分支站合计 "+MEMBER_SPEC.reduce((a,m)=>a+m.br.length,0)+" 个）"); }
gate("G2-machine-vs-model",fails.length===0,
  "逐点参照机⟺受限模型（"+CODE_W+" 列逐字符）："+(points-obsOnly)+" 点判定，失配 "+fails.length+
  "；观察点 "+obsOnly+"（归属分布 "+JSON.stringify(OBS_WHY)+"，无归属 "+whyBad+
  "）；两份独立实现连『能不能算』都不一致的点 "+LAWBAD.domain);
gate("G3-clamp-sub-law",LAWBAD.clamp===0&&WIT.clamp>0&&WIT.noclamp>0,
  "钳零减式（$041E,x − 流字节：无借位保值、有借位取 0）：违例 "+LAWBAD.clamp+
  "，证人 钳零 "+WIT.clamp+"／不钳 "+WIT.noclamp+"（两腿都必须有证人，缺一腿＝只验了一半）");
gate("G4-member-set-law",LAWBAD.member===0&&Object.keys(WIT.lit).length===4
  &&Object.keys(WIT.band).length===3&&WIT.outside>0,
  "成员判定律（($43,x&$7F) ∈ 字面量集{4C,44,18,0D} ∪ 带[3,6)）：违例 "+LAWBAD.member+
  "；字面量证人 "+JSON.stringify(WIT.lit)+"（应四个字面量各有）；带内证人 "+JSON.stringify(WIT.band)+
  "（应 3/4/5 三个）；带外证人 "+WIT.outside+"（必须 >0，否则带边界从未被否定过）");
gate("G5-stream-index-law",LAWBAD.streamIdx===0&&Object.keys(WIT.yset).length===9,
  "流字节索引律（写回值＝流第 Y 字节，Y 由腿定：k3 {2,3,4,5}／k4 {2,3,4,5,6,7}）：违例 "+
  LAWBAD.streamIdx+"；Y 取值证人 "+JSON.stringify(WIT.yset)+"（应 4+5=9 个 k:Y 组合）");
gate("G6-xor-sign-law",LAWBAD.xorsign===0&&WIT.xsign["-pos"]>0&&WIT.xsign["-neg"]>0,
  "k4 的 xor-符号律（bit7( 流[0] ^ $0063,$11 ^ $0063,$12 ) 决定要不要 inc $2B ⇒ Y=3/5 或 2/4）："+
  "违例 "+LAWBAD.xorsign+"；两个极性的证人 "+JSON.stringify(WIT.xsign)+
  "（$"+hex4(INC_SITE)+" 执行 ⟺ 腿以 -pos 结尾，双向都要有证人）");
gate("G7-adv-source-law",LAWBAD.adv===0,
  "adv 来源律（k1＝流第 1 字节＝**数据**；k2/k3/k4＝ROM 字面量 #$02/#$06/#$08 且四腿同值）："+
  "违例 "+LAWBAD.adv+"；k1 的 adv 种数判据见 G11 的 SB1@1 层");
gate("G8-store-face",LAWBAD.face===0&&storeFaceBad===0&&faceOverflow===0,
  "写面闭合：律算的存写表 ⟺ 机器逐点，违例 "+LAWBAD.face+"；模型与机器写面不一致 "+storeFaceBad+
  " 点；预测点写面超出 "+FACE_SLOTS+" 格 "+faceOverflow+" 点（超出＝抛，不静默截断）");
gate("G9-read-set-closure",
  PERTSTAT.varyBad===0&&PERTSTAT.deadBad===0&&READ_CONTRACT_BAD.length===0,
  "读集闭合：扰动矩阵跑 "+PERTSTAT.runs+" 次，正例（律说读、机器有反应）"+PERTSTAT.varyOk+
  "，负例（律说没读、机器无反应）"+PERTSTAT.deadOk+"；律读集虚胖（说读了但扰动无反应）"+
  PERTSTAT.varyBad+"；律读集漏读（说没读但扰动有反应）"+PERTSTAT.deadBad+
  "；同址别名豁免 "+PERTSTAT.aliasSkip+"；未种进 RAM 豁免 "+PERTSTAT.unplanted+
  "；读集契约双向违例 "+JSON.stringify(READ_CONTRACT_BAD)+
  "；契约读数 "+JSON.stringify(READ_CONTRACT));
gate("G10-path-closure",Object.values(PATHBAD).reduce((a,b)=>a+b,0)===0&&LAWBAD.notExit===0,
  "路径不出体：判定域内出口类不是 exit 的点 "+LAWBAD.notExit+
  "；机器节点越出本员节点集 "+Object.values(PATHBAD).reduce((a,b)=>a+b,0)+
  "；出口类分布 "+JSON.stringify(CLDIST));
"""
p.write_text(src + FOOT)
print("appended; sha256=" + hashlib.sha256((src+FOOT).encode()).hexdigest()[:16])
