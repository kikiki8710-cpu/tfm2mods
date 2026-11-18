# python -X utf8 w3_lane.py : SHAPE 함수마다 라인구역 판정 지문(192000/64000/+0x12b8/+0x12c0/sbb) 개수 구→신
import sys, re, collections
sys.path.insert(0, r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide')
import deep as D
rows = []
for line in open(r'F:\claude\tfm2mods\MIG\_patchday\0.7.3\aiwide\deep_all_cls.txt', encoding='utf-8'):
    m = re.match(r'(\S+)\s+(\S+)\s+old ([0-9a-f]+) new ([0-9a-f]+)', line)
    if m:
        rows.append(m.groups())
def stat(img, r):
    f = img.owner(int(r, 16))
    c = collections.Counter()
    for x in D.md.disasm(img.code(f[0], f[1] - f[0]), D.A.BASE + f[0]):
        s = x.op_str
        if '0x2ee01' in s or '0xfffffffffffd1200' in s or '0x2ee00' in s: c['192k'] += 1
        if '0xfa00' in s or '0xf9ff' in s: c['64k'] += 1
        if '0xabe00' in s or '0xabdff' in s: c['704k'] += 1
        if '+ 0x12c0]' in s or '+ 0x12b8]' in s: c['WH'] += 1
        if x.mnemonic == 'sbb': c['sbb'] += 1
        if x.mnemonic in ('cmovl', 'cmovge', 'cmovg', 'cmovle', 'setge', 'setl', 'setg', 'setle', 'jge', 'jl', 'jg', 'jle'): c['signed'] += 1
        if x.mnemonic == 'call': c['call'] += 1
    return f, c
for cls, mod, o, n in rows:
    if not cls.startswith('SHAPE'): continue
    fo, a = stat(D.O, o); fn, b = stat(D.N, n)
    ks = ['192k', '64k', '704k', 'WH', 'sbb', 'signed', 'call']
    print('%-11s %-24s %s->%s  ' % (cls, mod, o, n) + ' '.join('%s %d>%d' % (k, a[k], b[k]) for k in ks))
