import sys,json,collections; sys.path.insert(0,'.'); from h import *
print('ARRIVE old', [(hex(s-0x2821550),hex(t)) for s,t in calls_in(O,0x2821550,IO[0x2821550]['size']) if t==0x27526d0])
print('ARRIVE new', [(hex(s-0x23ffbf0),hex(t)) for s,t in calls_in(N,0x23ffbf0,IN[0x23ffbf0]['size']) if t==0x23760c0])
sk=IO[0x27526d0]['skel']; print('old peers',[(hex(x),len(callers(CO,x))) for x in PO['by_skel'][sk]])
skn=IN[0x23760c0]['skel']; print('new peers',[(hex(x),len(callers(CN,x))) for x in PN['by_skel'][skn]])
co=callers(CO,0x27526d0); cn=callers(CN,0x23760c0)
print('old callers->GM', [(hex(x),hex(GM[x]) if x in GM else None) for x in co])
print('new callers', [hex(x) for x in cn])
mapped=[GM[x] for x in co if x in GM]; print('mapped in new callers', sum(1 for x in mapped if x in cn), '/', len(mapped))
