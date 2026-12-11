import io
# P5c14 补丁 18：写面 4 槽的口径**只对预测点成立**（ret 类体内只有 $29/$2A/$2B/$2C 四格）。
# 观察点（子链在别人的体内跑）写面可以任意大——第一版照抛不误，整批停在第一个 chain 点。
# 改成：预测点超出＝真信号，照抛；观察点写面进**摘要**（点数＋址异或＋值异或＋OBS 标记），
# 完整写面另存进点行。同时 G11 的无关性判据要求该层**全是预测点**，否则「输出码 1 种」
# 这种话不能算律（摘要可能把两个不同的观察现场折成同一个码）。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
old='''function codeOf(o,count){
  if(o.wface.length>FACE_SLOTS)
    throw new Error("写面超出 "+FACE_SLOTS+" 址："+o.wface.map((a)=>hex4(a)).join(","));'''
new='''const obsFaceDigest=(w)=>{ let ax=0,av=0;
  for(const a of w) ax^=a;
  return "|OBS"+hex(w.length,4)+hex(ax,4); };
function codeOf(o,count,predicted){
  if(predicted&&o.wface.length>FACE_SLOTS)
    throw new Error("预测点写面超出 "+FACE_SLOTS+" 址："+o.wface.map((a)=>hex4(a)).join(","));
  if(!predicted&&o.wface.length>FACE_SLOTS) return codeObs(o);'''
assert s.count(old)==1
s=s.replace(old,new)
old2='''  const face="|"+[0,1,2,3].map((i)=>i<o.wface.length?hex(o.wface[i],4):"ffff").join("");'''
new2='''  const face=predicted
    ?"|"+[0,1,2,3].map((i)=>i<o.wface.length?hex(o.wface[i],4):"ffff").join("")
    :obsFaceDigest(o.wface)+"0".padStart(4,"0")+"0";'''
assert s.count(old2)==1
s=s.replace(old2,new2)
# codeObs：观察点专用码——数值字段照填，存写/写面两截换成摘要，绝不与预测点码混用
old3='const INP_FIELDS='
new3='''function codeObs(o){ return codeOf(Object.assign({},o,{wface:o.wface}),false,true===false); }
const INP_FIELDS='''
# 上面这行不通：改成观察点走 digest 分支即可，codeObs 不需要——删掉占位
s=s.replace(old3,'const INP_FIELDS=')
io.open(p,"w",encoding="utf-8").write(s)
print("写面口径 ok")
