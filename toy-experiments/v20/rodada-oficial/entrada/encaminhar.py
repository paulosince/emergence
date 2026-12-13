"""Une entrada binaural e condução intrafeixe, sem decidir destinos.

A trajetória oficial da Cpro é uma entrada validada. O modelo depois da
boca ainda precisará crescer, competir e aceitar contato localmente.
Este adaptador não cria Uints, Ustrs ou Upros, não muda o relógio e
não descarta pulsos de Upros bloqueadas ou não constituídas.
"""
from array import array
from itertools import chain
import numpy as np
from fluxo_binaural import EVENTO
from percorrer_cpro import percorrer_cpro, SEM_UPRO
from rotas_cpro import saidas_cpro


# "tempo_s" é o instante para observação na PCRT, distinto do de origem.
# Para ausência de Upro, a classificação é observada no instante de emissão;
# isso não é chegada física, e chegada_s fica NaN.
ENTREGA = np.dtype([
    ("tempo_s", "<f8"),("emissao_s", "<f8"),("chegada_s", "<f8"),
    ("magnitude","<f4"),("ponto","<u2"),("faixa","u1"),("lado","u1"),
    ("tipo","u1"),("indice_registro","<i8"),("xyz_atlas_mm","<f8",(3,))
])

class _Trilha:
    __slots__=("tempo","comprimento","xyz","indices","aberta")

    def __init__(self):
        self.tempo=array("d")
        self.comprimento=array("d")
        self.xyz=array("d")
        self.indices=array("I")
        self.aberta=False

    def adicionar(self, indice, t, comprimento, xyz):
        self.tempo.append(t)
        self.comprimento.append(comprimento)
        self.xyz.extend(xyz)
        self.indices.append(indice)


def carregar_trilhas(prefixo_e, prefixo_d):
    """Carrega os dois domínios físicos, sem aceitar cortes intermediários."""
    trilhas={}
    for expected, prefixo in enumerate((prefixo_e,prefixo_d)):
        def registrar(chave, i, t, comprimento, xyz):
            r=trilhas.get(chave)
            if r is None:
                r=trilhas[chave]=_Trilha()
            r.adicionar(i,t,comprimento,xyz)
        for chave in saidas_cpro(prefixo,registrar=registrar,lado_esperado=expected):
            trilhas[chave].aberta=True
    return trilhas


def encaminhar_lote(lote, trilhas, *, velocidade_mm_s):
    """Mapeia todos os pulsos de um lote de emissão às suas primeiras chegadas.

    A ordem de saída é por instante de observação, e não por ordem de emissão.
    O responsável por consumir vários lotes deve usar o watermark de emissão.
    """
    if lote.dtype!=EVENTO:
        raise ValueError("Formato de entrada binaural desconhecido")
    if not np.isfinite(velocidade_mm_s) or velocidade_mm_s<=0:
        raise ValueError("Velocidade de condução precisa ser positiva e explícita")
    out=np.empty(lote.size,dtype=ENTREGA)
    e=lote["tempo_s"]
    out["emissao_s"],out["tempo_s"],out["chegada_s"] = e,e,np.nan
    for nome in ("magnitude","ponto","faixa","lado"):
        out[nome]=lote[nome]
    out["tipo"],out["indice_registro"],out["xyz_atlas_mm"] = SEM_UPRO,-1,np.nan
    if not lote.size:
        return out
    if np.any(lote["lado"]>1) or np.any(lote["faixa"]>=64):
        raise ValueError("Origem fora das duas Utrds")
    chave=((lote["lado"].astype(np.uint32)*64 + lote["faixa"]) << 16) | lote["ponto"]
    ordens=np.argsort(chave,kind="stable")
    ordenada=chave[ordens]
    a=0
    for b in chain(np.flatnonzero(ordenada[:-1]!=ordenada[1:])+1,(lote.size,)):
        pos=ordens[a:b]
        s=pos[0]
        a=b
        origem=(int(lote["lado"][s]),int(lote["faixa"][s]),int(lote["ponto"][s]))
        t=trilhas.get(origem)
        if t is None:
            continue
        r=percorrer_cpro(e[pos],t.tempo,t.comprimento,
                         velocidade_mm_s=velocidade_mm_s,chegou_boca=t.aberta)
        saiu=r["tipo"]!=SEM_UPRO
        act=pos[saiu]; ids=r["indice_ponta"][saiu]
        out["tipo"][act]=r["tipo"][saiu]
        out["tempo_s"][act]=out["chegada_s"][act]=r["chegada_s"][saiu]
        out["indice_registro"][act]=np.asarray(t.indices)[ids]
        out["xyz_atlas_mm"][act]=np.asarray(t.xyz).reshape(-1,3)[ids]
    return out[np.argsort(out["tempo_s"],kind="stable")]


def fluxo_chegadas(lotes_emissao, trilhas, *, velocidade_mm_s):
    """Roteia e entrega lotes com todos os eventos de cada instante juntos.

    Uma chegada poderá ser posterior ao lote seguinte de emissão. Só emitir
    o que é estritamente anterior ao menor tempo de emissão ainda não lido.
    Consumidor deve processar empates como conjunto e resolver SIMULTANEO
    pelo protocolo, não pela ordem de serialização.
    """
    espera=np.empty(0,dtype=ENTREGA)
    ultima_emissao=-np.inf
    for lote in lotes_emissao:
        if not len(lote):
            continue
        tempo=lote["tempo_s"]
        if (tempo[0]<=ultima_emissao or np.any(tempo[1:]<tempo[:-1])
                or not np.isfinite(tempo).all()):
            raise ValueError("Lotes devem estar no relógio e não podem separar empates")
        fim=np.searchsorted(espera["tempo_s"],tempo[0],side="left")
        if fim:
            yield espera[:fim]
        atual=encaminhar_lote(lote,trilhas,velocidade_mm_s=velocidade_mm_s)
        espera=np.concatenate((espera[fim:],atual))
        espera=espera[np.argsort(espera["tempo_s"],kind="stable")]
        ultima_emissao=tempo[-1]
    if len(espera):
        yield espera
