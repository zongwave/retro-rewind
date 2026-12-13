# P5b65 静态层：$446..$44c 读站的取值消费形态

口径＝core 档 $446..$44c；段内顺走＋分支两腿；预算 48 条／深度 3。

## 形态标签计数（全部 668 站／四带真读到本表 24 站／真读到过 bit7=1 17 站）

| 标签 | 全站 | 命中站 | 读到1站 |
|---|---|---|---|
| AT_READ | 75 | 0 | 0 |
| CALL_BEFORE_USE | 9 | 0 | 0 |
| DISCARD_BEFORE_USE | 70 | 0 | 0 |
| FULLBYTE_CMP | 56 | 1 | 1 |
| GATE_BIT7 | 71 | 15 | 8 |
| LOW7_AS_INDEX | 15 | 8 | 7 |
| LOW7_CMP | 24 | 3 | 1 |
| MASK_7F | 55 | 14 | 12 |
| MASK_OTHER | 22 | 1 | 0 |
| NO_FORM_WITHIN_BUDGET | 1 | 0 | 0 |
| OTHER | 26 | 0 | 0 |
| RAW_AS_INDEX | 8 | 1 | 1 |
| RMW_INPLACE | 19 | 0 | 0 |
| STORE_BACK_BIT7SET | 5 | 1 | 1 |
| STORE_BACK_LOW7 | 12 | 3 | 3 |
| STORE_BACK_RAW | 1 | 0 | 0 |
| STORE_OUT | 306 | 2 | 2 |
| STORE_VIA_INDEX | 9 | 3 | 2 |

## 四带真读到过本表的站（静态形态 × 真读笔）

| 站 | 例程 | 指令 | 读笔 | 读到1 | 标签 |
|---|---|---|---|---|---|
| ph$09325 | state28_partnerlock_9321 | `lda $044a,X` | 3 | 3 | MASK_7F<br>LOW7_AS_INDEX:$43 |
| ph$09339 | state28_partnerlock_9321 | `lda $044a,X` | 3 | 3 | MASK_7F<br>LOW7_AS_INDEX:$bf,$4a<br>STORE_BACK_BIT7SET<br>STORE_VIA_INDEX |
| ph$0942a | state50_handoff_9423 | `lda $044a,X` | 2 | 2 | MASK_7F |
| ph$0944f | state50_handoff_9423 | `lda $044a,X` | 2 | 2 | MASK_7F<br>STORE_BACK_LOW7 |
| ph$094ae | state51_handoff_94a7 | `lda $044a,X` | 1 | 1 | MASK_7F |
| ph$094d5 | state51_handoff_94a7 | `lda $044a,X` | 1 | 1 | MASK_7F<br>STORE_BACK_LOW7 |
| ph$09797 | partner_gate_table_978a | `lda $044a,X` | 3 | 3 | MASK_7F<br>LOW7_AS_INDEX:$bf<br>STORE_OUT |
| ph$0a22b | partner_load_a22b | `lda $044a,X` | 66 | 2 | GATE_BIT7:bpl<br>MASK_7F<br>LOW7_AS_INDEX:$bf |
| ph$0a23c | partner_load_a22b | `lda $044a,X` | 2 | 2 | MASK_7F<br>LOW7_AS_INDEX:$4a<br>STORE_BACK_LOW7<br>STORE_VIA_INDEX |
| ph$0a329 | obj_gate_cond_a329 | `lda $044a,X` | 160 | 0 | GATE_BIT7:bpl<br>MASK_7F<br>LOW7_CMP:#$4 |
| ph$12580 | sprite_merge_a580 | `lda $0448,X` | 42 | 18 | GATE_BIT7:bpl<br>MASK_7F |
| ph$132dd | slot_classify_b2dd | `lda $044c,X` | 6105 | 661 | GATE_BIT7:bmi |
| ph$1338f | pair_slot_scan_b38f | `lda $0448,X` | 220 | 12 | GATE_BIT7:bmi |
| ph$1356a | pair_measure_setup_b54a | `lda $0448,X` | 211 | 12 | GATE_BIT7:bpl<br>MASK_7F<br>LOW7_CMP:#$2<br>LOW7_AS_INDEX:$b64d |
| ph$135a0 | pair_measure_setup_b54a | `lda $0448,X` | 220 | 12 | GATE_BIT7:bpl<br>MASK_7F<br>LOW7_AS_INDEX:$b8eb |
| ph$13745 | engage_state_net_b716 | `lda $0448,X` | 1727 | 108 | GATE_BIT7:bpl<br>FULLBYTE_CMP:#$84 |
| ph$18286 | window_state3b_8286 | `lda $0446,X` | 341 | 0 | GATE_BIT7:bmi |
| ph$1846f | slot_selector_a_845c | `lda $0446,X` | 115 | 0 | GATE_BIT7:bpl<br>MASK_OTHER |
| ph$18496 | slot_selector_a_845c | `lda $0446,X` | 113 | 0 | GATE_BIT7:bpl<br>MASK_7F<br>LOW7_CMP:#$2<br>LOW7_AS_INDEX:$84c0<br>STORE_VIA_INDEX |
| ph$184c6 | slot_classify_lo_84c6 | `lda $0446,X` | 233 | 0 | GATE_BIT7:bmi |
| ph$1853c | slot_classify_mid_853c | `lda $0446,X` | 118 | 0 | GATE_BIT7:bmi |
| ph$185b5 | slot_engage_85aa | `lda $0446,X` | 2010 | 0 | GATE_BIT7:bmi |
| ph$19342 | slot_stream_spawn_92f7 | `lda $0448,X` | 4 | 4 | RAW_AS_INDEX:$851c<br>STORE_OUT |
| ph$1e952 | cmd_sprite_delta | `lda $044a,X` | 14320 | 1028 | GATE_BIT7:bpl |

## 逐站形态明细（全部 668 站；腿标 f＝续行、t＝跳转目标）

### ph$08075 `lda $03cc,X` @slot_scan_8058（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$ff

```
  ph$08078      cmp   CMP  RAW 比对 #$ff
  ph$0807a      beq   BRANCH  标志←CMP 分支 `beq ph$80a4`
  ph$0807c[f]  lda   RELOAD  `lda $c7,X`（血统断）
  ph$0807e[f]  and   RELOAD  `and #$7f`
  ph$08082[f]  bne   BRANCH  标志←CMP 分支 `bne ph$8091`
  ph$08084[f]  lda   RELOAD  `lda $43,X`
  ph$08086[f]  and   RELOAD  `and #$7f`
  ph$0808a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$80a1`
  ph$0808c[f]  lda   RELOAD  `lda $03ce,X`
  ph$08091[f]  lda   RELOAD  `lda $03cc,X`
  ph$08094[f]  and   RELOAD  `and #$1`
  ph$08096[f]  beq   BRANCH  标志←and 分支 `beq ph$80a1`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$08091[t]  lda   RELOAD  `lda $03cc,X`
  ph$08094[t]  and   RELOAD  `and #$1`
  ph$08096[t]  beq   BRANCH  标志←and 分支 `beq ph$80a1`
  ph$08098[f]  lda   RELOAD  `lda $c7,X`
  ph$0809d[f]  lda   RELOAD  `lda #$7f`
  ph$080a7[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a9[f]  jsr   OPACITY_CALL  `jsr $a2a9`（血统带进 callee）
  ph$08071[t]  lda   RELOAD  `lda $3c,X`（血统断）
  ph$08073[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$80a4`
  ph$08075[f]  lda   RELOAD  `lda $03cc,X`
  ph$0807a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$80a4`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
```

### ph$0808c `lda $03ce,X` @slot_scan_8058（WIDE_X；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0808f      sta   STORE  RAW 写回 `sta $c7,X`
  ph$08091      lda   RELOAD  `lda $03cc,X`（血统断）
  ph$08094      and   RELOAD  `and #$1`
  ph$08096      beq   BRANCH  标志←and 分支 `beq ph$80a1`
  ph$08098[f]  lda   RELOAD  `lda $c7,X`
  ph$0809d[f]  lda   RELOAD  `lda #$7f`
  ph$080a7[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a9[f]  jsr   OPACITY_CALL  `jsr $a2a9`
  ph$08071[t]  lda   RELOAD  `lda $3c,X`
  ph$08073[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$80a4`
  ph$08075[f]  lda   RELOAD  `lda $03cc,X`
  ph$0807a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$80a4`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a9[f]  jsr   OPACITY_CALL  `jsr $a2a9`
  ph$08071[t]  lda   RELOAD  `lda $3c,X`
  ph$08073[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$80a4`
  ph$08075[f]  lda   RELOAD  `lda $03cc,X`
  ph$0807a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$80a4`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
```

### ph$08091 `lda $03cc,X` @slot_scan_8058（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$08094      and   MASK  and #$1
  ph$08096      beq   BRANCH  标志←MASK 分支 `beq ph$80a1`
  ph$08098[f]  lda   RELOAD  `lda $c7,X`（血统断）
  ph$0809d[f]  lda   RELOAD  `lda #$7f`
  ph$080a7[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a9[f]  jsr   OPACITY_CALL  `jsr $a2a9`
  ph$08071[t]  lda   RELOAD  `lda $3c,X`
  ph$08073[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$80a4`
  ph$08075[f]  lda   RELOAD  `lda $03cc,X`
  ph$0807a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$80a4`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
  ph$080a9[f]  jsr   OPACITY_CALL  `jsr $a2a9`（血统带进 callee）
  ph$08071[t]  lda   RELOAD  `lda $3c,X`（血统断）
  ph$08073[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$80a4`
  ph$08075[f]  lda   RELOAD  `lda $03cc,X`
  ph$0807a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$80a4`
  ph$080a7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8071`
```

### ph$080a1 `inc $03cc,X` @slot_scan_8058（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$080a1      inc   RMW_INPLACE  就地读-改-写，值不进 A（`inc $03cc,X`）
```

### ph$080b4 `inc $03c1,X` @slot_animator_jmpi_80ad（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$080b4      inc   RMW_INPLACE  就地读-改-写，值不进 A（`inc $03c1,X`）
```

### ph$084ce `lda $044a,X` @anim_tag_848d（INDEX_SLOT；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$084d1      bpl   BRANCH  标志←READ 分支 `bpl ph$853d`
  ph$084d3[f]  lda   RELOAD  `lda $c7,X`（血统断）
  ph$084d5[f]  and   RELOAD  `and #$7f`
  ph$084d9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$853d`
  ph$084db[f]  lda   RELOAD  `lda $55,X`
  ph$084dd[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$853d`
  ph$084df[f]  lda   RELOAD  `lda $044a,X`
  ph$084e2[f]  and   RELOAD  `and #$7f`
  ph$084e8[f]  jsr   OPACITY_CALL  `jsr $a34c`
  ph$0853d[t]  rts   END  `rts $0404`
  ph$0853d[t]  rts   END  `rts $0404`
  ph$0853d[t]  rts   END  `rts $0404`
```

### ph$084df `lda $044a,X` @anim_tag_848d（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$084e2      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$084e4      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$084e7      tay   CARRY  Y←LOW7
  ph$084e8      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$08520 `ldy $044a,X` @anim_tag_848d（INDEX_SLOT；读笔 0／读到 1 0）
标签 STORE_VIA_INDEX

```
  ph$08523      lda   RELOAD  `lda #$c0`
  ph$08525      sta   STORE_INDEX  地址←Y←RAW 写回 表@$30f（`sta $030f,Y`）
  ph$08528      lda   RELOAD  `lda $29`
  ph$0852a      eor   RELOAD  `eor #$ff`
  ph$0852d      adc   RELOAD  `adc #$1`
  ph$08531      lda   RELOAD  `lda $29`
  ph$08533      lsr   RELOAD  `lsr #$4a`
  ph$08534      lsr   RELOAD  `lsr #$4a`
  ph$08535      lsr   RELOAD  `lsr #$4a`
  ph$08536      lsr   RELOAD  `lsr #$bc`
  ph$0853a      sta   STORE_INDEX  地址←Y←RAW 写回 表@$316（`sta $0316,Y`）
  ph$0853d      rts   END  `rts $0404`
```

### ph$08537 `ldy $044a,X` @anim_tag_848d（INDEX_SLOT；读笔 0／读到 1 0）
标签 STORE_VIA_INDEX

```
  ph$0853a      sta   STORE_INDEX  地址←Y←RAW 写回 表@$316（`sta $0316,Y`）
  ph$0853d      rts   END  `rts $0404`
```

### ph$08633 `lda $044a,X` @anim_opp_mark_861f（INDEX_SLOT；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$4 + RAW_AS_INDEX:$4a + STORE_VIA_INDEX

```
  ph$08636      tay   CARRY  Y←RAW
  ph$08637      lda   TABLE_INDEX  Y←RAW 索引 表@$4a（`lda $004a,Y`）
  ph$08637      lda   RELOAD  `lda $004a,Y`（血统断）
  ph$0863a      and   RELOAD  `and #$a0`
  ph$0863c      bne   BRANCH  标志←and 分支 `bne ph$865f`
  ph$0863e[f]  cpy   CMP  RAW 比对 #$4
  ph$08640[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$865f`
  ph$08642[f]  lda   TABLE_INDEX  Y←RAW 索引 表@$4a（`lda $004a,Y`）
  ph$08642[f]  lda   RELOAD  `lda $004a,Y`
  ph$08645[f]  ora   RELOAD  `ora #$20`
  ph$08647[f]  sta   STORE_INDEX  地址←Y←RAW 写回 表@$4a（`sta $004a,Y`）
  ph$0864a[f]  lda   RELOAD  `lda #$7f`
  ph$0864c[f]  sta   STORE_INDEX  地址←Y←RAW 写回 表@$43（`sta $0043,Y`）
  ph$0864f[f]  lda   RELOAD  `lda $0446,X`
  ph$08652[f]  ora   RELOAD  `ora #$80`
  ph$08657[f]  lda   RELOAD  `lda $044a,X`
  ph$0865a[f]  ora   RELOAD  `ora #$80`
  ph$08661[f]  bne   BRANCH  标志←ora 分支 `bne ph$8667`
  ph$08663[f]  lda   RELOAD  `lda #$0`
  ph$08667[f]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
  ph$08667[t]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
  ph$08661[t]  bne   BRANCH  标志←CMP 分支 `bne ph$8667`
  ph$08663[f]  lda   RELOAD  `lda #$0`
  ph$08667[f]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
  ph$08667[t]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
  ph$08661[t]  bne   BRANCH  标志←and 分支 `bne ph$8667`
  ph$08663[f]  lda   RELOAD  `lda #$0`
  ph$08667[f]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
  ph$08667[t]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
```

### ph$0864f `lda $0446,X` @anim_opp_mark_861f（INDEX_SLOT；读笔 0／读到 1 0）
标签 STORE_BACK_BIT7SET

```
  ph$08652      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$08654      sta   STORE  BIT7SET 写回 `sta $0446,X`（落回本表）
  ph$08657      lda   RELOAD  `lda $044a,X`（血统断）
  ph$0865a      ora   RELOAD  `ora #$80`
  ph$08661      bne   BRANCH  标志←ora 分支 `bne ph$8667`
  ph$08663[f]  lda   RELOAD  `lda #$0`
  ph$08667[f]  jsr   OPACITY_CALL  `jsr $9de5`
  ph$08667[t]  jsr   OPACITY_CALL  `jsr $9de5`
```

### ph$08657 `lda $044a,X` @anim_opp_mark_861f（INDEX_SLOT；读笔 0／读到 1 0）
标签 STORE_BACK_BIT7SET

```
  ph$0865a      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$0865c      sta   STORE  BIT7SET 写回 `sta $044a,X`（落回本表）
  ph$08661      bne   BRANCH  标志←ALU 分支 `bne ph$8667`
  ph$08663[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$08667[f]  jsr   OPACITY_CALL  `jsr $9de5`
  ph$08667[t]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
```

### ph$08795 `lda $041e,X` @state26_gate_876b（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$08798      bne   BRANCH  标志←READ 分支 `bne ph$87ad`
  ph$0879a[f]  lda   RELOAD  `lda $bf,X`（血统断）
  ph$0879e[f]  bne   BRANCH  标志←CMP 分支 `bne ph$87a5`
  ph$087a0[f]  lda   RELOAD  `lda #$28`
  ph$087a4[f]  rts   END  `rts $26a9`
  ph$087a5[t]  lda   RELOAD  `lda #$26`
  ph$087a9[t]  jsr   OPACITY_CALL  `jsr $9de5`
  ph$087af[t]  bne   BRANCH  标志←READ 分支 `bne ph$87bb`
  ph$087b1[f]  lda   RELOAD  `lda #$12`（血统断）
  ph$087b5[f]  lda   RELOAD  `lda $4a,X`
  ph$087b7[f]  and   RELOAD  `and #$3f`
  ph$087bb[f]  jsr   OPACITY_CALL  `jsr $9de5`
  ph$087bb[t]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
```

### ph$08a7d `lda $0361,X` @slot_service_main_8a5d（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$6

```
  ph$08a80      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$08a82      cmp   CMP  LOW7 比对 #$6
  ph$08a84      beq   BRANCH  标志←CMP 分支 `beq ph$8a97`
  ph$08a86[f]  lda   RELOAD  `lda $03e0,X`（血统断）
  ph$08a8b[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$8a97`
  ph$08a8f[f]  lda   RELOAD  `lda $0432,Y`
  ph$08a92[f]  adc   RELOAD  `adc #$1`
  ph$08a9a[f]  bpl   BRANCH  标志←adc 分支 `bpl ph$8aa1`
  ph$08a9c[f]  lda   RELOAD  `lda $0`
  ph$08aa1[f]  lda   RELOAD  `lda $bf,X`
  ph$08aa5[f]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08aa1[t]  lda   RELOAD  `lda $bf,X`
  ph$08aa5[t]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08a9a[t]  bpl   BRANCH  标志←CMP 分支 `bpl ph$8aa1`
  ph$08a9c[f]  lda   RELOAD  `lda $0`
  ph$08aa1[f]  lda   RELOAD  `lda $bf,X`
  ph$08aa5[f]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08aa1[t]  lda   RELOAD  `lda $bf,X`
  ph$08aa5[t]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08a9a[t]  bpl   BRANCH  标志←CMP 分支 `bpl ph$8aa1`
  ph$08a9c[f]  lda   RELOAD  `lda $0`（血统断）
  ph$08aa1[f]  lda   RELOAD  `lda $bf,X`
  ph$08aa5[f]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08aa9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$8aae`
  ph$08af4[t]  lda   RELOAD  `lda #$9`
  ph$08af6[t]  jsr   OPACITY_CALL  `jsr $a370`
  ph$08aa1[t]  lda   RELOAD  `lda $bf,X`（血统断）
  ph$08aa5[t]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08aa9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$8aae`
  ph$08af4[t]  lda   RELOAD  `lda #$9`
  ph$08af6[t]  jsr   OPACITY_CALL  `jsr $a370`
```

### ph$08a86 `lda $03e0,X` @slot_service_main_8a5d（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$2 + RAW_AS_INDEX:$432 + STORE_VIA_INDEX

```
  ph$08a89      cmp   CMP  RAW 比对 #$2
  ph$08a8b      bcs   BRANCH  标志←CMP 分支 `bcs ph$8a97`
  ph$08a8d[f]  tay   CARRY  Y←RAW
  ph$08a8f[f]  lda   TABLE_INDEX  Y←RAW 索引 表@$432（`lda $0432,Y`）
  ph$08a8f[f]  lda   RELOAD  `lda $0432,Y`（血统断）
  ph$08a92[f]  adc   RELOAD  `adc #$1`
  ph$08a94[f]  sta   STORE_INDEX  地址←Y←RAW 写回 表@$432（`sta $0432,Y`）
  ph$08a9a[f]  bpl   BRANCH  标志←adc 分支 `bpl ph$8aa1`
  ph$08a9c[f]  lda   RELOAD  `lda $0`
  ph$08aa1[f]  lda   RELOAD  `lda $bf,X`
  ph$08aa5[f]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08aa9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$8aae`
  ph$08af4[t]  lda   RELOAD  `lda #$9`
  ph$08af6[t]  jsr   OPACITY_CALL  `jsr $a370`（血统带进 callee）
  ph$08aa1[t]  lda   RELOAD  `lda $bf,X`
  ph$08aa5[t]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08aa9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$8aae`
  ph$08af4[t]  lda   RELOAD  `lda #$9`
  ph$08af6[t]  jsr   OPACITY_CALL  `jsr $a370`（血统带进 callee）
  ph$08a9a[t]  bpl   BRANCH  标志←CMP 分支 `bpl ph$8aa1`
  ph$08a9c[f]  lda   RELOAD  `lda $0`（血统断）
  ph$08aa1[f]  lda   RELOAD  `lda $bf,X`
  ph$08aa5[f]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08aa9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$8aae`
  ph$08af4[t]  lda   RELOAD  `lda #$9`
  ph$08af6[t]  jsr   OPACITY_CALL  `jsr $a370`
  ph$08aa1[t]  lda   RELOAD  `lda $bf,X`（血统断）
  ph$08aa5[t]  beq   BRANCH  标志←CMP 分支 `beq ph$8af4`
  ph$08aa9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$8aae`
  ph$08af4[t]  lda   RELOAD  `lda #$9`
  ph$08af6[t]  jsr   OPACITY_CALL  `jsr $a370`
```

### ph$08a97 `dec $0432,X` @slot_service_main_8a5d（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$08a97      dec   RMW_INPLACE  就地读-改-写，值不进 A（`dec $0432,X`）
```

### ph$08b6d `dec $0432,X` @slot_anim_watch_8b31（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$08b6d      dec   RMW_INPLACE  就地读-改-写，值不进 A（`dec $0432,X`）
```

### ph$08b78 `and ($32),Y` @slot_anim_watch_8b31（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:and

```
  ph$08b78      and   AT_READ  读数在读取指令本身里就地参与运算（and `and ($32),Y`）
  ph$08b7c      and   RELOAD  `and $36,X`（血统断）
```

### ph$08c3d `ora ($2),Y` @slot_snd_statee_8bfe（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$08c3d      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($2),Y`）
  ph$08c47      asl   RELOAD  `asl #$8`（血统断）
```

### ph$08c9f `lda $03c1,X` @slot_stream_arm_8c86（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$08ca2      and   MASK  and #$2
  ph$08ca4      beq   BRANCH  标志←MASK 分支 `beq ph$8cae`
  ph$08ca6[f]  lda   RELOAD  `lda #$e7`（血统断）
  ph$08caa[f]  lda   RELOAD  `lda #$8c`
  ph$08cae[f]  lda   RELOAD  `lda #$d7`
  ph$08cb2[f]  lda   RELOAD  `lda #$8c`
  ph$08cb8[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8cd0`
  ph$08cba[f]  lda   RELOAD  `lda $0034`
  ph$08cbd[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$8cd0`
  ph$08cc2[f]  lda   RELOAD  `lda $8ceb,Y`
  ph$08cc6[f]  adc   RELOAD  `adc $2b`
  ph$08cca[f]  lda   RELOAD  `lda $2c`
  ph$08ccc[f]  adc   RELOAD  `adc #$0`
  ph$08cd0[f]  jsr   OPACITY_CALL  `jsr $9f98`
  ph$08cd0[t]  jsr   OPACITY_CALL  `jsr $9f98`
  ph$08cd0[t]  jsr   OPACITY_CALL  `jsr $9f98`
  ph$08cae[t]  lda   RELOAD  `lda #$d7`（血统断）
  ph$08cb2[t]  lda   RELOAD  `lda #$8c`
  ph$08cb8[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$8cd0`
  ph$08cba[f]  lda   RELOAD  `lda $0034`
  ph$08cbd[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$8cd0`
  ph$08cc2[f]  lda   RELOAD  `lda $8ceb,Y`
  ph$08cc6[f]  adc   RELOAD  `adc $2b`
  ph$08cca[f]  lda   RELOAD  `lda $2c`
  ph$08ccc[f]  adc   RELOAD  `adc #$0`
  ph$08cd0[f]  jsr   OPACITY_CALL  `jsr $9f98`
  ph$08cd0[t]  jsr   OPACITY_CALL  `jsr $9f98`
  ph$08cd0[t]  jsr   OPACITY_CALL  `jsr $9f98`
```

### ph$08f5a `lda $03c1,X` @state1c1d_sel_8f51（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$08f5d      and   MASK  and #$2
  ph$08f5f      bne   BRANCH  标志←MASK 分支 `bne ph$8f63`
  ph$08f63[f]  tya   RELOAD  `tya $7020`（血统断）
  ph$08f64[f]  jsr   OPACITY_CALL  `jsr $a370`
  ph$08f63[t]  tya   RELOAD  `tya $7020`（血统断）
  ph$08f64[t]  jsr   OPACITY_CALL  `jsr $a370`
```

### ph$08f96 `lda $044a,X` @state1e_pairlink_8f72（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$08f99      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$08f9b      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$08f9e      tay   CARRY  Y←LOW7
  ph$08f9f      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$09008 `lda $044a,X` @pairrespawn_9004（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_AS_INDEX:$bf

```
  ph$0900b      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0900d      tay   CARRY  Y←LOW7
  ph$0900e      lda   TABLE_INDEX  Y←LOW7 索引 表@$bf（`lda $00bf,Y`）
  ph$0900e      lda   RELOAD  `lda $00bf,Y`（血统断）
  ph$09013      bne   BRANCH  标志←CMP 分支 `bne ph$901a`
  ph$09015[f]  lda   RELOAD  `lda #$5c`
  ph$09019[f]  rts   END  `rts $2620`
  ph$0901a[t]  jsr   OPACITY_CALL  `jsr $a026`（血统带进 callee）
```

### ph$09043 `lda $044a,X` @pairrespawn_9004（INDEX_SLOT；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + STORE_BACK_LOW7

```
  ph$09046      bpl   BRANCH  标志←READ 分支 `bpl ph$909d`
  ph$09048[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0904a[f]  sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$0904e[f]  tay   CARRY  Y←LOW7
  ph$0904f[f]  jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
  ph$0909d[t]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
```

### ph$092d9 `lda $044a,X` @partner_reset_92c4（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$092dc      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$092de      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$092e1      tay   CARRY  Y←LOW7
  ph$092e2      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$09325 `lda $044a,X` @state28_partnerlock_9321（INDEX_SLOT；读笔 3／读到 1 3）
标签 MASK_7F + LOW7_AS_INDEX:$43

```
  ph$09328      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0932a      tay   CARRY  Y←LOW7
  ph$0932b      lda   TABLE_INDEX  Y←LOW7 索引 表@$43（`lda $0043,Y`）
  ph$0932b      lda   RELOAD  `lda $0043,Y`（血统断）
  ph$0932e      bmi   BRANCH  标志←LOAD 分支 `bmi ph$9331`
  ph$09330[f]  rts   END  `rts $2620`
  ph$09331[t]  jsr   OPACITY_CALL  `jsr $a026`（血统带进 callee）
```

### ph$09339 `lda $044a,X` @state28_partnerlock_9321（INDEX_SLOT；读笔 3／读到 1 3）
标签 MASK_7F + LOW7_AS_INDEX:$bf,$4a + STORE_BACK_BIT7SET + STORE_VIA_INDEX

```
  ph$0933c      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$0933e      sta   STORE  BIT7SET 写回 `sta $044a,X`（落回本表）
  ph$09341      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$09343      tay   CARRY  Y←LOW7
  ph$09344      lda   TABLE_INDEX  Y←LOW7 索引 表@$bf（`lda $00bf,Y`）
  ph$09344      lda   RELOAD  `lda $00bf,Y`（血统断）
  ph$0934a      lda   RELOAD  `lda #$7f`
  ph$0934c      sta   STORE_INDEX  地址←Y←LOW7 写回 表@$43（`sta $0043,Y`）
  ph$0934f      sta   STORE_INDEX  地址←Y←LOW7 写回 表@$c7（`sta $00c7,Y`）
  ph$09352      lda   TABLE_INDEX  Y←LOW7 索引 表@$4a（`lda $004a,Y`）
  ph$09352      lda   RELOAD  `lda $004a,Y`
  ph$09355      ora   RELOAD  `ora #$2`
  ph$09357      sta   STORE_INDEX  地址←Y←LOW7 写回 表@$4a（`sta $004a,Y`）
  ph$0935a      lda   RELOAD  `lda #$23`
  ph$0935e      lda   RELOAD  `lda #$4`
  ph$09362      lda   RELOAD  `lda #$0`
  ph$09364      sta   STORE_INDEX  地址←Y←LOW7 写回 表@$3e7（`sta $03e7,Y`）
  ph$09367      sta   STORE_INDEX  地址←Y←LOW7 写回 表@$3c8（`sta $03c8,Y`）
  ph$0936a      lda   RELOAD  `lda $9383,X`
  ph$0936e      lda   RELOAD  `lda #$2`
  ph$09370      jsr   OPACITY_CALL  `jsr $a338`（血统带进 callee）
```

### ph$09399 `lda $044a,X` @state4f_timer_9385（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F

```
  ph$0939c      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0939e      tay   CARRY  Y←LOW7
  ph$0939f      lda   RELOAD  `lda #$5`（血统断）
  ph$093a1      jsr   OPACITY_CALL  `jsr $9fc9`（血统带进 callee）
```

### ph$093ba `lda $044a,X` @state4f_timer_9385（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_AS_INDEX:$3e7 + STORE_VIA_INDEX

```
  ph$093bd      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$093bf      tay   CARRY  Y←LOW7
  ph$093c0      lda   TABLE_INDEX  Y←LOW7 索引 表@$3e7（`lda $03e7,Y`）
  ph$093c0      lda   RELOAD  `lda $03e7,Y`（血统断）
  ph$093c5      bcc   BRANCH  标志←CMP 分支 `bcc ph$9417`
  ph$093c7[f]  lda   RELOAD  `lda #$0`
  ph$093cb[f]  lda   RELOAD  `lda #$1b`
  ph$093cd[f]  sta   STORE_INDEX  地址←Y←LOW7 写回 表@$43（`sta $0043,Y`）
  ph$093d0[f]  lda   RELOAD  `lda $044a,X`
  ph$093d3[f]  and   RELOAD  `and #$7f`
  ph$093d8[f]  jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
  ph$09417[t]  lda   RELOAD  `lda #$57`
  ph$0941b[t]  lda   RELOAD  `lda #$24`
  ph$0941f[t]  jsr   OPACITY_CALL  `jsr $9de5`（血统带进 callee）
```

### ph$093d0 `lda $044a,X` @state4f_timer_9385（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$093d3      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$093d5      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$093d8      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$0942a `lda $044a,X` @state50_handoff_9423（INDEX_SLOT；读笔 2／读到 1 2）
标签 MASK_7F

```
  ph$0942d      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0942f      tay   CARRY  Y←LOW7
  ph$09430      lda   RELOAD  `lda #$c`（血统断）
  ph$09432      jsr   OPACITY_CALL  `jsr $9fc9`（血统带进 callee）
```

### ph$0944f `lda $044a,X` @state50_handoff_9423（INDEX_SLOT；读笔 2／读到 1 2）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$09452      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$09454      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$09457      tay   CARRY  Y←LOW7
  ph$09458      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$094ae `lda $044a,X` @state51_handoff_94a7（INDEX_SLOT；读笔 1／读到 1 1）
标签 MASK_7F

```
  ph$094b1      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$094b3      tay   CARRY  Y←LOW7
  ph$094b4      lda   RELOAD  `lda #$e`（血统断）
  ph$094b6      jsr   OPACITY_CALL  `jsr $9fc9`（血统带进 callee）
```

### ph$094d5 `lda $044a,X` @state51_handoff_94a7（INDEX_SLOT；读笔 1／读到 1 1）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$094d8      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$094da      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$094dd      tay   CARRY  Y←LOW7
  ph$094de      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$0951f `lda $044a,X` @state52_release_9518（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F

```
  ph$09522      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$09524      tay   CARRY  Y←LOW7
  ph$09525      lda   RELOAD  `lda #$6`（血统断）
  ph$09527      jsr   OPACITY_CALL  `jsr $9fc9`（血统带进 callee）
```

### ph$09554 `lda $044a,X` @state52_release_9518（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_AS_INDEX:$3e7

```
  ph$09557      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$09559      tay   CARRY  Y←LOW7
  ph$0955a      lda   TABLE_INDEX  Y←LOW7 索引 表@$3e7（`lda $03e7,Y`）
  ph$0955a      lda   RELOAD  `lda $03e7,Y`（血统断）
  ph$0955f      bcc   BRANCH  标志←CMP 分支 `bcc ph$959b`
  ph$09561[f]  lda   RELOAD  `lda $044a,X`
  ph$09564[f]  and   RELOAD  `and #$7f`
  ph$0956a[f]  jsr   OPACITY_CALL  `jsr $a34c`
  ph$0959b[t]  rts   END  `rts $2e2d`
```

### ph$09561 `lda $044a,X` @state52_release_9518（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$09564      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$09566      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$09569      tay   CARRY  Y←LOW7
  ph$0956a      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$095a5 `lda $044a,X` @state53_flag_setter_95a1（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_AS_INDEX:$43

```
  ph$095a8      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$095aa      tay   CARRY  Y←LOW7
  ph$095ab      lda   TABLE_INDEX  Y←LOW7 索引 表@$43（`lda $0043,Y`）
  ph$095ab      lda   RELOAD  `lda $0043,Y`（血统断）
  ph$095ae      bmi   BRANCH  标志←LOAD 分支 `bmi ph$95b1`
  ph$095b0[f]  rts   END  `rts $2620`
  ph$095b1[t]  jsr   OPACITY_CALL  `jsr $a026`（血统带进 callee）
```

### ph$095b4 `lda $044a,X` @state53_flag_setter_95a1（INDEX_SLOT；读笔 0／读到 1 0）
标签 STORE_BACK_BIT7SET

```
  ph$095b7      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$095b9      sta   STORE  BIT7SET 写回 `sta $044a,X`（落回本表）
  ph$095bc      lda   RELOAD  `lda $004a,Y`（血统断）
  ph$095bf      ora   RELOAD  `ora #$2`
  ph$095c4      lda   RELOAD  `lda #$7f`
  ph$095c9      lda   RELOAD  `lda #$8`
  ph$095cb      jsr   OPACITY_CALL  `jsr $9fc9`
```

### ph$095df `lda $044a,X` @state53_flag_setter_95a1（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$095e2      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$095e4      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$095e7      tay   CARRY  Y←LOW7
  ph$095e8      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$0961b `lda $044a,X` @state54_reset_9617（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_AS_INDEX:$43

```
  ph$0961e      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$09620      tay   CARRY  Y←LOW7
  ph$09621      lda   TABLE_INDEX  Y←LOW7 索引 表@$43（`lda $0043,Y`）
  ph$09621      lda   RELOAD  `lda $0043,Y`（血统断）
  ph$09624      bmi   BRANCH  标志←LOAD 分支 `bmi ph$9627`
  ph$09626[f]  rts   END  `rts $4abd`
  ph$09627[t]  lda   RELOAD  `lda $044a,X`
  ph$0962a[t]  ora   RELOAD  `ora #$80`
  ph$0962f[t]  jsr   OPACITY_CALL  `jsr $a026`（血统带进 callee）
```

### ph$09627 `lda $044a,X` @state54_reset_9617（INDEX_SLOT；读笔 0／读到 1 0）
标签 STORE_BACK_BIT7SET

```
  ph$0962a      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$0962c      sta   STORE  BIT7SET 写回 `sta $044a,X`（落回本表）
  ph$0962f      jsr   OPACITY_CALL  `jsr $a026`（血统带进 callee）
```

### ph$0967a `lda $044a,X` @state55_release_9659（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$0967d      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0967f      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$09682      tay   CARRY  Y←LOW7
  ph$09683      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$096bf `lda $044a,X` @state55_release_9659（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F

```
  ph$096c2      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$096c4      tay   CARRY  Y←LOW7
  ph$096c5      lda   RELOAD  `lda #$4`（血统断）
  ph$096c7      jsr   OPACITY_CALL  `jsr $9fc9`（血统带进 callee）
```

### ph$09797 `lda $044a,X` @partner_gate_table_978a（INDEX_SLOT；读笔 3／读到 1 3）
标签 MASK_7F + LOW7_AS_INDEX:$bf + STORE_OUT

```
  ph$0979a      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0979c      tay   CARRY  Y←LOW7
  ph$0979d      sta   STORE  LOW7 写回 `sta $1b`
  ph$0979f      lda   TABLE_INDEX  Y←LOW7 索引 表@$bf（`lda $00bf,Y`）
  ph$0979f      lda   RELOAD  `lda $00bf,Y`（血统断）
  ph$097a3      lda   RELOAD  `lda $97b9,Y`
  ph$097a6      bmi   BRANCH  标志←LOAD 分支 `bmi ph$97b5`
  ph$097aa[f]  lda   RELOAD  `lda $041e,Y`
  ph$097af[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$97b5`
  ph$097b1[f]  lda   RELOAD  `lda #$5f`
  ph$097b5[f]  jsr   OPACITY_CALL  `jsr $9de5`
  ph$097b5[t]  jsr   OPACITY_CALL  `jsr $9de5`
  ph$097b5[t]  jsr   OPACITY_CALL  `jsr $9de5`
```

### ph$098d8 `inc $03c1,X` @state5e_relay_98c0（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$098d8      inc   RMW_INPLACE  就地读-改-写，值不进 A（`inc $03c1,X`）
```

### ph$09905 `lda $044a,X` @state5f_partner_98f3（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + STORE_BACK_LOW7

```
  ph$09908      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0990a      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$0990d      tay   CARRY  Y←LOW7
  ph$0990e      jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
```

### ph$09ab0 `lda $0371,X` @state72_table_9a9e（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$09ab3      bpl   BRANCH  标志←READ 分支 `bpl ph$9ac1`
  ph$09ab5[f]  lda   RELOAD  `lda $bf,X`（血统断）
  ph$09ab8[f]  sbc   RELOAD  `sbc #$12`
  ph$09abb[f]  lda   RELOAD  `lda $9ad5,Y`
  ph$09abe[f]  jsr   OPACITY_CALL  `jsr $c006`
  ph$09ac1[t]  jsr   OPACITY_CALL  `jsr $a026`（血统带进 callee）
```

### ph$09ad5 `and ($21,X)` @state72_table_9a9e（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:and

```
  ph$09ad5      and   AT_READ  读数在读取指令本身里就地参与运算（and `and ($21,X)`）
```

### ph$09b8a `lda $044a,X` @state76_relay_9b6b（INDEX_SLOT；读笔 0／读到 1 0）
标签 RAW_AS_INDEX:$454

```
  ph$09b8d      tay   CARRY  Y←RAW
  ph$09b8e      lda   TABLE_INDEX  Y←RAW 索引 表@$454（`lda $0454,Y`）
  ph$09b8e      lda   RELOAD  `lda $0454,Y`（血统断）
  ph$09b92      jsr   OPACITY_CALL  `jsr $a359`
```

### ph$09c64 `ora ($18,X)` @state79_pos_9c20（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$09c64      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($18,X)`）
  ph$09c66      ora   RELOAD  `ora ($a0,X)`（血统断）
  ph$09c6b      ora   RELOAD  `ora ($2,X)`
  ph$09c6f      ora   RELOAD  `ora $6`
  ph$09c73      ora   RELOAD  `ora #$ff`
```

### ph$09c66 `ora ($a0,X)` @state79_pos_9c20（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$09c66      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($a0,X)`）
  ph$09c6b      ora   RELOAD  `ora ($2,X)`（血统断）
  ph$09c6f      ora   RELOAD  `ora $6`
  ph$09c73      ora   RELOAD  `ora #$ff`
```

### ph$09c6b `ora ($2,X)` @state79_pos_9c20（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$09c6b      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($2,X)`）
  ph$09c6f      ora   RELOAD  `ora $6`（血统断）
  ph$09c73      ora   RELOAD  `ora #$ff`
```

### ph$09ce4 `ora ($2,X)` @state7a_relay_9c7f（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$09ce4      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($2,X)`）
```

### ph$09d5b `lda $044a,X` @state7e_pursuit_9d46（INDEX_SLOT；读笔 0／读到 1 0）
标签 RAW_AS_INDEX:$454

```
  ph$09d5e      tay   CARRY  Y←RAW
  ph$09d5f      lda   TABLE_INDEX  Y←RAW 索引 表@$454（`lda $0454,Y`）
  ph$09d5f      lda   RELOAD  `lda $0454,Y`（血统断）
  ph$09d63      lda   RELOAD  `lda $0077,Y`
  ph$09d66      sbc   RELOAD  `sbc $77,X`
  ph$09d68      lda   RELOAD  `lda $0080,Y`
  ph$09d6b      sbc   RELOAD  `sbc $80,X`
  ph$09d6d      beq   BRANCH  标志←sbc 分支 `beq ph$9d8e`
  ph$09d6f[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$9d81`
  ph$09d72[f]  lda   RELOAD  `lda #$4`
  ph$09d74[f]  adc   RELOAD  `adc $77,X`
  ph$09d78[f]  lda   RELOAD  `lda #$0`
  ph$09d7a[f]  adc   RELOAD  `adc $80,X`
  ph$09d7e[f]  jmp   END  `jmp $9d8e`
  ph$09d82[t]  lda   RELOAD  `lda $77,X`
  ph$09d84[t]  sbc   RELOAD  `sbc #$4`
  ph$09d88[t]  lda   RELOAD  `lda $80,X`
  ph$09d8a[t]  sbc   RELOAD  `sbc #$0`
  ph$09d8e[t]  jsr   OPACITY_CALL  `jsr $a359`
  ph$09d8e[t]  jsr   OPACITY_CALL  `jsr $a359`
```

### ph$09f9f `lda ($29),Y` @slot_stream_countdown_9f98（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + FULLBYTE_CMP:#$fe

```
  ph$09fa1      bpl   BRANCH  标志←READ 分支 `bpl ph$9fb6`
  ph$09fa3[f]  cmp   CMP  RAW 比对 #$fe
  ph$09fa5[f]  bne   BRANCH  标志←CMP 分支 `bne ph$9fb1`
  ph$09fa7[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$09fac[f]  lda   RELOAD  `lda ($29),Y`
  ph$09fae[f]  jmp   END  `jmp $9fb6`
```

### ph$09fac `lda ($29),Y` @slot_stream_countdown_9f98（ALIAS；读笔 0／读到 1 0）
标签 OTHER:END

```
  ph$09fae      jmp   END  `jmp $9fb6`
```

### ph$09fb8 `lda ($2b),Y` @stream_tail_timer_9fb6（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$09fba      sta   STORE  RAW 写回 `sta $55,X`
```

### ph$0a01f `lda $0359,X` @slot_record_copy_9ff5（WIDE_X；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0a022      sta   STORE  RAW 写回 `sta $0359,Y`
  ph$0a025      rts   END  `rts $43b5`
```

### ph$0a0b7 `ora ($12,X)` @scenestream_tail_a0b6（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0a0b7      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($12,X)`）
  ph$0a0b9      eor   RELOAD  `eor ($81,X)`（血统断）
  ph$0a0bc      ora   RELOAD  `ora ($31),Y`
  ph$0a0be      bpl   BRANCH  标志←ora 分支 `bpl ph$a0e1`
  ph$0a0c1[f]  bcc   BRANCH  标志←ora 分支 `bcc ph$a0c5`
  ph$0a0c3[f]  ora   RELOAD  `ora ($20),Y`
```

### ph$0a0b9 `eor ($81,X)` @scenestream_tail_a0b6（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:eor

```
  ph$0a0b9      eor   AT_READ  读数在读取指令本身里就地参与运算（eor `eor ($81,X)`）
  ph$0a0bc      ora   RELOAD  `ora ($31),Y`（血统断）
  ph$0a0be      bpl   BRANCH  标志←ora 分支 `bpl ph$a0e1`
  ph$0a0c1[f]  bcc   BRANCH  标志←ora 分支 `bcc ph$a0c5`
  ph$0a0c3[f]  ora   RELOAD  `ora ($20),Y`
```

### ph$0a0bc `ora ($31),Y` @scenestream_tail_a0b6（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora + GATE_BIT7:bpl

```
  ph$0a0bc      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($31),Y`）
  ph$0a0be      bpl   BRANCH  标志←READ 分支 `bpl ph$a0e1`
  ph$0a0c1[f]  bcc   BRANCH  标志←READ 分支 `bcc ph$a0c5`
  ph$0a0c3[f]  ora   RELOAD  `ora ($20),Y`（血统断）
```

### ph$0a0c3 `ora ($20),Y` @scenestream_tail_a0b6（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0a0c3      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($20),Y`）
```

### ph$0a104 `lda ($29),Y` @scenestream_walk_a0e8（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:$65e + FULLBYTE_CMP:#$7f + STORE_OUT

```
  ph$0a106      bpl   BRANCH  标志←READ 分支 `bpl ph$a11d`
  ph$0a10b[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0a10d[f]  cmp   CMP  LOW7 比对 $65e
  ph$0a110[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$a155`
  ph$0a115[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$0a11a[f]  jmp   END  `jmp $a155`
  ph$0a155[t]  rts   END  `rts $5dee`
  ph$0a11d[t]  cmp   CMP  RAW 比对 #$7f
  ph$0a11f[t]  bne   BRANCH  标志←CMP 分支 `bne ph$a129`
  ph$0a121[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$0a126[f]  jmp   END  `jmp $a155`
  ph$0a129[t]  sta   STORE  RAW 写回 `sta $19`
  ph$0a12b[t]  jsr   OPACITY_CALL  `jsr $a1a3`（血统带进 callee）
```

### ph$0a22b `lda $044a,X` @partner_load_a22b（INDEX_SLOT；读笔 66／读到 1 2）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_AS_INDEX:$bf

```
  ph$0a22e      bpl   BRANCH  标志←READ 分支 `bpl ph$a289`
  ph$0a230[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0a232[f]  tay   CARRY  Y←LOW7
  ph$0a233[f]  lda   TABLE_INDEX  Y←LOW7 索引 表@$bf（`lda $00bf,Y`）
  ph$0a233[f]  lda   RELOAD  `lda $00bf,Y`（血统断）
  ph$0a237[f]  lda   RELOAD  `lda $a28a,Y`
  ph$0a23a[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$a289`
  ph$0a23c[f]  lda   RELOAD  `lda $044a,X`
  ph$0a23f[f]  and   RELOAD  `and #$7f`
  ph$0a245[f]  lda   RELOAD  `lda $43,X`
  ph$0a247[f]  and   RELOAD  `and #$7f`
  ph$0a24b[f]  beq   BRANCH  标志←CMP 分支 `beq ph$a250`
  ph$0a24d[f]  jsr   OPACITY_CALL  `jsr $a34c`
  ph$0a250[t]  lda   RELOAD  `lda #$0`
  ph$0a255[t]  lda   RELOAD  `lda $004a,Y`
  ph$0a258[t]  and   RELOAD  `and #$df`
  ph$0a25d[t]  lda   RELOAD  `lda #$10`
  ph$0a263[t]  lda   RELOAD  `lda $0063,X`
  ph$0a266[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$a26c`
```

### ph$0a23c `lda $044a,X` @partner_load_a22b（INDEX_SLOT；读笔 2／读到 1 2）
标签 MASK_7F + LOW7_AS_INDEX:$4a + STORE_BACK_LOW7 + STORE_VIA_INDEX

```
  ph$0a23f      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0a241      sta   STORE  LOW7 写回 `sta $044a,X`（落回本表）
  ph$0a244      tay   CARRY  Y←LOW7
  ph$0a245      lda   RELOAD  `lda $43,X`（血统断）
  ph$0a247      and   RELOAD  `and #$7f`
  ph$0a24b      beq   BRANCH  标志←CMP 分支 `beq ph$a250`
  ph$0a24d[f]  jsr   OPACITY_CALL  `jsr $a34c`（血统带进 callee）
  ph$0a250[t]  lda   RELOAD  `lda #$0`
  ph$0a255[t]  lda   TABLE_INDEX  Y←LOW7 索引 表@$4a（`lda $004a,Y`）
  ph$0a255[t]  lda   RELOAD  `lda $004a,Y`
  ph$0a258[t]  and   RELOAD  `and #$df`
  ph$0a25a[t]  sta   STORE_INDEX  地址←Y←LOW7 写回 表@$4a（`sta $004a,Y`）
  ph$0a25d[t]  lda   RELOAD  `lda #$10`
  ph$0a263[t]  lda   RELOAD  `lda $0063,X`
  ph$0a266[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$a26c`
  ph$0a268[f]  lda   RELOAD  `lda #$f0`
  ph$0a26c[f]  jsr   OPACITY_CALL  `jsr $9fd9`（血统带进 callee）
  ph$0a26c[t]  jsr   OPACITY_CALL  `jsr $9fd9`（血统带进 callee）
```

### ph$0a329 `lda $044a,X` @obj_gate_cond_a329（INDEX_SLOT；读笔 160／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$4

```
  ph$0a32c      bpl   BRANCH  标志←READ 分支 `bpl ph$a337`
  ph$0a32e[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0a330[f]  cmp   CMP  LOW7 比对 #$4
  ph$0a332[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$a337`
  ph$0a334[f]  jsr   OPACITY_CALL  `jsr $a22b`（血统带进 callee）
  ph$0a337[t]  rts   END  `rts $1b84`
  ph$0a337[t]  rts   END  `rts $1b84`
```

### ph$0a34c `lda $0359,X` @slot_rec_copy_pair_a34c（WIDE_X；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0a34f      sta   STORE  RAW 写回 `sta $0359,Y`
  ph$0a352      lda   RELOAD  `lda $0361,X`（血统断）
  ph$0a358      rts   END  `rts $92b5`
```

### ph$0a352 `lda $0361,X` @slot_rec_copy_pair_a34c（WIDE_X；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0a355      sta   STORE  RAW 写回 `sta $0361,Y`
  ph$0a358      rts   END  `rts $92b5`
```

### ph$0a82e `lda ($29),Y` @hud_build_kick（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0a830      sta   STORE  RAW 写回 `sta $05bd,X`
  ph$0a837      bcc   BRANCH  标志←CMP 分支 `bcc ph$a82e`
  ph$0a839[f]  lda   RELOAD  `lda #$2`（血统断）
  ph$0a83e[f]  txa   RELOAD  `txa $20a2`
  ph$0a843[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$a84c`
  ph$0a847[f]  lda   RELOAD  `lda #$8`
  ph$0a84f[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$a854`
  ph$0a854[f]  jsr   OPACITY_CALL  `jsr $a85e`
  ph$0a854[t]  jsr   OPACITY_CALL  `jsr $a85e`
  ph$0a84f[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$a854`
  ph$0a854[f]  jsr   OPACITY_CALL  `jsr $a85e`
  ph$0a854[t]  jsr   OPACITY_CALL  `jsr $a85e`
  ph$0a82e[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0a837[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$a82e`
  ph$0a839[f]  lda   RELOAD  `lda #$2`
  ph$0a83e[f]  txa   RELOAD  `txa $20a2`
  ph$0a843[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$a84c`
  ph$0a847[f]  lda   RELOAD  `lda #$8`
  ph$0a84f[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$a854`
  ph$0a84f[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$a854`
  ph$0a82e[t]  lda   RELOAD  `lda ($29),Y`
  ph$0a837[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$a82e`
  ph$0a839[f]  lda   RELOAD  `lda #$2`
  ph$0a83e[f]  txa   RELOAD  `txa $20a2`
  ph$0a843[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$a84c`
  ph$0a82e[t]  lda   RELOAD  `lda ($29),Y`
  ph$0a837[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$a82e`
```

### ph$0ac85 `lda ($29),Y` @copy32_record_to_table（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0ac87      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$0ac8e      bcc   BRANCH  标志←CMP 分支 `bcc ph$ac85`
  ph$0ac90[f]  rts   END  `rts $acaf`
  ph$0ac85[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0ac8e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$ac85`
  ph$0ac90[f]  rts   END  `rts $acaf`
  ph$0ac85[t]  lda   RELOAD  `lda ($29),Y`
  ph$0ac8e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$ac85`
  ph$0ac90[f]  rts   END  `rts $acaf`
  ph$0ac85[t]  lda   RELOAD  `lda ($29),Y`
  ph$0ac8e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$ac85`
```

### ph$0ad0c `lda $03c8,X` @timer_clear_if_flag34_8（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$0ad0f      beq   BRANCH  标志←READ 分支 `beq ph$ad1b`
  ph$0ad14[f]  bne   BRANCH  标志←READ 分支 `bne ph$ad1b`
  ph$0ad16[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$0ad1e[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$ad0c`
  ph$0ad0c[t]  lda   RELOAD  `lda $03c8,X`
  ph$0ad0f[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$ad1b`
  ph$0ad1e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$ad0c`
  ph$0ad0c[t]  lda   RELOAD  `lda $03c8,X`（血统断）
  ph$0ad0f[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$ad1b`
  ph$0ad1e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$ad0c`
  ph$0ad0c[t]  lda   RELOAD  `lda $03c8,X`（血统断）
  ph$0ad0f[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$ad1b`
  ph$0ad14[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$ad1b`
  ph$0ad1e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$ad0c`
```

### ph$0ad11 `dec $03c8,X` @timer_clear_if_flag34_8（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$0ad11      dec   RMW_INPLACE  就地读-改-写，值不进 A（`dec $03c8,X`）
```

### ph$0ada3 `lda $03cc,X` @slot_presence_mask_apply（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$ff

```
  ph$0ada6      cmp   CMP  RAW 比对 #$ff
  ph$0ada8      beq   BRANCH  标志←CMP 分支 `beq ph$adb0`
  ph$0adaa[f]  lda   RELOAD  `lda $4`（血统断）
  ph$0adac[f]  and   RELOAD  `and #$94`
  ph$0adb0[f]  lda   RELOAD  `lda #$1`
  ph$0adb4[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$adc5`
  ph$0adb8[f]  lda   RELOAD  `lda $03cc,X`
  ph$0adbd[f]  beq   BRANCH  标志←CMP 分支 `beq ph$adc5`
  ph$0adbf[f]  lda   RELOAD  `lda $4`
  ph$0adc1[f]  and   RELOAD  `and #$62`
  ph$0adc5[f]  rts   END  `rts $19a6`
  ph$0adc5[t]  rts   END  `rts $19a6`
  ph$0adc5[t]  rts   END  `rts $19a6`
  ph$0adb0[t]  lda   RELOAD  `lda #$1`（血统断）
  ph$0adb4[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$adc5`
  ph$0adb8[f]  lda   RELOAD  `lda $03cc,X`
  ph$0adbd[f]  beq   BRANCH  标志←CMP 分支 `beq ph$adc5`
  ph$0adbf[f]  lda   RELOAD  `lda $4`
  ph$0adc1[f]  and   RELOAD  `and #$62`
  ph$0adc5[f]  rts   END  `rts $19a6`
  ph$0adc5[t]  rts   END  `rts $19a6`
  ph$0adc5[t]  rts   END  `rts $19a6`
```

### ph$0adb8 `lda $03cc,X` @slot_presence_mask_apply（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$ff

```
  ph$0adbb      cmp   CMP  RAW 比对 #$ff
  ph$0adbd      beq   BRANCH  标志←CMP 分支 `beq ph$adc5`
  ph$0adbf[f]  lda   RELOAD  `lda $4`（血统断）
  ph$0adc1[f]  and   RELOAD  `and #$62`
  ph$0adc5[f]  rts   END  `rts $19a6`
  ph$0adc5[t]  rts   END  `rts $19a6`
```

### ph$0ae40 `inc $03e7,X` @sprite_attr_dispatch_patch（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$0ae40      inc   RMW_INPLACE  就地读-改-写，值不进 A（`inc $03e7,X`）
```

### ph$0ae68 `lda ($29),Y` @attr_vector_jmpi（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$0ae6a      asl   RELOAD  `asl #$a8`（血统断）
  ph$0ae6c      lda   RELOAD  `lda $ae79,Y`
  ph$0ae71      lda   RELOAD  `lda $ae7a,Y`
  ph$0ae85      lda   RELOAD  `lda $af,X`
  ph$0ae89      ora   RELOAD  `ora $72b0,Y`
  ph$0ae8c      bcs   BRANCH  标志←ora 分支 `bcs ph$ae18`
  ph$0ae8e[f]  bcs   BRANCH  标志←ora 分支 `bcs ph$ae26`
  ph$0ae90[f]  bcs   BRANCH  标志←ora 分支 `bcs ph$ae3d`
  ph$0ae92[f]  bcs   BRANCH  标志←ora 分支 `bcs ph$ae52`
```

### ph$0ae9c `lda ($60),Y` @attr_vector_jmpi（ALIAS；读笔 0／读到 1 0）
标签 NO_FORM_WITHIN_BUDGET

```
```

### ph$0aea6 `lda ($29),Y` @hp_sub_from_stream_ae9e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0aea8      sta   STORE  RAW 写回 `sta $2b`
  ph$0aeac      lda   RELOAD  `lda $041e,X`（血统断）
  ph$0aeb0      sbc   RELOAD  `sbc $2b`
  ph$0aeb2      bcs   BRANCH  标志←sbc 分支 `bcs ph$aeb6`
  ph$0aeb4[f]  lda   RELOAD  `lda #$0`
  ph$0aebb[f]  lda   RELOAD  `lda ($29),Y`
  ph$0aebd[f]  jmp   END  `jmp $b139`
  ph$0aebb[t]  lda   RELOAD  `lda ($29),Y`
  ph$0aebd[t]  jmp   END  `jmp $b139`
```

### ph$0aeac `lda $041e,X` @hp_sub_from_stream_ae9e（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$0aeb0      sbc   RELOAD  `sbc $2b`（血统断）
  ph$0aeb2      bcs   BRANCH  标志←sbc 分支 `bcs ph$aeb6`
  ph$0aeb4[f]  lda   RELOAD  `lda #$0`
  ph$0aebb[f]  lda   RELOAD  `lda ($29),Y`
  ph$0aebd[f]  jmp   END  `jmp $b139`
  ph$0aebb[t]  lda   RELOAD  `lda ($29),Y`
  ph$0aebd[t]  jmp   END  `jmp $b139`
```

### ph$0aebb `lda ($29),Y` @hp_sub_from_stream_ae9e（ALIAS；读笔 0／读到 1 0）
标签 OTHER:END

```
  ph$0aebd      jmp   END  `jmp $b139`
```

### ph$0aec4 `lda ($29),Y` @hp_sub_immediate_aec0（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0aec6      sta   STORE  RAW 写回 `sta $2b`
  ph$0aec8      lda   RELOAD  `lda $041e,X`（血统断）
  ph$0aecc      sbc   RELOAD  `sbc $2b`
  ph$0aece      bcs   BRANCH  标志←sbc 分支 `bcs ph$aed2`
  ph$0aed0[f]  lda   RELOAD  `lda #$0`
  ph$0aed5[f]  lda   RELOAD  `lda #$2`
  ph$0aed7[f]  jmp   END  `jmp $b139`
  ph$0aed5[t]  lda   RELOAD  `lda #$2`
  ph$0aed7[t]  jmp   END  `jmp $b139`
```

### ph$0aec8 `lda $041e,X` @hp_sub_immediate_aec0（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$0aecc      sbc   RELOAD  `sbc $2b`（血统断）
  ph$0aece      bcs   BRANCH  标志←sbc 分支 `bcs ph$aed2`
  ph$0aed0[f]  lda   RELOAD  `lda #$0`
  ph$0aed5[f]  lda   RELOAD  `lda #$2`
  ph$0aed7[f]  jmp   END  `jmp $b139`
  ph$0aed5[t]  lda   RELOAD  `lda #$2`
  ph$0aed7[t]  jmp   END  `jmp $b139`
```

### ph$0aee2 `lda ($29),Y` @state_neg_or_guard_aeda（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0aee4      sta   STORE  RAW 写回 `sta $43,X`
  ph$0aee6      lda   RELOAD  `lda #$6`（血统断）
  ph$0aee8      jmp   END  `jmp $b139`
```

### ph$0af09 `lda ($29),Y` @state_zero_window_aeeb（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0af0b      sta   STORE  RAW 写回 `sta $43,X`
  ph$0af0d      lda   RELOAD  `lda #$6`（血统断）
  ph$0af0f      jmp   END  `jmp $b139`
```

### ph$0af14 `lda ($29),Y` @state_zero_window_aeeb（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0af18      sta   STORE  RAW 写回 `sta $2b`
  ph$0af1a      lda   RELOAD  `lda $03e7,X`（血统断）
  ph$0af1f      bcc   BRANCH  标志←CMP 分支 `bcc ph$af22`
  ph$0af22[f]  lda   RELOAD  `lda ($29),Y`
  ph$0af26[f]  lda   RELOAD  `lda #$6`
  ph$0af28[f]  jmp   END  `jmp $b139`
  ph$0af22[t]  lda   RELOAD  `lda ($29),Y`
  ph$0af26[t]  lda   RELOAD  `lda #$6`
  ph$0af28[t]  jmp   END  `jmp $b139`
```

### ph$0af1a `lda $03e7,X` @state_zero_window_aeeb（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$2b

```
  ph$0af1d      cmp   CMP  RAW 比对 $2b
  ph$0af1f      bcc   BRANCH  标志←CMP 分支 `bcc ph$af22`
  ph$0af22[f]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0af26[f]  lda   RELOAD  `lda #$6`
  ph$0af28[f]  jmp   END  `jmp $b139`
  ph$0af22[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0af26[t]  lda   RELOAD  `lda #$6`
  ph$0af28[t]  jmp   END  `jmp $b139`
```

### ph$0af22 `lda ($29),Y` @state_zero_window_aeeb（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0af24      sta   STORE  RAW 写回 `sta $43,X`
  ph$0af26      lda   RELOAD  `lda #$6`（血统断）
  ph$0af28      jmp   END  `jmp $b139`
```

### ph$0af33 `lda ($29),Y` @state_pos_neg_branch_af2b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0af35      sta   STORE  RAW 写回 `sta $43,X`
  ph$0af37      lda   RELOAD  `lda #$8`（血统断）
  ph$0af39      jmp   END  `jmp $b139`
```

### ph$0af5a `lda ($29),Y` @state_pos_neg_branch_af2b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0af5c      sta   STORE  RAW 写回 `sta $43,X`
  ph$0af5e      lda   RELOAD  `lda #$8`（血统断）
  ph$0af60      jmp   END  `jmp $b139`
```

### ph$0af65 `lda ($29),Y` @cond_state_pick_af63（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0af67      sta   STORE  RAW 写回 `sta $2b`
  ph$0af6b      lda   RELOAD  `lda $03e7,X`（血统断）
  ph$0af70      bcc   BRANCH  标志←CMP 分支 `bcc ph$af74`
  ph$0af78[f]  lda   RELOAD  `lda ($29),Y`
  ph$0af7c[f]  lda   RELOAD  `lda $0063,X`
  ph$0af81[f]  eor   RELOAD  `eor $0063,X`
  ph$0af84[f]  eor   RELOAD  `eor $2c`
  ph$0af86[f]  bmi   BRANCH  标志←eor 分支 `bmi ph$af8a`
  ph$0af8e[f]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[f]  lda   RELOAD  `lda #$8`
  ph$0af94[f]  jmp   END  `jmp $b139`
  ph$0af8e[t]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[t]  lda   RELOAD  `lda #$8`
  ph$0af94[t]  jmp   END  `jmp $b139`
  ph$0af78[t]  lda   RELOAD  `lda ($29),Y`
  ph$0af7c[t]  lda   RELOAD  `lda $0063,X`
  ph$0af81[t]  eor   RELOAD  `eor $0063,X`
  ph$0af84[t]  eor   RELOAD  `eor $2c`
  ph$0af86[t]  bmi   BRANCH  标志←eor 分支 `bmi ph$af8a`
  ph$0af8e[f]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[f]  lda   RELOAD  `lda #$8`
  ph$0af94[f]  jmp   END  `jmp $b139`
  ph$0af8e[t]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[t]  lda   RELOAD  `lda #$8`
  ph$0af94[t]  jmp   END  `jmp $b139`
```

### ph$0af6b `lda $03e7,X` @cond_state_pick_af63（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$2b

```
  ph$0af6e      cmp   CMP  RAW 比对 $2b
  ph$0af70      bcc   BRANCH  标志←CMP 分支 `bcc ph$af74`
  ph$0af78[f]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0af7c[f]  lda   RELOAD  `lda $0063,X`
  ph$0af81[f]  eor   RELOAD  `eor $0063,X`
  ph$0af84[f]  eor   RELOAD  `eor $2c`
  ph$0af86[f]  bmi   BRANCH  标志←eor 分支 `bmi ph$af8a`
  ph$0af8e[f]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[f]  lda   RELOAD  `lda #$8`
  ph$0af94[f]  jmp   END  `jmp $b139`
  ph$0af8e[t]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[t]  lda   RELOAD  `lda #$8`
  ph$0af94[t]  jmp   END  `jmp $b139`
  ph$0af78[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0af7c[t]  lda   RELOAD  `lda $0063,X`
  ph$0af81[t]  eor   RELOAD  `eor $0063,X`
  ph$0af84[t]  eor   RELOAD  `eor $2c`
  ph$0af86[t]  bmi   BRANCH  标志←eor 分支 `bmi ph$af8a`
  ph$0af8e[f]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[f]  lda   RELOAD  `lda #$8`
  ph$0af94[f]  jmp   END  `jmp $b139`
  ph$0af8e[t]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[t]  lda   RELOAD  `lda #$8`
  ph$0af94[t]  jmp   END  `jmp $b139`
```

### ph$0af78 `lda ($29),Y` @cond_state_pick_af63（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0af7a      sta   STORE  RAW 写回 `sta $2c`
  ph$0af7c      lda   RELOAD  `lda $0063,X`（血统断）
  ph$0af81      eor   RELOAD  `eor $0063,X`
  ph$0af84      eor   RELOAD  `eor $2c`
  ph$0af86      bmi   BRANCH  标志←eor 分支 `bmi ph$af8a`
  ph$0af8e[f]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[f]  lda   RELOAD  `lda #$8`
  ph$0af94[f]  jmp   END  `jmp $b139`
  ph$0af8e[t]  lda   RELOAD  `lda ($29),Y`
  ph$0af92[t]  lda   RELOAD  `lda #$8`
  ph$0af94[t]  jmp   END  `jmp $b139`
```

### ph$0af8e `lda ($29),Y` @cond_state_pick_af63（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0af90      sta   STORE  RAW 写回 `sta $43,X`
  ph$0af92      lda   RELOAD  `lda #$8`（血统断）
  ph$0af94      jmp   END  `jmp $b139`
```

### ph$0af99 `lda ($29),Y` @facing_xor_state_af97（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$0af9f      eor   RELOAD  `eor $0063,X`（血统断）
  ph$0afa4      eor   RELOAD  `eor $0063,X`
  ph$0afa7      bmi   BRANCH  标志←eor 分支 `bmi ph$afaa`
  ph$0afaa[f]  lda   RELOAD  `lda ($29),Y`
  ph$0afb0[f]  lda   RELOAD  `lda #$3`
  ph$0afb2[f]  jmp   END  `jmp $b139`
  ph$0afaa[t]  lda   RELOAD  `lda ($29),Y`
  ph$0afb0[t]  lda   RELOAD  `lda #$3`
  ph$0afb2[t]  jmp   END  `jmp $b139`
```

### ph$0afaa `lda ($29),Y` @facing_xor_state_af97（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0afae      sta   STORE  RAW 写回 `sta $43,X`
  ph$0afb0      lda   RELOAD  `lda #$3`（血统断）
  ph$0afb2      jmp   END  `jmp $b139`
```

### ph$0afb7 `lda ($29),Y` @state_byte_immediate_afb5（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0afbb      sta   STORE  RAW 写回 `sta $43,X`
  ph$0afbd      lda   RELOAD  `lda #$2`（血统断）
  ph$0afbf      jmp   END  `jmp $b139`
```

### ph$0afdc `lda ($29),Y` @substream_call_by_table_afc2（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$0afe0      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0afe4      pla   RELOAD  `pla $2985`
  ph$0afe7      jsr   OPACITY_CALL  `jsr $ae66`
```

### ph$0afe0 `lda ($29),Y` @substream_call_by_table_afc2（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0afe2      sta   STORE  RAW 写回 `sta $2a`
  ph$0afe4      pla   RELOAD  `pla $2985`（血统断）
  ph$0afe7      jsr   OPACITY_CALL  `jsr $ae66`
```

### ph$0aff5 `ora ($1,X)` @substream_call_by_table_afc2（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0aff5      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0aff7      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0aff9      ora   RELOAD  `ora ($1,X)`
  ph$0b003      ora   RELOAD  `ora ($1,X)`
  ph$0b005      ora   RELOAD  `ora ($3,X)`
  ph$0b007      ora   RELOAD  `ora $5`
  ph$0b009      ora   RELOAD  `ora $5`
  ph$0b00b      ora   RELOAD  `ora $5`
  ph$0b015      ora   RELOAD  `ora $5`
  ph$0b017      ora   RELOAD  `ora $7`
```

### ph$0aff7 `ora ($1,X)` @substream_call_by_table_afc2（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0aff7      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0aff9      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b003      ora   RELOAD  `ora ($1,X)`
  ph$0b005      ora   RELOAD  `ora ($3,X)`
  ph$0b007      ora   RELOAD  `ora $5`
  ph$0b009      ora   RELOAD  `ora $5`
  ph$0b00b      ora   RELOAD  `ora $5`
  ph$0b015      ora   RELOAD  `ora $5`
  ph$0b017      ora   RELOAD  `ora $7`
```

### ph$0aff9 `ora ($1,X)` @substream_call_by_table_afc2（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0aff9      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b003      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b005      ora   RELOAD  `ora ($3,X)`
  ph$0b007      ora   RELOAD  `ora $5`
  ph$0b009      ora   RELOAD  `ora $5`
  ph$0b00b      ora   RELOAD  `ora $5`
  ph$0b015      ora   RELOAD  `ora $5`
  ph$0b017      ora   RELOAD  `ora $7`
```

### ph$0b003 `ora ($1,X)` @substream_call_by_table_afc2（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b003      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b005      ora   RELOAD  `ora ($3,X)`（血统断）
  ph$0b007      ora   RELOAD  `ora $5`
  ph$0b009      ora   RELOAD  `ora $5`
  ph$0b00b      ora   RELOAD  `ora $5`
  ph$0b015      ora   RELOAD  `ora $5`
  ph$0b017      ora   RELOAD  `ora $7`
```

### ph$0b005 `ora ($3,X)` @substream_call_by_table_afc2（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b005      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($3,X)`）
  ph$0b007      ora   RELOAD  `ora $5`（血统断）
  ph$0b009      ora   RELOAD  `ora $5`
  ph$0b00b      ora   RELOAD  `ora $5`
  ph$0b015      ora   RELOAD  `ora $5`
  ph$0b017      ora   RELOAD  `ora $7`
```

### ph$0b033 `lda ($29),Y` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$0b036      adc   RELOAD  `adc $29`（血统断）
  ph$0b03a      lda   RELOAD  `lda $2a`
  ph$0b03c      adc   RELOAD  `adc #$0`
  ph$0b040      jsr   OPACITY_CALL  `jsr $ae66`
```

### ph$0b04e `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b04e      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b050      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b052      ora   RELOAD  `ora ($1,X)`
  ph$0b054      ora   RELOAD  `ora ($1,X)`
  ph$0b056      ora   RELOAD  `ora ($1,X)`
  ph$0b058      ora   RELOAD  `ora ($1,X)`
  ph$0b05a      ora   RELOAD  `ora ($1,X)`
  ph$0b05c      ora   RELOAD  `ora ($1,X)`
  ph$0b05e      ora   RELOAD  `ora ($1,X)`
```

### ph$0b050 `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b050      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b052      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b054      ora   RELOAD  `ora ($1,X)`
  ph$0b056      ora   RELOAD  `ora ($1,X)`
  ph$0b058      ora   RELOAD  `ora ($1,X)`
  ph$0b05a      ora   RELOAD  `ora ($1,X)`
  ph$0b05c      ora   RELOAD  `ora ($1,X)`
  ph$0b05e      ora   RELOAD  `ora ($1,X)`
```

### ph$0b052 `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b052      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b054      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b056      ora   RELOAD  `ora ($1,X)`
  ph$0b058      ora   RELOAD  `ora ($1,X)`
  ph$0b05a      ora   RELOAD  `ora ($1,X)`
  ph$0b05c      ora   RELOAD  `ora ($1,X)`
  ph$0b05e      ora   RELOAD  `ora ($1,X)`
```

### ph$0b054 `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b054      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b056      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b058      ora   RELOAD  `ora ($1,X)`
  ph$0b05a      ora   RELOAD  `ora ($1,X)`
  ph$0b05c      ora   RELOAD  `ora ($1,X)`
  ph$0b05e      ora   RELOAD  `ora ($1,X)`
```

### ph$0b056 `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b056      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b058      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b05a      ora   RELOAD  `ora ($1,X)`
  ph$0b05c      ora   RELOAD  `ora ($1,X)`
  ph$0b05e      ora   RELOAD  `ora ($1,X)`
```

### ph$0b058 `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b058      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b05a      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b05c      ora   RELOAD  `ora ($1,X)`
  ph$0b05e      ora   RELOAD  `ora ($1,X)`
```

### ph$0b05a `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b05a      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b05c      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$0b05e      ora   RELOAD  `ora ($1,X)`
```

### ph$0b05c `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b05c      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$0b05e      ora   RELOAD  `ora ($1,X)`（血统断）
```

### ph$0b05e `ora ($1,X)` @stream_relocate_nested_b019（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$0b05e      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
```

### ph$0b080 `lda ($29),Y` @bcd_slot_score_b072（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$0b082      jsr   OPACITY_CALL  `jsr $bdfb`（血统带进 callee）
```

### ph$0b08c `lda ($29),Y` @nested_dispatch_b08a（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$0b08e      jsr   OPACITY_CALL  `jsr $c006`（血统带进 callee）
```

### ph$0b09f `lda ($29),Y` @nested_dispatch_offset_b096（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$0b0a1      jsr   OPACITY_CALL  `jsr $c006`（血统带进 callee）
```

### ph$0b0a6 `lda ($29),Y` @nested_dispatch_offset_b096（ALIAS；读笔 0／读到 1 0）
标签 OTHER:END

```
  ph$0b0a8      jmp   END  `jmp $b139`
```

### ph$0b0f6 `lda ($29),Y` @state_if_negative_b0ee（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b0f8      sta   STORE  RAW 写回 `sta $43,X`
  ph$0b0fa      lda   RELOAD  `lda #$2`（血统断）
  ph$0b0fc      jmp   END  `jmp $b139`
```

### ph$0b11e `lda ($29),Y` @substream_word_call_b10f（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$0b122      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0b126      pla   RELOAD  `pla $2985`
  ph$0b129      jsr   OPACITY_CALL  `jsr $ae66`
```

### ph$0b122 `lda ($29),Y` @substream_word_call_b10f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b124      sta   STORE  RAW 写回 `sta $2a`
  ph$0b126      pla   RELOAD  `pla $2985`（血统断）
  ph$0b129      jsr   OPACITY_CALL  `jsr $ae66`
```

### ph$0b134 `lda ($29),Y` @substream_word_call_b10f（ALIAS；读笔 0／读到 1 0）
标签 OTHER:END

```
  ph$0b136      jmp   END  `jmp $b139`
```

### ph$0b165 `lda $044a,X` @hit_target_gate_b14b（INDEX_SLOT；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:$19 + LOW7_AS_INDEX:$ad93

```
  ph$0b168      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$0b16a      cmp   CMP  LOW7 比对 $19
  ph$0b16c      beq   BRANCH  标志←CMP 分支 `beq ph$b149`
  ph$0b16e[f]  tay   CARRY  Y←LOW7
  ph$0b16f[f]  lda   TABLE_INDEX  Y←LOW7 索引 表@$ad93（`lda $ad93,Y`）
  ph$0b16f[f]  lda   RELOAD  `lda $ad93,Y`（血统断）
  ph$0b177[f]  bne   BRANCH  标志←CMP 分支 `bne ph$b17d`
  ph$0b17b[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b149`
  ph$0b180[f]  bpl   BRANCH  标志←CMP 分支 `bpl ph$b19f`
  ph$0b180[t]  bpl   BRANCH  标志←CMP 分支 `bpl ph$b19f`
  ph$0b182[f]  bvs   BRANCH  标志←CMP 分支 `bvs ph$b19f`
  ph$0b19f[t]  lda   RELOAD  `lda $4`
  ph$0b1a1[t]  and   RELOAD  `and #$a0`
  ph$0b1a5[t]  bne   BRANCH  标志←CMP 分支 `bne ph$b1ad`
```

### ph$0b19a `cmp $03c1,X` @hit_target_gate_b14b（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$0b19a      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $03c1,X`）
  ph$0b19d      beq   BRANCH  标志←READ 分支 `beq ph$b20e`
  ph$0b19f[f]  lda   RELOAD  `lda $4`
  ph$0b1a1[f]  and   RELOAD  `and #$a0`
  ph$0b1a5[f]  bne   BRANCH  标志←CMP 分支 `bne ph$b1ad`
  ph$0b1a7[f]  lda   RELOAD  `lda #$1`
  ph$0b1a9[f]  ora   RELOAD  `ora $4`
  ph$0b1ad[f]  lda   RELOAD  `lda $4`
  ph$0b1af[f]  and   RELOAD  `and #$60`
  ph$0b1b3[f]  bne   BRANCH  标志←CMP 分支 `bne ph$b1bb`
  ph$0b1b5[f]  lda   RELOAD  `lda $4`
  ph$0b1b7[f]  ora   RELOAD  `ora #$2`
  ph$0b1bb[f]  lda   RELOAD  `lda $4`
  ph$0b1bd[f]  and   RELOAD  `and #$7`
  ph$0b1bf[f]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
  ph$0b1bb[t]  lda   RELOAD  `lda $4`
  ph$0b1bd[t]  and   RELOAD  `and #$7`
  ph$0b1bf[t]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
  ph$0b1ad[t]  lda   RELOAD  `lda $4`
  ph$0b1af[t]  and   RELOAD  `and #$60`
  ph$0b1b3[t]  bne   BRANCH  标志←CMP 分支 `bne ph$b1bb`
  ph$0b1b5[f]  lda   RELOAD  `lda $4`
  ph$0b1b7[f]  ora   RELOAD  `ora #$2`
  ph$0b1bb[f]  lda   RELOAD  `lda $4`
  ph$0b1bd[f]  and   RELOAD  `and #$7`
  ph$0b1bf[f]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
  ph$0b1bb[t]  lda   RELOAD  `lda $4`
  ph$0b1bd[t]  and   RELOAD  `and #$7`
  ph$0b1bf[t]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
```

### ph$0b1da `cmp $03c1,X` @hit_target_gate_b14b（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$0b1da      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $03c1,X`）
  ph$0b1dd      beq   BRANCH  标志←READ 分支 `beq ph$b1e5`
  ph$0b1df[f]  lda   RELOAD  `lda #$4`
  ph$0b1e1[f]  ora   RELOAD  `ora $4`
  ph$0b1e5[f]  lda   RELOAD  `lda $4`
  ph$0b1e7[f]  and   RELOAD  `and #$60`
  ph$0b1eb[f]  bne   BRANCH  标志←CMP 分支 `bne ph$b206`
  ph$0b1ef[f]  lda   RELOAD  `lda $03e0,Y`
  ph$0b1f4[f]  bne   BRANCH  标志←CMP 分支 `bne ph$b200`
  ph$0b1f6[f]  lda   RELOAD  `lda $03ee,Y`
  ph$0b1fe[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b206`
  ph$0b200[t]  lda   RELOAD  `lda $4`
  ph$0b202[t]  ora   RELOAD  `ora #$2`
  ph$0b206[t]  lda   RELOAD  `lda $4`
  ph$0b208[t]  and   RELOAD  `and #$7`
  ph$0b20a[t]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
  ph$0b206[t]  lda   RELOAD  `lda $4`
  ph$0b208[t]  and   RELOAD  `and #$7`
  ph$0b20a[t]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
  ph$0b1e5[t]  lda   RELOAD  `lda $4`
  ph$0b1e7[t]  and   RELOAD  `and #$60`
  ph$0b1eb[t]  bne   BRANCH  标志←CMP 分支 `bne ph$b206`
  ph$0b1ef[f]  lda   RELOAD  `lda $03e0,Y`
  ph$0b1f4[f]  bne   BRANCH  标志←CMP 分支 `bne ph$b200`
  ph$0b1f6[f]  lda   RELOAD  `lda $03ee,Y`
  ph$0b1fe[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b206`
  ph$0b200[t]  lda   RELOAD  `lda $4`
  ph$0b202[t]  ora   RELOAD  `ora #$2`
  ph$0b206[t]  lda   RELOAD  `lda $4`
  ph$0b208[t]  and   RELOAD  `and #$7`
  ph$0b20a[t]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
  ph$0b206[t]  lda   RELOAD  `lda $4`
  ph$0b208[t]  and   RELOAD  `and #$7`
  ph$0b20a[t]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
```

### ph$0b1fb `cmp $03c1,X` @hit_target_gate_b14b（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$0b1fb      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $03c1,X`）
  ph$0b1fe      beq   BRANCH  标志←READ 分支 `beq ph$b206`
  ph$0b200[f]  lda   RELOAD  `lda $4`
  ph$0b202[f]  ora   RELOAD  `ora #$2`
  ph$0b206[f]  lda   RELOAD  `lda $4`
  ph$0b208[f]  and   RELOAD  `and #$7`
  ph$0b20a[f]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
  ph$0b206[t]  lda   RELOAD  `lda $4`
  ph$0b208[t]  and   RELOAD  `and #$7`
  ph$0b20a[t]  beq   BRANCH  标志←and 分支 `beq ph$b20e`
```

### ph$0b3fc `lda ($29),Y` @pair_table_ptr_gate（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b3fe      sta   STORE  RAW 写回 `sta $2b`
  ph$0b401      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$0b405      ora   RELOAD  `ora $2b`
  ph$0b407      bne   BRANCH  标志←ora 分支 `bne ph$b40c`
  ph$0b409[f]  jmp   END  `jmp $b4d0`
```

### ph$0b401 `lda ($29),Y` @pair_table_ptr_gate（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b403      sta   STORE  RAW 写回 `sta $2c`
  ph$0b405      ora   RELOAD  `ora $2b`（血统断）
  ph$0b407      bne   BRANCH  标志←ora 分支 `bne ph$b40c`
  ph$0b409[f]  jmp   END  `jmp $b4d0`
```

### ph$0b410 `lda ($2b),Y` @record8_load_recenter（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$7f + STORE_OUT

```
  ph$0b413      cmp   CMP  RAW 比对 #$7f
  ph$0b415      beq   BRANCH  标志←CMP 分支 `beq ph$b434`
  ph$0b417[f]  sta   STORE  RAW 写回 `sta $1d,X`
  ph$0b419[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$0b41e[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b423[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b428[f]  lda   RELOAD  `lda #$40`
  ph$0b42c[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b430`
  ph$0b42e[f]  lda   RELOAD  `lda #$10`
  ph$0b430[f]  ora   RELOAD  `ora $4`
  ph$0b434[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b438[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b430[t]  ora   RELOAD  `ora $4`
  ph$0b434[t]  lda   RELOAD  `lda ($2b),Y`
  ph$0b438[t]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b434[t]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$0b438[t]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
```

### ph$0b419 `lda ($2b),Y` @record8_load_recenter（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b41b      sta   STORE  RAW 写回 `sta $1f,X`
  ph$0b41e      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$0b423      lda   RELOAD  `lda ($2b),Y`
  ph$0b428      lda   RELOAD  `lda #$40`
  ph$0b42c      beq   BRANCH  标志←CMP 分支 `beq ph$b430`
  ph$0b42e[f]  lda   RELOAD  `lda #$10`
  ph$0b430[f]  ora   RELOAD  `ora $4`
  ph$0b434[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b438[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b430[t]  ora   RELOAD  `ora $4`
  ph$0b434[t]  lda   RELOAD  `lda ($2b),Y`
  ph$0b438[t]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
```

### ph$0b41e `lda ($2b),Y` @record8_load_recenter（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b420      sta   STORE  RAW 写回 `sta $20,X`
  ph$0b423      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$0b428      lda   RELOAD  `lda #$40`
  ph$0b42c      beq   BRANCH  标志←CMP 分支 `beq ph$b430`
  ph$0b42e[f]  lda   RELOAD  `lda #$10`
  ph$0b430[f]  ora   RELOAD  `ora $4`
  ph$0b434[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b438[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b430[t]  ora   RELOAD  `ora $4`
  ph$0b434[t]  lda   RELOAD  `lda ($2b),Y`
  ph$0b438[t]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
```

### ph$0b423 `lda ($2b),Y` @record8_load_recenter（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b425      sta   STORE  RAW 写回 `sta $22,X`
  ph$0b428      lda   RELOAD  `lda #$40`（血统断）
  ph$0b42c      beq   BRANCH  标志←CMP 分支 `beq ph$b430`
  ph$0b42e[f]  lda   RELOAD  `lda #$10`
  ph$0b430[f]  ora   RELOAD  `ora $4`
  ph$0b434[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b438[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b430[t]  ora   RELOAD  `ora $4`
  ph$0b434[t]  lda   RELOAD  `lda ($2b),Y`
  ph$0b438[t]  beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
```

### ph$0b434 `lda ($2b),Y` @record8_load_recenter（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$7f + STORE_OUT

```
  ph$0b436      cmp   CMP  RAW 比对 #$7f
  ph$0b438      beq   BRANCH  标志←CMP 分支 `beq ph$b457`
  ph$0b43a[f]  sta   STORE  RAW 写回 `sta $8,X`
  ph$0b43d[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$0b442[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b447[f]  lda   RELOAD  `lda ($2b),Y`
  ph$0b44b[f]  lda   RELOAD  `lda #$80`
  ph$0b44f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`（血统断）
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
```

### ph$0b43d `lda ($2b),Y` @record8_load_recenter（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b43f      sta   STORE  RAW 写回 `sta $a,X`
  ph$0b442      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$0b447      lda   RELOAD  `lda ($2b),Y`
  ph$0b44b      lda   RELOAD  `lda #$80`
  ph$0b44f      beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
```

### ph$0b442 `lda ($2b),Y` @record8_load_recenter（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b444      sta   STORE  RAW 写回 `sta $b,X`
  ph$0b447      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$0b44b      lda   RELOAD  `lda #$80`
  ph$0b44f      beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
```

### ph$0b447 `lda ($2b),Y` @record8_load_recenter（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$0b449      sta   STORE  RAW 写回 `sta $d,X`
  ph$0b44b      lda   RELOAD  `lda #$80`（血统断）
  ph$0b44f      beq   BRANCH  标志←CMP 分支 `beq ph$b453`
  ph$0b451[f]  lda   RELOAD  `lda #$20`
  ph$0b453[f]  ora   RELOAD  `ora $4`
  ph$0b459[f]  lda   RELOAD  `lda $20,X`
  ph$0b45d[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[f]  adc   RELOAD  `adc #$0`
  ph$0b468[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b453[t]  ora   RELOAD  `ora $4`
  ph$0b459[t]  lda   RELOAD  `lda $20,X`
  ph$0b45d[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b462[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b465[t]  adc   RELOAD  `adc #$0`
  ph$0b468[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b46d`
  ph$0b46b[f]  adc   RELOAD  `adc #$ff`
  ph$0b46f[f]  lda   RELOAD  `lda $b,X`
  ph$0b473[f]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[f]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[f]  adc   RELOAD  `adc #$0`
  ph$0b47e[f]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b46f[t]  lda   RELOAD  `lda $b,X`
  ph$0b473[t]  adc   RELOAD  `adc $00ad,Y`
  ph$0b478[t]  lda   RELOAD  `lda $00b6,Y`
  ph$0b47b[t]  adc   RELOAD  `adc #$0`
  ph$0b47e[t]  bpl   BRANCH  标志←OTHER 分支 `bpl ph$b483`
  ph$0b481[f]  adc   RELOAD  `adc #$ff`
  ph$0b485[f]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
  ph$0b485[t]  lda   RELOAD  `lda $00c7,Y`
  ph$0b488[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$b4a2`
```

### ph$1007a `lda $0359,X` @slot_state_tick_806e（WIDE_X；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1007d      sta   STORE  RAW 写回 `sta $0392`
  ph$10080      lda   RELOAD  `lda $0371,X`（血统断）
  ph$10083      and   RELOAD  `and #$7f`
  ph$10088      lda   RELOAD  `lda $4a,X`
  ph$1008a      and   RELOAD  `and #$40`
  ph$1008c      beq   BRANCH  标志←and 分支 `beq ph$10093`
  ph$1008e[f]  lda   RELOAD  `lda #$0`
  ph$10093[f]  jsr   OPACITY_CALL  `jsr $85ab`
  ph$10093[t]  jsr   OPACITY_CALL  `jsr $85ab`
```

### ph$10080 `lda $0371,X` @slot_state_tick_806e（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + STORE_OUT

```
  ph$10083      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$10085      sta   STORE  LOW7 写回 `sta $0371,X`
  ph$10088      lda   RELOAD  `lda $4a,X`（血统断）
  ph$1008a      and   RELOAD  `and #$40`
  ph$1008c      beq   BRANCH  标志←and 分支 `beq ph$10093`
  ph$1008e[f]  lda   RELOAD  `lda #$0`
  ph$10093[f]  jsr   OPACITY_CALL  `jsr $85ab`
  ph$10093[t]  jsr   OPACITY_CALL  `jsr $85ab`
```

### ph$100a6 `lda $0369,X` @slot_state_tick_806e（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$100a9      bpl   BRANCH  标志←READ 分支 `bpl ph$100b1`
  ph$100ab[f]  jsr   OPACITY_CALL  `jsr $83b0`（血统带进 callee）
  ph$100b1[t]  jsr   OPACITY_CALL  `jsr $c00c`（血统带进 callee）
```

### ph$10109 `lda $0371,X` @slot_script_tick_80c7（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$2

```
  ph$1010c      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$1010e      cmp   CMP  LOW7 比对 #$2
  ph$10110      bne   BRANCH  标志←CMP 分支 `bne ph$10115`
  ph$10112[f]  jsr   OPACITY_CALL  `jsr $8601`（血统带进 callee）
  ph$10115[t]  lda   RELOAD  `lda $0371,X`（血统断）
  ph$10118[t]  ora   RELOAD  `ora #$4`
  ph$1011d[t]  jmp   END  `jmp $81a6`
```

### ph$10115 `lda $0371,X` @slot_script_tick_80c7（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:ALU

```
  ph$10118      ora   ALU  ora #$4（血统并入常量）
  ph$1011d      jmp   END  `jmp $81a6`
```

### ph$10120 `lda $0371,X` @slot_script_tick_80c7（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$2

```
  ph$10123      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$10125      cmp   CMP  LOW7 比对 #$2
  ph$10127      bne   BRANCH  标志←CMP 分支 `bne ph$1013d`
  ph$10129[f]  jsr   OPACITY_CALL  `jsr $8994`（血统带进 callee）
  ph$1013f[t]  jsr   OPACITY_CALL  `jsr $869f`（血统带进 callee）
```

### ph$10160 `lda $0371,X` @slot_script_tick_80c7（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$2

```
  ph$10163      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$10165      cmp   CMP  LOW7 比对 #$2
  ph$10167      bne   BRANCH  标志←CMP 分支 `bne ph$1016c`
  ph$10169[f]  jsr   OPACITY_CALL  `jsr $8601`（血统带进 callee）
  ph$1016c[t]  lda   RELOAD  `lda $0371,X`（血统断）
  ph$1016f[t]  ora   RELOAD  `ora #$4`
  ph$10174[t]  bne   BRANCH  标志←ora 分支 `bne ph$101a6`
  ph$10176[f]  lda   RELOAD  `lda $20`
  ph$10178[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1015b`
  ph$1017a[f]  and   RELOAD  `and #$7f`
  ph$1017e[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10185`
  ph$1015b[t]  jsr   OPACITY_CALL  `jsr $88e4`
  ph$101a6[t]  rts   END  `rts $00a9`
```

### ph$1016c `lda $0371,X` @slot_script_tick_80c7（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:ALU

```
  ph$1016f      ora   ALU  ora #$4（血统并入常量）
  ph$10174      bne   BRANCH  标志←ALU 分支 `bne ph$101a6`
  ph$10176[f]  lda   RELOAD  `lda $20`
  ph$10178[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1015b`
  ph$1017a[f]  and   RELOAD  `and #$7f`
  ph$1017e[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10185`
  ph$10180[f]  jsr   OPACITY_CALL  `jsr $8994`
  ph$10185[t]  lda   RELOAD  `lda $0361,X`
  ph$10188[t]  and   RELOAD  `and #$7f`
  ph$1018c[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10192`
  ph$1015b[t]  jsr   OPACITY_CALL  `jsr $88e4`
  ph$101a6[t]  rts   END  `rts $00a9`
```

### ph$10185 `lda $0361,X` @slot_script_tick_80c7（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$2,#$4

```
  ph$10188      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$1018a      cmp   CMP  LOW7 比对 #$2
  ph$1018c      beq   BRANCH  标志←CMP 分支 `beq ph$10192`
  ph$1018e[f]  cmp   CMP  LOW7 比对 #$4
  ph$10190[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10198`
  ph$10192[f]  lda   RELOAD  `lda #$23`（血统断）
  ph$10196[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1019c`
  ph$10198[f]  lda   RELOAD  `lda #$7`
  ph$1019c[f]  lda   RELOAD  `lda $1a`
  ph$101a1[f]  lda   RELOAD  `lda $1c`
  ph$101a6[f]  rts   END  `rts $00a9`
  ph$1019c[t]  lda   RELOAD  `lda $1a`
  ph$101a1[t]  lda   RELOAD  `lda $1c`
  ph$101a6[t]  rts   END  `rts $00a9`
  ph$10198[t]  lda   RELOAD  `lda #$7`（血统断）
  ph$1019c[t]  lda   RELOAD  `lda $1a`
  ph$101a1[t]  lda   RELOAD  `lda $1c`
  ph$101a6[t]  rts   END  `rts $00a9`
  ph$10192[t]  lda   RELOAD  `lda #$23`（血统断）
  ph$10196[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$1019c`
  ph$10198[f]  lda   RELOAD  `lda #$7`
  ph$1019c[f]  lda   RELOAD  `lda $1a`
  ph$101a1[f]  lda   RELOAD  `lda $1c`
  ph$101a6[f]  rts   END  `rts $00a9`
  ph$1019c[t]  lda   RELOAD  `lda $1a`
  ph$101a1[t]  lda   RELOAD  `lda $1c`
  ph$101a6[t]  rts   END  `rts $00a9`
```

### ph$101f9 `lda $0371,X` @script_cmd_81d7（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$101fc      and   MASK  and #$80
  ph$101fe      cmp   CMP  MASK:$80 比对 #$2
  ph$10200      bne   BRANCH  标志←CMP 分支 `bne ph$10202`
  ph$10202[f]  rts   END  `rts $22ad`
  ph$10202[t]  rts   END  `rts $22ad`
```

### ph$10289 `lda $0361,X` @script_state_gate_8279（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$1

```
  ph$1028c      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$1028e      cmp   CMP  LOW7 比对 #$1
  ph$10290      beq   BRANCH  标志←CMP 分支 `beq ph$102be`
  ph$10292[f]  lda   RELOAD  `lda $4a,X`（血统断）
  ph$10294[f]  and   RELOAD  `and #$40`
  ph$10296[f]  beq   BRANCH  标志←and 分支 `beq ph$102be`
  ph$10298[f]  lda   RELOAD  `lda #$1a`
  ph$1029c[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$102b6`
  ph$1029e[f]  lda   RELOAD  `lda #$6c`
  ph$102a2[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$102b6`
  ph$102b6[t]  lda   RELOAD  `lda $030f,X`
  ph$102b9[t]  eor   RELOAD  `eor #$80`
  ph$102be[t]  jsr   OPACITY_CALL  `jsr $8601`
  ph$102be[t]  jsr   OPACITY_CALL  `jsr $8601`
  ph$102be[t]  jsr   OPACITY_CALL  `jsr $8601`（血统带进 callee）
```

### ph$102a4 `lda $0361,X` @script_state_gate_8279（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$1

```
  ph$102a7      bpl   BRANCH  标志←READ 分支 `bpl ph$102be`
  ph$102a9[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$102ab[f]  cmp   CMP  LOW7 比对 #$1
  ph$102ad[f]  beq   BRANCH  标志←CMP 分支 `beq ph$102be`
  ph$102af[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$102b4[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$102be`
  ph$102b6[f]  lda   RELOAD  `lda $030f,X`
  ph$102b9[f]  eor   RELOAD  `eor #$80`
  ph$102be[f]  jsr   OPACITY_CALL  `jsr $8601`
  ph$102be[t]  jsr   OPACITY_CALL  `jsr $8601`
  ph$102be[t]  jsr   OPACITY_CALL  `jsr $8601`（血统带进 callee）
  ph$102be[t]  jsr   OPACITY_CALL  `jsr $8601`（血统带进 callee）
```

### ph$102c2 `lda $0359,X` @script_swap_delta_82c2（WIDE_X；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$102c5      sta   STORE  RAW 写回 `sta $24`
  ph$102c7      lda   RELOAD  `lda $1a`（血统断）
  ph$102cc      jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$1030a `lda $0371,X` @script_flagset_jsr_830a（WIDE_X；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1030d      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$1030f      sta   STORE  BIT7SET 写回 `sta $0371,X`
  ph$10312      jsr   OPACITY_CALL  `jsr $8507`（血统带进 callee）
```

### ph$1031f `lda $0359,X` @script_state_switch_8318（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$a

```
  ph$10322      cmp   CMP  RAW 比对 #$a
  ph$10324      bne   BRANCH  标志←CMP 分支 `bne ph$10332`
  ph$10326[f]  lda   RELOAD  `lda $3c,X`（血统断）
  ph$10328[f]  and   RELOAD  `and #$1`
  ph$1032a[f]  beq   BRANCH  标志←and 分支 `beq ph$10332`
  ph$1032c[f]  lda   RELOAD  `lda $d1`
  ph$10330[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1039f`
  ph$10332[f]  lda   RELOAD  `lda $0361,X`
  ph$10335[f]  and   RELOAD  `and #$7f`
  ph$10339[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10395`
  ph$10332[t]  lda   RELOAD  `lda $0361,X`
  ph$10335[t]  and   RELOAD  `and #$7f`
  ph$10339[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10395`
  ph$1033b[f]  lda   RELOAD  `lda $3c,X`
  ph$1033d[f]  and   RELOAD  `and #$2`
  ph$1033f[f]  bne   BRANCH  标志←and 分支 `bne ph$10368`
  ph$10332[t]  lda   RELOAD  `lda $0361,X`（血统断）
  ph$10335[t]  and   RELOAD  `and #$7f`
  ph$10339[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10395`
  ph$1033b[f]  lda   RELOAD  `lda $3c,X`
  ph$1033d[f]  and   RELOAD  `and #$2`
  ph$1033f[f]  bne   BRANCH  标志←and 分支 `bne ph$10368`
  ph$10341[f]  lda   RELOAD  `lda $0361,X`
  ph$10344[f]  and   RELOAD  `and #$7f`
  ph$10348[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10350`
  ph$10368[t]  lda   RELOAD  `lda $43,X`
  ph$1036a[t]  and   RELOAD  `and #$7f`
  ph$1036e[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10378`
```

### ph$10332 `lda $0361,X` @script_state_switch_8318（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$5

```
  ph$10335      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$10337      cmp   CMP  LOW7 比对 #$5
  ph$10339      beq   BRANCH  标志←CMP 分支 `beq ph$10395`
  ph$1033b[f]  lda   RELOAD  `lda $3c,X`（血统断）
  ph$1033d[f]  and   RELOAD  `and #$2`
  ph$1033f[f]  bne   BRANCH  标志←and 分支 `bne ph$10368`
  ph$10341[f]  lda   RELOAD  `lda $0361,X`
  ph$10344[f]  and   RELOAD  `and #$7f`
  ph$10348[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10350`
  ph$1034a[f]  jsr   OPACITY_CALL  `jsr $8aac`
  ph$10352[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10399`
  ph$10368[t]  lda   RELOAD  `lda $43,X`
  ph$1036a[t]  and   RELOAD  `and #$7f`
  ph$1036e[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10378`
  ph$10372[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1037c`
  ph$10378[t]  lda   RELOAD  `lda #$6b`
  ph$1037a[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$1037e`
```

### ph$10341 `lda $0361,X` @script_state_switch_8318（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$3,#$7,#$6,#$1

```
  ph$10344      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$10346      cmp   CMP  LOW7 比对 #$3
  ph$10348      bne   BRANCH  标志←CMP 分支 `bne ph$10350`
  ph$1034a[f]  jsr   OPACITY_CALL  `jsr $8aac`（血统带进 callee）
  ph$10350[t]  cmp   CMP  LOW7 比对 #$7
  ph$10352[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10399`
  ph$10354[f]  cmp   CMP  LOW7 比对 #$6
  ph$10356[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1039f`
  ph$10358[f]  cmp   CMP  LOW7 比对 #$1
  ph$1035a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10382`
```

### ph$103b5 `lda $0369,X` @script_relocate_83b0（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$103b8      asl   RELOAD  `asl #$a8`（血统断）
  ph$103ba      lda   RELOAD  `lda $a138,Y`
  ph$103bf      lda   RELOAD  `lda $a139,Y`
  ph$103c6      lda   RELOAD  `lda $43,X`
  ph$103c8      and   RELOAD  `and #$7f`
  ph$103cc      beq   BRANCH  标志←CMP 分支 `beq ph$103d4`
  ph$103d0[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10424`
  ph$103d4[f]  lda   RELOAD  `lda ($2f),Y`
  ph$103d9[f]  lda   RELOAD  `lda ($2f),Y`
  ph$103de[f]  lda   RELOAD  `lda $29`
  ph$103e0[f]  sbc   RELOAD  `sbc $2b`
  ph$103e4[f]  lda   RELOAD  `lda $2a`
  ph$103e6[f]  sbc   RELOAD  `sbc $2c`
  ph$103eb[f]  tya   RELOAD  `tya $04c9`
  ph$103ee[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$103f5`
  ph$103f1[f]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10404`
  ph$103f6[t]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10424`
  ph$10424[t]  rts   END  `rts $3cb5`
  ph$103d4[t]  lda   RELOAD  `lda ($2f),Y`
  ph$103d9[t]  lda   RELOAD  `lda ($2f),Y`
  ph$103de[t]  lda   RELOAD  `lda $29`
  ph$103e0[t]  sbc   RELOAD  `sbc $2b`
  ph$103e4[t]  lda   RELOAD  `lda $2a`
  ph$103e6[t]  sbc   RELOAD  `sbc $2c`
  ph$103eb[t]  tya   RELOAD  `tya $04c9`
  ph$103ee[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$103f5`
  ph$103f1[f]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10404`
  ph$103f3[f]  bcs   BRANCH  标志←OTHER 分支 `bcs ph$10424`
  ph$10404[t]  lda   RELOAD  `lda #$0`
  ph$10409[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1040f[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10414[t]  lda   RELOAD  `lda #$7f`
  ph$10419[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$103f6[t]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10424`
  ph$103f8[f]  lda   RELOAD  `lda $04b0`
  ph$103fb[f]  and   RELOAD  `and #$4`
  ph$103fd[f]  bne   BRANCH  标志←and 分支 `bne ph$10404`
  ph$10424[t]  rts   END  `rts $3cb5`
```

### ph$103d4 `lda ($2f),Y` @script_relocate_83b0（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$103d6      sta   STORE  RAW 写回 `sta $29`
  ph$103d9      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$103de      lda   RELOAD  `lda $29`
  ph$103e0      sbc   RELOAD  `sbc $2b`
  ph$103e4      lda   RELOAD  `lda $2a`
  ph$103e6      sbc   RELOAD  `sbc $2c`
  ph$103eb      tya   RELOAD  `tya $04c9`
  ph$103ee      bcs   BRANCH  标志←CMP 分支 `bcs ph$103f5`
  ph$103f1[f]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10404`
  ph$103f3[f]  bcs   BRANCH  标志←OTHER 分支 `bcs ph$10424`
  ph$103f6[f]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10424`
  ph$10424[t]  rts   END  `rts $3cb5`
  ph$10404[t]  lda   RELOAD  `lda #$0`
  ph$10409[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1040f[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10414[t]  lda   RELOAD  `lda #$7f`
  ph$10419[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$103f6[t]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10424`
  ph$103f8[f]  lda   RELOAD  `lda $04b0`
  ph$103fb[f]  and   RELOAD  `and #$4`
  ph$103fd[f]  bne   BRANCH  标志←and 分支 `bne ph$10404`
  ph$103ff[f]  jsr   OPACITY_CALL  `jsr $8425`
  ph$10404[t]  lda   RELOAD  `lda #$0`
  ph$10409[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1040f[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10414[t]  lda   RELOAD  `lda #$7f`
  ph$10419[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$10424[t]  rts   END  `rts $3cb5`
```

### ph$103d9 `lda ($2f),Y` @script_relocate_83b0（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$103db      sta   STORE  RAW 写回 `sta $2a`
  ph$103de      lda   RELOAD  `lda $29`（血统断）
  ph$103e0      sbc   RELOAD  `sbc $2b`
  ph$103e4      lda   RELOAD  `lda $2a`
  ph$103e6      sbc   RELOAD  `sbc $2c`
  ph$103eb      tya   RELOAD  `tya $04c9`
  ph$103ee      bcs   BRANCH  标志←CMP 分支 `bcs ph$103f5`
  ph$103f1[f]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10404`
  ph$103f3[f]  bcs   BRANCH  标志←OTHER 分支 `bcs ph$10424`
  ph$103f6[f]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10424`
  ph$10424[t]  rts   END  `rts $3cb5`
  ph$10404[t]  lda   RELOAD  `lda #$0`
  ph$10409[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1040f[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10414[t]  lda   RELOAD  `lda #$7f`
  ph$10419[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$103f6[t]  bcc   BRANCH  标志←OTHER 分支 `bcc ph$10424`
  ph$103f8[f]  lda   RELOAD  `lda $04b0`
  ph$103fb[f]  and   RELOAD  `and #$4`
  ph$103fd[f]  bne   BRANCH  标志←and 分支 `bne ph$10404`
  ph$103ff[f]  jsr   OPACITY_CALL  `jsr $8425`
  ph$10404[t]  lda   RELOAD  `lda #$0`
  ph$10409[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1040f[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10414[t]  lda   RELOAD  `lda #$7f`
  ph$10419[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$10424[t]  rts   END  `rts $3cb5`
```

### ph$10409 `lda ($2f),Y` @script_relocate_83b0（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1040b      sta   STORE  RAW 写回 `sta $0359,X`
  ph$1040f      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$10414      lda   RELOAD  `lda #$7f`
  ph$10419      jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$1040f `lda ($2f),Y` @script_relocate_83b0（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$10411      sta   STORE  RAW 写回 `sta $0361,X`
  ph$10414      lda   RELOAD  `lda #$7f`（血统断）
  ph$10419      jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$10490 `lda $0361,X` @cam_pair_dist_846f（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$7

```
  ph$10493      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$10495      cmp   CMP  LOW7 比对 #$7
  ph$10497      bne   BRANCH  标志←CMP 分支 `bne ph$104c9`
  ph$10499[f]  lda   RELOAD  `lda $4a,X`（血统断）
  ph$1049b[f]  and   RELOAD  `and #$80`
  ph$1049d[f]  bpl   BRANCH  标志←and 分支 `bpl ph$104c9`
  ph$1049f[f]  lda   RELOAD  `lda $92,X`
  ph$104a2[f]  adc   RELOAD  `adc $ad,X`
  ph$104a6[f]  lda   RELOAD  `lda $9b,X`
  ph$104a8[f]  adc   RELOAD  `adc $b6,X`
  ph$104ac[f]  lda   RELOAD  `lda $29`
  ph$104af[f]  sbc   RELOAD  `sbc $d2`
  ph$104b3[f]  lda   RELOAD  `lda $2a`
  ph$104b5[f]  sbc   RELOAD  `sbc $d3`
  ph$104b9[f]  bmi   BRANCH  标志←sbc 分支 `bmi ph$104bd`
  ph$104bb[f]  bpl   BRANCH  标志←sbc 分支 `bpl ph$104c9`
  ph$104bd[t]  lda   RELOAD  `lda $43,X`
  ph$104bf[t]  and   RELOAD  `and #$7f`
  ph$104c3[t]  beq   BRANCH  标志←CMP 分支 `beq ph$104c9`
```

### ph$1050e `lda $0359,X` @mode_gate_8507（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$4,#$7,#$12,#$17,$379

```
  ph$10511      cmp   CMP  RAW 比对 #$4
  ph$10513      bcc   BRANCH  标志←CMP 分支 `bcc ph$10556`
  ph$10515[f]  cmp   CMP  RAW 比对 #$7
  ph$10517[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10523`
  ph$10519[f]  cmp   CMP  RAW 比对 #$12
  ph$1051b[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10556`
  ph$1051d[f]  cmp   CMP  RAW 比对 #$17
  ph$1051f[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10535`
  ph$10523[t]  cmp   CMP  RAW 比对 $379
  ph$10526[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10556`
  ph$10529[f]  sbc   RELOAD  `sbc #$4`（血统断）
  ph$1052c[f]  lda   RELOAD  `lda $8558,Y`
  ph$10532[f]  jmp   END  `jmp $8544`
```

### ph$10560 `lda $0361,X` @type4_offset_gate_8560（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$4

```
  ph$10563      cmp   CMP  RAW 比对 #$4
  ph$10565      bne   BRANCH  标志←CMP 分支 `bne ph$105a5`
  ph$10569[f]  lda   RELOAD  `lda $0359,X`（血统断）
  ph$1056e[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10580`
  ph$10573[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10580`
  ph$10578[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10580`
  ph$10580[t]  lda   RELOAD  `lda $85a6,Y`
  ph$10584[t]  sbc   RELOAD  `sbc $77,X`
  ph$10586[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1058d`
  ph$10580[t]  lda   RELOAD  `lda $85a6,Y`
  ph$10584[t]  sbc   RELOAD  `sbc $77,X`
  ph$10586[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1058d`
  ph$10588[f]  eor   RELOAD  `eor #$ff`
  ph$1058b[f]  adc   RELOAD  `adc #$1`
  ph$1058d[f]  lsr   RELOAD  `lsr #$85`
  ph$10590[f]  lda   RELOAD  `lda #$8`
  ph$10593[f]  sbc   RELOAD  `sbc $19`
  ph$10595[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$10599`
  ph$1058d[t]  lsr   RELOAD  `lsr #$85`
  ph$10590[t]  lda   RELOAD  `lda #$8`
  ph$10593[t]  sbc   RELOAD  `sbc $19`
  ph$10595[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$10599`
  ph$105a5[t]  rts   END  `rts $a050`
```

### ph$10569 `lda $0359,X` @type4_offset_gate_8560（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1,#$3,#$4,#$7

```
  ph$1056c      cmp   CMP  RAW 比对 #$1
  ph$1056e      beq   BRANCH  标志←CMP 分支 `beq ph$10580`
  ph$10571[f]  cmp   CMP  RAW 比对 #$3
  ph$10573[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10580`
  ph$10576[f]  cmp   CMP  RAW 比对 #$4
  ph$10578[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10580`
  ph$1057b[f]  cmp   CMP  RAW 比对 #$7
  ph$1057d[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10580`
  ph$10580[t]  lda   RELOAD  `lda $85a6,Y`（血统断）
  ph$10584[t]  sbc   RELOAD  `sbc $77,X`
  ph$10586[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1058d`
  ph$10580[t]  lda   RELOAD  `lda $85a6,Y`（血统断）
  ph$10584[t]  sbc   RELOAD  `sbc $77,X`
  ph$10586[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1058d`
  ph$10588[f]  eor   RELOAD  `eor #$ff`
  ph$1058b[f]  adc   RELOAD  `adc #$1`
  ph$1058d[f]  lsr   RELOAD  `lsr #$85`
  ph$10590[f]  lda   RELOAD  `lda #$8`
  ph$10593[f]  sbc   RELOAD  `sbc $19`
  ph$10595[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$10599`
  ph$1058d[t]  lsr   RELOAD  `lsr #$85`
  ph$10590[t]  lda   RELOAD  `lda #$8`
  ph$10593[t]  sbc   RELOAD  `sbc $19`
  ph$10595[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$10599`
  ph$10580[t]  lda   RELOAD  `lda $85a6,Y`（血统断）
  ph$10584[t]  sbc   RELOAD  `sbc $77,X`
  ph$10586[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1058d`
  ph$10588[f]  eor   RELOAD  `eor #$ff`
  ph$1058b[f]  adc   RELOAD  `adc #$1`
  ph$1058d[f]  lsr   RELOAD  `lsr #$85`
  ph$10590[f]  lda   RELOAD  `lda #$8`
  ph$10593[f]  sbc   RELOAD  `sbc $19`
  ph$10595[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$10599`
  ph$10597[f]  lda   RELOAD  `lda #$0`
  ph$1059b[f]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$1059b[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$1058d[t]  lsr   RELOAD  `lsr #$85`
  ph$10590[t]  lda   RELOAD  `lda #$8`
  ph$10593[t]  sbc   RELOAD  `sbc $19`
  ph$10595[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$10599`
  ph$10597[f]  lda   RELOAD  `lda #$0`
  ph$1059b[f]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$1059b[t]  jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$105e4 `lda $0359,X` @script_fetch_85d3（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$105e7      asl   RELOAD  `asl #$a`（血统断）
  ph$105e8      asl   RELOAD  `asl #$18`
  ph$105ea      adc   RELOAD  `adc $0359,X`
  ph$105f0      lda   RELOAD  `lda ($2f),Y`
  ph$105f5      lda   RELOAD  `lda ($2f),Y`
  ph$105fa      lda   RELOAD  `lda ($2f),Y`
  ph$105fe      pla   RELOAD  `pla $60a8`
  ph$10600      rts   END  `rts $1ea5`
```

### ph$105ea `adc $0359,X` @script_fetch_85d3（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:adc

```
  ph$105ea      adc   AT_READ  读数在读取指令本身里就地参与运算（adc `adc $0359,X`）
  ph$105ed      tay   CARRY  Y←COMBINE:adc
  ph$105f0      lda   TABLE_INDEX  Y←COMBINE:adc+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$105f0      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$105f5      lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$105f5      lda   RELOAD  `lda ($2f),Y`
  ph$105fa      lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$105fa      lda   RELOAD  `lda ($2f),Y`
  ph$105fe      pla   RELOAD  `pla $60a8`
  ph$10600      rts   END  `rts $1ea5`
```

### ph$105f0 `lda ($2f),Y` @script_fetch_85d3（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$105f2      sta   STORE  RAW 写回 `sta $29`
  ph$105f5      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$105fa      lda   RELOAD  `lda ($2f),Y`
  ph$105fe      pla   RELOAD  `pla $60a8`
  ph$10600      rts   END  `rts $1ea5`
```

### ph$105f5 `lda ($2f),Y` @script_fetch_85d3（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$105f7      sta   STORE  RAW 写回 `sta $2a`
  ph$105fa      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$105fe      pla   RELOAD  `pla $60a8`
  ph$10600      rts   END  `rts $1ea5`
```

### ph$105fa `lda ($2f),Y` @script_fetch_85d3（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$105fc      sta   STORE  RAW 写回 `sta $23`
  ph$105fe      pla   RELOAD  `pla $60a8`（血统断）
  ph$10600      rts   END  `rts $1ea5`
```

### ph$1072e `lda $0359,X` @script_record_resolve_871f（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$10731      asl   RELOAD  `asl #$a`（血统断）
  ph$10732      asl   RELOAD  `asl #$18`
  ph$10734      adc   RELOAD  `adc $0359,X`
  ph$10738      lda   RELOAD  `lda ($2f),Y`
  ph$1073e      lda   RELOAD  `lda ($2f),Y`
  ph$10745      lda   RELOAD  `lda $03a9`
  ph$1074a      lda   RELOAD  `lda $03aa`
  ph$10750      lda   RELOAD  `lda ($2f),Y`
  ph$10752      sbc   RELOAD  `sbc $29`
  ph$10757      lda   RELOAD  `lda ($2f),Y`
  ph$10759      sbc   RELOAD  `sbc $2a`
  ph$1075c      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[f]  lda   RELOAD  `lda $03ab`
  ph$10776[f]  lda   RELOAD  `lda $03ac`
  ph$10750[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10752[t]  sbc   RELOAD  `sbc $29`
  ph$10757[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10759[t]  sbc   RELOAD  `sbc $2a`
  ph$1075c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
```

### ph$10734 `adc $0359,X` @script_record_resolve_871f（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:adc + STORE_OUT

```
  ph$10734      adc   AT_READ  读数在读取指令本身里就地参与运算（adc `adc $0359,X`）
  ph$10737      tay   CARRY  Y←COMBINE:adc
  ph$10738      lda   TABLE_INDEX  Y←COMBINE:adc 索引 表@$2f（`lda ($2f),Y`）
  ph$10738      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$1073e      lda   TABLE_INDEX  Y←COMBINE:adc+1 索引 表@$2f（`lda ($2f),Y`）
  ph$1073e      lda   RELOAD  `lda ($2f),Y`
  ph$10745      lda   RELOAD  `lda $03a9`
  ph$1074a      lda   RELOAD  `lda $03aa`
  ph$10750      lda   TABLE_INDEX  Y←COMBINE:adc+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10750      lda   RELOAD  `lda ($2f),Y`
  ph$10752      sbc   RELOAD  `sbc $29`
  ph$10757      lda   TABLE_INDEX  Y←COMBINE:adc+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10757      lda   RELOAD  `lda ($2f),Y`
  ph$10759      sbc   RELOAD  `sbc $2a`
  ph$1075c      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[f]  lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10762[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[f]  lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10768[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1076f[f]  sty   STORE  COMBINE:adc+1+1+1+1+1+1 写回 `sty $1f`
  ph$10771[f]  lda   RELOAD  `lda $03ab`
  ph$10776[f]  lda   RELOAD  `lda $03ac`
  ph$10750[t]  lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10750[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10752[t]  sbc   RELOAD  `sbc $29`
  ph$10757[t]  lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10757[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10759[t]  sbc   RELOAD  `sbc $2a`
  ph$1075c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[t]  lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1+1+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1+1+1+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1076f[t]  sty   STORE  COMBINE:adc+1+1+1+1+1+1+1+1 写回 `sty $1f`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
  ph$10762[t]  lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   TABLE_INDEX  Y←COMBINE:adc+1+1+1+1 索引 表@$2f（`lda ($2f),Y`）
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1076f[t]  sty   STORE  COMBINE:adc+1+1+1+1 写回 `sty $1f`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
```

### ph$10738 `lda ($2f),Y` @script_record_resolve_871f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1073a      sta   STORE  RAW 写回 `sta $03a9`
  ph$1073e      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$10745      lda   RELOAD  `lda $03a9`
  ph$1074a      lda   RELOAD  `lda $03aa`
  ph$10750      lda   RELOAD  `lda ($2f),Y`
  ph$10752      sbc   RELOAD  `sbc $29`
  ph$10757      lda   RELOAD  `lda ($2f),Y`
  ph$10759      sbc   RELOAD  `sbc $2a`
  ph$1075c      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[f]  lda   RELOAD  `lda $03ab`
  ph$10776[f]  lda   RELOAD  `lda $03ac`
  ph$10750[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10752[t]  sbc   RELOAD  `sbc $29`
  ph$10757[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10759[t]  sbc   RELOAD  `sbc $2a`
  ph$1075c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
```

### ph$1073e `lda ($2f),Y` @script_record_resolve_871f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$10740      sta   STORE  RAW 写回 `sta $03aa`
  ph$10745      lda   RELOAD  `lda $03a9`（血统断）
  ph$1074a      lda   RELOAD  `lda $03aa`
  ph$10750      lda   RELOAD  `lda ($2f),Y`
  ph$10752      sbc   RELOAD  `sbc $29`
  ph$10757      lda   RELOAD  `lda ($2f),Y`
  ph$10759      sbc   RELOAD  `sbc $2a`
  ph$1075c      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[f]  lda   RELOAD  `lda $03ab`
  ph$10776[f]  lda   RELOAD  `lda $03ac`
  ph$10750[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10752[t]  sbc   RELOAD  `sbc $29`
  ph$10757[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10759[t]  sbc   RELOAD  `sbc $2a`
  ph$1075c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
```

### ph$10750 `lda ($2f),Y` @script_record_resolve_871f（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$10752      sbc   RELOAD  `sbc $29`（血统断）
  ph$10757      lda   RELOAD  `lda ($2f),Y`
  ph$10759      sbc   RELOAD  `sbc $2a`
  ph$1075c      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[f]  lda   RELOAD  `lda $03ab`
  ph$10776[f]  lda   RELOAD  `lda $03ac`
  ph$10750[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10752[t]  sbc   RELOAD  `sbc $29`
  ph$10757[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10759[t]  sbc   RELOAD  `sbc $2a`
  ph$1075c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
```

### ph$10757 `lda ($2f),Y` @script_record_resolve_871f（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$10759      sbc   RELOAD  `sbc $2a`（血统断）
  ph$1075c      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[f]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[f]  lda   RELOAD  `lda $03ab`
  ph$10776[f]  lda   RELOAD  `lda $03ac`
  ph$10750[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10752[t]  sbc   RELOAD  `sbc $29`
  ph$10757[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10759[t]  sbc   RELOAD  `sbc $2a`
  ph$1075c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$10762`
  ph$10760[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1074f`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
  ph$10762[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10768[t]  lda   RELOAD  `lda ($2f),Y`
  ph$10771[t]  lda   RELOAD  `lda $03ab`
  ph$10776[t]  lda   RELOAD  `lda $03ac`
```

### ph$10762 `lda ($2f),Y` @script_record_resolve_871f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$10764      sta   STORE  RAW 写回 `sta $03ab`
  ph$10768      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$10771      lda   RELOAD  `lda $03ab`
  ph$10776      lda   RELOAD  `lda $03ac`
```

### ph$10768 `lda ($2f),Y` @script_record_resolve_871f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1076a      sta   STORE  RAW 写回 `sta $03ac`
  ph$10771      lda   RELOAD  `lda $03ab`（血统断）
  ph$10776      lda   RELOAD  `lda $03ac`
```

### ph$1077b `lda ($2f),Y` @object_script_engine（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$1077d      bmi   BRANCH  标志←READ 分支 `bmi ph$107eb`
  ph$10781[f]  lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$10787[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1078c[f]  pla   RELOAD  `pla $1e85`
  ph$1078f[f]  beq   BRANCH  标志←pla 分支 `beq ph$107a0`
  ph$10793[f]  beq   BRANCH  标志←CMP 分支 `beq ph$107a7`
  ph$10797[f]  beq   BRANCH  标志←CMP 分支 `beq ph$107ae`
  ph$107a7[t]  jsr   OPACITY_CALL  `jsr $8825`
  ph$107a0[t]  jsr   OPACITY_CALL  `jsr $87f9`
  ph$107eb[t]  lda   RELOAD  `lda #$ff`（血统断）
  ph$107f3[t]  and   RELOAD  `and #$7f`
  ph$107f8[t]  rts   END  `rts $adad`
```

### ph$10781 `lda ($2f),Y` @object_script_engine（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$10783      sta   STORE  RAW 写回 `sta $03ad`
  ph$10787      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$1078c      pla   RELOAD  `pla $1e85`
  ph$1078f      beq   BRANCH  标志←pla 分支 `beq ph$107a0`
  ph$10793[f]  beq   BRANCH  标志←CMP 分支 `beq ph$107a7`
  ph$10797[f]  beq   BRANCH  标志←CMP 分支 `beq ph$107ae`
  ph$10799[f]  jsr   OPACITY_CALL  `jsr $889f`
  ph$107ae[t]  jsr   OPACITY_CALL  `jsr $8862`
  ph$107a7[t]  jsr   OPACITY_CALL  `jsr $8825`
  ph$107a0[t]  jsr   OPACITY_CALL  `jsr $87f9`
```

### ph$10787 `lda ($2f),Y` @object_script_engine（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$10789      sta   STORE  RAW 写回 `sta $03ae`
  ph$1078c      pla   RELOAD  `pla $1e85`（血统断）
  ph$1078f      beq   BRANCH  标志←pla 分支 `beq ph$107a0`
  ph$10793[f]  beq   BRANCH  标志←CMP 分支 `beq ph$107a7`
  ph$10797[f]  beq   BRANCH  标志←CMP 分支 `beq ph$107ae`
  ph$10799[f]  jsr   OPACITY_CALL  `jsr $889f`
  ph$107ae[t]  jsr   OPACITY_CALL  `jsr $8862`
  ph$107a7[t]  jsr   OPACITY_CALL  `jsr $8825`
  ph$107a0[t]  jsr   OPACITY_CALL  `jsr $87f9`
```

### ph$107bd `lda ($2f),Y` @object_script_engine（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$107bf      sta   STORE  RAW 写回 `sta $19`
  ph$107c2      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$107c7      lda   RELOAD  `lda ($2f),Y`
  ph$107cb      lda   RELOAD  `lda $0422`
  ph$107ce      asl   RELOAD  `asl #$a8`
  ph$107d0      lda   RELOAD  `lda $8b21,Y`
  ph$107d5      lda   RELOAD  `lda $8b22,Y`
  ph$107da      lda   RELOAD  `lda $1a`
  ph$107dc      asl   RELOAD  `asl #$a`
  ph$107dd      asl   RELOAD  `asl #$18`
  ph$107df      adc   RELOAD  `adc $1a`
  ph$107e2      adc   RELOAD  `adc #$4`
  ph$107e5      lda   RELOAD  `lda ($2f),Y`
  ph$107ea      rts   END  `rts $ffa9`
```

### ph$107c2 `lda ($2f),Y` @object_script_engine（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$107c4      sta   STORE  RAW 写回 `sta $1a`
  ph$107c7      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$107cb      lda   RELOAD  `lda $0422`
  ph$107ce      asl   RELOAD  `asl #$a8`
  ph$107d0      lda   RELOAD  `lda $8b21,Y`
  ph$107d5      lda   RELOAD  `lda $8b22,Y`
  ph$107da      lda   RELOAD  `lda $1a`
  ph$107dc      asl   RELOAD  `asl #$a`
  ph$107dd      asl   RELOAD  `asl #$18`
  ph$107df      adc   RELOAD  `adc $1a`
  ph$107e2      adc   RELOAD  `adc #$4`
  ph$107e5      lda   RELOAD  `lda ($2f),Y`
  ph$107ea      rts   END  `rts $ffa9`
```

### ph$107c7 `lda ($2f),Y` @object_script_engine（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$107c9      sta   STORE  RAW 写回 `sta $1b`
  ph$107cb      lda   RELOAD  `lda $0422`（血统断）
  ph$107ce      asl   RELOAD  `asl #$a8`
  ph$107d0      lda   RELOAD  `lda $8b21,Y`
  ph$107d5      lda   RELOAD  `lda $8b22,Y`
  ph$107da      lda   RELOAD  `lda $1a`
  ph$107dc      asl   RELOAD  `asl #$a`
  ph$107dd      asl   RELOAD  `asl #$18`
  ph$107df      adc   RELOAD  `adc $1a`
  ph$107e2      adc   RELOAD  `adc #$4`
  ph$107e5      lda   RELOAD  `lda ($2f),Y`
  ph$107ea      rts   END  `rts $ffa9`
```

### ph$107e5 `lda ($2f),Y` @object_script_engine（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$107e7      sta   STORE  RAW 写回 `sta $1c`
  ph$107ea      rts   END  `rts $ffa9`
```

### ph$108ce `lda $0361,X` @cond_override_delta_sign（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$8

```
  ph$108d1      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$108d3      cmp   CMP  LOW7 比对 #$8
  ph$108d5      bne   BRANCH  标志←CMP 分支 `bne ph$108e3`
  ph$108d7[f]  lda   RELOAD  `lda $1f`（血统断）
  ph$108db[f]  bne   BRANCH  标志←CMP 分支 `bne ph$108e3`
  ph$108dd[f]  lda   RELOAD  `lda $037a`
  ph$108e3[f]  rts   END  `rts $1ba5`
  ph$108e3[t]  rts   END  `rts $1ba5`
  ph$108e3[t]  rts   END  `rts $1ba5`
```

### ph$1095d `lda ($29),Y` @slot_target_arrive_88f3（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1095f      sta   STORE  RAW 写回 `sta $0359,X`
  ph$10963      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$10968      jmp   END  `jmp $897c`
```

### ph$10963 `lda ($29),Y` @slot_target_arrive_88f3（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$10965      sta   STORE  RAW 写回 `sta $0361,X`
  ph$10968      jmp   END  `jmp $897c`
```

### ph$109df `lda $0359,X` @mode_state_remap_89b3（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1a,#$1e

```
  ph$109e2      cmp   CMP  RAW 比对 #$1a
  ph$109e4      bcc   BRANCH  标志←CMP 分支 `bcc ph$109f1`
  ph$109e6[f]  cmp   CMP  RAW 比对 #$1e
  ph$109e8[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$109f8`
  ph$109ea[f]  lda   RELOAD  `lda #$13`（血统断）
  ph$109ef[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$109f1[f]  lda   RELOAD  `lda #$e`
  ph$109f6[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$10a24[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$109f8[t]  lda   RELOAD  `lda #$f`（血统断）
  ph$109fd[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$109ff[f]  lda   RELOAD  `lda #$8`
  ph$10a04[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$10a24[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$109f1[t]  lda   RELOAD  `lda #$e`（血统断）
  ph$109f6[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$109f8[f]  lda   RELOAD  `lda #$f`
  ph$109fd[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$109ff[f]  lda   RELOAD  `lda #$8`
  ph$10a04[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$10a24[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$10a24[t]  jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$10a06 `lda $0359,X` @mode_state_remap_89b3（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$d,#$e

```
  ph$10a09      cmp   CMP  RAW 比对 #$d
  ph$10a0b      beq   BRANCH  标志←CMP 分支 `beq ph$10a18`
  ph$10a0d[f]  cmp   CMP  RAW 比对 #$e
  ph$10a0f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$10a1f`
  ph$10a11[f]  lda   RELOAD  `lda #$2`（血统断）
  ph$10a16[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$10a18[f]  lda   RELOAD  `lda #$c`
  ph$10a1d[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$10a24[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$10a1f[t]  lda   RELOAD  `lda #$3`（血统断）
  ph$10a24[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$10a18[t]  lda   RELOAD  `lda #$c`（血统断）
  ph$10a1d[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a24`
  ph$10a1f[f]  lda   RELOAD  `lda #$3`
  ph$10a24[f]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$10a24[t]  jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$10a2d `lda $0381,X` @obj_dist_arbitrate_8a2d（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$10a30      bpl   BRANCH  标志←READ 分支 `bpl ph$10aab`
  ph$10a32[f]  lda   RELOAD  `lda $0359,X`（血统断）
  ph$10a37[f]  lda   RELOAD  `lda $0381,X`
  ph$10a3a[f]  and   RELOAD  `and #$7f`
  ph$10a3e[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10a4a`
  ph$10a40[f]  lda   RELOAD  `lda $77,X`
  ph$10a44[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10a60`
  ph$10a46[f]  lda   RELOAD  `lda #$19`
  ph$10a48[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a62`
  ph$10a60[t]  lda   RELOAD  `lda #$18`
  ph$10a67[t]  jsr   OPACITY_CALL  `jsr $869f`
  ph$10a4c[t]  bne   BRANCH  标志←CMP 分支 `bne ph$10a62`
  ph$10a4e[f]  lda   RELOAD  `lda $80,X`
  ph$10a50[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a5c`
  ph$10a67[t]  jsr   OPACITY_CALL  `jsr $869f`
```

### ph$10a32 `lda $0359,X` @obj_dist_arbitrate_8a2d（WIDE_X；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$10a35      sta   STORE  RAW 写回 `sta $22`
  ph$10a37      lda   RELOAD  `lda $0381,X`（血统断）
  ph$10a3a      and   RELOAD  `and #$7f`
  ph$10a3e      bne   BRANCH  标志←CMP 分支 `bne ph$10a4a`
  ph$10a40[f]  lda   RELOAD  `lda $77,X`
  ph$10a44[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10a60`
  ph$10a46[f]  lda   RELOAD  `lda #$19`
  ph$10a48[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a62`
  ph$10a4c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10a62`
  ph$10a67[t]  jsr   OPACITY_CALL  `jsr $869f`
  ph$10a60[t]  lda   RELOAD  `lda #$18`
  ph$10a67[t]  jsr   OPACITY_CALL  `jsr $869f`
  ph$10a4c[t]  bne   BRANCH  标志←CMP 分支 `bne ph$10a62`
  ph$10a4e[f]  lda   RELOAD  `lda $80,X`
  ph$10a50[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a5c`
  ph$10a52[f]  lda   RELOAD  `lda $77,X`
  ph$10a56[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$10a5c`
  ph$10a5c[t]  lda   RELOAD  `lda #$10`
  ph$10a5e[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a62`
  ph$10a67[t]  jsr   OPACITY_CALL  `jsr $869f`
```

### ph$10a37 `lda $0381,X` @obj_dist_arbitrate_8a2d（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$19,#$10 + STORE_OUT

```
  ph$10a3a      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$10a3c      cmp   CMP  LOW7 比对 #$19
  ph$10a3e      bne   BRANCH  标志←CMP 分支 `bne ph$10a4a`
  ph$10a40[f]  lda   RELOAD  `lda $77,X`（血统断）
  ph$10a44[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10a60`
  ph$10a46[f]  lda   RELOAD  `lda #$19`
  ph$10a48[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a62`
  ph$10a4c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10a62`
  ph$10a67[t]  jsr   OPACITY_CALL  `jsr $869f`
  ph$10a60[t]  lda   RELOAD  `lda #$18`
  ph$10a67[t]  jsr   OPACITY_CALL  `jsr $869f`
  ph$10a4a[t]  cmp   CMP  LOW7 比对 #$10
  ph$10a4c[t]  bne   BRANCH  标志←CMP 分支 `bne ph$10a62`
  ph$10a4e[f]  lda   RELOAD  `lda $80,X`（血统断）
  ph$10a50[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a5c`
  ph$10a52[f]  lda   RELOAD  `lda $77,X`
  ph$10a56[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$10a5c`
  ph$10a5c[t]  lda   RELOAD  `lda #$10`
  ph$10a5e[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$10a62`
  ph$10a62[t]  sta   STORE  LOW7 写回 `sta $0359,X`
  ph$10a67[t]  jsr   OPACITY_CALL  `jsr $869f`（血统带进 callee）
```

### ph$10aba `cmp $0359,X` @obj_anim_table_scan_8aac（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$10aba      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $0359,X`）
  ph$10abd      beq   BRANCH  标志←READ 分支 `beq ph$10ac3`
  ph$10ac1[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$10ab7`
  ph$10ac4[f]  lda   RELOAD  `lda $8acd,Y`
  ph$10ac7[f]  ora   RELOAD  `ora #$80`
  ph$10acc[f]  rts   END  `rts $190a`
  ph$10ab7[t]  lda   RELOAD  `lda $8acd,Y`
  ph$10abd[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10ac3`
  ph$10ac1[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$10ab7`
  ph$10ac4[t]  lda   RELOAD  `lda $8acd,Y`
  ph$10ac7[t]  ora   RELOAD  `ora #$80`
  ph$10acc[t]  rts   END  `rts $190a`
  ph$10ac4[t]  lda   RELOAD  `lda $8acd,Y`
  ph$10ac7[t]  ora   RELOAD  `ora #$80`
  ph$10acc[t]  rts   END  `rts $190a`
```

### ph$10ad7 `ora ($2,X)` @obj_anim_table_scan_8aac（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$10ad7      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($2,X)`）
  ph$10ade      ora   RELOAD  `ora $6`（血统断）
  ph$10ae2      bpl   BRANCH  标志←ora 分支 `bpl ph$10af2`
  ph$10ae4[f]  bpl   BRANCH  标志←ora 分支 `bpl ph$10a9b`
  ph$10ae9[f]  bne   BRANCH  标志←ora 分支 `bne ph$10b1f`
  ph$10aeb[f]  lda   RELOAD  `lda $0422`
  ph$10af0[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10b1f`
  ph$10b20[t]  rts   END  `rts $8b3f`
  ph$10af2[t]  lda   RELOAD  `lda $0359,X`
  ph$10af7[t]  bne   BRANCH  标志←CMP 分支 `bne ph$10b1f`
  ph$10af9[f]  lda   RELOAD  `lda $80,X`
  ph$10afd[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10b0b`
  ph$10aff[f]  lda   RELOAD  `lda $77,X`
  ph$10b03[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10b0b`
  ph$10b0b[t]  lda   RELOAD  `lda $43,X`
  ph$10b0d[t]  and   RELOAD  `and #$7f`
  ph$10b11[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10b1f`
  ph$10b20[t]  rts   END  `rts $8b3f`
```

### ph$10af2 `lda $0359,X` @obj_anim_table_scan_8aac（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$2

```
  ph$10af5      cmp   CMP  RAW 比对 #$2
  ph$10af7      bne   BRANCH  标志←CMP 分支 `bne ph$10b1f`
  ph$10af9[f]  lda   RELOAD  `lda $80,X`（血统断）
  ph$10afd[f]  bne   BRANCH  标志←CMP 分支 `bne ph$10b0b`
  ph$10aff[f]  lda   RELOAD  `lda $77,X`
  ph$10b03[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10b0b`
  ph$10b07[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$10b0b`
  ph$10b0b[t]  lda   RELOAD  `lda $43,X`
  ph$10b0d[t]  and   RELOAD  `and #$7f`
  ph$10b11[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10b1f`
  ph$10b0b[t]  lda   RELOAD  `lda $43,X`
  ph$10b0d[t]  and   RELOAD  `and #$7f`
  ph$10b11[t]  beq   BRANCH  标志←CMP 分支 `beq ph$10b1f`
  ph$10b13[f]  lda   RELOAD  `lda $ad,X`
  ph$10b17[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$10b1f`
  ph$10b20[t]  rts   END  `rts $8b3f`
  ph$10b20[t]  rts   END  `rts $8b3f`
```

### ph$1252e `inc $03a1,X` @slot_service_a470（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$1252e      inc   RMW_INPLACE  就地读-改-写，值不进 A（`inc $03a1,X`）
```

### ph$12531 `lda $03a1,X` @slot_service_a470（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$8

```
  ph$12534      cmp   CMP  RAW 比对 #$8
  ph$12536      bcs   BRANCH  标志←CMP 分支 `bcs ph$12540`
  ph$12538[f]  lda   RELOAD  `lda $3e,X`（血统断）
  ph$1253a[f]  ora   RELOAD  `ora #$20`
  ph$1253f[f]  rts   END  `rts $6ab5`
  ph$12540[t]  lda   RELOAD  `lda $6a,X`（血统断）
  ph$12542[t]  ora   RELOAD  `ora #$80`
  ph$12546[t]  lda   RELOAD  `lda $3e,X`
  ph$12548[t]  and   RELOAD  `and #$df`
  ph$1254c[t]  and   RELOAD  `and #$40`
  ph$1254e[t]  beq   BRANCH  标志←and 分支 `beq ph$1257e`
  ph$12550[f]  lda   RELOAD  `lda $0389,X`
  ph$12553[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$12572`
  ph$12555[f]  lda   RELOAD  `lda $0363,X`
  ph$12558[f]  and   RELOAD  `and #$7f`
  ph$1255c[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12572`
  ph$12572[t]  lda   RELOAD  `lda $45,X`
  ph$12574[t]  and   RELOAD  `and #$7f`
  ph$12578[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1257e`
  ph$1257f[t]  rts   END  `rts $48bd`
```

### ph$12550 `lda $0389,X` @slot_service_a470（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$12553      beq   BRANCH  标志←READ 分支 `beq ph$12572`
  ph$12555[f]  lda   RELOAD  `lda $0363,X`（血统断）
  ph$12558[f]  and   RELOAD  `and #$7f`
  ph$1255c[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12572`
  ph$1255e[f]  lda   RELOAD  `lda $3e,X`
  ph$12560[f]  and   RELOAD  `and #$bf`
  ph$12567[f]  lda   RELOAD  `lda #$13`
  ph$1256c[f]  lda   RELOAD  `lda #$2a`
  ph$12570[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1257e`
  ph$12572[f]  lda   RELOAD  `lda $45,X`
  ph$12574[f]  and   RELOAD  `and #$7f`
  ph$12578[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1257e`
  ph$1257f[t]  rts   END  `rts $48bd`
  ph$12572[t]  lda   RELOAD  `lda $45,X`
  ph$12574[t]  and   RELOAD  `and #$7f`
  ph$12578[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1257e`
  ph$1257a[f]  lda   RELOAD  `lda #$26`
  ph$1257f[f]  rts   END  `rts $48bd`
  ph$1257f[t]  rts   END  `rts $48bd`
  ph$12572[t]  lda   RELOAD  `lda $45,X`（血统断）
  ph$12574[t]  and   RELOAD  `and #$7f`
  ph$12578[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1257e`
  ph$1257a[f]  lda   RELOAD  `lda #$26`
  ph$1257f[f]  rts   END  `rts $48bd`
  ph$1257f[t]  rts   END  `rts $48bd`
```

### ph$12555 `lda $0363,X` @slot_service_a470（WIDE_X；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$6

```
  ph$12558      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$1255a      cmp   CMP  LOW7 比对 #$6
  ph$1255c      beq   BRANCH  标志←CMP 分支 `beq ph$12572`
  ph$1255e[f]  lda   RELOAD  `lda $3e,X`（血统断）
  ph$12560[f]  and   RELOAD  `and #$bf`
  ph$12567[f]  lda   RELOAD  `lda #$13`
  ph$1256c[f]  lda   RELOAD  `lda #$2a`
  ph$12570[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1257e`
  ph$12572[f]  lda   RELOAD  `lda $45,X`
  ph$12574[f]  and   RELOAD  `and #$7f`
  ph$12578[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1257e`
  ph$1257a[f]  lda   RELOAD  `lda #$26`
  ph$1257f[f]  rts   END  `rts $48bd`
  ph$1257f[t]  rts   END  `rts $48bd`
  ph$1257f[t]  rts   END  `rts $48bd`
  ph$12572[t]  lda   RELOAD  `lda $45,X`（血统断）
  ph$12574[t]  and   RELOAD  `and #$7f`
  ph$12578[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1257e`
  ph$1257a[f]  lda   RELOAD  `lda #$26`
  ph$1257f[f]  rts   END  `rts $48bd`
  ph$1257f[t]  rts   END  `rts $48bd`
```

### ph$12564 `dec $0389,X` @slot_service_a470（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$12564      dec   RMW_INPLACE  就地读-改-写，值不进 A（`dec $0389,X`）
```

### ph$12580 `lda $0448,X` @sprite_merge_a580（INDEX_SLOT；读笔 42／读到 1 18）
标签 GATE_BIT7:bpl + MASK_7F

```
  ph$12583      bpl   BRANCH  标志←READ 分支 `bpl ph$12596`
  ph$12585[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$12587[f]  tay   CARRY  Y←LOW7
  ph$12589[f]  tya   RELOAD  `tya $0a0a`（血统断）
  ph$1258a[f]  asl   RELOAD  `asl #$a`
  ph$1258b[f]  asl   RELOAD  `asl #$a`
  ph$1258c[f]  asl   RELOAD  `asl #$a`
  ph$1258d[f]  asl   RELOAD  `asl #$85`
  ph$12590[f]  lda   RELOAD  `lda $6a,X`
  ph$12592[f]  ora   RELOAD  `ora $19`
```

### ph$12600 `lda $035b,X` @slot_classifier_a5ee（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:cmp $0359,Y

```
  ph$12603      cmp   CMP  RAW 比对 cmp $0359,Y
  ph$12606      beq   BRANCH  标志←CMP 分支 `beq ph$1262d`
  ph$12608[f]  lda   RELOAD  `lda $0361,Y`（血统断）
  ph$1260b[f]  and   RELOAD  `and #$7f`
  ph$1260f[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1261c`
  ph$12613[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1261c`
  ph$12617[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1261c`
  ph$1261c[t]  lda   RELOAD  `lda $036b,X`
  ph$1261f[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$125e5`
  ph$1261c[t]  lda   RELOAD  `lda $036b,X`
  ph$1261f[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$125e5`
  ph$12621[f]  lda   RELOAD  `lda $4c,X`
  ph$12623[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$125e5`
  ph$1262d[t]  lda   RELOAD  `lda $0369,Y`（血统断）
  ph$12630[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1263c`
  ph$12632[f]  lda   RELOAD  `lda $045c,X`
  ph$12637[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1263c`
  ph$12639[f]  jmp   END  `jmp $a748`
  ph$1263f[t]  lda   RELOAD  `lda $0043,Y`
  ph$12642[t]  and   RELOAD  `and #$7f`
  ph$12646[t]  bne   BRANCH  标志←CMP 分支 `bne ph$12650`
  ph$1263f[t]  lda   RELOAD  `lda $0043,Y`
  ph$12642[t]  and   RELOAD  `and #$7f`
  ph$12646[t]  bne   BRANCH  标志←CMP 分支 `bne ph$12650`
  ph$12648[f]  lda   RELOAD  `lda #$3`
  ph$1264d[f]  jmp   END  `jmp $a754`
  ph$12650[t]  jsr   OPACITY_CALL  `jsr $b36a`
```

### ph$1261c `lda $036b,X` @slot_classifier_a5ee（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$1261f      bmi   BRANCH  标志←READ 分支 `bmi ph$125e5`
  ph$12621[f]  lda   RELOAD  `lda $4c,X`（血统断）
  ph$12623[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$125e5`
  ph$12625[f]  lda   RELOAD  `lda #$0`
  ph$1262a[f]  jmp   END  `jmp $a754`
```

### ph$1272b `lda $0363,X` @slot_classifier_a5ee（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$1272e      bmi   BRANCH  标志←READ 分支 `bmi ph$12744`
  ph$12730[f]  lda   RELOAD  `lda $0045,Y`（血统断）
  ph$12733[f]  and   RELOAD  `and #$7f`
  ph$12737[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12740`
  ph$12739[f]  lda   RELOAD  `lda #$4`
  ph$1273e[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12754`
  ph$12740[f]  lda   RELOAD  `lda #$0`
  ph$12742[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$12772`
  ph$12754[t]  lda   RELOAD  `lda #$5`
  ph$12756[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$12772`
  ph$12740[t]  lda   RELOAD  `lda #$0`
  ph$12742[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$12772`
  ph$12744[f]  lda   RELOAD  `lda #$1`
  ph$12746[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12772`
  ph$12774[t]  lda   RELOAD  `lda $6c,X`
  ph$12776[t]  and   RELOAD  `and #$7f`
  ph$1277a[t]  beq   BRANCH  标志←CMP 分支 `beq ph$12781`
  ph$12744[t]  lda   RELOAD  `lda #$1`（血统断）
  ph$12746[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$12772`
  ph$12748[f]  lda   RELOAD  `lda #$2`
  ph$1274a[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12772`
  ph$1274c[f]  lda   RELOAD  `lda #$3`
  ph$1274e[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12772`
  ph$12774[t]  lda   RELOAD  `lda $6c,X`
  ph$12776[t]  and   RELOAD  `and #$7f`
  ph$1277a[t]  beq   BRANCH  标志←CMP 分支 `beq ph$12781`
  ph$12774[t]  lda   RELOAD  `lda $6c,X`
  ph$12776[t]  and   RELOAD  `and #$7f`
  ph$1277a[t]  beq   BRANCH  标志←CMP 分支 `beq ph$12781`
  ph$1277c[f]  lda   RELOAD  `lda #$0`
  ph$12781[f]  lda   RELOAD  `lda $6c,X`
  ph$12783[f]  and   RELOAD  `and #$7f`
  ph$12787[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12796`
  ph$12781[t]  lda   RELOAD  `lda $6c,X`
  ph$12783[t]  and   RELOAD  `and #$7f`
  ph$12787[t]  beq   BRANCH  标志←CMP 分支 `beq ph$12796`
```

### ph$128b6 `lda $0373,X` @pair_measure_behav_a886（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$128b9      bmi   BRANCH  标志←READ 分支 `bmi ph$128d7`
  ph$128bb[f]  lda   RELOAD  `lda $0458,X`（血统断）
  ph$128c0[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$128df`
  ph$128c2[f]  lda   RELOAD  `lda #$4a`
  ph$128c6[f]  rts   END  `rts $4ac9`
  ph$128df[t]  rts   END  `rts $6cb5`
  ph$128d7[t]  jsr   OPACITY_CALL  `jsr $b223`（血统带进 callee）
```

### ph$128cb `lda $0373,X` @pair_measure_behav_a886（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$128ce      bmi   BRANCH  标志←READ 分支 `bmi ph$128d7`
  ph$128d0[f]  lda   RELOAD  `lda $0458,X`（血统断）
  ph$128d5[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$128df`
  ph$128d7[f]  jsr   OPACITY_CALL  `jsr $b223`
  ph$128df[t]  rts   END  `rts $6cb5`
  ph$128d7[t]  jsr   OPACITY_CALL  `jsr $b223`（血统带进 callee）
```

### ph$129c5 `lda $0373,X` @behave_main_a994（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$129c8      bmi   BRANCH  标志←READ 分支 `bmi ph$129ab`
  ph$129ca[f]  lda   RELOAD  `lda $0458,X`（血统断）
  ph$129cf[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$129e3`
  ph$129d1[f]  lda   RELOAD  `lda $046c,X`
  ph$129d4[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$129da`
  ph$129d6[f]  and   RELOAD  `and #$7f`
  ph$129d8[f]  ora   RELOAD  `ora #$2`
  ph$129db[f]  lda   RELOAD  `lda $aa14,Y`
  ph$129e1[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$129f6`
  ph$129db[t]  lda   RELOAD  `lda $aa14,Y`
  ph$129e1[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$129f6`
  ph$129e3[t]  lda   RELOAD  `lda $046c,X`
  ph$129e6[t]  and   RELOAD  `and #$1`
  ph$129e8[t]  beq   BRANCH  标志←and 分支 `beq ph$129f1`
  ph$129ea[f]  lda   RELOAD  `lda #$80`
  ph$129ef[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$129f6`
  ph$129f1[t]  lda   RELOAD  `lda #$0`
  ph$129f6[t]  lda   RELOAD  `lda $45,X`
  ph$129f8[t]  and   RELOAD  `and #$7f`
  ph$129fc[t]  beq   BRANCH  标志←CMP 分支 `beq ph$12a07`
  ph$129ab[t]  lda   RELOAD  `lda $0458,X`（血统断）
  ph$129b0[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$12a04`
  ph$129b2[f]  lda   RELOAD  `lda $046c,X`
  ph$129b5[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$129be`
  ph$129b7[f]  lda   RELOAD  `lda #$c0`
  ph$129bc[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$129f6`
  ph$129be[t]  lda   RELOAD  `lda #$40`
  ph$129c3[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$129f6`
  ph$12a04[t]  jsr   OPACITY_CALL  `jsr $b223`
```

### ph$12a5a `lda $0373,X` @timer_stage1_aa53（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$2

```
  ph$12a5d      bpl   BRANCH  标志←READ 分支 `bpl ph$12a68`
  ph$12a5f[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$12a61[f]  cmp   CMP  LOW7 比对 #$2
  ph$12a63[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12a68`
  ph$12a65[f]  jsr   OPACITY_CALL  `jsr $b21a`（血统带进 callee）
  ph$12a68[t]  rts   END  `rts $00a9`
  ph$12a68[t]  rts   END  `rts $00a9`
```

### ph$12a8e `lda $0373,X` @timer_stage2_aa83（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12a91      bpl   BRANCH  标志←READ 分支 `bpl ph$12a9a`
  ph$12a93[f]  jsr   OPACITY_CALL  `jsr $b21a`（血统带进 callee）
```

### ph$12abf `lda $0373,X` @timer_stage3_aabf（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12ac2      bpl   BRANCH  标志←READ 分支 `bpl ph$12adc`
  ph$12ac4[f]  jsr   OPACITY_CALL  `jsr $b21a`（血统带进 callee）
```

### ph$12afa `lda $0373,X` @timer_stage4_aafa（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12afd      bpl   BRANCH  标志←READ 分支 `bpl ph$12b07`
  ph$12aff[f]  lda   RELOAD  `lda #$1`（血统断）
  ph$12b04[f]  jmp   END  `jmp $aa53`
  ph$12b07[t]  lda   RELOAD  `lda $045a,X`（血统断）
  ph$12b0c[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$12b15`
  ph$12b0e[f]  lda   RELOAD  `lda #$0`
  ph$12b15[f]  rts   END  `rts $6cb5`
  ph$12b15[t]  rts   END  `rts $6cb5`
```

### ph$12bad `lda $0373,X` @pair_state0_ab5e（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12bb0      bpl   BRANCH  标志←READ 分支 `bpl ph$12c09`
  ph$12bb5[f]  txa   RELOAD  `txa $0149`（血统断）
  ph$12bb6[f]  eor   RELOAD  `eor #$1`
  ph$12bb9[f]  lda   RELOAD  `lda $003e,Y`
  ph$12bbc[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12be1`
  ph$12bbe[f]  lda   RELOAD  `lda $036b,Y`
  ph$12bc1[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12be1`
  ph$12bc3[f]  lda   RELOAD  `lda $0311,Y`
  ph$12bc6[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12be1`
  ph$12be1[t]  lda   RELOAD  `lda #$4`
  ph$12be5[t]  lda   RELOAD  `lda $af,X`
  ph$12be8[t]  adc   RELOAD  `adc #$4`
  ph$12bec[t]  lda   RELOAD  `lda $b8,X`
  ph$12bee[t]  adc   RELOAD  `adc #$0`
  ph$12bf2[t]  lda   RELOAD  `lda $0474,X`
  ph$12bf7[t]  lda   RELOAD  `lda $0476,X`
  ph$12bfc[t]  lda   RELOAD  `lda $0478,X`
  ph$12bff[t]  ora   RELOAD  `ora #$80`
  ph$12c04[t]  lda   RELOAD  `lda #$6`
  ph$12c09[t]  rts   END  `rts $c1b5`
  ph$12be1[t]  lda   RELOAD  `lda #$4`
  ph$12be5[t]  lda   RELOAD  `lda $af,X`
  ph$12be8[t]  adc   RELOAD  `adc #$4`
  ph$12bec[t]  lda   RELOAD  `lda $b8,X`
  ph$12bee[t]  adc   RELOAD  `adc #$0`
  ph$12bf2[t]  lda   RELOAD  `lda $0474,X`
  ph$12bf7[t]  lda   RELOAD  `lda $0476,X`
  ph$12bfc[t]  lda   RELOAD  `lda $0478,X`
  ph$12bff[t]  ora   RELOAD  `ora #$80`
  ph$12c04[t]  lda   RELOAD  `lda #$6`
  ph$12c09[t]  rts   END  `rts $c1b5`
  ph$12c09[t]  rts   END  `rts $c1b5`
```

### ph$12c5a `cmp $035b,X` @pair_state1_ac0a（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$12c5a      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $035b,X`）
  ph$12c5d      bne   BRANCH  标志←READ 分支 `bne ph$12c69`
  ph$12c5f[f]  lda   RELOAD  `lda $0369,Y`
  ph$12c62[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$12c69`
  ph$12c64[f]  lda   RELOAD  `lda #$0`
  ph$12c68[f]  rts   END  `rts $80a9`
  ph$12c69[t]  lda   RELOAD  `lda #$80`
  ph$12c6e[t]  lda   RELOAD  `lda $0363,X`
  ph$12c71[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12c7e`
  ph$12c73[f]  lda   RELOAD  `lda $0373,X`
  ph$12c76[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cf1`
  ph$12c81[t]  txa   RELOAD  `txa $0149`
  ph$12c82[t]  eor   RELOAD  `eor #$1`
  ph$12c85[t]  lda   RELOAD  `lda $003e,Y`
  ph$12c88[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cae`
  ph$12c69[t]  lda   RELOAD  `lda #$80`
  ph$12c6e[t]  lda   RELOAD  `lda $0363,X`
  ph$12c71[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12c7e`
  ph$12c73[f]  lda   RELOAD  `lda $0373,X`
  ph$12c76[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cf1`
  ph$12c78[f]  and   RELOAD  `and #$7f`
  ph$12c7c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$12cf1`
  ph$12cf1[t]  rts   END  `rts $72bd`
  ph$12c81[t]  txa   RELOAD  `txa $0149`
  ph$12c82[t]  eor   RELOAD  `eor #$1`
  ph$12c85[t]  lda   RELOAD  `lda $003e,Y`
  ph$12c88[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cae`
  ph$12c8a[f]  lda   RELOAD  `lda $036b,Y`
  ph$12c8d[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cae`
  ph$12cae[t]  lda   RELOAD  `lda #$4`
  ph$12cb2[t]  lda   RELOAD  `lda $af,X`
  ph$12cb5[t]  sbc   RELOAD  `sbc #$a`
  ph$12cb9[t]  lda   RELOAD  `lda $b8,X`
  ph$12cbb[t]  sbc   RELOAD  `sbc #$0`
  ph$12cbf[t]  lda   RELOAD  `lda $0474,X`
  ph$12cc4[t]  lda   RELOAD  `lda $0476,X`
  ph$12cc9[t]  lda   RELOAD  `lda $0478,X`
  ph$12ccc[t]  ora   RELOAD  `ora #$80`
  ph$12cd1[t]  and   RELOAD  `and #$7f`
  ph$12cd3[t]  asl   RELOAD  `asl #$a8`
  ph$12cd5[t]  lda   RELOAD  `lda $a138,Y`
  ph$12cda[t]  lda   RELOAD  `lda $a139,Y`
  ph$12ce1[t]  lda   RELOAD  `lda ($29),Y`
  ph$12ce7[t]  lda   RELOAD  `lda ($29),Y`
  ph$12cec[t]  lda   RELOAD  `lda #$6`
  ph$12cf1[t]  rts   END  `rts $72bd`
```

### ph$12c6e `lda $0363,X` @pair_state1_ac0a（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12c71      bpl   BRANCH  标志←READ 分支 `bpl ph$12c7e`
  ph$12c73[f]  lda   RELOAD  `lda $0373,X`（血统断）
  ph$12c76[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cf1`
  ph$12c78[f]  and   RELOAD  `and #$7f`
  ph$12c7c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$12cf1`
  ph$12c81[f]  txa   RELOAD  `txa $0149`
  ph$12c82[f]  eor   RELOAD  `eor #$1`
  ph$12c85[f]  lda   RELOAD  `lda $003e,Y`
  ph$12c88[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cae`
  ph$12cf1[t]  rts   END  `rts $72bd`
  ph$12cf1[t]  rts   END  `rts $72bd`
  ph$12c81[t]  txa   RELOAD  `txa $0149`（血统断）
  ph$12c82[t]  eor   RELOAD  `eor #$1`
  ph$12c85[t]  lda   RELOAD  `lda $003e,Y`
  ph$12c88[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cae`
  ph$12c8a[f]  lda   RELOAD  `lda $036b,Y`
  ph$12c8d[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cae`
  ph$12c8f[f]  lda   RELOAD  `lda $0311,Y`
  ph$12c92[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$12cae`
  ph$12cae[t]  lda   RELOAD  `lda #$4`
  ph$12cb2[t]  lda   RELOAD  `lda $af,X`
  ph$12cb5[t]  sbc   RELOAD  `sbc #$a`
  ph$12cb9[t]  lda   RELOAD  `lda $b8,X`
  ph$12cbb[t]  sbc   RELOAD  `sbc #$0`
  ph$12cbf[t]  lda   RELOAD  `lda $0474,X`
  ph$12cc4[t]  lda   RELOAD  `lda $0476,X`
  ph$12cc9[t]  lda   RELOAD  `lda $0478,X`
  ph$12ccc[t]  ora   RELOAD  `ora #$80`
  ph$12cd1[t]  and   RELOAD  `and #$7f`
  ph$12cd3[t]  asl   RELOAD  `asl #$a8`
  ph$12cd5[t]  lda   RELOAD  `lda $a138,Y`
  ph$12cda[t]  lda   RELOAD  `lda $a139,Y`
  ph$12ce1[t]  lda   RELOAD  `lda ($29),Y`
  ph$12ce7[t]  lda   RELOAD  `lda ($29),Y`
  ph$12cec[t]  lda   RELOAD  `lda #$6`
  ph$12cf1[t]  rts   END  `rts $72bd`
  ph$12cae[t]  lda   RELOAD  `lda #$4`
  ph$12cb2[t]  lda   RELOAD  `lda $af,X`
  ph$12cb5[t]  sbc   RELOAD  `sbc #$a`
  ph$12cb9[t]  lda   RELOAD  `lda $b8,X`
  ph$12cbb[t]  sbc   RELOAD  `sbc #$0`
  ph$12cbf[t]  lda   RELOAD  `lda $0474,X`
  ph$12cc4[t]  lda   RELOAD  `lda $0476,X`
  ph$12cc9[t]  lda   RELOAD  `lda $0478,X`
  ph$12ccc[t]  ora   RELOAD  `ora #$80`
  ph$12cd1[t]  and   RELOAD  `and #$7f`
  ph$12cd3[t]  asl   RELOAD  `asl #$a8`
  ph$12cd5[t]  lda   RELOAD  `lda $a138,Y`
  ph$12cda[t]  lda   RELOAD  `lda $a139,Y`
  ph$12ce1[t]  lda   RELOAD  `lda ($29),Y`
  ph$12ce7[t]  lda   RELOAD  `lda ($29),Y`
  ph$12cec[t]  lda   RELOAD  `lda #$6`
  ph$12cf1[t]  rts   END  `rts $72bd`
```

### ph$12c73 `lda $0373,X` @pair_state1_ac0a（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$2

```
  ph$12c76      bpl   BRANCH  标志←READ 分支 `bpl ph$12cf1`
  ph$12c78[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$12c7a[f]  cmp   CMP  LOW7 比对 #$2
  ph$12c7c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$12cf1`
  ph$12c81[f]  txa   RELOAD  `txa $0149`（血统断）
  ph$12c82[f]  eor   RELOAD  `eor #$1`
  ph$12c85[f]  lda   RELOAD  `lda $003e,Y`
  ph$12c88[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cae`
  ph$12c8a[f]  lda   RELOAD  `lda $036b,Y`
  ph$12c8d[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12cae`
  ph$12cae[t]  lda   RELOAD  `lda #$4`
  ph$12cb2[t]  lda   RELOAD  `lda $af,X`
  ph$12cb5[t]  sbc   RELOAD  `sbc #$a`
  ph$12cb9[t]  lda   RELOAD  `lda $b8,X`
  ph$12cbb[t]  sbc   RELOAD  `sbc #$0`
  ph$12cbf[t]  lda   RELOAD  `lda $0474,X`
  ph$12cc4[t]  lda   RELOAD  `lda $0476,X`
  ph$12cc9[t]  lda   RELOAD  `lda $0478,X`
  ph$12ccc[t]  ora   RELOAD  `ora #$80`
  ph$12cd1[t]  and   RELOAD  `and #$7f`
  ph$12cd3[t]  asl   RELOAD  `asl #$a8`
  ph$12cd5[t]  lda   RELOAD  `lda $a138,Y`
  ph$12cda[t]  lda   RELOAD  `lda $a139,Y`
  ph$12ce1[t]  lda   RELOAD  `lda ($29),Y`
  ph$12ce7[t]  lda   RELOAD  `lda ($29),Y`
  ph$12cec[t]  lda   RELOAD  `lda #$6`
  ph$12cf1[t]  rts   END  `rts $72bd`
  ph$12cf1[t]  rts   END  `rts $72bd`
  ph$12cf1[t]  rts   END  `rts $72bd`
```

### ph$12ce1 `lda ($29),Y` @pair_state1_ac0a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$12ce3      sta   STORE  RAW 写回 `sta $035b,X`
  ph$12ce7      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$12cec      lda   RELOAD  `lda #$6`
  ph$12cf1      rts   END  `rts $72bd`
```

### ph$12ce7 `lda ($29),Y` @pair_state1_ac0a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$12ce9      sta   STORE  RAW 写回 `sta $0363,X`
  ph$12cec      lda   RELOAD  `lda #$6`（血统断）
  ph$12cf1      rts   END  `rts $72bd`
```

### ph$12d29 `lda $0373,X` @pair_state2_acf2（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12d2c      bpl   BRANCH  标志←READ 分支 `bpl ph$12cf1`
  ph$12d2e[f]  lda   RELOAD  `lda $65,X`（血统断）
  ph$12d30[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12d39`
  ph$12d32[f]  lda   RELOAD  `lda #$c0`
  ph$12d37[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12d3e`
  ph$12d39[f]  lda   RELOAD  `lda #$40`
  ph$12d3e[f]  lda   RELOAD  `lda $0478,X`
  ph$12d41[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$12d49`
  ph$12d3e[t]  lda   RELOAD  `lda $0478,X`
  ph$12d41[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$12d49`
  ph$12d39[t]  lda   RELOAD  `lda #$40`
  ph$12d3e[t]  lda   RELOAD  `lda $0478,X`
  ph$12d41[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$12d49`
  ph$12d43[f]  jsr   OPACITY_CALL  `jsr $b230`
  ph$12d49[t]  jsr   OPACITY_CALL  `jsr $b23c`
```

### ph$12d4f `lda $0373,X` @pair_state2_acf2（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$2,#$1

```
  ph$12d52      bpl   BRANCH  标志←READ 分支 `bpl ph$12d8f`
  ph$12d54[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$12d56[f]  cmp   CMP  LOW7 比对 #$2
  ph$12d58[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12d5e`
  ph$12d5a[f]  cmp   CMP  LOW7 比对 #$1
  ph$12d5c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$12d8f`
  ph$12d5e[f]  lda   RELOAD  `lda $c1,X`（血统断）
  ph$12d62[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12d88`
  ph$12d8f[t]  rts   END  `rts $6f4c`
  ph$12d5e[t]  lda   RELOAD  `lda $c1,X`（血统断）
  ph$12d62[t]  beq   BRANCH  标志←CMP 分支 `beq ph$12d88`
  ph$12d64[f]  lda   RELOAD  `lda $045a,X`
  ph$12d69[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$12d88`
  ph$12d88[t]  lda   RELOAD  `lda #$8`
  ph$12d8f[t]  rts   END  `rts $6f4c`
  ph$12d8f[t]  rts   END  `rts $6f4c`
```

### ph$12d71 `lda $0363,X` @pair_state2_acf2（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$12d74      bmi   BRANCH  标志←READ 分支 `bmi ph$12d7c`
  ph$12d76[f]  lda   RELOAD  `lda #$9`（血统断）
  ph$12d7a[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12d8c`
  ph$12d7c[f]  lda   RELOAD  `lda #$38`
  ph$12d80[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12d8c`
  ph$12d82[f]  lda   RELOAD  `lda #$48`
  ph$12d86[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12d8c`
  ph$12d8f[t]  rts   END  `rts $6f4c`
  ph$12d8f[t]  rts   END  `rts $6f4c`
  ph$12d7c[t]  lda   RELOAD  `lda #$38`（血统断）
  ph$12d80[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$12d8c`
  ph$12d82[f]  lda   RELOAD  `lda #$48`
  ph$12d86[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12d8c`
  ph$12d88[f]  lda   RELOAD  `lda #$8`
  ph$12d8f[f]  rts   END  `rts $6f4c`
  ph$12d8f[t]  rts   END  `rts $6f4c`
  ph$12d8f[t]  rts   END  `rts $6f4c`
```

### ph$12d9a `lda $035b,X` @pair_dist_gate_ad93（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$6

```
  ph$12d9d      cmp   CMP  RAW 比对 #$6
  ph$12d9f      bne   BRANCH  标志←CMP 分支 `bne ph$12dcb`
  ph$12da1[f]  lda   RELOAD  `lda $94,X`（血统断）
  ph$12da5[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$12dcb`
  ph$12da7[f]  lda   RELOAD  `lda #$c0`
  ph$12dac[f]  lda   RELOAD  `lda $79,X`
  ph$12daf[f]  sbc   RELOAD  `sbc #$70`
  ph$12db3[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$12dc3`
  ph$12db5[f]  lda   RELOAD  `lda $19`
  ph$12db7[f]  eor   RELOAD  `eor #$ff`
  ph$12dba[f]  adc   RELOAD  `adc #$1`
  ph$12dbe[f]  lda   RELOAD  `lda #$40`
  ph$12dc3[f]  lda   RELOAD  `lda $19`
  ph$12dc7[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$12dcb`
  ph$12dc3[t]  lda   RELOAD  `lda $19`
  ph$12dc7[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$12dcb`
  ph$12dcc[t]  rts   END  `rts $72bd`
  ph$12dcc[t]  rts   END  `rts $72bd`
```

### ph$12dee `lda $0373,X` @pair_state3_adcd（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$2

```
  ph$12df1      bpl   BRANCH  标志←READ 分支 `bpl ph$12e14`
  ph$12df3[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$12df5[f]  cmp   CMP  LOW7 比对 #$2
  ph$12df7[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12e00`
  ph$12df9[f]  lda   RELOAD  `lda $0363,X`（血统断）
  ph$12dfc[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12e77`
  ph$12dfe[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$12e20`
  ph$12e00[t]  lda   RELOAD  `lda $c1,X`（血统断）
  ph$12e04[t]  bne   BRANCH  标志←CMP 分支 `bne ph$12e0a`
  ph$12e06[f]  lda   RELOAD  `lda #$8`
  ph$12e08[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12e0c`
  ph$12e0a[t]  lda   RELOAD  `lda #$7`
  ph$12e0e[t]  lda   RELOAD  `lda #$3`
  ph$12e13[t]  rts   END  `rts $63bd`
  ph$12e14[t]  lda   RELOAD  `lda $0363,X`（血统断）
  ph$12e17[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12e77`
  ph$12e19[f]  lda   RELOAD  `lda $0458,X`
  ph$12e1e[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$12e77`
  ph$12e20[f]  lda   RELOAD  `lda $046c,X`
  ph$12e23[f]  and   RELOAD  `and #$1`
  ph$12e25[f]  beq   BRANCH  标志←and 分支 `beq ph$12e2e`
```

### ph$12df9 `lda $0363,X` @pair_state3_adcd（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12dfc      bpl   BRANCH  标志←READ 分支 `bpl ph$12e77`
  ph$12dfe[f]  bmi   BRANCH  标志←READ 分支 `bmi ph$12e20`
  ph$12e00[f]  lda   RELOAD  `lda $c1,X`（血统断）
  ph$12e04[f]  bne   BRANCH  标志←CMP 分支 `bne ph$12e0a`
  ph$12e06[f]  lda   RELOAD  `lda #$8`
  ph$12e08[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12e0c`
  ph$12e0a[t]  lda   RELOAD  `lda #$7`
  ph$12e0e[t]  lda   RELOAD  `lda #$3`
  ph$12e13[t]  rts   END  `rts $63bd`
  ph$12e20[t]  lda   RELOAD  `lda $046c,X`（血统断）
  ph$12e23[t]  and   RELOAD  `and #$1`
  ph$12e25[t]  beq   BRANCH  标志←and 分支 `beq ph$12e2e`
  ph$12e27[f]  lda   RELOAD  `lda #$80`
  ph$12e2c[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12e33`
  ph$12e2e[t]  lda   RELOAD  `lda #$0`
  ph$12e39[t]  lda   RELOAD  `lda $0359,Y`
  ph$12e3f[t]  bne   BRANCH  标志←CMP 分支 `bne ph$12e48`
```

### ph$12e14 `lda $0363,X` @pair_state3_adcd（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12e17      bpl   BRANCH  标志←READ 分支 `bpl ph$12e77`
  ph$12e19[f]  lda   RELOAD  `lda $0458,X`（血统断）
  ph$12e1e[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$12e77`
  ph$12e20[f]  lda   RELOAD  `lda $046c,X`
  ph$12e23[f]  and   RELOAD  `and #$1`
  ph$12e25[f]  beq   BRANCH  标志←and 分支 `beq ph$12e2e`
  ph$12e27[f]  lda   RELOAD  `lda #$80`
  ph$12e2c[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12e33`
  ph$12e2e[t]  lda   RELOAD  `lda #$0`
  ph$12e39[t]  lda   RELOAD  `lda $0359,Y`
  ph$12e3f[t]  bne   BRANCH  标志←CMP 分支 `bne ph$12e48`
```

### ph$12e3c `cmp $035b,X` @pair_state3_adcd（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$12e3c      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $035b,X`）
  ph$12e3f      bne   BRANCH  标志←READ 分支 `bne ph$12e48`
  ph$12e41[f]  lda   RELOAD  `lda $0369,Y`
  ph$12e44[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$12e48`
  ph$12e46[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12e73`
  ph$12e48[f]  lda   RELOAD  `lda $0373,X`
  ph$12e4b[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12e77`
  ph$12e48[t]  lda   RELOAD  `lda $0373,X`
  ph$12e4b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12e77`
  ph$12e4d[f]  and   RELOAD  `and #$7f`
  ph$12e51[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12e54`
  ph$12e48[t]  lda   RELOAD  `lda $0373,X`
  ph$12e4b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12e77`
  ph$12e4d[f]  and   RELOAD  `and #$7f`
  ph$12e51[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12e54`
  ph$12e53[f]  rts   END  `rts $07a9`
  ph$12e54[t]  lda   RELOAD  `lda #$7`
  ph$12e5b[t]  lda   RELOAD  `lda $0422`
  ph$12e60[t]  bne   BRANCH  标志←CMP 分支 `bne ph$12e77`
```

### ph$12e48 `lda $0373,X` @pair_state3_adcd（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$2

```
  ph$12e4b      bpl   BRANCH  标志←READ 分支 `bpl ph$12e77`
  ph$12e4d[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$12e4f[f]  cmp   CMP  LOW7 比对 #$2
  ph$12e51[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12e54`
  ph$12e53[f]  rts   END  `rts $07a9`
  ph$12e54[t]  lda   RELOAD  `lda #$7`（血统断）
  ph$12e5b[t]  lda   RELOAD  `lda $0422`
  ph$12e60[t]  bne   BRANCH  标志←CMP 分支 `bne ph$12e77`
  ph$12e62[f]  lda   RELOAD  `lda $035b,X`
  ph$12e67[f]  bne   BRANCH  标志←CMP 分支 `bne ph$12e77`
```

### ph$12e62 `lda $035b,X` @pair_state3_adcd（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1

```
  ph$12e65      cmp   CMP  RAW 比对 #$1
  ph$12e67      bne   BRANCH  标志←CMP 分支 `bne ph$12e77`
  ph$12e69[f]  lda   RELOAD  `lda #$c0`（血统断）
  ph$12e6e[f]  rts   END  `rts $4cb5`
```

### ph$12e7e `cmp $035b,X` @pair_state5_ae78（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$12e7e      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $035b,X`）
  ph$12e81      bne   BRANCH  标志←READ 分支 `bne ph$12e88`
  ph$12e83[f]  lda   RELOAD  `lda $0369,Y`
  ph$12e86[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ec8`
  ph$12e88[f]  lda   RELOAD  `lda $af,X`
  ph$12e8b[f]  sbc   RELOAD  `sbc $00ad,Y`
  ph$12e90[f]  lda   RELOAD  `lda $b8,X`
  ph$12e92[f]  sbc   RELOAD  `sbc $00b6,Y`
  ph$12e97[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$12ebc`
  ph$12e99[f]  lda   RELOAD  `lda $0369,Y`
  ph$12e9c[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ea5`
  ph$12ebc[t]  lda   RELOAD  `lda $0369,Y`
  ph$12ebf[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ec8`
  ph$12ec8[t]  lda   RELOAD  `lda $036b,X`
  ph$12ecb[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ee4`
  ph$12ecd[f]  lda   RELOAD  `lda #$80`
  ph$12ed2[f]  lda   RELOAD  `lda $45,X`
  ph$12ed4[f]  and   RELOAD  `and #$7f`
  ph$12ed8[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12ee8`
  ph$12ee4[t]  lda   RELOAD  `lda #$0`
  ph$12ee8[t]  rts   END  `rts $2320`
  ph$12e88[t]  lda   RELOAD  `lda $af,X`
  ph$12e8b[t]  sbc   RELOAD  `sbc $00ad,Y`
  ph$12e90[t]  lda   RELOAD  `lda $b8,X`
  ph$12e92[t]  sbc   RELOAD  `sbc $00b6,Y`
  ph$12e97[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$12ebc`
  ph$12e99[f]  lda   RELOAD  `lda $0369,Y`
  ph$12e9c[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ea5`
  ph$12e9e[f]  lda   RELOAD  `lda $045c,X`
  ph$12ea3[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$12edf`
  ph$12ea5[t]  lda   RELOAD  `lda $036b,X`
  ph$12ea8[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ee4`
  ph$12ebc[t]  lda   RELOAD  `lda $0369,Y`
  ph$12ebf[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ec8`
  ph$12ec1[f]  lda   RELOAD  `lda $045c,X`
  ph$12ec6[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$12edf`
  ph$12ec8[t]  lda   RELOAD  `lda $036b,X`
  ph$12ecb[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ee4`
```

### ph$12ea5 `lda $036b,X` @pair_state5_ae78（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12ea8      bpl   BRANCH  标志←READ 分支 `bpl ph$12ee4`
  ph$12eaa[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$12eaf[f]  lda   RELOAD  `lda $45,X`
  ph$12eb1[f]  and   RELOAD  `and #$7f`
  ph$12eb5[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12ee8`
  ph$12eb7[f]  lda   RELOAD  `lda #$3`
  ph$12ebb[f]  rts   END  `rts $69b9`
  ph$12ee8[t]  rts   END  `rts $2320`
  ph$12ee4[t]  lda   RELOAD  `lda #$0`（血统断）
  ph$12ee8[t]  rts   END  `rts $2320`
```

### ph$12ec8 `lda $036b,X` @pair_state5_ae78（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$12ecb      bpl   BRANCH  标志←READ 分支 `bpl ph$12ee4`
  ph$12ecd[f]  lda   RELOAD  `lda #$80`（血统断）
  ph$12ed2[f]  lda   RELOAD  `lda $45,X`
  ph$12ed4[f]  and   RELOAD  `and #$7f`
  ph$12ed8[f]  beq   BRANCH  标志←CMP 分支 `beq ph$12ee8`
  ph$12eda[f]  lda   RELOAD  `lda #$5`
  ph$12ede[f]  rts   END  `rts $04a9`
  ph$12ee8[t]  rts   END  `rts $2320`
  ph$12ee4[t]  lda   RELOAD  `lda #$0`（血统断）
  ph$12ee8[t]  rts   END  `rts $2320`
```

### ph$12ef2 `cmp $035b,X` @pair_clear_aee9（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$12ef2      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $035b,X`）
  ph$12ef5      bne   BRANCH  标志←READ 分支 `bne ph$12ee8`
  ph$12ef7[f]  lda   RELOAD  `lda $0369,Y`
  ph$12efa[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12ee4`
  ph$12efc[f]  rts   END  `rts $72bd`
```

### ph$12f99 `lda $0373,X` @behave4_pair_measure_af5c（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$12f9c      bmi   BRANCH  标志←READ 分支 `bmi ph$12f81`
  ph$12f9e[f]  lda   RELOAD  `lda $1a`（血统断）
  ph$12fa0[f]  and   RELOAD  `and #$1`
  ph$12fa2[f]  beq   BRANCH  标志←and 分支 `beq ph$12fab`
  ph$12fa4[f]  lda   RELOAD  `lda #$80`
  ph$12fa9[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12fb0`
  ph$12fab[f]  lda   RELOAD  `lda #$0`
  ph$12fb0[f]  lda   RELOAD  `lda $1a`
  ph$12fb2[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12fb8`
  ph$12fb0[t]  lda   RELOAD  `lda $1a`
  ph$12fb2[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12fb8`
  ph$12fab[t]  lda   RELOAD  `lda #$0`
  ph$12fb0[t]  lda   RELOAD  `lda $1a`
  ph$12fb2[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12fb8`
  ph$12fb4[f]  jsr   OPACITY_CALL  `jsr $b241`
  ph$12fb8[t]  jsr   OPACITY_CALL  `jsr $b235`
  ph$12f81[t]  lda   RELOAD  `lda $29`（血统断）
  ph$12f85[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$12fbc`
  ph$12f87[f]  lda   RELOAD  `lda $1a`
  ph$12f89[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$12f92`
  ph$12f8b[f]  lda   RELOAD  `lda #$c0`
  ph$12f90[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$12fb0`
  ph$12f92[t]  lda   RELOAD  `lda #$40`
  ph$12f97[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$12fb0`
  ph$12fbc[t]  lda   RELOAD  `lda $0454,X`
  ph$12fc5[t]  lda   RELOAD  `lda $00bf,Y`
  ph$12fcc[t]  lda   RELOAD  `lda $b364,Y`
  ph$12fd1[t]  beq   BRANCH  标志←CMP 分支 `beq ph$12fd6`
  ph$12fd4[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$12fcc`
  ph$12fd6[t]  tya   RELOAD  `tya $489d`
  ph$12fda[t]  lda   RELOAD  `lda #$11`
  ph$12fe1[t]  rts   END  `rts $45b5`
```

### ph$13137 `lda ($29),Y` @behav_typestream_load_b126（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$13139      sta   STORE  RAW 写回 `sta $45,X`
  ph$1313b      rts   END  `rts $6cb5`
```

### ph$13161 `lda $0373,X` @behave8_flip_rearm_b13c（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$13164      bpl   BRANCH  标志←READ 分支 `bpl ph$13169`
  ph$13166[f]  jsr   OPACITY_CALL  `jsr $b21a`（血统带进 callee）
  ph$13169[t]  jsr   OPACITY_CALL  `jsr $b36a`（血统带进 callee）
```

### ph$13195 `lda $0373,X` @behave10_pos_compare_b18d（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$13198      bpl   BRANCH  标志←READ 分支 `bpl ph$131a6`
  ph$1319a[f]  lda   RELOAD  `lda #$ff`（血统断）
  ph$1319f[f]  lda   RELOAD  `lda #$0`
  ph$131a3[f]  jmp   END  `jmp $b206`
  ph$131a6[t]  jsr   OPACITY_CALL  `jsr $b716`（血统带进 callee）
```

### ph$132dd `lda $044c,X` @slot_classify_b2dd（INDEX_SLOT；读笔 6105／读到 1 661）
标签 GATE_BIT7:bmi

```
  ph$132e0      bmi   BRANCH  标志←READ 分支 `bmi ph$132f2`
  ph$132e2[f]  lda   RELOAD  `lda $6a,X`（血统断）
  ph$132e4[f]  and   RELOAD  `and #$70`
  ph$132e6[f]  bne   BRANCH  标志←and 分支 `bne ph$132f3`
  ph$132e8[f]  lda   RELOAD  `lda $c1,X`
  ph$132ec[f]  beq   BRANCH  标志←CMP 分支 `beq ph$13301`
  ph$132f0[f]  beq   BRANCH  标志←CMP 分支 `beq ph$13301`
  ph$13307[t]  lda   RELOAD  `lda $003c,Y`
  ph$1330a[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$13315`
  ph$132f3[t]  lsr   RELOAD  `lsr #$4a`
  ph$132f4[t]  lsr   RELOAD  `lsr #$4a`
  ph$132f5[t]  lsr   RELOAD  `lsr #$4a`
  ph$132f6[t]  lsr   RELOAD  `lsr #$c9`
  ph$132f9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$13363`
  ph$132fd[f]  beq   BRANCH  标志←CMP 分支 `beq ph$13363`
  ph$13363[t]  rts   END  `rts $1412`
  ph$132f2[t]  rts   END  `rts $4a4a`
```

### ph$1338f `lda $0448,X` @pair_slot_scan_b38f（INDEX_SLOT；读笔 220／读到 1 12）
标签 GATE_BIT7:bmi

```
  ph$13392      bmi   BRANCH  标志←READ 分支 `bmi ph$13409`
  ph$1339a[f]  lda   RELOAD  `lda $003c,Y`（血统断）
  ph$1339d[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$133ee`
  ph$1339f[f]  lda   RELOAD  `lda $0043,Y`
  ph$133a2[f]  and   RELOAD  `and #$7f`
  ph$133a6[f]  bne   BRANCH  标志←CMP 分支 `bne ph$133ee`
  ph$133a8[f]  lda   RELOAD  `lda $0359,Y`
  ph$133ae[f]  bne   BRANCH  标志←CMP 分支 `bne ph$133ee`
  ph$133f0[t]  lda   RELOAD  `lda $19`
  ph$133f4[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13398`
  ph$133f0[t]  lda   RELOAD  `lda $19`
  ph$133f4[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13398`
  ph$133f6[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$13409`
  ph$1339a[t]  lda   RELOAD  `lda $003c,Y`
  ph$1339d[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$133ee`
  ph$1340a[t]  rts   END  `rts $ff00`
```

### ph$133ab `cmp $035b,X` @pair_slot_scan_b38f（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$133ab      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $035b,X`）
  ph$133ae      bne   BRANCH  标志←READ 分支 `bne ph$133ee`
  ph$133b2[f]  lda   RELOAD  `lda $c1,X`
  ph$133b6[f]  beq   BRANCH  标志←CMP 分支 `beq ph$133c4`
  ph$133bc[f]  beq   BRANCH  标志←CMP 分支 `beq ph$133c4`
  ph$133c2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13409`
  ph$133c8[t]  lda   RELOAD  `lda $00bf,Y`
  ph$133cc[t]  sbc   RELOAD  `sbc #$12`
  ph$133d1[t]  adc   RELOAD  `adc $1c`
  ph$133d4[t]  lda   RELOAD  `lda $b40b,Y`
  ph$133d9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$133ee`
  ph$133c8[t]  lda   RELOAD  `lda $00bf,Y`
  ph$133cc[t]  sbc   RELOAD  `sbc #$12`
  ph$133d1[t]  adc   RELOAD  `adc $1c`
  ph$133d4[t]  lda   RELOAD  `lda $b40b,Y`
  ph$133d9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$133ee`
  ph$133dc[f]  adc   RELOAD  `adc #$1`
  ph$133de[f]  asl   RELOAD  `asl #$a`
  ph$133df[f]  asl   RELOAD  `asl #$a`
  ph$133e0[f]  asl   RELOAD  `asl #$a`
  ph$133e1[f]  asl   RELOAD  `asl #$85`
  ph$133e4[f]  lda   RELOAD  `lda $6a,X`
  ph$133e6[f]  and   RELOAD  `and #$70`
  ph$133ea[f]  bne   BRANCH  标志←CMP 分支 `bne ph$133ee`
  ph$133f0[t]  lda   RELOAD  `lda $19`
  ph$133f4[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13398`
  ph$133f0[t]  lda   RELOAD  `lda $19`
  ph$133f4[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13398`
  ph$133f6[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$13409`
  ph$133fb[f]  lda   RELOAD  `lda $004a,Y`
  ph$133fe[f]  and   RELOAD  `and #$40`
  ph$13400[f]  bne   BRANCH  标志←and 分支 `bne ph$13402`
  ph$1340a[t]  rts   END  `rts $ff00`
  ph$1339a[t]  lda   RELOAD  `lda $003c,Y`
  ph$1339d[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$133ee`
  ph$1339f[f]  lda   RELOAD  `lda $0043,Y`
  ph$133a2[f]  and   RELOAD  `and #$7f`
  ph$133a6[f]  bne   BRANCH  标志←CMP 分支 `bne ph$133ee`
  ph$133f0[t]  lda   RELOAD  `lda $19`
  ph$133f4[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13398`
```

### ph$13438 `cmp $035b,X` @pair_relay_b432（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$13438      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp $035b,X`）
  ph$1343b      bne   BRANCH  标志←READ 分支 `bne ph$1344c`
  ph$1343d[f]  lda   RELOAD  `lda $00ad,Y`
  ph$13443[f]  lda   RELOAD  `lda $00b6,Y`
  ph$13449[f]  jmp   END  `jmp $b478`
```

### ph$1346d `lda ($2f),Y` @pair_relay_alt_b44c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1346f      sta   STORE  RAW 写回 `sta $03a9`
  ph$13473      lda   RELOAD  `lda ($2f),Y`（血统断）
```

### ph$13473 `lda ($2f),Y` @pair_relay_alt_b44c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$13475      sta   STORE  RAW 写回 `sta $03aa`
```

### ph$134a0 `lda $035b,X` @pair_relay_tail_b478（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$134a3      asl   RELOAD  `asl #$a8`（血统断）
  ph$134a5      lda   RELOAD  `lda ($2f),Y`
  ph$134aa      lda   RELOAD  `lda ($2f),Y`
  ph$134b0      lda   RELOAD  `lda $046e,X`
  ph$134b3      beq   BRANCH  标志←LOAD 分支 `beq ph$134b7`
  ph$134b7[f]  lda   RELOAD  `lda ($29),Y`
  ph$134bd[f]  lda   RELOAD  `lda ($29),Y`
  ph$134c3[f]  lda   RELOAD  `lda ($29),Y`
  ph$134c9[f]  lda   RELOAD  `lda ($29),Y`
  ph$134ce[f]  lda   RELOAD  `lda $0422`
  ph$134d3[f]  bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134b7[t]  lda   RELOAD  `lda ($29),Y`
  ph$134bd[t]  lda   RELOAD  `lda ($29),Y`
  ph$134c3[t]  lda   RELOAD  `lda ($29),Y`
  ph$134c9[t]  lda   RELOAD  `lda ($29),Y`
  ph$134ce[t]  lda   RELOAD  `lda $0422`
  ph$134d3[t]  bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
```

### ph$134a5 `lda ($2f),Y` @pair_relay_tail_b478（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$134a7      sta   STORE  RAW 写回 `sta $29`
  ph$134aa      lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$134b0      lda   RELOAD  `lda $046e,X`
  ph$134b3      beq   BRANCH  标志←LOAD 分支 `beq ph$134b7`
  ph$134b7[f]  lda   RELOAD  `lda ($29),Y`
  ph$134bd[f]  lda   RELOAD  `lda ($29),Y`
  ph$134c3[f]  lda   RELOAD  `lda ($29),Y`
  ph$134c9[f]  lda   RELOAD  `lda ($29),Y`
  ph$134ce[f]  lda   RELOAD  `lda $0422`
  ph$134d3[f]  bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134b7[t]  lda   RELOAD  `lda ($29),Y`
  ph$134bd[t]  lda   RELOAD  `lda ($29),Y`
  ph$134c3[t]  lda   RELOAD  `lda ($29),Y`
  ph$134c9[t]  lda   RELOAD  `lda ($29),Y`
  ph$134ce[t]  lda   RELOAD  `lda $0422`
  ph$134d3[t]  bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
```

### ph$134aa `lda ($2f),Y` @pair_relay_tail_b478（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$134ac      sta   STORE  RAW 写回 `sta $2a`
  ph$134b0      lda   RELOAD  `lda $046e,X`（血统断）
  ph$134b3      beq   BRANCH  标志←LOAD 分支 `beq ph$134b7`
  ph$134b7[f]  lda   RELOAD  `lda ($29),Y`
  ph$134bd[f]  lda   RELOAD  `lda ($29),Y`
  ph$134c3[f]  lda   RELOAD  `lda ($29),Y`
  ph$134c9[f]  lda   RELOAD  `lda ($29),Y`
  ph$134ce[f]  lda   RELOAD  `lda $0422`
  ph$134d3[f]  bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134b7[t]  lda   RELOAD  `lda ($29),Y`
  ph$134bd[t]  lda   RELOAD  `lda ($29),Y`
  ph$134c3[t]  lda   RELOAD  `lda ($29),Y`
  ph$134c9[t]  lda   RELOAD  `lda ($29),Y`
  ph$134ce[t]  lda   RELOAD  `lda $0422`
  ph$134d3[t]  bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
```

### ph$134b7 `lda ($29),Y` @pair_relay_tail_b478（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$134b9      sta   STORE  RAW 写回 `sta $0470,X`
  ph$134bd      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$134c3      lda   RELOAD  `lda ($29),Y`
  ph$134c9      lda   RELOAD  `lda ($29),Y`
  ph$134ce      lda   RELOAD  `lda $0422`
  ph$134d3      bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134fb[f]  lda   RELOAD  `lda $0423`
  ph$134fe[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$13505[t]  rts   END  `rts $64bd`
```

### ph$134bd `lda ($29),Y` @pair_relay_tail_b478（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$134bf      sta   STORE  RAW 写回 `sta $0478,X`
  ph$134c3      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$134c9      lda   RELOAD  `lda ($29),Y`
  ph$134ce      lda   RELOAD  `lda $0422`
  ph$134d3      bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134fb[f]  lda   RELOAD  `lda $0423`
  ph$134fe[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$13505[t]  rts   END  `rts $64bd`
```

### ph$134c3 `lda ($29),Y` @pair_relay_tail_b478（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$134c5      sta   STORE  RAW 写回 `sta $0474,X`
  ph$134c9      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$134ce      lda   RELOAD  `lda $0422`
  ph$134d3      bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134fb[f]  lda   RELOAD  `lda $0423`
  ph$134fe[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$13505[t]  rts   END  `rts $64bd`
```

### ph$134c9 `lda ($29),Y` @pair_relay_tail_b478（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$134cb      sta   STORE  RAW 写回 `sta $0476,X`
  ph$134ce      lda   RELOAD  `lda $0422`（血统断）
  ph$134d3      bne   BRANCH  标志←CMP 分支 `bne ph$134ed`
  ph$134d5[f]  lda   RELOAD  `lda $d1`
  ph$134d9[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$134ed`
  ph$134db[f]  lda   RELOAD  `lda $0474,X`
  ph$134df[f]  sbc   RELOAD  `sbc $00f5`
  ph$134e5[f]  lda   RELOAD  `lda $0476,X`
  ph$134e8[f]  sbc   RELOAD  `sbc #$0`
  ph$134ed[f]  lda   RELOAD  `lda $0422`
  ph$134f2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$134ed[t]  lda   RELOAD  `lda $0422`
  ph$134f2[t]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134f4[f]  lda   RELOAD  `lda $035b,X`
  ph$134f9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134fb[f]  lda   RELOAD  `lda $0423`
  ph$134fe[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$13505`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$13505[t]  rts   END  `rts $64bd`
```

### ph$134f4 `lda $035b,X` @pair_relay_tail_b478（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1

```
  ph$134f7      cmp   CMP  RAW 比对 #$1
  ph$134f9      bne   BRANCH  标志←CMP 分支 `bne ph$13505`
  ph$134fb[f]  lda   RELOAD  `lda $0423`（血统断）
  ph$134fe[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$13505`
  ph$13500[f]  lda   RELOAD  `lda #$7`
  ph$13505[f]  rts   END  `rts $64bd`
  ph$13505[t]  rts   END  `rts $64bd`
  ph$13505[t]  rts   END  `rts $64bd`
```

### ph$1356a `lda $0448,X` @pair_measure_setup_b54a（INDEX_SLOT；读笔 211／读到 1 12）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$2 + LOW7_AS_INDEX:$b64d

```
  ph$1356d      bpl   BRANCH  标志←READ 分支 `bpl ph$13587`
  ph$1356f[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$13571[f]  cmp   CMP  LOW7 比对 #$2
  ph$13573[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13582`
  ph$13575[f]  lda   RELOAD  `lda #$4`（血统断）
  ph$1357a[f]  lda   RELOAD  `lda #$1`
  ph$1357f[f]  jmp   END  `jmp $b636`
  ph$13582[t]  tay   CARRY  Y←LOW7
  ph$13583[t]  lda   TABLE_INDEX  Y←LOW7 索引 表@$b64d（`lda $b64d,Y`）
  ph$13583[t]  lda   RELOAD  `lda $b64d,Y`（血统断）
  ph$13587[t]  lda   RELOAD  `lda $04a5`
  ph$1358a[t]  and   RELOAD  `and #$7`
  ph$1358e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13597`
  ph$13590[f]  lda   RELOAD  `lda #$1`
  ph$13595[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1359c`
  ph$13597[t]  lda   RELOAD  `lda #$2`
  ph$1359c[t]  lda   RELOAD  `lda #$0`
  ph$135a0[t]  lda   RELOAD  `lda $0448,X`
  ph$135a3[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135ad`
  ph$13587[t]  lda   RELOAD  `lda $04a5`（血统断）
  ph$1358a[t]  and   RELOAD  `and #$7`
  ph$1358e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13597`
  ph$13590[f]  lda   RELOAD  `lda #$1`
  ph$13595[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1359c`
  ph$13597[f]  lda   RELOAD  `lda #$2`
  ph$1359c[f]  lda   RELOAD  `lda #$0`
  ph$135a0[f]  lda   RELOAD  `lda $0448,X`
  ph$135a3[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135ad`
  ph$1359c[t]  lda   RELOAD  `lda #$0`
  ph$135a0[t]  lda   RELOAD  `lda $0448,X`
  ph$135a3[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135ad`
  ph$13597[t]  lda   RELOAD  `lda #$2`
  ph$1359c[t]  lda   RELOAD  `lda #$0`
  ph$135a0[t]  lda   RELOAD  `lda $0448,X`
  ph$135a3[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135ad`
  ph$135a5[f]  and   RELOAD  `and #$7f`
  ph$135a8[f]  lda   RELOAD  `lda $b8eb,Y`
  ph$135ad[f]  lda   RELOAD  `lda $c1,X`
  ph$135af[f]  asl   RELOAD  `asl #$a8`
  ph$135b1[f]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[f]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[f]  lda   RELOAD  `lda $29`
  ph$135be[f]  adc   RELOAD  `adc $2b`
  ph$135c2[f]  lda   RELOAD  `lda #$0`
  ph$135c4[f]  adc   RELOAD  `adc $2c`
  ph$135cb[f]  lda   RELOAD  `lda $65,X`
  ph$135cd[f]  and   RELOAD  `and #$80`
  ph$135d1[f]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[f]  and   RELOAD  `and #$80`
  ph$135d6[f]  eor   RELOAD  `eor $19`
  ph$135d8[f]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$135ad[t]  lda   RELOAD  `lda $c1,X`
  ph$135af[t]  asl   RELOAD  `asl #$a8`
  ph$135b1[t]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[t]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[t]  lda   RELOAD  `lda $29`
  ph$135be[t]  adc   RELOAD  `adc $2b`
  ph$135c2[t]  lda   RELOAD  `lda #$0`
  ph$135c4[t]  adc   RELOAD  `adc $2c`
  ph$135cb[t]  lda   RELOAD  `lda $65,X`
  ph$135cd[t]  and   RELOAD  `and #$80`
  ph$135d1[t]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[t]  and   RELOAD  `and #$80`
  ph$135d6[t]  eor   RELOAD  `eor $19`
  ph$135d8[t]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
```

### ph$1358c `cmp ($29),Y` @pair_measure_setup_b54a（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$1358c      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp ($29),Y`）
  ph$1358e      bcc   BRANCH  标志←READ 分支 `bcc ph$13597`
  ph$13590[f]  lda   RELOAD  `lda #$1`
  ph$13595[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1359c`
  ph$13597[f]  lda   RELOAD  `lda #$2`
  ph$1359c[f]  lda   RELOAD  `lda #$0`
  ph$135a0[f]  lda   RELOAD  `lda $0448,X`
  ph$135a3[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135ad`
  ph$135a5[f]  and   RELOAD  `and #$7f`
  ph$135a8[f]  lda   RELOAD  `lda $b8eb,Y`
  ph$135ad[f]  lda   RELOAD  `lda $c1,X`
  ph$135af[f]  asl   RELOAD  `asl #$a8`
  ph$135b1[f]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[f]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[f]  lda   RELOAD  `lda $29`
  ph$135be[f]  adc   RELOAD  `adc $2b`
  ph$135c2[f]  lda   RELOAD  `lda #$0`
  ph$135c4[f]  adc   RELOAD  `adc $2c`
  ph$135cb[f]  lda   RELOAD  `lda $65,X`
  ph$135cd[f]  and   RELOAD  `and #$80`
  ph$135d1[f]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[f]  and   RELOAD  `and #$80`
  ph$135d6[f]  eor   RELOAD  `eor $19`
  ph$135d8[f]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$135ad[t]  lda   RELOAD  `lda $c1,X`
  ph$135af[t]  asl   RELOAD  `asl #$a8`
  ph$135b1[t]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[t]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[t]  lda   RELOAD  `lda $29`
  ph$135be[t]  adc   RELOAD  `adc $2b`
  ph$135c2[t]  lda   RELOAD  `lda #$0`
  ph$135c4[t]  adc   RELOAD  `adc $2c`
  ph$135cb[t]  lda   RELOAD  `lda $65,X`
  ph$135cd[t]  and   RELOAD  `and #$80`
  ph$135d1[t]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[t]  and   RELOAD  `and #$80`
  ph$135d6[t]  eor   RELOAD  `eor $19`
  ph$135d8[t]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$1359c[t]  lda   RELOAD  `lda #$0`
  ph$135a0[t]  lda   RELOAD  `lda $0448,X`
  ph$135a3[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135ad`
  ph$135a5[f]  and   RELOAD  `and #$7f`
  ph$135a8[f]  lda   RELOAD  `lda $b8eb,Y`
  ph$135ad[f]  lda   RELOAD  `lda $c1,X`
  ph$135af[f]  asl   RELOAD  `asl #$a8`
  ph$135b1[f]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[f]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[f]  lda   RELOAD  `lda $29`
  ph$135be[f]  adc   RELOAD  `adc $2b`
  ph$135c2[f]  lda   RELOAD  `lda #$0`
  ph$135c4[f]  adc   RELOAD  `adc $2c`
  ph$135cb[f]  lda   RELOAD  `lda $65,X`
  ph$135cd[f]  and   RELOAD  `and #$80`
  ph$135d1[f]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[f]  and   RELOAD  `and #$80`
  ph$135d6[f]  eor   RELOAD  `eor $19`
  ph$135d8[f]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$135ad[t]  lda   RELOAD  `lda $c1,X`
  ph$135af[t]  asl   RELOAD  `asl #$a8`
  ph$135b1[t]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[t]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[t]  lda   RELOAD  `lda $29`
  ph$135be[t]  adc   RELOAD  `adc $2b`
  ph$135c2[t]  lda   RELOAD  `lda #$0`
  ph$135c4[t]  adc   RELOAD  `adc $2c`
  ph$135cb[t]  lda   RELOAD  `lda $65,X`
  ph$135cd[t]  and   RELOAD  `and #$80`
  ph$135d1[t]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[t]  and   RELOAD  `and #$80`
  ph$135d6[t]  eor   RELOAD  `eor $19`
  ph$135d8[t]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$13597[t]  lda   RELOAD  `lda #$2`
  ph$1359c[t]  lda   RELOAD  `lda #$0`
  ph$135a0[t]  lda   RELOAD  `lda $0448,X`
  ph$135a3[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135ad`
  ph$135a5[f]  and   RELOAD  `and #$7f`
  ph$135a8[f]  lda   RELOAD  `lda $b8eb,Y`
  ph$135ad[f]  lda   RELOAD  `lda $c1,X`
  ph$135af[f]  asl   RELOAD  `asl #$a8`
  ph$135b1[f]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[f]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[f]  lda   RELOAD  `lda $29`
  ph$135be[f]  adc   RELOAD  `adc $2b`
  ph$135c2[f]  lda   RELOAD  `lda #$0`
  ph$135c4[f]  adc   RELOAD  `adc $2c`
  ph$135cb[f]  lda   RELOAD  `lda $65,X`
  ph$135cd[f]  and   RELOAD  `and #$80`
  ph$135d1[f]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[f]  and   RELOAD  `and #$80`
  ph$135d6[f]  eor   RELOAD  `eor $19`
  ph$135d8[f]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$135da[f]  lda   RELOAD  `lda #$10`
  ph$135dc[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$135f6`
  ph$135de[t]  lda   RELOAD  `lda $0043,Y`
  ph$135e1[t]  and   RELOAD  `and #$7f`
  ph$135e5[t]  bne   BRANCH  标志←CMP 分支 `bne ph$135eb`
  ph$135ad[t]  lda   RELOAD  `lda $c1,X`
  ph$135af[t]  asl   RELOAD  `asl #$a8`
  ph$135b1[t]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[t]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[t]  lda   RELOAD  `lda $29`
  ph$135be[t]  adc   RELOAD  `adc $2b`
  ph$135c2[t]  lda   RELOAD  `lda #$0`
  ph$135c4[t]  adc   RELOAD  `adc $2c`
  ph$135cb[t]  lda   RELOAD  `lda $65,X`
  ph$135cd[t]  and   RELOAD  `and #$80`
  ph$135d1[t]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[t]  and   RELOAD  `and #$80`
  ph$135d6[t]  eor   RELOAD  `eor $19`
  ph$135d8[t]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$135da[f]  lda   RELOAD  `lda #$10`
  ph$135dc[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$135f6`
  ph$135de[t]  lda   RELOAD  `lda $0043,Y`
  ph$135e1[t]  and   RELOAD  `and #$7f`
  ph$135e5[t]  bne   BRANCH  标志←CMP 分支 `bne ph$135eb`
```

### ph$135a0 `lda $0448,X` @pair_measure_setup_b54a（INDEX_SLOT；读笔 220／读到 1 12）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_AS_INDEX:$b8eb

```
  ph$135a3      bpl   BRANCH  标志←READ 分支 `bpl ph$135ad`
  ph$135a5[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$135a7[f]  tay   CARRY  Y←LOW7
  ph$135a8[f]  lda   TABLE_INDEX  Y←LOW7 索引 表@$b8eb（`lda $b8eb,Y`）
  ph$135a8[f]  lda   RELOAD  `lda $b8eb,Y`（血统断）
  ph$135ad[f]  lda   RELOAD  `lda $c1,X`
  ph$135af[f]  asl   RELOAD  `asl #$a8`
  ph$135b1[f]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[f]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[f]  lda   RELOAD  `lda $29`
  ph$135be[f]  adc   RELOAD  `adc $2b`
  ph$135c2[f]  lda   RELOAD  `lda #$0`
  ph$135c4[f]  adc   RELOAD  `adc $2c`
  ph$135cb[f]  lda   RELOAD  `lda $65,X`
  ph$135cd[f]  and   RELOAD  `and #$80`
  ph$135d1[f]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[f]  and   RELOAD  `and #$80`
  ph$135d6[f]  eor   RELOAD  `eor $19`
  ph$135d8[f]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$135da[f]  lda   RELOAD  `lda #$10`
  ph$135dc[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$135f6`
  ph$135de[f]  lda   RELOAD  `lda $0043,Y`
  ph$135e1[f]  and   RELOAD  `and #$7f`
  ph$135e5[f]  bne   BRANCH  标志←CMP 分支 `bne ph$135eb`
  ph$135f8[t]  lda   RELOAD  `lda $c1,X`
  ph$135fc[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13607`
  ph$135de[t]  lda   RELOAD  `lda $0043,Y`
  ph$135e1[t]  and   RELOAD  `and #$7f`
  ph$135e5[t]  bne   BRANCH  标志←CMP 分支 `bne ph$135eb`
  ph$135e7[f]  lda   RELOAD  `lda #$30`
  ph$135e9[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$135f6`
  ph$135eb[t]  lda   RELOAD  `lda $004a,Y`
  ph$135ee[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135f4`
  ph$135ad[t]  lda   RELOAD  `lda $c1,X`（血统断）
  ph$135af[t]  asl   RELOAD  `asl #$a8`
  ph$135b1[t]  lda   RELOAD  `lda $b998,Y`
  ph$135b6[t]  lda   RELOAD  `lda $b999,Y`
  ph$135bb[t]  lda   RELOAD  `lda $29`
  ph$135be[t]  adc   RELOAD  `adc $2b`
  ph$135c2[t]  lda   RELOAD  `lda #$0`
  ph$135c4[t]  adc   RELOAD  `adc $2c`
  ph$135cb[t]  lda   RELOAD  `lda $65,X`
  ph$135cd[t]  and   RELOAD  `and #$80`
  ph$135d1[t]  lda   RELOAD  `lda $0063,Y`
  ph$135d4[t]  and   RELOAD  `and #$80`
  ph$135d6[t]  eor   RELOAD  `eor $19`
  ph$135d8[t]  bne   BRANCH  标志←eor 分支 `bne ph$135de`
  ph$135da[f]  lda   RELOAD  `lda #$10`
  ph$135dc[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$135f6`
  ph$135de[f]  lda   RELOAD  `lda $0043,Y`
  ph$135e1[f]  and   RELOAD  `and #$7f`
  ph$135e5[f]  bne   BRANCH  标志←CMP 分支 `bne ph$135eb`
  ph$135f8[t]  lda   RELOAD  `lda $c1,X`
  ph$135fc[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13607`
  ph$135de[t]  lda   RELOAD  `lda $0043,Y`
  ph$135e1[t]  and   RELOAD  `and #$7f`
  ph$135e5[t]  bne   BRANCH  标志←CMP 分支 `bne ph$135eb`
  ph$135e7[f]  lda   RELOAD  `lda #$30`
  ph$135e9[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$135f6`
  ph$135eb[t]  lda   RELOAD  `lda $004a,Y`
  ph$135ee[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$135f4`
```

### ph$1362e `lda ($29),Y` @pair_measure_setup_b54a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$13630      sta   STORE  RAW 写回 `sta $046a,X`
  ph$13633      jsr   OPACITY_CALL  `jsr $b653`（血统带进 callee）
```

### ph$13647 `lda ($29),Y` @pair_measure_setup_b54a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$13649      sta   STORE  RAW 写回 `sta $047c,X`
  ph$1364c      rts   END  `rts $0201`
```

### ph$13678 `lda $035b,X` @class_adjust_sub_b653（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$1367b      beq   BRANCH  标志←READ 分支 `beq ph$13696`
  ph$1367d[f]  lda   RELOAD  `lda $046a,X`（血统断）
  ph$13682[f]  beq   BRANCH  标志←CMP 分支 `beq ph$13691`
  ph$13684[f]  rts   END  `rts $6abd`
  ph$13691[t]  lda   RELOAD  `lda #$0`
  ph$13696[t]  rts   END  `rts $4cb5`
  ph$13696[t]  rts   END  `rts $4cb5`
```

### ph$1368c `lda $044c,X` @class_adjust_sub_b653（INDEX_SLOT；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$1368f      bmi   BRANCH  标志←READ 分支 `bmi ph$13696`
  ph$13691[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$13696[f]  rts   END  `rts $4cb5`
  ph$13696[t]  rts   END  `rts $4cb5`
```

### ph$13745 `lda $0448,X` @engage_state_net_b716（INDEX_SLOT；读笔 1727／读到 1 108）
标签 GATE_BIT7:bpl + FULLBYTE_CMP:#$84

```
  ph$13748      bpl   BRANCH  标志←READ 分支 `bpl ph$1374e`
  ph$1374a[f]  cmp   CMP  RAW 比对 #$84
  ph$1374c[f]  beq   BRANCH  标志←CMP 分支 `beq ph$13741`
  ph$1374e[f]  lda   RELOAD  `lda $04a5`（血统断）
  ph$13751[f]  and   RELOAD  `and #$7`
  ph$13754[f]  lda   RELOAD  `lda $b830,Y`
  ph$13759[f]  lda   RELOAD  `lda #$30`
  ph$1375d[f]  lda   RELOAD  `lda $6c,X`
  ph$1375f[f]  and   RELOAD  `and #$7f`
  ph$13763[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1376a`
  ph$13765[f]  lda   RELOAD  `lda $047c,X`
  ph$1376a[f]  lda   RELOAD  `lda $0458,X`
  ph$1376f[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13724`
  ph$1376a[t]  lda   RELOAD  `lda $0458,X`
  ph$1376f[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13724`
  ph$13741[t]  lda   RELOAD  `lda #$2`（血统断）
  ph$13743[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$13757`
  ph$13745[f]  lda   RELOAD  `lda $0448,X`
  ph$13748[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1374e`
  ph$13759[t]  lda   RELOAD  `lda #$30`
  ph$1375d[t]  lda   RELOAD  `lda $6c,X`
  ph$1375f[t]  and   RELOAD  `and #$7f`
  ph$13763[t]  bne   BRANCH  标志←CMP 分支 `bne ph$1376a`
  ph$1374e[t]  lda   RELOAD  `lda $04a5`（血统断）
  ph$13751[t]  and   RELOAD  `and #$7`
  ph$13754[t]  lda   RELOAD  `lda $b830,Y`
  ph$13759[t]  lda   RELOAD  `lda #$30`
  ph$1375d[t]  lda   RELOAD  `lda $6c,X`
  ph$1375f[t]  and   RELOAD  `and #$7f`
  ph$13763[t]  bne   BRANCH  标志←CMP 分支 `bne ph$1376a`
  ph$13765[f]  lda   RELOAD  `lda $047c,X`
  ph$1376a[f]  lda   RELOAD  `lda $0458,X`
  ph$1376f[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13724`
  ph$13771[f]  lda   RELOAD  `lda $19`
  ph$13775[f]  beq   BRANCH  标志←CMP 分支 `beq ph$13785`
  ph$13724[t]  jmp   END  `jmp $b82e`
  ph$1376a[t]  lda   RELOAD  `lda $0458,X`
  ph$1376f[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13724`
  ph$13771[f]  lda   RELOAD  `lda $19`
  ph$13775[f]  beq   BRANCH  标志←CMP 分支 `beq ph$13785`
  ph$13724[t]  jmp   END  `jmp $b82e`
```

### ph$137d3 `lda $0373,X` @engage_state_net_b716（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$137d6      bmi   BRANCH  标志←READ 分支 `bmi ph$137f0`
  ph$137d8[f]  lda   RELOAD  `lda #$2c`（血统断）
  ph$137dc[f]  lda   RELOAD  `lda $6c,X`
  ph$137de[f]  and   RELOAD  `and #$7f`
  ph$137e2[f]  bne   BRANCH  标志←CMP 分支 `bne ph$137e9`
  ph$137e4[f]  lda   RELOAD  `lda $047c,X`
  ph$137e9[f]  lda   RELOAD  `lda $0458,X`
  ph$137ee[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1382c`
  ph$137f0[f]  lda   RELOAD  `lda $4c,X`
  ph$137f2[f]  ora   RELOAD  `ora #$1`
  ph$137f6[f]  bne   BRANCH  标志←ora 分支 `bne ph$13825`
  ph$1382d[t]  rts   END  `rts $6018`
  ph$137e9[t]  lda   RELOAD  `lda $0458,X`
  ph$137ee[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1382c`
  ph$137f0[f]  lda   RELOAD  `lda $4c,X`
  ph$137f2[f]  ora   RELOAD  `ora #$1`
  ph$137f6[f]  bne   BRANCH  标志←ora 分支 `bne ph$13825`
  ph$1382d[t]  rts   END  `rts $6018`
  ph$137f0[t]  lda   RELOAD  `lda $4c,X`（血统断）
  ph$137f2[t]  ora   RELOAD  `ora #$1`
  ph$137f6[t]  bne   BRANCH  标志←ora 分支 `bne ph$13825`
  ph$137f8[f]  lda   RELOAD  `lda $0373,X`
  ph$137fb[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$13825`
  ph$137fd[f]  lda   RELOAD  `lda #$20`
  ph$13801[f]  lda   RELOAD  `lda $6c,X`
  ph$13803[f]  and   RELOAD  `and #$7f`
  ph$13807[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1380e`
  ph$13825[t]  lda   RELOAD  `lda #$0`
  ph$1382a[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1382e`
  ph$13825[t]  lda   RELOAD  `lda #$0`
  ph$1382a[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1382e`
  ph$1382d[f]  rts   END  `rts $6018`
  ph$1382f[t]  rts   END  `rts $0d0d`
```

### ph$137f8 `lda $0373,X` @engage_state_net_b716（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$137fb      bmi   BRANCH  标志←READ 分支 `bmi ph$13825`
  ph$137fd[f]  lda   RELOAD  `lda #$20`（血统断）
  ph$13801[f]  lda   RELOAD  `lda $6c,X`
  ph$13803[f]  and   RELOAD  `and #$7f`
  ph$13807[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1380e`
  ph$13809[f]  lda   RELOAD  `lda $047c,X`
  ph$1380e[f]  lda   RELOAD  `lda $0311,X`
  ph$13811[f]  and   RELOAD  `and #$10`
  ph$13813[f]  beq   BRANCH  标志←and 分支 `beq ph$1381e`
  ph$13815[f]  lda   RELOAD  `lda $045a,X`
  ph$1381a[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1381e`
  ph$1381e[t]  lda   RELOAD  `lda $0458,X`
  ph$13823[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1382c`
  ph$1380e[t]  lda   RELOAD  `lda $0311,X`
  ph$13811[t]  and   RELOAD  `and #$10`
  ph$13813[t]  beq   BRANCH  标志←and 分支 `beq ph$1381e`
  ph$13815[f]  lda   RELOAD  `lda $045a,X`
  ph$1381a[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1381e`
  ph$1381e[t]  lda   RELOAD  `lda $0458,X`
  ph$13823[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1382c`
  ph$13825[t]  lda   RELOAD  `lda #$0`（血统断）
  ph$1382a[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1382e`
  ph$1382d[f]  rts   END  `rts $6018`
  ph$1382f[t]  rts   END  `rts $0d0d`
```

### ph$13885 `lda $0373,X` @timer_pair_gate_b83c（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$13888      bmi   BRANCH  标志←READ 分支 `bmi ph$13894`
  ph$1388d[f]  lda   RELOAD  `lda $0468,X`（血统断）
  ph$13892[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$138b1`
  ph$13894[f]  lda   RELOAD  `lda $0460,X`
  ph$13897[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$138a1`
  ph$13899[f]  lda   RELOAD  `lda $4c,X`
  ph$1389b[f]  ora   RELOAD  `ora #$1`
  ph$1389f[f]  bne   BRANCH  标志←ora 分支 `bne ph$138a5`
  ph$138a1[t]  lda   RELOAD  `lda #$1`
  ph$138a5[t]  lda   RELOAD  `lda #$0`
  ph$138af[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$138b3`
  ph$138b2[t]  rts   END  `rts $6018`
  ph$13894[t]  lda   RELOAD  `lda $0460,X`（血统断）
  ph$13897[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$138a1`
  ph$13899[f]  lda   RELOAD  `lda $4c,X`
  ph$1389b[f]  ora   RELOAD  `ora #$1`
  ph$1389f[f]  bne   BRANCH  标志←ora 分支 `bne ph$138a5`
  ph$138a1[f]  lda   RELOAD  `lda #$1`
  ph$138a5[f]  lda   RELOAD  `lda #$0`
  ph$138af[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$138b3`
  ph$138a5[t]  lda   RELOAD  `lda #$0`
  ph$138af[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$138b3`
  ph$138a1[t]  lda   RELOAD  `lda #$1`
  ph$138a5[t]  lda   RELOAD  `lda #$0`
  ph$138af[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$138b3`
  ph$138b2[f]  rts   END  `rts $6018`
  ph$138b4[t]  rts   END  `rts $b8d9`
```

### ph$13f30 `lda $035b,X` @prop_anchor_setup_bec7（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$13f33      bne   BRANCH  标志←READ 分支 `bne ph$13f43`
  ph$13f35[f]  lda   RELOAD  `lda $d1`（血统断）
  ph$13f39[f]  bne   BRANCH  标志←CMP 分支 `bne ph$13f73`
  ph$13f3b[f]  lda   RELOAD  `lda $d0`
  ph$13f3f[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$13f43`
  ph$13f41[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$13f73`
  ph$13f43[t]  lda   RELOAD  `lda $0422`
  ph$13f46[t]  asl   RELOAD  `asl #$a8`
  ph$13f48[t]  lda   RELOAD  `lda $bfb5,Y`
  ph$13f4d[t]  lda   RELOAD  `lda $bfb6,Y`
  ph$13f52[t]  lda   RELOAD  `lda $035b,X`
  ph$13f55[t]  asl   RELOAD  `asl #$a8`
  ph$13f57[t]  lda   RELOAD  `lda ($29),Y`
  ph$13f5c[t]  lda   RELOAD  `lda ($29),Y`
  ph$13f60[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$13f73`
  ph$13f73[t]  txa   RELOAD  `txa $10d0`
  ph$13f74[t]  bne   BRANCH  标志←txa 分支 `bne ph$13f86`
  ph$13f76[f]  lda   RELOAD  `lda $d0`
  ph$13f79[f]  adc   RELOAD  `adc $2b`
  ph$13f7d[f]  lda   RELOAD  `lda $d1`
  ph$13f7f[f]  adc   RELOAD  `adc #$1`
  ph$13f83[f]  jmp   END  `jmp $bf93`
  ph$13f86[t]  lda   RELOAD  `lda $d0`
  ph$13f89[t]  sbc   RELOAD  `sbc $2b`
  ph$13f8d[t]  lda   RELOAD  `lda $d1`
  ph$13f8f[t]  sbc   RELOAD  `sbc #$0`
  ph$13f93[t]  txa   RELOAD  `txa $1848`
  ph$13f96[t]  adc   RELOAD  `adc #$2`
  ph$13f99[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$13f43[t]  lda   RELOAD  `lda $0422`（血统断）
  ph$13f46[t]  asl   RELOAD  `asl #$a8`
  ph$13f48[t]  lda   RELOAD  `lda $bfb5,Y`
  ph$13f4d[t]  lda   RELOAD  `lda $bfb6,Y`
  ph$13f52[t]  lda   RELOAD  `lda $035b,X`
  ph$13f55[t]  asl   RELOAD  `asl #$a8`
  ph$13f57[t]  lda   RELOAD  `lda ($29),Y`
  ph$13f5c[t]  lda   RELOAD  `lda ($29),Y`
  ph$13f60[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$13f73`
  ph$13f62[f]  lda   RELOAD  `lda $2d`
  ph$13f65[f]  sbc   RELOAD  `sbc $d0`
  ph$13f69[f]  lda   RELOAD  `lda $2e`
  ph$13f6b[f]  sbc   RELOAD  `sbc $d1`
  ph$13f6f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$13f76`
  ph$13f71[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$13f86`
  ph$13f76[t]  lda   RELOAD  `lda $d0`
  ph$13f79[t]  adc   RELOAD  `adc $2b`
  ph$13f7d[t]  lda   RELOAD  `lda $d1`
  ph$13f7f[t]  adc   RELOAD  `adc #$1`
  ph$13f83[t]  jmp   END  `jmp $bf93`
  ph$13f73[t]  txa   RELOAD  `txa $10d0`
  ph$13f74[t]  bne   BRANCH  标志←txa 分支 `bne ph$13f86`
  ph$13f76[f]  lda   RELOAD  `lda $d0`
  ph$13f79[f]  adc   RELOAD  `adc $2b`
  ph$13f7d[f]  lda   RELOAD  `lda $d1`
  ph$13f7f[f]  adc   RELOAD  `adc #$1`
  ph$13f83[f]  jmp   END  `jmp $bf93`
  ph$13f86[t]  lda   RELOAD  `lda $d0`
  ph$13f89[t]  sbc   RELOAD  `sbc $2b`
  ph$13f8d[t]  lda   RELOAD  `lda $d1`
  ph$13f8f[t]  sbc   RELOAD  `sbc #$0`
  ph$13f93[t]  txa   RELOAD  `txa $1848`
  ph$13f96[t]  adc   RELOAD  `adc #$2`
  ph$13f99[t]  jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$13f52 `lda $035b,X` @prop_anchor_setup_bec7（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$13f55      asl   RELOAD  `asl #$a8`（血统断）
  ph$13f57      lda   RELOAD  `lda ($29),Y`
  ph$13f5c      lda   RELOAD  `lda ($29),Y`
  ph$13f60      bmi   BRANCH  标志←LOAD 分支 `bmi ph$13f73`
  ph$13f62[f]  lda   RELOAD  `lda $2d`
  ph$13f65[f]  sbc   RELOAD  `sbc $d0`
  ph$13f69[f]  lda   RELOAD  `lda $2e`
  ph$13f6b[f]  sbc   RELOAD  `sbc $d1`
  ph$13f6f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$13f76`
  ph$13f71[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$13f86`
  ph$13f73[f]  txa   RELOAD  `txa $10d0`
  ph$13f74[f]  bne   BRANCH  标志←txa 分支 `bne ph$13f86`
  ph$13f86[t]  lda   RELOAD  `lda $d0`
  ph$13f89[t]  sbc   RELOAD  `sbc $2b`
  ph$13f8d[t]  lda   RELOAD  `lda $d1`
  ph$13f8f[t]  sbc   RELOAD  `sbc #$0`
  ph$13f93[t]  txa   RELOAD  `txa $1848`
  ph$13f96[t]  adc   RELOAD  `adc #$2`
  ph$13f99[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$13f76[t]  lda   RELOAD  `lda $d0`
  ph$13f79[t]  adc   RELOAD  `adc $2b`
  ph$13f7d[t]  lda   RELOAD  `lda $d1`
  ph$13f7f[t]  adc   RELOAD  `adc #$1`
  ph$13f83[t]  jmp   END  `jmp $bf93`
  ph$13f73[t]  txa   RELOAD  `txa $10d0`
  ph$13f74[t]  bne   BRANCH  标志←txa 分支 `bne ph$13f86`
  ph$13f76[f]  lda   RELOAD  `lda $d0`
  ph$13f79[f]  adc   RELOAD  `adc $2b`
  ph$13f7d[f]  lda   RELOAD  `lda $d1`
  ph$13f7f[f]  adc   RELOAD  `adc #$1`
  ph$13f83[f]  jmp   END  `jmp $bf93`
  ph$13f86[t]  lda   RELOAD  `lda $d0`
  ph$13f89[t]  sbc   RELOAD  `sbc $2b`
  ph$13f8d[t]  lda   RELOAD  `lda $d1`
  ph$13f8f[t]  sbc   RELOAD  `sbc #$0`
  ph$13f93[t]  txa   RELOAD  `txa $1848`
  ph$13f96[t]  adc   RELOAD  `adc #$2`
  ph$13f99[t]  jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$13f57 `lda ($29),Y` @prop_anchor_setup_bec7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$13f59      sta   STORE  RAW 写回 `sta $2d`
  ph$13f5c      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$13f60      bmi   BRANCH  标志←LOAD 分支 `bmi ph$13f73`
  ph$13f62[f]  lda   RELOAD  `lda $2d`
  ph$13f65[f]  sbc   RELOAD  `sbc $d0`
  ph$13f69[f]  lda   RELOAD  `lda $2e`
  ph$13f6b[f]  sbc   RELOAD  `sbc $d1`
  ph$13f6f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$13f76`
  ph$13f71[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$13f86`
  ph$13f73[f]  txa   RELOAD  `txa $10d0`
  ph$13f74[f]  bne   BRANCH  标志←txa 分支 `bne ph$13f86`
  ph$13f86[t]  lda   RELOAD  `lda $d0`
  ph$13f89[t]  sbc   RELOAD  `sbc $2b`
  ph$13f8d[t]  lda   RELOAD  `lda $d1`
  ph$13f8f[t]  sbc   RELOAD  `sbc #$0`
  ph$13f93[t]  txa   RELOAD  `txa $1848`
  ph$13f96[t]  adc   RELOAD  `adc #$2`
  ph$13f99[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$13f76[t]  lda   RELOAD  `lda $d0`
  ph$13f79[t]  adc   RELOAD  `adc $2b`
  ph$13f7d[t]  lda   RELOAD  `lda $d1`
  ph$13f7f[t]  adc   RELOAD  `adc #$1`
  ph$13f83[t]  jmp   END  `jmp $bf93`
  ph$13f73[t]  txa   RELOAD  `txa $10d0`
  ph$13f74[t]  bne   BRANCH  标志←txa 分支 `bne ph$13f86`
  ph$13f76[f]  lda   RELOAD  `lda $d0`
  ph$13f79[f]  adc   RELOAD  `adc $2b`
  ph$13f7d[f]  lda   RELOAD  `lda $d1`
  ph$13f7f[f]  adc   RELOAD  `adc #$1`
  ph$13f83[f]  jmp   END  `jmp $bf93`
  ph$13f86[t]  lda   RELOAD  `lda $d0`
  ph$13f89[t]  sbc   RELOAD  `sbc $2b`
  ph$13f8d[t]  lda   RELOAD  `lda $d1`
  ph$13f8f[t]  sbc   RELOAD  `sbc #$0`
  ph$13f93[t]  txa   RELOAD  `txa $1848`
  ph$13f96[t]  adc   RELOAD  `adc #$2`
  ph$13f99[t]  jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$13f5c `lda ($29),Y` @prop_anchor_setup_bec7（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi + STORE_OUT

```
  ph$13f5e      sta   STORE  RAW 写回 `sta $2e`
  ph$13f60      bmi   BRANCH  标志←READ 分支 `bmi ph$13f73`
  ph$13f62[f]  lda   RELOAD  `lda $2d`（血统断）
  ph$13f65[f]  sbc   RELOAD  `sbc $d0`
  ph$13f69[f]  lda   RELOAD  `lda $2e`
  ph$13f6b[f]  sbc   RELOAD  `sbc $d1`
  ph$13f6f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$13f76`
  ph$13f71[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$13f86`
  ph$13f73[f]  txa   RELOAD  `txa $10d0`
  ph$13f74[f]  bne   BRANCH  标志←txa 分支 `bne ph$13f86`
  ph$13f86[t]  lda   RELOAD  `lda $d0`
  ph$13f89[t]  sbc   RELOAD  `sbc $2b`
  ph$13f8d[t]  lda   RELOAD  `lda $d1`
  ph$13f8f[t]  sbc   RELOAD  `sbc #$0`
  ph$13f93[t]  txa   RELOAD  `txa $1848`
  ph$13f96[t]  adc   RELOAD  `adc #$2`
  ph$13f99[t]  jsr   OPACITY_CALL  `jsr $85d3`
  ph$13f76[t]  lda   RELOAD  `lda $d0`
  ph$13f79[t]  adc   RELOAD  `adc $2b`
  ph$13f7d[t]  lda   RELOAD  `lda $d1`
  ph$13f7f[t]  adc   RELOAD  `adc #$1`
  ph$13f83[t]  jmp   END  `jmp $bf93`
  ph$13f73[t]  txa   RELOAD  `txa $10d0`（血统断）
  ph$13f74[t]  bne   BRANCH  标志←txa 分支 `bne ph$13f86`
  ph$13f76[f]  lda   RELOAD  `lda $d0`
  ph$13f79[f]  adc   RELOAD  `adc $2b`
  ph$13f7d[f]  lda   RELOAD  `lda $d1`
  ph$13f7f[f]  adc   RELOAD  `adc #$1`
  ph$13f83[f]  jmp   END  `jmp $bf93`
  ph$13f86[t]  lda   RELOAD  `lda $d0`
  ph$13f89[t]  sbc   RELOAD  `sbc $2b`
  ph$13f8d[t]  lda   RELOAD  `lda $d1`
  ph$13f8f[t]  sbc   RELOAD  `sbc #$0`
  ph$13f93[t]  txa   RELOAD  `txa $1848`
  ph$13f96[t]  adc   RELOAD  `adc #$2`
  ph$13f99[t]  jsr   OPACITY_CALL  `jsr $85d3`
```

### ph$140b8 `lda ($0),Y` @spawn_record_load_80ac（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi + STORE_OUT

```
  ph$140ba      bmi   BRANCH  标志←READ 分支 `bmi ph$140eb`
  ph$140bc[f]  sta   STORE  RAW 写回 `sta $2`
  ph$140bf[f]  lda   RELOAD  `lda ($0),Y`（血统断）
  ph$140c1[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$140dc`
  ph$140c4[f]  lda   RELOAD  `lda ($0),Y`
```

### ph$140bf `lda ($0),Y` @spawn_record_load_80ac（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$140c1      bpl   BRANCH  标志←READ 分支 `bpl ph$140dc`
  ph$140c4[f]  lda   RELOAD  `lda ($0),Y`（血统断）
```

### ph$140c4 `lda ($0),Y` @spawn_record_load_80ac（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$140c6      sta   STORE  RAW 写回 `sta $0722`
```

### ph$140d8 `lda ($0),Y` @spawn_priority_scan_80c9（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$140da      bmi   BRANCH  标志←READ 分支 `bmi ph$1410e`
  ph$140dc[f]  tax   CARRY  X←RAW
  ph$140dd[f]  lda   RELOAD  `lda $2`（血统断）
  ph$140df[f]  cmp   TABLE_CMP  X←RAW 索引 表@$720（`cmp $0720,X`）
  ph$140e2[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$140e8`
  ph$140e6[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$140d7`
  ph$140e8[f]  jmp   END  `jmp $816c`
  ph$140d8[t]  lda   RELOAD  `lda ($0),Y`
  ph$140da[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$1410e`
  ph$140e8[t]  jmp   END  `jmp $816c`
```

### ph$14110 `lda ($0),Y` @spawn_record_skip_810e（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$14112      bpl   BRANCH  标志←READ 分支 `bpl ph$14116`
```

### ph$14116 `lda ($0),Y` @spawn_record_init_8116（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi + FULLBYTE_CMP:#$4,#$3 + STORE_VIA_INDEX

```
  ph$14118      bmi   BRANCH  标志←READ 分支 `bmi ph$14167`
  ph$1411a[f]  tax   CARRY  X←RAW
  ph$1411b[f]  cpx   CMP  RAW 比对 #$4
  ph$1411d[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$14126`
  ph$1411f[f]  lda   RELOAD  `lda $2`（血统断）
  ph$14121[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$720（`sta $0720,X`）
  ph$14124[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1413e`
  ph$14126[f]  cpx   CMP  RAW 比对 #$3
  ph$14128[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$14134`
  ph$1413f[t]  lda   RELOAD  `lda ($0),Y`
  ph$14141[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$73c（`sta $073c,X`）
  ph$14145[t]  lda   RELOAD  `lda ($0),Y`
  ph$14147[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$744（`sta $0744,X`）
  ph$1414a[t]  lda   RELOAD  `lda #$0`
  ph$1414c[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$76c（`sta $076c,X`）
  ph$1414f[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$774（`sta $0774,X`）
  ph$14152[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$75c（`sta $075c,X`）
  ph$14155[t]  lda   RELOAD  `lda #$1`
  ph$14157[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$74c（`sta $074c,X`）
  ph$1415a[t]  lda   RELOAD  `lda #$80`
  ph$1415c[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$728（`sta $0728,X`）
  ph$1415f[t]  lda   RELOAD  `lda #$1`
  ph$14161[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$730（`sta $0730,X`）
  ph$14165[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$14116`
  ph$14126[t]  cpx   CMP  RAW 比对 #$3
  ph$14128[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$14134`
  ph$1412a[f]  lda   RELOAD  `lda #$1e`（血统断）
  ph$1412c[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$7c2（`sta $07c2,X`）
  ph$1412f[f]  lda   RELOAD  `lda #$96`
  ph$14131[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$7cb（`sta $07cb,X`）
  ph$14134[f]  lda   RELOAD  `lda #$f0`
  ph$14136[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$7a4（`sta $07a4,X`）
  ph$14139[f]  lda   RELOAD  `lda #$0`
  ph$1413b[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$7ac（`sta $07ac,X`）
  ph$1413f[f]  lda   RELOAD  `lda ($0),Y`
  ph$14141[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$73c（`sta $073c,X`）
  ph$14145[f]  lda   RELOAD  `lda ($0),Y`
  ph$14147[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$744（`sta $0744,X`）
  ph$1414a[f]  lda   RELOAD  `lda #$0`
  ph$1414c[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$76c（`sta $076c,X`）
  ph$1414f[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$774（`sta $0774,X`）
  ph$14152[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$75c（`sta $075c,X`）
  ph$14155[f]  lda   RELOAD  `lda #$1`
  ph$14157[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$74c（`sta $074c,X`）
  ph$1415a[f]  lda   RELOAD  `lda #$80`
  ph$1415c[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$728（`sta $0728,X`）
  ph$1415f[f]  lda   RELOAD  `lda #$1`
  ph$14161[f]  sta   STORE_INDEX  地址←X←RAW 写回 表@$730（`sta $0730,X`）
  ph$14165[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$14116`
  ph$14134[t]  lda   RELOAD  `lda #$f0`（血统断）
  ph$14136[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$7a4（`sta $07a4,X`）
  ph$14139[t]  lda   RELOAD  `lda #$0`
  ph$1413b[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$7ac（`sta $07ac,X`）
  ph$1413f[t]  lda   RELOAD  `lda ($0),Y`
  ph$14141[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$73c（`sta $073c,X`）
  ph$14145[t]  lda   RELOAD  `lda ($0),Y`
  ph$14147[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$744（`sta $0744,X`）
  ph$1414a[t]  lda   RELOAD  `lda #$0`
  ph$1414c[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$76c（`sta $076c,X`）
  ph$1414f[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$774（`sta $0774,X`）
  ph$14152[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$75c（`sta $075c,X`）
  ph$14155[t]  lda   RELOAD  `lda #$1`
  ph$14157[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$74c（`sta $074c,X`）
  ph$1415a[t]  lda   RELOAD  `lda #$80`
  ph$1415c[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$728（`sta $0728,X`）
  ph$1415f[t]  lda   RELOAD  `lda #$1`
  ph$14161[t]  sta   STORE_INDEX  地址←X←RAW 写回 表@$730（`sta $0730,X`）
  ph$14165[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$14116`
```

### ph$1413f `lda ($0),Y` @spawn_record_init_8116（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14141      sta   STORE  RAW 写回 `sta $073c,X`
  ph$14145      lda   RELOAD  `lda ($0),Y`（血统断）
  ph$1414a      lda   RELOAD  `lda #$0`
  ph$14155      lda   RELOAD  `lda #$1`
  ph$1415a      lda   RELOAD  `lda #$80`
  ph$1415f      lda   RELOAD  `lda #$1`
  ph$14165      bne   BRANCH  标志←DERIVE 分支 `bne ph$14116`
  ph$14116[t]  lda   RELOAD  `lda ($0),Y`
  ph$14118[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$14167`
  ph$1411d[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$14126`
  ph$1411f[f]  lda   RELOAD  `lda $2`
  ph$14124[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1413e`
  ph$14128[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$14134`
```

### ph$14145 `lda ($0),Y` @spawn_record_init_8116（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14147      sta   STORE  RAW 写回 `sta $0744,X`
  ph$1414a      lda   RELOAD  `lda #$0`（血统断）
  ph$14155      lda   RELOAD  `lda #$1`
  ph$1415a      lda   RELOAD  `lda #$80`
  ph$1415f      lda   RELOAD  `lda #$1`
  ph$14165      bne   BRANCH  标志←DERIVE 分支 `bne ph$14116`
  ph$14116[t]  lda   RELOAD  `lda ($0),Y`
  ph$14118[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$14167`
  ph$1411d[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$14126`
  ph$1411f[f]  lda   RELOAD  `lda $2`
  ph$14124[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1413e`
  ph$14128[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$14134`
```

### ph$14263 `lda ($0),Y` @player_stream_fetch（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$40,#$c0

```
  ph$14265      cmp   CMP  RAW 比对 #$40
  ph$14267      bcc   BRANCH  标志←CMP 分支 `bcc ph$14276`
  ph$14269[f]  cmp   CMP  RAW 比对 #$c0
  ph$1426b[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$14270`
  ph$1426d[f]  jmp   END  `jmp $8317`
```

### ph$142cd `lda ($0),Y` @slot_flag_clamp_82cc（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$142cf      sta   STORE  RAW 写回 `sta $2`
  ph$142d1      lda   RELOAD  `lda #$40`（血统断）
  ph$142d5      beq   BRANCH  标志←CMP 分支 `beq ph$142e5`
  ph$142d7[f]  lda   RELOAD  `lda $0794,X`
  ph$142dd[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$142e2`
  ph$142df[f]  lda   RELOAD  `lda $07a0,X`
  ph$142e5[f]  lda   RELOAD  `lda #$80`
  ph$142e9[f]  beq   BRANCH  标志←CMP 分支 `beq ph$142f0`
  ph$142eb[f]  lda   RELOAD  `lda #$ff`
  ph$142f0[f]  lda   RELOAD  `lda #$20`
  ph$142f4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$142fe`
  ph$142f0[t]  lda   RELOAD  `lda #$20`
  ph$142f4[t]  beq   BRANCH  标志←CMP 分支 `beq ph$142fe`
  ph$142e5[t]  lda   RELOAD  `lda #$80`
  ph$142e9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$142f0`
  ph$142eb[f]  lda   RELOAD  `lda #$ff`
  ph$142f0[f]  lda   RELOAD  `lda #$20`
  ph$142f4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$142fe`
  ph$142f0[t]  lda   RELOAD  `lda #$20`
  ph$142f4[t]  beq   BRANCH  标志←CMP 分支 `beq ph$142fe`
  ph$142e5[t]  lda   RELOAD  `lda #$80`
  ph$142e9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$142f0`
  ph$142eb[f]  lda   RELOAD  `lda #$ff`
  ph$142f0[f]  lda   RELOAD  `lda #$20`
  ph$142f4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$142fe`
  ph$142f6[f]  lda   RELOAD  `lda $0730,X`
  ph$142f9[f]  ora   RELOAD  `ora #$4`
  ph$142f0[t]  lda   RELOAD  `lda #$20`
  ph$142f4[t]  beq   BRANCH  标志←CMP 分支 `beq ph$142fe`
  ph$142f6[f]  lda   RELOAD  `lda $0730,X`
  ph$142f9[f]  ora   RELOAD  `ora #$4`
```

### ph$14368 `lda ($0),Y` @stream_fetch_settail_8368（ALIAS；读笔 0／读到 1 0）
标签 OTHER:END

```
  ph$1436a      jmp   END  `jmp $829b`
```

### ph$1436d `lda ($0),Y` @stream_fetch_add754_836d（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1436f      adc   RELOAD  `adc $0754,X`（血统断）
  ph$14372      jmp   END  `jmp $829b`
```

### ph$14375 `lda ($0),Y` @stream_fetch_bcc_8375（ALIAS；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$14377      bcc   BRANCH  标志←READ 分支 `bcc ph$1438f`
```

### ph$14379 `lda ($0),Y` @pos_delta_signed_8379（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$1437b      bmi   BRANCH  标志←READ 分支 `bmi ph$14387`
  ph$1437d[f]  adc   RELOAD  `adc $075c,X`（血统断）
  ph$14380[f]  bcc   BRANCH  标志←adc 分支 `bcc ph$1438f`
  ph$14385[f]  bcs   BRANCH  标志←adc 分支 `bcs ph$1438f`
  ph$14387[f]  adc   RELOAD  `adc $075c,X`
  ph$1438a[f]  bcs   BRANCH  标志←adc 分支 `bcs ph$1438f`
  ph$14392[t]  lda   RELOAD  `lda $0728,X`
  ph$14395[t]  ora   RELOAD  `ora #$20`
  ph$1439c[t]  rts   END  `rts $00b1`
  ph$14392[t]  lda   RELOAD  `lda $0728,X`
  ph$14395[t]  ora   RELOAD  `ora #$20`
  ph$1439c[t]  rts   END  `rts $00b1`
  ph$14387[t]  adc   RELOAD  `adc $075c,X`（血统断）
  ph$1438a[t]  bcs   BRANCH  标志←adc 分支 `bcs ph$1438f`
  ph$14392[f]  lda   RELOAD  `lda $0728,X`
  ph$14395[f]  ora   RELOAD  `ora #$20`
  ph$1439c[f]  rts   END  `rts $00b1`
  ph$14392[t]  lda   RELOAD  `lda $0728,X`
  ph$14395[t]  ora   RELOAD  `ora #$20`
  ph$1439c[t]  rts   END  `rts $00b1`
```

### ph$1439d `lda ($0),Y` @stream_fetch_bcc_gate_839d（ALIAS；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$1439f      bcc   BRANCH  标志←READ 分支 `bcc ph$143a6`
```

### ph$143a1 `lda ($0),Y` @pos_add764_flag8_83a1（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$143a3      adc   RELOAD  `adc $0764,X`（血统断）
  ph$143a9      lda   RELOAD  `lda $0728,X`
  ph$143ac      ora   RELOAD  `ora #$8`
```

### ph$143b4 `lda ($0),Y` @stream_fetch_7a8_83b4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$143b6      sta   STORE  RAW 写回 `sta $07a8,X`
  ph$143ba      rts   END  `rts $00b1`
```

### ph$143bb `lda ($0),Y` @stream_fetch_7a4_relay_83bb（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$143bd      sta   STORE  RAW 写回 `sta $07a4,X`
  ph$143c0      lda   RELOAD  `lda $0794,X`（血统断）
  ph$143c3      jmp   END  `jmp $827f`
```

### ph$143c6 `lda ($0),Y` @stream_fetch_7a0_83c6（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$143c8      sta   STORE  RAW 写回 `sta $07a0,X`
  ph$143cc      rts   END  `rts $94bd`
```

### ph$143fc `lda ($0),Y` @stream_fetch_pair739_83fc（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$143fe      sta   STORE  RAW 写回 `sta $0739`
  ph$14401      sta   STORE  RAW 写回 `sta $073a`
  ph$14405      rts   END  `rts $03e0`
```

### ph$14415 `lda ($0),Y` @objptr_stream_load_8406（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14417      sta   STORE  RAW 写回 `sta $07ee`
  ph$1441b      lda   RELOAD  `lda ($0),Y`（血统断）
  ph$14420      lda   RELOAD  `lda $07da`
  ph$14423      ora   RELOAD  `ora #$30`
  ph$1442a      rts   END  `rts $00b1`
```

### ph$1441b `lda ($0),Y` @objptr_stream_load_8406（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1441d      sta   STORE  RAW 写回 `sta $07ef`
  ph$14420      lda   RELOAD  `lda $07da`（血统断）
  ph$14423      ora   RELOAD  `ora #$30`
  ph$1442a      rts   END  `rts $00b1`
```

### ph$1442b `lda ($0),Y` @objptr_stream_load_8406（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1442d      sta   STORE  RAW 写回 `sta $2`
  ph$14430      lda   RELOAD  `lda ($0),Y`（血统断）
  ph$14435      tya   RELOAD  `tya $e048`
  ph$14439      bcs   BRANCH  标志←CMP 分支 `bcs ph$1444b`
  ph$1443d[f]  lda   RELOAD  `lda ($2),Y`
  ph$14443[f]  lda   RELOAD  `lda ($2),Y`
  ph$1444d[f]  lda   RELOAD  `lda ($2),Y`
  ph$1444f[f]  ora   RELOAD  `ora #$30`
  ph$14453[f]  lda   RELOAD  `lda ($2),Y`
  ph$14456[f]  txa   RELOAD  `txa $0a0a`
  ph$14457[f]  asl   RELOAD  `asl #$a`
  ph$14458[f]  asl   RELOAD  `asl #$a8`
  ph$1445a[f]  pla   RELOAD  `pla $cf99`
  ph$1445e[f]  pla   RELOAD  `pla $ce99`
  ph$14462[f]  lda   RELOAD  `lda $0728,X`
  ph$14465[f]  ora   RELOAD  `ora #$40`
  ph$1446a[f]  pla   RELOAD  `pla $18a8`
  ph$1446d[f]  rts   END  `rts $00b1`
  ph$1444d[t]  lda   RELOAD  `lda ($2),Y`
  ph$1444f[t]  ora   RELOAD  `ora #$30`
  ph$14453[t]  lda   RELOAD  `lda ($2),Y`
  ph$14456[t]  txa   RELOAD  `txa $0a0a`
  ph$14457[t]  asl   RELOAD  `asl #$a`
  ph$14458[t]  asl   RELOAD  `asl #$a8`
  ph$1445a[t]  pla   RELOAD  `pla $cf99`
  ph$1445e[t]  pla   RELOAD  `pla $ce99`
  ph$14462[t]  lda   RELOAD  `lda $0728,X`
  ph$14465[t]  ora   RELOAD  `ora #$40`
  ph$1446a[t]  pla   RELOAD  `pla $18a8`
  ph$1446d[t]  rts   END  `rts $00b1`
```

### ph$14430 `lda ($0),Y` @objptr_stream_load_8406（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14432      sta   STORE  RAW 写回 `sta $3`
  ph$14435      tya   RELOAD  `tya $e048`（血统断）
  ph$14439      bcs   BRANCH  标志←CMP 分支 `bcs ph$1444b`
  ph$1443d[f]  lda   RELOAD  `lda ($2),Y`
  ph$14443[f]  lda   RELOAD  `lda ($2),Y`
  ph$1444d[f]  lda   RELOAD  `lda ($2),Y`
  ph$1444f[f]  ora   RELOAD  `ora #$30`
  ph$14453[f]  lda   RELOAD  `lda ($2),Y`
  ph$14456[f]  txa   RELOAD  `txa $0a0a`
  ph$14457[f]  asl   RELOAD  `asl #$a`
  ph$14458[f]  asl   RELOAD  `asl #$a8`
  ph$1445a[f]  pla   RELOAD  `pla $cf99`
  ph$1445e[f]  pla   RELOAD  `pla $ce99`
  ph$14462[f]  lda   RELOAD  `lda $0728,X`
  ph$14465[f]  ora   RELOAD  `ora #$40`
  ph$1446a[f]  pla   RELOAD  `pla $18a8`
  ph$1446d[f]  rts   END  `rts $00b1`
  ph$1444d[t]  lda   RELOAD  `lda ($2),Y`
  ph$1444f[t]  ora   RELOAD  `ora #$30`
  ph$14453[t]  lda   RELOAD  `lda ($2),Y`
  ph$14456[t]  txa   RELOAD  `txa $0a0a`
  ph$14457[t]  asl   RELOAD  `asl #$a`
  ph$14458[t]  asl   RELOAD  `asl #$a8`
  ph$1445a[t]  pla   RELOAD  `pla $cf99`
  ph$1445e[t]  pla   RELOAD  `pla $ce99`
  ph$14462[t]  lda   RELOAD  `lda $0728,X`
  ph$14465[t]  ora   RELOAD  `ora #$40`
  ph$1446a[t]  pla   RELOAD  `pla $18a8`
  ph$1446d[t]  rts   END  `rts $00b1`
```

### ph$1443d `lda ($2),Y` @objptr_stream_load_8406（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1443f      sta   STORE  RAW 写回 `sta $07b3,X`
  ph$14443      lda   RELOAD  `lda ($2),Y`（血统断）
  ph$1444d      lda   RELOAD  `lda ($2),Y`
  ph$1444f      ora   RELOAD  `ora #$30`
  ph$14453      lda   RELOAD  `lda ($2),Y`
  ph$14456      txa   RELOAD  `txa $0a0a`
  ph$14457      asl   RELOAD  `asl #$a`
  ph$14458      asl   RELOAD  `asl #$a8`
  ph$1445a      pla   RELOAD  `pla $cf99`
  ph$1445e      pla   RELOAD  `pla $ce99`
  ph$14462      lda   RELOAD  `lda $0728,X`
  ph$14465      ora   RELOAD  `ora #$40`
  ph$1446a      pla   RELOAD  `pla $18a8`
  ph$1446d      rts   END  `rts $00b1`
```

### ph$14443 `lda ($2),Y` @objptr_stream_load_8406（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14445      sta   STORE  RAW 写回 `sta $07b6,X`
  ph$1444d      lda   RELOAD  `lda ($2),Y`（血统断）
  ph$1444f      ora   RELOAD  `ora #$30`
  ph$14453      lda   RELOAD  `lda ($2),Y`
  ph$14456      txa   RELOAD  `txa $0a0a`
  ph$14457      asl   RELOAD  `asl #$a`
  ph$14458      asl   RELOAD  `asl #$a8`
  ph$1445a      pla   RELOAD  `pla $cf99`
  ph$1445e      pla   RELOAD  `pla $ce99`
  ph$14462      lda   RELOAD  `lda $0728,X`
  ph$14465      ora   RELOAD  `ora #$40`
  ph$1446a      pla   RELOAD  `pla $18a8`
  ph$1446d      rts   END  `rts $00b1`
```

### ph$1444d `lda ($2),Y` @objptr_stream_load_8406（ALIAS；读笔 0／读到 1 0）
标签 OTHER:ALU

```
  ph$1444f      ora   ALU  ora #$30（血统并入常量）
  ph$14453      lda   RELOAD  `lda ($2),Y`
  ph$14456      txa   RELOAD  `txa $0a0a`
  ph$14457      asl   RELOAD  `asl #$a`
  ph$14458      asl   RELOAD  `asl #$a8`
  ph$1445a      pla   RELOAD  `pla $cf99`
  ph$1445e      pla   RELOAD  `pla $ce99`
  ph$14462      lda   RELOAD  `lda $0728,X`
  ph$14465      ora   RELOAD  `ora #$40`
  ph$1446a      pla   RELOAD  `pla $18a8`
  ph$1446d      rts   END  `rts $00b1`
```

### ph$14453 `lda ($2),Y` @objptr_stream_load_8406（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$14456      txa   RELOAD  `txa $0a0a`（血统断）
  ph$14457      asl   RELOAD  `asl #$a`
  ph$14458      asl   RELOAD  `asl #$a8`
  ph$1445a      pla   RELOAD  `pla $cf99`
  ph$1445e      pla   RELOAD  `pla $ce99`
  ph$14462      lda   RELOAD  `lda $0728,X`
  ph$14465      ora   RELOAD  `ora #$40`
  ph$1446a      pla   RELOAD  `pla $18a8`
  ph$1446d      rts   END  `rts $00b1`
```

### ph$1446e `lda ($0),Y` @objptr7ff_spawnjsr_846e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14470      sta   STORE  RAW 写回 `sta $07ff`
  ph$14473      jsr   OPACITY_CALL  `jsr $8026`（血统带进 callee）
```

### ph$14479 `lda ($0),Y` @stream_fetch_7ac_8479（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1447b      sta   STORE  RAW 写回 `sta $07ac,X`
  ph$1447f      rts   END  `rts $00a9`
```

### ph$14493 `lda ($0),Y` @objptr_wide8_set04_848e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14495      sta   STORE  RAW 写回 `sta $07ce,X`
  ph$1449b      lda   RELOAD  `lda $0728,X`（血统断）
  ph$1449e      ora   RELOAD  `ora #$4`
  ph$144a4      rts   END  `rts $6cbd`
```

### ph$144aa `lda ($0),Y` @timer76c_gate_84a5（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$144ac      sta   STORE  RAW 写回 `sta $076c,X`
  ph$144b3      bne   BRANCH  标志←DERIVE 分支 `bne ph$144cb`
  ph$144b7[f]  rts   END  `rts $74bd`
```

### ph$144bd `lda ($0),Y` @timer774_gate_84b8（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$144bf      sta   STORE  RAW 写回 `sta $0774,X`
  ph$144c6      bne   BRANCH  标志←DERIVE 分支 `bne ph$144cb`
  ph$144ca[f]  rts   END  `rts $00b1`
```

### ph$144cb `lda ($0),Y` @stream_ptr_reload_84cd（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$144cf      lda   RELOAD  `lda ($0),Y`（血统断）
  ph$144d3      pla   RELOAD  `pla $0085`
  ph$144d8      rts   END  `rts $00b1`
```

### ph$144cf `lda ($0),Y` @stream_ptr_reload_84cd（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$144d1      sta   STORE  RAW 写回 `sta $1`
  ph$144d3      pla   RELOAD  `pla $0085`（血统断）
  ph$144d8      rts   END  `rts $00b1`
```

### ph$144d9 `lda ($0),Y` @slot_ptr_store_84d9（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$144dd      lda   RELOAD  `lda ($0),Y`（血统断）
  ph$144e1      jsr   OPACITY_CALL  `jsr $88d0`
```

### ph$144dd `lda ($0),Y` @slot_ptr_store_84d9（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$144e1      jsr   OPACITY_CALL  `jsr $88d0`（血统带进 callee）
```

### ph$14566 `lda ($0),Y` @attr_byte_store（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14568      sta   STORE  RAW 写回 `sta $078c,X`
  ph$1456b      lda   RELOAD  `lda $0730,X`（血统断）
  ph$1456e      ora   RELOAD  `ora #$2`
  ph$14575      rts   END  `rts $00b1`
```

### ph$14576 `lda ($0),Y` @attr_triple_store（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14578      sta   STORE  RAW 写回 `sta $07c5,X`
  ph$1457c      lda   RELOAD  `lda ($0),Y`（血统断）
  ph$14582      lda   RELOAD  `lda ($0),Y`
  ph$14587      lda   RELOAD  `lda $0730,X`
  ph$1458a      ora   RELOAD  `ora #$10`
  ph$14591      rts   END  `rts $30bd`
```

### ph$1457c `lda ($0),Y` @attr_triple_store（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1457e      sta   STORE  RAW 写回 `sta $07c2,X`
  ph$14582      lda   RELOAD  `lda ($0),Y`（血统断）
  ph$14587      lda   RELOAD  `lda $0730,X`
  ph$1458a      ora   RELOAD  `ora #$10`
  ph$14591      rts   END  `rts $30bd`
```

### ph$14582 `lda ($0),Y` @attr_triple_store（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14584      sta   STORE  RAW 写回 `sta $07cb,X`
  ph$14587      lda   RELOAD  `lda $0730,X`（血统断）
  ph$1458a      ora   RELOAD  `ora #$10`
  ph$14591      rts   END  `rts $30bd`
```

### ph$1460e `lda ($0),Y` @slot_stream_interp（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$14611      adc   RELOAD  `adc $07b0,X`（血统断）
  ph$1461a      bne   BRANCH  标志←adc 分支 `bne ph$14682`
  ph$1461e[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$14664`
  ph$14621[f]  lda   RELOAD  `lda ($0),Y`
  ph$14626[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1462b`
  ph$1462c[f]  tya   RELOAD  `tya $8009`
  ph$1462d[f]  ora   RELOAD  `ora #$80`
  ph$14632[f]  bne   BRANCH  标志←ora 分支 `bne ph$14682`
  ph$1462c[t]  tya   RELOAD  `tya $8009`
  ph$1462d[t]  ora   RELOAD  `ora #$80`
  ph$14632[t]  bne   BRANCH  标志←ora 分支 `bne ph$14682`
  ph$14664[t]  tya   RELOAD  `tya $b99d`
  ph$14669[t]  lda   RELOAD  `lda ($0),Y`
  ph$1466e[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$14682`
  ph$14671[f]  lda   RELOAD  `lda ($0),Y`
  ph$14673[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1467a`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
```

### ph$14621 `lda ($0),Y` @slot_stream_interp（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:cmp $07b0,X + STORE_OUT

```
  ph$14623      cmp   CMP  RAW 比对 cmp $07b0,X
  ph$14626      bcs   BRANCH  标志←CMP 分支 `bcs ph$1462b`
  ph$14628[f]  sta   STORE  RAW 写回 `sta $07b0,X`
  ph$1462c[f]  tya   RELOAD  `tya $8009`（血统断）
  ph$1462d[f]  ora   RELOAD  `ora #$80`
  ph$14632[f]  bne   BRANCH  标志←ora 分支 `bne ph$14682`
  ph$14635[f]  lda   RELOAD  `lda ($0),Y`
  ph$1463c[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$14664`
  ph$1463e[f]  and   RELOAD  `and #$7f`
  ph$14641[f]  lda   RELOAD  `lda ($0),Y`
  ph$14643[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$1464e`
  ph$14664[t]  tya   RELOAD  `tya $b99d`
  ph$14669[t]  lda   RELOAD  `lda ($0),Y`
  ph$1466e[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$14682`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$1462c[t]  tya   RELOAD  `tya $8009`（血统断）
  ph$1462d[t]  ora   RELOAD  `ora #$80`
  ph$14632[t]  bne   BRANCH  标志←ora 分支 `bne ph$14682`
  ph$14635[f]  lda   RELOAD  `lda ($0),Y`
  ph$1463c[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$14664`
  ph$1463e[f]  and   RELOAD  `and #$7f`
  ph$14641[f]  lda   RELOAD  `lda ($0),Y`
  ph$14643[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$1464e`
  ph$14664[t]  tya   RELOAD  `tya $b99d`
  ph$14669[t]  lda   RELOAD  `lda ($0),Y`
  ph$1466e[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$14682`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
```

### ph$14635 `lda ($0),Y` @slot_stream_interp（ALIAS；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_AS_INDEX:$0 + STORE_OUT

```
  ph$14637      sta   STORE  RAW 写回 `sta $07b0,X`
  ph$1463c      bne   BRANCH  标志←READ 分支 `bne ph$14664`
  ph$1463e[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$14640[f]  tay   CARRY  Y←LOW7
  ph$14641[f]  lda   TABLE_INDEX  Y←LOW7 索引 表@$0（`lda ($0),Y`）
  ph$14641[f]  lda   RELOAD  `lda ($0),Y`（血统断）
  ph$14643[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$1464e`
  ph$14645[f]  adc   RELOAD  `adc $07b0,X`
  ph$14648[f]  bcc   BRANCH  标志←adc 分支 `bcc ph$1465f`
  ph$1464a[f]  lda   RELOAD  `lda #$ff`
  ph$1464c[f]  bcs   BRANCH  标志←LOAD 分支 `bcs ph$14655`
  ph$14662[t]  bcs   BRANCH  标志←adc 分支 `bcs ph$14682`
  ph$1464e[t]  adc   RELOAD  `adc $07b0,X`
  ph$14651[t]  bcs   BRANCH  标志←adc 分支 `bcs ph$1465f`
  ph$14653[f]  lda   RELOAD  `lda #$0`
  ph$14658[f]  lda   RELOAD  `lda #$0`
  ph$1465d[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$14682`
  ph$14662[t]  bcs   BRANCH  标志←adc 分支 `bcs ph$14682`
  ph$14664[t]  tya   RELOAD  `tya $b99d`（血统断）
  ph$14669[t]  lda   RELOAD  `lda ($0),Y`
  ph$1466e[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$14682`
  ph$14671[f]  lda   RELOAD  `lda ($0),Y`
  ph$14673[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1467a`
  ph$14678[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$14682`
  ph$1467a[t]  lda   RELOAD  `lda $07b9,X`
  ph$1467d[t]  ora   RELOAD  `ora #$80`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
```

### ph$14641 `lda ($0),Y` @slot_stream_interp（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$14643      bmi   BRANCH  标志←READ 分支 `bmi ph$1464e`
  ph$14645[f]  adc   RELOAD  `adc $07b0,X`（血统断）
  ph$14648[f]  bcc   BRANCH  标志←adc 分支 `bcc ph$1465f`
  ph$1464a[f]  lda   RELOAD  `lda #$ff`
  ph$1464c[f]  bcs   BRANCH  标志←LOAD 分支 `bcs ph$14655`
  ph$1464e[f]  adc   RELOAD  `adc $07b0,X`
  ph$14651[f]  bcs   BRANCH  标志←adc 分支 `bcs ph$1465f`
  ph$14658[t]  lda   RELOAD  `lda #$0`
  ph$1465d[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$14682`
  ph$14662[t]  bcs   BRANCH  标志←adc 分支 `bcs ph$14682`
  ph$14664[f]  tya   RELOAD  `tya $b99d`
  ph$14669[f]  lda   RELOAD  `lda ($0),Y`
  ph$1466e[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$14682`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1464e[t]  adc   RELOAD  `adc $07b0,X`（血统断）
  ph$14651[t]  bcs   BRANCH  标志←adc 分支 `bcs ph$1465f`
  ph$14653[f]  lda   RELOAD  `lda #$0`
  ph$14658[f]  lda   RELOAD  `lda #$0`
  ph$1465d[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$14682`
  ph$14662[f]  bcs   BRANCH  标志←LOAD 分支 `bcs ph$14682`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$14662[t]  bcs   BRANCH  标志←adc 分支 `bcs ph$14682`
  ph$14664[f]  tya   RELOAD  `tya $b99d`
  ph$14669[f]  lda   RELOAD  `lda ($0),Y`
  ph$1466e[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$14682`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
```

### ph$14669 `lda ($0),Y` @slot_stream_interp（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1466b      sta   STORE  RAW 写回 `sta $07bc,X`
  ph$1466e      bne   BRANCH  标志←READ 分支 `bne ph$14682`
  ph$14671[f]  lda   RELOAD  `lda ($0),Y`（血统断）
  ph$14673[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1467a`
  ph$14678[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$14682`
  ph$1467a[f]  lda   RELOAD  `lda $07b9,X`
  ph$1467d[f]  ora   RELOAD  `ora #$80`
  ph$14687[f]  lda   RELOAD  `lda $0730,X`
  ph$1468a[f]  and   RELOAD  `and #$4`
  ph$1468c[f]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1467a[t]  lda   RELOAD  `lda $07b9,X`
  ph$1467d[t]  ora   RELOAD  `ora #$80`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`（血统断）
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
```

### ph$14671 `lda ($0),Y` @slot_stream_interp（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$14673      bne   BRANCH  标志←READ 分支 `bne ph$1467a`
  ph$14675[f]  sta   STORE  RAW 写回 `sta $07b9,X`
  ph$14678[f]  beq   BRANCH  标志←READ 分支 `beq ph$14682`
  ph$1467a[f]  lda   RELOAD  `lda $07b9,X`（血统断）
  ph$1467d[f]  ora   RELOAD  `ora #$80`
  ph$14687[f]  lda   RELOAD  `lda $0730,X`
  ph$1468a[f]  and   RELOAD  `and #$4`
  ph$1468c[f]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`（血统断）
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$1467a[t]  lda   RELOAD  `lda $07b9,X`（血统断）
  ph$1467d[t]  ora   RELOAD  `ora #$80`
  ph$14687[t]  lda   RELOAD  `lda $0730,X`
  ph$1468a[t]  and   RELOAD  `and #$4`
  ph$1468c[t]  beq   BRANCH  标志←and 分支 `beq ph$14691`
  ph$1468e[f]  lda   RELOAD  `lda $07a8,X`
  ph$14692[f]  adc   RELOAD  `adc $0764,X`
  ph$14699[f]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[f]  jsr   OPACITY_CALL  `jsr $88dd`
  ph$14692[t]  adc   RELOAD  `adc $0764,X`
  ph$14699[t]  lda   RELOAD  `lda $07b0,X`
  ph$1469e[t]  jsr   OPACITY_CALL  `jsr $88dd`
```

### ph$147b2 `lda ($2),Y` @objptr_emit（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$147b4      sta   STORE  RAW 写回 `sta $07b5`
  ph$147b8      lda   RELOAD  `lda ($2),Y`（血统断）
  ph$147be      lda   RELOAD  `lda ($2),Y`
  ph$147c0      jmp   END  `jmp $8797`
```

### ph$147b8 `lda ($2),Y` @objptr_emit（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$147ba      sta   STORE  RAW 写回 `sta $07b8`
  ph$147be      lda   RELOAD  `lda ($2),Y`（血统断）
  ph$147c0      jmp   END  `jmp $8797`
```

### ph$147be `lda ($2),Y` @objptr_emit（ALIAS；读笔 0／读到 1 0）
标签 OTHER:END

```
  ph$147c0      jmp   END  `jmp $8797`
```

### ph$18076 `lda $0369,X` @slot_state_remap_8061（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$18079      bpl   BRANCH  标志←READ 分支 `bpl ph$1807d`
  ph$1807d[f]  tya   RELOAD  `tya $4395`（血统断）
  ph$18080[f]  rts   END  `rts $df20`
  ph$1807d[t]  tya   RELOAD  `tya $4395`（血统断）
  ph$18080[t]  rts   END  `rts $df20`
```

### ph$18166 `ldy $042c,X` @slot_pre_state1_8164（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$18169      beq   BRANCH  标志←READ 分支 `beq ph$18172`
  ph$1816b[f]  lda   RELOAD  `lda #$1`
  ph$1816f[f]  jsr   OPACITY_CALL  `jsr $81b7`（血统带进 callee）
```

### ph$18176 `ldy $042c,X` @slot_pre_state0_8176（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$18179      bne   BRANCH  标志←READ 分支 `bne ph$18180`
  ph$1817b[f]  lda   RELOAD  `lda #$0`
  ph$1817f[f]  rts   END  `rts $b720`
  ph$18180[t]  jsr   OPACITY_CALL  `jsr $81b7`（血统带进 callee）
```

### ph$181b7 `ldy $042c,X` @typepos_table_81b7（WIDE_X；读笔 0／读到 1 0）
标签 RAW_AS_INDEX:$81ec,$81fe

```
  ph$181ba      lda   TABLE_INDEX  Y←RAW 索引 表@$81ec（`lda $81ec,Y`）
  ph$181ba      lda   RELOAD  `lda $81ec,Y`
  ph$181c0      lda   TABLE_INDEX  Y←RAW 索引 表@$81fe（`lda $81fe,Y`）
  ph$181c0      lda   RELOAD  `lda $81fe,Y`
  ph$181c5      beq   BRANCH  标志←CMP 分支 `beq ph$181c9`
  ph$181c9[f]  rts   END  `rts $4395`
  ph$181c9[t]  rts   END  `rts $4395`
```

### ph$181cc `ldy $042c,X` @state_write_table_81ca（WIDE_X；读笔 0／读到 1 0）
标签 RAW_AS_INDEX:$81f5,$81fe

```
  ph$181cf      lda   TABLE_INDEX  Y←RAW 索引 表@$81f5（`lda $81f5,Y`）
  ph$181cf      lda   RELOAD  `lda $81f5,Y`
  ph$181d5      lda   TABLE_INDEX  Y←RAW 索引 表@$81fe（`lda $81fe,Y`）
  ph$181d5      lda   RELOAD  `lda $81fe,Y`
  ph$181da      beq   BRANCH  标志←CMP 分支 `beq ph$181de`
  ph$181de[f]  rts   END  `rts $2cbc`
  ph$181de[t]  rts   END  `rts $2cbc`
```

### ph$181df `ldy $042c,X` @typepos_mask_81df（WIDE_X；读笔 0／读到 1 0）
标签 RAW_AS_INDEX:$81fe

```
  ph$181e2      lda   TABLE_INDEX  Y←RAW 索引 表@$81fe（`lda $81fe,Y`）
  ph$181e2      lda   RELOAD  `lda $81fe,Y`
  ph$181e7      beq   BRANCH  标志←CMP 分支 `beq ph$181eb`
  ph$181eb[f]  rts   END  `rts $0000`
  ph$181eb[t]  rts   END  `rts $0000`
```

### ph$18207 `lda $0430,X` @timer80_state_gate_8207（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$1820a      beq   BRANCH  标志←READ 分支 `beq ph$1822c`
  ph$1820f[f]  lda   RELOAD  `lda $042e,X`（血统断）
  ph$18212[f]  and   RELOAD  `and #$80`
  ph$18214[f]  beq   BRANCH  标志←and 分支 `beq ph$1822c`
  ph$18216[f]  lda   RELOAD  `lda $e2,X`
  ph$18218[f]  and   RELOAD  `and #$c0`
  ph$1821c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1822c`
  ph$18220[f]  lda   RELOAD  `lda $e2,X`
  ph$18222[f]  and   RELOAD  `and #$3`
  ph$18224[f]  beq   BRANCH  标志←and 分支 `beq ph$18228`
  ph$1822c[t]  rts   END  `rts $30bd`
  ph$1822c[t]  rts   END  `rts $30bd`
  ph$1822c[t]  rts   END  `rts $30bd`
```

### ph$1820c `dec $0430,X` @timer80_state_gate_8207（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$1820c      dec   RMW_INPLACE  就地读-改-写，值不进 A（`dec $0430,X`）
```

### ph$1820f `lda $042e,X` @timer80_state_gate_8207（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$18212      and   MASK  and #$80
  ph$18214      beq   BRANCH  标志←MASK 分支 `beq ph$1822c`
  ph$18216[f]  lda   RELOAD  `lda $e2,X`（血统断）
  ph$18218[f]  and   RELOAD  `and #$c0`
  ph$1821c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1822c`
  ph$18220[f]  lda   RELOAD  `lda $e2,X`
  ph$18222[f]  and   RELOAD  `and #$3`
  ph$18224[f]  beq   BRANCH  标志←and 分支 `beq ph$18228`
  ph$18228[f]  tya   RELOAD  `tya $ca20`
  ph$18229[f]  jsr   OPACITY_CALL  `jsr $81ca`
  ph$18228[t]  tya   RELOAD  `tya $ca20`
  ph$18229[t]  jsr   OPACITY_CALL  `jsr $81ca`
  ph$1822c[t]  rts   END  `rts $30bd`
  ph$1822c[t]  rts   END  `rts $30bd`
```

### ph$1822d `lda $0430,X` @timer40_state_gate_822d（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$18230      beq   BRANCH  标志←READ 分支 `beq ph$18252`
  ph$18235[f]  lda   RELOAD  `lda $042e,X`（血统断）
  ph$18238[f]  and   RELOAD  `and #$40`
  ph$1823a[f]  beq   BRANCH  标志←and 分支 `beq ph$18252`
  ph$1823c[f]  lda   RELOAD  `lda $e2,X`
  ph$1823e[f]  and   RELOAD  `and #$c0`
  ph$18242[f]  bne   BRANCH  标志←CMP 分支 `bne ph$18252`
  ph$18246[f]  lda   RELOAD  `lda $e2,X`
  ph$18248[f]  and   RELOAD  `and #$3`
  ph$1824a[f]  beq   BRANCH  标志←and 分支 `beq ph$1824e`
  ph$18252[t]  rts   END  `rts $df20`
  ph$18252[t]  rts   END  `rts $df20`
  ph$18252[t]  rts   END  `rts $df20`
```

### ph$18232 `dec $0430,X` @timer40_state_gate_822d（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$18232      dec   RMW_INPLACE  就地读-改-写，值不进 A（`dec $0430,X`）
```

### ph$18235 `lda $042e,X` @timer40_state_gate_822d（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$18238      and   MASK  and #$40
  ph$1823a      beq   BRANCH  标志←MASK 分支 `beq ph$18252`
  ph$1823c[f]  lda   RELOAD  `lda $e2,X`（血统断）
  ph$1823e[f]  and   RELOAD  `and #$c0`
  ph$18242[f]  bne   BRANCH  标志←CMP 分支 `bne ph$18252`
  ph$18246[f]  lda   RELOAD  `lda $e2,X`
  ph$18248[f]  and   RELOAD  `and #$3`
  ph$1824a[f]  beq   BRANCH  标志←and 分支 `beq ph$1824e`
  ph$1824e[f]  tya   RELOAD  `tya $ca20`
  ph$1824f[f]  jsr   OPACITY_CALL  `jsr $81ca`
  ph$1824e[t]  tya   RELOAD  `tya $ca20`
  ph$1824f[t]  jsr   OPACITY_CALL  `jsr $81ca`
  ph$18252[t]  rts   END  `rts $df20`
  ph$18252[t]  rts   END  `rts $df20`
```

### ph$18256 `lda $042e,X` @window_state35_8253（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$18259      and   MASK  and #$c0
  ph$1825b      beq   BRANCH  标志←MASK 分支 `beq ph$1827c`
  ph$1825f[f]  lda   RELOAD  `lda $0446,X`（血统断）
  ph$18262[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$18278`
  ph$18264[f]  lda   RELOAD  `lda $0325,X`
  ph$1826d[f]  beq   BRANCH  标志←CMP 分支 `beq ph$18276`
  ph$1826f[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$18278`
  ph$1827c[t]  rts   END  `rts $0202`
  ph$1827c[t]  rts   END  `rts $0202`
  ph$1827c[t]  rts   END  `rts $0202`
```

### ph$1825f `lda $0446,X` @window_state35_8253（INDEX_SLOT；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$18262      bmi   BRANCH  标志←READ 分支 `bmi ph$18278`
  ph$18264[f]  lda   RELOAD  `lda $0325,X`（血统断）
  ph$1826d[f]  beq   BRANCH  标志←CMP 分支 `beq ph$18276`
  ph$1826f[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$18278`
  ph$18274[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$18278`
  ph$1827c[t]  rts   END  `rts $0202`
  ph$1827c[t]  rts   END  `rts $0202`
  ph$1827c[t]  rts   END  `rts $0202`
```

### ph$18286 `lda $0446,X` @window_state3b_8286（INDEX_SLOT；读笔 341／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$18289      bmi   BRANCH  标志←READ 分支 `bmi ph$182c4`
  ph$1828b[f]  lda   RELOAD  `lda $042e,X`（血统断）
  ph$1828e[f]  and   RELOAD  `and #$c0`
  ph$18290[f]  beq   BRANCH  标志←and 分支 `beq ph$182c4`
  ph$18294[f]  beq   BRANCH  标志←CMP 分支 `beq ph$182ad`
  ph$18298[f]  asl   RELOAD  `asl #$a`
  ph$18299[f]  asl   RELOAD  `asl #$90`
  ph$1829a[f]  bcc   BRANCH  标志←asl 分支 `bcc ph$182ac`
  ph$182ad[t]  lda   RELOAD  `lda $e2,X`
  ph$182af[t]  and   RELOAD  `and #$3`
  ph$182b1[t]  beq   BRANCH  标志←and 分支 `beq ph$182c4`
  ph$182c4[t]  rts   END  `rts $0303`
  ph$182c4[t]  rts   END  `rts $0303`
```

### ph$1828b `lda $042e,X` @window_state3b_8286（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$1828e      and   MASK  and #$c0
  ph$18290      beq   BRANCH  标志←MASK 分支 `beq ph$182c4`
  ph$18292[f]  cmp   CMP  MASK:$c0 比对 #$c0
  ph$18294[f]  beq   BRANCH  标志←CMP 分支 `beq ph$182ad`
  ph$18298[f]  asl   RELOAD  `asl #$a`（血统断）
  ph$18299[f]  asl   RELOAD  `asl #$90`
  ph$1829a[f]  bcc   BRANCH  标志←asl 分支 `bcc ph$182ac`
  ph$1829c[f]  lda   RELOAD  `lda $55,X`
  ph$182a4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$182a8`
  ph$182ac[t]  rts   END  `rts $e2b5`
  ph$182ad[t]  lda   RELOAD  `lda $e2,X`（血统断）
  ph$182af[t]  and   RELOAD  `and #$3`
  ph$182b1[t]  beq   BRANCH  标志←and 分支 `beq ph$182c4`
  ph$182b3[f]  lda   RELOAD  `lda $55,X`
  ph$182bb[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$182c4`
  ph$182c4[t]  rts   END  `rts $0303`
  ph$182c4[t]  rts   END  `rts $0303`
```

### ph$182d3 `lda $042e,X` @state4f5x_classifier_82cb（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$182d6      and   MASK  and #$c0
  ph$182d8      beq   BRANCH  标志←MASK 分支 `beq ph$182f3`
  ph$182da[f]  bmi   BRANCH  标志←MASK 分支 `bmi ph$182f1`
  ph$182de[f]  bne   BRANCH  标志←MASK 分支 `bne ph$182f1`
  ph$182e0[f]  lda   RELOAD  `lda $042e,X`（血统断）
  ph$182e3[f]  and   RELOAD  `and #$c0`
  ph$182e5[f]  beq   BRANCH  标志←and 分支 `beq ph$182f3`
  ph$182f3[t]  rts   END  `rts $a660`
  ph$182f3[t]  rts   END  `rts $a660`
  ph$182f3[t]  rts   END  `rts $a660`
```

### ph$182e0 `lda $042e,X` @state4f5x_classifier_82cb（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$182e3      and   MASK  and #$c0
  ph$182e5      beq   BRANCH  标志←MASK 分支 `beq ph$182f3`
  ph$182e9[f]  lda   RELOAD  `lda $e2,X`（血统断）
  ph$182eb[f]  and   RELOAD  `and #$8`
  ph$182ed[f]  bne   BRANCH  标志←and 分支 `bne ph$182f1`
  ph$182f3[f]  rts   END  `rts $a660`
  ph$182f3[t]  rts   END  `rts $a660`
  ph$182f3[t]  rts   END  `rts $a660`
```

### ph$18376 `lda $0361,X` @base_delta_gated_8374（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$18379      and   MASK  and #$7
  ph$1837b      cmp   CMP  MASK:$7 比对 #$7
  ph$1837d      bne   BRANCH  标志←CMP 分支 `bne ph$18381`
  ph$18383[f]  tya   RELOAD  `tya $6518`（血统断）
  ph$18385[f]  adc   RELOAD  `adc $d2`
  ph$18389[f]  lda   RELOAD  `lda $d3`
  ph$1838b[f]  adc   RELOAD  `adc #$0`
  ph$1838f[f]  lda   RELOAD  `lda $29`
  ph$18392[f]  sbc   RELOAD  `sbc $2b`
  ph$18396[f]  lda   RELOAD  `lda $2a`
  ph$18398[f]  sbc   RELOAD  `sbc $2c`
  ph$1839c[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$183a4`
  ph$1839e[f]  jsr   OPACITY_CALL  `jsr $8727`
  ph$183a4[t]  rts   END  `rts $d0a5`
  ph$18383[t]  tya   RELOAD  `tya $6518`（血统断）
  ph$18385[t]  adc   RELOAD  `adc $d2`
  ph$18389[t]  lda   RELOAD  `lda $d3`
  ph$1838b[t]  adc   RELOAD  `adc #$0`
  ph$1838f[t]  lda   RELOAD  `lda $29`
  ph$18392[t]  sbc   RELOAD  `sbc $2b`
  ph$18396[t]  lda   RELOAD  `lda $2a`
  ph$18398[t]  sbc   RELOAD  `sbc $2c`
  ph$1839c[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$183a4`
  ph$1839e[f]  jsr   OPACITY_CALL  `jsr $8727`
  ph$183a4[t]  rts   END  `rts $d0a5`
```

### ph$183c1 `lda $0369,X` @pos_sub_gated_83c1（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$183c4      bpl   BRANCH  标志←READ 分支 `bpl ph$183d4`
  ph$183c6[f]  lda   RELOAD  `lda $ad,X`（血统断）
  ph$183c9[f]  sbc   RELOAD  `sbc $2d`
  ph$183cd[f]  lda   RELOAD  `lda $b6,X`
  ph$183cf[f]  sbc   RELOAD  `sbc $2e`
  ph$183d3[f]  rts   END  `rts $92b5`
```

### ph$183e8 `lda $0361,X` @pos_add_dispatch_83e2（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$183eb      and   MASK  and #$7
  ph$183ed      cmp   CMP  MASK:$7 比对 #$7
  ph$183ef      beq   BRANCH  标志←CMP 分支 `beq ph$18417`
  ph$183f1[f]  lda   RELOAD  `lda $0369,X`（血统断）
  ph$183f4[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$18404`
  ph$183f6[f]  lda   RELOAD  `lda $ad,X`
  ph$183f9[f]  adc   RELOAD  `adc $2d`
  ph$183fd[f]  lda   RELOAD  `lda $b6,X`
  ph$183ff[f]  adc   RELOAD  `adc $2e`
  ph$18403[f]  rts   END  `rts $92b5`
```

### ph$183f1 `lda $0369,X` @pos_add_dispatch_83e2（WIDE_X；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$183f4      bpl   BRANCH  标志←READ 分支 `bpl ph$18404`
  ph$183f6[f]  lda   RELOAD  `lda $ad,X`（血统断）
  ph$183f9[f]  adc   RELOAD  `adc $2d`
  ph$183fd[f]  lda   RELOAD  `lda $b6,X`
  ph$183ff[f]  adc   RELOAD  `adc $2e`
  ph$18403[f]  rts   END  `rts $92b5`
```

### ph$18422 `lda $0432,X` @countdown_tick_8422（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$18425      beq   BRANCH  标志←READ 分支 `beq ph$1842a`
  ph$1842a[f]  rts   END  `rts $2ebd`
  ph$1842a[t]  rts   END  `rts $2ebd`
```

### ph$18427 `dec $0432,X` @countdown_tick_8422（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$18427      dec   RMW_INPLACE  就地读-改-写，值不进 A（`dec $0432,X`）
```

### ph$1842b `lda $042e,X` @slot_target_gate_842b（WIDE_X；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$1842e      and   MASK  and #$c0
  ph$18430      bne   BRANCH  标志←MASK 分支 `bne ph$18435`
  ph$18432[f]  jmp   END  `jmp $84b7`
```

### ph$18439 `lda $042c,X` @slot_type_check_8435（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$5,#$1

```
  ph$1843c      cmp   CMP  RAW 比对 #$5
  ph$1843e      beq   BRANCH  标志←CMP 分支 `beq ph$1844c`
  ph$18440[f]  cmp   CMP  RAW 比对 #$1
  ph$18442[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1844c`
  ph$18444[f]  lda   RELOAD  `lda $43,X`（血统断）
  ph$18446[f]  and   RELOAD  `and #$7f`
  ph$1844a[f]  bne   BRANCH  标志←CMP 分支 `bne ph$18456`
  ph$1844c[f]  lda   RELOAD  `lda #$6`
  ph$18450[f]  lda   RELOAD  `lda #$0`
  ph$18455[f]  rts   END  `rts $08a9`
  ph$18456[t]  lda   RELOAD  `lda #$8`
  ph$18458[t]  jsr   OPACITY_CALL  `jsr $81ca`
  ph$1844c[t]  lda   RELOAD  `lda #$6`（血统断）
  ph$18450[t]  lda   RELOAD  `lda #$0`
  ph$18455[t]  rts   END  `rts $08a9`
  ph$1844c[t]  lda   RELOAD  `lda #$6`（血统断）
  ph$18450[t]  lda   RELOAD  `lda #$0`
  ph$18455[t]  rts   END  `rts $08a9`
```

### ph$1846f `lda $0446,X` @slot_selector_a_845c（INDEX_SLOT；读笔 115／读到 1 0）
标签 GATE_BIT7:bpl + MASK_OTHER

```
  ph$18472      bpl   BRANCH  标志←READ 分支 `bpl ph$184af`
  ph$18474[f]  and   MASK  and #$f
  ph$18476[f]  cmp   CMP  MASK:$f 比对 #$4
  ph$18478[f]  bne   BRANCH  标志←CMP 分支 `bne ph$184af`
  ph$1847c[f]  jmp   END  `jmp $84af`
  ph$184b1[t]  lda   RELOAD  `lda #$5`（血统断）
  ph$184b6[t]  rts   END  `rts $2cbd`
  ph$184b1[t]  lda   RELOAD  `lda #$5`（血统断）
  ph$184b6[t]  rts   END  `rts $2cbd`
```

### ph$18496 `lda $0446,X` @slot_selector_a_845c（INDEX_SLOT；读笔 113／读到 1 0）
标签 GATE_BIT7:bpl + MASK_7F + LOW7_CMP:#$2 + LOW7_AS_INDEX:$84c0 + STORE_VIA_INDEX

```
  ph$18499      bpl   BRANCH  标志←READ 分支 `bpl ph$184af`
  ph$1849d[f]  and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$1849f[f]  tax   CARRY  X←LOW7
  ph$184a0[f]  lda   TABLE_INDEX  X←LOW7 索引 表@$84c0（`lda $84c0,X`）
  ph$184a0[f]  lda   RELOAD  `lda $84c0,X`（血统断）
  ph$184a3[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$184ad`
  ph$184a7[f]  cpx   CMP  LOW7 比对 #$2
  ph$184a9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$184ad`
  ph$184af[f]  sty   STORE_INDEX  地址←X←LOW7 写回 表@$43（`sty $43,X`）
  ph$184b1[f]  lda   RELOAD  `lda #$5`
  ph$184b3[f]  sta   STORE_INDEX  地址←X←LOW7 写回 表@$430（`sta $0430,X`）
  ph$184b6[f]  rts   END  `rts $2cbd`
  ph$184af[t]  sty   STORE_INDEX  地址←X←LOW7 写回 表@$43（`sty $43,X`）
  ph$184b1[t]  lda   RELOAD  `lda #$5`
  ph$184b3[t]  sta   STORE_INDEX  地址←X←LOW7 写回 表@$430（`sta $0430,X`）
  ph$184b6[t]  rts   END  `rts $2cbd`
  ph$184af[t]  sty   STORE_INDEX  地址←X←LOW7 写回 表@$43（`sty $43,X`）
  ph$184b1[t]  lda   RELOAD  `lda #$5`
  ph$184b3[t]  sta   STORE_INDEX  地址←X←LOW7 写回 表@$430（`sta $0430,X`）
  ph$184b6[t]  rts   END  `rts $2cbd`
  ph$184b1[t]  lda   RELOAD  `lda #$5`（血统断）
  ph$184b6[t]  rts   END  `rts $2cbd`
```

### ph$184b7 `lda $042c,X` @slot_active_gate_84b7（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$184ba      beq   BRANCH  标志←READ 分支 `beq ph$184bf`
  ph$184bc[f]  jsr   OPACITY_CALL  `jsr $85aa`（血统带进 callee）
  ph$184bf[t]  rts   END  `rts $0000`
```

### ph$184c6 `lda $0446,X` @slot_classify_lo_84c6（INDEX_SLOT；读笔 233／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$184c9      bmi   BRANCH  标志←READ 分支 `bmi ph$1851a`
  ph$184cb[f]  lda   RELOAD  `lda #$4`（血统断）
  ph$184d1[f]  jsr   OPACITY_CALL  `jsr $85f9`
  ph$1851b[t]  rts   END  `rts $0000`
```

### ph$1853c `lda $0446,X` @slot_classify_mid_853c（INDEX_SLOT；读笔 118／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$1853f      bmi   BRANCH  标志←READ 分支 `bmi ph$18562`
  ph$18541[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$18547[f]  jsr   OPACITY_CALL  `jsr $85f9`
  ph$18563[t]  rts   END  `rts $00a9`
```

### ph$185aa `lda $042c,X` @slot_engage_85aa（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1,#$5

```
  ph$185ad      cmp   CMP  RAW 比对 #$1
  ph$185af      beq   BRANCH  标志←CMP 分支 `beq ph$185f7`
  ph$185b1[f]  cmp   CMP  RAW 比对 #$5
  ph$185b3[f]  beq   BRANCH  标志←CMP 分支 `beq ph$185f7`
  ph$185b5[f]  lda   RELOAD  `lda $0446,X`（血统断）
  ph$185b8[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$185f7`
  ph$185ba[f]  lda   RELOAD  `lda #$2`
  ph$185c0[f]  jsr   OPACITY_CALL  `jsr $85f9`
  ph$185f8[t]  rts   END  `rts $3bc4`
  ph$185f8[t]  rts   END  `rts $3bc4`
  ph$185f8[t]  rts   END  `rts $3bc4`
```

### ph$185b5 `lda $0446,X` @slot_engage_85aa（INDEX_SLOT；读笔 2010／读到 1 0）
标签 GATE_BIT7:bmi

```
  ph$185b8      bmi   BRANCH  标志←READ 分支 `bmi ph$185f7`
  ph$185ba[f]  lda   RELOAD  `lda #$2`（血统断）
  ph$185c0[f]  jsr   OPACITY_CALL  `jsr $85f9`
  ph$185f8[t]  rts   END  `rts $3bc4`
```

### ph$1870d `ora ($2,X)` @slot_flag_c0_86fd（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$1870d      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($2,X)`）
```

### ph$1874b `lda $0359,X` @script_nudge_gate_8739（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$a

```
  ph$1874e      cmp   CMP  RAW 比对 #$a
  ph$18750      beq   BRANCH  标志←CMP 分支 `beq ph$18781`
  ph$18753[f]  sbc   RELOAD  `sbc #$18`（血统断）
  ph$18756[f]  lda   RELOAD  `lda #$1`
  ph$1875a[f]  lda   RELOAD  `lda $8782,Y`
  ph$1875d[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$18761`
  ph$18761[f]  lda   RELOAD  `lda $065f`
  ph$18764[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$18774`
  ph$18766[f]  lda   RELOAD  `lda $77,X`
  ph$18769[f]  adc   RELOAD  `adc $19`
  ph$1876d[f]  lda   RELOAD  `lda $80,X`
  ph$1876f[f]  adc   RELOAD  `adc #$0`
  ph$18773[f]  rts   END  `rts $77b5`
  ph$18774[t]  lda   RELOAD  `lda $77,X`
  ph$18777[t]  sbc   RELOAD  `sbc $19`
  ph$1877b[t]  lda   RELOAD  `lda $80,X`
  ph$1877d[t]  sbc   RELOAD  `sbc #$0`
  ph$18781[t]  rts   END  `rts $0100`
  ph$18761[t]  lda   RELOAD  `lda $065f`
  ph$18764[t]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$18774`
  ph$18766[f]  lda   RELOAD  `lda $77,X`
  ph$18769[f]  adc   RELOAD  `adc $19`
  ph$1876d[f]  lda   RELOAD  `lda $80,X`
  ph$1876f[f]  adc   RELOAD  `adc #$0`
  ph$18773[f]  rts   END  `rts $77b5`
  ph$18774[t]  lda   RELOAD  `lda $77,X`
  ph$18777[t]  sbc   RELOAD  `sbc $19`
  ph$1877b[t]  lda   RELOAD  `lda $80,X`
  ph$1877d[t]  sbc   RELOAD  `sbc #$0`
  ph$18781[t]  rts   END  `rts $0100`
  ph$18781[t]  rts   END  `rts $0100`
```

### ph$18783 `ora ($1,X)` @script_nudge_gate_8739（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$18783      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
```

### ph$188ce `lda ($2b),Y` @rec_eq4_88c9（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$d0

```
  ph$188d0      cmp   CMP  RAW 比对 $d0
  ph$188d2      bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188d5[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$188d9[f]  bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188dc[f]  lda   RELOAD  `lda ($2b),Y`
  ph$188e0[f]  bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188e3[f]  lda   RELOAD  `lda ($2b),Y`
  ph$188e7[f]  bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188ef[t]  rts   END  `rts $d520`
  ph$188ef[t]  rts   END  `rts $d520`
  ph$188ef[t]  rts   END  `rts $d520`
```

### ph$188d5 `lda ($2b),Y` @rec_eq4_88c9（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$d1

```
  ph$188d7      cmp   CMP  RAW 比对 $d1
  ph$188d9      bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188dc[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$188e0[f]  bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188e3[f]  lda   RELOAD  `lda ($2b),Y`
  ph$188e7[f]  bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188ec[f]  jsr   OPACITY_CALL  `jsr $8f18`
  ph$188ef[t]  rts   END  `rts $d520`
  ph$188ef[t]  rts   END  `rts $d520`
  ph$188ef[t]  rts   END  `rts $d520`
```

### ph$188dc `lda ($2b),Y` @rec_eq4_88c9（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$d2

```
  ph$188de      cmp   CMP  RAW 比对 $d2
  ph$188e0      bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188e3[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$188e7[f]  bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188ec[f]  jsr   OPACITY_CALL  `jsr $8f18`
  ph$188ef[t]  rts   END  `rts $d520`
  ph$188ef[t]  rts   END  `rts $d520`
```

### ph$188e3 `lda ($2b),Y` @rec_eq4_88c9（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$d3

```
  ph$188e5      cmp   CMP  RAW 比对 $d3
  ph$188e7      bne   BRANCH  标志←CMP 分支 `bne ph$188ef`
  ph$188ec[f]  jsr   OPACITY_CALL  `jsr $8f18`（血统带进 callee）
  ph$188ef[t]  rts   END  `rts $d520`
```

### ph$188f5 `lda ($2b),Y` @script_flag_dispatch_88f0（ALIAS；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$188f9      and   MASK  and #$c0
  ph$188fb      beq   BRANCH  标志←MASK 分支 `beq ph$1891a`
  ph$188ff[f]  cmp   CMP  MASK:$c0 比对 #$c0
  ph$18901[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1890a`
  ph$18903[f]  jsr   OPACITY_CALL  `jsr $8945`（血统带进 callee）
  ph$1890a[t]  cmp   CMP  MASK:$c0 比对 #$80
  ph$1890c[t]  bne   BRANCH  标志←CMP 分支 `bne ph$18915`
  ph$1890e[f]  jsr   OPACITY_CALL  `jsr $8958`（血统带进 callee）
  ph$18915[t]  jsr   OPACITY_CALL  `jsr $8974`（血统带进 callee）
  ph$1891a[t]  pla   RELOAD  `pla $0c29`（血统断）
  ph$1891b[t]  and   RELOAD  `and #$c`
  ph$1891d[t]  beq   BRANCH  标志←and 分支 `beq ph$1893c`
  ph$18923[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1892c`
  ph$18925[f]  jsr   OPACITY_CALL  `jsr $8945`
  ph$1892e[t]  bne   BRANCH  标志←CMP 分支 `bne ph$18937`
  ph$1893f[t]  jsr   OPACITY_CALL  `jsr $8f18`
```

### ph$18945 `lda ($2b),Y` @cmp_pair_8945（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:cmp $d0,X

```
  ph$18947      cmp   CMP  RAW 比对 cmp $d0,X
  ph$18949      bne   BRANCH  标志←CMP 分支 `bne ph$18956`
  ph$1894d[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$18951[f]  bne   BRANCH  标志←CMP 分支 `bne ph$18956`
  ph$18955[f]  rts   END  `rts $6018`
  ph$18957[t]  rts   END  `rts $d0b5`
  ph$18957[t]  rts   END  `rts $d0b5`
```

### ph$1894d `lda ($2b),Y` @cmp_pair_8945（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:cmp $d1,X

```
  ph$1894f      cmp   CMP  RAW 比对 cmp $d1,X
  ph$18951      bne   BRANCH  标志←CMP 分支 `bne ph$18956`
  ph$18955[f]  rts   END  `rts $6018`
  ph$18957[t]  rts   END  `rts $d0b5`
```

### ph$1895b `sbc ($2b),Y` @cmp_pair_ind_y_8958（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1895b      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2b),Y`）
  ph$18961      lda   RELOAD  `lda $d0,X`（血统断）
  ph$18963      sbc   RELOAD  `sbc ($2b),Y`
  ph$18965      bcc   BRANCH  标志←sbc 分支 `bcc ph$1896a`
  ph$18969[f]  rts   END  `rts $9020`
```

### ph$18963 `sbc ($2b),Y` @cmp_pair_ind_y_8958（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$18963      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2b),Y`）
  ph$18965      bcc   BRANCH  标志←READ 分支 `bcc ph$1896a`
  ph$18969[f]  rts   END  `rts $9020`
```

### ph$18974 `lda ($2b),Y` @cmp16_ge_8974（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18977      sbc   RELOAD  `sbc $d0,X`（血统断）
  ph$1897d      lda   RELOAD  `lda ($2b),Y`
  ph$1897f      sbc   RELOAD  `sbc $d0,X`
  ph$18981      bcc   BRANCH  标志←sbc 分支 `bcc ph$18986`
  ph$18985[f]  rts   END  `rts $9020`
  ph$18986[t]  jsr   OPACITY_CALL  `jsr $8990`
```

### ph$1897d `lda ($2b),Y` @cmp16_ge_8974（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1897f      sbc   RELOAD  `sbc $d0,X`（血统断）
  ph$18981      bcc   BRANCH  标志←sbc 分支 `bcc ph$18986`
  ph$18985[f]  rts   END  `rts $9020`
  ph$18986[t]  jsr   OPACITY_CALL  `jsr $8990`
```

### ph$189a5 `lda ($2b),Y` @slot_advance_flag_89a1（ALIAS；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$189a9      bne   BRANCH  标志←CMP 分支 `bne ph$189b1`
  ph$189ab[f]  and   MASK  and #$20
  ph$189ad[f]  beq   BRANCH  标志←MASK 分支 `beq ph$189c4`
  ph$189af[f]  bne   BRANCH  标志←MASK 分支 `bne ph$189b5`
  ph$189b1[f]  and   MASK  and #$2
  ph$189b3[f]  beq   BRANCH  标志←MASK 分支 `beq ph$189c4`
  ph$189b7[t]  lda   RELOAD  `lda $d0,X`（血统断）
  ph$189ba[t]  adc   RELOAD  `adc #$1`
  ph$189be[t]  lda   RELOAD  `lda $d1,X`
  ph$189c0[t]  adc   RELOAD  `adc #$0`
  ph$189c4[t]  rts   END  `rts $3384`
  ph$189c4[t]  rts   END  `rts $3384`
  ph$189b1[t]  and   MASK  and #$2
  ph$189b3[t]  beq   BRANCH  标志←MASK 分支 `beq ph$189c4`
  ph$189b7[f]  lda   RELOAD  `lda $d0,X`（血统断）
  ph$189ba[f]  adc   RELOAD  `adc #$1`
  ph$189be[f]  lda   RELOAD  `lda $d1,X`
  ph$189c0[f]  adc   RELOAD  `adc #$0`
  ph$189c4[f]  rts   END  `rts $3384`
  ph$189c4[t]  rts   END  `rts $3384`
```

### ph$189c9 `lda ($2b),Y` @sub16_step_89c5（ALIAS；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$189cd      bne   BRANCH  标志←CMP 分支 `bne ph$189d5`
  ph$189cf[f]  and   MASK  and #$20
  ph$189d1[f]  beq   BRANCH  标志←MASK 分支 `beq ph$189e8`
  ph$189d3[f]  bne   BRANCH  标志←MASK 分支 `bne ph$189d9`
  ph$189d5[f]  and   MASK  and #$2
  ph$189d7[f]  beq   BRANCH  标志←MASK 分支 `beq ph$189e8`
  ph$189db[t]  lda   RELOAD  `lda $d0,X`（血统断）
  ph$189de[t]  sbc   RELOAD  `sbc #$1`
  ph$189e2[t]  lda   RELOAD  `lda $d1,X`
  ph$189e4[t]  sbc   RELOAD  `sbc #$0`
  ph$189e8[t]  rts   END  `rts $fead`
  ph$189e8[t]  rts   END  `rts $fead`
  ph$189d5[t]  and   MASK  and #$2
  ph$189d7[t]  beq   BRANCH  标志←MASK 分支 `beq ph$189e8`
  ph$189db[f]  lda   RELOAD  `lda $d0,X`（血统断）
  ph$189de[f]  sbc   RELOAD  `sbc #$1`
  ph$189e2[f]  lda   RELOAD  `lda $d1,X`
  ph$189e4[f]  sbc   RELOAD  `sbc #$0`
  ph$189e8[f]  rts   END  `rts $fead`
  ph$189e8[t]  rts   END  `rts $fead`
```

### ph$18a16 `lda ($2b),Y` @mode34_89f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$18a18      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$18a1a      sta   STORE  BIT7SET 写回 `sta $0480`
  ph$18a1d      lda   RELOAD  `lda #$80`（血统断）
  ph$18a22      lda   RELOAD  `lda $34`
  ph$18a24      ora   RELOAD  `ora #$20`
  ph$18a28      rts   END  `rts $2520`
```

### ph$18a3f `lda ($2b),Y` @mode34_89f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$18a41      sta   STORE  RAW 写回 `sta $c1,X`
  ph$18a46      jsr   OPACITY_CALL  `jsr $92f7`（血统带进 callee）
```

### ph$18a5a `lda ($2b),Y` @mode34_89f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$18a5c      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$18a5e      sta   STORE  BIT7SET 写回 `sta $0480`
  ph$18a61      lda   RELOAD  `lda #$3`（血统断）
  ph$18a66      rts   END  `rts $34a5`
```

### ph$18a7d `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18a7f      asl   RELOAD  `asl #$90`（血统断）
  ph$18a80      bcc   BRANCH  标志←asl 分支 `bcc ph$18a83`
  ph$18a84[f]  asl   RELOAD  `asl #$10`
  ph$18a85[f]  bpl   BRANCH  标志←asl 分支 `bpl ph$18a88`
  ph$18a88[f]  txa   RELOAD  `txa $6d18`
  ph$18a8a[f]  adc   RELOAD  `adc $0426`
  ph$18a8e[f]  pla   RELOAD  `pla $b1aa`
  ph$18a90[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18a93[f]  sbc   RELOAD  `sbc #$20`
  ph$18a98[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18a9a[f]  sbc   RELOAD  `sbc #$0`
  ph$18a9e[f]  lda   RELOAD  `lda $d0`
  ph$18aa1[f]  sbc   RELOAD  `sbc $fc`
  ph$18aa3[f]  lda   RELOAD  `lda $d1`
  ph$18aa5[f]  sbc   RELOAD  `sbc $fd`
  ph$18aa7[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$18b10`
  ph$18aaa[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18aad[f]  adc   RELOAD  `adc #$20`
  ph$18ab2[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ab4[f]  adc   RELOAD  `adc #$0`
  ph$18ab8[f]  lda   RELOAD  `lda $d0`
  ph$18abb[f]  adc   RELOAD  `adc #$ff`
  ph$18abf[f]  lda   RELOAD  `lda $d1`
  ph$18ac1[f]  adc   RELOAD  `adc #$0`
  ph$18ac5[f]  lda   RELOAD  `lda $fe`
  ph$18ac8[f]  sbc   RELOAD  `sbc $fc`
  ph$18aca[f]  lda   RELOAD  `lda $ff`
  ph$18acc[f]  sbc   RELOAD  `sbc $fd`
  ph$18ace[f]        BUDGET_STOP  预算 48 用尽
  ph$18b11[t]  rts   END  `rts $d520`
  ph$18a88[t]  txa   RELOAD  `txa $6d18`
  ph$18a8a[t]  adc   RELOAD  `adc $0426`
  ph$18a8e[t]  pla   RELOAD  `pla $b1aa`
  ph$18a90[t]  lda   RELOAD  `lda ($2b),Y`
  ph$18a93[t]  sbc   RELOAD  `sbc #$20`
  ph$18a98[t]  lda   RELOAD  `lda ($2b),Y`
  ph$18a9a[t]  sbc   RELOAD  `sbc #$0`
  ph$18a9e[t]  lda   RELOAD  `lda $d0`
  ph$18aa1[t]  sbc   RELOAD  `sbc $fc`
  ph$18aa3[t]  lda   RELOAD  `lda $d1`
  ph$18aa5[t]  sbc   RELOAD  `sbc $fd`
  ph$18aa7[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$18b10`
  ph$18aaa[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18aad[f]  adc   RELOAD  `adc #$20`
  ph$18ab2[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ab4[f]  adc   RELOAD  `adc #$0`
  ph$18ab8[f]  lda   RELOAD  `lda $d0`
  ph$18abb[f]  adc   RELOAD  `adc #$ff`
  ph$18abf[f]  lda   RELOAD  `lda $d1`
  ph$18ac1[f]  adc   RELOAD  `adc #$0`
  ph$18ac5[f]  lda   RELOAD  `lda $fe`
  ph$18ac8[f]  sbc   RELOAD  `sbc $fc`
  ph$18aca[f]  lda   RELOAD  `lda $ff`
  ph$18acc[f]  sbc   RELOAD  `sbc $fd`
  ph$18ace[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18b11[t]  rts   END  `rts $d520`
  ph$18a84[t]  asl   RELOAD  `asl #$10`
  ph$18a85[t]  bpl   BRANCH  标志←asl 分支 `bpl ph$18a88`
  ph$18a88[f]  txa   RELOAD  `txa $6d18`
  ph$18a8a[f]  adc   RELOAD  `adc $0426`
  ph$18a8e[f]  pla   RELOAD  `pla $b1aa`
  ph$18a90[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18a93[f]  sbc   RELOAD  `sbc #$20`
  ph$18a98[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18a9a[f]  sbc   RELOAD  `sbc #$0`
  ph$18a9e[f]  lda   RELOAD  `lda $d0`
  ph$18aa1[f]  sbc   RELOAD  `sbc $fc`
  ph$18aa3[f]  lda   RELOAD  `lda $d1`
  ph$18aa5[f]  sbc   RELOAD  `sbc $fd`
  ph$18aa7[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$18b10`
  ph$18aaa[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18aad[f]  adc   RELOAD  `adc #$20`
  ph$18ab2[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ab4[f]  adc   RELOAD  `adc #$0`
  ph$18ab8[f]  lda   RELOAD  `lda $d0`
  ph$18abb[f]  adc   RELOAD  `adc #$ff`
  ph$18abf[f]  lda   RELOAD  `lda $d1`
  ph$18ac1[f]  adc   RELOAD  `adc #$0`
  ph$18ac5[f]  lda   RELOAD  `lda $fe`
  ph$18ac8[f]  sbc   RELOAD  `sbc $fc`
  ph$18aca[f]  lda   RELOAD  `lda $ff`
  ph$18acc[f]  sbc   RELOAD  `sbc $fd`
  ph$18ace[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18b11[t]  rts   END  `rts $d520`
  ph$18a88[t]  txa   RELOAD  `txa $6d18`
  ph$18a8a[t]  adc   RELOAD  `adc $0426`
  ph$18a8e[t]  pla   RELOAD  `pla $b1aa`
  ph$18a90[t]  lda   RELOAD  `lda ($2b),Y`
  ph$18a93[t]  sbc   RELOAD  `sbc #$20`
  ph$18a98[t]  lda   RELOAD  `lda ($2b),Y`
  ph$18a9a[t]  sbc   RELOAD  `sbc #$0`
  ph$18a9e[t]  lda   RELOAD  `lda $d0`
  ph$18aa1[t]  sbc   RELOAD  `sbc $fc`
  ph$18aa3[t]  lda   RELOAD  `lda $d1`
  ph$18aa5[t]  sbc   RELOAD  `sbc $fd`
  ph$18aa7[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$18b10`
  ph$18aaa[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18aad[f]  adc   RELOAD  `adc #$20`
  ph$18ab2[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ab4[f]  adc   RELOAD  `adc #$0`
  ph$18ab8[f]  lda   RELOAD  `lda $d0`
  ph$18abb[f]  adc   RELOAD  `adc #$ff`
  ph$18abf[f]  lda   RELOAD  `lda $d1`
  ph$18ac1[f]  adc   RELOAD  `adc #$0`
  ph$18ac5[f]  lda   RELOAD  `lda $fe`
  ph$18ac8[f]  sbc   RELOAD  `sbc $fc`
  ph$18aca[f]  lda   RELOAD  `lda $ff`
  ph$18acc[f]  sbc   RELOAD  `sbc $fd`
  ph$18ace[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18a90 `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18a93      sbc   RELOAD  `sbc #$20`（血统断）
  ph$18a98      lda   RELOAD  `lda ($2b),Y`
  ph$18a9a      sbc   RELOAD  `sbc #$0`
  ph$18a9e      lda   RELOAD  `lda $d0`
  ph$18aa1      sbc   RELOAD  `sbc $fc`
  ph$18aa3      lda   RELOAD  `lda $d1`
  ph$18aa5      sbc   RELOAD  `sbc $fd`
  ph$18aa7      bcs   BRANCH  标志←sbc 分支 `bcs ph$18b10`
  ph$18aaa[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18aad[f]  adc   RELOAD  `adc #$20`
  ph$18ab2[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ab4[f]  adc   RELOAD  `adc #$0`
  ph$18ab8[f]  lda   RELOAD  `lda $d0`
  ph$18abb[f]  adc   RELOAD  `adc #$ff`
  ph$18abf[f]  lda   RELOAD  `lda $d1`
  ph$18ac1[f]  adc   RELOAD  `adc #$0`
  ph$18ac5[f]  lda   RELOAD  `lda $fe`
  ph$18ac8[f]  sbc   RELOAD  `sbc $fc`
  ph$18aca[f]  lda   RELOAD  `lda $ff`
  ph$18acc[f]  sbc   RELOAD  `sbc $fd`
  ph$18ace[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18ad1[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ad6[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18adb[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ade[f]  adc   RELOAD  `adc $fc`
  ph$18ae3[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ae5[f]        BUDGET_STOP  预算 48 用尽
  ph$18b11[t]  rts   END  `rts $d520`
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18a98 `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18a9a      sbc   RELOAD  `sbc #$0`（血统断）
  ph$18a9e      lda   RELOAD  `lda $d0`
  ph$18aa1      sbc   RELOAD  `sbc $fc`
  ph$18aa3      lda   RELOAD  `lda $d1`
  ph$18aa5      sbc   RELOAD  `sbc $fd`
  ph$18aa7      bcs   BRANCH  标志←sbc 分支 `bcs ph$18b10`
  ph$18aaa[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18aad[f]  adc   RELOAD  `adc #$20`
  ph$18ab2[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ab4[f]  adc   RELOAD  `adc #$0`
  ph$18ab8[f]  lda   RELOAD  `lda $d0`
  ph$18abb[f]  adc   RELOAD  `adc #$ff`
  ph$18abf[f]  lda   RELOAD  `lda $d1`
  ph$18ac1[f]  adc   RELOAD  `adc #$0`
  ph$18ac5[f]  lda   RELOAD  `lda $fe`
  ph$18ac8[f]  sbc   RELOAD  `sbc $fc`
  ph$18aca[f]  lda   RELOAD  `lda $ff`
  ph$18acc[f]  sbc   RELOAD  `sbc $fd`
  ph$18ace[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18ad1[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ad6[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18adb[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ade[f]  adc   RELOAD  `adc $fc`
  ph$18ae3[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ae5[f]  adc   RELOAD  `adc $fd`
  ph$18ae9[f]  lda   RELOAD  `lda #$50`
  ph$18aec[f]  adc   RELOAD  `adc $fc`
  ph$18aee[f]        BUDGET_STOP  预算 48 用尽
  ph$18b11[t]  rts   END  `rts $d520`
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18aaa `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18aad      adc   RELOAD  `adc #$20`（血统断）
  ph$18ab2      lda   RELOAD  `lda ($2b),Y`
  ph$18ab4      adc   RELOAD  `adc #$0`
  ph$18ab8      lda   RELOAD  `lda $d0`
  ph$18abb      adc   RELOAD  `adc #$ff`
  ph$18abf      lda   RELOAD  `lda $d1`
  ph$18ac1      adc   RELOAD  `adc #$0`
  ph$18ac5      lda   RELOAD  `lda $fe`
  ph$18ac8      sbc   RELOAD  `sbc $fc`
  ph$18aca      lda   RELOAD  `lda $ff`
  ph$18acc      sbc   RELOAD  `sbc $fd`
  ph$18ace      bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18ad1[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ad6[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18adb[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ade[f]  adc   RELOAD  `adc $fc`
  ph$18ae3[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ae5[f]  adc   RELOAD  `adc $fd`
  ph$18ae9[f]  lda   RELOAD  `lda #$50`
  ph$18aec[f]  adc   RELOAD  `adc $fc`
  ph$18af0[f]  lda   RELOAD  `lda #$0`
  ph$18af2[f]  adc   RELOAD  `adc $fd`
  ph$18af6[f]  lda   RELOAD  `lda $d2`
  ph$18af9[f]  adc   RELOAD  `adc #$ff`
  ph$18afd[f]  lda   RELOAD  `lda $d3`
  ph$18aff[f]  adc   RELOAD  `adc #$0`
  ph$18b01[f]        BUDGET_STOP  预算 48 用尽
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18ab2 `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18ab4      adc   RELOAD  `adc #$0`（血统断）
  ph$18ab8      lda   RELOAD  `lda $d0`
  ph$18abb      adc   RELOAD  `adc #$ff`
  ph$18abf      lda   RELOAD  `lda $d1`
  ph$18ac1      adc   RELOAD  `adc #$0`
  ph$18ac5      lda   RELOAD  `lda $fe`
  ph$18ac8      sbc   RELOAD  `sbc $fc`
  ph$18aca      lda   RELOAD  `lda $ff`
  ph$18acc      sbc   RELOAD  `sbc $fd`
  ph$18ace      bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18ad1[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ad6[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18adb[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ade[f]  adc   RELOAD  `adc $fc`
  ph$18ae3[f]  lda   RELOAD  `lda ($2b),Y`
  ph$18ae5[f]  adc   RELOAD  `adc $fd`
  ph$18ae9[f]  lda   RELOAD  `lda #$50`
  ph$18aec[f]  adc   RELOAD  `adc $fc`
  ph$18af0[f]  lda   RELOAD  `lda #$0`
  ph$18af2[f]  adc   RELOAD  `adc $fd`
  ph$18af6[f]  lda   RELOAD  `lda $d2`
  ph$18af9[f]  adc   RELOAD  `adc #$ff`
  ph$18afd[f]  lda   RELOAD  `lda $d3`
  ph$18aff[f]  adc   RELOAD  `adc #$0`
  ph$18b03[f]  lda   RELOAD  `lda $fe`
  ph$18b06[f]  sbc   RELOAD  `sbc $fc`
  ph$18b08[f]  lda   RELOAD  `lda $ff`
  ph$18b0a[f]        BUDGET_STOP  预算 48 用尽
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18ad1 `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$18ad3      sta   STORE  RAW 写回 `sta $fc`
  ph$18ad6      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$18adb      lda   RELOAD  `lda ($2b),Y`
  ph$18ade      adc   RELOAD  `adc $fc`
  ph$18ae3      lda   RELOAD  `lda ($2b),Y`
  ph$18ae5      adc   RELOAD  `adc $fd`
  ph$18ae9      lda   RELOAD  `lda #$50`
  ph$18aec      adc   RELOAD  `adc $fc`
  ph$18af0      lda   RELOAD  `lda #$0`
  ph$18af2      adc   RELOAD  `adc $fd`
  ph$18af6      lda   RELOAD  `lda $d2`
  ph$18af9      adc   RELOAD  `adc #$ff`
  ph$18afd      lda   RELOAD  `lda $d3`
  ph$18aff      adc   RELOAD  `adc #$0`
  ph$18b03      lda   RELOAD  `lda $fe`
  ph$18b06      sbc   RELOAD  `sbc $fc`
  ph$18b08      lda   RELOAD  `lda $ff`
  ph$18b0a      sbc   RELOAD  `sbc $fd`
  ph$18b0c      bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18b0f[f]  rts   END  `rts $6018`
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18ad6 `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$18ad8      sta   STORE  RAW 写回 `sta $fd`
  ph$18adb      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$18ade      adc   RELOAD  `adc $fc`
  ph$18ae3      lda   RELOAD  `lda ($2b),Y`
  ph$18ae5      adc   RELOAD  `adc $fd`
  ph$18ae9      lda   RELOAD  `lda #$50`
  ph$18aec      adc   RELOAD  `adc $fc`
  ph$18af0      lda   RELOAD  `lda #$0`
  ph$18af2      adc   RELOAD  `adc $fd`
  ph$18af6      lda   RELOAD  `lda $d2`
  ph$18af9      adc   RELOAD  `adc #$ff`
  ph$18afd      lda   RELOAD  `lda $d3`
  ph$18aff      adc   RELOAD  `adc #$0`
  ph$18b03      lda   RELOAD  `lda $fe`
  ph$18b06      sbc   RELOAD  `sbc $fc`
  ph$18b08      lda   RELOAD  `lda $ff`
  ph$18b0a      sbc   RELOAD  `sbc $fd`
  ph$18b0c      bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18b0f[f]  rts   END  `rts $6018`
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18adb `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18ade      adc   RELOAD  `adc $fc`（血统断）
  ph$18ae3      lda   RELOAD  `lda ($2b),Y`
  ph$18ae5      adc   RELOAD  `adc $fd`
  ph$18ae9      lda   RELOAD  `lda #$50`
  ph$18aec      adc   RELOAD  `adc $fc`
  ph$18af0      lda   RELOAD  `lda #$0`
  ph$18af2      adc   RELOAD  `adc $fd`
  ph$18af6      lda   RELOAD  `lda $d2`
  ph$18af9      adc   RELOAD  `adc #$ff`
  ph$18afd      lda   RELOAD  `lda $d3`
  ph$18aff      adc   RELOAD  `adc #$0`
  ph$18b03      lda   RELOAD  `lda $fe`
  ph$18b06      sbc   RELOAD  `sbc $fc`
  ph$18b08      lda   RELOAD  `lda $ff`
  ph$18b0a      sbc   RELOAD  `sbc $fd`
  ph$18b0c      bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18b0f[f]  rts   END  `rts $6018`
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18ae3 `lda ($2b),Y` @geom_gate_8a6e（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18ae5      adc   RELOAD  `adc $fd`（血统断）
  ph$18ae9      lda   RELOAD  `lda #$50`
  ph$18aec      adc   RELOAD  `adc $fc`
  ph$18af0      lda   RELOAD  `lda #$0`
  ph$18af2      adc   RELOAD  `adc $fd`
  ph$18af6      lda   RELOAD  `lda $d2`
  ph$18af9      adc   RELOAD  `adc #$ff`
  ph$18afd      lda   RELOAD  `lda $d3`
  ph$18aff      adc   RELOAD  `adc #$0`
  ph$18b03      lda   RELOAD  `lda $fe`
  ph$18b06      sbc   RELOAD  `sbc $fc`
  ph$18b08      lda   RELOAD  `lda $ff`
  ph$18b0a      sbc   RELOAD  `sbc $fd`
  ph$18b0c      bcc   BRANCH  标志←sbc 分支 `bcc ph$18b10`
  ph$18b0f[f]  rts   END  `rts $6018`
  ph$18b11[t]  rts   END  `rts $d520`
```

### ph$18b17 `lda ($2b),Y` @slot_rec_load_8b12（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$18b19      sta   STORE  RAW 写回 `sta $c1,X`
  ph$18b1e      jsr   OPACITY_CALL  `jsr $92f7`（血统带进 callee）
```

### ph$18c64 `lda $0359,X` @boss_meter_8c5b（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1d

```
  ph$18c67      cmp   CMP  RAW 比对 #$1d
  ph$18c69      beq   BRANCH  标志←CMP 分支 `beq ph$18cbd`
  ph$18c6e[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$18c60`
  ph$18c70[f]  lda   RELOAD  `lda $065f`（血统断）
  ph$18c73[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$18c8f`
  ph$18c75[f]  lda   RELOAD  `lda $04a5`
  ph$18c7a[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$18cb9`
  ph$18c8f[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$18cac`
  ph$18c60[t]  lda   RELOAD  `lda $3c,X`（血统断）
  ph$18c62[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$18c6b`
  ph$18c64[f]  lda   RELOAD  `lda $0359,X`
  ph$18c69[f]  beq   BRANCH  标志←CMP 分支 `beq ph$18cbd`
  ph$18c6e[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$18c60`
  ph$18cbf[t]  lda   RELOAD  `lda $f5`（血统断）
  ph$18cc3[t]  beq   BRANCH  标志←CMP 分支 `beq ph$18ccb`
  ph$18cc5[f]  lda   RELOAD  `lda #$82`
  ph$18cca[f]  rts   END  `rts $fba9`
  ph$18ccb[t]  lda   RELOAD  `lda #$fb`
  ph$18ccd[t]  jsr   OPACITY_CALL  `jsr $fc20`
```

### ph$18ddb `lda $0432,X` @port_bump_8dd3（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$18ddf      adc   RELOAD  `adc #$2`（血统断）
  ph$18de3      bcc   BRANCH  标志←CMP 分支 `bcc ph$18de7`
  ph$18de5[f]  lda   RELOAD  `lda #$a`
  ph$18dea[f]  rts   END  `rts $77b5`
  ph$18dea[t]  rts   END  `rts $77b5`
```

### ph$18f43 `lda ($2b),Y` @script_cmd_dispatch_8f18（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$18f45      sta   STORE  RAW 写回 `sta $0424`
  ph$18f48      asl   RELOAD  `asl #$aa`（血统断）
  ph$18f4a      bcc   BRANCH  标志←asl 分支 `bcc ph$18f59`
  ph$18f4c[f]  lda   RELOAD  `lda $8fa5,X`
  ph$18f51[f]  lda   RELOAD  `lda $8fa6,X`
  ph$18f56[f]  jmp   END  `jmp $8f63`
  ph$18f59[t]  lda   RELOAD  `lda $8f6d,X`
  ph$18f5e[t]  lda   RELOAD  `lda $8f6e,X`
  ph$18f63[t]  lda   RELOAD  `lda #$8f`
  ph$18f66[t]  lda   RELOAD  `lda #$6b`
  ph$18f6c[t]  rts   END  `rts $8fa9`
```

### ph$19004 `lda ($2b),Y` @cmd_input_wait_8fdf（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19006      sta   STORE  RAW 写回 `sta $0425`
  ph$19009      beq   BRANCH  标志←READ 分支 `beq ph$1902e`
  ph$1900b[f]  txa   RELOAD  `txa $a248`（血统断）
  ph$1900f[f]  lda   RELOAD  `lda $3c`
  ph$19011[f]  and   RELOAD  `and $3d`
  ph$19013[f]  bmi   BRANCH  标志←and 分支 `bmi ph$19029`
  ph$19015[f]  lda   RELOAD  `lda $3c`
  ph$19017[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1901b`
  ph$1901b[f]  lda   RELOAD  `lda $0432,X`
  ph$1901e[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$19029`
  ph$1901b[t]  lda   RELOAD  `lda $0432,X`
  ph$1901e[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$19029`
  ph$19029[t]  pla   RELOAD  `pla $adaa`
  ph$1902b[t]  lda   RELOAD  `lda $0425`
  ph$1902e[t]  rts   END  `rts $0100`
  ph$1902e[t]  rts   END  `rts $0100`
```

### ph$1901b `lda $0432,X` @cmd_input_wait_8fdf（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$1901e      bne   BRANCH  标志←READ 分支 `bne ph$19029`
  ph$19023[f]  lda   RELOAD  `lda $902f,X`（血统断）
  ph$19029[f]  pla   RELOAD  `pla $adaa`
  ph$1902b[f]  lda   RELOAD  `lda $0425`
  ph$1902e[f]  rts   END  `rts $0100`
  ph$19029[t]  pla   RELOAD  `pla $adaa`（血统断）
  ph$1902b[t]  lda   RELOAD  `lda $0425`
  ph$1902e[t]  rts   END  `rts $0100`
```

### ph$19040 `lda ($2b),Y` @cmd_init_9039（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19042      sta   STORE  RAW 写回 `sta $0499`
  ph$19047      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1904d      rts   END  `rts $01a0`
```

### ph$19047 `lda ($2b),Y` @cmd_init_9039（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19049      sta   STORE  RAW 写回 `sta $c1,X`
  ph$1904b      sta   STORE  RAW 写回 `sta $c2,X`
  ph$1904d      rts   END  `rts $01a0`
```

### ph$19050 `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19052      sta   STORE  RAW 写回 `sta $04a8`
  ph$19056      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1905c      lda   RELOAD  `lda ($2b),Y`
  ph$19062      lda   RELOAD  `lda ($2b),Y`
  ph$19068      lda   RELOAD  `lda ($2b),Y`
  ph$1906e      lda   RELOAD  `lda ($2b),Y`
  ph$19074      lda   RELOAD  `lda ($2b),Y`
  ph$1907a      lda   RELOAD  `lda ($2b),Y`
  ph$19080      lda   RELOAD  `lda ($2b),Y`
  ph$19085      rts   END  `rts $5020`
```

### ph$19056 `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19058      sta   STORE  RAW 写回 `sta $04a9`
  ph$1905c      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19062      lda   RELOAD  `lda ($2b),Y`
  ph$19068      lda   RELOAD  `lda ($2b),Y`
  ph$1906e      lda   RELOAD  `lda ($2b),Y`
  ph$19074      lda   RELOAD  `lda ($2b),Y`
  ph$1907a      lda   RELOAD  `lda ($2b),Y`
  ph$19080      lda   RELOAD  `lda ($2b),Y`
  ph$19085      rts   END  `rts $5020`
```

### ph$1905c `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1905e      sta   STORE  RAW 写回 `sta $04aa`
  ph$19062      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19068      lda   RELOAD  `lda ($2b),Y`
  ph$1906e      lda   RELOAD  `lda ($2b),Y`
  ph$19074      lda   RELOAD  `lda ($2b),Y`
  ph$1907a      lda   RELOAD  `lda ($2b),Y`
  ph$19080      lda   RELOAD  `lda ($2b),Y`
  ph$19085      rts   END  `rts $5020`
```

### ph$19062 `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19064      sta   STORE  RAW 写回 `sta $04ab`
  ph$19068      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1906e      lda   RELOAD  `lda ($2b),Y`
  ph$19074      lda   RELOAD  `lda ($2b),Y`
  ph$1907a      lda   RELOAD  `lda ($2b),Y`
  ph$19080      lda   RELOAD  `lda ($2b),Y`
  ph$19085      rts   END  `rts $5020`
```

### ph$19068 `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1906a      sta   STORE  RAW 写回 `sta $04ac`
  ph$1906e      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19074      lda   RELOAD  `lda ($2b),Y`
  ph$1907a      lda   RELOAD  `lda ($2b),Y`
  ph$19080      lda   RELOAD  `lda ($2b),Y`
  ph$19085      rts   END  `rts $5020`
```

### ph$1906e `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19070      sta   STORE  RAW 写回 `sta $04ad`
  ph$19074      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1907a      lda   RELOAD  `lda ($2b),Y`
  ph$19080      lda   RELOAD  `lda ($2b),Y`
  ph$19085      rts   END  `rts $5020`
```

### ph$19074 `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19076      sta   STORE  RAW 写回 `sta $04ae`
  ph$1907a      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19080      lda   RELOAD  `lda ($2b),Y`
  ph$19085      rts   END  `rts $5020`
```

### ph$1907a `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1907c      sta   STORE  RAW 写回 `sta $04af`
  ph$19080      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19085      rts   END  `rts $5020`
```

### ph$19080 `lda ($2b),Y` @cmd_record9_load_904e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19082      sta   STORE  RAW 写回 `sta $04b0`
  ph$19085      rts   END  `rts $5020`
```

### ph$1909e `lda ($2b),Y` @cmd_stage_reset_9086（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$190a0      sta   STORE  RAW 写回 `sta $0427`
  ph$190a3      jsr   OPACITY_CALL  `jsr $904e`（血统带进 callee）
```

### ph$190cb `lda ($2b),Y` @cmd_count_load_90c9（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$190cd      sta   STORE  RAW 写回 `sta $0428`
  ph$190d0      rts   END  `rts $12a9`
```

### ph$19111 `lda ($2b),Y` @cmd_hint80_910a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19113      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$19115      sta   STORE  BIT7SET 写回 `sta $0480`
  ph$19118      lda   RELOAD  `lda #$80`（血统断）
  ph$1911d      rts   END  `rts $01a0`
```

### ph$19120 `lda ($2b),Y` @cmd_hint03_911e（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19122      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$19124      sta   STORE  BIT7SET 写回 `sta $0480`
  ph$19127      lda   RELOAD  `lda #$3`（血统断）
  ph$1912c      rts   END  `rts $36a5`
```

### ph$1924e `lda ($2b),Y` @cmd_snd_ind_924c（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$19250      jsr   OPACITY_CALL  `jsr $fc20`（血统带进 callee）
```

### ph$192eb `lda ($29),Y` @record_pair_fetch_92d5（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$192ed      sta   STORE  RAW 写回 `sta $2b`
  ph$192f0      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$192f4      pla   RELOAD  `pla $60aa`
  ph$192f6      rts   END  `rts $81a9`
```

### ph$192f0 `lda ($29),Y` @record_pair_fetch_92d5（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$192f2      sta   STORE  RAW 写回 `sta $2c`
  ph$192f4      pla   RELOAD  `pla $60aa`（血统断）
  ph$192f6      rts   END  `rts $81a9`
```

### ph$19321 `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19323      sta   STORE  RAW 写回 `sta $1a`
  ph$19328      bcc   BRANCH  标志←DERIVE 分支 `bcc ph$1936b`
  ph$1932a[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1932c[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1936a`
  ph$19331[f]  tya   RELOAD  `tya $2048`
  ph$19333[f]  jsr   OPACITY_CALL  `jsr $9400`
  ph$1936d[t]  bcc   BRANCH  标志←DERIVE 分支 `bcc ph$1937d`
  ph$1936f[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19375[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1937c`
  ph$1937f[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$1936d[t]  bcc   BRANCH  标志←DERIVE 分支 `bcc ph$1937d`
  ph$1936f[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19375[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1937c`
  ph$19377[f]  lda   RELOAD  `lda #$80`
  ph$1937f[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$1937f[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$1937f[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$19384[f]  jsr   OPACITY_CALL  `jsr $fc61`（血统带进 callee）
  ph$1938a[t]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19390[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19395[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939f[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a9[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193ae[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b9[t]  lda   RELOAD  `lda $0435`
  ph$193bc[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
```

### ph$1932a `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_BACK_RAW

```
  ph$1932c      beq   BRANCH  标志←READ 分支 `beq ph$1936a`
  ph$1932e[f]  sta   STORE  RAW 写回 `sta $0448,X`（落回本表）
  ph$19331[f]  tya   RELOAD  `tya $2048`（血统断）
  ph$19333[f]  jsr   OPACITY_CALL  `jsr $9400`
  ph$1936d[t]  bcc   BRANCH  标志←DERIVE 分支 `bcc ph$1937d`
  ph$1936f[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19375[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1937c`
  ph$19377[f]  lda   RELOAD  `lda #$80`
  ph$1937f[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$1937f[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$1937f[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$19384[f]  jsr   OPACITY_CALL  `jsr $fc61`（血统带进 callee）
  ph$1938a[t]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19390[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19395[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939f[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a9[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193ae[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b9[t]  lda   RELOAD  `lda $0435`
  ph$193bc[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
```

### ph$19342 `lda $0448,X` @slot_stream_spawn_92f7（INDEX_SLOT；读笔 4／读到 1 4）
标签 RAW_AS_INDEX:$851c + STORE_OUT

```
  ph$19345      sta   STORE  RAW 写回 `sta $00bf,Y`
  ph$19348      tay   CARRY  Y←RAW
  ph$19349      lda   TABLE_INDEX  Y←RAW 索引 表@$851c（`lda $851c,Y`）
  ph$19349      lda   RELOAD  `lda $851c,Y`（血统断）
  ph$1934c      ora   RELOAD  `ora #$80`
  ph$19351      pla   RELOAD  `pla $a9a8`
  ph$19353      lda   RELOAD  `lda #$82`
  ph$19358      lda   RELOAD  `lda #$20`
  ph$1935d      lda   RELOAD  `lda #$7f`
  ph$19362      tya   RELOAD  `tya $8009`
  ph$19363      ora   RELOAD  `ora #$80`
  ph$19368      pla   RELOAD  `pla $c8a8`
  ph$1936d      bcc   BRANCH  标志←DERIVE 分支 `bcc ph$1937d`
  ph$1936f[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19375[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1937c`
  ph$19377[f]  lda   RELOAD  `lda #$80`
  ph$1937f[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$19384[f]  jsr   OPACITY_CALL  `jsr $fc61`
  ph$1938a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19390[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19395[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939f[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a9[t]        BUDGET_STOP  预算 48 用尽
  ph$1937f[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$19384[f]  jsr   OPACITY_CALL  `jsr $fc61`
  ph$1938a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19390[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19395[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939f[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a9[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193ad[t]        BUDGET_STOP  预算 48 用尽
  ph$1937f[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$19384[f]  jsr   OPACITY_CALL  `jsr $fc61`
  ph$1938a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19390[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19395[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939f[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a9[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193ae[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b6[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1936f `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$7 + STORE_OUT

```
  ph$19371      sta   STORE  RAW 写回 `sta $45,X`
  ph$19373      cmp   CMP  RAW 比对 #$7
  ph$19375      bne   BRANCH  标志←CMP 分支 `bne ph$1937c`
  ph$19377[f]  lda   RELOAD  `lda #$80`（血统断）
  ph$1937f[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$19384[f]  jsr   OPACITY_CALL  `jsr $fc61`
  ph$1938a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19390[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19395[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939f[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a9[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193ae[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b9[t]  lda   RELOAD  `lda $0435`
  ph$193bc[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$1937f[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1938a`
  ph$19384[f]  jsr   OPACITY_CALL  `jsr $fc61`（血统带进 callee）
  ph$1938a[t]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19390[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19395[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939a[t]  lda   RELOAD  `lda ($2b),Y`
  ph$1939f[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193a9[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193ae[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b4[t]  lda   RELOAD  `lda ($2b),Y`
  ph$193b9[t]  lda   RELOAD  `lda $0435`
  ph$193bc[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
```

### ph$1938a `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1938c      sta   STORE  RAW 写回 `sta $035b,X`
  ph$19390      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19395      lda   RELOAD  `lda ($2b),Y`
  ph$1939a      lda   RELOAD  `lda ($2b),Y`
  ph$1939f      lda   RELOAD  `lda ($2b),Y`
  ph$193a4      lda   RELOAD  `lda ($2b),Y`
  ph$193a9      lda   RELOAD  `lda ($2b),Y`
  ph$193ae      lda   RELOAD  `lda ($2b),Y`
  ph$193b4      lda   RELOAD  `lda ($2b),Y`
  ph$193b9      lda   RELOAD  `lda $0435`
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$19390 `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19392      sta   STORE  RAW 写回 `sta $79,X`
  ph$19395      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1939a      lda   RELOAD  `lda ($2b),Y`
  ph$1939f      lda   RELOAD  `lda ($2b),Y`
  ph$193a4      lda   RELOAD  `lda ($2b),Y`
  ph$193a9      lda   RELOAD  `lda ($2b),Y`
  ph$193ae      lda   RELOAD  `lda ($2b),Y`
  ph$193b4      lda   RELOAD  `lda ($2b),Y`
  ph$193b9      lda   RELOAD  `lda $0435`
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$19395 `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19397      sta   STORE  RAW 写回 `sta $82,X`
  ph$1939a      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1939f      lda   RELOAD  `lda ($2b),Y`
  ph$193a4      lda   RELOAD  `lda ($2b),Y`
  ph$193a9      lda   RELOAD  `lda ($2b),Y`
  ph$193ae      lda   RELOAD  `lda ($2b),Y`
  ph$193b4      lda   RELOAD  `lda ($2b),Y`
  ph$193b9      lda   RELOAD  `lda $0435`
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$1939a `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1939c      sta   STORE  RAW 写回 `sta $94,X`
  ph$1939f      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$193a4      lda   RELOAD  `lda ($2b),Y`
  ph$193a9      lda   RELOAD  `lda ($2b),Y`
  ph$193ae      lda   RELOAD  `lda ($2b),Y`
  ph$193b4      lda   RELOAD  `lda ($2b),Y`
  ph$193b9      lda   RELOAD  `lda $0435`
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$1939f `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$193a1      sta   STORE  RAW 写回 `sta $9d,X`
  ph$193a4      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$193a9      lda   RELOAD  `lda ($2b),Y`
  ph$193ae      lda   RELOAD  `lda ($2b),Y`
  ph$193b4      lda   RELOAD  `lda ($2b),Y`
  ph$193b9      lda   RELOAD  `lda $0435`
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$193a4 `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$193a6      sta   STORE  RAW 写回 `sta $af,X`
  ph$193a9      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$193ae      lda   RELOAD  `lda ($2b),Y`
  ph$193b4      lda   RELOAD  `lda ($2b),Y`
  ph$193b9      lda   RELOAD  `lda $0435`
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$193a9 `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$193ab      sta   STORE  RAW 写回 `sta $b8,X`
  ph$193ae      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$193b4      lda   RELOAD  `lda ($2b),Y`
  ph$193b9      lda   RELOAD  `lda $0435`
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$193ae `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$193b0      sta   STORE  RAW 写回 `sta $006a,X`
  ph$193b4      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$193b9      lda   RELOAD  `lda $0435`
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$193b4 `lda ($2b),Y` @slot_stream_spawn_92f7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$193b6      sta   STORE  RAW 写回 `sta $0420,X`
  ph$193b9      lda   RELOAD  `lda $0435`（血统断）
  ph$193bc      bne   BRANCH  标志←LOAD 分支 `bne ph$193db`
  ph$193c1[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$193d5`
  ph$193c3[f]  lda   RELOAD  `lda $0420,X`
  ph$193ca[f]  pla   RELOAD  `pla $7d18`
  ph$193cc[f]  adc   RELOAD  `adc $0420,X`
  ph$193d2[f]  jmp   END  `jmp $93fb`
  ph$193d8[t]  jmp   END  `jmp $93fb`
  ph$193dd[t]  bne   BRANCH  标志←CMP 分支 `bne ph$193fb`
  ph$193df[f]  lda   RELOAD  `lda $0420,X`
  ph$193e4[f]  beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$193be `lsr $0420,X` @slot_stream_spawn_92f7（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$193be      lsr   RMW_INPLACE  就地读-改-写，值不进 A（`lsr $0420,X`）
```

### ph$193c3 `lda $0420,X` @slot_stream_spawn_92f7（WIDE_X；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$193ca      pla   RELOAD  `pla $7d18`（血统断）
  ph$193cc      adc   RELOAD  `adc $0420,X`
  ph$193d2      jmp   END  `jmp $93fb`
```

### ph$193c7 `lsr $0420,X` @slot_stream_spawn_92f7（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$193c7      lsr   RMW_INPLACE  就地读-改-写，值不进 A（`lsr $0420,X`）
```

### ph$193cc `adc $0420,X` @slot_stream_spawn_92f7（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:adc + STORE_OUT

```
  ph$193cc      adc   AT_READ  读数在读取指令本身里就地参与运算（adc `adc $0420,X`）
  ph$193cf      sta   STORE  COMBINE:adc 写回 `sta $0420,X`
  ph$193d2      jmp   END  `jmp $93fb`
```

### ph$193d5 `asl $0420,X` @slot_stream_spawn_92f7（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$193d5      asl   RMW_INPLACE  就地读-改-写，值不进 A（`asl $0420,X`）
```

### ph$193df `lda $0420,X` @slot_stream_spawn_92f7（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1

```
  ph$193e2      cmp   CMP  RAW 比对 #$1
  ph$193e4      beq   BRANCH  标志←CMP 分支 `beq ph$193fb`
  ph$193e6[f]  lda   RELOAD  `lda #$80`（血统断）
  ph$193e8[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193ee`
  ph$193ea[f]  lda   RELOAD  `lda #$1e`
  ph$193ec[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$193f0`
  ph$193ee[f]  lda   RELOAD  `lda #$6`
  ph$193f1[f]  adc   RELOAD  `adc $0420,X`
  ph$193f4[f]  bcc   BRANCH  标志←adc 分支 `bcc ph$193f8`
  ph$193f1[t]  adc   RELOAD  `adc $0420,X`
  ph$193f4[t]  bcc   BRANCH  标志←adc 分支 `bcc ph$193f8`
  ph$193ee[t]  lda   RELOAD  `lda #$6`
  ph$193f1[t]  adc   RELOAD  `adc $0420,X`
  ph$193f4[t]  bcc   BRANCH  标志←adc 分支 `bcc ph$193f8`
  ph$193f6[f]  lda   RELOAD  `lda #$ff`
  ph$193ff[f]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$193f1 `adc $0420,X` @slot_stream_spawn_92f7（WIDE_X；读笔 0／读到 1 0）
标签 AT_READ:adc + STORE_OUT

```
  ph$193f1      adc   AT_READ  读数在读取指令本身里就地参与运算（adc `adc $0420,X`）
  ph$193f4      bcc   BRANCH  标志←READ 分支 `bcc ph$193f8`
  ph$193f6[f]  lda   RELOAD  `lda #$ff`（血统断）
  ph$193ff[f]  rts   END  `rts $04a0`
  ph$193f8[t]  sta   STORE  COMBINE:adc 写回 `sta $0420,X`
  ph$193ff[t]  rts   END  `rts $04a0`
```

### ph$19571 `lda ($29),Y` @stage_param_snapshot_956f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19573      sta   STORE  RAW 写回 `sta $2b`
  ph$19576      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1957c      lda   RELOAD  `lda ($2b),Y`
  ph$19585      bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
```

### ph$19576 `lda ($29),Y` @stage_param_snapshot_956f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19578      sta   STORE  RAW 写回 `sta $2c`
  ph$1957c      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19585      bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
```

### ph$1957c `lda ($2b),Y` @stage_param_snapshot_956f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1957e      sta   STORE  RAW 写回 `sta $00d0,Y`
  ph$19581      sta   STORE  RAW 写回 `sta $00d4,Y`
  ph$19585      bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
  ph$19587[f]  rts   END  `rts $01a2`
  ph$1957c[t]  lda   RELOAD  `lda ($2b),Y`
  ph$19585[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1957c`
```

### ph$195af `lda ($29),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$195b1      sta   STORE  RAW 写回 `sta $2b`
  ph$195b4      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$195b8      lda   RELOAD  `lda $34`
  ph$195ba      and   RELOAD  `and #$f7`
  ph$195be      lda   RELOAD  `lda #$0`
  ph$195f0      lda   RELOAD  `lda #$1`
  ph$195f4      lda   RELOAD  `lda #$ff`
  ph$195fc      lda   RELOAD  `lda #$8`
  ph$19602      lda   RELOAD  `lda $0432`
  ph$19605      beq   BRANCH  标志←LOAD 分支 `beq ph$1960b`
  ph$19607[f]  lda   RELOAD  `lda #$80`
  ph$1960b[f]  lda   RELOAD  `lda $0433`
  ph$1960e[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$19614`
  ph$19614[f]  jsr   OPACITY_CALL  `jsr $9588`
  ph$19614[t]  jsr   OPACITY_CALL  `jsr $9588`
  ph$1960b[t]  lda   RELOAD  `lda $0433`
  ph$1960e[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$19614`
  ph$19614[f]  jsr   OPACITY_CALL  `jsr $9588`
  ph$19614[t]  jsr   OPACITY_CALL  `jsr $9588`
```

### ph$195b4 `lda ($29),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$195b6      sta   STORE  RAW 写回 `sta $2c`
  ph$195b8      lda   RELOAD  `lda $34`（血统断）
  ph$195ba      and   RELOAD  `and #$f7`
  ph$195be      lda   RELOAD  `lda #$0`
  ph$195f0      lda   RELOAD  `lda #$1`
  ph$195f4      lda   RELOAD  `lda #$ff`
  ph$195fc      lda   RELOAD  `lda #$8`
  ph$19602      lda   RELOAD  `lda $0432`
  ph$19605      beq   BRANCH  标志←LOAD 分支 `beq ph$1960b`
  ph$19607[f]  lda   RELOAD  `lda #$80`
  ph$1960b[f]  lda   RELOAD  `lda $0433`
  ph$1960e[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$19614`
  ph$19614[f]  jsr   OPACITY_CALL  `jsr $9588`
  ph$19614[t]  jsr   OPACITY_CALL  `jsr $9588`
  ph$1960b[t]  lda   RELOAD  `lda $0433`
  ph$1960e[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$19614`
  ph$19614[f]  jsr   OPACITY_CALL  `jsr $9588`
  ph$19614[t]  jsr   OPACITY_CALL  `jsr $9588`
```

### ph$19619 `lda ($2b),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1961b      sta   STORE  RAW 写回 `sta $77`
  ph$1961e      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19625      lda   RELOAD  `lda ($2b),Y`
  ph$1962a      lda   RELOAD  `lda ($2b),Y`
  ph$19631      lda   RELOAD  `lda ($2b),Y`
  ph$19638      lda   RELOAD  `lda ($2b),Y`
  ph$1963d      lda   RELOAD  `lda ($2b),Y`
  ph$19642      lda   RELOAD  `lda ($2b),Y`
  ph$19648      lda   RELOAD  `lda #$0`
  ph$1964e      lda   RELOAD  `lda $3c`
  ph$19650      and   RELOAD  `and $3d`
  ph$19652      bmi   BRANCH  标志←and 分支 `bmi ph$19657`
  ph$19654[f]  jsr   OPACITY_CALL  `jsr $9658`
  ph$19657[t]  rts   END  `rts $00a2`
```

### ph$1961e `lda ($2b),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19620      sta   STORE  RAW 写回 `sta $80`
  ph$19622      sta   STORE  RAW 写回 `sta $81`
  ph$19625      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1962a      lda   RELOAD  `lda ($2b),Y`
  ph$19631      lda   RELOAD  `lda ($2b),Y`
  ph$19638      lda   RELOAD  `lda ($2b),Y`
  ph$1963d      lda   RELOAD  `lda ($2b),Y`
  ph$19642      lda   RELOAD  `lda ($2b),Y`
  ph$19648      lda   RELOAD  `lda #$0`
  ph$1964e      lda   RELOAD  `lda $3c`
  ph$19650      and   RELOAD  `and $3d`
  ph$19652      bmi   BRANCH  标志←and 分支 `bmi ph$19657`
  ph$19654[f]  jsr   OPACITY_CALL  `jsr $9658`
  ph$19657[t]  rts   END  `rts $00a2`
```

### ph$19625 `lda ($2b),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19627      sta   STORE  RAW 写回 `sta $92`
  ph$1962a      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19631      lda   RELOAD  `lda ($2b),Y`
  ph$19638      lda   RELOAD  `lda ($2b),Y`
  ph$1963d      lda   RELOAD  `lda ($2b),Y`
  ph$19642      lda   RELOAD  `lda ($2b),Y`
  ph$19648      lda   RELOAD  `lda #$0`
  ph$1964e      lda   RELOAD  `lda $3c`
  ph$19650      and   RELOAD  `and $3d`
  ph$19652      bmi   BRANCH  标志←and 分支 `bmi ph$19657`
  ph$19654[f]  jsr   OPACITY_CALL  `jsr $9658`
  ph$19657[t]  rts   END  `rts $00a2`
```

### ph$1962a `lda ($2b),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1962c      sta   STORE  RAW 写回 `sta $ad`
  ph$1962e      sta   STORE  RAW 写回 `sta $ae`
  ph$19631      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19638      lda   RELOAD  `lda ($2b),Y`
  ph$1963d      lda   RELOAD  `lda ($2b),Y`
  ph$19642      lda   RELOAD  `lda ($2b),Y`
  ph$19648      lda   RELOAD  `lda #$0`
  ph$1964e      lda   RELOAD  `lda $3c`
  ph$19650      and   RELOAD  `and $3d`
  ph$19652      bmi   BRANCH  标志←and 分支 `bmi ph$19657`
  ph$19654[f]  jsr   OPACITY_CALL  `jsr $9658`
  ph$19657[t]  rts   END  `rts $00a2`
```

### ph$19631 `lda ($2b),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19633      sta   STORE  RAW 写回 `sta $b6`
  ph$19635      sta   STORE  RAW 写回 `sta $b7`
  ph$19638      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1963d      lda   RELOAD  `lda ($2b),Y`
  ph$19642      lda   RELOAD  `lda ($2b),Y`
  ph$19648      lda   RELOAD  `lda #$0`
  ph$1964e      lda   RELOAD  `lda $3c`
  ph$19650      and   RELOAD  `and $3d`
  ph$19652      bmi   BRANCH  标志←and 分支 `bmi ph$19657`
  ph$19654[f]  jsr   OPACITY_CALL  `jsr $9658`
  ph$19657[t]  rts   END  `rts $00a2`
```

### ph$19638 `lda ($2b),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1963a      sta   STORE  RAW 写回 `sta $78`
  ph$1963d      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19642      lda   RELOAD  `lda ($2b),Y`
  ph$19648      lda   RELOAD  `lda #$0`
  ph$1964e      lda   RELOAD  `lda $3c`
  ph$19650      and   RELOAD  `and $3d`
  ph$19652      bmi   BRANCH  标志←and 分支 `bmi ph$19657`
  ph$19654[f]  jsr   OPACITY_CALL  `jsr $9658`
  ph$19657[t]  rts   END  `rts $00a2`
```

### ph$1963d `lda ($2b),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1963f      sta   STORE  RAW 写回 `sta $93`
  ph$19642      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19648      lda   RELOAD  `lda #$0`
  ph$1964e      lda   RELOAD  `lda $3c`
  ph$19650      and   RELOAD  `and $3d`
  ph$19652      bmi   BRANCH  标志←and 分支 `bmi ph$19657`
  ph$19654[f]  jsr   OPACITY_CALL  `jsr $9658`
  ph$19657[t]  rts   END  `rts $00a2`
```

### ph$19642 `lda ($2b),Y` @player_spawn_init_95ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19644      sta   STORE  RAW 写回 `sta $63`
  ph$19646      sta   STORE  RAW 写回 `sta $64`
  ph$19648      lda   RELOAD  `lda #$0`（血统断）
  ph$1964e      lda   RELOAD  `lda $3c`
  ph$19650      and   RELOAD  `and $3d`
  ph$19652      bmi   BRANCH  标志←and 分支 `bmi ph$19657`
  ph$19654[f]  jsr   OPACITY_CALL  `jsr $9658`
  ph$19657[t]  rts   END  `rts $00a2`
```

### ph$19733 `lda ($2b),Y` @grab_pair_service_9683（ALIAS；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$19735      and   MASK  and #$80
  ph$19737      bpl   BRANCH  标志←MASK 分支 `bpl ph$1973d`
  ph$19739[f]  jsr   OPACITY_CALL  `jsr $974a`（血统带进 callee）
  ph$19740[t]  jsr   OPACITY_CALL  `jsr $8f18`（血统带进 callee）
```

### ph$1974c `lda ($2b),Y` @grab_target_set_974a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1974e      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$19750      sta   STORE  BIT7SET 写回 `sta $0480`
  ph$19753      lda   RELOAD  `lda #$3`（血统断）
  ph$19758      rts   END  `rts $a80a`
```

### ph$19772 `lda ($2b),Y` @grab_attempt_9770（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$19774      bpl   BRANCH  标志←READ 分支 `bpl ph$197df`
  ph$19776[f]  lda   RELOAD  `lda $36,X`（血统断）
  ph$19778[f]  and   RELOAD  `and #$3`
  ph$1977a[f]  bne   BRANCH  标志←and 分支 `bne ph$19797`
  ph$1977c[f]  lda   RELOAD  `lda #$3e`
  ph$1977e[f]  jsr   OPACITY_CALL  `jsr $fc20`
  ph$19799[t]  bne   BRANCH  标志←CMP 分支 `bne ph$197c1`
  ph$1979b[f]  lda   RELOAD  `lda $0480`
  ph$1979e[f]  bmi   BRANCH  标志←LOAD 分支 `bmi ph$197bf`
  ph$197c3[t]  bne   BRANCH  标志←CMP 分支 `bne ph$197df`
  ph$197df[t]  lda   RELOAD  `lda $36,X`（血统断）
  ph$197e1[t]  ora   RELOAD  `ora #$3`
  ph$197e5[t]  lda   RELOAD  `lda #$7f`
  ph$197ea[t]  rts   END  `rts $07a0`
```

### ph$19783 `lda ($2b),Y` @grab_attempt_9770（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$19785      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$19787      sta   STORE  BIT7SET 写回 `sta $0480`
  ph$1978a      lda   RELOAD  `lda #$80`（血统断）
  ph$1978f      lda   RELOAD  `lda $36,X`
  ph$19791      ora   RELOAD  `ora #$1`
  ph$19796      rts   END  `rts $01c9`
```

### ph$197a7 `lda ($2b),Y` @grab_attempt_9770（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$197a9      ora   SETBIT7  ora #$80（置 bit7 留低 7 位）
  ph$197ab      sta   STORE  BIT7SET 写回 `sta $0480`
  ph$197ae      lda   RELOAD  `lda #$3`（血统断）
  ph$197b3      lda   RELOAD  `lda $36,X`
  ph$197b5      and   RELOAD  `and #$fc`
  ph$197b7      ora   RELOAD  `ora #$2`
  ph$197bb      lda   RELOAD  `lda #$7f`
  ph$197c0      rts   END  `rts $02c9`
```

### ph$197ed `lda ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:cmp $ad,X

```
  ph$197ef      cmp   CMP  RAW 比对 cmp $ad,X
  ph$197f1      bne   BRANCH  标志←CMP 分支 `bne ph$19825`
  ph$197f4[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$197f8[f]  bne   BRANCH  标志←CMP 分支 `bne ph$19825`
  ph$197fc[f]  lda   RELOAD  `lda $77,X`
  ph$197ff[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$19802[f]  lda   RELOAD  `lda $80,X`
  ph$19804[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$19806[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19809[f]  lda   RELOAD  `lda ($2b),Y`
  ph$1980c[f]  sbc   RELOAD  `sbc $77,X`
  ph$1980f[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19811[f]  sbc   RELOAD  `sbc $80,X`
  ph$19813[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`（血统带进 callee）
```

### ph$197f4 `lda ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:cmp $b6,X

```
  ph$197f6      cmp   CMP  RAW 比对 cmp $b6,X
  ph$197f8      bne   BRANCH  标志←CMP 分支 `bne ph$19825`
  ph$197fc[f]  lda   RELOAD  `lda $77,X`（血统断）
  ph$197ff[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$19802[f]  lda   RELOAD  `lda $80,X`
  ph$19804[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$19806[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19809[f]  lda   RELOAD  `lda ($2b),Y`
  ph$1980c[f]  sbc   RELOAD  `sbc $77,X`
  ph$1980f[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19811[f]  sbc   RELOAD  `sbc $80,X`
  ph$19813[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19816[f]  lda   RELOAD  `lda $92,X`
  ph$19819[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$1981b[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`（血统带进 callee）
```

### ph$197ff `sbc ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$197ff      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2b),Y`）
  ph$19802      lda   RELOAD  `lda $80,X`（血统断）
  ph$19804      sbc   RELOAD  `sbc ($2b),Y`
  ph$19806      bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19809[f]  lda   RELOAD  `lda ($2b),Y`
  ph$1980c[f]  sbc   RELOAD  `sbc $77,X`
  ph$1980f[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19811[f]  sbc   RELOAD  `sbc $80,X`
  ph$19813[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19816[f]  lda   RELOAD  `lda $92,X`
  ph$19819[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$1981b[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$1981e[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19821[f]  sbc   RELOAD  `sbc $92,X`
  ph$19823[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$19829`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
```

### ph$19804 `sbc ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$19804      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2b),Y`）
  ph$19806      bcc   BRANCH  标志←READ 分支 `bcc ph$19825`
  ph$19809[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1980c[f]  sbc   RELOAD  `sbc $77,X`
  ph$1980f[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19811[f]  sbc   RELOAD  `sbc $80,X`
  ph$19813[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19816[f]  lda   RELOAD  `lda $92,X`
  ph$19819[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$1981b[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$1981e[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19821[f]  sbc   RELOAD  `sbc $92,X`
  ph$19823[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$19829`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`（血统带进 callee）
```

### ph$19809 `lda ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1980c      sbc   RELOAD  `sbc $77,X`（血统断）
  ph$1980f      lda   RELOAD  `lda ($2b),Y`
  ph$19811      sbc   RELOAD  `sbc $80,X`
  ph$19813      bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19816[f]  lda   RELOAD  `lda $92,X`
  ph$19819[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$1981b[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$1981e[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19821[f]  sbc   RELOAD  `sbc $92,X`
  ph$19823[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$19829`
  ph$19825[f]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19829[t]  lda   RELOAD  `lda $36,X`
  ph$1982b[t]  and   RELOAD  `and #$8`
  ph$1982d[t]  bne   BRANCH  标志←and 分支 `bne ph$19841`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
```

### ph$1980f `lda ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$19811      sbc   RELOAD  `sbc $80,X`（血统断）
  ph$19813      bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$19816[f]  lda   RELOAD  `lda $92,X`
  ph$19819[f]  sbc   RELOAD  `sbc ($2b),Y`
  ph$1981b[f]  bcc   BRANCH  标志←sbc 分支 `bcc ph$19825`
  ph$1981e[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19821[f]  sbc   RELOAD  `sbc $92,X`
  ph$19823[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$19829`
  ph$19825[f]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19829[t]  lda   RELOAD  `lda $36,X`
  ph$1982b[t]  and   RELOAD  `and #$8`
  ph$1982d[t]  bne   BRANCH  标志←and 分支 `bne ph$19841`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`
```

### ph$19819 `sbc ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$19819      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2b),Y`）
  ph$1981b      bcc   BRANCH  标志←READ 分支 `bcc ph$19825`
  ph$1981e[f]  lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$19821[f]  sbc   RELOAD  `sbc $92,X`
  ph$19823[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$19829`
  ph$19825[f]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19829[t]  lda   RELOAD  `lda $36,X`
  ph$1982b[t]  and   RELOAD  `and #$8`
  ph$1982d[t]  bne   BRANCH  标志←and 分支 `bne ph$19841`
  ph$19831[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19833[f]  and   RELOAD  `and #$3`
  ph$19837[f]  beq   BRANCH  标志←CMP 分支 `beq ph$19841`
  ph$19841[t]  jsr   OPACITY_CALL  `jsr $9851`
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`（血统带进 callee）
```

### ph$1981e `lda ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$19821      sbc   RELOAD  `sbc $92,X`（血统断）
  ph$19823      bcs   BRANCH  标志←sbc 分支 `bcs ph$19829`
  ph$19825[f]  jsr   OPACITY_CALL  `jsr $9849`
  ph$19829[t]  lda   RELOAD  `lda $36,X`
  ph$1982b[t]  and   RELOAD  `and #$8`
  ph$1982d[t]  bne   BRANCH  标志←and 分支 `bne ph$19841`
  ph$19831[f]  lda   RELOAD  `lda ($2b),Y`
  ph$19833[f]  and   RELOAD  `and #$3`
  ph$19837[f]  beq   BRANCH  标志←CMP 分支 `beq ph$19841`
  ph$1983a[f]  lda   RELOAD  `lda $e2,X`
  ph$1983c[f]  and   RELOAD  `and $9845,Y`
  ph$1983f[f]  beq   BRANCH  标志←and 分支 `beq ph$19825`
  ph$19841[t]  jsr   OPACITY_CALL  `jsr $9851`
  ph$19841[t]  jsr   OPACITY_CALL  `jsr $9851`
```

### ph$19831 `lda ($2b),Y` @box_contains_97eb（ALIAS；读笔 0／读到 1 0）
标签 MASK_OTHER

```
  ph$19833      and   MASK  and #$3
  ph$19835      cmp   CMP  MASK:$3 比对 #$3
  ph$19837      beq   BRANCH  标志←CMP 分支 `beq ph$19841`
  ph$19839[f]  tay   CARRY  Y←MASK:$3
  ph$1983a[f]  lda   RELOAD  `lda $e2,X`（血统断）
  ph$1983c[f]  and   TABLE_ALU  Y←MASK:$3 索引 表@$9845（`and $9845,Y`）
  ph$1983c[f]  and   RELOAD  `and $9845,Y`
  ph$1983f[f]  beq   BRANCH  标志←and 分支 `beq ph$19825`
  ph$19841[f]  jsr   OPACITY_CALL  `jsr $9851`（血统带进 callee）
  ph$19825[t]  jsr   OPACITY_CALL  `jsr $9849`（血统带进 callee）
  ph$19841[t]  jsr   OPACITY_CALL  `jsr $9851`（血统带进 callee）
```

### ph$198d5 `lda $0432,X` @pair_mode_select_98b6（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$198d8      bne   BRANCH  标志←READ 分支 `bne ph$198e1`
  ph$198da[f]  txa   RELOAD  `txa $0149`（血统断）
  ph$198db[f]  eor   RELOAD  `eor #$1`
  ph$198de[f]  lda   RELOAD  `lda #$1`
  ph$198e0[f]  rts   END  `rts $02a9`
  ph$198e1[t]  lda   RELOAD  `lda #$2`（血统断）
  ph$198e3[t]  rts   END  `rts $e2a5`
```

### ph$1a5b3 `lda ($1d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5b5      sta   STORE  RAW 写回 `sta $29`
  ph$1a5b8      lda   RELOAD  `lda ($1d),Y`（血统断）
  ph$1a5bd      lda   RELOAD  `lda ($1d),Y`
  ph$1a5c2      lda   RELOAD  `lda ($1d),Y`
  ph$1a5c7      lda   RELOAD  `lda ($1d),Y`
  ph$1a5cc      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d1      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d5      lda   RELOAD  `lda $0481`
  ph$1a5d8      and   RELOAD  `and #$7f`
  ph$1a5da      asl   RELOAD  `asl #$a8`
  ph$1a5dc      lda   RELOAD  `lda ($29),Y`
  ph$1a5e1      lda   RELOAD  `lda ($29),Y`
  ph$1a5e5      lda   RELOAD  `lda $0482`
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609            BUDGET_STOP  预算 48 用尽
```

### ph$1a5b8 `lda ($1d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5ba      sta   STORE  RAW 写回 `sta $2a`
  ph$1a5bd      lda   RELOAD  `lda ($1d),Y`（血统断）
  ph$1a5c2      lda   RELOAD  `lda ($1d),Y`
  ph$1a5c7      lda   RELOAD  `lda ($1d),Y`
  ph$1a5cc      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d1      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d5      lda   RELOAD  `lda $0481`
  ph$1a5d8      and   RELOAD  `and #$7f`
  ph$1a5da      asl   RELOAD  `asl #$a8`
  ph$1a5dc      lda   RELOAD  `lda ($29),Y`
  ph$1a5e1      lda   RELOAD  `lda ($29),Y`
  ph$1a5e5      lda   RELOAD  `lda $0482`
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f            BUDGET_STOP  预算 48 用尽
```

### ph$1a5bd `lda ($1d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5bf      sta   STORE  RAW 写回 `sta $2b`
  ph$1a5c2      lda   RELOAD  `lda ($1d),Y`（血统断）
  ph$1a5c7      lda   RELOAD  `lda ($1d),Y`
  ph$1a5cc      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d1      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d5      lda   RELOAD  `lda $0481`
  ph$1a5d8      and   RELOAD  `and #$7f`
  ph$1a5da      asl   RELOAD  `asl #$a8`
  ph$1a5dc      lda   RELOAD  `lda ($29),Y`
  ph$1a5e1      lda   RELOAD  `lda ($29),Y`
  ph$1a5e5      lda   RELOAD  `lda $0482`
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]        BUDGET_STOP  预算 48 用尽
  ph$1a616[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1a5c2 `lda ($1d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5c4      sta   STORE  RAW 写回 `sta $2c`
  ph$1a5c7      lda   RELOAD  `lda ($1d),Y`（血统断）
  ph$1a5cc      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d1      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d5      lda   RELOAD  `lda $0481`
  ph$1a5d8      and   RELOAD  `and #$7f`
  ph$1a5da      asl   RELOAD  `asl #$a8`
  ph$1a5dc      lda   RELOAD  `lda ($29),Y`
  ph$1a5e1      lda   RELOAD  `lda ($29),Y`
  ph$1a5e5      lda   RELOAD  `lda $0482`
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]        BUDGET_STOP  预算 48 用尽
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a61c[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1a5c7 `lda ($1d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5c9      sta   STORE  RAW 写回 `sta $1a`
  ph$1a5cc      lda   RELOAD  `lda ($1d),Y`（血统断）
  ph$1a5d1      lda   RELOAD  `lda ($1d),Y`
  ph$1a5d5      lda   RELOAD  `lda $0481`
  ph$1a5d8      and   RELOAD  `and #$7f`
  ph$1a5da      asl   RELOAD  `asl #$a8`
  ph$1a5dc      lda   RELOAD  `lda ($29),Y`
  ph$1a5e1      lda   RELOAD  `lda ($29),Y`
  ph$1a5e5      lda   RELOAD  `lda $0482`
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a620[f]        BUDGET_STOP  预算 48 用尽
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1a5cc `lda ($1d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5ce      sta   STORE  RAW 写回 `sta $1b`
  ph$1a5d1      lda   RELOAD  `lda ($1d),Y`（血统断）
  ph$1a5d5      lda   RELOAD  `lda $0481`
  ph$1a5d8      and   RELOAD  `and #$7f`
  ph$1a5da      asl   RELOAD  `asl #$a8`
  ph$1a5dc      lda   RELOAD  `lda ($29),Y`
  ph$1a5e1      lda   RELOAD  `lda ($29),Y`
  ph$1a5e5      lda   RELOAD  `lda $0482`
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a622[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1a625[f]        BUDGET_STOP  预算 48 用尽
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a628[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1a5d1 `lda ($1d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5d3      sta   STORE  RAW 写回 `sta $1c`
  ph$1a5d5      lda   RELOAD  `lda $0481`（血统断）
  ph$1a5d8      and   RELOAD  `and #$7f`
  ph$1a5da      asl   RELOAD  `asl #$a8`
  ph$1a5dc      lda   RELOAD  `lda ($29),Y`
  ph$1a5e1      lda   RELOAD  `lda ($29),Y`
  ph$1a5e5      lda   RELOAD  `lda $0482`
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a622[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[f]        BUDGET_STOP  预算 48 用尽
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a62d[f]        BUDGET_STOP  预算 48 用尽
  ph$1a622[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1a5dc `lda ($29),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5de      sta   STORE  RAW 写回 `sta $2d`
  ph$1a5e1      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1a5e5      lda   RELOAD  `lda $0482`
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a622[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]        BUDGET_STOP  预算 48 用尽
  ph$1a650[t]        BUDGET_STOP  预算 48 用尽
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]        BUDGET_STOP  预算 48 用尽
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]        BUDGET_STOP  预算 48 用尽
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]        BUDGET_STOP  预算 48 用尽
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a62d[f]        BUDGET_STOP  预算 48 用尽
  ph$1a622[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1a5e1 `lda ($29),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5e3      sta   STORE  RAW 写回 `sta $2e`
  ph$1a5e5      lda   RELOAD  `lda $0482`（血统断）
  ph$1a5e8      and   RELOAD  `and #$7f`
  ph$1a5ea      asl   RELOAD  `asl #$a8`
  ph$1a5ec      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a622[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]        BUDGET_STOP  预算 48 用尽
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]        BUDGET_STOP  预算 48 用尽
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]        BUDGET_STOP  预算 48 用尽
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a625[t]        BUDGET_STOP  预算 48 用尽
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]        BUDGET_STOP  预算 48 用尽
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]        BUDGET_STOP  预算 48 用尽
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a635[f]        BUDGET_STOP  预算 48 用尽
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a628[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1a5ec `lda ($2d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5ee      sta   STORE  RAW 写回 `sta $2f`
  ph$1a5f1      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1a5f8      lda   RELOAD  `lda $0482`
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a622[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]        BUDGET_STOP  预算 48 用尽
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
```

### ph$1a5f1 `lda ($2d),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a5f3      sta   STORE  RAW 写回 `sta $30`
  ph$1a5f8      lda   RELOAD  `lda $0482`（血统断）
  ph$1a5fb      and   RELOAD  `and #$7f`
  ph$1a5fd      asl   RELOAD  `asl #$a8`
  ph$1a5ff      lda   RELOAD  `lda ($2b),Y`
  ph$1a602      and   RELOAD  `and #$7f`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a622[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
```

### ph$1a5ff `lda ($2b),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 MASK_7F + STORE_OUT

```
  ph$1a602      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$1a604      sta   STORE  LOW7 写回 `sta $04b1,X`
  ph$1a609      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1a60f      lda   RELOAD  `lda #$4`
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a622[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
```

### ph$1a609 `lda ($2b),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a60b      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1a60f      lda   RELOAD  `lda #$4`（血统断）
  ph$1a612      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1a616`
  ph$1a614[f]  lda   RELOAD  `lda #$0`
  ph$1a61a[f]  lda   RELOAD  `lda $1a`
  ph$1a622[f]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[f]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a61a[t]  lda   RELOAD  `lda $1a`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
```

### ph$1a622 `lda ($2f),Y` @hud_attract_service_a55c（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1a625      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1a62b      bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`（血统断）
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a65d[f]  lda   RELOAD  `lda $0481`
  ph$1a660[f]  and   RELOAD  `and #$7f`
  ph$1a664[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1a67a`
  ph$1a691[t]  lda   RELOAD  `lda $0481`
  ph$1a694[t]  and   RELOAD  `and #$7f`
  ph$1a696[t]  bne   BRANCH  标志←and 分支 `bne ph$1a6a2`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`（血统断）
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a639[f]  lda   RELOAD  `lda $0482`
  ph$1a63c[f]  and   RELOAD  `and #$80`
  ph$1a640[f]  lda   RELOAD  `lda $0482`
  ph$1a643[f]  and   RELOAD  `and #$7f`
  ph$1a646[f]  adc   RELOAD  `adc #$1`
  ph$1a648[f]  ora   RELOAD  `ora $1f`
  ph$1a64d[f]  jmp   END  `jmp $a6b7`
  ph$1a650[t]  lda   RELOAD  `lda $0482`
  ph$1a653[t]  and   RELOAD  `and #$80`
  ph$1a658[t]  lda   RELOAD  `lda $0481`
  ph$1a65b[t]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1a691`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
  ph$1a630[f]  lda   RELOAD  `lda $0482`
  ph$1a633[f]  and   RELOAD  `and #$7f`
  ph$1a637[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1a650`
  ph$1a622[t]  lda   RELOAD  `lda ($2f),Y`
  ph$1a62b[t]  bne   BRANCH  标志←DERIVE 分支 `bne ph$1a622`
```

### ph$1abb6 `lda $0361,X` @pace_gate_abb0（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$4

```
  ph$1abb9      cmp   CMP  RAW 比对 #$4
  ph$1abbb      beq   BRANCH  标志←CMP 分支 `beq ph$1ac22`
  ph$1abbd[f]  lda   RELOAD  `lda $0422`（血统断）
  ph$1abc2[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1abe4`
  ph$1abc6[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1abd0`
  ph$1abc8[f]  lda   RELOAD  `lda $039c`
  ph$1abcb[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1ac21`
  ph$1abd0[t]  lda   RELOAD  `lda #$1`
  ph$1abd4[t]  lda   RELOAD  `lda $0359,X`
  ph$1abd9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1ac11`
  ph$1abe4[t]  lda   RELOAD  `lda #$1`
  ph$1abe8[t]  lda   RELOAD  `lda $0435`
  ph$1abeb[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1abfa`
  ph$1abef[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1abf8`
  ph$1abfa[t]  lda   RELOAD  `lda $0359,X`
  ph$1abfd[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1ac19`
```

### ph$1abd4 `lda $0359,X` @pace_gate_abb0（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1,#$2,#$3

```
  ph$1abd7      cmp   CMP  RAW 比对 #$1
  ph$1abd9      beq   BRANCH  标志←CMP 分支 `beq ph$1ac11`
  ph$1abdb[f]  cmp   CMP  RAW 比对 #$2
  ph$1abdd[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1ac09`
  ph$1abdf[f]  cmp   CMP  RAW 比对 #$3
  ph$1abe1[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1ac11`
  ph$1abe3[f]  rts   END  `rts $01a9`
  ph$1ac11[t]  lda   RELOAD  `lda $77,X`（血统断）
  ph$1ac14[t]  sbc   RELOAD  `sbc $19`
  ph$1ac18[t]  rts   END  `rts $92b5`
  ph$1ac09[t]  lda   RELOAD  `lda $77,X`（血统断）
  ph$1ac0c[t]  adc   RELOAD  `adc $19`
  ph$1ac10[t]  rts   END  `rts $77b5`
  ph$1ac11[t]  lda   RELOAD  `lda $77,X`（血统断）
  ph$1ac14[t]  sbc   RELOAD  `sbc $19`
  ph$1ac18[t]  rts   END  `rts $92b5`
```

### ph$1abfa `lda $0359,X` @pace_gate_abb0（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$3

```
  ph$1abfd      beq   BRANCH  标志←READ 分支 `beq ph$1ac19`
  ph$1abff[f]  cmp   CMP  RAW 比对 #$3
  ph$1ac01[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1ac21`
  ph$1ac03[f]  lda   RELOAD  `lda $92,X`（血统断）
  ph$1ac07[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1ac11`
  ph$1ac09[f]  lda   RELOAD  `lda $77,X`
  ph$1ac0c[f]  adc   RELOAD  `adc $19`
  ph$1ac10[f]  rts   END  `rts $77b5`
  ph$1ac11[t]  lda   RELOAD  `lda $77,X`
  ph$1ac14[t]  sbc   RELOAD  `sbc $19`
  ph$1ac18[t]  rts   END  `rts $92b5`
  ph$1ac21[t]  rts   END  `rts $35ac`
  ph$1ac19[t]  lda   RELOAD  `lda $92,X`（血统断）
  ph$1ac1d[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1ac11`
  ph$1ac1f[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1ac09`
  ph$1ac21[f]  rts   END  `rts $35ac`
  ph$1ac09[t]  lda   RELOAD  `lda $77,X`
  ph$1ac0c[t]  adc   RELOAD  `adc $19`
  ph$1ac10[t]  rts   END  `rts $77b5`
  ph$1ac11[t]  lda   RELOAD  `lda $77,X`
  ph$1ac14[t]  sbc   RELOAD  `sbc $19`
  ph$1ac18[t]  rts   END  `rts $92b5`
```

### ph$1ac2a `lda $0359,X` @pace_phase_gate_ac22（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$a,#$7,#$3,#$1

```
  ph$1ac2d      cmp   CMP  RAW 比对 #$a
  ph$1ac2f      beq   BRANCH  标志←CMP 分支 `beq ph$1ac41`
  ph$1ac32[f]  cmp   CMP  RAW 比对 #$7
  ph$1ac34[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1ac41`
  ph$1ac37[f]  cmp   CMP  RAW 比对 #$3
  ph$1ac39[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1ac41`
  ph$1ac3c[f]  cmp   CMP  RAW 比对 #$1
  ph$1ac3e[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1ac41`
  ph$1ac41[t]  lda   RELOAD  `lda $0653,Y`（血统断）
  ph$1ac44[t]  and   RELOAD  `and #$7f`
  ph$1ac46[t]  beq   BRANCH  标志←and 分支 `beq ph$1ac21`
  ph$1ac41[t]  lda   RELOAD  `lda $0653,Y`（血统断）
  ph$1ac44[t]  and   RELOAD  `and #$7f`
  ph$1ac46[t]  beq   BRANCH  标志←and 分支 `beq ph$1ac21`
  ph$1ac4a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1ac09`
  ph$1ac41[t]  lda   RELOAD  `lda $0653,Y`（血统断）
  ph$1ac44[t]  and   RELOAD  `and #$7f`
  ph$1ac46[t]  beq   BRANCH  标志←and 分支 `beq ph$1ac21`
  ph$1ac4a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1ac09`
  ph$1ac4c[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1ac11`
```

### ph$1ae5f `lda ($29),Y` @record_stream_parse_ae5d（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ae61      sta   STORE  RAW 写回 `sta $2b`
  ph$1ae64      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1ae66      beq   BRANCH  标志←LOAD 分支 `beq ph$1ae86`
  ph$1ae6b[f]  lda   RELOAD  `lda ($29),Y`
  ph$1ae70[f]  lda   RELOAD  `lda ($29),Y`
  ph$1ae77[f]  lda   RELOAD  `lda #$30`
  ph$1ae79[f]  jsr   OPACITY_CALL  `jsr $e2e6`
  ph$1ae86[t]  rts   END  `rts $bcae`
```

### ph$1ae64 `lda ($29),Y` @record_stream_parse_ae5d（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ae66      beq   BRANCH  标志←READ 分支 `beq ph$1ae86`
  ph$1ae68[f]  sta   STORE  RAW 写回 `sta $2c`
  ph$1ae6b[f]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1ae70[f]  lda   RELOAD  `lda ($29),Y`
  ph$1ae77[f]  lda   RELOAD  `lda #$30`
  ph$1ae79[f]  jsr   OPACITY_CALL  `jsr $e2e6`
  ph$1ae86[t]  rts   END  `rts $bcae`
```

### ph$1ae6b `lda ($29),Y` @record_stream_parse_ae5d（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ae6d      sta   STORE  RAW 写回 `sta $2d`
  ph$1ae70      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1ae77      lda   RELOAD  `lda #$30`
  ph$1ae79      jsr   OPACITY_CALL  `jsr $e2e6`
```

### ph$1ae70 `lda ($29),Y` @record_stream_parse_ae5d（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ae72      sta   STORE  RAW 写回 `sta $2e`
  ph$1ae77      lda   RELOAD  `lda #$30`（血统断）
  ph$1ae79      jsr   OPACITY_CALL  `jsr $e2e6`
```

### ph$1aea4 `lda ($2d),Y` @record_entries_build_ae87（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$ff + STORE_OUT

```
  ph$1aea6      cmp   CMP  RAW 比对 #$ff
  ph$1aea8      beq   BRANCH  标志←CMP 分支 `beq ph$1aeb2`
  ph$1aeaa[f]  sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1aeaf[f]  jmp   END  `jmp $aea4`
  ph$1aeb4[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1aec0`
  ph$1aeb6[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$1aebd[f]  jmp   END  `jmp $aeb2`
  ph$1aec3[t]  rts   END  `rts $2d19`
```

### ph$1b314 `lda ($1b),Y` @scene_mode9_service_b266（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1b316      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1b31b      bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b314`
  ph$1b320[f]  pla   RELOAD  `pla $60aa`（血统断）
  ph$1b322[f]  rts   END  `rts $28cb`
  ph$1b314[t]  lda   RELOAD  `lda ($1b),Y`（血统断）
  ph$1b31b[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b314`
  ph$1b320[f]  pla   RELOAD  `pla $60aa`
  ph$1b322[f]  rts   END  `rts $28cb`
  ph$1b314[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b31b[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b314`
  ph$1b320[f]  pla   RELOAD  `pla $60aa`
  ph$1b322[f]  rts   END  `rts $28cb`
  ph$1b314[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b31b[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b314`
```

### ph$1b33c `ora ($42),Y` @scene_mode9_service_b266（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$1b33c      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($42),Y`）
  ph$1b347      bit   BIT  值与 #$14 相与出标志（COMBINE:ora）
  ph$1b349      eor   RELOAD  `eor $67`（血统断）
  ph$1b356      bmi   BRANCH  标志←eor 分支 `bmi ph$1b378`
  ph$1b358[f]  bpl   BRANCH  标志←eor 分支 `bpl ph$1b39b`
  ph$1b35c[f]  ora   RELOAD  `ora ($42),Y`
  ph$1b369[f]  eor   RELOAD  `eor $87`
```

### ph$1b35c `ora ($42),Y` @scene_mode9_service_b266（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$1b35c      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($42),Y`）
  ph$1b367      bit   BIT  值与 #$14 相与出标志（COMBINE:ora）
  ph$1b369      eor   RELOAD  `eor $87`（血统断）
```

### ph$1b4be `lda ($1b),Y` @scene_mode3_service_b37f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1b4c0      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1b4c5      bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b4be`
  ph$1b4ca[f]  rts   END  `rts $b4d3`
  ph$1b4be[t]  lda   RELOAD  `lda ($1b),Y`（血统断）
  ph$1b4c5[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b4be`
  ph$1b4ca[f]  rts   END  `rts $b4d3`
  ph$1b4be[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b4c5[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b4be`
  ph$1b4ca[f]  rts   END  `rts $b4d3`
  ph$1b4be[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b4c5[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b4be`
```

### ph$1b4cd `sbc ($b4,X)` @scene_mode3_service_b37f（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1b4cd      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($b4,X)`）
  ph$1b4d4      ora   RELOAD  `ora $0d1e`（血统断）
  ph$1b4e5      ora   RELOAD  `ora $661e`
  ph$1b50c      and   RELOAD  `and #$48`
  ph$1b50e      and   RELOAD  `and #$52`
  ph$1b510      and   RELOAD  `and #$5e`
  ph$1b512      and   RELOAD  `and #$2`
  ph$1b51f      lda   RELOAD  `lda #$14`
  ph$1b521      jsr   OPACITY_CALL  `jsr $c000`
```

### ph$1b56b `cmp ($c0,X)` @scene_mode3_service_b37f（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:cmp

```
  ph$1b56b      cmp   AT_READ  读数在读取指令本身里就地参与运算（cmp `cmp ($c0,X)`）
  ph$1b57c      lda   RELOAD  `lda ($c2),Y`
  ph$1b586      txa   RELOAD  `txa $ae48`
  ph$1b58b      lda   RELOAD  `lda $1a`
  ph$1b591      lda   RELOAD  `lda $19`
  ph$1b597      pla   RELOAD  `pla $b19d`
  ph$1b59c      tya   RELOAD  `tya $b19d`
  ph$1b5a2      lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9      bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
  ph$1b5ae[f]  rts   END  `rts $22ad`
  ph$1b5a2[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
  ph$1b5ae[f]  rts   END  `rts $22ad`
  ph$1b5a2[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1b57c `lda ($c2),Y` @scene_mode3_service_b37f（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1b586      txa   RELOAD  `txa $ae48`（血统断）
  ph$1b58b      lda   RELOAD  `lda $1a`
  ph$1b591      lda   RELOAD  `lda $19`
  ph$1b597      pla   RELOAD  `pla $b19d`
  ph$1b59c      tya   RELOAD  `tya $b19d`
  ph$1b5a2      lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9      bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
  ph$1b5ae[f]  rts   END  `rts $22ad`
  ph$1b5a2[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
  ph$1b5ae[f]  rts   END  `rts $22ad`
  ph$1b5a2[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
  ph$1b5ae[f]  rts   END  `rts $22ad`
  ph$1b5a2[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
```

### ph$1b5a2 `lda ($1b),Y` @scene_mode3_service_b37f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1b5a4      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1b5a9      bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
  ph$1b5ae[f]  rts   END  `rts $22ad`
  ph$1b5a2[t]  lda   RELOAD  `lda ($1b),Y`（血统断）
  ph$1b5a9[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
  ph$1b5ae[f]  rts   END  `rts $22ad`
  ph$1b5a2[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
  ph$1b5ae[f]  rts   END  `rts $22ad`
  ph$1b5a2[t]  lda   RELOAD  `lda ($1b),Y`
  ph$1b5a9[t]  bpl   BRANCH  标志←DERIVE 分支 `bpl ph$1b5a2`
```

### ph$1b71b `lda ($b7,X)` @scene_mode6_service_b5b9（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1b71d      adc   RELOAD  `adc $a9b7,Y`（血统断）
  ph$1b734      bne   BRANCH  标志←adc 分支 `bne ph$1b75f`
  ph$1b747[f]  adc   RELOAD  `adc $a9b7,Y`
  ph$1b751[f]  and   RELOAD  `and #$2`
  ph$1b755[f]  adc   RELOAD  `adc $a9b7,Y`
  ph$1b75f[f]  and   RELOAD  `and #$4`
  ph$1b761[f]  lda   RELOAD  `lda ($b7,X)`
  ph$1b763[f]  adc   RELOAD  `adc $b1b7,Y`
  ph$1b76d[f]  and   RELOAD  `and #$4`
  ph$1b771[f]  adc   RELOAD  `adc $b1b7,Y`
  ph$1b77d[f]        BUDGET_STOP  预算 48 用尽
  ph$1b75f[t]  and   RELOAD  `and #$4`
  ph$1b761[t]  lda   RELOAD  `lda ($b7,X)`
  ph$1b763[t]  adc   RELOAD  `adc $b1b7,Y`
  ph$1b76d[t]  and   RELOAD  `and #$4`
  ph$1b771[t]  adc   RELOAD  `adc $b1b7,Y`
  ph$1b787[t]  ora   RELOAD  `ora $2f1c,X`
  ph$1b7a5[t]  and   RELOAD  `and $af3c,X`
  ph$1b7ad[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1b761 `lda ($b7,X)` @scene_mode6_service_b5b9（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1b763      adc   RELOAD  `adc $b1b7,Y`（血统断）
  ph$1b76d      and   RELOAD  `and #$4`
  ph$1b771      adc   RELOAD  `adc $b1b7,Y`
  ph$1b787      ora   RELOAD  `ora $2f1c,X`
  ph$1b7a5      and   RELOAD  `and $af3c,X`
  ph$1b7c3            BUDGET_STOP  预算 48 用尽
```

### ph$1b899 `ora ($0,X)` @scene_mode7_service_b7ff（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$1b899      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($0,X)`）
  ph$1b89b      lsr   RELOAD  `lsr #$29`（血统断）
  ph$1b89c      and   RELOAD  `and #$6`
  ph$1b8a8      bpl   BRANCH  标志←CMP 分支 `bpl ph$1b8d4`
  ph$1b8b3[f]  ora   RELOAD  `ora ($0,X)`
  ph$1b8c0[f]  eor   RELOAD  `eor $5c5c,X`
  ph$1b8c8[f]  ror   RELOAD  `ror #$6a`
  ph$1b8c9[f]  ror   RELOAD  `ror #$6a`
  ph$1b8ca[f]  ror   RELOAD  `ror #$69`
  ph$1b8cb[f]  adc   RELOAD  `adc #$7b`
  ph$1b8d1[f]  adc   RELOAD  `adc $8a8b,Y`
  ph$1b8d4[f]  txa   RELOAD  `txa $8a8a`
  ph$1b8d5[f]  txa   RELOAD  `txa $898a`
  ph$1b8d6[f]  txa   RELOAD  `txa $5d89`
  ph$1b8de[f]  ror   RELOAD  `ror #$69`
  ph$1b8df[f]  adc   RELOAD  `adc #$7b`
  ph$1b8e3[f]  adc   RELOAD  `adc $8a8b,Y`
  ph$1b8e6[f]  txa   RELOAD  `txa $5d89`
  ph$1b8e9[f]        BUDGET_STOP  预算 48 用尽
  ph$1b8d4[t]  txa   RELOAD  `txa $8a8a`
  ph$1b8d5[t]  txa   RELOAD  `txa $898a`
  ph$1b8d6[t]  txa   RELOAD  `txa $5d89`
  ph$1b8de[t]  ror   RELOAD  `ror #$69`
  ph$1b8df[t]  adc   RELOAD  `adc #$7b`
  ph$1b8e3[t]  adc   RELOAD  `adc $8a8b,Y`
  ph$1b8e6[t]  txa   RELOAD  `txa $5d89`
  ph$1b8f1[t]  ora   RELOAD  `ora $ad1a`
```

### ph$1b8b3 `ora ($0,X)` @scene_mode7_service_b7ff（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$1b8b3      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($0,X)`）
  ph$1b8c0      eor   RELOAD  `eor $5c5c,X`（血统断）
  ph$1b8c8      ror   RELOAD  `ror #$6a`
  ph$1b8c9      ror   RELOAD  `ror #$6a`
  ph$1b8ca      ror   RELOAD  `ror #$69`
  ph$1b8cb      adc   RELOAD  `adc #$7b`
  ph$1b8d1      adc   RELOAD  `adc $8a8b,Y`
  ph$1b8d4      txa   RELOAD  `txa $8a8a`
  ph$1b8d5      txa   RELOAD  `txa $898a`
  ph$1b8d6      txa   RELOAD  `txa $5d89`
  ph$1b8de      ror   RELOAD  `ror #$69`
  ph$1b8df      adc   RELOAD  `adc #$7b`
  ph$1b8e3      adc   RELOAD  `adc $8a8b,Y`
  ph$1b8e6      txa   RELOAD  `txa $5d89`
  ph$1b8f1      ora   RELOAD  `ora $ad1a`
```

### ph$1bad8 `inc $03a1,X` @scene_gate_ba70（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$1bad8      inc   RMW_INPLACE  就地读-改-写，值不进 A（`inc $03a1,X`）
```

### ph$1badb `lda $03a1,X` @scene_gate_ba70（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$3 + STORE_OUT

```
  ph$1bade      cmp   CMP  RAW 比对 #$3
  ph$1bae0      bcc   BRANCH  标志←CMP 分支 `bcc ph$1bae4`
  ph$1bae2[f]  lda   RELOAD  `lda #$1`（血统断）
  ph$1baeb[f]  txa   RELOAD  `txa $04c9`
  ph$1baee[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1bad8`
  ph$1baf2[f]  lda   RELOAD  `lda $bb4b,X`
  ph$1baf7[f]  lda   RELOAD  `lda #$2`
  ph$1bafb[f]  lda   RELOAD  `lda $d0`
  ph$1bafe[f]  adc   RELOAD  `adc #$80`
  ph$1bb02[f]  lda   RELOAD  `lda $d1`
  ph$1bb04[f]  adc   RELOAD  `adc #$0`
  ph$1bb08[f]  lda   RELOAD  `lda $2b`
  ph$1bb0b[f]  sbc   RELOAD  `sbc $29`
  ph$1bb0f[f]  lda   RELOAD  `lda $2c`
  ph$1bb11[f]  sbc   RELOAD  `sbc $2a`
  ph$1bb15[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1bb28`
  ph$1bb17[f]  lda   RELOAD  `lda $2d`
  ph$1bb19[f]  eor   RELOAD  `eor #$ff`
  ph$1bb1c[f]  adc   RELOAD  `adc #$1`
  ph$1bb20[f]  lda   RELOAD  `lda $2e`
  ph$1bb22[f]  eor   RELOAD  `eor #$ff`
  ph$1bb24[f]  adc   RELOAD  `adc #$0`
  ph$1bb28[f]  lda   RELOAD  `lda $2e`
  ph$1bb2a[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1bb34`
  ph$1bb28[t]  lda   RELOAD  `lda $2e`
  ph$1bb2a[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$1bb34`
  ph$1badb[t]  lda   RELOAD  `lda $03a1,X`
  ph$1bae0[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1bae4`
  ph$1bae2[f]  lda   RELOAD  `lda #$1`
  ph$1baeb[f]  txa   RELOAD  `txa $04c9`
  ph$1baee[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1bad8`
  ph$1baeb[t]  txa   RELOAD  `txa $04c9`
  ph$1baee[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1bad8`
  ph$1bae4[t]  sta   STORE  RAW 写回 `sta $0653,X`
  ph$1bae7[t]  sta   STORE  RAW 写回 `sta $03a1,X`
  ph$1baeb[t]  txa   RELOAD  `txa $04c9`（血统断）
  ph$1baee[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1bad8`
  ph$1baf2[f]  lda   RELOAD  `lda $bb4b,X`
  ph$1baf7[f]  lda   RELOAD  `lda #$2`
  ph$1bafb[f]  lda   RELOAD  `lda $d0`
  ph$1bafe[f]  adc   RELOAD  `adc #$80`
  ph$1bb02[f]  lda   RELOAD  `lda $d1`
  ph$1bb04[f]  adc   RELOAD  `adc #$0`
  ph$1bb08[f]  lda   RELOAD  `lda $2b`
  ph$1bb0b[f]  sbc   RELOAD  `sbc $29`
  ph$1bb0f[f]  lda   RELOAD  `lda $2c`
  ph$1bb11[f]  sbc   RELOAD  `sbc $2a`
  ph$1bb15[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1bb28`
  ph$1bb17[f]  lda   RELOAD  `lda $2d`
  ph$1bb19[f]  eor   RELOAD  `eor #$ff`
  ph$1bb1c[f]  adc   RELOAD  `adc #$1`
  ph$1bb20[f]  lda   RELOAD  `lda $2e`
  ph$1bb22[f]  eor   RELOAD  `eor #$ff`
  ph$1bb24[f]  adc   RELOAD  `adc #$0`
  ph$1bb28[f]  lda   RELOAD  `lda $2e`
  ph$1bb2a[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1bb34`
  ph$1bb28[t]  lda   RELOAD  `lda $2e`
  ph$1bb2a[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$1bb34`
  ph$1badb[t]  lda   RELOAD  `lda $03a1,X`
  ph$1bae0[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1bae4`
  ph$1bae2[f]  lda   RELOAD  `lda #$1`
  ph$1baeb[f]  txa   RELOAD  `txa $04c9`
  ph$1baee[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1bad8`
  ph$1baeb[t]  txa   RELOAD  `txa $04c9`
  ph$1baee[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1bad8`
```

### ph$1c086 `lda ($29),Y` @boot_scroll_init_c020（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c088      sta   STORE  RAW 写回 `sta $049c`
  ph$1c08c      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c092      lda   RELOAD  `lda ($29),Y`
  ph$1c098      lda   RELOAD  `lda ($29),Y`
  ph$1c09d      jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c08c `lda ($29),Y` @boot_scroll_init_c020（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c08e      sta   STORE  RAW 写回 `sta $049d`
  ph$1c092      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c098      lda   RELOAD  `lda ($29),Y`
  ph$1c09d      jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c092 `lda ($29),Y` @boot_scroll_init_c020（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c094      sta   STORE  RAW 写回 `sta $049e`
  ph$1c098      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c09d      jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c098 `lda ($29),Y` @boot_scroll_init_c020（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c09a      sta   STORE  RAW 写回 `sta $049f`
  ph$1c09d      jsr   OPACITY_CALL  `jsr $fec4`（血统带进 callee）
```

### ph$1c0a2 `lda ($29),Y` @boot_scroll_init_c020（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1c0a5      ora   RELOAD  `ora ($29),Y`（血统断）
  ph$1c0a7      bne   BRANCH  标志←ora 分支 `bne ph$1c0b1`
  ph$1c0a9[f]  lda   RELOAD  `lda $13`
  ph$1c0ab[f]  jsr   OPACITY_CALL  `jsr $cd20`
  ph$1c0b1[t]  lda   RELOAD  `lda #$0`
  ph$1c0b6[t]  lda   RELOAD  `lda $00d0`
  ph$1c0be[t]  lda   RELOAD  `lda $00d1`
  ph$1c0c4[t]  adc   RELOAD  `adc #$1`
  ph$1c0cc[t]  lda   RELOAD  `lda $00d2`
  ph$1c0d2[t]  lda   RELOAD  `lda $00d3`
  ph$1c0d8[t]  lda   RELOAD  `lda $29`
  ph$1c0db[t]  lda   RELOAD  `lda $2a`
  ph$1c0de[t]  jsr   OPACITY_CALL  `jsr $c14e`
```

### ph$1c0a5 `ora ($29),Y` @boot_scroll_init_c020（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$1c0a5      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($29),Y`）
  ph$1c0a7      bne   BRANCH  标志←READ 分支 `bne ph$1c0b1`
  ph$1c0a9[f]  lda   RELOAD  `lda $13`（血统断）
  ph$1c0ab[f]  jsr   OPACITY_CALL  `jsr $cd20`
  ph$1c0b1[t]  lda   RELOAD  `lda #$0`（血统断）
  ph$1c0b6[t]  lda   RELOAD  `lda $00d0`
  ph$1c0be[t]  lda   RELOAD  `lda $00d1`
  ph$1c0c4[t]  adc   RELOAD  `adc #$1`
  ph$1c0cc[t]  lda   RELOAD  `lda $00d2`
  ph$1c0d2[t]  lda   RELOAD  `lda $00d3`
  ph$1c0d8[t]  lda   RELOAD  `lda $29`
  ph$1c0db[t]  lda   RELOAD  `lda $2a`
  ph$1c0de[t]  jsr   OPACITY_CALL  `jsr $c14e`
```

### ph$1c1ed `lda ($29),Y` @cam_advance_record_c191（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c1ef      sta   STORE  RAW 写回 `sta $048f`
  ph$1c1f4      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c1f9      beq   BRANCH  标志←CMP 分支 `beq ph$1c213`
  ph$1c1ff[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c205[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c20b[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c210[f]  jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c1f4 `lda ($29),Y` @cam_advance_record_c191（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$49c + STORE_OUT

```
  ph$1c1f6      cmp   CMP  RAW 比对 $49c
  ph$1c1f9      beq   BRANCH  标志←CMP 分支 `beq ph$1c213`
  ph$1c1fb[f]  sta   STORE  RAW 写回 `sta $049c`
  ph$1c1ff[f]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c205[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c20b[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c210[f]  jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c1ff `lda ($29),Y` @cam_advance_record_c191（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c201      sta   STORE  RAW 写回 `sta $049d`
  ph$1c205      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c20b      lda   RELOAD  `lda ($29),Y`
  ph$1c210      jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c205 `lda ($29),Y` @cam_advance_record_c191（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c207      sta   STORE  RAW 写回 `sta $049e`
  ph$1c20b      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c210      jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c20b `lda ($29),Y` @cam_advance_record_c191（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c20d      sta   STORE  RAW 写回 `sta $049f`
  ph$1c210      jsr   OPACITY_CALL  `jsr $fec4`（血统带进 callee）
```

### ph$1c260 `lda ($29),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$1c262      jsr   OPACITY_CALL  `jsr $ff2d`（血统带进 callee）
```

### ph$1c267 `lda ($29),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c269      sta   STORE  RAW 写回 `sta $2b`
  ph$1c26c      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c270      lda   RELOAD  `lda $24`
  ph$1c273      lda   RELOAD  `lda $24`
  ph$1c277      lda   RELOAD  `lda $1a`
  ph$1c27b      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c26c `lda ($29),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c26e      sta   STORE  RAW 写回 `sta $2c`
  ph$1c270      lda   RELOAD  `lda $24`（血统断）
  ph$1c273      lda   RELOAD  `lda $24`
  ph$1c277      lda   RELOAD  `lda $1a`
  ph$1c27b      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c280 `lda ($2b),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c282      sta   STORE  RAW 写回 `sta $2d`
  ph$1c285      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1c28e      lda   RELOAD  `lda ($2d),Y`
  ph$1c296      bne   BRANCH  标志←DERIVE 分支 `bne ph$1c273`
  ph$1c298[f]  pla   RELOAD  `pla $2485`
  ph$1c29e[f]  lda   RELOAD  `lda $28`
  ph$1c2a0[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1c2a5`
  ph$1c2a2[f]  jmp   END  `jmp $c325`
  ph$1c2a5[t]  lda   RELOAD  `lda $2f`
  ph$1c2a9[t]  lda   RELOAD  `lda $30`
  ph$1c2ad[t]  lda   RELOAD  `lda $00da`
  ph$1c2b2[t]  lda   RELOAD  `lda $00db`
  ph$1c2b7[t]  jsr   OPACITY_CALL  `jsr $c8ad`
  ph$1c273[t]  lda   RELOAD  `lda $24`
  ph$1c277[t]  lda   RELOAD  `lda $1a`
  ph$1c27b[t]  jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c285 `lda ($2b),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c287      sta   STORE  RAW 写回 `sta $2e`
  ph$1c28e      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1c296      bne   BRANCH  标志←DERIVE 分支 `bne ph$1c273`
  ph$1c298[f]  pla   RELOAD  `pla $2485`
  ph$1c29e[f]  lda   RELOAD  `lda $28`
  ph$1c2a0[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1c2a5`
  ph$1c2a2[f]  jmp   END  `jmp $c325`
  ph$1c2a5[t]  lda   RELOAD  `lda $2f`
  ph$1c2a9[t]  lda   RELOAD  `lda $30`
  ph$1c2ad[t]  lda   RELOAD  `lda $00da`
  ph$1c2b2[t]  lda   RELOAD  `lda $00db`
  ph$1c2b7[t]  jsr   OPACITY_CALL  `jsr $c8ad`
  ph$1c273[t]  lda   RELOAD  `lda $24`
  ph$1c277[t]  lda   RELOAD  `lda $1a`
  ph$1c27b[t]  jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c28e `lda ($2d),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c290      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1c296      bne   BRANCH  标志←DERIVE 分支 `bne ph$1c273`
  ph$1c298[f]  pla   RELOAD  `pla $2485`（血统断）
  ph$1c29e[f]  lda   RELOAD  `lda $28`
  ph$1c2a0[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1c2a5`
  ph$1c2a2[f]  jmp   END  `jmp $c325`
  ph$1c2a5[t]  lda   RELOAD  `lda $2f`
  ph$1c2a9[t]  lda   RELOAD  `lda $30`
  ph$1c2ad[t]  lda   RELOAD  `lda $00da`
  ph$1c2b2[t]  lda   RELOAD  `lda $00db`
  ph$1c2b7[t]  jsr   OPACITY_CALL  `jsr $c8ad`
  ph$1c273[t]  lda   RELOAD  `lda $24`（血统断）
  ph$1c277[t]  lda   RELOAD  `lda $1a`
  ph$1c27b[t]  jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c2f0 `lda ($29),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c2f2      sta   STORE  RAW 写回 `sta $2b`
  ph$1c2f5      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c2f9      lda   RELOAD  `lda #$0`
  ph$1c2fd      lda   RELOAD  `lda $24`
  ph$1c301      lda   RELOAD  `lda $1a`
  ph$1c305      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c2f5 `lda ($29),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c2f7      sta   STORE  RAW 写回 `sta $2c`
  ph$1c2f9      lda   RELOAD  `lda #$0`（血统断）
  ph$1c2fd      lda   RELOAD  `lda $24`
  ph$1c301      lda   RELOAD  `lda $1a`
  ph$1c305      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c30a `lda ($2b),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c30c      sta   STORE  RAW 写回 `sta $2d`
  ph$1c30f      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1c318      lda   RELOAD  `lda ($2d),Y`
  ph$1c320      bne   BRANCH  标志←DERIVE 分支 `bne ph$1c2fd`
  ph$1c2fd[t]  lda   RELOAD  `lda $24`
  ph$1c301[t]  lda   RELOAD  `lda $1a`
  ph$1c305[t]  jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c30f `lda ($2b),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c311      sta   STORE  RAW 写回 `sta $2e`
  ph$1c318      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1c320      bne   BRANCH  标志←DERIVE 分支 `bne ph$1c2fd`
  ph$1c2fd[t]  lda   RELOAD  `lda $24`
  ph$1c301[t]  lda   RELOAD  `lda $1a`
  ph$1c305[t]  jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c318 `lda ($2d),Y` @scroll_record_tail_c213（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c31a      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1c320      bne   BRANCH  标志←DERIVE 分支 `bne ph$1c2fd`
  ph$1c2fd[t]  lda   RELOAD  `lda $24`（血统断）
  ph$1c301[t]  lda   RELOAD  `lda $1a`
  ph$1c305[t]  jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c32a `lda ($29),Y` @attr_shadow_merge_c326（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c32c      sta   STORE  RAW 写回 `sta $8`
  ph$1c32f      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c333      lda   RELOAD  `lda #$0`
  ph$1c337      lda   RELOAD  `lda $5`
  ph$1c339      and   RELOAD  `and #$1`
  ph$1c33b      bne   BRANCH  标志←and 分支 `bne ph$1c341`
  ph$1c33d[f]  lda   RELOAD  `lda #$40`
  ph$1c341[f]  lda   RELOAD  `lda $6`
  ph$1c343[f]  and   RELOAD  `and #$f8`
  ph$1c347[f]  lda   RELOAD  `lda $7`
  ph$1c349[f]  lsr   RELOAD  `lsr #$4a`
  ph$1c34a[f]  lsr   RELOAD  `lsr #$18`
  ph$1c34c[f]  adc   RELOAD  `adc $a`
  ph$1c350[f]  lda   RELOAD  `lda $a`
  ph$1c353[f]  adc   RELOAD  `adc $d`
  ph$1c357[f]  lda   RELOAD  `lda $6`
  ph$1c359[f]  and   RELOAD  `and #$2`
  ph$1c35d[f]  lda   RELOAD  `lda $7`
  ph$1c35f[f]  and   RELOAD  `and #$2`
  ph$1c361[f]  lsr   RELOAD  `lsr #$5`
  ph$1c362[f]  ora   RELOAD  `ora $b`
  ph$1c365[f]  lda   RELOAD  `lda $c390,Y`
  ph$1c36a[f]  eor   RELOAD  `eor #$ff`
  ph$1c370[f]  lda   RELOAD  `lda $b`
  ph$1c372[f]  and   RELOAD  `and ($8),Y`
  ph$1c378[f]  lda   RELOAD  `lda $c`
  ph$1c37a[f]  and   RELOAD  `and $05bd,Y`
  ph$1c37d[f]  ora   RELOAD  `ora $e`
  ph$1c382[f]  tya   RELOAD  `tya $e029`
  ph$1c383[f]  and   RELOAD  `and #$e0`
  ph$1c388[f]        BUDGET_STOP  预算 48 用尽
  ph$1c341[t]  lda   RELOAD  `lda $6`
  ph$1c343[t]  and   RELOAD  `and #$f8`
  ph$1c347[t]  lda   RELOAD  `lda $7`
  ph$1c349[t]  lsr   RELOAD  `lsr #$4a`
  ph$1c34a[t]  lsr   RELOAD  `lsr #$18`
  ph$1c34c[t]  adc   RELOAD  `adc $a`
  ph$1c350[t]  lda   RELOAD  `lda $a`
  ph$1c353[t]  adc   RELOAD  `adc $d`
  ph$1c357[t]  lda   RELOAD  `lda $6`
  ph$1c359[t]  and   RELOAD  `and #$2`
  ph$1c35d[t]  lda   RELOAD  `lda $7`
  ph$1c35f[t]  and   RELOAD  `and #$2`
  ph$1c361[t]  lsr   RELOAD  `lsr #$5`
  ph$1c362[t]  ora   RELOAD  `ora $b`
  ph$1c365[t]  lda   RELOAD  `lda $c390,Y`
  ph$1c36a[t]  eor   RELOAD  `eor #$ff`
  ph$1c370[t]  lda   RELOAD  `lda $b`
  ph$1c372[t]  and   RELOAD  `and ($8),Y`
  ph$1c378[t]  lda   RELOAD  `lda $c`
  ph$1c37a[t]  and   RELOAD  `and $05bd,Y`
  ph$1c37d[t]  ora   RELOAD  `ora $e`
  ph$1c382[t]  tya   RELOAD  `tya $e029`
  ph$1c383[t]  and   RELOAD  `and #$e0`
  ph$1c388[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1c38d`
  ph$1c38d[f]        BUDGET_STOP  预算 48 用尽
  ph$1c38d[t]  pla   RELOAD  `pla $60a8`
  ph$1c38e[t]        BUDGET_STOP  预算 48 用尽
```

### ph$1c32f `lda ($29),Y` @attr_shadow_merge_c326（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c331      sta   STORE  RAW 写回 `sta $9`
  ph$1c333      lda   RELOAD  `lda #$0`（血统断）
  ph$1c337      lda   RELOAD  `lda $5`
  ph$1c339      and   RELOAD  `and #$1`
  ph$1c33b      bne   BRANCH  标志←and 分支 `bne ph$1c341`
  ph$1c33d[f]  lda   RELOAD  `lda #$40`
  ph$1c341[f]  lda   RELOAD  `lda $6`
  ph$1c343[f]  and   RELOAD  `and #$f8`
  ph$1c347[f]  lda   RELOAD  `lda $7`
  ph$1c349[f]  lsr   RELOAD  `lsr #$4a`
  ph$1c34a[f]  lsr   RELOAD  `lsr #$18`
  ph$1c34c[f]  adc   RELOAD  `adc $a`
  ph$1c350[f]  lda   RELOAD  `lda $a`
  ph$1c353[f]  adc   RELOAD  `adc $d`
  ph$1c357[f]  lda   RELOAD  `lda $6`
  ph$1c359[f]  and   RELOAD  `and #$2`
  ph$1c35d[f]  lda   RELOAD  `lda $7`
  ph$1c35f[f]  and   RELOAD  `and #$2`
  ph$1c361[f]  lsr   RELOAD  `lsr #$5`
  ph$1c362[f]  ora   RELOAD  `ora $b`
  ph$1c365[f]  lda   RELOAD  `lda $c390,Y`
  ph$1c36a[f]  eor   RELOAD  `eor #$ff`
  ph$1c370[f]  lda   RELOAD  `lda $b`
  ph$1c372[f]  and   RELOAD  `and ($8),Y`
  ph$1c378[f]  lda   RELOAD  `lda $c`
  ph$1c37a[f]  and   RELOAD  `and $05bd,Y`
  ph$1c37d[f]  ora   RELOAD  `ora $e`
  ph$1c382[f]  tya   RELOAD  `tya $e029`
  ph$1c383[f]  and   RELOAD  `and #$e0`
  ph$1c388[f]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1c38d`
  ph$1c38d[f]  pla   RELOAD  `pla $60a8`
  ph$1c38e[f]        BUDGET_STOP  预算 48 用尽
  ph$1c38d[t]  pla   RELOAD  `pla $60a8`
  ph$1c38f[t]        BUDGET_STOP  预算 48 用尽
  ph$1c341[t]  lda   RELOAD  `lda $6`
  ph$1c343[t]  and   RELOAD  `and #$f8`
  ph$1c347[t]  lda   RELOAD  `lda $7`
  ph$1c349[t]  lsr   RELOAD  `lsr #$4a`
  ph$1c34a[t]  lsr   RELOAD  `lsr #$18`
  ph$1c34c[t]  adc   RELOAD  `adc $a`
  ph$1c350[t]  lda   RELOAD  `lda $a`
  ph$1c353[t]  adc   RELOAD  `adc $d`
  ph$1c357[t]  lda   RELOAD  `lda $6`
  ph$1c359[t]  and   RELOAD  `and #$2`
  ph$1c35d[t]  lda   RELOAD  `lda $7`
  ph$1c35f[t]  and   RELOAD  `and #$2`
  ph$1c361[t]  lsr   RELOAD  `lsr #$5`
  ph$1c362[t]  ora   RELOAD  `ora $b`
  ph$1c365[t]  lda   RELOAD  `lda $c390,Y`
  ph$1c36a[t]  eor   RELOAD  `eor #$ff`
  ph$1c370[t]  lda   RELOAD  `lda $b`
  ph$1c372[t]  and   RELOAD  `and ($8),Y`
  ph$1c378[t]  lda   RELOAD  `lda $c`
  ph$1c37a[t]  and   RELOAD  `and $05bd,Y`
  ph$1c37d[t]  ora   RELOAD  `ora $e`
  ph$1c382[t]  tya   RELOAD  `tya $e029`
  ph$1c383[t]  and   RELOAD  `and #$e0`
  ph$1c388[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1c38d`
  ph$1c38d[f]  pla   RELOAD  `pla $60a8`
  ph$1c38f[f]  rts   END  `rts $0c03`
  ph$1c38d[t]  pla   RELOAD  `pla $60a8`
  ph$1c38f[t]  rts   END  `rts $0c03`
```

### ph$1c372 `and ($8),Y` @attr_shadow_merge_c326（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:and + STORE_OUT

```
  ph$1c372      and   AT_READ  读数在读取指令本身里就地参与运算（and `and ($8),Y`）
  ph$1c374      sta   STORE  COMBINE:and 写回 `sta $e`
  ph$1c378      lda   RELOAD  `lda $c`（血统断）
  ph$1c37a      and   RELOAD  `and $05bd,Y`
  ph$1c37d      ora   RELOAD  `ora $e`
  ph$1c382      tya   RELOAD  `tya $e029`
  ph$1c383      and   RELOAD  `and #$e0`
  ph$1c388      bcs   BRANCH  标志←CMP 分支 `bcs ph$1c38d`
  ph$1c38d[f]  pla   RELOAD  `pla $60a8`
  ph$1c38f[f]  rts   END  `rts $0c03`
  ph$1c38d[t]  pla   RELOAD  `pla $60a8`
  ph$1c38f[t]  rts   END  `rts $0c03`
```

### ph$1c458 `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c45a      sta   STORE  RAW 写回 `sta $048f`
  ph$1c45f      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c464      beq   BRANCH  标志←CMP 分支 `beq ph$1c47e`
  ph$1c46a[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c470[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c476[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c47b[f]  jsr   OPACITY_CALL  `jsr $fec4`
  ph$1c47e[t]  lda   RELOAD  `lda $00d8`
  ph$1c481[t]  lsr   RELOAD  `lsr #$4a`
  ph$1c482[t]  lsr   RELOAD  `lsr #$4a`
  ph$1c483[t]  lsr   RELOAD  `lsr #$85`
  ph$1c48a[t]  lda   RELOAD  `lda #$20`
  ph$1c48d[t]  sbc   RELOAD  `sbc $27`
  ph$1c491[t]  lda   RELOAD  `lda $2f`
  ph$1c495[t]  lda   RELOAD  `lda $30`
  ph$1c499[t]  jsr   OPACITY_CALL  `jsr $c8fe`
```

### ph$1c45f `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$49c + STORE_OUT

```
  ph$1c461      cmp   CMP  RAW 比对 $49c
  ph$1c464      beq   BRANCH  标志←CMP 分支 `beq ph$1c47e`
  ph$1c466[f]  sta   STORE  RAW 写回 `sta $049c`
  ph$1c46a[f]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c470[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c476[f]  lda   RELOAD  `lda ($29),Y`
  ph$1c47b[f]  jsr   OPACITY_CALL  `jsr $fec4`
  ph$1c47e[t]  lda   RELOAD  `lda $00d8`（血统断）
  ph$1c481[t]  lsr   RELOAD  `lsr #$4a`
  ph$1c482[t]  lsr   RELOAD  `lsr #$4a`
  ph$1c483[t]  lsr   RELOAD  `lsr #$85`
  ph$1c48a[t]  lda   RELOAD  `lda #$20`
  ph$1c48d[t]  sbc   RELOAD  `sbc $27`
  ph$1c491[t]  lda   RELOAD  `lda $2f`
  ph$1c495[t]  lda   RELOAD  `lda $30`
  ph$1c499[t]  jsr   OPACITY_CALL  `jsr $c8fe`
```

### ph$1c46a `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c46c      sta   STORE  RAW 写回 `sta $049d`
  ph$1c470      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c476      lda   RELOAD  `lda ($29),Y`
  ph$1c47b      jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c470 `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c472      sta   STORE  RAW 写回 `sta $049e`
  ph$1c476      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c47b      jsr   OPACITY_CALL  `jsr $fec4`
```

### ph$1c476 `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c478      sta   STORE  RAW 写回 `sta $049f`
  ph$1c47b      jsr   OPACITY_CALL  `jsr $fec4`（血统带进 callee）
```

### ph$1c4e9 `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$1c4eb      jsr   OPACITY_CALL  `jsr $ff2d`（血统带进 callee）
```

### ph$1c4f0 `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c4f2      sta   STORE  RAW 写回 `sta $2b`
  ph$1c4f5      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c4fb      lda   RELOAD  `lda ($2b),Y`
  ph$1c500      lda   RELOAD  `lda ($2b),Y`
  ph$1c506      lda   RELOAD  `lda $24`
  ph$1c50a      lda   RELOAD  `lda $1a`
  ph$1c50e      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c4f5 `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c4f7      sta   STORE  RAW 写回 `sta $2c`
  ph$1c4fb      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1c500      lda   RELOAD  `lda ($2b),Y`
  ph$1c506      lda   RELOAD  `lda $24`
  ph$1c50a      lda   RELOAD  `lda $1a`
  ph$1c50e      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c4fb `lda ($2b),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c4fd      sta   STORE  RAW 写回 `sta $2d`
  ph$1c500      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1c506      lda   RELOAD  `lda $24`
  ph$1c50a      lda   RELOAD  `lda $1a`
  ph$1c50e      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c500 `lda ($2b),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c502      sta   STORE  RAW 写回 `sta $2e`
  ph$1c506      lda   RELOAD  `lda $24`（血统断）
  ph$1c50a      lda   RELOAD  `lda $1a`
  ph$1c50e      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c513 `lda ($2d),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c518      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1c51e      bne   BRANCH  标志←DERIVE 分支 `bne ph$1c506`
  ph$1c523[f]  lda   RELOAD  `lda $28`（血统断）
  ph$1c525[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1c595`
  ph$1c527[f]  lda   RELOAD  `lda $2f`
  ph$1c52b[f]  lda   RELOAD  `lda $30`
  ph$1c52f[f]  lda   RELOAD  `lda $00d8`
  ph$1c534[f]  lda   RELOAD  `lda $00d9`
  ph$1c538[f]  adc   RELOAD  `adc #$1`
  ph$1c53c[f]  jsr   OPACITY_CALL  `jsr $c8ad`
  ph$1c506[t]  lda   RELOAD  `lda $24`（血统断）
  ph$1c50a[t]  lda   RELOAD  `lda $1a`
  ph$1c50e[t]  jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c560 `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c562      sta   STORE  RAW 写回 `sta $2b`
  ph$1c565      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1c56b      lda   RELOAD  `lda ($2b),Y`
  ph$1c570      lda   RELOAD  `lda ($2b),Y`
  ph$1c578      lda   RELOAD  `lda $24`
  ph$1c57c      lda   RELOAD  `lda $1a`
  ph$1c580      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c565 `lda ($29),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c567      sta   STORE  RAW 写回 `sta $2c`
  ph$1c56b      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1c570      lda   RELOAD  `lda ($2b),Y`
  ph$1c578      lda   RELOAD  `lda $24`
  ph$1c57c      lda   RELOAD  `lda $1a`
  ph$1c580      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c56b `lda ($2b),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c56d      sta   STORE  RAW 写回 `sta $2d`
  ph$1c570      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1c578      lda   RELOAD  `lda $24`
  ph$1c57c      lda   RELOAD  `lda $1a`
  ph$1c580      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c570 `lda ($2b),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c572      sta   STORE  RAW 写回 `sta $2e`
  ph$1c578      lda   RELOAD  `lda $24`（血统断）
  ph$1c57c      lda   RELOAD  `lda $1a`
  ph$1c580      jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c585 `lda ($2d),Y` @cam_scroll_emit_c3f4（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c58a      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1c590      bne   BRANCH  标志←DERIVE 分支 `bne ph$1c578`
  ph$1c578[t]  lda   RELOAD  `lda $24`（血统断）
  ph$1c57c[t]  lda   RELOAD  `lda $1a`
  ph$1c580[t]  jsr   OPACITY_CALL  `jsr $c326`
```

### ph$1c8ee `lda ($6),Y` @record_index_guard_c8ad（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1c8f0      sta   STORE  RAW 写回 `sta $13`
  ph$1c8f2      jsr   OPACITY_CALL  `jsr $c997`（血统带进 callee）
```

### ph$1c933 `eor ($c9),Y` @div16_by_240（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:eor

```
  ph$1c933      eor   AT_READ  读数在读取指令本身里就地参与运算（eor `eor ($c9),Y`）
  ph$1c935      eor   RELOAD  `eor $67c9,X`（血统断）
  ph$1c955      ora   RELOAD  `ora ($1,X)`
  ph$1c959      ora   RELOAD  `ora ($1,X)`
  ph$1c95b      ora   RELOAD  `ora $6`
  ph$1c95f      bmi   BRANCH  标志←ora 分支 `bmi ph$1c991`
  ph$1c961[f]  ora   RELOAD  `ora #$2f`
  ph$1c966[f]  asl   RELOAD  `asl #$0`
  ph$1c96d[f]  ora   RELOAD  `ora ($0),Y`
  ph$1c974[f]  bpl   BRANCH  标志←ora 分支 `bpl ph$1c986`
  ph$1c978[f]  ora   RELOAD  `ora $18,X`
  ph$1c980[f]  ora   RELOAD  `ora $1e12,X`
  ph$1c983[f]  and   RELOAD  `and ($1f,X)`
  ph$1c985[f]  jsr   OPACITY_CALL  `jsr $2400`
  ph$1c98d[t]  and   RELOAD  `and #$29`
  ph$1c98f[t]  rol   RELOAD  `rol #$22`
```

### ph$1c955 `ora ($1,X)` @div16_by_240（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$1c955      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$1c959      ora   RELOAD  `ora ($1,X)`（血统断）
  ph$1c95b      ora   RELOAD  `ora $6`
  ph$1c95f      bmi   BRANCH  标志←ora 分支 `bmi ph$1c991`
  ph$1c961[f]  ora   RELOAD  `ora #$2f`
  ph$1c966[f]  asl   RELOAD  `asl #$0`
  ph$1c96d[f]  ora   RELOAD  `ora ($0),Y`
  ph$1c974[f]  bpl   BRANCH  标志←ora 分支 `bpl ph$1c986`
  ph$1c978[f]  ora   RELOAD  `ora $18,X`
  ph$1c980[f]  ora   RELOAD  `ora $1e12,X`
  ph$1c983[f]  and   RELOAD  `and ($1f,X)`
  ph$1c985[f]  jsr   OPACITY_CALL  `jsr $2400`
  ph$1c98d[t]  and   RELOAD  `and #$29`
  ph$1c98f[t]  rol   RELOAD  `rol #$22`
```

### ph$1c959 `ora ($1,X)` @div16_by_240（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora

```
  ph$1c959      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($1,X)`）
  ph$1c95b      ora   RELOAD  `ora $6`（血统断）
  ph$1c95f      bmi   BRANCH  标志←ora 分支 `bmi ph$1c991`
  ph$1c961[f]  ora   RELOAD  `ora #$2f`
  ph$1c966[f]  asl   RELOAD  `asl #$0`
  ph$1c96d[f]  ora   RELOAD  `ora ($0),Y`
  ph$1c974[f]  bpl   BRANCH  标志←ora 分支 `bpl ph$1c986`
  ph$1c978[f]  ora   RELOAD  `ora $18,X`
  ph$1c980[f]  ora   RELOAD  `ora $1e12,X`
  ph$1c983[f]  and   RELOAD  `and ($1f,X)`
  ph$1c985[f]  jsr   OPACITY_CALL  `jsr $2400`
  ph$1c98d[t]  and   RELOAD  `and #$29`
  ph$1c98f[t]  rol   RELOAD  `rol #$22`
```

### ph$1c96d `ora ($0),Y` @div16_by_240（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:ora + GATE_BIT7:bpl + MASK_OTHER

```
  ph$1c96d      ora   AT_READ  读数在读取指令本身里就地参与运算（ora `ora ($0),Y`）
  ph$1c974      bpl   BRANCH  标志←READ 分支 `bpl ph$1c986`
  ph$1c978[f]  ora   RELOAD  `ora $18,X`（血统断）
  ph$1c980[f]  ora   RELOAD  `ora $1e12,X`
  ph$1c983[f]  and   RELOAD  `and ($1f,X)`
  ph$1c985[f]  jsr   OPACITY_CALL  `jsr $2400`
  ph$1c987[t]  bit   BIT  值与 #$25 相与出标志（COMBINE:ora）
  ph$1c98d[t]  and   MASK  and #$29
  ph$1c98f[t]  rol   RELOAD  `rol #$22`（血统断）
```

### ph$1c983 `and ($1f,X)` @div16_by_240（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:and

```
  ph$1c983      and   AT_READ  读数在读取指令本身里就地参与运算（and `and ($1f,X)`）
  ph$1c985      jsr   OPACITY_CALL  `jsr $2400`（血统带进 callee）
```

### ph$1cd41 `lda ($29),Y` @cmd_script_exec_cd20（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$6 + STORE_OUT

```
  ph$1cd43      cmp   CMP  RAW 比对 #$6
  ph$1cd45      bcc   BRANCH  标志←CMP 分支 `bcc ph$1cd66`
  ph$1cd47[f]  tax   CARRY  X←RAW
  ph$1cd48[f]  lda   RELOAD  `lda $0498`（血统断）
  ph$1cd4c[f]  stx   STORE  RAW 写回 `stx $0498`
  ph$1cd51[f]  lda   RELOAD  `lda $0499`
  ph$1cd55[f]  stx   STORE  RAW+1+1 写回 `stx $0499`
  ph$1cd58[f]  jsr   OPACITY_CALL  `jsr $fefd`（血统带进 callee）
  ph$1cd66[t]  jsr   OPACITY_CALL  `jsr $ff2d`（血统带进 callee）
```

### ph$1cd6b `lda ($29),Y` @cmd_script_exec_cd20（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1cd6d      sta   STORE  RAW 写回 `sta $048f`
  ph$1cd72      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1cd78      lda   RELOAD  `lda ($29),Y`
  ph$1cd7e      lda   RELOAD  `lda ($29),Y`
  ph$1cd84      lda   RELOAD  `lda ($29),Y`
  ph$1cd8b      lda   RELOAD  `lda ($29),Y`
  ph$1cd8f      lda   RELOAD  `lda ($29),Y`
  ph$1cd93      pla   RELOAD  `pla $2985`
  ph$1cd96      lda   RELOAD  `lda #$20`
  ph$1cd9a      lda   RELOAD  `lda #$0`
  ph$1cda0      jsr   OPACITY_CALL  `jsr $cdc6`
```

### ph$1cd72 `lda ($29),Y` @cmd_script_exec_cd20（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1cd74      sta   STORE  RAW 写回 `sta $049c`
  ph$1cd78      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1cd7e      lda   RELOAD  `lda ($29),Y`
  ph$1cd84      lda   RELOAD  `lda ($29),Y`
  ph$1cd8b      lda   RELOAD  `lda ($29),Y`
  ph$1cd8f      lda   RELOAD  `lda ($29),Y`
  ph$1cd93      pla   RELOAD  `pla $2985`
  ph$1cd96      lda   RELOAD  `lda #$20`
  ph$1cd9a      lda   RELOAD  `lda #$0`
  ph$1cda0      jsr   OPACITY_CALL  `jsr $cdc6`
```

### ph$1cd78 `lda ($29),Y` @cmd_script_exec_cd20（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1cd7a      sta   STORE  RAW 写回 `sta $049d`
  ph$1cd7e      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1cd84      lda   RELOAD  `lda ($29),Y`
  ph$1cd8b      lda   RELOAD  `lda ($29),Y`
  ph$1cd8f      lda   RELOAD  `lda ($29),Y`
  ph$1cd93      pla   RELOAD  `pla $2985`
  ph$1cd96      lda   RELOAD  `lda #$20`
  ph$1cd9a      lda   RELOAD  `lda #$0`
  ph$1cda0      jsr   OPACITY_CALL  `jsr $cdc6`
```

### ph$1cd7e `lda ($29),Y` @cmd_script_exec_cd20（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1cd80      sta   STORE  RAW 写回 `sta $049e`
  ph$1cd84      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1cd8b      lda   RELOAD  `lda ($29),Y`
  ph$1cd8f      lda   RELOAD  `lda ($29),Y`
  ph$1cd93      pla   RELOAD  `pla $2985`
  ph$1cd96      lda   RELOAD  `lda #$20`
  ph$1cd9a      lda   RELOAD  `lda #$0`
  ph$1cda0      jsr   OPACITY_CALL  `jsr $cdc6`
```

### ph$1cd84 `lda ($29),Y` @cmd_script_exec_cd20（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1cd86      sta   STORE  RAW 写回 `sta $049f`
  ph$1cd8b      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1cd8f      lda   RELOAD  `lda ($29),Y`
  ph$1cd93      pla   RELOAD  `pla $2985`
  ph$1cd96      lda   RELOAD  `lda #$20`
  ph$1cd9a      lda   RELOAD  `lda #$0`
  ph$1cda0      jsr   OPACITY_CALL  `jsr $cdc6`
```

### ph$1cd8b `lda ($29),Y` @cmd_script_exec_cd20（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1cd8f      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1cd93      pla   RELOAD  `pla $2985`
  ph$1cd96      lda   RELOAD  `lda #$20`
  ph$1cd9a      lda   RELOAD  `lda #$0`
  ph$1cda0      jsr   OPACITY_CALL  `jsr $cdc6`
```

### ph$1cd8f `lda ($29),Y` @cmd_script_exec_cd20（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1cd91      sta   STORE  RAW 写回 `sta $2a`
  ph$1cd93      pla   RELOAD  `pla $2985`（血统断）
  ph$1cd96      lda   RELOAD  `lda #$20`
  ph$1cd9a      lda   RELOAD  `lda #$0`
  ph$1cda0      jsr   OPACITY_CALL  `jsr $cdc6`
```

### ph$1ced9 `lda ($29),Y` @cmd_stream_read_direct_ced7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1cedb      sta   STORE  RAW 写回 `sta $1a`
  ph$1cedf      rts   END  `rts $2ca5`
```

### ph$1d14c `lda $0432,X` @enemy_spawn_sweep_d140（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$1d14f      beq   BRANCH  标志←READ 分支 `beq ph$1d1cf`
  ph$1d151[f]  lda   RELOAD  `lda $03cc,X`（血统断）
  ph$1d154[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1d15b`
  ph$1d156[f]  lda   RELOAD  `lda #$0`
  ph$1d15e[f]  lda   RELOAD  `lda $03cc,X`
  ph$1d163[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d1cf`
  ph$1d165[f]  jsr   OPACITY_CALL  `jsr $d1d9`
  ph$1d1cf[t]  txa   RELOAD  `txa $88a8`
  ph$1d1d3[t]  bmi   BRANCH  标志←DERIVE 分支 `bmi ph$1d1d8`
  ph$1d15e[t]  lda   RELOAD  `lda $03cc,X`
  ph$1d163[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d1cf`
  ph$1d165[f]  jsr   OPACITY_CALL  `jsr $d1d9`
  ph$1d1cf[t]  txa   RELOAD  `txa $88a8`
  ph$1d1d3[t]  bmi   BRANCH  标志←DERIVE 分支 `bmi ph$1d1d8`
  ph$1d1cf[t]  txa   RELOAD  `txa $88a8`（血统断）
  ph$1d1d3[t]  bmi   BRANCH  标志←DERIVE 分支 `bmi ph$1d1d8`
  ph$1d1d5[f]  jmp   END  `jmp $d144`
  ph$1d1d8[t]  rts   END  `rts $488a`
```

### ph$1d151 `lda $03cc,X` @enemy_spawn_sweep_d140（WIDE_X；读笔 0／读到 1 0）
标签 OTHER:BRANCH

```
  ph$1d154      bne   BRANCH  标志←READ 分支 `bne ph$1d15b`
  ph$1d156[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$1d15e[f]  lda   RELOAD  `lda $03cc,X`
  ph$1d163[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d1cf`
  ph$1d165[f]  jsr   OPACITY_CALL  `jsr $d1d9`
  ph$1d1cf[t]  txa   RELOAD  `txa $88a8`
  ph$1d1d3[t]  bmi   BRANCH  标志←DERIVE 分支 `bmi ph$1d1d8`
  ph$1d1d5[f]  jmp   END  `jmp $d144`
  ph$1d1d8[t]  rts   END  `rts $488a`
  ph$1d15e[t]  lda   RELOAD  `lda $03cc,X`（血统断）
  ph$1d163[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d1cf`
  ph$1d165[f]  jsr   OPACITY_CALL  `jsr $d1d9`
  ph$1d1cf[t]  txa   RELOAD  `txa $88a8`
  ph$1d1d3[t]  bmi   BRANCH  标志←DERIVE 分支 `bmi ph$1d1d8`
  ph$1d1d5[f]  jmp   END  `jmp $d144`
  ph$1d1d8[t]  rts   END  `rts $488a`
```

### ph$1d15b `inc $03cc,X` @enemy_spawn_sweep_d140（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$1d15b      inc   RMW_INPLACE  就地读-改-写，值不进 A（`inc $03cc,X`）
```

### ph$1d15e `lda $03cc,X` @enemy_spawn_sweep_d140（WIDE_X；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$15

```
  ph$1d161      cmp   CMP  RAW 比对 #$15
  ph$1d163      bcc   BRANCH  标志←CMP 分支 `bcc ph$1d1cf`
  ph$1d165[f]  jsr   OPACITY_CALL  `jsr $d1d9`（血统带进 callee）
  ph$1d1cf[t]  txa   RELOAD  `txa $88a8`（血统断）
  ph$1d1d3[t]  bmi   BRANCH  标志←DERIVE 分支 `bmi ph$1d1d8`
  ph$1d1d5[f]  jmp   END  `jmp $d144`
  ph$1d1d8[t]  rts   END  `rts $488a`
```

### ph$1d172 `dec $03cc,X` @enemy_spawn_sweep_d140（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$1d172      dec   RMW_INPLACE  就地读-改-写，值不进 A（`dec $03cc,X`）
```

### ph$1d179 `inc $03cc,X` @enemy_spawn_sweep_d140（WIDE_X；读笔 0／读到 1 0）
标签 RMW_INPLACE

```
  ph$1d179      inc   RMW_INPLACE  就地读-改-写，值不进 A（`inc $03cc,X`）
```

### ph$1d25b `lda ($29),Y` @spawn_origin_prep_d1ff（ALIAS；读笔 0／读到 1 0）
标签 MASK_7F + LOW7_CMP:#$0,#$3,#$8

```
  ph$1d25d      and   MASK  and #$7f（清 bit7 留低 7 位）
  ph$1d25f      cmp   CMP  LOW7 比对 #$0
  ph$1d261      beq   BRANCH  标志←CMP 分支 `beq ph$1d26e`
  ph$1d263[f]  cmp   CMP  LOW7 比对 #$3
  ph$1d265[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1d26e`
  ph$1d267[f]  cmp   CMP  LOW7 比对 #$8
  ph$1d269[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1d26e`
  ph$1d26b[f]  jmp   END  `jmp $d28c`
  ph$1d270[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1d275[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d27a[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d27f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d283[t]  lda   RELOAD  `lda #$0`
  ph$1d289[t]  jsr   OPACITY_CALL  `jsr $d2a7`
  ph$1d270[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1d275[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d27a[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d27f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d283[t]  lda   RELOAD  `lda #$0`
  ph$1d289[t]  jsr   OPACITY_CALL  `jsr $d2a7`
  ph$1d270[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1d275[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d27a[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d27f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d283[t]  lda   RELOAD  `lda #$0`
  ph$1d289[t]  jsr   OPACITY_CALL  `jsr $d2a7`
```

### ph$1d270 `lda ($29),Y` @spawn_origin_prep_d1ff（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d272      sta   STORE  RAW 写回 `sta $2b`
  ph$1d275      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1d27a      lda   RELOAD  `lda ($29),Y`
  ph$1d27f      lda   RELOAD  `lda ($29),Y`
  ph$1d283      lda   RELOAD  `lda #$0`
  ph$1d289      jsr   OPACITY_CALL  `jsr $d2a7`
```

### ph$1d275 `lda ($29),Y` @spawn_origin_prep_d1ff（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d277      sta   STORE  RAW 写回 `sta $2c`
  ph$1d27a      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1d27f      lda   RELOAD  `lda ($29),Y`
  ph$1d283      lda   RELOAD  `lda #$0`
  ph$1d289      jsr   OPACITY_CALL  `jsr $d2a7`
```

### ph$1d27a `lda ($29),Y` @spawn_origin_prep_d1ff（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d27c      sta   STORE  RAW 写回 `sta $1b`
  ph$1d27f      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1d283      lda   RELOAD  `lda #$0`
  ph$1d289      jsr   OPACITY_CALL  `jsr $d2a7`
```

### ph$1d27f `lda ($29),Y` @spawn_origin_prep_d1ff（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d281      sta   STORE  RAW 写回 `sta $1c`
  ph$1d283      lda   RELOAD  `lda #$0`（血统断）
  ph$1d289      jsr   OPACITY_CALL  `jsr $d2a7`
```

### ph$1d2b1 `lda ($2b),Y` @spawn_record_clip_d2a7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d2b3      sta   STORE  RAW 写回 `sta $1f`
  ph$1d2b7      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1d2bd      lda   RELOAD  `lda ($2b),Y`
  ph$1d2c2      lda   RELOAD  `lda ($2b),Y`
  ph$1d2c6      jsr   OPACITY_CALL  `jsr $d420`
```

### ph$1d2b7 `lda ($2b),Y` @spawn_record_clip_d2a7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d2b9      sta   STORE  RAW 写回 `sta $20`
  ph$1d2bd      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1d2c2      lda   RELOAD  `lda ($2b),Y`
  ph$1d2c6      jsr   OPACITY_CALL  `jsr $d420`
```

### ph$1d2bd `lda ($2b),Y` @spawn_record_clip_d2a7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d2bf      sta   STORE  RAW 写回 `sta $2d`
  ph$1d2c2      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1d2c6      jsr   OPACITY_CALL  `jsr $d420`
```

### ph$1d2c2 `lda ($2b),Y` @spawn_record_clip_d2a7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d2c4      sta   STORE  RAW 写回 `sta $2e`
  ph$1d2c6      jsr   OPACITY_CALL  `jsr $d420`（血统带进 callee）
```

### ph$1d40b `lda ($2b),Y` @spawn_record_clip_d2a7（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$1d40d      bpl   BRANCH  标志←READ 分支 `bpl ph$1d410`
  ph$1d40f[f]  rts   END  `rts $2ba5`
  ph$1d410[t]  lda   RELOAD  `lda $2b`（血统断）
  ph$1d413[t]  adc   RELOAD  `adc #$4`
  ph$1d417[t]  lda   RELOAD  `lda $2c`
  ph$1d419[t]  adc   RELOAD  `adc #$0`
  ph$1d41d[t]  jmp   END  `jmp $d2a7`
```

### ph$1d422 `lda ($2d),Y` @motion_dispatch_d420（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bmi + STORE_OUT

```
  ph$1d424      bmi   BRANCH  标志←READ 分支 `bmi ph$1d445`
  ph$1d426[f]  sta   STORE  RAW 写回 `sta $2f`
  ph$1d42a[f]  lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d42c[f]  bpl   BRANCH  标志←LOAD 分支 `bpl ph$1d430`
  ph$1d42e[f]  lda   RELOAD  `lda #$0`
  ph$1d434[f]  ora   RELOAD  `ora $2f`
  ph$1d436[f]  asl   RELOAD  `asl #$a8`
  ph$1d438[f]  lda   RELOAD  `lda $d446,Y`
  ph$1d43d[f]  lda   RELOAD  `lda $d447,Y`
  ph$1d445[f]  rts   END  `rts $d466`
  ph$1d434[t]  ora   RELOAD  `ora $2f`
  ph$1d436[t]  asl   RELOAD  `asl #$a8`
  ph$1d438[t]  lda   RELOAD  `lda $d446,Y`
  ph$1d43d[t]  lda   RELOAD  `lda $d447,Y`
  ph$1d445[t]  rts   END  `rts $d466`
  ph$1d445[t]  rts   END  `rts $d466`
```

### ph$1d42a `lda ($2d),Y` @motion_dispatch_d420（ALIAS；读笔 0／读到 1 0）
标签 GATE_BIT7:bpl

```
  ph$1d42c      bpl   BRANCH  标志←READ 分支 `bpl ph$1d430`
  ph$1d42e[f]  lda   RELOAD  `lda #$0`（血统断）
  ph$1d434[f]  ora   RELOAD  `ora $2f`
  ph$1d436[f]  asl   RELOAD  `asl #$a8`
  ph$1d438[f]  lda   RELOAD  `lda $d446,Y`
  ph$1d43d[f]  lda   RELOAD  `lda $d447,Y`
  ph$1d445[f]  rts   END  `rts $d466`
  ph$1d434[t]  ora   RELOAD  `ora $2f`（血统断）
  ph$1d436[t]  asl   RELOAD  `asl #$a8`
  ph$1d438[t]  lda   RELOAD  `lda $d446,Y`
  ph$1d43d[t]  lda   RELOAD  `lda $d447,Y`
  ph$1d445[t]  rts   END  `rts $d466`
```

### ph$1d468 `lda ($2d),Y` @motion_arm_copy_d466（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d46a      sta   STORE  RAW 写回 `sta $21`
  ph$1d46d      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d473      lda   RELOAD  `lda ($2d),Y`
  ph$1d478      lda   RELOAD  `lda ($2d),Y`
  ph$1d47c      jmp   END  `jmp $d59d`
```

### ph$1d46d `lda ($2d),Y` @motion_arm_copy_d466（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d46f      sta   STORE  RAW 写回 `sta $22`
  ph$1d473      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d478      lda   RELOAD  `lda ($2d),Y`
  ph$1d47c      jmp   END  `jmp $d59d`
```

### ph$1d473 `lda ($2d),Y` @motion_arm_copy_d466（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d475      sta   STORE  RAW 写回 `sta $23`
  ph$1d478      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d47c      jmp   END  `jmp $d59d`
```

### ph$1d478 `lda ($2d),Y` @motion_arm_copy_d466（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d47a      sta   STORE  RAW 写回 `sta $24`
  ph$1d47c      jmp   END  `jmp $d59d`
```

### ph$1d481 `lda ($2d),Y` @motion_arm_abs_off_d47f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d483      sta   STORE  RAW 写回 `sta $21`
  ph$1d486      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d48d      lda   RELOAD  `lda ($2d),Y`
  ph$1d48f      adc   RELOAD  `adc $1d`
  ph$1d494      lda   RELOAD  `lda ($2d),Y`
  ph$1d496      adc   RELOAD  `adc $1e`
  ph$1d49b      lda   RELOAD  `lda $21`
  ph$1d49e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a3      lda   RELOAD  `lda $22`
  ph$1d4a5      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a9      jmp   END  `jmp $d59d`
```

### ph$1d486 `lda ($2d),Y` @motion_arm_abs_off_d47f（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d488      sta   STORE  RAW 写回 `sta $22`
  ph$1d48d      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d48f      adc   RELOAD  `adc $1d`
  ph$1d494      lda   RELOAD  `lda ($2d),Y`
  ph$1d496      adc   RELOAD  `adc $1e`
  ph$1d49b      lda   RELOAD  `lda $21`
  ph$1d49e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a3      lda   RELOAD  `lda $22`
  ph$1d4a5      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a9      jmp   END  `jmp $d59d`
```

### ph$1d48d `lda ($2d),Y` @motion_arm_abs_off_d47f（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d48f      adc   RELOAD  `adc $1d`（血统断）
  ph$1d494      lda   RELOAD  `lda ($2d),Y`
  ph$1d496      adc   RELOAD  `adc $1e`
  ph$1d49b      lda   RELOAD  `lda $21`
  ph$1d49e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a3      lda   RELOAD  `lda $22`
  ph$1d4a5      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a9      jmp   END  `jmp $d59d`
```

### ph$1d494 `lda ($2d),Y` @motion_arm_abs_off_d47f（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d496      adc   RELOAD  `adc $1e`（血统断）
  ph$1d49b      lda   RELOAD  `lda $21`
  ph$1d49e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a3      lda   RELOAD  `lda $22`
  ph$1d4a5      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a9      jmp   END  `jmp $d59d`
```

### ph$1d49e `sbc ($2d),Y` @motion_arm_abs_off_d47f（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc + STORE_OUT

```
  ph$1d49e      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2d),Y`）
  ph$1d4a0      sta   STORE  COMBINE:sbc 写回 `sta $1f`
  ph$1d4a3      lda   RELOAD  `lda $22`（血统断）
  ph$1d4a5      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d4a9      jmp   END  `jmp $d59d`
```

### ph$1d4a5 `sbc ($2d),Y` @motion_arm_abs_off_d47f（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc + STORE_OUT

```
  ph$1d4a5      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2d),Y`）
  ph$1d4a7      sta   STORE  COMBINE:sbc 写回 `sta $20`
  ph$1d4a9      jmp   END  `jmp $d59d`
```

### ph$1d4ae `lda ($2d),Y` @motion_arm_diff_d4ac（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d4b0      sta   STORE  RAW 写回 `sta $21`
  ph$1d4b3      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d4b9      lda   RELOAD  `lda ($2d),Y`
  ph$1d4bc      sbc   RELOAD  `sbc $1f`
  ph$1d4c1      lda   RELOAD  `lda ($2d),Y`
  ph$1d4c3      sbc   RELOAD  `sbc $20`
  ph$1d4c8      lda   RELOAD  `lda ($2d),Y`
  ph$1d4cb      sbc   RELOAD  `sbc $21`
  ph$1d4d0      lda   RELOAD  `lda ($2d),Y`
  ph$1d4d2      sbc   RELOAD  `sbc $22`
  ph$1d4d6      jmp   END  `jmp $d59d`
```

### ph$1d4b3 `lda ($2d),Y` @motion_arm_diff_d4ac（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d4b5      sta   STORE  RAW 写回 `sta $22`
  ph$1d4b9      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d4bc      sbc   RELOAD  `sbc $1f`
  ph$1d4c1      lda   RELOAD  `lda ($2d),Y`
  ph$1d4c3      sbc   RELOAD  `sbc $20`
  ph$1d4c8      lda   RELOAD  `lda ($2d),Y`
  ph$1d4cb      sbc   RELOAD  `sbc $21`
  ph$1d4d0      lda   RELOAD  `lda ($2d),Y`
  ph$1d4d2      sbc   RELOAD  `sbc $22`
  ph$1d4d6      jmp   END  `jmp $d59d`
```

### ph$1d4b9 `lda ($2d),Y` @motion_arm_diff_d4ac（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d4bc      sbc   RELOAD  `sbc $1f`（血统断）
  ph$1d4c1      lda   RELOAD  `lda ($2d),Y`
  ph$1d4c3      sbc   RELOAD  `sbc $20`
  ph$1d4c8      lda   RELOAD  `lda ($2d),Y`
  ph$1d4cb      sbc   RELOAD  `sbc $21`
  ph$1d4d0      lda   RELOAD  `lda ($2d),Y`
  ph$1d4d2      sbc   RELOAD  `sbc $22`
  ph$1d4d6      jmp   END  `jmp $d59d`
```

### ph$1d4c1 `lda ($2d),Y` @motion_arm_diff_d4ac（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d4c3      sbc   RELOAD  `sbc $20`（血统断）
  ph$1d4c8      lda   RELOAD  `lda ($2d),Y`
  ph$1d4cb      sbc   RELOAD  `sbc $21`
  ph$1d4d0      lda   RELOAD  `lda ($2d),Y`
  ph$1d4d2      sbc   RELOAD  `sbc $22`
  ph$1d4d6      jmp   END  `jmp $d59d`
```

### ph$1d4c8 `lda ($2d),Y` @motion_arm_diff_d4ac（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d4cb      sbc   RELOAD  `sbc $21`（血统断）
  ph$1d4d0      lda   RELOAD  `lda ($2d),Y`
  ph$1d4d2      sbc   RELOAD  `sbc $22`
  ph$1d4d6      jmp   END  `jmp $d59d`
```

### ph$1d4d0 `lda ($2d),Y` @motion_arm_diff_d4ac（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d4d2      sbc   RELOAD  `sbc $22`（血统断）
  ph$1d4d6      jmp   END  `jmp $d59d`
```

### ph$1d4db `lda ($2d),Y` @motion_arm_set_anchor_d4d9（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d4dd      sta   STORE  RAW 写回 `sta $1d`
  ph$1d4e0      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d4e4      jmp   END  `jmp $d59d`
```

### ph$1d4e0 `lda ($2d),Y` @motion_arm_set_anchor_d4d9（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d4e2      sta   STORE  RAW 写回 `sta $1e`
  ph$1d4e4      jmp   END  `jmp $d59d`
```

### ph$1d4e9 `lda ($2d),Y` @motion_arm_vel_sub_d4e7（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d4ec      adc   RELOAD  `adc $1f`（血统断）
  ph$1d4f1      lda   RELOAD  `lda ($2d),Y`
  ph$1d4f3      adc   RELOAD  `adc $20`
  ph$1d4f9      lda   RELOAD  `lda ($2d),Y`
  ph$1d4fe      lda   RELOAD  `lda ($2d),Y`
  ph$1d504      lda   RELOAD  `lda $23`
  ph$1d507      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d50c      lda   RELOAD  `lda $24`
  ph$1d50e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d512      jmp   END  `jmp $d59d`
```

### ph$1d4f1 `lda ($2d),Y` @motion_arm_vel_sub_d4e7（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d4f3      adc   RELOAD  `adc $20`（血统断）
  ph$1d4f9      lda   RELOAD  `lda ($2d),Y`
  ph$1d4fe      lda   RELOAD  `lda ($2d),Y`
  ph$1d504      lda   RELOAD  `lda $23`
  ph$1d507      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d50c      lda   RELOAD  `lda $24`
  ph$1d50e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d512      jmp   END  `jmp $d59d`
```

### ph$1d4f9 `lda ($2d),Y` @motion_arm_vel_sub_d4e7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d4fb      sta   STORE  RAW 写回 `sta $23`
  ph$1d4fe      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d504      lda   RELOAD  `lda $23`
  ph$1d507      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d50c      lda   RELOAD  `lda $24`
  ph$1d50e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d512      jmp   END  `jmp $d59d`
```

### ph$1d4fe `lda ($2d),Y` @motion_arm_vel_sub_d4e7（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d500      sta   STORE  RAW 写回 `sta $24`
  ph$1d504      lda   RELOAD  `lda $23`（血统断）
  ph$1d507      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d50c      lda   RELOAD  `lda $24`
  ph$1d50e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d512      jmp   END  `jmp $d59d`
```

### ph$1d507 `sbc ($2d),Y` @motion_arm_vel_sub_d4e7（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc + STORE_OUT

```
  ph$1d507      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2d),Y`）
  ph$1d509      sta   STORE  COMBINE:sbc 写回 `sta $1d`
  ph$1d50c      lda   RELOAD  `lda $24`（血统断）
  ph$1d50e      sbc   RELOAD  `sbc ($2d),Y`
  ph$1d512      jmp   END  `jmp $d59d`
```

### ph$1d50e `sbc ($2d),Y` @motion_arm_vel_sub_d4e7（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc + STORE_OUT

```
  ph$1d50e      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($2d),Y`）
  ph$1d510      sta   STORE  COMBINE:sbc 写回 `sta $1e`
  ph$1d512      jmp   END  `jmp $d59d`
```

### ph$1d517 `lda ($2d),Y` @motion_arm_two_offsets_d515（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d51a      adc   RELOAD  `adc $1d`（血统断）
  ph$1d51f      lda   RELOAD  `lda ($2d),Y`
  ph$1d521      adc   RELOAD  `adc $1e`
  ph$1d527      lda   RELOAD  `lda ($2d),Y`
  ph$1d52a      adc   RELOAD  `adc $1f`
  ph$1d52f      lda   RELOAD  `lda ($2d),Y`
  ph$1d531      adc   RELOAD  `adc $20`
  ph$1d535      jmp   END  `jmp $d59d`
```

### ph$1d51f `lda ($2d),Y` @motion_arm_two_offsets_d515（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d521      adc   RELOAD  `adc $1e`（血统断）
  ph$1d527      lda   RELOAD  `lda ($2d),Y`
  ph$1d52a      adc   RELOAD  `adc $1f`
  ph$1d52f      lda   RELOAD  `lda ($2d),Y`
  ph$1d531      adc   RELOAD  `adc $20`
  ph$1d535      jmp   END  `jmp $d59d`
```

### ph$1d527 `lda ($2d),Y` @motion_arm_two_offsets_d515（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d52a      adc   RELOAD  `adc $1f`（血统断）
  ph$1d52f      lda   RELOAD  `lda ($2d),Y`
  ph$1d531      adc   RELOAD  `adc $20`
  ph$1d535      jmp   END  `jmp $d59d`
```

### ph$1d52f `lda ($2d),Y` @motion_arm_two_offsets_d515（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d531      adc   RELOAD  `adc $20`（血统断）
  ph$1d535      jmp   END  `jmp $d59d`
```

### ph$1d53a `lda ($2d),Y` @motion_arm_sub_d538（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d53d      sbc   RELOAD  `sbc $1d`（血统断）
  ph$1d542      lda   RELOAD  `lda ($2d),Y`
  ph$1d544      sbc   RELOAD  `sbc $1e`
  ph$1d54a      lda   RELOAD  `lda ($2d),Y`
  ph$1d54e      lda   RELOAD  `lda ($2d),Y`
  ph$1d552      jmp   END  `jmp $d59d`
```

### ph$1d542 `lda ($2d),Y` @motion_arm_sub_d538（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d544      sbc   RELOAD  `sbc $1e`（血统断）
  ph$1d54a      lda   RELOAD  `lda ($2d),Y`
  ph$1d54e      lda   RELOAD  `lda ($2d),Y`
  ph$1d552      jmp   END  `jmp $d59d`
```

### ph$1d54a `lda ($2d),Y` @motion_arm_sub_d538（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d54c      sta   STORE  RAW 写回 `sta $23`
  ph$1d54e      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d552      jmp   END  `jmp $d59d`
```

### ph$1d54e `lda ($2d),Y` @motion_arm_sub_d538（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d550      sta   STORE  RAW 写回 `sta $23`
  ph$1d552      jmp   END  `jmp $d59d`
```

### ph$1d557 `lda ($2d),Y` @motion_arm_swap_diff_d555（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d55a      sbc   RELOAD  `sbc $1f`（血统断）
  ph$1d55f      lda   RELOAD  `lda ($2d),Y`
  ph$1d561      sbc   RELOAD  `sbc $20`
  ph$1d567      lda   RELOAD  `lda ($2d),Y`
  ph$1d56a      sbc   RELOAD  `sbc $1d`
  ph$1d56f      lda   RELOAD  `lda ($2d),Y`
  ph$1d571      sbc   RELOAD  `sbc $1e`
  ph$1d575      jmp   END  `jmp $d59d`
```

### ph$1d55f `lda ($2d),Y` @motion_arm_swap_diff_d555（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d561      sbc   RELOAD  `sbc $20`（血统断）
  ph$1d567      lda   RELOAD  `lda ($2d),Y`
  ph$1d56a      sbc   RELOAD  `sbc $1d`
  ph$1d56f      lda   RELOAD  `lda ($2d),Y`
  ph$1d571      sbc   RELOAD  `sbc $1e`
  ph$1d575      jmp   END  `jmp $d59d`
```

### ph$1d567 `lda ($2d),Y` @motion_arm_swap_diff_d555（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d56a      sbc   RELOAD  `sbc $1d`（血统断）
  ph$1d56f      lda   RELOAD  `lda ($2d),Y`
  ph$1d571      sbc   RELOAD  `sbc $1e`
  ph$1d575      jmp   END  `jmp $d59d`
```

### ph$1d56f `lda ($2d),Y` @motion_arm_swap_diff_d555（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1d571      sbc   RELOAD  `sbc $1e`（血统断）
  ph$1d575      jmp   END  `jmp $d59d`
```

### ph$1d57a `lda ($2d),Y` @motion_arm_set_b_rts_d578（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d57c      sta   STORE  RAW 写回 `sta $1f`
  ph$1d57f      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d583      rts   END  `rts $01a0`
```

### ph$1d57f `lda ($2d),Y` @motion_arm_set_b_rts_d578（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d581      sta   STORE  RAW 写回 `sta $20`
  ph$1d583      rts   END  `rts $01a0`
```

### ph$1d586 `lda ($2d),Y` @motion_arm_set_ba_d584（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d588      sta   STORE  RAW 写回 `sta $1f`
  ph$1d58b      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d591      lda   RELOAD  `lda ($2d),Y`
  ph$1d596      lda   RELOAD  `lda ($2d),Y`
  ph$1d59a      jmp   END  `jmp $d59d`
```

### ph$1d58b `lda ($2d),Y` @motion_arm_set_ba_d584（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d58d      sta   STORE  RAW 写回 `sta $20`
  ph$1d591      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d596      lda   RELOAD  `lda ($2d),Y`
  ph$1d59a      jmp   END  `jmp $d59d`
```

### ph$1d591 `lda ($2d),Y` @motion_arm_set_ba_d584（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d593      sta   STORE  RAW 写回 `sta $1d`
  ph$1d596      lda   RELOAD  `lda ($2d),Y`（血统断）
  ph$1d59a      jmp   END  `jmp $d59d`
```

### ph$1d596 `lda ($2d),Y` @motion_arm_set_ba_d584（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1d598      sta   STORE  RAW 写回 `sta $1e`
  ph$1d59a      jmp   END  `jmp $d59d`
```

### ph$1d77a `lda ($29),Y` @sprite_seq_reload_d741（ALIAS；读笔 0／读到 1 0）
标签 MASK_OTHER + FULLBYTE_CMP:$640 + STORE_OUT

```
  ph$1d77c      cmp   CMP  RAW 比对 $640
  ph$1d77f      bcc   BRANCH  标志←CMP 分支 `bcc ph$1d78c`
  ph$1d781[f]  and   MASK  and #$f
  ph$1d783[f]  sta   STORE  MASK:$f 写回 `sta $19`
  ph$1d785[f]  lda   RELOAD  `lda $0640`（血统断）
  ph$1d788[f]  sbc   RELOAD  `sbc #$10`
  ph$1d78a[f]  ora   RELOAD  `ora $19`
  ph$1d793[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d770`
  ph$1d798[f]  lda   RELOAD  `lda $063f`
  ph$1d79b[f]  and   RELOAD  `and #$2`
  ph$1d79d[f]  bne   BRANCH  标志←and 分支 `bne ph$1d7f6`
  ph$1d79f[f]  lda   RELOAD  `lda $0490`
  ph$1d7a5[f]  asl   RELOAD  `asl #$aa`
  ph$1d7a7[f]  lda   RELOAD  `lda $e360,X`
  ph$1d7ac[f]  lda   RELOAD  `lda $e361,X`
  ph$1d7b4[f]  lda   RELOAD  `lda #$3f`
  ph$1d7ba[f]  lda   RELOAD  `lda #$10`
  ph$1d7c0[f]  lda   RELOAD  `lda #$0`
  ph$1d7c6[f]  lda   RELOAD  `lda #$10`
  ph$1d7ce[f]  lda   RELOAD  `lda $0640`
  ph$1d7d1[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1d7d8`
  ph$1d7f6[t]  rts   END  `rts $00a2`
  ph$1d770[t]  lda   RELOAD  `lda $0640`
  ph$1d773[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$1d77a`
  ph$1d775[f]  lda   RELOAD  `lda #$f`
  ph$1d777[f]  jmp   END  `jmp $d78c`
  ph$1d77a[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d77f[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d78c`
  ph$1d78c[t]  sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1d793[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d770`
  ph$1d798[f]  lda   RELOAD  `lda $063f`（血统断）
  ph$1d79b[f]  and   RELOAD  `and #$2`
  ph$1d79d[f]  bne   BRANCH  标志←and 分支 `bne ph$1d7f6`
  ph$1d79f[f]  lda   RELOAD  `lda $0490`
  ph$1d7a5[f]  asl   RELOAD  `asl #$aa`
  ph$1d7a7[f]  lda   RELOAD  `lda $e360,X`
  ph$1d7ac[f]  lda   RELOAD  `lda $e361,X`
  ph$1d7b4[f]  lda   RELOAD  `lda #$3f`
  ph$1d7ba[f]  lda   RELOAD  `lda #$10`
  ph$1d7c0[f]  lda   RELOAD  `lda #$0`
  ph$1d7c6[f]  lda   RELOAD  `lda #$10`
  ph$1d7ce[f]  lda   RELOAD  `lda $0640`
  ph$1d7d1[f]  bne   BRANCH  标志←LOAD 分支 `bne ph$1d7d8`
  ph$1d7f6[t]  rts   END  `rts $00a2`
  ph$1d770[t]  lda   RELOAD  `lda $0640`（血统断）
  ph$1d773[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$1d77a`
  ph$1d775[f]  lda   RELOAD  `lda #$f`
  ph$1d777[f]  jmp   END  `jmp $d78c`
  ph$1d77a[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d77f[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d78c`
```

### ph$1d7d8 `lda ($29),Y` @sprite_seq_reload_d741（ALIAS；读笔 0／读到 1 0）
标签 MASK_OTHER + FULLBYTE_CMP:$640 + STORE_OUT

```
  ph$1d7da      cmp   CMP  RAW 比对 $640
  ph$1d7dd      bcc   BRANCH  标志←CMP 分支 `bcc ph$1d7ea`
  ph$1d7df[f]  and   MASK  and #$f
  ph$1d7e1[f]  sta   STORE  MASK:$f 写回 `sta $19`
  ph$1d7e3[f]  lda   RELOAD  `lda $0640`（血统断）
  ph$1d7e6[f]  sbc   RELOAD  `sbc #$10`
  ph$1d7e8[f]  ora   RELOAD  `ora $19`
  ph$1d7f1[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d7ce`
  ph$1d7f6[f]  rts   END  `rts $00a2`
  ph$1d7ce[t]  lda   RELOAD  `lda $0640`
  ph$1d7d1[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$1d7d8`
  ph$1d7d3[f]  lda   RELOAD  `lda #$f`
  ph$1d7d5[f]  jmp   END  `jmp $d7ea`
  ph$1d7d8[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d7dd[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d7ea`
  ph$1d7ea[t]  sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1d7f1[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d7ce`
  ph$1d7f6[f]  rts   END  `rts $00a2`
  ph$1d7ce[t]  lda   RELOAD  `lda $0640`（血统断）
  ph$1d7d1[t]  bne   BRANCH  标志←LOAD 分支 `bne ph$1d7d8`
  ph$1d7d3[f]  lda   RELOAD  `lda #$f`
  ph$1d7d5[f]  jmp   END  `jmp $d7ea`
  ph$1d7d8[t]  lda   RELOAD  `lda ($29),Y`
  ph$1d7dd[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1d7ea`
```

### ph$1dff1 `sbc ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1dff1      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($29),Y`）
  ph$1dff4      lda   RELOAD  `lda $00d1`（血统断）
  ph$1dff7      sbc   RELOAD  `sbc ($29),Y`
  ph$1dff9      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e007`
  ph$1dffc[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e002[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e009[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e00b[f]  sbc   RELOAD  `sbc $00d0`
  ph$1e00f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e011[f]  sbc   RELOAD  `sbc $00d1`
  ph$1e014[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e022`
  ph$1e017[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e01d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e024[f]  lda   RELOAD  `lda $00d2`
  ph$1e027[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[f]  lda   RELOAD  `lda $00d3`
  ph$1e02d[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e024[t]  lda   RELOAD  `lda $00d2`
  ph$1e027[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[t]  lda   RELOAD  `lda $00d3`
  ph$1e02d[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e009[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e00b[t]  sbc   RELOAD  `sbc $00d0`
  ph$1e00f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e011[t]  sbc   RELOAD  `sbc $00d1`
  ph$1e014[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e022`
  ph$1e017[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e01d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e024[f]  lda   RELOAD  `lda $00d2`
  ph$1e027[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[f]  lda   RELOAD  `lda $00d3`
  ph$1e02d[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e024[t]  lda   RELOAD  `lda $00d2`
  ph$1e027[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[t]  lda   RELOAD  `lda $00d3`
  ph$1e02d[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
```

### ph$1dff7 `sbc ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1dff7      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($29),Y`）
  ph$1dff9      bcs   BRANCH  标志←READ 分支 `bcs ph$1e007`
  ph$1dffc[f]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e002[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e009[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e00b[f]  sbc   RELOAD  `sbc $00d0`
  ph$1e00f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e011[f]  sbc   RELOAD  `sbc $00d1`
  ph$1e014[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e022`
  ph$1e017[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e01d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e024[f]  lda   RELOAD  `lda $00d2`
  ph$1e027[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[f]  lda   RELOAD  `lda $00d3`
  ph$1e02d[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e024[t]  lda   RELOAD  `lda $00d2`
  ph$1e027[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[t]  lda   RELOAD  `lda $00d3`
  ph$1e02d[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e009[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e00b[t]  sbc   RELOAD  `sbc $00d0`
  ph$1e00f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e011[t]  sbc   RELOAD  `sbc $00d1`
  ph$1e014[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e022`
  ph$1e017[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e01d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e024[f]  lda   RELOAD  `lda $00d2`
  ph$1e027[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[f]  lda   RELOAD  `lda $00d3`
  ph$1e02d[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e024[t]  lda   RELOAD  `lda $00d2`
  ph$1e027[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[t]  lda   RELOAD  `lda $00d3`
  ph$1e02d[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
```

### ph$1dffc `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1dffe      sta   STORE  RAW 写回 `sta $00d0`
  ph$1e002      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e009      lda   RELOAD  `lda ($29),Y`
  ph$1e00b      sbc   RELOAD  `sbc $00d0`
  ph$1e00f      lda   RELOAD  `lda ($29),Y`
  ph$1e011      sbc   RELOAD  `sbc $00d1`
  ph$1e014      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e022`
  ph$1e017[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e01d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e024[f]  lda   RELOAD  `lda $00d2`
  ph$1e027[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[f]  lda   RELOAD  `lda $00d3`
  ph$1e02d[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e024[t]  lda   RELOAD  `lda $00d2`
  ph$1e027[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[t]  lda   RELOAD  `lda $00d3`
  ph$1e02d[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e002 `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e004      sta   STORE  RAW 写回 `sta $00d1`
  ph$1e009      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e00b      sbc   RELOAD  `sbc $00d0`
  ph$1e00f      lda   RELOAD  `lda ($29),Y`
  ph$1e011      sbc   RELOAD  `sbc $00d1`
  ph$1e014      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e022`
  ph$1e017[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e01d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e024[f]  lda   RELOAD  `lda $00d2`
  ph$1e027[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[f]  lda   RELOAD  `lda $00d3`
  ph$1e02d[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e024[t]  lda   RELOAD  `lda $00d2`
  ph$1e027[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[t]  lda   RELOAD  `lda $00d3`
  ph$1e02d[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e009 `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e00b      sbc   RELOAD  `sbc $00d0`（血统断）
  ph$1e00f      lda   RELOAD  `lda ($29),Y`
  ph$1e011      sbc   RELOAD  `sbc $00d1`
  ph$1e014      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e022`
  ph$1e017[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e01d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e024[f]  lda   RELOAD  `lda $00d2`
  ph$1e027[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[f]  lda   RELOAD  `lda $00d3`
  ph$1e02d[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e024[t]  lda   RELOAD  `lda $00d2`
  ph$1e027[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[t]  lda   RELOAD  `lda $00d3`
  ph$1e02d[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e00f `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e011      sbc   RELOAD  `sbc $00d1`（血统断）
  ph$1e014      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e022`
  ph$1e017[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e01d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e024[f]  lda   RELOAD  `lda $00d2`
  ph$1e027[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[f]  lda   RELOAD  `lda $00d3`
  ph$1e02d[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e024[t]  lda   RELOAD  `lda $00d2`
  ph$1e027[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a[t]  lda   RELOAD  `lda $00d3`
  ph$1e02d[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e017 `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e019      sta   STORE  RAW 写回 `sta $00d0`
  ph$1e01d      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e024      lda   RELOAD  `lda $00d2`
  ph$1e027      sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a      lda   RELOAD  `lda $00d3`
  ph$1e02d      sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e01d `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e01f      sta   STORE  RAW 写回 `sta $00d1`
  ph$1e024      lda   RELOAD  `lda $00d2`（血统断）
  ph$1e027      sbc   RELOAD  `sbc ($29),Y`
  ph$1e02a      lda   RELOAD  `lda $00d3`
  ph$1e02d      sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e027 `sbc ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1e027      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($29),Y`）
  ph$1e02a      lda   RELOAD  `lda $00d3`（血统断）
  ph$1e02d      sbc   RELOAD  `sbc ($29),Y`
  ph$1e02f      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e02d `sbc ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1e02d      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($29),Y`）
  ph$1e02f      bcs   BRANCH  标志←READ 分支 `bcs ph$1e03d`
  ph$1e032[f]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e038[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e03f[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e041[f]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[f]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[f]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
  ph$1e03f[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e041[t]  sbc   RELOAD  `sbc $00d2`
  ph$1e045[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e047[t]  sbc   RELOAD  `sbc $00d3`
  ph$1e04a[t]  bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e032 `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e034      sta   STORE  RAW 写回 `sta $00d2`
  ph$1e038      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e03f      lda   RELOAD  `lda ($29),Y`
  ph$1e041      sbc   RELOAD  `sbc $00d2`
  ph$1e045      lda   RELOAD  `lda ($29),Y`
  ph$1e047      sbc   RELOAD  `sbc $00d3`
  ph$1e04a      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e038 `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e03a      sta   STORE  RAW 写回 `sta $00d3`
  ph$1e03f      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e041      sbc   RELOAD  `sbc $00d2`
  ph$1e045      lda   RELOAD  `lda ($29),Y`
  ph$1e047      sbc   RELOAD  `sbc $00d3`
  ph$1e04a      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e03f `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e041      sbc   RELOAD  `sbc $00d2`（血统断）
  ph$1e045      lda   RELOAD  `lda ($29),Y`
  ph$1e047      sbc   RELOAD  `sbc $00d3`
  ph$1e04a      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e045 `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e047      sbc   RELOAD  `sbc $00d3`（血统断）
  ph$1e04a      bcs   BRANCH  标志←sbc 分支 `bcs ph$1e058`
  ph$1e04d[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e053[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e058[f]  rts   END  `rts $00a9`
  ph$1e058[t]  rts   END  `rts $00a9`
```

### ph$1e04d `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e04f      sta   STORE  RAW 写回 `sta $00d2`
  ph$1e053      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e058      rts   END  `rts $00a9`
```

### ph$1e053 `lda ($29),Y` @stream_clamp_to_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e055      sta   STORE  RAW 写回 `sta $00d3`
  ph$1e058      rts   END  `rts $00a9`
```

### ph$1e062 `sbc ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1e062      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($29),Y`）
  ph$1e065      lda   RELOAD  `lda $2e`（血统断）
  ph$1e067      sbc   RELOAD  `sbc ($29),Y`
  ph$1e06a      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e070`
  ph$1e06c[f]  lda   RELOAD  `lda #$1`
  ph$1e071[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e073[f]  sbc   RELOAD  `sbc $2d`
  ph$1e076[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e078[f]  sbc   RELOAD  `sbc $2e`
  ph$1e07b[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e081`
  ph$1e07d[f]  lda   RELOAD  `lda #$1`
  ph$1e082[f]  lda   RELOAD  `lda $2f`
  ph$1e084[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[f]  lda   RELOAD  `lda $30`
  ph$1e089[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e082[t]  lda   RELOAD  `lda $2f`
  ph$1e084[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[t]  lda   RELOAD  `lda $30`
  ph$1e089[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e071[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e073[t]  sbc   RELOAD  `sbc $2d`
  ph$1e076[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e078[t]  sbc   RELOAD  `sbc $2e`
  ph$1e07b[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e081`
  ph$1e07d[f]  lda   RELOAD  `lda #$1`
  ph$1e082[f]  lda   RELOAD  `lda $2f`
  ph$1e084[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[f]  lda   RELOAD  `lda $30`
  ph$1e089[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e082[t]  lda   RELOAD  `lda $2f`
  ph$1e084[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[t]  lda   RELOAD  `lda $30`
  ph$1e089[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
```

### ph$1e067 `sbc ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1e067      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($29),Y`）
  ph$1e06a      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e070`
  ph$1e06c[f]  lda   RELOAD  `lda #$1`（血统断）
  ph$1e071[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e073[f]  sbc   RELOAD  `sbc $2d`
  ph$1e076[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e078[f]  sbc   RELOAD  `sbc $2e`
  ph$1e07b[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e081`
  ph$1e07d[f]  lda   RELOAD  `lda #$1`
  ph$1e082[f]  lda   RELOAD  `lda $2f`
  ph$1e084[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[f]  lda   RELOAD  `lda $30`
  ph$1e089[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e082[t]  lda   RELOAD  `lda $2f`
  ph$1e084[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[t]  lda   RELOAD  `lda $30`
  ph$1e089[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e071[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e073[t]  sbc   RELOAD  `sbc $2d`
  ph$1e076[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e078[t]  sbc   RELOAD  `sbc $2e`
  ph$1e07b[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e081`
  ph$1e07d[f]  lda   RELOAD  `lda #$1`
  ph$1e082[f]  lda   RELOAD  `lda $2f`
  ph$1e084[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[f]  lda   RELOAD  `lda $30`
  ph$1e089[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e082[t]  lda   RELOAD  `lda $2f`
  ph$1e084[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[t]  lda   RELOAD  `lda $30`
  ph$1e089[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
```

### ph$1e071 `lda ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e073      sbc   RELOAD  `sbc $2d`（血统断）
  ph$1e076      lda   RELOAD  `lda ($29),Y`
  ph$1e078      sbc   RELOAD  `sbc $2e`
  ph$1e07b      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e081`
  ph$1e07d[f]  lda   RELOAD  `lda #$1`
  ph$1e082[f]  lda   RELOAD  `lda $2f`
  ph$1e084[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[f]  lda   RELOAD  `lda $30`
  ph$1e089[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e082[t]  lda   RELOAD  `lda $2f`
  ph$1e084[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[t]  lda   RELOAD  `lda $30`
  ph$1e089[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
```

### ph$1e076 `lda ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e078      sbc   RELOAD  `sbc $2e`（血统断）
  ph$1e07b      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e081`
  ph$1e07d[f]  lda   RELOAD  `lda #$1`
  ph$1e082[f]  lda   RELOAD  `lda $2f`
  ph$1e084[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[f]  lda   RELOAD  `lda $30`
  ph$1e089[f]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e082[t]  lda   RELOAD  `lda $2f`
  ph$1e084[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e087[t]  lda   RELOAD  `lda $30`
  ph$1e089[t]  sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
```

### ph$1e084 `sbc ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1e084      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($29),Y`）
  ph$1e087      lda   RELOAD  `lda $30`（血统断）
  ph$1e089      sbc   RELOAD  `sbc ($29),Y`
  ph$1e08c      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0c3[t]  rts   END  `rts $22ad`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0c3[t]  rts   END  `rts $22ad`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0c3[t]  rts   END  `rts $22ad`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0c3[t]  rts   END  `rts $22ad`
```

### ph$1e089 `sbc ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:sbc

```
  ph$1e089      sbc   AT_READ  读数在读取指令本身里就地参与运算（sbc `sbc ($29),Y`）
  ph$1e08c      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e092`
  ph$1e08e[f]  lda   RELOAD  `lda #$1`（血统断）
  ph$1e093[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e095[f]  sbc   RELOAD  `sbc $2f`
  ph$1e098[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[f]  sbc   RELOAD  `sbc $30`
  ph$1e09d[f]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0c3[t]  rts   END  `rts $22ad`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0c3[t]  rts   END  `rts $22ad`
  ph$1e093[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e095[t]  sbc   RELOAD  `sbc $2f`
  ph$1e098[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e09a[t]  sbc   RELOAD  `sbc $30`
  ph$1e09d[t]  bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0c3[t]  rts   END  `rts $22ad`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0c3[t]  rts   END  `rts $22ad`
```

### ph$1e093 `lda ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e095      sbc   RELOAD  `sbc $2f`（血统断）
  ph$1e098      lda   RELOAD  `lda ($29),Y`
  ph$1e09a      sbc   RELOAD  `sbc $30`
  ph$1e09d      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0bc[f]  jsr   OPACITY_CALL  `jsr $e059`
  ph$1e0c1[t]  rts   END  `rts $6018`
  ph$1e0c3[t]  rts   END  `rts $22ad`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0bc[f]  jsr   OPACITY_CALL  `jsr $e059`
  ph$1e0c1[t]  rts   END  `rts $6018`
  ph$1e0c3[t]  rts   END  `rts $22ad`
```

### ph$1e098 `lda ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e09a      sbc   RELOAD  `sbc $30`（血统断）
  ph$1e09d      bcs   BRANCH  标志←DERIVE 分支 `bcs ph$1e0a3`
  ph$1e09f[f]  lda   RELOAD  `lda #$1`
  ph$1e0a3[f]  lda   RELOAD  `lda $19`
  ph$1e0a5[f]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0bc[f]  jsr   OPACITY_CALL  `jsr $e059`
  ph$1e0c1[t]  rts   END  `rts $6018`
  ph$1e0c3[t]  rts   END  `rts $22ad`
  ph$1e0a3[t]  lda   RELOAD  `lda $19`
  ph$1e0a5[t]  beq   BRANCH  标志←LOAD 分支 `beq ph$1e0c2`
  ph$1e0a7[f]  tya   RELOAD  `tya $6518`
  ph$1e0a9[f]  adc   RELOAD  `adc $29`
  ph$1e0ad[f]  lda   RELOAD  `lda $2a`
  ph$1e0af[f]  adc   RELOAD  `adc #$0`
  ph$1e0b5[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e0b8[f]  and   RELOAD  `and ($29),Y`
  ph$1e0ba[f]  bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0bc[f]  jsr   OPACITY_CALL  `jsr $e059`
  ph$1e0c1[t]  rts   END  `rts $6018`
  ph$1e0c3[t]  rts   END  `rts $22ad`
```

### ph$1e0b5 `lda ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e0b8      and   RELOAD  `and ($29),Y`（血统断）
  ph$1e0ba      bmi   BRANCH  标志←and 分支 `bmi ph$1e0c0`
  ph$1e0bc[f]  jsr   OPACITY_CALL  `jsr $e059`
  ph$1e0c1[t]  rts   END  `rts $6018`
```

### ph$1e0b8 `and ($29),Y` @four_way_in_range_test（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:and + GATE_BIT7:bmi

```
  ph$1e0b8      and   AT_READ  读数在读取指令本身里就地参与运算（and `and ($29),Y`）
  ph$1e0ba      bmi   BRANCH  标志←READ 分支 `bmi ph$1e0c0`
  ph$1e0bc[f]  jsr   OPACITY_CALL  `jsr $e059`（血统带进 callee）
  ph$1e0c1[t]  rts   END  `rts $6018`
```

### ph$1e0e7 `lda ($29),Y` @table_window_bounds（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e0e9      sta   STORE  RAW 写回 `sta $29`
  ph$1e0eb      lda   RELOAD  `lda #$0`（血统断）
  ph$1e0ef      lda   RELOAD  `lda $29`
  ph$1e0f2      adc   RELOAD  `adc #$6c`
  ph$1e0f6      lda   RELOAD  `lda $2a`
  ph$1e0f8      adc   RELOAD  `adc #$e1`
  ph$1e0fc      rts   END  `rts $e11d`
```

### ph$1e288 `lda ($29),Y` @record_write_stage_e247（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e28a      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1e291      bcc   BRANCH  标志←CMP 分支 `bcc ph$1e288`
  ph$1e288[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e291[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1e288`
  ph$1e288[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e291[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1e288`
  ph$1e288[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e291[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1e288`
```

### ph$1e2d7 `lda ($29),Y` @record_write_tileset_e296（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e2d9      sta   STORE  RAW 写回 `sta $04b1,X`
  ph$1e2e0      bcc   BRANCH  标志←CMP 分支 `bcc ph$1e2d7`
  ph$1e2d7[t]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e2e0[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1e2d7`
  ph$1e2d7[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e2e0[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1e2d7`
  ph$1e2d7[t]  lda   RELOAD  `lda ($29),Y`
  ph$1e2e0[t]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1e2d7`
```

### ph$1e84f `lda ($2b),Y` @collect_sort_entities（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e851      sta   STORE  RAW 写回 `sta $29`
  ph$1e854      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1e858      ora   RELOAD  `ora $29`
  ph$1e85a      beq   BRANCH  标志←ora 分支 `beq ph$1e85f`
  ph$1e85c[f]  jsr   OPACITY_CALL  `jsr $e86c`
  ph$1e861[t]  lda   RELOAD  `lda $d`
  ph$1e865[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1e812`
  ph$1e818[t]  lda   RELOAD  `lda $00bf,Y`
  ph$1e81c[t]  asl   RELOAD  `asl #$a8`
  ph$1e81e[t]  tya   RELOAD  `tya $8a48`
  ph$1e820[t]  txa   RELOAD  `txa $b9a8`
  ph$1e822[t]  lda   RELOAD  `lda $eb23,Y`
  ph$1e825[t]  jsr   OPACITY_CALL  `jsr $ff2d`
```

### ph$1e854 `lda ($2b),Y` @collect_sort_entities（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e856      sta   STORE  RAW 写回 `sta $2a`
  ph$1e858      ora   RELOAD  `ora $29`（血统断）
  ph$1e85a      beq   BRANCH  标志←ora 分支 `beq ph$1e85f`
  ph$1e85c[f]  jsr   OPACITY_CALL  `jsr $e86c`
  ph$1e861[t]  lda   RELOAD  `lda $d`
  ph$1e865[t]  bcs   BRANCH  标志←CMP 分支 `bcs ph$1e812`
  ph$1e818[t]  lda   RELOAD  `lda $00bf,Y`
  ph$1e81c[t]  asl   RELOAD  `asl #$a8`
  ph$1e81e[t]  tya   RELOAD  `tya $8a48`
  ph$1e820[t]  txa   RELOAD  `txa $b9a8`
  ph$1e822[t]  lda   RELOAD  `lda $eb23,Y`
  ph$1e825[t]  jsr   OPACITY_CALL  `jsr $ff2d`
```

### ph$1e873 `lda ($29),Y` @cmd_fetch_dispatch（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1e875      asl   RELOAD  `asl #$aa`（血统断）
  ph$1e878      lda   RELOAD  `lda $e885,X`
  ph$1e87d      lda   RELOAD  `lda $e886,X`
```

### ph$1e894 `lda ($29),Y` @cmd_stream2_emit_a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e896      sta   STORE  RAW 写回 `sta $1c`
  ph$1e899      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e89e      jmp   END  `jmp $e9e1`
```

### ph$1e899 `lda ($29),Y` @cmd_stream2_emit_a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e89b      sta   STORE  RAW 写回 `sta $1d`
  ph$1e89e      jmp   END  `jmp $e9e1`
```

### ph$1e8a1 `lda ($29),Y` @cmd_stream3_emit_b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e8a3      sta   STORE  RAW 写回 `sta $1c`
  ph$1e8a6      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e8ab      lda   RELOAD  `lda ($29),Y`
  ph$1e8b0      jmp   END  `jmp $ea2e`
```

### ph$1e8a6 `lda ($29),Y` @cmd_stream3_emit_b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e8a8      sta   STORE  RAW 写回 `sta $2b`
  ph$1e8ab      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e8b0      jmp   END  `jmp $ea2e`
```

### ph$1e8ab `lda ($29),Y` @cmd_stream3_emit_b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e8ad      sta   STORE  RAW 写回 `sta $2c`
  ph$1e8b0      jmp   END  `jmp $ea2e`
```

### ph$1e8ce `lda ($29),Y` @cmd_scaled_pair_emit（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e8d0      sta   STORE  RAW 写回 `sta $2b`
  ph$1e8d3      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e8d8      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1e8d3 `lda ($29),Y` @cmd_scaled_pair_emit（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e8d5      sta   STORE  RAW 写回 `sta $2c`
  ph$1e8d8      jsr   OPACITY_CALL  `jsr $e980`（血统带进 callee）
```

### ph$1e8e0 `lda ($29),Y` @cmd_nested_stream（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e8e2      sta   STORE  RAW 写回 `sta $2b`
  ph$1e8e5      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e8ec      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1e8e5 `lda ($29),Y` @cmd_nested_stream（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e8e7      sta   STORE  RAW 写回 `sta $2c`
  ph$1e8ec      jsr   OPACITY_CALL  `jsr $e980`（血统带进 callee）
```

### ph$1e90b `lda ($29),Y` @cmd_sprite_delta（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e90d      sta   STORE  RAW 写回 `sta $1e`
  ph$1e910      tya   RELOAD  `tya $a448`（血统断）
  ph$1e914      lda   RELOAD  `lda $044a,Y`
  ph$1e917      and   RELOAD  `and #$7f`
  ph$1e91a      lda   RELOAD  `lda $00bf,Y`
  ph$1e91e      lda   RELOAD  `lda $e9a7,Y`
  ph$1e927      bcc   BRANCH  标志←CMP 分支 `bcc ph$1e938`
  ph$1e92b[f]  lda   RELOAD  `lda $044a,Y`
  ph$1e92e[f]  and   RELOAD  `and #$7f`
  ph$1e931[f]  lda   RELOAD  `lda $00bf,Y`
  ph$1e935[f]  lda   RELOAD  `lda $e9c4,Y`
  ph$1e93a[f]  beq   BRANCH  标志←CMP 分支 `beq ph$1e979`
  ph$1e93c[f]  asl   RELOAD  `asl #$85`
  ph$1e93f[f]  pla   RELOAD  `pla $6518`
  ph$1e941[f]  adc   RELOAD  `adc $1d`
  ph$1e944[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e949[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e94d[f]  jsr   OPACITY_CALL  `jsr $e980`
  ph$1e979[t]  pla   RELOAD  `pla $8020`
  ph$1e97a[t]  jsr   OPACITY_CALL  `jsr $e980`
  ph$1e93a[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1e979`
  ph$1e93c[f]  asl   RELOAD  `asl #$85`
  ph$1e93f[f]  pla   RELOAD  `pla $6518`
  ph$1e941[f]  adc   RELOAD  `adc $1d`
  ph$1e944[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e949[f]  lda   RELOAD  `lda ($29),Y`
  ph$1e94d[f]  jsr   OPACITY_CALL  `jsr $e980`
  ph$1e979[t]  pla   RELOAD  `pla $8020`
  ph$1e97a[t]  jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1e944 `lda ($29),Y` @cmd_sprite_delta（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e946      sta   STORE  RAW 写回 `sta $2b`
  ph$1e949      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e94d      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1e949 `lda ($29),Y` @cmd_sprite_delta（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e94b      sta   STORE  RAW 写回 `sta $2c`
  ph$1e94d      jsr   OPACITY_CALL  `jsr $e980`（血统带进 callee）
```

### ph$1e952 `lda $044a,X` @cmd_sprite_delta（INDEX_SLOT；读笔 14320／读到 1 1028）
标签 GATE_BIT7:bpl

```
  ph$1e955      bpl   BRANCH  标志←READ 分支 `bpl ph$1e976`
  ph$1e957[f]  lda   RELOAD  `lda $2b`（血统断）
  ph$1e959[f]  ora   RELOAD  `ora $2c`
  ph$1e95b[f]  beq   BRANCH  标志←ora 分支 `beq ph$1e976`
  ph$1e95d[f]  lda   RELOAD  `lda $29`
  ph$1e960[f]  lda   RELOAD  `lda $2b`
  ph$1e964[f]  lda   RELOAD  `lda $2a`
  ph$1e967[f]  lda   RELOAD  `lda $2c`
  ph$1e96b[f]  jsr   OPACITY_CALL  `jsr $e86c`
  ph$1e976[t]  jmp   END  `jmp $e871`
  ph$1e976[t]  jmp   END  `jmp $e871`
```

### ph$1e98e `lda ($29),Y` @cmd_load_row_metric（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e990      sta   STORE  RAW 写回 `sta $1c`
  ph$1e993      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e998      tya   RELOAD  `tya $a548`
  ph$1e99a      lda   RELOAD  `lda $1a`
  ph$1e9a0      lda   RELOAD  `lda $e9a7,Y`
  ph$1e9a5      pla   RELOAD  `pla $0060`
  ph$1e9a6      rts   END  `rts $0100`
```

### ph$1e993 `lda ($29),Y` @cmd_load_row_metric（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e995      sta   STORE  RAW 写回 `sta $1e`
  ph$1e998      tya   RELOAD  `tya $a548`（血统断）
  ph$1e99a      lda   RELOAD  `lda $1a`
  ph$1e9a0      lda   RELOAD  `lda $e9a7,Y`
  ph$1e9a5      pla   RELOAD  `pla $0060`
  ph$1e9a6      rts   END  `rts $0100`
```

### ph$1e9e1 `lda ($29),Y` @cmd_emit_records_a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e9e3      sta   STORE  RAW 写回 `sta $2d`
  ph$1e9e6      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e9eb      lda   RELOAD  `lda ($29),Y`
  ph$1e9f0      lda   RELOAD  `lda ($29),Y`
  ph$1e9f7      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1e9e6 `lda ($29),Y` @cmd_emit_records_a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e9e8      sta   STORE  RAW 写回 `sta $2e`
  ph$1e9eb      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e9f0      lda   RELOAD  `lda ($29),Y`
  ph$1e9f7      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1e9eb `lda ($29),Y` @cmd_emit_records_a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e9ed      sta   STORE  RAW 写回 `sta $2f`
  ph$1e9f0      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1e9f7      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1e9f0 `lda ($29),Y` @cmd_emit_records_a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1e9f2      sta   STORE  RAW 写回 `sta $30`
  ph$1e9f7      jsr   OPACITY_CALL  `jsr $e980`（血统带进 callee）
```

### ph$1ea05 `lda ($2d),Y` @cmd_emit_records_a（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ea07      sta   STORE  RAW 写回 `sta $0201,X`
  ph$1ea0a      lda   RELOAD  `lda $1d`（血统断）
  ph$1ea0c      eor   RELOAD  `eor $1b`
  ph$1ea11      jsr   OPACITY_CALL  `jsr $ea7b`
```

### ph$1ea2e `lda ($29),Y` @cmd_emit_records_b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ea30      sta   STORE  RAW 写回 `sta $2d`
  ph$1ea33      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1ea38      lda   RELOAD  `lda ($29),Y`
  ph$1ea3d      lda   RELOAD  `lda ($29),Y`
  ph$1ea44      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1ea33 `lda ($29),Y` @cmd_emit_records_b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ea35      sta   STORE  RAW 写回 `sta $2e`
  ph$1ea38      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1ea3d      lda   RELOAD  `lda ($29),Y`
  ph$1ea44      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1ea38 `lda ($29),Y` @cmd_emit_records_b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ea3a      sta   STORE  RAW 写回 `sta $2f`
  ph$1ea3d      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1ea44      jsr   OPACITY_CALL  `jsr $e980`
```

### ph$1ea3d `lda ($29),Y` @cmd_emit_records_b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ea3f      sta   STORE  RAW 写回 `sta $30`
  ph$1ea44      jsr   OPACITY_CALL  `jsr $e980`（血统带进 callee）
```

### ph$1ea52 `lda ($2d),Y` @stage_sprite_records（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1ea54      sta   STORE  RAW 写回 `sta $0201,X`
  ph$1ea57      lda   RELOAD  `lda ($2b),Y`（血统断）
  ph$1ea59      eor   RELOAD  `eor $1b`
  ph$1ea5e      jsr   OPACITY_CALL  `jsr $ea7b`
```

### ph$1ea57 `lda ($2b),Y` @stage_sprite_records（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1ea59      eor   RELOAD  `eor $1b`（血统断）
  ph$1ea5e      jsr   OPACITY_CALL  `jsr $ea7b`
```

### ph$1ea7d `lda ($2f),Y` @object_delta_from_record（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$1ea7f      jsr   OPACITY_CALL  `jsr $eb19`（血统带进 callee）
```

### ph$1eae0 `lda ($2f),Y` @object_delta_from_record（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1eae4      adc   RELOAD  `adc $1f`（血统断）
  ph$1eae8      lda   RELOAD  `lda $20`
  ph$1eaea      adc   RELOAD  `adc #$0`
  ph$1eaed      bpl   BRANCH  标志←OTHER 分支 `bpl ph$1eaf2`
  ph$1eaf0[f]  adc   RELOAD  `adc #$ff`
  ph$1eaf4[f]  lda   RELOAD  `lda $1f`
  ph$1eaf7[f]  sbc   RELOAD  `sbc $00d2`
  ph$1eafc[f]  lda   RELOAD  `lda $20`
  ph$1eafe[f]  sbc   RELOAD  `sbc $00d3`
  ph$1eb03[f]  bne   BRANCH  标志←sbc 分支 `bne ph$1eb17`
  ph$1eb05[f]  bmi   BRANCH  标志←sbc 分支 `bmi ph$1eb17`
  ph$1eb07[f]  lda   RELOAD  `lda $1f`
  ph$1eb0b[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1eb17`
  ph$1eb18[t]  rts   END  `rts $1b24`
  ph$1eb18[t]  rts   END  `rts $1b24`
  ph$1eaf4[t]  lda   RELOAD  `lda $1f`
  ph$1eaf7[t]  sbc   RELOAD  `sbc $00d2`
  ph$1eafc[t]  lda   RELOAD  `lda $20`
  ph$1eafe[t]  sbc   RELOAD  `sbc $00d3`
  ph$1eb03[t]  bne   BRANCH  标志←sbc 分支 `bne ph$1eb17`
  ph$1eb05[f]  bmi   BRANCH  标志←sbc 分支 `bmi ph$1eb17`
  ph$1eb07[f]  lda   RELOAD  `lda $1f`
  ph$1eb0b[f]  bcc   BRANCH  标志←CMP 分支 `bcc ph$1eb17`
  ph$1eb18[t]  rts   END  `rts $1b24`
  ph$1eb18[t]  rts   END  `rts $1b24`
```

### ph$1f129 `lda ($29),Y` @demo_record_match_f110（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$e0

```
  ph$1f12b      cmp   CMP  RAW 比对 $e0
  ph$1f12d      bne   BRANCH  标志←CMP 分支 `bne ph$1f147`
  ph$1f130[f]  lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1f134[f]  bne   BRANCH  标志←CMP 分支 `bne ph$1f147`
  ph$1f138[f]  jsr   OPACITY_CALL  `jsr $f14c`
  ph$1f147[t]  lda   RELOAD  `lda #$ff`
  ph$1f14b[t]  rts   END  `rts $22ae`
  ph$1f147[t]  lda   RELOAD  `lda #$ff`（血统断）
  ph$1f14b[t]  rts   END  `rts $22ae`
```

### ph$1f130 `lda ($29),Y` @demo_record_match_f110（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:$e1

```
  ph$1f132      cmp   CMP  RAW 比对 $e1
  ph$1f134      bne   BRANCH  标志←CMP 分支 `bne ph$1f147`
  ph$1f138[f]  jsr   OPACITY_CALL  `jsr $f14c`（血统带进 callee）
  ph$1f147[t]  lda   RELOAD  `lda #$ff`（血统断）
  ph$1f14b[t]  rts   END  `rts $22ae`
```

### ph$1f13b `lda ($29),Y` @demo_record_match_f110（ALIAS；读笔 0／读到 1 0）
标签 DISCARD_BEFORE_USE

```
  ph$1f13e      and   RELOAD  `and ($29),Y`（血统断）
  ph$1f142      bne   BRANCH  标志←CMP 分支 `bne ph$1f14b`
  ph$1f146[f]  rts   END  `rts $ffa9`
  ph$1f14b[t]  rts   END  `rts $22ae`
```

### ph$1f13e `and ($29),Y` @demo_record_match_f110（ALIAS；读笔 0／读到 1 0）
标签 AT_READ:and + STORE_OUT

```
  ph$1f13e      and   AT_READ  读数在读取指令本身里就地参与运算（and `and ($29),Y`）
  ph$1f140      cmp   CMP  COMBINE:and 比对 #$ff
  ph$1f142      bne   BRANCH  标志←CMP 分支 `bne ph$1f14b`
  ph$1f144[f]  sta   STORE  COMBINE:and 写回 `sta $fd`
  ph$1f146[f]  rts   END  `rts $ffa9`
  ph$1f14b[t]  rts   END  `rts $22ae`
```

### ph$1f6b0 `lda ($29),Y` @vram_string_paint_f69b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1f6b2      sta   STORE  RAW 写回 `sta $2006`
  ph$1f6b6      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1f6bd      lda   RELOAD  `lda ($29),Y`
  ph$1f6c1      bne   BRANCH  标志←CMP 分支 `bne ph$1f6c7`
  ph$1f6c4[f]  jmp   END  `jmp $f6ac`
  ph$1f6c9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1f6d4`
  ph$1f6cb[f]  jsr   OPACITY_CALL  `jsr $f6d5`
  ph$1f6d4[t]  rts   END  `rts $20c9`
```

### ph$1f6b6 `lda ($29),Y` @vram_string_paint_f69b（ALIAS；读笔 0／读到 1 0）
标签 STORE_OUT

```
  ph$1f6b8      sta   STORE  RAW 写回 `sta $2006`
  ph$1f6bd      lda   RELOAD  `lda ($29),Y`（血统断）
  ph$1f6c1      bne   BRANCH  标志←CMP 分支 `bne ph$1f6c7`
  ph$1f6c4[f]  jmp   END  `jmp $f6ac`
  ph$1f6c9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1f6d4`
  ph$1f6cb[f]  jsr   OPACITY_CALL  `jsr $f6d5`
  ph$1f6d4[t]  rts   END  `rts $20c9`
```

### ph$1f6bd `lda ($29),Y` @vram_string_paint_f69b（ALIAS；读笔 0／读到 1 0）
标签 FULLBYTE_CMP:#$1,#$0

```
  ph$1f6bf      cmp   CMP  RAW 比对 #$1
  ph$1f6c1      bne   BRANCH  标志←CMP 分支 `bne ph$1f6c7`
  ph$1f6c4[f]  jmp   END  `jmp $f6ac`
  ph$1f6c7[t]  cmp   CMP  RAW 比对 #$0
  ph$1f6c9[t]  beq   BRANCH  标志←CMP 分支 `beq ph$1f6d4`
  ph$1f6cb[f]  jsr   OPACITY_CALL  `jsr $f6d5`（血统带进 callee）
  ph$1f6d4[t]  rts   END  `rts $20c9`
```

### ph$1fb18 `lda ($29),Y` @attract_text_driver_faaa（ALIAS；读笔 0／读到 1 0）
标签 CALL_BEFORE_USE

```
  ph$1fb1a      jsr   OPACITY_CALL  `jsr $fc04`（血统带进 callee）
```
