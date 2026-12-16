// diag5: per-tick golden recorder for P28 low-face e2e.
//  - At PC $0C13 (BIT $C000 keyboard poll) inject tape[tick]: one key per tick (consumed semantics).
//  - At PC $0A8F ($09D0 page-swap draw) capture full semantic fields + hires bin (optional window).
// Env: P28_TAPE=/tmp/p28_tapetick.json  P28_MAXD=760  P28_BIN_START / P28_BIN_END (draw window to dump bins)
import { makeSystem } from "/home/ft/wzong/workspace/retro-rewind/implementations/js/machines/apple2-golden/src/userver.ts";
import fs from "node:fs";
const DSK = "/home/ft/wzong/workspace/retro-rewind/archive/Swashbuckler_crack/Swashbuckler_crack).dsk";
const TAPE_FILE = process.env.P28_TAPE || "/tmp/p28_tapetick.json";
const MAXD = process.env.P28_MAXD ? parseInt(process.env.P28_MAXD,10) : 760;
const BS = process.env.P28_BIN_START ? parseInt(process.env.P28_BIN_START,10) : -1;
const BE = process.env.P28_BIN_END ? parseInt(process.env.P28_BIN_END,10) : -1;
async function main(){
  const tape = JSON.parse(fs.readFileSync(TAPE_FILE,"utf8"));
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
  console.error("waitGameplay found="+found);
  const trace:any[]=[]; let tick=0; let draw=0; let c16=0;
  const onInstr=(c:any)=>{
    const pc=c.getPC();
    if(pc===0x0c16){
      // after-previous-instr callback: PC==0c16 means BIT $C000 is NEXT instr; latch key now (one key/tick)
      const k=tick<tape.length?tape[tick]:""; if(k){sys.io.keyUp();sys.io.keyDown(keyCode(k));}
      tick++; c16++; return false;
    }
    if(pc===0x0a8f){
      const z:any={
        f:draw, E8:latch(0xe8), ED:latch(0xed), E9:latch(0xe9),
        C0:latch(0x9c0), C1:latch(0x9c1), C2:latch(0x9c2), DE:latch(0x9de),
        RDE:latch(0x8de), R08:latch(0x8d0), L9:latch(0x9d1), L08:latch(0x8d1),
        RCE:latch(0x9ce), R09:latch(0x9d2), R08b:latch(0x8d2),
        LCF:latch(0x9cf), L09b:latch(0x9d3), L08b:latch(0x8d3),
        C5:latch(0x9c5), D5:latch(0x9d5), n4:latch(0x4e), DA:latch(0x9da),
        C4:latch(0x9c4), C7:latch(0x9c7), C8:latch(0x9c8), C9:latch(0x9c9),
        tick, da:(latch(0xed)-latch(0x8d3))&0xff,
      };
      trace.push(z);
      if(BS>=0 && BE>=0 && draw>=BS && draw<=BE){
        const out=new Uint8Array(8192);
        for(let a=0x2000;a<0x4000;a++) out[a-0x2000]=latch(a);
        fs.mkdirSync("/tmp/p28_gold5_hr",{recursive:true});
        fs.writeFileSync("/tmp/p28_gold5_hr/f"+String(draw).padStart(4,"0")+".bin", Buffer.from(out));
      }
      draw++;
      return draw>=MAXD;
    }
    return false;
  };
  g=0; while(draw<MAXD&&g++<900000) sys.cpu.stepCyclesDebug(1_500_000,onInstr);
  fs.writeFileSync("/tmp/p28_gold5_trace.json", JSON.stringify(trace));
  console.error("gold ticks="+tick+" draws="+draw+" c16="+c16);
  const incl=trace.filter((x:any)=>(x.LCF&0x80));
  console.error("LCF-present draws: "+incl.length+(incl.length?" "+incl[0].f+" - "+incl[incl.length-1].f:""));
  const fh=trace.filter((x:any)=>((x.ED-x.L08b)&0xff)<=4&&(x.LCF&0x80));
  console.error("face-hug (da<=4,LCF): "+fh.length+(fh.length?" first f="+fh[0].f+" da="+fh[0].da:""));
}
function keyCode(k:string):number{const KEY:Record<string,number>={A:0xc1,D:0xc4,S:0xd3,L:0xcc,M:0xcd,I:0xc9,J:0xca,K:0xcb,N:0xce,SP:0xa0,RET:0x8d};const v=KEY[k];if(v===undefined)throw new Error("unmapped "+k);return v;}
main().catch(e=>{console.error("FATAL",e);process.exit(1);});
