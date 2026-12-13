"""Lê UPRO v1 para conectar a geometria já crescida ao próximo estágio.

Percorre todos os pontos e valida predecessor, origem e relógio. Não
transforma corte intermediário em saída, tira pulso de uma ponta livre
nem equivale tempo de crescimento ao tempo de percorrimento.
"""
import gzip
import json
import math
import struct
from dataclasses import dataclass
from pathlib import Path

_CAB = struct.Struct("<4sIQ")
_PONTO = struct.Struct("<ddddII")
_BOCA = "boca da Cpro"


@dataclass(frozen=True, slots=True)
class SaidaCpro:
    lado: int
    faixa: int
    ponto: int
    nascimento_s: float
    abertura_s: float
    comprimento_mm: float
    xyz_atlas_mm: tuple[float, float, float]


def saidas_cpro(prefixo, *, aceitar_corte_para_auditoria=False, registrar=None, lado_esperado=None):
    """Saídas validadas, indexadas pela entrada física da Utrd.

    O arquivo bruto conserva a cadeia completa. A posição aqui não é alvo,
    e comprimento e abertura não bastam para conduzir uma incidência que
    encontrou a ponta enquanto o crescimento ainda ocorria.
    """
    prefixo = str(prefixo)
    meta = json.loads(Path(prefixo + ".json").read_text())
    metricas, linhas = meta["metrics"], meta["rows"]
    if metricas["limit"] != _BOCA and not aceitar_corte_para_auditoria:
        raise ValueError("Um corte intermediário não pode alimentar a PCRT")
    lado = metricas["ear"]
    if lado_esperado is not None and lado!=lado_esperado:
        raise ValueError("O registro não corresponde à orelha esperada")
    sentido = metricas["ear_x_direction"]
    origem = metricas["reference_mm"]
    if (lado not in (0, 1) or sentido != 1 - 2*lado or len(origem) != 3
            or not all(map(math.isfinite, origem)) or metricas["pares_com_penetracao"] != 0):
        raise ValueError("Domínio inválido ou trajetória com penetração auditada")
    chaves = [(lado, r["band"], r["id"]) for r in linhas]
    if len(set(chaves)) != len(chaves):
        raise ValueError("Posição transdutiva duplicada")

    ultimos = [None] * len(linhas)
    comprimentos = [0.0] * len(linhas)
    with gzip.open(prefixo + ".upro.gz", "rb") as f:
        cab = f.read(_CAB.size)
        if len(cab) != _CAB.size:
            raise ValueError("Cabeçalho UPRO incompleto")
        tag, versao, n = _CAB.unpack(cab)
        if tag != b"UPRO" or versao != 1 or n != metricas["pontos_registrados"]:
            raise ValueError("Formato UPRO não reconhecido ou manifesto divergente")
        tempo_ant = -math.inf
        for offset in range(0, n, 32768):
            quantidade = min(n - offset, 32768)
            dados = f.read(quantidade*_PONTO.size)
            if len(dados) != quantidade*_PONTO.size:
                raise ValueError("Trilha UPRO incompleta")
            for i, (x, y, z, t, u, ant) in enumerate(_PONTO.iter_unpack(dados), offset):
                if u >= len(linhas) or not all(map(math.isfinite, (t, x, y, z))) or t < tempo_ant:
                    raise ValueError(f"Evento UPRO inválido (índice {i})")
                tempo_ant = t
                anterior = ultimos[u]
                if anterior is None:
                    if ant != i or t != linhas[u]["b"]:
                        raise ValueError(f"Nascimento UPRO inconsistente (índice {i})")
                else:
                    j, ta, ax, ay, az = anterior
                    if ant != j or t <= ta:
                        raise ValueError(f"Cadeia UPRO descontínua (índice {i})")
                    trecho = math.dist((ax, ay, az), (x, y, z))
                    if trecho <= 0 or trecho > metricas["step"] + 1e-9:
                        raise ValueError(f"Trecho UPRO fora da escala (índice {i})")
                    comprimentos[u] += trecho
                ultimos[u] = (i, t, x, y, z)
                if registrar is not None:
                    xyz = (origem[0] + sentido*x/1000, origem[1] + y/1000, origem[2] + z/1000)
                    registrar(chaves[u], i, t, comprimentos[u]/1000, xyz)
        if f.read(1):
            raise ValueError("Registro UPRO tem dados excedentes")
    rotas = {}
    for u, r in enumerate(linhas):
        ultimo = ultimos[u]
        if (ultimo[0] if ultimo is not None else -1) != r["last"]:
            raise ValueError(f"Último ponto inconsistente: {chaves[u]}")
        if "passou" in r:
            if ultimo is None or ultimo[1] != r["passou"] or not comprimentos[u] > 0:
                raise ValueError(f"Passagem sem ponto final: {chaves[u]}")
            if metricas["limit"] != _BOCA:
                continue
            _, abertura, x, y, z = ultimo
            xyz = (origem[0] + sentido*x/1000, origem[1] + y/1000, origem[2] + z/1000)
            rotas[chaves[u]] = SaidaCpro(*chaves[u], r["b"], abertura, comprimentos[u]/1000, xyz)
    return rotas
