import sys
sys.path.insert(0,sys.argv[1])
from pe import PE
p=PE(sys.argv[2])
for t in sys.argv[3:]:
    t=int(t,16)
    for a,ic in p.call_xrefs(t):
        f=p.func_of(a)
        print(hex(t),'<-',hex(a),'call' if ic else 'jmp','in',hex(f[0]) if f else '?', hex(f[1]-f[0]) if f else '')
