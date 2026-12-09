const fs=require("fs");
const W="C:/Zong/Code/retro-rewind/implementations/js/games/swashbuckler_js/workshop";
const dots=fs.readFileSync(W+"/tools/dots1.txt","utf8").split("\n").map(r=>r.trim()).filter(r=>r.length>0);
const DW=dots[0].length;
const disk=fs.readFileSync(W+"/_unzip_probe/Swashbuckler (19xx)(-).dsk");
function hiresIndex(y){return (y&7)*0x400+((y>>3)&7)*0x80+(y>>6)*0x28;}
const page=Buffer.alloc(8192);
for(let i=0;i<32;i++)disk.push?0:disk.copy(page,i*256,(112+i)*256,(112+i)*256+256);
const LITc=new Set(["W","B","O","G","M","w"]);
// per-row best shift search, then hue stats on aligned columns only
const hist=new Map();
let alignedRows=0, alignedCols=0;
for(let y=0;y<192;y++){
  const row=dots[2*y+4]?dots[2*y+4]:null; // by=4
  if(!row)continue;
  // decode disk row
  const base=hiresIndex(y);
  const dlit=new Uint8Array(280),dfl=new Uint8Array(280);
  for(let c=0;c<40;c++){const b=page[base+c];for(let k=0;k<7;k++){dlit[c*7+k]=(b>>k)&1;dfl[c*7+k]=(b>>7)&1;}}
  let bestSh=0,bestSc=-1;
  for(let sh=-3;sh<=3;sh++){
    let ag=0,tot=0;
    for(let x=0;x<280;x++){const dcol=18+2*x+sh;if(dcol<0||dcol>=DW)continue;
      const c=row[dcol];if(c==="?")continue;tot++;if((LITc.has(c)?1:0)===dlit[x])ag++;}
    const sc=tot?ag/tot:0;
    if(sc>bestSc){bestSc=sc;bestSh=sh;}
  }
  if(bestSc<0.93)continue; alignedRows++;
  for(let x=0;x<280;x++){
    const dcol=18+2*x+bestSh;if(dcol<0||dcol>=DW)continue;
    const c=row[dcol];if(c==="?")continue;
    if((LITc.has(c)?1:0)!==dlit[x])continue; // keep only agreeing pixels
    alignedCols++;
    const key=[x%4,dfl[x],dlit[x]].join(",");
    let m=hist.get(key);if(!m){m={};hist.set(key,m);}
    m[c]=(m[c]||0)+1;
  }
}
console.log("aligned rows",alignedRows,"cols",alignedCols);
for(const k of [...hist.keys()].sort((a,b)=>{const pa=a.split(",").map(Number),pb=b.split(",").map(Number);return pa[0]-pb[0]||pa[1]-pb[1]||pa[2]-pb[2];})){
  const m=hist.get(k),tot=Object.values(m).reduce((a,b)=>a+b,0);
  const top=Object.entries(m).sort((a,b)=>b[1]-a[1]).slice(0,4).map(e=>e[0]+":"+Math.round(100*e[1]/tot)+"%").join(" ");
  console.log("x%4="+k.split(",")[0],"flag="+k.split(",")[1],"lit="+k.split(",")[2],"n="+tot,"|",top);
}
