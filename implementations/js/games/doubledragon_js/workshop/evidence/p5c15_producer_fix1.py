import io
# P5c15 补丁 1：arithshape.js 首版两处错（一处语法、一处会把 adv 来源算错并改坏数据）。
#  ① `indirect.add(...)` 的右括号写在了 `+(store?"W":"")` **之前** ⇒ node --check 直接语法炸。
#     （这类「拼接式补丁改一行括号」最便宜的后置闸就是先跑一次 node --check。）
#  ② adv 站点回看 A 来源的第一版：在循环里 **改写 j.pc**（`j.pc=best.a`）来往前爬——
#     jmps 数组里的元素是共享对象，爬完一次那条 jmp 的址就永久坏了；而且「最近一条写 A 的
#     指令」没有约束成「紧邻 jmp 的那条」，多入边时可能取到根本不在该路径上的写入。
#     改成：不回看式爬，直接取「结束址 ≤ jmp 址且写 A」里址最大的一条，并**另外标注**
#     它是否紧邻 jmp（immediate）——不紧邻就如实标 `非紧邻`，不假装知道。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/arithshape.js"
s=io.open(p,encoding="utf-8").read()
old_ind='''    else if(o.md==="I"||o.md==="J") indirect.add(hex(o.zp,2)+(o.md==="I"?",X)":",Y)")+(store?"W":"");'''
new_ind='''    else if(o.md==="I"||o.md==="J") indirect.add(hex(o.zp,2)+(o.md==="I"?",X)":",Y")+(store?"W":""));'''
assert s.count(old_ind)==1, "间接寻址那行没找到"
s=s.replace(old_ind,new_ind)
i=s.index("  /* adv 站点＝每条 `jmp $B139`；A 的来源从站点往前**线性**回看最多 4 条 */")
j=s.index("  return {nodes,br:", i)
new_adv='''  /* adv 站点＝每条 `jmp $B139`；A 的来源＝「结束址 ≤ 站点址且写 A」里址最大的一条，
   * 并标注它是否**紧邻**站点（不紧邻＝如实标出来，不假装知道）。 */
  const WRITES_A=new Set(["lda","adc","sbc","and","ora","eor","asl","lsr","rol","ror","pla"]);
  const describe=(o)=>o.mn+" "
    +(o.md==="c"?"#"+hex(o.imm,2)
      :(o.md==="a"||o.md==="A"||o.md==="B")?"$"+hex(o.base,4)+(o.md==="A"?",X":o.md==="B"?",Y":"")
      :(o.md==="z"||o.md==="X"||o.md==="Y")?"$"+hex(o.zp,2)+(o.md==="X"?",X":o.md==="Y"?",Y":"")
      :(o.md==="J"?"("+hex(o.zp,2)+"),Y":""))+"@"+hex(o.a,4);
  const advSites=[];
  for(const jj of jmps){ if(jj.t!==ADVANCE) continue;
    let best=null;
    for(const n of nodes){ const o=decode(n);
      if(!WRITES_A.has(o.mn)) continue;
      if(o.a+o.len>jj.pc) continue;
      if(best===null||o.a>best.a) best=o; }
    advSites.push({site:hex(jj.pc,4),
      src:best===null?"?":describe(best)+(best.a+best.len===jj.pc?"":" [非紧邻]"),
      immediate:best!==null&&best.a+best.len===jj.pc}); }
'''
s=s[:i]+new_adv+s[j:]
io.open(p,"w",encoding="utf-8").write(s)
print("arithshape.js 语法与 adv 回看修正 ok")
