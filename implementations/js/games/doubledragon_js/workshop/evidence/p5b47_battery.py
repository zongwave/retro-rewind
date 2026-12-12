#!/usr/bin/env python3
# P5b47 变异电池：验 stexec42_forensics.js 每条判据有没有牙。
# 全部走开关不改文件 ⇒ 无 sha 还原问题。分类＝CAUGHT｜THROW｜REGISTER（摘判据类，
# 只登记不计证据）｜VACUOUS（构造性空变异，stdout 与基线逐字节相同，不计证据）｜
# BAD（与预期不符＝电池自身要修）。判脏只认行首 [FAIL]（总计行含 FAIL 字样不算）。
import subprocess,sys
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL="tools/stexec42_forensics.js"
BAND={"S":["--tape","tape_play1","--frames","400"],
      "M":["--tape","tape_long","--frames","6000"]}
def run(args):
    p=subprocess.run([NODE,TOOL]+args,capture_output=True,text=True,timeout=1200)
    return p.returncode,p.stdout,p.stderr
def fails(out):
    return {l.split("]")[1].split()[0].strip() for l in out.splitlines() if l.strip().startswith("[FAIL]")}
# (id, band, flag, kind, expect)  kind: CAUGHT/THROW/REGISTER/AUTO(空变异探测器)
CASES=[("BA01","S","--mv-dropexec","CAUGHT",{"C2"}),
       ("BA02","S","--mv-zerofactor","CAUGHT",{"C2"}),
       ("BA03","S","--mv-badlist","THROW",set()),
       ("BA04","S","--mv-noresid","REGISTER",set()),
       ("BA05","S","--mv-nowrite","REGISTER",set()),
       ("BA06","M","--mv-sabpost","CAUGHT",{"C3"}),
       ("BA07","M","--mv-rolskip","CAUGHT",{"C4"}),
       ("BA08","M","--mv-ratiorewrite","AUTO",set()),
       ("BA09","M","--mv-badval --mv-sabpost","REGISTER",set())]
base={}
for b in BAND:
    rc,out,err=run(BAND[b])
    assert rc==0 and not fails(out), f"基线 {b} 不干净 rc={rc}"
    base[b]=out
n={"CAUGHT":0,"THROW":0,"REGISTER":0,"VACUOUS":0,"BAD":0}
for cid,b,flag,kind,expect in CASES:
    rc,out,err=run(BAND[b]+flag.split())
    f=fails(out)
    if kind=="CAUGHT":
        v="CAUGHT" if (rc==1 and f==expect) else "BAD:rc=%d 红=%s"%(rc,sorted(f))
    elif kind=="THROW":
        v="THROW" if (rc!=0 and "Error" in err and not out.strip()) else "BAD:rc=%d"%rc
    elif kind=="AUTO":
        # VACUOUS 的比较对象是判据集合（[PASS]/[FAIL]/[OBS]+id），不是原始字节：
        # ratiorewrite 只改 C4 的说明文字；拿字节比会把“措辞差”误报成发现。
        def tg(o):  # 判据集合＝tag+id（剥消息文本；钉值行在变异跑按设计降 OBS，不参与比较）
            return [l.split("]")[0]+"] "+l.split("]")[1].split("—")[0].split("[")[0].strip()
                    for l in o.splitlines()
                    if l.strip().startswith(("[PASS]","[FAIL]","[OBS]")) and "钉值对拍" not in l]
        v="VACUOUS" if tg(out)==tg(base[b]) else ("BAD:判据集变了:"+",".join(sorted(f)) if f else "BAD:判据集变了但无红")
    else: # REGISTER：只登记实际后果
        v="REGISTER:摘后红=%s"%(sorted(f) if f else "无(全绿)")
        if cid=="BA09" and f: v="BAD:摘牙对仍红 "+",".join(sorted(f))
    n[v.split(":")[0]]=n.get(v.split(":")[0],0)+1
    print(f"{cid} [{kind}] {v}")
print("总计 CAUGHT=%d THROW=%d REGISTER=%d VACUOUS=%d BAD=%d"%(
    n["CAUGHT"],n["THROW"],n["REGISTER"],n["VACUOUS"],n["BAD"]))
sys.exit(1 if n["BAD"] else 0)
