#!/usr/bin/env python3
"""P5c15 生产者补丁 6 · 引用面里的 `$b139` 是**代码引用**不是数据操作数

初版把 `jmp $b139` 的目标址和 `lda $041e,x` 一起塞进「绝对直址」，
四员的引用面都挂着一个 `$b139`——本通道要逐点闭合的是**数据写面**，
把推进尾的地址混进数据引用面，会让后面的 G8「写面闭合」看起来多一个从未写过的地址。
⇒ jmp/jsr 的目标址单独登记为 codeRefs，与内存操作数分列。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithshape.js"); src = p.read_text()
def sub(old,new,tag):
    global src
    assert src.count(old)==1, "锚点问题: "+tag
    src = src.replace(old,new,1)

sub('''  const zpWrap=new Set(), absIdx=new Set(), zpPlain=new Set(), absPlain=new Set(),
        indirect=new Set(), unknown=new Set();''',
    '''  const zpWrap=new Set(), absIdx=new Set(), zpPlain=new Set(), absPlain=new Set(),
        indirect=new Set(), unknown=new Set(), codeRefs=new Set();''', "decl")

sub('''    const store=STOREMN.has(o.mn), rmw=RMWMN.has(o.mn), rd=READMN.has(o.mn);
    if(!store&&!rmw&&!rd&&o.mn!=="jmp"&&o.mn!=="jsr") continue;''',
    '''    const store=STOREMN.has(o.mn), rmw=RMWMN.has(o.mn), rd=READMN.has(o.mn);
    if(o.mn==="jmp"||o.mn==="jsr"){ codeRefs.add(o.mn+" $"+hex(o.base,4)); continue; }
    if(!store&&!rmw&&!rd) continue;''', "code")

sub('''  say(`     绝对直址：`+(w.absPlain.join(" ")||"-")+"；间接："+(w.indirect.join(" ")||"-"));''',
    '''  say(`     绝对直址：`+(w.absPlain.join(" ")||"-")+"；间接："+(w.indirect.join(" ")||"-")
      +"；代码引用："+w.codeRefs.join(" "));''', "print")

sub('''    absPlain:[...absPlain].sort(),indirect:[...indirect].sort(),unknown:[...unknown].sort(),advSites}; }''',
    '''    absPlain:[...absPlain].sort(),indirect:[...indirect].sort(),unknown:[...unknown].sort(),
    codeRefs:[...codeRefs].sort(),advSites}; }''', "ret")
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
