#!/usr/bin/env python3
"""P5c15 生产者补丁 3 · tools/arithshape.js 的 CFG 终止条件（第二处错）

事故：fix2 把「间接 jmp」的判据写成
        o.mn==="jmpi" || (o.md==="a" && o.mn!=="jmp")
   但本 SPEC 里 `jsr abs` 的寻址模式同样是 "a" ⇒ jsr 被这条判据吞掉，
   走查在 k7 的 `jsr $AE66`（$AFE7）处误报成"走进派发头"并 break。
   真实形状：18 项全表都要走查，k7/k8/k17 合法含 jsr，而 jsr 分支（第 62 行）
   被写在它后面 ⇒ 永远到不了。

修法三条：
  ① 终止条件只认 `o.mn==="jmpi"`（间接 jmp 才是走进派发头）；
  ② jsr 处理必须排在它之前（记 calls 后 cur+=3 续走，不 break）；
  ③ 未知/非法助记符（???$xx、非法 opcode、brk/rti）终止而非线性穿过——
     直线穿过非法 opcode ＝ 反汇编脱同步，会造出假节点/假分支站（fix2 ① 同族）。
     非法 opcode 集合非空一律 throw，对 18 项全表生效。
"""
import io, sys, hashlib, pathlib

p = pathlib.Path("tools/arithshape.js")
src = p.read_text()
orig = src

OLD_HEAD = '''  const indirectJmp=[];'''
NEW_HEAD = '''  const indirectJmp=[], illegal=[];'''

OLD_BODY = '''      if(o.mn==="rts"){ rts.push(cur); break; }
      if(o.mn==="jmpi"||o.md==="a"&&o.mn!=="jmp"){ indirectJmp.push(cur); break; }'''
NEW_BODY = '''      if(o.mn==="rts"||o.mn==="rti"){ rts.push(cur); break; }
      if(o.mn==="jmpi"){ indirectJmp.push(cur); break; }
      if(o.mn==="brk"||!OFFICIAL.has(o.mn)){ illegal.push(cur+":"+o.mn); break; }
      if(o.mn==="jsr"){ calls.push({pc:cur,t:o.base}); if(o.base<WIN_LO||o.base>=WIN_HI)off.add(o.base);
        cur=(cur+3)&0xffff; continue; }'''

OLD_JSRRM = '''      if(o.mn==="jsr"){ calls.push({pc:cur,t:o.base}); if(o.base<WIN_LO||o.base>=WIN_HI)off.add(o.base);
        cur=(cur+3)&0xffff; continue; }
'''

assert OLD_HEAD in src, "HEAD 锚点未命中"
assert OLD_BODY in src, "BODY 锚点未命中"
assert OLD_JSRRM in src, "旧 jsr 分支锚点未命中"

src = src.replace(OLD_BODY, NEW_BODY, 1)          # 先换 body（含新 jsr 分支）
src = src.replace(OLD_JSRRM, "", 1)               # 再删旧的重复 jsr 分支（此时有两份，删第一份＝旧的那份已后移？）
# 上面那步不安全：替换 body 后 jsr 分支出现两次，且两份文本相同，无法按位置区分。
# 改成按行处理，重做。
src = orig

lines = src.split("\n")
out = []
i = 0
while i < len(lines):
    L = lines[i]
    if L.strip() == OLD_HEAD.strip():
        out.append(NEW_HEAD); i += 1; continue
    if L.strip() == 'if(o.mn==="rts"){ rts.push(cur); break; }':
        out.append(NEW_BODY); i += 2; continue      # 吃掉 rts 行 + 旧的 jmpi 判据行
    if L.strip() == 'if(o.mn==="jsr"){ calls.push({pc:cur,t:o.base}); if(o.base<WIN_LO||o.base>=WIN_HI)off.add(o.base);':
        # 旧 jsr 分支（两行）此刻已由 NEW_BODY 提前，删掉原处
        i += 2; continue
    out.append(L); i += 1
src = "\n".join(out)

# 官方助记符白名单（非法 opcode ＝ 脱同步证人）
OLD_SPEC = '''const MN=[],MD=[]; SPEC.forEach((e,i)=>{const p=e.split(",");MN[i]=p[0];MD[i]=p[1];});'''
NEW_SPEC = OLD_SPEC + '''
/* 官方 6502 助记符白名单：SPEC 里还登记了非法 opcode（kil/slo/anc/…），
 * 直线穿过它们＝反汇编脱同步，只会造出假节点和假分支站（补丁 2 ① 同族）。 */
const OFFICIAL=new Set(["adc","and","asl","bcc","bcs","beq","bit","bmi","bne","bpl","brk",
  "bvc","bvs","clc","cld","cli","clv","cmp","cpx","cpy","dec","dex","dey","eor","inc",
  "inx","iny","jmp","jmpi","jsr","lda","ldx","ldy","lsr","nop","ora","pha","php","pla",
  "plp","rol","ror","rti","rts","sbc","sec","sed","sei","sta","stx","sty","tax","tay",
  "tsa" ,"txa","txs","tya"].filter((x)=>x!=="tsa"));'''
assert OLD_SPEC in src, "SPEC 锚点未命中"
src = src.replace(OLD_SPEC, NEW_SPEC, 1)

# 返回值与自检：非法 opcode 非空一律 throw
OLD_RET = '''  if(indirectJmp.length) throw new Error("本批四员不该含 jmpi（走进派发头＝走查没收口）@"
    +indirectJmp.map((x)=>hex(x,4)).join(","));'''
NEW_RET = '''  if(illegal.length) throw new Error("走查遇非法/未登记助记符（反汇编脱同步）@"+illegal.join(","));
  if(indirectJmp.length) throw new Error("表项 "+k+" 体内含 jmpi（应止步于派发头）@"
    +indirectJmp.map((x)=>hex(x,4)).join(","));'''
assert OLD_RET in src, "RET 锚点未命中"
src = src.replace(OLD_RET, NEW_RET, 1)
# walk() 需要 k 才能报出表项号 ⇒ 改成 walk(entry,k)
src = src.replace("function walk(entry){", "function walk(entry,k){", 1)
src = src.replace("for(let k=0;k<TBL_N;k++) W18[k]=walk(vecOf(k));",
                  "for(let k=0;k<TBL_N;k++) W18[k]=walk(vecOf(k),k);", 1)

assert src != orig
p.write_text(src)
print("patched tools/arithshape.js  sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
