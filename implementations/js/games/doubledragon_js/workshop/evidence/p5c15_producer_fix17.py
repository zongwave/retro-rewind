"""P5c15 生产者修复 17 · 受限模型把 `eor $2c`(op $45) 写成了 AND ⇒ k4 极性整段反

现象：3387 个失配里 3363 个是同一形状，全在 k4，差异列固定是
      steps,yOut,p2b,r43,dv1,dv3 —— 机器比模型**少执行一条指令**（steps 26 vs 27）。

现场（inp=04 00 …，即 k4 / 入口 A=$00 / 基值 sb0=$80 v6a=$11 v6b=$22）：
  $af7c lda $0063,X（X=$11）  → $11
  $af7f ldx $12               → X=$12        ★X 在两条 eor 之间被换掉
  $af81 eor $0063,X（X=$12）  → $11^$22=$33
  $af84 eor $2c               → $33^$80=$B3   N=1
  $af86 bmi $af8a                            ⇒ 跳过 $af88 的 inc $2b
  机器 yOut=$04 ✓；模型 yOut=$05 ✗（多跑一条 inc）

机理：模型里 `case 0x45: a=sz(a&ram[o.zp])`——**eor 写成了 and**。
      $33 & $80 = $00 → N=0 → 分支不跳 → 多做一次 inc。
      同段另外两条 eor（$5d eor abs,X、$29 and #）都是对的，所以这不是"整段抄错"，
      是三条里挑错了一条的助记符——正是"第二份实现"存在的理由：
      闭式律那边写的是 `xa^xb^c0`（对），G3..G8 从没报警；
      只有 G2（机器⟺受限模型）这条通道会撞到它。

顺带核了两处**不是 bug** 的疑点，写在这里免得下一批又当错修：
  · 模型的 sbc V 用 `((a^v)&(a^result))>>7`（没有取反），看着像 adc 的公式；
    但参照机 core/cpu/mos6502.js:122 的二进制 sbc 就是这个式子 ⇒ **与参照机同式**，
    这是该 SPEC 的既有 quirk，本通道按参照机钉，不"顺手修正"成真 6502 语义。
  · `eor $2c` 读的是 k4 自己在 $af7a 刚写进 $2C 的 流第 0 字节 ⇒ 律里 `^c0` 与之一致。
"""
import pathlib, hashlib
p = pathlib.Path("tools/arithgrid.js"); src = p.read_text()
before = hashlib.sha256(src.encode()).hexdigest()
old = '      case 0x45:{ a=sz(a&ram[o.zp]); break; }                      /* eor zp */'
new = '      case 0x45:{ a=sz(a^ram[o.zp]); break; }                      /* eor zp（★异或，不是 and）*/'
assert src.count(old) == 1, "锚点数 != 1"
src = src.replace(old, new, 1)
after = hashlib.sha256(src.encode()).hexdigest()
assert before != after, "空操作"
p.write_text(src)
print("before=" + before[:16] + " after=" + after[:16])
