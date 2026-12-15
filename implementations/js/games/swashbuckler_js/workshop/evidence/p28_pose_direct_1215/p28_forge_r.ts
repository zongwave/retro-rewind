// p28_forge_r.ts — golden 右低位生物(0x1F/0x20)真渲染锻造抓帧（验证 P28 renderHires pose 直查修复覆盖右侧）
// 与 p28_forge.ts 同框架；只改 poke 目标到右低位字段（$09CE / $08D2 / $09D2），pos 取远端以免瞬间触发贴脸移除。
import { makeSystem } from "/home/ft/wzong/workspace/retro-rewind/implementations/js/machines/apple2-golden/src/userver.ts";
import fs from "node:fs";
const DSK = "/home/ft/wzong/workspace/retro-rewind/archive/Swashbuckler_crack/Swashbuckler_crack).dsk";
const FORGE_DRAW = process.env.P28_FORGE_DRAW ? parseInt(process.env.P28_FORGE_DRAW,10) : 12;
const MAXD = process.env.P28_MAXD ? parseInt(process.env.P28_MAXD,10) : 24;
const RPOSE = parseInt(process.env.P28_RPOSE||"0x1f",16);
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
  const trace:any[]=[]; let draw=0; let forged=false;
  const onInstr=(c:any)=>{
    const pc=c.getPC();
    if(pc===0x0a8f){
      if(!forged && draw===FORGE_DRAW){
        poke(0x09ce, 0x80);              // 右低位在场旗 bit7
        poke(0x09d2, RPOSE);             // 姿态 0x1F / 0x20
        poke(0x08d2, 0x20);              // pos = 0x20（远离玩家 $ED=0x10，避免贴脸移除）
        forged=true;
        console.error("FORGED right-low at draw="+draw+" pose="+RPOSE.toString(16)+" pos=0x20");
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
      const fr=draw-1;
      if(fr>=FORGE_DRAW-1 && fr<=FORGE_DRAW+2){
        fs.mkdirSync("/tmp/p28_forge_r_hr",{recursive:true});
        const out=new Uint8Array(8192);
        for(let a=0x2000;a<0x4000;a++) out[a-0x2000]=latch(a);
        fs.writeFileSync("/tmp/p28_forge_r_hr/f"+String(fr).padStart(4,"0")+"_p"+RPOSE.toString(16)+".p1.bin", Buffer.from(out));
      }
    }
    return false;
  };
  g=0; while(draw<MAXD&&g++<900000) sys.cpu.stepCyclesDebug(1_500_000,onInstr);
  fs.writeFileSync("/tmp/p28_forge_r_trace.json", JSON.stringify(trace));
  for(const z of trace){
    console.error("f"+z.f,"RCE="+(z.RCE&0x80?1:0),"R09b="+z.R09.toString(16),"R08b="+z.R08b.toString(16),
      "ED="+z.ED.toString(16),"E8="+z.E8.toString(16),"RDE="+z.RDE.toString(16),"R08="+z.R08.toString(16));
  }
}
main().catch(e=>{console.error("FATAL",e);process.exit(1);});
