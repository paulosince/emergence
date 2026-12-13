"""Verifica cálculo de condução com trajetórias já determinadas."""
import itertools
import numpy as np
from percorrer_cpro import percorrer_cpro, SEM_UPRO, PONTA, BOCA, SIMULTANEO

raw=[-.01,0.,.3,.375,.49,.5]
a=percorrer_cpro(raw,[0.,.25,.5],[0.,.125,.25],velocidade_mm_s=1.,chegou_boca=True)
assert a["tipo"].tolist()==[SEM_UPRO,PONTA,PONTA,SIMULTANEO,BOCA,BOCA]
assert a["indice_ponta"].tolist()==[-1,0,1,1,2,2]
assert np.allclose(a["chegada_s"][1:],[0.,.425,.5,.74,.75],rtol=0,atol=1e-15)
b = percorrer_cpro(raw,[0.,.25,.5],[0.,.125,.25],velocidade_mm_s=1.,chegou_boca=False)
assert list(b["tipo"][-2:])==[PONTA,PONTA]
assert np.all(percorrer_cpro(raw,[],[],velocidade_mm_s=1.,chegou_boca=False)["tipo"]==SEM_UPRO)
times=np.array([0.,.25,.5,1.])
for d in itertools.product([.125,.5,1.25],repeat=3):
    l=np.r_[0.,np.cumsum(d)]
    e=np.linspace(0.,1.,65)
    a=percorrer_cpro(e,times,l,velocidade_mm_s=1.,chegou_boca=True)
    for u,p in zip(e,a):
        for j,(tt,ll) in enumerate(zip(times[1:],l[:-1])):
            if u<=tt-ll:
                assert p["indice_ponta"]==j
                assert p["chegada_s"]==u+ll
                assert p["tipo"]==(SIMULTANEO if u==tt-ll else PONTA)
                break
        else:
            assert p["indice_ponta"]==len(l)-1 and p["tipo"]==BOCA
            assert p["chegada_s"]==u+l[-1]
print("OK: trajetórias variáveis, relógio comum e ausência de chegada fabricada")
