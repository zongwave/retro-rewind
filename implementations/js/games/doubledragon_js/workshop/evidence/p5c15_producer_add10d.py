#!/usr/bin/env python3
"""add10d：勘正 add10 生产者 docstring 里的一条**假源码说法**（只动注释，不动代码）。

add10 docstring 原写："$0800 读在参照机里还会顺带 _syncPpu(addr)（memory.js:86）"。
本轮按源码逐行核 memory.js：
    67  if(addr<0x2000){ value=this.dataBus=this.mem[addr&0x7ff]; }   ← 镜像分支，**在这里就返回**
    86      if(addr<0x8000&&(addr<0x4000||addr>=0x4020||addr===0x4017)) this._syncPpu(addr);
                                                          ↑ 这句在 else 分支里，addr≥$2000 才走得到
⇒ $0800/$0a00 的读**不触发** _syncPpu。那句话是我没核源码就顺着"io 读会打 PPU"的印象写的，
   而且它本来会被抄进 G13 的注记与提交说明——所以先在这里留下"错过是什么"。
这条改动的价值不在结论，在边界：本通道不建模 PPU/APU 时序，这一点镜像点与其它 RAM 读列
完全一样，不是镜像点新引入的盲区；真正常见的边界是 $4000（_dispatchLoad→_regLoad 读 PPU
数据寄存器），那条留在观察域并写进 G13(c)。

纪律：只改 Python docstring，产出的 JS 字节必须不变——本件跑完会重跑 add10 并断言工具
哈希仍是 bba42355…，"注释改了、产物没变"这件事由哈希证明而不是由我说。
"""
import hashlib, pathlib, subprocess, sys
P = pathlib.Path("evidence/p5c15_producer_add10.py")
OLD = ("另注：$0800 读在参照机里还会顺带 _syncPpu(addr)（memory.js:86）。本通道的 82 列不含\n"
       "任何 PPU 状态 ⇒ 这个副作用在本通道不可见，属边界外，写清楚而不是装作没有。\n")
NEW = ("另注（★add10d 勘正）：我第一版在这里写\"$0800 读还会顺带 _syncPpu（memory.js:86）\"，\n"
       "是**错的**：memory.js:67 的镜像分支排在 else 之前，addr<$2000 的读根本走不到 :86 那句\n"
       "_syncPpu。本通道不建模 PPU/APU 时序，这一点对镜像点和其它 RAM 读列一视同仁，不是\n"
       "镜像带新引入的盲区；真正的 PPU 边界是 $4000（_dispatchLoad→_regLoad 读数据寄存器），\n"
       "那点仍留观察域，依据写在 G13 的 (c) 与注记里。\n")
raw = P.read_bytes(); before = hashlib.sha256(raw).hexdigest(); src = raw.decode("utf8")
if src.count(OLD) != 1:
    print("PASS1 FAIL：锚点命中 %d 次" % src.count(OLD)); sys.exit(1)
out = src.replace(OLD, NEW).encode("utf8"); after = hashlib.sha256(out).hexdigest()
assert after != before
P.write_bytes(out)
print("add10.py sha256 改前", before)
print("add10.py sha256 改后", after)
# add10 不是幂等的（锚点是"改前形状"），所以重放必须从**入库态**开始：先把工具还原到
# HEAD，再跑 add10，才谈得上"同一件产物跑两次给同一份字节"。
subprocess.run(["git", "checkout", "HEAD", "--", "tools/arithgrid.js"], check=True)
r = subprocess.run([sys.executable, "evidence/p5c15_producer_add10.py"], capture_output=True, text=True)
print(r.stdout.strip()[-300:]); 
if r.returncode: print(r.stderr[-1500:]); sys.exit(2)
tool = hashlib.sha256(pathlib.Path("tools/arithgrid.js").read_bytes()).hexdigest()
print("重跑 add10 后 tools/arithgrid.js =", tool)
assert tool == "bba4235504ae6f2929c82a27809c8d0b90efee14254787abe6e7f0893161dad0", "docstring 改动不该改变产出字节"
print("断言 PASS：注释勘正对产出字节零影响（工具哈希仍 bba42355…）")
