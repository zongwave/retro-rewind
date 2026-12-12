# P5b51 静态层：$4a..$50 命名空间写手＋守护分支（跨例程 CFG 支配集／CHK）
# 已证例程 919 条；CFG 节点 20713 条对齐指令；$4a..$50 写手 99 站；$43,x 写手 117 站
# 自检：jsr 目标不在 CFG=752／jmp 目标不在 CFG=238（非零＝这些调用/尾调用连不出去，跨例程可达性偏窄，涉及站会缺守护分支）；过程间回边 342 条（歧义例程被门掉 95 条，其体内有 jmp 尾调用 ⇒ 不猜返回点）

## A. `$4a..$50` 写手（数组归属按写指令寻址模式定）

### ph$1d19d  `sta $4a,X`  数组=$4a,x  例程=enemy_spawn_sweep_d140
- 入口 ph$1d142 守护 6 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$1d147  `bpl ph$1d14c`  绕过腿=ph$1d14c   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$1d14f  `beq ph$1d1cf`  绕过腿=ph$1d1cf
    · interior-skip      ph$1d154  `bne ph$1d15b`  绕过腿=ph$1d15b
    · dominating-no-skip ph$1d163  `bcc ph$1d1cf`  绕过腿=ph$1d1cf
    · dominating-no-skip ph$1d168  `bcs ph$1d1cf`  绕过腿=ph$1d1cf
    · dominating-no-skip ph$1d177  `bmi ph$1d1cf`  绕过腿=ph$1d1cf

### ph$0ae49  `sta $4a,X`  数组=$4a,x  例程=sprite_attr_dispatch_patch
- 入口 ph$0ae21 守护 1 条：
    · head-guard         ph$0ae3c  `bmi ph$ae65`  绕过腿=ph$0ae65   ← 本批交给动态层的预测变量
- 入口 ph$0ae5f 守护 3 条：
    · dominating-no-skip ph$0ae07  `beq ph$ae20`  绕过腿=ph$0ae20
    · interior-skip      ph$0ae3c  `bmi ph$ae65`  绕过腿=ph$0ae65
    · head-guard         ph$0ae61  `beq ph$ae65`  绕过腿=ph$0ae65   ← 本批交给动态层的预测变量

### ph$09dbf  `sta $4a,X`  数组=$4a,x  例程=clear_visible_bits
- 入口 ph$09dbb ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$105bb  `sta $4a,X`  数组=$4a,x  例程=slot_flag_reset_85ab
- 入口 ph$105ab 守护 2 条：
    · head-guard         ph$105af  `bne ph$105d2`  绕过腿=ph$105d2   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$105b5  `beq ph$105d2`  绕过腿=ph$105d2

### ph$081dd  `sta $4a,X`  数组=$4a,x  例程=slot_decay_tail_81ca
- 入口 ph$081ca 守护 1 条：
    · head-guard         ph$081d3  `bmi ph$81eb`  绕过腿=ph$081eb   ← 本批交给动态层的预测变量
- 入口 ph$081d7 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）
- 入口 ph$081df ⇒ 该入口不可达此 STA（该 STA 由别的入口/别的例程跑到）

### ph$081fd  `sta $4a,X`  数组=$4a,x  例程=slot_restart_tail_81f2
- 入口 ph$081f2 守护 1 条：
    · head-guard         ph$081f4  `bmi ph$8219`  绕过腿=ph$08219   ← 本批交给动态层的预测变量
- 入口 ph$0820b 守护 3 条：
    · head-guard         ph$08211  `bcs ph$8219`  绕过腿=ph$08219   ← 本批交给动态层的预测变量
    · interior-skip      ph$0821f  `bcc ph$8239`  绕过腿=ph$08239
    · dominating-no-skip ph$09e3d  `bne ph$9e40`  绕过腿=ph$09e40

### ph$0835f  `sta $4a,X`  数组=$4a,x  例程=slot_init_tail_a_8343
- 入口 ph$08343 守护 1 条：
    · head-guard         ph$08345  `bmi ph$8366`  绕过腿=ph$08366   ← 本批交给动态层的预测变量

### ph$083c9  `sta $4a,X`  数组=$4a,x  例程=slot_init_tail_b_83ad
- 入口 ph$083ad 守护 1 条：
    · head-guard         ph$083af  `bmi ph$83de`  绕过腿=ph$083de   ← 本批交给动态层的预测变量
- 入口 ph$083c1 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$13360  `sta $004a,Y`  数组=$4a,x  例程=slot_classify_b2dd
- 入口 ph$132dd 守护 4 条：
    · head-guard         ph$132e0  `bmi ph$132f2`  绕过腿=ph$132f2   ← 本批交给动态层的预测变量
    · interior-skip      ph$132e6  `bne ph$132f3`  绕过腿=ph$132f3
    · interior-skip      ph$1330a  `bpl ph$13315`  绕过腿=ph$13315
    · interior-skip      ph$13319  `beq ph$13336`  绕过腿=ph$13336

### ph$137f4  `sta $4c,X`  数组=$4c,x(=lda $4a,x 别名? 见 P5b22 §8)  例程=engage_state_net_b716
- 入口 ph$13716 守护 13 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$13718  `bmi ph$13724`  绕过腿=ph$13724   ← 本批交给动态层的预测变量
    · interior-skip      ph$1371e  `beq ph$13727`  绕过腿=ph$13727
    · interior-skip      ph$1372a  `beq ph$1373b`  绕过腿=ph$1373b
    · interior-skip      ph$1373f  `bne ph$13745`  绕过腿=ph$13745
    · interior-skip      ph$13763  `bne ph$1376a`  绕过腿=ph$1376a
    · dominating-no-skip ph$1376f  `bcc ph$13724`  绕过腿=ph$13724
    · interior-skip      ph$13775  `beq ph$13785`  绕过腿=ph$13785
    · interior-skip      ph$1378a  `bcs ph$13793`  绕过腿=ph$13793
    · interior-skip      ph$1379d  `bpl ph$137a8`  绕过腿=ph$137a8
    · interior-skip      ph$137af  `bne ph$137bf`  绕过腿=ph$137bf
    · interior-skip      ph$137c3  `beq ph$137cc`  绕过腿=ph$137cc
    · dominating-no-skip ph$137d1  `bne ph$1382c`  绕过腿=ph$1382c
    · interior-skip      ph$137d6  `bmi ph$137f0`  绕过腿=ph$137f0

### ph$1389d  `sta $4c,X`  数组=$4c,x(=lda $4a,x 别名? 见 P5b22 §8)  例程=timer_pair_gate_b83c
- 入口 ph$1383c 守护 4 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$13840  `beq ph$13845`  绕过腿=ph$13845   ← 本批交给动态层的预测变量
    · interior-skip      ph$13848  `beq ph$13850`  绕过腿=ph$13850
    · interior-skip      ph$13888  `bmi ph$13894`  绕过腿=ph$13894
    · dominating-no-skip ph$13897  `bmi ph$138a1`  绕过腿=ph$138a1

### ph$1930d  `sta $4c,X`  数组=$4c,x(=lda $4a,x 别名? 见 P5b22 §8)  例程=slot_stream_spawn_92f7
- 入口 ph$192f7 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$1935a  `sta $004a,Y`  数组=$4a,x  例程=slot_stream_spawn_92f7
- 入口 ph$192f7 守护 3 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$19328  `bcc ph$1936b`  绕过腿=ph$1936b   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$1932c  `beq ph$1936a`  绕过腿=ph$1936a
    · interior-skip      ph$19336  `bcs ph$19340`  绕过腿=ph$19340

### ph$195fe  `sta $4a`  数组=$4a,x  例程=player_spawn_init_95ad
- 入口 ph$195ad ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$19600  `sta $4b`  数组=$4b,x  例程=player_spawn_init_95ad
- 入口 ph$195ad ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$08585  `sta $4a,X`  数组=$4a,x  例程=slot_offset_level_8542
- 入口 ph$08542 守护 3 条：
    · head-guard         ph$08544  `bmi ph$854e`  绕过腿=ph$0854e   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$08579  `beq ph$858b`  绕过腿=ph$0858b
    · dominating-no-skip ph$0857f  `bcc ph$858b`  绕过腿=ph$0858b
- 入口 ph$08560 守护 3 条：
    · interior-skip      ph$08560  `bpl ph$856b`  绕过腿=ph$0856b
    · head-guard         ph$08579  `beq ph$858b`  绕过腿=ph$0858b   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$0857f  `bcc ph$858b`  绕过腿=ph$0858b
- 入口 ph$08544 守护 3 条：
    · interior-skip      ph$08544  `bmi ph$854e`  绕过腿=ph$0854e
    · dominating-no-skip ph$08579  `beq ph$858b`  绕过腿=ph$0858b
    · dominating-no-skip ph$0857f  `bcc ph$858b`  绕过腿=ph$0858b
- 入口 ph$08587 ⇒ 该入口不可达此 STA（该 STA 由别的入口/别的例程跑到）
- 入口 ph$08564 守护 2 条：
    · head-guard         ph$08579  `beq ph$858b`  绕过腿=ph$0858b   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$0857f  `bcc ph$858b`  绕过腿=ph$0858b

### ph$08407  `sta $4a,X`  数组=$4a,x  例程=anim_init_83eb
- 入口 ph$083eb 守护 1 条：
    · head-guard         ph$083ed  `bmi ph$840e`  绕过腿=ph$0840e   ← 本批交给动态层的预测变量

### ph$08434  `sta $4a,X`  数组=$4a,x  例程=anim_init2_8418
- 入口 ph$08418 守护 1 条：
    · head-guard         ph$0841a  `bmi ph$843b`  绕过腿=ph$0843b   ← 本批交给动态层的预测变量
- 入口 ph$08422 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$08458  `sta $4a,X`  数组=$4a,x  例程=anim_hop_8445
- 入口 ph$08445 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$08447  `bmi ph$847f`  绕过腿=ph$0847f   ← 本批交给动态层的预测变量
- 入口 ph$0846f ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$084a0  `sta $4a,X`  数组=$4a,x  例程=anim_tag_848d
- 入口 ph$0848d 守护 1 条：
    · head-guard         ph$0848f  `bmi ph$84c7`  绕过腿=ph$084c7   ← 本批交给动态层的预测变量
- 入口 ph$08503 ⇒ 该入口不可达此 STA（该 STA 由别的入口/别的例程跑到）
- 入口 ph$084b7 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$084f0  `sta $004a,Y`  数组=$4a,x  例程=anim_tag_848d
- 入口 ph$0848d 守护 1 条：
    · head-guard         ph$0848f  `bmi ph$84c7`  绕过腿=ph$084c7   ← 本批交给动态层的预测变量
- 入口 ph$08503 ⇒ 该入口不可达此 STA（该 STA 由别的入口/别的例程跑到）
- 入口 ph$084b7 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$0838c  `sta $4a,X`  数组=$4a,x  例程=anim_init3_8370
- 入口 ph$08370 守护 1 条：
    · head-guard         ph$08372  `bmi ph$8397`  绕过腿=ph$08397   ← 本批交给动态层的预测变量

### ph$085ab  `sta $4a,X`  数组=$4a,x  例程=anim_relay2_85a0
- 入口 ph$085a0 守护 1 条：
    · head-guard         ph$085a2  `bmi ph$85b2`  绕过腿=ph$085b2   ← 本批交给动态层的预测变量
- 入口 ph$085ab ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$085ea  `sta $004a,Y`  数组=$4a,x  例程=anim_opp_gate_85c2
- 入口 ph$085c2 守护 4 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$085c4  `bmi ph$85d1`  绕过腿=ph$085d1   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$085d3  `bne ph$85f8`  绕过腿=ph$085f8
    · dominating-no-skip ph$085dc  `bpl ph$85f4`  绕过腿=ph$085f4
    · dominating-no-skip ph$085e3  `bne ph$85f4`  绕过腿=ph$085f4
- 入口 ph$085e8 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）
- 入口 ph$085d3 守护 3 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · dominating-no-skip ph$085d3  `bne ph$85f8`  绕过腿=ph$085f8
    · head-guard         ph$085dc  `bpl ph$85f4`  绕过腿=ph$085f4   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$085e3  `bne ph$85f4`  绕过腿=ph$085f4

### ph$08612  `sta $4a,X`  数组=$4a,x  例程=anim_relay5_85f9
- 入口 ph$085f9 守护 2 条：
    · head-guard         ph$085fb  `bmi ph$8605`  绕过腿=ph$08605   ← 本批交给动态层的预测变量
    · interior-skip      ph$0860c  `bne ph$8614`  绕过腿=ph$08614
- 入口 ph$0860a 守护 1 条：
    · head-guard         ph$0860c  `bne ph$8614`  绕过腿=ph$08614   ← 本批交给动态层的预测变量
- 入口 ph$08610 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$08647  `sta $004a,Y`  数组=$4a,x  例程=anim_opp_mark_861f
- 入口 ph$0861f 守护 3 条：
    · head-guard         ph$08621  `bmi ph$865f`  绕过腿=ph$0865f   ← 本批交给动态层的预测变量
    · interior-skip      ph$0863c  `bne ph$865f`  绕过腿=ph$0865f
    · interior-skip      ph$08640  `bcc ph$865f`  绕过腿=ph$0865f

### ph$18fd4  `sta $4c`  数组=$4c,x(=lda $4a,x 别名? 见 P5b22 §8)  例程=cmd_flag_reset_8fcc
- 入口 ph$18fcc 守护 1 条：
    · head-guard         ph$18fd0  `bne ph$18fde`  绕过腿=ph$18fde   ← 本批交给动态层的预测变量

### ph$18fd6  `sta $4d`  数组=$4d,x  例程=cmd_flag_reset_8fcc
- 入口 ph$18fcc 守护 1 条：
    · head-guard         ph$18fd0  `bne ph$18fde`  绕过腿=ph$18fde   ← 本批交给动态层的预测变量

### ph$190e2  `sta $4a`  数组=$4a,x  例程=cmd_arena_init_90d1
- 入口 ph$190d1 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$190e8  `sta $4b`  数组=$4b,x  例程=cmd_arena_init_90d1
- 入口 ph$190d1 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$1921f  `sta $4e`  数组=$4e,x  例程=cmd_boss_init_91f2
- 入口 ph$191f2 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$19221  `sta $4f`  数组=$4f,x  例程=cmd_boss_init_91f2
- 入口 ph$191f2 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$19223  `sta $50`  数组=$50,x  例程=cmd_boss_init_91f2
- 入口 ph$191f2 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$19292  `sta $4a,X`  数组=$4a,x  例程=cmd_slot_init_927a
- 入口 ph$1927a ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$18b90  `sta $4a`  数组=$4a,x  例程=pad_hint_gate_8b56
- 入口 ph$18b56 守护 5 条：
    · head-guard         ph$18b5a  `bmi ph$18b5e`  绕过腿=ph$18b5e   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$18b60  `bne ph$18bbb`  绕过腿=ph$18bbb
    · dominating-no-skip ph$18b64  `bne ph$18bbb`  绕过腿=ph$18bbb
    · dominating-no-skip ph$18b69  `bmi ph$18bbb`  绕过腿=ph$18bbb
    · interior-skip      ph$18b6f  `bne ph$18b8c`  绕过腿=ph$18b8c

### ph$18b96  `sta $4b`  数组=$4b,x  例程=pad_hint_gate_8b56
- 入口 ph$18b56 守护 5 条：
    · head-guard         ph$18b5a  `bmi ph$18b5e`  绕过腿=ph$18b5e   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$18b60  `bne ph$18bbb`  绕过腿=ph$18bbb
    · dominating-no-skip ph$18b64  `bne ph$18bbb`  绕过腿=ph$18bbb
    · dominating-no-skip ph$18b69  `bmi ph$18bbb`  绕过腿=ph$18bbb
    · interior-skip      ph$18b6f  `bne ph$18b8c`  绕过腿=ph$18b8c

### ph$18d8a  `sta $4a,X`  数组=$4a,x  例程=grab_seq_8d3d
- 入口 ph$18d3d 守护 4 条：
    · head-guard         ph$18d3f  `bne ph$18d62`  绕过腿=ph$18d62   ← 本批交给动态层的预测变量
    · interior-skip      ph$18d64  `bne ph$18d73`  绕过腿=ph$18d73
    · dominating-no-skip ph$18d75  `bne ph$18db0`  绕过腿=ph$18db0
    · dominating-no-skip ph$18d7a  `bne ph$18daf`  绕过腿=ph$18daf

### ph$08e61  `sta $4a,X`  数组=$4a,x  例程=knockback_state19_8e4c
- 入口 ph$08e4c 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$08e4e  `bmi ph$8e63`  绕过腿=ph$08e63   ← 本批交给动态层的预测变量

### ph$08ea8  `sta $4a,X`  数组=$4a,x  例程=state18_drain_8e90
- 入口 ph$08e90 守护 1 条：
    · head-guard         ph$08e92  `bmi ph$8eb9`  绕过腿=ph$08eb9   ← 本批交给动态层的预测变量

### ph$0906b  `sta $004a,Y`  数组=$4a,x  例程=pairrespawn_9004
- 入口 ph$09004 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09006  `bmi ph$902a`  绕过腿=ph$0902a   ← 本批交给动态层的预测变量
- 入口 ph$0904e ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）
- 入口 ph$09006 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · interior-skip      ph$09006  `bmi ph$902a`  绕过腿=ph$0902a
- 入口 ph$0903a 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09046  `bpl ph$909d`  绕过腿=ph$0909d   ← 本批交给动态层的预测变量

### ph$08681  `sta $4a,X`  数组=$4a,x  例程=anim6_timer_866b
- 入口 ph$0866b 守护 1 条：
    · head-guard         ph$0866d  `bmi ph$8683`  绕过腿=ph$08683   ← 本批交给动态层的预测变量
- 入口 ph$0867b ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）
- 入口 ph$08674 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$086a3  `sta $4a,X`  数组=$4a,x  例程=anim5_latch_8693
- 入口 ph$08693 守护 1 条：
    · head-guard         ph$08695  `bmi ph$86a5`  绕过腿=ph$086a5   ← 本批交给动态层的预测变量
- 入口 ph$0869f ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$08782  `sta $4a,X`  数组=$4a,x  例程=state26_gate_876b
- 入口 ph$0876b 守护 1 条：
    · head-guard         ph$0876d  `bmi ph$8795`  绕过腿=ph$08795   ← 本批交给动态层的预测变量
- 入口 ph$08789 守护 3 条：
    · head-guard         ph$0878f  `bcs ph$8795`  绕过腿=ph$08795   ← 本批交给动态层的预测变量
    · interior-skip      ph$08798  `bne ph$87ad`  绕过腿=ph$087ad
    · dominating-no-skip ph$09e3d  `bne ph$9e40`  绕过腿=ph$09e40

### ph$087b9  `sta $4a,X`  数组=$4a,x  例程=state26_gate_876b
- 入口 ph$0876b 守护 3 条：
    · head-guard         ph$0876d  `bmi ph$8795`  绕过腿=ph$08795   ← 本批交给动态层的预测变量
    · interior-skip      ph$08798  `bne ph$87ad`  绕过腿=ph$087ad
    · interior-skip      ph$087af  `bne ph$87bb`  绕过腿=ph$087bb
- 入口 ph$08789 守护 3 条：
    · head-guard         ph$0878f  `bcs ph$8795`  绕过腿=ph$08795   ← 本批交给动态层的预测变量
    · interior-skip      ph$08798  `bne ph$87ad`  绕过腿=ph$087ad
    · interior-skip      ph$087af  `bne ph$87bb`  绕过腿=ph$087bb

### ph$087de  `sta $4a,X`  数组=$4a,x  例程=pose7scale_a_87bf
- 入口 ph$087bf 守护 1 条：
    · head-guard         ph$087c1  `bmi ph$87f1`  绕过腿=ph$087f1   ← 本批交给动态层的预测变量
- 入口 ph$087f9 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）
- 入口 ph$087f1 守护 1 条：
    · head-guard         ph$087f3  `bne ph$87f9`  绕过腿=ph$087f9   ← 本批交给动态层的预测变量
- 入口 ph$087fc ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$08822  `sta $4a,X`  数组=$4a,x  例程=pose7scale_b_8803
- 入口 ph$08803 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$08805  `bmi ph$8835`  绕过腿=ph$08835   ← 本批交给动态层的预测变量
- 入口 ph$0881b ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$08857  `sta $4a,X`  数组=$4a,x  例程=pose7scale_c_8838
- 入口 ph$08838 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$0883a  `bmi ph$886a`  绕过腿=ph$0886a   ← 本批交给动态层的预测变量

### ph$0888c  `sta $4a,X`  数组=$4a,x  例程=pose7scale_d_886d
- 入口 ph$0886d 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$0886f  `bmi ph$889a`  绕过腿=ph$0889a   ← 本批交给动态层的预测变量

### ph$088bb  `sta $4a,X`  数组=$4a,x  例程=pose7_bfstate_889d
- 入口 ph$0889d 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$0889f  `bmi ph$88d5`  绕过腿=ph$088d5   ← 本批交给动态层的预测变量
- 入口 ph$0889f 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · interior-skip      ph$0889f  `bmi ph$88d5`  绕过腿=ph$088d5
- 入口 ph$088e4 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）
- 入口 ph$088dd 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$088df  `beq ph$88e3`  绕过腿=ph$088e3   ← 本批交给动态层的预测变量
- 入口 ph$088c2 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$0891e  `sta $4a,X`  数组=$4a,x  例程=pose7_refresh2_88ff
- 入口 ph$088ff 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$08901  `bmi ph$892f`  绕过腿=ph$0892f   ← 本批交给动态层的预测变量

### ph$08951  `sta $4a,X`  数组=$4a,x  例程=pose7_timer_8932
- 入口 ph$08932 守护 1 条：
    · head-guard         ph$08934  `bmi ph$895a`  绕过腿=ph$0895a   ← 本批交给动态层的预测变量
- 入口 ph$08958 守护 1 条：
    · head-guard         ph$0895c  `bne ph$8962`  绕过腿=ph$08962   ← 本批交给动态层的预测变量

### ph$0898b  `sta $4a,X`  数组=$4a,x  例程=pose7_timer_b_896c
- 入口 ph$0896c 守护 1 条：
    · head-guard         ph$0896e  `bmi ph$8994`  绕过腿=ph$08994   ← 本批交给动态层的预测变量
- 入口 ph$08994 守护 1 条：
    · head-guard         ph$08996  `bne ph$899c`  绕过腿=ph$0899c   ← 本批交给动态层的预测变量
- 入口 ph$08990 守护 1 条：
    · head-guard         ph$08996  `bne ph$899c`  绕过腿=ph$0899c   ← 本批交给动态层的预测变量
- 入口 ph$0898d ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$089c5  `sta $4a,X`  数组=$4a,x  例程=pose7_timer_c_89a6
- 入口 ph$089a6 守护 1 条：
    · head-guard         ph$089a8  `bmi ph$89ce`  绕过腿=ph$089ce   ← 本批交给动态层的预测变量
- 入口 ph$089b3 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）
- 入口 ph$089c5 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$089fa  `sta $4a,X`  数组=$4a,x  例程=pose7_clear_89e0
- 入口 ph$089e0 守护 1 条：
    · head-guard         ph$089e2  `bmi ph$89fc`  绕过腿=ph$089fc   ← 本批交给动态层的预测变量

### ph$08a11  `sta $4a,X`  数组=$4a,x  例程=state8_watch39_8a06
- 入口 ph$08a06 守护 1 条：
    · head-guard         ph$08a08  `bmi ph$8a13`  绕过腿=ph$08a13   ← 本批交给动态层的预测变量

### ph$0a25a  `sta $004a,Y`  数组=$4a,x  例程=partner_load_a22b
- 入口 ph$0a22b 守护 3 条：
    · head-guard         ph$0a22e  `bpl ph$a289`  绕过腿=ph$0a289   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$0a23a  `beq ph$a289`  绕过腿=ph$0a289
    · interior-skip      ph$0a24b  `beq ph$a250`  绕过腿=ph$0a250
- 入口 ph$0a278 ⇒ 该入口不可达此 STA（该 STA 由别的入口/别的例程跑到）

### ph$08b4a  `sta $4a,X`  数组=$4a,x  例程=slot_anim_watch_8b31
- 入口 ph$08b31 守护 2 条：
    · head-guard         ph$08b33  `bmi ph$8b51`  绕过腿=ph$08b51   ← 本批交给动态层的预测变量
    · interior-skip      ph$08b3a  `bcc ph$8b40`  绕过腿=ph$08b40

### ph$08b94  `sta $4a,X`  数组=$4a,x  例程=slot_snd_statec_8b89
- 入口 ph$08b89 守护 1 条：
    · head-guard         ph$08b8b  `bmi ph$8b96`  绕过腿=ph$08b96   ← 本批交给动态层的预测变量

### ph$08c33  `sta $4a,X`  数组=$4a,x  例程=slot_snd_statee_8bfe
- 入口 ph$08bfe 守护 3 条：
    · head-guard         ph$08c00  `bmi ph$8c10`  绕过腿=ph$08c10   ← 本批交给动态层的预测变量
    · interior-skip      ph$08c1b  `bne ph$8c29`  绕过腿=ph$08c29
    · dominating-no-skip ph$08c2f  `bne ph$8c35`  绕过腿=ph$08c35

### ph$08c59  `sta $4a,X`  数组=$4a,x  例程=slot_stateb_clear_8c49
- 入口 ph$08c49 守护 1 条：
    · head-guard         ph$08c4b  `bmi ph$8c5f`  绕过腿=ph$08c5f   ← 本批交给动态层的预测变量

### ph$08bed  `sta $4a,X`  数组=$4a,x  例程=slot_state49_8bdf
- 入口 ph$08bdf 守护 1 条：
    · head-guard         ph$08be1  `bmi ph$8bf3`  绕过腿=ph$08bf3   ← 本批交给动态层的预测变量

### ph$090cc  `sta $4a,X`  数组=$4a,x  例程=state4c_crawl_90c1
- 入口 ph$090c1 守护 1 条：
    · head-guard         ph$090c3  `bmi ph$90ce`  绕过腿=ph$090ce   ← 本批交给动态层的预测变量

### ph$09112  `sta $4a,X`  数组=$4a,x  例程=state4c_crawl_90c1
- 入口 ph$090c1 守护 2 条：
    · head-guard         ph$090c3  `bmi ph$90ce`  绕过腿=ph$090ce   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$0910c  `bne ph$9114`  绕过腿=ph$09114

### ph$091d9  `sta $4a,X`  数组=$4a,x  例程=state23_callpair_91c4
- 入口 ph$091c4 守护 1 条：
    · head-guard         ph$091c6  `bmi ph$91e0`  绕过腿=ph$091e0   ← 本批交给动态层的预测变量

### ph$0920d  `sta $4a,X`  数组=$4a,x  例程=state24_tailjmp_91fa
- 入口 ph$091fa 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$091fc  `bmi ph$920f`  绕过腿=ph$0920f   ← 本批交给动态层的预测变量

### ph$092ea  `sta $004a,Y`  数组=$4a,x  例程=partner_reset_92c4
- 入口 ph$092c4 守护 1 条：
    · head-guard         ph$092c6  `bmi ph$92cb`  绕过腿=ph$092cb   ← 本批交给动态层的预测变量
- 入口 ph$092d5 守护 1 条：
    · head-guard         ph$092d7  `bne ph$9312`  绕过腿=ph$09312   ← 本批交给动态层的预测变量
- 入口 ph$092f7 守护 1 条：
    · head-guard         ph$09300  `bpl ph$9306`  绕过腿=ph$09306   ← 本批交给动态层的预测变量

### ph$09357  `sta $004a,Y`  数组=$4a,x  例程=state28_partnerlock_9321
- 入口 ph$09321 守护 1 条：
    · head-guard         ph$09323  `bmi ph$9373`  绕过腿=ph$09373   ← 本批交给动态层的预测变量

### ph$093dd  `sta $004a,Y`  数组=$4a,x  例程=state4f_timer_9385
- 入口 ph$09385 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09387  `bmi ph$93b6`  绕过腿=ph$093b6   ← 本批交给动态层的预测变量
- 入口 ph$09400 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09e3d  `bne ph$9e40`  绕过腿=ph$09e40   ← 本批交给动态层的预测变量

### ph$09488  `sta $004a,Y`  数组=$4a,x  例程=state50_handoff_9423
- 入口 ph$09423 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09425  `bmi ph$943e`  绕过腿=ph$0943e   ← 本批交给动态层的预测变量
- 入口 ph$0948f 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09e3d  `bne ph$9e40`  绕过腿=ph$09e40   ← 本批交给动态层的预测变量

### ph$094eb  `sta $004a,Y`  数组=$4a,x  例程=state51_handoff_94a7
- 入口 ph$094a7 守护 1 条：
    · head-guard         ph$094a9  `bmi ph$94c2`  绕过腿=ph$094c2   ← 本批交给动态层的预测变量

### ph$09572  `sta $004a,Y`  数组=$4a,x  例程=state52_release_9518
- 入口 ph$09518 守护 1 条：
    · head-guard         ph$0951a  `bmi ph$953c`  绕过腿=ph$0953c   ← 本批交给动态层的预测变量
- 入口 ph$0955a 守护 1 条：
    · head-guard         ph$0955f  `bcc ph$959b`  绕过腿=ph$0959b   ← 本批交给动态层的预测变量

### ph$095c1  `sta $004a,Y`  数组=$4a,x  例程=state53_flag_setter_95a1
- 入口 ph$095a1 守护 1 条：
    · head-guard         ph$095a3  `bmi ph$95ce`  绕过腿=ph$095ce   ← 本批交给动态层的预测变量

### ph$095f5  `sta $004a,Y`  数组=$4a,x  例程=state53_flag_setter_95a1
- 入口 ph$095a1 守护 1 条：
    · head-guard         ph$095a3  `bmi ph$95ce`  绕过腿=ph$095ce   ← 本批交给动态层的预测变量

### ph$09642  `sta $004a,Y`  数组=$4a,x  例程=state54_reset_9617
- 入口 ph$09617 守护 1 条：
    · head-guard         ph$09619  `bmi ph$964d`  绕过腿=ph$0964d   ← 本批交给动态层的预测变量
- 入口 ph$09658 ⇒ 该入口不可达此 STA（该 STA 由别的入口/别的例程跑到）

### ph$09647  `sta $4a,X`  数组=$4a,x  例程=state54_reset_9617
- 入口 ph$09617 守护 1 条：
    · head-guard         ph$09619  `bmi ph$964d`  绕过腿=ph$0964d   ← 本批交给动态层的预测变量
- 入口 ph$09658 ⇒ 该入口不可达此 STA（该 STA 由别的入口/别的例程跑到）

### ph$09688  `sta $004a,Y`  数组=$4a,x  例程=state55_release_9659
- 入口 ph$09659 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$0965b  `bmi ph$9660`  绕过腿=ph$09660   ← 本批交给动态层的预测变量

### ph$09708  `sta $4e`  数组=$4e,x  例程=screen_edge_clamp_96df
- 入口 ph$096df 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$096e1  `bmi ph$9718`  绕过腿=ph$09718   ← 本批交给动态层的预测变量
- 入口 ph$09770 守护 2 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09774  `bcc ph$9786`  绕过腿=ph$09786   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$09e3d  `bne ph$9e40`  绕过腿=ph$09e40

### ph$09716  `sta $4a,X`  数组=$4a,x  例程=screen_edge_clamp_96df
- 入口 ph$096df 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$096e1  `bmi ph$9718`  绕过腿=ph$09718   ← 本批交给动态层的预测变量
- 入口 ph$09770 守护 2 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09774  `bcc ph$9786`  绕过腿=ph$09786   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$09e3d  `bne ph$9e40`  绕过腿=ph$09e40

### ph$097e3  `sta $4a,X`  数组=$4a,x  例程=state58_arm_97cb
- 入口 ph$097cb 守护 1 条：
    · head-guard         ph$097cd  `bmi ph$97ed`  绕过腿=ph$097ed   ← 本批交给动态层的预测变量
- 入口 ph$097eb 守护 1 条：
    · head-guard         ph$09e1c  `bpl ph$9e24`  绕过腿=ph$09e24   ← 本批交给动态层的预测变量

### ph$098ab  `sta $4a,X`  数组=$4a,x  例程=state5d_arm_9896
- 入口 ph$09896 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09898  `bmi ph$98b2`  绕过腿=ph$098b2   ← 本批交给动态层的预测变量

### ph$09916  `sta $004a,Y`  数组=$4a,x  例程=state5f_partner_98f3
- 入口 ph$098f3 守护 1 条：
    · head-guard         ph$098f5  `bmi ph$98fa`  绕过腿=ph$098fa   ← 本批交给动态层的预测变量

### ph$0993e  `sta $4a,X`  数组=$4a,x  例程=state60_65_countdown_9933
- 入口 ph$09933 守护 1 条：
    · head-guard         ph$09935  `bmi ph$9948`  绕过腿=ph$09948   ← 本批交给动态层的预测变量

### ph$099cc  `sta $4a,X`  数组=$4a,x  例程=state67_relay_99c3
- 入口 ph$099c3 守护 1 条：
    · head-guard         ph$099c5  `bmi ph$99ce`  绕过腿=ph$099ce   ← 本批交给动态层的预测变量

### ph$09a15  `sta $4a,X`  数组=$4a,x  例程=state69_arm_9a02
- 入口 ph$09a02 守护 1 条：
    · head-guard         ph$09a04  `bmi ph$9a1c`  绕过腿=ph$09a1c   ← 本批交给动态层的预测变量

### ph$09a55  `sta $4a,X`  数组=$4a,x  例程=state70_snd_9a31
- 入口 ph$09a31 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09a33  `bmi ph$9a57`  绕过腿=ph$09a57   ← 本批交给动态层的预测变量
- 入口 ph$09a57 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

### ph$09a8d  `sta $4a,X`  数组=$4a,x  例程=state71_snd_9a7d
- 入口 ph$09a7d 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09a7f  `bmi ph$9a57`  绕过腿=ph$09a57   ← 本批交给动态层的预测变量

### ph$09ad0  `sta $4a,X`  数组=$4a,x  例程=state72_table_9a9e
- 入口 ph$09a9e 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09aa0  `bmi ph$9ad2`  绕过腿=ph$09ad2   ← 本批交给动态层的预测变量

### ph$09b05  `sta $4a,X`  数组=$4a,x  例程=state73_snd_9aed
- 入口 ph$09aed 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09aef  `bmi ph$9b0f`  绕过腿=ph$09b0f   ← 本批交给动态层的预测变量

### ph$09b27  `sta $4a,X`  数组=$4a,x  例程=state74_snd_9b12
- 入口 ph$09b12 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09b14  `bmi ph$9b2c`  绕过腿=ph$09b2c   ← 本批交给动态层的预测变量

### ph$09b7b  `sta $4a,X`  数组=$4a,x  例程=state76_relay_9b6b
- 入口 ph$09b6b 守护 1 条：
    · head-guard         ph$09b6d  `bmi ph$9b80`  绕过腿=ph$09b80   ← 本批交给动态层的预测变量

### ph$09bfb  `sta $4a,X`  数组=$4a,x  例程=state78_arm_9bf2
- 入口 ph$09bf2 守护 1 条：
    · head-guard         ph$09bf4  `bmi ph$9c12`  绕过腿=ph$09c12   ← 本批交给动态层的预测变量

### ph$09c10  `sta $4a,X`  数组=$4a,x  例程=state78_arm_9bf2
- 入口 ph$09bf2 守护 1 条：
    · head-guard         ph$09bf4  `bmi ph$9c12`  绕过腿=ph$09c12   ← 本批交给动态层的预测变量

### ph$09caa  `sta $4a,X`  数组=$4a,x  例程=state7a_relay_9c7f
- 入口 ph$09c7f 守护 2 条：
    · head-guard         ph$09c81  `bmi ph$9cac`  绕过腿=ph$09cac   ← 本批交给动态层的预测变量
    · interior-skip      ph$09c9a  `bcc ph$9cac`  绕过腿=ph$09cac

### ph$09d05  `sta $4a,X`  数组=$4a,x  例程=state7b_relay_9cec
- 入口 ph$09cec 守护 2 条：
    · head-guard         ph$09cee  `bmi ph$9cf8`  绕过腿=ph$09cf8   ← 本批交给动态层的预测变量
    · dominating-no-skip ph$09d01  `bne ph$9d07`  绕过腿=ph$09d07

### ph$09d20  `sta $4a,X`  数组=$4a,x  例程=state7c_countdown_9d0d
- 入口 ph$09d0d 守护 1 条：
    · head-guard         ph$09d0f  `bmi ph$9d22`  绕过腿=ph$09d22   ← 本批交给动态层的预测变量

### ph$09d3d  `sta $4a,X`  数组=$4a,x  例程=state7d_init_9d2b
- 入口 ph$09d2b 守护 1 条：
    · head-guard         ph$09d2d  `bmi ph$9d42`  绕过腿=ph$09d42   ← 本批交给动态层的预测变量

### ph$09d59  `sta $4a,X`  数组=$4a,x  例程=state7e_pursuit_9d46
- 入口 ph$09d46 守护 1 条  **TAIL-AMBIG**（所在例程体内有 jmp 尾调用，rts 返回点静态定不下 ⇒ 可达性/支配可能偏窄）：
    · head-guard         ph$09d48  `bmi ph$9d5b`  绕过腿=ph$09d5b   ← 本批交给动态层的预测变量

### ph$09dac  `sta $4a,X`  数组=$4a,x  例程=state78_79_init_9d9c
- 入口 ph$09d9c 守护 1 条：
    · head-guard         ph$09d9e  `bmi ph$9dae`  绕过腿=ph$09dae   ← 本批交给动态层的预测变量

### ph$09db9  `sta $4a,X`  数组=$4a,x  例程=state7a_7e_clear_9db5
- 入口 ph$09db5 ⇒ **无守护分支**：从该入口进必到这条 STA（直线/跳板）

## B. 选择子 `$43,x` 写手（bit7＝该 handler「初始化块已跑过」；本层只登记，值来源见 P5b14）
- ph$1d1a1  `sta $43,X`  例程=enemy_spawn_sweep_d140
- ph$0ae63  `inc $43,X`  例程=sprite_attr_dispatch_patch
- ph$10194  `sta $43,X`  例程=slot_script_tick_80c7
- ph$1019a  `sta $43,X`  例程=slot_script_tick_80c7
- ph$104f8  `sta $43,X`  例程=scene_slot_init_84ca
- ph$10b1b  `sta $43,X`  例程=obj_anim_table_scan_8aac
- ph$1054a  `sta $43,X`  例程=slot_state_fix_8544
- ph$1807e  `sta $43,X`  例程=slot_state_remap_8061
- ph$09fb3  `sta $43,X`  例程=stream_strip_high_9fb1
- ph$0a02a  `sta $43,X`  例程=slot_reset_deactivate_a026
- ph$081d7  `sta $43,X`  例程=slot_decay_tail_81ca
- ph$1844e  `sta $43,X`  例程=slot_type_check_8435
- ph$184af  `sty $43,X`  例程=slot_selector_a_845c
- ph$185e6  `sta $43,X`  例程=slot_engage_85aa
- ph$10224  `sta $43,X`  例程=script_cmd_8203
- ph$1029a  `sta $43,X`  例程=script_state_gate_8279
- ph$102a0  `sta $43,X`  例程=script_state_gate_8279
- ph$10364  `sta $43,X`  例程=script_state_switch_8318
- ph$1037e  `sta $43,X`  例程=script_state_switch_8318
- ph$10384  `sta $43,X`  例程=script_state_switch_8318
- ph$1038a  `sta $43,X`  例程=script_state_switch_8318
- ph$103ac  `sta $43,X`  例程=script_clear_ctr_gated_839f
- ph$10406  `sta $43,X`  例程=script_relocate_83b0
- ph$104c7  `sta $43,X`  例程=cam_pair_dist_846f
- ph$1816d  `sta $43,X`  例程=slot_pre_state1_8164
- ph$1817d  `sta $43,X`  例程=slot_pre_state0_8176
- ph$1818f  `sta $43,X`  例程=state4_bit5_gate_8187
- ph$181aa  `sta $43,X`  例程=state35_classifier_8199
- ph$181b4  `sta $43,X`  例程=state35_classifier_8199
- ph$181ca  `sta $43,X`  例程=state_write_table_81ca
- ph$1827a  `sty $43,X`  例程=window_state35_8253
- ph$182aa  `sty $43,X`  例程=window_state3b_8286
- ph$182f1  `sty $43,X`  例程=state4f5x_classifier_82cb
- ph$13358  `sta $0043,Y`  例程=slot_classify_b2dd
- ph$1935f  `sta $0043,Y`  例程=slot_stream_spawn_92f7
- ph$195c2  `sta $43`  例程=player_spawn_init_95ad
- ph$19715  `sta $43,X`  例程=grab_pair_service_9683
- ph$19727  `sta $43,X`  例程=grab_pair_service_9683
- ph$197bd  `sta $43,X`  例程=grab_attempt_9770
- ph$197e7  `sta $43,X`  例程=grab_attempt_9770
- ph$0aee4  `sta $43,X`  例程=state_neg_or_guard_aeda
- ph$0af0b  `sta $43,X`  例程=state_zero_window_aeeb
- ph$0af24  `sta $43,X`  例程=state_zero_window_aeeb
- ph$0af35  `sta $43,X`  例程=state_pos_neg_branch_af2b
- ph$0af5c  `sta $43,X`  例程=state_pos_neg_branch_af2b
- ph$0af90  `sta $43,X`  例程=cond_state_pick_af63
- ph$0afae  `sta $43,X`  例程=facing_xor_state_af97
- ph$0afbb  `sta $43,X`  例程=state_byte_immediate_afb5
- ph$0b0f8  `sta $43,X`  例程=state_if_negative_b0ee
- ph$08589  `sta $43,X`  例程=slot_offset_level_8542
- ph$08505  `sta $0043,Y`  例程=anim_tag_848d
- ph$085ef  `sta $43,X`  例程=anim_opp_gate_85c2
- ph$085f6  `sta $43,X`  例程=anim_opp_gate_85c2
- ph$0864c  `sta $0043,Y`  例程=anim_opp_mark_861f
- ph$08665  `sta $43,X`  例程=anim_opp_mark_861f
- ph$0bfca  `sta $0043,Y`  例程=viewport_window_test_bf5b
- ph$1093c  `sta $43,X`  例程=slot_target_arrive_88f3
- ph$1096d  `sta $43,X`  例程=slot_target_arrive_88f3
- ph$1bc89  `sta $43,X`  例程=scene_gate_bc14
- ph$1bbfe  `sta $43,X`  例程=scene_mode5_service_bbf2
- ph$1bb92  `sta $43,X`  例程=pace_sched_tail_bb4f
- ph$1bddc  `sta $43,X`  例程=scene_mode9_service_bd9a
- ph$19100  `sta $43`  例程=cmd_arena_init_90d1
- ph$1928a  `sta $43,X`  例程=cmd_slot_init_927a
- ph$18b78  `sta $43`  例程=pad_hint_gate_8b56
- ph$18d86  `sta $43,X`  例程=grab_seq_8d3d
- ph$08d99  `sta $43,X`  例程=state15_init_8d91
- ph$08e08  `sta $43,X`  例程=state19_stream_8dee
- ph$08ec4  `sta $43,X`  例程=state18_drain_8e90
- ph$08d43  `sta $43,X`  例程=init18_snd_timer_8d24
- ph$086d1  `sta $43,X`  例程=anim7_timer_86b2
- ph$086f4  `sta $43,X`  例程=anim8_timer_86d7
- ph$08717  `sta $43,X`  例程=anim7_relay18_86fa
- ph$0873a  `sta $43,X`  例程=anim8_relay18_871d
- ph$08765  `sta $43,X`  例程=anim9_hold_8740
- ph$08fa4  `sta $0043,Y`  例程=state1e_pairlink_8f72
- ph$08fe3  `sta $0043,Y`  例程=state41_arm24_8fd6
- ph$08fe8  `sta $43,X`  例程=state41_arm24_8fd6
- ph$09001  `sta $43,X`  例程=state10_watch24_8feb
- ph$09017  `sta $43,X`  例程=pairrespawn_9004
- ph$0905f  `sta $0043,Y`  例程=pairrespawn_9004
- ph$0909b  `sta $43,X`  例程=pairrespawn_9004
- ph$0868d  `sta $43,X`  例程=anim6_timer_866b
- ph$08699  `sta $43,X`  例程=anim5_latch_8693
- ph$087a2  `sta $43,X`  例程=state26_gate_876b
- ph$087a7  `sta $43,X`  例程=state26_gate_876b
- ph$087b3  `sta $43,X`  例程=state26_gate_876b
- ph$0a27a  `sta $0043,Y`  例程=partner_load_a22b
- ph$0a286  `sta $0043,Y`  例程=partner_load_a22b
- ph$08a5a  `sta $43,X`  例程=slot_reset_motion_8a51
- ph$08be5  `sta $43,X`  例程=slot_state49_8bdf
- ph$092f4  `sta $0043,Y`  例程=partner_reset_92c4
- ph$0934c  `sta $0043,Y`  例程=state28_partnerlock_9321
- ph$09379  `sta $43,X`  例程=state28_partnerlock_9321
- ph$093c9  `sta $43,X`  例程=state4f_timer_9385
- ph$093cd  `sta $0043,Y`  例程=state4f_timer_9385
- ph$09419  `sta $43,X`  例程=state4f_timer_9385
- ph$09480  `sta $0043,Y`  例程=state50_handoff_9423
- ph$094e3  `sta $0043,Y`  例程=state51_handoff_94a7
- ph$09577  `sta $0043,Y`  例程=state52_release_9518
- ph$09599  `sta $43,X`  例程=state52_release_9518
- ph$095c6  `sta $0043,Y`  例程=state53_flag_setter_95a1
- ph$095ed  `sta $0043,Y`  例程=state53_flag_setter_95a1
- ph$0963d  `sta $0043,Y`  例程=state54_reset_9617
- ph$09653  `sta $43,X`  例程=state54_reset_9617
- ph$09692  `sta $0043,Y`  例程=state55_release_9659
- ph$09758  `sta $43,X`  例程=screen_edge_clamp_96df
- ph$097b3  `sta $43,X`  例程=partner_gate_table_978a
- ph$09872  `sta $43,X`  例程=state5b_countdown_985d
- ph$0991b  `sta $0043,Y`  例程=state5f_partner_98f3
- ph$09957  `sta $43,X`  例程=state60_65_countdown_9933
- ph$099df  `sta $43,X`  例程=state67_relay_99c3
- ph$09a46  `sta $43,X`  例程=state70_snd_9a31
- ph$09aad  `sta $43,X`  例程=state72_table_9a9e
- ph$09b3b  `sta $43,X`  例程=state75_relay_9b2f
- ph$09ba1  `sta $43,X`  例程=state77_init_9b9b
- ph$09d28  `sta $43,X`  例程=state7c_countdown_9d0d

## C. 选择子 bit7 的两条既有腿（登记）
- 置位 ph$0a028 `sta $43,x`（`lda $43,x / ora #$80 / sta $43,x`）在 slot_reset_deactivate_a026 体内＝六个置位站初始化块的第一条 JSR 目标
- 绕过 ph$080b2 `bmi ph$080b7` 在 slot_animator_jmpi_80ad 体内 ⇒ bit7=1 时不执行 ph$080b4 `inc $03c1,x`
- 路由 ph$080b9 `asl a` ⇒ bit7 被移出（双字节表偏移只用低 7 位）⇒ 路由不受 bit7 影响
