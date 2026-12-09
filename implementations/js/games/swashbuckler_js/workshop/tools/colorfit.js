const fs=require("fs");
const W="C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop";
const dots=fs.readFileSync(W+"/tools/dots1.txt","utf8").split("\n").map(r=>r.trim()).filter(r=>r.length>0);
const DW=dots[0].length,DH=dots.length;
const disk=fs.readFileSync(W+"/_unzip_probe/Swashbuckler (19xx)(-).dsk");
function hiresIndex(y){return (y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28;}
const page=Buffer.alloc(8192);
for(let i=0;i<32;i++)disk.copy(page,i*256,(112+i)*256,(112+i)*256+256);
// ground truth pixel/flag grids
const lit=[],flag=[];
for(let y=0;y<192;y++){lit.push(new Uint8Array(280));flag.push(new Uint8Array(280));
  const base=hiresIndex(y);
  for(let c=0;c<40;c++){const b=page[base+c];const f=(b>>7)&1;
    for(let k=0;k<7;k++){lit[y][c*7+k]=(b>>k)&1;flag[y][c*7+k]=f;}}}
const LITc=new Set(["W","B","O","G","M","w"]);
function gifLit(dx,dy){const r=String.fromCharCode(65+((dy*37+13)%26));}
// fit: score = agreement of lit
function score(bx,by,sx){
  let agree=0,tot=0;
  for(let y=0;y<192;y+=2){const row=dots[Math.round(by+2*y)];if(!row)continue;
    for(let x=0;x<280;x+=3){const dcol=Math.round(bx+sx*x);if(dcol<0||dcol>=DW)continue;
      const c=row[dcol];if(c==="?"){continue;}
      const g=LITc.has(c)?1:0;tot++;if(g===lit[y][x])agree++;}}
  return tot?agree/tot:0;
}
let best={s:0};
for(let bx=4;bx<=30;bx+=1)for(let by=0;by<=5;by++)for(let s1000=1900;s1000<=2010;s1000+=5){
  const sc=score(bx,by,s1000/1000);
  if(sc>best.s)best={s:sc,bx,by,sx:s1000/1000};
}
console.log("align",JSON.stringify(best));
// refine around best
for(let bx=best.bx-2;bx<=best.bx+2;bx++)for(let s100=1900;s100<=2010;s100+=1){
  const sc=score(bx,best.by,s100/1000);if(sc>best.s)best={s:sc,bx,by:best.by,sx:s100/1000};}
console.log("refined",JSON.stringify(best));
// collect hue stats per (x%4, fl, fr, lit pattern)
const {bx,by,sx}=best;
for(let y=0;y<192;y++){const row=dots[Math.round(by+2*y)];if(!row)continue;
  for(let x=0;x<280;x++){const dcol=Math.round(bx+sx*x);if(dcol<1||dcol>=DW-1)continue;
    const c=row[dcol];
    const fl=flag[y][x];
    // flag of the *pair*: use byte of floor(x/7); pair context: fl of own byte + fr of next byte
    const bIdx=Math.floor(x/7), nextB=Math.min(39,bIdx+1);
    const base=hiresIndex(y);
    const myF=(page[base+bIdx]>>7)&1, nx=(page[base+nextB]>>7)&1;
    const key=[x%4===0?0:2, myF, nx, lit[y][x]].join(",");
  }}
// redo count map cleanly with hue distribution
const hist=new Map();
for(let y=0;y<192;y++){const row=dots[Math.round(by+2*y)];if(!row)continue;
  for(let x=0;x<280;x++){const dcol=Math.round(bx+sx*x);if(dcol<0||dcol>=DW)continue;
    const c=row[dcol];if(c==="?")continue;
    const bIdx=Math.floor(x/7), nx7=(page[hiresIndex(y)+Math.min(39,bIdx+1)]>>7)&1;
    const myF=(page[hiresIndex(y)+bIdx]>>7)&1;
    const key=[(x%4===0?0:2),myF,nx7,lit[y][x]].join(",");
    let m=hist.get(key);if(!m){m={};hist.set(key,m);}m[c]=(m[c]||0)+1;}}
const keys=[...hist.keys()].sort();
for(const k of keys){const m=hist.get(k);const tot=Object.values(m).reduce((a,b)=>a+b,0);
  const top=Object.entries(m).sort((a,b)=>b[1]-a[1]).slice(0,4).map(e=>e[0]+":"+Math.round(100*e[1]/tot)+"%").join(" ");
  console.log(k,"|",top);}
