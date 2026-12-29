import csv, sys, hashlib
from pathlib import Path
p=Path(sys.argv[1])
state={}
hist={}
queries=0
for row in csv.reader(p.open()):
    size=int(row[0]); op=row[1]
    s=state.setdefault(size,{})
    if op=='I':
        ident=int(row[2]);s[ident]=tuple(map(int,row[3:9]))
    elif op=='R':
        del s[int(row[2])]
    elif op=='Q':
        q=tuple(map(int,row[2:8]))
        found=list(map(int,row[8].split(';'))) if row[8] else []
        # Oráculo exaustivo independente: interseção fechada em todos os eixos.
        expected=sorted(k for k,b in s.items() if all(b[i]<=q[i+3] and q[i]<=b[i+3] for i in range(3)))
        assert found==expected,(size,q,found,expected)
        queries+=1
    else:
        raise AssertionError(row)
    hist.setdefault(size,[]).append(tuple(row[1:]))
assert sorted(hist)==[8,16,64]
assert queries==3*1040
assert all(hist[8]==h for h in hist.values())
print(f'T26_ORACLE queries={queries} grids=3 mismatches=0 same_events={len(hist[8])} sha256={hashlib.sha256(p.read_bytes()).hexdigest()}')
