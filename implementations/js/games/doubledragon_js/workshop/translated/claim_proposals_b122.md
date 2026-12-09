# b122 挂起解除批证据（TBL-E278 宽口径挂起 → STATIC-DATA 转正）

## 背景
TBL-E278（R3-POINTER phys$0e278 win$a278 9B 1块/4条，b7）b117 剔出转宽口径挂起：
已证 span scene_gate_a1c8 续体 phys$121d8 `JSR $a278` 与窗同 8K 窗类（奇 bank→$A000），
若该调用执行时 $A000 槽恰映射 b7 即打靶本窗。b117 剔除，终审项 4 挂账待 bank 映射序列证据。

## b122 闭合证据（沿 b119 三通道模板之①②，③不需要——风险站点唯一且可直probe）
- 通道①（b117 已证沿用）：33-bin hist 窗内逐字节全 0；形态=`8d a2 82 a2 98 a2 05 30 a3`
  `xx a2` 指针三元组（与 c154 指针族同构），uniq=7/9。
- 通道②（本批新增）：probe_e278_all——31 带全量（advL2/3/4、L00-L08、bot×3、p5/p7、
  2p、menu、gameover 等）站点 phys$121d8 执行时刻 $A000 槽映射快照：
  **hits 290471 次，bad(=pendingBank b7) 0 次，观测映射 9 种、从未含 b7**
  ⇒ 已证调用路径的全部实际执行中落点从不进 b7 副本；b7 窗维持"声明数据且从未执行"。
  日志 /tmp/v60/b119/probe_e278_all.log；脚本 probe 同 b119 probe_sites 模板。
- 20a4 对照：hits 0/bad 0——命中为零不构成映射证据，且形态三态不可判别，维持挂起
  （Preserve Uncertainty，沿 HANDOFF §在跑 注记）。

## 台账影响
+1 行 1 块/4 条；DEBT 尾行 2061→2060；终局判据 597→596（e278 块原在冷区清单）。
终审项 4 闭合（HANDOFF §终审项划销）。
