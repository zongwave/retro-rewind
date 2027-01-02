# 重建 12 件自校验单（裸格式，可被 --strict --quiet -c 整体真校）
# P5e26 提案批：本件此前只活在作者 /tmp（issue #2 P5e25 审核第 4 节『不要只依赖共享 /tmp』）⇒ 入仓，
#   并把缺省 WS 从写死的 /tmp 路径改成脚本自身位置；ITEMS 仍是 12 件（不加钉本件，见 evidence/p5d8_ledger_audit.md:193 的 12 件口径）。
import hashlib, os, io
HERE = os.path.dirname(os.path.abspath(__file__))
W = os.environ.get('WS', os.path.dirname(HERE))   # 缺省＝本件所在 workshop 根（tools/ 上一级）⇒ 不再依赖作者本机路径
ITEMS = ['tools/p5d8_ledger_audit.js', 'tools/p5d8_verify.sh', 'tools/p5d8b_repin.js',
         'evidence/p5d8_ledger_census.jsonl', 'evidence/p5d8_ledger_entries.jsonl',
         'evidence/p5d8_current.sha256', 'evidence/p5d8_tally.json',
         'evidence/p5d8_ambiguous.txt', 'evidence/p5d8_declare_only.txt',
         'evidence/p5d8_ledger_audit.md', 'evidence/p5d8b_checksums.txt',
         'evidence/p5d8b_full_rerun.md']
out = []
for rel in ITEMS:
    p = os.path.join(W, rel)
    assert os.path.isfile(p), 'missing ' + p
    out.append(hashlib.sha256(open(p, 'rb').read()).hexdigest() + '  ' + rel)
dst = os.environ.get('SELFOUT', os.path.join(W, 'evidence/p5d8_ledger_audit_checksums.txt'))
io.open(dst, 'w', encoding='utf-8').write('\n'.join(out) + '\n')
print('selfsum rebuilt: %d items -> %s' % (len(out), dst))
