#!/usr/bin/env python3
"""P5b151 静态面突变器：对 p5b147_w4a5_static.json 的 aliasCandidates 做形状突变，喂 C0b 腿。
kind：relabel（首行 form 改 abs,X＝字节对拍该红）；bogus_line（塞一行旧假 LDA 站标成 STA abs,Y）；
     drop_control（删正对照 ph$3f9dd）；benign（行序重排，语义不变，须绿）。
只改 aliasCandidates；sites/tail 面一字不动。"""
import sys, json, io
kind, src, dst = sys.argv[1], sys.argv[2], sys.argv[3]
J = json.load(io.open(src, encoding='utf-8'))
al = J["aliasCandidates"]
if kind == "relabel":
    al[0]["form"] = "abs,X"
elif kind == "bogus_line":
    al.append({"ph": 0x0aaec, "phHex": "ph$0aaec", "bank": 2, "log": 0x0aaec, "logHex": "$aaec",
               "mn": "STA", "form": "abs,Y", "base": "$0486", "reach": "1f", "inRange": True,
               "align": {"seedPh": 0x0aaec, "seedLog": "$aaec", "steps": 0, "pick": "near"}})
elif kind == "drop_control":
    J["aliasCandidates"] = [a for a in al if a["ph"] != 0x3f9dd]
elif kind == "benign":
    J["aliasCandidates"] = list(reversed(al))
else:
    sys.stderr.write("未知 kind %s\n" % kind); sys.exit(2)
json.dump(J, io.open(dst, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
