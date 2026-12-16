// p28_forge.ts — golden "左低位贴脸" 状态锻造抓帧（真机 ROM 渲染）
//   1) boot + waitGameplay（idle tape：无键，走自然稳定帧）
//   2) 某 draw 的 $0A8F 入口钩子里，把左低位生物字段 poke 成"贴脸"（LCF=0x80, $08D3=$ED-2 即 da=2）
//   3) ROM 随后按 poke 后的内存渲染该帧 → 抓 $2000-$3FFF hires bin + 全渲染字段快照
// 用途：与 JS renderHires(同一 z) 逐字节 0/8192 对拍（P28 低位贴脸钳位 e2e）。
import { makeSystem } from "/home/ft/wzong/workspace/retro-rewind/implementations/js/machines/apple2-golden/src/userver.ts";
import fs from "node:fs";
const DSK = "/home/ft/wzong/workspace/retro-rewind/archive/Swashbuckler_crack/Swashbuckler_crack).dsk";
const FORGE_DRAW = process.env.P28_FORGE_DRAW ? parseInt(process.env.P28_FORGE_DRAW,10) : 10;
const MAXD = process.env.P28_MAXD ? parseInt(process.env.P28_MAXD,10) : 40;
async function main(){
  const sys = await makeSystem({disk:DSK,name:"swash"});
  const latch = sys.latch;
  const poke = (a:number,v:number)=>{ sys.mmu.write(a>>8,a&0xff,v&0xff); };
  if(!sys.parkTo(0x1b49,320_000_000)){console.error("park fail");process.exit(3);}
  sys.io.keyDown(0xce); sys.io.keyUp();
  const start=sys.cpu.getCycles(); let found=false;
  const onI=()=>{const pc=sys.cpu.getPC();
    if(pc===0x1b49||pc===0x1b4c){sys.io.keyDown(0xce);sys.io.keyUp();return false;}
    if(latch(0x9de)===0xff&&latch(0x9c2)===3){found=true;return true;}
    return false;};
  let g=0; while(!found&&(sys.cpu.getCycles()-start)<80_000_000&&g++<300000) sys.cpu.stepCyclesDebug(2_000_000,onI);
  console.error("waitGameplay found="+found);
  const trace:any[]=[]; let draw=0; let forged=false; let forgedAt=-1;
  let prevBefore:any=null;
  const onInstr=(c:any)=>{
    const pc=c.getPC();
    if(pc===0x0a8f){
      // 入口钩子（STA $EF 已执行，SPRITE 读在 JSR $430B 之后）——先定格"锻造前"看一眼，再 poke 贴脸字段
      prevBefore = {
        E8:latch(0xe8), ED:latch(0xed), E9:latch(0xe9),
        RDE:latch(0x8de), R08:latch(0x8d0), CD:latch(0x9cd), CD:latch(0x9cd), L9:latch(0x9d1), L08:latch(0x8d1),
        RCE:latch(0x9ce), R09:latch(0x9d2), R08b:latch(0x8d2),
        LCF:latch(0x9cf), L09b:latch(0x9d3), L08b:latch(0x8d3),
        DF:latch(0x9df), C5:latch(0x9c5), D5:latch(0x9d5), C3:latch(0x9c3),
        DE:latch(0x9de), C2:latch(0x9c2), n4:latch(0x4e),
      };
      if(!forged && draw===FORGE_DRAW){
        const ED=prevBefore.ED;
        const da=2;
        poke(0x09cf, 0x80);              // $09CF 左低位在场旗 bit7
        poke(0x08d3, (ED-da)&0xff);      // $08D3 = ED-2（贴脸距离 da=2）
        poke(0x09d3, 0x21);              // $09D3 = LLOW_A 姿态
        poke(0x09da, da);                // $08DA 距离快照一致
        forged=true; forgedAt=draw;
        console.error("FORGED at draw="+draw+" ED="+ED.toString(16)+" snake X="+((ED-da)&0xff).toString(16));
      }
      const z:any={
        f:draw, E8:latch(0xe8), ED:latch(0xed), E9:latch(0xe9),
        RDE:latch(0x8de), R08:latch(0x8d0), CD:latch(0x9cd), L9:latch(0x9d1), L08:latch(0x8d1),
        RCE:latch(0x9ce), R09:latch(0x9d2), R08b:latch(0x8d2),
        LCF:latch(0x9cf), L09b:latch(0x9d3), L08b:latch(0x8d3),
        DF:latch(0x9df), C5:latch(0x9c5), D5:latch(0x9d5), C3:latch(0x9c3),
        DE:latch(0x9de), C2:latch(0x9c2), C0:latch(0x9c0), C1:latch(0x9c1), n4:latch(0x4e),
        da:(latch(0xed)-latch(0x8d3))&0xff,
      };
      trace.push(z);
      draw++;
      return draw>=MAXD;
    }
    if(pc===0x0a94){
      // blit 之后（JSR $430B 已返回）；双页都落盘，判别页交换口径
      const fr=draw-1;
      if(fr>=FORGE_DRAW-1 && fr<=FORGE_DRAW+1){
        fs.mkdirSync("/tmp/p28_forge_hr",{recursive:true});
        const out=new Uint8Array(8192);
        for(let a=0x2000;a<0x4000;a++) out[a-0x2000]=latch(a);
        fs.writeFileSync("/tmp/p28_forge_hr/f"+String(fr).padStart(4,"0")+".p1.bin", Buffer.from(out));
        const out2=new Uint8Array(8192);
        for(let a=0x4000;a<0x6000;a++) out2[a-0x4000]=latch(a);
        fs.writeFileSync("/tmp/p28_forge_hr/f"+String(fr).padStart(4,"0")+".p2.bin", Buffer.from(out2));
      }
    }
    return false;
  };
  g=0; while(draw<MAXD&&g++<900000) sys.cpu.stepCyclesDebug(1_500_000,onInstr);
  fs.writeFileSync("/tmp/p28_forge_trace.json", JSON.stringify(trace));
  console.error("draws="+draw+" forgedAt="+forgedAt+" forged="+forged);
  // 摘要：钩子注入前后 5 帧的左低位字段
  for(const z of trace){
    console.error("f"+z.f,"LCF="+(z.LCF&0x80?1:0),"L08b="+z.L08b.toString(16),"da="+z.da,
      "L09b="+z.L09b.toString(16),"ED="+z.ED.toString(16),"E8="+z.E8.toString(16),
      "RDE="+z.RDE.toString(16),"R08="+z.R08.toString(16),"L08="+z.L08.toString(16),
      "R08b="+z.R08b.toString(16),"E9="+z.E9.toString(16),"C2="+z.C2,"C5="+z.C5,"D5="+z.D5);
  }
}
main().catch(e=>{console.error("FATAL",e);process.exit(1);});
