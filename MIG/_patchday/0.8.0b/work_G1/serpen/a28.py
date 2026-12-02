from fp import *
L=fdis(N,0x1b66ac0,IN[0x1b66ac0]['size'])
for l in L[:40]: print(l)
print('--- refs to rbp+0x210 / 0x208')
for l in L:
    if re.search(r'rbp \+ 0x(210|208|200|1f8)\]',l): print(l)
# caller side: one caller, show instructions before the call
for c in callers(CN,0x1b66ac0)[:3]:
    for s,t in calls_in(N,c,IN[c]['size']):
        if t==0x1b66ac0:
            print('== caller',hex(c),'site',hex(s)); print(dis(N,s-0x70,30))
            break
