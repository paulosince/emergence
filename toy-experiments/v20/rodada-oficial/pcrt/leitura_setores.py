"""Conecta as chegadas físicas ao estado dos setores no relógio da PCRT.

Portas endereçam o equipamento do mundo, não são dados lidos pelo setor.
O resultado é uma oportunidade mensurável, não uma resposta já emitida.
"""
from collections import defaultdict
from dataclasses import dataclass

from canal_ustr import Recepcao
from estado_ustr import EstadoSetor, Leitura


@dataclass(frozen=True, slots=True)
class Exposicao:
    """Dose de campo já captada, produzida pela física na posição de uma porta."""
    corpo: int
    porta: int
    dose: float


@dataclass(frozen=True, slots=True)
class Observacao:
    """Envelope do observador. Corpo e porta não passam ao comparador."""
    tempo_s: float
    corpo: int
    porta: int
    leitura: Leitura


class LeituraSetores:
    def __init__(self, configuracao_setores):
        self._setores = {k: EstadoSetor(p) for k, p in configuracao_setores.items()}

    def resolver_instante(self, instante):
        """Incorpora local e rede no mesmo lote; não gera/retransmite pulsos."""
        locais, chegadas = defaultdict(list), defaultdict(list)
        tocados = set()
        for evento in instante.internos:
            if isinstance(evento, Exposicao):
                fonte, amostra = locais, evento.dose
            elif isinstance(evento, Recepcao):
                fonte = chegadas
                if len(evento.sinal) != 1:
                    raise ValueError("A captação definida aqui recebe uma dose por pulso")
                amostra, = evento.sinal
            else:
                continue
            chave = (evento.corpo, evento.porta)
            if chave not in self._setores:
                raise ValueError("Captação chega a porta não instalada na geometria")
            fonte[chave].append(amostra)
            tocados.add(chave)
        saida = []
        for corpo, porta in sorted(tocados):
            chave = (corpo, porta)
            leitura = self._setores[chave].resolver(
                instante.tempo_s, local=locais.get(chave, ()), rede=chegadas.get(chave, ()))
            saida.append(Observacao(instante.tempo_s, corpo, porta, leitura))
        return tuple(saida)
