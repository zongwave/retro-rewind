import io
# P5c15 补丁 2：arithshape.js 的 CFG 走查会**漏进别人的身体里**（首版把三个终止条件写漏）。
# 症状（首版实跑）：k1 的节点数报 16、分支站报 13 条且**同一条重复四次**，还冒出一堆
# $AE8C/$AE18 的 `bcs`——$AE79..$AE9C 是 18 项**向量表本身**，把表字节当指令解码必然造出
# 假分支站；而判别式因此选出 11 个表项（应 4 个）＝假重叠。
# 三条漏掉的终止条件：
#  ① `jmpi ($002B)`（助记符是 jmpi，不是 jmp）没被当成终止 ⇒ 从推进尾 `jmp $AE66` 跟回
#     派发头之后，越过 `jmpi` 走进**表字节**，表字节被解成指令 ⇒ 假分支站、假越窗址。
#  ② `jmp $B139` 是**本员的 adv 站点**，不是本员身体的一部分 ⇒ 不该跟进去（跟进去就会
#     顺着头把整张表走一遍，正同上）。改成登记为终止。
#  ③ 内层线性走查不查 `seen` ⇒ 同一条指令从不同入口重复走，分支站被重复登记（重复四次
#     那个现象就是它）；改成逐指令判重。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/arithshape.js"
s=io.open(p,encoding="utf-8").read()
old='''    let cur=pc;
    for(let guard=0;guard<600;guard++){
      if(cur<WIN_LO||cur>=WIN_HI){ off.add(cur); break; }
      const o=decode(cur);
      if(o.mn==="rts"){ rts.push(cur); break; }
      if(o.mn==="jmp"){ const t=o.base; jmps.push({pc:cur,t});'''
new='''    let cur=pc;
    for(let guard=0;guard<600;guard++){
      if(cur<WIN_LO||cur>=WIN_HI){ off.add(cur); break; }
      if(seen.has(cur)) break;                 /* 逐指令判重：见补丁 2 ③ */
      seen.add(cur);
      const o=decode(cur);
      if(o.mn==="rts"){ rts.push(cur); break; }
      if(o.mn==="jmpi"||o.md==="a"&&o.mn!=="jmp"){ indirectJmp.push(cur); break; }
      if(o.mn==="jmp"){ const t=o.base; jmps.push({pc:cur,t});
        if(t===ADVANCE) break;                 /* adv 站点＝本员身体的终点，不跟进去 */'''
assert s.count(old)==1, "CFG 主循环没找到"
s=s.replace(old,new)
old2='''  while(todo.length){ const pc=todo.pop(); if(seen.has(pc))continue; seen.add(pc);'''
new2='''  const indirectJmp=[];
  while(todo.length){ const pc=todo.pop(); if(seen.has(pc))continue;'''
assert s.count(old2)==1
s=s.replace(old2,new2)
old3='''  return {nodes,br:br.sort((x,y)=>x.pc-y.pc),calls,jmps,rts,off:[...off].sort((x,y)=>x-y),'''
new3='''  if(indirectJmp.length) throw new Error("本批四员不该含 jmpi（走进派发头＝走查没收口）@"
    +indirectJmp.map((x)=>hex(x,4)).join(","));
  return {nodes,br:br.sort((x,y)=>x.pc-y.pc),calls,jmps,rts,off:[...off].sort((x,y)=>x-y),'''
assert s.count(old3)==1
s=s.replace(old3,new3)
io.open(p,"w",encoding="utf-8").write(s)
print("arithshape.js CFG 终止条件修正 ok")
