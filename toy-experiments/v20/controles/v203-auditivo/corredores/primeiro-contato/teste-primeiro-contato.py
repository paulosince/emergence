import runpy
from math import sqrt, isclose
measure=runpy.run_path('primeiro-contato.py')['measure']
def check(a,b,expected):
    case={'ear':0,'band':0,'first_shared_mm':[0,0,0],'origins':[a,b]}
    out=measure(case,2,1)
    assert isclose(out['primeira_interpenetracao_s'],expected,abs_tol=2e-9),out
# Geometria conhecida, raio comparado em milímetros. Os segmentos após
# o crescimento persistem, portanto o primeiro já terminado ainda bloqueia.
check([0,0,1,0,0],[1,0,0,1,0],1-.002/sqrt(2))
check([0,0,1,0,0],[1,2,0,1,0],3-.002)
check([0,0,1,0,0],[1,0,-1,0,0],.999)
check([0,0,1,0,0],[1,.001,1.001,0,0],.001) # já toca no nascimento
assert measure({'ear':0,'band':0,'first_shared_mm':[0,0,0],'origins':[[0,0,1,0,0]]},2,1) is None
print('5 verificações analíticas passaram')
