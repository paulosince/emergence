"""Entrada das duas Utrds para um único relógio da PCRT.

Este módulo não emparelha incidências, não integra, não agrupa por janela e
não conhece a malha. O campo lado é por qual porta física a incidência entra.
A ordenação preserva os timestamps nativos em segundos da borda V18. Eventos
com o mesmo timestamp são simultâneos para o consumidor; a ordem no vetor
não pode conceder prioridade a uma orelha numa decisão da PCRT.
"""
from typing import NamedTuple
import numpy as np

class Entrada(NamedTuple):
    tempo: np.ndarray
    lado: np.ndarray
    faixa: np.ndarray
    ponto: np.ndarray
    magnitude: np.ndarray

    def inicios_instantes(self):
        """Índices de início de tempos diferentes, com sentinela de fim."""
        if not self.tempo.size:
            return np.array([0], dtype=np.intp)
        return np.r_[0, np.flatnonzero(self.tempo[1:] != self.tempo[:-1]) + 1, len(self.tempo)]


def combinar(esquerda, direita, *, origem_tempo=0.0):
    """Recebe as listas por faixa de Borda.rodar, uma de cada Utrd.

    As posições dos pontos são locais à faixa e à Utrd; preservar essa
    separação não cria endereço de destino para uma Upro.
    """
    if len(esquerda) != len(direita) or not np.isfinite(origem_tempo):
        raise ValueError("as duas Utrds devem usar a mesma configuração de borda e relógio finito")
    total = sum(len(e[0]) for borda in (esquerda, direita) for e in borda)
    campos = Entrada(np.empty(total), np.empty(total, np.uint8),
                     np.empty(total, np.uint16), np.empty(total, np.int64), np.empty(total))
    t, lado, faixa, ponto, mag = campos
    i = 0
    for l, borda in enumerate((esquerda, direita)):
        for f, (ts, ps, ms) in enumerate(borda):
            if len(ts) != len(ms) or len(ts) != len(ps) or not np.isfinite(ts).all():
                raise ValueError(f"registro inválido na Utrd {l}, faixa {f}")
            j = i + len(ts)
            t[i:j], lado[i:j], faixa[i:j], ponto[i:j], mag[i:j] = ts, l, f, ps, ms
            i = j
    if origem_tempo:
        t += origem_tempo
    if not np.isfinite(t).all():
        raise ValueError("tempo fora da faixa numérica")
    ordem = np.argsort(t, kind="stable")
    return Entrada(*(a[ordem] for a in campos))
