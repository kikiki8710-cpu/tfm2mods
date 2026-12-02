import sys; sys.path.insert(0,'.'); from h import *
import collections
a=ncallees(N,0x861e70,IN); b=ncallees(N,0x862bb0,IN); c=ncallees(N,0x861130,IN)
print('e70-bb0', [hex(x) for x in a if x not in b], 'bb0-e70', [hex(x) for x in b if x not in a])
o0=ncallees(O,0xb85330,IO); o1=ncallees(O,0xb84490,IO)
print('old0-old1', [hex(x) for x in o0 if x not in o1], [hex(x) for x in o1 if x not in o0])
for x in [x for x in a if x not in b]+[x for x in b if x not in a]:
    print(hex(x), IN[x]['size'], 'callers', len(callers(CN,x)), 'GMR', [hex(y) for y in GMR.get(x,[])], strs(N,x,IN[x]['size'])[:5])
for x in [x for x in o0 if x not in o1]+[x for x in o1 if x not in o0]:
    print('old',hex(x), IO[x]['size'], 'GM', hex(GM.get(x,0)), strs(O,x,IO[x]['size'])[:5])
import difflib
sm=difflib.SequenceMatcher(None,fdis(N,0x861e70,IN[0x861e70]['size']),fdis(N,0x862bb0,IN[0x862bb0]['size']))
A=[l.split(': ',1)[1] for l in fdis(N,0x861e70,IN[0x861e70]['size'])]; Bb=[l.split(': ',1)[1] for l in fdis(N,0x862bb0,IN[0x862bb0]['size'])]
sm=difflib.SequenceMatcher(None,A,Bb,autojunk=False)
for op in sm.get_opcodes():
    if op[0]!='equal': print(op, A[op[1]:op[2]][:6], Bb[op[3]:op[4]][:6])
