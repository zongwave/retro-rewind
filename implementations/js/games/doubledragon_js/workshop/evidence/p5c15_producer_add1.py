#!/usr/bin/env python3
"""P5c15 生产者新增判据 1（不是 bug 修复）· G-E 勘误核证 + 分支出边闭合

为什么要新增：P5c13 证据文档把本族的引用面写成「`$041E,x`/`$03E7,x`/`$0363,x`/`$4A,x`」。
本批现扫下来 k1..k4 里没有 `$0363` 这条引用——但要写进 §7 勘误，
不能只靠"我没看到"，得有一条**会失败的判据**：
  ① 全 18 项、全窗口逐指令扫 `$0363`：作为**数据操作数**出现几次（0 才算勘误成立）；
  ② 同时把 `$0063`（k4 真用）/零页 `$63` 分开登记，
     因为 `$0363,x` 很可能是 `$0063,x` 的笔误——两者只差一位，
     勘误必须写清"错在哪一种形式上"，否则下一批还会再混。
另外 G-A 原来只说"分支站若干"，没有验证**两条出边都落到节点集或越窗登记**；
分支目标算错（例如把 `bpl` 的补码当无符号）会让整张 CFG 静默错位，
所以补一条闭合判据。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithshape.js"); src = p.read_text()
def sub(old,new,tag):
    global src
    assert src.count(old)==1, "锚点问题: "+tag
    src = src.replace(old,new,1)

# 分支两条出边闭合（放在 walk 末尾返回值之前）
sub('''  if(illegal.length) throw new Error''',
    '''  const brOpen=[];                /* 分支出边既不在节点集也没登记为越窗＝CFG 没闭合 */
  for(const b of br){ for(const t of [b.taken,b.fall])
    if(!seen.has(t) && !off.has(t)) brOpen.push(hex(b.pc,4)+":"+b.mn+"→"+hex(t,4)); }
  if(illegal.length) throw new Error''', "branch_closure")
sub('''    codeRefs:[...codeRefs].sort(),advSites}; }''',
    '''    codeRefs:[...codeRefs].sort(),brOpen,advSites}; }''', "ret")

# G-E：全窗口操作数扫描（$0363 勘误核证）
sub('''say("  零次＝观测带覆盖问题''',
    '''say("");
say("## G-E 勘误核证 · 全窗口（$"+hex(WIN_LO,4)+"..$"+hex(WIN_HI,4)+"）逐指令数据操作数扫描");
{ const hits={"0363":[],"0063":[],"zp63":[],"03e7":[],"041e":[],"zp43":[],"zp4a":[]};
  for(let a=WIN_LO;a<WIN_HI;a++){ const o=decode(a);
    if(NO_MEM.has(o.md)) continue;
    const store=STOREMN.has(o.mn), rmw=RMWMN.has(o.mn);
    const mark=store?"W":rmw?"/R":"R";
    if(o.md==="a"||o.md==="A"||o.md==="B"){ const t="$"+hex(o.base,4)+(o.md==="A"?",X":o.md==="B"?",Y":"");
      if(o.base===0x0363) hits["0363"].push(hex(a,4)+" "+o.mn+" "+t+mark);
      if(o.base===0x0063) hits["0063"].push(hex(a,4)+" "+o.mn+" "+t+mark);
      if(o.base===0x03e7) hits["03e7"].push(hex(a,4)+" "+o.mn+" "+t+mark);
      if(o.base===0x041e) hits["041e"].push(hex(a,4)+" "+o.mn+" "+t+mark); }
    else if(o.md==="z"||o.md==="X"||o.md==="Y")
      { if(o.zp===0x63) hits["zp63"].push(hex(a,4)+" "+o.mn+" $63"+(o.md==="X"?",X":o.md==="Y"?",Y":"")+mark);
        if(o.zp===0x43) hits["zp43"].push(hex(a,4)+" "+o.mn+" $43"+(o.md==="X"?",X":o.md==="Y"?",Y":"")+mark);
        if(o.zp===0x4a) hits["zp4a"].push(hex(a,4)+" "+o.mn+" $4a"+(o.md==="X"?",X":o.md==="Y"?",Y":"")+mark); } }
  for(const key of ["0363","zp63","0063","03e7","041e","zp43","zp4a"])
    say("  $"+key+"："+hits[key].length+" 处  "+hits[key].slice(0,6).join("，")
        +(hits[key].length>6?" …（截 6 条）":""));
  say("  ⇒ 勘误候选成立与否＝**全窗口 $0363 作数据操作数 "+hits["0363"].length+" 处**；"
      +"k4 真用的是绝对变址 $0063,x（"+hits["0063"].length+" 处）。"); }
say("");
say("## G-F CFG 分支两条出边闭合（静态自证）");
{ const open=SEL.flatMap((k)=>W18[k].brOpen.map((x)=>"k"+k+" "+x));
  for(let k=0;k<TBL_N;k++) if(W18[k].brOpen.length) open.push("k"+k+"(表内他员) "+W18[k].brOpen.join(","));
  say("  四员分支出边未闭合 "+open.length+" 条："+JSON.stringify(open)+"（应 []）"); }
say("");
say("## G-G 观测带覆盖的口径提醒");
say("  零次＝观测带覆盖问题''', "ge")
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
