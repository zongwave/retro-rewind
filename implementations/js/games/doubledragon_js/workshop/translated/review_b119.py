#!/usr/bin/env python3
# 主会话独立复核 b117 ledger_lines.txt（六路，只读，不依赖 Newton 脚本）
import re,json,glob,struct
WS="/home/ft/wzong/workspace/src/games/doubledragon_js/workshop"
lines=[l for l in open("/tmp/v60/b119/ledger_lines.txt",encoding="utf-8")]
wins=[]
pat=re.compile(r"STATIC-DATA\s+(\S+)\s+(\S+)\s+phys\$([0-9a-f]{5}) win\$([0-9a-f]{4}) (\d+)B (\d+)块")
for l in lines:
    m=pat.search(l)
    assert m, l[:80]
    wins.append({"tag":m.group(1),"phys":int(m.group(3),16),"win":m.group(4),"B":int(m.group(5)),"K":int(m.group(6)),"raw":l})
print(f"[0] windows={len(wins)} K!=1:",[w['tag'] for w in wins if w['K']!=1])
# 互斥+win 互异
ps=sorted(w["phys"] for w in wins)
print("[0b] phys dup:",len(ps)-len(set(ps)), " win dup:", len(wins)-len(set(w['win'] for w in wins)))
ovl=[wins[i]['tag'] for i in range(1,len(wins)) if wins[i]['phys']<wins[i-1]['phys']+wins[i-1]['B']] if ps==sorted(ps) else ["unsorted"]
# 1) audit 对账（bytes+ins）
aud=json.load(open(WS+"/translated/static_audit.json"))
amap={}
for arr in ("cold","data"):
    for e in aud[arr]: amap.setdefault(int(e["phys"].lstrip("$"),16),[]).append((int(e["bytes"]),int(e["ins"])))
bad=[w["tag"] for w in wins if not any(x[0]==w["B"] for x in amap.get(w["phys"],[]))]
print("[1] audit mismatch:",len(bad),bad[:6])
# 2) 台账 phys 撞车
led=open(WS+"/tools/equivalence-debt.txt",encoding="utf-8").read()
claimed=set()
for l in led.splitlines():
    if "STATIC-DATA" in l or "R1-FILL" in l or "R3-POINTER" in l or "PROVEN" in l:
        for t in re.findall(r"phys\$0?([0-9a-f]{3,6})\b",l): claimed.add(int(t,16))
        for t in re.findall(r"块 0x([0-9a-f]{4,6})",l): claimed.add(int(t,16))
clash=[hex(w["phys"]) for w in wins if w["phys"] in claimed]
print("[2] ledger clash:",len(clash),clash[:8])
# 3) idiom span 重叠
spans=[]
for f in glob.glob(WS+"/../idiom/*.js"):
    src=open(f,encoding="utf-8").read()
    for blk in re.findall(r"spans:\s*\[([\s\S]*?)\],",src):
        spans+=[(int(a,16),int(b,16)) for a,b in re.findall(r"\[0x([0-9a-f]+),\s*0x([0-9a-f]+)\]",blk)]
ov=[w["tag"] for w in wins for s in spans if not (w["phys"]+w["B"]<=s[0] or w["phys"]>=s[1])]
print("[3] idiom span overlap:",len(ov),sorted(set(ov))[:8])
# 4) 33-bin hist 全 0
files=sorted(glob.glob("/tmp/v60/hm_*.bin")+glob.glob("/tmp/v60/sweep/hm_*.bin"))
print("   bins=",len(files))
hot=[]
for f in files:
    buf=open(f,"rb").read(); n=len(buf)//8; arr=struct.unpack("<%dd"%n,buf[:n*8])
    for w in wins:
        if max(arr[w["phys"]:w["phys"]+w["B"]])>0: hot.append((w["tag"],f))
print("[4] hist nonzero:",len(hot),hot[:6])
# 5) gen 真站点入口：编译产物里 JSR abs / JMP abs 目标落窗内
import subprocess
# 用 node 取 prg 字节：JSR(0x20) abs / JMP(0x4C) abs 真站点扫描（全 PRG 线性+已在块/代码区）
nodeout=subprocess.run(["node","-e","""
const b=require('/home/ft/wzong/workspace/src/games/doubledragon_js/workshop/tools/rom_image.js').readRom([]).subarray(16);
const p2log=(ph)=>{if(ph>=0x1C000)return ph-0x10000;const bk=ph>>13,o=ph&0x1FFF;return (bk&1)?0xA000+o:0x8000+o;};
const sites=[];
for(let ph=0;ph<b.length-2;ph++){
  const op=b[ph];
  if(op===0x20||op===0x4C){
    const lo=b[ph+1],hi=b[ph+2]; const tgt=(hi<<8)|lo;
    if(tgt<0x8000||tgt>0xFFFF) continue;
    sites.push(ph+" "+tgt+" "+(op===0x20?"JSR":"JMP"));
  }
}
console.log(sites.join("\\n"));
"""],capture_output=True,text=True).stdout.splitlines()
def p2logph(ph):
    if ph>=0x1C000: return ph-0x10000
    bk=ph>>13; o=ph&0x1FFF
    return (0xA000+o) if (bk&1) else (0x8000+o)
hits=[]
for s in nodeout:
    ph,tgt,kind=s.split()
    ph=int(ph); tgt=int(tgt)
    for w in wins:
        lo,hi=p2logph(w["phys"]),p2logph(w["phys"])+w["B"]
        if lo<=tgt<hi: hits.append((w["tag"],kind,hex(ph),"->",hex(tgt)))
print("[5] raw JSR/JMP target hits:",len(hits))
for h in hits[:40]: print("    ",h)
