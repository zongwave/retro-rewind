const fs=require("fs");
const W="C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop";
const dots=fs.readFileSync(W+"/tools/dots1.txt","utf8").split("\n").map(r=>r.trim()).filter(r=>r.length>0);
const disk=fs.readFileSync(W+"/_unzip_probe/Swashbuckler (19xx)(-).dsk");
const LIT=new Set(["W","B","O","G","M","w"]);
function lineBytes(bx,by,y){
  const out=[];
  for(let gp=0;gp<40;gp++){
    let v=0;
    for(let i=0;i<7;i++){
      const c=dots[by+2*y][bx+2*(7*gp+i)];
      v|=(LIT.has(c)?1:0)<<i;
    }
    out.push(v);
  }
  return out;
}
const DW=560*256;
const dmask=new Uint8Array(DW);
for(let i=0;i<DW;i++) dmask[i]=disk[i]&0x7F;
let wins=new Map();
for(let off=0;off<DW-8;off++){
  let key="";
  for(let j=0;j<8;j++) key+=dmask[off+j].toString(16).padStart(2,"0");
  if(!wins.has(key)) wins.set(key,[]);
  wins.get(key).push(off);
}
for(const bx of [20,17,3]){
  const by=3;
  let hits8=0,cnt=0; let sample=[];
  for(let y=0;y<192;y++){
    const lb=lineBytes(bx,by,y);
    let key8="";for(let j=0;j<8;j++)key8+=lb[j].toString(16).padStart(2,"0");
    cnt++;
    if(wins.has(key8)){hits8++; if(sample.length<8) sample.push([y,wins.get(key8).slice(0,2)]);}
  }
  console.log("bx="+bx,"by="+by,"8Bhit rows:",hits8,"/",cnt,JSON.stringify(sample));
}
