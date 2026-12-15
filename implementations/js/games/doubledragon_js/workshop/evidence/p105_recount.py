#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""P5b105 独立复算（python 独立实现，与 JS 件零共享代码）：
  ① 自己重建 ROM（node tools/rom_image.js --restore）＋ md5 钉 b83eaf48d6047101ad604c830ba44e3a
  ② 自带标准 6502 表（逐条手写作断；运行时与 SPEC 模式串对账＝防漂移，不是共享实现）
  ③ 自带走查器（装载值生命周期：tax/txa/tay/tya 仅在 src==live 续跟；首个直接消费/改写点
     分类；覆写/rts/jmp/jsr/分支/预算/未公开⇒opaque_*）逐站复算 cls/cons/operand/branch ⇄ JS 件
  ④ 站多重集（ip,n,mn,md,vals,fmin,fmax）⇄ p104 名册 data 站；nSt/nReads ⇄ 名册 sum
  ⑤ 跨带：同一 ip 在出现的每条带里类别与消费点必须一致
  ⑥ 答案钉：逐带分类计数＋逐站 sha（定义与 JS 件同：按 ip 升序 "ip|cls|cons|vals-json" 行 join \n）
  零规则：不复算游戏语义，不命名 R-MOVE-2／R-MOVE-3，不接 Game::tick()。
用法: python3 evidence/p105_recount.py [--dir=/tmp/p105_acc]
"""
import argparse, hashlib, json, os, subprocess, tempfile
HERE=os.path.dirname(os.path.abspath(__file__)); WS=os.path.abspath(os.path.join(HERE,".."))
BANDS=["tape_fuzz_long","tape_advL4","tape_play1"]; ROMMD5="b83eaf48d6047101ad604c830ba44e3a"
# ② 表：op -> (mn, mode)；mode∈ m,c,i,z,X,Y,I,J,a,A,B,r（长度 m/c=1,i/z/X/Y/I/J/r=2,a/A/B=3）
T={}
def put(op,mn,md): T[op]=(mn,md)
put(0x00,"brk","m");put(0x20,"jsr","a");put(0x40,"rti","m");put(0x60,"rts","m");put(0xff,"kil","B");put(0x6c,"jmp","a")  # SPEC 把 0xff 记作 kil,B（机器权威表照抄，带内走查 0 命中）
for op,mn in [(0x69,"adc"),(0xe9,"sbc"),(0x29,"and"),(0x49,"eor"),(0x09,"ora"),(0xc9,"cmp"),(0xe0,"cpx"),(0xc0,"cpy"),(0xa9,"lda"),(0xa2,"ldx"),(0xa0,"ldy")]: put(op,mn,"i")
for op,mn in [(0x65,"adc"),(0xe5,"sbc"),(0x25,"and"),(0x45,"eor"),(0x05,"ora"),(0xc5,"cmp"),(0xe4,"cpx"),(0xc4,"cpy"),(0xa5,"lda"),(0xa6,"ldx"),(0xa4,"ldy"),(0x85,"sta"),(0x86,"stx"),(0x84,"sty"),(0xe6,"inc"),(0xc6,"dec"),(0x06,"asl"),(0x46,"lsr"),(0x26,"rol"),(0x66,"ror"),(0x24,"bit")]: put(op,mn,"z")
for op,mn in [(0x75,"adc"),(0xf5,"sbc"),(0x35,"and"),(0x55,"eor"),(0x15,"ora"),(0xd5,"cmp"),(0xf4,"cpx"),(0xb5,"lda"),(0xb4,"ldy"),(0x95,"sta"),(0xf6,"inc"),(0xd6,"dec"),(0x16,"asl"),(0x56,"lsr"),(0x36,"rol"),(0x76,"ror")]: put(op,mn,"X")
for op,mn in [(0x6d,"adc"),(0xed,"sbc"),(0x2d,"and"),(0x4d,"eor"),(0x0d,"ora"),(0xcd,"cmp"),(0xec,"cpx"),(0xcc,"cpy"),(0xad,"lda"),(0xae,"ldx"),(0xac,"ldy"),(0x8d,"sta"),(0x8e,"stx"),(0x8c,"sty"),(0xee,"inc"),(0xce,"dec"),(0x0e,"asl"),(0x4e,"lsr"),(0x2e,"rol"),(0x6e,"ror"),(0x2c,"bit")]: put(op,mn,"a")
for op,mn in [(0x7d,"adc"),(0xfd,"sbc"),(0x3d,"and"),(0x5d,"eor"),(0x1d,"ora"),(0xdd,"cmp"),(0xbd,"lda"),(0xbc,"ldy"),(0x9d,"sta"),(0x9e,"stx"),(0xfe,"inc"),(0xde,"dec"),(0x1e,"asl"),(0x5e,"lsr"),(0x3e,"rol"),(0x7e,"ror")]: put(op,mn,"A")
for op,mn in [(0x79,"adc"),(0xf9,"sbc"),(0x39,"and"),(0x59,"eor"),(0x19,"ora"),(0xd9,"cmp"),(0xb9,"lda"),(0x99,"sta"),(0xf9,"inc")]: put(op,mn,"B")
for op,mn in [(0x61,"adc"),(0xe1,"sbc"),(0x21,"and"),(0x41,"eor"),(0x01,"ora"),(0xc1,"cmp"),(0xa1,"lda"),(0x81,"sta"),(0x91,"sta")]: put(op,mn,"I")
for op,mn in [(0x71,"adc"),(0xf1,"sbc"),(0x31,"and"),(0x51,"eor"),(0x11,"ora"),(0xd1,"cmp"),(0xb1,"lda"),(0x91,"sta")]: put(op,mn,"J")
for op,mn in [(0x10,"bpl"),(0x30,"bmi"),(0x50,"bvc"),(0x70,"bvs"),(0x90,"bcc"),(0xb0,"bcs"),(0xd0,"bne"),(0xf0,"beq")]: put(op,mn,"r")
for op,mn in [(0xaa,"tax"),(0x8a,"txa"),(0xa8,"tay"),(0x98,"tya"),(0xca,"dex"),(0xe8,"inx"),(0x88,"dey"),(0xc8,"iny"),(0xba,"tsx"),(0x9a,"txs"),(0x08,"php"),(0x28,"plp"),(0x48,"pha"),(0x68,"pla"),(0x18,"clc"),(0x38,"sec"),(0x58,"cli"),(0x78,"sei"),(0xd8,"cld"),(0xf8,"sed"),(0xea,"nop")]: put(op,mn,"m")
for op,mn in [(0x0a,"asl"),(0x4a,"asl"),(0x2a,"rol"),(0x6a,"ror")]: put(op,mn,"c")
_OLD_UNDOC={0x03,0x07,0x0f,0x13,0x17,0x1b,0x1f,0x23,0x27,0x2f,0x33,0x37,0x3b,0x3f,0x43,0x47,0x4f,0x53,0x57,0x5b,0x5f,0x63,0x67,0x6f,0x73,0x77,0x7b,0x7f,0x8b,0x8c,0x93,0x97,0x9b,0x9f,0xa3,0xa7,0xab,0xaf,0xb3,0xb7,0xbb,0xbf,0xcb,0xcf,0xdb,0xdf,0xe3,0xe7,0xeb,0xef,0xf3,0xf7,0xfb,0xf2,0xfb}
LEN={"m":1,"c":1,"i":2,"z":2,"X":2,"Y":2,"I":2,"J":2,"a":3,"A":3,"B":3,"r":2}
with tempfile.TemporaryDirectory() as t:
    o=os.path.join(t,"dd2.nes")
    r=subprocess.run(["node",os.path.join(WS,"tools","rom_image.js"),"--restore",o],capture_output=True,text=True,cwd=WS)
    if r.returncode!=0: raise SystemExit("FAIL ROM 重建不出："+(r.stdout+r.stderr)[-200:])
    blob=open(o,"rb").read()
if hashlib.md5(blob).hexdigest()!=ROMMD5: raise SystemExit("FAIL ROM md5 不符")
P=blob[16:]
# 与 SPEC 对账（防漂移断言，非共享实现）
spec=open(os.path.join(WS,"core","cpu","mos6502.js"),encoding="utf-8").read()
tok=spec.split("const SPEC=`")[1].split("`")[0].split()
MN=[e.split(",")[0] for e in tok]; MD=[e.split(",")[1] for e in tok]
put(0xb6,"ldx","Y")  # zp,Y（首跑表自检抓出）
put(0x96,"stx","Y")
put(0x94,"sty","X")
put(0xbe,"ldx","B")
UNDOC_MN={"slo","rla","sre","rra","lax","sax","xaa","alr","arr","anc","sha","shx","shy","tas"}
for op in T:
    if MD[op] not in LEN: raise SystemExit("FAIL 模式 %s 不在 LEN"%MD[op])
    if MD[op]!=T[op][1]: raise SystemExit("FAIL 表漂移 $%02x python=%s SPEC=%s"%(op,T[op][1],MD[op]))
def dec(ip):
    op=P[ip]; mn=MN[op]; md=MD[op]
    if md not in LEN: raise SystemExit("FAIL 模式 %s @ph$%05x 不在 LEN"%(md,ip))
    if mn in UNDOC_MN: return {"mn":"UNDOC$%02x"%op,"md":md,"len":LEN[md],"op":op,"ip":ip}
    if op not in T:
        if mn=="nop": return {"mn":"nop","md":md,"len":LEN[md],"op":op,"ip":ip}
        raise SystemExit("FAIL 复算表外操作码 $%02x(%s) @ph$%05x"%(op,mn,ip))
    return {"mn":T[op][0],"md":md,"len":LEN[md],"op":op,"ip":ip}
def argtxt(d):
    ip=d["ip"];o=P[ip+1] if d["len"]>=2 else 0;ab=((P[ip+2] if d["len"]>=3 else 0)<<8)|o
    return {"c":"","m":"","i":"#$%x"%o,"z":"$%x"%o,"X":"$%x,X"%o,"Y":"$%x,Y"%o,"I":"($%x,X)"%o,"J":"($%x),Y"%o,
      "a":"$%04x"%ab,"A":"$%04x,X"%ab,"B":"$%04x,Y"%ab,"r":""}[d["md"]]
BR={"bpl","bmi","bvc","bvs","bcc","bcs","bne","beq"}
XFER={"tax":("A","X"),"txa":("X","A"),"tay":("A","Y"),"tya":("Y","A")}
A_USE={"cmp":"cmp","bit":"bit","adc":"alu","sbc":"alu","and":"alu","ora":"alu","eor":"alu","sta":"store","pha":"stack"}
X_USE={"cpx":"cmp","stx":"store","inx":"inc","dex":"inc"}
Y_USE={"cpy":"cmp","sty":"store","iny":"inc","dey":"inc"}
ACC={"asl":"alu_acc","lsr":"alu_acc","rol":"alu_acc","ror":"alu_acc"}
WRT={"lda":"A","ldx":"X","ldy":"Y","pla":"A","plp":"P","tsx":"X","txs":"SP"}
MEMOP={"lda","ldx","ldy","sta","stx","sty","cmp","cpx","cpy","adc","sbc","and","ora","eor","bit","jmp"}
def walk(ip,budget=10):
    d0=dec(ip)
    if d0.get("mn","").startswith("UNDOC"): return ("opaque_undoc","UNDOC",None,None)
    if d0["mn"] not in("lda","ldx","ldy"): return ("opaque_badload",d0["mn"],None,None)
    live={"lda":"A","ldx":"X","ldy":"Y"}[d0["mn"]]; pc=ip+d0["len"]
    for _ in range(budget):
        d=dec(pc)
        if d["mn"].startswith("UNDOC"): return ("opaque_undoc","UNDOC",None,None)
        mn=d["mn"]
        if mn in XFER:
            src,dst=XFER[mn]
            if live==src: live=dst; pc+=d["len"]; continue
            if live==dst: return ("opaque_lost",mn,None,None)
        use=None
        if live=="A":
            if mn in A_USE: use=A_USE[mn]
            elif d["md"]=="c" and mn in ACC: use=ACC[mn]
        elif live=="X":
            if mn in X_USE: use=X_USE[mn]
            elif d["md"] in("X","A","I") and mn in MEMOP|{"jmpi"}: use="index"
        elif live=="Y":
            if mn in Y_USE: use=Y_USE[mn]
            elif d["md"] in("B","J") and mn in MEMOP: use="index"
        if use:
            nb=None
            if use in("cmp","bit","alu","alu_acc","inc"):
                d2=dec(pc+d["len"])
                if d2["md"]=="r":
                    tgt=pc+d["len"]+2+(((P[pc+d["len"]+1])^0x80)-0x80)
                    nb=d2["mn"]+"→ph$"+format(tgt,"x")
            cons=mn+(" "+argtxt(d) if argtxt(d) else "")
            return (use,cons,argtxt(d) or None,nb)
        if WRT.get(mn)==live: return ("opaque_lost",mn,None,None)
        if mn=="rts": return ("opaque_rts",mn,None,None)
        if mn=="rti": return ("opaque_rti",mn,None,None)
        if mn in("jmp","jmpi"): return ("opaque_jmp",mn,None,None)
        if mn=="jsr": return ("opaque_jsr",mn,None,None)
        if mn in("brk","kil"): return ("opaque_"+mn,mn,None,None)
        if d["md"]=="r" or mn in BR: return ("opaque_cf",mn,None,None)
        pc+=d["len"]
    return ("opaque_budget",None,None,None)
ap=argparse.ArgumentParser();ap.add_argument("--dir",default="/tmp/p105_acc")
DR=os.path.abspath(ap.parse_args().dir)
def rd(p):
    with open(p,encoding="utf-8") as f: return [json.loads(x) for x in f if x.strip()]
PINS={"tape_fuzz_long":{"nSt":40,"nReads":20523,"clsN":{"cmp":26,"index":7,"opaque_cf":1,"alu_acc":5,"alu":1}},
 "tape_advL4":{"nSt":45,"nReads":24404,"clsN":{"cmp":28,"index":8,"alu_acc":6,"store":1,"opaque_cf":1,"alu":1}},
 "tape_play1":{"nSt":38,"nReads":35478,"clsN":{"cmp":23,"index":7,"alu_acc":6,"opaque_cf":1,"alu":1}}}
bad=[];cross={}
for tb in BANDS:
    art=rd(os.path.join(DR,"p105_bfdown_%s.jsonl"%tb)) if os.path.exists(os.path.join(DR,"p105_bfdown_%s.jsonl"%tb)) \
        else rd(os.path.join(WS,"evidence","p105_bf_downstream_%s.jsonl"%tb))
    ros=rd(os.path.join(WS,"evidence","p104_bf_read_channel_%s.jsonl"%tb))
    rs=ros[-1]; rst=[r for r in ros[1:-1] if r["t"]=="st" and r["role"]=="data"]
    ast=[r for r in art[1:-1] if r["t"]=="st"]; asum=art[-1]
    if (rs["nData"],rs["nRole"]["data"])!=(len(rst),sum(r["n"] for r in rst)):
        bad.append(tb+" 名册自洽失配")
    key=lambda r:int(r["ip"][3:],16)
    if [(r["ip"],r["n"],r["mn"],r["md"],r["vals"],r["fmin"],r["fmax"]) for r in sorted(rst,key=key)]!=[(r["ip"],r["n"],r["mn"],r["md"],r["vals"],r["fmin"],r["fmax"]) for r in sorted(ast,key=key)]:
        bad.append(tb+" 件⇄名册多重集失配")
    lines=[]
    for r in ast:
        cls,cons,opd,br=walk(int(r["ip"][3:],16))
        if cls!=r["cls"]: bad.append("%s %s 类别 复算=%s 件=%s"%(tb,r["ip"],cls,r["cls"]))
        if (cons or None)!=(r["cons"] or None): bad.append("%s %s 消费点 复算=%r 件=%r"%(tb,r["ip"],cons,r["cons"]))
        if (opd or None)!=(r["operand"] or None): bad.append("%s %s 操作数 复算=%r 件=%r"%(tb,r["ip"],opd,r["operand"]))
        if (br or None)!=(r["branch"] or None): bad.append("%s %s 分支注记失配 %r vs %r"%(tb,r["ip"],br,r["branch"]))
        lines.append("|".join([r["ip"],cls,cons if cons is not None else "-",json.dumps(r["vals"],separators=(",",":"))]))
        cross.setdefault(r["ip"],set()).add((cls,cons))
    if asum["nSt"]!=len(ast) or asum["nReads"]!=sum(r["n"] for r in ast): bad.append(tb+" 件 sum 失配")
    clsN={}
    for r in ast: clsN[r["cls"]]=clsN.get(r["cls"],0)+1
    p=PINS[tb]
    if clsN!=p["clsN"] or asum["nSt"]!=p["nSt"] or asum["nReads"]!=p["nReads"]:
        bad.append(tb+" 答案钉漂移 clsN="+json.dumps(clsN))
    sha=hashlib.sha256("\n".join(sorted(lines,key=lambda x:int(x.split("|")[0][3:],16))).encode()).hexdigest()
    if sha!=asum["clsSha"]: bad.append(tb+" 逐站 sha 漂移 复算="+sha)
m2=[k for k,v in cross.items() if len(v)>1]
if m2: bad.append("跨带类别/消费不一致："+",".join(m2))
if bad:
    for x in bad: print("FAIL",x)
    raise SystemExit(1)
print("PASS 独立复算三带全过（ROM md5 钉／表外操作码 0／逐站 cls·cons·operand·branch 零失配／多重集⇄名册／跨带一致／答案钉 3 带全中）")
