/* puppeteer AI 质量：AI 应防守（封活四端）、应进攻（成五）、编辑布局后仍正常 */
"use strict";
const puppeteer=require("puppeteer");
const EXE="/home/ft/.cache/ms-playwright/chromium-1243/chrome-linux-arm64/chrome";
const sleep=ms=>new Promise(r=>setTimeout(r,ms));
const pass=(c,m)=>{ console.log((c?"  ✓ ":"  ✗ ")+m); return c; };
(async()=>{
  const b=await puppeteer.launch({executablePath:EXE,headless:"new",args:["--no-sandbox","--disable-setuid-sandbox","--disable-gpu"]});
  const p=await b.newPage();
  let errs=[]; p.on("pageerror",e=>errs.push(e.message));
  await p.goto("http://127.0.0.1:8080/gomoku/?aiq="+Date.now(),{waitUntil:"networkidle0"});
  const get=()=>p.evaluate(()=>window.__GOMOKU.getState());

  // A) 黑已活四，AI(白)必须封一端
  const A=await p.evaluate(()=>{
    window.__GOMOKU.start("ai");
    const t=window.__GOMOKU.test;
    for(const c of [7,8,9,10]) t.set(7,c,1);      // 黑活四 (7,7)-(7,10)
    t.set(9,9,2); t.set(9,10,2); t.set(0,0,2);      // 白隔离子，避免干扰
    t.setTurn(2);
    t.aiStep();
    const s=window.__GOMOKU.getState();
    let w=[]; for(let r=0;r<15;r++) for(let c=0;c<15;c++) if(s.board[r*15+c]===2) w.push([r,c]);
    return { blocked: s.board[7*15+6]===2 || s.board[7*15+11]===2, whites:w.length, turn:s.turn, winLine:s.winLine.length };
  });
  pass(A.blocked,"黑活四时 AI 白封住一端 (堵 (7,6)/(7,11))");

  // B) AI 自己能成五时应直接成五
  const B=await p.evaluate(()=>{
    window.__GOMOKU.start("ai");
    const t=window.__GOMOKU.test;
    for(const c of [10,11,12,13]) t.set(8,c,2);   // 白已有4连 (8,10)-(8,13)
    t.set(9,10,1); t.set(9,11,1); t.set(6,6,1);     // 黑零散
    t.setTurn(2);
    t.aiStep();
    const s=window.__GOMOKU.getState();
    let w=[]; for(let r=0;r<15;r++) for(let c=0;c<15;c++) if(s.board[r*15+c]===2) w.push([r,c]);
    return { five: w.some(([r,c])=>r===8&&(c===9||c===14)), whites:w.length };
  });
  pass(B.five,"AI 已有四连时补一子成五");

  // C) 开局第一手应在中腹附近（非角落/边缘乱放）
  const C=await p.evaluate(()=>{
    window.__GOMOKU.start("ai");
    const t=window.__GOMOKU.test;
    t.set(7,7,1); t.setTurn(2); t.aiStep();
    const s=window.__GOMOKU.getState();
    let w=[]; for(let r=0;r<15;r++) for(let c=0;c<15;c++) if(s.board[r*15+c]===2) w.push([r,c]);
    const [r,c]=w[0]||[];
    return { nearCenter: r>=5&&r<=9&&c>=5&&c<=9, pos:[r,c] };
  });
  pass(C.nearCenter,"AI 开局第一手落在中腹附近 ("+JSON.stringify(C.pos)+")");

  pass(errs.length===0,"无 JS 运行时错误")||errs.slice(0,4).forEach(e=>console.log("  ERR:",e));
  const ok=A.blocked&&B.five&&C.nearCenter&&errs.length===0;
  await b.close();
  console.log(ok?"\nAI QUALITY PASS":"\nAI QUALITY FAIL");
  process.exit(ok?0:1);
})().catch(e=>{console.error("CRASH",e.message);process.exit(1);});
