#!/usr/bin/env python3
# P5b48 变异电池：验 w0e_ledger_forensics.js 每条判据有没有牙。
# 全部走开关不改文件 ⇒ 无 sha 还原问题。分类＝CAUGHT｜THROW｜REGISTER（摘判据类，只登记不计证据）
# ｜VACUOUS（构造性空变异，判据集合与基线相同，不计证据）｜BAD（与预期不符＝电池自身要修）。
# 判脏只认行首 [FAIL]（总计行里的 FAIL 字样不算）。
# 首跑（evidence/p5b48_battery_out_run1.txt）BAD=3，据此做了三处修正，跑前预期此后不再回改：
#   BA01 首跑 rc=0 全绿 ⇒ 发现 --mv-dropexec 只在文件头声明、体内没接线（＝电池抓到的假证人）；
#        接线后 C2 的空带标记又吞掉违例（空带标记写的是 c2n===0，样本全灭时降 OBS 不判红），
#        改成 busEvTotal===0 才真红；dropexec 同时让 C7 的名册站执行数对拍变红 ⇒ 预期 {C2,C7}。
#   BA07 首跑 rc=0 ⇒ --mv-sabc1c 同样声明了没接线；接线后 main 带 {C5} 红。
#   BA03 预期过窄：badeabase 把错基址算成 ($08+X)，对 zp=0x08 的 $8,X 站是同一个地址（无牙），
#        真正挨打的是 adv 带独有的 ph$1d203 sta $4,X —— 预测、post-PC 反解、跨批逐族一起红 ⇒ {C2,C3,C7}。
#        另加 BA12 把这条咬合半径钉成证人：badeabase 打在 main 带上判据集合应与基线完全相同（AUTO/VACUOUS）。
import subprocess,sys
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL="tools/w0e_ledger_forensics.js"
BAND={"S":["--band","0"],"M":["--band","1"],"A":["--band","3"]}
# (id, band, flag, kind, expect)　expect＝预期变红的判据集合（写死在跑之前，跑完不许回头改）
CASES=[("BA01","S","--mv-dropexec","CAUGHT",{"C2","C7"}),
       ("BA02","S","--mv-zerofactor","CAUGHT",{"C2"}),
       ("BA03","A","--mv-badeabase","CAUGHT",{"C2","C3","C7"}),
       ("BA04","M","--mv-noresid","CAUGHT",{"C2","C3","C7"}),
       ("BA05","M","--mv-dropsnap","CAUGHT",{"C3"}),
       ("BA06","M","--mv-sabwindow","CAUGHT",{"C6"}),
       ("BA07","M","--mv-sabc1c","CAUGHT",{"C5"}),
       ("BA08","S","--mv-badroster","THROW",set()),
       ("BA09","M","--mv-nowrite","REGISTER",set()),
       ("BA10","M","--mv-nocross","REGISTER",set()),
       ("BA11","M","--mv-postx","AUTO",set()),
       ("BA12","M","--mv-badeabase","AUTO",set())]
def run(args):
    p=subprocess.run([NODE,TOOL]+args,capture_output=True,text=True,timeout=3000)
    return p.returncode,p.stdout,p.stderr
def fails(out):
    return {l.split("]")[1].split()[0].strip() for l in out.splitlines() if l.strip().startswith("[FAIL]")}
def tg(o):  # 判据集合＝tag+id（剥消息与钉值行；变异跑钉值按设计降 OBS，不参与比较）
    return [l.split("]")[0]+"] "+l.split("]")[1].split("—")[0].split("[")[0].strip()
            for l in o.splitlines()
            if l.strip().startswith(("[PASS]","[FAIL]","[OBS]")) and "钉值对拍" not in l]
base={}
for b in BAND:
    rc,out,err=run(BAND[b])
    assert rc==0 and not fails(out), f"基线 {b} 不干净 rc={rc}\n"+out
    base[b]=out
n={"CAUGHT":0,"THROW":0,"REGISTER":0,"VACUOUS":0,"BAD":0}
for cid,b,flag,kind,expect in CASES:
    rc,out,err=run(BAND[b]+flag.split())
    f=fails(out)
    if kind=="CAUGHT":
        v="CAUGHT" if (rc==1 and f==expect) else "BAD:rc=%d 红=%s 预期=%s"%(rc,sorted(f),sorted(expect))
    elif kind=="THROW":
        v="THROW" if (rc!=0 and "Error" in err and not out.strip()) else "BAD:rc=%d"%rc
    elif kind=="AUTO":
        v="VACUOUS" if tg(out)==tg(base[b]) else ("BAD:判据集变了:"+",".join(sorted(f)) if f else "BAD:判据集变了但无红")
    else:
        v="REGISTER:摘后红=%s"%(sorted(f) if f else "无(全绿)")
    n[v.split(":")[0]]=n.get(v.split(":")[0],0)+1
    print(f"{cid} [{kind}] {v}")
print("总计 CAUGHT=%d THROW=%d REGISTER=%d VACUOUS=%d BAD=%d"%(
    n["CAUGHT"],n["THROW"],n["REGISTER"],n["VACUOUS"],n["BAD"]))
sys.exit(1 if n["BAD"] else 0)
