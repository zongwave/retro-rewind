# b126d 例程批：$1BBAC code island 转正（boss_meter_arm_bbac）

## 来源
b126c §5：六路中 B/C 不通过判 DROP——冷跨类 JSR$BBAC@$18cb9 为真实入口，宿主=已证
scriptcmd boss_meter_8c5b（span [18c5b,18ce4)）。本批按 b126b 岛吸收先例转正。

## 证据
- 入口：boss_meter_8c5b doc 明载"未到位→JSR 未证 $BBAC"；静态站 phys$18cb9。
- 语义闭合（disasm 见 /tmp/v60/b126d/disasm.txt）：TYA/PHA/TXA/PHA 现场保存 →
  门 $0422==5∧$d1>=3 → $0435 三态选阈 Y($21 直落/$2F/$29) → INC $039b 计数环 →
  到限 X=表 $BC10($04a5&3) 扫 $3c,x 挂位，臂体落在已证 scene_mode5_service_bbf2
  ($1bbf2 起，其 doc 早已完整描述本流=两半互证) → 共享尾 $1bc0d JMP 已证 $BCC9。
- 夹逼：前邻已证 pace_sched_tail_bb4f [1bb4f,1bba4)、表 $BBA4 [1bba4,1bbac)
  (其 doc 注"表 $BBA4(9B) 独立 STATIC-DATA"——实际本 span 起点即 $1bbac，不含表)；
  后邻已证 bbf2 [1bbf2,1bc14)。
- 闸门：routine_equiv stage4 3611 黑盒 PASS(新例程 4 状态)；span_audit 例程 924，
  跨域互撞=0 无新增；final_debt 568→562(冷块 6 转正)；bundle 冒烟 PASS。

## 账
判据 568→562；REMAINING 行首批注 + b126d 区块注（沿 b126b"以 idiom 为账"先例）。
