"""P5c15 生产者修复 20 · 单参数扫不出"比较腿 × xor 极性"的组合 ⇒ G6 缺一个极性证人

G6 的判据是"两个极性都要有证人"（$af88 的 `inc $2b` 执行 ⟺ 腿以 -pos 结尾）。
跑出来只有 {ge-neg:3307, ge-pos:79, lt-neg:13}，**lt-pos 一个都没有**。

不是 ROM 里没有这条组合，是本工具的层设计扫不出来：
  S3E 层只改 $03E7,x，v6a 固定在基值 $11 ⇒ xor 结果恒负 ⇒ 只有 -neg；
  V6A 层只改 $0063,$11，s3e 固定在基值 $10（≥c1=$05）⇒ 只有 ge 腿。
两条各扫一个参数，**交集要靠两个参数同时变**才有——这正是"单因素扫不出交互项"。
（k4 的极性式是 bit7( $0063,$11 ^ $0063,$12 ^ 流[0] )，而腿由 $03E7,x 与 流[1] 比大小决定，
 两件事共用一次 else 腿，必须成对扫。）

修法＝加一层 POL：$03E7,x ∈ {lt 侧 0x00,0x04} × {ge 侧 0x05,0x10} 配
$0063,$11 ∈ {bit7=0 的 $11（走 inc）, bit7=1 的 $91（bmi 跳过 inc）}，共 8 点。
另注意 $af7f 那条 `ldx $12` 夹在两条 eor 之间——第二个 eor 用的是 **$12 改过的 X**，
所以 xor 的两个操作数是 $0063,$11 与 $0063,$12 两格，本层与 POL 的口径都按这个来。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
old = '  const f6b=L("V6B"); for(const v of SW64) f6b(B({v6b:v}));\n'
new = old + '''  /* 交互层：比较腿（$03E7,x vs 流[1]）× xor 极性（$0063,$11^$0063,$12^流[0]）。
   * 这两件事共用同一条 else 腿，单参数层扫不出交叉——G6 的两个极性证人靠这层补齐。*/
  if(m.k===4){ const fp2=L("POL");
    for(const s3ev of [0x00,0x04,0x05,0x10]) for(const v6av of [0x11,0x91])
      fp2(B({s3e:s3ev,v6a:v6av})); }
'''
assert src.count(old) == 1
src = src.replace(old, new, 1)
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
