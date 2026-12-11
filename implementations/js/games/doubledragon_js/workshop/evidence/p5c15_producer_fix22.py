"""P5c15 生产者修复 22 · G6 按 "WIT.xsign["-pos"]" 查证人：键名写错，恒为 undefined

WIT.xsign 的键是**完整腿名**（"lt-neg"/"lt-pos"/"ge-neg"/"ge-pos"，来自 law.leg），
判据里却写 `WIT.xsign["-pos"]>0` ——JS 不报错，只是 undefined>0 === false，
于是这条判据**恒假**：证人明明在（{"ge-neg":3309,"ge-pos":81,"lt-neg":15,"lt-pos":2}），
闸门照样红。反过来更危险的写法是 `!(x in WIT)` 之类"没证人也算过"，
本文件里 WIT 的每条判据今后统一走 has() 显式取值＋键名逐条列全。

同时把判据从"两个极性各 >0"加严到"四个 腿×极性 组合各 >0"：
xor 极性律的完整说法是"比较腿（lt/ge）与极性（inc/不inc）**独立**四选一"，
只验两个极性，就放过了"某个组合从未出现"的覆盖洞（lt-pos 一开始就是 0，见 fix20）。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
old = '''gate("G6-xor-sign-law",LAWBAD.xorsign===0&&WIT.xsign["-pos"]>0&&WIT.xsign["-neg"]>0,'''
new = '''const XS_WANT=["ge-neg","ge-pos","lt-neg","lt-pos"];
const xsMissing=XS_WANT.filter((x)=>!(WIT.xsign[x]>0));
gate("G6-xor-sign-law",LAWBAD.xorsign===0&&xsMissing.length===0,'''
assert src.count(old) == 1
src = src.replace(old, new, 1)
old2 = '''"违例 "+LAWBAD.xorsign+"；两个极性的证人 "+JSON.stringify(WIT.xsign)+'''
new2 = '''"违例 "+LAWBAD.xorsign+"；缺证人的 腿×极性 组合 "+xsMissing.length+" ["+xsMissing.join(" ")+
  "]；实际证人 "+JSON.stringify(WIT.xsign)+'''
assert src.count(old2) == 1
src = src.replace(old2, new2, 1)
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
