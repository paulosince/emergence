"""S97/S98: teste geométrico local, não motor nem regra de busca global."""
from fractions import Fraction as Q
from itertools import product
from collections import Counter
import json

PM=10**6
R=25*PM
SOMA=4*PM
MIN=Q(9,2)*PM
TIP=Q(1,8)*PM
BASE=Q(4,5)*PM

def d2(p,c):
    return sum((x-y)**2 for x,y in zip(p,c))

def vertices(a,b,w):
    return list(product((a,b),(-w,w),(-w,w)))

def max_radius2(a,b,w,c):
    return max(d2(p,c) for p in vertices(a,b,w))

def check(d,w,r0):
    # Este corredor é uma região de teste local, não todo o domínio das Ustr.
    # A=(0,0,0), B=(d,0,0), e uma demanda observada no ponto médio axial.
    m=Q(d,2)
    A=(0,0,0); B=(d,0,0); C=(m,0,0)
    # Prova independente: para cada x, a menor distância é a do centro
    # mais próximo no eixo. Máximo em planos de bissetriz e cantos transversais.
    old=max(max_radius2(0,m,w,A),max_radius2(m,d,w,B))
    assert old==m*m+2*w*w
    if old<=r0*r0:
        return 'ja_coberto'
    if old<=R*R:
        # A/B podem estender e formar contato, sem C.
        assert m>=MIN and w>=BASE and w>=TIP
        return 'so_expansao'
    if m*m<=R*R:
        # Há lacuna fora do eixo, mas nenhuma lacuna axial no ponto C.
        # Não usar o déficit volumétrico como desculpa para interpor C.
        return 'lacuna_lateral_nao_autoriza_C_axial'
    # O ponto da demanda está fora de TODO alcance dos dois centros antigos.
    assert d2(C,A)>R*R and d2(C,B)>R*R
    # Região após acomodação: cortes na metade das distâncias a C.
    q=Q(d,4); t=3*q
    boxes=[(0,q,A),(q,t,C),(t,d,B)]
    assert sum((b-a)*(2*w)**2 for a,b,_ in boxes)==d*(2*w)**2
    assert q>=MIN and q<R and w>=SOMA
    assert d2(A,C)>=(2*SOMA)**2 and d2(B,C)>=(2*SOMA)**2
    # Farthest point in each convex rectangular sector is a vertex.
    new=max(max_radius2(a,b,w,c) for a,b,c in boxes)
    assert new==q*q+2*w*w
    if new>R*R:
        return 'C_insuficiente'
    # Contact on both planar faces, opposing cones' axes end at same point.
    # The entire soma C fits in this corridor; physical cones are only checked
    # in this axial sector (not all 14 nor neighboring material structures).
    assert min(q,t-m,w)>=SOMA and w>=BASE and w>=TIP
    assert q>=SOMA+PM//2
    assert q<=R
    return 'C_necessaria_e_candidata_viavel'

rows=Counter()
samples={}
for r0um in (15,20,25):
    for wum in (4,6,8,10,12,15):
        for dpm in sorted(set([x*PM for x in range(12,121)] + [50*PM-1,50*PM+1,100*PM-1,100*PM+1])):
            k=check(dpm,wum*PM,r0um*PM)
            rows[k]+=1
            if r0um==20 and wum==8 and dpm in [32*PM,42*PM,48*PM,52*PM,80*PM,100*PM,110*PM]:
                samples[str(dpm//PM)]=k
assert sum(rows.values())==3*6*113
assert samples['32']=='ja_coberto'
assert samples['42']=='so_expansao'
assert samples['48']=='lacuna_lateral_nao_autoriza_C_axial'
assert samples['52']=='C_necessaria_e_candidata_viavel'
assert samples['80']=='C_necessaria_e_candidata_viavel'
assert samples['100']=='C_insuficiente'
print(json.dumps({'total':sum(rows.values()),'classificacao':dict(rows),'exemplos_r0_20_w_8':samples},indent=2))
