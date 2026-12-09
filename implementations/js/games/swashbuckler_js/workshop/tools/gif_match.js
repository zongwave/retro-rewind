const fs=require("fs");
const W="C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop";
const dots=fs.readFileSync(W+"/tools/dots1.txt","utf8").split("\n").map(r=>r.trim()).filter(r=>r.length>0);
const DW=dots[0].length, DH=dots.length;
const disk=fs.readFileSync(W+"/_unzip_probe/Swashbuckler (19xx)(-).dsk");
function hiresPos(off){ // byte offset in page -> [line, col0]
  const y=((off&0x3FF)>>8)>>3 ? 0:0; // unused
  const seg=(off>>10)&3, b1=(off>>8)&3? 0:0;
  return null;
}
// line base per hiresIndex: base(y)=(y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28
const lineBase=new Array(192);
for(let y=0;y<192;y++) lineBase[y]=(y&7)*0x400+((y>>3)&7)*0x80+((y>>6)&1)*0x28;
const LIT=new Set(["W","B","O","G","M","w"]);
function grid(bx,by,strict){
  const rows=[];
  let mismatch=0, unknown=0;
  for(let y=0;y<192;y++){
    let bits=[];
    for(let x=0;x<280;x++){
      const c1=dots[by+2*y]?dots[by+2*y][bx+2*x]:"?";
      const c2=dots[by+2*y]?dots[by+2*y][bx+2*x+1]:"?";
      if(c1!==c2) mismatch++;
      if(c1==="?") unknown++;
      bits.push(LIT.has(c1)?1:0);
    }
    rows.push(bits);
  }
  return {rows,mismatch,unknown};
}
function pageBytes(g){
  const pg=new Uint8Array(8192);
  for(let y=0;y<192;y++){
    const base=lineBase[y];
    for(let gp=0;gp<40;gp++){
      let v=0;
      for(let i=0;i<7;i++) v|=(g.rows[y][7*gp+i]&1)<<i;
      pg[base+gp]=v;
    }
  }
  return pg;
}
function match(pg){
  let tot=0, exact=0, det=[];
  for(let k=0;k<32;k++){
    let best=1e9,bi=-1;
    for(let s=0;s<560;s++){
      let d=0;
      for(let j=0;j<256;j++){
        if(d>best)break;
        d+=(pg[k*256+j]^disk[s*256+j])&0x7F? bitcount(pg[k*256+j]^disk[s*256+j]):0;
      }
      if(d<best){best=d;bi=s;}
    }
    det.push([k,bi,best]); tot+=best; if(best===0)exact++;
  }
  return {tot,exact,det};
}
function bitcount(x){let c=0;while(x){c+=x&1;x>>=1;}return c;}
let best=null;
for(let bx=8;bx<=32;bx++) for(let by=0;by<=6;by++){
  const g=grid(bx,by);
  if(g.unknown>20000) continue;
  const m=match(pageBytes(g));
  const rec={bx,by,mis:g.mismatch,unk:g.unknown,tot:m.tot,ex:m.exact};
  if(!best||rec.tot<best.tot) best=rec;
  if(bx%4===0||rec.tot<5000) console.log(JSON.stringify(rec));
}
console.log("BEST",JSON.stringify(best));
