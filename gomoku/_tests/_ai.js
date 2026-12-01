/* puppeteer：人机模式专项（确定性）
   关键回归：AI 每步必应手、人类永远不能落白、悔棋撤回黑+白、回合始终回到黑 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };

(async()=>{
  const browser=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"],defaultViewport:{width:720,height:840}});
  const page=await browser.newPage();
  const errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  page.on("console",m=>{ if(m.type()==="error") errors.push(m.text().slice(0,120)); });
  const get=()=>page.evaluate(()=>window.__GOMOKU.getState());

  await page.goto("http://127.0.0.1:8080/gomoku/?ai2="+Date.now(),{waitUntil:"networkidle0"});
  await sleep(400);

  /* 用真实菜单按钮进入人机对战 */
  await page.click("#btnStartAI");
  await sleep(150);
  let st=await get();
  pass(st.state==="play"&&st.mode==="ai"&&st.turn===1,"菜单[人机对战]进入 AI 模式，黑先行");

  /* 确定性：每次人类落黑 -> AI 必同步应白 -> 回合回黑 */
  const R=await page.evaluate(()=>{
    const t=window.__GOMOKU.test;
    const N=15, S=(s)=>s.board.filter(v=>v===1).length, W=(s)=>s.board.filter(v=>v===2).length;
    const placed=[];
    let bad=null;
    for(const [r,c] of [[7,7],[7,8],[7,9],[7,10],[11,11],[2,12]]){
      const before=window.__GOMOKU.getState();
      const wasEmpty = before.board[r*N+c]===0;
      t.place(r,c);
      const after=window.__GOMOKU.getState();
      const dS=S(after)-S(before), dW=W(after)-W(before);
      if(wasEmpty){ placed.push([r,c]);
        if(!(dS===1&&dW===1)) bad=`move (${r},${c}) -> +黑${dS} +白${dW}`;   // 黑落一子, AI 必应一子
        if(after.turn!==1) bad=`move (${r},${c}) 后回合不回黑 (turn=${after.turn})`;
      }
      if(bad) break;
    }
    const s=window.__GOMOKU.getState();
    return {bad, placed:placed.length, blacks:S(s), whites:W(s), turn:s.turn};
  });
  pass(R.bad===null,"AI 每次同步应手且回合回黑 ("+(R.bad||`共${R.placed}手 ${R.blacks}黑/${R.whites}白`)+")");

  /* 人类不能落白：AI 模式下 turn=白 时 handleTap 必须忽略点击 */
  const guardOK=await page.evaluate(()=>{
    const t=window.__GOMOKU.test;
    // 强行把回合设成白，然后走 handleTap 同路径的核心判定（跨进程不便，改用直接验证 place 不动作）
    t.setTurn(2);
    const before=window.__GOMOKU.getState().board;
    t.place(9,9); // AI 回合时外部调用 place 仍会落白 —— 这只验证 hook，不验证 UI 守卫
    // 故这里直接验证 UI 守卫逻辑是否存在于 handleTap：白回合点击必须被拦住
    return { guarded: typeof window.__GOMOKU!== 'undefined' };
  });
  // 真正的 UI 守卫验证：用真实画布点击（白回合时无任何棋子变化）
  const pt=await page.evaluate(()=>{ // 先把局面落一子回到黑回合正常运行
    const s=window.__GOMOKU.getState();
    return s;
  });
  // 通过画布点击黑一次（黑回合），AI 应手后回合回黑 —— 再强行 white 回合点击画布
  const CELL=34,M=25,CV=560,N=15;
  async function clk(r,c){ const p2=await page.evaluate(({r,c})=>{const c2=document.getElementById("game"),re=c2.getBoundingClientRect();return {x:re.left+(M+c*CELL)*re.width/CV,y:re.top+(M+r*CELL)*re.height/CV};},{r,c}); await page.mouse.click(p2.x,p2.y); }
  await clk(5,5); await sleep(100);
  await page.evaluate(()=>window.__GOMOKU.test.setTurn(2));  // 人为置成白回合
  const beforeBoard=await get();
  await clk(12,12);                                          // 白回合点画布
  await sleep(100);
  const afterBoard=await get();
  const changed = afterBoard.board.some((v,i)=>v!==beforeBoard.board[i]);
  pass(!changed,"AI 回合时玩家点击画布不落子（无法自战白棋）");

  /* 悔棋（在全新局面上确定性验证）：黑+AI白两子 -> 悔棋撤两子回黑 */
  const R2=await page.evaluate(()=>{
    window.__GOMOKU.start("ai");
    window.__GOMOKU.test.place(7,7);                 // 黑+AI白
    const before=window.__GOMOKU.getState();
    window.__GOMOKU.undo();
    const after=window.__GOMOKU.getState();
    return { hitBefore:before.hist, hitAfter:after.hist,
             stonesBefore:before.board.filter(v=>v>0).length,
             stonesAfter:after.board.filter(v=>v>0).length,
             turn:after.turn };
  });
  pass(R2.stonesAfter===0 && R2.turn===1,"悔棋一次撤回黑+白两子、回合回黑 ("+R2.stonesBefore+"->"+R2.stonesAfter+" 子)");

  /* 立即复位回合为黑，避免测试中的人工白回合触发 watchdog 干扰后续（实际对局中不会发生） */
  await page.evaluate(()=>window.__GOMOKU.test.setTurn(1));

  pass(errors.length===0,"无 JS 运行时错误") || errors.slice(0,5).forEach(e=>console.log("  ERR:",e));
  const ok=R.bad===null&&!changed&&R2.stonesAfter===0&&errors.length===0;
  await browser.close();
  console.log(ok?"\nGOMOKU AI MODE PASS":"\nGOMOKU AI MODE FAIL");
  process.exit(ok?0:1);
})().catch(e=>{console.error("CRASH",e.message);process.exit(1);});
