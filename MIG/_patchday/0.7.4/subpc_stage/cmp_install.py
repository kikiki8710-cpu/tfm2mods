r = open('install_result.txt', encoding='utf-8').read()
bad = n = 0
for f in ('main_mod_hashes.txt', 'main_hashes.txt'):
    for l in open(f):
        p = l.split()
        n += 1
        if p[-1] not in r:
            bad += 1
            print('MISS', p[0])
print('checked', n, 'bad', bad)
