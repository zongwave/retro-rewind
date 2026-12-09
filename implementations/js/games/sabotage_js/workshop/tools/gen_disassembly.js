#!/usr/bin/env node
"use strict";
/* Generate docs/DISASSEMBLY.md — a complete, annotated 6502 disassembly of
 * the Sabotage program image used by this reconstruction.
 *
 *   SABOTAGE_BIN=/path/to/Sabotage node tools/gen_disassembly.js
 *
 * The instruction facts come from gen/sabotage.listing.json produced by
 * compile_sabotage.js.  Labels come from translated/layout.json and the idiom
 * registry.  Comments are our own; no third-party listing text is copied.
 */
const fs = require("fs");
const path = require("path");
const ROOT = path.join(__dirname, "..");
const BASE = path.join(ROOT, "..");
const args = process.argv.slice(2);
const oi = args.indexOf("--out");
const OUT = oi >= 0 ? args[oi + 1] : path.join(BASE, "docs/DISASSEMBLY.md");

const layout = JSON.parse(fs.readFileSync(path.join(ROOT, "translated/layout.json"), "utf8"));
const listing = JSON.parse(fs.readFileSync(path.join(ROOT, "gen/sabotage.listing.json"), "utf8"));
const { decode } = require("./disasm6502.js");

const BIN = process.env.SABOTAGE_BIN || "/tmp/sabotage_zip/Sabotage";
let img = null;
try { img = fs.readFileSync(BIN); } catch (_) { /* fall back to data snapshot */ }
const dataGen = require(path.join(ROOT, "gen/sabotage.data.gen.js"));
const dataMap = new Map(dataGen.ram);
function rd(a) {
  if (img) return a < 0x4000 ? img[a - 0x1d00] : img[0x300 + (a - 0x4000)];
  return dataMap.get(a) || 0;
}

const hex = (n, w = 4) => "$" + n.toString(16).toUpperCase().padStart(w, "0");
const hx2 = (n) => n.toString(16).toUpperCase().padStart(2, "0");

/* ── labels ─────────────────────────────────────────────────────────────── */
const labelAt = new Map();
const nameCount = new Map();
function addLabel(a, name) {
  if (!name) return;
  const old = labelAt.get(a);
  if (old) return;
  labelAt.set(a, name);
}
for (const [a, n] of Object.entries(layout.labels)) addLabel(parseInt(a, 16), n);

/* Data labels that are not in the layout table but are useful in the listing. */
const MANUAL_DATA = [
  [0x1d03, "copy_protect_data", "复制保护校验数据"],
  [0x1d4c, "reloc_vector", "重定位指针（$1D1E/$1D1F）"],
  [0x71d3, "text_strings", "内嵌文本字符串（高位置 1 显示）"],
  [0x736b, "text_line_addrs_dup", "文本页行地址表副本（未引用）"],
  [0x739b, "extra_table", "未引用数据表（疑似角度/速度表）"],
];
for (const [a, n] of MANUAL_DATA) addLabel(a, n);

/* Manual code regions that are outside the 49 semantic-layer spans. */
const MANUAL = [
  { name: "boot_start", entry: 0x1d00, end: 0x1d03, domain: "boot",
    doc: "Boot stub entry: jump to the copy-protection / relocation code at $1D1F." },
  { name: "fill_holes", entry: 0x1d1f, end: 0x1db5, domain: "boot",
    doc: "Copy-protection hole filler: writes a checksum pattern, erases the stub, then relocates $2000-$5FFF to $4000-$7FFF." },
  { name: "warm_init_key_loop", entry: 0x4044, end: 0x40b4, domain: "init",
    doc: "Warm-init key loop: wait for a key/steering input and update the title screen." },
  { name: "self_destruct", entry: 0x4266, end: 0x427a, domain: "protection",
    doc: "Copy-protection failure path: overwrite the program with $00 and loop." },
  { name: "erase_and_start", entry: 0x42bc, end: 0x42d5, domain: "boot",
    doc: "Startup stub: clear $1D00-$1FFF, then jump to cold_init ($4000)." },
  { name: "drop_para_cont", entry: 0x4571, end: 0x45a0, domain: "para",
    doc: "Drop-para tail: choose a free ground column, bump the ground height and initialise the para record." },
  { name: "text_dup", entry: 0x7303, end: 0x736b, domain: "text",
    doc: "未引用的重复文本例程副本（$7131-$71A2 的副本，主程序不调用）。" },
];

const DOMAINS = ["mainloop", "init", "input", "gun", "para", "flier", "shells",
  "bomb", "shrapnel", "sabotage", "score", "sound", "text"];
const routineByEntry = new Map();
const routineList = [];
for (const d of DOMAINS) {
  const mod = require(path.join(BASE, "idiom", d + ".js"));
  for (const rt of mod.routines) {
    const [a, b] = rt.spans[0];
    const rec = { name: rt.name, entry: a, end: b, domain: d, doc: rt.doc, impl: !!rt.impl };
    routineByEntry.set(a, rec);
    routineList.push(rec);
  }
}
for (const rt of MANUAL) {
  routineByEntry.set(rt.entry, rt);
  routineList.push(rt);
}
routineList.sort((x, y) => x.entry - y.entry);

/* Routine entry names win over the layout's internal label. */
for (const rt of routineList) {
  labelAt.delete(rt.entry);
  addLabel(rt.entry, rt.name);
}
for (const [a, n] of Object.entries(layout.labels)) {
  const addr = parseInt(a, 16);
  if (!labelAt.has(addr)) addLabel(addr, n);
}

/* Branch/jump/call targets get a label if they do not already have one. */
const codeAddrs = new Map();
for (const insn of listing) codeAddrs.set(insn.addr, insn);
/* $7303-$736A is an unreferenced duplicate of the text routines.  The
 * compiler deliberately does not translate it, but the disassembly lists it. */
const extraInsns = decode({ read: rd }, [[0x7303, 0x736b]]);
for (const insn of extraInsns) codeAddrs.set(insn.addr, insn);
const extraSet = new Set(extraInsns.map((i) => i.addr));
const TARGET_MN = new Set(["jsr", "jmp", "beq", "bne", "bcc", "bcs", "bpl", "bmi", "bvc", "bvs"]);
for (const insn of listing) {
  if (!TARGET_MN.has(insn.mn)) continue;
  const t = targetOf(insn);
  if (t === null) continue;
  if (!labelAt.has(t) && codeAddrs.has(t)) addLabel(t, "L_" + t.toString(16).toUpperCase().padStart(4, "0"));
}
/* Re-count names after all labels are known. */
for (const n of labelAt.values()) nameCount.set(n, (nameCount.get(n) || 0) + 1);
function dispName(a) {
  const n = labelAt.get(a);
  if (!n) return null;
  return nameCount.get(n) > 1 ? n + "_" + a.toString(16).toUpperCase().padStart(4, "0") : n;
}

function targetOf(insn) {
  const b = insn.bytes;
  if (insn.mode === "r") {
    const off = b[1] < 0x80 ? b[1] : b[1] - 256;
    return (insn.addr + 2 + off) & 0xffff;
  }
  if (insn.mode === "a") return (b[2] << 8) | b[1];
  return null;
}

/* ── operand / comment text ─────────────────────────────────────────────── */
const HW = {
  0xc000: "KBD 键盘数据",
  0xc010: "KBDSTRB 清键盘选通",
  0xc030: "SPKR 扬声器翻转",
  0xc050: "TXTCLR 图形模式",
  0xc051: "TXTSET 文本模式",
  0xc052: "MIXCLR 全图形",
  0xc053: "MIXSET 混合图形",
  0xc054: "TXTPAGE1 文本页 1",
  0xc055: "TXTPAGE2 文本页 2",
  0xc056: "LORES 低分图形",
  0xc057: "HIRES 高分图形",
  0xc061: "BUTN0 按钮 0",
  0xc062: "BUTN1 按钮 1",
  0xc064: "PADDL0 桨 0",
  0xc065: "PADDL1 桨 1",
  0xc070: "PTRIG 触发桨",
};

function operand(insn) {
  const b = insn.bytes;
  const z = b[1] || 0;
  const w = ((b[2] || 0) << 8) | z;
  switch (insn.mode) {
    case "m": return "";
    case "c": return "A";
    case "i": return "#" + hex(z, 2);
    case "z": return hex(z, 2);
    case "X": return hex(z, 2) + ",X";
    case "Y": return hex(z, 2) + ",Y";
    case "a": return hex(w, 4);
    case "A": return hex(w, 4) + ",X";
    case "B": return hex(w, 4) + ",Y";
    case "I": return "(" + hex(z, 2) + ",X)";
    case "J": return "(" + hex(z, 2) + "),Y";
    case "r": return hex(targetOf(insn), 4);
    default: return "?";
  }
}

function addrRef(insn, base) {
  const n = dispName(base);
  return n ? n + " " + hex(base) : hex(base);
}

function srcExpr(insn) {
  const b = insn.bytes;
  const z = b[1] || 0;
  const w = ((b[2] || 0) << 8) | z;
  switch (insn.mode) {
    case "i": return "#" + hex(z, 2);
    case "z": return "[" + addrRef(insn, z) + "]";
    case "X": return "[" + addrRef(insn, z) + "+X]";
    case "Y": return "[" + addrRef(insn, z) + "+Y]";
    case "a": return "[" + addrRef(insn, w) + "]";
    case "A": return "[" + addrRef(insn, w) + "+X]";
    case "B": return "[" + addrRef(insn, w) + "+Y]";
    case "I": return "[(" + hex(z, 2) + "+X)]";
    case "J": return "[(" + hex(z, 2) + ")+Y]";
    default: return operand(insn);
  }
}

function dstExpr(insn) { return srcExpr(insn); }

const BRANCH = { beq: "Z=1", bne: "Z=0", bcc: "C=0", bcs: "C=1", bpl: "N=0", bmi: "N=1", bvc: "V=0", bvs: "V=1" };

function describe(insn) {
  const mn = insn.mn;
  const t = targetOf(insn);
  const tname = t !== null ? (dispName(t) || hex(t)) : null;
  switch (mn) {
    case "lda": return "A ← " + srcExpr(insn);
    case "ldx": return "X ← " + srcExpr(insn);
    case "ldy": return "Y ← " + srcExpr(insn);
    case "sta": return dstExpr(insn) + " ← A";
    case "stx": return dstExpr(insn) + " ← X";
    case "sty": return dstExpr(insn) + " ← Y";
    case "adc": return "A ← A + " + srcExpr(insn) + " + C";
    case "sbc": return "A ← A - " + srcExpr(insn) + " - (1-C)";
    case "and": return "A ← A & " + srcExpr(insn);
    case "ora": return "A ← A | " + srcExpr(insn);
    case "eor": return "A ← A ^ " + srcExpr(insn);
    case "cmp": return "比较 A 与 " + srcExpr(insn);
    case "cpx": return "比较 X 与 " + srcExpr(insn);
    case "cpy": return "比较 Y 与 " + srcExpr(insn);
    case "bit": return "测试 A & " + srcExpr(insn);
    case "inc": return dstExpr(insn) + " ← " + dstExpr(insn) + "+1";
    case "dec": return dstExpr(insn) + " ← " + dstExpr(insn) + "-1";
    case "asl": return (insn.mode === "c" ? "A" : dstExpr(insn)) + " ← 左移一位";
    case "lsr": return (insn.mode === "c" ? "A" : dstExpr(insn)) + " ← 逻辑右移一位";
    case "rol": return (insn.mode === "c" ? "A" : dstExpr(insn)) + " ← 循环左移一位";
    case "ror": return (insn.mode === "c" ? "A" : dstExpr(insn)) + " ← 循环右移一位";
    case "jsr": return "调用 " + tname;
    case "jmp": return "跳转 " + tname;
    case "rts": return "返回";
    case "rti": return "中断返回";
    case "brk": return "断点";
    case "pha": return "压栈 A";
    case "pla": return "出栈 → A";
    case "php": return "压栈 P";
    case "plp": return "出栈 → P";
    case "tax": return "X ← A";
    case "tay": return "Y ← A";
    case "txa": return "A ← X";
    case "tya": return "A ← Y";
    case "tsx": return "X ← SP";
    case "txs": return "SP ← X";
    case "inx": return "X ← X+1";
    case "iny": return "Y ← Y+1";
    case "dex": return "X ← X-1";
    case "dey": return "Y ← Y-1";
    case "clc": return "清进位 C";
    case "sec": return "置进位 C";
    case "cli": return "开中断";
    case "sei": return "关中断";
    case "clv": return "清溢出 V";
    case "cld": return "清十进制模式";
    case "sed": return "置十进制模式";
    case "nop": return "空操作";
    default:
      if (BRANCH[mn]) return "若 " + BRANCH[mn] + " 则跳转 " + tname;
      return mn.toUpperCase() + " " + operand(insn);
  }
}

function hwNote(insn) {
  const b = insn.bytes;
  let a = null;
  if (insn.mode === "a") a = (b[2] << 8) | b[1];
  else if (insn.mode === "z") a = b[1];
  if (a !== null && HW[a]) return HW[a];
  return null;
}

/* ── data annotations ───────────────────────────────────────────────────── */
const DATA_DOC = {
  gun_addrs: "炮塔角度 → 精灵位图地址表",
  gun_erase: "炮塔擦除掩码",
  hires_addr_hi: "HIRES 行地址高字节表（160 行）",
  hires_addr_lo: "HIRES 行地址低字节表（160 行）",
  xc_to_byte: "X 坐标 → HIRES 字节偏移",
  xc_to_pixel: "X 坐标 → 像素掩码",
  para_thresholds: "伞兵生成阈值",
  flier_thresholds: "飞机生成阈值",
  sound_addrs: "音效事件 → 延迟/音高表",
  para_addrs: "伞兵动画帧地址表",
  flier_addrs: "飞机精灵地址表",
  flier_bmp_off: "飞机位图偏移表",
  bomb_offsets: "炸弹位图偏移表",
  bomb_images: "炸弹位图地址表",
  shrapnel_addrs: "碎片位图地址表",
  shrapnel_blank: "碎片擦除位图",
  number_glyphs: "数字 0-9 的字模",
  text_line_addrs: "文本页 1 行地址表（24 行）",
  score_tmp: "分数 BCD 临时值",
  score_lz_flag: "前导零抑制标志",
  score_change: "分数变化量",
  ground_height_0: "地面高度数组（40 列）",
  para_status: "伞兵状态数组（8 槽，步长 5）",
  para_old_status: "伞兵旧状态数组",
  para_xpos: "伞兵 X 坐标数组",
  shell_base: "炮弹数组（8 槽，步长 9）",
  flier_base: "飞机数组（4 槽，步长 10）",
  bomb_old_status: "炸弹旧状态数组（2 槽）",
  bomb_status: "炸弹状态数组",
  bomb_x_lo: "炸弹 X 低字节数组",
  bomb_x_hi: "炸弹 X 高字节数组",
  bomb_y: "炸弹 Y 数组",
  bomb_vel_idx: "炸弹速度索引",
  bomb_dx: "炸弹 X 速度",
  bomb_dy: "炸弹 Y 速度",
  shrp_xhi: "碎片 X 高字节数组",
  shrp_xvel: "碎片 X 速度数组",
  shrp_y: "碎片 Y 数组",
  shrp_color: "碎片颜色数组",
  shrp_old_xlo_x8: "碎片旧 X 低字节×8",
  shrp_old_xhi: "碎片旧 X 高字节",
  shrp_old_y: "碎片旧 Y",
  shrp_old_status: "碎片旧状态",
  shrp_old_color: "碎片旧颜色",
  shrp_frag_type: "碎片类型表",
  shrp_count_tab: "碎片数量表",
  shrp_vel_mask: "碎片速度掩码",
  shrp_color_sets: "碎片颜色组",
  shrp_ypos_mask: "碎片 Y 位置掩码",
  shrp_ypos_half: "碎片 Y 半格偏移",
  shrp_xpos_mask: "碎片 X 位置掩码",
  shrp_xpos_half: "碎片 X 半格偏移",
  trooper_0: "行走伞兵动画帧 0",
  trooper_1: "行走伞兵动画帧 1",
  trooper_2: "行走伞兵动画帧 2",
  trooper_3: "行走伞兵动画帧 3",
  trooper_4: "行走伞兵动画帧 4",
  trooper_5: "行走伞兵动画帧 5",
  trooper_6: "行走伞兵动画帧 6",
  para_img_tmp: "当前伞兵动画帧缓冲",
  sound0: "音效 0 数据",
  sound1: "音效 1 数据",
  sound2: "音效 2 数据",
  sound3: "音效 3 数据",
  sound4: "音效 4 数据",
  sound5: "音效 5 数据",
  sound6: "音效 6 数据",
  sound7: "音效 7 数据",
  sound8: "音效 8 数据",
  sound9: "音效 9 数据",
  sound_event_num: "当前音效事件号",
  sound_event_ctr: "当前音效剩余计数",
  heli_left: "直升机朝左位图",
  heli_right: "直升机朝右位图",
  bomber_left: "轰炸机朝左位图",
  bomber_right: "轰炸机朝右位图",
  shrapnel_1: "碎片位图 1",
  shrapnel_2: "碎片位图 2",
  shrapnel_3: "碎片位图 3",
  shrapnel_4: "碎片位图 4",
  shrapnel_5: "碎片位图 5",
  shrapnel_6: "碎片位图 6",
  ground_color_e: "地面颜色（偶列）",
  ground_color_o: "地面颜色（奇列）",
  colors_even: "偶列颜色表",
  colors_odd: "奇列颜色表",
  shrp_xlo_x8: "碎片 X 低字节×8",
  shrp_yvel: "碎片 Y 速度",
  shrp_status: "碎片状态",
  para_stop_row: "伞兵停止行",
  para_horiz_mvmt: "伞兵水平移动量",
  sabotage_side: "破坏动画方向",
  parwalk_x_hi: "行走伞兵 X 高字节",
  parwalk_x_lo: "行走伞兵 X 低字节",
  parwalk_y: "行走伞兵 Y",
  para_extra_drop: "伞兵额外下落量",
  para_ymove_0: "伞兵 Y 移动表 0",
  para_ymove_1: "伞兵 Y 移动表 1",
  para_ymove_2: "伞兵 Y 移动表 2",
  para_ymove_3: "伞兵 Y 移动表 3",
  is_steerable: "可操控标志",
  para_img: "伞兵图像缓冲",
  shell_deltay_lo: "炮弹 Y 速度低字节表",
  shell_deltay_hi: "炮弹 Y 速度高字节表",
  shell_deltax_lo: "炮弹 X 速度低字节表",
  shell_deltax_hi: "炮弹 X 速度高字节表",
  flier_drop_dir: "飞机投放方向",
  flier_drop_left: "飞机左侧投放点",
  flier_drop_col: "飞机投放列",
  para_fall_dist: "伞兵下落距离",
  cp_check_ctr: "复制保护校验计数器",
  drop_event_ctr: "投放事件计数器",
  btn_fire_ctr: "开火按钮去抖计数器",
  delay_ctr: "延迟计数器",
  bomb_drop_ctr: "炸弹投放计数器",
  paddle0_prev: "桨 0 上次值",
  paddle1_prev: "桨 1 上次值",
  paddle_num: "当前桨编号",
  paddle_sel_flag: "桨选择标志",
  difficulty: "难度",
  heli_mode_ctr: "直升机模式计数器",
  rng_state: "随机数状态",
  high_score: "最高分（BCD，2 字节）",
  gun_destroy_timer: "炮台被毁倒计时",
  old_gun_angle: "旧炮塔角度",
  cur_gun_angle: "当前炮塔角度",
  cur_score: "当前分数（BCD，2 字节）",
  para_drop_threshold: "伞兵投放概率阈值",
  flier_create_threshold: "飞机生成概率阈值",
  wave_counter: "波次计数器（0-6）",
  target_gun_angle: "目标炮塔角度",
  set_to_20: "常量 20",
  flier_y: "飞机 Y 数组",
  flier_x_hi: "飞机 X 高字节数组",
  flier_x_lo: "飞机 X 低字节数组",
  flier_x_vel: "飞机 X 速度数组",
  flier_y_vel: "飞机 Y 速度数组",
  flier_old_y: "飞机旧 Y 数组",
  flier_old_x_hi: "飞机旧 X 高字节数组",
  flier_old_x_lo: "飞机旧 X 低字节数组",
  flier_status: "飞机状态数组",
  copy_protect_data: "复制保护校验数据",
  reloc_vector: "重定位指针（$1D1E/$1D1F）",
  text_strings: "内嵌文本字符串（高位置 1 显示）",
  text_line_addrs_dup: "文本页行地址表副本（未引用）",
  extra_table: "未引用数据表（疑似角度/速度表）",
  para_ypos: "伞兵 Y 数组",
  para_old_ypos: "伞兵旧 Y 数组",
};

function dataDoc(a, len) {
  const n = dispName(a);
  if (n && DATA_DOC[n]) return DATA_DOC[n];
  if (n) return n;
  return null;
}

/* ── emit ──────────────────────────────────────────────────────────────── */
const RANGES = [
  [0x1d00, 0x2000, "启动桩与复制保护"],
  [0x4000, 0x7400, "游戏程序（$4000-$73FF）"],
];

const out = [];
function line(s = "") { out.push(s); }

line("# Sabotage (Apple II, 1981) — 全量注释反汇编");
line("");
line("本文件由 `workshop/tools/gen_disassembly.js` 从本项目自己的 ROM 镜像、");
line("`translated/layout.json` 标签表和 `gen/sabotage.listing.json` 指令清单生成。");
line("**注释为本项目自行整理，不复制任何第三方 listing 文本。**");
line("");
line("## 覆盖范围");
line("");
line("- 启动桩 `$1D00-$1FFF`：复制保护/重定位代码与数据。");
line("- 游戏程序 `$4000-$73FF`：全部 13,312 字节，其中编译代码 6,796 字节 / 3,163 条指令。");
line("- `$7303-$736A` 另有一段未被主程序引用的重复文本例程（55 条指令），为完整性一并反汇编。");
line("- `$2000-$3FFF` 是 HIRES 页，运行时由游戏自行清零，不属程序镜像本身，故不列出。");
line("");
line("## 记号");
line("");
line("- `$XXXX` = 十六进制地址；`#$XX` = 立即数；`[addr]` = 内存内容。");
line("- `A/X/Y` = 累加器/索引寄存器；`C/Z/N/V` = 进位/零/负/溢出标志。");
line("- `←` 表示赋值；`→ label` 表示跳转/调用目标。");
line("- 数据区以 `.byte` 列出，已知表/变量在行尾注释其用途。");
line("");
line("## 例程索引");
line("");
line("| 地址 | 结束 | 域 | 例程 | 实现 | 作用 |");
line("|---|---|---|---|---|---|");
for (const rt of routineList) {
  line(`| \`${hex(rt.entry)}\` | \`${hex(rt.end)}\` | ${rt.domain} | \`${rt.name}\` | ${rt.impl ? "JS" : "span"} | ${rt.doc} |`);
}
line("");
line("> `JS` = 已手写语义实现；`span` = 由编译指令流承载的语义壳。");
line("");

let lastRoutine = null;
let dataBytes = 0, insnCount = 0, extraInsnCount = 0;

line("## 反汇编清单");
line("");
line("```asm");
for (const [start, end, title] of RANGES) {
  line(`; ═══════════════════════════════════════════════════════════════════`);
  line(`; ${title}`);
  line(`; ═══════════════════════════════════════════════════════════════════`);
  line("");
  let a = start;
  while (a < end) {
    const insn = codeAddrs.get(a);
    if (insn) {
      const rt = routineByEntry.get(a);
      if (rt) {
        line("");
        line(`; ── ${hex(rt.entry)}  ${rt.name}  [${rt.domain}] ──`);
        line(`; ${rt.doc}`);
        line("");
        lastRoutine = rt;
      }
      const lbl = dispName(a);
      if (lbl) line(`${lbl}:`);
      const bytes = insn.bytes.map(hx2).join(" ").padEnd(8);
      const asm = (insn.mn + " " + operand(insn)).trim().toUpperCase().padEnd(16);
      let cmt = describe(insn);
      const hw = hwNote(insn);
      if (hw) cmt += "  [" + hw + "]";
      line(`${hex(a)}  ${bytes}  ${asm} ; ${cmt}`);
      a += insn.bytes.length;
      insnCount++;
      if (extraSet.has(insn.addr)) extraInsnCount++;
      continue;
    }
    /* data run: stop at the next instruction or label */
    let b = a + 1;
    while (b < end && !codeAddrs.has(b) && !labelAt.has(b)) b++;
    const lbl = dispName(a);
    if (lbl) {
      line("");
      line(`${lbl}:`);
    }
    const doc = dataDoc(a, b - a);
    for (let p = a; p < b; p += 8) {
      const q = Math.min(p + 8, b);
      const bytes = [];
      for (let x = p; x < q; x++) bytes.push(hx2(rd(x)));
      const raw = Array.from({ length: q - p }, (_, i) => rd(p + i));
      let best = "", run = "";
      for (const v of raw) {
        const c = v & 0x7f;
        if (c >= 0x20 && c < 0x7f) { run += String.fromCharCode(c); if (run.length > best.length) best = run; }
        else run = "";
      }
      let cmt = p === a && doc ? doc : "";
      if (best.trim().length >= 4) cmt = (cmt ? cmt + "  " : "") + '"' + best.replace(/\s+$/, "") + '"';
      line(`${hex(p)}  ${bytes.join(" ").padEnd(23)}  .byte ${bytes.map((x) => "$" + x).join(",")}${cmt ? " ; " + cmt : ""}`);
    }
    dataBytes += b - a;
    a = b;
  }
  line("");
}
line("```");
line("");

line("## 统计");
line("");
line(`- 编译指令：**${insnCount - extraInsnCount}** 条（另列出未引用的重复文本例程 **${extraInsnCount}** 条）`);
line(`- 代码字节：**${listing.reduce((s, i) => s + i.bytes.length, 0)}** 字节`);
line(`- 数据字节：**${dataBytes}** 字节（含启动桩与程序尾部字符串/填充）`);
line(`- 标签：**${labelAt.size}** 个`);
line("");
line("## 重新生成");
line("");
line("```bash");
line("cd implementations/js/games/sabotage_js");
line("SABOTAGE_BIN=/path/to/Sabotage node workshop/tools/compile_sabotage.js");
line("SABOTAGE_BIN=/path/to/Sabotage node workshop/tools/gen_disassembly.js");
line("```");
line("");

fs.mkdirSync(path.dirname(OUT), { recursive: true });
fs.writeFileSync(OUT, out.join("\n"));
console.log(`wrote ${path.relative(BASE, OUT)}: ${out.length} lines, ${insnCount} insns, ${dataBytes} data bytes, ${labelAt.size} labels`);
