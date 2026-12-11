import io
# P5c14 补丁 9：CODE_FIELDS 手算偏移错了两位（face 写 66 实为 64，CODE_W 写 83 实为 81）。
# 这条**不是**靠跑出来的，是靠「偏移必须首尾相接」的自检炸出来的——正因为这条自检在，
# 两侧共用同一张表时宽度错才会仍然全绿那种事故（P5c12/P5c13 同族）在本批一开始就暴露。
p="/home/ft/wzong/workspace/retro-rewind/implementations/js/games/doubledragon_js/workshop/tools/nestgrid.js"
s=io.open(p,encoding="utf-8").read()
s=s.replace('["dv4",62,2],["face",66,17]];','["dv4",62,2],["face",64,17]];')
s=s.replace("const CODE_W=83;","const CODE_W=81;")
io.open(p,"w",encoding="utf-8").write(s)
print("码表宽度修正 ok")
