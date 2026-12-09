# claim_proposals_b110 — 数据岛/死岛候选划账提案（2026-12-05 b110 挖掘批次，未入账）

输入：translated/static_audit.json cold 1258 块 × 账本去重(equivalence-debt.txt 全量 phys$ 窗+STR-F800 带+b104 手工避让点) × 21 张基线 hist(/tmp/v60/hm_*.bin + sweep/hm_*.bin) 全 0 复核。
静态入口判据（本批修正口径）：JSR/JMP abs 按站点所在 bank 解析目标 phys（$8000←偶bank、$A000←奇bank、$C000/$E000=bank14/15 固定，static_reach 口径）；另加 far 桥压栈返址落点、NMI/RESET/IRQ 向量、以及源∈proven∪已执行 的分支落点；窗前最后一字节为 proven/已执行 记 fallthrough 风险。
旧口径勘正：b103-b107 时代把跨 bank 同逻辑址命中算作入口（如 JMP$bea8@bank2 记到 bank1/3 窗）——该族假阳把 TBL7E7A 等真数据区误拒；本批全部按 bank 解析复扫。

合计：61 窗 / 160 块 / 1014 条 / 覆盖 1936B。全部满足：①21 张 hist 窗内逐字节全 0；②无任何静态入口（上述四类全空+无 fallthrough 前驱）；③字节模式=指针流/记录流/tile 游程/位掩码/填充，无指令语义合理读法（歧义项全部剔除，见文末清单）。

## claim 行（格式抄 equivalence-debt.txt STATIC-DATA）

#   STATIC-DATA TBL-005A     R3-POINTER   phys$0005a win$805a 21B 2块 [b0 LE 指针流 10/10 对≥$8000（$8d01/$abd3/$8c9c…，值域 $8c9c-$904d），bank0 命令向量区段]
#   STATIC-DATA TBL-008A     R3-POINTER   phys$0008a win$808a 35B 2块 [b0 LE 指针流 17/17 对≥$8000（$4890/$99dd/$8bdf…混 $4d90 分隔），同 bank0 指针区续段]
#   STATIC-DATA TBL-00FC     R3-POINTER   phys$000fc win$80fc 14B 3块 [b0 LE 指针流 6/6（$94e8/$8fb8/$925d/$9cbc/$8cc3）]
#   STATIC-DATA TBL-0362     R3-POINTER   phys$00362 win$8362 20B 3块 [b0 LE 指针流 10/10（$acb6/$acd6/$ad06/$ad3a/$ad3c/$ada4/$adc4，密簇 $ac06-$adff 跨 bank 处理程序向量）]
#   STATIC-DATA TBL-0396     R3-POINTER   phys$00396 win$8396 47B 2块 [b0 LE 指针流 23/23，含 $86e0×4 重复向量+$904d×3 尾，同区续段]
#   STATIC-DATA TBL-B82A     R3-POINTER   phys$0b82a win$b82a 66B 4块 [b5 处理程序向量表：$ba01/$b9f4/$ba06/$b9f7/$ba0b/$ba10 重复成组（33/33 对≥$8000，目标全落本 bank $b9f4-$ba10 例程头，向量表语义明确）]
#   STATIC-DATA TBL-BAF0     R3-POINTER   phys$0baf0 win$baf0 67B 2块 [b5 单调递增指针表 $bd85→$bef8（步 4-16 递增，40 项），尾接 2 项记录]
#   STATIC-DATA TBL-13943    R3-POINTER   phys$13943 win$b943 39B 2块 [b9 BE 指针表 $b966/$b96b/$b96f/$b974/$b977/$b979/$b97c/$b980/$b985/$b98d/$b992（单调密集，指向同区 $b966+ 记录=TBL-13977 读点，索引+记录结构自洽）]
#   STATIC-DATA TBL-13DF0    R3-POINTER   phys$13df0 win$bdf0 63B 2块 [b9 指针表 $bdae/$be34/$beae 系+尾 $be44-$be7c 步 8 递增流；头 2 条 `01 09 78 01` 记录对]
#   STATIC-DATA TBL-13E84    R3-POINTER   phys$13e84 win$be84 34B 2块 [b9 同区指针表续段：$bea6×9 重复向量+$bdbd6 交替]
#   STATIC-DATA TBL-13EB6    REC          phys$13eb6 win$beb6 12B 2块 [b9 同区表尾 4 指针+`0d 48` 记录尾]
#   STATIC-DATA TBL-14AB6    REC          phys$14ab6 win$8ab6 16B 4块 [ba 4×4B 记录表：向量 $8ae6 + 偏移 $08f0→$08b0→$0870→$0830 等步 -0x40]
#   STATIC-DATA TBL-14AD6    REC          phys$14ad6 win$8ad6 16B 4块 [ba 同族记录表：向量 $8b16 + 偏移 -0x40 等步 4 项+尾 $22e1 记录]
#   STATIC-DATA TBL-51EF     TBL          phys$051ef win$91ef 23B 2块 [b2 (X,$fc) 步进对表：e8/f0/f8/00/08/10 步 8 递增+尾 16 位对]
#   STATIC-DATA TBL-50CC     TBL          phys$050cc win$90cc 22B 2块 [b2 +1 连组流 cd·ce / dd·de·df / ec..ef / e7..eb / f8..fa / fd·fe + 尾 `02 02 00` 记录界]
#   STATIC-DATA TBL-7E4B     R2-PERIODIC  phys$07e4b win$be4b 28B 2块 [b3 6 周期图案 `99 aa aa 66 55 55 55 55`×3+尾（tile 掩码行）]
#   STATIC-DATA TBL-7E9F     TBL          phys$07e9f win$be9f 9B 4块 [b3 tile 流 35 75 75 48|00 15|47 76 76，同区 48/75 家族]
#   STATIC-DATA TBL-7EBD     TBL          phys$07ebd win$bebd 13B 5块 [b3 tile 流 30×4+35 75 75|48 49 48 49+00 界]
#   STATIC-DATA TBL-7EEA     TBL          phys$07eea win$beea 68B 4块 [b3 tile 图案流：48 49 交替组+`6f ce ce ce ce 4f` 空tile闭包×2+e8 95 96 82 cf×4 93 收边（与 b105 TBL-6384 空tile游程同族）]
#   STATIC-DATA TBL-6FAE     TBL          phys$06fae win$afae 67B 2块 [b3 tile 图案流：`0e 0f af×4` 头 + `0c 0d 0e 0f`×6 交替 + `8d 8e`/`4c 4d 28 29 2a 2b`/`1c 1d 1e 1f` 递增组]
#   STATIC-DATA TBL-6BCC     TBL          phys$06bcc win$abcc 34B 2块 [b3 tile 头 `ce cf 90 91 ce cf b1 b2 ce cf cf cf`+`75 72`×11 长游程]
#   STATIC-DATA TBL-6BF9     TBL          phys$06bf9 win$abf9 15B 2块 [b3 `b4 50 51 52 b4` 三重复组+`31 32 00` 尾]
#   STATIC-DATA TBL-20F2     TBL          phys$020f2 win$a0f2 25B 8块 [b1 `c6 1b c6 ff`×3 重复记录+`b2×3 3b c0 c2 c2 c1 45 b2` 低值尾（c6 记录族=b105 TBL-27A6 邻区同族）]
#   STATIC-DATA TBL-2249     TBL          phys$02249 win$a249 45B 2块 [b1 c6 记录族：`c6 ff c6 1b c6 19 1a 1b c6 4d 5e 5e 5f ff c6 c7 c6`+`07 06`×6 交替游程]
#   STATIC-DATA TBL-2341     TBL          phys$02341 win$a341 51B 2块 [b1 `cd`×20 长游程+`a6 a8 a7 a8` 抖动对（tile 游程窗）]
#   STATIC-DATA TBL-29BB     FILL         phys$029bb win$a9bb 10B 2块 [b1 `79`×8 游程+`9b 00` 界]
#   STATIC-DATA TBL-2EAE     TBL          phys$02eae win$aeae 66B 2块 [b1 tile/记录流：`89`×8/`71`×11/`ce`×12 三段游程+`00` 界]
#   STATIC-DATA TBL-2FDE     TBL          phys$02fde win$afde 19B 2块 [b1 `ad`×6+`ff`×4 双游程+`ac cd cf a0 56 56 66` 尾]
#   STATIC-DATA TBL-35B6     TBL          phys$035b6 win$b5b6 16B 3块 [b1 低熵流(uniq=4)：`55`×5 `05`×8 `f0`×3 三段游程]
#   STATIC-DATA TBL-37A6     TBL          phys$037a6 win$b7a6 16B 2块 [b1 tile 流 `a5 0e 0f 6d 6d 5e 5f 6c 6d×5 8b`（0e/0f/5e-6d=b105 TBL-0EDD 同族）]
#   STATIC-DATA TBL-3965     TBL          phys$03965 win$b965 56B 3块 [b1 `1e 1f`×8 周期对+`6e` 游程组+`a6 86 ce ce 87 a8 ff` 图案行]
#   STATIC-DATA TBL-3C8F     TBL          phys$03c8f win$bc8f 15B 2块 [b1 tile +1/+3 组流 `b6 b7 b0 b1 b2 b3 b6 b7|87 85 86 87 87 85 86`]
#   STATIC-DATA TBL-3FBE     TBL          phys$03fbe win$bfbe 42B 2块 [b1 位掩码斜坡表 `0a 0a|0c|04 04|0f 0f|1f 3f 7f ff|7f 6f 67 63 61×3|80 90 98 9c 9e×3|b3 b1|81×5`（经典 shadow 掩码 ramp）]
#   STATIC-DATA TBL-13977    TBL          phys$13977 win$b977 72B 5块 [b9 脚本记录池：低值图案流(0x0e-0x5e)+`bc b9` 系 16 位 +4 递增流 20 项（=TBL-13943 指针表指向的记录体，互证）]
#   STATIC-DATA TBL-4A8A     TBL          phys$04a8a win$8a8a 24B 2块 [b2 升序组流 `80 81|ad ae af|bd be|cd ce d1 d1`+头 8 字节记录]
#   STATIC-DATA TBL-66BA     TBL          phys$066ba win$a6ba 24B 2块 [b3 位掩码图案 `55 dd|ff×6|bf fa aa|ff×5|bf|aa×3|ff×3|bf ae aa`（像素掩码字母表）]
#   STATIC-DATA TBL-68FC     TBL          phys$068fc win$a8fc 18B 2块 [b3 `ce`×9 空tile游程+`36 37 38 39 bd`+`1e 09 00 00` 记录界（与 TBL-5FC2 同尾）]
#   STATIC-DATA TBL-6998     R2-PERIODIC  phys$06998 win$a998 9B 2块 [b3 `61 60`×4 周期对+尾]
#   STATIC-DATA TBL-72A2     FILL         phys$072a2 win$b2a2 6B 2块 [b3 `18`×4 游程+`01 02` 界]
#   STATIC-DATA TBL-72AA     TBL          phys$072aa win$b2aa 8B 3块 [b3 tile 组 `25 26 26 27 5b be 01 02`]
#   STATIC-DATA TBL-74DD     TBL          phys$074dd win$b4dd 21B 2块 [b3 tile 图案 `ca ca ba|4c 4d|18×6|5c 5d a9 ba ba ca|5c 5d 00 00`]
#   STATIC-DATA TBL-75D0     TBL          phys$075d0 win$b5d0 16B 4块 [b3 tile 记录 `48 00|15 18 18 18 17 00|47 76|13 14|70×4`]
#   STATIC-DATA TBL-764E     R2-PERIODIC  phys$0764e win$b64e 13B 4块 [b3 低熵(uniq=3) `05`×5 `55`×7 `00` 界]
#   STATIC-DATA TBL-7D6D     R2-PERIODIC  phys$07d6d win$bd6d 26B 2块 [b3 tile 循环流 `51 52 53 50`×4+`51 52 53 4d 4e 50`（周期 4）]
#   STATIC-DATA TBL-7D8A     TBL          phys$07d8a win$bd8a 20B 3块 [b3 tile 循环 `31 32 33 30`×2+`31`（与 TBL-3BAF/3baf 同图案跨 bank 重复印证数据属性）]
#   STATIC-DATA TBL-DD50     TBL          phys$0dd50 win$9d50 71B 2块 [b6 图形掩码/形状流：`c0 f2 f3 e2 e3 d2 d3 b2 b3|81×2 83 82×3 80×3` 行组+`f3 2f ea 27 f2 27 fa 27` 步进记录]
#   STATIC-DATA TBL-CE85     TBL          phys$0ce85 win$8e85 44B 2块 [b6 掩码行 `f6 1c fe 1c f8 14 00 14 f8 0c 00 0c f8 04 00 04 08 04`+`8e c7 8e af 8e d3 8e` BE 指针尾]
#   STATIC-DATA TBL-C4B3     TBL          phys$0c4b3 win$84b3 60B 2块 [b6 形状/掩码流 `c0 f2 f3|14 fb 14 03 14 fc 0c 04 0c fc 04 04 04|…` 同 b6 掩码区同族]
#   STATIC-DATA TBL-ED6B     TBL          phys$0ed6b win$ad6b 14B 2块 [b7 tile 升组 `80 81 ef|8d 8e 8f|a1 a2 a3|b2 b3` 组流]
#   STATIC-DATA TBL-EDA0     TBL          phys$0eda0 win$ada0 29B 2块 [b7 tile 组 `a8 ad|00|a1 a2 a3 b2 b3`+掩码行 `f4 0c fc 0c 04 0c fc 04 04 04`+`b0 b1` 尾]
#   STATIC-DATA TBL-F037     TBL          phys$0f037 win$b037 38B 2块 [b7 形状行 `f8 98 c8 e8 99 88 b8 d8 89 a8 a9 b9`+`c2 c2 c3`×7 交替+掩码步进 `f4 28 fc 2d|f4 20 fc 25`（与 TBL-EDA0 `f4 0c fc 0c` 同族互证）]
#   STATIC-DATA TBL-F3EE     TBL          phys$0f3ee win$b3ee 86B 2块 [b7 掩码/步进流：`d5 f4 d5 fa|ee 33 fc 2b|X 23 /X 2b /X 1b /X 13 /X 0b` 步进记录矩阵]
#   STATIC-DATA TBL-15452    TBL          phys$15452 win$9452 86B 2块 [ba token 图案流：`c9 c9 69 69|c9 67|a5 80 18 65 06` 重复 token 组（uniq=16/span86，重复率高）]
#   STATIC-DATA TBL-16338    TBL          phys$16338 win$a338 86B 2块 [bb 同一 20 字节母题 `06 64 c9 c9 66 18 c9 06 6d c9 c9 6b 0c c9 06 c9 6d 64 c9|c9 66 18 c9 06 66 03…` 原样重复 2 次+变体=周期性硬证据]
#   STATIC-DATA TBL-1658F    TBL          phys$1658f win$a58f 29B 2块 [bb 同 b/b 字母表记录流 `69 64 06 6d 69 64 6b 0c …ac 80…a5 80`]
#   STATIC-DATA FILL-5BF5    FILL         phys$05bf5 win$9bf5 4B 2块 [b2 `98`×4 单字节填充]
#   STATIC-DATA TBL-5FC2     TBL          phys$05fc2 win$9fc2 17B 2块 [b2 `ce`×8 空tile游程+`23 24 24 24 4b`+`1e 09 00 00` 界（与 TBL-68FC 同尾互证）]
#   STATIC-DATA FILL-5FF8    R2-PERIODIC  phys$05ff8 win$9ff8 4B 2块 [b2 `11 22` 周期对]
#   STATIC-DATA FILL-6002    R1-FILL      phys$06002 win$a002 4B 4块 [b3 `00`×4 填充]
#   STATIC-DATA FILL-7294    FILL         phys$07294 win$b294 4B 2块 [b3 `10`×4 单字节填充]
#   STATIC-DATA TBL-7E7A     TBL          phys$07e7a win$be7a 13B 6块 [b3 tile 行 `41 54 55|05×8|17 00`——b104 曾整体否决 7e7a 簇（三处静态 JMP 站）；本次按 bank 语义复扫，那三处站点(bank2 phys$bdf8/$bea5、bank4 phys$10006)目标解析后均落各自 bank 窗口($bea8/$beb2/$bea7)，非本窗入口 ⇒ 旧否决依据失效，提请裁决后入账]

## 每窗块明细（账粒度核对用）

TBL-005A phys$5a-$6f: 块[5a:7,61:14] ins=8
TBL-008A phys$8a-$ad: 块[8a:16,9a:19] ins=15
TBL-00FC phys$fc-$10a: 块[fc:14,fe:12,100:9] ins=14
TBL-0362 phys$362-$376: 块[362:16,372:2,374:2] ins=10
TBL-0396 phys$396-$3c5: 块[396:47,3bb:10] ins=26
TBL-B82A phys$b82a-$b86c: 块[b82a:2,b82c:2,b82e:2,b830:60] ins=33
TBL-BAF0 phys$baf0-$bb33: 块[baf0:2,baf2:65] ins=29
TBL-13943 phys$13943-$1396a: 块[13943:35,13966:4] ins=16
TBL-13DF0 phys$13df0-$13e2f: 块[13df0:27,13df8:55] ins=31
TBL-13E84 phys$13e84-$13ea6: 块[13e84:4,13e88:30] ins=16
TBL-13EB6 phys$13eb6-$13ec2: 块[13eb6:9,13ebd:5] ins=7
TBL-14AB6 phys$14ab6-$14ac6: 块[14ab6:4,14aba:4,14abe:4,14ac2:4] ins=8
TBL-14AD6 phys$14ad6-$14ae6: 块[14ad6:4,14ada:4,14ade:4,14ae2:4] ins=8
TBL-51EF phys$51ef-$5206: 块[51ef:8,51f7:15] ins=12
TBL-50CC phys$50cc-$50e2: 块[50cc:3,50cf:19] ins=9
TBL-7E4B phys$7e4b-$7e67: 块[7e4b:27,7e63:4] ins=18
TBL-7E9F phys$7e9f-$7ea8: 块[7e9f:5,7ea2:2,7ea4:2,7ea6:2] ins=7
TBL-7EBD phys$7ebd-$7eca: 块[7ebd:2,7ebf:2,7ec1:2,7ec3:6,7ec9:1] ins=7
TBL-7EEA phys$7eea-$7f2e: 块[7eea:5,7eec:3,7eef:2,7ef1:61] ins=36
TBL-6FAE phys$6fae-$6ff1: 块[6fae:66,6fde:19] ins=31
TBL-6BCC phys$6bcc-$6bee: 块[6bcc:34,6bd0:30] ins=29
TBL-6BF9 phys$6bf9-$6c08: 块[6bf9:12,6c05:3] ins=8
TBL-20F2 phys$20f2-$210b: 块[20f2:2,20f4:2,20f6:2,20f8:2,20fa:2,20fc:2,20fe:11,2109:2] ins=12
TBL-2249 phys$2249-$2276: 块[2249:4,224d:41] ins=23
TBL-2341 phys$2341-$2374: 块[2341:51,235d:23] ins=31
TBL-29BB phys$29bb-$29c5: 块[29bb:10,29c0:5] ins=7
TBL-2EAE phys$2eae-$2ef0: 块[2eae:61,2eeb:5] ins=29
TBL-2FDE phys$2fde-$2ff1: 块[2fde:18,2fe9:8] ins=11
TBL-35B6 phys$35b6-$35c6: 块[35b6:2,35b8:2,35ba:12] ins=8
TBL-37A6 phys$37a6-$37b6: 块[37a6:1,37a7:15] ins=7
TBL-3965 phys$3965-$399d: 块[3965:43,397c:1,3990:13] ins=21
TBL-3C8F phys$3c8f-$3c9e: 块[3c8f:4,3c92:12] ins=8
TBL-3FBE phys$3fbe-$3fe8: 块[3fbe:4,3fc2:38] ins=20
TBL-13977 phys$13977-$139bf: 块[13977:9,13980:25,13992:3,13999:38,139bc:1] ins=28
TBL-4A8A phys$4a8a-$4aa2: 块[4a8a:21,4a95:13] ins=13
TBL-66BA phys$66ba-$66d2: 块[66ba:16,66ca:8] ins=11
TBL-68FC phys$68fc-$690e: 块[68fc:18,6900:14] ins=14
TBL-6998 phys$6998-$69a1: 块[6998:4,699c:5] ins=5
TBL-72A2 phys$72a2-$72a8: 块[72a2:4,72a6:2] ins=5
TBL-72AA phys$72aa-$72b2: 块[72aa:2,72ac:6,72b0:2] ins=5
TBL-74DD phys$74dd-$74f2: 块[74dd:6,74e2:16] ins=16
TBL-75D0 phys$75d0-$75e0: 块[75d0:2,75d2:10,75dc:2,75de:2] ins=10
TBL-764E phys$764e-$765b: 块[764e:2,7650:2,7652:8,765a:1] ins=7
TBL-7D6D phys$7d6d-$7d87: 块[7d6d:20,7d7f:8] ins=14
TBL-7D8A phys$7d8a-$7d9e: 块[7d8a:4,7d8e:16,7d91:2] ins=11
TBL-DD50 phys$dd50-$dd97: 块[dd50:48,dd80:23] ins=34
TBL-CE85 phys$ce85-$ceb1: 块[ce85:25,ce9e:19] ins=19
TBL-C4B3 phys$c4b3-$c4ef: 块[c4b3:49,c4e4:11] ins=27
TBL-ED6B phys$ed6b-$ed79: 块[ed6b:14,ed6d:12] ins=13
TBL-EDA0 phys$eda0-$edbd: 块[eda0:26,edb8:5] ins=14
TBL-F037 phys$f037-$f05d: 块[f037:38,f052:11] ins=25
TBL-F3EE phys$f3ee-$f444: 块[f3ee:75,f439:11] ins=46
TBL-15452 phys$15452-$154a8: 块[15452:77,1549f:9] ins=43
TBL-16338 phys$16338-$1638e: 块[16338:34,1635a:52] ins=45
TBL-1658F phys$1658f-$165ac: 块[1658f:29,16592:26] ins=24
FILL-5BF5 phys$5bf5-$5bf9: 块[5bf5:2,5bf7:2] ins=4
TBL-5FC2 phys$5fc2-$5fd3: 块[5fc2:17,5fcc:7] ins=11
FILL-5FF8 phys$5ff8-$5ffc: 块[5ff8:2,5ffa:2] ins=2
FILL-6002 phys$6002-$6006: 块[6002:1,6003:1,6004:1,6005:1] ins=4
FILL-7294 phys$7294-$7298: 块[7294:2,7296:2] ins=2
TBL-7E7A phys$7e7a-$7e87: 块[7e7a:2,7e7c:4,7e80:2,7e82:2,7e84:2,7e86:1] ins=7

## 复核注记
- 勘正提案：TBL-7E7A（b104 旧否决依据=跨 bank 假阳，证据已重做，建议复议入账）。
- 同区互证组：TBL-13943↔TBL-13977（指针表→记录体闭环）；TBL-B82A/BAF0/13DF0/13E84/13EB6（向量表目标=本 bank 已证例程头）；TBL-5FC2↔TBL-68FC（同 `1e 09 00 00` 记录尾）；TBL-F037↔TBL-EDA0/F3EE（同 `f4 XX fc XX` 掩码字母表）；TBL-7D8A↔bank1 `31 32 33 30` 同图案跨 bank 复印。
- 谨慎项：TBL-20F2/2249/2341/29BB/2EAE/2FDE/35B6/37A6/3965/3C8F/3FBE 位于 b105 警示过的 bank1 $2xxx-$3xxx tile/脚本疑似区，但 b105 自家 TBL-27A6/3BD5/3D09/3D66 即在区内、且 b105 后 bot/sweep/poke 共 13 张新 hist 仍全 0——同族前例成立则本批同样成立；TBL-15452/16338/1658F 为 bank a/b 图案字母表（16338 有 20B 母题原样重复的周期性硬证据）。若复核从严，剔这三组(bank1 11 窗+ba/bb 3 窗)仍余 124 块，仍达标。

## 主动剔除清单（宁缺毋滥）
- b5 $b93f-$b9e4 全部子窗（=TBLB93F 永久否决区，本批分支复扫亦见 beq@b958 真入口）。
- b14 phys$1d8fb-$1d912（读法 `LDY #0/BEQ/LDA $19/CMP #$C0/BCC/LDY #3/JSR $D90E` 为真码，且 $D90E 属 HANDOFF 深带队列相机族）。
- b8 10f53（`LDA $86/STA $0050/LDA $92/STA $0000` RAM 拷贝读法成立）、11570/115eb/11ec7（`CPY #1…` 小窗读码歧义）。
- b2 $56xx-$59xx 全族（a2/a4/a0 XX 成对=操作码家族感强，无周期性佐证）；6052（与旧账 phys$6057 win$a057 2B 撞块）；6090（窗内 6092 非冷隙）；0138（去重后单块）；dd50 区 de8f（单块）；ecff/e9e/1d9d/31d4（≤2B 微岛）；1ed/d930/d0b6/17cb2 维持 b107 存疑不划；F800 文本带全让位。
