import sys,json; sys.path.insert(0,'.'); from h import *
# CLONE_CHAMP: LIVEB 안 호출
print('LIVEB old calls to 0x24a5ba0:', [hex(s) for s,t in calls_in(O,0x307bd20,IO[0x307bd20]['size']) if t==0x24a5ba0])
print('LIVEB new calls (first 12):', [(hex(s),hex(t)) for s,t in calls_in(N,0x36a9260,IN[0x36a9260]['size'])][:12])
print(dis(O,0x307bd20+0x60,25)); print('---'); print(dis(N,0x36a9260+0x60,25))
# same skel candidates for CLONE_CHAMP
sk=IO[0x24a5ba0]['skel']; print('old skel peers', [hex(x) for x in PO['by_skel'][sk]])
for c in [0x256ba50,0x1546be0]:
  print(hex(c), IN[c]['size'], 'callers',len(callers(CN,c)), [hex(x) for x in callers(CN,c)][:30])
for c in [0x24a5ba0,0x15571f0]:
  print('old',hex(c), IO[c]['size'], 'callers',len(callers(CO,c)), [hex(x)+('->'+hex(GM[x]) if x in GM else '') for x in callers(CO,c)][:30])
