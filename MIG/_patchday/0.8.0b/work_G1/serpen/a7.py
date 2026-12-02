from fp import *
def ctx(img,I,f,pat,before=4,after=2):
    L=insns(img,f,I[f]['size'])
    for k,i in enumerate(L):
        if re.search(pat,i.mnemonic+' '+i.op_str):
            print('   ---'); 
            for j in L[max(0,k-before):k+after+1]: print('   %x(+%x) %s %s'%(j.address-B,j.address-B-f,j.mnemonic,j.op_str))
print('OLD MOBATICK r8d,0x120'); ctx(O,IO,0x1c1ca30,r'mov r8d, 0x120',6,1)
print('NEW MOBATICK r8d,0x120'); ctx(N,IN,0x1ba2ab0,r'mov r8d, 0x120',6,1)
