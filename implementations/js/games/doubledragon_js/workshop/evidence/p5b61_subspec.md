# P5b61 静态规格：四条 bcs 臂子程序的可执行规格（从 ROM 字节推导）

| 逻辑入口 | 物理址 | idiom 归属 | 同字节槽位数 |
|---|---|---|---|
| log$84c6 | ph$184c6 | slot_classify_lo_84c6 | 1 |
| log$853c | ph$1853c | slot_classify_mid_853c | 1 |
| log$8564 | ph$18564 | slot_classify_any_8564 | 1 |
| log$8587 | ph$18587 | slot_classify_hi_8587 | 1 |
| log$85f9 | ph$185f9 | record_owner_gate_85f9 | 1 |
| log$862a | ph$1862a | record_id_16_18_862a | 1 |
| log$863b | ph$1863b | record_id_12_863b | 1 |
| log$8648 | ph$18648 | quad_params_load_8648 | 1 |
| log$867b | ph$1867b | pair_dist_gate_867b | 1 |
| log$8715 | ph$18715 | flow_neg16_29_8715 | 1 |

## 臂现场（静态逐条读回 slot_selector_a_845c 的五条 jsr/ldy/bcs）
| jsr 站 | 目标 | 例程 | ldy 立即数 | 分支 | bcs taken 落点 |
|---|---|---|---|---|---|
| log$845f | log$84c6 | slot_classify_lo_84c6 | #$11 | bcs@log$8464 | log$84af |
| log$8466 | log$8587 | slot_classify_hi_8587 | #$31 | bcs@log$846b | log$84af |
| log$847f | log$84c6 | slot_classify_lo_84c6 | #$11 | bcs@log$8484 | log$84af |
| log$8486 | log$853c | slot_classify_mid_853c | #$2f | bcs@log$848b | log$84af |
| log$848d | log$8564 | slot_classify_any_8564 | #$30 | bcs@log$8492 | log$84af |

## 可达指令与 opcode 普查
可达指令 196 条；边 52 条；未支持 opcode 0 条
普查={"lda":40,"bmi":3,"clc":9,"rts":18,"sta":19,"ldy":7,"jsr":14,"cpy":1,"beq":3,"and":5,"cmp":12,"bne":9,"sec":11,"bcc":18,"inc":4,"asl":2,"tay":2,"eor":5,"sbc":6,"bcs":5,"adc":2,"tya":1}

## RAM 触点（watch）
watch 106 个地址；数组基址（含变址）=log$84c6→$446,x log$84d8→$43,y log$84e1→$bf,y log$84e8→$4a,y log$8500→$44a,x log$8503→$bf,y log$8506→$446,x log$850a→$851c,y log$850d→$446,x log$853c→$446,x log$85fd→$3c,y log$862a→$43,y log$863b→$43,y log$864b→$8663,y log$8650→$8664,y log$8655→$8665,y log$865a→$8666,y log$867d→$b6,x log$867f→$b6,y log$8684→$ad,x log$8686→$ad,y log$868b→$92,x log$868e→$92,y log$8693→$9b,x log$8695→$9b,y log$86a7→$63,x log$86ad→$77,y log$86b1→$77,x log$86b5→$80,y log$86b8→$80,x log$86c8→$77,x log$86cb→$77,y log$86d0→$80,x log$86d2→$80,y

## ROM 常数表
- quad_params_row @ph$18663 (log$8663, 24B) `10 04 00 00 20 04 00 00 20 04 80 00 15 04 00 00 15 05 00 00 10 05 80 00` — A*4 索引的 4 字节行；本族只用 A=0/1/2/4/5
- lo_class_tail @ph$1851c (log$851c, 32B) `00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 02 03 04 00 00 05 00 00 00 00 00` — classify_lo 采纳腿 lda $851c,Y 的表；越过 32 字节即读进代码字节

## rts 收口（每根）
- log$84c6: log$851b@ph$1851b log$8609@ph$18609 log$8607@ph$18607 log$86de@ph$186de log$86c7@ph$186c7 log$8726@ph$18726 log$8662@ph$18662 log$8511@ph$18511
- log$853c: log$8563@ph$18563 log$8609@ph$18609 log$8607@ph$18607 log$863a@ph$1863a log$8638@ph$18638 log$86de@ph$186de log$86c7@ph$186c7 log$8726@ph$18726 log$8662@ph$18662 log$8559@ph$18559
- log$8564: log$8609@ph$18609 log$8607@ph$18607 log$8586@ph$18586 log$8647@ph$18647 log$8645@ph$18645 log$86de@ph$186de log$86c7@ph$186c7 log$8726@ph$18726 log$8662@ph$18662 log$857c@ph$1857c
- log$8587: log$8609@ph$18609 log$8607@ph$18607 log$85a9@ph$185a9 log$863a@ph$1863a log$8638@ph$18638 log$86de@ph$186de log$86c7@ph$186c7 log$8726@ph$18726 log$8662@ph$18662 log$859f@ph$1859f
- log$85f9: log$8609@ph$18609 log$8607@ph$18607
- log$862a: log$863a@ph$1863a log$8638@ph$18638
- log$863b: log$8647@ph$18647 log$8645@ph$18645
- log$8648: log$86de@ph$186de log$86c7@ph$186c7 log$8726@ph$18726 log$8662@ph$18662
- log$867b: log$86de@ph$186de log$86c7@ph$186c7 log$8726@ph$18726
- log$8715: log$8726@ph$18726

## 自检
- 臂现场字节自检违例 = 0；臂 ldy 立即数与静态读回索引一致 = 5/5
- 本族十条例程同字节物理槽唯一性违例 = 0
- 汇总 bad = []（非空＝本批不许出结论）
