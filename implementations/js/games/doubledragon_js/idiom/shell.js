"use strict";
/* G2 地道层公共外壳：例程形状（边界守卫/回边/重入）而非指令语义。
 * 指令逐条经编译派发（c.compiled[ph]，回退 c.step()）执行已过 stage-1
 * 闸门的单指令编译函数，周期/总线/中断时序契约由派发层原样承担。
 * 血泪教训（entities 试点）：逐指令体顺序串联会把分支两侧（含 RTS 后
 * 死代码）全部执行——控制流由派发决定，不由物理邻接决定。
 * 性能教训（12 例程全开 +50%）：所有例程共享单个 runRoutine 会把
 * genFn/spans/flag 的反馈全部灌进同一个函数——V8 反馈污染 +
 * wrong-map deopt，热环掉出 TurboFan（叶子 gen 函数被拖慢 3-4 倍）。
 * 改为 makeShell：每例程在装配期生成专属特化闭包，边界提为闭包常量，
 * gen 经 getter 记忆化一次；各外壳反馈向量独立、互不污染。 */

// span 判定（多区间外壳用；区间数极少，线性扫）。
function spanHas(spans,p){
  for(let i=0;i<spans.length;i++){ const s=spans[i];
    if(p>=s[0]&&p<s[1]) return true; }
  return false;
}

// 生成一个例程专属外壳函数。契约与旧 runRoutine 逐条对应：
//  - 自身重入（active 标记）：直接 return，让位给已平铺在跑的 gen 原件；
//  - 帧尾（blockStop）/中断挂起（pendingNmi/Irq）：在指令边界返回，
//    与单指令编译函数的边界语义一致，下一个 step 重新进入续跑；
//  - 护栏耗尽：透明 return 绝不 throw（参照机死循环=永转，抛错=分歧）。
function makeShell(genGetter, entry, spans, flag){
  let gen=null;
  const busy=new Int8Array(1);   // 重入位：不写 cpu 对象，避免 map 演化
  if(spans.length===1){
    const lo=spans[0][0], hi=spans[0][1];
    const shell=function shell(c){
      if(busy[0]) return;
      busy[0]=1;
      try{
        for(let guard=0; guard<65536; guard++){
          if(c.crashed||c.resetPending||c.pendingNmi||c.pendingIrq) return;
          if(c.blockStop && c.blockStop()) return;
          const ph=c.physOf(c.pc);
          if(ph<lo||ph>=hi) return;
          if(ph===entry){ if(gen===null) gen=genGetter(); gen(c); continue; }
          const fn=c.compiled[ph];
          if(fn) fn(c); else c.step();
        }
        return;
      } finally { busy[0]=0; }
    };
    shell.__idioShell=1;
    return shell;
  }
  const shellMulti=function shell_multi(c){
    if(busy[0]) return;
    busy[0]=1;
    try{
      for(let guard=0; guard<65536; guard++){
        if(c.crashed||c.resetPending||c.pendingNmi||c.pendingIrq) return;
        if(c.blockStop && c.blockStop()) return;
        const ph=c.physOf(c.pc);
        if(!(ph>=0 && spanHas(spans,ph))) return;
        if(ph===entry){ if(gen===null) gen=genGetter(); gen(c); continue; }
        const fn=c.compiled[ph];
        if(fn) fn(c); else c.step();
      }
      return;
    } finally { busy[0]=0; }
  };
  shellMulti.__idioShell=1;
  return shellMulti;
}

// 组装一个域模块：把 routines 元数据与入口函数装订，gen 由 applyIdioms 注入。
function makeDomain(domain, routines, impl){
  const D={domain, routines, functions:{}, gen:{}};
  for(const rt of routines) D.functions[rt.entryPhys]=impl[rt.entryPhys];
  return D;
}
module.exports={makeShell, makeDomain};
