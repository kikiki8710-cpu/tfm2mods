from fp import *
import difflib,sys
o,n=int(sys.argv[1],16),int(sys.argv[2],16); pat=sys.argv[3]
A=insns(O,o,IO[o]['size']); Bn=insns(N,n,IN[n]['size'])
sm=difflib.SequenceMatcher(a=[key(i) for i in A],b=[key(i) for i in Bn],autojunk=False)
mp={}
for a0,b0,sz in sm.get_matching_blocks():
    for k in range(sz): mp[a0+k]=b0+k
for k,i in enumerate(A):
    if re.search(pat,i.op_str):
        j=mp.get(k)
        ctxo=' ; '.join('%s %s'%(x.mnemonic,x.op_str) for x in A[max(0,k-2):k+2])
        if j is not None:
            print('%x %s %s  ->  %x %s %s'%(i.address-B,i.mnemonic,i.op_str,Bn[j].address-B,Bn[j].mnemonic,Bn[j].op_str))
        else:
            print('%x %s %s  ->  (unmatched) ctx: %s'%(i.address-B,i.mnemonic,i.op_str,ctxo))
