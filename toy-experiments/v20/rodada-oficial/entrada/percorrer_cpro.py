"""Condução em uma trajetória intrafeixe já registrada, sem efeito de replay.

Cada trecho passa a existir no timestamp fornecido pelo produtor. A velocidade
de condução é parâmetro explícito do protocolo, independente das velocidades
de construção e reprodução. Um pulso que encontrou uma ponta ainda no feixe
não reaparece na boca mais tarde. Empates evento–crescimento retornam um estado
separado: a PCRT deve prever sua semântica, não usar a ordem do arquivo.
"""
import numpy as np

SEM_UPRO = np.uint8(0)
PONTA = np.uint8(1)
BOCA = np.uint8(2)
SIMULTANEO = np.uint8(3)

RETORNO = np.dtype([("chegada_s","<f8"),("indice_ponta","<i8"),("tipo","u1")])


def percorrer_cpro(emissoes_s, instantes_s, comprimento_mm, *,
                   velocidade_mm_s, chegou_boca):
    """Primeiro alcance de cada incidência, conservando a ordem das emissões.

    A trilha desta Upro começa no nascimento, com arclength zero. Entre dois
    eventos de crescimento o comprimento disponível é constante. Estes tempos,
    comprimentos, flags e magnitudes devem vir de registros validados. O retorno
    não contém endereços de destino. Para ponta dentro do Cpro e Upro bloqueada,
    o observador continua podendo contabilizar o que alcançou a ponta.
    """
    e = np.asarray(emissoes_s,dtype=np.float64)
    t = np.asarray(instantes_s,dtype=np.float64)
    l = np.asarray(comprimento_mm,dtype=np.float64)
    if (e.ndim!=1 or t.ndim!=1 or l.shape!=t.shape or not np.isfinite(e).all()
            or not np.isfinite(t).all() or not np.isfinite(l).all()
            or not np.isfinite(velocidade_mm_s) or velocidade_mm_s<=0
            or (len(t) and (l[0]!=0 or np.any(np.diff(t)<=0) or np.any(np.diff(l)<=0)))
            or (chegou_boca and len(t)<2)):
        raise ValueError("Tempos, comprimento, estado ou velocidade Cpro inválidos")
    out = np.empty(e.size,dtype=RETORNO)
    out["chegada_s"],out["indice_ponta"],out["tipo"] = np.nan,-1,SEM_UPRO
    if not len(t):
        return out

    duracoes = l / velocidade_mm_s
    if not np.isfinite(duracoes).all():
        raise ValueError("Tempo de percorrimento fora da escala numérica")
    # No intervalo anterior ao passo j+1, uma emissão pode alcançar a ponta j
    # quando e <= t[j+1] - L[j]/v. Prefixo máximo preserva o primeiro intervalo
    # alcançável mesmo se um passo de crescimento superar a condução.
    limites = t[1:] - duracoes[:-1]
    prefixos = np.maximum.accumulate(limites)
    existe = e >= t[0]
    orig = e[existe]
    ponta = np.searchsorted(prefixos,orig,side="left")
    chegada = orig + duracoes[ponta]
    em_crescimento = np.zeros(len(ponta),dtype=bool)
    parcial = ponta<len(limites)
    em_crescimento[parcial] = orig[parcial]==limites[ponta[parcial]]
    # Usar o instante registrado quando há empate matemático na mesma
    # representação de ponto flutuante, sem criar janela de tolerância.
    chegada[em_crescimento] = t[ponta[em_crescimento]+1]
    if not np.isfinite(chegada).all():
        raise ValueError("Chegada fora da escala numérica")
    tipo = np.full(len(ponta),PONTA,dtype=np.uint8)
    if chegou_boca:
        tipo[ponta==len(t)-1] = BOCA
    tipo[em_crescimento] = SIMULTANEO
    out["chegada_s"][existe],out["indice_ponta"][existe],out["tipo"][existe] = chegada,ponta,tipo
    return out
