import io
p="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop/tools/rowhandler_grid.js"
s=io.open(p,encoding="utf-8").read()
old_start=s.index("const MNM=[],MDM=[]")
old_end=s.index("const opcMn=")
new="""const LEN={m:1,c:1,i:2,r:2,z:2,X:2,Y:2,I:2,J:2,a:3,A:3,B:3};
/* SPEC 行是**按操作码顺序**的空格分隔表：第 i 项＝操作码 i ⇒ 只能按序号登记。
 * （第一版按助记符建键，等于把「助记符→地址模式」当成一对一，`$2c` 与 `$6c` 都叫
 *  jmpi/jmp 一类的事会直接串味；改成按序号后未知操作码必然显式暴露。）*/
const MN=[],MD=[];
SPEC.forEach((e,i)=>{const p=e.split(",");MN[i]=p[0];MD[i]=p[1];});
"""
s=s[:old_start]+new+s[old_end:]
# LEN 定义上面已有？检查
assert s.count("const LEN={m:1")==1, s.count("const LEN={m:1")
# 清掉 LEN 原声明行（在 specSrc 之前没有），确认只有一处
old="""  const seen=new Set(),order=[],jsrOut=new Set(),branchTo=new Set();let bad=0;
  const st=[[entry,0]];
  while(st.length){ let pc=st.pop()[0],depth=st.length?0:0;
    void depth;
"""
new2="""  const seen=new Set(),order=[],jsrOut=new Set(),branchTo=new Set();let bad=0;
  const st=[entry];
  while(st.length){ let pc=st.pop();
"""
assert s.count(old)==1
s=s.replace(old,new2)
old3="""      if(o.mn in BRMN){ const t=(pc+2+o.rel)&0xffff; branchTo.add(t);
        if(IN_FAM(t))st.push([t]); else bad++; pc+=o.len; continue; }
      if(o.mn==="jmpi"||o.mn==="jmp"){bad++;break;}
      pc+=o.len;"""
new3="""      if(o.mn in BRMN){ const t=(pc+2+o.rel)&0xffff; branchTo.add(t);
        if(IN_FAM(t))st.push(t); else bad++; pc+=o.len; continue; }
      /* 其余＝落穿 */
      pc+=o.len;"""
assert s.count(old3)==1
s=s.replace(old3,new3)
io.open(p,"w",encoding="utf-8").write(s)
print("ok")
