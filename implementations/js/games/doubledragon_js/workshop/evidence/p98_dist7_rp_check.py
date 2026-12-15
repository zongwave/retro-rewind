#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b98 第 0 层返回址（rp）判据：写手站与内核入口的「谁调用我」

要回答的问题：P5b97 把每笔距离写归到了写手所在的**例程**，留下一句「谁调用这条例程没有证人」；
领域线契约 `D-9.closes` 挂着同一件事（内核行缺 rp）。本批判据核三层归属，一层一个证人：
  ① 帧层：每笔写／每次内核入口取栈顶返回址 `ra`，按已发表口径（`tools/tag43_loadcaller.js`＝P5b68）
     反解出「造这一帧那条指令自己的 phys」，键成 `ret$xxxx@ph$yyyyy`＝ret 站；
  ② 例程层：ret 站 ⇒ 调用方例程＝`routineAt(ra−2)`；内核侧那条 JSR 的目标必须＝`ph$09e38`；
  ③ 互证层：另两条独立通道（环境派发站位＝`JMP ($0029)` 那条 ambient 记录；JSR/RTS 影子栈）
     与帧层读数逐项对上；对不上只登记，不改写主证。

★口径（抄已发表件，本批不新增规则）：JSR 压「JSR 址+2」⇒ **JSR 逻辑址＝ra−2**；主证只取第 0 层；
  桥帧（JSR 进跳板造的人造帧）的真实调用者在第 1 层——本批三带 `l1` 全为 null＝带内无桥帧，登记不当反证
  （P5b10 血泪：错位一格读出假 ret$c206，而 ph$1c204 真实指令是 INY）。
★每带常量＝**这条带上钉住的读数**（不是 ROM 可能值域）；换带或换预算＝换读数，全部要重算。
★`xNe`（通道③的 JSR 当场 X ⇄ 写当场 X）只登记不当反证：写手所在例程普遍在 JSR 之后重设 X 装槽号，
  JSR 当场 X ≠ 写当场 X 是常态（与 P5b68 的 `$43` 站不同；件头 `chan.xNote` 同句）。
★跨批腿 X97：与**已入库**的 P5b97 通道件（`dd2-dist7-channel/v1`）对同一批事件逐字段相等——
  v2 只往同一行上加 rp 字段，不许改动 v1 已有读数；`unfedWrites` 同时与领域线独立读数对拍。

本批不证明：装载这个值的玩法语义；派发条件（候选派发模型射程）；状态转换；
  不命名 R-MOVE-2／R-MOVE-3；不接 Game::tick()；不碰 implementations/rust/**。
"""
import argparse,hashlib,json,os,sys,collections

WS=os.path.abspath(os.path.join(os.path.dirname(__file__),".."))

# ── 每带常量（读数；由 /tmp/p98/mk_bandconst.py 从 A 档通道件生成后逐带核过抄入。改带＝整块重算）──
DATA = json.loads(r'''{
 "order": [
  "tape_fuzz_long",
  "tape_advL4",
  "tape_play1"
 ],
 "bands": {
  "tape_fuzz_long": {
   "budget": 2600,
   "srcSha": "a3d699b9b69ccf90",
   "w": 322,
   "k": 715,
   "kOk": 715,
   "kBad": 0,
   "kNone": 0,
   "pairDis": 0,
   "unfedWrites": 46,
   "kNonJsr": 0,
   "kTgtBad": 0,
   "bridgeNoL1": 0,
   "kindW": {
    "jsr": 322
   },
   "kindK": {
    "jsr": 715
   },
   "relW": {
    "jsr:sameRoutine": 7,
    "jsr:toTrampoline": 315
   },
   "relK": {
    "jsr:sameRoutine": 715
   },
   "retSet": [
    "ret$8067@ph$08065",
    "ret$ed44@ph$1ed42"
   ],
   "kRetSet": [
    "ret$81ed@ph$081eb",
    "ret$823b@ph$08239",
    "ret$8278@ph$08276",
    "ret$83e6@ph$083e4",
    "ret$86ad@ph$086ab",
    "ret$87fe@ph$087fc",
    "ret$89db@ph$089d9",
    "ret$8e0f@ph$08e0d"
   ],
   "sites": {
    "ph$081ce": {
     "n": 230,
     "rout": "slot_decay_tail_81ca",
     "routHead": "ph$081ca",
     "rets": {
      "ret$8067@ph$08065": 230
     },
     "kinds": {
      "jsr": 230
     },
     "rel": {
      "jsr:toTrampoline": 230
     },
     "sh": [
      0,
      0,
      230
     ],
     "chan": [
      230,
      230,
      0
     ],
     "xBad": 230,
     "slots": {
      "0": 163,
      "2": 48,
      "3": 19
     },
     "vals": {
      "0": 213,
      "1": 11,
      "2": 6
     }
    },
    "ph$08204": {
     "n": 34,
     "rout": "slot_restart_tail_81f2",
     "routHead": "ph$081f2",
     "rets": {
      "ret$8067@ph$08065": 34
     },
     "kinds": {
      "jsr": 34
     },
     "rel": {
      "jsr:toTrampoline": 34
     },
     "sh": [
      0,
      0,
      34
     ],
     "chan": [
      34,
      34,
      0
     ],
     "xBad": 34,
     "slots": {
      "0": 11,
      "2": 16,
      "3": 7
     },
     "vals": {
      "2": 23,
      "4": 11
     }
    },
    "ph$0826e": {
     "n": 4,
     "rout": "slot_timer_preset_825c",
     "routHead": "ph$0825c",
     "rets": {
      "ret$8067@ph$08065": 4
     },
     "kinds": {
      "jsr": 4
     },
     "rel": {
      "jsr:toTrampoline": 4
     },
     "sh": [
      0,
      0,
      4
     ],
     "chan": [
      4,
      4,
      0
     ],
     "xBad": 4,
     "slots": {
      "2": 2,
      "3": 2
     },
     "vals": {
      "5": 4
     }
    },
    "ph$0834f": {
     "n": 3,
     "rout": "slot_init_tail_a_8343",
     "routHead": "ph$08343",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "0": 3
     },
     "vals": {
      "0": 3
     }
    },
    "ph$083b9": {
     "n": 3,
     "rout": "slot_init_tail_b_83ad",
     "routHead": "ph$083ad",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "0": 3
     },
     "vals": {
      "4": 3
     }
    },
    "ph$08674": {
     "n": 5,
     "rout": "anim6_timer_866b",
     "routHead": "ph$0866b",
     "rets": {
      "ret$8067@ph$08065": 5
     },
     "kinds": {
      "jsr": 5
     },
     "rel": {
      "jsr:toTrampoline": 5
     },
     "sh": [
      0,
      0,
      5
     ],
     "chan": [
      5,
      5,
      0
     ],
     "xBad": 5,
     "slots": {
      "0": 5
     },
     "vals": {
      "0": 5
     }
    },
    "ph$086bb": {
     "n": 2,
     "rout": "anim7_timer_86b2",
     "routHead": "ph$086b2",
     "rets": {
      "ret$8067@ph$08065": 2
     },
     "kinds": {
      "jsr": 2
     },
     "rel": {
      "jsr:toTrampoline": 2
     },
     "sh": [
      0,
      0,
      2
     ],
     "chan": [
      2,
      2,
      0
     ],
     "xBad": 2,
     "slots": {
      "0": 1,
      "3": 1
     },
     "vals": {
      "0": 2
     }
    },
    "ph$086e0": {
     "n": 4,
     "rout": "anim8_timer_86d7",
     "routHead": "ph$086d7",
     "rets": {
      "ret$8067@ph$08065": 4
     },
     "kinds": {
      "jsr": 4
     },
     "rel": {
      "jsr:toTrampoline": 4
     },
     "sh": [
      0,
      0,
      4
     ],
     "chan": [
      4,
      4,
      0
     ],
     "xBad": 4,
     "slots": {
      "0": 2,
      "2": 2
     },
     "vals": {
      "0": 4
     }
    },
    "ph$08774": {
     "n": 3,
     "rout": "state26_gate_876b",
     "routHead": "ph$0876b",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "2": 1,
      "3": 2
     },
     "vals": {
      "0": 3
     }
    },
    "ph$08812": {
     "n": 1,
     "rout": "pose7scale_b_8803",
     "routHead": "ph$08803",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "3": 1
     },
     "vals": {
      "3": 1
     }
    },
    "ph$089b5": {
     "n": 2,
     "rout": "pose7_timer_c_89a6",
     "routHead": "ph$089a6",
     "rets": {
      "ret$8067@ph$08065": 2
     },
     "kinds": {
      "jsr": 2
     },
     "rel": {
      "jsr:toTrampoline": 2
     },
     "sh": [
      0,
      0,
      2
     ],
     "chan": [
      2,
      2,
      0
     ],
     "xBad": 2,
     "slots": {
      "2": 1,
      "3": 1
     },
     "vals": {
      "5": 2
     }
    },
    "ph$08c94": {
     "n": 12,
     "rout": "slot_stream_arm_8c86",
     "routHead": "ph$08c86",
     "rets": {
      "ret$8067@ph$08065": 12
     },
     "kinds": {
      "jsr": 12
     },
     "rel": {
      "jsr:toTrampoline": 12
     },
     "sh": [
      0,
      0,
      12
     ],
     "chan": [
      12,
      12,
      0
     ],
     "xBad": 12,
     "slots": {
      "0": 6,
      "2": 5,
      "3": 1
     },
     "vals": {
      "0": 12
     }
    },
    "ph$08d9d": {
     "n": 10,
     "rout": "state15_init_8d91",
     "routHead": "ph$08d91",
     "rets": {
      "ret$8067@ph$08065": 10
     },
     "kinds": {
      "jsr": 10
     },
     "rel": {
      "jsr:toTrampoline": 10
     },
     "sh": [
      0,
      0,
      10
     ],
     "chan": [
      10,
      10,
      0
     ],
     "xBad": 10,
     "slots": {
      "0": 10
     },
     "vals": {
      "0": 10
     }
    },
    "ph$09250": {
     "n": 2,
     "rout": "state06_watch_9247",
     "routHead": "ph$09247",
     "rets": {
      "ret$8067@ph$08065": 2
     },
     "kinds": {
      "jsr": 2
     },
     "rel": {
      "jsr:toTrampoline": 2
     },
     "sh": [
      0,
      0,
      2
     ],
     "chan": [
      2,
      2,
      0
     ],
     "xBad": 2,
     "slots": {
      "2": 2
     },
     "vals": {
      "0": 2
     }
    },
    "ph$1fd7b": {
     "n": 7,
     "rout": "page4_fill_shift",
     "routHead": "ph$1fd6e",
     "rets": {
      "ret$ed44@ph$1ed42": 7
     },
     "kinds": {
      "jsr": 7
     },
     "rel": {
      "jsr:sameRoutine": 7
     },
     "sh": [
      0,
      0,
      7
     ],
     "chan": [
      7,
      7,
      0
     ],
     "xBad": 7,
     "slots": {
      "0": 1,
      "1": 1,
      "2": 1,
      "3": 1,
      "4": 1,
      "5": 1,
      "6": 1
     },
     "vals": {
      "0": 7
     }
    }
   },
   "kcallers": {
    "ret$81ed@ph$081eb": {
     "n": 230,
     "callerRout": "slot_decay_tail_81ca",
     "routHead": "ph$081ca",
     "jsrPh": "ph$081eb",
     "jsrLog": "$81eb",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 213,
     "dHist": {
      "0": 213,
      "1": 11,
      "2": 6
     },
     "slots": {
      "0": 163,
      "2": 48,
      "3": 19
     },
     "hdl": {
      "$81ca": 230
     },
     "chanRec": 230,
     "sh": [
      0,
      0,
      230
     ],
     "ks": [
      1,
      715
     ]
    },
    "ret$823b@ph$08239": {
     "n": 178,
     "callerRout": "slot_restart_tail_81f2",
     "routHead": "ph$081f2",
     "jsrPh": "ph$08239",
     "jsrLog": "$8239",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "2": 142,
      "4": 36
     },
     "slots": {
      "0": 36,
      "2": 104,
      "3": 38
     },
     "hdl": {
      "$81f2": 178
     },
     "chanRec": 178,
     "sh": [
      0,
      0,
      178
     ],
     "ks": [
      5,
      700
     ]
    },
    "ret$8278@ph$08276": {
     "n": 170,
     "callerRout": "slot_timer_preset_825c",
     "routHead": "ph$0825c",
     "jsrPh": "ph$08276",
     "jsrLog": "$8276",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "5": 170
     },
     "slots": {
      "2": 49,
      "3": 121
     },
     "hdl": {
      "$825c": 170
     },
     "chanRec": 170,
     "sh": [
      0,
      0,
      170
     ],
     "ks": [
      14,
      589
     ]
    },
    "ret$83e6@ph$083e4": {
     "n": 36,
     "callerRout": "slot_init_tail_b_cold_83de",
     "routHead": "ph$083de",
     "jsrPh": "ph$083e4",
     "jsrLog": "$83e4",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "4": 36
     },
     "slots": {
      "0": 36
     },
     "hdl": {
      "$83ad": 36
     },
     "chanRec": 36,
     "sh": [
      0,
      0,
      36
     ],
     "ks": [
      44,
      564
     ]
    },
    "ret$86ad@ph$086ab": {
     "n": 25,
     "callerRout": "anim5_latch_8693",
     "routHead": "ph$08693",
     "jsrPh": "ph$086ab",
     "jsrLog": "$86ab",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 12,
     "dHist": {
      "0": 12,
      "4": 13
     },
     "slots": {
      "0": 25
     },
     "hdl": {
      "$8693": 25
     },
     "chanRec": 25,
     "sh": [
      0,
      0,
      25
     ],
     "ks": [
      363,
      654
     ]
    },
    "ret$87fe@ph$087fc": {
     "n": 16,
     "callerRout": "pose7scale_a_87bf",
     "routHead": "ph$087bf",
     "jsrPh": "ph$087fc",
     "jsrLog": "$87fc",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "3": 16
     },
     "slots": {
      "3": 16
     },
     "hdl": {
      "$8803": 16
     },
     "chanRec": 16,
     "sh": [
      0,
      0,
      16
     ],
     "ks": [
      304,
      336
     ]
    },
    "ret$89db@ph$089d9": {
     "n": 44,
     "callerRout": "pose7_timer_c_89a6",
     "routHead": "ph$089a6",
     "jsrPh": "ph$089d9",
     "jsrLog": "$89d9",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "5": 44
     },
     "slots": {
      "2": 22,
      "3": 22
     },
     "hdl": {
      "$89a6": 44
     },
     "chanRec": 44,
     "sh": [
      0,
      0,
      44
     ],
     "ks": [
      576,
      639
     ]
    },
    "ret$8e0f@ph$08e0d": {
     "n": 16,
     "callerRout": "state19_stream_8dee",
     "routHead": "ph$08dee",
     "jsrPh": "ph$08e0d",
     "jsrLog": "$8e0d",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 4,
     "dHist": {
      "0": 4,
      "4": 12
     },
     "slots": {
      "0": 16
     },
     "hdl": {
      "$8dee": 16
     },
     "chanRec": 16,
     "sh": [
      0,
      0,
      16
     ],
     "ks": [
      85,
      362
     ]
    }
   },
   "ra1K": {
    "ret$8067": 715
   },
   "dHistAll": {
    "0": 229,
    "1": 11,
    "2": 148,
    "3": 16,
    "4": 97,
    "5": 214
   },
   "verdictHist": {
    "ok": 715
   },
   "rosHist": {
    "3": 1037
   },
   "xNeRows": 322,
   "writerCallerHist": {
    "pose7_timer_c_89a6→pose7_timer_c_89a6": 44,
    "pose7scale_b_8803→pose7scale_a_87bf": 16,
    "slot_decay_tail_81ca→slot_decay_tail_81ca": 230,
    "slot_init_tail_a_8343→anim5_latch_8693": 12,
    "slot_init_tail_a_8343→state19_stream_8dee": 4,
    "slot_init_tail_b_83ad→anim5_latch_8693": 13,
    "slot_init_tail_b_83ad→slot_init_tail_b_cold_83de": 36,
    "slot_init_tail_b_83ad→state19_stream_8dee": 12,
    "slot_restart_tail_81f2→slot_restart_tail_81f2": 178,
    "slot_timer_preset_825c→slot_timer_preset_825c": 170
   },
   "shadow": {
    "e": 9,
    "n": 4,
    "q": 1024
   },
   "rpNil": 4,
   "chan": {
    "jsr": 1037,
    "miss": 0,
    "rec": 1037,
    "rosOther": 0,
    "xNe": 322
   },
   "route": {
    "miss": 0,
    "ne": 0,
    "noRoute": 7,
    "ok": 315
   },
   "kRoute": {
    "miss": 0,
    "ne": 52,
    "ok": 663
   },
   "kRoutePairs": {
    "anim5_latch_8693→anim5_latch_8693": 25,
    "pose7_timer_c_89a6→pose7_timer_c_89a6": 44,
    "pose7scale_a_87bf→pose7scale_b_8803": 16,
    "slot_decay_tail_81ca→slot_decay_tail_81ca": 230,
    "slot_init_tail_b_cold_83de→slot_init_tail_b_83ad": 36,
    "slot_restart_tail_81f2→slot_restart_tail_81f2": 178,
    "slot_timer_preset_825c→slot_timer_preset_825c": 170,
    "state19_stream_8dee→state19_stream_8dee": 16
   },
   "join": {
    "rowsK": 715,
    "rowsW": 322,
    "sha": "a24f003c77d6d97e"
   }
  },
  "tape_advL4": {
   "budget": 4200,
   "srcSha": "30ed9629e2a05137",
   "w": 311,
   "k": 1461,
   "kOk": 1461,
   "kBad": 0,
   "kNone": 0,
   "pairDis": 0,
   "unfedWrites": 60,
   "kNonJsr": 0,
   "kTgtBad": 0,
   "bridgeNoL1": 0,
   "kindW": {
    "jsr": 311
   },
   "kindK": {
    "jsr": 1461
   },
   "relW": {
    "jsr:sameRoutine": 7,
    "jsr:toTrampoline": 304
   },
   "relK": {
    "jsr:sameRoutine": 1461
   },
   "retSet": [
    "ret$8067@ph$08065",
    "ret$ed44@ph$1ed42"
   ],
   "kRetSet": [
    "ret$81ed@ph$081eb",
    "ret$823b@ph$08239",
    "ret$8278@ph$08276",
    "ret$87fe@ph$087fc",
    "ret$9fc7@ph$09fc5"
   ],
   "sites": {
    "ph$081ce": {
     "n": 166,
     "rout": "slot_decay_tail_81ca",
     "routHead": "ph$081ca",
     "rets": {
      "ret$8067@ph$08065": 166
     },
     "kinds": {
      "jsr": 166
     },
     "rel": {
      "jsr:toTrampoline": 166
     },
     "sh": [
      0,
      0,
      166
     ],
     "chan": [
      166,
      166,
      0
     ],
     "xBad": 152,
     "slots": {
      "0": 41,
      "2": 69,
      "3": 56
     },
     "vals": {
      "0": 151,
      "1": 10,
      "2": 5
     }
    },
    "ph$08204": {
     "n": 61,
     "rout": "slot_restart_tail_81f2",
     "routHead": "ph$081f2",
     "rets": {
      "ret$8067@ph$08065": 61
     },
     "kinds": {
      "jsr": 61
     },
     "rel": {
      "jsr:toTrampoline": 61
     },
     "sh": [
      0,
      0,
      61
     ],
     "chan": [
      61,
      61,
      0
     ],
     "xBad": 61,
     "slots": {
      "0": 28,
      "2": 14,
      "3": 19
     },
     "vals": {
      "2": 33,
      "4": 28
     }
    },
    "ph$0826e": {
     "n": 18,
     "rout": "slot_timer_preset_825c",
     "routHead": "ph$0825c",
     "rets": {
      "ret$8067@ph$08065": 18
     },
     "kinds": {
      "jsr": 18
     },
     "rel": {
      "jsr:toTrampoline": 18
     },
     "sh": [
      0,
      0,
      18
     ],
     "chan": [
      18,
      18,
      0
     ],
     "xBad": 18,
     "slots": {
      "2": 4,
      "3": 14
     },
     "vals": {
      "5": 18
     }
    },
    "ph$08674": {
     "n": 2,
     "rout": "anim6_timer_866b",
     "routHead": "ph$0866b",
     "rets": {
      "ret$8067@ph$08065": 2
     },
     "kinds": {
      "jsr": 2
     },
     "rel": {
      "jsr:toTrampoline": 2
     },
     "sh": [
      0,
      0,
      2
     ],
     "chan": [
      2,
      2,
      0
     ],
     "xBad": 2,
     "slots": {
      "0": 1,
      "3": 1
     },
     "vals": {
      "0": 2
     }
    },
    "ph$086bb": {
     "n": 3,
     "rout": "anim7_timer_86b2",
     "routHead": "ph$086b2",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "2": 3
     },
     "vals": {
      "0": 3
     }
    },
    "ph$086e0": {
     "n": 5,
     "rout": "anim8_timer_86d7",
     "routHead": "ph$086d7",
     "rets": {
      "ret$8067@ph$08065": 5
     },
     "kinds": {
      "jsr": 5
     },
     "rel": {
      "jsr:toTrampoline": 5
     },
     "sh": [
      0,
      0,
      5
     ],
     "chan": [
      5,
      5,
      0
     ],
     "xBad": 5,
     "slots": {
      "0": 3,
      "2": 2
     },
     "vals": {
      "0": 5
     }
    },
    "ph$08703": {
     "n": 1,
     "rout": "anim7_relay18_86fa",
     "routHead": "ph$086fa",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "3": 1
     },
     "vals": {
      "0": 1
     }
    },
    "ph$08726": {
     "n": 3,
     "rout": "anim8_relay18_871d",
     "routHead": "ph$0871d",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "0": 1,
      "2": 2
     },
     "vals": {
      "0": 3
     }
    },
    "ph$08749": {
     "n": 4,
     "rout": "anim9_hold_8740",
     "routHead": "ph$08740",
     "rets": {
      "ret$8067@ph$08065": 4
     },
     "kinds": {
      "jsr": 4
     },
     "rel": {
      "jsr:toTrampoline": 4
     },
     "sh": [
      0,
      0,
      4
     ],
     "chan": [
      4,
      4,
      0
     ],
     "xBad": 4,
     "slots": {
      "0": 1,
      "2": 2,
      "3": 1
     },
     "vals": {
      "0": 4
     }
    },
    "ph$08774": {
     "n": 5,
     "rout": "state26_gate_876b",
     "routHead": "ph$0876b",
     "rets": {
      "ret$8067@ph$08065": 5
     },
     "kinds": {
      "jsr": 5
     },
     "rel": {
      "jsr:toTrampoline": 5
     },
     "sh": [
      0,
      0,
      5
     ],
     "chan": [
      5,
      5,
      0
     ],
     "xBad": 5,
     "slots": {
      "0": 1,
      "2": 2,
      "3": 2
     },
     "vals": {
      "0": 5
     }
    },
    "ph$087ce": {
     "n": 1,
     "rout": "pose7scale_a_87bf",
     "routHead": "ph$087bf",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "3": 1
     },
     "vals": {
      "2": 1
     }
    },
    "ph$08812": {
     "n": 2,
     "rout": "pose7scale_b_8803",
     "routHead": "ph$08803",
     "rets": {
      "ret$8067@ph$08065": 2
     },
     "kinds": {
      "jsr": 2
     },
     "rel": {
      "jsr:toTrampoline": 2
     },
     "sh": [
      0,
      0,
      2
     ],
     "chan": [
      2,
      2,
      0
     ],
     "xBad": 2,
     "slots": {
      "0": 1,
      "3": 1
     },
     "vals": {
      "3": 2
     }
    },
    "ph$088ac": {
     "n": 1,
     "rout": "pose7_bfstate_889d",
     "routHead": "ph$0889d",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "2": 1
     },
     "vals": {
      "7": 1
     }
    },
    "ph$0890e": {
     "n": 1,
     "rout": "pose7_refresh2_88ff",
     "routHead": "ph$088ff",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "2": 1
     },
     "vals": {
      "2": 1
     }
    },
    "ph$08c94": {
     "n": 15,
     "rout": "slot_stream_arm_8c86",
     "routHead": "ph$08c86",
     "rets": {
      "ret$8067@ph$08065": 15
     },
     "kinds": {
      "jsr": 15
     },
     "rel": {
      "jsr:toTrampoline": 15
     },
     "sh": [
      0,
      0,
      15
     ],
     "chan": [
      15,
      15,
      0
     ],
     "xBad": 15,
     "slots": {
      "0": 11,
      "2": 4
     },
     "vals": {
      "0": 15
     }
    },
    "ph$08d52": {
     "n": 1,
     "rout": "state13_flip_8d49",
     "routHead": "ph$08d49",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "0": 1
     },
     "vals": {
      "0": 1
     }
    },
    "ph$08d9d": {
     "n": 13,
     "rout": "state15_init_8d91",
     "routHead": "ph$08d91",
     "rets": {
      "ret$8067@ph$08065": 13
     },
     "kinds": {
      "jsr": 13
     },
     "rel": {
      "jsr:toTrampoline": 13
     },
     "sh": [
      0,
      0,
      13
     ],
     "chan": [
      13,
      13,
      0
     ],
     "xBad": 13,
     "slots": {
      "0": 13
     },
     "vals": {
      "0": 13
     }
    },
    "ph$08e5a": {
     "n": 1,
     "rout": "knockback_state19_8e4c",
     "routHead": "ph$08e4c",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "3": 1
     },
     "vals": {
      "3": 1
     }
    },
    "ph$09336": {
     "n": 1,
     "rout": "state28_partnerlock_9321",
     "routHead": "ph$09321",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "0": 1
     },
     "vals": {
      "0": 1
     }
    },
    "ph$1fd7b": {
     "n": 7,
     "rout": "page4_fill_shift",
     "routHead": "ph$1fd6e",
     "rets": {
      "ret$ed44@ph$1ed42": 7
     },
     "kinds": {
      "jsr": 7
     },
     "rel": {
      "jsr:sameRoutine": 7
     },
     "sh": [
      0,
      0,
      7
     ],
     "chan": [
      7,
      7,
      0
     ],
     "xBad": 7,
     "slots": {
      "0": 1,
      "1": 1,
      "2": 1,
      "3": 1,
      "4": 1,
      "5": 1,
      "6": 1
     },
     "vals": {
      "0": 7
     }
    }
   },
   "kcallers": {
    "ret$81ed@ph$081eb": {
     "n": 166,
     "callerRout": "slot_decay_tail_81ca",
     "routHead": "ph$081ca",
     "jsrPh": "ph$081eb",
     "jsrLog": "$81eb",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 151,
     "dHist": {
      "0": 151,
      "1": 10,
      "2": 5
     },
     "slots": {
      "0": 41,
      "2": 69,
      "3": 56
     },
     "hdl": {
      "$81ca": 166
     },
     "chanRec": 166,
     "sh": [
      0,
      0,
      166
     ],
     "ks": [
      1,
      1454
     ]
    },
    "ret$823b@ph$08239": {
     "n": 863,
     "callerRout": "slot_restart_tail_81f2",
     "routHead": "ph$081f2",
     "jsrPh": "ph$08239",
     "jsrLog": "$8239",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "2": 397,
      "4": 466
     },
     "slots": {
      "0": 466,
      "2": 139,
      "3": 258
     },
     "hdl": {
      "$81f2": 863
     },
     "chanRec": 863,
     "sh": [
      0,
      0,
      863
     ],
     "ks": [
      4,
      1461
     ]
    },
    "ret$8278@ph$08276": {
     "n": 332,
     "callerRout": "slot_timer_preset_825c",
     "routHead": "ph$0825c",
     "jsrPh": "ph$08276",
     "jsrLog": "$8276",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "5": 332
     },
     "slots": {
      "2": 174,
      "3": 158
     },
     "hdl": {
      "$825c": 332
     },
     "chanRec": 332,
     "sh": [
      0,
      0,
      332
     ],
     "ks": [
      11,
      941
     ]
    },
    "ret$87fe@ph$087fc": {
     "n": 90,
     "callerRout": "pose7scale_a_87bf",
     "routHead": "ph$087bf",
     "jsrPh": "ph$087fc",
     "jsrLog": "$87fc",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "2": 40,
      "3": 32,
      "7": 18
     },
     "slots": {
      "0": 16,
      "2": 43,
      "3": 31
     },
     "hdl": {
      "$87bf": 15,
      "$8803": 32,
      "$889d": 18,
      "$88ff": 25
     },
     "chanRec": 90,
     "sh": [
      0,
      0,
      90
     ],
     "ks": [
      413,
      1033
     ]
    },
    "ret$9fc7@ph$09fc5": {
     "n": 10,
     "callerRout": "triple_jsr_9fbf",
     "routHead": "ph$09fbf",
     "jsrPh": "ph$09fc5",
     "jsrLog": "$9fc5",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "3": 10
     },
     "slots": {
      "3": 10
     },
     "hdl": {
      "$8e4c": 10
     },
     "chanRec": 10,
     "sh": [
      0,
      0,
      10
     ],
     "ks": [
      976,
      996
     ]
    }
   },
   "ra1K": {
    "ret$8067": 1461
   },
   "dHistAll": {
    "0": 151,
    "1": 10,
    "2": 442,
    "3": 42,
    "4": 466,
    "5": 332,
    "7": 18
   },
   "verdictHist": {
    "ok": 1461
   },
   "rosHist": {
    "3": 1772
   },
   "xNeRows": 297,
   "writerCallerHist": {
    "knockback_state19_8e4c→triple_jsr_9fbf": 10,
    "pose7_bfstate_889d→pose7scale_a_87bf": 18,
    "pose7_refresh2_88ff→pose7scale_a_87bf": 25,
    "pose7scale_a_87bf→pose7scale_a_87bf": 15,
    "pose7scale_b_8803→pose7scale_a_87bf": 32,
    "slot_decay_tail_81ca→slot_decay_tail_81ca": 166,
    "slot_restart_tail_81f2→slot_restart_tail_81f2": 863,
    "slot_timer_preset_825c→slot_timer_preset_825c": 332
   },
   "shadow": {
    "e": 5,
    "n": 5,
    "q": 1762
   },
   "rpNil": 5,
   "chan": {
    "jsr": 1772,
    "miss": 0,
    "rec": 1772,
    "rosOther": 0,
    "xNe": 297
   },
   "route": {
    "miss": 0,
    "ne": 0,
    "noRoute": 7,
    "ok": 304
   },
   "kRoute": {
    "miss": 0,
    "ne": 85,
    "ok": 1376
   },
   "kRoutePairs": {
    "pose7scale_a_87bf→pose7_bfstate_889d": 18,
    "pose7scale_a_87bf→pose7_refresh2_88ff": 25,
    "pose7scale_a_87bf→pose7scale_a_87bf": 15,
    "pose7scale_a_87bf→pose7scale_b_8803": 32,
    "slot_decay_tail_81ca→slot_decay_tail_81ca": 166,
    "slot_restart_tail_81f2→slot_restart_tail_81f2": 863,
    "slot_timer_preset_825c→slot_timer_preset_825c": 332,
    "triple_jsr_9fbf→knockback_state19_8e4c": 10
   },
   "join": {
    "rowsK": 1461,
    "rowsW": 311,
    "sha": "1f9f780c63cdfe33"
   }
  },
  "tape_play1": {
   "budget": 6000,
   "srcSha": "a88649788591cb39",
   "w": 879,
   "k": 1623,
   "kOk": 1623,
   "kBad": 0,
   "kNone": 0,
   "pairDis": 0,
   "unfedWrites": 64,
   "kNonJsr": 0,
   "kTgtBad": 0,
   "bridgeNoL1": 0,
   "kindW": {
    "jsr": 879
   },
   "kindK": {
    "jsr": 1623
   },
   "relW": {
    "jsr:sameRoutine": 7,
    "jsr:toTrampoline": 872
   },
   "relK": {
    "jsr:sameRoutine": 1623
   },
   "retSet": [
    "ret$8067@ph$08065",
    "ret$ed44@ph$1ed42"
   ],
   "kRetSet": [
    "ret$81ed@ph$081eb",
    "ret$823b@ph$08239",
    "ret$8278@ph$08276",
    "ret$83e6@ph$083e4",
    "ret$87fe@ph$087fc",
    "ret$9fc7@ph$09fc5"
   ],
   "sites": {
    "ph$081ce": {
     "n": 724,
     "rout": "slot_decay_tail_81ca",
     "routHead": "ph$081ca",
     "rets": {
      "ret$8067@ph$08065": 724
     },
     "kinds": {
      "jsr": 724
     },
     "rel": {
      "jsr:toTrampoline": 724
     },
     "sh": [
      0,
      0,
      724
     ],
     "chan": [
      724,
      724,
      0
     ],
     "xBad": 712,
     "slots": {
      "0": 169,
      "2": 322,
      "3": 233
     },
     "vals": {
      "0": 692,
      "1": 32
     }
    },
    "ph$08204": {
     "n": 69,
     "rout": "slot_restart_tail_81f2",
     "routHead": "ph$081f2",
     "rets": {
      "ret$8067@ph$08065": 69
     },
     "kinds": {
      "jsr": 69
     },
     "rel": {
      "jsr:toTrampoline": 69
     },
     "sh": [
      0,
      0,
      69
     ],
     "chan": [
      69,
      69,
      0
     ],
     "xBad": 62,
     "slots": {
      "0": 13,
      "2": 26,
      "3": 30
     },
     "vals": {
      "2": 56,
      "4": 13
     }
    },
    "ph$0826e": {
     "n": 10,
     "rout": "slot_timer_preset_825c",
     "routHead": "ph$0825c",
     "rets": {
      "ret$8067@ph$08065": 10
     },
     "kinds": {
      "jsr": 10
     },
     "rel": {
      "jsr:toTrampoline": 10
     },
     "sh": [
      0,
      0,
      10
     ],
     "chan": [
      10,
      10,
      0
     ],
     "xBad": 5,
     "slots": {
      "2": 6,
      "3": 4
     },
     "vals": {
      "5": 10
     }
    },
    "ph$083b9": {
     "n": 1,
     "rout": "slot_init_tail_b_83ad",
     "routHead": "ph$083ad",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "0": 1
     },
     "vals": {
      "4": 1
     }
    },
    "ph$083db": {
     "n": 1,
     "rout": "slot_init_tail_b_83ad",
     "routHead": "ph$083ad",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "0": 1
     },
     "vals": {
      "0": 1
     }
    },
    "ph$08674": {
     "n": 12,
     "rout": "anim6_timer_866b",
     "routHead": "ph$0866b",
     "rets": {
      "ret$8067@ph$08065": 12
     },
     "kinds": {
      "jsr": 12
     },
     "rel": {
      "jsr:toTrampoline": 12
     },
     "sh": [
      0,
      0,
      12
     ],
     "chan": [
      12,
      12,
      0
     ],
     "xBad": 9,
     "slots": {
      "0": 8,
      "2": 4
     },
     "vals": {
      "0": 12
     }
    },
    "ph$086bb": {
     "n": 3,
     "rout": "anim7_timer_86b2",
     "routHead": "ph$086b2",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "0": 2,
      "2": 1
     },
     "vals": {
      "0": 3
     }
    },
    "ph$086e0": {
     "n": 3,
     "rout": "anim8_timer_86d7",
     "routHead": "ph$086d7",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "0": 2,
      "3": 1
     },
     "vals": {
      "0": 3
     }
    },
    "ph$08703": {
     "n": 3,
     "rout": "anim7_relay18_86fa",
     "routHead": "ph$086fa",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "0": 2,
      "3": 1
     },
     "vals": {
      "0": 3
     }
    },
    "ph$08726": {
     "n": 3,
     "rout": "anim8_relay18_871d",
     "routHead": "ph$0871d",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "0": 3
     },
     "vals": {
      "0": 3
     }
    },
    "ph$08749": {
     "n": 6,
     "rout": "anim9_hold_8740",
     "routHead": "ph$08740",
     "rets": {
      "ret$8067@ph$08065": 6
     },
     "kinds": {
      "jsr": 6
     },
     "rel": {
      "jsr:toTrampoline": 6
     },
     "sh": [
      0,
      0,
      6
     ],
     "chan": [
      6,
      6,
      0
     ],
     "xBad": 6,
     "slots": {
      "0": 5,
      "3": 1
     },
     "vals": {
      "0": 6
     }
    },
    "ph$08774": {
     "n": 7,
     "rout": "state26_gate_876b",
     "routHead": "ph$0876b",
     "rets": {
      "ret$8067@ph$08065": 7
     },
     "kinds": {
      "jsr": 7
     },
     "rel": {
      "jsr:toTrampoline": 7
     },
     "sh": [
      0,
      0,
      7
     ],
     "chan": [
      7,
      7,
      0
     ],
     "xBad": 7,
     "slots": {
      "0": 7
     },
     "vals": {
      "0": 7
     }
    },
    "ph$087ce": {
     "n": 4,
     "rout": "pose7scale_a_87bf",
     "routHead": "ph$087bf",
     "rets": {
      "ret$8067@ph$08065": 4
     },
     "kinds": {
      "jsr": 4
     },
     "rel": {
      "jsr:toTrampoline": 4
     },
     "sh": [
      0,
      0,
      4
     ],
     "chan": [
      4,
      4,
      0
     ],
     "xBad": 4,
     "slots": {
      "0": 4
     },
     "vals": {
      "2": 4
     }
    },
    "ph$08812": {
     "n": 3,
     "rout": "pose7scale_b_8803",
     "routHead": "ph$08803",
     "rets": {
      "ret$8067@ph$08065": 3
     },
     "kinds": {
      "jsr": 3
     },
     "rel": {
      "jsr:toTrampoline": 3
     },
     "sh": [
      0,
      0,
      3
     ],
     "chan": [
      3,
      3,
      0
     ],
     "xBad": 3,
     "slots": {
      "0": 3
     },
     "vals": {
      "3": 3
     }
    },
    "ph$08c94": {
     "n": 13,
     "rout": "slot_stream_arm_8c86",
     "routHead": "ph$08c86",
     "rets": {
      "ret$8067@ph$08065": 13
     },
     "kinds": {
      "jsr": 13
     },
     "rel": {
      "jsr:toTrampoline": 13
     },
     "sh": [
      0,
      0,
      13
     ],
     "chan": [
      13,
      13,
      0
     ],
     "xBad": 13,
     "slots": {
      "0": 6,
      "2": 3,
      "3": 4
     },
     "vals": {
      "0": 13
     }
    },
    "ph$08d9d": {
     "n": 5,
     "rout": "state15_init_8d91",
     "routHead": "ph$08d91",
     "rets": {
      "ret$8067@ph$08065": 5
     },
     "kinds": {
      "jsr": 5
     },
     "rel": {
      "jsr:toTrampoline": 5
     },
     "sh": [
      0,
      0,
      5
     ],
     "chan": [
      5,
      5,
      0
     ],
     "xBad": 5,
     "slots": {
      "0": 5
     },
     "vals": {
      "0": 5
     }
    },
    "ph$08e5a": {
     "n": 4,
     "rout": "knockback_state19_8e4c",
     "routHead": "ph$08e4c",
     "rets": {
      "ret$8067@ph$08065": 4
     },
     "kinds": {
      "jsr": 4
     },
     "rel": {
      "jsr:toTrampoline": 4
     },
     "sh": [
      0,
      0,
      4
     ],
     "chan": [
      4,
      4,
      0
     ],
     "xBad": 4,
     "slots": {
      "2": 4
     },
     "vals": {
      "3": 4
     }
    },
    "ph$09250": {
     "n": 1,
     "rout": "state06_watch_9247",
     "routHead": "ph$09247",
     "rets": {
      "ret$8067@ph$08065": 1
     },
     "kinds": {
      "jsr": 1
     },
     "rel": {
      "jsr:toTrampoline": 1
     },
     "sh": [
      0,
      0,
      1
     ],
     "chan": [
      1,
      1,
      0
     ],
     "xBad": 1,
     "slots": {
      "2": 1
     },
     "vals": {
      "0": 1
     }
    },
    "ph$1fd7b": {
     "n": 7,
     "rout": "page4_fill_shift",
     "routHead": "ph$1fd6e",
     "rets": {
      "ret$ed44@ph$1ed42": 7
     },
     "kinds": {
      "jsr": 7
     },
     "rel": {
      "jsr:sameRoutine": 7
     },
     "sh": [
      0,
      0,
      7
     ],
     "chan": [
      7,
      7,
      0
     ],
     "xBad": 7,
     "slots": {
      "0": 1,
      "1": 1,
      "2": 1,
      "3": 1,
      "4": 1,
      "5": 1,
      "6": 1
     },
     "vals": {
      "0": 7
     }
    }
   },
   "kcallers": {
    "ret$81ed@ph$081eb": {
     "n": 724,
     "callerRout": "slot_decay_tail_81ca",
     "routHead": "ph$081ca",
     "jsrPh": "ph$081eb",
     "jsrLog": "$81eb",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 692,
     "dHist": {
      "0": 692,
      "1": 32
     },
     "slots": {
      "0": 169,
      "2": 322,
      "3": 233
     },
     "hdl": {
      "$81ca": 724
     },
     "chanRec": 724,
     "sh": [
      0,
      0,
      724
     ],
     "ks": [
      1,
      1623
     ]
    },
    "ret$823b@ph$08239": {
     "n": 612,
     "callerRout": "slot_restart_tail_81f2",
     "routHead": "ph$081f2",
     "jsrPh": "ph$08239",
     "jsrLog": "$8239",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "2": 490,
      "4": 122
     },
     "slots": {
      "0": 122,
      "2": 201,
      "3": 289
     },
     "hdl": {
      "$81f2": 612
     },
     "chanRec": 612,
     "sh": [
      0,
      0,
      612
     ],
     "ks": [
      4,
      1591
     ]
    },
    "ret$8278@ph$08276": {
     "n": 113,
     "callerRout": "slot_timer_preset_825c",
     "routHead": "ph$0825c",
     "jsrPh": "ph$08276",
     "jsrLog": "$8276",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "5": 113
     },
     "slots": {
      "2": 62,
      "3": 51
     },
     "hdl": {
      "$825c": 113
     },
     "chanRec": 113,
     "sh": [
      0,
      0,
      113
     ],
     "ks": [
      11,
      648
     ]
    },
    "ret$83e6@ph$083e4": {
     "n": 20,
     "callerRout": "slot_init_tail_b_cold_83de",
     "routHead": "ph$083de",
     "jsrPh": "ph$083e4",
     "jsrLog": "$83e4",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 20,
     "dHist": {
      "0": 20
     },
     "slots": {
      "0": 20
     },
     "hdl": {
      "$83ad": 20
     },
     "chanRec": 20,
     "sh": [
      0,
      0,
      20
     ],
     "ks": [
      96,
      125
     ]
    },
    "ret$87fe@ph$087fc": {
     "n": 90,
     "callerRout": "pose7scale_a_87bf",
     "routHead": "ph$087bf",
     "jsrPh": "ph$087fc",
     "jsrLog": "$87fc",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "2": 42,
      "3": 48
     },
     "slots": {
      "0": 90
     },
     "hdl": {
      "$87bf": 42,
      "$8803": 48
     },
     "chanRec": 90,
     "sh": [
      0,
      0,
      90
     ],
     "ks": [
      505,
      1579
     ]
    },
    "ret$9fc7@ph$09fc5": {
     "n": 64,
     "callerRout": "triple_jsr_9fbf",
     "routHead": "ph$09fbf",
     "jsrPh": "ph$09fc5",
     "jsrLog": "$9fc5",
     "kind": "jsr",
     "sub": "sameRoutine",
     "tgtPh": "ph$09e38",
     "d0": 0,
     "dHist": {
      "3": 64
     },
     "slots": {
      "2": 64
     },
     "hdl": {
      "$8e4c": 64
     },
     "chanRec": 64,
     "sh": [
      0,
      0,
      64
     ],
     "ks": [
      681,
      1614
     ]
    }
   },
   "ra1K": {
    "ret$8067": 1623
   },
   "dHistAll": {
    "0": 712,
    "1": 32,
    "2": 532,
    "3": 112,
    "4": 122,
    "5": 113
   },
   "verdictHist": {
    "ok": 1623
   },
   "rosHist": {
    "3": 2502
   },
   "xNeRows": 852,
   "writerCallerHist": {
    "knockback_state19_8e4c→triple_jsr_9fbf": 64,
    "pose7scale_a_87bf→pose7scale_a_87bf": 42,
    "pose7scale_b_8803→pose7scale_a_87bf": 48,
    "slot_decay_tail_81ca→slot_decay_tail_81ca": 724,
    "slot_init_tail_b_83ad→slot_init_tail_b_cold_83de": 20,
    "slot_restart_tail_81f2→slot_restart_tail_81f2": 612,
    "slot_timer_preset_825c→slot_timer_preset_825c": 113
   },
   "shadow": {
    "e": 9,
    "n": 19,
    "q": 2474
   },
   "rpNil": 19,
   "chan": {
    "jsr": 2502,
    "miss": 0,
    "rec": 2502,
    "rosOther": 0,
    "xNe": 852
   },
   "route": {
    "miss": 0,
    "ne": 0,
    "noRoute": 7,
    "ok": 872
   },
   "kRoute": {
    "miss": 0,
    "ne": 132,
    "ok": 1491
   },
   "kRoutePairs": {
    "pose7scale_a_87bf→pose7scale_a_87bf": 42,
    "pose7scale_a_87bf→pose7scale_b_8803": 48,
    "slot_decay_tail_81ca→slot_decay_tail_81ca": 724,
    "slot_init_tail_b_cold_83de→slot_init_tail_b_83ad": 20,
    "slot_restart_tail_81f2→slot_restart_tail_81f2": 612,
    "slot_timer_preset_825c→slot_timer_preset_825c": 113,
    "triple_jsr_9fbf→knockback_state19_8e4c": 64
   },
   "join": {
    "rowsK": 1623,
    "rowsW": 879,
    "sha": "62a10483c772faf0"
   },
   "win": {
    "f0": 3227,
    "w": 869,
    "wsites": 18,
    "k": 1620,
    "preK": 3,
    "kd": {
     "0": 709,
     "1": 32,
     "2": 532,
     "3": 112,
     "4": 122,
     "5": 113
    }
   }
  }
 },
 "union": {
  "kcallSet": [
   "ret$81ed@ph$081eb",
   "ret$823b@ph$08239",
   "ret$8278@ph$08276",
   "ret$83e6@ph$083e4",
   "ret$86ad@ph$086ab",
   "ret$87fe@ph$087fc",
   "ret$89db@ph$089d9",
   "ret$8e0f@ph$08e0d",
   "ret$9fc7@ph$09fc5"
  ],
  "retSet": [
   "ret$8067@ph$08065",
   "ret$ed44@ph$1ed42"
  ],
  "retTotals": {
   "ret$8067@ph$08065": 1491,
   "ret$ed44@ph$1ed42": 21
  },
  "siteSet": [
   "ph$081ce",
   "ph$08204",
   "ph$0826e",
   "ph$0834f",
   "ph$083b9",
   "ph$083db",
   "ph$08674",
   "ph$086bb",
   "ph$086e0",
   "ph$08703",
   "ph$08726",
   "ph$08749",
   "ph$08774",
   "ph$087ce",
   "ph$08812",
   "ph$088ac",
   "ph$0890e",
   "ph$089b5",
   "ph$08c94",
   "ph$08d52",
   "ph$08d9d",
   "ph$08e5a",
   "ph$09250",
   "ph$09336",
   "ph$1fd7b"
  ]
 }
}''')
BANDS = DATA["bands"]; UNION = DATA["union"]; BAND_LIST = DATA["order"]

KERNEL_PH = "ph$09e38"; KERNEL_ROUT = "fixed_point_mul_dispatch"
P97_SCHEMA = "dd2-dist7-channel/v1"
CALIBER_MARK = ["tag43_loadcaller","ra\u22122","只统计第 0 层"]     # rp 口径串必须自证来源
RET_SCAN = "ret$8067@ph$08065"      # 扫描环那条 JSR $80AD（P5b9 已证 caller 唯一）
RET_FILL = "ret$ed44@ph$1ed42"      # 开局整页填充的调用站（main_init_ed0d 体内）
FILL_SITE = "ph$1fd7b"
SITE_KEYS = sorted("ip n rout routHead rets kinds rel shEq shNe shNil chanJsr chanRec chanMiss xBad slots vals".split())
KCALL_KEYS = sorted("key n callerRout routHead jsrPh jsrLog jsrLab kind sub tgtPh tgtLab l1key l1kind l1Rout d0 dHist slots hdl chanRec shEq shNe shNil ksFirst ksLast".split())
ROW_W_KEYS = sorted("t i f cell slot pre post ip rout route sp ra ra1 key kind sub jsrPh jsrLab l1 tgtPh tgtLab cN cX x ros sh".split())
ROW_K_KEYS = sorted("t i ks f kf s theta d dv wI wPost wIp verdict sp ra ra1 key kind sub jsrPh jsrLab l1 tgtPh tgtLab cN cX x ros sh hdl hdlRout hdlI".split())
# 已发表窗（play1 f>=3227）内核 caller 六站。出处 evidence/p5b12_tick_axis_dispatch.md §3：
#   「K 的 caller 全部归属 6 个 JSR 站点：ret$81ed×721、ret$823b×612、ret$8278×113、
#     ret$87fe×90(=H26 42+H27 48)、ret$9fc7×64、ret$83e6×20，合计 1620（无未归属入口）」
WIN_PUB = {"ret$81ed@ph$081eb":721,"ret$823b@ph$08239":612,"ret$8278@ph$08276":113,
           "ret$87fe@ph$087fc":90,"ret$9fc7@ph$09fc5":64,"ret$83e6@ph$083e4":20}
# 领域线（Bacon，P5c44 回执）独立算的「写入≠生效」：写了但从未喂到任何内核入口的笔数
DOMAIN_UNFED = {"tape_fuzz_long":46,"tape_advL4":60,"tape_play1":64}

FAILS=[]
def ok(tag,msg): print("  [OK]   %s %s" % (tag,msg))
def bad(tag,msg): FAILS.append(tag+" "+msg); print("  [FAIL] %s %s" % (tag,msg))
def eq(tag,got,exp,extra=""):
    if got==exp: ok(tag,"=%s %s"%(str(got)[:150],extra))
    else: bad(tag,"期望 %s 实为 %s %s"%(str(exp)[:200],str(got)[:200],extra))
def norm(o):
    return dict(sorted(((str(k),v) for k,v in o.items()),key=lambda x:x[0]))
def hist(xs): return norm(collections.Counter(xs))
def shape(rows):
    """行字段形状：只允许一种形状，返回排序后的键集；多形＝直接返回哨兵让判据红。"""
    sh={tuple(sorted(r.keys())) for r in rows}
    return list(sh.pop()) if len(sh)==1 else ["多形"]

def load(p,want="dd2-dist7-channel/v2"):
    L=[json.loads(x) for x in open(p,encoding="utf-8") if x.strip()]
    if not L or L[0].get("t")!="meta": raise SystemExit("通道件缺 meta："+p)
    if L[0].get("schema")!=want: raise SystemExit("schema 不对（应 %s）：%s"%(want,p))
    ev=[r for r in L[1:] if r.get("t") in ("w","k")]
    if len(ev)!=len(L)-1: raise SystemExit("通道件里有未知行型："+p)
    return L[0],ev

def pub97(band):
    """已入库的 P5b97 通道件（v1）＝X97 那条腿的证人；只读。"""
    f=os.path.join(WS,"evidence","p97_dist7_channel_%s.jsonl"%band)
    if not os.path.isfile(f): raise SystemExit("缺已入库的 P5b97 通道件（X97 没有证人）："+f)
    return f

def site_proj(tab):
    out={}
    for ip,st in tab.items():
        d={k:st[k] for k in ("n","rout","routHead","rets","kinds","rel","xBad","slots","vals")}
        d["sh"]=[st["shEq"],st["shNe"],st["shNil"]]
        d["chan"]=[st["chanJsr"],st["chanRec"],st["chanMiss"]]
        for k in ("rets","slots","vals"): d[k]=norm(d[k])
        out[ip]=d
    return norm(out)

def kcall_proj(tab):
    out={}
    for key,c in tab.items():
        d={k:c[k] for k in ("n","callerRout","routHead","jsrPh","jsrLog","kind","sub","tgtPh","d0","dHist","slots","hdl","chanRec")}
        d["sh"]=[c["shEq"],c["shNe"],c["shNil"]]
        d["ks"]=[c["ksFirst"],c["ksLast"]]
        for k in ("dHist","slots","hdl"): d[k]=norm(d[k])
        out[key]=d
    return norm(out)

def check_band(band,meta,ev):
    C=BANDS[band]
    W=[r for r in ev if r["t"]=="w"]; K=[r for r in ev if r["t"]=="k"]
    rp=meta["rp"]; ST=meta["sites"]; KC=meta["kcallers"]
    print("== 带 %s（预算 %d）=="%(band,meta["budget"]))
    # ── L0 结构／口径 ─────────────────────────────────────────────────────────
    eq("L0.srcSchema",meta["srcSchema"],"dd2-dist7-stream/v2","源流 schema")
    eq("L0.kernel",(meta["kernel"]["ph"],meta["kernel"]["rout"]),(KERNEL_PH,KERNEL_ROUT),"内核站与例程名")
    eq("L0.caliber",[m in meta["rpCaliber"] for m in CALIBER_MARK],[True]*len(CALIBER_MARK),
       "rp 口径串自证来源（P5b68／JSR 址＝ra−2／只统计第 0 层）")
    eq("L0.srcSha",meta["srcSha256"][:16],C["srcSha"],"源流 sha 前缀（换带＝换读数）")
    eq("L0.budget",meta["budget"],C["budget"],"帧预算")
    eq("L0.rowKeysW",shape(W),ROW_W_KEYS,"写行只有一种字段形状，且键集＝常量（加字段要连着改判据）")
    eq("L0.rowKeysK",shape(K),ROW_K_KEYS,"内核行只有一种字段形状，且键集＝常量")
    for k in ("w","k","kOk","kBad","kNone","pairDis","unfedWrites","kNonJsr","kTgtBad","bridgeNoL1"):
        eq("L0.cnt."+k,meta["counts"][k],C[k],"meta.counts."+k)
    eq("L0.wRows",[len(W),len(K)],[C["w"],C["k"]],"件内写行／内核行数⇄常量")
    ids=[r["i"] for r in ev]
    eq("L0.iMonotone",len([1 for a,b in zip(ids,ids[1:]) if b<=a]),0,"事件序号不递增的对数")
    eq("L0.ksOrdinal",[r["ks"] for r in K],list(range(1,len(K)+1)),"内核序号连续 1..K（v2 保留 ks＝领域线可直接 join）")
    eq("L0.cellSlot",len([r for r in W if int(r["cell"][1:],16)!=0x0316+r["slot"]]),0,"落点不等于 $0316+槽号")
    eq("L0.slotRange",len([r for r in W if not(0<=r["slot"]<7)]),0,"写手落点槽号越界")
    eq("L0.kSlotRange",len([r for r in K if not(0<=r["s"]<7)]),0,"内核目标槽越界")
    eq("L0.ipShape",len([r for r in W if not(isinstance(r["ip"],str) and r["ip"].startswith("ph$") and len(r["ip"])==8)]),0,"写指令起始址形状不合 ph$xxxxx")
    eq("L0.kindW",hist(r["kind"] for r in W),norm(C["kindW"]),"写行 rp 档位直方（jsr／bridge／noFrame）")
    eq("L0.kindK",hist(r["kind"] for r in K),norm(C["kindK"]),"内核行 rp 档位直方")
    eq("L0.relW",hist(r["kind"]+":"+str(r["sub"]) for r in W),norm(C["relW"]),"写行 JSR⇄写手例程关系档")
    eq("L0.relK",hist(r["kind"]+":"+str(r["sub"]) for r in K),norm(C["relK"]),"内核行 JSR⇄调用方例程关系档")
    eq("L0.kTgtAll",len([r for r in K if r["tgtPh"]!=KERNEL_PH]),0,"内核行 JSR 目标不是 "+KERNEL_PH)
    eq("L0.kTgtLab",len([r for r in K if r["tgtLab"]!=KERNEL_ROUT]),0,"内核行目标例程名不是 "+KERNEL_ROUT)
    eq("L0.l1Null",len([r for r in ev if r["l1"]]),0,"第 1 层帧读数非空条数（带内无桥帧＝登记）")
    eq("L0.keyFormula",len([r for r in ev if r["kind"]=="jsr" and r["key"]!="%s@%s"%(r["ra"],r["jsrPh"])]),0,
       "件内 ret 站键⇄行内 ra@jsrPh 同形（键不是现拼出来的：改任一侧必红）")
    eq("L0.missTab",norm(rp["missTab"]),{},"rp 反解失败登记表（空＝每笔都取到帧）")
    # ── L1 写站表：例程头／ret 站 ─────────────────────────────────────────────
    eq("L1.siteKeys",sorted({k for v in ST.values() for k in v}),SITE_KEYS,"站表字段键集")
    eq("L1.siteTab",site_proj(ST),norm(C["sites"]),"写手站表（笔数／例程／例程头／ret 站／档位／影子／通道③／取值／落点槽）")
    eq("L1.siteSum",sum(s["n"] for s in ST.values()),C["w"],"Σ各站笔数＝总写数（不靠恒零）")
    eq("L1.siteFromRows",hist(r["ip"] for r in W),norm({ip:st["n"] for ip,st in ST.items()}),"站表笔数⇄行内现算直方")
    eq("L1.retsOne",sorted({len(s["rets"]) for s in ST.values()}),[1],"每条站恰好一条 ret 站（谁调用我：带内唯一）")
    eq("L1.retsSum",sorted({ip for ip,s in ST.items() if sum(s["rets"].values())!=s["n"]}),[],"有站的 Σret 不等于该站笔数")
    eq("L1.retSetBand",sorted({k for s in ST.values() for k in s["rets"]}),C["retSet"],"本带 ret 站集合")
    gp={ip for ip in ST if ip!=FILL_SITE}
    eq("L1.retStation",[sorted({list(ST[ip]["rets"])[0] for ip in gp}),list(ST[FILL_SITE]["rets"])[0]],
       [[RET_SCAN],RET_FILL],"玩法站 ret 站全同一条（扫描环 JSR $80AD）；填充站单列")
    eq("L1.routHeadLE",sorted({ip for ip,s in ST.items() if int(s["routHead"][3:],16)>int(ip[3:],16)}),[],"例程头数值大于站址（归属自相矛盾）")
    eq("L1.rowsKey",len([r for r in W if r["key"] not in ST[r["ip"]]["rets"]]),0,"行内 ret 站不在所属站的 ret 集里")
    eq("L1.rowsRout",len([r for r in W if r["rout"]!=ST[r["ip"]]["rout"]]),0,"行内例程名与站表分家")
    eq("L1.fillWrites",[ST[FILL_SITE]["n"],sorted(ST[FILL_SITE]["slots"]),norm(ST[FILL_SITE]["vals"])],
       [7,["0","1","2","3","4","5","6"],{"0":7}],"填充站 7 笔覆盖七槽且全写 0")
    # ── L2 内核 caller 表 ─────────────────────────────────────────────────────
    eq("L2.kcallKeys",sorted({k for v in KC.values() for k in v}),KCALL_KEYS,"caller 表字段键集")
    eq("L2.kcallTab",kcall_proj(KC),norm(C["kcallers"]),"内核 caller 表（ret 站／调用方例程／JSR 址／槽／d 直方／handler／通道③）")
    eq("L2.kcallSum",sum(c["n"] for c in KC.values()),C["k"],"Σ各 caller 笔数＝内核入口数（无未归属入口）")
    eq("L2.kcallFromRows",hist(r["key"] for r in K),norm({k:c["n"] for k,c in KC.items()}),"caller 表笔数⇄行内现算直方")
    eq("L2.kcallSet",sorted(KC),C["kRetSet"],"本带内核 caller 站集合")
    eq("L2.kcallTgt",sorted({k for k,c in KC.items() if c["tgtPh"]!=KERNEL_PH or c["sub"]!="sameRoutine"}),[],"caller 的 JSR 目标或关系档不合一")
    eq("L2.jsrMap",sorted({("ph$0"+c["jsrLog"][1:])!=c["jsrPh"] for c in KC.values()}),[False],"jsrPh 与 jsrLog 同数字＝落在 $8000-$9FFF 直映射窗")
    eq("L2.jsrLabEqCaller",len([c for c in KC.values() if c["jsrLab"]!=c["callerRout"]]),0,"JSR 址所在例程名⇄caller 例程名分家")
    eq("L2.ra1Uniform",hist(r["ra1"] for r in K),norm(C["ra1K"]),"内核行第 1 层返回址直方（第 1 层全是扫描环）")
    eq("L2.dHistRows",hist(str(r["d"]) for r in K),norm(C["dHistAll"]),"内核 d 直方⇄行现算")
    eq("L2.d0Sum",[sum(c["d0"] for c in KC.values()),sum(c["d0"] for c in KC.values())],
       [C["dHistAll"]["0"]]*2,"Σ各 caller 的 d=0＝内核 d 直方的 0 档（早退那几笔也在 caller 账里）")
    eq("L2.kcallHdl",sorted({k for k,c in KC.items() if sum(c["hdl"].values())!=c["n"]}),[],"有 caller 的 Σhandler 不等于其笔数")
    eq("L2.hdlFromRows",norm({k:hist(r["hdl"] for r in K if r["key"]==k) for k in KC}),
       norm({k:norm(c["hdl"]) for k,c in KC.items()}),"每个 caller 的 handler 直方⇄行现算")
    eq("L2.ksSpan",len([k for k,c in KC.items() if not(c["ksFirst"]<=c["ksLast"])]),0,"caller 的内核序号首末档倒挂")
    eq("L2.ksFromRows",norm({k:[min(r["ks"] for r in K if r["key"]==k),max(r["ks"] for r in K if r["key"]==k)] for k in KC}),
       norm({k:[c["ksFirst"],c["ksLast"]] for k,c in KC.items()}),"每个 caller 的内核序号首末档⇄行现算")
    if band=="tape_play1":
        f0=C["win"]["f0"]; Ww=[r for r in W if r["f"]>=f0]; Kw=[r for r in K if r["f"]>=f0]
        eq("L2.win.rows",[len(Ww),len(Kw),len(K)-len(Kw)],[C["win"]["w"],C["win"]["k"],C["win"]["preK"]],
           "已发表窗 f>=%d 的写／内核／窗前"%f0)
        eq("L2.win.sites",len({r["ip"] for r in Ww}),C["win"]["wsites"],"窗内写手站数")
        eq("L2.win.pub",hist(r["key"] for r in Kw),norm(WIN_PUB),"窗内内核 caller 六站⇄已发表 P5b12 §3")
        eq("L2.win.pubSum",sum(WIN_PUB.values()),C["win"]["k"],"已发表六站合计＝窗内内核数（P5b12 恒等式 =1620）")
        eq("L2.win.kd",hist(str(r["d"]) for r in Kw),norm(C["win"]["kd"]),"窗内内核 d 直方（K0=709 与 P5b12 同）")
    # ── L3 三条独立通道互证 ───────────────────────────────────────────────────
    ch=rp["chan"]
    eq("L3.chan",[ch["rec"],ch["jsr"],ch["miss"],ch["rosOther"]],
       [C["chan"]["rec"],C["chan"]["jsr"],C["chan"]["miss"],C["chan"]["rosOther"]],
       "通道③：JSR 名册记账⇄rp 落字段（rec＝jsr＝行数／miss＝0／名册外返回址＝0）")
    eq("L3.chanRows",ch["rec"],len(ev),"通道③ 记账数＝件内总行数（每条事件都有名册回指）")
    eq("L3.route",norm(rp["route"]),norm(C["route"]),"写行环境派发互证（ok／ne／miss／填充除名）")
    eq("L3.routeSum",sum(rp["route"][k] for k in ("ok","ne","miss","noRoute")),C["w"],"写行互证合计＝写数")
    eq("L3.routeNoRoute",[rp["route"]["noRoute"],rp["route"]["ne"]+rp["route"]["miss"]],
       [ST[FILL_SITE]["n"],0],"填充之外无 noRoute，且写行互证零反证")
    eq("L3.kRoute",norm(rp["kRoute"]),norm(C["kRoute"]),"内核行环境派发互证（handler 例程⇄JSR 所在例程）")
    eq("L3.kRouteSum",sum(rp["kRoute"][k] for k in ("ok","ne","miss")),C["k"],"内核互证合计＝内核数")
    eq("L3.kRoutePairs",norm(rp["kRoutePairs"]),norm(C["kRoutePairs"]),"派发对子直方（哪个 handler 经哪条尾走进内核）")
    eq("L3.pairsSum",[sum(rp["kRoutePairs"].values()),
        sum(v for k,v in rp["kRoutePairs"].items() if k.split("\u2192")[0]!=k.split("\u2192")[-1])],
       [C["k"],rp["kRoute"]["ne"]],"Σ对子＝内核数；Σ非自对＝ne（对子完全解释 ne）")
    eq("L3.shadow",norm(rp["shadow"]),norm(C["shadow"]),"通道④ 影子栈三档计数")
    eq("L3.shadowRows",hist(r["sh"] for r in ev),
       norm({"q":C["shadow"]["q"],"e":C["shadow"]["e"],"n":C["shadow"]["n"]}),"影子三档⇄行现算（q 顶址相符／e 顶址不符／n 空栈）")
    eq("L3.shadowSum",sum(rp["shadow"].values()),len(ev),"影子三档合计＝件内总行数")
    eq("L3.rpNil",[rp["rpNil"],sum(1 for r in ev if r["sh"]=="n"),rp["shadow"]["n"]],[C["rpNil"]]*3,"影子空栈条数三处口径相等")
    eq("L3.xNe",[ch["xNe"],len([r for r in ev if r["cX"]>=0 and r["cX"]!=r["x"]]),len([r for r in ev if r["cX"]<0])],
       [C["chan"]["xNe"],C["xNeRows"],0],"X 差异只登记：件内数⇄行现算数（cX<0＝名册无记录＝0 条）")
    eq("L3.ros",hist(r["ros"] for r in ev),norm(C["rosHist"]),"名册档位直方（0 无此站／1 在册钩不上／2 可钩未跑／3 已跑）")
    # ── L4 判据侧独立复算 ─────────────────────────────────────────────────────
    lastW=[[] for _ in range(7)]; mism=0; none_c=0
    for r in sorted(ev,key=lambda r:r["i"]):
        if r["t"]=="w": lastW[r["slot"]].append(r)
        else:
            lo=lastW[r["s"]]
            if not lo: none_c+=1; continue
            g=lo[-1]
            if (g["post"],g["i"],g["ip"])!=(r["wPost"],r["wI"],r["wIp"]) or r["verdict"]!="ok" or g["post"]!=r["d"]: mism+=1
    eq("L4.pairRecompute",[mism,none_c],[0,0],"同一条事件序号上「该槽最后一笔写」⇄行内 wI/wPost/wIp／d 全对")
    eq("L4.pairVerdict",hist(r["verdict"] for r in K),norm(C["verdictHist"]),"配对结论直方⇄常量")
    eq("L4.unfed",[len(W)-len({r["wI"] for r in K}),meta["counts"]["unfedWrites"],DOMAIN_UNFED[band]],
       [C["unfedWrites"]]*3,"写入≠生效（写了但从未喂到任何内核入口）：件内行现算⇄件内登记⇄领域线独立读数")
    eq("L4.callerVsHandler",hist((r["jsrLab"] or "?")+"\u2192"+(r["hdlRout"] or "?") for r in K),
       norm(C["kRoutePairs"]),"行现算「JSR 所在例程→handler 例程」对子⇄互证对子直方（口径同裁剪器：caller→handler）")
    eq("L4.writerVsCaller",hist(ST[r["wIp"]]["rout"]+"\u2192"+r["jsrLab"] for r in K),
       norm(C["writerCallerHist"]),"最后写手例程→内核 caller 例程 对子直方（参数来源⇄调用方）")
    eq("L4.hdlRows",len([r for r in K if not r["hdlRout"]]),0,"内核行缺 handler 例程名")
    return (W,K)

def check_x97(band,meta,W,K):
    C=BANDS[band]; f=pub97(band); raw=open(f,"rb").read()
    got=hashlib.sha256(raw).hexdigest(); j=meta["join"]
    print("== 跨批证人 X97（已入库 P5b97 通道件 v1；带 %s）=="%band)
    eq("X97.joinFile",j["file"],os.path.basename(f),"证人件文件名")
    eq("X97.joinSha",got[:16],C["join"]["sha"],"证人件 sha256 前缀（判据现算⇄件内登记⇄常量）")
    eq("X97.joinRows",[j["rowsW"],j["rowsK"],C["join"]["rowsW"],C["join"]["rowsK"]],
       [C["join"]["rowsW"],C["join"]["rowsK"],C["w"],C["k"]],"证人件行数登记⇄件内登记⇄常量（v1 与 v2 同源）")
    P=[json.loads(x) for x in raw.decode("utf-8").splitlines() if x.strip()]
    if P[0].get("schema")!=P97_SCHEMA: raise SystemExit("证人件 schema 不是 "+P97_SCHEMA)
    PW=[r for r in P[1:] if r["t"]=="w"]; PK=[r for r in P[1:] if r["t"]=="k"]
    eq("X97.rows",[len(PW),len(PK)],[len(W),len(K)],"v1⇄v2 写行／内核行条数")
    keysW=("i","f","cell","slot","pre","post","ip","rout")
    eq("X97.wSeq",[ [tuple(r[k] for k in keysW) for r in W] == [tuple(r[k] for k in keysW) for r in PW],
       [len(PW),len(PK)]],[True,[len(W),len(K)]],"v2 写行在 v1 公共字段 %s 上逐位相等"%("".join(keysW)))
    keysK=("i","ks","f","kf","s","theta","d","dv","wI","wPost","wIp","verdict")
    cellK=lambda r:tuple((tuple(r[k]) if isinstance(r[k],list) else r[k]) for k in keysK)
    eq("X97.kSeq",[ [cellK(r) for r in K] == [cellK(r) for r in PK],[len(K),len(PK)] ],
       [True,[len(K),len(PK)]],"v2 内核行在 v1 公共字段 %s 上逐位相等（dv 是七元向量，逐项比）"%("".join(keysK)))
    eq("X97.rpAdded",len([r for r in K if r.get("key") and r.get("jsrPh")]),len(K),
       "rp 字段落在每一条内核行（含 d=0 早退那 %d 笔）"%C["dHistAll"]["0"])

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--dir",required=True); ap.add_argument("--pass",dest="pass_",default="A")
    ap.add_argument("--nox97",action="store_true")
    a=ap.parse_args()
    store={}
    for band in BAND_LIST:
        p=os.path.join(a.dir,"%s_dist7_rp_channel_%s.jsonl"%(a.pass_,band))
        if not os.path.isfile(p): raise SystemExit("缺通道件："+p)
        meta,ev=load(p)
        W,K=check_band(band,meta,ev); store[band]=(meta,W,K)
        if not a.nox97: check_x97(band,meta,W,K)
    if a.nox97: bad("X97.ran","--nox97＝跨批证人这条腿没跑")
    # ── C 跨带登记（只登记读数，不外推）─────────────────────────────────────
    rets=set(); kcalls=set(); sites=set()
    for b in BAND_LIST:
        meta,W,K=store[b]
        rets|={k for s in meta["sites"].values() for k in s["rets"]}
        kcalls|=set(meta["kcallers"]); sites|={r["ip"] for r in W}
    eq("C.retUnion",sorted(rets),[RET_SCAN,RET_FILL],"三带写手 ret 站并集（玩法一条＋填充一条，恰两条）")
    eq("C.retTotals",[UNION["retTotals"][RET_SCAN],UNION["retTotals"][RET_FILL]],[1491,21],"两条 ret 站三带笔数合计（玩法 1491＋填充 21）")
    eq("C.kcallUnion",sorted(kcalls),sorted(UNION["kcallSet"]),"三带内核 caller 站并集")
    eq("C.kcallUnionN",[len(kcalls),len(kcalls & set(WIN_PUB))],[len(UNION["kcallSet"]),len(WIN_PUB)],"caller 并集条数＋已发表六站全在其中")
    eq("C.fillEveryBand",[sum(1 for r in store[b][1] if r["ip"]==FILL_SITE) for b in BAND_LIST],[7,7,7],"每带都恰一条整页填充站（7 笔）")
    eq("C.frameChain",[len([r for r in store[b][2] if r["ra1"]=="ret$8067"]) for b in BAND_LIST],
       [BANDS[b]["k"] for b in BAND_LIST],"三带每条内核入口的第 1 层都是扫描环（扫描环→handler→内核）")
    pub_sites=set()
    for b in BAND_LIST:
        P=[json.loads(x) for x in open(pub97(b),encoding="utf-8") if x.strip()]
        pub_sites|=set(P[0]["sites"])|set(P[0]["fills"])
    eq("C.siteUnionVsP97",[sorted(sites),len(sites)],[sorted(pub_sites),len(pub_sites)],"三带写手站并集⇄已入库 P5b97 站并集（加 rp 不改站集）")
    print("总计 FAIL=%d"%len(FAILS))
    for f in FAILS[:12]: print("   ",f)
    return 1 if FAILS else 0
sys.exit(main())
