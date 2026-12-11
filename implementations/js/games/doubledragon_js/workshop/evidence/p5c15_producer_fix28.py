"""P5c15 生产者修复 28 · READABLE 契约漏登记 k4 的 $12（三方对表抓到的是我抄错契约）

三方对表剩下的唯一一条差额是 `k4 law_minus_want[zp12]`：
律读了、机器也证实了（阴影扰动改变了输出），只有**手抄契约**说 k4 不读 $12。
反汇编为准：k4 $af7f `ldx $12` ⇒ else 腿读 $12，且读来的值直接当 $0063,X 的 X 用。
⇒ 契约错，按机器改契约；不改律、不改判据。

顺带把 inert 的措辞写准。首跑列出的 5 例 inert 分两种，之前一句话混着说：
  · k4/lt-*/st1、k3|k4/ge-*/s3e：读了，但这三种扰动（xor$5a／+1／xor$80）
    都没跨过这条腿的比较边界（例：ge 腿 s3e=$10，三种扰动后仍 ≥ 流[1]=$05）
    ⇒ "腿不变所以输出不变"，是**扰动不够刁**，不是值被丢弃；
  · 真正"值被丢弃"的是像 k4/lt 腿的 $43,x 那种：只参与成员判定，改完仍不是成员。
两种都不许算失败（fix23），但**说成同一种**会让下一批以为"读了也可以无所谓"。
⇒ inert 列表照旧公开，措辞分开，并登记一条待办：下一批给比较类补
   "跨边界"扰动（把值送到比较的另一侧），把第一种从 inert 里消掉。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
def sub(old,new,tag):
    global src
    assert src.count(old)==1, "锚点数 != 1: "+tag
    src = src.replace(old,new,1)
sub('  4:{cells:["zp11","zp29","zp2a","s4a","s43","s3e","v6a","v6b"],st:[0,1,2,3,4,5,6,7]}};',
    '  /* k4 的 zp12 是 $af7f `ldx $12`——读来当 $0063,X 的 X 用。契约首版漏登记，\n'
    '   * 由 G9 的三方对表（律读∧机器证实，契约说没读）抓出来，按机器改契约。*/\n'
    '  4:{cells:["zp11","zp12","zp29","zp2a","s4a","s43","s3e","v6a","v6b"],st:[0,1,2,3,4,5,6,7]}};',
    "readable_k4")
sub('  "；inert（律读了、这条腿丢弃）"+PERTSTAT.inert+" 例，样例 ["',
    '  "；inert（律读了，但这三种扰动没跨过这条腿的判定边界，或该值在这条腿上被丢弃——'+
    '两种都登记，不合并叙述）"+PERTSTAT.inert+" 例，样例 ["', "inert_wording")
after = hashlib.sha256(src.encode()).hexdigest(); assert before != after
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
