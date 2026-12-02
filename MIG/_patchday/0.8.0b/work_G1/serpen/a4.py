from fp import *
print('\n'.join(fdis(N,0x1ca5de0,IN[0x1ca5de0]['size'])))
print('callers new', [(hex(c),IN[c]['size']) for c in callers(CN,0x1ca5de0)])
print('callers old', [(hex(c),IO[c]['size'],hex(GM.get(c,0))) for c in callers(CO,0x1be1110)])
