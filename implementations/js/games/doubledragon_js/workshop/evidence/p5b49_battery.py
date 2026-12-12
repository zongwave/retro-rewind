#!/usr/bin/env python3
# P5b49 变异电池：验 tickwriters_ledger.js 每条判据有没有牙。
# 全部走开关不改文件 ⇒ 无 sha 还原问题。分类＝CAUGHT｜THROW｜REGISTER（摘判据类，只登记不计证据）
# ｜VACUOUS（构造性空变异＝判据集合与基线相同，不计证据）｜BAD（与预期不符＝电池自身要修）。
# 判脏只认行首 [FAIL]（总计行里的 FAIL 字样不算）。
#
# ★预期集合写在跑之前（P5b44/P5b48 教训：跑完回头改预期＝假证人）。逐条理由：
#   MB01 dropexec  声称不推进 ⇒ C2「有总线事件无声称」；C7 的 pcs 来自总线通道，不受影响 ⇒ {C2}
#   MB02 zerofactor RMW 因子改 1 ⇒ rol $e0／inc $04a5 两站必然失配 ⇒ {C2}
#   MB03 postx     ea 挪到下一条指令的 onEnd 复算；本批写手无一在自身指令内改 X/Y
#                  ⇒ 预期构造性空变异，机械证人＝C2 消息里的 postxDiff（>0 就不是空变异）
#   MB04 badroster 名册不过滤 aligned ⇒ 链1 字节/宿主自检启动即抛
#   MB05 nowrite   摘总线观察者：C2/C3/C4/C7 因样本 0 降 OBS；C9 的 C9b 这条腿（判定读⇔边沿写）
#                  以总线侧 lastE0 为源⇒0 样本，本批改 guard 后显式降 OBS 而非假绿；C11 的 ds 全靠
#                  ok 标志⇒空⇒OBS；C6 的「同帧 $35 写」这条腿断掉⇒press 里五帧全成 notLane ⇒ 红={C6}
#                  〔首跑 BAD 根因＝--mv-nowrite 从未接线，摘与不摘逐字节相同＝假证人；已接线〕
#   MB06 noresid   反解摘掉⇒全部总线事件落进「(未反解)」桶：C3 未反解>0、C7 写手 PC 空而事件>0、
#                  C2 两通道对照断源（事件>0 而无一站被归属）、C4 写手族空而事件>0 ⇒ {C2,C3,C4,C7}
#                  〔首跑 BAD 根因＝摘反解后 lastE0.ph=null 使 hex5(null) 抛异常（rc=1 且无 FAIL 行）；
#                    另首版预期 {C3,C7} 漏了 C2/C4 的同类假绿口子，本批跑之前一并加 guard 并改预期〕
#   MB07 dropsnap  快照别名集合摘一条（main 带真有 3 条别名站）⇒ C3「快照外新写手」>0 ⇒ {C3}
#   MB08 bitshift  判定探针改看 bit5 ⇒ 按压帧集合与 §7 段边界不符（C6）；
#                  〔首跑勘正：C9a「串行读 8 轮⇒整字节恒等」的期望值本身按 BIT 位算⇒位相关，
#                    诊断日志 /tmp/p49_mb_bitshift.log 给出违例 15/1387 且 badBit=1⇒C9 是第二证人；
#                    C10 的 OR 写回恒等与位无关、C11 因置位样本 0 降 OBS ⇒ 预期改 {C6,C9}〕
#   MB09 wrongtick C5 的帧间隔改用上游 chain 顶替跳板头 ⇒ 登记差值不成立
#                  ⇒ 本批把 C5 拆成「事件数＋Δ$04A5＋总和」与「帧间隔直方关系」两条，
#                    这条变异同时摘掉两条的腿 ⇒ 预期 {C5,C5b}（拆条在先、跑之前登记）
#   MB10 nocross   摘跨批对拍 ⇒ C5/C6 降 OBS，其余不动 ⇒ 预期全绿（只登记）
#   MB11 k4wrong   整字节恒等里第 4 轮改用第 3 轮读数 ⇒ C9a ⇒ {C9}
#   MB12 edgeoff   边沿写回公式丢掉 &new ⇒ C9c ⇒ {C9}
#   MB13 tapeprev  上升沿恒 0 ⇒ 八个位全部出现违例 ⇒ 零违例候选集为空 ⇒ C11
#   MB14 摘牙对    bitshift＋nocross：C6 被摘成 OBS 后还剩谁在作证？
#                  〔首跑勘正：剩 C9 仍红⇒「C6 是唯一证人」不成立；本条目的改为登记 C9 独立作证，
#                    预期红={C9}（原预期「全绿」是拿未验证的唯一性当证人）〕
#   MB15 咬合半径  dropsnap 打在 xcheck 带（该带快照别名集合为空）⇒ 判据集合应与基线相同
import subprocess,sys
NODE="/home/ft/.nvm/versions/node/v22.23.2/bin/node"
TOOL="tools/tickwriters_ledger.js"
BAND={"X":["--band","0"],"M":["--band","1"]}
CASES=[("MB01","X","--mv-dropexec","CAUGHT",{"C2"}),
       ("MB02","X","--mv-zerofactor","CAUGHT",{"C2"}),
       ("MB03","X","--mv-postx","AUTO",set()),
       ("MB04","X","--mv-badroster","THROW",set()),
       ("MB05","X","--mv-nowrite","REGISTER",{"C6"}),
       ("MB06","X","--mv-noresid","CAUGHT",{"C2","C3","C4","C7"}),
       ("MB07","M","--mv-dropsnap","CAUGHT",{"C3"}),
       ("MB08","X","--mv-bitshift","CAUGHT",{"C6","C9"}),
       ("MB09","X","--mv-wrongtick","CAUGHT",{"C5","C5b"}),
       ("MB10","X","--mv-nocross","REGISTER",set()),
       ("MB11","X","--mv-k4wrong","CAUGHT",{"C9"}),
       ("MB12","X","--mv-edgeoff","CAUGHT",{"C9"}),
       ("MB13","X","--mv-tapeprev","CAUGHT",{"C11"}),
       ("MB14","X","--mv-bitshift --mv-nocross","REGISTER",{"C9"}),
       ("MB15","X","--mv-dropsnap","AUTO",set())]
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
    assert rc==0 and not fails(out), f"基线 {b} 不干净 rc={rc}\n"+out+err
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
        v="REGISTER:摘后红=%s 预期红=%s"%(sorted(f) if f else "无(全绿)",sorted(expect) if expect else "无")
        if f!=expect: v="BAD:"+v
    n[v.split(":")[0]]=n.get(v.split(":")[0],0)+1
    print(f"{cid} [{kind}] {v}")
print("总计 CAUGHT=%d THROW=%d REGISTER=%d VACUOUS=%d BAD=%d"%(
    n["CAUGHT"],n["THROW"],n["REGISTER"],n["VACUOUS"],n["BAD"]))
