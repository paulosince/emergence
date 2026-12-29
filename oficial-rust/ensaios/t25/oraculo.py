import csv, sys, hashlib
from fractions import Fraction
from pathlib import Path
p=Path(sys.argv[1])
rows=list(csv.DictReader(p.open()))
assert len(rows)==4096
false_negative=0
extra=0
before=at=after=0
for row in rows:
    q={k:int(v) for k,v in row.items()}
    speed=Fraction(q['n'],q['d'])
    assert speed in (Fraction(3,50_000_000),Fraction(37,100_000))
    reach=speed*q['dt']
    assert q['raio']==reach.numerator//reach.denominator
    gaps=[max(0,q['c'+axis]-q['b'+axis],q['a'+axis]-q['d'+axis]) for axis in 'xyz']
    lower=Fraction(max(gaps),1)/speed
    expected=-(-lower.numerator//lower.denominator)
    assert q['atraso']==expected, row
    candidate=max(gaps)<=reach
    assert candidate==bool(q['candidato']), row
    actual=sum(g*g for g in gaps)<=reach*reach
    false_negative+=actual and not candidate
    extra+=candidate and not actual
    before+=q['dt']<expected
    at+=q['dt']==expected
    after+=q['dt']>expected
assert false_negative==0
assert before and at and after
print(f'T25_ORACLE rows={len(rows)} false_negative={false_negative} conservative_extra={extra} before={before} at={at} after={after} sha256={hashlib.sha256(p.read_bytes()).hexdigest()}')
