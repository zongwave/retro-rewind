
"use strict";
var browser=null, paused=false;
var startBtn=document.getElementById("btnStart");
var pauseBtn=document.getElementById("btnPause");
var shotBtn=document.getElementById("btnShot");
var padBtn=document.getElementById("btnPad");
var NESBUTTON={A:0,B:1,Select:2,Start:3,Up:4,Down:5,Left:6,Right:7};

function boot(){
  if(browser) return;
  browser=new jsnes.Browser({ container:document.getElementById("nes"), onError:function(e){console.error("jsnes:",e);} });
  window.__nes=browser.nes;               // 触屏手柄用
  jsnes.Browser.loadROMFromURL("doubledragon.nes", function(err,data){
    if(err){ console.error(err); return; }
    try{ browser.loadROM(data); }catch(e){ console.error("loadROM",e); }
    startBtn.textContent="🔄 重新开始"; pauseBtn.disabled=false; shotBtn.disabled=false;
    document.title="双截龙II(运行中)";
  });
}
startBtn.addEventListener("click",boot);

pauseBtn.addEventListener("click",function(){ if(!browser)return; paused=!paused;
  if(paused){ browser.stop(); pauseBtn.textContent="▶ 继续"; } else { browser.start(); pauseBtn.textContent="⏸ 暂停"; } });
shotBtn.addEventListener("click",function(){ if(!browser)return; try{ var a=document.createElement("a"); a.href=browser.screenshot(); a.download="dd2.png"; a.click(); }catch(e){} });

// 触屏手柄开关
padBtn.addEventListener("click",function(){ var pads=document.getElementById("pads");
  var on=pads.classList.toggle("show"); padBtn.classList.toggle("on",on);
  padBtn.textContent=on?"🎮 触屏手柄:开":"🎮 触屏手柄"; });

// 绑定手柄按钮 -> 模拟器手柄(player 1/2)
function padPlayer(el){ return el.closest? (el.closest(".pad2")?2:1):1; }
var pressTimer=null;
document.querySelectorAll(".pads button").forEach(function(b){
  function down(ev){ ev.preventDefault(); if(!window.__nes)return;
    var p=padPlayer(b); var k=b.dataset.k; if(!k)return;
    try{ window.__nes.buttonDown(p, NESBUTTON[k]); }catch(e){}
    b.classList.add("press"); }
  function up(ev){ ev.preventDefault(); if(!window.__nes)return;
    var p=padPlayer(b); var k=b.dataset.k; if(!k)return;
    try{ window.__nes.buttonUp(p, NESBUTTON[k]); }catch(e){}
    b.classList.remove("press"); }
  b.addEventListener("pointerdown",down); b.addEventListener("pointerup",up);
  b.addEventListener("pointercancel",up); b.addEventListener("pointerleave",up);
  b.addEventListener("touchstart",function(e){e.preventDefault();down(e);},{passive:false});
  b.addEventListener("touchend",function(e){e.preventDefault();up(e);},{passive:false});
  b.addEventListener("touchcancel",function(e){e.preventDefault();up(e);},{passive:false});
});

