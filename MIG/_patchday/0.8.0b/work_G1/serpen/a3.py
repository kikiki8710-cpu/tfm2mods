from fp import *
for img,S,I,nm in ((O,SO,IO,'old'),(N,SN,IN,'new')):
    s=sec(img,b'.text'); blob=img[0][s[3]:s[3]+s[2]]
    for m in re.finditer(rb'\xc7\x84[\x00-\xff][\x00-\xff\x05-\x08]\x07\x00\x00\xb4\x00\x00\x00|\xc7\x84[\x00-\xff][\x80\x00-\xff]\x06\x00\x00\xb4\x00\x00\x00',blob):
        a=s[1]+m.start()
        for back in (1,0):
            L=list(cs.disasm(blob[m.start()-back:m.start()-back+16],B+a-back,1))
            if L and L[0].size==12+back-0 or (L and 'b4' in L[0].op_str):
                ow=owner(S,a); print(nm,hex(a-back),L[0].mnemonic,L[0].op_str,'owner',hex(ow),I[ow]['size']); break
