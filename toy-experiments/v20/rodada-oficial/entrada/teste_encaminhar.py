"""Verifica a junção por origem e a ordenação de chegadas das duas Utrds."""
import numpy as np
from fluxo_binaural import EVENTO, instantes
from encaminhar import fluxo_chegadas, _Trilha
from percorrer_cpro import BOCA, SEM_UPRO

p={
    (0,2,1): [(0,0.,0.,(0.,0.,0.)),(2,.25,.5,(.5,0.,0.))],
    (1,2,1): [(0,0.,0.,(1.,0.,0.)),(2,.25,.25,(.75,0.,0.))]
}
trilhas={}
for k,rows in p.items():
    trilhas[k]=t=_Trilha()
    for r in rows:t.adicionar(*r)
    t.aberta=True

lotes = [
    np.array([(.25,.75,3,2,0),(.3125,.5,1,2,0)],dtype=EVENTO),
    np.array([(.375,.25,1,2,1),(.5625,.125,1,2,1)],dtype=EVENTO),
    np.array([(.875,.5,1,2,0)],dtype=EVENTO),
]
saida=list(fluxo_chegadas(lotes,trilhas,velocidade_mm_s=1.))
por_tempo=[g for lote in saida for g in instantes(lote)]
assert [list(g["tempo_s"]) for g in por_tempo]==[[.25],[.625],[.8125,.8125],[1.375]]
assert [list(g["tipo"]) for g in por_tempo]==[[SEM_UPRO],[BOCA],[BOCA,BOCA],[BOCA]]
assert np.isnan(por_tempo[0]["chegada_s"]).all()
assert por_tempo[2]["xyz_atlas_mm"][:,0].tolist()==[.5,.75]
assert por_tempo[2]["indice_registro"].tolist()==[2,2]
assert por_tempo[2]["lado"].tolist()==[0,1]
assert por_tempo[2]["magnitude"].tolist()==[.5,.125]
print("OK: pulsos reais encaminhados por origem, ordem e empates preservados")
