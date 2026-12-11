#!/usr/bin/env python3
"""P5c15 生产者修复 12 · 扰动语义写成"改探针覆写值"而不是"改现场基值"＋ PERT_FIELD 被误删

① **误删**：add2 撤销 add1 手稿时把整段"G9 读集闭合"都切了，连里面唯一还在用的
   `PERT_FIELD`（类名→ctx 字段名）一起切掉 ⇒ 首跑 ReferenceError。
   这类"删代码顺手删多"的教训：撤销一段之前先 grep 一遍外部引用，
   而不是只看这段的名字像不像草稿。

② **更要紧的一处**：扰动写成
       const over=Object.assign({},pr); over[PERT_FIELD[cls]]^=0x5a;
   `pr` 是**探针的覆写表**，只在该类恰好被这条探针覆写时才有键；
   没有键时 `undefined^0x5a === 0x5a` ⇒ 实验悄悄变成"把这一格设成 #$5A"，
   而不是"把基值翻转"。若基值本来就不是 0x5A，扰动仍然有效（侥幸），
   但一旦某个基值就是 0x5A，这个 vary 类会报"律说读了、机器没反应"的**假报警**；
   反过来若扰动意外把值改成与基值同余的形态，也会假通过。
   ⇒ 扰动必须写在**基现场 base.ctx 上**（对象是完整的、值就是机器看到的值），
      签名比较也直接跑那个 ctx，不再经过"探针覆写表"这一层间接。
   这类错的共同特征：写的是"我想象中的那份现场"，不是"机器实际读到的那份现场"——
   与本批 fix8（Map.values）、P5c14 fix34（裸 11/12 当地址）是同一族。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()

def sub(old, new, tag):
    global src
    assert src.count(old) == 1, "锚点数 != 1: " + tag
    src = src.replace(old, new, 1)

# ① 类名→字段名 的映射回到探针段里（原来在撤销掉的手稿段内）
sub("/* 每员**读集契约**（律侧声明；机器只当证人）",
    """/* 类名 → CTX 字段名。种植按类登记（plan 里的 intend），扰动按同一张表反查字段，
 * 两者必须同源，否则"我以为改的是这一格"与"机器读到的这一格"会分家（见 fix12）。*/
const PERT_FIELD={zp11:"x11",zp12:"x12",zp29:"f29",zp2a:"f2a",zp2b:"b2b",zp2c:"b2c",
  bf:"bfc",s43:"s43",s4a:"s4a",m41:"m41",s3e:"s3e",v6a:"v6a",v6b:"v6b"};
/* 每员**读集契约**（律侧声明；机器只当证人）""", "pert_field")

# ② 扰动写在基现场上
sub("""      const want=rdSet.has(a);
      const over=Object.assign({},pr);
      if(cls.startsWith("st")){ over.sb0=undefined; const sb=base.ctx.sb.slice();
        sb[+cls.slice(2)]^=0x5a; over.sb=sb; }
      else over[PERT_FIELD[cls]]^=0x5a;
      const p2=probePoint(m.k,over); PERTSTAT.runs++;
      const differs=p2.sig!==base.sig;""",
    """      const want=rdSet.has(a);
      /* ★扰动写在**基现场**上（不是写在探针覆写表上）：值就是机器将要读到的值 */
      const c2=Object.assign({},base.ctx,{sb:base.ctx.sb.slice()});
      if(cls.startsWith("st")) c2.sb[+cls.slice(2)]^=0x5a;
      else c2[PERT_FIELD[cls]]^=0x5a;
      const sig2=probeSig(execMachine(c2)); PERTSTAT.runs++;
      const differs=sig2!==base.sig;""", "perturb_on_base")
p.write_text(src)
print("patched sha256=" + hashlib.sha256(src.encode()).hexdigest()[:16])
