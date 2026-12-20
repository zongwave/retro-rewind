#!/usr/bin/env python3
"""P5b148 装回去（reinstatement）：把本批修好的两条判据退回修前形状，落在一份副本上。
存在理由＝"修完就绿"本身不证明修前有问题；电池要求这三个副本复现修前的读数。
kind：
  p147_c3_stringify  canon(...) → JSON.stringify(...)（键序重新进断言）
  p147_c4_skipempty  恢复"钉值集为空即放行"的 STA 分支
  p146_shallow_sk    恢复浅排序 sk()（只排顶层键）
  p144_c7_stringify  P5b149：恢复 C7 d0exit 的 JSON.stringify 直出比＋空钉放行（无钉值集不报）
  p144_c8_silentskip P5b150：恢复 class-b 带缺 --cross 时 C8 整段静默不跑（缺参报红的牙退回）
模式不落地＝报错退出（不是静默跳过）。"""
import sys, io

PAT = {
 "p147_c3_stringify": [(
   "{ const pk=canon(tail.pinfail||{}), pe=canon(E.pinfail||{});",
   "{ const pk=JSON.stringify(tail.pinfail||{}), pe=JSON.stringify(E.pinfail||{});")],
 "p147_c4_skipempty": [(
   """if(!allow.length){bad++;fail(`C4 ${l.ph} STA 无钉值集（空钉不放行＝P5b148 补的牙）`);}
      else if(!allow.includes(l.post)){""",
   """if(false){bad++;fail("disabled");}
      else if(allow.length&&!allow.includes(l.post)){""")],
 "p144_c8_silentskip": [(
   '''if(E.class==="b"&&E.cross&&!CROSS)fail("C8 交叉牙未执行：带 "+BAND+" 声明 E.cross="+E.cross+" 但缺 --cross（缺参不放行＝P5b150 补的牙）");
else if(E.class==="b"&&CROSS&&E.cross){''',
   """if(E.class==="b"&&CROSS&&E.cross){""")],
 "p144_c7_stringify": [(
   """ const pin=canon(E.d0exit||[]), got=canon(d0.map(l=>({f:l.f,fev:l.fev,a:l.a,e0:l.e0,e1:l.e1,fdd:l.fdd,cmd:l.cmd})));
 if(!(E.d0exit&&E.d0exit.length)) fail("C7 d0exit 无钉值集（空钉不放行＝P5b149 补的牙）");
 else got===pin?ok("C7 d0exit 逐字段全等 n="+d0.length+"（键序不参与断言）"):fail("C7 d0exit "+got+"≠"+pin);""",
   """ const pin=JSON.stringify(E.d0exit), got=JSON.stringify(d0.map(l=>({f:l.f,fev:l.fev,a:l.a,e0:l.e0,e1:l.e1,fdd:l.fdd,cmd:l.cmd})));
 got===pin?ok("C7 d0exit 逐字段全等 n="+d0.length):fail("C7 d0exit "+got+"≠"+pin);""")],
 "p146_shallow_sk": [(
   """const sk=(v)=>Array.isArray(v)?("["+v.map(sk).join(",")+"]")
  :(v&&typeof v==="object")?("{"+Object.keys(v).sort().map(k=>JSON.stringify(k)+":"+sk(v[k])).join(",")+"}")
  :JSON.stringify(v);""",
   """const sk=(o)=>JSON.stringify(Object.fromEntries(Object.entries(o).sort((a,b)=>a[0]<b[0]?-1:1)));""")],
}

kind, src, dst = sys.argv[1], sys.argv[2], sys.argv[3]
if kind not in PAT:
    sys.stderr.write("未知 kind %s\n" % kind); sys.exit(2)
s = io.open(src, encoding="utf-8").read()
for old, new in PAT[kind]:
    if s.count(old) != 1:
        sys.stderr.write("模式在 %s 里出现 %d 次（须恰好 1 次）＝修前形状对不上，先勘本件\n" % (kind, s.count(old)))
        sys.exit(2)
    s = s.replace(old, new)
io.open(dst, "w", encoding="utf-8").write(s)
