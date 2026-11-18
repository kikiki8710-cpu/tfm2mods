# python -X utf8 w4_tactics.py : 상세전술 전술 창(구 RVA) owner 가 deep 분류에서 무엇인지
import sys, re
sys.path.insert(0, r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide')
import deep as D
cls = {}
for line in open(r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide\deep_all_cls.txt', encoding='utf-8'):
    m = re.match(r'(\S+)\s+(\S+)\s+old ([0-9a-f]+) new ([0-9a-f]+)', line)
    if m:
        cls[int(m.group(3), 16)] = (m.group(1), m.group(2), m.group(4))
tr = open(r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\detail_tactics\track.md', encoding='utf-8').read()
sec = tr.split('## 전술 전량')[1]
for line in sec.splitlines():
    m = re.match(r'\|\s*(\d+)\s*\|[^|]*\|\s*([^|]+?)\s*\|', line)
    if not m: continue
    no, name = m.group(1), m.group(2)
    hits = []
    for o, n in re.findall(r'0x([0-9a-f]+) → 0x([0-9a-f]+)', line):
        f = D.O.owner(int(o, 16))
        c = cls.get(f[0]) if f else None
        if c:
            hits.append('%s(owner %x→%s %s %s)' % (o, f[0], c[2], c[0], c[1]))
    if hits:
        print(no, name, ' | '.join(hits))
