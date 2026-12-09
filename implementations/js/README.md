# JS 实现区（P2 迁入点）

目标布局：runtime/ + machines/{cpu,systems}/ + games/{sabotage,double-dragon-ii,swashbuckler}/ + tools/。
当前代码仍在仓库根 `*_js/` 三目录与 `platform/shared/`；P2 整体迁移，
迁移批 diff 必须只含路径与路径字面量，迁后 dd/sabotage 双侧门禁读数复跑一致。
