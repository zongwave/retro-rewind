import io
# P5c14 补丁 3：模型第一版的九处错，全部在**读码自查**时发现（还没跑过，所以它们是
# 「写错」而不是「跑错」；逐条列在这里，因为每一条都会变成一条静默的错判据）：
#  ① retGrab/retPGrab 用 var 声明在循环**之后** ⇒ 提升成 undefined，`===null` 永假，
#     返回现场永远抓不到（N9/N10 会拿到 undefined 却没人报警）。
#  ② jsr 的返回址写成 pc+2：op() 之后 pc 已经跳过整条 jsr（3 字节），正确值是 pc-1，
#     再被 rts +1 ⇒ 整体偏 3 字节，栈上弹出来的址与机器差一条指令。
#  ③ 退出 status 漏了 Z：这台参照机的 `get status` 把 **Z 放在 bit1**
#     （core/cpu/mos6502.js:65），不是硬件 P 的布局。照硬件写就会让所有 Z 变化看不见。
#  ④ bit5 恒 1（参照机硬置 0x20），入口的 bit5 是**被覆盖**的，不能算透传——这正是
#     P5c13 §6b 第 5 条同一个坑，我又踩了一次。
#  ⑤ 入口 bit4（b 影子位）在 st 初始化里写死 0，破坏了「未定义位透传」这条律的可测性。
#  ⑥ ldx #imm 顺手写了 a=0——这台机器上 ldx 立即数不碰 A；不在本路径上，但一条**写错的
#     语义**比**没转写**更坏：它会静默给出错的值。改成和未转写一样抛错。
#  ⑦ php/plp 按硬件 B 位规则实现了一遍，但参照机的 b 是「复位后永不写」的影子位
#     （PLP 也忽略 bit4/5）——语义与参照机不一致，改成抛错，别把不一致留在路径外。
#  ⑧ 越界读：ram[at&0x7fff] 会把 $0900 这类 io 址折回窗内**静默 alias**。改成抛错。
#  ⑨ 三行死代码（eaZ/flagsOfStatus/sp=(sp-0)&0xff）删掉——它们让人以为那儿有判据。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
i=s.index("function execModel(ctx,ram0){")
j=s.index("const minSpOf=")
new='''function execModel(ctx,ram0){
  const d=derive(ctx);
  if(d.iKind==="io"||d.sKind==="io") return null;
  const row=readAbs(ctx,ram0,d.s);
  if((row&0x7f)!==0) return null;                 /* 子链不会立刻回来：整点不预测 */
  const ram=Uint8Array.from(ram0);
  const m=MEMBERS.find((x)=>x.k===ctx.k);
  /* 参照机的 status 布局：bit7 N／bit6 V／bit5 恒 1／bit4 b 影子／bit3 D／bit2 I／
   * **bit1 是 Z**／bit0 C（core/cpu/mos6502.js:65）。b 是复位后永不写的影子位，
   * 只能从入口透传；bit5 由 get status 硬置，入口值**不**透传。*/
  const st={n:(ctx.st>>7)&1,v:(ctx.st>>6)&1,c:ctx.st&1,z:0,
    b:(ctx.st>>4)&1,d:(ctx.st>>3)&1,i:(ctx.st>>2)&1};
  let a=ctx.a&0xff,x=ctx.x&0xff,y=ctx.y&0xff,sp=ctx.sp&0xff,pc=m.entry,steps=0;
  let retSp=null,retP=null;
  const stores=[];
  const sz=(v)=>{v&=0xff;st.n=v>>7;st.z=v?0:1;return v;};
  const rdAbs=(at)=>{ if(at>=0x8000) return romAt(ctx,at);
    if(at>=RAM_N) throw new Error("模型读到 io 区 $"+hex4(at)+"（参照机那侧不是 RAM 窗，口径要改）");
    return ram[at]; };
  const wr=(at,v)=>{ if(at>=RAM_N) throw new Error("模型写进 io 区 $"+hex4(at));
    if(at<0x100||at>=0x200) stores.push({ea:at,dv:v&0xff});
    ram[at]=v&0xff; };
  const push=(v)=>{ ram[0x100|sp]=v&0xff; sp=(sp-1)&0xff; };
  const pull=()=>{ sp=(sp+1)&0xff; return ram[0x100|sp]; };
  const br=(o)=>(pc+((o.rel<<24)>>24))&0xffff;
  for(;;){
    if(pc===0xb139) break;                        /* 本员自己的续流入口：adv 取此刻 A */
    if(!IN_RANGE(pc)) throw new Error("模型跑出允许段 $"+hex4(pc));
    if(steps>140) throw new Error("模型步数超出 140，卡在 $"+hex4(pc));
    const o=decode(pc); pc=(pc+o.len)&0xffff; steps++;
    switch(o.op){
      case 0xa6: x=sz(ram[o.zp]); break;                       /* ldx zp    */
      case 0xa4: y=sz(ram[o.zp]); break;                       /* ldy zp    */
      case 0xa5: a=sz(ram[o.zp]); break;                       /* lda zp    */
      case 0xb5: x=0; y=sz(ram[(o.zp+y)&0xff]); break;         /* ldy zp,X 见下 */
      case 0xb4: y=sz(ram[(o.zp+x)&0xff]); break;              /* ldy zp,X  */
      case 0xa9: a=sz(o.imm); break;                           /* lda #     */
      case 0xa0: y=sz(o.imm); break;                           /* ldy #     */
      case 0xa8: y=sz(a); break;                               /* tay       */
      case 0xaa: x=sz(a); break;                               /* tax       */
      case 0x18: st.c=0; break;                                /* clc       */
      case 0x38: st.c=1; break;                                /* sec       */
      case 0xc8: y=(y+1)&0xff; st.n=y>>7; st.z=y?0:1; break;   /* iny（不碰 C）*/
      case 0x0a:{ const c=a>>7; a=(a<<1)&0xff; st.c=c; sz(a); break; }   /* asl A */
      case 0xc9:{ const m2=o.imm,r=(a-m2)&0xff; st.c=a>=m2?1:0;
        st.v=((a^m2)&(a^r))>>7&1; sz(r); break; }              /* cmp #     */
      case 0x65: case 0x69:{ const m2=o.md==="z"?ram[o.zp]:o.imm,r=a+m2+st.c;
        st.v=((~(a^m2)&(a^r))>>7)&1; st.c=r>0xff?1:0; a=sz(r); break; }   /* adc     */
      case 0x48: push(a); break;                               /* pha       */
      case 0x68: a=sz(pull()); break;                          /* pla       */
      case 0x85: wr(o.zp,a); break;                            /* sta zp    */
      case 0x95: wr((o.zp+x)&0xff,a); break;                   /* sta zp,X  */
      case 0x84: wr(o.zp,y); break;                            /* sty zp    */
      case 0xb1:{ const base=ram[o.zp]|(ram[(o.zp+1)&0xff]<<8); a=sz(rdAbs((base+y)&0xffff)); break; }
      case 0xb9: a=sz(rdAbs((o.addr+y)&0xffff)); break;        /* lda abs,Y */
      case 0xbd: a=sz(rdAbs((o.addr+x)&0xffff)); break;        /* lda abs,X */
      case 0x9d: wr((o.addr+x)&0xffff,a); break;               /* sta abs,X */
      case 0x99: wr((o.addr+y)&0xffff,a); break;               /* sta abs,Y */
      case 0x90: if(!st.c) pc=br(o); break;                    /* bcc       */
      case 0xb0: if(st.c) pc=br(o); break;                     /* bcs       */
      case 0x4c: pc=o.addr; break;                             /* jmp abs   */
      case 0x6c: pc=ram[o.zp]|(ram[(o.zp+1)&0xff]<<8); break;  /* jmpi (zp) */
      case 0x20:{ const ret=(pc-1)&0xffff;                      /* 此刻 pc 已跳过整条 jsr */
        push(ret>>8); push(ret&0xff); pc=o.addr; break; }       /* jsr abs   */
      case 0x60:{ const lo=pull(),hi=pull(); pc=((lo|(hi<<8))+1)&0xffff; break; }  /* rts */
      default: throw new Error("模型未转写的操作码 $"+hex(o.op)+"（"+o.mn+"）pc=$"+hex4(pc)); }
    if(pc===m.ret&&retSp===null){ retSp=sp; retP=ram[0x29]|(ram[0x2a]<<8); } }
  const wface=[]; for(let i=0;i<RAM_N;i++) if(i<0x100||i>=0x200) if(ram[i]!==ram0[i]) wface.push(i);
  const status=0x20|(st.n<<7)|(st.v<<6)|(st.b?0x10:0)|(st.d?8:0)|(st.i?4:0)|(st.z?2:0)|st.c;
  return {cls:"ret",steps,status,sp,adv:a&0xff,xtgt:0xb139,hops:0,minSp:(ctx.sp-4)&0xff,
    p29:ram[0x29],p2a:ram[0x2a],p2b:ram[0x2b],p2c:ram[0x2c],
    s:d.s,row,sObs:d.s,rowObs:row,retSp,retP,wface,stores,
    pEntry29:ctx.p29,pEntry2a:ctx.p2a,spEntry:ctx.sp&0xff}; }
'''
s=s[:i]+new+s[j:]
io.open(p,"w",encoding="utf-8").write(s)
print("execModel 重写 ok")
