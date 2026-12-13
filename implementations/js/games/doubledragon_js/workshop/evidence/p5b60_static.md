# P5b60 静态层：`sty $43,X` 四站的臂结构（臂分支／旗标配方／ldy 割集）
# 已证例程 919 条；CFG 节点 20713；$43,x 写手 117 站，其中 STY 变址 X 4 站（名册自检：ph$184af ph$1827a ph$182aa ph$182f1）
# 口径①：过程间 CFG 过近似 ⇒ 守护分支/割集是**下界**（只漏不误）。
# 口径②：臂分支＝在某条 `ldy→STY` 路径上的相对分支；它决定这一臂的值是否被后面的装载覆盖，**不要求**它支配 STY。
# 口径③：旗标配方 fail-closed——链顶到分支之间除链上指令外不许有别的旗标改写者/不透明指令/数据形态（分支不改旗标，允许穿过），
#        且配方必须能把分支测试的那一位定住；否则登记 UNSUPPORTED 的原因，交给动态层只记账不复算。
# 口径④：配方不含任何现场读数时直接静态求值（fold），给出恒 taken／恒 fall。

## ph$184af  `sty $43,X`  例程=slot_selector_a_845c  **TAIL-AMBIG**

- 入口 ph$1845c：守护 STY 的分支 1 条；臂分支 10 条；ldy 装载点 10 条；ldy 割集＝**是**（删掉它们入口到不了本站）
    [守] interior-skip      bcc ph$1845d  `bcc ph$1847f`  绕过腿=ph$1847f  位=C  来源[inline] ph$1845c `asl #$90`  可复算 entry_a>a_asl
    [臂] bcs ph$18464  `bcs ph$184af`  taken→ph$184af  位=C  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18462,ph$18469,ph$1846d,ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5,ph$184ab  服务臂=ph$18462  来源=jsr@ph$1845f `jsr $84c6`  **UNSUPPORTED** 不透明指令 ph$1845f:jsr
    [臂] bcs ph$1846b  `bcs ph$184af`  taken→ph$184af  位=C  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18462,ph$18469,ph$1846d,ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5,ph$184ab  服务臂=ph$18462,ph$18469  来源=jsr@ph$18466 `jsr $8587`  **UNSUPPORTED** 不透明指令 ph$18466:jsr
    [臂] bpl ph$18472  `bpl ph$184af`  taken→ph$184af  位=N  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18462,ph$18469,ph$1846d,ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5,ph$184ab  服务臂=ph$18462,ph$18469,ph$1846d  来源=inline@ph$1846f `lda $0446,X`  可复算 a_load
    [臂] bne ph$18478  `bne ph$184af`  taken→ph$184af  位=Z  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18462,ph$18469,ph$1846d,ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5,ph$184ab  服务臂=ph$18462,ph$18469,ph$1846d  来源=inline@ph$18476 `cmp #$4`  可复算 a_load>a_and>cmp_imm
    [臂] bcs ph$18484  `bcs ph$184af`  taken→ph$184af  位=C  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18462,ph$18469,ph$1846d,ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5,ph$184ab  服务臂=ph$18482  来源=jsr@ph$1847f `jsr $84c6`  **UNSUPPORTED** 不透明指令 ph$1847f:jsr
    [臂] bcs ph$1848b  `bcs ph$184af`  taken→ph$184af  位=C  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18462,ph$18469,ph$1846d,ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5,ph$184ab  服务臂=ph$18482,ph$18489  来源=jsr@ph$18486 `jsr $853c`  **UNSUPPORTED** 不透明指令 ph$18486:jsr
    [臂] bcs ph$18492  `bcs ph$184af`  taken→ph$184af  位=C  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18462,ph$18469,ph$1846d,ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5,ph$184ab  服务臂=ph$18482,ph$18489,ph$18490  来源=jsr@ph$1848d `jsr $8564`  **UNSUPPORTED** 不透明指令 ph$1848d:jsr
    [臂] bpl ph$18499  `bpl ph$184af`  taken→ph$184af  位=N  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18462,ph$18469,ph$1846d,ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5,ph$184ab  服务臂=ph$18482,ph$18489,ph$18490,ph$18494  来源=inline@ph$18496 `lda $0446,X`  可复算 a_load
    [臂] bpl ph$184a3  `bpl ph$184ad`  taken→ph$184ad  位=N  支配STY=否  taken直达STY且值不被覆盖的臂=无  服务臂=ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b  来源=inline@ph$184a0 `lda $84c0,X`  可复算 a_load
    [臂] bne ph$184a9  `bne ph$184ad`  taken→ph$184ad  位=Z  支配STY=否  taken直达STY且值不被覆盖的臂=无  服务臂=ph$18482,ph$18489,ph$18490,ph$18494,ph$1849b,ph$184a5  来源=inline@ph$184a7 `cpx #$2`  可复算 cmp_imm
    [值] ph$18462  `ldy #$11`  imm=$11  可被覆盖于 ph$18469:ldy,ph$1846d:ldy
    [值] ph$18469  `ldy #$31`  imm=$31  可被覆盖于 ph$1846d:ldy
    [值] ph$1846d  `ldy #$33`  imm=$33  不可被覆盖（其值直达 STY）
    [值] ph$18482  `ldy #$11`  imm=$11  可被覆盖于 ph$18489:ldy,ph$18490:ldy,ph$18494:ldy,ph$1849b:ldy,ph$184a5:ldy,ph$184ab:ldy
    [值] ph$18489  `ldy #$2f`  imm=$2f  可被覆盖于 ph$18490:ldy,ph$18494:ldy,ph$1849b:ldy,ph$184a5:ldy,ph$184ab:ldy
    [值] ph$18490  `ldy #$30`  imm=$30  可被覆盖于 ph$18494:ldy,ph$1849b:ldy,ph$184a5:ldy,ph$184ab:ldy
    [值] ph$18494  `ldy #$2d`  imm=$2d  可被覆盖于 ph$1849b:ldy,ph$184a5:ldy,ph$184ab:ldy
    [值] ph$1849b  `ldy #$42`  imm=$42  可被覆盖于 ph$184a5:ldy,ph$184ab:ldy
    [值] ph$184a5  `ldy #$43`  imm=$43  可被覆盖于 ph$184ab:ldy
    [值] ph$184ab  `ldy #$45`  imm=$45  不可被覆盖（其值直达 STY）

## ph$1827a  `sty $43,X`  例程=window_state35_8253

- 入口 ph$18253：守护 STY 的分支 2 条；臂分支 4 条；ldy 装载点 2 条；ldy 割集＝**是**（删掉它们入口到不了本站）
    [守] dominating-no-skip beq ph$1825b  `beq ph$1827c`  绕过腿=ph$1827c  位=Z  来源[inline] ph$18259 `and #$c0`  可复算 a_load>a_and
    [守] interior-skip      bmi ph$18262  `bmi ph$18278`  绕过腿=ph$18278  位=N  来源[inline] ph$1825f `lda $0446,X`  可复算 a_load
    [臂] bmi ph$18262  `bmi ph$18278`  taken→ph$18278  位=N  支配STY=是  taken直达STY且值不被覆盖的臂=无  服务臂=ph$1825d  来源=inline@ph$1825f `lda $0446,X`  可复算 a_load
    [臂] beq ph$1826d  `beq ph$18276`  taken→ph$18276  位=Z  支配STY=否  taken直达STY且值不被覆盖的臂=无  服务臂=ph$1825d  来源=inline@ph$1826a `cmp $827d,X`  可复算 a_load>ld_mem>cmp_mem
    [臂] bcs ph$1826f  `bcs ph$18278`  taken→ph$18278  位=C  支配STY=否  taken直达STY且值不被覆盖的臂=无  服务臂=ph$1825d  来源=inline@ph$1826a `cmp $827d,X`  可复算 a_load>ld_mem>cmp_mem
    [臂] bcc ph$18274  `bcc ph$18278`  taken→ph$18278  位=C  支配STY=否  taken直达STY且值不被覆盖的臂=无  服务臂=ph$1825d  来源=inline@ph$18271 `cmp $8280,X`  可复算 a_load>ld_mem>cmp_mem>cmp_mem
    [值] ph$1825d  `ldy #$35`  imm=$35  可被覆盖于 ph$18276:ldy
    [值] ph$18276  `ldy #$39`  imm=$39  不可被覆盖（其值直达 STY）

## ph$182aa  `sty $43,X`  例程=window_state3b_8286

- 入口 ph$18286：守护 STY 的分支 5 条；臂分支 3 条；ldy 装载点 1 条；ldy 割集＝**是**（删掉它们入口到不了本站）
    [守] dominating-no-skip bmi ph$18289  `bmi ph$182c4`  绕过腿=ph$182c4  位=N  来源[inline] ph$18286 `lda $0446,X`  可复算 a_load
    [守] dominating-no-skip beq ph$18290  `beq ph$182c4`  绕过腿=ph$182c4  位=Z  来源[inline] ph$1828e `and #$c0`  可复算 a_load>a_and
    [守] dominating-no-skip beq ph$18294  `beq ph$182ad`  绕过腿=ph$182ad  位=Z  来源[inline] ph$18292 `cmp #$c0`  可复算 a_load>a_and>cmp_imm
    [守] dominating-no-skip bcc ph$1829a  `bcc ph$182ac`  绕过腿=ph$182ac  位=C  来源[inline] ph$18299 `asl #$90`  可复算 a_load>a_and>cmp_imm>ld_imm>a_asl>a_asl
    [守] interior-skip      beq ph$182a4  `beq ph$182a8`  绕过腿=ph$182a8  位=Z  来源[inline] ph$182a1 `cmp $82c5,X`  可复算 a_load>ld_mem>cmp_mem
    [臂] bcc ph$1829a  `bcc ph$182ac`  taken→ph$182ac  位=C  支配STY=是  taken直达STY且值不被覆盖的臂=ph$18296  服务臂=ph$18296  来源=inline@ph$18299 `asl #$90`  可复算 a_load>a_and>cmp_imm>ld_imm>a_asl>a_asl
    [臂] beq ph$182a4  `beq ph$182a8`  taken→ph$182a8  位=Z  支配STY=是  taken直达STY且值不被覆盖的臂=无  服务臂=ph$18296  来源=inline@ph$182a1 `cmp $82c5,X`  可复算 a_load>ld_mem>cmp_mem
    [臂] bcs ph$182a6  `bcs ph$182ac`  taken→ph$182ac  位=C  支配STY=否  taken直达STY且值不被覆盖的臂=ph$18296  服务臂=ph$18296  来源=inline@ph$182a1 `cmp $82c5,X`  可复算 a_load>ld_mem>cmp_mem
    [值] ph$18296  `ldy #$3b`  imm=$3b  不可被覆盖（其值直达 STY）

## ph$182f1  `sty $43,X`  例程=state4f5x_classifier_82cb

- 入口 ph$182cb：守护 STY 的分支 1 条；臂分支 5 条；ldy 装载点 4 条；ldy 割集＝**是**（删掉它们入口到不了本站）
    [守] interior-skip      bne ph$182cf  `bne ph$182e0`  绕过腿=ph$182e0  位=Z  来源[inline] ph$182cd `and #$c`  可复算 a_load>a_and
    [臂] beq ph$182d8  `beq ph$182f3`  taken→ph$182f3  位=Z  支配STY=否  taken直达STY且值不被覆盖的臂=ph$182d1,ph$182dc,ph$182e7,ph$182ef  服务臂=ph$182d1  来源=inline@ph$182d6 `and #$c0`  可复算 a_load>a_and
    [臂] bmi ph$182da  `bmi ph$182f1`  taken→ph$182f1  位=N  支配STY=否  taken直达STY且值不被覆盖的臂=ph$182d1,ph$182dc,ph$182e7,ph$182ef  服务臂=ph$182d1  来源=inline@ph$182d6 `and #$c0`  可复算 a_load>a_and
    [臂] bne ph$182de  `bne ph$182f1`  taken→ph$182f1  位=Z  支配STY=否  taken直达STY且值不被覆盖的臂=ph$182d1,ph$182dc,ph$182e7,ph$182ef  服务臂=ph$182d1,ph$182dc  来源=inline@ph$182dc `ldy #$4f`  可复算 静态定死=恒 taken
    [臂] beq ph$182e5  `beq ph$182f3`  taken→ph$182f3  位=Z  支配STY=否  taken直达STY且值不被覆盖的臂=ph$182d1,ph$182dc,ph$182e7,ph$182ef  服务臂=ph$182d1,ph$182dc  来源=inline@ph$182e3 `and #$c0`  可复算 a_load>a_and
    [臂] bne ph$182ed  `bne ph$182f1`  taken→ph$182f1  位=Z  支配STY=否  taken直达STY且值不被覆盖的臂=ph$182d1,ph$182dc,ph$182e7,ph$182ef  服务臂=ph$182d1,ph$182dc,ph$182e7  来源=inline@ph$182eb `and #$8`  可复算 a_load>a_and
    [值] ph$182d1  `ldy #$50`  imm=$50  可被覆盖于 ph$182dc:ldy,ph$182e7:ldy,ph$182ef:ldy
    [值] ph$182dc  `ldy #$4f`  imm=$4f  可被覆盖于 ph$182e7:ldy,ph$182ef:ldy
    [值] ph$182e7  `ldy #$51`  imm=$51  可被覆盖于 ph$182ef:ldy
    [值] ph$182ef  `ldy #$52`  imm=$52  不可被覆盖（其值直达 STY）

## 汇总
- 站点 4；(站,入口) 组合 4，其中 ldy 割集＝是 4。
- 分支合计 31＝守护 9＋臂 22；可复算 26／UNSUPPORTED 5；静态定死 恒taken 1／恒fall 0。
- 旗标来源 kind：inline 26／jsr 5／entry 0。
- UNSUPPORTED 明细 5 条：
    [臂] bcs@ph$18464  不透明指令 ph$1845f:jsr
    [臂] bcs@ph$1846b  不透明指令 ph$18466:jsr
    [臂] bcs@ph$18484  不透明指令 ph$1847f:jsr
    [臂] bcs@ph$1848b  不透明指令 ph$18486:jsr
    [臂] bcs@ph$18492  不透明指令 ph$1848d:jsr
- jsr 来源臂 5 条（动态层 [R] 取回传旗标）：
    [臂] bcs@ph$18464 ← jsr@ph$1845f
    [臂] bcs@ph$1846b ← jsr@ph$18466
    [臂] bcs@ph$18484 ← jsr@ph$1847f
    [臂] bcs@ph$1848b ← jsr@ph$18486
    [臂] bcs@ph$18492 ← jsr@ph$1848d
- 动态层配方挂钩名册（可复算配方涉及的算子现场，共 22 键，含 entry_a）：
    entry_a ph$18256 ph$1825f ph$18264 ph$18267 ph$1826a ph$18271 ph$18286 ph$1828b ph$18292 ph$1829c ph$1829e ph$182a1 ph$182cb ph$182d3 ph$182e0 ph$182e9 ph$1846f ph$18476 ph$18496 ph$184a0 ph$184a7
