from h import *
print('old SAN callers',[hex(x) for x in CO['caller'][0x27eb9c0]],'new',[hex(x) for x in CN['caller'][0x2ccbd90]])
def seq(img,P,f,tgt,before,after):
    ins=insns(img,f,int(P[f]['size']))
    for k,i in enumerate(ins):
        if i.mnemonic=='call' and i.op_str==hex(0x140000000+tgt):
            print('--- @%x'%(i.address-0x140000000))
            for j in ins[k-before:k+after]:
                print('   %x: %-6s %s'%(j.address-0x140000000,j.mnemonic,j.op_str))
o=CO['caller'][0x27eb9c0][0]; n=CN['caller'][0x2ccbd90][0]
print('OLD'); seq(O,PO,o,0x27eb9c0,10,40)
print('NEW'); seq(N,PN,n,0x2ccbd90,10,40)
