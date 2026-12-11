"""P5c15 生产者修复 21 · G5 用"种数==9"当判据：数错了，而且**计数本来就不够强**

POL 层（fix20）补上 lt×不inc 组合后，k4 的 Y=3 第一次有了证人，
WIT.yset 从 9 个键变成 10 个键 ⇒ G5 那条"应 4+5=9"当场失败。

两处错：
① 算术错：契约写的是 k3 Y∈{2,3,4,5}、k4 Y∈{2,3,4,5,6,7}，那是 4+6=10，不是 9。
② 更要紧的是**判据形状**错：拿"键的个数"当判据，凑够数就行——
   如果哪天扫出来的组合变成 k3{2,3,4,6}＋k4{2,3,4,5,6,7}，一样是 10 个键，
   判据照样绿，而 k3 的 Y=5 其实已经没有证人、Y=6 是本不该出现的值。
   ⇒ 改成**键集合逐元素相等**（正向缺一个键＝失败，多一个键＝失败），
      并顺手要求每个键的证人次数 >0（Set 里存在即 >0，这里再公开次数）。
   与 fix18/fix19 同族：判据要么是集合级，要么就得列出可核对的对象。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
old = '''gate("G5-stream-index-law",LAWBAD.streamIdx===0&&Object.keys(WIT.yset).length===9,
  "流字节索引律（写回值＝流第 Y 字节，Y 由腿定：k3 {2,3,4,5}／k4 {2,3,4,5,6,7}）：违例 "+
  LAWBAD.streamIdx+"；Y 取值证人 "+JSON.stringify(WIT.yset)+"（应 4+5=9 个 k:Y 组合）");'''
new = '''/* Y 取值**集合**逐成员相等（不是数个数：凑数一样的组合分布也能过计数判据）。
 * 每个值来自哪条腿是死的：neg→k3:5/k4:7，member→k3:4/k4:6，
 * else 的 lt/ge 与 inc/不inc → 2/3/4/5。 */
const YSET_WANT={3:["3:2","3:3","3:4","3:5"],4:["4:2","4:3","4:4","4:5","4:6","4:7"]};
const yKeys=Object.keys(WIT.yset).sort(); const yWant=[].concat(...Object.values(YSET_WANT)).sort();
const yMissing=yWant.filter((x)=>!WIT.yset[x]); const yExtra=yKeys.filter((x)=>!yWant.includes(x));
gate("G5-stream-index-law",LAWBAD.streamIdx===0&&yMissing.length===0&&yExtra.length===0,
  "流字节索引律（写回值＝流第 Y 字节，Y 由腿定）：违例 "+LAWBAD.streamIdx+
  "；Y 键集合缺 "+yMissing.length+" ["+yMissing.join(" ")+"] 多 "+yExtra.length+
  " ["+yExtra.join(" ")+"]（要 ["+yWant.join(" ")+"]）；实际证人 "+JSON.stringify(WIT.yset));'''
assert src.count(old) == 1
src = src.replace(old, new, 1)
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
