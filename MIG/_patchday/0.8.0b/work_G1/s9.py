import sys; sys.path.insert(0,'.'); from h import *
for img,I,f in ((O,IO,0xb85330),(O,IO,0xb84490),(N,IN,0x861130),(N,IN,0x861e70),(N,IN,0x862bb0),(N,IN,0x8638c0)):
    L=[x for x in fdis(img,f,I[f]['size']) if 'rcx' in x][:6]
    print(hex(f), I[f]['size'], strs(img,f,I[f]['size']), '|', ' ; '.join(l.split(': ',1)[1] for l in L))
    print('   align vs old0 %.3f old1 %.3f'%(__import__('difflib').SequenceMatcher(None,mnem_seq(O,0xb85330,IO),mnem_seq(img,f,I)).ratio(), __import__('difflib').SequenceMatcher(None,mnem_seq(O,0xb84490,IO),mnem_seq(img,f,I)).ratio()) if img is N else '')
