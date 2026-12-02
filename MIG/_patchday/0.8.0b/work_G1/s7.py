import sys; sys.path.insert(0,'.'); from h import *
# DMGA: common callees of new DMGB + 0x214a8b0
a=set(callees(CN,0x1b66ac0)); b=set(callees(CN,0x214a8b0))
com=a&b; print('DMGA common', [(hex(x),IN[x]['size'],len(callers(CN,x)),rd(N,x,12).hex()) for x in com])
print('old DMGB callees', len(callees(CO,0x19e46d0)), 'new', len(a))
# SERPEN: caller 0x1bd7630 -> new
c=cand(0x1bd7630,6); print('serpen caller cand', c)
# spawn twins
for o in (0xb84490,0xb85330):
    print(hex(o),'skel clones old', [hex(x) for x in PO['by_skel'].get(IO[o]['skel'],[])], 'caller', [hex(x) for x in callers(CO,o)])
    for cc in callers(CO,o): print('   caller',hex(cc),IO[cc]['size'],'callers2',[hex(x) for x in callers(CO,cc)], cand(cc,4))
for n in (0x861130,0x861e70,0x862bb0,0x8638c0):
    cc=callers(CN,n); print(hex(n),'callers',[ (hex(x),IN[x]['size'],[hex(y) for y in callers(CN,x)]) for x in cc])
