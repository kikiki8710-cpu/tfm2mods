import sys; sys.path.insert(0,'.'); from h import *
def show(img,I,f,n=200):
    L=fdis(img,f,I[f]['size'])
    print('\n'.join(L[:n]))
print('=== old ba5500'); show(O,IO,0xba5500)
print('=== new dc4010'); show(N,IN,0xdc4010)
print('=== new dc4300'); show(N,IN,0xdc4300)
