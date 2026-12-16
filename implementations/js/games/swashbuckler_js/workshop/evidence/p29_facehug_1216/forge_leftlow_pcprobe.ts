// probe: count executed PCs during gameplay to locate the per-tick keyboard poll vs per-draw page swap.
import { makeSystem } from "/home/ft/wzong/workspace/retro-rewind/implementations/js/machines/apple2-golden/src/userver.ts";
import fs from "node:fs";
const DSK = "/home/ft/wzong/workspace/retro-rewind/archive/Swashbuckler_crack/Swashbuckler_crack).dsk";
async function main(){
  const sys = await makeSystem({disk:DSK,name:"swash"});
  const latch = sys.latch;
  if(!sys.parkTo(0x1b49,320_000_000)){console.error("park fail");process.exit(3);}
  sys.io.keyDown(0xce); sys.io.keyUp();
  const start=sys.cpu.getCycles(); let found=false;
  const onI=()=>{const pc=sys.cpu.getPC();
    if(pc===0x1b49||pc===0x1b4c){sys.io.keyDown(0xce);sys.io.keyUp();return false;}
    if(latch(0x9de)===0xff&&latch(0x9c2)===3){found=true;return true;}
    return false;};
  let g=0; while(!found&&(sys.cpu.getCycles()-start)<80_000_000&&g++<300000) sys.cpu.stepCyclesDebug(2_000_000,onI);
  console.error("found="+found);
  const A8Fmajor=0x0a8f;
  const cnt:Record<number,number>={}; let draws=0; let guard=0;
  const onInstr=(c:any)=>{
    const pc=c.getPC();
    if(pc===0x0a8f){ draws++; }
    cnt[pc]=(cnt[pc]||0)+1;
    return draws>=300;
  };
  g=0;
  // drive a few keys so the game consumes real input: send 'D' every ~20 draws (draw-driven) to keep moving
  let lastInjectAt=-999;
  g=0; while(draws<300&&g++<800000){
    sys.cpu.stepCyclesDebug(1_000_000,(c:any)=>{
      const pc=c.getPC();
      if(pc===0x0a8f){
        if(draws-lastInjectAt>=18){ sys.io.keyUp(); sys.io.keyDown(0xc4); lastInjectAt=draws; }
        draws++;
      }
      cnt[pc]=(cnt[pc]||0)+1;
      return draws>=300;
    });
  }
  console.error("draws="+draws);
  // summarize PCs around key regions
  const regions=[0x0a80,0x0c00];
  const sorted=Object.entries(cnt).map(([k,v])=>[parseInt(k),v]).sort((a,b)=>b[1]-a[1]);
  console.log("=== top 40 PCs ===");
  for(const [pc,v] of sorted.slice(0,40)) console.log("$"+pc.toString(16).padStart(4,"0"),v);
  console.log("=== region $0A80-$0A95 ===");
  for(let a=0x0a80;a<=0x0a95;a++){ if(cnt[a]) console.log("$"+a.toString(16),"draws?",a===0x0a8f?draws:"",cnt[a]); }
  console.log("=== region $0C00-$0C70 any PC ===");
  for(const [pc,v] of sorted){ if(pc>=0x0c00&&pc<=0x0c70) console.log("$"+pc.toString(16).padStart(4,"0"),v); }
}
main().catch(e=>{console.error("FATAL",e);process.exit(1);});
