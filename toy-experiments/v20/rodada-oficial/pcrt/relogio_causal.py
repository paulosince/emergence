"""Relógio único da PCRT pós-Cpro, com lotes simultâneos imutáveis.

Consome o iterator de fluxos já unidos das duas Utrds. As ações de uma Ustr
recebem apenas o estado local pela camada de física; este módulo não abre
rotas, reconhece compatibilidade ou cria sinais. Contato e propagação
usam atraso explícito do produtor; efeitos no mesmo instante precisam ser
resolvidos juntos em uma transição de estado, não por ordem de fila.
"""
from dataclasses import dataclass
from heapq import heappush, heappop
from itertools import count
from math import inf, isfinite
import numpy as np


@dataclass(frozen=True, slots=True)
class Instante:
    tempo_s: float
    incidencias: np.ndarray | None
    internos: tuple


class RelogioCausal:
    """Agrega entradas físicas e chegadas internas sem relógio de replay."""
    def __init__(self, lotes_entregas):
        self._entrada = iter(lotes_entregas)
        self._lote = None
        self._tempo = None
        self._cur = 0
        self._fila = []
        self._ordem = count()
        self.agora_s = -inf
        self._fim_entrada = False
        self._ultimo_lote_s = -inf

    def _lote_novo(self):
        if self._fim_entrada:
            return
        for lote in self._entrada:
            if not len(lote):
                continue
            tempos = lote["tempo_s"]
            if (tempos.ndim != 1 or not np.isfinite(tempos).all()
                    or tempos[0] <= self._ultimo_lote_s
                    or np.any(tempos[1:] < tempos[:-1])):
                raise ValueError("Lotes precisam ser ordenados sem dividir simultaneidade")
            self._lote = lote
            self._tempo = tempos
            self._cur = 0
            self._ultimo_lote_s = float(tempos[-1])
            return
        self._lote = self._tempo = None
        self._fim_entrada = True

    def agendar(self, instante_s, evento):
        """Aceita apenas chegadas futuras em relação ao instante já entregue.

        O relógio não tem velocidade de propagação nem destino implícitos.
        Eventos retornados no mesmo timestamp são indivisíveis para a PCRT.
        """
        t = float(instante_s)
        if not isfinite(t) or t <= self.agora_s:
            raise ValueError("Uma chegada interna deve estar no futuro do estado resolvido")
        heappush(self._fila, (t, next(self._ordem), evento))

    def proximo(self, *, ate_s=inf):
        """Entrega o próximo lote completo, incluindo chegadas no limite.

        Se pausar antes do próximo evento, este fica pendente; a pausa
        por si não avança o mundo. None significa sem evento até o limite.
        """
        if ate_s != inf and (not isfinite(ate_s) or ate_s < self.agora_s):
            raise ValueError("Horizonte fora do relógio")
        if self._lote is None:
            self._lote_novo()
        ext = float(self._tempo[self._cur]) if self._tempo is not None else inf
        itn = self._fila[0][0] if self._fila else inf
        t = min(ext, itn)
        if not isfinite(t) or t > ate_s:
            return None
        f = None
        if t == ext:
            fim = int(np.searchsorted(self._tempo, t, side="right"))
            f = self._lote[self._cur:fim].view()
            f.setflags(write=False)
            self._cur = fim
            if fim == len(self._lote):
                self._lote = self._tempo = None
        eventos = []
        while self._fila and self._fila[0][0] == t:
            eventos.append(heappop(self._fila)[2])
        self.agora_s = t
        return Instante(t, f, tuple(eventos))
