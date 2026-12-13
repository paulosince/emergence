"""Retorno no meio extracelular, separado da captação ponta → Ustr.

A decisão local só abre uma oportunidade para emitir. O meio determina o
atraso de produção, a extensão/permanência do campo e sua atenuação. Nenhum
destino, trajetória ou pareamento passa pelo campo; a ponta amostra apenas
a sua posição atual. Os limites são fornecidos pelo protocolo, sem defaults.
"""
from collections import defaultdict
from dataclasses import dataclass
from heapq import heappop, heappush
from itertools import count, product
from math import dist, floor, fsum, isfinite

from campo_ponta import _coords


@dataclass(frozen=True, slots=True)
class RetornoPendente:
    # O envelope pertence ao mundo e é descartado após ativar o campo.
    corpo: int
    porta: int
    amplitude: float


class RetornoUstr:
    def __init__(self, agenda, *, localizar_porta, alcance_mm, duracao_s,
                 resposta_do_setor, resposta_do_meio):
        if not all(isfinite(x) and x > 0 for x in (alcance_mm, duracao_s)):
            raise ValueError("Suporte espacial e temporal do campo deve ser positivo")
        self._agenda = agenda
        self._localizar = localizar_porta
        self._alcance, self._duracao = alcance_mm, duracao_s
        self._setor, self._meio = resposta_do_setor, resposta_do_meio
        self._caixas, self._expiracoes = defaultdict(dict), []
        self._ordem = count()

    def _caixa(self, xyz):
        return tuple(floor(x / self._alcance) for x in xyz)

    def _expirar(self, agora):
        while self._expiracoes and self._expiracoes[0][0] <= agora:
            _, n, caixa = heappop(self._expiracoes)
            del self._caixas[caixa][n]
            if not self._caixas[caixa]:
                del self._caixas[caixa]

    def registrar(self, observacoes):
        """Uma leitura seletiva pode gerar retorno; expor outra porta não basta."""
        agora = self._agenda.agora_s
        pendentes = []
        for obs in observacoes:
            if obs.tempo_s != agora or not isfinite(agora):
                raise ValueError("Leitura fora do instante do relógio")
            if obs.leitura.modulacao <= 0:
                continue
            resposta = self._setor(obs.leitura)
            if resposta is None:
                continue
            atraso, amplitude = resposta
            inicio = agora + atraso
            if not (isfinite(inicio) and inicio > agora and isfinite(amplitude) and amplitude > 0):
                raise ValueError("Produção de retorno exige atraso e amplitude positivos")
            pendentes.append((inicio, RetornoPendente(obs.corpo, obs.porta, amplitude)))
        for t, evento in pendentes:
            self._agenda.agendar(t, evento)
        return len(pendentes)

    def ativar(self, instante):
        """A emissão ocorre onde está a porta nesse instante, não onde esteve."""
        agora = self._agenda.agora_s
        if instante.tempo_s != agora or not isfinite(agora):
            raise ValueError("Emissão fora do relógio")
        self._expirar(agora)
        emitidas = ausentes = 0
        for evento in instante.internos:
            if not isinstance(evento, RetornoPendente):
                continue
            pos = self._localizar(evento.corpo, evento.porta)
            if pos is None:
                ausentes += 1
                continue
            xyz = _coords(pos)
            fim = agora + self._duracao
            if not (isfinite(fim) and fim > agora):
                raise ValueError("Duração fora da resolução do relógio")
            caixa, n = self._caixa(xyz), next(self._ordem)
            self._caixas[caixa][n] = (agora, xyz, evento.amplitude)
            heappush(self._expiracoes, (fim, n, caixa))
            emitidas += 1
        return emitidas, ausentes

    def ler(self, xyz_mm):
        """Uma amostra escalar do campo, sem IDs nem vetor para o emissor.

        A ponta pode comparar amostras em sua própria microvizinhança.
        Leitura no mesmo instante da liberação não tem alcance instantâneo.
        """
        agora = self._agenda.agora_s
        if not isfinite(agora):
            raise ValueError("Amostra fora do relógio")
        self._expirar(agora)
        xyz = _coords(xyz_mm)
        i, j, k = self._caixa(xyz)
        doses = []
        for di, dj, dk in product((-1, 0, 1), repeat=3):
            for inicio, fonte, amplitude in self._caixas.get((i+di,j+dj,k+dk), {}).values():
                idade, d = agora - inicio, dist(xyz, fonte)
                if idade <= 0 or d > self._alcance:
                    continue
                dose = self._meio(idade, d, amplitude)
                if not (isfinite(dose) and dose >= 0):
                    raise ValueError("Amostra do campo de retorno inválida")
                doses.append(dose)
        return fsum(doses)
