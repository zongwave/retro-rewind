#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b81 靶帧选取（确定性，读基线 b0.jsonl 就能重算）：
规则＝只在**基线里天然走低槽段且返回 C=0（出口 E20C＝本趟真置过位）**的括号里取靶，
因为这些趟是"翻位后果最大"的样本：不翻位 ⇒ C=0 ⇒ 调用点落穿深处理链；
翻位 ⇒ C=1 ⇒ 调用点 bcs 换下一个对象槽。取第 1/5/25/125 个（不足就跳过），输出帧号表。
用法：python3 evidence/p81_targets.py <RUN>/b0.jsonl"""
import json,sys
p=sys.argv[1]
brf={}; order=[]
with open(p,encoding="utf-8") as f:
    for ln in f:
        ln=ln.strip()
        if not ln: continue
        e=json.loads(ln)
        t=e.get("t")
        if t=="br" and e.get("id")=="B155": brf[e["s"]]=e["f"]   # ★干预钩按 B155 执行时的帧判定，不是 ent.f
        elif t=="exit" and e["id"]=="E20C" and e["s"] in brf: order.append(e["s"])
PICK=[0,4,24,124]
fr=[]
for i in PICK:
    if i<len(order): fr.append(brf[order[i]])
print(",".join(str(x) for x in sorted(set(fr))))
sys.stderr.write("候选（E20C 出口）括号共 %d 个；取位 %s ⇒ 帧 %s\n"%(len(order),PICK,sorted(set(fr))))
