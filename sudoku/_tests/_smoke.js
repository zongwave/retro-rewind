
class KL{constructor(){this.s=new Set();}add(...a){a.forEach(x=>this.s.add(x));}remove(...a){a.forEach(x=>this.s.delete(x));}toggle(c,f){if(f===undefined)f=!this.s.has(c);f?this.s.add(c):this.s.delete(c);return f;}has(c){return this.s.has(c);}}
class El{
  constructor(tag){this.tag=tag;this.children=[];this.classList=new KL();this.listeners={};
    this.textContent="";this.innerHTML="";this.style={};this.dataset={};this.value="";this.checked=false;
    this.offsetWidth=0;this.parent=null;}
  appendChild(c){this.children.push(c);c.parent=this;return c;}
  setAttribute(k,v){this.dataset[k]=v;}
  remove(){}
  addEventListener(t,f){(this.listeners[t]=this.listeners[t]||[]).push(f);}
  dispatch(t,ev){for(const f of this.listeners[t]||[])f(ev||{});}
}
const elems={};
const document={
  createElement:t=>new El(t),
  getElementById:id=>{ if(!elems[id]){elems[id]=new El('div');elems[id].id=id;} return elems[id];},
  addEventListener:()=>{},
  activeElement:{tagName:'BODY'},
};
const storage=new Map();
const localStorage={getItem:k=>storage.has(k)?storage.get(k):null,setItem:(k,v)=>storage.set(k,String(v)),removeItem:k=>storage.delete(k)};
const confirm=()=>true;
const _timers=[]; let _t=0;
function setInterval(f,ms){_timers.push(f);return _t++;}
function clearInterval(x){}
const window={addEventListener:()=>{}};
const _rt=[]; function setTimeout(f,ms){_rt.push(f);return _rt.length;}
let bootErr='';

// 预设难度选择器默认值（模拟真实页面 <option value="medium" selected>）
elems['difficulty']=new El('select'); elems['difficulty'].value='medium';
elems['conflicts']=new El('input'); elems['conflicts'].checked=true;
try{ (new Function('document','localStorage','confirm','window','setInterval','clearInterval','setTimeout', `"use strict";
/* ================= 数独核心 ================= */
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

/* ================= 状态 ================= */
const S={ difficulty:"medium", puzzle:[], solution:[], board:[], marks:[], // marks[i] = Set of pencil digits
          given:[], selected:0, pencilMode:false, undo:[], redo:[],
          mistakes:0, startTs:0, timerId:null, solved:false, lock:false };

/* ================= DOM helpers ================= */
const $=id=>document.getElementById(id);
const boardEl=$("board"), msgEl=$("msg"), toastEl=$("toast");
let toastTimer=null;
function toast(t){ toastEl.textContent=t; toastEl.classList.add("show");
  clearTimeout(toastTimer); toastTimer=setTimeout(()=>toastEl.classList.remove("show"),1900); }
function setMsg(t){ msgEl.textContent=t; }
function fmtTime(sec){ sec=Math.max(0,Math.floor(sec));
  return String((sec/60)|0).padStart(2,"0")+":"+String(sec%60).padStart(2,"0"); }

/* ================= 渲染 ================= */
function buildBoard(){
  boardEl.innerHTML="";
  for(let r=0;r<9;r++){
    const tr=document.createElement("tr");
    for(let c=0;c<9;c++){
      const td=document.createElement("td");
      td.setAttribute("data-i",r*9+c);
      if(c%3===2&&c!==8) td.classList.add("b3");
      if(r%3===2&&r!==8) td.classList.add("b6");
      td.addEventListener("click",()=>select(r*9+c,true));
      if((r*9+c)===S.selected) td.classList.add("sel");
      tr.appendChild(td);
    }
    boardEl.appendChild(tr);
  }
  // 数字键盘
  const pad=$("pad"); pad.innerHTML="";
  for(let n=1;n<=9;n++){
    const b=document.createElement("button");
    b.textContent=n; b.addEventListener("click",()=>inputDigit(n));
    pad.appendChild(b);
  }
  const clr=document.createElement("button");
  clr.textContent="⌫"; clr.classList.add("clear");
  clr.addEventListener("click",()=>inputDigit(0));
  pad.appendChild(clr);
}

function render(){
  const tds=boardEl.children;
  const sameVal=S.board[S.selected];
  const selR=(S.selected/9)|0, selC=S.selected%9, selBox=((selR/3)|0)*3+((selC/3)|0);
  let found=false;
  for(let i=0;i<81;i++){
    const td=tds[(i/9)|0].children[i%9];
    const r=(i/9)|0,c=i%9,box=((r/3)|0)*3+((c/3)|0);
    td.className="";
    if(i%3===2&&c!==8) td.classList.add("b3");
    if(r%3===2&&r!==8) td.classList.add("b6");
    if(i===S.selected){ td.classList.add("sel"); found=true; }
    else{
      if(S.board[i]===sameVal && S.board[i]!==0) td.classList.add("same");
      if(r===selR||c===selC||box===selBox) td.classList.add("zone");
    }
    // 冲突
    if(S.conflicts && S.board[i]!==0 && !S.given[i]){
      const r2=(i/9)|0,c2=i%9,box2=((r2/3)|0)*3+((c2/3)|0);
      let bad=false;
      for(let k=0;k<9&&!bad;k++){
        if(k!==c2 && S.board[r2*9+k]===S.board[i]) bad=true;
        if(k!==r2 && S.board[k*9+c2]===S.board[i]) bad=true;
        const bx=((box2/3)|0)*27+((box2%3)|0)*3+((k/3)|0)*9+(k%3);
        if(bx!==i && S.board[bx]===S.board[i]) bad=true;
      }
      if(bad) td.classList.add("conflict");
    }
    // 内容
    const marks=S.marks[i];
    if(S.board[i]!==0){
      td.textContent=S.board[i];
      if(S.given[i]) td.classList.add("given");
      if(S.solved && !S.given[i] && S.moveFlash===i) td.classList.add("solved-flash");
    } else if(marks && marks.size){
      td.innerHTML=""; td.appendChild(pencilSpan(marks));
    } else td.textContent="";
  }
  if(!found && S.selected>=0 && S.selected<81){ tds[selR].children[selC].classList.add("sel"); }
  $("timer").textContent=fmtTime(S.solved?0:((Date.now()-S.startTs)/1000));
  $("mistake").textContent=S.mistakes;
}

function pencilSpan(set){
  const p=document.createElement("div"); p.className="pencil";
  for(let n=1;n<=9;n++){
    const s=document.createElement("span");
    s.textContent=set.has(n)?n:"";
    p.appendChild(s);
  }
  return p;
}

/* ================= 操作 ================= */
function select(i,manual){
  if(S.lock||S.solved) return;
  if(manual){
    if(i===S.selected) return;
  }
  S.selected=i; render();
}
function pushHistory(){
  S.undo.push(JSON.stringify({board:S.board.slice(), marks:S.marks.map(m=>m?[...m]:null), selected:S.selected, mistakes:S.mistakes}));
  if(S.undo.length>200) S.undo.shift();
  S.redo.length=0;
}
function undo(){
  if(S.lock||S.solved) return;
  if(!S.undo.length){ toast("没有可撤销的操作"); return; }
  S.redo.push(JSON.stringify({board:S.board.slice(), marks:S.marks.map(m=>m?[...m]:null), selected:S.selected, mistakes:S.mistakes}));
  const st=JSON.parse(S.undo.pop());
  applySnapshot(st); render();
}
function redo(){
  if(S.lock||S.solved) return;
  if(!S.redo.length){ toast("没有可重做的操作"); return; }
  pushHistory();
  const st=JSON.parse(S.redo.pop());
  applySnapshot(st); render();
}
function applySnapshot(st){
  S.board=st.board; S.marks=st.marks.map(m=>m?new Set(m):null);
  S.selected=st.selected; S.mistakes=st.mistakes;
}
function inputDigit(n){
  if(S.lock||S.solved) return;
  if(S.selected<0) return;
  const i=S.selected;
  if(S.given[i]){ toast("这是题目给定的数字"); return; }
  if(n===0){ // 擦除
    if(S.board[i]===0 && (!S.marks[i]||S.marks[i].size===0)) return;
    pushHistory();
    S.board[i]=0; if(S.marks[i])S.marks[i].clear();
    render(); return;
  }
  if(S.pencilMode){
    pushHistory();
    if(!S.marks[i]) S.marks[i]=new Set();
    if(S.marks[i].has(n)) S.marks[i].delete(n); else {
      if(S.marks[i].size>=4&&!S.marks[i].has(n)){toast("笔记最多 4 个候选");S.marks[i]=new Set([...S.marks[i]].slice(-3)); S.marks[i].add(n);}
      else S.marks[i].add(n);
    }
    S.board[i]=0;
    render(); return;
  }
  // 正常填写
  pushHistory();
  S.board[i]=n; if(S.marks[i])S.marks[i].clear();
  const was=MistakeAt(i);
  if(was) S.mistakes++;
  render();
  if(!was && boardComplete()) finishWin();
}
function MistakeAt(i){
  return S.board[i]!==S.solution[i];
}
function boardComplete(){ return S.board.every((v,j)=>v===S.solution[j]); }

/* ================= 胜利 / 提示 / 检查 / 求解 ================= */
function finishWin(){
  clearInterval(S.timerId); S.timerId=null;
  S.solved=true; S.lock=false;
  // 更新最佳成绩
  const el=(Date.now()-S.startTs)/1000;
  const bests=JSON.parse(localStorage.getItem("sudoku.bests")||"{}");
  const key=S.difficulty;
  if(!bests[key]||el<bests[key]){ bests[key]=el; localStorage.setItem("sudoku.bests",JSON.stringify(bests)); }
  render();
  setMsg("🎉 恭喜完成！用时 "+fmtTime(el)+"，错误 "+S.mistakes+" 次"
    +(bests[key]<=el?"（新纪录！）":"（最佳 "+fmtTime(bests[key])+"）"));
  localStorage.removeItem("sudoku.state");
  toast("🎉 完成！");
  // 胜利动画
  let k=0; const tds=boardEl.children;
  const anim=setInterval(()=>{
    if(k>=81){clearInterval(anim);return;}
    if(!S.given[k]) tds[(k/9)|0].children[k%9].classList.add("solved-flash");
    k++;
  },12);
}
function hint(){
  if(S.lock||S.solved) return;
  // 找一个空白（或错填）格子提示到正确答案
  const empties=[];
  for(let i=0;i<81;i++) if(!S.given[i] && (S.board[i]===0||S.board[i]!==S.solution[i])) empties.push(i);
  if(!empties.length){ toast("没有需要提示的格子"); return; }
  const i=empties[(Math.random()*empties.length)|0];
  pushHistory();
  S.board[i]=S.solution[i]; if(S.marks[i])S.marks[i].clear();
  S.moveFlash=i;
  const td=boardEl.children[(i/9)|0].children[i%9];
  td.classList.remove("solved-flash");
  void td.offsetWidth;
  td.classList.add("hint-cell"); S.moveFlash=i;
  setTimeout(()=>{S.moveFlash=null;render();},1600);
  render();
  toast("已提示一格");
}
function check(){
  if(S.lock||S.solved) return;
  const wrong=[];
  for(let i=0;i<81;i++) if(S.board[i]!==0 && S.board[i]!==S.solution[i]) wrong.push(i);
  if(wrong.length) toast("有 "+wrong.length+" 格填错了");
  else {
    if(boardComplete()) finishWin();
    else toast("目前没有明显错误，继续加油");
  }
}
function toggleSolve(){
  if(S.solving){ cancelSolve(); return; }
  if(S.solved){ toast("本局已完成，请开新游戏"); return; }
  if(!confirm("用动画演示求解过程？")) return;
  S.solving=true; S.lock=true;
  S.solveWork=S.board.slice(); S.solveStack=[];
  setMsg("⚡ 求解演示中…(可点 ⚡ 停止)");
  solveStep();
}
function solveStep(){
  if(!S.solving) return;
  const b=S.solveWork;
  if(S.solveStack.length===0){ // 找候选最少
    let bi=-1,bc=10,mask;
    for(let i=0;i<81;i++){
      if(b[i])continue;
      const r=(i/9)|0,c=i%9,box=((r/3)|0)*3+((c/3)|0);
      let m=0;
      for(let k=0;k<9;k++){
        if(b[r*9+k]) m|=1<<b[r*9+k];
        if(b[k*9+c]) m|=1<<b[k*9+c];
        const bi=((box/3)|0)*27+((box%3)|0)*3+((k/3)|0)*9+(k%3);
        if(b[bi]) m|=1<<b[bi];
      }
      let nm=0;for(let v=1;v<=9;v++)if(!(m&(1<<v)))nm++;
      if(nm<bc){bc=nm;bi=i;mask=m;}
    }
    if(bi===-1){ // solved
      S.solveWork=b;
      S.solving=false; S.lock=false; S.solved=true;
      S.board=S.solveWork.slice();
      for(let i=0;i<81;i++){ if(!S.given[i]){ S.moveFlash=i; break; } }
      setMsg("⚡ 求解完成");
      localStorage.removeItem("sudoku.state");
      // flash
      let k=0; const ident=setInterval(()=>{
        if(k>=81){clearInterval(ident);render();return;}
        if(!S.given[k]){S.moveFlash=k;}
        k++; render();
      },8);
      S.solving=false; S.lock=false;
      return;
    }
    S.solveStack.push({i:bi,vs:[]});
  }
  const top=S.solveStack[S.solveStack.length-1];
  if(top){
    // 找下一个可用候选
    let placed=false;
    for(let v=1;v<=9;v++){
      if(top.vs.includes(v)) continue;
      if(validPlace(b,top.i,v)){ b[top.i]=v; top.vs.push(v); placed=true; break; }
    }
    if(!placed){ b[top.i]=0; S.solveStack.pop(); }
  }
  // 每 4 步渲染一次，加速动画
  S.solveStepCount=(S.solveStepCount||0)+1;
  if(S.solveStepCount%5===0){
    S.board=b.slice();
    render();
    setTimeout(solveStep, 6);
  } else setTimeout(solveStep,1);
}
function validPlace(b,i,v){
  const r=(i/9)|0,c=i%9,box=((r/3)|0)*3+((c/3)|0);
  for(let k=0;k<9;k++){
    if(k!==c&&b[r*9+k]===v)return false;
    if(k!==r&&b[k*9+c]===v)return false;
    const bx=((box/3)|0)*27+((box%3)|0)*3+((k/3)|0)*9+(k%3);
    if(bx!==i&&b[bx]===v)return false;
  }
  return true;
}
function cancelSolve(){
  S.solving=false; S.lock=false; S.solveWork=null; S.solveStack.length=0;
  render(); setMsg("");
}

/* ================= 新游戏 / 恢复 ================= */
function newGame(){
  const d=$("difficulty").value;
  clearInterval(S.timerId); S.timerId=null;
  const {puzzle,solution,blanks}=generatePuzzle(d);
  S.difficulty=d; S.puzzle=puzzle; S.solution=solution;
  S.board=puzzle.slice(); S.marks=new Array(81).fill(null);
  S.given=puzzle.map(v=>v!==0); S.selected=-1;
  S.undo.length=0; S.redo.length=0; S.mistakes=0; S.solved=false; S.lock=false; S.solving=false;
  S.startTs=Date.now();
  S.timerId=setInterval(()=>render(),1000);
  $("difLabel").textContent=DIFF[d].name;
  setMsg("");
  $("btnResume").style.display="none";
  try{ localStorage.removeItem("sudoku.state"); }catch(e){}
  // 存状态
  saveState();
  render();
  toast("新游戏 · "+DIFF[d].name+"（空 "+(blanks)+" 格）");
}
function saveState(){
  try{
    localStorage.setItem("sudoku.state",JSON.stringify({
      difficulty:S.difficulty, puzzle:S.puzzle, solution:S.solution,
      board:S.board, marks:S.marks.map(m=>m?[...m]:null), given:S.given,
      selected:S.selected, mistakes:S.mistakes, startTs:S.startTs, elapsed:(Date.now()-S.startTs)/1000
    }));
  }catch(e){}
}
function hasSaved(){
  try{ return !!localStorage.getItem("sudoku.state"); }catch(e){ return false; }
}
function resumeGame(){
  try{
    const st=JSON.parse(localStorage.getItem("sudoku.state"));
    if(!st) return;
    S.difficulty=st.difficulty||"medium";
    S.puzzle=st.puzzle; S.solution=st.solution; S.board=st.board;
    S.marks=(st.marks||[]).map(m=>m?new Set(m):null);
    S.given=st.given; S.selected=st.selected||0;
    S.mistakes=st.mistakes||0; S.solved=false; S.lock=false; S.solving=false;
    S.undo.length=0; S.redo.length=0;
    S.startTs=Date.now()-(st.elapsed||0)*1000;
    clearInterval(S.timerId);
    S.timerId=setInterval(()=>render(),1000);
    $("difficulty").value=S.difficulty;
    $("difLabel").textContent=DIFF[S.difficulty].name;
    $("btnResume").style.display="none";
    setMsg("已恢复上次进度");
    render();
  }catch(e){$("btnResume").style.display="none";}
}

/* ================= 键盘 ================= */
document.addEventListener("keydown",(e)=>{
  if(["INPUT","SELECT","TEXTAREA"].includes(document.activeElement.tagName)) return;
  let handled=true;
  const i=S.selected;
  switch(e.key){
    case "ArrowUp": if(i>-1){S.selected=((i/9)|0)>0?i-9:i;render();} break;
    case "ArrowDown": if(i>-1){S.selected=((i/9)|0)<8?i+9:i;render();} break;
    case "ArrowLeft": if(i>-1){S.selected=(i%9)>0?i-1:i;render();} break;
    case "ArrowRight": if(i>-1){S.selected=(i%9)<8?i+1:i;render();} break;
    case "1":case "2":case "3":case "4":case "5":
    case "6":case "7":case "8":case "9": inputDigit(+e.key); break;
    case "0": case "Delete": case "Backspace": inputDigit(0); break;
    case "p": case "P": togglePencil(); break;
    case "h": case "H": hint(); break;
    case "u": case "U": undo(); break;
    case "r": case "R": redo(); break;
    case "n": case "N": newGame(); break;
    default: handled=false;
  }
  if(handled) e.preventDefault();
});
function togglePencil(){
  S.pencilMode=!S.pencilMode;
  $("btnPencil").classList.toggle("active",S.pencilMode);
  toast(S.pencilMode?"✏ 笔记模式开启（数字写入候选）":"✏ 笔记模式关闭");
}
function toggleConflicts(){
  const c=$("conflicts");
  if(c.checked){ render(); }else{ render(); }
  render();
}

/* ================= 事件绑定 ================= */
$("btnNew").addEventListener("click",newGame);
$("btnUndo").addEventListener("click",undo);
$("btnRedo").addEventListener("click",redo);
$("btnErase").addEventListener("click",()=>inputDigit(0));
$("btnPencil").addEventListener("click",togglePencil);
$("btnHint").addEventListener("click",hint);
$("btnCheck").addEventListener("click",check);
$("btnSolve").addEventListener("click",toggleSolve);
$("difficulty").addEventListener("change",()=>{
  if(S.puzzle.length){ toast("左侧"+"↻ 新游戏 以更换难度"); }
});
$("btnResume").addEventListener("click",resumeGame);
$("conflicts").addEventListener("change",render);
window.addEventListener("beforeunload",saveState);
setInterval(saveState,5000); // 自动存档

/* ================= 启动 ================= */
buildBoard();
if(hasSaved() && confirm("检测到上次未完成的进度，是否继续？")){
  resumeGame();
}else{
  newGame();
}`))(
  document,localStorage,confirm,window,setInterval,clearInterval,setTimeout); }
catch(e){ bootErr=e.stack; }

const btn=(id,ev)=>{const el=elems[id]; if(ev!==undefined)el.value=ev; el.dispatch('click');};
const cells=()=>elems['board'].children.map(tr=>(tr.children||[]).map(td=>td.textContent===""?0:+td.textContent));
function btnDigit(n){elems['pad'].children[n-1].dispatch('click');}
function selectCell(i){elems['board'].children[(i/9)|0].children[i%9].dispatch('click');}

function run(){
  const results=[];
  for(const dd of ['easy','medium','hard','expert']){
    elems['difficulty'].value=dd; btn('btnNew');
    const nums=cells().flat();
    const zeros=nums.filter(v=>v===0).length;
    const need = dd==='expert'?56 : dd==='hard'?53 : dd==='easy'?36:46;
    if(!elems['board'].children.length) throw new Error(dd+' board 未构建');
    if(zeros<need) throw new Error(dd+' 空位过少: '+zeros+'<'+need);
    if(nums.some(v=>v<0||v>9)) throw new Error(dd+' 非法数字');
    const blank=nums.findIndex(v=>v===0);
    selectCell(blank);
    if(elems['board'].children[(blank/9)|0].children[blank%9].classList.has('sel')===false) throw new Error('选中高亮未生效');
    // 笔记模式
    btn('btnPencil');
    btnDigit(1); btnDigit(2); btnDigit(2); // 1,2,再点2应取消2
    let ptd=elems['board'].children[(blank/9)|0].children[blank%9];
    const p1=ptd.children[0].children.map(s=>s.textContent).join('');
    btn('btnPencil');
    if(p1!=='1') throw new Error('笔记状态错误 '+p1);
    // 填一个数字（大概率与答案不同）=> 错误计数
    const wasMistakes=+elems['mistake'].textContent;
    btnDigit(3);
    const afterFill=nums=>cells().flat();
    selectCell(blank);
    btnDigit(3);
    let m=+elems['mistake'].textContent;
    // 撤销两次(一次填3 -> 空? 其实第一次填3也算了错)
    btn('btnUndo');
    const a1=cells().flat()[blank];
    btn('btnUndo');
    const a2=cells().flat()[blank];
    if(a2!==0) throw new Error('两次撤销后应为空, got '+a2);
    btn('btnRedo');
    if(cells().flat()[blank]===0) throw new Error('重做失败');
    btn('btnUndo');btn('btnUndo');
    // 提示
    selectCell(blank);
    btn('btnHint');
    const hv=cells().flat()[blank];
    if(hv===0){ throw new Error('提示没填'); }
    results.push(dd+': blanks='+zeros+', sol=|S.solution|, mistakes_after2bad='+m+', hint_ok');
  }
  return results;
}
try{
  const r=run(); console.log(r.join('\n'));
  console.log('boot errors:', bootErr.split('\\n')[0]||'none');
  console.log('SMOKE PASS');
}catch(e){ console.log('SMOKE FAIL: '+e.stack.split('\\n').slice(0,4).join('\\n')); console.log('boot:', bootErr.split('\\n')[0]||'none'); }
