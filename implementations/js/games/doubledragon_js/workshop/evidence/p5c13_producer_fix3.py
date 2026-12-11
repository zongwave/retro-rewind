import io
p="/home/ft/wzong/workspace/src/games/implementations/js/games/doubledragon_js/workshop/tools/rowhandler_grid.js"
s=io.open(p,encoding="utf-8").read()
i=s.index("    case 12: {")
j=s.index("let breakFace=false;")
new = '''    case 12: {
      LDY(0x40); steps++;                                 /* $B0AB ldy #$40 */
      LDA(rdRam(0x0f)); steps++;                          /* $B0AD lda $0f */
      if(F.N){ LDY(0xc0); steps++; }                      /* $B0AF bpl：N=0 跳到 $B0B3，
                                                              只有负腿才执行 $B0B1 ldy #$c0 */
      break; }
    case 13: {
      LDY(0x40); steps++;                                 /* $B0BE ldy #$40 */
      LDA(rdRam(0x0f)); steps++;                          /* $B0C0 lda $0f */
      if(F.N){ steps++; }                                 /* $B0C2 bmi：负腿直接到 $B0B3 */
      else { LDY(0xc0); steps++;                          /* $B0C4 ldy #$c0（正腿）*/
        steps++; }                                        /* $B0C6 jmp $B0b3 */
      break; }
    case 14: {
      LDX(rdRam(0x12)); steps++;                          /* $B0C9 ldx $12 */
      LDY(rdRam(0x11)); steps++;                          /* $B0CB ldy $11 */
      LDA(0x40); steps++;                                 /* $B0CD lda #$40 */
      put(0x2b,F.A,"sta zp"); steps++;                    /* $B0CF sta $2b */
      LDA(rd((0x0077+F.X)&0xffff)); steps++;              /* $B0D1 lda $0077,X */
      F.C=1; steps++;                                     /* $B0D4 sec */
      SBC(rd((0x0077+F.Y)&0xffff)); steps++;              /* $B0D5 sbc $0077,Y */
      LDA(rd((0x0080+F.X)&0xffff)); steps++;              /* $B0D8 lda $0080,X（不动 C/V）*/
      SBC(rd((0x0080+F.Y)&0xffff)); steps++;              /* $B0DB sbc $0080,Y（借位链）*/
      steps++;                                            /* $B0DE bcc：C=0（有借位）跳到 $B0E4 */
      if(F.C){ LDA(0xc0); steps++;                        /* $B0E0 无借位（C=1）才落穿 */
        put(0x2b,F.A,"sta zp"); steps++; }                /* $B0E2 sta $2b */
      LDA(rdRam(0x2b)); steps++;                          /* $B0E4 lda $2b（读回刚写的那格）*/
      put((0x030f+F.Y)&0xffff,F.A,"sta abs,Y"); steps++;  /* $B0E6 sta $030f,Y（Y＝入口 $11）*/
      LDA(0x01); steps++;                                 /* $B0E9 lda #$01 */
      xtgt=0xb139; steps++; break; }                      /* $B0EB jmp $B139 */
    case 15: {
      LDX(rdRam(0x12)); steps++;                          /* $B0EE ldx $12 */
      LDA(rdRam(zpX(0x43))); steps++;                     /* $B0F0 lda $43,X */
      steps++;                                            /* $B0F2 bpl：非负跳到 $B0FA */
      if(F.N){ LDY(0x01); steps++;                        /* $B0F4 ldy #$01（负腿）*/
        LDA(rd((ptr()+F.Y)&0xffff)); steps++;             /* $B0F6 lda ($29),Y */
        put(zpX(0x43),F.A,"sta zp,X"); steps++; }         /* $B0F8 sta $43,X */
      LDA(0x02); steps++;                                 /* $B0FA lda #$02 */
      xtgt=0xb139; steps++; break; }                      /* $B0FC jmp $B139 */
    case 16: {
      LDX(rdRam(0x12)); steps++;                          /* $B0FF ldx $12 */
      LDA(rd((0x030f+F.X)&0xffff)); steps++;              /* $B101 lda $030f,X */
      F.C=0; steps++;                                     /* $B104 clc */
      ADC(0x80); steps++;                                 /* $B105 adc #$80 */
      put((0x030f+F.X)&0xffff,F.A,"sta abs,X"); steps++;  /* $B107 sta $030f,X（同格读回再写）*/
      LDA(0x01); steps++;                                 /* $B10A lda #$01 */
      xtgt=0xb139; steps++; break; }                      /* $B10C jmp $B139 */
    default: throw new Error("模型没有表项 "+ctx.k+" 的转写");
  }
  /* 表项 12/13 汇合到 $B0B3 的公共尾：tya / ldx $11 / sta $030f,X / lda #$01 / jmp $B139。
   * 于是 k13 的执行序列**跨出它自己的表项 span**、走的是 k12 的尾——本通道把这条
   * 跨表项续跑当作窗口内的普通续跑（$B0B3 在已证窗口里），机器与模型同口径。*/
  if(ctx.k===12||ctx.k===13){
    LDA(F.Y); steps++;                                    /* $B0B3 tya */
    LDX(rdRam(0x11)); steps++;                            /* $B0B4 ldx $11 */
    put((0x030f+F.X)&0xffff,F.A,"sta abs,X"); steps++;    /* $B0B6 sta $030f,X */
    LDA(0x01); steps++;                                   /* $B0B9 lda #$01 */
    xtgt=0xb139; steps++;                                 /* $B0BB jmp $B139 */
  }
  return done(ctx,ram,ram0,{steps,xtgt,adv:F.A,sp:ctx.sp&0xff,status:st(),stores});
}
'''
s=s[:i]+new+s[j+len("let breakFace=false;\n"):]
# done(): 去掉 x/y，去掉 ctx/ram0 未用参数保持签名即可
old_done = s[s.index("function done(ctx,ram,ram0,o){"):s.index("  return Object.assign({p29:ram[0x29]")]+ \
           "  return Object.assign({p29:ram[0x29],p2a:ram[0x2a],p2b:ram[0x2b],p2c:ram[0x2c],\n    x:0,y:0,wface},o); }\n"
new_done = ("function done(ctx,ram,ram0,o){\n"
            "  const wface=[]; for(let i=0;i<RAM_N;i++) if(ram[i]!==ram0[i]) wface.push(i);\n"
            "  return Object.assign({p29:ram[0x29],p2a:ram[0x2a],p2b:ram[0x2b],p2c:ram[0x2c],\n"
            "    wface},o); }\n")
assert s.count(old_done)==1, "done not found"
s=s.replace(old_done,new_done)
# 参照机 got 里去掉 x/y
s=s.replace("const got={steps,exit,xtgt,adv:cpu.a,status:cpu.status,sp:cpu.sp,wface,pcs,stores,\n    x:cpu.x,y:cpu.y,\n    p29:mem[0x29]","const got={steps,exit,xtgt,adv:cpu.a,status:cpu.status,sp:cpu.sp,wface,pcs,stores,\n    p29:mem[0x29]")
io.open(p,"w",encoding="utf-8").write(s)
print("ok")
