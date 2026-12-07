"""Sorteio espacial das Ustrs iniciais; não decide a geometria do núcleo.

O chamador fornece os cubos admissíveis, separados em faixas de profundidade
da entrada ao fundo, e o perfil de densidade relativo escolhido para o ensaio.
O gradiente determina as cotas; a semente sorteia as posições. Não há mapa
de conexão, destino de Upro, posição de Uint ou regra binaural neste módulo.
"""
import operator
import numpy as np


def cotas_por_faixa(volumes, densidades, total):
    """Rateia por volume × densidade, com soma exata e capacidade respeitada."""
    volume = np.asarray(volumes, dtype=np.int64)
    perfil = np.asarray(densidades, dtype=np.float64)
    total = operator.index(total)
    if (volume.ndim != 1 or perfil.shape != volume.shape or not len(volume)
            or (volume <= 0).any() or not np.isfinite(perfil).all()
            or (perfil <= 0).any() or (perfil[1:] > perfil[:-1]).any()):
        raise ValueError("forneça faixas não vazias e densidades positivas da entrada ao fundo")
    if not len(volume) <= total <= int(volume.sum()):
        raise ValueError("o total deve ocupar todas as faixas sem exceder os cubos")
    # Encontrar fator global para a densidade, com pelo menos um cubo por
    # faixa. Reservar um antes do rateio distorceria mais as faixas menores.
    lo, hi = 0., float(volume.sum()) / float(np.min(volume * perfil))
    peso = volume * perfil
    for _ in range(64):
        meio = (lo + hi) / 2
        if np.clip(peso * meio, 1, volume).sum() < total:
            lo = meio
        else:
            hi = meio
    real = np.clip(peso * lo, 1, volume)
    inteiro = np.floor(real).astype(np.int64)
    faltam = total - int(inteiro.sum())
    cabe = np.flatnonzero(inteiro < volume)
    melhores = cabe[np.argsort(-(real[cabe] - inteiro[cabe]), kind="stable")]
    if not 0 <= faltam <= len(melhores):
        raise ArithmeticError("cota não fechou")
    inteiro[melhores[:faltam]] += 1
    return inteiro


def sortear(faixas, densidades, total, *, semente):
    """Sorteio sem reposição por faixa; as faixas devem ser partição do volume."""
    cubos = tuple(np.asarray(f) for f in faixas)
    if any(f.ndim != 2 or f.shape[1] != 3 or f.dtype.kind not in "iu" for f in cubos):
        raise ValueError("cada faixa precisa de coordenadas inteiras (n × 3)")
    cotas = cotas_por_faixa([len(f) for f in cubos], densidades, total)
    rng = np.random.default_rng(semente)
    posicoes = np.concatenate([f[rng.choice(len(f), int(c), replace=False)]
                               for f, c in zip(cubos, cotas)], axis=0)
    return posicoes, cotas


class IndiceUstr:
    """Índice de alcance, não cadastro causal de unidades ou suas conexões.

    Candidatas são apenas os corpos próximos; cada ponta ainda tem de
    confirmar distância, chegada no seu próprio tempo e concentração.
    Identificadores não participam da seleção nem são propagados.
    """
    def __init__(self, posicoes):
        from scipy.spatial import cKDTree
        self._arvore = cKDTree(posicoes, copy_data=True)

    def candidatas(self, origem, alcance, extensão_pontas):
        if not np.isfinite([alcance, extensão_pontas]).all() or min(alcance, extensão_pontas) < 0:
            raise ValueError("alcance e extensão precisam ser finitos e não negativos")
        return self._arvore.query_ball_point(origem, alcance + extensão_pontas, return_sorted=True)
