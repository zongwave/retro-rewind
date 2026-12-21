# P5b164 闸门格 $0734..$0737 的写手：谁关门（$01/$81）、谁开门（0）

带＝pause(3600f,b1)／over(20300f,b1)／bossinj(60000f,b2,reset@34214)。仪器＝tools/p164_gate_writers.js（bus.write 钩 $0730..$073F＋$883b 读现场镜像核对），汇总＝dd2-p5b164/v1。

## ① 主窗写手（W1 归属：站点＝写后 PC，起始按 ROM 宽度回推、存储类、cells 逐格被起始的目标模式覆盖）
- pause：主窗写 386 笔，写手 6 站：ph$1fd7d←ph$1fd7b(sta 91 04)×4[X fa×4]、ph$14183←ph$14180(sta 9d 1f 07)×28[X 15×7 16×7 17×7 18×7]、ph$14164←ph$14161(sta 9d 30 07)×80[X 04×6 05×19 06×8 07×47]、ph$146d8←ph$146d5(sta 9d 30 07)×112[X 07×52 06×16 05×33 04×11]、ph$1471d←ph$1471a(sta 9d 30 07)×82[X 05×28 04×6 07×42 06×6]、ph$1450d←ph$1450a(sta 9d 30 07)×80[X 07×37 06×12 05×21 04×10]。
- over：主窗写 4407 笔，写手 6 站：ph$1fd7d←ph$1fd7b(sta 91 04)×4[X fa×4]、ph$14183←ph$14180(sta 9d 1f 07)×28[X 15×7 16×7 17×7 18×7]、ph$14164←ph$14161(sta 9d 30 07)×986[X 07×656 05×252 06×76 04×2]、ph$146d8←ph$146d5(sta 9d 30 07)×1302[X 07×696 05×442 06×150 04×14]、ph$1471d←ph$1471a(sta 9d 30 07)×1302[X 07×696 05×442 06×150 04×14]、ph$1450d←ph$1450a(sta 9d 30 07)×785[X 07×495 05×215 06×73 04×2]。
- bossinj：主窗写 7130 笔，写手 6 站：ph$1fd7d←ph$1fd7b(sta 91 04)×8[X fa×8]、ph$14183←ph$14180(sta 9d 1f 07)×92[X 15×23 16×23 17×23 18×23]、ph$14164←ph$14161(sta 9d 30 07)×1518[X 07×873 05×414 06×188 04×43]、ph$146d8←ph$146d5(sta 9d 30 07)×2169[X 07×1060 05×651 06×372 04×86]、ph$1471d←ph$1471a(sta 9d 30 07)×1909[X 07×973 05×608 06×285 04×43]、ph$1450d←ph$1450a(sta 9d 30 07)×1434[X 07×731 05×393 06×224 04×86]。
- 角色（按起始指令字节，逐带一致）：boot 填充＝`sta ($04),y` 间接写零（W1 对它只承认"间接放行"，不声称证明）；`lda #$01/sta $0730,x`＝置 $01 关门；`ora #$80/sta $0730,x`＝升位 01→81；`and #$7f/sta $0730,x`＝降位 81→01；`lda #$00/sta $0730,x`＝清零开门。
- ★数组归属读数：$883b 读的是 $0734,x，而置位/清零指令写的都是 $0730,x——同一窗口从 $0730 连续排到 $0737 以上 ⇒ "$0734 是 $0730 八槽数组的高四槽"有读数支持；语义归属提请 idiom 线，本批不命名。

## ② 镜像核对（W2）：读到的就是最后一次写的
- pause：$883b 读 10450 次，镜像一致 10450＋无写记录且读到总线初值 0 共 0，违例 0。⇒ 关门值不是读侧算出来的，是写手留下的；p163 的闸门字节与 p164 的写入历史两台仪器互洽。
- over：$883b 读 97200 次，镜像一致 97200＋无写记录且读到总线初值 0 共 0，违例 0。⇒ 关门值不是读侧算出来的，是写手留下的；p163 的闸门字节与 p164 的写入历史两台仪器互洽。
- bossinj：$883b 读 215883 次，镜像一致 215883＋无写记录且读到总线初值 0 共 0，违例 0。⇒ 关门值不是读侧算出来的，是写手留下的；p163 的闸门字节与 p164 的写入历史两台仪器互洽。

## ③ 与 p163 互证（W5）
- pause：Σreadv=10450＝p163 x<4 入口数；非零读数 0x=00,v=81,22x=01,v=81,61x=02,v=01,7x=02,v=81,12x=03,v=01,7x=03,v=81,232＝p163 early；逐 (x,值) 分布⇄p163 gatev 逐格相等（W5 已判）。
- over：Σreadv=97200＝p163 x<4 入口数；非零读数 0x=00,v=81,44x=01,v=81,1142x=02,v=01,110x=02,v=81,432x=03,v=01,243x=03,v=81,3862＝p163 early；逐 (x,值) 分布⇄p163 gatev 逐格相等（W5 已判）。
- bossinj：Σreadv=215883＝p163 x<4 入口数；非零读数 0x=01,v=81,2385x=02,v=01,167x=02,v=81,754x=03,v=01,424x=03,v=81,5616＝p163 early；逐 (x,值) 分布⇄p163 gatev 逐格相等（W5 已判）。

## ④ 值域（W4）与账目（W3）
- pause：主窗写入值 ⊆ {00,01,81}；Σproducer.n=32295＝主窗 386＋邻居 31909；每站 Σcells==n、nMain==主窗 cells 和。
- over：主窗写入值 ⊆ {00,01,81}；Σproducer.n=251813＝主窗 4407＋邻居 247406；每站 Σcells==n、nMain==主窗 cells 和。
- bossinj：主窗写入值 ⊆ {00,01,81}；Σproducer.n=635507＝主窗 7130＋邻居 628377；每站 Σcells==n、nMain==主窗 cells 和。

## ⑤ 只登记不判
- 邻居格 $0730..$0733/$0738..$073F 的写手照发布（json producers 全量含 nMain 分账），本批不裁决它们各自语义；boot 间接站 ph$1fd7d 的覆盖范围由填充循环决定，值域判据只覆盖主窗。
- 不裁决 $01 与 $81 的领域含义（bit7 是什么）；不说写手集合是 ROM 全集（未跑的带没有读数）；不发规则、`Game::tick()` 一字不接。

## ⑥ 判据电池
- 电池件＝evidence/p5b164_mutate.json（sha bf89d36a3848…）：BASE 绿 + CAUGHT 16 + GREEN 5 + MISS 0 + WRONGGATE 0 + BAD 0。
  - R1 RED→CAUGHT（want J4／got J4）：meta.tapeSha 换假 sha
  - R2 RED→CAUGHT（want J4／got J4）：meta.producerSha 换假 sha（仪器换件即红）
  - R3 RED→CAUGHT（want J4／got J4）：tail.frames +1（⇄meta.frames 失配）
  - R4 RED→CAUGHT（want J4／got J4）：tail.boots +1（≠resets+1）
  - R5 RED→CAUGHT（want W1／got W1）：站点换名 ram$07e0（解析不出 ph）
  - R6 RED→CAUGHT（want W1／got W1）：boot 站点挪到 ph$1483e（前 6 字节无存储类指令）
  - R7 RED→CAUGHT（want W1／got W1）：sta $0730,x 的 cell 挪到 $0930（base+$FF 窗外）
  - R8 RED→CAUGHT（want W2／got W2）：mirrorBad=1（读到的≠最后写入）
  - R9 RED→CAUGHT（want W2／got W2）：mirrorOk −1（镜像和⇄gateReads 破）
  - R10 RED→CAUGHT（want W3／got W3）：站点 n −1（Σn⇄writesMain+nb 破）
  - R11 RED→CAUGHT（want W3／got W3）：writesMain −1（⇄ΣnMain 破）
  - R12 RED→CAUGHT（want W3／got W3）：站点 nMain −1（⇄该站主窗 cells 和破）
  - R13 RED→CAUGHT（want W4／got W4）：主窗 0734 添写入值 $ff（值域 {00,01,81} 破）
  - R14 RED→CAUGHT（want W5／got W5）：非零读数挪成零（⇄p163 early 破，总数不动）
  - R15 RED→CAUGHT（want W5／got W5）：零读数在 x 间挪格（Σ与非零都不动，逐格分布⇄p163 破）
  - R16 RED→CAUGHT（want W5／got W5）：readv 删一条（Σreadv⇄p163 x<4 入口破）
  - G1 GREEN→GREEN（want -／got W1）：正对照：只改 ctx 帧号（只登记）
  - G2 GREEN→GREEN（want -／got W1）：正对照：只改 xs 直方（只登记）
  - G3 GREEN→GREEN（want -／got W1）：正对照：只改 producer.vals（只登记）
  - B1 GREEN→GREEN（want -／got W1）：已声明盲区：追加行不该被判据逮住
