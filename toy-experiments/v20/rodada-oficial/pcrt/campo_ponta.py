"""Coordenadas do atlas e relógio físico na fronteira ponta → setor.

O índice consulta portas dentro de um alcance explicitamente fornecido pelo
modelo de campo. Não cria portas, escolhe alvos, calcula difusão, ou assume
que estar na boca da Cpro é chegar à ponta distal. Não é um motor de crescimento.
"""
from collections import defaultdict
from dataclasses import dataclass
from math import dist, floor, isfinite

from leitura_setores import Exposicao


def _coords(xyz):
    x = tuple(map(float, xyz))
    if len(x) != 3 or not all(map(isfinite, x)):
        raise ValueError("Coordenada do atlas inválida (esperados três valores em mm)")
    return x


@dataclass(frozen=True, slots=True)
class PortaAtlas:
    corpo: int
    porta: int
    xyz_mm: tuple


@dataclass(frozen=True, slots=True)
class PulsoPonta:
    """Um pulso que de fato alcançou uma ponta, já resolvido na geometria viva."""
    tempo_s: float
    xyz_mm: tuple
    magnitude: float


@dataclass(frozen=True, slots=True)
class DoseEmVoo:
    """Envelope do mundo; ao chegar, só produz dose se a porta ainda está ali."""
    xyz_mm: tuple
    exposicao: Exposicao


@dataclass(frozen=True, slots=True)
class ContagemCampo:
    portas_no_alcance: int
    doses_agendadas: int


class IndicePortas:
    """Vizinhança esférica em mm, com índice esparso de caixas."""
    def __init__(self, *, alcance_mm):
        if not (isfinite(alcance_mm) and alcance_mm > 0):
            raise ValueError("Limite espacial precisa ser explícito e positivo")
        self._raio = alcance_mm
        self._caixas = defaultdict(dict)
        self._portas = {}

    def _cel(self, xyz):
        try:
            return tuple(floor(x / self._raio) for x in xyz)
        except (OverflowError, ValueError) as exc:
            raise ValueError("Coordenada fora da resolução do campo") from exc

    def remover(self, corpo, porta):
        chave = (corpo, porta)
        xyz = self._portas.pop(chave, None)
        if xyz is not None:
            cel = self._cel(xyz)
            slot = self._caixas[cel]
            del slot[chave]
            if not slot:
                del self._caixas[cel]

    def posicionar(self, porta):
        xyz = _coords(porta.xyz_mm)
        c = self._cel(xyz)
        chave = (porta.corpo, porta.porta)
        self.remover(*chave)
        self._portas[chave] = xyz
        self._caixas[c][chave] = xyz

    def no_alcance(self, xyz_mm):
        xyz = _coords(xyz_mm)
        i, j, k = self._cel(xyz)
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for dz in (-1, 0, 1):
                    for chave, pos in self._caixas.get((i+dx, j+dy, k+dz), {}).items():
                        d = dist(xyz, pos)
                        if d <= self._raio:
                            yield chave, pos, d

    def localizar(self, corpo, porta):
        """Posição atual da porta no atlas. Não consulta sua história."""
        return self._portas.get((corpo, porta))

    def receber(self, pulso):
        """Se a porta mudou, não deposita a dose antiga no novo lugar.

        Em um produtor com difusão volumétrica contínua, a dose no novo
        lugar deve vir da amostra do campo naquele lugar, não deste envelope.
        """
        e = pulso.exposicao
        return e if self._portas.get((e.corpo, e.porta)) == pulso.xyz_mm else None

    def agendar_captacao(self, relogio, pulso, *, resposta_do_meio):
        """Consulta portas, aplica o meio, agenda exposição física futura.

        O meio recebe apenas a distância em mm e a magnitude, retorna atraso
        em segundos e dose do campo naquele local, ou None. Zero significa
        ausência de dose. O modelo de campo, não este adaptador, configura
        alcance de suporte, atenuação e tempo.
        """
        if not (isfinite(pulso.tempo_s) and pulso.tempo_s == relogio.agora_s
                and isfinite(pulso.magnitude) and pulso.magnitude > 0):
            raise ValueError("Pulso precisa ser real, positivo e no instante do relógio")
        pendentes = []
        candidatos = 0
        for (corpo, porta), pos, d in self.no_alcance(pulso.xyz_mm):
            candidatos += 1
            amostra = resposta_do_meio(d, pulso.magnitude)
            if amostra is None:
                continue
            atraso, dose = amostra
            if not (isfinite(atraso) and atraso > 0 and isfinite(dose) and dose >= 0):
                raise ValueError("O modelo de campo devolveu amostra inválida")
            t = pulso.tempo_s + atraso
            if not isfinite(t) or t <= pulso.tempo_s:
                raise ValueError("Chegada do campo fora da resolução do relógio")
            if dose:
                pendentes.append((t, DoseEmVoo(pos, Exposicao(corpo, porta, dose))))
        for t, e in pendentes:
            relogio.agendar(t, e)
        return ContagemCampo(candidatos, len(pendentes))
