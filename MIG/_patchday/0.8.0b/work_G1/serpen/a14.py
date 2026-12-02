from fp import *
def gd(img,S,I,disp):
    d,secs=img; s=sec(img,b'.text'); blob=d[s[3]:s[3]+s[2]]; pat=struct.pack('<I',disp); out=[]; i=blob.find(pat)
    while i>=0:
        for back in (2,3,4,5):
            L=list(cs.disasm(blob[i-back:i-back+15],B+s[1]+i-back,1))
            if L and L[0].size>=back+4 and ('+ %s]'%hex(disp)) in L[0].op_str:
                a=s[1]+i-back; ow=owner(S,a); out.append('%x %s %s (fn %x)'%(a,L[0].mnemonic,L[0].op_str,ow)); break
        i=blob.find(pat,i+1)
    return out
for v in (0x148e8,0x148e0,0x142f8): print('old',hex(v),gd(O,SO,IO,v)[:12])
for v in (0x149b8,0x149b0,0x143c8): print('new',hex(v),gd(N,SN,IN,v)[:12])
