#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5c7 独立复算层：$00BF/$00C7 的取值来源。

只吃两类输入：golden 契约（tapes/dd2_source_domain_v1.jsonl，含全 256 KiB 物理 PRG 字节）
与各带事件流 jsonl；**不 import 任何 JS、不采信采集工具的解码与判定**——本脚本自带
6502 操作码表，从 golden 的 raw 字节独立解码写站与 def 指令，独立重算有效地址、
操作数、值等式，再与事件记录逐字段对拍。退出码 0 ＝ 零反例。

判据分层：
  R0 golden 静态候选集独立重扫（自研操作码表）vs golden site 行
  R1 完备性①：窗口内每条总线写入 [V] 必落进某个挂钩写站 [S] 的 (w0,w1] 区间
  R2 完备性②：[B0]+[V]+[PK] 重放必须逐帧复现帧末快照 [F]
  R3 解码与地址独立重算：写站/def 的助记符、模式、有效地址、被读字节
  R4 值等式独立重写（load:imm／load:mem／alu:*／shift:*／transfer:*／rmw:*）
  R5 逐事件预测值 == 实际写进内存的值
  R6 跨带决定性：同 (写站,等式,def,入参) 必得同一写出值
  R7 新鲜度独立量化：w0-dw ＝ def 与写站之间的整机总线写次数（不采信工具口径）
"""
import argparse, json, sys, os, bisect, collections

# ── 自研 6502 操作码表：op → (mnemonic, mode, len) ────────────────────────────────
# 模式字母口径同 selector_static.js 头注：i=立即数 m=隐含 c=累加器(ASL/LSR/ROL/ROR A)
# z=zp X=zp,X Y=zp,Y a=abs A=abs,X B=abs,Y I=(zp,X) J=(zp),Y
TBL = {}
def _fam(base, mn):
    for off, md, ln in ((0x09,"i",2),(0x05,"z",2),(0x15,"X",2),(0x0D,"a",3),
                        (0x1D,"A",3),(0x19,"B",3),(0x01,"I",2),(0x11,"J",2)):
        TBL[base+off] = (mn, md, ln)
for b, mn in ((0x00,"ora"),(0x20,"and"),(0x40,"eor"),(0x60,"adc"),(0xE0,"sbc"),(0xC0,"cmp")):
    _fam(b, mn)
def _rmw(base, mn, acc=False):
    for off, md, ln in ((0x06,"z",2),(0x16,"X",2),(0x0E,"a",3),(0x1E,"A",3)):
        TBL[base+off] = (mn, md, ln)
    if acc: TBL[base+0x0A] = (mn, "c", 1)
for b, mn in ((0x00,"asl"),(0x40,"lsr"),(0x20,"rol"),(0x60,"ror")): _rmw(b, mn, True)
for b, mn in ((0xE0,"inc"),(0xC0,"dec")): _rmw(b, mn, False)
for op, mn, md, ln in ((0x85,"sta","z",2),(0x95,"sta","X",2),(0x8D,"sta","a",3),
                       (0x9D,"sta","A",3),(0x99,"sta","B",3),(0x81,"sta","I",2),(0x91,"sta","J",2),
                       (0x86,"stx","z",2),(0x96,"stx","Y",2),(0x8E,"stx","a",3),
                       (0x84,"sty","z",2),(0x94,"sty","X",2),(0x8C,"sty","a",3),(0x9C,"sty","A",3),
                       (0xA9,"lda","i",2),(0xA5,"lda","z",2),(0xB5,"lda","X",2),(0xAD,"lda","a",3),
                       (0xBD,"lda","A",3),(0xB9,"lda","B",3),(0xA1,"lda","I",2),(0xB1,"lda","J",2),
                       (0xA2,"ldx","i",2),(0xA6,"ldx","z",2),(0xB6,"ldx","Y",2),(0xAE,"ldx","a",3),
                       (0xBE,"ldx","A",3),
                       (0xA0,"ldy","i",2),(0xA4,"ldy","z",2),(0xB4,"ldy","X",2),(0xAC,"ldy","a",3),
                       (0xBC,"ldy","A",3),
                       (0xAA,"tax","m",1),(0x8A,"txa","m",1),(0xA8,"tay","m",1),(0x98,"tya","m",1),
                       (0xCA,"dex","m",1),(0xE8,"inx","m",1),(0x88,"dey","m",1),(0xC8,"iny","m",1),
                       (0x68,"pla","m",1)):
    TBL[op] = (mn, md, ln)
LOAD = {"lda":"a","ldx":"x","ldy":"y"}
ALU  = {"and","ora","eor","adc","sbc","cmp"}
SH   = {"asl","lsr","rol","ror"}
STM  = {"sta":"a","stx":"x","sty":"y"}
RMW  = {"inc","dec","asl","lsr","rol","ror"}
TRN  = {"tax":"x","txa":"a","tay":"y","tya":"a","dex":"x","inx":"x","dey":"y","iny":"y"}
def writes_reg(mn, md, reg):
    """该指令是否给 reg 赋值（本批核心口径：按目的寄存器，不按助记符像谁）。"""
    if mn in SH:   return md == "c" and reg == "a"
    if mn in LOAD: return LOAD[mn] == reg
    if mn in ALU:  return reg == "a"
    if mn == "pla": return reg == "a"
    if mn in RMW:  return False          # 本核无累加器 INC A/DEC A：inc/dec/内存移位一律不写寄存器
    return TRN.get(mn) == reg

def ea_of(mn, md, op1, op2, a, x, y, rd8):
    """返回 (ea, ptr)。rd8(逻辑址)->字节，用于间接寻址取指针。ea<0＝无内存操作数。"""
    if md == "i" or md == "c" or md == "m": return (-1, None)
    if md == "z": return (op1, None)
    if md == "X": return ((op1 + x) & 0xff, None)
    if md == "Y": return ((op1 + y) & 0xff, None)
    if md == "a": return (op1 | (op2 << 8), None)
    if md == "A": return ((op1 | (op2 << 8)) + x) & 0xffff, None
    if md == "B": return ((op1 | (op2 << 8)) + y) & 0xffff, None
    if md == "I":
        q = (op1 + x) & 0xff; p = rd8(q) | (rd8((q + 1) & 0xff) << 8)
        return (p + y) & 0xffff, p
    if md == "J":
        p = rd8(op1) | (rd8((op1 + 1) & 0xff) << 8)
        return (p + y) & 0xffff, p
    return (None, None)

def log2phys(ea, prg):
    return prg[(ea - 0x8000) >> 13] * 0x2000 + (ea & 0x1FFF)


def load_golden(path):
    head=None; sites={}; P=None
    for line in open(path,encoding="utf-8"):
        line=line.strip()
        if not line: continue
        r=json.loads(line); t=r.get("t")
        if t=="head": head=r
        elif t=="site": sites[r["ph"]]=r
        elif t=="prg":
            P=bytes.fromhex(r["hex"])
            assert len(P)==r["bytes"], "prg 行长度与声明不符"
    assert head and P, "golden 缺 head 或 prg 行"
    return head, sites, P

VKEYS=("s","t","f","lap","w","addr","vpre","v")
def load_tape(path):
    """只保留判据要用的层；[V] 事件量最大（pass2 里 watch 会把 V 撑到几十万条），
    因此 V 只留必要字段，S/F/B0/PK 整条留下。排序键用事件序号 s（不是帧桶）。"""
    ev=[]
    for l in open(path,encoding="utf-8"):
        if not l.strip(): continue
        r=json.loads(l)
        t=r.get("t")
        if t=="V": ev.append({k:r[k] for k in VKEYS if k in r})
        elif t in ("S","F","B0","PK"): ev.append(r)
    ev.sort(key=lambda r:r["s"])
    return ev

def decode(ph, P):
    if ph<0 or ph>=len(P): return None
    op=P[ph]
    if op not in TBL: return None
    mn,md,ln=TBL[op]
    return (mn,md,ln,P[ph+1] if ln>=2 else 0,P[ph+2] if ln>=3 else 0)

class CK:
    """一个反例计数器：cnt=反例数，n=判据点数，ex=前若干例说明。"""
    def __init__(self,name): self.name=name; self.n=0; self.cnt=0; self.ex=[]
    def hit(self,ok,note=""):
        self.n+=1
        if not ok:
            self.cnt+=1
            if len(self.ex)<6: self.ex.append(note)
    def line(self):
        return "  %-42s 判据点=%-9d 反例=%-5d %s" % (self.name,self.n,self.cnt,"OK" if self.cnt==0 else "FAIL")

def analyse(tagname, ev, head, P, out, cross):
    LO=int(head["window"]["lo"].lstrip("$"),16); HI=int(head["window"]["hi"].lstrip("$"),16)
    S=[e for e in ev if e.get("t")=="S"]; V=[e for e in ev if e.get("t")=="V"]
    F=[e for e in ev if e.get("t")=="F"]; PK=[e for e in ev if e.get("t")=="PK"]
    B0=[e for e in ev if e.get("t")=="B0"]
    out.append("\n== 带 %s：S=%d V=%d F=%d PK=%d B0=%d ==" % (tagname,len(S),len(V),len(F),len(PK),len(B0)))
    K=[]
    alias=lambda a:(a&0x7ff) if a<0x2000 else a
    inwin=lambda a: LO<=a<=HI
    # def 源址在 $0100..$7FFF（RAM，既不在 ROM 也不在 p0 快照里）时的独立复读通道：
    # [V] 记账覆盖「本窗 ∪ watch(def 源址)」，所以这类源址的字节可以由写入流重放独立读出，
    # 不必采信工具的 drd。但 watch 是 def 挂钩**首次执行**时才登记的（entity_source.js 的
    # installLoadAt），故每个源址的第一次读数之前没有记账可重放 ⇒ 判为「不可独立复读」，
    # 既不记反例也不记通过，单列计数入册（能力边界，不是结论）。
    ws=collections.defaultdict(list)
    for v in V: ws[v.get("al",alias(v["addr"]))].append((v["w"],v["v"]))
    for k in ws: ws[k].sort()
    wkeys={k:[x[0] for x in ws[k]] for k in ws}
    def ram_read(dea,w):
        a=alias(dea); ks=wkeys.get(a)
        if not ks: return None
        i=bisect.bisect_left(ks,w)
        return ws[a][i-1][1] if i>0 else None
    srccls=collections.Counter()
    Vw=[e for e in V if inwin(e["addr"])]
    # R1 完备性①
    r1=CK("R1 窗口内总线写入 ⊆ 写站执行区间")
    # 写站挂钩进入时刻的总线写序号 w0 天然单调；覆盖窗口 (w0,w1] 很短，向前扫一小段即可。
    iv=[(e["w0"],e.get("w1",-1),e.get("ea")) for e in S if e.get("w1",-1)>e.get("w0",-1)]
    iv.sort()
    starts=[x[0] for x in iv]
    BACK=4000
    for v in Vw:
        i=bisect.bisect_right(starts,v["w"])-1; ok=False
        while i>=0 and v["w"]-iv[i][0]<=BACK:
            w0,w1,ea=iv[i]
            if w0<v["w"]<=w1 and ea==v["addr"]: ok=True; break
            i-=1
        r1.hit(ok,"w=%d f=%s $%02x 未被任何写站区间覆盖(BACK=%d)"%(v["w"],v.get("f"),v["addr"],BACK))
    out.append("  R1 说明：区间取写站挂钩的 (w0,w1]，ea 必须与总线写入地址相同；BACK=%d 内无区间即判未归属"%BACK)
    K.append(r1)
    # R2 完备性② 重放
    r2=CK("R2 [B0]+[V]+[PK] 重放 == 帧末快照 [F]")
    rep=list(B0[0]["q"]); cells=0
    byw={}
    for e in ev:
        if e["t"] in ("V","PK") and inwin(e["addr"]): byw.setdefault(e["s"],e)
    for e in ev:
        t=e["t"]
        if t in ("V","PK") and inwin(e["addr"]): rep[e["addr"]-LO]=e["v"]
        elif t=="F":
            for i in range(len(rep)):
                cells+=1
                if rep[i]!=e["q"][i]:
                    r2.hit(False,"f%d $%02x 重放=%02x 快照=%02x"%(e["f"],LO+i,rep[i],e["q"][i]))
    r2.n=cells
    K.append(r2)
    # R3/R4/R5
    r3d=CK("R3a 写站解码（助记符+模式）独立复现")
    r3e=CK("R3b 写站有效地址独立重算")
    r3m=CK("R3c 写站目的槽落在声明数组内")
    r3dd=CK("R3d def 解码独立复现")
    r3de=CK("R3e def 有效地址独立重算（含间接）")
    r3dr=CK("R3f def 被读字节独立重算")
    r4=CK("R4 值等式独立重写 == 工具判定")
    r5=CK("R5 预测值 == 实际写入值")
    r7=CK("R7 def→写站之间整机总线写次数可独立量化")
    vbyinterval=collections.defaultdict(list)
    for v in V: vbyinterval[v["w"]]=v
    unknown=collections.Counter(); soft=0; skip=collections.Counter()
    for e in S:
        if e.get("k")=="idiom_entry":
            # 写站落在 idiom 例程入口上：挂钩的 orig() 一次吞掉整条例程，入口时刻的寄存器值
            # 不是最终写进内存的值 ⇒ 值出处不判定（只由 R1/R2 证明这次写入归属于该站）。
            skip["idiom_entry"]+=1; continue
        d=decode(e["ph"],P)
        if d is None:
            unknown["写站 "+hex(e["ph"])]+=1; continue
        mn,md,ln,o1,o2=d
        r3d.hit(mn==e["mn"] and md==e["md"],
                "ph=%s 自研=%s/%s 工具=%s/%s"%(hex(e["ph"]),mn,md,e["mn"],e["md"]))
        p0=bytes.fromhex(e["p0"]) if e.get("p0") else b""
        prg=e.get("prg") or [0,0,0,0]
        def rd8(a,q=p0):
            return q[a] if (q and a<0x100) else -1
        ea,ptr=ea_of(mn,md,o1,o2,e.get("a",0),e.get("x",0),e.get("y",0),rd8)
        if e["k"]!="rmw":
            r3e.hit(ea==e["ea"],"ph=%s 自研 ea=%s 工具=%s"%(hex(e["ph"]),ea,e["ea"]))
            r3m.hit(LO<=e["ea"]<=HI,"ph=%s ea=%04x"%(hex(e["ph"]),e["ea"]))
        else:
            if e.get("ea") is not None:
                r3m.hit(LO<=e["ea"]<=HI,"rmw ph=%s ea=%04x"%(hex(e["ph"]),e["ea"]))
        # def 侧
        dph=e.get("dph")
        pred=None; tg=None
        if dph:
            dd=decode(dph,P)
            if dd is None:
                unknown["def "+hex(dph)]+=1; continue
            dmn,dmd,dln,q1,q2=dd
            r3dd.hit(dmn==e["dmn"] and dmd==e["dmd"],
                     "dph=%s 自研=%s/%s 工具=%s/%s"%(hex(dph),dmn,dmd,e.get("dmn"),e.get("dmd")))
            hard=(e.get("w0",0)-e.get("dw",-1))==0
            dea,dptr=ea_of(dmn,dmd,q1,q2,e.get("dfa",0),e.get("dxa",0),e.get("dya",0),rd8)
            if hard:
                r3de.hit(dea==e.get("dea"),"dph=%s 自研=%s 工具=%s"%(hex(dph),dea,e.get("dea")))
            else: soft+=1
            drd=None
            if dea is not None and dea>=0:
                if dea>=0x8000:
                    drd=P[log2phys(dea,prg)]; srccls["rom"]+=1
                elif p0 and dea<0x100:
                    drd=p0[dea]; srccls["zp"]+=1
                else:
                    rv=ram_read(dea,e.get("dw",0))
                    if rv is None: srccls["ram_first_unwatched"]+=1
                    else: drd=rv; srccls["ram_replay"]+=1
                if hard and drd is not None and drd>=0:
                    r3dr.hit(drd==e.get("drd"),"dph=%s 自研 rd=%s 工具=%s"%(hex(dph),drd,e.get("drd")))
            # 值等式
            unjudged=None
            C=e.get("dp",0)&1
            acc=e.get("dfa")
            opnd=(q1 if dmd=="i" else drd)
            if dmn in LOAD and dmd=="i":
                tg="load:imm"; pred=q1
            elif dmn in LOAD and dmd not in ("i","m","c"):
                if drd is None or drd<0:
                    unjudged="load:mem RAM 源址首次读数（watch 之前无记账可重放）"
                else:
                    tg="load:mem"; pred=drd
                    if not (e.get("dfreshS")==1): tg="load:mem:STALE"
            elif dmn in ALU and dmn!="cmp" and acc is not None and opnd is not None:
                pred={"and":lambda:acc&opnd,"ora":lambda:acc|opnd,"eor":lambda:acc^opnd,
                      "adc":lambda:acc+opnd+C,"sbc":lambda:acc-opnd-(1-C)}[dmn]()&0xff
                tg="alu:"+dmn
            elif dmn in SH and dmd=="c" and acc is not None:
                pred={"asl":lambda:acc<<1,"lsr":lambda:acc>>1,"rol":lambda:(acc<<1)|C,
                      "ror":lambda:(acc>>1)|((C&1)<<7)}[dmn]()&0xff
                tg="shift:"+dmn
            elif dmn in TRN:
                src={"txa":e.get("dxa"),"tya":e.get("dya"),"tax":acc,"tay":acc,
                     "dex":e.get("dxa"),"inx":e.get("dxa"),"dey":e.get("dya"),"iny":e.get("dya")}[dmn]
                if src is None: tg=None
                else:
                    delta={"dex":-1,"inx":1,"dey":-1,"iny":1}.get(dmn,0)
                    pred=(src+delta)&0xff; tg="transfer"
            if tg:
                toolt=e.get("tag")
                tt=toolt if toolt!="load:mem" else "load:mem"
                r4.hit((tg==toolt or str(tg).replace(":STALE","")==str(toolt)
                        or (tg=="transfer" and str(toolt).startswith("transfer"))),
                       "ph=%s 自研=%s 工具=%s"%(hex(e["ph"]),tg,toolt))
                r5.hit(pred==e.get("v"),"ph=%s f=%d 预测=%s 实写=%s 形态=%s"%(
                        hex(e["ph"]),e.get("f",-1),pred,e.get("v"),tg))
                cross.setdefault((hex(e["ph"]),tg,hex(dph),opnd,acc,e.get("dp",0)&1),
                                 set()).add(e.get("v"))
            else:
                skip[unjudged or str(toolt or e.get("k"))]+=1
            r7.hit(e.get("w0",0)-e.get("dw",-1)>=0,"w0<dw")
        else:
            # RMW：写值＝vpre 经单条 rmw；inc/dec/asl/lsr 与进位无关，rol/ror 不在带内判
            obs=[w for w in V if e["w0"]<w["w"]<=e["w1"] and w["addr"]==e["ea"]]
            if not obs: skip["rmw 无 V 观测"]+=1; continue
            vp=obs[0]["vpre"]; vv=obs[-1]["v"]
            if mn=="inc": pr=(vp+1)&0xff; tg="rmw:inc"
            elif mn=="dec": pr=(vp-1)&0xff; tg="rmw:dec"
            elif mn=="asl": pr=(vp<<1)&0xff; tg="rmw:asl"
            elif mn=="lsr": pr=(vp>>1)&0xff; tg="rmw:lsr"
            else: skip["rmw:"+mn]+=1; continue
            r5.hit(pr==vv,"rmw ph=%s 预测=%d 实写=%d"%(hex(e["ph"]),pr,vv))
            cross.setdefault((hex(e["ph"]),tg,None,None,None,None),set()).add((vp,pr))
    K += [r3d,r3e,r3m,r3dd,r3de,r3dr,r4,r5,r7]
    out.append("  def 源址独立复读分类="+json.dumps(dict(srccls),ensure_ascii=False)
               +"（rom=golden raw 字节；zp=p0 快照；ram_replay=写入流重放；"
               "ram_first_unwatched=watch 登记前的首次读数，不可独立复读）")
    out.append("  未解码操作码="+json.dumps({k:v for k,v in unknown.items()},ensure_ascii=False))
    out.append("  不判定分布="+json.dumps(dict(skip),ensure_ascii=False)+"  def/写站之间有总线写(软判)="+str(soft))
    for c in K: out.append(c.line())
    return K, dict(skip)

def static_rescan(P, head):
    """R0：用自研操作码表独立重扫全 PRG 的写形候选，与 golden site 行对拍。"""
    LO=int(head["window"]["lo"].lstrip("$"),16); HI=int(head["window"]["hi"].lstrip("$"),16)
    found={}
    for ph in range(len(P)-3):
        d=decode(ph,P)
        if d is None: continue
        mn,md,ln,o1,o2=d
        if mn in STM: reg=STM[mn]
        elif mn in RMW: reg=None
        else: continue
        if md in ("i","c","m","I","J"): continue
        base=o1 if md in ("z","X","Y") else (o1|(o2<<8))
        if LO<=base<=HI: found[ph]=(mn,md,base)
    return found

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("--golden",required=True)
    ap.add_argument("--tape",action="append",default=[],help="name=/path.jsonl")
    ap.add_argument("--out",required=True)
    a=ap.parse_args()
    head,sites,P=load_golden(a.golden)
    out=["P5c7 独立复算层（python，自带 6502 表；不 import JS、不采信采集工具解码与判定）",
         "golden="+os.path.basename(a.golden)+"  romMd5="+head.get("romMd5","?")+
         "  PRG="+str(len(P))+" B  golden site 行="+str(len(sites))]
    bad=0
    # R0
    r0extra=None
    found=static_rescan(P,head)
    gsites={ph:(r["mn"],r["md"],r["base"]) for ph,r in sites.items()}
    only_py=sorted(set(found)-set(gsites)); only_js=sorted(set(gsites)-set(found))
    same=[ph for ph in set(found)&set(gsites)
          if found[ph]==gsites[ph]]
    diff=[(hex(ph),found[ph],gsites[ph]) for ph in set(found)&set(gsites) if found[ph]!=gsites[ph]]
    out.append("\n== R0 静态候选集独立重扫 ==")
    out.append("  自研扫描=%d  golden=%d  两侧一致=%d  解码字段有差异=%d  仅自研=%d  仅 golden=%d"%(
        len(found),len(gsites),len(same),len(diff),len(only_py),len(only_js)))
    for x in diff[:8]: out.append("    差异 "+str(x))
    for ph in only_py[:8]: out.append("    仅自研 "+hex(ph)+" "+str(found[ph]))
    for ph in only_js[:8]: out.append("    仅 golden "+hex(ph)+" "+str(gsites[ph]))
    if diff or only_py or only_js: bad+=1
    cross={}
    allK=[]
    for item in a.tape:
        nm,_,path=item.partition("=")
        ev=load_tape(path)
        K,skip=analyse(nm,ev,head,P,out,cross)
        allK+=K
    out.append("\n== R6 跨带决定性（同 写站+等式+def+入参 ⇒ 同写出值）==")
    conf=[(k,sorted(v,key=str)) for k,v in cross.items() if len(v)>1]
    out.append("  分组=%d  冲突组=%d"%(len(cross),len(conf)))
    for k,v in conf[:8]: out.append("    冲突 "+str(k)+" -> "+str(v))
    if conf: bad+=1
    for c in allK:
        if c.cnt:
            bad+=1
            out.append("\n== 反例明细：%s =="%c.name)
            for x in c.ex: out.append("    "+str(x))
    out.append("\n== 结论 ==")
    out.append("  反例组=%d ⇒ %s"%(bad,"零反例（退出码 0）" if bad==0 else "有反例（退出码 1）"))
    txt="\n".join(out)+"\n"
    with open(a.out,"w",encoding="utf-8") as f: f.write(txt)
    sys.stdout.write(txt)
    return 0 if bad==0 else 1

if __name__=="__main__":
    sys.exit(main())
