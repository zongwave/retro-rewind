
const DIFF = { easy:{blanks:36,name:"简单"}, medium:{blanks:46,name:"中等"},
               hard:{blanks:54,name:"困难"}, expert:{blanks:60,name:"专家"} };

function shuffle(a){ for(let i=a.length-1;i>0;i--){const j=(Math.random()*(i+1))|0;[a[i],a[j]]=[a[j],a[i]];} return a; }

// 随机生成一个完整终盘
function genFull(board){
  const order = shuffle([0,1,2,3,4,5,6,7,8]);
  const fill = (i)=>{
    if(i===81) return true;
    const r=(i/9)|0, c=i%9, box=((r/3)|0)*3+((c/3)|0);
    for(const v of order){
      let ok=true;
      for(let k=0;k<9;k++){
        if(board[r*9+k]===v || board[k*9+c]===v || board[((box/3)|0)*27+((box%3)|0)*3+((k/3)|0)*9+(k%3)]===v){ok=false;break;}
      }
      if(ok){ board[i]=v; if(fill(i+1)) return true; board[i]=0; }
    }
    return false;
  };
  fill(0);
}

// 解数：找到 limit 个解就停，返回解的个数
function countSolutions(board, limit){
  let count=0;
  const rec=()=>{
    if(count>=limit) return;
    // 找候选最少的空格 (MRV)
    let bi=-1,bc=Infinity,bmask;
    for(let i=0;i<81;i++){
      if(board[i]!==0) continue;
      const r=(i/9)|0,c=i%9,box=((r/3)|0)*3+((c/3)|0);
      let mask=0;
      for(let k=0;k<9;k++){
        const v=board[r*9+k]||board[k*9+c]||board[((box/3)|0)*27+((box%3)|0)*3+((k/3)|0)*9+(k%3)];
        if(v) mask|=1<<v;
      }
      let nm=0; for(let v=1;v<=9;v++) if(!(mask&(1<<v))) nm++;
      if(nm<bc){bc=nm;bi=i;bmask=mask; if(nm===1)break;}
    }
    if(bi===-1){count++;return;}
    for(let v=1;v<=9&&count<limit;v++){
      if(bmask&(1<<v)) continue;
      board[bi]=v; rec(); board[bi]=0;
    }
  };
  rec();
  return count;
}

function generatePuzzle(diffKey){
  const cfg=DIFF[diffKey];
  const sol=new Array(81).fill(0);
  genFull(sol);
  const puzzle=sol.slice();
  let blanks=0;
  for(const i of shuffle([...Array(81).keys()])){
    if(blanks>=cfg.blanks) break;
    if(puzzle[i]===0) continue;
    const v=puzzle[i]; puzzle[i]=0;
    if(countSolutions(puzzle.slice(),2)===1) blanks++;
    else puzzle[i]=v;
  }
  return {puzzle, solution:sol, blanks};
}



const b=new Array(81).fill(0);
genFull(b);
for(let r=0;r<9;r++){console.log(b.slice(r*9,r*9+9).join(' '));}
console.log('zeros:', b.filter(v=>v===0).length);
