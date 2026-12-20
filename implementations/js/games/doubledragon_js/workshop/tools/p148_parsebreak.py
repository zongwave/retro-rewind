#!/usr/bin/env python3
"""P5b148 解析失败盲（parse-failure blindness）突变注入器。

与 p14x_bat_mut 的分工：那批改**值**（值改错了判据要红）；本批只改**取到值的那条路径的形状**，
尽量让被比较的数值本身不变。判据若在形状坏掉后仍答"全绿"，它那条牙就只在"解析成功"时成立。

用法：
  p148_parsebreak.py <kind> <in.jsonl> <out.jsonl>        # run 件
  p148_parsebreak.py <kind> <in.json>  <out.json>  <band> <pinkey>   # expect 件（钉侧）

kind：
  base          逐行 parse+dump 归一（绿控：形状不动，只重排空白）
  upper_hex     十六进制字符串值改成大写（正则/^[0-9a-f]+$/ 一类的"筛掉整行"由此触发）
  hex_suffix    第一处十六进制字符串值尾部粘一个非十六进制字符（parseInt(x,16) 会静默吃掉前缀）
  num_to_str    数值字段改成同数字面串的字符串（=== 与算术两条路各自的行为都在这格看）
  tail_drop     删掉 t=="tail" 行（判据拿 undefined 参与比较＝"崩"还是"绿"）
  pin_empty     expect 侧：把该带那一项钉字典换成 {}（空钉让 if(pin.length) 型判据整体跳过）
  exp_canon     expect 侧：整件递归按键名排序重排（语义不变的归一；红了＝键插入顺序被算进断言＝FRAGILE）
"""
import json, sys, re

HEXKEYS = {"ph", "ret", "prev", "site", "addr", "addrHex", "wPh", "phHex"}
NUMKEYS = {"pre", "post", "v", "ec", "e9", "cmd", "fc", "fd", "ff", "a", "pulled", "n", "spx"}
HEXRE = re.compile(r"^[0-9a-f]+$")


def walk(o, fn, state):
    if isinstance(o, dict):
        for k, val in list(o.items()):
            fn(k, val, o, state)
            if isinstance(val, (dict, list)):
                walk(val, fn, state)
    elif isinstance(o, list):
        for it in o:
            if isinstance(it, (dict, list)):
                walk(it, fn, state)


def f_upper(k, val, holder, st):
    if isinstance(val, str) and k in HEXKEYS and HEXRE.match(val):
        holder[k] = val.upper()


def f_suffix(k, val, holder, st):
    if not st["hit"] and isinstance(val, str) and k in HEXKEYS and HEXRE.match(val):
        holder[k] = val + "~"
        st["hit"] = True


def f_numstr(k, val, holder, st):
    if isinstance(val, int) and not isinstance(val, bool) and k in NUMKEYS:
        holder[k] = str(val)


def main():
    kind, src, dst = sys.argv[1], sys.argv[2], sys.argv[3]
    if kind == "exp_canon":
        json.dump(json.load(open(src)), open(dst, "w"), ensure_ascii=False, sort_keys=True)
        return
    if kind == "pin_empty":
        band, pinkey = sys.argv[4], sys.argv[5]
        e = json.load(open(src))
        b = e["bands"][band]
        if pinkey not in b:
            sys.stderr.write("expect 无钉键 %s\n" % pinkey)
            sys.exit(2)
        b[pinkey] = {}
        json.dump(e, open(dst, "w"), ensure_ascii=False)
        return
    lines = [l for l in open(src).read().strip().split("\n") if l.strip()]
    rows = [json.loads(l) for l in lines]
    if kind == "tail_drop":
        kept = [r for r in rows if r.get("t") != "tail"]
        if len(kept) == len(rows):
            sys.stderr.write("无 tail 行可删\n")
            sys.exit(2)
        rows = kept
    elif kind == "base":
        pass
    else:
        fn = {"upper_hex": f_upper, "hex_suffix": f_suffix, "num_to_str": f_numstr}[kind]
        for r in rows:
            walk(r, fn, {"hit": False})
    with open(dst, "w") as f:
        for r in rows:
            f.write(json.dumps(r, ensure_ascii=False, sort_keys=True) + "\n")


main()
