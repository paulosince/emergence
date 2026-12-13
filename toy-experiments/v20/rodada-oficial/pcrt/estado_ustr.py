"""Estado causal de um único setor Ustr, sem endereços ou leitura da PCRT.

Hipótese operacional: duas escalas de relaxamento distinguem histórias
diferentes de exposição local e de chegada pela rede; a semelhança dessas
leituras pode modular o retorno. Não é identificação de origem, estimativa
de defasagem neural, ou regra de criação/aceite. Ver o pré-registro.
"""
from dataclasses import dataclass
from math import exp, fsum, isfinite


@dataclass(frozen=True, slots=True)
class ParametrosCaptacao:
    rapida_s: float
    lenta_s: float
    piso_local: float
    piso_rede: float
    tolerancia_contraste: float

    def __post_init__(self):
        valores = (self.rapida_s, self.lenta_s, self.piso_local,
                   self.piso_rede, self.tolerancia_contraste)
        if not (all(map(isfinite, valores)) and 0 < self.rapida_s < self.lenta_s
                and self.piso_local > 0 and self.piso_rede > 0
                and 0 < self.tolerancia_contraste <= 1):
            raise ValueError("Parâmetros físicos de captação inválidos")


@dataclass(frozen=True, slots=True)
class Leitura:
    """Campos para a auditoria; contraste somente acima dos pisos de leitura."""

    atividade_local: float
    atividade_rede: float
    contraste_local: float | None
    contraste_rede: float | None
    distancia: float | None
    modulacao: float
    motivo: str


def _dose(amostras):
    """Soma apenas contribuições que realmente chegam ao mesmo setor/instante."""
    valores = tuple(map(float, amostras))
    if any(not isfinite(x) or x < 0 for x in valores):
        raise ValueError("Exposição local deve ser finita e não negativa")
    try:
        return fsum(valores)
    except OverflowError as exc:
        raise ValueError("Exposição combinada fora da faixa") from exc


class EstadoSetor:
    """Processa o lote simultâneo do setor uma vez, sem guardar identidades.

    O receptor lê sua história local anterior à chegada, e a história da
    rede incluindo o lote recebido. Um evento local simultâneo não pode
    retroativamente preparar a resposta a esse lote. Emissão, tempo de
    resposta, transporte e geometria ficam fora dessa decisão.
    """

    def __init__(self, parametros: ParametrosCaptacao):
        self._p = parametros
        self._t = None
        self._local = (0., 0.)
        self._rede = (0., 0.)

    def resolver(self, tempo_s, *, local=(), rede=()):
        """Um único lote por timestamp; a física não passa ID nem origem."""
        t = float(tempo_s)
        if not isfinite(t) or (self._t is not None and t <= self._t):
            raise ValueError("O setor exige lotes em instantes estritamente crescentes")
        a, b = _dose(local), _dose(rede)
        p = self._p
        dt = 0. if self._t is None else t - self._t
        fr, fl = exp(-dt / p.rapida_s), exp(-dt / p.lenta_s)
        prior = (self._local[0] * fr, self._local[1] * fl)
        rede_nova = (self._rede[0] * fr + b, self._rede[1] * fl + b)
        local_novo = (prior[0] + a, prior[1] + a)
        if not all(map(isfinite, (*local_novo, *rede_nova))):
            raise ValueError("Estado físico local fora da faixa")
        self._t, self._local, self._rede = t, local_novo, rede_nova
        local_s, rede_s = prior[1], rede_nova[1]
        xl = min(1., prior[0] / local_s) if local_s >= p.piso_local else None
        xr = min(1., rede_nova[0] / rede_s) if rede_s >= p.piso_rede else None
        d = abs(xl - xr) if xl is not None and xr is not None else None
        if b == 0:
            return Leitura(local_s, rede_s, xl, xr, d, 0., "sem_chegada")
        if d is None:
            return Leitura(local_s, rede_s, xl, xr, d, 0., "sem_suporte_acima_do_piso")
        modulacao = max(0., 1. - d / p.tolerancia_contraste)
        return Leitura(local_s, rede_s, xl, xr, d, modulacao,
                       "oportunidade_seletiva" if modulacao > 0 else "contrastes_distintos")
