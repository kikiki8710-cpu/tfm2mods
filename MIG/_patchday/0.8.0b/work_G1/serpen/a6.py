from fp import *
import itertools
a=fdis(O,0x1be5aa0,IO[0x1be5aa0]['size']); b=fdis(N,0x1b63c70,IN[0x1b63c70]['size'])
for x,y in itertools.zip_longest(a[:75],b[:75],fillvalue=''): print(x[:70].ljust(72),y[:70])
