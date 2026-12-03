
const DIFF = { easy:{blanks:36,name:"简单"}, medium:{blanks:46,name:"中等"},
               hard:{blanks:54,name:"困难"}, expert:{blanks:60,name:"专家"} };

function shuffle(a){ for(let i=a.length-1;i>0;i--){const j=(Math.random()*(i+1))|0;[a[i],a[j]]=[a[j],a[i]];} return a; }

// 随机生成一个完整终盘
function genFull(board){
  const order = shuffle([1,2,3,4,5,6,7,8,9]);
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
        if(board[r*9+k]) mask|=1<<board[r*9+k];
        if(board[k*9+c]) mask|=1<<board[k*9+c];
        const bi=((box/3)|0)*27+((box%3)|0)*3+((k/3)|0)*9+(k%3);
        if(board[bi]) mask|=1<<board[bi];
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
  const minBlank=diffKey==="expert"?56:(diffKey==="hard"?52:cfg.blanks);
  for(let attempt=0;attempt<30;attempt++){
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
    if(blanks>=minBlank) return {puzzle, solution:sol, blanks};
  }
  // 兜底：最后一次尝试
  const sol=new Array(81).fill(0);
  genFull(sol);
  const puzzle=sol.slice();
  for(const i of shuffle([...Array(81).keys()])){
    const v=puzzle[i]; puzzle[i]=0;
    if(countSolutions(puzzle.slice(),2)!==1) puzzle[i]=v;
  }
  return {puzzle, solution:sol, blanks: puzzle.filter(v=>v===0).length};
}



function valid(board){
  for(let r=0;r<9;r++){const s=new Set();for(let c=0;c<9;c++){const v=board[r*9+c];if(s.has(v))return {ok:false,msg:'row'};s.add(v);}}
  for(let c=0;c<9;c++){const s=new Set();for(let r=0;r<9;r++){const v=board[r*9+c];if(s.has(v))return {ok:false,msg:'col'};s.add(v);}}
  for(let br=0;br<3;br++)for(let bc=0;bc<3;bc++){const s=new Set();
    for(let r=br*3;r<br*3+3;r++)for(let c=bc*3;c<bc*3+3;c++){const v=board[r*9+c];if(s.has(v))return {ok:false,msg:'box'};s.add(v);}}
  return {ok:true};
}
const t0=Date.now();
for(const d of ['easy','medium','hard','expert']){
  let uniq=0,minB=99,maxB=0,worst=0;
  for(let t=0;t<40;t++){const t1=Date.now();
    const {puzzle,solution,blanks}=generatePuzzle(d);
    worst=Math.max(worst,Date.now()-t1); minB=Math.min(minB,blanks); maxB=Math.max(maxB,blanks);
    if(!valid(solution).ok||countSolutions(puzzle.slice(),2)!==1) uniq++;
  }
  console.log(d.padEnd(7),'blank '+minB+'..'+maxB,'target='+DIFF[d].blanks,'invalidOrNonUnique='+uniq,'worstMs='+worst);
}
console.log('total ms:',Date.now()-t0);
