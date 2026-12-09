import struct,collections
from h import *
def text(img):
    d,secs=img
    for name,va,vs,ro in secs:
        if name==b'.text': return d[ro:ro+vs],va
_cache={}
def callmap(img):
    k=id(img)
    if k in _cache: return _cache[k]
    t,va=text(img); m=collections.defaultdict(list)
    import numpy as np
    a=np.frombuffer(t,dtype=np.uint8)
    idx=np.nonzero((a==0xe8)|(a==0xe9))[0]
    idx=idx[idx<len(t)-5]
    for i in idx.tolist():
        r=struct.unpack_from('<i',t,i+1)[0]
        m[va+i+5+r].append((va+i,t[i]))
    _cache[k]=m; return m
def refs(img,S,tgt):
    m=callmap(img); c=collections.Counter()
    for a,op in m.get(tgt,[]): c[(owner(S,a),op)]+=1
    return sum(c.values()),c
