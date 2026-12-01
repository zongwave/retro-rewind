
/* ===== 游戏驿站 · 历史记录看板 ===== */
function recRows(){
  const L=localStorage, none="—";
  const num=k=>L.getItem(k)==null?null:(+L.getItem(k));
  const fmt=n=>n==null?none:n.toLocaleString();
  return [
    ["数独", (()=>{ try{ const b=JSON.parse(L.getItem("sudoku.bests")||"null"); if(!b)return none;
      let best=null,d=""; for(const k in b){ const v=+b[k]; if(v>0&&(best==null||v<best)){best=v;d={easy:"简单",medium:"中等",hard:"困难",expert:"专家"}[k]||k;} }
      return best?("最快 "+d+" "+best.toFixed(1)+"s"):none; }catch(e){ return none; } })(), none],
    ["双截龙", fmt(num("dd.hi")), num("dd.stage")?("第"+num("dd.stage")+"关"):none],
    ["双截龙II·JS", fmt(num("ddjs.hi")), num("ddjs.stage")?("第"+num("ddjs.stage")+"关"):none],
    ["坦克大决战", fmt(num("tank.hi")), num("tank.stage")?("第"+num("tank.stage")+"关"):none],
    ["沙罗曼蛇", fmt(num("salam.hi")), num("salam.stage")?("第"+num("salam.stage")+"关"):none],
    ["超级玛丽", fmt(num("mario.hi")), num("mario.stage")?("1-"+num("mario.stage")):none],
    ["魂斗罗", fmt(num("co.hi")), num("co.stage")?("第"+num("co.stage")+"关"):none],
    ["泡泡堂", fmt(num("bf.hi")), num("bf.stage")?("第"+num("bf.stage")+"关"):none],
    ["俄罗斯方块", fmt(num("tetris.hi")), "最佳 LV"+(num("tetris.level")||1)],
    ["2048", fmt(num("2048.best")), num("2048.tile")?("最大 "+num("2048.tile")):none],
    ["贪吃蛇", fmt(num("sn.hi")), num("sn.best")?("身长 "+num("sn.best")):none],
    ["像素鸟", fmt(num("flappy.hi")), none],
    ["五子棋", (()=>{ const w=num("gomoku.w"),b=num("gomoku.b"),g=num("gomoku.g");
        if(w==null&&b==null) return none; return "黑"+(b||0)+" : "+(w||0)+"白 · 共"+(g||0)+"盘"; })(), none],
  ];
}
function renderRecs(){
  const tb=document.getElementById("recBody");
  tb.innerHTML=recRows().map(r=>`<tr><td>${r[0]}</td><td>${r[1]}</td><td>${r[2]}</td></tr>`).join("");
}
document.getElementById("recRefresh").addEventListener("click",renderRecs);
renderRecs();

