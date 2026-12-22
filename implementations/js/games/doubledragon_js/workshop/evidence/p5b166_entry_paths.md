# P5b166 主窗写入口路径动态验证（schema dd2-p5b166/v1）

| 带 | 帧 | boots | evs | clear：g503＝p164 nMain｜d317[19]＝p165 块外入｜余额＝p165 attr | set：写数｜g110/g116 派发｜depMiss |
|---|---|---|---|---|---|
| pause | 3600 | 1 | 386 | g503=80 d317[19]=64 余额=16 | set n=80 g110=52 g116=54 depMiss=1 |
| over | 20300 | 1 | 4407 | g503=785 d317[19]=785 余额=0 | set n=986 g110=668 g116=681 depMiss=12 |
| bossinj | 60000 | 2 | 7130 | g503=1434 d317[19]=1262 余额=172 | set n=1518 g110=1349 g116=928 depMiss=20 |

判据：J4 sha 族＋depmiss 白名单；V1 g503＝p164 clear nMain；V2 d317[19]＝p165 outBlock；V3 余额＝p165 attr；
V4 clear/set fr 格集合逐带钉（clear：over attr=0 无 ph$1409a 格；set：bossinj 另含 ph$141b4=1＝jsr $8026→ph$14026 栈顶回落，登记不解释）；V5 全量最内层在途（clear g503 100%、set g116＝写数−depMiss、clear 零 depmiss）；
V6 Σd317＝g317∧g245＝g263 全带，g26d＝g317 仅 pause/over（bossinj g26d−g317＝10106 未取证只登记）；V7 每站 X 直方⇄p164 逐格。

只登记不作判据：par 直方、gnmi、g110/g116 派发数（钩＝编译块入口外部派发口径，块内回跳不重触发⇒派发数<写数是本设计预期），depmiss 现场快照。

depmiss 机理假设（登记为假设不承重）：中断落在块体内指令边界⇒引擎返回宿主循环（外层钩 finally 退栈）⇒RTI 后从落点重新 dispatch。
