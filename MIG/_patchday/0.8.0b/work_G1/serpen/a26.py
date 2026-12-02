from fp import *
for img,I,f in ((O,IO,0x238b840),(N,IN,0x2f1d7a0)):
    print(hex(f),I[f]['size'],strs(img,f,I[f]['size'])[:20])
    print('   callers',[hex(c) for c in callers(CO if img is O else CN,f)])
print([hex(GM.get(c,0)) for c in callers(CO,0x238b840)])
print('\n'.join(fdis(N,0x2f1d7a0,IN[0x2f1d7a0]['size'])[:60]))
